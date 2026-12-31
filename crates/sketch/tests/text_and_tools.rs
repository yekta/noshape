//! Text boxes, length ratio constraint, fillet dimension retention and
//! conic offsets.

use noshape_sketch::text::{glyph_id_base, glyph_text_id, layout_text, DEFAULT_FONT};
use noshape_sketch::*;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

#[test]
fn fillet_keeps_length_dimensions_on_trimmed_lines() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(4.0, 3.0));
    let p0 = r.points[0];
    let _ = sk.add_constraint(ConstraintKind::Fix { entity: p0 }).unwrap();
    let w = sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 4.0 }).unwrap();
    let h = sk.add_constraint(ConstraintKind::Length { curve: r.curves[1], value: 3.0 }).unwrap();
    // (Not the top's length too: with the bottom's it over-defines the
    // rectangle, as in live.)
    assert!(sk.solve().is_solved());
    // Fillet the top-right corner (right and top lines).
    let corner = r.points[2];
    let res = sk.fillet_corner(corner, 0.5).unwrap();
    // The corner survives as Onshape's "visual sharp", a plain point.
    assert!(sk.entity(corner).is_some_and(|e| !e.construction), "virtual sharp kept");
    // Dimensions keep their ids and values; the trimmed ones now measure to the sharp.
    for (cid, val) in [(w, 4.0), (h, 3.0)] {
        let c = sk.constraint(cid).expect("dimension kept");
        assert!((c.value().unwrap() - val).abs() < 1e-12, "{c:?}");
    }
    assert!(matches!(sk.constraint(h).unwrap().kind, ConstraintKind::Distance { .. }));
    assert!(matches!(sk.constraint(w).unwrap().kind, ConstraintKind::Length { .. }), "untouched line keeps its length");
    assert!(res.constraints_removed.iter().all(|c| ![w, h].contains(c)));
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    // Editing the retargeted height still drives the rectangle.
    sk.set_dimension_value(h, 5.0).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    let ys: Vec<f64> = r.points.iter().filter_map(|p| sk.point(*p)).map(|q| q.y).collect();
    assert!(ys.iter().any(|y| (y - 5.0).abs() < 1e-7), "top moved to y = 5: {ys:?}");
    let sharp = sk.point(corner).unwrap();
    assert!((sharp - v(4.0, 5.0)).length() < 1e-7, "{sharp}");
    // The fillet arc still has radius 0.5 and the region is closed.
    assert_eq!(sk.regions().len(), 1);
}

/// Live (behaviours "skb (1) sketch fillet", ui-parity sketch-fillet-corner-value): without dimensions too, the old
/// corner stays as a point coincident with both lines.
#[test]
fn fillet_keeps_the_corner_as_a_visual_sharp() {
    let mut sk = Sketch::new();
    let p = sk.add_point(v(0.0, 0.0));
    let a = sk.add_point(v(3.0, 0.0));
    let b = sk.add_point(v(0.0, 3.0));
    let la = sk.add_line_between(p, a).unwrap();
    let lb = sk.add_line_between(p, b).unwrap();
    sk.fillet_corner(p, 0.4).unwrap();
    assert!(sk.entity(p).is_some_and(|e| e.kind() == EntityKind::Point && !e.construction));
    for l in [la, lb] {
        assert!(sk.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if a == p && b == l)), "on {l:?}");
    }
    assert!(sk.solve().is_solved());
    assert!(sk.point(p).unwrap().length() < 1e-9, "at the old corner");
}

