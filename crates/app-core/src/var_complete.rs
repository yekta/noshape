//! Autofill dropdown for numeric fields (Onshape's quantity autocomplete,
//! live "skb (10-25) quantity autocomplete"): typing `#` lists the
//! variables in scope and "New variable…"; typing a word lists the matching
//! variables, functions (with their argument placeholders), units of the
//! field's kind and constants. ↑/↓ move, Enter / Tab / a click insert, Esc
//! closes. The `#` matching is [`noshape_units::complete`]; this is the
//! word matching, the shared UI state and the list.

use gpui_kit::component::input::InputState;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_units::Dim;
use noshape_units::complete::{variable_completion, words_match};
use std::collections::BTreeMap;
use std::ops::Range;

/// Rows shown at once; more scroll (live behaviours "Variable autocomplete in expression fields": 9).
const VISIBLE_ROWS: usize = 9;
const ROW_H: f32 = 31.;
/// The list's corner radius (live ac-menu: 5.25 px).
const MENU_RADIUS: f32 = 5.25;

/// Live's functions and their argument placeholders, in its order.
const FUNCTIONS: &[(&str, &[&str])] = &[
    ("abs", &["x"]),
    ("acos", &["x"]),
    ("asin", &["x"]),
    ("atan", &["x"]),
    ("atan2", &["y", "x"]),
    ("ceil", &["x"]),
    ("ceil", &["x", "unit"]),
    ("clamp", &["x", "min", "max"]),
    ("cos", &["angle"]),
    ("exp", &["x"]),
    ("floor", &["x"]),
    ("floor", &["x", "unit"]),
    ("hypot", &["x", "y"]),
    ("isInteger", &["x"]),
    ("log", &["x"]),
    ("log10", &["x"]),
    ("max", &["x", "y"]),
    ("min", &["x", "y"]),
    ("round", &["x"]),
    ("round", &["x", "unit"]),
    ("roundToPrecision", &["x", "precision"]),
    ("sin", &["angle"]),
    ("sqrt", &["x"]),
    ("tan", &["angle"]),
    ("tolerantEquals", &["x", "y"]),
];

const CONSTANTS: &[&str] = &["PI", "true", "false"];

/// Units offered for a field of this kind (live: a length field lists
/// cm, ft, in, m, mm, yd; an angle field deg, rad).
fn units_for(dim: Option<Dim>) -> &'static [&'static str] {
    match dim {
        Some(d) if d == Dim::LENGTH => &["cm", "ft", "in", "m", "mm", "yd"],
        Some(d) if d == Dim::ANGLE => &["deg", "rad"],
        _ => &[],
    }
}

/// A Variable Studio Number cell's units: every type's (live vs477-value-units; letters not probed there may lack some).
const ALL_UNITS: &[&str] = &[
    "cm", "deg", "ft", "GPa", "in", "in/s^2", "in^2", "in^3", "kg", "kg/m^3", "kN", "kPa", "ksi", "m", "m/s^2", "m^2", "m^3", "mm",
    "mm/s^2", "mm^2", "mm^3", "MPa", "N", "N*m", "N*mm", "Pa", "psi", "rad", "yd",
];

