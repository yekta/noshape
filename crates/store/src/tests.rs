//! Integration-style tests of the document store.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::*;

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("noshape-store-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

type Changes<'a> = &'a [(&'a str, Option<&'a [u8]>)];

fn new_doc(dir: &TempDir) -> (Document, BranchId) {
    let doc = Document::create(
        dir.file("doc.noshape"),
        &[
            ("document/meta", b"meta-v1".as_slice()),
            ("tab/a", b"a-v1".as_slice()),
            ("tab/b", b"b-v1".as_slice()),
        ],
    )
    .unwrap();
    let main = doc.default_branch().unwrap();
    (doc, main)
}

fn set<'a>(name: &'a str, data: &'a [u8]) -> (&'a str, Option<&'a [u8]>) {
    (name, Some(data))
}

fn del(name: &str) -> (&str, Option<&[u8]>) {
    (name, None)
}

fn read(doc: &Document, mv: MicroversionId, name: &str) -> Option<String> {
    doc.read(mv, name)
        .unwrap()
        .map(|b| String::from_utf8(b).unwrap())
}

#[test]
fn create_commit_read() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    assert_eq!(read(&doc, root, "tab/a").as_deref(), Some("a-v1"));
    assert_eq!(read(&doc, root, "missing"), None);
    let info = doc.microversion(root).unwrap();
    assert!(info.parents.is_empty());
    assert_eq!(info.branch, main);
    assert_eq!(info.description, "Create document");
    assert_eq!(info.author, local_user_name());

    let c: Changes = &[set("tab/a", b"a-v2"), set("tab/c", b"c-v1")];
    let mv1 = doc.commit(main, c, "Edit Extrude 1").unwrap();
    assert_eq!(doc.head(main).unwrap(), mv1);
    assert_eq!(read(&doc, mv1, "tab/a").as_deref(), Some("a-v2"));
    assert_eq!(read(&doc, mv1, "tab/b").as_deref(), Some("b-v1"));
    assert_eq!(read(&doc, mv1, "tab/c").as_deref(), Some("c-v1"));
    // The old state is unchanged.
    assert_eq!(read(&doc, root, "tab/a").as_deref(), Some("a-v1"));
    assert_eq!(read(&doc, root, "tab/c"), None);

    let mv2 = doc.commit(main, &[del("tab/b")], "Delete tab").unwrap();
    assert_eq!(
        doc.names(mv2).unwrap(),
        vec!["document/meta", "tab/a", "tab/c"]
    );
    assert_eq!(
        doc.diff(mv1, mv2).unwrap(),
        vec![NameChange {
            name: "tab/b".into(),
            kind: ChangeKind::Removed
        }]
    );
    let info = doc.microversion(mv2).unwrap();
    assert_eq!(info.parents, vec![mv1]);
    assert_eq!(info.description, "Delete tab");
    assert!(info.created >= doc.microversion(root).unwrap().created);

    // No-op commits do not create microversions.
    let same = doc
        .commit(main, &[set("tab/a", b"a-v2"), del("nope")], "noop")
        .unwrap();
    assert_eq!(same, mv2);
    let empty: Changes = &[];
    assert_eq!(doc.commit(main, empty, "noop").unwrap(), mv2);

    let all = doc.read_all(mv2).unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all["tab/c"], b"c-v1");

    // Large and empty blobs.
    let big = vec![7u8; 100_000];
    let mv3 = doc
        .commit(main, &[set("big", &big), set("empty", b"")], "Big")
        .unwrap();
    assert_eq!(doc.read(mv3, "big").unwrap().unwrap(), big);
    assert_eq!(doc.read(mv3, "empty").unwrap().unwrap(), Vec::<u8>::new());

    assert!(matches!(
        doc.microversion(MicroversionId::generate()),
        Err(StoreError::UnknownMicroversion(_))
    ));
    assert!(matches!(
        doc.head(BranchId::generate()),
        Err(StoreError::UnknownBranch(_))
    ));
}

#[test]
fn commit_accepts_owned_changes() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let changes: Vec<(String, Option<Vec<u8>>)> = vec![
        ("tab/a".to_string(), Some(b"owned".to_vec())),
        ("tab/b".to_string(), None),
    ];
    let mv = doc.commit(main, &changes, "Owned").unwrap();
    assert_eq!(read(&doc, mv, "tab/a").as_deref(), Some("owned"));
    assert_eq!(read(&doc, mv, "tab/b"), None);
}

#[test]
fn dedup_stores_only_new_content() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let big_a: Vec<u8> = (0..200_000u32)
        .flat_map(|i| i.wrapping_mul(7919).to_le_bytes())
        .collect();
    let big_b: Vec<u8> = (0..200_000u32)
        .flat_map(|i| i.wrapping_mul(104_729).to_le_bytes())
        .collect();
    doc.commit(
        main,
        &[set("tab/a", &big_a), set("tab/b", &big_b)],
        "Big tabs",
    )
    .unwrap();
    let s0 = doc.stats().unwrap();

    // Changing one tab stores one data blob + one manifest blob.
    doc.commit(main, &[set("tab/a", b"small change")], "Edit a")
        .unwrap();
    let s1 = doc.stats().unwrap();
    assert_eq!(s1.blobs, s0.blobs + 2);
    assert!(
        s1.stored_bytes - s0.stored_bytes < 1000,
        "tab/b must not be stored again"
    );

    // Restoring earlier content adds no data blob (content already known);
    // the manifest equals an earlier manifest too.
    doc.commit(main, &[set("tab/a", &big_a)], "Back").unwrap();
    let s2 = doc.stats().unwrap();
    assert_eq!(s2.blobs, s1.blobs);
    assert_eq!(s2.microversions, s1.microversions + 1);

    // Same content under another name is stored once.
    doc.commit(main, &[set("tab/copy", &big_b)], "Copy")
        .unwrap();
    let s3 = doc.stats().unwrap();
    assert_eq!(s3.blobs, s2.blobs + 1); // only the new manifest
    // Compression works on compressible data.
    let zeros = vec![0u8; 1 << 20];
    doc.commit(main, &[set("zeros", &zeros)], "Zeros").unwrap();
    let s4 = doc.stats().unwrap();
    assert!(s4.stored_bytes - s3.stored_bytes < 10_000);
    assert!(s4.raw_bytes - s3.raw_bytes >= 1 << 20);
}

#[test]
fn branches_crud() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let branches = doc.list_branches().unwrap();
    assert_eq!(branches.len(), 1);
    assert_eq!(branches[0].name, DEFAULT_BRANCH_NAME);
    assert!(branches[0].is_default);
    assert_eq!(branches[0].created_from, None);

    let feat = doc.create_branch(root, "feature").unwrap();
    assert_eq!(doc.head(feat).unwrap(), root);
    assert_eq!(doc.branch(feat).unwrap().created_from, Some(root));
    // Two live workspaces may share a name, as in Onshape (live2 ws-1118 b2).
    let twin = doc.create_branch(root, "Main").unwrap();
    assert_ne!(twin, doc.default_branch().unwrap());
    assert_eq!(doc.branch_by_name("Main").unwrap().unwrap().id, doc.default_branch().unwrap());
    doc.delete_branch(twin).unwrap();
    assert!(matches!(
        doc.create_branch(root, "  "),
        Err(StoreError::EmptyName)
    ));
    assert!(matches!(
        doc.create_branch(MicroversionId::generate(), "x"),
        Err(StoreError::UnknownMicroversion(_))
    ));

    doc.rename_branch(feat, " Feature 1 ").unwrap();
    assert_eq!(doc.branch(feat).unwrap().name, "Feature 1");
    doc.rename_branch(feat, "Feature 1").unwrap(); // same name is fine
    assert_eq!(doc.branch_by_name("Feature 1").unwrap().unwrap().id, feat);
    assert_eq!(
        doc.list_branches()
            .unwrap()
            .iter()
            .map(|b| b.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Main", "Feature 1"]
    );

    // Commits on the branch do not move Main.
    let b1 = doc
        .commit(feat, &[set("tab/a", b"feat")], "Feature edit")
        .unwrap();
    assert_eq!(doc.head(main).unwrap(), root);
    assert_eq!(doc.microversion(b1).unwrap().branch, feat);

    assert!(matches!(
        doc.delete_branch(main),
        Err(StoreError::CannotDeleteDefaultBranch)
    ));
    doc.delete_branch(feat).unwrap();
    assert!(matches!(
        doc.delete_branch(feat),
        Err(StoreError::UnknownBranch(_))
    ));
    assert_eq!(doc.list_branches().unwrap().len(), 1);
    assert!(doc.branch(feat).unwrap().deleted);
    assert!(doc.branch(feat).unwrap().deleted_at.is_some_and(|t| t > 1), "the time it was deleted");
    assert!(matches!(doc.head(feat), Err(StoreError::UnknownBranch(_))));
    assert!(matches!(
        doc.commit(feat, &[set("x", b"y")], "x"),
        Err(StoreError::UnknownBranch(_))
    ));
    // Its microversions remain readable and in the graph.
    assert_eq!(read(&doc, b1, "tab/a").as_deref(), Some("feat"));
    assert!(doc.graph().unwrap().get(b1).is_some());
    // The name can be reused.
    let again = doc.create_branch(b1, "Feature 1").unwrap();
    assert_ne!(again, feat);
    assert_eq!(doc.head(again).unwrap(), b1);
}

