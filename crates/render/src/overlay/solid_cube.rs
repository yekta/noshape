//! The new look's view cube: one solid body with bevelled edges in soft light. Its targets, arrows and axes lie where
//! [`super::view_cube`] has them, whose hit test it shares.

use super::view_cube::{Arrow, CENTER, CubeCell, FACES, HALF_EDGE, AXIS_GAP, axis_label_places_with, behind_cube, face_axes, point_in_poly, widget_hit};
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
    /// The tint over the face, edge or corner under the pointer: see-through, so the body's shading stays.
    pub hover: Rgba,
    /// A hovered arrow.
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
/// What lights under the pointer lies on the body, however it is turned, and is seen straight on as large as the area that
/// picks it ([`super::view_cube::cube_hit`]). From a face's middle, px: where the face's own patch ends, and where the
/// pieces along its edges and in its corners begin. They overlap: only one is ever lit.
const FACE_END: f64 = 0.75 * HALF_EDGE;
const EDGE_FROM: f64 = 0.69 * HALF_EDGE;
const CORNER_FROM: f64 = 0.39 * HALF_EDGE;
/// How far an edge's piece runs along it, from its middle.
const EDGE_END: f64 = 0.9 * HALF_EDGE;
/// The longest a face's name gets, in half edges: 2 px short of the pieces along the edges beside it.
const NAME_WIDTH: f64 = 1.18;
/// The radius of their corners.
const LIT_ROUND: f64 = 2.5;
/// The least an edge shows of itself to light, px².
const LIT_LEAST: f64 = 40.0;
/// From the cube to the middle of an axis along its outline, px, and how long the start of an axis behind it is drawn.
const AXIS_OFF: f64 = 2.75;
const AXIS_LEAST: f64 = 8.0;
const AXIS_WIDTH: f32 = 1.5;
/// An axis letter's radius, px.
const LETTER: f64 = 5.0;

