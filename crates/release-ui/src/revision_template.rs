//! Company settings › Release management › Revisions and part numbers ›
//! Revision table template (live bundle `osx-properties-table-template-list`
//! / `-dialog` / `-columns` with type REVISION_TABLE; behaviours "ui2
//! revision table template editor (bundle)", help image
//! relmgmt-workflows-14). The template sets the columns of drawings'
//! revision tables ([`noshape_model::drawing::tables::RevisionTemplate`]).

use crate::os_ui::{self as os, OsDropdownExt as _};
use crate::release_settings::{release_settings, set_release_settings};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Disableable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::tables::RevisionTemplate;
use std::rc::Rc;

/// The properties "Add column" offers: Onshape's standard Drawing
/// properties in the server's order, after the editor's filters (user and
/// date types allowed for revision tables; Category's type isn't). Live
/// dl-bundles/revtable-template/drawing-properties.json.
pub const COLUMN_CHOICES: [&str; 17] = [
    "Name",
    "Description",
    "Part number",
    "Revision",
    "State",
    "Title 1",
    "Title 2",
    "Title 3",
    "Drawn by",
    "Approver",
    "Date drawn",
    "Date approved",
    "Not revision managed",
    "Last changed date",
    "Last changed by",
    "Revision description",
    "Inspection count",
];

/// Told the template the editor saved.
pub type OnSaved = Rc<dyn Fn(RevisionTemplate, &mut App)>;

/// The Revision column: always there, it has no ×.
const REVISION: &str = "Revision";
/// Name input `maxlength`.
const NAME_MAX: usize = 256;
/// A column box: 130 px × 3em at 14 px.
const BOX_W: f32 = 130.;
const BOX_H: f32 = 42.;

/// A column being dragged to a new place in the editor's strip.
#[derive(Clone)]
struct ColumnDrag(usize, SharedString);

impl Render for ColumnDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        column_box(&self.1, false).opacity(noshape_ui::muted(0.85))
    }
}

/// A column box (`.property-column-cell`): `--os-background-quinary` fill,
/// 1 px `--os-outline-primary`, 14 px / 600 centred on one line with an
/// ellipsis; in capitals with "All uppercase in Drawings".
fn column_box(name: &str, caps: bool) -> Div {
    let text = if caps { name.to_uppercase() } else { name.to_string() };
    div()
        .relative()
        .map(|d| if noshape_ui::floating() { d.min_w(px(BOX_W)) } else { d.w(px(BOX_W)) })
        .h(noshape_ui::md(BOX_H))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .px(px(if noshape_ui::floating() { noshape_ui::t().space.sm } else { 5. }))
        .bg(noshape_ui::role::surface_well())
        .border_1()
        .border_color(noshape_ui::role::text_primary())
        .text_size(noshape_ui::text_step(14.))
        .font_weight(noshape_ui::semibold())
        .text_color(noshape_ui::role::text_primary())
        .when(noshape_ui::floating(), |d| {
            let t = noshape_ui::t();
            d.gap(px(t.space.xs)).bg(noshape_ui::paint(t.surface.control)).border_0().rounded(px(t.radius.control)).font_weight(noshape_ui::medium())
        })
        .child(div().min_w_0().truncate().child(crate::ui::user_text(text)))
}

/// A row of [`column_box`]es, apart as items are in the new look.
fn column_row() -> Div {
    h_flex().when(noshape_ui::floating(), |row| row.gap(px(noshape_ui::t().size.item_gap)))
}

/// The strip of column boxes, read-only (the settings list).
fn columns_strip(t: &RevisionTemplate) -> Div {
    column_row().children(t.columns.iter().map(|c| column_box(c, t.all_caps)))
}

fn edit_look(button: Button) -> Button {
    let t = noshape_ui::t();
    let button = button.rounded(px(t.radius.control));
    if noshape_ui::floating() {
        return button.h(px(t.button.height)).px(px(t.button.padding)).child(div().text_size(px(t.font.size.body)).font_weight(FontWeight(t.button.weight)).child("Edit"));
    }
    button.child(div().text_size(noshape_ui::text_step(12.)).child("Edit")).h(noshape_ui::item_height(24.)).px(noshape_ui::room(8.))
}

