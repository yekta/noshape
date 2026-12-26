//! The new look's view cube: one solid body with bevelled edges in soft light. Its targets, arrows and axes lie where
//! [`super::view_cube`] has them, whose hit test it shares.

use super::view_cube::{Arrow, CENTER, CubeCell, FACES, HALF_EDGE, AXIS_GAP, axis_label_places_with, behind_cube, face_axes, point_in_poly};
use super::{OverlayDraw, OverlayVertex, Rgba, ViewCube};
use crate::look::Light;
use glam::{DMat2, DQuat, DVec2, DVec3};
use std::sync::LazyLock;

/// The solid cube's colours (straight alpha).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidColors {
    /// The body's own colour, under the parts' light.
    pub body: Rgba,
    pub light: Light,
    /// How much of that light's shade the faces take (0: none, all the body's colour).
    pub shade: f32,
    /// How much brighter than the light makes it the middle of a bevel is (0 to 1).
    pub rim: f32,
    pub outline: Rgba,
    pub label: Rgba,
    pub hover: Rgba,
    /// A hovered corner or arrow.
    pub hover_strong: Rgba,
    pub arrow: Rgba,
    pub axes: [Rgba; 3],
}

/// The bevels' radius, px.
const BEVEL: f64 = 5.0;
const OUTLINE: f64 = 1.0;
/// Where the parts' key light and fill come from, in view space (x right, y up, z to the viewer): `soft_key` and
/// `soft_fragment` in shaders.wgsl.
const KEY: DVec3 = DVec3::new(-0.45, 0.55, 0.7);
const FILL: DVec3 = DVec3::new(1.0, 0.3, 0.5);
/// The surface falls into tiles that light under the pointer: the faces, the edges round them and the corners. A face's
/// tile ends here (px from its middle), the next one begins there, `TILE_GAP` between them; their corners' radius.
const TILE: f64 = 0.77 * HALF_EDGE;
const TILE_GAP: f64 = 1.0;
const TILE_ROUND: f64 = 2.5;
/// From the cube to the middle of an axis along its outline, px, and how long the start of an axis behind it is drawn.
const AXIS_OFF: f64 = 2.75;
const AXIS_LEAST: f64 = 8.0;
const AXIS_WIDTH: f32 = 1.5;
/// An axis letter's radius, px.
const LETTER: f64 = 5.0;

/// The size of a face's name `width` em wide ([`super::view_cube::face_label`]): readable at 100 %, a long one smaller so
/// it stays on the face's tile.
pub fn name_size(width: f64) -> f64 {
    (2.0 * (TILE - TILE_GAP / 2.0) / HALF_EDGE * 0.94 / width).min(0.5)
}

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The body's colour where its surface looks along `n` (in the cube's axes).
fn shaded(c: &SolidColors, inv: DQuat, n: DVec3) -> Rgba {
    let (seen, light) = (inv * n, &c.light);
    let share = |from: DVec3| seen.dot(from.normalize()) as f32;
    let around = light.ground + (light.sky - light.ground) * (n.z as f32 * 0.5 + 0.5);
    let key = ((share(KEY) + light.wrap) / (1.0 + light.wrap)).max(0.0) * light.key;
    let edge_on = 1.0 - (seen.z as f32).clamp(0.0, 1.0);
    let lit = around + key + share(FILL).max(0.0) * light.fill + edge_on.powi(3) * light.rim;
    let tone = 1.0 + (lit - 1.0) * c.shade;
    let [r, g, b, a] = c.body;
    let base = [r, g, b].map(|v| (v * tone).min(1.0));
    let base = [base[0], base[1], base[2], a];
    // 0 on a face, 1 along the middle of an edge.
    let edge = ((1.0 - n.abs().max_element()) / 0.29).clamp(0.0, 1.0) as f32;
    // Fades where a bevel turns edge-on: a hairline there breaks into dashes.
    let seen = (seen.z / 0.4).clamp(0.0, 1.0) as f32;
    let white = [1.0, 1.0, 1.0, base[3]];
    mix(base, white, edge * seen * c.rim)
}

/// The surface point nearest `p`, and its normal, on the body grown by `grow` px.
fn surface(p: DVec3, grow: f64) -> (DVec3, DVec3) {
    let core = DVec3::splat(HALF_EDGE - BEVEL);
    let inner = p.clamp(-core, core);
    let n = (p - inner).normalize_or(DVec3::Z);
    (inner + n * (BEVEL + grow), n)
}

/// Where each bevel of one face's grid is centred, and the normal there.
type FaceGrid = [[(DVec3, DVec3); 8]; 8];

