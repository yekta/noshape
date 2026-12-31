//! Part Studio edits, shared by the Part Studio view and the agent API. Each
//! function is what one UI command does to the model; the caller commits it
//! as one microversion with the matching description.

use noshape_model::configuration::ConfigValues;
use noshape_model::partstudio::{Feature, PartProperties, PartStudio};
use noshape_model::reference::{BodyId, FeatureId, Reference, TopoName};

/// "Insert feature : Extrude 1".
pub fn insert_description(name: &str) -> String {
    format!("Insert feature : {name}")
}

/// "Edit : Extrude 1".
pub fn edit_description(name: &str) -> String {
    format!("Edit : {name}")
}

/// Accept a new feature's dialog: insert it at `index` (the rollback bar
/// when it opened), advance the bar, and hide the sketch it consumes (Onshape
/// hides the sketch a new feature uses). Returns where it went.
pub fn insert_feature(ps: &mut PartStudio, feature: Feature, index: usize) -> usize {
    hide_used_sketches(ps, &feature, &[]);
    let at = index.min(ps.features.len());
    ps.features.insert(at, feature);
    if let Some(r) = ps.rollback {
        ps.rollback = Some(r + 1);
    }
    sync_sketch_visibility(ps);
    at
}

/// The sketches `feature` uses (all of a loft's profiles) follow it from
/// now on, except those it already used (`before`: a sketch the user
/// showed by hand stays shown). Live (qa LOFT-SKETCH-HIDE): every sketch a
/// committed feature uses is hidden, also one picked in a later edit.
fn hide_used_sketches(ps: &mut PartStudio, feature: &Feature, before: &[FeatureId]) {
    for sid in noshape_model::interaction::consumed_sketches(&ps.features, feature) {
        if before.contains(&sid) || ps.auto_hidden.contains(&sid) {
            continue;
        }
        // Another feature already uses it and it no longer follows its consumers: shown or hidden by hand, it stays so
        // (live2 hm1220-userflow1 s108: Sketch 1 shown after Extrude 1 hid it, still shown once Extrude 2 uses it too).
        let by_hand = ps.features.iter().any(|f| f.id != feature.id && noshape_model::interaction::consumed_sketches(&ps.features, f).contains(&sid));
        if !by_hand {
            ps.auto_hidden.push(sid);
        }
    }
}

/// Live ("psb (10-25 l)" sketch visibility): a consumed sketch is hidden
/// while at least one unsuppressed feature after it and above the rollback bar
/// uses it, shown again when the last one is suppressed, deleted, rolled back
/// (rollback-menus 11-21: the bar under Sketch 1 shows it) or moved above it,
/// and while the sketch itself is suppressed (live fl-suppress-used-sketch s2,
/// fl-mistake-reorder-extrude-above-its-sketch s0), or while every one of them lost
/// its region of it (live b33-dim-boss-zero-width; other failures keep it hidden); a
/// sketch shown or hidden by hand keeps that state.
pub fn sync_sketch_visibility(ps: &mut PartStudio) {
    ps.auto_hidden.retain(|id| ps.features.iter().any(|f| f.id == *id));
    for (sid, consumed) in noshape_model::interaction::auto_hidden_sketches(ps, |i| ps.features[i].suppressed) {
        if let Some(sk) = ps.feature_mut(sid) {
            sk.hidden = consumed;
        }
    }
}

/// Accept an edited feature's dialog: configured parameters go to the active
/// configuration's row, the rest to the feature.
pub fn edit_feature(ps: &mut PartStudio, index: usize, feature: Feature, config: &ConfigValues) {
    let before = ps.features.get(index).map(|f| noshape_model::interaction::consumed_sketches(&ps.features, f)).unwrap_or_default();
    hide_used_sketches(ps, &feature, &before);
    let PartStudio { features, configuration, .. } = ps;
    if let Some(slot) = features.get_mut(index) {
        let mut feature = feature;
        configuration.store_edit(slot, &mut feature, config);
        *slot = feature;
    }
    sync_sketch_visibility(ps);
}

/// "Delete : Extrude 1, Fillet 1".
pub fn delete_description(ps: &PartStudio, ids: &[FeatureId]) -> String {
    let names: Vec<String> = ids.iter().filter_map(|id| ps.feature(*id).map(|f| f.name.clone())).collect();
    format!("Delete : {}", names.join(", "))
}

pub fn delete_features(ps: &mut PartStudio, ids: &[FeatureId]) {
    for id in ids {
        ps.remove(*id);
    }
    sync_sketch_visibility(ps);
}

/// "Suppress : Extrude 2" / "Unsuppress : Extrude 2" (live ver-history-entry-per-edit: the features named, as Delete's).
pub fn suppress_description(ps: &PartStudio, ids: &[FeatureId], suppressed: bool) -> String {
    let names: Vec<String> = ids.iter().filter_map(|id| ps.feature(*id).map(|f| f.name.clone())).collect();
    format!("{} : {}", if suppressed { "Suppress" } else { "Unsuppress" }, names.join(", "))
}

/// Suppress / Unsuppress. Unsuppress on a feature with a dynamic
/// suppression expression drops the expression too (the menu's
/// "Unsuppress" there).
pub fn set_suppressed(ps: &mut PartStudio, ids: &[FeatureId], suppressed: bool) {
    for id in ids {
        if let Some(f) = ps.feature_mut(*id) {
            f.suppressed = suppressed;
            if !suppressed {
                f.suppression_expr = None;
            }
        }
    }
    sync_sketch_visibility(ps);
}

pub fn suppression_expr_description(expr: Option<&str>) -> &'static str {
    if expr.is_some() { "Dynamic suppression" } else { "Remove dynamic suppression" }
}

/// Dynamic suppression ("Unsuppressed if" expression; None removes it).
pub fn set_suppression_expr(ps: &mut PartStudio, id: FeatureId, expr: Option<String>) {
    if let Some(f) = ps.feature_mut(id) {
        f.suppression_expr = expr.filter(|e| !e.trim().is_empty());
    }
}

/// The "Folder name" popup's default (live part-studio/586).
pub const NEW_FOLDER_NAME: &str = "New folder";
pub const ADD_FOLDER_DESCRIPTION: &str = "Add folder";
pub const UNPACK_FOLDER_DESCRIPTION: &str = "Remove folder";

pub fn rename_folder_description(name: &str) -> String {
    format!("Rename folder : {name}")
}