/// The "Revision table template" block of the section: its label with the
/// (?) hint, then the list (Name | Columns) with the template's row and
/// its [Edit] button. `on_saved` gets the template the editor saved.
pub fn template_list(t: &RevisionTemplate, on_saved: OnSaved, cx: &App) -> AnyElement {
    let label = h_flex()
        .when(!noshape_ui::floating(), |d| d.items_end())
        .gap(noshape_ui::room(4.))
        .child(noshape_ui::bare_text(div()).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child("Revision table template"))
        .child(div().id("rt-template-help").child(crate::assets::icon("help-gray", 20., cx)).tooltip(crate::ui::tooltip("Edit the template for the revision table in a Drawing.")));
    // Bootstrap row: col-3 | col-7 | col-1 of the 1000 px list, 20 px in.
    let (name_w, cols_w) = (240., 560.);
    let side = if noshape_ui::floating() { noshape_ui::t().space.sm } else { 20. };
    let header = h_flex()
        .min_h(noshape_ui::item_height(34.))
        .px(px(side))
        .border_b_1()
        .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
        .text_size(noshape_ui::text_step(14.))
        .font_weight(noshape_ui::bold())
        .text_color(noshape_ui::role::text_primary())
        .child(div().w(px(name_w)).child("Name"))
        .child(div().w(px(cols_w)).child("Columns"));
    let template = t.clone();
    let row = h_flex()
        .min_h(noshape_ui::item_height(34.))
        .py(noshape_ui::room(8.))
        .px(px(side))
        .text_size(noshape_ui::text_step(14.))
        .text_color(noshape_ui::role::text_primary())
        .child(div().w(px(name_w)).pr(noshape_ui::room(15.)).min_w_0().truncate().child(crate::ui::user_text(t.name.clone())))
        .child(div().map(|d| if noshape_ui::floating() { d.min_w(px(cols_w)) } else { d.w(px(cols_w)) }).overflow_hidden().child(columns_strip(t)))
        .child(
            Button::new("rt-template-edit")
                .when(noshape_ui::floating(), |b| b.ml(px(noshape_ui::t().space.sm)))
                // (By its text, as live's runner finds it: rel-revtable-template.)
                .map(|d| crate::ui_script::mark(d, || "button:Edit".into()))
                .primary()
                .map(edit_look)
                .on_click(move |_, window, cx| open_editor(template.clone(), on_saved.clone(), window, cx)),
        );
    v_flex().pt(noshape_ui::room(14.)).child(label).child(v_flex().map(|d| if noshape_ui::floating() { d.w_full() } else { d.w(noshape_ui::length::page()) }).mt(noshape_ui::room(8.)).mb(noshape_ui::room(25.)).child(header).child(row)).into_any_element()
}

/// The editor: "Edit revision table template".
pub(crate) fn open_editor(t: RevisionTemplate, on_saved: OnSaved, window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| TemplateEditor::new(t, window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        let (form, on_saved) = (form.clone(), on_saved.clone());
        os::modal_doc_page(dialog, "Edit revision table template", 600.).child(form.clone()).on_ok(move |_, _, cx| {
            let t = form.read(cx).template(cx);
            let mut s = release_settings();
            s.revision_table = t.clone();
            set_release_settings(&s);
            crate::prefs_general::toast(format!("{} updated.", t.name), cx);
            on_saved(t, cx);
            true
        })
    });
}

struct TemplateEditor {
    initial: RevisionTemplate,
    name: Entity<InputState>,
    columns: Vec<String>,
    all_caps: bool,
    _subs: Vec<Subscription>,
}

impl TemplateEditor {
    fn new(t: RevisionTemplate, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("New template").default_value(t.name.clone()));
        let sub = cx.subscribe_in(&name, window, |_: &mut Self, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        });
        // The Revision column is always there.
        let mut columns = t.columns.clone();
        if !columns.iter().any(|c| c == REVISION) {
            columns.insert(0, REVISION.to_string());
        }
        Self { all_caps: t.all_caps, columns, initial: t, name, _subs: vec![sub] }
    }

    fn template(&self, cx: &App) -> RevisionTemplate {
        RevisionTemplate { name: self.name.read(cx).value().trim().to_string(), columns: self.columns.clone(), all_caps: self.all_caps }
    }
}