/// The body as a grid per face, flat in the middle and its rim turned half way round each bevel.
static GRID: LazyLock<[FaceGrid; 6]> = LazyLock::new(|| {
    let core = HALF_EDGE - BEVEL;
    let steps: [(f64, f64); 8] = [(-1.0, -45.0), (-1.0, -30.0), (-1.0, -15.0), (-1.0, 0.0), (1.0, 0.0), (1.0, 15.0), (1.0, 30.0), (1.0, 45.0)];
    FACES.map(|(n, _)| {
        let (normal, (u, v)) = (CubeCell(n).dir(), face_axes(n));
        steps.map(|(su, au)| {
            steps.map(|(sv, av)| {
                let dir = (normal + u * au.to_radians().tan() + v * av.to_radians().tan()).normalize();
                ((normal + u * su + v * sv) * core, dir)
            })
        })
    })
});

/// Calls `quad` with the corners (px from the widget's centre, y up; and their colour) of each cell of the body that faces
/// the viewer.
fn body(c: &SolidColors, inv: DQuat, mut quad: impl FnMut([(DVec2, Rgba); 4])) {
    for ((n, _), grid) in FACES.into_iter().zip(GRID.iter()) {
        let (u, v) = face_axes(n);
        let handed = u.cross(v).dot(CubeCell(n).dir());
        let at = grid.map(|row| row.map(|(p, dir)| (inv * (p + dir * BEVEL)).truncate()));
        let faces = |i: usize, j: usize| (at[i + 1][j + 1] - at[i][j]).perp_dot(at[i][j + 1] - at[i + 1][j]) * handed > 0.0;
        let mut tones: [[Option<Rgba>; 8]; 8] = [[None; 8]; 8];
        for i in 0..7 {
            for j in (0..7).filter(|j| faces(i, *j)) {
                quad([(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| (at[i][j], *tones[i][j].get_or_insert_with(|| shaded(c, inv, grid[i][j].1)))));
            }
        }
    }
}

/// The convex outline of `points`, counter-clockwise.
fn hull(mut points: Vec<DVec2>) -> Vec<DVec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = DVec2>| {
        let mut out: Vec<DVec2> = Vec::new();
        for p in points {
            while out.len() >= 2 && (out[out.len() - 1] - out[out.len() - 2]).perp_dot(p - out[out.len() - 1]) <= 0.0 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut points.iter().copied());
    out.extend(half(&mut points.iter().rev().copied()));
    out
}

/// The outline on screen of the body grown by `grow` px (px from the widget's centre, y up): round about the middles of the
/// corners' bevels.
fn silhouette(inv: DQuat, grow: f64) -> Vec<DVec2> {
    let corner = |i: usize| DVec3::from_array([1, 2, 4].map(|bit| if i & bit == 0 { BEVEL - HALF_EDGE } else { HALF_EDGE - BEVEL }));
    let corners = hull((0..8).map(|i| (inv * corner(i)).truncate()).collect());
    let n = corners.len();
    let out = |i: usize| -(corners[(i + 1) % n] - corners[i % n]).perp().normalize_or_zero();
    let mut outline = Vec::with_capacity(48);
    for (i, at) in corners.iter().enumerate() {
        let (from, to) = (out(i + n - 1), out(i));
        let turn = from.angle_to(to);
        let steps = (turn / 0.2).ceil().max(1.0);
        outline.extend((0..=steps as usize).map(|k| *at + DVec2::from_angle(turn * k as f64 / steps).rotate(from) * (BEVEL + grow)));
    }
    outline
}

/// What `poly` has between `lo` and `hi`.
fn clipped(mut poly: Vec<DVec2>, lo: DVec2, hi: DVec2) -> Vec<DVec2> {
    for (axis, end, side) in [(0, lo.x, 1.0), (0, hi.x, -1.0), (1, lo.y, 1.0), (1, hi.y, -1.0)] {
        let inside = |p: DVec2| (p[axis] - end) * side;
        let mut out = Vec::with_capacity(poly.len() + 2);
        for (i, &p) in poly.iter().enumerate() {
            let q = poly[(i + 1) % poly.len()];
            let (a, b) = (inside(p), inside(q));
            if a >= 0.0 {
                out.push(p);
            }
            if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                let mut cut = p.lerp(q, a / (a - b));
                cut[axis] = end;
                out.push(cut);
            }
        }
        poly = out;
    }
    poly
}

