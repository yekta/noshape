//! Appearances (Onshape "Customizing appearances"): the Appearance editor
//! for parts (color, transparency, tessellation quality), faces, features
//! and sketches, and the Appearance panel listing every custom appearance.
//! Face and feature colors reach the renderer as per-vertex colors.

use super::PartStudioView;
use noshape_scene::view_look::part_color;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use crate::os_menu::OsContextMenuExt as _;
use gpui_kit::*;
use noshape_model::BodyId;
use noshape_model::partstudio::{Appearance, AppearanceTarget, FaceAppearance, TessQuality};
use noshape_model::reference::{FeatureId, Reference};
pub use noshape_ops::appearance::face_colors;
use std::collections::HashMap;
use std::sync::Arc;

pub use crate::scene_builder::VertexColors;
use crate::actions::{AppearanceNextField, AppearancePrevField};

/// The Appearance editor's Palette tab (live dom/dialog-appearance-editor.txt):
/// a top row of black / blue / red, then the 8 default part colours; under
/// them a 3-column ramp of greys (7 rows) and an 8-column colour grid (7 rows).
pub const PALETTE_TOP_A: [u32; 3] = [0x000000, 0x0000ff, 0xff0000];
pub const PALETTE_TOP_B: [u32; 8] = [0x9dcfed, 0xa5a5a5, 0x3b61b4, 0xeaeaea, 0xc4e2f3, 0xf88701, 0x7f7f7f, 0xfab601];
pub const PALETTE_GREYS: [u32; 21] = [
    0xe6e6e6, 0xe6e0cf, 0xcfdbe5, 0xcccccc, 0xccc6b6, 0xb6c2cc, 0xb3b3b3, 0xb3ae9f, 0x9faab3, 0x999999, 0x999487, 0x879199, 0x808080, 0x807c70, 0x707980, 0x666666, 0x666359, 0x596066, 0x4d4d4d,
    0x4d4a43, 0x43484d,
];
pub const PALETTE_GRID: [u32; 56] = [
    0xe3b2a3, 0xebcca7, 0xf0dfad, 0xcbe7be, 0xbcefea, 0xc2d6ec, 0xccbfe9, 0xd9c1dd, 0xe1927a, 0xeab97d, 0xf5d578, 0xa7d293, 0x89dad3, 0x8aaed6, 0xa795d2, 0xc38bcd, 0xdf7251, 0xe9a554, 0xfacb43,
    0x83bc68, 0x57c6bd, 0x5387c0, 0x836abb, 0xae55bc, 0xdd5228, 0xe8922a, 0xffc10e, 0x5fa73d, 0x24b1a6, 0x1651b0, 0x5e40a4, 0x981fac, 0xba401b, 0xc1761c, 0xd29f09, 0x488c29, 0x18948b, 0x165294,
    0x4b2e8f, 0x7d168e, 0x982d0d, 0x995a0e, 0xa67c05, 0x327014, 0x0c786f, 0x10447d, 0x371b7a, 0x610c6f, 0x751b00, 0x723e00, 0x795a00, 0x1b5500, 0x005b54, 0x0b3767, 0x240965, 0x460351,
];

/// The editor field a colour was typed in (it keeps its own text).
#[derive(Clone, Copy, PartialEq)]
enum ColorField {
    Hex,
    Channel(usize),
}

/// The colour a feature's editor starts from: its own, else a sketch's #999 and black for the rest.
fn feature_color(s: &noshape_model::PartStudio, f: FeatureId, own: Option<[f32; 4]>) -> [f32; 4] {
    let sketch = s.feature(f).is_some_and(|x| x.type_id == "sketch");
    own.unwrap_or(if sketch { [srgb_to_lin(0x99), srgb_to_lin(0x99), srgb_to_lin(0x99), 1.0] } else { [0.0, 0.0, 0.0, 1.0] })
}

