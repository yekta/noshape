//! Which inference point the pointer brings a mate connector to, shared by the assembly's mate dialogs and the Part
//! Studio's Mate connector (live mc-infer-1122: the same looks and reach in both). The points are
//! [`super::eval::inference_candidates`]; each view projects them to the screen itself.

use crate::reference::{Inference, Reference};
use glam::DVec2;

/// Over a face, how near (px, in x and in y: a square) the pointer brings the connector to a marker, whatever the zoom
/// (live's COORDINATESYSTEM_INFERENCE_PICK_RADIUS_PX; mc-reach-1122 R1-R3: a corner swept along the screen's x from
/// 50 px, an edge midpoint swept at 30 degrees from 58 px, 50 px in x).
pub const FACE_REACH_PX: f64 = 50.0;

/// The hovered entity's inference points as the chooser sees them: each point's reference and where it lies on the
/// screen (None: behind the eye).
pub struct OnScreen<'a> {
    pub on: &'a Reference,
    pub points: Vec<(&'a Reference, Option<DVec2>)>,
}

/// The chosen point's index, as live (asm/feel-1117 reach-corner-strip, asm-feel3-1118, mc-infer-1122, mc-reach-1122):
/// over a planar face the nearest point (the centroid too) of those within the square around the pointer, else the
/// face's centroid; over a cylinder's side the nearest of its axis's middle and ends, hidden or not, at any distance
/// (live2 12-23 MC-CYL-AXIS-ENDS); over a straight edge its midpoint or the nearer of its ends, half-way between (live
/// mc-reach-1124's 1.8 s steps; mc-infer-1122's d=10 midpoint was its laggy sweep), over an arc the nearer of its
/// centre and its midpoint. `entered`:
/// the pointer has just come onto the entity, so the face's centroid (its points from the next move on: live2
/// place-1118 21:05); a spline face has none, so its edges' nearest at once. Shift locks the entity, not the point: the same rule wherever the pointer is (mc-infer-1122
/// shift.png). Other entities (a vertex): the nearest point.
pub fn choose(s: &OnScreen, pointer: DVec2, entered: bool) -> Option<usize> {
    let near = s.points.iter().enumerate().filter_map(|(i, (r, at))| Some((i, *r, (*at)? - pointer)));
    // A corner offered as each of its edges' end: the edge whose midpoint is nearer the pointer.
    let edge_reach = |r: &Reference| {
        let Reference::Implicit { on, inference: Inference::Vertex | Inference::VertexEnd } = r else { return 0.0 };
        s.points
            .iter()
            .find_map(|(m, at)| matches!(m, Reference::Implicit { on: e, inference: Inference::Midpoint } if e == on).then_some(*at).flatten())
            .map_or(f64::MAX, |at| (at - pointer).length())
    };
    let nearest = |a: &(usize, &Reference, DVec2), b: &(usize, &Reference, DVec2)| {
        let (da, db) = (a.2.length(), b.2.length());
        if (da - db).abs() < 0.5 { edge_reach(a.1).total_cmp(&edge_reach(b.1)).then(da.total_cmp(&db)) } else { da.total_cmp(&db) }
    };
    let first = s.points.first().map(|(r, _)| *r);
    // A spline face has no point of its own, only its edges': the nearest from the first move on (live
    // asm-import-step-fastened-top-to-spline-face-ok s15: one move onto it, then the click).
    let edges_only = matches!((s.on, first), (Reference::Face(_), Some(Reference::Implicit { inference: Inference::Midpoint, .. })));
    let primary = first.is_some_and(is_primary) && !edges_only;
    if !primary || !matches!(s.on, Reference::Face(_) | Reference::Edge(_)) {
        return near.min_by(nearest).map(|(i, ..)| i);
    }
    let axis = matches!(s.points.first(), Some((Reference::Implicit { inference: Inference::MidAxis, .. }, _)));
    let best = match s.on {
        Reference::Face(_) if !entered && axis => near.min_by(nearest),
        Reference::Face(_) if !entered => near.filter(|(.., d)| d.x.abs().max(d.y.abs()) <= FACE_REACH_PX).min_by(nearest),
        // Along an edge its midpoint or the nearer end, switching half-way (live mc-reach-1124: the corner end, Z along
        // the edge, from 27 px of a 56 px half).
        // An arc: the nearer of its centre and its midpoint (qa FEEL-MC-ARC-PICK-VERTEX-ASM: live's hinge knuckle, a
        // 270 degree arc, closes on the centre picked 4 mm from the arc's end; live spline-fillet-asm: Fillet 1's
        // quarter arc picked 15 degrees off its middle takes the midpoint); its ends from the vertices themselves.
        Reference::Edge(_) if matches!(s.points.first(), Some((Reference::Implicit { inference: Inference::CenterRim, .. }, _))) => {
            near.filter(|(i, r, _)| *i == 0 || matches!(r, Reference::Implicit { inference: Inference::Midpoint, .. })).min_by(|a, b| a.2.length().total_cmp(&b.2.length()))
        }
        Reference::Edge(_) => near.filter(|(i, r, _)| *i == 0 || matches!(r, Reference::Implicit { inference: Inference::Vertex | Inference::VertexEnd, .. })).min_by(|a, b| a.2.length().total_cmp(&b.2.length())),
        _ => None,
    };
    Some(best.map_or(0, |(i, ..)| i))
}