/// One row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A variable, inserted as `#name`.
    Variable(String),
    /// A function: name and argument placeholders.
    Function(&'static str, &'static [&'static str]),
    /// A unit, inserted as is.
    Unit(&'static str),
    /// A constant (PI, true, false), inserted as is.
    Constant(&'static str),
}

impl Entry {
    fn name(&self) -> &str {
        match self {
            Entry::Variable(n) => n,
            Entry::Function(n, _) | Entry::Unit(n) | Entry::Constant(n) => n,
        }
    }

    /// The inserted text and the cursor offset in it (live: `clamp(, , )`
    /// with the cursor after the parenthesis).
    pub fn insertion(&self) -> (String, usize) {
        match self {
            Entry::Variable(n) => (format!("#{n}"), n.len() + 1),
            Entry::Function(n, args) => (format!("{n}({})", vec![""; args.len()].join(", ")), n.len() + 1),
            Entry::Unit(n) | Entry::Constant(n) => (n.to_string(), n.len()),
        }
    }
}

/// Where `needle` (lower case) matches `name`: 0 at its start, 1 at a
/// camelCase word ("p" → roundToPrecision), none elsewhere.
fn match_rank(name: &str, needle: &str) -> Option<u8> {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with(needle) {
        return Some(0);
    }
    // A word starts at an upper-case letter after a lower-case one or before one (kN, GPa; not inside "PI": live's `i`
    // doesn't list it, vs477-value-units).
    let b = name.as_bytes();
    let starts_word = |i: usize| b[i].is_ascii_uppercase() && (b[i - 1].is_ascii_lowercase() || b.get(i + 1).is_some_and(u8::is_ascii_lowercase));
    (1..b.len()).any(|i| starts_word(i) && lower[i..].starts_with(needle)).then_some(1)
}

/// The word under the cursor (letters, digits, `_`, starting with a letter
/// or `_`, not after `#`) and the entries matching it, live's order:
/// matches at the start, then at a camelCase word, then (a unit after a
/// number) functions by its first letter, each alphabetical.
pub fn word_entries(text: &str, cursor: usize, variables: &[&str], dim: Option<Dim>) -> Option<(Range<usize>, Vec<Entry>)> {
    unit_word_entries(text, cursor, variables, units_for(dim))
}

fn unit_word_entries(text: &str, cursor: usize, variables: &[&str], units: &'static [&'static str]) -> Option<(Range<usize>, Vec<Entry>)> {
    let mut cursor = cursor.min(text.len());
    while !text.is_char_boundary(cursor) {
        cursor -= 1;
    }
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let before = &text[..cursor];
    let mut start = before.char_indices().rev().take_while(|&(_, c)| ident(c)).last().map_or(cursor, |(i, _)| i);
    if before[..start].ends_with('#') {
        return None;
    }
    // "1in": the word starts after the number.
    start += before[start..].chars().take_while(char::is_ascii_digit).count();
    if start >= cursor {
        return None;
    }
    let end = cursor + text[cursor..].chars().take_while(|&c| ident(c)).map(char::len_utf8).sum::<usize>();
    let needle = before[start..].to_ascii_lowercase();
    // After a number, the default unit ("45 mm") or a word matching nothing ("1abc"): live also lists the functions
    // starting with its first letter, after the matches (live vs-value-chip: mm, max(, min(; sketch-dim-sel: abs();
    // any other unit only itself (skdim18-typed-unit-cm: cm).
    let after_number = before[..start].trim_end().ends_with(|c: char| c.is_ascii_digit() || c == '.');
    let default_unit = matches!(needle.as_str(), "mm" | "deg") && units.contains(&needle.as_str());
    // Variables by Onshape's word-prefix rule, alphabetical (live: "fancontrol" finds #fan_control_board_depth);
    // then the functions, units and constants: at the start, then at a camelCase word, each alphabetical.
    let mut vars: Vec<&str> = variables.iter().copied().filter(|v| words_match(v, &needle)).collect();
    vars.sort_by_key(|v| (v.to_ascii_uppercase(), v.to_string()));
    let mut all: Vec<Entry> = FUNCTIONS.iter().map(|(n, a)| Entry::Function(n, a)).collect();
    all.extend(units.iter().map(|u| Entry::Unit(u)));
    all.extend(CONSTANTS.iter().map(|c| Entry::Constant(c)));
    let unmatched = vars.is_empty() && all.iter().all(|e| match_rank(e.name(), &needle).is_none());
    // After the default unit, the units of other kinds too (live vs418-number-given-length: "4 mm" in a Number cell
    // lists m/s^2, MPa, m^2, m^3, not m).
    let kin = units_for(Some(if needle == "deg" { Dim::ANGLE } else { Dim::LENGTH }));
    let other_kind = |e: &Entry| matches!(e, Entry::Unit(u) if default_unit && !kin.contains(u));
    let first_letter = |e: &Entry| (after_number && (default_unit || unmatched) && (matches!(e, Entry::Function(..)) || other_kind(e)) && e.name().to_ascii_lowercase().starts_with(&needle[..1])).then_some(2);
    // Upper-cased: "/" before the letters, "^" after them (live vs477-value-units: m, m/s^2, max(, …, MPa, m^2).
    let mut ranked: Vec<(u8, String, usize, Entry)> = all.into_iter().enumerate().filter_map(|(i, e)| Some((match_rank(e.name(), &needle).or_else(|| first_letter(&e))?, e.name().to_ascii_uppercase(), i, e))).collect();
    ranked.sort_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)));
    let entries: Vec<Entry> = vars.into_iter().map(|v| Entry::Variable(v.to_string())).chain(ranked.into_iter().map(|r| r.3)).collect();
    (!entries.is_empty()).then_some((start..end, entries))
}

