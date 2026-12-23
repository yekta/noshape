//! The open dialog as the interaction parity suite records it
//! (tests/ui-parity/README.md, `state.dialog`): its title, tabs and visible
//! fields as shown, read from the dialog's own state.

use super::*;
use serde_json::{Value, json};

pub use crate::ui_script::field_focus;

impl FeatureDialog {
    /// The dialog's title as shown.
    pub fn title_text(&self) -> String {
        let shown = self.shown_feature();
        noshape_model::interaction::display_name_computed(&shown, &|k| self.computed.get(k).cloned().or_else(|| shown_length(&shown, k, &self.units, &self.variables)))
    }

    /// A number or text field's input: whether it has the keyboard, its text and selection.
    fn input_of(&self, path: &str, window: &Window, cx: &App) -> Option<(bool, String, std::ops::Range<usize>)> {
        let st = self.inputs.get(path)?.read(cx);
        Some((st.focus_handle(cx).is_focused(window), st.value().to_string(), st.selected_range()))
    }

    /// The focused field (`state.focus`), if one of this dialog's has the keyboard.
    pub fn ui_focus(&self, window: &Window, cx: &App) -> Option<Value> {
        // The Create variable popup's field, else the dialog's own one clicked under it (live vf465-bad-expr s36: Depth).
        if let Some(c) = &self.create_var
            && let Some((l, st, _)) = Self::create_var_inputs(c).into_iter().find(|(_, st, _)| st.read(cx).focus_handle(cx).is_focused(window))
        {
            return Some(field_focus(l, st.read(cx)));
        }
        // A select's closed field or its open list (live: its hidden input, no label), a selection field, a checkbox
        // or a button.
        if let Some((path, sel)) = self.selects.iter().find(|(_, s)| s.read(cx).has_focus(window) || s.read(cx).is_open()) {
            // A select drawn with its label reads it (Fillet's Measurement); Extrude's end type has none, nor one
            // beside its icon (live hole-tip-angle-flat: Hole's tip angle).
            let label = self.spec_for_path(path).filter(|s| s.hints.has(Hints::SHOW_LABEL) && super::param_icon(self.ty.id, s.id).is_none()).map(|s| crate::i18n::spec(s.label));
            // Open, its search box's text (live ap467-feature-then-fillet s26: "3" typed, the caret after it).
            let (text, at) = sel.read(cx).search_text(cx).unwrap_or_default();
            return Some(json!({ "kind": "field", "label": label, "text": text, "selection": [at.start, at.end], "all": false }));
        }
        // The Sketch dialog's plane field reads focused only while active and shown so (`plane_shows_focus`).
        let sketch_idle = |k: &str| self.feature.type_id == "sketch" && k.strip_prefix("q:").is_some_and(|p| !self.plane_shows_focus || self.active_query.as_deref() != Some(p));
        if let Some((key, _)) = self.tab_stops.iter().find(|(k, h)| h.is_focused(window) && !sketch_idle(k) && !k.starts_with("ro:")) {
            let label = match key.split_once(':') {
                Some(("q" | "cb" | "add", path)) => self.spec_for_path(path).map(|s| crate::i18n::spec(s.label)),
                // A tolerance (±) button reads its box's label, none beside an icon (live ch53-restore s8: "Distance").
                Some(("tol", path)) => self.spec_for_path(path).filter(|s| param_icon(self.ty.id, s.id).is_none()).map(|s| crate::i18n::spec(s.label)),
                _ => None,
            };
            return Some(json!({ "kind": "field", "label": label, "text": null, "selection": null, "all": false }));
        }
        let Some(path) = self.inputs.keys().find(|p| self.input_of(p, window, cx).is_some_and(|i| i.0)) else {
            // No control has the keyboard: the active selection field has the focus (live), unless the keyboard
            // left the dialog (a press in the graphics, Esc out of a field: live ui-parity extrude-escape-cancels).
            // The Sketch dialog doesn't take the focus at all (live: its plane field isn't focused). Tab past the help
            // link leaves it too (live2 ev1214-session-dialog-field-feel s92, s191: nothing focused).
            let tabbed_out = self.tabbed_out && !self.focus.contains_focused(window, cx);
            if self.keyboard_left || tabbed_out || self.feature.type_id == "sketch" {
                return None;
            }
            let q = self.active_query.as_deref()?;
            let label = self.spec_for_path(q).map(|s| crate::i18n::spec(s.label)).unwrap_or_else(|| q.to_string());
            return Some(json!({ "kind": "field", "label": label, "text": null, "selection": null, "all": false }));
        };
        let spec = self.spec_for_path(path);
        let label = spec.map(|s| crate::i18n::spec(s.label)).unwrap_or_else(|| path.clone());
        let mut f = field_focus(&label, self.inputs[path].read(cx));
        // A box drawn with an icon instead of its label has none (live hole-simple-blind-5-ok: the Hole's depth).
        if spec.is_some_and(|s| param_icon(self.ty.id, s.id).is_some()) {
            f["label"] = Value::Null;
        }
        // Nor does a value drawn beside the row before it (live mf132-up-to-face-offset s21: Move face's Offset after
        // its Offset distance box).
        if let Some(s) = spec {
            let shown = self.shown_params();
            let prev = shown.iter().position(|x| std::ptr::eq(*x, s)).and_then(|i| i.checked_sub(1)).map(|i| shown[i]);
            if Self::companion(prev, s) {
                f["label"] = Value::Null;
            }
        }
        Some(f)
    }

