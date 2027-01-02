//! "Search history" ▾: which changes the Documents page's Versions and history and the Versions and history panel list.

use crate::date_time_field::DateTimeField;
use crate::os_ui as os;
use gpui_kit::component::Disableable as _;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::document::TabId;
use noshape_ops::history_filter::{HistoryFilter, ModifiedBy};
use std::rc::Rc;

type BoundsCell = Rc<std::cell::Cell<Bounds<Pixels>>>;

/// The panel beside its fields: their labels and its edges.
const LABELS: f32 = 112.;

const FILTER_KINDS: [(&str, &str, &str); 5] = [("partstudio", "part-studio", "Part Studio"), ("assembly", "assembly", "Assembly"), ("drawing", "drawing", "Drawing"), ("featurestudio", "feature-studio", "Feature Studio"), ("file", "file", "File")];

/// The search ▾ panel (live documents/117, dom/documents-history-search-filter):
/// 260 px, white, 1 px `#d7d7d7`, radius 4, shadow 0 6 12 .2; 100 px label
/// column (11 px `#666`), 148 px fields; Reset | Search.
pub struct HistoryFilterPanel {
    open: bool,
    /// When a press outside of it closed it.
    closed_at: Option<std::time::Instant>,
    edit: HistoryFilter,
    applied: HistoryFilter,
    dates: [Entity<DateTimeField>; 2],
    tabs: Vec<(TabId, String)>,
}

impl HistoryFilterPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Live: native date-time inputs (live2 2405 (c)).
        let dates = [cx.new(DateTimeField::new), cx.new(DateTimeField::new)];
        for d in &dates {
            cx.observe(d, |_, _, cx| cx.notify()).detach();
        }
        Self { open: false, closed_at: None, edit: HistoryFilter::default(), applied: HistoryFilter::default(), dates, tabs: Vec::new() }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// What Search was last clicked with.
    pub fn applied(&self) -> &HistoryFilter {
        &self.applied
    }

    /// The caret's click; `tabs`: those of the document whose history is searched.
    pub fn toggle(&mut self, tabs: Vec<(TabId, String)>, cx: &mut Context<Self>) {
        // The press that just closed it (outside the panel) doesn't reopen it.
        if self.closed_at.take().is_some_and(|at| at.elapsed() < std::time::Duration::from_millis(700)) {
            return;
        }
        self.open = !self.open;
        self.tabs = tabs;
        cx.notify();
    }
}

/// The new look's Search history field: its arrow opens `filter` under it.
pub fn history_search(id: &'static str, typed: &Entity<InputState>, filter: &Entity<HistoryFilterPanel>, toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Div {
    let t = noshape_ui::t();
    let (open, set) = (filter.read(cx).is_open(), filter.read(cx).applied().is_active());
    let more = os::search_more(id, set || open).map(|d| crate::ui_script::mark(d, || "button:Search history filter".into())).on_click(toggle);
    let under = px(t.search.height + t.space.xs);
    div()
        .flex_1()
        .min_w_0()
        .relative()
        .child(crate::ui_script::mark(div(), || "field:Search history".into()).child(os::search_field_more(typed, more, cx)))
        .when(open, |d| d.child(deferred(div().absolute().top(under).right_0().child(filter.clone())).with_priority(2)))
}