/// An open list for one field.
pub struct VarCompletion {
    /// Which field (dialog parameter path).
    pub key: String,
    /// The text an entry replaces (`#` included for variables).
    pub range: Range<usize>,
    pub entries: Vec<Entry>,
    pub selected: usize,
    /// ↑ / ↓ pressed: a lone "New variable…" row is highlighted from then on.
    moved: bool,
    /// The list's scroll (the highlighted row kept in view).
    scroll: ScrollHandle,
    /// Typing `#…`: the list ends with "(x) New variable…" for this name
    /// (live part-studio/152; shown even when the name exists).
    pub new_variable: Option<String>,
}

impl VarCompletion {
    /// The list for `state`'s text and cursor, or `None`. `dim` is the
    /// field's kind (which units to offer).
    pub fn compute(key: &str, state: &InputState, variables: &BTreeMap<String, noshape_units::Quantity>, dim: Option<Dim>) -> Option<Self> {
        Self::compute_with(key, state, variables, units_for(dim))
    }

    /// A Variable Studio Number cell's list: every type's units (live vs477-value-units).
    pub fn compute_number_cell(key: &str, state: &InputState, variables: &BTreeMap<String, noshape_units::Quantity>) -> Option<Self> {
        Self::compute_with(key, state, variables, ALL_UNITS)
    }

    /// A mass box's units (live mp413-override-mass s23: "1 lb" lists lb); it takes a number and a unit, no expression.
    pub fn compute_mass(key: &str, state: &InputState) -> Option<Self> {
        let mut c = Self::compute_with(key, state, &BTreeMap::new(), &["g", "kg", "lb", "oz"])?;
        c.entries.retain(|e| matches!(e, Entry::Unit(_)));
        c.new_variable = None;
        (!c.entries.is_empty()).then_some(c)
    }

