//! The document's Reference manager (live 111, hm1222-framemenu2): the versions of other documents its Derived
//! features, custom features, drawings, inserted Variable Studios and Frame profiles come from, moved to the newest
//! version together or each to a picked one. An Assembly's instances have their own (assembly_props.rs).

use noshape_app_core::doc_model::DocModel;
use noshape_app_core::reference_panel::{ReferenceAct, ReferenceMark, ReferencePanel, ReferenceRow};
use noshape_ops::workspace_update::{self as wu, LinkedDocument};
use gpui_kit::*;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

pub struct ReferenceManager {
    doc: Entity<DocModel>,
    /// `None` until the tab is picked: Update to latest when something is newer, else Selective update.
    tab: Option<u8>,
    docs: Vec<Linked>,
    checked: HashSet<usize>,
    chosen: HashMap<usize, usize>,
    /// The document whose Version graph is open.
    picking: Option<usize>,
    load: Option<Task<()>>,
}

struct Linked {
    doc: LinkedDocument,
    thumbnail: Option<Arc<RenderImage>>,
}

pub struct CloseReferenceManager;

impl EventEmitter<CloseReferenceManager> for ReferenceManager {}

impl ReferenceManager {
    pub fn new(doc: Entity<DocModel>, cx: &mut Context<Self>) -> Self {
        let mut this = Self { doc, tab: None, docs: Vec::new(), checked: HashSet::new(), chosen: HashMap::new(), picking: None, load: None };
        this.reload(cx);
        this
    }

    /// Reads the linked documents off the UI thread.
    fn reload(&mut self, cx: &mut Context<Self>) {
        let doc = &self.doc.read(cx).session.doc;
        let (links, library) = (wu::links(doc), wu::library_documents(doc));
        self.load = Some(cx.spawn(async move |this, cx| {
            let docs = cx
                .background_spawn(async move {
                    let linked = wu::linked_documents(links).into_iter().chain(library);
                    linked.map(|doc| Linked { thumbnail: doc.path.as_deref().and_then(noshape_app_core::start_library::file_thumbnail), doc }).collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                (this.docs, this.picking, this.load) = (docs, None, None);
                this.checked.clear();
                this.chosen.clear();
                this.tab.get_or_insert(u8::from(this.docs.iter().all(|d| d.doc.newer.is_none())));
                cx.notify();
            });
        }));
    }

    fn pick(&self, i: usize) -> usize {
        self.chosen.get(&i).copied().unwrap_or_else(|| self.docs[i].doc.default_pick())
    }

    /// The documents a tab lists: Update to latest only those with a newer version.
    fn listed(&self) -> Vec<usize> {
        let all = self.tab == Some(1);
        (0..self.docs.len()).filter(|i| all || self.docs[*i].doc.newer.is_some()).collect()
    }

    fn panel(&self, cx: &App) -> ReferencePanel {
        let own = &self.doc.read(cx).session.path;
        let row = |i: usize| {
            let (d, all) = (&self.docs[i], self.tab != Some(1));
            let to = if all { d.doc.default_pick() } else { self.pick(i) };
            let mark = Some(ReferenceMark { own: d.doc.path.as_ref() == Some(own), newer: d.doc.newer.is_some(), inside: false });
            ReferenceRow { name: d.doc.name.clone(), current: d.doc.current.clone(), to: d.doc.version_names()[to].clone(), checked: self.checked.contains(&i), mark, thumbnail: d.thumbnail.clone() }
        };
        ReferencePanel {
            updating: false,
            tab: self.tab.unwrap_or(0),
            newer: self.docs.iter().filter(|d| d.doc.newer.is_some()).count(),
            rows: self.listed().into_iter().map(row).collect(),
            graph: self.picking.map(|i| (self.docs[i].doc.name.clone(), self.docs[i].doc.version_names(), self.pick(i))),
        }
    }

    fn act(&mut self, act: ReferenceAct, cx: &mut Context<Self>) {
        match act {
            ReferenceAct::Close => cx.emit(CloseReferenceManager),
            ReferenceAct::Tab(tab) => (self.tab, self.picking) = (Some(tab), None),
            ReferenceAct::Check(row) => {
                let Some(i) = self.listed().get(row).copied() else { return };
                if !self.checked.remove(&i) {
                    self.checked.insert(i);
                }
            }
            ReferenceAct::Graph(row) => self.picking = self.listed().get(row).copied(),
            ReferenceAct::Back => self.picking = None,
            // A pick ticks the row and goes back to the list (live 296).
            ReferenceAct::Pick(k) => {
                if let Some(i) = self.picking.take() {
                    self.chosen.insert(i, k);
                    self.checked.insert(i);
                }
            }
            ReferenceAct::Update => self.update(cx),
        }
        cx.notify();
    }

    fn update(&mut self, cx: &mut Context<Self>) {
        let latest = self.tab != Some(1);
        let moves: Vec<(LinkedDocument, usize)> = self
            .listed()
            .into_iter()
            .filter(|i| latest || self.checked.contains(i))
            .map(|i| (self.docs[i].doc.clone(), if latest { self.docs[i].doc.default_pick() } else { self.pick(i) }))
            .filter(|(d, pick)| d.moves(*pick))
            .collect();
        if !moves.is_empty() {
            self.doc.update(cx, |doc, cx| doc.edit_document(wu::DESCRIPTION, cx, |d| moves.iter().for_each(|(l, pick)| l.update(*pick, d))));
        }
        self.reload(cx);
    }

    /// The tooltips of the rows' icons.
    #[cfg(test)]
    pub fn tips(&self, cx: &App) -> Vec<&'static str> {
        self.panel(cx).rows.iter().filter_map(|r| r.mark.map(|m| m.tip())).collect()
    }

    #[cfg(test)]
    pub fn state(&self, cx: &App) -> serde_json::Value {
        self.panel(cx).state()
    }
}

impl Render for ReferenceManager {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.panel(cx);
        noshape_app_core::ui_script::note_dialog_pinned(|| panel.state());
        let view = cx.entity();
        div().occlude().child(panel.render(Rc::new(move |act, _, cx| view.update(cx, |this, cx| this.act(act, cx))), cx))
    }
}
