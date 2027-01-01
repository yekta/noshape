//! noshape's own Boolean (crates/brep) for the C++ side: `op_boolean` converts its inputs to flat
//! [`ffi::BrepBody`]s (cpp/rust_boolean.cpp), calls [`brep_boolean`], and builds the result's shapes and
//! history from the [`ffi::BrepResult`].

use crate::ffi::ffi::{self as raw, BrepBody, BrepResult, BrepSections, OcShapeList, OpOut};
use crate::{bool_corpus, BooleanOp, BooleanOptions, OpResult, Shape};
use noshape_brep::nurbs::{NurbsCurve, NurbsSurface};
use noshape_brep::{march, Body, Curve, Decline, Edge, Face, FacePair, Kind, Op, Origin, PCurve, Relation, SectionCurve, SectionSource, Solid, Surface, Use};
use std::collections::HashMap;
use std::cell::{Cell, RefCell};
use std::sync::{Mutex, OnceLock};

thread_local! {
    /// This thread's switch: None as NOSHAPE_BOOL_RUST says.
    static MODE: Cell<Option<bool>> = const { Cell::new(None) };
    /// A decline fails the Boolean instead of running OCCT (the replay's quick mode).
    static STRICT: Cell<bool> = const { Cell::new(false) };
    /// This thread's Booleans are a Shell's slab Boolean's ([`set_boolean_slab`]).
    static SLAB: Cell<bool> = const { Cell::new(false) };
    /// This thread's OCCT fuses run at once, not as a tree ([`set_boolean_no_tree`]).
    static NO_TREE: Cell<bool> = const { Cell::new(false) };
    /// This thread's switch of noshape's own sections ([`set_boolean_march`]): None as NOSHAPE_BOOL_MARCH says.
    static MARCH: Cell<Option<bool>> = const { Cell::new(None) };
    /// The pairs of faces this thread's last Boolean took noshape's own sections of ([`last_marched`]).
    static MARCHED: Cell<usize> = const { Cell::new(0) };
    /// The pairs of faces this thread's last Boolean asked the sections of ahead ([`last_ahead`]).
    static AHEAD: Cell<usize> = const { Cell::new(0) };
    /// The pairs this thread's last Boolean marched (or found it couldn't), kept for the next of the same arguments
    /// (a split's common and cut).
    static KEPT_MARCHED: RefCell<HashMap<FacePair, Option<Vec<march::Section>>>> = RefCell::new(HashMap::new());
}

/// How many pairs of faces this thread's last Boolean of noshape's asked the sections of ahead.
pub fn last_ahead() -> usize {
    AHEAD.with(|a| a.get())
}

/// Turns noshape's own sections of free-form faces (`march::own`'s pairs) on or off for this thread's Booleans
/// (`None`: as NOSHAPE_BOOL_MARCH says, on unless 0); off, OCCT's are taken for every pair.
pub fn set_boolean_march(on: Option<bool>) {
    MARCH.with(|m| m.set(on));
}

/// How many pairs of faces this thread's last Boolean of noshape's took noshape's own sections of.
pub fn last_marched() -> usize {
    MARCHED.with(|m| m.get())
}

/// With `on`, this thread's Booleans run noshape's own Boolean only: one it declines fails
/// (`last_rust_decline` says why) instead of running OCCT.
pub fn set_rust_boolean_only(on: bool) {
    STRICT.with(|s| s.set(on));
    set_rust_boolean(on.then_some(true));
}

pub(crate) fn brep_strict() -> bool {
    STRICT.with(|s| s.get())
}

/// With `on`, this thread's Booleans are run as a Shell's slab Boolean (quick_boolean's: one band, OCCT's with an
/// input of OCCT's nominal tolerance): the replay of a recorded one. (Each thread's own: a process's environment
/// read by every thread's Booleans gave another test's Boolean one band, and another result, mid-run.)
pub fn set_boolean_slab(on: bool) {
    SLAB.with(|s| s.set(on));
}

/// Whether this thread's Booleans are a slab Boolean's ([`set_boolean_slab`], or NOSHAPE_BOOL_SLAB for the process).
pub(crate) fn brep_slab() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    SLAB.with(|s| s.get()) || *ENV.get_or_init(|| std::env::var_os("NOSHAPE_BOOL_SLAB").is_some())
}

/// With `on`, this thread's OCCT fuses of many tools run at once, not as a tree (as quick_boolean's): the replay of
/// a recorded one.
pub fn set_boolean_no_tree(on: bool) {
    NO_TREE.with(|s| s.set(on));
}

/// Whether this thread's OCCT fuses run at once ([`set_boolean_no_tree`], or NOSHAPE_BOOL_NO_TREE for the process).
pub(crate) fn brep_no_tree() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    NO_TREE.with(|s| s.get()) || *ENV.get_or_init(|| std::env::var_os("NOSHAPE_BOOL_NO_TREE").is_some())
}

/// NOSHAPE_BOOL_FALLBACK=0: a Boolean noshape's own declines fails at once with the reason, OCCT's not run (with
/// noshape's on; the end state once it takes every case).
pub(crate) fn brep_no_fallback() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    brep_enabled() && *ENV.get_or_init(|| std::env::var("NOSHAPE_BOOL_FALLBACK").as_deref() == Ok("0"))
}