    fn compute_with(key: &str, state: &InputState, variables: &BTreeMap<String, noshape_units::Quantity>, units: &'static [&'static str]) -> Option<Self> {
        let text = state.value().to_string();
        let cursor = state.cursor();
        if let Some((range, name)) = fragment(&text, cursor) {
            let matches = variable_completion(&text, cursor, variables.keys().map(String::as_str)).map(|c| c.matches).unwrap_or_default();
            let new_variable = (name.is_empty() || noshape_model::variable_table::is_identifier(&name)).then_some(name);
            return Some(Self { key: key.to_string(), range, entries: matches.into_iter().map(Entry::Variable).collect(), selected: 0, moved: false, scroll: ScrollHandle::new(), new_variable });
        }
        let names: Vec<&str> = variables.keys().map(String::as_str).collect();
        let (range, entries) = unit_word_entries(&text, cursor, &names, units)?;
        Some(Self { key: key.to_string(), range, entries, selected: 0, moved: false, scroll: ScrollHandle::new(), new_variable: None })
    }

    /// `state.list` of the interaction parity suite: each row's first text, the highlighted one, and with the
    /// variables and units the list shows, each row's whole text (`detail`: "#width 30 mm", "max( x , y )").
    pub fn ui_state(&self, shown: Option<(&BTreeMap<String, noshape_units::Quantity>, &noshape_units::UnitPrefs)>) -> serde_json::Value {
        let mut v = serde_json::json!({ "kind": "autocomplete", "rows": self.row_names(), "highlighted": self.highlighted(), "disabled": [] });
        if let Some((variables, units)) = shown {
            v["detail"] = self.row_texts(variables, units).into();
        }
        v
    }

    /// Each row's texts as [`Self::render`] draws them, joined by single spaces.
    fn row_texts(&self, variables: &BTreeMap<String, noshape_units::Quantity>, units: &noshape_units::UnitPrefs) -> Vec<String> {
        let mut rows: Vec<String> = self
            .entries
            .iter()
            .map(|e| match e {
                Entry::Variable(name) => match variables.get(name).map(|q| shown_value(*q, units)) {
                    Some(value) if !value.is_empty() => format!("#{name} {value}"),
                    _ => format!("#{name}"),
                },
                Entry::Function(name, args) => {
                    let mut parts = vec![format!("{name}(")];
                    for (k, a) in args.iter().enumerate() {
                        if k > 0 {
                            parts.push(",".into());
                        }
                        parts.push(a.to_string());
                    }
                    parts.push(")".into());
                    parts.join(" ")
                }
                Entry::Unit(n) | Entry::Constant(n) => n.to_string(),
            })
            .collect();
        if self.new_variable.is_some() {
            rows.push("New variable…".into());
        }
        rows
    }

    /// Each row's first text, as shown.
    fn row_names(&self) -> Vec<String> {
        let mut rows: Vec<String> = self
            .entries
            .iter()
            .map(|e| match e {
                Entry::Variable(n) => format!("#{n}"),
                // Its first text: the placeholders are separate (live reads "max(").
                Entry::Function(n, _) => format!("{n}("),
                Entry::Unit(n) | Entry::Constant(n) => n.to_string(),
            })
            .collect();
        if self.new_variable.is_some() {
            rows.push("New variable…".into());
        }
        rows
    }

    /// The highlighted row: none for a bare `#` listing only "New variable…" before the arrows move (live fields-gaps:
    /// so Tab takes nothing), else the selected one (`#nope`: New variable… highlighted, live extrude-depth-new-variable).
    pub fn highlighted(&self) -> Option<usize> {
        let bare = self.entries.is_empty() && self.new_variable.as_deref() == Some("");
        (self.moved || !bare).then_some(self.selected)
    }

    /// Rows: the entries, then "New variable…".
    fn rows(&self) -> usize {
        self.entries.len() + usize::from(self.new_variable.is_some())
    }

    /// Whether entry `index` (the selected one when `None`) is "New variable…".
    pub fn picks_new(&self, index: Option<usize>) -> bool {
        self.new_variable.is_some() && index.unwrap_or(self.selected) == self.entries.len()
    }

    /// ↑ / ↓: no wrap (live: ↑ on the first row stays, ↓ stops on the last), the row scrolled into view.
    pub fn move_selection(&mut self, delta: isize) {
        let n = self.rows() as isize;
        if n > 0 {
            self.moved = true;
            self.selected = (self.selected as isize + delta).clamp(0, n - 1) as usize;
            self.scroll.scroll_to_item(self.selected);
        }
    }

    /// `text` with entry `index` (the selected one when `None`) inserted,
    /// and the cursor after it.
    fn inserted(&self, index: Option<usize>, text: &str) -> Option<(String, usize)> {
        let entry = self.entries.get(index.unwrap_or(self.selected))?;
        let range = self.range.start.min(text.len())..self.range.end.min(text.len());
        let (insert, at) = entry.insertion();
        Some((format!("{}{}{}", &text[..range.start], insert, &text[range.end..]), range.start + at))
    }

    /// Whether Enter inserts the selected entry: it changes `text` (live
    /// 11-02: `#va` + Enter gives `#var` and the field stays; with `#var`
    /// typed, Enter commits).
    /// An entry offered only by the word's first letter (a function after a number) isn't inserted unless picked
    /// with the arrows: live2 11-17 sketch-dim-sel, "1abc" Enter commits the text (invalid) though the list shows
    /// abs( and acos(.
    pub fn enter_inserts(&self, text: &str) -> bool {
        if !self.changes(text) {
            return false;
        }
        let word = text.get(self.range.clone()).unwrap_or_default().to_ascii_lowercase();
        self.moved || matches!(self.entries.get(self.selected), Some(Entry::Variable(_))) || self.entries.get(self.selected).is_some_and(|e| match_rank(e.name(), &word).is_some())
    }

    /// Whether inserting the selected entry changes `text` (`1 mm` with mm highlighted doesn't).
    pub fn changes(&self, text: &str) -> bool {
        self.inserted(None, text).is_some_and(|(t, _)| t != text)
    }

    /// Insert entry `index` (the selected one when `None`) into `state`.
    /// Returns the new text (the caller treats it as a user edit).
    pub fn accept(&self, index: Option<usize>, state: &Entity<InputState>, window: &mut Window, cx: &mut App) -> Option<String> {
        let (new_text, cursor) = self.inserted(index, &state.read(cx).value())?;
        state.update(cx, |s, cx| {
            s.set_value(new_text.clone(), window, cx);
            s.set_selected_range(cursor..cursor, cx);
        });
        Some(new_text)
    }

    /// The dropdown, drawn on top of everything below the field. `on_pick`
    /// gets the clicked index. Live: white, 1 px #d7d7d7, 5 px corners,
    /// The list under its field, left edges lined up.
    pub fn render(&self, variables: &BTreeMap<String, noshape_units::Quantity>, units: &noshape_units::UnitPrefs, on_pick: impl Fn(usize, &mut Window, &mut App) + 'static) -> AnyElement {
        crate::ui::popup_anchor().child(self.list(variables, units, on_pick, Anchor::TopLeft)).into_any_element()
    }

    /// The list above its field, left edges lined up (live2 ev1213-material-variable-tab-type-length-variable: the
    /// Material panel's Variable field, at the bottom of the window).
    pub fn render_above(&self, variables: &BTreeMap<String, noshape_units::Quantity>, units: &noshape_units::UnitPrefs, on_pick: impl Fn(usize, &mut Window, &mut App) + 'static) -> AnyElement {
        div().absolute().left_0().right_0().top_0().mt(-noshape_ui::menu_gap(0.)).h_0().child(self.list(variables, units, on_pick, Anchor::BottomLeft)).into_any_element()
    }

    /// The list under its field, right edges lined up (live ac-menu: a dialog's number field, `dropdown-menu-end`).
    pub fn render_end(&self, variables: &BTreeMap<String, noshape_units::Quantity>, units: &noshape_units::UnitPrefs, on_pick: impl Fn(usize, &mut Window, &mut App) + 'static) -> AnyElement {
        let list = self.list(variables, units, on_pick, Anchor::TopRight);
        crate::ui::popup_anchor().child(div().absolute().top_0().right_0().size_0().child(list)).into_any_element()
    }

    /// 31 px rows with a 15 px icon, 14 px text with grey placeholders (a variable's value grey italic, live 11-02), the
    /// selected row #b2ddf6. Live ac-menu: no padding and no shadow; the rows fill the 1 px border, the first and last
    /// rounded with its inner curve (Chrome clips them to the 5.25 px radius).
    fn list(&self, variables: &BTreeMap<String, noshape_units::Quantity>, units: &noshape_units::UnitPrefs, on_pick: impl Fn(usize, &mut Window, &mut App) + 'static, corner: Anchor) -> AnyElement {
        let last = self.rows().saturating_sub(1);
        let highlighted = self.highlighted();
        let (text, faint, active) = (noshape_ui::role::text_primary(), noshape_ui::role::text_secondary(), noshape_ui::role::accent_outline());
        let on_pick = std::rc::Rc::new(on_pick);
        let names = self.row_names();
        let row = |id: SharedString, i: usize, icon: &str| {
            let on_pick = on_pick.clone();
            h_flex()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("list_row:{}", names.get(i).map_or("", String::as_str))))
                .h(noshape_ui::item_height(31.))
                .p(noshape_ui::spaced(4.))
                .gap(noshape_ui::between(5.))
                .when(i == 0, |d| d.rounded_t(px(MENU_RADIUS - 1.)))
                .when(i == last, |d| d.rounded_b(px(MENU_RADIUS - 1.)))
                .when(Some(i) == highlighted, |d| d.bg(active))
                .map(noshape_ui::menu_row)
                .when(Some(i) != highlighted, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                .cursor_pointer()
                .text_size(noshape_ui::text_step(14.))
                .text_color(text)
                .child(crate::ui::glyph(icon, 15., text))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    on_pick(i, window, cx);
                })
        };
        let rows = self.entries.iter().enumerate().map(|(i, e)| {
            let id = SharedString::from(format!("var-complete-{i}"));
            match e {
                Entry::Variable(name) => {
                    let value = variables.get(name).map(|q| shown_value(*q, units)).unwrap_or_default();
                    row(id, i, "variable").justify_between().child(div().flex_1().child(format!("#{name}"))).child(div().px(noshape_ui::spaced(4.)).italic().text_color(faint).child(value))
                }
                // Live wf37: "(f) max(x,y)", the arguments close up to their commas.
                Entry::Function(name, args) => {
                    let mut call = h_flex().child(format!("{name}("));
                    for (k, a) in args.iter().enumerate() {
                        if k > 0 {
                            call = call.child(",");
                        }
                        call = call.child(div().text_color(faint).child(*a));
                    }
                    row(id, i, "ac-function").child(call.child(")"))
                }
                Entry::Unit(name) => row(id, i, "ac-unit").child(*name),
                Entry::Constant(name) => row(id, i, "ac-function").child(*name),
            }
        });
        // Live 152: "(x) New variable…" (highlighted when selected).
        let new_row = self.new_variable.as_ref().map(|_| row("var-complete-new".into(), self.entries.len(), "variable").child("New variable…"));
        deferred(
            anchored().anchor(corner).snap_to_window().child(
                v_flex()
                    .id("var-complete")
                    .occlude()
                    .debug_selector(|| "var-complete".into())
                    .min_w(noshape_ui::text_width(154.))
                    .max_w(noshape_ui::text_width(320.))
                    .bg(noshape_ui::role::surface_panel())
                    .border_1()
                    .border_color(noshape_ui::role::border_subtle())
                    .rounded(px(MENU_RADIUS))
                    .map(noshape_ui::page_menu)
                    .child(
                        v_flex()
                            .id("var-complete-rows")
                            .max_h(noshape_ui::md(ROW_H) * VISIBLE_ROWS as f32)
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .children(rows)
                            .children(new_row),
                    ),
            ),
        )
        .with_priority(4)
        .into_any_element()
    }
}

