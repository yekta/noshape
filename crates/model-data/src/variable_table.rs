//! The Part Studio's own Variable table (Help PartStudio__variable_table):
//! its rows are the studio's Variable features with valid names; the table
//! creates, renames and edits them. The inline "Create variable" popup of a
//! numeric field creates them too.

use crate::configuration::{ConfigValues, FS_KEYWORDS};
use crate::params::{ParamValue, ParamValues};
use crate::partstudio::{Feature, PartStudio};
use crate::reference::FeatureId;
use noshape_units::{ExprValue, UnitPrefs};

/// One row of the table.
#[derive(Clone, Debug, PartialEq)]
pub struct VarRow {
    pub feature: FeatureId,
    pub name: String,
    /// `LENGTH`, `ANGLE`, `NUMBER` or `ANY`; `MEASURED` or `TABLE` for the
    /// Measured and From import modes.
    pub kind: String,
    /// The value expression as typed.
    pub value: String,
    /// The Description as typed; an expression after "Convert to
    /// expression" (a text becomes the literal `"text"`).
    pub description: String,
    pub description_expr: bool,
}

/// Why a name was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    /// Not a FeatureScript identifier (Help: a letter or underscore, then
    /// letters, digits or underscores, no spaces).
    Invalid,
    /// Another variable of the table has it ("the variable is not
    /// overwritten").
    Duplicate,
}

/// A FeatureScript identifier that isn't a reserved word.
pub fn is_identifier(s: &str) -> bool {
    identifier_shaped(s) && !FS_KEYWORDS.contains(&s)
}

/// A letter or underscore, then letters, digits or underscores; reserved words included (an existing `#do` or `#type`
/// is listed, edited and referenced: live c2-config-parts-screws, qa VARIABLE-KEYWORD-NAMES).
fn identifier_shaped(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// The value parameter of a variable type.
pub fn value_param(kind: &str) -> &'static str {
    match kind {
        "ANGLE" => "angleValue",
        "NUMBER" => "numberValue",
        "ANY" => "anyValue",
        _ => "lengthValue",
    }
}

/// A new variable's value (Variable Studio, live document/10–16: Length,
/// 0 in the document unit).
pub fn default_value(kind: &str, units: &UnitPrefs) -> String {
    match kind {
        "LENGTH" => format!("0 {}", units.length.symbol()),
        "ANGLE" => format!("0 {}", units.angle.symbol()),
        _ => "0".into(),
    }
}

fn kind_of(f: &Feature) -> String {
    if let Some(ParamValue::Enum(m)) = f.params.get("mode")
        && (m == "MEASURED" || m == "TABLE")
    {
        return m.clone();
    }
    match f.params.get("variableType") {
        Some(ParamValue::Enum(k)) => k.clone(),
        _ => "LENGTH".into(),
    }
}

fn value_text(f: &Feature, kind: &str) -> String {
    match f.params.get(value_param(kind)) {
        Some(ParamValue::Expr(e)) => e.text.clone(),
        Some(ParamValue::Text(t)) => t.clone(),
        _ => String::new(),
    }
}

/// The table's rows, in feature order (Help: Variable features whose name
/// isn't shaped as a FeatureScript identifier don't appear; reserved words do).
pub fn rows(ps: &PartStudio) -> Vec<VarRow> {
    ps.features
        .iter()
        .filter(|f| f.type_id == "assignVariable")
        .filter_map(|f| {
            let name = f.params.text("name").trim().trim_start_matches('#').to_string();
            identifier_shaped(&name).then(|| {
                let kind = kind_of(f);
                let (description, description_expr) = match f.params.get("description") {
                    Some(ParamValue::Expr(e)) => (e.text.clone(), true),
                    Some(ParamValue::Text(t)) => (t.clone(), false),
                    _ => (String::new(), false),
                };
                VarRow { feature: f.id, value: value_text(f, &kind), description, description_expr, name, kind }
            })
        })
        .collect()
}

/// The rows the panel lists: only variables before the rollback bar (live
/// 10-20 o).
pub fn active_rows(ps: &PartStudio) -> Vec<VarRow> {
    let end = ps.rollback.unwrap_or(usize::MAX);
    rows(ps).into_iter().filter(|r| ps.index_of(r.feature).is_some_and(|i| i < end)).collect()
}

