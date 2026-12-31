//! File I/O: STEP, IGES, STL, OBJ, BREP (text and binary, to files and bytes).

use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{KernelError, Result};
use crate::ffi::ffi;
use crate::mesh::{Tessellation, tessellate};
use crate::shape::{Shape, ck, list_to_vec, vec_to_list};
use crate::transform::Transform;

/// Length unit of the kernel's shapes for data exchange. The kernel itself is
/// unitless; STEP/IGES files carry units, so readers/writers convert between
/// the file and the given model unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LengthUnit {
    #[default]
    Millimeter,
    Centimeter,
    Meter,
    Inch,
    Foot,
    Yard,
}

impl LengthUnit {
    /// Millimeters per unit.
    pub fn mm_per_unit(self) -> f64 {
        match self {
            LengthUnit::Millimeter => 1.0,
            LengthUnit::Centimeter => 10.0,
            LengthUnit::Meter => 1000.0,
            LengthUnit::Inch => 25.4,
            LengthUnit::Foot => 304.8,
            LengthUnit::Yard => 914.4,
        }
    }
}

fn path_str(p: &Path) -> Result<&str> {
    p.to_str().ok_or_else(|| KernelError::invalid("path is not valid UTF-8"))
}

fn scaled(s: &Shape, factor: f64) -> Result<Shape> {
    if (factor - 1.0).abs() < 1e-15 {
        return Ok(s.clone());
    }
    s.transformed(&Transform::Scale { center: glam::DVec3::ZERO, factor })
}

/// One shape imported from a STEP file, with optional metadata.
#[derive(Debug, Clone)]
pub struct ImportedShape {
    pub shape: Shape,
    /// Product / part name, if present.
    pub name: Option<String>,
    /// Surface color (sRGB, 0..1), if present.
    pub color: Option<[f32; 3]>,
    /// Opacity (0..1) when the file makes the part translucent.
    pub opacity: Option<f32>,
    /// Colours of single faces (index into the shape's faces, sRGB 0..1)
    /// where the file gives them; they override `color`.
    pub face_colors: Vec<(usize, [f32; 3])>,
    /// Names the file gives the shape's solids (STEP's MANIFOLD_SOLID_BREP): (solid index in the shape, the file's
    /// body it came from, name); two solids of one body are its pieces.
    pub solid_names: Vec<(usize, u32, String)>,
    /// Colours the file gives the shape's solids (solid index, sRGB 0..1): each solid's part colour once split
    /// ([`split_connected_pieces`]); a part of one solid takes it as its colour.
    pub solid_colors: Vec<(usize, [f32; 3])>,
}

/// Imported parts with each solid, and each solid's pieces meeting at no edge, a part of its own, coloured as the part
/// and named after it, a split solid's pieces "<part>__<solid>" (live2 q-step-twopiece: one STEP solid "Two pieces" of
/// two separate blocks in "Part 2" imports as two solid parts "Part 2__Two pieces"), a body of several solids' parts
/// after their solids (live: Mac-mini-2024.step's product "root" of solids "Main" and "Fan"), or "Part 1"… when they
/// have no names (live import-fidelity-1123: usbc); a part that can't be split stays whole.
pub fn split_connected_pieces(parts: Vec<ImportedShape>) -> Vec<ImportedShape> {
    let mut out = Vec::with_capacity(parts.len());
    for p in parts {
        let Ok(r) = ffi::connected_pieces(p.shape.raw()) else {
            out.push(uniform_faces_colored(one_solid_colored(p)));
            continue;
        };
        let pieces = list_to_vec(&r.shapes);
        if pieces.len() < 2 {
            out.push(uniform_faces_colored(one_solid_colored(p)));
            continue;
        }
        let several_solids = r.piece_solid.iter().any(|s| Some(s) != r.piece_solid.first());
        for (k, shape) in pieces.into_iter().enumerate() {
            let face_colors = p.face_colors.iter().filter(|(f, _)| r.face_piece.get(*f) == Some(&(k as u32))).filter_map(|(f, c)| r.face_index.get(*f).map(|&i| (i as usize, *c))).collect();
            // A piece of a solid split here, or of a file body that came in as several solids.
            let solid = r.piece_solid.get(k).map(|&s| s as usize);
            let named = p.solid_names.iter().find(|(i, ..)| Some(*i) == solid);
            let split = r.piece_solid.iter().filter(|&&s| Some(s as usize) == solid).count() > 1
                || named.is_some_and(|(_, body, _)| p.solid_names.iter().filter(|(_, b, _)| b == body).count() > 1);
            let name = match (named.map(|(.., n)| n), &p.name) {
                (Some(s), Some(n)) if split => Some(format!("{n}__{s}")),
                (Some(s), _) if split || several_solids => Some(s.clone()),
                (None, n) if several_solids => solid.map(|s| format!("Part {}", s + 1)).or(n.clone()),
                (_, n) => n.clone(),
            };
            let color = solid.and_then(|s| p.solid_colors.iter().find(|(i, _)| *i == s)).map(|(_, c)| *c).or(p.color);
            out.push(uniform_faces_colored(ImportedShape { shape, name, color, face_colors, solid_names: Vec::new(), solid_colors: Vec::new(), ..p.clone() }));
        }
    }
    out
}

/// A part whose every face has the same colour of its own: that is the part's colour, with no face colours (live
/// import-fidelity-1123: train-joe's and usbc's solids, every face overridden).
fn uniform_faces_colored(p: ImportedShape) -> ImportedShape {
    let Some(&(_, c)) = p.face_colors.first() else { return p };
    if p.face_colors.len() != p.shape.count(crate::ShapeType::Face) || p.face_colors.iter().any(|(_, f)| *f != c) {
        return p;
    }
    ImportedShape { color: Some(c), face_colors: Vec::new(), ..p }
}

/// A part of one solid with a colour of its own: that is the part's colour.
fn one_solid_colored(p: ImportedShape) -> ImportedShape {
    match p.solid_colors.as_slice() {
        [(0, c)] => ImportedShape { color: Some(*c), solid_colors: Vec::new(), ..p },
        _ => p,
    }
}

/// The solid colours of shape `i` of an import.
fn solid_colors_of(r: &ffi::StepImport, i: usize) -> Vec<(usize, [f32; 3])> {
    (0..r.solid_color_part.len()).filter(|&k| r.solid_color_part[k] as usize == i).map(|k| (r.solid_color_index[k] as usize, [r.solid_colors[3 * k], r.solid_colors[3 * k + 1], r.solid_colors[3 * k + 2]])).collect()
}

/// The solid names of shape `i` of an import.
fn solid_names_of(r: &ffi::StepImport, i: usize) -> Vec<(usize, u32, String)> {
    (0..r.solid_part.len()).filter(|&k| r.solid_part[k] as usize == i).map(|k| (r.solid_index[k] as usize, r.solid_body[k], r.solid_names[k].clone())).collect()
}

/// The face colours of shape `i` of an import.
fn face_colors_of(r: &ffi::StepImport, i: usize) -> Vec<(usize, [f32; 3])> {
    (0..r.face_part.len())
        .filter(|&k| r.face_part[k] as usize == i)
        .map(|k| (r.face_index[k] as usize, [r.face_colors[3 * k], r.face_colors[3 * k + 1], r.face_colors[3 * k + 2]]))
        .collect()
}

/// Read a STEP file. Assemblies are flattened into one entry per part
/// instance (with its placement applied), carrying names and colors when
/// available (STEPCAFControl / XCAF). Shapes are converted to `unit`.
pub fn read_step(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    let r = ck(ffi::read_step(path_str(path)?))?;
    step_shapes(&r, 1.0 / unit.mm_per_unit())?.into_iter().map(|p| merged_faces(p, true)).collect()
}

/// A STEP reader's shapes (OCCT millimetres) in `unit`, with names and colours.
/// The imported shapes scaled by `f` (to the caller's unit).
fn step_shapes(r: &ffi::StepImport, f: f64) -> Result<Vec<ImportedShape>> {
    let shapes = list_to_vec(&r.shapes);
    shapes
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            let name = r.names.get(i).filter(|n| !n.is_empty()).cloned();
            let color = (r.has_color.get(i).copied().unwrap_or(false))
                .then(|| [r.colors[3 * i], r.colors[3 * i + 1], r.colors[3 * i + 2]]);
            Ok(ImportedShape { shape: scaled(&s, f)?, name, color, opacity: r.opacity.get(i).copied().filter(|&o| o < 1.0), face_colors: face_colors_of(r, i), solid_names: solid_names_of(r, i), solid_colors: solid_colors_of(r, i) })
        })
        .collect()
}

/// A STEP assembly: the root product's name, its distinct parts and its
/// placed instances (see [`read_step_assembly`]).
pub type StepAssembly = (String, Vec<ImportedShape>, Vec<PvzInstance>);

/// A STEP file whose root product is an assembly: the root's name, its
/// distinct parts (each in its own coordinates, in `unit`) and every placed
/// leaf instance (file order, metres). `None` for any other STEP file
/// (single parts, several top-level products).
pub fn read_step_assembly(path: &Path, unit: LengthUnit) -> Result<Option<StepAssembly>> {
    Ok(read_step_assembly_nested(path, unit)?.map(|(a, _)| a))
}

/// A STEP assembly's subassemblies (live request 1742): each definition's
/// name and direct children, and the root's direct children.
#[derive(Clone, Debug, Default)]
pub struct StepNesting {
    pub subs: Vec<String>,
    /// (owner: None the root, else a `subs` index; the child).
    pub children: Vec<(Option<usize>, NestChild)>,
}

