//! Onshape's Create Drawing dialog: drawing name (editable in the title),
//! Existing templates (standard filter All / ANSI / ISO / JIS, template
//! list) or a Custom template (standard, size, units, projection, title
//! block), and the Suggested views / No views option.
//!
//! Any view asks for it with [`request_create_drawing`] (part, assembly or
//! "+" menu); the workspace shows the dialog, creates the Drawing tab and,
//! for No views, starts placing a view of the source at the cursor.

use crate::os_ui as os;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::create::DrawingSource;
use noshape_model::drawing::tb_lang::TitleLanguage;
use noshape_model::drawing::templates::DrawingTemplate;
use noshape_ops::drawing::{CUSTOM_UNITS, CustomTemplate, TemplateRow, ZONE_COUNTS, custom_sizes, template_rows};
use parking_lot::Mutex;

/// A pending "create drawing" request (set by a view, taken by the workspace).
#[derive(Clone, Debug)]
pub struct CreateRequest {
    pub source: Option<DrawingSource>,
    /// Prefilled drawing name (the part / assembly name).
    pub name: Option<String>,
    /// Another document's version instead of `source` (live 2464: an assembly instance's Create Drawing of <part>…
    /// makes the drawing here and opens Insert view on that version).
    pub external: Option<ExternalSource>,
}

/// A Part Studio (or one of its parts) of another document's version.
#[derive(Clone, Debug)]
pub struct ExternalSource {
    /// Its `ExternalRef` key.
    pub key: String,
    pub tab: noshape_model::document::TabId,
    pub part: Option<noshape_model::BodyId>,
    /// "<document> <version>".
    pub label: String,
}

static REQUEST: Mutex<Option<CreateRequest>> = Mutex::new(None);

/// Ask the workspace to open the Create Drawing dialog.
pub fn request_create_drawing(req: CreateRequest, window: &mut Window, cx: &mut App) {
    *REQUEST.lock() = Some(req);
    window.dispatch_action(Box::new(crate::actions::CreateDrawing), cx);
}

/// Part Studio › "Create Drawing of Sketch N…": the Create Drawing dialog
/// for a sketch view of feature `sketch` (named after the sketch).
pub fn request_create_drawing_of_sketch(tab: noshape_model::document::TabId, sketch: noshape_model::FeatureId, sketch_name: &str, window: &mut Window, cx: &mut App) {
    let source = noshape_model::drawing::create::DrawingSource { tab, part: None, config: Default::default(), sketch: Some(sketch), flat: false };
    request_create_drawing(CreateRequest { external: None, source: Some(source), name: Some(sketch_name.to_string()) }, window, cx);
}

pub fn take_request() -> Option<CreateRequest> {
    REQUEST.lock().take()
}


/// Template sources of the Existing templates tab (label, icon).
const SOURCES: [(&str, &str); 6] = [("Noshape", "noshape-logo"), ("Owned by me", "src-owned"), ("Recently opened", "src-recent"), ("Created by me", "src-created"), ("Shared with me", "src-shared"), ("Public", "src-public")];

pub enum CreateDrawingEvent {
    Create { name: String, template: DrawingTemplate, source: Option<DrawingSource>, suggested: bool, dwt: Option<Box<DwtTab>> },
    Cancel,
}

/// A DWT tab of the document or of another one, listed under "Created by
/// me" (live request 1627: text rows Template | Document | Owner, the DWTs
/// of every document).
#[derive(Clone, Debug)]
pub struct DwtTab {
    pub name: String,
    pub document: String,
    /// The document's owner ("" while unknown).
    pub owner: String,
    pub data_base64: std::sync::Arc<str>,
}

/// "Created by me" in [`SOURCES`].
const CREATED_BY_ME: usize = 3;
/// "Recently opened" in [`SOURCES`].
const RECENT: usize = 2;

/// The templates of the drawings created here, most recent first (live 1706:
/// the dialog opens on Recently opened, ordered that way, its top row
/// selected). Kept in the config dir as one file name per line.
fn recent_templates() -> Vec<String> {
    std::fs::read_to_string(crate::paths::config_dir().join("recent_drawing_templates.txt")).map(|s| s.lines().map(str::to_string).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

fn remember_template(file: &str) {
    let mut list = recent_templates();
    list.retain(|f| f != file);
    list.insert(0, file.to_string());
    list.truncate(20);
    let dir = crate::paths::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("recent_drawing_templates.txt"), list.join("\n") + "\n");
}

/// The Options choice last created with (live2 drw-create-1118: Suggested views / No views is remembered; "No views" at
/// first), in the config dir `dir`.
fn remembered_suggested(dir: &std::path::Path) -> bool {
    std::fs::read_to_string(dir.join("drawing_create_options.txt")).is_ok_and(|s| s.trim() == "suggested")
}

fn remember_suggested(dir: &std::path::Path, suggested: bool) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(dir.join("drawing_create_options.txt"), if suggested { "suggested\n" } else { "no views\n" });
}