#[test]
fn merge_without_conflicts() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let feat = doc.create_branch(root, "feature").unwrap();

    let m1 = doc
        .commit(main, &[set("tab/a", b"a-main")], "Main edits a")
        .unwrap();
    doc.commit(feat, &[set("tab/b", b"b-feat")], "Feature edits b")
        .unwrap();
    let f2 = doc
        .commit(
            feat,
            &[set("tab/new", b"new"), del("document/meta")],
            "Feature adds",
        )
        .unwrap();

    assert_eq!(doc.merge_base(m1, f2).unwrap(), Some(root));
    let mut calls = 0;
    let out = doc
        .merge(feat, main, |_, _, _, _| {
            calls += 1;
            None
        })
        .unwrap();
    assert_eq!(calls, 0);
    assert!(!out.up_to_date);
    assert!(out.conflicts.is_empty());
    assert_eq!(out.base, root);
    assert_eq!(
        out.taken_from_source,
        vec!["document/meta", "tab/b", "tab/new"]
    );
    let mv = out.microversion;
    assert_eq!(doc.head(main).unwrap(), mv);
    let info = doc.microversion(mv).unwrap();
    assert_eq!(info.parents, vec![m1, f2]);
    assert!(info.is_merge());
    assert_eq!(info.branch, main);
    assert_eq!(info.description, "Merge from feature");
    assert_eq!(read(&doc, mv, "tab/a").as_deref(), Some("a-main"));
    assert_eq!(read(&doc, mv, "tab/b").as_deref(), Some("b-feat"));
    assert_eq!(read(&doc, mv, "tab/new").as_deref(), Some("new"));
    assert_eq!(read(&doc, mv, "document/meta"), None);
    // The source branch is untouched.
    assert_eq!(doc.head(feat).unwrap(), f2);

    // Merging again: nothing to do.
    let again = doc.merge(feat, main, take_theirs).unwrap();
    assert!(again.up_to_date);
    assert_eq!(again.microversion, mv);
    assert_eq!(doc.head(main).unwrap(), mv);

    // Continue on the feature branch and merge again: base is now f2.
    let f3 = doc
        .commit(feat, &[set("tab/b", b"b-feat-2")], "More")
        .unwrap();
    assert_eq!(doc.merge_base(mv, f3).unwrap(), Some(f2));
    let out2 = doc.merge(feat, main, take_ours).unwrap();
    assert_eq!(out2.base, f2);
    assert!(out2.conflicts.is_empty());
    assert_eq!(
        read(&doc, out2.microversion, "tab/b").as_deref(),
        Some("b-feat-2")
    );
    assert_eq!(
        read(&doc, out2.microversion, "tab/a").as_deref(),
        Some("a-main")
    );

    // Merging Main back into the feature branch picks up a-main.
    let back = doc.merge(main, feat, take_ours).unwrap();
    assert_eq!(back.base, f3);
    assert_eq!(
        read(&doc, back.microversion, "tab/a").as_deref(),
        Some("a-main")
    );
}

#[test]
fn merge_with_per_name_picks() {
    use crate::MergePick;
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let feat = doc.create_branch(root, "feature").unwrap();
    doc.commit(main, &[set("tab/a", b"a-main")], "Main edits a").unwrap();
    let f = doc.commit(feat, &[set("tab/a", b"a-feat"), set("tab/b", b"b-feat"), set("tab/c", b"c-feat")], "Feature edits").unwrap();
    // Keep a (changed on both), keep b (changed only on the source),
    // replace nothing else: c merges as usual.
    let pick = |n: &str| match n {
        "tab/a" | "tab/b" => MergePick::Ours,
        _ => MergePick::Auto,
    };
    let out = doc.merge_with(f, "feature", Some(feat), main, pick, |_, _, _, _| panic!("no conflicts left")).unwrap();
    let mv = out.microversion;
    assert_eq!(read(&doc, mv, "tab/a").as_deref(), Some("a-main"));
    assert_eq!(read(&doc, mv, "tab/b").as_deref(), Some("b-v1"));
    assert_eq!(read(&doc, mv, "tab/c").as_deref(), Some("c-feat"));
    // The source is now contained: up to date, unless a name is replaced.
    let up = doc.merge_with(f, "feature", Some(feat), main, |_| MergePick::Auto, |_, _, _, _| None).unwrap();
    assert!(up.up_to_date);
    let out = doc.merge_with(f, "feature", None, main, |n| if n == "tab/a" { MergePick::Theirs } else { MergePick::Auto }, |_, _, _, _| None).unwrap();
    assert!(!out.up_to_date);
    assert_eq!(read(&doc, out.microversion, "tab/a").as_deref(), Some("a-feat"));
    assert_eq!(read(&doc, out.microversion, "tab/b").as_deref(), Some("b-v1"));
}

#[test]
fn merge_identical_changes_and_into_ancestor() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let feat = doc.create_branch(root, "feature").unwrap();
    doc.commit(main, &[set("tab/a", b"same")], "m").unwrap();
    let f = doc.commit(feat, &[set("tab/a", b"same")], "f").unwrap();
    let out = doc
        .merge(feat, main, |_, _, _, _| panic!("no conflict expected"))
        .unwrap();
    assert!(out.conflicts.is_empty());
    assert_eq!(
        read(&doc, out.microversion, "tab/a").as_deref(),
        Some("same")
    );

    // Main has not moved since branching: still recorded as a merge.
    let dir2 = TempDir::new();
    let (mut doc, main) = new_doc(&dir2);
    let root = doc.head(main).unwrap();
    let feat = doc.create_branch(root, "feature").unwrap();
    let f1 = doc
        .commit(feat, &[set("tab/a", b"x"), del("tab/b")], "f")
        .unwrap();
    let out = doc.merge(feat, main, take_ours).unwrap();
    assert!(!out.up_to_date);
    assert_eq!(out.base, root);
    assert_eq!(
        doc.microversion(out.microversion).unwrap().parents,
        vec![root, f1]
    );
    assert_eq!(
        *doc.manifest(out.microversion).unwrap(),
        *doc.manifest(f1).unwrap()
    );
    let _ = f;
}

#[test]
fn merge_with_conflicts() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let feat = doc.create_branch(root, "feature").unwrap();
    doc.commit(
        main,
        &[set("tab/a", b"a-main"), set("tab/b", b"b-main")],
        "main",
    )
    .unwrap();
    doc.commit(
        feat,
        &[
            set("tab/a", b"a-feat"),
            del("tab/b"),
            set("tab/c", b"c-feat"),
        ],
        "feat",
    )
    .unwrap();
    // tab/c added on both sides with different content.
    doc.commit(main, &[set("tab/c", b"c-main")], "main c")
        .unwrap();

    let mut seen = Vec::new();
    let out = doc
        .merge(feat, main, |name, base, ours, theirs| {
            let s = |b: Option<&[u8]>| b.map(|b| String::from_utf8(b.to_vec()).unwrap());
            seen.push((name.to_string(), s(base), s(ours), s(theirs)));
            match name {
                "tab/a" => Some(b"a-resolved".to_vec()),
                "tab/b" => None, // accept deletion
                _ => ours.map(<[u8]>::to_vec),
            }
        })
        .unwrap();
    assert_eq!(out.conflicts, vec!["tab/a", "tab/b", "tab/c"]);
    assert_eq!(
        seen,
        vec![
            (
                "tab/a".into(),
                Some("a-v1".into()),
                Some("a-main".into()),
                Some("a-feat".into())
            ),
            (
                "tab/b".into(),
                Some("b-v1".into()),
                Some("b-main".into()),
                None
            ),
            (
                "tab/c".into(),
                None,
                Some("c-main".into()),
                Some("c-feat".into())
            ),
        ]
    );
    let mv = out.microversion;
    assert_eq!(read(&doc, mv, "tab/a").as_deref(), Some("a-resolved"));
    assert_eq!(read(&doc, mv, "tab/b"), None);
    assert_eq!(read(&doc, mv, "tab/c").as_deref(), Some("c-main"));
    assert_eq!(read(&doc, mv, "document/meta").as_deref(), Some("meta-v1"));

    // take_theirs
    let dir2 = TempDir::new();
    let (mut doc, main) = new_doc(&dir2);
    let root = doc.head(main).unwrap();
    let feat = doc.create_branch(root, "feature").unwrap();
    doc.commit(main, &[set("tab/a", b"ours")], "m").unwrap();
    doc.commit(feat, &[set("tab/a", b"theirs")], "f").unwrap();
    let out = doc.merge(feat, main, take_theirs).unwrap();
    assert_eq!(
        read(&doc, out.microversion, "tab/a").as_deref(),
        Some("theirs")
    );
}

#[test]
fn criss_cross_merge_base() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let feat = doc.create_branch(root, "feature").unwrap();
    let m1 = doc.commit(main, &[set("tab/a", b"m1")], "m1").unwrap();
    let f1 = doc.commit(feat, &[set("tab/b", b"f1")], "f1").unwrap();
    let mm = doc.merge(feat, main, take_ours).unwrap().microversion;
    let fm = doc.merge(main, feat, take_ours).unwrap().microversion;
    // fm merged main's merge, so it contains everything.
    assert!(doc.is_ancestor(mm, fm).unwrap());
    assert!(doc.is_ancestor(m1, fm).unwrap());
    assert!(doc.is_ancestor(f1, mm).unwrap());
    assert!(!doc.is_ancestor(fm, mm).unwrap());
    assert!(doc.is_ancestor(root, root).unwrap());
    let up = doc.merge(feat, main, take_ours).unwrap();
    assert!(!up.up_to_date, "fm is a new microversion on feature");
    assert_eq!(up.base, mm);
    assert_eq!(
        *doc.manifest(up.microversion).unwrap(),
        *doc.manifest(fm).unwrap()
    );
}

#[test]
fn restore_creates_new_microversion() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let mv1 = doc
        .commit(main, &[set("tab/a", b"a-v2"), del("tab/b")], "Edit")
        .unwrap();
    doc.create_version(root, "V1", "first").unwrap();
    let r = doc.restore(main, root).unwrap();
    assert_ne!(r, root);
    assert_eq!(doc.head(main).unwrap(), r);
    assert_eq!(*doc.manifest(r).unwrap(), *doc.manifest(root).unwrap());
    let info = doc.microversion(r).unwrap();
    assert_eq!(info.parents, vec![mv1]);
    // Live 2351: `Restore <m>m <s>s back: "<the restored point's change>"`, a version's too.
    let back = |d: &str, to: &str| d.starts_with("Restore ") && d.contains("m ") && d.ends_with(&format!("s back: \"{to}\""));
    let root_desc = doc.microversion(root).unwrap().description;
    assert!(back(&info.description, &root_desc), "{}", info.description);
    assert_eq!(doc.history(main).unwrap().len(), 3);
    // Restoring to the current content is a no-op.
    assert_eq!(doc.restore(main, root).unwrap(), r);
    // Restore without a version uses the target description.
    let r2 = doc.restore(main, mv1).unwrap();
    assert!(back(&doc.microversion(r2).unwrap().description, "Edit"));
    // Restore content from another branch.
    let feat = doc.create_branch(root, "feature").unwrap();
    let f = doc.commit(feat, &[set("tab/z", b"z")], "z").unwrap();
    let r3 = doc.restore(main, f).unwrap();
    assert_eq!(read(&doc, r3, "tab/z").as_deref(), Some("z"));
    assert_eq!(doc.microversion(r3).unwrap().branch, main);
}

