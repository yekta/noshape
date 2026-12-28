//! Part Studio view tools: tool search palette (Alt+C), keyboard shortcut
//! sheet (Shift+?), display modes, section view (Shift+X) and feature rename.

use super::PartStudioView;
use super::feature_icon;
use crate::scene_builder::DisplayMode;
use crate::theme::p;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use noshape_model::features;
use noshape_model::reference::FeatureId;
use crate::shortcuts::Tab;

#[derive(Clone)]
pub(super) enum PaletteItem {
    Feature(&'static str),
    /// A sketch tool (only while a sketch is open).
    SketchTool(crate::sketch_mode::Tool),
    /// The sketch's Construction toggle.
    Construction,
}

impl PartStudioView {
    pub fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let st = cx.new(|cx| InputState::new(window, cx));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => {
                this.palette_query = st.read(cx).value().to_string();
                this.ui.palette_sel = 0;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                let items = this.palette_items(cx);
                if let Some(item) = items.get(this.ui.palette_sel).or(items.first()).cloned() {
                    this.run_palette(item, window, cx);
                }
            }
            _ => {}
        });
        st.update(cx, |s, cx| s.focus(window, cx));
        self.palette_query.clear();
        self.ui.palette_sel = 0;
        self.palette = Some((st, sub));
        cx.notify();
    }

    /// The "Search tools" / "Close search" toggle.
    pub fn toggle_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.is_some() {
            self.close_palette(window, cx);
        } else if !self.ui.palette_closed.is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(400)) {
            self.open_palette(window, cx);
        }
    }

    fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.take().is_some() {
            self.ui.palette_closed = Some(std::time::Instant::now());
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    /// The feature the tool search has selected, for the yellow toolbar
    /// highlight ("Highlight tool in toolbar").
    pub(super) fn palette_found_tool(&self, cx: &App) -> Option<&'static str> {
        if self.palette.is_none() || self.ui.palette_no_highlight || self.palette_query.trim().is_empty() {
            return None;
        }
        match self.palette_items(cx).get(self.ui.palette_sel) {
            Some(PaletteItem::Feature(id)) => Some(id),
            _ => None,
        }
    }

    /// The sketch tool search's selected result while "Highlight tool in toolbar" is on: its sketch toolbar button
    /// turns yellow (live search-tools-1118).
    pub(super) fn palette_found_sketch(&self, cx: &App) -> Option<PaletteItem> {
        if self.sketch.is_none() || self.palette.is_none() || self.ui.palette_no_highlight || self.palette_query.trim().is_empty() {
            return None;
        }
        self.palette_items(cx).get(self.ui.palette_sel).cloned()
    }

    /// Onshape's tool search (live 2064, `noshape_ops::tool_search::rank`): the tools used last until something is
    /// typed, then the first 10 by live's score of their names ("fil" finds Fillet, Fill, Finish flex PCB model, …).
    /// In a sketch, the sketch tools by their plain names, with Extrude, Revolve and Construction (live qa5-ts-sketch-*:
    /// "chamfer" lists just the sketch "Chamfer").
    pub(super) fn palette_items(&self, cx: &App) -> Vec<PaletteItem> {
        use noshape_ops::tool_search::studio_rank;
        if self.sketch.is_some() {
            use noshape_ops::tool_search::SketchSearch;
            return noshape_ops::tool_search::sketch_rank(&self.palette_query)
                .into_iter()
                .map(|t| match t {
                    SketchSearch::Feature(id) => PaletteItem::Feature(id),
                    SketchSearch::Construction => PaletteItem::Construction,
                    SketchSearch::Tool(t) => PaletteItem::SketchTool(t),
                })
                .collect();
        }
        // Live 10-27: an empty search lists the tools used last, newest first.
        if self.palette_query.trim().is_empty() {
            return self.ui.recent_tools.iter().map(|id| PaletteItem::Feature(id)).collect();
        }
        let custom: Vec<&'static features::FeatureType> = self.doc.read(cx).custom_features().feature_types().into_iter().collect();
        // Only tools: hidden feature types (Rip, Recognize, …) are not in
        // live's tool search either.
        let types: Vec<&'static features::FeatureType> = features::all().filter(|t| t.in_toolbar).chain(custom).collect();
        let names: Vec<&str> = types.iter().map(|t| t.name).collect();
        studio_rank(&names, &self.palette_query).into_iter().map(|i| PaletteItem::Feature(types[i].id)).collect()
    }

    fn run_palette(&mut self, item: PaletteItem, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = None;
        match item {
            PaletteItem::Feature(id) => self.start_feature(id, window, cx),
            PaletteItem::SketchTool(t) => self.activate_tool(t, window, cx),
            PaletteItem::Construction => self.toggle_construction(window, cx),
        }
        cx.notify();
    }

    /// Onshape's tool search (live, menus/tool-search-*.png): a 600 px
    /// popover under the right end of the toolbar. A white search input
    /// (focused: 1 px `#3e94ff`), then on `#f5f5f5` the results (198 px,
    /// 34 px rows, selected `#b2ddf6`) beside the selected tool's icon, name
    /// and description, and a `#eeeeee` footer.
    pub(super) fn render_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (st, _) = self.palette.as_ref()?;
        let st = st.clone();
        let pal = p();
        let items = self.palette_items(cx);
        let sel = self.ui.palette_sel.min(items.len().saturating_sub(1));
        let info = |item: &PaletteItem| -> (SharedString, String, Option<&'static str>, String) {
            match item {
                PaletteItem::Feature(id) => {
                    let t = features::get(id);
                    (feature_icon(id), t.map(|t| t.name.to_string()).unwrap_or_default(), t.and_then(|t| t.shortcut), crate::tool_text::description(id).or(t.map(|t| t.description)).unwrap_or_default().to_string())
                }
                PaletteItem::SketchTool(t) => {
                    let name = sketch_search_name(*t);
                    (t.icon().into(), name.to_string(), sketch_tool_shortcut(*t), crate::tool_text::sketch_description(name).unwrap_or_default().to_string())
                }
                PaletteItem::Construction => ("construction".into(), "Construction".to_string(), Some("Q"), crate::tool_text::sketch_description("Construction").unwrap_or_default().to_string()),
            }
        };
        let chip = |t: &str| div().px(noshape_ui::spaced(3.)).h(noshape_ui::text_line(18.)).flex().items_center().border_1().border_color(noshape_ui::role::border_control()).rounded(px(noshape_ui::t().radius.small)).bg(noshape_ui::role::surface_quiet()).map(noshape_ui::key_chip).text_size(noshape_ui::text_step(11.)).text_color(pal.text).child(t.to_string());
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let (icon, label, shortcut, _) = info(item);
                let it = item.clone();
                h_flex()
                    .id(SharedString::from(format!("pal-{i}")))
                    .h(noshape_ui::pane_row(34.))
                    .flex_none()
                    .px(noshape_ui::spaced(4.))
                    .gap(noshape_ui::spaced(6.))
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_line(d, i == sel, true, [pal.accent_soft, pal.row_hover]))
                    .map(noshape_ui::finder_row)
                    .when(!noshape_ui::floating(), |d| d.rounded(px(noshape_ui::t().radius.small)))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        if *h && this.ui.palette_sel != i {
                            this.ui.palette_sel = i;
                            cx.notify();
                        }
                    }))
                    .child(crate::assets::icon(&icon, 20., cx))
                    .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::pane_text(14.)).text_color(pal.text).child(label))
                    .children(shortcut.map(|s| h_flex().map(noshape_ui::finder_keys).children(s.split(['-', '+']).filter(|k| !k.is_empty()).map(|k| chip(&k.to_lowercase())))))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| this.run_palette(it.clone(), window, cx)))
                    .into_any_element()
            })
            .collect();
        let detail = items.get(sel).map(|item| {
            let (icon, name, _, desc) = info(item);
            v_flex()
                .debug_selector(|| "tool-search-info".into())
                .flex_1()
                .min_w_0()
                .pl(noshape_ui::spaced(12.))
                .pt(noshape_ui::spaced(4.))
                .gap(noshape_ui::spaced(10.))
                .map(noshape_ui::finder_detail)
                .child(h_flex().gap(noshape_ui::spaced(6.)).child(crate::assets::icon(&icon, 28., cx)).child(div().text_size(noshape_ui::name_size(18.)).font_weight(noshape_ui::semibold()).text_color(pal.text).child(name)))
                .child(div().text_size(noshape_ui::pane_text(14.)).when(!noshape_ui::floating(), |d| d.line_height(noshape_ui::text_line(21.))).text_color(pal.text).child(crate::ui::tool_description(&desc)))
        });
        // Live (menus/tool-search-export.png, bundle CommandSuggestions):
        // "Did you mean:" + pill buttons for the synonyms of the search (the
        // exact term while there are results, any term holding its letters
        // otherwise); a pill searches for that tool.
        let synonyms = if self.sketch.is_some() { crate::tool_synonyms::SKETCH } else { crate::tool_synonyms::PART_STUDIO };
        let suggested = crate::tool_synonyms::suggestions(synonyms, &self.palette_query, !items.is_empty());
        let suggestions = (!suggested.is_empty()).then(|| {
            h_flex()
                .px(noshape_ui::spaced(14.))
                .pt(noshape_ui::spaced(10.))
                // Live menus/tool-search-export.png: 24 px down to the results.
                .pb(noshape_ui::spaced(24.))
                .gap(noshape_ui::spaced(10.))
                .map(noshape_ui::finder_guesses)
                .child(div().text_size(noshape_ui::pane_text(14.)).font_weight(noshape_ui::bold()).text_color(pal.text).child("Did you mean:"))
                .children(suggested.into_iter().enumerate().map(|(i, tool)| {
                    let name = tool.trim();
                    div()
                        .id(SharedString::from(format!("pal-suggest-{i}")))
                        .px(noshape_ui::spaced(10.))
                        .h(noshape_ui::item_height(30.))
                        .flex()
                        .items_center()
                        .rounded(noshape_ui::round())
                        .border_1()
                        .border_color(noshape_ui::role::border_strong())
                        .bg(noshape_ui::role::surface_panel())
                        .cursor_pointer()
                        .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_band())))
                        .text_size(noshape_ui::text_step(12.))
                        .text_color(pal.text)
                        .map(noshape_ui::pane_button)
                        .child(name.to_string())
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                            if let Some((st, _)) = &this.palette {
                                st.clone().update(cx, |s, cx| s.set_value(name, window, cx));
                            }
                            this.palette_query = name.to_string();
                            this.ui.palette_sel = 0;
                            cx.notify();
                        }))
                }))
        });
        let nothing = items.is_empty();
        let recents = self.palette_query.trim().is_empty();
        let highlight = !self.ui.palette_no_highlight;
        // Live (menus/tool-search-*): 10 px under the toolbar at the window's
        // right edge, drawn over the panels.
        let top = self.ui.palette_top.clone();
        let probe = top.clone();
        let anchor = point(window.viewport_size().width - px(noshape_ui::pane_margin()), top.get() + noshape_ui::spaced(10.));
        let popover = div()
                .id("tool-search")
                .debug_selector(|| "tool-search".into())
                .w(noshape_ui::length::finder())
                .occlude()
                .bg(noshape_ui::role::surface_quiet())
                .map(noshape_ui::finder)
                .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, window, cx| this.close_palette(window, cx)))
                .capture_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                    let n = this.palette_items(cx).len();
                    match ev.keystroke.key.as_str() {
                        "escape" => this.close_palette(window, cx),
                        "down" if n > 0 => this.ui.palette_sel = (this.ui.palette_sel + 1).min(n - 1),
                        "up" => this.ui.palette_sel = this.ui.palette_sel.saturating_sub(1),
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
                .child(
                    div()
                        .bg(noshape_ui::role::surface_panel())
                        .p(noshape_ui::spaced(6.))
                        .map(noshape_ui::finder_field)
                        // The placeholder is italic gray (live), drawn over the empty input.
                        .child(
                            div()
                                .relative()
                                .rounded(noshape_ui::corner(2.))
                                .border_1()
                                .border_color(pal.focus)
                                .map(noshape_ui::input_box)
                                .child(crate::ui::input_with_placeholder(&st, "Search tools", cx).appearance(false).cleanable(true).text_size(noshape_ui::pane_text(14.)).pl(noshape_ui::spaced(5.))),
                        ),
                )
                .when(recents && nothing, |d| {
                    d.child(div().debug_selector(|| "tool-search-start".into()).h(noshape_ui::lg(42.)).flex().items_center().justify_center().text_size(noshape_ui::pane_text(14.)).font_weight(noshape_ui::bold()).text_color(pal.text).child("Start typing to search tools"))
                })
                .children(suggestions.filter(|_| !self.palette_query.trim().is_empty()))
                .when(!self.palette_query.trim().is_empty() && nothing, |d| {
                    d.child(noshape_ui::empty_line(div().h(noshape_ui::lg(42.)).flex().items_center().justify_center().text_size(noshape_ui::pane_text(14.)).text_color(pal.text)).child("No items match your search"))
                })
                .when(!nothing, |d| d.child(
                    h_flex()
                        .items_start()
                        .px(noshape_ui::spaced(10.))
                        .py(noshape_ui::spaced(14.))
                        .map(noshape_ui::finder_body)
                        .child(
                            v_flex()
                                .w(noshape_ui::length::finder_list())
                                .flex_none()
                                .when(!noshape_ui::floating(), |d| d.gap(noshape_ui::spaced(2.)))
                                // Live 10-27: a bold "Recently used" centred over the rows.
                                .when(recents, |d| d.child(div().debug_selector(|| "tool-search-recent".into()).h(noshape_ui::text_line(22.)).flex_none().flex().items_center().justify_center().text_size(noshape_ui::pane_text(14.)).font_weight(noshape_ui::bold()).text_color(pal.text).child("Recently used")))
                                .children(rows),
                        )
                        .children((!noshape_ui::floating()).then(|| div().w(noshape_ui::hairline()).ml(noshape_ui::spaced(12.)).h(noshape_ui::text_line(142.)).bg(noshape_ui::role::border_field())))
                        .children(detail),
                ))
                .child(
                    h_flex()
                        .h(noshape_ui::md(34.))
                        .px(noshape_ui::spaced(5.))
                        .gap(noshape_ui::spaced(2.))
                        .bg(noshape_ui::role::surface_well())
                        .map(noshape_ui::finder_foot)
                        .text_size(noshape_ui::text_step(12.))
                        .text_color(pal.text_muted)
                        .child("Return to this dialog at any time by pressing")
                        .child(div().w(noshape_ui::spaced(3.)))
                        .child(chip("alt/⌥"))
                        .child(chip("c"))
                        .child(div().flex_1())
                        .child(crate::ui::os_checkbox("pal-highlight", "Highlight tool in toolbar", highlight).text_size(noshape_ui::text_step(12.)).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            // Live search-tools-1118: the click takes the keyboard off the input; the panel stays.
                            window.focus(&this.focus, cx);
                            this.ui.palette_no_highlight = !this.ui.palette_no_highlight;
                            cx.notify();
                        })))
                        .child(crate::ui::help_mark(noshape_ui::role::icon_help_faint()).ml(noshape_ui::spaced(6.))),
                );
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_0()
                .child(canvas(move |b, _, _| probe.set(b.origin.y), |_, _, _, _| {}).size_0())
                .child(deferred(anchored().anchor(Anchor::TopRight).position(anchor).child(popover)).with_priority(1))
                .into_any_element(),
        )
    }

    /// Shift+/ toggles the Keyboard shortcuts sheet (app-core's, shared by
    /// the studios), on its General tab.
    pub(super) fn toggle_shortcut_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shortcut_sheet.take().is_some() {
            window.focus(&self.focus, cx);
        } else {
            let sheet = crate::shortcut_sheet::ShortcutSheet::open(Tab::General, window, cx);
            let sub = cx.subscribe_in(&sheet, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.toggle_shortcut_sheet(window, cx));
            self.shortcut_sheet = Some((sheet, sub));
        }
        cx.notify();
    }

    pub(super) fn set_display_mode(&mut self, m: DisplayMode, window: &mut Window, cx: &mut Context<Self>) {
        self.opts.display_mode = m;
        let d = self.display.clone();
        self.apply_display(d, window, cx);
    }

    // ------------------------------------------------------------ rename

    pub(super) fn start_rename(&mut self, id: FeatureId, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.studio(cx).and_then(|s| s.feature(id)).map(|f| f.name.clone()).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let v = st.read(cx).value().to_string();
                this.renaming = None;
                // Live (qa4 r5 s8 (5)): an empty name goes back to the
                // feature's default name ("Fillet 2"), an undo step even when that was its name (live
                // fl-mistake-rename-empty s6); unchanged, nothing.
                let old = this.studio(cx).and_then(|s| s.feature(id)).map(|f| f.name.clone()).unwrap_or_default();
                if v.trim().is_empty() {
                    this.doc.update(cx, |doc, cx| {
                        doc.edit_tab_step(this.tab, &noshape_ops::studio::rename_description(&v), cx, |c| {
                            if let noshape_model::document::TabContent::PartStudio(ps) = c {
                                noshape_ops::studio::rename_feature(ps, id, &v);
                            }
                        });
                    });
                } else if v.trim() != old {
                    this.doc.update(cx, |doc, cx| {
                        doc.edit_studio(this.tab, &noshape_ops::studio::rename_description(&v), cx, |ps| noshape_ops::studio::rename_feature(ps, id, &v));
                    });
                }
                cx.notify();
            }
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.renaming = Some((id, st, sub));
        cx.notify();
    }
}

