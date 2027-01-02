//! Part Studio features: every feature type of the feature registry, with
//! the parameters its dialog has.

use super::{doc_field, edit_studio, feature_arg, features_arg, regen_report, s, strings, studio_target, tab_field};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, doc, studio, values};
use noshape_model::features::{self, Category};
use noshape_model::params::{ParamKind, ParamValue};
use serde_json::{Value, json};

const PARAMS_DOC: &str = "Parameter values by parameter id (see `feature_schema`): booleans; enum option ids (\"BLIND\"); numbers as expression strings with units (\"25 mm\", \"0.5 in\", \"30 deg\", \"#width / 2\", \"2 * #t + 1 mm\"; a bare number uses the workspace units); selections as arrays of reference ids from the query and sketch tools (\"region:…\", \"face:…\", \"edge:…\", \"plane:top\", \"sketch:…\", \"body:…\"; a part, plane, sketch or mate connector also by its name: \"Part 1\", \"Top\", \"Plane 1\", \"Sketch 1\"; `qvar:<name>` takes what the Query variable feature of that name finds, again at every regeneration), where a field takes mate connectors an item `{\"mate_connector\": {Mate connector parameters}}` makes one inside the feature (the field's \"Select mate connectors\" button; no Mate connector feature is added), and where a field takes a point an item `{\"point\": {cPoint parameters: pointType EDGE_POINT, entities [an edge], parameter 0…1}}` makes a construction point inside the feature (Onshape's in-feature \"Edge point\"); array parameters as arrays of objects of their item parameters.";

const CLICK_DOC: &str = "A button of the dialog to click after `params` (a Routing curve's processInputs (Process), resetTriad, confirmOrthoPath): the feature's editing logic runs with it (std's `clickedButton`), as the click does.";

