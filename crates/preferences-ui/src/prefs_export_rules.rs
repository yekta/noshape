//! My account › Preferences › User export rules (live behaviours "Preferences
//! › User export rules" and "ui2 10-22 05:00", prefs/er-900…931, 1876–1883,
//! dom/preferences-export-rules*): rules per object type and file format that
//! name exported files from `${property}` placeholders.

use crate::os_ui as os;
use crate::preferences_window::PreferencesView;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState, Position};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::export_rules::{self as er, ExportElement, ExportRule, ExportRules};
use std::cell::RefCell;
use std::rc::Rc;

fn tr(s: &str) -> SharedString {
    crate::i18n::tr(s).into()
}


fn saved_rules() -> Vec<ExportRule> {
    crate::export_naming::rules().rules
}

fn save_rules(rules: Vec<ExportRule>) {
    crate::export_naming::set_rules(&ExportRules { rules });
}

#[derive(Default)]
pub struct ExportRulesPrefsView;

impl Render for ExportRulesPrefsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rules = saved_rules();
        crate::ui_script::set_section("User export rules");
        crate::ui_script::note_control("Rules", "list", serde_json::json!(rules.iter().map(|r| serde_json::json!([r.element.label(), r.format, r.template])).collect::<Vec<_>>()));
        crate::ui_script::note_control("Add export rule…", "button", serde_json::json!(true));
        let help = div()
            .id("er-help")
            .child(crate::assets::icon("help-gray", 18., cx))
            .tooltip(crate::ui::tooltip(tr("Name exported files automatically. A rule makes the name from the object's properties.")))
            .into_any_element();
        let view = cx.entity();
        let body: AnyElement = if rules.is_empty() {
            // Live (prefs/1919): the note 43 px under the rule, the button 107.
            div().pl(px(if noshape_ui::floating() { noshape_ui::t().form.text_inset } else { 6. })).pt(noshape_ui::room(16.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::empty_line).child(tr("You have not added any export rules.")).into_any_element()
        } else {
            // Live 1877: Scope | Format | Convention | [Edit] [Remove], creation order.
            let new = noshape_ui::floating();
            let side = noshape_ui::room(if new { 8. } else { 10. });
            let cell = |w: f32, t: SharedString| div().w(px(w)).flex_none().px(side).truncate().child(t);
            let small = |id: SharedString, label: SharedString| match noshape_ui::floating() {
                true => noshape_ui::page_row_button(div().id(id)).child(label),
                false => div().id(id).h(noshape_ui::item_height(24.)).px(noshape_ui::room(8.)).flex().items_center().rounded(noshape_ui::corner(3.)).bg(noshape_ui::role::accent_fill()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_on_accent()).cursor_pointer().child(label),
            };
            let mut table = v_flex().mr(noshape_ui::room(15.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_label).child(h_flex().h(noshape_ui::lg(44.)).border_b_1().border_color(noshape_ui::role::border_rule()).font_weight(noshape_ui::bold()).map(noshape_ui::page_head).child(cell(180., tr("Scope"))).child(cell(220., tr("Format"))).child(div().flex_1().px(side).child(tr("Convention"))));
            for (i, r) in rules.iter().enumerate() {
                let (v1, v2) = (view.clone(), view.clone());
                table = table.child(
                    h_flex()
                        .h(noshape_ui::lg(44.))
                        .border_b_1()
                        .border_color(noshape_ui::role::border_rule())
                        .map(noshape_ui::page_line)
                        .child(cell(180., tr(r.element.label())))
                        .child(cell(220., tr(&r.format)))
                        .child(div().flex_1().min_w_0().px(side).truncate().child(r.template.clone()))
                        .child(
                            h_flex()
                                .joined()
                                .gap(noshape_ui::room(4.))
                                .when(!new, |d| d.pr(noshape_ui::room(10.)))
                                .child(small(SharedString::from(format!("er-edit-{i}")), tr("Edit")).map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section(&format!("Edit {}", i + 1))))).on_click(move |_, window, cx| open_dialog(v1.clone(), Some(i), window, cx)))
                                .child(small(SharedString::from(format!("er-remove-{i}")), tr("Remove")).map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section(&format!("Remove {}", i + 1))))).on_click(move |_, _, cx| {
                                    // Live: removed at once, no confirmation.
                                    let mut rules = saved_rules();
                                    if i < rules.len() {
                                        let gone = rules.remove(i);
                                        save_rules(rules);
                                        crate::prefs_general::toast(crate::i18n::tr("Successfully removed export rule with convention: __convention__").replace("__convention__", &gone.template), cx);
                                        v2.update(cx, |_, cx| cx.notify());
                                    }
                                })),
                        ),
                );
            }
            table.into_any_element()
        };
        let view_add = cx.entity();
        let add_gap = if rules.is_empty() { 53. } else { 26. };
        v_flex()
            // The next section's rule 50 px under the button (live 1919).
            .mb(noshape_ui::section_gap(18.))
            .child(PreferencesView::heading(tr("User export rules"), Some(help)))
            .child(
                v_flex()
                    .pl(noshape_ui::room(15.))
                    .pt(noshape_ui::room(14.))
                    .child(body)
                    .child(h_flex().mt(noshape_ui::section_foot(add_gap)).child(div().map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section("Add export rule…")))).child(os::primary_button("er-add", tr("Add export rule…")).on_click(move |_, window, cx| open_dialog(view_add.clone(), None, window, cx))))),
            )
    }
}