/// qa UNDO-NOOP-SHIFT: a no-op commit after an edit leaves that edit
/// undoable (its changed names were overwritten with the empty diff, so an
/// undo scoped to the tab did nothing and the next one undid two edits).
#[test]
fn a_noop_commit_keeps_the_previous_edit_undoable() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let s1 = undo.commit(&mut doc, &[set("tab/a", b"1")], "Insert").unwrap();
    undo.commit(&mut doc, &[set("tab/a", b"2")], "Edit").unwrap();
    undo.commit(&mut doc, &[set("tab/a", b"2")], "noop").unwrap();
    let in_tab = |names: &[String]| names.iter().any(|n| n == "tab/a");
    let u = undo.undo_in_keeping(&mut doc, &in_tab, &|_, v| v).unwrap().unwrap();
    assert_eq!(doc.microversion(u).unwrap().description, "Undo Edit");
    assert_eq!(*doc.manifest(u).unwrap(), *doc.manifest(s1).unwrap(), "the edit is undone, not skipped");
}

/// live vs-ps-inserted-edit: an edit of a Variable Studio made in a Part Studio's panel is undone in the Part Studio,
/// not in the studio it changed; undoing it restores the studio.
#[test]
fn an_edit_made_in_another_tab_is_undone_there() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let s1 = undo.commit(&mut doc, &[set("tab/vs", b"1")], "Insert").unwrap();
    undo.forget_since(0);
    let s2 = undo.commit(&mut doc, &[set("tab/vs", b"2")], "Edit variable").unwrap();
    undo.set_origin(s2, "tab/ps".into());
    let in_tab = |tab: &'static str| move |names: &[String]| names.iter().any(|n| n == tab);
    assert!(undo.can_undo_in(&doc, &in_tab("tab/ps")));
    assert!(!undo.can_undo_in(&doc, &in_tab("tab/vs")), "not in the studio it changed");
    let u = undo.undo_in_keeping(&mut doc, &in_tab("tab/ps"), &|_, v| v).unwrap().unwrap();
    assert_eq!(*doc.manifest(u).unwrap(), *doc.manifest(s1).unwrap(), "the studio is restored");
    assert!(undo.can_redo_in(&doc, &in_tab("tab/ps")) && !undo.can_redo_in(&doc, &in_tab("tab/vs")));
}

/// live2 hm1218-vars-a s118: an edit in one tab leaves another tab's Redo, in this session and a reopened one; an edit
/// of the same tab, or of the document, clears it.
#[test]
fn an_edit_of_another_tab_keeps_a_tabs_redo() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let in_tab = |tab: &'static str| move |names: &[String]| names.iter().any(|n| n == tab);
    undo.commit(&mut doc, &[set("tab/vs", b"85")], "Variable Studio 1 :: Edit #w").unwrap();
    undo.commit(&mut doc, &[set("tab/vs", b"80")], "Variable Studio 1 :: Edit #w").unwrap();
    undo.undo_in(&mut doc, &in_tab("tab/vs")).unwrap().unwrap();
    undo.commit(&mut doc, &[set("tab/ps", b"sketch")], "Part Studio 1 :: Edit Sketch 1").unwrap();
    assert!(undo.can_redo_in(&doc, &in_tab("tab/vs")), "the Variable Studio's Redo stays");
    assert!(UndoStack::from_history(&doc, main, 100).unwrap().can_redo_in(&doc, &in_tab("tab/vs")), "and in a reopened document");
    let r = undo.redo_in(&mut doc, &in_tab("tab/vs")).unwrap().unwrap();
    assert_eq!(doc.read(r, "tab/vs").unwrap().as_deref(), Some(&b"80"[..]));
    assert_eq!(doc.read(r, "tab/ps").unwrap().as_deref(), Some(&b"sketch"[..]), "the other tab's edit stays");
    undo.undo_in(&mut doc, &in_tab("tab/vs")).unwrap().unwrap();
    undo.commit(&mut doc, &[set("tab/vs", b"90")], "Variable Studio 1 :: Edit #w").unwrap();
    assert!(!undo.can_redo(), "an edit of the same tab clears it");
    undo.undo_in(&mut doc, &in_tab("tab/vs")).unwrap().unwrap();
    undo.commit(&mut doc, &[set("document/meta", b"units")], "Units").unwrap();
    assert!(!undo.can_redo(), "a document edit clears it");
}

/// live2 2241: Hide mates on a mate already hidden is an undo step that undoes to the same look, and the edit before it
/// stays undoable after it.
#[test]
fn a_step_that_changes_nothing_is_undone_on_its_own() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let s1 = undo.commit(&mut doc, &[set("tab/a", b"1")], "Insert").unwrap();
    let s2 = undo.commit(&mut doc, &[set("tab/a", b"2")], "Hide").unwrap();
    assert_eq!(undo.commit_step(&mut doc, &[set("tab/a", b"2")], "Hide").unwrap(), s2);
    assert_eq!(undo.undo_len(), 3);
    let in_tab = |names: &[String]| names.iter().any(|n| n == "tab/a");
    assert!(undo.can_undo_in(&doc, &in_tab));
    let u = undo.undo_in_keeping(&mut doc, &in_tab, &|_, v| v).unwrap().unwrap();
    assert_eq!(u, s2, "the step undoes to the same state");
    assert!(undo.can_redo());
    let u = undo.undo_in_keeping(&mut doc, &in_tab, &|_, v| v).unwrap().unwrap();
    assert_eq!(*doc.manifest(u).unwrap(), *doc.manifest(s1).unwrap());
}

#[test]
fn undo_redo() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let mut undo = UndoStack::new(main);
    assert!(!undo.can_undo());
    assert_eq!(undo.undo(&mut doc).unwrap(), None);
    assert_eq!(undo.redo(&mut doc).unwrap(), None);

    let s1 = undo
        .commit(&mut doc, &[set("tab/a", b"1")], "Edit 1")
        .unwrap();
    let s2 = undo
        .commit(&mut doc, &[set("tab/a", b"2")], "Edit 2")
        .unwrap();
    let s3 = undo
        .commit(&mut doc, &[set("tab/b", b"3")], "Edit 3")
        .unwrap();
    // no-op commit is not recorded
    undo.commit(&mut doc, &[set("tab/b", b"3")], "noop")
        .unwrap();
    assert_eq!(undo.undo_len(), 3);
    assert_eq!(undo.undo_description(), Some("Edit 3"));

    let u1 = undo.undo(&mut doc).unwrap().unwrap();
    assert_eq!(*doc.manifest(u1).unwrap(), *doc.manifest(s2).unwrap());
    assert_eq!(doc.microversion(u1).unwrap().description, "Undo Edit 3");
    assert_eq!(doc.microversion(u1).unwrap().parents, vec![s3]);
    let u2 = undo.undo(&mut doc).unwrap().unwrap();
    assert_eq!(*doc.manifest(u2).unwrap(), *doc.manifest(s1).unwrap());
    assert_eq!(undo.redo_description(), Some("Edit 2"));
    assert!(undo.can_redo());

    let r1 = undo.redo(&mut doc).unwrap().unwrap();
    assert_eq!(*doc.manifest(r1).unwrap(), *doc.manifest(s2).unwrap());
    assert_eq!(doc.microversion(r1).unwrap().description, "Redo Edit 2");
    assert_eq!(undo.redo_len(), 1);

    // A new edit clears redo.
    undo.commit(&mut doc, &[set("tab/c", b"c")], "Edit 4")
        .unwrap();
    assert!(!undo.can_redo());
    assert_eq!(undo.undo_len(), 3);

    // Undo everything back to the initial state.
    while undo.undo(&mut doc).unwrap().is_some() {}
    let head = doc.head(main).unwrap();
    assert_eq!(*doc.manifest(head).unwrap(), *doc.manifest(root).unwrap());
    // History was never destroyed: every step is a microversion.
    assert_eq!(doc.history(main).unwrap().len(), 1 + 3 + 2 + 1 + 1 + 3);

    // Redo all.
    while undo.redo(&mut doc).unwrap().is_some() {}
    let head = doc.head(main).unwrap();
    assert_eq!(read(&doc, head, "tab/c").as_deref(), Some("c"));
    assert_eq!(read(&doc, head, "tab/a").as_deref(), Some("2"));
}

#[test]
fn undo_stale_and_record() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    undo.commit(&mut doc, &[set("tab/a", b"1")], "Edit 1")
        .unwrap();
    // A commit outside the stack makes it stale.
    doc.commit(main, &[set("tab/b", b"x")], "External").unwrap();
    assert!(matches!(undo.undo(&mut doc), Err(StoreError::UndoStale)));
    assert!(!undo.can_undo());

    // Recording an external operation makes it undoable.
    let root = doc.history(main).unwrap().last().unwrap().id;
    let before = doc.head(main).unwrap();
    let after = doc.restore(main, root).unwrap();
    undo.record(before, after, "Restore");
    let u = undo.undo(&mut doc).unwrap().unwrap();
    assert_eq!(*doc.manifest(u).unwrap(), *doc.manifest(before).unwrap());

    // Limit drops the oldest entries.
    let mut small = UndoStack::new(main).with_limit(2);
    for i in 0..5u8 {
        small
            .commit(&mut doc, &[set("tab/a", &[i])], &format!("E{i}"))
            .unwrap();
    }
    assert_eq!(small.undo_len(), 2);
    assert_eq!(small.undo_description(), Some("E4"));
    small.clear();
    assert!(!small.can_undo());
    assert_eq!(small.branch(), main);
}

