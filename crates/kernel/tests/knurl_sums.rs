//! A recorded cut's volumes must add up, whoever computed them: for a cut of A by the tools B, V(A - B) + V(A * B) = V(A),
//! and for each tool b, V(b - A) + V(b * A) = V(b), with every body valid and closed. Prints one "SUMS" line a case;
//! tools/bool/knurl-week.py runs it for the last release and for main, one process a case, and judges the lines
//! against each other and against the volumes worked out without a Boolean (tools/bool/knurl-volumes.txt).
//! SUMS_CASE=<corpus folder>/<case> NOSHAPE_BOOL_FALLBACK=0 cargo test --release -p noshape-kernel --test all
//! knurl_sums::knurl_sums_probe -- --ignored --nocapture

use noshape_kernel::bool_corpus::load;
use noshape_kernel::*;
use std::path::Path;

/// The body's volume in mm³, or what is wrong with it.
fn sound_volume(what: &str, r: Result<OpResult>, faults: &mut Vec<String>) -> Option<(f64, Shape)> {
    let shape = match r {
        Ok(r) => r.shape,
        Err(e) => {
            faults.push(format!("{what}: no result: {e}").replace(['\n', ';'], " "));
            return None;
        }
    };
    // (Nothing left is a result too: a tool wholly inside A, or clear of it.)
    if shape.count(ShapeType::Solid) == 0 {
        return Some((0.0, shape));
    }
    if !shape.is_valid() {
        faults.push(format!("{what}: not valid"));
    }
    match shape.open_edges() {
        Ok(0) => {}
        Ok(n) => faults.push(format!("{what}: {n} open edges")),
        Err(e) => faults.push(format!("{what}: open edges not counted: {e}")),
    }
    if shape.has_inside_out_solid() {
        faults.push(format!("{what}: inside out"));
    }
    match mass_properties(&shape) {
        Ok(p) => Some((p.mass * 1e9, shape)),
        Err(e) => {
            faults.push(format!("{what}: no volume: {e}"));
            None
        }
    }
}

#[test]
#[ignore = "probe: one recorded cut (SUMS_CASE=<corpus folder>/<case>; tools/bool/knurl-week.py)"]
fn knurl_sums_probe() {
    let case = std::env::var("SUMS_CASE").expect("SUMS_CASE=<corpus folder>/<case>");
    let path = Path::new(&case);
    let name = path.file_name().and_then(|n| n.to_str()).expect("SUMS_CASE names a case").to_string();
    let c = load(path.parent().expect("SUMS_CASE names a folder"), &name).unwrap_or_else(|| panic!("{case} can't be loaded"));
    assert!(c.op == BooleanOp::Cut && !c.objects.is_empty() && !c.tools.is_empty(), "{case} isn't a cut");
    let _ = set_working_scale(1000.0);
    let whole = |s: &[Shape]| s.iter().map(|x| mass_properties(x).map(|p| p.mass * 1e9)).sum::<Result<f64>>().expect("the inputs' volumes");
    let a = whole(&c.objects);
    let mut faults: Vec<String> = Vec::new();
    let t = std::time::Instant::now();
    let cut = sound_volume("A-B", boolean(BooleanOp::Cut, &c.objects, &c.tools, &c.opts), &mut faults);
    let path = last_boolean_path();
    let ms = t.elapsed().as_millis();
    let common = sound_volume("A*B", boolean(BooleanOp::Common, &c.objects, &c.tools, &c.opts), &mut faults);
    let off = cut.as_ref().zip(common.as_ref()).map(|(x, y)| x.0 + y.0 - a);
    let counts = cut.as_ref().map_or("- - -".to_string(), |(_, s)| format!("{} {} {}", s.count(ShapeType::Face), s.count(ShapeType::Edge), s.count(ShapeType::Vertex)));
    // (Tool by tool: the tools cross each other, so their own sum isn't their union's volume.)
    let (mut measured, mut worst, mut inside) = (0usize, 0.0f64, 0.0f64);
    for (i, b) in c.tools.iter().enumerate() {
        let one = std::slice::from_ref(b);
        let rest = sound_volume(&format!("b{i}-A"), boolean(BooleanOp::Cut, one, &c.objects, &c.opts), &mut faults);
        let both = sound_volume(&format!("b{i}*A"), boolean(BooleanOp::Common, one, &c.objects, &c.opts), &mut faults);
        if let Some((r, k)) = rest.zip(both) {
            let d = r.0 + k.0 - whole(one);
            measured += 1;
            inside += k.0;
            if d.abs() > worst.abs() {
                worst = d;
            }
        }
    }
    let num = |v: Option<f64>| v.map_or("-".to_string(), |v| format!("{v:.9}"));
    println!(
        "SUMS {name} A {a:.9} cut {} common {} off {} counts {counts} tools {measured}/{} worst {worst:.9} inside {inside:.9} ms {ms} all {} path {} faults {}",
        num(cut.as_ref().map(|x| x.0)),
        num(common.as_ref().map(|x| x.0)),
        num(off),
        c.tools.len(),
        t.elapsed().as_millis(),
        if path.is_empty() { "-".to_string() } else { path.replace(' ', "_") },
        if faults.is_empty() { "none".to_string() } else { format!("{}; {}", faults.len(), faults.iter().take(4).cloned().collect::<Vec<_>>().join("; ")) },
    );
}