// ------------------------------------------------------------ named views

impl PartStudioView {
    /// Esc on a tool panel (live qa5 KB2): Named views, Mass and section
    /// properties and Measure close on the first Esc; the Appearance panel
    /// (a rail panel) stays. False when none is open.
    pub(super) fn close_tool_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.named_views.is_some() {
            self.close_named_views(window, cx);
        } else if self.show_mass {
            self.set_show_mass(false, cx);
        } else if self.ui.measure_pinned {
            self.ui.measure_pinned = false;
        } else {
            return false;
        }
        cx.notify();
        true
    }

    /// Close the Named views panel (Esc, live qa5 KB2); the typed name goes.
    fn close_named_views(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.named_views.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    /// Shift+V or the view menu's "Named views…": opens the panel, its name field focused; open, it stays (live
    /// display-modes-1125: Shift+V doesn't close it).
    pub(super) fn open_named_views(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((st, _)) = &self.named_views {
            st.update(cx, |s, cx| s.focus(window, cx));
            return;
        }
        // Live (qa5 KB2): Esc in "New view name" closes the panel at
        // once, with no revert step (the panel's Escape below).
        let st = cx.new(|cx| InputState::new(window, cx).revert_on_escape(false));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                // The "in use" alert goes once the field is cleared (live display-modes-1125).
                if st.read(cx).value().is_empty() {
                    this.named_view_taken = false;
                }
                cx.notify();
            }
            // The field keeps the keyboard for the next name (live ui-parity named-views-add).
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.add_named_view(window, cx);
            }
        });
        st.update(cx, |s, cx| s.focus(window, cx));
        self.named_views = Some((st, sub));
        self.named_view_taken = false;
        cx.notify();
    }

    /// "+" or Enter: a blank name does nothing, a used one shows "Name is already in use" and keeps the text, else the
    /// view is saved and the field cleared (live display-modes-1125).
    fn add_named_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((st, _)) = &self.named_views else { return };
        let st = st.clone();
        let typed = st.read(cx).value().to_string();
        let names: Vec<String> = self.studio(cx).map(|s| s.named_views.iter().map(|v| v.name.clone()).collect()).unwrap_or_default();
        match crate::named_views_dialog::new_view_name(&typed, names.iter().map(String::as_str)) {
            // (Enter on an emptied field: no alert either.)
            Ok(None) => self.named_view_taken &= !typed.is_empty(),
            Err(_) => self.named_view_taken = true,
            Ok(Some(name)) => {
                self.save_named_view(name, cx);
                st.update(cx, |s, cx| s.set_value("", window, cx));
                self.named_view_taken = false;
            }
        }
        cx.notify();
    }

    fn save_named_view(&mut self, name: String, cx: &mut Context<Self>) {
        let cam = self.viewport.read(cx).camera;
        let view = noshape_model::partstudio::NamedView {
            name: name.clone(),
            target: cam.target.to_array(),
            rotation: cam.rotation.to_array(),
            distance: cam.distance,
            perspective: cam.projection == noshape_render::Projection::Perspective,
            section: super::section::encode(&self.ui.section),
        };
        // Not an undo step (live ui-parity named-views-add: Undo stays off after the view is saved).
        self.doc.update(cx, |doc, cx| {
            doc.edit_tab_not_undoable(self.tab, &format!("Save view : {name}"), cx, |c| {
                if let noshape_model::TabContent::PartStudio(ps) = c {
                    ps.named_views.push(view);
                }
            });
        });
        // Live walk7 7-saved: the select then reads the saved view, its remove button on.
        self.named_view_picked = Some(name);
    }

    pub(super) fn apply_named_view(&mut self, v: &noshape_model::partstudio::NamedView, window: &mut Window, cx: &mut Context<Self>) {
        // Named views restore the section state too (Onshape).
        if !v.section.is_empty() || !self.ui.section.is_empty() {
            self.restore_section(&v.section, window, cx);
        }
        self.push_camera_history(cx);
        self.viewport.update(cx, |vp, cx| {
            let mut to = vp.camera;
            to.target = glam::DVec3::from_array(v.target);
            to.rotation = glam::DQuat::from_array(v.rotation).normalize();
            to.distance = v.distance;
            to.projection = if v.perspective { noshape_render::Projection::Perspective } else { noshape_render::Projection::Orthographic };
            vp.animate_to_named_view(to, cx);
        });
    }

    /// Onshape's Named views dialog (live part-studio/75-76,
    /// dom/panel-named-views.txt): 265 px at the feature dialog's place; a
    /// 29 px header "Named views" ×; the 220 px "New view name" field and a
    /// 30 x 31 "+" (save the current view); then "No views created", or a
    /// "Select a view" list (picking one goes there) and a 30 x 31 remove
    /// button; the help row.
    pub(super) fn render_named_views(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (st, _) = self.named_views.as_ref()?;
        let st = st.clone();
        // In the order saved, new ones last (live display-modes-1125).
        let views: Vec<String> = self.studio(cx).map(|s| s.named_views.iter().map(|v| v.name.clone()).collect()).unwrap_or_default();
        if self.named_view_picked.as_ref().is_some_and(|n| !views.contains(n)) {
            self.named_view_picked = None;
        }
        let props = crate::named_views_dialog::Props { views, picked: self.named_view_picked.clone(), taken: self.named_view_taken };
        let dialog = crate::named_views_dialog::render(props, &st, "ps-named-views", &cx.entity(), Self::on_named_views_action, cx);
        Some(noshape_ui::form_placed(div().absolute(), 0., 3.).child(dialog).into_any_element())
    }

    /// The Named views dialog's buttons and list ([`crate::named_views_dialog`]).
    fn on_named_views_action(&mut self, a: crate::named_views_dialog::Action, window: &mut Window, cx: &mut Context<Self>) {
        use crate::named_views_dialog::Action;
        match a {
            Action::Close => self.close_named_views(window, cx),
            Action::Add => self.add_named_view(window, cx),
            Action::Pick(name) => {
                if let Some(v) = self.studio(cx).and_then(|s| s.named_views.iter().find(|v| v.name == name).cloned()) {
                    self.apply_named_view(&v, window, cx);
                }
                self.named_view_picked = Some(name);
                cx.notify();
            }
            Action::Remove => {
                let Some(name) = self.named_view_picked.take() else { return };
                self.doc.update(cx, |doc, cx| {
                    doc.edit_tab_not_undoable(self.tab, &format!("Delete view : {name}"), cx, |c| {
                        if let noshape_model::TabContent::PartStudio(ps) = c {
                            ps.named_views.retain(|v| v.name != name);
                        }
                    });
                });
                cx.notify();
            }
        }
    }
}