/// A variable's value beside its name: an angle in `deg`, as the Variable table (live vs418-angle-in-length-field s22:
/// "#ang 30 deg").
fn shown_value(q: noshape_units::Quantity, units: &noshape_units::UnitPrefs) -> String {
    let text = noshape_units::format_quantity(q, units);
    match text.strip_suffix('°') {
        Some(n) => format!("{n} deg"),
        None => text,
    }
}

/// The `#identifier` under the cursor: its byte range (`#` included) and
/// the whole name.
fn fragment(text: &str, cursor: usize) -> Option<(Range<usize>, String)> {
    let mut cursor = cursor.min(text.len());
    while !text.is_char_boundary(cursor) {
        cursor -= 1;
    }
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let before = &text[..cursor];
    let start = before.char_indices().rev().take_while(|&(_, c)| ident(c)).last().map_or(cursor, |(i, _)| i);
    if !before[..start].ends_with('#') {
        return None;
    }
    let end = cursor + text[cursor..].chars().take_while(|&c| ident(c)).map(char::len_utf8).sum::<usize>();
    Some((start - 1..end, text[start..end].to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    // The glob import brings GPUI's `test` attribute; use the built-in one.
    use std::prelude::v1::test;

    /// Live vs477-value-units: a Number cell lists every type's units, starts first, then inner words (kN, GPa, not PI
    /// for i), upper-cased order, no cap; a Length cell only lengths, an Angle cell only angles.
    #[test]
    fn a_number_cell_lists_every_units_type_in_lives_order() {
        let names = |text: &str, units: &'static [&'static str]| -> Vec<String> {
            unit_word_entries(text, text.len(), &[], units).map(|(_, e)| e.iter().map(|e| e.name().to_string()).collect()).unwrap_or_default()
        };
        assert_eq!(names("4 m", ALL_UNITS), ["m", "m/s^2", "max", "min", "mm", "mm/s^2", "mm^2", "mm^3", "MPa", "m^2", "m^3"]);
        assert_eq!(names("4 k", ALL_UNITS), ["kg", "kg/m^3", "kN", "kPa", "ksi"]);
        assert_eq!(names("4 i", ALL_UNITS), ["in", "in/s^2", "in^2", "in^3", "isInteger"]);
        assert_eq!(names("4 N", ALL_UNITS), ["N", "N*m", "N*mm", "kN"]);
        assert_eq!(names("4 p", ALL_UNITS), ["Pa", "PI", "psi", "GPa", "kPa", "MPa", "roundToPrecision"]);
        assert_eq!(names("4 mm", ALL_UNITS), ["mm", "mm/s^2", "mm^2", "mm^3", "m/s^2", "max", "min", "MPa", "m^2", "m^3"]);
        assert_eq!(names("4 mm", units_for(Some(Dim::LENGTH))), ["mm", "max", "min"]);
        assert_eq!(names("4 m", units_for(Some(Dim::LENGTH))), ["m", "max", "min", "mm"]);
        assert_eq!(names("4 m", units_for(Some(Dim::ANGLE))), ["max", "min"]);
        assert!(names("4 k", units_for(Some(Dim::LENGTH))).is_empty());
    }

    /// Live2 11-17 sketch-dim-sel: "1abc" Enter commits the text though the list offers abs( by its first letter;
    /// "45 c" Enter still takes cm, a matching entry.
    #[test]
    fn enter_inserts_only_an_entry_matching_the_word() {
        let list = |text: &str| {
            let (range, entries) = word_entries(text, text.len(), &[], Some(Dim::LENGTH)).unwrap();
            VarCompletion { key: "dim".into(), range, entries, selected: 0, moved: false, scroll: ScrollHandle::new(), new_variable: None }
        };
        assert!(!list("1abc").enter_inserts("1abc"), "1abc: committed as typed");
        assert!(list("45 c").enter_inserts("45 c"), "45 c: cm inserted");
        let mut moved = list("1abc");
        moved.moved = true;
        assert!(moved.enter_inserts("1abc"), "picked with the arrows: inserted");
    }

    fn shown(text: &str, dim: Option<Dim>, vars: &[&str]) -> Vec<String> {
        let Some((_, e)) = word_entries(text, text.len(), vars, dim) else { return Vec::new() };
        e.iter()
            .map(|e| match e {
                Entry::Variable(n) => format!("#{n}"),
                Entry::Function(n, a) => format!("{n}({})", a.join(",")),
                Entry::Unit(n) | Entry::Constant(n) => n.to_string(),
            })
            .collect()
    }

    /// The lists live shows in a length and an angle dimension box
    /// (behaviours "skb (10-25) quantity autocomplete").
    #[test]
    fn word_lists_match_live() {
        let len = Some(Dim::LENGTH);
        let w = ["w"];
        assert_eq!(shown("1 i", len, &w), ["in", "isInteger(x)"]);
        assert_eq!(shown("1 m", len, &w), ["m", "max(x,y)", "min(x,y)", "mm"]);
        assert_eq!(shown("45 mm", len, &w), ["mm", "max(x,y)", "min(x,y)"]);
        assert_eq!(shown("40 mm + 5 mm", len, &w), ["mm", "max(x,y)", "min(x,y)"]);
        assert_eq!(shown("3 cm", len, &w), ["cm"]);
        assert_eq!(shown("0.1 ft", len, &w), ["ft"]);
        assert_eq!(shown("0.5 rad", Some(Dim::ANGLE), &w), ["rad"]);
        assert!(shown("1 d", len, &w).is_empty());
        assert_eq!(shown("c", len, &w), ["ceil(x)", "ceil(x,unit)", "clamp(x,min,max)", "cm", "cos(angle)"]);
        assert_eq!(shown("a", len, &w), ["abs(x)", "acos(x)", "asin(x)", "atan(x)", "atan2(y,x)"]);
        assert_eq!(shown("f", len, &w), ["false", "floor(x)", "floor(x,unit)", "ft"]);
        assert_eq!(shown("r", len, &w), ["round(x)", "round(x,unit)", "roundToPrecision(x,precision)"]);
        assert_eq!(shown("p", len, &w), ["PI", "roundToPrecision(x,precision)"]);
        assert_eq!(shown("l", len, &w), ["log(x)", "log10(x)"]);
        assert_eq!(shown("e", len, &w), ["exp(x)", "tolerantEquals(x,y)"]);
        assert_eq!(shown("t", len, &w), ["tan(angle)", "tolerantEquals(x,y)", "true", "roundToPrecision(x,precision)"]);
        assert_eq!(shown("s", len, &w), ["sin(angle)", "sqrt(x)"]);
        assert_eq!(shown("h", len, &w), ["hypot(x,y)"]);
        assert_eq!(shown("w", len, &w), ["#w"]);
        assert_eq!(shown("y", len, &w), ["yd"]);
        assert_eq!(shown("ROU", len, &w), ["round(x)", "round(x,unit)", "roundToPrecision(x,precision)"]);
        assert_eq!(shown("cE", len, &w), ["ceil(x)", "ceil(x,unit)"]);
        assert_eq!(shown("2+r", len, &w), ["round(x)", "round(x,unit)", "roundToPrecision(x,precision)"]);
        for none in ["1 ", "b", "d", "u", "(1", "1 u"] {
            assert!(shown(none, len, &w).is_empty(), "{none}");
        }
        let ang = Some(Dim::ANGLE);
        assert_eq!(shown("d", ang, &w), ["deg"]);
        assert_eq!(shown("r", ang, &w), ["rad", "round(x)", "round(x,unit)", "roundToPrecision(x,precision)"]);
        assert_eq!(shown("c", ang, &w), ["ceil(x)", "ceil(x,unit)", "clamp(x,min,max)", "cos(angle)"]);
        assert!(word_entries("#w", 2, &w, len).is_none(), "`#` is the variable list");
    }

    /// Live behaviours "Variable autocomplete in expression fields" (the user's hat15 report): without `#` the
    /// matching variables come first, by the word-prefix rule and alphabetical, then functions, constants and units.
    #[test]
    fn variables_come_first_by_their_word_prefixes() {
        let len = Some(Dim::LENGTH);
        let vars = ["fan_control_board_depth", "fan_clearance", "Fan_Diameter", "width"];
        assert_eq!(shown("fancontrol", len, &vars), ["#fan_control_board_depth"]);
        assert_eq!(shown("2*fcb", len, &vars), ["#fan_control_board_depth"]);
        assert_eq!(shown("f", len, &vars), ["#fan_clearance", "#fan_control_board_depth", "#Fan_Diameter", "false", "floor(x)", "floor(x,unit)", "ft"]);
        assert_eq!(shown("FAN", len, &vars), ["#fan_clearance", "#fan_control_board_depth", "#Fan_Diameter"]);
    }

    /// Live vs418-angle-in-length-field s22: "#ang 30 deg"; a length as everywhere ("#height 30 mm").
    #[test]
    fn a_variables_value_reads_as_the_variable_table() {
        let units = noshape_units::UnitPrefs::default();
        assert_eq!(shown_value(noshape_units::Quantity::radians(30f64.to_radians()), &units), "30 deg");
        assert_eq!(shown_value(noshape_units::Quantity::length(30.0, noshape_units::LengthUnit::Millimeter), &units), "30 mm");
    }

    /// Live: ↓ stops on the last row and ↑ on the first (no wrap); every row is in the list (9 show, more scroll).
    #[test]
    fn arrows_stop_at_the_ends() {
        let mut c = VarCompletion { key: "k".into(), range: 0..1, entries: (0..12).map(|i| Entry::Variable(format!("v{i}"))).collect(), selected: 0, moved: false, scroll: ScrollHandle::new(), new_variable: Some("v".into()) };
        assert_eq!(c.row_names().len(), 13, "all 12 and New variable…");
        c.move_selection(-1);
        assert_eq!(c.selected, 0);
        for _ in 0..20 {
            c.move_selection(1);
        }
        assert_eq!(c.selected, 12);
        assert!(c.picks_new(None), "the last row is New variable…");
    }

    /// Live: Enter on "sq" gives `sqrt()` with the cursor inside, "cl"
    /// `clamp(, , )` at 6, "1 i" `1 in`, "w" `#w`.
    #[test]
    fn insertions_match_live() {
        assert_eq!(Entry::Function("sqrt", &["x"]).insertion(), ("sqrt()".into(), 5));
        assert_eq!(Entry::Function("clamp", &["x", "min", "max"]).insertion(), ("clamp(, , )".into(), 6));
        assert_eq!(Entry::Unit("in").insertion(), ("in".into(), 2));
        assert_eq!(Entry::Variable("w".into()).insertion(), ("#w".into(), 2));
        let (r, _) = word_entries("1 i", 3, &[], Some(Dim::LENGTH)).unwrap();
        assert_eq!(r, 2..3);
        let (r, _) = word_entries("2*fl", 4, &[], Some(Dim::LENGTH)).unwrap();
        assert_eq!(r, 2..4);
    }
}