pub fn ops() -> Vec<Op> {
    vec![
        Op {
            group: "feature",
            verb: "frame_profiles",
            summary: "Frame's profile library (Sketch profile › Libraries): standards, profiles and sizes",
            description: "Noshape frame profiles as the Frame dialog's Select sketch › Libraries tab lists them. Without arguments: the standards and their profiles; with `standard` and `profile`: that profile's sizes, its default, whether it has Rounded, and the `profileSketch` value for feature_add (`frame-library:<standard>/<profile>` then a tab and `Size=<size>`, `;Rounded=true`). A sketch of another Part Studio of the document (Select sketch › Current document) is `<tab id>#<sketch feature id>.4294967295`, that studio's configuration after a tab (`input=value` pairs joined by `;`).",
            fields: vec![opt("standard", s(), "A standard (Type), e.g. ISO."), opt("profile", s(), "A profile of it, e.g. Rectangular tube."), opt("size", s(), "A size of it (default: the profile's default)."), opt("rounded", json!({ "type": "boolean" }), "Rounded corners (profiles that have them).")],
            mutates: false,
            destructive: false,
            run: frame_profiles,
        },
        Op {
            group: "feature",
            verb: "types",
            summary: "List the Part Studio feature types",
            description: "Every feature of the Part Studio toolbar and tool search (Extrude, Revolve, Fillet, Hole, Sheet metal, Frames...), plus the document's custom FeatureScript features. Use the `type` id with `feature_add`.",
            fields: vec![
                doc_field(),
                opt("category", s(), "Only this category: Sketch, Solid (Create), Detail, Pattern, Transform, Direct, Surface, Curve, Reference, SheetMetal, Frame, Variable, Import, Custom."),
                opt("search", s(), "Only types whose name has every word of this (case-insensitive, word starts: \"move face\", \"fill\"), or whose id it is; when none, those whose description contains the words."),
                opt("document", s(), "List the custom features of this document's `version` instead (Add custom features: the current document's path or another .noshape file); their `type` ids work in any document's `feature_add`."),
                opt("version", s(), "The named version of `document` (custom features come only from a version)."),
            ],
            mutates: false,
            destructive: false,
            run: types,
        },
        Op {
            group: "feature",
            verb: "schema",
            summary: "The parameters of a feature type (JSON schema, defaults, options, units)",
            description: "The same parameters, defaults, options and visibility rules as the feature's dialog. Parameters shown only for some values of others are ignored while hidden; each says whether the dialog shows it with the defaults and which other parameter's values show or hide it (e.g. hole `holeDepthV3`: \"shown with the defaults; hidden, and ignored, when endStyleV2 is UP_TO_NEXT or UP_TO_ENTITY or THROUGH\"). `feature_get` lists a feature's currently `visible` parameters. By default only the parameters the dialog shows with the defaults are described; `more_when_shown` names the others (`all` describes every one).",
            fields: vec![doc_field(), req("type", s(), "Feature type id, e.g. \"extrude\"."), opt("all", json!({ "type": "boolean", "default": false }), "Describe every parameter, also those the dialog shows only for other values.")],
            mutates: false,
            destructive: false,
            run: schema,
        },
        Op {
            group: "feature",
            verb: "add",
            summary: "Add a feature to a Part Studio (what accepting its dialog does)",
            description: "Creates the feature with the dialog's defaults, applies `params`, makes the dialog's own choices for the fields not given (Extrude / Revolve / Sweep / Loft: Add into the one part the new body touches, with that part as merge scope, else New; a Remove / Intersect Extrude gets the open dialog's direction (std extrudeEditLogic, as live's dialog: a profile on a part's face points into the part; one on a plane may point away from the part behind it, the result then \"Selected tools and targets do not intersect.\"), so give `oppositeDirection` to choose the side yourself, its merge scope the parts it cuts; Thicken from the faces' parts; Hole: merge scope = the parts it reaches, flipped when more lie behind; a Standard (e.g. `isoHoleTableEx` [\"Tapped\", \"Straight tap\", \"M6\"]) picks its Units tab and fills the sizes not given, the path completed with each level's default; a tapped hole's linked depths), inserts it at the rollback bar (or `index`) and regenerates. A selection may be given as a query instead of ids: `{\"query\": {query_entities arguments}}` (e.g. `\"entities\": {\"query\": {\"kind\": \"edges\", \"direction\": [0, 0, 1]}}`), alone or among ids in a list: it is resolved to ids once, now, and the feature keeps those; for a selection that is found again at every regeneration add a Query variable feature (`queryVariable`) and select `qvar:<name>`. A pattern's `entities` that are all features (`feature:…`) or faces make it a Feature or Face pattern. As in Onshape, a feature that fails is still added and shown with its error: check `feature_status`, `failed` and `warnings` (e.g. features built without all of their selections: \"1 missing selection\") in the reply. Given parameters the dialog hides with the resulting values (e.g. extrude `hasOffset` with a Blind end) are ignored, as in the dialog, and listed in `ignored` with what would show them. Sketches are made with `sketch_create`.",
            fields: vec![
                doc_field(),
                tab_field(),
                req("type", s(), "Feature type id (see `feature_types`)."),
                opt("click", s(), CLICK_DOC),
                opt("params", json!({ "type": "object" }), PARAMS_DOC),
                opt("name", s(), "Feature name (default: \"Extrude 1\", ...)."),
                opt("index", json!({ "type": "integer", "minimum": 0 }), "Position in the feature list (default: at the rollback bar)."),
            ],
            mutates: true,
            destructive: false,
            run: add,
        },
        Op {
            group: "feature",
            verb: "edit",
            summary: "Change a feature's parameters or name (what Edit and accepting its dialog does)",
            description: "Only the given parameters change. Configured parameters go to the active configuration's value (config_activate), as in the dialog. Given parameters the dialog then hides are ignored and listed in `ignored`, as in feature_add. The reply's `feature_status`, `failed` and `warnings` are feature_add's.",
            fields: vec![doc_field(), tab_field(), req("feature", s(), "Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`)."), opt("params", json!({ "type": "object" }), PARAMS_DOC), opt("name", s(), "New name."), opt("click", s(), CLICK_DOC)],
            mutates: true,
            destructive: false,
            run: edit,
        },
        Op {
            group: "feature",
            verb: "get",
            summary: "A feature's type, parameters and regeneration state",
            description: "Parameters in the same JSON forms `feature_add` takes; `visible` lists the ones its dialog currently shows. A custom (FeatureScript) feature also has the `notices` of its last run (message, severity, stack of `at` line:col and `in` module (function), as the FeatureScript notices panel's Monitor shows them) and its `println` `output`.",
            fields: vec![doc_field(), tab_field(), req("feature", s(), "Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`)."), opt("blame", json!({ "type": "boolean", "default": false }), "A failed Fillet or Chamfer: list in `red_selections` the selections that fail on their own, as its dialog shows them red (each is tried alone: up to 24 selections, 10 s).")],
            mutates: false,
            destructive: false,
            run: get,
        },
        Op {
            group: "feature",
            verb: "list",
            summary: "The feature list: every feature with its status, the parts, failures",
            description: "Regenerates the Part Studio and reports each feature (id, name, type, status Ok/Info/Warning/Error/Suppressed/RolledBack, error message; custom features their FeatureScript `notices` and `output`; `regen_ms`, its time in the last regeneration that computed it, as the Regeneration times panel), the parts, the rollback bar and `regen_ms`, the features' total. `failed` lists the failed features; `warnings` those with the ⚠ of the app's feature list: a feature that lost one of several selections is still built, as in Onshape, and its status is Warning with the message \"1 missing selection\", `missing_selections` and `missing_ids` (the lost ids by parameter). document_check does this for the whole document.",
            fields: vec![doc_field(), tab_field()],
            mutates: false,
            destructive: false,
            run: list,
        },
        Op {
            group: "feature",
            verb: "delete",
            summary: "Delete features",
            description: "Features that use them fail with \"missing selection\" errors, as in Onshape.",
            fields: vec![doc_field(), tab_field(), req("features", strings(), "Feature ids or names.")],
            mutates: true,
            destructive: true,
            run: delete,
        },
        Op {
            group: "feature",
            verb: "suppress",
            summary: "Suppress or unsuppress features",
            description: "Unsuppress also removes a dynamic suppression expression (feature_dynamic_suppression), like the menu's Unsuppress on such a feature.",
            fields: vec![doc_field(), tab_field(), req("features", strings(), "Feature ids or names."), opt("suppressed", json!({ "type": "boolean", "default": true }), "true: suppress, false: unsuppress.")],
            mutates: true,
            destructive: false,
            run: suppress,
        },
        Op {
            group: "feature",
            verb: "dynamic_suppression",
            summary: "Set or remove a feature's dynamic suppression expression",
            description: "The Dynamic suppression dialog (a feature's Edit expression… / Remove expression): the feature is active while `unsuppressed_if` is true (an expression of variables and configuration inputs, e.g. \"#holes > 2\"). Empty or omitted removes the expression (feature_suppress with suppressed false does too). With `folder` instead of `feature`: the folder row's Edit dynamic suppression, written onto every feature in the folder.",
            fields: vec![doc_field(), tab_field(), opt("feature", s(), "Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`)."), opt("folder", s(), "Instead of `feature`: a folder's name (feature_list lists folders)."), opt("unsuppressed_if", s(), "Unsuppressed if: expression.")],
            mutates: true,
            destructive: false,
            run: dynamic_suppression,
        },
        Op {
            group: "feature",
            verb: "clear_missing",
            summary: "Clear missing references from a feature's selections",
            description: "A feature dialog selection's Clear missing references: removes from the feature's selections (`param`, or all of them, rows of lists included) the references whose creating feature was deleted or is suppressed (a derived part's source features count as present; Assembly context geometry is never missing). One edit, as the dialog's ✓ (\"Edit : <feature>\"). Returns how many were removed.",
            fields: vec![doc_field(), tab_field(), req("feature", s(), "Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`)."), opt("param", s(), "Only this selection field (its parameter id, feature_get).")],
            mutates: true,
            destructive: false,
            run: clear_missing,
        },
        Op {
            group: "feature",
            verb: "dependencies",
            summary: "Show dependencies: the features a feature uses and the features using it",
            description: "Parents are the earlier features whose geometry, sketches, planes or #variables the feature references; children are the later features referencing it. In history order.",
            fields: vec![doc_field(), tab_field(), req("feature", s(), "Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`).")],
            mutates: false,
            destructive: false,
            run: dependencies,
        },
        Op {
            group: "feature",
            verb: "add_folder",
            summary: "Add features to a new folder",
            description: "Add selection to folder… (or, without `features`, the list's New folder: an empty folder at the rollback bar). Folders hold a contiguous run: the features gather after the first one. Features all in one folder make a nested folder. feature_list lists folders.",
            fields: vec![doc_field(), tab_field(), opt("features", strings(), "Feature ids or names."), opt("name", json!({ "type": "string", "default": studio::NEW_FOLDER_NAME }), "Folder name.")],
            mutates: true,
            destructive: false,
            run: add_folder,
        },
        Op {
            group: "feature",
            verb: "rename_folder",
            summary: "Rename a feature folder",
            description: "",
            fields: vec![doc_field(), tab_field(), req("folder", json!({ "type": ["integer", "string"] }), "Folder id or name (feature_list)."), req("name", s(), "New name.")],
            mutates: true,
            destructive: false,
            run: rename_folder,
        },
        Op {
            group: "feature",
            verb: "unpack_folder",
            summary: "Unpack a feature folder",
            description: "Removes the folder; its features (and sub-folders) stay in place, in the enclosing folder.",
            fields: vec![doc_field(), tab_field(), req("folder", json!({ "type": ["integer", "string"] }), "Folder id or name (feature_list).")],
            mutates: true,
            destructive: false,
            run: unpack_folder,
        },
        Op {
            group: "feature",
            verb: "rollback",
            summary: "Move the rollback bar",
            description: "Give `after` (the bar goes below that feature), `index` (number of features before the bar) or neither (to the end). New features are inserted at the bar.",
            fields: vec![doc_field(), tab_field(), opt("after", s(), "Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`)."), opt("index", json!({ "type": "integer", "minimum": 0 }), "Features above the bar.")],
            mutates: true,
            destructive: false,
            run: rollback,
        },
        Op {
            group: "feature",
            verb: "rename",
            summary: "Rename a feature",
            description: "",
            fields: vec![doc_field(), tab_field(), req("feature", s(), "Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`)."), req("name", s(), "New name.")],
            mutates: true,
            destructive: false,
            run: rename,
        },
        Op {
            group: "feature",
            verb: "reorder",
            summary: "Move features to another place in the list",
            description: "Like dragging rows in the feature list: a feature moved above something it depends on moves all the same and then fails on its missing selection (as Onshape).",
            fields: vec![doc_field(), tab_field(), req("features", strings(), "Feature ids or names to move."), req("to", json!({ "type": "integer", "minimum": 0 }), "Row index to drop them at.")],
            mutates: true,
            destructive: false,
            run: reorder,
        },
        Op {
            group: "feature",
            verb: "set_visibility",
            summary: "Hide or show parts, sketches, planes, mate connectors or default geometry",
            description: "Targets are reference ids: `body:…` parts (or any face/edge of one), `sketch:…`, `fplane:…`, `mc:…`, `feature:…` (a feature that made parts hides its parts), `plane:top|front|right`, `origin`.",
            fields: vec![doc_field(), tab_field(), req("targets", strings(), "Reference ids."), opt("hidden", json!({ "type": "boolean", "default": true }), "true: hide, false: show.")],
            mutates: true,
            destructive: false,
            run: set_visibility,
        },
        Op {
            group: "feature",
            verb: "size_plane",
            summary: "Size a plane to the Part Studio (plane menu)",
            description: "Size to Part Studio: the plane is drawn large enough to cover the shown parts (10 % over). `plane`: `plane:top|front|right` or a Plane feature's `fplane:…`.",
            fields: vec![doc_field(), tab_field(), req("plane", s(), "Plane reference id.")],
            mutates: true,
            destructive: false,
            run: size_plane,
        },
        Op {
            group: "feature",
            verb: "show_all",
            summary: "Show all parts, sketches, planes and default geometry",
            description: "",
            fields: vec![doc_field(), tab_field()],
            mutates: true,
            destructive: false,
            run: show_all,
        },
    ]
}

/// The Hole dialog's Standard logic for the parameters a call gave (`set`):
/// a Standard without Units picks the Units tab that shows it; a Standard,
/// Units or Style change copies the visible Standard's values into the
/// fields not given.
fn hole_standard(feature: &mut noshape_model::Feature, set: &dyn Fn(&str) -> bool) -> Result<(), OpError> {
    use noshape_model::features::hole_tables as ht;
    use noshape_model::params::ParamValue;
    // A size the caller gives is theirs, a schema default's value too (5 mm): never replaced by the Standard's, with
    // or without a Standard's size or tableSynced given (tableSynced=false with exactly the default 5 mm too). Where it
    // differs from the Standard's the Hole reads as live's overridden holes: Onshape's "Parameters have been
    // overridden. Check input." (lead 11-15, the model suite's live holes). A Standard's size alone (tableSynced=true
    // or not) takes the Standard's values.
    const DIMS: [&str; 6] = ["holeDiameterV3", "tapDrillDiameterV3", "cBoreDiameterV3", "cBoreDepthV3", "cSinkDiameterV3", "cSinkAngleV3"];
    const SIZES: [&str; 4] = ["ansiHoleTableEx", "ansiHoleTable", "isoHoleTableEx", "isoHoleTable"];
    if DIMS.iter().any(|k| set(k)) {
        feature.params.set(ht::TABLE_SYNCED_PARAM, ParamValue::Bool(true));
    }
    // A Standard given without Units: the tab that shows it.
    if !set("unitsSystem") {
        if set("isoHoleTableEx") || set("isoHoleTable") {
            feature.params.set("unitsSystem", ParamValue::Enum("METRIC".into()));
        } else if set("ansiHoleTableEx") || set("ansiHoleTable") {
            feature.params.set("unitsSystem", ParamValue::Enum("INCH".into()));
        }
    }
    // Its default size when none is chosen (an ISO M6 tapped hole drills
    // 5 mm, not the new hole's 1/4 in).
    if SIZES.iter().chain(&["unitsSystem", "styleV2"]).any(|k| set(k)) {
        let mut v = feature.params.clone();
        let (pid, table) = ht::hole_table_param(&v);
        // Every level chosen, as the dialog's dropdowns leave it (a path
        // given down to the size takes the default pitch; the thread
        // callout and cosmetic threads read the whole path).
        let path = ht::complete_path(table, v.lookup(pid));
        if !path.is_empty() {
            v.set(pid, ParamValue::Lookup(path.clone()));
            feature.params.set(pid, ParamValue::Lookup(path));
        }
        let applied = if set(pid) { ht::apply_table_to_params(&mut v) } else { ht::sync_hole_standard(&mut v) };
        if applied {
            for (k, val) in v.0 {
                if !set(&k) {
                    feature.params.set(&k, val);
                }
            }
        }
    }
    Ok(())
}