#[test]
fn history_and_graph() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let a = doc.commit(main, &[set("tab/a", b"1")], "A").unwrap();
    let feat = doc.create_branch(a, "feature").unwrap();
    let f = doc.commit(feat, &[set("tab/b", b"f")], "F").unwrap();
    let b = doc.commit(main, &[set("tab/a", b"2")], "B").unwrap();
    let m = doc.merge(feat, main, take_ours).unwrap().microversion;
    let v = doc.create_version(b, "V1", "release").unwrap();

    let h: Vec<_> = doc
        .history(main)
        .unwrap()
        .into_iter()
        .map(|i| i.id)
        .collect();
    assert_eq!(h, vec![m, b, a, root]);
    let h: Vec<_> = doc
        .history(feat)
        .unwrap()
        .into_iter()
        .map(|i| i.id)
        .collect();
    assert_eq!(h, vec![f, a, root]);
    let limited = doc.history_from(m, Some(2)).unwrap();
    assert_eq!(limited.iter().map(|i| i.id).collect::<Vec<_>>(), vec![m, b]);
    assert!(doc.history_from(m, Some(0)).unwrap().is_empty());
    assert!(doc.history_from(MicroversionId::generate(), None).is_err());

    let g = doc.graph().unwrap();
    let ids: Vec<_> = g.microversions.iter().map(|i| i.id).collect();
    assert_eq!(ids, vec![root, a, f, b, m]);
    // Parents always precede children.
    for (i, mv) in g.microversions.iter().enumerate() {
        for p in &mv.parents {
            assert!(ids[..i].contains(p));
        }
    }
    assert!(g.microversions.windows(2).all(|w| w[0].seq < w[1].seq));
    assert_eq!(g.children(a), vec![f, b]);
    assert_eq!(g.children(m), Vec::<MicroversionId>::new());
    let cm = g.child_map();
    assert_eq!(cm[&f], vec![m]);
    assert_eq!(cm[&b], vec![m]);
    assert_eq!(g.get(f).unwrap().branch, feat);
    assert_eq!(g.branches.len(), 2);
    assert_eq!(g.versions.len(), 1);
    assert_eq!(g.versions[0].id, v);
    assert_eq!(g.versions[0].microversion, b);
    // Graph is serializable for the UI.
    let json = serde_json::to_string(&g).unwrap();
    let back: VersionGraph = serde_json::from_str(&json).unwrap();
    assert_eq!(back, g);
}

#[test]
fn versions() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let root = doc.head(main).unwrap();
    let mv = doc.commit(main, &[set("tab/a", b"x")], "x").unwrap();
    let v1 = doc.create_version(root, "V1", "Initial").unwrap();
    let v2 = doc.create_version(mv, "V2", "").unwrap();
    let list = doc.list_versions().unwrap();
    assert_eq!(list.iter().map(|v| v.id).collect::<Vec<_>>(), vec![v1, v2]);
    let info = doc.version(v1).unwrap();
    assert_eq!(info.name, "V1");
    assert_eq!(info.description, "Initial");
    assert_eq!(info.microversion, root);
    assert_eq!(info.author, local_user_name());
    doc.update_version(v1, "First", "Renamed").unwrap();
    let info = doc.version(v1).unwrap();
    assert_eq!((info.name.as_str(), info.description.as_str(), info.microversion), ("First", "Renamed", root));
    assert!(matches!(doc.update_version(v1, " ", ""), Err(StoreError::EmptyName)));
    assert!(matches!(
        doc.create_version(mv, "", ""),
        Err(StoreError::EmptyName)
    ));
    assert!(matches!(
        doc.create_version(MicroversionId::generate(), "V3", ""),
        Err(StoreError::UnknownMicroversion(_))
    ));
    assert!(matches!(
        doc.version(VersionId::generate()),
        Err(StoreError::UnknownVersion(_))
    ));
    // Branch from a version (Onshape: "Branch to create workspace").
    let b = doc.create_branch(info.microversion, "from V1").unwrap();
    assert_eq!(
        read(&doc, doc.head(b).unwrap(), "tab/a").as_deref(),
        Some("a-v1")
    );
}

#[test]
fn metadata() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let m = doc.meta().unwrap();
    assert_eq!(m.name, "doc");
    assert!(m.created > 0);
    assert!(m.modified >= m.created);
    assert_eq!(m.thumbnail, None);
    doc.set_name("Bracket").unwrap();
    doc.set_description("A bracket").unwrap();
    doc.set_default_units(r#"{"length":"Inch"}"#).unwrap();
    let png = [0x89u8, b'P', b'N', b'G', 1, 2, 3];
    doc.set_thumbnail(Some(&png)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2));
    doc.commit(main, &[set("tab/a", b"m")], "edit").unwrap();
    let m2 = doc.meta().unwrap();
    assert_eq!(m2.name, "Bracket");
    assert_eq!(m2.description, "A bracket");
    assert_eq!(m2.default_units, r#"{"length":"Inch"}"#);
    assert_eq!(m2.thumbnail.as_deref(), Some(&png[..]));
    assert!(m2.modified > m.modified);
    doc.set_thumbnail(None).unwrap();
    assert_eq!(doc.meta().unwrap().thumbnail, None);
    doc.set_meta("custom", Some(b"v")).unwrap();
    assert_eq!(doc.get_meta("custom").unwrap().as_deref(), Some(&b"v"[..]));
    doc.set_meta("custom", None).unwrap();
    assert_eq!(doc.get_meta("custom").unwrap(), None);
}

#[test]
fn reopen_preserves_everything() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let (main, feat, v, history, graph);
    {
        let (mut doc, m) = new_doc(&dir);
        main = m;
        doc.set_author("alice");
        let root = doc.head(main).unwrap();
        doc.commit(main, &[set("tab/a", b"a2")], "Edit 1").unwrap();
        feat = doc.create_branch(root, "feature").unwrap();
        doc.commit(feat, &[set("tab/b", b"b2")], "Edit 2").unwrap();
        doc.merge(feat, main, take_ours).unwrap();
        v = doc
            .create_version(doc.head(main).unwrap(), "V1", "d")
            .unwrap();
        doc.set_name("Reopened").unwrap();
        history = doc.history(main).unwrap();
        graph = doc.graph().unwrap();
    }
    let doc = Document::open(&path).unwrap();
    assert_eq!(doc.default_branch().unwrap(), main);
    assert_eq!(doc.history(main).unwrap(), history);
    assert_eq!(doc.graph().unwrap(), graph);
    assert_eq!(doc.version(v).unwrap().name, "V1");
    assert_eq!(doc.branch(feat).unwrap().name, "feature");
    assert_eq!(doc.meta().unwrap().name, "Reopened");
    assert_eq!(history[0].author, "alice");
    let head = doc.head(main).unwrap();
    assert_eq!(read(&doc, head, "tab/a").as_deref(), Some("a2"));
    assert_eq!(read(&doc, head, "tab/b").as_deref(), Some("b2"));
    drop(doc);
    // The file is self-contained after closing (WAL checkpointed).
    assert!(!Path::new(&format!("{}-wal", path.display())).exists());
    // Read-only open with no writer around.
    let ro = Document::open_read_only(&path).unwrap();
    assert_eq!(ro.history(main).unwrap(), history);
}

#[test]
fn open_errors() {
    let dir = TempDir::new();
    let (doc, _) = new_doc(&dir);
    drop(doc);
    assert!(matches!(
        Document::create(dir.file("doc.noshape"), &[] as &[(&str, &[u8])]),
        Err(StoreError::AlreadyExists(_))
    ));
    assert!(matches!(
        Document::open(dir.file("missing.noshape")),
        Err(StoreError::Io(_))
    ));
    assert!(!dir.file("missing.noshape").exists());

    std::fs::write(
        dir.file("junk.noshape"),
        b"this is not sqlite at all, just some text.....",
    )
    .unwrap();
    assert!(matches!(
        Document::open(dir.file("junk.noshape")),
        Err(StoreError::NotADocument)
    ));

    // A valid SQLite file that is not a noshape document.
    {
        let c = rusqlite::Connection::open(dir.file("other.db")).unwrap();
        c.execute_batch("CREATE TABLE t (x INTEGER);").unwrap();
    }
    assert!(matches!(
        Document::open(dir.file("other.db")),
        Err(StoreError::NotADocument)
    ));

    // A document from a newer version of noshape.
    {
        let c = rusqlite::Connection::open(dir.file("doc.noshape")).unwrap();
        c.execute("UPDATE schema_version SET version = 99", [])
            .unwrap();
    }
    assert!(matches!(
        Document::open(dir.file("doc.noshape")),
        Err(StoreError::NewerSchema {
            found: 99,
            supported: SCHEMA_VERSION
        })
    ));
}

#[test]
fn read_only_handles_and_concurrent_readers() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let path = doc.path().to_path_buf();
    let mut ro = doc.reader().unwrap();
    assert!(ro.is_read_only());
    assert!(matches!(
        ro.commit(main, &[set("x", b"y")], "x"),
        Err(StoreError::ReadOnly)
    ));
    assert!(matches!(
        ro.create_branch(doc.head(main).unwrap(), "x"),
        Err(StoreError::ReadOnly)
    ));
    assert!(matches!(ro.set_name("x"), Err(StoreError::ReadOnly)));
    drop(ro);

    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let reader = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            let r = Document::open_read_only(&path).unwrap();
            let main = r.default_branch().unwrap();
            let mut reads = 0u32;
            let mut last_len = 0;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) || reads == 0 {
                let head = r.head(main).unwrap();
                let data = r.read(head, "tab/a").unwrap().unwrap();
                // Every read sees a complete, committed state.
                assert!(data == b"a-v1" || data.len() == 50_000, "torn read");
                let n = r.history(main).unwrap().len();
                assert!(n >= last_len, "history never shrinks");
                last_len = n;
                reads += 1;
            }
            reads
        })
    };
    for i in 0..30u8 {
        let data = vec![i; 50_000];
        doc.commit(main, &[set("tab/a", &data)], &format!("Edit {i}"))
            .unwrap();
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let reads = reader.join().unwrap();
    assert!(reads > 0);
    // A fresh reader sees all commits.
    let r = doc.reader().unwrap();
    assert_eq!(r.history(main).unwrap().len(), 31);
}

