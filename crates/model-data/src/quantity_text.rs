//! Onshape's commit rule for number / quantity text (live behaviours.md
//! "Input behaviour", "Sketch dimension display"): a plain number takes the
//! workspace unit (`25` → `25 mm`), a unitless expression in a dimensioned
//! field is wrapped (`10+5` → `(10+5) mm`), anything else is kept as typed.
//! Stored this way, a later change of the workspace units never changes
//! the geometry.

use crate::assembly::{Assembly, MateConnectorRef, PatternKind, RelationType};
use crate::configuration::{ConfigInput, ConfigInputKind, VariableKind};
use crate::document::{Document, TabContent, TabId};
use crate::params::{ParamKind, ParamSpec, ParamValue, ParamValues};
use crate::partstudio::{Feature, PartStudio};
use crate::sketch_feature::CONFIGURED_DIMENSION_PREFIX;
use noshape_units::{Dim, ExprValue, UnitPrefs, VariableScope};
use std::sync::Arc;

/// The unit word typed after a number in a field of dimension `dim`
/// (`mm`, `deg`, `mm^2`), or None for unitless fields.
pub fn unit_word(dim: Dim, prefs: &UnitPrefs) -> Option<String> {
    if dim.is_unitless() {
        return None;
    }
    let part = |sym: &str, e: i8| if e == 1 { sym.to_string() } else { format!("{sym}^{e}") };
    let mut parts = Vec::new();
    if dim.length != 0 {
        parts.push(part(prefs.length.symbol(), dim.length));
    }
    if dim.angle != 0 {
        parts.push(part(prefs.angle.symbol(), dim.angle));
    }
    Some(parts.join("*"))
}

/// A plain number, optionally followed by a unit word: (number text, unit).
/// Onshape's `valueAndUnits` (with `missingLeadingZero` / `extraDecimal`
/// repaired): `-.5`, `5.`, `12.5 mm`, `3in`.
pub fn simple(text: &str) -> Option<(String, Option<String>)> {
    let t = text.trim();
    let split = t.char_indices().find(|(i, c)| !(c.is_ascii_digit() || *c == '.' || (*i == 0 && (*c == '-' || *c == '+')))).map_or(t.len(), |(i, _)| i);
    let (num, rest) = t.split_at(split);
    let unit = rest.trim();
    let digits = num.trim_start_matches(['-', '+']);
    if digits.is_empty() || digits == "." || digits.matches('.').count() > 1 {
        return None;
    }
    // A unit word starts with a letter ("mm", "in^2"); "*5" is an expression.
    if !unit.is_empty() && (!unit.starts_with(|c: char| c.is_ascii_alphabetic()) || !unit.chars().all(|c| c.is_ascii_alphabetic() || c == '^' || c.is_ascii_digit() || c == '*')) {
        return None;
    }
    let sign = if num.starts_with('-') { "-" } else { "" };
    let mut n = digits.to_string();
    if n.starts_with('.') {
        n.insert(0, '0');
    }
    if n.ends_with('.') {
        n.pop();
    }
    Some((format!("{sign}{n}"), (!unit.is_empty()).then(|| unit.to_string())))
}

/// The text a commit leaves in a field of dimension `dim` (see the module
/// doc). Text that doesn't evaluate is left as typed (the field shows it
/// invalid).
pub fn commit_text(text: &str, dim: Dim, prefs: &UnitPrefs, scope: &dyn VariableScope) -> String {
    // A comma-decimal "1,5" (Preferences › Decimal format) is a plain number
    // too (as `variable_table::with_workspace_unit`).
    let text = noshape_units::delocalize(text);
    let t = text.trim();
    if t.is_empty() {
        return String::new();
    }
    let word = unit_word(dim, prefs);
    if let Some((num, unit)) = simple(t) {
        return match (unit, word) {
            (Some(u), _) => format!("{num} {u}"),
            (None, Some(w)) => format!("{num} {w}"),
            (None, None) => num,
        };
    }
    // An expression: one evaluating to a bare number gets the unit around it.
    match (word, noshape_units::evaluate(t, scope)) {
        (Some(w), Ok(q)) if q.is_unitless() => format!("({t}) {w}"),
        _ => t.to_string(),
    }
}

/// Unit kind of a sketch dimension's typed value.
fn sketch_dimension_dim(k: &noshape_sketch::ConstraintKind) -> Dim {
    use noshape_sketch::ConstraintKind as K;
    match k {
        K::Angle { .. } | K::ArcAngle { .. } => Dim::ANGLE,
        K::Rho { .. } => Dim::UNITLESS,
        _ => Dim::LENGTH,
    }
}