/// A direct child of an assembly: a part ([`StepAssembly`]'s index) or a
/// subassembly (a [`StepNesting::subs`] index), placed in its owner.
#[derive(Clone, Debug)]
pub struct NestChild {
    pub part: Option<usize>,
    pub sub: Option<usize>,
    pub name: String,
    pub transform: glam::DMat4,
}

/// [`read_step_assembly`] with its subassembly tree (empty `subs` when it
/// has none).
pub fn read_step_assembly_nested(path: &Path, unit: LengthUnit) -> Result<Option<(StepAssembly, StepNesting)>> {
    let t = ck(ffi::read_step_tree(path_str(path)?))?;
    if t.instances.is_empty() {
        return Ok(None);
    }
    let nesting = nesting_of(&t);
    // OCCT reads STEP in millimetres.
    let t0 = std::time::Instant::now();
    let parts = step_shapes(&t.parts, 1.0 / unit.mm_per_unit())?.into_iter().map(|p| merged_faces(p, true)).collect::<Result<Vec<_>>>()?;
    if std::env::var_os("NOSHAPE_IMPORT_TIMING").is_some() {
        eprintln!("  step tree scale: {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
    }
    Ok(Some(((t.root.clone(), parts, pvz_instances_of(&t.instances)), nesting)))
}

/// A tree reader's subassemblies and direct children.
fn nesting_of(t: &ffi::StepTree) -> StepNesting {
    let at = |t: &[f64]| glam::DMat4::from_cols_array(&[t[0], t[4], t[8], 0.0, t[1], t[5], t[9], 0.0, t[2], t[6], t[10], 0.0, t[3], t[7], t[11], 1.0]);
    StepNesting {
        subs: t.sub_names.iter().map(|n| n.to_string()).collect(),
        children: t
            .nest
            .iter()
            .filter(|c| c.transform.len() == 12)
            .map(|c| (usize::try_from(c.owner).ok(), NestChild { part: usize::try_from(c.part).ok(), sub: usize::try_from(c.sub).ok(), name: c.name.clone(), transform: at(&c.transform) }))
            .collect(),
    }
}

/// An IGES file's shapes as parts, named and coloured through OCCT's XDE
/// reader (each placed instance of a shared shape on its own; see
/// [`read_iges_assembly`]), in `unit`.
pub fn read_iges_parts(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    let t = ck(ffi::read_iges_tree(path_str(path)?))?;
    if t.instances.is_empty() && !t.parts.names.is_empty() {
        return step_shapes(&t.parts, 1.0 / unit.mm_per_unit())?.into_iter().map(|p| merged_faces(sewn_closed(p, unit), true)).collect();
    }
    // Shared shapes placed (a subfigure placed twice, studios' asm2-twice.igs): each placement of each solid a part of
    // its own, a subfigure's solids named in its definition's order.
    if !t.instances.is_empty() {
        let parts = step_shapes(&t.parts, 1.0 / unit.mm_per_unit())?;
        let tree = std::fs::read(path).ok().and_then(|text| iges_subfigures(&String::from_utf8_lossy(&text)));
        let mut placed = Vec::new();
        for i in pvz_instances_of(&t.instances) {
            let Some(p) = parts.get(i.part) else { continue };
            let mut m = i.transform;
            m.w_axis = (m.w_axis.truncate() * (1000.0 / unit.mm_per_unit())).extend(1.0);
            let shape = p.shape.transformed(&crate::Transform::Matrix(m))?;
            let solids = shape.solids();
            let names = tree.as_ref().and_then(|t| t.members_matching(p.name.as_deref(), solids.len())).filter(|_| solids.len() > 1);
            let Some(names) = names else {
                placed.push(merged_faces(ImportedShape { shape, name: p.name.clone(), color: p.color, opacity: p.opacity, face_colors: p.face_colors.clone(), solid_names: p.solid_names.clone(), solid_colors: p.solid_colors.clone() }, true)?);
                continue;
            };
            for (shape, name) in solids.into_iter().zip(names) {
                placed.push(merged_faces(ImportedShape { shape, name: Some(name), color: p.color, opacity: p.opacity, face_colors: Vec::new(), solid_names: Vec::new(), solid_colors: Vec::new() }, true)?);
            }
        }
        if !placed.is_empty() {
            return Ok(placed);
        }
    }
    Ok(vec![merged_faces(sewn_closed(ImportedShape { shape: read_iges(path, unit)?, name: None, color: None, opacity: None, face_colors: Vec::new(), solid_names: Vec::new(), solid_colors: Vec::new() }, unit), true)?])
}

/// A part of loose faces that close (an IGES of trimmed surfaces without MSBO: Onshape's "compatibility mode" export)
/// sewn into its solids, as live imports it (exchange batch 1, 11-20: housing 1 solid of 36 faces, duct 4 solids); one
/// that doesn't close all round is kept as it is (a surface model stays its surfaces).
fn sewn_closed(p: ImportedShape, unit: LengthUnit) -> ImportedShape {
    if !p.shape.solids().is_empty() || p.shape.count(crate::ShapeType::Face) < 2 {
        return p;
    }
    // (10 µm: the file's surfaces meet within its own tolerance.)
    let Ok(r) = crate::sew_closing(std::slice::from_ref(&p.shape), 0.01 / unit.mm_per_unit()) else { return p };
    let in_solids: usize = r.shape.solids().iter().map(|s| s.count(crate::ShapeType::Face)).sum();
    if in_solids == 0 || in_solids != r.shape.count(crate::ShapeType::Face) {
        return p;
    }
    ImportedShape { shape: r.shape, face_colors: Vec::new(), solid_names: Vec::new(), solid_colors: Vec::new(), ..p }
}

/// A STEP or IGES part's faces on one plane merged, as Onshape imports them (its Parasolid import doesn't: a sheet metal
/// model's coplanar walls, cf-sheet-metal-model-plus: 54 faces, live's import 30), with `periodic` (IGES, whose writers
/// split a periodic face: live's pulley read 16 faces for 9) also those on one cylinder, cone, sphere or torus. Its face
/// colours follow their faces.
fn merged_faces(mut p: ImportedShape, periodic: bool) -> Result<ImportedShape> {
    let t0 = std::time::Instant::now();
    // (A face coloured as its part has no colour of its own: pulley02-maxwell's IGES gives all 16 faces the part's.)
    let own = |c: &[f32; 3]| p.color.is_none_or(|pc| pc.iter().zip(c).any(|(a, b)| (a - b).abs() > 1e-4));
    let styled: Vec<u32> = p.face_colors.iter().filter(|(_, c)| own(c)).map(|&(f, _)| f as u32).collect();
    let m = ck(ffi::merge_same_surface_faces(p.shape.raw(), periodic, &styled))?;
    p.face_colors = p.face_colors.iter().filter_map(|(f, c)| m.face_map.get(*f).filter(|&&k| k != u32::MAX).map(|&k| (k as usize, *c))).collect();
    p.face_colors.sort_by_key(|(f, _)| *f);
    p.face_colors.dedup_by_key(|(f, _)| *f);
    p.shape = Shape::from_ptr(m.shape);
    if std::env::var_os("NOSHAPE_IMPORT_TIMING").is_some() {
        eprintln!("  faces on one surface merged: {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
    }
    split_touching_loops(p)
}

/// A part's faces whose loops touch split into the areas they bound, as live's import makes them (its Parasolid face
/// has no loops touching but at a shared vertex: shell corpus 1b21da33's step ring, 2 faces); face colours follow.
fn split_touching_loops(mut p: ImportedShape) -> Result<ImportedShape> {
    let Ok(r) = split_touching_faces(&p.shape) else { return Ok(p) };
    if r.shape.count(crate::ShapeType::Face) == p.shape.count(crate::ShapeType::Face) {
        return Ok(p);
    }
    p.face_colors = p.face_colors.iter().flat_map(|&(f, c)| r.history.modified(0, crate::ShapeType::Face, f as u32).into_iter().map(move |k| (k as usize, c))).collect();
    p.face_colors.sort_by_key(|(f, _)| *f);
    p.face_colors.dedup_by_key(|(f, _)| *f);
    p.shape = r.shape;
    Ok(p)
}

/// `shape`'s faces whose loops touch (one loop's vertices inside another's edges, closing a ring) split into the areas
/// they bound, the edges they touch split on their other faces too; `shape` itself when none does, or the split isn't
/// one valid shape.
pub fn split_touching_faces(shape: &Shape) -> Result<crate::OpResult> {
    Ok(crate::OpResult::from_ffi(ck(ffi::op_split_touching_loops(shape.raw()))?))
}

/// An IGES file's subfigure tree (live 2511 (3): Onshape writes a subassembly as a subfigure definition, type 308, of
/// its parts' solids, placed by an instance, type 408): its parts as [`read_iges_parts`] reads them (placed; a
/// subfigure's compound split into its solids), each solid matched to its part by name, and the tree, every child at
/// its place (identity). The root's name is empty
/// (IGES names no product: live shows the sender's product id, an Onshape shortcoming). `None` without subfigures or
/// when a solid can't be matched (an instanced solid: one part per placement).
pub fn read_iges_assembly_nested(path: &Path, unit: LengthUnit) -> Result<Option<(StepAssembly, StepNesting)>> {
    let text = std::fs::read(path).map_err(|e| KernelError::Io(format!("could not read IGES file {}: {e}", path.display())))?;
    let Some(tree) = iges_subfigures(&String::from_utf8_lossy(&text)) else { return Ok(None) };
    // A subfigure the file places more than once: the reader's assembly holds it once, as a compound, with a placement
    // per instance.
    if let Some((_, protos, instances)) = read_iges_assembly(path, unit)? {
        return Ok(iges_placed_tree(&tree, protos, &instances));
    }
    // The reader keeps a placed subfigure as one compound named after its first solid: its solids are the parts,
    // named in the definition's order.
    let mut parts = Vec::new();
    for part in read_iges_parts(path, unit)? {
        let solids = part.shape.solids();
        let members = tree.subs.iter().enumerate().map(|(k, _)| tree.children.iter().filter(|(o, _)| *o == Some(k)).filter_map(|(_, c)| if let IgesChild::Solid(n) = c { Some(n.clone()) } else { None }).collect::<Vec<_>>()).find(|m| m.len() == solids.len() && m.first() == part.name.as_ref());
        match members {
            Some(names) if solids.len() > 1 => {
                for (shape, name) in solids.into_iter().zip(names) {
                    parts.push(ImportedShape { shape, name: Some(name), color: part.color, opacity: part.opacity, face_colors: Vec::new(), solid_names: Vec::new(), solid_colors: Vec::new() });
                }
            }
            _ => parts.push(part),
        }
    }
    let part_of = |name: &str| {
        let mut hits = parts.iter().enumerate().filter(|(_, p)| p.name.as_deref() == Some(name)).map(|(i, _)| i);
        match (hits.next(), hits.next()) {
            (Some(i), None) => Some(i),
            _ => None,
        }
    };
    let mut children = Vec::new();
    for (owner, child) in &tree.children {
        let (part, sub) = match child {
            IgesChild::Solid(name) => match part_of(name) {
                Some(p) => (Some(p), None),
                None => return Ok(None),
            },
            IgesChild::Sub(s) => (None, Some(*s)),
        };
        let name = match (part, sub) {
            (Some(p), _) => parts[p].name.clone().unwrap_or_default(),
            (_, Some(s)) => tree.subs[s].clone(),
            _ => String::new(),
        };
        children.push((*owner, NestChild { part, sub, name, transform: glam::DMat4::IDENTITY }));
    }
    Ok(Some(((String::new(), parts, Vec::new()), StepNesting { subs: tree.subs, children })))
}

/// [`read_iges_assembly_nested`] for a file whose subfigures are placed more than once: each prototype that is a
/// subfigure's compound split into its solids (in the definition's coordinates, named in its order), the top's
/// children at their placements. `None` for subfigures inside subfigures or a prototype that matches nothing.
fn iges_placed_tree(tree: &IgesTree, protos: Vec<ImportedShape>, instances: &[PvzInstance]) -> Option<(StepAssembly, StepNesting)> {
    if tree.children.iter().any(|(o, c)| o.is_some() && matches!(c, IgesChild::Sub(_))) {
        return None;
    }
    let members = |k: usize| tree.children.iter().filter(|(o, _)| *o == Some(k)).filter_map(|(_, c)| if let IgesChild::Solid(n) = c { Some(n.clone()) } else { None }).collect::<Vec<_>>();
    enum Proto {
        Part(usize),
        Sub(usize),
    }
    let (mut parts, mut kinds, mut children) = (Vec::new(), Vec::new(), Vec::new());
    for proto in protos {
        let solids = proto.shape.solids();
        let sub = (0..tree.subs.len()).find(|&k| {
            let m = members(k);
            m.len() == solids.len() && m.first() == proto.name.as_ref()
        });
        match sub {
            Some(k) if solids.len() > 1 => {
                for (shape, name) in solids.into_iter().zip(members(k)) {
                    children.push((Some(k), NestChild { part: Some(parts.len()), sub: None, name: name.clone(), transform: glam::DMat4::IDENTITY }));
                    parts.push(ImportedShape { shape, name: Some(name), color: proto.color, opacity: proto.opacity, face_colors: Vec::new(), solid_names: Vec::new(), solid_colors: Vec::new() });
                }
                kinds.push(Proto::Sub(k));
            }
            _ => {
                kinds.push(Proto::Part(parts.len()));
                parts.push(proto);
            }
        }
    }
    for inst in instances {
        let child = match kinds.get(inst.part)? {
            Proto::Part(p) => NestChild { part: Some(*p), sub: None, name: parts[*p].name.clone().unwrap_or_default(), transform: inst.transform },
            Proto::Sub(k) => NestChild { part: None, sub: Some(*k), name: tree.subs[*k].clone(), transform: inst.transform },
        };
        children.push((None, child));
    }
    Some(((String::new(), parts, Vec::new()), StepNesting { subs: tree.subs.clone(), children }))
}

/// A child in an IGES subfigure tree: a solid (by the name its part gets) or a subfigure definition.
enum IgesChild {
    Solid(String),
    Sub(usize),
}

/// The subfigure definitions (308) of an IGES file, named, and the children of the top (independent solids and
/// subfigure instances, 408) and of each definition. `None` when the file places no subfigure.
struct IgesTree {
    subs: Vec<String>,
    children: Vec<(Option<usize>, IgesChild)>,
}

impl IgesTree {
    /// The solid names of the subfigure whose definition holds `count` solids, the first named `first`.
    fn members_matching(&self, first: Option<&str>, count: usize) -> Option<Vec<String>> {
        (0..self.subs.len()).map(|k| self.children.iter().filter(|(o, _)| *o == Some(k)).filter_map(|(_, c)| if let IgesChild::Solid(n) = c { Some(n.clone()) } else { None }).collect::<Vec<_>>()).find(|m| m.len() == count && m.first().map(String::as_str) == first)
    }
}

fn iges_subfigures(text: &str) -> Option<IgesTree> {
    // Directory entries: two 80-column lines each, "D" in column 73; parameters by their entry's number.
    let lines: Vec<&str> = text.lines().filter(|l| l.len() >= 73).collect();
    let section = |l: &str| l.as_bytes()[72];
    let field = |l: &str, k: usize| l.get(k * 8..k * 8 + 8).unwrap_or("").trim().to_string();
    let d: Vec<&str> = lines.iter().copied().filter(|l| section(l) == b'D').collect();
    struct Entry {
        kind: u32,
        independent: bool,
        label: String,
    }
    let mut entries: std::collections::BTreeMap<usize, Entry> = Default::default();
    for (k, pair) in d.chunks(2).enumerate() {
        let [a, b] = pair else { break };
        let status = field(a, 8);
        // Status digits: blank, subordinate, use, hierarchy; "00" subordinate is independent.
        let subordinate = status.len() >= 6 && status[status.len() - 6..status.len() - 4] != *"00";
        entries.insert(2 * k + 1, Entry { kind: field(a, 0).parse().unwrap_or(0), independent: !subordinate, label: field(b, 7) });
    }
    if !entries.values().any(|e| e.kind == 408 && e.independent) {
        return None;
    }
    let mut params: std::collections::BTreeMap<usize, String> = Default::default();
    for l in lines.iter().filter(|l| section(l) == b'P') {
        let Ok(de) = l.get(64..72).unwrap_or("").trim().parse::<usize>() else { continue };
        params.entry(de).or_default().push_str(l.get(..64).unwrap_or(""));
    }
    let fields = |de: usize| iges_params(params.get(&de).map(String::as_str).unwrap_or(""));
    // A solid's part name, as the reader gives it: its label, else " DE" and its entry number in 9 columns.
    let solid = |de: usize, e: &Entry| if e.label.is_empty() { format!(" DE{de:>9}") } else { e.label.clone() };
    let mut tree = IgesTree { subs: Vec::new(), children: Vec::new() };
    let mut defs: std::collections::BTreeMap<usize, usize> = Default::default();
    // A subfigure definition's index, its children read the first time.
    fn def_of(de: usize, tree: &mut IgesTree, defs: &mut std::collections::BTreeMap<usize, usize>, entries: &std::collections::BTreeMap<usize, Entry>, fields: &dyn Fn(usize) -> Vec<String>, solid: &dyn Fn(usize, &Entry) -> String, depth: usize) -> Option<usize> {
        if let Some(&k) = defs.get(&de) {
            return Some(k);
        }
        if depth > 32 || entries.get(&de)?.kind != 308 {
            return None;
        }
        let f = fields(de);
        let k = tree.subs.len();
        defs.insert(de, k);
        let name = f.get(2).cloned().filter(|n| !n.is_empty()).unwrap_or_else(|| entries[&de].label.clone());
        tree.subs.push(if name.is_empty() { format!("Assembly {}", k + 1) } else { name });
        let n: usize = f.get(3).and_then(|n| n.parse().ok()).unwrap_or(0);
        for member in f.iter().skip(4).take(n).filter_map(|x| x.parse::<usize>().ok()) {
            let Some(e) = entries.get(&member) else { continue };
            match e.kind {
                186 => tree.children.push((Some(k), IgesChild::Solid(solid(member, e)))),
                408 => {
                    let def = fields(member).get(1).and_then(|x| x.parse::<usize>().ok());
                    if let Some(s) = def.and_then(|def| def_of(def, tree, defs, entries, fields, solid, depth + 1)) {
                        tree.children.push((Some(k), IgesChild::Sub(s)));
                    }
                }
                _ => {}
            }
        }
        Some(k)
    }
    for (&de, e) in entries.iter().filter(|(_, e)| e.independent) {
        match e.kind {
            186 => tree.children.push((None, IgesChild::Solid(solid(de, e)))),
            408 => {
                let def = fields(de).get(1).and_then(|x| x.parse::<usize>().ok());
                if let Some(s) = def.and_then(|def| def_of(def, &mut tree, &mut defs, &entries, &fields, &solid, 0)) {
                    tree.children.push((None, IgesChild::Sub(s)));
                }
            }
            _ => {}
        }
    }
    Some(tree)
}

/// An IGES entity's parameters ("308,1,4HName,2,211,317;"): split at commas up to the semicolon, Hollerith strings
/// ("4HName") read as their text.
fn iges_params(data: &str) -> Vec<String> {
    let b = data.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i > start && i < b.len() && b[i] == b'H' {
            let n: usize = data[start..i].parse().unwrap_or(0);
            let text = data.get(i + 1..(i + 1 + n).min(data.len())).unwrap_or("");
            out.push(text.to_string());
            i = (i + 1 + n).min(b.len());
        } else {
            while i < b.len() && b[i] != b',' && b[i] != b';' {
                i += 1;
            }
            out.push(data[start..i].trim().to_string());
        }
        if i < b.len() && b[i] == b';' {
            break;
        }
        i += 1;
    }
    out
}

/// An IGES file whose roots are shared shapes placed (subfigure instances,
/// as Onshape exports an assembly): its sending product id, distinct parts
/// (named and coloured, in `unit`) and placed instances (file order,
/// metres). `None` for files of separate shapes.
pub fn read_iges_assembly(path: &Path, unit: LengthUnit) -> Result<Option<StepAssembly>> {
    let t = ck(ffi::read_iges_tree(path_str(path)?))?;
    if t.instances.is_empty() {
        return Ok(None);
    }
    let parts = step_shapes(&t.parts, 1.0 / unit.mm_per_unit())?.into_iter().map(|p| merged_faces(p, true)).collect::<Result<Vec<_>>>()?;
    Ok(Some((t.root.clone(), parts, pvz_instances_of(&t.instances))))
}

/// A Parasolid transmit file (.x_t / .x_b) holding an assembly: the top
/// assembly's name, its distinct bodies (each in its own coordinates, in
/// `unit`) and every placed body instance (file order, metres). `None` for
/// files of bodies only.
pub fn read_parasolid_assembly(path: &Path, unit: LengthUnit) -> Result<Option<StepAssembly>> {
    Ok(read_parasolid_assembly_nested(path, unit)?.map(|(a, _)| a))
}

/// [`read_parasolid_assembly`] with its subassembly tree (live 2511 (2): a Parasolid assembly splits as a STEP one).
pub fn read_parasolid_assembly_nested(path: &Path, unit: LengthUnit) -> Result<Option<(StepAssembly, StepNesting)>> {
    let t = ck(ffi::read_parasolid_tree(path_str(path)?))?;
    if t.instances.is_empty() {
        return Ok(None);
    }
    // Parasolid is in metres (as `read_parasolid`; qa XT-ASM-SCALE: the
    // parts came in 1000× too small).
    Ok(Some(((t.root.clone(), step_shapes(&t.parts, 1e3 / unit.mm_per_unit())?, pvz_instances_of(&t.instances)), nesting_of(&t))))
}

/// A shape to export with optional name and color.
#[derive(Debug, Clone)]
pub struct ExportShape {
    pub shape: Shape,
    pub name: Option<String>,
    pub color: Option<[f32; 3]>,
}

/// Write shapes (one product each, with names and colors) to a STEP AP214
/// file. Shapes are in `unit`; the file is written in millimeters.
pub fn write_step(path: &Path, shapes: &[ExportShape], unit: LengthUnit) -> Result<()> {
    write_step_with(path, shapes, unit, &StepOptions::default())
}

/// STEP application protocol written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepSchema {
    /// OCCT's default (AP214 IS).
    #[default]
    Default,
    Ap242,
    Ap214,
    Ap203,
}

