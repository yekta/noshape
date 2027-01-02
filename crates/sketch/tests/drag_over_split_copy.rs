//! An offset spline's copy that a drag cuts in two and makes one again, each move solved from the drag's start as the
//! app does (live2 hm1228-sk-ofstight s56-s71).
use noshape_sketch::*;

const MM: f64 = 1e-3;

fn mm(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y) * MM
}

fn copies(sk: &Sketch) -> Vec<EntityId> {
    sk.constraints()
        .filter_map(|c| match c.kind {
            ConstraintKind::OffsetPair { copy, .. } => Some(copy),
            _ => None,
        })
        .collect()
}

/// Drags `point` to `to` in `steps` moves, each from the start; the copy's pieces after each, every one a whole curve.
fn drag(sk: &mut Sketch, point: EntityId, to: DVec2, steps: usize) -> Vec<usize> {
    let from = sk.point(point).unwrap();
    assert!(sk.begin_drag(&[(DragHandle::Point(point), from)]));
    let origin = sk.clone();
    (1..=steps)
        .map(|k| {
            sk.restore_geometry(&origin);
            assert!(sk.drag(&[(DragHandle::Point(point), from.lerp(to, k as f64 / steps as f64))]).is_solved());
            let copies = copies(sk);
            assert!(copies.iter().all(|c| sk.curve(*c).is_some()), "a piece without its points at move {k}");
            copies.len()
        })
        .collect()
}

#[test]
fn a_copy_cut_in_two_is_one_piece_again_when_its_point_is_put_back() {
    for steps in [1, 4, 20] {
        let mut sk = Sketch::new();
        let spline = sk.add_fit_spline(&[mm(-60.0, -20.0), mm(-30.0, 24.0), mm(20.0, -20.0), mm(60.0, 14.0)]).unwrap();
        sk.offset(&[spline], -2.0 * MM).unwrap();
        assert!(sk.solve().is_solved());
        let point = sk.entity(spline).unwrap().point_refs()[2];
        let ends = |sk: &Sketch| copies(sk).iter().map(|c| sk.curve(*c).unwrap()).map(|c| (c.start_point(), c.end_point())).collect::<Vec<_>>();
        let (before, count) = (ends(&sk), sk.entity_count());
        assert_eq!(drag(&mut sk, point, mm(-15.0, -24.0), steps).last(), Some(&1));
        assert_eq!(drag(&mut sk, point, mm(-32.0, -24.0), steps).last(), Some(&2), "too tight a bend");
        assert_eq!(drag(&mut sk, point, mm(-44.0, -24.0), steps).last(), Some(&2));
        assert_eq!(drag(&mut sk, point, mm(20.0, -20.0), steps).last(), Some(&1), "{steps} moves back");
        assert_eq!(sk.entity_count(), count, "nothing left over");
        let after = ends(&sk);
        assert!(after[0].0.distance(before[0].0).max(after[0].1.distance(before[0].1)) < 1e-9, "{after:?} for {before:?}");
    }
}
