//! Import schemas: Derived (`importDerived`), Derived mirror (internal) and
//! the Import feature created for translated CAD files (`importForeign`)
//! (03c PSM-25, 03a PS-32, 06-08 IO-04).
//!
//! Cross-element references (PartStudioData, CADImportData) have no
//! dedicated parameter kind yet; they are stored as text references.

use super::common::*;
use super::curve::LENGTH_UNIT_NAMES;
use super::{Category, FeatureType};
use crate::document::TabId;
use crate::params::{Hints, NumSpec, ParamSpec, ParamValue, ParamValues, QueryFilter};

pub fn register(out: &mut Vec<FeatureType>) {
    out.push(derived());
    out.push(derived_mirror());
    out.push(import_foreign());
}

pub fn derived() -> FeatureType {
    let new_ui = |v: &crate::params::ParamValues| v.bool("newUI");
    let p = vec![
        hidden(ParamSpec::bool("newUI", "New UI", true)),
        ParamSpec::text("partStudio", "Part Studio", "").visible(new_ui),
        ParamSpec::bool("preserveActiveSheetMetal", "Preserve active sheet metal models", false).visible(new_ui),
        // Live (qa5 DER1, part-studio/400): Locations is full width (no
        // mate connector button); Placement keeps its label.
        ParamSpec::query("location", "Locations", QueryFilter::MATE_CONNECTOR | QueryFilter::POINT_LIKE).hints(Hints::NO_MATE_CONNECTOR_BUTTON).describe("Select or create mate connectors in this Part Studio to position derived instances").visible(new_ui),
        ParamSpec::enum_("placement", "Placement", &[("AT_ORIGIN", "Base origin"), ("AT_MATE_CONNECTOR", "Base mate connector")]).hints(Hints::SHOW_LABEL).visible(new_ui),
        hidden(ParamSpec::num("mateConnectorIndex", "Mate connector index", NumSpec::integer(0, 0, 100_000))),
        // Name of the source Part Studio's mate connector aligned with the locations.
        ParamSpec::text("mateConnectorId", "Base mate connector", "").visible(move |v| new_ui(v) && v.is("placement", "AT_MATE_CONNECTOR")),
        hidden(ParamSpec::num("mateConnectorIndexInFeature", "Mate connector index in feature", NumSpec::integer(0, 0, 100_000))),
        ParamSpec::bool("includeMateConnectors", "Include mate connectors", true).visible(new_ui),
        ParamSpec::bool("includeProperties", "Include properties", true).hints(Hints::REMEMBER_PREVIOUS_VALUE).visible(new_ui),
        hidden(ParamSpec::query("parts", "Parts to import", QueryFilter::BODY)),
    ];
    FeatureType::new("importDerived", "Derived", Category::Import, p)
        .icon("derived")
        .describe("Insert parts, sketches or a whole Part Studio from another Part Studio")
}

/// Features bringing another Part Studio's parts (they depend on its state):
/// Derived and the assembly Mirror's "Derived mirror".
pub fn is_derived(type_id: &str) -> bool {
    type_id == "importDerived" || type_id == "derivedMirror"
}

/// The other Part Studio a feature takes from (its result depends on that studio's): a Derived's source, a Frame's
/// profile sketch of another studio.
pub fn source_studio(f: &crate::partstudio::Feature) -> Option<String> {
    source_studio_of(&f.type_id, &f.params)
}

/// [`source_studio`] of a feature type with these (possibly configured) parameters.
pub fn source_studio_of(type_id: &str, params: &ParamValues) -> Option<String> {
    if is_derived(type_id) {
        return Some(params.text("partStudio").trim().to_string()).filter(|t| !t.is_empty());
    }
    if type_id == "frame" {
        return super::frames::studio_sketch(params.text("profileSketch")).map(|(tab, _, _)| tab.to_string());
    }
    None
}

/// Internal feature used by Assembly mirror.
pub fn derived_mirror() -> FeatureType {
    let p = vec![ParamSpec::text("partStudio", "Part Studio", "").hints(Hints::READ_ONLY | Hints::UNCONFIGURABLE)];
    FeatureType::new("derivedMirror", "Derived mirror", Category::Import, p).hidden().describe("Mirrored copy of parts from another Part Studio")
}

