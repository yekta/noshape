//! Part Studio: an ordered feature list producing parts, surfaces, curves,
//! sketches, planes and mate connectors.

use crate::configuration::Configuration;
use crate::features::{self, FeatureType};
use crate::params::{ParamValue, ParamValues, fill_defaults};
use crate::reference::{BodyId, FeatureId, Reference, Source, TopoName};
use noshape_units::UnitPrefs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    pub id: FeatureId,
    /// Registry id, e.g. "extrude".
    pub type_id: String,
    pub name: String,
    #[serde(default)]
    pub suppressed: bool,
    pub params: ParamValues,
    #[serde(default)]
    pub folder: Option<u32>,
    /// User has edited the name (otherwise it follows the default naming).
    #[serde(default)]
    pub custom_name: bool,
    /// Hidden in the graphics area (sketches, planes, mate connectors;
    /// Onshape's Hide/Show on a feature). Display only: not part of the
    /// regeneration key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Dynamic suppression: the feature is suppressed while this boolean
    /// expression (e.g. `#depth < 0.5 in`) is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suppression_expr: Option<String>,
    /// Features made inside this one's dialog (Onshape's `subFeatures`: a mate connector made from a field's "Select
    /// mate connectors" button): evaluated just before it on its input, read by its queries as
    /// `Reference::MateConnector { feature: sub.id, .. }`, gone after it (not in the feature or parts lists).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_features: Vec<Feature>,
    /// The name it had before its first rename ([`Feature::rename`]); live's selection names a renamed feature's
    /// row and entities by it (ev1212-fl-rename-sketch-then-delete-it s11: "Sketch 3" for a sketch renamed "Profile").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
}

impl Feature {
    /// Renamed by the user: the default name it had is kept as [`Feature::first_name`].
    pub fn rename(&mut self, name: &str) {
        if self.first_name.is_none() && !self.name.is_empty() {
            self.first_name = Some(std::mem::take(&mut self.name));
        }
        self.name = name.to_string();
        self.custom_name = true;
    }

    /// Made with a name of its own: no rename, so live's selection names it by that one (sp490-split-sketch-a s13: "Cut
    /// lines").
    pub fn made_as(&mut self, name: &str) {
        self.name = name.to_string();
        self.custom_name = true;
    }

    /// The name live's selection gives it as an owner: the one it had before a rename.
    pub fn owner_name(&self) -> &str {
        self.first_name.as_deref().filter(|_| self.custom_name).unwrap_or(&self.name)
    }
}

/// A mate connector's origin as its feature stores it: Onshape's `originQuery`, `entityInferenceType` and
/// `secondaryOriginQuery` (live 1704: a circular edge's centre is the edge with CENTER; a point of a hovered face
/// is the face with the point's entity as the secondary, so its Z is the face normal).
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectorOrigin {
    pub entity: Reference,
    pub inference: &'static str,
    pub secondary: Option<Reference>,
}

impl ConnectorOrigin {
    /// An entity picked as it is (the inference left at its default).
    pub fn plain(entity: Reference) -> Self {
        Self { entity, inference: "PART_ORIGIN", secondary: None }
    }

    /// A hovered inference point: `point` an implicit connector, `align` the entity whose axis it takes (the face
    /// or edge hovered, when the point is on one of its edges or vertices).
    pub fn inferred(point: &Reference, align: Option<&Reference>) -> Self {
        use crate::reference::Inference as I;
        let Reference::Implicit { on, inference } = point else { return Self::plain(point.clone()) };
        let kind = match (inference, align.is_some()) {
            (I::Vertex | I::VertexEnd, _) => "POINT",
            (I::Midpoint, _) => "MID_POINT",
            (I::Center | I::CenterOutward | I::CenterRim, _) => "CENTER",
            (I::Centroid, true) => "LOOP_CENTER",
            (I::Centroid, false) => "CENTROID",
            (I::TopAxis, _) => "TOP_AXIS_POINT",
            (I::MidAxis, _) => "MID_AXIS_POINT",
            (I::BottomAxis, _) => "BOTTOM_AXIS_POINT",
            (I::Origin, _) => "PART_ORIGIN",
        };
        match align {
            // (A curved side's edge running its own way: the side is the entity.)
            Some(Reference::Implicit { on: side, .. }) => Self { entity: (**side).clone(), inference: kind, secondary: Some((**on).clone()) },
            Some(a) if *inference == I::VertexEnd => Self { entity: a.clone(), inference: kind, secondary: Some(point.clone()) },
            Some(a) => Self { entity: a.clone(), inference: kind, secondary: Some((**on).clone()) },
            // An edge's far end: the point itself tells it from the near one.
            None if *inference == I::VertexEnd => Self { entity: (**on).clone(), inference: kind, secondary: Some(point.clone()) },
            None => Self { entity: (**on).clone(), inference: kind, secondary: None },
        }
    }

    /// Sets a Mate connector's origin parameters.
    pub fn apply(&self, params: &mut ParamValues) {
        params.set("originQuery", ParamValue::Query(vec![self.entity.clone()]));
        params.set("entityInferenceType", ParamValue::Enum(self.inference.into()));
        params.set("secondaryOriginQuery", ParamValue::Query(self.secondary.iter().cloned().collect()));
    }

    /// Whether `params` already hold this origin.
    pub fn is_in(&self, params: &ParamValues) -> bool {
        params.query("originQuery") == std::slice::from_ref(&self.entity) && params.enum_("entityInferenceType") == self.inference && params.query("secondaryOriginQuery") == self.secondary.as_slice()
    }
}

impl Feature {
    /// Feature `id` is this one or one of its sub-features.
    pub fn owns(&self, id: FeatureId) -> bool {
        self.id == id || self.sub_features.iter().any(|s| s.id == id)
    }

    /// A mate connector made inside a feature (its field's "Select mate connectors" button), as Onshape makes it:
    /// no owner part, Move ticked, `isForSubFeature`; `origin` its origin (an inference point included).
    pub fn in_feature_connector(origin: &ConnectorOrigin, units: &UnitPrefs) -> Option<Feature> {
        let ty = features::get("mateConnector")?;
        let mut params = ParamValues::default();
        fill_defaults(&ty.params, &mut params, units);
        origin.apply(&mut params);
        for (k, v) in [("allowOwnerEntity", false), ("requireOwnerPart", false), ("isForSubFeature", true), ("transform", true)] {
            params.set(k, ParamValue::Bool(v));
        }
        Some(Feature {
            id: FeatureId::new_random(),
            type_id: ty.id.to_string(),
            name: "Mate connector".into(),
            suppressed: false,
            params,
            folder: None,
            custom_name: false,
            hidden: false,
            suppression_expr: None,
            sub_features: Vec::new(),
            first_name: None,
        })
    }

