//! A part stays the one it is when a feature makes more or fewer parts: what was chosen, named, painted or inserted never
//! moves to the part beside it (qa EXTRUDE-OF-SEVERAL-REGIONS-PARTS-CHANGE-NAMES, PATTERN-COPY-KNOWN-BY-COUNT, DERIVED-PART-BECOMES-ANOTHER-PART).

use noshape_ops::registry;
use noshape_ops::part_numbers::{Reading, apply, moved, read};
use noshape_ops::session::Session;
use noshape_ops::{Ctx, OpError};
use serde_json::{Value, json};

fn try_call(ctx: &mut Ctx, tool: &str, args: Value) -> Result<Value, OpError> {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).map(|o| o.value)
}

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    try_call(ctx, tool, args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json()))
}

/// Three blocks 10 mm deep and high and 10, 20 and 30 mm wide; only the 20 mm one is cut, named, red and in the assembly.
struct Blocks {
    ctx: Ctx,
    /// The Part Studio the calls are for.
    tab: &'static str,
    path: std::path::PathBuf,
}

const RED: &str = "#c03030";
const WIDTHS: [(f64, f64); 3] = [(0.0, 10.0), (20.0, 20.0), (40.0, 30.0)];

impl Blocks {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("noshape-part-numbers-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{name}.noshape"));
        let _ = std::fs::remove_file(&path);
        let mut b = Blocks { ctx: Ctx::new(), tab: "Part Studio 1", path: path.clone() };
        b.call("document_create", json!({ "path": path.to_str().unwrap() }));
        b
    }

    fn call(&mut self, tool: &str, mut args: Value) -> Value {
        if args.get("tab").is_none() && ["feature_", "sketch_", "query_", "part_", "config_"].iter().any(|p| tool.starts_with(p)) {
            args["tab"] = json!(self.tab);
        }
        call(&mut self.ctx, tool, args)
    }

    fn add(&mut self, ty: &str, name: &str, params: Value) -> String {
        self.call("feature_add", json!({ "type": ty, "name": name, "params": params }))["feature"].as_str().unwrap().to_string()
    }

    /// A sketch of rectangles, each from its corner, and the lines of each.
    fn rectangles(&mut self, name: &str, boxes: &[[f64; 4]]) -> (String, Vec<Vec<String>>) {
        let sketch = self.call("sketch_create", json!({ "plane": "plane:top", "name": name }))["sketch"].as_str().unwrap().to_string();
        let mut lines = Vec::new();
        for [x0, y0, x1, y1] in boxes {
            let r = self.call("sketch_draw", json!({ "sketch": sketch, "tool": "corner_rectangle", "points": [[x0, y0], [x1, y1]] }));
            lines.push(r["created"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap().to_string()).collect());
        }
        (sketch, lines)
    }

    /// The blocks by one Extrude of one sketch.
    fn by_regions(&mut self) -> (String, Vec<Vec<String>>) {
        let (sketch, lines) = self.rectangles("Blocks", &WIDTHS.map(|(y, w)| [0.0, y, w, y + 10.0]));
        self.add("extrude", "Ex", json!({ "entities": [format!("sketch:{sketch}")], "depth": "10 mm" }));
        (sketch, lines)
    }

    /// The blocks by an Extrude each: their ids.
    fn by_extrudes(&mut self) -> Vec<String> {
        for (i, (y, w)) in WIDTHS.into_iter().enumerate() {
            let (sketch, _) = self.rectangles(&format!("S{i}"), &[[0.0, y, w, y + 10.0]]);
            self.add("extrude", &format!("E{i}"), json!({ "entities": [format!("sketch:{sketch}")], "depth": "10 mm", "operationType": "NEW" }));
        }
        WIDTHS.iter().map(|(_, w)| self.id(*w)).collect()
    }

    /// Each part's width, volume, name, id and colour.
    fn parts(&mut self) -> Vec<(f64, f64, String, String, String)> {
        let parts = self.call("query_parts", json!({}))["parts"].as_array().unwrap().clone();
        parts
            .iter()
            .map(|p| {
                let x = |end: &str| p["bounding_box"][end][0].as_f64().unwrap();
                let text = |k: &str| p[k].as_str().unwrap().to_string();
                ((x("max") - x("min")).round(), p["volume"].as_f64().unwrap().round(), text("name"), text("id"), text("color"))
            })
            .collect()
    }

    fn id(&mut self, width: f64) -> String {
        self.parts().into_iter().find(|p| p.0 == width).unwrap_or_else(|| panic!("no part {width} mm wide")).3
    }

    /// Names the 20 mm part, paints it, inserts it and cuts 3 mm off it alone.
    fn use_middle(&mut self) {
        let id = self.id(20.0);
        self.call("part_rename", json!({ "part": id, "name": "Middle" }));
        self.call("part_set_appearance", json!({ "parts": [id], "color": RED }));
        call(&mut self.ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": self.tab, "part": "Middle" }));
        let (sketch, _) = self.rectangles("Cut", &[[-200.0, -200.0, 200.0, 400.0]]);
        self.add("extrude", "Use", json!({ "entities": [format!("sketch:{sketch}")], "depth": "3 mm", "operationType": "REMOVE", "oppositeDirection": false, "defaultScope": false, "booleanScope": [id] }));
        self.middle_is_whole("made", &[10.0, 20.0, 30.0]);
    }

    fn status(&mut self, feature: &str) -> String {
        let list = self.call("feature_list", json!({}))["features"].as_array().unwrap().clone();
        list.iter().find(|f| f["name"] == feature).unwrap()["status"].as_str().unwrap().to_string()
    }

    fn inserted(&mut self) -> f64 {
        self.inserted_in("Assembly 1")
    }

    fn inserted_in(&mut self, assembly: &str) -> f64 {
        // (An error where no instance has a part any more: "nothing to measure".)
        let measured = try_call(&mut self.ctx, "assembly_mass_properties", json!({ "tab": assembly }));
        measured.map_or(0.0, |v| v["volume"].as_f64().unwrap().round())
    }

    /// The parts are `widths` wide, and the 20 mm one alone is the one cut, named and inserted.
    fn middle_is_whole(&mut self, when: &str, widths: &[f64]) {
        let parts = self.parts();
        let mut found: Vec<f64> = parts.iter().map(|p| p.0).collect();
        found.sort_by(f64::total_cmp);
        assert_eq!(found, widths, "{when}");
        for (w, volume, name, _, colour) in &parts {
            let middle = *w == 20.0;
            assert_eq!(*volume, w * if middle { 70.0 } else { 100.0 }, "{when}: the part {w} mm wide");
            assert_eq!(name == "Middle", middle, "{when}: the part {w} mm wide is {name}");
            assert_eq!(colour == RED, middle, "{when}: the part {w} mm wide is {colour}");
        }
        assert_eq!(self.inserted(), 1400.0, "{when}: the assembly's part");
    }

    /// The 20 mm part is gone: the cut has lost it and the assembly too, and the others are whole.
    fn middle_is_lost(&mut self, when: &str) {
        for (w, volume, name, _, colour) in self.parts() {
            assert_ne!(w, 20.0, "{when}");
            assert_eq!(volume, w * 100.0, "{when}: the part {w} mm wide was cut");
            assert_ne!(name, "Middle", "{when}");
            assert_ne!(colour, RED, "{when}");
        }
        assert_eq!(self.status("Use"), "Error", "{when}");
        assert_eq!(self.inserted(), 0.0, "{when}: the assembly shows another part");
    }

    /// How many features had noted their parts.
    fn save_by_an_older_version(&mut self) -> usize {
        self.call("document_close", json!({}));
        let mut older = Session::open(&self.path).unwrap();
        let tabs: Vec<_> = older.doc.tabs.iter().map(|t| t.id).collect();
        let mut noted = 0;
        for tab in &mut older.doc.tabs {
            if let noshape_model::TabContent::PartStudio(ps) = &mut tab.content {
                noted += ps.features.iter_mut().filter_map(|f| f.part_numbers.take()).count();
            }
        }
        older.commit_not_undoable(&tabs, "An older version's edit").unwrap();
        drop(older);
        self.open();
        noted
    }

    fn open(&mut self) {
        self.ctx = Ctx::new();
        let path = self.path.clone();
        self.call("document_open", json!({ "path": path.to_str().unwrap() }));
    }

    fn reopen(&mut self) {
        self.call("document_close", json!({}));
        self.open();
    }
}