/// The dialog's state across renders.
struct Edit {
    scope: ExportElement,
    format: usize,
    /// The autocomplete list: open, and the highlighted entry.
    complete: Option<usize>,
    list: ScrollHandle,
}

/// "Add export rule" (`editing` None) or "Edit export rule" (live er-902, 911).
pub(crate) fn open_dialog(view: Entity<ExportRulesPrefsView>, editing: Option<usize>, window: &mut Window, cx: &mut App) {
    let existing = editing.and_then(|i| saved_rules().get(i).cloned());
    let scope = existing.as_ref().map_or(ExportElement::Part, |r| r.element);
    let format = existing.as_ref().and_then(|r| scope.formats().iter().position(|f| *f == r.format)).unwrap_or(0);
    let state = Rc::new(RefCell::new(Edit { scope, format, complete: None, list: ScrollHandle::new() }));
    let conv = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).default_value(existing.as_ref().map_or("${name}".to_string(), |r| r.template.clone())));
    {
        let st = state.clone();
        window
            .subscribe(&conv, cx, move |input, ev: &InputEvent, window, cx| {
                if let InputEvent::Change = ev {
                    // Typing after `${` opens the completion list (live er-904).
                    let s = input.read(cx);
                    let open = open_token(&s.value(), s.cursor()).is_some();
                    let mut e = st.borrow_mut();
                    e.complete = open.then_some(0);
                    window.refresh();
                }
            })
            .detach();
    }
    // Live (prefs-export-rule-add): nothing has the keyboard when it opens (typing goes nowhere).
    window.open_dialog(cx, move |dialog, _, cx| {
        let (scope, format_ix, complete) = {
            let e = state.borrow();
            (e.scope, e.format, e.complete)
        };
        let text = conv.read(cx).value().to_string();
        let error = er::validate(&text, scope);
        let remaining = er::MAX_TEMPLATE.saturating_sub(text.chars().count());
        // Live er-902: each bold label with its (?) 7 px after, the control
        // 5 px under it, 14 px between the groups.
        let label = |t: &'static str, tip: &'static str, id: &'static str, cx: &App| {
            h_flex()
                .h(noshape_ui::text_line(21.))
                .mb(noshape_ui::room(5.))
                .gap(noshape_ui::room(7.))
                .text_size(noshape_ui::text_step(14.))
                .font_weight(noshape_ui::bold())
                .text_color(noshape_ui::role::text_primary())
                .map(noshape_ui::bare_text)
                .child(tr(t))
                .child(div().id(id).child(crate::assets::icon("help-gray", 18., cx)).tooltip(crate::ui::tooltip(tr(tip))))
        };
        let st1 = state.clone();
        let scope_select = os::select_field("er-scope", ExportElement::ALL.iter().map(|s| crate::i18n::tr(s.label())).collect(), ExportElement::ALL.iter().position(|s| *s == scope).unwrap_or(0), move |i, window, _| {
            let mut e = st1.borrow_mut();
            e.scope = ExportElement::ALL[i];
            e.format = 0;
            window.refresh();
        });
        let st2 = state.clone();
        let format_select = os::select_field("er-format", scope.formats().iter().map(|f| crate::i18n::tr(f)).collect(), format_ix, move |i, window, _| {
            st2.borrow_mut().format = i;
            window.refresh();
        });
        // The convention: a one-line monospace field whose placeholders are
        // blue when valid for the scope and red otherwise (an overlay over
        // the field's own, transparent, text).
        let mono = noshape_ui::mono("Roboto Mono");
        let runs = colored_runs(&text, scope);
        let overlay = StyledText::new(text.clone()).with_highlights(runs);
        // Live er-902: an ACE line 40 high, #999 border, 12 px text 17 px in.
        let field = div()
            .relative()
            .h(noshape_ui::md(40.))
            .rounded(noshape_ui::corner(3.))
            .border_1()
            .border_color(if error.is_some() { noshape_ui::role::text_invalid() } else { noshape_ui::role::prefs_rule_line() })
            .bg(noshape_ui::role::surface_panel())
            .map(|d| noshape_ui::page_input(d, error.is_some()))
            .font_family(mono.clone())
            .text_size(noshape_ui::typed_size(12.))
            .child(div().absolute().top_0().bottom_0().left(noshape_ui::field_side(17.)).right(noshape_ui::spaced(6.)).flex().items_center().overflow_hidden().whitespace_nowrap().text_color(noshape_ui::role::text_primary()).child(overlay))
            .child(Input::new(&conv).appearance(false).text_color(gpui_kit::transparent_black()).font_family(mono).text_size(noshape_ui::typed_size(12.)).pl(noshape_ui::field_side(16.)).h_full());
        // The completion list under the field.
        let candidates = completions(&text, conv.read(cx).cursor(), scope);
        let list = complete.filter(|_| !candidates.is_empty()).map(|sel| {
            let sel = sel.min(candidates.len() - 1);
            let mut col = noshape_ui::under(v_flex().id("er-complete").debug_selector(|| "er-complete".into()).absolute().occlude(), 42.).left_0().w(noshape_ui::length::panel()).max_h(px(noshape_ui::t().prefs.complete)).overflow_y_scroll().track_scroll(&state.borrow().list).bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_field()).shadow(noshape_ui::dialog_shadow(5., 10., 0.2)).map(noshape_ui::page_menu).text_size(noshape_ui::text_step(13.)).font_family(noshape_ui::mono("Roboto Mono"));
            for (k, (name, meta)) in candidates.iter().enumerate() {
                let (c2, n2) = (conv.clone(), name.to_string());
                col = col.child(
                    h_flex()
                        .id(("er-c", k))
                        .h(noshape_ui::md(22.))
                        .px(noshape_ui::menu_text_side(6.))
                        .cursor_pointer()
                        .map(noshape_ui::menu_row)
                        .when(k == sel, |d| d.bg(noshape_ui::role::prefs_complete_on()))
                        .map(|d| noshape_ui::answering(d, k == sel))
                        .child(div().flex_1().child(name.to_string()))
                        .child(div().text_color(noshape_ui::role::text_hint()).child(tr(meta)))
                        .on_click(move |_, window, cx| accept(&c2, &n2, window, cx)),
                );
            }
            // Over the dialog, or the count under the field is drawn across it.
            deferred(col).with_priority(gpui_kit::base::POPUP_PRIORITY).into_any_element()
        });
        let (st_keys, conv_keys, cands) = (state.clone(), conv.clone(), candidates.clone());
        let field_box = div()
            .relative()
            .debug_selector(|| "er-convention".into())
            // Up / Down / Enter / Esc drive the open list; Ctrl+Space opens it.
            .capture_key_down(move |e: &KeyDownEvent, window, cx| {
                let k = e.keystroke.key.as_str();
                let mut s = st_keys.borrow_mut();
                if k == "space" && e.keystroke.modifiers.control {
                    s.complete = Some(0);
                    cx.stop_propagation();
                    window.refresh();
                    return;
                }
                let Some(sel) = s.complete.filter(|_| !cands.is_empty()) else { return };
                let mut go = |to: usize| {
                    s.complete = Some(to);
                    s.list.scroll_to_item(to);
                };
                match k {
                    "down" => go((sel + 1).min(cands.len() - 1)),
                    "up" => go(sel.saturating_sub(1)),
                    "escape" => s.complete = None,
                    "enter" | "tab" => {
                        drop(s);
                        let name = cands[sel.min(cands.len() - 1)].0.to_string();
                        accept(&conv_keys, &name, window, cx);
                    }
                    _ => return,
                }
                cx.stop_propagation();
                window.refresh();
            })
            .child(field)
            .children(list);
        let (st_ok, conv_ok, view_ok) = (state.clone(), conv.clone(), view.clone());
        crate::ui_script::note_dialog(|| {
            let fields = serde_json::json!([
                { "label": "Scope", "kind": "select", "value": scope.label() },
                { "label": "Format", "kind": "select", "value": scope.formats().get(format_ix).copied() },
                { "label": "Convention", "kind": "input", "value": text },
            ]);
            let title = if editing.is_some() { "Edit export rule" } else { "Add export rule" };
            let ok = if editing.is_some() { "Save changes" } else { "Add" };
            // Live reads the body's text: the labels, each select's options, the convention and the count under it.
            let scopes: Vec<&str> = ExportElement::ALL.iter().map(|e| e.label()).collect();
            let mut body = vec!["Scope".to_string(), scopes.join(" "), "Format".into(), scope.formats().join(" "), "Convention".into()];
            body.extend((!text.is_empty()).then(|| text.clone()));
            body.push(format!("{remaining} characters remaining"));
            body.extend(error.map(str::to_string));
            serde_json::json!({ "kind": "modal", "title": title, "fields": fields, "buttons": [ok, "Cancel"], "ok": if error.is_some() { "disabled" } else { "enabled" }, "text": body.join(" ") })
        });
        os::modal_doc_page(dialog, tr(if editing.is_some() { "Edit export rule" } else { "Add export rule" }), 600.)
            .child(
                os::modal_body()
                    .pt(noshape_ui::room(10.))
                    .pb(noshape_ui::room(23.))
                    .gap_0()
                    .child(label("Scope", "The rule is used for objects of this type.", "er-scope-help", cx))
                    .child(crate::ui_script::mark(div().child(scope_select), || "field:Scope".into()))
                    .child(label("Format", "The rule is used for exports in this file format.", "er-format-help", cx).mt(noshape_ui::room(14.)))
                    .child(crate::ui_script::mark(div().child(format_select), || "field:Format".into()))
                    .child(label("Convention", "The name the file gets. Write ${propertyName} to put a property in it. Blue ones work; red ones don't exist or aren't active.", "er-conv-help", cx).mt(noshape_ui::room(14.)))
                    .child(field_box)
                    // Live er-902: 14 px body text right under the field.
                    .child(div().map(noshape_ui::bare_text).h(noshape_ui::text_line(21.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(crate::i18n::tr("__count__ characters remaining").replace("__count__", &remaining.to_string())))
                    .when_some(error, |d, e| d.child(div().map(noshape_ui::bare_text).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_invalid()).child(tr(e)))),
            )
            .footer(
                os::modal_footer()
                    .child(os::modal_ok(os::dimmed(os::primary_button("er-ok", tr(if editing.is_some() { "Save changes" } else { "Add" })), error.is_some())))
                    .child(os::modal_cancel(os::cancel_button("er-cancel", tr("Cancel"), cx))),
            )
            .on_ok(move |_, _, cx| {
                let (scope, format) = {
                    let e = st_ok.borrow();
                    (e.scope, e.scope.formats().get(e.format).copied().unwrap_or(er::ALL_FORMATS).to_string())
                };
                let convention = conv_ok.read(cx).value().to_string();
                if er::validate(&convention, scope).is_some() {
                    return false;
                }
                let mut rules = saved_rules();
                if (ExportRules { rules: rules.clone() }).conflicts(scope, &format, editing) {
                    // Live er-919: the dialog closes with an error toast; nothing is saved.
                    crate::prefs_general::toast_error(crate::i18n::tr("Unable to save export rule. Another export rule already exists for that combination of company, object type, category, and file format."), cx);
                    return true;
                }
                let rule = ExportRule { element: scope, format, template: convention.clone() };
                match editing {
                    Some(i) if i < rules.len() => rules[i] = rule,
                    _ => rules.push(rule),
                }
                save_rules(rules);
                let msg = if editing.is_some() { "Successfully updated export rule with convention: __convention__" } else { "Successfully added export rule with convention: __convention__" };
                crate::prefs_general::toast(crate::i18n::tr(msg).replace("__convention__", &convention), cx);
                view_ok.update(cx, |_, cx| cx.notify());
                true
            })
    });
}