/// Turns noshape's own Boolean on or off for this thread's Booleans (`None`: as NOSHAPE_BOOL_RUST says,
/// on unless 0); the corpus replay compares it with OCCT.
pub fn set_rust_boolean(on: Option<bool>) {
    MODE.with(|m| m.set(on));
    brep_decline("not tried (an earlier path took it)");
}

/// This thread's Boolean and blend switches ([`set_rust_boolean`], [`set_rust_boolean_only`], [`set_boolean_slab`],
/// [`set_boolean_no_tree`], [`set_boolean_march`], [`set_rust_blend`]) and Part Studio settings (`set_legacy_*`),
/// packed for a thread it hands work to and waits for (OCCT's pool, boolean.cpp's noshape_pool_capture; a
/// regeneration's rayon jobs, [`crate::kernel_legacy`]). 0: all as a new thread has them. (A Shell's two quadric tries
/// on OCCT's pool: the one a worker took ran noshape's Boolean where the caller had set OCCT's, the result as the
/// scheduler picked: 44 faces against 28 on macOS and Windows CI, 12-12.)
pub(crate) fn brep_thread_settings() -> u32 {
    let tri = |o: Option<bool>| match o {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    };
    tri(MODE.with(|m| m.get()))
        | tri(MARCH.with(|m| m.get())) << 2
        | tri(BLEND_MODE.with(|m| m.get())) << 4
        | (STRICT.with(|s| s.get()) as u32) << 6
        | (SLAB.with(|s| s.get()) as u32) << 7
        | (NO_TREE.with(|s| s.get()) as u32) << 8
        | (crate::legacy_topology() as u32) << 9
        | (crate::legacy_blend_finish() as u32) << 10
        | (crate::legacy_rim_seams() as u32) << 11
        | (crate::legacy_blend_pairs() as u32) << 12
        | (crate::legacy_import_analytic() as u32) << 13
        | (crate::legacy_loft_path_seams() as u32) << 14
}

/// Sets this thread's switches to `s` (a [`brep_thread_settings`] of the thread whose work this one runs); returns
/// this thread's before.
pub(crate) fn set_brep_thread_settings(s: u32) -> u32 {
    let before = brep_thread_settings();
    let tri = |b: u32| match b & 3 {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    };
    MODE.with(|m| m.set(tri(s)));
    MARCH.with(|m| m.set(tri(s >> 2)));
    BLEND_MODE.with(|m| m.set(tri(s >> 4)));
    STRICT.with(|c| c.set(s >> 6 & 1 != 0));
    SLAB.with(|c| c.set(s >> 7 & 1 != 0));
    NO_TREE.with(|c| c.set(s >> 8 & 1 != 0));
    crate::set_legacy_topology(s >> 9 & 1 != 0);
    crate::set_legacy_blend_finish(s >> 10 & 1 != 0);
    crate::set_legacy_rim_seams(s >> 11 & 1 != 0);
    crate::set_legacy_blend_pairs(s >> 12 & 1 != 0);
    crate::set_legacy_import_analytic(s >> 13 & 1 != 0);
    crate::set_legacy_loft_path_seams(s >> 14 & 1 != 0);
    before
}

/// This thread's setting of [`set_rust_boolean`].
pub(crate) fn rust_boolean_mode() -> Option<bool> {
    MODE.with(|m| m.get())
}

pub(crate) fn brep_enabled() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    MODE.with(|m| m.get()).unwrap_or_else(|| *ENV.get_or_init(|| std::env::var("NOSHAPE_BOOL_RUST").as_deref() != Ok("0")))
}