/// Add selection to folder… / the list header's New folder (an empty
/// folder at the rollback bar). An empty name is "New folder".
pub fn add_folder(ps: &mut PartStudio, ids: &[FeatureId], name: &str) -> u32 {
    let name = name.trim();
    ps.new_folder(ids, Some(if name.is_empty() { NEW_FOLDER_NAME } else { name }.to_string()))
}

pub fn rename_folder(ps: &mut PartStudio, folder: u32, name: &str) {
    if let Some(f) = ps.folder_mut(folder) {
        f.name = name.to_string();
    }
}

/// Put the features in `order` (a list drag's or the agent API's move of `moving`); a sketch whose consumer moved above
/// it shows. The rollback bar keeps its place among the features that stay (live2 ev1212-fl-rollback-then-drag: Extrude 1
/// dragged below the bar's rolled-back rows rolls back with them, the bar after Sketch 1; a rolled-back Sketch 2 dragged
/// above Extrude 1 shows, the bar still after Extrude 1). Moved features dropped right at the bar go above it, or below
/// it with `below_bar` (a drop before the bar's first rolled-back row).
pub fn reorder(ps: &mut PartStudio, order: &[FeatureId], moving: &[FeatureId], below_bar: bool) {
    let old: Vec<FeatureId> = ps.features.iter().map(|f| f.id).collect();
    noshape_model::interaction::apply_order(ps, order);
    if let Some(r) = ps.rollback {
        let stays = |id: &&FeatureId| !moving.contains(id);
        let index = |id: &FeatureId| ps.index_of(*id);
        let lo = old[..r.min(old.len())].iter().rev().find(stays).and_then(index).map_or(0, |i| i + 1);
        let hi = old[r.min(old.len())..].iter().find(stays).and_then(index).unwrap_or(ps.features.len());
        ps.rollback = Some(if below_bar { lo } else { hi.max(lo) }).filter(|i| *i < ps.features.len());
    }
    sync_sketch_visibility(ps);
}

pub const ROLLBACK_DESCRIPTION: &str = "Move rollback bar";

/// Rollback bar after `index` features (None: at the end).
pub fn set_rollback(ps: &mut PartStudio, index: Option<usize>) {
    ps.rollback = index.filter(|i| *i < ps.features.len());
    sync_sketch_visibility(ps);
}

/// "Rename : <new name>".
pub fn rename_description(name: &str) -> String {
    format!("Rename : {name}")
}

/// A feature list move's undo step (live feel/featurelist.json "undo_description"): "Move Extrude 3", "Move 2 features".
pub fn move_description(ps: &PartStudio, moving: &[FeatureId]) -> String {
    match moving {
        [one] => format!("Move {}", ps.feature(*one).map(|f| f.name.as_str()).unwrap_or_default()),
        _ => format!("Move {} features", moving.len()),
    }
}

/// Rename a feature; an empty name gives it back its default name (live
/// qa4 r5 s8 (5): "Fillet 2"), the lowest free "<type> N".
pub fn rename_feature(ps: &mut PartStudio, id: FeatureId, name: &str) {
    let name = name.trim();
    if name.is_empty() {
        let Some(ty) = ps.feature(id).and_then(|f| f.feature_type()) else { return };
        if let Some(f) = ps.feature_mut(id) {
            f.name.clear();
        }
        let default = ps.next_name(ty);
        if let Some(f) = ps.feature_mut(id) {
            f.name = default;
            f.custom_name = false;
        }
        return;
    }
    if let Some(f) = ps.feature_mut(id) {
        f.rename(name);
    }
}

/// What Hide / Show changes: parts, features (sketches, planes, mate
/// connectors) and default geometry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VisibilityTargets {
    pub bodies: Vec<BodyId>,
    pub features: Vec<FeatureId>,
    pub defaults: Vec<Reference>,
}

impl VisibilityTargets {
    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty() && self.features.is_empty() && self.defaults.is_empty()
    }
}

/// Sort selected references into visibility targets. `made_by` lists the
/// parts a feature made (a feature that made parts hides its parts;
/// sketches, planes and connectors hide themselves); `body_of` finds the
/// part a face, edge or vertex belongs to.
pub fn visibility_targets(targets: &[Reference], made_by: impl Fn(FeatureId) -> Vec<BodyId>, body_of: impl Fn(&Reference) -> Option<BodyId>) -> VisibilityTargets {
    let mut t = VisibilityTargets::default();
    for r in targets {
        match r {
            // A FeatureScript feature's plane hides on its own (live 11-02), as the default planes.
            Reference::Origin | Reference::Plane(_) | Reference::ConstructionPlane { .. } => t.defaults.push(r.clone()),
            Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } | Reference::Sketch(sketch) => t.features.push(*sketch),
            Reference::FeaturePlane(f) | Reference::MateConnector { feature: f, .. } => t.features.push(*f),
            Reference::Feature(f) => {
                let made = made_by(*f);
                if made.is_empty() {
                    t.features.push(*f);
                } else {
                    t.bodies.extend(made);
                }
            }
            r => {
                if let Some(b) = body_of(r) {
                    t.bodies.push(b);
                }
            }
        }
    }
    t
}

/// The part a reference belongs to: a part itself, or one of its faces,
/// edges or vertices.
pub fn body_of(display: &noshape_model::display::StudioDisplay, r: &Reference) -> Option<BodyId> {
    match r {
        Reference::Body(b) => Some(b.clone()),
        _ => display.bodies.iter().find(|b| b.face_refs.contains(r) || b.edge_refs.contains(r) || b.vertex_refs.contains(r)).map(|b| b.id.clone()),
    }
}

/// "Hide" / "Show".
pub fn visibility_description(hidden: bool) -> &'static str {
    if hidden { "Hide" } else { "Show" }
}

pub fn set_visibility(ps: &mut PartStudio, t: &VisibilityTargets, hidden: bool) {
    for b in &t.bodies {
        if hidden {
            ps.part_properties.entry(b.clone()).or_default().hidden = true;
        } else if let Some(p) = ps.part_properties.get_mut(b) {
            p.hidden = false;
        }
    }
    for f in &t.features {
        // By hand: no longer follows its consumers (a manual Show is sticky).
        ps.auto_hidden.retain(|x| x != f);
        if let Some(f) = ps.feature_mut(*f) {
            f.hidden = hidden;
        }
    }
    for d in &t.defaults {
        ps.hidden_defaults.retain(|x| x != d);
        if hidden {
            ps.hidden_defaults.push(d.clone());
        }
    }
}