#[test]
fn backup_copy() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    doc.commit(main, &[set("tab/a", b"x")], "x").unwrap();
    doc.checkpoint().unwrap();
    doc.backup_to(dir.file("copy.noshape")).unwrap();
    assert!(matches!(
        doc.backup_to(dir.file("copy.noshape")),
        Err(StoreError::AlreadyExists(_))
    ));
    let copy = Document::open(dir.file("copy.noshape")).unwrap();
    assert_eq!(copy.graph().unwrap(), doc.graph().unwrap());
}

/// Five 1 MB commits after a warm-up: their median time, and the document
/// with the last payload committed.
fn commit_one_megabyte(dir: &TempDir) -> (Duration, Document, Vec<u8>, BranchId) {
    let (mut doc, main) = new_doc(dir);
    // Semi-compressible payload resembling serialized geometry.
    let mut payload: Vec<u8> = Vec::with_capacity(1 << 20);
    let mut x = 0x1234_5678u32;
    while payload.len() < (1 << 20) {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        payload.extend_from_slice(&(x % 1000).to_le_bytes());
        payload.extend_from_slice(b"\"face\":");
    }
    // Warm up.
    doc.commit(main, &[set("tab/warm", &payload[..1000])], "warm")
        .unwrap();
    let mut times = Vec::new();
    for i in 0..5u8 {
        payload[0] = i;
        let t = Instant::now();
        doc.commit(main, &[set("tab/a", &payload)], "Edit").unwrap();
        times.push(t.elapsed());
    }
    times.sort();
    eprintln!("1 MB commit: median {:?}, all {times:?}", times[2]);
    (times[2], doc, payload, main)
}

#[test]
fn commit_one_megabyte_round_trips() {
    let dir = TempDir::new();
    let (_, doc, payload, main) = commit_one_megabyte(&dir);
    let head = doc.head(main).unwrap();
    let back = doc.read(head, "tab/a").unwrap().unwrap();
    assert_eq!(back, payload);
}

#[test]
#[ignore = "timed: perf.yml model job (wall clock; ci.yml tests are deterministic)"]
fn timed_commit_one_megabyte_is_fast() {
    let dir = TempDir::new();
    let (median, ..) = commit_one_megabyte(&dir);
    // Typically a few ms.
    assert!(median.as_millis() < 250, "1 MB commit took {median:?}");
}

/// QA: after reopening a document, Ctrl+Z did nothing although the user
/// guide promises undo across sessions. The stack is rebuilt from history.
#[test]
fn undo_stack_rebuilt_from_history() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let s1 = undo
        .commit(&mut doc, &[set("tab/a", b"1")], "Edit 1")
        .unwrap();
    let s2 = undo
        .commit(&mut doc, &[set("tab/a", b"2")], "Edit 2")
        .unwrap();
    undo.commit(&mut doc, &[set("tab/a", b"3")], "Edit 3")
        .unwrap();
    undo.undo(&mut doc).unwrap();
    undo.undo(&mut doc).unwrap();
    undo.redo(&mut doc).unwrap();
    // Live stack: undo [Edit 1, Edit 2], redo [Edit 3].

    let mut re = UndoStack::from_history(&doc, main, 100).unwrap();
    assert_eq!(re.undo_len(), undo.undo_len());
    assert_eq!(re.redo_len(), undo.redo_len());
    assert_eq!(re.undo_description(), Some("Edit 2"));
    assert_eq!(re.redo_description(), Some("Edit 3"));
    let u = re.undo(&mut doc).unwrap().unwrap();
    assert_eq!(*doc.manifest(u).unwrap(), *doc.manifest(s1).unwrap());
    let r = re.redo(&mut doc).unwrap().unwrap();
    assert_eq!(*doc.manifest(r).unwrap(), *doc.manifest(s2).unwrap());

    // A new edit of the tab after undos clears its redo, as in a live session.
    re.undo(&mut doc).unwrap();
    re.commit(&mut doc, &[set("tab/a", b"x")], "Edit 4").unwrap();
    let re2 = UndoStack::from_history(&doc, main, 100).unwrap();
    assert_eq!(re2.undo_description(), Some("Edit 4"));
    assert!(!re2.can_redo());
    assert_eq!(re2.undo_len(), 2);
    // The limit caps the number of steps.
    assert_eq!(UndoStack::from_history(&doc, main, 1).unwrap().undo_len(), 1);
}

/// A value that came in after its edit was stored is undone and redone with it, a step of its own once something else was
/// edited, and leaves Redo as it is; a reopened document's stack agrees.
#[test]
fn a_late_change_joins_its_step_and_keeps_redo() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let read = |doc: &Document, name: &str| doc.read(doc.head(main).unwrap(), name).unwrap().map(|b| String::from_utf8(b.to_vec()).unwrap());
    let plain = |_: &str, _: Option<&[u8]>, _: Option<&[u8]>, theirs: Option<&[u8]>| theirs.map(<[u8]>::to_vec);
    let late = |_: &str, _: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>| Some([ours.unwrap(), b"+", theirs.unwrap()].concat());
    undo.commit(&mut doc, &[set("tab/a", b"0")], "Edit 0").unwrap();
    let step = undo.commit(&mut doc, &[set("tab/a", b"1")], "Edit 1").unwrap();
    undo.commit(&mut doc, &[set("tab/a", b"2")], "Edit 2").unwrap();
    undo.undo(&mut doc).unwrap();
    assert!(undo.holds(step));
    undo.commit_late(&mut doc, &[set("tab/a", b"1b")], "Edit 1", Some(step)).unwrap();
    let mut stacks = [undo, UndoStack::from_history(&doc, main, 100).unwrap()];
    for undo in &stacks {
        assert_eq!((undo.undo_len(), undo.redo_len(), undo.redo_description()), (2, 1, Some("Edit 2")));
    }
    let undo = &mut stacks[1];
    undo.redo_in_merging(&mut doc, &|_| true, &|_, v| v, &plain, &late).unwrap();
    assert_eq!(read(&doc, "tab/a").as_deref(), Some("1b+2"), "redone with the late value");
    let mut undo = UndoStack::from_history(&doc, main, 100).unwrap();
    undo.undo(&mut doc).unwrap();
    assert_eq!(read(&doc, "tab/a").as_deref(), Some("1b"));
    undo.undo(&mut doc).unwrap();
    assert_eq!(read(&doc, "tab/a").as_deref(), Some("0"), "one Undo for the edit and its late value");
    assert!(!undo.holds(step));

    let step = undo.commit(&mut doc, &[set("tab/a", b"3")], "Edit 3").unwrap();
    undo.commit(&mut doc, &[set("tab/a", b"4")], "Edit 4").unwrap();
    undo.commit_late(&mut doc, &[set("tab/a", b"4b")], "Edit 3", Some(step)).unwrap();
    for undo in [&undo, &UndoStack::from_history(&doc, main, 100).unwrap()] {
        assert_eq!((undo.undo_len(), undo.undo_description()), (4, Some("Edit 3")));
        assert!(undo.holds(step));
    }
    undo.undo(&mut doc).unwrap();
    assert_eq!(read(&doc, "tab/a").as_deref(), Some("4"));
}

/// An edit and the rest of it that came in right after are one history row; one with another edit, a version or a
/// workspace in between has its own.
#[test]
fn a_late_change_shows_in_its_edits_history_row() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let rows = |doc: &Document| -> Vec<String> { doc.history(main).unwrap().into_iter().take(3).map(|m| m.description).collect() };
    let first = undo.commit(&mut doc, &[set("tab/a", b"0")], "Edit 0").unwrap();
    let step = undo.commit(&mut doc, &[set("tab/a", b"1")], "Insert 1").unwrap();
    let late = undo.commit_late(&mut doc, &[set("tab/a", b"1b")], "Edit 1", Some(step)).unwrap();
    assert_eq!(rows(&doc)[..2], ["Insert 1", "Edit 0"]);
    let row = doc.history_from(late, Some(1)).unwrap().remove(0);
    assert_eq!((row.id, row.parents, row.created), (late, vec![first], doc.microversion(step).unwrap().created));
    assert_eq!(doc.graph().unwrap().microversions.iter().filter(|m| m.id == step || m.id == late).count(), 1);
    assert_eq!(doc.history_from(step, Some(1)).unwrap()[0].id, step, "asked for by its id it's still there");
    doc.create_version(step, "V1", "").unwrap();
    assert_eq!(rows(&doc), ["Edit 1", "Insert 1", "Edit 0"]);

    let step = undo.commit(&mut doc, &[set("tab/a", b"2")], "Edit 2").unwrap();
    undo.commit(&mut doc, &[set("tab/a", b"3")], "Edit 3").unwrap();
    undo.commit_late(&mut doc, &[set("tab/a", b"3b")], "Edit 2 late", Some(step)).unwrap();
    assert_eq!(rows(&doc), ["Edit 2 late", "Edit 3", "Edit 2"]);
}