impl Render for HistoryFilterPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let edit = self.edit.clone();
        // (The new look's letters are wider: a date and its time need more room.)
        let field_w = if noshape_ui::floating() { 190. } else { 148. };
        let field_h = if noshape_ui::floating() { noshape_ui::t().size.control } else { 34. };
        // The new look has the same room on all four sides and between any two rows.
        let new = noshape_ui::floating();
        let (inset, row) = (if new { noshape_ui::t().space.md } else { 5. }, px(noshape_ui::row_gap(14.)));
        // The new look's labels stand level with their field.
        let label = |t: &'static str| div().w(px(if new { 110. - 2. * inset } else { 100. })).flex_none().map(|d| if new { d.h(px(field_h)).flex().items_center() } else { d.pt(noshape_ui::spaced(12.)).pl(noshape_ui::spaced(4.)) }).text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_secondary()).child(t);
        // Select lists hang under their field (bounds recorded on paint).
        let (tab_anchor, by_anchor): (BoundsCell, BoundsCell) = Default::default();
        let under = |a: &BoundsCell| {
            let b = a.get();
            point(b.left(), b.bottom())
        };
        let select = |id: &'static str, name: &'static str, text: String, anchor: &BoundsCell| {
            let probe = anchor.clone();
            h_flex()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("field:{name}")))
                .relative()
                .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                .w(px(field_w))
                .h(px(field_h))
                .pl(noshape_ui::spaced(8.))
                .pr(noshape_ui::room(6.))
                .border_b_1()
                .border_color(noshape_ui::role::field_line())
                .cursor_pointer()
                .text_size(noshape_ui::text_step(14.))
                .map(|d| noshape_ui::page_select(d, field_w, false))
                .text_color(noshape_ui::role::text_primary())
                .child(div().flex_1().min_w_0().truncate().child(text))
                .child(if noshape_ui::floating() { os::select_arrow() } else { os::glyph(os::GLYPH_CARET, 10., noshape_ui::role::text_secondary()) })
        };
        let tab_name = edit.tab.and_then(|t| self.tabs.iter().find(|x| x.0 == t)).map(|t| t.1.clone()).unwrap_or_else(|| "Any".into());
        let view = cx.entity();
        let tabs = self.tabs.clone();
        let ta = tab_anchor.clone();
        // The chosen tab's name is its tooltip (live ver-filter-tab: a long name is truncated in the box).
        let tab_select = select("hist-f-tab", "Tab", tab_name.clone(), &tab_anchor)
            .when(edit.tab.is_some(), |d| d.tooltip(crate::ui::user_tooltip(tab_name.clone())))
            .on_click(move |_: &ClickEvent, window, cx| {
            let (view, tabs) = (view.clone(), tabs.clone());
            let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                m = m.select_list(field_w);
                let v = view.clone();
                m = m.item(crate::os_menu::OsMenuItem::new("Any").on_click(move |_, _, cx| v.update(cx, |t, cx| {
                    t.edit.tab = None;
                    cx.notify();
                })));
                for (id, name) in &tabs {
                    let (v, id) = (view.clone(), *id);
                    m = m.item(crate::os_menu::OsMenuItem::new(name.clone()).on_click(move |_, _, cx| v.update(cx, |t, cx| {
                        t.edit.tab = Some(id);
                        cx.notify();
                    })));
                }
                m
            });
            crate::os_menu::open(under(&ta), menu, window, cx);
        });
        let view = cx.entity();
        let ba = by_anchor.clone();
        let by_select = select("hist-f-by", "Modified by", edit.by.label().into(), &by_anchor).on_click(move |_: &ClickEvent, window, cx| {
            let view = view.clone();
            let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                m = m.select_list(field_w);
                for by in ModifiedBy::ALL {
                    let v = view.clone();
                    m = m.item(crate::os_menu::OsMenuItem::new(by.label()).on_click(move |_, _, cx| v.update(cx, |t, cx| {
                        t.edit.by = by;
                        cx.notify();
                    })));
                }
                m
            });
            crate::os_menu::open(under(&ba), menu, window, cx);
        });
        let mut types = h_flex().joined().w(px(field_w)).flex_wrap().gap(noshape_ui::room(6.)).pl(px(if new { 0. } else { 3. })).pt(px(if noshape_ui::floating() { noshape_ui::t().space.xxs } else { 4. }));
        for (kind, icon, tip) in FILTER_KINDS {
            let on = edit.kinds.contains(&kind);
            types = types.child(crate::ui::icon_button(SharedString::from(format!("hist-f-kind-{kind}")), icon, 30., on, cx).tooltip(tip).map(|d| crate::ui_script::mark(d, || format!("button:Tab types:{tip}"))).on_click(cx.listener(move |t, _: &ClickEvent, _, cx| {
                if let Some(i) = t.edit.kinds.iter().position(|k| *k == kind) {
                    t.edit.kinds.remove(i);
                } else {
                    t.edit.kinds.push(kind);
                }
                cx.notify();
            })));
        }
        let any_kind = !edit.kinds.is_empty();
        crate::ui_script::note_dialog(|| {
            let kinds: Vec<&str> = FILTER_KINDS.iter().filter(|k| edit.kinds.contains(&k.0)).map(|k| k.2).collect();
            let fields = serde_json::json!([
                { "label": "Tab", "kind": "enum", "text": tab_name },
                { "label": "Tab types", "kind": "list", "items": kinds },
                { "label": "Modified by", "kind": "enum", "text": edit.by.label() },
                { "label": "Start date", "kind": "string", "text": self.dates[0].read(cx).text() },
                { "label": "End date", "kind": "string", "text": self.dates[1].read(cx).text() },
            ]);
            serde_json::json!({ "title": "Search history", "kind": "other", "tabs": [], "fields": fields, "error": null })
        });
        let date = |f: &Entity<crate::date_time_field::DateTimeField>, tip: &'static str| div().map(|d| crate::ui_script::mark(d, || format!("field:{tip}"))).w(px(field_w)).h(px(field_h)).pl(noshape_ui::outside_field(4.)).border_b_1().border_color(noshape_ui::role::field_line()).map(noshape_ui::input_box).flex().items_center().id(tip).tooltip(crate::ui::tooltip(tip)).child(f.clone());
        // Live: Search is off while a date is partly typed (an invalid date-time input).
        let dates_ok = !self.dates[0].read(cx).is_partial() && !self.dates[1].read(cx).is_partial();
        v_flex()
            .id("hist-filter-panel")
            .occlude()
            .shares_rows()
            .w(px(LABELS + field_w))
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_subtle())
            .rounded(px(noshape_ui::t().radius.popup))
            .shadow(noshape_ui::popup_shadow(6., 12., 0.2))
            .map(noshape_ui::page_popover)
            .px(px(inset))
            .when(new, |d| d.py(px(inset)))
            .text_color(noshape_ui::role::text_primary())
            .on_mouse_down_out(cx.listener(|t, _: &MouseDownEvent, window, cx| {
                if !crate::os_menu::open_in(window, cx) {
                    t.open = false;
                    t.closed_at = Some(std::time::Instant::now());
                    cx.notify();
                }
            }))
            .child(h_flex().h(px(if new { field_h } else { 36. })).items_start().child(label("Tab")).child(tab_select))
            .child(
                h_flex()
                    .mt(row)
                    .items_start()
                    .child(label("Tab types"))
                    .child(
                        v_flex().w(px(field_w)).child(types).child(
                            h_flex().justify_end().pt(noshape_ui::room(3.)).child(
                                div()
                                    .id("hist-f-clear")
                                    .map(|d| crate::ui_script::mark(d, || "button:Clear".into()))
                                    .h(noshape_ui::text_line(27.))
                                    .px(noshape_ui::room(7.))
                                    .flex()
                                    .items_center()
                                    .rounded(noshape_ui::corner(3.5))
                                    .border_1()
                                    .border_color(noshape_ui::role::border_control())
                                    .text_size(noshape_ui::text_step(12.25))
                                    .text_color(noshape_ui::role::text_hint())
                                    .map(|d| noshape_ui::off_label(d, !any_kind, 0.4))
                                    .when(any_kind, |d| d.cursor_pointer().text_color(noshape_ui::role::text_primary()))
                                    .map(|d| noshape_ui::pane_push(d, true))
                                    .child("Clear")
                                    .on_click(cx.listener(|t, _: &ClickEvent, _, cx| {
                                        t.edit.kinds.clear();
                                        cx.notify();
                                    })),
                            ),
                        ),
                    ),
            )
            .child(h_flex().mt(row).h(px(if new { field_h } else { 36. })).items_start().child(label("Modified by")).child(by_select))
            .child(h_flex().mt(row).items_start().child(label("Date modified")).child(v_flex().gap(row).child(date(&self.dates[0], "Start date")).child(date(&self.dates[1], "End date"))))
            .child(
                h_flex()
                    .justify_end()
                    .joined()
                    .gap(px(if new { noshape_ui::t().space.sm } else { 4. }))
                    .pt(row)
                    .when(!new, |d| d.pb(noshape_ui::spaced(10.)).pr(noshape_ui::spaced(5.)))
                    .child(os::secondary_button("hist-f-reset", "Reset", cx).on_click(cx.listener(|t, _: &ClickEvent, _, cx| {
                        t.edit = HistoryFilter::default();
                        t.applied = HistoryFilter::default();
                        for d in t.dates.clone() {
                            d.update(cx, |d, cx| d.clear(cx));
                        }
                        cx.notify();
                    })))
                    .child(os::primary_button("hist-f-search", "Search").disabled(!dates_ok).on_click(cx.listener(move |t, _: &ClickEvent, _, cx| {
                        if !dates_ok {
                            return;
                        }
                        [t.edit.from, t.edit.to] = [0, 1].map(|i| t.dates[i].read(cx).millis());
                        t.applied = t.edit.clone();
                        t.open = false;
                        cx.notify();
                    }))),
            )
    }
}