    /// An in-feature construction point (`cPoint`, Onshape's "Edge point" / "Mesh point" sub-features: a Plane's
    /// point made in its own dialog, live 2422), with the type's defaults.
    pub fn in_feature_point(units: &UnitPrefs) -> Option<Feature> {
        let ty = features::get("cPoint")?;
        let mut params = ParamValues::default();
        fill_defaults(&ty.params, &mut params, units);
        Some(Feature {
            id: FeatureId::new_random(),
            type_id: ty.id.to_string(),
            name: "Point".into(),
            suppressed: false,
            params,
            folder: None,
            custom_name: false,
            hidden: false,
            suppression_expr: None,
            sub_features: Vec::new(),
            first_name: None,
        })
    }

    /// The vertex a `cPoint` feature makes (its point body's one vertex).
    pub fn point_vertex(feature: FeatureId) -> Reference {
        Reference::Vertex(TopoName::Wire { feature, source: Source::Index(0x8_0000) })
    }

    /// Drops the in-feature mate connectors and points none of its selections names any more (a chip removed).
    pub fn drop_unused_sub_features(&mut self) {
        fn named(v: &ParamValue, id: FeatureId) -> bool {
            match v {
                ParamValue::Query(q) => q.iter().any(|r| matches!(r, Reference::MateConnector { feature, .. } if *feature == id) || *r == Feature::point_vertex(id)),
                ParamValue::Array(items) => items.iter().any(|it| it.0.values().any(|x| named(x, id))),
                _ => false,
            }
        }
        let params = &self.params;
        self.sub_features.retain(|s| params.0.values().any(|v| named(v, s.id)));
    }

    pub fn feature_type(&self) -> Option<&'static FeatureType> {
        features::get(&self.type_id)
    }
}

/// Which rules a studio was saved under: 1, an empty merge scope is an error
/// unless "Merge with all" is on; 2, a Rib with no Parts is an error (live
/// L22); 3, a Mate connector needs an owner (live L37); 4, a Hole needs a
/// Merge scope (live L56); 5, sheet metal runs by std, Onshape's own sheet
/// metal FeatureScript ([`PartStudio::legacy_sheet_metal`]); 6, fillets and
/// chamfers by noshape's own blends where they build them exactly
/// ([`PartStudio::legacy_blends`]); 7, the topology clean-ups of 11-03
/// ([`PartStudio::legacy_topology`]); 8, a planar face's frame as Onshape's evPlane gives it
/// ([`PartStudio::legacy_face_frames`]); 9, a sketch on a construction plane in std newSketch's frame
/// ([`PartStudio::legacy_plane_sketch_frames`]); 10, a sketch region's edges along their sketch curves
/// ([`PartStudio::legacy_edge_directions`]); 11, blends finished as live ([`PartStudio::legacy_blend_finish`]);
/// 12, a rounded hole's seams off the rims it trims ([`PartStudio::legacy_rim_seams`]); 13, noshape's full rounds,
/// ridges and rounds rolling over a narrow face ([`PartStudio::legacy_blend_pairs`]); 14, collinear sketch lines one
/// edge though a stub bounding no region ends at their joint ([`PartStudio::legacy_stub_joints`]); 15, a tilted planar
/// face's frame from its normal's largest component ([`PartStudio::legacy_tilted_face_frames`]); 16, a part pattern's
/// Add with a merge scope merges its seeds too ([`PartStudio::legacy_pattern_seeds`]); 17, a part pattern's Remove or
/// Intersect uses its seeds up too ([`PartStudio::legacy_remove_seeds`]); 18, a sketch on a face of a part a Transform
/// moved in the face's frame moved with it ([`PartStudio::legacy_moved_face_frames`]); 19, a revolved face's axis
/// connectors against the revolve's axis as drawn ([`PartStudio::legacy_revolve_axes`]); 20, a Subtract's tool faces left
/// in its targets named by the Boolean ([`PartStudio::legacy_cut_face_names`]); 21, a mate connector without an owner
/// refused; 22, a revolve's edges running as live's ([`PartStudio::legacy_revolve_edge_directions`]); 23, a face's
/// circular edges imprinted on a sketch keeping their pieces of its curves ([`PartStudio::legacy_imprint_arcs`]); 24, a
/// Fillet leaving its smooth picks among sharp ones out ([`PartStudio::legacy_smooth_picks`]); 25, an import's B-spline
/// faces within live's tolerance of an analytic surface made that surface ([`PartStudio::legacy_import_analytic`]); 26, a
/// loft along a path whose cut sections cross its single-edge profiles' seam built ([`PartStudio::legacy_loft_path_seams`]);
/// 0, older studios.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeRule(pub u8);

impl Default for ScopeRule {
    fn default() -> Self {
        ScopeRule(26)
    }
}

impl ScopeRule {
    fn legacy() -> Self {
        ScopeRule(0)
    }
}

/// Folders nest at most four deep (live2 11-14).
pub const MAX_FOLDER_DEPTH: usize = 4;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Folder {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub collapsed: bool,
    /// Enclosing folder (folders nest).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u32>,
    /// An empty folder's place: listed after this feature (None: first).
    /// Folders with features are placed by them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<FeatureId>,
}

/// Appearance of a part (linear RGBA).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Appearance {
    pub color: [f32; 4],
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartProperties {
    pub name: Option<String>,
    pub appearance: Option<Appearance>,
    pub material: Option<String>,
    pub part_number: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub hidden: bool,
    /// Density override, kg/m^3.
    pub density: Option<f64>,
    /// Revision (parts list properties).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Mass override, kg (Mass properties "Override").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mass_override: Option<f64>,
    /// Center of mass override, m in the Part Studio (Mass properties "Override"; live2 mass-override-1119).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub com_override: Option<[f64; 3]>,
    /// Mass moments of inertia override about the centre of mass, kg·m², column by column as live stores them (its
    /// Lxy, row 1 column 2, at index 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inertia_override: Option<[f64; 9]>,
    /// Tessellation quality (Appearance dialog).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tessellation: Option<TessQuality>,
    /// The other Properties fields (State, Vendor, Title 1…).
    #[serde(default, skip_serializing_if = "ItemMeta::is_empty")]
    pub meta: ItemMeta,
    /// What the pieces cut off this part show of it, where it was renamed or coloured after the cut.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<PieceLook>,
}

/// The name and appearance a part had when its pieces were there already: a piece without its own keeps them, whatever
/// the part gets later (live split-names-1227: one piece renamed or coloured changes alone).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PieceLook {
    /// The feature that cut the pieces off.
    pub cut: FeatureId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<Appearance>,
}

/// Onshape's release states (Properties › State; "In progress" by default).
pub const RELEASE_STATES: [&str; 6] = ["In progress", "Pending", "Released", "Obsolete", "Rejected", "Discarded"];

/// Metadata fields of Onshape's Properties dialog that parts and
/// assemblies share (besides name, description, part number, revision).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ItemMeta {
    /// Release state, `None` = "In progress".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_line: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title3: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_revision_managed: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exclude_from_bom: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_of_measure: Option<String>,
    /// Custom properties' values by property name (Company settings ›
    /// Custom properties defines them; drawing.md A15).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub custom: std::collections::BTreeMap<String, String>,
}

impl ItemMeta {
    pub fn is_empty(&self) -> bool {
        *self == ItemMeta::default()
    }

    /// The release state shown in the instance list ("In progress").
    pub fn state(&self) -> &str {
        self.state.as_deref().unwrap_or(RELEASE_STATES[0])
    }
}

