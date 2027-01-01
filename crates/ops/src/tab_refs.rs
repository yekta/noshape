//! What refers to a tab that moved to another document on its own goes on working: it refers to that document, at the
//! version the tab arrived in (live2 hm0101-ref-fs-alone: "Start" of a new document; hm0101-ref-ps-into: the version the
//! move makes in an existing one). So does a tab that moved without
//! those it uses: it refers to the document it came from, at a version the move makes (hm0101-mv-custom-alone).

use crate::derived::{self, ExternalRef};
use anyhow::Result;
use noshape_model::assembly::InstanceSource;
use noshape_model::document::{Document, Tab, TabContent, TabId};
use noshape_model::drawing::{Drawing, PinnedVersion, TableKind, ViewKind};
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::variables::{ExternalStudio, StudioRef, VariableStudioRefs};
use noshape_store::{Document as Store, MicroversionId};
use std::path::{Path, PathBuf};

/// Tabs as what was parted from them finds them: in the document they moved to, or the one they stayed in.
pub struct Arrived {
    pub path: PathBuf,
    /// Its real path, in references.
    real: PathBuf,
    microversion: MicroversionId,
    /// The version they are in, as its document names it.
    version: String,
    /// Its name.
    pub document: String,
    /// The document's id in Feature Studio imports.
    id: Option<MicroversionId>,
    /// Each tab's id here and there.
    tabs: Vec<(TabId, TabId)>,
    /// The Variable Studios among them that every Part Studio and assembly beside them had.
    for_all: Vec<TabId>,
}

impl Arrived {
    /// `tabs` of `src` (old and new ids), as the document at `path` has them at `version`, or a new one where it starts.
    pub(crate) fn new(src: &Document, path: &Path, tabs: Vec<(TabId, TabId)>, version: Option<(String, MicroversionId)>) -> Result<Self> {
        let (version, microversion) = match version {
            Some(v) => v,
            None => {
                let store = Store::open_read_only(path)?;
                (store.start_name(), store.head(store.default_branch()?)?)
            }
        };
        Self::at(src, path.to_path_buf(), tabs, version, microversion)
    }

    /// `tabs` of `src`, the document at `path`, for those that left it: where they are, at `version`.
    pub(crate) fn stayed(src: &Document, path: &Path, tabs: Vec<TabId>, version: String, microversion: MicroversionId) -> Result<Self> {
        Self::at(src, path.to_path_buf(), tabs.into_iter().map(|t| (t, t)).collect(), version, microversion)
    }

    fn at(src: &Document, path: PathBuf, tabs: Vec<(TabId, TabId)>, version: String, microversion: MicroversionId) -> Result<Self> {
        let real = path.canonicalize()?;
        derived::note_document(&real);
        let for_all = tabs.iter().map(|(old, _)| *old).filter(|t| matches!(src.tab(*t).map(|t| &t.content), Some(TabContent::VariableStudio(v)) if v.insert_into_all)).collect();
        Ok(Self { microversion, version, document: Store::open_read_only(&path)?.meta()?.name, id: derived::document_id(&real), tabs, for_all, path, real })
    }

    fn new_id(&self, old: TabId) -> Option<TabId> {
        self.tabs.iter().find(|(o, _)| *o == old).map(|(_, new)| *new)
    }

    fn new_id_of(&self, hex: &str) -> Option<TabId> {
        self.tabs.iter().find(|(o, _)| o.to_string() == hex).map(|(_, new)| *new)
    }

    /// The reference to `tab` (its text there, a picked part's after it).
    fn key(&self, tab: impl std::fmt::Display) -> String {
        ExternalRef { path: self.real.clone(), microversion: self.microversion, tab: tab.to_string() }.key()
    }

    fn pin(&self, tab: TabId) -> PinnedVersion {
        PinnedVersion { locked: false, id: self.key(tab), name: format!("{} {}", self.document, self.version) }
    }

