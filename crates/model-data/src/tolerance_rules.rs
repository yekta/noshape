//! A Variable Studio's default tolerances: per kind of size, a rule that says how much a Default size may be off.

use crate::annotations::{Characteristic, PRECISION_STANDARD, ToleranceGroup, default_tolerance, default_tolerance_groups};
use crate::document::{Document, TabContent, TabId};
use crate::variables::ExternalStudio;
use noshape_units::{Dim, UnitPrefs};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// What a rule applies to, in the order of the editor's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RuleType {
    Linear,
    Angular,
    ChamferAngle,
    ChamferDistance,
    FilletRadius,
    /// Sizes a custom feature puts in a class of its own.
    CustomLinear,
    CustomAngular,
}

impl RuleType {
    pub const NAMED: [RuleType; 5] = [RuleType::Linear, RuleType::Angular, RuleType::ChamferAngle, RuleType::ChamferDistance, RuleType::FilletRadius];

    pub fn title(self) -> &'static str {
        match self {
            RuleType::Linear => "Linear tolerances",
            RuleType::Angular => "Angular tolerances",
            RuleType::ChamferAngle => "Chamfer angles",
            RuleType::ChamferDistance => "Chamfer distances",
            RuleType::FilletRadius => "Fillet radii",
            RuleType::CustomLinear | RuleType::CustomAngular => "Custom class",
        }
    }

    pub fn is_custom(self) -> bool {
        matches!(self, RuleType::CustomLinear | RuleType::CustomAngular)
    }

    pub fn is_angle(self) -> bool {
        matches!(self, RuleType::Angular | RuleType::ChamferAngle | RuleType::CustomAngular)
    }

    pub fn dim(self) -> Dim {
        if self.is_angle() { Dim::ANGLE } else { Dim::LENGTH }
    }

    /// The types that hold for a size, the first with a rule counts: a chamfer's distance and a fillet's radius go by
    /// the linear rule where they have none of their own, a chamfer's angle by none.
    fn of(c: &Characteristic) -> &'static [RuleType] {
        match c.kind {
            "Fillet radius" => &[RuleType::FilletRadius, RuleType::Linear],
            "Chamfer distance" => &[RuleType::ChamferDistance, RuleType::Linear],
            "Chamfer angle" => &[RuleType::ChamferAngle],
            "Angle" => &[RuleType::Angular],
            _ => &[RuleType::Linear],
        }
    }
}

/// A custom class: its name, and the id a custom feature gives its sizes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToleranceClass {
    pub name: String,
    pub id: String,
}

impl Default for ToleranceClass {
    fn default() -> Self {
        Self { name: "Untitled".into(), id: "untitled".into() }
    }
}

/// What is added to a size's nominal value for its largest and its smallest (SI).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deviation {
    pub upper: f64,
    pub lower: f64,
}

impl Deviation {
    pub fn both(value: f64) -> Self {
        Self { upper: value, lower: -value }
    }

    pub fn is_symmetrical(self) -> bool {
        self.upper == -self.lower && self.upper >= 0.
    }

    /// "±0.3 mm", "0.3 mm / -0.1 mm".
    pub fn text(self, dim: Dim, units: &UnitPrefs) -> String {
        let n = |v: f64| short_number(v / units.si_factor(dim)) + &unit_text(dim, units);
        if self.is_symmetrical() { format!("±{}", n(self.upper)) } else { format!("{} / {}", n(self.upper), n(self.lower)) }
    }
}

/// The decimals a Precision rule tells apart.
pub const PRECISIONS: [&str; 8] = ["Workspace precision", "X", "X.X", "X.XX", "X.XXX", "X.XXXX", "X.XXXXX", "X.XXXXXX"];

/// The sizes (SI) a Range rule's row holds for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Sizes {
    UpTo(f64),
    Over(f64),
}