/// Onshape's tessellation quality setting of a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TessQuality {
    Auto,
    Coarse,
    Medium,
    Fine,
    VeryFine,
}

impl TessQuality {
    pub const ALL: [TessQuality; 5] = [TessQuality::Auto, TessQuality::Coarse, TessQuality::Medium, TessQuality::Fine, TessQuality::VeryFine];
    /// Segments Onshape draws a full circle with: Coarse 30°, Medium 15°, Fine 5°, Very fine 1.2° (live 459: angle
    /// based, the same at Ø20, Ø200 and Ø2000; Auto = Fine; live mesh-1118: a Ø20 cylinder's rim fits 72 segments within
    /// 0.36 px at 808 px/mm, its side is 144 triangles).
    pub fn segments_per_circle(self) -> u32 {
        match self {
            TessQuality::Auto | TessQuality::Fine => 72,
            TessQuality::Coarse => 12,
            TessQuality::Medium => 24,
            TessQuality::VeryFine => 300,
        }
    }
    /// Onshape's display levels, coarsest first (webgl tessellation
    /// settings 0..3): a body is drawn at the coarsest one whose chordal
    /// error stays under a few pixels, up to its best ([`TessQuality::level`]).
    pub const LEVELS: [TessQuality; 4] = [TessQuality::Coarse, TessQuality::Medium, TessQuality::Fine, TessQuality::VeryFine];
    /// Index in [`TessQuality::LEVELS`] (Auto is Fine).
    pub fn level(self) -> usize {
        match self {
            TessQuality::Coarse => 0,
            TessQuality::Medium => 1,
            TessQuality::Auto | TessQuality::Fine => 2,
            TessQuality::VeryFine => 3,
        }
    }
    /// Multiplier of Auto's angular deflection (smaller = finer).
    pub fn factor(self) -> f64 {
        f64::from(TessQuality::Auto.segments_per_circle()) / f64::from(self.segments_per_circle())
    }
    pub fn label(self) -> &'static str {
        match self {
            TessQuality::Auto => "Auto",
            TessQuality::Coarse => "Coarse",
            TessQuality::Medium => "Medium",
            TessQuality::Fine => "Fine",
            TessQuality::VeryFine => "Very fine",
        }
    }
}

/// What a face appearance colors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AppearanceTarget {
    /// Selected faces.
    Faces(Vec<Reference>),
    /// The faces a feature created (or a sketch's curves).
    Feature(FeatureId),
}

/// A face, feature or sketch appearance (Appearance panel).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FaceAppearance {
    pub target: AppearanceTarget,
    /// Linear RGBA.
    pub color: [f32; 4],
    /// Its name in the Appearance panel once renamed (else "Face appearance N", live 2292).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Suppressed in the Appearance panel: the faces show their part's colour again (live 2292).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub suppressed: bool,
}