/// Options of [`write_step_with`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StepOptions {
    pub schema: StepSchema,
    /// Length unit of the file (None: millimetres).
    pub file_unit: Option<LengthUnit>,
    /// Each shape's MBD (index = shape), written as AP242 semantic PMI.
    pub pmi: Vec<Option<PartPmi>>,
    /// Every surface written as a B-surface (Preprocessing "… and convert all surfaces to b-surfaces").
    pub all_bsurfaces: bool,
    /// Each shape's face colours (index = shape; then face index, `TopExp::MapShapes` order; sRGB 0..1), written as
    /// overriding styled items on the faces (live: an imported part's face colours survive export and re-import).
    pub face_colors: Vec<Vec<Option<[f32; 3]>>>,
    /// Each shape's face names (as `face_colors`; live: a face appearance's name on its face).
    pub face_names: Vec<Vec<Option<String>>>,
}

/// A part's MBD for STEP AP242 as Onshape writes it (live 1746: CAx-IF
/// semantic PMI with tessellated presentation): datums and dimensions on its
/// faces (1-based face indices of the shape as given, `TopExp::MapShapes`
/// order).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartPmi {
    pub datums: Vec<PmiDatum>,
    pub dims: Vec<PmiDimension>,
}

/// A datum: its faces and letter.
#[derive(Clone, Debug, PartialEq)]
pub struct PmiDatum {
    pub faces: Vec<u32>,
    pub letter: String,
    pub presentation: Option<PmiPresentation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PmiKind {
    /// Distance between `a` and `b`.
    Distance,
    /// Distance between two axes ("linear distance centre").
    AxisDistance,
    /// Angle between `a` and `b`.
    Angle,
    Radius,
    Diameter,
}

/// A dimension: its faces, value (metres, or radians for angles), the
/// tolerance's lower / upper deviations (same units, signed), the decimal
/// places shown, and `name` (Onshape's "RADIUS.<id>").
#[derive(Clone, Debug, PartialEq)]
pub struct PmiDimension {
    pub kind: PmiKind,
    pub a: Vec<u32>,
    pub b: Vec<u32>,
    pub value: f64,
    pub tolerance: Option<(f64, f64)>,
    pub name: String,
    pub precision: u32,
    pub presentation: Option<PmiPresentation>,
}

/// How an annotation is drawn (metres): its plane (origin, normal, x
/// direction), filled triangles (text, arrowheads; 3 points each) and line
/// segments (2 points each); `label` is Onshape's ("linear dimension",
/// "radial dimension", "angular dimension", "datum").
#[derive(Clone, Debug, PartialEq)]
pub struct PmiPresentation {
    pub label: String,
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub x: [f64; 3],
    pub triangles: Vec<[f64; 3]>,
    pub lines: Vec<[f64; 3]>,
}

/// A STEP file's semantic PMI as OCCT's XDE reads it back (an independent
/// reader, for round trips): "datum A faces 1", "dim <type> <value> tol
/// <lower> <upper> faces <n>+<m>".
pub fn read_step_pmi(path: &Path) -> Result<Vec<String>> {
    Ok(ck(ffi::read_step_pmi(path_str(path)?))?.into_iter().map(|s| s.to_string()).collect())
}

/// [`write_step`] with the schema and the file's length unit.
pub fn write_step_with(path: &Path, shapes: &[ExportShape], unit: LengthUnit, opts: &StepOptions) -> Result<()> {
    let t = std::time::Instant::now();
    let parts = step_parts(shapes, unit, opts)?;
    if std::env::var_os("NOSHAPE_EXPORT_TIMING").is_some() {
        eprintln!("export stage step: OCCT per part {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    }
    let file_name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let t = std::time::Instant::now();
    let text = crate::step_out::write(&parts, &file_name, &step_timestamp(), step_schema(opts))?;
    if std::env::var_os("NOSHAPE_EXPORT_TIMING").is_some() {
        eprintln!("export stage step: layout {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    }
    std::fs::write(path, text).map_err(|e| KernelError::Io(format!("could not write STEP file {}: {e}", path.display())))
}

/// A placed part of an assembly written by [`write_step_assembly`]: the
/// index of its part and its placement (`unit`).
#[derive(Debug, Clone, Copy)]
pub struct StepInstance {
    pub part: usize,
    pub transform: glam::DMat4,
}

/// Write an assembly as STEP the way Onshape exports an Assembly: the root
/// product `root`, each part (in its own coordinates, `unit`) once as a
/// component, and each instance placing one (live qa4 r4 s5).
pub fn write_step_assembly(path: &Path, root: &str, parts: &[ExportShape], instances: &[StepInstance], unit: LengthUnit, opts: &StepOptions) -> Result<()> {
    let written = step_parts(parts, unit, opts)?;
    let to_m = unit.mm_per_unit() * 1e-3;
    let placed: Vec<crate::step_out::AsmInstance> = instances
        .iter()
        .map(|i| {
            let m = i.transform;
            let row = |r: usize| [m.x_axis[r], m.y_axis[r], m.z_axis[r], m.w_axis[r] * to_m];
            crate::step_out::AsmInstance { part: i.part, transform: [row(0), row(1), row(2)] }
        })
        .collect();
    let file_name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let text = crate::step_out::write_assembly(root, &written, &placed, &file_name, &step_timestamp(), step_schema(opts))?;
    std::fs::write(path, text).map_err(|e| KernelError::Io(format!("could not write STEP file {}: {e}", path.display())))
}

fn step_schema(opts: &StepOptions) -> crate::step_out::Schema {
    match opts.schema {
        StepSchema::Ap214 => crate::step_out::Schema::Ap214,
        StepSchema::Ap203 => crate::step_out::Schema::Ap203,
        _ => crate::step_out::Schema::Ap242,
    }
}

fn step_timestamp() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    crate::step_out::timestamp(now)
}

/// Each shape written by OCCT on its own (Onshape's layout is rebuilt from
/// those), with its name and colour.
fn step_parts(shapes: &[ExportShape], unit: LengthUnit, opts: &StepOptions) -> Result<Vec<crate::step_out::Part>> {
    let f = unit.mm_per_unit();
    let mut v = Vec::with_capacity(shapes.len());
    for s in shapes {
        v.push(scaled(&s.shape, f)?);
    }
    let schema = match opts.schema {
        // Onshape's default.
        StepSchema::Default | StepSchema::Ap242 => 1,
        StepSchema::Ap214 => 2,
        StepSchema::Ap203 => 3,
    };
    // UnitsMethods_LengthUnit codes.
    let file_unit = match opts.file_unit {
        None => 0,
        Some(LengthUnit::Inch) => 1,
        Some(LengthUnit::Millimeter) => 2,
        Some(LengthUnit::Foot) => 4,
        Some(LengthUnit::Meter) => 6,
        Some(LengthUnit::Centimeter) => 10,
        // Not an OCCT unit: written in feet, then turned into yards (io.cpp).
        Some(LengthUnit::Yard) => 100,
    };
    // Onshape's layout (live G47): OCCT writes each part's geometry in metres
    // (Onshape's unit without custom units), the file is rebuilt from those.
    let file_unit = if file_unit == 0 { 6 } else { file_unit };
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tmp_file = || std::env::temp_dir().join(format!("noshape-step-{}-{}.step", std::process::id(), SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    // OCCT's text read back (NOSHAPE_STEP_KEEP_OCCT=1 keeps its file:
    // debugging the relayout).
    let read_back = |tmp: &Path, written: Result<()>| -> Result<std::rc::Rc<crate::step_out::Occt>> {
        let text = written.and_then(|_| std::fs::read_to_string(tmp).map_err(|e| KernelError::Io(e.to_string())));
        if std::env::var_os("NOSHAPE_STEP_KEEP_OCCT").is_none() {
            let _ = std::fs::remove_file(tmp);
        }
        crate::step_out::Occt::parse(&text?)
    };
    // MBD: AP242 only (AP214 / AP203 carry none, live 1746), written by the
    // layout rewrite (step_out.rs).
    let pmi_of = |i: usize| opts.pmi.get(i).cloned().flatten().filter(|_| opts.schema != StepSchema::Ap214 && opts.schema != StepSchema::Ap203);
    let face_styles = |i: usize| opts.face_colors.get(i).cloned().unwrap_or_default();
    let face_names = |i: usize| opts.face_names.get(i).cloned().unwrap_or_default();
    let name_of = |i: usize| shapes[i].name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Part {}", i + 1));
    let mut parts: Vec<Option<crate::step_out::Part>> = (0..v.len()).map(|_| None).collect();
    // All parts in one OCCT call (a call per part cost 0.7 ms each: 1.4 s of
    // 2.0 s writing 2000 parts), each its own product named by its index.
    let tmp = tmp_file();
    let tokens: Vec<String> = (0..v.len()).map(|i| format!("noshape-part-{i}")).collect();
    let occt = read_back(&tmp, ck(ffi::write_step(&vec_to_list(&v), &tokens, &[], &[], path_str(&tmp)?, schema, file_unit, opts.all_bsurfaces)))?;
    let sdrs = occt.sdrs_by_product();
    for (i, t) in tokens.iter().enumerate() {
        // A shape OCCT merged with another (the same shape twice) is written
        // on its own below.
        if let Some(&sdr) = sdrs.get(t) {
            parts[i] = Some(crate::step_out::Part { name: name_of(i), color: shapes[i].color, face_colors: face_styles(i), face_names: face_names(i), occt: occt.clone(), sdr, pmi: pmi_of(i) });
        }
    }
    for (i, sh) in v.iter().enumerate() {
        if parts[i].is_some() {
            continue;
        }
        let tmp = tmp_file();
        let occt = read_back(&tmp, ck(ffi::write_step(&vec_to_list(std::slice::from_ref(sh)), &[], &[], &[], path_str(&tmp)?, schema, file_unit, opts.all_bsurfaces)))?;
        let sdr = occt.sdr()?;
        parts[i] = Some(crate::step_out::Part { name: name_of(i), color: shapes[i].color, face_colors: face_styles(i), face_names: face_names(i), occt, sdr, pmi: pmi_of(i) });
    }
    Ok(parts.into_iter().flatten().collect())
}

/// Convenience: write plain shapes to STEP.
pub fn write_step_shapes(path: &Path, shapes: &[Shape], unit: LengthUnit) -> Result<()> {
    let v: Vec<ExportShape> = shapes
        .iter()
        .map(|s| ExportShape { shape: s.clone(), name: None, color: None })
        .collect();
    write_step(path, &v, unit)
}

/// Read an IGES file into one shape (converted to `unit`).
pub fn read_iges(path: &Path, unit: LengthUnit) -> Result<Shape> {
    let s = Shape::from_res(ffi::read_iges(path_str(path)?))?;
    scaled(&s, 1.0 / unit.mm_per_unit())
}

/// Straight edges as lines: Onshape's Import › IGES postprocessing ("repairs linear edge translation"). Each edge whose
/// curve isn't a line but runs straight between its vertices within `tol` (the shape's length unit) becomes a line, its
/// faces' p-curves refitted; the shape unchanged when that doesn't check valid.
pub fn straighten_edges(shape: &Shape, tol: f64) -> Result<Shape> {
    Shape::from_res(ffi::straighten_edges(shape.raw(), tol))
}

/// Chained edges (in order, each sharing a vertex with the next) as one edge: their curves concatenated into one
/// B-spline (an intersection curve OCCT's section returned in pieces).
pub fn concat_edges(edges: &[Shape]) -> Result<Shape> {
    Shape::from_res(ffi::concat_edges(&crate::shape::vec_to_list(edges)))
}

/// Edges where two planes, or a plane and a B-spline extrusion, meet rebuilt exact (OCCT's approximated intersections lie
/// up to 3e-5 m off their faces; an exported file's reader refits them, PS-INEXACT-INTERSECTION-EDGES), their vertices
/// moved onto the exact ends; the shape unchanged when nothing is rebuilt or the result doesn't check valid.
pub fn exact_edges(shape: &Shape) -> Result<Shape> {
    Shape::from_res(ffi::exact_edges(shape.raw()))
}

/// Read an STL (ASCII or binary) or OBJ mesh whose coordinates are in
/// `file_unit` (mesh files carry no unit) as a shape in meters: one
/// planar face per triangle in a connected shell (a solid when closed).
/// Meshes with at most `merge_limit` triangles get coplanar neighbours
/// merged into larger faces.
pub fn read_mesh(path: &Path, file_unit: LengthUnit, merge_limit: u32) -> Result<Shape> {
    let s = Shape::from_res(ffi::read_mesh(path_str(path)?, merge_limit))?;
    scaled(&s, file_unit.mm_per_unit() * 1e-3)
}

/// Write shapes to an IGES (BRep mode) file in millimeters.
pub fn write_iges(path: &Path, shapes: &[Shape], unit: LengthUnit) -> Result<()> {
    let parts: Vec<ExportShape> = shapes.iter().map(|s| ExportShape { shape: s.clone(), name: None, color: None }).collect();
    write_iges_parts(path, &parts, unit)
}

/// Write parts to an IGES (BRep mode) file in millimeters, named and
/// coloured as Onshape's (entity labels, Color Definitions).
pub fn write_iges_parts(path: &Path, parts: &[ExportShape], unit: LengthUnit) -> Result<()> {
    write_iges_parts_as(path, parts, unit, false)
}

/// [`write_iges_parts`], with `trimmed` its faces as Trimmed Surfaces (144) and no Manifold Solid (Export › "Use
/// compatibility mode for surfaces and curves").
pub fn write_iges_parts_as(path: &Path, parts: &[ExportShape], unit: LengthUnit, trimmed: bool) -> Result<()> {
    let f = unit.mm_per_unit();
    let v = parts.iter().map(|p| scaled(&p.shape, f)).collect::<Result<Vec<_>>>()?;
    let l = vec_to_list(&v);
    let (names, colours) = names_colours(parts);
    ck(ffi::write_iges(&l, &names, &colours, path_str(path)?, "Noshape", crate::VERSION, trimmed))
}

/// The Parasolid versions the Export dialog offers, newest first (Onshape's
/// list), and 12.0 (the schema the XT Format Reference documents).
pub const PARASOLID_VERSIONS: [&str; 26] = ["38.1", "37.1", "37.0", "36.0", "35.1", "34.1", "34.0", "33.1", "33.0", "32.1", "32.0", "31.1", "31.0", "30.1", "30.0", "29.1", "29.0", "28.1", "28.0", "27.1", "27.0", "26.1", "26.0", "25.1", "25.0", "12.0"];

/// Write shapes to a Parasolid transmit file, one body each: text (.x_t) or
/// neutral binary (.x_b), in the latest version (38.1, Onshape's "Use latest
/// version"). Shapes are in `unit`; Parasolid files are in meters.
pub fn write_parasolid(path: &Path, shapes: &[Shape], unit: LengthUnit, binary: bool) -> Result<()> {
    write_parasolid_version(path, shapes, unit, binary, PARASOLID_VERSIONS[0])
}

/// Write an assembly as IGES the way Onshape exports one (live 1755): each
/// part once (named and coloured, in its own coordinates, `unit`) as a
/// subfigure definition, placed by a subfigure instance per instance.
pub fn write_iges_assembly(path: &Path, parts: &[ExportShape], instances: &[StepInstance], unit: LengthUnit) -> Result<()> {
    let f = unit.mm_per_unit();
    let v = parts.iter().map(|p| scaled(&p.shape, f)).collect::<Result<Vec<_>>>()?;
    let (names, colours) = names_colours(parts);
    let l = vec_to_list(&v);
    let part: Vec<u32> = instances.iter().map(|i| i.part as u32).collect();
    let tf: Vec<f64> = instances
        .iter()
        .flat_map(|i| {
            let m = i.transform;
            (0..3).flat_map(move |r| [m.x_axis[r], m.y_axis[r], m.z_axis[r], m.w_axis[r] * f])
        })
        .collect();
    ck(ffi::write_iges_assembly(&l, &names, &colours, &part, &tf, path_str(path)?, "Noshape", crate::VERSION))
}

/// Write an assembly as a Parasolid text file the way Onshape exports an
/// Assembly (live samples/dx-nist-assembly.x_t, dx-asm-xt-<v>.x_t): the
/// root named `root`, each part once in its own coordinates (`unit`, with
/// its name and colour), placed by its instances, in Parasolid version
/// `version` (one of [`PARASOLID_VERSIONS`]).
pub fn write_parasolid_assembly(path: &Path, root: &str, parts: &[ExportShape], instances: &[StepInstance], unit: LengthUnit, version: &str) -> Result<()> {
    let f = unit.mm_per_unit() * 1e-3;
    let v = parts.iter().map(|p| scaled(&p.shape, f)).collect::<Result<Vec<_>>>()?;
    let (names, colours) = names_colours(parts);
    let l = vec_to_list(&v);
    let part: Vec<u32> = instances.iter().map(|i| i.part as u32).collect();
    let tf: Vec<f64> = instances
        .iter()
        .flat_map(|i| {
            let m = i.transform;
            (0..3).flat_map(move |r| [m.x_axis[r], m.y_axis[r], m.z_axis[r], m.w_axis[r] * f])
        })
        .collect();
    ck(ffi::write_parasolid_assembly(&l, &names, &colours, root, &part, &tf, path_str(path)?, version, &format!("Noshape {}", crate::VERSION)))
}

/// [`write_parasolid`] in Parasolid version `version` (one of
/// [`PARASOLID_VERSIONS`]): the body in that version's node layouts, as
/// Onshape writes each version (live G36).
pub fn write_parasolid_version(path: &Path, shapes: &[Shape], unit: LengthUnit, binary: bool, version: &str) -> Result<()> {
    let f = unit.mm_per_unit() * 1e-3;
    let v = shapes.iter().map(|s| scaled(s, f)).collect::<Result<Vec<_>>>()?;
    let l = vec_to_list(&v);
    ck(ffi::write_parasolid(&l, &[], &[], path_str(path)?, binary, version, &format!("Noshape {}", crate::VERSION)))
}

/// Parasolid's bare binary (`B`, little-endian, as Windows writers such as Cadenas PARTsolutions write vendor parts;
/// XT-B3-BINARY-TRANSMIT). Onshape's export writes the neutral binary ([`write_parasolid`]); the reader's tests write
/// this one.
pub fn write_parasolid_bare(path: &Path, shapes: &[Shape], unit: LengthUnit) -> Result<()> {
    let f = unit.mm_per_unit() * 1e-3;
    let v = shapes.iter().map(|s| scaled(s, f)).collect::<Result<Vec<_>>>()?;
    let l = vec_to_list(&v);
    ck(ffi::write_parasolid_bare(&l, path_str(path)?, PARASOLID_VERSIONS[0], &format!("Noshape {}", crate::VERSION)))
}

/// [`write_parasolid_version`] of named, coloured parts (sRGB 0–1): Onshape
/// writes them as SDL/TYSA_NAME and SDL/TYSA_COLOUR_2 attributes, which
/// imports read back (qa ASM-XT-ROUNDTRIP-NAMES).
pub fn write_parasolid_parts(path: &Path, parts: &[ExportShape], unit: LengthUnit, binary: bool, version: &str) -> Result<()> {
    let f = unit.mm_per_unit() * 1e-3;
    let v = parts.iter().map(|p| scaled(&p.shape, f)).collect::<Result<Vec<_>>>()?;
    let l = vec_to_list(&v);
    let (names, colours) = names_colours(parts);
    ck(ffi::write_parasolid(&l, &names, &colours, path_str(path)?, binary, version, &format!("Noshape {}", crate::VERSION)))
}

/// Parts' names ("" when none) and colours (3 per part, NaN when none).
fn names_colours(parts: &[ExportShape]) -> (Vec<String>, Vec<f64>) {
    let names = parts.iter().map(|p| p.name.clone().unwrap_or_default()).collect();
    let colours = parts.iter().flat_map(|p| p.color.map(|c| c.map(f64::from)).unwrap_or([f64::NAN; 3])).collect();
    (names, colours)
}

/// Write shapes to an ACIS save file (.sat, version 7.0), one body each, in
/// millimetres. Shapes are in `unit`.
pub fn write_acis(path: &Path, shapes: &[Shape], unit: LengthUnit) -> Result<()> {
    let f = unit.mm_per_unit();
    // Seam pieces joined before scaling: the scaled copy keeps one curve of a seam edge on the face's surface.
    let v = shapes.iter().map(|s| scaled(&Shape::from_res(ffi::shape_seam_pieces_joined(s.raw()))?, f)).collect::<Result<Vec<_>>>()?;
    let l = vec_to_list(&v);
    ck(ffi::write_acis(&l, path_str(path)?))
}

/// Write shapes to a Rhino .3dm file (one named Brep each, millimetres).
/// `version` is the Rhino version (2..8; 0 = the newest openNURBS writes).
/// Needs a kernel built with openNURBS (OPENNURBS_ROOT): CI and releases are.
pub fn write_rhino(path: &Path, shapes: &[ExportShape], unit: LengthUnit, version: u32) -> Result<()> {
    let f = unit.mm_per_unit();
    let v = shapes.iter().map(|s| scaled(&s.shape, f)).collect::<Result<Vec<_>>>()?;
    let names: Vec<String> = shapes.iter().map(|s| s.name.clone().unwrap_or_default()).collect();
    let l = vec_to_list(&v);
    ck(ffi::write_rhino(&l, &names, path_str(path)?, version))
}

/// Number of Breps in a .3dm file, each checked with openNURBS' validity test
/// (an error names the first invalid one).
pub fn rhino_brep_count(path: &Path) -> Result<u32> {
    ck(ffi::rhino_valid_breps(path_str(path)?))
}

/// Write shapes to a JT file (JT 9.5 like Onshape's: per part a triangle mesh in
/// millimetres and the exact B-rep as an embedded Parasolid body). Shapes are in `unit`.
pub fn write_jt(path: &Path, shapes: &[ExportShape], unit: LengthUnit) -> Result<()> {
    let f = unit.mm_per_unit() * 1e-3;
    let v = shapes.iter().map(|s| scaled(&s.shape, f)).collect::<Result<Vec<_>>>()?;
    let names: Vec<String> = shapes.iter().map(|s| s.name.clone().unwrap_or_default()).collect();
    let l = vec_to_list(&v);
    ck(ffi::write_jt(&l, &names, path_str(path)?))
}

/// Write shapes to a PTC Creo View .pvz file, laid out like Onshape's (one part
/// each: per-face mesh and exact B-rep, in metres). Shapes are in `unit`.
pub fn write_pvz(path: &Path, shapes: &[ExportShape], unit: LengthUnit) -> Result<()> {
    let f = unit.mm_per_unit() * 1e-3;
    let v = shapes.iter().map(|s| scaled(&s.shape, f)).collect::<Result<Vec<_>>>()?;
    let names: Vec<String> = shapes.iter().map(|s| s.name.clone().unwrap_or_default()).collect();
    let l = vec_to_list(&v);
    ck(ffi::write_pvz(&l, &names, path_str(path)?))
}

/// Read a PTC Creo View .pvz file as Onshape imports it: mesh bodies only
/// ([`Shape::is_mesh`]), a compound per placed part instance holding its
/// closed solid and/or open pieces (shells). Returned in `unit` (the file is
/// in metres).
pub fn read_pvz(path: &Path, unit: LengthUnit) -> Result<Shape> {
    let s = Shape::from_res(ffi::read_pvz(path_str(path)?))?;
    scaled(&s, 1e3 / unit.mm_per_unit())
}

/// A 3MF file's build items as Onshape imports them: a mesh part each, named by its object, never joined nor made
/// another's hollow (live meshparts-1119 / meshcheck-1119: overlapping or enclosed, a part each, in file order), in metres.
pub fn read_3mf_parts(path: &Path) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_3mf_parts(path_str(path)?))?, LengthUnit::Meter)
}

/// Mesh parts read one per group (an OBJ's groups) as Onshape imports them: a part each, never joined nor made
/// another's hollow (live meshparts-1119, meshcheck-1119).
pub fn mesh_group_parts(parts: &[Shape]) -> Result<Vec<Shape>> {
    let list = ck(ffi::mesh_group_parts_of(&vec_to_list(parts)))?;
    Ok(list_to_vec(&list))
}

/// A .pvz file's distinct parts as mesh bodies, each in its own
/// coordinates and named like its first instance, in Onshape's order (the
/// part files' numbers, highest first), in `unit`. See [`read_pvz_instances`]
/// for where they are placed.
pub fn read_pvz_parts(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_pvz_parts(path_str(path)?))?, unit)
}

/// A placed part instance of a .pvz file.
#[derive(Clone, Debug)]
pub struct PvzInstance {
    /// Index into [`read_pvz_parts`].
    pub part: usize,
    pub name: String,
    /// Placement in the file, metres.
    pub transform: glam::DMat4,
}

/// A .pvz file's part instances (product tree order) and the tree's root
/// name ("RootAssembly").
pub fn read_pvz_instances(path: &Path) -> Result<(String, Vec<PvzInstance>)> {
    let list = ck(ffi::read_pvz_instances(path_str(path)?))?;
    let root = list.first().map(|i| i.root.clone()).unwrap_or_default();
    let instances = pvz_instances_of(&list);
    Ok((root, instances))
}

/// Placed instances from the reader's row-major 3 x 4 placements (metres).
fn pvz_instances_of(list: &[ffi::PvzInstance]) -> Vec<PvzInstance> {
    list.iter()
        .map(|i| {
            let t = &i.transform;
            let m = glam::DMat4::from_cols_array(&[t[0], t[4], t[8], 0.0, t[1], t[5], t[9], 0.0, t[2], t[6], t[10], 0.0, t[3], t[7], t[11], 1.0]);
            PvzInstance { part: i.part as usize, name: i.name.clone(), transform: m }
        })
        .collect()
}

/// Read an STL or OBJ file as Onshape imports it: mesh bodies (a compound of
/// a solid per closed piece, the pieces inside it its cavities, and a shell
/// per open piece). Coordinates are
/// in `file_unit` (mesh files carry none); returned in meters.
/// 3MF, glTF and GLB files carry their units: they come in millimetres, so
/// pass [`LengthUnit::Millimeter`] for them.
pub fn read_mesh_bodies(path: &Path, file_unit: LengthUnit) -> Result<Shape> {
    let s = Shape::from_res(ffi::read_mesh_bodies(path_str(path)?))?;
    scaled(&s, file_unit.mm_per_unit() * 1e-3)
}

/// Read a Parasolid transmit file (.x_t / .x_b, any version with an embedded
/// schema, and schema 12006/13006 files) as Onshape imports it: every part
/// (assembly instances placed) with its name and colour, in `unit`.
pub fn read_parasolid_parts(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_parasolid_parts(path_str(path)?))?, unit)
}