/// The tile in direction `at` (a face, an edge or a corner) as far as it faces the viewer: pieces on screen that share
/// their sides, over the same bevels as [`body`].
fn tile(inv: DQuat, at: [i8; 3]) -> Vec<Vec<DVec2>> {
    let at = CubeCell(at).dir();
    let core = HALF_EDGE - BEVEL;
    let turn = |deg: f64| core + BEVEL * deg.to_radians().tan();
    let grid = [-HALF_EDGE, -turn(30.0), -turn(15.0), -core, core, turn(15.0), turn(30.0), HALF_EDGE];
    let (end, next) = (TILE - TILE_GAP / 2.0, TILE + TILE_GAP / 2.0);
    let range = |side: f64| if side == 0.0 { (-end, end) } else if side > 0.0 { (next, HALF_EDGE) } else { (-HALF_EDGE, -next) };
    let mut out = Vec::new();
    for (n, _) in FACES.into_iter().filter(|(n, _)| CubeCell(*n).dir().dot(at) > 0.0) {
        let normal = CubeCell(n).dir();
        let (u, v) = face_axes(n);
        let ((x0, x1), (y0, y1)) = (range(at.dot(u)), range(at.dot(v)));
        // Round where it ends on the face, straight on where it turns to the next one.
        let on_face = |p: DVec2| p.abs().max_element() < HALF_EDGE;
        let shape = rounded_where(&[DVec2::new(x0, y0), DVec2::new(x1, y0), DVec2::new(x1, y1), DVec2::new(x0, y1)], TILE_ROUND, on_face);
        let handed = u.cross(v).dot(normal);
        for x in grid.windows(2).filter(|x| x[0] < x1 && x[1] > x0) {
            for y in grid.windows(2).filter(|y| y[0] < y1 && y[1] > y0) {
                let piece = clipped(shape.clone(), DVec2::new(x[0], y[0]), DVec2::new(x[1], y[1]));
                let mut piece: Vec<DVec2> = piece.into_iter().map(|p| (inv * surface(normal * HALF_EDGE + u * p.x + v * p.y, 0.0).0).truncate()).collect();
                if area(&piece) * handed <= 1e-9 {
                    continue;
                }
                if handed < 0.0 {
                    piece.reverse();
                }
                out.push(piece);
            }
        }
    }
    out
}

/// Twice the area of `poly`, below 0 when it runs clockwise.
fn area(poly: &[DVec2]) -> f64 {
    (0..poly.len()).map(|i| poly[i].perp_dot(poly[(i + 1) % poly.len()])).sum()
}

/// `poly` with its corners rounded by `r`.
fn rounded(poly: &[DVec2], r: f64) -> Vec<DVec2> {
    rounded_where(poly, r, |_| true)
}

fn rounded_where(poly: &[DVec2], r: f64, which: impl Fn(DVec2) -> bool) -> Vec<DVec2> {
    let n = poly.len();
    let mut out = Vec::with_capacity(n * 7);
    for i in 0..n {
        let (a, b, c) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
        if !which(b) {
            out.push(b);
            continue;
        }
        let (to_a, to_c) = ((a - b).normalize(), (c - b).normalize());
        let half = to_a.angle_to(to_c).abs() / 2.0;
        let cut = (r / half.tan()).min(a.distance(b) / 2.0).min(c.distance(b) / 2.0);
        let (p, q) = (b + to_a * cut, b + to_c * cut);
        out.extend((0..=6).map(|k| {
            let t = f64::from(k) / 6.0;
            p.lerp(b, t).lerp(b.lerp(q, t), t)
        }));
    }
    out
}

/// An arrow's drawing: in the middle of its (larger) target, small, with soft corners.
fn arrow_polys(arrow: Arrow) -> Vec<Vec<DVec2>> {
    let side = match arrow {
        Arrow::Cw => 1.0,
        Arrow::Ccw => -1.0,
        _ => return arrow.polys().iter().map(|p| {
            let mid = p.iter().sum::<DVec2>() / p.len() as f64;
            rounded(&p.iter().map(|q| mid + (*q - mid) * 0.75).collect::<Vec<_>>(), 1.4)
        }).collect(),
    };
    const R: f64 = 67.5;
    /// The head's base and tip, degrees along the arc.
    const BASE: f64 = 48.0;
    const TIP: f64 = 40.5;
    let turn = |deg: f64, r: f64| DVec2::from_angle(deg.to_radians()) * r * DVec2::new(side, 1.0);
    let mut band: Vec<DVec2> = (0..=10).map(|k| turn(BASE - 1.0 + 2.1 * f64::from(k), R + 1.25)).collect();
    let end = turn(BASE + 20.0, R);
    let out = (end / R).normalize();
    let along = DVec2::new(-out.y, out.x) * side;
    band.extend((1..8).map(|k| {
        let (sin, cos) = (f64::from(k) * std::f64::consts::PI / 8.0).sin_cos();
        end + (out * cos + along * sin) * 1.25
    }));
    band.extend((0..=10).rev().map(|k| turn(BASE - 1.0 + 2.1 * f64::from(k), R - 1.25)));
    // The head points where the arc goes at its tip, its base centred on the arc.
    let (base, out) = (turn(BASE, R), turn(TIP, 1.0));
    let along = DVec2::new(out.y, -out.x) * side;
    let head = [base + along * 9.0, base + out * 4.5, base - out * 4.5];
    [band, rounded(&head, 1.2)].map(|p| if area(&p) < 0.0 { p.into_iter().rev().collect() } else { p }).into()
}