pub struct CreateDrawingDialog {
    source: Option<DrawingSource>,
    dwts: Vec<DwtTab>,
    selected_dwt: Option<usize>,
    name: Entity<InputState>,
    rows: Vec<TemplateRow>,
    /// Template source (index into [`SOURCES`]; 0 = the built-in templates, "Noshape").
    source_filter: usize,
    /// Recently opened: indices into `rows`, most recent first.
    recent: Vec<usize>,
    /// ☐ Show noshape drawing templates (live "Show Onshape drawing
    /// templates": the recent list gains the built-in ones).
    show_builtin: bool,
    /// Standard filter: "All", "ANSI", "ISO", "JIS".
    standard: &'static str,
    selected: usize,
    /// Custom template tab and its choices.
    custom: bool,
    ct: CustomTemplate,
    suggested: bool,
    pub focus: FocusHandle,
    /// Template list scrolling (the preselected template is scrolled into view).
    list_scroll: ScrollHandle,
}

impl EventEmitter<CreateDrawingEvent> for CreateDrawingDialog {}

impl Focusable for CreateDrawingDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}


impl CreateDrawingDialog {
    /// The other documents' DWTs (found in the background), after this
    /// document's; the owner of this document's rows too.
    pub fn add_dwts(&mut self, more: Vec<DwtTab>, own_owner: Option<String>, cx: &mut Context<Self>) {
        if let Some(o) = own_owner {
            for t in self.dwts.iter_mut().filter(|t| t.owner.is_empty()) {
                t.owner = o.clone();
            }
        }
        self.dwts.extend(more);
        cx.notify();
    }