    /// Every reference in `parted` to these tabs, which aren't beside them any more.
    pub(crate) fn follow<'a>(&self, parted: impl Iterator<Item = &'a mut Tab>) {
        for t in parted {
            match &mut t.content {
                TabContent::PartStudio(ps) => {
                    for f in &mut ps.features {
                        if let Some((studio, name)) = noshape_model::custom::parse_type_id(&f.type_id)
                            && let Some(new) = self.new_id_of(studio)
                        {
                            f.type_id = noshape_model::custom::studio_type_id(&self.key(new), name);
                        }
                        self.follow_params(&mut f.params);
                    }
                    if let Some(new) = ps.default_tolerances.as_deref().and_then(|t| self.new_id_of(t)) {
                        ps.default_tolerances = Some(self.key(new));
                    }
                    self.follow_for_all(&mut ps.variable_studios);
                }
                TabContent::Assembly(a) => {
                    for i in &mut a.instances {
                        self.follow_instance(&mut i.source);
                    }
                    self.follow_for_all(&mut a.variable_studios);
                }
                TabContent::VariableStudio(v) => self.follow_studios(&mut v.inserted),
                TabContent::FeatureStudio(fs) => {
                    fs.source = self.follow_imports(&fs.source);
                    fs.draft = fs.draft.as_deref().map(|d| self.follow_imports(d));
                }
                TabContent::Drawing(d) => self.follow_drawing(d),
                TabContent::MaterialLibrary(_) | TabContent::File(_) => {}
            }
        }
    }

    /// Reference parameters: `<tab>`, a part or a sketch of it after `#`, its configuration after a tab character.
    fn follow_params(&self, params: &mut ParamValues) {
        for v in params.0.values_mut() {
            match v {
                ParamValue::Text(text) => {
                    let (base, config) = text.split_once('\t').map_or((text.as_str(), None), |(b, c)| (b, Some(c)));
                    let (tab, picked) = base.split_once('#').map_or((base, None), |(t, p)| (t, Some(p)));
                    let Some(new) = self.new_id_of(tab) else { continue };
                    let sketch = noshape_model::features::frames::studio_sketch(base).is_some();
                    let mut key = match picked {
                        Some(p) if sketch => format!("{}#{p}", self.key(new)),
                        Some(p) => self.key(format_args!("{new}#{p}")),
                        None => self.key(new),
                    };
                    if let Some(c) = config {
                        key.push('\t');
                        key.push_str(c);
                    }
                    *text = key;
                }
                ParamValue::Array(items) => items.iter_mut().for_each(|i| self.follow_params(i)),
                _ => {}
            }
        }
    }

    fn external(&self) -> ExternalStudio {
        ExternalStudio { path: self.real.clone(), microversion: self.microversion.to_string(), version: self.version.clone() }
    }

    fn follow_studios(&self, refs: &mut [StudioRef]) {
        for r in refs.iter_mut().filter(|r| r.external.is_none()) {
            if let Some(new) = self.new_id(r.studio) {
                (r.studio, r.external) = (new, Some(self.external()));
            }
        }
    }

    /// A Part Studio's or an assembly's Variable Studios: the inserted ones, and those it had as all of them do.
    fn follow_for_all(&self, refs: &mut VariableStudioRefs) {
        let had: Vec<StudioRef> = self
            .for_all
            .iter()
            .filter(|t| !refs.removed.contains(t) && !refs.inserted.iter().any(|r| r.external.is_none() && r.studio == **t))
            .filter_map(|t| Some(StudioRef { studio: self.new_id(*t)?, variables: None, external: Some(self.external()), config: Default::default() }))
            .collect();
        self.follow_studios(&mut refs.inserted);
        refs.inserted.splice(0..0, had);
    }

    fn follow_instance(&self, source: &mut InstanceSource) {
        let (tab, body, config) = match source {
            InstanceSource::Part { studio, body, config } => (*studio, Some(body.clone()), config.clone()),
            InstanceSource::PartStudio { studio, config } => (*studio, None, config.clone()),
            InstanceSource::Assembly { assembly, config } => (*assembly, None, config.clone()),
            _ => return,
        };
        if let Some(new) = self.new_id(tab) {
            *source = InstanceSource::External { key: self.key(new), body, config };
        }
    }

    /// Views and tables of the tabs as they were here; one at a version stays there.
    fn follow_drawing(&self, d: &mut Drawing) {
        for v in d.sheets.iter_mut().flat_map(|s| &mut s.views).filter(|v| v.pinned.is_none()) {
            if let ViewKind::Base { source, .. } = &mut v.kind
                && let Some(new) = self.new_id(*source)
            {
                *source = new;
                v.pinned = Some(self.pin(new));
            }
        }
        let follow = |tab: &mut TabId, version: &mut Option<String>| {
            if let (None, Some(new)) = (&version, self.new_id(*tab)) {
                (*tab, *version) = (new, Some(self.key(new)));
            }
        };
        for t in d.sheets.iter_mut().flat_map(|s| &mut s.tables) {
            match &mut t.kind {
                TableKind::Bom { source: Some(s), .. } => follow(&mut s.tab, &mut s.version),
                TableKind::CutList { source: Some(s), .. } => follow(&mut s.tab, &mut s.version),
                TableKind::Custom { studio, version, fs, fs_version, .. } => {
                    follow(studio, version);
                    follow(fs, fs_version);
                }
                _ => {}
            }
        }
    }

    /// A Feature Studio's imports of the tabs, at the version they arrived in.
    fn follow_imports(&self, source: &str) -> String {
        let Some(id) = self.id else { return source.to_string() };
        let (id, version) = (id.as_uuid().simple(), self.microversion.as_uuid().simple().to_string());
        let mut out = source.to_string();
        for (old, new) in &self.tabs {
            let was = format!("\"{old}\"");
            let now = format!("\"{id}/{version}/{new}\"");
            let mut from = 0;
            while let Some(at) = out[from..].find(&was).map(|i| from + i) {
                from = at + was.len();
                let Some(spot) = import_version(&out, at, from) else { continue };
                out.replace_range(spot, &version);
                out.replace_range(at..from, &now);
                from = at + now.len();
            }
        }
        out
    }
}