/// The size of a face's name `width` em wide ([`super::view_cube::face_label`]): Classic's, a long one smaller, so it stays
/// clear of what lights along the face's edges.
pub fn name_size(width: f64) -> f64 {
    (NAME_WIDTH / width).min(super::view_cube::NAME_SIZE)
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

/// A spot on the body: the middle of the bevel under it and the way its surface looks there, as in [`FaceGrid`].
type Spot = (DVec3, DVec3);

/// The spot of the face `n` over `across`, measured from the face's middle.
fn on_face(n: DVec3, across: DVec3) -> Spot {
    let core = HALF_EDGE - BEVEL;
    let flat = across.clamp(DVec3::splat(-core), DVec3::splat(core));
    let bent = (across - flat) / BEVEL;
    (flat + n * core, bent + n * (1.0 - bent.length_squared()).max(0.0).sqrt())
}

/// The way round what lights along the edge or at the corner `at`, on the body's surface: each side keeps its distance from
/// the cube's edge beside it, over the bevels too.
fn border(at: [i8; 3]) -> Vec<Spot> {
    let (core, far) = (HALF_EDGE - BEVEL, 2.0 * HALF_EDGE);
    let [x, y, z] = std::array::from_fn(|i| DVec3::AXES[i] * f64::from(at[i]));
    let edge = |a: DVec3, b: DVec3| vec![(a, b, a.cross(b)), (b, a, b.cross(a))];
    // The faces it lies on, each with the axes its part is measured along; one face's part ends where the next one's begins.
    let faces = match at {
        [0, ..] => edge(y, z),
        [_, 0, _] => edge(z, x),
        [.., 0] => edge(x, y),
        _ => vec![(x, y, z), (z, x, y), (y, z, x)],
    };
    // A part's sides, and where they reach the bevels to the faces before and after it.
    let (sides, ends) = if faces.len() == 2 {
        (vec![DVec2::new(far, -EDGE_END), DVec2::new(EDGE_FROM, -EDGE_END), DVec2::new(EDGE_FROM, EDGE_END), DVec2::new(far, EDGE_END)], [DVec2::new(core, -EDGE_END), DVec2::new(core, EDGE_END)])
    } else {
        (vec![DVec2::new(far, CORNER_FROM), DVec2::splat(CORNER_FROM), DVec2::new(CORNER_FROM, far)], [DVec2::new(core, CORNER_FROM), DVec2::new(CORNER_FROM, core)])
    };
    let line = rounded(&sides, LIT_ROUND);
    let round = line.len() / sides.len();
    let mut way = Vec::with_capacity(96);
    for (i, (n, u, v)) in faces.iter().enumerate() {
        let on = |p: DVec2| on_face(*n, *u * p.x + *v * p.y);
        way.push(on(ends[0]));
        way.extend(line[round..line.len() - round].iter().map(|p| on(*p)));
        let (middle, from) = on(ends[1]);
        way.push((middle, from));
        let (next, u, v) = faces[(i + 1) % faces.len()];
        let to = on_face(next, u * ends[0].x + v * ends[0].y).1;
        let still = from.project_onto(n.cross(next));
        way.extend((1..12).map(|k| {
            let (sin, cos) = (f64::from(k) * std::f64::consts::PI / 24.0).sin_cos();
            (middle, still + (from - still) * cos + (to - still) * sin)
        }));
    }
    way
}

/// What of the body inside `way` faces the viewer: its shape on screen. Where `way` turns behind the body the shape follows
/// the outline.
fn seen(inv: DQuat, way: &[Spot]) -> Vec<DVec2> {
    let at: Vec<(DVec2, f64)> = way.iter().map(|(p, n)| ((inv * (*p + *n * BEVEL)).truncate(), (inv * *n).z - 1e-6)).collect();
    let n = at.len();
    let shown = |i: usize| at[i % n].1 > 0.0;
    let Some(first) = (0..n).find(|i| shown(*i) && !shown(i + n - 1)).or(shown(0).then_some(0)) else { return Vec::new() };
    let outline = silhouette(inv, 0.0);
    let (mut shape, mut left) = (Vec::with_capacity(n + outline.len()), DVec2::ZERO);
    for i in first..first + n {
        let ((p, a), (q, b)) = (at[i % n], at[(i + 1) % n]);
        if shown(i) {
            shape.push(p);
        }
        if shown(i) != shown(i + 1) {
            let turn = p.lerp(q, a / (a - b));
            if shown(i) {
                left = turn;
            } else {
                shape.extend(along(&outline, left, turn));
            }
            shape.push(turn);
        }
    }
    shape
}

/// The corners of `outline` on its shorter way from `from` to `to`, two points on it.
fn along(outline: &[DVec2], from: DVec2, to: DVec2) -> Vec<DVec2> {
    let n = outline.len();
    let side = |p: DVec2| (0..n).map(|i| (i, to_side(p, outline[i], outline[(i + 1) % n]))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |x| x.0);
    let (i, j) = (side(from), side(to));
    let length = |way: &[DVec2]| {
        let on = [&[from], way, &[to]].concat();
        on.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>()
    };
    let ahead: Vec<DVec2> = (0..(j + n - i) % n).map(|k| outline[(i + 1 + k) % n]).collect();
    let back: Vec<DVec2> = (0..(i + n - j) % n).map(|k| outline[(i + n - k) % n]).collect();
    if length(&ahead) <= length(&back) { ahead } else { back }
}

/// What lights in direction `at` (a face, an edge or a corner) as far as it faces the viewer: its shape on screen.
fn lit(inv: DQuat, at: [i8; 3]) -> Vec<DVec2> {
    let dir = CubeCell(at).dir();
    if at.iter().filter(|x| **x != 0).count() > 1 {
        return seen(inv, &border(at));
    }
    if (inv * dir).z <= 1e-6 {
        return Vec::new();
    }
    let (u, v) = face_axes(at);
    let end = FACE_END;
    let patch = rounded(&[DVec2::new(-end, -end), DVec2::new(end, -end), DVec2::new(end, end), DVec2::new(-end, end)], LIT_ROUND);
    patch.into_iter().map(|p| (inv * (dir * HALF_EDGE + u * p.x + v * p.y)).truncate()).collect()
}

/// What lights with the pointer at `p` (as for [`widget_hit`]): what a click there picks, but the edge under the pointer
/// where that is a face turned away, seen in the gaps and along the outline.
pub fn lit_at(rotation: DQuat, p: DVec2) -> Option<CubeCell> {
    let cell = widget_hit(rotation, p)?;
    let inv = rotation.inverse();
    let near = |n: DVec3| (inv * n).z > 1e-6;
    let is_face = cell.0.iter().filter(|x| **x != 0).count() == 1;
    if Arrow::of(cell).is_some() || !is_face || near(cell.dir()) {
        return Some(cell);
    }
    edges_from(inv, p).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(edge, _)| edge)
}