    /// `default_name`: the name Onshape suggests ("Part 1 Drawing 1", or "Drawing 1" without a source).
    pub fn new(req: CreateRequest, default_name: String, dwts: Vec<DwtTab>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).default_value(default_name));
        let rows = template_rows();
        // Live 1706: Recently opened with the last used template on top and
        // selected; before any drawing (no history), the built-in list with
        // ANSI_A_INCH.dwt whatever the units (live drawing/01, qa5 D1).
        let recent: Vec<usize> = recent_templates().iter().filter_map(|f| rows.iter().position(|r| r.file == f)).collect();
        let source_filter = if recent.is_empty() { 0 } else { RECENT };
        let selected = recent.first().copied().unwrap_or_else(|| rows.iter().position(|r| r.file == "ANSI_A_INCH.dwt").unwrap_or(0));
        let scroll_to = if recent.is_empty() { selected } else { 0 };
        Self {
            source: req.source,
            dwts,
            selected_dwt: None,
            name,
            rows,
            source_filter,
            recent,
            show_builtin: false,
            standard: "All",
            selected,
            custom: false,
            ct: CustomTemplate::new(),
            // Onshape preselects "No views" (the first view follows the cursor), then the last choice.
            suggested: remembered_suggested(&crate::paths::config_dir()),
            focus: cx.focus_handle(),
            list_scroll: {
                // Item 0 is the header row.
                let h = ScrollHandle::new();
                h.scroll_to_item(scroll_to + 1);
                h
            },
        }
    }

    fn template(&self) -> Option<DrawingTemplate> {
        if self.custom {
            return self.ct.template();
        }
        self.rows.get(self.selected).map(|r| r.template)
    }

    fn accept(&mut self, cx: &mut Context<Self>) {
        let Some(template) = self.template() else { return };
        let name = self.name.read(cx).value().trim().to_string();
        // No source: there are no views to suggest.
        let suggested = self.suggested && self.source.is_some();
        let dwt = self.selected_dwt.filter(|_| !self.custom && self.source_filter == CREATED_BY_ME).and_then(|i| self.dwts.get(i).cloned()).map(Box::new);
        if !self.custom && self.source_filter == CREATED_BY_ME && dwt.is_none() {
            return;
        }
        if !self.custom && dwt.is_none()
            && let Some(r) = self.rows.get(self.selected)
        {
            remember_template(r.file);
        }
        if self.source.is_some() {
            remember_suggested(&crate::paths::config_dir(), self.suggested);
        }
        cx.emit(CreateDrawingEvent::Create { name, template, source: self.source.clone(), suggested, dwt });
    }

    /// Recently opened with these templates alone: the first one's file.
    #[cfg(test)]
    pub(crate) fn show_recent(&mut self, recent: Vec<usize>, cx: &mut Context<Self>) -> Option<&'static str> {
        (self.source_filter, self.show_builtin, self.recent) = (RECENT, false, recent);
        cx.notify();
        self.recent.first().map(|&i| self.rows[i].file)
    }

    fn visible_rows(&self) -> Vec<usize> {
        let all: Vec<usize> = match self.source_filter {
            0 => (0..self.rows.len()).collect(),
            // Live (behaviours "Create Drawing … templates"): only the
            // recently used until "Show Onshape drawing templates".
            RECENT if self.show_builtin => self.recent.iter().copied().chain((0..self.rows.len()).filter(|i| !self.recent.contains(i))).collect(),
            RECENT => self.recent.clone(),
            _ => Vec::new(),
        };
        all.into_iter().filter(|i| self.standard == "All" || self.rows[*i].standard == self.standard).collect()
    }

    fn render_existing(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let std_tab = |label: &'static str, cur: &'static str, cx: &mut Context<Self>| {
            let on = label == cur;
            crate::ui_script::mark(div(), move || format!("tab:{label}"))
                .id(SharedString::from(format!("cd-std-{label}")))
                .w(noshape_ui::text_width(88.))
                .py(noshape_ui::spaced(6.))
                .text_center()
                .text_size(noshape_ui::text_step(13.))
                .cursor_pointer()
                .text_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_primary() })
                // Live drawing/01: the current standard is blue, semibold and underlined.
                .when(on, |d| d.font_weight(noshape_ui::semibold()))
                .when(on && !noshape_ui::floating(), |d| d.underline())
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.standard = label;
                    if let Some(&first) = this.visible_rows().first()
                        && !this.visible_rows().contains(&this.selected)
                    {
                        this.selected = first;
                    }
                    cx.notify();
                }))
        };
        let cur = self.standard;
        let mut list = v_flex().id("cd-templates").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.list_scroll);
        list = list.child(
            h_flex()
                .flex_none()
                .h(noshape_ui::md(30.))
                .px(if noshape_ui::floating() { noshape_ui::text_inset() } else { noshape_ui::spaced(10.) })
                .text_size(noshape_ui::text_step(14.))
                .font_weight(noshape_ui::semibold())
                // Live drawing/01: the list is too narrow for Owner, which shows as "…".
                .child(div().w(px(noshape_ui::padded_side(209., 190.))).child("Template"))
                .child(div().w(px(noshape_ui::padded_side(200., 248.))).child("Document"))
                .child(div().flex_1().child(if noshape_ui::floating() { "Owner" } else { "…" })),
        );
        // Created by me: the DWT tabs of this document, then of the others
        // (text rows, live 1627).
        if self.source_filter == CREATED_BY_ME {
            if self.dwts.is_empty() {
                list = list.child(noshape_ui::empty_list_line(div().px(noshape_ui::spaced(10.)).py(noshape_ui::room(7.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary())).when(noshape_ui::floating(), |d| d.px(noshape_ui::text_inset())).child("No templates. Export a drawing as DWT (Store file in a new tab) to make one."));
            }
            for (i, t) in self.dwts.iter().enumerate() {
                let sel = self.selected_dwt == Some(i);
                list = list.child(
                    h_flex()
                        .id(SharedString::from(format!("cd-dwt-{i}")))
                        .flex_none()
                        .h(noshape_ui::md(30.))
                        .px(if noshape_ui::floating() { noshape_ui::text_inset() } else { noshape_ui::spaced(10.) })
                        .text_size(noshape_ui::text_step(14.))
                        .cursor_pointer()
                        .when(sel, |d| noshape_ui::chosen_row(d, noshape_ui::role::accent_outline()).font_weight(noshape_ui::semibold()))
                        .map(noshape_ui::list_row)
                        .when(!sel, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                        .child(div().w(px(noshape_ui::padded_side(209., 190.))).truncate().child(t.name.clone()))
                        .child(div().w(px(noshape_ui::padded_side(200., 248.))).truncate().child(t.document.clone()))
                        .child(div().flex_1().truncate().child(if t.owner.is_empty() { "…".to_string() } else { t.owner.clone() }))
                        .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                            this.selected_dwt = Some(i);
                            if ev.click_count() >= 2 {
                                this.accept(cx);
                            }
                            cx.notify();
                        })),
                );
            }
        }
        let visible = self.visible_rows();
        if visible.is_empty() && self.source_filter != CREATED_BY_ME {
            list = list.child(noshape_ui::empty_list_line(div().px(noshape_ui::spaced(10.)).py(noshape_ui::room(7.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary())).when(noshape_ui::floating(), |d| d.px(noshape_ui::text_inset())).child("No templates for this standard."));
        }
        for i in visible {
            let r = self.rows[i];
            let sel = i == self.selected;
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("cd-row-{i}")))
                    .flex_none()
                    .h(noshape_ui::md(30.))
                    .px(if noshape_ui::floating() { noshape_ui::text_inset() } else { noshape_ui::spaced(10.) })
                    .text_size(noshape_ui::text_step(14.))
                    .cursor_pointer()
                    // Live (drawing/01): the chosen row is `#b2ddf6` and bold.
                    .when(sel, |d| noshape_ui::chosen_row(d, noshape_ui::role::accent_outline()).font_weight(noshape_ui::semibold()))
                    .map(noshape_ui::list_row)
                    .when(!sel, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                    .child(div().w(px(noshape_ui::padded_side(209., 190.))).truncate().child(r.file))
                    .child(div().w(px(noshape_ui::padded_side(200., 248.))).truncate().child(r.document))
                    .child(div().flex_1().child(if noshape_ui::floating() { "Noshape" } else { "…" }))
                    .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                        this.selected = i;
                        if ev.click_count() >= 2 {
                            this.accept(cx);
                        }
                        cx.notify();
                    })),
            );
        }
        h_flex()
            .size_full()
            .items_start()
            .child(
                // Template sources (Onshape's document filters); only
                // Onshape's own templates exist locally.
                {
                    let mut col = v_flex().w(noshape_ui::text_width(196.)).h_full().pr(noshape_ui::room(7.)).border_r_1().border_color(noshape_ui::rule(noshape_ui::role::border_pane()));
                    for (i, (label, icon)) in SOURCES.iter().enumerate() {
                        let on = i == self.source_filter;
                        col = col.child(
                            crate::ui_script::mark(h_flex(), move || format!("button:{label}"))
                                .id(SharedString::from(format!("cd-src-{i}")))
                                .h(noshape_ui::md(32.))
                                .gap(noshape_ui::between(6.))
                                .pl(noshape_ui::spaced(6.))
                                .cursor_pointer()
                                .text_size(noshape_ui::text_step(14.67))
                                .when(on && !noshape_ui::floating(), |d| d.border_l_4().border_color(noshape_ui::role::accent_fill()).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::accent_fill()))
                                .when(on && noshape_ui::floating(), |d| noshape_ui::chosen_row(d.pl(noshape_ui::spaced(10.)), noshape_ui::role::accent_outline()))
                                .map(noshape_ui::list_row)
                                .when(!on, |d| d.pl(noshape_ui::spaced(10.)).text_color(noshape_ui::role::text_primary()).hover(|d| d.bg(noshape_ui::role::row_hover())))
                                .child(crate::assets::icon(&crate::assets::icon_path(icon), 20., cx))
                                .child(*label)
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.source_filter = i;
                                    // Live 1706: another list selects its first row.
                                    if let Some(&first) = this.visible_rows().first() {
                                        this.selected = first;
                                    }
                                    cx.notify();
                                })),
                        );
                    }
                    col
                },
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .pl(noshape_ui::room(10.5))
                    .child(h_flex().h(noshape_ui::md(42.)).flex_none().border_b_1().border_color(noshape_ui::role::border_subtle()).map(|d| noshape_ui::tabs_of(d, 0., 320.)).when(noshape_ui::floating(), |d| d.mt(px(0.))).child(std_tab("All", cur, cx)).child(std_tab("ANSI", cur, cx)).child(std_tab("ISO", cur, cx)).child(std_tab("JIS", cur, cx)))
                    .child(list)
                    .when(self.source_filter == RECENT, |e| {
                        e.child(div().flex_none().py(noshape_ui::spaced(6.)).child(crate::drawing_chrome::DrCheckbox::new("cd-show-builtin").label("Show Noshape drawing templates").checked(self.show_builtin).on_click(cx.listener(|this, v: &bool, _, cx| {
                            this.show_builtin = *v;
                            cx.notify();
                        }))))
                    }),
            )
            .into_any_element()
    }

    fn render_custom(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Live drawing/02: two columns split by a 1 px `#d0dbe5` rule; labels
        // right-aligned (14 px, `#333`), 35 px rows; choices are blue
        // semibold with a 3 px blue underline when chosen, `#666` otherwise;
        // dropdowns 120 x 24 with blue semibold text.
        let ct = self.ct;
        let label = |w: f32, text: &'static str| div().w(px(w)).flex_none().text_right().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(22.)).text_color(noshape_ui::role::text_primary()).child(text);
        let row = |w: f32, text: &'static str, body: AnyElement| h_flex().min_h(noshape_ui::md(35.)).gap(noshape_ui::between(16.)).items_center().child(label(w, text)).child(body);
        let choice = |id: String, text: &'static str, on: bool, cx: &mut Context<Self>, f: Box<dyn Fn(&mut CustomTemplate)>| {
            let name = format!("button:{id}");
            crate::ui_script::mark(div(), move || name)
                .id(SharedString::from(id))
                .mr(noshape_ui::spaced(15.))
                .pt(noshape_ui::spaced(2.))
                .text_size(noshape_ui::text_step(14.))
                .cursor_pointer()
                .when(on, |d| d.font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::accent_fill()).pb(noshape_ui::spaced(1.)).border_b(noshape_ui::chosen_line()).border_color(noshape_ui::role::accent_fill()))
                .when(!on, |d| d.text_color(noshape_ui::role::text_secondary()).pb(noshape_ui::spaced(4.)))
                .map(|d| noshape_ui::pane_choice(d, on))
                .child(text)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    f(&mut this.ct);
                    cx.notify();
                }))
        };
        let entity = cx.entity().downgrade();
        let drop = |id: &'static str, options: Vec<String>, current: usize, f: fn(&mut CustomTemplate, usize)| {
            let entity = entity.clone();
            let label = options.get(current).cloned().unwrap_or_default();
            let bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
            let probe = bounds.clone();
            crate::ui_script::mark(div(), move || format!("dropdown:{id}"))
                .id(id)
                .relative()
                .w(noshape_ui::length::field_lg())
                .h(noshape_ui::md(24.))
                .flex()
                .items_center()
                .pl(noshape_ui::spaced(10.))
                .pr(noshape_ui::spaced(6.))
                .border_1()
                .border_color(noshape_ui::role::text_quiet())
                .bg(noshape_ui::role::surface_panel())
                .map(noshape_ui::input_box)
                .cursor_pointer()
                .text_size(noshape_ui::text_step(14.))
                .when(!noshape_ui::floating(), |d| d.font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::accent_fill()))
                .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                .child(div().flex_1().truncate().child(label))
                .child(os::glyph(os::GLYPH_CARET, 8., noshape_ui::role::text_mark()))
                .on_click(move |_, window, cx| {
                    let (options, b, entity) = (options.clone(), bounds.get(), entity.clone());
                    let width = f32::from(b.size.width);
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                        m = m.select_list(width);
                        for (i, o) in options.iter().enumerate() {
                            let entity = entity.clone();
                            m = m.item(crate::os_menu::OsMenuItem::new(o.clone()).checked(i == current).on_click(move |_, window, cx| {
                                let _ = entity.update(cx, |this, cx| {
                                    f(&mut this.ct, i);
                                    cx.notify();
                                });
                                window.refresh();
                            }));
                        }
                        m
                    });
                    crate::os_menu::open_under(b, 0., false, menu, window, cx);
                })
        };
        let tile = |id: &'static str, text: &'static str, icon: &'static str, on: bool, cx: &mut Context<Self>, first: bool| {
            crate::ui_script::mark(v_flex(), move || format!("button:{text}"))
                .id(id)
                .w(noshape_ui::text_width(140.))
                .h(noshape_ui::text_line(90.))
                .items_center()
                .justify_center()
                .gap(noshape_ui::room(3.5))
                .rounded(noshape_ui::corner(4.))
                .text_size(noshape_ui::text_step(12.))
                .bg(if on { noshape_ui::role::border_related() } else { noshape_ui::role::surface_panel() })
                .when(on, |d| d.border_b(noshape_ui::chosen_line()).border_color(noshape_ui::role::accent_fill()).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::accent_fill()))
                .when(!on, |d| d.border_1().border_color(noshape_ui::role::border_control()).text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::page_tile(d, on))
                .cursor_pointer()
                .child(div().when(!on, |d| d.opacity(noshape_ui::muted(0.6))).child(crate::assets::icon(&crate::assets::icon_path(icon), 64., cx)))
                .child(text)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ct.first_angle = first;
                    cx.notify();
                }))
        };
        let standards = ["ANSI", "ISO", "JIS"].into_iter().fold(noshape_ui::tabs_at(h_flex(), 0.), |r, s| r.child(choice(format!("cd-cs-{s}"), s, ct.standard == s, cx, Box::new(move |t| t.set_standard(s)))));
        let sizes: Vec<String> = custom_sizes(ct.standard).iter().map(|(_, s)| s.list_name().to_string()).collect();
        let units = CUSTOM_UNITS.iter().position(|(u, _)| *u == ct.units).unwrap_or(0);
        let zones: Vec<String> = ZONE_COUNTS.iter().map(|n| n.to_string()).collect();
        let zone_at = |n: u32| ZONE_COUNTS.iter().position(|z| *z == n).unwrap_or(0);
        let left = v_flex()
            .w(noshape_ui::length::panel_wide())
            .flex_none()
            .pr(noshape_ui::spaced(6.))
            .child(row(133., "Standard", standards.into_any_element()))
            .child(row(133., "Language", drop("cd-lang", TitleLanguage::ALL.iter().map(|l| l.name().to_string()).collect(), ct.language, |t, i| t.language = i).into_any_element()))
            .child(row(133., "Size", drop("cd-size", sizes, ct.size, |t, i| t.set_size(i)).into_any_element()))
            .child(row(133., "Units", drop("cd-units", CUSTOM_UNITS.iter().map(|(_, n)| n.to_string()).collect(), units, |t, i| t.units = CUSTOM_UNITS[i].0).into_any_element()))
            .child(
                h_flex()
                    .min_h(noshape_ui::xl(45.))
                    .gap(noshape_ui::between(16.))
                    .items_center()
                    .child(div().w(noshape_ui::text_width(133.)).flex_none().text_right().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(22.)).text_color(noshape_ui::role::text_primary()).child("Decimal").child(div().child("separator")))
                    .child(noshape_ui::tabs_at(h_flex(), 0.).child(choice("cd-dec-period".into(), "Period (12.34)", !ct.comma, cx, Box::new(|t| t.comma = false))).child(choice("cd-dec-comma".into(), "Comma (12,34)", ct.comma, cx, Box::new(|t| t.comma = true)))),
            )
            .child(
                h_flex()
                    .mt(noshape_ui::spaced(4.))
                    .gap(noshape_ui::between(16.))
                    .items_start()
                    .child(label(133., "Projection").mt(noshape_ui::spaced(10.)))
                    .child(h_flex().gap(noshape_ui::between(5.)).child(tile("cd-proj-3", "Third angle (ANSI)", "projection-third-angle", !ct.first_angle, cx, false)).child(tile("cd-proj-1", "First angle (ISO)", "projection-first-angle", ct.first_angle, cx, true))),
            );
        let right = v_flex()
            .flex_1()
            .pt(noshape_ui::spaced(11.))
            .child(row(122., "Border", noshape_ui::tabs_at(h_flex(), 0.).child(choice("cd-border-on".into(), "Include", ct.border, cx, Box::new(|t| t.border = true))).child(choice("cd-border-off".into(), "Do not include", !ct.border, cx, Box::new(|t| t.border = false))).into_any_element()))
            // Live 815-a: "Do not include" hides the zone rows.
            .when(ct.border, |c| {
                c.child(row(122., "Horizontal zones", drop("cd-hzones", zones.clone(), zone_at(ct.zones[0]), |t, i| t.zones[0] = ZONE_COUNTS[i]).into_any_element()))
                    .child(row(122., "Vertical zones", drop("cd-vzones", zones, zone_at(ct.zones[1]), |t, i| t.zones[1] = ZONE_COUNTS[i]).into_any_element()))
                    .child(row(122., "Start zones", noshape_ui::tabs_at(h_flex(), 0.).child(choice("cd-start-br".into(), "Bottom right", !ct.top_left, cx, Box::new(|t| t.top_left = false))).child(choice("cd-start-tl".into(), "Top left", ct.top_left, cx, Box::new(|t| t.top_left = true))).into_any_element()))
            })
            .child(row(122., "Titleblock", noshape_ui::tabs_at(h_flex(), 0.).child(choice("cd-tb-on".into(), "Include", ct.title_block, cx, Box::new(|t| t.title_block = true))).child(choice("cd-tb-off".into(), "Do not include", !ct.title_block, cx, Box::new(|t| t.title_block = false))).into_any_element()));
        h_flex()
            .flex_1()
            .items_start()
            .pt(noshape_ui::spaced(4.))
            .child(left)
            .child(div().w(noshape_ui::hairline()).h(noshape_ui::text_line(262.)).flex_none().bg(noshape_ui::rule(noshape_ui::role::border_pane())))
            .child(right)
            .into_any_element()
    }
}