/// Which of some parts, planes and features were hidden at one time.
#[derive(Clone, Debug, PartialEq)]
pub struct Visibility {
    /// `None`: no properties stored for the part, so shown.
    bodies: Vec<(BodyId, Option<bool>)>,
    /// (hidden, hidden by itself as consumed)
    features: Vec<(FeatureId, bool, bool)>,
    planes: Vec<Reference>,
    /// All the default geometry then hidden, in its order.
    hidden: Vec<Reference>,
}

impl Visibility {
    pub fn of(ps: &PartStudio, t: &VisibilityTargets) -> Self {
        Self {
            bodies: t.bodies.iter().map(|b| (b.clone(), ps.part_properties.get(b).map(|p| p.hidden))).collect(),
            features: ps.features.iter().filter(|f| t.features.contains(&f.id)).map(|f| (f.id, f.hidden, ps.auto_hidden.contains(&f.id))).collect(),
            planes: t.defaults.clone(),
            hidden: ps.hidden_defaults.clone(),
        }
    }

    /// The same parts, planes and features as they are now.
    pub fn now(&self, ps: &PartStudio) -> Self {
        let features = self.features.iter().map(|f| f.0).collect();
        Self::of(ps, &VisibilityTargets { bodies: self.bodies().cloned().collect(), features, defaults: self.planes.clone() })
    }

    pub fn bodies(&self) -> impl Iterator<Item = &BodyId> + '_ {
        self.bodies.iter().map(|b| &b.0)
    }

    pub fn features(&self) -> impl Iterator<Item = FeatureId> + '_ {
        self.features.iter().map(|f| f.0)
    }

    pub fn holds_any(&self, t: &VisibilityTargets) -> bool {
        self.planes.iter().any(|p| t.defaults.contains(p)) || self.features.iter().any(|f| t.features.contains(&f.0)) || self.bodies().any(|b| t.bodies.contains(b))
    }

    /// Hidden and shown as then; everything else stays.
    pub fn put(&self, ps: &mut PartStudio) {
        for (id, hidden) in &self.bodies {
            if let Some(hidden) = hidden {
                ps.part_properties.entry(id.clone()).or_default().hidden = *hidden;
                continue;
            }
            let Some(p) = ps.part_properties.get_mut(id) else { continue };
            p.hidden = false;
            if *p == PartProperties::default() {
                ps.part_properties.remove(id);
            }
        }
        for (id, hidden, auto) in &self.features {
            let Some(f) = ps.feature_mut(*id) else { continue };
            f.hidden = *hidden;
            ps.auto_hidden.retain(|x| x != id);
            if *auto {
                ps.auto_hidden.push(*id);
            }
        }
        let now = std::mem::take(&mut ps.hidden_defaults);
        ps.hidden_defaults = self.hidden.iter().filter(|r| self.planes.contains(r) || now.contains(r)).cloned().collect();
        ps.hidden_defaults.extend(now.into_iter().filter(|r| !self.planes.contains(r) && !self.hidden.contains(r)));
    }
}

pub const SHOW_ALL_DESCRIPTION: &str = "Show all";

/// Context menu "Show all": parts, sketches, planes and default geometry.
pub fn show_all(ps: &mut PartStudio) {
    for p in ps.part_properties.values_mut() {
        p.hidden = false;
    }
    for f in &mut ps.features {
        f.hidden = false;
    }
    ps.auto_hidden.clear();
    ps.hidden_defaults.clear();
}

/// Parts list › Rename: "Rename : <name>".
pub fn rename_part_description(name: &str) -> String {
    format!("Rename : {name}")
}

/// A part name live refuses (ex467-rename-html: "Bracket <A>"; "Bracket <A" is kept): a `<` with a `>` after it.
pub const NAME_HAS_HTML: &str = "Name cannot contain HTML.";

pub fn name_has_html(name: &str) -> bool {
    name.find('<').is_some_and(|i| name[i..].contains('>'))
}

/// Parts list › Rename: the part's name. `pieces`: the display's, which keep their names.
pub fn rename_part(ps: &mut PartStudio, body: &BodyId, name: &str, pieces: &[(BodyId, BodyId)]) {
    ps.keep_pieces_look(body, pieces);
    ps.part_properties.entry(body.clone()).or_default().name = Some(name.to_string());
}

/// The part Properties dialog's values.
#[derive(Clone, Debug, Default)]
pub struct PartPropertyValues {
    pub name: String,
    pub description: String,
    pub part_number: String,
    pub revision: String,
    pub meta: noshape_model::partstudio::ItemMeta,
    /// Mass override, kg.
    pub mass_override: Option<f64>,
}

/// Properties › Save: "Properties : <name>".
pub fn properties_description(name: &str) -> String {
    format!("Properties : {name}")
}

/// Whether a part's Properties Save is an Undo step: its metadata, the name too, isn't in live's feature history
/// (parts-multi-properties, properties-name-save-renames: Save leaves Undo off; the parts list's rename is a step); its
/// mass override is (Mass properties' ✓).
pub fn properties_save_is_undo_step(ps: &PartStudio, body: &BodyId, v: &PartPropertyValues) -> bool {
    v.mass_override != ps.part_properties.get(body).and_then(|p| p.mass_override)
}

/// Properties › Save: the part's values. Fields configured for the active
/// configuration (`configured`, by their label: "Name", "Description",
/// "Part number", "Revision", "Vendor", "Project", "Product line", "Title
/// 1"…"Title 3") keep the part's own value; empty texts clear.
pub fn set_part_properties(ps: &mut PartStudio, body: &BodyId, v: &PartPropertyValues, configured: &[&str], pieces: &[(BodyId, BodyId)]) {
    ps.keep_pieces_look(body, pieces);
    apply_part_values(ps.part_properties.entry(body.clone()).or_default(), v, configured);
}

/// `v` in a part's own properties `p`, but for its `configured` fields.
pub fn apply_part_values(p: &mut PartProperties, v: &PartPropertyValues, configured: &[&str]) {
    let has = |f: &str| configured.contains(&f);
    let old = p.meta.clone();
    if !has("Name") {
        p.name = Some(v.name.clone());
    }
    if !has("Description") {
        p.description = Some(v.description.clone()).filter(|s| !s.is_empty());
    }
    if !has("Part number") {
        p.part_number = Some(v.part_number.clone()).filter(|s| !s.is_empty());
    }
    if !has("Revision") {
        p.revision = Some(v.revision.clone()).filter(|s| !s.is_empty());
    }
    p.meta = v.meta.clone();
    for (f, new, was) in [
        ("Vendor", &mut p.meta.vendor, old.vendor),
        ("Project", &mut p.meta.project, old.project),
        ("Product line", &mut p.meta.product_line, old.product_line),
        ("Title 1", &mut p.meta.title1, old.title1),
        ("Title 2", &mut p.meta.title2, old.title2),
        ("Title 3", &mut p.meta.title3, old.title3),
    ] {
        if has(f) {
            *new = was;
        }
    }
    p.mass_override = v.mass_override;
}

