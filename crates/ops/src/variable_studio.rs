//! Variable Studio table edits, shared by the app's Variable Studio
//! (`crates/app/src/variable_studio.rs`) and the agent API: the same edits
//! with the same history text. Rows are addressed by their index.

use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::variables::{self as vars, StudioRef, VarKind, VariableDef, VariableStudio, VsField};
use noshape_units::{ExprValue, UnitPrefs, VariableScope};

/// The last row's "Name" cell: a Length variable set to 0 in the
/// document's length unit ("Add variable").
pub fn add_variable(s: &mut VariableStudio, name: &str, units: &UnitPrefs) {
    let name = name.trim().trim_start_matches('#').to_string();
    let unit = units.length.symbol();
    s.variables.push(VariableDef { name, expr: ExprValue::new(format!("0 {unit}")), kind: Some(VarKind::Length), description: String::new(), description_expr: false, import: None, other_values: Default::default() });
}

/// Live's toast when an added variable's name was taken (vs-add-variable-duplicate).
pub const RENAMED_MESSAGE: &str = "Renamed some new variables to avoid name conflicts.";

/// A name no variable of `s` has: `name`, else `<name>_0`, `<name>_1`… (live: "width" → "width_0").
pub fn free_name(s: &VariableStudio, name: &str) -> String {
    let name = name.trim().trim_start_matches('#');
    let taken = |n: &str| s.variables.iter().any(|v| v.name == n);
    if !taken(name) {
        return name.to_string();
    }
    (0..).map(|i| format!("{name}_{i}")).find(|n| !taken(n)).expect("a free name")
}

/// Live's toast when a renamed variable's new name was taken (vs-rename-duplicate).
pub const RENAMED_TAKEN_MESSAGE: &str = "Changed some variable names to avoid name conflicts.";

/// Live's toast after a rename (vs-rename-variable): every tab that sees the studio follows.
pub fn renamed_message(old: &str, new: &str, tabs: usize) -> String {
    format!("Renamed variable '{old}' to '{new}' in {tabs} {} in this workspace.", if tabs == 1 { "tab" } else { "tabs" })
}

/// The tabs whose `#name` is Variable Studio `studio`'s variable: itself, then the Part Studios, Assemblies and Variable
/// Studios that insert it (by Insert into all, their own reference, or inside another studio), in tab order.
pub fn tabs_seeing(doc: &Document, studio: TabId, name: &str) -> Vec<TabId> {
    let sees = |t: TabId, refs: &[StudioRef]| t != studio && vars::studio_naming(doc, refs, name) == Some(studio);
    let inserting = doc.ordered_tabs().into_iter().filter(|t| match &t.content {
        TabContent::PartStudio(_) | TabContent::Assembly(_) => sees(t.id, &vars::element_studios(doc, t.id)),
        TabContent::VariableStudio(v) => sees(t.id, &v.inserted),
        _ => false,
    });
    std::iter::once(studio).chain(inserting.map(|t| t.id)).collect()
}