impl Render for TemplateEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.template(cx);
        let name = self.name.read(cx).value().to_string();
        let name_ok = !name.trim().is_empty();
        let html = name.contains('<') && name.contains('>');
        // Save stays off until something changed, with a column and a valid name.
        let can_save = name_ok && !html && !self.columns.is_empty() && current != self.initial;
        let line = |color, words: String| {
            let words = div().debug_selector(|| "rt-name-note".into()).child(words);
            noshape_ui::bare_text(div()).text_size(noshape_ui::text_step(14.)).text_color(color).child(words)
        };
        let status = if html {
            line(noshape_ui::role::text_invalid(), "Field cannot contain HTML.".into())
        } else if !name_ok {
            line(noshape_ui::role::text_invalid(), "Valid template name is required.".into())
        } else {
            line(noshape_ui::role::text_primary(), format!("{} characters remaining", NAME_MAX.saturating_sub(name.trim().chars().count())))
        };
        // Add column: the properties not used yet.
        let unused: Vec<&'static str> = COLUMN_CHOICES.iter().copied().filter(|c| !self.columns.iter().any(|x| x == c)).collect();
        let menu_view = cx.entity();
        let add = div().ml(noshape_ui::room(20.)).id("rt-add-column").tooltip(crate::ui::tooltip("Add columns to the template")).child(
            Button::new("rt-add-column-btn")
                .child(crate::os_ui::opens_menu("Add column", 4., crate::ui::menu_arrow("drawing-tool-caret", 10., noshape_ui::role::text_primary())).text_size(noshape_ui::text_step(13.)))
                .h(noshape_ui::sm(22.))
                .px(noshape_ui::room(10.))
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .map(noshape_ui::pane_button)
                .os_dropdown_menu("rt-add-column-menu", false, move |mut m, _, _| {
                    if unused.is_empty() {
                        return m.item(crate::os_menu::OsMenuItem::new("No columns available").disabled(true));
                    }
                    for c in &unused {
                        let (v, c) = (menu_view.clone(), c.to_string());
                        m = m.item(crate::os_menu::OsMenuItem::new(c.clone()).on_click(move |_, _, cx| {
                            v.update(cx, |this, cx| {
                                this.columns.push(c.clone());
                                cx.notify();
                            })
                        }));
                    }
                    m
                }),
        );
        let caps = self.all_caps;
        let boxes = self.columns.iter().enumerate().map(|(i, c)| {
            let removable = c != REVISION;
            div()
                .id(("rt-col", i))
                .debug_selector(move || format!("rt-col-{i}"))
                .cursor_move()
                .child(column_box(c, caps).when(removable, |d| {
                    let sign = crate::ui::glyph("close", 10., noshape_ui::role::text_primary());
                    d.child(
                        div()
                            .id(("rt-col-x", i))
                            .debug_selector(move || format!("rt-col-x-{i}"))
                            .map(|x| match noshape_ui::floating() {
                                true => noshape_ui::end_button(x, noshape_ui::t().size.control - 2. * noshape_ui::t().size.border, noshape_ui::t().radius.control - noshape_ui::t().size.border, px(noshape_ui::t().space.sm), sign),
                                false => x.absolute().top(noshape_ui::spaced(2.)).right(noshape_ui::spaced(2.)).opacity(noshape_ui::muted(0.5)).hover(|d| d.opacity(noshape_ui::whole(0.3))).child(sign),
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                if i < this.columns.len() {
                                    this.columns.remove(i);
                                    cx.notify();
                                }
                            })),
                    )
                }))
                .on_drag(ColumnDrag(i, c.clone().into()), |d, _, _, cx| cx.new(|_| d.clone()))
                .drag_over::<ColumnDrag>(|d, _, _, _| noshape_ui::drop_into(d, |d| d.opacity(noshape_ui::muted(0.6))))
                .on_drop(cx.listener(move |this, d: &ColumnDrag, _, cx| {
                    let from = d.0;
                    if from != i && from < this.columns.len() && i < this.columns.len() {
                        let c = this.columns.remove(from);
                        this.columns.insert(i, c);
                        cx.notify();
                    }
                }))
        });
        let check = h_flex()
            .id("rt-all-caps")
            .gap(noshape_ui::check_gap(4.))
            .cursor_pointer()
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .map(noshape_ui::page_check)
            .map(|line| {
                let own = crate::preferences_window::PreferencesView::checkbox_box(self.all_caps);
                noshape_ui::page_setting(line, noshape_ui::page_switch(own, self.all_caps), "All uppercase in Drawings")
            })
            // As wide as the dialog's fields, not as a page's.
            .when(noshape_ui::switches(), |row| row.max_w_full())
            .debug_selector(|| "rt-all-caps".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.all_caps = !this.all_caps;
                cx.notify();
            }));
        v_flex()
            .min_h(px(noshape_ui::t().release.columns))
            .child(
                v_flex()
                    .p(noshape_ui::room(15.))
                    .gap(noshape_ui::room(15.))
                    .child(
                        v_flex()
                            .gap(noshape_ui::room(5.))
                            .child(os::field_label("Name"))
                            .child(gpui_kit::base::input::input_frame(div().debug_selector(|| "rt-name".into()).h(noshape_ui::item_height(34.)).border_1().rounded(noshape_ui::corner(4.)).border_color(noshape_ui::role::border_control()).flex().items_center().map(noshape_ui::input_box).child(Input::new(&self.name).appearance(false).px(noshape_ui::typed_side(10.)).text_size(noshape_ui::text_step(14.)))))
                            .child(status),
                    )
                    .child(
                        v_flex()
                            .child(h_flex().mb(noshape_ui::room(10.)).items_end().when(noshape_ui::floating(), |d| d.items_center()).child(os::field_label("Property columns").debug_selector(|| "rt-columns-label".into()).when(noshape_ui::floating(), |d| d.pt_0())).child(div().debug_selector(|| "rt-add".into()).child(add)))
                            .child(div().id("rt-columns").overflow_x_scroll().child(column_row().children(boxes))),
                    )
                    .child(check),
            )
            .child(div().flex_1())
            .child(os::modal_footer().child(os::modal_ok(os::primary_button("ok", "Save changes").disabled(!can_save))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
    }
}
