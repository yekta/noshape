use super::*;
use crate::document::{Document, TabContent};
use crate::params::{ParamValue, ParamValues};
use crate::partstudio::{Feature, PartStudio};
use crate::reference::Reference;
use std::hash::DefaultHasher;

/// A name as `#[derive]` would have it compared, hashed, written and read: what the code here must agree with.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
struct Derived(Node<Arc<Derived>>);

fn derived(n: &TopoName) -> Derived {
    Derived(n.node(|i| Arc::new(derived(i))))
}

/// The stack of a Windows program's first thread.
const WINDOWS: usize = 1 << 20;
/// Far too small for a step per level.
const SMALL: usize = 1 << 17;

fn with_stack<T: Send>(bytes: usize, f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| std::thread::Builder::new().stack_size(bytes).spawn_scoped(s, f).unwrap().join().unwrap())
}

fn hashed(t: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

/// Some name of every kind, `depth` names deep at most; few values, so that many are equal or nearly.
fn some_name(d: &mut Dice, depth: u32) -> Arc<TopoName> {
    fn source(d: &mut Dice, depth: u32) -> Source {
        match d.roll(if depth == 0 { 3 } else { 5 }) {
            0 => Source::Sketch { sketch: FeatureId(d.roll(2)), entity: d.roll(2) as u32, segment: 0 },
            1 => Source::Region { sketch: FeatureId(1), key: (0..d.roll(3) as u32).collect() },
            2 => Source::Index(d.roll(2) as u32),
            _ => Source::Topo(some_name(d, depth - 1)),
        }
    }
    let feature = FeatureId(d.roll(2));
    let ordinal = d.roll(2) as u16;
    if depth == 0 {
        return Arc::new(if d.roll(2) == 0 { TopoName::Face { feature, role: Role::New(d.roll(2) as u32) } } else { TopoName::Wire { feature, source: source(d, 0) } });
    }
    Arc::new(match d.roll(6) {
        0 => TopoName::Split { parent: some_name(d, depth - 1), by: feature, ordinal },
        1 => TopoName::edge(some_name(d, depth - 1), some_name(d, depth - 1), ordinal),
        2 => {
            let faces = (0..1 + d.roll(3)).map(|_| some_name(d, depth - 1)).collect();
            TopoName::vertex(faces, ordinal)
        }
        3 => TopoName::Wire { feature, source: source(d, depth) },
        4 => TopoName::Boundary { face: some_name(d, depth - 1), ordinal },
        _ => TopoName::Face {
            feature,
            role: match d.roll(10) {
                0 => Role::Side(source(d, depth)),
                1 => Role::CapStart((d.roll(3) > 0).then(|| source(d, depth))),
                2 => Role::CapEnd((d.roll(3) > 0).then(|| source(d, depth))),
                3 => Role::Profile(source(d, depth)),
                4 => Role::Blend(some_name(d, depth - 1)),
                5 => Role::Generated(some_name(d, depth - 1)),
                6 => Role::New(d.roll(2) as u32),
                7 => Role::Copy { instance: d.roll(2) as u32, of: some_name(d, depth - 1) },
                8 => Role::Offset(some_name(d, depth - 1)),
                _ => Role::Datum(d.roll(2) as u32),
            },
        },
    })
}

#[test]
fn names_compare_hash_and_read_as_derived() {
    let mut dice = Dice(0x1234_5678_9abc_def1);
    let names: Vec<_> = (0..240).map(|k| some_name(&mut dice, k % 4)).collect();
    let plain: Vec<_> = names.iter().map(|n| derived(n)).collect();
    for (a, x) in names.iter().zip(&plain) {
        assert_eq!(hashed(a), hashed(x), "{a:?}");
        let text = serde_json::to_string(a).unwrap();
        assert_eq!(text, serde_json::to_string(x).unwrap());
        assert!(serde_json::from_str::<TopoName>(&text).unwrap() == **a, "{text}");
        for (b, y) in names.iter().zip(&plain) {
            assert_eq!(a.cmp(b), x.cmp(y), "{a:?} {b:?}");
            assert_eq!(a == b, x == y, "{a:?} {b:?}");
        }
    }
    assert!(names.iter().filter(|n| n.inner().len() > 1).count() > 20, "names of several names");
}

/// The text of a name in the documents saved so far.
#[test]
fn a_shallow_name_is_written_as_always() {
    let side = Arc::new(TopoName::Face { feature: FeatureId(5), role: Role::Side(Source::Sketch { sketch: FeatureId(4), entity: 2, segment: 0 }) });
    let cut = TopoName::Split { parent: side, by: FeatureId(7), ordinal: 1 };
    assert_eq!(serde_json::to_string(&cut).unwrap(), r#"{"Split":{"parent":{"Face":{"feature":5,"role":{"Side":{"Sketch":{"sketch":4,"entity":2,"segment":0}}}}},"by":7,"ordinal":1}}"#);
    assert_eq!(format!("{cut:?}"), "Split { parent: Face { feature: FeatureId(5), role: Side(Sketch { sketch: FeatureId(4), entity: 2, segment: 0 }) }, by: FeatureId(7), ordinal: 1 }");
}

/// A name `levels` names deep through every kind, and the text the releases up to 0.4.126 wrote for it.
fn deep(levels: u32) -> (Arc<TopoName>, String) {
    let feature = FeatureId(1);
    let (mut name, mut text) = (Arc::new(TopoName::Face { feature, role: Role::New(0) }), r#"{"Face":{"feature":1,"role":{"New":0}}}"#.to_string());
    let end = Arc::new(TopoName::Face { feature: FeatureId(0), role: Role::New(0) });
    for k in 0..levels {
        let of = |before: &str, after: &str| format!("{before}{text}{after}");
        // (Most are cuts: the rest nest a face by more levels.)
        let (n, t) = match k % 20 {
            3 => (TopoName::Face { feature, role: Role::Copy { instance: k, of: name } }, of(&format!(r#"{{"Face":{{"feature":1,"role":{{"Copy":{{"instance":{k},"of":"#), "}}}}")),
            6 => (TopoName::Face { feature, role: Role::Offset(name) }, of(r#"{"Face":{"feature":1,"role":{"Offset":"#, "}}}")),
            9 => (TopoName::Edge { faces: [end.clone(), name], ordinal: 2 }, of(r#"{"Edge":{"faces":[{"Face":{"feature":0,"role":{"New":0}}},"#, r#"],"ordinal":2}}"#)),
            10 => (TopoName::Face { feature, role: Role::Blend(name) }, of(r#"{"Face":{"feature":1,"role":{"Blend":"#, "}}}")),
            13 => (TopoName::Vertex { faces: [end.clone(), name].into(), ordinal: 0 }, of(r#"{"Vertex":{"faces":[{"Face":{"feature":0,"role":{"New":0}}},"#, r#"],"ordinal":0}}"#)),
            14 => (TopoName::Wire { feature, source: Source::Topo(name) }, of(r#"{"Wire":{"feature":1,"source":{"Topo":"#, "}}}")),
            15 => (TopoName::Face { feature, role: Role::CapEnd(Some(Source::Topo(name))) }, of(r#"{"Face":{"feature":1,"role":{"CapEnd":{"Topo":"#, "}}}}")),
            18 => (TopoName::Boundary { face: name, ordinal: 1 }, of(r#"{"Boundary":{"face":"#, r#","ordinal":1}}"#)),
            _ => (TopoName::Split { parent: name, by: FeatureId(k as u64), ordinal: 0 }, of(r#"{"Split":{"parent":"#, &format!(r#","by":{k},"ordinal":0}}}}"#))),
        };
        (name, text) = (Arc::new(n), t);
    }
    (name, text)
}

#[test]
fn a_deep_name_is_read_written_compared_and_dropped_on_any_stack() {
    let (shallow, text) = deep(20);
    assert_eq!(serde_json::to_string(&shallow).unwrap(), text);
    for levels in [130, 1_000, 5_000] {
        let (name, old) = deep(levels);
        let (other, _) = deep(levels);
        let of_another = with_stack(SMALL, || {
            assert!(name == other && name.cmp(&other).is_eq() && hashed(&name) == hashed(&other), "{levels}");
            let other_root = Arc::new(TopoName::Split { parent: other, by: FeatureId(9), ordinal: 0 });
            let other = other_root.remade(|n| matches!(**n, TopoName::Face { role: Role::New(0), feature: FeatureId(1) }).then(|| Arc::new(TopoName::Wire { feature: FeatureId(3), source: Source::Index(8) })), |f| f);
            assert!(other != other_root && !other.look(|n| if matches!(n, TopoName::Face { role: Role::New(0), feature: FeatureId(1) }) { Look::Found } else { Look::Inside }));
            assert!((*other_root).clone() == *other_root);
            assert!(format!("{other:?}").contains("Nodes"));
            serde_json::to_vec(&*other).unwrap()
        });
        with_stack(WINDOWS, move || {
            let text = serde_json::to_string(&*name).unwrap();
            assert!(text.starts_with(r#"{"Nodes":["#), "{levels}: {}", &text[..80]);
            assert!(text.len() < old.len() + old.len() / 2, "{} {}", text.len(), old.len());
            for saved in [&text, &old] {
                let back: TopoName = read_json(saved.as_bytes()).unwrap_or_else(|e| panic!("{levels}: {e}"));
                assert!(back == *name, "{levels}");
                assert_eq!(serde_json::to_string(&back).unwrap(), text);
            }
            assert!(serde_json::from_slice::<TopoName>(old.as_bytes()).is_err(), "what the releases up to 0.4.126 say to it");
            assert!(read_json::<TopoName>(&of_another).unwrap() != *name);
        });
    }
}

/// Parts met again are written once, however often the name goes over them.
#[test]
fn a_repeated_part_is_written_once() {
    let mut face = Arc::new(TopoName::Face { feature: FeatureId(1), role: Role::New(0) });
    for k in 2..200 {
        face = Arc::new(TopoName::Split { parent: face, by: FeatureId(k), ordinal: 0 });
    }
    let (a, b) = (face.clone(), read_json::<TopoName>(&serde_json::to_vec(&*face).unwrap()).unwrap());
    let edge = TopoName::Edge { faces: [a, Arc::new(b)], ordinal: 0 };
    assert_eq!(edge.nodes().len(), 200);
    assert!(read_json::<TopoName>(&serde_json::to_vec(&edge).unwrap()).unwrap() == edge);
}

fn sketch_on(name: &Arc<TopoName>) -> PartStudio {
    let mut params = ParamValues::default();
    params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((**name).clone()), Reference::Face((**name).clone())]));
    params.set("note", ParamValue::Text(r#"{"Split":{"parent":{"#.into()));
    let mut ps = PartStudio::new();
    ps.features.push(Feature { id: FeatureId(1), type_id: "sketch".into(), name: "Sketch \"1\" \\".into(), suppressed: false, params, folder: None, custom_name: false, hidden: false, suppression_expr: None, sub_features: Vec::new(), first_name: None, part_numbers: None });
    ps
}

#[test]
fn a_document_with_a_deep_name_opens() {
    for levels in [130, 1_000, 5_000] {
        with_stack(WINDOWS, move || {
            let (name, old) = deep(levels);
            let mut doc = Document::default();
            let tab = doc.add_tab("Part Studio 1", TabContent::PartStudio(sketch_on(&name)));
            let blobs = doc.to_blobs();
            let back = Document::from_blobs(&blobs).unwrap_or_else(|e| panic!("{levels}: {e}"));
            assert!(back.tab_blob(tab) == doc.tab_blob(tab), "{levels}");

            // As 0.4.126 saved it: the same text with the name nested.
            let blob = String::from_utf8(blobs[&Document::blob_name(tab)].clone()).unwrap();
            let before = blob.replace(&serde_json::to_string(&*name).unwrap(), &old);
            assert_eq!(before.matches(&old).count(), 2);
            let mut saved = blobs.clone();
            saved.insert(Document::blob_name(tab), before.into_bytes());
            let back = Document::from_blobs(&saved).unwrap_or_else(|e| panic!("{levels}: {e}"));
            assert!(back.tab_blob(tab) == doc.tab_blob(tab), "{levels}");
            assert!(back.to_blobs() == blobs, "{levels}");
        });
    }
}

#[test]
fn a_damaged_or_hostile_name_is_a_plain_error() {
    let (_, old) = deep(1_000);
    let twice = |k: usize| format!(r#"{{"Edge":{{"faces":[{k},{k}],"ordinal":0}}}}"#);
    let doubled = (0..60).map(twice).collect::<Vec<_>>().join(",");
    let bad = [
        "[".repeat(1 << 20),
        "[".repeat(1 << 20) + &"]".repeat(1 << 20),
        r#"{"a":"#.repeat(100_000),
        r#"{"a":"#.repeat(100_000) + "1" + &"}".repeat(100_000),
        r#"{"Split":{"parent":"#.repeat(100_000),
        r#"{"Split":{"parent":"#.repeat(100_000) + "1" + &"}}".repeat(100_000),
        old[..old.len() - 1].to_string(),
        old[1..].to_string(),
        old.replace(r#""feature":1,"role":{"New":0}"#, r#""feature":1,"role":{"New":"x"}"#),
        old.replace(r#""by":4,"#, ""),
        old.replacen(r#""by":4,"#, r#""by":4,"by":4,"#, 1),
        old.replace(r#""New":0"#, r#""New":"#),
        old.replace(r#""by":"#, r#""by":""#),
        r#"{"Nodes":[]}"#.into(),
        r#"{"Nodes":[{"Split":{"parent":0,"by":1,"ordinal":0}}]}"#.into(),
        r#"{"Nodes":[{"Face":{"feature":1,"role":{"New":0}}},{"Split":{"parent":7,"by":1,"ordinal":0}}]}"#.into(),
        r#"{"Nodes":[{"Nodes":[{"Face":{"feature":1,"role":{"New":0}}}]}]}"#.into(),
        r#"{"Nodes":"#.repeat(1_000),
        format!(r#"{{"Nodes":[{{"Face":{{"feature":1,"role":{{"New":0}}}}}},{doubled}]}}"#),
    ];
    with_stack(WINDOWS, || {
        for text in &bad {
            let e = read_json::<TopoName>(text.as_bytes()).err().unwrap_or_else(|| panic!("read: {:.120}", text));
            assert!(e.to_string().len() < 200, "{e}");
        }
    });
}

#[test]
fn what_reads_back_is_known_before_it_is_saved() {
    let nested = |levels: usize| "[".repeat(levels - 1) + r#"{"a":"\"[[[{{{"}"# + &"]".repeat(levels - 1);
    for levels in [1, 100, 127, 128, 200] {
        let text = nested(levels);
        let reads = serde_json::from_str::<serde_json::Value>(&text).is_ok();
        assert_eq!((is_readable(text.as_bytes()), reads), (levels <= 127, levels <= 127), "{levels}");
    }
    let (name, old) = deep(1_000);
    assert!(is_readable(&serde_json::to_vec(&*name).unwrap()));
    assert!(!is_readable(old.as_bytes()));
}