/// Context menu "Paste sketch" on a plane or planar face (after "Copy
/// sketch"): the sketches pasted at the rollback bar and moved onto `plane`.
/// One edit, "Paste sketch". Returns the new sketches.
pub fn paste_sketches_onto(ps: &mut PartStudio, sketches: &[noshape_model::partstudio::Feature], plane: noshape_model::reference::Reference) -> Vec<noshape_model::reference::FeatureId> {
    let at = ps.rollback_index();
    let ids = ps.paste_features(sketches, at);
    for id in &ids {
        if let Some(f) = ps.feature_mut(*id) {
            f.params.set("sketchPlane", noshape_model::params::ParamValue::Query(vec![plane.clone()]));
            // Shown, whatever the copied sketch was (live ui-parity sketch-row-copy-paste-onto-front).
            f.hidden = false;
            if let Some(noshape_model::params::ParamValue::Sketch(d)) = f.params.get("sketch") {
                let mut d = (**d).clone();
                noshape_scene::sketch_mode::centre_pasted_sketch(&mut d);
                f.params.set("sketch", noshape_model::params::ParamValue::Sketch(std::sync::Arc::new(d)));
            }
        }
    }
    ids
}

// ------------------------------------------------------------ new-feature dialog logic

/// Parameter changes a new feature's dialog makes on its own.
pub type AutoChanges = Vec<(&'static str, noshape_model::params::ParamValue)>;

/// Onshape's automatic choices in a new Extrude / Revolve / Sweep / Thicken
/// from the parts its profiles lie on: Thicken's operation, merge scope and
/// flip (thickenEditLogic); a Remove / Intersect Extrude on a part points
/// into it. `user_set`: the fields the user set (left alone). `display`: the
/// Part Studio before the feature.
pub fn auto_operation(ps: &PartStudio, display: &noshape_model::display::StudioDisplay, f: &Feature, user_set: &dyn Fn(&str) -> bool) -> AutoChanges {
    use noshape_model::params::ParamValue;
    let ty = f.type_id.as_str();
    if !matches!(ty, "extrude" | "revolve" | "sweep" | "thicken") {
        return Vec::new();
    }
    // Sweep's profiles are `profiles` (sweep.fs); the others' `entities`.
    let profiles_id = if ty == "sweep" { "profiles" } else { "entities" };
    let p = &f.params;
    let (op_user, flip_user, scope_user) = (user_set("operationType"), user_set("oppositeDirection"), user_set("booleanScope"));
    let (op, flipped) = (p.enum_("operationType").to_string(), p.bool("oppositeDirection"));
    // thickenEditLogic counts only faces of solids (live L18: a surface's
    // face leaves the operation on New).
    let solid = |b: &BodyId| ty != "thicken" || display.bodies.iter().find(|x| &x.id == b).is_some_and(|x| x.kind == noshape_model::display::BodyKind::Solid);
    // Parts the profiles lie on: a picked face, or the face a sketch was
    // drawn on.
    let host_of = |r: &Reference| match r {
        Reference::Face(_) => body_of(display, r).filter(|b| solid(b)),
        Reference::SketchRegion { sketch, .. } | Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) if ty != "thicken" => {
            let plane = ps.feature(*sketch)?.params.query("sketchPlane").first().cloned()?;
            body_of(display, &plane)
        }
        _ => None,
    };
    let profiles = p.query(profiles_id);
    let hosts: Vec<BodyId> = if ty == "thicken" {
        let mut v: Vec<BodyId> = Vec::new();
        for b in profiles.iter().filter_map(host_of) {
            if !v.contains(&b) {
                v.push(b);
            }
        }
        v
    } else {
        profiles.iter().find_map(host_of).into_iter().collect()
    };
    let mut changes: AutoChanges = Vec::new();
    if !op_user && ty == "thicken" {
        // thickenEditLogic: Remove when the wall points into the part.
        let want = match (hosts.is_empty(), flipped) {
            (true, _) => "NEW",
            (false, true) => "REMOVE",
            _ => "ADD",
        };
        if op != want {
            changes.push(("operationType", ParamValue::Enum(want.into())));
        }
    }
    // The merge scope follows the profiles' parts until the user sets it, also when the user picked the operation
    // (live, qa5 EXT1: Remove fills "Part 1"; th122-cyl-cone: a second face's part joins it).
    let scope: Vec<Reference> = hosts.iter().map(|b| Reference::Body(b.clone())).collect();
    if ty == "thicken" && !hosts.is_empty() && !scope_user && p.query("booleanScope") != scope.as_slice() {
        changes.push(("booleanScope", ParamValue::Query(scope)));
    }
    // thickenEditLogic's canSetBooleanFlip: a user-picked Remove or Intersect flips the wall (into the part), New or
    // Add back, faces picked or not (live thicken-remove-keep-tools); not once Thickness 2 or the scope was set.
    if ty == "thicken" && op_user && !flip_user && !scope_user && !user_set("thickness2") {
        let into = matches!(op.as_str(), "REMOVE" | "INTERSECT");
        if flipped != into {
            changes.push(("oppositeDirection", ParamValue::Bool(into)));
        }
    }
    if ty == "extrude" && !flip_user && !hosts.is_empty() {
        let into = matches!(op.as_str(), "REMOVE" | "INTERSECT");
        if flipped != into {
            changes.push(("oppositeDirection", ParamValue::Bool(into)));
        }
    }
    changes
}

