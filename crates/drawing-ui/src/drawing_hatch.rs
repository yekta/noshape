//! Drawing editor: Onshape's Hatch region dialog (live drawing/468–472,
//! dom/drawing-hatch-dialog.txt, drawing-hatch-lists.json). Profile tools
//! (Center point circle ▾, Corner rectangle ▾, Spline, Polygon); the
//! "Closed profiles" list (a click inside a closed sketch profile or a
//! region of a view adds "Hatch N" ×); tabs ANSI | ISO | General; Pattern
//! (icon list); Scale and Angle (editable, Auto / 1.0–10.0 / 0.0°–180.0°;
//! not on General); Color (swatch + ☑ Drawing properties); a preview box.
//! While the dialog is open the hatch shows tan with its profile in
//! reference blue. ✓ adds a region per profile (or, from "Edit hatch",
//! updates the region).

use crate::drawing_sketch::SkTool;
use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use crate::theme::p;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{SectionHatch, ViewId};
use noshape_model::drawing::hatch_pat::{self, GROUPS};
use noshape_model::drawing::sheet_sketch::HatchRegion;

/// A closed profile: outer boundary and holes (sheet mm).
pub type Profile = (Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>);
/// The previewed hatch's ink: what the pointer is over.
fn hatch_preview() -> [u8; 3] {
    let [r, g, b, _] = sheet_marks().hover.rgb8();
    [r, g, b]
}


/// Hatch region dialog state.
pub struct HatchDlg {
    /// Editing this region (None: new ones).
    pub edit: Option<u64>,
    /// Pattern group (tab) and pattern ([`hatch_pat::pattern`]).
    pub standard: usize,
    pub pattern: usize,
    /// "Auto" or a number.
    pub scale: Entity<InputState>,
    /// "Auto" or degrees.
    pub angle: Entity<InputState>,
    /// Use the drawing's hatch color, else `color`.
    pub drawing_color: bool,
    pub color: Option<[u8; 3]>,
    /// The picked closed profiles, each in a view (view coordinates) or on
    /// the sheet.
    pub profiles: Vec<(Profile, Option<ViewId>)>,
    /// The sheet sketch's last entity id when the dialog opened (what is drawn in it comes after).
    pub sketch_start: u32,
    /// Edit hatch section... (live asb 10-23 views (4)): the picked hatch
    /// regions of views' cuts (a point inside each, view coordinates);
    /// None: the Hatch region dialog.
    pub sections: Option<Vec<(ViewId, [f64; 2])>>,
    /// Edit hatch region...: the region as the panel opened with it.
    opened: Vec<HatchRegion>,
    /// Edit hatch section...: the first picked region's own style, and the same as the panel's fields read it.
    first_style: Option<[Option<SectionHatch>; 2]>,
    _subs: [Subscription; 2],
}

/// General › None in Edit hatch section... (the region unhatched).
const NO_PATTERN: usize = usize::MAX;

impl HatchDlg {
    /// The dialog's options as typed (see `noshape_scene::drawing_tools::HatchOpts`).
    fn opts(&self, cx: &App) -> noshape_scene::drawing_tools::HatchOpts {
        noshape_scene::drawing_tools::HatchOpts {
            standard: self.standard,
            pattern: self.pattern,
            scale: self.scale.read(cx).value().to_string(),
            angle: self.angle.read(cx).value().to_string(),
            drawing_color: self.drawing_color,
            color: self.color,
            profiles: self.profiles.clone(),
        }
    }

    fn scale_value(&self, cx: &App) -> f64 {
        self.opts(cx).scale_value()
    }

    /// The angle added to the pattern's own.
    fn angle_value(&self, cx: &App) -> f64 {
        self.opts(cx).angle_value()
    }

    fn regions(&self, first_id: u64, cx: &App) -> Vec<HatchRegion> {
        self.opts(cx).regions(first_id)
    }
}