/// What the open Appearance editor edits.
#[derive(Clone, Debug, PartialEq)]
pub enum EditTarget {
    Parts(Vec<BodyId>),
    /// Faces (and the index of the appearance being edited, if any).
    Faces(Vec<Reference>, Option<usize>),
    /// A feature's faces or a sketch's curves.
    Feature(FeatureId, Option<usize>),
    /// Several features at once (the list's multi-selection menu, live
    /// ui 10-25 b (1): "Add appearance to 2 features…").
    Features(Vec<FeatureId>),
    /// Configured properties: a part's Appearance cell (part, row).
    ConfiguredCell(BodyId, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FacesLeft {
    Graphics,
    Tab,
}

pub struct AppearanceEdit {
    pub target: EditTarget,
    /// sRGB.
    pub rgb: [u8; 3],
    /// 0 = opaque, 1 = invisible (Onshape "Part transparency").
    pub transparency: f32,
    pub tessellation: TessQuality,
    /// The Mixer tab is showing (else Palette).
    pub mixer: bool,
    pub mix: crate::color_mixer::MixerState,
    /// The A slider is being dragged.
    alpha_drag: bool,
    /// The colour it opened with as the document has it (linear): the look may show a part's automatic one in another.
    own: [f32; 4],
    /// Colour, transparency and quality at opening: ✓ stays at 20 % until
    /// one changes (live).
    initial: ([u8; 3], f32, TessQuality),
    /// What it opened on: a face picked or dropped turns Undo on too (live fa113-face-toggled, -two-faces s8).
    initial_target: EditTarget,
    /// What the document's appearances were before the first change went in (live commits as you type: ✕ and Esc
    /// put them back), and the values last put in.
    before: Option<(Vec<FaceAppearance>, std::collections::BTreeMap<BodyId, noshape_model::partstudio::PartProperties>)>,
    applied: ([u8; 3], f32, TessQuality),
    /// The parts' colours as drawn when it opened: live's document keeps them until the colour is committed.
    shown: std::collections::BTreeMap<BodyId, [f32; 4]>,
    /// Tessellation quality's select, Tab's stop after B.
    select_focus: FocusHandle,
    /// It adds a face appearance (✓ is on from the start).
    adds: bool,
    /// Where the keyboard went from the "Faces or features" field: nowhere after a press in the graphics, the tab after
    /// a Palette / Mixer click (live fa113-face-toggled s8, fa113-mixer s8).
    pub(super) faces_left: Option<FacesLeft>,
    pub(super) hex: Entity<InputState>,
    /// R, G, B.
    pub(super) channels: [Entity<InputState>; 3],
    pub(super) alpha: Entity<InputState>,
    /// The colour fields' texts as last left (typed or set): what a refused key leaves.
    typed: std::collections::HashMap<EntityId, String>,
    _subs: Vec<Subscription>,
}

impl AppearanceEdit {
    /// The parts' properties as the document held them before the editor's first change (live's document keeps them
    /// until Enter or a click away commits the colour).
    pub(super) fn committed_props(&self) -> Option<&std::collections::BTreeMap<BodyId, noshape_model::partstudio::PartProperties>> {
        self.before.as_ref().map(|(_, props)| props)
    }

    /// A part's colour as drawn when the editor opened (its preview isn't in live's document yet).
    pub(super) fn committed_color(&self, body: &BodyId) -> Option<[f32; 4]> {
        self.shown.get(body).copied()
    }

    /// ✓ is on: something changed, or it adds a face appearance.
    /// ✓ on: something changed or added; never a face appearance on no faces (live appearance-1123 q1: ✓ off).
    pub(super) fn acceptable(&self) -> bool {
        let no_faces = matches!(&self.target, EditTarget::Faces(f, None) if f.is_empty());
        !no_faces && (self.adds || self.changed())
    }

    /// A value differs from the one it opened with: the toolbar's Undo is on (live fa113-alpha-half s9-s21).
    pub(super) fn changed(&self) -> bool {
        self.initial != (self.rgb, self.transparency, self.tessellation)
    }

    /// The colour the document gets (linear): the one it opened with, exactly, until another is picked.
    fn color(&self) -> [f32; 4] {
        let [r, g, b] = if self.rgb == self.initial.0 { [self.own[0], self.own[1], self.own[2]] } else { self.rgb.map(srgb_to_lin) };
        [r, g, b, 1.0 - self.transparency]
    }

    /// The toolbar's Undo: a value or the picked faces differ from opening.
    pub(super) fn undoable(&self) -> bool {
        self.changed() || self.target != self.initial_target
    }
}

/// sRGB 0..255 to linear 0..1.
pub fn srgb_to_lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// Linear 0..1 to sRGB 0..255.
pub fn lin_to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round() as u8
}

/// Parse `#rrggbb` / `rrggbb` / `rgb`.
pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let t = text.trim().trim_start_matches('#');
    let full: String = match t.len() {
        3 => t.chars().flat_map(|c| [c, c]).collect(),
        6 => t.to_string(),
        _ => return None,
    };
    let v = u32::from_str_radix(&full, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// The editor's # field (live "3B61B4": upper case, the # is its label).
fn hex_field(rgb: [u8; 3]) -> String {
    format!("{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

/// How a row of `selection_appearance_rows` looks in a menu.
pub(super) fn menu_row(row: crate::os_menu::OsMenuItem, label: &str, swatch: Option<Hsla>) -> crate::os_menu::OsMenuItem {
    match swatch {
        Some(c) => row.swatch(c),
        None if label.starts_with("Edit appearance of") => row,
        None => row.icon_name("add-appearance"),
    }
}

impl PartStudioView {
    /// The swatch of a sketch's "Edit sketch appearance…" menu item: its
    /// appearance color, else #999 (live menus/rmb-ps-featurelist-sketch).
    pub(super) fn sketch_swatch(&self, id: FeatureId, cx: &App) -> Hsla {
        let target = AppearanceTarget::Feature(id);
        let color = self.studio(cx).and_then(|s| s.appearances.iter().find(|a| a.target == target).map(|a| a.color));
        color.map_or(noshape_ui::role::text_hint(), |c| rgb([0, 1, 2].iter().fold(0u32, |v, &i| (v << 8) | u32::from(lin_to_srgb(c[i]))))).into()
    }

    /// The appearance (a face's or a feature's) a face shows: its place in the studio's list.
    fn appearance_index_of(&self, face: &Reference, cx: &App) -> Option<usize> {
        let s = self.studio(cx)?;
        let own: std::collections::HashSet<FeatureId> = s.features.iter().map(|f| f.id).collect();
        let (b, fi) = self.display.bodies.iter().find_map(|b| b.face_refs.iter().position(|r| r == face).map(|fi| (b, fi)))?;
        noshape_ops::appearance::face_appearances_of(b, &s.appearances, &own).get(fi).copied().flatten()
    }

    /// The face appearance a face shows (its index and faces), for the face menu's "Edit face appearance…" (live
    /// fa113-reopen-menus s18).
    pub(super) fn face_appearance_of(&self, face: &Reference, cx: &App) -> Option<EditTarget> {
        let i = self.appearance_index_of(face, cx)?;
        match &self.studio(cx)?.appearances[i].target {
            AppearanceTarget::Faces(f) => Some(EditTarget::Faces(f.clone(), Some(i))),
            AppearanceTarget::Feature(_) => None,
        }
    }

    /// The different face appearances found on `faces`, in the order they were made (live hm1231-appred5).
    fn face_appearances_on(&self, faces: &[Reference], cx: &App) -> Vec<EditTarget> {
        let mut found: Vec<EditTarget> = Vec::new();
        for own in faces.iter().filter_map(|f| self.face_appearance_of(f, cx)) {
            if !found.contains(&own) {
                found.push(own);
            }
        }
        found.sort_by_key(|t| if let EditTarget::Faces(_, i) = t { *i } else { None });
        found
    }

    /// Per-vertex colors for the scene: an active analysis map, otherwise
    /// face/feature appearances. Cached per display and inputs.
    pub(super) fn vertex_colors(&mut self, cx: &mut Context<Self>) -> Option<VertexColors> {
        let appearances = self.studio(cx).map(|s| s.appearances.clone()).unwrap_or_default();
        let own: std::collections::HashSet<FeatureId> = self.studio(cx).map(|s| s.features.iter().map(|f| f.id).collect()).unwrap_or_default();
        let curvature = self.ui.curvature_map.as_ref().map(|c| (c.kind, c.bar.palette, c.bar.bounds));
        // Deviation's Surface map: its data, palette, bounds and dimming.
        let deviation = self.ui.analysis_tool.as_ref().filter(|t| t.options.surface).and_then(|t| Some((Arc::as_ptr(t.result.as_ref()?.deviation_map.as_ref()?) as usize, t.bar.palette, t.bar.bounds, t.dim)));
        // The theme's part colours show on faces too.
        let theme = std::ptr::from_ref(noshape_scene::palette::view()) as usize;
        let key = (Arc::as_ptr(&self.display) as usize, format!("{:?}{:?}{:?}{:?}{theme}", appearances, self.ui.analysis, curvature, deviation));
        if let Some((k, v)) = &self.ui.vcolor_cache
            && *k == key
        {
            return v.clone();
        }
        let mut map: HashMap<BodyId, Arc<Vec<[u8; 4]>>> = HashMap::new();
        if matches!(self.ui.analysis, Some(super::analysis::Analysis::Curvature)) {
            // Worked out off the UI thread over every mesh (big parts take seconds): the plain shading until then.
            if self.ui.curvature_job.as_ref().is_some_and(|(k, _)| *k == key) {
                return None;
            }
            let m = self.doc.read(cx).session.doc.settings.units.length.meters();
            let look = curvature.unwrap_or_default();
            let (display, k) = (self.display.clone(), key.clone());
            let task = cx.spawn(async move |this, cx| {
                let (colors, range) = cx.background_spawn(async move { super::analysis::curvature_colors(&display.bodies, look, m) }).await;
                let _ = this.update(cx, |this, cx| {
                    if this.ui.curvature_job.as_ref().is_none_or(|(j, _)| *j != k) {
                        return;
                    }
                    this.ui.curvature_job = None;
                    if let Some(c) = &mut this.ui.curvature_map {
                        c.range = range;
                    }
                    this.ui.vcolor_cache = Some((k, (!colors.is_empty()).then(|| Arc::new(colors))));
                    this.rebuild_scene(cx);
                    cx.notify();
                });
            });
            self.ui.curvature_job = Some((key, task));
            return None;
        }
        for b in self.display.bodies.iter().filter(|b| !b.hidden) {
            let colors = match &self.ui.analysis {
                Some(a) => Some(super::analysis::analysis_colors(b, a)),
                None => face_colors(b, &appearances, &own),
            };
            if let Some(c) = colors {
                map.insert(b.id.clone(), Arc::new(c));
            }
        }
        if deviation.is_some()
            && let Some(dev) = self.ui.analysis_tool.as_ref().and_then(|t| t.result.as_ref()?.deviation_map.clone())
        {
            let k = 1.0 / self.doc.read(cx).session.doc.settings.units.length.meters();
            for (body, verts) in dev.iter() {
                let Some(b) = self.display.bodies.iter().find(|b| &b.id == body) else { continue };
                let mut colors = map.get(body).map(|c| c.to_vec()).unwrap_or_else(|| vec![[0, 0, 0, 0]; b.mesh.positions.len()]);
                for &(i, d) in verts {
                    if let Some(c) = colors.get_mut(i as usize) {
                        *c = self.bar_color(super::thickness::Bar::Deviation, d * k, cx);
                    }
                }
                map.insert(body.clone(), Arc::new(colors));
            }
        }
        let v = (!map.is_empty()).then(|| Arc::new(map));
        self.ui.vcolor_cache = Some((key, v.clone()));
        v
    }

    /// Open the Appearance editor.
    pub(super) fn edit_appearance(&mut self, target: EditTarget, window: &mut Window, cx: &mut Context<Self>) {
        // An editor still open: what it put in is its own undo step.
        self.doc.update(cx, |doc, cx| doc.flush_pending(cx));
        let studio = self.studio(cx).cloned();
        let (own, tess) = match (&target, &studio) {
            (EditTarget::Parts(b), Some(s)) => {
                let first = b.first();
                let props = first.and_then(|b| s.part_properties.get(b));
                let c = props.and_then(|p| p.appearance).map(|a| a.color).or_else(|| first.and_then(|b| self.display.body(b)).map(|b| b.color)).unwrap_or([0.7, 0.7, 0.7, 1.0]);
                (c, props.and_then(|p| p.tessellation).unwrap_or(TessQuality::Auto))
            }
            (EditTarget::Faces(_, Some(i)) | EditTarget::Feature(_, Some(i)), Some(s)) => (s.appearances.get(*i).map(|a| a.color).unwrap_or([0.8, 0.3, 0.2, 1.0]), TessQuality::Auto),
            // A feature's own appearance, else a sketch's #999 and a new face
            // appearance's black (live request 1663: Sketch 1 999999, Extrude 1 000000).
            (EditTarget::Feature(f, None), Some(s)) => {
                let target = AppearanceTarget::Feature(*f);
                (feature_color(s, *f, s.appearances.iter().find(|a| a.target == target).map(|a| a.color)), TessQuality::Auto)
            }
            // Several at once start new (live ev1212-fl-menu-two-rows-add-appearance-escape: 000000).
            (EditTarget::Features(fs), Some(s)) if !fs.is_empty() => {
                let first = fs.iter().find(|f| s.feature(**f).is_some_and(|x| x.type_id != "sketch")).unwrap_or(&fs[0]);
                (feature_color(s, *first, None), TessQuality::Auto)
            }
            // The cell's color, else the part's current one.
            (EditTarget::ConfiguredCell(b, row), Some(s)) => {
                let cell = noshape_model::configured_properties::table(s, b).and_then(|t| t.rows.get(*row)).and_then(|r| r.values.get("Appearance")).and_then(|v| noshape_model::regen::cell_color(v));
                (cell.or_else(|| self.display.body(b).map(|d| d.color)).unwrap_or([0.7, 0.7, 0.7, 1.0]), TessQuality::Auto)
            }
            // A new face appearance starts from the first face's colour: its appearance's (live hm1231-appred2 s35: C00000),
            // else its part's (live appearance-face-row-remove: R 157); on no face, black (live appearance-1123
            // q1-panel-add-face-appearance-click: 000000).
            (EditTarget::Faces(faces, None), s) => {
                let first = faces.iter().find_map(|r| self.display.bodies.iter().find(|b| b.face_refs.contains(r)).map(|b| (r, b)));
                let own = first.and_then(|(r, _)| self.appearance_index_of(r, cx)).and_then(|i| s.as_ref()?.appearances.get(i)).map(|a| a.color);
                (own.or_else(|| first.map(|(_, b)| b.color)).unwrap_or([0.0, 0.0, 0.0, 1.0]), TessQuality::Auto)
            }
            _ => ([0.831, 0.44, 0.007, 1.0], TessQuality::Auto),
        };
        let color = part_color(own);
        let rgb = [lin_to_srgb(color[0]), lin_to_srgb(color[1]), lin_to_srgb(color[2])];
        let transparency = 1.0 - color[3].clamp(0.0, 1.0);
        // A click in #, R, G, B or A puts the caret there (live appearance-face-row-remove, appearance-part-opacity-half:
        // no select-all).
        let hex = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).default_value(hex_field(rgb)));
        let channels = [0, 1, 2].map(|i| cx.new(|cx| InputState::new(window, cx).select_on_focus(false).default_value(rgb[i].to_string())));
        let alpha = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).default_value(noshape_units::to_fixed(f64::from(1.0 - transparency), 2)));
        // Live (behaviours "Appearance editor R / G / B / A / hex"): keystroke-filtered colour fields, rewritten as
        // typed (the filter below), not expression fields.
        let mut subs = vec![cx.subscribe_in(&hex, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if !matches!(ev, InputEvent::Change | InputEvent::PressEnter { .. }) {
                return;
            }
            let text = this.refilter_colour(st, hex_input, hex_allowed, window, cx);
            let Some(rgb) = parse_hex(&text).filter(|_| text.len() == 6) else {
                // An incomplete colour: Enter does nothing, the editor stays (live mistake-appearance-hex-invalid).
                return;
            };
            this.set_edit_color_from(rgb, Some(ColorField::Hex), window, cx);
            this.appearance_enter(ev, cx);
        })];
        for (i, ch) in channels.iter().enumerate() {
            subs.push(cx.subscribe_in(ch, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
                // Left empty, it shows its value again (live: emptied, then Tab).
                if let InputEvent::Blur = ev
                    && st.read(cx).value().is_empty()
                    && let Some(e) = &this.ui.appearance_edit
                {
                    let v = e.rgb[i].to_string();
                    this.put_colour_field(st, v, window, cx);
                    return;
                }
                if !matches!(ev, InputEvent::Change | InputEvent::PressEnter { .. }) {
                    return;
                }
                let text = this.refilter_colour(st, channel_input, channel_allowed, window, cx);
                if let Ok(v) = text.parse::<u8>()
                    && let Some(mut rgb) = this.ui.appearance_edit.as_ref().map(|e| e.rgb)
                {
                    rgb[i] = v;
                    this.set_edit_color_from(rgb, Some(ColorField::Channel(i)), window, cx);
                }
                this.appearance_enter(ev, cx);
            }));
        }
        subs.push(cx.subscribe_in(&alpha, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if let InputEvent::Blur = ev
                && st.read(cx).value().is_empty()
                && let Some(e) = &this.ui.appearance_edit
            {
                let v = noshape_units::to_fixed(f64::from(1.0 - e.transparency), 2);
                this.put_colour_field(st, v, window, cx);
                return;
            }
            if !matches!(ev, InputEvent::Change | InputEvent::PressEnter { .. }) {
                return;
            }
            let text = this.refilter_colour(st, alpha_input, alpha_allowed, window, cx);
            if let Ok(v) = text.parse::<f32>()
                && let Some(e) = &mut this.ui.appearance_edit
            {
                e.transparency = 1.0 - v.clamp(0.0, 1.0);
                this.apply_appearance(false, cx);
            }
            this.appearance_enter(ev, cx);
        }));
        // Live (ui-parity face-menu-add-appearance-to-face, feature-menu-add-appearance, sketch-row-menu-edit-appearance):
        // what the editor colours is selected while it is open.
        match &target {
            // A feature among them selects its row (live ap467-feature-edit s23: Face appearance 1 of Extrude 2).
            EditTarget::Faces(faces, _) => {
                self.ui.feature_pick_at = faces.iter().position(|r| matches!(r, Reference::Feature(_))).unwrap_or(0);
                let (features, faces): (Vec<_>, Vec<_>) = faces.iter().cloned().partition(|r| matches!(r, Reference::Feature(_)));
                self.selection = faces;
                self.selected_features = features.into_iter().filter_map(|r| if let Reference::Feature(f) = r { Some(f) } else { None }).collect();
            }
            EditTarget::Feature(f, _) => {
                self.selection.clear();
                self.selected_features = vec![*f];
            }
            EditTarget::Features(fs) => {
                self.selection.clear();
                self.selected_features = fs.clone();
            }
            // A part's (live face-menu-rows-fit-appearance-whereused-copy s8: Part 1 from its face's menu).
            EditTarget::Parts(bodies) if !bodies.is_empty() => {
                self.selection = bodies.iter().cloned().map(Reference::Body).collect();
                self.selected_features.clear();
            }
            _ => {}
        }
        // Live 173: the hex field has the focus, its text selected; faces and a feature's face appearance leave it
        // on the body, in their "Faces or features" field (request 1663, ui-parity face-menu-add-appearance-to-face), as
        // do two features from the list (live ev1212-fl-menu-two-rows-add-appearance-escape s9).
        let solid_feature = |f: &FeatureId| studio.as_ref().and_then(|s| s.feature(*f)).is_some_and(|x| x.type_id != "sketch");
        if matches!(&target, EditTarget::Faces(..)) || matches!(&target, EditTarget::Feature(f, _) if solid_feature(f)) || matches!(&target, EditTarget::Features(fs) if fs.iter().any(solid_feature)) {
            window.focus(&self.focus, cx);
        } else {
            hex.update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        }
        let adds = matches!(target, EditTarget::Faces(_, None));
        let shown = self.display.bodies.iter().map(|b| (b.id.clone(), b.color)).collect();
        let typed = [&hex, &channels[0], &channels[1], &channels[2], &alpha].map(|st| (st.entity_id(), st.read(cx).value().to_string())).into_iter().collect();
        self.ui.appearance_edit = Some(AppearanceEdit { initial_target: target.clone(), target, rgb, transparency, tessellation: tess, mixer: false, mix: crate::color_mixer::MixerState::from_rgb(rgb), alpha_drag: false, own, initial: (rgb, transparency, tess), before: None, applied: (rgb, transparency, tess), shown, select_focus: cx.focus_handle(), adds, faces_left: None, hex, channels, alpha, typed, _subs: subs });
        // Its parts outlined at once, untinted (live tools-1119 a1-appearance).
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Enter in a field accepts and closes the editor, as ✓ (live behaviours "Appearance editor R / G / B / A / hex").
    fn appearance_enter(&mut self, ev: &InputEvent, cx: &mut Context<Self>) {
        let InputEvent::PressEnter { .. } = ev else { return };
        let Some(e) = &self.ui.appearance_edit else { return };
        if e.acceptable() {
            self.accept_appearance(cx);
        } else {
            self.cancel_appearance(cx);
        }
    }

    /// Tab / Shift+Tab: the next or previous field, A → # → R → G → B (live), its text selected; Tab from B goes on to
    /// Tessellation quality's select, which holds no text (live appearance-part-rgb-escape).
    fn appearance_tab(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(e) = &self.ui.appearance_edit else { return };
        let fields = [e.alpha.clone(), e.hex.clone(), e.channels[0].clone(), e.channels[1].clone(), e.channels[2].clone()];
        let on_select = e.select_focus.is_focused(window);
        let at = fields.iter().position(|f| f.read(cx).focus_handle(cx).is_focused(window)).unwrap_or(if on_select { fields.len() } else { 0 });
        if step > 0 && at + 1 == fields.len() && matches!(e.target, EditTarget::Parts(_)) {
            window.focus(&e.select_focus, cx);
            cx.notify();
            return;
        }
        let next = &fields[(at as isize + step).rem_euclid(fields.len() as isize) as usize];
        next.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        cx.notify();
    }

    pub(super) fn set_edit_color(&mut self, rgb: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        self.set_edit_color_from(rgb, None, window, cx);
    }

    /// The editor's colour, from a swatch or the mixer (`from` None) or one
    /// of its fields, which keeps its own text.
    fn set_edit_color_from(&mut self, rgb: [u8; 3], from: Option<ColorField>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(e) = &mut self.ui.appearance_edit else { return };
        e.rgb = rgb;
        if from.is_some() {
            let used = e.mix.hue_used;
            e.mix = crate::color_mixer::MixerState::from_rgb(rgb);
            e.mix.hue_used = used;
        }
        let (hex, channels) = (e.hex.clone(), e.channels.clone());
        if from != Some(ColorField::Hex) {
            self.put_colour_field(&hex, hex_field(rgb), window, cx);
        }
        for (i, ch) in channels.iter().enumerate() {
            if from != Some(ColorField::Channel(i)) {
                self.put_colour_field(ch, rgb[i].to_string(), window, cx);
            }
        }
        self.apply_appearance(false, cx);
    }

    /// The A slider and field (`alpha` 0–1).
    pub(super) fn set_edit_alpha(&mut self, alpha: f32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(e) = &mut self.ui.appearance_edit else { return };
        e.transparency = 1.0 - alpha.clamp(0.0, 1.0);
        let field = e.alpha.clone();
        self.put_colour_field(&field, noshape_units::to_fixed(f64::from(alpha), 2), window, cx);
        self.apply_appearance(false, cx);
    }

    /// Set a colour field's text from the editor (no keystroke), remembered as the text a refused key leaves.
    fn put_colour_field(&mut self, st: &Entity<InputState>, value: String, window: &mut Window, cx: &mut Context<Self>) {
        st.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
        if let Some(e) = &mut self.ui.appearance_edit {
            e.typed.insert(st.entity_id(), value);
        }
    }

    /// A colour field's text after a keystroke (live: keystroke-filtered, not an expression field): a key it refuses
    /// changes nothing, the text before it staying with its selection (fa143-r-abc s8: "abc" over a selected 157
    /// leaves 157 selected; fa143-hex-invalid: "GGGGGG" leaves 9DCFED); a paste keeps the characters it takes.
    fn refilter_colour(&mut self, st: &Entity<InputState>, filter: fn(&str) -> String, allowed: fn(char) -> bool, window: &mut Window, cx: &mut Context<Self>) -> String {
        let text = st.read(cx).value().to_string();
        let before = self.ui.appearance_edit.as_ref().and_then(|e| e.typed.get(&st.entity_id()).cloned());
        if let Some(before) = before.filter(|_| !text.chars().all(allowed)) {
            let (b, t): (Vec<char>, Vec<char>) = (before.chars().collect(), text.chars().collect());
            let head = b.iter().zip(&t).take_while(|(x, y)| x == y).count();
            let tail = b[head..].iter().rev().zip(t[head..].iter().rev()).take_while(|(x, y)| x == y).count();
            let put: String = t[head..t.len() - tail].iter().copied().filter(|c| allowed(*c)).collect();
            let at = |n: usize| b[..n].iter().map(|c| c.len_utf8()).sum::<usize>();
            let (start, end) = (at(head), at(b.len() - tail));
            let (value, sel) = if put.is_empty() {
                (before.clone(), start..end)
            } else {
                (format!("{}{put}{}", &before[..start], &before[end..]), start + put.len()..start + put.len())
            };
            st.update(cx, |s, cx| {
                s.set_value(value, window, cx);
                s.set_selected_range(sel, cx);
            });
            if put.is_empty() {
                return before;
            }
        }
        let text = st.read(cx).value().to_string();
        let kept = filter(&text);
        if kept != text {
            st.update(cx, |s, cx| s.set_value(kept.clone(), window, cx));
        }
        if let Some(e) = &mut self.ui.appearance_edit {
            e.typed.insert(st.entity_id(), kept.clone());
        }
        kept
    }

    /// Apply the editor (✓).
    /// The editor closed (✓, ✕ or Esc): what its faces or features field selected goes with it (live ui-parity
    /// face-menu-add-appearance-to-face, appearance-face-row-remove); a part's too (appearance-editor-hex, live
    /// tools-1119 a3-cancelled).
    pub(super) fn appearance_closed(&mut self, target: &EditTarget, cx: &mut Context<Self>) {
        if matches!(target, EditTarget::Faces(..) | EditTarget::Feature(..) | EditTarget::Features(_) | EditTarget::Parts(_)) {
            self.selection.clear();
            self.selected_features.clear();
            self.refresh_scene(false, cx);
        }
    }

    /// ✓: what the editor put in is one undo step ("Edit appearance"); a new face appearance is added even unchanged.
    pub(super) fn accept_appearance(&mut self, cx: &mut Context<Self>) {
        self.apply_appearance(true, cx);
        let Some(e) = self.ui.appearance_edit.take() else { return };
        self.appearance_closed(&e.target, cx);
        if let EditTarget::ConfiguredCell(part, row) = &e.target {
            let [r, g, b, a] = e.color();
            let value = noshape_model::configured_properties::color_text([r, g, b].map(lin_to_srgb), a);
            let (part, row) = (part.clone(), *row);
            self.edit_config("Edit configured properties", cx, |ps| noshape_model::configured_properties::set_cell(ps, &part, row, "Appearance", &value));
            self.config_dirty(cx);
            return;
        }
        self.doc.update(cx, |doc, cx| doc.flush_pending(cx));
        cx.notify();
    }

    /// ✕ or Esc: the appearances as they were before the editor opened; a session that changed nothing leaves no undo
    /// step.
    pub(super) fn cancel_appearance(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.ui.appearance_edit.take() else { return };
        self.appearance_closed(&e.target, cx);
        if let Some((appearances, parts)) = e.before {
            self.doc.update(cx, |doc, cx| {
                doc.edit_tab_deferred(self.tab, "Edit appearance", cx, |c| {
                    if let noshape_model::document::TabContent::PartStudio(ps) = c {
                        ps.appearances = appearances;
                        ps.part_properties = parts;
                    }
                });
                doc.flush_pending(cx);
            });
        }
        cx.notify();
    }

    /// Live commits the editor as you type: its values go into the document at once (Undo turns on), joined into one
    /// pending edit until ✓ (`force`: put them in even unchanged). A configured property's cell waits for ✓.
    fn apply_appearance(&mut self, force: bool, cx: &mut Context<Self>) {
        cx.notify();
        let Some(e) = &mut self.ui.appearance_edit else { return };
        let now = (e.rgb, e.transparency, e.tessellation);
        let new_faces = matches!(e.target, EditTarget::Faces(_, None));
        if matches!(e.target, EditTarget::ConfiguredCell(..)) || (now == e.applied && !(force && new_faces)) {
            return;
        }
        e.applied = now;
        let color = e.color();
        let (target, tess, first) = (e.target.clone(), e.tessellation, e.before.is_none());
        // A part's popup (no ✓) is a preview until Enter or a click away commits it: Undo stays off meanwhile (live
        // ui-parity appearance-editor-hex); the face and feature dialogs' changes count at once (appearance-face-row-remove).
        let preview = matches!(target, EditTarget::Parts(_));
        let tab = self.tab;
        let pieces = &self.display.pieces;
        let applied = self.doc.update(cx, |doc, cx| {
            let edit = |c: &mut noshape_model::document::TabContent| {
                let noshape_model::document::TabContent::PartStudio(ps) = c else { return None };
                let before = first.then(|| (ps.appearances.clone(), ps.part_properties.clone()));
                let added = match &target {
                    EditTarget::Parts(bodies) => {
                        for b in bodies {
                            ps.keep_pieces_look(b, pieces);
                            let p = ps.part_properties.entry(b.clone()).or_default();
                            p.appearance = Some(Appearance { color });
                            p.tessellation = (tess != TessQuality::Auto).then_some(tess);
                        }
                        None
                    }
                    EditTarget::Faces(faces, index) => {
                        noshape_ops::appearance::set_face_appearance(ps, *index, AppearanceTarget::Faces(faces.clone()), color);
                        index.is_none().then(|| ps.appearances.len() - 1)
                    }
                    EditTarget::ConfiguredCell(..) => None,
                    EditTarget::Feature(f, index) => {
                        let target = AppearanceTarget::Feature(*f);
                        let index = index.or_else(|| ps.appearances.iter().position(|x| x.target == target));
                        noshape_ops::appearance::set_face_appearance(ps, index, target, color);
                        None
                    }
                    EditTarget::Features(fs) => {
                        for f in fs {
                            let target = AppearanceTarget::Feature(*f);
                            let index = ps.appearances.iter().position(|x| x.target == target);
                            noshape_ops::appearance::set_face_appearance(ps, index, target, color);
                        }
                        None
                    }
                };
                Some((before, added))
            };
            if preview { doc.edit_tab_preview(tab, "Edit appearance", cx, edit) } else { doc.edit_tab_deferred(tab, "Edit appearance", cx, edit) }
        });
        let Some(Some((before, added))) = applied else { return };
        // The parts in their new colour on the next frame, not after the regeneration (live tools-1119 a2-red: 38 ms),
        // which then draws the same.
        if let EditTarget::Parts(bodies) = &target {
            let display = std::sync::Arc::make_mut(&mut self.display);
            for b in display.bodies.iter_mut().filter(|b| bodies.contains(&b.id)) {
                b.color = color;
            }
            self.rebuild_scene(cx);
        }
        let Some(e) = &mut self.ui.appearance_edit else { return };
        if before.is_some() {
            e.before = before;
        }
        // A new face appearance is that row from now on.
        if let (Some(i), EditTarget::Faces(_, index)) = (added, &mut e.target) {
            *index = Some(i);
        }
    }

    /// The row's Suppress / Unsuppress: its faces show their part's colour meanwhile (live 2292).
    fn suppress_appearance(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, if on { noshape_ops::appearance::SUPPRESS_APPEARANCE } else { noshape_ops::appearance::UNSUPPRESS_APPEARANCE }, cx, |ps| {
                if let Some(a) = ps.appearances.get_mut(index) {
                    a.suppressed = on;
                }
            });
        });
    }

    fn remove_appearance(&mut self, index: usize, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, "Remove appearance", cx, |ps| {
                if index < ps.appearances.len() {
                    ps.appearances.remove(index);
                }
            });
        });
    }

    /// Appearances › Configure appearance: the Configuration panel's
    /// Configured properties for the part, with an Appearance column (live
    /// 1717; no dialog).
    fn configure_appearance(&mut self, b: BodyId, cx: &mut Context<Self>) {
        let has = self.studio(cx).and_then(|s| noshape_model::configured_properties::table(s, &b)).is_some_and(|t| t.columns().contains(&"Appearance"));
        if !has {
            let active = self.config_values.clone();
            let name = self.display.body(&b).map(|x| x.name.clone()).unwrap_or_default();
            self.edit_config("Add configured property", cx, |ps| noshape_model::configured_properties::configure_property(ps, &b, "Appearance", &active, &name));
            self.config_dirty(cx);
        }
        self.ui.cp_part = Some(b);
        self.ui.cfg_properties_tab = true;
        self.right_panel = Some(super::config_panel::RightPanel::Configurations);
        cx.notify();
    }


    /// Faces of the selection (for "Add appearance").
    /// The face dialog's "Faces or features" field is active: faces clicked in the graphics go in and out of it (live
    /// fa113-face-toggled s8: the one face clicked off, ✓ off, Undo on).
    pub(super) fn appearance_takes_picks(&mut self, cx: &mut Context<Self>) {
        let sel = self.appearance_picks();
        let Some(EditTarget::Faces(f, _)) = self.ui.appearance_edit.as_mut().map(|e| &mut e.target) else { return };
        if *f != sel {
            *f = sel;
            cx.notify();
        }
    }

    /// A Union or Intersect Boolean owns no faces of its own in live: its row offers no appearance; a Subtract's does
    /// (live ev1212-bool-{union,intersect,subtract}-then-delete/suppress-boolean-undo-redo).
    pub(super) fn makes_own_faces(&self, f: &noshape_model::partstudio::Feature) -> bool {
        self.row_ctx.makes_faces.contains(&f.id) && (f.type_id != "booleanBodies" || f.params.enum_("operationType") == "SUBTRACTION")
    }

    /// A selection's appearance rows (label, what they edit, a sketch's swatch): its sketches first, then its faces and
    /// the features that make faces, counted together (live2 hm1228-appsel, -appsel3: two extrudes, the sketch between
    /// them and a face give "Edit sketch appearance…" and "Add appearance to 3 selections…", on a row and on the face).
    pub(super) fn selection_appearance_rows(&self, sketches: &[FeatureId], makers: &[FeatureId], faces: &[Reference], cx: &App) -> Vec<(String, EditTarget, Option<Hsla>)> {
        let mut rows = Vec::new();
        match sketches {
            [] => {}
            [one] => rows.push(("Edit sketch appearance…".to_string(), EditTarget::Feature(*one, None), Some(self.sketch_swatch(*one, cx)))),
            all => rows.push((format!("Edit appearance of {} sketches…", all.len()), EditTarget::Features(all.to_vec()), None)),
        }
        let of_faces = || EditTarget::Faces(faces.to_vec(), None);
        match (makers, faces) {
            ([], []) => {}
            // A row to edit each appearance the faces show, and one to add a new one unless all show the same (live
            // fa113-reopen-menus s18; hm1231-appred2 s32, s61; hm1231-appred4).
            ([], _) => {
                let own = self.face_appearances_on(faces, cx);
                let all_in_one = own.len() == 1 && faces.iter().all(|f| self.face_appearance_of(f, cx).is_some());
                rows.extend(own.into_iter().map(|own| ("Edit face appearance…".to_string(), own, None)));
                if !all_in_one {
                    let to = if faces.len() == 1 { "face".to_string() } else { format!("{} faces", faces.len()) };
                    rows.push((format!("Add appearance to {to}…"), of_faces(), None));
                }
            }
            ([one], []) => rows.push(("Add appearance to feature…".to_string(), EditTarget::Feature(*one, None), None)),
            (_, []) => rows.push((format!("Add appearance to {} features…", makers.len()), EditTarget::Features(makers.to_vec()), None)),
            _ => {
                rows.extend(self.face_appearances_on(faces, cx).into_iter().map(|own| ("Edit selection appearance…".to_string(), own, None)));
                let both: Vec<Reference> = faces.iter().cloned().chain(makers.iter().map(|f| Reference::Feature(*f))).collect();
                rows.push((format!("Add appearance to {} selections…", both.len()), EditTarget::Faces(both, None), None));
            }
        }
        rows
    }

    pub(super) fn selected_faces(&self) -> Vec<Reference> {
        self.selection.iter().filter(|r| matches!(r, Reference::Face(_))).cloned().collect()
    }

    /// What the "Faces or features" field holds: the selected faces and features (live ap467-feature-colour s6: a
    /// feature clicked in the list goes in after the face).
    fn appearance_picks(&self) -> Vec<Reference> {
        let mut out: Vec<Reference> = self.selection.iter().filter(|r| matches!(r, Reference::Face(_) | Reference::Feature(_))).cloned().collect();
        for f in &self.selected_features {
            if !out.contains(&Reference::Feature(*f)) {
                out.push(Reference::Feature(*f));
            }
        }
        out
    }

    /// The floating Appearance editor (live dom/dialog-appearance-editor.txt,
    /// part-studio/173–174): 220 x 400; header (title, ✓ ✕); tabs Palette |
    /// Mixer; the swatches or the mixer (162 px); the current colour, the A
    /// slider and field; # R G B; Custom colors; Tessellation quality; ?.
    /// The appearance editor's title and its "Faces or features" text. Live
    /// 175 / request 1663: a face appearance, or a feature's (not a
    /// sketch's), is titled "Face appearance N" and starts with that field
    /// (the faces, or the feature's name); a part's or sketch's "Appearance".
    pub(super) fn appearance_heading(&self, target: &EditTarget, cx: &App) -> (SharedString, Option<String>) {
        let studio = self.studio(cx);
        let is_sketch = |f: FeatureId| studio.and_then(|s| s.feature(f)).is_some_and(|x| x.type_id == "sketch");
        let faces = match target {
            EditTarget::Faces(f, _) => Some(format!("{} face{}", f.len(), if f.len() == 1 { "" } else { "s" })),
            EditTarget::Feature(f, _) if !is_sketch(*f) => studio.and_then(|s| s.feature(*f)).map(|x| x.name.clone()),
            _ => None,
        };
        let title: SharedString = match (target, &faces, studio) {
            (EditTarget::Faces(_, index) | EditTarget::Feature(_, index), Some(_), Some(s)) => {
                let face_like = |a: &FaceAppearance| match a.target {
                    AppearanceTarget::Faces(_) => true,
                    AppearanceTarget::Feature(f) => !is_sketch(f),
                };
                let own = match target {
                    EditTarget::Feature(f, None) => s.appearances.iter().position(|a| a.target == AppearanceTarget::Feature(*f)),
                    _ => *index,
                };
                let before = own.map_or(s.appearances.len(), |i| i.min(s.appearances.len()));
                format!("Face appearance {}", s.appearances[..before].iter().filter(|a| face_like(a)).count() + 1).into()
            }
            _ => "Appearance".into(),
        };
        (title, faces)
    }

    /// The open appearance editor as live's recorder reads it (ui-parity face-menu-add-appearance-to-face,
    /// sketch-row-menu-edit-appearance): a feature-style dialog titled as drawn, with its "Faces or features" field
    /// (a face appearance, a feature's) or none (a part's, a sketch's); ✓ is enabled for a new face appearance or
    /// once something changed.
    pub(super) fn appearance_dialog_state(&self, cx: &App) -> Option<serde_json::Value> {
        let e = self.ui.appearance_edit.as_ref()?;
        let (title, faces) = self.appearance_heading(&e.target, cx);
        let items: Vec<String> = match &e.target {
            EditTarget::Faces(refs, _) => refs.iter().map(|r| self.labeler(cx)(r)).collect(),
            EditTarget::Feature(f, _) => self.studio(cx).and_then(|s| s.feature(*f)).map(|x| vec![x.name.clone()]).unwrap_or_default(),
            _ => Vec::new(),
        };
        let fields: Vec<serde_json::Value> = faces.map(|_| serde_json::json!({ "label": "Faces or features", "kind": "query", "items": items, "active": true, "state": "ok" })).into_iter().collect();
        let ok = if e.acceptable() { "enabled" } else { "disabled" };
        let feature = serde_json::json!({ "title": title.to_string(), "titleState": "ok", "kind": "feature", "tabs": [], "fields": fields, "error": null, "ok": ok });
        // Live's recorder from 2026-11-27.4 reads the colour editor itself (README "The Appearance editor"); run.py
        // compares the older takes with `feature`.
        let text = |s: &Entity<InputState>| s.read(cx).value().to_string();
        let number = |label: &str, s: &Entity<InputState>| serde_json::json!({ "label": label, "kind": "number", "text": text(s) });
        let mut colour = vec![number("A", &e.alpha), number("#", &e.hex), number("R", &e.channels[0]), number("G", &e.channels[1]), number("B", &e.channels[2])];
        if matches!(e.target, EditTarget::Parts(..)) {
            colour.push(serde_json::json!({ "label": "Tessellation quality", "kind": "select", "value": e.tessellation.label() }));
        }
        let tabs = [("Palette", !e.mixer), ("Mixer", e.mixer)].map(|(label, selected)| serde_json::json!({ "label": label, "selected": selected }));
        Some(serde_json::json!({ "title": "Appearance", "kind": "appearance", "tabs": tabs, "fields": colour, "error": null, "ok": null, "feature": feature }))
    }

    pub(super) fn render_appearance_editor(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let e = self.ui.appearance_edit.as_ref()?;
        let is_part = matches!(e.target, EditTarget::Parts(..));
        let (title, faces) = self.appearance_heading(&e.target, cx);
        // The field's chips (live parts-list-1118 e2: "Face of Extrude 2" with its ×).
        let chips: Vec<(Option<Reference>, String)> = match &e.target {
            EditTarget::Faces(refs, _) => {
                let label = self.labeler(cx);
                refs.iter().map(|r| (Some(r.clone()), label(r))).collect()
            }
            EditTarget::Feature(f, _) => self.studio(cx).and_then(|s| s.feature(*f)).map(|x| vec![(None, x.name.clone())]).unwrap_or_default(),
            _ => Vec::new(),
        };
        let e = self.ui.appearance_edit.as_ref()?;
        let changed = e.acceptable();
        let rgb = e.rgb;
        let alpha = 1.0 - e.transparency;
        let (mixer, mix) = (e.mixer, e.mix);
        let color = |c: [u8; 3], a: f32| gpui_kit::Rgba { r: c[0] as f32 / 255.0, g: c[1] as f32 / 255.0, b: c[2] as f32 / 255.0, a };
        // Live: an 18 px white swatch with a 16 px colour; the current one has a glow and a white ✓.
        let swatch = |hex: u32, cx: &mut Context<Self>| {
            let c = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
            let on = c == rgb;
            let check = on.then(|| crate::ui::glyph("check", 12., noshape_ui::role::text_on_accent()));
            noshape_ui::appearance_swatch(div().id(SharedString::from(format!("ap-sw-{hex:06x}"))), hex, check)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, w, cx| this.set_edit_color(c, w, cx)))
                .into_any_element()
        };
        let own_swatches: Vec<AnyElement> = crate::custom_colors::current().into_iter().enumerate().map(|(i, c)| {
            let check = (c == rgb).then(|| crate::ui::glyph("check", 12., noshape_ui::role::text_on_accent()));
            let hex = u32::from_be_bytes([0, c[0], c[1], c[2]]);
            let view = cx.entity();
            noshape_ui::appearance_swatch(div().id(("ap-own", i)).debug_selector(move || format!("ap-own-{i}")), hex, check)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, w, cx| this.set_edit_color(c, w, cx)))
                .os_context_menu(move |m, _, _| {
                    let item = |label: &str, change: fn(usize, [u8; 3])| {
                        let view = view.clone();
                        crate::os_menu::OsMenuItem::new(label).on_click(move |_, _, cx| {
                            view.update(cx, |this, cx| {
                                let Some(e) = &this.ui.appearance_edit else { return };
                                change(i, e.rgb);
                                cx.notify();
                            })
                        })
                    };
                    m.item(item("Update color", crate::custom_colors::update)).item(item("Delete", |i, _| crate::custom_colors::remove(i)))
                })
                .into_any_element()
        }).collect();
        let add_own = noshape_ui::answering(noshape_ui::appearance_add().id("ap-own-add"), false).debug_selector(|| "ap-own-add".into()).cursor_pointer().child(crate::ui::written_sign("+", noshape_ui::appearance_add_ink())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            let Some(e) = &this.ui.appearance_edit else { return };
            crate::custom_colors::add(e.rgb);
            cx.notify();
        }));
        let grid = |colors: &[u32], cols: usize, cx: &mut Context<Self>| {
            let mut col = v_flex();
            for row in colors.chunks(cols) {
                col = col.child(h_flex().children(row.iter().map(|h| swatch(*h, cx))));
            }
            col
        };
        let tab = |id: &'static str, label: &'static str, on: bool, to_mixer: bool, w: f32, cx: &mut Context<Self>| {
            noshape_ui::appearance_tab(crate::ui_script::mark(div().id(id), move || format!("tab:{label}")).debug_selector(move || id.into()), on, w, label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(e) = &mut this.ui.appearance_edit {
                        e.mixer = to_mixer;
                        e.faces_left = Some(FacesLeft::Tab);
                    }
                    cx.notify();
                }))
        };
        let body: AnyElement = if mixer {
            let (side, strip) = noshape_ui::MIXER;
            div()
                .h(noshape_ui::text_line(noshape_ui::swatch_room(162., 8)))
                .w(noshape_ui::text_width(noshape_ui::swatch_room(218., 11)))
                .p(noshape_ui::spaced(5.))
                .rounded(noshape_ui::corner(5.))
                .bg(noshape_ui::appearance_frame())
                .child(crate::color_mixer::mixer(&mix, (noshape_ui::swatch_room(side, 8), noshape_ui::swatch_room(strip, 3)), |v: &mut Self| v.ui.appearance_edit.as_mut().map(|e| &mut e.mix), |v: &mut Self, c, w, cx| v.set_edit_color(c, w, cx), cx))
                .into_any_element()
        } else {
            v_flex()
                .h(noshape_ui::text_line(noshape_ui::swatch_room(162., 8)))
                .child(h_flex().h(noshape_ui::md(27.)).child(h_flex().w(px(noshape_ui::swatch_room(noshape_ui::padded_side(64., 66.), 3))).pt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(5.)).children(PALETTE_TOP_A.iter().map(|h| swatch(*h, cx)))).child(h_flex().pt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(5.)).children(PALETTE_TOP_B.iter().map(|h| swatch(*h, cx)))))
                .child(h_flex().items_start().child(div().w(px(noshape_ui::swatch_room(noshape_ui::padded_side(65., 66.), 3))).pt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(5.)).child(grid(&PALETTE_GREYS, 3, cx))).child(div().pt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(5.)).child(grid(&PALETTE_GRID, 8, cx))))
                .into_any_element()
        };
        // Live: a 12 px `#666` label 5 px in, a 13 px black value over a
        // 1 px `#d7d7d7` rule (`#1651b0` while focused).
        let field = |label: &'static str, input: &Entity<InputState>, w: f32, focused: bool| {
            // The input itself is the field (live's runner clicks its middle: appearance-face-row-remove).
            let typed = div()
                .map(|d| crate::ui_script::mark(d, move || format!("field:{label}")))
                .w(px(w))
                .map(|d| noshape_ui::appearance_field(d, focused))
                .child(noshape_ui::appearance_input(Input::new(input).appearance(false)));
            // Live: the label box is 12 px (its 5 px padding overlaps the text).
            noshape_ui::appearance_named(h_flex().h(noshape_ui::md(27.)).pr(noshape_ui::appearance_field_gap()), label, typed)
        };
        let (hex, ch, a_in) = (e.hex.clone(), e.channels.clone(), e.alpha.clone());
        let on = |st: &Entity<InputState>| st.read(cx).focus_handle(cx).is_focused(window);
        let (f_hex, f_ch, f_a) = (on(&hex), [on(&ch[0]), on(&ch[1]), on(&ch[2])], on(&a_in));
        // The A slider (live noUiSlider, 84 x 10, "Change part transparency"):
        // a 2 px line, an 11 px knob; only a press on it drags it.
        let track: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let (t1, t2, t3) = (track.clone(), track.clone(), track);
        let frac = |x: Pixels, b: Bounds<Pixels>| (f32::from(x - b.left()) / f32::from(b.size.width).max(1.)).clamp(0., 1.);
        let slider = div()
            .id("ap-alpha")
            .group("ap-alpha")
            .relative()
            .ml(noshape_ui::spaced(7.))
            .w(noshape_ui::text_width(84.))
            .h(noshape_ui::xs(20.))
            .cursor_pointer()
            .tooltip(crate::ui::tooltip("Change part transparency"))
            .child(canvas(move |b, _, _| t1.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .child(noshape_ui::appearance_track("ap-alpha", div().absolute().left_0().right_0().top(noshape_ui::spaced(9.))))
            .child(
                noshape_ui::appearance_knob("ap-alpha", div().absolute().top(noshape_ui::spaced(5.)).left(relative(alpha)).ml(noshape_ui::spaced(-6.))),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, w, cx| {
                if let Some(e) = &mut this.ui.appearance_edit {
                    e.alpha_drag = true;
                }
                this.set_edit_alpha(frac(ev.position.x, t2.get()), w, cx);
            }))
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, w, cx| {
                let dragging = this.ui.appearance_edit.as_ref().is_some_and(|e| e.alpha_drag);
                if ev.pressed_button != Some(MouseButton::Left) {
                    if let Some(e) = &mut this.ui.appearance_edit {
                        e.alpha_drag = false;
                    }
                } else if dragging {
                    this.set_edit_alpha(frac(ev.position.x, t3.get()), w, cx);
                }
            }));
        let tess = e.tessellation;
        let select_focus = e.select_focus.clone();
        let view = cx.entity();
        let tess_select = crate::os_ui::select_field("ap-tess", TessQuality::ALL.iter().map(|q| q.label().to_string()).collect(), TessQuality::ALL.iter().position(|q| *q == tess).unwrap_or(0), move |i, _, cx| {
            view.update(cx, |this, cx| {
                if let Some(e) = &mut this.ui.appearance_edit {
                    e.tessellation = TessQuality::ALL[i];
                }
                this.apply_appearance(false, cx);
            })
        })
        .track_focus(&select_focus)
        .h(noshape_ui::md(26.))
        .w(noshape_ui::text_width(97.))
        .pl(noshape_ui::field_side(6.))
        .map(noshape_ui::appearance_choice)
        .text_size(noshape_ui::text_step(14.))
        // Live's runner names it by its label (app44-appearance s17).
        .map(|d| crate::ui_script::mark(d, || "dropdown:Tessellation quality".into()));
        let parts = match &e.target {
            EditTarget::Parts(b) => b.len(),
            _ => 0,
        };
        let tess_note = format!("{parts} {} part{}", tess.label().to_lowercase().replace("auto", "fine"), if parts == 1 { "" } else { "s" });
        Some(
            v_flex()
                .id("appearance-editor")
                .debug_selector(|| "appearance-editor".into())
                // Esc in its fields cancels it (actions.rs).
                .key_context("AppearanceEditor")
                .on_action(cx.listener(|this, _: &AppearanceNextField, window, cx| this.appearance_tab(1, window, cx)))
                .on_action(cx.listener(|this, _: &AppearancePrevField, window, cx| this.appearance_tab(-1, window, cx)))
                .occlude()
                .child(crate::ui::panel_probe("ps-appearance"))
                .absolute()
                // Live: beside an open right panel at the top (part-studio/173),
                // else at the graphics area's bottom left like Material
                // (dom/cursor-rows.json: from the part menu, x 241 y 647).
                // A face or feature appearance is a feature-style dialog in the feature dialogs' place, 401 px tall (live
                // parts-list-1118 e2: 220 x 401 at (246, 79)).
                // (Live appearance-1123 q1: (972, 79) beside the panel, (241, 560) from the list: 5 px over the list's
                // edge, 2 px up from the bottom.)
                .map(|d| match (self.right_panel.is_some(), faces.is_some()) {
                    (true, _) => d.top(noshape_ui::spaced(3.)).right(noshape_ui::spaced(9.)),
                    (false, true) => {
                        let at = super::behaviors::feature_dialog_pos();
                        d.left(at.x).top(at.y)
                    }
                    (false, false) => noshape_ui::appearance_place(d),
                })
                .map(|d| noshape_ui::padded(d, noshape_ui::swatch_room(220., 11), 5.))
                .map(|d| noshape_ui::appearance_tall(d, if faces.is_some() { 372. } else { 371. }))
                .bg(noshape_ui::appearance_ground())
                .map(noshape_ui::form_edge)
                .map(noshape_ui::appearance_fit)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::padded_header(noshape_ui::form_header(), 5.)
                        .child(crate::ui::panel_title("ps-appearance", noshape_ui::form_title(div()).child(title)))
                        .child(div().id("ap-ok").map(|d| noshape_ui::accept_box(d, !changed, false)).cursor(CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if changed {
                                this.accept_appearance(cx);
                            }
                        })))
                        .child(
                            div()
                                .id("ap-cancel")
                                .map(|d| noshape_ui::cancel_box(d, false))
                                .cursor(CursorStyle::Arrow)
                                .child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_appearance(cx))),
                        ),
                )
                .when(faces.is_some(), |d| {
                    // A click takes the selected faces.
                    let take = cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(e) = &mut this.ui.appearance_edit {
                            e.faces_left = None;
                        }
                        let sel = this.appearance_picks();
                        if let Some(EditTarget::Faces(f, _)) = this.ui.appearance_edit.as_mut().map(|e| &mut e.target)
                            && !sel.is_empty()
                        {
                            *f = sel;
                        }
                        cx.notify();
                    });
                    let rows: Vec<AnyElement> = chips
                        .into_iter()
                        .enumerate()
                        .map(|(i, (r, text))| {
                            let cross = div().id(("ap-chip-x", i));
                            let (row, cross) = if noshape_ui::floating() {
                                (crate::os_ui::query_row(("ap-chip", i), text), crate::os_ui::query_x(cross))
                            } else {
                                let row = h_flex()
                                    .id(("ap-chip", i))
                                    .h(noshape_ui::text_line(18.))
                                    .text_size(noshape_ui::text_step(13.33))
                                    .text_color(noshape_ui::appearance_pick().0)
                                    .child(div().flex_1().min_w_0().truncate().child(crate::ui::user_text(text)));
                                (row, cross.px(noshape_ui::spaced(3.)).text_color(noshape_ui::appearance_pick().1).child("×"))
                            };
                            row.when_some(r, |d, r| {
                                d.child(cross.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(EditTarget::Faces(f, _)) = this.ui.appearance_edit.as_mut().map(|e| &mut e.target) {
                                        f.retain(|x| *x != r);
                                    }
                                    this.apply_appearance(false, cx);
                                    cx.notify();
                                })))
                            })
                            .into_any_element()
                        })
                        .collect();
                    let field = if noshape_ui::floating() {
                        crate::os_ui::query_box("ap-faces", "Faces or features", true, rows)
                    } else {
                        v_flex()
                            .id("ap-faces")
                            .min_h(noshape_ui::md(26.))
                            .px(noshape_ui::spaced(6.))
                            .pb(noshape_ui::spaced(4.))
                            .rounded(px(noshape_ui::t().radius.small))
                            .border_1()
                            .border_color(noshape_ui::role::accent_fill())
                            .bg(noshape_ui::role::row_hover())
                            .cursor_pointer()
                            .child(div().pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(10.)).line_height(noshape_ui::text_line(9.)).text_color(noshape_ui::role::text_secondary()).child("Faces or features"))
                            .children(rows)
                    };
                    d.child(div().px(px(noshape_ui::padded_side(3., 5.))).pt(noshape_ui::spaced(5.)).child(field.on_click(take)))
                })
                .child(noshape_ui::appearance_tabs([tab("ap-tab-palette", "Palette", !mixer, false, 115., cx), tab("ap-tab-mixer", "Mixer", mixer, true, 105., cx)]))
                .child(noshape_ui::appearance_body(body))
                .child(
                    noshape_ui::appearance_colour_row(h_flex().h(noshape_ui::md(27.)).flex_none())
                        .child(noshape_ui::appearance_chosen(noshape_ui::text_width(66.), noshape_ui::text_line(22.)).ml(px(noshape_ui::padded_side(6., 0.))).child(div().size_full().rounded(noshape_ui::appearance_chosen_corner()).bg(color(rgb, alpha))))
                        .child(slider)
                        .child(div().flex_1())
                        .child(field("A", &a_in, noshape_ui::appearance_alpha_width(30.), f_a)),
                )
                .child(noshape_ui::appearance_code_row(h_flex().h(noshape_ui::md(27.)).flex_none()).child(field("#", &hex, noshape_ui::appearance_code_width(60.), f_hex)).child(field("R", &ch[0], noshape_ui::appearance_channel_width(30.), f_ch[0])).child(field("G", &ch[1], noshape_ui::appearance_channel_width(30.), f_ch[1])).child(field("B", &ch[2], noshape_ui::appearance_channel_width(30.), f_ch[2])))
                .child(noshape_ui::appearance_label(div().ml(noshape_ui::text_inset()).h(noshape_ui::md(26.)).flex_none().pt(noshape_ui::spaced(5.)).px(noshape_ui::spaced(5.))).child("Custom colors"))
                .child(h_flex().min_h(noshape_ui::md(26.)).flex_none().flex_wrap().pl(noshape_ui::spaced(6.)).children(own_swatches).child(add_own))
                .when(is_part, |d| {
                    d.child(h_flex().h(noshape_ui::md(32.)).flex_none().px(noshape_ui::spaced(5.)).justify_between().child(noshape_ui::name_beside(div().ml(noshape_ui::text_inset()), px(0.)).when(noshape_ui::floating(), |d| d.truncate()).text_size(noshape_ui::text_step(12.)).child("Tessellation quality")).child(tess_select))
                        .child(div().ml(noshape_ui::text_inset()).h(noshape_ui::text_line(19.)).flex_none().px(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(3.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(13.2)).child(tess_note))
                })
                .child(div().flex_1())
                .child(noshape_ui::appearance_foot().child(crate::ui::help_mark("Appearance", noshape_ui::role::icon_help_faint())))
                .into_any_element(),
        )
    }

    /// Appearance panel (right side): every custom appearance.
    /// Onshape's Appearances panel (live, dom/panel-appearance.txt): tabs
    /// "Parts and surfaces | Sketches and curves", then one row per part or
    /// sketch: the name in bold 14 px on `#eaeaea` beside its swatch bar
    /// (half the width each, 29 px, 1 px `#aaa`). Face and feature
    /// appearances follow their part. Double-click a row to edit it.
    pub(super) fn render_appearance_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(studio) = self.studio(cx).cloned() else { return div().into_any_element() };
        let names = self.labeler(cx);
        let sketches_tab = self.ui.appearance_sketches;
        let grid = noshape_ui::role::border_control();
        // Live (part-studio/173): a selected part's row has a 2 px `#1651b0`
        // outline and `#def1fb` cells; the cells keep their height inside it.
        // `off`: a suppressed appearance's swatch, crossed out (live 2292).
        let swatch = |color: [f32; 4], selected: bool, off: bool| {
            let c = gpui_kit::Rgba { r: lin_to_srgb(color[0]) as f32 / 255.0, g: lin_to_srgb(color[1]) as f32 / 255.0, b: lin_to_srgb(color[2]) as f32 / 255.0, a: color[3].clamp(0.0, 1.0) };
            div()
                .flex_1()
                .h(noshape_ui::text_line(if selected { 25. } else { 29. }))
                .p(noshape_ui::spaced(if selected { 2. } else { 3. }))
                .bg(if selected { noshape_ui::role::accent_soft() } else { noshape_ui::role::surface_band() })
                .when(!selected, |d| d.border_t_1().border_r_1().border_b_1())
                .border_color(grid)
                .map(noshape_ui::swatch_cell)
                .child(
                    // Translucent colors show over a checkerboard (live `checkerboard-background`).
                    div().size_full().rounded(noshape_ui::corner(4.)).map(noshape_ui::swatch_bar).border_1().border_color(grid).bg(noshape_ui::role::surface_panel()).child(div().size_full().rounded(noshape_ui::swatch_paint_corner(noshape_ui::corner(3.))).bg(c)).when(c.a < 0.99, |d| {
                        d.child(
                            canvas(
                                |_, _, _| {},
                                |b, _, window, _| {
                                    let cell = noshape_ui::spaced(5.);
                                    let (cols, rows) = ((b.size.width / cell).ceil() as i32, (b.size.height / cell).ceil() as i32);
                                    for r in 0..rows {
                                        for c in (r % 2..cols).step_by(2) {
                                            let o = point(b.origin.x + cell * c as f32, b.origin.y + cell * r as f32);
                                            window.paint_quad(fill(Bounds::new(o, size(cell, cell)).intersect(&b), noshape_ui::role::border_subtle()));
                                        }
                                    }
                                },
                            )
                            .absolute()
                            .size_full(),
                        )
                    })
                    .when(off, |d| {
                        d.relative().child(
                            canvas(
                                |_, _, _| {},
                                |b, _, window, _| {
                                    let mut path = gpui_kit::PathBuilder::stroke(noshape_ui::crossed_line());
                                    path.move_to(b.origin);
                                    path.line_to(b.bottom_right());
                                    if let Ok(p) = path.build() {
                                        window.paint_path(p, noshape_ui::role::text_primary());
                                    }
                                },
                            )
                            .absolute()
                            .size_full(),
                        )
                    }),
                )
        };
        let row = |id: SharedString, color: [f32; 4], label: String, selected: bool, off: bool| {
            let (target, sel) = (format!("panel_row:{label}"), format!("ap-row:{label}"));
            h_flex()
                .id(id)
                .map(|d| crate::ui_script::mark(d, move || target.clone()))
                .debug_selector(move || sel.clone())
                .w_full()
                .cursor_pointer()
                .when(selected, |d| d.border(noshape_ui::strong_line()).border_color(noshape_ui::role::accent_fill()))
                .map(|d| noshape_ui::swatch_row(d, selected))
                .child(
                    div()
                        .flex_1()
                        .h(noshape_ui::text_line(if selected { 25. } else { 29. }))
                        .flex()
                        .items_center()
                        .pl(noshape_ui::spaced(if selected { 2. } else { 4. }))
                        .bg(if selected { noshape_ui::role::accent_soft() } else { noshape_ui::role::surface_band() })
                        .map(|d| if selected { d.border_r_1() } else { d.border_1() })
                        .border_color(grid)
                        .text_size(noshape_ui::text_step(14.))
                        .font_weight(noshape_ui::bold())
                        .text_color(noshape_ui::role::text_primary())
                        .map(noshape_ui::swatch_cell)
                        .when(off, |d| d.line_through().text_color(noshape_ui::role::text_faint()))
                        .truncate()
                        .child(label),
                )
                .child(swatch(color, selected, off))
        };
        // A face appearance under its part (live appearance-1123 q1-appearances-panel): a white 34 px row, the name, a
        // 228 px "N selections" box and a 111 x 27 swatch; suppressed, both struck through and the swatch pale, crossed.
        let face_row = |id: SharedString, color: [f32; 4], label: String, count: usize, off: bool| {
            let (target, sel) = (format!("panel_row:{label}"), format!("ap-row:{label}"));
            let c = gpui_kit::Rgba { r: lin_to_srgb(color[0]) as f32 / 255.0, g: lin_to_srgb(color[1]) as f32 / 255.0, b: lin_to_srgb(color[2]) as f32 / 255.0, a: color[3].clamp(0.0, 1.0) };
            let struck = |d: Div| d.when(off, |d| d.italic().line_through().text_color(noshape_ui::role::text_faint()));
            h_flex()
                .id(id)
                .map(|d| crate::ui_script::mark(d, move || target.clone()))
                .debug_selector(move || sel.clone())
                .w_full()
                .h(noshape_ui::md(34.))
                .cursor_pointer()
                .bg(noshape_ui::role::surface_panel())
                .text_size(noshape_ui::text_step(14.))
                .text_color(noshape_ui::role::text_primary())
                .map(|d| noshape_ui::swatch_row(d, false))
                .child(struck(div().flex_1().h_full().flex().items_center().pl(noshape_ui::spaced(4.)).border_l_1().border_r_1().border_b_1().border_color(grid).map(noshape_ui::swatch_cell).truncate()).child(label))
                .child(
                    h_flex()
                        .flex_1()
                        .h_full()
                        .pl(noshape_ui::spaced(4.))
                        .gap(noshape_ui::between(5.))
                        .border_r_1()
                        .border_b_1()
                        .border_color(grid)
                        .map(noshape_ui::swatch_cell)
                        .child(struck(div().w(noshape_ui::text_width(228.)).h(noshape_ui::md(27.)).flex().items_center().pl(noshape_ui::spaced(4.)).border_1().border_color(noshape_ui::role::border_subtle()).text_size(noshape_ui::text_step(13.33)).map(noshape_ui::swatch_count)).when(off, |d| d.opacity(noshape_ui::greyed(0.5))).child(selections(count)))
                        .child(
                            div().w(noshape_ui::text_width(111.)).h(noshape_ui::md(27.)).rounded(noshape_ui::corner(4.)).map(noshape_ui::swatch_bar).border_1().border_color(grid).bg(noshape_ui::role::surface_panel()).when(off, |d| d.opacity(noshape_ui::faded(0.5))).child(div().size_full().rounded(noshape_ui::swatch_paint_corner(px(noshape_ui::t().radius.control))).bg(c)).when(off, |d| {
                                d.relative().child(
                                    canvas(
                                        |_, _, _| {},
                                        |b, _, window, _| {
                                            let mut path = gpui_kit::PathBuilder::stroke(noshape_ui::crossed_line());
                                            path.move_to(b.origin);
                                            path.line_to(b.bottom_right());
                                            if let Ok(p) = path.build() {
                                                window.paint_path(p, noshape_ui::role::text_primary());
                                            }
                                        },
                                    )
                                    .absolute()
                                    .size_full(),
                                )
                            }),
                        ),
                )
        };
        let mut rows: Vec<(Vec<String>, AnyElement)> = Vec::new();
        // Configured properties exist once the studio has an input.
        let configurable = !studio.configuration.inputs.is_empty();
        // The part being renamed from its row, and its popup.
        let rename_part = match &self.folder_prompt {
            Some((_, super::FolderTarget::Part(b), _)) => Some(b.clone()),
            _ => None,
        };
        let mut rename_popup = if rename_part.is_some() { self.name_prompt(cx) } else { None };
        // Face appearances are numbered in order, as their editor's title (live batch 15: "Face appearance 1").
        // A feature's is one too ("6 selections"); one across parts has a row under each of them, all with the whole count
        // (live hm1228-appsel).
        let mut face_n = 0;
        // Each row with the texts it shows (`panels` in a ui-parity state).
        let mut face_rows: Vec<(Option<BodyId>, Vec<String>, AnyElement)> = Vec::new();
        for (i, a) in studio.appearances.iter().enumerate() {
            let is_sketch = matches!(&a.target, AppearanceTarget::Feature(f) if self.display.sketches.iter().any(|s| s.feature == *f));
            if !is_sketch {
                face_n += 1;
            }
            if is_sketch != sketches_tab {
                continue;
            }
            let (label, target) = match &a.target {
                AppearanceTarget::Faces(f) => (a.name.clone().unwrap_or_else(|| format!("Face appearance {face_n}")), EditTarget::Faces(f.clone(), Some(i))),
                AppearanceTarget::Feature(f) if is_sketch => (a.name.clone().unwrap_or_else(|| names(&Reference::Feature(*f))), EditTarget::Feature(*f, Some(i))),
                AppearanceTarget::Feature(f) => (a.name.clone().unwrap_or_else(|| format!("Face appearance {face_n}")), EditTarget::Feature(*f, Some(i))),
            };
            let suppressed = a.suppressed;
            let faces = match &a.target {
                // A feature picked with faces counts as the faces it made (live ap467-feature-colour: "3 selections").
                AppearanceTarget::Faces(f) => f
                    .iter()
                    .flat_map(|r| match r {
                        Reference::Feature(id) => self.feature_geometry(*id).into_iter().filter(|r| matches!(r, Reference::Face(_))).collect(),
                        r => vec![r.clone()],
                    })
                    .collect(),
                AppearanceTarget::Feature(f) if !is_sketch => self.feature_geometry(*f).into_iter().filter(|r| matches!(r, Reference::Face(_))).collect(),
                AppearanceTarget::Feature(_) => Vec::new(),
            };
            // A feature's appearance none of whose faces are left (its tool body used up by a Subtract) has no row
            // (live core/appear-subtract-1124: only "Part 1").
            if !is_sketch && faces.is_empty() && matches!(a.target, AppearanceTarget::Feature(_)) {
                continue;
            }
            let count = faces.len();
            let mut owners: Vec<Option<BodyId>> = self.bodies_with_faces(&faces).into_iter().map(Some).collect();
            if owners.is_empty() {
                owners.push(None);
            }
            let mut rename_popup_here = if matches!(&self.folder_prompt, Some((_, super::FolderTarget::Appearance(k), _)) if *k == i) { self.name_prompt(cx) } else { None };
            for (k, owner) in owners.into_iter().enumerate() {
                let (faces, target, edit_target, view) = (faces.clone(), target.clone(), target.clone(), cx.entity());
                let texts = if is_sketch { vec![label.clone()] } else { vec![label.clone(), selections(count)] };
                let shown = if is_sketch { row(SharedString::from(format!("ap-face-{i}-{k}")), a.color, label.clone(), false, suppressed) } else { face_row(SharedString::from(format!("ap-face-{i}-{k}")), part_color(a.color), label.clone(), count, suppressed) };
                face_rows.push((
                    owner,
                    texts,
                    shown
                        .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                            // Hovering a face appearance highlights its faces.
                            this.ui.appearance_hover = if *h { faces.clone() } else { Vec::new() };
                            this.refresh_scene(false, cx);
                        }))
                        .on_click(cx.listener(move |this, ev: &ClickEvent, w, cx| {
                            if ev.click_count() >= 2 {
                                this.edit_appearance(target.clone(), w, cx);
                            }
                        }))
                        // Live 2292: Rename… · Edit appearance… · Suppress · Delete; suppressed: Unsuppress · Delete.
                        .os_context_menu(move |m, _, _| {
                            let item = |label: &str, f: super::ViewAction| {
                                let v = view.clone();
                                crate::os_menu::OsMenuItem::new(label).on_click(move |_, w, cx| v.update(cx, |this, cx| f(this, w, cx)))
                            };
                            let edit = edit_target.clone();
                            let m = if suppressed {
                                m.item(item("Unsuppress", Box::new(move |this, _, cx| this.suppress_appearance(i, false, cx))))
                            } else {
                                m.item(item("Rename…", Box::new(move |this, w, cx| this.open_folder_prompt_for(super::FolderTarget::Appearance(i), w, cx))))
                                    .item(item("Edit appearance…", Box::new(move |this, w, cx| this.edit_appearance(edit.clone(), w, cx))))
                                    .item(item("Suppress", Box::new(move |this, _, cx| this.suppress_appearance(i, true, cx))))
                            };
                            m.item(item("Delete", Box::new(move |this, _, cx| this.remove_appearance(i, cx))))
                        })
                        .when_some(rename_popup_here.take(), |d, popup| d.relative().child(div().absolute().top_0().left_0().size_0().child(deferred(anchored().anchor(Anchor::TopRight).snap_to_window().child(popup)).with_priority(5))))
                        .into_any_element(),
                ));
            }
        }
        if !sketches_tab {
            for body in self.display.bodies.iter().filter(|b| b.kind != noshape_model::display::BodyKind::Wire) {
                let props = studio.part_properties.get(&body.id);
                let color = part_color(props.and_then(|p| p.appearance).map_or(body.color, |a| a.color));
                let (b1, b2) = (body.id.clone(), body.id.clone());
                let view = cx.entity();
                let rename_popup = if rename_part.as_ref() == Some(&body.id) { rename_popup.take() } else { None };
                rows.push((
                    vec![body.name.clone()],
                    row(SharedString::from(format!("ap-part-{}", body.id)), color, body.name.clone(), self.selection.contains(&Reference::Body(body.id.clone())), false)
                        // Live: a click selects the part (row and part
                        // highlighted), a double click edits its appearance.
                        .on_click(cx.listener(move |this, ev: &ClickEvent, w, cx| {
                            if ev.click_count() >= 2 {
                                this.edit_appearance(EditTarget::Parts(vec![b1.clone()]), w, cx);
                            } else {
                                this.pick_body(b1.clone(), cx);
                            }
                        }))
                        // Live 1712 / 1717: Rename… (the small "Rename"
                        // popup) · Edit appearance… · Configure appearance
                        // (with configuration inputs); no reset (live appearance-1123: only Undo).
                        .os_context_menu(move |m, _, _| {
                            let item = |label: &str, f: super::ViewAction| {
                                let v = view.clone();
                                crate::os_menu::OsMenuItem::new(label).on_click(move |_, w, cx| v.update(cx, |this, cx| f(this, w, cx)))
                            };
                            let (r, e, c) = (b2.clone(), b2.clone(), b2.clone());
                            m.item(item("Rename…", Box::new(move |this, w, cx| this.open_folder_prompt_for(super::FolderTarget::Part(r.clone()), w, cx))))
                                .item(item("Edit appearance…", Box::new(move |this, w, cx| {
                                    // Live (appearance-panel-edit-part-row): the part is selected while its editor is open.
                                    this.selection = vec![Reference::Body(e.clone())];
                                    this.edit_appearance(EditTarget::Parts(vec![e.clone()]), w, cx);
                                })))
                                .when(configurable, |m| m.item(item("Configure appearance", Box::new(move |this, _, cx| this.configure_appearance(c.clone(), cx)))))
                        })
                        // The popup beside the row, left of the panel.
                        .when_some(rename_popup, |d, popup| d.relative().child(div().absolute().top_0().left_0().size_0().child(deferred(anchored().anchor(Anchor::TopRight).snap_to_window().child(popup)).with_priority(5))))
                        .into_any_element(),
                ));
                let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut face_rows).into_iter().partition(|(o, ..)| o.as_ref() == Some(&body.id));
                face_rows = rest;
                rows.extend(mine.into_iter().map(|(_, t, e)| (t, e)));
                rows.extend(self.imported_face_rows(body, &face_row, &names, cx));
            }
        }
        rows.extend(face_rows.into_iter().map(|(_, t, e)| (t, e)));
        if sketches_tab {
            // Sketches without their own appearance, in the inactive sketch color.
            let with_own: Vec<FeatureId> = studio.appearances.iter().filter_map(|a| if let AppearanceTarget::Feature(f) = a.target { Some(f) } else { None }).collect();
            for sk in self.display.sketches.iter().filter(|s| !with_own.contains(&s.feature)) {
                let f = sk.feature;
                let color = sk.color.unwrap_or_else(|| crate::theme::linear(crate::theme::view().sketch.inactive));
                rows.push((
                    vec![sk.name.clone()],
                    row(SharedString::from(format!("ap-sk-{f}")), color, sk.name.clone(), false, false)
                        .on_click(cx.listener(move |this, ev: &ClickEvent, w, cx| {
                            if ev.click_count() >= 2 {
                                this.edit_appearance(EditTarget::Feature(f, None), w, cx);
                            }
                        }))
                        .into_any_element(),
                ));
            }
        }
        if cfg!(test) || crate::ui_script::active() {
            self.ui.appearance_rows = rows.iter().flat_map(|(t, _)| t.iter().cloned()).collect();
        }
        let rows: Vec<AnyElement> = rows.into_iter().map(|(_, e)| e).collect();
        // (Live's takes click a tab as a `panel_row`: appearance-panel-sketches-tab.)
        let tab = |id: &'static str, label: &'static str, on: bool, sketches: bool, cx: &mut Context<Self>| {
            crate::ui_script::mark(div().id(id), move || format!("panel_row:{label}"))
                .flex_1()
                .h(noshape_ui::md(26.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(13.33))
                .cursor_pointer()
                .when(on, |d| d.text_color(noshape_ui::role::text_emphasis()).font_weight(noshape_ui::medium()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::role::border_subtle()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ui.appearance_sketches = sketches;
                    cx.notify();
                }))
        };
        // Live (request 1700, dark/dk-993): an empty tab shows a 200 x 170
        // illustration (our drawings of Onshape's) and a line of text 20 px
        // under it, the two centred in the pane under the tabs.
        let empty = rows.is_empty().then(|| {
            let art = noshape_ui::t().empty.panel_art;
            let (icon, text) = if sketches_tab { ("sketches-empty", "No sketches or curves in this document") } else { ("appearances-empty", "No parts or surfaces in this document") };
            v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .child(crate::ui::empty_art(icon, svg().path(crate::assets::icon_path(icon)).w(px(art)).h(px(art * 0.85)).flex_none().text_color(noshape_ui::role::icon_art())))
                .child(noshape_ui::empty_text(div().mt(px(noshape_ui::empty_gap(20.))).text_size(noshape_ui::text_step(14.67)).line_height(noshape_ui::text_line(22.)).text_color(noshape_ui::role::text_secondary())).child(text))
        });
        v_flex()
            .when(empty.is_some(), |d| d.flex_1())
            // Live (dom/panel-appearance.txt): the tab row has 4 px of top
            // padding under the title (tabs 111–137, rows from 147).
            .child(h_flex().debug_selector(|| "ap-tabs".into()).w_full().mt(noshape_ui::spaced(-1.)).map(|d| noshape_ui::pane_flush(d, 5.)).map(|d| noshape_ui::panel_tabs(d, noshape_ui::spaced(5.))).child(tab("ap-tab-parts", "Parts and surfaces", !sketches_tab, false, cx)).child(tab("ap-tab-sketches", "Sketches and curves", sketches_tab, true, cx)))
            .when(empty.is_none(), |d| d.child(v_flex().pt(noshape_ui::spaced(10.)).children(rows)))
            .children(empty)
            .into_any_element()
    }

    /// The parts `faces` are on.
    fn bodies_with_faces(&self, faces: &[Reference]) -> Vec<BodyId> {
        let on: Vec<BodyId> = if faces.len() > 1 {
            let faces: std::collections::HashSet<&Reference> = faces.iter().collect();
            self.display.bodies.iter().filter(|b| b.face_refs.iter().any(|f| faces.contains(f))).map(|b| b.id.clone()).collect()
        } else {
            Vec::new()
        };
        if on.is_empty() { faces.iter().find_map(|r| self.owning_body(r)).into_iter().collect() } else { on }
    }

    /// The "Add face appearance" button at the right of the Appearances title.
    /// An import's face colours under their part, one row per import and colour (live dx/face-appearance-1125: "Face of
    /// Import 1", 1 selection, its swatch): a click selects the faces, a double click opens nothing, and the only menu
    /// item is "Disable imported appearances".
    fn imported_face_rows(&self, body: &noshape_model::display::BodyDisplay, face_row: &impl Fn(SharedString, [f32; 4], String, usize, bool) -> Stateful<Div>, names: &crate::feature_dialog::RefLabeler, cx: &mut Context<Self>) -> Vec<(Vec<String>, AnyElement)> {
        let mut groups: Vec<(FeatureId, [f32; 4], Vec<Reference>)> = Vec::new();
        for (r, c) in body.face_refs.iter().zip(&body.face_colors) {
            let (Some(c), Reference::Face(n)) = (c, r) else { continue };
            let Some(f) = n.creator() else { continue };
            match groups.iter_mut().find(|g| g.0 == f && g.1 == *c) {
                Some(g) => g.2.push(r.clone()),
                None => groups.push((f, *c, vec![r.clone()])),
            }
        }
        groups
            .into_iter()
            .enumerate()
            .map(|(k, (f, color, faces))| {
                let (hover, pick, view) = (faces.clone(), faces.clone(), cx.entity());
                let label = format!("Face of {}", names(&Reference::Feature(f)));
                let texts = vec![label.clone(), selections(faces.len())];
                let row = face_row(SharedString::from(format!("ap-import-{}-{k}", body.id)), color, label, faces.len(), false)
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        this.ui.appearance_hover = if *h { hover.clone() } else { Vec::new() };
                        this.refresh_scene(false, cx);
                    }))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.selection = pick.clone();
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }))
                    .os_context_menu(move |m, _, _| {
                        let v = view.clone();
                        m.item(crate::os_menu::OsMenuItem::new("Disable imported appearances").on_click(move |_, _, cx| v.update(cx, |this, cx| this.disable_imported_appearances(f, cx))))
                    })
                    .into_any_element();
                (texts, row)
            })
            .collect()
    }

    /// Sets the import's Import appearances off: its faces and parts lose the file's colours (a part coloured in the
    /// Part Studio keeps its own, live dx/face-appearance-1125).
    fn disable_imported_appearances(&mut self, f: FeatureId, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, "Disable imported appearances", cx, |ps| {
                if let Some(feature) = ps.features.iter_mut().find(|x| x.id == f) {
                    feature.params.set("importAppearances", noshape_model::params::ParamValue::Bool(false));
                }
            });
        });
    }

    pub(super) fn render_add_face_appearance(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("ap-add-face")
            .map(|d| crate::ui_script::mark(d, || "button:Add face appearance".into()))
            .size(noshape_ui::sm(26.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(noshape_ui::sm_corner(3.))
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::role::state_hover()))
            .child(crate::assets::icon("add-appearance", 20., cx))
            .tooltip(crate::ui::tooltip("Add face appearance"))
            .on_click(cx.listener(|this, _: &ClickEvent, w, cx| {
                let faces = this.selected_faces();
                this.edit_appearance(EditTarget::Faces(faces, None), w, cx);
            }))
            .into_any_element()
    }
}