/// Before the workspace units change from `old`: every length and angle whose text has no unit (`25`, `10+5`; older
/// documents and the agent API stored them so) gets the unit it was evaluated in, so that nothing changes its size (live
/// adds the unit when a value is committed, so in Onshape it never does). Returns the tabs that changed.
pub fn pin_units(doc: &mut Document, old: &UnitPrefs) -> Vec<TabId> {
    let pin = Pin { old };
    let mut changed = Vec::new();
    for tab in &mut doc.tabs {
        let any = match &mut tab.content {
            TabContent::PartStudio(ps) => pin.studio(ps),
            TabContent::Assembly(a) => pin.assembly(a),
            _ => false,
        };
        if any {
            changed.push(tab.id);
        }
    }
    changed
}

/// Each method: whether anything had no unit.
struct Pin<'a> {
    old: &'a UnitPrefs,
}

impl Pin<'_> {
    fn expr(&self, e: &mut ExprValue, dim: Dim) -> bool {
        let pinned = commit_text(&e.text, dim, self.old, &noshape_units::EmptyScope);
        if pinned.is_empty() || pinned == e.text {
            return false;
        }
        *e = ExprValue::new(pinned);
        true
    }

    fn all<'e>(&self, list: impl IntoIterator<Item = &'e mut ExprValue>, dim: Dim) -> bool {
        list.into_iter().fold(false, |any, e| self.expr(e, dim) | any)
    }

    fn params(&self, specs: &[ParamSpec], values: &mut ParamValues) -> bool {
        let mut any = false;
        for s in specs {
            any |= match (&s.kind, values.0.get_mut(s.id)) {
                (ParamKind::Num(n), Some(ParamValue::Expr(e))) => self.expr(e, n.kind.dim()),
                (ParamKind::Array { item, .. }, Some(ParamValue::Array(list))) => list.iter_mut().fold(false, |any, v| self.params(item, v) | any),
                _ => false,
            };
        }
        any
    }

    fn feature(&self, f: &mut Feature) -> bool {
        let own = f.feature_type().is_some_and(|t| self.params(&t.params, &mut f.params));
        let sketch = match f.params.0.get_mut("sketch") {
            Some(ParamValue::Sketch(data)) => pin_sketch_data(Arc::make_mut(data), self.old) > 0,
            _ => false,
        };
        f.sub_features.iter_mut().fold(own | sketch, |any, f| self.feature(f) | any)
    }

    fn inputs(&self, inputs: &mut [ConfigInput]) -> bool {
        inputs.iter_mut().fold(false, |any, i| match &mut i.kind {
            ConfigInputKind::Variable { kind, default, min, max } => {
                let dim = match kind {
                    VariableKind::Length => Dim::LENGTH,
                    VariableKind::Angle => Dim::ANGLE,
                    VariableKind::Integer | VariableKind::Real | VariableKind::Text => return any,
                };
                self.all(std::iter::once(default).chain(min).chain(max), dim) | any
            }
            _ => any,
        })
    }

    fn studio(&self, ps: &mut PartStudio) -> bool {
        let mut any = ps.features.iter_mut().fold(false, |any, f| self.feature(f) | any);
        any |= self.inputs(&mut ps.configuration.inputs);
        for c in &mut ps.configuration.configured {
            let Some(dim) = ps.features.iter().find(|f| f.id == c.feature).and_then(|f| param_dim(f, &c.param)) else { continue };
            any |= self.cells(c.values.values_mut(), dim);
        }
        any
    }

    fn cells<'e>(&self, values: impl Iterator<Item = &'e mut ParamValue>, dim: Dim) -> bool {
        self.all(values.filter_map(|v| if let ParamValue::Expr(e) = v { Some(e) } else { None }), dim)
    }

    fn connector(&self, c: &mut MateConnectorRef) -> bool {
        c.moved.as_mut().is_some_and(|m| self.all(m.translation.iter_mut().flatten(), Dim::LENGTH) | self.all(&mut m.rotation, Dim::ANGLE))
    }

    fn assembly(&self, a: &mut Assembly) -> bool {
        let mut any = self.inputs(&mut a.configuration.inputs);
        for m in &mut a.mates {
            any |= self.all([&mut m.offset_x, &mut m.offset_y, &mut m.offset_z].into_iter().flatten(), Dim::LENGTH) | self.all(&mut m.rotation, Dim::ANGLE);
            for (axis, l) in &mut m.limits {
                any |= self.all(l.min.iter_mut().chain(&mut l.max), limit_dim(axis));
            }
            any |= [&mut m.a, &mut m.b].into_iter().chain(&mut m.extra).fold(false, |any, c| self.connector(c) | any);
        }
        for c in &mut a.connectors {
            any |= self.all(c.translation.iter_mut().flatten(), Dim::LENGTH) | self.all(&mut c.rotation, Dim::ANGLE) | self.connector(&mut c.on);
        }
        for r in a.relations.iter_mut().filter(|r| matches!(r.relation_type, RelationType::Screw | RelationType::RackAndPinion)) {
            any |= self.expr(&mut r.ratio, Dim::LENGTH);
        }
        for p in &mut a.patterns {
            any |= match &mut p.kind {
                PatternKind::Linear { distance, second, third, .. } => self.all(std::iter::once(distance).chain(second.iter_mut().map(|d| &mut d.distance)).chain(third.iter_mut().map(|d| &mut d.distance)), Dim::LENGTH),
                PatternKind::Circular { angle, .. } => self.expr(angle, Dim::ANGLE),
                _ => false,
            };
        }
        for c in &mut a.configuration.configured {
            if let Some(dim) = crate::assembly::config::param_dim(&c.param) {
                any |= self.cells(c.values.values_mut(), dim);
            }
        }
        any
    }
}