/// Onshape undo is per tab: Ctrl+Z in a tab reverts that tab's newest
/// edit only; deleting a tab can't be undone, but earlier edits of other
/// tabs still can; restoring a change from history brings the tab back.
#[test]
fn per_tab_undo_and_tab_deletion() {
    let dir = TempDir::new();
    let (mut doc, main) = new_doc(&dir);
    let mut undo = UndoStack::new(main);
    let in_tab = |tab: &'static str| move |names: &[String]| names.iter().any(|n| n == tab);
    undo.commit(&mut doc, &[set("tab/a", b"1")], "Edit A 1").unwrap();
    let with_b = undo.commit(&mut doc, &[set("tab/b", b"x")], "Edit B").unwrap();
    undo.commit(&mut doc, &[set("tab/a", b"2")], "Edit A 2").unwrap();
    undo.commit_not_undoable(&mut doc, &[del("tab/b")], "Delete tab : B").unwrap();
    // Undo in tab A reverts A's newest edit; B stays deleted.
    let u = undo.undo_in(&mut doc, &in_tab("tab/a")).unwrap().unwrap();
    assert_eq!(doc.read(u, "tab/a").unwrap().as_deref(), Some(&b"1"[..]));
    assert!(doc.read(u, "tab/b").unwrap().is_none());
    // Nothing of B can be undone from another tab.
    assert!(!undo.can_undo_in(&doc, &in_tab("tab/c")));
    // The rebuilt stack agrees (the deletion is skipped, the undo matched).
    let re = UndoStack::from_history(&doc, main, 100).unwrap();
    assert_eq!(re.undo_len(), undo.undo_len());
    assert_eq!(re.redo_description(), Some("Edit A 2"));
    // Redo in A.
    let r = undo.redo_in(&mut doc, &in_tab("tab/a")).unwrap().unwrap();
    assert_eq!(doc.read(r, "tab/a").unwrap().as_deref(), Some(&b"2"[..]));
    // Versions and history: restoring the change before the deletion.
    let r = doc.restore_with_description(main, with_b, "Restore").unwrap();
    assert!(doc.manifest(r).unwrap().contains_key("tab/b"));
}

/// `path` with a SQLite side-file suffix ("-wal", "-shm", "-wal.stale").
fn side(path: &std::path::Path, suffix: &str) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(suffix);
    PathBuf::from(p)
}

#[test]
fn foreign_side_files_are_moved_aside_on_open() {
    // qa4: a document next to the -wal/-shm of an earlier file with the same
    // name panicked with "unknown branch".
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    {
        let mut d = Document::create(&path, &[("tab/a", b"mine".as_slice())]).unwrap();
        let main = d.default_branch().unwrap();
        d.commit(main, &[("tab/a", Some(b"mine-v2".as_slice()))], "edit").unwrap();
    }
    assert!(!side(&path, "-wal").exists(), "a clean close leaves no log");
    // Another document, mid-session: its log holds a commit whose older
    // blobs are only in that document's own file.
    let other = dir.file("other.noshape");
    drop(Document::create(&other, &[("tab/x", vec![7u8; 40_000])]).unwrap());
    {
        let mut o = Document::open(&other).unwrap();
        o.keep_log();
        let b = o.default_branch().unwrap();
        o.commit(b, &[("tab/y", Some(vec![9u8; 30_000]))], "w").unwrap();
        std::fs::copy(side(&other, "-wal"), side(&path, "-wal")).unwrap();
        std::fs::copy(side(&other, "-shm"), side(&path, "-shm")).unwrap();
    }
    // Read with that log, the document doesn't hold together…
    assert!(Document::open_read_only(&path).and_then(|d| d.probe()).is_err());
    // …so opening sets the log aside (kept as *.stale) and reads its own content.
    let d = Document::open(&path).unwrap();
    let head = d.head(d.default_branch().unwrap()).unwrap();
    assert_eq!(d.read_all(head).unwrap()["tab/a"], b"mine-v2");
    assert!(side(&path, "-wal.stale").exists());
}

#[test]
fn a_log_that_belongs_to_the_document_is_kept() {
    // An open session's log (another handle still has it open) is the
    // document's own: nothing is moved.
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    d.keep_log();
    let main = d.default_branch().unwrap();
    d.commit(main, &[("tab/a", Some(b"two".as_slice()))], "edit").unwrap();
    assert!(side(&path, "-wal").exists());
    let again = Document::open(&path).unwrap();
    let head = again.head(again.default_branch().unwrap()).unwrap();
    assert_eq!(again.read_all(head).unwrap()["tab/a"], b"two");
    assert!(!side(&path, "-wal.stale").exists());
}

/// Two processes on one document (lead 12-08: a session ended mid-batch beside others lost edits): a commit held to
/// the head it merged with refuses once another handle committed first, so it never writes over that commit.
#[test]
fn a_commit_held_to_a_head_refuses_after_another_writer_committed() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let mut a = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    let main = a.default_branch().unwrap();
    let seen = a.head(main).unwrap();
    let mut b = Document::open(&path).unwrap();
    b.commit(main, &[("tab/b", Some(b"theirs".as_slice()))], "other process").unwrap();
    a.expect_head(Some(seen));
    assert!(matches!(a.commit(main, &[("tab/a", Some(b"two".as_slice()))], "edit"), Err(StoreError::HeadMoved)));
    a.expect_head(Some(a.head(main).unwrap()));
    a.commit(main, &[("tab/a", Some(b"two".as_slice()))], "edit").unwrap();
    a.expect_head(None);
    let all = Document::open(&path).unwrap().read_all(b.head(main).unwrap()).unwrap();
    assert_eq!((all["tab/a"].as_slice(), all["tab/b"].as_slice()), (b"two".as_slice(), b"theirs".as_slice()));
}

#[test]
fn creating_over_leftover_side_files_moves_them_aside() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    std::fs::write(side(&path, "-wal"), b"left from an earlier file").unwrap();
    std::fs::write(side(&path, "-shm"), b"left too").unwrap();
    let d = Document::create(&path, &[("tab/a", b"new".as_slice())]).unwrap();
    let head = d.head(d.default_branch().unwrap()).unwrap();
    assert_eq!(d.read_all(head).unwrap()["tab/a"], b"new");
    assert_eq!(std::fs::read(side(&path, "-wal.stale")).unwrap(), b"left from an earlier file");
}

/// A user copies or sends the `.noshape` alone while it is open (user 11-07: a friend's folder held a 3.7 MB
/// `-wal` the file lacked): once the document has been idle a moment, its log is folded into the file and emptied, so
/// the file alone holds every edit.
#[test]
fn an_idle_open_document_is_whole_in_its_file() {
    let dir = TempDir::new();
    let path = dir.file("Panda.noshape");
    let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    let main = d.default_branch().unwrap();
    for k in 0..20 {
        d.commit(main, &[("tab/a", Some(format!("edit {k}").into_bytes())), ("tab/big", Some(vec![k as u8; 50_000]))], "edit").unwrap();
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while std::fs::metadata(side(&path, "-wal")).is_ok_and(|m| m.len() > 0) {
        assert!(std::time::Instant::now() < deadline, "the log is still not folded into the file");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let copy = TempDir::new();
    std::fs::copy(&path, copy.file("Panda.noshape")).unwrap();
    let alone = Document::open_read_only(copy.file("Panda.noshape")).unwrap();
    let head = alone.head(alone.default_branch().unwrap()).unwrap();
    let all = alone.read_all(head).unwrap();
    assert_eq!(all["tab/a"], b"edit 19");
    assert_eq!(all["tab/big"], vec![19u8; 50_000]);
    // The document goes on as before.
    d.commit(main, &[("tab/a", Some(b"after".as_slice()))], "edit").unwrap();
    assert_eq!(d.read_all(d.head(main).unwrap()).unwrap()["tab/a"], b"after");
}

/// A process that keeps documents between calls (the MCP server) closes their files in between: no `-wal` or
/// `-shm` beside them, and the next call goes on where the last one left off.
#[test]
fn a_suspended_document_leaves_no_side_files_and_resumes() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    let main = d.default_branch().unwrap();
    d.commit(main, &[("tab/a", Some(b"two".as_slice()))], "edit").unwrap();
    d.suspend();
    assert!(d.is_suspended());
    assert!(!side(&path, "-wal").exists() && !side(&path, "-shm").exists(), "no side files while suspended");
    assert!(matches!(d.head(main), Err(StoreError::Suspended)));
    d.resume().unwrap();
    d.commit(main, &[("tab/a", Some(b"three".as_slice()))], "edit").unwrap();
    assert_eq!(d.read_all(d.head(main).unwrap()).unwrap()["tab/a"], b"three");
    d.suspend();
    let copy = TempDir::new();
    std::fs::copy(&path, copy.file("doc.noshape")).unwrap();
    let alone = Document::open_read_only(copy.file("doc.noshape")).unwrap();
    assert_eq!(alone.read_all(alone.head(main).unwrap()).unwrap()["tab/a"], b"three");
}

/// The documents page reads a document's details through a read-only handle (qa DOCS-SELECT-LEAVES-WAL): closing it
/// leaves no `-wal` or `-shm`, while a writer that has the file open keeps its own until it closes.
#[test]
fn a_read_only_handle_leaves_no_side_files() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    let main = d.default_branch().unwrap();
    d.commit(main, &[("tab/a", Some(b"two".as_slice()))], "edit").unwrap();
    drop(d);
    let gone = || !side(&path, "-wal").exists() && !side(&path, "-shm").exists();
    assert!(gone(), "the writer's close removed them");
    let r = Document::open_read_only(&path).unwrap();
    assert_eq!(r.read_all(r.head(main).unwrap()).unwrap()["tab/a"], b"two");
    drop(r);
    assert!(gone(), "a read-only handle's close removes what it made");
    let mut w = Document::open(&path).unwrap();
    let r = Document::open_read_only(&path).unwrap();
    let _ = r.head(main).unwrap();
    drop(r);
    w.commit(main, &[("tab/a", Some(b"three".as_slice()))], "edit").unwrap();
    assert_eq!(w.read_all(w.head(main).unwrap()).unwrap()["tab/a"], b"three", "the writer goes on");
    drop(w);
    assert!(gone());
}

