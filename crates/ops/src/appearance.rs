//! Materials and appearances of Part Studio parts, faces and features (the
//! Material panel and the Appearance editor), GUI-free. From
//! `crates/app/src/part_studio/material_panel.rs` and `appearance.rs`.

use noshape_model::display::BodyDisplay;
use noshape_model::partstudio::{Appearance, AppearanceTarget, FaceAppearance, PartStudio, TessQuality};
use noshape_model::reference::{BodyId, FeatureId, Reference};
use noshape_scene::view_look::part_color;
use std::collections::HashSet;

/// A Material Library tab's Update… (also the history text).
pub const UPDATE_MATERIAL_LIBRARY: &str = "Update material library";

/// sRGB 0..255 to linear 0..1.
pub fn srgb_to_lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

pub use noshape_model::display::lin_to_srgb;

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

/// What the Appearance editor edits.
#[derive(Clone, Debug, PartialEq)]
pub enum AppearanceEditTarget {
    Parts(Vec<BodyId>),
    /// Faces (and the index of the appearance being edited, if any).
    Faces(Vec<Reference>, Option<usize>),
    /// A feature's faces or a sketch's curves.
    Feature(FeatureId, Option<usize>),
}

/// What an edit sets; the rest stays as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AppearanceChange {
    /// sRGB.
    pub rgb: Option<[u8; 3]>,
    /// 0 = opaque … 1 = invisible.
    pub transparency: Option<f32>,
    /// Parts only.
    pub tessellation: Option<TessQuality>,
}

impl AppearanceChange {
    pub fn colors(&self) -> bool {
        self.rgb.is_some() || self.transparency.is_some()
    }

    /// `was` (linear RGBA) with the colour and the transparency this sets.
    pub fn of(&self, was: [f32; 4]) -> [f32; 4] {
        let [r, g, b] = self.rgb.map_or([was[0], was[1], was[2]], |c| c.map(srgb_to_lin));
        [r, g, b, self.transparency.map_or(was[3], |t| 1.0 - t)]
    }
}

/// The colours the model shows now, for what an edit leaves as it is.
pub struct ShownColors<'a> {
    bodies: &'a [BodyDisplay],
    own: HashSet<FeatureId>,
}

impl<'a> ShownColors<'a> {
    pub fn new(ps: &PartStudio, bodies: &'a [BodyDisplay]) -> Self {
        Self { bodies, own: ps.features.iter().map(|f| f.id).collect() }
    }

    fn part(&self, ps: &PartStudio, b: &BodyId) -> [f32; 4] {
        let set = ps.part_properties.get(b).and_then(|p| p.appearance).map(|a| a.color);
        set.or_else(|| self.bodies.iter().find(|x| x.id == *b).map(|x| x.color)).unwrap_or([0.7, 0.7, 0.7, 1.0])
    }

    /// A face's colour and the appearance (index) it comes from; black where there is no such face, as in the editor.
    fn face(&self, ps: &PartStudio, face: &Reference) -> ([f32; 4], Option<usize>) {
        if let Reference::Feature(f) = face {
            return (self.feature(ps, *f), None);
        }
        let Some((b, i)) = self.bodies.iter().find_map(|b| Some((b, b.face_refs.iter().position(|r| r == face)?))) else { return (BLACK, None) };
        let from = face_appearances_of(b, &ps.appearances, &self.own)[i];
        let color = face_appearance_colors(b, &ps.appearances, &self.own)[i];
        (color.unwrap_or_else(|| part_color(b.color)), from)
    }

    /// A feature's own appearance, else a sketch's #999, else its first face's colour.
    fn feature(&self, ps: &PartStudio, f: FeatureId) -> [f32; 4] {
        let target = AppearanceTarget::Feature(f);
        if let Some(a) = ps.appearances.iter().find(|a| a.target == target) {
            return a.color;
        }
        if ps.feature(f).is_some_and(|x| x.type_id == "sketch") {
            return [srgb_to_lin(0x99), srgb_to_lin(0x99), srgb_to_lin(0x99), 1.0];
        }
        let probe = [FaceAppearance::new(target, BLACK)];
        let first = self.bodies.iter().find_map(|b| Some(&b.face_refs[face_appearances_of(b, &probe, &self.own).iter().position(Option::is_some)?]));
        first.map_or(BLACK, |r| self.face(ps, r).0)
    }
}