    /// Whether the keyboard is in a field of this dialog under its open Create variable popup (live: `focus.dialog` is
    /// the dialog's, ev1214-session-variables s155).
    pub fn focus_under_create_variable(&self, window: &Window, cx: &App) -> bool {
        self.create_var.as_ref().is_some_and(|c| !Self::create_var_inputs(c).into_iter().any(|(_, st, _)| st.read(cx).focus_handle(cx).is_focused(window)))
    }

    /// The open Create variable popup's inputs, in order: label, input, whether its value is a quantity.
    pub(super) fn create_var_inputs(c: &CreateVar) -> Vec<(&'static str, &Entity<InputState>, bool)> {
        let text = c.configuration && CREATE_CONFIG_KINDS[c.config_kind].0 == "TEXT";
        if c.configuration {
            let mut v = vec![("Name", &c.name, false), ("Default", &c.value, !text)];
            if !text {
                v.extend([("Minimum", &c.min, true), ("Maximum", &c.max, true)]);
            }
            v
        } else {
            vec![("Name", &c.name, false), ("Value", &c.value, true), ("Description", &c.description, false)]
        }
    }

    /// The unlabelled value boxes' paths, in the order drawn: the runner's `{"field": "", "index": n}` is the n-th.
    #[cfg(test)]
    pub(crate) fn unlabelled_boxes(&self) -> &[String] {
        &self.unlabelled_boxes
    }

