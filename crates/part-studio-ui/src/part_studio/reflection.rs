//! Reflection analysis (Analysis tools menu): the parts drawn as mirrors of
//! an environment image, chosen in Onshape's "Select image" dialog (images
//! of this document, or the Onshape images library's environment maps),
//! turned by a rotation angle, optionally blurred and locked to the camera.

use super::PartStudioView;
use super::environment_maps;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use crate::os_menu::OsMenuItem;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::sync::Arc;

pub use noshape_app_core::reflection::{EnvImageRef, ReflectionSettings};

/// The "Select image" dialog.
pub struct EnvPicker {
    /// 0 Current document, 1 Other documents, 2 Libraries.
    pub tab: u8,
    /// The library image shown.
    pub choice: &'static str,
    search: Entity<InputState>,
    preview: Option<(String, Arc<RenderImage>)>,
    _sub: Subscription,
}

impl PartStudioView {
    /// The reflection on display: the open dialog's, else accepted settings.
    pub(super) fn active_reflection(&self) -> Option<ReflectionSettings> {
        match &self.ui.analysis_tool {
            Some(t) if t.kind == super::analysis_tools::ToolKind::Reflection => Some(t.options.reflection.clone()),
            _ => self.ui.reflection.clone(),
        }
    }

    /// The renderer's reflection for the active settings (the environment
    /// is decoded and uploaded once per image; locked, the eye stays where
    /// it was when Lock environment was ticked).
    pub(super) fn scene_reflection(&mut self, cx: &App) -> Option<noshape_render::Reflection> {
        let Some(s) = self.active_reflection() else {
            self.ui.env_lock = None;
            return None;
        };
        self.ui.env_lock = s.lock.then(|| self.ui.env_lock.unwrap_or_else(|| self.viewport.read(cx).camera));
        let image = s.image.as_ref()?;
        let key = image.key();
        if self.ui.env_gpu.as_ref().is_none_or(|(k, _)| *k != key) {
            let (width, height, rgba) = image.decode()?;
            let handle = self.gpu.uploader().upload_image(&noshape_render::ImageData { corners: [[0.0; 3]; 4], width, height, rgba });
            self.ui.env_gpu = Some((key, handle));
        }
        let environment = self.ui.env_gpu.as_ref()?.1.clone();
        let rotation = (s.rotation_deg.to_radians() * if s.opposite { -1.0 } else { 1.0 }) as f32;
        Some(noshape_render::Reflection { environment, rotation, blur: s.blur, lock: self.ui.env_lock })
    }

    /// Images of this document: those inserted in sketches.
    fn document_images(&self, cx: &App) -> Vec<EnvImageRef> {
        let doc = &self.doc.read(cx).session.doc;
        let mut out: Vec<EnvImageRef> = Vec::new();
        for tab in &doc.tabs {
            let noshape_model::document::TabContent::PartStudio(ps) = &tab.content else { continue };
            for f in &ps.features {
                let Some(noshape_model::ParamValue::Sketch(data)) = f.params.get("sketch") else { continue };
                for img in &data.images {
                    let Some(bytes) = noshape_model::sketch_feature::base64_decode(&img.data_base64) else { continue };
                    let r = EnvImageRef::Encoded { name: img.name.clone(), bytes: bytes.into() };
                    if !out.iter().any(|o| o.name() == r.name()) {
                        out.push(r);
                    }
                }
            }
        }
        out
    }