/// The Name cell ("Rename variable") as live does it: a taken name becomes `<name>_0` (`taken` true), and `#old`
/// follows in every tab that means this variable by it ([`tabs_seeing`]: Part Studios' features and configured values,
/// Assemblies' mates, patterns and configured values, the formulas of this and of inserting Variable Studios), and in
/// the lists of chosen variables. Returns (the new name, whether it was taken, the tabs), None for no such row.
pub fn rename_everywhere(doc: &mut Document, studio: TabId, i: usize, name: &str) -> Option<(String, bool, Vec<TabId>)> {
    let TabContent::VariableStudio(s) = &doc.tab(studio)?.content else { return None };
    let old = s.variables.get(i)?.name.clone();
    let given = name.trim().trim_start_matches('#');
    let others = |n: &str| s.variables.iter().enumerate().any(|(j, v)| j != i && v.name == n);
    let new = if others(given) { (0..).map(|k| format!("{given}_{k}")).find(|n| !others(n)).expect("a free name") } else { given.to_string() };
    let taken = new != given;
    let tabs = tabs_seeing(doc, studio, &old);
    let outside = vars::names_from_outside(doc, studio).contains(&old);
    // The studios that hand the variable on: this one and those it is inserted into.
    let handing: Vec<TabId> = doc.tabs.iter().map(|t| t.id).filter(|t| vars::studio_naming(doc, &[StudioRef::whole(*t)], &old) == Some(studio)).collect();
    for tab in &mut doc.tabs {
        let inserted = match &mut tab.content {
            TabContent::PartStudio(ps) => &mut ps.variable_studios.inserted,
            TabContent::Assembly(a) => &mut a.variable_studios.inserted,
            TabContent::VariableStudio(v) => &mut v.inserted,
            _ => continue,
        };
        inserted.iter_mut().filter(|r| handing.contains(&r.studio) && r.external.is_none()).for_each(|r| r.rename_variable(&old, &new));
        if !tabs.contains(&tab.id) {
            continue;
        }
        match &mut tab.content {
            TabContent::VariableStudio(v) if tab.id == studio => {
                // A row sees the rows above it: one that isn't under the variable means another `#old`, if there is one.
                v.rename_refs(&old, &new, |row| row > i || !outside);
                rename_variable(v, i, &new);
            }
            // (Under a row of its own with that name, the studio means that one.)
            TabContent::VariableStudio(v) => {
                let own = v.variables.iter().position(|v| v.name == old).unwrap_or(usize::MAX);
                v.rename_refs(&old, &new, |row| row <= own);
            }
            TabContent::PartStudio(ps) => noshape_model::variable_table::rename_studio_refs(ps, &old, &new),
            TabContent::Assembly(a) => a.rename_variable_refs(&old, &new),
            _ => {}
        }
    }
    Some((new, taken, tabs))
}

/// The Name cell ("Rename variable"): configured cells follow the name.
pub fn rename_variable(s: &mut VariableStudio, i: usize, name: &str) {
    if let Some(v) = s.variables.get_mut(i) {
        let (old, new) = (v.name.clone(), name.trim().trim_start_matches('#').to_string());
        v.name = new.clone();
        s.rename_configured(&old, &new);
    }
}

/// The Value cell ("Edit variable"): a bare number takes the workspace
/// unit of a Length / Angle variable; a configured value sets the shown
/// configuration's row.
pub fn set_value(s: &mut VariableStudio, i: usize, text: &str, units: &UnitPrefs, scope: &dyn VariableScope) {
    let Some(v) = s.variables.get(i) else { return };
    let (kind, unit) = match v.kind {
        Some(VarKind::Length) => ("LENGTH", Some(units.length.symbol())),
        Some(VarKind::Angle) => ("ANGLE", Some(units.angle.symbol())),
        _ => ("", None),
    };
    let text = noshape_model::variable_table::with_workspace_unit(kind, text, units);
    // An expression giving a bare number gets the unit around it (live vs418-length-given-number: "(#count * 10) mm").
    let text = match unit {
        Some(u) if noshape_units::evaluate(text.trim(), scope).is_ok_and(|q| q.is_unitless()) => format!("({}) {u}", text.trim()),
        _ => text,
    };
    let text = ExprValue::new(text).text;
    let name = v.name.clone();
    if let Some(slot) = s.configured_text_mut(&name, VsField::Value) {
        *slot = text;
    } else if let Some(v) = s.variables.get_mut(i) {
        v.expr = ExprValue::new(text);
    }
}

/// The Description cell ("Edit variable description").
pub fn set_description(s: &mut VariableStudio, i: usize, text: &str) {
    let Some(name) = s.variables.get(i).map(|v| v.name.clone()) else { return };
    if let Some(slot) = s.configured_text_mut(&name, VsField::Description) {
        *slot = text.to_string();
    } else if let Some(v) = s.variables.get_mut(i) {
        v.set_description(text);
    }
}