thread_local! {
    static LAST_DECLINE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Why this thread's last call of noshape's own Boolean declined ("" when it didn't).
pub fn last_rust_decline() -> String {
    LAST_DECLINE.with(|c| c.borrow().clone())
}

pub(crate) fn brep_last_decline() -> String {
    last_rust_decline()
}

pub(crate) fn brep_decline(reason: &str) {
    LAST_DECLINE.with(|c| *c.borrow_mut() = reason.to_string());
}

fn v3(s: &[f64], i: usize) -> glam::DVec3 {
    glam::DVec3::new(s[i], s[i + 1], s[i + 2])
}

/// The NURBS curve or surface at `at` in `nurbs` (ffi::BrepBody::nurbs; the display mesher's too).
pub(crate) enum Nurbs {
    Curve(NurbsCurve),
    Surface(NurbsSurface),
}

pub(crate) fn nurbs_at(nurbs: &[f64], at: usize) -> Nurbs {
    let n = |i: usize| nurbs[at + i] as usize;
    let pts = |from: usize, count: usize| (0..count).map(|i| v3(nurbs, from + 3 * i)).collect::<Vec<_>>();
    if nurbs[at] == 0.0 {
        let (degree, nk, np, rational) = (n(2), n(3), n(4), n(5) == 1);
        let k0 = at + 6;
        let p0 = k0 + nk;
        let w0 = p0 + 3 * np;
        return Nurbs::Curve(NurbsCurve { degree, knots: nurbs[k0..p0].to_vec(), poles: pts(p0, np), weights: if rational { nurbs[w0..w0 + np].to_vec() } else { Vec::new() }, spans: Default::default() });
    }
    let (udegree, vdegree, nku, nkv, nu, nv, rational) = (n(1), n(2), n(3), n(4), n(5), n(6), n(7) == 1);
    let ku = at + 8;
    let kv = ku + nku;
    let p0 = kv + nkv;
    let w0 = p0 + 3 * nu * nv;
    Nurbs::Surface(NurbsSurface {
        udegree,
        vdegree,
        uknots: nurbs[ku..kv].to_vec(),
        vknots: nurbs[kv..p0].to_vec(),
        nu,
        nv,
        poles: pts(p0, nu * nv),
        weights: if rational { nurbs[w0..w0 + nu * nv].to_vec() } else { Vec::new() },
    })
}

/// The body noshape's own Boolean gets for `shape` (tests), or why there is none.
pub fn brep_body(shape: &Shape) -> Result<Body, String> {
    let mut b = BrepBody::default();
    let why = raw::brep_body_of(shape.raw(), &mut b);
    if why.is_empty() { Ok(body_of(&b)) } else { Err(why) }
}

fn body_of(b: &BrepBody) -> Body {
    let mut out = Body { vertices: (0..b.vertices.len() / 3).map(|i| v3(&b.vertices, 3 * i)).collect(), vertex_tol: b.vertex_tol.clone(), edge_tol: b.edge_tol.clone(), face_tol: b.face_tol.clone(), face_inner_edges: b.face_inner_edges.chunks(2).map(|x| [x[0], x[1]]).collect(), ..Default::default() };
    // NURBS curves by where they start in `b.nurbs`.
    let mut curves: HashMap<usize, u32> = HashMap::new();
    let mut curve_at = |out: &mut Body, at: usize| -> u32 {
        *curves.entry(at).or_insert_with(|| {
            let Nurbs::Curve(c) = nurbs_at(&b.nurbs, at) else { unreachable!() };
            out.nurbs_curves.push(c);
            out.nurbs_curves.len() as u32 - 1
        })
    };
    for (i, (e, c)) in b.edges.chunks(2).zip(b.curves.chunks(11)).enumerate() {
        let curve = match c[0] as u8 {
            0 => Curve::Line,
            1 => Curve::Circle { center: v3(c, 1), normal: v3(c, 4), xdir: v3(c, 7), radius: c[10] },
            3 if b.ellipse_minor.get(i).is_some_and(|&m| m > 0.0) => {
                Curve::Ellipse { center: v3(c, 1), normal: v3(c, 4), xdir: v3(c, 7), major: c[10], minor: b.ellipse_minor[i], faces: [(u32::MAX, u32::MAX); 2] }
            }
            5 => Curve::Nurbs { index: curve_at(&mut out, c[1] as usize), t0: c[2], t1: c[3] },
            _ => Curve::Degenerate,
        };
        out.edges.push(Edge { v: [e[0], e[1]], curve });
    }
    for f in 0..b.reversed.len() {
        let loops = (b.face_loops[f]..b.face_loops[f + 1])
            .map(|l| b.uses[b.loop_uses[l as usize] as usize..b.loop_uses[l as usize + 1] as usize].iter().map(|&u| Use { edge: u / 2, reversed: u % 2 == 1 }).collect())
            .collect();
        let s = &b.surfaces[12 * f..12 * f + 12];
        let surface = match s[0] as u8 {
            0 => Surface::Plane { origin: v3(s, 1), normal: v3(s, 4) },
            1 => Surface::Cylinder { origin: v3(s, 1), axis: v3(s, 4), xdir: v3(s, 7), radius: s[10] },
            3 => {
                let Nurbs::Surface(n) = nurbs_at(&b.nurbs, s[1] as usize) else { unreachable!() };
                out.nurbs_surfaces.push(n);
                Surface::Nurbs { index: out.nurbs_surfaces.len() as u32 - 1 }
            }
            // A torus or sphere: its frame's direction x × y, or minus that (the size's sign says).
            4 | 5 => {
                let (x, y) = (v3(s, 4), v3(s, 7));
                let zdir = x.cross(y) * s[10].signum();
                if s[0] as u8 == 4 {
                    Surface::Torus { origin: v3(s, 1), xdir: x, ydir: y, zdir, major: s[10].abs(), minor: s[11] }
                } else {
                    Surface::Sphere { origin: v3(s, 1), xdir: x, ydir: y, zdir, radius: s[10].abs() }
                }
            }
            6 => Surface::Extrusion { curve: curve_at(&mut out, s[1] as usize), dir: v3(s, 2) },
            7 => Surface::Revolution { curve: curve_at(&mut out, s[1] as usize), origin: v3(s, 2), axis: v3(s, 5) },
            _ => Surface::Cone { origin: v3(s, 1), axis: v3(s, 4), xdir: v3(s, 7), radius: s[10], angle: s[11] },
        };
        out.faces.push(Face { surface, reversed: b.reversed[f], loops });
    }
    for p in b.pcurves.chunks(6) {
        let curve = curve_at(&mut out, p[3] as usize);
        out.pcurves.push(PCurve { face: p[0] as u32, edge: p[1] as u32, second: p[2] != 0.0, curve, t0: p[4], t1: p[5] });
    }
    let shell = |h: usize| b.faces_of_shells[b.shell_faces[h] as usize..b.shell_faces[h + 1] as usize].to_vec();
    out.solids = (0..b.solid_shells.len().saturating_sub(1)).map(|s| Solid { shells: (b.solid_shells[s] as usize..b.solid_shells[s + 1] as usize).map(shell).collect() }).collect();
    out
}

/// `c` at the end of `nurbs` (ffi::BrepBody::nurbs); where it starts.
fn push_curve(nurbs: &mut Vec<f64>, c: &NurbsCurve) -> f64 {
    let at = nurbs.len() as f64;
    nurbs.extend([0.0, 3.0, c.degree as f64, c.knots.len() as f64, c.poles.len() as f64, if c.weights.is_empty() { 0.0 } else { 1.0 }]);
    nurbs.extend(&c.knots);
    nurbs.extend(c.poles.iter().flat_map(|p| [p.x, p.y, p.z]));
    nurbs.extend(&c.weights);
    at
}

fn flat(b: &Body, out: &mut BrepBody) {
    let xyz = |p: glam::DVec3| [p.x, p.y, p.z];
    out.vertices = b.vertices.iter().flat_map(|&p| xyz(p)).collect();
    out.vertex_tol = b.vertex_tol.clone();
    out.edge_tol = b.edge_tol.clone();
    out.edges = b.edges.iter().flat_map(|e| e.v).collect();
    out.ellipse_minor = b.edges.iter().map(|e| if let Curve::Ellipse { minor, .. } = e.curve { minor } else { 0.0 }).collect();
    for e in &b.edges {
        match e.curve {
            Curve::Line => out.curves.extend([0.0; 11]),
            Curve::Degenerate => {
                out.curves.push(2.0);
                out.curves.extend([0.0; 10]);
            }
            Curve::Circle { center, normal, xdir, radius } => {
                out.curves.push(1.0);
                out.curves.extend(xyz(center).into_iter().chain(xyz(normal)).chain(xyz(xdir)));
                out.curves.push(radius);
            }
            Curve::Ellipse { center, normal, xdir, major, .. } => {
                out.curves.push(3.0);
                out.curves.extend(xyz(center).into_iter().chain(xyz(normal)).chain(xyz(xdir)));
                out.curves.push(major);
            }
            Curve::Hyperbola { center, normal, xdir, major, .. } => {
                out.curves.push(4.0);
                out.curves.extend(xyz(center).into_iter().chain(xyz(normal)).chain(xyz(xdir)));
                out.curves.push(major);
            }
            Curve::Parabola { center, normal, xdir, focal, .. } => {
                out.curves.push(6.0);
                out.curves.extend(xyz(center).into_iter().chain(xyz(normal)).chain(xyz(xdir)));
                out.curves.push(focal);
            }
            Curve::Nurbs { index, t0, t1 } => {
                let at = push_curve(&mut out.nurbs, &b.nurbs_curves[index as usize]);
                out.curves.extend([5.0, at, t0, t1]);
                out.curves.extend([0.0; 7]);
            }
        }
    }
    out.face_loops = vec![0];
    out.loop_uses = vec![0];
    for f in &b.faces {
        match f.surface {
            Surface::Plane { origin, normal } => {
                out.surfaces.push(0.0);
                out.surfaces.extend(xyz(origin).into_iter().chain(xyz(normal)).chain([0.0; 5]));
            }
            Surface::Cylinder { origin, axis, xdir, radius } => {
                out.surfaces.push(1.0);
                out.surfaces.extend(xyz(origin).into_iter().chain(xyz(axis)).chain(xyz(xdir)));
                out.surfaces.extend([radius, 0.0]);
            }
            Surface::Cone { origin, axis, xdir, radius, angle } => {
                out.surfaces.push(2.0);
                out.surfaces.extend(xyz(origin).into_iter().chain(xyz(axis)).chain(xyz(xdir)));
                out.surfaces.extend([radius, angle]);
            }
            Surface::Torus { origin, xdir, ydir, zdir, major, minor } => {
                let h = if xdir.cross(ydir).dot(zdir) > 0.0 { 1.0 } else { -1.0 };
                out.surfaces.push(4.0);
                out.surfaces.extend(xyz(origin).into_iter().chain(xyz(xdir)).chain(xyz(ydir)));
                out.surfaces.extend([h * major, minor]);
            }
            Surface::Sphere { origin, xdir, ydir, zdir, radius } => {
                let h = if xdir.cross(ydir).dot(zdir) > 0.0 { 1.0 } else { -1.0 };
                out.surfaces.push(5.0);
                out.surfaces.extend(xyz(origin).into_iter().chain(xyz(xdir)).chain(xyz(ydir)));
                out.surfaces.extend([h * radius, 0.0]);
            }
            Surface::Extrusion { curve, dir } => {
                let at = push_curve(&mut out.nurbs, &b.nurbs_curves[curve as usize]);
                out.surfaces.extend([6.0, at]);
                out.surfaces.extend(xyz(dir));
                out.surfaces.extend([0.0; 7]);
            }
            Surface::Revolution { curve, origin, axis } => {
                let at = push_curve(&mut out.nurbs, &b.nurbs_curves[curve as usize]);
                out.surfaces.extend([7.0, at]);
                out.surfaces.extend(xyz(origin).into_iter().chain(xyz(axis)));
                out.surfaces.extend([0.0; 4]);
            }
            Surface::Nurbs { index } => {
                let s = &b.nurbs_surfaces[index as usize];
                let at = out.nurbs.len() as f64;
                out.nurbs.extend([1.0, s.udegree as f64, s.vdegree as f64, s.uknots.len() as f64, s.vknots.len() as f64, s.nu as f64, s.nv as f64, if s.weights.is_empty() { 0.0 } else { 1.0 }]);
                out.nurbs.extend(s.uknots.iter().chain(&s.vknots));
                out.nurbs.extend(s.poles.iter().flat_map(|&p| xyz(p)));
                out.nurbs.extend(&s.weights);
                out.surfaces.extend([3.0, at]);
                out.surfaces.extend([0.0; 10]);
            }
        }
        out.reversed.push(f.reversed);
        for l in &f.loops {
            out.uses.extend(l.iter().map(|u| u.edge * 2 + u.reversed as u32));
            out.loop_uses.push(out.uses.len() as u32);
        }
        out.face_loops.push(out.loop_uses.len() as u32 - 1);
    }
    out.solid_shells = vec![0];
    out.shell_faces = vec![0];
    for s in &b.solids {
        for h in &s.shells {
            out.faces_of_shells.extend(h);
            out.shell_faces.push(out.faces_of_shells.len() as u32);
        }
        out.solid_shells.push(out.shell_faces.len() as u32 - 1);
    }
}

fn origins(o: &[Origin]) -> Vec<u32> {
    o.iter()
        .flat_map(|o| match *o {
            Origin::Same { arg, index } => [0, arg, index],
            Origin::Piece { arg, index } => [1, arg, index],
            Origin::New => [2, 0, 0],
        })
        .collect()
}

/// OCCT's sections of faces `a` and `b`, walked from between `ends` (x y z each) if any.
fn occt_sections(a: (u32, u32), b: (u32, u32), ends: &[f64]) -> Result<Vec<SectionCurve>, Decline> {
    let mut out = BrepSections::default();
    let why = raw::brep_occt_sections(a.0, a.1, b.0, b.1, ends, &mut out);
    if !why.is_empty() {
        // (Reasons are static strings on the Rust side.)
        return Err(Decline(match why.as_str() {
            "a section OCCT makes as a conic" => "a section OCCT makes as a conic",
            "a section without its curves on the faces" => "a section without its curves on the faces",
            _ => "OCCT's section failed",
        }));
    }
    let curve = |at: f64| match nurbs_at(&out.nurbs, at as usize) {
        Nurbs::Curve(c) => c,
        Nurbs::Surface(_) => unreachable!(),
    };
    Ok(out.curves.chunks(8).map(|c| SectionCurve { curve: curve(c[3]), t0: c[1], t1: c[2], on: [curve(c[4]), curve(c[5])], id: c[0] as u32, tol: c[6], accuracy: c[7] }).collect())
}

/// Free-form faces' sections from OCCT (rust_boolean.cpp keeps its curves for building the result's edges), or for
/// the pairs `march::own` takes, noshape's own (kept there as OCCT's are) when marching ([`marching`]).
struct Occt<'a> {
    args: &'a [&'a Body],
    /// Whether to march ([`marching`] on the Boolean's thread).
    march: bool,
    /// The pairs whose sections are noshape's own, by pair (the earlier argument's face first; its curves on the
    /// faces in that order).
    own: Mutex<HashMap<FacePair, Vec<SectionCurve>>>,
    /// `march::own`'s answers by pair, this Boolean's and those kept from the last of the same arguments.
    marched: Mutex<HashMap<FacePair, Option<Vec<march::Section>>>>,
}