/// The rows in a configuration: a configured variable shows that configuration's value (live speed reference 11-20:
/// c2-config-parts-screws' #do reads and edits M4's 4 mm).
pub fn rows_in(ps: &PartStudio, values: &ConfigValues) -> Vec<VarRow> {
    configured_values(ps, rows(ps), values)
}

/// [`active_rows`] in a configuration ([`rows_in`]).
pub fn active_rows_in(ps: &PartStudio, values: &ConfigValues) -> Vec<VarRow> {
    configured_values(ps, active_rows(ps), values)
}

fn configured_values(ps: &PartStudio, mut rows: Vec<VarRow>, values: &ConfigValues) -> Vec<VarRow> {
    for r in &mut rows {
        if let Some(f) = ps.features.iter().find(|f| f.id == r.feature)
            && ps.configuration.configured.iter().any(|c| c.feature == r.feature)
        {
            r.value = value_text(&ps.configuration.for_editing(f, values), &r.kind);
        }
    }
    rows
}

/// `rows` with `draft`, an open Variable dialog's feature, in place of its committed self: the table follows the value
/// the dialog applied before ✓ (live var29-variable-table-edit: #width 20 mm on Enter).
pub fn with_draft(mut rows: Vec<VarRow>, draft: &Feature) -> Vec<VarRow> {
    for r in rows.iter_mut().filter(|r| r.feature == draft.id) {
        r.value = value_text(draft, &r.kind);
    }
    rows
}

/// The add row's name: a taken one gets `_0`, `_1`, … (live: `height` when
/// `height` exists is created as `height_0`, with the info "Renamed some new
/// variables to avoid name conflicts.").
pub fn unique_name(ps: &PartStudio, name: &str) -> String {
    let name = name.trim().trim_start_matches('#');
    if !taken(ps, name, None) {
        return name.to_string();
    }
    (0..).map(|i| format!("{name}_{i}")).find(|n| !taken(ps, n, None)).unwrap_or_default()
}

fn taken(ps: &PartStudio, name: &str, except: Option<FeatureId>) -> bool {
    rows(ps).iter().any(|r| r.name == name && Some(r.feature) != except)
}

/// Create a Variable feature `#name = value` at feature index `at` (the
/// inline popup and the table while a feature is edited: before that feature) or, with `None`, at the
/// rollback bar (the table).
pub fn create(ps: &mut PartStudio, name: &str, kind: &str, value: &str, description: &str, at: Option<usize>, units: &UnitPrefs) -> Result<FeatureId, NameError> {
    create_feature(ps, name, kind, value, description, at, units, false)
}

/// [`create`] for a name an earlier Variable feature already assigns: the
/// new `#name = value` redefines it from there on, as the Variable dialog
/// allows (live, parity workflow-variable-studios 13; the agent API's
/// variable_create).
pub fn redefine(ps: &mut PartStudio, name: &str, kind: &str, value: &str, description: &str, at: Option<usize>, units: &UnitPrefs) -> Result<FeatureId, NameError> {
    create_feature(ps, name, kind, value, description, at, units, true)
}

#[allow(clippy::too_many_arguments)]
fn create_feature(ps: &mut PartStudio, name: &str, kind: &str, value: &str, description: &str, at: Option<usize>, units: &UnitPrefs, redefine: bool) -> Result<FeatureId, NameError> {
    let name = name.trim().trim_start_matches('#');
    if !is_identifier(name) {
        return Err(NameError::Invalid);
    }
    if !redefine && taken(ps, name, None) {
        return Err(NameError::Duplicate);
    }
    let Some(mut f) = ps.new_feature("assignVariable", units) else { return Err(NameError::Invalid) };
    f.params.set("mode", ParamValue::Enum("ASSIGNED".into()));
    f.params.set("variableType", ParamValue::Enum(kind.to_string()));
    f.params.set("name", ParamValue::Text(name.to_string()));
    set_value_param(&mut f, kind, value);
    f.params.set("description", ParamValue::Text(description.to_string()));
    let id = f.id;
    match at {
        None => {
            ps.insert_at_rollback(f);
        }
        Some(i) => {
            let i = i.min(ps.features.len());
            if i < ps.features.len() {
                ps.keep_made_order();
            }
            ps.features.insert(i, f);
            // (A new feature drafted at the bar: the variable is above both.)
            if let Some(r) = ps.rollback
                && i <= r
            {
                ps.rollback = Some(r + 1);
            }
        }
    }
    Ok(id)
}

