//! Analysis tools › Reflection analysis… in an assembly (help
//! View__reflection_analysis: "Available in: Sketch, Part Studio, Assembly";
//! live analysis/10–12, dom/dialog-reflection-analysis.txt): the Part
//! Studio's 220 px dialog (Environment, Rotation angle + opposite, Show
//! edges, Blur environment, Lock environment) and its 300 px "Select image"
//! panel beside it (Current document | Other documents | Libraries). Picking
//! an image applies it at once; ✓ keeps the reflection on after the dialog,
//! ✕ / Esc turns it off.

use super::*;
use noshape_scene::environment_maps;
use crate::reflection::{EnvImageRef, ReflectionSettings};

/// The open Reflection analysis dialog.
pub struct ReflectionDialog {
    pub settings: ReflectionSettings,
    rotation: Entity<crate::quantity_field::QuantityInput>,
    /// The "Select image" panel: tab (0 Current document, 1 Other
    /// documents, 2 Libraries), the library image shown, its search box.
    picker: Option<(u8, &'static str, Entity<InputState>)>,
    _sub: Subscription,
}

impl AssemblyView {
    pub(super) fn open_reflection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Re-opening keeps the last environment (live analysis/36); edges
        // start hidden (live analysis/10).
        let mut settings = self.ui.reflection.clone().or_else(|| self.ui.reflection_last.clone()).unwrap_or_default();
        settings.show_edges = self.ui.reflection.as_ref().is_some_and(|r| r.show_edges);
        // Onshape's number field, as the Part Studio's: a commit applies.
        use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
        let units = self.units(cx);
        let variables = self.variable_scope(cx);
        let rotation = cx.new(|cx| {
            let mut q = QuantityInput::new(format!("{} deg", settings.rotation_deg), QuantitySpec::quantity(noshape_units::Dim::ANGLE).label("Rotation angle"), units, window, cx);
            q.set_variables(variables, cx);
            q
        });
        let sub = cx.subscribe(&rotation, |this: &mut Self, st, ev: &QuantityEvent, cx| {
            if let QuantityEvent::Committed(_) = ev
                && let Some(v) = st.read(cx).value()
                && let Some(d) = &mut this.ui.reflection_dialog
            {
                d.settings.rotation_deg = v.to_degrees();
                this.rebuild_scene(false, cx);
            }
        });
        self.ui.reflection_dialog = Some(ReflectionDialog { settings, rotation, picker: None, _sub: sub });
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    pub(super) fn close_reflection(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.ui.reflection_dialog.take() else { return };
        if d.settings.image.is_some() {
            self.ui.reflection_last = Some(d.settings.clone());
        }
        self.ui.reflection = (accept && d.settings.image.is_some()).then_some(d.settings);
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// The reflection on display (the open dialog's, else the accepted one).
    pub(super) fn active_reflection(&self) -> Option<ReflectionSettings> {
        self.ui.reflection_dialog.as_ref().map(|d| d.settings.clone()).or_else(|| self.ui.reflection.clone())
    }

    /// The renderer's reflection: the environment decoded and uploaded once
    /// per image; locked, the eye stays where it was when Lock environment
    /// was ticked.
    pub(super) fn scene_reflection(&self, cx: &App) -> Option<noshape_render::Reflection> {
        let Some(s) = self.active_reflection() else {
            self.ui.env_lock.set(None);
            return None;
        };
        let lock = s.lock.then(|| self.ui.env_lock.get().unwrap_or_else(|| self.viewport.read(cx).camera));
        self.ui.env_lock.set(lock);
        let image = s.image.as_ref()?;
        let key = image.key();
        let mut cache = self.ui.env_gpu.borrow_mut();
        if cache.as_ref().is_none_or(|(k, _)| *k != key) {
            let (width, height, rgba) = image.decode()?;
            *cache = Some((key, self.gpu.uploader().upload_image(&noshape_render::ImageData { corners: [[0.0; 3]; 4], width, height, rgba })));
        }
        let environment = cache.as_ref()?.1.clone();
        let rotation = (s.rotation_deg.to_radians() * if s.opposite { -1.0 } else { 1.0 }) as f32;
        Some(noshape_render::Reflection { environment, rotation, blur: s.blur, lock })
    }

    fn set_environment(&mut self, image: EnvImageRef, close_picker: bool, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.ui.reflection_dialog {
            d.settings.image = Some(image);
            if close_picker {
                d.picker = None;
            }
        }
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// Images of this document: those inserted in sketches.
    fn document_images(&self, cx: &App) -> Vec<EnvImageRef> {
        let doc = &self.doc.read(cx).session.doc;
        let mut out: Vec<EnvImageRef> = Vec::new();
        for tab in &doc.tabs {
            let TabContent::PartStudio(ps) = &tab.content else { continue };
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

    /// The dialog, with the "Select image" panel beside it when open.
    pub(super) fn render_reflection_dialog(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ui.reflection_dialog.as_ref()?;
        let s = d.settings.clone();
        let picking = d.picker.is_some();
        let rotation = d.rotation.clone();
        let check = |id: &'static str, label: &'static str, on: bool, f: fn(&mut ReflectionSettings), cx: &mut Context<Self>| {
            crate::os_ui::param_checkbox(id, label, on).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(d) = &mut this.ui.reflection_dialog {
                    f(&mut d.settings);
                }
                this.rebuild_scene(false, cx);
                cx.notify();
            }))
        };
        let dialog = v_flex()
            .id("arefl-dialog")
            .occlude()
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::narrow_header()
                    .child(noshape_ui::form_title(div()).truncate().child("Reflection analysis"))
                    .child(
                        div()
                            .id("arefl-ok")
                            .map(|d| noshape_ui::accept_box(d, false, false))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_reflection(true, cx))),
                    )
                    .child(
                        div()
                            .id("arefl-cancel")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_reflection(false, cx))),
                    ),
            )
            .child(
                div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(
                    h_flex()
                        .id("arefl-env")
                        .min_h(noshape_ui::md(26.))
                        .px(noshape_ui::spaced(6.))
                        .gap(noshape_ui::between(6.))
                        .rounded(px(noshape_ui::t().radius.small))
                        .border_1()
                        .border_color(if picking { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_subtle() })
                        .when(picking, |d| d.bg(noshape_ui::chosen(noshape_ui::role::accent_soft())))
                        .map(noshape_ui::line_box).map(noshape_ui::choice_box)
                        .map(|d| noshape_ui::answering(d, picking))
                        .cursor_pointer()
                        .child(crate::assets::icon("image", 16., cx))
                        .child(div().flex_1().truncate().text_size(noshape_ui::text_step(13.33)).text_color(if s.image.is_some() { noshape_ui::role::text_label() } else { noshape_ui::role::text_hint() }).child(s.image.as_ref().map_or("Select image…".to_string(), |i| i.name().to_string())))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_env_picker(window, cx))),
                ),
            )
            .child(
                noshape_ui::icon_beside(h_flex())
                    .child(noshape_ui::beside_icon(div()).child(crate::os_ui::param_row_plain("Rotation angle", rotation)))
                    .child(
                        // Live: the 26 px column right of the 194 px row (icon at 443).
                        div()
                            .id("arefl-opposite")
                            .map(|d| noshape_ui::field_button(d, 3.))
                            .cursor_pointer()
                            .when(!noshape_ui::floating() && s.opposite, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_band())))
                            .map(|d| noshape_ui::pane_flip(d, s.opposite))
                            .tooltip(crate::ui::tooltip("Opposite direction"))
                            .child(crate::assets::icon("flip-circular-opposite", 20., cx))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(d) = &mut this.ui.reflection_dialog {
                                    d.settings.opposite = !d.settings.opposite;
                                }
                                this.rebuild_scene(false, cx);
                                cx.notify();
                            })),
                    ),
            )
            .child(check("arefl-edges", "Show edges", s.show_edges, |r| r.show_edges = !r.show_edges, cx))
            .child(check("arefl-blur", "Blur environment", s.blur, |r| r.blur = !r.blur, cx).mt_0())
            .child(check("arefl-lock", "Lock environment", s.lock, |r| r.lock = !r.lock, cx).mt_0())
            .child(noshape_ui::help_foot(4., true).child(super::props::help_dot("Surface analysis")));
        let picker = self.render_env_picker(window, cx);
        Some(h_flex().items_start().gap(noshape_ui::between(6.)).child(dialog).children(picker).into_any_element())
    }

    pub(super) fn toggle_env_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = &mut self.ui.reflection_dialog else { return };
        if d.picker.take().is_none() {
            let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search by name, folder, or configuration"));
            let choice = match &d.settings.image {
                Some(EnvImageRef::Library(n)) => *n,
                _ => environment_maps::NAMES[0],
            };
            d.picker = Some((2, choice, search));
        }
        cx.notify();
    }

    /// The 300 px "Select image" panel (live analysis/11–12).
    fn render_env_picker(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (tab, choice, search) = self.ui.reflection_dialog.as_ref()?.picker.clone()?;
        let query = search.read(cx).value().to_lowercase();
        let tab_btn = |label: &'static str, i: u8, cx: &mut Context<Self>| {
            let on = tab == i;
            div()
                .id(SharedString::from(format!("arefl-tab-{i}")))
                .flex_1()
                .h(noshape_ui::lg(44.))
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
                    if let Some(p) = this.ui.reflection_dialog.as_mut().and_then(|d| d.picker.as_mut()) {
                        p.0 = i;
                    }
                    cx.notify();
                }))
        };
        let caret = || {
            if noshape_ui::floating() { crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()).into_any_element() } else { crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary()).into_any_element() }
        };
        let row = |label: &'static str, value: String| {
            h_flex()
                .h(noshape_ui::item_height(28.))
                .gap(noshape_ui::after_name(7.))
                .text_size(noshape_ui::text_step(13.))
                .child(noshape_ui::library_name(48.).text_size(noshape_ui::typed_label(13.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name(label)))
                .child(noshape_ui::setting_field(h_flex().flex_1()).map(|d| noshape_ui::library_value(d, 0.)).border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::input_box).child(div().flex_1().text_color(noshape_ui::role::text_primary()).child(value)).child(caret()))
        };
        let button = |id: &'static str, label: &'static str| div().id(id).px(noshape_ui::spaced(12.)).py(noshape_ui::spaced(4.)).border_1().border_color(noshape_ui::role::border_picked()).rounded(px(noshape_ui::t().radius.small)).text_size(noshape_ui::text_step(13.)).cursor_pointer().when(noshape_ui::floating(), |d| d.flex().items_center().h(px(noshape_ui::t().size.control)).py_0()).hover(|d| d.bg(noshape_ui::role::state_hover())).map(noshape_ui::pane_button).child(label);
        let mut under = None;
        let mut body = v_flex().id("arefl-picker-body").flex_1().when(noshape_ui::floating(), |d| d.min_h_0().overflow_y_scroll()).p(px(noshape_ui::side_room(6.))).gap(px(noshape_ui::row_gap(6.))).child(noshape_ui::stiff_field(crate::os_ui::search_field(&search, gpui_kit::base::input::input_frame(div().border_1().border_color(noshape_ui::role::border_picked()).rounded(px(noshape_ui::t().radius.small)).map(noshape_ui::input_box).child(Input::new(&search).appearance(false).small())), cx)));
        match tab {
            2 => {
                let view = cx.entity();
                let names: Vec<&'static str> = environment_maps::NAMES.iter().copied().filter(|n| query.is_empty() || n.to_lowercase().contains(&query)).collect();
                let image_row = h_flex().h(noshape_ui::item_height(28.)).gap(noshape_ui::after_name(7.)).text_size(noshape_ui::text_step(13.)).child(noshape_ui::library_name(48.).text_size(noshape_ui::typed_label(13.)).text_color(noshape_ui::role::text_secondary()).child(noshape_ui::cut_name("Image"))).child(
                    noshape_ui::setting_field(div().flex_1()).border_b_1().border_color(noshape_ui::bar_edge(noshape_ui::role::border_subtle())).child(
                        Button::new("arefl-image")
                            .ghost()
                            .small()
                            .w_full()
                            .child(h_flex().w_full().child(div().flex_1().text_color(noshape_ui::role::text_primary()).child(choice)).child(caret()))
                            .map(noshape_ui::choice_value).when(noshape_ui::floating(), |b| b.pr(px(noshape_ui::t().select.right)))
                            .map(noshape_ui::line_box)
                            .os_dropdown_menu("arefl-image-dd", true, move |mut m, _, _| {
                                for n in names.clone() {
                                    let v = view.clone();
                                    // Picking an image applies it right away (live 12).
                                    m = m.item(crate::os_menu::OsMenuItem::new(n).checked(n == choice).on_click(move |_, _, cx| {
                                        v.update(cx, |this, cx| {
                                            if let Some(p) = this.ui.reflection_dialog.as_mut().and_then(|d| d.picker.as_mut()) {
                                                p.1 = n;
                                            }
                                            this.set_environment(EnvImageRef::Library(n), false, cx);
                                        })
                                    }));
                                }
                                m
                            }),
                    ),
                );
                body = body.child(row("Library", "Noshape images".into())).child(row("Type", "Environment maps".into())).child(image_row);
                if let Some(preview) = self.env_preview(choice) {
                    body = body.child(div().pt(noshape_ui::spaced(24.)).flex().justify_center().child(img(ImageSource::Render(preview)).w(noshape_ui::spaced(240.)).h(noshape_ui::spaced(120.))));
                }
                let foot = noshape_ui::picker_foot(button("arefl-select", "Select").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_environment(EnvImageRef::Library(choice), true, cx))));
                // The new look's button stays in sight under what scrolls.
                if noshape_ui::floating() {
                    under = Some(foot);
                } else {
                    body = body.child(div().flex_1()).child(foot);
                }
            }
            0 => {
                let images: Vec<EnvImageRef> = self.document_images(cx).into_iter().filter(|i| query.is_empty() || i.name().to_lowercase().contains(&query)).collect();
                if images.is_empty() {
                    body = body.child(noshape_ui::empty_line(div().mx(noshape_ui::text_inset()).py(noshape_ui::room(7.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary())).child("No images in this document"));
                }
                let mut list = v_flex().gap(noshape_ui::between(6.));
                let any = !images.is_empty();
                for (i, image) in images.into_iter().enumerate() {
                    list = list.child(
                        h_flex()
                            .id(SharedString::from(format!("arefl-doc-{i}")))
                            .flex_none()
                            .h(noshape_ui::md(26.))
                            .px(noshape_ui::spaced(6.))
                            .gap(noshape_ui::room(7.))
                            .text_size(noshape_ui::text_step(13.))
                            .cursor_pointer()
                            .map(noshape_ui::list_item)
                            .hover(|d| d.bg(noshape_ui::role::state_hover()))
                            .child(crate::assets::icon("image", 16., cx))
                            .child(image.name().to_string())
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_environment(image.clone(), true, cx))),
                    );
                }
                body = body.when(any, |d| d.child(list));
            }
            _ => {
                body = body.child(noshape_ui::empty_line(div().mx(noshape_ui::text_inset()).py(noshape_ui::room(7.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary())).child("No images in other documents"));
            }
        }
        Some(
            v_flex()
                .id("arefl-picker")
                .occlude()
                .w(noshape_ui::sources_width(noshape_ui::length::pane(), noshape_ui::beside_dialog(220., 226.), px(self.viewport.read(cx).size().x as f32)))
                .h(noshape_ui::picker_height(noshape_ui::text_line(558.), window))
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
                                .id("arefl-picker-close")
                                .size(noshape_ui::sm(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .opacity(noshape_ui::whole(0.5))
                                .cursor_pointer()
                                .map(noshape_ui::page_cancel_box)
                                .child(noshape_ui::cancel_sign(crate::os_ui::glyph(crate::os_ui::GLYPH_CLOSE, 20., noshape_ui::role::text_strong())))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    if let Some(d) = &mut this.ui.reflection_dialog {
                                        d.picker = None;
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .child(h_flex().map(|d| noshape_ui::source_tabs(d, noshape_ui::side_room(0.))).child(tab_btn("Current document", 0, cx)).child(tab_btn("Other documents", 1, cx)).child(tab_btn("Libraries", 2, cx)))
                .child(body)
                .children(under)
                .into_any_element(),
        )
    }

    /// Preview of a library image (decoded once per image).
    fn env_preview(&mut self, name: &'static str) -> Option<Arc<RenderImage>> {
        if self.ui.env_preview.as_ref().is_none_or(|(n, _)| *n != name) {
            let img = environment_maps::generate(name)?;
            let mut buf = image::RgbaImage::from_raw(img.width, img.height, img.rgba)?;
            for px in buf.as_chunks_mut::<4>().0 {
                px.swap(0, 2);
            }
            self.ui.env_preview = Some((name, Arc::new(RenderImage::new(vec![image::Frame::new(buf)]))));
        }
        self.ui.env_preview.as_ref().map(|p| p.1.clone())
    }
}