/// Onshape's booleanStepEditLogic (booleanHeuristics.fs) for a new
/// Extrude / Revolve / Sweep / Loft, from the parts its tool touches in the
/// preview: one part → Add into it; none or several → New with an empty
/// scope. Nothing once the user set the scope or "Merge with all"; a
/// user-picked operation keeps it and only an empty scope is filled (live:
/// an Add over three parts starts with an empty scope and fails "No merge
/// scope selected.", qa5 BOOL4; a Remove over Part 1 gets "Part 1",
/// part-studio/234).
pub fn boolean_edit_logic(f: &Feature, user_set: &dyn Fn(&str) -> bool, touched: &[BodyId]) -> AutoChanges {
    use noshape_model::params::ParamValue;
    if !matches!(f.type_id.as_str(), "extrude" | "revolve" | "sweep" | "loft") {
        return Vec::new();
    }
    let p = &f.params;
    if user_set("booleanScope") || user_set("defaultScope") || p.enum_("bodyType") == "SURFACE" {
        return Vec::new();
    }
    let (op, scope, op_user) = (p.enum_("operationType").to_string(), p.query("booleanScope").to_vec(), user_set("operationType"));
    if op_user && op == "NEW" {
        return Vec::new();
    }
    let can_scope = !op_user || scope.is_empty();
    let (want_op, want_scope): (&str, Vec<Reference>) = match touched {
        [one] => ("ADD", vec![Reference::Body(one.clone())]),
        _ => ("NEW", Vec::new()),
    };
    let mut changes: AutoChanges = Vec::new();
    // Remove / Intersect picked by the flip logic stay (canSetBooleanFlip).
    if !op_user && op != want_op && !matches!(op.as_str(), "REMOVE" | "INTERSECT") {
        changes.push(("operationType", ParamValue::Enum(want_op.into())));
    }
    if can_scope && scope != want_scope && !(op_user && want_scope.is_empty()) {
        changes.push(("booleanScope", ParamValue::Query(want_scope)));
    }
    changes
}

/// The new feature dialog's Boolean choices after a preview, as the open
/// dialog makes them (std booleanStepEditLogic): when the tool itself can't
/// be built (Extrude's Direction ticked with nothing picked) the operation
/// and merge scope stay as they are; only a failing boolean (its merge
/// scope at fault) is judged. Otherwise [`boolean_edit_logic`] on the parts
/// the tool touched. The app's dialog and the agent API both call this.
pub fn boolean_choices(f: &Feature, user_set: &dyn Fn(&str) -> bool, state: &noshape_model::display::FeatureState) -> AutoChanges {
    if state.status == noshape_model::display::FeatureStatus::Error && !state.faulty.iter().any(|p| p == "booleanScope") {
        return Vec::new();
    }
    boolean_edit_logic(f, user_set, &state.touched)
}

/// A new Hole's Merge scope is the parts its holes reach and follows a
/// deeper or shallower hole until the user sets it (live L57); more parts
/// behind the locations than in front flips it (holeScopeFlipHeuristics)
/// until the user sets the flip. Returns the changes (a flip alone first).
pub fn hole_scope_logic(f: &Feature, user_set: &dyn Fn(&str) -> bool, touched: &[BodyId], behind: &[BodyId]) -> AutoChanges {
    use noshape_model::params::ParamValue;
    let p = &f.params;
    // std's holeEditLogic decides them where it runs (the dialog, dialog_logic).
    if f.type_id != "hole" || p.query("locations").is_empty() || noshape_model::custom::std_feature::has_editing_logic("hole") {
        return Vec::new();
    }
    let user = user_set("scope");
    if !user_set("oppositeDirection") && !user && behind.len() > touched.len() {
        return vec![("oppositeDirection", ParamValue::Bool(!p.bool("oppositeDirection")))];
    }
    if user {
        return Vec::new();
    }
    let want: Vec<Reference> = touched.iter().cloned().map(Reference::Body).collect();
    if want.as_slice() == p.query("scope") {
        return Vec::new();
    }
    vec![("scope", ParamValue::Query(want))]
}

// ------------------------------------------------------------ configured sketch dimensions

pub const CONFIGURE_DIMENSION: &str = "Configure dimension";
pub const UNCONFIGURE_DIMENSION: &str = "Unconfigure dimension";

/// The configured-parameter key of sketch dimension `cid`.
pub fn configured_dim_key(cid: u32) -> String {
    format!("{}{}", noshape_model::regen::features::sketch::CONFIGURED_DIMENSION_PREFIX, cid)
}

/// Sketch dimension menu › Configure dimension with a List or Checkbox
/// input: every option starts with the dimension's current value `text`.
pub fn configure_dimension(ps: &mut PartStudio, sketch: FeatureId, cid: u32, input: &str, text: &str) -> bool {
    use noshape_model::configuration::{ConfigInputKind, ConfiguredParam};
    use noshape_model::params::ParamValue;
    let key = configured_dim_key(cid);
    let keys: Vec<String> = match ps.configuration.inputs.iter().find(|i| i.id == input).map(|i| &i.kind) {
        Some(ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
        Some(ConfigInputKind::Checkbox { .. }) => vec!["true".into(), "false".into()],
        _ => return false,
    };
    ps.configuration.configured.retain(|c| !(c.feature == sketch && c.param == key));
    let values = keys.into_iter().map(|k| (k, ParamValue::Expr(noshape_units::ExprValue::new(text)))).collect();
    ps.configuration.configured.push(ConfiguredParam { input: input.to_string(), feature: sketch, param: key, values });
    true
}

/// Sketch dimension menu › Unconfigure dimension.
pub fn unconfigure_dimension(ps: &mut PartStudio, sketch: FeatureId, cid: u32) {
    let key = configured_dim_key(cid);
    ps.configuration.configured.retain(|c| !(c.feature == sketch && c.param == key));
}

/// A sketch dimension's value as its value box shows it: the expression
/// typed, else the measured value in the workspace units.
pub fn dimension_text(data: &noshape_model::sketch_feature::SketchData, cid: u32, units: &noshape_units::UnitPrefs) -> Option<String> {
    data.dimension_exprs.get(&cid).map(|e| e.text.clone()).or_else(|| {
        let c = data.sketch.constraint(noshape_sketch::ConstraintId(cid))?;
        Some(noshape_units::format_quantity_exact(noshape_units::Quantity::new(c.kind.value()?, noshape_scene::sketch_mode::dim_unit(&c.kind)), units))
    })
}

pub const SIZE_PLANE_DESCRIPTION: &str = "Size to Part Studio";

/// Plane menu › Size to Part Studio: the plane's half width and height that
/// cover the shown parts' boxes, 10 % over. None without parts.
pub fn plane_size_to_studio(display: &noshape_model::display::StudioDisplay, r: &Reference) -> Option<(f64, f64)> {
    let f = display.planes.iter().find(|p| &p.reference == r)?.frame;
    let (mut hw, mut hh) = (0.0f64, 0.0f64);
    for (lo, hi) in display.bodies.iter().filter(|b| !b.hidden).filter_map(|b| b.bounds) {
        for k in 0..8 {
            let c = glam::DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z }) - f.origin;
            hw = hw.max(c.dot(f.x).abs());
            hh = hh.max(c.dot(f.y).abs());
        }
    }
    (hw > 0.0 && hh > 0.0).then_some((hw * 1.1, hh * 1.1))
}