/// An axis from `a` to `b` (px) with round ends, in device px; one straight across or up the screen covers whole pixels.
fn bar(a: DVec2, b: DVec2, dpr: f64) -> Vec<DVec2> {
    let (mut a, mut b, mut width) = (a * dpr, b * dpr, f64::from(AXIS_WIDTH) * dpr);
    for i in 0..2 {
        if (a[i] - b[i]).abs() < 0.01 {
            width = width.round();
            let edge = (a[i] - width / 2.0).round() + width / 2.0;
            (a[i], b[i]) = (edge, edge);
        }
    }
    let along = (b - a).normalize_or(DVec2::X) * (width / 2.0);
    let end = |p: DVec2, out: DVec2| (0..=8).map(move |k| p + DVec2::from_angle(f64::from(k) * std::f64::consts::PI / 8.0).rotate(DVec2::new(out.y, -out.x)));
    end(b, along).chain(end(a, -along)).collect()
}

/// Where the axes meet on screen, px from the widget's centre: each one that runs along the cube's outline stays `AXIS_OFF`
/// from it, however the cube is turned.
fn axes_start(inv: DQuat) -> DVec2 {
    /// How strongly the corner itself holds the start, next to an axis along the outline.
    const LOOSE: f64 = 0.005;
    let corner = (inv * DVec3::splat(BEVEL - HALF_EDGE)).truncate();
    // How far the three faces that meet there (Left, Front, Bottom) face the viewer.
    let facing = -(inv.inverse() * DVec3::Z);
    let (mut sum, mut to) = (DMat2::from_diagonal(DVec2::splat(LOOSE)), DVec2::ZERO);
    for i in 0..3 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let len = facing[j].hypot(facing[k]);
        // An axis between two faces both in view or both hidden runs along no outline; it lets go bit by bit.
        let inside = if facing[j] * facing[k] <= 0.0 { 0.0 } else { facing[j].abs().min(facing[k].abs()) / len.max(1e-9) };
        let ease = |x: f64| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let hold = ease(1.0 - inside / 0.25) * ease(len / 0.3);
        if hold < 1e-9 {
            continue;
        }
        let weight = LOOSE * hold / (1.001 - hold);
        let mut out = DVec3::ZERO;
        (out[j], out[k]) = if facing[k] - facing[j] >= 0.0 { (facing[k], -facing[j]) } else { (-facing[k], facing[j]) };
        let out = (inv * -out).truncate().normalize_or_zero();
        sum += DMat2::from_cols(out * out.x, out * out.y) * weight;
        to += out * weight * (BEVEL + AXIS_OFF);
    }
    corner + sum.inverse() * to
}

/// The axes' visible lines (px from the widget's centre, y up) from `start`. The start of one that goes on behind the cube
/// keeps `AXIS_LEAST`, or it is no more than a dot.
fn axis_lines(rotation: DQuat, start: DVec2, outline: &[DVec2]) -> Vec<(DVec2, DVec2, usize)> {
    const STEPS: usize = 48;
    let (inv, eye) = (rotation.inverse(), rotation * DVec3::Z);
    let length = 2.0 * HALF_EDGE - BEVEL - AXIS_GAP;
    let mut lines = Vec::new();
    for (i, axis) in [DVec3::X, DVec3::Y, DVec3::Z].into_iter().enumerate() {
        let along = (inv * axis).truncate();
        let at = |k: f64| start + along * (length * k / STEPS as f64);
        let hidden = |k: usize| {
            let k = k as f64 + 0.5;
            behind_cube(DVec3::splat(-(HALF_EDGE + AXIS_GAP)) + axis * (length * k / STEPS as f64), eye) && point_in_poly(at(k), outline)
        };
        let whole = along.length() * length;
        let mut k = 0;
        while k < STEPS {
            let from = k;
            while k < STEPS && !hidden(k) {
                k += 1;
            }
            if k > from && whole > f64::from(AXIS_WIDTH) {
                // Its round end stops at the cube.
                let cap = f64::from(AXIS_WIDTH) / 2.0 / whole * STEPS as f64;
                let first = if from == 0 { 0.0 } else { from as f64 + cap };
                let mut last = if k == STEPS { k as f64 } else { k as f64 - cap };
                if from == 0 {
                    last = last.max(AXIS_LEAST / whole * STEPS as f64).min(STEPS as f64);
                }
                if last > first {
                    lines.push((at(first), at(last), i));
                }
            }
            k += 1;
        }
    }
    lines
}