/// A face appearance row's count box: "1 selection", "6 selections".
fn selections(count: usize) -> String {
    if count == 1 { "1 selection".into() } else { format!("{count} selections") }
}


/// The hex field as typed (live): hex digits only, no `#`, at most six, upper case once all six are there
/// ("0000ff" → "0000FF"; "abc" stays "abc").
fn hex_input(text: &str) -> String {
    let kept: String = text.chars().filter(char::is_ascii_hexdigit).take(6).collect();
    if kept.len() == 6 { kept.to_ascii_uppercase() } else { kept }
}

/// The keys the hex field takes (live: others change nothing; six at most, the hex filter's cut).
fn hex_allowed(c: char) -> bool {
    c.is_ascii_hexdigit()
}

/// The keys an R / G / B field takes.
fn channel_allowed(c: char) -> bool {
    c.is_ascii_digit()
}

/// The keys the A field takes.
fn alpha_allowed(c: char) -> bool {
    c.is_ascii_digit() || c == '.'
}

/// An R / G / B field as typed (live): digits only ("1 in" → "1", "12.7" → "127"), 255 at most ("300" → "255").
fn channel_input(text: &str) -> String {
    let kept: String = text.chars().filter(char::is_ascii_digit).collect();
    match kept.parse::<u32>() {
        Ok(v) if v > 255 => "255".into(),
        _ => kept,
    }
}