/// qa 01-02 (fam2.py): the first rectangle deleted, the cut went to the 30 mm part and so did the assembly's instance.
#[test]
fn a_region_deleted_leaves_the_other_parts_as_they_are() {
    let mut b = Blocks::new("regions");
    let (sketch, lines) = b.by_regions();
    b.use_middle();
    b.reopen();
    b.call("sketch_delete", json!({ "sketch": sketch, "entities": lines[0] }));
    b.middle_is_whole("the first region deleted", &[20.0, 30.0]);
    call(&mut b.ctx, "history_undo", json!({}));
    b.middle_is_whole("undone", &[10.0, 20.0, 30.0]);
    call(&mut b.ctx, "history_redo", json!({}));
    b.middle_is_whole("redone", &[20.0, 30.0]);
    b.reopen();
    b.middle_is_whole("opened again", &[20.0, 30.0]);
    b.call("sketch_delete", json!({ "sketch": sketch, "entities": lines[1] }));
    b.middle_is_lost("its own region deleted");
    // A region drawn now is a part of its own.
    b.call("sketch_draw", json!({ "sketch": sketch, "tool": "corner_rectangle", "points": [[0, 80], [40, 90]] }));
    b.middle_is_lost("another region drawn");
    for _ in 0..2 {
        call(&mut b.ctx, "history_undo", json!({}));
    }
    b.middle_is_whole("undone to the two", &[20.0, 30.0]);
}

/// A part that goes and comes back is the one it was, over a save too.
#[test]
fn a_part_that_comes_back_is_the_same_one() {
    let mut b = Blocks::new("returns");
    let ids = b.by_extrudes();
    b.add("mirror", "Many", json!({ "patternType": "PART", "entities": ids, "mirrorPlane": ["plane:right"] }));
    b.add("deleteBodies", "Del", json!({ "entities": ids }));
    b.use_middle();
    let suppress = |b: &mut Blocks, feature: &str, on: bool| b.call("feature_suppress", json!({ "features": [feature], "suppressed": on }));
    suppress(&mut b, "E0", true);
    b.middle_is_whole("the first suppressed", &[20.0, 30.0]);
    suppress(&mut b, "E1", true);
    b.middle_is_lost("its own suppressed");
    b.reopen();
    b.middle_is_lost("opened again");
    suppress(&mut b, "E0", false);
    b.middle_is_lost("the first back");
    suppress(&mut b, "E1", false);
    b.middle_is_whole("all back", &[10.0, 20.0, 30.0]);
}