/// The edges that can light, each with how far `p` is from it.
fn edges_from(inv: DQuat, p: DVec2) -> impl Iterator<Item = (CubeCell, f64)> {
    let edges = (0..3).flat_map(|k| [(-1, -1), (-1, 1), (1, -1), (1, 1)].map(|(a, b)| CubeCell(std::array::from_fn(|i| if i == k { 0 } else if i == (k + 1) % 3 { a } else { b }))));
    // (Not one so edge-on that nobody would see it light.)
    let shown = edges.map(move |edge| (edge, reach(inv, edge.0.map(f64::from).into()))).filter(|(_, shape)| area(shape).abs() > 2.0 * LIT_LEAST);
    shown.map(move |(edge, shape)| (edge, distance(p, &shape)))
}

/// The area on screen that counts as the edge `at` where the pointer lies nearest to it ([`lit_at`]): a band over both its
/// faces, square across its ends, as far as the body goes.
fn reach(inv: DQuat, at: DVec3) -> Vec<DVec2> {
    let middle = (inv * at).truncate() * HALF_EDGE;
    let along = (inv * DVec3::from_array(at.to_array().map(|x| if x == 0.0 { 1.0 } else { 0.0 }))).truncate();
    let (run, across) = (along * EDGE_END, along.normalize_or(DVec2::X).perp());
    // How far it runs on the face across the axis `b`: back along the edge's other axis, `a`.
    let far = |a: DVec3, b: DVec3| ((inv * b).z * at.dot(b) > 1e-6).then(|| (inv * a).truncate().dot(across) * -at.dot(a) * (HALF_EDGE - EDGE_FROM));
    let mut axes = DVec3::AXES.into_iter().filter(|a| at.dot(*a) != 0.0);
    let (Some(a), Some(b)) = (axes.next(), axes.next()) else { return Vec::new() };
    // With one of them turned away it ends at the outline.
    let sides = match (far(a, b), far(b, a)) {
        (Some(p), Some(q)) => (p, q),
        (Some(p), None) | (None, Some(p)) => (p, -p.signum() * HALF_EDGE),
        (None, None) => return Vec::new(),
    };
    let (left, right) = (across * sides.0, across * sides.1);
    on_body(inv, rounded(&[middle - run + left, middle + run + left, middle + run + right, middle - run + right], LIT_ROUND))
}

/// What of `poly` lies on the body.
fn on_body(inv: DQuat, poly: Vec<DVec2>) -> Vec<DVec2> {
    let outline = silhouette(inv, 0.0);
    let turn = area(&outline).signum();
    (0..outline.len()).fold(poly, |poly, i| {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        cut(&poly, a, (b - a).perp() * turn)
    })
}

