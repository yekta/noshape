//! The Part Studio's display in the display cache (`crate::display_cache`): its `StudioDisplay`, keyed by the tab,
//! its configuration values and display fineness.

use crate::display_cache as cache;
use noshape_model::display::{MeshBuffers, StudioDisplay};
use std::collections::HashMap;
use std::sync::Arc;

pub(super) use cache::Shelf;

/// The cache key of tab `tab`'s display at configuration `config` (meshed finer: View in high quality).
pub(super) fn key(doc: &noshape_model::Document, tab: noshape_model::document::TabId, config: &impl serde::Serialize, fine: bool) -> Option<String> {
    cache::studio_key(doc, tab, config, fine)
}

/// The key its display is shown from until `key`'s is made ([`cache::kept_key`]).
pub(super) fn kept_key(shelf: &Shelf, doc: &noshape_model::Document, tab: noshape_model::document::TabId, config: &impl serde::Serialize, fine: bool, key: &str) -> String {
    cache::kept_key(shelf, doc, &cache::studio_slot(tab), &(config, fine), key)
}

/// Notes `key`'s display as the saved state's ([`cache::note_state`]).
pub(super) fn note_state(shelf: &Shelf, doc: &noshape_model::Document, tab: noshape_model::document::TabId, config: &impl serde::Serialize, fine: bool, key: &str) {
    cache::note_state(shelf, doc, &cache::studio_slot(tab), &(config, fine), key);
}

/// The display cached under `key`, if any.
pub(super) fn load(shelf: &Shelf, key: &str) -> Option<StudioDisplay> {
    let mut d: StudioDisplay = cache::load(shelf, key)?;
    // A pattern instance's shared mesh stands for its body's own (`SharedMesh::of` compares the two Arcs).
    let bodies: HashMap<_, _> = d.bodies.iter().map(|b| (b.id.clone(), b.mesh.clone())).collect();
    d.shared_meshes.retain(|id, _| bodies.contains_key(id));
    for (id, s) in d.shared_meshes.iter_mut() {
        s.world = bodies[id].clone();
    }
    share_equal_meshes(&mut d);
    Some(d)
}

/// The instances' shared meshes, read as a copy each, are one mesh again: uploaded once, drawn with one call.
fn share_equal_meshes(d: &mut StudioDisplay) {
    let mut kept: HashMap<(usize, usize, usize), Vec<Arc<MeshBuffers>>> = HashMap::new();
    for m in d.shared_meshes.values_mut().flat_map(|s| std::iter::once(&mut s.mesh).chain(&mut s.coarser)) {
        let alike = kept.entry((m.positions.len(), m.indices.len(), m.edges.len())).or_default();
        match alike.iter().find(|k| same_mesh(k, m)) {
            Some(k) => *m = k.clone(),
            None => alike.push(m.clone()),
        }
    }
}

fn same_mesh(a: &MeshBuffers, b: &MeshBuffers) -> bool {
    a.positions == b.positions
        && a.indices == b.indices
        && a.normals == b.normals
        && a.face_ranges == b.face_ranges
        && a.edges == b.edges
        && a.vertices == b.vertices
        && a.mesh_lines == b.mesh_lines
}

/// Keep `display` under `key`.
pub(super) fn store(shelf: &Shelf, key: &str, display: &StudioDisplay) -> std::io::Result<()> {
    // Only the shared meshes that still stand for their body's.
    let mut d = display.clone();
    d.shared_meshes.retain(|id, s| d.bodies.iter().any(|b| &b.id == id && Arc::ptr_eq(&b.mesh, &s.world)));
    cache::store(shelf, key, &d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::display::{BodyDisplay, BodyKind, SharedMesh};
    use noshape_model::reference::{BodyId, FeatureId};

    #[test]
    fn a_cached_pattern_still_shares_its_mesh() {
        let mesh = |x: f32| Arc::new(MeshBuffers { positions: vec![[x, 0.0, 0.0]; 3], indices: vec![0, 1, 2], ..Default::default() });
        let (one, other) = (mesh(0.0), mesh(1.0));
        let mut d = StudioDisplay::default();
        for (i, local) in [&one, &one, &other].into_iter().enumerate() {
            let id = BodyId { feature: FeatureId(1), index: i as u32 };
            let world = mesh(10.0 + i as f32);
            d.bodies.push(BodyDisplay {
                id: id.clone(),
                name: format!("Part {}", i + 1),
                kind: BodyKind::Solid,
                color: [1.0; 4],
                hidden: false,
                mesh: world.clone(),
                coarser: Vec::new(),
                levels_from: 0,
                face_refs: Vec::new(),
                edge_refs: Vec::new(),
                vertex_refs: Vec::new(),
                bounds: None,
                composite: None,
                is_mesh: false,
                face_colors: Vec::new(),
            });
            d.shared_meshes.insert(id, SharedMesh { mesh: local.clone(), coarser: vec![other.clone()], transform: [0.0; 12], world });
        }
        let dir = noshape_ui_test_support::test_dir("noshape-display-cache-shared");
        let _ = std::fs::remove_dir_all(&dir);
        store(&Shelf::dir(&dir), "k", &d).unwrap();
        let back = load(&Shelf::dir(&dir), "k").expect("the cached display");
        let _ = std::fs::remove_dir_all(&dir);
        let shared: Vec<&SharedMesh> = back.bodies.iter().map(|b| SharedMesh::of(&back, b).expect("still stands for its body")).collect();
        assert!(Arc::ptr_eq(&shared[0].mesh, &shared[1].mesh), "two instances, one mesh");
        assert!(!Arc::ptr_eq(&shared[0].mesh, &shared[2].mesh), "another shape keeps its own");
        assert!(Arc::ptr_eq(&shared[0].coarser[0], &shared[2].coarser[0]), "their coarser level too");
    }
}