impl Sizes {
    pub fn title(self) -> &'static str {
        match self {
            Sizes::UpTo(_) => "Up to",
            Sizes::Over(_) => "Over",
        }
    }

    pub fn limit(self) -> f64 {
        match self {
            Sizes::UpTo(v) | Sizes::Over(v) => v,
        }
    }

    /// Up to from the smallest, then Over.
    fn order(&self, other: &Self) -> std::cmp::Ordering {
        let over = |s: &Self| matches!(s, Sizes::Over(_));
        over(self).cmp(&over(other)).then(self.limit().total_cmp(&other.limit()))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Rule {
    Constant(Deviation),
    /// One for each of [`PRECISIONS`].
    Precision([Deviation; 8]),
    Range(Vec<(Sizes, Deviation)>),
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
            Rule::Range(rows) => {
                let within = |limit: f64| nominal.abs() <= limit + 1e-12;
                let by_limit = |a: &&(Sizes, Deviation), b: &&(Sizes, Deviation)| a.0.limit().total_cmp(&b.0.limit());
                let up_to = rows.iter().filter(|(s, _)| matches!(s, Sizes::UpTo(v) if within(*v))).min_by(by_limit);
                up_to.or_else(|| rows.iter().filter(|(s, _)| matches!(s, Sizes::Over(v) if !within(*v))).max_by(by_limit)).map(|(_, d)| *d)
            }
        }
    }

    /// The rule's rows as the Default tolerances section lists them.
    pub fn rows(&self, kind: RuleType, units: &UnitPrefs) -> Vec<(String, String)> {
        let dim = kind.dim();
        match self {
            Rule::Constant(d) => vec![(String::new(), d.text(dim, units))],
            Rule::Precision(rows) => PRECISIONS.iter().zip(rows).map(|(name, d)| (name.to_string(), d.text(dim, units))).collect(),
            Rule::Range(rows) => rows.iter().map(|(s, d)| (format!("{} {}{}", s.title(), short_number(s.limit() / units.si_factor(dim)), unit_text(dim, units)), d.text(dim, units))).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToleranceRule {
    pub kind: RuleType,
    /// A custom type's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<ToleranceClass>,
    pub rule: Rule,
}

impl ToleranceRule {
    pub fn title(&self) -> Cow<'static, str> {
        self.class.as_ref().map_or(Cow::Borrowed(self.kind.title()), |c| Cow::Owned(c.name.clone()))
    }
}

/// Rules as a Variable Studio keeps them: by type, a Range's rows by size.
pub fn sorted(mut rules: Vec<ToleranceRule>) -> Vec<ToleranceRule> {
    rules.sort_by_key(|r| r.kind);
    for r in &mut rules {
        if let Rule::Range(rows) = &mut r.rule {
            rows.sort_by(|a, b| a.0.order(&b.0));
        }
    }
    rules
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
            Self::Studio { rules, .. } => {
                let own = RuleType::of(c).iter().find_map(|kind| rules.iter().find(|r| r.kind == *kind))?;
                own.rule.deviation(c.nominal, c.tolerance.precision)
            }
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
        let dim = if matches!(kind, "Angle" | "Chamfer angle") { Dim::ANGLE } else { Dim::LENGTH };
        Characteristic { feature: crate::reference::FeatureId(1), param: "depth".into(), kind, dim, nominal, tolerance, rolled_back: false }
    }

    fn rule(kind: RuleType, rule: Rule) -> ToleranceRule {
        ToleranceRule { kind, class: None, rule }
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
                rule(RuleType::FilletRadius, Rule::Range(vec![(Sizes::UpTo(3. * MM), Deviation::both(0.1 * MM)), (Sizes::UpTo(6. * MM), Deviation { upper: 0.4 * MM, lower: -0.2 * MM })])),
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
        assert_eq!(groups[1].rows[1], ("Up to 6 mm".to_string(), "0.4 mm / -0.2 mm".to_string()));
        doc.remove_tab(tab);
        assert_eq!(applied(&doc), AppliedTolerances::Missing);
        assert_eq!(AppliedTolerances::of(&doc, Some("ISO 2768-c")).unwrap().name(), "ISO 2768-c");
        assert_eq!(AppliedTolerances::of(&doc, None), None);
    }

    fn cell(applied: &AppliedTolerances, kind: &'static str, nominal: f64) -> String {
        let factor = if matches!(kind, "Angle" | "Chamfer angle") { 1f64.to_radians() } else { MM };
        size(kind, nominal * factor, None).cells(factor, 3, Some(applied))[1].clone()
    }

    fn studio(rules: Vec<ToleranceRule>) -> AppliedTolerances {
        AppliedTolerances::Studio { name: "P".into(), rules, external: false }
    }

    #[test]
    fn a_chamfer_goes_by_its_own_rule_and_its_distance_by_the_linear_one() {
        let linear = rule(RuleType::Linear, Rule::Constant(Deviation::both(0.3 * MM)));
        let angular = rule(RuleType::Angular, Rule::Constant(Deviation::both(1f64.to_radians())));
        let applied = studio(vec![linear.clone(), angular]);
        assert_eq!((cell(&applied, "Chamfer distance", 1.2), cell(&applied, "Fillet radius", 3.)), ("±0.300".into(), "±0.300".into()));
        assert_eq!(cell(&applied, "Chamfer angle", 40.), "--");
        let applied = studio(vec![
            linear,
            rule(RuleType::ChamferAngle, Rule::Constant(Deviation::both(2f64.to_radians()))),
            rule(RuleType::ChamferDistance, Rule::Constant(Deviation::both(0.7 * MM))),
        ]);
        assert_eq!(["Chamfer angle", "Chamfer distance", "Fillet radius", "Distance"].map(|k| cell(&applied, k, 3.)), ["±2.000", "±0.700", "±0.300", "±0.300"]);
        let iso = AppliedTolerances::Standard("ISO 2768-c".into());
        assert_eq!([1.2, 1.5, 2.5].map(|v| cell(&iso, "Chamfer distance", v)), ["±0.400"; 3]);
        assert_eq!((cell(&iso, "Chamfer angle", 40.), cell(&iso, "Angle", 90.)), ("±1.500".into(), "±1.000".into()));
        assert_eq!(cell(&AppliedTolerances::Standard(PRECISION_STANDARD.into()), "Chamfer angle", 40.), "±5.000");
    }

    #[test]
    fn both_deviations_keep_their_sign() {
        let units = UnitPrefs::default();
        let text = |upper: f64, lower: f64| Deviation { upper: upper * MM, lower: lower * MM }.text(Dim::LENGTH, &units);
        assert_eq!((text(0.3, 0.1), text(0.3, -0.1), text(0.3, -0.3)), ("0.3 mm / 0.1 mm".into(), "0.3 mm / -0.1 mm".into(), "±0.3 mm".into()));
        assert_eq!(Deviation::default().text(Dim::LENGTH, &units), "±0 mm");
        let applied = studio(vec![rule(RuleType::Linear, Rule::Constant(Deviation { upper: 0.3 * MM, lower: 0.1 * MM }))]);
        assert_eq!(size("Distance", 60. * MM, None).cells(MM, 3, Some(&applied)), ["60.000", "+0.300/+0.100", "60.300", "60.100"]);
    }

    #[test]
    fn a_range_takes_the_nearest_limit_and_is_kept_by_size() {
        let row = |sizes: fn(f64) -> Sizes, limit: f64, off: f64| (sizes(limit * MM), Deviation::both(off * MM));
        let rows = vec![row(Sizes::Over, 100., 0.9), row(Sizes::UpTo, 50., 0.5), row(Sizes::UpTo, 10., 0.1)];
        let rules = sorted(vec![rule(RuleType::FilletRadius, Rule::Range(rows.clone())), rule(RuleType::Linear, Rule::Range(rows))]);
        assert_eq!(rules.iter().map(|r| r.kind).collect::<Vec<_>>(), [RuleType::Linear, RuleType::FilletRadius]);
        assert_eq!(rules[0].rule.rows(RuleType::Linear, &UnitPrefs::default()).into_iter().map(|r| r.0).collect::<Vec<_>>(), ["Up to 10 mm", "Up to 50 mm", "Over 100 mm"]);
        let applied = studio(rules);
        assert_eq!([3., 10., 25., 60., 100., 120.].map(|v| cell(&applied, "Distance", v)), ["±0.100", "±0.100", "±0.500", "--", "--", "±0.900"]);
    }

    #[test]
    fn a_precision_rule_goes_by_the_size_s_decimals() {
        let mut rows = [Deviation::default(); 8];
        rows[0] = Deviation::both(0.5 * MM);
        rows[3] = Deviation::both(0.25 * MM);
        let applied = studio(vec![rule(RuleType::Linear, Rule::Precision(rows))]);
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
