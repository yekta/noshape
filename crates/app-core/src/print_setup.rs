//! ☰ › Print… in a Part Studio or an Assembly (live studios 2349): the "Print setup" flyout beside the feature list,
//! the dashed frame over the graphics area, Download image (the framed view at about 300 dpi, named after the tab)
//! and Print (that image on a page of the paper, opened for the system's print dialog). The studios keep the open
//! panel's setup and draw [`panel`] and [`frame`] in their graphics area.

use crate::doc_model::{DocEvent, DocModel};
use crate::theme::with_alpha;
use crate::viewport::Viewport;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_scene::print as pr;

pub use noshape_scene::print::PrintSetup;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Paper(usize),
    Orientation(usize),
    Print,
    Download,
    Close,
}

/// The open panel's state, kept by the studio view: the setup shown and the keyboard (live: the Paper select holds
/// it when the panel opens; Esc, the studio's Cancel, closes the panel).
pub struct PrintPanel {
    pub setup: PrintSetup,
    pub focus: FocusHandle,
}

impl PrintPanel {
    /// The panel opened: the last setup chosen, the Paper select focused.
    pub fn open(window: &mut Window, cx: &mut App) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        PrintPanel { setup: PrintSetup::load(), focus }
    }

    /// A select's change, remembered for next time (live: also in another tab and after a reload).
    pub fn apply(&mut self, a: Action) {
        match a {
            Action::Paper(i) => self.setup.paper = pr::PAPERS.get(i).map_or(pr::PAPERS[0].0, |p| p.0).into(),
            Action::Orientation(i) => self.setup.orientation = pr::ORIENTATIONS.get(i).copied().unwrap_or(pr::ORIENTATIONS[0]).into(),
            _ => return,
        }
        self.setup.save();
    }
}

/// The flyout (live dom/print-setup: 220 × 132 at the graphics area's top left, as a feature dialog): "Print setup"
/// and ✕, the Paper and Orientation selects, Print and Download image, ?.
pub fn panel<V: 'static>(state: &PrintPanel, view: &Entity<V>, on: fn(&mut V, Action, &mut Window, &mut Context<V>)) -> AnyElement {
    let act = |a: Action| {
        let v = view.clone();
        move |_: &ClickEvent, w: &mut Window, cx: &mut App| v.update(cx, |this, cx| on(this, a, w, cx))
    };
    let pick = |f: fn(usize) -> Action| {
        let v = view.clone();
        move |i: usize, w: &mut Window, cx: &mut App| v.update(cx, |this, cx| on(this, f(i), w, cx))
    };
    let paper = state.setup.paper_index().unwrap_or(0);
    let orientation = usize::from(state.setup.landscape());
    note_state(&state.setup);
    let small = |id: &'static str, label: &'static str| {
        div()
            .id(id)
            .map(|d| crate::ui_script::mark(d, || format!("button:{label}")))
            .h(noshape_ui::xs(20.))
            .px(noshape_ui::spaced(5.))
            .flex()
            .items_center()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .bg(noshape_ui::role::surface_panel())
            .map(noshape_ui::pane_button)
            .text_size(noshape_ui::typed_size(11.))
            .text_color(noshape_ui::role::text_primary())
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
            .child(label)
    };
    // (Esc: the studio's Cancel closes the panel first.)
    v_flex()
        .id("print-setup")
        .debug_selector(|| "print-setup".into())
        .occlude()
        .track_focus(&state.focus)
        .w(px(noshape_ui::t().print.width))
        .h(px(noshape_ui::t().print.tall))
        .bg(with_alpha(noshape_ui::role::surface_panel(), 0.95))
        .map(noshape_ui::page_flyout)
        .text_color(noshape_ui::role::text_primary())
        .child(
            h_flex()
                .h(noshape_ui::md(29.))
                .map(noshape_ui::list_header)
                .child(noshape_ui::header_name(div(), 6., 13., noshape_ui::medium()).child("Print setup"))
                .child(
                    div()
                        .id("print-close")
                        .map(|d| crate::ui_script::mark(d, || "button:Close print setup".into()))
                        .size(noshape_ui::sm(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .opacity(noshape_ui::whole(0.5))
                        .map(noshape_ui::page_cancel_box)
                        .child(noshape_ui::cancel_sign(crate::os_ui::glyph(crate::os_ui::GLYPH_CLOSE, 23., noshape_ui::role::text_primary())))
                        .on_click(act(Action::Close)),
                ),
        )
        .child(
            v_flex()
                .map(noshape_ui::flyout_body)
                .child(noshape_ui::flyout_row(div(), 194.).child(crate::os_ui::select_field_flat("print-paper", pr::PAPERS.iter().map(|p| p.0.to_string()).collect(), Vec::new(), usize::MAX, paper, pick(Action::Paper))))
                .child(noshape_ui::flyout_row(div(), 194.).child(crate::os_ui::select_field_flat("print-orientation", pr::ORIENTATIONS.iter().map(|o| o.to_string()).collect(), Vec::new(), usize::MAX, orientation, pick(Action::Orientation))))
                .child(h_flex().joined().mt(noshape_ui::inset(6.)).pl(noshape_ui::inset(6.)).gap(noshape_ui::between(8.)).child(small("print-print", "Print").on_click(act(Action::Print))).child(small("print-download", "Download image").on_click(act(Action::Download))))
        )
        .child(div().flex_1())
        .child(
            noshape_ui::help_foot(4., false).child(
                crate::ui::help_sign("Printing", 15.6, noshape_ui::role::icon_help_faint())
                    .when(!noshape_ui::floating(), |d| d.size(noshape_ui::glyph_step(14.))),
            ),
        )
        .into_any_element()
}

/// The dashed frame over the graphics area `viewport` fills: what is printed.
pub fn frame(setup: &PrintSetup, viewport: &Entity<Viewport>, cx: &App) -> AnyElement {
    let area = viewport.read(cx).size();
    let (x, y, w, h) = setup.frame((area.x, area.y));
    div().absolute().left(px(x as f32)).top(px(y as f32)).w(px(w as f32)).h(px(h as f32)).border_1().border_dashed().border_color(noshape_ui::role::text_primary()).into_any_element()
}

/// Live's recorder: the flyout as a panel, the Paper select holding the keyboard.
fn note_state(setup: &PrintSetup) {
    crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "panel", "title": "Print setup", "text": ["Print", "Download image"] }));
    crate::ui_script::note_focus(|| serde_json::json!({ "kind": "field", "label": null, "text": setup.paper, "selection": [null, null], "all": false }));
}