/// The `${…` being typed before the caret: its start (after `${`) and text.
fn open_token(text: &str, caret: usize) -> Option<(usize, String)> {
    let before = text.get(..caret)?;
    let at = before.rfind("${")?;
    let typed = &before[at + 2..];
    (!typed.contains('}')).then(|| (at + 2, typed.to_string()))
}

/// The scope's variables matching what is typed after `${` (live: fuzzy).
fn completions(text: &str, caret: usize, scope: ExportElement) -> Vec<(&'static str, &'static str)> {
    let typed = open_token(text, caret).map(|(_, t)| t.to_lowercase()).unwrap_or_default();
    scope
        .variables()
        .iter()
        .filter(|(n, _)| {
            let n = n.to_lowercase();
            let mut it = n.chars();
            typed.chars().all(|c| it.any(|x| x == c))
        })
        .copied()
        .collect()
}

/// Complete the token before the caret with `name}`.
fn accept(input: &Entity<InputState>, name: &str, window: &mut Window, cx: &mut App) {
    let (text, caret) = {
        let s = input.read(cx);
        (s.value().to_string(), s.cursor())
    };
    let Some((start, _)) = open_token(&text, caret) else { return };
    // Replace the rest of the name under the caret and its `}` too.
    let rest = text[caret..].trim_start_matches(|c: char| c.is_alphanumeric() || c == '.' || c == '_');
    let rest = rest.strip_prefix('}').unwrap_or(rest);
    let new = format!("{}{}}}{}", &text[..start], name, rest);
    let at = (start + name.len() + 1) as u32;
    input.update(cx, |s, cx| {
        s.set_value(new, window, cx);
        s.set_cursor_position(Position { line: 0, character: at }, window, cx);
    });
}

/// A valid placeholder: ACE's keyword colour, blue (amber `#cda869` in
/// dark, live dk-pref-export-rule-add-dialog).
fn valid_color() -> Rgba {
    noshape_ui::role::prefs_placeholder()
}

/// Colour runs for the convention: valid placeholders blue, others red.
fn colored_runs(text: &str, scope: ExportElement) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    er::placeholders(text, scope)
        .into_iter()
        .map(|p| (p.range, HighlightStyle { color: Some(if p.valid { valid_color() } else { noshape_ui::role::text_invalid() }.into()), ..Default::default() }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn completion_follows_the_typed_token() {
        assert_eq!(open_token("A_${na", 6), Some((4, "na".into())));
        assert_eq!(open_token("A_${name}", 9), None);
        let c = completions("${pn", 4, ExportElement::Part);
        assert!(c.iter().any(|(n, _)| *n == "partNumber"));
        assert!(!completions("${partNumber", 12, ExportElement::PartStudio).iter().any(|(n, _)| *n == "partNumber"));
    }
}