    /// The array items' value boxes' script names, in the order drawn.
    #[cfg(test)]
    pub(crate) fn item_box_names(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, (label, path)) in self.item_boxes.iter().enumerate() {
            let n = self.item_boxes[..i].iter().filter(|(l, _)| l == label).count();
            out.push(self.script_item_name(label, path, n));
        }
        out
    }

    /// Whether `s` is drawn beside the row before it (Draft's angle, Routing curve's Target length), with no label.
    pub(crate) fn companion(prev: Option<&ParamSpec>, s: &ParamSpec) -> bool {
        prev.is_some_and(|p| p.hints.has(Hints::FIRST_IN_ROW) && p.hints.has(Hints::DISPLAY_SHORT)) && s.hints.has(Hints::DISPLAY_SHORT)
    }

    /// Whether the top-level `id` is drawn beside the row before it ([`Self::companion`]).
    pub(crate) fn is_companion(&self, id: &str) -> bool {
        let shown = self.shown_params();
        shown.iter().position(|p| p.id == id).is_some_and(|at| at > 0 && Self::companion(Some(shown[at - 1]), shown[at]))
    }

    /// `s`'s name for scripts: its label, and after a field shown above with the same label, its order among them
    /// (the runner's `{"field": "Direction", "index": 1}`: Linear pattern's second direction).
    pub(crate) fn script_field_name(&self, s: &ParamSpec) -> String {
        let label = crate::i18n::spec(s.label);
        let shown = self.shown_params();
        let Some(at) = shown.iter().position(|p| p.id == s.id) else { return format!("field:{label}") };
        match shown[..at].iter().filter(|p| crate::i18n::spec(p.label) == label).count() {
            0 => format!("field:{label}"),
            n => format!("field:{label}#{n}"),
        }
    }

    /// An array item's box at `path`, the `n`th item box drawn with its label: after the top-level fields above
    /// the array with that label.
    pub(crate) fn script_item_name(&self, label: &'static str, path: &str, n: usize) -> String {
        let label = crate::i18n::spec(label);
        let arr = path.split('.').next().unwrap_or(path);
        let above = self.shown_params().iter().take_while(|p| p.id != arr).filter(|p| crate::i18n::spec(p.label) == label).count();
        match above + n {
            0 => format!("field:{label}"),
            n => format!("field:{label}#{n}"),
        }
    }

    /// `s`'s name for scripts inside array entry `prefix`: its order among the fields with its label in the open
    /// entries above and before it in its own (the runner's `{"field": "Adjacent faces", "index": 1}`: Fill's second
    /// edge, live fl91-tangent-two s28; `{"field": "Select point", "index": 1}`: Isoparametric's point box under its
    /// checkbox, iso72-point s13).
    pub(crate) fn script_entry_field_name(&self, s: &ParamSpec, prefix: Option<(&str, usize)>) -> String {
        let Some((arr, k)) = prefix else { return self.script_field_name(s) };
        let Some(ParamKind::Array { item, .. }) = self.ty.params.iter().find(|p| p.id == arr).map(|p| &p.kind) else { return self.script_field_name(s) };
        let label = crate::i18n::spec(s.label);
        let same = |p: &ParamSpec, v: &ParamValues| crate::i18n::spec(p.label) == label && p.is_visible(v) && !p.hints.has(Hints::ALWAYS_HIDDEN);
        let above: usize = (0..k)
            .filter(|j| !self.closed_items.contains(&format!("{arr}.{j}")))
            .map(|j| {
                let v = self.entry_values(arr, j);
                item.iter().filter(|p| same(p, &v)).count()
            })
            .sum();
        let v = self.entry_values(arr, k);
        let n = above + item.iter().take_while(|p| p.id != s.id).filter(|p| same(p, &v)).count();
        if n == 0 { format!("field:{label}") } else { format!("field:{label}#{n}") }
    }

    /// The top-level parameters the dialog draws, in order: visible ones outside folded groups (as
    /// `render_params`: a group holds the parameters its header hides when off).
    fn shown_params(&self) -> Vec<&'static ParamSpec> {
        let values = &self.feature.params;
        let mut groups: Vec<(&'static str, bool)> = Vec::new();
        let mut out = Vec::new();
        for s in self.ty.params.iter().filter(|s| s.is_visible(values)) {
            let depends_on = |header: &str| {
                let mut off = values.clone();
                off.set(header, ParamValue::Bool(false));
                !s.is_visible(&off)
            };
            while groups.last().is_some_and(|g| !depends_on(g.0)) {
                groups.pop();
            }
            if groups.iter().any(|g| !g.1) {
                continue;
            }
            if s.hints.has(Hints::GROUP_HEADER) {
                groups.push((s.id, values.bool(s.id) && !self.collapsed_groups.contains(s.id)));
            }
            out.push(s);
        }
        out
    }

    /// `state.dialog` while the Create variable popup is open (live: it stands for the dialog).
    fn create_var_state(&self, c: &CreateVar, window: &Window, cx: &App) -> Value {
        let mut tabs = vec![json!({ "label": "Feature", "selected": !c.configuration }), json!({ "label": "Configuration", "selected": c.configuration })];
        let kinds: Vec<(&str, bool)> = if c.configuration {
            CREATE_CONFIG_KINDS.iter().enumerate().map(|(i, (_, l))| (*l, i == c.config_kind)).collect()
        } else {
            CREATE_VAR_KINDS.iter().enumerate().map(|(i, (_, l))| (*l, i == c.kind)).collect()
        };
        tabs.extend(kinds.into_iter().map(|(l, on)| json!({ "label": l, "selected": on })));
        let errors = c.value_errors(&self.units, &self.variables, cx);
        let fields: Vec<Value> = Self::create_var_inputs(c)
            .into_iter()
            .enumerate()
            .map(|(i, (label, st, quantity))| {
                // An unfocused quantity reads its value (live2 ev1214-session-variables s154: "25.4 mm").
                let text = quantity.then(|| c.converted(st, &self.units, &self.variables, window, cx)).flatten();
                let st = st.read(cx);
                let bad = (i == 0 && c.name_error(cx).is_some()) || (i > 0 && quantity && errors.get(i - 1).copied().unwrap_or(false));
                json!({ "label": label, "kind": if quantity { "number" } else { "text" }, "text": text.unwrap_or_else(|| st.value().to_string()), "focused": st.focus_handle(cx).is_focused(window), "state": if bad { "error" } else { "ok" } })
            })
            .collect();
        json!({ "title": "Create variable", "kind": "create-variable", "tabs": tabs, "fields": fields, "error": null })
    }

    /// `state.dialog`.
    pub fn ui_state(&self, window: &Window, cx: &App) -> Value {
        if let Some(c) = &self.create_var {
            return self.create_var_state(c, window, cx);
        }
        let mut tabs = Vec::new();
        let mut fields = Vec::new();
        let values = &self.feature.params;
        let mut prev: Option<&ParamSpec> = None;
        for s in self.shown_params() {
            // A value drawn beside the row before it (Draft's angle) shows no label of its own.
            let companion = Self::companion(prev, s);
            prev = Some(s);
            // A row drawn with an icon instead of its label (the Hole's diameter, depth, tip angle) reads "" (live).
            let label = if companion {
                Value::Null
            } else if param_icon(self.ty.id, s.id).is_some() {
                json!("")
            } else {
                json!(crate::i18n::spec(s.label))
            };
            match &s.kind {
                ParamKind::Enum { options, .. } if s.hints.has(Hints::HORIZONTAL_ENUM) => {
                    let cur = values.enum_(s.id);
                    tabs.extend(options.iter().map(|(id, l)| json!({ "label": crate::i18n::spec(l), "selected": cur == *id })));
                }
                // The Mate connector's row of icon buttons (render_axis_buttons): Reorient secondary axis is a plain
                // button (live: "other", no text) and Flip primary axis a flip toggle.
                ParamKind::Enum { .. } if s.hints.has(Hints::MATE_CONNECTOR_AXIS_TYPE) => {
                    fields.push(json!({ "label": null, "kind": "other", "text": "", "state": "ok" }));
                }
                ParamKind::Bool { .. } if s.hints.has(Hints::PRIMARY_AXIS) => {
                    fields.push(json!({ "label": "toggle", "kind": "toggle", "checked": values.bool(s.id), "state": "ok" }));
                }
                ParamKind::Enum { options, .. } => {
                    let cur = values.enum_(s.id);
                    let text = options.iter().find(|(id, _)| *id == cur).map(|(_, l)| crate::i18n::spec(l)).unwrap_or_default();
                    // A select shows its label only with SHOW_LABEL (Extrude's end type is "Blind" alone).
                    let label = s.hints.has(Hints::SHOW_LABEL).then_some(label);
                    fields.push(json!({ "label": label, "kind": "enum", "text": text, "state": "ok" }));
                }
                // A direction flip is a button beside the field before it (live: "toggle").
                ParamKind::Bool { .. } if s.hints.has(Hints::OPPOSITE_DIRECTION) || s.hints.has(Hints::OPPOSITE_DIRECTION_CIRCULAR) => {
                    fields.push(json!({ "label": "toggle", "kind": "toggle", "checked": values.bool(s.id), "state": "ok" }))
                }
                // A checkbox converted to an expression is its text field (live dialog-checkbox-rclick-convert: "number",
                // "false").
                ParamKind::Bool { .. } if matches!(values.get(s.id), Some(ParamValue::Expr(_))) => {
                    let expr = values.expr(s.id).map(|e| e.text.clone()).unwrap_or_default();
                    let (focused, text) = self.input_of(s.id, window, cx).map(|(f, t, _)| (f, t)).unwrap_or((false, expr));
                    fields.push(json!({ "label": label, "kind": "number", "text": text, "focused": focused, "state": if self.field_error(s.id).is_some() { "error" } else { "ok" } }));
                }
                // A button (Routing curve's Reset triad): live reads it as a control with its text. The Points step's
                // Previous / Next pair (live routing-btns-1121) isn't read: live's states never list it (ui-parity
                // routing-curve-*: field 6 is Points, with 3 points too); the Orthogonal path's pair is (rc68-orthogonal).
                ParamKind::Bool { .. } if s.hints.has(Hints::BUTTON) && matches!(s.id, "previousPoint" | "nextPoint") => {}
                ParamKind::Bool { .. } if s.hints.has(Hints::BUTTON) => {
                    fields.push(json!({ "label": null, "kind": "other", "text": crate::i18n::spec(s.label), "state": "ok" }));
                }
                // A plain group title (Loft's "End conditions") is no control: live's state doesn't list it.
                ParamKind::Bool { .. } if s.hints.has(Hints::GROUP_HEADER) && s.hints.has(Hints::GROUP_LABEL) => {}
                ParamKind::Bool { .. } => fields.push(json!({ "label": label, "kind": "boolean", "checked": values.bool(s.id), "state": if self.read_only { "disabled" } else { "ok" } })),
                // A read-only output (Edit curve's Degree): the computed value, disabled (live edit-curve-tool).
                ParamKind::Num(_) if self.disabled(s) => {
                    let text = self.read_only_text(s, s.id, values);
                    fields.push(json!({ "label": label, "kind": "number", "text": text, "focused": false, "state": "disabled" }));
                }
                ParamKind::Num(n) => {
                    let expr = values.expr(s.id).map(|e| e.text.clone()).unwrap_or_default();
                    let (focused, text) = match self.input_of(s.id, window, cx) {
                        Some((f, t, _)) => (f, t),
                        None => (false, expr),
                    };
                    // As render_inline_value: while typing, the applied text's error shows, not the typed one's.
                    let editing = focused && self.baselines.get(s.id).is_some_and(|b| *b != text);
                    let parse_err = if editing { self.baselines.get(s.id).is_some_and(|b| noshape_units::parse(b).is_err()) } else { self.parse_errors.contains_key(s.id) };
                    let shown = if focused || parse_err { None } else { self.converted_text(s.id, *n, &text) };
                    let applied = self.baselines.get(s.id).cloned().unwrap_or_else(|| text.clone());
                    let bad = parse_err
                        || (!applied.trim().is_empty() && noshape_units::evaluate_as(&applied, n.kind.dim(), &self.units, &self.variables).is_err())
                        || self.out_of_range(s.id, &applied)
                        || self.field_error(s.id).is_some();
                    fields.push(json!({ "label": label, "kind": "number", "text": shown.unwrap_or(text), "state": if bad { "error" } else { "ok" }, "focused": focused }));
                }
                // A Part Studio picker (Derived's, Form's): its label and what it shows, as one control (live ui-parity
                // derived-tool: "Part Studio Select Part Studio…").
                ParamKind::Text { .. } if self.picker_text(s.id) => {
                    let value = if s.id == "partStudio" { self.derived_reference_value() } else { values.text(s.id).to_string() };
                    let shown = self.reference_shown(noshape_model::params::ReferenceKind::PartStudio, &value);
                    fields.push(json!({ "label": label, "kind": "other", "text": format!("{} {shown}", crate::i18n::spec(s.label)), "state": "ok" }));
                }
                // A file / studio picker (Decal's Image, a custom feature's reference): its label and what it shows, as
                // one control (live ui-parity decal-tool: "Image Select image…").
                ParamKind::Reference { kind } => {
                    let shown = self.reference_shown(*kind, values.text(s.id));
                    fields.push(json!({ "label": label, "kind": "other", "text": format!("{} {shown}", crate::i18n::spec(s.label)), "state": "ok" }));
                }
                ParamKind::Text { .. } => {
                    let (focused, text) = self.input_of(s.id, window, cx).map(|(f, t, _)| (f, t)).unwrap_or_else(|| (false, values.text(s.id).to_string()));
                    // A Variable's Any value is Onshape's expression field, the number fields' own (live
                    // variable-type-number-any: "number").
                    let kind = if self.ty.id == "assignVariable" && s.id == "anyValue" { "number" } else { "text" };
                    fields.push(json!({ "label": label, "kind": kind, "text": text, "focused": focused, "state": "ok" }));
                    // Live var-rename-used-variable s16: a renamed Variable's ticked box under its Name.
                    if s.id == "name"
                        && let Some(on) = self.update_references_shown()
                    {
                        fields.push(json!({ "label": "Update all references", "kind": "boolean", "checked": on, "state": "ok" }));
                    }
                }
                ParamKind::Query { .. } => {
                    let refs = values.query(s.id).to_vec();
                    let rows = self.query_rows(s, &refs);
                    let red_items: Vec<&str> = rows.iter().filter(|r| r.1.iter().any(|i| self.entry_failing(s.id, &refs[*i]))).map(|r| r.0.as_str()).collect();
                    let items: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
                    // (The field Create selection fills reads as not active while its panel is open: live
                    // mirror-face-create-selection.)
                    let active = !self.read_only && self.active_query.as_deref() == Some(s.id) && self.cs_target.as_deref() != Some(s.id);
                    // Live (behaviours "psui (2144)"): a field the feature's error blames is invalid, empty or not (drawn
                    // red only while another field is active), and so is one whose picks are all missing (with one that
                    // resolves beside it, ok: live ce438-fillet-edge-repick s26); `redItems` are the entries drawn red.
                    let missing = (!refs.is_empty() && refs.iter().all(|r| self.ref_missing(r) && !self.missing_entity(s.id, r))) || self.query_field_error(s.id, &refs).is_some();
                    fields.push(json!({ "label": label, "kind": "query", "items": items, "redItems": red_items, "active": active, "state": if missing { "error" } else { "ok" } }));
                }
                // A table (the Hole's type and size): one select per level, each with its own label (live's recorder
                // since 1994: "Hole type", "Drill size", …, `lookup: true`).
                ParamKind::Lookup { table } => {
                    let cur = values.lookup(s.id).to_vec();
                    let mut prefix: Vec<String> = Vec::new();
                    for level in 0..7 {
                        let opts = noshape_model::features::hole_tables::table_levels(table, &prefix);
                        if opts.is_empty() {
                            break;
                        }
                        let name = noshape_model::features::hole_tables::table_level_name(table, &prefix);
                        let chosen = cur.get(level).cloned().or_else(|| noshape_model::features::hole_tables::table_level_default(table, &prefix)).unwrap_or_default();
                        let text = opts.iter().find(|o| o.0 == chosen).map(|o| o.1.to_string()).unwrap_or_else(|| chosen.clone());
                        fields.push(json!({ "label": name, "kind": "enum", "text": text, "lookup": true, "state": "ok" }));
                        prefix.push(chosen);
                    }
                }
                // An array: live reads its box's text (its label, its entries and an item array's add button).
                ParamKind::Array { item, item_label } => {
                    let specs = item_slice(item);
                    // A box of shown items (live routing-curve-tool, Point 0 open): live reads the box as a number
                    // field with its first input's text, then each shown item's fields.
                    let boxed = !(s.hints.has(Hints::DRIVEN_QUERY) || s.hints.has(Hints::ALLOW_ARRAY_FOCUS));
                    let shown = self.shown_items(s.id, values.array(s.id).len());
                    let unfolded = shown.iter().any(|k| !self.closed_items.contains(&format!("{}.{k}", s.id)));
                    if boxed && unfolded {
                        let inner: Vec<Value> = shown.iter().filter(|k| !self.closed_items.contains(&format!("{}.{k}", s.id))).flat_map(|k| self.item_fields(s.id, *k, specs, window, cx)).collect();
                        let state = if self.field_error(s.id).is_some() || inner.iter().any(|f| f["kind"] == "number" && f["state"] == "error") { "error" } else { "ok" };
                        // A selection among its fields (a point on a vertex, live routing-curve-new-edit-reedit; a
                        // later entry's Frames, live cl100-same-off s37): a selection of the shown items' titles and
                        // their selections' chips.
                        let first = inner.iter().find(|f| f["kind"] == "query").or_else(|| inner.iter().find(|f| f["kind"] == "number" || f["kind"] == "text"));
                        match first {
                            Some(f) if f["kind"] == "query" => {
                                // Each open item's title, then its first selection's chips (live cl100-clear s15: two
                                // "? = ?"; cl100-col-frame: "Finish = ?", "Part 1").
                                let mut items = Vec::new();
                                for k in shown.iter().filter(|k| !self.closed_items.contains(&format!("{}.{k}", s.id))) {
                                    items.push(Value::from(match (s.item_template, values.array(s.id).get(*k)) {
                                        (Some(t), Some(it)) => self.item_label(t, it, specs, s.id, *k),
                                        _ => capitalize(item_label),
                                    }));
                                    let own = self.item_fields(s.id, *k, specs, window, cx);
                                    items.extend(own.iter().find(|f| f["kind"] == "query").and_then(|f| f["items"].as_array().cloned()).unwrap_or_default());
                                }
                                // Active and focused as that field (live iso72-point s9: "Curve" active with its Select point).
                                fields.push(json!({ "label": label, "kind": "query", "items": items, "active": f["active"].clone(), "state": state }));
                            }
                            f => {
                                // A text field first reads as text, the checkboxes before it once more without a state
                                // (live cl100-qty s15: "Overrides" text, "All frames" twice).
                                let kind = if f.is_some_and(|f| f["kind"] == "text") { "text" } else { "number" };
                                fields.push(json!({ "label": label, "kind": kind, "text": f.map_or(Value::Null, |f| f["text"].clone()), "focused": f.map_or(Value::Bool(false), |f| f["focused"].clone()), "state": state }));
                                if kind == "text" {
                                    fields.extend(inner.iter().take_while(|g| g["kind"] == "boolean").map(|g| json!({ "label": g["label"].clone(), "kind": "boolean", "checked": g["checked"].clone() })));
                                }
                            }
                        }
                        fields.extend(inner);
                        continue;
                    }
                    // Expandable entry rows (a driven array without COLLAPSE_ARRAY_ITEMS): live's recorder reads each open
                    // entry's fields, the first under the array's label (live fill-new-edit-reedit: "Edges" Position,
                    // then "Continuity" Position).
                    let rows = s.hints.has(Hints::DRIVEN_QUERY) && !s.hints.has(Hints::COLLAPSE_ARRAY_ITEMS) && !s.hints.has(Hints::ALLOW_ARRAY_FOCUS);
                    let n = values.array(s.id).len();
                    if rows && n > 0 {
                        // The array itself reads as its first entry's first input (live: one edge gives "Edges"
                        // Position, then "Continuity" Position; two edges add another "Continuity"; a variable fillet's
                        // vertex gives "Vertices" 5 mm, then "Radius" 5 mm, live fillet-variable-two-vertices-ok).
                        let entries: Vec<Value> = (0..n).filter(|k| !self.closed_items.contains(&format!("{}.{k}", s.id))).flat_map(|k| self.item_fields(s.id, k, specs, window, cx)).collect();
                        // An entry with a selection of its own (Fill's Tangency: Adjacent faces): a selection of the
                        // entries' titles, each followed by its open selections' picks (live fb55-fill-tangent s16:
                        // "[Tangency] Edge of Extrude 1", …; fl91-tangent-two s31: "Face of Extrude 1" after the first).
                        if entries.iter().any(|f| f["kind"] == "query") {
                            let items: Vec<Value> = values
                                .array(s.id)
                                .iter()
                                .enumerate()
                                .flat_map(|(k, it)| {
                                    let open = !self.closed_items.contains(&format!("{}.{k}", s.id));
                                    let picks: Vec<Value> = if open { self.item_fields(s.id, k, specs, window, cx).into_iter().filter(|f| f["kind"] == "query").flat_map(|f| f["items"].as_array().cloned().unwrap_or_default()).collect() } else { Vec::new() };
                                    std::iter::once(Value::from(self.entry_label(s, specs, it, k))).chain(picks)
                                })
                                .collect();
                            let active = self.active_query.as_deref().is_some_and(|a| a == s.id || a.starts_with(&format!("{}.", s.id)));
                            fields.push(json!({ "label": label, "kind": "query", "items": items, "active": active, "state": "ok" }));
                            fields.extend(entries);
                            continue;
                        }
                        match entries.iter().find(|f| f["kind"] == "enum" || f["kind"] == "number") {
                            Some(f) if f["kind"] == "enum" => fields.push(json!({ "label": label, "kind": "enum", "text": f["text"].clone(), "state": "ok" })),
                            // Focused as that input (live fv51-variable-two-vertices s17: the first vertex's Radius).
                            Some(f) => fields.push(json!({ "label": label, "kind": "number", "text": f["text"].clone(), "focused": f["focused"].as_bool().unwrap_or(false), "state": "ok" })),
                            None => {}
                        }
                        fields.extend(entries);
                        continue;
                    }
                    // Collapsed entries, some open (live ahc68-bnd-u): a selection of each entry's title, an open one's
                    // chips after it (of each of its selections: live cs105-normal s33, the Vertex then the Normal), then
                    // the open entries' fields.
                    let open: Vec<usize> = (0..values.array(s.id).len()).filter(|k| self.open_items.contains(&format!("{}.{k}", s.id))).collect();
                    if s.hints.has(Hints::COLLAPSE_ARRAY_ITEMS) && !open.is_empty() {
                        let inner: Vec<Vec<Value>> = open.iter().map(|k| self.item_fields(s.id, *k, specs, window, cx)).collect();
                        let mut items = Vec::new();
                        for (k, it) in values.array(s.id).iter().enumerate() {
                            items.push(Value::from(self.entry_label(s, specs, it, k)));
                            let Some(at) = open.iter().position(|o| *o == k) else { continue };
                            items.extend(inner[at].iter().filter(|f| f["kind"] == "query").flat_map(|f| f["items"].as_array().cloned().unwrap_or_default()));
                        }
                        let active = self.active_query.as_deref().is_some_and(|a| a == s.id || a.starts_with(&format!("{}.", s.id)));
                        let state = if self.field_error(s.id).is_some() { "error" } else { "ok" };
                        fields.push(json!({ "label": label, "kind": "query", "items": items, "active": active, "state": state }));
                        fields.extend(inner.into_iter().flatten());
                        continue;
                    }
                    let picked = s.hints.has(Hints::DRIVEN_QUERY) || s.hints.has(Hints::ALLOW_ARRAY_FOCUS);
                    let mut text = vec![crate::i18n::spec(s.label).to_string()];
                    // A box of folded items: CLEAR, then each item's title and × (live ec67-override s10); Instances to skip
                    // too (live2 ev1214-session-pattern-skip-dots s38).
                    if (!picked || s.hints.has(Hints::ALLOW_ARRAY_FOCUS)) && !values.array(s.id).is_empty() {
                        text.push("CLEAR".into());
                    }
                    for (k, it) in values.array(s.id).iter().enumerate() {
                        text.push(self.entry_label(s, specs, it, k));
                        // A picked list's rows each end in their × (live ui-parity loft-new-edit-reedit).
                        text.push("×".into());
                    }
                    if !picked {
                        text.push(format!("Add {item_label}"));
                    }
                    // Invalid when the feature's error blames it (live ui-parity fill-tool: an empty Edges array).
                    let state = if self.field_error(s.id).is_some() { "error" } else { "ok" };
                    fields.push(json!({ "label": label, "kind": "other", "text": text.join(" "), "state": state }));
                }
                _ => {}
            }
        }
        // Live's recorder keeps an "other" row's first 80 characters (uip state.js; cs62-bent's four Vertices).
        for f in fields.iter_mut().filter(|f| f["kind"] == "other") {
            if let Some(cut) = f["text"].as_str().and_then(|t| t.char_indices().nth(80)).map(|(i, _)| i) {
                let text = f["text"].as_str().unwrap_or_default()[..cut].to_string();
                f["text"] = json!(text);
            }
        }
        // Errors show as the red title (its tooltip says why); the dialog has no message text of its own.
        let red = self.title_red();
        let kind = if self.feature.type_id == "sketch" { "sketch" } else { "feature" };
        // ✓ (none in configure mode or a nested dialog).
        let ok = (!self.configure_mode && !self.nested).then(|| if self.ok_blocked() { "disabled" } else { "enabled" });
        json!({ "title": self.title_text(), "titleState": if red { "error" } else { "ok" }, "kind": kind, "tabs": tabs, "fields": fields, "error": null, "ok": ok })
    }

    /// An array item's shown fields as the parity suite records them (selects, numbers with their icon rows unlabelled,
    /// checkboxes, flips, selections).
    fn item_fields(&self, arr: &str, k: usize, specs: &'static [ParamSpec], window: &Window, cx: &App) -> Vec<Value> {
        let mut values = self.feature.params.clone();
        values.0.shift_remove(arr);
        for (key, x) in self.feature.params.array(arr).get(k).map(|it| it.0.clone()).unwrap_or_default() {
            values.0.insert(key, x);
        }
        let mut out = Vec::new();
        for s in specs.iter().filter(|s| s.is_visible(&values) && !s.hints.has(Hints::ALWAYS_HIDDEN)) {
            let label = if param_icon(self.ty.id, s.id).is_some() { json!("") } else { json!(crate::i18n::spec(s.label)) };
            match &s.kind {
                ParamKind::Enum { options, .. } => {
                    let cur = values.enum_(s.id);
                    let text = options.iter().find(|(id, _)| *id == cur).map(|(_, l)| crate::i18n::spec(l)).unwrap_or_default();
                    out.push(json!({ "label": s.hints.has(Hints::SHOW_LABEL).then_some(label), "kind": "enum", "text": text, "state": "ok" }));
                }
                ParamKind::Bool { .. } if s.hints.has(Hints::OPPOSITE_DIRECTION) || s.hints.has(Hints::OPPOSITE_DIRECTION_CIRCULAR) => {
                    out.push(json!({ "label": "toggle", "kind": "toggle", "checked": values.bool(s.id), "state": "ok" }))
                }
                ParamKind::Bool { .. } => out.push(json!({ "label": label, "kind": "boolean", "checked": values.bool(s.id), "state": "ok" })),
                ParamKind::Num(n) => {
                    let text = values.expr(s.id).map(|e| e.text.clone()).unwrap_or_default();
                    let path = item_path(arr, k, s.id);
                    // Its box clicked has the keyboard (live bs101-magnitude s23: a U profile's Magnitude).
                    let focused = self.input_of(&path, window, cx).is_some_and(|i| i.0);
                    // Out of its range it is red, and its box (live iso72-location-out s13: Location 1.5); while typed, the
                    // state of the value it had (s12).
                    let state = if self.out_of_range(&path, &self.applied_text(&path, &text)) { "error" } else { "ok" };
                    // Out of its box as drawn, in the document's units (live fv51-variable-two-vertices s13: the copied
                    // "0.003*m" reads "3 mm").
                    let shown = if focused { None } else { self.converted_text(&path, *n, &text) };
                    out.push(json!({ "label": label, "kind": "number", "text": shown.unwrap_or(text), "focused": focused, "state": state }));
                }
                ParamKind::Query { .. } => {
                    let refs = values.query(s.id);
                    let items: Vec<String> = refs.iter().map(|r| self.chip_name(r)).collect();
                    let path = item_path(arr, k, s.id);
                    // The entry's own list the error names (live ahc68-bnd-u s22: a U profile of edges that don't join).
                    let state = if self.query_field_error(&path, refs).is_some() { "error" } else { "ok" };
                    out.push(json!({ "label": label, "kind": "query", "items": items, "active": self.active_query.as_deref() == Some(path.as_str()), "state": state }));
                }
                // Cut list's Column and Value (live cl100-clear s10).
                ParamKind::Text { .. } => {
                    let path = item_path(arr, k, s.id);
                    let (focused, text) = self.input_of(&path, window, cx).map(|(f, t, _)| (f, t)).unwrap_or_else(|| (false, values.text(s.id).to_string()));
                    out.push(json!({ "label": label, "kind": "text", "text": text, "focused": focused, "state": "ok" }));
                }
                _ => {}
            }
        }
        out
    }

    /// `state.list` for the open autofill list.
    pub fn ui_list(&self) -> Option<Value> {
        self.completion.as_ref().map(|c| c.ui_state(Some((&self.variables, &self.units))))
    }
}
