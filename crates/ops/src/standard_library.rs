//! The user's standard content library (a folder's Set library ▸ My standard content; live hm1231-asm-mystd): Insert ›
//! Standard content › Custom standard content lists it as "‹user› standard content". Its Types are the folder's
//! top-level documents and subfolders, their Standard content each document's Part Studios at its latest version.

use noshape_model::configuration::Configuration;
use noshape_model::document::TabContent;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{BodyId, Reference};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const KEY: &str = "standard_content";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StandardLibrary {
    pub folder: PathBuf,
    pub types: Vec<StandardType>,
}

/// A Type: a top-level document or subfolder of the library's folder.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StandardType {
    pub name: String,
    pub content: Vec<StandardItem>,
}

/// A Part Studio with one part tagged Standard content.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StandardItem {
    pub name: String,
    /// "‹folder› - ‹document›", as a search's hits show it.
    pub place: String,
    pub document: PathBuf,
    pub version: String,
    /// The Part Studio at that version (an `ext:` key, as an instance of another document holds).
    pub key: String,
    pub configuration: Configuration,
    /// The part the Tag feature marks.
    pub part: BodyId,
}

fn path() -> PathBuf {
    noshape_scene::config_dir().join("standard-content-library.json")
}

/// The library's name in the Library list (live: "‹the user's full name› standard content").
pub fn title() -> String {
    format!("{} standard content", noshape_store::local_user_name())
}

/// The library, if a folder is set as My standard content: as it was when set or last updated, or read now for a
/// folder set before libraries of standard content were kept.
pub fn load() -> Option<StandardLibrary> {
    let folder = crate::prefs::LibraryFolders::load().0.get(KEY).cloned()?;
    kept().filter(|l| l.folder == folder).or_else(|| {
        let library = build(&folder).ok()?;
        let _ = save(&library);
        Some(library)
    })
}

/// The library as kept, none of its documents read.
pub fn kept() -> Option<StandardLibrary> {
    serde_json::from_slice(&std::fs::read(path()).ok()?).ok()
}

pub fn save(lib: &StandardLibrary) -> std::io::Result<()> {
    std::fs::write(path(), serde_json::to_vec_pretty(lib).unwrap_or_default())
}

/// Builds the library from `folder` (Set library and Update my library): every Part Studio must have exactly one part
/// tagged Standard content (std's customStandardContentLibraryValidation), or the problems come back, one per Part
/// Studio.
pub fn build(folder: &Path) -> Result<StandardLibrary, Vec<String>> {
    crate::forms_library::check_folder(KEY, folder)?;
    let problems = std::cell::RefCell::new(Vec::new());
    let types = crate::forms_library::types(folder, |path| document_content(path, &mut problems.borrow_mut()));
    let problems = problems.into_inner();
    if !problems.is_empty() {
        return Err(problems);
    }
    let types = types.into_iter().map(|(name, content)| StandardType { name, content }).collect();
    Ok(StandardLibrary { folder: folder.to_path_buf(), types })
}

/// The parts the Part Studio's Tag features mark as standard content.
fn tagged(ps: &PartStudio) -> Vec<BodyId> {
    let mut parts: Vec<BodyId> = Vec::new();
    for f in ps.features.iter().filter(|f| !f.suppressed && f.type_id == "tag" && f.params.is("tagPurpose", "STANDARD_CONTENT")) {
        for r in f.params.query("standardContentPart") {
            if let Reference::Body(b) = r
                && !parts.contains(b)
            {
                parts.push(b.clone());
            }
        }
    }
    parts
}

/// A document's name and its standard content, in its tab order, at its latest version.
fn document_content(path: &Path, problems: &mut Vec<String>) -> Option<(String, Vec<StandardItem>)> {
    let Some((info, version, microversion)) = crate::forms_library::latest(path) else {
        problems.push(format!("Document \"{}\" could not be read.", path.file_stem().unwrap_or_default().to_string_lossy()));
        return None;
    };
    let Ok(doc) = crate::derived::external_snapshot(path, microversion) else {
        problems.push(format!("Document \"{}\" could not be read at its latest version \"{version}\".", info.name));
        return None;
    };
    let folder = path.parent().and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy().to_string();
    let mut content = Vec::new();
    for t in doc.ordered_tabs() {
        let TabContent::PartStudio(ps) = &t.content else { continue };
        let mut parts = tagged(ps);
        if parts.len() != 1 {
            let why = format!("There should be exactly one solid body or composite part marked as standard content, found {}", parts.len());
            problems.push(crate::forms_library::failed_validation(&t.name, &info.name, &version, &why));
            continue;
        }
        content.push(StandardItem {
            name: t.name.clone(),
            place: format!("{folder} - {}", info.name),
            document: path.to_path_buf(),
            version: version.clone(),
            key: crate::derived::ExternalRef { path: path.to_path_buf(), microversion, tab: t.id.to_string() }.key(),
            configuration: ps.configuration.clone(),
            part: parts.remove(0),
        });
    }
    // A document with one Part Studio is listed by that one's name (live hm1231-asm-mystd12).
    let name = if let [only] = &content[..] { only.name.clone() } else { info.name };
    Some((name, content))
}

impl StandardItem {
    /// Whether the search finds it: every word in its name, its folder and document, or its configuration's options.
    pub fn matches(&self, search: &str) -> bool {
        use noshape_model::configuration::ConfigInputKind;
        let options = self.configuration.inputs.iter().flat_map(|i| match &i.kind {
            ConfigInputKind::List { options, .. } => options.iter().map(|o| o.name.clone()).collect(),
            _ => Vec::new(),
        });
        let text = [self.name.clone(), self.place.clone()].into_iter().chain(options).collect::<Vec<_>>().join(" ").to_lowercase();
        search.to_lowercase().split_whitespace().all(|w| text.contains(w))
    }
}

impl StandardLibrary {
    /// Built from the same content at the same versions (Update my library: "already up to date").
    pub fn same_as(&self, other: &StandardLibrary) -> bool {
        let keys = |l: &StandardLibrary| -> Vec<(String, String)> { l.types.iter().flat_map(|t| t.content.iter().map(|c| (t.name.clone(), c.key.clone()))).collect() };
        self.folder == other.folder && keys(self) == keys(other)
    }

    /// Whether a Type is a document with one content only, which is picked without a Type (a subfolder with one is a Type).
    pub fn alone(&self, t: &StandardType) -> bool {
        matches!(&t.content[..], [only] if only.document.parent() == Some(&self.folder))
    }

    /// The Type and content a key is.
    pub fn find(&self, key: &str) -> Option<(usize, usize)> {
        self.types.iter().enumerate().find_map(|(t, ty)| Some((t, ty.content.iter().position(|c| c.key == key)?)))
    }

    /// The Type and content whose part an instance is, of whichever version.
    pub fn content_of(&self, key: &str, part: &BodyId) -> Option<(&StandardType, &StandardItem)> {
        let of = crate::derived::ExternalRef::parse(key)?;
        let same = |c: &StandardItem| c.part == *part && crate::derived::ExternalRef::parse(&c.key).is_some_and(|r| (&r.path, &r.tab) == (&of.path, &of.tab));
        self.types.iter().find_map(|t| Some((t, t.content.iter().find(|c| same(c))?)))
    }

    pub fn search(&self, text: &str) -> Vec<&StandardItem> {
        self.types.iter().flat_map(|t| &t.content).filter(|c| c.matches(text)).collect()
    }
}