impl FaceAppearance {
    pub fn new(target: AppearanceTarget, color: [f32; 4]) -> Self {
        Self { target, color, name: None, suppressed: false }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartStudio {
    pub features: Vec<Feature>,
    /// The features in the order they were made, kept once the list's order says otherwise (one moved, or made at a
    /// rollback bar inside the list); those not in it were made later, in the list's order. Live numbers its parts so.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub made_order: Vec<FeatureId>,
    /// A copy of Onshape's standard content (the parity translator's of live's Standard Library studios): the part
    /// properties its features set (the content's setProperty) don't fill the BOM, as live's standard content rows
    /// show none (asm-config-assembly's hex nuts: Description empty).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub standard_content: bool,
    /// Saved after empty merge scopes became an error, as in Onshape (see
    /// [`ScopeRule`]); older studios are upgraded on load.
    #[serde(default = "ScopeRule::legacy")]
    pub scope_rule: ScopeRule,
    /// Sheet metal saved before std ran it (ScopeRule < 5): the studio's sheet
    /// metal features keep running natively, their references name the
    /// native features' faces.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_sheet_metal: bool,
    /// Saved with features before noshape's own blends (ScopeRule < 6): its
    /// fillets and chamfers stay OCCT's, so it regenerates as it did (later
    /// OCCT operations depend on a blend result's face order, and a part
    /// split later could take another body id: BLEND-RUST-DEFAULT-REGEN).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_blends: bool,
    /// Saved with features before the topology clean-ups of 11-03 (ScopeRule < 7: a sketch on a face imprinting it,
    /// an extrude's side one face along a line others lie over, a blend's analytic faces and corner spheres, fillets
    /// along split edges, split lines joined, seams moved off holes): it regenerates
    /// without them, so later features find their parts where they were (a Boolean's pieces come out in another
    /// order otherwise: qa MIRROR-PIECE-ORDER-CHANGE).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_topology: bool,
    /// Saved with features before planar faces took Onshape's frame (ScopeRule < 8: x from the normal alone, live
    /// 1897): its faces keep OCCT's plane x, so sketches on them and planes from them stay where they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_face_frames: bool,
    /// Saved with features before sketches on construction planes took std newSketch's frame (ScopeRule < 9: the
    /// world origin projected, axes as a face's, live cf-fill-pattern): their sketches keep the plane's own frame, so
    /// their geometry stays where it was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_plane_sketch_frames: bool,
    /// Saved with features before a sketch region's edges ran along their sketch curves (ScopeRule < 10: the
    /// region's loop direction; live's run as drawn, so a pattern along an extruded edge goes its way): its edges
    /// keep the loop's direction, so patterns along them stay where they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_edge_directions: bool,
    /// Saved with features before blends were finished as live's (ScopeRule < 11: approximated blend faces made
    /// analytic before a full round's two faces merge, their rebuilt edges re-parametrised, a fallback's blend
    /// finished too): its fillets keep the faces they had, so later features find them where they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_blend_finish: bool,
    /// Saved with features before a fillet moved a hole's seams off the rims it trims (ScopeRule < 12: a countersink's
    /// or a rounded rim's seam ended mid-way on the trimmed rim and split it, pipeflange-steven's, learning-center-
    /// michael's): its fillets keep those split edges, so later features find them where they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_rim_seams: bool,
    /// Saved with features before noshape's blends made two straight rounds or chamfers that use up the face between
    /// them, or one rolling over a narrower face (ScopeRule < 13: OCCT's full round, its history every face modified;
    /// its overlapping or rolling rounds' other history): its fillets and chamfers keep that history, so later features
    /// find what they found.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_blend_pairs: bool,
    /// Saved with features before collinear sketch lines meeting end to end were one edge where a stub that bounds no
    /// region ends at their joint (ScopeRule < 14: c2-sm-louver, c2-housing-draft): its regions keep the two edges,
    /// so later features find the faces they found.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_stub_joints: bool,
    /// Saved with features before a planar face's frame took its x from the normal's largest component (ScopeRule <
    /// 15, live 2256: a tilted face facing mostly ±Z had x = Z × n, horizontal): sketches on such faces and planes
    /// from them stay where they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_tilted_face_frames: bool,
    /// Saved with a part pattern or mirror before an Add with a merge scope merged its seeds too (ScopeRule < 16:
    /// asm-scissor-lift's Mirror 6, std subfeatureToolsTargets): the seeds stay parts of their own, as later features
    /// found them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_pattern_seeds: bool,
    /// Saved with a part pattern before a Remove or an Intersect used its seeds up too (ScopeRule < 17: dx's 1dc32b
    /// Circular pattern 6, std subfeatureToolsTargets): the seeds stay parts, as later features found them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_remove_seeds: bool,
    /// Saved with a Transform before a sketch on a moved part's face took the face's frame moved with the part
    /// (ScopeRule < 18: the frame from the face where it is now): sketches on such faces stay where they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_moved_face_frames: bool,
    /// Saved before a revolved face's axis connectors pointed against the revolve's axis as drawn (ScopeRule < 19:
    /// along it): mates on them keep their frames.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_revolve_axes: bool,
    /// Saved with a Boolean before a Subtract's tool faces left in its targets were named by the Boolean (ScopeRule < 20:
    /// by the tool's features, so the tool's face and feature appearances coloured them; live gives them the target's
    /// colour): they keep the tool's names, so later features find them as they did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_cut_face_names: bool,
    /// Saved with a Revolve before its edges ran as live's (ScopeRule < 22: the profile's copies and a solid's arcs as
    /// the kernel built them): edge parameters on them keep their places, and held Boundary surfaces their blend (live's
    /// goes astray on a side curve drawn off such an edge, c2-surf-workshop-pipe's).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_revolve_edge_directions: bool,
    /// Saved with features before a face's circular edges imprinted on a sketch kept their pieces of a sketch curve
    /// lying on them, one side face each (ScopeRule < 23: the sketch curve's, c2-impeller-loft's tube one outer
    /// face): later features find the faces they found.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_imprint_arcs: bool,
    /// Saved with a Fillet before it left its smooth picks among sharp ones out (ScopeRule < 24: rounded with them, and
    /// smooth picks alone tested again after a failed round): its fillets and later features build as they did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_smooth_picks: bool,
    /// Saved with an Import before its B-spline faces within live's tolerance of an analytic surface became that surface
    /// (ScopeRule < 25: only within 1e-7 m): its imports and later features build as they did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_import_analytic: bool,
    /// Saved with a Loft before a loft along a path whose cut sections cross its single-edge profiles' seam was built
    /// (ScopeRule < 26: refused, "sections don't match"): its lofts and later features build as they did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_loft_path_seams: bool,
    /// Rollback bar position: number of features evaluated (None = all).
    #[serde(default)]
    pub rollback: Option<usize>,
    #[serde(default)]
    pub folders: Vec<Folder>,
    #[serde(default)]
    pub configuration: Configuration,
    /// Variable Studio tables in this Part Studio's Variable table.
    #[serde(default)]
    pub variable_studios: crate::variables::VariableStudioRefs,
    /// Stored as a list of pairs: JSON map keys must be strings.
    #[serde(default, with = "body_map")]
    pub part_properties: BTreeMap<BodyId, PartProperties>,
    /// Configured properties tables, one per part (Configurations panel ›
    /// Configured properties).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub property_tables: Vec<crate::configured_properties::PropertyTable>,
    /// Inspection panel annotations (datums…); not features.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<crate::annotations::Annotation>,
    /// Inspection panel: the applied default tolerances ("ISO 2768-c").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_tolerances: Option<String>,
    #[serde(default)]
    pub next_folder_id: u32,
    /// Saved camera views (Shift+V).
    #[serde(default)]
    pub named_views: Vec<NamedView>,
    /// The Sheet metal table's Bends row order per sheet metal model (Move up
    /// / Move down, live "ui (10-24 b)": only the rows move, no feature, kept
    /// with the document), by a face of each bend; bends not listed follow
    /// in model order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bend_order: Vec<(FeatureId, Vec<Reference>)>,
    /// Face, feature and sketch appearances.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub appearances: Vec<FaceAppearance>,
    /// Hidden default geometry (Origin, Top, Front, Right planes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_defaults: Vec<Reference>,
    /// The Parts header menu's Show / Hide parts list properties for this
    /// studio, kept with the document (live keeps it after a reload); None:
    /// Preferences › Display parts list properties.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts_list_properties: Option<bool>,
    /// Sketches whose visibility follows their consumers (live "psb (10-25
    /// l)"): hidden while an unsuppressed feature uses them, until the user
    /// shows or hides them by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub auto_hidden: Vec<FeatureId>,
    /// The colour (counted from 0) each feature's first new part got when it was made: it keeps it whatever is added,
    /// changed or moved above it later (live hm0101-rowreapply and the six studios after it).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub part_colours: Vec<(FeatureId, usize)>,
    /// Renamed default geometry (Onshape: Rename on Origin / Top / Front / Right).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_names: Vec<(Reference, String)>,
    /// Plane display sizes from "Size to Part Studio": (plane, half width, half height).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plane_sizes: Vec<(Reference, f64, f64)>,
    /// Plane display rectangles moved off centre by dragging a corner (live
    /// "icons2 plane resize handles"): (plane, centre along its x, y).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plane_centers: Vec<(Reference, f64, f64)>,
    /// Assembly contexts (Edit in context snapshots, see
    /// [`crate::in_context`]) and the one shown (`None`: no context).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contexts: Vec<crate::in_context::AssemblyContext>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_context: Option<u32>,
}

/// A saved camera (renderer-independent).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NamedView {
    pub name: String,
    pub target: [f64; 3],
    /// Camera rotation quaternion (x, y, z, w).
    pub rotation: [f64; 4],
    pub distance: f64,
    pub perspective: bool,
    /// Section view planes (normal xyz, offset along it); empty = none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub section: Vec<[f64; 4]>,
}

impl PartStudio {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn index_of(&self, id: FeatureId) -> Option<usize> {
        self.features.iter().position(|f| f.id == id)
    }

    pub fn feature(&self, id: FeatureId) -> Option<&Feature> {
        self.features.iter().find(|f| f.id == id)
    }

    pub fn feature_mut(&mut self, id: FeatureId) -> Option<&mut Feature> {
        self.features.iter_mut().find(|f| f.id == id)
    }

