//! Preferences › Mouse controls (live DOM `dom/preferences-material-libraries.txt`
//! lines 185–247; the client's `osx-preference-mouse-controls`): the "View
//! settings" preset dropdown, the "3D Part & Assembly" / "2D Drawing" table
//! of what each drag does, the three checkboxes and "Save mouse controls".
//! The settings drive `navigation.rs`.

use crate::navigation::{MouseControls, Preset};
use crate::preferences_window::PreferencesView;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

/// The table: 800 px, three 267 px columns, 28 px header, 80 px rows (the
/// three-line Pan row 86 px).
const TABLE_W: f32 = 800.;
const COL_W: f32 = 267.;
const HEADER_H: f32 = 28.;
const ROW_H: f32 = 80.;
const PAN_ROW_H: f32 = 86.;
/// Browser select (`form-control`): 170x34, 1 px `#aaa`, radius 5.25.
const SELECT_W: f32 = 170.;

pub struct MousePrefsView {
    saved: MouseControls,
    edited: MouseControls,
    /// The select's list (an `OsMenu` native select) is open, and the
    /// field's window bounds to open it under.
    open: Option<Subscription>,
    field_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// When the list last closed: a click on the field that closed it
    /// (mouse down outside the list) must not reopen it.
    closed_at: Option<std::time::Instant>,
}

impl MousePrefsView {
    pub fn new() -> Self {
        let saved = MouseControls::current();
        Self { saved, edited: saved, open: None, field_bounds: Rc::default(), closed_at: None }
    }

    /// Picking a preset (`onSelectedChoiceChange` + `setDefaultMouseScrollDirection`):
    /// SOLIDWORKS ticks "Reverse scroll wheel zoom direction" unless it is the
    /// saved preset (then the saved tick comes back).
    fn pick(&mut self, preset: Preset, cx: &mut Context<Self>) {
        self.edited.preset = preset;
        if preset == Preset::Solidworks {
            self.edited.reverse_scroll = if self.saved.preset != Preset::Solidworks { true } else { self.saved.reverse_scroll };
        }
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.edited.save();
        self.saved = self.edited;
        crate::prefs_general::toast(crate::i18n::tr("Mouse controls updated."), cx);
        cx.notify();
    }

    fn checkbox(id: &'static str, label: &'static str, on: bool) -> Stateful<Div> {
        let name = crate::ui_script::note_control(label, "checkbox", serde_json::json!(on));
        let line = h_flex()
            .id(id)
            .map(|d| crate::ui_script::mark(d, || format!("checkbox:{name}")))
            .h(noshape_ui::item_height(26.))
            .gap(noshape_ui::check_gap(8.))
            .cursor_pointer()
            .text_size(noshape_ui::text_step(14.))
            .line_height(noshape_ui::text_line(21.))
            .text_color(noshape_ui::role::text_primary())
            .map(noshape_ui::page_check);
        noshape_ui::page_setting(line, noshape_ui::page_switch(PreferencesView::checkbox_box(on), on), label)
    }

    /// The browser `<select>` (live 62): closed, the value and a ▼; open, the
    /// native list right under it (170 px, 27 px rows, the highlighted row
    /// blue with white text), drawn by `os_menu` in this window.
    fn select(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.edited.preset;
        let bounds = self.field_bounds.clone();
        div()
            .id("mouse-view-settings")
            .map(|d| {
                let name = crate::ui_script::note_control("View settings", "select", serde_json::json!(current.label()));
                crate::ui_script::mark(d, || format!("field:{name}"))
            })
            .relative()
            .w(px(SELECT_W))
            .h(noshape_ui::item_height(34.))
            .pl(noshape_ui::room(10.))
            .pr(noshape_ui::room(10.))
            .flex()
            .items_center()
            .justify_between()
            .rounded(noshape_ui::corner(5.25))
            .border_1()
            .border_color(if self.open.is_some() { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_control() })
            .bg(noshape_ui::role::surface_panel())
            .cursor_pointer()
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .map(|d| noshape_ui::page_select(d, SELECT_W, self.open.is_some()))
            .child(div().flex_1().min_w_0().truncate().child(current.label()))
            .child(crate::os_ui::select_arrow())
            .child(canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if this.open.take().is_some() || this.closed_at.is_some_and(|t| t.elapsed().as_millis() < 300) {
                    cx.notify();
                    return;
                }
                let view = cx.entity();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                    m = m.native_select(SELECT_W);
                    for preset in Preset::ALL {
                        let v = view.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(preset.label()).checked(preset == current).on_click(move |_, _, cx| v.update(cx, |this, cx| this.pick(preset, cx))));
                    }
                    m
                });
                this.open = Some(cx.subscribe(&menu, |this, _, _: &DismissEvent, cx| {
                    this.open = None;
                    this.closed_at = Some(std::time::Instant::now());
                    cx.notify();
                }));
                let b = this.field_bounds.get();
                crate::os_menu::open_under(b, 1., false, menu, window, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    fn table(&self) -> AnyElement {
        let header = |text: &'static str| {
            div()
                .w(px(COL_W))
                .flex()
                .justify_center()
                .when(!noshape_ui::floating(), |d| d.h(px(HEADER_H)).border_b_1().border_color(noshape_ui::role::border_switched()).line_height(noshape_ui::text_line(16.)))
                .child(text)
        };
        let cell = |text: String| {
            let lines: Vec<String> = text.split('\n').map(|l| l.trim_end().to_string()).collect();
            v_flex().w(px(COL_W)).h_full().pl(noshape_ui::room(10.)).items_center().justify_center().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).children(lines.into_iter().map(|l| div().child(l)))
        };
        let rows = table_rows(&self.edited).into_iter().map(|(name, d3, d2)| {
            h_flex()
                .h(px(if name == "Pan" { PAN_ROW_H } else { ROW_H }))
                .child(div().w(px(COL_W)).h_full().pl(noshape_ui::room(20.)).map(|d| if noshape_ui::floating() { d.flex().items_center() } else { d.pt(noshape_ui::room(23.)) }).text_size(noshape_ui::name_size(16.)).font_weight(noshape_ui::semibold()).line_height(noshape_ui::text_line(24.)).child(name))
                .child(cell(d3))
                .child(cell(d2.to_string()))
        });
        v_flex()
            .w(px(TABLE_W))
            .text_color(noshape_ui::role::text_primary())
            .child(h_flex().text_size(noshape_ui::name_size(16.)).font_weight(noshape_ui::bold()).map(noshape_ui::page_head).child(div().w(px(COL_W))).child(header("3D Part & Assembly")).child(header("2D Drawing")))
            .children(rows)
            .into_any_element()
    }
}

