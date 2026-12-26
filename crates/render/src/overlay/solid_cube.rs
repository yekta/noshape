//! The new look's view cube: one solid body with bevelled edges in soft light. Its targets, arrows and axes lie where
//! [`super::view_cube`] has them, whose hit test it shares.

use super::view_cube::{Arrow, CENTER, CubeCell, FACES, HALF_EDGE, axis_label_places_with, axis_runs_with, behind_cube, face_axes, point_in_poly, rounded_square};
use super::{OverlayDraw, OverlayVertex, Rgba, ViewCube};
use crate::look::Light;
use glam::{DQuat, DVec2, DVec3};

/// The solid cube's colours (straight alpha).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidColors {
    /// The body's own colour, under the parts' light.
    pub body: Rgba,
    pub light: Light,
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
/// A hovered face's patch and its corner radius, in half edges: inside the face's flat part.
const PATCH: f64 = 0.8;
const PATCH_ROUND: f64 = 0.24;
/// How far a hovered corner reaches along its edges, in half edges, and its patch's corner radius, px.
const CORNER: f64 = 0.56;
const CORNER_ROUND: f64 = 2.0;
/// Where a hovered edge begins on the faces beside it, in half edges.
const EDGE: f64 = 0.86;
const AXIS_WIDTH: f32 = 1.5;
/// An axis letter's radius, px.
const LETTER: f64 = 5.0;

