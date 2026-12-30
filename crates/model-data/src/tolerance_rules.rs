//! A Variable Studio's default tolerances: per kind of size, a rule that says how much a Default size may be off.

use crate::annotations::{Characteristic, PRECISION_STANDARD, ToleranceGroup, default_tolerance, default_tolerance_groups};
use crate::document::{Document, TabContent, TabId};
use crate::variables::ExternalStudio;
use noshape_units::{Dim, UnitPrefs};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// What a rule applies to, in the order of the editor's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleType {
    Linear,
    Angular,
    ChamferAngle,
    ChamferDistance,
    FilletRadius,
    Custom,
}

impl RuleType {
    pub const ALL: [RuleType; 6] = [RuleType::Linear, RuleType::Angular, RuleType::ChamferAngle, RuleType::ChamferDistance, RuleType::FilletRadius, RuleType::Custom];

    pub fn title(self) -> &'static str {
        match self {
            RuleType::Linear => "Linear tolerances",
            RuleType::Angular => "Angular tolerances",
            RuleType::ChamferAngle => "Chamfer angles",
            RuleType::ChamferDistance => "Chamfer distances",
            RuleType::FilletRadius => "Fillet radii",
            RuleType::Custom => "Custom class",
        }
    }

    pub fn is_angle(self) -> bool {
        matches!(self, RuleType::Angular | RuleType::ChamferAngle)
    }

    pub fn dim(self) -> Dim {
        if self.is_angle() { Dim::ANGLE } else { Dim::LENGTH }
    }

    fn of(c: &Characteristic) -> Self {
        match c.kind {
            "Fillet radius" => RuleType::FilletRadius,
            "Angle" => RuleType::Angular,
            _ => RuleType::Linear,
        }
    }
}

/// How far a size may be over and under its nominal value (SI, both as positive numbers).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deviation {
    pub upper: f64,
    pub lower: f64,
}

impl Deviation {
    pub fn both(value: f64) -> Self {
        Self { upper: value, lower: value }
    }

    /// "±0.3 mm", "+0.3/-0.1 mm", "0 mm".
    pub fn text(self, dim: Dim, units: &UnitPrefs) -> String {
        let n = |v: f64| short_number(v / units.si_factor(dim));
        let value = match (n(self.upper), n(self.lower)) {
            (u, l) if u != l => format!("+{u}/-{l}"),
            (u, _) if u == "0" => u,
            (u, _) => format!("±{u}"),
        };
        value + &unit_text(dim, units)
    }
}