impl DrawingEditor {
    /// Toolbar Hatch region / context menu "Edit hatch".
    pub fn open_hatch_dialog(&mut self, edit: Option<u64>, window: &mut Window, cx: &mut Context<Self>) {
        let again = self.hatch_dlg.is_some() && edit.is_none();
        self.leave_panels(cx);
        if again {
            self.set_preview(None, cx);
            return;
        }
        let existing = edit.and_then(|id| self.sketch().hatches.iter().find(|h| h.id == id).cloned());
        let (scale_text, angle_text) = match &existing {
            Some(h) => (
                if (h.scale - 1.0).abs() < 1e-9 { "Auto".to_string() } else { format!("{:.1}", h.scale) },
                if h.angle.abs() < 1e-9 { "Auto".to_string() } else { format!("{:.1}°", (h.angle + hatch_pat::base_angle(h.standard, h.pattern)).rem_euclid(360.0)) },
            ),
            None => ("Auto".into(), "Auto".into()),
        };
        let scale = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(scale_text));
        let angle = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(angle_text));
        let sub = |st: &Entity<InputState>, cx: &mut Context<Self>| {
            cx.subscribe(st, |this: &mut Self, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.hatch_preview(cx);
                }
            })
        };
        let subs = [sub(&scale, cx), sub(&angle, cx)];
        let sketch_start = self.sketch().sketch.entities().map(|e| e.id.0).max().unwrap_or(0);
        self.hatch_dlg = Some(match existing {
            Some(h) => HatchDlg { edit, standard: h.standard, pattern: h.pattern, scale, angle, drawing_color: h.color.is_none(), color: h.color, profiles: vec![((h.boundary, h.holes), h.view)], sketch_start, sections: None, opened: Vec::new(), first_style: None, _subs: subs },
            None => HatchDlg { edit: None, standard: 0, pattern: hatch_pat::default_pattern(0), scale, angle, drawing_color: true, color: None, profiles: Vec::new(), sketch_start, sections: None, opened: Vec::new(), first_style: None, _subs: subs },
        });
        if let Some(id) = edit
            && let Some(opened) = self.hatch_dlg.as_ref().map(|d| d.regions(id, cx))
            && let Some(d) = &mut self.hatch_dlg
        {
            d.opened = opened;
        }
        self.tool = Tool::Select;
        self.status = None;
        self.hatch_preview(cx);
    }

    /// The view menu's Edit hatch section...: the Edit hatch panel with an
    /// empty Hatches box (live asbv-36).
    pub fn open_section_hatch_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_hatch_dialog(None, window, cx);
        if self.hatch_dlg.is_none() {
            self.open_hatch_dialog(None, window, cx);
        }
        if let Some(d) = &mut self.hatch_dlg {
            d.sections = Some(Vec::new());
        }
        self.hatch_preview(cx);
    }

    /// The hatch regions of view `v`'s cut (view coordinates).
    pub(crate) fn section_regions_of(&self, v: ViewId) -> Option<Vec<noshape_model::drawing::views::HatchArea>> {
        let g = self.geoms.get(&v)?;
        noshape_model::drawing::views::section_regions(&g.section_segments)
    }

    /// Edit hatch: a click on a hatch region of a view's cut adds it (or,
    /// picked already, removes it); the first one sets the dialog to its
    /// current style.
    fn section_hatch_click(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let c = self.cursor;
        let Some(view) = self.view_at(c) else { return };
        let (Some(pl), Some(regions)) = (self.placement(view), self.section_regions_of(view)) else { return };
        let at = pl.to_view(c);
        let region_at = noshape_model::drawing::views::section_region_at;
        let Some(k) = region_at(&regions, at) else { return };
        let current = self.section_style_at(view, at);
        let Some(d) = &mut self.hatch_dlg else { return };
        let Some(list) = &mut d.sections else { return };
        let mut texts = None;
        if let Some(i) = list.iter().position(|(v, p)| *v == view && region_at(&regions, *p) == Some(k)) {
            list.remove(i);
        } else {
            let first = list.is_empty();
            list.push((view, at));
            if first {
                let h = current.clone().unwrap_or(SectionHatch { at, standard: 0, pattern: Some(hatch_pat::default_pattern(0)), scale: 1.0, angle: 0.0, color: None });
                d.standard = h.standard;
                d.pattern = h.pattern.unwrap_or(NO_PATTERN);
                d.drawing_color = h.color.is_none();
                d.color = h.color;
                // Scale / Angle as the Hatch region dialog shows them.
                let scale = if (h.scale - 1.0).abs() < 1e-9 { "Auto".to_string() } else { format!("{:.1}", h.scale) };
                let base = h.pattern.map(|p| hatch_pat::base_angle(h.standard, p)).unwrap_or(0.0);
                let angle = if h.angle.abs() < 1e-9 { "Auto".to_string() } else { format!("{:.1}°", (h.angle + base).rem_euclid(360.0)) };
                texts = Some((d.scale.clone(), scale, d.angle.clone(), angle, current));
            }
        }
        if let Some((s_in, s, a_in, a, own)) = texts {
            s_in.update(cx, |x, cx| x.set_value(s, window, cx));
            a_in.update(cx, |x, cx| x.set_value(a, window, cx));
            let read = self.section_style(cx);
            if let Some(d) = &mut self.hatch_dlg {
                d.first_style = Some([own, read]);
            }
        }
        self.hatch_preview(cx);
    }

    /// The own style of the hatch region at `at` (None: the drawing's hatch); its `at` is left out.
    fn section_style_at(&self, view: ViewId, at: [f64; 2]) -> Option<SectionHatch> {
        let regions = self.section_regions_of(view)?;
        let k = noshape_model::drawing::views::section_region_at(&regions, at)?;
        let own = noshape_model::drawing::views::section_region_styles(&regions, &self.drawing_sheet().view(view)?.section_hatches)[k];
        own.map(|h| SectionHatch { at: [0.0, 0.0], ..h.clone() })
    }

    /// Edit hatch section...: the tick would change a picked region.
    fn section_hatch_changed(&self, cx: &App) -> bool {
        let Some(d) = &self.hatch_dlg else { return false };
        let style = self.section_style(cx);
        d.sections.iter().flatten().any(|&(view, at)| {
            let own = self.section_style_at(view, at);
            let untouched = d.first_style.as_ref().is_some_and(|[first, read]| own == *first && style == *read);
            own != style && !untouched
        })
    }

    /// The dialog's style for the picked regions (None: the drawing's hatch,
    /// "ANSI31 general (drawing)" at Auto in the drawing's color).
    fn section_style(&self, cx: &App) -> Option<SectionHatch> {
        let d = self.hatch_dlg.as_ref()?;
        let (scale, angle) = (d.scale_value(cx), d.angle_value(cx));
        let default = d.standard == 0 && d.pattern == hatch_pat::default_pattern(0) && (scale - 1.0).abs() < 1e-9 && angle.abs() < 1e-9 && d.drawing_color;
        (!default).then(|| SectionHatch {
            at: [0.0, 0.0],
            standard: d.standard,
            pattern: (d.pattern != NO_PATTERN).then_some(d.pattern),
            scale,
            angle,
            color: if d.drawing_color { None } else { d.color },
        })
    }

    /// The drawing with the dialog's style on the picked regions (`tint`:
    /// the preview's tan).
    fn section_hatched(&self, tint: bool, cx: &App) -> Option<noshape_model::drawing::Drawing> {
        let list = self.hatch_dlg.as_ref()?.sections.clone()?;
        let style = self.section_style(cx);
        let mut dr = self.drawing.clone();
        for (view, at) in list {
            let Some(geo) = self.geoms.get(&view).cloned() else { continue };
            let Some(v) = dr.sheets.get_mut(self.sheet).and_then(|s| s.view_mut(view)) else { continue };
            // The preview shows the default hatch tan too.
            let st = match (&style, tint) {
                (Some(h), true) => Some(SectionHatch { color: Some(hatch_preview()), ..h.clone() }),
                (None, true) => Some(SectionHatch { at, standard: 0, pattern: Some(hatch_pat::default_pattern(0)), scale: 1.0, angle: 0.0, color: Some(hatch_preview()) }),
                (s, false) => s.clone(),
            };
            noshape_scene::drawing_tools::set_section_hatch(v, &geo, at, st);
        }
        Some(dr)
    }

    /// A click while the dialog is open (no sketch tool): add the closed
    /// sketch profile (else the region of a view) under the cursor. True
    /// when used.
    pub fn hatch_click(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.hatch_dlg.is_none() || !matches!(self.tool, Tool::Select) {
            return false;
        }
        if self.hatch_dlg.as_ref().is_some_and(|d| d.sections.is_some()) {
            self.section_hatch_click(window, cx);
            return true;
        }
        let Some(picked) = self.pk().hatch_profile_at(self.cursor) else { return true };
        if let Some(d) = &mut self.hatch_dlg {
            noshape_scene::drawing_tools::hatch_toggle(&mut d.profiles, picked, d.edit.is_some());
        }
        self.hatch_preview(cx);
        true
    }

    /// A closed shape just drawn with the dialog's profile tools: the profile at `inside` joins its closed profiles.
    pub fn hatch_add_drawn(&mut self, inside: [f64; 2], cx: &mut Context<Self>) {
        if self.hatch_dlg.as_ref().is_none_or(|d| d.sections.is_some()) {
            return;
        }
        let Some(picked) = self.pk().hatch_profile_at(inside) else { return };
        if let Some(d) = &mut self.hatch_dlg
            && !d.profiles.contains(&picked)
        {
            noshape_scene::drawing_tools::hatch_toggle(&mut d.profiles, picked, d.edit.is_some());
        }
        self.hatch_preview(cx);
    }

    /// Ids for the dialog's regions: the edited one, else new ones.
    fn hatch_first_id(&self) -> u64 {
        self.hatch_dlg.as_ref().and_then(|d| d.edit).unwrap_or_else(|| self.sketch().next_hatch_id())
    }

    /// Show the hatches (tan) in the preview while the dialog is open.
    fn hatch_preview(&mut self, cx: &mut Context<Self>) {
        if let Some(dr) = self.section_hatched(true, cx) {
            self.set_preview(Some(dr), cx);
            cx.notify();
            return;
        }
        let Some(d) = &self.hatch_dlg else { return };
        let first = self.hatch_first_id();
        let mut regions = d.regions(first, cx);
        for r in &mut regions {
            r.color = Some(hatch_preview());
        }
        let mut dr = self.drawing.clone();
        let hs = &mut dr.sheets[self.sheet].sketch.hatches;
        if let Some(id) = d.edit {
            hs.retain(|x| x.id != id);
        }
        hs.extend(regions);
        self.set_preview(Some(dr), cx);
        cx.notify();
    }

    pub(crate) fn accept_hatch(&mut self, cx: &mut Context<Self>) {
        // Edit hatch section...: the picked regions take the style.
        if let Some(dr) = self.section_hatched(false, cx) {
            let picked = self.hatch_dlg.take().and_then(|d| d.sections).is_some_and(|l| !l.is_empty());
            self.preview = None;
            if picked {
                let s = dr.sheets[self.sheet].clone();
                self.edit_sheet("Edit hatch", cx, |x| *x = s);
            } else {
                self.refresh(cx);
            }
            cx.notify();
            return;
        }
        let first = self.hatch_first_id();
        let Some(d) = self.hatch_dlg.take() else { return };
        self.preview = None;
        // A profile tool picked in the dialog ends with it (live2 drw-hatch-panel, drw-hatch-rect-edit: no tool after ✓).
        if matches!(self.tool, Tool::Sketch { .. }) {
            self.tool = Tool::Select;
        }
        let regions = d.regions(first, cx);
        if regions.is_empty() {
            self.refresh(cx);
        } else {
            let edit = d.edit;
            self.edit_sheet(if edit.is_some() { "Edit hatch" } else { "Hatch region" }, cx, |s| noshape_scene::drawing_tools::apply_hatches(&mut s.sketch, edit, regions));
        }
        self.status = None;
        cx.notify();
    }

    /// Another tool was clicked: the picked regions are made and an edited one keeps its change, as by the tick (live
    /// hm1227-drw-panelswap-keep, hm1228-drw-paneledit3, a section's hatch -paneledit4); with nothing picked or changed the
    /// panel just closes.
    pub(crate) fn leave_hatch(&mut self, cx: &mut Context<Self>) {
        let first = self.hatch_first_id();
        let keep = self.hatch_dlg.as_ref().is_some_and(|d| {
            if d.sections.is_some() {
                return self.section_hatch_changed(cx);
            }
            let regions = d.regions(first, cx);
            !regions.is_empty() && regions != d.opened
        });
        if keep {
            self.accept_hatch(cx);
        }
        self.cancel_hatch(cx);
    }

    /// The panel's own profile tools leave it open; the toolbar's close it (live hm1228-drw-panelsketch, -panelrect).
    pub(crate) fn hatch_profile_tool(&mut self, tool: SkTool, cx: &mut Context<Self>) {
        self.start_tool(Tool::Sketch { tool, pts: vec![], from: None }, true, cx);
    }

    pub fn cancel_hatch(&mut self, cx: &mut Context<Self>) -> bool {
        if self.hatch_dlg.take().is_none() {
            return false;
        }
        // (Live: nothing stays selected, drw-hatch-edit, drw-section-hatch-edit.)
        self.selection.clear();
        self.set_preview(None, cx);
        true
    }

    fn set_hatch(&mut self, f: impl FnOnce(&mut HatchDlg), cx: &mut Context<Self>) {
        if let Some(d) = &mut self.hatch_dlg {
            f(d);
        }
        self.hatch_preview(cx);
    }

    pub fn render_hatch_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.hatch_dlg.as_ref()?;
        let pal = p();
        let ed = cx.entity();
        let ink = noshape_ui::role::text_primary();
        let (standard, pattern, drawing_color) = (d.standard, d.pattern, d.drawing_color);
        let general = standard == 2;
        // Edit hatch section... (live asbv-36/37): "Edit hatch", no profile
        // tools, a Hatches box (chips named after the view); the rest once a
        // region is picked; General › None hides Scale, Angle and Color.
        let section_mode = d.sections.is_some();
        // Edit hatch region...: live's "Edit hatch", its region listed without ×.
        let editing = d.edit.is_some();
        let picked = d.sections.as_ref().is_some_and(|l| !l.is_empty());
        let none = pattern == NO_PATTERN;
        let row = |label: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::setting_row(34.))).pl(noshape_ui::inset(5.)).child(div().flex_none().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::text_width(56.)).text_size(noshape_ui::text_step(11.5)).child(label)).child(if noshape_ui::floating() { div().flex_1().min_w_0().child(body).into_any_element() } else { body }).into_any_element();
        // Profile tools (live: circle ▾, rectangle ▾, spline, polygon).
        let cur = match &self.tool {
            Tool::Sketch { tool, .. } => Some(*tool),
            _ => None,
        };
        let menu = |items: &[(SkTool, &'static str, &'static str)]| -> Vec<MenuEntry> {
            items.iter().map(|&(t, label, icon)| MenuEntry::item(label, move |e, _, cx| e.hatch_profile_tool(t, cx)).with_icon(icon)).collect()
        };
        let group = |id: &'static str, main: (SkTool, &'static str, &'static str), items: Vec<MenuEntry>, on: bool, cx: &mut Context<Self>| {
            let ed = ed.clone();
            crate::ui::form_tool_group(
                id,
                crate::ui_script::mark(crate::ui::split_tool_button(SharedString::from(format!("{id}-main")), main.2, on, cx), move || format!("button:{}", main.1)).tooltip(main.1).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.hatch_profile_tool(main.0, cx))),
                crate::ui::tool_caret(SharedString::from(format!("{id}-more")), cx).tooltip(main.1).on_click(move |e, w, cx| open_tool_menu(&items, &ed, e, w, cx)),
                on,
            )
            .into_any_element()
        };
        let tool = |id: &'static str, t: SkTool, icon: &'static str, tip: &'static str, cx: &mut Context<Self>| {
            crate::ui_script::mark(crate::ui::form_tool(crate::ui::tool_button(id, icon, cur == Some(t), cx)), move || format!("button:{tip}")).tooltip(tip).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.hatch_profile_tool(t, cx))).into_any_element()
        };
        let tools = h_flex()
            .pl(px(noshape_ui::padded_side(4., 9.)))
            .pb(noshape_ui::spaced(3.))
            .gap(noshape_ui::between(2.))
            .child(group("hd-circle", (SkTool::Circle, "Center point circle", "circle"), menu(&[(SkTool::Circle, "Center point circle (c)", "circle"), (SkTool::Circle3, "3 point circle", "three-point-circle")]), matches!(cur, Some(SkTool::Circle | SkTool::Circle3)), cx))
            .child(group("hd-rect", (SkTool::CornerRect, "Corner rectangle", "corner-rectangle"), menu(&[(SkTool::CornerRect, "Corner rectangle (g)", "corner-rectangle"), (SkTool::CenterRect, "Center point rectangle (r)", "center-rectangle")]), matches!(cur, Some(SkTool::CornerRect | SkTool::CenterRect)), cx))
            .child(tool("hd-spline", SkTool::Spline, "spline", "Spline", cx))
            .child(tool("hd-polygon", SkTool::Line, "drawing-polygon", "Polygon", cx));
        // Closed profiles (live: a light blue list box, "Hatch N" ×).
        let rows: Vec<AnyElement> = d
            .profiles
            .iter()
            .enumerate()
            .map(|(i, _)| {
                crate::ui_script::mark(h_flex(), move || format!("list_row:Hatch {}", i + 1))
                    .id(("hd-profile", i))
                    .h(noshape_ui::xs(20.))
                    .text_size(noshape_ui::text_step(13.))
                    .child(div().flex_1().child(format!("Hatch {}", i + 1)))
                    .when(!editing, |r| r.child(div().id(("hd-profile-x", i)).tooltip(crate::ui::tooltip(format!("Delete hatch {}", i + 1))).px(noshape_ui::spaced(4.)).text_color(noshape_ui::role::text_sign()).cursor_pointer().map(|d| noshape_ui::take_out(d, px(0.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_hatch(
                            |d| {
                                if i < d.profiles.len() {
                                    d.profiles.remove(i);
                                }
                            },
                            cx,
                        )
                    }))))
                    .into_any_element()
            })
            .collect();
        let section_names: Vec<String> = d
            .sections
            .iter()
            .flatten()
            .map(|(v, _)| {
                self.current_sheet()
                    .view(*v)
                    .map(|x| match &x.kind {
                        noshape_model::drawing::ViewKind::Section { label, .. } | noshape_model::drawing::ViewKind::AlignedSection { label, .. } => format!("Section {label} - {label}"),
                        _ => crate::drawing_props::default_view_name(&self.drawing, self.current_sheet(), x),
                    })
                    .unwrap_or_default()
            })
            .collect();
        let rows = match &d.sections {
            Some(_) => section_names
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    h_flex()
                        .id(("hd-section", i))
                        .h(noshape_ui::xs(20.))
                        .text_size(noshape_ui::text_step(13.))
                        .child(noshape_ui::long_name(div().flex_1()).child(name.clone()))
                        .child(div().id(("hd-section-x", i)).px(noshape_ui::spaced(4.)).text_color(noshape_ui::role::text_sign()).cursor_pointer().map(|d| noshape_ui::take_out(d, px(0.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.set_hatch(
                                |d| {
                                    if let Some(l) = &mut d.sections
                                        && i < l.len()
                                    {
                                        l.remove(i);
                                    }
                                },
                                cx,
                            )
                        })))
                        .into_any_element()
                })
                .collect(),
            None => rows,
        };
        let profiles = v_flex()
            .id("hd-profiles")
            // (Not over its rows: live2 drw-hatch-rect-edit, "Hatch 1" hovered shows none.)
            .when(!section_mode && d.profiles.is_empty(), |d| d.tooltip(crate::ui::tooltip("Select or create closed profile for hatch region")))
            .mx(noshape_ui::spaced(9.))
            .my(noshape_ui::spaced(3.))
            .px(noshape_ui::spaced(6.))
            .py(noshape_ui::spaced(4.))
            .min_h(noshape_ui::md(46.))
            // Its words start and its crosses stand where the texts and the arrows of the fields under it do.
            .when(noshape_ui::floating(), |d| d.justify_center().pl(noshape_ui::field_side(0.)).pr(px(noshape_ui::t().space.xs - noshape_ui::t().size.border)))
            .rounded(px(noshape_ui::t().radius.small))
            .border_1()
            .border_color(noshape_ui::role::drawing_picks_line())
            .bg(noshape_ui::role::surface_next())
            .map(noshape_ui::input_box)
            // With profiles listed, its caption keeps the tooltip (live2 drw-hatch-panel-tips s9).
            .child(div().id("hd-profiles-cap").text_size(noshape_ui::text_step(10.)).text_color(noshape_ui::role::text_heading()).when(!section_mode && !d.profiles.is_empty(), |c| c.tooltip(crate::ui::tooltip("Select or create closed profile for hatch region"))).child(if section_mode { "Hatches" } else { "Closed profiles" }))
            .children(rows);
        // Tabs ANSI | ISO | General.
        let tabs = h_flex().mx(noshape_ui::spaced(9.)).my(noshape_ui::spaced(3.)).border_b_1().border_color(noshape_ui::role::border_row()).map(|d| noshape_ui::tabs_at(d, 9.)).children(GROUPS.iter().enumerate().map(|(g, (name, _))| {
            let on = g == standard;
            let tip = format!("{name} patterns");
            div()
                .id(("hd-tab", g))
                .map(|d| crate::ui_script::mark(d, || format!("tab:{name}")))
                // (Live's runner finds it by its tooltip too: live2 drw-hatch-*-patterns.)
                .map(|d| crate::ui_script::mark(d, || format!("button:{name} patterns")))
                .flex_1()
                .h(noshape_ui::md(26.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(13.))
                .cursor_pointer()
                .when(on, |e| e.text_color(noshape_ui::role::accent_fill()).font_weight(noshape_ui::semibold()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(*name)
                .tooltip(crate::ui::tooltip(tip))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_hatch(
                        |d| {
                            if d.standard != g {
                                d.standard = g;
                                // Edit hatch section's General opens on None (live2 drw-section-hatch-general-none).
                                d.pattern = if section_mode && g == 2 { NO_PATTERN } else { hatch_pat::default_pattern(g) };
                            }
                        },
                        cx,
                    )
                }))
                .into_any_element()
        }));
        // Pattern: icon list.
        let pat = if none { "None" } else { hatch_pat::pattern(standard, pattern).map(|p| p.name).unwrap_or("") };
        let pattern_btn = {
            let ed = ed.clone();
            // (Found by the shown pattern, as live's select: `dropdown: None` on General.)
            let shown = pat.to_string();
            let field = div().id("hd-pattern-field").debug_selector(|| "hd-pattern-field".into()).map(move |d| crate::ui_script::mark(d, move || format!("dropdown:{shown}")));
            let btn = Button::new("hd-pattern")
                .ghost()
                .xsmall()
                .w(noshape_ui::text_width(188.))
                .rounded_none()
                .border_b_1()
                .border_color(noshape_ui::rule(noshape_ui::role::drawing_rule()))
                .dropdown_caret(true)
                .child(div().text_size(noshape_ui::typed_size(12.)).text_color(ink).when(noshape_ui::floating(), noshape_ui::choice_name).child(crate::i18n::word("hatch", pat)))
                // In line with Scale and Angle under it.
                .when(noshape_ui::floating(), |b| noshape_ui::choice_word(b.w_full().h(noshape_ui::md(28.))))
                .map(noshape_ui::input_box)
                .os_dropdown_menu("hd-pattern-dd", true, move |mut m, _, _| {
                    // 2 px wider than the field, 30 px rows, 1 px under it, at most 341 px tall, then it scrolls; low in the
                    // window it opens above the field (live2 hatch-list-1118).
                    // Its names 12 px, 36 px in (live drw-hatch-panel 10: "ANSI31 general (drawing)" whole).
                    m = m.select_list(190.).truncate_labels().row_height(30.).text_px(12.).text_inset(36.).max_height(341., 1.);
                    // Edit hatch section...: General starts with None (live (4)).
                    if section_mode && standard == 2 {
                        let e = ed.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new("None").checked(none).on_click(move |_, _, cx| e.update(cx, |t, cx| t.set_hatch(|d| d.pattern = NO_PATTERN, cx))));
                    }
                    for i in hatch_pat::display_order(standard) {
                        let Some(p) = hatch_pat::pattern(standard, i) else { continue };
                        let e = ed.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(crate::i18n::word("hatch", p.name)).icon_name(&hatch_pat::icon_name(standard, i)).checked(i == pattern).on_click(move |_, _, cx| e.update(cx, |t, cx| t.set_hatch(|d| d.pattern = i, cx))));
                    }
                    m
                });
            // (And by name: live2's drw-hatch-panel clicks the list's arrow.)
            crate::ui_script::wrap(field.child(btn).into_any_element(), || "dropdown:Pattern".into())
        };
        // Scale / Angle: editable boxes with a list.
        // Their lists open under the whole field, as wide, 26 px rows of 12 px text with a ✓ on the current value,
        // scrolling past 203 px (live drw-hatch-panel 14 / 18).
        let combo = |id: &'static str, name: &'static str, input: &Entity<InputState>, items: Vec<String>| -> AnyElement {
            let current = input.read(cx).value().to_string();
            let (ed, input2) = (ed.clone(), input.clone());
            let field = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
            let probe = field.clone();
            // A second click on the caret only closes its list (live drw-hatch-panel 15 / 19).
            let was_open: std::rc::Rc<std::cell::Cell<bool>> = Default::default();
            let pressed = was_open.clone();
            h_flex()
                .map(|d| if noshape_ui::floating() { d.w_full().h(noshape_ui::md(28.)) } else { d.w(noshape_ui::text_width(188.)) })
                .relative()
                .border_b_1()
                .border_color(noshape_ui::rule(noshape_ui::role::drawing_rule()))
                .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                .map(noshape_ui::input_box)
                .child(crate::ui_script::mark(div().flex_1(), move || format!("field:{name}")).child(Input::new(input).text_size(noshape_ui::typed_size(13.33)).text_color(noshape_ui::role::text_primary()).appearance(false).xsmall().px(noshape_ui::typed_side(4.))))
                .child(crate::ui_script::wrap(div().capture_any_mouse_down(move |_, _, cx| pressed.set(crate::os_ui::dropdown_open(id, cx))).child(Button::new(id).ghost().xsmall().dropdown_caret(true).when(noshape_ui::floating(), |b| b.rounded(px(noshape_ui::t().size.xs.radius))).on_click(move |_, window, cx| {
                    if was_open.take() {
                        return;
                    }
                    let (items, current, ed, input2, b) = (items.clone(), current.clone(), ed.clone(), input2.clone(), field.get());
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                        m = m.min_width(f32::from(b.size.width) + 2.).row_height(26.).text_px(12.).max_height(203., 1.);
                        for v in &items {
                            let (e, st, v) = (ed.clone(), input2.clone(), v.clone());
                            m = m.item(crate::os_menu::OsMenuItem::new(v.clone()).checked(current == v).on_click(move |_, window, cx| {
                                st.update(cx, |s, cx| s.set_value(v.clone(), window, cx));
                                e.update(cx, |t, cx| t.hatch_preview(cx));
                            }));
                        }
                        m
                    });
                    crate::os_ui::remember_dropdown(id, &menu);
                    crate::os_menu::open_anchored(point(b.origin.x - noshape_ui::hairline(), b.origin.y + b.size.height + noshape_ui::hairline()), Anchor::TopLeft, menu, window, cx);
                })).into_any_element(), move || format!("dropdown:{name}")))
                .into_any_element()
        };
        let scales: Vec<String> = std::iter::once("Auto".to_string()).chain((1..=10).map(|k| format!("{k}.0"))).collect();
        let angles: Vec<String> = std::iter::once("Auto".to_string()).chain((0..=12).map(|k| format!("{}.0°", k * 15))).collect();
        // Color: the swatch (presets) and ☑ Drawing properties.
        let c = d.color.unwrap_or([0, 0, 0]);
        let swatch_color = gpui_kit::rgb(crate::drawing_color::rgb_hex(c));
        let swatch = {
            let ed = ed.clone();
            let current = d.color;
            div().id("hd-color").debug_selector(|| "hd-color".into()).when(noshape_ui::floating(), |d| d.flex_none()).size(noshape_ui::sm(22.)).bg(if drawing_color { noshape_ui::role::drawing_swatch_black() } else { swatch_color }).map(|d| noshape_ui::page_swatch(d, if drawing_color { 0 } else { crate::drawing_color::rgb_hex(c) })).when(drawing_color, |e| e.cursor_not_allowed()).when(!drawing_color, |e| {
                noshape_ui::swatch_button(e, crate::drawing_color::rgb_hex(c)).cursor_pointer().on_click(move |ev, window, cx| {
                    let ed = ed.clone();
                    let entries: Vec<MenuEntry> = crate::drawing_drawprops::COLORS
                        .iter()
                        .map(|&(n, c)| MenuEntry::check(n, current == c, move |t, _, cx| t.set_hatch(|d| d.color = c, cx)))
                        .collect();
                    open_tool_menu(&entries, &ed, ev, window, cx);
                })
            })
        };
        let from_drawing = crate::ui::toggle_room(div()).child(crate::drawing_chrome::DrCheckbox::new("hd-dcolor").label("Drawing properties").checked(drawing_color).on_click(cx.listener(|this, v: &bool, _, cx| {
            let v = *v;
            this.set_hatch(|d| d.drawing_color = v, cx)
        })));
        // The new look's switch has a line of its own, as every named switch.
        let color = if noshape_ui::floating() {
            v_flex().pb(px(noshape_ui::row_gap(0.))).child(row("Color", swatch.into_any_element())).child(noshape_ui::setting_row_of(h_flex(), 34.).child(from_drawing))
        } else {
            let name = div().flex_none().w(noshape_ui::text_width(48.)).text_size(noshape_ui::text_step(11.5)).child("Color");
            noshape_ui::setting_row_of(h_flex(), 34.).pl(noshape_ui::inset(5.)).gap(noshape_ui::between(8.)).child(name).child(swatch).child(from_drawing)
        };
        // The preview box (live: 150 × 100 canvas, the pattern in a framed box).
        let preview = {
            let floating = noshape_ui::floating();
            let (scale, angle) = (d.scale_value(cx), d.angle_value(cx));
            let col = if drawing_color { noshape_ui::paint(noshape_ui::t().drawing.swatch_black) } else { swatch_color.into() };
            let pattern = canvas(
                |_, _, _| (),
                move |b, _, window, _| {
                    let (w, h) = (126.0f64, 62.0f64);
                    let o = b.origin + point((b.size.width - px(w as f32)) * 0.5, (b.size.height - px(h as f32)) * 0.5);
                    // Pattern units: 3.2 px per mm.
                    let k = 3.2;
                    let rect = [[0.0, 0.0], [w / k, 0.0], [w / k, h / k], [0.0, h / k]];
                    let to = |q: [f64; 2]| o + point(px((q[0] * k) as f32), px((h - q[1] * k) as f32));
                    if let Some(p) = hatch_pat::pattern(standard, pattern) {
                        if p.families.is_empty() {
                            window.paint_quad(fill(Bounds::new(o, size(px(w as f32), px(h as f32))), col));
                        }
                        for l in hatch_pat::lines(p, &rect, &[], scale, angle) {
                            let mut pb = PathBuilder::stroke(noshape_ui::hairline());
                            pb.move_to(to(l[0]));
                            pb.line_to(to(l[1]));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, col);
                            }
                        }
                    }
                    window.paint_quad(outline(Bounds::new(o, size(px(w as f32), px(h as f32))), noshape_ui::paint(noshape_ui::t().drawing.swatch_black), BorderStyle::default()));
                },
            )
            .size_full();
            div()
                .debug_selector(|| "hd-preview".into())
                .flex_none()
                .w(noshape_ui::text_width(150.))
                .h(noshape_ui::text_line(100.))
                .ml(px(noshape_ui::padded_side(45., 59.)))
                // The sheet's white in every theme: the lines have the colours they get on the paper.
                .when(floating, |d| d.border_1().map(noshape_ui::preview_tile).bg(noshape_ui::role::preview_paper()))
                .child(pattern)
        };
        let ok_disabled = if section_mode { !picked } else { d.profiles.is_empty() };
        let show_style = !section_mode || picked;
        crate::ui_script::note_dialog(|| {
            let mut text: Vec<String> = vec![(if section_mode || editing { "Edit hatch" } else { "Hatch region" }).into(), (if section_mode { "Hatches" } else { "Closed profiles" }).into()];
            let names = if section_mode { section_names.clone() } else { (1..=d.profiles.len()).map(|i| format!("Hatch {i}")).collect() };
            for n in names {
                text.push(n);
                if section_mode || !editing {
                    text.push("×".into());
                }
            }
            if show_style {
                text.extend(GROUPS.iter().map(|(g, _)| g.to_string()));
                text.extend(["Pattern".into(), pat.into()]);
                if !general && !none {
                    text.extend(["Scale".into(), "Angle".into()]);
                }
                if !none {
                    text.extend(["Color".into(), "Drawing properties".into()]);
                }
            }
            // Its sketch tools' tips as `texts` (the drawing matrix; live's recorder reads the panel's text).
            let tips: &[&str] = if section_mode { &[] } else { &["Center point circle", "Corner rectangle", "Spline", "Polygon"] };
            serde_json::json!({ "kind": "drawing-panel", "title": text[0], "text": text, "texts": tips })
        });
        let settings = v_flex()
            .when(!section_mode, |e| e.child(div().pt(noshape_ui::spaced(6.)).child(tools)))
            .child(profiles)
            .when(show_style, |e| {
                e.child(tabs)
                    .child(div().px(noshape_ui::spaced(9.)).child(row("Pattern", pattern_btn)))
                    .when(!general && !none, |e| e.child(div().px(noshape_ui::spaced(9.)).child(row(crate::i18n::word("drawing", "Scale"), combo("hd-scale", "Scale", &d.scale, scales)))).child(div().px(noshape_ui::spaced(9.)).child(row("Angle", combo("hd-angle", "Angle", &d.angle, angles)))))
                    .when(!none, |e| e.child(noshape_ui::padded_last(div(), 9.).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_row())).child(color)))
                    .child(div().pt(noshape_ui::spaced(4.)).child(preview))
            });
        let left = px(self.dialog_left());
        let card = v_flex()
            .id("dr-hatch-dlg")
            .absolute()
            .top(px(DIALOG_TOP))
            .left(px(0.))
            .map(|d| noshape_ui::padded(d, 268., 9.))
            .pb(px(noshape_ui::side_room(9.)))
            .bg(pal.dialog_bg)
            .map(noshape_ui::drawing_card)
            .text_color(ink)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(Self::pointer_off_sheet))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                noshape_ui::padded_header(noshape_ui::drawing_bar(30., 11.), 9.)
                    .child(noshape_ui::drawing_title(if section_mode || editing { "Edit hatch" } else { "Hatch region" }))
                    .child(
                        div()
                            .id("hd-ok")
                            .map(|d| noshape_ui::drawing_accept(d, ok_disabled))
                            .cursor_pointer()
                            .child(crate::drawing_chrome::ok_check(18.))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_hatch(cx))),
                    )
                    .child(
                        div()
                            .id("hd-cancel")
                            .map(noshape_ui::drawing_cancel).cursor_pointer()
                            .child(crate::drawing_chrome::cancel_x(cx))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.cancel_hatch(cx);
                                cx.notify();
                            })),
                    ),
            )
            .when(section_mode && !noshape_ui::floating(), |e| e.pt(noshape_ui::spaced(6.)))
            .child(if noshape_ui::floating() { div().id("hatch-settings").debug_selector(|| "hatch-settings".into()).min_h_0().overflow_y_scroll().child(settings.flex_none()).into_any_element() } else { settings.into_any_element() });
        Some(noshape_ui::picker_held(card, left).into_any_element())
    }
}