pub fn set_plane_size(ps: &mut PartStudio, r: &Reference, half_width: f64, half_height: f64) {
    set_plane_rect(ps, r, half_width, half_height, 0.0, 0.0);
}

/// A plane's shown rectangle: half sizes and centre in its frame (a corner
/// drag, live "icons2 plane resize handles").
pub fn set_plane_rect(ps: &mut PartStudio, r: &Reference, half_width: f64, half_height: f64, center_x: f64, center_y: f64) {
    ps.plane_sizes.retain(|(x, ..)| x != r);
    ps.plane_sizes.push((r.clone(), half_width, half_height));
    ps.plane_centers.retain(|(x, ..)| x != r);
    if center_x != 0.0 || center_y != 0.0 {
        ps.plane_centers.push((r.clone(), center_x, center_y));
    }
}

/// History text of a plane corner drag (live "Change size : Top").
pub fn change_size_description(plane: &str) -> String {
    format!("Change size : {plane}")
}

/// Plane frame of a plane, planar face, sketch or mate connector (a section
/// view's or a sketch's plane).
pub fn frame_of_ref(display: &noshape_model::display::StudioDisplay, ctx: Option<&noshape_model::regen::context::Context>, r: &Reference) -> Option<noshape_model::display::PlaneFrame> {
    use noshape_model::display::PlaneFrame;
    match r {
        Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => display.planes.iter().find(|p| &p.reference == r).map(|p| p.frame),
        Reference::SketchRegion { sketch, .. } | Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => display.sketches.iter().find(|s| s.feature == *sketch).map(|s| s.frame),
        Reference::MateConnector { .. } => display.connectors.iter().find(|c| &c.reference == r).map(|c| PlaneFrame { origin: c.origin, x: c.x, y: c.z.cross(c.x), normal: c.z }),
        Reference::Face(n) => ctx?.bodies.iter().find_map(|b| {
            let fi = *b.find_faces(n).first()?;
            let pl = b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi).ok()?.face_plane().ok()??;
            let (normal, x) = (pl.unit_normal(), pl.unit_x());
            Some(PlaneFrame { origin: pl.origin, x, y: normal.cross(x), normal })
        }),
        _ => None,
    }
}

/// A Section view plane for a reference: [`frame_of_ref`]'s, or for a cylinder or cone face the plane through its
/// axis and its reference direction, its normal reference × axis (live 11-02: live-30's bosses, axis -Z and reference
/// -X in our x_t, read "Section plane 1 (Front)" and lose their front halves, wherever picked).
pub fn section_frame_of_ref(display: &noshape_model::display::StudioDisplay, ctx: Option<&noshape_model::regen::context::Context>, r: &Reference) -> Option<noshape_model::display::PlaneFrame> {
    if let Some(f) = frame_of_ref(display, ctx, r) {
        return Some(f);
    }
    let Reference::Face(n) = r else { return None };
    ctx?.bodies.iter().find_map(|b| {
        let fi = *b.find_faces(n).first()?;
        let (origin, axis, x_dir) = match b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi).ok()?.face_surface().ok()? {
            noshape_kernel::Surface::Cylinder { origin, axis, x_dir, .. } | noshape_kernel::Surface::Cone { origin, axis, x_dir, .. } => (origin, axis.normalize(), x_dir.normalize()),
            _ => return None,
        };
        let normal = x_dir.cross(axis).normalize_or_zero();
        Some(noshape_model::display::PlaneFrame { origin, x: x_dir, y: normal.cross(x_dir), normal })
    })
}

#[cfg(test)]
mod rename_tests {
    use super::*;

    /// Live (qa4 r5 s8 (5)): renaming to an empty name gives the feature
    /// its default name back.
    #[test]
    fn an_empty_name_restores_the_default_name() {
        let mut ps = noshape_model::demo::plate_studio();
        let ext = ps.features.iter().find(|f| f.type_id == "extrude").map(|f| (f.id, f.name.clone())).expect("extrude");
        rename_feature(&mut ps, ext.0, "Renamed");
        assert_eq!(ps.feature(ext.0).map(|f| (f.name.as_str(), f.custom_name)), Some(("Renamed", true)));
        rename_feature(&mut ps, ext.0, "  ");
        assert_eq!(ps.feature(ext.0).map(|f| (f.name.clone(), f.custom_name)), Some((ext.1, false)));
    }
}


/// The feature that made an edge or vertex: the latest of its faces' creators in `ps` (a part corner's menu starts
/// Edit Extrude 1…, live "ui (10-24 c)"; a fillet's tangent edge is Fillet 1's, live ui-parity measure-fillet-face).
pub fn edge_creator(n: &noshape_model::reference::TopoName, ps: &PartStudio) -> Option<FeatureId> {
    edge_creator_by(n, |f| ps.features.iter().position(|x| x.id == f))
}

/// [`edge_creator`] with the features' order given by `order` (creators it doesn't know, a derived or context
/// feature's, come before those it does).
pub fn edge_creator_by(n: &noshape_model::reference::TopoName, order: impl Fn(FeatureId) -> Option<usize>) -> Option<FeatureId> {
    let latest = |faces: &[std::sync::Arc<TopoName>]| faces.iter().filter_map(|f| f.creator()).max_by_key(|f| order(*f));
    match n {
        TopoName::Edge { faces, .. } => latest(faces),
        TopoName::Vertex { faces, .. } => latest(faces),
        TopoName::Boundary { face, .. } => face.creator(),
        other => other.creator(),
    }
}