/// Read a Rhino .3dm file as Onshape imports it (openNURBS builds only):
/// Breps as solids/surfaces, meshes as mesh bodies, curves as wires, blocks
/// placed; each with its name and colour, in `unit`.
pub fn read_rhino_parts(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_rhino_parts_ffi(path_str(path)?))?, unit)
}

/// Read an ACIS .sat / .sab file (any version, and ShapeManager files) as
/// Onshape imports it: every body with its name and colour, in `unit`, its
/// faces on one surface merged as live's STEP / IGES / ACIS imports do
/// (c2-sm-louver's live.sat: 50 faces a louver for its Parasolid's 56).
/// Analytic geometry exactly; spline surfaces and curves from the B-spline
/// data the file stores with them.
pub fn read_acis_parts(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_sat_parts_ffi(path_str(path)?))?, unit)?.into_iter().map(|p| merged_faces(p, true)).collect()
}

/// Read a JT file through its exact geometry, the XT B-rep segments (JT 8–10;
/// zlib or LZMA/XZ compressed): every part with its name, in `unit`. Files
/// with tessellation only fail; parts come unplaced.
pub fn read_jt_parts(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_jt_parts_ffi(path_str(path)?))?, unit)
}

/// Read a native CAD part file as Onshape's translators do, from the exact
/// geometry it embeds: SolidWorks .sldprt (2009 and later), Solid Edge
/// .par/.psm and NX .prt (Parasolid), Inventor .ipt (ShapeManager); every
/// part with its name and colour, in `unit`.
pub fn read_native_parts(path: &Path, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_native_parts_ffi(path_str(path)?))?, unit)
}