/// What the feature's dialog decides on its own for a new feature, for the
/// fields not given (as the Part Studio's dialog does, with the same shared
/// rules): a tapped hole's linked depths, Thicken's / Extrude's operation and
/// flip from the parts the profiles lie on, then from a preview the
/// operation and merge scope of Extrude / Revolve / Sweep / Loft (Add into
/// the one part the tool touches) and a Hole's scope and flip. Features
/// whose dialog runs std's editing logic run it instead.
/// A click on the dialog's button `button`: the feature's editing logic runs once with it (std's `clickedButton`), on
/// the model before the feature.
fn click_button(od: &mut crate::OpenDoc, tab: noshape_model::document::TabId, feature: &mut noshape_model::Feature, index: usize, button: &str, old: &noshape_model::params::ParamValues, creating: bool) -> Result<(), OpError> {
    use noshape_model::params::Hints;
    let ty = feature.feature_type().ok_or_else(|| OpError::invalid(format!("feature type `{}` is not available", feature.type_id)))?;
    // Previous / Next only move the dialog's active point.
    let buttons: Vec<&str> = ty.params.iter().filter(|p| p.hints.has(Hints::BUTTON) && !matches!(p.id, "previousPoint" | "nextPoint" | "orthoPrevious" | "orthoNext")).map(|p| p.id).collect();
    if !buttons.contains(&button) {
        return Err(OpError::param("click", &if buttons.is_empty() { format!("the {} dialog has no buttons", ty.name) } else { format!("a button of the {} dialog: {}", ty.name, buttons.join(", ")) }));
    }
    if !noshape_model::custom::std_feature::has_editing_logic(&feature.type_id) {
        return Ok(());
    }
    let units = od.doc().settings.units;
    let ctx = od.regenerate_with(tab, None, |o| o.upto = Some(index))?.context;
    let ctx = noshape_model::regen::with_sub_features(ctx, feature, &units);
    if let Some(changed) = noshape_model::custom::std_feature::editing_logic_in_clicked((*ctx).clone(), &feature.type_id, feature.id, &feature.name, &units, old, &feature.params, &[], creating, button) {
        for (k, v) in changed.0 {
            feature.params.set(&k, v);
        }
    }
    Ok(())
}

fn dialog_logic(od: &mut crate::OpenDoc, tab: noshape_model::document::TabId, feature: &mut noshape_model::Feature, index: usize, given: &serde_json::Map<String, Value>) -> Result<(), OpError> {
    let set = |k: &str| given.contains_key(k);
    let units = od.doc().settings.units;
    let apply = |f: &mut noshape_model::Feature, changes: studio::AutoChanges| -> bool {
        let mut any = false;
        for (k, v) in changes {
            if !set(k) && f.params.get(k) != Some(&v) {
                f.params.set(k, v);
                any = true;
            }
        }
        any
    };
    // connectorEditLogic, as the dialog: the owner is the origin entity's part, else the only part.
    if feature.type_id == "mateConnector" && !set("ownerPart") && feature.params.bool("allowOwnerEntity") && feature.params.query("ownerPart").is_empty() {
        let Some(origin) = feature.params.query("originQuery").first().cloned() else { return Ok(()) };
        let before = od.regenerate_with(tab, None, |o| o.upto = Some(index))?.display;
        if let Some(o) = noshape_model::regen::features::refgeom::connector_owner(&before, &origin) {
            feature.params.set("ownerPart", ParamValue::Query(vec![noshape_model::reference::Reference::Body(o)]));
        }
        return Ok(());
    }
    if feature.type_id == "hole" {
        hole_standard(feature, &set)?;
        let ps = doc::studio(od.doc(), tab)?;
        if let Some(defaults) = ps.new_feature(&feature.type_id, &units) {
            let linked = noshape_model::features::hole_tables::link_tapped_depths(&defaults.params, &feature.params, &units);
            apply(feature, linked);
        }
    }
    // Features whose dialog runs std's "Editing Logic Function" (Extrude,
    // Fillet, Loft: the app's `std_edit_logic`) get the same here, on the
    // model before the feature, until what the dialog shows settles: a pass
    // that only syncs hidden legacy values (Hole `holeDiameter` after
    // `holeDiameterV3`) needs no other (a Hole pass ~1.3 ms on vibe4,
    // regen_profile::bench_editing_logic).
    if noshape_model::custom::std_feature::has_editing_logic(&feature.type_id) {
        let ctx = od.regenerate_with(tab, None, |o| o.upto = Some(index))?.context;
        // Its in-feature mate connectors exist for it (a Hole reaches the parts from them).
        let ctx = noshape_model::regen::with_sub_features(ctx, feature, &units);
        // A merge scope given with the operation is picked after it, as in the dialog: std's flip of a Remove into
        // the part (canSetBooleanFlip) skips a scope the user picked first.
        let specified: Vec<String> = given.keys().filter(|k| !(k.as_str() == "booleanScope" && given.contains_key("operationType"))).cloned().collect();
        let ty = feature.feature_type();
        let shown = |k: &str| ty.and_then(|t| t.param(k)).is_some_and(|s| !s.hints.has(noshape_model::params::Hints::ALWAYS_HIDDEN));
        // A Remove / Intersect given without its merge scope takes the dialog's steps in order: the selections on the
        // dialog's defaults, then the operation, then the rest (live frontcut-1208 J: a Remove turned away from the
        // part its region touches keeps the Add's merge scope, "Selected tools and targets do not intersect.").
        let selections: Vec<String> = specified.iter().filter(|k| matches!(feature.params.get(k), Some(noshape_model::params::ParamValue::Query(_)))).cloned().collect();
        let mut stages = vec![specified.clone()];
        if matches!(feature.params.enum_("operationType"), "REMOVE" | "INTERSECT") && set("operationType") && !set("booleanScope") && !selections.is_empty() {
            stages = vec![selections.clone(), selections.into_iter().chain(["operationType".to_string()]).collect(), specified];
        }
        let target = feature.params.clone();
        if stages.len() > 1 {
            let defaults = doc::studio(od.doc(), tab)?.new_feature(&feature.type_id, &units).map(|f| f.params).unwrap_or_default();
            for k in given.keys().filter(|k| !stages[0].contains(k)) {
                match defaults.get(k) {
                    Some(v) => feature.params.set(k, v.clone()),
                    None => _ = feature.params.0.shift_remove(k),
                }
            }
        }
        let mut old = noshape_model::params::ParamValues::default();
        for (i, stage) in stages.iter().enumerate() {
            let last = i + 1 == stages.len();
            let fixed = |k: &str| if last { set(k) } else { stage.iter().any(|s| s == k) };
            for (k, v) in target.0.iter().filter(|(k, _)| fixed(k)) {
                feature.params.set(k, v.clone());
            }
            for _ in 0..3 {
                let Some(changed) = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), &feature.type_id, feature.id, &feature.name, &units, &old, &feature.params, stage, true) else { break };
                old = feature.params.clone();
                let changes: Vec<(String, noshape_model::params::ParamValue)> = changed.0.into_iter().filter(|(k, v)| !fixed(k) && feature.params.get(k) != Some(v)).collect();
                let visible = changes.iter().any(|(k, _)| shown(k));
                for (k, v) in changes {
                    feature.params.set(&k, v);
                }
                if !visible {
                    break;
                }
            }
        }
        return Ok(());
    }
    if !matches!(feature.type_id.as_str(), "extrude" | "revolve" | "sweep" | "loft" | "thicken" | "hole") {
        return Ok(());
    }
    let before = od.regenerate(tab, None)?;
    let ps = doc::studio(od.doc(), tab)?.clone();
    let changes = studio::auto_operation(&ps, &before.display, feature, &set);
    apply(feature, changes);
    // The preview's touched parts drive the rest; each change previews again
    // (a flipped hole reaches other parts), as the open dialog does.
    for _ in 0..3 {
        let mut trial = ps.clone();
        studio::insert_feature(&mut trial, feature.clone(), index);
        let r = od.preview(tab, &trial, Some(feature.id))?;
        let Some(st) = r.display.feature_state(feature.id).filter(|s| s.status != noshape_model::display::FeatureStatus::RolledBack) else { break };
        let mut changes = studio::boolean_choices(feature, &set, st);
        changes.extend(studio::hole_scope_logic(feature, &set, &st.touched, &st.touched_behind));
        if !apply(feature, changes) {
            break;
        }
    }
    Ok(())
}