/// The A field as typed (live): digits and "." only, 0 to 1 ("5" → "1", "-1" → "1"; ".25" stays).
fn alpha_input(text: &str) -> String {
    let kept: String = text.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    match kept.parse::<f64>() {
        Ok(v) if v > 1.0 => "1".into(),
        _ => kept,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::reference::{Role, TopoName};
    // The glob import brings GPUI's `test` attribute; use the built-in one.
    use std::prelude::v1::test;

    /// Live appearance-1123 Q5: a pattern's copy of a face and a split's piece of it keep the face's face appearance
    /// and its feature's appearance.
    #[test]
    fn copies_and_split_pieces_keep_their_faces_appearances() {
        use noshape_model::display::{BodyDisplay, BodyKind, MeshBuffers};
        let a = Arc::new(TopoName::face(FeatureId(2), Role::New(0)));
        let faces = [
            TopoName::face(FeatureId(9), Role::Copy { instance: 1, of: a.clone() }),
            TopoName::Split { parent: a.clone(), by: FeatureId(5), ordinal: 0 },
            TopoName::face(FeatureId(1), Role::New(1)),
        ];
        let mesh = MeshBuffers { positions: vec![[0.0; 3]; 9], indices: (0..9).collect(), face_ranges: vec![(0, 3), (3, 3), (6, 3)], ..Default::default() };
        let body = BodyDisplay {
            id: BodyId { feature: FeatureId(9), index: 0 },
            name: "Part 2".into(),
            kind: BodyKind::Solid,
            color: [1.0; 4],
            hidden: false,
            mesh: Arc::new(mesh),
            coarser: Vec::new(),
            levels_from: 0,
            face_refs: faces.into_iter().map(Reference::Face).collect(),
            edge_refs: Vec::new(),
            vertex_refs: Vec::new(),
            bounds: None,
            composite: None,
            is_mesh: false,
            face_colors: Vec::new(),
        };
        let own = [1, 2, 5, 9].into_iter().map(FeatureId).collect();
        let per_face = |targets: AppearanceTarget| {
            let c = face_colors(&body, &[FaceAppearance::new(targets, [0.0, 0.0, 1.0, 1.0])], &own).unwrap_or_default();
            [0, 3, 6].map(|i| c.get(i).is_some_and(|v| v[3] == 255))
        };
        assert_eq!(per_face(AppearanceTarget::Faces(vec![Reference::Face((*a).clone())])), [true, true, false]);
        assert_eq!(per_face(AppearanceTarget::Feature(FeatureId(2))), [true, true, false]);
    }

    #[test]
    fn hex_and_srgb_round_trip() {
        assert_eq!(parse_hex("#ff8000"), Some([255, 128, 0]));
        assert_eq!(parse_hex("f80"), Some([255, 136, 0]));
        assert_eq!(parse_hex("nope"), None);
        assert_eq!(hex_field([1, 2, 255]), "0102FF");
        // Typed as live filters them.
        assert_eq!(super::hex_input("0000ff"), "0000FF");
        assert_eq!(super::hex_input("#12345678"), "123456");
        assert_eq!(super::hex_input("abc"), "abc");
        assert_eq!(super::hex_input("xyz12"), "12");
        assert_eq!(super::channel_input("300"), "255");
        assert_eq!(super::channel_input("1 in"), "1");
        assert_eq!(super::channel_input("12.7"), "127");
        assert_eq!(super::channel_input("-5"), "5");
        assert_eq!(super::alpha_input("5"), "1");
        assert_eq!(super::alpha_input("-1"), "1");
        assert_eq!(super::alpha_input(".25"), ".25");
        for c in [0u8, 17, 128, 200, 255] {
            assert_eq!(lin_to_srgb(srgb_to_lin(c)), c);
        }
    }
}