/// The same for every way of copying several parts, one taken out of the list, and for a list in another order.
#[test]
fn copies_of_several_parts_stay_with_their_seeds() {
    let ways = [
        ("mirror", json!({ "patternType": "PART", "mirrorPlane": ["plane:right"] })),
        ("linearPattern", json!({ "patternType": "PART", "directionOne": ["plane:front"], "distance": "100 mm", "instanceCount": "2" })),
        ("transform", json!({ "transformType": "TRANSLATION_3D", "dz": "50 mm", "makeCopy": true })),
    ];
    for (ty, params) in ways {
        let mut b = Blocks::new(ty);
        let ids = b.by_extrudes();
        let mut params = params;
        params["entities"] = json!(ids);
        b.add(ty, "Many", params);
        b.add("deleteBodies", "Del", json!({ "entities": ids }));
        let (sketch, _) = b.rectangles("Cut", &[[-200.0, -400.0, 200.0, 400.0]]);
        let middle = b.id(20.0);
        b.call("part_rename", json!({ "part": middle, "name": "Middle" }));
        b.call("part_set_appearance", json!({ "parts": [middle], "color": RED }));
        call(&mut b.ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Middle" }));
        let depth = if ty == "transform" { "53 mm" } else { "3 mm" };
        b.add("extrude", "Use", json!({ "entities": [format!("sketch:{sketch}")], "depth": depth, "operationType": "REMOVE", "oppositeDirection": false, "defaultScope": false, "booleanScope": [middle] }));
        b.middle_is_whole(&format!("{ty} made"), &[10.0, 20.0, 30.0]);
        let list = |b: &mut Blocks, ids: Vec<&String>| b.call("feature_edit", json!({ "feature": "Many", "params": { "entities": ids } }));
        list(&mut b, ids.iter().rev().collect());
        b.middle_is_whole(&format!("{ty} turned round"), &[10.0, 20.0, 30.0]);
        list(&mut b, ids[1..].iter().collect());
        b.middle_is_whole(&format!("{ty} without the first"), &[20.0, 30.0]);
        list(&mut b, vec![&ids[0], &ids[2]]);
        b.middle_is_lost(&format!("{ty} without the middle"));
    }
}

/// qa 01-02 (fam4.py): a pattern's copies are known by their own places in it, not by how many come before them.
#[test]
fn a_patterns_copy_stays_when_one_before_it_is_skipped() {
    let mut b = Blocks::new("skipped");
    let (sketch, _) = b.rectangles("Seed", &[[0.0, 0.0, 10.0, 10.0]]);
    b.add("extrude", "Seed block", json!({ "entities": [format!("sketch:{sketch}")], "depth": "10 mm" }));
    let seed = b.id(10.0);
    let pattern = json!({ "patternType": "PART", "entities": [seed], "directionOne": ["plane:right"], "distance": "20 mm", "instanceCount": "5" });
    b.add("linearPattern", "Many", pattern);
    let at = |b: &mut Blocks| -> std::collections::BTreeMap<i64, (String, f64, String)> {
        let parts = b.call("query_parts", json!({}))["parts"].as_array().unwrap().clone();
        let text = |p: &Value, k: &str| p[k].as_str().unwrap().to_string();
        parts.iter().map(|p| (p["bounding_box"]["min"][0].as_f64().unwrap().round() as i64, (text(p, "id"), p["volume"].as_f64().unwrap().round(), text(p, "name")))).collect()
    };
    let third = at(&mut b)[&60].0.clone();
    b.call("part_rename", json!({ "part": third, "name": "Third" }));
    let (cut, _) = b.rectangles("Cut", &[[-200.0, -200.0, 200.0, 200.0]]);
    b.add("extrude", "Use", json!({ "entities": [format!("sketch:{cut}")], "depth": "3 mm", "operationType": "REMOVE", "oppositeDirection": false, "defaultScope": false, "booleanScope": [third] }));
    let check = |b: &mut Blocks, when: &str, places: &[i64], cut: Option<i64>| {
        let now = at(b);
        assert_eq!(now.keys().copied().collect::<Vec<_>>(), places, "{when}");
        for (x, (_, volume, name)) in now {
            assert_eq!(volume, if Some(x) == cut { 700.0 } else { 1000.0 }, "{when}: the copy at {x}");
            assert_eq!(name == "Third", Some(x) == cut, "{when}: the copy at {x} is {name}");
        }
    };
    check(&mut b, "made", &[0, 20, 40, 60, 80], Some(60));
    let skip = |b: &mut Blocks, n: &[&str]| {
        let items: Vec<Value> = n.iter().map(|i| json!({ "index1": i })).collect();
        b.call("feature_edit", json!({ "feature": "Many", "params": { "skipInstances": !items.is_empty(), "skippedInstances": items } }));
    };
    skip(&mut b, &["1"]);
    check(&mut b, "the first skipped", &[0, 40, 60, 80], Some(60));
    skip(&mut b, &["3"]);
    check(&mut b, "itself skipped", &[0, 20, 40, 80], None);
    assert_eq!(b.status("Use"), "Error");
    skip(&mut b, &[]);
    check(&mut b, "all back", &[0, 20, 40, 60, 80], Some(60));
}

/// A configuration without one of the parts: the cut, the name and the assembly's instance of that configuration.
#[test]
fn a_configuration_without_a_part_leaves_the_others() {
    let mut b = Blocks::new("configured");
    let ids = b.by_extrudes();
    b.add("mirror", "Many", json!({ "patternType": "PART", "entities": ids, "mirrorPlane": ["plane:right"] }));
    b.add("deleteBodies", "Del", json!({ "entities": ids }));
    let input = b.call("config_add_input", json!({ "kind": "checkbox", "name": "Short", "default": false }))["input"].as_str().unwrap().to_string();
    b.call("config_configure", json!({ "feature": "E0", "param": "suppressed", "input": input }));
    b.call("config_set_value", json!({ "feature": "E0", "param": "suppressed", "configuration": true, "value": true }));
    b.use_middle();
    for round in ["first", "second"] {
        b.call("config_activate", json!({ "values": { "Short": true } }));
        b.middle_is_whole(&format!("short, {round} time"), &[20.0, 30.0]);
        b.call("config_activate", json!({ "reset": true }));
        b.middle_is_whole(&format!("whole, {round} time"), &[10.0, 20.0, 30.0]);
    }
    b.reopen();
    b.call("config_activate", json!({ "values": { "Short": true } }));
    b.middle_is_whole("short, opened again", &[20.0, 30.0]);
}

/// qa 01-02 (many.py): a Frame's members, and the composite part two of them on a tangent run make.
#[test]
fn a_frames_members_stay_when_one_is_taken_out() {
    let mut b = Blocks::new("frame");
    let sketch = b.call("sketch_create", json!({ "plane": "plane:top" }))["sketch"].as_str().unwrap().to_string();
    let lines = [
        ("line", json!([[0, 0], [200, 0]])),
        ("line", json!([[0, 100], [300, 100]])),
        ("center_point_arc", json!([[300, 150], [300, 100], [300, 200]])),
        ("line", json!([[0, 400], [400, 400]])),
    ]
    .map(|(tool, points)| {
        let drawn = b.call("sketch_draw", json!({ "sketch": sketch, "tool": tool, "points": points }));
        let curve = drawn["created"].as_array().unwrap().iter().find(|e| e["type"] == "line" || e["type"] == "arc").unwrap();
        curve["id"].as_str().unwrap().to_string()
    });
    b.add("frame", "Many", json!({ "profileSketch": "SHS 20x20x2", "selections": lines }));
    // (Each member by the middle of its extent along Y.)
    let members = |b: &mut Blocks| -> std::collections::BTreeMap<i64, (String, String, String)> {
        let parts = b.call("query_parts", json!({}))["parts"].as_array().unwrap().clone();
        let y = |p: &Value, end: &str| p["bounding_box"][end][1].as_f64().unwrap();
        let text = |p: &Value, k: &str| p[k].as_str().unwrap().to_string();
        parts.iter().map(|p| (((y(p, "min") + y(p, "max")) / 2.0).round() as i64, (text(p, "id"), text(p, "name"), text(p, "color")))).collect()
    };
    let made = members(&mut b);
    assert_eq!(made.keys().copied().collect::<Vec<_>>(), [0, 150, 400], "{made:?}");
    for (at, name) in [(150, "Run"), (400, "Last")] {
        b.call("part_rename", json!({ "part": made[&at].0, "name": name }));
    }
    b.call("part_set_appearance", json!({ "parts": [made[&150].0], "color": RED }));
    for (when, left, places) in [("the first out", vec![1, 2, 3], vec![150, 400]), ("the run out", vec![0, 3], vec![0, 400]), ("turned round", vec![3, 2, 1, 0], vec![0, 150, 400])] {
        let picks: Vec<&String> = left.iter().map(|i| &lines[*i]).collect();
        b.call("feature_edit", json!({ "feature": "Many", "params": { "selections": picks } }));
        let now = members(&mut b);
        assert_eq!(now.keys().copied().collect::<Vec<_>>(), places, "{when}");
        for (at, (_, name, colour)) in now {
            assert_eq!((name == "Run", name == "Last", colour == RED), (at == 150, at == 400, at == 150), "{when}: the member at {at} is {name}, {colour}");
        }
    }
}

/// What drawings show in a configuration numbered its parts otherwise: the old and new ids of each are told.
#[test]
fn a_configuration_a_drawing_shows_tells_its_old_and_new_ids() {
    use noshape_model::TabContent;
    let mut b = Blocks::new("drawn");
    let ids = b.by_extrudes();
    b.add("mirror", "Many", json!({ "patternType": "PART", "entities": ids, "mirrorPlane": ["plane:right"] }));
    let input = b.call("config_add_input", json!({ "kind": "checkbox", "name": "Short", "default": false }))["input"].as_str().unwrap().to_string();
    b.call("config_configure", json!({ "feature": "E0", "param": "suppressed", "input": input }));
    b.call("config_set_value", json!({ "feature": "E0", "param": "suppressed", "configuration": true, "value": true }));
    call(&mut b.ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": "ISO A3", "suggested_views": true }));
    b.call("document_close", json!({}));
    let mut before = Session::open(&b.path).unwrap().doc.clone();
    let (mut studio, mut short, mut many) = (None, None, None);
    for t in &mut before.tabs {
        if let TabContent::PartStudio(ps) = &mut t.content {
            ps.features.iter_mut().for_each(|f| f.part_numbers = None);
            let mut values = ps.configuration.defaults();
            values.0.insert(input.clone(), "true".into());
            (studio, short, many) = (Some(t.id), Some(values), ps.features.iter().find(|f| f.name == "Many").map(|f| f.id));
        }
    }
    let (studio, short, many) = (studio.unwrap(), short.unwrap(), many.unwrap());
    let defaults = noshape_ops::doc::studio(&before, studio).unwrap().configuration.defaults();
    assert_eq!(read(&before, &[studio], &Reading::default()).configured().count(), 0, "shown nowhere");
    for t in &mut before.tabs {
        if let TabContent::Drawing(d) = &mut t.content {
            for v in d.sheets.iter_mut().flat_map(|s| &mut s.views) {
                if let noshape_model::drawing::ViewKind::Base { config, .. } = &mut v.kind {
                    *config = short.clone();
                }
            }
        }
    }
    let numbers = read(&before, &[studio], &Reading::default());
    let mut after = before.clone();
    apply(&mut after, &numbers);
    let of_many = |config| moved(&before, &after, studio, config, &Reading::default()).into_iter().filter(|(old, _)| old.feature == many).collect::<Vec<_>>();
    let whole = of_many(&defaults);
    assert!(whole.len() == 3 && whole.iter().all(|(old, now)| old == now), "{whole:?}");
    let now = of_many(&short);
    assert_eq!(now, [(whole[0].0.clone(), whole[1].0.clone()), (whole[1].0.clone(), whole[2].0.clone())]);
    let told: Vec<_> = numbers.configured().collect();
    assert!(matches!(told[..], [(tab, config, _)] if tab == studio && *config == short), "{told:?}");
    assert!(now.iter().all(|(old, new)| told[0].2.get(old) == Some(new)), "{told:?}");
}

/// bool 01-02: a mirror with Reapply runs a Part pattern again; the parts it makes there are known by that pattern's copies.
#[test]
fn a_pattern_mirrored_with_reapply_keeps_its_copies() {
    let mut b = Blocks::new("reapplied");
    let (sketch, _) = b.rectangles("Seed", &[[20.0, 0.0, 30.0, 10.0]]);
    let extrude = b.add("extrude", "Seed block", json!({ "entities": [format!("sketch:{sketch}")], "depth": "10 mm" }));
    let seed = b.id(10.0);
    let params = json!({ "patternType": "PART", "entities": [seed], "directionOne": ["plane:front"], "distance": "20 mm", "instanceCount": "5" });
    let pattern = b.add("linearPattern", "Many", params);
    let both = b.add("mirror", "Both", json!({ "patternType": "FEATURE", "instanceFunction": [extrude, pattern], "mirrorPlane": ["plane:right"], "fullFeaturePattern": true }));
    assert_eq!(b.status("Both"), "Ok");
    let both = both.trim_start_matches("feature:").to_string();
    // (Of the mirror's own parts, each one's place along the pattern.)
    let mirrored = |b: &mut Blocks| -> std::collections::BTreeMap<i64, (String, String, String)> {
        let parts = b.call("query_parts", json!({}))["parts"].as_array().unwrap().clone();
        let min = |p: &Value, axis: usize| p["bounding_box"]["min"][axis].as_f64().unwrap().round() as i64;
        let text = |p: &Value, k: &str| p[k].as_str().unwrap().to_string();
        parts.iter().filter(|p| text(p, "id").contains(&both)).map(|p| (min(p, 1).abs(), (text(p, "id"), text(p, "name"), text(p, "color")))).collect()
    };
    let made = mirrored(&mut b);
    assert_eq!(made.len(), 5, "{made:?}");
    let places: Vec<i64> = made.keys().copied().collect();
    let third = made[&places[3]].0.clone();
    b.call("part_rename", json!({ "part": third, "name": "Third" }));
    b.call("part_set_appearance", json!({ "parts": [third], "color": RED }));
    let check = |b: &mut Blocks, when: &str, without: Option<usize>| {
        let now = mirrored(b);
        let left: Vec<i64> = places.iter().enumerate().filter(|(i, _)| Some(*i) != without).map(|(_, p)| *p).collect();
        assert_eq!(now.keys().copied().collect::<Vec<_>>(), left, "{when}");
        for (at, (_, name, colour)) in now {
            assert_eq!((name == "Third", colour == RED), (at == places[3], at == places[3]), "{when}: the copy at {at} is {name}, {colour}");
        }
    };
    check(&mut b, "made", None);
    for (when, skipped, without) in [("the first skipped", json!([{ "index1": "1" }]), Some(1)), ("itself skipped", json!([{ "index1": "3" }]), Some(3)), ("all back", json!([]), None)] {
        let skip = skipped.as_array().is_some_and(|s| !s.is_empty());
        b.call("feature_edit", json!({ "feature": "Many", "params": { "skipInstances": skip, "skippedInstances": skipped } }));
        check(&mut b, when, without);
    }
}

/// An edit while the rollback bar stands above the features whose parts it changes.
#[test]
fn an_edit_above_the_rollback_bar_keeps_the_parts_below_it() {
    let mut b = Blocks::new("rolled-back");
    let ids = b.by_extrudes();
    b.add("mirror", "Many", json!({ "patternType": "PART", "entities": ids, "mirrorPlane": ["plane:right"] }));
    b.add("deleteBodies", "Del", json!({ "entities": ids }));
    b.use_middle();
    b.call("feature_rollback", json!({ "after": "E2" }));
    b.reopen();
    b.call("feature_suppress", json!({ "features": ["E0"], "suppressed": true }));
    b.call("feature_rollback", json!({}));
    b.middle_is_whole("the bar back at the end", &[20.0, 30.0]);
}

/// Another Part Studio with parts derived from the first: `parts`, all of them without any.
fn derive(b: &mut Blocks, tab: &'static str, from: &str, params: Value) {
    call(&mut b.ctx, "tab_create", json!({ "kind": "partstudio", "name": tab }));
    b.tab = tab;
    let mut params = params;
    params["partStudio"] = json!(from);
    b.add("importDerived", "From", params);
}

/// Changes something in the first Part Studio, then looks at `tab` again.
fn in_source(b: &mut Blocks, change: impl Fn(&mut Blocks)) {
    let tab = std::mem::replace(&mut b.tab, "Part Studio 1");
    change(b);
    b.tab = tab;
}

/// qa 01-02 (der3.py): a derived part is its source's, whatever comes, goes or moves before it there.
#[test]
fn a_derived_part_stays_the_one_it_is() {
    for picked in [true, false] {
        let mut b = Blocks::new(if picked { "derived" } else { "derived-whole" });
        let ids = b.by_extrudes();
        derive(&mut b, "Two", "Part Studio 1", if picked { json!({ "parts": ids }) } else { json!({}) });
        b.use_middle();
        let middle = b.id(20.0);
        derive(&mut b, "Three", "Two", json!({ "parts": [middle] }));
        b.tab = "Two";
        b.reopen();
        let third = |b: &mut Blocks, when: &str, volume: Option<f64>| {
            b.tab = "Three";
            assert_eq!(b.parts().iter().map(|p| p.1).collect::<Vec<_>>(), Vec::from_iter(volume), "{when}: the third studio");
            b.tab = "Two";
        };
        let suppress = |b: &mut Blocks, feature: &str, on: bool| in_source(b, |b| drop(b.call("feature_suppress", json!({ "features": [feature], "suppressed": on }))));
        third(&mut b, "opened", Some(1400.0));
        in_source(&mut b, |b| drop(b.call("feature_reorder", json!({ "features": ["S2", "E2"], "to": 0 }))));
        b.middle_is_whole("the last block first", &[10.0, 20.0, 30.0]);
        third(&mut b, "the last block first", Some(1400.0));
        suppress(&mut b, "E0", true);
        b.middle_is_whole("the first suppressed", &[20.0, 30.0]);
        third(&mut b, "the first suppressed", Some(1400.0));
        call(&mut b.ctx, "history_undo", json!({}));
        b.middle_is_whole("undone", &[10.0, 20.0, 30.0]);
        call(&mut b.ctx, "history_redo", json!({}));
        b.middle_is_whole("redone", &[20.0, 30.0]);
        suppress(&mut b, "E1", true);
        b.middle_is_lost("its own source suppressed");
        third(&mut b, "its own source suppressed", None);
        b.reopen();
        b.middle_is_lost("opened again");
        suppress(&mut b, "E1", false);
        suppress(&mut b, "E0", false);
        b.middle_is_whole("all back", &[10.0, 20.0, 30.0]);
        third(&mut b, "all back", Some(1400.0));
    }
}

/// A block drawn first in the source later: a part of its own where the whole studio is derived.
#[test]
fn a_new_part_in_the_source_takes_no_other_ones_place() {
    let mut b = Blocks::new("derived-more");
    b.by_extrudes();
    derive(&mut b, "Two", "Part Studio 1", json!({}));
    b.use_middle();
    in_source(&mut b, |b| {
        let (sketch, _) = b.rectangles("S3", &[[0.0, 80.0, 40.0, 90.0]]);
        b.add("extrude", "E3", json!({ "entities": [format!("sketch:{sketch}")], "depth": "10 mm", "operationType": "NEW" }));
        b.call("feature_reorder", json!({ "features": ["S3", "E3"], "to": 0 }));
    });
    b.middle_is_whole("a fourth block", &[10.0, 20.0, 30.0, 40.0]);
}

/// The source's configuration without one of the parts, followed by the studio derived from it (Input propagation).
#[test]
fn a_part_derived_from_a_configuration_stays_the_one_it_is() {
    let mut b = Blocks::new("derived-configured");
    let ids = b.by_extrudes();
    b.add("mirror", "Many", json!({ "patternType": "PART", "entities": ids, "mirrorPlane": ["plane:right"] }));
    b.add("deleteBodies", "Del", json!({ "entities": ids }));
    let input = b.call("config_add_input", json!({ "kind": "checkbox", "name": "Short", "default": false }))["input"].as_str().unwrap().to_string();
    b.call("config_configure", json!({ "feature": "E0", "param": "suppressed", "input": input }));
    b.call("config_set_value", json!({ "feature": "E0", "param": "suppressed", "configuration": true, "value": true }));
    let parts = [10.0, 20.0, 30.0].map(|w| b.id(w));
    derive(&mut b, "Two", "Part Studio 1", json!({ "parts": parts }));
    b.call("config_copy_inputs", json!({ "from": "Part Studio 1" }));
    b.call("config_propagate", json!({ "input": input }));
    b.use_middle();
    in_source(&mut b, |b| drop(b.call("feature_edit", json!({ "feature": "Many", "params": { "entities": [ids[2], ids[1], ids[0]] } }))));
    b.middle_is_whole("the list turned round", &[10.0, 20.0, 30.0]);
    b.reopen();
    b.call("config_activate", json!({ "values": { "Short": true } }));
    b.middle_is_whole("short", &[20.0, 30.0]);
    b.call("config_activate", json!({ "reset": true }));
    b.middle_is_whole("whole again", &[10.0, 20.0, 30.0]);
}

/// An older Noshape saves the document without what the features noted: it opens as such a document always did, its
/// parts by their places, and what is changed from then on keeps them as they are at that time.
#[test]
fn a_document_an_older_version_saved_goes_by_places_again() {
    let mut b = Blocks::new("older");
    let (sketch, lines) = b.by_regions();
    b.use_middle();
    b.call("sketch_draw", json!({ "sketch": sketch, "tool": "corner_rectangle", "points": [[0, 80], [40, 90]] }));
    b.middle_is_whole("a fourth drawn", &[10.0, 20.0, 30.0, 40.0]);
    assert!(b.save_by_an_older_version() > 0, "nothing was noted");
    b.middle_is_whole("saved by the older version", &[10.0, 20.0, 30.0, 40.0]);
    b.call("sketch_delete", json!({ "sketch": sketch, "entities": lines[0] }));
    b.middle_is_whole("the first region deleted after that", &[20.0, 30.0, 40.0]);
}

/// The app reads the parts of an older version's document after the edit, in the background: the edit, its Undo and its
/// Redo keep them, also undone before they were read.
#[test]
fn parts_read_after_the_edit_are_kept() {
    for undone_first in [false, true] {
        let mut b = Blocks::new(if undone_first { "late-undone" } else { "late" });
        let ids = b.by_extrudes();
        b.add("mirror", "Many", json!({ "patternType": "PART", "entities": ids, "mirrorPlane": ["plane:right"] }));
        b.add("deleteBodies", "Del", json!({ "entities": ids }));
        b.use_middle();
        b.save_by_an_older_version();
        b.call("document_close", json!({}));
        let mut s = Session::open(&b.path).unwrap();
        s.reading = Reading { later: true, ..Default::default() };
        let tab = s.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap().id;
        let first_gone = |s: &Session| matches!(&s.doc.tab(tab).unwrap().content, noshape_model::TabContent::PartStudio(ps) if ps.features.iter().any(|f| f.name == "E0" && f.suppressed));
        s.edit_tab(tab, "Suppress", |c| {
            let noshape_model::TabContent::PartStudio(ps) = c else { unreachable!() };
            ps.features.iter_mut().find(|f| f.name == "E0").unwrap().suppressed = true;
        })
        .unwrap();
        let unread = s.take_unread().expect("the parts are to be read");
        assert!(s.take_unread().is_none());
        if undone_first {
            assert!(s.undo().unwrap() && !first_gone(&s));
        }
        let was = Session::read_state(&s.store.reader().unwrap(), unread.at).unwrap();
        s.keep_read_parts(&unread, &read(&was, &unread.tabs, &Reading::default())).unwrap();
        if !undone_first {
            assert!(s.undo().unwrap() && !first_gone(&s), "one Undo takes the edit back");
        }
        assert!(s.redo().unwrap() && first_gone(&s));
        drop(s);
        b.open();
        b.middle_is_whole("the first gone", &[20.0, 30.0]);
    }
}

/// Both sides of a branch give the same feature another part, cut it and insert it. Merged, the feature is the source's:
/// what uses the other side's part has lost it, and never takes the source's (0.4.128: both cuts and both instances).
#[test]
fn a_merge_never_mixes_the_parts_both_sides_added() {
    for copies in [false, true] {
        let mut b = Blocks::new(if copies { "merge-copies" } else { "merge-regions" });
        let sizes = [(0.0, 10.0), (20.0, 20.0), (40.0, 30.0), (60.0, 40.0)];
        let mut picks: Vec<String> = Vec::new();
        for (i, (y, w)) in sizes.into_iter().enumerate() {
            let sketch = format!("sketch:{}", b.rectangles(&format!("S{i}"), &[[0.0, y, w, y + 10.0]]).0);
            if copies {
                b.add("extrude", &format!("E{i}"), json!({ "entities": [sketch], "depth": "10 mm", "operationType": "NEW" }));
                picks.push(b.id(w));
            } else {
                picks.push(sketch);
            }
        }
        let of = |third: &[usize]| [0, 1].iter().chain(third).map(|&i| picks[i].clone()).collect::<Vec<_>>();
        if copies {
            b.add("mirror", "Many", json!({ "patternType": "PART", "entities": of(&[]), "mirrorPlane": ["plane:right"], "operationType": "NEW" }));
        } else {
            b.add("extrude", "Many", json!({ "entities": of(&[]), "depth": "10 mm", "operationType": "NEW" }));
        }
        for side in ["Main", "B1"] {
            b.call("tab_create", json!({ "kind": "assembly", "name": format!("{side} asm") }));
        }
        let main = b.call("document_info", json!({}))["branch"].as_str().unwrap().to_string();
        b.call("history_create_version", json!({ "name": "base" }));
        b.call("history_create_branch", json!({ "name": "B1" }));
        for (side, third) in [("B1", 3), ("Main", 2)] {
            if side == "Main" {
                b.call("history_switch_branch", json!({ "branch": main }));
            }
            b.call("feature_edit", json!({ "feature": "Many", "params": { "entities": of(&[third]) } }));
            // (A copy is left of the one it's of.)
            let own = b.call("query_parts", json!({}))["parts"].as_array().unwrap().clone();
            let left = |p: &Value| p["bounding_box"]["min"][0].as_f64().unwrap();
            let own = own.iter().filter(|p| (p["volume"].as_f64().unwrap() - sizes[third].1 * 100.0).abs() < 1.0).min_by(|p, q| left(p).total_cmp(&left(q)));
            let id = own.unwrap()["id"].as_str().unwrap().to_string();
            b.call("assembly_insert", json!({ "tab": format!("{side} asm"), "source": "Part Studio 1", "part": id }));
            let (sketch, _) = b.rectangles(&format!("Cut {side}"), &[[-200.0, -200.0, 200.0, 400.0]]);
            let cut = json!({ "entities": [format!("sketch:{sketch}")], "depth": "3 mm", "operationType": "REMOVE", "oppositeDirection": false, "defaultScope": false, "booleanScope": [id] });
            b.add("extrude", &format!("Use {side}"), cut);
            assert_eq!(b.inserted_in(&format!("{side} asm")), sizes[third].1 * 70.0, "{side}, copies {copies}");
        }
        b.call("history_merge", json!({ "branch": "B1", "strategy": "merge" }));
        let cut: Vec<f64> = b.parts().iter().filter(|p| p.1 == p.0 * 70.0).map(|p| p.0).collect();
        assert_eq!(cut, [40.0], "copies {copies}");
        assert_eq!((b.status("Use Main"), b.status("Use B1")), ("Error".into(), "Ok".into()), "copies {copies}");
        assert_eq!((b.inserted_in("Main asm"), b.inserted_in("B1 asm")), (0.0, 2800.0), "copies {copies}");
    }
}

/// The blocks' mirrored copies alone, and a configuration "Short" without the 10 mm one, as an older version saved them:
/// there the copies are numbered by place, so the 20 mm one has the number the 10 mm one has by default. The
/// configuration.
fn saved_with_a_short_configuration(b: &mut Blocks) -> Value {
    let ids = b.by_extrudes();
    b.add("mirror", "Many", json!({ "patternType": "PART", "entities": ids, "mirrorPlane": ["plane:right"] }));
    b.add("deleteBodies", "Del", json!({ "entities": ids }));
    let input = b.call("config_add_input", json!({ "kind": "checkbox", "name": "Short", "default": false }))["input"].as_str().unwrap().to_string();
    b.call("config_configure", json!({ "feature": "E0", "param": "suppressed", "input": input }));
    b.call("config_set_value", json!({ "feature": "E0", "param": "suppressed", "configuration": true, "value": true }));
    let short = json!({ input: true });
    call(&mut b.ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "configuration": short }));
    b.save_by_an_older_version();
    short
}