/// Duplicate and Copy workspace… copy a document that is open with edits still in its log (no checkpoint yet): the
/// copy has every edit (`backup_to` reads through the log).
#[test]
fn a_copy_of_an_open_document_has_the_edits_in_its_log() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    d.keep_log();
    let main = d.default_branch().unwrap();
    d.commit(main, &[("tab/a", Some(b"in the log".as_slice()))], "edit").unwrap();
    assert!(std::fs::metadata(side(&path, "-wal")).is_ok_and(|m| m.len() > 0), "the edit is in the log");
    let reader = Document::open_read_only(&path).unwrap();
    reader.backup_to(dir.file("copy.noshape")).unwrap();
    drop(reader);
    let copy = Document::open_read_only(dir.file("copy.noshape")).unwrap();
    assert_eq!(copy.read_all(copy.head(main).unwrap()).unwrap()["tab/a"], b"in the log");
}

/// What an idle checkpoint costs (T2, timed): folding a 4 MB and a 40 MB log into the file, off the UI thread; and
/// how long a commit waits when it comes in during one.
#[test]
#[ignore = "T2: timed (wall clock)"]
fn idle_checkpoint_cost() {
    for mb in [4usize, 40] {
        let dir = TempDir::new();
        let path = dir.file("big.noshape");
        let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
        d.keep_log();
        let main = d.default_branch().unwrap();
        for k in 0..mb {
            let blob: Vec<u8> = (0..1_000_000u32).map(|i| (i.wrapping_mul(2_654_435_761).wrapping_add(k as u32) >> 13) as u8).collect();
            d.commit(main, &[(format!("tab/{k}"), Some(blob))], "edit").unwrap();
        }
        let wal = std::fs::metadata(side(&path, "-wal")).map(|m| m.len()).unwrap_or(0);
        let t = Instant::now();
        crate::document::checkpoint_truncate(&path).unwrap();
        let fold = t.elapsed();
        // A commit right as another checkpoint starts.
        for k in 0..mb {
            d.commit(main, &[(format!("tab/{k}"), Some(vec![k as u8; 1_000_000]))], "again").unwrap();
        }
        let p2 = path.clone();
        let cp = std::thread::spawn(move || {
            let t = Instant::now();
            let r = crate::document::checkpoint_truncate(&p2);
            (t.elapsed(), r.is_ok())
        });
        std::thread::sleep(Duration::from_millis(1));
        let t = Instant::now();
        d.commit(main, &[("tab/a", Some(b"during".as_slice()))], "edit").unwrap();
        let commit = t.elapsed();
        let (cp_time, cp_ok) = cp.join().unwrap();
        eprintln!("idle checkpoint {mb} MB (log {:.1} MB): fold {:.1} ms; a commit during the next checkpoint ({:.1} ms, ok {cp_ok}) took {:.1} ms", wal as f64 / 1e6, fold.as_secs_f64() * 1e3, cp_time.as_secs_f64() * 1e3, commit.as_secs_f64() * 1e3);
    }
}

#[test]
fn an_older_file_takes_a_second_workspace_of_the_same_name() {
    let dir = TempDir::new();
    let root = {
        let (doc, main) = new_doc(&dir);
        doc.head(main).unwrap()
    };
    // Files written before 11-18 refused a second live "Main" with a unique index.
    {
        let c = rusqlite::Connection::open(dir.file("doc.noshape")).unwrap();
        c.execute_batch("CREATE UNIQUE INDEX branches_live_name ON branches(name) WHERE deleted = 0").unwrap();
    }
    let mut doc = Document::open(dir.file("doc.noshape")).unwrap();
    let twin = doc.create_branch(root, "Main").unwrap();
    assert_eq!(doc.list_branches().unwrap().iter().filter(|b| b.name == "Main").count(), 2);
    assert_ne!(doc.branch_by_name("Main").unwrap().unwrap().id, twin);
}

/// A file keeps its key and its document its identity wherever it goes; a copy has another key, one Noshape made another
/// identity too.
#[test]
fn a_copy_is_another_file_and_another_document() {
    let dir = TempDir::new();
    let (path, renamed, outside, copy) = (dir.file("a.noshape"), dir.file("b.noshape"), dir.file("c.noshape"), dir.file("d.noshape"));
    Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    let id = |p: &std::path::Path| Document::open_read_only(p).unwrap().identity().unwrap().unwrap();
    let (key, of) = (crate::file_key(&path), id(&path));
    assert!(key.is_some());
    std::fs::rename(&path, &renamed).unwrap();
    assert_eq!((crate::file_key(&renamed), id(&renamed)), (key.clone(), of.clone()));
    std::fs::copy(&renamed, &outside).unwrap();
    assert_ne!(crate::file_key(&outside), key);
    assert!(crate::same_volume(&outside, &renamed));
    Document::open_read_only(&renamed).unwrap().backup_to(&copy).unwrap();
    assert_ne!(id(&copy), of);
    assert_eq!(crate::file_key(&path), None);
}

/// A document file copied or renamed in Finder or Explorer is named after its file; one renamed in Noshape keeps the
/// characters its file name can't hold (lead P0 11-22: "Mac mini M6 Fan Hat - Copy" showed the original's name).
#[test]
fn a_document_copied_or_renamed_outside_is_named_after_its_file() {
    let dir = TempDir::new();
    let path = dir.file("Fan Hat.noshape");
    let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    d.set_name("Fan Hat").unwrap();
    drop(d);
    let copy = dir.file("Fan Hat - Copy.noshape");
    std::fs::copy(&path, &copy).unwrap();
    assert_eq!(Document::open_read_only(&copy).unwrap().meta().unwrap().name, "Fan Hat - Copy");
    assert_eq!(Document::open_read_only(&path).unwrap().meta().unwrap().name, "Fan Hat");
    let renamed = dir.file("Fan Hat v2.noshape");
    std::fs::rename(&copy, &renamed).unwrap();
    assert_eq!(Document::open(&renamed).unwrap().meta().unwrap().name, "Fan Hat v2");
    // Noshape's own copy beside another "Fan Hat" keeps its name, as live's documents can share one.
    let second = dir.file("Fan Hat 2.noshape");
    std::fs::copy(&path, &second).unwrap();
    assert_eq!(Document::open_read_only(&second).unwrap().meta().unwrap().name, "Fan Hat");
    let mut d = Document::open(&path).unwrap();
    d.set_name("Fan: Hat").unwrap();
    drop(d);
    let colon = dir.file("Fan- Hat.noshape");
    std::fs::rename(&path, &colon).unwrap();
    assert_eq!(Document::open_read_only(&colon).unwrap().meta().unwrap().name, "Fan: Hat");
    // Renamed in Noshape (the navbar: the file keeps its name), then copied in Finder: the copy is its file's.
    let mut d = Document::open(&colon).unwrap();
    d.set_name("Brim").unwrap();
    assert_eq!(d.meta().unwrap().name, "Brim");
    drop(d);
    let brim_copy = dir.file("Fan- Hat copy.noshape");
    std::fs::copy(&colon, &brim_copy).unwrap();
    assert_eq!(Document::open_read_only(&brim_copy).unwrap().meta().unwrap().name, "Fan- Hat copy");
    assert_eq!(Document::open_read_only(&colon).unwrap().meta().unwrap().name, "Brim");
    for f in [&renamed, &colon, &second, &brim_copy] {
        assert!(!side(f, "-wal").exists() && !side(f, "-shm").exists(), "{} left side files", f.display());
    }
}

/// A document left with its log (a crash, a quit that didn't close it): `fold_log` puts the log's edits into the
/// file and removes the -wal and -shm, so a Finder copy of the file alone has them; an open document is left alone.
#[test]
fn a_leftover_log_is_folded_into_its_document() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let mut d = Document::create(&path, &[("tab/a", b"one".as_slice())]).unwrap();
    d.keep_log();
    let main = d.default_branch().unwrap();
    d.commit(main, &[("tab/a", Some(b"in the log".as_slice()))], "edit").unwrap();
    assert!(std::fs::metadata(side(&path, "-wal")).is_ok_and(|m| m.len() > 0), "the edit is in the log");
    // The files as a crash leaves them, under a name nothing has open.
    let left = dir.file("left.noshape");
    for s in ["", "-wal", "-shm"] {
        std::fs::copy(side(&path, s), side(&left, s)).unwrap();
    }
    fold_log(&path).unwrap();
    assert!(std::fs::metadata(side(&path, "-wal")).is_ok_and(|m| m.len() > 0), "open: left alone");
    drop(d);
    fold_log(&left).unwrap();
    assert!(!side(&left, "-wal").exists() && !side(&left, "-shm").exists(), "the side files are gone");
    let copy = dir.file("copy.noshape");
    std::fs::copy(&left, &copy).unwrap();
    let alone = Document::open_read_only(&copy).unwrap();
    assert_eq!(alone.read_all(alone.head(main).unwrap()).unwrap()["tab/a"], b"in the log");
}

#[test]
fn journal_mode_follows_the_volume() {
    let local = Volume::Local.journal_settings();
    assert_eq!((local.journal_mode, local.locking_mode, local.synchronous), ("WAL", None, "NORMAL"));
    let network = Volume::Network("//nas/projects".into()).journal_settings();
    assert_eq!((network.journal_mode, network.locking_mode, network.synchronous), ("DELETE", Some("EXCLUSIVE"), "FULL"));
    let dir = TempDir::new();
    assert_eq!(volume_of(&dir.file("doc.noshape")), Volume::Local);
}

/// A document on a network drive (forced): no -wal or -shm beside it, the rollback journal in its header, every
/// commit there after it is closed and opened again.
#[test]
fn network_drive_document_keeps_no_log() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    force_volume(&path, Some(Volume::Network("//nas/projects".into())));
    let (mut doc, main) = new_doc(&dir);
    doc.commit(main, &[set("tab/a", b"a-v2")], "Edit").unwrap();
    assert!(side_files_of(&path).iter().all(|f| !f.exists()), "network drive: no -wal / -shm");
    // A reader of this process isn't kept out by the writer's lock.
    let reader = Document::open_read_only(&path).unwrap();
    assert_eq!(read(&reader, reader.head(main).unwrap(), "tab/a").as_deref(), Some("a-v2"));
    drop(reader);
    drop(doc);
    let c = rusqlite::Connection::open(&path).unwrap();
    let mode: String = c.query_row("PRAGMA journal_mode", [], |r| r.get(0)).unwrap();
    assert_eq!(mode, "delete");
    drop(c);
    doc = Document::open(&path).unwrap();
    assert_eq!(read(&doc, doc.head(main).unwrap(), "tab/a").as_deref(), Some("a-v2"));
    force_volume(&path, None);
}