#[test]
fn length_ratio_constraint() {
    let mut sk = Sketch::new();
    let a = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    let b = sk.add_line(v(0.0, 1.0), v(0.0, 3.0));
    let c = sk.add_constraint(ConstraintKind::LengthRatio { a, b, ratio: 2.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: b, value: 1.5 }).unwrap();
    assert!(sk.solve().is_solved());
    assert!((sk.curve(a).unwrap().length() - 3.0).abs() < 1e-9);
    sk.set_length_ratio(c, 0.5).unwrap();
    assert!(sk.solve().is_solved());
    assert!((sk.curve(a).unwrap().length() - 0.75).abs() < 1e-9);
    assert!(sk.set_length_ratio(c, -1.0).is_err());
    // Serialization round trip keeps the constraint.
    let json = serde_json::to_string(&sk).unwrap();
    let back: Sketch = serde_json::from_str(&json).unwrap();
    assert!(matches!(back.constraint(c).unwrap().kind, ConstraintKind::LengthRatio { ratio, .. } if (ratio - 0.5).abs() < 1e-15));
}

/// A text shown as its expression's value: the regeneration makes its box as wide as the value, and the sketch opened
/// from it takes that width whole, so its next solve leaves the text where it stood.
#[test]
fn an_opened_sketch_keeps_an_expression_texts_box_as_its_value_is_wide() {
    let mut stored = Sketch::new();
    let tb = stored.add_text_box(v(1.0, 2.0), 0.5, 14.0).unwrap();
    let mut solved = stored.clone();
    solved.set_length_ratio(tb.ratio.unwrap(), 0.6).unwrap();
    solved.set_point(tb.points[1], v(1.3, 2.0)).unwrap();
    solved.set_point(tb.points[2], v(1.3, 2.5)).unwrap();
    assert!(solved.solve().is_solved());
    let ways: [fn(&mut Sketch, &Sketch) -> bool; 2] = [Sketch::adopt_geometry, Sketch::adopt_solved];
    for (way, adopt) in ways.into_iter().enumerate() {
        let mut opened = stored.clone();
        assert!(adopt(&mut opened, &solved));
        opened.add_constraint(ConstraintKind::Length { curve: tb.lines[3], value: 0.5 }).unwrap();
        assert!(opened.solve().is_solved());
        for p in tb.points {
            let (is, was) = (opened.point(p).unwrap(), solved.point(p).unwrap());
            assert!((is - was).length() < 1e-9, "way {way}: {is} was {was}");
        }
    }
}

#[test]
fn text_box_scales_with_its_height_and_regenerates_outlines() {
    let mut sk = Sketch::new();
    let layout = layout_text("OK", DEFAULT_FONT, false, false);
    assert!(layout.width > 0.0);
    let tb = sk.add_text_box(v(1.0, 2.0), 0.5, layout.width).unwrap();
    assert!(sk.solve().is_solved());
    // 3 DOF left: position + size (the bottom edge is horizontal).
    let rep = sk.solve();
    assert_eq!(rep.dof, Some(3), "{rep:?}");
    // Dimension the height (left edge): the width follows the aspect ratio.
    sk.add_constraint(ConstraintKind::Length { curve: tb.lines[3], value: 1.0 }).unwrap();
    assert!(sk.solve().is_solved());
    let pl = sk.text_placement(&tb.points, false, false).unwrap();
    assert!((pl.height - 1.0).abs() < 1e-9);
    assert!((sk.curve(tb.lines[0]).unwrap().length() - layout.width).abs() < 1e-9);
    assert!((pl.x - DVec2::X).length() < 1e-9 && (pl.y - DVec2::Y).length() < 1e-9);

    // Outlines with stable ids above the allocator range.
    let mut out = sk.clone();
    let base = glyph_id_base(7);
    let curves = out.add_text_outlines(&layout, &pl, Some(base));
    assert!(curves.len() > 4);
    assert!(curves.iter().all(|c| c.0 >= base && glyph_text_id(*c) == Some(7)));
    // Live 2229: only lines and one quadratic B-spline per TrueType segment (degree 2, 3 control points, plain).
    let odd: Vec<&Geometry> = curves.iter().map(|c| &out.entity(*c).unwrap().geometry).filter(|g| !(matches!(g, Geometry::Line { .. }) || matches!(g, Geometry::BSpline { degree: 2, control, weights: None, .. } if control.len() == 3))).collect();
    assert!(odd.is_empty(), "{odd:?}");
    // The O is a ring and the K a single region: regions stay computable and
    // solving a sketch with frozen outline entities works.
    let regions = out.regions();
    assert!(regions.len() >= 2, "{} regions", regions.len());
    assert!(out.solve().is_solved());
    // Outline geometry lies inside the box (ascender at the box top).
    let bb = out.entities_bbox(&curves);
    assert!(bb.min.x >= pl.origin.x - 0.05 && bb.max.y <= pl.origin.y + 1.0 + 1e-6, "{bb:?}");
    // Same input, same ids (deterministic regeneration).
    let mut again = sk.clone();
    assert_eq!(again.add_text_outlines(&layout, &pl, Some(base)), curves);
}

