//! What the shape of a Part Studio or an assembly is made from, in every tab: the parts an assembly's instances show,
//! what those derive from over any number of steps, the variables, custom features and files they use.

use super::{file_content_hash, is_custom};
use crate::document::{Document, TabContent, TabId};
use crate::variables::{VariableStudioRefs, refs_variables};
use noshape_units::Quantity;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// The content hashes of a document's shapes; each tab is read once, however many shapes it is in.
pub struct ShapeHashes<'a> {
    doc: &'a Document,
    ids: HashSet<u64>,
    tabs: HashMap<TabId, Made>,
    variables: Vec<(&'a VariableStudioRefs, Arc<BTreeMap<String, Quantity>>)>,
}

/// A tab's own content (with the values of the variables it uses) and the tabs it takes from.
struct Made {
    hash: u64,
    /// Of the numbers its features gave their parts; 0: none did.
    numbers: u64,
    from: Vec<TabId>,
}

impl<'a> ShapeHashes<'a> {
    pub fn new(doc: &'a Document) -> Self {
        Self { doc, ids: doc.tabs.iter().map(|t| t.id.0).collect(), tabs: HashMap::new(), variables: Vec::new() }
    }

    /// Changes when something `tab`'s shape is made from does, and only then. None: no such tab.
    pub fn of(&mut self, tab: TabId) -> Option<u64> {
        self.doc.tab(tab)?;
        let mut h = DefaultHasher::new();
        for t in self.made_from(tab) {
            (t, self.tabs[&t].hash).hash(&mut h);
        }
        Some(h.finish())
    }

    /// Changes when the parts of the same shape get other numbers ([`crate::part_numbers`]); 0: none are noted.
    pub fn numbers(&mut self, tab: TabId) -> u64 {
        let all: Vec<u64> = self.made_from(tab).iter().map(|t| self.tabs[t].numbers).filter(|n| *n != 0).collect();
        if all.is_empty() { 0 } else { hash_of(&all) }
    }

    /// The tabs `tab`'s shape is made from, itself among them.
    pub fn made_from(&mut self, tab: TabId) -> BTreeSet<TabId> {
        let mut seen = BTreeSet::new();
        let mut todo = vec![tab];
        while let Some(t) = todo.pop() {
            if !seen.contains(&t) && self.read(t) {
                seen.insert(t);
                todo.extend(&self.tabs[&t].from);
            }
        }
        seen
    }

    fn read(&mut self, tab: TabId) -> bool {
        if self.tabs.contains_key(&tab) {
            return true;
        }
        let Some(t) = self.doc.tab(tab) else { return false };
        let mut h = DefaultHasher::new();
        let (mut from, mut numbers) = (Vec::new(), 0);
        match &t.content {
            TabContent::PartStudio(ps) => {
                let noted: Vec<_> = ps.features.iter().filter_map(|f| Some((f.id, serde_json::to_vec(f.part_numbers.as_ref()?).ok()?))).collect();
                let mut bare = std::borrow::Cow::Borrowed(ps);
                if !noted.is_empty() {
                    numbers = hash_of(&noted);
                    bare.to_mut().features.iter_mut().for_each(|f| f.part_numbers = None);
                }
                let text = serde_json::to_vec(&*bare).unwrap_or_default();
                text.hash(&mut h);
                let named = Named::in_text(&text, &self.ids);
                // (A custom feature can ask for any variable.)
                let all = ps.features.iter().any(|f| is_custom(&f.type_id));
                self.hash_variables(&ps.variable_studios, (!all).then_some(&named.variables), &mut h);
                // (A Variable Studio can be named for its default tolerances; its variables count by their values.)
                from = named.tabs.into_iter().filter(|t| !matches!(self.doc.tab(*t).map(|t| &t.content), Some(TabContent::Assembly(_) | TabContent::VariableStudio(_)))).collect();
            }
            TabContent::Assembly(a) => {
                let text = serde_json::to_vec(a).unwrap_or_default();
                text.hash(&mut h);
                self.hash_variables(&a.variable_studios, Some(&Named::in_text(&text, &self.ids).variables), &mut h);
                from = a.instances.iter().flat_map(|i| i.source.tabs()).collect();
            }
            TabContent::FeatureStudio(fs) => {
                fs.source.hash(&mut h);
                from = Named::in_text(fs.source.as_bytes(), &self.ids).tabs;
            }
            TabContent::VariableStudio(v) => serde_json::to_vec(v).unwrap_or_default().hash(&mut h),
            TabContent::File(f) => (&f.file_name, file_content_hash(f)).hash(&mut h),
            TabContent::Drawing(_) | TabContent::MaterialLibrary(_) => {}
        }
        self.tabs.insert(tab, Made { hash: h.finish(), numbers, from });
        true
    }

    /// The values of the variables of `refs`' tables that are in `used` (None: of all).
    fn hash_variables(&mut self, refs: &'a VariableStudioRefs, used: Option<&HashSet<&[u8]>>, h: &mut DefaultHasher) {
        if used.is_some_and(HashSet::is_empty) {
            return;
        }
        let known = self.variables.iter().find(|(r, _)| *r == refs).map(|(_, v)| v.clone());
        let values = known.unwrap_or_else(|| {
            let v = Arc::new(refs_variables(self.doc, refs));
            self.variables.push((refs, v.clone()));
            v
        });
        for (name, value) in values.iter().filter(|(n, _)| used.is_none_or(|u| u.contains(n.as_bytes()))) {
            name.hash(h);
            serde_json::to_vec(value).unwrap_or_default().hash(h);
        }
    }
}

fn hash_of(of: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}

/// What a text names: tabs by their id (a Derived's source, a custom feature, an import), variables as `#name`.
struct Named<'t> {
    tabs: Vec<TabId>,
    variables: HashSet<&'t [u8]>,
}

impl<'t> Named<'t> {
    fn in_text(text: &'t [u8], ids: &HashSet<u64>) -> Self {
        let word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_' || !c.is_ascii();
        let mut out = Self { tabs: Vec::new(), variables: HashSet::new() };
        let mut i = 0;
        while i < text.len() {
            let variable = text[i] == b'#';
            let start = i + usize::from(variable);
            let end = start + text[start..].iter().take_while(|c| word(c)).count();
            let w = &text[start..end];
            if variable && !w.is_empty() {
                out.variables.insert(w);
            } else if w.len() == 16
                && let Some(id) = std::str::from_utf8(w).ok().and_then(|w| u64::from_str_radix(w, 16).ok()).filter(|id| ids.contains(id))
                && !out.tabs.contains(&TabId(id))
            {
                out.tabs.push(TabId(id));
            }
            i = end.max(i + 1);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_names_tabs_and_variables() {
        let text = br##"{"a":"custom:00000000000000ab:peg","b":"00000000000000cd#Fab\tx","c":"2*#len+#w_2 mm","d":"00000000000000ef","e":"x00000000000000ab"}"##;
        let named = Named::in_text(text, &HashSet::from([0xab, 0xcd, 0x1]));
        assert_eq!(named.tabs, [TabId(0xab), TabId(0xcd)]);
        let mut names: Vec<&str> = named.variables.iter().map(|n| std::str::from_utf8(n).unwrap()).collect();
        names.sort_unstable();
        assert_eq!(names, ["Fab", "len", "w_2"]);
    }
}