impl Render for CreateDrawingDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let custom = self.custom;
        let page_tab = |label: &'static str, on: bool, cx: &mut Context<Self>, value: bool| {
            div()
                .id(SharedString::from(format!("cd-page-{label}")))
                .map(|d| crate::ui_script::mark(d, move || format!("button:{label}")))
                .mr(noshape_ui::spaced(19.))
                .pb(noshape_ui::spaced(6.))
                .text_size(noshape_ui::text_step(16.))
                .cursor_pointer()
                // Live drawing/01: blue, semibold and underlined; the other tab `#555`.
                .text_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_label() })
                .when(on, |d| d.font_weight(noshape_ui::semibold()))
                .when(on && !noshape_ui::floating(), |d| d.underline())
                .map(|d| noshape_ui::pane_tab(d, on))
                .when(noshape_ui::floating(), |d| d.mr_0().text_size(px(noshape_ui::t().font.size.body)))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.custom = value;
                    cx.notify();
                }))
        };
        let has_source = self.source.is_some();
        let option = |id: &'static str, label: &'static str, on: bool, enabled: bool, icon: &'static str, cx: &mut Context<Self>, value: bool| {
            crate::ui_script::mark(v_flex().id(id), move || format!("button:{label}"))
                .w(noshape_ui::text_width(140.))
                .h(noshape_ui::text_line(90.))
                .items_center()
                .justify_center()
                .gap(noshape_ui::room(3.5))
                .rounded(noshape_ui::corner(4.))
                .text_size(noshape_ui::text_step(12.))
                // Live drawing/01: the chosen tile `#9ccef0` with a 2 px blue bottom edge,
                // the other white with a 1 px `#ccc` outline.
                .bg(if on { noshape_ui::role::surface_chip() } else { noshape_ui::role::surface_panel() })
                .when(on, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill()).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_emphasis()))
                .when(!on, |d| d.border_1().border_color(noshape_ui::role::border_field()))
                .map(|d| if enabled { noshape_ui::page_tile(d, on) } else { noshape_ui::still_tile(d, on) })
                .when(!enabled, |d| d.opacity(noshape_ui::greyed(0.5)))
                // Live drawing/01: the 55x40 tile art is drawn at 1.2x (66 px), centred on a square canvas.
                // Live dom/dialog-create-drawing: the 55x40 art at 1.15 px/unit (65x46 box).
                .child(div().mb(noshape_ui::spaced(-3.)).child(crate::assets::icon(&crate::assets::icon_path(icon), 63.25, cx)))
                .child(label)
                // Live dialog-create-drawing: the options' tooltips.
                .tooltip(crate::ui::tooltip(if value { "Drawing will automatically have recommended views" } else { "Drawing will be empty, ready for views to be added manually" }))
                .when(enabled, |d| {
                    d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.suggested = value;
                        cx.notify();
                    }))
                })
        };
        let suggested = self.suggested && has_source;
        // Live's recorder: the header's text (its name box's label) and the name field (recordings from 11-08 on).
        let name = self.name.read(cx).value().to_string();
        // Its texts too, for the drawing matrix (as `texts`: live's recorder reads the modal's `text` as one innerText
        // string, its selects' options included, which the step comparison would hold ours to).
        let mut text: Vec<String> = ["Create Drawing:", "Existing templates", "Custom template", "Options", "Suggested views", "No views"].map(String::from).to_vec();
        if suggested {
            text.push("Suggested views provide only necessary views when MBD data is present.".into());
        }
        if custom {
            let ct = self.ct;
            text.extend(["Standard", "ANSI", "ISO", "Language", "Size", "Units", "Decimal separator", "Period (12.34)", "Comma (12,34)", "Projection", "Third angle (ANSI)", "First angle (ISO)", "Border", "Include", "Do not include", "Titleblock"].map(String::from));
            if ct.border {
                text.extend(["Horizontal zones", "Vertical zones", "Start zones", "Bottom right", "Top left"].map(String::from));
            }
            // Every option of the Language and Size lists, as live's dump holds them (dom dialog-create-drawing).
            text.extend(TitleLanguage::ALL.iter().map(|l| l.name().to_string()));
            text.extend(custom_sizes(ct.standard).iter().map(|(_, s)| s.list_name().to_string()));
            text.extend(CUSTOM_UNITS.iter().find(|(u, _)| *u == ct.units).map(|(_, n)| n.to_string()));
        } else {
            text.extend(SOURCES.iter().map(|(l, _)| l.to_string()));
            // (Owner: the third header, drawn as "…" in the narrow column.)
            text.extend(["All", "ANSI", "ISO", "JIS", "Template", "Document", "Owner"].map(String::from));
            if self.source_filter == RECENT {
                text.push("Show Noshape drawing templates".into());
            }
        }
        crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "modal", "title": "Create Drawing: New drawing name", "fields": [{ "label": null, "kind": "input", "value": name }], "buttons": ["OK", "Cancel"], "texts": text }));
        let body = if custom { self.render_custom(cx) } else { self.render_existing(cx) };
        // Modal backdrop with the dialog centered.
        div()
            .id("create-drawing-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            // Onshape's modals hang 11 px under the window top (live drawing/01).
            .pt(noshape_ui::spaced(11.))
            .bg(noshape_ui::role::surface_backdrop())
            .occlude()
            .key_context("CreateDrawing")
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &crate::actions::Cancel, _, cx| cx.emit(CreateDrawingEvent::Cancel)))
            .on_action(cx.listener(|this, _: &crate::actions::Accept, _, cx| this.accept(cx)))
            .child(
                v_flex()
                    .w(noshape_ui::text_width(908.))
                    .h(noshape_ui::text_line(597.))
                    .bg(noshape_ui::role::surface_panel())
                    .rounded(px(noshape_ui::t().radius.popup))
                    .shadow(noshape_ui::dialog_shadow(6., 18., 0.25))
                    .map(noshape_ui::page_modal)
                    .text_color(noshape_ui::role::text_primary())
                    .child(
                        h_flex()
                            .h(noshape_ui::xl(54.))
                            .px(px(noshape_ui::side_room(10.)))
                            .gap(noshape_ui::room(7.))
                            .map(noshape_ui::modal_top)
                            .border_b_1()
                            .border_color(noshape_ui::seam(noshape_ui::role::border_subtle()))
                            .child(noshape_ui::modal_word(div().debug_selector(|| "cd-title".into()).text_size(noshape_ui::name_size(18.)), true).child("Create Drawing:"))
                            .child(div().w(noshape_ui::text_width(320.)).ml(noshape_ui::spaced(-6.)).child(Input::new(&self.name).appearance(false).text_size(noshape_ui::name_size(18.)).font_weight(noshape_ui::semibold())))
                            .child(div().flex_1())
                            .child(Button::new("cd-close").ghost().when(noshape_ui::floating(), |b| noshape_ui::header_end(noshape_ui::icon_square(b, 0., 0.).p_0())).child(crate::ui::glyph("close", 16., noshape_ui::role::text_secondary())).on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(CreateDrawingEvent::Cancel)))),
                    )
                    .child(h_flex().px(noshape_ui::modal_side(15.)).pt(noshape_ui::spaced(14.)).map(|d| noshape_ui::tabs_of(d, f32::from(noshape_ui::modal_side(15.)), 320.)).child(page_tab("Existing templates", !custom, cx, false)).child(page_tab("Custom template", custom, cx, true)))
                    .child(div().mx(noshape_ui::modal_side(15.)).border_b_1().border_color(noshape_ui::seam(noshape_ui::role::border_subtle())))
                    .child(div().flex().flex_1().min_h_0().px(noshape_ui::modal_side(15.)).pt(noshape_ui::room(7.)).child(body))
                    .child(div().px(noshape_ui::modal_side(15.) + noshape_ui::text_inset()).pt(noshape_ui::room(7.)).text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::semibold()).child(div().debug_selector(|| "cd-options".into()).child("Options")))
                    .child(
                        h_flex()
                            .mx(noshape_ui::modal_side(15.))
                            .py(noshape_ui::room(7.))
                            .gap(noshape_ui::room(7.))
                            .justify_center()
                            .border_t_1()
                            .border_color(noshape_ui::seam(noshape_ui::role::border_subtle()))
                            .child(option("cd-suggested", "Suggested views", suggested, has_source, "drawing-suggested-views", cx, true))
                            .child(option("cd-noviews", "No views", !suggested, true, "drawing-no-views", cx, false)),
                    )
                    // Under Suggested views, with or without MBD data (live2 drw-create-suggested-views).
                    .when(suggested, |d| d.child(crate::ui_script::mark_message(div().px(noshape_ui::modal_side(15.) + noshape_ui::text_inset()).pb(noshape_ui::room(7.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()), || "Suggested views provide only necessary views when MBD data is present.".into()).child("Suggested views provide only necessary views when MBD data is present.")))
                    .child(
                        h_flex()
                            .h(noshape_ui::xl(56.))
                            .px(noshape_ui::modal_side(15.))
                            .joined()
                            .gap(noshape_ui::foot_gap(7.))
                            .map(noshape_ui::modal_foot)
                            .justify_end()
                            .border_t_1()
                            .border_color(noshape_ui::seam(noshape_ui::role::border_subtle()))
                            .child(os::primary_button("cd-ok", "OK").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept(cx))))
                            .child(os::cancel_button("cd-cancel", "Cancel", cx).on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(CreateDrawingEvent::Cancel)))),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    /// Live2 drw-create-1118: Options opens on "No views", then on the choice last created with.
    #[test]
    fn the_options_choice_is_remembered() {
        let dir = std::env::temp_dir().join(format!("noshape-create-options-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!super::remembered_suggested(&dir), "No views at first");
        super::remember_suggested(&dir, true);
        assert!(super::remembered_suggested(&dir));
        super::remember_suggested(&dir, false);
        assert!(!super::remembered_suggested(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