const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The Appearance editor's ✓ ("Edit appearance"). What `change` doesn't set stays: faces of different colours that
/// only turn transparent get an appearance for each colour. Returns the colours set.
pub fn apply_appearance(ps: &mut PartStudio, target: &AppearanceEditTarget, change: &AppearanceChange, shown: &ShownColors, pieces: &[(BodyId, BodyId)]) -> Vec<[f32; 4]> {
    let mut set = Vec::new();
    match target {
        AppearanceEditTarget::Parts(bodies) => {
            for b in bodies {
                let color = change.of(shown.part(ps, b));
                ps.keep_pieces_look(b, pieces);
                let p = ps.part_properties.entry(b.clone()).or_default();
                if change.colors() {
                    p.appearance = Some(Appearance { color });
                    set.push(color);
                }
                if let Some(t) = change.tessellation {
                    p.tessellation = (t != TessQuality::Auto).then_some(t);
                }
            }
        }
        AppearanceEditTarget::Faces(faces, Some(i)) => {
            let color = change.of(ps.appearances.get(*i).map_or(BLACK, |a| a.color));
            set_face_appearance(ps, Some(*i), AppearanceTarget::Faces(faces.clone()), color);
            set.push(color);
        }
        AppearanceEditTarget::Faces(faces, None) => {
            let mut groups: Vec<([f32; 4], Option<usize>, Vec<Reference>)> = Vec::new();
            for f in faces {
                let (was, from) = shown.face(ps, f);
                let color = change.of(was);
                match groups.iter_mut().find(|g| g.0 == color && g.1 == from) {
                    Some(g) => g.2.push(f.clone()),
                    None => groups.push((color, from, vec![f.clone()])),
                }
            }
            // An appearance of just these faces is changed; the others get a new one, one for each colour.
            let mut new: Vec<([f32; 4], Vec<Reference>)> = Vec::new();
            for (color, from, faces) in groups {
                let target = AppearanceTarget::Faces(faces.clone());
                set.push(color);
                if let Some(a) = from.and_then(|i| ps.appearances.get_mut(i)).filter(|a| a.target == target) {
                    a.color = color;
                } else if let Some(n) = new.iter_mut().find(|n| n.0 == color) {
                    n.1.extend(faces);
                } else {
                    new.push((color, faces));
                }
            }
            for (color, faces) in new {
                set_face_appearance(ps, None, AppearanceTarget::Faces(faces), color);
            }
        }
        AppearanceEditTarget::Feature(f, index) => {
            let target = AppearanceTarget::Feature(*f);
            let index = index.or_else(|| ps.appearances.iter().position(|x| x.target == target));
            let color = change.of(shown.feature(ps, *f));
            set_face_appearance(ps, index, target, color);
            set.push(color);
        }
    }
    set
}

/// A face / feature appearance's colour, at `index` (keeping its name and suppression) or a new one.
pub fn set_face_appearance(ps: &mut PartStudio, index: Option<usize>, target: AppearanceTarget, color: [f32; 4]) {
    match index.and_then(|i| ps.appearances.get_mut(i)) {
        Some(slot) => {
            slot.target = target;
            slot.color = color;
        }
        None => ps.appearances.push(FaceAppearance::new(target, color)),
    }
}

/// The Appearance panel's name of face / feature appearance `index` among `all`: its own, else "Face appearance N"
/// counting face appearances in order (live 2292).
pub fn face_appearance_name(all: &[FaceAppearance], index: usize) -> Option<String> {
    let a = all.get(index)?;
    if let Some(n) = &a.name {
        return Some(n.clone());
    }
    let n = all[..=index].iter().filter(|x| matches!(x.target, AppearanceTarget::Faces(_))).count();
    matches!(a.target, AppearanceTarget::Faces(_)).then(|| format!("Face appearance {n}"))
}

pub use noshape_model::display::{face_appearance_colors, face_appearances_of, face_colors};

pub const RENAME_APPEARANCE: &str = "Rename appearance";
pub const SUPPRESS_APPEARANCE: &str = "Suppress appearance";
pub const UNSUPPRESS_APPEARANCE: &str = "Unsuppress appearance";

pub const EDIT_APPEARANCE: &str = "Edit appearance";
pub const REMOVE_APPEARANCE: &str = "Remove appearance";

/// Appearance panel › Remove appearance (a face / feature appearance).
pub fn remove_appearance(ps: &mut PartStudio, index: usize) {
    if index < ps.appearances.len() {
        ps.appearances.remove(index);
    }
}

/// Appearance panel › Remove appearance on a part ("Edit appearance"): its
/// own colour and tessellation go.
pub fn reset_part_appearance(ps: &mut PartStudio, b: &BodyId, pieces: &[(BodyId, BodyId)]) {
    ps.keep_pieces_look(b, pieces);
    let p = ps.part_properties.entry(b.clone()).or_default();
    p.appearance = None;
    p.tessellation = None;
}

pub const ASSIGN_MATERIAL: &str = "Assign material";

/// The Material panel's ✓: the material (name, density kg/m³) of the parts.
pub fn assign_material(ps: &mut PartStudio, bodies: &[BodyId], name: &str, density: f64) {
    for b in bodies {
        let p = ps.part_properties.entry(b.clone()).or_default();
        p.material = Some(name.to_string());
        p.density = Some(density);
    }
}

/// A library material (the Material panel's rows).
#[derive(Clone, Debug)]
pub struct LibraryEntry {
    pub library: String,
    pub name: String,
    pub category: String,
    /// kg/m³.
    pub density: f64,
}

/// The materials of the Onshape Material Library and the document's
/// Material Library tabs, in the panel's order.
pub fn library_materials(doc: &noshape_model::Document) -> Vec<LibraryEntry> {
    let mut out: Vec<LibraryEntry> = crate::material_data::ONSHAPE_MATERIALS
        .iter()
        .map(|(n, c, _, kg_m3, _)| LibraryEntry { library: "Onshape Material Library".into(), name: n.to_string(), category: c.to_string(), density: *kg_m3 })
        .collect();
    for (_, lib_name, lib) in noshape_model::material_library::libraries(doc) {
        out.extend(lib.materials.iter().map(|m| LibraryEntry { library: lib_name.clone(), name: m.name.clone(), category: m.category.clone(), density: m.density }));
    }
    out
}