    pub(super) fn open_env_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search by name, folder, or configuration"));
        let sub = cx.subscribe_in(&search, window, |_: &mut Self, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        });
        let choice = match self.ui.analysis_tool.as_ref().and_then(|t| t.options.reflection.image.clone()) {
            Some(EnvImageRef::Library(n)) => n,
            _ => environment_maps::NAMES[0],
        };
        self.ui.env_picker = Some(EnvPicker { tab: 2, choice, search, preview: None, _sub: sub });
        // Onshape applies the library's first image at once.
        if self.ui.analysis_tool.as_ref().is_some_and(|t| t.options.reflection.image.is_none()) {
            self.apply_environment(EnvImageRef::Library(choice), cx);
        }
        cx.notify();
    }

    /// Show an image on the parts (the picker stays open).
    fn apply_environment(&mut self, image: EnvImageRef, cx: &mut Context<Self>) {
        if let Some(t) = &mut self.ui.analysis_tool {
            t.options.reflection.image = Some(image);
        }
        self.rebuild_scene(cx);
    }

    /// Use an image (Select in the picker, or Upload).
    pub(super) fn choose_environment(&mut self, image: EnvImageRef, cx: &mut Context<Self>) {
        if let Some(t) = &mut self.ui.analysis_tool {
            t.options.reflection.image = Some(image);
        }
        self.ui.env_picker = None;
        self.rebuild_scene(cx);
    }

    fn upload_environment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        crate::file_dialogs::request_open_path("Upload image", "Image", &["png", "jpg", "jpeg", "gif", "bmp", "PNG", "JPG", "JPEG"], window, cx, move |path, cx| {
            let name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| "image".into());
            match std::fs::read(&path) {
                Ok(bytes) if image::load_from_memory(&bytes).is_ok() => view.update(cx, |this, cx| this.choose_environment(EnvImageRef::Encoded { name, bytes: bytes.into() }, cx)),
                _ => view.update(cx, |this, cx| this.flash_info("Could not read the image".into(), cx)),
            }
        });
    }

    /// Preview of a library image (cached for the open picker).
    fn env_preview(&mut self, name: &'static str) -> Option<Arc<RenderImage>> {
        let picker = self.ui.env_picker.as_mut()?;
        if picker.preview.as_ref().is_none_or(|(n, _)| n != name) {
            let img = environment_maps::generate(name)?;
            let mut buf = image::RgbaImage::from_raw(img.width, img.height, img.rgba)?;
            for px in buf.as_chunks_mut::<4>().0 {
                px.swap(0, 2);
            }
            picker.preview = Some((name.to_string(), Arc::new(RenderImage::new(vec![image::Frame::new(buf)]))));
        }
        picker.preview.as_ref().map(|p| p.1.clone())
    }

    /// The "Select image" dialog beside the tool's dialog.
    pub(super) fn render_env_picker(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (tab, choice, search) = {
            let pk = self.ui.env_picker.as_ref()?;
            (pk.tab, pk.choice, pk.search.clone())
        };
        let query = search.read(cx).value().to_lowercase();
        let left = noshape_ui::beside_dialog(220., 226.);
        let tab_btn = |label: &'static str, i: u8, cx: &mut Context<Self>| {
            let on = tab == i;
            div()
                .id(SharedString::from(format!("envp-tab-{i}")))
                .flex_1()
                .h(noshape_ui::text_line(44.))
                .px(noshape_ui::spaced(8.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(13.))
                .text_center()
                .whitespace_normal()
                .cursor_pointer()
                .when(on, |d| d.text_color(noshape_ui::role::text_emphasis()).font_weight(noshape_ui::medium()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::role::border_subtle()))
                .map(|d| noshape_ui::named_tab(d, on, label))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(pk) = &mut this.ui.env_picker {
                        pk.tab = i;
                    }
                    cx.notify();
                }))
        };
        let row = |label: &'static str, value: String| {
            h_flex()
                .h(noshape_ui::item_height(28.))
                .gap(noshape_ui::after_name(7.))
                .text_size(noshape_ui::text_step(13.))
                .child(noshape_ui::library_name(48.).text_size(noshape_ui::typed_label(13.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name(label)))
                .child(noshape_ui::setting_field(h_flex().flex_1()).map(|d| noshape_ui::library_value(d, 0.)).border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::input_box).child(div().flex_1().text_color(noshape_ui::role::text_primary()).child(value)).child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary())))
        };
        let mut under = None;
        let mut body = v_flex().id("envp-body").flex_1().when(noshape_ui::floating(), |d| d.min_h_0().overflow_y_scroll()).p(px(noshape_ui::side_room(6.))).gap(px(noshape_ui::row_gap(6.))).child(noshape_ui::stiff_field(crate::os_ui::search_field(&search, gpui_kit::base::input::input_frame(div().border_1().border_color(noshape_ui::role::border_picked()).rounded(px(noshape_ui::t().radius.small)).map(noshape_ui::input_box).child(Input::new(&search).appearance(false).small())), cx)));
        match tab {
            2 => {
                let view = cx.entity();
                let names: Vec<&'static str> = environment_maps::NAMES.iter().copied().filter(|n| query.is_empty() || n.to_lowercase().contains(&query)).collect();
                let image_row = h_flex().h(noshape_ui::item_height(28.)).gap(noshape_ui::after_name(7.)).text_size(noshape_ui::text_step(13.)).child(noshape_ui::library_name(48.).text_size(noshape_ui::typed_label(13.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name("Image"))).child(noshape_ui::setting_field(div().flex_1()).border_b_1().border_color(noshape_ui::bar_edge(noshape_ui::role::border_subtle())).child(crate::os_ui::choice_button(Button::new("envp-image").ghost().small().w_full().child(h_flex().w_full().child(div().flex_1().text_color(noshape_ui::role::text_primary()).child(choice)).child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()))).map(noshape_ui::choice_value).when(noshape_ui::floating(), |b| b.pr(px(noshape_ui::t().select.right))).map(noshape_ui::line_box), move |mut m, _, _| {
                    for n in names.clone() {
                        let v = view.clone();
                        m = m.item(OsMenuItem::new(n).checked(n == choice).on_click(move |_, _, cx| {
                            // Picking an image applies it right away (Onshape).
                            v.update(cx, |this, cx| {
                                if let Some(pk) = &mut this.ui.env_picker {
                                    pk.choice = n;
                                }
                                this.apply_environment(EnvImageRef::Library(n), cx);
                            })
                        }));
                    }
                    m
                })));
                body = body.child(row("Library", "Noshape images".into())).child(row("Type", "Environment maps".into())).child(image_row);
                if let Some(img) = self.env_preview(choice) {
                    body = body.child(div().pt(noshape_ui::spaced(24.)).flex().justify_center().child(img_source(img).w(noshape_ui::text_width(240.)).h(noshape_ui::text_line(120.))));
                }
                let foot = noshape_ui::picker_foot(
                    div()
                        .id("envp-select")
                        .px(noshape_ui::spaced(12.))
                        .py(noshape_ui::spaced(4.))
                        .border_1()
                        .border_color(noshape_ui::role::border_picked())
                        .rounded(px(noshape_ui::t().radius.small))
                        .when(noshape_ui::floating(), |d| d.flex().items_center().h(px(noshape_ui::t().size.control)).py_0())
                        .map(noshape_ui::pane_button)
                        .text_size(noshape_ui::text_step(13.))
                        .cursor_pointer()
                        .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                        .child("Select")
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.choose_environment(EnvImageRef::Library(choice), cx))),
                );
                (body, under) = with_foot(body, foot);
            }
            0 => {
                let images: Vec<EnvImageRef> = self.document_images(cx).into_iter().filter(|i| query.is_empty() || i.name().to_lowercase().contains(&query)).collect();
                if images.is_empty() {
                    body = body.child(noshape_ui::empty_line(div().mx(noshape_ui::text_inset()).py(noshape_ui::room(7.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary())).child("No images in this document"));
                }
                let mut list = v_flex().gap(noshape_ui::between(6.));
                let any = !images.is_empty();
                for (i, img) in images.into_iter().enumerate() {
                    list = list.child(
                        h_flex()
                            .id(SharedString::from(format!("envp-doc-{i}")))
                            .flex_none()
                            .h(noshape_ui::md(26.))
                            .px(noshape_ui::spaced(6.))
                            .gap(noshape_ui::room(7.))
                            .text_size(noshape_ui::text_step(13.))
                            .cursor_pointer()
                            .map(noshape_ui::list_item)
                            .hover(|d| d.bg(noshape_ui::role::state_hover()))
                            .child(crate::assets::icon("image", 16., cx))
                            .child(img.name().to_string())
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.choose_environment(img.clone(), cx))),
                    );
                }
                body = body.when(any, |d| d.child(list));
                let foot = noshape_ui::picker_foot(
                    div()
                        .id("envp-upload")
                        .flex_none()
                        .px(noshape_ui::spaced(12.))
                        .py(noshape_ui::spaced(4.))
                        .border_1()
                        .border_color(noshape_ui::role::border_picked())
                        .rounded(px(noshape_ui::t().radius.small))
                        .when(noshape_ui::floating(), |d| d.flex().items_center().h(px(noshape_ui::t().size.control)).py_0())
                        .map(noshape_ui::pane_button)
                        .text_size(noshape_ui::text_step(13.))
                        .cursor_pointer()
                        .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                        .child("Upload")
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.upload_environment(window, cx))),
                );
                (body, under) = with_foot(body, foot);
            }
            _ => {
                body = body.child(noshape_ui::empty_line(div().mx(noshape_ui::text_inset()).py(noshape_ui::room(7.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary())).child("No images in other documents"));
            }
        }
        Some(
            noshape_ui::picker_held(v_flex()
                .id("env-picker")
                .occlude()
                .w(noshape_ui::sources_width(noshape_ui::length::pane(), left, px(self.viewport.read(cx).size().x as f32)))
                .h(noshape_ui::text_line(558.))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::form_edge)
                .child(
                    h_flex()
                        .h(noshape_ui::md(29.))
                        .pl(noshape_ui::spaced(6.))
                        .map(noshape_ui::list_header)
                        .child(noshape_ui::header_name(div(), 0., 13., noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child("Select image"))
                        .child(
                            div()
                                .id("envp-close")
                                .size(noshape_ui::sm(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                // Live (analysis/11): the ns-dialog × (11 px, #333 at .5).
                                .opacity(noshape_ui::whole(0.86))
                                .map(noshape_ui::page_cancel_box)
                                .cursor_pointer()
                                .child(noshape_ui::cancel_sign(crate::ui::glyph("close", 21., noshape_ui::role::text_primary())))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.env_picker = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(h_flex().map(|d| noshape_ui::source_tabs(d, noshape_ui::side_room(0.))).child(tab_btn("Current document", 0, cx)).child(tab_btn("Other documents", 1, cx)).child(tab_btn("Libraries", 2, cx)))
                .child(body)
                .children(under), left)
                .into_any_element(),
        )
    }
}

/// A picker's rows with its button at their end; the new look keeps the button apart, under what scrolls.
fn with_foot(rows: Stateful<Div>, foot: Div) -> (Stateful<Div>, Option<Div>) {
    if noshape_ui::floating() { (rows, Some(foot)) } else { (rows.child(div().flex_1()).child(foot), None) }
}

fn img_source(image: Arc<RenderImage>) -> Img {
    img(ImageSource::Render(image))
}