    /// Upgrade feature parameters saved by older versions (run on load).
    pub fn upgrade_saved_params(&mut self) {
        for f in self.features.iter_mut().filter(|f| f.type_id == "cPlane") {
            crate::features::core::upgrade_plane_params(&mut f.params);
        }
        // Option ids and group ids renamed to std's (audit-part-studio,
        // 11-01): (feature type, parameter, old, new).
        const RENAMED_OPTIONS: &[(&str, &str, &str, &str)] = &[
            ("offsetCurveOnFace", "scope", "OFFSET_EXTEND", "OFFSET_AND_EXTEND"),
            ("offsetCurveOnFace", "scope", "OFFSET_EXTEND_SPLIT", "OFFSET_EXTEND_AND_SPLIT"),
            ("isoparametricCurve", "directionType", "U", "U_DIRECTION"),
            ("isoparametricCurve", "directionType", "V", "V_DIRECTION"),
            ("editCurve", "planeReference", "YZ", "YZPLANE"),
            ("editCurve", "planeReference", "XZ", "XZPLANE"),
            ("editCurve", "planeReference", "XY", "XYPLANE"),
            ("editCurve", "editPointMode", "UVN_POLYGON", "UVN_CONTROL_POLYGON"),
            ("routingCurve", "pointsEditType", "MULTIPLE", "MULTI"),
            ("routingCurve", "segmentEditType", "ADD_POINTS", "ADD"),
            ("routingCurve", "segmentEditType", "ORTHOGONAL_PATH", "ORTHOGONAL"),
            ("queryVariable", "edgeAdjacentEntityType", "EDGES_AND_FACES", "ALL"),
            ("queryVariable", "edgeAdjacentEntityType", "EDGES", "EDGE"),
            ("queryVariable", "edgeAdjacentEntityType", "FACES", "FACE"),
            ("queryVariable", "vertexAdjacentEntityType", "EDGES", "EDGE"),
            ("queryVariable", "vertexAdjacentEntityType", "VERTICES", "VERTEX"),
            ("queryVariable", "vertexAdjacentEntityType", "FACES", "FACE"),
            ("ruledSurface", "cornerType", "NONE", "NO_CORNER"),
        ];
        const RENAMED_PARAMS: &[(&str, &str, &str)] =
            &[
            ("sheetMetalFlange", "partialOverallGroup", "overallParametersGroup"),
            ("sheetMetalFlange", "partialEndGroup", "endConditionsGroup"),
            ("assignVariable", "axisMeasurements", "axisMeasurementsGroup"),
        ];
        for f in &mut self.features {
            for &(ty, param, old, new) in RENAMED_OPTIONS {
                if f.type_id == ty && matches!(f.params.get(param), Some(ParamValue::Enum(o)) if o == old) {
                    f.params.set(param, ParamValue::Enum(new.into()));
                }
            }
            // Query variable's additional-query fields in std's case.
            if f.type_id == "queryVariable"
                && let Some(ParamValue::Array(items)) = f.params.0.get_mut("additionalQueries")
            {
                for item in items.iter_mut() {
                    for (old, new) in [
                        ("addQSelectionType", "addQselectionType"),
                        ("addQSelectionQuery", "addQselectionQuery"),
                        ("addQCreatedByFeatures", "addQcreatedByFeatures"),
                        ("addQSeedBodies", "addQseedBodies"),
                        ("addQSeedFaces", "addQseedFaces"),
                        ("addQSeedEdges", "addQseedEdges"),
                    ] {
                        if let Some(v) = item.0.shift_remove(old) {
                            item.set(new, v);
                        }
                    }
                }
            }
            for &(ty, old, new) in RENAMED_PARAMS {
                if f.type_id == ty
                    && let Some(v) = f.params.0.shift_remove(old)
                {
                    f.params.set(new, v);
                }
            }
        }
        // Before Onshape's "No merge scope selected." rule an empty merge
        // scope merged with the parts the tool touched; "Merge with all"
        // gives those studios the same result.
        if self.scope_rule.0 < 1 {
            for f in &mut self.features {
                let adds = matches!(f.params.get("operationType"), Some(ParamValue::Enum(o)) if o == "ADD" || o == "REMOVE" || o == "INTERSECT");
                if adds && f.params.get("defaultScope").is_some() && !f.params.bool("defaultScope") && f.params.query("booleanScope").is_empty() {
                    f.params.set("defaultScope", ParamValue::Bool(true));
                }
            }
        }
        // Ribs without Parts used every part; they keep doing so.
        if self.scope_rule.0 < 2 {
            for f in self.features.iter_mut().filter(|f| f.type_id == "rib" && f.params.query("parts").is_empty()) {
                f.params.set("legacyAllParts", ParamValue::Bool(true));
            }
        }
        // Mate connectors without an owner worked before.
        if self.scope_rule.0 < 21 {
            for f in self.features.iter_mut().filter(|f| f.type_id == "mateConnector" && f.params.query("ownerPart").is_empty()) {
                f.params.set("legacyNoOwner", ParamValue::Bool(true));
            }
        }
        // Holes without a Merge scope cut every part they reached.
        if self.scope_rule.0 < 4 {
            for f in self.features.iter_mut().filter(|f| f.type_id == "hole" && f.params.query("scope").is_empty()) {
                f.params.set("legacyAllParts", ParamValue::Bool(true));
            }
        }
        // Sheet metal made by the native features stays native.
        if self.scope_rule.0 < 5 && self.features.iter().any(|f| f.type_id.starts_with("sheetMetal")) {
            self.legacy_sheet_metal = true;
        }
        // Blends made by OCCT stay OCCT's (any feature: custom ones may blend too).
        if self.scope_rule.0 < 6 && !self.features.is_empty() {
            self.legacy_blends = true;
        }
        // And without the topology clean-ups made since.
        if self.scope_rule.0 < 7 && !self.features.is_empty() {
            self.legacy_topology = true;
        }
        // And with OCCT's frames on planar faces.
        if self.scope_rule.0 < 8 && !self.features.is_empty() {
            self.legacy_face_frames = true;
        }
        // And with the planes' own frames for sketches on them.
        if self.scope_rule.0 < 9 && !self.features.is_empty() {
            self.legacy_plane_sketch_frames = true;
        }
        // And with the region loops' edge directions.
        if self.scope_rule.0 < 10 && !self.features.is_empty() {
            self.legacy_edge_directions = true;
        }
        // And with blends finished as before.
        if self.scope_rule.0 < 11 && !self.features.is_empty() {
            self.legacy_blend_finish = true;
        }
        // And with the rims' seams where the blend left them.
        if self.scope_rule.0 < 12 && !self.features.is_empty() {
            self.legacy_rim_seams = true;
        }
        // And with a full round's or a ridge's two blends OCCT's.
        if self.scope_rule.0 < 13 && !self.features.is_empty() {
            self.legacy_blend_pairs = true;
        }
        // And with a stub at a joint of collinear lines keeping them apart.
        if self.scope_rule.0 < 14 && !self.features.is_empty() {
            self.legacy_stub_joints = true;
        }
        // And with x = Z × n on tilted planar faces.
        if self.scope_rule.0 < 15 && !self.features.is_empty() {
            self.legacy_tilted_face_frames = true;
        }
        if self.scope_rule.0 < 16 && self.features.iter().any(|f| matches!(f.type_id.as_str(), "linearPattern" | "circularPattern" | "curvePattern" | "mirror")) {
            self.legacy_pattern_seeds = true;
        }
        if self.scope_rule.0 < 17 && self.features.iter().any(|f| matches!(f.type_id.as_str(), "linearPattern" | "circularPattern" | "curvePattern")) {
            self.legacy_remove_seeds = true;
        }
        if self.scope_rule.0 < 18 && self.features.iter().any(|f| f.type_id == "transform") {
            self.legacy_moved_face_frames = true;
        }
        if self.scope_rule.0 < 19 && !self.features.is_empty() {
            self.legacy_revolve_axes = true;
        }
        if self.scope_rule.0 < 20 && self.features.iter().any(|f| f.type_id == "booleanBodies") {
            self.legacy_cut_face_names = true;
        }
        if self.scope_rule.0 < 22 && self.features.iter().any(|f| f.type_id == "revolve") {
            self.legacy_revolve_edge_directions = true;
        }
        if self.scope_rule.0 < 23 && !self.features.is_empty() {
            self.legacy_imprint_arcs = true;
        }
        if self.scope_rule.0 < 24 && self.features.iter().any(|f| f.type_id == "fillet") {
            self.legacy_smooth_picks = true;
        }
        if self.scope_rule.0 < 25 && self.features.iter().any(|f| f.type_id == "importForeign") {
            self.legacy_import_analytic = true;
        }
        if self.scope_rule.0 < 26 && self.features.iter().any(|f| f.type_id == "loft") {
            self.legacy_loft_path_seams = true;
        }
        self.scope_rule = ScopeRule::default();
    }