/// The Type select ("Change variable type").
pub fn set_kind(s: &mut VariableStudio, i: usize, kind: VarKind, units: &noshape_units::UnitPrefs) {
    if let Some(v) = s.variables.get_mut(i) {
        v.set_kind(kind, units);
    }
}

/// "Move variable up" / "Move variable down".
pub fn move_description(down: bool) -> &'static str {
    if down { "Move variable down" } else { "Move variable up" }
}

/// The row menu's Move up / Move down.
pub fn move_variable(s: &mut VariableStudio, i: usize, down: bool) {
    let j = if down { i + 1 } else { i.wrapping_sub(1) };
    if i < s.variables.len() && j < s.variables.len() {
        s.variables.swap(i, j);
    }
}

/// A row dragged from `i` to `to` (its index after the move).
pub fn move_variable_to(s: &mut VariableStudio, i: usize, to: usize) {
    if i < s.variables.len() && to < s.variables.len() {
        let v = s.variables.remove(i);
        s.variables.insert(to, v);
    }
}

/// The row menu's Delete ("Delete variable"): its configured cells go too.
pub fn delete_variable(s: &mut VariableStudio, i: usize) {
    if i < s.variables.len() {
        let v = s.variables.remove(i);
        s.configuration.configured.retain(|c| c.variable != v.name);
    }
}

/// The Type select's label.
pub fn kind_label(k: VarKind) -> &'static str {
    match k {
        VarKind::Length => "Length",
        VarKind::Angle => "Angle",
        VarKind::Number => "Number",
        VarKind::Any => "Any",
        VarKind::FromImport => "From import",
    }
}

/// A Part Studio variable table's Copy table (the Variables panel's menu):
/// a header row, then each active variable's name, type, value and
/// description, tab-separated. Shared by the panel and the agent API.
pub fn part_studio_table_text(ps: &noshape_model::partstudio::PartStudio) -> String {
    let kind = |k: &str| match k {
        "ANGLE" => "Angle",
        "NUMBER" => "Number",
        "ANY" => "Any",
        "MEASURED" => "Measured",
        "TABLE" => "From import",
        _ => "Length",
    };
    let mut lines = vec!["Name\tVariable type\tValue\tDescription".to_string()];
    for r in noshape_model::variable_table::active_rows(ps) {
        lines.push(format!("{}\t{}\t{}\t{}", r.name, kind(&r.kind), r.value, r.description));
    }
    lines.join("\n")
}

/// A Variable Studio's table ⋯ › Copy table: a header row, then name,
/// type, value and description per variable, tab-separated.
pub fn studio_table_text(s: &VariableStudio) -> String {
    let mut out = String::from("Name\tVariable type\tValue\tDescription\n");
    for v in &s.variables {
        out.push_str(&format!("{}\t{:?}\t{}\t{}\n", v.name, v.kind.unwrap_or(VarKind::Any), v.expr.text, v.description));
    }
    out
}

// ------------------------------------------------- inserted Variable Studios

/// The history text of the Insert Variable Studio dialog's edits: a table
/// (or some of its variables) inserted, or its reference removed.
pub fn reference_description(insert: bool) -> &'static str {
    if insert { "Insert Variable Studio" } else { "Remove reference" }
}

/// Insert `r` into a target's Variable table (a Part Studio's or Assembly's,
/// or another Variable Studio's), replacing an earlier reference to the same
/// studio; None removes `studio`'s reference ("Remove reference", also of an
/// auto-inserted table).
pub fn set_reference(c: &mut TabContent, studio: TabId, r: Option<StudioRef>) {
    match (c, r) {
        (TabContent::VariableStudio(v), Some(r)) => vars::insert_into_studio(v, r),
        (TabContent::VariableStudio(v), None) => v.inserted.retain(|x| x.studio != studio),
        (TabContent::PartStudio(ps), Some(r)) => vars::insert_studio(&mut ps.variable_studios, r),
        (TabContent::PartStudio(ps), None) => vars::remove_studio(&mut ps.variable_studios, studio),
        (TabContent::Assembly(a), Some(r)) => vars::insert_studio(&mut a.variable_studios, r),
        (TabContent::Assembly(a), None) => vars::remove_studio(&mut a.variable_studios, studio),
        _ => {}
    }
}