/// Live om204-offset-conic: a conic offset 5 mm is a 25-pole cubic through the true offset, with an OFFSET and an
/// editable DISTANCE.
#[test]
fn a_conics_offset_is_lives_many_pole_copy_with_its_distance() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let c = sk.add_conic(mm(0.0, 0.0), mm(15.1448, 20.2393), mm(30.0148, 0.0), 0.5).unwrap();
    let res = sk.offset(&[c], -0.005).unwrap();
    let copy = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::BSpline)).expect("offset spline");
    let Some(Entity { geometry: Geometry::BSpline { control, .. }, .. }) = sk.entity(copy) else { panic!() };
    let poles: Vec<DVec2> = control.iter().map(|p| sk.point(*p).unwrap() * 1e3).collect();
    assert_eq!(poles.len(), 25, "{poles:.4?}");
    for (i, live) in [(0, v(4.0033, -2.9956)), (1, v(4.575, -2.2316)), (4, v(8.8973, 2.39)), (12, v(15.0764, 5.1269)), (24, v(25.9854, -2.9604))] {
        assert!(poles[i].distance(live) < 5e-4, "pole {i}: {} live {live}", poles[i]);
    }
    let kinds: Vec<_> = res.constraints_added.iter().map(|c| sk.constraint(*c).unwrap().kind.clone()).collect();
    assert!(matches!(kinds[..], [ConstraintKind::OffsetPair { .. }, ConstraintKind::Distance { .. }]), "{kinds:?}");
    let gap = |sk: &Sketch| {
        let (sc, cc) = (sk.curve(c).unwrap(), sk.curve(copy).unwrap());
        let (u0, u1) = cc.domain();
        (0..=100).map(|i| sc.closest(cc.point(u0 + (u1 - u0) * i as f64 / 100.0)).2).fold((f64::MAX, 0.0f64), |(lo, hi), d| (lo.min(d), hi.max(d)))
    };
    for r in [0.005, 0.003] {
        sk.set_dimension_value(res.constraints_added[1], r).unwrap();
        assert!(sk.solve().is_solved());
        let (lo, hi) = gap(&sk);
        assert!((lo - r).abs() < 5e-5 && (hi - r).abs() < 5e-5, "{r}: {lo} {hi}");
    }
}

#[test]
fn offset_circular_conic_stays_a_conic() {
    // rho = 1/(1+sqrt2)... a conic with weight cos(45 deg) is a quarter circle.
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let rho = w / (1.0 + w);
    let mut sk = Sketch::new();
    let c = sk.add_conic(v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0), rho).unwrap();
    let res = sk.offset(&[c], 0.25).unwrap();
    let conic = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Conic)).expect("offset is a conic");
    let off = sk.curve(conic).unwrap();
    let (t0, t1) = off.domain();
    for i in 0..=20 {
        let p = off.point(t0 + (t1 - t0) * i as f64 / 20.0);
        assert!((p.length() - 0.75).abs() < 1e-9, "offset of a quarter circle is a circle: {}", p.length());
    }
}