    /// Effective number of evaluated features (rollback bar position).
    pub fn rollback_index(&self) -> usize {
        self.rollback.unwrap_or(self.features.len()).min(self.features.len())
    }

    /// The sketch right above a rollback bar moved up from the end (live draws it even when hidden).
    pub fn rolled_to_sketch(&self) -> Option<FeatureId> {
        let r = self.rollback.filter(|r| *r > 0 && *r < self.features.len())?;
        self.features.get(r - 1).filter(|f| f.type_id == "sketch").map(|f| f.id)
    }

    /// Default name for a new feature of `ty`: "Extrude 1", "Extrude 2"...
    /// (in the UI language, [`crate::default_names`]).
    pub fn next_name(&self, ty: &FeatureType) -> String {
        let base = crate::default_names::base(ty.name);
        let mut n = 1;
        loop {
            let name = format!("{base} {n}");
            if !self.features.iter().any(|f| f.name == name) {
                return name;
            }
            n += 1;
        }
    }

    /// Before `part` gets another name or appearance: the pieces cut off it (`pieces`: each with the part it is of,
    /// `StudioDisplay::pieces`) keep what they show of it.
    pub fn keep_pieces_look(&mut self, part: &BodyId, pieces: &[(BodyId, BodyId)]) {
        for (piece, _) in pieces.iter().filter(|(_, of)| of == part) {
            let p = self.part_properties.entry(part.clone()).or_default();
            if !p.pieces.iter().any(|l| l.cut == piece.feature) {
                p.pieces.push(PieceLook { cut: piece.feature, name: p.name.clone(), appearance: p.appearance });
            }
        }
    }

    /// The name and appearance a piece that `cut` made takes from the part it is of.
    pub fn piece_look(&self, part: &BodyId, cut: FeatureId) -> (Option<&String>, Option<Appearance>) {
        let Some(p) = self.part_properties.get(part) else { return (None, None) };
        match p.pieces.iter().find(|l| l.cut == cut) {
            Some(l) => (l.name.as_ref(), l.appearance),
            None => (p.name.as_ref(), p.appearance),
        }
    }

    /// Create a feature with default parameters (not inserted). Its id is the one [`set_next_feature_id`] gave, once,
    /// when no feature here has it; else random.
    pub fn new_feature(&self, type_id: &str, units: &UnitPrefs) -> Option<Feature> {
        let ty = features::get(type_id)?;
        let mut params = ParamValues::default();
        fill_defaults(&ty.params, &mut params, units);
        if type_id == "hole" {
            features::hole_tables::init_new_hole(&mut params);
        }
        let id = NEXT_FEATURE_ID.take().filter(|id| !self.features.iter().any(|f| f.id == *id));
        Some(Feature {
            id: id.unwrap_or_else(FeatureId::new_random),
            type_id: type_id.to_string(),
            name: self.next_name(ty),
            suppressed: false,
            params,
            folder: None,
            custom_name: false,
            hidden: false,
            suppression_expr: None,
            sub_features: Vec::new(),
            first_name: None,
        })
    }

    /// Insert at the rollback bar (Onshape inserts new features there) and
    /// advance the bar past it.
    pub fn insert_at_rollback(&mut self, f: Feature) -> usize {
        let at = self.rollback_index();
        if at < self.features.len() {
            self.keep_made_order();
        }
        self.features.insert(at, f);
        if self.rollback.is_some() {
            self.rollback = Some(at + 1);
        }
        if self.rollback == Some(self.features.len()) {
            self.rollback = None;
        }
        at
    }

    pub fn remove(&mut self, id: FeatureId) -> Option<Feature> {
        let i = self.index_of(id)?;
        if let Some(r) = self.rollback
            && i < r
        {
            self.rollback = Some(r - 1);
        }
        let f = self.features.remove(i);
        self.tidy_made_order();
        Some(f)
    }

    /// Stores the colours of features that have none yet; whether any was new.
    pub fn keep_part_colours(&mut self, made: &[(FeatureId, usize)]) -> bool {
        let new: Vec<(FeatureId, usize)> = made.iter().filter(|(id, _)| self.part_colour(*id).is_none() && self.index_of(*id).is_some()).copied().collect();
        self.part_colours.extend(&new);
        !new.is_empty()
    }

    pub fn part_colour(&self, id: FeatureId) -> Option<usize> {
        self.part_colours.iter().find(|c| c.0 == id).map(|c| c.1)
    }

    /// To call before the list's order changes or a feature goes in before others: from then on `made_order` holds
    /// every feature there is now.
    pub fn keep_made_order(&mut self) {
        let new: Vec<FeatureId> = self.features.iter().map(|f| f.id).filter(|id| !self.made_order.contains(id)).collect();
        self.made_order.extend(new);
    }

    /// Drops `made_order` once the list says the same again.
    pub fn tidy_made_order(&mut self) {
        if self.made_order.is_empty() {
            return;
        }
        let ranks: Vec<usize> = self.features.iter().map(|f| self.made_rank(f.id)).collect();
        if ranks.is_sorted() {
            self.made_order.clear();
        }
    }

    /// Where a feature comes in the order they were made.
    pub fn made_rank(&self, id: FeatureId) -> usize {
        let later = || self.made_order.len() + self.index_of(id).unwrap_or(self.features.len());
        self.made_order.iter().position(|m| *m == id).unwrap_or_else(later)
    }

    /// Move a feature to a new index; returns false if invalid.
    pub fn reorder(&mut self, id: FeatureId, to: usize) -> bool {
        let Some(from) = self.index_of(id) else { return false };
        let to = to.min(self.features.len() - 1);
        self.keep_made_order();
        let mut f = self.features.remove(from);
        // Joining the folder of the feature it is dropped onto keeps folders contiguous.
        f.folder = self.features.get(to).and_then(|n| n.folder);
        self.features.insert(to, f);
        self.tidy_made_order();
        true
    }