fn frame_profiles(_: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::regen::features::frame_library as fl;
    let Some(standard) = a.opt_str("standard")? else {
        let list: Vec<Value> = fl::standards().into_iter().map(|s| json!({ "standard": s, "types": fl::types(s).into_iter().map(|t| json!({ "type": t, "profiles": fl::type_profiles(s, t) })).collect::<Vec<_>>(), "profiles": fl::profiles(s) })).collect();
        return Ok(json!({ "library": fl::LIBRARY, "standards": list }).into());
    };
    if !fl::standards().contains(&standard) {
        return Err(OpError::param("standard", &format!("not in the library; standards: {}", fl::standards().join(", "))));
    }
    let profile = a.str("profile")?;
    if !fl::profiles(standard).contains(&profile) {
        return Err(OpError::param("profile", &format!("not a {standard} profile; profiles: {}", fl::profiles(standard).join(", "))));
    }
    let (sizes, default) = fl::sizes(standard, profile);
    let size = a.opt_str("size")?.unwrap_or(default);
    if !(sizes.contains(&size) || sizes.is_empty() && size.is_empty()) {
        return Err(OpError::param("size", &format!("not a size of {standard} {profile}; see this op's sizes")));
    }
    let rounded = a.bool_or("rounded", false)? && fl::has_rounded(standard, profile);
    Ok(json!({ "standard": standard, "profile": profile, "sizes": sizes, "default": default, "rounded_option": fl::has_rounded(standard, profile), "profileSketch": fl::value(standard, profile, size, rounded) }).into())
}

fn category_name(c: Category) -> String {
    format!("{c:?}")
}

fn types(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    if let Some(document) = a.opt_str("document")? {
        return version_types(document, a.str("version")?);
    }
    // Custom features need the document's Feature Studios compiled.
    let custom = match ctx.doc(a.opt_str("doc")?) {
        Ok(od) => noshape_model::custom::DocumentScripts::from_document(od.doc()).feature_types(),
        Err(_) => Vec::new(),
    };
    let cat = a.opt_str("category")?;
    let words: Vec<String> = a.opt_str("search")?.unwrap_or_default().split_whitespace().map(str::to_lowercase).collect();
    let has_all = |text: String| words.iter().all(|w| text.contains(w.as_str()));
    // Each word starts a word of the name ("move face": Move face, not Move boundary), or the words spell the id.
    let in_name = |t: &features::FeatureType| {
        let name = t.name.to_lowercase();
        let name_words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        (!words.is_empty() && words.iter().all(|w| name_words.iter().any(|n| n.starts_with(w.as_str())))) || words.concat() == t.id.to_lowercase()
    };
    let in_text = |t: &features::FeatureType| has_all(format!("{} {} {}", t.name, t.id, t.description).to_lowercase());
    let listed: Vec<&features::FeatureType> = features::all().chain(custom.iter().copied()).filter(|t| cat.is_none_or(|c| category_name(t.category).eq_ignore_ascii_case(c) || t.category.label().eq_ignore_ascii_case(c))).collect();
    // Types named by the words; else those whose descriptions have them.
    let by_name = listed.iter().any(|t| in_name(t));
    let mut out: Vec<Value> = listed
        .into_iter()
        .filter(|t| if by_name { in_name(t) } else { in_text(t) })
        .map(|t| json!({ "type": t.id, "name": t.name, "category": category_name(t.category), "description": t.description, "shortcut": t.shortcut }))
        .collect();
    out.sort_by(|x, y| x["category"].as_str().cmp(&y["category"].as_str()).then(x["name"].as_str().cmp(&y["name"].as_str())));
    Ok(json!({ "feature_types": out }).into())
}

/// A document version's custom features loaded (so their `type` ids resolve), and how Add custom features' toast names
/// it: "version V1", "published version V4".
pub(crate) fn version_phrase(document: &str, version: &str) -> Result<String, OpError> {
    let (path, v, snapshot) = crate::derived::named_version(document, version)?;
    for t in snapshot.ordered_tabs().into_iter().filter(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))) {
        let key = crate::derived::ExternalRef { path: path.clone(), microversion: v.microversion, tab: t.id.to_string() }.key();
        let _ = noshape_model::custom::external_studio(&key);
    }
    let published = crate::versions::is_published_fs(&path, v.microversion);
    Ok(format!("{}version {}", if published { "published " } else { "" }, v.label))
}

/// The custom features of a document's version, by Feature Studio (Add custom features).
fn version_types(document: &str, version: &str) -> Result<OpOutput, OpError> {
    let (path, v, snapshot) = crate::derived::named_version(document, version)?;
    let mut out = Vec::new();
    for t in snapshot.ordered_tabs().into_iter().filter(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))) {
        let key = crate::derived::ExternalRef { path: path.clone(), microversion: v.microversion, tab: t.id.to_string() }.key();
        let Some(studio) = noshape_model::custom::external_studio(&key) else { continue };
        let features: Vec<Value> = studio.features.iter().map(|f| json!({ "type": f.type_id, "name": f.display_name, "description": f.description })).collect();
        out.push(json!({ "feature_studio": t.name, "errors": studio.has_errors(), "features": features }));
    }
    Ok(json!({ "version": v.label, "feature_studios": out }).into())
}

/// A feature type by id, compiling the document's Feature Studios for `custom:` ids.
fn feature_type(ctx: &mut Ctx, a: &Args, id: &str) -> Result<&'static features::FeatureType, OpError> {
    if noshape_model::custom::is_custom(id)
        && let Ok(od) = ctx.doc(a.opt_str("doc")?)
    {
        let _ = noshape_model::custom::DocumentScripts::from_document(od.doc());
    }
    features::get(id).ok_or_else(|| OpError::param("type", &format!("unknown feature type `{id}`; see feature_types")))
}

/// What a parameter's dialog label leaves to the picture: (feature type, parameter id, note).
const PARAM_NOTES: &[(&str, &str, &str)] = &[
    ("extrude", "oppositeDirection", "Flips the first side against the profile's normal; secondDirectionOppositeDirection counts from the normal too, so the second side runs opposite the first only while the two flips differ"),
    (
        "extrude",
        "secondDirectionOppositeDirection",
        "Counts from the profile's normal, as oppositeDirection does (not from the first side): the second side runs opposite the first while the two flips differ, the same way when they are equal. Left out, it follows oppositeDirection so the sides stay opposite",
    ),
];

fn schema(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let ty = feature_type(ctx, a, a.str("type")?)?;
    let units = ctx.doc(a.opt_str("doc")?).map(|od| od.doc().settings.units).unwrap_or_default();
    let defaults = noshape_model::partstudio::PartStudio::new().new_feature(ty.id, &units).map(|f| f.params);
    let mut params = values::feature_schema(&ty.params, &units, defaults.as_ref());
    if let Some(props) = params.get_mut("properties").and_then(Value::as_object_mut) {
        for (_, id, note) in PARAM_NOTES.iter().filter(|(t, ..)| *t == ty.id) {
            if let Some(Value::String(d)) = props.get_mut(*id).and_then(|p| p.get_mut("description")) {
                d.push_str(". ");
                d.push_str(note);
            }
        }
    }
    let mut out = json!({
        "type": ty.id,
        "name": ty.name,
        "category": category_name(ty.category),
        "description": ty.description,
        "order": ty.params.iter().filter(|p| !matches!(p.kind, ParamKind::Sketch)).map(|p| p.id).collect::<Vec<_>>(),
    });
    // By default the parameters the dialog shows with the defaults; the others by id.
    if !a.bool_or("all", false)?
        && let Some(defaults) = &defaults
        && let Some(props) = params.get_mut("properties").and_then(Value::as_object_mut)
    {
        let shown = values::visible_ids(&ty.params, defaults);
        let more: Vec<String> = props.keys().filter(|k| !shown.iter().any(|s| s == *k)).cloned().collect();
        props.retain(|k, _| shown.iter().any(|s| s == k));
        out["more_when_shown"] = json!(more);
    }
    out["params"] = params;
    Ok(out.into())
}