/// How strongly an axis letter at `p` shows (0 to 1): not at all once the cube covers half of it.
fn letter_shown(rotation: DQuat, outline: &[DVec2], eye: DVec3, p: DVec3) -> f32 {
    let covers = (0..8).filter(|k| {
        let q = p + rotation * (DVec2::from_angle(f64::from(*k) * std::f64::consts::FRAC_PI_4) * LETTER).extend(0.0);
        behind_cube(q, eye) && point_in_poly((rotation.inverse() * q).truncate(), outline)
    });
    1.0 - (covers.count() as f32 / 4.0).min(1.0)
}

pub(super) fn build(cube: &ViewCube, c: &SolidColors, rotation: DQuat, dpr: f32, out: &mut OverlayDraw) {
    let inv = rotation.inverse();
    let origin = DVec2::new(f64::from(cube.origin[0] / dpr), f64::from(cube.origin[1] / dpr));
    let at = |v: DVec2| DVec2::new(origin.x + CENTER[0] + v.x, origin.y + CENTER[1] - v.y);
    let place = |poly: Vec<DVec2>| vec![poly.into_iter().map(at).collect::<Vec<_>>()];
    let exact = |polys: Vec<Vec<DVec2>>| polys.into_iter().map(|poly| poly.into_iter().map(|p| at(p) * f64::from(dpr)).collect()).collect::<Vec<Vec<DVec2>>>();

    // Room for all of it at once: growing step by step takes as long as drawing.
    out.vertices.reserve(8000);
    out.indices.reserve(12000);
    for a in Arrow::ALL {
        out.fill_exact(&exact(arrow_polys(a)), if cube.hover == Some(a.cell()) { c.hover_strong } else { c.arrow });
    }
    // One shape: see-through cells that overlap would darken each other.
    out.fill(&place(silhouette(inv, OUTLINE)), c.outline, dpr);
    out.mesh(|vertices| {
        body(c, inv, |cell| {
            vertices.push(cell.map(|(p, tone)| {
                let q = at(p) * f64::from(dpr);
                ([q.x as f32, q.y as f32], tone)
            }));
        });
    });

    let near = |cell: CubeCell| (inv * cell.dir()).z > 1e-6;
    let hovered = cube.hover.filter(|cell| Arrow::of(*cell).is_none());
    match hovered {
        Some(cell) if cell.0.iter().all(|x| *x != 0) => out.fill_exact(&exact(tile(inv, cell.0)), c.hover_strong),
        Some(cell) if near(cell) => out.fill_exact(&exact(tile(inv, cell.0)), c.hover),
        // A face turned away takes the pointer in the gaps and along the outline: the edges it shows there light.
        Some(cell) => {
            let faces = FACES.map(|(n, _)| CubeCell(n));
            let beside = |a: CubeCell, b: CubeCell| a.dir().dot(b.dir()) == 0.0;
            for face in faces.into_iter().filter(|f| near(*f)) {
                // Right behind the only face in view: all round it.
                let all_round = faces.into_iter().all(|f| !near(f) || !beside(f, cell));
                for other in faces.into_iter().filter(|f| beside(*f, face) && (*f == cell || all_round)) {
                    out.fill_exact(&exact(tile(inv, std::array::from_fn(|i| face.0[i] + other.0[i]))), c.hover_strong);
                }
            }
        }
        None => {}
    }

    for (n, contours) in &cube.face_labels {
        // Fades out as its face turns edge-on, where it can't be read.
        let shown = (((inv * CubeCell(*n).dir()).z - 0.05) / 0.2).clamp(0.0, 1.0) as f32;
        if shown > 0.0 {
            let polys: Vec<Vec<DVec2>> = contours.iter().map(|p| p.iter().map(|q| at((inv * *q).truncate()) * f64::from(dpr)).collect()).collect();
            out.fill_exact(&polys, [c.label[0], c.label[1], c.label[2], c.label[3] * shown]);
        }
    }

    let outline = silhouette(inv, 0.0);
    let start = axes_start(inv);
    for (a, b, axis) in axis_lines(rotation, start, &outline) {
        out.fill_exact(&[bar(at(a), at(b), f64::from(dpr))], c.axes[axis]);
    }
    if let Some(labels) = &cube.axis_labels {
        let eye = rotation * DVec3::Z;
        let moved = start - (inv * DVec3::splat(-(HALF_EDGE + AXIS_GAP))).truncate();
        for (i, ((v, alpha), label)) in axis_label_places_with(rotation, |p| letter_shown(rotation, &outline, eye, p)).into_iter().zip(labels).enumerate() {
            super::view_cube::axis_label(cube.origin, v + moved, alpha, label, c.axes[i], dpr, out);
        }
    }
}