fn marching() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    MARCH.with(|m| m.get()).unwrap_or_else(|| *ENV.get_or_init(|| std::env::var("NOSHAPE_BOOL_MARCH").as_deref() != Ok("0")))
}

/// The pair (`a`, `b`) with the earlier argument's face first, and whether that swapped them.
fn ordered(a: (u32, u32), b: (u32, u32)) -> (FacePair, bool) {
    if b < a { ((b, a), true) } else { ((a, b), false) }
}

/// Noshape's own sections of `pair` kept as OCCT's are (`brep_own_section`), or None if one isn't on the faces.
fn own_sections(pair: FacePair, secs: Vec<march::Section>) -> Option<Vec<SectionCurve>> {
    let ((aa, af), (ba, bf)) = pair;
    let mut out = Vec::with_capacity(secs.len());
    for s in secs {
        let mut data = vec![s.t0, s.t1, s.accuracy];
        for c in [&s.curve, &s.on[0], &s.on[1]] {
            push_curve(&mut data, c);
        }
        let kept = raw::brep_own_section(aa, af, ba, bf, &data);
        let [id, tol] = kept[..] else { return None };
        out.push(SectionCurve { curve: s.curve, t0: s.t0, t1: s.t1, on: s.on, id: id as u32, tol, accuracy: s.accuracy });
    }
    Some(out)
}