/// Read a native part file in one of its configurations (a SOLIDWORKS
/// configuration id, as an assembly's component names it).
pub fn read_native_parts_configuration(path: &Path, unit: LengthUnit, configuration: Option<i32>) -> Result<Vec<ImportedShape>> {
    imported(ck(ffi::read_native_parts_config_ffi(path_str(path)?, configuration.unwrap_or(-1)))?, unit)
}

/// One component of a native assembly.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeComponent {
    /// The parent sub-assembly (index into the list), `None` at the top.
    pub parent: Option<usize>,
    /// Component name ("Shaft") and instance number (Shaft-1).
    pub name: String,
    pub number: u32,
    /// The referenced file's name ("Shaft.SLDPRT").
    pub file: String,
    pub configuration: String,
    pub configuration_id: Option<i32>,
    /// Placement in its parent, metres.
    pub transform: glam::DMat4,
    pub suppressed: bool,
    pub hidden: bool,
    pub excluded_from_bom: bool,
    /// A sub-assembly (its components follow with `parent` = this).
    pub assembly: bool,
}

/// The components of a native assembly as a flattened tree: a SOLIDWORKS
/// assembly (.sldasm) in its active configuration, an Inventor assembly
/// (.iam; its documents looked up next to it, see
/// [`read_native_assembly_in`]) or a Solid Edge assembly (.asm).
pub fn read_native_assembly(path: &Path) -> Result<Vec<NativeComponent>> {
    let dir = path.parent().unwrap_or(Path::new("."));
    read_native_assembly_in(path, dir)
}