/// Created when a CAD file is imported; not a toolbar tool.
pub fn import_foreign() -> FeatureType {
    let p = vec![
        hidden(ParamSpec::bool("dependsOnBlob", "Depends on blob", false)),
        hidden(ParamSpec::text("blobData", "Blob data", "")),
        // The file's parts (JSON list of [`ImportPartInfo`], one per child of
        // the compound in `blobData`): names and appearances.
        hidden(ParamSpec::text("partInfo", "Part info", "")),
        hidden(ParamSpec::text("foreignId", "Foreign id", "")),
        ParamSpec::bool("importAppearances", "Import appearances", true),
        hidden(ParamSpec::bool("specifyMaterialData", "Specify material data", false)),
        ParamSpec::bool("importMaterialDensity", "Import material density", false).visible(|v| v.bool("specifyMaterialData")),
        ParamSpec::bool("yAxisIsUp", "Source is 'Y Axis Up'", false),
        ParamSpec::bool("allowFaultyParts", "Allow faulty parts", false),
        hidden(ParamSpec::bool("specifyUnits", "Specify units", false)),
        ParamSpec::enum_("unit", "Unit", LENGTH_UNIT_NAMES).default_enum("Meter").visible(|v| v.bool("specifyUnits")),
        hidden(ParamSpec::enum_("originalUnit", "Original unit", LENGTH_UNIT_NAMES).default_enum("Meter")),
        hidden(ParamSpec::bool("flatten", "Flatten assembly", false)),
        hidden(ParamSpec::num("maxAssembliesToCreate", "Maximum number of assemblies created", NumSpec::integer(10, 0, 100_000))),
        hidden(ParamSpec::bool("isInContext", "Is in context", false)),
        ParamSpec::bool("createComposite", "Create composite", false),
        // Import modal › "Join adjacent surfaces": sew surfaces sharing edges.
        hidden(ParamSpec::bool("joinAdjacentSurfaces", "Join adjacent surfaces", false)),
        hidden(ParamSpec::text("compositeName", "Composite name", "")),
        hidden(ParamSpec::bool("fixSingleCompositeEmptyName", "Fix single composite empty name", false)),
    ];
    FeatureType::new("importForeign", "Import", Category::Import, p).hidden().describe("Geometry imported from a CAD file")
}

/// An Import's own numbers for its parts and faces, kept with its parameters from its first Update… on that needs them: a
/// number belongs to its part (or face) and is never given to another. Without them all are numbered by their place in the
/// file, as up to 0.4.128.
const IMPORTED_PARTS: &str = "importedParts";

/// The file tab an Import's file is (its id): what Update… of that tab changes. Imports up to 0.4.129 know only the file's
/// name.
const FILE_TAB: &str = "fileTab";

/// Whether `id` is a parameter that only keeps track of something, for no dialog or list.
pub fn is_internal(id: &str) -> bool {
    id == IMPORTED_PARTS || id == FILE_TAB
}

/// The file tab the Import with these parameters is from.
pub fn file_tab_of(params: &ParamValues) -> Option<TabId> {
    u64::from_str_radix(params.text(FILE_TAB), 16).ok().map(TabId)
}

pub fn set_file_tab(params: &mut ParamValues, tab: TabId) {
    params.set(FILE_TAB, ParamValue::Text(tab.to_string()));
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ImportNumbers {
    /// Per body, in the order the Import makes them.
    pub parts: Vec<PartNumber>,
    /// Per open mesh, its composite part's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub meshes: Vec<u32>,
    /// The first numbers no part, face and composite part ever had.
    pub next: [u32; 3],
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PartNumber {
    #[serde(rename = "n")]
    pub number: u32,
    #[serde(rename = "f")]
    pub faces: FaceNumbers,
}

/// A part's faces' numbers: one after the other from the first on, or each its own.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FaceNumbers {
    From(u32),
    Each(Vec<u32>),
}

impl PartNumber {
    /// Its `i`-th face's.
    pub fn face(&self, i: u32) -> u32 {
        match &self.faces {
            FaceNumbers::From(first) => first + i,
            FaceNumbers::Each(own) => own.get(i as usize).copied().unwrap_or(u32::MAX - i),
        }
    }
}

impl ImportNumbers {
    pub fn of(params: &ParamValues) -> Option<Self> {
        serde_json::from_str(Some(params.text(IMPORTED_PARTS)).filter(|t| !t.is_empty())?).ok()
    }

    pub fn set(params: &mut ParamValues, numbers: Option<&Self>) {
        match numbers.and_then(|n| serde_json::to_string(n).ok()) {
            Some(t) => params.set(IMPORTED_PARTS, ParamValue::Text(t)),
            None => drop(params.0.shift_remove(IMPORTED_PARTS)),
        }
    }

    /// By their place: `faces` per body, `meshes` open meshes.
    pub fn by_place(faces: &[u32], meshes: usize) -> Self {
        let mut first = 0;
        let parts = faces.iter().enumerate().map(|(i, n)| {
            first += n;
            PartNumber { number: i as u32, faces: FaceNumbers::From(first - n) }
        });
        Self { parts: parts.collect(), meshes: (0..meshes as u32).collect(), next: [faces.len() as u32, faces.iter().sum(), meshes as u32] }
    }

    /// The `i`-th body's (one past the list has a number no other has).
    pub fn part(&self, i: usize) -> PartNumber {
        let past = i.saturating_sub(self.parts.len()) as u32;
        self.parts.get(i).cloned().unwrap_or(PartNumber { number: self.next[0] + past, faces: FaceNumbers::From(self.next[1] + past * 100_000) })
    }

    pub fn mesh(&self, i: usize) -> u32 {
        self.meshes.get(i).copied().unwrap_or(self.next[2] + i.saturating_sub(self.meshes.len()) as u32)
    }
}

/// What an imported file says about one of its parts: its name, its colour
/// and its faces' own colours (sRGB 0..1; face index in the part shape's
/// face order). Stored as JSON in the Import feature's `partInfo`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ImportPartInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<[f32; 3]>,
    /// Opacity 0..1 when translucent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<(usize, [f32; 3])>,
}