impl OverlayDraw {
    /// Quads (device px, straight colours per corner) as one mesh whose cells share their edges.
    fn mesh(&mut self, fill: impl FnOnce(&mut Vec<[([f32; 2], Rgba); 4]>)) {
        let mut quads = Vec::with_capacity(160);
        fill(&mut quads);
        let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for ([x, y], _) in quads.iter().flatten() {
            bounds = [bounds[0].min(*x), bounds[1].min(*y), bounds[2].max(*x), bounds[3].max(*y)];
        }
        for quad in quads {
            let base = self.vertices.len() as u32;
            for (position, [r, g, b, a]) in quad {
                self.grow(position[0], position[1]);
                self.vertices.push(OverlayVertex { position, color: [r * a, g * a, b * a, a], bounds });
            }
            self.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::view_cube::{WIDGET_PX, widget_hit};
    use super::*;
    use crate::{Camera, StandardView};

    const COLORS: SolidColors = SolidColors {
        body: [0.87, 0.87, 0.87, 1.0],
        light: Light { sky: 0.6, ground: 0.58, key: 0.45, wrap: 0.2, fill: 0.12, rim: 0.1, gloss: 0.3 },
        shade: 1.0,
        rim: 0.2,
        outline: [0.0, 0.0, 0.0, 0.13],
        label: [0.0, 0.0, 0.0, 1.0],
        hover: [0.6, 0.7, 1.0, 1.0],
        hover_strong: [0.3, 0.5, 1.0, 1.0],
        arrow: [0.8, 0.8, 0.8, 1.0],
        axes: [[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]],
    };

    fn drawn(rotation: DQuat, hover: Option<CubeCell>) -> OverlayDraw {
        let classic = super::super::CubeColors { face: [0.0; 4], frame: [0.0; 4], highlight: [0.0; 4], label: [0.0; 4], axes: [[0.0; 4]; 3] };
        let cube = ViewCube { origin: [0.0; 2], hover, face_labels: Vec::new(), axis_labels: None, colors: classic, solid: Some(COLORS) };
        let mut out = OverlayDraw::default();
        build(&cube, &COLORS, rotation, 1.0, &mut out);
        out
    }

    fn views() -> Vec<DQuat> {
        let mut v: Vec<DQuat> = [StandardView::Front, StandardView::Top, StandardView::Isometric, StandardView::Trimetric].map(Camera::rotation_for).into();
        v.extend([(20.0, -35.0), (130.0, 12.0), (-100.0, 70.0)].map(|(az, el): (f64, f64)| {
            let (az, el) = (az.to_radians(), el.to_radians());
            Camera::look_rotation(-DVec3::new(el.cos() * az.cos(), el.cos() * az.sin(), el.sin()), DVec3::Z)
        }));
        v
    }

    /// What a click picks at a widget point: a digit for an arrow, a letter for a piece of the cube.
    fn picked(rotation: DQuat, p: DVec2) -> char {
        let Some(cell) = widget_hit(rotation, p) else { return '.' };
        if let Some(k) = Arrow::of(cell).and_then(|a| Arrow::ALL.iter().position(|b| *b == a)) {
            return char::from(b'1' + k as u8);
        }
        let i = cell.0.iter().fold(0, |n, x| n * 3 + (x + 1) as u8);
        char::from(if i < 13 { b'a' + i } else { b'A' + i - 14 })
    }

    /// Every spot picks what it picked before the new look: `cube_targets.txt` holds one map per view, a place every 3 px.
    #[test]
    fn every_spot_picks_what_it_always_did() {
        let rows: Vec<&str> = include_str!("cube_targets.txt").lines().filter(|l| !l.is_empty()).collect();
        assert_eq!(rows.len(), views().len() * 50);
        for (k, (rotation, map)) in views().into_iter().zip(rows.chunks(50)).enumerate() {
            for (j, row) in map.iter().enumerate() {
                let now: String = (0..50).map(|i| picked(rotation, DVec2::new(f64::from(i) * 3.0 - 74.63, 74.39 - j as f64 * 3.0))).collect();
                assert_eq!(now, *row, "view {k}, row {j}");
            }
        }
    }

    /// Every target the hit test gives lights up where the pointer is, or right beside it, and nothing else does.
    #[test]
    fn each_target_lights_under_the_pointer() {
        let grid: Vec<DVec2> = (0..50).flat_map(|i| (0..50).map(move |j| DVec2::new(f64::from(i) * 3.0 + 1.37, f64::from(j) * 3.0 + 1.61))).collect();
        for (k, rotation) in views().into_iter().enumerate() {
            let hits: Vec<Option<CubeCell>> = grid.iter().map(|p| widget_hit(rotation, DVec2::new(p.x - CENTER[0], CENTER[1] - p.y))).collect();
            let idle: Vec<[f32; 3]> = { let out = drawn(rotation, None); grid.iter().map(|p| out.pixel(*p)).collect() };
            let mut cells: Vec<CubeCell> = hits.iter().flatten().copied().collect();
            cells.sort_by_key(|c| c.0);
            cells.dedup();
            assert!(cells.len() >= 10, "view {k}: {} targets", cells.len());
            for cell in cells {
                let out = drawn(rotation, Some(cell));
                let lit: Vec<DVec2> = grid.iter().zip(&idle).filter(|(p, was)| out.pixel(**p).iter().zip(*was).any(|(a, b)| (a - b).abs() > 0.05)).map(|(p, _)| *p).collect();
                assert!(!lit.is_empty(), "view {k}, {cell:?} lights nothing");
                if Arrow::of(cell).is_none() && (rotation.inverse() * cell.dir()).z <= 1e-6 && cell.0.iter().filter(|x| **x != 0).count() == 1 {
                    // A face behind lights whole edges of the outline, and only those.
                    let outline = silhouette(rotation.inverse(), 0.0);
                    let off = |p: &DVec2| {
                        let v = DVec2::new(p.x - CENTER[0], CENTER[1] - p.y);
                        (0..outline.len()).map(|i| {
                            let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
                            v.distance(a + (b - a) * ((v - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0))
                        }).fold(f64::MAX, f64::min)
                    };
                    let far = lit.iter().map(off).fold(0.0, f64::max);
                    assert!(far < 0.16 * HALF_EDGE + 1.0, "view {k}, {cell:?}: lit {far} px inside the outline");
                    continue;
                }
                let own: Vec<DVec2> = grid.iter().zip(&hits).filter(|(_, h)| **h == Some(cell)).map(|(p, _)| *p).collect();
                // (A corner's light is only as big as the cube's own rounding, in the middle of what picks it.)
                let reach = if cell.0.iter().all(|x| *x != 0) { 13.0 } else { 9.0 };
                let near = own.iter().filter(|p| lit.iter().any(|q| q.distance(**p) < reach)).count();
                assert!(near * 10 >= own.len() * 7, "view {k}, {cell:?}: {near} of {} pointer places are at its light ({} lit)", own.len(), lit.len());
            }
        }
    }

    /// The cube, its arrows and axes stay inside the widget (its middle lies 1 px low, and the outline is soft).
    #[test]
    fn it_stays_inside_the_widget() {
        for rotation in views() {
            let [x0, y0, x1, y1] = drawn(rotation, None).bounds.unwrap();
            assert!(x0 >= -0.01 && y0 >= -0.01 && x1 <= WIDGET_PX + 0.01 && y1 <= WIDGET_PX + 1.01, "{x0} {y0} {x1} {y1}");
        }
    }

    /// A letter behind the cube is hidden, and one in the open is drawn whole.
    #[test]
    fn letters_behind_the_cube_are_hidden() {
        let shown = |view: StandardView| {
            let rotation = Camera::rotation_for(view);
            let (inv, eye) = (rotation.inverse(), rotation * DVec3::Z);
            let outline = silhouette(inv, 0.0);
            axis_label_places_with(rotation, |p| letter_shown(rotation, &outline, eye, p)).map(|(_, alpha)| alpha)
        };
        assert_eq!(shown(StandardView::Isometric), [1.0, 0.0, 1.0]);
        assert_eq!(shown(StandardView::Front), [1.0, 0.0, 1.0]);
    }

    #[test]
    fn a_name_stays_on_the_flat_part_of_its_face() {
        assert_eq!(name_size(2.6), 0.5);
        for width in [1.9, 2.6, 3.65, 4.8] {
            assert!(width * name_size(width) < 2.0 * (1.0 - BEVEL / HALF_EDGE));
        }
    }

    /// The view a click on a face gives shows its name upright.
    #[test]
    fn labels_are_upright_in_their_own_view() {
        use StandardView::{Back, Bottom, Front, Left, Right, Top};
        for ((n, name), view) in FACES.into_iter().zip([Front, Back, Left, Right, Top, Bottom]) {
            let inv = Camera::rotation_for(view).inverse();
            let (u, v) = face_axes(n);
            assert!((inv * u).distance(DVec3::X) < 1e-9 && (inv * v).distance(DVec3::Y) < 1e-9, "{name}");
        }
    }

    /// An axis is as wide all along: smooth on a slant, whole pixels when it runs straight across or up the screen.
    #[test]
    fn an_axis_is_an_even_line() {
        for dpr in [1.0, 2.0] {
            let straight = bar(DVec2::new(10.3, 20.4), DVec2::new(50.3, 20.4), dpr);
            let (lo, hi) = straight.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
            assert!((lo - lo.round()).abs() < 1e-9 && (hi - hi.round()).abs() < 1e-9 && hi > lo, "{lo} to {hi} at {dpr}");
            let (a, b) = (DVec2::new(10.3, 20.4), DVec2::new(50.3, 43.1));
            let slant = bar(a, b, dpr);
            for t in [0.1, 0.35, 0.62, 0.9] {
                let (mid, across) = (a.lerp(b, t) * dpr, (b - a).normalize().perp());
                let half = f64::from(AXIS_WIDTH) * dpr / 2.0;
                for side in [-1.0, 1.0] {
                    assert!(point_in_poly(mid + across * side * (half - 0.05), &slant) && !point_in_poly(mid + across * side * (half + 0.05), &slant));
                }
            }
        }
    }

    /// The outline is one even line: nowhere darker, even where the body's cells fold over its edge.
    #[test]
    fn the_outline_is_even() {
        for (k, rotation) in views().into_iter().enumerate() {
            let (inv, out) = (rotation.inverse(), drawn(rotation, None));
            let (inner, outer) = (silhouette(inv, 0.0), silhouette(inv, OUTLINE));
            for i in 0..100 * 100 {
                let p = DVec2::new(f64::from(i % 100) - 49.7, f64::from(i / 100) - 49.6);
                let [r, g, b] = out.pixel(DVec2::new(CENTER[0] + p.x, CENTER[1] - p.y));
                let axis = (r - g).abs().max((g - b).abs()) > 0.01;
                if point_in_poly(p, &outer) && !point_in_poly(p, &inner) && !axis {
                    assert!((r - 0.87).abs() < 0.005, "view {k} at {p}: {r}");
                }
            }
        }
    }

    /// Every face in view is drawn in its own light, however flat it is seen: never the outline's colour under it.
    #[test]
    fn no_face_goes_dark() {
        for az in [-90.0f64, -70.0, -45.0, 20.0, 100.0] {
            for el in [-60.0f64, -12.0, -5.0, 5.0, 12.0, 35.0, 80.0] {
                let (a, e) = (az.to_radians(), el.to_radians());
                let rotation = Camera::look_rotation(-DVec3::new(e.cos() * a.cos(), e.cos() * a.sin(), e.sin()), DVec3::Z);
                let (inv, out) = (rotation.inverse(), drawn(rotation, None));
                for dir in FACES.map(|(n, _)| CubeCell(n).dir()).into_iter().filter(|d| (inv * *d).z > 0.05) {
                    let v = (inv * (dir * HALF_EDGE)).truncate();
                    let (got, want) = (out.pixel(DVec2::new(CENTER[0] + v.x + 0.013, CENTER[1] - v.y + 0.017))[0], shaded(&COLORS, inv, dir)[0]);
                    assert!((got - want).abs() < 0.01 && got >= COLORS.body[0] * COLORS.light.ground - 0.01, "az {az} el {el} {dir}: {got}, not {want}");
                }
            }
        }
    }

    /// Faces are told apart: any two in view differ in tone, whichever way the cube is turned.
    #[test]
    fn faces_in_view_differ_in_tone() {
        for (k, rotation) in views().into_iter().enumerate() {
            let inv = rotation.inverse();
            let tones: Vec<f32> = FACES.iter().map(|(n, _)| CubeCell(*n).dir()).filter(|d| (inv * *d).z > 0.1).map(|d| shaded(&COLORS, inv, d)[0]).collect();
            for (i, a) in tones.iter().enumerate() {
                for b in &tones[..i] {
                    assert!((a - b).abs() > 0.02, "view {k}: {tones:?}");
                }
            }
        }
    }
}