impl SectionSource for Occt<'_> {
    fn sections(&self, a: (u32, u32), b: (u32, u32)) -> Result<Vec<SectionCurve>, Decline> {
        let (pair, swap) = ordered(a, b);
        if let Some(secs) = self.own.lock().expect("own sections").get(&pair) {
            let mut secs = secs.clone();
            if swap {
                secs.iter_mut().for_each(|s| s.on.swap(0, 1));
            }
            return Ok(secs);
        }
        occt_sections(a, b, &[])
    }

    fn seeded(&self, a: (u32, u32), b: (u32, u32), ends: &[glam::DVec3]) -> Result<Vec<SectionCurve>, Decline> {
        let flat: Vec<f64> = ends.iter().flat_map(|p| p.to_array()).collect();
        occt_sections(a, b, &flat)
    }

    fn moved(&self, ids: &[u32], a: (u32, u32), b: (u32, u32), moved: &noshape_brep::MovedPair) -> Result<Vec<u32>, Decline> {
        // (The pair moved from, then the motion: its matrix by rows and its translation.)
        let ((ca, cb), r) = *moved;
        let m: Vec<f64> = [ca.0 as f64, ca.1 as f64, cb.0 as f64, cb.1 as f64].into_iter().chain(r.m.transpose().to_cols_array()).chain([r.t.x, r.t.y, r.t.z]).collect();
        let out = raw::brep_occt_moved(ids, a.0, a.1, b.0, b.1, &m);
        if out.len() != ids.len() {
            return Err(Decline("OCCT's section failed"));
        }
        Ok(out)
    }

    fn ahead(&self, pairs: &[FacePair]) {
        AHEAD.with(|a| a.set(a.get() + pairs.len()));
        let mut rest: Vec<FacePair> = pairs.to_vec();
        if self.march {
            let mut own = self.own.lock().expect("own sections");
            let new: Vec<FacePair> = pairs.iter().map(|&(a, b)| ordered(a, b).0).filter(|p| !own.contains_key(p)).collect();
            let mut marched = self.marched.lock().expect("marched sections");
            let unmarched: Vec<FacePair> = new.iter().copied().filter(|p| !marched.contains_key(p)).collect();
            for (pair, secs) in unmarched.iter().zip(march::own(self.args, &unmarched)) {
                marched.insert(*pair, secs);
            }
            for &pair in &new {
                if let Some(secs) = marched.get(&pair).cloned().flatten().and_then(|s| own_sections(pair, s)) {
                    own.insert(pair, secs);
                }
            }
            rest.retain(|&(a, b)| !own.contains_key(&ordered(a, b).0));
        }
        let flat: Vec<u32> = rest.iter().flat_map(|&(a, b)| [a.0, a.1, b.0, b.1]).collect();
        raw::brep_occt_ahead(&flat);
    }
}