/// [`read_native_assembly`]; an Inventor assembly's documents are found by
/// their internal ids anywhere under `dir`, and each component's `file` is
/// its path relative to `dir`.
pub fn read_native_assembly_in(path: &Path, dir: &Path) -> Result<Vec<NativeComponent>> {
    let nodes = ck(ffi::read_native_tree_ffi(path_str(path)?, path_str(dir)?))?;
    Ok(nodes
        .into_iter()
        .map(|n| {
            // Row-vector matrix (p' = p M): its rows are glam's columns.
            let mut m = [0.0; 16];
            m.iter_mut().zip(n.transform.iter()).for_each(|(a, b)| *a = *b);
            let mut transform = glam::DMat4::from_cols_array(&m);
            if transform.w_axis.w.abs() > 1e-12 && (transform.w_axis.w - 1.0).abs() > 1e-12 {
                // The last element is a uniform scale.
                let s = transform.w_axis.w;
                transform = glam::DMat4::from_cols(transform.x_axis * s, transform.y_axis * s, transform.z_axis * s, glam::DVec4::new(transform.w_axis.x, transform.w_axis.y, transform.w_axis.z, 1.0));
            }
            NativeComponent {
                parent: usize::try_from(n.parent).ok(),
                name: n.name,
                number: n.number.max(1) as u32,
                file: n.file,
                configuration: n.configuration,
                configuration_id: (n.config_id >= 0).then_some(n.config_id),
                transform,
                suppressed: n.suppressed,
                hidden: n.hidden,
                excluded_from_bom: n.exclude_bom,
                assembly: n.assembly,
            }
        })
        .collect())
}