/// Whether a hovered vertex shows its connector glyph: reached from a face or an edge (or another vertex reached so)
/// it does, straight from empty space it doesn't (live mc-infer-1122 reach-corner d=6..0, timing.json corner rows).
/// `before`: the entity hovered last and whether it showed the glyph.
pub fn vertex_glyph(now: &Reference, before: Option<(&Reference, bool)>) -> bool {
    matches!(now, Reference::Vertex(_)) && before.is_some_and(|(r, glyph)| !matches!(r, Reference::Vertex(_)) || glyph)
}

/// The entity's own first point: a face's centroid (a cylinder side's axis midpoint), an edge's midpoint (a circle's
/// centre).
fn is_primary(r: &Reference) -> bool {
    match r {
        Reference::Implicit { inference: Inference::Centroid | Inference::MidAxis, on } => matches!(**on, Reference::Face(_)),
        Reference::Implicit { inference: Inference::Midpoint | Inference::CenterRim, on } => matches!(**on, Reference::Edge(_)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::reference::{FeatureId, Role, TopoName};
    use std::sync::Arc;

    fn implicit(on: &Reference, inference: Inference) -> Reference {
        Reference::Implicit { on: Box::new(on.clone()), inference }
    }

    fn face() -> TopoName {
        TopoName::Face { feature: FeatureId(1), role: Role::CapEnd(None) }
    }

    fn edge() -> TopoName {
        TopoName::Edge { faces: [Arc::new(face()), Arc::new(face())], ordinal: 0 }
    }

    /// A face's centroid at the origin, a corner 67 px off and an edge midpoint 40 px off (the Part Studio's view in
    /// mc-infer-1122); the centroid competes as one of the points. Zoomed in (mc-reach-1122 R1-R3) a marker takes the
    /// connector within 50 px in x and y however far the centroid is.
    #[test]
    fn a_face_takes_a_point_in_its_square_else_its_centroid() {
        let (face, edge) = (Reference::Face(face()), Reference::Edge(edge()));
        let (c, k, m) = (implicit(&face, Inference::Centroid), implicit(&face, Inference::Vertex), implicit(&edge, Inference::Midpoint));
        let s = OnScreen { on: &face, points: vec![(&c, Some(DVec2::ZERO)), (&k, Some(DVec2::new(60.0, 30.0))), (&m, Some(DVec2::new(0.0, 40.0)))] };
        assert_eq!(choose(&s, DVec2::new(10.0, 5.0), false), Some(0), "far from both: the centroid");
        assert_eq!(choose(&s, DVec2::new(60.0, 30.0), true), Some(0), "just entered: the centroid");
        assert_eq!(choose(&s, DVec2::new(40.0, 20.0), false), Some(1), "the corner within 50 px in x and y");
        assert_eq!(choose(&s, DVec2::new(5.0, 10.0), false), Some(0), "the midpoint 30 px off, the centroid nearer");
        assert_eq!(choose(&s, DVec2::new(0.0, 30.0), false), Some(2), "the midpoint 10 px off, the centroid 30");
        let zoomed = OnScreen { on: &face, points: vec![(&c, Some(DVec2::ZERO)), (&k, Some(DVec2::new(245.0, 0.0))), (&m, Some(DVec2::new(-212.0, 122.5)))] };
        assert_eq!(choose(&zoomed, DVec2::new(195.0, 0.0), false), Some(1), "4x: the corner 50 px off");
        assert_eq!(choose(&zoomed, DVec2::new(193.0, 0.0), false), Some(0), "4x: the corner 52 px off: the centroid");
        let toward_mid = |d: f64| DVec2::new(-212.0, 122.5) * (1.0 - d / 245.0);
        assert_eq!(choose(&zoomed, toward_mid(56.0), false), Some(2), "4x: the midpoint 56 px off at 30 degrees");
        assert_eq!(choose(&zoomed, toward_mid(60.0), false), Some(0), "4x: the midpoint 60 px off: the centroid");
    }

    /// Live2 12-23 MC-CYL-AXIS-ENDS (r 5, h 60): the first move the middle, then the nearest at any distance.
    #[test]
    fn a_cylinders_side_takes_its_middle_first_then_the_nearest_of_its_axis() {
        let side = Reference::Face(face());
        let [m, t, b] = [Inference::MidAxis, Inference::TopAxis, Inference::BottomAxis].map(|i| implicit(&side, i));
        let s = OnScreen { on: &side, points: vec![(&m, Some(DVec2::ZERO)), (&t, Some(DVec2::new(0.0, -200.0))), (&b, Some(DVec2::new(0.0, 200.0)))] };
        for (y, later) in [(-190.0, 1), (-104.0, 1), (-96.0, 0), (0.0, 0), (96.0, 0), (104.0, 2)] {
            let at = DVec2::new(30.0, y);
            assert_eq!((choose(&s, at, true), choose(&s, at, false)), (Some(0), Some(later)), "{y} px from the middle");
        }
    }

    #[test]
    fn an_edge_takes_its_nearer_end_past_half_way() {
        let edge = Reference::Edge(edge());
        let (m, e) = (implicit(&edge, Inference::Midpoint), implicit(&edge, Inference::Vertex));
        // Live mc-reach-1124: the midpoint to 26 px, the corner end from 27 px of the 56.2 px half.
        let s = OnScreen { on: &edge, points: vec![(&m, Some(DVec2::ZERO)), (&e, Some(DVec2::new(56.2, 0.0)))] };
        assert_eq!(choose(&s, DVec2::new(26.0, 0.0), false), Some(0), "26 px along: the midpoint");
        assert_eq!(choose(&s, DVec2::new(29.0, 0.0), false), Some(1), "29 px along: the corner end");
        assert_eq!(choose(&s, DVec2::new(46.0, 0.0), false), Some(1), "10 px from the corner: its end");
    }

    /// A spline side's corner is offered as both its edges' end: the edge nearer the pointer wins (live
    /// asm-spline-fastened-block-to-spline-face: from the side's middle, along the spline; rq-1128: by the straight
    /// side, up it).
    #[test]
    fn a_corner_of_two_edges_goes_with_the_nearer_edge() {
        let (side, spline) = (Reference::Edge(edge()), Reference::Edge(TopoName::Edge { faces: [Arc::new(face()), Arc::new(face())], ordinal: 1 }));
        let face = Reference::Face(face());
        let (ms, mc) = (implicit(&side, Inference::Midpoint), implicit(&spline, Inference::Midpoint));
        let (ks, kc) = (implicit(&side, Inference::Vertex), implicit(&spline, Inference::VertexEnd));
        let corner = DVec2::new(30.0, 0.0);
        let points = vec![(&ms, Some(DVec2::new(30.0, -60.0))), (&ks, Some(corner)), (&mc, Some(DVec2::new(-30.0, 10.0))), (&kc, Some(corner + DVec2::new(1e-9, 0.0)))];
        let s = OnScreen { on: &face, points };
        assert_eq!(choose(&s, DVec2::new(10.0, 5.0), false), Some(3), "nearer the spline: its end");
        assert_eq!(choose(&s, DVec2::new(35.0, -15.0), false), Some(1), "nearer the side: its end");
        assert_eq!(choose(&s, DVec2::new(10.0, 5.0), true), Some(3), "just entered: the same, a spline face has no middle of its own");
        assert_eq!(choose(&s, DVec2::new(-30.0, 90.0), false), Some(2), "80 px from every point: still the nearest");
    }

    /// qa FEEL-MC-ARC-PICK-VERTEX-ASM (hinge knuckle, a 270 degree arc): live takes the arc's centre even 4 mm from its
    /// end; the end vertex only from the vertex itself.
    #[test]
    fn an_arc_takes_the_nearer_of_its_centre_and_its_midpoint() {
        let edge = Reference::Edge(edge());
        let (c, m, e) = (implicit(&edge, Inference::CenterRim), implicit(&edge, Inference::Midpoint), implicit(&edge, Inference::Vertex));
        let s = OnScreen { on: &edge, points: vec![(&c, Some(DVec2::ZERO)), (&m, Some(DVec2::new(-70.0, -70.0))), (&e, Some(DVec2::new(100.0, 0.0)))] };
        assert_eq!(choose(&s, DVec2::new(100.0, 8.0), false), Some(0), "8 px from the end: the centre");
        assert_eq!(choose(&s, DVec2::new(-60.0, -80.0), false), Some(1), "near its midpoint: the midpoint (live Fillet 1's arc)");
    }

    #[test]
    fn a_vertex_shows_its_glyph_only_when_reached_from_a_face_or_edge() {
        let (v, f) = (Reference::Vertex(TopoName::Vertex { faces: Arc::from([Arc::new(face())]), ordinal: 0 }), Reference::Face(face()));
        assert!(!vertex_glyph(&v, None), "from empty space");
        assert!(vertex_glyph(&v, Some((&f, false))), "from its face");
        assert!(vertex_glyph(&v, Some((&v, true))), "from a vertex reached from a face");
        assert!(!vertex_glyph(&v, Some((&v, false))), "from a vertex reached from empty space");
        assert!(!vertex_glyph(&f, Some((&f, false))), "not a vertex");
    }
}