unsafe extern "C" {
    // boolean.cpp: this thread's cancel flag or its budget's deadline says stop (OCCT's break hook).
    fn noshape_should_break() -> i32;
    // boolean.cpp: this thread's cancel flag and deadline, for a worker (OCCT's pool's hooks).
    fn noshape_pool_capture() -> *mut std::ffi::c_void;
    fn noshape_pool_enter(context: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn noshape_pool_leave(previous: *mut std::ffi::c_void);
    // boolean.cpp: the same for a task a waiting thread takes, with nothing of what it was in itself.
    fn noshape_task_enter(context: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn noshape_task_leave(outer: *mut std::ffi::c_void);
}

fn pool_capture() -> usize {
    // SAFETY: a plain C function of the kernel's, reading this thread's state.
    unsafe { noshape_pool_capture() as usize }
}

fn pool_enter(context: usize) -> usize {
    // SAFETY: `context` is a capture of the Boolean's calling thread, which waits for this worker.
    unsafe { noshape_pool_enter(context as *mut std::ffi::c_void) as usize }
}

fn pool_leave(previous: usize) {
    // SAFETY: `previous` is what `pool_enter` gave on this thread.
    unsafe { noshape_pool_leave(previous as *mut std::ffi::c_void) }
}

/// The calling thread's stop state (its cancel flag and its budgets' deadlines), for work it hands to other threads
/// while it waits for them: [`with_stop_state`] there.
#[derive(Clone, Copy)]
pub struct StopState(usize);

/// This thread's [`StopState`].
pub fn stop_state() -> StopState {
    StopState(pool_capture())
}

/// Runs `f` on this (worker) thread under `s`, the stop state of a thread that waits for it: its cancel and budgets
/// stop the kernel's work here too. What this thread was in the middle of (a Boolean waiting for its own workers, the
/// pool handing it `f` meanwhile) doesn't reach `f`, and is as it was after.
pub fn with_stop_state<R>(s: StopState, f: impl FnOnce() -> R) -> R {
    struct Leave(*mut std::ffi::c_void);
    impl Drop for Leave {
        fn drop(&mut self) {
            // SAFETY: what `noshape_task_enter` gave on this thread.
            unsafe { noshape_task_leave(self.0) }
        }
    }
    // SAFETY: a capture of the thread that waits for this one.
    let _leave = Leave(unsafe { noshape_task_enter(s.0 as *mut std::ffi::c_void) });
    f()
}

fn kernel_should_break() -> bool {
    // SAFETY: a plain C function of the kernel's, reading this thread's state.
    unsafe { noshape_should_break() != 0 }
}

pub(crate) fn brep_boolean(op: u8, args: &[BrepBody], shared: &[u32], tol: f64, fuzzy: f64, flags: u8, out: &mut BrepResult) -> bool {
    let (touching_only, scaled_inputs, one_band, or_plain) = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0, flags & 8 != 0);
    let (keep_marched, same_args) = (flags & 16 != 0, flags & 32 != 0);
    let marched = if same_args { KEPT_MARCHED.take() } else { KEPT_MARCHED.with(|k| k.borrow_mut().clear()); HashMap::new() };
    noshape_brep::set_stop_hook(kernel_should_break);
    noshape_brep::set_thread_hooks(noshape_brep::ThreadHooks { capture: pool_capture, enter: pool_enter, leave: pool_leave });
    AHEAD.with(|a| a.set(0));
    let op = match op {
        0 => Op::Fuse,
        1 => Op::Cut,
        _ => Op::Common,
    };
    let bodies: Vec<Body> = args.iter().map(body_of).collect();
    let refs: Vec<&Body> = bodies.iter().collect();
    let source = Occt { args: &refs, march: marching(), own: Mutex::default(), marched: Mutex::new(marched) };
    // (A panic here crossed into the C++ call and aborted the process, qa RUST-BOOL-CLAMP-ABORT / CRASH-1036: a
    // decline instead, so OCCT's Boolean builds it.)
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| noshape_brep::with_shared(shared_of(shared), || noshape_brep::with_fuzzy(fuzzy, || noshape_brep::with_scaled_inputs(scaled_inputs, || noshape_brep::with_one_band(one_band, || noshape_brep::with_plain_if_overlapping(or_plain, || noshape_brep::boolean_with(op, &refs, tol, touching_only, Some(&source))))))))).unwrap_or(Err(Decline("noshape's Boolean panicked")));
    MARCHED.with(|m| m.set(source.own.lock().map_or(0, |o| o.len())));
    if keep_marched {
        KEPT_MARCHED.set(source.marched.into_inner().unwrap_or_default());
    }
    let r = match r {
        Ok(r) => r,
        Err(d) => {
            brep_decline(d.0);
            return false;
        }
    };
    brep_decline("");
    fill_result(r, out);
    true
}