fn feature_json(f: &noshape_model::Feature) -> Value {
    let specs = f.feature_type().map(|t| &t.params[..]);
    let mut v = json!({
        "id": f.id.to_string(),
        "name": f.name,
        "type": f.type_id,
        "params": values::values_to_json(specs, &f.params),
        "suppressed": f.suppressed,
        "hidden": f.hidden,
    });
    if let Some(specs) = specs {
        v["visible"] = json!(values::visible_ids(specs, &f.params));
    }
    // Its in-feature mate connectors (named in its selections as `mc:<id>.0`).
    if !f.sub_features.is_empty() {
        v["sub_features"] = Value::Array(f.sub_features.iter().map(feature_json).collect());
    }
    if let Some(e) = &f.suppression_expr {
        v["suppression_expression"] = json!(e);
    }
    v
}

fn this_feature_status(report: &Value, id: &str) -> Value {
    report["features"].as_array().and_then(|fs| fs.iter().find(|f| f["id"] == id)).cloned().unwrap_or(Value::Null)
}

/// The ids `query_entities` finds for `q` (its arguments; `doc` and `tab`
/// default to the call's), at least one.
pub(super) fn query_ids(ctx: &mut Ctx, a: &Args, q: &Value) -> Result<Vec<Value>, OpError> {
    let mut args = q.as_object().cloned().ok_or_else(|| OpError::param("query", "query_entities arguments: {\"kind\": \"edges\", \"direction\": [0, 0, 1], ...}"))?;
    for k in ["doc", "tab"] {
        if let Some(v) = a.get(k) {
            args.entry(k).or_insert(v.clone());
        }
    }
    let kind = args.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
    let op = crate::registry::by_tool_name("query_entities").expect("query_entities");
    let value = Value::Object(args);
    let found = super::query::entities(ctx, &Args { op, value: &value }).map_err(|e| e.under("query"))?;
    let ids: Vec<Value> = found.value[kind.as_str()].as_array().map(|l| l.iter().map(|x| x["id"].clone()).collect()).unwrap_or_default();
    if ids.is_empty() {
        return Err(OpError::invalid("the query matched nothing (try it with query_entities)").with_param("query"));
    }
    Ok(ids)
}

/// Selections given as `{"query": {query_entities arguments}}` (alone, or
/// among ids in a list) become the ids it finds on the Part Studio as it
/// stands: no copying ids out of query_entities.
fn resolve_queries(ctx: &mut Ctx, a: &Args) -> Result<Option<serde_json::Map<String, Value>>, OpError> {
    fn is_query(v: &Value) -> bool {
        v.as_object().is_some_and(|o| o.len() == 1 && o.contains_key("query"))
    }
    fn walk(ctx: &mut Ctx, a: &Args, v: &Value) -> Result<Value, OpError> {
        match v {
            _ if is_query(v) => query_ids(ctx, a, &v["query"]).map(Value::Array),
            Value::Array(items) => {
                let mut out = Vec::new();
                for (i, it) in items.iter().enumerate() {
                    match walk(ctx, a, it).map_err(|e| e.under(&format!("[{i}]")))? {
                        Value::Array(found) if is_query(it) => out.extend(found),
                        x => out.push(x),
                    }
                }
                Ok(Value::Array(out))
            }
            // An array parameter's rows.
            Value::Object(o) => o.iter().map(|(k, x)| walk(ctx, a, x).map(|y| (k.clone(), y)).map_err(|e| e.under(k))).collect::<Result<serde_json::Map<_, _>, _>>().map(Value::Object),
            _ => Ok(v.clone()),
        }
    }
    let Some(params) = a.object("params")? else { return Ok(None) };
    let params = params.clone();
    params.iter().map(|(k, v)| walk(ctx, a, v).map(|x| (k.clone(), x)).map_err(|e| e.under(&format!("params.{k}")))).collect::<Result<_, _>>().map(Some)
}

/// Derived's source Part Studio given by tab name or id: stored as the
/// tab's id (what the dialog's picker stores); anything else is refused.
fn derived_source(doc: &noshape_model::Document, type_id: &str, mut params: serde_json::Map<String, Value>) -> Result<serde_json::Map<String, Value>, OpError> {
    if !matches!(type_id, "importDerived" | "derivedMirror") {
        return Ok(params);
    }
    if let Some(Value::String(key)) = params.get("partStudio").filter(|v| v.as_str().is_some_and(|k| !k.trim().is_empty())) {
        let id = crate::doc::find_tab(doc, key).map_err(|e| e.with_param("params.partStudio"))?;
        let t = doc.tabs.iter().find(|t| t.id == id).expect("found");
        if !matches!(t.content, noshape_model::document::TabContent::PartStudio(_)) {
            return Err(OpError::invalid(format!("`{}` is a {}, not a Part Studio", t.name, t.content.kind_name())).with_param("params.partStudio"));
        }
        params.insert("partStudio".into(), json!(id.to_string()));
    }
    Ok(params)
}

/// A pattern's `entities` that are all features (`feature:…`) or all faces
/// make it a Feature or Face pattern, as picking them in the dialog's
/// Pattern type does; with `patternType` given they fill that type's own
/// selection (`faces` / `instanceFunction`), and that selection given alone
/// picks its type.
/// A merge scope given picks the parts merged with, so "Merge with all" (`defaultScope`) goes off unless given too, as
/// picking a part in the dialog's Merge scope does.
fn scope_picks_parts(ty: &noshape_model::features::FeatureType, params: &mut serde_json::Map<String, Value>) {
    let picked = params.get("booleanScope").is_some_and(|v| v.as_array().map_or(!v.is_null(), |l| !l.is_empty()));
    if picked && !params.contains_key("defaultScope") && ty.params.iter().any(|p| p.id == "defaultScope") {
        params.insert("defaultScope".into(), json!(false));
    }
}

/// A feature selection (a Feature pattern's `instanceFunction`) given by the feature's name or bare id: its `feature:`
/// reference, as picking it in the feature list does.
fn feature_picks(ps: &noshape_model::partstudio::PartStudio, ty: &noshape_model::features::FeatureType, params: &mut serde_json::Map<String, Value>) -> Result<(), OpError> {
    use noshape_model::params::{ParamKind, QueryFilter};
    for s in ty.params.iter().filter(|s| matches!(s.kind, ParamKind::Query { filter, .. } if filter == QueryFilter::FEATURE)) {
        let Some(v) = params.get_mut(s.id) else { continue };
        let items: Vec<&mut Value> = match v {
            Value::Array(l) => l.iter_mut().collect(),
            Value::String(_) => vec![v],
            _ => continue,
        };
        for (i, x) in items.into_iter().enumerate() {
            let Some(key) = x.as_str().filter(|k| !k.starts_with("feature:")) else { continue };
            let id = doc::find_feature(ps, key).map_err(|e| e.with_param(format!("params.{}[{i}]", s.id)))?;
            *x = json!(format!("feature:{id}"));
        }
    }
    Ok(())
}

fn pattern_kind(ty: &noshape_model::features::FeatureType, mut params: serde_json::Map<String, Value>) -> serde_json::Map<String, Value> {
    let has = |id: &str| ty.params.iter().any(|p| p.id == id);
    if !has("patternType") || !has("instanceFunction") {
        return params;
    }
    let field_of = |kind: &str| match kind {
        "FEATURE" => Some("instanceFunction"),
        "FACE" => Some("faces"),
        _ => None,
    };
    if let Some(kind) = params.get("patternType").and_then(Value::as_str) {
        if let Some(field) = field_of(kind)
            && !params.contains_key(field)
            && let Some(list) = params.remove("entities")
        {
            params.insert(field.into(), list);
        }
        return params;
    }
    if !params.contains_key("entities") {
        let given = ["FEATURE", "FACE"].into_iter().filter(|k| field_of(k).is_some_and(|f| params.contains_key(f))).collect::<Vec<_>>();
        if let [kind] = given[..] {
            params.insert("patternType".into(), json!(kind));
        }
        return params;
    }
    let Some(list) = params.get("entities").and_then(Value::as_array).cloned() else { return params };
    let all = |prefix: &str| !list.is_empty() && list.iter().all(|x| x.as_str().is_some_and(|s| s.starts_with(prefix)));
    let kind = if all("feature:") {
        "FEATURE"
    } else if all("face:") {
        "FACE"
    } else {
        return params;
    };
    params.remove("entities");
    params.insert("patternType".into(), json!(kind));
    params.insert(field_of(kind).expect("a selection").into(), Value::Array(list));
    params
}