/// A second opener of a document on a network drive is told plainly that another computer has it.
#[test]
fn network_drive_document_opens_on_one_computer() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    force_volume(&path, Some(Volume::Network("//nas/projects".into())));
    let (doc, _) = new_doc(&dir);
    let err = Document::open(&path).unwrap_err();
    assert!(matches!(err, StoreError::OpenElsewhere), "{err:?}");
    assert_eq!(err.to_string(), "This document is open on another computer.");
    drop(doc);
    Document::open(&path).unwrap();
    force_volume(&path, None);
}

/// A document saved locally (WAL, a log beside it) and then opened from a network drive: read without its -shm,
/// turned to the rollback journal, nothing lost.
#[test]
fn local_document_opens_from_a_network_drive() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let (mut doc, main) = new_doc(&dir);
    doc.keep_log();
    doc.commit(main, &[set("tab/a", b"in the log")], "Edit").unwrap();
    let copy = dir.file("copy.noshape");
    for (from, to) in side_files_of(&path).into_iter().chain([path.clone()]).zip(side_files_of(&copy).into_iter().chain([copy.clone()])) {
        if from.exists() {
            std::fs::copy(&from, &to).unwrap();
        }
    }
    drop(doc);
    let [_, shm] = side_files_of(&copy);
    let _ = std::fs::remove_file(&shm);
    force_volume(&copy, Some(Volume::Network("Z:".into())));
    let net = Document::open(&copy).unwrap();
    assert_eq!(read(&net, net.head(main).unwrap(), "tab/a").as_deref(), Some("in the log"));
    assert!(!shm.exists());
    force_volume(&copy, None);
}

/// This process's reader of a document on a network drive reads through its writer's connection: a read while
/// another thread commits sees the state before the commit or after it, never a mix, and the latest commit at once.
#[test]
fn network_drive_reads_never_run_through_a_commit() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    force_volume(&path, Some(Volume::Network("//nas/projects".into())));
    let (mut doc, main) = new_doc(&dir);
    // Big enough that a commit writes many pages; both values start with the same 8 bytes in every commit.
    let value = |i: u32| format!("v{i:07}").into_bytes().into_iter().chain((0..200_000u32).map(|k| (k * 7 + i) as u8)).collect::<Vec<u8>>();
    doc.commit(main, &[set("tab/a", &value(0)), set("tab/b", &value(0))], "Edit").unwrap();
    let reader = Document::open_read_only(&path).unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let reading = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            let mut reads = 0;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                let all = reader.read_all(reader.head(main).unwrap()).unwrap();
                assert_eq!(all["tab/a"][..8], all["tab/b"][..8], "a commit half seen");
                reads += 1;
            }
            (reader, reads)
        })
    };
    let mut last = None;
    for i in 1..40 {
        let v = value(i);
        last = Some(doc.commit(main, &[set("tab/a", &v), set("tab/b", &v)], "Edit").unwrap());
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let (reader, reads) = reading.join().unwrap();
    assert!(reads > 0);
    assert_eq!(Some(reader.head(main).unwrap()), last, "the reader sees the last commit");
    force_volume(&path, None);
}

#[test]
fn network_drive_errors_name_the_drive() {
    let drive = Volume::Network("//nas/projects".into());
    let failure = |code| StoreError::Sqlite(rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None));
    let msg = crate::document::on_volume(failure(rusqlite::ffi::SQLITE_CANTOPEN), &drive).to_string();
    assert_eq!(msg, "The document couldn't be opened from the network drive //nas/projects: the file can't be opened there.");
    assert!(matches!(crate::document::on_volume(failure(rusqlite::ffi::SQLITE_BUSY), &drive), StoreError::OpenElsewhere));
    // A local disk's errors stay as they are.
    assert!(matches!(crate::document::on_volume(failure(rusqlite::ffi::SQLITE_CANTOPEN), &Volume::Local), StoreError::Sqlite(_)));
}

fn side_files_of(path: &Path) -> [PathBuf; 2] {
    ["-wal", "-shm"].map(|s| PathBuf::from(format!("{}{s}", path.display())))
}

/// 3 MB that don't compress, as an older build's display row.
fn old_display() -> Vec<u8> {
    let mut x = 0x9E37_79B9u32;
    std::iter::repeat_with(|| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x.to_le_bytes()
    })
    .take(3 << 18)
    .flatten()
    .collect()
}

/// A document as an older build left it: an edit, a version, a thumbnail and two displays (user 01-01: 8 MB of
/// document, 82 MB of file); closed, and its size.
fn document_with_old_displays(path: &Path) -> (BranchId, u64) {
    let mut d = Document::create(path, &[("tab/a", b"one".as_slice())]).unwrap();
    let main = d.default_branch().unwrap();
    d.create_version(d.head(main).unwrap(), "V1", "").unwrap();
    d.commit(main, &[set("tab/a", b"two")], "edit").unwrap();
    d.set_thumbnail(Some(b"png")).unwrap();
    drop(d);
    let conn = rusqlite::Connection::open(path).unwrap();
    for tag in ["ab12", "ab12-coarse"] {
        conn.execute("INSERT INTO meta (key, value) VALUES (?1, ?2)", rusqlite::params![format!("display:{tag}"), old_display()]).unwrap();
    }
    drop(conn);
    let size = std::fs::metadata(path).unwrap().len();
    assert!(size > 6 << 20, "{size}");
    (main, size)
}

/// Nothing but the displays is gone: every edit, the version, the thumbnail.
fn is_whole_without_displays(d: &Document, main: BranchId, edits: usize) {
    assert!(d.meta_with_prefix("display:").unwrap().is_empty());
    assert_eq!(d.meta().unwrap().thumbnail.as_deref(), Some(b"png".as_slice()));
    let v = d.list_versions().unwrap().into_iter().find(|v| v.name == "V1").unwrap();
    assert_eq!(read(d, v.microversion, "tab/a").as_deref(), Some("one"));
    let history = d.history(main).unwrap();
    assert_eq!(history.len(), 1 + edits);
    for m in &history {
        d.read_all(m.id).unwrap();
    }
    let ok: String = rusqlite::Connection::open(d.path()).unwrap().query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
    assert_eq!(ok, "ok");
}

/// The displays older builds kept in a document go at its next save and the file shrinks; opening and reading it
/// alone leaves the file as it is.
#[test]
fn a_save_takes_old_displays_out_and_gives_the_room_back() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let (main, size) = document_with_old_displays(&path);
    let before = std::fs::read(&path).unwrap();
    let d = Document::open(&path).unwrap();
    d.read_all(d.head(main).unwrap()).unwrap();
    drop(d);
    assert!(std::fs::read(&path).unwrap() == before, "only opened: untouched");
    let mut d = Document::open(&path).unwrap();
    d.keep_log();
    d.commit(main, &[set("tab/a", b"three")], "edit").unwrap();
    drop(d);
    let after = std::fs::metadata(&path).unwrap().len();
    assert!(after < size / 20, "{size} -> {after}");
    assert!(side_files_of(&path).iter().all(|f| !f.exists()));
    is_whole_without_displays(&Document::open(&path).unwrap(), main, 2);
}

/// The same while the document stays open, once it has been idle a moment.
#[test]
fn an_idle_open_document_gives_the_room_back() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let (main, size) = document_with_old_displays(&path);
    let mut d = Document::open(&path).unwrap();
    d.commit(main, &[set("tab/a", b"three")], "edit").unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while std::fs::metadata(&path).unwrap().len() > size / 20 {
        assert!(Instant::now() < deadline, "still {} of {size}", std::fs::metadata(&path).unwrap().len());
        std::thread::sleep(Duration::from_millis(50));
    }
    is_whole_without_displays(&d, main, 2);
    d.commit(main, &[set("tab/a", b"four")], "edit").unwrap();
    is_whole_without_displays(&d, main, 3);
}

/// A copy (Save as, Duplicate) has no displays, and the original keeps its file.
#[test]
fn a_copy_leaves_old_displays_behind() {
    let dir = TempDir::new();
    let (path, copy) = (dir.file("doc.noshape"), dir.file("copy.noshape"));
    let (main, size) = document_with_old_displays(&path);
    Document::open_read_only(&path).unwrap().backup_to(&copy).unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().len(), size);
    assert!(std::fs::metadata(&copy).unwrap().len() < size / 20);
    assert!(side_files_of(&copy).iter().all(|f| !f.exists()));
    is_whole_without_displays(&Document::open(&copy).unwrap(), main, 1);
}

/// An edit never waits for the file to be rewritten: it stops that, and the next save does it.
#[test]
fn a_write_stops_the_rewrite() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let (main, size) = document_with_old_displays(&path);
    let tidying = crate::tidy::Tidying::default();
    let conn = connect(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
    conn.execute("DELETE FROM meta WHERE key LIKE 'display:%'", []).unwrap();
    let stopped = tidying.announce(&conn);
    std::thread::scope(|s| {
        let write = s.spawn(|| tidying.stop());
        while !stopped.load(std::sync::atomic::Ordering::Acquire) {
            std::thread::yield_now();
        }
        assert!(!write.is_finished(), "the write waits until the file is free");
        tidying.rewrite(&conn, &stopped).unwrap();
    });
    let free: i64 = conn.pragma_query_value(None, "freelist_count", |r| r.get(0)).unwrap();
    assert!(free > 0, "not rewritten");
    drop(conn);
    tidying.stop();
    tidying.run(&path).unwrap();
    assert!(std::fs::metadata(&path).unwrap().len() < size / 20);
    is_whole_without_displays(&Document::open(&path).unwrap(), main, 1);
}