/// Extract a zip archive's top-level files into `dir`; returns every entry
/// name (entries in folders are listed but not extracted).
pub fn extract_zip(zip: &Path, dir: &Path) -> Result<Vec<String>> {
    Ok(ck(ffi::extract_zip_ffi(path_str(zip)?, path_str(dir)?))?.into_iter().collect())
}

/// Shapes in metres with names and colours, in `unit`.
fn imported(r: ffi::StepImport, unit: LengthUnit) -> Result<Vec<ImportedShape>> {
    let f = 1e3 / unit.mm_per_unit();
    list_to_vec(&r.shapes)
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            let name = r.names.get(i).filter(|n| !n.is_empty()).cloned();
            let color = (r.has_color.get(i).copied().unwrap_or(false)).then(|| [r.colors[3 * i], r.colors[3 * i + 1], r.colors[3 * i + 2]]);
            Ok(ImportedShape { shape: scaled(&s, f)?, name, color, opacity: r.opacity.get(i).copied().filter(|&o| o < 1.0), face_colors: face_colors_of(&r, i), solid_names: solid_names_of(&r, i), solid_colors: solid_colors_of(&r, i) })
        })
        .collect()
}

/// Read a Parasolid transmit file written by [`write_parasolid`] (schema
/// 12006, analytic and B-spline geometry) as a compound of bodies in `unit`.
pub fn read_parasolid(path: &Path, unit: LengthUnit) -> Result<Shape> {
    let s = Shape::from_res(ffi::read_parasolid(path_str(path)?))?;
    scaled(&s, 1e3 / unit.mm_per_unit())
}

/// Write a shape as BREP text file (without triangulation).
pub fn write_brep(shape: &Shape, path: &Path) -> Result<()> {
    ck(ffi::write_brep_file(shape.raw(), path_str(path)?))
}

/// Read a BREP text file.
pub fn read_brep(path: &Path) -> Result<Shape> {
    Shape::from_res(ffi::read_brep_file(path_str(path)?))
}

impl Shape {
    /// Serialize to BREP text (BRepTools::Write, no triangulation).
    pub fn to_brep_bytes(&self) -> Result<Vec<u8>> {
        ck(ffi::brep_to_bytes(self.raw()))
    }
    /// Deserialize BREP text.
    pub fn from_brep_bytes(bytes: &[u8]) -> Result<Shape> {
        Shape::from_res(ffi::brep_from_bytes(bytes))
    }
    /// Serialize to compact binary BREP (BinTools). Used for caching
    /// regenerated shapes; `with_triangles` also stores meshes.
    pub fn to_bin_bytes(&self, with_triangles: bool) -> Result<Vec<u8>> {
        ck(ffi::bin_to_bytes(self.raw(), with_triangles))
    }
    /// Deserialize binary BREP.
    pub fn from_bin_bytes(bytes: &[u8]) -> Result<Shape> {
        Shape::from_res(ffi::bin_from_bytes(bytes))
    }
}

/// STL output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StlFormat {
    #[default]
    Binary,
    Ascii,
}

fn tri_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0, 0.0, 0.0] }
}