/// The unit kind of a mate limit: rotations (`rz`, the ball's `cone`) are angles, translations lengths.
pub fn limit_dim(axis: &str) -> Dim {
    if matches!(axis, "rz" | "cone") { Dim::ANGLE } else { Dim::LENGTH }
}

/// Unit kind of a feature's parameter, or of the sketch dimension a configured one is; None: no number.
pub fn param_dim(f: &Feature, param: &str) -> Option<Dim> {
    if let Some(id) = param.strip_prefix(CONFIGURED_DIMENSION_PREFIX) {
        let Some(ParamValue::Sketch(data)) = f.params.get("sketch") else { return None };
        return Some(sketch_dimension_dim(&data.sketch.constraint(noshape_sketch::ConstraintId(id.parse().ok()?))?.kind));
    }
    match &f.feature_type()?.params.iter().find(|s| s.id == param)?.kind {
        ParamKind::Num(n) => Some(n.kind.dim()),
        _ => None,
    }
}

/// [`pin_units`] for one sketch (also an open sketch's draft):
/// returns how many dimension texts got `old`'s unit.
pub fn pin_sketch_data(data: &mut crate::sketch_feature::SketchData, old: &UnitPrefs) -> usize {
    let mut n = 0;
    for (cid, e) in data.dimension_exprs.iter_mut() {
        let Some(c) = data.sketch.constraint(noshape_sketch::ConstraintId(*cid)) else { continue };
        let pinned = commit_text(&e.text, sketch_dimension_dim(&c.kind), old, &noshape_units::EmptyScope);
        if !pinned.is_empty() && pinned != e.text {
            *e = ExprValue::new(pinned);
            n += 1;
        }
    }
    // A spacing without a dimension while its pattern has one instance that way.
    for e in data.patterns.iter_mut().flat_map(|p| [&mut p.texts.distance, &mut p.texts.second_distance]).flatten() {
        let pinned = commit_text(&e.text, Dim::LENGTH, old, &noshape_units::EmptyScope);
        if !pinned.is_empty() && pinned != e.text {
            *e = ExprValue::new(pinned);
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    /// qa4 DIM-EXPR-UNIT: "2*5" is an expression, wrapped as "(2*5) mm".
    #[test]
    fn bare_expressions_get_the_unit_around_them() {
        let prefs = UnitPrefs::default();
        let scope = noshape_units::EmptyScope;
        assert_eq!(simple("2*5"), None);
        assert_eq!(simple("2 mm^2"), Some(("2".into(), Some("mm^2".into()))));
        assert_eq!(commit_text("2*5", Dim::LENGTH, &prefs, &scope), "(2*5) mm");
        assert_eq!(commit_text("2", Dim::LENGTH, &prefs, &scope), "2 mm");
        assert_eq!(commit_text("1 in", Dim::LENGTH, &prefs, &scope), "1 in");
    }
}
