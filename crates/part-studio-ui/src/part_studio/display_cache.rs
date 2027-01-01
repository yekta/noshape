//! The Part Studio's display in the display cache (`crate::display_cache`): its `StudioDisplay`, keyed by the tab,
//! its configuration values and display fineness.

use crate::display_cache as cache;
use noshape_model::display::{MeshBuffers, PROXY_DIVISIONS, SharedMesh, StudioDisplay};
use serde::{Deserialize, Serialize};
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

/// What a kept display's different meshes may take, uncompressed: past it the heaviest are kept coarser.
const MESH_BYTES: usize = 256 << 20;

/// A display as kept: each different mesh once, a copy placed by its shared mesh's transform not at all.
#[derive(Serialize, Deserialize)]
struct Snapshot {
    /// Without its bodies' meshes and its shared meshes.
    display: StudioDisplay,
    meshes: Vec<Arc<MeshBuffers>>,
    /// Each body's mesh and its coarser levels.
    bodies: Vec<Vec<Stored>>,
    /// Each body's shared mesh, its coarser levels (in `meshes`) and where it stands.
    shared: Vec<Option<(Vec<u32>, [f64; 12])>>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
enum Stored {
    Mesh(u32),
    /// The shared mesh of the same level, placed.
    Placed,
}

/// The different meshes met so far.
#[derive(Default)]
struct Meshes {
    all: Vec<Arc<MeshBuffers>>,
    by_address: HashMap<*const MeshBuffers, u32>,
    by_size: HashMap<(usize, usize, usize), Vec<u32>>,
}

impl Meshes {
    fn index(&mut self, m: &Arc<MeshBuffers>) -> u32 {
        if let Some(&i) = self.by_address.get(&Arc::as_ptr(m)) {
            return i;
        }
        let alike = self.by_size.entry((m.positions.len(), m.indices.len(), m.edges.len())).or_default();
        let i = alike.iter().copied().find(|&i| same_mesh(&self.all[i as usize], m)).unwrap_or_else(|| {
            self.all.push(m.clone());
            alike.push(self.all.len() as u32 - 1);
            self.all.len() as u32 - 1
        });
        self.by_address.insert(Arc::as_ptr(m), i);
        i
    }

    /// The heaviest ones coarser, until all take at most `limit` bytes (or none gets lighter).
    fn fit(&mut self, limit: usize) {
        let mut total: usize = self.all.iter().map(|m| bytes(m)).sum();
        let mut heaviest: Vec<usize> = (0..self.all.len()).collect();
        heaviest.sort_by_key(|&i| std::cmp::Reverse(bytes(&self.all[i])));
        for i in heaviest {
            if total <= limit {
                return;
            }
            let coarser = self.all[i].clustered(PROXY_DIVISIONS);
            let (was, is) = (bytes(&self.all[i]), bytes(&coarser));
            if is < was {
                total -= was - is;
                self.all[i] = Arc::new(coarser);
            }
        }
    }
}

/// What a mesh takes, uncompressed.
fn bytes(m: &MeshBuffers) -> usize {
    let points = m.positions.len() + m.normals.len() + m.vertices.len() + m.mesh_lines.len() + m.edges.iter().map(Vec::len).sum::<usize>();
    points * 12 + m.indices.len() * 4 + (m.face_ranges.len() + m.edges.len()) * 8
}

impl Snapshot {
    fn of(display: &StudioDisplay, limit: usize) -> Self {
        let mut meshes = Meshes::default();
        let (mut bodies, mut shared) = (Vec::new(), Vec::new());
        for b in &display.bodies {
            // (Only a shared mesh that still stands for its body's.)
            let s = SharedMesh::of(display, b);
            let locals: Vec<&Arc<MeshBuffers>> = s.iter().flat_map(|s| std::iter::once(&s.mesh).chain(&s.coarser)).collect();
            let is_placed = |level: usize, m: &MeshBuffers| s.is_some_and(|s| locals.get(level).is_some_and(|l| same_mesh(&l.transformed(&s.transform), m)));
            let levels = std::iter::once(&b.mesh).chain(&b.coarser).enumerate();
            bodies.push(levels.map(|(i, m)| if is_placed(i, m) { Stored::Placed } else { Stored::Mesh(meshes.index(m)) }).collect());
            shared.push(s.map(|s| (locals.iter().map(|m| meshes.index(m)).collect(), s.transform)));
        }
        meshes.fit(limit);
        let mut display = display.clone();
        display.shared_meshes.clear();
        for b in &mut display.bodies {
            b.mesh = Arc::default();
            b.coarser.clear();
        }
        Snapshot { display, meshes: meshes.all, bodies, shared }
    }