fn deeper(b: &mut Blocks, depth: &str) {
    b.call("feature_edit", json!({ "feature": "E0", "params": { "depth": depth } }));
}

/// A drawing of a configuration made before the features noted their parts: its dimensions stay on their parts while it
/// shows them as made and once it is updated.
#[test]
fn a_drawing_of_a_configuration_keeps_to_its_parts() {
    for source in ["Part Studio 1", "Assembly 1"] {
        let mut b = Blocks::new(&format!("drawing-of-{}", source.split(' ').next().unwrap()));
        let short = saved_with_a_short_configuration(&mut b);
        let drawing = call(&mut b.ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": "ISO A3" }))["drawing"].clone();
        let mut view = json!({ "drawing": drawing, "source": source, "orientation": "top", "scale": 1, "position": [150, 150] });
        if source == "Part Studio 1" {
            view["configuration"] = short;
        }
        call(&mut b.ctx, "drawing_insert_view", view);
        let corner = call(&mut b.ctx, "drawing_get", json!({ "drawing": drawing }))["views"][0]["bounds"]["min"].clone();
        let at = |x: f64, y: f64| [corner[0].as_f64().unwrap() + x, corner[1].as_f64().unwrap() + y];
        let dimension = |b: &mut Blocks, pick: [f64; 2], place: [f64; 2]| call(&mut b.ctx, "drawing_dimension", json!({ "drawing": drawing, "picks": [pick], "place": place }));
        dimension(&mut b, at(18.0, 10.0), at(18.0, 14.0));
        dimension(&mut b, at(15.0, 30.0), at(15.0, 38.0));
        let shown = |b: &mut Blocks| {
            let g = call(&mut b.ctx, "drawing_get", json!({ "drawing": drawing, "edges": false }));
            let text = |a: &Value| format!("{}{}", a["text"].as_str().unwrap_or("-"), if a["lost"].is_array() { "!" } else { "" });
            (g["out_of_date"] == true, g["annotations"].as_array().unwrap().iter().map(text).collect::<Vec<_>>())
        };
        let is = |stale: bool, texts: &[&str]| (stale, texts.iter().map(|t| t.to_string()).collect::<Vec<_>>());
        assert_eq!(shown(&mut b), is(false, &["20", "30"]), "{source}: as made");
        deeper(&mut b, "12 mm");
        assert_eq!(shown(&mut b), is(true, &["20", "30"]), "{source}: out of date");
        b.call("history_undo", json!({}));
        assert_eq!(shown(&mut b), is(false, &["20", "30"]), "{source}: undone");
        deeper(&mut b, "12 mm");
        deeper(&mut b, "10 mm");
        assert_eq!(shown(&mut b), is(false, &["20", "30"]), "{source}: the same shape, its parts noted");
        b.reopen();
        dimension(&mut b, at(0.0, 25.0), at(-8.0, 25.0));
        assert_eq!(shown(&mut b), is(false, &["20", "30", "10"]), "{source}: a dimension added");
        deeper(&mut b, "14 mm");
        assert_eq!(shown(&mut b), is(true, &["20", "30", "10"]), "{source}: out of date again");
        call(&mut b.ctx, "drawing_update", json!({ "drawing": drawing }));
        assert_eq!(shown(&mut b), is(false, &["20", "30", "10"]), "{source}: updated");
        b.reopen();
        assert_eq!(shown(&mut b), is(false, &["20", "30", "10"]), "{source}: opened again");
    }
}

/// An assembly context made then: what refers to its parts has them after Update context.
#[test]
fn a_context_of_a_configuration_keeps_to_its_parts() {
    let mut b = Blocks::new("context");
    saved_with_a_short_configuration(&mut b);
    let made = call(&mut b.ctx, "assembly_create_part_studio_in_context", json!({ "tab": "Assembly 1" }));
    let widths = |b: &mut Blocks| {
        b.call("document_close", json!({}));
        let doc = Session::open(&b.path).unwrap().doc.clone();
        let parts: Vec<_> = doc.tabs.iter().filter_map(|t| if let noshape_model::TabContent::PartStudio(ps) = &t.content { Some(&ps.contexts) } else { None }).flatten().flat_map(|c| c.parts()).map(|(i, p)| (i, p.body.clone().unwrap(), p.brep.len())).collect();
        b.open();
        parts
    };
    let was = widths(&mut b);
    assert_eq!(was.len(), 2, "{made}");
    deeper(&mut b, "12 mm");
    let studio = made["tab"].as_str().or(made["part_studio"].as_str()).unwrap_or_else(|| panic!("{made}")).to_string();
    call(&mut b.ctx, "context_update", json!({ "tab": studio, "context": "Context 1" }));
    let now = widths(&mut b);
    assert_eq!(now.iter().map(|p| (p.0, p.2)).collect::<Vec<_>>(), was.iter().map(|p| (p.0, p.2)).collect::<Vec<_>>(), "{was:?} {now:?}");
    assert_ne!(now[0].1, was[0].1, "the parts have the numbers noted for them");
}