/// Live (skb 10-22 sketch Text font list): the 32 fonts in plain ASCII order, and which offer B and I (the others hide
/// the button).
#[test]
fn sketch_fonts_are_lives_list_with_its_styles() {
    use noshape_sketch::text::{SKETCH_DEFAULT_FONT, SKETCH_FONTS};
    let names: Vec<&str> = SKETCH_FONTS.iter().map(|f| f.name).collect();
    assert_eq!(names, [
        "Allerta", "Allerta Stencil", "Arimo", "Balthazar", "Baumans", "Bebas Neue", "Comic Neue", "Courier Prime", "Didact Gothic", "Droid Sans Mono",
        "Inconsolata", "Inter", "Michroma", "MPLUSRounded1c",
        "Noto Sans", "Noto Sans Chinese Simplified", "Noto Sans Chinese Traditional", "Noto Sans Japanese", "Noto Sans Korean", "Noto Serif",
        "Open Sans", "Orbitron", "Oswald", "Poppins", "PTSans", "Rajdhani", "Roboto", "Roboto Slab", "Ropa Sans", "Sofia Sans", "Source Sans Pro", "Tinos",
    ]);
    assert_eq!(SKETCH_DEFAULT_FONT, "Open Sans");
    let with = |b: bool, i: bool| SKETCH_FONTS.iter().filter(|f| (f.bold, f.italic) == (b, i)).map(|f| f.name).collect::<Vec<_>>();
    assert_eq!(with(true, true), ["Arimo", "Comic Neue", "Courier Prime", "Noto Sans", "Noto Serif", "Open Sans", "Poppins", "PTSans", "Roboto", "Sofia Sans", "Source Sans Pro", "Tinos"]);
    assert_eq!(with(true, false), ["Inconsolata", "Inter", "MPLUSRounded1c", "Noto Sans Chinese Simplified", "Noto Sans Chinese Traditional", "Noto Sans Japanese", "Noto Sans Korean", "Orbitron", "Oswald", "Rajdhani", "Roboto Slab"]);
    assert_eq!(with(false, true), ["Ropa Sans"]);
    assert_eq!(with(false, false), ["Allerta", "Allerta Stencil", "Balthazar", "Baumans", "Bebas Neue", "Didact Gothic", "Droid Sans Mono", "Michroma"]);
}

#[test]
fn every_sketch_font_lays_out_in_its_styles() {
    use noshape_sketch::text::{SKETCH_DEFAULT_FONT, SKETCH_FONTS, sketch_font_of_file};
    assert_eq!(SKETCH_FONTS.len(), 32);
    assert!(SKETCH_FONTS.iter().any(|f| f.name == SKETCH_DEFAULT_FONT));
    for f in SKETCH_FONTS {
        let text = if f.name.contains("Chinese") || f.name.contains("Japanese") || f.name.contains("Korean") { "字Ab" } else { "Ab" };
        for (bold, italic) in [(false, false), (f.bold, false), (false, f.italic), (f.bold, f.italic)] {
            let l = layout_text(text, f.name, bold, italic);
            assert!(!l.contours.is_empty() && l.width > 0.0, "{} bold {bold} italic {italic}", f.name);
        }
    }
    // A variable font's Bold is its 700 instance: wider strokes, wider text.
    let (r, b) = (layout_text("Wide", "Roboto", false, false), layout_text("Wide", "Roboto", true, false));
    assert!(b.width > r.width * 1.005, "{} vs {}", b.width, r.width);
    assert_eq!(sketch_font_of_file("OpenSans-BoldItalic.ttf"), Some("Open Sans"));
    assert_eq!(sketch_font_of_file("RobotoSlab-Regular.ttf"), Some("Roboto Slab"));
}