    fn display(self) -> Option<StudioDisplay> {
        let Snapshot { mut display, meshes, bodies, shared } = self;
        if bodies.len() != display.bodies.len() || shared.len() != bodies.len() {
            return None;
        }
        for ((b, levels), shared) in display.bodies.iter_mut().zip(bodies).zip(shared) {
            let shared = match shared {
                Some((locals, transform)) => Some((locals.iter().map(|&i| meshes.get(i as usize).cloned()).collect::<Option<Vec<_>>>()?, transform)),
                None => None,
            };
            let mut levels = levels.into_iter().enumerate().map(|(i, level)| match level {
                Stored::Mesh(m) => meshes.get(m as usize).cloned(),
                Stored::Placed => shared.as_ref().and_then(|(locals, transform)| Some(Arc::new(locals.get(i)?.transformed(transform)))),
            });
            b.mesh = levels.next()??;
            b.coarser = levels.collect::<Option<_>>()?;
            if let Some((locals, transform)) = shared {
                let mut locals = locals.into_iter();
                let s = SharedMesh { mesh: locals.next()?, coarser: locals.collect(), transform, world: b.mesh.clone() };
                display.shared_meshes.insert(b.id.clone(), s);
            }
        }
        Some(display)
    }
}

/// The display cached under `key`, if any.
pub(super) fn load(shelf: &Shelf, key: &str) -> Option<StudioDisplay> {
    cache::load::<Snapshot>(shelf, key).and_then(Snapshot::display).or_else(|| load_whole(shelf, key))
}

/// The display a build up to 0.4.127 kept under `key`: every mesh in full, a pattern's too.
fn load_whole(shelf: &Shelf, key: &str) -> Option<StudioDisplay> {
    let mut d: StudioDisplay = cache::load(shelf, key)?;
    // A pattern instance's shared mesh stands for its body's own (`SharedMesh::of` compares the two Arcs).
    for b in &d.bodies {
        if let Some(s) = d.shared_meshes.get_mut(&b.id) {
            s.world = b.mesh.clone();
        }
    }
    Snapshot::of(&d, usize::MAX).display()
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
    cache::store(shelf, key, &Snapshot::of(display, MESH_BYTES))
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::display::{BodyDisplay, BodyKind};
    use noshape_model::reference::{BodyId, FeatureId};

    fn triangle(x: f32) -> Arc<MeshBuffers> {
        Arc::new(MeshBuffers { positions: vec![[x, 0.0, 0.0]; 3], indices: vec![0, 1, 2], ..Default::default() })
    }

    /// A square of `n` by `n` little squares, all corners different.
    fn sheet(n: u32) -> Arc<MeshBuffers> {
        let at = |i: u32| (i % (n + 1), i / (n + 1));
        let positions: Vec<[f32; 3]> = (0..(n + 1) * (n + 1)).map(|i| [at(i).0 as f32 * 0.37, at(i).1 as f32 * 0.41, (i as f32).sin() * 0.01]).collect();
        let indices: Vec<u32> = (0..n * n).map(|q| q / n * (n + 1) + q % n).flat_map(|c| [c, c + 1, c + n + 1, c + 1, c + n + 2, c + n + 1]).collect();
        let face_ranges = vec![(0, indices.len() as u32)];
        Arc::new(MeshBuffers { normals: vec![[0.0, 0.0, 1.0]; positions.len()], positions, indices, face_ranges, ..Default::default() })
    }

    fn body(index: u32, mesh: Arc<MeshBuffers>, coarser: Vec<Arc<MeshBuffers>>) -> BodyDisplay {
        BodyDisplay {
            id: BodyId { feature: FeatureId(1), index },
            name: format!("Part {}", index + 1),
            kind: BodyKind::Solid,
            color: [1.0; 4],
            hidden: false,
            mesh,
            coarser,
            levels_from: 0,
            face_refs: Vec::new(),
            edge_refs: Vec::new(),
            vertex_refs: Vec::new(),
            bounds: None,
            composite: None,
            is_mesh: false,
            face_colors: Vec::new(),
        }
    }

    /// A quarter turn about Z, then `x` along X.
    fn turned(x: f64) -> [f64; 12] {
        [0.0, -1.0, 0.0, x, 1.0, 0.0, 0.0, 0.1, 0.0, 0.0, 1.0, 0.0]
    }

    /// `count` placed copies of `local` (with one coarser level), as a pattern's regeneration shows them.
    fn pattern(local: &Arc<MeshBuffers>, coarse: &Arc<MeshBuffers>, count: u32) -> StudioDisplay {
        let mut d = StudioDisplay::default();
        for i in 0..count {
            let transform = turned(f64::from(i) * 0.3);
            let world = Arc::new(local.transformed(&transform));
            let b = body(i, world.clone(), vec![Arc::new(coarse.transformed(&transform))]);
            d.shared_meshes.insert(b.id.clone(), SharedMesh { mesh: local.clone(), coarser: vec![coarse.clone()], transform, world });
            d.bodies.push(b);
        }
        d
    }

    /// `d` kept and read again, and the kept file.
    fn kept(name: &str, d: &StudioDisplay) -> (StudioDisplay, Vec<u8>) {
        let dir = noshape_ui_test_support::test_dir(name);
        let _ = std::fs::remove_dir_all(&dir);
        store(&Shelf::dir(&dir), "k", d).unwrap();
        let file = std::fs::read(std::fs::read_dir(&dir).unwrap().next().unwrap().unwrap().path()).unwrap();
        let back = load(&Shelf::dir(&dir), "k").expect("the cached display");
        let _ = std::fs::remove_dir_all(&dir);
        (back, file)
    }

    #[test]
    fn a_cached_pattern_still_shares_its_mesh() {
        let (one, other) = (triangle(0.0), triangle(1.0));
        let mut d = StudioDisplay::default();
        for (i, local) in [&one, &one, &other].into_iter().enumerate() {
            let world = triangle(10.0 + i as f32);
            let b = body(i as u32, world.clone(), Vec::new());
            d.shared_meshes.insert(b.id.clone(), SharedMesh { mesh: local.clone(), coarser: vec![other.clone()], transform: [0.0; 12], world });
            d.bodies.push(b);
        }
        let (back, _) = kept("noshape-display-cache-shared", &d);
        let shared: Vec<&SharedMesh> = back.bodies.iter().map(|b| SharedMesh::of(&back, b).expect("still stands for its body")).collect();
        assert!(Arc::ptr_eq(&shared[0].mesh, &shared[1].mesh), "two instances, one mesh");
        assert!(!Arc::ptr_eq(&shared[0].mesh, &shared[2].mesh), "another shape keeps its own");
        assert!(Arc::ptr_eq(&shared[0].coarser[0], &shared[2].coarser[0]), "their coarser level too");
        assert!(back.bodies.iter().zip(&d.bodies).all(|(b, a)| same_mesh(&b.mesh, &a.mesh)), "a mesh that isn't its shared one placed is kept itself");
    }

    /// User 01-01: a board of 637 meshes, 76 of them different, kept each one in full.
    #[test]
    fn a_pattern_is_kept_once() {
        let (local, coarse) = (sheet(60), sheet(12));
        let (_, one) = kept("noshape-display-cache-one", &pattern(&local, &coarse, 1));
        let d = pattern(&local, &coarse, 40);
        let (back, forty) = kept("noshape-display-cache-forty", &d);
        assert!(forty.len() < one.len() * 3 / 2, "{} bytes for one part, {} for forty of it", one.len(), forty.len());
        for (b, a) in back.bodies.iter().zip(&d.bodies) {
            assert!(same_mesh(&b.mesh, &a.mesh) && same_mesh(&b.coarser[0], &a.coarser[0]), "{} where it was", a.name);
            assert!(SharedMesh::of(&back, b).is_some_and(|s| s.transform == d.shared_meshes[&a.id].transform));
        }
    }

    /// What a build up to 0.4.127 kept, every mesh in full, is still shown after an update.
    #[test]
    fn a_display_kept_whole_is_still_shown() {
        let d = pattern(&sheet(4), &sheet(2), 3);
        let dir = noshape_ui_test_support::test_dir("noshape-display-cache-whole");
        let _ = std::fs::remove_dir_all(&dir);
        cache::store(&Shelf::dir(&dir), "k", &d).unwrap();
        let back = load(&Shelf::dir(&dir), "k").expect("the older display");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(back.bodies.iter().zip(&d.bodies).all(|(b, a)| same_mesh(&b.mesh, &a.mesh) && same_mesh(&b.coarser[0], &a.coarser[0])));
        let shared: Vec<&SharedMesh> = back.bodies.iter().map(|b| SharedMesh::of(&back, b).expect("still stands for its body")).collect();
        assert!(shared.iter().all(|s| Arc::ptr_eq(&s.mesh, &shared[0].mesh)), "one mesh again");
    }

    /// Equal meshes that no pattern ties together are kept once too.
    #[test]
    fn equal_meshes_are_kept_once() {
        let bodies = (0..3).map(|i| body(i, sheet(8), vec![sheet(if i == 2 { 5 } else { 4 })])).collect();
        let d = StudioDisplay { bodies, ..Default::default() };
        let s = Snapshot::of(&d, MESH_BYTES);
        assert_eq!(s.meshes.len(), 3, "one fine mesh, two coarser ones");
        let back = s.display().unwrap();
        assert!(back.bodies.iter().zip(&d.bodies).all(|(b, a)| same_mesh(&b.mesh, &a.mesh) && same_mesh(&b.coarser[0], &a.coarser[0])));
    }

    /// Past the bound the heaviest meshes are kept coarser: there is always a picture, with every face to pick.
    #[test]
    fn a_display_past_the_bound_is_kept_coarser() {
        let (heavy, light) = (sheet(500), sheet(20));
        let bodies = vec![body(0, light.clone(), Vec::new()), body(1, heavy.clone(), Vec::new())];
        let d = StudioDisplay { bodies, ..Default::default() };
        let limit = bytes(&heavy) / 2;
        let back = Snapshot::of(&d, limit).display().unwrap();
        assert!(same_mesh(&back.bodies[0].mesh, &light), "the light one as it is");
        let kept = &back.bodies[1].mesh;
        assert!(bytes(kept) + bytes(&light) <= limit && !kept.indices.is_empty(), "{} of {} bytes", bytes(kept), bytes(&heavy));
        assert_eq!(kept.face_ranges.len(), heavy.face_ranges.len());
        assert!(same_mesh(&Snapshot::of(&d, MESH_BYTES).display().unwrap().bodies[1].mesh, &heavy), "in full below the bound");
    }

    /// Another build keeps the same display in the same order, so its picture can stand in (`cache::load`).
    #[test]
    fn a_pattern_is_written_alike_each_time() {
        let of = || kept("noshape-display-cache-alike", &pattern(&sheet(4), &sheet(2), 12)).1;
        assert!(of() == of());
    }
}