    /// Paste copies of `features` at `at`. Copies get new ids and names;
    /// references between copied features are remapped to the copies, while
    /// references to other geometry stay (Onshape copy/paste behavior).
    /// Returns the new ids.
    pub fn paste_features(&mut self, features: &[Feature], at: usize) -> Vec<FeatureId> {
        let map: std::collections::HashMap<u64, u64> = features.iter().map(|f| (f.id.0, FeatureId::new_random().0)).collect();
        let at = at.min(self.features.len());
        if at < self.features.len() {
            self.keep_made_order();
        }
        let mut out = Vec::new();
        for f in features {
            let mut v = match serde_json::to_value(f) {
                Ok(v) => v,
                Err(_) => continue,
            };
            remap_ids(&mut v, &map);
            let Ok(mut copy) = serde_json::from_value::<Feature>(v) else { continue };
            copy.folder = None;
            if copy.type_id == "cPlane" {
                crate::features::core::upgrade_plane_params(&mut copy.params);
            }
            if let Some(ty) = copy.feature_type()
                && !copy.custom_name
            {
                copy.name = self.next_name(ty);
            } else {
                copy.name = format!("{} (copy)", f.name);
            }
            out.push(copy.id);
            self.features.insert(at + out.len() - 1, copy);
        }
        if let Some(r) = self.rollback
            && at <= r
        {
            self.rollback = Some(r + out.len());
        }
        if self.rollback == Some(self.features.len()) {
            self.rollback = None;
        }
        out
    }

    /// The folder a new folder of `ids` nests in: theirs, when they all share one.
    pub fn new_folder_parent(&self, ids: &[FeatureId]) -> Option<u32> {
        let first_folder = ids.first().and_then(|i| self.feature(*i)).and_then(|f| f.folder);
        first_folder.filter(|p| ids.iter().all(|i| self.feature(*i).is_some_and(|f| f.folder == Some(*p))))
    }

    /// Whether a new folder of `ids` stays within Onshape's nesting limit (live2 11-14: with a feature of a fourth
    /// level folder selected, New folder is greyed).
    pub fn new_folder_fits(&self, ids: &[FeatureId]) -> bool {
        self.folder_chain(self.new_folder_parent(ids)).len() < MAX_FOLDER_DEPTH
    }

    /// Levels a folder spans: 1, plus its deepest nested folder's.
    pub fn folder_height(&self, folder: u32) -> usize {
        1 + self.folders.iter().filter(|f| f.parent == Some(folder) && f.id != folder).map(|f| self.folder_height(f.id)).max().unwrap_or(0)
    }

    /// Whether `folder` can move into `parent` (None: the top level): not into itself or a folder inside it, and
    /// within Onshape's nesting limit (live2 11-14: a drop deeper than four does nothing).
    pub fn folder_fits_in(&self, folder: u32, parent: Option<u32>) -> bool {
        let chain = self.folder_chain(parent);
        !chain.contains(&folder) && chain.len() + self.folder_height(folder) <= MAX_FOLDER_DEPTH
    }

    /// Put features into a new folder; returns its id.
    pub fn new_folder(&mut self, ids: &[FeatureId], name: Option<String>) -> u32 {
        self.next_folder_id = self.next_folder_id.max(self.folders.iter().map(|f| f.id + 1).max().unwrap_or(0));
        let id = self.next_folder_id;
        self.next_folder_id += 1;
        let name = name.unwrap_or_else(|| {
            let mut n = 1;
            while self.folders.iter().any(|f| f.name == format!("Folder {n}")) {
                n += 1;
            }
            format!("Folder {n}")
        });
        // A folder made from features of one folder nests inside it.
        let parent = self.new_folder_parent(ids);
        // Live (part-studio/587–590, feel/featurelist-gaps emptyFolder): a new folder is collapsed, an empty one too;
        // an empty one sits at the rollback bar.
        let after = if ids.is_empty() { self.rollback_index().checked_sub(1).and_then(|i| self.features.get(i)).map(|f| f.id) } else { None };
        self.folders.push(Folder { id, name, collapsed: true, parent, after });
        // Live (ui 10-25 b (1)): the folder takes every feature from the
        // first to the last selected one, in place (the ones in between
        // too); folders inside that run move in whole.
        let idx: Vec<usize> = ids.iter().filter_map(|i| self.index_of(*i)).collect();
        if let (Some(&lo), Some(&hi)) = (idx.iter().min(), idx.iter().max()) {
            let mut sub: Vec<u32> = Vec::new();
            for i in lo..=hi {
                let folder = self.features[i].folder;
                if folder == parent {
                    self.features[i].folder = Some(id);
                    continue;
                }
                // The feature's folder one level under the new one's parent.
                let chain = self.folder_chain(folder);
                let below = match parent {
                    None => chain.first().copied(),
                    Some(p) => chain.iter().position(|c| *c == p).and_then(|k| chain.get(k + 1)).copied(),
                };
                if let Some(c) = below.filter(|c| *c != id && !sub.contains(c)) {
                    sub.push(c);
                }
            }
            for fd in self.folders.iter_mut().filter(|fd| sub.contains(&fd.id)) {
                fd.parent = Some(id);
            }
        }
        id
    }

    /// Add selection to folder… on a folder alone: a new folder around it,
    /// in its place (its parent's child); returns the new folder's id.
    pub fn wrap_folder(&mut self, folder: u32, name: String) -> Option<u32> {
        let inner = self.folder(folder)?;
        let (parent, after) = (inner.parent, inner.after);
        self.next_folder_id = self.next_folder_id.max(self.folders.iter().map(|f| f.id + 1).max().unwrap_or(0));
        let id = self.next_folder_id;
        self.next_folder_id += 1;
        self.folders.push(Folder { id, name, collapsed: true, parent, after });
        if let Some(f) = self.folder_mut(folder) {
            f.parent = Some(id);
        }
        Some(id)
    }

    /// A folder's Dynamic suppression ▸ Add expression… / Remove expression:
    /// Onshape keeps no expression on the folder; each feature in it gets
    /// it (live ui 10-25 c: REST has no folder node, the children carry
    /// `#s == 0`, and keep it when the folder is unpacked).
    pub fn set_folder_suppression_expr(&mut self, folder: u32, expr: Option<String>) {
        let expr = expr.filter(|e| !e.trim().is_empty());
        for id in self.folder_features(folder) {
            if let Some(f) = self.feature_mut(id) {
                f.suppression_expr = expr.clone();
            }
        }
    }

    /// Every feature inside a folder, nested folders included, in order.
    pub fn folder_features(&self, folder: u32) -> Vec<FeatureId> {
        self.features.iter().filter(|f| self.folder_chain(f.folder).contains(&folder)).map(|f| f.id).collect()
    }

    /// Delete a folder with everything in it (features and nested folders).
    pub fn delete_folder_tree(&mut self, folder: u32) {
        for id in self.folder_features(folder) {
            self.remove(id);
        }
        let gone: Vec<u32> = self.folders.iter().map(|f| f.id).filter(|f| self.folder_chain(Some(*f)).contains(&folder)).collect();
        self.folders.retain(|f| !gone.contains(&f.id));
    }

    /// Rows directly in a folder, features and folders (the "(n)" after its name in the list; live ev1212-fl-folder-second-
    /// folder-undo-redo s25: two features and a folder are 3).
    pub fn folder_count(&self, folder: u32) -> usize {
        self.features.iter().filter(|f| f.folder == Some(folder)).count() + self.folders.iter().filter(|f| f.parent == Some(folder)).count()
    }