/// Which references of a Part Studio's features are missing (a selection
/// row's "Clear missing references"): their creating feature is gone or
/// suppressed. Features of a derived part's source studio count as present
/// (its parts keep their names, qa5 DER4); Assembly context geometry is
/// never missing (a snapshot).
pub fn missing_reference(doc: &noshape_model::Document, ps: &PartStudio) -> impl Fn(&Reference) -> bool + Send + Sync + 'static {
    // A feature's in-feature mate connectors live with it.
    let mut live: std::collections::HashSet<FeatureId> = ps.features.iter().filter(|f| !f.suppressed).flat_map(|f| std::iter::once(f.id).chain(f.sub_features.iter().map(|s| s.id))).collect();
    for f in ps.features.iter().filter(|f| f.type_id == "importDerived" && !f.suppressed) {
        let key = f.params.text("partStudio").trim().to_string();
        if let Some(noshape_model::document::TabContent::PartStudio(src)) = doc.tabs.iter().find(|t| t.id.to_string() == key).map(|t| &t.content) {
            live.extend(src.features.iter().filter(|g| !g.suppressed).map(|g| g.id));
        }
    }
    let order: std::collections::HashMap<FeatureId, usize> = ps.features.iter().enumerate().map(|(i, f)| (f.id, i)).collect();
    let gone = move |f: FeatureId| !live.contains(&f) && !noshape_model::in_context::is_context_feature(f);
    move |r: &Reference| match r {
        // Also one beside a face of a deleted feature (a plain id; live missing-sel-1210: an edge of Chamfer 1 and
        // Extrude 1, Chamfer 1 deleted, reads "Missing Edge").
        Reference::Edge(n) | Reference::Vertex(n) => {
            let faces: &[std::sync::Arc<TopoName>] = match n {
                TopoName::Edge { faces, .. } => faces,
                TopoName::Vertex { faces, .. } => faces,
                _ => &[],
            };
            edge_creator_by(n, |f| order.get(&f).copied()).is_some_and(&gone) || faces.iter().filter_map(|f| f.creator()).any(|f| f.0 != 0 && f.0 >> 48 == 0 && gone(f))
        }
        r => r.depends_on().is_some_and(&gone),
    }
}

/// Clear missing references on feature `id`'s query fields (`param`, or
/// every field, arrays' rows included). How many were removed.
pub fn clear_missing(ps: &mut PartStudio, id: FeatureId, param: Option<&str>, missing: &dyn Fn(&Reference) -> bool) -> usize {
    use noshape_model::params::{ParamValue, ParamValues};
    fn walk(v: &mut ParamValues, param: Option<&str>, missing: &dyn Fn(&Reference) -> bool) -> usize {
        let mut n = 0;
        for (k, p) in v.0.iter_mut() {
            match p {
                ParamValue::Query(q) if param.is_none_or(|x| x == k) => {
                    let before = q.len();
                    q.retain(|r| !missing(r));
                    n += before - q.len();
                }
                ParamValue::Array(items) => n += items.iter_mut().map(|it| walk(it, param, missing)).sum::<usize>(),
                _ => {}
            }
        }
        n
    }
    ps.feature_mut(id).map_or(0, |f| walk(&mut f.params, param, missing))
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::display::{FeatureState, FeatureStatus};
    use noshape_model::params::ParamValue;

    fn state(status: FeatureStatus, faulty: &[&str], touched: Vec<BodyId>) -> FeatureState {
        FeatureState { id: FeatureId::new_random(), status, message: None, underdefined: false, time_ms: 0.0, faulty: faulty.iter().map(|s| s.to_string()).collect(), invalid_input: false, drawn_failed: false, computed: Vec::new(), variable: None, touched, error_mesh: None, error_parts: Vec::new(), error_refs: Vec::new(), touched_behind: Vec::new(), debug: Default::default(), toggle_points: Vec::new(), manipulators: Vec::new(), missing: 0, missing_refs: Vec::new() }
    }

    /// An Extrude already Adding into Part 1 (a first preview touched it).
    fn adding() -> (Feature, BodyId) {
        let part = BodyId { feature: FeatureId::new_random(), index: 0 };
        let mut f = PartStudio::new().new_feature("extrude", &noshape_units::UnitPrefs::default()).unwrap();
        f.params.set("operationType", ParamValue::Enum("ADD".into()));
        f.params.set("booleanScope", ParamValue::Query(vec![Reference::Body(part.clone())]));
        (f, part)
    }

    #[test]
    fn a_tool_that_fails_keeps_the_operation() {
        let (f, _) = adding();
        // Direction ticked with nothing picked: the tool fails, touches nothing.
        let st = state(FeatureStatus::Error, &["extrudeDirection"], Vec::new());
        assert!(boolean_choices(&f, &|_| false, &st).is_empty());
        // Without the rule the empty preview would turn it into New.
        assert!(!boolean_edit_logic(&f, &|_| false, &[]).is_empty());
    }

    #[test]
    fn a_failing_boolean_is_judged() {
        let (f, part) = adding();
        let st = state(FeatureStatus::Error, &["booleanScope"], Vec::new());
        let c = boolean_choices(&f, &|_| false, &st);
        assert!(c.iter().any(|(k, v)| *k == "operationType" && *v == ParamValue::Enum("NEW".into())), "{c:?}");
        // A working tool over one part: Add into it, nothing to change.
        let ok = state(FeatureStatus::Ok, &[], vec![part]);
        assert!(boolean_choices(&f, &|_| false, &ok).is_empty());
    }
}

#[cfg(test)]
mod sketch_visibility_tests {
    use super::*;
    use noshape_model::params::ParamValue;
    use noshape_model::reference::Reference;