/// The size of a face's name `width` em wide ([`super::view_cube::face_label`]): readable at 100 %, a long one smaller so
/// it stays on the face's flat part.
pub fn name_size(width: f64) -> f64 {
    (2.0 * (1.0 - BEVEL / HALF_EDGE) * 0.94 / width).min(0.5)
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
    let tone = around + key + share(FILL).max(0.0) * light.fill + edge_on.powi(3) * light.rim;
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

/// The body as a grid per face: flat in the middle, its rim turned half way round each bevel.
/// Calls `quad` with the corners (position, normal) of each cell that faces the viewer.
fn body(inv: DQuat, grow: f64, mut quad: impl FnMut([(DVec3, DVec3); 4])) {
    let core = HALF_EDGE - BEVEL;
    let steps: [(f64, f64); 8] = [(-1.0, -45.0), (-1.0, -30.0), (-1.0, -15.0), (-1.0, 0.0), (1.0, 0.0), (1.0, 15.0), (1.0, 30.0), (1.0, 45.0)];
    for (n, _) in FACES {
        let normal = CubeCell(n).dir();
        let (u, v) = face_axes(n);
        let at = |i: usize, j: usize| {
            let ((su, au), (sv, av)) = (steps[i], steps[j]);
            let dir = (normal + u * au.to_radians().tan() + v * av.to_radians().tan()).normalize();
            ((normal + u * su + v * sv) * core + dir * (BEVEL + grow), dir)
        };
        for i in 0..7 {
            for j in 0..7 {
                let cell = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let [a, b, c, d] = cell.map(|(p, _)| (inv * p).truncate());
                if (c - a).perp_dot(d - b) * u.cross(v).dot(normal) > 0.0 {
                    quad(cell);
                }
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

/// The outline on screen of the body grown by `grow` px (px from the widget's centre, y up).
fn silhouette(inv: DQuat, grow: f64) -> Vec<DVec2> {
    let mut points = Vec::new();
    body(inv, grow, |cell| points.extend(cell.map(|(p, _)| (inv * p).truncate())));
    hull(points)
}

/// What of the surface points `at` (cube axes, on the sharp cube) faces the viewer, as one shape on screen.
fn seen(inv: DQuat, at: impl Iterator<Item = DVec3>) -> Vec<DVec2> {
    hull(at.map(|p| surface(p, 0.0)).filter(|(_, n)| (inv * *n).z > 0.0).map(|(p, _)| (inv * p).truncate()).collect())
}

/// A corner's patch: the bevelled corner cut off straight across, a triangle with round corners.
fn corner_patch(inv: DQuat, cell: CubeCell) -> Vec<DVec2> {
    let d = cell.dir().normalize();
    let u = d.cross(DVec3::Z).normalize();
    let v = d.cross(u);
    let tips = [DVec3::X, DVec3::Y, DVec3::Z].map(|axis| {
        let along = -axis * cell.dir().dot(axis) * (CORNER * HALF_EDGE);
        DVec2::new(along.dot(u), along.dot(v))
    });
    let edge = rounded(&tips, CORNER_ROUND);
    // Along the diagonal back on to the cube.
    let on_cube = |q: DVec2| {
        let p = u * q.x + v * q.y;
        let t = (0..3).map(|i| (HALF_EDGE - p[i] * cell.dir()[i]) / d[i].abs()).fold(f64::MAX, f64::min);
        p + d * t
    };
    seen(inv, edge.into_iter().map(on_cube).chain([cell.dir() * HALF_EDGE]))
}

/// The bevel between two faces, end to end, with a little of each beside it.
fn edge_patch(inv: DQuat, a: CubeCell, b: CubeCell) -> Vec<DVec2> {
    let (a, b) = (a.dir(), b.dir());
    let along = a.cross(b);
    let across = [(1.0, EDGE), (1.0, (EDGE + 1.0) / 2.0), (1.0, 1.0), ((EDGE + 1.0) / 2.0, 1.0), (EDGE, 1.0)];
    let steps = (-12..=12).map(|k| f64::from(k) / 12.0);
    seen(inv, steps.flat_map(|s| across.map(|(x, y)| (a * x + b * y + along * s) * HALF_EDGE)))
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
    let turn = |deg: f64, r: f64| DVec2::from_angle(deg.to_radians()) * r * DVec2::new(side, 1.0);
    let mut band: Vec<DVec2> = (0..=10).map(|k| turn(46.0 + 2.2 * f64::from(k), R + 1.25)).collect();
    let end = turn(68.0, R);
    let out = (end / R).normalize();
    let along = DVec2::new(-out.y, out.x) * side;
    band.extend((1..8).map(|k| {
        let (sin, cos) = (f64::from(k) * std::f64::consts::PI / 8.0).sin_cos();
        end + (out * cos + along * sin) * 1.25
    }));
    band.extend((0..=10).rev().map(|k| turn(46.0 + 2.2 * f64::from(k), R - 1.25)));
    let head = [turn(40.5, R), turn(47.0, R + 4.75), turn(47.0, R - 4.75)];
    vec![band, rounded(&head, 1.2)]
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
    let flat = |points: Vec<DVec3>| points.into_iter().map(|p| (inv * p).truncate()).collect::<Vec<_>>();
    let patch = |cell: CubeCell, depth: f64, size: f64| {
        let (u, v) = face_axes(cell.0);
        flat(rounded_square(cell.dir() * (depth * HALF_EDGE), u, v, size * HALF_EDGE, PATCH_ROUND * HALF_EDGE))
    };

    for a in Arrow::ALL {
        for poly in arrow_polys(a) {
            out.fill(&place(poly), if cube.hover == Some(a.cell()) { c.hover_strong } else { c.arrow }, dpr);
        }
    }
    // One shape: see-through cells that overlap would darken each other.
    out.fill(&place(silhouette(inv, OUTLINE)), c.outline, dpr);
    out.mesh(|vertices| {
        body(inv, 0.0, |cell| {
            vertices.push(cell.map(|(p, n)| {
                let q = at((inv * p).truncate()) * f64::from(dpr);
                ([q.x as f32, q.y as f32], shaded(c, inv, n))
            }));
        });
    });

    let near = |cell: CubeCell| (inv * cell.dir()).z > 1e-6;
    let hovered = cube.hover.filter(|cell| Arrow::of(*cell).is_none());
    match hovered {
        Some(cell) if cell.0.iter().all(|x| *x != 0) => out.fill(&place(corner_patch(inv, cell)), c.hover_strong, dpr),
        Some(cell) if near(cell) => out.fill(&place(patch(cell, 1.0, PATCH)), c.hover, dpr),
        // A face turned away takes the pointer in the gaps and along the outline: the edges it shows there light.
        Some(cell) => {
            let faces = FACES.map(|(n, _)| CubeCell(n));
            let beside = |a: CubeCell, b: CubeCell| a.dir().dot(b.dir()) == 0.0;
            for face in faces.into_iter().filter(|f| near(*f)) {
                // Right behind the only face in view: all round it.
                let all_round = faces.into_iter().all(|f| !near(f) || !beside(f, cell));
                for other in faces.into_iter().filter(|f| beside(*f, face) && (*f == cell || all_round)) {
                    out.fill(&place(edge_patch(inv, face, other)), c.hover_strong, dpr);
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
    let covered = |p: DVec2| point_in_poly(p, &outline);
    let runs = axis_runs_with(rotation, covered);
    for &(a, b, axis, _) in runs.iter().filter(|(a, b, _, hidden)| !hidden && a.distance(*b) > f64::from(AXIS_WIDTH)) {
        // Its round end stops at the cube where the cube hides the rest.
        let step = (b - a).normalize() * f64::from(AXIS_WIDTH) / 2.0;
        let cut = |p: DVec2| runs.iter().any(|r| r.3 && r.2 == axis && (r.0.distance(p) < 0.01 || r.1.distance(p) < 0.01));
        let (a, b) = (if cut(a) { a + step } else { a }, if cut(b) { b - step } else { b });
        out.fill_exact(&[bar(at(a), at(b), f64::from(dpr))], c.axes[axis]);
    }
    if let Some(labels) = &cube.axis_labels {
        let eye = rotation * DVec3::Z;
        for (i, ((v, alpha), label)) in axis_label_places_with(rotation, |p| letter_shown(rotation, &outline, eye, p)).into_iter().zip(labels).enumerate() {
            super::view_cube::axis_label(cube.origin, v, alpha, label, c.axes[i], dpr, out);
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
                let near = own.iter().filter(|p| lit.iter().any(|q| q.distance(**p) < 9.0)).count();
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

    /// The view a click on a face gives shows its name upright.
    #[test]
    fn a_name_stays_on_the_flat_part_of_its_face() {
        assert_eq!(name_size(2.6), 0.5);
        for width in [1.9, 2.6, 3.65, 4.8] {
            assert!(width * name_size(width) < 2.0 * (1.0 - BEVEL / HALF_EDGE));
        }
    }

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