/// The decimals a Precision rule tells apart.
pub const PRECISIONS: [&str; 8] = ["Workspace precision", "X", "X.X", "X.XX", "X.XXX", "X.XXXX", "X.XXXXX", "X.XXXXXX"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Rule {
    Constant(Deviation),
    /// One for each of [`PRECISIONS`].
    Precision([Deviation; 8]),
    /// Sizes up to the first number (SI) get the second.
    Range(Vec<(f64, Deviation)>),
}

impl Rule {
    pub fn title(&self) -> &'static str {
        match self {
            Rule::Constant(_) => "Constant",
            Rule::Precision(_) => "Precision",
            Rule::Range(_) => "Range",
        }
    }

    fn deviation(&self, nominal: f64, precision: Option<u8>) -> Option<Deviation> {
        match self {
            Rule::Constant(d) => Some(*d),
            Rule::Precision(rows) => rows.get(precision.map_or(0, |p| usize::from(p) + 1)).copied(),
            Rule::Range(rows) => rows.iter().find(|(up_to, _)| nominal.abs() <= up_to + 1e-12).map(|(_, d)| *d),
        }
    }

    /// The rule's rows as the Default tolerances section lists them.
    pub fn rows(&self, kind: RuleType, units: &UnitPrefs) -> Vec<(String, String)> {
        let dim = kind.dim();
        match self {
            Rule::Constant(d) => vec![(String::new(), d.text(dim, units))],
            Rule::Precision(rows) => PRECISIONS.iter().zip(rows).map(|(name, d)| (name.to_string(), d.text(dim, units))).collect(),
            Rule::Range(rows) => rows.iter().map(|(up_to, d)| (format!("Up to {}{}", short_number(up_to / units.si_factor(dim)), unit_text(dim, units)), d.text(dim, units))).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToleranceRule {
    pub kind: RuleType,
    /// A custom class's own name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub rule: Rule,
}

impl ToleranceRule {
    pub fn title(&self) -> Cow<'static, str> {
        self.name.clone().map_or(Cow::Borrowed(self.kind.title()), Cow::Owned)
    }
}

/// A number without needless zeros: 0.3, 0.0127, 10.
pub fn short_number(value: f64) -> String {
    let text = noshape_units::to_fixed(value, 6);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".into() } else { text.into() }
}

fn unit_text(dim: Dim, units: &UnitPrefs) -> String {
    match dim {
        Dim::ANGLE if units.angle.symbol() == "deg" => "°".into(),
        Dim::ANGLE => format!(" {}", units.angle.symbol()),
        _ => format!(" {}", units.length.symbol()),
    }
}

/// A Part Studio's reference to the Variable Studio with its default tolerances: the tab of this document, or
/// `ext:<microversion>|<tab>|<path>` for another document's.
pub fn studio_reference(key: &str) -> Option<(TabId, Option<ExternalStudio>)> {
    let tab = |text: &str| u64::from_str_radix(text, 16).ok().filter(|_| text.len() == 16).map(TabId);
    let Some(rest) = key.strip_prefix("ext:") else { return Some((tab(key)?, None)) };
    let mut parts = rest.splitn(3, '|');
    let (microversion, id, path) = (parts.next()?, tab(parts.next()?)?, parts.next()?);
    Some((id, Some(ExternalStudio { path: path.into(), microversion: microversion.into(), version: String::new() })))
}

/// What a Part Studio's Default sizes go by.
#[derive(Clone, Debug, PartialEq)]
pub enum AppliedTolerances {
    /// One of the library's (ISO 2768-1's grades, Precision).
    Standard(String),
    Studio { name: String, rules: Vec<ToleranceRule>, external: bool },
    /// The Variable Studio is gone.
    Missing,
}

impl AppliedTolerances {
    pub fn of(doc: &Document, choice: Option<&str>) -> Option<Self> {
        let choice = choice?;
        if default_tolerance_groups(choice).is_some() || choice == PRECISION_STANDARD {
            return Some(Self::Standard(choice.into()));
        }
        let Some((tab, external)) = studio_reference(choice) else { return Some(Self::Missing) };
        let found = |doc: &Document, external: bool| match doc.tab(tab).map(|t| (&t.name, &t.content)) {
            Some((name, TabContent::VariableStudio(vs))) => Self::Studio { name: name.clone(), rules: vs.tolerances.clone(), external },
            _ => Self::Missing,
        };
        Some(match external {
            None => found(doc, false),
            Some(e) => crate::variables::external_document(&e).map_or(Self::Missing, |doc| found(&doc, true)),
        })
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Standard(name) | Self::Studio { name, .. } => name,
            Self::Missing => "Missing default tolerances",
        }
    }

    /// Whether no size gets anything from it: the studio has no rules or is gone.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Standard(_) => false,
            Self::Studio { rules, .. } => rules.is_empty(),
            Self::Missing => true,
        }
    }

    /// The Default tolerances section's blocks.
    pub fn groups(&self, units: &UnitPrefs) -> Vec<ToleranceGroup> {
        match self {
            Self::Standard(name) => default_tolerance_groups(name).unwrap_or_default(),
            Self::Studio { rules, .. } => rules.iter().map(|r| ToleranceGroup { title: r.title(), rows: r.rule.rows(r.kind, units) }).collect(),
            Self::Missing => Vec::new(),
        }
    }

    pub fn deviation(&self, c: &Characteristic) -> Option<Deviation> {
        match self {
            Self::Standard(name) => default_tolerance(name, c.kind, c.nominal, c.tolerance.precision).map(Deviation::both),
            Self::Studio { rules, .. } => rules.iter().find(|r| r.kind == RuleType::of(c))?.rule.deviation(c.nominal, c.tolerance.precision),
            Self::Missing => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::variables::VariableStudio;

    const MM: f64 = 1e-3;

    fn size(kind: &'static str, nominal: f64, precision: Option<u8>) -> Characteristic {
        let tolerance = crate::fits::Tolerance { precision, ..Default::default() };
        let dim = if kind == "Angle" { Dim::ANGLE } else { Dim::LENGTH };
        Characteristic { feature: crate::reference::FeatureId(1), param: "depth".into(), kind, dim, nominal, tolerance, rolled_back: false }
    }

    fn rule(kind: RuleType, rule: Rule) -> ToleranceRule {
        ToleranceRule { kind, name: None, rule }
    }

    #[test]
    fn a_studio_with_rules_gives_default_sizes_their_tolerances() {
        let mut doc = Document::new();
        let tab = doc.add_tab("Shop floor", TabContent::VariableStudio(VariableStudio::default()));
        let key = tab.to_string();
        let applied = |doc: &Document| AppliedTolerances::of(doc, Some(&key)).unwrap();
        assert_eq!((applied(&doc).name(), applied(&doc).is_empty()), ("Shop floor", true));
        assert_eq!(size("Distance", 10. * MM, None).cells(MM, 3, Some(&applied(&doc))), ["10.000", "--", "--", "--"]);
        if let Some(TabContent::VariableStudio(vs)) = doc.tab_mut(tab).map(|t| &mut t.content) {
            vs.tolerances = vec![
                rule(RuleType::Linear, Rule::Constant(Deviation::both(0.3 * MM))),
                rule(RuleType::FilletRadius, Rule::Range(vec![(3. * MM, Deviation::both(0.1 * MM)), (6. * MM, Deviation { upper: 0.4 * MM, lower: 0.2 * MM })])),
            ];
        }
        let applied_now = applied(&doc);
        assert!(!applied_now.is_empty());
        assert_eq!(size("Distance", 10. * MM, None).cells(MM, 3, Some(&applied_now)), ["10.000", "±0.300", "10.300", "9.700"]);
        assert_eq!(size("Fillet radius", 5. * MM, None).cells(MM, 3, Some(&applied_now)), ["5.000", "+0.400/-0.200", "5.400", "4.800"]);
        assert_eq!(size("Fillet radius", 8. * MM, None).cells(MM, 3, Some(&applied_now))[1], "--", "beyond the ranges");
        assert_eq!(size("Angle", 1., None).cells(1., 3, Some(&applied_now))[1], "--", "no rule for angles");
        let groups = applied_now.groups(&UnitPrefs::default());
        assert_eq!(groups[0].rows, [(String::new(), "±0.3 mm".to_string())]);
        assert_eq!(groups[1].rows[1], ("Up to 6 mm".to_string(), "+0.4/-0.2 mm".to_string()));
        doc.remove_tab(tab);
        assert_eq!(applied(&doc), AppliedTolerances::Missing);
        assert_eq!(AppliedTolerances::of(&doc, Some("ISO 2768-c")).unwrap().name(), "ISO 2768-c");
        assert_eq!(AppliedTolerances::of(&doc, None), None);
    }

    #[test]
    fn a_precision_rule_goes_by_the_size_s_decimals() {
        let mut rows = [Deviation::default(); 8];
        rows[0] = Deviation::both(0.5 * MM);
        rows[3] = Deviation::both(0.25 * MM);
        let applied = AppliedTolerances::Studio { name: "P".into(), rules: vec![rule(RuleType::Linear, Rule::Precision(rows))], external: false };
        assert_eq!(size("Distance", 0.01, None).cells(MM, 3, Some(&applied))[1], "±0.500");
        assert_eq!(size("Distance", 0.01, Some(2)).cells(MM, 3, Some(&applied))[1], "±0.25");
    }

    #[test]
    fn another_document_s_studio_is_named_by_its_version() {
        let (tab, external) = studio_reference("ext:00ff|00000000000000ab|/a/b|c.noshape").unwrap();
        assert_eq!((tab, external.map(|e| (e.microversion, e.path))), (TabId(0xab), Some(("00ff".into(), "/a/b|c.noshape".into()))));
        assert!(studio_reference("ISO 286").is_none());
    }
}
