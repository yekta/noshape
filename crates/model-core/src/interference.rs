//! Interference detection (Onshape: Analysis tools ▸ Interference
//! detection, Part Studio): the material shared by each pair of the chosen
//! parts, with its volume, bounding box and mesh for drawing in red.

use glam::DVec3;
use noshape_kernel::Shape;

/// One interference between two parts (indices into the input list).
#[derive(Clone, Debug)]
pub struct Interference {
    pub a: usize,
    pub b: usize,
    pub volume: f64,
    pub bounds: (DVec3, DVec3),
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

/// A pair whose overlap couldn't be computed (indices into the input list), and why.
#[derive(Clone, Debug)]
pub struct NotComputed {
    pub a: usize,
    pub b: usize,
    pub reason: String,
}

/// What checking every pair found. A pair in neither list doesn't overlap.
#[derive(Clone, Debug, Default)]
pub struct Checked {
    /// How many pairs were checked.
    pub pairs: usize,
    pub overlaps: Vec<Interference>,
    pub not_computed: Vec<NotComputed>,
}

/// Every pair of `shapes` whose solids overlap by more than a sliver, and every pair that can't be told.
pub fn interferences(shapes: &[Shape]) -> Checked {
    interferences_by(shapes, |a, b| noshape_kernel::common_sure(a, b).map(|c| c.shape))
}

fn interferences_by(shapes: &[Shape], common: impl Fn(&Shape, &Shape) -> noshape_kernel::Result<Shape>) -> Checked {
    let mut out = Checked::default();
    let boxes: Vec<_> = shapes.iter().map(|s| s.bounding_box(false)).collect();
    for a in 0..shapes.len() {
        for b in a + 1..shapes.len() {
            out.pairs += 1;
            match overlap(shapes, &boxes, (a, b), &common) {
                Ok(found) => out.overlaps.extend(found),
                Err(e) => out.not_computed.push(NotComputed { a, b, reason: e.to_string() }),
            }
        }
    }
    out
}

type Boxes = Vec<noshape_kernel::Result<noshape_kernel::BoundingBox>>;

fn overlap(shapes: &[Shape], boxes: &Boxes, (a, b): (usize, usize), common: &impl Fn(&Shape, &Shape) -> noshape_kernel::Result<Shape>) -> noshape_kernel::Result<Option<Interference>> {
    let (ba, bb) = (boxes[a].clone()?, boxes[b].clone()?);
    // Boxes apart: nothing to compute.
    if ba.min.cmpgt(bb.max).any() || bb.min.cmpgt(ba.max).any() {
        return Ok(None);
    }
    let shape = common(&shapes[a], &shapes[b])?;
    let volume = noshape_kernel::mass_properties(&shape)?.mass;
    let size = (ba.max - ba.min).length().min((bb.max - bb.min).length()).max(1e-12);
    if volume <= size.powi(3) * 1e-9 {
        return Ok(None);
    }
    // The tight box (qa5 AN4: the loose one read 35.485 x 20.233 x 10 for 30 x 20 x 10). An overlap whose box or mesh
    // fails is still an overlap: the space the two boxes share, nothing drawn in red.
    let bounds = shape.bounding_box(true).map_or((ba.min.max(bb.min), ba.max.min(bb.max)), |x| (x.min, x.max));
    let mesh = noshape_kernel::tessellate(&shape, size * 2e-3, 0.3, false);
    let (positions, normals, indices) = mesh.map_or_else(|_| Default::default(), |m| (m.positions, m.normals, m.indices));
    Ok(Some(Interference { a, b, volume, bounds, positions, normals, indices }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_boxes_interfere_and_apart_ones_dont() {
        let b = |lo: [f64; 3], hi: [f64; 3]| noshape_kernel::make_box_corners(DVec3::from(lo), DVec3::from(hi)).unwrap();
        let shapes = [b([0.0; 3], [2.0, 2.0, 2.0]), b([1.0, 1.0, 1.0], [3.0, 3.0, 3.0]), b([10.0; 3], [11.0; 3])];
        let checked = interferences(&shapes);
        assert!(checked.not_computed.is_empty(), "{:?}", checked.not_computed);
        let found = checked.overlaps;
        assert_eq!(found.len(), 1);
        let i = &found[0];
        assert_eq!((i.a, i.b), (0, 1));
        assert!((i.volume - 1.0).abs() < 1e-9, "{}", i.volume);
        assert!(i.bounds.0.distance(DVec3::ONE) < 1e-6 && i.bounds.1.distance(DVec3::splat(2.0)) < 1e-6);
        assert!(!i.indices.is_empty());
    }

    /// An overlap 1 um thick counts whole (its walls were once dropped as steps: a third of the volume was left).
    #[test]
    fn a_foil_thin_overlap_has_its_whole_volume() {
        let b = |lo: [f64; 3], hi: [f64; 3]| noshape_kernel::make_box_corners(DVec3::from(lo), DVec3::from(hi)).unwrap();
        let found = interferences(&[b([0.0; 3], [0.04, 0.04, 0.02]), b([0.01; 3], [0.06, 0.03, 0.010001])]).overlaps;
        assert_eq!(found.len(), 1);
        assert!((found[0].volume - 6e-10).abs() < 6e-13, "{}", found[0].volume);
    }

    /// qa5 AN4: the size shown is the overlap's tight box (a half cylinder
    /// here: 1 × 2 × 2), not OCCT's loose one.
    #[test]
    fn interference_bounds_are_tight() {
        let frame = noshape_kernel::Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X);
        let cyl = noshape_kernel::make_cylinder(&frame, 1.0, 2.0, std::f64::consts::TAU).unwrap();
        let half = noshape_kernel::make_box_corners(DVec3::new(0.0, -2.0, 0.0), DVec3::new(2.0, 2.0, 2.0)).unwrap();
        let found = interferences(&[cyl, half]).overlaps;
        assert_eq!(found.len(), 1);
        let (lo, hi) = found[0].bounds;
        assert!(lo.distance(DVec3::new(0.0, -1.0, 0.0)) < 1e-6 && hi.distance(DVec3::new(1.0, 1.0, 2.0)) < 1e-6, "{lo} {hi}");
    }

    /// A pair whose common fails is named with its reason, never left out as if it didn't overlap; the others are found.
    #[test]
    fn a_pair_that_cant_be_computed_is_named() {
        let b = |lo: f64, hi: f64| noshape_kernel::make_box_corners(DVec3::splat(lo), DVec3::splat(hi)).unwrap();
        let shapes = [b(0.0, 2.0), b(1.0, 3.0), b(1.5, 4.0), b(10.0, 11.0)];
        let volume = |s: &Shape| noshape_kernel::mass_properties(s).unwrap().mass;
        let checked = interferences_by(&shapes, |x, y| {
            if volume(x) == volume(&shapes[0]) && volume(y) == volume(&shapes[1]) {
                return Err(noshape_kernel::KernelError::OperationFailed("no common".into()));
            }
            noshape_kernel::common(x, y).map(|c| c.shape)
        });
        let failed: Vec<_> = checked.not_computed.iter().map(|n| (n.a, n.b, n.reason.as_str())).collect();
        assert_eq!((checked.pairs, failed), (6, vec![(0, 1, "operation failed: no common")]));
        assert_eq!(checked.overlaps.iter().map(|i| (i.a, i.b)).collect::<Vec<_>>(), [(0, 2), (1, 2)]);
    }

    /// Parts that touch at a face, an edge or a corner, or whose boxes alone overlap, are computed and don't overlap.
    #[test]
    fn parts_that_only_touch_are_computed() {
        let b = |lo: [f64; 3], hi: [f64; 3]| noshape_kernel::make_box_corners(DVec3::from(lo), DVec3::from(hi)).unwrap();
        let frame = noshape_kernel::Plane::new(DVec3::new(3.0, 3.0, 0.0), DVec3::Z, DVec3::X);
        let round = noshape_kernel::make_cylinder(&frame, 1.2, 1.0, std::f64::consts::TAU).unwrap();
        let shapes = [b([0.0; 3], [2.0, 2.0, 1.0]), b([2.0, 0.0, 0.0], [3.0, 1.0, 1.0]), b([-1.0, -1.0, 0.0], [0.0, 0.0, 1.0]), b([-1.0; 3], [0.0; 3]), round];
        let checked = interferences(&shapes);
        assert!(checked.overlaps.is_empty() && checked.not_computed.is_empty(), "{:?}, {:?}", checked.overlaps.len(), checked.not_computed);
    }

    /// Box a (40 x 40 x 20 mm) with its two corners at x = 40 mm, z = 20 mm known to 1, 2 or 4 mm only shares 40 mm³ with
    /// box b: OCCT merges those corners and finds nothing, from 2 mm on without a warning. A tighter copy finds it. Nor may
    /// those 40 mm³ be missing where a bridge joins b to a leg that shares 1,000 mm³ with a's other end.
    #[test]
    fn a_pair_hidden_by_wide_corners_is_found() {
        let mm = |v: [f64; 3]| DVec3::from(v) * 1e-3;
        let b = |lo: [f64; 3], hi: [f64; 3]| noshape_kernel::make_box_corners(mm(lo), mm(hi)).unwrap();
        let (a, other) = (b([0.0; 3], [40.0, 40.0, 20.0]), b([39.0, -10.0, 19.0], [50.0, 50.0, 30.0]));
        let beside = b([40.0, -10.0, 19.0], [50.0, 50.0, 30.0]);
        let legs = [other.clone(), b([-10.0, -10.0, 25.0], [50.0, 50.0, 30.0]), b([-10.0, -10.0, 15.0], [5.0, 50.0, 30.0])];
        let bridge = noshape_kernel::fuse_all(&legs, &Default::default()).unwrap().shape;
        let text = String::from_utf8(a.to_brep_bytes().unwrap()).unwrap();
        for tolerance in ["0.001", "0.002", "0.004"] {
            let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
            let mut wide = 0;
            for i in 0..lines.len() - 2 {
                let at: Vec<f64> = lines[i + 2].split_whitespace().filter_map(|x| x.parse().ok()).collect();
                if lines[i].trim() == "Ve" && (at[0] - 0.04).abs() < 1e-9 && (at[2] - 0.02).abs() < 1e-9 {
                    lines[i + 1] = tolerance.into();
                    wide += 1;
                }
            }
            assert_eq!(wide, 2);
            let a = Shape::from_brep_bytes((lines.join("\n") + "\n").as_bytes()).unwrap();
            let checked = interferences(&[a.clone(), other.clone()]);
            let found: Vec<f64> = checked.overlaps.iter().map(|i| i.volume * 1e9).collect();
            assert!(found.len() == 1 && (found[0] - 40.0).abs() < 1e-3, "{tolerance}: {found:?} {:?}", checked.not_computed);
            let checked = interferences(&[a.clone(), bridge.clone()]);
            let found: f64 = checked.overlaps.iter().map(|i| i.volume * 1e9).sum();
            assert!((found - 1040.0).abs() < 1e-3, "{tolerance}: {found} {:?}", checked.not_computed);
            // Side by side they only touch.
            assert!(interferences(&[a, beside.clone()]).overlaps.is_empty(), "{tolerance}");
        }
    }
}