/// Where the version's text is in the `import(path : "…", version : "…")` whose path is `source[at..end]`; None when that
/// text is no import's path.
fn import_version(source: &str, at: usize, end: usize) -> Option<std::ops::Range<usize>> {
    let before = source[..at].trim_end().strip_suffix(':')?.trim_end().strip_suffix("path")?.trim_end().strip_suffix('(')?.trim_end();
    before.strip_suffix("import")?;
    let after = |from: usize, word: &str| {
        let rest = source[from..].trim_start();
        rest.starts_with(word).then(|| source.len() - rest.len() + word.len())
    };
    let start = after(after(after(after(end, ",")?, "version")?, ":")?, "\"")?;
    Some(start..start + source[start..].find('"')?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_import_of_a_tab_that_left_names_its_document_and_version() {
        let mv = MicroversionId::generate();
        let simple = mv.as_uuid().simple();
        let moved = Arrived { path: "/a/b.noshape".into(), real: "/a/b.noshape".into(), microversion: mv, version: "Start".into(), document: "b".into(), id: Some(mv), tabs: vec![(TabId(1), TabId(7))], for_all: Vec::new() };
        let std = "FeatureScript 3132;\nimport(path : \"onshape/std/common.fs\", version : \"3132.0\");\n";
        let source = format!("{std}Sizes::import( path: \"{}\" , version : \"abc\" );\nimport(path : \"{}\", version : \"abc\");\nconst a = \"{}\";\n", TabId(1), TabId(2), TabId(1));
        let want = format!("{std}Sizes::import( path: \"{simple}/{simple}/{}\" , version : \"{simple}\" );\nimport(path : \"{}\", version : \"abc\");\nconst a = \"{}\";\n", TabId(7), TabId(2), TabId(1));
        assert_eq!(moved.follow_imports(&source), want);
    }
}
