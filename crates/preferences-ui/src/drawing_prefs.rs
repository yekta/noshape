//! Preferences › Drawings (live drawing/482, dom/preferences-drawings.txt;
//! the client's `osx-preference-drawings`): "Background color of model space
//! (imported DWG and DXF files)" with the select [Dark view (default), Light
//! view] and "Save drawing settings", faded until the choice changes. Stored
//! in `preferences.json` with the other page settings (`ListPrefs`).

use crate::preferences_window::ListPrefs;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

/// The select (live 482: 250x34 at the section's left edge).
const SELECT_W: f32 = 250.;
/// The two options, in the live order.
const OPTIONS: [(&str, bool); 2] = [("Dark view (default)", false), ("Light view", true)];

pub struct DrawingPrefsView {
    saved: bool,
    edited: bool,
    /// The select's list (an `OsMenu` native select) is open, and the
    /// field's window bounds to open it under.
    open: Option<Subscription>,
    field_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// When the list last closed: a click on the field that closed it must
    /// not reopen it.
    closed_at: Option<std::time::Instant>,
}

impl DrawingPrefsView {
    pub(crate) fn new() -> Self {
        let saved = ListPrefs::load().drawing_light_model_space;
        Self { saved, edited: saved, open: None, field_bounds: Rc::default(), closed_at: None }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let mut prefs = ListPrefs::load();
        prefs.drawing_light_model_space = self.edited;
        prefs.save();
        self.saved = self.edited;
        crate::prefs_general::toast(crate::i18n::tr("Drawing settings updated."), cx);
        cx.notify();
    }

    /// The browser `<select>`: closed, the value and a ▼; open, the native
    /// list right under it, drawn by `os_menu` in this window.
    fn select(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.edited;
        let bounds = self.field_bounds.clone();
        let label = OPTIONS.iter().find(|o| o.1 == current).map_or("", |o| o.0);
        div()
            .id("drawing-background-selector")
            .map(|d| {
                let name = crate::ui_script::note_control("Background color of model space (imported DWG and DXF files)", "select", serde_json::json!(label));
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
            .rounded(noshape_ui::corner(3.))
            .border_1()
            .border_color(if self.open.is_some() { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_control() })
            .bg(noshape_ui::role::surface_panel())
            .cursor_pointer()
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .map(|d| noshape_ui::page_select(d, SELECT_W, self.open.is_some()))
            .child(div().flex_1().min_w_0().truncate().child(label))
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
                    for (label, light) in OPTIONS {
                        let v = view.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(label).checked(light == current).on_click(move |_, _, cx| {
                            v.update(cx, |this, cx| {
                                this.edited = light;
                                cx.notify();
                            })
                        }));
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
}

impl Render for DrawingPrefsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let changed = self.edited != self.saved;
        crate::ui_script::set_section("Drawings");
        let select = self.select(cx);
        v_flex()
            .child(
                h_flex()
                    .h(noshape_ui::item_height(32.))
                    .pl(noshape_ui::room(15.))
                    .border_b_1()
                    .border_color(noshape_ui::role::text_primary())
                    .map(noshape_ui::page_section)
                    .child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section_name).child("Drawings")),
            )
            .child(
                v_flex()
                    .pl(noshape_ui::room(15.))
                    .pt(noshape_ui::room(16.))
                    .child(div().h(noshape_ui::text_line(21.)).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_name).child("Background color of model space (imported DWG and DXF files)"))
                    .child(div().mt(noshape_ui::room(9.)).child(select))
                    .child(
                        h_flex().mt(noshape_ui::room(24.)).child(
                            div()
                                .id("drawing-prefs-save")
                                .map(|d| {
                                    let name = crate::ui_script::note_control("Save drawing settings", "button", serde_json::json!(changed));
                                    crate::ui_script::mark(d, || format!("button:{name}"))
                                })
                                .map(|d| match noshape_ui::floating() {
                                    true => noshape_ui::page_button(d, changed),
                                    false => d
                                        .h(noshape_ui::item_height(33.))
                                        .px(noshape_ui::room(11.))
                                        .flex()
                                        .items_center()
                                        .rounded(noshape_ui::corner(3.))
                                        .bg(noshape_ui::role::action_fill())
                                        .text_size(noshape_ui::text_step(14.))
                                        .text_color(noshape_ui::role::text_on_accent())
                                        .when(!changed, |d| d.opacity(noshape_ui::greyed(0.4))),
                                })
                                .when(changed, |d| d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save(cx))))
                                .child("Save drawing settings"),
                        ),
                    ),
            )
    }
}