/// What [`export`] renders: the GPU, the scene, its camera and style, and the graphics area.
pub struct PrintSource {
    gpu: crate::gpu::Gpu,
    pub scene: std::sync::Arc<noshape_render::Scene>,
    pub camera: noshape_render::Camera,
    pub style: noshape_render::Style,
    area: glam::DVec2,
}

/// What `viewport` shows. In the new look's dark theme `rebuild` builds the scene once in the light theme's colours, which
/// can be read on the white page, and then again as it was.
pub fn source<V>(view: &mut V, viewport: &Entity<Viewport>, rebuild: fn(&mut V, &mut Context<V>), cx: &mut Context<V>) -> PrintSource {
    let shown = |cx: &App| {
        let vp = viewport.read(cx);
        let (gpu, scene, camera, style) = vp.print_source();
        PrintSource { gpu, scene, camera, style, area: vp.size() }
    };
    let Some(light) = pr::paper_theme() else { return shown(cx) };
    let source = gpui_kit::with_light_colors(|| {
        noshape_theme::scoped(light, || {
            rebuild(view, cx);
            PrintSource { style: noshape_render::Style { look: noshape_scene::view_look::current(&crate::graphics_prefs::get(cx)), ..shown(cx).style }, ..shown(cx) }
        })
    });
    rebuild(view, cx);
    source
}

/// Download image (`pdf` false: a PNG saved where the user says, named after the tab) or Print (`pdf`: the page
/// opened in the system viewer to print), rendered off the UI thread from its [`source`]; failures go to the
/// notifications too.
pub fn export(doc: &Entity<DocModel>, pdf: bool, source: PrintSource, setup: &PrintSetup, tab: &str, window: &mut Window, cx: &mut App) {
    let PrintSource { gpu, scene, camera, style, area } = source;
    let (.., frame_h) = setup.frame((area.x, area.y));
    let camera = pr::frame_camera(&camera, area.y, frame_h);
    let (iw, ih) = setup.image_size();
    let (rw, rh, ss) = pr::render_plan(iw, ih);
    let (style, page) = (pr::print_style(&style), setup.clone());
    let render = cx.background_spawn(async move {
        let png = gpu.render_png_supersampled(scene, camera, style, (rw, rh), ss, pr::line_scale(rh, frame_h)).await.map_err(|e| format!("{e:#}"))?;
        let png = pr::to_size(png, iw, ih)?;
        if pdf { pr::page_pdf(&png, &page) } else { Ok(png) }
    });
    let failed = |cx: &mut App, what: &str, e: String| crate::notifications::push(cx, format!("{what} failed"), e, true);
    let doc = doc.clone();
    if pdf {
        let path = std::env::temp_dir().join("noshape-print").join(pr::file_name(tab, "pdf"));
        cx.spawn(async move |cx| {
            let written = render.await.and_then(|bytes| {
                std::fs::create_dir_all(path.parent().unwrap_or(&path)).map_err(|e| e.to_string())?;
                std::fs::write(&path, bytes).map_err(|e| e.to_string())
            });
            cx.update(|cx| match written {
                Ok(()) => cx.open_url(&format!("file://{}", path.display())),
                Err(e) => {
                    let e = crate::export_store::reason(&e);
                    doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("Print failed: {e}"))));
                    failed(cx, "Print", e)
                }
            });
        })
        .detach();
        return;
    }
    crate::file_dialogs::request_save_path("Download image", pr::file_name(tab, "png"), "png", window, cx, move |path, cx| {
        cx.spawn(async move |cx| {
            let written = render.await.and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string()));
            cx.update(|cx| {
                let done = written.as_ref().map(|_| crate::export_store::Written::at(&path)).map_err(String::clone);
                crate::export_store::say_exported(&doc, &crate::export_store::file_name(&path), done, cx);
                if let Err(e) = written {
                    failed(cx, "Download image", crate::export_store::reason(&e));
                }
            });
        })
        .detach();
    });
}