    /// Live "psb (10-25 l)" steps (a)–(d).
    #[test]
    fn consumed_sketches_follow_their_consumers_as_live() {
        let units = noshape_units::UnitPrefs::default();
        let mut ps = PartStudio::new();
        let sk = ps.new_feature("sketch", &units).unwrap();
        let sid = sk.id;
        ps.features.push(sk);
        let extrude = |ps: &PartStudio| {
            let mut f = ps.new_feature("extrude", &units).unwrap();
            f.params.set("entities", ParamValue::Query(vec![Reference::Sketch(sid)]));
            f
        };
        let e1 = extrude(&ps);
        let id1 = e1.id;
        insert_feature(&mut ps, e1, 1);
        let hidden = |ps: &PartStudio| ps.feature(sid).unwrap().hidden;
        assert!(hidden(&ps), "start: hidden");
        set_suppressed(&mut ps, &[id1], true);
        assert!(!hidden(&ps), "(a) consumer suppressed: shown");
        set_suppressed(&mut ps, &[id1], false);
        assert!(hidden(&ps), "(b) unsuppressed: hidden again");
        // (d) a second consumer keeps it hidden.
        let e2 = extrude(&ps);
        let id2 = e2.id;
        insert_feature(&mut ps, e2, 2);
        set_suppressed(&mut ps, &[id1], true);
        assert!(hidden(&ps), "(d1) one consumer left: hidden");
        set_suppressed(&mut ps, &[id2], true);
        assert!(!hidden(&ps), "(d2) none left: shown");
        set_suppressed(&mut ps, &[id1], false);
        assert!(hidden(&ps), "(d3) one back: hidden");
        // Live rollback-menus (11-21): the bar under the sketch shows it, the bar back at the end hides it.
        set_rollback(&mut ps, Some(1));
        assert!(!hidden(&ps), "(e1) consumers rolled back: shown");
        set_rollback(&mut ps, None);
        assert!(hidden(&ps), "(e2) rolled to the end: hidden");
        // Live fl-suppress-used-sketch s2, s7: the sketch itself suppressed shows (its consumers fail), unsuppressed hides.
        set_suppressed(&mut ps, &[sid], true);
        assert!(!hidden(&ps), "(f1) the sketch suppressed: shown");
        set_suppressed(&mut ps, &[sid], false);
        assert!(hidden(&ps), "(f2) unsuppressed: hidden");
        // Live fl-mistake-reorder-extrude-above-its-sketch s0: its consumers moved above it, it shows.
        reorder(&mut ps, &[id1, id2, sid], &[sid], false);
        assert!(!hidden(&ps), "(g1) consumers above it: shown");
        reorder(&mut ps, &[sid, id1, id2], &[sid], false);
        assert!(hidden(&ps), "(g2) back below: hidden");
        // (c) shown by hand: sticky.
        let t = VisibilityTargets { features: vec![sid], ..Default::default() };
        set_visibility(&mut ps, &t, false);
        set_suppressed(&mut ps, &[id1], true);
        set_suppressed(&mut ps, &[id1], false);
        assert!(!hidden(&ps), "(c3) the manual show stays");
        // Live2 hm1220-userflow1 s108: a new feature using it too leaves it shown.
        let e3 = extrude(&ps);
        insert_feature(&mut ps, e3, 3);
        assert!(!hidden(&ps), "(c4) shown by hand, a third consumer: still shown");
    }

    /// qa LOFT-SKETCH-HIDE: a loft hides both profiles' sketches; an
    /// Extrude committed without a region hides the sketch picked in a
    /// later edit.
    #[test]
    fn every_sketch_a_feature_uses_is_hidden() {
        let units = noshape_units::UnitPrefs::default();
        let mut ps = PartStudio::new();
        let (a, b) = (ps.new_feature("sketch", &units).unwrap(), ps.new_feature("sketch", &units).unwrap());
        let (sa, sb) = (a.id, b.id);
        ps.features.push(a);
        ps.features.push(b);
        let mut loft = ps.new_feature("loft", &units).unwrap();
        loft.params.set("profiles", ParamValue::Query(vec![Reference::Sketch(sb), Reference::Sketch(sa)]));
        insert_feature(&mut ps, loft, 2);
        assert!(ps.feature(sa).unwrap().hidden && ps.feature(sb).unwrap().hidden, "both profiles hidden");
        let mut ps = PartStudio::new();
        let sk = ps.new_feature("sketch", &units).unwrap();
        let sid = sk.id;
        ps.features.push(sk);
        let empty = ps.new_feature("extrude", &units).unwrap();
        insert_feature(&mut ps, empty.clone(), 1);
        assert!(!ps.feature(sid).unwrap().hidden);
        let mut picked = empty;
        picked.params.set("entities", ParamValue::Query(vec![Reference::Sketch(sid)]));
        edit_feature(&mut ps, 1, picked, &ConfigValues::default());
        assert!(ps.feature(sid).unwrap().hidden, "the sketch picked in the edit is hidden");
    }

    /// Live tg110-reedit-standard s13 (and every tg110 / tg65 take): a Frame Tag's Sketch profile stays shown after ✓
    /// and a re-edit.
    #[test]
    fn a_tags_sketch_stays_shown() {
        let units = noshape_units::UnitPrefs::default();
        let mut ps = PartStudio::new();
        let sk = ps.new_feature("sketch", &units).unwrap();
        let sid = sk.id;
        ps.features.push(sk);
        let mut tag = ps.new_feature("tag", &units).unwrap();
        tag.params.set("sketch", ParamValue::Query(vec![Reference::Sketch(sid)]));
        insert_feature(&mut ps, tag.clone(), 1);
        assert!(!ps.feature(sid).unwrap().hidden, "shown after ✓");
        edit_feature(&mut ps, 1, tag, &ConfigValues::default());
        assert!(!ps.feature(sid).unwrap().hidden, "shown after a re-edit");
    }

    /// Live b33-dim-boss-zero-width: the boss sketch's rectangle dimensioned to zero width leaves its Extrude's region
    /// missing and the sketch shows; given a width again, the region is back and the sketch hides.
    #[test]
    fn a_sketch_shows_while_its_extrudes_region_is_gone() {
        use glam::DVec2;
        let units = noshape_units::UnitPrefs::default();
        let rectangle = |w: f64| {
            let mut s = noshape_sketch::Sketch::new();
            let c = [DVec2::ZERO, DVec2::new(w, 0.0), DVec2::new(w, 0.005), DVec2::new(0.0, 0.005)];
            (0..4).for_each(|i| _ = s.add_line(c[i], c[(i + 1) % 4]));
            ParamValue::Sketch(std::sync::Arc::new(noshape_model::sketch_feature::SketchData { sketch: s, ..Default::default() }))
        };
        let mut ps = PartStudio::new();
        let mut sk = ps.new_feature("sketch", &units).unwrap();
        sk.params.set("sketch", rectangle(0.01));
        let sid = sk.id;
        let ParamValue::Sketch(data) = sk.params.0["sketch"].clone() else { unreachable!() };
        let regions = data.sketch.regions();
        assert_eq!(regions.len(), 1);
        ps.features.push(sk);
        let mut e = ps.new_feature("extrude", &units).unwrap();
        let key = noshape_model::regen::eval::encode_region_key(&regions[0].id);
        e.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
        insert_feature(&mut ps, e, 1);
        let hidden = |ps: &PartStudio| ps.feature(sid).unwrap().hidden;
        assert!(hidden(&ps), "consumed: hidden");
        let resized = |ps: &PartStudio, w: f64| {
            let mut f = ps.feature(sid).unwrap().clone();
            f.params.set("sketch", rectangle(w));
            f
        };
        let f = resized(&ps, 0.0);
        edit_feature(&mut ps, 0, f, &ConfigValues::default());
        assert!(!hidden(&ps), "zero width: the region is gone, the sketch shows");
        let f = resized(&ps, 0.02);
        edit_feature(&mut ps, 0, f, &ConfigValues::default());
        assert!(hidden(&ps), "a width again: the region is back, the sketch hides");
    }
}