/// "Move table up" / "Move table down".
pub fn move_table_description(down: bool) -> &'static str {
    if down { "Move table down" } else { "Move table up" }
}

/// An edit of one tab's content.
pub type TabEdit = Box<dyn FnOnce(&mut TabContent)>;

/// An inserted table's Move up / Move down in `tab`'s Variable table: the
/// edit to apply to `tab`, or None when it can't move. A Part Studio's or
/// Assembly's whole order is pinned explicitly, so auto-inserted tables
/// become explicit references and the order survives.
pub fn move_reference(doc: &Document, tab: TabId, studio: TabId, down: bool) -> Option<TabEdit> {
    let step = |k: usize, n: usize| {
        let j = if down { k + 1 } else { k.wrapping_sub(1) };
        (j < n).then_some(j)
    };
    match &doc.tab(tab)?.content {
        TabContent::VariableStudio(v) => {
            let k = v.inserted.iter().position(|r| r.studio == studio)?;
            let j = step(k, v.inserted.len())?;
            Some(Box::new(move |c| {
                if let TabContent::VariableStudio(v) = c
                    && k.max(j) < v.inserted.len()
                {
                    v.inserted.swap(k, j);
                }
            }))
        }
        TabContent::PartStudio(_) | TabContent::Assembly(_) => {
            let mut order = vars::element_studios(doc, tab);
            let k = order.iter().position(|r| r.studio == studio)?;
            let j = step(k, order.len())?;
            order.swap(k, j);
            Some(Box::new(move |c| {
                let refs = match c {
                    TabContent::PartStudio(ps) => &mut ps.variable_studios,
                    TabContent::Assembly(a) => &mut a.variable_studios,
                    _ => return,
                };
                refs.removed.retain(|t| !order.iter().any(|r| r.studio == *t));
                refs.inserted = order;
            }))
        }
        _ => None,
    }
}

/// The history text of [`create_studio`].
pub const CREATE_STUDIO_DESCRIPTION: &str = "Insert tab : Variable Studio";

/// Create Variable Studio from `element`'s Variable table: the new tab, after `element` in the tab bar (not an undo
/// step: Onshape's tab edits aren't). Also whether `element` takes it in its table ([`created_reference`]): not when
/// it goes into every Part Studio and Assembly already (the document's first studio).
pub fn create_studio(doc: &mut Document, element: TabId) -> (TabId, bool) {
    let name = doc.next_tab_name("Variable Studio");
    let studio = vars::new_studio(doc);
    let all = studio.insert_into_all;
    let id = doc.add_tab(&name, TabContent::VariableStudio(studio));
    let order = &mut doc.settings.tab_order;
    order.retain(|t| *t != id);
    let at = order.iter().position(|t| *t == element).map(|i| i + 1).unwrap_or(order.len());
    order.insert(at, id);
    (id, !all)
}

/// The new studio in its element's table: the element's own edit, undoable there (live vs-ps-table-create-studio:
/// Undo on in the Part Studio after Create Variable Studio).
pub fn created_reference(c: &mut TabContent, studio: TabId) {
    set_reference(c, studio, Some(StudioRef::whole(studio)));
}

/// A Variable Studio's "Insert into all Part Studios and Assemblies"
/// checkbox: its history text for the new state.
/// A column of a Variable Studio's table resized (live vs-column-resize: "Variable Studio 1 :: Resize table column").
pub const RESIZE_COLUMN: &str = "Resize table column";

pub fn insert_into_all_description(on: bool) -> &'static str {
    if on { "Insert into all Part Studios and Assemblies" } else { "Do not insert into all Part Studios and Assemblies" }
}