// A sketch tool's search name and key badge (shared with the agent API's
// ui_search_tools).
use noshape_ops::tool_search::{sketch_search_name, sketch_tool_shortcut};

#[cfg(test)]
mod tests {
    use super::*;
    // The glob import brings GPUI's `test` attribute; use the built-in one.
    use std::prelude::v1::test;

    /// Live qa5-ts-sketch-*: a sketch tool is searched and listed under its
    /// live title (which has a live description), with its key badge.
    #[test]
    fn sketch_tools_search_by_live_titles() {
        use crate::sketch_mode::Tool;
        for t in super::super::sketch::all_sketch_tools() {
            let name = sketch_search_name(t);
            assert!(crate::tool_text::sketch_description(name).is_some(), "{name} ({}) is not a live sketch tool title", t.label());
        }
        assert_eq!((sketch_search_name(Tool::Fillet), sketch_tool_shortcut(Tool::Fillet)), ("Fillet", Some("Shift+F")));
        assert_eq!((sketch_search_name(Tool::Chamfer), sketch_tool_shortcut(Tool::Chamfer)), ("Chamfer", None));
        assert_eq!((sketch_search_name(Tool::Offset), sketch_tool_shortcut(Tool::Offset)), ("Offset", Some("O")));
        assert_eq!(sketch_search_name(Tool::LinearPattern), "Linear pattern");
        assert_eq!(sketch_search_name(Tool::Mirror), "Mirror");
    }
}