    /// Empty folders listed after feature `after` (None: before the first).
    pub fn empty_folders_after(&self, after: Option<FeatureId>) -> Vec<&Folder> {
        self.folders.iter().filter(|fd| fd.after == after && self.folder_count(fd.id) == 0).collect()
    }

    /// Remove a folder (its features stay in place). A suppressed folder (every feature in it suppressed) takes its
    /// suppression with it: unpacked, its features are unsuppressed (live2 ev1212-fl-folder-suppress-then-unpack-undo-redo
    /// s25: Extrude 2 back, 2 parts).
    pub fn dissolve_folder(&mut self, folder: u32) {
        let inside = self.folder_features(folder);
        if !inside.is_empty() && self.features.iter().filter(|f| inside.contains(&f.id)).all(|f| f.suppressed) {
            for f in self.features.iter_mut().filter(|f| inside.contains(&f.id)) {
                f.suppressed = false;
            }
        }
        // Contents (features and sub-folders) move up to the parent folder.
        let parent = self.folder(folder).and_then(|f| f.parent);
        self.folders.retain(|f| f.id != folder);
        for fd in &mut self.folders {
            if fd.parent == Some(folder) {
                fd.parent = parent;
            }
        }
        for f in &mut self.features {
            if f.folder == Some(folder) {
                f.folder = parent;
            }
        }
    }

    /// Folder chain of a folder id, outermost first.
    pub fn folder_chain(&self, id: Option<u32>) -> Vec<u32> {
        let mut out = Vec::new();
        let mut cur = id;
        while let Some(c) = cur {
            if out.contains(&c) {
                break;
            }
            out.push(c);
            cur = self.folder(c).and_then(|f| f.parent);
        }
        out.reverse();
        out
    }

    pub fn folder(&self, id: u32) -> Option<&Folder> {
        self.folders.iter().find(|f| f.id == id)
    }

    pub fn folder_mut(&mut self, id: u32) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|f| f.id == id)
    }
}

/// Replace feature ids (serialized as integers) found anywhere in `v`.
fn remap_ids(v: &mut serde_json::Value, map: &std::collections::HashMap<u64, u64>) {
    match v {
        serde_json::Value::Number(n) => {
            if let Some(new) = n.as_u64().and_then(|u| map.get(&u)) {
                *n = (*new).into();
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| remap_ids(x, map)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|x| remap_ids(x, map)),
        _ => {}
    }
}

/// Serde adapter for maps keyed by [`BodyId`] (serialized as `[[id, value], ...]`).
mod body_map {
    use super::{BTreeMap, BodyId};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<V: Serialize, S: Serializer>(m: &BTreeMap<BodyId, V>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(m.iter())
    }

    pub fn deserialize<'de, V: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<BodyId, V>, D::Error> {
        Ok(Vec::<(BodyId, V)>::deserialize(d)?.into_iter().collect())
    }
}

thread_local! {
    static NEXT_FEATURE_ID: std::cell::Cell<Option<FeatureId>> = const { std::cell::Cell::new(None) };
}

/// The id the next [`PartStudio::new_feature`] on this thread gives (an Onshape document's translation keeps its ids'
/// order, [`FeatureId::from_onshape`]).
pub fn set_next_feature_id(id: Option<FeatureId>) {
    NEXT_FEATURE_ID.set(id);
}

#[cfg(test)]
mod folder_tests {
    use super::*;

    /// The translation's id hint names the next new feature only, and never twice in one studio.
    #[test]
    fn new_feature_takes_the_hinted_id_once() {
        let units = UnitPrefs::default();
        let mut ps = PartStudio::default();
        let id = FeatureId::from_onshape("FHP0Uq1hK6P9xVf_0");
        set_next_feature_id(Some(id));
        let f = ps.new_feature("assignVariable", &units).expect("a feature");
        assert_eq!(f.id, id);
        ps.insert_at_rollback(f);
        assert_ne!(ps.new_feature("assignVariable", &units).expect("a feature").id, id);
        set_next_feature_id(Some(id));
        assert_ne!(ps.new_feature("assignVariable", &units).expect("a feature").id, id);
    }

    /// Live2 ev1212-fl-folder-suppress-then-unpack-undo-redo s25: a suppressed folder unpacked leaves its features
    /// unsuppressed; a folder with one feature still on keeps the suppressed one as it is.
    #[test]
    fn unpacking_a_suppressed_folder_unsuppresses_its_features() {
        let units = UnitPrefs::default();
        let mut ps = PartStudio::default();
        let ids: Vec<FeatureId> = (0..2)
            .map(|_| {
                let f = ps.new_feature("assignVariable", &units).expect("a feature");
                let id = f.id;
                ps.insert_at_rollback(f);
                id
            })
            .collect();
        let suppress = |ps: &mut PartStudio, which: &[FeatureId]| {
            for f in ps.features.iter_mut() {
                f.suppressed = which.contains(&f.id);
            }
        };
        let off = |ps: &PartStudio| ps.features.iter().filter(|f| f.suppressed).map(|f| f.id).collect::<Vec<_>>();
        let folder = ps.new_folder(&ids, Some("F1".into()));
        suppress(&mut ps, &ids);
        ps.dissolve_folder(folder);
        assert_eq!(off(&ps), Vec::<FeatureId>::new(), "the suppressed folder unpacked");
        let folder = ps.new_folder(&ids, Some("F2".into()));
        suppress(&mut ps, &ids[..1]);
        ps.dissolve_folder(folder);
        assert_eq!(off(&ps), ids[..1].to_vec(), "only part of it suppressed");
    }

    /// Features made at a rollback bar inside the list, or moved in it, keep their place in the order they were made;
    /// a list back in that order keeps nothing extra.
    #[test]
    fn the_order_features_were_made_in_outlives_the_lists() {
        let units = UnitPrefs::default();
        let mut ps = PartStudio::default();
        let add = |ps: &mut PartStudio| {
            let f = ps.new_feature("assignVariable", &units).expect("a feature");
            let id = f.id;
            ps.insert_at_rollback(f);
            id
        };
        let made = |ps: &PartStudio| {
            let mut ids: Vec<FeatureId> = ps.features.iter().map(|f| f.id).collect();
            ids.sort_by_key(|id| ps.made_rank(*id));
            ids
        };
        let (a, b) = (add(&mut ps), add(&mut ps));
        assert!(ps.made_order.is_empty(), "nothing kept while the list says it");
        ps.rollback = Some(1);
        let c = add(&mut ps);
        ps.rollback = None;
        let d = add(&mut ps);
        assert_eq!(ps.features.iter().map(|f| f.id).collect::<Vec<_>>(), [a, c, b, d]);
        assert_eq!(made(&ps), [a, b, c, d]);
        assert!(ps.reorder(d, 0));
        assert_eq!(made(&ps), [a, b, c, d], "one moved to the top");
        assert!(ps.reorder(d, 3));
        ps.remove(c);
        assert!(ps.made_order.is_empty(), "{:?}", ps.made_order);
    }
}