fn set_value_param(f: &mut Feature, kind: &str, value: &str) {
    let p = value_param(kind);
    let v = if kind == "ANY" { ParamValue::Text(value.to_string()) } else { ParamValue::Expr(ExprValue::new(value)) };
    f.params.set(p, v);
}

/// `#old` → `#new` in an expression (whole names only).
pub fn rename_in_expr(text: &str, old: &str, new: &str) -> String {
    let needle = format!("#{old}");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(&needle) {
        let after = &rest[i + needle.len()..];
        let whole = !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        out.push_str(&rest[..i]);
        if whole {
            out.push('#');
            out.push_str(new);
        } else {
            out.push_str(&needle);
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// `#old` → `#new` in one parameter value: an expression, every item of an array parameter, a sketch's dimensions.
pub fn rename_in_param(v: &mut ParamValue, old: &str, new: &str) {
    let fix = |e: &mut ExprValue| {
        if e.text.contains(&format!("#{old}")) {
            *e = ExprValue::new(rename_in_expr(&e.text, old, new));
        }
    };
    match v {
        ParamValue::Expr(e) => fix(e),
        ParamValue::Array(items) => {
            for item in items {
                for v in item.0.values_mut() {
                    rename_in_param(v, old, new);
                }
            }
        }
        // (A sketch without the name stays shared.)
        ParamValue::Sketch(data) if data.dimension_exprs.values().any(|e| e.text.contains(&format!("#{old}"))) => {
            std::sync::Arc::make_mut(data).dimension_exprs.values_mut().for_each(fix)
        }
        _ => {}
    }
}

/// A text of an open draft that took its variable's new name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renamed {
    /// The parameter's path (`depth`, `items.0.depth`).
    pub path: String,
    pub old: String,
    pub new: String,
}

/// The stored feature went from `was` to `now` under an open draft of it: what the draft still has as stored takes the
/// variables' new names, what was typed in it stays (live hm1229-var-renopened: ✓ of an untouched Extrude keeps "#b",
/// "#b/2" typed there is an error once b is c).
pub fn take_renames(draft: &mut Feature, was: &Feature, now: &Feature) -> Vec<Renamed> {
    let mut taken = Vec::new();
    take_param_renames(&mut draft.params, &was.params, &now.params, "", &mut taken);
    if let (Some(d), Some(w), Some(n)) = (&mut draft.suppression_expr, &was.suppression_expr, &now.suppression_expr)
        && d == w
        && only_names_differ(w, n)
    {
        *d = n.clone();
        taken.push(Renamed { path: String::new(), old: w.clone(), new: n.clone() });
    }
    if draft.type_id == "assignVariable" {
        let (w, n) = (was.params.text("name").to_string(), now.params.text("name").to_string());
        if w != n && draft.params.text("name") == w {
            draft.params.set("name", ParamValue::Text(n.clone()));
            taken.push(Renamed { path: "name".into(), old: w, new: n });
        }
    }
    taken
}

/// [`take_renames`] of a list of values, `at` before their paths.
pub fn take_param_renames(draft: &mut ParamValues, was: &ParamValues, now: &ParamValues, at: &str, taken: &mut Vec<Renamed>) {
    for (id, v) in draft.0.iter_mut() {
        let (Some(w), Some(n)) = (was.get(id), now.get(id)) else { continue };
        let path = format!("{at}{id}");
        match (v, w, n) {
            (ParamValue::Expr(d), ParamValue::Expr(w), ParamValue::Expr(n)) => take_expr_rename(d, w, n, &path, taken),
            (ParamValue::Array(d), ParamValue::Array(w), ParamValue::Array(n)) if d.len() == w.len() && w.len() == n.len() => {
                for (k, ((d, w), n)) in d.iter_mut().zip(w).zip(n).enumerate() {
                    take_param_renames(d, w, n, &format!("{path}.{k}."), taken);
                }
            }
            (ParamValue::Sketch(d), ParamValue::Sketch(w), ParamValue::Sketch(n)) if !std::sync::Arc::ptr_eq(w, n) => {
                for (id, n) in &n.dimension_exprs {
                    let Some(w) = w.dimension_exprs.get(id).filter(|w| w.text != n.text) else { continue };
                    if d.dimension_exprs.get(id).is_some_and(|d| d.text == w.text)
                        && let Some(d) = std::sync::Arc::make_mut(d).dimension_exprs.get_mut(id)
                    {
                        take_expr_rename(d, w, n, &path, taken);
                    }
                }
            }
            _ => {}
        }
    }
}

fn take_expr_rename(draft: &mut ExprValue, was: &ExprValue, now: &ExprValue, path: &str, taken: &mut Vec<Renamed>) {
    if draft.text != was.text || !only_names_differ(&was.text, &now.text) {
        return;
    }
    *draft = now.clone();
    taken.push(Renamed { path: path.to_string(), old: was.text.clone(), new: now.text.clone() });
}

/// Whether two expressions differ in the names of their variables alone.
fn only_names_differ(a: &str, b: &str) -> bool {
    let nameless = |t: &str| {
        let mut parts = t.split('#');
        let first = parts.next().unwrap_or_default().to_string();
        let rest = parts.map(|p| p.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').to_string());
        std::iter::once(first).chain(rest).collect::<Vec<_>>()
    };
    a != b && nameless(a) == nameless(b)
}

/// `#old` → `#new` in every expression of a Part Studio: feature parameters (array items and sketch dimensions
/// included), suppression expressions, configured values.
pub fn rename_refs(ps: &mut PartStudio, old: &str, new: &str) {
    let fix = |v: &mut ParamValue| rename_in_param(v, old, new);
    for f in &mut ps.features {
        for v in f.params.0.values_mut() {
            fix(v);
        }
        if let Some(e) = &mut f.suppression_expr {
            *e = rename_in_expr(e, old, new);
        }
    }
    for c in &mut ps.configuration.configured {
        for v in c.values.values_mut() {
            fix(v);
        }
    }
}

/// Rename a variable; every feature (and configured value) that refers to
/// it follows (Help: "all Features that refer to the variable will be
/// updated").
pub fn rename(ps: &mut PartStudio, feature: FeatureId, new: &str) -> Result<(), NameError> {
    let new = new.trim().trim_start_matches('#');
    if !is_identifier(new) {
        return Err(NameError::Invalid);
    }
    if taken(ps, new, Some(feature)) {
        return Err(NameError::Duplicate);
    }
    let Some(f) = ps.feature(feature) else { return Ok(()) };
    let old = f.params.text("name").trim().trim_start_matches('#').to_string();
    rename_refs(ps, &old, new);
    if let Some(f) = ps.features.iter_mut().find(|f| f.id == feature) {
        f.params.set("name", ParamValue::Text(new.to_string()));
    }
    Ok(())
}

/// Variable type ▾: the new type keeps the value text when it was already
/// set for that type, else gets the type's default.
pub fn set_kind(ps: &mut PartStudio, feature: FeatureId, kind: &str, units: &UnitPrefs) {
    if let Some(f) = ps.features.iter_mut().find(|f| f.id == feature) {
        // Measured / From import are the feature's other modes (tabs
        // Assigned | Measured | From import).
        if kind == "MEASURED" || kind == "TABLE" {
            f.params.set("mode", ParamValue::Enum(kind.to_string()));
            return;
        }
        f.params.set("mode", ParamValue::Enum("ASSIGNED".into()));
        f.params.set("variableType", ParamValue::Enum(kind.to_string()));
        if value_text(f, kind).is_empty() {
            set_value_param(f, kind, &default_value(kind, units));
        }
    }
}

/// The Value cell. A bare number in a Length or Angle row takes the
/// workspace unit (live: `5` + Enter is rewritten to `5 mm`).
pub fn set_value(ps: &mut PartStudio, feature: FeatureId, value: &str, units: &UnitPrefs) {
    if let Some(f) = ps.features.iter_mut().find(|f| f.id == feature) {
        let kind = kind_of(f);
        let value = with_workspace_unit(&kind, value, units);
        set_value_param(f, &kind, &value);
    }
}

/// The Value cell in a configuration: a configured variable's value goes to that configuration's row, as its dialog's.
pub fn set_value_in(ps: &mut PartStudio, feature: FeatureId, value: &str, units: &UnitPrefs, values: &ConfigValues) {
    let Some(base) = ps.features.iter().find(|f| f.id == feature).cloned() else { return };
    let mut edited = ps.configuration.for_editing(&base, values);
    let kind = kind_of(&edited);
    set_value_param(&mut edited, &kind, &with_workspace_unit(&kind, value, units));
    ps.configuration.store_edit(&base, &mut edited, values);
    if let Some(f) = ps.features.iter_mut().find(|f| f.id == feature) {
        *f = edited;
    }
}

/// A value committed in a Variable table (Part Studio or Variable Studio):
/// a bare number in a `LENGTH` / `ANGLE` variable gets the workspace unit
/// (live qa4 10-20 13:30: `5` + Enter → `5 mm`); anything else is kept.
pub fn with_workspace_unit(kind: &str, value: &str, units: &UnitPrefs) -> String {
    // A comma-decimal "1,5" (Preferences › Decimal format) is a bare number too.
    let value = &noshape_units::delocalize(value);
    let bare = value.trim().parse::<f64>().is_ok();
    match kind {
        "LENGTH" if bare => format!("{} {}", value.trim(), units.length.symbol()),
        "ANGLE" if bare => format!("{} {}", value.trim(), units.angle.symbol()),
        _ => value.to_string(),
    }
}

/// The Description cell. An expression Description takes what parses as
/// an expression and quotes anything else.
pub fn set_description(ps: &mut PartStudio, feature: FeatureId, text: &str) {
    if let Some(f) = ps.features.iter_mut().find(|f| f.id == feature) {
        let v = match f.params.get("description") {
            Some(ParamValue::Expr(_)) => ParamValue::Expr(ExprValue::new(as_expression(text))),
            _ => ParamValue::Text(text.to_string()),
        };
        f.params.set("description", v);
    }
}

pub fn as_expression(text: &str) -> String {
    let t = text.trim();
    if t.is_empty() || (t.starts_with('"') && t.ends_with('"') && t.len() >= 2) || noshape_units::parse(t).is_ok() { t.to_string() } else { format!("\"{t}\"") }
}

/// The text of a string literal (`"half of 10"` → `half of 10`).
pub fn string_literal(text: &str) -> Option<&str> {
    let t = text.trim();
    (t.len() >= 2 && t.starts_with('"') && t.ends_with('"')).then(|| &t[1..t.len() - 1])
}

/// Description right-click › Convert to expression / Convert to text (live
/// 652–656): the text becomes the string literal `"text"` and back.
pub fn toggle_description_expr(ps: &mut PartStudio, feature: FeatureId) {
    if let Some(f) = ps.features.iter_mut().find(|f| f.id == feature) {
        let v = match f.params.get("description") {
            Some(ParamValue::Expr(e)) => ParamValue::Text(string_literal(&e.text).map(str::to_string).unwrap_or_else(|| e.text.clone())),
            Some(ParamValue::Text(t)) => ParamValue::Expr(ExprValue::new(if t.trim().is_empty() { String::new() } else { format!("\"{t}\"") })),
            _ => ParamValue::Expr(ExprValue::new("")),
        };
        f.params.set("description", v);
    }
}

/// Row ⋯ Move up (-1) / down (+1): swap with the neighbouring variable row
/// in the feature list.
pub fn move_row(ps: &mut PartStudio, feature: FeatureId, by: i32) {
    let ids: Vec<FeatureId> = rows(ps).iter().map(|r| r.feature).collect();
    let Some(k) = ids.iter().position(|id| *id == feature) else { return };
    let j = k as i32 + by;
    if j < 0 || j as usize >= ids.len() {
        return;
    }
    let (Some(a), Some(b)) = (ps.index_of(ids[k]), ps.index_of(ids[j as usize])) else { return };
    ps.features.swap(a, b);
}

/// A row dragged in the table (live 11-02: the Variable feature moves in the feature list): to just before
/// `before`'s feature, or after the last row's (`None`).
pub fn move_row_to(ps: &mut PartStudio, feature: FeatureId, before: Option<FeatureId>) {
    if before == Some(feature) {
        return;
    }
    let ids: Vec<FeatureId> = rows(ps).iter().map(|r| r.feature).collect();
    let Some(from) = ps.index_of(feature) else { return };
    let f = ps.features.remove(from);
    let at = match before {
        Some(b) => ps.index_of(b),
        None => ids.iter().rev().find(|id| **id != feature).and_then(|id| ps.index_of(*id)).map(|i| i + 1),
    };
    let at = at.unwrap_or(from).min(ps.features.len());
    ps.features.insert(at, f);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new feature is drafted at the rollback bar: a variable made above it is above the bar too, in the order made.
    #[test]
    fn a_variable_made_at_the_bar_is_above_it() {
        let mut ps = PartStudio::default();
        let mm = UnitPrefs::default();
        create(&mut ps, "a", "LENGTH", "1 mm", "", None, &mm).unwrap();
        create(&mut ps, "later", "LENGTH", "2 mm", "", None, &mm).unwrap();
        ps.rollback = Some(1);
        create(&mut ps, "gap", "LENGTH", "3 mm", "", Some(1), &mm).unwrap();
        assert_eq!(ps.rollback, Some(2));
        create(&mut ps, "gap_2", "LENGTH", "#gap * 2", "", Some(2), &mm).unwrap();
        assert_eq!(ps.rollback, Some(3));
        assert_eq!(rows(&ps).into_iter().map(|r| r.name).collect::<Vec<_>>(), ["a", "gap", "gap_2", "later"]);
        // One made well above the bar moves the bar with it; the made order stays known.
        create(&mut ps, "first", "LENGTH", "3 mm", "", Some(0), &mm).unwrap();
        assert_eq!(ps.rollback, Some(4));
        let rank = |n: &str| ps.made_rank(rows(&ps).into_iter().find(|r| r.name == n).unwrap().feature);
        assert!(rank("later") < rank("gap") && rank("gap_2") < rank("first"));
    }

    #[test]
    fn a_dragged_row_moves_its_feature() {
        let mut ps = PartStudio::default();
        let mm = UnitPrefs::default();
        let a = create(&mut ps, "a", "LENGTH", "1 mm", "", None, &mm).unwrap();
        let b = create(&mut ps, "b", "LENGTH", "2 mm", "", None, &mm).unwrap();
        let c = create(&mut ps, "c", "LENGTH", "3 mm", "", None, &mm).unwrap();
        let names = |ps: &PartStudio| rows(ps).into_iter().map(|r| r.name).collect::<Vec<_>>();
        move_row_to(&mut ps, c, Some(a));
        assert_eq!(names(&ps), ["c", "a", "b"]);
        move_row_to(&mut ps, c, None);
        assert_eq!(names(&ps), ["a", "b", "c"]);
        move_row_to(&mut ps, a, Some(c));
        assert_eq!(names(&ps), ["b", "a", "c"]);
        let _ = b;
    }

    fn studio() -> PartStudio {
        PartStudio::default()
    }

    /// qa VARIABLE-KEYWORD-NAMES (live c2-config-parts-screws): an existing `#do` / `#type` is listed (and so edited and
    /// found by name) as live's; a new variable still can't take a reserved word.
    #[test]
    fn keyword_named_variables_are_listed() {
        let mut ps = studio();
        for (name, value) in [("do", "4 mm"), ("type", "1"), ("p", "0.7 mm")] {
            let id = create(&mut ps, "tmp", "LENGTH", value, "", None, &mm()).unwrap();
            ps.feature_mut(id).unwrap().params.set("name", ParamValue::Text(name.into()));
        }
        assert_eq!(rows(&ps).into_iter().map(|r| r.name).collect::<Vec<_>>(), ["do", "type", "p"]);
        assert_eq!(create(&mut ps, "while", "LENGTH", "1 mm", "", None, &mm()), Err(NameError::Invalid));
    }

    /// Live speed reference 11-20 (c2-config-parts-screws' #do, M4 = 4 mm): a configured variable's Value cell reads
    /// and edits the shown configuration's value; the other configuration and the feature's own value stay.
    #[test]
    fn a_configured_variables_cell_edits_the_shown_configuration() {
        use crate::configuration::{ConfigInput, ConfigInputKind, ConfiguredParam, ListOption};
        let mut ps = studio();
        let id = create(&mut ps, "d", "LENGTH", "3 mm", "", None, &mm()).unwrap();
        let options = ["M4", "M5"].map(|n| ListOption { id: n.into(), name: n.into() }).to_vec();
        ps.configuration.inputs.push(ConfigInput { id: "Size".into(), name: "Size".into(), kind: ConfigInputKind::List { options, default: "M4".into() }, visible_when: None, excluded: false });
        let mm_of = |t: &str| ParamValue::Expr(ExprValue::new(t));
        ps.configuration.configured.push(ConfiguredParam { input: "Size".into(), feature: id, param: "lengthValue".into(), values: [("M4".to_string(), mm_of("4 mm")), ("M5".to_string(), mm_of("5 mm"))].into() });
        let m = |o: &str| ConfigValues([("Size".to_string(), o.to_string())].into());
        assert_eq!(rows_in(&ps, &m("M4"))[0].value, "4 mm");
        assert_eq!(rows_in(&ps, &m("M5"))[0].value, "5 mm");
        set_value_in(&mut ps, id, "4.5", &mm(), &m("M4"));
        assert_eq!(rows_in(&ps, &m("M4"))[0].value, format!("4.5 {}", mm().length.symbol()));
        assert_eq!(rows_in(&ps, &m("M5"))[0].value, "5 mm", "M5 kept");
        assert_eq!(rows(&ps)[0].value, "3 mm", "the feature's own value kept");
    }

    fn mm() -> UnitPrefs {
        UnitPrefs::default()
    }

    #[test]
    fn create_from_the_table_and_before_a_feature() {
        let mut ps = studio();
        let a = create(&mut ps, "width", "LENGTH", &default_value("LENGTH", &mm()), "", None, &mm()).unwrap();
        assert_eq!(rows(&ps).len(), 1);
        assert_eq!(rows(&ps)[0].name, "width");
        assert_eq!(rows(&ps)[0].kind, "LENGTH");
        assert_eq!(rows(&ps)[0].value, format!("0 {}", mm().length.symbol()));
        // The inline popup places it before the feature being edited.
        let b = create(&mut ps, "height", "LENGTH", "2 mm", "", Some(0), &mm()).unwrap();
        assert_eq!(ps.features[0].id, b);
        assert_eq!(ps.features[1].id, a);
        assert_eq!(create(&mut ps, "width", "LENGTH", "1 mm", "", None, &mm()), Err(NameError::Duplicate));
        // API-VAR-REDEFINE: a later `#width = …` is a second Variable feature.
        let again = redefine(&mut ps, "width", "LENGTH", "30 mm", "", None, &mm()).expect("redefined");
        assert_eq!(rows(&ps).iter().filter(|r| r.name == "width").count(), 2);
        assert_eq!(ps.features.last().map(|f| f.id), Some(again));
        assert_eq!(create(&mut ps, "2wide", "LENGTH", "1 mm", "", None, &mm()), Err(NameError::Invalid));
        assert_eq!(create(&mut ps, "my var", "LENGTH", "1 mm", "", None, &mm()), Err(NameError::Invalid));
        assert_eq!(create(&mut ps, "default", "LENGTH", "1 mm", "", None, &mm()), Err(NameError::Invalid));
    }

    #[test]
    fn rename_updates_references() {
        let mut ps = studio();
        let a = create(&mut ps, "w", "LENGTH", "1 mm", "", None, &mm()).unwrap();
        let b = create(&mut ps, "h", "LENGTH", "#w * 2 + #wide", "", None, &mm()).unwrap();
        rename(&mut ps, a, "width").unwrap();
        let h = ps.feature(b).unwrap();
        assert_eq!(h.params.expr("lengthValue").unwrap().text, "#width * 2 + #wide");
        assert_eq!(rename(&mut ps, a, "h"), Err(NameError::Duplicate));
        set_kind(&mut ps, a, "NUMBER", &mm());
        assert_eq!(rows(&ps)[0].kind, "NUMBER");
        assert_eq!(rows(&ps)[0].value, "0");
        set_value(&mut ps, a, "5", &mm());
        assert_eq!(rows(&ps)[0].value, "5");
        // A bare number in a Length row takes the workspace unit.
        set_value(&mut ps, b, "5", &mm());
        assert_eq!(rows(&ps)[1].value, format!("5 {}", mm().length.symbol()));
        set_value(&mut ps, b, "#w * 2", &mm());
        assert_eq!(rows(&ps)[1].value, "#w * 2");
        move_row(&mut ps, a, 1);
        assert_eq!(rows(&ps)[0].name, "h");
        // Live: the value is kept per type; Measured is the feature's mode.
        set_kind(&mut ps, a, "MEASURED", &mm());
        assert_eq!(rows(&ps)[1].kind, "MEASURED");
        set_kind(&mut ps, a, "NUMBER", &mm());
        assert_eq!((rows(&ps)[1].kind.as_str(), rows(&ps)[1].value.as_str()), ("NUMBER", "5"));
    }

    /// A user's agent, 11-10: renaming a variable left the sketch dimensions using it "undefined"; array items too.
    #[test]
    fn rename_reaches_sketch_dimensions_and_array_items() {
        let mut ps = studio();
        let a = create(&mut ps, "w", "LENGTH", "1 mm", "", None, &mm()).unwrap();
        let mut data = crate::sketch_feature::SketchData::default();
        data.dimension_exprs.insert(7, ExprValue::new("#w * 2"));
        let mut item = crate::params::ParamValues::default();
        item.set("count", ParamValue::Expr(ExprValue::new("#w / 1 mm")));
        let mut params = crate::params::ParamValues::default();
        params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
        params.set("instances", ParamValue::Array(vec![item]));
        let id = FeatureId::new_random();
        ps.features.push(crate::partstudio::Feature { id, type_id: "newSketch".into(), name: "Sketch 1".into(), suppressed: false, params, folder: None, custom_name: false, hidden: false, suppression_expr: None, sub_features: Vec::new(), first_name: None });
        rename(&mut ps, a, "width").unwrap();
        let f = ps.feature(id).unwrap();
        let Some(ParamValue::Sketch(d)) = f.params.get("sketch") else { panic!("sketch") };
        assert_eq!(d.dimension_exprs[&7].text, "#width * 2");
        let Some(ParamValue::Array(items)) = f.params.get("instances") else { panic!("array") };
        assert_eq!(items[0].expr("count").unwrap().text, "#width / 1 mm");
    }

    #[test]
    fn description_converts_to_an_expression_and_back() {
        let mut ps = studio();
        let a = create(&mut ps, "w", "LENGTH", "1 mm", "half of 10", None, &mm()).unwrap();
        toggle_description_expr(&mut ps, a);
        let r = &rows(&ps)[0];
        assert!(r.description_expr);
        assert_eq!(r.description, "\"half of 10\"");
        assert_eq!(string_literal(&r.description), Some("half of 10"));
        // Typing keeps it an expression: plain words are quoted.
        set_description(&mut ps, a, "#w * 2");
        assert_eq!(rows(&ps)[0].description, "#w * 2");
        set_description(&mut ps, a, "two widths");
        assert_eq!(rows(&ps)[0].description, "\"two widths\"");
        toggle_description_expr(&mut ps, a);
        assert_eq!((rows(&ps)[0].description.as_str(), rows(&ps)[0].description_expr), ("two widths", false));
    }

    #[test]
    fn add_row_renames_duplicates_and_lists_before_the_rollback_bar() {
        let mut ps = studio();
        create(&mut ps, "height", "LENGTH", "1 mm", "", None, &mm()).unwrap();
        assert_eq!(unique_name(&ps, "height"), "height_0");
        create(&mut ps, "height_0", "LENGTH", "1 mm", "", None, &mm()).unwrap();
        assert_eq!(unique_name(&ps, "#height"), "height_1");
        assert_eq!(unique_name(&ps, "width"), "width");
        ps.rollback = Some(1);
        assert_eq!(active_rows(&ps).iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["height"]);
    }
}