fn add(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let type_id = a.str("type")?.to_string();
    if type_id == "sketch" {
        return Err(OpError::param("type", "make sketches with sketch_create, then draw with the sketch tools"));
    }
    // Onshape has no Unfold, Refold or Rip tool (Rip is a Make joint type); the types stay for std and saved documents.
    match type_id.as_str() {
        _ if ctx.saved_features => {}
        "sheetMetalRip" => return Err(OpError::param("type", "Onshape has no Rip feature: make a rip with sheetMetalMakeJoint (Make joint)")),
        "sheetMetalUnfold" => return Err(OpError::param("type", "Onshape has no Unfold feature (the flat pattern is the sheet metal flat view)")),
        "sheetMetalRefold" => return Err(OpError::param("type", "Onshape has no Refold feature")),
        _ => {}
    }
    let ty = feature_type(ctx, a, &type_id)?;
    let params = resolve_queries(ctx, a)?.unwrap_or_default();
    let mut params = pattern_kind(ty, params);
    scope_picks_parts(ty, &mut params);
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let ps = doc::studio(od.doc(), tab)?;
    feature_picks(ps, ty, &mut params)?;
    let mut feature = ps.new_feature(ty.id, &units).ok_or_else(|| OpError::param("type", "unknown feature type"))?;
    let mut params = derived_source(od.doc(), ty.id, params)?;
    let vars = named_variables(od, tab, &params)?;
    in_feature_connectors(&mut feature, &mut params, &units, od.doc(), &vars)?;
    values::apply(&ty.params, &mut feature.params, &params, &units, od.doc(), &vars).map_err(|e| e.under("params"))?;
    // Plane: the type follows the selection when none is given (cPlaneLogic).
    if ty.id == "cPlane" && !params.contains_key("cplaneType") && !feature.params.query("entities").is_empty() {
        let r = od.regenerate(tab, None)?;
        noshape_model::regen::features::cplane::cplane_logic(&r.context, &mut feature.params);
    }
    // Extrude: a flat sketch's regions make the flat's (Add | Remove), as the dialog does when one is picked.
    if ty.id == "extrude" && !params.contains_key("domain") && !feature.params.query("entities").is_empty() {
        let r = od.regenerate(tab, None)?;
        if let Some(d) = noshape_model::regen::features::extrude::domain_logic(&r.context, &feature.params) {
            feature.params.set("domain", ParamValue::Enum(d.into()));
        }
    }
    if let Some(n) = a.opt_str("name")? {
        // The default name given is no custom one (a paste names the copy as a new feature).
        if n.trim() != feature.name {
            feature.made_as(n.trim());
        }
    }
    let ps = doc::studio(od.doc(), tab)?;
    let index = match a.opt_u64("index")? {
        Some(i) => (i as usize).min(ps.features.len()),
        None => ps.rollback_index(),
    };
    dialog_logic(od, tab, &mut feature, index, &params)?;
    if let Some(button) = a.opt_str("click")? {
        let old = feature.params.clone();
        click_button(od, tab, &mut feature, index, button, &old, true)?;
    }
    let ignored = values::ignored_params(&ty.params, &feature.params, &params);
    let (id, name) = (feature.id, feature.name.clone());
    edit_studio(od, tab, &studio::insert_description(&name), |ps| Ok(studio::insert_feature(ps, feature, index)))?;
    let report = super::regen_report_with(od, tab, &[id])?;
    let st = this_feature_status(&report, &id.to_string());
    let hint = match fix_hint(od, tab, id, &st)? {
        None => union_apart_hint(od, tab, id, &st)?,
        h => h,
    };
    let mut out = json!({ "feature": id.to_string(), "name": name, "feature_status": st, "regeneration": report });
    if !ignored.is_empty() {
        out["ignored"] = json!(ignored);
    }
    if let Some(h) = hint {
        out["hint"] = h;
    }
    Ok(out.into())
}

/// A Boolean Union of parts that neither overlap nor share a face: live's INFO "Boolean resulted in no geometry change."
/// keeps them apart (extruded text stays a part per letter); the reply says how to join them.
fn union_apart_hint(od: &crate::OpenDoc, tab: noshape_model::document::TabId, id: noshape_model::reference::FeatureId, st: &Value) -> Result<Option<Value>, OpError> {
    if st["message"].as_str() != Some(noshape_model::regen::eval::NO_GEOMETRY_CHANGE) {
        return Ok(None);
    }
    let ps = doc::studio(od.doc(), tab)?;
    let Some(f) = ps.index_of(id).map(|i| &ps.features[i]) else { return Ok(None) };
    if f.type_id != "booleanBodies" || !f.params.is("operationType", "UNION") {
        return Ok(None);
    }
    Ok(Some(json!({ "param": "params.tools", "message": "Union joins only parts that overlap or share a face: parts apart, or touching only along an edge or at a point, each stay a part of their own. To make one part, add a part sharing a face with them all (for text, a plate under the letters) and include it in `tools`." })))
}

/// What the reply's `hint` names when the feature fails in a way one of its own parameters fixes, tried on a preview: a
/// Remove / Intersect extrude pointing away from the parts (`oppositeDirection`: std flips a new Remove whatever lies
/// behind the profile, an edit to Remove keeps its arrow, live 1957), a feature pattern whose copies fail
/// without "Reapply features" (`fullFeaturePattern`).
fn fix_hint(od: &mut crate::OpenDoc, tab: noshape_model::document::TabId, id: noshape_model::reference::FeatureId, st: &Value) -> Result<Option<Value>, OpError> {
    let ps = doc::studio(od.doc(), tab)?;
    let Some(index) = ps.index_of(id) else { return Ok(None) };
    let f = &ps.features[index];
    let reapply = st["faulty_params"].as_array().is_some_and(|l| l.iter().any(|p| p == "fullFeaturePattern")) && !f.params.bool("fullFeaturePattern");
    let direction = st["message"].as_str() == Some(noshape_model::regen::eval::TOOLS_MISS_TARGETS)
        && f.type_id == "extrude"
        && matches!(f.params.enum_("operationType"), "REMOVE" | "INTERSECT")
        && !f.params.bool("symmetric")
        && !f.params.bool("hasSecondDirection");
    let (param, value, message) = if reapply {
        ("fullFeaturePattern", true, "\"Reapply features\" is `fullFeaturePattern`: set it to true to run the features again at each instance, which makes every instance here.".to_string())
    } else if direction {
        let flipped = !f.params.bool("oppositeDirection");
        let cut = if f.params.is("operationType", "REMOVE") { "cut" } else { "intersect" };
        ("oppositeDirection", flipped, format!("The extrude points away from the parts it should {cut}: set `oppositeDirection` to {flipped} to {cut} them."))
    } else {
        return Ok(None);
    };
    let mut trial = ps.clone();
    trial.features[index].params.set(param, ParamValue::Bool(value));
    let r = od.preview(tab, &trial, Some(id))?;
    if !r.display.feature_state(id).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Ok) {
        return Ok(None);
    }
    Ok(Some(json!({ "param": format!("params.{param}"), "message": message })))
}

/// The feature to edit: of features sharing its name, the one whose type has every parameter given (a sketch and the
/// Revolve named after it, `depth` given: the Revolve has no `depth`, an Extrude would); else refused with the choices.
fn edit_target(ps: &noshape_model::partstudio::PartStudio, a: &Args, params: Option<&serde_json::Map<String, Value>>) -> Result<noshape_model::reference::FeatureId, OpError> {
    let found = feature_arg(ps, a, "feature");
    let (Err(_), Some(params)) = (&found, params) else { return found };
    let key = a.str("feature")?.trim();
    let exact = ps.features.iter().any(|f| f.name == key);
    let fits: Vec<&noshape_model::Feature> = ps
        .features
        .iter()
        .filter(|f| if exact { f.name == key } else { f.name.eq_ignore_ascii_case(key) })
        .filter(|f| !params.is_empty() && f.feature_type().is_some_and(|t| params.keys().all(|k| t.param(k).is_some())))
        .collect();
    match fits[..] {
        [f] => Ok(f.id),
        _ => found,
    }
}

fn edit(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let resolved = resolve_queries(ctx, a)?;
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let ps = doc::studio(od.doc(), tab)?;
    let id = edit_target(ps, a, resolved.as_ref())?;
    let index = ps.index_of(id).expect("found");
    // The dialog edits the active configuration's values.
    let config = od.current_config(tab)?;
    let ps = doc::studio(od.doc(), tab)?;
    let mut feature = ps.configuration.for_editing(&ps.features[index], &config);
    load_custom_types(od, &feature.type_id);
    let ty = feature.feature_type().ok_or_else(|| OpError::invalid(format!("feature type `{}` is not available", feature.type_id)))?;
    let mut ignored = Vec::new();
    if let Some(params) = resolved.as_ref() {
        if feature.type_id == "sketch" && params.contains_key("sketch") {
            return Err(OpError::param("params.sketch", "edit sketch geometry with the sketch tools"));
        }
        let mut params = params.clone();
        scope_picks_parts(ty, &mut params);
        feature_picks(doc::studio(od.doc(), tab)?, ty, &mut params)?;
        let mut params = derived_source(od.doc(), ty.id, params)?;
        let vars = named_variables(od, tab, &params)?;
        in_feature_connectors(&mut feature, &mut params, &units, od.doc(), &vars)?;
        let before = feature.params.clone();
        values::apply(&ty.params, &mut feature.params, &params, &units, od.doc(), &vars).map_err(|e| e.under("params"))?;
        feature.drop_unused_sub_features();
        if feature.type_id == "hole" {
            // An edit's values: the ones it changes (feature_get's own values passed back change nothing).
            let edited = feature.params.clone();
            hole_standard(&mut feature, &|k| params.contains_key(k) && edited.get(k) != before.get(k))?;
        }
        ignored = values::ignored_params(&ty.params, &feature.params, &params);
    }
    if let Some(button) = a.opt_str("click")? {
        let old = feature.params.clone();
        click_button(od, tab, &mut feature, index, button, &old, false)?;
    }
    if let Some(n) = a.opt_str("name")? {
        feature.rename(n.trim());
    }
    let name = feature.name.clone();
    edit_studio(od, tab, &studio::edit_description(&name), |ps| {
        studio::edit_feature(ps, index, feature, &config);
        Ok(())
    })?;
    let report = super::regen_report_with(od, tab, &[id])?;
    let st = this_feature_status(&report, &id.to_string());
    let hint = match fix_hint(od, tab, id, &st)? {
        None => union_apart_hint(od, tab, id, &st)?,
        h => h,
    };
    let mut out = json!({ "feature": id.to_string(), "name": name, "feature_status": st, "regeneration": report });
    if !ignored.is_empty() {
        out["ignored"] = json!(ignored);
    }
    if let Some(h) = hint {
        out["hint"] = h;
    }
    Ok(out.into())
}