/// Write a tessellation as STL.
pub fn write_stl_mesh(mesh: &Tessellation, path: &Path, format: StlFormat) -> Result<()> {
    let f = std::fs::File::create(path)?;
    let mut w = std::io::BufWriter::new(f);
    // (A round's end lies a rounding off its start at 0: one point here, two to a reader that joins equal ones.)
    let noise = mesh.noise();
    let at = |i: usize| mesh.positions[mesh.indices[i] as usize].map(|c| if c.abs() <= noise { 0.0 } else { c });
    let tri = |i: usize| (at(3 * i), at(3 * i + 1), at(3 * i + 2));
    let n = mesh.triangle_count();
    match format {
        StlFormat::Binary => {
            // An all-zero header, as Onshape's (live G35, qa4 s5).
            w.write_all(&[0u8; 80])?;
            w.write_all(&(n as u32).to_le_bytes())?;
            for i in 0..n {
                let (a, b, c) = tri(i);
                for v in [tri_normal(a, b, c), a, b, c] {
                    for x in v {
                        w.write_all(&x.to_le_bytes())?;
                    }
                }
                w.write_all(&[0, 0])?;
            }
        }
        // Onshape's text layout (live "api (10-25 b)"): one solid "Mesh",
        // 2 / 4 / 6 space indents, numbers in shortest form ("20", "-1"),
        // never "-0".
        StlFormat::Ascii => {
            let xyz = |v: [f32; 3]| format!("{} {} {}", v[0] + 0.0, v[1] + 0.0, v[2] + 0.0);
            writeln!(w, "solid Mesh")?;
            for i in 0..n {
                let (a, b, c) = tri(i);
                writeln!(w, "  facet normal {}", xyz(tri_normal(a, b, c)))?;
                writeln!(w, "    outer loop")?;
                for v in [a, b, c] {
                    writeln!(w, "      vertex {}", xyz(v))?;
                }
                writeln!(w, "    endloop")?;
                writeln!(w, "  endfacet")?;
            }
            writeln!(w, "endsolid Mesh")?;
        }
    }
    w.flush()?;
    Ok(())
}

/// Tessellate (linear deflection `deflection`, 0.5 rad angular) and write STL.
pub fn write_stl(shape: &Shape, path: &Path, deflection: f64, format: StlFormat) -> Result<()> {
    let m = tessellate(shape, deflection, 0.5, true)?;
    write_stl_mesh(&m, path, format)
}

/// Write a tessellation as Wavefront OBJ (one group per face, with normals).
/// Faces share the vertices where they meet (one `v` per position), each
/// keeping its own normals (`vn`), so edges stay sharp.
pub fn write_obj_mesh(mesh: &Tessellation, path: &Path) -> Result<()> {
    let f = std::fs::File::create(path)?;
    let mut w = std::io::BufWriter::new(f);
    writeln!(w, "# noshape-kernel OBJ export")?;
    let (positions, remap) = mesh.welded_positions();
    for p in &positions {
        writeln!(w, "v {} {} {}", p[0], p[1], p[2])?;
    }
    for n in &mesh.normals {
        writeln!(w, "vn {} {} {}", n[0], n[1], n[2])?;
    }
    for (fi, r) in mesh.faces.iter().enumerate() {
        if r.index_count == 0 {
            continue;
        }
        writeln!(w, "g face{fi}")?;
        for t in mesh.face_indices(fi).as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| remap[i as usize] + 1);
            if a == b || b == c || a == c {
                continue;
            }
            let [na, nb, nc] = t.map(|i| i + 1);
            writeln!(w, "f {a}//{na} {b}//{nb} {c}//{nc}")?;
        }
    }
    w.flush()?;
    Ok(())
}

/// Tessellate and write OBJ.
pub fn write_obj(shape: &Shape, path: &Path, deflection: f64) -> Result<()> {
    let m = tessellate(shape, deflection, 0.5, true)?;
    write_obj_mesh(&m, path)
}

/// A shape stored as OCCT's binary B-rep (no meshes): a persistent regeneration cache's bodies. Inside
/// [`with_shape_codec`] each shape is a number the codec gives it (a self-describing format such as JSON then carries
/// no B-rep); elsewhere, the bytes themselves. An empty shape is no bytes.
impl Serialize for Shape {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        if let Some(at) = CODEC.with(|c| c.borrow_mut().as_mut().map(|c| c.put(self))) {
            return s.serialize_u64(at.map_err(serde::ser::Error::custom)?);
        }
        let bytes = if self.is_null() { Vec::new() } else { self.to_bin_bytes(false).map_err(serde::ser::Error::custom)? };
        s.serialize_bytes(&bytes)
    }
}

impl<'de> Deserialize<'de> for Shape {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Shape, D::Error> {
        if CODEC.with(|c| c.borrow().is_some()) {
            let i = u64::deserialize(d)?;
            return CODEC.with(|c| c.borrow_mut().as_mut().map(|c| c.get(i))).unwrap_or_else(|| Err("no codec".into())).map_err(serde::de::Error::custom);
        }
        let bytes = serde_bytes_compat::deserialize(d)?;
        if bytes.is_empty() {
            return Ok(Shape::null());
        }
        Shape::from_bin_bytes(&bytes).map_err(serde::de::Error::custom)
    }
}

/// Where shapes go while (de)serializing inside [`with_shape_codec`]: each shape as a number.
pub trait ShapeCodec: std::any::Any {
    fn put(&mut self, shape: &Shape) -> std::result::Result<u64, String>;
    fn get(&mut self, at: u64) -> std::result::Result<Shape, String>;
}

thread_local! {
    static CODEC: std::cell::RefCell<Option<Box<dyn ShapeCodec>>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f` with shapes (de)serialized through `codec`; gives the codec back.
pub fn with_shape_codec<R>(codec: Box<dyn ShapeCodec>, f: impl FnOnce() -> R) -> (R, Box<dyn ShapeCodec>) {
    let before = CODEC.with(|c| c.borrow_mut().replace(codec));
    let r = f();
    let codec = CODEC.with(|c| std::mem::replace(&mut *c.borrow_mut(), before)).expect("the codec put in above");
    (r, codec)
}

/// What starts the bytes of a moved shape: then its unplaced shape's number (or hash), then its place. Pattern
/// instances read back so share one TShape again, hence one mesh (OCCT's own bytes start otherwise).
pub const MOVED: &[u8; 8] = b"NSMOVED1";

/// A table of the shapes' bytes: filled while serializing, read while deserializing. A shape is in it once.
#[derive(Default)]
struct BlobTable {
    blobs: Vec<Vec<u8>>,
    /// Shapes written, by [`Shape::hash_code`]; shapes read, by number.
    written: std::collections::HashMap<u64, Vec<(Shape, u64)>>,
    read: std::collections::HashMap<u64, Shape>,
}

impl ShapeCodec for BlobTable {
    fn put(&mut self, shape: &Shape) -> std::result::Result<u64, String> {
        let id = shape.hash_code();
        if let Some((_, at)) = self.written.get(&id).and_then(|v| v.iter().find(|(s, _)| s.is_equal(shape))) {
            return Ok(*at);
        }
        let text = |e: KernelError| e.to_string();
        let bytes = if shape.is_null() {
            Vec::new()
        } else if let Some((base, place)) = shape.split_place().map_err(text)? {
            let base = self.put(&base)?;
            [MOVED.as_slice(), &base.to_le_bytes(), &place.to_bin_bytes(false).map_err(text)?].concat()
        } else {
            shape.to_bin_bytes(false).map_err(text)?
        };
        self.blobs.push(bytes);
        let at = self.blobs.len() as u64 - 1;
        self.written.entry(id).or_default().push((shape.clone(), at));
        Ok(at)
    }
    fn get(&mut self, at: u64) -> std::result::Result<Shape, String> {
        if let Some(s) = self.read.get(&at) {
            return Ok(s.clone());
        }
        let bytes = self.blobs.get(at as usize).ok_or("no such shape")?;
        let text = |e: KernelError| e.to_string();
        let shape = if bytes.is_empty() {
            Shape::null()
        } else if let Some((base, place)) = bytes.strip_prefix(MOVED).and_then(|b| b.split_first_chunk::<8>()) {
            let (base, place) = (u64::from_le_bytes(*base), Shape::from_bin_bytes(place).map_err(text)?);
            // (Written before it: never itself.)
            if base >= at {
                return Err("no such shape".into());
            }
            self.get(base)?.at_place(&place).map_err(text)?
        } else {
            Shape::from_bin_bytes(bytes).map_err(text)?
        };
        self.read.insert(at, shape.clone());
        Ok(shape)
    }
}

/// Runs `f` with shapes (de)serialized as numbers into `blobs`: filled while serializing, read while deserializing.
/// Returns `f`'s result and the table.
pub fn with_shape_blobs<R>(blobs: Vec<Vec<u8>>, f: impl FnOnce() -> R) -> (R, Vec<Vec<u8>>) {
    let (r, codec) = with_shape_codec(Box::new(BlobTable { blobs, ..Default::default() }), f);
    // (Ours: the table back.)
    let any: Box<dyn std::any::Any> = codec;
    let table = any.downcast::<BlobTable>().map(|t| t.blobs).unwrap_or_default();
    (r, table)
}

/// Bytes as `serialize_bytes` wrote them, for formats that keep them as bytes (bincode) or as a sequence (JSON).
mod serde_bytes_compat {
    use serde::de::{Deserializer, SeqAccess, Visitor};

    struct Bytes;

    impl<'de> Visitor<'de> for Bytes {
        type Value = Vec<u8>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("bytes")
        }
        fn visit_bytes<E>(self, v: &[u8]) -> Result<Vec<u8>, E> {
            Ok(v.to_vec())
        }
        fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Vec<u8>, E> {
            Ok(v)
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<u8>, A::Error> {
            let mut out = Vec::new();
            while let Some(b) = seq.next_element::<u8>()? {
                out.push(b);
            }
            Ok(out)
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        d.deserialize_byte_buf(Bytes)
    }
}