/// The part of `poly` on the side of the line through `from` that `side` points to.
fn cut(poly: &[DVec2], from: DVec2, side: DVec2) -> Vec<DVec2> {
    let inside = |p: DVec2| (p - from).dot(side);
    (0..poly.len()).flat_map(|i| {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (a, b) = (inside(p), inside(q));
        [(a >= 0.0).then_some(p), ((a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0)).then(|| p.lerp(q, a / (a - b)))]
    }).flatten().collect()
}

/// From `p` to `poly`, 0 inside it.
fn distance(p: DVec2, poly: &[DVec2]) -> f64 {
    if point_in_poly(p, poly) {
        return 0.0;
    }
    (0..poly.len()).map(|i| to_side(p, poly[i], poly[(i + 1) % poly.len()])).fold(f64::MAX, f64::min)
}

/// From `p` to the line from `a` to `b`.
fn to_side(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    p.distance(a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0))
}

/// Twice the area of `poly`, below 0 when it runs clockwise.
fn area(poly: &[DVec2]) -> f64 {
    (0..poly.len()).map(|i| poly[i].perp_dot(poly[(i + 1) % poly.len()])).sum()
}

/// `poly` with its corners rounded by `r`.
fn rounded(poly: &[DVec2], r: f64) -> Vec<DVec2> {
    let n = poly.len();
    let mut out = Vec::with_capacity(n * 7);
    for i in 0..n {
        let (a, b, c) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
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

    if let Some(cell) = cube.hover.filter(|cell| Arrow::of(*cell).is_none()) {
        out.fill_exact(&exact(vec![lit(inv, cell.0)]), c.hover);
    }

    // Over what lights: the names stay whole.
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
    use super::super::view_cube::{WIDGET_PX, face_label, widget_hit};
    use super::*;
    use crate::{Camera, StandardView};

    const COLORS: SolidColors = SolidColors {
        body: [0.87, 0.87, 0.87, 1.0],
        light: Light { sky: 0.6, ground: 0.58, key: 0.45, wrap: 0.2, fill: 0.12, rim: 0.1, gloss: 0.3 },
        shade: 1.0,
        rim: 0.2,
        outline: [0.0, 0.0, 0.0, 0.13],
        label: [0.0, 0.0, 0.0, 1.0],
        hover: [0.1, 0.4, 0.9, 0.5],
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
        v.extend([(20.0, -35.0), (130.0, 12.0), (-100.0, 70.0)].map(from));
        v
    }

    /// The view from `az` degrees round the cube (0: Right, -90: Front) and `el` above it.
    fn from((az, el): (f64, f64)) -> DQuat {
        let (az, el) = (az.to_radians(), el.to_radians());
        Camera::look_rotation(-DVec3::new(el.cos() * az.cos(), el.cos() * az.sin(), el.sin()), DVec3::Z)
    }

    /// What a click picks at a widget point: a digit for an arrow, a letter for a piece of the cube.
    fn picked(rotation: DQuat, p: DVec2) -> char {
        let Some(cell) = widget_hit(rotation, p) else { return '.' };
        if let Some(k) = Arrow::of(cell).and_then(|a| Arrow::ALL.iter().position(|b| *b == a)) {
            return char::from(b'1' + k as u8);
        }
        letter(cell)
    }

    fn letter(cell: CubeCell) -> char {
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

    /// Wherever the pointer is on the cube, what lights lies under it or at most 2 px away, a corner at most 8 px; beside the
    /// cube, at most that much further than the cube itself.
    #[test]
    fn what_lights_is_under_the_pointer() {
        for (k, rotation) in views().into_iter().enumerate() {
            let inv = rotation.inverse();
            let outline = silhouette(inv, 0.0);
            let mut pieces = std::collections::HashMap::new();
            let spots = (-75..=75).flat_map(|i| (-75..=75).map(move |j| DVec2::new(f64::from(i), f64::from(j))));
            for p in spots {
                let picked = widget_hit(rotation, p);
                let Some(cell) = lit_at(rotation, p) else {
                    assert_eq!(picked, None, "view {k}, {p}: nothing lights");
                    continue;
                };
                assert!(cell.0.iter().filter(|x| **x != 0).count() == 2 || Some(cell) == picked, "view {k}, {p}: {cell:?} lights, a click picks {picked:?}");
                if Arrow::of(cell).is_some() {
                    continue;
                }
                let shape = pieces.entry(cell).or_insert_with(|| lit(inv, cell.0));
                let away = distance(p, shape) - distance(p, &outline);
                // (The disc that takes the pointer for a corner is round on screen; what lights there narrows with its faces.)
                let far = if cell.0.contains(&0) { 2.0 } else { 8.0 };
                assert!(away <= far, "view {k}, {p}: {cell:?} lights {away:.2} px away");
            }
            assert!(pieces.len() >= 7, "view {k}: {} pieces", pieces.len());
        }
    }

    /// Where what lights isn't what a click picks (the pointer is on a face turned away) it is the edge it always was:
    /// `cube_lights.txt` holds one map per view as `cube_targets.txt` does, `.` where the two are the same
    /// and `?` where two edges are as near. (On the border between two edges rounding decides, not alike on every processor:
    /// there, within a billionth of a pixel, either of the two will do.)
    #[test]
    fn every_spot_lights_what_it_always_did() {
        let rows: Vec<&str> = include_str!("cube_lights.txt").lines().filter(|l| !l.is_empty()).collect();
        assert_eq!(rows.len(), views().len() * 50);
        for (k, (rotation, map)) in views().into_iter().zip(rows.chunks(50)).enumerate() {
            for (j, row) in map.iter().enumerate() {
                let now: String = (0..50).zip(row.chars()).map(|(i, was)| {
                    let p = DVec2::new(f64::from(i) * 3.0 - 74.63, 74.39 - j as f64 * 3.0);
                    let now = lit_at(rotation, p).filter(|cell| Some(*cell) != widget_hit(rotation, p)).map_or('.', letter);
                    let from = |edge: char| edges_from(rotation.inverse(), p).find(|(cell, _)| letter(*cell) == edge).map(|(_, away)| away);
                    let on_border = now != was && from(now).zip(from(was)).is_some_and(|(a, b)| (a - b).abs() < 1e-9);
                    if was == '?' || on_border { was } else { now }
                }).collect();
                assert_eq!(now, *row, "view {k}, row {j}");
            }
        }
    }

    /// The sides of what lights on the cube: per face the way it looks and the line from one spot to the other, per bevel the middle of its
    /// curve with the two ways it turns between.
    #[derive(Default)]
    struct Sides {
        lines: Vec<(DVec3, [DVec3; 2])>,
        curves: Vec<(DVec3, [DVec3; 2], f64)>,
    }

    fn sides(at: [i8; 3]) -> Sides {
        let core = HALF_EDGE - BEVEL;
        let mut sides = Sides::default();
        let axes: [DVec3; 3] = std::array::from_fn(|i| DVec3::AXES[i] * if at[i] == 0 { 1.0 } else { f64::from(at[i]) });
        for k in 0..3 {
            let (a, b, c) = (axes[k], axes[(k + 1) % 3], axes[(k + 2) % 3]);
            if !at.contains(&0) {
                // A corner: the bevel between `a` and `b`, and the lines on both beside it.
                let to = c * CORNER_FROM;
                sides.curves.push(((a + b) * core + to, [a, b], BEVEL));
                sides.lines.extend([(a, b), (b, a)].map(|(n, m)| (n, [m * (CORNER_FROM + LIT_ROUND), m * core].map(|p| n * HALF_EDGE + p + to))));
            } else if at[(k + 2) % 3] == 0 {
                // The edge between `a` and `b`, whose ends lie on the bevels beyond it.
                let round = (BEVEL * BEVEL - (EDGE_END - core).powi(2)).sqrt();
                for end in [c * EDGE_END, c * -EDGE_END] {
                    sides.curves.push(((a + b) * core + end, [a, b], round));
                    sides.lines.extend([(a, b), (b, a)].map(|(n, m)| (n * round + end - end.clamp_length_max(core), [m * (EDGE_FROM + LIT_ROUND), m * core].map(|p| n * (core + round) + p + end))));
                }
                let run = c * (EDGE_END - LIT_ROUND);
                sides.lines.extend([(a, b), (b, a)].map(|(n, m)| (n, [-run, run].map(|p| n * HALF_EDGE + m * EDGE_FROM + p))));
            }
        }
        sides
    }

    fn beside(p: DVec2, shape: &[DVec2]) -> f64 {
        (0..shape.len()).map(|i| to_side(p, shape[i], shape[(i + 1) % shape.len()])).fold(f64::MAX, f64::min)
    }

    /// However the cube is turned, what lights along its edges and at its corners lies on its surface: on a face its sides
    /// run along the cube's edges beside them, on a bevel they take the bevel's curve, and nothing leaves the body.
    #[test]
    fn what_lights_follows_the_cube() {
        let mut turns = views();
        turns.extend([(-64.0, 14.0), (-59.5, 30.5), (-55.0, 64.0), (-148.0, -22.0), (-78.0, 6.0), (35.0, 80.0)].map(from));
        let pieces: Vec<[i8; 3]> = (0..27).map(|i| [i / 9 - 1, i / 3 % 3 - 1, i % 3 - 1]).filter(|c| c.iter().filter(|x| **x != 0).count() > 1).collect();
        let (mut lines, mut curves) = (0, 0);
        for (k, rotation) in turns.into_iter().enumerate() {
            let inv = rotation.inverse();
            let on_screen = |p: DVec3| (inv * p).truncate();
            let outline = silhouette(inv, 0.0);
            for at in &pieces {
                let (shape, sides) = (lit(inv, *at), sides(*at));
                for p in &shape {
                    assert!(distance(*p, &outline) < 0.05, "view {k}, {at:?}: {p} lights beside the cube");
                }
                // (A side less than 1 px long on screen has no direction to see.)
                for (_, line) in sides.lines.iter().filter(|(n, l)| (inv * *n).z > 0.0 && on_screen(l[1] - l[0]).length() > 1.0) {
                    let [from, to] = line.map(on_screen);
                    let on: Vec<DVec2> = shape.iter().copied().filter(|p| to_side(*p, from, to) < 0.05).collect();
                    let first = on.iter().copied().min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
                    let last = on.iter().copied().min_by(|a, b| a.distance(to).total_cmp(&b.distance(to)));
                    let (Some(first), Some(last)) = (first, last) else { panic!("view {k}, {at:?}: no side from {from} to {to}") };
                    let axis = (line[1] - line[0]).normalize();
                    let edge = on_screen(axis * 2.0 * HALF_EDGE);
                    assert!((last - first).length() > 0.95 * from.distance(to), "view {k}, {at:?}: the side from {from} to {to} breaks");
                    assert!((last - first).angle_to(edge).abs().to_degrees() < 0.5, "view {k}, {at:?}: a side leans off the cube's edge");
                    lines += 1;
                }
                for (middle, [a, b], round) in &sides.curves {
                    let out = *middle - (*a + *b) * middle.dot(*a);
                    let tip = (out - out.clamp(DVec3::splat(BEVEL - HALF_EDGE), DVec3::splat(HALF_EDGE - BEVEL))) / BEVEL;
                    for i in 0..=18 {
                        let (sin, cos) = (f64::from(i) * 5.0).to_radians().sin_cos();
                        let turned = (*a * cos + *b * sin) * *round;
                        if (inv * (turned / BEVEL + tip)).z > 0.0 {
                            let off = beside(on_screen(*middle + turned), &shape);
                            assert!(off < 0.3, "view {k}, {at:?}: a side leaves the bevel's curve by {off:.2} px");
                            curves += 1;
                        }
                    }
                }
            }
        }
        assert!(lines > 500 && curves > 2000, "{lines} sides and {curves} spots on bevels");
    }

    /// Seen straight on the pieces are plain: a strip along an edge, a square in a corner, up to the outline.
    #[test]
    fn straight_on_the_pieces_are_plain() {
        let inv = Camera::rotation_for(StandardView::Front).inverse();
        let plain = |at: [i8; 3], low: DVec2| {
            let shape = lit(inv, at);
            let far = 2.0 * HALF_EDGE;
            let high = DVec2::new(far, if at[2] == 0 { -low.y } else { far });
            let square = on_body(inv, rounded(&[low, DVec2::new(high.x, low.y), high, DVec2::new(low.x, high.y)], LIT_ROUND));
            let off = |a: &[DVec2], b: &[DVec2]| a.iter().map(|p| beside(*p, b)).fold(0.0, f64::max);
            let off = off(&shape, &square).max(off(&square, &shape));
            assert!(off < 0.05, "{at:?} is {off:.3} px off");
        };
        plain([1, -1, 0], DVec2::new(0.69, -0.9) * HALF_EDGE);
        plain([1, -1, 1], DVec2::new(0.39, 0.39) * HALF_EDGE);
    }

    /// The picture changes where the hovered piece is and nowhere else.
    #[test]
    fn only_the_hovered_piece_lights() {
        for (k, rotation) in views().into_iter().enumerate() {
            let inv = rotation.inverse();
            let grid: Vec<DVec2> = (0..50).flat_map(|i| (0..50).map(move |j| DVec2::new(f64::from(i) * 3.0 + 1.37, f64::from(j) * 3.0 + 1.61))).collect();
            let spot = |p: &DVec2| DVec2::new(p.x - CENTER[0], CENTER[1] - p.y);
            let idle: Vec<[f32; 3]> = { let out = drawn(rotation, None); grid.iter().map(|p| out.pixel(*p)).collect() };
            let mut cells: Vec<CubeCell> = grid.iter().filter_map(|p| lit_at(rotation, spot(p))).filter(|c| Arrow::of(*c).is_none()).collect();
            cells.sort_by_key(|c| c.0);
            cells.dedup();
            for cell in cells {
                let (out, shape) = (drawn(rotation, Some(cell)), lit(inv, cell.0));
                let mut any = false;
                for (p, was) in grid.iter().zip(&idle) {
                    let changed = out.pixel(*p).iter().zip(was).any(|(a, b)| (a - b).abs() > 0.05);
                    any |= changed;
                    assert!(!changed || distance(spot(p), &shape) < 1.0, "view {k}, {cell:?} lights {p} too");
                }
                assert!(any, "view {k}, {cell:?} lights nothing");
            }
        }
    }

    /// The names' ink is the same whatever lights beside or under them (here all but them is white), and 2 px stay free
    /// between a name and what lights along an edge.
    #[test]
    fn names_stay_whole() {
        let white = [1.0; 4];
        let colors = SolidColors { body: white, shade: 0.0, outline: white, label: [0.0, 0.0, 0.0, 1.0], hover: [1.0, 1.0, 1.0, 0.5], hover_strong: white, arrow: white, axes: [white; 3], ..COLORS };
        // Each name's width and where its ink starts and ends along it, em: a stroke at both ends and in the middle, and
        // spots all over them.
        const NAMES: [(f64, f64, f64); 6] = [(2.709, 0.079, 2.663), (2.457, 0.079, 2.439), (2.015, 0.079, 1.970), (2.605, 0.079, 2.560), (1.945, 0.031, 1.892), (3.801, 0.079, 3.735)];
        const LOW: f64 = -0.25;
        const HIGH: f64 = 0.78;
        let on_face = |n: [i8; 3], ink: &dyn Fn(f64) -> Vec<DVec2>| {
            let (width, from, to) = NAMES[FACES.iter().position(|f| f.0 == n).unwrap()];
            face_label(n, width, name_size(width), &[from, (from + to) / 2.0 - 0.15, to - 0.3].map(ink))
        };
        let stroke = |x: f64| [(0.0, 0.0), (0.3, 0.0), (0.3, 0.72), (0.0, 0.72)].map(|(u, v)| DVec2::new(x + u, v)).to_vec();
        let dots = |x: f64| (0..24).map(|i| DVec2::new(x + 0.03 + f64::from(i % 4) * 0.08, 0.06 + f64::from(i / 4) * 0.12)).collect();
        // The strokes' sides, as far down and up as letters go.
        let sides = |x: f64| (0..=20).flat_map(|i| [x, x + 0.3].map(|x| DVec2::new(x, LOW + (HIGH - LOW) * f64::from(i) / 20.0))).collect();
        let names: Vec<_> = FACES.map(|(n, _)| (n, std::sync::Arc::new(on_face(n, &stroke)))).into();
        let classic = super::super::CubeColors { face: white, frame: white, highlight: white, label: white, axes: [white; 3] };
        let mut crossed = 0;
        for (k, rotation) in views().into_iter().enumerate() {
            let inv = rotation.inverse();
            let seen = |ink: &dyn Fn(f64) -> Vec<DVec2>, least: f64| -> Vec<DVec2> {
                let faces = FACES.into_iter().filter(|(n, _)| (inv * CubeCell(*n).dir()).z > least);
                faces.flat_map(|(n, _)| on_face(n, ink).concat()).map(|q| (inv * q).truncate()).collect()
            };
            // (A face turned further than that is nearly edge-on: its name has faded to less than half.)
            let (spots, letters) = (seen(&dots, 0.3), seen(&sides, 0.15));
            let ink = |hover: Option<CubeCell>| -> Vec<f32> {
                let cube = ViewCube { origin: [0.0; 2], hover, face_labels: names.clone(), axis_labels: None, colors: classic, solid: Some(colors) };
                let mut out = OverlayDraw::default();
                build(&cube, &colors, rotation, 1.0, &mut out);
                spots.iter().map(|p| 1.0 - out.pixel(DVec2::new(CENTER[0] + p.x, CENTER[1] - p.y))[0]).collect()
            };
            let idle = ink(None);
            assert!(idle.iter().filter(|i| **i > 0.5).count() * 2 > spots.len(), "view {k}: the names are pale");
            let grid = (-20..=20).flat_map(|i| (-20..=20).map(move |j| DVec2::new(f64::from(i), f64::from(j)) * 3.0));
            let cells: std::collections::HashSet<CubeCell> = grid.filter_map(|p| lit_at(rotation, p)).filter(|c| Arrow::of(*c).is_none()).collect();
            for cell in cells {
                let shape = lit(inv, cell.0);
                if cell.0.iter().filter(|x| **x != 0).count() == 2 {
                    let clear = letters.iter().map(|p| distance(*p, &shape)).fold(f64::MAX, f64::min);
                    assert!(clear >= 2.0, "view {k}, {cell:?} lights {clear:.2} px from a name");
                }
                for ((p, was), now) in spots.iter().zip(&idle).zip(ink(Some(cell))) {
                    assert!((was - now).abs() < 1e-3, "view {k}, {cell:?}: a name's ink at {p} goes from {was} to {now}");
                    crossed += usize::from(point_in_poly(*p, &shape));
                }
            }
        }
        assert!(crossed > 20, "nothing lights under a name ({crossed} spots)");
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
        assert_eq!(name_size(2.6), super::super::view_cube::NAME_SIZE);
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
