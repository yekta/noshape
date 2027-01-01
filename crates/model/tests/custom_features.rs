//! Feature Studios: custom features written in FeatureScript, evaluated in Part Studios.

use noshape_model::configuration::ConfigValues;
use noshape_model::custom::{self, DocumentScripts, FeatureStudio};
use noshape_model::display::FeatureStatus;
use noshape_model::params::ParamValue;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{BodyId, FeatureId, Reference};
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_model::{Document, TabContent, TabId};
use noshape_units::{ExprValue, UnitPrefs};
use std::f64::consts::PI;

struct Fixture {
    doc: Document,
    fs: TabId,
    units: UnitPrefs,
}

impl Fixture {
    fn new(source: &str) -> Self {
        let mut doc = Document::new();
        let fs = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(source)));
        // Compiling registers the custom feature schemas (new_feature needs them).
        let _ = DocumentScripts::from_document(&doc);
        Fixture { doc, fs, units: UnitPrefs::default() }
    }

    fn set_source(&mut self, source: &str) {
        if let Some(TabContent::FeatureStudio(f)) = self.doc.tab_mut(self.fs).map(|t| &mut t.content) {
            f.source = source.to_string();
        }
    }

    fn opts(&self) -> RegenOptions {
        RegenOptions { custom_features: Some(DocumentScripts::from_document(&self.doc)), ..Default::default() }
    }

    fn ty(&self, name: &str) -> String {
        custom::type_id(self.fs, name)
    }

    fn regen(&self, reg: &mut Regenerator, ps: &PartStudio) -> RegenResult {
        reg.regenerate(ps, &ConfigValues::default(), &self.units, &self.opts())
    }
}

fn expr(s: &str) -> ParamValue {
    ParamValue::Expr(ExprValue::new(s))
}

fn assert_ok(r: &RegenResult) {
    for s in &r.display.features {
        if s.status != FeatureStatus::Ok {
            let notices: Vec<String> = custom::run::outputs().values().flat_map(|o| o.notices.iter().map(|n| format!("{} {}: {}", n.module, n.pos, n.message))).collect();
            let output: String = custom::run::outputs().values().map(|o| o.output.clone()).collect();
            panic!("feature failed: {:?}\nnotices:\n{}\noutput:\n{output}", s.message, notices.join("\n"));
        }
    }
}

fn total_volume(r: &RegenResult) -> f64 {
    r.context.bodies.iter().map(|b| b.shape.volume().unwrap().abs()).sum()
}


/// A Feature Studio with the usual header.
fn studio(body: &str) -> String {
    format!("FeatureScript 3095;\nimport(path : \"onshape/std/geometry.fs\", version : \"3095.0\");\n{body}")
}

const SHAPES: &str = r#"
annotation { "Feature Type Name" : "Box and pin" }
export const boxAndPin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size" }
        isLength(definition.size, LENGTH_BOUNDS);
        annotation { "Name" : "Pin radius" }
        isLength(definition.radius, LENGTH_BOUNDS);
        annotation { "Name" : "Pin fillet" }
        isLength(definition.fillet, BLEND_BOUNDS);
    }
    {
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * definition.size });
        fCylinder(context, id + "pin", { "bottomCenter" : vector(50, 0, 0) * millimeter, "topCenter" : vector(50, 0, 10) * millimeter, "radius" : definition.radius });
        const circles = qGeometry(qCreatedBy(id + "pin", EntityType.EDGE), GeometryType.CIRCLE);
        if (size(evaluateQuery(context, circles)) != 2)
            throw regenError("expected 2 circular edges");
        opFillet(context, id + "fillet", { "entities" : circles, "radius" : definition.fillet });
    });
"#;

#[test]
fn box_and_filleted_cylinder() {
    let fx = Fixture::new(&studio(SHAPES));
    let scripts = DocumentScripts::from_document(&fx.doc);
    let (_, _, compiled) = scripts.studios().next().unwrap();
    assert!(!compiled.has_errors(), "{:?}", compiled.diagnostics);
    assert_eq!(compiled.features.len(), 1);
    let t = compiled.features[0].feature_type;
    assert_eq!(t.name, "Box and pin");
    assert_eq!(t.params.iter().map(|p| p.label).collect::<Vec<_>>(), ["Size", "Pin radius", "Pin fillet"]);

    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("boxAndPin"), &fx.units).expect("custom feature type is registered");
    assert_eq!(f.name, "Box and pin 1");
    f.params.set("size", expr("20 mm"));
    f.params.set("radius", expr("4 mm"));
    f.params.set("fillet", expr("1 mm"));
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 2, "box + pin (sketches deleted)");
    assert!(r.context.sketches.is_empty(), "fCuboid / fCylinder delete their sketches");
    let cube = r.context.bodies.iter().find(|b| b.faces.len() == 6).expect("box with 6 faces");
    assert!((cube.shape.volume().unwrap() - 0.02f64.powi(3)).abs() < 1e-12);
    let pin = r.context.bodies.iter().find(|b| b.faces.len() != 6).unwrap();
    assert_eq!(pin.faces.len(), 5, "cylinder side, 2 caps, 2 fillets");
    let plain = PI * 0.004f64.powi(2) * 0.01;
    let v = pin.shape.volume().unwrap();
    assert!(v < plain && v > plain * 0.8, "filleted pin volume {v} vs {plain}");
    // Everything belongs to the custom feature.
    let fid = ps.features[0].id;
    assert!(r.context.bodies.iter().all(|b| b.faces.iter().all(|n| n.creator() == Some(fid))));
    assert_ne!(r.context.bodies[0].id, r.context.bodies[1].id);
}

/// A custom or std feature's number reads a Variable feature's value (c2-hgr-riser-weldment's Sheet metal model 1:
/// depth #GuideLG, thickness #GuideThick; was "Variable not found").
#[test]
fn a_custom_features_length_reads_a_variable_features_value() {
    let fx = Fixture::new(&studio(SHAPES));
    let mut ps = PartStudio::new();
    let mut v = ps.new_feature("assignVariable", &fx.units).unwrap();
    v.params.set("name", ParamValue::Text("w".into()));
    v.params.set("variableType", ParamValue::Enum("LENGTH".into()));
    v.params.set("lengthValue", expr("15 mm"));
    ps.features.push(v);
    let mut f = ps.new_feature(&fx.ty("boxAndPin"), &fx.units).unwrap();
    f.params.set("size", expr("#w + 5 mm"));
    f.params.set("radius", expr("4 mm"));
    f.params.set("fillet", expr("1 mm"));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let cube = r.context.bodies.iter().find(|b| b.faces.len() == 6).expect("box with 6 faces");
    assert!((cube.shape.volume().unwrap() - 0.02f64.powi(3)).abs() < 1e-12);
}

const BOSS: &str = r#"
annotation { "Feature Type Name" : "Boss" }
export const boss = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Face", "Filter" : EntityType.FACE && GeometryType.PLANE, "MaxNumberOfPicks" : 1 }
        definition.face is Query;
        annotation { "Name" : "Height" }
        isLength(definition.height, LENGTH_BOUNDS);
        annotation { "Name" : "Cut instead", "Default" : false }
        definition.cut is boolean;
    }
    {
        if (isQueryEmpty(context, definition.face))
            throw regenError("Select a planar face", ["face"]);
        const plane = evPlane(context, { "face" : definition.face });
        opExtrude(context, id + "extrude", {
                "entities" : definition.face,
                "direction" : definition.cut ? -plane.normal : plane.normal,
                "endBound" : BoundingType.BLIND,
                "endDepth" : definition.height
        });
        const owner = qOwnerBody(definition.face);
        opBoolean(context, id + "boolean", {
                "tools" : qCreatedBy(id + "extrude", EntityType.BODY),
                "targets" : owner,
                "operationType" : definition.cut ? BooleanOperationType.SUBTRACTION : BooleanOperationType.UNION
        });
    });
"#;

#[test]
fn query_param_extrudes_selected_face() {
    let fx = Fixture::new(&studio(BOSS));
    let opts = fx.opts();
    let mut ps = PartStudio::new();
    let mut cube = ps.new_feature("cube", &fx.units).unwrap();
    cube.params.set("sideLength", expr("20 mm"));
    ps.features.push(cube);
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    assert_ok(&r);
    let body = &r.context.bodies[0];
    let top = (0..body.faces.len())
        .max_by(|a, b| {
            let z = |i: usize| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().centroid().unwrap().z;
            z(*a).total_cmp(&z(*b))
        })
        .unwrap();
    let face = Reference::Face((*body.faces[top]).clone());
    let mut boss = ps.new_feature(&fx.ty("boss"), &fx.units).unwrap();
    boss.params.set("face", ParamValue::Query(vec![face.clone()]));
    boss.params.set("height", expr("10 mm"));
    let boss_id = boss.id;
    ps.features.push(boss);
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1, "boss merged into the cube");
    let v = total_volume(&r);
    let expected = 0.02f64.powi(3) * 1.5;
    assert!((v - expected).abs() < 1e-12, "{v} vs {expected}");
    let named = r.context.bodies[0].faces.iter().filter(|n| n.creator() == Some(boss_id)).count();
    assert!(named >= 1, "boss faces named by the custom feature: {named}");

    ps.features[1].params.set("cut", ParamValue::Bool(true));
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    assert_ok(&r);
    let expected = 0.02f64.powi(3) * 0.5;
    assert!((total_volume(&r) - expected).abs() < 1e-12, "{} vs {expected}", total_volume(&r));

    // No face: the custom error and its faulty parameter.
    ps.features[1].params.set("face", ParamValue::Query(vec![]));
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    assert_eq!(r.display.features[1].status, FeatureStatus::Error);
    assert_eq!(r.display.features[1].message.as_deref(), Some("Select a planar face"));
}

const BLOCK: &str = r#"
annotation { "Feature Type Name" : "Block" }
export const block = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Width" }
        isLength(definition.width, { (millimeter) : [1, 30, 1000] } as LengthBoundSpec);
    }
    {
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(definition.width, 20 * millimeter, 10 * millimeter) });
    });
"#;

/// The edge of the block at x = max, z = max (along y).
fn top_right_edge(r: &RegenResult) -> Reference {
    let b = &r.context.bodies[0];
    let bb = b.shape.bounding_box(false).unwrap();
    let i = (0..b.edges.len())
        .find(|&i| {
            let (p, q) = b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).unwrap().endpoints().unwrap();
            (p.x - bb.max.x).abs() < 1e-6 && (q.x - bb.max.x).abs() < 1e-6 && (p.z - bb.max.z).abs() < 1e-6 && (q.z - bb.max.z).abs() < 1e-6
        })
        .expect("edge");
    Reference::Edge((*b.edges[i]).clone())
}

#[test]
fn downstream_fillet_survives_param_change() {
    let fx = Fixture::new(&studio(BLOCK));
    let mut ps = PartStudio::new();
    let block = ps.new_feature(&fx.ty("block"), &fx.units).unwrap();
    ps.features.push(block);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    // The precondition's millimeter default.
    let v = total_volume(&r);
    assert!((v - 0.03 * 0.02 * 0.01).abs() < 1e-12, "default width 30 mm: {v}");

    let edge = top_right_edge(&r);
    let mut fillet = ps.new_feature("fillet", &fx.units).unwrap();
    fillet.params.set("entities", ParamValue::Query(vec![edge.clone()]));
    fillet.params.set("radius", expr("2 mm"));
    ps.features.push(fillet);
    let removed = (4.0 - PI) / 4.0 * 0.002f64.powi(2) * 0.02;
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let v = total_volume(&r);
    assert!((v - (0.03 * 0.02 * 0.01 - removed)).abs() < 1e-11, "volume {v}");

    // Change the parameter: the fillet still finds its edge.
    ps.features[0].params.set("width", expr("45 mm"));
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let v = total_volume(&r);
    assert!((v - (0.045 * 0.02 * 0.01 - removed)).abs() < 1e-11, "volume after edit {v}");

    // Editing the feature body (not its declaration) keeps names too.
    let mut fx = fx;
    fx.set_source(&studio(&BLOCK.replace("vector(0, 0, 0) * millimeter", "vector(5, 0, 0) * millimeter")));
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let bb = r.context.bodies[0].shape.bounding_box(false).unwrap();
    assert!((bb.min.x - 0.005).abs() < 1e-5, "studio edit regenerated the Part Studio: {}", bb.min.x);

    // Out of the precondition's bounds.
    ps.features[0].params.set("width", expr("0.5 mm"));
    let r = fx.regen(&mut reg, &ps);
    assert_eq!(r.display.features[0].status, FeatureStatus::Error);
}

#[test]
pub(crate) fn compile_and_runtime_errors_become_feature_errors() {
    let mut fx = Fixture::new(&studio(BLOCK));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("block"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    assert_ok(&fx.regen(&mut reg, &ps));

    let status = |r: &RegenResult| (r.display.features[0].status, r.display.features[0].message.clone().unwrap_or_default());

    // Parse error.
    fx.set_source(&studio(&BLOCK.replace("fCuboid(", "var x = ;\nfCuboid(")));
    let (st, msg) = status(&fx.regen(&mut reg, &ps));
    assert_eq!(st, FeatureStatus::Error);
    assert!(msg.contains("Feature Studio has errors"), "{msg}");

    // A thrown error.
    fx.set_source(&studio(&BLOCK.replace("fCuboid(", "throw regenError(\"Nope, not today\");\nfCuboid(")));
    let (st, msg) = status(&fx.regen(&mut reg, &ps));
    assert_eq!((st, msg.as_str()), (FeatureStatus::Error, "Nope, not today"));
    // Live's "Runtime information" (workflows-1123 12: the navbar's notices icon stays a grey ✓).
    let out = custom::run::output_of(ps.features[0].id).expect("the run's notices");
    let thrown: Vec<String> = out.notices.iter().map(|n| format!("{:?} {}", n.kind, n.message)).collect();
    assert_eq!(thrown, ["Info throw Nope, not today"]);

    // A failing operation: the ErrorStringEnum text.
    fx.set_source(&studio(&BLOCK.replace("fCuboid(context, id + \"box\"", "opFillet(context, id + \"f\", { \"entities\" : qNothing(), \"radius\" : 1 * millimeter });\nfCuboid(context, id + \"box\"")));
    let (st, msg) = status(&fx.regen(&mut reg, &ps));
    assert_eq!(st, FeatureStatus::Error);
    assert_eq!(msg, "Select edges or faces to fillet.");

    // A language error (string thrown by the runtime).
    fx.set_source(&studio(&BLOCK.replace("fCuboid(", "var m = undefined; m.x = 1;\nfCuboid(")));
    let (st, _) = status(&fx.regen(&mut reg, &ps));
    assert_eq!(st, FeatureStatus::Error);

    // The feature is no longer declared.
    fx.set_source(&studio(&BLOCK.replace("export const block", "export const other")));
    let (st, msg) = status(&fx.regen(&mut reg, &ps));
    assert_eq!(st, FeatureStatus::Error);
    assert!(msg.contains("no longer defines"), "{msg}");

    // Feature Studio tab deleted.
    fx.doc.remove_tab(fx.fs);
    let (st, msg) = status(&fx.regen(&mut reg, &ps));
    assert_eq!(st, FeatureStatus::Error);
    assert!(msg.contains("no longer exists"), "{msg}");

    // Fixing the source recovers.
    let mut fx = Fixture::new(&studio(BLOCK));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("block"), &fx.units).unwrap();
    ps.features.push(f);
    fx.set_source("garbage (");
    assert_eq!(status(&fx.regen(&mut reg, &ps)).0, FeatureStatus::Error);
    fx.set_source(&studio(BLOCK));
    assert_ok(&fx.regen(&mut reg, &ps));
}

#[test]
fn queries_patterns_and_enums() {
    let src = r#"
export enum PegShape
{
    annotation { "Name" : "Round" }
    ROUND,
    annotation { "Name" : "Square" }
    SQUARE
}

annotation { "Feature Type Name" : "Ring of pegs" }
export const ringOfPegs = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Count" }
        isInteger(definition.count, { (unitless) : [1, 6, 50] } as IntegerBoundSpec);
        annotation { "Name" : "Radius" }
        isLength(definition.radius, LENGTH_BOUNDS);
        annotation { "Name" : "Shape" }
        definition.shape is PegShape;
    }
    {
        fCylinder(context, id + "base", { "bottomCenter" : vector(0, 0, 0) * meter, "topCenter" : vector(0, 0, 5) * millimeter, "radius" : definition.radius + 10 * millimeter });
        const r = definition.radius;
        if (definition.shape == PegShape.ROUND)
            fCylinder(context, id + "peg", { "bottomCenter" : vector(r, 0 * meter, 5 * millimeter), "topCenter" : vector(r, 0 * meter, 13 * millimeter), "radius" : 3 * millimeter });
        else
            fCuboid(context, id + "peg", { "corner1" : vector(r - 3 * millimeter, -3 * millimeter, 5 * millimeter), "corner2" : vector(r + 3 * millimeter, 3 * millimeter, 13 * millimeter) });
        var transforms = [];
        var names = [];
        for (var i = 1; i < definition.count; i += 1)
        {
            transforms = append(transforms, rotationAround(Z_AXIS, i * 360 / definition.count * degree));
            names = append(names, "" ~ i);
        }
        opPattern(context, id + "pattern", { "entities" : qCreatedBy(id + "peg", EntityType.BODY), "transforms" : transforms, "instanceNames" : names });
        if (size(evaluateQuery(context, qCreatedBy(id + "pattern", EntityType.BODY))) != definition.count - 1)
            throw "pattern count";
        opBoolean(context, id + "union", { "tools" : qCreatedBy(id, EntityType.BODY), "operationType" : BooleanOperationType.UNION });
        const parts = qAllModifiableSolidBodies();
        if (size(evaluateQuery(context, parts)) != 1)
            throw "union failed";
        const bx = evBox3d(context, { "topology" : parts });
        if (abs(bx.maxCorner[2] - bx.minCorner[2] - 13 * millimeter) > 1e-9 * meter)
            throw "height";
        if (evVolume(context, { "entities" : parts }) <= 0 * meter ^ 3)
            throw "volume";
    });
"#;
    let fx = Fixture::new(&studio(src));
    let scripts = DocumentScripts::from_document(&fx.doc);
    let (_, _, c) = scripts.studios().next().unwrap();
    assert!(!c.has_errors(), "{:?}", c.diagnostics);
    let shape = c.features[0].feature_type.params.iter().find(|p| p.id == "shape").unwrap();
    match &shape.kind {
        noshape_model::params::ParamKind::Enum { options, default } => {
            assert_eq!(options.to_vec(), vec![("ROUND", "Round"), ("SQUARE", "Square")]);
            assert_eq!(*default, "ROUND");
        }
        _ => panic!("enum parameter"),
    }
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("ringOfPegs"), &fx.units).unwrap();
    f.params.set("radius", expr("30 mm"));
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1);
    ps.features[0].params.set("shape", ParamValue::Enum("SQUARE".into()));
    ps.features[0].params.set("count", expr("4"));
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let base = PI * 0.04f64.powi(2) * 0.005;
    let pegs = 4.0 * 0.006 * 0.006 * 0.008;
    assert!((total_volume(&r) - (base + pegs)).abs() < 1e-10, "{}", total_volume(&r));
    // Out-of-range integer parameter.
    ps.features[0].params.set("count", expr("80"));
    let r = fx.regen(&mut reg, &ps);
    assert_eq!(r.display.features[0].status, FeatureStatus::Error);
}

#[test]
fn visibility_follows_precondition_ifs() {
    let src = r#"
annotation { "Feature Type Name" : "Plate" }
export const plate = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Round corners", "Default" : true }
        definition.round is boolean;
        if (definition.round)
        {
            annotation { "Name" : "Corner radius" }
            isLength(definition.radius, BLEND_BOUNDS);
        }
        else
        {
            annotation { "Name" : "Chamfer" }
            isLength(definition.chamfer, BLEND_BOUNDS);
        }
    }
    {
    });
"#;
    let fx = Fixture::new(&studio(src));
    let t = noshape_model::features::get(&fx.ty("plate")).unwrap();
    let mut v = noshape_model::params::ParamValues::default();
    noshape_model::params::fill_defaults(&t.params, &mut v, &fx.units);
    let vis = |v: &noshape_model::params::ParamValues| t.params.iter().filter(|p| p.is_visible(v)).map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(vis(&v), ["round", "radius"]);
    v.set("round", ParamValue::Bool(false));
    assert_eq!(vis(&v), ["round", "chamfer"]);
}

/// A feature whose definition map has another name (asm-isaac-ball's GearLab: `def is map`): its parameters as
/// `definition`'s, conditions included.
#[test]
fn a_definition_named_otherwise_declares_its_parameters() {
    let src = r#"
export enum Method
{
    annotation { "Name" : "Manual" }
    MANUAL,
    annotation { "Name" : "Inherit" }
    INHERIT
}

annotation { "Feature Type Name" : "Gear" }
export const gear = defineFeature(function(context is Context, id is Id, def is map)
    precondition
    {
        annotation { "Name" : "Build method" }
        def.method is Method;
        if (def.method == Method.MANUAL)
        {
            annotation { "Name" : "Module" }
            isLength(def.m, BLEND_BOUNDS);
        }
        annotation { "Name" : "Teeth" }
        isInteger(def.z, POSITIVE_COUNT_BOUNDS);
    }
    {
    });
"#;
    let fx = Fixture::new(&studio(src));
    let t = noshape_model::features::get(&fx.ty("gear")).unwrap();
    let mut v = noshape_model::params::ParamValues::default();
    noshape_model::params::fill_defaults(&t.params, &mut v, &fx.units);
    let vis = |v: &noshape_model::params::ParamValues| t.params.iter().filter(|p| p.is_visible(v)).map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(vis(&v), ["method", "m", "z"]);
    v.set("method", ParamValue::Enum("INHERIT".into()));
    assert_eq!(vis(&v), ["method", "z"]);
}

#[test]
fn demo_feature_studio_regenerates() {
    let doc = noshape_model::demo::demo_document();
    let scripts = DocumentScripts::from_document(&doc);
    let (_, _, c) = scripts.studios().next().expect("demo has a Feature Studio");
    assert!(!c.has_errors(), "{:?}", c.diagnostics);
    assert_eq!(c.features.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["flange", "boltCircle"]);
    let tab = doc.tabs.iter().find(|t| t.name == "Flange").expect("Flange Part Studio");
    let TabContent::PartStudio(ps) = &tab.content else { panic!() };
    assert_eq!(ps.features.len(), 2);
    let opts = RegenOptions { custom_features: Some(scripts.clone()), ..Default::default() };
    let r = Regenerator::new().regenerate(ps, &ConfigValues::default(), &doc.settings.units, &opts);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1);
    let v = total_volume(&r);
    let disk = PI * 0.04f64.powi(2) * 0.008;
    assert!(v > disk * 0.8 && v < disk * 1.4, "flange volume {v}");
    let TabContent::PartStudio(plate) = &doc.tabs[0].content else { panic!() };
    assert_ok(&Regenerator::new().regenerate(plate, &ConfigValues::default(), &doc.settings.units, &opts));
}

#[test]
fn new_feature_studio_template_compiles() {
    let fx = Fixture::new(&FeatureStudio::template().source);
    let scripts = DocumentScripts::from_document(&fx.doc);
    let (_, _, c) = scripts.studios().next().unwrap();
    assert!(!c.has_errors(), "{:?}", c.diagnostics);
    assert!(c.features.is_empty());
}

/// The public Displacement map feature (tests/fs/displacement_map.fs, FeatureScript 3044) on a Ø50 × 60 mm cylinder (live's case, behaviours.md "P1 DISPLACEMENT-MAP")'s
/// `face` ("side" or "top") with the pixel values `csv`: degree 5, black 0 mm, white 1 mm. The regeneration, its
/// seconds.
fn displacement_map(csv: &str, face: &str, replace: bool) -> (RegenResult, f64) {
    let (ps, units, opts) = displacement_map_studio(csv, face, replace);
    let t = std::time::Instant::now();
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
    (r, t.elapsed().as_secs_f64())
}

/// The cylinder and the Displacement map ([`displacement_map`]), not regenerated yet.
fn displacement_map_studio(csv: &str, face: &str, replace: bool) -> (PartStudio, UnitPrefs, RegenOptions) {
    let cylinder = studio(
        r#"
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * meter, "topCenter" : vector(0, 0, 60) * millimeter, "radius" : 25 * millimeter });
    });
"#,
    );
    let mut doc = Document::new();
    let disp = doc.add_tab("Displacement map", TabContent::FeatureStudio(FeatureStudio::new(include_str!("fs/displacement_map.fs"))));
    let cyl = doc.add_tab("Cylinder", TabContent::FeatureStudio(FeatureStudio::new(&cylinder)));
    let table = doc.add_tab("leather.csv", TabContent::File(noshape_model::file_tab::FileTab::new("leather.csv", csv.as_bytes(), 0)));
    let scripts = DocumentScripts::from_document(&doc);
    for (_, name, c) in scripts.studios() {
        assert!(!c.has_errors(), "{name}: {:?}", c.diagnostics);
    }
    let units = UnitPrefs::default();
    let opts = RegenOptions { custom_features: Some(scripts.clone()), ..Default::default() };
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&custom::type_id(cyl, "testCylinder"), &units).unwrap());
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert_ok(&r);
    let b = &r.context.bodies[0];
    let pick = (0..b.faces.len())
        .find(|&i| {
            let s = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().face_surface().unwrap();
            match face {
                "side" => matches!(s, noshape_kernel::Surface::Cylinder { .. }),
                _ => matches!(s, noshape_kernel::Surface::Plane(_)) && b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().centroid().unwrap().z > 0.03,
            }
        })
        .expect("the face");
    let mut f = ps.new_feature(&custom::type_id(disp, "displacementMap"), &units).unwrap();
    f.params.set("imageTable", ParamValue::Text(table.to_string()));
    f.params.set("face", ParamValue::Query(vec![Reference::Face((*b.faces[pick]).clone())]));
    f.params.set("degree", expr("5"));
    f.params.set("blackValue", expr("0 mm"));
    f.params.set("whiteValue", expr("1 mm"));
    f.params.set("replaceFace", ParamValue::Bool(replace));
    ps.features.push(f);
    (ps, units, opts)
}

/// Pixel values 0-255 of a `n` × `n` image: a diagonal wave.
fn wave_csv(n: usize) -> String {
    (0..n).map(|i| (0..n).map(|j| format!("{}", ((((i + 2 * j) as f64) * 0.7).sin() * 127.5 + 127.5).round() as i32)).collect::<Vec<_>>().join(",") + "\n").collect()
}

/// Pixel values 0-255 of a `n` × `n` image: noise, as a leather texture's (every sample its own).
fn noise_csv(n: usize) -> String {
    let px = |i: usize, j: usize| {
        let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        h ^= h >> 29;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        (h >> 56) as u8
    };
    (0..n).map(|i| (0..n).map(|j| px(i, j).to_string()).collect::<Vec<_>>().join(",") + "\n").collect()
}

/// The Displacement map (the last feature) regenerated with its info "<n> samples", as live.
fn assert_samples(r: &RegenResult, info: &str) {
    let last = r.display.features.last().expect("the feature");
    if last.status != FeatureStatus::Info || last.message.as_deref() != Some(info) {
        assert_ok(r);
    }
}

/// The user's Displacement map (DISPLACEMENT-MAP): on the cylinder's periodic side face and on its flat top, a sheet of
/// the displaced points beside the part (Replace face off), or the face replaced by it.
#[test]
fn displacement_map_on_a_cylinder() {
    let csv = wave_csv(24);
    let plain = PI * 0.025f64.powi(2) * 0.06;
    let solid_volume = |r: &RegenResult| r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.shape.volume().unwrap().abs()).sum::<f64>();
    for face in ["side", "top"] {
        let (r, _) = displacement_map(&csv, face, false);
        assert_samples(&r, "576 samples");
        assert_eq!(r.context.bodies.iter().map(|b| b.kind).collect::<Vec<_>>(), [noshape_model::display::BodyKind::Solid, noshape_model::display::BodyKind::Surface], "{face}: the part and the displaced sheet");
        assert!((solid_volume(&r) - plain).abs() < 1e-12, "{face}: the part as it was");
        let (r, _) = displacement_map(&csv, face, true);
        assert_samples(&r, "576 samples");
        assert_eq!(r.context.bodies.len(), 1, "{face}: the face replaced");
        // (Live: the replaced face one B-spline face, the part's 3 faces still.)
        assert_eq!(r.context.bodies[0].shape.faces().len(), 3, "{face}: the part's faces");
        let v = solid_volume(&r);
        let grown = match face {
            "side" => PI * 0.026f64.powi(2) * 0.06,
            _ => PI * 0.025f64.powi(2) * 0.061,
        };
        assert!(v > plain && v < grown, "{face}: volume {v} between {plain} and {grown}");
    }
}

/// DISPLACEMENT-MAP at scale (lead 11-05: Replace face must scale): a noise map at 512² and 704² on the cylinder's side
/// and top, Replace face on. Each step (the feature, the part's check and volume, its preview and fine display meshes)
/// about linear in the poles: 704²'s within 3× 512²'s (1.9× the poles); the preview mesh of 512²'s side took 650 s in
/// BRepMesh before, 1024²'s top 48 s. Then 1024² (the user's map: live stops at 500 000 control points, a limit of its
/// own we don't copy), Replace face off and on, side and top: each builds, its times printed (NOSHAPE_DISP_MAP=<csv>:
/// that map at 1024², the user's leather031-1024.csv, in place of the noise).
/// One Displacement map timed (NOSHAPE_DISP_MAP=<csv>, NOSHAPE_DISP_CASE=<side|top>:<0|1> Replace face; with
/// NOSHAPE_FS_PROFILE / NOSHAPE_KERNEL_PROFILE for its steps).
#[test]
#[ignore = "T2 probe: NOSHAPE_DISP_MAP"]
fn displacement_map_profile_probe() {
    let Ok(path) = std::env::var("NOSHAPE_DISP_MAP") else { return };
    let csv = std::fs::read_to_string(path).expect("the map");
    let case = std::env::var("NOSHAPE_DISP_CASE").unwrap_or("side:1".into());
    let (face, replace) = case.split_once(':').unwrap_or(("side", "1"));
    let (r, secs) = displacement_map(&csv, face, replace == "1");
    assert_samples(&r, &format!("{} samples", csv.lines().count() * csv.lines().next().map_or(0, |l| l.split(',').count())));
    noshape_kernel::kernel_profile_mark(&format!("{face} replace {replace}"));
    println!("DISP {face} replace {replace}: {secs:.2} s");
}

#[test]
#[ignore = "T2: timing, ~1 min"]
fn displacement_map_scales() {
    let mut rows: Vec<(usize, &str, [f64; 5])> = Vec::new();
    // (NOSHAPE_DISP_ONE=<n>:<face>: that case alone, its part written to NOSHAPE_DISP_DUMP, the meshes left out.)
    let one = std::env::var("NOSHAPE_DISP_ONE").ok();
    for n in [512, 704] {
        let csv = noise_csv(n);
        for face in ["side", "top"] {
            if let Some(o) = &one {
                if *o != format!("{n}:{face}") {
                    continue;
                }
                let (r, secs) = displacement_map(&csv, face, true);
                eprintln!("DISP {n}² {face}: feature {secs:.2} s");
                if let Ok(out) = std::env::var("NOSHAPE_DISP_DUMP") {
                    noshape_kernel::write_brep(&r.context.bodies[0].shape, std::path::Path::new(&out)).unwrap();
                }
                let b = &r.context.bodies[0].shape;
                for preview in [false, true] {
                    let (lin, ang) = noshape_model::regen::display_deflection(b, 1.0, preview);
                    eprintln!("DISP {n}² {face}: preview {preview}: deflections {lin:.3e} {ang:.3}");
                }
                return;
            }
            let (r, secs) = displacement_map(&csv, face, true);
            assert_samples(&r, &format!("{} samples", n * n));
            let b = &r.context.bodies[0].shape;
            let t = std::time::Instant::now();
            assert!(b.is_valid(), "{n}² {face}: a valid part");
            let check = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            let v = b.volume().unwrap();
            let volume = t.elapsed().as_secs_f64();
            let mesh = |preview: bool| {
                let (lin, ang) = noshape_model::regen::display_deflection(b, 1.0, preview);
                let t = std::time::Instant::now();
                let m = noshape_kernel::tessellate(b, lin, ang, true).unwrap();
                assert!(!m.indices.is_empty());
                t.elapsed().as_secs_f64()
            };
            let (preview, fine) = (mesh(true), mesh(false));
            println!("DISP {n}² {face}: feature {secs:.2} s, check {check:.2} s, volume {volume:.2} s ({:.3} cm³), preview mesh {preview:.2} s, fine mesh {fine:.2} s", v * 1e6);
            rows.push((n, face, [secs, check, volume, preview, fine]));
        }
    }
    let names = ["feature", "check", "volume", "preview mesh", "fine mesh"];
    for face in ["side", "top"] {
        let at = |n: usize| rows.iter().find(|r| r.0 == n && r.1 == face).unwrap().2;
        let (small, big) = (at(512), at(704));
        for k in 0..5 {
            // (A floor for steps too quick to time.)
            assert!(big[k] <= 3.0 * small[k].max(0.1), "{face}: {} {:.2} s at 704², {:.2} s at 512²", names[k], big[k], small[k]);
        }
    }
    let csv = std::env::var("NOSHAPE_DISP_MAP").map(|p| std::fs::read_to_string(p).expect("the map")).unwrap_or_else(|_| noise_csv(1024));
    for face in ["side", "top"] {
        for replace in [false, true] {
            let (r, secs) = displacement_map(&csv, face, replace);
            assert_samples(&r, &format!("{} samples", 1024 * 1024));
            assert_eq!(r.context.bodies.len(), if replace { 1 } else { 2 }, "1024² {face} replace {replace}");
            let b = &r.context.bodies.last().unwrap().shape;
            let t = std::time::Instant::now();
            assert!(b.is_valid(), "1024² {face} replace {replace}: valid");
            let check = t.elapsed().as_secs_f64();
            let mesh = |preview: bool| {
                let (lin, ang) = noshape_model::regen::display_deflection(b, 1.0, preview);
                let t = std::time::Instant::now();
                assert!(!noshape_kernel::tessellate(b, lin, ang, true).unwrap().indices.is_empty());
                t.elapsed().as_secs_f64()
            };
            let (preview, fine) = (mesh(true), mesh(false));
            println!("DISP 1024² {face} replace {replace}: feature {secs:.2} s, check {check:.2} s, preview mesh {preview:.2} s, fine mesh {fine:.2} s");
        }
    }
}

/// CANCEL-LATENCY on the Displacement map (lead 11-05: its cancel did nothing): a noise map of each side of
/// NOSHAPE_DISP_N (default "704,1024") on the cylinder's side, Replace face on, its regeneration (the interpreter,
/// opCreateBSplineSurface, Replace face's edge carry and checks, the display mesh) aborted after each of
/// NOSHAPE_CANCEL_AT (seconds, default "0.5,1,2,3,4,5,6,8") and 0.1-0.6 s before its end; then the part's display mesh alone, under a cancel
/// flag set after 20, 50 and 100 ms. Prints the time from the abort to the return; target 100 ms.
#[test]
#[ignore = "T2 tool: cancel latency on a dense Displacement map"]
fn displacement_map_cancel_latency_probe() {
    let sizes: Vec<usize> = std::env::var("NOSHAPE_DISP_N").unwrap_or("704,1024".into()).split(',').filter_map(|x| x.trim().parse().ok()).collect();
    let at: Vec<f64> = std::env::var("NOSHAPE_CANCEL_AT").unwrap_or("0.5,1,2,3,4,5,6,8".into()).split(',').filter_map(|x| x.trim().parse().ok()).collect();
    for n in sizes {
        let (ps, units, opts) = displacement_map_studio(&noise_csv(n), "side", true);
        let mut worst = 0.0f64;
        // (Also near the end, where the display is meshed: the uncancelled run's time less 0.1-0.6 s.)
        let whole = {
            let t = std::time::Instant::now();
            let _ = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
            t.elapsed().as_secs_f64()
        };
        let tail: Vec<f64> = [0.6, 0.45, 0.3, 0.2, 0.1].iter().map(|d| whole - d).filter(|&t| t > 0.0).collect();
        for &t in at.iter().filter(|&&t| t < whole).chain(&tail) {
            let cancel = noshape_model::regen::RegenCancel::default();
            let opts = RegenOptions { cancel: Some(cancel.clone()), ..opts.clone() };
            let start = std::time::Instant::now();
            let (latency, cancelled) = std::thread::scope(|s| {
                let h = s.spawn(|| {
                    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
                    (std::time::Instant::now(), r.cancelled)
                });
                std::thread::sleep(std::time::Duration::from_secs_f64(t));
                let aborted_at = std::time::Instant::now();
                cancel.abort();
                // (NOSHAPE_CANCEL_STACKS=<ms>: every thread's stack while the run still goes that long after the abort.)
                if let Some(ms) = std::env::var("NOSHAPE_CANCEL_STACKS").ok().and_then(|v| v.parse::<u64>().ok()) {
                    for _ in 0..3 {
                        std::thread::sleep(std::time::Duration::from_millis(ms));
                        if h.is_finished() {
                            break;
                        }
                        eprintln!("--- {:.0} ms after the abort at {t} s:", aborted_at.elapsed().as_secs_f64() * 1e3);
                        dump_stacks();
                    }
                }
                let (done, cancelled) = h.join().unwrap();
                (done.saturating_duration_since(aborted_at), cancelled)
            });
            let ms = latency.as_secs_f64() * 1e3;
            if cancelled {
                worst = worst.max(ms);
            }
            println!("DISP {n}² cancel at {t:.2} s of {whole:.2}: stopped {ms:.0} ms later (cancelled {cancelled}, total {:.2} s)", start.elapsed().as_secs_f64());
        }
        println!("DISP {n}² regeneration: worst {worst:.0} ms");
        // The display mesh alone (the part made once).
        let (r, _) = displacement_map(&noise_csv(n), "side", true);
        let Some(b) = r.context.bodies.first().map(|b| b.shape.clone()).filter(|_| r.context.bodies.len() == 1 && n * n <= 500_000) else { continue };
        for preview in [true, false] {
            let (lin, ang) = noshape_model::regen::display_deflection(&b, 1.0, preview);
            for after in [20u64, 50, 100] {
                let flag = std::sync::atomic::AtomicBool::new(false);
                let copy = b.transformed(&noshape_kernel::Transform::Translate(glam::DVec3::ZERO)).unwrap();
                let (latency, ok) = std::thread::scope(|s| {
                    let h = s.spawn(|| {
                        let m = noshape_kernel::with_cancel(&flag, || noshape_kernel::tessellate(&copy, lin, ang, true));
                        (std::time::Instant::now(), m.is_ok())
                    });
                    std::thread::sleep(std::time::Duration::from_millis(after));
                    let aborted_at = std::time::Instant::now();
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                    let (done, ok) = h.join().unwrap();
                    (done.saturating_duration_since(aborted_at), ok)
                });
                println!("DISP {n}² {} mesh cancel at {after} ms: stopped {:.0} ms later (finished {ok})", if preview { "preview" } else { "fine" }, latency.as_secs_f64() * 1e3);
            }
        }
    }
}

/// The user's case: the 512 × 512 leather image (NOSHAPE_DISP_CSV=<file>) on the side and the top, Replace face off and
/// on, timed.
#[test]
#[ignore = "T2: probe; needs the user's CSV (NOSHAPE_DISP_CSV)"]
fn displacement_map_probe() {
    let Ok(path) = std::env::var("NOSHAPE_DISP_CSV") else { return };
    let csv = std::fs::read_to_string(path).expect("the CSV");
    // NOSHAPE_DISP_ONLY=side:false,top:false: those cases; NOSHAPE_DISP_PROFILE=1: their FeatureScript lines timed.
    let only = std::env::var("NOSHAPE_DISP_ONLY").ok();
    let profile = std::env::var_os("NOSHAPE_DISP_PROFILE").is_some();
    custom::run::set_profiling(profile);
    for face in ["side", "top"] {
        for replace in [false, true] {
            if only.as_ref().is_some_and(|o| !o.split(',').any(|c| c == format!("{face}:{replace}"))) {
                continue;
            }
            let (r, secs) = displacement_map(&csv, face, replace);
            // (NOSHAPE_DISP_DUMP=<file.brep>: the part, for kernel probes.)
            if let (Ok(out), Some(b)) = (std::env::var("NOSHAPE_DISP_DUMP"), r.context.bodies.first()) {
                noshape_kernel::write_brep(&b.shape, std::path::Path::new(&out)).unwrap();
            }
            let feature = r.display.features.last().expect("the feature");
            println!("DISP feature {:.2} s", feature.time_ms / 1000.0);
            if profile {
                let mut lines: Vec<_> = custom::run::outputs().values().flat_map(|o| o.line_times.clone()).collect();
                lines.sort_by_key(|l| std::cmp::Reverse(l.2));
                for (m, l, t) in lines.iter().take(40) {
                    println!("DISP line {t:>10.2?} {m}:{l}");
                }
            }
            let status: Vec<String> = r.display.features.iter().map(|s| format!("{:?} {:?}", s.status, s.message)).collect();
            let notices: Vec<String> = custom::run::outputs().values().flat_map(|o| o.notices.iter().map(|n| format!("{} {}: {}", n.module, n.pos, n.message))).collect();
            let kinds: Vec<_> = r.context.bodies.iter().map(|b| (b.kind, b.shape.volume().unwrap_or(0.0).abs() * 1e9, b.shape.faces().len(), b.shape.bounding_box(true).ok().map(|x| (x.min * 1e3, x.max * 1e3)))).collect();
            println!("DISP {face} replace={replace}: {secs:.2} s, bodies {kinds:?}, {status:?} {notices:?}");
        }
    }
}

/// The user's own Onshape feature (Y Threads) on a Ø10 x 20 mm cylinder.
#[test]
fn real_onshape_feature_y_threads() {
    let Ok(src) = std::fs::read_to_string("/root/onshape-featurescripts/y-threads.fs") else { return };
    let cylinder = studio(
        r#"
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * meter, "topCenter" : vector(0, 0, 20) * millimeter, "radius" : 5 * millimeter });
    });
"#,
    );
    let mut doc = Document::new();
    let threads = doc.add_tab("Y Threads", TabContent::FeatureStudio(FeatureStudio::new(&src)));
    let cyl = doc.add_tab("Cylinder", TabContent::FeatureStudio(FeatureStudio::new(&cylinder)));
    let scripts = DocumentScripts::from_document(&doc);
    for (_, name, c) in scripts.studios() {
        assert!(!c.has_errors(), "{name}: {:?}", c.diagnostics);
    }
    let units = UnitPrefs::default();
    let opts = RegenOptions { custom_features: Some(scripts.clone()), ..Default::default() };
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&custom::type_id(cyl, "testCylinder"), &units).unwrap());
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert_ok(&r);
    let b = &r.context.bodies[0];
    let side = (0..b.faces.len())
        .find(|&i| matches!(b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. }))
        .expect("cylindrical face");
    let mut f = ps.new_feature(&custom::type_id(threads, "yThreads"), &units).unwrap();
    f.params.set("faces", ParamValue::Query(vec![Reference::Face((*b.faces[side]).clone())]));
    ps.features.push(f);
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1, "threads cut into the shaft");
    let v = total_volume(&r);
    let plain = PI * 0.005f64.powi(2) * 0.02;
    // Default custom profile: pitch 1 mm, 45°, root/tip 0.2: depth 0.3 mm.
    let core = PI * 0.0047f64.powi(2) * 0.02;
    assert!(v < plain && v > core, "threaded volume {v} (plain {plain}, core {core})");
}

/// The live "FS probe" (onshape-research/live/dom/fs-probe-output.txt,
/// behaviours.md "FS probe (fs part 2)"): printed output, notices with
/// positions, the part's volume and the dialog's defaults.
#[test]
fn fs_probe_matches_onshape() {
    let fx = Fixture::new(include_str!("../../featurescript/src/fsprobe.fs.txt"));
    let t = noshape_model::features::get(&fx.ty("fsProbe")).expect("FS probe is registered");
    assert_eq!(t.name, "FS probe");
    let mut v = noshape_model::params::ParamValues::default();
    noshape_model::params::fill_defaults(&t.params, &mut v, &fx.units);
    let vis = |v: &noshape_model::params::ParamValues| t.params.iter().filter(|p| p.is_visible(v)).map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(vis(&v), ["size", "corner", "count"]);
    v.set("corner", ParamValue::Enum("ROUNDED".into()));
    assert_eq!(vis(&v), ["size", "corner", "radius", "count"]);

    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("fsProbe"), &fx.units).unwrap();
    assert_eq!(f.name, "FS probe 1");
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    assert!((total_volume(&r) - 8000e-9).abs() < 1e-12, "volume {}", total_volume(&r));

    let out = custom::run::output_of(fid).expect("probe output");
    let lines: Vec<&str> = out.output.lines().collect();
    let want = [
        "0.050800000000000005 meter",
        "0.3333333333333333",
        "0.050800000000000005 meter",
        "[ 1 , a , true ]",
        "{ k : 1.5 meter }",
        "ValueWithUnits : { \"unit\" : UnitSpec : { \"meter\" : 1 } , \"value\" : 2 }",
        "normal (0, -1, 0) origin (0 meter, 0 meter, 0 meter) x (1, 0, 0)",
        "normal (-1, 0, 0) origin (0 meter, 0.01 meter, 0.01 meter) x (0, -1, 0)",
        "12",
    ];
    assert_eq!(&lines[..want.len()], &want, "println output:\n{}", out.output);
    let q = lines[want.len()];
    assert!(q.starts_with("[ { queryType : TRANSIENT , transientId : ") && q.ends_with(" } ]"), "{q}");
    assert_eq!(&lines[want.len() + 1..], &["Execution error"; 5]);

    let notices: Vec<String> = out.notices.iter().map(|n| format!("{} {}:{} {}", n.module.rsplit('/').next().unwrap_or_default(), n.pos.line, n.pos.col, n.message)).collect();
    let tab = format!("tab:{}", fx.fs);
    let want = [
        format!("{tab} 36:15 Attempt to dereference non-container undefined"),
        format!("{tab} 37:36 Array index 3 out of bounds."),
        format!("{tab} 38:23 Can not add ValueWithUnits (map) and number."),
        "math.fs 97:12 @sqrt: Invalid number (NaN)".to_string(),
        format!("{tab} 40:15 Function undefinedFunctionCall with 0 argument(s) not found"),
    ];
    assert_eq!(notices, want);
    // The stack of the first notice: the feature lambda, then defineFeature's call.
    let n = &out.notices[0];
    assert_eq!(n.trace.last().map(|f| (&*f.function, f.module.as_ref(), f.pos.line, f.pos.col)), Some(("const fsProbe", "onshape/std/feature.fs", 61, 17)));
    assert_eq!(out.feature_name, "FS probe 1");
}

/// The live "FS errors" probe (onshape-research/live/dom/fs-errors3.txt):
/// runtime error texts and positions, printed values.
#[test]
fn fs_errors_match_onshape() {
    let fx = Fixture::new(include_str!("../../featurescript/src/fserrors3.fs.txt"));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("fsErrors"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let _ = fx.regen(&mut reg, &ps);
    let out = custom::run::output_of(fid).expect("output");
    let tab = format!("tab:{}", fx.fs);
    let mut got: Vec<String> = out
        .notices
        .iter()
        .map(|n| {
            let m = if *n.module == *tab { String::new() } else { format!("{} ", n.module.rsplit('/').next().unwrap_or_default()) };
            format!("{m}{}:{} {}", n.pos.line, n.pos.col, n.message)
        })
        .collect();
    got.sort_by_key(|s| (s.chars().next().is_some_and(|c| c.is_alphabetic()), s.split([' ', ':']).find_map(|t| t.parse::<u32>().ok()).unwrap_or(0)));
    let want = [
        "7:36 Precondition of guarded failed (x > 0)",
        "8:36 Return value should be number, was string",
        "9:24 Precondition or predicate statement must evaluate to boolean, value is number",
        "10:30 Maximum call stack depth exceeded.",
        "19:23 Array index -1 out of bounds.",
        "20:23 Array index is not an integer.",
        "21:23 Array index must be number, value is string",
        "22:23 Can not add array and number.",
        "23:23 Can not subtract number and string.",
        "24:23 Can not multiply number and string.",
        "25:23 Can not divide number and array.",
        "26:23 Can not compare string and number.",
        "27:23 Operand for '-' was not a number.",
        "28:23 Operand for '!' was not a boolean.",
        "29:15 If statement condition must be boolean, value is number",
        "30:15 Value assigned to variable should be number, was string",
        "31:23 Call typed(number) does not match typed(string)",
        "32:15 Function two with 1 argument(s) not found",
        "33:44 Called value must be function, value is undefined",
        "34:15 Iterator loop requires map or array, value is number",
        "35:23 Attempt to dereference non-container \"abc\"",
        "36:36 Attempt to dereference non-container 5",
        "37:15 throw custom",
        "38:15 throw my message",
        "39:15 throw { \"a\" : 1 }",
        "40:23 Type error: value \"FOO\" cannot be enum Shade",
        "41:23 Type error: value 1 cannot be enum Shade",
        "46:37 Box-style access requires box, value is number",
        "48:23 Invalid number (NaN)",
        "52:23 Can not compare map and map.",
        "73:82 Type error: value 1 cannot be enum Shade",
        "units.fs 558:5 Precondition of operator< failed (ValueWithUnits compared to nonzero number)",
        "debug.fs 563:5 @printTimer: Unknown timer: \"nope\"",
        "units.fs 577:14 Precondition of operator+ failed (lhs.unit == rhs.unit)",
        "units.fs 888:12 @acos: Invalid number (NaN)",
        "evaluate.fs 1153:12 @evPlane: CANNOT_RESOLVE_ENTITIES",
    ];
    let missing: Vec<&&str> = want.iter().filter(|w| !got.iter().any(|g| g == *w)).collect();
    let extra: Vec<&String> = got.iter().filter(|g| !want.contains(&g.as_str())).collect();
    assert!(missing.is_empty() && extra.is_empty(), "missing: {missing:#?}\nunexpected: {extra:#?}");
    assert_eq!(got, want, "order");

    let lines: Vec<&str> = out.output.lines().collect();
    let mut want: Vec<&str> = vec!["Execution error"; 18];
    want.extend(["custom", "{ customMessage : my message , message : CUSTOM_ERROR }", "{ a : 1 }"]);
    want.extend(["Execution error"; 7]);
    want.push("inf");
    want.extend(["Execution error"; 5]);
    want.extend(["{ undefined : 1 }", "{ faultyParameters : [ face ] , message : CANNOT_RESOLVE_ENTITIES }"]);
    assert_eq!(&lines[..want.len()], &want[..], "printed:\n{}", out.output);
    let rest = &lines[want.len()..];
    assert!(rest[0].starts_with("Timer \"t1\": ") && rest[0].ends_with(" ms"), "{}", rest[0]);
    let want_rest = [
        "Execution error",
        "1e+21",
        "1e-7",
        "1.23456789123e+8",
        "-0",
        "0.3333333333333333 meter",
        "2 meter^2",
        "0.05235987755982989 radian",
        "(0.025400000000000002 meter, 0.050800000000000005 meter, 0.0762 meter)",
        "RED",
        "undefined",
    ];
    assert_eq!(&rest[1..12], &want_rest[..], "printed:\n{}", out.output);
    // Then Box: n, <function n>, the feature id, Context : BuiltIn: n (object numbers differ), and the array.
    assert!(rest[12].starts_with("Box: ") && rest[13].starts_with("<function ") && rest[15].starts_with("Context : BuiltIn: "), "{rest:?}");
    assert_eq!(rest[16], "[ a , [ b ] , { c : d } ]");
}

/// Standard library features (extrude, fillet, patterns, ...) called from a
/// custom feature (tests/fs/std_harness.fs prints one line per feature).
#[test]
fn std_features_run_in_custom_features() {
    let fx = Fixture::new(include_str!("fs/std_harness.fs"));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("stdHarness"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    let out = custom::run::output_of(fid).expect("output");
    let notices: Vec<String> = out.notices.iter().map(|n| format!("{} {}: {}", n.module, n.pos, n.message)).collect();
    eprintln!("{}\n{}\nstatus {:?}", out.output, notices.join("\n"), r.display.features.first().map(|s| (&s.status, &s.message)));
    let bad: Vec<&str> = out.output.lines().filter(|l| !l.ends_with(" ok") && !l.starts_with("parts ")).collect();
    assert!(bad.is_empty(), "{}", out.output);
}

/// Dialogs generated from the standard library's own feature preconditions
/// against the built-in feature schemas (which follow Onshape's dialogs).
#[test]
fn std_feature_dialogs_match_builtin_schemas() {
    use noshape_model::params::{Hints, ParamKind, ParamSpec, ParamValues, fill_defaults};
    let units = UnitPrefs::default();
    fn kind(p: &ParamSpec) -> String {
        match &p.kind {
            ParamKind::Bool { default } => format!("bool={default}"),
            ParamKind::Enum { options, default } => format!("enum{:?}={default}", options),
            ParamKind::Num(n) => format!("{:?} {}..{} ={}", n.kind, n.min, n.max, n.default_metric),
            ParamKind::Text { default } => format!("text={default:?}"),
            ParamKind::Query { max_picks, .. } => format!("query max {max_picks:?}"),
            ParamKind::Array { item, .. } => format!("array[{}]", item.iter().map(|i| format!("{}:{}", i.id, kind(i))).collect::<Vec<_>>().join(", ")),
            ParamKind::Lookup { table } => format!("lookup {table}"),
            ParamKind::Sketch => "sketch".into(),
            ParamKind::Reference { kind } => format!("reference {kind:?}"),
        }
    }
    let describe = |t: &noshape_model::features::FeatureType| {
        let mut v = ParamValues::default();
        fill_defaults(&t.params, &mut v, &units);
        let shown: Vec<String> = t.params.iter().filter(|p| p.is_visible(&v) && !p.hints.has(Hints::ALWAYS_HIDDEN)).map(|p| format!("{}:{}", p.id, p.label)).collect();
        let all: Vec<String> = t.params.iter().filter(|p| !p.hints.has(Hints::ALWAYS_HIDDEN)).map(|p| format!("{} {}", p.id, kind(p))).collect();
        (shown, all)
    };
    let mut report = String::new();
    let (mut same, mut total) = (0, 0);
    let mut identical: Vec<&str> = Vec::new();
    for (file, src) in noshape_featurescript::STD_SOURCES {
        for line in src.lines() {
            let Some(name) = line.strip_prefix("export const ").and_then(|l| l.split_once(" = defineFeature")).map(|(n, _)| n) else { continue };
            let Some(builtin) = noshape_model::features::get(name) else { continue };
            total += 1;
            let mut doc = Document::new();
            let tab = doc.add_tab(file, TabContent::FeatureStudio(FeatureStudio::new(src)));
            let compiled = custom::compile(tab, src);
            let Some(def) = compiled.feature(name) else {
                report.push_str(&format!("{file} {name}: not generated ({:?})\n", compiled.diagnostics.iter().take(2).map(|d| d.to_string()).collect::<Vec<_>>()));
                continue;
            };
            let (fs_shown, fs_all) = describe(def.feature_type);
            let (b_shown, b_all) = describe(builtin);
            if fs_shown == b_shown && fs_all == b_all {
                same += 1;
                identical.push(name);
                continue;
            }
            report.push_str(&format!("== {name} ({file})\n"));
            if fs_shown != b_shown {
                report.push_str(&format!("  shown fs:      {fs_shown:?}\n  shown builtin: {b_shown:?}\n"));
            }
            let id_of = |s: &String| s.split(' ').next().unwrap_or_default().to_string();
            for x in &fs_all {
                match b_all.iter().find(|y| id_of(y) == id_of(x)) {
                    None => report.push_str(&format!("  only fs:      {x}\n")),
                    Some(y) if y != x => report.push_str(&format!("  fs:      {x}\n  builtin: {y}\n")),
                    _ => {}
                }
            }
            for y in b_all.iter().filter(|y| !fs_all.iter().any(|x| id_of(x) == id_of(y))) {
                report.push_str(&format!("  only builtin: {y}\n"));
            }
            let order = |v: &[String], other: &[String]| v.iter().map(id_of).filter(|i| other.iter().any(|o| id_of(o) == *i)).collect::<Vec<_>>();
            if order(&fs_all, &b_all) != order(&b_all, &fs_all) {
                report.push_str("  (order differs)\n");
            }
        }
    }
    eprintln!("{same} of {total} identical: {identical:?}\n{report}");
    // The others differ where the built-in schema deviates from the std
    // (labels, enum ids, bounds) or use lookup tables / reference types.
    let expected = EXPECTED_IDENTICAL_DIALOGS;
    let lost: Vec<&&str> = expected.iter().filter(|n| !identical.contains(n)).collect();
    assert!(lost.is_empty(), "dialogs no longer identical: {lost:?}\n{report}");
}

/// Labelled selects (`UIHint.SHOW_LABEL`) as the std FeatureScript declares
/// them: a built-in dialog shows the label where Onshape does (qa5: Fill's
/// Continuity, Boundary surface's Boundary condition, Bend alignment, Jog's
/// Bounding type and Jog offset anchor were bare selects).
#[test]
fn std_show_label_hints_match_builtin() {
    use noshape_model::params::{Hints, ParamKind, ParamSpec};
    fn labelled(specs: &[ParamSpec], prefix: &str, out: &mut Vec<String>) {
        for p in specs {
            if p.hints.has(Hints::SHOW_LABEL) && !p.hints.has(Hints::ALWAYS_HIDDEN) {
                out.push(format!("{prefix}{}", p.id));
            }
            if let ParamKind::Array { item, .. } = &p.kind {
                labelled(item, &format!("{prefix}{}.", p.id), out);
            }
        }
    }
    let mut report = String::new();
    for (file, src) in noshape_featurescript::STD_SOURCES {
        for line in src.lines() {
            let Some(name) = line.strip_prefix("export const ").and_then(|l| l.split_once(" = defineFeature")).map(|(n, _)| n) else { continue };
            let Some(builtin) = noshape_model::features::get(name) else { continue };
            let mut doc = Document::new();
            let tab = doc.add_tab(file, TabContent::FeatureStudio(FeatureStudio::new(src)));
            let compiled = custom::compile(tab, src);
            let Some(def) = compiled.feature(name) else { continue };
            let (mut fs, mut b) = (Vec::new(), Vec::new());
            labelled(&def.feature_type.params, "", &mut fs);
            labelled(&builtin.params, "", &mut b);
            // Only parameters both dialogs have (ids the built-in renamed or
            // dropped are std_feature_dialogs_match_builtin_schemas's business).
            let mut all_fs = Vec::new();
            let mut all_b = Vec::new();
            fn ids(specs: &[ParamSpec], prefix: &str, out: &mut Vec<String>) {
                for p in specs {
                    out.push(format!("{prefix}{}", p.id));
                    if let ParamKind::Array { item, .. } = &p.kind {
                        ids(item, &format!("{prefix}{}.", p.id), out);
                    }
                }
            }
            ids(&def.feature_type.params, "", &mut all_fs);
            ids(&builtin.params, "", &mut all_b);
            let missing: Vec<&String> = fs.iter().filter(|i| all_b.contains(i) && !b.contains(i)).collect();
            let extra: Vec<&String> = b.iter().filter(|i| all_fs.contains(i) && !fs.contains(i)).collect();
            if !missing.is_empty() || !extra.is_empty() {
                report.push_str(&format!("{name}: label missing {missing:?}, label extra {extra:?}\n"));
            }
        }
    }
    assert!(report.is_empty(), "SHOW_LABEL differs from the std:\n{report}");
}

/// Edge selection fields take sketch curves exactly where the std
/// FeatureScript's "Filter" allows them, and model edges exactly where it
/// does (qa5 SEL1: Fillet and Chamfer took a sketch line though fillet.fs and
/// chamfer.fs say `SketchObject.NO`). Every feature, every query parameter.
#[test]
fn std_edge_filters_match_builtin() {
    use noshape_model::params::{Hints, ParamKind, ParamSpec, QueryFilter};
    const MODEL_EDGES: u32 = QueryFilter::EDGE.0 | QueryFilter::SOLID_EDGE.0 | QueryFilter::LINEAR_EDGE.0 | QueryFilter::CIRCULAR_EDGE.0;
    fn filters(specs: &[ParamSpec], prefix: &str, out: &mut Vec<(String, QueryFilter)>) {
        for p in specs {
            match &p.kind {
                // Hidden fields (set by editing logic) are never picked into.
                ParamKind::Query { .. } if p.hints.has(Hints::ALWAYS_HIDDEN) => {}
                ParamKind::Query { filter, .. } => out.push((format!("{prefix}{}", p.id), *filter)),
                ParamKind::Array { item, .. } => filters(item, &format!("{prefix}{}.", p.id), out),
                _ => {}
            }
        }
    }
    let mut report = String::new();
    for (file, src) in noshape_featurescript::STD_SOURCES {
        for line in src.lines() {
            let Some(name) = line.strip_prefix("export const ").and_then(|l| l.split_once(" = defineFeature")).map(|(n, _)| n) else { continue };
            let Some(builtin) = noshape_model::features::get(name) else { continue };
            let mut doc = Document::new();
            let tab = doc.add_tab(file, TabContent::FeatureStudio(FeatureStudio::new(src)));
            let compiled = custom::compile(tab, src);
            let Some(def) = compiled.feature(name) else { continue };
            let (mut fs, mut b) = (Vec::new(), Vec::new());
            filters(&def.feature_type.params, "", &mut fs);
            filters(&builtin.params, "", &mut b);
            for (id, std_f) in &fs {
                let Some((_, ours)) = b.iter().find(|(i, _)| i == id) else { continue };
                let edges = |f: &QueryFilter| (f.0 & MODEL_EDGES != 0, f.0 & QueryFilter::SKETCH_EDGE.0 != 0);
                let (s, o) = (edges(std_f), edges(ours));
                if (s.0 || s.1 || o.0 || o.1) && s != o {
                    report.push_str(&format!("{name}.{id}: std (model edges, sketch curves) {s:?}, ours {o:?}\n"));
                }
            }
        }
    }
    assert!(report.is_empty(), "edge filters differ from the std:\n{report}");
}

/// A custom feature defined with std's `defineSheetMetalFeature` (community sheet metal features: the Corner
/// Overcut of cf-sheet-metal-overcut-dogbone) has its precondition's fields, as one with `defineFeature`.
#[test]
fn a_sheet_metal_custom_feature_has_its_fields() {
    let src = r#"FeatureScript 2241;
import(path : "onshape/std/geometry.fs", version : "2241.0");
import(path : "onshape/std/sheetMetalUtils.fs", version : "2241.0");
annotation { "Feature Type Name" : "Corner Overcut" }
export const cornerOvercut = defineSheetMetalFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Edges to overcut", "Filter" : EntityType.EDGE }
        definition.edges is Query;
        annotation { "Name" : "Diameter" }
        isLength(definition.diameter, LENGTH_BOUNDS);
    }
    {
    }, {});
"#;
    let compiled = custom::compile(TabId(1), src);
    let def = compiled.feature("cornerOvercut").unwrap_or_else(|| panic!("{:?}", compiled.diagnostics));
    let ids: Vec<&str> = def.feature_type.params.iter().map(|p| p.id).collect();
    assert!(ids.contains(&"edges") && ids.contains(&"diameter"), "{ids:?}");
}

/// A custom feature's compound edge filters take the part's edges, not only sketch curves (LP-DIRECTION-PICK:
/// `EntityType.EDGE && QueryFilterCompound.ALLOWS_AXIS` and `EntityType.EDGE && GeometryType.LINE` picked nothing
/// on a part, because EDGE's bits and the other side's met only in SKETCH_EDGE).
#[test]
fn compound_edge_filters_take_model_edges() {
    use noshape_model::params::{ParamKind, QueryFilter};
    let field = |filter: &str| {
        let src = studio(&format!(
            r#"
annotation {{ "Feature Type Name" : "Picks" }}
export const picks = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {{
        annotation {{ "Name" : "Edges", "Filter" : {filter}, "MaxNumberOfPicks" : 2 }}
        definition.edges is Query;
    }}
    {{
    }});
"#
        ));
        let compiled = custom::compile(TabId(1), &src);
        let def = compiled.feature("picks").unwrap_or_else(|| panic!("{filter}: {:?}", compiled.diagnostics));
        match def.feature_type.params.iter().find(|p| p.id == "edges").map(|p| &p.kind) {
            Some(ParamKind::Query { filter, .. }) => *filter,
            other => panic!("{filter}: no query field ({:?})", other.is_some()),
        }
    };
    let axis = field("EntityType.EDGE && QueryFilterCompound.ALLOWS_AXIS");
    assert!(axis.intersects(QueryFilter::LINEAR_EDGE) && axis.intersects(QueryFilter::CIRCULAR_EDGE) && axis.intersects(QueryFilter::SKETCH_EDGE), "{axis:?}");
    let line = field("EntityType.EDGE && GeometryType.LINE");
    assert!(line.intersects(QueryFilter::LINEAR_EDGE) && line.intersects(QueryFilter::SKETCH_EDGE), "{line:?}");
    assert!(!line.intersects(QueryFilter(QueryFilter::CIRCULAR_EDGE.0 | QueryFilter::EDGE.0)), "a LINE field takes no curved edge: {line:?}");
    let circle = field("EntityType.EDGE && GeometryType.CIRCLE");
    assert!(circle.intersects(QueryFilter::CIRCULAR_EDGE) && !circle.intersects(QueryFilter::LINEAR_EDGE), "{circle:?}");
    // Unchanged: a plain edge field, and edges of solids.
    assert_eq!(field("EntityType.EDGE"), QueryFilter::ANY_EDGE);
    let solid = field("EntityType.EDGE && BodyType.SOLID");
    assert!(solid.intersects(QueryFilter::EDGE) && !solid.intersects(QueryFilter::SKETCH_EDGE), "{solid:?}");
}

/// Standard library features whose generated dialog equals the built-in one.
const EXPECTED_IDENTICAL_DIALOGS: &[&str] = &[
    "bodyDraft", "booleanBodies", "boundarySurface", "chamfer", "circularPattern", "compositeCurve", "compositePart", "constrainedSurface", "cPlane", "cPoint", "curvePattern",
    "cutlist", "deleteBodies", "deleteFace", "draft", "enclose", "endcap", "extendSurface", "faceBlend", "intersectionCurve", "fill", "fitSpline", "frameTrim", "gusset", "isocline",
    "linearPattern", "mateConnector", "mirror", "modifyFillet", "trimCurve", "moveFace", "nameEntity", "offsetSurface", "cube", "projectCurves", "replaceFace", "revolve", "rib",
    "shell", "splitPart", "sweep", "thicken", "copyPart",
    // wrap: the built-in dialog has wrap.fs's collapsed "Position" group
    // (live L21); the FS compiler doesn't build that group header yet.
];

/// A "Lookup Table" parameter: the dialog's levels come from the table and
/// the feature gets a LookupTablePath ({ level : key }).
#[test]
fn lookup_table_parameters() {
    let src = studio(
        r##"
const SIZES = {
    "name" : "standard", "displayName" : "Standard", "default" : "ISO",
    "entries" : {
        "ISO" : { "name" : "size", "displayName" : "Size", "default" : "M4", "entries" : { "M3" : { "d" : "3 mm" }, "M4" : { "d" : "4 mm" } } },
        "ANSI" : { "name" : "size", "displayName" : "Size", "default" : "#8", "entries" : { "#6" : { "d" : "0.138 in" }, "#8" : { "d" : "0.164 in" } } }
    }
};
annotation { "Feature Type Name" : "Bolt size" }
export const boltSize = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Lookup Table" : SIZES }
        definition.size is LookupTablePath;
    }
    {
        println(definition.size);
        println(lookupTableGetValue(getLookupTable(SIZES, definition.size).d));
    });
"##,
    );
    let fx = Fixture::new(&src);
    let t = noshape_model::features::get(&fx.ty("boltSize")).unwrap();
    let noshape_model::params::ParamKind::Lookup { table } = &t.params[0].kind else { panic!("{:?}", t.params[0].id) };
    use noshape_model::features::hole_tables as ht;
    assert_eq!(ht::table_level_name(table, &[]), Some("Standard"));
    // Source order, as Onshape's dropdowns (live L58), not the map's sorted keys.
    assert_eq!(ht::table_levels(table, &[]).iter().map(|o| o.0.as_str()).collect::<Vec<_>>(), ["ISO", "ANSI"]);
    assert_eq!(ht::complete_path(table, &[]), ["ISO", "M4"]);
    assert_eq!(ht::complete_path(table, &["ANSI".to_string()]), ["ANSI", "#8"]);

    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("boltSize"), &fx.units).unwrap();
    f.params.set("size", ParamValue::Lookup(vec!["ANSI".into(), "#6".into()]));
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    assert_ok(&fx.regen(&mut reg, &ps));
    let out = custom::run::output_of(fid).unwrap().output;
    assert_eq!(out, "{ size : #6 , standard : ANSI }\n0.0035052000000000004 meter\n", "{out}");
}

/// Operations and evaluations called directly from a custom feature
/// (tests/fs/ops_harness.fs checks values and prints one line per check).
#[test]
pub(crate) fn ops_and_evaluations_run_in_custom_features() {
    let fx = Fixture::new(include_str!("fs/ops_harness.fs"));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("opsHarness"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let _ = fx.regen(&mut reg, &ps);
    let out = custom::run::output_of(fid).expect("output");
    let notices: Vec<String> = out.notices.iter().map(|n| format!("{} {}: {}", n.module, n.pos, n.message)).collect();
    let bad: Vec<&str> = out.output.lines().filter(|l| !l.ends_with(" ok") && *l != "done").collect();
    assert!(bad.is_empty() && out.output.ends_with("done\n"), "{}\n{}", out.output, notices.join("\n"));
}

/// The same harness on 4 threads at once (NOSHAPE_TEST_THREADS), twice each:
/// every run passes and prints the same lines (lead 10-30: a duplicated
/// evOffsetDetection group, a wire 1.2 m off in opEditCurve's check; two
/// operations' bodies had one id when their markers' 20 bits collided).
#[test]
fn ops_and_evaluations_are_the_same_on_many_threads() {
    let run = || {
        let fx = Fixture::new(include_str!("fs/ops_harness.fs"));
        let mut ps = PartStudio::new();
        let f = ps.new_feature(&fx.ty("opsHarness"), &fx.units).unwrap();
        let fid = f.id;
        ps.features.push(f);
        let mut reg = Regenerator::new();
        let _ = fx.regen(&mut reg, &ps);
        custom::run::output_of(fid).expect("output").output
    };
    let outs: Vec<String> = std::thread::scope(|s| {
        let n: usize = std::env::var("NOSHAPE_TEST_THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
        let hs: Vec<_> = (0..n).map(|_| s.spawn(|| (0..2).map(|_| run()).collect::<Vec<_>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    for o in &outs {
        let bad: Vec<&str> = o.lines().filter(|l| !l.ends_with(" ok") && *l != "done").collect();
        assert!(bad.is_empty() && o.ends_with("done\n"), "{o}");
        assert_eq!(o, &outs[0]);
    }
}

/// std helix() around a circular edge, Turns and Pitch (a user's knurl
/// script: surfaceGeometry.fs calls `@alignCanonically(context, { "plane" :
/// plane })`, which the native read as a plane and every Circle helix threw).
#[test]
fn std_helix_from_a_circle_edge() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Helix probe" }
export const helixProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "cyl", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 30) * millimeter, "radius" : 10 * millimeter });
        const circle = qNthElement(qGeometry(qCreatedBy(id + "cyl", EntityType.EDGE), GeometryType.CIRCLE), 0);
        const common = { "initEntities" : qNothing(), "axisType" : AxisType.CIRCLE, "edge" : circle, "oppositeDirection" : false,
                         "startType" : StartType.START_ANGLE, "startAngle" : 0 * degree, "endType" : EndType.HEIGHT,
                         "height" : 20 * millimeter, "handedness" : Direction.CW };
        helix(context, id + "turns", mergeMaps(common, { "pathType" : PathType.TURNS, "revolutions" : 4 }));
        helix(context, id + "pitch", mergeMaps(common, { "pathType" : PathType.PITCH, "helicalPitch" : 5 * millimeter }));
        // Four turns of radius 10 mm over 20 mm either way.
        const expected = 4 * sqrt((2 * PI * 10 * millimeter) ^ 2 + (5 * millimeter) ^ 2);
        for (var name in ["turns", "pitch"])
        {
            const edges = qCreatedBy(id + name, EntityType.EDGE);
            const length = evLength(context, { "entities" : edges });
            println(name ~ " " ~ size(evaluateQuery(context, edges)) ~ " " ~ toString(length));
            if (abs(length - expected) > 1e-3 * millimeter)
                throw regenError(name ~ ": helix length " ~ toString(length) ~ ", expected " ~ toString(expected));
        }
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("helixProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
}

/// A Feature Studio pinned to an older standard library gets that library
/// (a user's knurling script: `FeatureScript 1963;` and helix() with std
/// 1963's exported HelixType, private in 3095).
#[test]
fn std_1963_pinned_helix_types() {
    let body = r#"
annotation { "Feature Type Name" : "Pinned helix" }
export const pinnedHelix = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "cyl", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 30) * millimeter, "radius" : 10 * millimeter });
        const circle = qNthElement(qGeometry(qCreatedBy(id + "cyl", EntityType.EDGE), GeometryType.CIRCLE), 0);
        const common = { "initEntities" : qNothing(), "edge" : circle, "oppositeDirection" : false, "handedness" : Direction.CW,
                         "startAngle" : 0 * degree, "height" : 20 * millimeter };
        helix(context, id + "pitch", mergeMaps(common, { "helixType" : HelixType.HEIGHT_PITCH, "helicalPitch" : 5 * millimeter }));
        helix(context, id + "turns", mergeMaps(common, { "helixType" : HelixType.HEIGHT_TURNS, "revolutions" : 4 }));
        const expected = 4 * sqrt((2 * PI * 10 * millimeter) ^ 2 + (5 * millimeter) ^ 2);
        for (var name in ["pitch", "turns"])
        {
            const length = evLength(context, { "entities" : qCreatedBy(id + name, EntityType.EDGE) });
            if (abs(length - expected) > 1e-3 * millimeter)
                throw regenError(name ~ ": helix length " ~ toString(length) ~ ", expected " ~ toString(expected));
        }
    });
"#;
    let pinned = |v: u32| format!("FeatureScript {v};\nimport(path : \"onshape/std/geometry.fs\", version : \"{v}.0\");\n{body}");
    let fx = Fixture::new(&pinned(1963));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("pinnedHelix"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    // As in Onshape, std 3095 does not export HelixType.
    let compiled = custom::compile(fx.fs, &pinned(3095));
    assert!(compiled.diagnostics.iter().any(|d| d.message.contains("HelixType")), "{:?}", compiled.diagnostics);
}

/// evRaycast's hit is one entity, `qTransient(id)` (std's RaycastResult); a std before 2473 gets the bare id and wraps
/// it itself (1431's evaluate.fs: `qTransient(data[i].entity)`: cf-t-slot-joint's T-Slot Joints raised "Call
/// qTransient(map) does not match qTransient(string)").
#[test]
fn a_raycast_hit_is_one_transient_entity_on_old_and_new_std() {
    let body = r#"
annotation { "Feature Type Name" : "Ray probe" }
export const rayProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(10, 10, 5) * millimeter });
        const hits = evRaycast(context, { "entities" : qCreatedBy(id + "box", EntityType.FACE),
                                          "ray" : line(vector(5, 5, 20) * millimeter, vector(0, 0, -1)) });
        if (size(hits) != 1)
            throw regenError("hits: " ~ size(hits));
        const faces = evaluateQuery(context, hits[0].entity);
        if (size(faces) != 1 || abs(hits[0].distance - 15 * millimeter) > 1e-9 * meter)
            throw regenError("hit: " ~ toString(hits[0]));
        if (abs(evPlane(context, { "face" : faces[0] }).origin[2] - 5 * millimeter) > 1e-9 * meter)
            throw regenError("not the top face");
    });
"#;
    for v in [1431, 3095] {
        let fx = Fixture::new(&format!("FeatureScript {v};\nimport(path : \"onshape/std/geometry.fs\", version : \"{v}.0\");\n{body}"));
        let mut ps = PartStudio::new();
        let f = ps.new_feature(&fx.ty("rayProbe"), &fx.units).unwrap();
        ps.features.push(f);
        let r = fx.regen(&mut Regenerator::new(), &ps);
        assert_ok(&r);
    }
}

/// Three host operations as std's moveFace and the community Butt Joint use them (cf-butt-joint-with-pin to the end):
/// evDistance with `extendSide0` measures to the face's whole surface, opReplaceFace honours `oppositeSense`, and a
/// subtraction's kept tools are not created by it (`qCreatedBy` of the Boolean owns only the target).
#[test]
fn distance_to_an_extended_side_replace_face_sense_and_kept_tools_as_live() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Host probe" }
export const hostProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(10, 10, 5) * millimeter });
        const top = qNthElement(qCreatedBy(id + "box", EntityType.FACE)->qParallelPlanes(vector(0, 0, 1), true), 0);
        const far = vector(20, 5, 8) * millimeter;
        const bounded = evDistance(context, { "side0" : top, "side1" : far });
        const extended = evDistance(context, { "side0" : top, "side1" : far, "extendSide0" : true });
        if (abs(extended.distance - 3 * millimeter) > 1e-9 * meter || !tolerantEquals(extended.sides[0].point, vector(20, 5, 5) * millimeter))
            throw regenError("extended: " ~ toString(extended));
        if (abs(bounded.distance - sqrt(109) * millimeter) > 1e-9 * meter)
            throw regenError("bounded: " ~ toString(bounded));

        opPlane(context, id + "plane", { "plane" : plane(vector(5, 5, 8) * millimeter, vector(0, 0, -1)), "width" : 40 * millimeter, "height" : 40 * millimeter });
        opReplaceFace(context, id + "replace", { "replaceFaces" : top, "templateFace" : qCreatedBy(id + "plane", EntityType.FACE), "oppositeSense" : true });
        if (abs(evVolume(context, { "entities" : qCreatedBy(id + "box", EntityType.BODY) }) - 800 * millimeter ^ 3) > 1e-6 * millimeter ^ 3)
            throw regenError("replaced: " ~ toString(evVolume(context, { "entities" : qCreatedBy(id + "box", EntityType.BODY) })));
        opDeleteBodies(context, id + "deletePlane", { "entities" : qCreatedBy(id + "plane", EntityType.BODY) });

        fCuboid(context, id + "tool", { "corner1" : vector(5, -5, -5) * millimeter, "corner2" : vector(15, 15, 15) * millimeter });
        opBoolean(context, id + "cut", { "tools" : qCreatedBy(id + "tool", EntityType.BODY), "targets" : qCreatedBy(id + "box", EntityType.BODY),
                                         "operationType" : BooleanOperationType.SUBTRACTION, "keepTools" : true });
        const owners = evaluateQuery(context, qOwnerBody(qCreatedBy(id + "cut", EntityType.FACE)));
        if (size(owners) != 1 || size(evaluateQuery(context, qIntersection([qUnion(owners), qCreatedBy(id + "tool", EntityType.BODY)]))) != 0)
            throw regenError("created by the cut: " ~ size(owners) ~ " bodies");
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("hostProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
}

/// An extrude up to a part it starts on, its sides flush with the part's (cf-mortise-and-tenon's tenon): its end cap is
/// the far face alone, its start cap the start face, read as a std before CapType asks (`qCapEntity(id, isStartCap)`,
/// a `startCap` boolean: std 355-1494).
#[test]
fn an_up_to_body_extrudes_caps_on_an_old_std() {
    let body = r#"
annotation { "Feature Type Name" : "Cap probe" }
export const capProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "block", { "corner1" : vector(0, -100, -25) * millimeter, "corner2" : vector(100, 100, 25) * millimeter });
        const s = newSketchOnPlane(context, id + "s", { "sketchPlane" : plane(vector(0, 0, 0) * millimeter, vector(1, 0, 0), vector(0, 1, 0)) });
        skRectangle(s, "r", { "firstCorner" : vector(-50, -25) * millimeter, "secondCorner" : vector(50, 25) * millimeter });
        skSolve(s);
        opExtrude(context, id + "tenon", { "entities" : qCreatedBy(id + "s", EntityType.FACE), "direction" : vector(1, 0, 0),
                                           "endBound" : BoundingType.UP_TO_BODY, "endBoundEntity" : qCreatedBy(id + "block", EntityType.BODY) });
        for (var start in [false, true])
        {
            const caps = evaluateQuery(context, qEntityFilter(qCapEntity(id + "tenon", start), EntityType.FACE));
            const want = start ? 0 * millimeter : 100 * millimeter;
            if (size(caps) != 1 || abs(evPlane(context, { "face" : caps[0] }).origin[0] - want) > 1e-9 * meter)
                throw regenError((start ? "start" : "end") ~ " caps: " ~ size(caps));
        }
    });
"#;
    let fx = Fixture::new(&format!("FeatureScript 1494;\nimport(path : \"onshape/std/geometry.fs\", version : \"1494.0\");\n{body}"));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("capProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
}

/// evSurfaceDefinition of a B-spline face: std's BSplineSurface with live's
/// keys (live "fs (10-25 b)" (2): a loft from a circle to a rectangle).
#[test]
fn bspline_surface_definition() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Spline face probe" }
export const splineFaceProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        const s1 = newSketchOnPlane(context, id + "s1", { "sketchPlane" : plane(vector(0, 0, 0) * millimeter, vector(0, 0, 1)) });
        skCircle(s1, "c", { "center" : vector(0, 0) * millimeter, "radius" : 10 * millimeter });
        skSolve(s1);
        const s2 = newSketchOnPlane(context, id + "s2", { "sketchPlane" : plane(vector(0, 0, 20) * millimeter, vector(0, 0, 1)) });
        skRectangle(s2, "r", { "firstCorner" : vector(-8, -5) * millimeter, "secondCorner" : vector(8, 5) * millimeter });
        skSolve(s2);
        opLoft(context, id + "loft", { "profileSubqueries" : [qCreatedBy(id + "s1", EntityType.FACE), qCreatedBy(id + "s2", EntityType.FACE)], "bodyType" : ToolBodyType.SOLID });
        var splines = 0;
        for (var face in evaluateQuery(context, qCreatedBy(id + "loft", EntityType.FACE)))
        {
            const definition = evSurfaceDefinition(context, { "face" : face });
            if (definition.surfaceType != SurfaceType.SPLINE)
                continue;
            splines += 1;
            if (!(definition is BSplineSurface) || keys(definition) != ["controlPoints", "isRational", "isUPeriodic", "isVPeriodic", "surfaceType", "uDegree", "uKnots", "vDegree", "vKnots"])
                throw regenError("B-spline face: " ~ toString(keys(definition)));
            if (evSurfaceDefinition(context, { "face" : face, "returnBSplinesAsOther" : true }) != { "surfaceType" : SurfaceType.OTHER })
                throw regenError("returnBSplinesAsOther");
        }
        if (splines == 0)
            throw regenError("no B-spline face on the loft");
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("splineFaceProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
}

/// evCollision with one solid inside another (live "fs (10-25 f)"): touching
/// the outer boundary, each touching face interferes; touching nothing, one
/// TOOL_IN_TARGET / TARGET_IN_TOOL entry for the two bodies. std Hole's
/// dialog finds its Merge scope this way.
#[test]
fn collision_containment_as_live() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Containment probe" }
export const containmentProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(40, 40, 40) * millimeter });
        fCylinder(context, id + "b", { "bottomCenter" : vector(20, 20, 26.5) * millimeter, "topCenter" : vector(20, 20, 40) * millimeter, "radius" : 2.5 * millimeter });
        fCylinder(context, id + "c", { "bottomCenter" : vector(20, 20, 10) * millimeter, "topCenter" : vector(20, 20, 30) * millimeter, "radius" : 2.5 * millimeter });
        const body = function(name) { return qCreatedBy(id + name, EntityType.BODY); };
        const types = function(tools, targets) { return mapArray(evCollision(context, { "tools" : tools, "targets" : targets }), function(x) { return x["type"]; }); };
        if (types(body("b"), body("a")) != [ClashType.INTERFERE, ClashType.INTERFERE])
            throw regenError("b in a: " ~ toString(types(body("b"), body("a"))));
        const inner = evCollision(context, { "tools" : body("c"), "targets" : body("a") });
        if (size(inner) != 1 || inner[0]["type"] != ClashType.TOOL_IN_TARGET || !areQueriesEquivalent(context, inner[0].tool, body("c")) || !areQueriesEquivalent(context, inner[0].target, body("a")))
            throw regenError("c in a: " ~ toString(inner));
        if (types(body("a"), body("c")) != [ClashType.TARGET_IN_TOOL])
            throw regenError("a around c: " ~ toString(types(body("a"), body("c"))));
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("containmentProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
}

/// evCollision of a wire's patterned instances against a border wire (qa CUT1214-FILL-PATTERN-NONMANIFOLD, cf-fill-pattern's
/// Fill pattern: its test pattern's wire bodies against the border's, each crossing instance a toolBody): every instance's
/// own entry, as one by one (the instances' copies of an edge share its reference: the de-dup meant for a mesh part's
/// facets merged them, 1800 instances kept, not 1736).
#[test]
fn collision_of_pattern_instances_keeps_each_instance() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Pattern collision probe" }
export const patternCollisionProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        opFitSpline(context, id + "seed", { "points" : [vector(0, 0, 0) * millimeter, vector(5, 0.5, 0) * millimeter, vector(10, 0, 0) * millimeter] });
        opPattern(context, id + "pattern", { "entities" : qCreatedBy(id + "seed", EntityType.BODY),
                "transforms" : [transform(vector(0, 2, 0) * millimeter), transform(vector(0, 4, 0) * millimeter), transform(vector(0, 6, 0) * millimeter)],
                "instanceNames" : ["1", "2", "3"] });
        opFitSpline(context, id + "border", { "points" : [vector(5, -1, 0) * millimeter, vector(5.5, 4, 0) * millimeter, vector(5, 9, 0) * millimeter] });
        const border = qCreatedBy(id + "border", EntityType.BODY);
        const instances = evaluateQuery(context, qCreatedBy(id + "pattern", EntityType.BODY));
        const all = evCollision(context, { "tools" : qCreatedBy(id + "pattern", EntityType.BODY), "targets" : border });
        var each = 0;
        for (var instance in instances)
        {
            each += size(evCollision(context, { "tools" : instance, "targets" : border }));
            var found = false;
            for (var clash in all)
                found = found || areQueriesEquivalent(context, clash.toolBody, instance);
            if (!found)
                throw regenError("an instance missing from " ~ size(all) ~ " collisions");
        }
        if (size(instances) != 3 || each < 3 || size(all) != each)
            throw regenError("collisions: " ~ size(all) ~ " together, " ~ each ~ " one by one, " ~ size(instances) ~ " instances");
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("patternCollisionProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
}

/// Reported statuses replace the message but faulty parameters accumulate,
/// newest first, also through a bare enum thrown afterwards (live "fs (10-25
/// e)": std Hole's HOLE_NO_HITS keeps opHole's mapped Merge scope red).
#[test]
fn faulty_parameters_accumulate_across_reports() {
    let probe = |name: &str, body: &str| {
        format!(
            r#"
annotation {{ "Feature Type Name" : "{name}" }}
export const {name} = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {{
        annotation {{ "Name" : "A", "Filter" : EntityType.FACE }}
        definition.a is Query;
        annotation {{ "Name" : "B", "Filter" : EntityType.FACE }}
        definition.b is Query;
    }}
    {{
        reportFeatureError(context, id, ErrorStringEnum.HOLE_NO_HITS, ["a"]);
        {body}
    }});
"#
        )
    };
    let src = studio(&[
        probe("same", "reportFeatureError(context, id, ErrorStringEnum.HOLE_NO_HITS);"),
        probe("other", "reportFeatureError(context, id, ErrorStringEnum.REGEN_ERROR);"),
        probe("both", "reportFeatureError(context, id, ErrorStringEnum.HOLE_NO_HITS, [\"b\"]);"),
        probe("thrown", "throw ErrorStringEnum.HOLE_NO_HITS;"),
    ]
    .concat());
    let fx = Fixture::new(&src);
    for (name, faulty, message) in [
        ("same", vec!["a"], "None of the holes intersected a part."),
        ("other", vec!["a"], "Error regenerating."),
        ("both", vec!["b", "a"], "None of the holes intersected a part."),
        ("thrown", vec!["a"], "None of the holes intersected a part."),
    ] {
        let mut ps = PartStudio::new();
        let f = ps.new_feature(&fx.ty(name), &fx.units).unwrap();
        let fid = f.id;
        ps.features.push(f);
        let mut reg = Regenerator::new();
        let r = fx.regen(&mut reg, &ps);
        let st = r.display.feature_state(fid).expect("state");
        assert_eq!((st.faulty.clone(), st.message.as_deref()), (faulty.iter().map(|s| s.to_string()).collect::<Vec<_>>(), Some(message)), "{name}");
    }
}

/// std's setErrorEntities: what a failed feature shows in red, once its bodies are rolled back; a subfeature's only when
/// processSubfeatureStatus hands it on.
#[test]
fn error_entities_of_a_failed_feature_are_drawn() {
    let feature = |name: &str, body: &str| {
        format!(
            r#"
annotation {{ "Feature Type Name" : "{name}" }}
export const {name} = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        fCuboid(context, id + "cube", {{ "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(20, 20, 20) * millimeter }});
        const cube = qCreatedBy(id + "cube", EntityType.BODY);
        {body}
    }});
"#
        )
    };
    let fail = r#"throw regenError("Too big");"#;
    let sub = r#"reportFeatureError(context, id + "sub", "Too big"); setErrorEntities(context, id + "sub", { "entities" : cube });"#;
    let cases = [
        ("own", format!(r#"setErrorEntities(context, id, {{ "entities" : cube }}); {fail}"#), true),
        ("none", fail.to_string(), false),
        ("subOnly", format!("{sub} {fail}"), false),
        ("handedOn", format!(r#"{sub} processSubfeatureStatus(context, id, {{ "subfeatureId" : id + "sub", "propagateErrorDisplay" : true }}); {fail}"#), true),
        ("fine", r#"setErrorEntities(context, id, { "entities" : cube });"#.to_string(), false),
        ("lone", format!(r#"setErrorEntities(context, id, {{ "entities" : qOwnedByBody(cube, EntityType.EDGE) }}); {fail}"#), true),
        ("pick", r#"setErrorEntities(context, id, { "entities" : qOwnedByBody(cube, EntityType.EDGE) }); throw regenError("Too big", ["size"]);"#.to_string(), false),
    ];
    let fx = Fixture::new(&studio(&cases.iter().map(|(n, b, _)| feature(n, b)).collect::<String>()));
    for (name, _, drawn) in &cases {
        let mut ps = PartStudio::new();
        let f = ps.new_feature(&fx.ty(name), &fx.units).unwrap();
        let fid = f.id;
        ps.features.push(f);
        let r = fx.regen(&mut Regenerator::new(), &ps);
        let st = r.display.feature_state(fid).expect("state");
        assert_eq!(st.status == FeatureStatus::Ok, *name == "fine", "{name}: {:?}", st.message);
        let size = st.error_mesh.as_ref().map(|m| m.positions.iter().chain(m.edges.iter().flatten()).map(|p| p[0]).fold(0.0, f32::max));
        assert_eq!(size.map(|x| (x * 1000.0).round()), drawn.then_some(20.0), "{name}");
    }
}

/// FeatureScript debug() entities reach the feature's display state in
/// their colours, also from aborted sub-features and when the feature fails
/// (live "fs (10-25 c)": shown while its dialog is open).
#[test]
fn debug_entities_in_their_colors() {
    use noshape_model::display::ColoredDebug;
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Debug probe" }
export const debugProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "cube", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(20, 20, 20) * millimeter });
        const cube = qCreatedBy(id + "cube", EntityType.BODY);
        debug(context, qNthElement(qCreatedBy(id + "cube", EntityType.FACE), 0));
        debug(context, qNthElement(qCreatedBy(id + "cube", EntityType.EDGE), 0), DebugColor.GREEN);
        debug(context, qNthElement(qCreatedBy(id + "cube", EntityType.VERTEX), 0), DebugColor.BLUE);
        debug(context, vector(30, 0, 0) * millimeter, DebugColor.MAGENTA);
        debug(context, vector(30, 0, 0) * millimeter, vector(30, 20, 10) * millimeter, DebugColor.ORANGE);
        addAuxiliaryEntities(context, id, qNthElement(qCreatedBy(id + "cube", EntityType.VERTEX), 0), DebugColor.CYAN);
        addAuxiliaryEntities(context, id + "cube", qNthElement(qCreatedBy(id + "cube", EntityType.VERTEX), 1), DebugColor.YELLOW);
        throw regenError("Intentional failure after debug");
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("debugProbe"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    let st = r.display.feature_state(fid).expect("state");
    assert_eq!(st.status, FeatureStatus::Error);
    let kinds: Vec<(&str, [u8; 3])> = st
        .debug
        .colored
        .iter()
        .map(|d| match d {
            ColoredDebug::Faces(_, c) | ColoredDebug::Solid(_, c) => ("face", *c),
            ColoredDebug::Line(_, c) => ("line", *c),
            ColoredDebug::Point(_, c) => ("point", *c),
        })
        .collect();
    assert_eq!(kinds, [("face", [255, 0, 0]), ("line", [0, 255, 0]), ("point", [0, 0, 255]), ("point", [255, 0, 255]), ("line", [242, 255, 128]), ("point", [0, 255, 255])]);
}

/// opPolyline's bendRadii (std Routing curve): a tangent arc at each corner,
/// bend i at point i + 1; the wrong number of radii is
/// POLYLINE_BEND_RADII_INVALID_SIZE.
#[test]
fn polyline_bend_radii() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Polyline probe" }
export const polylineProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        const mm = function(xs) { return mapArray(xs, function(x) { return x * millimeter; }); };
        const points = mm([vector(0, 0, 0), vector(50, 0, 0), vector(50, 40, 0), vector(50, 40, 30)]);
        // Live (fs 10-25 d): a tangent arc trimming both segments at each
        // bend; 0 leaves the corner sharp; a closed polyline bends its
        // closing corner too; two bends need only fit a segment together (5 + 25
        // of the 40 mm one, where half of it each would not do).
        const cases = [
            { "points" : points, "bendRadii" : mm([10, 5]), "edges" : 5, "length" : 113.5619449 },
            { "points" : points, "bendRadii" : mm([0, 5]), "edges" : 4, "length" : 117.8539816 },
            { "points" : mm([vector(0, 0, 0), vector(40, 0, 0), vector(40, 30, 0), vector(0, 30, 0), vector(0, 0, 0)]),
              "bendRadii" : mm([5, 5, 5, 5]), "edges" : 8, "length" : 131.4159265 },
            { "points" : points, "bendRadii" : mm([5, 25]), "edges" : 5, "length" : 120 - 60 + 30 * PI / 2 }];
        for (var i, c in cases)
        {
            opPolyline(context, id + ("case" ~ i), { "points" : c.points, "bendRadii" : c.bendRadii });
            const edges = qCreatedBy(id + ("case" ~ i), EntityType.EDGE);
            const length = evLength(context, { "entities" : edges });
            if (size(evaluateQuery(context, edges)) != c.edges || abs(length - c.length * millimeter) > 1e-6 * millimeter)
                throw regenError("case " ~ i ~ ": " ~ size(evaluateQuery(context, edges)) ~ " edges, " ~ toString(length));
        }
        // Live: the lines come first, then the arcs, each in path order.
        var lengths = [];
        for (var edge in evaluateQuery(context, qCreatedBy(id + "case0", EntityType.EDGE)))
        {
            const kind = evCurveDefinition(context, { "edge" : edge }) is Line ? "line" : "arc";
            lengths = append(lengths, kind ~ " " ~ roundToPrecision(evLength(context, { "entities" : edge }) / millimeter, 3));
        }
        if (lengths != ["line 40", "line 25", "line 25", "arc 15.708", "arc 7.854"])
            throw regenError("edge order: " ~ toString(lengths));
        for (var i, wrong in [{ "radii" : mm([10]), "error" : ErrorStringEnum.POLYLINE_BEND_RADII_INVALID_SIZE },
                              { "radii" : mm([30, 30]), "error" : ErrorStringEnum.POLYLINE_INVALID_BEND }])
        {
            try silent
            {
                opPolyline(context, id + ("wrong" ~ i), { "points" : points, "bendRadii" : wrong.radii });
                throw regenError("an error expected");
            }
            catch (e)
            {
                if (e.message != wrong.error)
                    throw e;
            }
        }
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("polylineProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
}

/// Evaluation options the natives used to ignore (found by the native
/// argument audit): evOwnerSketchPlane's `checkAllEntities` (std Sweep and
/// Loft profiles) and evRaycast's `includeIntersectionsBehind`.
#[test]
fn evaluation_options_std_passes() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Options probe" }
export const optionsProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        for (var z in [0, 10])
        {
            const sketch = newSketchOnPlane(context, id + ("s" ~ z), { "sketchPlane" : plane(vector(0, 0, z) * millimeter, vector(0, 0, 1)) });
            skRectangle(sketch, "r", { "firstCorner" : vector(0, 0) * millimeter, "secondCorner" : vector(10, 5) * millimeter });
            skSolve(sketch);
        }
        const one = qCreatedBy(id + "s0", EntityType.EDGE);
        const both = qUnion([one, qCreatedBy(id + "s10", EntityType.EDGE)]);
        if (evOwnerSketchPlane(context, { "entity" : one, "checkAllEntities" : true }).origin != vector(0, 0, 0) * meter)
            throw regenError("one sketch: its plane");
        // Without the check the first entity's plane, with it none.
        evOwnerSketchPlane(context, { "entity" : both });
        try silent
        {
            evOwnerSketchPlane(context, { "entity" : both, "checkAllEntities" : true });
            throw regenError("two sketch planes: CANNOT_RESOLVE_PLANE expected");
        }
        catch (e)
        {
            if (e != ErrorStringEnum.CANNOT_RESOLVE_PLANE && e.message != ErrorStringEnum.CANNOT_RESOLVE_PLANE)
                throw e;
        }

        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(10, 10, 10) * millimeter });
        const faces = qCreatedBy(id + "box", EntityType.FACE);
        const ray = line(vector(20, 5, 5) * millimeter, vector(1, 0, 0));
        const ahead = evRaycast(context, { "entities" : faces, "ray" : ray, "closest" : false });
        const behind = evRaycast(context, { "entities" : faces, "ray" : ray, "closest" : false, "includeIntersectionsBehind" : true });
        if (size(ahead) != 0 || size(behind) != 2)
            throw regenError("raycast hits: " ~ size(ahead) ~ " ahead, " ~ size(behind) ~ " with those behind");
        // Live: farthest behind first, negative distances, the face and its parameter.
        if (abs(behind[0].distance + 20 * millimeter) > 1e-9 * meter || abs(behind[1].distance + 10 * millimeter) > 1e-9 * meter
            || behind[0].entityType != EntityType.FACE || norm(behind[0].parameter - vector(0.5, 0.5)) > 1e-9)
            throw regenError("raycast behind: " ~ toString(behind));

        // Live: `returnBSplinesAsOther` gives only `{ curveType : OTHER }`.
        opFitSpline(context, id + "spline", { "points" : [vector(0, 0, 30) * millimeter, vector(10, 5, 30) * millimeter, vector(20, 0, 30) * millimeter] });
        const spline = qCreatedBy(id + "spline", EntityType.EDGE);
        const asOther = evCurveDefinition(context, { "edge" : spline, "returnBSplinesAsOther" : true });
        const asSpline = evCurveDefinition(context, { "edge" : spline });
        if (asOther != { "curveType" : CurveType.OTHER } || !(asSpline is BSplineCurve) || asSpline.curveType != CurveType.SPLINE)
            throw regenError("curve definitions: " ~ toString(asOther) ~ " / " ~ toString(asSpline.curveType));

        // Live: with passOwners, faces collide as their bodies.
        fCuboid(context, id + "next", { "corner1" : vector(10, 0, 0) * millimeter, "corner2" : vector(20, 10, 10) * millimeter });
        const bodies = evCollision(context, { "tools" : qCreatedBy(id + "box", EntityType.BODY), "targets" : qCreatedBy(id + "next", EntityType.BODY) });
        const owners = evCollision(context, { "tools" : faces, "targets" : qCreatedBy(id + "next", EntityType.FACE), "passOwners" : true });
        if (size(bodies) == 0 || size(owners) != size(bodies))
            throw regenError("collisions: " ~ size(bodies) ~ " body against body, " ~ size(owners) ~ " faces as their owners");
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("optionsProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
}

/// More standard library features called from a custom feature.
#[test]
fn std_features_run_in_custom_features_2() {
    let fx = Fixture::new(include_str!("fs/std_harness2.fs"));
    let compiled = custom::compile(fx.fs, include_str!("fs/std_harness2.fs"));
    assert!(!compiled.has_errors(), "{:?}", compiled.diagnostics);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("stdHarness2"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let _ = fx.regen(&mut reg, &ps);
    let out = custom::run::output_of(fid).expect("output");
    let notices: Vec<String> = out.notices.iter().map(|n| format!("{} {}: {}", n.module, n.pos, n.message)).collect();
    let bad: Vec<&str> = out.output.lines().filter(|l| !l.ends_with(" ok") && !l.starts_with("parts ")).collect();
    assert!(bad.is_empty(), "{}\n{}", out.output, notices.join("\n"));
}

/// Variable › From import: std's variable.fs reads the CSV tab (a cell by
/// row and column index). The conversion factor (live's default 0) applies only while ticked.
#[test]
fn variable_from_import_reads_the_csv_tab() {
    let mut fx = Fixture::new(&studio(""));
    let csv = fx.doc.add_tab("sizes.csv", TabContent::File(noshape_model::file_tab::FileTab::new("sizes.csv", b"name,width\nsmall,10\nlarge,25\n", 0)));
    let opts = RegenOptions { custom_features: Some(DocumentScripts::from_document(&fx.doc)), ..Default::default() };
    for (factor, want) in [(None, 25.0), (Some("2"), 50.0)] {
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature("assignVariable", &fx.units).unwrap();
        assert_eq!(f.params.text("conversionFactor"), "0", "live's default");
        f.params.set("name", ParamValue::Text("w".into()));
        f.params.set("mode", ParamValue::Enum("TABLE".into()));
        f.params.set("variableType", ParamValue::Enum("NUMBER".into()));
        f.params.set("csv", ParamValue::Text(csv.to_string()));
        f.params.set("rowIndex", ParamValue::Expr(noshape_units::ExprValue::new("2")));
        f.params.set("columnIndex", ParamValue::Expr(noshape_units::ExprValue::new("1")));
        if let Some(k) = factor {
            f.params.set("useConversionFactor", ParamValue::Bool(true));
            f.params.set("conversionFactor", ParamValue::Text(k.into()));
        }
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
        assert_ok(&r);
        let w = r.context.variables.get("w").unwrap_or_else(|| panic!("{:?}", r.context.variables));
        assert!((w.value - want).abs() < 1e-9, "factor {factor:?}: {w:?}");
    }
}

/// Routing curve › Input type CSV › Process: std's editing logic reads the
/// CSV tab's rows into points (`clickedButton` = "processInputs").
#[test]
fn routing_curve_process_reads_csv_points() {
    let mut fx = Fixture::new(&studio(""));
    let csv = fx.doc.add_tab("path.csv", TabContent::File(noshape_model::file_tab::FileTab::new("path.csv", b"0,0,0\n0.03,0,0\n0.03,0.03,0\n", 0)));
    let _ = DocumentScripts::from_document(&fx.doc);
    let ps = PartStudio::new();
    let ctx = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &fx.units, &RegenOptions::default()).context;
    let mut f = PartStudio::new().new_feature("routingCurve", &fx.units).unwrap();
    f.params.set("inputType", ParamValue::Enum("CSV".into()));
    f.params.set("inputData", ParamValue::Text(csv.to_string()));
    // Opening the dialog seeds "Point 0" (the first run, old = {}).
    let mut p = f.params.clone();
    let seeded = custom::std_feature::editing_logic_in((*ctx).clone(), "routingCurve", f.id, &f.name, &fx.units, &noshape_model::params::ParamValues::default(), &p, &[], true).expect("editing logic ran");
    for (k, v) in seeded.0 {
        p.set(&k, v);
    }
    let changed = custom::std_feature::editing_logic_in_clicked((*ctx).clone(), "routingCurve", f.id, &f.name, &fx.units, &p, &p, &[], false, "processInputs").expect("editing logic ran");
    let points = changed.array("points");
    assert_eq!(points.len(), 3, "{changed:?}");
    assert!(matches!(points[1].get("dx"), Some(ParamValue::Expr(e)) if e.text.contains("30")), "{:?}", points[1]);
}

/// Routing curve › Point edit type Multiple: std's triad for the selected points keeps its offset in the hidden multiDx /
/// multiDy / multiDz (live's featurespec, live2 audit-1119); Reset triad puts it back on the reference (std's resetTriad).
#[test]
fn routing_curve_reset_triad_clears_the_multi_edit_offset() {
    let fx = Fixture::new(&studio(""));
    let ps = PartStudio::new();
    let ctx = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &fx.units, &RegenOptions::default()).context;
    let f = PartStudio::new().new_feature("routingCurve", &fx.units).unwrap();
    let mut p = f.params.clone();
    let seeded = custom::std_feature::editing_logic_in((*ctx).clone(), "routingCurve", f.id, &f.name, &fx.units, &noshape_model::params::ParamValues::default(), &p, &[], true).expect("editing logic ran");
    for (k, v) in seeded.0 {
        p.set(&k, v);
    }
    p.set("pointsEditType", ParamValue::Enum("MULTI".into()));
    p.set("multiDx", ParamValue::Expr(ExprValue::new("5 mm")));
    p.set("multiDz", ParamValue::Expr(ExprValue::new("-2 mm")));
    let changed = custom::std_feature::editing_logic_in_clicked((*ctx).clone(), "routingCurve", f.id, &f.name, &fx.units, &p, &p, &[], false, "resetTriad").expect("editing logic ran");
    // (The editing logic returns what it changed: multiDy was 0 already.)
    for id in ["multiDx", "multiDy", "multiDz"] {
        let v = match changed.get(id) {
            Some(ParamValue::Expr(e)) => e.cached.map(|q| q.value).or_else(|| noshape_units::evaluate_as(&e.text, noshape_units::Dim::LENGTH, &fx.units, &noshape_units::EmptyScope).ok().map(|q| q.value)),
            None if id == "multiDy" => Some(0.0),
            other => panic!("{id}: {other:?}"),
        };
        assert!(v.is_some_and(|v| v.abs() < 1e-12), "{id}: {:?}", changed.get(id));
    }
}

/// Reference parameters (live dom/fs-refparams.txt): CSV / image / JSON file
/// tabs as TableData / ImageData / JSONData; an unset one is `{}`.
#[test]
fn reference_parameters_read_file_tabs() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "FS refs" }
export const fsRefs = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Table" }
        definition.table is TableData;
        annotation { "Name" : "Picture" }
        definition.picture is ImageData;
        annotation { "Name" : "Json" }
        definition.json is JSONData;
        annotation { "Name" : "Unset" }
        definition.unset is TableData;
    }
    {
        println(definition.table.csvData);
        println([definition.picture.imageWidth, definition.picture.imageHeight, definition.picture.mediaType, definition.picture.blobType]);
        println(definition.json.jsonData);
        println(definition.unset);
        println([definition.table.documentId, definition.table.versionId, definition.table.elementId, definition.picture.documentId, definition.json.microversionId]);
    });
"#,
    );
    let mut fx = Fixture::new(&src);
    let csv = fx.doc.add_tab("fsrefs.csv", TabContent::File(noshape_model::file_tab::FileTab::new("fsrefs.csv", b"1,2,a\n3.5,4,b\nx,y,z\n", 0)));
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend_from_slice(&[0, 0, 0, 16, 0, 0, 0, 8, 8, 2, 0, 0, 0]);
    let pic = fx.doc.add_tab("fsrefs.png", TabContent::File(noshape_model::file_tab::FileTab::new("fsrefs.png", &png, 0)));
    let json = fx.doc.add_tab("fsrefs.json", TabContent::File(noshape_model::file_tab::FileTab::new("fsrefs.json", br#"{"a": [1, 2], "b": "c"}"#, 0)));
    let t = noshape_model::features::get(&fx.ty("fsRefs")).unwrap();
    assert!(matches!(t.params[0].kind, noshape_model::params::ParamKind::Reference { kind: noshape_model::params::ReferenceKind::Csv }));
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("fsRefs"), &fx.units).unwrap();
    f.params.set("table", ParamValue::Text(csv.to_string()));
    f.params.set("picture", ParamValue::Text(pic.to_string()));
    f.params.set("json", ParamValue::Text(json.to_string()));
    let fid = f.id;
    ps.features.push(f);
    let opts = RegenOptions { custom_features: Some(DocumentScripts::from_document(&fx.doc)), ..Default::default() };
    let mut reg = Regenerator::new();
    assert_ok(&reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts));
    let out = custom::run::output_of(fid).unwrap().output;
    assert_eq!(out, "[ [ 1 , 2 , a ] , [ 3.5 , 4 , b ] , [ x , y , z ] ]\n[ 16 , 8 , image/png , IMAGE ]\n{ a : [ 1 , 2 ] , b : c }\n{}\n[ BuiltIn: 1 , BuiltIn: 2 , BuiltIn: 3 , BuiltIn: 5 , BuiltIn: 12 ]\n", "{out}");
}

/// Other Part Studios for `PartStudioData` tests: one source studio.
struct SourceStudio(std::sync::Arc<noshape_model::regen::context::Context>);

impl std::fmt::Debug for SourceStudio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SourceStudio")
    }
}

impl noshape_model::regen::derived::DerivedProvider for SourceStudio {
    fn context(&self, _tab: &str) -> Option<std::sync::Arc<noshape_model::regen::context::Context>> {
        Some(self.0.clone())
    }
    fn version(&self, _tab: &str) -> u64 {
        1
    }
}

#[test]
fn part_studio_reference_instantiates_parts() {
    let src = format!(
        "{}{}",
        studio(&format!("import(path : \"onshape/std/instantiator.fs\", version : \"3095.0\");\n{SHAPES}")),
        r#"
annotation { "Feature Type Name" : "Insert studio" }
export const insertStudio = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Studio" }
        definition.studio is PartStudioData;
    }
    {
        println(size(evaluateQuery(definition.studio.buildFunction({}), definition.studio.partQuery)));
        const instantiator = newInstantiator(id + "inst");
        addInstance(instantiator, definition.studio, { "transform" : transform(vector(0.1, 0, 0) * meter) });
        instantiate(context, instantiator);
    });
"#
    );
    let fx = Fixture::new(&src);
    // The source: a 20 mm box and a pin.
    let mut source = PartStudio::new();
    let mut f = source.new_feature(&fx.ty("boxAndPin"), &fx.units).unwrap();
    f.params.set("size", expr("20 mm"));
    f.params.set("radius", expr("4 mm"));
    f.params.set("fillet", expr("1 mm"));
    source.features.push(f);
    let src_ctx = fx.regen(&mut Regenerator::new(), &source);
    assert_ok(&src_ctx);
    let cube = src_ctx.context.bodies.iter().find(|b| b.faces.len() == 6).unwrap().id.clone();
    let provider: std::sync::Arc<dyn noshape_model::regen::derived::DerivedProvider> = std::sync::Arc::new(SourceStudio(src_ctx.context.clone()));
    // (The whole studio's query holds the default planes and the Origin too, live 12-27.)
    for (value, queried, parts) in [("aaaa".to_string(), 6, 2), (format!("aaaa#{cube}"), 1, 1)] {
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature(&fx.ty("insertStudio"), &fx.units).unwrap();
        f.params.set("studio", ParamValue::Text(value.clone()));
        let fid = f.id;
        ps.features.push(f);
        let opts = RegenOptions { derived: Some(provider.clone()), ..fx.opts() };
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
        assert_ok(&r);
        assert_eq!(custom::run::output_of(fid).unwrap().output, format!("{queried}\n"), "{value}");
        assert_eq!(r.context.bodies.len(), parts, "{value}");
        // Moved 100 mm along x.
        let bb = r.context.bodies.iter().find(|b| b.faces.len() == 6).unwrap().shape.bounding_box(false).unwrap();
        assert!((bb.min.x - 0.1).abs() < 1e-6, "{value}: {bb:?}");
    }
}

#[test]
fn custom_tables_evaluate() {
    let src = format!(
        "{}{}",
        studio(SHAPES),
        r#"
annotation { "Table Type Name" : "Part sizes" }
export const partSizes = defineTable(function(context is Context, definition is map) returns Table
    precondition
    {
    }
    {
        const columns = [tableColumnDefinition("name", "Part"), tableColumnDefinition("faces", "Faces", TableTextAlignment.RIGHT), tableColumnDefinition("x", "Width")];
        var rows = [];
        for (var body in evaluateQuery(context, qAllModifiableSolidBodies()))
        {
            const bx = evBox3d(context, { "topology" : body });
            const faces = size(evaluateQuery(context, qOwnedByBody(body, EntityType.FACE)));
            rows = append(rows, tableRow({ "name" : templateString({ "template" : "Body #n", "n" : faces }), "faces" : faces, "x" : bx.maxCorner[0] - bx.minCorner[0] }, body));
        }
        rows = append(rows, tableRow({ "name" : tableCellError("?", "no body"), "faces" : tableCellWithInfo(0, "an info"), "x" : valueWithUnitsAndPrecision(25.4 * millimeter, 4) }));
        rows = append(rows, tableRow({ "name" : "area", "x" : 2 * inch * inch, "faces" : 1 / 3 }));
        rows = append(rows, tableRow({ "name" : "volume", "x" : 1.5 * meter ^ 3, "faces" : 30 * degree }));
        return table("Sizes", columns, rows);
    });

annotation { "Table Type Name" : "Two" }
export const two = defineTable(function(context is Context, definition is map) returns TableArray
    precondition
    {
    }
    {
        return tableArray([table("First", [tableColumnDefinition("a", "A")], [tableRow({ "a" : "one" })]), table("Second", [tableColumnDefinition("b", "B")], [])]);
    });

annotation { "Table Type Name" : "Nonconforming" }
export const bad = defineTable(function(context is Context, definition is map) returns TableArray
    {
        return tableArray([]);
    });
"#
    );
    let fx = Fixture::new(&src);
    let scripts = DocumentScripts::from_document(&fx.doc);
    let (_, _, compiled) = scripts.studios().next().unwrap();
    // Live dom/fs-tables-*: a table without a precondition is only warned about.
    assert_eq!(compiled.tables.iter().map(|t| t.display_name.as_str()).collect::<Vec<_>>(), ["Part sizes", "Two"]);
    let notes: Vec<String> = compiled.diagnostics.iter().map(|d| d.message.clone()).collect();
    assert_eq!(notes.first().map(|s| s.as_str()), Some("Importing geometry.fs when defining tables will likely hurt performance; consider importing table.fs and specific required modules instead."), "{notes:?}");
    assert!(notes.iter().any(|n| n == "Nonconforming table function 'bad': Missing precondition"), "{notes:?}");
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("boxAndPin"), &fx.units).unwrap();
    f.params.set("size", expr("20 mm"));
    f.params.set("radius", expr("4 mm"));
    f.params.set("fillet", expr("1 mm"));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let out = custom::table::evaluate_table(&*scripts, &fx.fs.to_string(), "partSizes", &r.context, &fx.units);
    let tables = out.tables.expect("table runs");
    assert_eq!(tables.len(), 1);
    let t = &tables[0];
    assert_eq!(t.title, "Sizes");
    assert_eq!(t.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Part", "Faces", "Width"]);
    assert_eq!(t.columns[1].alignment.as_deref(), Some("RIGHT"));
    assert_eq!(t.rows.len(), 5);
    let cube = t.rows.iter().find(|r| r.cell("faces").map(|c| c.text.as_str()) == Some("6")).expect("cube row");
    assert_eq!(cube.cell("name").unwrap().text, "Body 6");
    assert_eq!(cube.cell("x").unwrap().text, "20 mm");
    assert_eq!(cube.entities.len(), 1);
    let err_row = &t.rows[2];
    let err = err_row.cell("name").unwrap();
    assert_eq!((err.text.as_str(), err.error.as_deref()), ("?", Some("no body")));
    let info = err_row.cell("faces").unwrap();
    assert_eq!((info.text.as_str(), info.info.as_deref()), ("0", Some("an info")));
    // Live cell texts: precision keeps its zeros, document units, superscripts.
    assert_eq!(err_row.text("x"), "25.4000 mm");
    assert_eq!((t.rows[3].text("x"), t.rows[3].text("faces")), ("1290.32 mm²", "0.333"));
    assert_eq!((t.rows[4].text("x"), t.rows[4].text("faces")), ("1500000000 mm³", "30 deg"));
    assert_eq!(t.rows[3].text("missing"), "Not set");
    // A TableArray shows only its non-empty tables.
    let two = custom::table::evaluate_table(&*scripts, &fx.fs.to_string(), "two", &r.context, &fx.units).tables.unwrap();
    assert_eq!(two.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["First"]);
}

/// A studio imported twice, directly and through another studio that
/// re-exports it, is one module (cf-sheet-metal-overcut-dogbone's
/// cornerOvercut: "Duplicate top level symbol name" in ours).
#[test]
fn a_studio_imported_twice_is_one_module() {
    let mut doc = Document::new();
    let top = doc.add_tab("top", TabContent::FeatureStudio(FeatureStudio::new("")));
    let mid = doc.add_tab("mid", TabContent::FeatureStudio(FeatureStudio::new("")));
    let common = doc.add_tab("common", TabContent::FeatureStudio(FeatureStudio::new("FeatureScript 2241;\nexport enum Choice\n{\n    A,\n    B\n}\nexport const SIZE = 3;\n")));
    let sources = [
        (top, format!("FeatureScript 2241;\nexport import(path : \"{common}\", version : \"0\");\nimport(path : \"{mid}\", version : \"0\");\nexport function pick() returns Choice\n{{\n    return SIZE > 2 ? Choice.A : Choice.B;\n}}\n")),
        (mid, format!("FeatureScript 2241;\nexport import(path : \"{common}\", version : \"0\");\nexport const TWICE = SIZE * 2;\n")),
    ];
    for (tab, src) in sources {
        if let Some(TabContent::FeatureStudio(f)) = doc.tab_mut(tab).map(|t| &mut t.content) {
            f.source = src;
        }
    }
    let scripts = DocumentScripts::from_document(&doc);
    for (tab, name, compiled) in scripts.studios() {
        assert!(!compiled.has_errors(), "{name} ({tab}): {:?}", compiled.diagnostics);
    }
}

/// cf-sheet-metal-overcut-dogbone's import shape: the feature's studio export-imports a common studio (bounds, an
/// enum, overloads) and imports one that export-imports it too. In any tab order (the parity harness read them in its
/// host's directory order: vibex9 compiled the middle one first, "Duplicate top level symbol name"), and after the
/// editor compiled the middle one alone, the common studio's symbols are one each and the feature builds.
#[test]
fn a_studio_imported_twice_builds_in_any_tab_order() {
    let common_src = studio(
        "export const SIDE_BOUNDS = { (meter) : [1e-3, 0.01, 1] } as LengthBoundSpec;\nexport enum Choice\n{\n    A,\n    B\n}\nexport function factor(c is Choice) returns number\n{\n    return c == Choice.B ? 2 : 1;\n}\nexport function factor(c is string) returns number\n{\n    return 3;\n}\n",
    );
    let orders: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    for order in orders {
        let mut doc = Document::new();
        let mut tabs = [TabId(0); 3];
        for i in order {
            tabs[i] = doc.add_tab(["common", "middle", "feature"][i], TabContent::FeatureStudio(FeatureStudio::new("")));
        }
        let [common, middle, feature] = tabs;
        let middle_src = studio(&format!("export import(path : \"{common}\", version : \"0\");\nexport function side(size is ValueWithUnits, c is Choice) returns ValueWithUnits\n{{\n    return size * factor(c);\n}}\n"));
        let feature_src = studio(&format!(
            "export import(path : \"{common}\", version : \"0\");\nimport(path : \"{middle}\", version : \"0\");\nannotation {{ \"Feature Type Name\" : \"Overcut cube\" }}\nexport const overcutCube = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {{\n        annotation {{ \"Name\" : \"Size\" }}\n        isLength(definition.size, SIDE_BOUNDS);\n    }}\n    {{\n        const s = side(definition.size, Choice.B) * factor(\"x\") / 3;\n        fCuboid(context, id + \"cube\", {{ \"corner1\" : vector(0, 0, 0) * meter, \"corner2\" : vector(s, s, s) }});\n    }});\n"
        ));
        for (tab, src) in [(common, &common_src), (middle, &middle_src), (feature, &feature_src)] {
            if let Some(TabContent::FeatureStudio(f)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                f.source = src.clone();
            }
        }
        // The editor's compile of the middle studio alone (its own copy of the common one, cached).
        assert!(!custom::compile_in_document(&doc, middle, &middle_src).has_errors());
        let scripts = DocumentScripts::from_document(&doc);
        for (tab, name, compiled) in scripts.studios() {
            assert!(!compiled.has_errors(), "order {order:?}: {name} ({tab}): {:?}", compiled.diagnostics);
        }
        let units = UnitPrefs::default();
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature(&custom::type_id(feature, "overcutCube"), &units).expect("the feature type is registered");
        f.params.set("size", expr("10 mm"));
        ps.features.push(f);
        let opts = RegenOptions { custom_features: Some(scripts), ..Default::default() };
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
        assert_ok(&r);
        assert!((total_volume(&r) - 0.02f64.powi(3)).abs() < 1e-12, "order {order:?}: {}", total_volume(&r));
    }
}

/// A studio may import another studio of a newer FeatureScript version
/// (live: cf-drive-train-generator's 608 Drive Train Generator imports the
/// 1301 Spur Gear at that version and builds); only a newer std is refused.
#[test]
fn a_studio_imports_a_newer_studio() {
    let mut doc = Document::new();
    let newer = doc.add_tab("newer", TabContent::FeatureStudio(FeatureStudio::new("FeatureScript 3095;\nexport const SIZE = 3;\n")));
    let older = doc.add_tab("older", TabContent::FeatureStudio(FeatureStudio::new("")));
    if let Some(TabContent::FeatureStudio(f)) = doc.tab_mut(older).map(|t| &mut t.content) {
        f.source = format!("FeatureScript 1963;\nexport import(path : \"{newer}\", version : \"0\");\nexport const TWICE = SIZE * 2;\n");
    }
    let scripts = DocumentScripts::from_document(&doc);
    for (tab, name, compiled) in scripts.studios() {
        assert!(!compiled.has_errors(), "{name} ({tab}): {:?}", compiled.diagnostics);
    }
}

/// Feature Studio › Import of other tabs (live dom/fs-import-*): a file
/// exports BLOB_DATA (its reference-parameter map), a Part Studio `build`;
/// two un-namespaced file imports clash on BLOB_DATA.
#[test]
fn imports_of_files_and_part_studios() {
    let mut doc = Document::new();
    let csv = doc.add_tab("fsrefs.csv", TabContent::File(noshape_model::file_tab::FileTab::new("fsrefs.csv", b"1,2,a\n3.5,4,b\nx,y,z\n", 0)));
    let json = doc.add_tab("fsrefs.json", TabContent::File(noshape_model::file_tab::FileTab::new("fsrefs.json", br#"{"a": [1, 2], "b": "c"}"#, 0)));
    let ps = doc.add_tab("Part Studio 1", TabContent::PartStudio(PartStudio::new()));
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend_from_slice(&[0, 0, 0, 16, 0, 0, 0, 8, 8, 2, 0, 0, 0]);
    let img = doc.add_tab("fsrefs.png", TabContent::File(noshape_model::file_tab::FileTab::new("fsrefs.png", &png, 0)));
    let src = format!(
        "FeatureScript 3095;\nimport(path : \"onshape/std/geometry.fs\", version : \"3095.0\");\nCsv::import(path : \"{csv}\", version : \"0\");\nPs::import(path : \"{ps}\", version : \"0\");\nImg::import(path : \"{img}\", version : \"0\");\n{}",
        r#"
annotation { "Feature Type Name" : "Imports" }
export const imports = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        println(Csv::BLOB_DATA.csvData);
        println(Csv::BLOB_DATA.blobType);
        println(Ps::build);
        const sketch = newSketchOnPlane(context, id + "sk", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skImage(sketch, "image1", { "blobInfo" : Img::BLOB_DATA, "firstCorner" : vector(0, 0) * inch, "secondCorner" : vector(1, 1) * inch });
        skSolve(sketch);
    });
"#
    );
    let fs = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(&src)));
    let scripts = DocumentScripts::from_document(&doc);
    let compiled = scripts.studios().find(|(t, _, _)| *t == fs).unwrap().2.clone();
    assert!(!compiled.has_errors(), "{:?}", compiled.diagnostics);
    let units = UnitPrefs::default();
    let mut host = PartStudio::new();
    let f = host.new_feature(&custom::type_id(fs, "imports"), &units).unwrap();
    let fid = f.id;
    host.features.push(f);
    let opts = RegenOptions { custom_features: Some(scripts), ..Default::default() };
    let r = Regenerator::new().regenerate(&host, &ConfigValues::default(), &units, &opts);
    assert_ok(&r);
    assert_eq!(custom::run::output_of(fid).unwrap().output, "[ [ 1 , 2 , a ] , [ 3.5 , 4 , b ] , [ x , y , z ] ]\nCSV\n<function 6>\n");
    // skImage: the picture in its box (live document/91).
    assert_eq!(r.context.sketches.iter().map(|s| s.images.len()).sum::<usize>(), 1);

    // Two file imports without namespaces: BLOB_DATA is defined twice.
    let clash = format!("FeatureScript 3095;\nimport(path : \"{csv}\", version : \"0\");\nimport(path : \"{json}\", version : \"0\");\n");
    if let Some(TabContent::FeatureStudio(f)) = doc.tab_mut(fs).map(|t| &mut t.content) {
        f.source = clash;
    }
    let scripts = DocumentScripts::from_document(&doc);
    let compiled = scripts.studios().find(|(t, _, _)| *t == fs).unwrap().2.clone();
    let notes: Vec<&str> = compiled.diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert!(notes.contains(&"Duplicate top level symbol name 'BLOB_DATA'") && notes.contains(&"Duplicate top level symbol name 'processedForeingDataInfo'"), "{notes:?}");
}

/// A configured source for `PartStudioData` (live dom/fs-refcfg): regenerates
/// in the asked configuration.
struct ConfiguredStudio {
    ps: PartStudio,
    opts: RegenOptions,
}

impl std::fmt::Debug for ConfiguredStudio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ConfiguredStudio")
    }
}

impl noshape_model::regen::derived::DerivedProvider for ConfiguredStudio {
    fn context(&self, tab: &str) -> Option<std::sync::Arc<noshape_model::regen::context::Context>> {
        self.context_configured(tab, &self.ps.configuration.defaults())
    }
    fn context_configured(&self, _tab: &str, config: &ConfigValues) -> Option<std::sync::Arc<noshape_model::regen::context::Context>> {
        let mut values = self.ps.configuration.defaults();
        values.0.extend(config.0.clone());
        Some(Regenerator::new().regenerate(&self.ps, &values, &UnitPrefs::default(), &self.opts).context)
    }
    fn configuration(&self, _tab: &str) -> Option<noshape_model::configuration::Configuration> {
        Some(self.ps.configuration.clone())
    }
    fn feature_type(&self, _tab: &str, feature: noshape_model::reference::FeatureId) -> Option<String> {
        self.ps.features.iter().find(|f| f.id == feature).map(|f| f.type_id.clone())
    }
    fn version(&self, _tab: &str) -> u64 {
        2
    }
}

/// A part made by Sketch + Extrude prints as Onshape's SWEPT_BODY query
/// (live dom/fs-partquery) and still resolves in `buildFunction`'s context.
#[test]
fn part_studio_reference_swept_body_query() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Part query" }
export const partQuery = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Studio" }
        definition.studio is PartStudioData;
    }
    {
        println(definition.studio.partQuery);
        println(size(evaluateQuery(definition.studio.buildFunction({}), definition.studio.partQuery)));
    });
"#,
    );
    let fx = Fixture::new(&src);
    let plate = noshape_model::demo::plate_studio();
    let extrude = plate.features.iter().find(|f| f.type_id == "extrude").unwrap().id;
    let sketch = plate.features.iter().find(|f| f.type_id == "sketch").unwrap().id;
    let source = ConfiguredStudio { ps: plate, opts: fx.opts() };
    let ctx = noshape_model::regen::derived::DerivedProvider::context(&source, "aaaa").unwrap();
    let body = ctx.bodies.iter().find(|b| b.id.feature == extrude).expect("the extruded plate").id.clone();
    let provider: std::sync::Arc<dyn noshape_model::regen::derived::DerivedProvider> = std::sync::Arc::new(source);
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("partQuery"), &fx.units).unwrap();
    f.params.set("studio", ParamValue::Text(format!("aaaa#{body}")));
    let fid = f.id;
    ps.features.push(f);
    let opts = RegenOptions { derived: Some(provider), ..fx.opts() };
    assert_ok(&Regenerator::new().regenerate(&ps, &ConfigValues::default(), &fx.units, &opts));
    let out = custom::run::output_of(fid).unwrap().output;
    let head = format!("{{ queryType : UNION , subqueries : [ {{ disambiguationData : [ {{ disambiguationType : ORIGINAL_DEPENDENCY , originals : [ {{ entityType : EDGE , historyType : CREATION , operationId : [ {sketch}.wireOp ] , queryType : SKETCH_ENTITY , sketchEntityId : ");
    assert!(out.starts_with(&head), "{out}");
    assert!(out.contains(&format!("entityType : BODY , historyType : CREATION , operationId : [ {extrude}.opExtrude ] , queryType : SWEPT_BODY }} ] }}\n")), "{out}");
    assert!(out.ends_with("\n1\n"), "{out}");
}

#[test]
fn part_studio_reference_configurations() {
    use noshape_model::configuration::{ConfigInput, ConfigInputKind, ListOption, VariableKind};
    let src = format!(
        "{}{}",
        studio(SHAPES),
        r#"
annotation { "Feature Type Name" : "Show studio" }
export const showStudio = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Studio" }
        definition.studio is PartStudioData;
    }
    {
        println(definition.studio.configuration);
        println(definition.studio.configurationData);
        println(definition.studio.referenceType);
        println(definition.studio.partQuery);
        const built = definition.studio.buildFunction({ "Len" : 30 * millimeter, "Size" : "Large" });
        const cube = qContainsPoint(qEverything(EntityType.BODY), vector(30, 15, 15) * millimeter);
        println(size(evaluateQuery(built, cube)));
    });
"#
    );
    let fx = Fixture::new(&src);
    let mut source = PartStudio::new();
    source.configuration.inputs.push(ConfigInput { id: "len1".into(), name: "Len".into(), kind: ConfigInputKind::Variable { kind: VariableKind::Length, default: ExprValue::new("10 mm"), min: None, max: None }, visible_when: None, excluded: false });
    source.configuration.inputs.push(ConfigInput {
        id: "size1".into(),
        name: "Size".into(),
        kind: ConfigInputKind::List { options: vec![ListOption { id: "s".into(), name: "Small".into() }, ListOption { id: "l".into(), name: "Large".into() }], default: "s".into() },
        visible_when: None,
        excluded: false,
    });
    source.configuration.inputs.push(ConfigInput { id: "hole1".into(), name: "Hole".into(), kind: ConfigInputKind::Checkbox { default: false }, visible_when: None, excluded: false });
    let mut f = source.new_feature(&fx.ty("boxAndPin"), &fx.units).unwrap();
    // (`#` names a configuration variable's FeatureScript id, not its shown name: live 2458.)
    f.params.set("size", expr("#len1"));
    f.params.set("radius", expr("4 mm"));
    f.params.set("fillet", expr("1 mm"));
    source.features.push(f);
    let provider: std::sync::Arc<dyn noshape_model::regen::derived::DerivedProvider> = std::sync::Arc::new(ConfiguredStudio { ps: source, opts: fx.opts() });
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("showStudio"), &fx.units).unwrap();
    // The chosen configuration: Len 20 mm, Hole on.
    f.params.set("studio", ParamValue::Text("aaaa\tlen1=20 mm;hole1=true".into()));
    let fid = f.id;
    ps.features.push(f);
    let opts = RegenOptions { derived: Some(provider), ..fx.opts() };
    assert_ok(&Regenerator::new().regenerate(&ps, &ConfigValues::default(), &fx.units, &opts));
    let out = custom::run::output_of(fid).unwrap().output;
    assert_eq!(
        out,
        "{ Hole : true , Len : 0.02 meter , Size : Small }\n\
         { Hole : { defaultValue : false } , Len : { defaultValue : 0.01 meter } , Size : { defaultValue : Small , options : { Large : Large , Small : Small } } }\n\
         WORKSPACE\n\
         { queryType : UNION , subqueries : [ { queryType : UNION , subqueries : [ { entityType : BODY , queryType : EVERYTHING } ] } ] }\n\
         1\n"
    );
}

/// std sheet metal (sheetMetalStart & co.) through updateSheetMetalGeometry,
/// against live dom/fs-smprobe{,2}-{1,2}.txt (tests/fs/sm_harness.fs).
#[test]
#[ignore = "T2: 45 s std sheet metal"]
fn std_sheet_metal_matches_onshape() {
    let fx = Fixture::new(include_str!("fs/sm_harness.fs"));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("smHarness"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let _ = fx.regen(&mut reg, &ps);
    let out = custom::run::output_of(fid).expect("output");
    // With each notice's call trace (innermost last).
    let notices: Vec<String> = out.notices.iter().map(|n| format!("{} {}: {}{}", n.module, n.pos, n.message, n.trace.iter().map(|f| format!("\n    {} {} {}", f.function, f.module, f.pos)).collect::<String>())).collect();
    println!("{}\n{}", out.output, notices.join("\n"));
    // Face areas (mm², largest first) of the live parts (sm2 = sm1 + std Flange).
    let want = [
        "sm1 parts 1 areas [ 800 , 800 , 80 , 80 , 40 , 40 ]", "sm3 parts 1 areas [ 420 , 420 , 270 , 270 , 82.4668 , 47.1239 , 42 , 42 , 27 , 27 , 22.5 , 22.5 , 6.4795 , 6.4795 ]", "sm2 parts 1 areas [ 760 , 760 , 280 , 280 , 188.4956 , 80 , 80 , 62.8319 , 38 , 38 , 14 , 14 , 6.2832 , 6.2832 ]", "sm2 flat ok", "parts 3", "sm3 definitions { EDGE : 8 , FACE : 4 , NONE : 0 , VERTEX : 2 }",
        // sm4: CONVERT tray, rips with the minimal clearance and simple corners (live dom/fs-smprobe3-4.txt).
        "sm4 parts 1 areas [ 1064 , 1064 , 759.24 , 759.24 , 759.24 , 759.24 , 569.24 , 569.24 , 569.24 , 569.24 , 119.3805 , 119.3805 , 87.9646 , 87.9646 , 59.6903 , 59.6903 , 43.9823 , 43.9823 , 39.96 , 39.96 , 29.96 , 29.96 , 19 , 19 , 19 , 19 , 19 , 19 , 19 , 19 , 2.3562 , 2.3562 , 2.3562 , 2.3562 , 2.3562 , 2.3562 , 2.3562 , 2.3562 , 0.98 , 0.98 , 0.98 , 0.98 , 0.98 , 0.98 , 0.98 , 0.98 ]",
        "sm4 joints { BEND : 4 , RIP : 4 }",
        // sm7: closed Hem, a rolled 180° bend in the definition (live dom/fs-smprobe3-7.txt).
        "sm7 parts 1 areas [ 719.6 , 719.6 , 419.6 , 419.6 , 252.584 , 80 , 80 , 35.98 , 35.98 , 20.98 , 20.98 , 6.346 , 6.346 , 1.2566 ]",
        // sm8: a Tab merged into the plate (live dom/fs-smprobe3-8.txt).
        "sm8 parts 1 areas [ 850 , 850 , 80 , 40 , 40 , 30 , 30 , 20 , 10 , 10 ]",
        // Bend reliefs of partial flanges and corner reliefs (live dom/fs-smprobe3-{5,6,6c}.txt,
        // dom/fs-smprobe4-*.txt). Not yet equal to the 4th decimal, face for face otherwise: ROUND
        // (sm6b, sm6d: the wrapped relief's spline bend ends ≤ 0.0008 mm² off), CLOSED (sm6h, the
        // model's defaultTwoCornerStyle: its line below is ours; live's four bend cylinders are
        // 184.988 / 123.3254 / 90.7403 / 60.4935, ours ≤ 0.0015 mm² less: the ruled bend ends, as G34a).
        "sm6h flanged parts 1 areas [ 683.9999 , 683.9999 , 199.9 , 199.9 , 184.9866 , 123.3244 , 99.9 , 99.9 , 90.7388 , 60.4925 , 39.98 , 38 , 19.98 , 18 , 5 , 5 , 5 , 5 , 4.4967 , 4.4967 , 3.927 , 3.927 , 0.02 ]",
        "sm5 flanged parts 1 areas [ 767.9534 , 767.9534 , 100 , 100 , 94.2478 , 80 , 40 , 40 , 40 , 31.4159 , 15.75 , 15.75 , 10 , 10 , 6.6759 , 6.6759 , 6.2832 , 6.2832 , 4 , 4 , 2 , 2 ]",
        "sm5b flanged parts 1 areas [ 740.2329 , 740.2329 , 100 , 100 , 94.2478 , 62.8319 , 40 , 20 , 20 , 20 , 8.5 , 8.5 , 6 , 6 , 5 , 5 , 4 , 4 , 3.927 , 3.927 , 2.3562 , 2.3562 ]",
        "sm5c flanged parts 1 areas [ 739.75 , 739.75 , 100 , 100 , 94.2478 , 62.8319 , 40 , 20 , 20 , 20 , 8.5 , 8.5 , 6.75 , 6.75 , 5 , 5 , 4.75 , 4.75 , 3.927 , 3.927 , 1.5 , 1.5 ]",
        "sm5d flanged parts 1 areas [ 760 , 760 , 100 , 100 , 94.2478 , 62.8319 , 40 , 20 , 20 , 20 , 10 , 10 , 5 , 5 , 2.4071 , 2.4071 , 0.4802 , 0.4802 ]",
        "sm6 flanged parts 1 areas [ 741 , 741 , 199.9 , 199.9 , 183.7832 , 99.9 , 99.9 , 89.5354 , 79.96 , 78 , 61.2611 , 39.96 , 38 , 29.8451 , 10 , 10 , 10 , 10 , 6.2832 , 6.2832 , 6.2832 , 6.2832 , 1.96 , 1.96 ]",
        "sm6c flanged parts 1 areas [ 740.4433 , 740.4433 , 198.6121 , 198.6121 , 180.2671 , 98.6121 , 98.6121 , 86.0193 , 79.96 , 78 , 60.089 , 39.96 , 38 , 28.6731 , 10 , 10 , 8.5077 , 8.5077 , 6.2832 , 6.2832 , 6.2832 , 6.2832 , 3.4523 , 3.4523 , 1.4923 , 1.4923 , 1.4923 , 1.4923 ]",
        "sm6e flanged parts 1 areas [ 684 , 684 , 199.9 , 199.9 , 179.0708 , 119.3805 , 99.9 , 99.9 , 84.823 , 56.5487 , 39.98 , 38 , 19.98 , 18 , 5 , 5 , 5 , 5 , 3.927 , 3.927 , 3.927 , 3.927 , 1.98 , 1.98 ]",
        "sm6f flanged parts 1 areas [ 683.0743 , 683.0743 , 197.0694 , 197.0694 , 174.5369 , 116.358 , 97.0694 , 97.0694 , 80.2892 , 53.5261 , 39.98 , 38 , 19.98 , 18 , 5 , 5 , 4.0379 , 4.0379 , 3.927 , 3.927 , 3.927 , 3.927 , 2.9421 , 2.9421 , 0.9621 , 0.9621 , 0.9621 , 0.9621 ]",
        "sm6g flanged parts 1 areas [ 683.6685 , 683.6685 , 198.4285 , 198.4285 , 176.3575 , 117.5717 , 98.4285 , 98.4285 , 82.1097 , 54.7398 , 39.98 , 38 , 19.98 , 18 , 5 , 5 , 4.4242 , 4.4242 , 3.927 , 3.927 , 3.927 , 3.927 , 2.5558 , 2.5558 , 0.5758 , 0.5758 , 0.5758 , 0.5758 ]",
    ];
    // Within one of the last printed digit (sm7's hem ends are 6.34602 mm²; ours sums them 5 ppm larger).
    let same = |a: &str, b: &str| {
        a.split(' ').count() == b.split(' ').count()
            && a.split(' ').zip(b.split(' ')).all(|(x, y)| x == y || matches!((x.parse::<f64>(), y.parse::<f64>()), (Ok(x), Ok(y)) if (x - y).abs() < 1.5e-4))
    };
    let missing: Vec<&str> = want.iter().copied().filter(|w| !out.output.lines().any(|l| same(l, w))).collect();
    assert!(missing.is_empty(), "missing {missing:?} in\n{}\n{}", out.output, notices.join("\n"));
}

/// Exact numbers of common std features (tests/fs/std_reference.fs, the same
/// file run live: dom/fs-stdref.txt). Each line: volume, area, face/edge/vertex
/// counts, box. Not yet equal, from the kernel: filletCorner (volume 1e-6 mm³
/// off), sweepLineArc (box 1610.0001 vs 1610), loftSquareCircle (live splits
/// the circle into four arcs: 6/12/8 faces/edges/vertices, ours 7/15/10).
#[test]
pub(crate) fn std_features_match_onshape() {
    let fx = Fixture::new(include_str!("fs/std_reference.fs"));
    let compiled = custom::compile(fx.fs, include_str!("fs/std_reference.fs"));
    assert!(!compiled.has_errors(), "{:?}", compiled.diagnostics);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("stdReference"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let _ = fx.regen(&mut reg, &ps);
    let out = custom::run::output_of(fid).expect("output");
    let notices: Vec<String> = out.notices.iter().map(|n| format!("{} {}: {}{}", n.module, n.pos, n.message, n.trace.iter().map(|f| format!("\n    {} {} {}", f.function, f.module, f.pos)).collect::<String>())).collect();
    println!("{}\n{}", out.output, notices.join("\n"));
    assert!(out.output.ends_with("done\n"), "{}\n{}", out.output, notices.join("\n"));
    let want = [
        "extrudeBlind v 3000 a 1300 f/e/v 6/12/8 box (0, 0, 0) (20, 10, 15)",
        "extrudeSymmetricDraft v 856.115481 a 514.921821 f/e/v 4/3/0 box (94.562557, -5.437443, -5) (105.437443, 5.437443, 5)",
        "extrudeSecondDirection v 1400 a 760 f/e/v 6/12/8 box (200, 0, -4) (210, 10, 10)",
        "revolve90 v 471.238898 a 386.305284 f/e/v 6/12/8 box (300, 0, 0) (310, 10, 8)",
        "filletEdge v 7961.371669 a 2370.384947 f/e/v 7/15/10 box (400, 0, 0) (420, 20, 20)",
        "chamferEqual v 7960 a 2372.568542 f/e/v 7/15/10 box (600, 0, 0) (620, 20, 20)",
        "chamferTwoOffsets v 7920 a 2361.442719 f/e/v 7/15/10 box (700, 0, 0) (720, 20, 20)",
        "chamferOffsetAngle v 7948.038476 a 2369.444864 f/e/v 7/15/10 box (800, 0, 0) (820, 20, 20)",
        "shellTop v 2653.5 a 3658 f/e/v 11/24/16 box (900, 0, 0) (920, 20, 20)",
        "draftTwoFaces v 8699.909308 a 2543.037732 f/e/v 6/12/8 box (998.250227, 0, 0) (1021.749773, 20, 20)",
        "booleanSubtract v 6994.690351 a 2802.12386 f/e/v 7/14/8 box (1100, 0, 0) (1120, 20, 20)",
        "booleanIntersect threw { message : BOOLEAN_BAD_INPUT }",
        "linearPatternPart v 24000 a 7200 f/e/v 18/36/24 box (1300, 0, 0) (1320, 70, 20)",
        "circularPatternPart v 251.327412 a 351.858377 f/e/v 12/8/0 box (1408, 8, 0) (1432, 32, 5)",
        "mirrorPart v 16000 a 4800 f/e/v 12/24/16 box (1500, 0, 0) (1540, 20, 20)",
        "thickenFace v 800 a 960 f/e/v 6/12/8 box (1800, 0, 20) (1820, 20, 22)",
        "moveFaceOffset v 9200 a 2640 f/e/v 6/12/8 box (1900, 0, 0) (1923, 20, 20)",
        "splitByPlane v 8000 a 3243.274043 f/e/v 12/24/16 box (2000, 0, 0) (2020, 20, 20)",
        "deleteFilletFace v 8000 a 2400 f/e/v 6/12/8 box (2100, 0, 0) (2120, 20, 20)",
    ];
    let lines: Vec<&str> = out.output.lines().collect();
    let missing: Vec<&&str> = want.iter().filter(|w| !lines.contains(w)).collect();
    assert!(missing.is_empty(), "missing {:?}\n{}", missing, out.output);
}

/// Regeneration time of std features run from FeatureScript (sheet metal
/// set, tests/fs/sm_harness.fs; extrude, fillet & co., tests/fs/std_reference.fs).
/// Run in release: `cargo test --release --test all custom_features:: -- --ignored --nocapture bench_std_regen`.
#[test]
#[ignore = "benchmark"]
fn bench_std_regen() {
    for (name, source, ty) in [("sheet metal", include_str!("fs/sm_harness.fs"), "smHarness"), ("std reference", include_str!("fs/std_reference.fs"), "stdReference")] {
        let fx = Fixture::new(source);
        let mut ps = PartStudio::new();
        let f = ps.new_feature(&fx.ty(ty), &fx.units).unwrap();
        ps.features.push(f);
        // The first run compiles std and the studio.
        let _ = fx.regen(&mut Regenerator::new(), &ps);
        let runs = 5;
        let start = std::time::Instant::now();
        for _ in 0..runs {
            let _ = fx.regen(&mut Regenerator::new(), &ps);
        }
        println!("{name}: {:.1} ms per regen", start.elapsed().as_secs_f64() * 1000.0 / runs as f64);
    }
}


/// A new custom feature failing in its dialog (the user's knurl: "Selected tools and targets do not intersect."):
/// the preview's state carries the message and the notices (the row's and the dialog title's tooltips read it),
/// and the FeatureScript notices panel lists its errors, with the "Part Studio 1 (feature)" stack row, while the
/// document doesn't have the feature yet (`custom::run::set_draft`).
#[test]
fn a_failing_draft_custom_features_errors_reach_the_notices_and_its_state() {
    let src = r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");

annotation { "Feature Type Name" : "No-op cut" }
export const noOpCut = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        throw regenError(ErrorStringEnum.BOOLEAN_SUBTRACT_NO_OP);
    });
"#;
    let mut fx = Fixture::new(src);
    let ps_tab = fx.doc.add_tab("Part Studio 1", TabContent::PartStudio(PartStudio::new()));
    let mut shown = PartStudio::new();
    let draft = shown.new_feature(&fx.ty("noOpCut"), &fx.units).unwrap();
    shown.features.push(draft.clone());
    // The dialog's preview: the studio with the draft, which the document hasn't.
    let r = fx.regen(&mut Regenerator::new(), &shown);
    let st = r.display.feature_state(draft.id).expect("the draft's state");
    assert_eq!(st.status, FeatureStatus::Error);
    assert_eq!(st.message.as_deref(), Some("Selected tools and targets do not intersect."));
    // The panel: nothing for the document alone, the draft's error once its dialog is open.
    let (none, _) = custom::run::monitor(&fx.doc, ps_tab);
    assert!(none.is_empty(), "{:?}", none.iter().map(|e| &e.message).collect::<Vec<_>>());
    custom::run::set_draft(ps_tab, Some(draft.clone()));
    let (entries, _) = custom::run::monitor(&fx.doc, ps_tab);
    custom::run::set_draft(ps_tab, None);
    let thrown = entries.iter().find(|e| e.message == "throw BOOLEAN_SUBTRACT_NO_OP").expect("the thrown error listed");
    assert_eq!(thrown.rows.last().map(|r| r.1.as_str()), Some(format!("Part Studio 1 ({})", draft.name).as_str()), "{:?}", thrown.rows);
    let _ = &mut fx;
}

/// One B94.6 knurl regenerating at a time in the test process: the Boolean's memory budget is the process's growth, and
/// two at once passed it (the nightly T2: the Ø10 rod's knurl stopped at 15 GB beside the 15 angle pairs).
static KNURLS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The B94.6 knurl on the 50 × 50 cylinder (as `knurl_feature_b94_on_a_cylinder`): `kind`, CP12, outer face, groove
/// depth 100 %, the tooth and helix angles given: the regeneration, its seconds.
fn knurl_b94(kind: &str, tooth_deg: f64, helix_deg: f64, size: Option<(f64, f64)>, pitch: &str) -> (RegenResult, f64) {
    let _one = KNURLS.lock().unwrap_or_else(|e| e.into_inner());
    const CYLINDER: &str = r#"
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 50) * millimeter, "radius" : 25 * millimeter });
    });
"#;
    // (`size`: (diameter, height) in mm, another cylinder than live's Ø50 × 50.)
    let cylinder = match size {
        Some((d, h)) => CYLINDER.replace("vector(0, 0, 50)", &format!("vector(0, 0, {h})")).replace("\"radius\" : 25 *", &format!("\"radius\" : {} *", d / 2.0)),
        None => CYLINDER.to_string(),
    };
    let src = format!("{}\n{cylinder}", include_str!("fs/knurl_b94.fs"));
    let fx = Fixture::new(&src);
    let opts = fx.opts();
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("testCylinder"), &fx.units).unwrap());
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    assert_ok(&r);
    let body = &r.context.bodies[0];
    let circles: Vec<Reference> = (0..body.edges.len())
        .filter(|&i| body.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|info| matches!(info.curve, noshape_kernel::Curve::Circle { .. })))
        .map(|i| Reference::Edge((*body.edges[i]).clone()))
        .collect();
    let mut f = ps.new_feature(&fx.ty("myFeature"), &fx.units).unwrap();
    f.params.set("edges", ParamValue::Query(circles));
    f.params.set("knurlType", ParamValue::Enum(kind.into()));
    f.params.set("knurlFace", ParamValue::Enum("OUTER".into()));
    f.params.set("pitchType", ParamValue::Enum("CIRCULAR".into()));
    f.params.set("circularPitch", ParamValue::Enum(pitch.into()));
    f.params.set("toothAngle", expr(&format!("{tooth_deg} deg")));
    f.params.set("toothHelixAngle", expr(&format!("{helix_deg} deg")));
    f.params.set("grooveDepthPercent", expr("100"));
    f.params.set("targets", ParamValue::Query(vec![Reference::Body(body.id.clone())]));
    ps.features.push(f);
    let t = std::time::Instant::now();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    (r, t.elapsed().as_secs_f64())
}

/// The B94.6 Diamond knurl at other tooth and helix angles (the feature takes helix angles to 45°): the user's 45° /
/// 45° failed with BOOLEAN_NON_MANIFOLD_RESULT after a long run (live builds it). Each valid, one part, and where live
/// gave them (behaviours request 1687, evVolume HIGH), its volume and faces (KNURL_ANGLES=tooth,helix: one pair).
#[test]
#[ignore = "T2: the B94.6 knurl at 15 angle pairs (minutes)"]
fn knurl_feature_b94_tooth_and_helix_angles() {
    // (Pair, live's volume HIGH and faces (behaviours requests 1615, 1687, 1696). At a 45° helix ours is 2-6 mm³
    // under live's, more as the tooth widens: the groove tools' (our sweep along the helix, one tool -7e-5 at 45/45;
    // core's handoff), the Boolean equal to OCCT's: 7e-5 there, 2e-5 else.)
    let live = [
        ((45.0, 45.0), 95473.38892212318, 17762),
        ((45.0, 15.0), 96086.47726993113, 4886),
        ((45.0, 30.0), 95888.32838357011, 10362),
        ((15.0, 45.0), 97200.35224978239, 17762),
        ((15.0, 15.0), 97450.39000708159, 4886),
        ((15.0, 30.0), 97371.0124256686, 10436),
        ((30.0, 45.0), 96306.30433672927, 17762),
        ((30.0, 15.0), 96759.8071716702, 4886),
        ((30.0, 30.0), 96614.97776611256, 10362),
        ((60.0, 45.0), 94699.07225153173, 17762),
        ((60.0, 15.0), 95418.11072688852, 4886),
        ((60.0, 30.0), 95181.49260243359, 10362),
        ((80.0, 45.0), 93788.57449669052, 17762),
        ((80.0, 15.0), 94531.74980655224, 4812),
        ((80.0, 30.0), 94271.83839349318, 10362),
    ];
    let pairs: Vec<(f64, f64)> = match std::env::var("KNURL_ANGLES") {
        Ok(v) => {
            let x: Vec<f64> = v.split(',').map(|a| a.trim().parse().unwrap()).collect();
            vec![(x[0], x[1])]
        }
        Err(_) => [45.0, 15.0, 30.0, 60.0, 80.0].iter().flat_map(|&t| [45.0, 15.0, 30.0].map(|h| (t, h))).collect(),
    };
    // (KNURL_SIZE=<diameter mm>,<height mm>: another cylinder; KNURL_PITCH=CP16 etc.)
    let size = std::env::var("KNURL_SIZE").ok().map(|v| {
        let x: Vec<f64> = v.split(',').map(|a| a.trim().parse().unwrap()).collect();
        (x[0], x[1])
    });
    let pitch = std::env::var("KNURL_PITCH").unwrap_or_else(|_| "CP12".into());
    let mut bad = Vec::new();
    for (tooth, helix) in pairs {
        let (r, took) = knurl_b94("DIAMOND", tooth, helix, size, &pitch);
        let errors: Vec<String> = r.display.features.iter().filter(|s| s.status == FeatureStatus::Error).map(|s| s.message.clone().unwrap_or_default()).collect();
        let b = r.context.bodies.first();
        let (v, faces, valid) = b.map_or((0.0, 0, false), |b| (b.shape.volume().unwrap_or(0.0) * 1e9, b.shape.count(noshape_kernel::ShapeType::Face), b.shape.is_valid()));
        eprintln!("knurl tooth {tooth}° helix {helix}°: {v:.3} mm³, {faces} faces, valid {valid}, {} parts, {took:.1} s, errors {errors:?}, noshape's Boolean declined {:?}", r.context.bodies.len(), noshape_kernel::last_rust_decline());
        if !errors.is_empty() || !valid || r.context.bodies.len() != 1 {
            bad.push(format!("tooth {tooth}° helix {helix}°: {errors:?}, valid {valid}, {} parts", r.context.bodies.len()));
        }
        let vtol = if helix == 45.0 { 7e-5 } else { 2e-5 };
        // (Live's values are Ø50 × 50's at 12 TPI: another size or pitch only has to be taken, valid, one part.)
        if std::env::var_os("KNURL_SIZE").is_none()
            && std::env::var_os("KNURL_PITCH").is_none()
            && let Some(&(_, live_v, live_faces)) = live.iter().find(|l| l.0 == (tooth, helix))
            && ((v - live_v).abs() > vtol * live_v || faces != live_faces)
        {
            bad.push(format!("tooth {tooth}° helix {helix}°: {v} mm³, {faces} faces; live {live_v} mm³, {live_faces} faces"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The B94.6 Diamond knurl at 30 TPI on a Ø10 × 71 rod, tooth 80°, helix 30° (OCCT runs out of memory on it): a ray
/// from a 0.2 mm triangle of the rod at the knurl's end crosses a groove's flank at the corner of a cell of its patch,
/// 0.0019 rad from the flank's end, where Newton's steps from the cell's middle find nothing (the triangle read as
/// inside the groove: "a non-manifold result"). Ours until live's values come (REQUESTS 11-03 17:20).
#[test]
#[ignore = "T2: a 74-groove knurl, about a minute"]
fn knurl_b94_at_30_tpi_on_a_10_mm_rod() {
    let (r, _) = knurl_b94("DIAMOND", 80.0, 30.0, Some((10.0, 71.0)), "CP30");
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1);
    let s = &r.context.bodies[0].shape;
    let v = s.volume().unwrap() * 1e9;
    assert!(s.is_valid() && (v - 5167.836).abs() <= 1e-6 * 5167.836, "valid {}, {v} mm³", s.is_valid());
    assert_eq!(s.count(noshape_kernel::ShapeType::Face), 17947);
}

/// The Feature Studio knurl "Printable ANSI/ASME B94.6 knurling" (the lead's
/// user, tests/fs/knurl_b94.fs) on a 50 × 50 cylinder: circular pitch 12 TPI,
/// tooth 80°, helix 30°, groove 100 %, Straight and Diamond. The Diamond's
/// subtract stopped at the old 4 GB memory budget and read "Selected tools
/// and targets do not intersect." (lead 10-30). Volume, faces, time and the
/// process's growth while it regenerates (KNURL=straight|diamond: one).
#[test]
#[ignore = "T2: the B94.6 knurl feature (minutes for the diamond)"]
fn knurl_feature_b94_on_a_cylinder() {
    const CYLINDER: &str = r#"
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 50) * millimeter, "radius" : 25 * millimeter });
    });
"#;
    let src = format!("{}\n{CYLINDER}", include_str!("fs/knurl_b94.fs"));
    let _one = KNURLS.lock().unwrap_or_else(|e| e.into_inner());
    let only = std::env::var("KNURL").ok();
    // Live (behaviours request 1615, evVolume at default accuracy): Straight 95877.733 mm³, 224 faces, 0.8 s;
    // Diamond 94271.838 mm³, 10362 faces, 49 s.
    for (kind, live_v, live_faces, tol) in [("STRAIGHT", 95877.73341313552, 224, 1e-5), ("DIAMOND", 94271.8383934932, 10362, 2e-5)] {
        if only.as_deref().is_some_and(|k| !k.eq_ignore_ascii_case(kind)) {
            continue;
        }
        let fx = Fixture::new(&src);
        let opts = fx.opts();
        let mut ps = PartStudio::new();
        ps.features.push(ps.new_feature(&fx.ty("testCylinder"), &fx.units).unwrap());
        let mut reg = Regenerator::new();
        let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
        assert_ok(&r);
        let body = &r.context.bodies[0];
        let circles: Vec<Reference> = (0..body.edges.len())
            .filter(|&i| body.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|info| matches!(info.curve, noshape_kernel::Curve::Circle { .. })))
            .map(|i| Reference::Edge((*body.edges[i]).clone()))
            .collect();
        assert_eq!(circles.len(), 2);
        let mut f = ps.new_feature(&fx.ty("myFeature"), &fx.units).unwrap();
        f.params.set("edges", ParamValue::Query(circles));
        f.params.set("knurlType", ParamValue::Enum(kind.into()));
        f.params.set("knurlFace", ParamValue::Enum("OUTER".into()));
        f.params.set("pitchType", ParamValue::Enum("CIRCULAR".into()));
        f.params.set("circularPitch", ParamValue::Enum("CP12".into()));
        f.params.set("toothAngle", expr("80 deg"));
        f.params.set("toothHelixAngle", expr("30 deg"));
        f.params.set("grooveDepthPercent", expr("100"));
        f.params.set("targets", ParamValue::Query(vec![Reference::Body(body.id.clone())]));
        ps.features.push(f);
        // The process's resident memory, sampled while the knurl regenerates.
        let rss = || std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok()).map_or(0, |p| p * 4096);
        let start = rss();
        // (NOSHAPE_FS_PROFILE=1: the knurl's slowest FeatureScript lines too.)
        let fs_profile = std::env::var_os("NOSHAPE_FS_PROFILE").is_some();
        custom::run::set_profiling(fs_profile);
        let done = std::sync::atomic::AtomicBool::new(false);
        let t = std::time::Instant::now();
        let (r, peak) = std::thread::scope(|s| {
            let sampler = s.spawn(|| {
                let mut peak = 0;
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    peak = peak.max(rss());
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                peak
            });
            let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            (r, sampler.join().unwrap())
        });
        let took = t.elapsed().as_secs_f64();
        assert_ok(&r);
        if fs_profile && let Some(o) = custom::run::output_of(ps.features[1].id) {
            let mut lines = o.line_times.clone();
            lines.sort_by_key(|l| std::cmp::Reverse(l.2));
            for (m, l, d) in lines.iter().take(40) {
                eprintln!("  {d:>10.2?} {m}:{l}");
            }
        }
        let b = &r.context.bodies[0];
        let (v, faces) = (b.shape.volume().unwrap() * 1e9, b.shape.count(noshape_kernel::ShapeType::Face));
        let growth = peak.saturating_sub(start) as f64 / (1u64 << 30) as f64;
        eprintln!("knurl {kind}: {v:.3} mm³, {faces} faces, {took:.1} s, grew {growth:.2} GB");
        // (Linux: /proc; other tests running beside it add theirs.) The
        // diamond's OCCT subtract of 148 helical grooves at the working scale
        // (mm): +4.45 GB (8.2 in metres; KNURL-MEMORY).
        if cfg!(target_os = "linux") {
            assert!(growth < 5.5, "knurl {kind}: the regeneration grew the process by {growth:.2} GB");
        }
        assert_eq!(r.context.bodies.len(), 1, "knurl {kind}");
        assert_eq!(faces, live_faces, "knurl {kind}: faces");
        assert!((v - live_v).abs() < tol * live_v, "knurl {kind}: {v} mm³, live {live_v}");
    }
}

/// How long a cancelled regeneration keeps its worker: the B94.6 knurl at 45° / 45° (the user's long one),
/// aborted after each of NOSHAPE_CANCEL_AT (seconds, default "0.5,1,2,4,8"); prints the time from the abort to
/// the regeneration's return.
#[test]
#[ignore = "T2 tool: cancel latency on the 45 / 45 knurl"]
fn knurl_cancel_latency_probe() {
    const CYLINDER: &str = r#"
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 50) * millimeter, "radius" : 25 * millimeter });
    });
"#;
    let src = format!("{}\n{CYLINDER}", include_str!("fs/knurl_b94.fs"));
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("testCylinder"), &fx.units).unwrap());
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &fx.opts());
    assert_ok(&r);
    let body = &r.context.bodies[0];
    let circles: Vec<Reference> = (0..body.edges.len())
        .filter(|&i| body.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|info| matches!(info.curve, noshape_kernel::Curve::Circle { .. })))
        .map(|i| Reference::Edge((*body.edges[i]).clone()))
        .collect();
    let mut f = ps.new_feature(&fx.ty("myFeature"), &fx.units).unwrap();
    f.params.set("edges", ParamValue::Query(circles));
    f.params.set("knurlType", ParamValue::Enum(std::env::var("KNURL").unwrap_or("DIAMOND".into())));
    f.params.set("knurlFace", ParamValue::Enum("OUTER".into()));
    f.params.set("pitchType", ParamValue::Enum("CIRCULAR".into()));
    f.params.set("circularPitch", ParamValue::Enum("CP12".into()));
    f.params.set("toothAngle", expr("45 deg"));
    f.params.set("toothHelixAngle", expr("45 deg"));
    f.params.set("grooveDepthPercent", expr("100"));
    f.params.set("targets", ParamValue::Query(vec![Reference::Body(body.id.clone())]));
    ps.features.push(f);
    let at: Vec<f64> = std::env::var("NOSHAPE_CANCEL_AT").unwrap_or("0.5,1,2,4,8".into()).split(',').filter_map(|x| x.trim().parse().ok()).collect();
    for t in at {
        let cancel = noshape_model::regen::RegenCancel::default();
        let mut opts = fx.opts();
        opts.cancel = Some(cancel.clone());
        let mut reg2 = Regenerator::new();
        let start = std::time::Instant::now();
        let (latency, cancelled) = std::thread::scope(|s| {
            let h = s.spawn(|| {
                let r = reg2.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
                (std::time::Instant::now(), r.cancelled)
            });
            std::thread::sleep(std::time::Duration::from_secs_f64(t));
            let aborted_at = std::time::Instant::now();
            cancel.abort();
            // NOSHAPE_CANCEL_STACKS=<ms> (1: 150): every thread's stack while the run is still going that long after
            // the abort.
            if let Some(ms) = std::env::var("NOSHAPE_CANCEL_STACKS").ok().and_then(|v| v.parse::<u64>().ok()) {
                let ms = if ms == 1 { 150 } else { ms };
                for _ in 0..3 {
                    std::thread::sleep(std::time::Duration::from_millis(ms));
                    if h.is_finished() {
                        break;
                    }
                    eprintln!("--- {:.0} ms after the abort:", aborted_at.elapsed().as_secs_f64() * 1e3);
                    dump_stacks();
                }
            }
            let (done, cancelled) = h.join().unwrap();
            (done.saturating_duration_since(aborted_at), cancelled)
        });
        eprintln!("cancel at {t:.2} s: stopped {:.0} ms later (cancelled {cancelled}, total {:.2} s)", latency.as_secs_f64() * 1e3, start.elapsed().as_secs_f64());
    }
}

/// A cancelled regeneration (the user's cancel, or a newer edit) stops a custom feature that runs long: the
/// interpreter and the feature's kernel calls see the cancel on the FeatureScript thread (the kernel's flag is
/// per thread; before, only the 60 s deadline stopped them). The run returns cancelled soon after the abort, and the
/// studio as it was before the edit regenerates as before.
#[test]
fn a_cancelled_custom_feature_stops_soon_and_the_studio_is_as_before() {
    const SRC: &str = r#"
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 10) * millimeter, "radius" : 5 * millimeter });
    });

annotation { "Feature Type Name" : "Spin" }
export const spin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(20, 0, 0) * millimeter, "topCenter" : vector(20, 0, 10) * millimeter, "radius" : 5 * millimeter });
        var n = 0;
        while (true)
        {
            n += 1;
        }
    });
"#;
    use std::time::{Duration, Instant};
    let fx = Fixture::new(&studio(SRC));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("testCylinder"), &fx.units).unwrap());
    let mut reg = Regenerator::new();
    let before = fx.regen(&mut reg, &ps);
    assert_ok(&before);
    let v0 = before.context.bodies[0].shape.volume().unwrap();
    // The edit: a feature that never ends.
    let mut edited = ps.clone();
    edited.features.push(edited.new_feature(&fx.ty("spin"), &fx.units).unwrap());
    let cancel = noshape_model::regen::RegenCancel::default();
    let mut opts = fx.opts();
    opts.cancel = Some(cancel.clone());
    let (latency, r) = std::thread::scope(|s| {
        let reg = &mut reg;
        let run = s.spawn(|| {
            let r = reg.regenerate(&edited, &ConfigValues::default(), &fx.units, &opts);
            (Instant::now(), r)
        });
        std::thread::sleep(Duration::from_millis(300));
        let at = Instant::now();
        cancel.abort();
        let (end, r) = run.join().unwrap();
        (end.saturating_duration_since(at), r)
    });
    assert!(r.cancelled && r.display.features.is_empty() && r.context.bodies.is_empty());
    // (~1 ms here; a generous bound for loaded CI machines. Timed: custom_features::knurl_cancel_latency_probe.)
    assert!(latency < Duration::from_secs(2), "stopped {latency:?} after the abort");
    let after = fx.regen(&mut reg, &ps);
    assert_ok(&after);
    assert_eq!(after.context.bodies.len(), 1);
    assert!((after.context.bodies[0].shape.volume().unwrap() - v0).abs() < 1e-15);
}

/// Every thread's backtrace (frames of noshape / OCCT), from a signal handler (a probe tool: not async-signal-safe).
/// Linux only (`syscall`, /proc): Windows doesn't link it.
#[cfg(not(target_os = "linux"))]
fn dump_stacks() {
    eprintln!("(thread stacks: Linux only)");
}

/// Every thread's raw backtrace (64 frames), from a signal handler (a probe tool; ~/agents/symbolize.py names them).
#[cfg(target_os = "linux")]
fn dump_stacks() {
    unsafe extern "C" {
        fn signal(sig: i32, handler: usize) -> usize;
        fn syscall(n: i64, ...) -> i64;
        fn getpid() -> i32;
        fn backtrace(buf: *mut *mut std::ffi::c_void, size: i32) -> i32;
        fn write(fd: i32, buf: *const u8, n: usize) -> isize;
    }
    // Raw frame addresses only, written without allocating (a thread stopped inside malloc deadlocked the formatted
    // backtrace); symbolize with addr2line -e <exe> against the BASE line.
    extern "C" fn on_signal(_: i32) {
        let mut frames = [std::ptr::null_mut(); 64];
        let n = unsafe { backtrace(frames.as_mut_ptr(), 64) }.max(0) as usize;
        let mut buf = [0u8; 64 * 20 + 40];
        let mut k = 0;
        let mut put = |b: u8| {
            if k < buf.len() {
                buf[k] = b;
                k += 1;
            }
        };
        let tid = unsafe { syscall(186) } as u64;
        for b in b"T " {
            put(*b);
        }
        let mut digits = [0u8; 20];
        let (mut d, mut v) = (0, tid);
        loop {
            digits[d] = b'0' + (v % 10) as u8;
            d += 1;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        while d > 0 {
            d -= 1;
            put(digits[d]);
        }
        put(b':');
        for f in frames.iter().take(n) {
            put(b' ');
            let a = *f as u64;
            for sh in (0..16).rev() {
                put(b"0123456789abcdef"[((a >> (sh * 4)) & 15) as usize]);
            }
        }
        put(b'\n');
        unsafe { write(2, buf.as_ptr(), k) };
    }
    unsafe {
        // (backtrace's first call loads libgcc: done here, not in the handler.)
        let mut warm = [std::ptr::null_mut(); 4];
        backtrace(warm.as_mut_ptr(), 4);
        let exe = std::fs::read_link("/proc/self/exe").unwrap_or_default();
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        if let Some(l) = maps.lines().find(|l| l.ends_with(&*exe.to_string_lossy())) {
            eprintln!("BASE {} {}", l.split('-').next().unwrap_or("0"), exe.display());
        }
        signal(12, on_signal as *const () as usize);
        let pid = getpid();
        for e in std::fs::read_dir("/proc/self/task").unwrap().flatten() {
            if let Ok(tid) = e.file_name().to_string_lossy().parse::<i64>() {
                syscall(234, pid as i64, tid, 12i64);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
    }
}

const HANDLES: &str = r#"
annotation { "Feature Type Name" : "Handles", "Editing Logic Function" : "handlesLogic", "Manipulator Change Function" : "handlesManipulated" }
export const handles = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Length" }
        isLength(definition.len, LENGTH_BOUNDS);
        annotation { "Name" : "Touched", "Default" : false }
        definition.touched is boolean;
    }
    {
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * definition.len });
        addManipulators(context, id, { "lengthArrow" : linearManipulator({ "base" : vector(0, 0, 0) * meter, "direction" : vector(0, 0, 1), "offset" : definition.len, "primaryParameterId" : "len" }) });
    });

export function handlesLogic(context is Context, id is Id, oldDefinition is map, definition is map) returns map
{
    definition.touched = true;
    return definition;
}

export function handlesManipulated(context is Context, definition is map, newManipulators is map) returns map
{
    definition.len = abs(newManipulators["lengthArrow"].offset);
    return definition;
}
"#;

/// A custom feature's own "Editing Logic Function" and "Manipulator Change Function" run as std's do (audit-part-
/// studio M15): its `addManipulators` arrow reaches the feature state, a drag to 40 mm sets Length through its change
/// function, and its editing logic answers a dialog edit.
#[test]
fn custom_feature_manipulators_and_editing_logic_run() {
    let fx = Fixture::new(&studio(HANDLES));
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("handles"), &fx.units).expect("custom feature type is registered");
    f.params.set("len", expr("20 mm"));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let f = &ps.features[0];
    let state = r.display.feature_state(f.id).expect("state");
    let [(key, m)] = state.manipulators.as_slice() else { panic!("one manipulator: {:?}", state.manipulators) };
    let noshape_model::display::FeatureManipulator::Linear { offset, primary, .. } = m else { panic!("a length arrow: {m:?}") };
    assert!((offset - 0.02).abs() < 1e-12 && primary.as_deref() == Some("len"), "{m:?}");
    let mut moved = m.clone();
    if let noshape_model::display::FeatureManipulator::Linear { offset, .. } = &mut moved {
        *offset = 0.04;
    }
    let before = noshape_model::regen::context::Context::default();
    let changed = custom::std_feature::manipulator_change_in(before.clone(), &f.type_id, f.id, &f.name, &fx.units, &f.params, key, &moved).expect("its change function ran");
    let len = match changed.get("len") {
        Some(ParamValue::Expr(e)) => noshape_units::evaluate_as(&e.text, noshape_units::Dim::LENGTH, &fx.units, &noshape_units::EmptyScope).unwrap().value,
        other => panic!("len: {other:?}"),
    };
    assert!((len - 0.04).abs() < 1e-12, "{changed:?}");
    assert!(custom::std_feature::has_editing_logic(&f.type_id));
    let mut edited = f.params.clone();
    edited.set("len", expr("30 mm"));
    let len = ["len".to_string()];
    // Without `isCreating` Onshape calls it only while the feature is created.
    assert!(custom::std_feature::editing_logic_in(before.clone(), &f.type_id, f.id, &f.name, &fx.units, &f.params, &edited, &len, false).is_none());
    let logic = custom::std_feature::editing_logic_in(before, &f.type_id, f.id, &f.name, &fx.units, &f.params, &edited, &len, true).expect("its editing logic ran");
    assert_eq!(logic.get("touched"), Some(&ParamValue::Bool(true)), "{logic:?}");
}

const PLANE_RIBS: &str = r#"
annotation { "Feature Type Name" : "Plane ribs" }
export const planeRibs = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCylinder(context, id + "cyl", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 30) * millimeter, "radius" : 10 * millimeter });
        const side = qGeometry(qCreatedBy(id + "cyl", EntityType.FACE), GeometryType.CYLINDER);
        for (var i = 0; i < 3; i += 1)
        {
            const sub = id + ("rib" ~ i);
            const planeId = sub + "plane";
            const cutId = sub + "cut";
            opPlane(context, planeId, { "plane" : plane(vector(0, 0, 5 + 10 * i) * millimeter, vector(0, 0, 1)) });
            opIntersectFaces(context, cutId, { "tools" : qCreatedBy(planeId, EntityType.FACE), "targets" : side });
            if (size(evaluateQuery(context, qCreatedBy(planeId, EntityType.BODY))) != 1)
                throw regenError("qCreatedBy(plane, BODY) should find the plane");
            opDeleteBodies(context, sub + "delcut", { "entities" : qUnion([qCreatedBy(cutId, EntityType.BODY), qCreatedBy(planeId, EntityType.BODY)]) });
        }
    });
"#;

/// The user's "Y Ribs on Faces" (11-02): construction planes an operation makes (opPlane) are its bodies:
/// qCreatedBy(plane id, BODY) finds each and opDeleteBodies deletes it, so none is left in the graphics (live: none).
#[test]
fn op_plane_bodies_are_deleted_by_op_delete_bodies() {
    let fx = Fixture::new(&studio(PLANE_RIBS));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("planeRibs"), &fx.units).expect("custom feature type is registered");
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    assert!(r.context.planes.is_empty(), "planes left: {:?}", r.context.planes.iter().map(|p| (&p.reference, &p.name)).collect::<Vec<_>>());
    assert_eq!(r.context.bodies.len(), 1, "the cylinder only (the cut curves deleted)");
    assert!(r.display.planes.iter().all(|p| !matches!(p.reference, Reference::FeaturePlane(_))), "no construction plane drawn");
}

const LEAVE_PLANES: &str = r#"
annotation { "Feature Type Name" : "Leave planes" }
export const leavePlanes = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        opPlane(context, id + "p1", { "plane" : plane(vector(0, 0, 10) * millimeter, vector(0, 0, 1)) });
        opPlane(context, id + "p2", { "plane" : plane(vector(0, 0, 20) * millimeter, vector(0, 0, 1)) });
        if (size(evaluateQuery(context, qCreatedBy(id + "p2", EntityType.BODY))) != 1)
            throw regenError("qCreatedBy(p2, BODY) should find its plane");
    });
"#;

/// Live 11-02: the planes a feature leaves are its own, "Plane 1" and "Plane 2" (listed under it), hidden with the
/// feature or one by one.
#[test]
fn a_features_planes_are_its_own_and_hide_alone_or_with_it() {
    let fx = Fixture::new(&studio(LEAVE_PLANES));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("leavePlanes"), &fx.units).expect("custom feature type is registered");
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let planes = |r: &RegenResult| r.display.planes.iter().filter(|p| matches!(p.reference, Reference::ConstructionPlane { .. })).map(|p| (p.reference.clone(), p.name.clone(), p.hidden)).collect::<Vec<_>>();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let (p1, p2) = (Reference::ConstructionPlane { feature: fid, index: 0 }, Reference::ConstructionPlane { feature: fid, index: 1 });
    assert_eq!(planes(&r), [(p1.clone(), "Plane 1".to_string(), false), (p2.clone(), "Plane 2".to_string(), false)]);
    ps.hidden_defaults.push(p1.clone());
    let r = fx.regen(&mut reg, &ps);
    assert_eq!(planes(&r).iter().map(|p| p.2).collect::<Vec<_>>(), [true, false], "Plane 1 alone");
    ps.hidden_defaults.clear();
    ps.features[0].hidden = true;
    let r = fx.regen(&mut reg, &ps);
    assert_eq!(planes(&r).iter().map(|p| p.2).collect::<Vec<_>>(), [true, true], "with the feature");
}

/// The user's "Y Ribs on Faces" (11-02, tests/fs/yribs.fs) on a Ø20 × 20 mm cylinder's outer face, no direction (the
/// cylinder's axis): the ribs build and fuse into the part, and none of the cutting planes it deletes is left.
#[test]
pub(crate) fn y_ribs_on_a_cylinder_leave_no_planes() {
    let source = format!(
        "{}\n{}",
        include_str!("fs/yribs.fs"),
        r#"
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCylinder(context, id + "cyl", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 20) * millimeter, "radius" : 10 * millimeter });
    });
"#
    );
    let fx = Fixture::new(&source);
    let mut ps = PartStudio::new();
    let cyl = ps.new_feature(&fx.ty("testCylinder"), &fx.units).expect("cylinder feature");
    ps.features.push(cyl);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let body = &r.context.bodies[0];
    let v0 = body.shape.volume().unwrap();
    let side = body.shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).expect("the outer face");
    let face = Reference::Face((*body.faces[side]).clone());
    let mut ribs = ps.new_feature(&fx.ty("yRibsOnFaces"), &fx.units).expect("Y Ribs type");
    ribs.params.set("faces", ParamValue::Query(vec![face]));
    ps.features.push(ribs);
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    assert!(r.context.planes.is_empty(), "planes left: {:?}", r.context.planes.iter().map(|p| (&p.reference, &p.name)).collect::<Vec<_>>());
    assert!(r.display.planes.iter().all(|p| matches!(p.reference, Reference::Plane(_))), "only the default planes drawn");
    assert_eq!(r.context.bodies.len(), 1, "the ribs fused into the part");
    let v1 = r.context.bodies[0].shape.volume().unwrap();
    // 1.6 mm ribs at a 2.2 mm pitch: 9 along 20 mm, each half buried, about π·1.6²/8 · 2π·10 mm³ outside.
    assert!(v1 > v0 * 1.05, "ribs added: {v0} -> {v1}");
}

/// T2 tool: the first FeatureScript regeneration of a process (the standard library compiled), sampled into
/// NOSHAPE_SAMPLE_OUT, with its time; then the same regeneration warm.
#[test]
#[ignore = "T2 tool: NOSHAPE_SAMPLE_OUT"]
fn fs_cold_start_profile() {
    let out = std::env::var("NOSHAPE_SAMPLE_OUT").unwrap_or_else(|_| "/tmp/fs-cold.txt".into());
    let t = std::time::Instant::now();
    let (fx, ps) = crate::sampler::sample(std::path::Path::new(&out), || {
        let fx = Fixture::new(&studio(BLOCK));
        let mut ps = PartStudio::new();
        let f = ps.new_feature(&fx.ty("block"), &fx.units).unwrap();
        ps.features.push(f);
        assert_ok(&fx.regen(&mut Regenerator::new(), &ps));
        (fx, ps)
    });
    let cold = t.elapsed();
    let t = std::time::Instant::now();
    assert_ok(&fx.regen(&mut Regenerator::new(), &ps));
    eprintln!("fs cold start: {cold:.2?}, warm regeneration {:.2?}", t.elapsed());
}

/// T2 tool: warm FeatureScript-driven regenerations sampled into NOSHAPE_SAMPLE_OUT (Y Ribs on a cylinder, the ops
/// harness): each run once to warm up, then sampled, with its time.
#[test]
#[ignore = "T2 tool: NOSHAPE_SAMPLE_OUT"]
fn fs_warm_profile() {
    let out = std::env::var("NOSHAPE_SAMPLE_OUT").unwrap_or_else(|_| "/tmp/fs-warm.txt".into());
    y_ribs_on_a_cylinder_leave_no_planes();
    ops_and_evaluations_run_in_custom_features();
    let t = std::time::Instant::now();
    crate::sampler::sample(std::path::Path::new(&out), || {
        y_ribs_on_a_cylinder_leave_no_planes();
        ops_and_evaluations_run_in_custom_features();
    });
    eprintln!("fs warm: {:.2?}", t.elapsed());
}

/// A public custom feature's run against live's: what, its parameters, live's two figures (a volume band, or two
/// parts' volumes), live's faces.
type LiveCase<'a> = (&'a str, &'a [(&'a str, ParamValue)], [f64; 2], usize);

/// Onshape's public "Spur Gear" custom feature (live 1830; its source in /root/parity/featurescript/spur-gear or
/// NOSHAPE_PARITY_FS, not in the repo): defaults, then 40 teeth, module 2 mm, depth 10 mm, a Ø8 mm centre hole; live's volume bands and faces.
#[test]
#[ignore = "T2: needs /root/parity/featurescript"]
fn public_spur_gear_as_live() {
    let dir = std::env::var("NOSHAPE_PARITY_FS").unwrap_or_else(|_| "/root/parity/featurescript".into());
    let Ok(src) = std::fs::read_to_string(format!("{dir}/spur-gear/Spur_gear_Feature_Studio.fs")) else { return };
    let mut doc = Document::new();
    // Its icon and image elements as file tabs, the imports pointed at them (as the document translator does).
    let mut src = src;
    // (SPUR_RADIUS=<mm>: live's root fillet instead of the sketch's, to tell the sketch from the features.)
    let forced = std::env::var("SPUR_RADIUS").ok();
    if let Some(r) = &forced {
        src = src.replace("        opFillet(context, id + \"fillet\", {\n                    \"entities\" : filletEdges,", &format!("        rootFilletRadius = {r} * millimeter;\n        opFillet(context, id + \"fillet\", {{\n                    \"entities\" : filletEdges,"));
    }
    if std::env::var_os("SPUR_PRINT").is_some() {
        src = src.replace("        opFillet(context, id + \"fillet\", {\n                    \"entities\" : filletEdges,", "        println(\"root fillet radius \" ~ toString(rootFilletRadius) ~ \" edges \" ~ size(evaluateQuery(context, filletEdges)));\n        opFillet(context, id + \"fillet\", {\n                    \"entities\" : filletEdges,");
    }
    for (element, name) in [("84e649fcf78ef2cf627fcf5e", "icon.png"), ("043497848f0f1de8551a633b", "image.png")] {
        let file = doc.add_tab(name, TabContent::File(noshape_model::file_tab::FileTab::new(name, b"\x89PNG", 0)));
        src = src.replace(element, &file.to_string());
    }
    let tab = doc.add_tab("Spur gear Feature Studio", TabContent::FeatureStudio(FeatureStudio::new(&src)));
    let scripts = DocumentScripts::from_document(&doc);
    for (_, name, c) in scripts.studios() {
        assert!(!c.has_errors(), "{name}: {:?}", c.diagnostics);
    }
    let units = UnitPrefs::default();
    let opts = RegenOptions { custom_features: Some(scripts.clone()), ..Default::default() };
    // (live: defaults 2418.047787 mm³ [2416.588367, 2419.507207], 152 faces, root fillets r 0.378848 mm; changed
    // 4045.886707 [4029.017193, 4062.756220], 203 faces, root fillets r 0.166393 mm)
    let cases: [LiveCase; 2] = [
        ("defaults", &[], [2416.588367, 2419.507207], 152),
        ("changed", &[("numTeeth", expr("40")), ("module", expr("2 mm")), ("gearDepth", expr("10 mm")), ("centerHole", ParamValue::Bool(true)), ("centerHoleDia", expr("8 mm"))], [4029.017193, 4062.756220], 203),
    ];
    for (what, params, band, faces) in cases {
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature(&custom::type_id(tab, "SpurGear"), &units).unwrap();
        for (k, v) in params {
            f.params.set(k, v.clone());
        }
        ps.features.push(f);
        let t = std::time::Instant::now();
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        assert_ok(&r);
        let v = total_volume(&r) * 1e9;
        let n: usize = r.context.bodies.iter().map(|b| b.shape.faces().len()).sum();
        println!("spur gear {what}: {v:.6} mm3 (live {band:?}), {n} faces (live {faces}), {} parts {:?}, {ms:.0} ms", r.context.bodies.len(), r.display.bodies.iter().map(|b| b.name.clone()).collect::<Vec<_>>());
        let mut kinds: std::collections::BTreeMap<String, (usize, f64)> = Default::default();
        for f in r.context.bodies.iter().flat_map(|b| b.shape.faces()) {
            let k: String = format!("{:?}", f.face_surface().ok()).chars().take(12).collect();
            let e = kinds.entry(k).or_default();
            e.0 += 1;
            e.1 += f.area().unwrap_or(0.0) * 1e6;
        }
        println!("  faces by type (count, mm2): {kinds:?}");
        for o in custom::run::outputs().values() {
            print!("{}", o.output);
        }
        assert!(forced.is_some() || (v >= band[0] && v <= band[1] && n == faces), "{what}: {v} mm3, {n} faces");
    }
}

/// An older Feature Studio (Onshape's public Spur Gear is at 1576) imports a file tab (its icon): the imported element
/// has no version to be newer than it. A cap query without an entity type is every cap entity (2 faces, 8 edges, 8
/// vertices of an extruded square), so qNonCapEntity's edges are the 4 along the extrude (the gear's root fillet).
#[test]
fn older_studios_import_files_and_non_cap_edges_leave_the_caps() {
    let mut doc = Document::new();
    let img = doc.add_tab("icon.png", TabContent::File(noshape_model::file_tab::FileTab::new("icon.png", b"\x89PNG", 0)));
    let src = format!(
        "FeatureScript 1576;\nimport(path : \"onshape/std/geometry.fs\", version : \"1576.0\");\nicon::import(path : \"{img}\", version : \"0\");\n{}",
        r#"
annotation { "Feature Type Name" : "Caps", "Icon" : icon::BLOB_DATA }
export const caps = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        const sketch = newSketchOnPlane(context, id + "sk", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skRectangle(sketch, "r", { "firstCorner" : vector(0, 0) * meter, "secondCorner" : vector(0.01, 0.01) * meter });
        skSolve(sketch);
        opExtrude(context, id + "ex", { "entities" : qSketchRegion(id + "sk"), "direction" : vector(0, 0, 1), "endBound" : BoundingType.BLIND, "endDepth" : 0.01 * meter });
        println(size(evaluateQuery(context, qNonCapEntity(id + "ex", EntityType.EDGE))));
        println(size(evaluateQuery(context, qCapEntity(id + "ex", CapType.EITHER))));
    });
"#
    );
    let fs = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(&src)));
    let scripts = DocumentScripts::from_document(&doc);
    let compiled = scripts.studios().find(|(t, _, _)| *t == fs).unwrap().2.clone();
    assert!(!compiled.has_errors(), "{:?}", compiled.diagnostics);
    let units = UnitPrefs::default();
    let mut host = PartStudio::new();
    let f = host.new_feature(&custom::type_id(fs, "caps"), &units).unwrap();
    let fid = f.id;
    host.features.push(f);
    let opts = RegenOptions { custom_features: Some(scripts), ..Default::default() };
    let r = Regenerator::new().regenerate(&host, &ConfigValues::default(), &units, &opts);
    assert_ok(&r);
    assert_eq!(custom::run::output_of(fid).unwrap().output, "4\n18\n");
}

/// A public custom feature's Feature Studios (live 1830's folder: the main `.fs` and its `import_<doc8>_<element8>.fs`
/// imports) as tabs of one document, each import pointed at its tab (as the document translator does); the main
/// studio's tab and the document.
fn public_feature_document(dir: &str, main: &str) -> Option<(Document, noshape_model::TabId)> {
    let mut sources: Vec<(String, String)> = Vec::new();
    for e in std::fs::read_dir(dir).ok()? {
        let p = e.ok()?.path();
        let name = p.file_name()?.to_string_lossy().to_string();
        if name.ends_with(".fs") && (name == main || name.starts_with("import_")) {
            sources.push((name, std::fs::read_to_string(&p).ok()?));
        }
    }
    let mut doc = Document::new();
    let tabs: Vec<(String, noshape_model::TabId)> = sources.iter().map(|(n, _)| (n.clone(), doc.add_tab(n, TabContent::FeatureStudio(FeatureStudio::new(""))))).collect();
    // Imports of no fetched Feature Studio are its icons and images: file tabs.
    let elements: Vec<&str> = tabs.iter().filter_map(|(n, _)| n.strip_prefix("import_").and_then(|r| r.split('_').nth(1)).map(|e| e.trim_end_matches(".fs"))).collect();
    let mut files: Vec<(String, noshape_model::TabId)> = Vec::new();
    for (_, src) in &sources {
        for (i, _) in src.match_indices("path : \"") {
            let rest = &src[i + 8..];
            let path = &rest[..rest.find('"').unwrap_or(0)];
            let last = path.rsplit('/').next().unwrap_or(path);
            if !path.starts_with("onshape/") && !elements.iter().any(|e| last.starts_with(e)) && !files.iter().any(|(p, _)| p == path) {
                files.push((path.to_string(), doc.add_tab("icon.png", TabContent::File(noshape_model::file_tab::FileTab::new("icon.png", b"\x89PNG", 0)))));
            }
        }
    }
    let mut main_tab = None;
    for ((name, src), (_, tab)) in sources.iter().zip(&tabs) {
        // `import(path : "<doc>/<workspace>/<element>"` or `"<element>"`: the element's tab.
        let mut out = src.clone();
        for (other, t) in &tabs {
            let Some(element) = other.strip_prefix("import_").and_then(|r| r.split('_').nth(1)).map(|e| e.trim_end_matches(".fs")) else { continue };
            for (i, _) in src.match_indices("path : \"") {
                let rest = &src[i + 8..];
                let path = &rest[..rest.find('"').unwrap_or(0)];
                if path.rsplit('/').next().is_some_and(|last| last.starts_with(element)) {
                    out = out.replace(&format!("path : \"{path}\""), &format!("path : \"{t}\""));
                }
            }
        }
        for (path, t) in &files {
            out = out.replace(&format!("path : \"{path}\""), &format!("path : \"{t}\""));
        }
        if let Some(TabContent::FeatureStudio(f)) = doc.tab_mut(*tab).map(|t| &mut t.content) {
            f.source = out;
        }
        if name == main {
            main_tab = Some(*tab);
        }
    }
    Some((doc, main_tab?))
}

/// "Fillet/Chamfer Everything" (public, live 1830) on a 40 × 30 × 10 mm block: its defaults (fillet 5 mm) and a 2 mm
/// chamfer; live's volume bands and faces.
#[test]
#[ignore = "T2: needs /root/parity/featurescript"]
fn public_fillet_everything_as_live() {
    let dir = std::env::var("NOSHAPE_PARITY_FS").unwrap_or_else(|_| "/root/parity/featurescript".into());
    let Some((mut doc, tab)) = public_feature_document(&format!("{dir}/fillet-everything"), "filletChamferEverything.fs.fs") else { return };
    let block = doc.add_tab("Block", TabContent::FeatureStudio(FeatureStudio::new(&studio(
        r#"
annotation { "Feature Type Name" : "Block" }
export const block = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCuboid(context, id + "b", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(40, 30, 10) * millimeter });
    });
"#,
    ))));
    let scripts = DocumentScripts::from_document(&doc);
    for (_, name, c) in scripts.studios() {
        assert!(!c.has_errors(), "{name}: {:?}", c.diagnostics);
    }
    let units = UnitPrefs::default();
    let opts = RegenOptions { custom_features: Some(scripts.clone()), ..Default::default() };
    let cases: [LiveCase; 2] = [
        ("defaults", &[], [10450.111593, 10451.067592], 10),
        ("chamfer 2 mm", &[("feature", ParamValue::Enum("CHAMFER".into())), ("width", expr("2 mm"))], [11402.160060, 11403.173274], 26),
    ];
    for (what, params, band, faces) in cases {
        let mut ps = PartStudio::new();
        ps.features.push(ps.new_feature(&custom::type_id(block, "block"), &units).unwrap());
        let mut f = ps.new_feature(&custom::type_id(tab, "filletEverything"), &units).unwrap();
        for (k, v) in params {
            f.params.set(k, v.clone());
        }
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
        assert_ok(&r);
        let v = total_volume(&r) * 1e9;
        let n: usize = r.context.bodies.iter().map(|b| b.shape.faces().len()).sum();
        println!("fillet everything {what}: {v:.6} mm3 (live {band:?}), {n} faces (live {faces})");
        // (The defaults' R5 is a full round on the 10 mm block: live's 4 corners are one face each, ours two
        // spheres: TICKETS FULL-ROUND-CORNER-SPHERES.)
        assert!(v >= band[0] && v <= band[1] && n == faces, "{what}: {v} mm3, {n} faces");
    }
}

/// "FeatureScript Laser Joint" (public, live 1830): a 100 × 50 × 5 mm base on Top and a 100 × 5 × 50 tab standing in
/// it; defaults (3 pins), then 5 pins with Ø1 mm overcuts; live's volumes and faces of both parts.
#[test]
#[ignore = "T2: needs /root/parity/featurescript"]
fn public_laser_joint_as_live() {
    let dir = std::env::var("NOSHAPE_PARITY_FS").unwrap_or_else(|_| "/root/parity/featurescript".into());
    let Some((mut doc, tab)) = public_feature_document(&format!("{dir}/laser-joint"), "Laser_Joint.fs") else { return };
    if std::env::var_os("LASER_PRINT").is_some()
        && let Some(TabContent::FeatureStudio(f)) = doc.tab_mut(tab).map(|t| &mut t.content)
    {
        f.source = f.source.replace("    if (definition.overcut)\n    {\n        if (size(evaluateQuery(context, tabGeometry.edges)) > 0)", "    println(\"tab edges \" ~ size(evaluateQuery(context, tabGeometry.edges)) ~ \", base edges \" ~ size(evaluateQuery(context, baseGeometry.edges)));\n    if (definition.overcut)\n    {\n        if (size(evaluateQuery(context, tabGeometry.edges)) > 0)");
    }
    let plates = doc.add_tab("Plates", TabContent::FeatureStudio(FeatureStudio::new(&studio(
        r#"
annotation { "Feature Type Name" : "Plates" }
export const plates = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCuboid(context, id + "base", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(100, 50, 5) * millimeter });
        fCuboid(context, id + "tab", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(100, 5, 50) * millimeter });
    });
"#,
    ))));
    let scripts = DocumentScripts::from_document(&doc);
    for (_, name, c) in scripts.studios() {
        assert!(!c.has_errors(), "{name}: {:?}", c.diagnostics);
    }
    let units = UnitPrefs::default();
    let opts = RegenOptions { custom_features: Some(scripts.clone()), ..Default::default() };
    // (live: [base, tab] volumes in mm³ and faces each)
    let cases: [LiveCase; 2] = [
        ("defaults", &[], [23499.999999999956, 24000.00000000001], 14),
        ("5 pins, overcuts", &[("numPins", expr("5")), ("overcut", ParamValue::Bool(true))], [23605.403147843117, 23883.18092562094], 30),
    ];
    for (what, params, want, faces) in cases {
        let mut ps = PartStudio::new();
        ps.features.push(ps.new_feature(&custom::type_id(plates, "plates"), &units).unwrap());
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
        assert_ok(&r);
        let (base, tab_body) = (r.context.bodies[0].id.clone(), r.context.bodies[1].id.clone());
        let mut f = ps.new_feature(&custom::type_id(tab, "laserJoint"), &units).unwrap();
        f.params.set("tab", ParamValue::Query(vec![Reference::Body(tab_body)]));
        f.params.set("base", ParamValue::Query(vec![Reference::Body(base)]));
        for (k, v) in params {
            f.params.set(k, v.clone());
        }
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
        for o in custom::run::outputs().values() {
            print!("{}", o.output);
        }
        assert_ok(&r);
        let got: Vec<(f64, usize)> = r.context.bodies.iter().map(|b| (b.shape.volume().unwrap() * 1e9, b.shape.faces().len())).collect();
        println!("laser joint {what}: {got:?} (live {want:?}, {faces} faces each)");
        assert!(got.len() == 2 && got.iter().zip(want).all(|((v, n), w)| (v - w).abs() < 1e-6 * w && *n == faces), "{what}: {got:?}");
    }
}

/// What a Boolean subtraction creates (std rib.fs and boolean.fs read qCreatedBy(<the Boolean>, FACE / EDGE); the
/// public Laser Joint finds its corner overcuts' edges so, live 1830): the tools' faces in its result and their edges.
/// A notch through a block's edge: its 3 walls, their 10 edges (2 concave) and 8 vertices, as live 1845.
#[test]
fn a_subtraction_creates_its_tools_faces() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Notch" }
export const notch = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(100, 50, 5) * millimeter });
        fCuboid(context, id + "b", { "corner1" : vector(40, -1, -1) * millimeter, "corner2" : vector(60, 10, 6) * millimeter });
        opBoolean(context, id + "sub", { "tools" : qCreatedBy(id + "b", EntityType.BODY), "targets" : qCreatedBy(id + "a", EntityType.BODY), "operationType" : BooleanOperationType.SUBTRACTION });
        const created = qCreatedBy(id + "sub", EntityType.EDGE);
        const owned = qOwnedByBody(created, qCreatedBy(id + "a", EntityType.BODY));
        println("created " ~ size(evaluateQuery(context, created)) ~ ", on the block " ~ size(evaluateQuery(context, owned)));
        var concave = 0;
        for (var e in evaluateQuery(context, owned))
            if (evEdgeConvexity(context, { "edge" : e }) == EdgeConvexityType.CONCAVE)
                concave += 1;
        println("concave " ~ concave ~ ", faces created " ~ size(evaluateQuery(context, qCreatedBy(id + "sub", EntityType.FACE))));
        println("vertices " ~ size(evaluateQuery(context, qCreatedBy(id + "sub", EntityType.VERTEX))) ~ ", the tool's faces " ~ size(evaluateQuery(context, qCreatedBy(id + "b", EntityType.FACE))) ~ ", the block's " ~ size(evaluateQuery(context, qCreatedBy(id + "a", EntityType.FACE))));
    });
"#,
    );
    let mut doc = Document::new();
    let fs = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(&src)));
    let scripts = DocumentScripts::from_document(&doc);
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&custom::type_id(fs, "notch"), &units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions { custom_features: Some(scripts), ..Default::default() });
    assert_ok(&r);
    // (live 1845: 10 edges, 2 concave, 3 faces, 8 vertices; the tool's faces 0, the block's 7)
    assert_eq!(custom::run::output_of(fid).unwrap().output, "created 10, on the block 10\nconcave 2, faces created 3\nvertices 8, the tool's faces 0, the block's 7\n");
}

/// A union of tools keeps the first in the query's order, whichever was made first (live qa5: the first-picked tool
/// survives; std Jog's compose union keeps its fixed side, the moving piece's query then finds nothing: c2-sm-jog-panel's
/// Jog 3). A sheet opDeleteFace leaves in pieces keeps its attributes on each (std Jog's fixed side is the model after).
#[test]
fn a_union_keeps_its_first_tool_and_pieces_keep_their_attributes() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Order" }
export const order = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(10, 10, 10) * millimeter });
        fCuboid(context, id + "b", { "corner1" : vector(5, 0, 0) * millimeter, "corner2" : vector(15, 10, 10) * millimeter });
        const a = evaluateQuery(context, qCreatedBy(id + "a", EntityType.BODY));
        const b = evaluateQuery(context, qCreatedBy(id + "b", EntityType.BODY));
        opBoolean(context, id + "union", { "tools" : qUnion([b[0], a[0]]), "operationType" : BooleanOperationType.UNION });
        println("a " ~ size(evaluateQuery(context, a[0])) ~ ", b " ~ size(evaluateQuery(context, b[0])));
        fCuboid(context, id + "c", { "corner1" : vector(30, 0, 0) * millimeter, "corner2" : vector(40, 10, 10) * millimeter });
        const faces = qCreatedBy(id + "c", EntityType.FACE);
        opExtractSurface(context, id + "sheet", { "faces" : qUnion([qContainsPoint(faces, vector(35, 5, 10) * millimeter), qContainsPoint(faces, vector(35, 5, 0) * millimeter), qContainsPoint(faces, vector(40, 5, 5) * millimeter)]) });
        const sheet = qCreatedBy(id + "sheet", EntityType.BODY);
        setAttribute(context, { "entities" : sheet, "attribute" : "kept" });
        opDeleteFace(context, id + "split", { "deleteFaces" : qContainsPoint(qOwnedByBody(sheet, EntityType.FACE), vector(40, 5, 5) * millimeter), "includeFillet" : false, "capVoid" : false, "leaveOpen" : true });
        var kept = 0;
        const pieces = evaluateQuery(context, qConstructionFilter(qBodyType(qEverything(EntityType.BODY), BodyType.SHEET), ConstructionObject.NO));
        for (var p in pieces)
            kept += size(getAttributes(context, { "entities" : p, "attributePattern" : "kept" }));
        println("pieces " ~ size(pieces) ~ ", with the attribute " ~ kept);
    });
"#,
    );
    let mut doc = Document::new();
    let fs = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(&src)));
    let scripts = DocumentScripts::from_document(&doc);
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&custom::type_id(fs, "order"), &units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions { custom_features: Some(scripts), ..Default::default() });
    assert_ok(&r);
    assert_eq!(custom::run::output_of(fid).unwrap().output, "a 0, b 1\npieces 2, with the attribute 2\n");
}

/// evEdgeConvexity on every edge of a block with rounded corners, a pocket, a boss and a through hole: its outer edges,
/// the rounds' ends, the pocket's rim and the boss' top convex; the pocket's walls and floor and the boss' foot concave;
/// the rounds' sides smooth (cf-lighten's Lighten picks its shelled tools' edges so).
#[test]
fn edge_convexity_of_a_pocketed_block() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Kinds" }
export const kinds = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(100, 60, 20) * millimeter });
        const block = qCreatedBy(id + "a", EntityType.BODY);
        var corners = [];
        for (var c in [[0, 0], [100, 0], [100, 60], [0, 60]])
            corners = append(corners, qContainsPoint(qOwnedByBody(block, EntityType.EDGE), vector(c[0], c[1], 10) * millimeter));
        opFillet(context, id + "round", { "entities" : qUnion(corners), "radius" : 5 * millimeter });
        fCuboid(context, id + "p", { "corner1" : vector(20, 20, 10) * millimeter, "corner2" : vector(40, 40, 21) * millimeter });
        opBoolean(context, id + "pocket", { "tools" : qCreatedBy(id + "p", EntityType.BODY), "targets" : block, "operationType" : BooleanOperationType.SUBTRACTION });
        fCylinder(context, id + "b", { "bottomCenter" : vector(70, 30, 20) * millimeter, "topCenter" : vector(70, 30, 35) * millimeter, "radius" : 10 * millimeter });
        opBoolean(context, id + "boss", { "tools" : qUnion([block, qCreatedBy(id + "b", EntityType.BODY)]), "operationType" : BooleanOperationType.UNION });
        fCylinder(context, id + "h", { "bottomCenter" : vector(88, 12, -1) * millimeter, "topCenter" : vector(88, 12, 21) * millimeter, "radius" : 4 * millimeter });
        opBoolean(context, id + "hole", { "tools" : qCreatedBy(id + "h", EntityType.BODY), "targets" : block, "operationType" : BooleanOperationType.SUBTRACTION });
        var counts = {};
        for (var e in evaluateQuery(context, qOwnedByBody(block, EntityType.EDGE)))
        {
            const k = try silent(evEdgeConvexity(context, { "edge" : e }));
            const key = k == undefined ? "none" : toString(k);
            counts[key] = (counts[key] == undefined ? 0 : counts[key]) + 1;
        }
        println(counts);
    });
"#,
    );
    let mut doc = Document::new();
    let fs = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(&src)));
    let scripts = DocumentScripts::from_document(&doc);
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&custom::type_id(fs, "kinds"), &units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions { custom_features: Some(scripts), ..Default::default() });
    assert_ok(&r);
    assert_eq!(custom::run::output_of(fid).unwrap().output, "{ CONCAVE : 9 , CONVEX : 23 , SMOOTH : 8 }\n");
}

/// FS-ANYTHING-PARAM (dx's FeatureScript corpus, cf-parameter-pattern): an `isAnything` parameter in an array item,
/// kept as live keeps it (a quantity's expression, "[15,20,25]"), reaches the feature as the array it evaluates to.
#[test]
fn an_anything_parameter_written_as_an_array_is_one() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Sum cube" }
export const sumCube = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Rows", "Item name" : "Row" }
        definition.rows is array;
        for (var row in definition.rows)
        {
            annotation { "Name" : "Values" }
            isAnything(row.values);
        }
    }
    {
        var total = 0;
        for (var row in definition.rows)
            for (var v in row.values)
                total += v;
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * total * millimeter });
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&fx.ty("sumCube"), &fx.units).unwrap();
    let row = |t: &str| {
        let mut p = noshape_model::params::ParamValues::default();
        p.set("values", ParamValue::Text(t.into()));
        p
    };
    f.params.set("rows", ParamValue::Array(vec![row("[1, 2, 3]"), row("[4]")]));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    assert!((total_volume(&r) - 0.01f64.powi(3)).abs() < 1e-12, "{}", total_volume(&r));
}

/// cf-parametric-curve's symbolic parameter: one feature sets a variable to a function (`as Expression`), a later one's
/// isAnything parameter (`2 * #t + 1 mm`) is FeatureScript in its studio's scope, so the studio's operators on
/// Expression make it a function of t; at t = 3 mm the cube is 7 mm (live OK).
#[test]
fn an_anything_parameter_uses_a_studios_operators_on_a_variable() {
    let src = studio(
        r#"
export type Expression typecheck canBeExpression;
predicate canBeExpression(value) { value is function; }
const t_ = function(t) { return t; } as Expression;
export operator*(lhs, rhs is Expression) returns Expression { return function(t) { return lhs * rhs(t); } as Expression; }
export operator+(lhs is Expression, rhs) returns Expression { return function(t) { return lhs(t) + rhs; } as Expression; }

annotation { "Feature Type Name" : "Define t" }
export const defineT = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        setVariable(context, "t", t_);
    });

annotation { "Feature Type Name" : "Cube of t" }
export const cubeOfT = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size" }
        isAnything(definition.size);
    }
    {
        if (!(definition.size is Expression))
            throw regenError("size is " ~ toString(definition.size));
        const d = definition.size(3 * millimeter);
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(d, d, d) });
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let t = ps.new_feature(&fx.ty("defineT"), &fx.units).unwrap();
    ps.features.push(t);
    let mut f = ps.new_feature(&fx.ty("cubeOfT"), &fx.units).unwrap();
    f.params.set("size", ParamValue::Text("2 * #t + 1 mm".into()));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    assert!((total_volume(&r) - 0.007f64.powi(3)).abs() < 1e-12, "{}", total_volume(&r));
}

/// A Variable of type Any set to a string (c2-config-parts' configured part names, `"mm MGN9 Linear Rail"`) is that
/// string to a later custom feature's getVariable (live: Part Number reads it), not an expression error.
#[test]
fn a_string_variable_is_a_string_to_get_variable() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Cube of name" }
export const cubeOfName = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        const v = getVariable(context, "pn");
        if (!(v is string))
            throw regenError("pn is " ~ toString(v));
        const d = length(v) * millimeter;
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(d, d, d) });
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let mut v = ps.new_feature("assignVariable", &fx.units).unwrap();
    v.params.set("name", ParamValue::Text("pn".into()));
    v.params.set("variableType", ParamValue::Enum("ANY".into()));
    v.params.set("anyValue", ParamValue::Text(r#""M4 \"x\"""#.into()));
    ps.features.push(v);
    let f = ps.new_feature(&fx.ty("cubeOfName"), &fx.units).unwrap();
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    // `M4 "x"`: 6 characters.
    assert!((total_volume(&r) - 0.006f64.powi(3)).abs() < 1e-12, "{}", total_volume(&r));
}

/// FS-FEATURE-LIST-RERUN (dx's FeatureScript corpus, cf-parameter-pattern): a FeatureList parameter's functions re-run
/// the picked features under std applyPattern, with the variables set at the time and each instance's transform;
/// the picked sketch is solved again for each instance. FS-FEATURE-LIST-NONDETERMINISTIC: in the feature list's order
/// (std valuesSortedById), whichever way the features' ids sort.
#[test]
fn feature_list_functions_rerun_the_picked_features() {
    // (Sketch id, Extrude id): in order, then the Extrude's sorting first.
    for (sketch_id, extrude_id) in [(0x1000_0000_0001u64, 0x2000_0000_0001u64), (0x2000_0000_0002, 0x1000_0000_0002)] {
        rerun_the_picked_features(sketch_id, extrude_id);
    }
}

fn rerun_the_picked_features(sketch_id: u64, extrude_id: u64) {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Depth pattern" }
export const depthPattern = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Features" }
        definition.features is FeatureList;
    }
    {
        for (var k = 1; k <= 2; k += 1)
        {
            setVariable(context, "w", (10 + 5 * k) * millimeter);
            applyPattern(context, id + ("p" ~ k), { "patternType" : PatternType.FEATURE, "instanceFunction" : definition.features,
                    "fullFeaturePattern" : true, "sketchPatternInfo" : "sketches patterned", "transforms" : [transform(vector(30 * k, 0, 0) * millimeter)], "instanceNames" : ["p" ~ k] }, identityTransform());
        }
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let mut v = ps.new_feature("assignVariable", &fx.units).unwrap();
    v.params.set("name", ParamValue::Text("w".into()));
    v.params.set("variableType", ParamValue::Enum("LENGTH".into()));
    v.params.set("lengthValue", expr("10 mm"));
    ps.features.push(v);
    // The sketch's width is #w (so a re-run Extrude needs its sketch solved again first).
    let mut sk = noshape_sketch::Sketch::new();
    let rect = sk.corner_rectangle(glam::DVec2::ZERO, glam::DVec2::new(0.01, 0.01));
    sk.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: rect.points[0] }).unwrap();
    let width = sk.add_constraint(noshape_sketch::ConstraintKind::Length { curve: rect.curves[0], value: 0.01 }).unwrap();
    sk.add_constraint(noshape_sketch::ConstraintKind::Length { curve: rect.curves[3], value: 0.01 }).unwrap();
    let mut data = noshape_model::sketch_feature::SketchData { sketch: sk, ..Default::default() };
    data.dimension_exprs.insert(width.0, ExprValue::new("#w"));
    let mut s = ps.new_feature("sketch", &fx.units).unwrap();
    s.id = noshape_model::reference::FeatureId(sketch_id);
    s.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(noshape_model::reference::DatumPlane::Top)]));
    s.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    let sid = s.id;
    ps.features.push(s);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    let region: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == sid).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: sid, key: g.key.clone() }).collect();
    let mut x = ps.new_feature("extrude", &fx.units).unwrap();
    x.id = noshape_model::reference::FeatureId(extrude_id);
    x.params.set("entities", ParamValue::Query(region));
    x.params.set("depth", expr("10 mm"));
    let xid = x.id;
    ps.features.push(x);
    let mut f = ps.new_feature(&fx.ty("depthPattern"), &fx.units).unwrap();
    f.params.set("features", ParamValue::Query(vec![Reference::Feature(sid), Reference::Feature(xid)]));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let mut parts: Vec<(f64, f64)> = r.context.bodies.iter().map(|b| (b.shape.bounding_box(false).unwrap().min.x * 1e3, b.shape.volume().unwrap() * 1e9)).collect();
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(parts.len(), 3, "ids {sketch_id:x} / {extrude_id:x}: {parts:?}");
    for ((x, v), (x0, v0)) in parts.iter().zip([(0.0, 1000.0), (30.0, 1500.0), (60.0, 2000.0)]) {
        assert!((x - x0).abs() < 1e-3 && (v - v0).abs() < 1e-6, "{parts:?}");
    }
}

/// A 20 × 10 mm rectangle, left and bottom sides 15 and 10 mm from the Origin, extruded; the four values are the variables
/// a (height), b (width), c and d (the distances): the studio, the variables, the sketch, the Extrude.
fn rectangle_of_four_variables(fx: &Fixture) -> (PartStudio, Vec<FeatureId>, FeatureId, FeatureId) {
    use noshape_sketch::{ConstraintKind as K, DistanceMode, Geometry, Sketch};
    let mut ps = PartStudio::new();
    let mut variables = Vec::new();
    for (name, value) in [("a", "10 mm"), ("b", "20 mm"), ("c", "15 mm"), ("d", "10 mm")] {
        let mut v = ps.new_feature("assignVariable", &fx.units).unwrap();
        v.params.set("name", ParamValue::Text(name.into()));
        v.params.set("variableType", ParamValue::Enum("LENGTH".into()));
        v.params.set("lengthValue", expr(value));
        variables.push(v.id);
        ps.features.push(v);
    }
    let mut sk = Sketch::new();
    let [p, q, r, s] = [(15.0, 20.0), (35.0, 20.0), (15.0, 10.0), (35.0, 10.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(x, y) * 1e-3));
    let [top, bottom, left, right] = [(p, q), (r, s), (p, r), (q, s)].map(|(a, b)| sk.add_line_between(a, b).unwrap());
    let o = sk.add_entity(Geometry::Point { pos: glam::DVec2::ZERO }, false, false).unwrap();
    for kind in [
        K::Horizontal { a: top, b: None },
        K::Horizontal { a: bottom, b: None },
        K::Fix { entity: o },
        K::Perpendicular { a: bottom, b: left },
        K::Parallel { a: top, b: bottom },
        K::Parallel { a: left, b: right },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    let sizes = [
        ("#a", K::Length { curve: left, value: 0.01 }),
        ("#b", K::Length { curve: bottom, value: 0.02 }),
        ("#c", K::Distance { a: o, b: left, value: 0.015, mode: DistanceMode::Center }),
        ("#d", K::Distance { a: o, b: bottom, value: 0.01, mode: DistanceMode::Center }),
    ]
    .map(|(name, kind)| (sk.add_constraint(kind).unwrap(), name));
    let mut data = noshape_model::sketch_feature::SketchData { sketch: sk, ..Default::default() };
    for (id, name) in sizes {
        data.dimension_exprs.insert(id.0, ExprValue::new(name));
    }
    let mut f = ps.new_feature("sketch", &fx.units).unwrap();
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(noshape_model::reference::DatumPlane::Top)]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    let sid = f.id;
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    let region: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == sid).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: sid, key: g.key.clone() }).collect();
    let mut x = ps.new_feature("extrude", &fx.units).unwrap();
    x.params.set("entities", ParamValue::Query(region));
    x.params.set("depth", expr("10 mm"));
    let xid = x.id;
    ps.features.push(x);
    (ps, variables, sid, xid)
}

/// Each part's x and y range (mm), from the left.
fn places(r: &RegenResult) -> Vec<[f64; 4]> {
    let mut parts: Vec<[f64; 4]> = r
        .context
        .bodies
        .iter()
        .map(|b| b.shape.bounding_box(false).unwrap())
        .map(|b| [b.min.x, b.max.x, b.min.y, b.max.y].map(|v| v * 1e3))
        .collect();
    parts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    parts
}

fn at(parts: &[[f64; 4]], want: &[[f64; 4]]) -> bool {
    parts.len() == want.len() && parts.iter().zip(want).all(|(a, b)| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3))
}

/// The same rectangle without a custom feature: all four variables changed at once, it lies where they say (0.4.123 turned
/// it over: its two distances from the Origin were taken for a slot's half widths).
#[test]
fn a_rectangle_with_four_new_variables_lies_where_they_say() {
    let fx = Fixture::new("");
    for [a, b, c, d] in [[15.0, 25.0, 35.0, -10.0], [20.0, 30.0, 40.0, 20.0], [25.0, 35.0, 75.0, -15.0], [25.0, 35.0, 15.0, -15.0], [10.0, 20.0, 75.0, -15.0]] {
        let (mut ps, variables, ..) = rectangle_of_four_variables(&fx);
        let mut reg = Regenerator::new();
        assert!(at(&places(&fx.regen(&mut reg, &ps)), &[[15.0, 35.0, 10.0, 20.0]]));
        for (id, v) in variables.iter().zip([a, b, c, d]) {
            ps.features.iter_mut().find(|f| f.id == *id).unwrap().params.set("lengthValue", expr(&format!("{v} mm")));
        }
        for (reg, how) in [(&mut reg, "changed"), (&mut Regenerator::new(), "opened")] {
            let r = fx.regen(reg, &ps);
            assert_ok(&r);
            assert!(at(&places(&r), &[[c, c + b, d, d + a]]), "{how}, {a} {b} {c} {d}: {:?}", places(&r));
        }
    }
}

/// The same through a configuration's variables.
#[test]
fn a_rectangle_in_another_configuration_lies_where_its_variables_say() {
    use noshape_model::configuration::{ConfigInput, ConfigInputKind, VariableKind};
    let fx = Fixture::new("");
    let (mut ps, variables, ..) = rectangle_of_four_variables(&fx);
    ps.features.retain(|f| !variables.contains(&f.id));
    let names = ["a", "b", "c", "d"];
    for (name, value) in names.iter().zip(["10 mm", "20 mm", "15 mm", "10 mm"]) {
        let kind = ConfigInputKind::Variable { kind: VariableKind::Length, default: ExprValue::new(value), min: None, max: None };
        ps.configuration.inputs.push(ConfigInput { id: (*name).into(), name: (*name).into(), kind, visible_when: None, excluded: false });
    }
    let mut reg = Regenerator::new();
    for [a, b, c, d] in [[10.0, 20.0, 15.0, 10.0], [25.0, 35.0, 75.0, -15.0], [20.0, 30.0, 40.0, 20.0], [15.0, 25.0, 35.0, -10.0], [10.0, 20.0, 15.0, 10.0]] {
        let mut values = ps.configuration.defaults();
        for (name, v) in names.iter().zip([a, b, c, d]) {
            values.0.insert((*name).into(), format!("{v} mm"));
        }
        let r = reg.regenerate(&ps, &values, &fx.units, &fx.opts());
        assert_ok(&r);
        assert!(at(&places(&r), &[[c, c + b, d, d + a]]), "{a} {b} {c} {d}: {:?}", places(&r));
    }
}

/// Live (public cf-parameter-pattern): a rectangle whose two sizes and two distances from the Origin are variables, re-run
/// by a custom feature with all four changed, lies where the variables say: Part 4 at x 75 to 110, y -15 to 10.
#[test]
fn a_feature_list_rerun_with_every_dimension_changed_lies_where_live_has_it() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Sizes pattern" }
export const sizesPattern = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Features" }
        definition.features is FeatureList;
    }
    {
        var k = 0;
        for (var v in [[15, 25, 35, -10], [20, 30, 40, 20], [25, 35, 75, -15]])
        {
            for (var i, name in ["a", "b", "c", "d"])
                setVariable(context, name, v[i] * millimeter);
            applyPattern(context, id + ("p" ~ k), { "patternType" : PatternType.FEATURE, "instanceFunction" : definition.features,
                    "fullFeaturePattern" : true, "sketchPatternInfo" : "sketches patterned", "transforms" : [identityTransform()], "instanceNames" : ["p" ~ k] }, identityTransform());
            k += 1;
        }
    });
"#,
    );
    let fx = Fixture::new(&src);
    let (mut ps, _, sid, xid) = rectangle_of_four_variables(&fx);
    let mut f = ps.new_feature(&fx.ty("sizesPattern"), &fx.units).unwrap();
    f.params.set("features", ParamValue::Query(vec![Reference::Feature(sid), Reference::Feature(xid)]));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let live = [[15.0, 35.0, 10.0, 20.0], [35.0, 60.0, -10.0, 5.0], [40.0, 70.0, 20.0, 40.0], [75.0, 110.0, -15.0, 10.0]];
    assert!(at(&places(&r), &live), "{:?}", places(&r));
}

/// PATTERN-INSTANCE-REFS (live cf-linear-pattern-with-seed-location): std applyPattern re-running an Extrude and the
/// Draft of its sides: each instance's Draft drafts that instance's boss (std runs an instance's features under its
/// id). A 60 × 20 × 10 block, a 10 × 10 boss to z = 20 added, its sides drafted 10° about the block's top, both
/// patterned 30 mm along x: the copy takes off what the Draft took off the seed.
#[test]
fn a_feature_list_rerun_drafts_its_instances_boss() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Shift" }
export const shift = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Features" }
        definition.features is FeatureList;
    }
    {
        applyPattern(context, id, { "patternType" : PatternType.FEATURE, "instanceFunction" : definition.features,
                "fullFeaturePattern" : true, "transforms" : [transform(vector(30, 0, 0) * millimeter)], "instanceNames" : ["1"] }, identityTransform());
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let extrude = |ps: &mut PartStudio, (x0, y0, x1, y1): (f64, f64, f64, f64), depth: &str, op: &str| {
        let mut sk = noshape_sketch::Sketch::new();
        sk.corner_rectangle(glam::DVec2::new(x0 * 1e-3, y0 * 1e-3), glam::DVec2::new(x1 * 1e-3, y1 * 1e-3));
        let mut s = ps.new_feature("sketch", &fx.units).unwrap();
        s.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(noshape_model::reference::DatumPlane::Top)]));
        s.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(noshape_model::sketch_feature::SketchData { sketch: sk, ..Default::default() })));
        let sid = s.id;
        ps.features.push(s);
        let r = fx.regen(&mut Regenerator::new(), ps);
        let region: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == sid).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: sid, key: g.key.clone() }).collect();
        let mut x = ps.new_feature("extrude", &fx.units).unwrap();
        x.params.set("entities", ParamValue::Query(region));
        x.params.set("depth", expr(depth));
        x.params.set("operationType", ParamValue::Enum(op.into()));
        x.params.set("defaultScope", ParamValue::Bool(true));
        let id = x.id;
        ps.features.push(x);
        id
    };
    extrude(&mut ps, (0.0, 0.0, 60.0, 20.0), "10 mm", "NEW");
    let volume = |r: &RegenResult| r.context.bodies.iter().map(|b| b.shape.volume().unwrap() * 1e9).sum::<f64>();
    let v_block = volume(&fx.regen(&mut Regenerator::new(), &ps));
    let boss = extrude(&mut ps, (5.0, 5.0, 15.0, 15.0), "20 mm", "ADD");
    let r = fx.regen(&mut Regenerator::new(), &ps);
    let b = &r.context.bodies[0];
    let faces = |f: &dyn Fn(glam::DVec3) -> bool| -> Vec<Reference> { b.shape.faces().iter().zip(&b.faces).filter(|(x, _)| f(x.centroid().unwrap() * 1e3)).map(|(_, n)| Reference::Face((**n).clone())).collect() };
    let (sides, top) = (faces(&|c| c.z > 10.0 && c.z < 20.0), faces(&|c| (c.z - 10.0).abs() < 1e-6));
    assert_eq!((sides.len(), top.len()), (4, 1));
    let mut d = ps.new_feature("draft", &fx.units).unwrap();
    d.params.set("neutralPlane", ParamValue::Query(top));
    d.params.set("draftFaces", ParamValue::Query(sides));
    d.params.set("angle", expr("10 deg"));
    let did = d.id;
    ps.features.push(d);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let drafted = volume(&r) - v_block;
    assert!(drafted < 1000.0 - 1.0, "the Draft takes material off: {drafted}");
    let mut f = ps.new_feature(&fx.ty("shift"), &fx.units).unwrap();
    f.params.set("features", ParamValue::Query(vec![Reference::Feature(boss), Reference::Feature(did)]));
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let v = volume(&r) - v_block;
    assert!((v - 2.0 * drafted).abs() < 1e-6 * v, "two drafted bosses {}, got {v}", 2.0 * drafted);
}

/// FULL-ROUND-FILLET-ONE-FACE (cf-spur-gear's FULL root fillet): one gap of a 20-tooth module-2 gear (28°), its
/// flanks fit splines through involute points, its root the dedendum circle; a circle solved tangent to the root and
/// both flanks gives the radius of an opFillet on the two root edges: the root goes and both blends are one round
/// face (live: the gear 186 faces; ours had two blend faces per gap, 226); a studio saved before ScopeRule 11 keeps
/// its two blends. T1.
#[test]
fn a_full_root_fillet_between_involutes_is_one_face() {
    // One gap of a gear: (teeth, module mm, pressure angle deg, pitch diameter mm), as cf-spur-gear's.
    let gap = |teeth: u32, module: f64, pressure: f64, pitch: f64| {
        let src = studio(
            &r#"
annotation { "Feature Type Name" : "Gear gap" }
export const gearGap = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        const pitch = PITCH * millimeter;
        const pressure = PRESSURE * degree;
        const base = pitch * cos(pressure);
        const inner = pitch / 2 - 1.25 * MODULE * millimeter;
        const outer = pitch / 2 + MODULE * millimeter;
        const alpha = sqrt(pitch ^ 2 - base ^ 2) / base * radian - pressure;
        const beta = 360 / (4 * TEETH) * degree - alpha;
        var flank1 = [];
        var flank2 = [];
        for (var t = 0; t <= 2; t += 1 / 50)
        {
            const a = t * radian;
            var p1 = vector(base * 0.5 * (cos(a + beta) + t * sin(a + beta)), base * 0.5 * (sin(a + beta) - t * cos(a + beta)));
            var p2 = vector(base * 0.5 * (cos(-beta - a) - t * sin(-beta - a)), base * 0.5 * (sin(-beta - a) + t * cos(-beta - a)));
            if (t == 0)
            {
                p1 = inner * vector(cos(beta), sin(beta));
                p2 = inner * vector(cos(-beta), sin(-beta));
            }
            flank1 = append(flank1, p1);
            flank2 = append(flank2, p2);
            if (norm(p1) >= outer)
                break;
        }
        const sk = newSketchOnPlane(context, id + "sk", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skFitSpline(sk, "spline1", { "points" : flank1 });
        skFitSpline(sk, "spline2", { "points" : flank2 });
        const mid = vector(pitch / 2 - 0.625 * MODULE * millimeter, 0 * meter);
        skCircle(sk, "addendum", { "center" : vector(0, 0) * meter, "radius" : outer });
        skCircle(sk, "dedendum", { "center" : vector(0, 0) * meter, "radius" : inner });
        skCircle(sk, "fillet", { "center" : mid, "radius" : 0.1 * millimeter, "construction" : true });
        skConstraint(sk, "fix1", { "constraintType" : ConstraintType.FIX, "localFirst" : "dedendum" });
        skConstraint(sk, "fix2", { "constraintType" : ConstraintType.FIX, "localFirst" : "spline1" });
        skConstraint(sk, "fix3", { "constraintType" : ConstraintType.FIX, "localFirst" : "spline2" });
        skConstraint(sk, "tangent1", { "constraintType" : ConstraintType.TANGENT, "localFirst" : "fillet", "localSecond" : "dedendum" });
        skConstraint(sk, "tangent2", { "constraintType" : ConstraintType.TANGENT, "localFirst" : "fillet", "localSecond" : "spline1" });
        skConstraint(sk, "tangent3", { "constraintType" : ConstraintType.TANGENT, "localFirst" : "fillet", "localSecond" : "spline2" });
        skSolve(sk);
        opExtrude(context, id + "gap", { "entities" : qContainsPoint(qCreatedBy(id + "sk", EntityType.FACE), vector(mid[0], mid[1], 0 * meter)),
                "direction" : vector(0, 0, 1), "endBound" : BoundingType.BLIND, "endDepth" : 8 * millimeter });
        const r = evCurveDefinition(context, { "edge" : sketchEntityQuery(id + "sk", EntityType.EDGE, "fillet") }).radius;
        opFillet(context, id + "fillet", { "entities" : qClosestTo(qNonCapEntity(id + "gap", EntityType.EDGE), vector(0, 0, 0) * meter), "radius" : r });
    });
"#
            .replace("TEETH", &teeth.to_string())
            .replace("MODULE", &format!("{module:?}"))
            .replace("PRESSURE", &format!("{pressure:?}"))
            .replace("PITCH", &format!("{pitch:?}")),
        );
        let fx = Fixture::new(&src);
        let mut ps = PartStudio::new();
        ps.features.push(ps.new_feature(&fx.ty("gearGap"), &fx.units).unwrap());
        (fx, ps)
    };
    let faces = |fx: &Fixture, ps: &PartStudio| {
        let r = fx.regen(&mut Regenerator::new(), ps);
        assert_ok(&r);
        r.context.bodies.iter().map(|b| (b.shape.faces().len(), b.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).count())).collect::<Vec<_>>()
    };
    let old = |ps: &PartStudio| {
        let mut o = ps.clone();
        o.scope_rule = noshape_model::partstudio::ScopeRule(10);
        o.upgrade_saved_params();
        assert!(o.legacy_blend_finish && o.legacy_rim_seams && o.legacy_blend_pairs);
        o
    };
    let (fx, full) = gap(20, 2.0, 28.0, 40.0);
    assert_eq!(faces(&fx, &full), vec![(6, 2)], "top, bottom, two flanks, the tip and one root round (cylinders)");
    // A studio saved before ScopeRule 11 keeps its two root blends.
    assert_eq!(faces(&fx, &old(&full)).first().map(|f| f.0), Some(7), "the root's two blends, as it regenerated before");
}

/// PARITY-CUSTOM-RUN-FAILURES (cf-setback-fillet): the edges an opSplitFace made stay `qCreatedBy` it after
/// opDeleteFace leaves the body open there (a solid becomes an open sheet, `leaveOpen`); an opFillSurface over them
/// joined with `makeSolid` closes it again: the 10 mm cube back.
#[test]
fn a_split_edge_left_open_is_filled_back_into_a_solid() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Reopen" }
export const reopen = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "cube", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(10, 10, 10) * millimeter });
        const top = qCreatedBy(id + "cube", EntityType.FACE)->qContainsPoint(vector(5, 5, 10) * millimeter);
        opPlane(context, id + "plane", { "plane" : plane(vector(5, 0, 0) * millimeter, vector(1, 0, 0)), "width" : 20 * millimeter, "height" : 20 * millimeter });
        opSplitFace(context, id + "split", { "faceTargets" : top, "planeTools" : qCreatedBy(id + "plane", EntityType.FACE) });
        opDeleteBodies(context, id + "deletePlane", { "entities" : qCreatedBy(id + "plane", EntityType.BODY) });
        if (size(evaluateQuery(context, qCreatedBy(id + "split", EntityType.EDGE))) != 1)
            throw "the split made one edge";
        opDeleteFace(context, id + "open", { "deleteFaces" : qContainsPoint(qEverything(EntityType.FACE), vector(2.5, 5, 10) * millimeter), "includeFillet" : false, "capVoid" : false, "leaveOpen" : true });
        const cube = qCreatedBy(id + "cube", EntityType.BODY);
        if (size(evaluateQuery(context, qConstructionFilter(qBodyType(qEverything(EntityType.BODY), BodyType.SHEET), ConstructionObject.NO))) != 1)
            throw "left open: a sheet";
        const laminar = qEdgeTopologyFilter(qEverything(EntityType.EDGE), EdgeTopology.LAMINAR);
        if (size(evaluateQuery(context, qIntersection([laminar, qCreatedBy(id + "split", EntityType.EDGE)]))) != 1)
            throw "the split's edge is open and still its";
        opFillSurface(context, id + "fill", { "edgesG0" : laminar, "edgesG1" : qNothing(), "edgesG2" : qNothing(), "guideVertices" : qNothing() });
        opBoolean(context, id + "join", { "operationType" : BooleanOperationType.UNION, "allowSheets" : true, "makeSolid" : true,
                "tools" : qUnion([qCreatedBy(id + "fill", EntityType.BODY), qConstructionFilter(qBodyType(qEverything(EntityType.BODY), BodyType.SHEET), ConstructionObject.NO)]) });
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("reopen"), &fx.units).unwrap());
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1, "{:?}", r.context.bodies.iter().map(|b| (b.kind, b.shape.faces().len())).collect::<Vec<_>>());
    assert_eq!(r.context.bodies[0].kind, noshape_model::display::BodyKind::Solid);
    assert!((total_volume(&r) - 1e-6).abs() < 1e-12, "{}", total_volume(&r));
}

/// opSplitFace keeps the split face's attributes on every piece, as Parasolid (std Bend's imprint splits the wall it
/// bends; its WALL attribute must stay on the walls either side: c2-sm-rocker-enclosure-sm's Extrude 1 read
/// "Removal destroys sheet metal part" without it).
#[test]
fn a_split_face_keeps_its_attribute_on_both_pieces() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Split tagged" }
export const splitTagged = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "cube", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(10, 10, 10) * millimeter });
        const top = qCreatedBy(id + "cube", EntityType.FACE)->qContainsPoint(vector(5, 5, 10) * millimeter);
        setAttribute(context, { "entities" : top, "attribute" : "wall" });
        opPlane(context, id + "plane", { "plane" : plane(vector(5, 0, 0) * millimeter, vector(1, 0, 0)), "width" : 20 * millimeter, "height" : 20 * millimeter });
        opSplitFace(context, id + "split", { "faceTargets" : top, "planeTools" : qCreatedBy(id + "plane", EntityType.FACE) });
        opDeleteBodies(context, id + "deletePlane", { "entities" : qCreatedBy(id + "plane", EntityType.BODY) });
        const tagged = qAttributeFilter(qEverything(EntityType.FACE), "wall");
        if (size(evaluateQuery(context, tagged)) != 2)
            throw "both pieces tagged, not " ~ size(evaluateQuery(context, tagged));
        for (var x in [2.5, 7.5])
        {
            if (isQueryEmpty(context, qContainsPoint(tagged, vector(x, 5, 10) * millimeter)))
                throw "the piece at x = " ~ x ~ " lost it";
        }
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("splitTagged"), &fx.units).unwrap());
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
}

/// A Feature Studio pinned to an older std compiles against that release (Onshape: the std of its own pin), and the
/// context's version reads in its terms: its FeatureScriptVersionNumber's newest (cf-sheet-metal-flange-plus's
/// studios at 975 cast getCurrentVersion to their enum).
#[test]
fn an_old_pinned_studio_gets_its_own_std() {
    let src = r#"FeatureScript 975;
import(path : "onshape/std/geometry.fs", version : "975.0");

annotation { "Feature Type Name" : "Old pin" }
export const oldPin = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        println(getCurrentVersion(context));
        println(isAtVersionOrLater(context, FeatureScriptVersionNumber.V975_BEND_LINE_EXTENTS));
    });
"#;
    let fx = Fixture::new(src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("oldPin"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let mut reg = Regenerator::new();
    assert_ok(&fx.regen(&mut reg, &ps));
    let out = custom::run::output_of(fid).unwrap().output;
    assert_eq!(out, "V975_BEND_LINE_EXTENTS\ntrue\n", "{out}");
}

/// DISPLACEMENT-MAP (the user's displacement map, whose template is an opCreateBSplineSurface face as big as the face):
/// opReplaceFace (a) on a curved face, the Ø20 × 20 mm cylinder's side by a coaxial Ø22 cylinder's (exactly π·121·20)
/// and by a loft through bumpy closed splines (r 10.5 + 0.4 cos 4a: about π·20·(10.5² + 0.4²/2) = 6,937), and (b) with
/// a template partly below and partly above the face, the 40 × 20 × 10 mm block's top by a loft between two sloped
/// lines, z = 9 + 0.1 x (exactly 8,800 mm³).
#[test]
fn replace_face_on_curved_faces_and_by_crossing_templates() {
    const SRC: &str = r#"
annotation { "Feature Type Name" : "Wider cylinder" }
export const widerCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 20) * millimeter, "radius" : 10 * millimeter });
        fCylinder(context, id + "t", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 20) * millimeter, "radius" : 11 * millimeter });
        opReplaceFace(context, id + "r", { "replaceFaces" : qCreatedBy(id + "c", EntityType.FACE)->qGeometry(GeometryType.CYLINDER), "templateFace" : qCreatedBy(id + "t", EntityType.FACE)->qGeometry(GeometryType.CYLINDER), "oppositeSense" : false });
        opDeleteBodies(context, id + "d", { "entities" : qCreatedBy(id + "t", EntityType.BODY) });
    });

annotation { "Feature Type Name" : "Bumpy cylinder" }
export const bumpyCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 20) * millimeter, "radius" : 10 * millimeter });
        var curves = [];
        for (var j = 0; j < 3; j += 1)
        {
            var pts = [];
            for (var i = 0; i <= 24; i += 1)
            {
                const a = i * 2 * PI / 24 * radian;
                const r = 10.5 + 0.4 * cos(4 * a);
                pts = append(pts, vector(r * cos(a), r * sin(a), 10 * j) * millimeter);
            }
            opFitSpline(context, id + ("f" ~ j), { "points" : pts });
            curves = append(curves, qCreatedBy(id + ("f" ~ j), EntityType.EDGE));
        }
        opLoft(context, id + "s", { "profileSubqueries" : curves, "bodyType" : ToolBodyType.SURFACE });
        opReplaceFace(context, id + "r", { "replaceFaces" : qCreatedBy(id + "c", EntityType.FACE)->qGeometry(GeometryType.CYLINDER), "templateFace" : qCreatedBy(id + "s", EntityType.FACE), "oppositeSense" : false });
        opDeleteBodies(context, id + "d", { "entities" : qUnion([qCreatedBy(id + "s", EntityType.BODY), qCreatedBy(id + "f0", EntityType.BODY), qCreatedBy(id + "f1", EntityType.BODY), qCreatedBy(id + "f2", EntityType.BODY)]) });
    });

annotation { "Feature Type Name" : "Tilted block" }
export const tiltedBlock = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "b", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(40, 20, 10) * millimeter });
        opFitSpline(context, id + "f0", { "points" : [vector(0, 0, 9) * millimeter, vector(40, 0, 13) * millimeter] });
        opFitSpline(context, id + "f1", { "points" : [vector(0, 20, 9) * millimeter, vector(40, 20, 13) * millimeter] });
        opLoft(context, id + "s", { "profileSubqueries" : [qCreatedBy(id + "f0", EntityType.EDGE), qCreatedBy(id + "f1", EntityType.EDGE)], "bodyType" : ToolBodyType.SURFACE });
        opReplaceFace(context, id + "r", { "replaceFaces" : qCreatedBy(id + "b", EntityType.FACE)->qParallelPlanes(vector(0, 0, 1) * millimeter, true)->qNthElement(0), "templateFace" : qCreatedBy(id + "s", EntityType.FACE), "oppositeSense" : false });
        opDeleteBodies(context, id + "d", { "entities" : qUnion([qCreatedBy(id + "s", EntityType.BODY), qCreatedBy(id + "f0", EntityType.BODY), qCreatedBy(id + "f1", EntityType.BODY)]) });
    });
"#;
    let fx = Fixture::new(&studio(SRC));
    let pi = std::f64::consts::PI;
    for (name, lo, hi) in [("widerCylinder", pi * 121.0 * 20.0 * (1.0 - 1e-7), pi * 121.0 * 20.0 * (1.0 + 1e-7)), ("bumpyCylinder", 6900.0, 6970.0), ("tiltedBlock", 8800.0 - 1e-5, 8800.0 + 1e-5)] {
        let mut ps = PartStudio::new();
        ps.features.push(ps.new_feature(&fx.ty(name), &fx.units).unwrap());
        let r = fx.regen(&mut Regenerator::new(), &ps);
        assert_ok(&r);
        assert_eq!(r.context.bodies.len(), 1, "{name}");
        assert!(r.context.bodies[0].shape.is_valid(), "{name}");
        let v = total_volume(&r) * 1e9;
        assert!(v > lo && v < hi, "{name}: {v} mm³, not in {lo}..{hi}");
    }
}

/// opLoft takes curved faces as profiles (asm-isaac-ball's GearLab bevel gear lofts its teeth through filled 3D
/// outlines): two arched sheets 20 × 10, the second 15 up, loft to their sheared prism, 20 × 10 × 15.
#[test]
fn op_loft_through_curved_faces() {
    const SRC: &str = r#"
annotation { "Feature Type Name" : "Curved face loft" }
export const curvedFaceLoft = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        var faces = [];
        var scratch = [];
        for (var j = 0; j < 2; j += 1)
        {
            for (var k = 0; k < 2; k += 1)
            {
                opFitSpline(context, id + ("f" ~ j ~ k), { "points" : [vector(0, 10 * k, 15 * j) * millimeter, vector(10, 10 * k, 15 * j + 3) * millimeter, vector(20, 10 * k, 15 * j) * millimeter] });
                scratch = append(scratch, qCreatedBy(id + ("f" ~ j ~ k), EntityType.BODY));
            }
            opLoft(context, id + ("s" ~ j), { "profileSubqueries" : [qCreatedBy(id + ("f" ~ j ~ 0), EntityType.EDGE), qCreatedBy(id + ("f" ~ j ~ 1), EntityType.EDGE)], "bodyType" : ToolBodyType.SURFACE });
            faces = append(faces, qCreatedBy(id + ("s" ~ j), EntityType.FACE));
            scratch = append(scratch, qCreatedBy(id + ("s" ~ j), EntityType.BODY));
        }
        opLoft(context, id + "l", { "profileSubqueries" : faces, "bodyType" : ToolBodyType.SOLID });
        opDeleteBodies(context, id + "d", { "entities" : qUnion(scratch) });
    });
"#;
    let fx = Fixture::new(&studio(SRC));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("curvedFaceLoft"), &fx.units).unwrap());
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1);
    let v = total_volume(&r) * 1e9;
    assert!((v - 3000.0).abs() < 3000.0 * 1e-4, "{v} mm³");
}

/// Live 2336 / 2393: opChamfer's distance and angle (2 mm at 30°) lies on each edge's face left of its direction (a block's top front edge: the top; a cylinder's top rim: the cap, its bottom rim:
/// the cylinder); Opposite direction swaps. The cap's area after it (mm²): r 18 is 1,017.876, r 18.8453 1,115.7219.
#[test]
fn op_chamfer_distance_lies_on_the_shared_or_left_face_as_live() {
    let cuboid = "fCuboid(context, id + \"c\", { \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(40, 20, 10) * millimeter });";
    let cylinder = "fCylinder(context, id + \"c\", { \"bottomCenter\" : vector(0, 0, 0) * millimeter, \"topCenter\" : vector(0, 0, 10) * millimeter, \"radius\" : 20 * millimeter });";
    let edge = |at: &str| format!("qContainsPoint(qCreatedBy(id + \"c\", EntityType.EDGE), {at} * millimeter)");
    let cases: [(&str, String, &str, [f64; 2]); 3] = [
        (cuboid, edge("vector(20, 0, 10)"), "vector(20, 15, 10)", [720.0, 753.812]),
        (cylinder, edge("vector(20, 0, 10)"), "vector(0, 0, 10)", [1017.876, 1115.7219]),
        (cylinder, edge("vector(20, 0, 0)"), "vector(0, 0, 0)", [1115.7219, 1017.876]),
    ];
    for (shape, entities, cap_at, want) in cases {
        for (opposite, area) in [(false, want[0]), (true, want[1])] {
            let src = format!(
                r#"FeatureScript 336;
import(path : "onshape/std/geometry.fs", version : "336.0");
annotation {{ "Feature Type Name" : "Chamfer probe" }}
export const chamferProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        {shape}
        opChamfer(context, id + "ch", {{ "entities" : {entities}, "chamferType" : ChamferType.OFFSET_ANGLE, "width" : 2 * millimeter, "angle" : 30 * degree, "oppositeDirection" : {opposite}, "tangentPropagation" : false }});
        println(evArea(context, {{ "entities" : qContainsPoint(qCreatedBy(id + "c", EntityType.FACE), {cap_at} * millimeter) }}) / millimeter ^ 2);
    }});
"#
            );
            let fx = Fixture::new(&src);
            let mut ps = PartStudio::new();
            let f = ps.new_feature(&fx.ty("chamferProbe"), &fx.units).unwrap();
            let fid = f.id;
            ps.features.push(f);
            assert_ok(&fx.regen(&mut Regenerator::new(), &ps));
            let got: f64 = custom::run::output_of(fid).unwrap().output.trim().parse().unwrap();
            assert!((got - area).abs() < 1e-3, "{entities} opposite {opposite}: cap {got} mm², live {area}");
        }
    }
}

/// Live 2393 / 3120 (FS 1576): both rims of an extruded Ø40 disc in one opChamfer (qLargest, as cf-spur-gear) take
/// the side the first rim takes, the sketch's: up, the 2 mm on the cylinder at both rims (caps r 18.8453); down, on
/// both caps (r 18). Opposite direction swaps.
#[test]
fn op_chamfer_on_both_rims_takes_the_first_rims_side_as_live() {
    for (up, opposite, cap) in [(true, false, 1115.7219), (true, true, 1017.876), (false, false, 1017.876), (false, true, 1115.7219)] {
        let src = format!(
            r#"FeatureScript 1576;
import(path : "onshape/std/geometry.fs", version : "1576.0");
annotation {{ "Feature Type Name" : "Chamfer probe" }}
export const chamferProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        const sk = newSketchOnPlane(context, id + "sk", {{ "sketchPlane" : plane(vector(0, 0, 0) * millimeter, vector(0, 0, 1)) }});
        skCircle(sk, "c", {{ "center" : vector(0, 0) * millimeter, "radius" : 20 * millimeter }});
        skSolve(sk);
        opExtrude(context, id + "ex", {{ "entities" : qSketchRegion(id + "sk"), "direction" : vector(0, 0, {dir}), "endBound" : BoundingType.BLIND, "endDepth" : 10 * millimeter }});
        opDeleteBodies(context, id + "del", {{ "entities" : qCreatedBy(id + "sk", EntityType.BODY) }});
        opChamfer(context, id + "ch", {{ "entities" : qLargest(qCreatedBy(id + "ex", EntityType.EDGE)), "chamferType" : ChamferType.OFFSET_ANGLE, "width" : 2 * millimeter, "angle" : 30 * degree, "oppositeDirection" : {opposite}, "tangentPropagation" : false }});
    }});
"#,
            dir = if up { 1 } else { -1 }
        );
        let fx = Fixture::new(&src);
        let mut ps = PartStudio::new();
        let f = ps.new_feature(&fx.ty("chamferProbe"), &fx.units).unwrap();
        ps.features.push(f);
        let r = fx.regen(&mut Regenerator::new(), &ps);
        assert_ok(&r);
        let caps: Vec<f64> = r.context.bodies[0].shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane { .. }))).map(|f| f.area().unwrap() * 1e6).collect();
        assert!(caps.len() == 2 && caps.iter().all(|a| (a - cap).abs() < 1e-3), "up {up} opposite {opposite}: caps {caps:?} mm², live {cap}");
    }
}

/// A probe feature (FeatureScript 3112: ChamferMethod is 2985's) running `body`, its printed number.
fn fs_probe_number(body: &str) -> f64 {
    let src = format!(
        r#"FeatureScript 3112;
import(path : "onshape/std/geometry.fs", version : "3112.0");
annotation {{ "Feature Type Name" : "Chamfer probe" }}
export const chamferProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        {body}
    }});
"#
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("chamferProbe"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let Some(out) = custom::run::output_of(fid) else {
        let notices: Vec<String> = custom::run::outputs().values().flat_map(|o| o.notices.iter().map(|n| format!("{} {}: {}", n.module, n.pos, n.message))).collect();
        panic!("no output: {:?}; notices {notices:?}", r.display.features.iter().map(|f| (&f.status, &f.message)).collect::<Vec<_>>());
    };
    out.output.trim().parse().unwrap()
}

/// opChamfer's other options as the Chamfer feature's (CHAMFER-FS-OPCHAMFER): a direction override flips its edge's
/// side (the block's top front edge: the 2 mm on the front, top 753.812 mm²); tangent propagation chamfers the chain
/// round a rounded corner, without it the chamfer stops at its edge (running straight on, live G7); Tangent measurement
/// on a shaft's flat-to-round edge (equal 2 mm: live's Chamfer feature 5,353.017918 / 5,355.154098 mm³ by method).
#[test]
fn op_chamfer_takes_overrides_propagation_and_method_as_the_feature() {
    let cuboid = r#"fCuboid(context, id + "c", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(40, 20, 10) * millimeter });"#;
    let edge = |at: &str| format!(r#"qContainsPoint(qCreatedBy(id + "c", EntityType.EDGE), {at} * millimeter)"#);
    let top = fs_probe_number(&format!(
        r#"{cuboid}
        opChamfer(context, id + "ch", {{ "entities" : {e}, "directionOverrides" : {e}, "chamferType" : ChamferType.OFFSET_ANGLE, "width" : 2 * millimeter, "angle" : 30 * degree, "tangentPropagation" : false }});
        println(evArea(context, {{ "entities" : qContainsPoint(qCreatedBy(id + "c", EntityType.FACE), vector(20, 15, 10) * millimeter) }}) / millimeter ^ 2);"#,
        e = edge("vector(20, 0, 10)")
    ));
    assert!((top - 753.812).abs() < 1e-3, "override: top {top} mm² (live 753.812 with Opposite)");
    let chamfered = |entities: String, propagate: bool| {
        fs_probe_number(&format!(
            r#"{cuboid}
        opFillet(context, id + "f", {{ "entities" : {corner}, "radius" : 5 * millimeter }});
        opChamfer(context, id + "ch", {{ "entities" : {entities}, "chamferType" : ChamferType.EQUAL_OFFSETS, "width" : 1 * millimeter, "tangentPropagation" : {propagate} }});
        println(evVolume(context, {{ "entities" : qCreatedBy(id + "c", EntityType.BODY) }}) / millimeter ^ 3);"#,
            corner = edge("vector(40, 0, 5)")
        ))
    };
    let one = chamfered(edge("vector(20, 0, 10)"), false);
    let propagated = chamfered(edge("vector(20, 0, 10)"), true);
    // (With propagation the chamfer takes the chain round the corner; without, it stops at the edge and runs straight
    // on into the arc: less removed.)
    assert!(propagated < one - 1.0, "one edge {one} mm³, propagated {propagated} mm³");
    for (method, live) in [("FACE_OFFSET", 5353.017918), ("APEX_RANGE", 5355.154098)] {
        let got = fs_probe_number(&format!(
            r#"fCylinder(context, id + "c", {{ "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 20) * millimeter, "radius" : 10 * millimeter }});
        fCuboid(context, id + "x", {{ "corner1" : vector(6, -20, -1) * millimeter, "corner2" : vector(20, 20, 21) * millimeter }});
        opBoolean(context, id + "b", {{ "tools" : qCreatedBy(id + "x", EntityType.BODY), "targets" : qCreatedBy(id + "c", EntityType.BODY), "operationType" : BooleanOperationType.SUBTRACTION }});
        opChamfer(context, id + "ch", {{ "entities" : qContainsPoint(qOwnedByBody(qCreatedBy(id + "c", EntityType.BODY), EntityType.EDGE), vector(6, 8, 10) * millimeter), "chamferType" : ChamferType.EQUAL_OFFSETS, "width" : 2 * millimeter, "chamferMethod" : ChamferMethod.{method}, "tangentPropagation" : false }});
        println(evVolume(context, {{ "entities" : qCreatedBy(id + "c", EntityType.BODY) }}) / millimeter ^ 3);"#
        ));
        assert!((got - live).abs() < 1e-3, "{method}: {got} mm³ (live {live})");
    }
}

/// evAxis of a cylinder face (live 1992): along its axis through the middle of the face's extent as it is now, not
/// its surface's frame origin: the Ø20 × 20 mm cylinder's side 10 mm up, 9 after a 2 mm chamfer on its top edge
/// (cf-o-ring-generator's O Ring 5 reads it after Chamfer 1).
#[test]
fn ev_axis_of_a_cylinder_face_is_through_its_middle() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Axis probe" }
export const axisProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * millimeter, "topCenter" : vector(0, 0, 20) * millimeter, "radius" : 10 * millimeter });
        const side = qCreatedBy(id + "c", EntityType.FACE)->qGeometry(GeometryType.CYLINDER);
        println(roundToPrecision(evAxis(context, { "axis" : side }).origin[2] / millimeter, 6));
        opChamfer(context, id + "ch", { "entities" : qCreatedBy(id + "c", EntityType.EDGE)->qNthElement(0)->qUnion(qCreatedBy(id + "c", EntityType.EDGE))->qWithinRadius(vector(0, 0, 20) * millimeter, 11 * millimeter), "chamferType" : ChamferType.EQUAL_OFFSETS, "width" : 2 * millimeter });
        println(roundToPrecision(evAxis(context, { "axis" : qCreatedBy(id + "c", EntityType.FACE)->qGeometry(GeometryType.CYLINDER) }).origin[2] / millimeter, 6));
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("axisProbe"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    assert_ok(&fx.regen(&mut Regenerator::new(), &ps));
    let out = custom::run::output_of(fid).unwrap().output;
    assert_eq!(out, "10\n9\n", "{out}");
}

/// Live 2015 (behaviours.md "P1 FS-NATIVE-EVSHEETMETALBENDUP"): a 100 × 60 plate (thicken 2 mm, bend radius 3 mm)
/// with a 30 mm Flange on its x = 100 edge has one bend centerline wire, hidden, associated with the bend's joint
/// edge: its edge in the flat at x 100.063053, y 0 → 60, z 0, evSheetMetalBendUp true; the Flange flipped, false
/// (live's own probe, tests/fs/bend_centerlines_probe.fs).
#[test]
fn bend_centerline_wires_as_live() {
    bend_centerline_case(false, "true");
}

/// The same with the Flange flipped down: live's wire answers up false.
#[test]
fn bend_centerline_wire_of_a_flange_down_as_live() {
    bend_centerline_case(true, "false");
}

fn bend_centerline_case(flip: bool, up: &str) {
    use noshape_model::reference::DatumPlane;
    custom::std_feature::set_std_sheet_metal(true);
    {
        let fx = Fixture::new(include_str!("fs/bend_centerlines_probe.fs"));
        let mut ps = PartStudio::new();
        let mut reg = Regenerator::new();
        let mut sk = noshape_sketch::Sketch::new();
        let p = [(0.0, 0.0), (0.1, 0.0), (0.1, 0.06), (0.0, 0.06)].map(|(x, y)| sk.add_point(glam::DVec2::new(x, y)));
        for i in 0..4 {
            sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
        }
        let mut f = ps.new_feature("sketch", &fx.units).unwrap();
        let sketch = f.id;
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(noshape_model::sketch_feature::SketchData { sketch: sk, ..Default::default() })));
        ps.features.push(f);
        let r = fx.regen(&mut reg, &ps);
        let key = r.display.sketches.iter().find(|s| s.feature == sketch).unwrap().regions[0].key.clone();
        let mut f = ps.new_feature("sheetMetalStart", &fx.units).unwrap();
        f.params.set("process", ParamValue::Enum("THICKEN".into()));
        f.params.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        f.params.set("thickness", expr("2 mm"));
        f.params.set("radius", expr("3 mm"));
        ps.features.push(f);
        let r = fx.regen(&mut reg, &ps);
        assert_ok(&r);
        let part = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let v = noshape_kernel::make_vertex(glam::DVec3::new(0.1, 0.03, 0.002)).unwrap();
        let e = (0..part.edges.len()).find(|&i| noshape_kernel::distance(&v, &part.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).unwrap()).is_ok_and(|d| d.distance < 1e-9)).expect("the x = 100 top edge");
        let mut f = ps.new_feature("sheetMetalFlange", &fx.units).unwrap();
        f.params.set("edges", ParamValue::Query(vec![Reference::Edge((*part.edges[e]).clone())]));
        f.params.set("distance", expr("30 mm"));
        f.params.set("oppositeDirection", ParamValue::Bool(flip));
        ps.features.push(f);
        let r = fx.regen(&mut reg, &ps);
        assert_ok(&r);
        let part = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let mut f = ps.new_feature(&fx.ty("bendCenterlineProbe"), &fx.units).unwrap();
        f.params.set("part", ParamValue::Query(vec![Reference::Body(part.id.clone())]));
        let probe = f.id;
        ps.features.push(f);
        let r = fx.regen(&mut reg, &ps);
        assert_ok(&r);
        let out = custom::run::output_of(probe).expect("probe output").output;
        let wires: Vec<&str> = out.lines().filter(|l| l.starts_with("wire ")).collect();
        assert_eq!(wires.len(), 1, "{out}");
        assert!(wires[0].contains("joint BEND") && wires[0].ends_with(&format!("up {up}")), "{out}");
        let edge = out.lines().find(|l| l.trim_start().starts_with("edge ")).expect("its edge");
        let nums: Vec<f64> = edge.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e')).filter_map(|t| t.parse().ok()).collect();
        let (a, b) = (glam::DVec3::new(nums[0], nums[1], nums[2]), glam::DVec3::new(nums[3], nums[4], nums[5]));
        let (lo, hi) = if a.y < b.y { (a, b) } else { (b, a) };
        assert!((lo - glam::DVec3::new(0.100063053, 0.0, 0.0)).length() < 1e-7 && (hi - glam::DVec3::new(0.100063053, 0.06, 0.0)).length() < 1e-7, "{edge}");
        assert!(r.context.bodies.iter().all(|b| b.kind != noshape_model::display::BodyKind::Wire || r.display.bodies.iter().all(|d| d.id != b.id)), "the wire is hidden");
    }
}

/// qSketchRegion(id, true) leaves out every region in another's hole, also when a hole holds several (a bore with a
/// keyway, the Spur Gear's blank): cf-spur-gear's gear is one part with neither, as live.
#[test]
fn inner_loops_filter_every_region_in_a_hole() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Keyway probe" }
export const keywayProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        const s = newSketchOnPlane(context, id + "s", { "sketchPlane" : plane(vector(0, 0, 0) * millimeter, vector(0, 0, 1)) });
        skCircle(s, "outer", { "center" : vector(0, 0) * millimeter, "radius" : 22 * millimeter });
        skPolyline(s, "keyway", { "points" : [vector(1.5, 0) * millimeter, vector(1.5, 6.5) * millimeter, vector(-1.5, 6.5) * millimeter, vector(-1.5, 0) * millimeter] });
        skCircle(s, "bore", { "center" : vector(0, 0) * millimeter, "radius" : 5 * millimeter });
        skSolve(s);
        const all = size(evaluateQuery(context, qSketchRegion(id + "s")));
        const outer = size(evaluateQuery(context, qSketchRegion(id + "s", true)));
        if (all != 3 || outer != 1)
            throw regenError("regions " ~ all ~ ", without inner loops " ~ outer);
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("keywayProbe"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
}

/// Live 1995 (behaviours.md "P1 FS-QUERY-EDGE-ORDER"): cf-sheet-metal-overcut-dogbone's sketch (a C-shaped region of 8
/// lines) under its sheet metal model; at the corner (30, 40, 0) the region face's edges come in ascending transient id
/// order, the sketch's: the y = 40 edge before the x = 30 one.
#[test]
fn edge_order_at_a_corner_as_live() {
    use noshape_model::reference::DatumPlane;
    custom::std_feature::set_std_sheet_metal(true);
    let fx = Fixture::new(include_str!("fs/edge_order_probe.fs"));
    let mut ps = PartStudio::new();
    let mut reg = Regenerator::new();
    let mut sk = noshape_sketch::Sketch::new();
    let lines = [((0.0, 0.0), (50.0, 0.0)), ((0.0, 55.0), (50.0, 55.0)), ((0.0, 0.0), (0.0, 20.0)), ((50.0, 0.0), (50.0, 55.0)), ((0.0, 40.0), (30.0, 40.0)), ((0.0, 20.0), (30.0, 20.0)), ((30.0, 40.0), (30.0, 20.0)), ((0.0, 40.0), (0.0, 55.0))];
    let mut points: Vec<((f64, f64), _)> = Vec::new();
    for (a, b) in lines {
        let mut point = |p: (f64, f64)| match points.iter().find(|(q, _)| *q == p) {
            Some((_, id)) => *id,
            None => {
                let id = sk.add_point(glam::DVec2::new(p.0, p.1) * 1e-3);
                points.push((p, id));
                id
            }
        };
        let (a, b) = (point(a), point(b));
        sk.add_line_between(a, b).unwrap();
    }
    let mut f = ps.new_feature("sketch", &fx.units).unwrap();
    let sketch = f.id;
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(noshape_model::sketch_feature::SketchData { sketch: sk, ..Default::default() })));
    ps.features.push(f);
    let r = fx.regen(&mut reg, &ps);
    let key = r.display.sketches.iter().find(|s| s.feature == sketch).unwrap().regions[0].key.clone();
    let mut f = ps.new_feature("sheetMetalStart", &fx.units).unwrap();
    f.params.set("process", ParamValue::Enum("THICKEN".into()));
    f.params.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
    f.params.set("thickness", expr("5 mm"));
    f.params.set("radius", expr("5 mm"));
    ps.features.push(f);
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let mut f = ps.new_feature(&fx.ty("edgeOrderProbe"), &fx.units).unwrap();
    f.params.set("x", expr("30 mm"));
    f.params.set("y", expr("40 mm"));
    f.params.set("z", expr("0 mm"));
    let probe = f.id;
    ps.features.push(f);
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let out = custom::run::output_of(probe).expect("probe output").output;
    // The sketch region's face (normal +z at z = 0): its edges at the corner, y = 40 then x = 30, as live's JGR, JGZ;
    // at the region's own vertex there (the sketch entity's vertex is on the entities' edges only, live 2059).
    let region = out.lines().find(|l| l.contains(" n 0,0,1 | PT") && !l.ends_with(" | C ")).unwrap_or_else(|| panic!("{out}"));
    let corner = region.split(" | C ").nth(1).unwrap_or_default();
    let at = |p: &str| corner.find(p).unwrap_or_else(|| panic!("{p} in {corner}"));
    assert!(corner.matches('{').count() == 2 && at("N[0,40,0 d 1,0,0 ; 30,40,0") < at("N[30,40,0 d 0,-1,0 ; 30,20,0"), "{region}");
    // The sheet metal definition (the extrude's start cap extracted, at z = 5, normal -z: what std's dogbone gets):
    // its edges as the sketch's lines were drawn (live's JGB … JGd), so y = 40 before x = 30 at that corner too.
    let mut f = ps.new_feature(&fx.ty("edgeOrderProbe"), &fx.units).unwrap();
    f.params.set("x", expr("30 mm"));
    f.params.set("y", expr("40 mm"));
    f.params.set("z", expr("5 mm"));
    f.params.set("definition", ParamValue::Bool(true));
    let probe = f.id;
    ps.features.push(f);
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let out = custom::run::output_of(probe).expect("probe output").output;
    let sheet = out.lines().find(|l| l.contains(" SHEET n 0,0,-1 | PT")).unwrap_or_else(|| panic!("{out}"));
    let corner = sheet.split(" | C ").nth(1).unwrap_or_default();
    let y40 = corner.find(",40,5 d 1,0,0").or_else(|| corner.find(",40,5 d -1,0,0")).unwrap_or_else(|| panic!("the y = 40 edge in {corner}"));
    let x30 = corner.find("30,20,5").unwrap_or_else(|| panic!("the x = 30 edge in {corner}"));
    assert!(corner.matches('{').count() == 2 && y40 < x30, "{sheet}");
    let all = sheet.split(" | A ").nth(1).and_then(|x| x.split(" | B ").next()).unwrap_or_default();
    // Each edge's ends (its own N[start d … ; end d …]), as x,y in mm.
    let ends: Vec<[String; 2]> = all
        .split('{')
        .skip(1)
        .filter_map(|e| e.split(" N[").nth(1))
        .map(|n| {
            let point = |part: &str| part.split(" d ").next().unwrap_or_default().rsplit_once(',').map(|(xy, _)| xy.to_string()).unwrap_or_default();
            let (a, b) = n.split_once(" ; ").unwrap_or_default();
            [point(a), point(b)]
        })
        .collect();
    let lines = [("0,0", "50,0"), ("0,55", "50,55"), ("0,0", "0,20"), ("50,0", "50,55"), ("0,40", "30,40"), ("0,20", "30,20"), ("30,40", "30,20"), ("0,40", "0,55")];
    let order: Vec<Option<usize>> = ends.iter().map(|[a, b]| lines.iter().position(|(p, q)| (a == p && b == q) || (a == q && b == p))).collect();
    assert!(order.len() == 8 && order.windows(2).all(|w| matches!(w, [Some(a), Some(b)] if a < b)), "the sheet's edges in the sketch's order: {ends:?}");
}

/// Transient ids never repeat across the features of a regeneration (Onshape's are unique in the Part Studio): std
/// makes attribute ids from them (assignSMAssociationAttributes), so a later feature's new entity reusing an earlier
/// one's id joined their sheet metal associations (cf-sheet-metal-shaped-flange's Make joint 1).
#[test]
fn transient_ids_are_new_in_every_feature() {
    let src = studio(
        r#"
annotation { "Feature Type Name" : "Id probe" }
export const idProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "b", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * millimeter });
        println(toString(evaluateQuery(context, qCreatedBy(id + "b", EntityType.BODY))[0]));
    });
"#,
    );
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let ids: Vec<_> = (0..2)
        .map(|_| {
            let f = ps.new_feature(&fx.ty("idProbe"), &fx.units).unwrap();
            let id = f.id;
            ps.features.push(f);
            id
        })
        .collect();
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let out: Vec<String> = ids.iter().map(|f| custom::run::output_of(*f).expect("probe output").output).collect();
    assert!(out[0].contains("transientId") && out[0] != out[1], "{out:?}");
}

/// Live 1987 / ui-parity hole-countersink-tab: a Hole opened with a remembered countersink diameter keeps it when the
/// Countersink tab switches the table (std's holeEditLogic copies the V2 sizes, synced from the V3 ones, back).
#[test]
fn hole_countersink_tab_keeps_the_remembered_diameter() {
    let fx = Fixture::new(&studio(""));
    let ps = PartStudio::new();
    let ctx = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &fx.units, &RegenOptions::default()).context;
    let f = PartStudio::new().new_feature("hole", &fx.units).unwrap();
    assert!(custom::std_feature::has_editing_logic("hole"), "std's Hole editing logic");
    let mut p = f.params.clone();
    p.set("unitsSystem", ParamValue::Enum("INCH".into()));
    p.set("styleV2", ParamValue::Enum("SIMPLE".into()));
    p.set("ansiHoleTableEx", ParamValue::Lookup(vec!["Drilled".into(), "1/4 (0.25)".into()]));
    p.set("ansiHoleTable", ParamValue::Lookup(vec!["Drilled".into(), "1/4 (0.25)".into()]));
    p.set("cSinkDiameterV3", ParamValue::Expr(noshape_units::ExprValue::new("13.44 mm")));
    // Opening the dialog (the first run, old = {}).
    if let Some(seeded) = custom::std_feature::editing_logic_in((*ctx).clone(), "hole", f.id, &f.name, &fx.units, &noshape_model::params::ParamValues::default(), &p, &[], true) {
        for (k, v) in seeded.0.into_iter().filter(|(k, _)| f.params.get(k).is_some()) {
            p.set(&k, v);
        }
    }
    let mut c_sink = p.clone();
    c_sink.set("styleV2", ParamValue::Enum("C_SINK".into()));
    let changed = custom::std_feature::editing_logic_in((*ctx).clone(), "hole", f.id, &f.name, &fx.units, &p, &c_sink, &["styleV2".to_string()], true).expect("editing logic ran");
    let d = changed.get("cSinkDiameterV3").or(c_sink.get("cSinkDiameterV3"));
    let mm = match d {
        Some(ParamValue::Expr(e)) => noshape_units::evaluate_as(&e.text, noshape_units::Dim::LENGTH, &fx.units, &std::collections::BTreeMap::new()).map(|q| q.value * 1000.0).unwrap_or(f64::NAN),
        other => panic!("{other:?}"),
    };
    assert!((mm - 13.44).abs() < 1e-6, "{mm} mm");
}

/// A transient face query keeps its face after an offset moved it: not also the faces left where it was on other
/// bodies (cf-box-dovetail-joint's Box Joint: pin0's end face, offset, then drafted, drafted both boards and the
/// pin copies too).
#[test]
fn a_moved_faces_transient_query_keeps_to_its_body() {
    let src = r#"
annotation { "Feature Type Name" : "Moved face" }
export const movedFace = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "board", { "corner1" : vector(-50, 0, 0) * millimeter, "corner2" : vector(50, 12, 100) * millimeter });
        fCuboid(context, id + "pin", { "corner1" : vector(38, 0, 0) * millimeter, "corner2" : vector(50, 12, 100) * millimeter });
        transform(context, id + "copy", { "entities" : qCreatedBy(id + "pin", EntityType.BODY), "transformType" : TransformType.COPY, "makeCopy" : true });
        const bottom = qCoincidesWithPlane(qCreatedBy(id + "pin", EntityType.FACE), XY_PLANE);
        const face = evaluateQuery(context, bottom)[0];
        opOffsetFace(context, id + "offset", { "moveFaces" : face, "offsetDistance" : -20 * millimeter });
        opOffsetFace(context, id + "again", { "moveFaces" : face, "offsetDistance" : -10 * millimeter });
    });
"#;
    let fx = Fixture::new(&studio(src));
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("movedFace"), &fx.units).expect("registered");
    ps.features.push(f);
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let mut lows: Vec<f64> = r.context.bodies.iter().map(|b| (b.shape.bounding_box(false).unwrap().min.z * 1e3).round()).collect();
    lows.sort_by(f64::total_cmp);
    assert_eq!(lows, vec![0.0, 0.0, 30.0], "the board and the copy stay at z 0; the pin's face moved 20 and 10 mm up");
}

/// Live (live2 12-27): setProperty's APPEARANCE colours a part, or one face of it, with its alpha; the last one set counts;
/// a colour in the part's own properties wins over the part's, not over the face's.
#[test]
fn a_feature_colours_its_part_and_its_faces() {
    let fx = Fixture::new(&studio(r#"
annotation { "Feature Type Name" : "Colours" }
export const colours = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(20, 20, 20) * millimeter });
        const part = qCreatedBy(id + "a", EntityType.BODY);
        setProperty(context, { "entities" : qContainsPoint(qOwnedByBody(part, EntityType.FACE), vector(10, 10, 20) * millimeter), "propertyType" : PropertyType.APPEARANCE, "value" : color(0, 0, 1, 0.4) });
        setProperty(context, { "entities" : part, "propertyType" : PropertyType.APPEARANCE, "value" : color(0, 1, 0) });
        setProperty(context, { "entities" : part, "propertyType" : PropertyType.APPEARANCE, "value" : color(1, 0, 0, 0.4) });
        println(getProperty(context, { "entity" : part, "propertyType" : PropertyType.APPEARANCE }).red);
    });
"#));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("colours"), &fx.units).unwrap());
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let [body] = r.display.bodies.as_slice() else { panic!("{} parts", r.display.bodies.len()) };
    let coloured = |b: &noshape_model::display::BodyDisplay| b.face_colors.iter().flatten().copied().collect::<Vec<_>>();
    assert_eq!(body.color, [1.0, 0.0, 0.0, 0.4]);
    assert_eq!(coloured(body), [[0.0, 0.0, 1.0, 0.4]]);
    ps.part_properties.entry(body.id.clone()).or_default().appearance = Some(noshape_model::partstudio::Appearance { color: [0.0, 1.0, 0.0, 0.5] });
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_eq!(r.display.bodies[0].color, [0.0, 1.0, 0.0, 0.5]);
    assert_eq!(coloured(&r.display.bodies[0]), [[0.0, 0.0, 1.0, 0.4]]);
}

/// Live split-names-1227 (two runs): the pieces of a cut have the name and colour of the part they are of, given by code
/// or by hand; one piece renamed or coloured, the first one too, changes alone, and the cut switched off and on again
/// leaves it so.
#[test]
fn a_cuts_pieces_keep_their_parts_name_and_colour() {
    let fx = Fixture::new(&studio(r#"
annotation { "Feature Type Name" : "Two" }
export const two = defineFeature(function(context is Context, id is Id, definition is map)
    precondition { annotation { "Name" : "Named" } definition.named is boolean; }
    {
        for (var b in [["w", 0, "W", color(1, 0, 0)], ["s", 40, "S", color(0, 0, 1)]])
        {
            fCuboid(context, id + b[0], { "corner1" : vector(0, b[1], 0) * millimeter, "corner2" : vector(40, b[1] + 20, 10) * millimeter });
            if (definition.named)
            {
                setProperty(context, { "entities" : qCreatedBy(id + b[0], EntityType.BODY), "propertyType" : PropertyType.NAME, "value" : b[2] });
                setProperty(context, { "entities" : qCreatedBy(id + b[0], EntityType.BODY), "propertyType" : PropertyType.APPEARANCE, "value" : b[3] });
            }
        }
    });
annotation { "Feature Type Name" : "Cut" }
export const cut = defineFeature(function(context is Context, id is Id, definition is map)
    precondition { annotation { "Name" : "One" } definition.one is boolean; }
    {
        const all = qBodyType(qEverything(EntityType.BODY), BodyType.SOLID);
        opPlane(context, id + "p", { "plane" : plane(vector(15, 0, 0) * millimeter, vector(1, 0, 0)), "width" : 0.2 * meter, "height" : 0.2 * meter });
        opSplitPart(context, id + "cut", { "targets" : all, "tool" : qCreatedBy(id + "p", EntityType.BODY) });
        if (definition.one)
        {
            for (var at in [5, 30])
            {
                const piece = qContainsPoint(all, vector(at, 5, 5) * millimeter);
                if (getProperty(context, { "entity" : piece, "propertyType" : PropertyType.NAME }) == "W" && at == 30)
                {
                    setProperty(context, { "entities" : piece, "propertyType" : PropertyType.NAME, "value" : "U" });
                    setProperty(context, { "entities" : piece, "propertyType" : PropertyType.APPEARANCE, "value" : color(0, 1, 0) });
                }
            }
        }
    });
"#));
    let (red, blue, green, cyan) = ([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 1.0, 1.0, 1.0]);
    let make = |named: bool, one: bool| {
        let mut ps = PartStudio::new();
        for (ty, param, on) in [("two", "named", named), ("cut", "one", one)] {
            let mut f = ps.new_feature(&fx.ty(ty), &fx.units).unwrap();
            f.params.set(param, ParamValue::Bool(on));
            ps.features.push(f);
        }
        ps
    };
    let shown = |ps: &PartStudio| {
        let mut r = fx.regen(&mut Regenerator::new(), ps);
        r.display.features.retain(|s| s.status != FeatureStatus::Suppressed);
        assert_ok(&r);
        r.display
    };
    // Each piece by where it is: (x of its low end in mm, y of it, name, colour).
    type Row = (i32, i32, String, [f32; 4]);
    let rows = |d: &noshape_model::display::StudioDisplay| -> Vec<Row> {
        let mut rows: Vec<Row> = d.bodies.iter().filter(|b| b.bounds.is_some()).map(|b| ((b.bounds.unwrap().0.x * 1e3).round() as i32, (b.bounds.unwrap().0.y * 1e3).round() as i32, b.name.clone(), b.color)).collect();
        rows.sort_by_key(|r| (r.1, r.0));
        rows
    };
    let row = |x: i32, y: i32, name: &str, c: [f32; 4]| (x, y, name.to_string(), c);
    let all = [row(0, 0, "W", red), row(15, 0, "W", red), row(0, 40, "S", blue), row(15, 40, "S", blue)];

    // By code, and one piece changed by code after the cut.
    assert_eq!(rows(&shown(&make(true, false))), all);
    let mut one = all.clone();
    one[1] = row(15, 0, "U", green);
    assert_eq!(rows(&shown(&make(true, true))), one);

    // By hand, before the cut.
    let look = |ps: &mut PartStudio, d: &noshape_model::display::StudioDisplay, body: &BodyId, name: &str, color: [f32; 4]| {
        ps.keep_pieces_look(body, &d.pieces);
        let p = ps.part_properties.entry(body.clone()).or_default();
        (p.name, p.appearance) = (Some(name.to_string()), Some(noshape_model::partstudio::Appearance { color }));
    };
    let mut named = make(false, false);
    named.features[1].suppressed = true;
    let d = shown(&named);
    let whole: Vec<BodyId> = d.bodies.iter().map(|b| b.id.clone()).collect();
    look(&mut named, &d, &whole[0], "W", red);
    look(&mut named, &d, &whole[1], "S", blue);
    named.features[1].suppressed = false;
    assert_eq!(rows(&shown(&named)), all);

    // Either piece of the first body alone, then its cut off and on, and the studio saved and read.
    for x in [0, 15] {
        let mut ps = named.clone();
        let d = shown(&ps);
        let piece = d.bodies.iter().find(|b| b.name == "W" && ((b.bounds.unwrap().0.x * 1e3).round() as i32) == x).unwrap().id.clone();
        look(&mut ps, &d, &piece, "X", cyan);
        let mut want = all.clone();
        want[(x / 15) as usize] = row(x, 0, "X", cyan);
        assert_eq!(rows(&shown(&ps)), want, "the piece at x {x}");
        let read: PartStudio = serde_json::from_str(&serde_json::to_string(&ps).unwrap()).unwrap();
        assert_eq!(rows(&shown(&read)), want, "read again, the piece at x {x}");
        ps.features[1].suppressed = true;
        let (name, c) = if piece == whole[0] { ("X", cyan) } else { ("W", red) };
        assert_eq!(rows(&shown(&ps)), [row(0, 0, name, c), row(0, 40, "S", blue)]);
        ps.features[1].suppressed = false;
        assert_eq!(rows(&shown(&ps)), want, "the cut on again, the piece at x {x}");
    }

    // Without names: the first piece named X leaves the second its default name and colour.
    let mut ps = make(false, false);
    let d = shown(&ps);
    let first = d.bodies.iter().find(|b| b.bounds.is_some_and(|q| q.0.x.abs() < 1e-6 && q.0.y.abs() < 1e-6)).unwrap().id.clone();
    let before = rows(&d);
    look(&mut ps, &d, &first, "X", cyan);
    let changed: Vec<Row> = rows(&shown(&ps)).into_iter().zip(before).filter(|(a, b)| a != b).map(|(a, _)| a).collect();
    assert!(matches!(&changed[..], [(_, 0, name, c)] if name == "X" && *c == cyan), "{changed:?}");
}

/// Live (live2 12-27, two runs): a face coloured by a feature keeps its colour through later ones, both halves of a split
/// too, and the faces they make have none of their own; a coloured part's pieces all have its colour.
#[test]
fn a_coloured_face_keeps_its_colour_through_later_features() {
    let later = [
        ("fillet", r#"opFillet(context, id + "f", { "entities" : qContainsPoint(qEverything(EntityType.EDGE), v(10, 0, 20)), "radius" : 3 * millimeter });"#, 1, 1, 20.0),
        ("remove", r#"fCuboid(context, id + "h", { "corner1" : v(5, 5, -5), "corner2" : v(10, 10, 25) });
        opBoolean(context, id + "r", { "tools" : qCreatedBy(id + "h", EntityType.BODY), "targets" : part, "operationType" : BooleanOperationType.SUBTRACTION });"#, 1, 1, 20.0),
        ("split", r#"opPlane(context, id + "p", { "plane" : plane(v(8, 0, 0), vector(1, 0, 0)) });
        opSplitPart(context, id + "s", { "targets" : part, "tool" : qCreatedBy(id + "p", EntityType.BODY) });"#, 2, 2, 20.0),
        ("add", r#"fCuboid(context, id + "h", { "corner1" : v(5, 5, 20), "corner2" : v(10, 10, 25) });
        opBoolean(context, id + "u", { "tools" : qUnion([part, qCreatedBy(id + "h", EntityType.BODY)]), "operationType" : BooleanOperationType.UNION });"#, 1, 1, 20.0),
        ("move", r#"opMoveFace(context, id + "m", { "moveFaces" : top, "transform" : transform(v(0, 0, 5)) });"#, 1, 1, 25.0),
        ("replace", r#"opPlane(context, id + "p", { "plane" : plane(v(0, 0, 25), vector(0, 0, 1)) });
        opReplaceFace(context, id + "r", { "replaceFaces" : top, "templateFace" : qCreatedBy(id + "p", EntityType.FACE) });
        opDeleteBodies(context, id + "d", { "entities" : qCreatedBy(id + "p", EntityType.BODY) });"#, 1, 1, 25.0),
    ];
    for whole in [false, true] {
        for (name, code, parts, faces, height) in later {
            let fx = Fixture::new(&studio(&format!(r#"
function v(x, y, z) {{ return vector(x, y, z) * millimeter; }}
annotation {{ "Feature Type Name" : "Red" }}
export const red = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        fCuboid(context, id + "a", {{ "corner1" : v(0, 0, 0), "corner2" : v(20, 20, 20) }});
        const part = qCreatedBy(id + "a", EntityType.BODY);
        setProperty(context, {{ "entities" : {whole} ? part : qContainsPoint(qOwnedByBody(part, EntityType.FACE), v(10, 10, 20)), "propertyType" : PropertyType.APPEARANCE, "value" : color(1, 0, 0, 0.5) }});
    }});
annotation {{ "Feature Type Name" : "Later" }}
export const later = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        const part = qBodyType(qContainsPoint(qEverything(EntityType.BODY), v(1, 1, 1)), BodyType.SOLID);
        const top = qContainsPoint(qOwnedByBody(part, EntityType.FACE), v(1, 1, 20));
        {code}
    }});
"#)));
            let mut ps = PartStudio::new();
            for ty in ["red", "later"] {
                let f = ps.new_feature(&fx.ty(ty), &fx.units).unwrap();
                ps.features.push(f);
            }
            let r = fx.regen(&mut Regenerator::new(), &ps);
            assert_ok(&r);
            let red = [1.0, 0.0, 0.0, 0.5];
            let solids: Vec<_> = r.display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).collect();
            assert_eq!(solids.len(), parts, "{name}");
            let coloured: Vec<Option<[f32; 4]>> = solids.iter().flat_map(|b| b.face_colors.iter().copied()).filter(Option::is_some).collect();
            if whole {
                assert!(solids.iter().all(|b| b.color == red) && coloured.is_empty(), "{name}");
                continue;
            }
            assert_eq!(coloured, vec![Some(red); faces], "{name}");
            for b in solids {
                assert!(b.color != red, "{name}");
                let i = b.face_colors.iter().position(Option::is_some).unwrap();
                let (low, high) = b.mesh.face_boxes()[i];
                assert!((low.z - height * 1e-3).abs() < 1e-6 && (high.z - height * 1e-3).abs() < 1e-6, "{name}: {low} {high}");
            }
        }
    }
}

/// `sketchEntityQuery` finds a curve under the sketch's id and under its `wireOp`, a dot in the curve's name or not; std's
/// fCone names its axis so.
#[test]
fn a_sketch_curve_is_found_under_the_sketchs_wire_op() {
    let fx = Fixture::new(&studio(r#"
function v(x, y, z) { return vector(x, y, z) * millimeter; }
function nb(context, q) { return size(evaluateQuery(context, q)); }

annotation { "Feature Type Name" : "Wire op" }
export const wireOp = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        const sk = newSketchOnPlane(context, id + "k", { "sketchPlane" : plane(v(0, 0, 0), vector(0, 0, 1)) });
        skLineSegment(sk, "line0", { "start" : vector(0, 0) * millimeter, "end" : vector(0, 10) * millimeter });
        skLineSegment(sk, "line.1", { "start" : vector(0, 10) * millimeter, "end" : vector(5, 10) * millimeter });
        skSolve(sk);
        for (var name in ["line0", "line.1", "line2"])
            println(nb(context, sketchEntityQuery(id + "k", EntityType.EDGE, name)) ~ " " ~ nb(context, sketchEntityQuery(id + "k" + "wireOp", EntityType.EDGE, name)) ~ " "
                ~ nb(context, sketchEntityQuery(id + "k" + "wireOp", EntityType.VERTEX, name ~ ".start")) ~ " " ~ nb(context, sketchEntityQuery(id + "k" + "imprint", EntityType.EDGE, name)));
        for (var top in [3, 0])
        {
            const cone = id + ("c" ~ top);
            fCone(context, cone, { "bottomCenter" : v(0, 0, 0), "topCenter" : v(0, 0, 10), "bottomRadius" : 5 * millimeter, "topRadius" : top * millimeter });
            println(roundToPrecision(evVolume(context, { "entities" : qCreatedBy(cone, EntityType.BODY) }) / millimeter ^ 3, 1));
        }
    });
"#));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("wireOp"), &fx.units).unwrap());
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let out = custom::run::output_of(ps.features[0].id).expect("the run's output").output;
    assert_eq!(out.trim().lines().collect::<Vec<_>>(), ["1 1 1 0", "1 1 1 0", "0 0 0 0", "513.1", "261.8"]);
}

/// A 20 mm cube `b`, a sheet over the part of it from x -5 to `$to` mm (20: the whole cube) at `$z` mm, then `$body`.
const SPLIT_CUBE: &str = r#"
function v(x, y, z) { return vector(x, y, z) * millimeter; }
function nb(context, q) { return size(evaluateQuery(context, q)); }

annotation { "Feature Type Name" : "Split cube" }
export const splitCube = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "b", { "corner1" : v(0, 0, 0), "corner2" : v(20, 20, 20) });
        const b = qCreatedBy(id + "b", EntityType.BODY);
        const points = [[v(-5, -5, $z), v(-5, 25, $z)], [v($to, -5, $z), v($to, 25, $z)]];
        opCreateBSplineSurface(context, id + "w", { "bSplineSurface" : bSplineSurface({ "uDegree" : 1, "vDegree" : 1, "isUPeriodic" : false, "isVPeriodic" : false, "controlPoints" : controlPointMatrix(points) }) });
        const w = qCreatedBy(id + "w", EntityType.BODY);
        $body
    });
"#;

/// What `body` prints in [`SPLIT_CUBE`].
fn split_cube(z: &str, to: &str, body: &str) -> String {
    let fx = Fixture::new(&studio(&SPLIT_CUBE.replace("$z", z).replace("$to", to).replace("$body", body)));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("splitCube"), &fx.units).unwrap());
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    custom::run::output_of(ps.features[0].id).expect("the run's output").output.trim().to_string()
}

/// Live (live2 12-27, two runs): after opSplitPart a query evaluated then names one piece, one evaluated before finds
/// nothing, and what made the body finds both.
#[test]
fn a_query_evaluated_after_a_split_names_one_piece() {
    let out = split_cube("8", "25", r#"
        const before = evaluateQuery(context, b);
        opSplitPart(context, id + "s", { "targets" : b, "tool" : w, "keepTools" : true });
        const all = evaluateQuery(context, qAllNonMeshSolidBodies());
        const hit = evaluateQuery(context, qContainsPoint(qUnion(all), v(10, 10, 2)));
        println(size(all) ~ " " ~ nb(context, all[0]) ~ " " ~ nb(context, all[1]) ~ " " ~ (all[0] == all[1]));
        println(size(hit) ~ " " ~ nb(context, qSubtraction(qUnion(all), qUnion(hit))) ~ " " ~ nb(context, qSubtraction(b, qContainsPoint(b, v(10, 10, 2)))));
        println(nb(context, before[0]) ~ " " ~ nb(context, b));
        opDeleteBodies(context, id + "d", { "entities" : all[0] });
        println(nb(context, qAllNonMeshSolidBodies()));"#);
    assert_eq!(out, "2 1 1 false\n1 1 1\n0 2\n1");
    let out = split_cube("8", "25", r#"
        const before = evaluateQuery(context, b)[0];
        opSplitPart(context, id + "s", { "targets" : b, "tool" : qCreatedBy(makeId("Top"), EntityType.FACE), "keepTools" : true });
        println(nb(context, before));
        opPlane(context, id + "p", { "plane" : plane(v(0, 0, 8), Z_DIRECTION) });
        opSplitPart(context, id + "t", { "targets" : b, "tool" : qCreatedBy(id + "p", EntityType.FACE), "keepType" : SplitOperationKeepType.KEEP_FRONT });
        println(nb(context, before) ~ " " ~ nb(context, b));
        const top = evaluateQuery(context, b)[0];
        fCuboid(context, id + "c", { "corner1" : v(8, -5, 0), "corner2" : v(12, 25, 30) });
        opBoolean(context, id + "u", { "targets" : b, "tools" : qCreatedBy(id + "c", EntityType.BODY), "operationType" : BooleanOperationType.SUBTRACTION });
        println(nb(context, top) ~ " " ~ nb(context, qAllNonMeshSolidBodies()));"#);
    assert_eq!(out, "1\n0 1\n0 2");
}

/// Live (live2 12-27): a picked part finds both pieces after the split, what it was evaluated to before finds nothing.
#[test]
fn a_picked_part_finds_every_piece_of_its_split() {
    let fx = Fixture::new(&studio(&format!("{SPLIT_DRAFT}{SPLIT_PICKED}")));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("roundedBlock"), &fx.units).unwrap());
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let mut f = ps.new_feature(&fx.ty("splitPicked"), &fx.units).unwrap();
    f.params.set("part", ParamValue::Query(vec![Reference::Body(r.context.bodies[0].id.clone())]));
    ps.features.push(f);
    assert_ok(&fx.regen(&mut reg, &ps));
    let out = custom::run::output_of(ps.features[1].id).expect("the run's output").output;
    assert_eq!(out.trim(), "2 0 1 1\n1 1");
}

/// Live (live2 12-27, two runs): a picked part cut in two by a Boolean is both pieces after it, neither made by the cut.
#[test]
fn a_picked_part_finds_every_piece_a_boolean_leaves() {
    let slot = r#"fCuboid(context, id + "t", { "corner1" : vector(-2, -30, -30) * millimeter, "corner2" : vector(2, 30, 30) * millimeter });
        opBoolean(context, id + "s", { "tools" : qCreatedBy(id + "t", EntityType.BODY), "targets" : definition.part, "operationType" : BooleanOperationType.SUBTRACTION });
        println(count(definition.part) ~ " " ~ count(qCreatedBy(id + "s", EntityType.BODY)) ~ " " ~ count(qCreatedBy(id + "s", EntityType.FACE)));
    });
"#;
    let script = format!("{}{slot}", SPLIT_PICKED.split("opSplitPart").next().unwrap());
    let fx = Fixture::new(&studio(&format!("{SPLIT_DRAFT}{script}")));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("roundedBlock"), &fx.units).unwrap());
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let mut f = ps.new_feature(&fx.ty("splitPicked"), &fx.units).unwrap();
    f.params.set("part", ParamValue::Query(vec![Reference::Body(r.context.bodies[0].id.clone())]));
    ps.features.push(f);
    assert_ok(&fx.regen(&mut reg, &ps));
    assert_eq!(custom::run::output_of(ps.features[1].id).expect("the run's output").output.trim(), "2 0 2");
}

const SPLIT_PICKED: &str = r#"
annotation { "Feature Type Name" : "Split picked" }
export const splitPicked = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Part", "Filter" : EntityType.BODY && BodyType.SOLID }
        definition.part is Query;
    }
    {
        const count = function(q) { return size(evaluateQuery(context, q)); };
        const before = evaluateQuery(context, definition.part)[0];
        opSplitPart(context, id + "s", { "targets" : definition.part, "tool" : qCreatedBy(makeId("Top"), EntityType.FACE) });
        const parts = evaluateQuery(context, definition.part);
        println(size(parts) ~ " " ~ count(before) ~ " " ~ count(parts[0]) ~ " " ~ count(parts[1]));
        opDeleteBodies(context, id + "d", { "entities" : parts[0] });
        println(count(definition.part) ~ " " ~ count(parts[1]));
    });
"#;

/// Live (live2 12-27, two runs): both pieces opSplitPart leaves carry the body's attributes, and both halves of a face
/// and of an edge it cuts carry theirs.
#[test]
fn both_pieces_of_a_split_carry_its_attributes() {
    let out = split_cube("8", "25", r#"
        const side = qContainsPoint(qCreatedBy(id + "b", EntityType.FACE), v(10, 0, 2));
        const upright = qContainsPoint(qCreatedBy(id + "b", EntityType.EDGE), v(0, 0, 2));
        setAttribute(context, { "entities" : b, "name" : "k", "attribute" : "grey" });
        setAttribute(context, { "entities" : side, "name" : "f", "attribute" : "front" });
        setAttribute(context, { "entities" : upright, "name" : "e", "attribute" : "corner" });
        opSplitPart(context, id + "s", { "targets" : qHasAttributeWithValue("k", "grey"), "tool" : w, "keepTools" : true });
        for (var part in evaluateQuery(context, qAllNonMeshSolidBodies()))
            println(getAttribute(context, { "entity" : part, "name" : "k" }));
        println(nb(context, qHasAttributeWithValue("k", "grey")) ~ " " ~ nb(context, qHasAttributeWithValue("f", "front")) ~ " " ~ nb(context, qHasAttributeWithValue("e", "corner")));
        for (var half in evaluateQuery(context, qHasAttribute("f")))
            println(getAttribute(context, { "entity" : half, "name" : "f" }));"#);
    assert_eq!(out, "grey\ngrey\n2 2 2\nfront\nfront");
}

/// Live (live2 12-27, two runs): a tool that misses the body is the operation's info, the feature fine; one that ends
/// inside it throws and leaves the body whole.
#[test]
fn a_split_that_cuts_nothing_says_so() {
    let out = split_cube("50", "25", r#"
        opSplitPart(context, id + "s", { "targets" : b, "tool" : w, "keepTools" : true });
        println(nb(context, b));
        const status = getFeatureStatus(context, id + "s");
        println(status.statusEnum ~ " " ~ status.statusType);"#);
    assert_eq!(out, "1\nSPLIT_NO_CHANGE INFO");
    let out = split_cube("8", "12", r#"
        try
        {
            opSplitPart(context, id + "s", { "targets" : b, "tool" : w, "keepTools" : true });
            println("cut");
        }
        catch (error)
        {
            println(error.message);
        }
        println(nb(context, qAllNonMeshSolidBodies()));"#);
    assert_eq!(out, "SPLIT_FAILED\n1");
}

/// The user's goggles model (12-27): a sheet that ends inside the body leaves its slit when nothing catches the error (live
/// fails there), and a second sheet that meets it takes the piece off.
#[test]
fn a_second_split_finishes_the_first_ones_slit() {
    let out = split_cube("8", "12", r#"
        opSplitPart(context, id + "s", { "targets" : b, "tool" : w, "keepTools" : true });
        const status = getFeatureStatus(context, id + "s");
        println(status.statusEnum ~ " " ~ status.statusType ~ " " ~ nb(context, b));
        opPlane(context, id + "p", { "plane" : plane(vector(10, 0, 0) * millimeter, vector(1, 0, 0)), "width" : 100 * millimeter, "height" : 100 * millimeter });
        opSplitPart(context, id + "t", { "targets" : b, "tool" : qCreatedBy(id + "p", EntityType.BODY), "keepTools" : true });
        for (var piece in evaluateQuery(context, b))
        {
            println(round(evVolume(context, { "entities" : piece }) / millimeter ^ 3));
        }"#);
    let mut lines = out.lines();
    assert_eq!(lines.next(), Some("SPLIT_FAILED INFO 1"));
    let mut volumes: Vec<f64> = lines.map(|l| l.parse().unwrap()).collect();
    volumes.sort_by(f64::total_cmp);
    // the last piece keeps the rest of the slit, whose sides count a little in its volume
    assert!(volumes.len() == 3 && volumes[..2] == [1600.0, 2400.0] && (volumes[2] - 4000.0).abs() < 40.0, "{volumes:?}");
}

/// Live (live2 12-27): without keepTools opSplitPart takes its tool away and leaves every piece, whichever was made first,
/// over two targets too; of two tools only the first cuts, the second stays.
#[test]
fn a_split_without_its_tools_leaves_every_piece() {
    let left = r#"
        var volumes = [];
        for (var part in evaluateQuery(context, qAllNonMeshSolidBodies()))
            volumes = append(volumes, round(evVolume(context, { "entities" : part }) / millimeter ^ 3));
        println(sort(volumes, function(p, q) { return p - q; }) ~ " " ~ nb(context, qConstructionFilter(qBodyType(qEverything(EntityType.BODY), BodyType.SHEET), ConstructionObject.NO)));"#;
    let older = r#"
        fCuboid(context, id + "c", { "corner1" : v(0, 0, 0), "corner2" : v(20, 20, 20) });
        opDeleteBodies(context, id + "d", { "entities" : b });
        const c = qCreatedBy(id + "c", EntityType.BODY);"#;
    let second = r#"
        fCuboid(context, id + "c", { "corner1" : v(0, 0, 0), "corner2" : v(10, 10, 20) });
        const c = qCreatedBy(id + "c", EntityType.BODY);"#;
    let another = r#"
        opPattern(context, id + "p", { "entities" : w, "transforms" : [transform(v(0, 0, 4))], "instanceNames" : ["up"] });"#;
    for keep in ["", r#", "keepTools" : false"#] {
        for (case, setup, targets, tool, want) in [
            ("the tool after the target", "", "b", "w", "[ 3200 , 4800 ] 0"),
            ("the tool before the target", older, "c", "w", "[ 3200 , 4800 ] 0"),
            ("two targets", second, "qUnion([b, c])", "w", "[ 800 , 1200 , 3200 , 4800 ] 0"),
            ("two tools", another, "b", r#"qUnion([w, qCreatedBy(id + "p", EntityType.BODY)])"#, "[ 3200 , 4800 ] 1"),
        ] {
            let out = split_cube("8", "25", &format!(r#"{setup}
        opSplitPart(context, id + "s", {{ "targets" : {targets}, "tool" : {tool}{keep} }});{left}"#));
            assert_eq!(out, want, "{case}{keep}");
        }
    }
}

/// Live (live2 12-27, two runs): the pieces a cut leaves are made by what made the body, none by the cut; the walls it left
/// are the cut's.
#[test]
fn pieces_are_created_by_what_made_the_body() {
    let count = |cut: &str| {
        split_cube("8", "25", &format!(
            r#"
        {cut}
        const cutter = id + "cut";
        println(nb(context, b) ~ " " ~ nb(context, qCreatedBy(cutter, EntityType.BODY)) ~ " " ~ nb(context, qCreatedBy(id + "b", EntityType.FACE)) ~ " " ~ nb(context, qCreatedBy(cutter, EntityType.FACE)));"#
        ))
    };
    let slot = r#"fCuboid(context, id + "t", { "corner1" : v(8, -5, -5), "corner2" : v(12, 25, 25) });
        opBoolean(context, id + "cut", { "tools" : qCreatedBy(id + "t", EntityType.BODY), "targets" : b, "operationType" : BooleanOperationType.SUBTRACTION });
        println(nb(context, qCreatedBy(id + "t", EntityType.BODY)));"#;
    assert_eq!(count(slot), "0\n2 0 10 2");
    assert!(count(r#"opSplitPart(context, id + "cut", { "targets" : b, "tool" : w, "keepTools" : true });"#).starts_with("2 0 "));
}

/// What opSplitPart says of the cube cut by `tool`, which `setup` makes, and the volumes left, sorted.
fn split_cube_by(setup: &str, tool: &str, more: &str) -> String {
    let out = split_cube("50", "25", &format!(
        r#"
        {setup}
        const tool = {tool};
        var said = "OK";
        try
        {{
            opSplitPart(context, id + "s", {{ "targets" : b, "tool" : tool, "keepTools" : true{more} }});
            const status = getFeatureStatus(context, id + "s");
            if (toString(status.statusType) == "INFO")
                said = status.statusEnum;
        }}
        catch (error)
        {{
            said = error.message;
        }}
        println(said);
        for (var part in evaluateQuery(context, b))
            println(roundToPrecision(evVolume(context, {{ "entities" : part }}) / millimeter ^ 3, 1));"#
    ));
    let mut lines = out.lines();
    let said = lines.next().unwrap_or_default().to_string();
    let mut volumes: Vec<&str> = lines.collect();
    volumes.sort();
    format!("{said} {}", volumes.join(" "))
}

const TRIMMED: &str = r#", "useTrimmed" : true"#;

/// Live (live2 12-27, two runs): a flat face as opSplitPart's tool cuts with its whole plane, wherever it lies; with
/// useTrimmed as it is: beside the body nothing is cut, over a part of it the operation fails, over all of it it cuts.
#[test]
fn a_flat_face_splits_with_its_whole_plane_unless_trimmed() {
    let cut = |corners: &str, more: &str| split_cube_by(&format!(r#"fCuboid(context, id + "c", {{ {corners} }});"#), r#"qContainsPoint(qCreatedBy(id + "c", EntityType.FACE), v(25, 10, 8))"#, more);
    let (beside, over_part, over_all) = (
        r#""corner1" : v(22, 0, 0), "corner2" : v(40, 20, 8)"#,
        r#""corner1" : v(10, -5, 0), "corner2" : v(40, 25, 8)"#,
        r#""corner1" : v(-5, -5, 0), "corner2" : v(40, 25, 8)"#,
    );
    for corners in [beside, over_part, over_all] {
        assert_eq!(cut(corners, ""), "OK 3200 4800", "{corners}");
        assert_eq!(cut(corners, r#", "keepType" : SplitOperationKeepType.KEEP_FRONT"#), "OK 4800", "{corners}");
    }
    assert_eq!(cut(beside, TRIMMED), "SPLIT_NO_CHANGE 8000");
    assert_eq!(cut(over_part, TRIMMED), "SPLIT_FAILED 8000");
    assert_eq!(cut(over_all, TRIMMED), "OK 3200 4800");
}

/// Live (live2 12-27): a sheet of one flat or round face cuts with its endless surface as a picked face does, wherever it
/// ends, unless useTrimmed; two faces joined end where they end.
#[test]
fn a_sheet_of_one_flat_or_round_face_splits_as_its_endless_surface() {
    let cut = |draw: &str, plane: &str, depth: &str, more: &str| {
        split_cube_by(
            &format!(
                r#"
        const sk = newSketchOnPlane(context, id + "sk", {{ "sketchPlane" : {plane} }});
        {draw}
        skSolve(sk);
        opExtrude(context, id + "e", {{ "entities" : qCreatedBy(id + "sk", EntityType.EDGE), "direction" : {plane}.normal, "endBound" : BoundingType.BLIND, "endDepth" : {depth} * millimeter }});"#
            ),
            r#"qBodyType(qCreatedBy(id + "e", EntityType.BODY), BodyType.SHEET)"#,
            more,
        )
    };
    let side = "plane(v(-5, 0, 0), vector(1, 0, 0), vector(0, 1, 0))";
    let line = |name: &str, a: &str, b: &str| format!(r#"skLineSegment(sk, "{name}", {{ "start" : vector({a}) * millimeter, "end" : vector({b}) * millimeter }});"#);
    let inside = line("l", "-5, 8", "15, 8");
    assert_eq!(cut(&inside, side, "30", ""), "OK 3200 4800");
    assert_eq!(cut(&inside, side, "30", TRIMMED), "SPLIT_FAILED 8000");
    let beside = line("l", "25, 8", "35, 8");
    assert_eq!(cut(&beside, side, "30", ""), "OK 3200 4800");
    assert_eq!(cut(&beside, side, "30", TRIMMED), "SPLIT_NO_CHANGE 8000");
    let half = r#"skArc(sk, "a", { "start" : vector(15, 10) * millimeter, "mid" : vector(10, 15) * millimeter, "end" : vector(5, 10) * millimeter });"#;
    let bottom = "plane(v(0, 0, 0), vector(0, 0, 1), vector(1, 0, 0))";
    assert_eq!(cut(half, bottom, "8", ""), "OK 1570.8 6429.2");
    assert_eq!(cut(half, bottom, "8", TRIMMED), "SPLIT_FAILED 8000");
    let bent = line("l", "-5, 8", "10, 8") + &line("m", "10, 8", "15, 10");
    assert_eq!(cut(&bent, side, "30", ""), "SPLIT_FAILED 8000");
}

const SPLIT_DRAFT: &str = r#"
annotation { "Feature Type Name" : "Rounded block" }
export const roundedBlock = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        fCuboid(context, id + "box", { "corner1" : vector(-20, -15, -10) * millimeter, "corner2" : vector(20, 15, 10) * millimeter });
        opFillet(context, id + "round", { "entities" : qParallelEdges(qCreatedBy(id + "box", EntityType.EDGE), Z_DIRECTION), "radius" : 3 * millimeter });
    });

annotation { "Feature Type Name" : "Two-sided draft" }
export const twoSidedDraft = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Part", "Filter" : EntityType.BODY && BodyType.SOLID }
        definition.part is Query;
    }
    {
        const top = qCreatedBy(makeId("Top"), EntityType.FACE);
        splitPart(context, id + "split", { "targets" : definition.part, "tool" : top });
        draft(context, id + "front", { "neutralPlane" : top, "draftFaces" : qSplitBy(id + "split", EntityType.FACE, false), "angle" : 5 * degree, "pullDirection" : false, "reFillet" : true });
        draft(context, id + "back", { "neutralPlane" : top, "draftFaces" : qSplitBy(id + "split", EntityType.FACE, true), "angle" : 5 * degree, "pullDirection" : true, "reFillet" : true });
        booleanBodies(context, id + "union", { "tools" : definition.part, "operationType" : BooleanOperationType.UNION });
    });
"#;

/// A part split in two, each side drafted by std `draft` with Reapply fillet, then the part's own query unioned (as
/// the community "Part Draft" feature, cf-part-draft, whose Part Draft 1 / 2 are live's to their counts and volume
/// bands): opDraft re-rolls the fillets it drafts past (R3 cylinders again, not cones), and the part's query finds both
/// halves the split made (live unions them; ours found only the half that kept the part's id).
#[test]
fn a_split_part_drafted_both_sides_with_reapplied_fillets_unions_again() {
    let fx = Fixture::new(&studio(SPLIT_DRAFT));
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("roundedBlock"), &fx.units).unwrap());
    let mut reg = Regenerator::new();
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    let mut f = ps.new_feature(&fx.ty("twoSidedDraft"), &fx.units).unwrap();
    f.params.set("part", ParamValue::Query(vec![Reference::Body(r.context.bodies[0].id.clone())]));
    ps.features.push(f);
    let r = fx.regen(&mut reg, &ps);
    assert_ok(&r);
    assert_eq!(r.context.bodies.len(), 1, "the two drafted halves unioned");
    let radii: Vec<f64> = r.context.bodies[0].shape.faces().iter().filter_map(|f| match f.face_surface().unwrap() {
        noshape_kernel::Surface::Cylinder { radius, .. } => Some(radius),
        _ => None,
    }).collect();
    assert_eq!(radii.len(), 8, "4 rounds a side, re-rolled: {radii:?}");
    assert!(radii.iter().all(|r| (r - 0.003).abs() < 1e-9), "{radii:?}");
    // Each half narrows away from the split, 5°: the section (40 - 2 z t) x (30 - 2 z t), less its rounds.
    let (a, b, h, t) = (40.0, 30.0, 10.0, 5f64.to_radians().tan());
    let half = a * b * h - (a + b) * t * h * h + 4.0 / 3.0 * t * t * h.powi(3) - (4.0 - PI) * 9.0 * h;
    let v = total_volume(&r) * 1e9;
    assert!((v / (2.0 * half) - 1.0).abs() < 1e-3, "{v} mm³, about {}", 2.0 * half);
}

/// A sketch's bodies, edges and vertices in FeatureScript are live's (core's "imprint probe 1", SKETCH-IMPRINT-TOPOLOGY,
/// SKETCH-BODIES-PER-ENTITY): a wire body per curve with end vertices of its own (a rectangle 8 edge ends), a point
/// body per point that is no curve's end (a circle's centre), one sheet for the regions (on a face the face's edges and
/// vertices in it); deleting, moving or patterning one curve's wire acts on that wire alone.
#[test]
fn a_sketchs_bodies_edges_and_vertices_are_lives() {
    use glam::DVec2;
    use noshape_model::reference::DatumPlane;
    use noshape_model::sketch_feature::SketchData;
    let units = UnitPrefs::default();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut ps = PartStudio::new();
    let add_sketch = |ps: &mut PartStudio, plane: Reference, draw: &dyn Fn(&mut noshape_sketch::Sketch)| {
        let mut sk = noshape_sketch::Sketch::new();
        draw(&mut sk);
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![plane]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        let id = f.id;
        ps.features.push(f);
        id
    };
    let top = Reference::Plane(DatumPlane::Top);
    let rect = add_sketch(&mut ps, top.clone(), &|s| { s.corner_rectangle(mm(0.0, 0.0), mm(20.0, 10.0)); });
    let circle = add_sketch(&mut ps, top.clone(), &|s| { s.add_circle(mm(100.0, 0.0), 0.005); });
    let line = add_sketch(&mut ps, top.clone(), &|s| { s.add_line(mm(200.0, 0.0), mm(230.0, 0.0)); });
    let block = add_sketch(&mut ps, top.clone(), &|s| { s.corner_rectangle(mm(-30.0, -20.0), mm(30.0, 20.0)); });
    let mut reg = Regenerator::new();
    let fx0 = Fixture::new(&studio(""));
    let key = fx0.regen(&mut reg, &ps).display.sketches.iter().find(|s| s.feature == block).unwrap().regions[0].key.clone();
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: block, key }]));
    ex.params.set("depth", expr("10 mm"));
    ps.features.push(ex);
    let r = fx0.regen(&mut reg, &ps);
    let topf = r.context.bodies[0].faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).unwrap().clone();
    let fcircle = add_sketch(&mut ps, Reference::Face((*topf).clone()), &|s| { s.add_circle(mm(0.0, 0.0), 0.005); });
    let fline = add_sketch(&mut ps, Reference::Face((*topf).clone()), &|s| { s.add_line(mm(-40.0, 0.0), mm(40.0, 0.0)); });
    let mut body = String::from(r#"
function counts(context is Context, q is Query) returns string
{
    var out = "";
    for (var t in [EntityType.BODY, EntityType.EDGE, EntityType.VERTEX])
        out = out ~ size(evaluateQuery(context, qEntityFilter(q, t))) ~ " ";
    for (var t in [BodyType.WIRE, BodyType.POINT, BodyType.SHEET])
        out = out ~ size(evaluateQuery(context, qBodyType(qEntityFilter(q, EntityType.BODY), t))) ~ " ";
    return out;
}
annotation { "Feature Type Name" : "Sketch topology" }
export const sketchTopology = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
"#);
    for (name, f) in [("rect", rect), ("circle", circle), ("line", line), ("face circle", fcircle), ("face line", fline)] {
        body += &format!("        println(\"{name} \" ~ counts(context, qCreatedBy(makeId(\"{f}\"))));\n");
    }
    body += &format!(r#"
        const rect = qCreatedBy(makeId("{rect}"));
        const wires = evaluateQuery(context, qBodyType(qEntityFilter(rect, EntityType.BODY), BodyType.WIRE));
        const wire = wires[0];
        const edge = qOwnedByBody(wire, EntityType.EDGE);
        println("wire edge " ~ size(evaluateQuery(context, edge)) ~ " " ~ size(evaluateQuery(context, qOwnedByBody(wire, EntityType.VERTEX))));
        opPattern(context, id + "pattern", {{ "entities" : wire, "transforms" : [transform(vector(0, 0, 20) * millimeter)], "instanceNames" : ["1"] }});
        println("pattern " ~ counts(context, qCreatedBy(id + "pattern")) ~ "| rect " ~ counts(context, rect));
        opTransform(context, id + "move", {{ "bodies" : wire, "transform" : transform(vector(0, 0, 10) * millimeter) }});
        const z = function(q) {{ return round(evBox3d(context, {{ "topology" : q }}).minCorner[2] / millimeter); }};
        println("moved " ~ z(edge) ~ " " ~ z(qOwnedByBody(wires[1], EntityType.EDGE)) ~ " | rect " ~ counts(context, rect));
        opDeleteBodies(context, id + "delete", {{ "entities" : wire }});
        println("deleted | rect " ~ counts(context, rect));
    }});
"#);
    let fx = Fixture::new(&studio(&body));
    let f = ps.new_feature(&fx.ty("sketchTopology"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let out = custom::run::output_of(fid).expect("output").output;
    // (bodies, edges, vertices; wires, points, sheets: live's on Top, the face's edges and vertices live's)
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            "rect 5 8 12 4 0 1 ",
            "circle 3 2 1 1 1 1 ",
            "line 1 1 2 1 0 0 ",
            "face circle 3 6 5 1 1 1 ",
            "face line 2 8 8 1 0 1 ",
            "wire edge 1 2",
            "pattern 1 1 2 1 0 0 | rect 5 8 12 4 0 1 ",
            "moved 10 0 | rect 5 8 12 4 0 1 ",
            "deleted | rect 4 7 10 3 0 1 ",
        ]
    );
}

/// A scaled pattern copy of a sketch's wire is scaled too (std Hem copies its arc at another radius, then scales the
/// extruded copy back: c2-cov2-sm-hem-jog's closed hem): a circle twice as large round the same centre.
#[test]
fn a_scaled_pattern_copy_of_a_sketch_wire_is_scaled() {
    use glam::DVec2;
    use noshape_model::reference::DatumPlane;
    use noshape_model::sketch_feature::SketchData;
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.1, 0.0), 0.005);
    let mut f = ps.new_feature("sketch", &units).unwrap();
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let circle = f.id;
    ps.features.push(f);
    let body = format!(r#"
annotation {{ "Feature Type Name" : "Scaled copy" }}
export const scaledCopy = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{}}
    {{
        const wire = qBodyType(qEntityFilter(qCreatedBy(makeId("{circle}")), EntityType.BODY), BodyType.WIRE);
        opPattern(context, id + "pattern", {{ "entities" : wire, "transforms" : [scaleUniformly(2, vector(100, 0, 0) * millimeter)], "instanceNames" : ["1"] }});
        const b = evBox3d(context, {{ "topology" : qCreatedBy(id + "pattern", EntityType.EDGE) }});
        println(round(b.minCorner[0] / millimeter) ~ " " ~ round(b.maxCorner[0] / millimeter) ~ " " ~ round(b.minCorner[1] / millimeter) ~ " " ~ round(b.maxCorner[1] / millimeter));
    }});
"#);
    let fx = Fixture::new(&studio(&body));
    let f = ps.new_feature(&fx.ty("scaledCopy"), &fx.units).unwrap();
    let fid = f.id;
    ps.features.push(f);
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let out = custom::run::output_of(fid).expect("output").output;
    assert_eq!(out.trim(), "90 110 -10 10");
}

const DISK: &str = r#"
annotation { "Feature Type Name" : "Disk" }
export const disk = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        const sk = newSketchOnPlane(context, id + "sk", { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skCircle(sk, "addendum", { "center" : vector(0, 0) * meter, "radius" : 10 * millimeter });
        skSolve(sk);
        opExtrude(context, id + "blank", { "entities" : qSketchRegion(id + "sk"), "direction" : vector(0, 0, 1),
                "endBound" : BoundingType.BLIND, "endDepth" : 5 * millimeter });
        opDeleteBodies(context, id + "delete", { "entities" : qCreatedBy(id + "sk", EntityType.BODY) });
        fCuboid(context, id + "n1", { "corner1" : vector(8, -1, -1) * millimeter, "corner2" : vector(11, 1, 6) * millimeter });
        fCuboid(context, id + "n2", { "corner1" : vector(-11, -1, -1) * millimeter, "corner2" : vector(-8, 1, 6) * millimeter });
        opBoolean(context, id + "notches", { "tools" : qUnion([qCreatedBy(id + "n1", EntityType.BODY), qCreatedBy(id + "n2", EntityType.BODY)]),
                "targets" : qCreatedBy(id + "blank", EntityType.BODY), "operationType" : BooleanOperationType.SUBTRACTION });
    });
"#;

/// A two-offset chamfer's first distance on a custom feature's faces goes by its operation's entity order, as on an
/// extrude's (live G37: the profile's side before the end cap): the Spur gear's tip arcs in asm-hand-drill-pinslot,
/// 0.2 mm along the tip cylinder and 1.6 mm into the end face (live's 15 cones 0.2 mm deep, core/qhd).
#[test]
fn two_offset_chamfer_on_a_custom_features_faces_measures_as_live() {
    let fx = Fixture::new(&studio(DISK));
    let opts = fx.opts();
    let mut ps = PartStudio::new();
    ps.features.push(ps.new_feature(&fx.ty("disk"), &fx.units).unwrap());
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    assert_ok(&r);
    let body = &r.context.bodies[0];
    let top: Vec<Reference> = (0..body.edges.len())
        .filter(|&i| {
            let e = body.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).unwrap().edge_info().unwrap();
            e.start.z > 0.0049 && e.end.z > 0.0049 && matches!(e.curve, noshape_kernel::Curve::Circle { .. })
        })
        .map(|i| Reference::Edge((*body.edges[i]).clone()))
        .collect();
    assert_eq!(top.len(), 2, "the top circle's two arcs between the notches: {:?}", body.edges);
    let sides = |r: &RegenResult| r.context.bodies[0].shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).map(|f| f.area().unwrap()).sum::<f64>();
    let before = sides(&r);
    let mut chamfer = ps.new_feature("chamfer", &fx.units).unwrap();
    chamfer.params.set("entities", ParamValue::Query(top));
    chamfer.params.set("chamferType", ParamValue::Enum("TWO_OFFSETS".into()));
    chamfer.params.set("width1", expr("0.2 mm"));
    chamfer.params.set("width2", expr("1.6 mm"));
    ps.features.push(chamfer);
    let r = reg.regenerate(&ps, &ConfigValues::default(), &fx.units, &opts);
    assert_ok(&r);
    // (The tip cylinder in two pieces, as the gear's: 0.2 mm off its 5 mm, 4.8 / 5 of it left; 1.6 mm off, 3.4 / 5.)
    let kept = sides(&r) / before;
    assert!((kept - 0.96).abs() < 1e-6, "the cylinder keeps {kept} of its area, 0.96 with 0.2 mm off it");
}

/// GearLab's tooth profile (two fit-spline involutes, a tip line, a root arc and two radial lines; asm-isaac-ball
/// 8f5622): `Fill` of `qLoopEdges(qSketchRegion(sketch))` found no edges ("(FILL) Failed to create cylindrical involute
/// tooth profile."); live builds the gear.
#[test]
fn a_sketch_regions_loop_edges_are_its_edges() {
    let src = studio(r#"
annotation { "Feature Type Name" : "Tooth profile" }
export const toothProfile = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        const rb = 20 * cos(20 * degree) * millimeter;
        const rd = 18.75 * millimeter;
        const ra = 21 * millimeter;
        const inv = function(r) { const a = acos(rb / r); return tan(a) - a / radian; };
        const tw = PI / 80 + inv(20 * millimeter);
        var invA = [];
        var invB = [];
        for (var i = 0; i < 10; i += 1)
        {
            const r = rb + i * (ra - rb) / 9;
            const phi = (inv(r) - tw) * radian;
            invA = append(invA, vector(r * cos(phi), r * sin(phi)));
            invB = append(invB, vector(r * cos(-phi), r * sin(-phi)));
        }
        const root = [vector(rd * cos(-tw * radian), rd * sin(-tw * radian)), vector(rd, 0 * millimeter), vector(rd * cos(tw * radian), rd * sin(tw * radian))];
        const sketchId = id + "sketch";
        const sketch = newSketchOnPlane(context, sketchId, { "sketchPlane" : plane(vector(0, 0, 0) * meter, vector(0, 0, 1)) });
        skFitSpline(sketch, "a", { "points" : invA });
        skFitSpline(sketch, "b", { "points" : invB });
        skLineSegment(sketch, "tip", { "start" : invA[9], "end" : invB[9] });
        skArc(sketch, "root", { "start" : root[0], "mid" : root[1], "end" : root[2] });
        skLineSegment(sketch, "la", { "start" : invA[0], "end" : root[0] });
        skLineSegment(sketch, "lb", { "start" : invB[0], "end" : root[2] });
        skSolve(sketch);
        const n = size(evaluateQuery(context, qSketchRegion(sketchId)));
        const e = size(evaluateQuery(context, qLoopEdges(qSketchRegion(sketchId))));
        if (n != 1 || e != 6)
            throw regenError("regions " ~ n ~ ", loop edges " ~ e);
    });
"#);
    let fx = Fixture::new(&src);
    let mut ps = PartStudio::new();
    let f = ps.new_feature(&fx.ty("toothProfile"), &fx.units).unwrap();
    ps.features.push(f);
    let mut reg = Regenerator::new();
    assert_ok(&fx.regen(&mut reg, &ps));
}

/// 850efe (50+ Feature Studios): the notices icon's compile of a committed studio is the regeneration's, from the cache
/// (two keys per studio overran it, and the title bar recompiled every studio on every draw: 300-500 ms); the studios'
/// key changes with a source.
#[test]
fn a_documents_notices_compile_is_the_regenerations() {
    let mut doc = Document::new();
    let a = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(&studio(SHAPES))));
    doc.add_tab("Feature Studio 2", TabContent::FeatureStudio(FeatureStudio::new(&studio(""))));
    let scripts = DocumentScripts::from_document(&doc);
    let regen = scripts.studios().find(|s| s.0 == a).map(|s| s.2.clone()).expect("studio 1 compiled");
    let imports = custom::doc_imports(&doc);
    let src = imports.studios().find(|s| s.0 == a).map(|s| s.1.to_string()).expect("studio 1's source");
    assert!(std::sync::Arc::ptr_eq(&custom::compile_with_imports(&imports, a, &src), &regen), "the regeneration's compile, not another");
    let key = imports.key();
    if let Some(TabContent::FeatureStudio(f)) = doc.tab_mut(a).map(|t| &mut t.content) {
        f.source.push_str("\n// edited\n");
    }
    assert_ne!(custom::doc_imports(&doc).key(), key, "a new key for an edited studio");
}

const HOSE: &str = r#"
annotation { "Feature Type Name" : "Hose" }
export const hose = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Shell" }
        definition.shell is boolean;
    }
    {
        const p = [vector(0, 0, 0), vector(0, 0, 50), vector(30, 0, 80), vector(80, 0, 80)];
        const d = [[vector(0, 0, 50), vector(0, 0, 50)], [vector(0, 0, 40), vector(40, 0, 0)], [vector(50, 0, 0), vector(50, 0, 0)]];
        var path = qUnion([]);
        for (var i = 0; i < 3; i += 1)
        {
            opFitSpline(context, id + ("fit" ~ i), { "points" : [p[i] * millimeter, p[i + 1] * millimeter], "startDerivative" : d[i][0] * millimeter, "endDerivative" : d[i][1] * millimeter });
            path = qUnion([path, qCreatedBy(id + ("fit" ~ i), EntityType.EDGE)]);
        }
        const sketch = newSketchOnPlane(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * millimeter, vector(0, 0, 1)) });
        skCircle(sketch, "circle", { "center" : vector(0, 0) * millimeter, "radius" : 5 * millimeter });
        skSolve(sketch);
        opSweep(context, id + "sweep", { "profiles" : qSketchRegion(id + "sketch", false), "path" : path });
        if (definition.shell)
            opShell(context, id + "shell", { "entities" : qGeometry(qCreatedBy(id + "sweep", EntityType.FACE), GeometryType.PLANE), "thickness" : -1 * millimeter });
    });
"#;

const TIGHT_TUBE: &str = r#"
annotation { "Feature Type Name" : "Tight tube" }
export const tightTube = defineFeature(function(context is Context, id is Id, definition is map)
    precondition { }
    {
        const mm = millimeter;
        const path = newSketchOnPlane(context, id + "path", { "sketchPlane" : plane(vector(0, 0, 0) * mm, vector(0, -1, 0), vector(1, 0, 0)) });
        skLineSegment(path, "line", { "start" : vector(0, 0) * mm, "end" : vector(0, 30) * mm });
        skArc(path, "bend", { "start" : vector(0, 30) * mm, "mid" : vector(2 - sqrt(2), 30 + sqrt(2)) * mm, "end" : vector(2, 32) * mm });
        skSolve(path);
        const sketch = newSketchOnPlane(context, id + "sketch", { "sketchPlane" : plane(vector(0, 0, 0) * mm, vector(0, 0, 1)) });
        skCircle(sketch, "circle", { "center" : vector(0, 0) * mm, "radius" : 3 * mm });
        skSolve(sketch);
        opSweep(context, id + "sweep", { "profiles" : qSketchRegion(id + "sketch", false), "path" : qCreatedBy(id + "path", EntityType.EDGE) });
        if (size(evaluateQuery(context, qCapEntity(id + "sweep", CapType.EITHER, EntityType.FACE))) != 2)
            throw regenError("The tube has two ends");
    });
"#;

/// `opSweep` round a bend tighter than its profile (R2, a disc of Ø6) makes all the disc passes through, as the Sweep
/// feature: one solid of 939.033 mm³ with its two ends.
#[test]
fn a_custom_sweep_round_a_tight_bend_makes_all_it_passes_through() {
    let fx = Fixture::new(&studio(TIGHT_TUBE));
    let mut ps = PartStudio::new();
    ps.features.push(PartStudio::new().new_feature(&fx.ty("tightTube"), &fx.units).unwrap());
    let r = fx.regen(&mut Regenerator::new(), &ps);
    assert_ok(&r);
    let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).collect();
    assert_eq!(solids.len(), 1);
    assert!(solids[0].shape.is_valid());
    let v = solids[0].shape.volume().unwrap() * 1e9;
    assert!((v - 939.0334).abs() < 1e-2, "{v}");
}

/// cf-hose-routing's hose (dx HOSE-RINGS): a circle swept along fitted splines and shelled inwards with its ends open is
/// the sweep of the ring, its inner walls meeting at the joints as exactly as the outer ones (live's x_t: every edge on
/// its faces; an offset of each wall left the inner joints 5e-8 apart): every edge within 1e-8 of its faces.
#[test]
fn a_shelled_round_sweep_meets_exactly_at_its_joints() {
    let fx = Fixture::new(&studio(HOSE));
    let hose = PartStudio::new().new_feature(&fx.ty("hose"), &fx.units).unwrap();
    let run = |shell: bool| {
        let mut ps = PartStudio::new();
        let mut f = hose.clone();
        f.params.set("shell", ParamValue::Bool(shell));
        ps.features.push(f);
        let r = fx.regen(&mut Regenerator::new(), &ps);
        assert_ok(&r);
        r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the hose").clone()
    };
    let (solid, hose) = (run(false), run(true));
    let walls = solid.faces.len() - 2;
    assert_eq!(hose.faces.len(), 2 * walls + 2, "outer and inner walls, two ring ends");
    let v = |b: &noshape_model::regen::context::Body| b.shape.volume().unwrap();
    assert!((v(&hose) / v(&solid) - 9.0 / 25.0).abs() < 1e-6, "{} {}", v(&hose), v(&solid));
    // Each edge's distance off its faces.
    let devs = |s: &noshape_kernel::Shape| -> Vec<f64> {
        let (faces, ef) = (s.faces(), s.edge_faces().unwrap());
        s.edges()
            .iter()
            .zip(&ef)
            .map(|(e, fs)| {
                let i = e.edge_info().unwrap();
                let pts: Vec<_> = (0..=20).map(|k| e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 20.0).unwrap()).collect();
                fs.iter().map(|&f| noshape_kernel::max_deviation(&faces[f as usize], &pts).unwrap()).fold(0.0, f64::max)
            })
            .collect()
    };
    let hd = devs(&hose.shape);
    assert!(hd.iter().all(|d| *d < 1e-8), "{hd:?}");
    // The outer walls keep the sweep's names.
    assert!(solid.faces.iter().filter(|n| hose.faces.contains(n)).count() >= walls);
}

const LOFT_CAP_MOVED: &str = r#"
annotation { "Feature Type Name" : "Loft cap moved" }
export const loftCapMoved = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Step" }
        isInteger(definition.step, { (unitless) : [0, 2, 2] } as IntegerBoundSpec);
    }
    {
        const mm = millimeter;
        const S = qBodyType(qCreatedBy(id, EntityType.BODY), BodyType.SOLID);
        const skA = newSketchOnPlane(context, id + "skA", { "sketchPlane" : plane(vector(0, 0, 0) * mm, vector(1, 0, 0), vector(0, 1, 0)) });
        skArc(skA, "top", { "start" : vector(-21.19, -9.355) * mm, "mid" : vector(0, -1.5) * mm, "end" : vector(21.19, -9.355) * mm });
        skArc(skA, "rest", { "start" : vector(21.19, -9.355) * mm, "mid" : vector(0, -66.5) * mm, "end" : vector(-21.19, -9.355) * mm });
        skSolve(skA);
        const skB = newSketchOnPlane(context, id + "skB", { "sketchPlane" : XY_PLANE });
        skLineSegment(skB, "l1", { "start" : vector(10, 30) * mm, "end" : vector(10, -30) * mm });
        skLineSegment(skB, "l2", { "start" : vector(10, 30) * mm, "end" : vector(82.4, 30) * mm });
        skLineSegment(skB, "l3", { "start" : vector(10, -30) * mm, "end" : vector(82.4, -30) * mm });
        skArc(skB, "a", { "start" : vector(82.4, -30) * mm, "mid" : vector(130, 0) * mm, "end" : vector(82.4, 30) * mm });
        skSolve(skB);
        loft(context, id + "loft", { "bodyType" : ExtendedToolBodyType.SOLID, "operationType" : NewBodyOperationType.NEW,
            "sheetProfilesArray" : [{ "sheetProfileEntities" : qSketchRegion(id + "skA") }, { "sheetProfileEntities" : qSketchRegion(id + "skB") }],
            "startCondition" : LoftEndDerivativeType.NORMAL_TO_PROFILE, "startMagnitude" : 1, "endCondition" : LoftEndDerivativeType.DEFAULT });
        if (definition.step >= 1)
        {
            fCuboid(context, id + "plate", { "corner1" : vector(-44, -40, -4) * mm, "corner2" : vector(140, 40, 0) * mm });
            opBoolean(context, id + "u1", { "tools" : S, "operationType" : BooleanOperationType.UNION });
        }
        if (definition.step >= 2)
            opMoveFace(context, id + "mf", { "moveFaces" : qContainsPoint(qOwnedByBody(S, EntityType.FACE), vector(0, 0, -34) * mm), "transform" : transform(vector(-40, 0, 0) * mm) });
        opDeleteBodies(context, id + "del", { "entities" : qUnion([qCreatedBy(id + "skA"), qCreatedBy(id + "skB")]) });
    });
"#;

/// live2 6d: a loft leaving its arc profile normal to it (opLoft's derivativeInfo: the ends were left free, 226730
/// mm³), unioned with a plate, then its cap moved 40 mm along its normal (OCCT's offset left two scraps: a null part).
/// Live's volumes at each step.
#[test]
fn a_loft_normal_to_its_profile_with_its_cap_moved() {
    let fx = Fixture::new(&studio(LOFT_CAP_MOVED));
    let mut ps = PartStudio::new();
    for (step, live) in [(0, 279499.071), (1, 310251.540), (2, 441309.891)] {
        let mut f = ps.new_feature(&fx.ty("loftCapMoved"), &fx.units).unwrap();
        f.params.set("step", expr(&step.to_string()));
        ps.features = vec![f];
        let mut reg = Regenerator::new();
        let r = fx.regen(&mut reg, &ps);
        assert_ok(&r);
        assert_eq!(r.context.bodies.len(), 1, "step {step}");
        let b = &r.context.bodies[0];
        let v = b.shape.volume().unwrap() * 1e9;
        // (A fitted surface: within 0.02% of live's.)
        assert!(b.shape.is_valid() && (v - live).abs() < live * 2e-4, "step {step}: {v} mm³");
        // (Moved: the loft's faces run on over the slab, live's 12 faces as before.)
        assert!(step == 0 || b.faces.len() == 12, "step {step}: {} faces", b.faces.len());
    }
}

const EVERY_BODY: &str = r#"
annotation { "Feature Type Name" : "Every body" }
export const everyBody = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Step" }
        isInteger(definition.step, { (unitless) : [0, 0, 9] } as IntegerBoundSpec);
    }
    {
        const all = qEverything(EntityType.BODY);
        if (definition.step == 0)
            fCuboid(context, id + "cube", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(20, 20, 20) * millimeter });
        if (definition.step == 1)
            opDeleteBodies(context, id + "del", { "entities" : all });
        if (definition.step == 2)
            opTransform(context, id + "move", { "bodies" : all, "transform" : transform(vector(50, 0, 7) * millimeter) });
        if (definition.step == 3)
            opPattern(context, id + "pat", { "entities" : all, "transforms" : [transform(vector(50, 0, 0) * millimeter)], "instanceNames" : ["1"] });
        const sheets = qBodyType(all, BodyType.SHEET);
        const top = qCreatedBy(makeId("Top"), EntityType.FACE);
        const origin = qCreatedBy(makeId("Origin"), EntityType.VERTEX);
        setVariable(context, "all", size(evaluateQuery(context, all)));
        setVariable(context, "sheets", size(evaluateQuery(context, sheets)));
        setVariable(context, "points", size(evaluateQuery(context, qBodyType(all, BodyType.POINT))));
        setVariable(context, "planes", size(evaluateQuery(context, qConstructionFilter(sheets, ConstructionObject.YES))));
        setVariable(context, "bodies", size(evaluateQuery(context, qEntityFilter(qUnion(evaluateQuery(context, all)), EntityType.BODY))));
        setVariable(context, "topHeight", isQueryEmpty(context, top) ? -1 * millimeter : evPlane(context, { "face" : top }).origin[2]);
        setVariable(context, "originX", isQueryEmpty(context, origin) ? -1 * millimeter : evVertexPoint(context, { "vertex" : origin })[0]);
    });
"#;

/// live2 12-27 (planes-1227, two runs): the default planes are SHEET bodies and the Origin is a POINT body of
/// qEverything; opDeleteBodies, opTransform and opPattern take them as any other, for the features after too.
#[test]
fn an_operation_on_every_body_takes_the_default_planes_and_the_origin() {
    let fx = Fixture::new(&studio(EVERY_BODY));
    let run = |steps: &[u32]| {
        let mut ps = PartStudio::new();
        for step in steps {
            let mut f = ps.new_feature(&fx.ty("everyBody"), &fx.units).unwrap();
            f.params.set("step", expr(&step.to_string()));
            ps.features.push(f);
        }
        let r = fx.regen(&mut Regenerator::new(), &ps);
        assert_ok(&r);
        r
    };
    let values = |r: &RegenResult| ["all", "sheets", "points", "planes", "bodies", "topHeight", "originX"].map(|n| r.context.variables.get(n).unwrap_or_else(|| panic!("no {n}")).value);
    let near = |a: [f64; 7], b: [f64; 7]| a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-9);
    for (steps, live) in [
        (&[0][..], [5.0, 3.0, 1.0, 3.0, 5.0, 0.0, 0.0]),
        (&[0, 1, 9], [0.0, 0.0, 0.0, 0.0, 0.0, -0.001, -0.001]),
        (&[0, 2, 9], [5.0, 3.0, 1.0, 3.0, 5.0, 0.007, 0.05]),
        (&[0, 3, 9], [10.0, 6.0, 2.0, 6.0, 10.0, 0.0, 0.0]),
    ] {
        let got = values(&run(steps));
        assert!(near(got, live), "{steps:?}: {got:?}, live {live:?}");
    }
    let shown = |steps: &[u32]| {
        let d = run(steps).display;
        (d.planes.iter().filter(|p| matches!(p.reference, Reference::Plane(_))).map(|p| p.frame.origin).collect::<Vec<_>>(), d.show_origin)
    };
    assert_eq!(shown(&[0, 1]), (Vec::new(), false));
    let (planes, origin) = shown(&[0, 2]);
    assert!(origin && planes.len() == 3 && planes.iter().all(|p| p.distance(glam::DVec3::new(0.05, 0.0, 0.007)) < 1e-9), "{planes:?}");
}

const MARKS: &str = r#"
export enum Kind
{
    ROUGH,
    FINE
}

export type Mark typecheck canBeMark;

export predicate canBeMark(value)
{
    value is map;
    value.kind is Kind;
}

annotation { "Feature Type Name" : "Mark" }
export const mark = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCuboid(context, id + "a", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(10, 20, 30) * millimeter });
        const face = qContainsPoint(qCreatedBy(id + "a", EntityType.FACE), vector(5, 10, 30) * millimeter);
        setAttribute(context, { "entities" : face, "name" : "mark", "attribute" : {
            "kind" : Kind.FINE,
            "at" : vector(1, 2, 3) * millimeter,
            "along" : vector(0, 0, 1),
            "angle" : 30 * degree,
            "area" : 2 * millimeter ^ 2,
            "names" : ["a", "b", undefined, true],
            "far" : inf,
            "byKind" : { Kind.ROUGH : 1, Kind.FINE : 2, "other" : 3 },
            "plane" : plane(vector(1, 0, 0) * inch, vector(0, 1, 0))
        } as Mark });
        setVariable(context, "where", plane(vector(0, 0, 5) * millimeter, vector(1, 0, 0)));
        setVariable(context, "label", "first");
    });

annotation { "Feature Type Name" : "Tell" }
export const tell = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Word" }
        definition.word is string;
    }
    {
        const face = qHasAttribute("mark");
        const m = getAttribute(context, { "entity" : face, "name" : "mark" });
        println(definition.word ~ " " ~ size(evaluateQuery(context, face)) ~ " " ~ (m is Mark) ~ " " ~ (m.kind == Kind.FINE) ~ " " ~ m.byKind[Kind.FINE]);
        println(m);
        println(getVariable(context, "where") is Plane);
        println(getVariable(context, "where"));
        println(getVariable(context, "label"));
        try
        {
            throw regenError("a notice of " ~ definition.word);
        }
    });

annotation { "Feature Type Name" : "Keep a function" }
export const keepAFunction = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        setVariable(context, "f", function(x) { return x + 1; });
    });
"#;

/// A studio whose custom features leave attributes and variables reopens from the kept results as another does: nothing
/// runs again, and an edit after that runs from the edited feature on, which reads the same attributes and variables.
#[test]
fn attributes_and_variables_are_kept_with_the_results() {
    use noshape_model::regen::persist;
    let mut doc = Document::new();
    let fs = doc.add_tab("Feature Studio 1", TabContent::FeatureStudio(FeatureStudio::new(&studio(MARKS))));
    let scripts = DocumentScripts::from_document(&doc);
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    for name in ["mark", "tell"] {
        let f = ps.new_feature(&custom::type_id(fs, name), &units).unwrap();
        ps.features.push(f);
    }
    let tell = ps.features[1].id;
    ps.features[1].params.set("word", ParamValue::Text("one".into()));
    let dir = std::env::temp_dir().join(format!("noshape-kept-attributes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store: std::sync::Arc<dyn noshape_model::regen::ResultStore> = std::sync::Arc::new(persist::DirStore::new(dir.clone(), "a", 1 << 30));
    let opts = RegenOptions { custom_features: Some(scripts), store: Some(store.clone()), ..Default::default() };
    let open = |ps: &PartStudio| Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, &opts);
    let first = open(&ps);
    assert_ok(&first);
    let notices = || format!("{:?}", custom::run::output_of(tell).unwrap().notices);
    let (said, noticed) = (custom::run::output_of(tell).unwrap().output, notices());
    assert!(noticed.contains("a notice of one"), "{noticed}");
    assert!(said.starts_with("one 1 true true 2\n"), "{said}");
    persist::keep_now(store.clone(), &first);

    let again = open(&ps);
    assert!(again.from_store, "the whole result came from the store");
    assert_eq!(again.context.fs_attributes, first.context.fs_attributes);
    assert_eq!(again.context.fs_variables, first.context.fs_variables);

    ps.features[1].params.set("word", ParamValue::Text("two".into()));
    let edited = open(&ps);
    assert_ok(&edited);
    assert_eq!(edited.evaluated, vec![tell], "only the edited feature ran");
    assert_eq!(custom::run::output_of(tell).unwrap().output, said.replacen("one", "two", 1));

    // What the custom features said comes back with the results they belong to.
    ps.features[1].params.set("word", ParamValue::Text("one".into()));
    assert!(open(&ps).from_store);
    assert_eq!((custom::run::output_of(tell).unwrap().output, notices()), (said.clone(), noticed));
    persist::keep_now(store.clone(), &edited);
    ps.features[1].params.set("word", ParamValue::Text("two".into()));
    ps.features.push(ps.new_feature("extrude", &units).unwrap());
    let _ = open(&ps);
    assert_eq!(custom::run::output_of(tell).unwrap().output, said.replacen("one", "two", 1));
    ps.features.pop();

    // Within a session too: back to what ran before, its words are shown again.
    let mut reg = Regenerator::new();
    for (word, ran) in [("three", 1), ("four", 1), ("three", 0)] {
        ps.features[1].params.set("word", ParamValue::Text(word.into()));
        let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &opts);
        assert_eq!(r.evaluated.len(), ran, "{word}");
        assert_eq!(custom::run::output_of(tell).unwrap().output, said.replacen("one", word, 1));
    }
    ps.features[1].params.set("word", ParamValue::Text("four".into()));
    ps.features.push(ps.new_feature("extrude", &units).unwrap());
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert_eq!(r.evaluated, vec![ps.features[2].id]);
    assert_eq!(custom::run::output_of(tell).unwrap().output, said.replacen("one", "four", 1));
    ps.features.pop();
    ps.features[1].params.set("word", ParamValue::Text("two".into()));

    // The feature that sets them changed: what was kept of the one that reads them isn't used.
    let mut without_mark = ps.clone();
    without_mark.features[0].suppressed = true;
    let kept = open(&without_mark);
    let told = custom::run::output_of(tell).unwrap().output;
    assert!(!kept.from_store);
    assert!(kept.evaluated.contains(&tell), "it reads what the suppressed one set");
    let fresh = Regenerator::new().regenerate(&without_mark, &ConfigValues::default(), &units, &RegenOptions { store: None, ..opts.clone() });
    assert_eq!(told, custom::run::output_of(tell).unwrap().output);
    assert_ne!(told, said.replacen("one", "two", 1));
    assert_eq!(kept.display.features[1].message, fresh.display.features[1].message);
    assert_eq!(kept.context.fs_attributes, fresh.context.fs_attributes);
    assert_eq!(kept.context.fs_variables, fresh.context.fs_variables);

    // A function belongs to the run that made it: that studio isn't kept, and regenerates as before.
    let f = ps.new_feature(&custom::type_id(fs, "keepAFunction"), &units).unwrap();
    ps.features.push(f);
    let with_function = open(&ps);
    assert_ok(&with_function);
    persist::keep_now(store.clone(), &with_function);
    let again = open(&ps);
    assert_ok(&again);
    assert!(!again.from_store);
    let _ = std::fs::remove_dir_all(&dir);
}