/// The variables of a Part Studio, by name.
type Variables = std::collections::BTreeMap<String, noshape_units::Quantity>;

/// The variables that the expressions in `params` can name: none where they name none.
pub(super) fn named_variables(od: &mut crate::OpenDoc, tab: noshape_model::document::TabId, params: &serde_json::Map<String, Value>) -> Result<Variables, OpError> {
    fn names_one(v: &Value) -> bool {
        match v {
            Value::String(t) => t.contains('#'),
            Value::Array(list) => list.iter().any(names_one),
            Value::Object(fields) => fields.values().any(names_one),
            _ => false,
        }
    }
    if params.values().any(names_one) { super::sketch::variables_at(od, tab) } else { Ok(Variables::new()) }
}

/// In-feature mate connectors: a selection item `{"mate_connector": {its parameters}}` makes a mate connector inside
/// the feature (Onshape's subFeatures, made from a field's "Select mate connectors" button) and the item names it.
/// It starts as Onshape's: no owner part, Move ticked (live 1851). `{"point": {cPoint parameters}}` makes an
/// in-feature construction point the same way (Onshape's "Edge point" / "Mesh point" sub-features, live 2422) and
/// names its vertex.
pub(super) fn in_feature_connectors(feature: &mut noshape_model::partstudio::Feature, params: &mut serde_json::Map<String, Value>, units: &noshape_units::UnitPrefs, doc: &noshape_model::Document, vars: &Variables) -> Result<(), OpError> {
    type Make<'a> = dyn FnMut(&str, &serde_json::Map<String, Value>, &str) -> Result<String, OpError> + 'a;
    fn walk(v: &mut Value, path: &str, make: &mut Make) -> Result<(), OpError> {
        match v {
            Value::Object(o) if o.len() == 1 && (o.contains_key("mate_connector") || o.contains_key("point")) => {
                let kind = if o.contains_key("point") { "point" } else { "mate_connector" };
                let p = o[kind].as_object().ok_or_else(|| OpError::param(path, &format!("`{kind}`: an object of {} parameters (feature_schema {})", if kind == "point" { "Point" } else { "Mate connector" }, if kind == "point" { "cPoint" } else { "mateConnector" })))?.clone();
                *v = Value::String(make(kind, &p, path)?);
            }
            Value::Array(items) => {
                for (i, it) in items.iter_mut().enumerate() {
                    walk(it, &format!("{path}[{i}]"), make)?;
                }
            }
            Value::Object(o) => {
                for (k, x) in o.iter_mut() {
                    walk(x, &format!("{path}.{k}"), make)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    let Some(ty) = noshape_model::features::get("mateConnector") else { return Ok(()) };
    let mut make = |kind: &str, p: &serde_json::Map<String, Value>, path: &str| -> Result<String, OpError> {
        if kind == "point" {
            let pty = noshape_model::features::get("cPoint").ok_or_else(|| OpError::invalid("points are not available"))?;
            let mut sub = noshape_model::partstudio::Feature::in_feature_point(units).ok_or_else(|| OpError::invalid("points are not available"))?;
            values::apply(&pty.params, &mut sub.params, p, units, doc, vars).map_err(|e| e.under(&format!("{path}.point")))?;
            let id = sub.id;
            feature.sub_features.push(sub);
            return Ok(crate::refs::to_id(&noshape_model::partstudio::Feature::point_vertex(id)));
        }
        let mut sub = noshape_model::partstudio::Feature::in_feature_connector(&noshape_model::partstudio::ConnectorOrigin::plain(noshape_model::reference::Reference::Origin), units).ok_or_else(|| OpError::invalid("mate connectors are not available"))?;
        sub.params.set("originQuery", ParamValue::Query(Vec::new()));
        values::apply(&ty.params, &mut sub.params, p, units, doc, vars).map_err(|e| e.under(&format!("{path}.mate_connector")))?;
        let id = sub.id;
        feature.sub_features.push(sub);
        Ok(format!("mc:{id}.0"))
    };
    for (k, v) in params.iter_mut() {
        walk(v, &format!("params.{k}"), &mut make)?;
    }
    Ok(())
}

fn get(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let id = feature_arg(ps, a, "feature")?;
    let type_id = ps.feature(id).expect("found").type_id.clone();
    load_custom_types(od, &type_id);
    let report = super::regen_report_with(od, tab, &[id])?;
    let ps = doc::studio(od.doc(), tab)?;
    let f = ps.feature(id).expect("found");
    let mut v = feature_json(f);
    v["status"] = this_feature_status(&report, &id.to_string());
    if a.bool_or("blame", false)?
        && let Some(red) = od.blend_blame(tab, id)?
    {
        v["red_selections"] = json!(red.iter().map(crate::refs::to_id).collect::<Vec<_>>());
    }
    let ps = doc::studio(od.doc(), tab)?;
    let f = ps.feature(id).expect("found");
    let tab_name = od.doc().tab(tab).map(|t| t.name.clone()).unwrap_or_default();
    if let Some(o) = super::custom_output(od.doc(), &tab_name, f) {
        v["notices"] = o["notices"].clone();
        v["output"] = o["output"].clone();
    }
    Ok(v.into())
}

/// Custom feature types (`custom:<tab>:<name>`) exist once the document's
/// Feature Studios are compiled in this process (cached by their sources):
/// a fresh CLI process has to before it can read their parameters.
fn load_custom_types(od: &crate::OpenDoc, type_id: &str) {
    if noshape_model::custom::is_custom(type_id) {
        let _ = noshape_model::custom::DocumentScripts::from_document(od.doc());
    }
}

fn list(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let mut r = super::regen_report_all(od, tab)?;
    // The Regeneration times panel: each feature's time, and their sum as its footer.
    let display = od.regenerate(tab, None)?.display;
    let mut total = 0.0;
    for v in r["features"].as_array_mut().into_iter().flatten() {
        let ms = display.features.iter().find(|f| v["id"] == f.id.to_string()).map_or(0.0, |f| f64::from(f.time_ms));
        total += ms;
        v["regen_ms"] = json!((ms * 10.0).round() / 10.0);
    }
    r["regen_ms"] = json!((total * 10.0).round() / 10.0);
    let ps = doc::studio(od.doc(), tab)?;
    r["tab"] = json!({ "id": tab.to_string(), "name": od.doc().tab(tab).map(|t| t.name.clone()) });
    r["folders"] = json!(ps.folders.iter().map(|f| json!({ "id": f.id, "name": f.name, "parent": f.parent, "features": ps.features.iter().filter(|x| x.folder == Some(f.id)).map(|x| x.id.to_string()).collect::<Vec<_>>() })).collect::<Vec<_>>());
    Ok(r.into())
}

fn delete(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let ids = features_arg(ps, a, "features")?;
    let desc = studio::delete_description(ps, &ids);
    edit_studio(od, tab, &desc, |ps| {
        studio::delete_features(ps, &ids);
        Ok(())
    })?;
    Ok(json!({ "deleted": ids.iter().map(|i| i.to_string()).collect::<Vec<_>>(), "regeneration": regen_report(od, tab)? }).into())
}

fn suppress(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let ids = features_arg(ps, a, "features")?;
    let on = a.bool_or("suppressed", true)?;
    let desc = studio::suppress_description(ps, &ids, on);
    edit_studio(od, tab, &desc, |ps| {
        studio::set_suppressed(ps, &ids, on);
        Ok(())
    })?;
    Ok(json!({ "regeneration": regen_report(od, tab)? }).into())
}

fn rollback(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let index = match (a.opt_str("after")?, a.opt_u64("index")?) {
        (Some(_), _) => Some(ps.index_of(feature_arg(ps, a, "after")?).expect("found") + 1),
        (None, Some(i)) => Some(i as usize),
        (None, None) => None,
    };
    edit_studio(od, tab, studio::ROLLBACK_DESCRIPTION, |ps| {
        studio::set_rollback(ps, index);
        Ok(())
    })?;
    Ok(json!({ "regeneration": regen_report(od, tab)? }).into())
}

fn rename(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let id = feature_arg(ps, a, "feature")?;
    let name = a.str("name")?.trim().to_string();
    if name.is_empty() {
        return Err(OpError::param("name", "must not be empty"));
    }
    edit_studio(od, tab, &studio::rename_description(&name), |ps| {
        studio::rename_feature(ps, id, &name);
        Ok(())
    })?;
    Ok(json!({ "feature": id.to_string(), "name": name }).into())
}

fn reorder(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::interaction;
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let moving = features_arg(ps, a, "features")?;
    let to = a.opt_u64("to")?.unwrap_or(0) as usize;
    let order = interaction::reordered(&ps.features, &moving, to).ok_or_else(|| OpError::param("to", "nothing to move there"))?;
    let desc = crate::studio::move_description(ps, &moving);
    edit_studio(od, tab, &desc, |ps| {
        crate::studio::reorder(ps, &order, &moving, false);
        Ok(())
    })?;
    Ok(json!({ "regeneration": regen_report(od, tab)? }).into())
}

fn set_visibility(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let targets = a.array("targets")?.iter().enumerate().map(|(i, v)| crate::refs::parse(v).map_err(|e| e.with_param(format!("targets[{i}]")))).collect::<Result<Vec<_>, _>>()?;
    let hidden = a.bool_or("hidden", true)?;
    let r = od.regenerate(tab, None)?;
    let t = studio::visibility_targets(
        &targets,
        |f| r.display.bodies.iter().filter(|b| b.id.feature == f).map(|b| b.id.clone()).collect(),
        |rf| crate::studio::body_of(&r.display, rf),
    );
    if t.is_empty() {
        return Err(OpError::param("targets", "nothing to hide or show"));
    }
    edit_studio(od, tab, studio::visibility_description(hidden), |ps| {
        studio::set_visibility(ps, &t, hidden);
        Ok(())
    })?;
    Ok(json!({ "parts": t.bodies.iter().map(crate::refs::body_id).collect::<Vec<_>>(), "features": t.features.iter().map(|f| f.to_string()).collect::<Vec<_>>(), "hidden": hidden }).into())
}

fn show_all(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    edit_studio(od, tab, studio::SHOW_ALL_DESCRIPTION, |ps| {
        studio::show_all(ps);
        Ok(())
    })?;
    Ok(json!({ "ok": true }).into())
}

fn dynamic_suppression(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let expr = a.opt_str("unsuppressed_if")?.map(str::trim).filter(|e| !e.is_empty()).map(str::to_string);
    if let Some(name) = a.opt_str("folder")? {
        if a.get("feature").is_some() {
            return Err(OpError::param("folder", "give `feature` or `folder`"));
        }
        let folder = ps.folders.iter().find(|f| f.name == name || f.name.eq_ignore_ascii_case(name)).map(|f| f.id).ok_or_else(|| OpError::not_found(format!("no folder `{name}`")).with_param("folder"))?;
        edit_studio(od, tab, studio::suppression_expr_description(expr.as_deref()), |ps| {
            ps.set_folder_suppression_expr(folder, expr.clone());
            Ok(())
        })?;
        return Ok(json!({ "folder": name, "unsuppressed_if": expr, "regeneration": regen_report(od, tab)? }).into());
    }
    let id = feature_arg(ps, a, "feature")?;
    edit_studio(od, tab, studio::suppression_expr_description(expr.as_deref()), |ps| {
        studio::set_suppression_expr(ps, id, expr.clone());
        Ok(())
    })?;
    Ok(json!({ "feature": id.to_string(), "unsuppressed_if": expr, "regeneration": regen_report(od, tab)? }).into())
}

fn clear_missing(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?.clone();
    let id = feature_arg(&ps, a, "feature")?;
    let name = ps.feature(id).map(|f| f.name.clone()).unwrap_or_default();
    let param = a.opt_str("param")?;
    let missing = studio::missing_reference(od.doc(), &ps);
    let n = studio::clear_missing(&mut ps.clone(), id, param, &missing);
    if n == 0 {
        return Err(OpError::invalid(format!("{name} has no missing references")).with_param("feature"));
    }
    edit_studio(od, tab, &studio::edit_description(&name), |ps| {
        studio::clear_missing(ps, id, param, &missing);
        Ok(())
    })?;
    Ok(json!({ "feature": id.to_string(), "removed": n, "regeneration": regen_report(od, tab)? }).into())
}

fn dependencies(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::interaction;
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let id = feature_arg(ps, a, "feature")?;
    let idx = ps.index_of(id).expect("found");
    let rows = |ids: Vec<noshape_model::FeatureId>| -> Vec<Value> { ids.into_iter().filter_map(|i| ps.feature(i)).map(|f| json!({ "id": f.id.to_string(), "name": f.name, "type": f.type_id })).collect() };
    Ok(json!({
        "feature": id.to_string(),
        "parents": rows(interaction::feature_dependencies(&ps.features, idx)),
        "children": rows(interaction::feature_dependents(&ps.features, idx)),
    })
    .into())
}

/// A `folder` argument: folder id or name.
fn folder_arg(ps: &noshape_model::PartStudio, a: &Args) -> Result<u32, OpError> {
    let found = match a.get("folder") {
        Some(Value::Number(n)) => n.as_u64().and_then(|n| ps.folder(n as u32)),
        Some(Value::String(t)) => ps.folders.iter().find(|f| f.name == *t).or_else(|| t.parse().ok().and_then(|n| ps.folder(n))),
        _ => return Err(OpError::param("folder", "a folder id or name")),
    };
    found.map(|f| f.id).ok_or_else(|| OpError::param("folder", "no such folder (see feature_list)"))
}

fn add_folder(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let ids = if a.get("features").is_some() { features_arg(ps, a, "features")? } else { Vec::new() };
    let name = a.opt_str("name")?.unwrap_or(studio::NEW_FOLDER_NAME).to_string();
    // Onshape's New folder is greyed for a fifth level (it says nothing; the agent API says why).
    if !ps.new_folder_fits(&ids) {
        return Err(OpError::invalid(format!("folders nest at most {} deep: these features are in a folder at that depth", noshape_model::partstudio::MAX_FOLDER_DEPTH)).with_param("features"));
    }
    let mut folder = 0;
    edit_studio(od, tab, studio::ADD_FOLDER_DESCRIPTION, |ps| {
        folder = studio::add_folder(ps, &ids, &name);
        Ok(())
    })?;
    let ps = doc::studio(od.doc(), tab)?;
    let f = ps.folder(folder).expect("added");
    Ok(json!({ "folder": folder, "name": f.name, "parent": f.parent, "features": ps.features.iter().filter(|x| x.folder == Some(folder)).map(|x| x.id.to_string()).collect::<Vec<_>>() }).into())
}

fn rename_folder(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let folder = folder_arg(ps, a)?;
    let name = a.str("name")?.trim().to_string();
    if name.is_empty() {
        return Err(OpError::param("name", "must not be empty"));
    }
    edit_studio(od, tab, &studio::rename_folder_description(&name), |ps| {
        studio::rename_folder(ps, folder, &name);
        Ok(())
    })?;
    Ok(json!({ "folder": folder, "name": name }).into())
}

fn unpack_folder(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    let folder = folder_arg(ps, a)?;
    edit_studio(od, tab, studio::UNPACK_FOLDER_DESCRIPTION, |ps| {
        ps.dissolve_folder(folder);
        Ok(())
    })?;
    Ok(json!({ "unpacked": folder }).into())
}

fn size_plane(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let r = crate::refs::parse_str(a.str("plane")?).filter(|r| matches!(r, noshape_model::reference::Reference::Plane(_) | noshape_model::reference::Reference::FeaturePlane(_) | noshape_model::reference::Reference::ConstructionPlane { .. })).ok_or_else(|| OpError::param("plane", "`plane:top|front|right` or `fplane:…`"))?;
    let shown = od.regenerate(tab, None)?;
    if !shown.display.planes.iter().any(|p| p.reference == r) {
        return Err(OpError::param("plane", "no such plane in this Part Studio"));
    }
    let (hw, hh) = studio::plane_size_to_studio(&shown.display, &r).ok_or_else(|| OpError::invalid("no shown parts to size the plane to"))?;
    edit_studio(od, tab, studio::SIZE_PLANE_DESCRIPTION, |ps| {
        studio::set_plane_size(ps, &r, hw, hh);
        Ok(())
    })?;
    let k = crate::ops::query::len_scale(&od.doc().settings.units);
    Ok(json!({ "plane": a.str("plane")?, "half_width": hw * k, "half_height": hh * k }).into())
}