#[test]
fn sketch_fonts_name_their_families() {
    use noshape_sketch::text::{font_family_name, sketch_font_files};
    // Open Sans: live's 1.10 static files (regular, bold, italic, bold italic).
    let files = sketch_font_files("Open Sans");
    assert_eq!(files.len(), 4);
    assert_eq!(font_family_name(files[0]).as_deref(), Some("Open Sans"));
    assert_eq!(sketch_font_files("Roboto").len(), 2, "regular and italic variable files");
    assert_eq!(font_family_name(sketch_font_files("PTSans")[0]).as_deref(), Some("PT Sans"));
    assert_eq!(sketch_font_files("Allerta").len(), 1);
}

/// SKETCH-TEXT-BOX-HEIGHT: a sketch text box's height is Onshape's `ascent`, 0.72 of the font size (live 1922:
/// cf-fix-pcb's "Embossed Letters" in a 9.1444 mm box: a 12.70 mm Open Sans, its E 9.067 mm tall, the box 105.95 mm
/// long).
#[test]
fn a_text_box_is_the_fonts_ascent_as_onshapes() {
    let h = 9.1444;
    let e = noshape_sketch::text::layout_sketch_text("E", noshape_sketch::text::SKETCH_DEFAULT_FONT, false, false);
    let top = e.polylines(8).iter().flatten().map(|p| p.y).fold(f64::MIN, f64::max) * h;
    assert!((top - 9.067).abs() < 0.01, "E {top} mm tall");
    let run = noshape_sketch::text::layout_sketch_text("Embossed Letters", noshape_sketch::text::SKETCH_DEFAULT_FONT, false, false);
    assert!((run.width * h - 105.95).abs() < 0.01, "the run {} mm", run.width * h);
}

/// A sketch text's width in live (its baseline's length over the font size, from recorded models; "HH" and "HHHH" live2
/// hm1227-text-end4): the last letter's right edge and a quarter of the font's space, a space at the end left out.
#[test]
fn a_sketch_texts_width_ends_a_quarter_space_past_its_last_letter() {
    for (text, font, bold, live) in [
        ("click", "Open Sans", false, 2.0372),
        ("KC", "Open Sans", false, 1.2797),
        ("Text", "Open Sans", false, 2.0352),
        ("Instructions", "Open Sans", false, 5.5403),
        ("SKhynix 50 PCs ", "Open Sans", false, 7.0630),
        ("INSTRUCTIONS", "Open Sans", true, 7.4223),
        ("WJP 50 PCs", "Open Sans", true, 5.3762),
        ("H", "Poppins", true, 0.7230),
        ("L", "Poppins", true, 0.5100),
        ("L", "Allerta", false, 0.6080),
        ("Isocline Curve", "Noto Sans", false, 6.6094),
    ] {
        let width = noshape_sketch::text::layout_sketch_text(text, font, bold, false).width * noshape_sketch::text::ASCENT_PER_EM;
        assert!((width - live).abs() < 0.0012, "{text} in {font}: {width:.4}, live {live}");
    }
}

/// SKT-TEXT-KEYS: a line break leaves the box as the first line's; later lines hang below it at the same left x,
/// 1.8889 ascents apart, unscaled (live text-two-lines-1123: "HH⏎HH⏎HH" baselines 0 / -18.889 / -37.778 at ascent 10).
#[test]
fn a_sketch_texts_later_lines_hang_below_its_box() {
    let lay = |t: &str| noshape_sketch::text::layout_sketch_text(t, noshape_sketch::text::SKETCH_DEFAULT_FONT, false, false);
    let low = |t: &str| lay(t).polylines(8).iter().flatten().map(|p| p.y).fold(f64::MAX, f64::min) * 10.0;
    let (one, three) = (lay("HH"), lay("HH\nHH\nHH"));
    assert_eq!((three.lines, three.width), (3, one.width));
    assert_eq!(three.contours[..one.contours.len()], one.contours[..]);
    assert!(low("HH").abs() < 0.01 && (low("HH\nHH\nHH") + 37.778).abs() < 0.01, "{}", low("HH\nHH\nHH"));
    assert!((low("Ab\nc") + 19.026).abs() < 0.05, "c reaches {}", low("Ab\nc"));
}