/// The table's rows as shown: Constrained rotate's 3D drag carries "Alt + " unless constrained rotate is the default,
/// then Rotate's does (live2 prefs-1118: ticking the box swaps them at once); the 2D column never has it.
fn table_rows(c: &MouseControls) -> Vec<(&'static str, String, &'static str)> {
    let alt_row = if c.constrained_rotate { 0 } else { 1 };
    c.preset.table().into_iter().enumerate().map(|(i, (name, d3, d2))| (name, if i == alt_row { format!("Alt + {}", crate::i18n::tr(d3)) } else { d3.to_string() }, d2)).collect()
}

impl Default for MousePrefsView {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for MousePrefsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let changed = self.edited != self.saved;
        let e = self.edited;
        crate::ui_script::set_section("Mouse controls");
        let select = self.select(cx);
        let toggle = |f: fn(&mut MouseControls)| {
            cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                f(&mut this.edited);
                cx.notify();
            })
        };
        v_flex()
            .mb(noshape_ui::section_gap(38.))
            .child(
                h_flex()
                    .h(noshape_ui::item_height(32.))
                    .pl(noshape_ui::room(15.))
                    .border_b_1()
                    .border_color(noshape_ui::role::text_primary())
                    .map(noshape_ui::page_section)
                    .child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section_name).child("Mouse controls")),
            )
            .child(
                v_flex()
                    .pl(noshape_ui::room(15.))
                    .pt(noshape_ui::room(15.))
                    .child(div().h(noshape_ui::text_line(21.)).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_name).child("View settings"))
                    .child(div().mt(noshape_ui::room(10.)).child(select))
                    .child(div().mt(noshape_ui::room(25.)).child(self.table()))
                    .child(
                        v_flex()
                            .mt(noshape_ui::room(20.))
                            .child(Self::checkbox("mouse-reverse-scroll", "Reverse scroll wheel zoom direction", e.reverse_scroll).on_click(toggle(|c| c.reverse_scroll = !c.reverse_scroll)))
                            .child(Self::checkbox("mouse-constrained", "Set default rotation behavior to constrained rotate", e.constrained_rotate).on_click(toggle(|c| c.constrained_rotate = !c.constrained_rotate)))
                            .child(Self::checkbox("mouse-pen", "Use pen input as mouse", e.pen_as_mouse).on_click(toggle(|c| c.pen_as_mouse = !c.pen_as_mouse))),
                    )
                    .child(
                        h_flex().mt(noshape_ui::room(24.)).child(
                            div()
                                .id("mouse-save")
                                .map(|d| {
                                    let name = crate::ui_script::note_control("Save mouse controls", "button", serde_json::json!(changed));
                                    crate::ui_script::mark(d, || format!("button:{name}"))
                                })
                                .map(|d| match noshape_ui::floating() {
                                    true => noshape_ui::page_button(d, changed),
                                    false => d
                                        .h(noshape_ui::item_height(34.))
                                        .px(noshape_ui::room(10.5))
                                        .flex()
                                        .items_center()
                                        .rounded(noshape_ui::corner(5.25))
                                        .bg(noshape_ui::role::action_fill())
                                        .text_size(noshape_ui::text_step(14.))
                                        .text_color(noshape_ui::role::text_on_accent())
                                        .when(!changed, |d| d.opacity(noshape_ui::greyed(0.4))),
                                })
                                .when(changed, |d| d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save(cx))))
                                .child("Save mouse controls"),
                        ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{MouseControls, Preset, table_rows};

    /// Live2 prefs-1118: "Set default rotation behavior to constrained rotate" swaps the Alt prefix in the 3D column.
    #[test]
    fn constrained_rotate_as_default_swaps_the_alt_prefix() {
        let mut c = MouseControls { preset: Preset::Onshape, constrained_rotate: false, ..Default::default() };
        let rows = table_rows(&c);
        assert_eq!((rows[0].1.as_str(), rows[1].1.as_str()), ("Right mouse button drag", "Alt + Right mouse button drag"));
        c.constrained_rotate = true;
        let rows = table_rows(&c);
        assert_eq!((rows[0].1.as_str(), rows[1].1.as_str()), ("Alt + Right mouse button drag", "Right mouse button drag"));
        assert!(rows.iter().all(|r| !r.2.starts_with("Alt")), "the 2D column has no Alt prefix");
    }
}