/// The arguments' shared entities from the C++ side's list (kind 0 vertex, 1 edge, 2 face; argument, index; the first
/// argument's argument, index).
fn shared_of(list: &[u32]) -> noshape_brep::Shared {
    let mut s = noshape_brep::Shared::default();
    for x in list.as_chunks::<5>().0 {
        let map = match x[0] {
            0 => &mut s.vertices,
            1 => &mut s.edges,
            _ => &mut s.faces,
        };
        map.insert((x[1], x[2]), (x[3], x[4]));
    }
    s
}

/// `r` for the C++ side.
fn fill_result(mut r: noshape_brep::Output, out: &mut BrepResult) {
    // (A face's edges inside it: one more loop of them, its last, said so.)
    out.face_inner = vec![0; r.body.faces.len()];
    for (f, inner) in std::mem::take(&mut r.face_internal).into_iter().enumerate() {
        if !inner.is_empty() {
            r.body.faces[f].loops.push(inner);
            out.face_inner[f] = 1;
        }
    }
    flat(&r.body, &mut out.body);
    out.vertex_origin = origins(&r.vertex_origin);
    out.edge_origin = origins(&r.edge_origin);
    out.face_origin = origins(&r.face_origin);
    out.solid_origin = origins(&r.solid_origin);
    out.face_u0 = r.face_u0;
    out.edge_section = r.edge_section;
    // (A piece of a cone's apex: its angles in its curve's slots 2 and 3, slot 1 saying so.)
    for (i, &[a0, a1]) in r.edge_apex.iter().enumerate() {
        if !a0.is_nan() {
            out.body.curves[11 * i + 1..11 * i + 4].copy_from_slice(&[1.0, a0, a1]);
        }
    }
    for e in &r.body.edges {
        let (minor, faces) = match e.curve {
            Curve::Ellipse { minor, faces, .. } | Curve::Hyperbola { minor, faces, .. } => (minor, [faces[0].0, faces[0].1, faces[1].0, faces[1].1]),
            Curve::Parabola { faces, .. } => (0.0, [faces[0].0, faces[0].1, faces[1].0, faces[1].1]),
            _ => (0.0, [0; 4]),
        };
        out.ellipse_minor.push(minor);
        out.ellipse_faces.extend(faces);
    }
    let kind = |k: Kind| match k {
        Kind::Solid => 0,
        Kind::Face => 1,
        Kind::Edge => 2,
        Kind::Vertex => 3,
    };
    out.history = r
        .history
        .iter()
        .flat_map(|h| {
            let rel = match h.relation {
                Relation::Modified => 0,
                Relation::Generated => 1,
                Relation::Deleted => 2,
            };
            [kind(h.kind), h.arg, h.index, rel, kind(h.out_kind), h.out]
        })
        .collect();
}


thread_local! {
    /// This thread's switch for noshape's own blends: None as NOSHAPE_BLEND_RUST says.
    static BLEND_MODE: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Turns noshape's own fillets and chamfers on or off for this thread (`None`: as NOSHAPE_BLEND_RUST says, off
/// unless 1); the regeneration sets it per Part Studio (studios saved before noshape's blends keep OCCT's), the
/// blend corpus replay to compare them with OCCT's. Returns the thread's mode before.
pub fn set_rust_blend(on: Option<bool>) -> Option<bool> {
    BLEND_MODE.with(|m| m.replace(on))
}

pub(crate) fn brep_blend_enabled() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    BLEND_MODE.with(|m| m.get()).unwrap_or_else(|| *ENV.get_or_init(|| std::env::var("NOSHAPE_BLEND_RUST").as_deref() == Ok("1")))
}

/// noshape's own fillet / chamfer of `body` (crates/brep blend): per edge 5 numbers in `spec` (edge, kind 0
/// fillet / 1 chamfer, its first distance (the radius), its second, the chamfer's reference face). False (and
/// `brep_last_decline` says why) when it declines.
pub(crate) fn brep_blend(body: &BrepBody, spec: &[f64], tol: f64, out: &mut BrepResult) -> bool {
    use noshape_brep::blend::{blend, BlendEdge, Spec};
    let edges: Vec<BlendEdge> = spec
        .chunks(5)
        .map(|c| BlendEdge {
            edge: c[0] as u32,
            spec: match c[1] as u32 {
                0 => Spec::Fillet { radius: c[2] },
                1 => Spec::Chamfer { d1: c[2], d2: c[3] },
                _ => Spec::ChamferAngle { d: c[2], angle: c[3] },
            },
            reference: c[4] as u32,
        })
        .collect();
    // (A panic here would abort the process from inside the C++ call: a decline instead.)
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| blend(&body_of(body), &edges, tol, !crate::ops::legacy_blend_pairs()))).unwrap_or(Err(Decline("noshape's blend panicked")));
    LAST_BLEND.with(|c| *c.borrow_mut() = r.as_ref().err().map_or(String::new(), |d| d.0.to_string()));
    match r {
        Ok(r) => {
            brep_decline("");
            fill_result(r, out);
            true
        }
        Err(d) => {
            brep_decline(d.0);
            false
        }
    }
}

thread_local! {
    static LAST_BLEND: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Why this thread's last blend didn't go noshape's way: "" when noshape's own blend made it (its result may
/// still have been declined by the C++ side: `last_rust_decline`), else the reason.
pub fn last_blend_decline() -> String {
    LAST_BLEND.with(|c| c.borrow().clone())
}

/// Marks this thread's next blend as not tried yet.
pub fn reset_blend_decline() {
    LAST_BLEND.with(|c| *c.borrow_mut() = "not tried".to_string());
}

pub(crate) fn brep_recording() -> bool {
    bool_corpus::recording().is_some()
}

pub(crate) fn brep_record_direct(op: u8, objects: &OcShapeList, tools: &OcShapeList, out: OpOut, parallel: bool, ms: f64, path: &str) {
    let Some(dir) = bool_corpus::recording() else { return };
    let list = |l: &OcShapeList| -> Vec<Shape> { (0..raw::list_len(l).unwrap_or(0)).filter_map(|i| raw::list_get(l, i).ok()).map(Shape::from_ptr).collect() };
    let (objects, tools) = (list(objects), list(tools));
    let op = match op {
        0 => BooleanOp::Fuse,
        1 => BooleanOp::Cut,
        _ => BooleanOp::Common,
    };
    let opts = BooleanOptions { parallel, ..Default::default() };
    let call = bool_corpus::Call { op, objects: &objects, tools: &tools, opts: &opts };
    bool_corpus::record_result(&dir, &call, &OpResult::from_ffi(out), ms, path);
}

#[cfg(test)]
mod tests {
    /// A thread's Boolean switches go with the work it hands another (OCCT's pool's hooks, through the same capture as
    /// [`super::stop_state`]; a regeneration's rayon jobs, [`crate::kernel_legacy`]), the worker's own back after (a
    /// Shell's quadric try on a pool worker ran noshape's Boolean where the caller had set OCCT's, 12-12).
    #[test]
    fn a_threads_switches_go_with_its_work() {
        super::set_rust_boolean(Some(false));
        super::set_boolean_march(Some(true));
        crate::set_legacy_topology(true);
        let (stop, legacy, want) = (super::stop_state(), crate::kernel_legacy(), super::brep_thread_settings());
        super::set_rust_boolean(None);
        super::set_boolean_march(None);
        crate::set_legacy_topology(false);
        assert_ne!(want, 0);
        std::thread::scope(|s| {
            s.spawn(move || {
                assert_eq!(super::brep_thread_settings(), 0);
                assert_eq!(super::with_stop_state(stop, || (super::brep_enabled(), crate::legacy_topology(), super::brep_thread_settings())), (false, true, want));
                assert_eq!(super::brep_thread_settings(), 0);
                assert_eq!(crate::with_kernel_legacy(legacy, super::brep_thread_settings), want);
                assert_eq!(super::brep_thread_settings(), 0);
            });
        });
    }

    /// A worker waiting inside its own work takes another thread's task: that one's cancel doesn't stop it, none set where
    /// it was handed over, and is the worker's again after.
    #[test]
    fn a_task_taken_while_waiting_has_its_own_stop_state() {
        let none = super::stop_state();
        let cancelled = std::sync::atomic::AtomicBool::new(true);
        crate::with_cancel(&cancelled, || {
            assert!(super::kernel_should_break());
            assert!(!super::with_stop_state(none, super::kernel_should_break));
            assert!(super::kernel_should_break());
        });
    }
}
