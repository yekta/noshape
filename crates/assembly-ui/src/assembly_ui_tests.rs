//! UI tests of the Assembly view on GPUI's test platform (docs/TESTS.md "UI
//! keystroke tests"): the real view in a test window over a document made
//! through the agent API, the GPU a no-op stand-in.

use super::AssemblyView;
use crate::assembly_scene::{Highlights, ManipHandle};
use crate::doc_model::DocModel;
use crate::gpu::Gpu;
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Focusable as _, Point, TestAppContext, WindowBounds, WindowOptions, px, size};
use noshape_model::assembly::{InstanceId, MateConnectorRef, MateType};
use noshape_model::reference::{Inference, Reference};
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value
}

/// A block (Part 1 <1>), a pin (Part 2 <1>) and a Linear pattern 1 of the
/// pin (its copy Part 2 <2>), in Assembly 1 of a test window.
fn pattern_assembly(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let path = pattern_document(cx, name);
    open_assembly(cx, &path)
}

/// [`pattern_assembly`]'s document.
fn pattern_document(cx: &mut TestAppContext, name: &str) -> std::path::PathBuf {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-asm-ui-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }, { "tool": "circle", "points": [[70, 10], [75, 10]] }] }));
        let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let e = call(&mut ctx, "assembly_entities", json!({ "instance": "Part 1 <1>", "kind": "edges", "direction": [1, 0, 0] }))["edges"][0]["id"].clone();
        call(&mut ctx, "assembly_pattern", json!({ "kind": "linear", "seeds": ["Part 2 <1>"], "direction": { "instance": "Part 1 <1>", "entity": e }, "distance": "30 mm" }));
    }
    path
}

/// Assembly 1 of the document at `path` in a test window, evaluated.
fn open_assembly(cx: &mut TestAppContext, path: &std::path::Path) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let session = crate::session::Session::open(path).unwrap();
    let asm = |t: &&noshape_model::document::Tab| matches!(t.content, noshape_model::TabContent::Assembly(_));
    let tab = session.doc.tabs.iter().filter(asm).find(|t| t.name == "Assembly 1").or_else(|| session.doc.tabs.iter().find(asm)).unwrap().id;
    let gpu = Gpu::headless().unwrap();
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| test_view(doc, tab, gpu, window, cx));
            view = Some(v.clone());
            v
        })
        .unwrap();
        (w, view.unwrap())
    });
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    // The evaluation runs in the background after a short timer.
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    (window, view)
}

/// The assembly of a test window: its presses quick, as the test's events mean them however loaded the runner (Windows
/// CI par-test: 4 test processes on 4 cores, a software GPU, a release handled late).
pub(super) fn test_view(doc: Entity<DocModel>, tab: noshape_model::document::TabId, gpu: Gpu, window: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<AssemblyView>) -> AssemblyView {
    let v = AssemblyView::new(doc, tab, gpu, window, cx);
    v.viewport.update(cx, |vp, _| vp.quick_presses = true);
    v
}

/// The workspace's drawing of an assembly tab: the view, and its front layer (the left dialogs) over it.
pub(super) struct FrontHost {
    pub(super) view: Entity<AssemblyView>,
    pub(super) front: gpui_kit::AnyView,
}

impl gpui_kit::Render for FrontHost {
    fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        use gpui_kit::{InteractiveElement as _, ParentElement as _, Styled as _};
        // (The app's window: its keys, Escape among them, are the Workspace's.)
        gpui_kit::div().key_context("Workspace").relative().size_full().child(self.view.clone()).child(gpui_kit::div().absolute().top(px(crate::ui::toolbar_h())).left_0().right_0().bottom_0().child(self.front.clone()))
    }
}

/// [`open_assembly`] with the front layer drawn, so the left dialogs can be clicked.
fn open_assembly_with_front(cx: &mut TestAppContext, path: &std::path::Path) -> (AnyWindowHandle, Entity<AssemblyView>) {
    open_tab_with_front(cx, path, "Assembly 1")
}

/// [`open_assembly_with_front`] on the assembly `name` (else the first).
fn open_tab_with_front(cx: &mut TestAppContext, path: &std::path::Path, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let session = crate::session::Session::open(path).unwrap();
    let asm = |t: &&noshape_model::document::Tab| matches!(t.content, noshape_model::TabContent::Assembly(_));
    let tab = session.doc.tabs.iter().filter(asm).find(|t| t.name == name).or_else(|| session.doc.tabs.iter().find(asm)).unwrap().id;
    let gpu = Gpu::headless().unwrap();
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        let (w, _) = crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| test_view(doc, tab, gpu, window, cx));
            let front = v.update(cx, |v, cx| v.front_host(cx).0);
            view = Some(v.clone());
            cx.new(|_| FrontHost { view: v, front })
        })
        .unwrap();
        (w, view.unwrap())
    });
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    (window, view)
}

/// A block (Part 1) and a pin (Part 2) in "Sub", whose instance "Sub <1>"
/// is Assembly 1's only instance.
fn sub_assembly(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>) {
    sub_assembly_with(cx, name, |_| {})
}

/// [`sub_assembly`], then `more` on its document.
fn sub_assembly_with(cx: &mut TestAppContext, name: &str, more: impl FnOnce(&mut Ctx)) -> (AnyWindowHandle, Entity<AssemblyView>) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-asm-ui-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }, { "tool": "circle", "points": [[70, 10], [75, 10]] }] }));
        let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "tab_create", json!({ "kind": "assembly", "name": "Sub" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 2" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Sub" }));
        more(&mut ctx);
    }
    open_assembly(cx, &path)
}

/// Live hm1226-nplock2: a lock follows its named position through a rename (the submenu shows the new name, ticked);
/// with the position deleted its row is gone and Unlock stays.
#[gpui::test]
fn a_lock_follows_its_named_position_through_a_rename(cx: &mut TestAppContext) {
    let (_window, view) = sub_assembly_with(cx, "sub-lock-rename", |ctx| {
        for name in ["Open", "Shut"] {
            call(ctx, "assembly_named_position", json!({ "tab": "Sub", "action": "add", "name": name }));
        }
        call(ctx, "assembly_lock", json!({ "tab": "Assembly 1", "instance": "Sub <1>", "lock": "Shut" }));
        call(ctx, "assembly_named_position", json!({ "tab": "Sub", "action": "rename", "position": "Shut", "name": "77" }));
        call(ctx, "assembly_named_position", json!({ "tab": "Sub", "action": "add", "name": "Shut" }));
    });
    let rows = |v: &AssemblyView, cx: &gpui_kit::App| {
        let id = instance(v, "Sub <1>", cx);
        let mut out = Vec::new();
        for e in v.instance_menu(id, false, cx) {
            match e {
                super::behaviors::MenuEntry::Item { label, .. } if label == "Unlock" => out.push(label),
                super::behaviors::MenuEntry::Sub { label, children } if label.starts_with("Lock/follow") => out.extend(children.iter().filter_map(|c| match c {
                    super::behaviors::MenuEntry::Item { label, .. } => Some(label.clone()),
                    _ => None,
                })),
                _ => {}
            }
        }
        out
    };
    let tip = |v: &AssemblyView, cx: &gpui_kit::App| {
        let id = instance(v, "Sub <1>", cx);
        v.lock_tip(id, &v.assembly(cx).unwrap().instance(id).unwrap().lock, cx)
    };
    cx.update(|cx| {
        assert_eq!(rows(view.read(cx), cx), ["Unlock", "Lock current position", "Sub Open", "✓ Sub 77", "Sub Shut"]);
        assert_eq!(tip(view.read(cx), cx), "Locked at named position 77");
    });
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.edit_doc("Delete named position : 77", cx, |doc, _| {
                let sub = doc.tabs.iter().find(|t| t.name == "Sub").unwrap().id;
                if let Some(noshape_model::document::TabContent::Assembly(a)) = doc.tab_mut(sub).map(|t| &mut t.content) {
                    a.named_positions.retain(|p| p.name != "77");
                }
            });
            assert_eq!(rows(v, cx), ["Unlock", "Lock current position", "Sub Open", "Sub Shut"]);
            assert_eq!(tip(v, cx), "Named position not found.");
        })
    });
}

/// Live (behaviours "DOF display"; qa IMP-ASM-ROW-ICON, an imported assembly of subassemblies): "Has degrees of
/// freedom" shows on an unmated top-level part's row, never on a subassembly's, even with no mates.
#[gpui::test]
fn an_unmated_subassembly_row_has_no_dof_glyph(cx: &mut TestAppContext) {
    let (_window, view) = sub_assembly_with(cx, "sub-dof", |ctx| {
        call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1" }));
    });
    for _ in 0..600 {
        if cx.update(|cx| view.read(cx).ui.real_result_in) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    cx.update(|cx| {
        let v = view.read(cx);
        let glyph = |name: &str| {
            let n = v.result.nodes.iter().find(|n| n.name == name).unwrap_or_else(|| panic!("no {name}"));
            assert!(n.dof.is_some_and(|d| d > 0), "{name} is free: {:?}", n.dof);
            super::shows_dof_glyph(n.kind, n.dof, n.fixed)
        };
        assert!(glyph("Part 1 <1>"), "the loose part shows Has degrees of freedom");
        assert!(!glyph("Sub <1>"), "no glyph on the subassembly's row");
    });
}

fn instance(v: &AssemblyView, name: &str, cx: &gpui_kit::App) -> InstanceId {
    v.assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == name)).unwrap_or_else(|| panic!("no {name}")).id
}

/// Live 1681: in the Group dialog a pick on a pattern's copy is taken as its
/// pattern ("Linear pattern 1", no message); a second pick on it takes the
/// pattern out again; ✓ with only the pattern makes Group 1 of it, and
/// editing it shows the pattern again.
#[gpui::test]
fn a_group_takes_a_pattern_copy_as_its_pattern(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "group-pattern");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (seed, copy) = (instance(v, "Part 2 <1>", cx), instance(v, "Part 2 <2>", cx));
            let pat = v.assembly(cx).unwrap().patterns[0].id;
            v.selected.clear();
            v.create_group(cx);
            v.toggle_group_member(seed, cx);
            v.toggle_group_member(copy, cx);
            assert_eq!(v.ui.group.as_ref().map(|g| g.1.clone()), Some(vec![seed]));
            assert_eq!(v.ui.group_patterns, vec![pat]);
            v.toggle_group_member(copy, cx);
            assert!(v.ui.group_patterns.is_empty());
            v.toggle_group_member(copy, cx);
            v.toggle_group_member(seed, cx);
            v.accept_group(cx);
            assert!(v.ui.group.is_none() && v.message.is_none(), "{:?}", v.message);
            let g = v.assembly(cx).unwrap().groups[0].clone();
            assert_eq!((g.name.as_str(), g.instances.len(), g.patterns.clone()), ("Group 1", 0, vec![pat]));
            v.open_group(Some(g.id), g.instances, g.patterns, cx);
            assert_eq!(v.ui.group_patterns, vec![pat]);
        });
    })
    .unwrap();
}

/// An implicit connector at the centroid of the top (+Z) or bottom (−Z)
/// face of an instance's part.
fn face_connector(v: &AssemblyView, name: &str, up: bool, cx: &gpui_kit::App) -> MateConnectorRef {
    let id = instance(v, name, cx);
    let occ = v.result.occurrences.iter().find(|o| o.top() == id).unwrap_or_else(|| panic!("{name} not evaluated"));
    let body = occ.context.body(&occ.body).unwrap();
    let side = if up { 1.0 } else { -1.0 };
    let k = body.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().z * side > 0.99)).unwrap();
    MateConnectorRef::on(id, Vec::new(), Reference::Implicit { on: Box::new(occ.face_refs[k].clone()), inference: Inference::Centroid })
}

/// A new mate's second pick fills the dialog and puts up the heads-up ✓
/// (it stopped when the last field started keeping the focus, 10-31: the
/// dialog then still awaits picks, so "complete" is its own test).
#[gpui::test]
fn a_mate_gets_its_heads_up_check_after_the_second_pick(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mate-hud");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.deliver_connector(a, w, cx);
            assert!(v.mate.as_ref().is_some_and(|s| s.hud.is_none() && !s.dialog.read(cx).connectors_complete()));
            v.deliver_connector(b, w, cx);
            let s = v.mate.as_ref().unwrap();
            assert!(s.dialog.read(cx).connectors_complete() && s.hud.is_some());
        });
    })
    .unwrap();
}

/// The mate toolbar's buttons keep their whole width beside the mate's type.
#[gpui::test]
fn the_mate_toolbars_buttons_are_never_squeezed(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_mate_toolbars_buttons_are_never_squeezed", crate::theme::set_dark).is_some() {
        return;
    }
    let path = pattern_document(cx, "mate-hud-wide");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Cylindrical, w, cx);
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let bounds = |cx: &mut TestAppContext, s: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(s).unwrap_or_else(|| panic!("{s} not drawn"));
    let bar = bounds(cx, "mate-hud");
    for s in ["mate-hud-flip", "mate-hud-reorient", "mate-hud-solve", "mate-hud-ok", "mate-hud-cancel"] {
        let b = bounds(cx, s);
        assert!(b.right() <= bar.right(), "{s} inside the toolbar: {b:?} in {bar:?}");
        assert!(b.size.width >= b.size.height, "{s} is squeezed: {b:?}");
    }
}

/// Live asm371-chip-x-repick: a new Fastened with both connectors, one chip's × keeps ✓ enabled; a repick on the
/// other connector's instance leaves it enabled and ✓ makes the mate in error.
#[gpui::test]
fn a_complete_new_mate_keeps_its_check_after_a_chip_x(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mate-chip-x");
    let ok = |v: &AssemblyView, cx: &gpui_kit::App| v.ui_state(cx)["dialog"]["ok"].clone();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", true, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            assert_eq!(ok(v, cx), json!("disabled"), "one pick");
            v.deliver_connector(b, w, cx);
            let dialog = v.mate.as_ref().unwrap().dialog.clone();
            dialog.update(cx, |d, cx| d.clear_slot(0, cx));
            assert_eq!(ok(v, cx), json!("enabled"), "after the ×");
            v.deliver_connector(face_connector(v, "Part 1 <1>", false, cx), w, cx);
            assert!(dialog.read(cx).same_instance() && !dialog.read(cx).accept_pale(cx));
            assert_eq!(ok(v, cx), json!("enabled"), "both on Part 1");
            v.accept_mate(w, cx);
            assert!(v.mate.is_none(), "✓ closes the dialog");
            assert_eq!(v.assembly(cx).unwrap().mates.len(), 1);
        });
    })
    .unwrap();
}

/// Live mistake-asm-spline-mate-same-part s7: a new Fastened with both connectors on one part, its row hovered while
/// the dialog is open: the error, then "(Hidden)" and the mate's rows, as a saved mate's.
#[gpui::test]
fn a_new_mates_tooltip_in_error_is_a_saved_mates(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "new-mate-tip");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            for top in [true, false] {
                v.deliver_connector(face_connector(v, "Part 1 <1>", top, cx), w, cx);
            }
            assert!(v.mate.as_ref().unwrap().dialog.read(cx).same_instance());
        });
    })
    .unwrap();
    draw(cx, window);
    crate::ui_script::clear_tooltip();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("mate-row Fastened 1").expect("Fastened 1's row");
    vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(1500));
    draw(cx, window);
    let tip = crate::ui_script::shown_tooltip().unwrap_or_default();
    let words: Vec<&str> = tip.split_whitespace().collect();
    assert_eq!(words.join(" "), "Fastened 1 has error: Mate connectors are on same instance. (Hidden) Fastened Offset");
}

/// Live asm371-chip-x-repick s8: the × on one chip of a new Fastened's two leaves the moved part at its preview pose;
/// ✗ then puts it back.
#[gpui::test]
fn a_chip_x_leaves_the_mates_preview_pose(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mate-chip-x-pose");
    let poses = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].as_array().unwrap().iter().map(|i| i["transform"].clone()).collect::<Vec<_>>())
    };
    let before = poses(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        })
    })
    .unwrap();
    let preview = poses(cx);
    assert_ne!(preview, before, "the preview moves a part");
    let dialog = cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.clone());
    dialog.update(cx, |d, cx| d.clear_slot(0, cx));
    assert_eq!(poses(cx), preview, "after the ×: where the preview had it");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_mate(w, cx))).unwrap();
    assert_eq!(poses(cx), before, "✗ puts it back");
}

/// Live B373 hs373-asm-preselected: the pin clicked, then Fastened opened: the selection goes (0) and the dialog opens
/// empty, the instance not taken as a pick.
#[gpui::test]
fn a_new_mate_drops_the_selection(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mate-drops-selection");
    let got = cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 2 <1>", cx);
            let face = v.result.occurrences.iter().find(|o| o.top() == id).unwrap().face_refs[0].clone();
            v.selected = vec![id];
            v.ui.entity_sel = vec![(vec![id], face)];
            v.start_mate(MateType::Fastened, w, cx);
            (v.selected.len(), v.ui.entity_sel.len(), v.mate.as_ref().is_some_and(|s| !s.dialog.read(cx).connectors_complete()))
        })
    })
    .unwrap();
    assert_eq!(got, (0, 0, true), "(instances selected, entities selected, the dialog open and awaiting picks)");
}
/// Live asm-fastened-two-faces / mistake-asm-fastened-same-instance (ASM-FASTENED-SAME-INSTANCE-FLIP): two top faces of
/// two parts turn the flip icon to `-opposite`; both connectors on one instance leave it as before the picks.
#[gpui::test]
fn a_same_instance_fastened_leaves_the_flip_icon_unturned(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mate-flip-same");
    let flip_shown = |v: &AssemblyView, cx: &gpui_kit::App| v.mate.as_ref().unwrap().dialog.read(cx).ui_fields(cx).iter().find(|f| f["kind"] == "toggle").map(|f| f["checked"].clone());
    for (other, top, want) in [("Part 1 <1>", true, false), ("Part 2 <1>", false, true)] {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.start_mate(MateType::Fastened, w, cx);
                let (a, b) = (face_connector(v, "Part 2 <1>", true, cx), face_connector(v, other, top, cx));
                v.deliver_connector(a, w, cx);
                assert_eq!(flip_shown(v, cx), Some(json!(true)), "one pick");
                v.deliver_connector(b, w, cx);
                assert_eq!(flip_shown(v, cx), Some(json!(want)), "{other}");
                v.close_mate(w, cx);
            })
        })
        .unwrap();
    }
}

/// Live asm-everyday-1125: one undo after a Fastened mate's ✓ takes the mate and the move it made (the part goes back
/// where it was); redo brings both back.
#[gpui::test]
fn undoing_a_fastened_mate_takes_its_move_back_too(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mate-undo-move");
    let placements = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let mut p: Vec<_> = v.assembly(cx).unwrap().instances.iter().map(|i| (i.id, i.placement)).collect();
        p.sort_by_key(|(id, _)| *id);
        p
    });
    let mates = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).map_or(0, |a| a.mates.len()));
    let (before, n) = (placements(cx), mates(cx));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let (a, b) = (face_connector(v, "Part 1 <1>", false, cx), face_connector(v, "Part 2 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, window);
    let after = placements(cx);
    assert_eq!(mates(cx), n + 1);
    assert_ne!(after, before, "the mate moved a part");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    doc.update(cx, |d, cx| d.undo(cx));
    cx.run_until_parked();
    draw(cx, window);
    assert_eq!((mates(cx), placements(cx)), (n, before.clone()), "one undo: the mate and its move");
    doc.update(cx, |d, cx| d.redo(cx));
    cx.run_until_parked();
    draw(cx, window);
    assert_eq!((mates(cx), placements(cx)), (n + 1, after), "redo: both back");
}

/// A menu as its labels: "—" for a separator, "Label ▸" for a submenu;
/// separators collapse as `fill_menu` draws them.
fn labels(entries: &[super::MenuEntry]) -> Vec<String> {
    use super::MenuEntry;
    let mut out: Vec<String> = Vec::new();
    for e in entries {
        let l = match e {
            MenuEntry::Item { label, .. } => label.clone(),
            MenuEntry::Sub { label, .. } => format!("{label} ▸"),
            MenuEntry::Sep if out.last().is_none_or(|l| l == "—") => continue,
            MenuEntry::Sep => "—".into(),
        };
        out.push(l);
    }
    while out.last().is_some_and(|l| l == "—") {
        out.pop();
    }
    out
}

/// Live's menus (dom/context-menus-assembly.txt, behaviours 1222) for a
/// part instance in the list and in the graphics and for the top row, less
/// "Add comment" (collaboration, cloud) and the separator it sits between.
#[gpui::test]
fn the_instance_and_top_row_menus_are_lives(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "menus");
    let sep = "—";
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let p1 = instance(v, "Part 1 <1>", cx);
            v.selected.clear();
            // rmb-asm-list-instance.
            assert_eq!(
                labels(&v.instance_menu(p1, false, cx)),
                [
                    "Properties…", "Instance properties…", sep,
                    "Hide", "Hide other instances", "Hide all instances", "Show center of mass", "Isolate…", "Make transparent…", "Suppress", "Dynamic suppression ▸", "Fix", "Use best available tessellation", sep,
                    "Edit in context", "Add mate connector to instance origin…", "Replace instances…", "Switch to Part Studio 1", sep,
                    "Copy Part 1 <1>", sep,
                    "Move to new subassembly", "Change to version…", "Export…", "Where used…", sep,
                    "Zoom to selection", sep,
                    "Create Drawing of Part 1…", sep,
                    "Add selection to folder…", "Create empty subassembly", sep,
                    "Delete",
                ]
            );
            // Its instance selected (live cfg29-asm-change-configuration).
            v.selected = vec![p1];
            let selected = labels(&v.instance_menu(p1, false, cx));
            assert_eq!(selected[selected.len() - 4..], ["Create empty subassembly", "Clear selection", sep, "Delete"]);
            v.selected.clear();
            // rmb-asm-two-instances-selected (one instance, nothing selected
            // before; "View normal to" needs a face under the pointer).
            assert_eq!(
                labels(&v.instance_menu(p1, true, cx)),
                [
                    "Hide", "Hide other instances", "Hide all instances", "Show center of mass", "Isolate…", "Make transparent…", "Section view…", "Suppress Part 1 <1>", "Fix", "Use best available tessellation", sep,
                    "Copy Part 1 <1>", sep,
                    "Create Drawing of Part 1…", "Create Drawing of Assembly 1…", "Export…", sep,
                    "Edit in context", "Find in instance list", "Add mate connector to instance origin…", "Replace Part 1 <1>…", "Switch to Part Studio 1", "Where used for Part 1…", sep,
                    "Select other…", sep,
                    "Zoom to fit", "Zoom to selection", sep,
                    "Delete Part 1 <1>",
                ]
            );
            // rmb-asm-list-top-assembly; Where used… after Export… (live revtools-1121, workflows off: no Release… or
            // Revision history…).
            assert_eq!(
                labels(&v.assembly_menu(cx)),
                [
                    "Properties…", "Show instance list properties", sep,
                    "Rename", "Show center of mass", "Check interference…", sep,
                    "Create Drawing of Assembly 1…", "Add exploded view…", sep,
                    "Export…", "Where used…", sep,
                    "Expand all", "Collapse all",
                ]
            );
            // A suppressed instance's row (live asm-everyday-1125, less "Create task…" and "Add comment"): Unsuppress, and
            // no center of mass, Isolate, Make transparent, Edit in context, Replace, Export or Zoom to selection.
            v.edit("Suppress", cx, |a| a.instances.iter_mut().filter(|i| i.id == p1).for_each(|i| i.suppressed = true));
            assert_eq!(
                labels(&v.instance_menu(p1, false, cx)),
                [
                    "Properties…", "Instance properties…", sep,
                    "Hide", "Hide other instances", "Hide all instances", "Unsuppress", "Dynamic suppression ▸", "Fix", "Use best available tessellation", sep,
                    "Add mate connector to instance origin…", "Switch to Part Studio 1", sep,
                    "Copy Part 1 <1>", sep,
                    "Move to new subassembly", "Change to version…", "Where used…", sep,
                    "Create Drawing of Part 1…", sep,
                    "Add selection to folder…", "Create empty subassembly", sep,
                    "Delete",
                ]
            );
        })
    })
    .unwrap();
}

/// Live 1723: a Linear pattern's row and its copy's row (less "Add comment",
/// cloud).
#[gpui::test]
fn the_pattern_and_copy_row_menus_are_lives(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "pattern-menus");
    let sep = "—";
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].id;
            assert_eq!(
                labels(&v.pattern_menu(pat, cx)),
                [
                    "Rename", "Edit…", "Hide", "Hide other instances", "Hide all instances", "Isolate…", "Make transparent…", "Suppress", "Dynamic suppression ▸", sep,
                    "Move to new subassembly", sep,
                    "Zoom to selection", sep,
                    "Add selection to folder…", "Expand ▸", "Collapse ▸", sep,
                    "Delete",
                ]
            );
            let copy = instance(v, "Part 2 <2>", cx);
            v.selected.clear();
            assert_eq!(
                labels(&v.instance_menu(copy, false, cx)),
                [
                    "Properties…", "Instance properties…", sep,
                    "Hide", "Hide other instances", "Hide all instances", "Isolate…", "Make transparent…", "Suppress", "Fix", "Use best available tessellation", sep,
                    "Add mate connector to instance origin…", "Switch to Part Studio 1", sep,
                    "Copy Part 2 <2>", sep,
                    "Export…", "Where used…", sep,
                    "Zoom to selection", sep,
                    "Create Drawing of Part 2…",
                ]
            );
        })
    })
    .unwrap();
}

/// Live 1723: Ctrl+click puts a second mate in the selection; the two have
/// their own menu (Rename, Edit… and Animate… drop out, Clear selection
/// comes in), and Delete takes both in one step.
#[gpui::test]
fn two_selected_mates_have_lives_menu(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "two-mates");
    let sep = "—";
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            let (c, d) = (face_connector(v, "Part 1 <1>", false, cx), face_connector(v, "Part 2 <1>", true, cx));
            v.edit("Insert : mates", cx, |asm| {
                asm.mates.push(noshape_model::assembly::Mate::new(noshape_model::assembly::MateId(901), "Fastened 1".into(), MateType::Fastened, a, b));
                asm.mates.push(noshape_model::assembly::Mate::new(noshape_model::assembly::MateId(902), "Fastened 2".into(), MateType::Fastened, c, d));
            });
            let ids = vec![noshape_model::assembly::MateId(901), noshape_model::assembly::MateId(902)];
            assert_eq!(
                labels(&v.mates_menu(ids.clone(), cx)),
                [
                    "Show", "Show all mates", "Isolate…", "Make transparent…", "Suppress", sep,
                    "Clear selection", sep,
                    "Add selection to folder…", "Expand ▸", "Collapse ▸", sep,
                    "Delete",
                ]
            );
            v.delete_mates(ids, cx);
            assert!(v.assembly(cx).unwrap().mates.is_empty());
        });
    })
    .unwrap();
}

/// Live 1723: a part's row inside an expanded subassembly has its own menu
/// (less "Add comment"; live Pro asm-pro-menus-1119 b: Where used…, no
/// Release…); Move to new subassembly makes a new subassembly in "Sub"
/// around it;
/// its Hide and Fix are kept on Assembly 1's occurrence.
#[gpui::test]
fn a_nested_rows_menu_is_lives(cx: &mut TestAppContext) {
    let (window, view) = sub_assembly(cx, "nested-menu");
    let sep = "—";
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let sub = instance(v, "Sub <1>", cx);
            let inner = v.node_assembly(&[sub], cx).unwrap().instances.iter().find(|i| i.name == "Part 1 <1>").unwrap().id;
            let path = vec![sub, inner];
            assert_eq!(
                labels(&v.nested_instance_menu(path.clone(), cx)),
                [
                    "Properties…", sep,
                    "Hide", "Hide other instances", "Hide all instances", "Isolate…", "Make transparent…", "Fix", "Use best available tessellation", sep,
                    "Edit in context", "Add mate connector to instance origin…", "Switch to Part Studio 1", sep,
                    "Copy Part 1 <1>", sep,
                    "Move to new subassembly", "Export…", "Where used…", sep,
                    "Zoom to selection", sep,
                    "Create Drawing of Part 1…", sep,
                    "Create empty subassembly",
                ]
            );
            v.edit("Hide", cx, |a| a.set_occurrence(&path, |s| s.hidden = true));
            assert!(v.assembly(cx).unwrap().occurrence_hidden(&path));
            assert_eq!(labels(&v.nested_instance_menu(path.clone(), cx))[2], "Show");
            v.move_occurrence_to_new_subassembly(path.clone(), cx);
            let sub_now = v.node_assembly(&[sub], cx).unwrap();
            assert!(sub_now.instance(inner).is_none() && sub_now.instances.iter().any(|i| matches!(i.source, noshape_model::assembly::InstanceSource::Assembly { .. })), "Part 1 <1> went into a new subassembly in Sub");
            assert!(v.assembly(cx).unwrap().occurrences.is_empty(), "its old occurrence state is dropped");
        });
    })
    .unwrap();
}

/// Enter with the focus in the graphics accepts the open dialog as its ✓ (behaviours "Enter accepts the open
/// dialog"; ui-parity asm-connector-menu): the Mate connector dialog at Part 2's origin, then the Group dialog.
#[gpui::test]
fn enter_in_the_graphics_accepts_the_open_dialog(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "enter-accepts");
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    let enter = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_keystroke(gpui_kit::Keystroke::parse("enter").unwrap(), cx);
            w.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.mc_at_instance_origin(pin, w, cx);
            assert!(v.mc.is_some());
        });
    })
    .unwrap();
    enter(cx);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.mc.is_none(), "{:?}", v.message);
        assert_eq!(v.assembly(cx).unwrap().connectors.len(), 1);
    });
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (block, pin) = (instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx));
            v.selected.clear();
            v.create_group(cx);
            v.toggle_group_member(block, cx);
            v.toggle_group_member(pin, cx);
        });
    })
    .unwrap();
    enter(cx);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.group.is_none(), "{:?}", v.message);
        assert_eq!(v.assembly(cx).unwrap().groups.len(), 1);
    });
}

/// Lead 11-06, the display cache: an assembly's evaluation comes back from the cache with the same occurrences (meshes,
/// placements) and instance tree; shown in its place the view is view-only (a mate asked for waits, the user told at
/// once, "Regenerating…" at the top of the instance list), and the real evaluation replaces it and opens the mate.
#[gpui::test]
fn a_cached_assembly_stands_in_until_the_real_one_lands(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "display-cache");
    // The opened assembly's evaluation (on a background thread) in.
    for _ in 0..600 {
        if cx.update(|cx| view.read(cx).ui.real_result_in) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    assert!(cx.update(|cx| view.read(cx).ui.real_result_in), "the assembly evaluated");
    let real = cx.update(|cx| view.read(cx).result.clone());
    assert_eq!(real.occurrences.len(), 3, "the block, the pin and its copy");
    type Occ = (Vec<InstanceId>, String, Vec<[f32; 3]>, Vec<u32>, glam::DMat4);
    let occs = |r: &noshape_model::assembly::eval::AssemblyResult| -> Vec<Occ> {
        r.occurrences.iter().map(|o| (o.path.clone(), o.instance_name.clone(), o.mesh.positions.clone(), o.mesh.indices.clone(), o.transform)).collect()
    };
    let names = |r: &noshape_model::assembly::eval::AssemblyResult| -> Vec<String> { r.nodes.iter().map(|n| n.name.clone()).collect() };
    let dir = noshape_ui_test_support::test_dir("noshape-asm-cache-ui");
    let _ = std::fs::remove_dir_all(&dir);
    let cached = super::open::cache_round_trip(&real, &dir).expect("the cached evaluation");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(occs(&cached), occs(&real), "cached as it was");
    assert_eq!(names(&cached), names(&real));
    // Reopened: the cached evaluation stands in.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.real_result_in = false;
            v.show_cached_result("k".into(), cached, w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    assert!(cx.update(|cx| view.read(cx).ui.cached_view && view.read(cx).render_regenerating_row().is_some()), "view-only, Regenerating… shown");
    // Lead 11-21 (fast open step 4): a click on a part selects it at once; only a drag waits for the real model.
    draw(cx, window);
    fn press(v: &mut AssemblyView, at: glam::DVec2, to: Option<glam::DVec2>, w: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<AssemblyView>) {
        use crate::viewport::ViewportEvent;
        use gpui_kit::Modifiers;
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
        let up = to.unwrap_or(at);
        if to.is_some() {
            // (A drag starts past 2 px and 50 ms.)
            std::thread::sleep(std::time::Duration::from_millis(60));
            v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: up }, w, cx);
        }
        v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: up, modifiers: Modifiers::default() }, w, cx);
    }
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 1 <1>", cx);
            let (lo, hi) = v.result.instance_bounds(id).unwrap();
            let at = v.viewport.read(cx).project((lo + hi) * 0.5).unwrap();
            let placed = v.result.solved.placement(id);
            v.message = None;
            // (The pointer is over the part: lit.)
            v.hover = v.raycast(at, &[], cx);
            assert!(v.hover.is_some(), "the part under the pointer");
            press(v, at, None, w, cx);
            assert_eq!(v.selected, vec![id], "the clicked part selected on the cached model ({:?})", v.message);
            assert!(v.message.is_none(), "no waiting for a click");
            v.hover = v.raycast(at, &[], cx);
            press(v, at, Some(at + glam::DVec2::new(20.0, 0.0)), w, cx);
            assert_eq!(v.message.as_ref().map(|(_, m)| m.as_str()), Some(crate::display_cache::WAITING), "a drag waits");
            assert!(v.drag.is_none(), "no drag on the cached model");
            assert_eq!(v.result.solved.placement(id), placed, "nothing moved");
            assert_eq!(v.selected, vec![id], "still selected");
            v.clear_selection();
            v.message = None;
        })
    })
    .unwrap();
    // A mate waits, with feedback at once.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(MateType::Fastened, w, cx))).unwrap();
    let (opened, said) = cx.update(|cx| (view.read(cx).mate.is_some(), view.read(cx).message.as_ref().map(|(_, m)| m.clone())));
    assert!(!opened, "no mate dialog on the cached model");
    assert_eq!(said.as_deref(), Some(crate::display_cache::WAITING));
    // The real evaluation lands: the same occurrences, the mate dialog opens.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_eval(w, cx))).unwrap();
    for _ in 0..600 {
        if cx.update(|cx| view.read(cx).mate.is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    let after = cx.update(|cx| view.read(cx).result.clone());
    assert!(!cx.update(|cx| view.read(cx).ui.cached_view), "the model's own again");
    assert!(cx.update(|cx| view.read(cx).mate.is_some()), "the mate dialog opened once the real model landed");
    assert_eq!(occs(&after), occs(&real), "the evaluated assembly is the cached one");
}

/// Lead 11-21 (fast open; no blocking work on the UI thread): an evaluation's scene is built off the UI thread
/// (infento's took 0.6 s on it). When a result is applied the previous scene stays drawn, without its picks, until the
/// new one is built; of two results in a row only the last one's scene is installed.
#[gpui::test]
fn an_evaluations_scene_is_built_off_the_ui_thread(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "scene-off-ui");
    for _ in 0..600 {
        if cx.update(|cx| view.read(cx).ui.real_result_in && view.read(cx).scene_task.is_none()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    assert!(cx.update(|cx| view.read(cx).ui.real_result_in && view.read(cx).scene_task.is_none()), "the assembly evaluated, its scene in");
    let real = cx.update(|cx| view.read(cx).result.clone());
    let sig = crate::assembly_scene::occurrence_signature(&real);
    let fewer = std::sync::Arc::new({
        let mut r = (*real).clone();
        r.occurrences.truncate(2);
        r
    });
    let pickable = cx.update(|cx| (0..256).find(|i| view.read(cx).pick(Some(*i)).is_some())).expect("a pickable occurrence");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.apply_result(fewer.clone(), w, cx);
            assert!(v.scene_task.is_some(), "the new scene is built in the background, not in the call");
            assert_eq!(v.built_key.as_ref().map(|k| k.0.clone()), Some(sig.clone()), "the previous scene stays meanwhile");
            assert!(v.pick(Some(pickable)).is_none(), "without the previous scene's picks");
            v.apply_result(real.clone(), w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    let (pending, built) = cx.update(|cx| (view.read(cx).scene_task.is_some(), view.read(cx).built_key.as_ref().map(|k| k.0.clone())));
    assert!(!pending, "the scene is in");
    assert_eq!(built, Some(sig), "the last result's scene, not the one it replaced");
    assert!(cx.update(|cx| view.read(cx).pick(Some(pickable)).is_some()), "its picks back");
    // A display change while a background build holds the cache doesn't wait for it on the UI thread.
    view.update(cx, |v, cx| {
        let cache = v.cache.clone();
        let held = cache.lock();
        v.rebuild_scene(true, cx);
        assert!(v.scene_task.is_some(), "queued behind the build holding the cache");
        drop(held);
    });
    cx.run_until_parked();
    assert!(cx.update(|cx| view.read(cx).scene_task.is_none() && view.read(cx).pick(Some(pickable)).is_some()), "then built");
}


fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.run_until_parked();
}

/// TICKETS P0 HEAVY-ASM-SOFTWARE-FRAME (1): a refresh that changes nothing asks for no 3D frame, though it builds the
/// mate glyphs anew (they were compared by pointer: every refresh of an assembly with mates drew a frame, ~47 s each
/// on a software renderer for a big one).
#[gpui::test]
fn a_refresh_with_the_same_mate_glyphs_submits_no_frame(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "same-glyphs");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.edit("Insert : mates", cx, |asm| {
                asm.mates.push(noshape_model::assembly::Mate::new(noshape_model::assembly::MateId(901), "Fastened 1".into(), MateType::Fastened, a, b));
            });
        })
    })
    .unwrap();
    // Frames come back from the render thread in real time.
    let frames_for = |cx: &mut TestAppContext, ms: u64| {
        let t = std::time::Instant::now();
        while t.elapsed() < std::time::Duration::from_millis(ms) {
            std::thread::sleep(std::time::Duration::from_millis(20));
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
            draw(cx, window);
        }
    };
    frames_for(cx, 600);
    // Its glyph drawn: the mate selected.
    view.update(cx, |v, cx| {
        v.selected_mate = Some(noshape_model::assembly::MateId(901));
        v.refresh_scene(false, cx);
    });
    frames_for(cx, 400);
    // What each refresh itself asks for (other work landing meanwhile on a loaded host doesn't count).
    let refresh = |cx: &mut TestAppContext, mate: Option<noshape_model::assembly::MateId>| {
        let asked = view.update(cx, |v, cx| {
            let before = v.viewport.read(cx).frames_requested();
            v.selected_mate = mate;
            v.refresh_scene(false, cx);
            v.viewport.read(cx).frames_requested() - before
        });
        frames_for(cx, 60);
        asked
    };
    let same: Vec<u64> = (0..5).map(|_| refresh(cx, Some(noshape_model::assembly::MateId(901)))).collect();
    // A real change still draws: the mate no longer selected.
    let deselected = refresh(cx, None);
    assert_eq!((same, deselected > 0), (vec![0; 5], true), "(frames each of 5 unchanged refreshes asked for, one for the deselection)");
}

/// Live msa436-mate-connector-face s10: a mate connector's row clicked is selected, not related; its folder and its
/// instance's row are related.
#[gpui::test]
fn a_selected_connector_relates_its_folder_not_its_row(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "connector-related");
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    cx.update_window(window, |_, w, cx| {
        w.activate_window();
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.mc_at_instance_origin(pin, w, cx);
            let focus = v.focus.clone();
            w.focus(&focus, cx);
        });
        w.dispatch_keystroke(gpui_kit::Keystroke::parse("enter").unwrap(), cx);
    })
    .unwrap();
    draw(cx, window);
    let (id, name) = cx.update(|cx| view.read(cx).assembly(cx).unwrap().connectors.iter().map(|c| (c.id, c.name.clone())).next().expect("the connector made"));
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selected_mate = Some(id);
        cx.notify();
    }));
    draw(cx, window);
    let rows = cx.update(|cx| view.read(cx).ui_state(cx)["features"]["rows"].clone());
    let flags = |n: &str| rows.as_array().unwrap().iter().find(|r| r["name"].as_str().is_some_and(|x| x.starts_with(n))).map(|r| (r["selected"] == true, r["related"] == true));
    assert_eq!((flags(&name), flags("Mate features")), (Some((true, false)), Some((false, true))), "(selected, related) of the connector's row and the folder");
}

/// live2 2241: Hide mates on mates already hidden is an undo step of its own: one Undo takes it back and changes
/// nothing (the hide before it stays), and Redo is offered.
#[gpui::test]
fn hiding_hidden_mates_is_an_undo_step(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "hide-hidden");
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    cx.update_window(window, |_, w, cx| {
        w.activate_window();
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.mc_at_instance_origin(pin, w, cx);
            let focus = v.focus.clone();
            w.focus(&focus, cx);
        });
        w.dispatch_keystroke(gpui_kit::Keystroke::parse("enter").unwrap(), cx);
    })
    .unwrap();
    draw(cx, window);
    let ids = cx.update(|cx| view.read(cx).assembly(cx).unwrap().connectors.iter().map(|c| c.id).collect::<Vec<_>>());
    assert_eq!(ids.len(), 1, "the connector made");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.set_mates_hidden(ids.clone(), true, cx);
            v.set_mates_hidden(ids.clone(), true, cx);
        })
    });
    draw(cx, window);
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let a = v.assembly(cx).unwrap();
        assert!(a.connectors.len() == 1 && a.connectors[0].hidden, "the no-change step undone, the hide kept");
        assert!(doc.read(cx).can_redo());
    });
}

/// Saving and deleting a named view are no undo steps (live ui-parity named-views-add: Undo stays off), as in a Part
/// Studio.
#[gpui::test]
fn a_named_view_is_no_undo_step(cx: &mut TestAppContext) {
    use crate::named_views_dialog::Action;
    let (window, view) = pattern_assembly(cx, "named-view-undo");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let undo_before = cx.update(|cx| doc.read(cx).can_undo());
    // Live display-modes-1125: a blank name saves nothing; a used one shows "Name is already in use", keeping the text,
    // until the field is cleared; new views go last.
    let add = |cx: &mut TestAppContext, typed: &str| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.open_named_views(w, cx);
                let st = v.ui.named_views.as_ref().unwrap().0.clone();
                st.update(cx, |s, cx| s.set_value(typed.to_string(), w, cx));
                v.on_named_views_action(Action::Add, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            let names: Vec<String> = v.assembly(cx).unwrap().named_views.iter().map(|n| n.name.clone()).collect();
            (names, v.ui.named_view_taken, v.ui.named_views.as_ref().unwrap().0.read(cx).value().to_string())
        })
    };
    assert_eq!(add(cx, "  "), (vec![], false, "  ".to_string()), "a blank name saves nothing");
    assert_eq!(add(cx, "View 1"), (vec!["View 1".to_string()], false, String::new()));
    assert_eq!(add(cx, "B"), (vec!["View 1".to_string(), "B".to_string()], false, String::new()), "B last");
    assert_eq!(add(cx, "View 1"), (vec!["View 1".to_string(), "B".to_string()], true, "View 1".to_string()), "a used name: the alert, the text kept");
    assert_eq!(add(cx, ""), (vec!["View 1".to_string(), "B".to_string()], false, String::new()), "the alert goes with the text");
    cx.update(|cx| assert_eq!(doc.read(cx).can_undo(), undo_before, "saving a view is no undo step"));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.named_view_picked = Some("View 1".into());
            v.on_named_views_action(Action::Remove, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update(|cx| {
        assert_eq!(view.read(cx).assembly(cx).unwrap().named_views.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), ["B"]);
        assert_eq!(doc.read(cx).can_undo(), undo_before, "deleting a view is no undo step");
    });
}

/// A new List input opens its italic "Name" row for typing, and the recorded focus is that input (live2 2208).
#[gpui::test]
fn a_new_list_input_types_into_its_name_row(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "cfg-name-row");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.add_asm_config_input("List", w, cx);
            let input = v.assembly(cx).unwrap().configuration.inputs[0].id.clone();
            assert_eq!(v.ui.cfg_edit.as_ref().map(|e| e.key.clone()), Some(format!("opt-new-{input}")));
        });
    })
    .unwrap();
    draw(cx, window);
    let state = cx.update(|cx| view.read(cx).ui_state(cx));
    assert_eq!(state["focus"]["kind"], "other", "{}", state["focus"]);
}

/// Add configuration input › Configuration variable and Checkbox ask in a dialog with the cursor in Name, nothing added
/// yet (live hm1230-asm-cfgvarbox3 s52, -cfgvarbox4 s10): typed letters land there, no shortcut fires. Edit definition…
/// opens it again without Name; Esc closes it.
#[gpui::test]
fn a_new_variable_or_checkbox_input_types_into_its_dialogs_name(cx: &mut TestAppContext) {
    use noshape_model::configuration::{ConfigInput, ConfigInputKind};
    let path = pattern_document(cx, "cfg-input-name");
    cx.update(|cx| {
        cx.bind_keys(crate::actions::default_key_bindings());
        // (The app's window, around the view, binds it.)
        cx.bind_keys([gpui_kit::KeyBinding::new("escape", crate::actions::Cancel, Some("Assembly && !Input"))]);
    });
    let (window, view) = open_assembly_with_front(cx, &path); // the dialog is drawn in the front layer
    let inputs = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).map(|a| a.configuration.inputs.clone()).unwrap_or_default());
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx));
    let open = |cx: &mut TestAppContext, what: &'static str| {
        cx.update_window(window, |_, w, cx| {
            w.focus(&view.read(cx).focus.clone(), cx);
            view.update(cx, |v, cx| v.add_asm_config_input(what, w, cx));
        })
        .unwrap();
        draw(cx, window);
    };
    open(cx, "Variable");
    assert!(inputs(cx).is_empty(), "nothing added yet");
    let s = state(cx);
    assert_eq!((&s["focus"]["label"], &s["dialog"]["title"], &s["dialog"]["ok"]), (&"Name".into(), &"Variable input".into(), &"disabled".into()), "{s}");
    // (h, e, i, g, h, t: Hide, … as shortcuts.)
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("Height");
    draw(cx, window);
    let s = state(cx);
    assert_eq!((&s["dialog"]["fields"][0]["text"], &s["dialog"]["ok"]), (&"Height".into(), &"enabled".into()), "{s}");
    cx.update(|cx| assert!(view.read(cx).mate.is_none() && !view.read(cx).insert_open, "no tool started"));
    cx.simulate_keystrokes(window, "enter");
    draw(cx, window);
    let range = |i: &ConfigInput| match &i.kind {
        ConfigInputKind::Variable { default, min: Some(lo), max: Some(hi), .. } => [default, lo, hi].map(|v| v.text.clone()),
        k => panic!("{k:?}"),
    };
    let all = inputs(cx);
    assert_eq!((all.len(), all[0].name.as_str(), all[0].id.as_str()), (1, "Height", "Height"));
    assert_eq!(range(&all[0]), ["1 mm", "0 mm", "100000 mm"]);
    assert!(state(cx)["dialog"].is_null(), "closed");

    open(cx, "Checkbox");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("Lid");
    draw(cx, window);
    let s = state(cx);
    assert_eq!((&s["dialog"]["title"], &s["dialog"]["fields"][1]["checked"]), (&"Checkbox input".into(), &true.into()), "{s}");
    cx.simulate_keystrokes(window, "enter");
    draw(cx, window);
    let all = inputs(cx);
    assert_eq!(all.len(), 2);
    assert!(all[1].name == "Lid" && matches!(all[1].kind, ConfigInputKind::Checkbox { default: true }), "{:?}", all[1]);

    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_input_dialog(crate::input_dialog::InputDialogFor::Edit(Box::new(all[0].clone())), w, cx))).unwrap();
    draw(cx, window);
    let s = state(cx);
    assert_eq!((&s["dialog"]["title"], &s["dialog"]["fields"][0]["label"], &s["focus"]["kind"]), (&"Edit Height".into(), &"Default".into(), &"none".into()), "{s}");
    cx.update_window(window, |_, w, cx| w.focus(&view.read(cx).focus.clone(), cx)).unwrap();
    cx.simulate_keystrokes(window, "escape");
    draw(cx, window);
    assert!(state(cx)["dialog"].is_null(), "closed by Esc");
    assert_eq!(inputs(cx).len(), 2);
}

/// Tab from the last field of a new variable's dialog leaves none with the keyboard (live hm1230-asm-cfgvarbox3 s33); Esc
/// then still closes the dialog.
#[gpui::test]
fn tab_leaves_the_last_field_of_a_new_variables_dialog(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "cfg-input-tab");
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.add_asm_config_input("Variable", w, cx))).unwrap();
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx));
    let walk = [(); 4].map(|()| {
        cx.simulate_keystrokes(window, "tab");
        draw(cx, window);
        state(cx)["focus"]["label"].as_str().unwrap_or("none").to_string()
    });
    assert_eq!(walk, ["Default", "Minimum", "Maximum", "none"]);
    assert!(cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::focused_input(w, cx).is_none()).unwrap(), "no field behind it either");
    cx.simulate_keystrokes(window, "escape");
    draw(cx, window);
    assert!(state(cx)["dialog"].is_null(), "closed by Esc");
}

/// An assembly's state lists its configurations as live's recorder does (hm1230-asm-cfgvarbox4 s1, s3): the box's rows
/// always, the panel's tables while it is open, a column named by what it configures.
#[gpui::test]
fn the_state_lists_an_assemblys_configurations_box_and_panel(cx: &mut TestAppContext) {
    use noshape_model::assembly::config::{param, ConfigTarget};
    use noshape_model::configuration::ConfigInputKind;
    use noshape_model::ParamValue;
    let (window, view) = pattern_assembly(cx, "cfg-state");
    let state = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.update(|cx| view.read(cx).ui_state(cx))
    };
    let s = state(cx);
    let closed = serde_json::json!({ "tables": [], "configuration": null, "insert_into_all": null, "configuration_panel": false, "help": null });
    assert_eq!((&s["configurations"], &s["variables"]), (&serde_json::Value::Null, &closed));
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let part = instance(v, "Part 2 <1>", cx);
            v.edit("Configure", cx, |a| {
                use noshape_ops::asm_config as ops;
                let variant = ops::add_input(a, "List", Some("Variant"));
                let lite = ops::add_option(a, &variant, "Lite").unwrap();
                assert!(ops::configure(a, &variant, ConfigTarget::Instance(part), param::UNSUPPRESSED));
                ops::set_cell(a, 0, &lite, ParamValue::Bool(false));
                ops::add_input(a, "Variable", Some("len"));
                assert!(matches!(a.configuration.inputs[1].kind, ConfigInputKind::Variable { .. }));
            })
        })
    });
    let s = state(cx);
    let rows = serde_json::json!([{ "label": "Variant", "kind": "list", "value": "Default" }, { "label": "len", "kind": "variable", "value": "10 mm" }]);
    assert_eq!((&s["configurations"], &s["variables"]), (&rows, &closed));
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.panel = Some(super::SidePanel::Configurations);
            cx.notify();
        })
    });
    let tables = serde_json::json!([
        { "name": "Variant", "kind": "list", "default": "Default", "shown": "Default", "rows": ["Default", "Lite"], "columns": ["Part 2 <1> › Unsuppressed"], "values": [[true], [false]] },
        { "name": "len", "kind": "variable", "default": "10 mm", "shown": "10 mm", "rows": [] },
    ]);
    assert_eq!(state(cx)["variables"]["configuration"], tables);
}

/// The Mate connector dialog's viewport pick is selected and is an undo step of the dialog (live
/// asm-mate-connector-on-face): Undo takes the pick back, the dialog stays.
#[gpui::test]
fn a_mate_connector_pick_is_selected_and_undone_in_the_dialog(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mc-pick-undo");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let part = instance(v, "Part 2 <1>", cx);
            v.open_mc(None, w, cx);
            let c = face_connector(v, "Part 2 <1>", true, cx);
            v.deliver_connector(c, w, cx);
            assert!(v.mc.as_ref().is_some_and(|m| m.on.as_ref().is_some_and(|o| o.instance == part)));
            let state = v.ui_state(cx);
            assert_eq!(state["selection"]["count"], 1, "{}", state["selection"]);
            assert_eq!(state["focus"]["kind"], "none");
            assert_eq!(v.history_state(cx), (true, false));
            assert!(v.mc_undo(false, w, cx));
            assert!(v.mc.as_ref().is_some_and(|m| m.on.is_none()), "the pick taken back, the dialog open");
            assert_eq!(v.history_state(cx), (false, true));
        });
    })
    .unwrap();
}

/// Live ver-linked-selective-update (behaviours "Change to version…" 295–296): Selective update's ⎇ swaps the panel
/// for the document's Version graph (Main, V2, V1, Start, the latest picked); a pick ticks the row and goes back;
/// Update selected moves the instance and says nothing (Update all's toast is its own).
#[gpui::test]
fn selective_updates_version_graph_picks_and_ticks_the_row(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-version-graph");
    std::fs::create_dir_all(&dir).unwrap();
    let (src, top) = (dir.join("src.noshape"), dir.join("top.noshape"));
    for p in [&src, &top] {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": src.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        call(&mut ctx, "sketch_create", json!({ "plane": "plane:front" }));
        call(&mut ctx, "history_create_version", json!({ "name": "V2" }));
        call(&mut ctx, "document_create", json!({ "path": top.to_str().unwrap() }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1", "document": src.to_str().unwrap(), "version": "V1" }));
    }
    let (window, view) = open_assembly_with_front(cx, &top);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.open_reference_manager(None, cx);
            if let Some(m) = &mut v.ui.ref_manager {
                m.tab = 1;
            }
        })
    });
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let m = v.ui.ref_manager.as_ref().unwrap();
        assert_eq!(m.docs.iter().map(|d| (d.name.clone(), d.current.clone(), d.newer)).collect::<Vec<_>>(), [("src".to_string(), "V1".to_string(), true)]);
    });
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let graph = vcx.debug_bounds("rm-graph-0").expect("the row's Version graph button");
    vcx.simulate_click(graph.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    let list = crate::ui_script::open_list().expect("the Version graph's rows");
    assert_eq!(list["kind"], "list", "{list}");
    assert_eq!(list["rows"], json!(["Main", "V2", "V1", "Start"]), "{list}");
    assert_eq!(list["highlighted"], 1, "the latest version picked: {list}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let v2 = vcx.debug_bounds("rm-picker-1").expect("the V2 row");
    vcx.simulate_click(v2.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    assert!(crate::ui_script::open_list().is_none(), "back to the list");
    cx.update(|cx| {
        let v = view.read(cx);
        let m = v.ui.ref_manager.as_ref().unwrap();
        assert!(m.picking.is_none() && m.checked.contains(&0), "the pick ticked the row");
        assert_eq!(m.docs[0].pick_label(m.chosen[&0]), "V2");
    });
    cx.update(|cx| view.update(cx, |v, cx| v.apply_reference_manager(cx)));
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.message.is_none(), "Update selected says nothing: {:?}", v.message);
        let m = v.ui.ref_manager.as_ref().unwrap();
        assert_eq!((m.docs[0].current.as_str(), m.docs[0].newer), ("V2", false), "the row stays, V2 ⇨ V2");
    });
}

/// Live hm1227-asm-updnest2: A holds B at V1, B holds C at V1, only C has a V2. A's Reference manager lists both, "B V1 ⇨
/// new version" and "C V1 ⇨ V2"; Update all makes B's V2, says "Versions of 2 instances updated." and stays open, empty.
#[gpui::test]
fn update_all_makes_a_new_version_of_an_assembly_out_of_date_inside(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-nested-update");
    std::fs::create_dir_all(&dir).unwrap();
    let [inner, middle, top] = ["inner", "middle", "top"].map(|n| dir.join(format!("{n}.noshape")));
    for p in [&inner, &middle, &top] {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
    {
        let mut ctx = Ctx::new();
        let [c, b, a] = [&inner, &middle, &top].map(|p| p.to_str().unwrap());
        call(&mut ctx, "document_create", json!({ "path": c }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        call(&mut ctx, "document_create", json!({ "path": b }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1", "document": c, "version": "V1" }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        // A second instance in B's workspace, in no version: the new version takes it along, unasked, and the toast
        // doesn't count it (live hm1228-asm-updown).
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1", "document": c, "version": "V1" }));
        call(&mut ctx, "sketch_create", json!({ "doc": c, "plane": "plane:front" }));
        call(&mut ctx, "history_create_version", json!({ "doc": c, "name": "V2" }));
        call(&mut ctx, "document_create", json!({ "path": a }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Assembly 1", "document": b, "version": "V1" }));
    }
    let (window, view) = open_assembly_with_front(cx, &top);
    cx.run_until_parked();
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            assert!(v.has_newer_references(cx), "Update all is lit, though B itself has no newer version");
            v.open_reference_manager(None, cx);
        })
    });
    draw(cx, window);
    let panel = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.ref_manager.as_ref().unwrap().panel(&top));
    let rows = |cx: &mut TestAppContext| panel(cx).rows.into_iter().map(|r| (r.name, r.current, r.to)).collect::<Vec<_>>();
    let tab = |cx: &mut TestAppContext, tab: u8| cx.update(|cx| view.update(cx, |v, _| v.ui.ref_manager.as_mut().unwrap().tab = tab));
    let row = |n: &str, from: &str, to: &str| (n.to_string(), from.to_string(), to.to_string());
    assert_eq!(rows(cx), [row("middle", "V1", "new version"), row("inner", "V1", "V2")]);
    assert!(panel(cx).enabled() && panel(cx).newer == 2);
    // Each row's icon by its tooltip: B is behind inside, C has a newer version (live hm1227-asm-updnest2).
    let marks = |cx: &mut TestAppContext| panel(cx).rows.iter().map(|r| r.mark.map(|m| m.tip())).collect::<Vec<_>>();
    assert_eq!(marks(cx), [Some("Instances in assembly have newer versions"), Some("Versioned reference from other document with newer version")]);
    // Selective update has A's own reference only, "V1 ⇨ V1": ticked, there is nothing to update (live hm1228-asm-updsel).
    tab(cx, 1);
    cx.update(|cx| view.update(cx, |v, _| _ = v.ui.ref_manager.as_mut().unwrap().checked.insert(0)));
    assert_eq!(rows(cx), [row("middle", "V1", "V1")]);
    assert!(!panel(cx).enabled() && panel(cx).newer == 2);
    // Replays read what the dialog shows.
    let read = cx.update(|cx| view.read(cx).ui_state(cx)["dialog"].clone());
    let fields: Vec<_> = read["fields"].as_array().unwrap().iter().map(|f| (f["label"].as_str().unwrap(), f["text"].as_str().unwrap())).collect();
    assert_eq!(fields, [("Newer versions available for 2 documents", ""), ("middle", "V1 ⇨ V1")]);
    assert_eq!(read["ok"], "disabled");
    tab(cx, 0);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.apply_reference_manager(cx);
            assert!(v.ui.ref_manager.as_ref().unwrap().updating, "the dialog shows the update running");
        })
    });
    cx.run_until_parked();
    draw(cx, window);
    assert_eq!(rows(cx), []);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(!v.ui.ref_manager.as_ref().unwrap().updating);
        assert_eq!(v.message.as_ref().map(|m| m.1.as_str()), Some("Versions of 2 instances updated."));
        assert!(!v.has_newer_references(cx), "Update all is greyed");
    });
    let mut ctx = Ctx::new();
    let held = call(&mut ctx, "assembly_list", json!({ "doc": middle.to_str().unwrap() }))["instances"].clone();
    assert_eq!(held.as_array().unwrap().len(), 2, "{held}");
    let made = call(&mut ctx, "history_list", json!({ "doc": middle.to_str().unwrap() }))["versions"].clone();
    let v2 = made.as_array().unwrap().iter().find(|v| v["name"] == "V2").unwrap_or_else(|| panic!("B's new version: {made}"));
    assert!(v2.to_string().contains("Updated out of date external references from top · Assembly 1"), "{v2}");
}

/// Live hm1228-asm-updowndoc: A holds its own document's Sub at V1, Sub holds C at V1, C has a V2. The button is lit and
/// both are listed; Update all makes this document's V2 with Sub on C's V2, in the open document too, and A holds it.
#[gpui::test]
fn update_all_makes_a_new_version_of_the_open_document(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-own-update");
    std::fs::create_dir_all(&dir).unwrap();
    let [inner, own] = ["inner", "own"].map(|n| dir.join(format!("{n}.noshape")));
    for p in [&inner, &own] {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
    {
        let mut ctx = Ctx::new();
        let [c, d] = [&inner, &own].map(|p| p.to_str().unwrap());
        call(&mut ctx, "document_create", json!({ "path": c }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let drawn = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [drawn["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        call(&mut ctx, "document_create", json!({ "path": d }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1", "document": c, "version": "V1" }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        call(&mut ctx, "tab_create", json!({ "kind": "assembly", "name": "Top" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Top", "source": "Assembly 1", "document": d, "version": "V1" }));
        call(&mut ctx, "sketch_create", json!({ "doc": c, "plane": "plane:front" }));
        call(&mut ctx, "history_create_version", json!({ "doc": c, "name": "V2" }));
    }
    let (window, view) = open_tab_with_front(cx, &own, "Top");
    cx.run_until_parked();
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            assert!(v.has_newer_references(cx), "Update all is lit");
            v.open_reference_manager(None, cx);
        })
    });
    draw(cx, window);
    let rows = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.ref_manager.as_ref().unwrap().panel(&own)).rows.into_iter().map(|r| (r.name, r.current, r.to)).collect::<Vec<_>>();
    let row = |n: &str, from: &str, to: &str| (n.to_string(), from.to_string(), to.to_string());
    assert_eq!(rows(cx), [row("own", "V1", "new version"), row("inner", "V1", "V2")]);
    cx.update(|cx| view.update(cx, |v, cx| v.apply_reference_manager(cx)));
    cx.run_until_parked();
    draw(cx, window);
    assert_eq!(rows(cx), []);
    // What each assembly of the open document holds, by the version's name.
    let held = |cx: &mut TestAppContext, tab: &str| cx.update(|cx| {
        let v = view.read(cx);
        let Some(noshape_model::TabContent::Assembly(a)) = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == tab).map(|t| &t.content) else { panic!("no {tab}") };
        let r = a.instances[0].source.external_key().and_then(crate::derived::ExternalRef::parse).expect("another version");
        let store = noshape_store::Document::open_read_only(&r.path).unwrap();
        store.list_versions().unwrap().into_iter().find(|v| v.microversion == r.microversion).expect("its version").name
    });
    assert_eq!([held(cx, "Top"), held(cx, "Assembly 1")], ["V2", "V2"]);
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.message.as_ref().map(|m| m.1.as_str()), Some("Versions of 2 instances updated."));
        assert!(!v.has_newer_references(cx), "Update all is greyed");
    });
}

/// Live asm-pattern-field-configure: in a configured assembly, a right-click on a new Linear pattern's Instance count
/// opens only Configure (not the text field's Cut / Copy / Paste menu, which kept the next clicks), and Configure says
/// "Linear pattern 1 Instance count added to Configuration" and closes the menu.
#[gpui::test]
fn a_pattern_fields_configure_takes_the_click(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-pattern-configure");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "config_add_input", json!({ "tab": "Assembly 1", "kind": "list", "name": "Configuration" }));
    }
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::panels::PatternDialogKind::Linear, w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let count = vcx.debug_bounds("pat-cfg-count").expect("Instance count");
    // On the field's text, at its right (where the input sits): the input's own Cut / Copy / Paste menu stays shut.
    let at = gpui_kit::point(count.right() - px(20.), count.center().y);
    vcx.simulate_mouse_down(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::default());
    vcx.simulate_mouse_up(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!(cx.update(|cx| crate::os_menu::open_labels(cx)), ["Configure"], "only the field's Configure menu");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds("menu:Configure").expect("Configure");
    vcx.simulate_click(row.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "the menu closed");
    cx.update(|cx| assert_eq!(view.read(cx).ui.cfg_toast.as_deref(), Some("Linear pattern 1 Instance count added to Configuration")));
    // Escape cancels the pattern, its Configure and the toast with it (live).
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.on_cancel(&crate::actions::Cancel, w, cx))).unwrap();
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.pattern.is_none() && v.ui.cfg_toast.is_none(), "the pattern and its toast gone");
    });
}

/// Live asm-standard-content-edit-instance: an inserted instance that snapped on its way (turned onto a face) and then
/// moves off every part turns back to how it was inserted, and its bounds' bottom centre follows the pointer.
#[gpui::test]
fn placing_off_a_snap_turns_the_instance_back(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "unturn");
    let turned = [0.0, -std::f64::consts::FRAC_1_SQRT_2, 0.0, std::f64::consts::FRAC_1_SQRT_2];
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.start_placing(vec![pin], cx);
            let start = v.ui.place_rotations.clone();
            assert_eq!(start.len(), 1);
            let mut solved = v.result.solved.clone();
            for (id, pl) in &mut solved.placements {
                if *id == pin {
                    pl.rotation = turned;
                }
            }
            v.apply_solved(solved, cx);
            v.ui.place_moved = true;
            // A corner of the graphics area: off every part.
            v.pointer = glam::DVec2::new(30.0, 30.0);
            assert!(v.update_placing(cx), "placed at the pointer");
            let now = v.result.solved.placement(pin).unwrap().rotation;
            assert_eq!(now, start[0].1, "turned back from the snap's {turned:?}");
        })
    });
    draw(cx, window);
}

/// Live 2509: an inserted part placed on empty space keeps its rotation and has its bounding-box centre on the
/// pointer's view ray, at the assembly origin's depth (the plane through the origin across the view). Over another
/// instance's face too (live asm418-insert-two-parts s6 s10, -part1-twice s6, -cancel-x s6).
#[gpui::test]
fn placing_puts_the_box_centre_on_the_ray_at_the_origins_depth_over_a_face_too(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let (window, view) = pattern_assembly(cx, "empty-place");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.start_placing(vec![pin], cx);
            let start = v.result.solved.placement(pin).unwrap().rotation;
            v.ui.place_moved = true;
            let block = instance(v, "Part 1 <1>", cx);
            let top = face_connector(v, "Part 1 <1>", true, cx);
            let Reference::Implicit { on, .. } = &top.reference else { panic!("an implicit connector") };
            let occ = v.result.occurrences.iter().position(|o| o.top() == block).unwrap();
            let face = AsmPickTarget { path: vec![block], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None };
            for (hover, at) in [(None, glam::DVec2::new(40.0, 50.0)), (Some(face), glam::DVec2::new(90.0, 70.0))] {
                v.hover = hover;
                v.pointer = at;
                assert!(v.update_placing(cx), "placed at the pointer");
                assert_eq!(v.result.solved.placement(pin).unwrap().rotation, start, "its rotation kept");
                let (lo, hi) = v.result.instance_bounds(pin).unwrap();
                let c = (lo + hi) * 0.5;
                let vp = v.viewport.read(cx);
                let (o, d) = vp.ray(v.pointer);
                assert!((c - o).cross(d.normalize()).length() < 1e-9, "the box centre on the ray: {c:?}");
                assert!(c.dot(vp.camera.forward()).abs() < 1e-9, "at the origin's depth: {c:?}");
            }
        })
    });
    draw(cx, window);
}

/// Live asm-menu-dynamic-suppression-edit- / -remove-expression: Undo is off while the Dynamic suppression panel is
/// open, Escape closes it with nothing selected, and Remove expression says "Dynamic suppression removed.".
#[gpui::test]
fn dynamic_suppressions_panel_escape_and_remove(cx: &mut TestAppContext) {
    // (The panel is on the front layer the workspace draws.)
    let path = pattern_document(cx, "dyn-suppression");
    let (window, view) = open_assembly_with_front(cx, &path);
    let target = cx.update(|cx| super::props::DynTarget::Instance(instance(view.read(cx), "Part 2 <1>", cx)));
    cx.update(|cx| view.update(cx, |v, cx| v.set_dynamic_suppression(target, Some("1 > 2".into()), cx)));
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).history_state(cx).0), "the expression is an undo step");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selected = vec![instance(v, "Part 2 <1>", cx)];
            v.open_dynamic_suppression(target, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).history_state(cx)), (false, false), "Undo off while the panel is open");
    // Escape from its expression field (which has the keyboard).
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    cx.update_window(window, |_, w, cx| {
        use gpui_kit::Focusable as _;
        let st = view.read(cx).ui.dynamic_suppression.as_ref().map(|d| d.1.clone()).unwrap();
        assert!(st.read(cx).focus_handle(cx).is_focused(w), "the expression has the keyboard");
        w.dispatch_keystroke(gpui_kit::Keystroke::parse("escape").unwrap(), cx);
    })
    .unwrap();
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.dynamic_suppression.is_none() && v.selected.is_empty(), "closed, nothing selected");
        assert!(v.history_state(cx).0, "Undo back");
    });
    let remove = super::AssemblyView::dynamic_suppression_entries(target, true);
    let Some(super::behaviors::MenuEntry::Sub { children, .. }) = remove.iter().find(|e| matches!(e, super::behaviors::MenuEntry::Sub { .. })) else { panic!("Edit dynamic suppression") };
    let Some(super::behaviors::MenuEntry::Item { act, .. }) = children.iter().find(|e| matches!(e, super::behaviors::MenuEntry::Item { label, .. } if label == "Remove expression")) else { panic!("Remove expression") };
    let act = act.clone();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| act(v, w, cx))).unwrap();
    cx.update(|cx| assert_eq!(view.read(cx).message.as_ref().map(|m| m.1.as_str()), Some("Dynamic suppression removed.")));
}

/// User P0 (lead 11-10), in an assembly: the readout's and the Measure panel's measurements run off the UI thread.
/// The frame that shows a selection draws without them (none yet), and they arrive with the background work.
#[gpui::test]
fn an_assembly_measurement_doesnt_hold_up_the_frame(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "measure-off-thread");
    let picks: Vec<(Vec<InstanceId>, Reference)> = cx.update(|cx| {
        let v = view.read(cx);
        ["Part 1 <1>", "Part 2 <1>"]
            .iter()
            .map(|n| {
                let id = instance(v, n, cx);
                let occ = v.result.occurrences.iter().find(|o| o.top() == id).unwrap();
                (vec![id], occ.face_refs[0].clone())
            })
            .collect()
    });
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.ui.entity_sel = picks.clone();
            v.update_entity_measure();
            cx.notify();
        })
    });
    // One frame with the background threads held: the readout's measurement is under way, not done in the frame.
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.entity_measure_for.as_ref() == Some(&picks) && v.ui.entity_measure.is_empty(), "measured in the frame");
    });
    draw(cx, window);
    assert!(cx.update(|cx| !view.read(cx).ui.entity_measure.is_empty()), "the readout's rows arrived");
    // The Measure panel (`[`) takes the selected faces: its rows come the same way.
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_measure(cx)));
    assert!(cx.update(|cx| view.read(cx).ui.measure_result.is_empty()), "not measured on the click");
    draw(cx, window);
    assert!(cx.update(|cx| !view.read(cx).ui.measure_result.is_empty()), "the panel's rows arrived");
}

/// Live msa436-two-instance-rows s3-s7: `[` with an instance row's menu open (its Ctrl+click) closes the menu and opens
/// Measure, the selected instance dropped. Live msa436-instance-row s8: picked faces stay, with their instances' rows.
#[gpui::test]
fn measure_opens_over_a_rows_menu_and_drops_the_selected_instances(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "measure-rows", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    // (`[` is bound in the app's Workspace context.)
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("[", crate::actions::MeasureTool, None)]));
    draw(cx, window);
    row_click(cx, window, "Part 1 <1>", gpui_kit::Modifiers::none());
    row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::control());
    assert!(cx.update(|cx| crate::os_menu::ui_state(cx).is_some()), "the row's menu open");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("[");
    draw(cx, window);
    let menu = cx.update(|cx| crate::os_menu::ui_state(cx).is_some());
    assert!(!menu && cx.update(|cx| view.read(cx).ui.measure.is_some()), "menu closed {}, Measure opened", !menu);
    assert!(selected_names(cx, &view).is_empty(), "the instance dropped: {:?}", selected_names(cx, &view));
    let measure = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::MeasureTool), cx)).unwrap();
    measure(cx);
    row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::none());
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 1 <1>", cx);
            let occ = v.result.occurrences.iter().find(|o| o.top() == id).unwrap();
            v.ui.entity_sel = vec![(vec![id], occ.face_refs[0].clone())];
            v.selected.push(id);
        })
    });
    measure(cx);
    draw(cx, window);
    let picks = cx.update(|cx| view.read(cx).ui.measure.as_ref().map_or(0, |m| m.len()));
    assert_eq!((selected_names(cx, &view), picks), (vec!["Part 1 <1>".to_string()], 1), "the face and its instance kept, Part 2 <1> dropped");
}

/// The Measure panel, its right and lower edges as gaps to the window's.
fn measure_at(cx: &mut gpui_kit::VisualTestContext, window: gpui_kit::AnyWindowHandle) -> (gpui_kit::Bounds<gpui_kit::Pixels>, gpui_kit::Pixels, gpui_kit::Pixels) {
    draw(cx, window);
    let room = cx.update(|window, _| window.viewport_size());
    let panel = cx.debug_bounds("measure-panel").expect("the Measure panel");
    (panel, room.width - panel.right(), room.height - panel.bottom())
}

fn drag_from(cx: &mut gpui_kit::VisualTestContext, window: gpui_kit::AnyWindowHandle, from: gpui_kit::Point<gpui_kit::Pixels>, by: gpui_kit::Pixels, mut each: impl FnMut(&mut gpui_kit::VisualTestContext)) {
    cx.simulate_mouse_move(from, None, gpui_kit::Modifiers::default());
    cx.simulate_mouse_down(from, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    for step in 1..=4 {
        cx.simulate_mouse_move(from + gpui_kit::point(by * (step as f32 / 4.), px(0.)), Some(gpui_kit::MouseButton::Left), gpui_kit::Modifiers::default());
        draw(cx, window);
        each(cx);
    }
    cx.simulate_mouse_up(from + gpui_kit::point(by, px(0.)), gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    draw(cx, window);
}

/// Live hm1230-measdflt (1919 px wide, the splitter at x 1201): opened for the first time beside the BOM, Measure stands
/// at the splitter, x 981 to 1201, and stays there while the splitter moves, once it is opened again and without the BOM.
/// Dragged by its title into the corner, it opens there from then on, over the BOM.
#[gpui::test]
fn measure_first_opened_beside_the_bom_keeps_its_place(cx: &mut TestAppContext) {
    use super::SidePanel;
    const TEST: &str = "measure_first_opened_beside_the_bom_keeps_its_place";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let path = two_parts_document(cx, "measure-beside-bom", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let cx = &mut cx;
    let bom = |cx: &mut gpui_kit::VisualTestContext, open: bool| {
        cx.update(|_, cx| {
            view.update(cx, |v, cx| {
                v.panel = open.then_some(SidePanel::Bom);
                cx.notify();
            })
        });
        draw(cx, window);
    };
    let toggle = |cx: &mut gpui_kit::VisualTestContext| {
        cx.update(|_, cx| view.update(cx, |v, cx| v.toggle_measure(cx)));
        draw(cx, window);
    };
    let margin = noshape_ui::measure_taken() - noshape_ui::measure_width();
    cx.simulate_resize(size(px(1919.), px(992.)));
    bom(cx, true);
    toggle(cx);
    let (first, _, under) = measure_at(cx, window);
    let pane = cx.debug_bounds("docked-pane").expect("the BOM");
    if noshape_ui::floating() {
        let [strip, bar] = ["asm-rail", "asm-eval-tools"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id}")));
        assert_eq!((first.right(), bar.right()), (strip.right(), strip.right()), "as far from the BOM at {:?} as the strip", pane.left());
        assert!(pane.left() - strip.right() >= px(noshape_ui::t().shell.gap), "{strip:?} beside {pane:?}");
    } else {
        let splitter = pane.left() - px(crate::ui::RIGHT_GUTTER - 1.);
        assert!((first.right() + margin - splitter).abs() < px(0.51), "{first:?} beside the splitter at {splitter:?}");
        assert_eq!((first.left(), first.right(), under), (px(981.), px(1201.), px(2.)));
    }
    let same = |cx: &mut gpui_kit::VisualTestContext, when: &str| {
        let (panel, ..) = measure_at(cx, window);
        let off = panel.origin - first.origin;
        assert!(off.x.abs() < px(0.51) && off.y.abs() < px(0.51) && panel.size == first.size, "{when}: {panel:?}, not {first:?}");
    };
    same(cx, "drawn again");
    let grabbed = pane.left() - px(crate::ui::RIGHT_GUTTER / 2.);
    drag_from(cx, window, gpui_kit::point(grabbed, pane.center().y), px(-200.), |cx| same(cx, "while the splitter moves"));
    let wider = cx.debug_bounds("docked-pane").expect("the BOM");
    let edge = wider.left() - px(crate::ui::RIGHT_GUTTER);
    assert!((edge - grabbed + px(200.)).abs() < px(1.5), "the splitter from {pane:?} to {wider:?}, not to the pointer");
    toggle(cx);
    assert!(cx.debug_bounds("measure-panel").is_none(), "closed");
    toggle(cx);
    same(cx, "opened again over the BOM");
    bom(cx, false);
    same(cx, "without the BOM");
    let title = first.origin + gpui_kit::point(px(30.), px(12.));
    drag_from(cx, window, title, px(1919.) - first.right(), |_| {});
    let (corner, beside, _) = measure_at(cx, window);
    assert!(beside >= px(0.) && beside <= margin, "in the corner: {corner:?}");
    toggle(cx);
    bom(cx, true);
    toggle(cx);
    assert_eq!(measure_at(cx, window).0.right(), corner.right(), "over the BOM");
}

/// Live hm1230-measdflt: Measure opens flush in the graphics area's bottom-right corner, 2 px above its end, and a BOM
/// opened later doesn't move it. Left at the far side of a wide window, it is inside a smaller one.
#[gpui::test]
fn measure_opens_in_the_corner_and_stays_there_beside_a_bom(cx: &mut TestAppContext) {
    use super::SidePanel;
    const TEST: &str = "measure_opens_in_the_corner_and_stays_there_beside_a_bom";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let path = two_parts_document(cx, "measure-corner", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let cx = &mut cx;
    cx.simulate_resize(size(px(1919.), px(992.)));
    cx.update(|_, cx| view.update(cx, |v, cx| v.toggle_measure(cx)));
    let (first, beside, under) = measure_at(cx, window);
    let margin = noshape_ui::measure_taken() - noshape_ui::measure_width();
    assert_eq!(beside, margin, "{first:?}");
    assert!(noshape_ui::floating() || (beside, under) == (px(0.), px(2.)), "{first:?}");
    cx.update(|_, cx| {
        view.update(cx, |v, cx| {
            v.panel = Some(SidePanel::Bom);
            cx.notify();
        })
    });
    assert_eq!(measure_at(cx, window).0, first, "the BOM opened under it");
    drag_from(cx, window, first.origin + gpui_kit::point(px(30.), px(12.)), px(-1500.), |_| {});
    let (left, ..) = measure_at(cx, window);
    assert!((first.left() - left.left() - px(1500.)).abs() < px(0.51), "dragged to {left:?}");
    let room = noshape_ui::length::least_window();
    cx.simulate_resize(room);
    let (panel, ..) = measure_at(cx, window);
    assert!(panel.left() >= px(crate::ui::rail_w()) && panel.right() <= room.width, "{panel:?} in a window {room:?}");
}

/// A window too low for the Measure panel's rows: it ends inside the window and the wheel brings its last row up.
#[gpui::test]
fn the_measure_panel_scrolls_in_a_low_window(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "measure-low", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 1 <1>", cx);
            let occ = v.result.occurrences.iter().find(|o| o.top() == id).unwrap();
            v.ui.entity_sel = vec![(vec![id], occ.face_refs[0].clone())];
            v.toggle_measure(cx);
        })
    });
    draw(cx, window);
    let bounds = |cx: &mut TestAppContext, name: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(name).unwrap_or_else(|| panic!("{name} drawn"));
    let (panel, body) = (bounds(cx, "measure-panel"), bounds(cx, "measure-body"));
    let low = crate::ui::toolbar_h() + f32::from(panel.size.height - body.size.height) + 100.;
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(size(px(1200.), px(low)));
    draw(cx, window);
    let (shown, short, unit) = (bounds(cx, "measure-panel"), bounds(cx, "measure-body"), bounds(cx, "measure-angle-unit-value"));
    assert!(shown.top() >= px(0.) && f32::from(shown.bottom()) <= low, "{shown:?} in a window {low} high");
    assert!((panel.size.height - body.size.height - shown.size.height + short.size.height).abs() < px(0.5), "only the rows give way: {panel:?} to {shown:?}, {body:?} to {short:?}");
    // (A view drawn from its cache notes none.)
    let scrolled = cx.update_window(window, |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        w.scrolled_boxes()
    }).unwrap();
    let hidden = scrolled.iter().find(|(seen, _)| *seen == short).map(|(_, most)| f32::from(most.y)).unwrap_or_else(|| panic!("the rows scroll: {short:?} in {scrolled:?}"));
    assert!(hidden >= 40., "{hidden}");
    let wheel = gpui_kit::ScrollWheelEvent { position: short.center(), delta: gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-500.))), ..Default::default() };
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(wheel);
    draw(cx, window);
    let moved = f32::from(unit.top() - bounds(cx, "measure-angle-unit-value").top());
    assert!((moved - hidden).abs() < 0.5, "scrolled to its last row: {moved} of {hidden}");
}

/// Live asm-replicate-pick-mated-pin (ASM-REPLICATE-MATED-PIN-ROW): the mated pin picked fills Instances and Mate to be
/// matched, and the new Replicate's row stays red until a target scope is picked, as its title; ✓ adds it red.
#[gpui::test]
fn a_replicate_without_its_target_scope_keeps_its_row_red(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "replicate-row", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::panels::PatternDialogKind::Replicate, w, cx))).unwrap();
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            use noshape_model::assembly::{Mate, MateId};
            let (a, b) = (face_connector(v, "Part 1 <1>", false, cx), face_connector(v, "Part 2 <1>", true, cx));
            let mut seed = None;
            v.edit("Fastened", cx, |asm| {
                let id = MateId(asm.next_id());
                asm.mates.push(Mate::new(id, "Fastened 1".into(), MateType::Fastened, a, b));
                seed = Some(id);
            });
            let pin = instance(v, "Part 1 <1>", cx);
            let s = v.pattern.as_mut().unwrap();
            s.seeds = vec![pin];
            s.mate = seed;
        })
    });
    draw(cx, window);
    let (err, state) = cx.update(|cx| {
        let v = view.read(cx);
        (v.pattern_from_session(v.pattern.as_ref().unwrap(), cx).err(), v.ui_state(cx))
    });
    assert_eq!(err.as_deref(), Some("A target scope must be selected."));
    let row = state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Replicate 1").cloned();
    assert_eq!(row.map(|r| r["state"].clone()), Some(json!("error")), "{}", state["features"]);
    // ✓ adds it in error, the dialog closed (live mistake-asm-replicate-features-nothing, ASM-MISTAKE-ERRORS).
    cx.update(|cx| view.update(cx, |v, cx| v.accept_pattern(cx)));
    draw(cx, window);
    let open = cx.update(|cx| view.read(cx).pattern.is_some());
    assert!(!open, "the dialog closes");
    // (Red once its evaluation is in.)
    for _ in 0..600 {
        if cx.update(|cx| !view.read(cx).result.pattern_errors.is_empty()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    let state = cx.update(|cx| view.read(cx).ui_state(cx));
    let row = state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Replicate 1").cloned();
    assert_eq!(row.map(|r| r["state"].clone()), Some(json!("error")), "{}", state["features"]);
    // Its tooltip, as live's (s9).
    draw(cx, window);
    crate::ui_script::clear_tooltip();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("pattern-row Replicate 1").expect("Replicate 1's row");
    vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(1500));
    draw(cx, window);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Replicate 1 has error: A target scope must be selected."));
}

/// Live asm-replicate-parts-block-ok (ASM-REPLICATE-ADDS-MATES): a Replicate's copies are mated inside it, so the
/// assembly's mates are the seed's alone (live: Revolute 1 only; ours listed Revolute 2 and 3 too).
#[gpui::test]
fn a_replicates_own_mates_are_not_among_the_assemblys_mates(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "replicate-mates", |ctx| {
        let face = |ctx: &mut Ctx, instance: &str, z: f64| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": instance, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (top, bottom) = (face(ctx, "Part 1 <1>", 1.0), face(ctx, "Part 2 <1>", -1.0));
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": top } }));
        call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": bottom }, "b": { "connector": "Mate connector 1" } }));
        let r = call(ctx, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "replicate", "seeds": ["Part 2 <1>"], "scope_refs": [{ "instance": "Part 1 <1>" }] }));
        assert_eq!(r["created"].as_array().map(Vec::len), Some(1), "{r}");
    });
    let (_window, view) = open_assembly_with_front(cx, &path);
    let state = cx.update(|cx| view.read(cx).ui_state(cx));
    let names: Vec<&str> = state["assembly"]["mates"].as_array().unwrap().iter().filter_map(|m| m["name"].as_str()).collect();
    assert_eq!(names, ["Fastened 1"], "{}", state["assembly"]);
    assert_eq!(state["assembly"]["instances"].as_array().map(Vec::len), Some(3), "the copy is there: {}", state["assembly"]);
    // The copy's own mate is named as the seed's: a dissolved Replicate lists both as "Fastened 1" (live
    // asm42-replicate-dissolve s14).
    let all: Vec<String> = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates.iter().map(|m| m.name.clone()).collect());
    assert_eq!(all, ["Fastened 1", "Fastened 1"]);
    // Opened, the state lists what the list shows: the copies, then the Replicate's own Mate features, closed at first
    // (live rp517-copy-row-tip s12).
    let rows = |cx: &mut TestAppContext| -> Vec<String> {
        let state = cx.update(|cx| view.read(cx).ui_state(cx));
        state["features"]["rows"].as_array().unwrap().iter().filter_map(|r| r["name"].as_str().map(str::to_string)).collect()
    };
    let (head, tail) = (["Assembly 1", "Origin", "Part 1 <1>", "Part 2 <1>", "Replicate 1"], ["Mate features (2)", "Mate connector 1", "Fastened 1"]);
    assert_eq!(rows(cx), [&head[..], &tail[..]].concat());
    let key = cx.update(|cx| vec![InstanceId(view.read(cx).assembly(cx).unwrap().patterns[0].id.0)]);
    cx.update(|cx| view.update(cx, |v, _| v.expanded.insert(key.clone())));
    assert_eq!(rows(cx), [&head[..], &["Part 2 <2>", "Mate features (1)"], &tail[..]].concat());
    cx.update(|cx| view.update(cx, |v, _| v.expanded.insert(vec![key[0], super::MATE_FEATURES_COLLAPSED])));
    assert_eq!(rows(cx), [&head[..], &["Part 2 <2>", "Mate features (1)", "Fastened 1"], &tail[..]].concat());
}

/// Live rp517-indiv-all-three s17, rp517-features-two s15: a pick on the Replicate's own seed or copy is a missing
/// selection: the row stays black, its tooltip counts them.
#[gpui::test]
fn a_replicates_row_counts_the_picks_it_cannot_use(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "replicate-missing", |ctx| {
        let face = |ctx: &mut Ctx, instance: &str, z: f64| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": instance, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (top, bottom) = (face(ctx, "Part 1 <1>", 1.0), face(ctx, "Part 2 <1>", -1.0));
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": top } }));
        call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": bottom }, "b": { "connector": "Mate connector 1" } }));
        call(ctx, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "replicate", "seeds": ["Part 2 <1>"], "scope_refs": [{ "instance": "Part 1 <1>" }] }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    let tip = |cx: &mut TestAppContext| {
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let row = vcx.debug_bounds("pattern-row Replicate 1").expect("Replicate 1's row").center();
        vcx.simulate_mouse_move(gpui_kit::point(row.x, row.y + px(200.)), None, gpui_kit::Modifiers::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(1500));
        draw(cx, window);
        crate::ui_script::clear_tooltip();
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(row, None, gpui_kit::Modifiers::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(1500));
        draw(cx, window);
        crate::ui_script::shown_tooltip()
    };
    assert_eq!(tip(cx).as_deref(), Some("Replicate 1"));
    for (count, name) in [(1, "Part 2 <1>"), (2, "Part 2 <2>")] {
        cx.update(|cx| {
            view.update(cx, |v, cx| {
                let on = instance(v, name, cx);
                v.edit("Replicate 1", cx, |asm| {
                    let noshape_model::assembly::PatternKind::Replicate { scope_refs, .. } = &mut asm.patterns[0].kind else { panic!("a Replicate") };
                    scope_refs.push(noshape_model::assembly::ScopeEntity { instance: on, path: vec![], entity: None });
                });
            })
        });
        assert_eq!(tip(cx), Some(format!("Replicate 1: {count} missing selection(s).")));
    }
    let state = cx.update(|cx| view.read(cx).ui_state(cx));
    let row = state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Replicate 1").cloned();
    assert_eq!(row.map(|r| r["state"].clone()), Some(json!("ok")), "{}", state["features"]);
}

/// Live asm42-linear-pattern-edit-later s28: an edited pattern's row is selected and edited; its seed's row is selected,
/// not related.
#[gpui::test]
fn an_edited_patterns_row_is_selected_and_its_seed_not_related(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "pattern-edit-rows");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            v.open_pattern_edit(pat, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.run_until_parked();
    let rows = cx.update(|cx| view.read(cx).ui_state(cx)["features"]["rows"].clone());
    let flags = |name: &str| rows.as_array().unwrap().iter().find(|r| r["name"] == name).map(|r| (r["selected"].clone(), r["editing"].clone(), r["related"].clone()));
    assert_eq!(flags("Linear pattern 1"), Some((json!(true), json!(true), json!(false))), "{rows}");
    assert_eq!(flags("Part 2 <1>").map(|f| f.2), Some(json!(false)), "{rows}");
}

/// Live rp133: a pattern's row is related while a face of one of its copies is picked (delete-copy s21), its seed not
/// while the row's dialog is reopened from it (reedit-individual s21), and reads suppressed once suppressed (suppress s23).
#[gpui::test]
fn a_patterns_row_relates_to_its_picked_copies_and_reads_suppressed(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "pattern-row-flags");
    let flags = |cx: &mut TestAppContext, name: &str| {
        let rows = cx.update(|cx| view.read(cx).ui_state(cx)["features"]["rows"].clone());
        rows.as_array().unwrap().iter().find(|r| r["name"] == name).map(|r| (r["state"].clone(), r["related"].clone()))
    };
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let asm = v.assembly(cx).unwrap();
            let copy = asm.instances.iter().find(|i| asm.generated_by(i.id).is_some()).unwrap().id;
            let occ = v.result.occurrences.iter().find(|o| o.top() == copy).unwrap();
            v.ui.entity_sel = vec![(vec![copy], occ.face_refs[0].clone())];
        })
    });
    assert_eq!(flags(cx, "Linear pattern 1"), Some((json!("ok"), json!(true))));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.entity_sel.clear();
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            v.selected_mate = Some(pat.id);
            v.open_pattern_edit(pat, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(flags(cx, "Part 2 <1>").map(|f| f.1), Some(json!(false)));
    cx.update(|cx| view.update(cx, |v, cx| {
        v.pattern = None;
        v.edit("Suppress pattern", cx, |a| a.patterns[0].suppressed = true);
    }));
    draw(cx, window);
    assert_eq!(flags(cx, "Linear pattern 1").map(|f| f.0), Some(json!("suppressed")));
}

/// An open Replicate dialog settles: its preview is evaluated again only while its matches change (every result asked
/// for another evaluation: 10 a second for as long as a pattern dialog stayed open).
#[gpui::test]
fn an_open_replicate_dialog_stops_evaluating_once_its_preview_is_in(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "replicate-settles", |ctx| {
        let face = |ctx: &mut Ctx, instance: &str, z: f64| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": instance, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (top, bottom) = (face(ctx, "Part 1 <1>", 1.0), face(ctx, "Part 2 <1>", -1.0));
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": top } }));
        call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": bottom }, "b": { "connector": "Mate connector 1" } }));
        call(ctx, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "replicate", "seeds": ["Part 2 <1>"], "scope_refs": [{ "instance": "Part 1 <1>" }] }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    let start = cx.update(|cx| view.read(cx).eval_seq);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            v.open_pattern_edit(pat, w, cx);
        })
    })
    .unwrap();
    for _ in 0..60 {
        draw(cx, window);
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    let (evals, busy, preview) = cx.update(|cx| {
        let v = view.read(cx);
        (v.eval_seq - start, v.eval_task.is_some(), v.pattern.as_ref().and_then(|p| p.preview.clone()))
    });
    assert!(!busy, "settled");
    assert!((1..=3).contains(&evals), "{evals} evaluations over 3 s, preview {preview:?}");
    assert_eq!(preview, Some(Ok(1)), "the preview's match");
}

/// A pinned Replicate (Part 2 on Part 1's top, scope Part 1): its one copy.
fn replicated_document(cx: &mut TestAppContext, name: &str) -> std::path::PathBuf {
    two_parts_document(cx, name, |ctx| {
        let face = |ctx: &mut Ctx, instance: &str, z: f64| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": instance, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (top, bottom) = (face(ctx, "Part 1 <1>", 1.0), face(ctx, "Part 2 <1>", -1.0));
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": top } }));
        call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": bottom }, "b": { "connector": "Mate connector 1" } }));
        call(ctx, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "replicate", "seeds": ["Part 2 <1>"], "scope_refs": [{ "instance": "Part 1 <1>" }] }));
    })
}

/// Live rp133-delete-copy s25: Delete with a Replicate's copy selected leaves it, still selected; rp133-suppress s24:
/// a suppressed Replicate's copies leave the instances.
#[gpui::test]
fn a_replicates_copy_stays_on_delete_and_goes_when_suppressed(cx: &mut TestAppContext) {
    let path = replicated_document(cx, "replicate-copy-delete");
    let (window, view) = open_assembly_with_front(cx, &path);
    let copy = cx.update(|cx| view.read(cx).assembly(cx).unwrap().patterns[0].generated[0].instance);
    cx.update(|cx| view.update(cx, |v, _| v.selected = vec![copy]));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::DeleteSelection), cx)).unwrap();
    cx.run_until_parked();
    let (count, selected) = cx.update(|cx| (view.read(cx).assembly(cx).unwrap().instances.len(), view.read(cx).selected.clone()));
    assert_eq!((count, selected), (3, vec![copy]));
    let related = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx))["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Replicate 1").map(|r| r["related"].clone());
    assert_eq!(related(cx), Some(true.into()), "its copy selected relates the Replicate's row (live rp517-copy-row-tip s17)");
    cx.update(|cx| view.update(cx, |v, _| v.selected.clear()));
    assert_eq!(related(cx), Some(false.into()));
    cx.update(|cx| view.update(cx, |v, cx| v.edit("Suppress Replicate 1", cx, |a| a.patterns[0].suppressed = true)));
    let names: Vec<String> = cx.update(|cx| view.read(cx).ui_state(cx))["assembly"]["instances"].as_array().unwrap().iter().map(|i| i["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(names, ["Part 1 <1>", "Part 2 <1>"]);
}

/// Live rp517-parts-pin s9: a click in the dialog under Parts to find match in leaves the field active, without the
/// keyboard.
#[gpui::test]
fn a_click_beside_replicates_fields_takes_the_keyboard_away(cx: &mut TestAppContext) {
    let path = replicated_document(cx, "replicate-beside");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            v.open_pattern_edit(pat, w, cx);
            v.pattern.as_mut().unwrap().active = Some(2);
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx))["focus"]["kind"].clone();
    assert_eq!(focus(cx), "field");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let beside = vcx.debug_bounds("pat-beside").expect("the room under the fields").center();
    vcx.simulate_click(beside, gpui_kit::Modifiers::default());
    assert_eq!(focus(cx), "none");
    assert_eq!(cx.update(|cx| view.read(cx).pattern.as_ref().unwrap().active), Some(2));
}

/// Live rp517-unsuppress s18: a suppressed Replicate's menu has no row for what it no longer shows.
#[gpui::test]
fn a_suppressed_replicates_menu_has_nothing_to_show_or_dissolve(cx: &mut TestAppContext) {
    let path = replicated_document(cx, "replicate-suppressed-menu");
    let (_window, view) = open_assembly_with_front(cx, &path);
    let menu = |cx: &mut TestAppContext| cx.update(|cx| labels(&view.read(cx).pattern_menu(view.read(cx).assembly(cx).unwrap().patterns[0].id, cx)));
    let before = menu(cx);
    for row in ["Isolate…", "Make transparent…", "Dissolve Replicate 1", "Zoom to selection", "Expand ▸", "Collapse ▸"] {
        assert!(before.iter().any(|l| l == row), "{row}: {before:?}");
    }
    cx.update(|cx| view.update(cx, |v, cx| v.edit("Suppress Replicate 1", cx, |a| a.patterns[0].suppressed = true)));
    let rows: Vec<String> = menu(cx).into_iter().filter(|l| l != "—").collect();
    assert_eq!(rows, ["Rename", "Edit…", "Hide", "Hide other instances", "Hide all instances", "Unsuppress", "Dynamic suppression ▸", "Add selection to folder…", "Delete"]);
}

/// Live rp517-chip-x s11: the × of a Replicate's first scope chip takes that one out and leaves the field with the
/// keyboard.
#[gpui::test]
fn a_replicates_scope_chip_goes_by_its_x(cx: &mut TestAppContext) {
    let path = replicated_document(cx, "replicate-chip-x");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            v.open_pattern_edit(pat, w, cx);
            let p = v.pattern.as_mut().unwrap();
            let seed = p.seeds[0];
            p.scope_refs.push(noshape_model::assembly::ScopeEntity { instance: seed, path: Vec::new(), entity: None });
            v.ui.keyboard_away = true;
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    let kept = cx.update(|cx| view.read(cx).pattern.as_ref().unwrap().scope_refs[1].clone());
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let x = vcx.debug_bounds("rep-scope-0-x").expect("the first chip's ×").center();
    vcx.simulate_click(x, gpui_kit::Modifiers::default());
    let (left, active, away) = cx.update(|cx| {
        let v = view.read(cx);
        let p = v.pattern.as_ref().unwrap();
        (p.scope_refs.clone(), p.active, v.ui.keyboard_away)
    });
    assert_eq!((left, active, away), (vec![kept], Some(2), false));
}

/// Live rp517-chip-x s13, hm1228-rp517-only40, -again20 and -farfirst: a face picked for Match individual faces keeps its copy's
/// number while the dialog is open, also when it is taken out, or taken out and picked again.
#[gpui::test]
fn a_replicates_copy_keeps_the_number_of_its_first_pick(cx: &mut TestAppContext) {
    use noshape_model::assembly::{PatternKind, ReplicateScope, ScopeEntity};
    /// Its picks (0, 1: the two matching faces), and the copies left at the end with their names.
    type Run = (&'static str, &'static [&'static [usize]], &'static [(usize, &'static str)]);
    let runs: [Run; 4] = [
        ("only", &[&[1]], &[(1, "Part 2 <2>")]),
        ("farther", &[&[1], &[1, 0]], &[(0, "Part 2 <3>"), (1, "Part 2 <2>")]),
        ("out", &[&[0], &[0, 1], &[1]], &[(1, "Part 2 <3>")]),
        ("again", &[&[0], &[0, 1], &[1], &[1, 0]], &[(0, "Part 2 <2>"), (1, "Part 2 <3>")]),
    ];
    for (run, picks, want) in runs {
        let path = two_parts_document(cx, &format!("replicate-numbers-{run}"), |ctx| {
            let face = |ctx: &mut Ctx, instance: &str, z: f64| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": instance, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
            let (top, bottom) = (face(ctx, "Part 1 <1>", 1.0), face(ctx, "Part 2 <1>", -1.0));
            call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1" }));
            call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": top } }));
            call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": bottom }, "b": { "connector": "Mate connector 1" } }));
            call(ctx, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "replicate", "seeds": ["Part 2 <1>"], "scope_refs": [{ "instance": "Part 1 <2>" }] }));
        });
        let (window, view) = open_assembly_with_front(cx, &path);
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let pat = v.assembly(cx).unwrap().patterns[0].clone();
                let faces: Vec<ScopeEntity> = pat
                    .generated
                    .iter()
                    .filter_map(|g| g.target.clone())
                    .map(|t| {
                        let on = match t.reference {
                            noshape_model::reference::Reference::Implicit { on, .. } => *on,
                            r => r,
                        };
                        ScopeEntity { instance: t.instance, path: t.path, entity: Some(on) }
                    })
                    .collect();
                assert_eq!(faces.len(), 2, "the other Part 1's top and bottom");
                v.edit("Clear", cx, |asm| {
                    if let PatternKind::Replicate { scope_refs, .. } = &mut asm.patterns[0].kind {
                        scope_refs.clear();
                    }
                    asm.sync_matched_pattern(pat.id, Vec::new());
                });
                let pat = v.assembly(cx).unwrap().patterns[0].clone();
                v.open_pattern_edit(pat, w, cx);
                v.pattern.as_mut().unwrap().scope = Some(ReplicateScope::IndividualFaces);
                for picked in picks {
                    v.pattern.as_mut().unwrap().scope_refs = picked.iter().map(|i| faces[*i].clone()).collect();
                    v.update_pattern_preview(cx);
                }
                let named = |asm: &noshape_model::assembly::Assembly| {
                    let copies = asm.patterns[0].generated.iter().map(|g| {
                        let at = faces.iter().position(|f| matches!((&f.entity, g.target.as_ref().map(|t| &t.reference)), (Some(e), Some(noshape_model::reference::Reference::Implicit { on, .. })) if **on == *e));
                        (at.expect("a picked face"), asm.instance(g.instance).unwrap().name.clone())
                    });
                    let mut copies: Vec<(usize, String)> = copies.collect();
                    copies.sort();
                    copies
                };
                let want: Vec<(usize, String)> = want.iter().map(|(i, n)| (*i, n.to_string())).collect();
                assert_eq!(named(&v.effective(cx).unwrap().0), want, "{run}: the preview's copies");
                v.accept_pattern(cx);
                assert_eq!(named(v.assembly(cx).unwrap()), want, "{run}: the copies made");
            })
        })
        .unwrap();
    }
}

/// Live hm1228-rp517-partstwo and -partsx: with Match faces in parts the copies on the part picked first are numbered first,
/// and a part taken out again keeps the numbers of all its copies.
#[gpui::test]
fn a_part_taken_out_of_a_replicate_keeps_its_copies_numbers(cx: &mut TestAppContext) {
    use noshape_model::assembly::{Assembly, ScopeEntity};
    /// Its picks (0, 1: Part 1 <2> and <3>, two matching faces each), and the copies left at the end: the part each is on.
    type Run = (&'static str, &'static [&'static [usize]], &'static [(usize, &'static str)]);
    let runs: [Run; 3] = [
        ("two", &[&[0], &[0, 1]], &[(0, "Part 2 <2>"), (0, "Part 2 <3>"), (1, "Part 2 <4>"), (1, "Part 2 <5>")]),
        ("turned", &[&[1], &[1, 0]], &[(0, "Part 2 <4>"), (0, "Part 2 <5>"), (1, "Part 2 <2>"), (1, "Part 2 <3>")]),
        ("out", &[&[0], &[0, 1], &[1]], &[(1, "Part 2 <4>"), (1, "Part 2 <5>")]),
    ];
    for (run, picks, want) in runs {
        let path = two_parts_document(cx, &format!("replicate-part-numbers-{run}"), |ctx| {
            let face = |ctx: &mut Ctx, instance: &str, z: f64| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": instance, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
            let (top, bottom) = (face(ctx, "Part 1 <1>", 1.0), face(ctx, "Part 2 <1>", -1.0));
            for _ in 0..2 {
                call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1" }));
            }
            call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": bottom }, "b": { "instance": "Part 1 <1>", "entity": top } }));
        });
        let (window, view) = open_assembly_with_front(cx, &path);
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let asm = v.assembly(cx).unwrap().clone();
                let id = |name: &str| asm.instances.iter().find(|i| i.name == name).unwrap().id;
                let (seed, parts) = (id("Part 2 <1>"), [id("Part 1 <2>"), id("Part 1 <3>")]);
                v.open_pattern(super::panels::PatternDialogKind::Replicate, w, cx);
                let p = v.pattern.as_mut().unwrap();
                p.seeds = vec![seed];
                p.mate = Some(asm.mates[0].id);
                for picked in picks {
                    v.pattern.as_mut().unwrap().scope_refs = picked.iter().map(|i| ScopeEntity { instance: parts[*i], path: Vec::new(), entity: None }).collect();
                    v.update_pattern_preview(cx);
                }
                let named = |asm: &Assembly| {
                    let on = |g: &noshape_model::assembly::PatternInstance| parts.iter().position(|p| g.target.as_ref().is_some_and(|t| t.instance == *p)).expect("a picked part");
                    let mut copies: Vec<(usize, String)> = asm.patterns[0].generated.iter().map(|g| (on(g), asm.instance(g.instance).unwrap().name.clone())).collect();
                    copies.sort();
                    copies
                };
                let want: Vec<(usize, String)> = want.iter().map(|(i, n)| (*i, n.to_string())).collect();
                assert_eq!(named(&v.effective(cx).unwrap().0), want, "{run}: the preview's copies");
                v.accept_pattern(cx);
                assert_eq!(named(v.assembly(cx).unwrap()), want, "{run}: the copies made");
            })
        })
        .unwrap();
    }
}

/// Live hm1231-asm-replface-two and -x: with Match edges on face the copies on the face picked first are numbered first, and
/// a face taken out again keeps the numbers of all its copies. Match faces in features (-replfeatflat-two, -x) does the same.
#[gpui::test]
fn a_face_or_feature_taken_out_of_a_replicate_keeps_its_copies_numbers(cx: &mut TestAppContext) {
    use noshape_model::assembly::{Assembly, ReplicateScope, ScopeEntity};
    use noshape_model::reference::Reference;
    /// Its picks (0, 1: the top and the bottom of Part 1 <2>, two matching edges each; or two features, two studs each), and
    /// the numbers left at the end.
    type Run = (&'static str, &'static [&'static [usize]], &'static [(usize, &'static str)]);
    let runs: [Run; 4] = [
        ("two", &[&[0], &[0, 1]], &[(0, "Part 2 <2>"), (0, "Part 2 <3>"), (1, "Part 2 <4>"), (1, "Part 2 <5>")]),
        ("turned", &[&[1], &[1, 0]], &[(0, "Part 2 <4>"), (0, "Part 2 <5>"), (1, "Part 2 <2>"), (1, "Part 2 <3>")]),
        ("turned at once", &[&[1, 0]], &[(0, "Part 2 <4>"), (0, "Part 2 <5>"), (1, "Part 2 <2>"), (1, "Part 2 <3>")]),
        ("out", &[&[0], &[0, 1], &[1]], &[(1, "Part 2 <4>"), (1, "Part 2 <5>")]),
    ];
    for ((run, picks, want), features) in runs.into_iter().flat_map(|r| [(r, false), (r, true)]) {
        // The faces picked, and what matches the seed's target there: the edges along X, or the tops of the feature's studs.
        let mut faces: Vec<(Reference, Vec<Reference>)> = Vec::new();
        let path = two_parts_document(cx, &format!("replicate-numbers-{run}-{features}"), |ctx| {
            let find = |ctx: &mut Ctx, args: Value| call(ctx, "assembly_entities", args);
            if features {
                for x in [5, 25] {
                    let sk = call(ctx, "sketch_create", json!({ "tab": "Part Studio 1", "plane": "plane:top" }))["sketch"].clone();
                    let studs = json!([{ "tool": "circle", "points": [[x, 10], [x + 3, 10]] }, { "tool": "circle", "points": [[x + 10, 10], [x + 13, 10]] }]);
                    let d = call(ctx, "sketch_draw", json!({ "tab": "Part Studio 1", "sketch": sk, "shapes": studs }));
                    let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
                    let params = json!({ "entities": regions, "depth": "15 mm", "operationType": "ADD", "defaultScope": true });
                    call(ctx, "feature_add", json!({ "tab": "Part Studio 1", "type": "extrude", "params": params }));
                }
                let foot = find(ctx, json!({ "tab": "Assembly 1", "instance": "Part 2 <1>", "kind": "faces", "normal": [0, 0, -1] }))["faces"][0]["id"].clone();
                let mut top = |x: i32| find(ctx, json!({ "tab": "Assembly 1", "instance": "Part 1 <1>", "kind": "faces", "at": [[x, 10, 15]] }))["faces"][0]["id"].clone();
                let stud = top(5);
                for x in [5, 25] {
                    let on = [x, x + 10].map(|x| noshape_ops::refs::parse(&top(x)).unwrap()).to_vec();
                    faces.push((on[0].clone(), on));
                }
                call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1" }));
                call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": foot }, "b": { "instance": "Part 1 <1>", "entity": stud } }));
                return;
            }
            let edge = find(ctx, json!({ "tab": "Assembly 1", "instance": "Part 1 <1>", "kind": "edges", "direction": [1, 0, 0] }))["edges"][0]["id"].clone();
            let foot = find(ctx, json!({ "tab": "Assembly 1", "instance": "Part 2 <1>", "kind": "faces", "normal": [0, 0, -1] }))["faces"][0]["id"].clone();
            call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1" }));
            call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": foot }, "b": { "instance": "Part 1 <1>", "entity": edge } }));
            for z in [1, -1] {
                let face = find(ctx, json!({ "tab": "Assembly 1", "instance": "Part 1 <2>", "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
                let face = noshape_ops::refs::parse(&face).unwrap();
                faces.push((face, Vec::new()));
            }
        });
        let (window, view) = open_assembly_with_front(cx, &path);
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let asm = v.assembly(cx).unwrap().clone();
                let id = |name: &str| asm.instances.iter().find(|i| i.name == name).unwrap().id;
                let (seed, block) = (id("Part 2 <1>"), id("Part 1 <2>"));
                let body = v.result.occurrences.iter().find(|o| o.path == [block]).and_then(|o| o.context.body(&o.body)).unwrap();
                let around = body.shape.edge_faces().unwrap();
                for (face, edges) in faces.iter_mut().filter(|_| !features) {
                    let i = body.faces.iter().position(|f| Reference::Face((**f).clone()) == *face).unwrap() as u32;
                    edges.extend(around.iter().zip(&body.edges).filter(|(on, _)| on.contains(&i)).map(|(_, e)| Reference::Edge((**e).clone())));
                }
                v.open_pattern(super::panels::PatternDialogKind::Replicate, w, cx);
                let p = v.pattern.as_mut().unwrap();
                p.seeds = vec![seed];
                p.mate = Some(asm.mates[0].id);
                p.scope = features.then_some(ReplicateScope::FacesInFeatures);
                for picked in picks {
                    v.pattern.as_mut().unwrap().scope_refs = picked.iter().map(|i| ScopeEntity { instance: block, path: Vec::new(), entity: Some(faces[*i].0.clone()) }).collect();
                    v.update_pattern_preview(cx);
                }
                let named = |asm: &Assembly| {
                    let on = |g: &noshape_model::assembly::PatternInstance| {
                        let target = match &g.target.as_ref().unwrap().reference {
                            Reference::Implicit { on, .. } => &**on,
                            r => r,
                        };
                        faces.iter().position(|(_, edges)| edges.contains(target)).expect("a match of a pick")
                    };
                    let mut copies: Vec<(usize, String)> = asm.patterns[0].generated.iter().map(|g| (on(g), asm.instance(g.instance).unwrap().name.clone())).collect();
                    copies.sort();
                    copies
                };
                let want: Vec<(usize, String)> = want.iter().map(|(i, n)| (*i, n.to_string())).collect();
                assert_eq!(named(&v.effective(cx).unwrap().0), want, "{run}, features {features}: the preview's copies");
                v.accept_pattern(cx);
                assert_eq!(named(v.assembly(cx).unwrap()), want, "{run}, features {features}: the copies made");
            })
        })
        .unwrap();
    }
}

/// The op numbers the copies as the dialog does: the part named first comes first.
#[gpui::test]
fn a_replicate_op_numbers_the_first_parts_copies_first(cx: &mut TestAppContext) {
    let mut names = Vec::new();
    two_parts_document(cx, "replicate-op-numbers", |ctx| {
        let face = |ctx: &mut Ctx, instance: &str, z: f64| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": instance, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (top, bottom) = (face(ctx, "Part 1 <1>", 1.0), face(ctx, "Part 2 <1>", -1.0));
        for _ in 0..2 {
            call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1" }));
        }
        call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": bottom }, "b": { "instance": "Part 1 <1>", "entity": top } }));
        let scope = json!([{ "instance": "Part 1 <3>" }, { "instance": "Part 1 <2>" }]);
        call(ctx, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "replicate", "seeds": ["Part 2 <1>"], "scope_refs": scope }));
        let doc = &ctx.doc(None).unwrap().session.doc;
        let noshape_model::TabContent::Assembly(asm) = &doc.tab(noshape_ops::doc::find_tab(doc, "Assembly 1").unwrap()).unwrap().content else { unreachable!() };
        let name = |id| asm.instance(id).unwrap().name.clone();
        names = asm.patterns[0].generated.iter().map(|g| (name(g.target.as_ref().unwrap().instance), name(g.instance))).collect();
        names.sort();
    });
    let want = [("Part 1 <2>", "Part 2 <4>"), ("Part 1 <2>", "Part 2 <5>"), ("Part 1 <3>", "Part 2 <2>"), ("Part 1 <3>", "Part 2 <3>")];
    assert_eq!(names, want.map(|(a, b)| (a.to_string(), b.to_string())));
}

/// Live rp133-reedit-individual s26: a re-edited Replicate whose scope is cleared (another match mode) shows no copies.
#[gpui::test]
fn a_reedited_replicate_without_its_scope_previews_no_copies(cx: &mut TestAppContext) {
    let path = replicated_document(cx, "replicate-reedit-unscoped");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            v.open_pattern_edit(pat, w, cx);
        })
    })
    .unwrap();
    let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).effective(cx).unwrap().0.instances.len());
    assert_eq!(count(cx), 3);
    cx.update(|cx| view.update(cx, |v, _| v.pattern.as_mut().unwrap().scope_refs.clear()));
    assert_eq!(count(cx), 2);
    let listed = cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].as_array().map(Vec::len));
    assert_eq!(listed, Some(2), "the script's state lists the preview's copies");
}

/// Live rp517-reedit-add s14 to s16, its words hm1229-asm-replicate-redtips: the mate's other part picked into a re-edited Replicate's Instances leaves nothing
/// to match: the mate field, the title and the row red, ✓ on, and no copy once it is pressed.
#[gpui::test]
fn a_replicate_with_both_parts_of_its_mate_picked_is_in_error(cx: &mut TestAppContext) {
    let path = replicated_document(cx, "replicate-both-parts");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            v.open_pattern_edit(pat, w, cx);
        })
    })
    .unwrap();
    let settle = |cx: &mut TestAppContext| {
        for _ in 0..20 {
            draw(cx, window);
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            cx.run_until_parked();
        }
        cx.update(|cx| view.read(cx).ui_state(cx))
    };
    let field = |state: &Value| state["dialog"]["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Mate to be matched").cloned().unwrap();
    let row = |state: &Value| state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Replicate 1").cloned().unwrap();
    let before = settle(cx);
    assert_eq!((&field(&before)["state"], &before["dialog"]["titleState"], &row(&before)["state"]), (&json!("ok"), &json!("ok"), &json!("ok")));
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.selected = vec![instance(v, "Part 2 <1>", cx), instance(v, "Part 1 <1>", cx)];
            cx.notify();
        })
    });
    let picked = settle(cx);
    assert_eq!(picked["dialog"]["fields"][0]["items"], json!(["Part 2 <1>", "Part 1 <1>"]));
    assert_eq!((&field(&picked)["state"], &picked["dialog"]["titleState"], &row(&picked)["state"]), (&json!("error"), &json!("error"), &json!("error")));
    assert_eq!(field(&picked)["items"], field(&before)["items"], "the mate stays named");
    assert_eq!(picked["dialog"]["ok"], json!("enabled"));
    let words = cx.update(|cx| {
        let v = view.read(cx);
        v.pattern_regen_error(v.pattern.as_ref().unwrap(), cx)
    });
    assert_eq!(words.as_deref(), Some("Invalid mate to be matched."), "after \"Replicate 1 did not regenerate properly: \"");
    let row_tip = |cx: &mut TestAppContext| {
        crate::ui_script::clear_tooltip();
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = vcx.debug_bounds("pattern-row Replicate 1").expect("Replicate 1's row");
        vcx.simulate_mouse_move(gpui_kit::point(b.center().x, b.bottom() + gpui_kit::px(200.)), None, gpui_kit::Modifiers::default());
        vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(1500));
        draw(cx, window);
        crate::ui_script::shown_tooltip()
    };
    assert_eq!(row_tip(cx).as_deref(), Some("Replicate 1 has error: Invalid mate to be matched."), "the dialog open");
    cx.update(|cx| view.update(cx, |v, cx| v.accept_pattern(cx)));
    let after = settle(cx);
    assert_eq!(row(&after)["state"], json!("error"));
    assert_eq!(row_tip(cx).as_deref(), Some("Replicate 1 has error: Invalid mate to be matched."), "after ✓");
    assert_eq!(after["assembly"]["instances"].as_array().map(Vec::len), Some(2), "no copies");
}

/// Live rp517-repick-removes s12: a face picked on the preview's copy, not yet an instance, names the copy ("Face of
/// Part 2 <2>").
#[gpui::test]
fn a_scope_pick_on_the_preview_copy_names_the_copy(cx: &mut TestAppContext) {
    let path = replicated_document(cx, "replicate-copy-name");
    let (window, view) = open_assembly_with_front(cx, &path);
    for _ in 0..20 {
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    let name = cx.update(|cx| {
        let v = view.read(cx);
        let copy = v.assembly(cx).unwrap().patterns[0].generated[0].instance;
        let pick = noshape_model::assembly::ScopeEntity { instance: copy, path: Vec::new(), entity: None };
        v.scope_entity_name(&pick, &std::collections::HashMap::new())
    });
    assert_eq!(name, "Part 2 <2>");
    let related = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx))["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Replicate 1").map(|r| r["related"].clone());
    assert_eq!(related(cx), Some(false.into()));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pat = v.assembly(cx).unwrap().patterns[0].clone();
            let copy = pat.generated[0].instance;
            v.open_pattern_edit(pat, w, cx);
            v.pattern.as_mut().unwrap().scope_refs.push(noshape_model::assembly::ScopeEntity { instance: copy, path: Vec::new(), entity: None });
        })
    })
    .unwrap();
    assert_eq!(related(cx), Some(true.into()), "a face of its copy in the scope relates the Replicate's row (live rp517-repick-removes s12)");
}

/// Live mistake-asm-mate-connector-realign-edge s11 (ASM-MISTAKE-ERRORS): a connector realigned onto another instance
/// is red, and its row's tooltip is live's flyout: the error, then "On entity", "Realign", "Move".
#[gpui::test]
fn a_connector_realigned_onto_another_instance_shows_its_error_flyout(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mc-realign-tip", |ctx| {
        let face = call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": "Part 1 <1>", "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": face } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let other = instance(v, "Part 2 <1>", cx);
            let face = v.result.occurrences.iter().find(|o| o.top() == other).unwrap().face_refs[0].clone();
            v.edit("Realign : Mate connector 1", cx, |a| a.connectors[0].primary_axis = Some(noshape_model::assembly::MateConnectorRef::on(other, Vec::new(), face)));
        })
    });
    for _ in 0..600 {
        if cx.update(|cx| view.read(cx).result.connectors.iter().any(|c| c.message.is_some())) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    draw(cx, window);
    crate::ui_script::clear_tooltip();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("amc-row Mate connector 1").expect("Mate connector 1's row");
    vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(1500));
    draw(cx, window);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Mate connector 1 has error: Mate connector cannot be defined on multiple instances. On entity Realign Move"));
}

/// Live hm1224-asm-ctrlbox2 s43 (two takes, nine hovers each): a connector's row that is in order shows its flyout too:
/// its name, then "On entity"; Realign and Move show once one is ticked.
#[gpui::test]
fn a_connectors_row_shows_its_flyout(cx: &mut TestAppContext) {
    use crate::assembly_flyout::FlyRow;
    let path = two_parts_document(cx, "mc-row-tip", |ctx| {
        let face = call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": "Part 1 <1>", "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": face } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    crate::ui_script::clear_tooltip();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("amc-row Mate connector 1").expect("Mate connector 1's row");
    vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(1500));
    draw(cx, window);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Mate connector 1 On entity Realign Move"));
    let mut c = cx.update(|cx| view.read(cx).assembly(cx).unwrap().connectors[0].clone());
    let rows = |c: &noshape_model::assembly::AsmMateConnector| super::panels::connector_flyout(c, None).1;
    assert_eq!(rows(&c), vec![FlyRow::Text("On entity".into())], "at its defaults");
    c.primary_axis = Some(c.on.clone());
    assert_eq!(rows(&c), vec![FlyRow::Text("On entity".into()), FlyRow::Check("Realign".into(), true), FlyRow::Check("Move".into(), false)], "realigned");
}

/// Live msa436-mate-connector-face s10: a click on a mate connector's row selects it, a FEATURE named as the row.
#[gpui::test]
fn a_connector_rows_click_selects_it_as_a_feature(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mc-row-select", |ctx| {
        let face = call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": "Part 1 <1>", "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": face } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("amc-row Mate connector 1").expect("Mate connector 1's row");
    vcx.simulate_click(b.center(), gpui_kit::Modifiers::none());
    draw(cx, window);
    let sel = cx.update(|cx| view.read(cx).ui_state(cx)["selection"].clone());
    assert_eq!(sel["count"], 1, "{sel}");
    assert_eq!((sel["items"][0]["kind"].as_str(), sel["items"][0]["owner"].as_str()), (Some("FEATURE"), Some("Mate connector 1")), "{sel}");
}

/// Live hm1224-asm-ctrlbox2 s44-s51 (two takes alike): an empty click in the graphics area keeps a selected mate connector;
/// Space clears it.
#[gpui::test]
fn an_empty_click_keeps_a_selected_mate_connector(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mc-empty-click", |ctx| {
        let face = call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": "Part 1 <1>", "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": face } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("amc-row Mate connector 1").expect("Mate connector 1's row");
    vcx.simulate_click(b.center(), gpui_kit::Modifiers::none());
    draw(cx, window);
    let owners = |cx: &mut TestAppContext| -> Vec<Value> {
        let sel = cx.update(|cx| view.read(cx).ui_state(cx)["selection"].clone());
        sel["items"].as_array().unwrap().iter().map(|i| i["owner"].clone()).collect()
    };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.click_select(None, glam::DVec2::new(20.0, 20.0), false, w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(owners(cx), vec![json!("Mate connector 1")], "after an empty click");
    cx.update_window(window, |_, w, cx| {
        w.focus(&view.read(cx).focus.clone(), cx);
        w.dispatch_action(Box::new(crate::actions::ClearSelection), cx);
    })
    .unwrap();
    draw(cx, window);
    assert!(owners(cx).is_empty(), "after Space");
}

/// Live msa436-mate-connector-face s12: a mate connector's row selected, then a face clicked: both are selected, the
/// connector first.
#[gpui::test]
fn a_face_clicked_joins_a_selected_connector_row(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let path = two_parts_document(cx, "mc-row-then-face", |ctx| {
        let face = call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": "Part 1 <1>", "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        call(ctx, "assembly_mate_connector", json!({ "tab": "Assembly 1", "on": { "instance": "Part 1 <1>", "entity": face } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("amc-row Mate connector 1").expect("Mate connector 1's row");
    vcx.simulate_click(b.center(), gpui_kit::Modifiers::none());
    draw(cx, window);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let top = face_connector(v, "Part 2 <1>", true, cx);
            let Reference::Implicit { on, .. } = &top.reference else { panic!("an implicit connector") };
            let id = instance(v, "Part 2 <1>", cx);
            let occ = v.result.occurrences.iter().position(|o| o.top() == id).unwrap();
            v.select_entity(AsmPickTarget { path: vec![id], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None });
        })
    });
    draw(cx, window);
    let sel = cx.update(|cx| view.read(cx).ui_state(cx)["selection"].clone());
    let items: Vec<(Value, Value)> = sel["items"].as_array().unwrap().iter().map(|i| (i["kind"].clone(), i["owner"].clone())).collect();
    assert_eq!(items, vec![(json!("FEATURE"), json!("Mate connector 1")), (json!("FACE"), json!("Part 2"))], "{sel}");
}

/// Live msa436-instance-row s4: picks read in click order, the row clicked first before the face picked after it.
#[gpui::test]
fn an_instance_row_then_a_face_read_in_click_order(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let path = two_parts_document(cx, "row-then-face", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::none());
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let top = face_connector(v, "Part 1 <1>", true, cx);
            let Reference::Implicit { on, .. } = &top.reference else { panic!("an implicit connector") };
            let id = instance(v, "Part 1 <1>", cx);
            let occ = v.result.occurrences.iter().position(|o| o.top() == id).unwrap();
            v.select_entity(AsmPickTarget { path: vec![id], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None });
        })
    });
    draw(cx, window);
    let sel = cx.update(|cx| view.read(cx).ui_state(cx)["selection"].clone());
    let items: Vec<(Value, Value)> = sel["items"].as_array().unwrap().iter().map(|i| (i["kind"].clone(), i["owner"].clone())).collect();
    assert_eq!(items, vec![(json!("INSTANCE"), json!("Part 2 <1>")), (json!("FACE"), json!("Part 1"))], "{sel}");
}

/// Live mistake-asm-replicate-features-nothing s5: with the instances picked, Match faces in features gives the scope's
/// field the keyboard (with none picked it stays on the dropdown: live asm-replicate-match-features).
#[gpui::test]
fn a_replicate_scope_change_after_the_seed_focuses_the_scope_field(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "replicate-scope-focus", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::panels::PatternDialogKind::Replicate, w, cx))).unwrap();
    let pick = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| v.replicate_select.update(cx, |_, cx| cx.emit(crate::os_select::OsSelectEvent::Picked("Match faces in features".into())))));
        draw(cx, window);
        cx.update(|cx| view.read(cx).ui_state(cx)["focus"]["label"].clone())
    };
    assert_eq!(pick(cx), Value::Null, "no instances: the dropdown keeps it");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 1 <1>", cx);
            let s = v.pattern.as_mut().unwrap();
            s.seeds = vec![pin];
            s.mate = Some(noshape_model::assembly::MateId(9_000));
            s.scope = None;
        })
    });
    assert_eq!(pick(cx), json!("Features to find match in"));
}

/// Live rp133-peek1 s7: Esc on Replicate's open match list leaves the keyboard in the scope box (unlabelled), not on
/// the Instances field.
#[gpui::test]
fn esc_on_the_replicate_match_list_keeps_the_keyboard_in_its_box(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "replicate-scope-esc", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::panels::PatternDialogKind::Replicate, w, cx))).unwrap();
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["focus"]["label"].clone());
    assert_eq!(focus(cx), json!("Instances"));
    cx.update(|cx| view.update(cx, |v, cx| v.replicate_select.update(cx, |_, cx| cx.emit(crate::os_select::OsSelectDismissed))));
    draw(cx, window);
    assert_eq!(focus(cx), Value::Null);
}

/// Live mistake-asm-replicate-no-other-hole s6: a target scope with no match turns the dialog's title red (its tooltip
/// "Replicate 1 did not regenerate properly: Selected target did not contain identical geometry."), not the field.
#[gpui::test]
fn a_replicate_scope_with_no_match_turns_the_title_red(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "replicate-no-match", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::panels::PatternDialogKind::Replicate, w, cx))).unwrap();
    let state = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let (pin, block) = (instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx));
            let s = v.pattern.as_mut().unwrap();
            s.seeds = vec![pin];
            s.mate = Some(noshape_model::assembly::MateId(9_000));
            s.scope_refs = vec![noshape_model::assembly::ScopeEntity { instance: block, path: Vec::new(), entity: None }];
            s.preview = Some(Err("Selected target did not contain identical geometry.".into()));
            let s = v.pattern.as_ref().unwrap();
            (v.pattern_regen_error(s, cx), v.ui_state(cx))
        })
    });
    assert_eq!(state.0.as_deref(), Some("Selected target did not contain identical geometry."));
    let dialog = &state.1["dialog"];
    assert_eq!(dialog["titleState"], json!("error"), "{dialog}");
    let field = dialog["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Parts to find match in").cloned();
    assert_eq!(field.map(|f| f["state"].clone()), Some(json!("ok")), "{dialog}");
    // Its row in the list is red too.
    let row = state.1["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Replicate 1").cloned();
    assert_eq!(row.map(|r| r["state"].clone()), Some(json!("error")), "{}", state.1["features"]);
}

/// Live asm-measure-face-cylinder-panel (ASM-MEASURE-BRACKET-KEY): two faces picked, `[` opens Measure with both and
/// its "Select entities to measure" field focused; Escape closes it.
#[gpui::test]
fn the_bracket_key_opens_measure_on_the_picked_faces(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "measure-key", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.entity_sel = ["Part 1 <1>", "Part 2 <1>"]
                .iter()
                .map(|n| {
                    let id = instance(v, n, cx);
                    let occ = v.result.occurrences.iter().find(|o| o.top() == id).unwrap();
                    (vec![id], occ.face_refs[0].clone())
                })
                .collect();
            let f = v.focus.clone();
            w.focus(&f, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    // (`[` is bound in the app's Workspace context: MeasureTool.)
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::MeasureTool), cx)).unwrap();
    draw(cx, window);
    let (picks, state) = cx.update(|cx| (view.read(cx).ui.measure.as_ref().map(Vec::len), view.read(cx).ui_state(cx)));
    assert_eq!(picks, Some(2), "Measure opened on both faces");
    assert_eq!(state["focus"]["label"], "Select entities to measure", "{}", state["focus"]);
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::Cancel), cx)).unwrap();
    draw(cx, window);
    let state = cx.update(|cx| view.read(cx).ui_state(cx));
    assert!(cx.update(|cx| view.read(cx).ui.measure.is_none()), "Escape closes it");
    assert_ne!(state["focus"]["label"], "Select entities to measure");
}

/// The Mass and section properties dialog's values are worked out off the UI thread, once per selection: the frame
/// that opens it draws with them pending.
#[gpui::test]
fn assembly_mass_properties_dont_hold_up_the_frame(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "mass-off-thread");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selected = vec![instance(v, "Part 1 <1>", cx)];
            v.toggle_mass(w, cx);
        })
    })
    .unwrap();
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.update(|cx| assert!(view.read(cx).ui.mass_job.as_ref().is_some_and(|j| j.value.is_none()), "worked out in the frame"));
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).ui.mass_job.as_ref().and_then(|j| j.value.clone()).and_then(|(m, _)| m).is_some(), "the values arrived"));
    // The suite reads it as live's recorder (mass-properties-asm-two-instances): its 21 fields, the instances, the values.
    draw(cx, window);
    let state = cx.update(|cx| view.read(cx).ui_state(cx));
    let d = state["dialog"].clone();
    // Its Instances field takes picks without the keyboard (live: focus none).
    assert_ne!(state["focus"]["label"], "Instances to measure", "{}", state["focus"]);
    assert_eq!((d["title"].as_str(), d["tabs"][0]["selected"].as_bool(), d["fields"].as_array().map(Vec::len)), (Some("Mass and section properties"), Some(true), Some(21)), "{d}");
    assert_eq!((d["fields"][0]["label"].as_str(), d["fields"][0]["items"].clone()), (Some("Instances to measure"), serde_json::json!(["Part 1 <1>"])), "{d}");
    assert!(d["fields"][5]["label"] == "Volume" && d["fields"][5]["text"].as_str().is_some_and(|t| t.ends_with('³')), "{d}");
    assert_eq!((d["fields"][3]["label"].as_str(), d["fields"][3]["state"].as_str(), d["ok"].as_str()), (Some("Mass"), Some("disabled"), Some("disabled")), "{d}");
}

/// ASM-MASS-FIELD-AND-PROPERTIES: Properties… of an instance shows the values of the instance's own configuration, and
/// its Save leaves the configured fields to their table.
#[gpui::test]
fn an_instances_properties_are_its_configurations(cx: &mut TestAppContext) {
    let tab = "Part Studio 1";
    let path = two_parts_document(cx, "instance-props-config", |ctx| {
        call(ctx, "config_add_input", json!({ "tab": tab, "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": tab, "input": "Size", "name": "Large" }));
        let parts = call(ctx, "query_parts", json!({ "tab": tab }));
        let part = parts["parts"].as_array().unwrap().iter().find(|p| p["name"] == "Part 2").unwrap()["id"].clone();
        for (property, value) in [("Description", "The large one"), ("Material", "Steel"), ("Mass", "0.5 kg")] {
            call(ctx, "part_configured_properties", json!({ "tab": tab, "part": part, "action": "configure_property", "property": property }));
            call(ctx, "part_configured_properties", json!({ "tab": tab, "part": part, "action": "set", "property": property, "configuration": { "Size": "Large" }, "value": value }));
        }
        call(ctx, "assembly_insert", json!({ "source": tab, "part": "Part 2", "configuration": { "Size": "Large" } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.edit_document("Units", cx, |doc| doc.settings.units.other[2].0 = 2)));
    let open = |cx: &mut TestAppContext, name: &str| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_instance_metadata(instance(v, name, cx), w, cx))).unwrap();
        draw(cx, window);
        crate::properties_dialog::open_form().expect("Properties…")
    };
    let read = |cx: &mut TestAppContext, name: &str| {
        let form = open(cx, name);
        let fields = cx.update(|cx| form.read(cx).embedded_fields(cx));
        cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::close_dialog(w, cx)).unwrap();
        draw(cx, window);
        ["Description", "Material", "Mass"].map(|label| fields.iter().find(|f| f["label"] == label).and_then(|f| f["value"].as_str()).unwrap_or_default().to_string())
    };
    let large = read(cx, "Part 2 <2>");
    assert_eq!((large[0].as_str(), large[1].as_str()), ("The large one", "Steel"));
    // In the document's mass unit, rounded (live hm1228-asm-cfginst).
    assert_eq!(large[2], "1.102 lb");
    let small = read(cx, "Part 2 <1>");
    assert!(small[0] != "The large one" && small[1] != "Steel" && small[2] != "1.102 lb", "{small:?}");
    // The part number edited on Large: the part's own description and mass stay unset.
    let form = open(cx, "Part 2 <2>");
    cx.update_window(window, |_, w, cx| form.update(cx, |f, cx| f.focus_field("Part number", w, cx))).unwrap();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("Q7");
    cx.update_window(window, |_, w, cx| form.update(cx, |f, cx| f.press_save(true, w, cx))).unwrap();
    draw(cx, window);
    let own = cx.update(|cx| {
        let doc = &view.read(cx).doc.read(cx).session.doc;
        doc.tabs.iter().find_map(|t| match &t.content {
            noshape_model::TabContent::PartStudio(ps) => ps.part_properties.values().find(|p| p.part_number.as_deref() == Some("Q7")).cloned(),
            _ => None,
        })
    });
    let own = own.expect("the part number saved");
    assert_eq!((own.description, own.mass_override), (None, None));
    assert_eq!(read(cx, "Part 2 <2>"), large);
    assert_eq!(read(cx, "Part 2 <1>"), small);
    // It is the part's own: the other instance shows it too (live 12-28).
    let form = open(cx, "Part 2 <1>");
    assert_eq!(cx.update(|cx| form.read(cx).values(cx)).part_number, "Q7");
}

/// Live asm-menu-switch-to-part-studio: an instance's Switch to Part Studio opens that Part Studio with its part
/// selected (the event carries the part).
#[gpui::test]
fn switch_to_part_studio_carries_the_part(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "switch-part");
    let got: std::rc::Rc<std::cell::RefCell<Vec<String>>> = Default::default();
    let g = got.clone();
    let _sub = cx.update(|cx| {
        cx.subscribe(&view, move |_, ev: &super::AssemblyViewEvent, _| {
            g.borrow_mut().push(match ev {
                super::AssemblyViewEvent::ShowPart(_, body) => format!("show {body:?}"),
                super::AssemblyViewEvent::WhereUsed(_, body) => format!("where used {body:?}"),
                super::AssemblyViewEvent::ActivateTab(_) => "activate".into(),
                super::AssemblyViewEvent::WhereUsedTab(t) => format!("where used {t:?}"),
                super::AssemblyViewEvent::WhereUsedLinked(_, name) => format!("where used {name}"),
                super::AssemblyViewEvent::EditInContext(..) | super::AssemblyViewEvent::EditInContextOther(..) => "context".into(),
            })
        })
    });
    let body = cx.update(|cx| {
        let v = view.read(cx);
        let id = instance(v, "Part 2 <1>", cx);
        match &v.assembly(cx).unwrap().instance(id).unwrap().source {
            noshape_model::assembly::InstanceSource::Part { body, .. } => body.clone(),
            s => panic!("{s:?}"),
        }
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 2 <1>", cx);
            let menu = v.instance_menu(id, false, cx);
            // Live Pro (asm-menu-release 11-19): the list's Where used… right after Export…, no Release….
            let labels: Vec<&str> = menu.iter().filter_map(|e| match e {
                super::behaviors::MenuEntry::Item { label, .. } => Some(label.as_str()),
                _ => None,
            }).collect();
            let at = labels.iter().position(|l| *l == "Export…").expect("Export…");
            assert_eq!(labels.get(at + 1), Some(&"Where used…"), "{labels:?}");
            assert!(!labels.contains(&"Release…"), "{labels:?}");
            for name in ["Switch to Part Studio 1", "Where used…"] {
                let Some(super::behaviors::MenuEntry::Item { act, .. }) = menu.iter().find(|e| matches!(e, super::behaviors::MenuEntry::Item { label, .. } if label == name)) else { panic!("{name}") };
                let act = act.clone();
                act(v, w, cx);
            }
        })
    })
    .unwrap();
    cx.run_until_parked();
    // Live asm-instance-menu-where-used: the list's Where used… opens the rail's panel on the Part Studio, in place.
    let studio = cx.update(|cx| match &view.read(cx).assembly(cx).unwrap().instance(instance(view.read(cx), "Part 2 <1>", cx)).unwrap().source {
        noshape_model::assembly::InstanceSource::Part { studio, .. } => *studio,
        s => panic!("{s:?}"),
    });
    assert_eq!(*got.borrow(), [format!("show {body:?}"), format!("where used {studio:?}")]);
    // A subassembly of this document: its list menu's Where used… after Export…, on the subassembly (live Pro
    // asm-menu-unlock 11-26).
    got.borrow_mut().clear();
    let sub = cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 2 <1>", cx);
            v.move_ids_to_new_subassembly(vec![id], cx);
            let (id, tab) = v.assembly(cx).unwrap().instances.iter().find_map(|i| match i.source {
                noshape_model::assembly::InstanceSource::Assembly { assembly, .. } => Some((i.id, assembly)),
                _ => None,
            }).expect("the subassembly");
            let menu = v.instance_menu(id, false, cx);
            let labels: Vec<&str> = menu.iter().filter_map(|e| match e {
                super::behaviors::MenuEntry::Item { label, .. } => Some(label.as_str()),
                _ => None,
            }).collect();
            let at = labels.iter().position(|l| *l == "Export…").expect("Export…");
            assert_eq!(labels.get(at + 1), Some(&"Where used…"), "{labels:?}");
            let Some(super::behaviors::MenuEntry::Item { act, .. }) = menu.iter().find(|e| matches!(e, super::behaviors::MenuEntry::Item { label, .. } if label == "Where used…")) else { panic!("Where used…") };
            act.clone()(v, w, cx);
            tab
        })
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(*got.borrow(), [format!("where used {sub:?}")]);
}

/// Show center of mass in an assembly (lead 11-10, the synchronous calls list): each part's own center is worked out
/// off the UI thread once; the marker comes when known, and a re-evaluation (a drag moves parts) weighs the moved
/// centers again without measuring the parts again.
#[gpui::test]
fn assembly_center_of_mass_is_worked_out_off_the_click(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "com-off-thread");
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_center_of_mass(Vec::new(), cx)));
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.com.is_none() && v.ui.com_task.is_some() && v.ui.com_ids.is_some(), "worked out on the click");
    });
    draw(cx, window);
    let parts = cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.com.is_some(), "the marker");
        v.ui.com_parts.len()
    });
    // Part 1 and Part 2 (its pattern copy shares Part 2's model): each measured once.
    assert_eq!(parts, 2, "each part's own center remembered");
    // The same result again (as after a drag's solve): the marker at once, nothing measured again.
    cx.update(|cx| view.update(cx, |v, cx| v.refresh_center_of_mass(cx)));
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.com.is_some() && v.ui.com_task.is_none(), "weighed again without measuring");
    });
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_center_of_mass(Vec::new(), cx)));
    cx.update(|cx| assert!(view.read(cx).ui.com.is_none() && view.read(cx).ui.com_ids.is_none(), "hidden"));
}

/// Live 2464: another document's part has Update linked document…, Open linked document, Pin reference and Create
/// Drawing of <part>… in its menu; pinned, the menu says Unpin reference and the Reference manager leaves it on V1.
#[gpui::test]
fn another_documents_part_pins_its_reference(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-pin");
    std::fs::create_dir_all(&dir).unwrap();
    let (src, top) = (dir.join("src.noshape"), dir.join("top.noshape"));
    for p in [&src, &top] {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": src.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        call(&mut ctx, "sketch_create", json!({ "plane": "plane:front" }));
        call(&mut ctx, "history_create_version", json!({ "name": "V2" }));
        call(&mut ctx, "document_create", json!({ "path": top.to_str().unwrap() }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1", "document": src.to_str().unwrap(), "version": "V1" }));
    }
    let (window, view) = open_assembly(cx, &top);
    let p1 = cx.update(|cx| instance(view.read(cx), "Part 1 <1>", cx));
    // A linked document that can't be opened (the test's hook refuses) says so.
    for row in ["Open linked document", "Where used…"] {
        let act = cx.update(|cx| view.read(cx).instance_menu(p1, false, cx).into_iter().find_map(|e| match e {
            super::MenuEntry::Item { label, act, .. } if label == row => Some(act),
            _ => None,
        }));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| act.expect(row)(v, w, cx))).unwrap();
        let said = cx.update(|cx| view.update(cx, |v, _| v.message.take()));
        assert!(said.as_ref().is_some_and(|(error, m)| *error && m.starts_with("The linked document could not be opened")), "{row}: {said:?}");
    }
    let menu = cx.update(|cx| labels(&view.read(cx).instance_menu(p1, false, cx)));
    let at = |l: &str| menu.iter().position(|x| x == l).unwrap_or_else(|| panic!("{l} in {menu:?}"));
    assert!(at("Update linked document…") < at("Open linked document") && at("Open linked document") < at("Pin reference"), "{menu:?}");
    assert!(menu.iter().any(|l| l == "Create Drawing of Part 1…"), "{menu:?}");
    assert!(at("Edit in context") < at("Add mate connector to instance origin…"), "{menu:?}");
    // (Live2 context-create-version-update, Professional: Where used… right after Export….)
    assert_eq!(menu.get(at("Export…") + 1).map(String::as_str), Some("Where used…"), "{menu:?}");
    assert!(!menu.iter().any(|l| l == "Release…"), "no Release… with a new company's managed workflows off: {menu:?}");
    // Qa ASM-FACE-MENU-ROWS (live workflow 40): its graphics menu has Open linked document and Where used for Part 1…
    // right after Replace Part 1 <1>….
    let menu = cx.update(|cx| labels(&view.read(cx).instance_menu(p1, true, cx)));
    let at = |l: &str| menu.iter().position(|x| x == l).unwrap_or_else(|| panic!("{l} in {menu:?}"));
    assert_eq!((at("Open linked document"), at("Where used for Part 1…")), (at("Replace Part 1 <1>…") + 1, at("Replace Part 1 <1>…") + 2), "{menu:?}");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.edit("Pin reference", cx, |a| noshape_ops::assembly::set_reference_pinned(a, p1, true));
        })
    });
    let menu = cx.update(|cx| labels(&view.read(cx).instance_menu(p1, false, cx)));
    assert!(menu.iter().any(|l| l == "Unpin reference") && !menu.iter().any(|l| l == "Pin reference" || l == "Edit in context"), "{menu:?}");
    cx.update(|cx| view.update(cx, |v, cx| v.open_reference_manager(None, cx)));
    cx.update(|cx| assert!(view.read(cx).ui.ref_manager.as_ref().unwrap().docs.is_empty(), "a pinned reference isn't offered an update"));
}

/// Live hm1227-asm-updnest2, the menu of another document's assembly: no Dissolve, Add to named positions… before
/// Lock/follow position to…, and a drawing of it, on that version.
#[gpui::test]
fn another_documents_assembly_has_a_subassemblys_menu(cx: &mut TestAppContext) {
    use super::behaviors::MenuEntry;
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-linked-menu");
    std::fs::create_dir_all(&dir).unwrap();
    let (src, top) = (dir.join("src.noshape"), dir.join("top.noshape"));
    for p in [&src, &top] {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": src.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_named_position", json!({ "action": "add", "name": "Open" }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        call(&mut ctx, "document_create", json!({ "path": top.to_str().unwrap() }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Assembly 1", "document": src.to_str().unwrap(), "version": "V1" }));
    }
    let (window, view) = open_assembly_with_front(cx, &top);
    let id = cx.update(|cx| instance(view.read(cx), "Assembly 1 <1>", cx));
    let menu = cx.update(|cx| labels(&view.read(cx).instance_menu(id, false, cx)));
    let at = |l: &str| menu.iter().position(|x| x == l).unwrap_or_else(|| panic!("{l} in {menu:?}"));
    assert_eq!(at("Lock/follow position to… ▸"), at("Add to named positions…") + 1, "{menu:?}");
    assert!(at("Zoom to selection") < at("Create Drawing of Assembly 1…"), "{menu:?}");
    assert!(!menu.iter().any(|l| l.starts_with("Dissolve")), "{menu:?}");
    let click = |cx: &mut TestAppContext, row: &str| {
        let entries = cx.update(|cx| view.read(cx).instance_menu(id, false, cx));
        let act = entries.into_iter().find_map(|e| match e {
            MenuEntry::Item { label, act, .. } if label == row => Some(act),
            _ => None,
        });
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| act.expect(row)(v, w, cx))).unwrap();
    };
    click(cx, "Add to named positions…");
    cx.update(|cx| {
        let v = view.read(cx);
        let a = v.assembly(cx).unwrap();
        assert_eq!((a.position_subs.clone(), a.named_positions.len()), (vec![id], 1));
        let theirs: Vec<String> = v.sub_named_positions(id, cx).into_iter().map(|(_, n)| n).collect();
        assert_eq!(theirs, ["Open"], "to pick from in the column");
    });
    click(cx, "Create Drawing of Assembly 1…");
    let asked = crate::drawing_create::take_request().expect("the Create Drawing dialog asked for");
    assert_eq!(asked.name.as_deref(), Some("Assembly 1"));
    let external = asked.external.expect("of the other document");
    assert!(external.part.is_none() && external.label.ends_with(" V1"), "{external:?}");
}

/// Live2 config.json (tableKeys), the assembly's Configurations table as the Part Studio's: a framed value cell edits
/// on Enter, and Enter after typing commits it and frames the cell below.
#[gpui::test]
fn enter_in_a_configured_value_moves_down_a_row(cx: &mut TestAppContext) {
    use noshape_model::assembly::config::ConfigTarget;
    use noshape_model::ParamValue;
    let path = pattern_document(cx, "cfg-enter");
    let (window, view) = open_assembly_with_front(cx, &path);
    let (input, rows) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let pattern = v.assembly(cx).unwrap().patterns[0].id;
            let mut out = (String::new(), Vec::new());
            v.edit("Configure", cx, |a| {
                let input = noshape_ops::asm_config::add_input(a, "List", Some("Configuration"));
                noshape_ops::asm_config::add_option(a, &input, "A");
                let rows: Vec<String> = match &a.configuration.inputs.iter().find(|i| i.id == input).unwrap().kind {
                    noshape_model::configuration::ConfigInputKind::List { options, .. } => options.iter().map(|o| o.id.clone()).collect(),
                    _ => Vec::new(),
                };
                assert!(noshape_ops::asm_config::configure(a, &input, ConfigTarget::Pattern(pattern), noshape_model::assembly::config::param::DISTANCE));
                out = (input, rows);
            });
            v.panel = Some(super::SidePanel::Configurations);
            cx.notify();
            out
        })
    });
    assert_eq!(rows.len(), 2, "Default and A in {input}");
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.frame_cfg_cell(format!("cv-0-{}", rows[0]), w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.cfg_framed.is_some()), "framed");
    let focused = cx.update_window(window, |_, w, cx| view.read(cx).ui.cfg_framed.as_ref().is_some_and(|(_, f, _)| f.is_focused(w))).unwrap();
    assert!(focused, "the framed cell has the keyboard");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.cfg_edit.is_some()), "Enter edits the framed cell");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("5 space m m enter");
    draw(cx, window);
    let (value, framed) = cx.update(|cx| {
        let v = view.read(cx);
        let value = v.assembly(cx).unwrap().configuration.configured[0].values.get(&rows[0]).cloned();
        (value, v.ui.cfg_framed.as_ref().map(|(k, ..)| k.clone()))
    });
    assert!(matches!(&value, Some(ParamValue::Expr(e)) if e.text == "5 mm"), "{value:?}");
    assert_eq!(framed, Some(format!("cv-0-{}", rows[1])), "the cell below framed");
}

/// Live hm1231-asm-cfgkeys and -cfgkeys2, the assembly's configuration table by keys: the arrows go round, Tab goes
/// through the names, the values and the empty row, Enter and Space edit a text and switch a box, Escape keeps the cell.
#[gpui::test]
fn the_keys_of_an_assemblys_configuration_table(cx: &mut TestAppContext) {
    use noshape_model::assembly::config::{param, ConfigTarget};
    use noshape_model::configuration::ConfigInputKind;
    use noshape_model::ParamValue;
    let path = pattern_document(cx, "cfg-keys");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (pattern, instance) = v.assembly(cx).map(|a| (a.patterns[0].id, a.instances[0].id)).unwrap();
            v.edit("Configure", cx, |a| {
                let input = noshape_ops::asm_config::add_input(a, "List", Some("Configuration"));
                noshape_ops::asm_config::add_option(a, &input, "A");
                assert!(noshape_ops::asm_config::configure(a, &input, ConfigTarget::Pattern(pattern), param::DISTANCE));
                assert!(noshape_ops::asm_config::configure(a, &input, ConfigTarget::Instance(instance), param::UNSUPPRESSED));
                for option in ["Default", "A"] {
                    let ConfigInputKind::List { options, .. } = &a.configuration.inputs[0].kind else { panic!("a list") };
                    let option = options.iter().find(|o| o.name == option).expect("the option").id.clone();
                    noshape_ops::asm_config::set_cell(a, 0, &option, ParamValue::Expr(noshape_units::ExprValue::new("30 mm")));
                }
            });
            v.panel = Some(super::SidePanel::Configurations);
            let input = &v.asm_configuration(cx).inputs[0];
            let ConfigInputKind::List { options, .. } = &input.kind else { panic!("a list") };
            v.frame_cfg_cell(format!("opt-{}-{}", input.id, options[0].id), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let walk = |cx: &mut TestAppContext, steps: &[(&str, &str)]| {
        for (n, (key, cell)) in steps.iter().enumerate() {
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(key);
            draw(cx, window);
            let now = cx
                .update_window(window, |_, w, cx| {
                    let v = view.read(cx);
                    let ConfigInputKind::List { options, .. } = &v.asm_configuration(cx).inputs[0].kind else { panic!("a list") };
                    let place = |key: &str| {
                        let row = options.iter().position(|o| key.ends_with(&format!("-{}", o.id))).map_or("new".to_string(), |r| r.to_string());
                        let column = ["cv-0-", "cv-1-"].iter().position(|c| key.starts_with(c)).map_or("name", |c| ["value", "box"][c]);
                        format!("{row} {column}")
                    };
                    if let Some(edit) = &v.ui.cfg_edit {
                        assert!(edit.input.read(cx).focus_handle(cx).is_focused(w), "the edit has the keyboard");
                        return format!("{} '{}'", place(&edit.key), edit.input.read(cx).value());
                    }
                    v.ui.cfg_framed.as_ref().filter(|(_, f, _)| f.is_focused(w)).map_or("none".to_string(), |(k, ..)| place(k))
                })
                .unwrap();
            assert_eq!(now, *cell, "after {key}, step {n}");
        }
    };
    walk(cx, &[
        ("left", "0 box"),
        ("right", "0 name"),
        ("tab", "0 value"),
        ("tab", "0 box"),
        ("tab", "1 name"),
        ("shift-tab", "0 box"),
        ("up", "1 box"),
        ("down", "0 box"),
        ("down", "1 box"),
        ("tab", "new name ''"),
        ("tab", "0 name"),
        ("shift-tab", "new name ''"),
        ("shift-tab", "1 box"),
        ("escape", "1 box"),
    ]);
    let boxes = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let cfg = view.read(cx).asm_configuration(cx);
            let ConfigInputKind::List { options, .. } = &cfg.inputs[0].kind else { panic!("a list") };
            options.iter().map(|o| matches!(cfg.configured[1].values.get(&o.id), Some(ParamValue::Bool(true)))).collect::<Vec<_>>()
        })
    };
    let before = boxes(cx);
    for (key, switched) in [("space", true), ("enter", false)] {
        walk(cx, &[(key, "1 box")]);
        assert_eq!(boxes(cx), [before[0], before[1] ^ switched], "{key} switches the selected box");
    }
    walk(cx, &[
        ("shift-tab", "1 value"),
        ("space", "1 value '30 mm'"),
        ("escape", "1 value"),
        ("backspace", "1 value ''"),
        ("escape", "1 value"),
        ("delete", "1 value"),
        ("enter", "1 value '30 mm'"),
        ("enter", "1 value"),
        ("down", "0 value"),
        ("4", "0 value '4'"),
        ("tab", "0 box"),
        ("shift-tab", "0 value"),
        ("enter", "0 value '4'"),
        ("shift-tab", "0 name"),
        ("enter", "0 name 'Default'"),
        ("enter", "1 name"),
        ("x", "1 name 'x'"),
        ("escape", "1 name"),
        ("space", "1 name 'A'"),
    ]);
}

/// Live hm1231-asm-cfgkeys5: a Checkbox's table shows its states as read-only boxes, the unticked one first, under "Value";
/// a click on a suppression's box selects its cell as it switches it.
#[gpui::test]
fn the_cells_of_an_assemblys_checkbox_table(cx: &mut TestAppContext) {
    use noshape_model::assembly::config::{param, ConfigTarget};
    use noshape_model::ParamValue;
    const TEST: &str = "the_cells_of_an_assemblys_checkbox_table";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let path = pattern_document(cx, "cfg-checkbox-keys");
    let (window, view) = open_assembly_with_front(cx, &path);
    let input = cx
        .update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| {
                let instance = v.assembly(cx).map(|a| a.instances[0].id).unwrap();
                v.edit("Configure", cx, |a| {
                    let input = noshape_ops::asm_config::add_input(a, "Checkbox", Some("Pin"));
                    assert!(noshape_ops::asm_config::configure(a, &input, ConfigTarget::Instance(instance), param::UNSUPPRESSED));
                });
                v.panel = Some(super::SidePanel::Configurations);
                cx.notify();
                v.asm_configuration(cx).inputs[0].id.clone()
            })
        })
        .unwrap();
    draw(cx, window);
    let read = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let v = view.read(cx);
            assert!(v.ui.cfg_edit.is_none(), "nothing is typed in this table");
            let on = &v.asm_configuration(cx).configured[0].values;
            let ticked = ["false", "true"].map(|row| if matches!(on.get(row), Some(ParamValue::Bool(true))) { 'x' } else { '-' });
            let framed = v.ui.cfg_framed.as_ref().filter(|(_, f, _)| f.is_focused(w)).map(|(k, ..)| k.clone());
            assert_eq!(v.ui_state(cx)["focus"]["kind"] == "other", framed.is_some(), "a selected cell has the keyboard (live hm1231-asm-cfgclick)");
            let cell = framed.map_or("none".to_string(), |k| format!("{} {}", k.rsplit('-').next().unwrap(), if k.starts_with("cv-0-") { "box" } else { "value" }));
            format!("{cell} {}{}", ticked[0], ticked[1])
        })
        .unwrap()
    };
    let bounds = |cx: &mut TestAppContext, name: String| {
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} is drawn"))
    };
    let click = |cx: &mut TestAppContext, at| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Default::default());
        draw(cx, window);
    };
    let (unticked, ticked) = (bounds(cx, format!("acfg-row {input} false")), bounds(cx, format!("acfg-row {input} true")));
    assert!(unticked.top() < ticked.top(), "the unticked state is the first row");
    assert_eq!(read(cx), "none xx", "both start unsuppressed");

    let name_right = bounds(cx, "acfg-head-name".into()).right();
    let first_box = bounds(cx, "acv-0-false".into()).center();
    click(cx, first_box);
    assert_eq!(read(cx), "false box -x", "a click on the box selects its cell and switches it");
    click(cx, first_box);
    assert_eq!(read(cx), "false box xx", "and again");
    click(cx, gpui_kit::point(name_right - px(30.), unticked.center().y));
    assert_eq!(read(cx), "false value xx", "a click on the state only selects it");
    // Beside the box a click only selects its cell, also the second one (live hm1231-cfg-besidebox, -besidebox2).
    for row in ["true", "false"] {
        let (cell, tick) = (bounds(cx, format!("acv-cell-0-{row}")), bounds(cx, format!("acv-0-{row}")));
        let beside = [tick.left() - px(6.), tick.right() + px(6.)].into_iter().filter(|x| *x > cell.left() && *x < cell.right());
        let beside: Vec<_> = beside.map(|x| gpui_kit::point(x, cell.center().y)).collect();
        assert!(!beside.is_empty(), "the cell is wider than its box");
        for at in beside {
            for _ in 0..2 {
                click(cx, at);
                assert_eq!(read(cx), format!("{row} box xx"), "a click beside the box of {row}");
            }
        }
    }
    click(cx, gpui_kit::point(name_right - px(30.), unticked.center().y));

    for (n, (key, cell)) in [
        ("7", "false value xx"),
        ("backspace", "false value xx"),
        ("right", "false box xx"),
        ("right", "false value xx"),
        ("left", "false box xx"),
        ("left", "false value xx"),
        ("tab", "false box xx"),
        ("tab", "true value xx"),
        ("tab", "true box xx"),
        ("tab", "false value xx"),
        ("shift-tab", "true box xx"),
        ("shift-tab", "true value xx"),
        ("down", "false value xx"),
        ("down", "true value xx"),
        ("up", "false value xx"),
        ("space", "true value xx"),
        ("enter", "true value xx"),
        ("right", "true box xx"),
        ("space", "true box x-"),
        ("enter", "true box xx"),
    ]
    .into_iter()
    .enumerate()
    {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(key);
        draw(cx, window);
        assert_eq!(read(cx), cell, "after {key}, step {n}");
    }
}

/// Live2 feedback.json (documentLoad): an opening assembly says "Loading studio data…" until its first evaluation is
/// in (after a moment), and nothing once it is.
#[gpui::test]
fn an_opening_assembly_says_it_is_loading(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "loading");
    let (window, view) = open_assembly_with_front(cx, &path);
    let t = std::time::Instant::now();
    while !cx.update(|cx| view.read(cx).ui.real_result_in) && super::feel_tests::waiting(t) {
        std::thread::sleep(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    assert_eq!(cx.update(|cx| view.read(cx).loading_message()), None, "evaluated: nothing");
    view.update(cx, |v, _| {
        v.ui.real_result_in = false;
        v.ui.opened_at = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
    });
    assert_eq!(cx.update(|cx| view.read(cx).loading_message()), Some("Loading studio data…"));
}

/// Live2 fields.json contextMenus.twoInstances (rules dropped; "Add comment" is cloud): Dynamic suppression ▸,
/// Check interference… before the mate items, "Replace instances…", Clear selection before Delete.
#[gpui::test]
fn two_selected_instances_have_lives_list_menu(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "two-menu");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (p1, p2) = (instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx));
            v.selected = vec![p1, p2];
            let got: Vec<String> = labels(&v.instance_menu(p1, false, cx)).into_iter().filter(|l| l != "—").collect();
            let live = [
                "Hide", "Hide other instances", "Hide all instances", "Show center of mass", "Isolate…", "Make transparent…", "Suppress", "Dynamic suppression ▸", "Fix",
                "Use best available tessellation", "Check interference…", "Replace instances…", "Copy 2 items", "Move to new subassembly", "Change to version…", "Export…",
                "Zoom to selection", "Add selection to folder…", "Create empty subassembly", "Clear selection", "Delete",
            ];
            assert_eq!(got, live);
        })
    })
    .unwrap();
}

/// Live asm-triad-rotate-90, -rotate-180 s2: the menu of a triad's ring off every face has View normal to (the selected
/// face's) and Find in instance list; an axis's has the first only (live asm-face-menu-clear-selection).
#[gpui::test]
fn a_triad_rings_menu_has_view_normal_to_the_selected_face(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "ring-menu");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let p1 = instance(v, "Part 1 <1>", cx);
            let o = v.result.occurrences.iter().find(|o| o.path[0] == p1).expect("Part 1 <1>");
            let flat = o.face_refs.iter().find(|r| noshape_model::assembly::standard::planar_face(&o.context, Some(&o.body), r)).expect("a flat face").clone();
            v.ui.entity_sel = vec![(o.path.clone(), flat)];
            v.selected = vec![p1];
            v.hover = None;
            v.ui.menu_on_triad = true;
            for ring in [true, false] {
                v.ui.menu_on_ring = ring;
                let got = labels(&v.instance_menu(p1, true, cx));
                let has = |l: &str| got.iter().any(|g| g == l);
                assert!(has("View normal to"), "ring {ring}: {got:?}");
                assert_eq!(has("Find in instance list"), ring, "{got:?}");
            }
            v.ui.entity_sel.clear();
            assert!(!labels(&v.instance_menu(p1, true, cx)).iter().any(|l| l == "View normal to"), "no face selected");
        })
    })
    .unwrap();
}

/// Live asm/feel-1117 (reach-corner-strip), asm-feel3-1118 and mc-reach-1122 R1-R3: over a planar face the preview
/// connector jumps to a dot within a 50 px square around the pointer (live's pick radius; a corner lit at 50 px, lost at
/// 52 at every zoom), else it sits at the face's centroid; Shift locks the face and keeps the rule (mc-infer-1122).
#[gpui::test]
fn a_faces_connector_takes_a_dot_within_a_50_px_square_else_its_centroid(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let (window, view) = pattern_assembly(cx, "face-centroid");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let top = face_connector(v, "Part 1 <1>", true, cx);
            let Reference::Implicit { on, .. } = &top.reference else { panic!("an implicit connector") };
            let id = instance(v, "Part 1 <1>", cx);
            let occ = v.result.occurrences.iter().position(|o| o.top() == id).unwrap();
            v.hover = Some(AsmPickTarget { path: vec![id], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None });
            v.update_inference(cx);
            let (_, _, cands) = v.infer.clone().expect("the face's points");
            let tf = v.result.occurrences[occ].transform;
            let at = |v: &AssemblyView, p: glam::DVec3, cx: &gpui_kit::App| v.viewport.read(cx).project(tf.transform_point3(p)).unwrap();
            let corner = cands.iter().find(|c| matches!(c.reference, Reference::Implicit { inference: Inference::Vertex, .. })).expect("a corner").frame.origin;
            // (Past the frame a second move would still belong to the first in.)
            let a_frame_later = || std::thread::sleep(std::time::Duration::from_millis(50));
            a_frame_later();
            v.pointer = at(v, corner, cx) + glam::DVec2::new(3.0, 3.0);
            v.update_inference(cx);
            assert!(matches!(cands[v.infer_choice.expect("a choice")].reference, Reference::Implicit { inference: Inference::Vertex, .. }), "the corner 3 px away");
            // Entering the face there: the centroid first, the corner on the next move (live2 place-1118 21:05).
            v.hover = None;
            v.update_inference(cx);
            v.hover = Some(AsmPickTarget { path: vec![id], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None });
            v.update_inference(cx);
            assert_eq!(v.infer_choice, Some(0), "entering: the centroid");
            v.pointer.x += 1.0;
            v.update_inference(cx);
            assert_eq!(v.infer_choice, Some(0), "a second move in the same frame: still the centroid");
            a_frame_later();
            v.update_inference(cx);
            assert_eq!(v.infer_choice, Some(0), "at rest: still the centroid");
            v.pointer.x -= 1.0;
            v.update_inference(cx);
            assert!(matches!(cands[v.infer_choice.expect("a choice")].reference, Reference::Implicit { inference: Inference::Vertex, .. }), "the next move: the corner");
            let corner_ix = cands.iter().position(|c| c.frame.origin == corner).unwrap();
            for (off, kept) in [((25.0, 49.0), true), ((50.0, 40.0), true), ((26.0, 52.0), false), ((52.0, 42.0), false)] {
                v.pointer = at(v, corner, cx) + glam::DVec2::from(off);
                v.update_inference(cx);
                assert_eq!(v.infer_choice != Some(corner_ix), !kept, "the corner at {off:?}: kept {kept}");
            }
            // From the corner straight toward the centroid until every dot is out of the square.
            let dots: Vec<glam::DVec2> = cands.iter().skip(1).map(|c| at(v, c.frame.origin, cx)).collect();
            let (c0, c1) = (at(v, corner, cx), at(v, cands[0].frame.origin, cx));
            let far = (0..=100).map(|i| c0 + (c1 - c0) * (i as f64 / 100.0)).find(|p| dots.iter().all(|d| (*d - *p).abs().max_element() > 50.0));
            let Some(far) = far else { panic!("the face is too small on screen for a point 50 px from every dot") };
            v.pointer = far;
            v.update_inference(cx);
            assert_eq!(v.infer_choice, Some(0), "the centroid");
            v.pointer = at(v, corner, cx) + glam::DVec2::new(3.0, 3.0);
            v.infer_locked = true;
            v.update_inference(cx);
            assert_ne!(v.infer_choice, Some(0), "Shift: the corner by the pointer");
            // Live mc-infer-1122 shift.png: Shift locks the face, not the point: off the face, its centroid.
            v.pointer = c1 + (c1 - c0) * 3.0;
            v.update_inference(cx);
            assert_eq!(v.infer_choice, Some(0), "Shift, the pointer past the face: its centroid");
        })
    })
    .unwrap();
}

/// Live asm/feel3-1118 r1–r4: a new Revolute's typed min "30" + Enter reads "30 deg" and turns the preview from 0° to
/// 30° (clamped into the range; nothing while typing); a max of 60 then leaves it at 30°.
#[gpui::test]
fn a_typed_limit_turns_the_new_mates_preview_into_range(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "limit-preview");
    let angle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        cx.update(|cx| {
            let v = view.read(cx);
            let id = v.mate.as_ref().unwrap().dialog.read(cx).to_mate(cx).unwrap().id;
            let m = v.result.mates.iter().find(|m| m.id == id).expect("the previewed mate");
            assert!(m.ok, "{:?}", m.message);
            m.values[0].to_degrees()
        })
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        });
    })
    .unwrap();
    assert!(angle(cx).abs() < 1e-6, "the connectors meet at 0°");
    let limit = |max: bool, text: &'static str, enter: bool, cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let dialog = view.read(cx).mate.as_ref().unwrap().dialog.clone();
            dialog.update(cx, |d, cx| d.type_limit("rz", max, text, enter, w, cx));
        })
        .unwrap();
    };
    limit(false, "30", false, cx);
    assert!(angle(cx).abs() < 1e-6, "no solve while typing");
    limit(false, "30", true, cx);
    assert!((angle(cx) - 30.0).abs() < 1e-6, "turned to the minimum on Enter");
    assert_eq!(cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.read(cx).to_mate(cx).unwrap().limits[0].1.min.as_ref().unwrap().text.clone()), "30 deg");
    limit(true, "60", true, cx);
    assert!((angle(cx) - 30.0).abs() < 1e-6, "stays at 30°");
}

/// Live pl134-limits-inverted s22 (Planar, X minimum 5 mm then maximum -5): a maximum typed below the minimum turns both
/// boxes red and holds nothing; the part stays where the minimum put it.
#[gpui::test]
fn crossed_limits_leave_the_part_where_it_was(cx: &mut TestAppContext) {
    for (t, key, lo, hi) in [(MateType::Planar, "x", "5", "-5"), (MateType::Revolute, "rz", "30", "10")] {
        let (window, view) = pattern_assembly(cx, "limit-crossed-pose");
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.start_mate(t, w, cx);
                let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
                v.deliver_connector(a, w, cx);
                v.deliver_connector(b, w, cx);
            });
        })
        .unwrap();
        let limit = |max: bool, text: &'static str, cx: &mut TestAppContext| {
            cx.update_window(window, |_, w, cx| {
                let dialog = view.read(cx).mate.as_ref().unwrap().dialog.clone();
                dialog.update(cx, |d, cx| d.type_limit(key, max, text, true, w, cx));
            })
            .unwrap();
            cx.executor().advance_clock(std::time::Duration::from_millis(100));
            cx.run_until_parked();
        };
        let pose = |cx: &mut TestAppContext| {
            cx.update(|cx| {
                let v = view.read(cx);
                let id = instance(v, "Part 2 <1>", cx);
                v.result.solved.placements.iter().find(|p| p.0 == id).map(|p| (p.1.translation, p.1.rotation)).expect("Part 2 placed")
            })
        };
        let start = pose(cx);
        limit(false, lo, cx);
        let held = pose(cx);
        assert!(held != start, "{t:?}: the minimum moves the part");
        limit(true, hi, cx);
        let now = pose(cx);
        let same = held.0.iter().zip(now.0).chain(held.1.iter().zip(now.1)).all(|(a, b)| (a - b).abs() < 1e-9);
        assert!(same, "{t:?}: the crossed maximum holds nothing, the part stays: {held:?} -> {now:?}");
    }
}

/// Qa MATE-LIMITS-TAB-FOCUS (live workflow 25 s05-s12): Limits ticked, Tab goes into the unlabelled minimum box,
/// "-45", Tab on to the maximum, "45", Enter: the limits read -45 / 45 deg.
#[gpui::test]
fn tab_from_a_ticked_limits_goes_into_its_boxes(cx: &mut TestAppContext) {
    use gpui_kit::Focusable as _;
    let path = pattern_document(cx, "limit-tab");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            let dialog = v.mate.as_ref().unwrap().dialog.clone();
            dialog.update(cx, |d, cx| d.tick_limits(cx));
            v.focus_from_viewport(w, cx);
            v.ui.checkbox_focus = Some("Limits");
        });
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let boxes = vcx.update(|_, cx| view.read(cx).mate.as_ref().unwrap().dialog.read(cx).limit_boxes("rz"));
    let focused = |vcx: &mut gpui_kit::VisualTestContext, max: bool| vcx.update(|w, cx| (if max { &boxes.1 } else { &boxes.0 }).read(cx).focus_handle(cx).is_focused(w));
    vcx.simulate_keystrokes("tab");
    assert!(focused(&mut vcx, false), "Tab from Limits: the minimum box");
    vcx.simulate_input("-45");
    vcx.simulate_keystrokes("tab");
    assert!(focused(&mut vcx, true), "Tab on: the maximum box");
    vcx.simulate_input("45");
    vcx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|cx| {
        let v = view.read(cx);
        let m = v.mate.as_ref().expect("Enter on new values keeps the dialog").dialog.read(cx).to_mate(cx).unwrap();
        let (_, l) = m.limits.iter().find(|(k, _)| k == "rz").expect("the rotation limits");
        assert_eq!((l.min.as_ref().map(|e| e.text.as_str()), l.max.as_ref().map(|e| e.text.as_str())), (Some("-45 deg"), Some("45 deg")));
    });
}

/// qa P1 (ASM-LIMIT-TYPED-NO-PREVIEW), live mate limits r1-r4 (11-18): in an edited Revolute a typed limit turns the
/// preview into its range at once (min 30 / max 35 → 30°, then min 0 / max 5 → 5°), before Solve or ✓ (ours held the
/// edited mate's angle where it was).
#[gpui::test]
fn a_typed_limit_turns_the_edited_mates_preview_into_range(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "edit-limit-preview");
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    settle(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").id;
            v.edit_mate(id, w, cx);
        })
    })
    .unwrap();
    settle(cx);
    let angle = |cx: &mut TestAppContext| {
        settle(cx);
        cx.update(|cx| {
            let v = view.read(cx);
            let id = v.mate.as_ref().unwrap().dialog.read(cx).to_mate(cx).unwrap().id;
            let m = v.result.mates.iter().find(|m| m.id == id).expect("the previewed mate");
            assert!(m.ok, "{:?}", m.message);
            m.values[0].to_degrees()
        })
    };
    let start = angle(cx);
    assert!(!(29.0..=36.0).contains(&start), "outside the first range before the limits: {start}°");
    let limit = |max: bool, text: &'static str, cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let dialog = view.read(cx).mate.as_ref().unwrap().dialog.clone();
            dialog.update(cx, |d, cx| d.type_limit("rz", max, text, true, w, cx));
        })
        .unwrap();
    };
    limit(false, "30", cx);
    limit(true, "35", cx);
    assert!((angle(cx) - 30.0).abs() < 1e-6, "turned to 30° in the preview");
    limit(false, "0", cx);
    limit(true, "5", cx);
    assert!((angle(cx) - 5.0).abs() < 1e-6, "turned back to 5° in the preview");
    assert!(view.read_with(cx, |v, _| v.mate.is_some()), "still editing (no Solve, no ✓)");
}

/// Live hm1225-asm-ball-limits s8 and asm41-ball s9, s35: a new Ball's Opposite direction turns the part over about the
/// mate point's X axis and again back; Limits ticked in an edited Ball brings the turned part back in line, and so does
/// Opposite direction there (hm1227-asm-balledit2 t1 and t2 s30, s34) and Reorient, a quarter turn about the still
/// part's outward axis, either way up, and an Undo step (hm1229-asm-ballreorientc t1 and t2 s32, s33, s50).
#[gpui::test]
fn a_balls_opposite_direction_turns_the_part_over(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "ball-flip");
    let (window, view) = open_assembly_with_front(cx, &path);
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    let frames = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        cx.update(|cx| {
            let m = view.read(cx).result.mates.last().expect("the Ball").clone();
            assert!(m.ok, "{:?}", m.message);
            let (a, b) = (m.frame_a.unwrap(), m.frame_b.unwrap());
            assert!((a.origin - b.origin).length() < 1e-8, "the connectors meet");
            (a.rotation, b.rotation)
        })
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Ball, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        });
    })
    .unwrap();
    let flip = |cx: &mut TestAppContext| {
        cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.clone()).update(cx, |d, cx| d.flip(cx));
    };
    let (first, still) = frames(cx);
    flip(cx);
    let (over, on) = frames(cx);
    assert!(on.angle_between(still) < 1e-6, "Part 1 stays");
    let about_x = glam::DQuat::from_axis_angle(first * glam::DVec3::X, std::f64::consts::PI) * first;
    assert!(over.angle_between(about_x) < 1e-6, "turned over about X: {first:?} -> {over:?}");
    flip(cx);
    assert!(frames(cx).0.angle_between(first) < 1e-6, "and back");
    flip(cx);
    settle(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_mate(w, cx))).unwrap();
    settle(cx);
    let turn = glam::DQuat::from_rotation_y(0.4) * glam::DQuat::from_rotation_z(0.7);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 2 <1>", cx);
            let centre = v.result.mates.last().unwrap().frame_b.unwrap().origin;
            v.edit("Drag", cx, |asm| {
                let p = &mut asm.instances.iter_mut().find(|i| i.id == id).unwrap().placement;
                p.rotation = (turn * glam::DQuat::from_array(p.rotation)).to_array();
                p.translation = (centre + turn * (glam::DVec3::from(p.translation) - centre)).to_array();
            });
        });
    });
    let turned = frames(cx).0;
    assert!(turned.angle_between(over) > 0.5, "a Ball leaves the turn free");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = v.assembly(cx).unwrap().mates.last().unwrap().id;
            v.edit_mate(id, w, cx);
        })
    })
    .unwrap();
    assert!(frames(cx).0.angle_between(turned) < 1e-6, "Edit alone moves nothing");
    flip(cx);
    assert!(frames(cx).0.angle_between(first) < 1e-6, "Opposite direction brings the turned part in line, the other way up");
    flip(cx);
    assert!(frames(cx).0.angle_between(over) < 1e-6, "and again: in line, not turned as before");
    let edited_again = |cx: &mut TestAppContext| {
        cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.clone()).update(cx, |_, cx| cx.emit(crate::assembly_mate_dialog::MateDialogEvent::Cancel));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let id = v.assembly(cx).unwrap().mates.last().unwrap().id;
            v.edit_mate(id, w, cx);
        }))
        .unwrap();
        assert!(frames(cx).0.angle_between(turned) < 1e-6, "Cancel put the turn back");
    };
    edited_again(cx);
    let undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.read(cx).pick_history().0);
    assert!(!undo(cx));
    let reorient = |cx: &mut TestAppContext| {
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds("mate-reorient").expect("Reorient secondary axis in the dialog").center();
        vcx.simulate_click(at, gpui_kit::Modifiers::default());
    };
    let quarter = glam::DQuat::from_axis_angle(still * glam::DVec3::Z, std::f64::consts::FRAC_PI_2);
    reorient(cx);
    assert!(frames(cx).0.angle_between(quarter * over) < 1e-6, "Reorient drops the hand turn and makes a quarter turn");
    assert!(undo(cx), "Undo can take it back");
    flip(cx);
    let up = frames(cx).0;
    reorient(cx);
    assert!(frames(cx).0.angle_between(quarter * up) < 1e-6, "the same way round the other way up");
    edited_again(cx);
    cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.clone()).update(cx, |d, cx| d.tick_limits(cx));
    assert!(frames(cx).0.angle_between(over) < 1e-6, "back in line, still turned over");
    // The check mark keeps the straight pose (ballreorientc s55), also with the axis turned there and back (balledit2 s38);
    // one Undo brings the hand turn back.
    let accepted = |cx: &mut TestAppContext, pose: glam::DQuat, what: &str| {
        settle(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_mate(w, cx))).unwrap();
        assert!(frames(cx).0.angle_between(pose) < 1e-6, "{what}: kept at the check mark");
        cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
        assert!(frames(cx).0.angle_between(turned) < 1e-6, "{what}: Undo brings the hand turn back");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let id = v.assembly(cx).unwrap().mates.last().unwrap().id;
            v.edit_mate(id, w, cx);
        }))
        .unwrap();
        settle(cx);
    };
    accepted(cx, over, "limits");
    reorient(cx);
    accepted(cx, quarter * over, "Reorient");
    flip(cx);
    accepted(cx, first, "Opposite direction");
    flip(cx);
    settle(cx);
    flip(cx);
    accepted(cx, over, "there and back");
}

/// Live hinge-drag-anchor-1130 and rev-drag-1127 (ASM-DRAG-REVOLUTE-ANGLE): a part on a Revolute or a
/// Cylindrical mate (hm1226-cylhold) is held where the pointer's ray crosses the screen-parallel plane through the part's
/// centre, pressed off its centre too, and follows the pointer in the view plane; a free part keeps the view plane.
#[gpui::test]
fn a_part_on_a_revolute_is_held_at_its_centres_depth_in_the_view_plane(cx: &mut TestAppContext) {
    held_at_its_centres_depth(MateType::Revolute, "Revolute 1", 1, cx);
}

#[gpui::test]
fn a_part_on_a_cylindrical_mate_is_held_at_its_centres_depth_in_the_view_plane(cx: &mut TestAppContext) {
    held_at_its_centres_depth(MateType::Cylindrical, "Cylindrical 1", 2, cx);
}

fn held_at_its_centres_depth(kind: MateType, name: &'static str, dof: usize, cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let (window, view) = pattern_assembly(cx, &format!("held-drag-{dof}"));
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    // Pressed a quarter of the way across the part's box from its centre: the drag plane's normal and how far the grab
    // point is from the centre's depth.
    let press = |part: &'static str, cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let (lo, hi) = v.result.instance_bounds(instance(v, part, cx)).unwrap();
                let centre = (lo + hi) * 0.5;
                let at = v.viewport.read(cx).project(centre + (hi - lo) * glam::DVec3::new(0.25, 0.0, 0.25)).unwrap();
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                let d = v.drag.as_ref().expect("a drag");
                let (n, depth) = (d.plane_normal, (d.plane_point - centre).dot(d.plane_normal));
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
                (n, depth)
            })
        })
        .unwrap()
    };
    draw(cx, window);
    let forward = cx.update(|cx| view.read(cx).viewport.read(cx).camera.forward());
    assert!(press("Part 2 <1>", cx).0.cross(forward).length() < 1e-9, "a free part: the view plane");
    settle(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 1 <1>", cx);
            v.edit("Fix", cx, |a| {
                if let Some(i) = a.instances.iter_mut().find(|i| i.id == id) {
                    i.fixed = true;
                }
            });
            v.start_mate(kind, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    settle(cx);
    let axis = cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.result.solved.instance_dof.get(&instance(v, "Part 2 <1>", cx)), Some(&(dof as _)), "Part 2 is held by the mate");
        let m = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == name).expect("the mate").clone();
        v.result.connector_world(&m.b, &v.units(cx)).unwrap().z()
    });
    assert!(axis.cross(forward).length() > 0.5, "the view isn't along the axis");
    let (n, depth) = press("Part 2 <1>", cx);
    assert!(n.cross(forward).length() < 1e-9 && depth.abs() < 1e-9, "the view plane through the centre's depth: {n:?}, {depth}");
    for kind in [MateType::PinSlot, MateType::Ball] {
        cx.update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| v.edit("Mate type", cx, |a| a.mates.iter_mut().for_each(|m| m.mate_type = kind)));
        })
        .unwrap();
        settle(cx);
        let (n, depth) = press("Part 2 <1>", cx);
        assert!(n.cross(forward).length() < 1e-9 && depth.abs() < 1e-9, "{kind:?}: the view plane through the centre's depth: {n:?}, {depth}");
    }
}

/// Live hm0101-asm-heldsub3: a subassembly's part is held at the depth of its own box's centre, not the subassembly's and
/// not where it was pressed (9.70°; the subassembly's centre would give 68.9°, the pressed point 60.3°). The same when the
/// subassembly is locked and turns as a whole (hm0101-asm-heldlock).
#[gpui::test]
fn a_subassemblys_part_is_held_at_its_own_centres_depth(cx: &mut TestAppContext) {
    for locked in [false, true] {
        held_at_the_parts_own_depth(cx, locked);
    }
}

fn held_at_the_parts_own_depth(cx: &mut TestAppContext, locked: bool) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let (window, view) = sub_assembly_with(cx, &format!("sub-held-depth-{locked}"), |ctx| {
        if locked {
            call(ctx, "assembly_lock", json!({ "tab": "Assembly 1", "instance": "Sub <1>", "lock": "current" }));
        }
    });
    for _ in 0..600 {
        if cx.update(|cx| view.read(cx).ui.real_result_in) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    draw(cx, window);
    for part in 0..2 {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let parts: Vec<_> = v.result.occurrences.iter().filter(|o| o.path.len() == 2).map(|o| (o.path.clone(), o.world_bounds().unwrap())).collect();
                assert_eq!(parts.len(), 2, "the subassembly's two parts");
                let (path, (lo, hi)) = parts[part].clone();
                let centre = (lo + hi) * 0.5;
                let at = v.viewport.read(cx).project(centre + (hi - lo) * glam::DVec3::new(0.25, 0.0, 0.5)).unwrap();
                let vp = v.viewport.clone();
                v.hover = None;
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                let d = v.drag.as_ref().expect("a drag");
                assert_eq!(d.nested.as_ref(), (!locked).then_some(&path), "locked {locked}: the part itself is dragged, or the whole");
                let depth = (d.plane_point - centre).dot(d.plane_normal);
                assert!(depth.abs() < 1e-9, "locked {locked}, part {part}: held {depth} m from its centre's depth");
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
            })
        })
        .unwrap();
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    }
}

/// Live hm0101-asm-snapell4, -snapsub3, -snaplock: in Snap mode, with nothing to snap to, what a Revolute holds turns as in
/// a plain drag, but held at the depth of the pressed face's connector nearest the pointer as the drag starts, not as
/// pressed; of its centre with none in reach. The same for a part, a subassembly's part and a locked subassembly.
/// Letting go keeps it, adds no mate and leaves Snap mode on. What it snapped to on the way counts for nothing.
#[gpui::test]
fn a_snap_mode_drag_holds_a_mated_part_by_the_connector_it_starts_at(cx: &mut TestAppContext) {
    for held in [Held::Part, Held::SubassemblysPart, Held::LockedSubassembly] {
        for in_reach in [true, false] {
            snap_drag_turns_by_the_connector_it_starts_at(cx, held, in_reach);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    Part,
    SubassemblysPart,
    LockedSubassembly,
}

fn snap_drag_turns_by_the_connector_it_starts_at(cx: &mut TestAppContext, held: Held, in_reach: bool) {
    use crate::viewport::ViewportEvent;
    use glam::DVec3;
    use gpui_kit::Modifiers;
    let case = format!("{held:?}, in reach {in_reach}");
    let block = if held == Held::Part { "Part 1 <1>" } else { "Sub <1> > Part 1 <1>" };
    let (window, view) = sub_assembly_with(cx, &format!("snap-held-{held:?}-{in_reach}"), |ctx| {
        for part in ["Part 1", "Part 2"] {
            call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": part }));
        }
        let aside = if held == Held::Part { "Sub <1>" } else { "Part 1 <1>" };
        call(ctx, "assembly_set_state", json!({ "tab": "Assembly 1", "instances": [aside], "suppressed": true }));
        call(ctx, "assembly_set_state", json!({ "tab": "Assembly 1", "instances": ["Part 2 <1>"], "fixed": true }));
        let face = |ctx: &mut Ctx, i: &str, z: i32| call(ctx, "assembly_entities", json!({ "tab": "Assembly 1", "instance": i, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (a, b) = (face(ctx, block, -1), face(ctx, "Part 2 <1>", 1));
        call(ctx, "assembly_mate", json!({ "tab": "Assembly 1", "type": "revolute", "a": { "instance": block, "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
        if held == Held::LockedSubassembly {
            call(ctx, "assembly_lock", json!({ "tab": "Assembly 1", "instance": "Sub <1>", "lock": "current" }));
        }
    });
    for _ in 0..600 {
        if cx.update(|cx| view.read(cx).ui.real_result_in) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    draw(cx, window);
    let send = |ev: ViewportEvent, cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ev, w, cx);
            })
        })
        .unwrap();
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    let the_block = |v: &AssemblyView, cx: &gpui_kit::App| {
        let top = instance(v, if held == Held::Part { "Part 1 <1>" } else { "Sub <1>" }, cx);
        let size = |o: &noshape_model::assembly::eval::PartOccurrence| o.world_bounds().map_or(0.0, |(lo, hi)| (hi - lo).x);
        v.result.occurrences.iter().filter(|o| o.top() == top).max_by(|a, b| size(a).total_cmp(&size(b))).unwrap().clone()
    };
    // Pressed by a corner of the block's top; then the drag starts by an edge's midpoint, or far from every dot.
    let (at, start_at, grabbed, goal, to, over) = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.toggle_snap(w, cx);
                let o = the_block(v, cx);
                let (lo, hi) = o.world_bounds().unwrap();
                let on_top = |x: f64, y: f64| (lo + hi) * 0.5 + (hi - lo) * DVec3::new(x, y, 0.5);
                let m = v.assembly(cx).unwrap().mates[0].clone();
                let hinge = v.result.connector_world(&m.b, &v.units(cx)).unwrap();
                let (at, far) = {
                    let vp = v.viewport.read(cx);
                    let at = vp.project(on_top(0.46, 0.44)).unwrap();
                    (at, at + glam::DVec2::new(0.0, -260.0))
                };
                let (t, pressed) = v.raycast_hit(at, &[], cx).expect("the block under the pointer");
                assert_eq!(t.path, o.path, "{case}");
                assert!(pressed.distance(on_top(0.46, 0.44)) < 1e-4, "{case}: its top");
                v.hover = Some(t);
                // The pointer comes in over the face's middle, where the face's centre is offered first.
                v.pointer = v.viewport.read(cx).project(on_top(0.1, 0.1)).unwrap();
                v.connector_from_hover(cx);
                std::thread::sleep(std::time::Duration::from_millis(60));
                v.pointer = at;
                let units = v.units(cx);
                let first = v.connector_from_hover(cx).and_then(|c| v.result.connector_world(&c, &units)).unwrap();
                assert!(first.origin.distance(on_top(0.5, 0.5)) < 1e-6, "{case}: the corner lit as pressed");
                let vp = v.viewport.read(cx);
                let chosen = if in_reach { on_top(0.5, 0.0) } else { on_top(0.0, 0.0) };
                let start_at = if in_reach { vp.project(on_top(0.49, 0.02)).unwrap() } else { far };
                let dots = [-0.5, 0.0, 0.5].map(|x| [-0.5, 0.0, 0.5].map(|y| vp.project(on_top(x, y)).unwrap()));
                let reached = dots.as_flattened().iter().any(|p| (*p - start_at).abs().max_element() < 52.0);
                assert_eq!(reached, in_reach, "{case}");
                let (eye, dir) = vp.ray(at);
                let grabbed = eye + dir * (chosen - eye).dot(dir);
                let goal = hinge.origin + glam::DQuat::from_axis_angle(hinge.z(), 25f64.to_radians()) * (grabbed - hinge.origin);
                let (to, over) = (vp.project(goal).unwrap(), vp.project(hinge.origin).unwrap());
                assert!(v.raycast(to, &[o.top()], cx).is_none(), "{case}: nothing to snap to there");
                (at, start_at, grabbed, goal, to, over)
            })
        })
        .unwrap();
    let pose = |cx: &mut TestAppContext| cx.update(|cx| the_block(view.read(cx), cx).transform);
    let before = pose(cx).inverse();
    let holder = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.solved.placement(the_block(view.read(cx), cx).top()));
    let holder_before = holder(cx);
    let turned = |cx: &mut TestAppContext| (pose(cx) * before).transform_point3(grabbed);
    send(ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, cx);
    // (A drag starts past 2 px and 50 ms.)
    std::thread::sleep(std::time::Duration::from_millis(60));
    send(ViewportEvent::ToolDrag { position: at + (start_at - at).normalize() * 4.0 }, cx);
    send(ViewportEvent::ToolDrag { position: start_at }, cx);
    assert!(turned(cx).distance(grabbed) < 1e-9, "{case}: it turns from the third move on, however long the second is held");
    send(ViewportEvent::ToolDrag { position: over }, cx);
    cx.update(|cx| {
        let v = view.read(cx);
        let s = v.snap_drag.as_ref().unwrap();
        let world = |c: &MateConnectorRef| v.result.connector_world(c, &v.units(cx)).unwrap().origin;
        let onto = world(s.target.as_ref().expect("snapped to the fixed part"));
        assert!(world(&s.sources[0]).distance(onto) < 1e-6, "{case}: its connector on the fixed part's");
    });
    if held == Held::SubassemblysPart {
        assert_eq!(holder(cx), holder_before, "the part snaps alone, its subassembly stays");
    }
    for k in [0.5, 0.8, 1.0] {
        send(ViewportEvent::ToolDrag { position: over + (to - over) * k }, cx);
    }
    let off = turned(cx).distance(goal);
    assert!(off < 2e-4, "{case}: what was grabbed follows the pointer: {off} m away");
    send(ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() }, cx);
    assert!(turned(cx).distance(goal) < 2e-4, "{case}: kept when let go");
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.assembly(cx).unwrap().mates.len(), 1, "{case}: no mate added");
        assert!(v.mate.is_none() && v.drag.is_none() && v.snap_drag.is_none());
        assert!(v.snap.is_some(), "{case}: Snap mode stays on");
    });
}

/// Live mate-keys-1118: Q in an edited Revolute turns the free part a quarter turn about the mate's axis, +90° about the
/// connectors' Z (pin-block: −90° about world Z, the connectors' Z pointing down); its free rotation doesn't absorb it.
#[gpui::test]
fn q_in_an_edited_revolute_turns_the_free_part_a_quarter(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "edit-q");
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    settle(cx);
    let turn = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let p = v.result.solved.placement(instance(v, "Part 2 <1>", cx)).unwrap();
            glam::DQuat::from_xyzw(p.rotation[0], p.rotation[1], p.rotation[2], p.rotation[3])
        })
    };
    let before = turn(cx);
    let axis = cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let m = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").clone();
            v.edit_mate(m.id, w, cx);
            v.result.connector_world(&m.b, &v.units(cx)).unwrap().z()
        })
    })
    .unwrap();
    settle(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.flip_or_reorient(false, w, cx))).unwrap();
    settle(cx);
    let d = turn(cx) * before.inverse();
    let want = glam::DQuat::from_axis_angle(axis, std::f64::consts::FRAC_PI_2);
    assert!(d.dot(want).abs() > 1.0 - 1e-9, "a quarter turn about the connectors' Z: {d:?} vs {want:?}");
}

/// Live mate-keys-1118: A in a freshly edited Revolute turns the free part 180° about the connector's Y, diag(−1, 1, −1)
/// on pin-block (not about X: a flip alone).
#[gpui::test]
fn a_in_an_edited_revolute_turns_the_free_part_over_about_y(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "edit-a");
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    settle(cx);
    let turn = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let p = v.result.solved.placement(instance(v, "Part 2 <1>", cx)).unwrap();
            glam::DQuat::from_xyzw(p.rotation[0], p.rotation[1], p.rotation[2], p.rotation[3])
        })
    };
    let before = turn(cx);
    let y = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let m = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").clone();
                v.edit_mate(m.id, w, cx);
                v.result.connector_world(&m.b, &v.units(cx)).unwrap().y()
            })
        })
        .unwrap();
    settle(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.flip_or_reorient(true, w, cx))).unwrap();
    settle(cx);
    let d = turn(cx) * before.inverse();
    let want = glam::DQuat::from_axis_angle(y, std::f64::consts::PI);
    assert!(d.dot(want).abs() > 1.0 - 1e-6, "A: 180° about the connector's Y {y:?}: {d:?}");
}

/// Live extras-1118 n0/n1: Edit named position driver mate… with no position makes "Named position 1" and edits it, no
/// undo step yet (n0, asm-mate-menu-edit-driver-mate); ticking a DOF applies at once, with the blue bubble "Revolute 1
/// Rz added to named positions"; closing the selector makes the position an undo step (live: Undo on, no banner).
#[gpui::test]
fn ticking_a_driver_mate_makes_the_first_named_position_at_once(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "np-driver");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let m = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").id;
            let undo_before = v.doc.read(cx).session.can_undo();
            v.open_np_driver(m, cx);
            assert_eq!(v.assembly(cx).unwrap().named_positions.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Named position 1"], "opening the selector makes the first position");
            assert_eq!(v.ui.np_editing, Some(0), "being edited");
            assert_eq!(v.doc.read(cx).session.can_undo(), undo_before, "no undo step yet");
            v.toggle_np_driver(m, 0, cx);
            let a = v.assembly(cx).unwrap();
            assert_eq!(a.position_drivers, vec![(m, 0)]);
            assert_eq!(a.named_positions.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Named position 1"]);
            assert_eq!(v.ui.np_editing, Some(0));
            assert_eq!(v.ui.np_toast.as_deref(), Some("Revolute 1 Rz added to named positions"));
            assert!(v.ui.np_toast_info, "the blue bubble");
            v.accept_np_driver(cx);
            assert!(v.ui.np_driver.is_none());
            assert_eq!(v.assembly(cx).unwrap().position_drivers, vec![(m, 0)]);
            assert_eq!(v.assembly(cx).unwrap().named_positions.len(), 1, "still one position");
            assert!(v.ui.np_editing.is_none() && v.doc.read(cx).session.can_undo(), "closed: no banner, Undo on");
        });
    });
}

/// Live hm1227-explode-missing s28, s31: a step a drag just made is "Explode step", and "Explode step 1" as soon as
/// another instance is picked for it.
#[gpui::test]
fn a_new_explode_step_has_its_name_from_the_first_pick_on(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "explode-name");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            let step: noshape_model::assembly::ExplodeStep = serde_json::from_value(json!({ "instances": [pin], "translation": [0.0, 0.0, 0.006], "rotation_axis": null, "rotation_angle": 0.0 })).unwrap();
            v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(noshape_model::assembly::ExplodedView { name: "Explode 1".into(), steps: vec![], ..Default::default() }));
            v.activate_explode_and_fit(0, cx);
            v.push_explode_step(step, cx);
            v.open_step_edit(0, true, w, cx);
            assert_eq!(v.step_edit_title(cx), "Explode step");
            let Reference::Implicit { on, .. } = face_connector(v, "Part 2 <1>", true, cx).reference else { panic!("an implicit connector") };
            let other = v.assembly(cx).unwrap().instances.iter().map(|i| i.id).find(|i| *i != pin).unwrap();
            v.step_edit_pick(crate::assembly_scene::AsmPickTarget { path: vec![other], reference: *on, kind: crate::scene_builder::PickKind::Face, occ: 0, anchor: None }, cx);
            assert_eq!(v.step_edit.as_ref().unwrap().instances.len(), 2);
            assert_eq!(v.step_edit_title(cx), "Explode step 1", "named once another instance is picked");
        })
    })
    .unwrap();
}

/// Live asm-views2-1118: a step a drag just made (its dialog open): Enter keeps it, editing goes on; Esc removes it and
/// also ends "Editing Explode 1" (one Esc).
#[gpui::test]
fn esc_on_a_new_explode_step_removes_it_and_ends_the_editing(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "explode-esc");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            let step: noshape_model::assembly::ExplodeStep = serde_json::from_value(json!({ "instances": [pin], "translation": [0.0, 0.0, 0.0], "rotation_axis": null, "rotation_angle": 0.0 })).unwrap();
            v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(noshape_model::assembly::ExplodedView { name: "Explode 1".into(), steps: vec![], ..Default::default() }));
            v.activate_explode_and_fit(0, cx);
            let steps = |v: &AssemblyView, cx: &gpui_kit::App| v.assembly(cx).unwrap().exploded_views[0].steps.len();
            for (enter, left) in [(true, 1), (false, 1)] {
                v.push_explode_step(step.clone(), cx);
                v.open_step_edit(steps(v, cx) - 1, true, w, cx);
                if enter {
                    v.on_accept(&crate::actions::Accept, w, cx);
                    assert!(v.step_edit.is_none() && v.explode_edit, "Enter: kept, still editing");
                } else {
                    v.on_cancel(&crate::actions::Cancel, w, cx);
                    assert!(v.step_edit.is_none() && !v.explode_edit && v.explode.is_none(), "Esc: editing ended");
                }
                assert_eq!(steps(v, cx), left);
            }
        });
    })
    .unwrap();
}

/// Live asm-views2-1118: "Activate Explode 1" jumps to the exploded state and the camera to fit the exploded parts in
/// one frame (no playback, no animation).
#[gpui::test]
fn activating_an_exploded_view_jumps_to_it_and_to_fit(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "explode-activate");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            let step: noshape_model::assembly::ExplodeStep = serde_json::from_value(json!({ "instances": [pin], "translation": [0.0, 0.0, 0.5], "rotation_axis": null, "rotation_angle": 0.0 })).unwrap();
            v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(noshape_model::assembly::ExplodedView { name: "Explode 1".into(), steps: vec![step], ..Default::default() }));
            let before = v.result.instance_bounds(pin).unwrap();
            let distance = v.viewport.read(cx).camera.distance;
            v.activate_explode_and_fit(0, cx);
            assert_eq!(v.explode, Some(0));
            assert!(v.explode_progress.is_none(), "no playback");
            let after = v.result.instance_bounds(pin).unwrap();
            assert!((after.0.z - before.0.z - 0.5).abs() < 1e-6, "exploded at once: {before:?} -> {after:?}");
            assert!(v.viewport.read(cx).animation().is_none(), "no animation");
            assert!(v.viewport.read(cx).camera.distance > distance, "zoomed out to the exploded pin at once");
        });
    })
    .unwrap();
}

/// Interaction-feel "Add exploded view" / "Done": Add exploded view opens "Explode 1" editing (the yellow banner);
/// its step moves the pin; the banner's Done puts the parts back where the mates have them and ends the editing.
#[gpui::test]
fn an_exploded_views_done_puts_the_parts_back(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "explode-done");
    let (window, view) = open_assembly_with_front(cx, &path);
    let (pin, before) = cx.update(|cx| {
        let v = view.read(cx);
        let pin = instance(v, "Part 2 <1>", cx);
        (pin, v.result.instance_bounds(pin).unwrap())
    });
    cx.update(|cx| view.update(cx, |v, cx| {
        v.add_exploded_view(cx);
        let step: noshape_model::assembly::ExplodeStep = serde_json::from_value(json!({ "instances": [pin], "translation": [0.0, 0.0, 0.5], "rotation_axis": null, "rotation_angle": 0.0 })).unwrap();
        v.push_explode_step(step, cx);
        // As the triad's drag does after its step.
        v.reapply_display(cx);
    }));
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.explode_edit && v.explode == Some(0), "editing Explode 1");
        assert!((v.result.instance_bounds(pin).unwrap().0.z - before.0.z - 0.5).abs() < 1e-6, "the step moved the pin");
    });
    let done = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("banner-done").expect("the banner's Done");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(done.center(), gpui_kit::Modifiers::none());
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(!v.explode_edit && v.explode.is_none(), "Done ends the editing");
        assert!((v.result.instance_bounds(pin).unwrap().0 - before.0).length() < 1e-6, "the pin back at its mated place");
        assert_eq!(v.assembly(cx).unwrap().exploded_views[0].steps.len(), 1, "the step kept");
    });
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("banner-done").is_none(), "the banner gone");
}

/// Interaction-feel "Row click" / "Activate" (Exploded views panel): a click on a view's row selects it and explodes
/// nothing; activated, a hovered step row lights its instances.
#[gpui::test]
fn an_exploded_views_row_click_only_selects_and_a_hovered_step_lights_its_parts(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "explode-row");
    let (window, view) = open_assembly_with_front(cx, &path);
    let pin = cx.update(|cx| instance(view.read(cx), "Part 2 <1>", cx));
    cx.update(|cx| view.update(cx, |v, cx| {
        let step: noshape_model::assembly::ExplodeStep = serde_json::from_value(json!({ "instances": [pin], "translation": [0.0, 0.0, 0.5], "rotation_axis": null, "rotation_angle": 0.0 })).unwrap();
        v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(noshape_model::assembly::ExplodedView { name: "Explode 1".into(), steps: vec![step], ..Default::default() }));
        v.panel = Some(super::SidePanel::Explode);
        cx.notify();
    }));
    draw(cx, window);
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ex-row-0").expect("Explode 1's row");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(gpui_kit::point(row.left() + px(80.), row.center().y), gpui_kit::Modifiers::none());
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.ui.explode_sel, Some((0, None)), "the row selected");
        assert!(v.explode.is_none() && !v.explode_edit, "no explode");
    });
    cx.update(|cx| view.update(cx, |v, cx| v.activate_explode_and_fit(0, cx)));
    draw(cx, window);
    let step = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ex-step-0-0").expect("the active view's step row");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(step.center(), None, gpui_kit::Modifiers::none());
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).ui.step_hover.clone()), vec![pin], "the hovered step lights its instance");
}

/// Live2 hm1226-explode-reset, hm1227-explode-missing: a double-click on an exploded view's row fits the view to the
/// exploded parts, also when they all are in it already; Done leaves the camera.
#[gpui::test]
fn a_double_click_on_an_exploded_views_row_fits_the_view(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "explode-fit");
    let (window, view) = open_assembly_with_front(cx, &path);
    let pin = cx.update(|cx| instance(view.read(cx), "Part 2 <1>", cx));
    cx.update(|cx| view.update(cx, |v, cx| {
        let step = noshape_model::assembly::ExplodeStep::translate(vec![pin], [0.0, 0.0, 0.5]);
        v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(noshape_model::assembly::ExplodedView { name: "Explode 1".into(), steps: vec![step], ..Default::default() }));
        v.panel = Some(super::SidePanel::Explode);
        cx.notify();
    }));
    draw(cx, window);
    let camera = |cx: &mut TestAppContext| cx.update(|cx| (view.read(cx).viewport.read(cx).camera.target, view.read(cx).viewport.read(cx).camera.distance));
    let twice = |cx: &mut TestAppContext| {
        let mut w = gpui_kit::VisualTestContext::from_window(window, cx);
        let row = w.debug_bounds("ex-row-0").expect("Explode 1's row");
        let position = gpui_kit::point(row.left() + px(80.), row.center().y);
        for click_count in [1, 2] {
            w.simulate_event(gpui_kit::MouseDownEvent { position, button: gpui_kit::MouseButton::Left, modifiers: Default::default(), click_count, first_mouse: false });
            w.simulate_event(gpui_kit::MouseUpEvent { position, button: gpui_kit::MouseButton::Left, modifiers: Default::default(), click_count });
        }
        draw(cx, window);
    };
    twice(cx);
    assert!(cx.update(|cx| view.read(cx).explode == Some(0) && view.read(cx).explode_edit), "the view is edited");
    let fitted = camera(cx);
    let tall = cx.update(|cx| view.read(cx).viewport.read(cx).fit_bounds.map(|(lo, hi)| hi.z - lo.z)).unwrap();
    assert!(tall > 0.45, "to the exploded parts: {tall}");
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.camera.distance *= 3.0));
    let far = camera(cx);
    twice(cx);
    assert!(cx.update(|cx| view.read(cx).explode.is_none()), "a double-click ends it too");
    assert_eq!(camera(cx), far, "ending it leaves the camera");
    twice(cx);
    let again = camera(cx);
    assert!((again.1 / fitted.1 - 1.0).abs() < 1e-3 && again.0.distance(fitted.0) < 1e-4, "all is in view, fitted again: {again:?}, first {fitted:?}");
}

/// Onshape help "Exploded views": a step with an instance the assembly is without is red, and its view with it; the
/// other steps aren't, and with the instance back none is.
#[gpui::test]
fn an_explode_step_without_its_instance_is_red_with_its_view(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "explode-red");
    let (window, view) = open_assembly_with_front(cx, &path);
    let (first, second) = cx.update(|cx| (instance(view.read(cx), "Part 1 <1>", cx), instance(view.read(cx), "Part 2 <1>", cx)));
    let step = |id| noshape_model::assembly::ExplodeStep::translate(vec![id], [0.0, 0.0, 0.5]);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(noshape_model::assembly::ExplodedView { name: "Explode 1".into(), steps: vec![step(first), step(second)], ..Default::default() }));
        v.panel = Some(super::SidePanel::Explode);
        v.ui.explode_open.insert(0);
        cx.notify();
    }));
    let red = |cx: &mut TestAppContext| {
        draw(cx, window);
        let mut w = gpui_kit::VisualTestContext::from_window(window, cx);
        [("ex-name-0", "ex-name-0 error"), ("ex-step-name-0-0", "ex-step-name-0-0 error"), ("ex-step-name-0-1", "ex-step-name-0-1 error")].map(|(plain, error)| {
            let (plain, error) = (w.debug_bounds(plain).is_some(), w.debug_bounds(error).is_some());
            assert!(plain != error, "the row is drawn once");
            error
        })
    };
    assert_eq!(red(cx), [false, false, false], "both instances there");
    cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![second], true, cx)));
    assert_eq!(red(cx), [true, false, true], "Part 2 <1> suppressed");
    let error = |cx: &mut TestAppContext, k: usize| cx.update(|cx| {
        let v = view.read(cx);
        v.explode_step_error(&v.assembly(cx).unwrap().exploded_views[0].steps[k], cx)
    });
    assert_eq!([error(cx, 0), error(cx, 1)], [None, Some("One or more explode step instances are suppressed.")]);
    cx.update(|cx| view.update(cx, |v, cx| v.activate_explode(Some(0), cx)));
    assert_eq!(red(cx), [false, false, true], "the active view's name stays blue (live hm1227-explode-missing)");
    cx.update(|cx| view.update(cx, |v, cx| v.activate_explode(None, cx)));
    cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![second], false, cx)));
    assert_eq!(red(cx), [false, false, false], "Part 2 <1> back");
    cx.update(|cx| view.update(cx, |v, cx| v.edit("Delete : Part 2 <1>", cx, |a| a.instances.retain(|i| i.id != second))));
    assert_eq!(red(cx), [true, false, true], "Part 2 <1> deleted");
    assert_eq!([error(cx, 0), error(cx, 1)], [None, Some("Failed to resolve all instances.")]);
}

/// Interaction-feel "Section view…" / "Section: a face click" / "Section Esc": opened with nothing under the pointer
/// the dialog is empty under the blue hint; a face click adds a plane through the face and takes the hint away; Esc
/// cancels, no section left.
#[gpui::test]
fn a_section_view_opens_empty_takes_a_face_and_esc_cancels_it(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let (window, view) = pattern_assembly(cx, "section-feel");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.hover = None;
            v.toggle_section(w, cx);
            let s = v.ui.section.as_ref().expect("the dialog");
            assert!(s.dialog.is_some() && s.planes.is_empty(), "opened empty");
            assert_eq!(v.message.as_ref().map(|(e, m)| (*e, m.as_str())), Some((false, "Select a plane, planar face, cylinder, cone, or mate connector.")), "the blue hint");
            let top = face_connector(v, "Part 1 <1>", true, cx);
            let Reference::Implicit { on, .. } = &top.reference else { panic!("an implicit connector") };
            let id = instance(v, "Part 1 <1>", cx);
            let occ = v.result.occurrences.iter().position(|o| o.top() == id).unwrap();
            v.section_pick(AsmPickTarget { path: vec![id], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None }, cx);
            let s = v.ui.section.as_ref().unwrap();
            assert_eq!(s.planes.len(), 1, "a plane through the face");
            assert!(s.planes[0].normal.z.abs() > 0.99, "parallel to the top face: {:?}", s.planes[0].normal);
            assert!(v.message.is_none(), "the hint gone");
            v.on_cancel(&crate::actions::Cancel, w, cx);
            assert!(v.ui.section.is_none(), "Esc cancels: no section");
        })
    })
    .unwrap();
}

/// Live extras-1118: opening Linear pattern adds its red row at once, counted in "Instances (N)".
#[gpui::test]
fn an_opened_linear_pattern_counts_its_row(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "pattern-count");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let before = v.instance_count(cx);
            v.open_pattern(super::PatternDialogKind::Linear, w, cx);
            assert!(v.pending_pattern_row(cx).is_some(), "the red row");
            assert_eq!(v.instance_count(cx), before + 1);
        });
    })
    .unwrap();
}

/// Live parity-open-1120 ap1: a Linear pattern's Distance of 0 is marked invalid as a Part Studio field (pink, red
/// underline); the count stays plain, and a positive distance clears it.
#[gpui::test]
fn a_zero_pattern_distance_is_marked_invalid(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "pattern-zero-distance");
    let (window, view) = open_assembly_with_front(cx, &path);
    let set = |cx: &mut TestAppContext, text: &'static str| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let d = v.pattern.as_ref().unwrap().distance.clone();
                d.update(cx, |f, cx| f.set_text(text, w, cx));
                cx.notify();
            })
        })
        .unwrap();
        draw(cx, window);
    };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::PatternDialogKind::Linear, w, cx))).unwrap();
    let marked = |cx: &mut TestAppContext, label: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("pat-invalid {label}").leak()).is_some();
    set(cx, "0 mm");
    assert!(marked(cx, "Distance"), "0 mm marked");
    assert!(!marked(cx, "Instance count"), "the count stays plain");
    set(cx, "10 mm");
    assert!(!marked(cx, "Distance"), "10 mm clears it");
}

/// Live asm-linear-pattern-two-directions-ok s20-s23 (ASM-PATTERN-SECOND-DIRECTION-COUNT): the second direction's
/// Distance typed over with its own value ("25" over "25 mm") and Enter applies it, the dialog stays open; the next
/// Enter accepts.
#[gpui::test]
fn enter_after_typing_the_same_value_applies_it_and_keeps_the_pattern_open(cx: &mut TestAppContext) {
    use gpui_kit::Focusable as _;
    cx.update(|cx| {
        cx.bind_keys(crate::actions::default_key_bindings());
        super::bind_keys(cx);
    });
    let path = pattern_document(cx, "pattern-enter-same");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.open_pattern(super::PatternDialogKind::Linear, w, cx);
            v.pattern.as_mut().unwrap().second = true;
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    let text = cx.update(|cx| view.read(cx).pattern.as_ref().unwrap().distance2.read(cx).text().to_string());
    assert_eq!(text, "25 mm");
    cx.update_window(window, |_, w, cx| {
        let d = view.read(cx).pattern.as_ref().unwrap().distance2.read(cx).state().read(cx).focus_handle(cx);
        w.focus(&d, cx);
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("secondary-a");
    vcx.simulate_input("25");
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    // (Nothing picked: an accept tried says so in the message.)
    assert!(cx.update(|cx| view.read(cx).pattern.is_some() && view.read(cx).message.is_none()), "the first Enter only applies the typed value");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).message.is_some()), "the next Enter accepts");
}

/// FEEL-TAB-TO-FLIP-FOCUS (live workflows-1123 04 s9, 05 s18): Tab from a linear / circular pattern's Instance count
/// puts the keyboard on the flip icon beside it (its 2 px #1651b0 underline, the count's 1 px line blue); the second
/// direction's count on its own flip.
#[gpui::test]
fn tab_from_a_patterns_instance_count_focuses_its_flip(cx: &mut TestAppContext) {
    use gpui_kit::Focusable as _;
    cx.update(|cx| {
        cx.bind_keys(crate::actions::default_key_bindings());
        super::bind_keys(cx);
    });
    let path = pattern_document(cx, "pattern-tab-flip");
    let (window, view) = open_assembly_with_front(cx, &path);
    for kind in [super::PatternDialogKind::Linear, super::PatternDialogKind::Circular] {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.open_pattern(kind, w, cx);
                let count = v.pattern.as_ref().unwrap().count.read(cx).state().read(cx).focus_handle(cx);
                w.focus(&count, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let flip = vcx.update(|w, cx| view.read(cx).pattern_flip_focus[0].is_focused(w));
        assert!(!flip, "{kind:?}: the count has the keyboard first");
        vcx.simulate_keystrokes("tab");
        let flip = vcx.update(|w, cx| view.read(cx).pattern_flip_focus[0].is_focused(w));
        assert!(flip, "{kind:?}: Tab from Instance count puts the keyboard on the flip");
        let line = vcx.update(|w, cx| view.read(cx).pattern.as_ref().unwrap().count.read(cx).companion_focused(w));
        assert!(line, "{kind:?}: the count's underline blue while its flip has the keyboard");
    }
    // The second direction's count tabs to its own flip (live wf23 05 s18), not the first's.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.open_pattern(super::PatternDialogKind::Linear, w, cx);
            v.pattern.as_mut().unwrap().second = true;
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let count = view.read(cx).pattern.as_ref().unwrap().count2.read(cx).state().read(cx).focus_handle(cx);
        w.focus(&count, cx);
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("tab");
    let (first, second) = vcx.update(|w, cx| (view.read(cx).pattern_flip_focus[0].is_focused(w), view.read(cx).pattern_flip_focus[1].is_focused(w)));
    assert!(second && !first, "Tab from the second direction's count puts the keyboard on its flip (first {first}, second {second})");
}

/// Presses the block by a corner of its top in Snap mode; where that is on the screen, and its top's point (x, y) of ±0.5.
fn press_the_block_in_snap_mode(v: &mut AssemblyView, w: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<AssemblyView>) -> (glam::DVec2, impl Fn(f64, f64) -> glam::DVec3 + use<>) {
    let block = instance(v, "Part 1 <1>", cx);
    let (lo, hi) = v.result.instance_bounds(block).unwrap();
    let on_top = move |x: f64, y: f64| (lo + hi) * 0.5 + (hi - lo) * glam::DVec3::new(x, y, 0.5);
    v.toggle_snap(w, cx);
    let at = v.viewport.read(cx).project(on_top(0.46, 0.44)).unwrap();
    v.hover = v.raycast_hit(at, &[], cx).map(|(t, _)| t);
    // The pointer comes in over the face's middle: where it enters, the face's centre is offered.
    v.pointer = v.viewport.read(cx).project(on_top(0.1, 0.1)).unwrap();
    v.connector_from_hover(cx);
    std::thread::sleep(std::time::Duration::from_millis(60));
    v.pointer = at;
    v.start_snap_drag(at, cx);
    assert!(v.drag.is_none(), "nothing holds the block");
    (at, on_top)
}

/// Live hm0101-asm-snapfree: a part without mates follows the pointer over empty space in Snap mode, parallel to the
/// screen, by the connector nearest the pointer as the drag starts; letting go keeps it, one Undo takes it back.
#[gpui::test]
fn a_snap_mode_drag_of_a_part_without_mates_follows_the_pointer_over_nothing(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "snap-free");
    let middle = |v: &AssemblyView, cx: &gpui_kit::App| {
        let (lo, hi) = v.result.instance_bounds(instance(v, "Part 1 <1>", cx)).unwrap();
        (lo + hi) * 0.5
    };
    let before = cx.update(|cx| middle(view.read(cx), cx));
    let steps = cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let pulled = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let (at, on_top) = press_the_block_in_snap_mode(v, w, cx);
                let by_the_edge = v.viewport.read(cx).project(on_top(0.49, 0.02)).unwrap();
                let units = v.units(cx);
                let source = |v: &AssemblyView| v.result.connector_world(&v.snap_drag.as_ref().unwrap().sources[0], &units).unwrap().origin;
                assert!(source(v).distance(on_top(0.5, 0.5)) < 1e-6, "the corner as pressed");
                v.update_snap_drag(at + (by_the_edge - at).normalize() * 4.0, cx);
                let moved = middle(v, cx) - before;
                v.update_snap_drag(by_the_edge, cx);
                assert!(source(v).distance(on_top(0.5, 0.0) + middle(v, cx) - before) < 1e-6, "the edge's middle as the drag starts");
                assert!(moved.length() > 1e-5, "it follows from the first move");
                let to = at + glam::DVec2::new(-60.0, -260.0);
                v.update_snap_drag(to, cx);
                assert!(v.snap_drag.as_ref().unwrap().target.is_none());
                let (moved, vp) = (middle(v, cx) - before, v.viewport.read(cx));
                assert!(moved.dot(vp.camera.forward()).abs() < 1e-9, "parallel to the screen");
                let held = source(v);
                let gone = vp.project(held).unwrap() - vp.project(held - moved).unwrap();
                assert!(gone.distance(to - at) < 0.1, "with the pointer: {gone} for {}", to - at);
                v.finish_snap_drag(w, cx);
                assert!(v.mate.is_none() && v.snap.is_some(), "no mate, Snap mode stays on");
                moved
            })
        })
        .unwrap();
    let at = |goal: glam::DVec3, cx: &mut TestAppContext| {
        super::feel_tests::wait_until(cx, window, &view, |v, cx| v.ui.real_result_in && middle(v, cx).distance(goal) < 1e-9);
    };
    at(before + pulled, cx);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(middle(v, cx).distance(before + pulled) < 1e-9, "kept when let go");
        assert_eq!(v.doc.read(cx).session.undo_len(), steps + 1);
    });
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    at(before, cx);
    assert!(cx.update(|cx| middle(view.read(cx), cx)).distance(before) < 1e-9, "one Undo takes it back");
}

/// Live hm0101-asm-snapoff, snapmode-1118: pulled off its target again a part without mates keeps the turn it snapped
/// with, its connector at the pointer at that target's depth; Esc doesn't cancel the drag, and letting go there keeps it,
/// without a mate, in one step to undo.
#[gpui::test]
fn a_snap_mode_drag_off_its_target_keeps_the_turn_and_the_depth(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "snap-drag");
    let pose = |v: &AssemblyView, cx: &gpui_kit::App| v.result.solved.placement(instance(v, "Part 1 <1>", cx)).unwrap();
    let apart = |a: noshape_model::assembly::Placement, b: noshape_model::assembly::Placement| {
        let [a, b] = [a, b].map(|p| noshape_model::assembly::eval::placement_to_frame(&p));
        (a.origin - b.origin).length() + (a.x() - b.x()).length() + (a.z() - b.z()).length()
    };
    let before = cx.update(|cx| pose(view.read(cx), cx));
    let steps = cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let left = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let (at, _) = press_the_block_in_snap_mode(v, w, cx);
                let units = v.units(cx);
                let source = |v: &AssemblyView| {
                    let s = v.snap_drag.as_ref().unwrap();
                    v.result.connector_world(&s.sources[s.source_ix], &units).unwrap()
                };
                // The connector is settled by the second move.
                for _ in 0..2 {
                    v.update_snap_drag(at + glam::DVec2::new(0.0, -4.0), cx);
                }
                // Of two targets in one pull the last counts.
                let mut depths = Vec::new();
                for pin in ["Part 2 <1>", "Part 2 <2>"] {
                    let pin = v.result.connector_world(&face_connector(v, pin, true, cx), &units).unwrap().origin;
                    let over = v.viewport.read(cx).project(pin).unwrap();
                    v.update_snap_drag(over, cx);
                    assert!(v.snap_drag.as_ref().unwrap().target.is_some());
                    let snapped = source(v);
                    for off in [at + glam::DVec2::new(0.0, -300.0), at + glam::DVec2::new(-40.0, -260.0)] {
                        v.update_snap_drag(off, cx);
                        assert!(v.snap_drag.as_ref().unwrap().target.is_none());
                        let now = source(v);
                        let vp = v.viewport.read(cx);
                        assert!(now.x().distance(snapped.x()) < 1e-9 && now.z().distance(snapped.z()) < 1e-9, "the turn it snapped with");
                        assert!((now.origin - pin).dot(vp.camera.forward()).abs() < 1e-9, "at the target's depth");
                        assert!(vp.project(now.origin).unwrap().distance(off) < 0.1, "its connector at the pointer");
                    }
                    depths.push(pin.dot(v.viewport.read(cx).camera.forward()));
                }
                assert!((depths[0] - depths[1]).abs() > 1e-3, "two depths");
                v.on_cancel(&crate::actions::Cancel, w, cx);
                assert!(v.snap_drag.is_some(), "Esc doesn't cancel the drag");
                let left = pose(v, cx);
                v.finish_snap_drag(w, cx);
                assert!(v.mate.is_none() && v.message.is_none(), "no mate, {:?}", v.message);
                assert!(v.snap.is_some(), "snap mode stays on");
                left
            })
        })
        .unwrap();
    let at = |goal, cx: &mut TestAppContext| {
        super::feel_tests::wait_until(cx, window, &view, |v, cx| v.ui.real_result_in && apart(pose(v, cx), goal) < 1e-9);
        assert!(cx.update(|cx| apart(pose(view.read(cx), cx), goal)) < 1e-9);
    };
    at(left, cx);
    assert_eq!(cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len()), steps + 1);
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    at(before, cx);
}

/// Drags the pin by its top face's connector onto the block's top-face centre in Snap mode: the two connectors.
fn snap_the_pin_onto_the_block(v: &mut AssemblyView, w: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<AssemblyView>) -> (MateConnectorRef, MateConnectorRef) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let pin = instance(v, "Part 2 <1>", cx);
    let top = face_connector(v, "Part 2 <1>", true, cx);
    let Reference::Implicit { on, .. } = &top.reference else { panic!("an implicit connector") };
    let occ = v.result.occurrences.iter().position(|o| o.top() == pin).unwrap();
    v.hover = Some(AsmPickTarget { path: vec![pin], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None });
    let units = v.units(cx);
    let from = v.viewport.read(cx).project(v.result.connector_world(&top, &units).unwrap().origin).unwrap();
    v.pointer = from;
    v.start_snap_drag(from, cx);
    let target = face_connector(v, "Part 1 <1>", true, cx);
    let onto = v.viewport.read(cx).project(v.result.connector_world(&target, &units).unwrap().origin).unwrap();
    v.update_snap_drag(onto + glam::DVec2::new(5.0, 5.0), cx);
    v.finish_snap_drag(w, cx);
    (top, target)
}

/// Live hm0101-asm-snapsub2: let go over a snap target, a part that already has a mate gets the Fastened dialog with both
/// connectors too, its title red for the other mate; nothing to undo in it.
#[gpui::test]
fn a_snap_mode_drag_of_a_mated_part_opens_a_fastened_with_a_red_title(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "snap-mated");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.edit("Insert : mate", cx, |asm| {
                asm.mates.push(noshape_model::assembly::Mate::new(noshape_model::assembly::MateId(901), "Revolute 1".into(), MateType::Revolute, a, b));
            });
            v.schedule_eval(w, cx);
        })
    })
    .unwrap();
    let solved = |v: &AssemblyView, cx: &gpui_kit::App| {
        let at = |name, up| v.result.connector_world(&face_connector(v, name, up, cx), &v.units(cx)).unwrap().origin;
        at("Part 2 <1>", false).distance(at("Part 1 <1>", true)) < 1e-6
    };
    for _ in 0..400 {
        if cx.update(|cx| solved(view.read(cx), cx)) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    assert!(cx.update(|cx| solved(view.read(cx), cx)), "the pin on its Revolute");
    let picks = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.toggle_snap(w, cx);
                snap_the_pin_onto_the_block(v, w, cx)
            })
        })
        .unwrap();
    let error = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mate.as_ref().and_then(|s| s.dialog.read(cx).regen_error(cx)));
    for _ in 0..400 {
        if error(cx).is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    assert!(error(cx).is_some(), "a red title beside the Revolute");
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.result.mates.iter().any(|m| m.id == noshape_model::assembly::MateId(901) && !m.ok), "the Revolute red too");
        let at = |c: &MateConnectorRef| v.result.connector_world(c, &v.units(cx)).unwrap().origin;
        assert!(at(&picks.0).distance(at(&picks.1)) < 1e-6, "the pin stays where it snapped");
        let d = v.mate.as_ref().expect("the Fastened dialog").dialog.read(cx);
        assert_eq!(d.mate_type(), MateType::Fastened);
        assert_eq!(d.slots()[..2], [Some(picks.0), Some(picks.1)]);
        assert_eq!(d.pick_history(), (false, false), "nothing to undo or redo");
        assert_eq!(v.assembly(cx).unwrap().mates.last().unwrap().name, "Revolute 1", "nothing committed");
    });
}

/// Live snapmode-1118: a snap-mode drag of the pin's top-face connector onto the block's top-face centre lands it there
/// with the frames aligned (the tops flush, the pin sunk in), opens an uncommitted Fastened dialog with both
/// connectors (Ctrl+Z in it does nothing), and Esc closes it with no mate, the pin staying where it snapped.
#[gpui::test]
fn a_snap_mode_drag_lands_aligned_and_opens_an_uncommitted_fastened(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "snap-onto");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let mates = v.assembly(cx).unwrap().mates.len();
            v.toggle_snap(w, cx);
            let (top, target) = snap_the_pin_onto_the_block(v, w, cx);
            let units = v.units(cx);
            let (a, b) = (v.result.connector_world(&top, &units).unwrap(), v.result.connector_world(&target, &units).unwrap());
            assert!(a.origin.distance(b.origin) < 1e-9 && a.z().dot(b.z()) > 0.999, "aligned onto the centre: {a:?} {b:?}");
            let s = v.mate.as_ref().expect("the Fastened dialog");
            let d = s.dialog.read(cx);
            assert!(d.mate_type() == MateType::Fastened && d.connectors_complete());
            assert_eq!(v.assembly(cx).unwrap().mates.len(), mates, "nothing committed");
            assert!(v.snap.is_some(), "snap mode stays on");
            let slots = v.mate.as_ref().unwrap().dialog.read(cx).slots();
            v.mate_undo(false, w, cx);
            assert_eq!(v.mate.as_ref().unwrap().dialog.read(cx).slots(), slots, "Ctrl+Z does nothing");
            v.on_cancel(&crate::actions::Cancel, w, cx);
            assert!(v.mate.is_none());
            assert_eq!(v.assembly(cx).unwrap().mates.len(), mates, "no mate");
        });
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|cx| {
        let v = view.read(cx);
        let units = v.units(cx);
        let (a, b) = (face_connector(v, "Part 2 <1>", true, cx), face_connector(v, "Part 1 <1>", true, cx));
        assert!(v.result.connector_world(&a, &units).unwrap().origin.distance(v.result.connector_world(&b, &units).unwrap().origin) < 1e-9, "stays where it snapped");
    });
}

/// Live2 hm1222-userflow5 s187-s191, both takes: Shift+N on a selected mate row opens its name in place, as on a
/// selected instance (asm-feel3-1118 once read nothing for the mate).
#[gpui::test]
fn shift_n_renames_a_selected_instance_and_a_selected_mate(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "shift-n");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selected_mate = v.assembly(cx).unwrap().mates.first().map(|m| m.id);
            let mate = v.selected_mate.expect("the mate");
            v.rename_selected(w, cx);
            assert!(matches!(v.ui.rename.take(), Some((super::behaviors::RenameRow::Feature(id), ..)) if id == mate), "a mate: renamed");
            v.selected_mate = None;
            v.selected = vec![instance(v, "Part 1 <1>", cx)];
            v.rename_selected(w, cx);
            assert!(v.ui.rename.is_some(), "an instance: renamed");
        })
    })
    .unwrap();
}

/// Live asm-feel3-1118: a dragged instance row lands above the row under the pointer, or below it past the row's
/// middle (the drop line switches there); the drag starts past 7 px (8 drags, 6 doesn't).
#[test]
fn a_dragged_instance_row_lands_by_the_rows_middle() {
    use super::behaviors::{LIST_DRAG_PX, list_drop_before};
    let [a, b, c] = [1, 2, 3].map(InstanceId);
    let order = [a, b, c];
    assert_eq!(list_drop_before(&order, c, a, false), Some(a), "upper half of A: above A");
    assert_eq!(list_drop_before(&order, c, a, true), Some(b), "lower half of A: between A and B");
    assert_eq!(list_drop_before(&order, b, a, true), Some(c), "B onto A's lower half: skips itself");
    assert_eq!(list_drop_before(&order, a, c, true), None, "lower half of the last row: the end");
    const { assert!(6.0 <= LIST_DRAG_PX && LIST_DRAG_PX < 8.0) };
}

/// Live manip-feel-1118 m9: an arrow drag keeps where the arrow was grabbed: at the press point it reads 0 mm (ours jumped
/// the instance's origin to the pointer, 4.3 mm after 6 px).
#[gpui::test]
fn a_triad_arrow_drag_keeps_its_grab_point(cx: &mut TestAppContext) {
    use gpui_kit::Modifiers;
    use crate::viewport::ViewportEvent;
    let (window, view) = pattern_assembly(cx, "arrow-grab");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selected = vec![instance(v, "Part 2 <1>", cx)];
            let f = v.manipulator(cx).expect("a triad");
            let shaft = v.viewport.read(cx).project(f.origin + f.x() * v.manip_size(cx) * 0.6).unwrap();
            v.manip_hover = Some(ManipHandle::Axis(0));
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: shaft, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.drag.as_mut().expect("an arrow drag").started = true;
            v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: shaft }, w, cx);
            let value = v.drag.as_ref().unwrap().value;
            assert!(value.abs() < 1e-9, "0 at the grab point: {value}");
        })
    })
    .unwrap();
}

/// Live asm-dstates-1118: Display states opens with its "New display state name" box focused; Esc there closes the
/// panel, nothing focused (qa asm-display-states-open-escape).
#[gpui::test]
fn display_states_opens_with_its_name_box_focused(cx: &mut TestAppContext) {
    use gpui_kit::Focusable as _;
    let path = pattern_document(cx, "ds-focus");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_display_states(w, cx);
            let st = v.ui.ds_name.clone().expect("the name box");
            assert!(st.read(cx).focus_handle(cx).is_focused(w), "focused");
        })
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("escape");
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let v = view.read(cx);
        assert!(!v.ui.display_states, "Esc closed the panel");
        assert!(!v.ui.ds_name.as_ref().unwrap().read(cx).focus_handle(cx).is_focused(w), "the name box lost the keyboard");
    })
    .unwrap();
}

/// Live asm-create-part-studio-in-context-finished: with Origin of new Part Studio open, a click on the origin's glyph
/// fills its field with the Origin.
#[gpui::test]
fn in_context_origin_takes_the_origin_glyph(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    let path = pattern_document(cx, "ps-in-ctx-origin");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.open_ps_in_context(false, cx))).unwrap();
    draw(cx, window);
    cx.run_until_parked();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = crate::assembly_scene::overlay_id(v.built.as_ref().expect("a scene"), crate::assembly_scene::OverlayPick::Origin);
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(id), position: glam::DVec2::new(400.0, 300.0), modifiers: gpui_kit::Modifiers::default() }, w, cx);
            assert_eq!(v.ui.ps_in_context, Some(super::behaviors::PsOrigin::Origin));
        })
    })
    .unwrap();
}

/// Live asm-display-states-create: a name typed in the box and Enter saves the state (the select on it, the box empty
/// and let go, Undo there); the parity state reads the typed name in place of the hint.
#[gpui::test]
fn display_states_enter_saves_the_typed_name(cx: &mut TestAppContext) {
    use gpui_kit::Focusable as _;
    let path = pattern_document(cx, "ds-enter");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_display_states(w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_input("State A");
    draw(cx, window);
    let dialog = |cx: &mut TestAppContext| {
        let st = cx.update_window(window, |_, _, cx| view.read(cx).ui_state(cx)).unwrap();
        st["dialog"].clone()
    };
    let d = dialog(cx);
    assert_eq!((d["text"][0].as_str(), d["fields"][0]["value"].as_str()), (Some("State A"), Some("State A")), "{d}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let v = view.read(cx);
        let names: Vec<String> = v.assembly(cx).map(|a| a.display_states.iter().map(|d| d.name.clone()).collect()).unwrap_or_default();
        assert_eq!(names, vec!["State A".to_string()]);
        assert!(!v.ui.ds_name.as_ref().unwrap().read(cx).focus_handle(cx).is_focused(w), "the name box let go");
    })
    .unwrap();
    let d = dialog(cx);
    assert_eq!(d["text"], serde_json::json!(["(New display state name)"]), "{d}");
    // The parity state too (qa uipver2-1129 asm-display-states-create s5: live's focus none).
    let st = cx.update_window(window, |_, _, cx| view.read(cx).ui_state(cx)).unwrap();
    assert!(st["focus"].is_null() || st["focus"]["kind"] == "none", "{}", st["focus"]);
    assert_eq!(d["fields"][1]["value"].as_str(), Some("State A"), "{d}");
}

/// Live snap-diag-1118 (retaken): a dot of the face under the pointer takes a snap drag's connector within 51 px in x
/// and in y (45° up-left at (51, 51), straight up at 50); 52 px either way doesn't.
#[test]
fn a_snap_drags_reach_is_51_px_in_x_and_y() {
    use crate::assembly_view::panels::in_snap_reach;
    let at = glam::DVec2::new(400.0, 300.0);
    for (d, reach) in [((51.0, 51.0), true), ((0.0, -50.0), true), ((26.0, 49.0), true), ((0.0, -52.0), false), ((52.0, 10.0), false)] {
        assert_eq!(in_snap_reach(at + glam::DVec2::from(d), at), reach, "{d:?}");
    }
}

/// Live asm/feel-1117 c-a-rowhover: hovering an instance's row outlines the part in the graphics, in hover orange, with
/// no tint on its faces (was: the accent fill).
#[gpui::test]
fn a_hovered_instance_row_outlines_the_part_without_a_tint(cx: &mut TestAppContext) {
    use noshape_render::scene::state;
    let (window, view) = pattern_assembly(cx, "row-hover");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.ui.list_hover = Some(instance(v, "Part 1 <1>", cx));
            v.refresh_scene(false, cx);
            let vp = v.viewport.read(cx);
            let scene = vp.scene();
            assert!(scene.hover_outline, "the hover outline pass");
            assert!(scene.states.iter().any(|s| s & (state::HOVER | state::OUTLINE) == state::HOVER | state::OUTLINE), "its faces outlined");
            assert!(scene.states.iter().all(|s| s & state::ACCENT == 0), "no tint");
        })
    })
    .unwrap();
}

/// A started triad drag of `handle` on the selected instance's triad, `value` along / about it.
fn triad_drag(v: &AssemblyView, handle: ManipHandle, value: f64, cx: &gpui_kit::App) -> super::DragState {
    let f = v.manipulator(cx).expect("a triad");
    let k = match handle {
        ManipHandle::Axis(k) => k,
        ManipHandle::Ring(k) => ManipHandle::ring_axis(k),
        ManipHandle::Plane(k) => k,
        ManipHandle::Center => 2,
    };
    let top = v.selected[0];
    super::DragState {
        top,
        press: glam::DVec2::ZERO,
        pressed_at: std::time::Instant::now(),
        started: true,
        local: glam::DVec3::ZERO,
        plane_point: f.origin,
        plane_normal: [f.x(), f.y(), f.z()][k],
        pending: None,
        busy: true,
        handle: Some(handle),
        ids: vec![top],
        start: Default::default(),
        ring_v0: [f.x(), f.y(), f.z()][(k + 1) % 3],
        value,
        base: 0.0,
        grab0: f.origin,
        offset: glam::DVec3::ZERO,
        triad_preview: None,
        ball_snap: None,
        ball_at: None,
        explode: false,
        nested: None,
        solved: None,
        origin: Default::default(),
        landed: true,
        released: false,
        no_box: false,
        moved: false,
    }
}

/// Live manip-feel-1118 (m9): an arrow / ring drag snaps (0.1 mm steps here; 5° near a multiple) but not with Shift
/// held (3.827 mm, 28.352 deg).
#[test]
fn shift_frees_a_triad_drag_from_its_snap() {
    assert!((super::triad_arrow_value(0.003827, Some(1e-4), false) - 0.0038).abs() < 1e-12);
    assert_eq!(super::triad_arrow_value(0.003827, Some(1e-4), true), 0.003827);
    let a = 28.352f64.to_radians();
    assert!((super::triad_ring_value(a, 100.0, false) - 30f64.to_radians()).abs() < 1e-12, "within 2° of 30: snapped");
    assert_eq!(super::triad_ring_value(a, 100.0, true), a);
    let free = 22.82f64.to_radians();
    assert_eq!(super::triad_ring_value(free, 100.0, false), free, "between multiples: free");
}

/// Live manip-feel-1118 (m9-grid): during an arrow drag the other handles fade and a line runs from a tick at the
/// arrow's start to where it is; a ring drag draws an arc from a tick through its angle. Esc mid-drag removes the
/// value box, the drag going on (the release keeps the move, with no box).
#[gpui::test]
fn a_triad_drag_fades_the_other_handles_draws_its_dimension_and_esc_drops_the_box(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "triad-drag");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.edit("Rename", cx, |a| a.instances[1].name = "Part 9".into());
            v.selected = vec![instance(v, "Part 1 <1>", cx)];
            // Undo greys out with an arrow's drag, not with the ball's (live hm1224-asm-triaddrag s24, s120).
            for (handle, undo) in [(ManipHandle::Center, true), (ManipHandle::Axis(0), false)] {
                v.drag = Some(triad_drag(v, handle, 0.004, cx));
                assert_eq!(v.history_state(cx).0, undo, "{handle:?}");
            }
            let mut h = Highlights { manipulator: v.manipulator(cx).map(|f| (f, v.manip_size(cx), Some(ManipHandle::Axis(0)))), ..Default::default() };
            v.triad_drag_marks(&mut h, cx);
            assert!(h.manip_dragging, "the other handles fade");
            let Some(crate::assembly_scene::DragDim::Line { start, end, tick }) = h.drag_dim else { panic!("a line: {:?}", h.drag_dim) };
            assert!(((end - start).length() - 0.004).abs() < 1e-9 && tick.length() > 0.0 && tick.dot(end - start).abs() < 1e-12);
            v.drag = Some(triad_drag(v, ManipHandle::Ring(0), 0.5, cx));
            let mut h = Highlights { manipulator: h.manipulator, ..Default::default() };
            v.triad_drag_marks(&mut h, cx);
            assert!(matches!(h.drag_dim, Some(crate::assembly_scene::DragDim::Arc { sweep, .. }) if (sweep - 0.5).abs() < 1e-12), "an arc: {:?}", h.drag_dim);
        })
    })
    .unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.on_cancel(&crate::actions::Cancel, w, cx))).unwrap();
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            assert!(v.drag.as_ref().is_some_and(|d| d.no_box), "the drag goes on, its box gone");
            assert!(v.render_manip_value(cx).is_none(), "no value box");
        })
    })
    .unwrap();
}

/// Live manip-feel-1118 (behaviours "manipulator drags, the gaps"): an arrow or ring drag shows a value box; the triad's
/// plane square drags with none.
#[gpui::test]
fn a_triad_plane_square_drags_with_no_value_box(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "triad-plane");
    for (handle, boxed) in [(ManipHandle::Axis(0), true), (ManipHandle::Ring(0), true), (ManipHandle::Plane(2), false)] {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.manip_value = None;
                v.selected = vec![instance(v, "Part 1 <1>", cx)];
                let d = triad_drag(v, handle, 0.004, cx);
                v.open_manip_value(&d, w, cx);
                assert_eq!(v.manip_value.is_some(), boxed, "{handle:?}: a value box {boxed}");
            })
        })
        .unwrap();
    }
}

/// Live (behaviours "mate limits per type … Keys in the open connector dialog", 11-18): in an open Mate connector
/// dialog `a` flips its Z axis and `q` turns X / Y 90° about Z (four turns come back round).
/// Live asm-mate-connector-between-faces-ok s5: Between entities with the origin entity picked and the second still
/// empty turns the title red ("… Failed to resolve mate connector coordinate system."), no field flagged; the second
/// pick clears it.
#[gpui::test]
fn a_between_entities_connector_without_its_second_entity_has_a_red_title(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mc-between-empty");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.mc_at_instance_origin(pin, w, cx);
            v.mc.as_mut().unwrap().between = true;
        })
    })
    .unwrap();
    draw(cx, window);
    let dialog = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["dialog"].clone());
    let d = dialog(cx);
    assert_eq!(d["titleState"], json!("error"), "{d}");
    assert!(d["fields"].as_array().unwrap().iter().all(|f| f["state"] == "ok"), "no field flagged: {d}");
    assert_eq!(cx.update(|cx| view.read(cx).mc.as_ref().unwrap().pending_error()), Some("Failed to resolve mate connector coordinate system."));
    let rows = cx.update(|cx| view.read(cx).ui_state(cx)["features"]["rows"].clone());
    let row = rows.as_array().unwrap().iter().find(|r| r["name"] == "Mate connector 1").cloned();
    assert_eq!(row.map(|r| r["state"].clone()), Some(json!("error")), "its row red too: {rows}");
    cx.update(|cx| {
        view.update(cx, |v, _| {
            let m = v.mc.as_mut().unwrap();
            m.extra[0] = m.on.clone();
        })
    });
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).mc.as_ref().unwrap().pending_error()), None);
}

#[gpui::test]
fn a_and_q_flip_and_turn_an_open_mate_connector(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mc-keys");
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.mc_at_instance_origin(pin, w, cx);
        })
    })
    .unwrap();
    let key = |cx: &mut TestAppContext, k: &str| {
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_keystroke(gpui_kit::Keystroke::parse(k).unwrap(), cx);
            w.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mc.as_ref().map(|m| (m.flip, m.reorient)));
    let (flip, turns) = state(cx).expect("the Mate connector dialog open");
    key(cx, "a");
    assert_eq!(state(cx), Some((!flip, turns)), "a flips Z");
    key(cx, "q");
    assert_eq!(state(cx), Some((!flip, (turns + 1) % 4)), "q turns 90° about Z");
    for _ in 0..3 {
        key(cx, "q");
    }
    assert_eq!(state(cx), Some((!flip, turns)), "four turns: back round");
}

/// Live2 fields.json contextMenus.mixedSelection: instances, the Origin and a mate selected give a reduced menu
/// (Hide… Isolate… … Clear selection); no Suppress, Fix, Copy, Export… or Delete.
#[gpui::test]
fn instances_with_a_mate_selected_have_lives_reduced_menu(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "mixed-menu");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.edit("Insert : mate", cx, |asm| {
                asm.mates.push(noshape_model::assembly::Mate::new(noshape_model::assembly::MateId(901), "Fastened 1".into(), MateType::Fastened, a, b));
            });
            let (p1, p2) = (instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx));
            v.selected = vec![p1, p2];
            v.selected_mate = Some(noshape_model::assembly::MateId(901));
            let got: Vec<String> = labels(&v.instance_menu(p1, false, cx)).into_iter().filter(|l| l != "—").collect();
            let live = [
                "Hide", "Hide other instances", "Hide all instances", "Isolate…", "Make transparent…", "Use best available tessellation", "Check interference…",
                "Show mates", "Hide mates", "Replace instances…", "Move to new subassembly", "Change to version…", "Zoom to selection",
                "Create empty subassembly", "Clear selection",
            ];
            assert_eq!(got, live);
        })
    })
    .unwrap();
}

/// An instance row's menu is shorter beside an open dialog: what would change the assembly's structure is gone beside a
/// new mate, Insert and the other dialogs, and more beside a mate opened again (live hm0101-asm-mateemenu t1,
/// -hidebeside2 t1, -patmenu t1). Closed, it is whole again.
#[gpui::test]
fn an_instances_menu_is_shorter_beside_a_dialog(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "menu-beside-dialog");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.edit("Insert : mate", cx, |asm| {
                asm.mates.push(noshape_model::assembly::Mate::new(noshape_model::assembly::MateId(901), "Fastened 1".into(), MateType::Fastened, a, b));
            });
        })
    })
    .unwrap();
    let rows = |cx: &mut TestAppContext| -> Vec<String> {
        cx.update(|cx| {
            let v = view.read(cx);
            labels(&v.instance_menu(instance(v, "Part 2 <1>", cx), false, cx)).into_iter().filter(|l| l != "—").map(|l| if l.starts_with("Switch to ") { "Switch to".into() } else { l }).collect()
        })
    };
    let whole = rows(cx);
    for gone in ["Suppress", "Replace instances…", "Copy Part 2 <1>", "Move to new subassembly", "Create empty subassembly", "Delete"] {
        assert!(whole.iter().any(|l| l == gone), "no dialog: {gone} in {whole:?}");
    }
    let beside_new = [
        "Properties…", "Instance properties…", "Hide", "Hide other instances", "Hide all instances", "Show center of mass", "Isolate…", "Make transparent…", "Fix",
        "Use best available tessellation", "Show mates", "Hide mates", "Add mate connector to instance origin…", "Switch to", "Export…", "Zoom to selection",
        "Create Drawing of Part 2…",
    ];
    let beside_old = [
        "Hide", "Hide other instances and mate connectors", "Hide all instances and mate connectors", "Isolate…", "Make transparent…", "Section view…", "Use best available tessellation", "Show mates", "Hide mates",
        "Add mate connector to instance origin…", "Zoom to selection",
    ];
    type Act = fn(&mut AssemblyView, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>);
    let beside_pattern: Vec<&str> = beside_new.iter().copied().filter(|l| *l != "Add mate connector to instance origin…").collect();
    let cases: [(&str, Act, Act, &[&str]); 10] = [
        ("Gear", |v, w, cx| v.open_relation(noshape_model::assembly::RelationType::Gear, None, w, cx), |v, w, cx| v.on_cancel(&crate::actions::Cancel, w, cx), &beside_new),
        ("Group", |v, _, cx| v.open_group(None, vec![], vec![], cx), |v, _, cx| v.close_group(cx), &beside_new),
        ("Mate connector", |v, w, cx| v.open_mc(None, w, cx), |v, w, cx| v.close_mc(w, cx), &beside_new),
        ("Linear pattern", |v, w, cx| v.open_pattern(crate::assembly_view::PatternDialogKind::Linear, w, cx), |v, w, cx| v.on_cancel(&crate::actions::Cancel, w, cx), &beside_pattern),
        ("Circular pattern", |v, w, cx| v.open_pattern(crate::assembly_view::PatternDialogKind::Circular, w, cx), |v, w, cx| v.on_cancel(&crate::actions::Cancel, w, cx), &beside_pattern),
        ("Mirror", |v, w, cx| v.open_pattern(crate::assembly_view::PatternDialogKind::Mirror, w, cx), |v, w, cx| v.on_cancel(&crate::actions::Cancel, w, cx), &beside_pattern),
        ("Replicate", |v, w, cx| v.open_pattern(crate::assembly_view::PatternDialogKind::Replicate, w, cx), |v, w, cx| v.on_cancel(&crate::actions::Cancel, w, cx), &beside_pattern),
        ("a new mate", |v, w, cx| v.start_mate(MateType::Fastened, w, cx), |v, w, cx| v.close_mate(w, cx), &beside_new),
        ("Insert", |v, w, cx| v.toggle_insert(w, cx), |v, w, cx| v.cancel_insert(w, cx), &beside_new),
        ("a mate opened again", |v, w, cx| v.edit_mate(noshape_model::assembly::MateId(901), w, cx), |v, w, cx| v.close_mate(w, cx), &beside_old),
    ];
    for (name, open, close, want) in cases {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| open(v, w, cx))).unwrap();
        cx.run_until_parked();
        assert_eq!(rows(cx), want, "{name}");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| close(v, w, cx))).unwrap();
        cx.run_until_parked();
        assert_eq!(rows(cx), whole, "{name}: closed");
    }
}

/// Once a new mate has a connector the menu is that of a mate opened again, for every instance; "Show mates" and "Hide
/// mates" are in it only for an instance picked for the mate (live hm0101-asm-matepicked).
#[gpui::test]
fn an_instances_menu_is_shorter_beside_a_new_mate_with_a_pick(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "menu-beside-pick");
    let rows = |part: &str, cx: &mut TestAppContext| -> Vec<String> {
        cx.update(|cx| {
            let v = view.read(cx);
            labels(&v.instance_menu(instance(v, part, cx), false, cx)).into_iter().filter(|l| l != "—").collect()
        })
    };
    let others = [
        "Hide", "Hide other instances and mate connectors", "Hide all instances and mate connectors", "Isolate…", "Make transparent…", "Section view…", "Use best available tessellation",
        "Add mate connector to instance origin…", "Zoom to selection",
    ];
    let mut picked = others.to_vec();
    picked.splice(7..7, ["Show mates", "Hide mates"]);
    let (one, two) = ("Part 1 <1>", "Part 2 <1>");
    for (picks, of_one, of_two) in [(vec![two], &others[..], &picked[..]), (vec![one], &picked[..], &others[..]), (vec![two, one], &picked[..], &picked[..])] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(MateType::Fastened, w, cx))).unwrap();
        cx.run_until_parked();
        assert!(rows(one, cx).iter().any(|l| l == "Properties…"), "nothing picked: the long menu");
        for p in &picks {
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let c = face_connector(v, p, *p == one, cx);
                    v.deliver_connector(c, w, cx);
                })
            })
            .unwrap();
            cx.run_until_parked();
        }
        assert_eq!(rows(one, cx), of_one, "{picks:?} picked: {one}");
        assert_eq!(rows(two, cx), of_two, "{picks:?} picked: {two}");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_mate(w, cx))).unwrap();
        cx.run_until_parked();
    }
}

/// "Show mates" and "Hide mates" of an instance picked for a new mate act on that mate too, which is hidden until then:
/// each is a step of the dialog, also when it changes nothing. Shown, the mates have their glyphs while the dialog waits
/// for a pick, the new one's at its only connector. ✗ drops it all, ✓ keeps it (live hm0101-asm-matesmenu t1).
#[gpui::test]
fn show_mates_and_hide_mates_act_on_the_mate_being_made(cx: &mut TestAppContext) {
    use noshape_model::assembly::{Mate, MateId};
    let (window, view) = pattern_assembly(cx, "mates-beside-new");
    let on = |cx: &mut TestAppContext, f: &mut dyn FnMut(&mut AssemblyView, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| f(v, w, cx))).unwrap();
        cx.run_until_parked();
    };
    let stored = MateId(901);
    on(cx, &mut |v, _, cx| {
        let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
        v.edit("Insert : mate", cx, |asm| asm.mates.push(Mate { hidden: true, ..Mate::new(stored, "Fastened 1".into(), MateType::Fastened, a, b) }));
    });
    super::feel_tests::wait_until(cx, window, &view, |v, _| v.result.mates.iter().any(|m| m.id == stored));
    // (The stored mate hidden, the new one hidden; the toolbar's Undo and Redo; how many connectors are picked.)
    let now = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let d = v.new_mate(cx).expect("the dialog of a new mate");
            let hidden = v.assembly(cx).unwrap().mate(stored).unwrap().hidden;
            ([hidden, d.hidden], v.history_state(cx), d.slots().iter().flatten().count())
        })
    };
    let glyphs = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.overlay_mates.clone());
    let choose = |cx: &mut TestAppContext, label: &str| {
        on(cx, &mut |v, w, cx| {
            let menu = v.instance_menu(instance(v, "Part 2 <1>", cx), false, cx);
            let act = menu.iter().find_map(|e| match e {
                super::behaviors::MenuEntry::Item { label: l, act, .. } if l == label => Some(act.clone()),
                _ => None,
            });
            act.unwrap_or_else(|| panic!("no {label} in {:?}", labels(&menu)))(v, w, cx)
        })
    };
    let pick = |cx: &mut TestAppContext, part: &str, top: bool| {
        on(cx, &mut |v, w, cx| {
            let c = face_connector(v, part, top, cx);
            v.deliver_connector(c, w, cx);
        })
    };
    let undo = |cx: &mut TestAppContext, redo: bool| on(cx, &mut |v, w, cx| assert!(v.mate_undo(redo, w, cx)));
    let steps = cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());

    on(cx, &mut |v, w, cx| v.start_mate(MateType::Fastened, w, cx));
    pick(cx, "Part 2 <1>", false);
    let new = cx.update(|cx| view.read(cx).new_mate(cx).unwrap().id);
    assert_eq!(now(cx), ([true, true], (true, false), 1), "a new mate is hidden");
    assert_eq!(glyphs(cx), [], "and has no glyph with one connector");

    choose(cx, "Show mates");
    assert_eq!(now(cx), ([false, false], (true, false), 1), "both shown");
    assert_eq!(glyphs(cx), [stored, new], "both drawn while the dialog waits for a pick");
    choose(cx, "Hide mates");
    assert_eq!((now(cx).0, glyphs(cx)), ([true, true], vec![]), "both hidden");
    undo(cx, false);
    assert_eq!(now(cx), ([false, false], (true, true), 1), "the first Undo shows them again");
    undo(cx, true);
    choose(cx, "Hide mates");
    undo(cx, false);
    assert_eq!(now(cx), ([true, true], (true, true), 1), "a Hide that changed nothing was a step");
    undo(cx, false);
    assert_eq!(now(cx).0, [false, false], "then the Hide before it");
    undo(cx, false);
    assert_eq!(now(cx), ([true, true], (true, true), 1), "then Show; the pick stays");

    choose(cx, "Show mates");
    on(cx, &mut |v, w, cx| v.close_mate(w, cx));
    let after = cx.update(|cx| {
        let v = view.read(cx);
        (v.assembly(cx).unwrap().mates.iter().map(|m| m.hidden).collect::<Vec<_>>(), v.doc.read(cx).session.undo_len())
    });
    assert_eq!(after, (vec![true], steps), "✗: as before the dialog");

    for (shown, expect) in [(true, vec![false, false]), (false, vec![true, true])] {
        on(cx, &mut |v, w, cx| v.start_mate(MateType::Fastened, w, cx));
        pick(cx, "Part 2 <1>", false);
        pick(cx, "Part 1 <1>", true);
        if shown {
            choose(cx, "Show mates");
        }
        on(cx, &mut |v, w, cx| v.accept_mate(w, cx));
        let hidden = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates.iter().map(|m| m.hidden).collect::<Vec<_>>());
        assert_eq!(hidden, expect, "✓ with the mates shown: {shown}");
        cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
        cx.run_until_parked();
    }
}

/// The shortened menus keep their Hide rows in every language ("Andere „Instanzen“ ausblenden").
#[gpui::test]
fn a_shortened_instance_menu_keeps_its_hide_rows_in_german(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_alone(module_path!(), "a_shortened_instance_menu_keeps_its_hide_rows_in_german", None) {
        return;
    }
    let (window, view) = pattern_assembly(cx, "menu-german");
    crate::i18n::set_current("de");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(MateType::Fastened, w, cx))).unwrap();
    let menu = cx.update(|cx| {
        let v = view.read(cx);
        labels(&v.instance_menu(instance(v, "Part 2 <1>", cx), false, cx))
    });
    for l in ["Andere „Instanzen“ ausblenden", "Alle „Instanzen“ ausblenden"] {
        assert!(menu.iter().any(|m| m == l), "{l} in {menu:?}");
    }
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.close_mate(w, cx);
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            let id = noshape_model::assembly::MateId(901);
            v.edit("Insert : mate", cx, |asm| asm.mates.push(noshape_model::assembly::Mate::new(id, "Fastened 1".into(), MateType::Fastened, a, b)));
            v.edit_mate(id, w, cx);
        })
    })
    .unwrap();
    let menu = cx.update(|cx| {
        let v = view.read(cx);
        labels(&v.instance_menu(instance(v, "Part 2 <1>", cx), false, cx))
    });
    for l in ["Andere „Instanzen und Verknüpfungsverbindungen“ ausblenden", "Alle „Instanzen und Verknüpfungsverbindungen“ ausblenden"] {
        assert!(menu.iter().any(|m| m == l), "a mate opened again: {l} in {menu:?}");
    }
}

/// What is hidden beside an open mate dialog is the dialog's: its Undo and Redo take it back and do it again, ✗ restores
/// it, ✓ stores it in the mate's one step, and the document's history has nothing of it meanwhile (live
/// hm0101-asm-hideothers t1, -hideothers2 t1).
#[gpui::test]
fn what_is_hidden_beside_a_mate_dialog_belongs_to_it(cx: &mut TestAppContext) {
    use noshape_model::assembly::{AsmMateConnector, Mate, MateId};
    let (window, view) = pattern_assembly(cx, "hidden-beside-mate");
    let on = |cx: &mut TestAppContext, f: &mut dyn FnMut(&mut AssemblyView, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| f(v, w, cx))).unwrap();
        cx.run_until_parked();
    };
    on(cx, &mut |v, _, cx| {
        let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
        v.edit("Insert : mate connector", cx, |asm| asm.connectors.push(AsmMateConnector::new(MateId(900), "Mate connector 1".into(), a.clone())));
        v.edit("Insert : mate", cx, |asm| asm.mates.push(Mate::new(MateId(901), "Fastened 1".into(), MateType::Fastened, a, b)));
    });
    // (Part 1, Part 2 and the connector hidden; the document's Undo steps; Undo and Redo as the toolbar has them.)
    let now = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let a = v.assembly(cx).unwrap();
            let hidden = |name: &str| a.instances.iter().find(|i| i.name == name).unwrap().hidden;
            ([hidden("Part 1 <1>"), hidden("Part 2 <1>"), a.connectors[0].hidden], v.doc.read(cx).session.undo_len(), v.history_state(cx))
        })
    };
    let choose = |cx: &mut TestAppContext, label: &str| {
        on(cx, &mut |v, w, cx| {
            let menu = v.instance_menu(instance(v, "Part 2 <1>", cx), false, cx);
            let act = menu.iter().find_map(|e| match e {
                super::behaviors::MenuEntry::Item { label: l, act, .. } if l == label => Some(act.clone()),
                _ => None,
            });
            act.unwrap_or_else(|| panic!("no {label} in {:?}", labels(&menu)))(v, w, cx)
        })
    };
    let steps = now(cx).1;
    let (none, others, part) = ([false; 3], [true, false, true], [false, true, false]);

    on(cx, &mut |v, w, cx| v.edit_mate(MateId(901), w, cx));
    assert_eq!(now(cx), (none, steps, (false, false)), "opened again");
    choose(cx, "Hide other instances and mate connectors");
    assert_eq!(now(cx), (others, steps, (true, false)), "a step of the dialog");
    on(cx, &mut |v, w, cx| assert!(v.mate_undo(false, w, cx)));
    assert_eq!(now(cx), (none, steps, (false, true)), "undone in the dialog");
    on(cx, &mut |v, w, cx| assert!(v.mate_undo(true, w, cx)));
    assert_eq!(now(cx), (others, steps, (true, false)), "redone");
    on(cx, &mut |v, w, cx| v.close_mate(w, cx));
    assert_eq!((now(cx).0, now(cx).1), (none, steps), "✗ shows them again");

    on(cx, &mut |v, w, cx| v.edit_mate(MateId(901), w, cx));
    choose(cx, "Hide all instances and mate connectors");
    assert_eq!(now(cx), ([true; 3], steps, (true, false)), "all of them");
    on(cx, &mut |v, w, cx| v.accept_mate(w, cx));
    assert_eq!((now(cx).0, now(cx).1), ([true; 3], steps + 1), "✓: one step");
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    cx.run_until_parked();
    assert_eq!((now(cx).0, now(cx).1), (none, steps), "one Undo shows them again");
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.redo(cx)));
    cx.run_until_parked();
    assert_eq!(now(cx).0, [true; 3], "and Redo hides them");
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    cx.run_until_parked();

    on(cx, &mut |v, w, cx| v.start_mate(MateType::Fastened, w, cx));
    choose(cx, "Hide");
    assert_eq!(now(cx), (part, steps, (true, false)), "beside a new mate");
    on(cx, &mut |v, w, cx| v.close_mate(w, cx));
    assert_eq!((now(cx).0, now(cx).1), (none, steps), "a new mate's ✗ shows it again");
    choose(cx, "Hide");
    assert_eq!((now(cx).0, now(cx).1), (part, steps + 1), "no dialog: a step of the document");
}

/// Beside Insert, a pattern, a mate connector, a gear relation and a Group as beside a mate: what is hidden is undone in the dialog, and its ✗ shows it
/// again and leaves no step; the relation's ✓ stays off. ✓ stores it in the dialog's one step (live
/// hm0101-asm-hidebeside t1, -hidebeside2 t1).
#[gpui::test]
fn what_is_hidden_beside_insert_a_relation_or_a_group_belongs_to_it(cx: &mut TestAppContext) {
    use noshape_model::assembly::RelationType;
    type Act = fn(&mut AssemblyView, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>);
    let (window, view) = pattern_assembly(cx, "hidden-beside-others");
    let on = |cx: &mut TestAppContext, f: &mut dyn FnMut(&mut AssemblyView, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| f(v, w, cx))).unwrap();
        cx.run_until_parked();
    };
    let now = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let a = v.assembly(cx).unwrap();
            let hidden = a.instances.iter().find(|i| i.name == "Part 2 <1>").unwrap().hidden;
            (hidden, a.instances.len(), v.doc.read(cx).session.undo_len())
        })
    };
    let hide = |cx: &mut TestAppContext| {
        on(cx, &mut |v, _, cx| {
            let id = instance(v, "Part 2 <1>", cx);
            v.change_visibility("Hide", false, cx, |a| noshape_ops::assembly::set_hidden(a, &[id], true));
        })
    };
    let history = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).history_state(cx));
    let (_, parts, steps) = now(cx);

    let dialogs: [(&str, Act, Act, Act); 5] = [
        ("Linear pattern", |v, w, cx| v.open_pattern(crate::assembly_view::PatternDialogKind::Linear, w, cx), |v, w, cx| v.on_cancel(&crate::actions::Cancel, w, cx), |v, w, cx| {
            assert!(v.pattern_undo(false, w, cx))
        }),
        ("Mate connector", |v, w, cx| v.open_mc(None, w, cx), |v, w, cx| v.close_mc(w, cx), |v, w, cx| assert!(v.mc_undo(false, w, cx))),
        ("Insert", |v, w, cx| v.toggle_insert(w, cx), |v, w, cx| v.cancel_insert(w, cx), |v, _, cx| v.doc.clone().update(cx, |d, cx| d.undo(cx))),
        ("Gear", |v, w, cx| v.open_relation(RelationType::Gear, None, w, cx), |v, w, cx| v.on_cancel(&crate::actions::Cancel, w, cx), |v, w, cx| {
            assert!(v.relation_undo(false, w, cx))
        }),
        ("Group", |v, _, cx| v.open_group(None, vec![], vec![], cx), |v, _, cx| v.close_group(cx), |v, _, cx| assert!(v.group_undo(false, cx))),
    ];
    for (name, open, cancel, undo) in dialogs {
        on(cx, &mut |v, w, cx| open(v, w, cx));
        assert_eq!(history(cx), (false, false), "{name} opened");
        hide(cx);
        assert_eq!((now(cx).0, now(cx).2, history(cx)), (true, steps, (true, false)), "{name}: a step of the dialog");
        assert!(cx.update(|cx| view.read(cx).relation.as_ref().is_none_or(|r| !r.changed())), "{name}: ✓ stays off");
        on(cx, &mut |v, w, cx| cancel(v, w, cx));
        assert_eq!(now(cx), (false, parts, steps), "{name}: ✗ shows it again");
        assert!(!history(cx).1, "{name}: no Redo");

        on(cx, &mut |v, w, cx| open(v, w, cx));
        hide(cx);
        on(cx, &mut |v, w, cx| undo(v, w, cx));
        assert_eq!((now(cx).0, history(cx)), (false, (false, true)), "{name}: undone in the dialog");
        on(cx, &mut |v, w, cx| cancel(v, w, cx));
        assert_eq!(now(cx), (false, parts, steps), "{name}: closed after it");
        assert!(!history(cx).1, "{name}: what was undone in it isn't redone after ✗");
    }

    on(cx, &mut |v, w, cx| {
        v.toggle_insert(w, cx);
        let studio = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
        v.insert_part(studio, None, cx).unwrap();
    });
    hide(cx);
    assert!(now(cx).0 && now(cx).1 > parts, "inserted, and one hidden");
    on(cx, &mut |v, w, cx| v.cancel_insert(w, cx));
    assert_eq!(now(cx), (false, parts, steps), "✗ takes back both");

    on(cx, &mut |v, _, cx| {
        let ids = vec![instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx)];
        v.open_group(None, ids, vec![], cx);
    });
    hide(cx);
    on(cx, &mut |v, _, cx| v.accept_group(cx));
    assert_eq!(now(cx), (true, parts, steps + 1), "✓: one step");
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    cx.run_until_parked();
    assert!(!now(cx).0 && cx.update(|cx| view.read(cx).assembly(cx).unwrap().groups.is_empty()), "one Undo takes both back");

    let shown_beside = |cx: &mut TestAppContext, name: &str| {
        assert_eq!(now(cx), (true, parts, steps + 1), "{name}, ✓: one step");
        cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
        cx.run_until_parked();
        assert_eq!(now(cx), (false, parts, steps), "{name}: one Undo shows it again");
    };
    on(cx, &mut |v, w, cx| {
        let pattern = v.assembly(cx).unwrap().patterns[0].clone();
        v.open_pattern_edit(pattern, w, cx);
    });
    hide(cx);
    on(cx, &mut |v, _, cx| v.accept_pattern(cx));
    assert!(cx.update(|cx| view.read(cx).pattern.is_none()), "the pattern's ✓ closes it");
    shown_beside(cx, "Linear pattern");

    on(cx, &mut |v, w, cx| {
        let origin = face_connector(v, "Part 1 <1>", true, cx);
        v.open_mc(None, w, cx);
        v.mc.as_mut().unwrap().on = Some(origin);
    });
    hide(cx);
    on(cx, &mut |v, w, cx| v.accept_mc(w, cx));
    let connectors = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().connectors.len());
    assert_eq!(connectors(cx), 1, "the connector made");
    shown_beside(cx, "Mate connector");
    assert_eq!(connectors(cx), 0, "with its connector");

    on(cx, &mut |v, w, cx| v.open_mc(None, w, cx));
    hide(cx);
    on(cx, &mut |v, w, cx| v.open_mc(None, w, cx));
    assert_eq!(now(cx), (false, parts, steps), "another Mate connector opened over it: shown again, no step");
}

/// The Insert dialog's ✓ does nothing while only something is hidden beside it. After an insertion the part put in is
/// selected too, so a row's menu is that of several instances and Hide hides both; the first Undo shows them again, the
/// second takes the part back, and Redo goes the same way (live hm0101-asm-hidebeside2 s50-s88). After ✓ one Undo takes
/// back both (live hm0101-asm-hidebeside3 s42-s47).
#[gpui::test]
fn a_hide_after_an_insertion_is_undone_before_it(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "hide-after-insert");
    let on = |cx: &mut TestAppContext, f: &mut dyn FnMut(&mut AssemblyView, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| f(v, w, cx))).unwrap();
        cx.run_until_parked();
    };
    let choose = |cx: &mut TestAppContext, want: &str| {
        on(cx, &mut |v, w, cx| {
            let menu = v.instance_menu(instance(v, "Part 2 <1>", cx), false, cx);
            let act = menu.into_iter().find_map(|e| match e {
                super::MenuEntry::Item { label, act, .. } if label == want => Some(act),
                _ => None,
            });
            act.unwrap()(v, w, cx)
        })
    };
    let now = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let a = v.assembly(cx).unwrap();
            (a.instances.iter().filter(|i| i.hidden).count(), a.instances.len(), v.history_state(cx))
        })
    };
    // What the dialog lets through reaches the document, as in the app's window.
    cx.update(|cx| {
        let doc = view.read(cx).doc.clone();
        let (undone, redone) = (doc.clone(), doc);
        cx.on_action(move |_: &crate::actions::Undo, cx| { undone.update(cx, |d, cx| d.undo(cx)); });
        cx.on_action(move |_: &crate::actions::Redo, cx| { redone.update(cx, |d, cx| d.redo(cx)); });
    });
    let step = |cx: &mut TestAppContext, redo: bool| {
        draw(cx, window);
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_action(if redo { Box::new(crate::actions::Redo) } else { Box::new(crate::actions::Undo) }, cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    let (_, parts, _) = now(cx);
    let steps = cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());

    on(cx, &mut |v, w, cx| v.toggle_insert(w, cx));
    choose(cx, "Hide");
    on(cx, &mut |v, w, cx| v.accept_insert(w, cx));
    assert!(cx.update(|cx| view.read(cx).insert_open), "nothing inserted: ✓ does nothing");
    assert_eq!(now(cx), (1, parts, (true, false)));
    step(cx, false);
    assert_eq!(now(cx), (0, parts, (false, true)), "one Undo shows it again");
    on(cx, &mut |v, w, cx| v.cancel_insert(w, cx));

    let put_in = |cx: &mut TestAppContext| {
        on(cx, &mut |v, w, cx| {
            v.toggle_insert(w, cx);
            let studio = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
            let id = v.insert_part(studio, None, cx).unwrap();
            v.start_placing(vec![id], cx);
            v.drop_placing(cx);
            v.selected = vec![id];
        })
    };
    put_in(cx);
    let put = now(cx).1;
    assert!(put > parts);
    let rows = cx.update(|cx| {
        let v = view.read(cx);
        labels(&v.instance_menu(instance(v, "Part 2 <1>", cx), false, cx)).into_iter().filter(|l| l != "—").collect::<Vec<_>>()
    });
    assert_eq!(
        rows,
        [
            "Hide", "Hide other instances", "Hide all instances", "Show center of mass", "Isolate…", "Make transparent…", "Fix", "Use best available tessellation",
            "Export…", "Zoom to selection",
        ]
    );
    choose(cx, "Hide");
    assert_eq!(now(cx), (2, put, (true, false)), "both are hidden");
    step(cx, false);
    assert_eq!(now(cx), (0, put, (true, true)), "the first Undo shows both, the part stays");
    step(cx, true);
    assert_eq!(now(cx), (2, put, (true, false)), "Redo hides them");
    step(cx, false);
    step(cx, false);
    assert_eq!(now(cx), (0, parts, (false, true)), "the second Undo takes the part back");
    on(cx, &mut |v, w, cx| v.cancel_insert(w, cx));
    assert_eq!((now(cx).0, now(cx).1), (0, parts));
    let undo_len = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    assert_eq!(undo_len(cx), steps, "✗ leaves nothing");

    put_in(cx);
    choose(cx, "Hide");
    on(cx, &mut |v, w, cx| v.accept_insert(w, cx));
    assert!(cx.update(|cx| !view.read(cx).insert_open), "✓ closes it");
    assert_eq!((now(cx).0, now(cx).1, undo_len(cx)), (2, put, steps + 1), "✓: the part and the hide are one step");
    step(cx, false);
    assert_eq!((now(cx).0, now(cx).1, undo_len(cx)), (0, parts, steps), "one Undo takes back both");
}

/// Live asm-group-hide-instances s14: an instance held only by a Group offers Show mates and Hide mates, as one held
/// by a mate does.
#[gpui::test]
fn a_grouped_instances_menu_shows_and_hides_its_group(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "group-menu");
    let rows = |v: &AssemblyView, cx: &gpui_kit::App| {
        let menu = labels(&v.instance_menu(instance(v, "Part 1 <1>", cx), false, cx));
        menu.iter().position(|l| l == "Show mates").map(|i| menu[i - 1..i + 2].join(", "))
    };
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            assert_eq!(rows(v, cx), None, "no mate, no group");
            let (id, instances) = (noshape_model::assembly::MateId(901), vec![instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx)]);
            v.edit("Insert : group", cx, |asm| {
                asm.groups.push(noshape_model::assembly::Group { id, name: "Group 1".into(), instances, suppressed: false, patterns: Vec::new(), hidden: true });
            });
            assert_eq!(rows(v, cx).as_deref(), Some("Use best available tessellation, Show mates, Hide mates"));
        })
    })
    .unwrap();
}

/// Live workflows-1123 07 s22-s25: Insert ✓ deselects the instance an empty assembly's insert selected; selected again
/// (Select instances with same part and same configuration: the same selection) it shows the triad.
#[gpui::test]
fn insert_ok_deselects_the_first_instance_and_selecting_it_again_shows_the_triad(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "insert-ok-triad");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 1 <1>").unwrap().id;
            v.toggle_insert(w, cx);
            v.ui.inserted_selection = vec![id];
            v.selected = vec![id];
            assert!(v.manipulator(cx).is_none(), "just inserted: no triad");
            v.close_insert(w, cx);
            assert!(v.selected.is_empty() && !v.insert_open, "✓ deselects it");
            v.select_same_configuration(id, true, cx);
            assert_eq!(v.selected, vec![id], "Part 1 alone selected again");
            assert!(v.manipulator(cx).is_some(), "selected again: the triad");
        })
    })
    .unwrap();
    draw(cx, window);
}

/// qa ASM-INSERT-FIRST-FIT-BESIDE-DIALOG (live workflows 06 s19, 07 s25): with the Insert dialog open, zoom to fit
/// frames the whole graphics area (the first insert was fitted right of the dialog, ~160 px off live's).
#[gpui::test]
fn zoom_to_fit_with_the_insert_dialog_open_uses_the_whole_graphics_area(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "insert-fit");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            v.ui.left_open = true;
            assert!(v.insert_open);
            assert_eq!(v.fit_inset(), 0.0, "nothing left out for the Insert dialog");
            v.insert_open = false;
            assert_eq!(v.fit_inset() as f32, f32::from(noshape_ui::beside_form(244.)), "a feature dialog's width and margins left out");
        })
    })
    .unwrap();
}

/// Live hm1227-asm-insert-rows-again4 s23: the first part of an assembly, away from its origin, is framed together with
/// the origin; with the origin hidden, alone.
#[gpui::test]
fn the_view_is_fitted_to_the_parts_and_the_origin(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-fit-origin");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[60, 0], [80, 20]] }] }));
        let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "35 mm", "operationType": "NEW" } }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    }
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let framed = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let vp = view.read(cx).viewport.read(cx);
            let (lo, hi) = vp.fit_bounds.unwrap();
            let (a, b) = vp.fit_box_px().unwrap();
            let off = (a + b) * 0.5 - vp.size() * 0.5;
            (lo.to_array().map(|v| (v * 1e3).round()), hi.to_array().map(|v| (v * 1e3).round()), off.length() < 1.0)
        })
    };
    assert_eq!(framed(cx), ([0.0; 3], [80.0, 20.0, 35.0], true), "the first view");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.ui.origin_hidden = true;
            v.refresh_scene(true, cx);
            v.viewport.update(cx, |vp, cx| vp.zoom_to_fit(false, cx));
        })
    })
    .unwrap();
    assert_eq!(framed(cx), ([60.0, 0.0, 0.0], [80.0, 20.0, 35.0], true), "the origin hidden");
}

/// Live asm-insert-esc-pending: Esc drops the instance on the pointer (Redo offered, the dialog stays); a second Esc
/// closes the dialog and leaves no Redo.
#[gpui::test]
fn closing_the_insert_dialog_after_esc_leaves_no_redo(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "insert-esc");
    let esc = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.on_cancel(&crate::actions::Cancel, w, cx))).unwrap();
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            let studio = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
            let id = v.insert_part(studio, None, cx).unwrap();
            v.start_placing(vec![id], cx);
            assert!(v.placing.is_some(), "on the pointer");
        })
    })
    .unwrap();
    esc(cx);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.insert_open && v.placing.is_none(), "the instance dropped, the dialog open");
        assert!(v.doc.read(cx).can_redo(), "Redo offered");
    });
    esc(cx);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(!v.insert_open, "closed");
        assert!(!v.doc.read(cx).can_redo(), "no Redo left");
    });
    draw(cx, window);
}

/// Live asm26-flow-insert-parts s12-s14: a second Insert opens with Undo and Redo off though the first insert is there
/// to undo; its first pick turns Undo on.
#[gpui::test]
fn a_new_insert_dialog_turns_undo_off_until_its_first_pick(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "insert-undo-off");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 1 <1>", cx);
            v.edit("Fix", cx, |a| {
                if let Some(i) = a.instances.iter_mut().find(|i| i.id == id) {
                    i.fixed = !i.fixed;
                }
            });
            assert_eq!(v.history_state(cx), (true, false), "the edit to undo");
            v.toggle_insert(w, cx);
            assert_eq!(v.history_state(cx), (false, false), "both off in the new dialog");
            let studio = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
            let part = v.insert_part(studio, None, cx).unwrap();
            v.start_placing(vec![part], cx);
            assert_eq!(v.history_state(cx), (true, false), "the pick to undo");
        })
    })
    .unwrap();
    draw(cx, window);
}

/// Live feel/mates.json insert_dialog (behaviours "Insert dialog: Escape and ✓ with inserted instances"): ✓ with one
/// instance dropped and one still on the pointer keeps both; one Ctrl+Z takes the whole session's instances away.
#[gpui::test]
fn insert_ok_keeps_the_dropped_and_the_pending_and_one_undo_takes_both(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "insert-ok-both");
    let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.len());
    let before = count(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            let studio = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
            let first = v.insert_part(studio, None, cx).unwrap();
            v.start_placing(vec![first], cx);
            v.drop_placing(cx);
            let second = v.insert_part(studio, None, cx).unwrap();
            v.start_placing(vec![second], cx);
            assert!(v.placing.is_some(), "the second on the pointer");
            // A face the placing click came down on (live asm418-insert-part1-twice s10-s14).
            let id = instance(v, "Part 2 <1>", cx);
            let face = v.result.occurrences.iter().find(|o| o.top() == id).unwrap().face_refs[0].clone();
            v.ui.entity_sel = vec![(vec![id], face)];
            v.close_insert(w, cx);
            assert!(v.ui.entity_sel.is_empty(), "✓ clears the picked face");
        })
    })
    .unwrap();
    draw(cx, window);
    let added = count(cx) - before;
    assert!(added >= 2, "✓ keeps the dropped and the pending instance: {added} added");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    draw(cx, window);
    assert_eq!(count(cx), before, "one undo takes the whole session's instances away");
}

/// Live2 asm-feel (1): a mate row's flyout heads with the mate's name and state, then shows its parameters read-only:
/// only the type while they are at their defaults, every one with Limits ticked ("No minimum" / "No maximum" for a
/// limit left open).
#[gpui::test]
fn a_mate_rows_flyout_shows_the_type_alone_until_a_parameter_is_set(cx: &mut TestAppContext) {
    use crate::assembly_flyout::FlyRow;
    use noshape_model::assembly::{Limits, Mate, MateId};
    let (_window, view) = pattern_assembly(cx, "mate-flyout");
    cx.update(|cx| {
        let v = view.read(cx);
        let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
        // A Fastened lists its two checkboxes at their defaults (live2 errors-1118 tips).
        let f = Mate::new(MateId(901), "Fastened 1".into(), MateType::Fastened, a.clone(), b.clone());
        assert_eq!(v.mate_flyout(&f).1, vec![FlyRow::Text("Fastened".into()), FlyRow::Check("Offset".into(), false)]);
        let mut m = Mate::new(MateId(900), "Revolute 1".into(), MateType::Revolute, a, b);
        let (head, rows) = v.mate_flyout(&m);
        assert!(head.starts_with("Revolute 1"), "{head}");
        assert_eq!(rows, vec![FlyRow::Text("Revolute".into())], "defaults: the type alone");
        m.limits = vec![("rz".into(), Limits { min: None, max: None })];
        let (_, rows) = v.mate_flyout(&m);
        assert_eq!(rows, vec![FlyRow::Text("Revolute".into()), FlyRow::Check("Offset".into(), false), FlyRow::Check("Limits".into(), true), FlyRow::Text("No minimum".into()), FlyRow::Text("No maximum".into())], "Limits ticked: every parameter");
    });
}

/// live2 asm-feel2 (a): every instance row shows its name as its tooltip, whether it fits or not, a moment after the
/// pointer comes to rest on it (~0.1 s); the next row's replaces it at once.
#[gpui::test]
fn every_instance_row_tooltips_its_name(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "row-tips");
    draw(cx, window);
    for (name, sel) in [("Part 1 <1>", "inst-row Part 1 <1>"), ("Part 2 <1>", "inst-row Part 2 <1>")] {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("{name}'s row"));
        crate::ui_script::clear_tooltip();
        vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(40));
        draw(cx, window);
        // The first only after a pause; the next row's at once in its place (live2 13:05 (1): ~17 ms).
        if name == "Part 1 <1>" {
            assert_eq!(crate::ui_script::shown_tooltip(), None, "{name}: not at once");
        } else {
            assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some(name), "{name}: replaces the last at once");
        }
        cx.executor().advance_clock(std::time::Duration::from_millis(400));
        draw(cx, window);
        assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some(name), "{name}: its name");
    }
    // A hidden one's: "Part 2 <1> (Hidden)" (live Pro asm-hover-hidden-instance-row 11-26).
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 2 <1>", cx);
            let menu = v.instance_menu(id, false, cx);
            let Some(super::behaviors::MenuEntry::Item { act, .. }) = menu.iter().find(|e| matches!(e, super::behaviors::MenuEntry::Item { label, .. } if label == "Hide")) else { panic!("Hide") };
            act.clone()(v, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("inst-row Part 2 <1>").expect("Part 2 <1>'s row");
    // (Off the list and back, as from the menu.)
    vcx.simulate_mouse_move(gpui_kit::Point::new(gpui_kit::px(900.), gpui_kit::px(500.)), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(400));
    draw(cx, window);
    crate::ui_script::clear_tooltip();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(400));
    draw(cx, window);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Part 2 <1> (Hidden)"));
}

/// Live asm-hover-hidden-instance-row: a part hidden through its row's menu shows its tooltip as soon as the pointer is
/// back on the row, also left of the row's middle.
#[gpui::test]
fn a_row_hidden_through_its_menu_shows_its_tip_again(cx: &mut TestAppContext) {
    noshape_ui_test_support::run_in_each_theme(module_path!(), "a_row_hidden_through_its_menu_shows_its_tip_again", crate::theme::set_dark);
    let path = pattern_document(cx, "row-tip-after-menu");
    let (window, _view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds("inst-row Part 2 <1>").expect("Part 2 <1>'s row");
    vcx.simulate_mouse_move(row.center(), None, gpui_kit::Modifiers::default());
    vcx.simulate_mouse_down(row.center(), gpui_kit::MouseButton::Right, gpui_kit::Modifiers::default());
    vcx.simulate_mouse_up(row.center(), gpui_kit::MouseButton::Right, gpui_kit::Modifiers::default());
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let rows = vcx.update(|_, cx| crate::os_menu::open_labels(cx));
    let hide = vcx.debug_bounds("menu:Hide").unwrap_or_else(|| panic!("Hide drawn: {rows:?}")).center();
    vcx.simulate_mouse_move(hide, None, gpui_kit::Modifiers::default());
    vcx.simulate_click(hide, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    draw(cx, window);
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "the menu closed");
    crate::ui_script::clear_tooltip();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds("inst-row Part 2 <1>").expect("Part 2 <1>'s row");
    vcx.simulate_mouse_move(row.center() - gpui_kit::point(px(40.), px(0.)), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    draw(cx, window);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Part 2 <1> (Hidden)"), "Hide at {hide:?}, the row at {row:?}");
}

/// Live asm-export-1150: an assembly's Export is written off the UI thread; the banner that it is done, the bell's
/// "Export completed" and (Options › Store file in a new tab) the file's tab right after the assembly's come then.
#[gpui::test]
fn an_assembly_export_is_written_off_the_ui_thread(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "export-off-thread");
    let s = noshape_ops::export::ExportSettings { format: noshape_ops::export::PartFormat::Step, options: 2, ..Default::default() };
    cx.update(|cx| view.update(cx, |v, cx| v.run_asm_export(s, "l2 exp asm".into(), None, None, cx)));
    let bell = |cx: &gpui_kit::App| cx.try_global::<crate::notifications::Notifications>().map(|n| n.items.iter().map(|i| (i.title.clone(), i.body.clone())).collect::<Vec<_>>()).unwrap_or_default();
    cx.update(|cx| {
        assert_eq!(view.read(cx).message, None, "a quick export says only its result");
        assert!(bell(cx).is_empty(), "written on the UI thread: {:?}", bell(cx));
    });
    draw(cx, window);
    assert_eq!(cx.update(|cx| bell(cx)), vec![("Export completed".to_string(), "l2 exp asm was exported successfully.".to_string())]);
    assert_eq!(cx.update(|cx| view.read(cx).message.clone()), Some((false, "l2 exp asm.step was exported successfully.".to_string())));
    let tabs: Vec<String> = cx.update(|cx| {
        let v = view.read(cx);
        let d = &v.doc.read(cx).session.doc;
        let ordered = d.ordered_tabs();
        let at = ordered.iter().position(|t| t.id == v.tab).expect("the assembly's tab");
        ordered[at..].iter().take(2).map(|t| t.name.clone()).collect()
    });
    assert_eq!(tabs, ["Assembly 1", "l2 exp asm.step"]);
}

/// Live asm-fixed-drag-1118 / icons2 10-23 (b): a press-drag on a fixed instance shows the no-drop cursor and moves
/// nothing; the release brings the default cursor back at once (ours kept ⊘ until a later move onto the part).
#[gpui::test]
fn a_fixed_instances_drag_drops_the_no_drop_cursor_at_the_release(cx: &mut TestAppContext) {
    use crate::cursor::AppCursor;
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let (window, view) = pattern_assembly(cx, "fixed-drag");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Part 1 <1>", cx);
            v.edit("Fix", cx, |a| {
                if let Some(i) = a.instances.iter_mut().find(|i| i.id == id) {
                    i.fixed = true;
                }
            });
        })
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    draw(cx, window);
    let cursor = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).tool_cursor);
    let (at, before) = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let id = instance(v, "Part 1 <1>", cx);
                assert!(v.assembly(cx).unwrap().instance(id).unwrap().fixed, "fixed");
                let (lo, hi) = v.result.instance_bounds(id).unwrap();
                let at = v.viewport.read(cx).project((lo + hi) * 0.5).unwrap();
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                // (A drag starts past 2 px and 50 ms.)
                std::thread::sleep(std::time::Duration::from_millis(60));
                v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: at + glam::DVec2::new(20.0, 0.0) }, w, cx);
                (at, v.result.solved.placement(id))
            })
        })
        .unwrap();
    assert_eq!(cursor(cx), Some(AppCursor::NoDrop), "⊘ while dragging it");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at + glam::DVec2::new(20.0, 0.0), modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    assert_eq!(cursor(cx), None, "the default cursor at the release");
    cx.run_until_parked();
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.result.solved.placement(instance(v, "Part 1 <1>", cx)), before, "nothing moved");
        // Live asm-everyday-1125: no undo step either; the next Ctrl+Z undoes the Fix.
        let d = v.doc.read(cx);
        assert_eq!(d.session.store.history(d.session.branch).unwrap().first().map(|m| m.description.clone()).as_deref(), Some("Assembly 1 :: Fix"));
    });
}

/// Live asm-everyday-1125 (behaviours "Everyday assembly"): each free drag is one undo step (Ctrl+Z takes the last
/// back, Ctrl+Y redoes it); a mate dialog closed with Esc adds none; a Fastened mate is one step, and its Ctrl+Z also
/// puts the moved part back; Fix is one step, and a fixed part's drag moves nothing and adds none.
#[gpui::test]
fn the_undo_steps_of_everyday_assembly_work_as_lives(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let (window, view) = pattern_assembly(cx, "everyday-undo");
    draw(cx, window);
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        draw(cx, window);
    };
    let drag = |cx: &mut TestAppContext| {
        let to = cx
            .update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let (lo, hi) = v.result.instance_bounds(instance(v, "Part 1 <1>", cx)).unwrap();
                    let at = v.viewport.read(cx).project((lo + hi) * 0.5).unwrap();
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                    // (A drag starts past 2 px and 50 ms.)
                    std::thread::sleep(std::time::Duration::from_millis(60));
                    let to = at + glam::DVec2::new(20.0, 0.0);
                    v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: to }, w, cx);
                    to
                })
            })
            .unwrap();
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() }, w, cx);
            })
        })
        .unwrap();
        settle(cx);
    };
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let steps = |cx: &mut TestAppContext| cx.update(|cx| doc.read(cx).session.undo_len());
    let at = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.result.solved.placement(instance(v, "Part 1 <1>", cx)).unwrap().to_dmat4().w_axis.truncate()
    });
    let mates = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates.len());
    let undo = |cx: &mut TestAppContext| {
        cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
        settle(cx);
    };
    let (n0, p0, m0) = (steps(cx), at(cx), mates(cx));
    drag(cx);
    let p1 = at(cx);
    drag(cx);
    let p2 = at(cx);
    assert!(p1.distance(p0) > 1e-6 && p2.distance(p1) > 1e-6, "each drag moves it: {p0} {p1} {p2}");
    assert_eq!(steps(cx), n0 + 2, "one step per drag");
    undo(cx);
    assert!(at(cx).distance(p1) < 1e-9, "Ctrl+Z takes the last drag back only");
    cx.update(|cx| doc.update(cx, |d, cx| d.redo(cx)));
    settle(cx);
    assert!(at(cx).distance(p2) < 1e-9, "Ctrl+Y redoes it");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            v.close_mate(w, cx);
        })
    })
    .unwrap();
    settle(cx);
    assert_eq!(steps(cx), n0 + 2, "an Esc'd mate dialog adds no step");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        })
    })
    .unwrap();
    settle(cx);
    assert_eq!((steps(cx), mates(cx)), (n0 + 3, m0 + 1), "the mate is one step");
    assert!(at(cx).distance(p2) > 1e-6, "the first pick moved");
    undo(cx);
    assert_eq!(mates(cx), m0, "Ctrl+Z removes the mate");
    assert!(at(cx).distance(p2) < 1e-9, "and puts the part back: {} vs {p2}", at(cx));
    cx.update(|cx| view.update(cx, |v, cx| {
        let id = instance(v, "Part 1 <1>", cx);
        v.set_fixed(vec![id], true, cx);
    }));
    settle(cx);
    let fixed = steps(cx);
    drag(cx);
    assert_eq!((steps(cx), at(cx)), (fixed, p2), "a fixed part's drag moves nothing and adds no step");
}

/// Live icons2 10-23 (a), asm-fixed-drag-1118: a free instance's press-drag keeps the default cursor and, Snap mode
/// off, carries the part with the pointer in the plane of the screen (its centre the pointer's 20 px away), not
/// turning it (the point drag turned it 1–2°) and no jump onto a snap target.
#[gpui::test]
fn a_free_instances_drag_keeps_the_default_cursor_and_follows_the_pointer(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let (window, view) = pattern_assembly(cx, "free-drag");
    draw(cx, window);
    let cursor = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).tool_cursor);
    let centre = |v: &AssemblyView, cx: &gpui_kit::App| {
        let id = instance(v, "Part 1 <1>", cx);
        let (lo, hi) = v.result.instance_bounds(id).unwrap();
        v.viewport.read(cx).project((lo + hi) * 0.5).unwrap()
    };
    let to = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                assert!(!v.assembly(cx).unwrap().instance(instance(v, "Part 1 <1>", cx)).unwrap().fixed, "free");
                assert!(v.snap.is_none(), "Snap mode off");
                let at = centre(v, cx);
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                // (A drag starts past 2 px and 50 ms.)
                std::thread::sleep(std::time::Duration::from_millis(60));
                let to = at + glam::DVec2::new(20.0, 0.0);
                v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: to }, w, cx);
                to
            })
        })
        .unwrap();
    assert_eq!(cursor(cx), None, "the default cursor while dragging it");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    assert_eq!(cursor(cx), None, "the default cursor at the release");
    cx.update(|cx| {
        let v = view.read(cx);
        let now = centre(v, cx);
        assert!(now.distance(to) < 1.0, "the part's centre with the pointer: {now:?}, pointer {to:?}");
        let p = v.result.solved.placement(instance(v, "Part 1 <1>", cx)).unwrap();
        assert_eq!(p.rotation, [0.0, 0.0, 0.0, 1.0], "moved, not turned");
    });
}

/// Live drag-delay-1120 (feel cov-1120 A1): a press on a free instance moved 2 px is a click (selected, not moved); its
/// first move past 2 px and 50 ms drags, taking the whole move from the press, and after the release nothing is selected.
#[gpui::test]
fn a_free_instance_drags_past_2_px_and_takes_the_whole_move(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let (window, view) = pattern_assembly(cx, "drag-start");
    draw(cx, window);
    let centre = |v: &AssemblyView, cx: &gpui_kit::App| {
        let (lo, hi) = v.result.instance_bounds(instance(v, "Part 1 <1>", cx)).unwrap();
        v.viewport.read(cx).project((lo + hi) * 0.5).unwrap()
    };
    let press_move_release = |cx: &mut TestAppContext, by: f64| {
        let to = cx
            .update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let at = centre(v, cx);
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                    std::thread::sleep(std::time::Duration::from_millis(60));
                    let to = at + glam::DVec2::new(by, 0.0);
                    v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: to }, w, cx);
                    v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() }, w, cx);
                    to
                })
            })
            .unwrap();
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        to
    };
    let before = cx.update(|cx| view.read(cx).result.solved.placement(instance(view.read(cx), "Part 1 <1>", cx)));
    press_move_release(cx, 2.0);
    cx.update(|cx| {
        let v = view.read(cx);
        let id = instance(v, "Part 1 <1>", cx);
        assert_eq!(v.result.solved.placement(id), before, "2 px: not moved");
        assert!(v.selected.contains(&id), "2 px: a click, selected");
    });
    cx.update(|cx| view.update(cx, |v, _| v.clear_selection()));
    let to = press_move_release(cx, 5.0);
    cx.update(|cx| {
        let v = view.read(cx);
        let now = centre(v, cx);
        assert!(now.distance(to) < 1.0, "5 px: the part's centre with the pointer, the whole move: {now:?}, pointer {to:?}");
        assert!(v.selected.is_empty(), "nothing selected after the drag");
    });
}

/// Live insert-sort-1118: Insert › Other documents lists Documents newest first by default; a Sort menu pick re-sorts
/// them (names case-insensitive, Modified by by author) and is remembered across a restart; Esc closes the menu, not the
/// dialog.
#[gpui::test]
fn other_documents_sort_by_their_menu_and_remember_it(cx: &mut TestAppContext) {
    use noshape_ops::prefs::{DocumentSort, FolderSort, InsertMemory};
    let doc = |name: &str, modified: i64, by: &str| crate::library::DocEntry {
        path: std::path::PathBuf::from(format!("/nowhere/{name}.noshape")),
        name: name.into(),
        modified,
        created: 0,
        modified_by: by.into(),
        owner: by.into(),
        description: String::new(),
        workspace: "Main".into(),
        thumbnail: None,
        thumbnail_small: None,
        recent_rank: None,
        broken: false,
        trashed: false,
    };
    let docs = vec![doc("bracket", 2, "Zoe"), doc("Axle", 1, "amir"), doc("cover", 3, "Bea")];
    let order = |sort: DocumentSort| {
        let mut d = docs.clone();
        super::panels::sort_documents(&mut d, sort);
        d.iter().map(|d| d.name.clone()).collect::<Vec<_>>()
    };
    assert_eq!(DocumentSort::default(), DocumentSort::ModifiedNewest, "live's default");
    assert_eq!(order(DocumentSort::ModifiedNewest), ["cover", "bracket", "Axle"]);
    assert_eq!(order(DocumentSort::ModifiedOldest), ["Axle", "bracket", "cover"]);
    assert_eq!(order(DocumentSort::NameAsc), ["Axle", "bracket", "cover"]);
    assert_eq!(order(DocumentSort::NameDesc), ["cover", "bracket", "Axle"]);
    assert_eq!(order(DocumentSort::ModifiedByAsc), ["Axle", "cover", "bracket"]);
    assert_eq!(order(DocumentSort::ModifiedByDesc), ["bracket", "cover", "Axle"]);
    let mut dirs = vec![std::path::PathBuf::from("/x/beta"), std::path::PathBuf::from("/x/Alpha")];
    super::panels::sort_folders(&mut dirs, FolderSort::NameAsc);
    assert_eq!(dirs[0].file_name().unwrap(), "Alpha");
    assert_eq!(FolderSort::ALL.map(|s| s.label()), ["Name: A → Z", "Name: Z → A", "Last modified"]);

    let (window, view) = pattern_assembly(cx, "insert-docs-sort");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            v.ui.insert_source = 1;
            v.ui.insert_memory = Some(InsertMemory::default());
            v.ui.insert_other_cat = Some(2);
            v.ui.insert_other_docs = Some(docs.clone());
            v.ui.insert_sort_menu = Some(1);
            let _ = v.render_insert_other(w, cx);
            v.pick_insert_sort(1, 0);
            assert_eq!(v.ui.insert_sort_menu, None, "a pick closes the menu");
            assert_eq!(v.insert_memory().documents, DocumentSort::NameAsc);
            assert_eq!(InsertMemory::load().documents, DocumentSort::NameAsc, "remembered across a restart");
            assert_eq!(InsertMemory::load().category, Some(2), "and the location");
            v.ui.insert_sort_menu = Some(1);
            v.on_cancel(&crate::actions::Cancel, w, cx);
            assert!(v.ui.insert_sort_menu.is_none() && v.insert_open, "Esc: the menu closes, the dialog stays");
        })
    })
    .unwrap();
    draw(cx, window);
}

/// qa session-asm-1119 (2): with Fastened 1 in place, a new mate opens as "Fastened 2"; switching its type names it
/// by the new type's own count, "Revolute 1", then "Slider 1", as live.
#[gpui::test]
fn a_new_mates_type_switch_takes_that_types_next_name(cx: &mut TestAppContext) {
    use noshape_model::assembly::{Mate, MateId};
    let (window, view) = pattern_assembly(cx, "mate-type-names");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.edit("Fastened", cx, |asm| {
                let id = MateId(asm.next_id());
                asm.mates.push(Mate::new(id, "Fastened 1".into(), MateType::Fastened, a, b));
            });
            v.start_mate(MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    let name = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.read(cx).name.clone());
    assert_eq!(name(cx), "Fastened 2");
    // (Interaction-feel "Type switch": the picks, the flip and the reorient stay through every switch.)
    let kept = cx.update(|cx| {
        let (a, b) = (face_connector(view.read(cx), "Part 1 <1>", true, cx), face_connector(view.read(cx), "Part 2 <1>", false, cx));
        let d = view.read(cx).mate.as_ref().unwrap().dialog.clone();
        d.update(cx, |d, _| (d.a, d.b, d.flip_primary, d.reorient) = (Some(a.clone()), Some(b.clone()), true, 1));
        (Some(a), Some(b), true, 1u8)
    });
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).mate.as_ref().unwrap().dialog.read(cx);
        (d.a.clone(), d.b.clone(), d.flip_primary, d.reorient)
    });
    let switch = |cx: &mut TestAppContext, t: MateType| {
        cx.update(|cx| {
            let d = view.read(cx).mate.as_ref().unwrap().dialog.clone();
            d.update(cx, |d, cx| d.set_type(t, cx));
        })
    };
    switch(cx, MateType::Revolute);
    assert_eq!(name(cx), "Revolute 1");
    switch(cx, MateType::Slider);
    assert_eq!(name(cx), "Slider 1");
    switch(cx, MateType::Fastened);
    assert_eq!(name(cx), "Fastened 2");
    assert_eq!(state(cx), kept, "the connectors, flip and reorient kept");
}

/// Live asm43-suppress s3: a suppressed instance isn't among the assembly's instances the page reads.
#[gpui::test]
fn a_suppressed_instance_is_not_listed_in_the_state(cx: &mut TestAppContext) {
    let (_window, view) = pattern_assembly(cx, "suppressed-not-listed");
    let names = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].as_array().unwrap().iter().map(|i| i["name"].as_str().unwrap().to_string()).collect::<Vec<_>>());
    assert!(names(cx).contains(&"Part 1 <1>".to_string()));
    cx.update(|cx| view.update(cx, |v, cx| v.edit("Suppress", cx, |a| a.instances.iter_mut().filter(|i| i.name == "Part 1 <1>").for_each(|i| i.suppressed = true))));
    assert!(!names(cx).contains(&"Part 1 <1>".to_string()), "{:?}", names(cx));
}

/// Live asm-insert-config-large-ok / insert-place-twice-ok s3 (retaken 11-29 with the page read), asm-insert-spline-part-ok
/// s3-s5: a second copy of a part the assembly has is listed from the Insert row's click as "Part 1 <2>", as a part new
/// to it (cancelling_an_insertion_offers_restore).
#[gpui::test]
fn a_copy_of_an_inserted_part_is_listed_from_its_rows_click(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "insert-copy-listed");
    let listed = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].as_array().map_or(0, Vec::len));
    let before = listed(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            let a = v.assembly(cx).unwrap();
            let Some(noshape_model::assembly::InstanceSource::Part { studio, body, .. }) = a.instances.iter().find(|i| i.name == "Part 1 <1>").map(|i| i.source.clone()) else { panic!("Part 1 <1> is a part") };
            let id = v.insert_part(studio, Some((body, "Part 1".into(), None, false)), cx).unwrap();
            v.start_placing(vec![id], cx);
        })
    })
    .unwrap();
    assert_eq!(listed(cx), before + 1, "listed on the pointer");
    let names = cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].to_string());
    assert!(names.contains("\"Part 1 <2>\""), "{names}");
    // Moved on the pointer, a repeat stored +1/8 along X, it is at identity in the state until the drop (live s2-s3).
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let ids = v.placing.clone().unwrap();
            let mut solved = v.result.solved.clone();
            solved.placements.retain(|(id, _)| !ids.contains(id));
            solved.placements.extend(ids.iter().map(|id| (*id, noshape_model::assembly::Placement { translation: [0.005, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] })));
            v.apply_solved(solved, cx);
        })
    });
    let last = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].as_array().and_then(|a| a.last().cloned())).unwrap();
    assert_eq!(last(cx)["transform"][3], 0.0, "{}", last(cx));
    // Once the pointer has moved over the graphics area, where it follows the pointer (live asm41-insert-drop-fastened s6).
    let moved = |on: bool, cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, _| v.ui.place_moved = on));
    moved(true, cx);
    assert!((last(cx)["transform"][3].as_f64().unwrap() - 5.0).abs() < 1e-9, "{}", last(cx));
    moved(false, cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_placing(true, w, cx))).unwrap();
    assert_eq!(listed(cx), before + 1, "placed");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    assert_eq!(listed(cx), before + 1, "at ✓");
    assert!(cx.update(|cx| view.read(cx).selected.is_empty()), "✓ deselects it (live s8)");
}

/// qa session-asm-1119 (2b): ✕ / Esc in the Insert dialog takes its instances back and shows the blue "Assembly
/// insertion has been cancelled. Restore" bubble; Restore brings them back.
#[gpui::test]
fn cancelling_an_insertion_offers_restore(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "insert-restore");
    let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.len());
    let before = count(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            let studio = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
            let id = v.insert_part(studio, None, cx).unwrap();
            v.start_placing(vec![id], cx);
            v.finish_placing(true, w, cx);
        })
    })
    .unwrap();
    assert_eq!(count(cx), before + 1, "placed in the dialog");
    // Listed while the dialog is open (live mistake-asm-import-step-insert-cancel s8-s10, read from the page).
    let listed = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].as_array().map_or(0, Vec::len));
    assert_eq!(listed(cx), before + 1, "the dialog's instance listed before ✓");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_insert(w, cx))).unwrap();
    assert_eq!(count(cx), before, "taken back");
    assert!(cx.update(|cx| view.read(cx).ui.cancelled.is_some()), "the cancelled bubble with Restore");
    assert_eq!(listed(cx), before);
    let message = cx.update(|cx| view.read(cx).ui_state(cx)["message"].clone());
    assert_eq!(message, "Assembly insertion has been cancelled. Restore", "live s11");
    draw(cx, window);
    let offered = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.cancelled.is_some());
    cx.executor().advance_clock(std::time::Duration::from_secs(28));
    assert!(offered(cx), "Restore still offered 28 s on");
    cx.update(|cx| view.update(cx, |v, cx| v.restore_cancelled(cx)));
    assert_eq!(count(cx), before + 1, "Restore brings it back");
    assert!(cx.update(|cx| view.read(cx).ui.cancelled.is_none()), "the bubble gone");
}

/// Live 1704 (skasm/snapinsert-1704): in Snap mode a pin placed with its explicit mate connector on the bottom rim (Z
/// out of the pin) snaps, near the block's top face centre, onto that face's centroid connector with the frames
/// coincident: turned 180° about X, at (−50, 20, 10) mm, hanging in the block; the click adds Fastened 1 between them.
#[gpui::test]
fn a_snap_insert_onto_a_plain_face_takes_its_centroid_and_turns_about_x(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-snap-insert-face");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }, { "tool": "circle", "points": [[70, 10], [75, 10]] }] }));
        let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
        let rim = call(&mut ctx, "query_entities", json!({ "kind": "edges", "at": [[75, 10, 0]] }))["edges"][0]["id"].clone();
        call(&mut ctx, "feature_add", json!({ "type": "mateConnector", "params": { "originQuery": [rim], "entityInferenceType": "CENTER" } }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    }
    let (window, view) = open_assembly(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            let mates = v.assembly(cx).unwrap().mates.len();
            v.toggle_snap(w, cx);
            v.start_placing(vec![pin], cx);
            v.ui.place_moved = true;
            let target = face_connector(v, "Part 1 <1>", true, cx);
            let units = v.units(cx);
            let centre = v.viewport.read(cx).project(v.result.connector_world(&target, &units).unwrap().origin).unwrap();
            v.pointer = centre + glam::DVec2::new(6.0, 3.0);
            assert!(v.update_placing(cx), "snapped");
            assert_eq!(v.ui.place_snap.as_ref().map(|(_, d)| d), Some(&target), "onto the face's centroid connector");
            let p = v.result.solved.placement(pin).unwrap();
            let r = glam::DQuat::from_array(p.rotation);
            let near = |a: glam::DVec3, b: glam::DVec3| a.distance(b) < 1e-9;
            assert!(near(r * glam::DVec3::X, glam::DVec3::X) && near(r * glam::DVec3::Z, -glam::DVec3::Z), "180° about X: {r:?}");
            assert!(near(glam::DVec3::from(p.translation), glam::DVec3::new(-0.05, 0.02, 0.01)), "{:?}", p.translation);
            v.finish_placing(true, w, cx);
            let a = v.assembly(cx).unwrap();
            assert_eq!(a.mates.len(), mates + 1);
            let m = a.mates.last().unwrap();
            assert_eq!((m.name.as_str(), m.mate_type), ("Fastened 1", MateType::Fastened));
            assert_eq!(m.b, target);
        })
    })
    .unwrap();
}

/// A block (Part 1) and a pin (Part 2) inserted into Assembly 1, then `make`.
fn two_parts_document(cx: &mut TestAppContext, name: &str, make: impl FnOnce(&mut Ctx)) -> std::path::PathBuf {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-asm-ui-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
    let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }, { "tool": "circle", "points": [[70, 10], [75, 10]] }] }));
    let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
    call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    make(&mut ctx);
    path
}

/// Live hm1227-asm-rigid-more (t1, t2): the "Select instances with same … configuration" rows are a part's only; a configured
/// subassembly and a whole Part Studio have Change configuration… without them.
#[gpui::test]
fn only_a_part_selects_the_instances_of_its_configuration(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "same-config-rows", |ctx| {
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": "Sub" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1", "tab": "Sub" }));
        for tab in ["Part Studio 1", "Sub"] {
            call(ctx, "config_add_input", json!({ "tab": tab, "kind": "list", "name": "Size" }));
            call(ctx, "config_add_option", json!({ "tab": tab, "input": "Size", "name": "Large" }));
        }
        call(ctx, "assembly_insert", json!({ "source": "Sub", "tab": "Assembly 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "tab": "Assembly 1" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let menus: Vec<(bool, Vec<String>)> = cx.update(|cx| {
        let v = view.read(cx);
        let instances = &v.assembly(cx).unwrap().instances;
        instances.iter().map(|i| (matches!(i.source, noshape_model::assembly::InstanceSource::Part { .. }), labels(&v.instance_menu(i.id, false, cx)))).collect()
    });
    assert_eq!(menus.iter().filter(|(part, _)| !part).count(), 2, "the subassembly and the whole Part Studio");
    for (part, rows) in menus {
        assert!(rows.iter().any(|r| r == "Change configuration…"), "{rows:?}");
        assert_eq!(rows.iter().filter(|r| r.starts_with("Select instances with same")).count(), if part { 2 } else { 0 }, "{rows:?}");
    }
}

/// Interference detection never says "No interferences" when a pair couldn't be computed: the dialog names the pair, the
/// reason in its tooltip, under live's red bubble (INTERFERENCE-ERROR-SAYS-NONE: two parts sharing 1,155 mm³ read as none).
#[gpui::test]
fn interference_detection_names_a_pair_it_cant_compute(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "interference-failed", |_| ());
    let (window, view) = open_assembly_with_front(cx, &path);
    let check = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| v.open_interference_whole(cx)));
        for _ in 0..200 {
            draw(cx, window);
            if cx.update(|cx| view.read(cx).ui.interference.as_ref().unwrap().done) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            let d = v.ui.interference.as_ref().unwrap();
            assert!(d.done, "the check ends");
            (v.interference_texts(d, cx), d.not_computed.iter().map(|n| n.reason.clone()).collect::<Vec<_>>())
        })
    };
    let bubble = |cx: &mut TestAppContext| {
        draw(cx, window);
        let shown = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("toast-prompt").is_some();
        let text = cx.update_window(window, |_, _, cx| view.read(cx).ui_state(cx)["message"].as_str().map(str::to_string)).unwrap();
        (shown, text)
    };
    assert_eq!(check(cx), (vec!["No interferences".to_string()], vec![]), "the two parts are apart");
    assert_eq!(bubble(cx), (false, None));
    view.update(cx, |v, cx| {
        v.close_interference(cx);
        // Part 2 loses its shape and its box: nothing can tell whether it meets Part 1.
        let mut result = (*v.result).clone();
        result.occurrences[1].body.index = 99;
        result.occurrences[1].local_bounds = None;
        v.result = std::sync::Arc::new(result);
    });
    assert_eq!(check(cx), (vec!["Part 1 <1> and Part 2 <1>: couldn't be computed".to_string()], vec!["the part isn't in its Part Studio".to_string()]));
    assert_eq!(bubble(cx), (true, Some("An error occurred while checking for interferences.".to_string())), "the only pair failed");
    view.update(cx, |v, cx| v.close_interference(cx));
    assert_eq!(bubble(cx), (false, None), "the bubble goes with its dialog");
}

/// Live2 errors-1119 a2: with two parts fixed, the amber warning sits on each fixed icon and on the root row's (its name
/// cut short so the icon shows), with no second warning beside; the rows span the list, so a row's flyout starts at the
/// list's right edge.
#[gpui::test]
fn two_fixed_parts_warn_on_their_fixed_icons_and_the_root(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "fixed-warn", |ctx| {
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": true }));
        call(ctx, "tab_rename", json!({ "tab": "Assembly 1", "name": "start pin-block-asm-drawing assembly with a long name" }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    // (As far as the rows' fill goes: the new look's keep clear of the list's sides.)
    let list_w = cx.update(|cx| crate::ui::left_panel_w(view.read(cx).tab)) - noshape_ui::t().shell.list_side;
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for part in ["Part 1 <1>", "Part 2 <1>"] {
        let icon = vcx.debug_bounds(format!("fixed {part}").leak()).unwrap_or_else(|| panic!("{part}'s fixed icon"));
        let badge = vcx.debug_bounds(format!("fixed-warning {part}").leak()).unwrap_or_else(|| panic!("{part}'s warning on its fixed icon"));
        assert!(icon.contains(&badge.origin), "{part}: the warning on the icon ({icon:?}, {badge:?})");
        assert!(vcx.debug_bounds(format!("warn {part}").leak()).is_none(), "{part}: no second warning beside");
        let row = vcx.debug_bounds(format!("inst-row {part}").leak()).unwrap();
        eprintln!("row {row:?} list_w {list_w}");
        assert!((f32::from(row.right()) - list_w).abs() <= 1., "{part}'s row spans the list ({row:?}, list {list_w})");
    }
    assert!(vcx.debug_bounds("asm-grounded-warning").is_some(), "the root's grounded icon carries the warning");
    let grounded = vcx.debug_bounds("asm-grounded").expect("the root's grounded icon");
    assert!(f32::from(grounded.right()) <= list_w, "the root's name is cut short so its icon shows ({grounded:?}, list {list_w})");
}

/// Live2 recheck-1119 (5) / (7): a mate row spans the list, so its flyout and tip bar start right of the list (live x
/// 243), not over it (ours started at 190, right of the row's text).
#[gpui::test]
fn a_mate_row_spans_the_list(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mate-row-width", |ctx| {
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    // (As far as the rows' fill goes: the new look's keep clear of the list's sides.)
    let list_w = cx.update(|cx| crate::ui::left_panel_w(view.read(cx).tab)) - noshape_ui::t().shell.list_side;
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-row Revolute 1").expect("Revolute 1's row");
    assert!((f32::from(row.right()) - list_w).abs() <= 1., "the mate row spans the list ({row:?}, list {list_w})");
}

/// Live (1727 fills of its assembly shots): instance and mate rows are 26 px apart and filled 24 px high; a selected
/// mate's row has the 1 px line at its bottom, a selected instance's doesn't.
#[gpui::test]
fn assembly_rows_fill_24_of_their_26_px(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "assembly_rows_fill_24_of_their_26_px", crate::theme::set_dark) {
        return;
    }
    let path = two_parts_document(cx, "asm-row-fill", |ctx| {
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        for kind in ["revolute", "slider"] {
            call(ctx, "assembly_mate", json!({ "type": kind, "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
        }
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let bounds = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id);
    let (a, b) = (bounds(cx, "inst-row Part 1 <1>").expect("Part 1"), bounds(cx, "inst-row Part 2 <1>").expect("Part 2"));
    assert_eq!((f32::from(b.top() - a.top()), f32::from(a.size.height)), (26., 24.), "(instances' pitch, fill)");
    let (a, b) = (bounds(cx, "mate-row Revolute 1").expect("Revolute 1"), bounds(cx, "mate-row Slider 1").expect("Slider 1"));
    assert_eq!((f32::from(b.top() - a.top()), f32::from(a.size.height)), (26., 24.), "(mates' pitch, fill)");
    let select = |cx: &mut TestAppContext, id: &'static str| {
        let at = bounds(cx, id).expect(id).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    select(cx, "inst-row Part 1 <1>");
    assert_eq!((cx.update(|cx| view.read(cx).selected.len()), bounds(cx, "related-line")), (1, None), "a selected instance has no line");
    select(cx, "mate-row Revolute 1");
    let (mate, line) = (bounds(cx, "mate-row Revolute 1").expect("the mate"), bounds(cx, "related-line").expect("the line"));
    assert_eq!((f32::from(mate.size.height), f32::from(line.size.height)), (24., 1.));
}

/// Live errors-1123 mates (Tangent cylinder ↔ plane): "Mate is not consistent." keeps ✓ green while the mate is
/// created and pale when the committed mate is reopened; "Mate overdefines the assembly." keeps it green either way.
#[gpui::test]
fn a_reopened_inconsistent_mate_has_a_pale_check(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mate-pale-reopened", |ctx| {
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let pale_with = |view: &Entity<AssemblyView>, msg: &str, cx: &mut TestAppContext| {
        cx.update(|cx| {
            let d = view.read(cx).mate.as_ref().expect("a mate dialog").dialog.clone();
            d.update(cx, |d, _| d.status = Some(msg.to_string()));
            d.read(cx).accept_pale(cx)
        })
    };
    let id = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_mate(id, w, cx))).unwrap();
    cx.run_until_parked();
    assert!(pale_with(&view, "Mate is not consistent.", cx), "reopened, not consistent: pale");
    assert!(!pale_with(&view, "Mate overdefines the assembly.", cx), "reopened, overdefines: green");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.close_mate(w, cx);
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    assert!(!pale_with(&view, "Mate is not consistent.", cx), "creating, not consistent: green");
}

/// Live asm26-broken-suppress s41: a Fastened reopened after its parts' extrude is suppressed in the Part Studio keeps
/// its chips, the connectors field not red, the title red, and ✓ disabled.
#[gpui::test]
fn a_mate_on_a_lost_part_reopens_with_ok_disabled(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mate-lost-part", |ctx| {
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
        call(ctx, "feature_suppress", json!({ "tab": "Part Studio 1", "features": ["Extrude 1"] }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let id = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_mate(id, w, cx))).unwrap();
    for _ in 0..3 {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    }
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let d = v.mate.as_ref().expect("the mate dialog").dialog.read(cx);
        let errors: Vec<_> = v.result.nodes.iter().map(|n| (n.name.clone(), n.error.clone())).collect();
        assert!(d.instance_lost && !d.can_accept(cx), "✓ takes nothing: {errors:?}");
        let state = v.ui_state(cx);
        let dlg = &state["dialog"];
        assert_eq!((dlg["titleState"].clone(), dlg["ok"].clone()), (json!("error"), json!("disabled")), "{dlg}");
        let field = dlg["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Mate connectors").cloned().expect("the connectors field");
        assert_eq!((field["items"].as_array().map(Vec::len), field["state"].clone()), (Some(2), json!("ok")), "both chips, the field not red: {field}");
    });
}

/// Live qa/mistakes-1125 batch 3: editing a Fastened and removing one connector with its × moves nothing; the one chip
/// left is not red, the title is, "Fastened 1 did not regenerate properly: Mate needs two mate connectors.", and ✓
/// stays enabled (ours drew it pale).
#[gpui::test]
fn an_edited_mate_down_to_one_connector_says_it_needs_two(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mate-one-connector", |ctx| {
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let id = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_mate(id, w, cx))).unwrap();
    cx.run_until_parked();
    let dialog = cx.update(|cx| view.read(cx).mate.as_ref().expect("the mate dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.clear_slot(1, cx)));
    cx.run_until_parked();
    cx.update(|cx| {
        let d = dialog.read(cx);
        assert_eq!(d.regen_error(cx).as_deref(), Some("Fastened 1 did not regenerate properly: Mate needs two mate connectors."));
        assert!(!d.accept_pale(cx), "✓ stays enabled");
        assert_eq!(d.pick_history(), (true, false), "the removal is an Undo step");
        let state = view.read(cx).ui_state(cx);
        let dlg = &state["dialog"];
        assert_eq!((dlg["titleState"].clone(), dlg["ok"].clone()), (json!("error"), json!("enabled")), "{dlg}");
        let field = dlg["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Mate connectors").cloned().expect("the connectors field");
        assert_eq!((field["items"].as_array().map(Vec::len), field["state"].clone()), (Some(1), json!("ok")), "one chip left, not red: {field}");
        let flip = dlg["fields"].as_array().unwrap().iter().find(|f| f["kind"] == "toggle").cloned().expect("the flip");
        assert_eq!(flip["checked"], json!(false), "the flip keeps its icon: {flip}");
        // Its row red at once (live mistake-asm-mate-one-connector s8).
        let row = state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Fastened 1").cloned().expect("the mate's row");
        assert_eq!(row["state"], json!("error"), "{row}");
        // Its REST status is the committed mate's: OK.
        assert_eq!(state["assembly"]["mates"][0]["status"], json!("OK"), "{}", state["assembly"]["mates"]);
    });
}

/// Live2 ev1214-asm-mate-edit-click-other-face s24: editing a Fastened, a click on a face of Part 1 replaces the first
/// connector, both now on Part 1; the flip keeps its icon (ours turned it as a new mate's same-instance picks do).
#[gpui::test]
fn an_edited_mate_with_both_connectors_on_one_part_keeps_its_flip_icon(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "mate-edit-same-instance", |ctx| {
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 2 <1>", "entity": b }, "b": { "instance": "Part 1 <1>", "entity": a } }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let id = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_mate(id, w, cx))).unwrap();
    cx.run_until_parked();
    let flip = |v: &AssemblyView, cx: &gpui_kit::App| v.mate.as_ref().unwrap().dialog.read(cx).ui_fields(cx).iter().find(|f| f["kind"] == "toggle").map(|f| f["checked"].clone());
    let before = cx.update(|cx| flip(view.read(cx), cx));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let c = face_connector(v, "Part 1 <1>", false, cx);
            v.deliver_connector(c, w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    let (same, after) = cx.update(|cx| {
        let v = view.read(cx);
        (v.mate.as_ref().unwrap().dialog.read(cx).same_instance(), flip(v, cx))
    });
    assert_eq!((same, before, after), (true, Some(json!(false)), Some(json!(false))), "(both on Part 1, the flip before, after)");
}

/// qa's pin-block (err/c build.py): a 40 mm block with a Ø10 hole, fixed, and a Ø10 × 30 pin, Revolute 1 holding the
/// pin in the hole.
fn pin_block_document(cx: &mut TestAppContext, name: &str) -> std::path::PathBuf {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-asm-ui-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap(), "length_unit": "mm" }));
    for (shapes, depth) in [(json!([{ "tool": "corner_rectangle", "points": [[-20, -20], [20, 20]] }, { "tool": "circle", "points": [[0, 0], [5, 0]] }]), "20 mm"), (json!([{ "tool": "circle", "points": [[60, 0], [65, 0]] }]), "30 mm")] {
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": shapes }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": depth, "operationType": "NEW" } }));
    }
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    call(&mut ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
    let face = |ctx: &mut Ctx, i: &str, at: [f64; 3]| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "at": [at] }))["faces"][0]["id"].clone();
    let (pin, hole) = (face(&mut ctx, "Part 2 <1>", [65., 0., 15.]), face(&mut ctx, "Part 1 <1>", [5., 0., 10.]));
    call(&mut ctx, "assembly_mate", json!({ "type": "revolute", "name": "Revolute 1", "a": { "instance": "Part 2 <1>", "entity": pin, "inference": "mid_axis" }, "b": { "instance": "Part 1 <1>", "entity": hole, "inference": "mid_axis", "flip": true }, "flip_primary": true }));
    path
}

/// Live errors-1123 mates (CREATING): a new Tangent from the pin's top to the block's fights Revolute 1: both turn red
/// while it is being created, its dialog saying so (qa err/c m-tan-planes-c: ours left Revolute 1 OK, the pin unable
/// to move in the preview).
#[gpui::test]
fn a_new_tangent_fighting_a_revolute_is_red_while_created(cx: &mut TestAppContext) {
    let path = pin_block_document(cx, "tangent-creating-red");
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Tangent, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", true, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|cx| {
        let v = view.read(cx);
        let d = v.mate.as_ref().expect("the Tangent dialog").dialog.read(cx);
        let ok: Vec<_> = v.result.mates.iter().map(|m| (m.ok, m.message.clone())).collect();
        assert_eq!(ok.iter().map(|m| m.0).collect::<Vec<_>>(), vec![false, false], "both red while created: {ok:?}");
        assert_eq!(d.status.as_deref(), Some("Mate overdefines the assembly."), "the dialog names it: {ok:?}");
        // The UI state as drawn (qa's cells read it): the new row and the dialog's title red.
        let state = v.ui_state(cx);
        let row = state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Tangent 1").cloned();
        assert_eq!(row.map(|r| r["state"].clone()), Some(json!("error")), "the new Tangent's row red in the state");
        assert_eq!(state["dialog"]["titleState"], json!("error"), "its title red in the state");
    });
}

/// Live asm453-hud-commit-then-drag s13: with a new mate's dialog open and nothing picked, a drag on the pinned part
/// turns it about its Revolute (live: by 63° for 150 px), as with no dialog open.
#[gpui::test]
fn a_drag_with_a_new_mates_dialog_open_turns_the_pinned_part(cx: &mut TestAppContext) {
    let plain = drag_the_pin(cx, false);
    let in_dialog = drag_the_pin(cx, true);
    assert!(plain.0 < 0.99 && plain.1 < 0.99, "with no dialog the pin turns: {plain:?}");
    assert!(in_dialog.0 < 0.99 && in_dialog.1 < 0.99, "with the dialog open too (held, released): {in_dialog:?}");
}

/// The rotation's w of the pin block's pin.
fn pin_turn(cx: &mut TestAppContext, view: &Entity<AssemblyView>) -> f64 {
    cx.update(|cx| {
        let v = view.read(cx);
        v.result.solved.placement(instance(v, "Part 2 <1>", cx)).unwrap().rotation[3].abs()
    })
}

/// The pin pulled 150 px right from its side and let go: [`pin_turn`] while held and after the release.
fn pull_the_pin(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, what: &str) -> (f64, f64) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let to = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let p = v.result.solved.placement(instance(v, "Part 2 <1>", cx)).unwrap();
                let t = glam::DVec3::from(p.translation) * 1000.0;
                let at = v.viewport.read(cx).project((glam::DVec3::new(63.54, -3.54, 28.0) + t) * 0.001).unwrap();
                let vp = v.viewport.clone();
                vp.update(cx, |vp, _| vp.place_pointer(at));
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                v.update_capture(cx);
                assert!(vp.read(cx).tool_captures_left, "a press on the pin is the view's ({what})");
                std::thread::sleep(std::time::Duration::from_millis(60));
                let to = at + glam::DVec2::new(150.0, 0.0);
                v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: to }, w, cx);
                to
            })
        })
        .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    let held = pin_turn(cx, view);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    (held, pin_turn(cx, view))
}

/// [`pull_the_pin`] on a fresh pin block, with a new Revolute's dialog open or not.
fn drag_the_pin(cx: &mut TestAppContext, dialog: bool) -> (f64, f64) {
    let path = pin_block_document(cx, if dialog { "drag-in-mate-dialog" } else { "drag-no-dialog" });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    if dialog {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(MateType::Revolute, w, cx))).unwrap();
        cx.executor().advance_clock(std::time::Duration::from_millis(1500));
        cx.run_until_parked();
        draw(cx, window);
    }
    let held_before = pin_turn(cx, &view);
    let (held, released) = pull_the_pin(cx, window, &view, if dialog { "mate dialog open" } else { "no dialog" });
    if dialog {
        assert!(cx.update(|cx| view.read(cx).mate.is_some()), "the dialog stays open");
        assert!(cx.update(|cx| view.read(cx).ui.mate_field_focus), "its field keeps the focus (live s13)");
        // The drag is the dialog's own Undo step (live s16, hm1224-asm-dialogdrag s7), and Undo puts the pin back.
        let history = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).history_state(cx));
        assert_eq!(history(cx), (true, false));
        for (redo, after, w) in [(false, (false, true), held_before), (true, (true, false), released)] {
            cx.update_window(window, |_, win, cx| view.update(cx, |v, cx| v.mate_undo(redo, win, cx))).unwrap();
            cx.executor().advance_clock(std::time::Duration::from_millis(600));
            cx.run_until_parked();
            assert_eq!(history(cx), after);
            assert!((pin_turn(cx, &view) - w).abs() < 1e-6, "redo {redo}: the pin's turn {} for {w}", pin_turn(cx, &view));
        }
        // Esc: the dialog closes and the pin is back where it was (live s19).
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_mate(w, cx))).unwrap();
        cx.executor().advance_clock(std::time::Duration::from_millis(1500));
        cx.run_until_parked();
        assert!(pin_turn(cx, &view) > 0.9999, "Esc puts the pin back: {}", pin_turn(cx, &view));
    }
    (held, released)
}

/// Live hm1225-asm-mcdrag s10-s23, s112-s117: with a new Mate connector's dialog open and its origin picked, a part is
/// dragged as with no dialog, each drag the dialog's own Undo step; ✓ keeps connector and drags, and one Undo then takes
/// them all back. ✕ puts the part back.
#[gpui::test]
fn drags_with_a_mate_connectors_dialog_open_are_the_dialogs(cx: &mut TestAppContext) {
    let path = pin_block_document(cx, "drag-in-mc-dialog");
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(1500));
        cx.run_until_parked();
        draw(cx, window);
    };
    let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().connectors.len());
    let before = (pin_turn(cx, &view), count(cx));
    for accept in [false, true] {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.open_mc(None, w, cx);
                let c = face_connector(v, "Part 2 <1>", false, cx);
                v.deliver_connector(c, w, cx);
            })
        })
        .unwrap();
        settle(cx);
        let once = pull_the_pin(cx, window, &view, "Mate connector dialog open").1;
        settle(cx);
        assert!(once < 0.99 && (pin_turn(cx, &view) - once).abs() < 1e-6, "the pin turned and stays while the dialog previews: {once}");
        let twice = pull_the_pin(cx, window, &view, "the second drag").1;
        assert!((twice - once).abs() > 1e-3, "it turns on: {once} {twice}");
        for (redo, turn) in [(false, once), (true, twice)] {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| assert!(v.mc_undo(redo, w, cx)))).unwrap();
            settle(cx);
            assert!((pin_turn(cx, &view) - turn).abs() < 1e-6, "redo {redo}: {} for {turn}", pin_turn(cx, &view));
        }
        assert_eq!(count(cx), before.1, "no connector before ✓");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| if accept { v.accept_mc(w, cx) } else { v.close_mc(w, cx) })).unwrap();
        settle(cx);
        let (turn, connectors) = if accept { (twice, before.1 + 1) } else { before };
        assert!((pin_turn(cx, &view) - turn).abs() < 1e-6 && count(cx) == connectors, "✓ {accept}: {} for {turn}", pin_turn(cx, &view));
    }
    cx.update(|cx| view.update(cx, |v, cx| v.doc.update(cx, |d, cx| d.undo(cx))));
    settle(cx);
    assert!((pin_turn(cx, &view) - before.0).abs() < 1e-6 && count(cx) == before.1, "one Undo takes the connector and both drags");
}

/// Live hm1227-asm-mc-spline-far s51-s55: a click in the graphics takes the keyboard from the Mate connector dialog's
/// Origin entity, also where there is nothing to pick; the field stays the active one.
#[gpui::test]
fn a_click_that_picks_nothing_takes_the_keyboard_from_a_mate_connector(cx: &mut TestAppContext) {
    let path = pin_block_document(cx, "mc-click-nothing-focus");
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["focus"].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_mc(None, w, cx))).unwrap();
    draw(cx, window);
    let opened = focus(cx);
    let at = glam::DVec2::new(5.0, 5.0);
    cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |_, cx| cx.emit(crate::viewport::ViewportEvent::Click { pick: None, position: at, modifiers: gpui_kit::Modifiers::default() }))));
    cx.run_until_parked();
    draw(cx, window);
    let (clicked, active) = (focus(cx), cx.update(|cx| view.read(cx).mc.as_ref().map(|m| (m.active, m.on.is_some()))));
    assert_eq!((opened["label"].as_str(), clicked["kind"].as_str(), active), (Some("Origin entity"), Some("none"), Some((true, false))), "{opened} then {clicked}");
}

/// Live errors-1123 (Tangent planes): a new Tangent on tops already flush, the same way up, under a Revolute on them:
/// both mates red while it is created, though the Revolute holds (ours blamed the Tangent alone).
#[gpui::test]
fn a_new_tangent_on_flush_tops_turns_the_revolute_red_too(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "tangent-flush-red", |ctx| {
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Tangent, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", true, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|cx| {
        let ok: Vec<_> = view.read(cx).result.mates.iter().map(|m| (m.ok, m.message.clone())).collect();
        assert_eq!(ok.iter().map(|m| m.0).collect::<Vec<_>>(), vec![false, false], "both red while created: {ok:?}");
    });
}

/// Live asm-tangent-mate-pin-side (behaviours "Second-month maker gaps"): after a Tangent's first pick its field keeps the
/// keyboard and nothing reads selected; after the second the keyboard leaves and the selection is that FACE of Part 1.
/// Ours dropped the focus and listed both picks as owner-less FEATUREs.
#[gpui::test]
fn a_tangents_first_pick_keeps_the_field_focused_and_lists_its_entities(cx: &mut TestAppContext) {
    let path = pin_block_document(cx, "tangent-first-pick");
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let pick = |cx: &mut TestAppContext, name: &'static str| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                // (As a click in the graphics area: the viewport takes the keyboard first.)
                v.focus_from_viewport(w, cx);
                let c = face_connector(v, name, true, cx);
                v.deliver_connector(c, w, cx);
            })
        })
        .unwrap();
        cx.run_until_parked();
        cx.update(|cx| {
            let st = view.read(cx).ui_state(cx);
            let filled: Vec<String> = st["features"]["rows"].as_array().unwrap().iter().filter(|r| r["selected"] == true).map(|r| r["name"].as_str().unwrap().to_string()).collect();
            (st["focus"]["kind"].as_str().map(str::to_string), st["selection"]["items"].clone(), filled)
        })
    };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(MateType::Tangent, w, cx))).unwrap();
    cx.run_until_parked();
    assert_eq!(pick(cx, "Part 2 <1>"), (Some("field".into()), serde_json::json!([]), vec!["Tangent 1".to_string()]), "(focus, selection, filled rows) after the first pick");
    assert_eq!(pick(cx, "Part 1 <1>"), (Some("none".into()), serde_json::json!([{ "kind": "FACE", "owner": "Part 1" }]), vec!["Part 1 <1>".to_string(), "Tangent 1".to_string()]), "(focus, selection, filled rows) after the second");
}

/// Live tangent-one-entity-1123: after one pick a Tangent's ✓ is enabled; ✓ makes "Tangent 1" in error, "Tangent mate
/// needs two entities.", and it reopens with its second field empty.
#[gpui::test]
fn a_tangent_with_one_entity_picked_is_made_in_error(cx: &mut TestAppContext) {
    let path = pin_block_document(cx, "tangent-one-entity");
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Tangent, w, cx);
            let a = face_connector(v, "Part 2 <1>", true, cx);
            v.deliver_connector(a, w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    assert!(cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.read(cx).can_accept(cx)), "✓ enabled after one pick");
    // Unlike a connector pick, the face leaves Tangent 1's row and the folder unrelated (live asm41-tangent s3).
    let related: Vec<(String, bool)> = cx.update(|cx| view.read(cx).ui_state(cx)["features"]["rows"].as_array().unwrap().iter().filter(|r| r["related"] == true).map(|r| (r["name"].as_str().unwrap().to_string(), true)).collect());
    assert!(related.is_empty(), "{related:?}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_mate(w, cx))).unwrap();
    cx.run_until_parked();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    let id = cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.mate.is_none(), "the dialog closes");
        let asm = v.assembly(cx).unwrap();
        let m = asm.mates.iter().find(|m| m.mate_type == MateType::Tangent).expect("Tangent 1 made");
        assert_eq!(m.name, "Tangent 1");
        let st = v.result.mates.iter().find(|s| s.id == m.id).unwrap();
        assert_eq!((st.ok, st.message.as_deref()), (false, Some("Tangent mate needs two entities.")));
        m.id
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_mate(id, w, cx))).unwrap();
    cx.run_until_parked();
    cx.update(|cx| {
        let d = view.read(cx).mate.as_ref().unwrap().dialog.read(cx);
        assert!(d.a.is_some() && d.b.is_none(), "reopened with its second field empty");
    });
}

/// Live errors-1123 mates: a Tangent's chips name its entities ("Face of Part 1 <1>"), not "Mate connector of …",
/// for a mate made through the agent API too.
#[gpui::test]
fn a_tangents_chips_name_its_faces(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "tangent-chips", |ctx| {
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "tangent", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let id = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_mate(id, w, cx))).unwrap();
    cx.run_until_parked();
    let texts: Vec<String> = cx.update(|cx| {
        let d = view.read(cx).mate.as_ref().expect("a mate dialog").dialog.read(cx);
        (0..2).filter_map(|i| d.field(i).map(|c| d.field_text(i, c).to_string())).collect()
    });
    assert_eq!(texts, ["Face of Part 1 <1>", "Face of Part 2 <1>"]);
}

/// Live2 errors-1119 a5: a Revolute's minimum above its maximum disables ✓ and Enter (the dialog stays, nothing made).
#[gpui::test]
fn crossed_limits_keep_the_mate_dialog_open(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "crossed-limits");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            let dialog = v.mate.as_ref().unwrap().dialog.clone();
            dialog.update(cx, |d, cx| {
                d.type_limit("rz", false, "90", true, w, cx);
                d.type_limit("rz", true, "10", true, w, cx);
            });
        });
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            assert!(!v.mate.as_ref().unwrap().dialog.read(cx).can_accept(cx), "✓ disabled");
            v.accept_mate(w, cx);
            assert!(v.mate.is_some(), "Enter / ✓ leaves the dialog open");
            assert!(v.assembly(cx).unwrap().mates.is_empty(), "no mate made");
        });
    })
    .unwrap();
}

/// Live pl134 / sl134-limits-inverted s21-22: a maximum under the minimum turns the title and both limits red on Enter,
/// not as it is typed.
#[gpui::test]
fn crossed_limits_turn_the_title_red_on_enter(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "crossed-limits-enter");
    let dialog = cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.start_mate(MateType::Slider, w, cx);
        let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
        v.deliver_connector(a, w, cx);
        v.deliver_connector(b, w, cx);
        v.mate.as_ref().unwrap().dialog.clone()
    }))
    .unwrap();
    let title = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).ui_state(cx)["dialog"].clone();
        let limits: Vec<Value> = d["fields"].as_array().into_iter().flatten().filter(|f| f["label"] == "" && f["kind"] == "number").map(|f| f["state"].clone()).collect();
        json!([d["titleState"], limits, d["ok"]])
    });
    let poses = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].as_array().unwrap().iter().map(|i| i["transform"].clone()).collect::<Vec<_>>());
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    let before = poses(cx);
    assert!(before.iter().any(|t| t[3] != 0.0 || t[7] != 0.0 || t[11] != 0.0), "the preview moved a part, no limits yet: {before:?}");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.type_limit("z", false, "5", true, w, cx);
        d.type_limit("z", true, "-5", false, w, cx);
    }))
    .unwrap();
    cx.run_until_parked();
    assert_eq!(title(cx), json!(["ok", ["ok", "ok"], "enabled"]), "typed, not applied");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.type_limit("z", true, "-5", true, w, cx))).unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    assert_eq!(poses(cx), before, "the preview as without limits (live s8 and s22: Part 2 at (-45, 10, 10) both)");
    let solved_limits = cx.update(|cx| view.read(cx).effective(cx).and_then(|(a, _)| a.mates.last().map(|m| m.limits.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>())));
    assert_eq!(solved_limits, Some(vec![]), "the preview solves the mate without its crossed limits");
    assert_eq!(title(cx), json!(["error", ["error", "error"], "disabled"]), "on Enter, both limits pink and ✓ off (live pl134-limits-inverted s22)");
}

/// Live2 errors-1119 q3: the Insert dialog leaves out a Part Studio with no parts, its name searched for too, and a
/// search matching nothing says "No Part Studios match current search.".
#[gpui::test]
fn the_insert_dialog_leaves_out_an_empty_part_studio(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "insert-empty", |ctx| {
        call(ctx, "tab_create", json!({ "kind": "partstudio", "name": "start empty" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("ins-row Part Studio 1").is_some(), "Part Studio 1 listed");
    assert!(vcx.debug_bounds("ins-row start empty").is_none(), "the empty studio left out");
    for (query, none) in [("empty", true), ("zzz", true), ("part", false)] {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.ui.insert_query = query.into();
            cx.notify();
        }));
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        assert!(vcx.debug_bounds("ins-row start empty").is_none(), "{query}: the empty studio left out");
        assert_eq!(vcx.debug_bounds("ins-no-match").is_some(), none, "{query}: the no-match line");
    }
}

/// Live workflows-1123 07 s19: with the pointer on a configured Part Studio's split button (Set to last viewed | ▾)
/// the row stays white; elsewhere on the row it tints as any other.
#[gpui::test]
fn a_configured_rows_split_button_keeps_its_row_untinted(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "insert-cfg-btn", |ctx| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Configuration" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds("ins-row Part Studio 1").expect("Part Studio 1 listed");
    let y = row.center().y;
    vcx.simulate_mouse_move(gpui_kit::point(row.right() - px(20.), y), None, gpui_kit::Modifiers::none());
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).ui.insert_cfg_btn_hover.is_some(), "the caret under the pointer"));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(gpui_kit::point(row.left() + px(120.), y), None, gpui_kit::Modifiers::none());
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).ui.insert_cfg_btn_hover.is_none(), "the row's name under the pointer"));
}

/// Live workflows-1123 07 s19-21 (qa ASM-INSERT-THUMB-CONFIG): once a configuration is chosen for a Part Studio in
/// Insert, its pictures are those of that configuration: made anew for it, kept apart from the default ones.
#[gpui::test]
fn insert_thumbnails_follow_the_chosen_configuration(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "insert-thumb-cfg", |ctx| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Configuration" }));
    });
    let (_window, view) = open_assembly_with_front(cx, &path);
    let pic = || std::sync::Arc::new(gpui_kit::RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(1, 1))]));
    let (default_pic, chosen_pic) = (pic(), pic());
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let doc = v.doc.read(cx).session.doc.clone();
            let studio = v.catalog.studios.iter().find(|s| s.name == "Part Studio 1").expect("Part Studio 1 listed").tab;
            let stale = v.stale_insert_thumbs(&doc);
            let (_, cfg, h) = stale.iter().find(|(t, _, _)| *t == studio).cloned().expect("pictures to make");
            assert!(cfg.is_empty(), "nothing chosen yet: the default configuration");
            v.ui.thumbs.made_for.insert((studio, cfg.clone()), h);
            v.ui.thumbs.images.insert((studio, cfg, None), default_pic.clone());
            assert!(!v.stale_insert_thumbs(&doc).iter().any(|(t, _, _)| *t == studio));

            let chosen = noshape_model::configuration::ConfigValues([("Configuration".to_string(), "Option 2".to_string())].into());
            v.ui.insert_config.insert(studio, chosen.clone());
            assert!(v.insert_dialog_thumb(studio, None).is_none(), "no default picture under a chosen configuration");
            let stale = v.stale_insert_thumbs(&doc);
            assert!(stale.iter().any(|(t, c, _)| *t == studio && *c == chosen), "the chosen configuration's pictures are made: {stale:?}");
            v.ui.thumbs.images.insert((studio, chosen, None), chosen_pic.clone());
            assert!(v.insert_dialog_thumb(studio, None).is_some_and(|p| std::sync::Arc::ptr_eq(&p, &chosen_pic)));
            v.ui.insert_config.remove(&studio);
            assert!(v.insert_dialog_thumb(studio, None).is_some_and(|p| std::sync::Arc::ptr_eq(&p, &default_pic)), "back to the default one, kept");
        })
    });
}

/// Live workflows-1123 06 s22 (qa ASM-CHANGE-CONFIG-PANEL-LOOK): Change configuration of a Part Studio with a list
/// input alone has no Generate button (live qa5 cf-052 greys one with a typed input); the list is an underlined field
/// (26 px), not a box; a ▾ at the Part Studio row's left folds the inputs and parts.
#[gpui::test]
fn change_configuration_of_a_list_has_no_generate_and_folds_under_its_caret(cx: &mut TestAppContext) {
    for typed in [false, true] {
        let path = two_parts_document(cx, &format!("cfg-panel-{typed}"), |ctx| {
            call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Configuration" }));
            if typed {
                call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "variable", "name": "d", "value": "10 mm", "range": ["1 mm", "100 mm"] }));
            }
        });
        let (window, view) = open_assembly_with_front(cx, &path);
        let list_id = cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let top = v.assembly(cx).unwrap().instances[0].id;
                v.open_config(top, w, cx);
                v.config_panel.as_ref().unwrap().inputs[0].id.clone()
            })
        })
        .unwrap();
        draw(cx, window);
        let sel: &'static str = Box::leak(format!("cfg-{list_id}").into_boxed_str());
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        assert_eq!(vcx.debug_bounds("cfg-generate").is_some(), typed, "Generate only with a typed input ({typed})");
        let select = vcx.debug_bounds(sel).expect("the Configuration list");
        assert_eq!(select.size.height, noshape_ui::md(26.), "an underlined field, not the 34 px box");
        let caret = vcx.debug_bounds("cfg-caret").expect("the Part Studio row's caret");
        // Live 06 s22: the 300 px dialog's underline ends 27 px from its right edge (x 367-519 of 246-546).
        let dialog = vcx.debug_bounds("config-dialog").expect("the dialog");
        let places = (dialog.right() - select.right(), dialog.size.width, caret.left() - dialog.left());
        assert!(noshape_ui::floating() || places == (px(27.), px(300.), px(3.)), "the select's right edge, {select:?} in {dialog:?}");
        assert!(caret.left() >= dialog.left() && places.0 >= px(noshape_ui::t().form.pad), "inside the dialog: {caret:?}, {select:?} in {dialog:?}");
        // A value picked leaves the keyboard in its list (live cfg29-asm-change-configuration s34).
        let listed = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).config_list_focus(w).map(|f| f["label"].clone())).unwrap();
        vcx.simulate_click(select.center(), gpui_kit::Modifiers::none());
        draw(cx, window);
        let option = cx.update(|cx| crate::os_menu::open_labels(cx))[0].clone();
        let option: &'static str = Box::leak(format!("menu:{option}").into_boxed_str());
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let row = vcx.debug_bounds(option).expect("the list's first value");
        vcx.simulate_click(row.center(), gpui_kit::Modifiers::none());
        draw(cx, window);
        assert!(!cx.update(|cx| crate::os_menu::is_open(cx)));
        assert_eq!(listed(cx), Some(json!("Configuration")));
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_click(caret.center(), gpui_kit::Modifiers::none());
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        assert!(vcx.debug_bounds(sel).is_none() && vcx.debug_bounds("cfg-generate").is_none(), "folded");
    }
}

/// "Edit…" of a whole Part Studio's instance (live hm1227-asm-rigid-edit3 and -edit4): first in its row's menu; Parts,
/// Sketches and Surfaces choose what comes in and what is listed (all three off: everything listed, nothing drawn, no
/// degrees of freedom); shown while the dialog is open; ✓ is one undo step, none when nothing changed; ✕ offers Restore.
#[gpui::test]
fn a_whole_part_studio_is_edited_in_its_dialog(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "edit-part-studio", |ctx| {
        let sk = call(ctx, "sketch_create", json!({ "tab": "Part Studio 1", "plane": "plane:top" }))["sketch"].as_str().unwrap().to_string();
        call(ctx, "sketch_draw", json!({ "tab": "Part Studio 1", "sketch": sk, "tool": "corner_rectangle", "points": [[100, 0], [120, 10]] }));
        call(ctx, "feature_add", json!({ "tab": "Part Studio 1", "type": "extrude", "params": { "bodyType": "SURFACE", "surfaceEntities": [format!("sketch:{sk}")], "depth": "20 mm" } }));
        let loose = call(ctx, "sketch_create", json!({ "tab": "Part Studio 1", "plane": "plane:top" }))["sketch"].as_str().unwrap().to_string();
        call(ctx, "sketch_draw", json!({ "tab": "Part Studio 1", "sketch": loose, "tool": "corner_rectangle", "points": [[140, 0], [160, 10]] }));
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    let whole = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances[2].id);
    let one = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances[0].id);
    let menu = |cx: &mut TestAppContext, id| cx.update(|cx| labels(&view.read(cx).instance_menu(id, false, cx)));
    assert_eq!(menu(cx, whole)[0], "Edit…");
    assert!(!menu(cx, one).iter().any(|l| l == "Edit…"), "a single part has none");

    let bodies = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.occurrences.iter().filter(|o| o.path == [whole]).count());
    let comes_in = |cx: &mut TestAppContext, n: usize, why: &str| {
        for _ in 0..300 {
            draw(cx, window);
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
            if bodies(cx) == n {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(bodies(cx), n, "{why}");
    };
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_edit_part_studio(whole, w, cx))).unwrap();
        draw(cx, window);
    };
    let click = |cx: &mut TestAppContext, sel: &'static str| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("{sel} drawn")).center();
        vcx.simulate_click(at, gpui_kit::Modifiers::none());
        draw(cx, window);
    };
    let text = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).config_panel_text(cx).unwrap());
    let last_step = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_tops().0);
    let names = |rows: &[&str]| rows.iter().map(|s| s.to_string()).collect::<Vec<_>>();

    comes_in(cx, 2, "both parts");
    let start = last_step(cx);
    open(cx);
    let t = text(cx);
    assert_eq!(t[1..], names(&["Part Studio 1", "Size", "Default", "Part 1", "Part 2"]), "{t:?}");
    // Drawn at once with its button on, gone at once with it off (live hm1227-asm-rigid-edit5).
    click(cx, "cfg-f-sketch");
    comes_in(cx, 3, "the sketch no feature used");
    click(cx, "cfg-f-sketch");
    comes_in(cx, 2, "and gone again");
    click(cx, "cfg-f-surf");
    assert_eq!(text(cx)[4..], names(&["Part 1", "Part 2", "Surface 1"]));
    comes_in(cx, 3, "the surface shown while the dialog is open");
    cx.update(|cx| view.update(cx, |v, cx| v.cancel_config(cx)));
    comes_in(cx, 2, "✕ takes it back");
    let message = cx.update(|cx| view.read(cx).ui_state(cx)["message"].clone());
    assert_eq!((message, last_step(cx)), (json!("Assembly instance editing has been cancelled. Restore"), start));

    cx.update(|cx| view.update(cx, |v, cx| v.restore_cancelled(cx)));
    comes_in(cx, 3, "Restore brings the surface back");
    let restored = last_step(cx);
    assert_ne!(restored, start, "as a step");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    comes_in(cx, 2, "one undo takes it back (live hm1227-asm-rigid-edit, Restore)");
    cx.update(|cx| doc.update(cx, |d, cx| d.redo(cx)));
    comes_in(cx, 3, "and one redo brings it again");
    open(cx);
    cx.update(|cx| view.update(cx, |v, cx| v.apply_config(cx)));
    assert_eq!(last_step(cx), restored, "✓ with nothing changed makes no step");

    open(cx);
    click(cx, "cfg-f-surf");
    click(cx, "cfg-f-parts");
    assert_eq!(text(cx)[4..7], names(&["Part 1", "Part 2", "Surface 1"]), "every button off lists everything");
    cx.update(|cx| view.update(cx, |v, cx| v.apply_config(cx)));
    comes_in(cx, 0, "nothing comes in");
    let dof = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.nodes.iter().find(|n| n.path == [whole]).and_then(|n| n.dof));
    assert_eq!(dof(cx), Some(0), "and nothing can move");
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    comes_in(cx, 3, "one undo brings all of it back");
    assert!(dof(cx).is_some_and(|d| d > 0));
}

/// Live2 asm-dialogs-1119 q-ins / q-ins-sort: Insert's Part Studios are listed by name A → Z by default, the Sort
/// button right of the search box turns it to Z → A, kept when the dialog is closed and reopened; the filters are
/// Parts and Sketches, also with no sketches, and Flat patterns only with sheet metal (live workflows-1123 16 s2).
#[gpui::test]
fn the_insert_dialogs_studios_sort_by_name_and_keep_the_sort(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "insert-sort", |ctx| {
        let dup = call(ctx, "tab_duplicate", json!({ "tab": "Part Studio 1" }))["tab"]["name"].as_str().unwrap().to_string();
        call(ctx, "tab_rename", json!({ "tab": dup, "name": "Alpha studio" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let first = |cx: &mut TestAppContext| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let y = |vcx: &mut gpui_kit::VisualTestContext, n: &str| vcx.debug_bounds(format!("ins-row {n}").leak()).unwrap_or_else(|| panic!("{n} listed")).origin.y;
        if y(&mut vcx, "Alpha studio") < y(&mut vcx, "Part Studio 1") { "Alpha studio" } else { "Part Studio 1" }
    };
    assert_eq!(first(cx), "Alpha studio", "A → Z by default");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for id in ["ins-cur-sort", "ins-f-parts", "ins-f-sketch"] {
        assert!(vcx.debug_bounds(id).is_some(), "{id} shown");
    }
    assert!(vcx.debug_bounds("ins-f-flat").is_none(), "no Flat patterns without sheet metal");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.pick_insert_sort(2, 1);
        v.insert_search_changed(cx);
        cx.notify();
    }));
    draw(cx, window);
    assert_eq!(first(cx), "Part Studio 1", "Z → A");
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
        draw(cx, window);
    }
    assert_eq!(first(cx), "Part Studio 1", "Z → A kept on reopening");
}

/// Onshape 1.223 (live rn-1222-1223 ins-other): Insert › Other documents › an opened document's Part Studios list has
/// the same Sort button beside its search box as Current document, A → Z by default, Z → A from its menu.
#[gpui::test]
fn an_other_documents_studios_sort_by_name_as_the_current_documents(cx: &mut TestAppContext) {
    let src = two_parts_document(cx, "ins-other-sort-src", |ctx| {
        let dup = call(ctx, "tab_duplicate", json!({ "tab": "Part Studio 1" }))["tab"]["name"].as_str().unwrap().to_string();
        call(ctx, "tab_rename", json!({ "tab": dup, "name": "Alpha studio" }));
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let path = two_parts_document(cx, "ins-other-sort", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
            v.ui.insert_source = 1;
            v.pick_other_document(src.clone(), cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let first = |cx: &mut TestAppContext| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let y = |vcx: &mut gpui_kit::VisualTestContext, n: &str| vcx.debug_bounds(format!("ins-other-row {n}").leak()).unwrap_or_else(|| panic!("{n} listed")).origin.y;
        if y(&mut vcx, "Alpha studio") < y(&mut vcx, "Part Studio 1") { "Alpha studio" } else { "Part Studio 1" }
    };
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ins-cur-sort").is_some(), "the Sort button beside the search box");
    assert_eq!(first(cx), "Alpha studio", "A → Z by default");
    // (Z → A as the menu's pick sets it, without writing the remembered file other tests read.)
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.insert_memory.as_mut().unwrap().current_desc = true;
        cx.notify();
    }));
    draw(cx, window);
    assert_eq!(first(cx), "Part Studio 1", "Z → A");
}

/// Live hm1228-asm-insert-cfgvar: a configured Part Studio's number and text inputs are fields under its row. A value
/// left changed takes the parts' rows away until Generate, which shows it in the workspace's unit and applies it to the
/// next insert; one outside its limits can't be generated.
#[gpui::test]
fn inserts_number_and_text_inputs_apply_with_generate(cx: &mut TestAppContext) {
    let (mut len, mut mark) = (String::new(), String::new());
    let path = two_parts_document(cx, "ins-cfg-typed", |ctx| {
        let mut add = |name: &str, more: Value| {
            let mut args = json!({ "tab": "Part Studio 1", "kind": "variable", "name": name });
            args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            call(ctx, "config_add_input", args)["input"].as_str().unwrap().to_string()
        };
        len = add("len", json!({ "value": "20 mm", "range": ["5 mm", "50 mm"] }));
        mark = add("mark", json!({ "variable_kind": "TEXT", "value": "A" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        w.activate_window();
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let studio = cx.update(|cx| view.read(cx).catalog.studios.iter().find(|s| s.name == "Part Studio 1").unwrap().tab);
    let generate: &'static str = format!("ins-generate-{studio}").leak();
    let field = |id: &str| -> &'static str { format!("ins-field {id}").leak() };
    let (len_at, mark_at) = (field(&len), field(&mark));
    let click = |cx: &mut TestAppContext, at: &'static str| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(at).unwrap_or_else(|| panic!("{at} shows")).center();
        vcx.simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    let keys = |cx: &mut TestAppContext, typed: &str, then: &str| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_keystrokes("secondary-a");
        vcx.simulate_input(typed);
        vcx.simulate_keystrokes(then);
        draw(cx, window);
    };
    let rows = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ins-row Part 1").is_some();
    let typed = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).insert_typed_values(studio, cx).0);
    let applied = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).insert_config_of(studio).0);

    assert_eq!((typed(cx)[&len].as_str(), rows(cx)), ("20 mm", true));
    click(cx, len_at);
    keys(cx, "35", "tab");
    assert_eq!((typed(cx)[&len].as_str(), rows(cx), applied(cx).is_empty()), ("35 mm", false, true), "left: its unit, no rows, not applied");
    click(cx, generate);
    assert_eq!((applied(cx)[&len].as_str(), rows(cx)), ("35 mm", true));

    click(cx, len_at);
    keys(cx, "1 in", "enter");
    assert_eq!((typed(cx)[&len].as_str(), rows(cx)), ("1 in", false), "Enter keeps the text and the dialog");
    click(cx, generate);
    assert_eq!((typed(cx)[&len].as_str(), applied(cx)[&len].as_str()), ("25.4 mm", "25.4 mm"));

    for outside in ["60", "2"] {
        click(cx, len_at);
        keys(cx, outside, "tab");
        click(cx, generate);
        assert_eq!((applied(cx)[&len].as_str(), rows(cx)), ("25.4 mm", false), "{outside} mm: outside its limits");
    }
    let last = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.last().map(|i| i.source.clone()));
    let config = |source: Option<noshape_model::assembly::InstanceSource>| match source {
        Some(noshape_model::assembly::InstanceSource::Part { config, .. }) => config.0,
        other => panic!("a part, not {other:?}"),
    };
    // Straight after typing: a press on Generate only leaves the field, a click on a part takes it as last generated.
    let typing = |cx: &mut TestAppContext, text: &str| {
        click(cx, len_at);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_keystrokes("secondary-a");
        vcx.simulate_input(text);
        draw(cx, window);
    };
    let press_and_let_go = |cx: &mut TestAppContext, at: &'static str| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(at).unwrap_or_else(|| panic!("{at} shows")).center();
        vcx.simulate_mouse_down(at, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
        draw(cx, window);
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(at, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    typing(cx, "20");
    click(cx, mark_at);
    click(cx, generate);
    assert_eq!((applied(cx)[&len].as_str(), rows(cx)), ("20 mm", true));
    typing(cx, "25");
    press_and_let_go(cx, generate);
    assert_eq!((typed(cx)[&len].as_str(), applied(cx)[&len].as_str(), rows(cx)), ("25 mm", "20 mm", false), "Generate is grey while typing");
    click(cx, generate);
    assert_eq!((applied(cx)[&len].as_str(), rows(cx)), ("25 mm", true));
    typing(cx, "30");
    press_and_let_go(cx, "ins-row Part 1");
    assert_eq!((config(last(cx))[&len].as_str(), typed(cx)[&len].as_str(), rows(cx)), ("25 mm", "30 mm", false), "the part as last generated, the field left");

    click(cx, len_at);
    keys(cx, "40", "tab");
    click(cx, mark_at);
    keys(cx, "HELLO", "tab");
    click(cx, generate);
    assert_eq!((applied(cx)[&len].as_str(), applied(cx)[&mark].as_str(), rows(cx)), ("40 mm", "HELLO", true));

    click(cx, "ins-row Part 1");
    let new = config(last(cx));
    assert_eq!((new[&len].as_str(), new[&mark].as_str()), ("40 mm", "HELLO"));
}

/// Live hm1227-asm-insert-otherdoc-config: a configured Part Studio of another document shows its inputs under its row and
/// the "Set to last viewed configuration" button, as in the current document; it comes in with the values picked there,
/// and the choice isn't the current document's (here the same document's version, its tabs with the same ids).
#[gpui::test]
fn another_documents_part_studio_comes_in_the_configuration_picked(cx: &mut TestAppContext) {
    let src = two_parts_document(cx, "ins-other-config-src", |ctx| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let (window, view) = open_assembly_with_front(cx, &src);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
            v.ui.insert_source = 1;
            v.pick_other_document(src.clone(), cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let (slot, tab, input) = cx.update(|cx| {
        let v = view.read(cx);
        let c = v.ui.insert_other_doc.as_ref().unwrap().configured.first().expect("Part Studio 1 is configured");
        assert_eq!((c.name.as_str(), c.inputs.len()), ("Part Studio 1", 1));
        (c.slot, c.tab, c.inputs[0].id.clone())
    });
    assert_ne!(slot, tab, "its choices are kept apart from the current document's");
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.insert_cfg_selects.contains_key(&(slot, input.clone())), "its input shows under the row");
        assert_eq!(v.ui.insert_other_doc.as_ref().unwrap().parts.keys().map(|(_, c)| c.is_empty()).collect::<Vec<_>>(), vec![true], "its parts, in the default configuration");
    });
    let picked = noshape_model::configuration::ConfigValues([(input, "picked".to_string())].into());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.insert_config.insert(slot, picked.clone());
        cx.notify();
    }));
    draw(cx, window);
    cx.run_until_parked();
    let (before, listed) = cx.update(|cx| {
        let v = view.read(cx);
        (v.assembly(cx).unwrap().instances.len(), v.ui.insert_other_doc.as_ref().unwrap().parts.keys().any(|(_, c)| *c == picked))
    });
    assert!(listed, "the parts listed are the picked configuration's");
    draw(cx, window);
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ins-other-row Part 1").expect("Part 1 listed").center();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_click(row, gpui_kit::Modifiers::default());
    cx.run_until_parked();
    let new = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances[before..].iter().map(|i| i.source.clone()).collect::<Vec<_>>());
    assert!(matches!(&new[..], [noshape_model::assembly::InstanceSource::External { config, body: Some(_), .. }] if *config == picked), "{new:?}");
    cx.update(|cx| assert!(!view.read(cx).ui.insert_config.contains_key(&tab), "the current document's own choice is untouched"));
}

/// A document whose Part Studio's tagged part has two sizes, and the user's own library made of it.
fn own_library(cx: &mut TestAppContext, name: &str) -> (std::path::PathBuf, noshape_ops::standard_library::StandardLibrary) {
    let src = two_parts_document(cx, name, |ctx| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
        let part = call(ctx, "query_parts", json!({ "tab": "Part Studio 1" }))["parts"][1]["id"].clone();
        call(ctx, "feature_add", json!({ "tab": "Part Studio 1", "type": "tag", "params": { "tagPurpose": "STANDARD_CONTENT", "standardContentPart": [part] } }));
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let library = noshape_ops::standard_library::build(src.parent().unwrap()).expect("one tagged part");
    (src, library)
}

/// Custom standard content (live hm1231-asm-mystd, -mystd5): a search finds the user's own content by a configuration
/// option, a click on the hit picks it, Generate preview makes it ready, and Insert brings its tagged part in at the
/// Origin, in the configuration picked. Insert opened again starts anew; the instance's menu edits its configuration.
#[gpui::test]
fn custom_standard_content_is_found_configured_and_inserted(cx: &mut TestAppContext) {
    let (src, mut library) = own_library(cx, "std-custom-src");
    let block = library.types[0].content[0].clone();
    std::fs::copy(&src, src.with_file_name("washer.noshape")).unwrap();
    let key = block.key.replace("asm.noshape", "washer.noshape");
    let washer = noshape_ops::standard_library::StandardItem { name: "Washer".into(), key, configuration: Default::default(), ..block.clone() };
    library.types[0].content.insert(0, washer);
    let path = two_parts_document(cx, "std-custom", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
            v.ui.insert_source = 2;
            v.ui.std.custom.on = Some(true);
            v.ui.std.custom.take(Some(library.clone()));
        })
    })
    .unwrap();
    draw(cx, window);
    let at = |cx: &mut TestAppContext, what: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(what).map(|b| b.center());
    let click = |cx: &mut TestAppContext, what: &'static str| {
        let to = at(cx, what).unwrap_or_else(|| panic!("{what} shows"));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(to, gpui_kit::Modifiers::default());
        cx.run_until_parked();
        draw(cx, window);
    };
    let picked = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.std.custom.configured.as_ref().map(|c| (c.name.clone(), c.slot, c.inputs.clone())).unwrap());
    assert_eq!(picked(cx).0, "Washer", "the library's first content");
    click(cx, "std-custom-search");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("large");
    draw(cx, window);
    assert!(at(cx, "std-custom-hit Washer").is_none(), "it has no Large");
    click(cx, "std-custom-hit Part Studio 1");
    assert!(at(cx, "std-custom-hit Part Studio 1").is_none(), "the hits close");
    click(cx, "std-custom-search");
    click(cx, "std-custom-hit Part Studio 1");
    let (name, slot, inputs) = picked(cx);
    assert_eq!((name.as_str(), inputs.len()), ("Part Studio 1", 1));
    let noshape_model::configuration::ConfigInputKind::List { options, .. } = &inputs[0].kind else { panic!("Size is a list") };
    let large = noshape_model::configuration::ConfigValues([(inputs[0].id.clone(), options[1].id.clone())].into());
    let before = cx.update(|cx| {
        view.update(cx, |v, cx| {
            assert!(v.ui.insert_cfg_selects.contains_key(&(slot, inputs[0].id.clone())), "Size shows");
            v.ui.insert_config.insert(slot, large.clone());
            cx.notify();
            v.assembly(cx).unwrap().instances.len()
        })
    });
    draw(cx, window);
    let instances = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.clone());
    click(cx, "std-custom-insert");
    assert_eq!(instances(cx).len(), before, "Insert waits for the preview");
    click(cx, "std-custom-preview");
    click(cx, "std-custom-insert");
    let new = instances(cx)[before..].to_vec();
    let [noshape_model::assembly::InstanceSource::External { key, body: Some(body), config }] = &new.iter().map(|i| i.source.clone()).collect::<Vec<_>>()[..] else { panic!("{new:?}") };
    assert_eq!((key, body, config), (&block.key, &block.part, &large));
    let id = new[0].id;
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.placing.is_none() && v.insert_open, "it stays where it came in, and Insert open");
        assert_eq!(v.selected, [id]);
    });
    assert_eq!(new[0].placement, Default::default(), "at the Origin");

    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            v.toggle_insert(w, cx);
            v.ui.insert_source = 2;
            v.ui.std.custom.on = Some(true);
            v.ui.std.custom.take(Some(library));
            assert!(v.insert_open);
        })
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(picked(cx).0, "Washer", "opened again, on the first content");
    click(cx, "std-custom-insert");
    assert_eq!(instances(cx).len(), before + 2, "content without a configuration needs no preview");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();

    let labels = cx.update(|cx| {
        let entries = view.read(cx).instance_menu(id, false, cx);
        entries.iter().filter_map(|e| if let super::behaviors::MenuEntry::Item { label, .. } = e { Some(label.clone()) } else { None }).collect::<Vec<_>>()
    });
    assert!(labels.iter().any(|l| l == "Edit standard content instance…"), "{labels:?}");
    assert!(!labels.iter().any(|l| l == "Change configuration…"), "{labels:?}");
    let edit = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| v.edit_own_standard(id, cx)));
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            assert_eq!(v.own_standard_edit_text(cx).unwrap().last().unwrap(), "Update");
            v.ui.std.custom.all_configured().next().unwrap().slot
        })
    };
    let config = |cx: &mut TestAppContext| match &instances(cx).iter().find(|i| i.id == id).unwrap().source {
        noshape_model::assembly::InstanceSource::External { config, .. } => config.clone(),
        other => panic!("{other:?}"),
    };
    let editing = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.std.custom.editing.is_some());
    let slot = edit(cx);
    click(cx, "std-update");
    assert!(editing(cx) && config(cx) == large, "nothing to update yet");
    let small = noshape_model::configuration::ConfigValues([(inputs[0].id.clone(), options[0].id.clone())].into());
    let choose = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.ui.insert_config.insert(slot, small.clone());
            cx.notify();
        }));
        draw(cx, window);
    };
    choose(cx);
    click(cx, "std-edit-close");
    assert!(!editing(cx));
    assert_eq!(config(cx), large, "closed without Update, it stays as it was");
    edit(cx);
    choose(cx);
    click(cx, "std-update");
    assert_eq!(config(cx), small);
    click(cx, "std-edit-ok");
    assert!(!editing(cx));
    assert_eq!(config(cx), small);
}

/// The user's own library: "Loading…" until it is read, a long list of hits with its scroll bar and the names inside the
/// rows' fills, and an Insert that waits for its preview without a hand or a light.
#[gpui::test]
fn custom_standard_content_says_what_waits_and_what_scrolls(cx: &mut TestAppContext) {
    use gpui_kit::Styled as _;
    const TEST: &str = "custom_standard_content_says_what_waits_and_what_scrolls";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let new = noshape_ui::floating();
    let (_, mut library) = own_library(cx, "std-waits-src");
    let configured = library.types[0].content[0].clone();
    const LONG: &str = "Bolt with a name that is a good deal longer than the row it stands in";
    let plain = noshape_ops::standard_library::StandardItem { name: LONG.into(), configuration: Default::default(), ..configured.clone() };
    library.types[0].content = (0..12).map(|i| noshape_ops::standard_library::StandardItem { key: format!("{}{i}", plain.key), name: if i == 0 { LONG.into() } else { format!("{LONG} {i}") }, ..plain.clone() }).collect();
    library.types[0].content.insert(0, configured);
    let path = two_parts_document(cx, "std-waits", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| gpui_kit::component::Theme::set_scrollbar_mode(gpui_kit::component::scroll::ScrollbarMode::Always, cx));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
            v.ui.insert_source = 2;
            v.ui.std.custom.on = Some(true);
            v.ui.std.custom.library = None;
        });
        w.draw(cx).clear(cx);
    })
    .unwrap();
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(cx.debug_bounds("std-custom-loading").is_some(), "still being read");
    cx.update(|_, cx| view.update(cx, |v, cx| {
        v.ui.std.custom.take(None);
        cx.notify();
    }));
    draw(&mut cx, window);
    assert!(cx.debug_bounds("std-custom-loading").is_none() && cx.debug_bounds("std-custom-none").is_some(), "read, and there is none");
    cx.run_until_parked();
    cx.update(|_, cx| view.update(cx, |v, cx| {
        v.ui.std.custom.take(Some(library));
        cx.notify();
    }));
    draw(&mut cx, window);

    let fill = |cx: &mut gpui_kit::VisualTestContext, pointed: bool| {
        let button = cx.debug_bounds("std-custom-insert").unwrap();
        let to = if pointed { button.center() } else { button.center() - gpui_kit::point(px(0.), px(200.)) };
        cx.simulate_mouse_move(to, None, gpui_kit::Modifiers::default());
        draw(cx, window);
        cx.update(|w, _| {
            let at = button.scale(w.scale_factor());
            let fills: Vec<String> = w.painted_quads().iter().filter(|q| q.bounds == at).map(|q| format!("{:?}", q.background)).collect();
            assert!(!fills.is_empty(), "the button is painted");
            fills
        })
    };
    assert_eq!(fill(&mut cx, false), fill(&mut cx, true), "configured content waits for its preview: no light");
    let [mut on, mut off] = [true, false].map(|on| AssemblyView::std_button("std-update", "Update", on));
    assert!(on.style().mouse_cursor.is_some() && off.style().mouse_cursor.is_none(), "no hand");
    let (lit, grey) = (on.style().text.color, off.style().text.color);
    let like = super::panels::input_button("other".into(), "Other", 80., false).style().text.color;
    if new {
        assert!(grey == like && grey != lit && off.style().opacity.is_none(), "greyed as Generate preview");
    } else {
        assert!(grey == lit && off.style().opacity == Some(0.4), "faded as it was");
    }

    let search = cx.debug_bounds("std-custom-search").unwrap().center();
    cx.simulate_click(search, gpui_kit::Modifiers::default());
    cx.simulate_input("bolt");
    draw(&mut cx, window);
    draw(&mut cx, window);
    let list = cx.debug_bounds("std-custom-hits").expect("the hits show");
    let thin_bars = |w: &mut gpui_kit::Window, _: &mut gpui_kit::App| {
        let (scale, list) = (w.scale_factor(), list.scale(w.scale_factor()));
        w.painted_quads().iter().filter(|q| q.bounds.size.width <= px(8.5).scale(scale) && q.bounds.size.height >= px(40.).scale(scale) && list.contains(&q.bounds.center())).count()
    };
    let mut bars = cx.update(thin_bars);
    // The bar fades in, by the real clock.
    for _ in 0..50 {
        if bars > 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        draw(&mut cx, window);
        bars = cx.update(thin_bars);
    }
    assert_eq!(bars > 0, new, "the thin bar of the other lists: {bars}");
    let hit: &'static str = Box::leak(format!("std-custom-hit {LONG}").into_boxed_str());
    let (row, name) = (cx.debug_bounds(hit).unwrap(), cx.debug_bounds("std-custom-hit-name").unwrap());
    let room = if new { px(noshape_ui::t().row.side) + noshape_ui::text_inset() } else { px(8.) };
    assert!((row.right() - name.right() - room).abs() < px(0.6), "{name:?} in {row:?}, {room:?} free at its end");

    cx.simulate_click(row.center(), gpui_kit::Modifiers::default());
    draw(&mut cx, window);
    assert!(cx.debug_bounds(hit).is_none(), "picked");
    assert_ne!(fill(&mut cx, false), fill(&mut cx, true), "content without a configuration is ready: Insert lights up");
}

/// Edit standard content on the user's own content (live hm1231-asm-mystd11, -mystd12, -mystd13): Update applies and
/// the dialog stays; the ✓ waits for Update and keeps it as one step; the ✕ takes it back and leaves no Redo; Undo has
/// only the Update to take back. The same part from Other documents is an ordinary linked part.
#[gpui::test]
fn own_standard_content_is_updated_kept_and_taken_back(cx: &mut TestAppContext) {
    use noshape_model::assembly::InstanceSource;
    use noshape_model::configuration::{ConfigInputKind, ConfigValues};
    let (_, library) = own_library(cx, "std-own-edit-src");
    let item = library.types[0].content[0].clone();
    let path = two_parts_document(cx, "std-own-edit", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    let ids = cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.ui.std.custom.take(Some(library));
            v.assembly(cx).unwrap().instances.len()
        })
    });
    for own in [true, false] {
        let pick = crate::assembly_view::panels::ExternalPick { key: item.key.clone(), only: Some(item.part.clone()), config: Default::default(), studio_name: item.name.clone(), library_content: own };
        cx.update(|cx| view.update(cx, |v, cx| v.insert_external_then(pick, |_, _, _| {}, cx)));
        cx.run_until_parked();
    }
    let doc = cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.end_insert_step(cx);
            v.doc.clone()
        })
    });
    draw(cx, window);
    let instances = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.clone());
    let [own, linked] = instances(cx)[ids..].iter().map(|i| i.id).collect::<Vec<_>>()[..] else { panic!("two came in") };
    let labels = |cx: &mut TestAppContext, id| -> Vec<String> {
        cx.update(|cx| view.read(cx).instance_menu(id, false, cx).into_iter().filter_map(|e| if let super::behaviors::MenuEntry::Item { label, .. } = e { Some(label) } else { None }).collect())
    };
    let has = |menu: &[String], l: &str| menu.iter().any(|m| m == l);
    let (mine, others) = (labels(cx, own), labels(cx, linked));
    for l in ["Where used…", "Update linked document…", "Edit in context", "Add mate connector to instance origin…"] {
        assert_eq!((has(&mine, l), has(&others, l)), (false, true), "{l}: {mine:?} {others:?}");
    }
    assert!(!mine.iter().any(|l| l.starts_with("Create Drawing of")) && others.iter().any(|l| l.starts_with("Create Drawing of")), "{mine:?} {others:?}");
    assert_eq!((has(&mine, "Edit standard content instance…"), has(&others, "Edit standard content instance…")), (true, false));
    assert!(has(&mine, "Open linked document") && has(&mine, "Replace instances…") && has(&mine, "Delete"), "{mine:?}");

    let click = |cx: &mut TestAppContext, what: &'static str| {
        let to = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(what).unwrap_or_else(|| panic!("{what} shows")).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(to, gpui_kit::Modifiers::default());
        cx.run_until_parked();
        draw(cx, window);
    };
    let config = |cx: &mut TestAppContext| match &instances(cx).iter().find(|i| i.id == own).unwrap().source {
        InstanceSource::External { config, .. } => config.clone(),
        other => panic!("{other:?}"),
    };
    let editing = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.std.custom.editing.is_some());
    let undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).history_state(cx));
    let held = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).std_undo(false, cx));
    let open_on_large = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| v.edit_own_standard(own, cx)));
        draw(cx, window);
        assert_eq!((undo(cx), held(cx)), ((false, false), true), "nothing to undo as it opens");
        let large = cx.update(|cx| {
            view.update(cx, |v, cx| {
                let text = v.own_standard_edit_text(cx).unwrap();
                assert!(!text.iter().any(|t| t == "Type"), "a document's only content has no Type: {text:?}");
                let configured = v.ui.std.custom.all_configured().next().unwrap().clone();
                let ConfigInputKind::List { options, .. } = &configured.inputs[0].kind else { panic!("Size is a list") };
                let large = ConfigValues([(configured.inputs[0].id.clone(), options[1].id.clone())].into());
                v.ui.insert_config.insert(configured.slot, large.clone());
                cx.notify();
                large
            })
        });
        draw(cx, window);
        large
    };
    let first = config(cx);
    let large = open_on_large(cx);
    click(cx, "std-edit-ok");
    assert!(editing(cx) && config(cx) == first, "the ✓ waits for Update");
    let short = labels(cx, own);
    assert!(has(&short, "Properties…") && has(&short, "Isolate…") && has(&short, "Zoom to selection"), "{short:?}");
    for l in ["Delete", "Replace instances…", "Edit standard content instance…", "Open linked document", "Suppress"] {
        assert!(!has(&short, l), "{l} while it is edited: {short:?}");
    }
    click(cx, "std-update");
    assert!(editing(cx) && config(cx) == large, "Update applies, and the dialog stays");
    assert_eq!((undo(cx), held(cx)), ((true, false), false), "Undo has the Update");
    click(cx, "std-edit-close");
    assert!(!editing(cx) && config(cx) == first, "the ✕ takes the Update back");
    assert!(!cx.update(|cx| doc.read(cx).can_redo()), "with no Redo");

    open_on_large(cx);
    click(cx, "std-update");
    click(cx, "std-edit-ok");
    assert!(!editing(cx) && config(cx) == large, "the ✓ keeps it");
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    assert_eq!((config(cx), instances(cx).len()), (first, ids + 2), "one step");
    cx.update(|cx| doc.update(cx, |d, cx| d.redo(cx)));
    assert_eq!(config(cx), large);
}

/// Edit standard content on one of Onshape's own components (live hm1231-asm-stdupd2): it opens with a pale ✓, Update
/// applies and the dialog stays, the ✓ keeps it as one step; Escape (the instance's menu open or not) and the ✕ take it back
/// with no Redo.
#[gpui::test]
fn onshapes_standard_content_is_updated_kept_and_taken_back(cx: &mut TestAppContext) {
    use noshape_model::assembly::standard::{CATALOGUE, StandardSpec};
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    let path = two_parts_document(cx, "std-edit-stays", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    let nut = CATALOGUE.iter().find(|c| c.name.starts_with("Hex nut") && c.name.ends_with("ISO 4032")).expect("ISO 4032 in the catalogue");
    let mut before = StandardSpec::new(nut);
    before.set_size("M10");
    let (id, doc) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let ids = v.edit_insert("Insert", cx, |a| noshape_ops::assembly::insert_standard(a, &before, &[], false, noshape_ops::assembly::Stack::Plain));
            v.end_insert_step(cx);
            (ids.unwrap()[0], v.doc.clone())
        })
    });
    draw(cx, window);
    // What the dialog lets through reaches the document, as in the app's window.
    cx.update(|cx| {
        let (undone, redone) = (doc.clone(), doc.clone());
        cx.on_action(move |_: &crate::actions::Undo, cx| { undone.update(cx, |d, cx| d.undo(cx)); });
        cx.on_action(move |_: &crate::actions::Redo, cx| { redone.update(cx, |d, cx| d.redo(cx)); });
    });
    let size = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instance(id).unwrap().source.standard().unwrap().size.clone());
    let editing = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.std.editing.is_some());
    let undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).history_state(cx));
    let click = |cx: &mut TestAppContext, what: &'static str| {
        let to = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(what).unwrap_or_else(|| panic!("{what} shows")).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(to, gpui_kit::Modifiers::default());
        cx.run_until_parked();
        draw(cx, window);
    };
    // (The right click also puts the keyboard on the assembly.)
    let menu = |cx: &mut TestAppContext, row: &'static str| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(row).expect("the nut's row").center();
        vcx.simulate_mouse_down(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::default());
        vcx.simulate_mouse_up(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    let nothing_undone = |cx: &mut TestAppContext, when: &str| {
        let was = (size(cx), cx.update(|cx| (doc.read(cx).can_undo(), doc.read(cx).can_redo())));
        for key in ["secondary-z", "ctrl-y"] {
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(key);
            cx.run_until_parked();
            draw(cx, window);
            let now = (size(cx), cx.update(|cx| (doc.read(cx).can_undo(), doc.read(cx).can_redo())));
            assert_eq!((editing(cx), &now), (true, &was), "{key} {when} leaves the document's own steps");
        }
    };
    let updated_to = |cx: &mut TestAppContext, new: &str| {
        let old = size(cx);
        menu(cx, if old == "M10" { "inst-row Hex nut grade A & B M10x1.5 <1>" } else { "inst-row Hex nut grade A & B M12x1.75 <1>" });
        let open = cx.update(|cx| crate::os_menu::open_menu(cx)).expect("the row's menu");
        assert!(cx.update_window(window, |_, w, cx| open.update(cx, |m, cx| m.choose("Edit standard content instance…", w, cx))).unwrap());
        cx.run_until_parked();
        draw(cx, window);
        nothing_undone(cx, "as it opens");
        click(cx, "std-edit-ok");
        assert_eq!((editing(cx), undo(cx)), (true, (false, false)), "the ✓ waits for Update, and nothing to undo as it opens");
        cx.update(|cx| view.update(cx, |v, cx| v.std_pick_size(new, cx)));
        draw(cx, window);
        nothing_undone(cx, "after a size picked");
        click(cx, "std-edit-ok");
        assert_eq!((editing(cx), undo(cx), size(cx)), (true, (false, false), old), "a size picked waits for Update");
        click(cx, "std-update");
        assert_eq!((editing(cx), undo(cx), size(cx).as_str()), (true, (true, false), new), "Update applies, and the dialog stays");
    };

    updated_to(cx, "M12");
    for (picked, stays) in [("M16", true), ("M12", false)] {
        cx.update(|cx| view.update(cx, |v, cx| v.std_pick_size(picked, cx)));
        draw(cx, window);
        click(cx, "std-edit-ok");
        assert_eq!((editing(cx), size(cx).as_str()), (stays, "M12"), "{picked} picked: the ✓ keeps what Update did, never a size it has not");
    }
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    assert_eq!(size(cx), "M10", "one step");
    cx.update(|cx| doc.update(cx, |d, cx| d.redo(cx)));
    assert_eq!(size(cx), "M12");

    for by in ["escape", "escape over its menu", "the ✕"] {
        updated_to(cx, "M10");
        if by == "escape over its menu" {
            menu(cx, "inst-row Hex nut grade A & B M10x1.5 <1>");
            let labels = cx.update(|cx| crate::os_menu::open_labels(cx));
            assert!(labels.iter().any(|l| l == "Isolate…") && !labels.iter().any(|l| l == "Delete"), "{labels:?}");
        }
        if by == "the ✕" {
            click(cx, "std-edit-close");
        } else {
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
            cx.run_until_parked();
            draw(cx, window);
        }
        assert_eq!((editing(cx), size(cx).as_str()), (false, "M12"), "{by} takes the Update back");
        assert!(cx.update(|cx| crate::os_menu::open_labels(cx)).is_empty(), "no menu stays");
        assert_eq!(undo(cx), (true, false), "{by}: Undo is the size change kept before, with no Redo");
    }
}

/// The same for another document's configured Assembly: its inputs under its row in the Assemblies tab, inserted with the
/// values picked there (here "Lite", without its second part), in the default ones before.
#[gpui::test]
fn another_documents_assembly_comes_in_the_configuration_picked(cx: &mut TestAppContext) {
    let mut lite = String::new();
    let src = two_parts_document(cx, "ins-other-asm-config-src", |ctx| {
        let input = call(ctx, "config_add_input", json!({ "tab": "Assembly 1", "kind": "list", "name": "Kind" }))["input"].clone();
        lite = call(ctx, "config_add_option", json!({ "tab": "Assembly 1", "input": input, "name": "Lite" }))["option"].as_str().unwrap().to_string();
        let instances = call(ctx, "assembly_list", json!({ "tab": "Assembly 1" }))["instances"].clone();
        call(ctx, "config_configure", json!({ "tab": "Assembly 1", "instance": instances[1]["id"], "param": "suppressed", "input": input }));
        call(ctx, "config_set_value", json!({ "tab": "Assembly 1", "instance": instances[1]["id"], "param": "suppressed", "configuration": "Lite", "value": true }));
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let path = two_parts_document(cx, "ins-other-asm-config", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
            v.ui.insert_source = 1;
            v.ui.insert_tab = 1;
            v.pick_other_document(src.clone(), cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let (slot, input) = cx.update(|cx| {
        let v = view.read(cx);
        let c = v.ui.insert_other_doc.as_ref().unwrap().configured.first().expect("Assembly 1 is configured");
        assert_eq!((c.name.as_str(), c.inputs.len()), ("Assembly 1", 1));
        assert!(v.ui.insert_cfg_selects.contains_key(&(c.slot, c.inputs[0].id.clone())), "its input shows under the row");
        (c.slot, c.inputs[0].id.clone())
    });
    let picked = noshape_model::configuration::ConfigValues([(input, lite)].into());
    for (config, parts) in [(noshape_model::configuration::ConfigValues::default(), 2), (picked, 1)] {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.ui.insert_config.insert(slot, config.clone());
            cx.notify();
        }));
        draw(cx, window);
        let before = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.len());
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let row = vcx.debug_bounds("ins-other-row Assembly 1").expect("Assembly 1 listed").center();
        vcx.simulate_click(row, gpui_kit::Modifiers::default());
        let new = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances[before..].iter().map(|i| (i.id, i.source.clone())).collect::<Vec<_>>());
        let [(id, noshape_model::assembly::InstanceSource::External { config: got, body: None, .. })] = &new[..] else { panic!("one subassembly: {new:?}") };
        assert_eq!(*got, config);
        let of_it = |v: &AssemblyView| v.result.occurrences.iter().filter(|o| o.path.first() == Some(id)).count();
        super::feel_tests::wait_until(cx, window, &view, |v, _| of_it(v) > 0);
        assert_eq!(cx.update(|cx| of_it(view.read(cx))), parts, "parts of it in {config:?}");
    }
}

/// Live hm1228-asm-linkedsub-used: another document's assembly has Where used… after Export… in the list's menu, by the
/// assembly's name and in this window; nothing is said and nothing is there to undo.
#[gpui::test]
fn another_documents_assembly_has_where_used(cx: &mut TestAppContext) {
    let src = two_parts_document(cx, "linked-used-src", |ctx| {
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let path = two_parts_document(cx, "linked-used", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Assembly 1", "document": src.to_str().unwrap(), "version": "V1" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let got: std::rc::Rc<std::cell::RefCell<Vec<String>>> = Default::default();
    let g = got.clone();
    let _sub = cx.update(|cx| {
        cx.subscribe(&view, move |_, ev: &super::AssemblyViewEvent, _| {
            if let super::AssemblyViewEvent::WhereUsedLinked(of, name) = ev {
                g.borrow_mut().push(format!("{name} of {}", of.path.parent().unwrap().file_name().unwrap().to_string_lossy()));
            }
        })
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = instance(v, "Assembly 1 <1>", cx);
            let menu = v.instance_menu(id, false, cx);
            let items: Vec<_> = menu.iter().filter_map(|e| match e {
                super::behaviors::MenuEntry::Item { label, act, .. } => Some((label.as_str(), act.clone())),
                _ => None,
            }).collect();
            let at = items.iter().position(|(l, _)| *l == "Export…").expect("Export…");
            assert_eq!(items.get(at + 1).map(|(l, _)| *l), Some("Where used…"));
            items[at + 1].1.clone()(v, w, cx);
            assert!(v.message.is_none());
        })
    })
    .unwrap();
    cx.run_until_parked();
    let folder = src.parent().unwrap().file_name().unwrap().to_string_lossy();
    assert_eq!(*got.borrow(), [format!("Assembly 1 of {folder}")]);
}

/// Live hm1229-asm-linkedsub-rows2: Properties… of another document's assembly, the first row of the list's menu: Name
/// greyed, the rest saved into the version it uses, shown by its other instance at once; nothing said, nothing to undo.
#[gpui::test]
fn another_documents_assembly_shows_and_saves_its_versions_properties(cx: &mut TestAppContext) {
    let src = two_parts_document(cx, "linked-asm-props-src", |ctx| {
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let path = two_parts_document(cx, "linked-asm-props", |ctx| {
        for _ in 0..2 {
            call(ctx, "assembly_insert", json!({ "source": "Assembly 1", "document": src.to_str().unwrap(), "version": "V1" }));
        }
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let steps = undo(cx);
    let open = |cx: &mut TestAppContext, name: &str| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let id = instance(v, name, cx);
                let menu = v.instance_menu(id, false, cx);
                let Some(super::behaviors::MenuEntry::Item { label, act, .. }) = menu.into_iter().next() else { panic!("a first row") };
                assert_eq!(label, "Properties…");
                act(v, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        crate::properties_dialog::open_form().expect("Properties…")
    };
    let form = open(cx, "Assembly 1 <1>");
    assert_eq!(cx.update(|cx| form.read(cx).values(cx)).name, "Assembly 1");
    for (field, text) in [("Description", "Gearbox"), ("Part number", "GB-1")] {
        cx.update_window(window, |_, w, cx| form.update(cx, |f, cx| f.focus_field(field, w, cx))).unwrap();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_input(text);
    }
    let typed = cx.update(|cx| form.read(cx).values(cx));
    assert_eq!((typed.description.as_str(), typed.part_number.as_str()), ("Gearbox", "GB-1"), "typed into the form");
    cx.update_window(window, |_, w, cx| form.update(cx, |f, cx| f.press_save(true, w, cx))).unwrap();
    let saved = |v: &AssemblyView| v.result.node(&[v.result.occurrences.iter().find(|o| o.path.len() > 1).unwrap().path[0]]).and_then(|n| n.linked.as_ref()).is_some_and(|l| l.1.properties.part_number.as_deref() == Some("GB-1"));
    super::feel_tests::wait_until(cx, window, &view, |v, _| saved(v));
    assert!(cx.update(|cx| view.read(cx).message.is_none()));
    assert_eq!(undo(cx), steps);
    let form = open(cx, "Assembly 1 <2>");
    let v = cx.update(|cx| form.read(cx).values(cx));
    assert_eq!((v.name.as_str(), v.description.as_str(), v.part_number.as_str()), ("Assembly 1", "Gearbox", "GB-1"));
}

/// Live hm1227-asm-insert-otherdoc-config: Change configuration… of another document's part opens on the values it has,
/// under that document's name and version, with the parts below; its ▾ Reset to default and ✓ bring the default.
#[gpui::test]
fn another_documents_part_changes_its_configuration(cx: &mut TestAppContext) {
    let src = two_parts_document(cx, "cfg-other-src", |ctx| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "variable", "name": "d", "value": "10 mm", "range": ["1 mm", "100 mm"] }));
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let path = two_parts_document(cx, "cfg-other", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1", "document": src.to_str().unwrap(), "version": "V1", "configuration": { "Size": "Large" } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let name = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().find(|i| i.source.external_key().is_some()).expect("the other document's part").name.clone());
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("inst-row {name}").leak()).expect("its row").center();
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(row, None, gpui_kit::Modifiers::default());
    for _ in 0..40 {
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    assert_eq!(crate::ui_script::shown_tooltip(), Some(format!("{name} Size Large d 10 mm")));
    let top = cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let top = v.assembly(cx).unwrap().instances.iter().find(|i| i.source.external_key().is_some()).unwrap().id;
            v.open_config(top, w, cx);
            top
        })
    })
    .unwrap();
    draw(cx, window);
    cx.run_until_parked();
    let text = cx.update(|cx| view.read(cx).config_panel_text(cx).expect("Change configuration is open"));
    let shown = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).instance_configuration_shown(top, cx));
    use crate::assembly_flyout::FlyRow;
    let rows = |size: &str, d: &str| [FlyRow::Value("Size".into(), size.into()), FlyRow::Value("d".into(), d.into())];
    assert_eq!(shown(cx), rows("Large", "10 mm"), "its row's tooltip: every input, those at their default too");
    assert_eq!(text[1..], ["V1", "Part Studio 1", "Size", "Large", "d", "10 mm", "Part 1", "Part 2", "Sketch 1"].map(String::from), "{text:?}");
    // ▾ Reset to default, with a value typed and not yet committed.
    let set = |cx: &mut TestAppContext, text: &str| {
        cx.update_window(window, |_, w, cx| {
            let field = view.read(cx).config_panel.as_ref().unwrap().texts[0].1.clone();
            field.update(cx, |st, cx| st.set_value(text.to_string(), w, cx));
        })
        .unwrap();
    };
    set(cx, "25");
    let reset = |cx: &mut TestAppContext| {
        draw(cx, window);
        let caret = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("cfg-values-caret").expect("the button's caret").center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(caret, gpui_kit::Modifiers::none());
        draw(cx, window);
        let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("menu:Reset to default").expect("the caret's menu").center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row, gpui_kit::Modifiers::none());
        draw(cx, window);
        cx.update(|cx| view.read(cx).ui.cfg_toast.clone())
    };
    assert_eq!(reset(cx).as_deref(), Some("Configuration parameters matched to default value."));
    let text = cx.update(|cx| view.read(cx).config_panel_text(cx).unwrap());
    assert_eq!(text[3..7], ["Size", "Default", "d", "10 mm"].map(String::from), "{text:?}");
    assert_eq!(reset(cx).as_deref(), Some("Configuration parameters already match default value."));
    cx.update(|cx| assert!(view.read(cx).ui.insert_config.is_empty(), "what Insert has picked is untouched"));
    // ✓ gives a typed number the workspace's unit.
    set(cx, "25");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.selected = vec![top];
            v.apply_config(cx);
            assert!(v.selected.is_empty(), "a changed configuration leaves nothing selected");
        })
    });
    cx.run_until_parked();
    let config = cx.update(|cx| match &view.read(cx).assembly(cx).unwrap().instance(top).unwrap().source {
        noshape_model::assembly::InstanceSource::External { config, .. } => config.clone(),
        other => panic!("{other:?}"),
    });
    let (inputs, _) = cx.update(|cx| {
        let v = view.read(cx);
        v.source_configuration(&v.assembly(cx).unwrap().instance(top).unwrap().source.clone(), cx)
    });
    assert_eq!(config.0.get(&inputs[1].id).map(String::as_str), Some("25 mm"));
    assert_eq!(shown(cx), rows("Default", "25 mm"));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selected = vec![top];
            v.open_config(top, w, cx);
            v.cancel_config(cx);
            assert_eq!(v.selected, [top], "Cancel keeps the selection");
            v.open_config(top, w, cx);
            v.apply_config(cx);
            assert!(v.selected.is_empty(), "✓ without a change clears it too");
        })
    })
    .unwrap();
}

/// Live parity-open-1120 ob (ASM-INSERT-RELEASED-ITEMS, INSERT-OTHER-DOC-GRAPH-MARKS): an opened other document's
/// Part Studios open with their parts under the Parts / Sketches / rigid row; ▲ View released items lists its released
/// parts as "name [part number] (revision)" and drops obsoleted revisions ("No Part Studios found." once none is left);
/// the Version graph closes it and marks the released version with a ▲.
#[gpui::test]
fn an_other_documents_released_items_leave_out_obsoleted_revisions(cx: &mut TestAppContext) {
    // (The release log as release_create / release_obsolete write it: those ops need the company's managed workflows,
    // a process-wide setting other tests here read off.)
    let mut released_config = noshape_model::configuration::ConfigValues::default();
    let src = two_parts_document(cx, "ins-other-released-src", |ctx| {
        use noshape_model::release::{ItemKind, Package, PackageKind, ReleaseItem, ReleaseLog};
        let size = call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }))["input"].as_str().unwrap().to_string();
        let large = call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }))["option"].as_str().unwrap().to_string();
        released_config.0.insert(size, large);
        let version = call(ctx, "history_create_version", json!({ "name": "R1" }));
        let od = ctx.doc(None).unwrap();
        let version = od.session.store.list_versions().unwrap().into_iter().find(|v| v.name == "R1").unwrap_or_else(|| panic!("R1: {version}")).id.to_string();
        let tab = noshape_ops::doc::find_tab(&od.session.doc, "Part Studio 1").unwrap();
        let extrude = match &od.session.doc.tab(tab).unwrap().content {
            noshape_model::TabContent::PartStudio(s) => s.features.last().unwrap().id,
            _ => unreachable!(),
        };
        let item = |i: u32, pn: &str| ReleaseItem { tab, part: Some(noshape_model::reference::BodyId { feature: extrude, index: i }), name: format!("Part {}", i + 1), kind: ItemKind::Part, part_number: pn.into(), revision: "A".into(), not_revision_managed: false, reverted: false, config: released_config.clone(), document: None };
        let package = |id: u64, kind: PackageKind, version: Option<String>, items: Vec<ReleaseItem>| Package { id, kind, name: format!("R{id}"), notes: String::new(), created: 0, version, items, re_releasable: false, approvers: Vec::new(), observers: Vec::new(), state: None, decided_by: None, comments: Vec::new() };
        let mut log = ReleaseLog::default();
        log.packages.push(package(1, PackageKind::Release, Some(version), vec![item(0, "OBS-PN-1"), item(1, "OBS-PN-2")]));
        log.packages.push(package(2, PackageKind::Obsoletion, None, vec![item(1, "OBS-PN-2")]));
        noshape_ops::release::save_log(&mut od.session, &log).unwrap();
    });
    let path = two_parts_document(cx, "ins-other-released", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
            v.ui.insert_source = 1;
            v.pick_other_document(src.clone(), cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.run_until_parked();
    draw(cx, window);
    let shown = |cx: &mut TestAppContext, id: String| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id.leak()).is_some();
    assert!(["ins-other-f-parts", "ins-other-f-sketch", "ins-other-rigid"].iter().all(|id| shown(cx, id.to_string())), "the filter row");
    assert!(shown(cx, "ins-other-row Part 1".into()) && shown(cx, "ins-other-row Part 2".into()), "Part Studio 1 open, its parts listed");
    let listed = |cx: &mut TestAppContext, name: &str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("ins-other-released {name}").leak()).is_some();
    assert!(!listed(cx, "Part 1"), "the tree until ▲");
    let click = |cx: &mut TestAppContext, id: &'static str| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} shown")).center();
        vcx.simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    click(cx, "ins-other-released");
    let released = cx.update(|cx| view.read(cx).ui.insert_other_doc.as_ref().unwrap().released.iter().map(|r| (r.name.clone(), r.part_number.clone(), r.revision.clone())).collect::<Vec<_>>());
    assert_eq!(released, vec![("Part 1".to_string(), "OBS-PN-1".to_string(), "A".to_string())], "Part 2's obsoleted revision left out");
    assert!(listed(cx, "Part 1") && !listed(cx, "Part 2"));
    assert!(shown(cx, "ins-inserted".into()), "Inserted: 0 under the list");
    click(cx, "ins-other-graph");
    assert!(!listed(cx, "Part 1"), "the Version graph instead");
    // (Live parity-open-1120 ob-pre-2: no "Inserted: 0" under the graph; Start on a root tick.)
    assert!(!shown(cx, "ins-inserted".into()) && shown(cx, "ins-other-root".into()));
    let graph = cx.update(|cx| view.read(cx).ui.insert_other_doc.as_ref().map(|d| d.versions.iter().map(|v| v.label.clone()).zip(d.marks.clone()).collect::<Vec<_>>()).unwrap());
    assert_eq!(graph, vec![("R1".to_string(), 1), ("Start".to_string(), 0)], "R1 on a release ▲");
    assert!(shown(cx, "ins-other-v-0".into()));
    // Its row inserts the configuration it was released in.
    click(cx, "ins-other-released");
    click(cx, "ins-other-released Part 1");
    cx.run_until_parked();
    let source = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().map(|i| i.source.clone()).find(|s| s.external_key().is_some()));
    let Some(noshape_model::assembly::InstanceSource::External { config, .. }) = source else { panic!("the released part inserted: {source:?}") };
    assert_eq!(config, released_config);
}

/// Live2 hm1222-grprow: the new group's row has no line under it, and its name is red until the first instance is picked.
#[gpui::test]
fn a_new_groups_row_is_red_until_the_first_pick_and_has_no_line(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "group-new-row", |_| {});
    let (window, view) = open_assembly_with_front(cx, &path);
    let shown = |cx: &mut TestAppContext| {
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        ["group-new empty", "group-new", "related-line"].map(|id| vcx.debug_bounds(id).is_some())
    };
    cx.update(|cx| view.update(cx, |v, cx| v.open_group(None, vec![], vec![], cx)));
    assert_eq!(shown(cx), [true, false, false], "nothing picked");
    cx.update(|cx| view.update(cx, |v, cx| {
        let one = instance(v, "Part 1 <1>", cx);
        v.open_group(None, vec![one], vec![], cx);
    }));
    assert_eq!(shown(cx), [false, true, false], "one picked");
}

/// Live2 asm-dialogs-1119 grp / gok: Group on a fixed part and a part Revolute-mated to it shows the mate's error as the
/// dialog opens (not only after ✓), and ✓ clears the selection.
#[gpui::test]
fn the_group_dialog_shows_its_errors_as_it_opens_and_ok_clears_the_selection(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "group-preview", |ctx| {
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    let settle = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        draw(cx, window);
    };
    let mate_error = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.mates.first().and_then(|m| m.message.clone()));
    assert_eq!(mate_error(cx), None, "Revolute 1 solves");
    cx.update(|cx| view.update(cx, |v, cx| {
        let ids = vec![instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx)];
        v.selected = ids.clone();
        v.open_group(None, ids, vec![], cx);
    }));
    settle(cx);
    assert_eq!(mate_error(cx).as_deref(), Some("Mate cannot be added between member of same group."), "the error as the dialog opens");
    // Live2 recheck-1119 (4): the new group's own row red bold with its "!" while the dialog is open.
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("group-new error").is_some(), "Group 1's row in error (grey: {})", vcx.debug_bounds("group-new").is_some());
    // Live asm41-hinge-then-group s16-s17: the dialog's title red with ✓ on, the Group's row red, Revolute 1 OK in REST.
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx));
    let row = |st: &serde_json::Value, name: &str| st["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == name).map(|r| r["state"].clone());
    let st = state(cx);
    assert_eq!((st["dialog"]["titleState"].as_str(), st["dialog"]["ok"].as_str()), (Some("error"), Some("enabled")), "{}", st["dialog"]);
    assert_eq!(row(&st, "Group 1"), Some(json!("error")), "the open group's row");
    cx.update(|cx| view.update(cx, |v, cx| v.accept_group(cx)));
    settle(cx);
    let st = state(cx);
    assert_eq!(row(&st, "Group 1"), Some(json!("error")), "the group's row");
    assert_eq!(row(&st, "Revolute 1"), Some(json!("error")), "the mate's row");
    assert_eq!(st["assembly"]["mates"][0]["status"], "OK", "{}", st["assembly"]["mates"]);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.selected.is_empty(), "✓ clears the selection");
        assert_eq!(v.assembly(cx).unwrap().groups.len(), 1, "Group 1 made");
    });
    assert_eq!(mate_error(cx).as_deref(), Some("Mate cannot be added between member of same group."), "the error stays");
}

/// Live2 asm-dialogs-1119 ins-flow: an instance placed with Insert's dialog still open lights nothing under the pointer
/// until the pointer moves.
#[gpui::test]
fn a_placed_instance_doesnt_light_until_the_pointer_moves(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let (window, view) = pattern_assembly(cx, "placed-quiet");
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).scene().hover_outline);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            let studio = v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
            let id = v.insert_part(studio, None, cx).unwrap();
            v.start_placing(vec![id], cx);
            v.finish_placing(true, w, cx);
        })
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    let hover = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| {
            let id = instance(v, "Part 1 <1>", cx);
            let top = face_connector(v, "Part 1 <1>", true, cx);
            let Reference::Implicit { on, .. } = &top.reference else { panic!("an implicit connector") };
            let occ = v.result.occurrences.iter().position(|o| o.top() == id).unwrap();
            v.hover = Some(AsmPickTarget { path: vec![id], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None });
            v.refresh_scene(false, cx);
        }));
    };
    assert!(cx.update(|cx| view.read(cx).insert_open && view.read(cx).ui.placed_at.is_some()), "placed, the dialog open");
    hover(cx);
    assert!(!lit(cx), "nothing lit where it was placed");
    cx.update(|cx| view.update(cx, |v, _| v.pointer += glam::DVec2::new(4.0, 0.0)));
    hover(cx);
    assert!(lit(cx), "the face lights once the pointer moved");
}

/// Live2 asm-dialogs-1119 chip: hovering a connector chip in the mate dialog lights its face yellow-green.
#[gpui::test]
fn a_hovered_connector_chip_lights_its_face(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "chip-hover");
    let query_lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).scene().states.iter().any(|s| s & noshape_render::state::QUERY != 0));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    assert!(!query_lit(cx), "nothing yellow-green at rest");
    cx.update(|cx| view.update(cx, |v, cx| {
        let d = v.mate.as_ref().unwrap().dialog.clone();
        d.update(cx, |d, _| d.hovered_field = Some(0));
        v.refresh_scene(false, cx);
    }));
    assert!(query_lit(cx), "the first chip's face lit");
    // A look change puts another row under the pointer.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).tip = None);
    cx.run_until_parked();
    assert!(!query_lit(cx), "the face goes dark with the look change");
}

/// Live2 audit-1119 (m2–m7): Mirror strategy on a subassembly: Derived reads "Create new instance", and Update makes
/// the assembly "Sub-Mirrored" (its "Derived mirror" node of Sub's instances) and the row's reference.
#[gpui::test]
fn mirror_strategy_update_on_a_subassembly_makes_its_mirrored_assembly(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-derived-mirror");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "tab_create", json!({ "kind": "assembly", "name": "Sub" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Sub" }));
    }
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::panels::PatternDialogKind::Mirror, w, cx))).unwrap();

    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let sub = instance(v, "Sub <1>", cx);
            let p = v.pattern.as_mut().unwrap();
            p.seeds = vec![sub];
            p.strategy_open = true;
            p.mirror_rows.entry(sub).or_default().derived = true;
            cx.notify();
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let update = vcx.debug_bounds("ms-update").expect("Update");
    vcx.simulate_click(update.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let doc = &v.doc.read(cx).session.doc;
        let sub = doc.tabs.iter().find(|t| t.name == "Sub").unwrap().id;
        let m = doc.mirrored_assembly(sub).expect("Sub's mirrored assembly");
        assert_eq!(doc.tab(m).unwrap().name, "Sub-Mirrored");
        assert!(v.pattern.as_ref().unwrap().mirror_rows.values().all(|r| r.created), "the row's reference is the new assembly");
    });
    // Live m7: the chevron lists Sub's own parts under its row; Part 1 Derived, Update, ✓: the node's strategy.
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let chev = vcx.debug_bounds("ms-chev-0").expect("the subassembly row's chevron");
    vcx.simulate_click(chev.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let sub = instance(v, "Sub <1>", cx);
            let part = match &v.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Sub").unwrap().content {
                noshape_model::TabContent::Assembly(a) => a.instances[0].id,
                _ => unreachable!(),
            };
            let p = v.pattern.as_mut().unwrap();
            assert_eq!(p.mirror_expanded, [sub], "expanded");
            p.mirror_children.entry(sub).or_default().entry(part).or_default().derived = true;
            p.axis = Some(noshape_model::assembly::MateConnectorRef::origin());
            cx.notify();
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let update = vcx.debug_bounds("ms-update").expect("Update");
    vcx.simulate_click(update.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    cx.update(|cx| view.update(cx, |v, cx| v.accept_pattern(cx)));
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let doc = &v.doc.read(cx).session.doc;
        let ps = doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
        let m = doc.mirrored_studio(ps).expect("Part Studio 1-Mirrored");
        let sub = doc.tabs.iter().find(|t| t.name == "Sub").unwrap().id;
        let noshape_model::TabContent::Assembly(a) = &doc.tab(doc.mirrored_assembly(sub).unwrap()).unwrap().content else { unreachable!() };
        let noshape_model::assembly::InstanceSource::DerivedMirror { derived, mirrored_studios, .. } = &a.instances[0].source else { panic!("the node") };
        assert_eq!((derived.len(), mirrored_studios.clone()), (1, vec![(ps, m)]));
    });
}

/// Live2 audit-1119 m10–m12: a "-Mirrored" assembly's Derived mirror node: its row menu as live's, and Edit… › Mirror
/// strategy… › Derived on its part › Update › ✓ makes "Part Studio 1-Mirrored" and writes the node's strategy.
#[gpui::test]
fn a_derived_mirror_nodes_menu_and_dialog(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-derived-node");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(&mut ctx, "tab_create", json!({ "kind": "assembly", "name": "Sub" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Sub" }));
        call(&mut ctx, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "mirror", "seeds": ["Sub <1>"], "direction": { "origin": true }, "strategy": [{ "instance": "Sub <1>", "action": "derived" }] }));
    }
    let (window, view) = open_tab_with_front(cx, &path, "Sub-Mirrored");
    let sep = "—";
    cx.update(|cx| {
        let v = view.read(cx);
        let node = instance(v, "Derived mirror", cx);
        assert_eq!(
            labels(&v.instance_menu(node, false, cx)),
            [
                "Rename", "Edit…", "Hide", "Hide other instances", "Hide all instances", "Show center of mass", "Isolate…", "Make transparent…", "Suppress", "Dynamic suppression ▸", sep,
                "Zoom to selection", sep,
                "Add selection to folder…", "Expand ▸", "Collapse ▸", sep,
                "Delete",
            ]
        );
    });
    cx.update(|cx| view.update(cx, |v, cx| {
        let node = instance(v, "Derived mirror", cx);
        v.open_derived_mirror(node, cx);
    }));
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("dm-strategy").expect("Mirror strategy…");
    vcx.simulate_click(b.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    cx.update(|cx| view.update(cx, |v, cx| {
        let d = v.ui.derived_mirror.as_mut().unwrap();
        assert!(d.strategy_open);
        let part = d.rows.keys().copied().next().expect("the source's part listed");
        d.rows.get_mut(&part).unwrap().derived = true;
        cx.notify();
    }));
    draw(cx, window);
    for id in ["ms-update", "dm-ok"] {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id}"));
        vcx.simulate_click(b.center(), gpui_kit::Modifiers::default());
        draw(cx, window);
        // (The table lies over the dialog, as live's: closed before ✓.)
        cx.update(|cx| view.update(cx, |v, cx| {
            if let Some(d) = v.ui.derived_mirror.as_mut() {
                assert!(d.rows.values().all(|r| !r.derived || r.created), "Update made it");
                d.strategy_open = false;
            }
            cx.notify();
        }));
        draw(cx, window);
    }
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.derived_mirror.is_none(), "✓ closed it");
        let doc = &v.doc.read(cx).session.doc;
        let ps = doc.tabs.iter().find(|t| t.name == "Part Studio 1").unwrap().id;
        let m = doc.mirrored_studio(ps).expect("Part Studio 1-Mirrored");
        let node = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == "Derived mirror").unwrap().source.clone();
        let noshape_model::assembly::InstanceSource::DerivedMirror { derived, mirrored_studios, .. } = node else { panic!("the node") };
        assert_eq!((derived.len(), mirrored_studios), (1, vec![(ps, m)]));
    });
}

/// Live asm-views2-1118: a short drag on an explode triad's arrow still makes a step (4 / 8 / 10 px: 0 mm) and opens
/// its dialog; a longer one is the pointer's travel along the arrow at the screen scale, rounded to 0.1 mm.
#[gpui::test]
fn a_short_explode_arrow_drag_makes_a_0_mm_step(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let (window, view) = pattern_assembly(cx, "explode-short");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(noshape_model::assembly::ExplodedView { name: "Explode 1".into(), steps: vec![], ..Default::default() }));
            v.activate_explode_and_fit(0, cx);
            assert!(v.explode_edit, "editing Explode 1");
            let pin = instance(v, "Part 2 <1>", cx);
            let steps = |v: &AssemblyView, cx: &gpui_kit::App| v.assembly(cx).unwrap().exploded_views[0].steps.clone();
            // Across the Z arrow (4 px at right angles to it on screen), then 20 px along it.
            for (k, along) in [(1, false), (2, true)] {
                v.selected = vec![pin];
                let f = v.manipulator(cx).expect("a triad");
                let vp = v.viewport.clone();
                let (shaft, tip) = (vp.read(cx).project(f.origin + f.z() * v.manip_size(cx) * 0.6).unwrap(), vp.read(cx).project(f.origin + f.z() * v.manip_size(cx)).unwrap());
                let up = (tip - shaft).normalize();
                let to = if along { shaft + up * 20.0 } else { shaft + up.perp() * 4.0 };
                v.manip_hover = Some(ManipHandle::Axis(2));
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: shaft, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                v.drag.as_mut().expect("an arrow drag").started = true;
                v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: to }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() }, w, cx);
                let s = steps(v, cx);
                assert_eq!(s.len(), k, "drag {k}: a step made");
                assert!(v.step_edit.is_some(), "drag {k}: its dialog open");
                let d = glam::DVec3::from(s[k - 1].translation).dot(f.z()) * 1e3;
                assert!((d * 10.0 - (d * 10.0).round()).abs() < 1e-6, "drag {k}: {d} mm, in 0.1 mm steps");
                if along {
                    let px_per_mm = (vp.read(cx).project(f.origin + f.z() * 1e-3).unwrap() - vp.read(cx).project(f.origin).unwrap()).length();
                    assert!((d - 20.0 / px_per_mm).abs() <= 0.05 + 1e-9, "drag 2: the travel at the screen scale, {d} mm for 20 px at {px_per_mm} px/mm");
                } else {
                    assert_eq!(d, 0.0, "drag 1: a 0 mm step");
                }
                v.on_accept(&crate::actions::Accept, w, cx);
            }
        })
    })
    .unwrap();
}

/// Live asm-views2-1118 / 156–161: a named position's row menu is Apply / Edit / Duplicate / Update named position,
/// Move down / up (with two or more), Delete <name>, Apply left out on the applied row; Apply moves the parts in one
/// step, no animation, the row marked applied with the "<name> is applied." toast.
#[gpui::test]
fn a_named_positions_menu_and_apply_act_as_live(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "np-apply");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let m = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").id;
            v.open_np_driver(m, cx);
            v.toggle_np_driver(m, 0, cx);
            v.accept_np_driver(cx);
            // Named position 2: Revolute 1 turned 90° on from Named position 1.
            v.edit("Named position 2", cx, |a| {
                let mut np = a.named_positions[0].clone();
                np.name = "Named position 2".into();
                for (_, val) in np.mate_values.iter_mut().filter(|(x, _)| *x == m) {
                    val[0] += std::f64::consts::FRAC_PI_2;
                }
                a.named_positions.push(np);
            });
            v.ui.np_count = 2;
            v.apply_np(0, cx);
            let labels = |v: &AssemblyView, i: usize| {
                v.np_row_menu(i, format!("Named position {}", i + 1))
                    .iter()
                    .filter_map(|e| match e {
                        super::behaviors::MenuEntry::Item { label, .. } => Some(label.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(labels(v, 0), ["Edit named position", "Duplicate named position", "Update named position", "Move down", "Delete Named position 1"], "the applied row: no Apply");
            assert_eq!(labels(v, 1), ["Apply named position", "Edit named position", "Duplicate named position", "Update named position", "Move up", "Delete Named position 2"]);
            // (Both blocks are free: the turn is Part 2's relative to Part 1.)
            let relative = |v: &AssemblyView, cx: &gpui_kit::App| {
                let q = |name: &str| glam::DQuat::from_array(v.result.solved.placement(instance(v, name, cx)).unwrap().rotation);
                q("Part 2 <1>") * q("Part 1 <1>").inverse()
            };
            let before = relative(v, cx);
            v.apply_np(1, cx);
            let turned = relative(v, cx) * before.inverse();
            assert!((turned.angle_between(glam::DQuat::IDENTITY) - std::f64::consts::FRAC_PI_2).abs() < 1e-6, "turned 90° at once: {turned:?}");
            assert!(v.viewport.read(cx).animation().is_none(), "no animation");
            assert_eq!(v.ui.np_applied, Some(1), "the row marked applied");
            assert_eq!(v.ui.np_toast.as_deref(), Some("Named position 2 is applied."));
            // A driver left off the position's value, then one in error: said so, not "is applied.".
            let a = v.assembly(cx).unwrap().clone();
            let warning = |v: &AssemblyView, i: usize| noshape_ops::assembly::named_position_warning(&a, &v.result, &a.named_positions[i], &v.result.solved);
            assert_eq!((warning(v, 1), warning(v, 0)), (None, Some("Some Mate values could not be applied.")));
        });
    });
    let fix = |cx: &mut TestAppContext, on: bool| {
        cx.update(|cx| view.update(cx, |v, cx| v.edit("Fix", cx, |a| {
            // Fixed 50 mm apart, the mate can't be met.
            a.instances[0].placement.translation[2] += if on { 0.05 } else { 0. };
            a.instances.iter_mut().for_each(|i| i.fixed = on);
        })));
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    fix(cx, true);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.apply_np(0, cx);
        assert_eq!(v.message.as_ref().map(|m| m.1.as_str()), Some("Mates with errors cannot be applied."));
    }));
    fix(cx, false);
    cx.update(|cx| view.update(cx, |v, cx| v.apply_np(1, cx)));
    // A click on a row edits its cell and applies nothing.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let place = |v: &AssemblyView, cx: &gpui_kit::App| v.result.solved.placement(instance(v, "Part 2 <1>", cx)).unwrap().rotation;
            let before = place(v, cx);
            v.edit_np_cell(0, 0, "Named position 1".into(), w, cx);
            assert!(v.ui.np_cell.as_ref().is_some_and(|c| (c.row, c.col) == (0, 0)), "the click edits the cell");
            v.commit_np_cell(cx);
            assert_eq!(place(v, cx), before, "nothing applied");
            assert_eq!(v.ui.np_applied, Some(1));
            assert_eq!(v.assembly(cx).unwrap().named_positions[0].name, "Named position 1");
        });
    })
    .unwrap();
}

/// Live asm-dstates-1118: Display states is a toolbar tool (its panel on the left), and choosing a state in its
/// select applies it at once: the instance rows and the graphics together, not animated.
#[gpui::test]
fn choosing_a_display_state_applies_it_at_once(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "ds-apply");
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            assert!(noshape_ops::prefs::ASM_TOOLSETS.iter().any(|set| set.contains(&"tb-display-states")), "a toolbar tool");
            v.run_toolbar_tool("tb-display-states", w, cx);
            assert!(v.ui.display_states, "the toolbar tool opens the panel");
            let pin = instance(v, "Part 2 <1>", cx);
            v.set_hidden(vec![pin], true, cx);
            v.edit("Add display state : Pin hidden", cx, |a| a.save_display_state("Pin hidden"));
            v.set_hidden(vec![pin], false, cx);
        })
    })
    .unwrap();
    settle(cx);
    let shown = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let pin = instance(v, "Part 2 <1>", cx);
            let row = v.assembly(cx).unwrap().instance(pin).unwrap().hidden;
            let drawn = v.result.occurrences.iter().filter(|o| o.top() == pin).all(|o| o.hidden);
            (row, drawn)
        })
    };
    assert_eq!(shown(cx), (false, false), "the pin shown");
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.choose_display_state(0, cx))).unwrap();
    settle(cx);
    assert_eq!(shown(cx), (true, true), "the row and the graphics both hidden");
    assert!(cx.update(|cx| view.read(cx).viewport.read(cx).animation().is_none()), "no animation");
}

/// qa P1 walk 11-19 (ASM-DRAG-UNFIXED-GROUP), live behaviours 42244 / 42565: with nothing fixed, a drag on a part
/// carries its whole mated group as one rigid set (Part 1 <1> Fastened to <2>, on a Revolute to Part 2; ours moved
/// nothing: the group's 6 DOF took the free-instance path, which held the mates' partners).
#[gpui::test]
fn a_drag_with_nothing_fixed_carries_the_mated_group(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use gpui_kit::Modifiers;
    let path = two_parts_document(cx, "drag-unfixed-group", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        let face = |ctx: &mut Ctx, i: &str, z: i32| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (a, b) = (face(ctx, "Part 1 <1>", -1), face(ctx, "Part 1 <2>", 1));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 1 <2>", "entity": b } }));
        let (a, b) = (face(ctx, "Part 1 <1>", 1), face(ctx, "Part 2 <1>", -1));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 1 <2>", "Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let names = ["Part 1 <1>", "Part 1 <2>", "Part 2 <1>"];
    let poses = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        names.map(|n| v.result.solved.placement(instance(v, n, cx)).unwrap())
    });
    let before = poses(cx);
    let to = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let a = v.assembly(cx).unwrap();
                assert!(a.instances.iter().all(|i| !i.fixed), "nothing fixed");
                assert!(a.mates.len() == 2 && v.result.mates.iter().all(|m| m.ok), "both mates solved");
                let id = instance(v, "Part 1 <1>", cx);
                let (lo, hi) = v.result.instance_bounds(id).unwrap();
                let at = v.viewport.read(cx).project((lo + hi) * 0.5).unwrap();
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                std::thread::sleep(std::time::Duration::from_millis(60));
                let to = at + glam::DVec2::new(75.0, 0.0);
                v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: to }, w, cx);
                to
            })
        })
        .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    let after = poses(cx);
    let moved = |i: usize| glam::DVec3::from(after[i].translation) - glam::DVec3::from(before[i].translation);
    assert!(moved(0).length() > 1e-3, "the grabbed part moved: {:?} m", moved(0));
    for i in 0..3 {
        assert!((moved(i) - moved(0)).length() < 1e-6, "{} moved with the group: {:?} vs {:?}", names[i], moved(i), moved(0));
        let turn = glam::DQuat::from_array(after[i].rotation).angle_between(glam::DQuat::from_array(before[i].rotation));
        assert!(turn < 1e-6, "{} not turned: {turn}", names[i]);
    }
}

/// Live feel cov-1120 A2: a new Fastened's previewed part shows its hidden edges through the other part (sunk into it,
/// a thin amber box), as an instance on the pointer from Insert does; nothing before the second pick.
#[gpui::test]
fn a_mate_previews_moving_part_shows_its_edges_through_the_others(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "preview-xray", |ctx| {
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_assembly(cx, &path);
    let xray = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).scene_options(cx).xray_tops);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let a = face_connector(v, "Part 1 <1>", true, cx);
            v.deliver_connector(a, w, cx);
        });
    })
    .unwrap();
    assert!(xray(cx).is_empty(), "one end picked: nothing moves yet");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let b = face_connector(v, "Part 2 <1>", false, cx);
            v.deliver_connector(b, w, cx);
        });
    })
    .unwrap();
    let moving = cx.update(|cx| instance(view.read(cx), "Part 1 <1>", cx));
    assert_eq!(xray(cx), std::collections::HashSet::from([moving]), "the first pick moves and shows its hidden edges");
    // (A2 FEEL-ASM-MATE-PREVIEW-COLOUR: the face that stays filled the picks' yellow, the moving part not amber.)
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let (picked, selected) = (noshape_render::state::SELECTED | noshape_render::state::PICKED, noshape_render::state::SELECTED);
        let faces = |flag: u32, top: InstanceId| (1..scene.states.len() as u32).filter(|id| scene.states[*id as usize] & flag == flag && built.picks.faces_of(top).contains(id)).count();
        let other = instance(v, "Part 2 <1>", cx);
        assert_eq!(faces(picked, other), 1, "the other part's picked face yellow");
        assert_eq!(faces(selected, moving), 0, "the moving part not filled");
        // (qa asm-mate-preview-0bc7: the picked face's boundary #FFC20E (PICKED | OUTLINE), none of the moving part's
        // edges lit; its edges peach in view and through the others.)
        let (lit, outline) = (noshape_render::state::HOVER | noshape_render::state::SELECTED, noshape_render::state::PICKED | noshape_render::state::OUTLINE);
        let edges = |top: InstanceId, flag: u32| built.picks.edges_of(top).into_iter().filter(|id| scene.states[*id as usize] & flag != 0).map(|id| (id, scene.states[id as usize])).collect::<Vec<_>>();
        assert_eq!(edges(moving, lit), vec![], "the moving part's edges unlit");
        let ring = edges(other, noshape_render::state::OUTLINE);
        assert!(!ring.is_empty() && ring.iter().all(|(_, s)| s & outline == outline), "the picked cap's circle outlined #FFC20E: {ring:?}");
        assert_eq!(v.scene_options(cx).preview_tops, std::collections::HashSet::from([moving]));
    });
}

/// Live new-mate-preview-1119 (asm REQUESTS 22:49, qa's ASM-NEW-MATE-PREVIEW-GROUP): in a new Revolute's preview the
/// first pick moves alone (unless it is fixed), splitting it from its Fastened twin; after ✓ the twin follows rigidly.
/// Part 2 picked first: Part 2 moves and the pair stays, before and after ✓.
#[gpui::test]
fn a_new_mates_preview_moves_the_first_pick_alone_and_its_group_after_the_check(cx: &mut TestAppContext) {
    let names = ["Part 1 <1>", "Part 1 <2>", "Part 2 <1>"];
    for part1_first in [true, false] {
        let path = two_parts_document(cx, if part1_first { "preview-group-a" } else { "preview-group-b" }, |ctx| {
            call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
            let face = |ctx: &mut Ctx, i: &str, z: i32| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
            let (a, b) = (face(ctx, "Part 1 <1>", -1), face(ctx, "Part 1 <2>", 1));
            call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 1 <2>", "entity": b } }));
            call(ctx, "assembly_set_state", json!({ "instances": names, "fixed": false }));
        });
        let (window, view) = open_assembly(cx, &path);
        let poses = |cx: &mut TestAppContext| {
            cx.executor().advance_clock(std::time::Duration::from_millis(100));
            cx.run_until_parked();
            cx.update(|cx| {
                let v = view.read(cx);
                names.map(|n| v.result.solved.placement(instance(v, n, cx)).unwrap())
            })
        };
        let before = poses(cx);
        let moved = |p: &[noshape_model::assembly::Placement; 3], i: usize| {
            let dt = (glam::DVec3::from(p[i].translation) - glam::DVec3::from(before[i].translation)).length();
            dt > 1e-6 || glam::DQuat::from_array(p[i].rotation).angle_between(glam::DQuat::from_array(before[i].rotation)) > 1e-6
        };
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.start_mate(MateType::Revolute, w, cx);
                let (p1, p2) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
                let (a, b) = if part1_first { (p1, p2) } else { (p2, p1) };
                v.deliver_connector(a, w, cx);
                v.deliver_connector(b, w, cx);
            });
        })
        .unwrap();
        let preview = poses(cx);
        let expect = if part1_first { [true, false, false] } else { [false, false, true] };
        assert_eq!([0, 1, 2].map(|i| moved(&preview, i)), expect, "preview, Part 1 first: {part1_first}");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_mate(w, cx))).unwrap();
        let after = poses(cx);
        let expect = if part1_first { [true, true, false] } else { [false, false, true] };
        assert_eq!([0, 1, 2].map(|i| moved(&after, i)), expect, "after ✓, Part 1 first: {part1_first}");
        let rel = |p: &[noshape_model::assembly::Placement; 3]| {
            let (q0, q1) = (glam::DQuat::from_array(p[0].rotation), glam::DQuat::from_array(p[1].rotation));
            (q1.inverse() * q0, q1.inverse() * (glam::DVec3::from(p[0].translation) - glam::DVec3::from(p[1].translation)))
        };
        let ((qa, ta), (qb, tb)) = (rel(&before), rel(&after));
        assert!(qa.angle_between(qb) < 1e-6 && (ta - tb).length() < 1e-6, "the Fastened pair kept together after ✓");
    }
}

/// [`pattern_assembly`] in an app window (its menus open as the app's).
fn list_assembly(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let path = pattern_document(cx, name);
    open_assembly_with_front(cx, &path)
}

/// An instance row's middle in the window (right of its name, left of its icons).
fn row_at(cx: &mut TestAppContext, window: AnyWindowHandle, name: &str) -> Point<gpui_kit::Pixels> {
    let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("inst-row {name}").into_boxed_str())).unwrap_or_else(|| panic!("{name}'s row not drawn"));
    gpui_kit::point(b.left() + px(150.), b.center().y)
}

fn row_click(cx: &mut TestAppContext, window: AnyWindowHandle, name: &str, m: gpui_kit::Modifiers) {
    let at = row_at(cx, window, name);
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, m);
    draw(cx, window);
}

fn selected_names(cx: &mut TestAppContext, view: &Entity<AssemblyView>) -> Vec<String> {
    cx.update(|cx| {
        let v = view.read(cx);
        let a = v.assembly(cx).unwrap();
        v.selected.iter().filter_map(|id| a.instance(*id).map(|i| i.name.clone())).collect()
    })
}

/// Live hm1224-asm-dialoghover s37 (two takes alike): with a mate dialog open and one connector picked, a click on the
/// other instance's row adds no pick and selects nothing; once the dialog is closed the same click selects it.
#[gpui::test]
fn an_instance_row_clicked_with_a_mate_dialog_open_selects_nothing(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "row-mate-dialog");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let c = face_connector(v, "Part 2 <1>", false, cx);
            v.deliver_connector(c, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let picks = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mate.as_ref().map(|s| s.dialog.read(cx).slots().into_iter().flatten().count()));
    let before = (picks(cx), selected_names(cx, &view));
    row_click(cx, window, "Part 1 <1>", gpui_kit::Modifiers::default());
    assert_eq!((picks(cx), selected_names(cx, &view)), before);
    assert_eq!(before.0, Some(1));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_mate(w, cx))).unwrap();
    draw(cx, window);
    row_click(cx, window, "Part 1 <1>", gpui_kit::Modifiers::default());
    assert!(selected_names(cx, &view).contains(&"Part 1 <1>".to_string()));
}

/// Live psui/asm-row-hover-delay-1201: a hovered instance row lights its instance ~190 ms after the pointer arrives and
/// lets it go ~200 ms after it leaves (the Part Studio list's 100 ms in the same session: not load). In a sweep the
/// row passed over never lights; the last one entered lights at its time though the pointer has gone on to empty space.
#[gpui::test]
fn a_hovered_instance_row_lights_its_instance_after_lives_delay(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "row-hover-lit");
    draw(cx, window);
    let (p1, p2) = cx.update(|cx| (instance(view.read(cx), "Part 1 <1>", cx), instance(view.read(cx), "Part 2 <1>", cx)));
    let move_to = |cx: &mut TestAppContext, at: Point<gpui_kit::Pixels>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, gpui_kit::Modifiers::none());
        draw(cx, window);
    };
    let wait = |cx: &mut TestAppContext, ms: u64| {
        cx.executor().advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
    };
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.list_hover);
    let away = gpui_kit::point(px(700.), px(400.));

    let (r1, r2) = (row_at(cx, window, "Part 1 <1>"), row_at(cx, window, "Part 2 <1>"));
    move_to(cx, r1);
    wait(cx, 150);
    assert_eq!(lit(cx), None, "150 ms on the row: not yet");
    wait(cx, 50);
    assert_eq!(lit(cx), Some(p1), "200 ms on the row: lit");
    move_to(cx, away);
    wait(cx, 150);
    assert_eq!(lit(cx), Some(p1), "150 ms off the row: still lit");
    wait(cx, 60);
    assert_eq!(lit(cx), None, "210 ms off the row: unlit");

    move_to(cx, r1);
    wait(cx, 60);
    move_to(cx, r2);
    wait(cx, 60);
    move_to(cx, away);
    wait(cx, 80);
    assert_eq!(lit(cx), None, "a sweep: nothing lit yet");
    wait(cx, 60);
    assert_eq!(lit(cx), Some(p2), "the last row entered lights 190 ms after its entry, the pointer gone");
    wait(cx, 80);
    assert_eq!(lit(cx), None, "and goes 200 ms after the pointer left it; Part 1 never lit");
}

/// Live2 18:20 and behaviours "skb (10-24)" (3): Ctrl+click on a row opens its menu, the selection as it was; a
/// right-click on an unselected row adds it to the selection (behaviours "audit 1943" (2)).
#[gpui::test]
fn ctrl_click_opens_a_rows_menu_and_a_right_click_adds_its_row(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "row-ctrl");
    draw(cx, window);
    row_click(cx, window, "Part 1 <1>", gpui_kit::Modifiers::none());
    assert_eq!(selected_names(cx, &view), ["Part 1 <1>"]);
    row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::control());
    assert!(cx.read(crate::os_menu::is_open), "Ctrl+click: the menu");
    assert_eq!(selected_names(cx, &view), ["Part 1 <1>"], "the selection as it was");
    // Live msa436-two-instance-rows s3: the menu is the selection's plus the clicked row's (no per-instance items).
    let labels = cx.update(|cx| crate::os_menu::open_labels(cx));
    assert!(labels.iter().any(|l| l == "Copy 2 items") && labels.iter().any(|l| l == "Clear selection"), "two items: {labels:?}");
    assert_eq!(labels.first().map(String::as_str), Some("Hide"), "no Properties… for two: {labels:?}");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    let at = row_at(cx, window, "Part 2 <1>");
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    v.simulate_mouse_down(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::none());
    v.simulate_mouse_up(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::none());
    draw(cx, window);
    assert_eq!(selected_names(cx, &view), ["Part 1 <1>", "Part 2 <1>"], "the right-clicked row joins");
    assert!(cx.read(crate::os_menu::is_open), "its menu");
}

/// Live asm418-hide-two-then-show-all s11, -two-rows-menu s13: the two-instance menu's Fix and Hide leave nothing
/// selected.
#[gpui::test]
fn a_two_instance_menus_fix_and_hide_clear_the_selection(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "menu-clears");
    draw(cx, window);
    for label in ["Fix", "Hide"] {
        row_click(cx, window, "Part 1 <1>", gpui_kit::Modifiers::none());
        row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::shift());
        assert_eq!(selected_names(cx, &view).len(), 2, "{label}: two selected");
        let act = cx.update(|cx| {
            let v = view.read(cx);
            let top = v.selected[1];
            v.instance_menu(top, true, cx).into_iter().find_map(|e| match e {
                super::behaviors::MenuEntry::Item { label: l, act, .. } if l == label => Some(act),
                _ => None,
            })
        });
        let act = act.unwrap_or_else(|| panic!("{label} in the menu"));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| act(v, w, cx))).unwrap();
        draw(cx, window);
        assert!(selected_names(cx, &view).is_empty(), "{label}: nothing selected");
    }
}

/// Live2 fields.json: Shift+click adds the rows from the last clicked one; after a click that took a row off, the range
/// starts at the top row.
#[gpui::test]
fn shift_click_adds_the_rows_from_the_last_clicked_one(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "row-shift");
    draw(cx, window);
    row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::none());
    row_click(cx, window, "Part 1 <1>", gpui_kit::Modifiers::shift());
    let mut got = selected_names(cx, &view);
    got.sort();
    assert_eq!(got, ["Part 1 <1>", "Part 2 <1>"], "the range");
    // Both off again by plain clicks (the last one took its row off: no anchor), then Shift+click Part 2 takes the top
    // row to it.
    row_click(cx, window, "Part 1 <1>", gpui_kit::Modifiers::none());
    assert_eq!(selected_names(cx, &view), ["Part 2 <1>"], "Part 1 toggled off");
    row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::none());
    assert!(selected_names(cx, &view).is_empty());
    row_click(cx, window, "Part 2 <1>", gpui_kit::Modifiers::shift());
    let mut got = selected_names(cx, &view);
    got.sort();
    assert_eq!(got, ["Part 1 <1>", "Part 2 <1>"], "from the top row");
}

/// Live2 fields.json doubleClickInstance: a double-click on an instance's row opens its Part Studio with the part
/// selected, the assembly displayed round it (no context made).
#[gpui::test]
fn a_double_click_on_an_instance_row_shows_its_part_studio_with_the_assembly(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "row-dblclick");
    draw(cx, window);
    let seen: std::rc::Rc<std::cell::RefCell<Vec<(bool, bool, String)>>> = Default::default();
    let s2 = seen.clone();
    let _sub = cx.update(|cx| {
        cx.subscribe(&view, move |_, e: &super::AssemblyViewEvent, _| {
            if let super::AssemblyViewEvent::EditInContext(_, c) = e {
                s2.borrow_mut().push((c.part.is_some(), c.context.is_some(), c.assembly_name.clone()));
            }
        })
    });
    let at = row_at(cx, window, "Part 1 <1>");
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    for n in [1, 2] {
        v.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: gpui_kit::Modifiers::none(), click_count: n, first_mouse: false });
        v.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: gpui_kit::Modifiers::none(), click_count: n });
    }
    draw(cx, window);
    let seen = seen.borrow().clone();
    assert_eq!(seen.len(), 1, "one Part Studio shown: {seen:?}");
    assert!(seen[0].0 && !seen[0].1 && seen[0].2 == "Assembly 1", "the part, the assembly displayed, no context: {seen:?}");
    assert_eq!(selected_names(cx, &view), ["Part 1 <1>"]);
}

/// Live asm-feel3-1118: a row dragged over another shows the blue line above or below it (the row's middle decides);
/// the drop reorders the instances in one undo step.
#[gpui::test]
fn a_dragged_instance_row_drops_between_rows_in_one_undo_step(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "row-drag");
    draw(cx, window);
    let order = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().map(|i| i.name.clone()).filter(|n| n.starts_with("Part")).collect::<Vec<_>>());
    let before = order(cx);
    assert_eq!(before[..2], ["Part 1 <1>", "Part 2 <1>"]);
    let (from, onto) = (row_at(cx, window, "Part 2 <1>"), row_at(cx, window, "Part 1 <1>"));
    let block = cx.update(|cx| instance(view.read(cx), "Part 1 <1>", cx));
    let to = onto - gpui_kit::point(px(0.), px(5.));
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(from, None, gpui_kit::Modifiers::none());
    v.simulate_mouse_down(from, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::none());
    for k in 1..=4 {
        let t = k as f32 / 4.;
        let p = gpui_kit::point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(gpui_kit::MouseButton::Left), gpui_kit::Modifiers::none());
        draw(cx, window);
    }
    assert!(cx.update(|cx| cx.has_active_drag()), "dragging");
    assert_eq!(cx.update(|cx| view.read(cx).ui.list_drop), Some((block, false)), "the line above Part 1 (its upper half)");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(to, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::none());
    draw(cx, window);
    assert_eq!(order(cx)[..2], ["Part 2 <1>", "Part 1 <1>"], "dropped above Part 1");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    draw(cx, window);
    assert_eq!(order(cx), before, "one undo puts it back");
    // On the row's middle the line is below it (live hm1224-asm-treedrag s2, s11).
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(from, None, gpui_kit::Modifiers::none());
    v.simulate_mouse_down(from, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::none());
    for p in [gpui_kit::point(from.x, from.y - px(10.)), onto, onto] {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(gpui_kit::MouseButton::Left), gpui_kit::Modifiers::none());
        draw(cx, window);
    }
    assert_eq!(cx.update(|cx| view.read(cx).ui.list_drop), Some((block, true)), "on the middle: below Part 1");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(onto, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::none());
    draw(cx, window);
    assert_eq!(order(cx), before, "dropped where it was");
}

/// Live asm-feel3-1118 (behaviours "instance and mate list, Insert"): a pressed row drags only once the pointer has
/// moved 8 px (none at 4 or 6).
#[gpui::test]
fn an_instance_row_drags_only_past_8_px(cx: &mut TestAppContext) {
    let (window, _view) = list_assembly(cx, "row-drag-8");
    draw(cx, window);
    let from = row_at(cx, window, "Part 2 <1>");
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(from, None, gpui_kit::Modifiers::none());
    v.simulate_mouse_down(from, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::none());
    for dy in [2., 4., 6.] {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(from - gpui_kit::point(px(0.), px(dy)), Some(gpui_kit::MouseButton::Left), gpui_kit::Modifiers::none());
        draw(cx, window);
        assert!(!cx.update(|cx| cx.has_active_drag()), "no drag {dy} px from the press");
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(from - gpui_kit::point(px(0.), px(8.)), Some(gpui_kit::MouseButton::Left), gpui_kit::Modifiers::none());
    draw(cx, window);
    assert!(cx.update(|cx| cx.has_active_drag()), "a drag at 8 px");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(from, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::none());
    draw(cx, window);
}

/// Live asm-feel3-1118 (behaviours "instance and mate list, Insert"): a row's rename field opens with the whole name
/// selected (typing replaces it); Esc keeps the old name; Enter, Tab and a click in the graphics commit.
#[gpui::test]
fn a_rows_rename_selects_the_name_esc_cancels_and_enter_tab_or_a_click_commit(cx: &mut TestAppContext) {
    let (window, view) = list_assembly(cx, "row-rename");
    draw(cx, window);
    let name_of = |cx: &mut TestAppContext, id: InstanceId| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instance(id).unwrap().name.clone());
    let id = cx.update(|cx| instance(view.read(cx), "Part 1 <1>", cx));
    let start = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_row_rename(super::behaviors::RenameRow::Instance(id), w, cx))).unwrap();
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(60));
        cx.run_until_parked();
        draw(cx, window);
    };
    start(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("x");
    draw(cx, window);
    let typed = cx.update(|cx| view.read(cx).ui.rename.as_ref().map(|(_, st, _)| st.read(cx).value().to_string()));
    assert_eq!(typed.as_deref(), Some("x"), "the whole name was selected: typing replaced it");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.rename.is_none()), "Esc closes the field");
    assert_eq!(name_of(cx, id), "Part 1 <1>", "Esc keeps the old name");

    for (key, name) in [("enter", "a"), ("tab", "b")] {
        start(cx);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(name);
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(key);
        draw(cx, window);
        assert!(cx.update(|cx| view.read(cx).ui.rename.is_none()), "{key} closes the field");
        assert_eq!(name_of(cx, id), name, "{key} commits");
    }

    start(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("c");
    let graphics = gpui_kit::point(px(900.), px(500.));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(graphics, gpui_kit::Modifiers::none());
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.rename.is_none()), "a click in the graphics closes the field");
    assert_eq!(name_of(cx, id), "c", "a click in the graphics commits");
}

/// Interaction-feel "Camera menu" (live qa5 VC8): the ▾ under the view cube opens Onshape's assembly list, the Part
/// Studio's without Orient normal to sketch on edit and Highlight boundary edges; no Show mates.
#[gpui::test]
fn the_camera_menu_lists_lives_assembly_rows(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "camera-menu");
    let (window, _view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let button = vcx.debug_bounds("asm-camera-menu").expect("the camera menu's button");
    vcx.simulate_click(button.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    let sep = "———";
    assert_eq!(
        cx.update(|cx| crate::os_menu::open_labels(cx)),
        [
            "Isometric", "Dimetric", "Trimetric", sep, "Graphics preferences…", sep, "Named views…", "Previous view", sep, "Zoom to fit", "Zoom to window", sep, "Perspective view", sep,
            "Shaded with edges", "Hidden edges removed", "Tangent edges visible", sep, "View in high quality", sep, "Section view…",
        ]
    );
}

/// Interaction-feel "Implicit, over an edge": a straight edge's preview connector under the pointer at its middle is its
/// midpoint, Z along the edge.
#[gpui::test]
fn an_edges_connector_is_its_midpoint_with_z_along_it(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let (window, view) = pattern_assembly(cx, "edge-midpoint");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let id = instance(v, "Part 1 <1>", cx);
            let occ = v.result.occurrences.iter().position(|o| o.top() == id).unwrap();
            let o = &v.result.occurrences[occ];
            let body = o.context.body(&o.body).unwrap();
            let edges = body.shape.edges();
            let k = edges.iter().position(|e| e.endpoints().is_ok_and(|(a, b)| e.length().is_ok_and(|l| (l - a.distance(b)).abs() < 1e-9 && l > 1e-3))).expect("a straight edge");
            let (a, b) = edges[k].endpoints().unwrap();
            let reference = o.edge_refs[k].clone();
            // The pointer on its middle (past half-way an end takes it: live mc-reach-1124).
            let middle = o.transform.transform_point3((a + b) * 0.5);
            v.pointer = v.viewport.read(cx).project(middle).expect("the edge's middle on screen");
            v.hover = Some(AsmPickTarget { path: vec![id], reference, kind: PickKind::Edge, occ, anchor: None });
            v.update_inference(cx);
            let (_, _, cands) = v.infer.clone().expect("the edge's points");
            let c = &cands[v.infer_choice.expect("a choice")];
            assert!(matches!(c.reference, Reference::Implicit { inference: Inference::Midpoint, .. }), "the midpoint");
            assert!(c.frame.origin.distance((a + b) * 0.5) < 1e-6, "at the middle: {:?}", c.frame.origin);
            assert!(c.frame.z().dot((b - a).normalize()).abs() > 1.0 - 1e-9, "Z along the edge");
        })
    })
    .unwrap();
}

/// Interaction-feel "Snap mode ghost" (live client SNAP_SOURCE_OCCURRENCE_OPACITY): once a Snap mode drag starts, the
/// dragged part is drawn at 0.3 opacity; the others stay opaque.
#[gpui::test]
fn a_snap_mode_drag_draws_its_part_as_a_03_ghost(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "snap-ghost");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            let source = face_connector(v, "Part 2 <1>", true, cx);
            v.snap_drag = Some(super::SnapDrag { top: pin, nested: None, press: glam::DVec2::ZERO, started: true, sources: vec![source], source_ix: 0, face: None, target: None, start: Default::default(), held: Default::default(), normal: glam::DVec3::Z });
            let opts = v.scene_options(cx);
            let built = crate::assembly_scene::build(&v.result, &opts, &mut v.cache.lock(), v.gpu.uploader());
            let alphas = |top: bool| -> Vec<f32> {
                built.spans.iter().filter(|s| (s.top == pin) == top).flat_map(|s| built.scene.instances[s.start..s.end].iter().map(|i| i.color[3])).collect()
            };
            assert!(alphas(true).contains(&0.3), "the dragged part at 0.3: {:?}", alphas(true));
            assert!(!alphas(false).contains(&0.3), "the others not ghosted");
        })
    })
    .unwrap();
}

/// Interaction-feel "Snap mode lines" (live2 snapmode-1118: no dashed line or 8 px box in 3 drags over 23 pointer
/// stops): a snap-mode drag onto a target adds no line and no point to the scene, only the two connectors' triads.
#[gpui::test]
fn a_snap_mode_drag_draws_no_line_or_box_to_its_target(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "snap-lines");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let marks = |v: &AssemblyView, cx: &gpui_kit::App| {
                let s = v.viewport.read(cx).scene();
                let lines = s.instances.iter().filter(|i| matches!(i.drawable, noshape_render::Drawable::Lines(_))).count();
                let points = s.instances.iter().filter(|i| matches!(i.drawable, noshape_render::Drawable::Points(_))).count();
                (lines, points)
            };
            let pin = instance(v, "Part 2 <1>", cx);
            v.refresh_scene(false, cx);
            let before = marks(v, cx);
            let source = face_connector(v, "Part 2 <1>", true, cx);
            let target = face_connector(v, "Part 1 <1>", true, cx);
            v.snap_drag = Some(super::SnapDrag { top: pin, nested: None, press: glam::DVec2::ZERO, started: true, sources: vec![source], source_ix: 0, face: None, target: Some(target), start: Default::default(), held: Default::default(), normal: glam::DVec3::Z });
            v.refresh_scene(false, cx);
            assert_eq!(marks(v, cx), before, "(lines, points) as before the drag");
        })
    })
    .unwrap();
}

/// Live (behaviours "Revolute dialog", m, dom/assembly-mate-chip-connector-dialog): a filled Fastened's dialog reads
/// the type ▾, the Mate connectors box with its two chips (the connector icon, ×) and ⇅ "Reorder items", ☐ Offset, then
/// flip, reorient, ▶ and Solve in one row (Simulation connection is simulation: left out). ⇅ swaps the chips; a chip's
/// icon opens the "Mate connector" panel right beside the dialog, whose ☑ Realign adds the Primary and Secondary axis
/// entity fields; × empties the chip and leaves its box active.
#[gpui::test]
fn a_filled_mates_fields_and_its_chips_act_as_live(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "mate-fields");
    let (window, view) = open_assembly_with_front(cx, &path);
    let (pin, block) = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.start_mate(MateType::Fastened, w, cx);
                let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
                let ids = (a.instance, b.instance);
                v.deliver_connector(a, w, cx);
                v.deliver_connector(b, w, cx);
                ids
            })
        })
        .unwrap();
    draw(cx, window);
    let bounds = |cx: &mut TestAppContext, s: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(s).unwrap_or_else(|| panic!("{s} not drawn"));
    let dialog = bounds(cx, "mate-dialog");
    let (kind, chips, offset) = (bounds(cx, "mate-type-field"), [bounds(cx, "mc-field-0"), bounds(cx, "mc-field-1")], bounds(cx, "mate-offset"));
    assert!(kind.bottom() <= chips[0].top() && chips[0].bottom() <= chips[1].top() && chips[1].bottom() <= offset.top(), "type, the two chips, Offset, top down");
    for f in 0..2 {
        let (icon, x) = (bounds(cx, ["mc-edit-0", "mc-edit-1"][f]), bounds(cx, ["mc-clear-0", "mc-clear-1"][f]));
        assert!(chips[f].contains(&icon.center()) && chips[f].contains(&x.center()) && icon.right() <= x.left(), "chip {f}: its connector icon, then ×");
    }
    let swap = bounds(cx, "mate-swap");
    let end = if noshape_ui::floating() { dialog.right() - px(noshape_ui::t().form.pad) } else { chips[0].right() };
    assert!(swap.center().y < chips[0].top() && swap.right() <= end, "⇅ in the box's header: {swap:?} over {:?}", chips[0]);
    let row: Vec<_> = ["mate-flip", "mate-reorient", "mate-animate", "mate-solve"].into_iter().map(|s| bounds(cx, s)).collect();
    assert!(row.iter().all(|b| b.top() >= offset.bottom() && b.bottom() <= dialog.bottom()), "the tools under Offset: {row:?}");
    assert!(row.windows(2).all(|p| p[0].right() <= p[1].left() && (p[0].center().y - p[1].center().y).abs() <= px(3.)), "flip, reorient, ▶, Solve left to right: {row:?}");
    let fields = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mate.as_ref().map(|m| m.dialog.read(cx).slots().map(|s| s.map(|c| c.instance))).unwrap());
    assert_eq!(fields(cx)[..2], [Some(pin), Some(block)]);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(swap.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!(fields(cx)[..2], [Some(block), Some(pin)], "⇅ swapped the chips");
    // The first chip's icon: the Mate connector panel beside the dialog, its top level with the dialog's.
    let icon = bounds(cx, "mc-edit-0").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(icon, gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).mc.as_ref().map(|m| (m.for_mate, m.implicit))), Some((Some(0), true)), "the chip's own connector, implicit");
    let (dialog, panel) = (bounds(cx, "mate-dialog"), bounds(cx, "mc-dialog"));
    assert!((panel.left() - dialog.right() - px(1.)).abs() <= px(1.) && (panel.top() - dialog.top()).abs() <= px(1.), "beside the dialog: {dialog:?} {panel:?}");
    let shown = |cx: &mut TestAppContext, s: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(s).is_some();
    assert!(!shown(cx, "mcd-primary") && !shown(cx, "mcd-secondary"));
    let realign = bounds(cx, "mcd-realign").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(realign, gpui_kit::Modifiers::default());
    draw(cx, window);
    let (primary, secondary) = (bounds(cx, "mcd-primary"), bounds(cx, "mcd-secondary"));
    assert!(bounds(cx, "mcd-realign").bottom() <= primary.top() && primary.bottom() <= secondary.top(), "☑ Realign, then the Primary and Secondary axis entities");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_mc(w, cx))).unwrap();
    // (As a click in the graphics area: the keyboard leaves the box.)
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.focus_from_viewport(w, cx))).unwrap();
    draw(cx, window);
    let x = bounds(cx, "mc-clear-1").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(x, gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!(fields(cx)[..2], [Some(block), None], "× emptied the second chip");
    let focus = cx.update(|cx| view.read(cx).ui_state(cx)["focus"].clone());
    assert_eq!((focus["kind"].as_str(), focus["label"].as_str()), (Some("field"), Some("Mate connectors")), "× gives its box the keyboard (live asm371-chip-x-repick s8)");
    let box_active = cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.read(cx).ui_fields(cx)[1]["active"] == json!(true));
    assert!(box_active, "its box stays active for the refill");
}

/// Live2 (REQUESTS 18:30, dom dialog-animate): Animate… opens with Playback type "Reciprocate ▾" (its menu Single,
/// Reciprocate, Loop) and right beside it an icon button "Reverse playback" that turns the playback round, lit while on.
#[gpui::test]
fn the_animate_dialog_reads_reciprocate_and_its_icon_reverses_the_playback(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "anim-dialog");
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_open", json!({ "path": path.to_str().unwrap() }));
        let face = |ctx: &mut Ctx, i: &str, z: i32| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (a, b) = (face(&mut ctx, "Part 2 <1>", -1), face(&mut ctx, "Part 1 <1>", 1));
        call(&mut ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 2 <1>", "entity": a }, "b": { "instance": "Part 1 <1>", "entity": b } }));
    }
    let (window, view) = open_assembly_with_front(cx, &path);
    let undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).history_state(cx));
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.edit_step("Edit", cx, |_| {}))).unwrap();
    assert_eq!(undo(cx), (true, false));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_animation(w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(undo(cx), (false, false), "Undo off with Animate mate open (live asm433-rev-animate-play s13)");
    let playback = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).anim.as_ref().map(|a| (a.playback.label(), a.dir < 0.0)));
    assert_eq!(playback(cx), Some(("Reciprocate", false)), "a new Animate reciprocates, forwards");
    let bounds = |cx: &mut TestAppContext, s: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(s).unwrap_or_else(|| panic!("{s} not drawn"));
    let (select, reverse) = (bounds(cx, "anim-playback"), bounds(cx, "anim-reverse"));
    assert!(select.right() <= reverse.left() + px(1.) && (select.center().y - reverse.center().y).abs() <= px(3.), "Reverse playback right of the select: {select:?} {reverse:?}");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(select.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!(cx.update(|cx| crate::os_menu::open_labels(cx)), ["Single", "Reciprocate", "Loop"]);
    let row = bounds(cx, "menu:Reciprocate");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(reverse.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!(playback(cx), Some(("Reciprocate", true)), "the icon reversed the playback");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(reverse.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!(playback(cx), Some(("Reciprocate", false)), "and back");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_animation(w, cx))).unwrap();
    assert_eq!(undo(cx), (true, false), "Undo back once it is closed (s25)");
}

/// Live (asm433-slider-animate-limits, asm433-rev-animate-play): a mate with limits has "Apply limit position" above
/// "Reset"; the dialog's Current value reads as recorded once Play is pressed and stays at Stop; × puts the parts back.
#[gpui::test]
fn a_limited_mates_menu_and_the_animate_dialogs_buttons_are_lives(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "anim-play");
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_open", json!({ "path": path.to_str().unwrap() }));
        let face = |ctx: &mut Ctx, i: &str, z: i32| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (a, b) = (face(&mut ctx, "Part 2 <1>", -1), face(&mut ctx, "Part 1 <1>", 1));
        call(&mut ctx, "assembly_mate", json!({ "type": "revolute", "limits": { "rz": { "min": "0 deg", "max": "90 deg" } }, "a": { "instance": "Part 2 <1>", "entity": a }, "b": { "instance": "Part 1 <1>", "entity": b } }));
    }
    let (window, view) = open_assembly_with_front(cx, &path);
    let menu = cx.update(|cx| view.update(cx, |v, cx| {
        let id = v.assembly(cx).unwrap().mates[0].id;
        labels(&v.mate_menu(id, cx))
    }));
    assert_eq!(menu[..6], ["Rename", "Edit…", "—", "Apply limit position ▸", "Reset", "—"], "{menu:?}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_animation(w, cx))).unwrap();
    draw(cx, window);
    let current = |cx: &mut TestAppContext| {
        let state = cx.update(|cx| view.read(cx).ui_state(cx));
        state["dialog"]["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Current value").unwrap()["text"].as_str().unwrap().to_string()
    };
    let click = |cx: &mut TestAppContext, s: &'static str| {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(s).unwrap_or_else(|| panic!("{s} not drawn")).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    let places = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", view.read(cx).result.solved.placements));
    let before = places(cx);
    assert_eq!(current(cx), " ", "nothing before Play");
    click(cx, "anim-play");
    for _ in 0..3 {
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        cx.run_until_parked();
    }
    let shown = current(cx);
    assert!(shown.strip_suffix(" deg").is_some_and(|v| v.parse::<f64>().is_ok_and(|v| v > 0.)), "the value as it plays: {shown:?}");
    click(cx, "anim-stop");
    let (stopped, moved) = (current(cx), places(cx));
    assert_ne!(moved, before, "the part stands where Stop caught it");
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    assert_eq!((current(cx), places(cx)), (stopped, moved), "Stop holds it");
    click(cx, "anim-close");
    // The document is evaluated again 10 ms later.
    cx.executor().advance_clock(std::time::Duration::from_millis(20));
    cx.run_until_parked();
    assert!(cx.update(|cx| view.read(cx).anim.is_none()), "× closed the dialog");
    assert_eq!(places(cx), before, "and put the part back");
}

/// Live2 mates.json named_positions_panel (17:18): an assembly without named positions opens the panel on the how-to
/// text, its "Learn more about assembly named positions." link under it and "Add named position" in the footer; a click
/// there makes "Named position 1" and the how-to text goes.
#[gpui::test]
fn an_empty_named_positions_panel_says_what_they_are_and_adds_the_first(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "np-empty");
    let (window, view) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let bounds = |cx: &mut TestAppContext, s: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(s);
    let rail = bounds(cx, "rail-named").expect("the Named positions rail button");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(rail.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    let (text, learn, add) = (bounds(cx, "np-empty").expect("the how-to text"), bounds(cx, "np-learn").expect("its help link"), bounds(cx, "np-add").expect("Add named position"));
    assert!(text.contains(&learn.center()) && learn.bottom() <= add.top(), "the link under the text, the button in the footer: {text:?} {learn:?} {add:?}");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    let names = cx.update(|cx| view.read(cx).assembly(cx).map(|a| a.named_positions.iter().map(|p| p.name.clone()).collect::<Vec<_>>()));
    assert_eq!(names, Some(vec!["Named position 1".to_string()]));
    assert!(bounds(cx, "np-empty").is_none() && bounds(cx, "np-learn").is_none(), "the how-to text gone with the first position");
}

/// Live docver-1121: viewing a version, the Assembly's toolbar gives way to "Versions are view only. Viewing V1."
/// with Return to Main.
#[gpui::test]
fn a_version_shows_the_view_only_bar_in_place_of_the_toolbar(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-version-bar");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bar.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "assembly" }));
        call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
    }
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let bar = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("assembly-version-bar").is_some();
    assert!(!bar(cx), "no bar in the workspace");
    cx.update(|cx| {
        let doc = view.read(cx).doc.clone();
        doc.update(cx, |d, cx| {
            let v1 = d.session.store.list_versions().unwrap().into_iter().find(|v| v.name == "V1").unwrap().microversion;
            d.session.view_microversion(Some(v1)).unwrap();
            d.reloaded(cx);
        })
    });
    draw(cx, window);
    draw(cx, window);
    assert!(bar(cx), "the version's bar");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("vb-text Versions are view only. Viewing V1.").is_some(), "its words, with the full stop");
}

/// Qa ISOLATE-SHOW-INTERNAL-GEOMETRY (live asm/isolate-1122): Isolate's panel has ☐ Show internal geometry above ☐
/// Select transparent geometry (28 px rows, 220 × 231); the "Adjust opacity" knob starts at 30 % and keeps one position
/// per box state, also after a close; ticked, the isolated part is drawn again over the see-through ones (they show
/// through it as faint edges, lighter themselves); at the far left the others aren't drawn.
#[gpui::test]
fn isolate_shows_internal_geometry(cx: &mut TestAppContext) {
    use noshape_render::Drawable;
    let path = pattern_document(cx, "iso-internal");
    let (window, view) = open_assembly_with_front(cx, &path);
    let part1 = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 1 <1>").unwrap().id);
    let isolate = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| v.isolate_cmd(false, vec![part1], cx)));
        draw(cx, window);
    };
    isolate(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let (internal, select, panel) = (vcx.debug_bounds("asm-isolate-show-internal").expect("Show internal geometry"), vcx.debug_bounds("asm-isolate-select-transparent").expect("Select transparent geometry"), vcx.debug_bounds("asm-isolate-dialog").expect("the panel"));
    let f = |p: gpui_kit::Pixels| f32::from(p).round();
    if !noshape_ui::floating() {
        assert_eq!((f(select.origin.y - internal.origin.y), f(internal.size.height), f(panel.size.width), f(panel.size.height)), (28., 28., 220., 231.), "rows 28 px apart, the panel's size");
    }
    // (dimmed alphas, front copies, faint edges through)
    let look = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let scene = view.read(cx).viewport.read(cx).scene();
            let mut alphas: Vec<f32> = scene.instances.iter().filter(|i| matches!(i.drawable, Drawable::Mesh(_)) && i.color[3] < 0.999 && !i.lod_box).map(|i| (i.color[3] * 1000.).round() / 1000.).collect();
            alphas.dedup();
            let fronts = scene.instances.iter().filter(|i| matches!(i.drawable, Drawable::Mesh(_)) && i.over_transparent).count();
            let faint = scene.instances.iter().filter(|i| matches!(i.drawable, Drawable::Lines(_)) && i.hidden_only && i.color[3] < 0.1).count();
            (alphas, fronts > 0, faint > 0)
        })
    };
    let knob = |cx: &mut TestAppContext, internal: bool| cx.update(|cx| crate::isolate_ui::remembered_knob(internal, cx));
    let ticked = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.iso_internal);
    assert_eq!(knob(cx, false), 0.3, "the knob starts at 30 %");
    assert_eq!(look(cx), (vec![0.27], false, false), "unticked: the others at 0.9 × 30 %, normal depth");
    cx.update(|cx| crate::isolate_ui::remember_knob(false, 0.6, false, cx));
    let click = |cx: &mut TestAppContext| {
        let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("asm-isolate-show-internal").expect("the box");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    click(cx);
    assert!(ticked(cx), "ticked");
    assert_eq!(look(cx), (vec![0.149], true, true), "ticked at its own 30 %: lighter, the part over them, their edges faint through it");
    cx.update(|cx| {
        crate::isolate_ui::remember_knob(true, 0.0, false, cx);
        view.update(cx, |v, cx| v.rebuild_scene(false, cx));
    });
    draw(cx, window);
    assert_eq!(look(cx), (vec![], true, false), "far left: the others not drawn");
    click(cx);
    assert!(!ticked(cx) && knob(cx, false) == 0.6, "unticked: back to its own 60 %");
    cx.update(|cx| view.update(cx, |v, cx| v.exit_isolate(cx)));
    isolate(cx);
    assert!(!ticked(cx) && knob(cx, false) == 0.6 && knob(cx, true) == 0.0, "a new Isolate: unticked, both kept");
}

/// Live workflows-1123 04 s5-9 / 05 s5 (qa FEEL-ASM-PATTERN-PICK-LOOK): an entity picked into a pattern's direction
/// lights alone: no #ffa033 band on its part (ours outlined all of Part 1, and drew the pick's triad).
#[gpui::test]
fn a_pattern_direction_pick_lights_only_its_entity(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "pattern-pick-look");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.open_pattern(super::PatternDialogKind::Linear, w, cx);
            let part = v.assembly(cx).unwrap().instances[0].id;
            let p = v.pattern.as_mut().unwrap();
            p.active = Some(0);
            p.axis = Some(noshape_model::assembly::MateConnectorRef { instance: part, ..noshape_model::assembly::MateConnectorRef::origin() });
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let banded = cx.update(|cx| view.read(cx).viewport.read(cx).scene().body_outline);
    assert!(!banded, "no instance band for a pattern field's pick");
    assert!(cx.update(|cx| !view.read(cx).origin_as_triad(cx)), "the ringed origin, no axes");
}

/// Live workflows-1123 05 s10: Second direction ticked with Direction filled activates the empty second Direction, and
/// the pattern still builds (its preview stays) while that field is empty.
#[gpui::test]
fn ticking_second_direction_activates_its_empty_field_and_keeps_the_pattern(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "pattern-second-dir");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.open_pattern(super::PatternDialogKind::Linear, w, cx);
            let asm = v.assembly(cx).unwrap();
            let (part, seed) = (asm.instances[0].id, asm.instances[1].id);
            let p = v.pattern.as_mut().unwrap();
            p.seeds = vec![seed];
            p.active = Some(0);
            p.axis = Some(noshape_model::assembly::MateConnectorRef { instance: part, ..noshape_model::assembly::MateConnectorRef::origin() });
            p.second = true;
            p.activate_new_direction(1);
            assert_eq!(p.active, Some(1), "the empty second Direction takes the picks");
            let s = v.pattern.as_ref().unwrap();
            assert!(v.pattern_from_session(s, cx).is_ok(), "an empty second direction is left out");
        })
    })
    .unwrap();
}

/// Live workflows-1123 05 s5: a direction picked in the graphics previews the pattern at once (the evaluation asked
/// for, not left to the next edit).
#[gpui::test]
fn a_picked_pattern_direction_previews_at_once(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "pattern-pick-preview");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.open_pattern(super::PatternDialogKind::Linear, w, cx);
            let asm = v.assembly(cx).unwrap();
            let (part, seed) = (asm.instances[0].id, asm.instances[1].id);
            let p = v.pattern.as_mut().unwrap();
            p.seeds = vec![seed];
            p.active = Some(0);
            v.ui.eval_requested = false;
            v.deliver_connector(noshape_model::assembly::MateConnectorRef { instance: part, ..noshape_model::assembly::MateConnectorRef::origin() }, w, cx);
            assert!(v.pattern.as_ref().unwrap().axis.is_some(), "the direction taken");
            assert!(v.ui.eval_requested, "the preview's evaluation asked for");
        })
    })
    .unwrap();
}

/// Live qa/mistakes-1125 batch 3: a Fastened whose connector doesn't resolve (its face gone) is in error ("Mate cannot
/// resolve mate connectors."); reopened, that chip reads "Missing mate connector of <instance>" in red and ✓ is off.
#[gpui::test]
fn an_unresolved_mates_chips_say_missing_mate_connector_of_their_instance(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-unresolved");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap(), "length_unit": "mm" }));
        for (tool, points) in [("corner_rectangle", json!([[0, 0], [40, 30]])), ("circle", json!([[70, 15], [75, 15]]))] {
            let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
            let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": tool, "points": points }));
            let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r.get("id").unwrap_or(r).clone()).collect();
            call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
        }
        for part in ["Part 1", "Part 2"] {
            call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": part }));
        }
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(&mut ctx, "Part 1 <1>"), top(&mut ctx, "Part 2 <1>"));
        call(&mut ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
        // A taller, wider boss added over the pin: its top face (Part 2's connector) is gone.
        let sk = call(&mut ctx, "sketch_create", json!({ "tab": "Part Studio 1", "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "circle", "points": [[70, 15], [78, 15]] }));
        let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r.get("id").unwrap_or(r).clone()).collect();
        call(&mut ctx, "feature_add", json!({ "tab": "Part Studio 1", "type": "extrude", "params": { "entities": regions, "depth": "20 mm", "operationType": "ADD" } }));
    }
    let (window, view) = open_assembly(cx, &path);
    draw(cx, window);
    let message = cx.update(|cx| view.read(cx).result.mates.first().map(|m| (m.ok, m.message.clone())));
    assert_eq!(message, Some((false, Some("Mate cannot resolve mate connectors.".to_string()))), "the mate in error");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let id = v.result.mates[0].id;
        v.edit_mate(id, w, cx);
    }))
    .unwrap();
    // The reopened mate's evaluation (its debounce) comes back.
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    let (chips, pale) = cx.update(|cx| {
        let d = view.read(cx).mate.as_ref().expect("the mate's dialog").dialog.read(cx);
        let chips: Vec<(String, bool)> = (0..2).filter_map(|i| d.field(i).map(|c| (d.field_text(i, c).to_string(), d.unresolved.contains_key(&i)))).collect();
        (chips, d.accept_pale(cx))
    });
    let red = |s: &str| (s.to_string(), true);
    assert!(chips.contains(&red("Missing mate connector of Part 2 <1>")) && chips.iter().filter(|c| c.1).count() == 1, "(chip, red): {chips:?}");
    assert!(pale, "✓ off");
}

/// qa FEEL-MC-ARC-PICK-VERTEX-ASM (live hobbyist-1125 "Hinge", a knuckle's 270 degree arc): the connector previewed
/// and taken over an arc edge is its centre, even 3 mm from the arc's end (ours took the end vertex).
#[gpui::test]
fn an_arc_edges_connector_is_its_centre_near_its_end(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-ui-arc-centre");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap(), "length_unit": "mm" }));
        let extrude = |ctx: &mut Ctx, shape: Value, op: &str| {
            let sk = call(ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
            let d = call(ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [shape] }));
            let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
            call(ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": op, "symmetric": op == "REMOVE", "endBound": if op == "REMOVE" { "THROUGH_ALL" } else { "BLIND" } } }));
        };
        extrude(&mut ctx, json!({ "tool": "circle", "points": [[0, 0], [5, 0]] }), "NEW");
        extrude(&mut ctx, json!({ "tool": "corner_rectangle", "points": [[0, 0], [10, 10]] }), "REMOVE");
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    }
    let (window, view) = open_assembly(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let id = instance(v, "Part 1 <1>", cx);
            let occ = v.result.occurrences.iter().position(|o| o.top() == id).unwrap();
            let (transform, arc) = {
                let o = &v.result.occurrences[occ];
                let edges = o.context.body(&o.body).unwrap().shape.edges();
                // The top 270 degree arc (r 5 mm at z 10 mm).
                let k = edges
                    .iter()
                    .position(|e| e.endpoints().is_ok_and(|(a, b)| a.z > 0.009 && b.z > 0.009) && e.length().is_ok_and(|l| (l - 0.0075 * std::f64::consts::PI).abs() < 1e-6))
                    .unwrap_or_else(|| panic!("the top arc: {:?}", edges.iter().map(|e| (e.endpoints().ok(), e.length().ok())).collect::<Vec<_>>()));
                (o.transform, o.edge_refs[k].clone())
            };
            let centre = glam::DVec3::new(0.0, 0.0, 0.01);
            // 3 mm along it from its end at (5, 0).
            let near_end = glam::DVec3::new(0.005 * (-0.6f64).cos(), 0.005 * (-0.6f64).sin(), 0.01);
            v.pointer = v.viewport.read(cx).project(transform.transform_point3(near_end)).expect("on screen");
            v.hover = Some(AsmPickTarget { path: vec![id], reference: arc, kind: PickKind::Edge, occ, anchor: None });
            v.update_inference(cx);
            let (_, _, cands) = v.infer.clone().expect("the arc's points");
            let c = &cands[v.infer_choice.expect("a choice")];
            assert!(c.frame.origin.distance(centre) < 1e-6, "the arc's centre, not its end: {:?} ({:?})", c.frame.origin, c.reference);
            // The click takes what the preview shows.
            let units = v.units(cx);
            let taken = v.result.connector_world(&c.connector(&[id]), &units).expect("the connector");
            assert!(taken.origin.distance(transform.transform_point3(centre)) < 1e-6, "taken at the centre: {:?}", taken.origin);
        })
    })
    .unwrap();
}

/// Live hover-list-1122 a03 (FEEL-ASM-ORIGIN-ROW-HOVER): the pointer on the Origin row lights the origin (its ring
/// over a light orange disc, asm_scene); off the row it is black again.
#[gpui::test]
fn hovering_the_origin_row_lights_the_origin(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "origin-row-hover");
    draw(cx, window);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.origin_row_hover);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds("asm-origin-row").expect("the Origin row");
    vcx.simulate_mouse_move(row.center(), None, gpui_kit::Modifiers::default());
    draw(cx, window);
    let on = lit(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(row.center() + Point::new(px(0.), row.size.height * 3.), None, gpui_kit::Modifiers::default());
    draw(cx, window);
    assert_eq!((on, lit(cx)), (true, false), "the origin lit on the row, not off it");
}

/// Live asm-hover-matrix-1128 s6c / s6d (ASM-ORIGIN-VIEWPORT-HOVER-SELECT): the Origin row clicked selects the origin
/// alone (the row selected, the selection "Origin", a FEATURE), Shift on it takes it out again.
#[gpui::test]
fn clicking_the_origin_row_selects_the_origin(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "origin-row-click");
    draw(cx, window);
    cx.update(|cx| view.update(cx, |v, cx| v.selected = vec![instance(v, "Part 1 <1>", cx)]));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds("asm-origin-row").expect("the Origin row");
    vcx.simulate_click(row.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    let (on, items, others) = cx.update(|cx| {
        let v = view.read(cx);
        (v.ui.origin_selected, v.ui_state(cx)["selection"]["items"].clone(), v.selected.len())
    });
    assert!(on && others == 0, "the origin alone selected ({others} instances kept)");
    assert_eq!(items, serde_json::json!([{ "kind": "FEATURE", "owner": null, "id": "Origin" }]));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_click(row.center(), gpui_kit::Modifiers::shift());
    draw(cx, window);
    assert!(!cx.update(|cx| view.read(cx).ui.origin_selected), "Shift on the selected row takes it out");
}

/// Live asm/hinge-limits-1125: a Revolute turned 40° keeps its angle on a ✓ with nothing changed; any real edit puts it
/// back to 0, clamped into its limits: 10/110 → 10° (the min), −120/110 → 0°; Undo brings 40° back.
#[gpui::test]
fn an_edited_revolute_goes_home_into_its_limits(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "edit-home");
    let settle = |cx: &mut TestAppContext| {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    settle(cx);
    let id = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").id);
    let angle = |cx: &mut TestAppContext| {
        settle(cx);
        cx.update(|cx| view.read(cx).result.mates.iter().find(|m| m.id == id).map(|m| m.values[0].to_degrees()).unwrap())
    };
    // Turned to 40° (as a drag leaves it).
    cx.update(|cx| view.update(cx, |v, cx| {
        let solved = v.result.prepared.solve(&noshape_model::assembly::eval::SolveOptions { locks: vec![(id, [40f64.to_radians(), 0.0, 0.0, 0.0])], ..Default::default() });
        v.apply_solved(solved, cx);
        v.edit("Move", cx, |_| {});
    }));
    assert!((angle(cx) - 40.0).abs() < 1e-6, "turned to 40°: {}", angle(cx));
    let edit = |limits: Option<(&'static str, &'static str)>, cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_mate(id, w, cx))).unwrap();
        settle(cx);
        if let Some((lo, hi)) = limits {
            cx.update_window(window, |_, w, cx| {
                let dialog = view.read(cx).mate.as_ref().unwrap().dialog.clone();
                dialog.update(cx, |d, cx| {
                    d.type_limit("rz", false, lo, true, w, cx);
                    d.type_limit("rz", true, hi, true, w, cx);
                });
            })
            .unwrap();
            settle(cx);
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_mate(w, cx))).unwrap();
        angle(cx)
    };
    let undo = |cx: &mut TestAppContext| {
        let doc = cx.update(|cx| view.read(cx).doc.clone());
        cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
        angle(cx)
    };
    assert!((edit(None, cx) - 40.0).abs() < 1e-6, "✓ with nothing changed keeps 40°");
    assert!((edit(Some(("10", "110")), cx) - 10.0).abs() < 1e-6, "limits 10/110: home 0 clamped to the min");
    assert!((undo(cx) - 40.0).abs() < 1e-6, "Undo: 40° back");
    assert!(edit(Some(("-120", "110")), cx).abs() < 1e-6, "limits −120/110: home 0");
}

/// A new mate's moving part reads at its preview once both connectors are picked, as drawn (live's viewer reading:
/// asm26-hinge-*, asm26-fastened-infer-*). Over REST (older recordings) a Slider's did on two free parts
/// (asm-import-step-slider-pin-on-r4-fillet-ok s16); onto a fixed part (ps125 slider-offset-flip-ok s3) and a new
/// Fastened's it stayed where it is stored until ✓: `restTransform` keeps that.
#[gpui::test]
fn a_new_mates_preview_reads_in_the_state_rest_kept_it_stored_onto_a_fixed_part(cx: &mut TestAppContext) {
    for (t, name, fix, reads_preview) in [(MateType::Slider, "mate-state-slider", false, true), (MateType::Slider, "mate-state-slider-fixed", true, false), (MateType::Fastened, "mate-state-fastened", false, false)] {
        let (window, view) = pattern_assembly(cx, name);
        if fix {
            cx.update(|cx| view.update(cx, |v, cx| {
                let id = instance(v, "Part 1 <1>", cx);
                v.edit("Fix", cx, |a| {
                    if let Some(i) = a.instances.iter_mut().find(|i| i.id == id) {
                        i.fixed = true;
                    }
                });
            }));
        }
        let read = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["assembly"]["instances"].clone());
        let stored = read(cx);
        let solved = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.solved.placements.clone());
        let before = solved(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.start_mate(t, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        }))
        .unwrap();
        let moved = |cx: &mut TestAppContext| {
            let now = solved(cx);
            now.iter().any(|(id, p)| before.iter().find(|(b, _)| b == id).is_none_or(|(_, q)| (glam::DVec3::from(p.translation) - glam::DVec3::from(q.translation)).length() > 1e-5 || glam::DQuat::from_array(p.rotation).dot(glam::DQuat::from_array(q.rotation)).abs() < 1.0 - 1e-9))
        };
        for _ in 0..600 {
            if moved(cx) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            cx.run_until_parked();
        }
        draw(cx, window);
        let placements = cx.update(|cx| format!("{:?}", view.read(cx).result.solved.placements));
        assert!(moved(cx), "{t:?} (fixed {fix}): the preview moves a part: {placements}");
        let now = read(cx);
        let drawn = |v: &serde_json::Value| v.as_array().map(|a| a.iter().map(|i| i["transform"].clone()).collect::<Vec<_>>());
        assert_ne!(drawn(&now), drawn(&stored), "{t:?} (fixed {fix}): the state reads the preview");
        let rest = now.as_array().is_some_and(|a| a.iter().any(|i| i.get("restTransform").is_some()));
        assert_eq!(rest, !reads_preview, "{t:?} (fixed {fix}): REST kept it stored");
    }
}

/// Live asm26-group-row-menu (behaviours 27692 / 27696): Group 1's row menu, hidden (as made) and shown, less "Add
/// comment": Hide instances after Show / Hide, Dynamic suppression after Suppress, no Expand / Collapse; Hide instances
/// hides both members and an expression set to false suppresses the group.
#[gpui::test]
fn a_groups_row_menu_is_lives(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "group-menu");
    let sep = "—";
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (block, pin) = (instance(v, "Part 1 <1>", cx), instance(v, "Part 2 <1>", cx));
            v.selected.clear();
            v.create_group(cx);
            v.toggle_group_member(block, cx);
            v.toggle_group_member(pin, cx);
            v.accept_group(cx);
            let g = v.assembly(cx).unwrap().groups[0].clone();
            let tail = ["Isolate…", "Make transparent…", "Suppress", "Dynamic suppression ▸", sep, "Add selection to folder…", sep, "Delete"];
            let hidden: Vec<String> = ["Rename", "Edit…", sep, "Show", "Hide instances", "Show all mates"].into_iter().chain(tail).map(String::from).collect();
            assert_eq!(labels(&v.mate_menu(g.id, cx)), hidden, "hidden");
            v.set_mates_hidden(vec![g.id], false, cx);
            let shown: Vec<String> = ["Rename", "Edit…", sep, "Hide", "Hide instances", "Hide other mates", "Hide all mates"].into_iter().chain(tail).map(String::from).collect();
            assert_eq!(labels(&v.mate_menu(g.id, cx)), shown, "shown");
            v.set_hidden(g.instances.clone(), true, cx);
            assert!(v.assembly(cx).unwrap().instances.iter().filter(|i| g.instances.contains(&i.id)).all(|i| i.hidden), "Hide instances");
            v.set_dynamic_suppression(super::props::DynTarget::Mate(g.id), Some("1 > 2".into()), cx);
        });
    })
    .unwrap();
    cx.run_until_parked();
    cx.update(|cx| {
        let v = view.read(cx);
        let g = v.assembly(cx).unwrap().groups[0].clone();
        assert_eq!(v.assembly(cx).unwrap().unsuppressed_if.get(&g.id).map(String::as_str), Some("1 > 2"), "the expression kept");
        let menu = labels(&v.mate_menu(g.id, cx));
        assert!(menu.windows(2).any(|w| w == ["Unsuppress", "Edit dynamic suppression ▸"]), "set: {menu:?}");
    });
}

/// Live asm26-replicate-timed s14 / asm26-hinge-limits-ok s28: a healthy pattern row's tooltip is its name; a Revolute
/// with limits set lists "Limits" without their values (they sit in the flyout's boxes).
#[gpui::test]
fn a_pattern_rows_tooltip_is_its_name_a_limited_mates_leaves_out_the_values(cx: &mut TestAppContext) {
    let (window, _view) = pattern_assembly(cx, "pattern-row-tip");
    draw(cx, window);
    crate::ui_script::clear_tooltip();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("pattern-row Linear pattern 1").expect("Linear pattern 1's row");
    vcx.simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(1500));
    draw(cx, window);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Linear pattern 1"));

    let path = two_parts_document(cx, "revolute-limits-tip", |ctx| {
        let face = |ctx: &mut Ctx, i: &str, q: Value| {
            let mut q = q;
            q["instance"] = json!(i);
            call(ctx, "assembly_entities", q)["faces"][0]["id"].clone()
        };
        let pin = face(ctx, "Part 2 <1>", json!({ "kind": "faces", "surface": "cylinder" }));
        let top = face(ctx, "Part 1 <1>", json!({ "kind": "faces", "normal": [0, 0, 1] }));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 2 <1>", "entity": pin }, "b": { "instance": "Part 1 <1>", "entity": top } }));
        call(ctx, "assembly_mate", json!({ "mate": "Revolute 1", "limits": { "rz": { "min": "-45 deg", "max": "90 deg" } } }));
    });
    let (_window, view) = open_assembly(cx, &path);
    cx.update(|cx| {
        let v = view.read(cx);
        let m = v.assembly(cx).unwrap().mates[0].clone();
        assert!(!m.limits.is_empty(), "limits set");
        assert_eq!(v.mate_tooltip(&m), "Revolute 1 (Hidden)\nRevolute\nOffset\nLimits");
    });
}

/// Live asm433-rev-limits-drag-undo s28-s37, hm1224-asm-multidrag2 s193-s196: a part dragged against its mate's limit moves
/// nothing and adds no Undo step; dragged the other way it turns, one step, also when it is brought back to where it was
/// (live hm1228-asm-draglim-parallel s214: Undo is on and Redo gone; s217: Undo moves nothing).
#[gpui::test]
fn a_drag_against_a_mates_limit_adds_no_undo_step(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use glam::DVec3;
    use gpui_kit::Modifiers;
    let path = two_parts_document(cx, "limit-drag-undo", |ctx| {
        let face = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (face(ctx, "Part 1 <1>"), face(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
        call(ctx, "assembly_mate", json!({ "mate": "Revolute 1", "limits": { "rz": { "min": "0 deg", "max": "90 deg" } } }));
    });
    let (window, view) = open_assembly(cx, &path);
    let settle = |cx: &mut TestAppContext| {
        for _ in 0..5 {
            cx.executor().advance_clock(std::time::Duration::from_millis(100));
            cx.run_until_parked();
            draw(cx, window);
        }
    };
    settle(cx);
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.set_fixed(vec![instance(v, "Part 2 <1>", cx)], true, cx))).unwrap();
    settle(cx);
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let steps = |cx: &mut TestAppContext| cx.update(|cx| doc.read(cx).session.undo_len());
    let at = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.result.solved.placement(instance(v, "Part 1 <1>", cx)).unwrap().to_dmat4()
    });
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ev, w, cx);
            })
        })
        .unwrap();
    };
    let mut moved = Vec::new();
    for side in [-1.0, 1.0] {
        let (from, to) = cx.update(|cx| {
            let v = view.read(cx);
            let (lo, hi) = v.result.instance_bounds(instance(v, "Part 1 <1>", cx)).unwrap();
            let grab = DVec3::new(hi.x - 0.1 * (hi.x - lo.x), (lo.y + hi.y) * 0.5, hi.z);
            let vp = v.viewport.read(cx);
            (vp.project(grab).unwrap(), vp.project(grab + DVec3::Y * (side * 0.6 * (hi.x - lo.x))).unwrap())
        });
        let (steps0, at0) = (steps(cx), at(cx));
        event(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
        // (A drag starts past 2 px and 50 ms.)
        std::thread::sleep(std::time::Duration::from_millis(60));
        for k in 1..=4 {
            event(cx, ViewportEvent::ToolDrag { position: from.lerp(to, k as f64 / 4.0) });
            settle(cx);
        }
        event(cx, ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() });
        settle(cx);
        let turned = !at(cx).abs_diff_eq(at0, 1e-6);
        assert_eq!(steps(cx) - steps0, usize::from(turned), "a step only when it moved (to side {side}: {turned})");
        moved.push(turned);
        if turned {
            cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
            settle(cx);
            // Dragged away and back to where it was: a step of its own, so Undo takes no earlier change.
            event(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
            std::thread::sleep(std::time::Duration::from_millis(60));
            for k in [2, 4, 2, 0] {
                event(cx, ViewportEvent::ToolDrag { position: from.lerp(to, f64::from(k) / 4.0) });
                settle(cx);
            }
            event(cx, ViewportEvent::ToolUp { position: from, modifiers: Modifiers::default() });
            settle(cx);
            assert!(at(cx).abs_diff_eq(at0, 1e-6), "back where it was");
            assert_eq!(steps(cx) - steps0, 1, "there and back is a step");
        }
    }
    assert_eq!(moved.iter().filter(|m| **m).count(), 1, "one way is the limit: {moved:?}");
}

/// A part on a Ball pulled past its 30° cone stands the same however often the pointer is read, 5 moves or 50, and whatever
/// way it came; back inside the limit it stands where a drag straight there puts it. One Undo takes the drag back.
#[gpui::test]
fn a_ball_past_its_limit_stands_the_same_after_5_moves_and_50(cx: &mut TestAppContext) {
    use crate::viewport::ViewportEvent;
    use glam::{DMat4, DVec2, DVec3};
    use gpui_kit::Modifiers;
    let path = two_parts_document(cx, "ball-limit-steady", |ctx| {
        let mut face = |i: &str, z: i32| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, z] }))["faces"][0]["id"].clone();
        let (a, b) = (face("Part 2 <1>", -1), face("Part 1 <1>", 1));
        call(ctx, "assembly_mate", json!({ "type": "ball", "a": { "instance": "Part 2 <1>", "entity": a }, "b": { "instance": "Part 1 <1>", "entity": b } }));
        call(ctx, "assembly_mate", json!({ "mate": "Ball 1", "limits": { "cone": { "max": "30 deg" } } }));
    });
    let (window, view) = open_assembly(cx, &path);
    let settle = |cx: &mut TestAppContext| {
        for _ in 0..5 {
            cx.executor().advance_clock(std::time::Duration::from_millis(100));
            cx.run_until_parked();
            draw(cx, window);
        }
    };
    settle(cx);
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.set_fixed(vec![instance(v, "Part 1 <1>", cx)], true, cx))).unwrap();
    settle(cx);
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let steps = |cx: &mut TestAppContext| cx.update(|cx| doc.read(cx).session.undo_len());
    let at = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.result.solved.placement(instance(v, "Part 2 <1>", cx)).unwrap().to_dmat4()
    });
    let (rest, steps0) = (at(cx), steps(cx));
    let from = cx.update(|cx| {
        let v = view.read(cx);
        let (lo, hi) = v.result.instance_bounds(instance(v, "Part 2 <1>", cx)).unwrap();
        v.viewport.read(cx).project(DVec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, hi.z)).unwrap()
    });
    // The pose once the pointer has gone through these places, in this many moves to each.
    let dragged = |cx: &mut TestAppContext, through: &[DVec2], moves: usize| {
        let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ev, w, cx);
                })
            })
            .unwrap();
            cx.run_until_parked();
        };
        event(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
        // (A drag starts past 2 px and 50 ms.)
        std::thread::sleep(std::time::Duration::from_millis(60));
        let mut last = from;
        for by in through {
            for k in 1..=moves {
                event(cx, ViewportEvent::ToolDrag { position: last.lerp(from + *by, k as f64 / moves as f64) });
            }
            last = from + *by;
        }
        settle(cx);
        event(cx, ViewportEvent::ToolUp { position: last, modifiers: Modifiers::default() });
        settle(cx);
        let pose = at(cx);
        assert_eq!(steps(cx), steps0 + 1, "one Undo step");
        cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
        settle(cx);
        assert!(at(cx).abs_diff_eq(rest, 1e-9), "Undo puts the part back at rest");
        pose
    };
    let tilt = |pose: &DMat4| pose.transform_vector3(DVec3::Z).angle_between(rest.transform_vector3(DVec3::Z)).to_degrees();
    // (Pulled straight up, the part leans less: the pointer leaves its reach along the cone's own axis.)
    for (way, at_limit) in [(DVec2::new(1.0, 0.0), true), (DVec2::new(-0.6, 0.8), true), (DVec2::new(0.0, -1.0), false)] {
        let (out, near) = (way * 220.0, way * 15.0);
        let few = dragged(cx, &[out], 5);
        let lean = tilt(&few);
        assert!(lean < 30.1 && (lean > 29.9 || !at_limit), "{way:?}: at the limit, {lean}°");
        for (how, pose) in [("50 moves", dragged(cx, &[out], 50)), ("a way round", dragged(cx, &[out.perp(), out], 10))] {
            assert!(pose.abs_diff_eq(few, 1e-9), "{way:?}: {how} and 5 moves differ: {pose:?} {few:?}");
        }
        let (back, straight) = (dragged(cx, &[out, near], 10), dragged(cx, &[near], 5));
        assert!((1.0..29.0).contains(&tilt(&straight)), "{way:?}: inside the limit, {}°", tilt(&straight));
        assert!(back.abs_diff_eq(straight, 1e-9), "{way:?}: back inside the limit, the part is with the pointer: {back:?} {straight:?}");
    }
}

/// An assembly with a part whose Extrude is suppressed in the Part Studio, worked out.
fn with_a_part_gone(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let path = two_parts_document(cx, name, |ctx| {
        let tab = json!("Part Studio 1");
        let sk = call(ctx, "sketch_create", json!({ "tab": tab, "plane": "plane:top" }))["sketch"].clone();
        let d = call(ctx, "sketch_draw", json!({ "tab": tab, "sketch": sk, "shapes": [{ "tool": "circle", "points": [[120, 10], [125, 10]] }] }));
        let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(ctx, "feature_add", json!({ "tab": tab, "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 3" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 3 <1>"), top(ctx, "Part 1 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 3 <1>", "entity": a }, "b": { "instance": "Part 1 <1>", "entity": b } }));
        call(ctx, "feature_suppress", json!({ "tab": tab, "features": ["Extrude 2"], "suppressed": true }));
    });
    let (window, view) = open_assembly(cx, &path);
    for _ in 0..600 {
        if cx.update(|cx| !view.read(cx).result.mates.is_empty()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.run_until_parked();
    }
    (window, view)
}

/// Live asm26-broken-suppress s36: with its part's Extrude suppressed in the Part Studio, the instance's row reads
/// "error" (red in the list) as its Fastened's.
#[gpui::test]
fn an_instance_whose_part_is_gone_reads_in_error(cx: &mut TestAppContext) {
    let (_window, view) = with_a_part_gone(cx, "instance-part-gone");
    let state = cx.update(|cx| view.read(cx).ui_state(cx));
    let rows = state["features"]["rows"].as_array().unwrap();
    let st = |n: &str| rows.iter().find(|r| r["name"] == n).map(|r| r["state"].clone());
    assert_eq!((st("Part 3 <1>"), st("Part 1 <1>"), st("Fastened 1")), (Some(json!("error")), Some(json!("ok")), Some(json!("error"))), "{}", state["features"]);
}

/// The arrow disc on the assembly's own row stands in the place its icon leaves.
#[gpui::test]
fn the_roots_error_mark_stands_in_the_place_its_icon_leaves(cx: &mut TestAppContext) {
    let name = "the_roots_error_mark_stands_in_the_place_its_icon_leaves";
    if noshape_ui_test_support::run_in_each_theme(module_path!(), name, crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, _view) = with_a_part_gone(cx, "new-look-root-mark");
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let cell = vcx.debug_bounds("asm-root-icon").expect("the assembly's icon");
    let mark = vcx.debug_bounds("asm-error").expect("its mark");
    let cut = crate::ui::mark_cut(16., cell.size.width.into(), crate::ui::IconMark::ErrorWithin);
    let beside = (cell.size.width - px(16.)) / 2.;
    assert_eq!((cell.size.width, cell.size.height), (px(noshape_ui::t().size.xs.height), px(16.)));
    assert_eq!((mark.size.width, mark.size.height), (px(cut.side), px(cut.side)));
    assert_eq!((cell.right() - beside - mark.right(), cell.bottom() - mark.bottom()), (px(cut.right), px(cut.bottom)));
}

/// Live hm1222-userflow5 s70, s75: a mate dialog's checkbox shows its name, an offset box its name and value.
#[gpui::test]
fn a_mate_dialogs_offset_shows_its_name_and_value(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "mate-offset-tips");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let (a, b) = (face_connector(v, "Part 1 <1>", true, cx), face_connector(v, "Part 2 <1>", false, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
        })
    })
    .unwrap();
    let tip_at = |cx: &mut TestAppContext, selector: &'static str, click: bool| {
        draw(cx, window);
        crate::ui_script::clear_tooltip();
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(selector).unwrap_or_else(|| panic!("no {selector}")).center();
        if click {
            vcx.simulate_click(at, gpui_kit::Modifiers::default());
            return None;
        }
        vcx.simulate_mouse_move(at, None, gpui_kit::Modifiers::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(1500));
        draw(cx, window);
        crate::ui_script::shown_tooltip()
    };
    assert_eq!(tip_at(cx, "mate-offset", false).as_deref(), Some("Offset"));
    tip_at(cx, "mate-offset", true);
    assert_eq!(tip_at(cx, "value Offset Z distance: 0 mm", false).as_deref(), Some("Offset Z distance: 0 mm"));
    assert_eq!(tip_at(cx, "value Rotation angle: 0 deg", false).as_deref(), Some("Rotation angle: 0 deg"));
}

/// Live msa436-mate-connector-vertex s10-s20: a mate connector selected in the list reads as the point it is at, with a
/// face as their distance (a vertex in live, msa436-mate-connector-face); Measure lists it first and leaves both selected as it closes.
#[gpui::test]
fn a_selected_mate_connector_is_measured_from_its_origin(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "measure-connector", |ctx| {
        let top = call(ctx, "assembly_entities", json!({ "instance": "Part 1 <1>", "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        call(ctx, "assembly_mate_connector", json!({ "on": { "instance": "Part 1 <1>", "entity": top, "inference": "center" } }));
    });
    let (window, view) = open_assembly(cx, &path);
    let settled = |cx: &mut TestAppContext| {
        for _ in 0..4 {
            draw(cx, window);
            cx.run_until_parked();
        }
    };
    let rows = |rows: &[(String, noshape_model::regen::measure::Measurement)]| rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>();
    let id = cx.update(|cx| view.update(cx, |v, cx| {
        let id = v.assembly(cx).unwrap().connectors[0].id;
        v.selected_mate = Some(id);
        cx.notify();
        id
    }));
    settled(cx);
    let alone = cx.update(|cx| rows(&view.read(cx).ui.entity_measure));
    assert_eq!(alone.first().map(String::as_str), Some("Point"), "{alone:?}");
    cx.update(|cx| view.update(cx, |v, cx| {
        let inst = instance(v, "Part 2 <1>", cx);
        let occ = v.result.occurrences.iter().find(|o| o.top() == inst).unwrap();
        let face = occ.face_refs[0].clone();
        v.selected = vec![inst];
        v.ui.entity_sel = vec![(vec![inst], face)];
        cx.notify();
    }));
    settled(cx);
    let pair = cx.update(|cx| rows(&view.read(cx).ui.entity_measure));
    assert_eq!(pair.first().map(String::as_str), Some("Min dist"), "{pair:?}");
    let toggle = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, cx| v.toggle_measure(cx)));
    toggle(cx);
    settled(cx);
    let (chips, panel) = cx.update(|cx| (view.read(cx).measure_chips(cx).unwrap(), rows(&view.read(cx).ui.measure_result)));
    assert_eq!(chips, ["Mate connector 1 of Part 1 <1>", "Face of Part 2 <1>"]);
    assert_eq!(panel.first().map(String::as_str), Some("Min dist"), "{panel:?}");
    toggle(cx);
    assert_eq!(cx.update(|cx| (view.read(cx).selected_mate, view.read(cx).ui.entity_sel.len())), (Some(id), 1), "both stay selected");
}

/// Live exp377-asm-tab: Export… of an empty assembly's tab says there is no geometry, with Cancel alone.
#[gpui::test]
fn an_empty_assemblys_export_has_no_geometry(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "export-empty", |ctx| {
        call(ctx, "assembly_delete", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"] }));
    });
    let (window, view) = open_assembly(cx, &path);
    assert_eq!(cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.len()), 0);
    // (The Export dialog itself is the app's hook, a stub here: this one is the notice.)
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_export_all(w, cx))).unwrap();
    let shown = cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::has_active_dialog(w, cx)).unwrap();
    assert!(shown, "the notice is open");
}

/// Live2 hm1223-explodeflip, live ex135-specify-direction s16: Specify direction with nothing picked reads red and shows
/// the flip right of Direction; the flip turns the step round, a second one back, and an opened step keeps it.
#[gpui::test]
fn an_explode_steps_flip_turns_it_round_and_is_kept(cx: &mut TestAppContext) {
    use noshape_model::assembly::{ExplodeStep, ExplodedView};
    let (window, view) = pattern_assembly(cx, "explode-flip");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(ExplodedView { name: "Explode 1".into(), steps: vec![ExplodeStep::translate(vec![pin], [0.0, 0.0, 0.03])], ..Default::default() }));
            v.activate_explode_and_fit(0, cx);
            v.open_step_edit(0, false, w, cx);
            let shown = |v: &AssemblyView, cx: &gpui_kit::App| {
                let st = v.ui_state(cx);
                let flip = st["dialog"]["fields"].as_array().unwrap().iter().find(|f| f["kind"] == "toggle").map(|f| f["checked"] == true);
                (st["dialog"]["titleState"].as_str().unwrap().to_string(), st["selection"]["count"].as_u64().unwrap(), flip)
            };
            assert_eq!(shown(v, cx), ("ok".into(), 1, None), "opened");
            let s = v.step_edit.as_mut().unwrap();
            (s.specify, s.active) = (true, 1);
            v.select_step_field();
            assert_eq!(shown(v, cx), ("error".into(), 0, Some(false)), "Specify direction, nothing picked");
            for (flip, z) in [(true, -0.03), (false, 0.03), (true, -0.03)] {
                v.step_edit.as_mut().unwrap().flip = flip;
                assert!((v.step_from_edit(cx).unwrap().translation[2] - z).abs() < 1e-12, "flip {flip}");
                assert!(v.step_arrow_dir(cx).unwrap().abs_diff_eq(glam::DVec3::Z * z.signum(), 1e-9), "the arrow along the move, flip {flip}");
            }
            v.accept_step_edit(cx);
            let stored = v.assembly(cx).unwrap().exploded_views[0].steps[0].clone();
            assert!(stored.flip && stored.specify && (stored.translation[2] + 0.03).abs() < 1e-12, "{stored:?}");
            v.open_step_edit(0, false, w, cx);
            assert_eq!(shown(v, cx).2, Some(true), "opened again");
            assert!((v.step_from_edit(cx).unwrap().translation[2] + 0.03).abs() < 1e-12, "and not turned a second time");
            let focus = |v: &AssemblyView, cx: &gpui_kit::App| v.ui_state(cx)["focus"]["kind"].as_str().map(str::to_string);
            let vp = v.viewport.clone();
            assert_eq!(focus(v, cx).as_deref(), Some("field"), "the dialog's own field");
            v.on_viewport_event(&vp, &crate::viewport::ViewportEvent::ToolDown { position: glam::DVec2::new(700.0, 400.0), modifiers: gpui_kit::Modifiers::default(), click_count: 1 }, w, cx);
            assert_ne!(focus(v, cx).as_deref(), Some("field"), "a press in the view (live ex135-rotation s18)");
            v.step_edit.as_mut().unwrap().instances.clear();
            v.accept_step_edit(cx);
            assert!(v.step_edit.is_none(), "an empty Instances field: ✓ closes the dialog (live ex135-rotation s22)");
        });
    })
    .unwrap();
}

/// A step along a picked direction opens with the distance it was given, its sign too, and accepted unchanged it stays
/// where it was.
#[gpui::test]
fn an_explode_step_against_its_picked_direction_opens_with_its_sign(cx: &mut TestAppContext) {
    use noshape_model::assembly::{ExplodeStep, ExplodedView};
    let (window, view) = pattern_assembly(cx, "explode-sign");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            let mut step = ExplodeStep::translate(vec![pin], [0.0, 0.0, -0.03]);
            (step.specify, step.distance) = (true, Some(-0.03));
            v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(ExplodedView { name: "Explode 1".into(), steps: vec![step], ..Default::default() }));
            v.activate_explode_and_fit(0, cx);
            v.open_step_edit(0, false, w, cx);
            assert!((v.step_edit.as_ref().unwrap().value.read(cx).value().unwrap() + 0.03).abs() < 1e-12, "-30 mm in the field");
            assert!((v.step_from_edit(cx).unwrap().translation[2] + 0.03).abs() < 1e-12, "and the same way as before");
        });
    })
    .unwrap();
}

/// Live ex135-two-instances s16 to s18: a click on the Explode step dialog beside its fields picks nothing and takes the
/// keyboard off Instances.
#[gpui::test]
fn a_click_beside_an_explode_steps_fields_takes_the_keyboard_off_them(cx: &mut TestAppContext) {
    use noshape_model::assembly::{ExplodeStep, ExplodedView};
    let path = pattern_document(cx, "explode-blank");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let pin = instance(v, "Part 2 <1>", cx);
            v.edit("Insert : Explode 1", cx, |a| a.exploded_views.push(ExplodedView { name: "Explode 1".into(), steps: vec![ExplodeStep::translate(vec![pin], [0.0, 0.0, 0.03])], ..Default::default() }));
            v.activate_explode_and_fit(0, cx);
            v.open_step_edit(0, false, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let st = view.read(cx).ui_state(cx);
            (st["focus"]["label"].as_str().map(str::to_string), st["selection"]["count"].as_u64())
        })
    };
    assert_eq!(state(cx), (Some("Instances".into()), Some(1)), "opened");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let dialog = vcx.debug_bounds("explode-step-dialog").expect("the dialog");
    vcx.simulate_click(dialog.bottom_left() + gpui_kit::point(gpui_kit::px(3.), gpui_kit::px(-3.)), gpui_kit::Modifiers::default());
    vcx.run_until_parked();
    assert_eq!(state(cx), (None, Some(1)), "after a click beside its fields");
}

/// Every item of the assembly's window, and of what its tools open, has one of the five sizes (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_the_assembly_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_the_assembly_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, _view) = pattern_assembly(cx, "new-look-scale");
    // The app gives the library's menus our look at its start.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    draw(cx, window);
    let origin = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("asm-origin-row").expect("the Origin's row");
    ruler.list(Some(origin));
    ruler.list_tool(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("asm-filter-flat").expect("the button beside the filter"));
    ruler.measure_hovered(cx, window, "the window", draw);
    ruler.list(None);
    ruler.measure_tools(cx, window, draw);
    ruler.measure_menus(cx, window, draw);
    ruler.assert_on_scale();
}

/// Measure's lists are as wide as each other, up to the panel's room, each arrow at the end and off its text.
#[gpui::test]
fn the_assemblys_measure_lists_end_together_with_their_arrows(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_assemblys_measure_lists_end_together_with_their_arrows", crate::theme::set_dark).is_some() {
        return;
    }
    let path = pattern_document(cx, "new-look-measure-lists");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_measure(cx)));
    draw(cx, window);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut at = |name: &'static str| cx.debug_bounds(name).expect(name);
    let space = px(noshape_ui::t().space.xs);
    let ends = [("measure-type-value", "measure-type-arrow"), ("measure-length-unit-value", "measure-length-unit-arrow"), ("measure-angle-unit-value", "measure-angle-unit-arrow")].map(|(value, arrow)| {
        let (value, arrow) = (at(value), at(arrow));
        assert!(arrow.left() - value.right() >= space - px(0.01), "{arrow:?} touches {value:?}");
        arrow.right()
    });
    assert!(ends.iter().all(|end| *end == ends[0]), "{ends:?}");
}

/// Whether the view shows the bar of Measure, Analysis tools and Mass properties.
fn bar_drawn(cx: &mut gpui_kit::VisualTestContext) -> bool {
    let bar = cx.debug_bounds("asm-eval-tools").unwrap();
    cx.update(|window, _| {
        let bar = bar.scale(window.scale_factor());
        window.painted_quads().iter().any(|q| q.bounds == bar)
    })
}

/// Opens Measure on two faces, which give many results.
fn measure_two_faces(v: &mut AssemblyView, cx: &mut gpui_kit::Context<AssemblyView>) {
    let picks = ["Part 1 <1>", "Part 2 <1>"].map(|name| {
        let id = instance(v, name, cx);
        (vec![id], v.result.occurrences.iter().find(|o| o.top() == id).unwrap().face_refs[0].clone())
    });
    v.ui.entity_sel = picks.to_vec();
    v.toggle_measure(cx);
}

/// In the new look Measure lies over all of the strip or stands clear of it, whatever the window's height, and always
/// over the bar at the view's end.
#[gpui::test]
fn the_measure_of_the_assembly_never_ends_over_the_strip(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_measure_of_the_assembly_never_ends_over_the_strip", crate::theme::set_dark).is_some() {
        return;
    }
    let path = pattern_document(cx, "new-look-measure-strip");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| view.update(cx, measure_two_faces));
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let resize = |cx: &mut gpui_kit::VisualTestContext, height: gpui_kit::Pixels| {
        cx.simulate_resize(size(px(1200.), height));
        draw(cx, window);
        ["measure-panel", "asm-rail", "asm-eval-tools"].map(|name| cx.debug_bounds(name).expect(name))
    };
    let high = px(2000.);
    let [whole, strip, _] = resize(&mut cx, high);
    let gap = px(noshape_ui::t().shell.side);
    assert!(whole.top() >= strip.bottom() + gap, "{whole:?} stands under {strip:?} in a high window");
    let tall = strip.size.height;
    // How far under the strip's upper end the panel would begin: the strip, in the view's middle, moves half as much as the window.
    for (under, clear) in [(tall + gap + px(1.), true), (tall + gap - px(1.), false), (tall * 0.5, false), (px(1.), false), (px(-1.), false)] {
        let height = high + (under - (whole.top() - strip.top())) * 2.;
        let [panel, strip, bar] = resize(&mut cx, height);
        assert_eq!(panel.bottom_right(), bar.bottom_right(), "over the bar in a window {height:?} high");
        assert!(!bar_drawn(&mut cx), "{bar:?} shows around {panel:?}");
        if clear || under < px(0.) {
            assert_eq!(panel.size, whole.size, "as high as its rows in a window {height:?} high");
        } else {
            assert_eq!(panel.top(), strip.top(), "up to the strip's upper end in a window {height:?} high");
        }
    }
    for redraw in 1..=3 {
        cx.update(|_, cx| view.update(cx, |_, cx| cx.notify()));
        cx.run_until_parked();
        assert!(!bar_drawn(&mut cx), "the bar is drawn again without the panel ({redraw})");
    }
    let [panel, _, bar] = resize(&mut cx, noshape_ui::length::least_window().height);
    assert!(panel.top() >= px(0.) && panel.bottom_right() == bar.bottom_right(), "{panel:?} over {bar:?} in the lowest window");
}

/// The bar Measure covers is back, and takes clicks, once the panel closes.
#[gpui::test]
fn the_bar_is_back_once_the_measure_of_the_assembly_closes(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_bar_is_back_once_the_measure_of_the_assembly_closes", crate::theme::set_dark).is_some() {
        return;
    }
    let path = pattern_document(cx, "new-look-measure-bar-back");
    let (window, view) = open_assembly_with_front(cx, &path);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    cx.simulate_resize(size(px(1200.), px(1200.)));
    let click = |cx: &mut gpui_kit::VisualTestContext, name: &'static str| {
        let at = cx.debug_bounds(name).unwrap().center();
        cx.simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    cx.update(|_, cx| view.update(cx, measure_two_faces));
    draw(&mut cx, window);
    assert!(!bar_drawn(&mut cx), "the panel covers the bar");
    click(&mut cx, "measure-close");
    assert!(cx.debug_bounds("measure-panel").is_none() && bar_drawn(&mut cx), "the closed panel leaves the bar");
    let mass = |cx: &mut gpui_kit::VisualTestContext| cx.update(|_, cx| view.read(cx).ui.mass.is_some());
    click(&mut cx, "asm-eval-mass-button");
    assert!(mass(&mut cx), "its Mass properties opens");
    click(&mut cx, "asm-eval-mass-button");
    assert!(!mass(&mut cx), "and closes");
    click(&mut cx, "asm-eval-measure-button");
    assert!(cx.debug_bounds("measure-panel").is_some(), "the bar's Measure opens it");
}

/// A Measure with more results than a low window holds ends inside its view, and the wheel brings its last result into view.
#[gpui::test]
fn a_long_measure_of_the_assembly_scrolls_to_its_last_result(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_long_measure_of_the_assembly_scrolls_to_its_last_result", crate::theme::set_dark).is_some() {
        return;
    }
    let path = pattern_document(cx, "new-look-measure-results");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| view.update(cx, measure_two_faces));
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    cx.simulate_resize(size(px(1200.), px(1200.)));
    draw(&mut cx, window);
    let results: Vec<&'static str> = (0..40).map(|i| &*format!("measure-result-{i}").leak()).take_while(|name| cx.debug_bounds(name).is_some()).collect();
    assert!(results.len() >= 5, "two faces give many results: {results:?}");
    let last = results[results.len() - 1];
    let whole = cx.debug_bounds(last).unwrap();
    let panel = cx.debug_bounds("measure-panel").unwrap();
    let low = size(px(1200.), px(crate::ui::toolbar_h()) + (whole.top() - panel.top()) + (px(1200.) - panel.bottom()));
    cx.simulate_resize(low);
    draw(&mut cx, window);
    let (panel, body) = (cx.debug_bounds("measure-panel").unwrap(), cx.debug_bounds("measure-body").unwrap());
    assert!(panel.bottom() <= low.height, "{panel:?} in a window {:?} high", low.height);
    assert!(cx.debug_bounds(last).is_none_or(|row| row.top() >= body.bottom()), "the last result begins out of sight");
    let wheel = gpui_kit::ScrollWheelEvent { position: body.center(), delta: gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-2000.))), ..Default::default() };
    cx.simulate_event(wheel);
    draw(&mut cx, window);
    let row = cx.debug_bounds(last).unwrap();
    assert!(row.top() >= body.top() && row.bottom() <= body.bottom() + px(0.51), "{last} at {row:?} in {body:?}");
    assert_eq!(row.size, whole.size, "no row is pressed together");
}

/// The same of the dialogs that no tool opens, each in a window of its own.
#[gpui::test]
fn every_box_of_the_assemblys_menu_dialogs_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_the_assemblys_menu_dialogs_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    type Open = fn(&mut AssemblyView, InstanceId, noshape_model::assembly::MateId, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>);
    let dialogs: [(&str, Open); 37] = [
        ("Instance's name", |v, i, _, w, cx| v.start_row_rename(super::behaviors::RenameRow::Instance(i), w, cx)),
        ("Mate's name", |v, _, m, w, cx| v.start_row_rename(super::behaviors::RenameRow::Feature(m), w, cx)),
        ("Insert", |v, _, _, w, cx| v.toggle_insert(w, cx)),
        ("Named position's mates", |v, _, m, _, cx| {
            v.open_np_driver(m, cx);
            v.toggle_np_driver(m, 0, cx);
        }),
        ("Interference", |v, _, _, _, cx| v.open_interference_whole(cx)),
        ("Environment", |v, _, _, w, cx| v.open_reflection(w, cx)),
        ("Environment's image", |v, _, _, w, cx| {
            v.open_reflection(w, cx);
            v.toggle_env_picker(w, cx);
        }),
        ("Instance's metadata", |v, i, _, w, cx| v.open_instance_metadata(i, w, cx)),
        ("Assembly's properties", |v, _, _, w, cx| v.open_assembly_properties(v.tab, w, cx)),
        ("Instance's properties", |v, i, _, w, cx| v.open_instance_properties(i, w, cx)),
        ("Dynamic suppression", |v, i, _, w, cx| v.open_dynamic_suppression(super::props::DynTarget::Instance(i), w, cx)),
        ("Reference manager", |v, _, _, _, cx| v.open_reference_manager(None, cx)),
        ("Part Studio in context", |v, _, _, _, cx| v.open_ps_in_context(true, cx)),
        ("Group", |v, i, _, _, cx| v.open_group(None, vec![i], Vec::new(), cx)),
        ("Isolate", |v, i, _, _, cx| v.isolate_cmd(false, vec![i], cx)),
        ("Animate", |v, _, _, w, cx| v.start_animation(w, cx)),
        ("Mass properties", |v, _, _, w, cx| v.toggle_mass(w, cx)),
        ("Select other", |v, i, _, _, _| {
            let row = super::behaviors::SelectOtherRow::Instance(i);
            v.ui.select_other = Some((vec![row.clone(), row], 0, glam::dvec2(500., 300.)));
        }),
        ("Mirror strategy", |v, i, _, w, cx| {
            v.open_pattern(super::panels::PatternDialogKind::Mirror, w, cx);
            let mirror = v.pattern.as_mut().expect("Mirror is open");
            (mirror.seeds, mirror.strategy_open) = (vec![i], true);
        }),
        ("The bar of a mate being made", |v, _, _, w, cx| {
            v.start_mate(MateType::Slider, w, cx);
            for (part, up) in [("Part 2 <1>", false), ("Part 1 <1>", true)] {
                let connector = face_connector(v, part, up, cx);
                v.deliver_connector(connector, w, cx);
            }
            v.mate.as_mut().expect("the mate's dialog is open").hud = Some(glam::dvec2(300., 200.));
        }),
        ("Edit standard content", |v, i, _, _, _| {
            use noshape_model::assembly::standard::{CATALOGUE, StandardSpec};
            v.ui.std.spec = Some(StandardSpec::new(CATALOGUE.iter().find(|c| c.name == "Hex head bolt grade A & B ISO 4014").unwrap()));
            v.ui.std.editing = Some(vec![i]);
        }),
        ("Edit standard content, its number", |v, i, _, w, cx| {
            use noshape_model::assembly::standard::{CATALOGUE, StandardSpec};
            v.ui.std.spec = Some(StandardSpec::new(CATALOGUE.iter().find(|c| c.name == "Hex head bolt grade A & B ISO 4014").unwrap()));
            v.ui.std.editing = Some(vec![i]);
            v.std_props_open(w, cx);
        }),
        ("Insert, Standard content", |v, _, _, w, cx| {
            v.toggle_insert(w, cx);
            v.ui.insert_source = 2;
        }),
        ("Bill of materials", |v, _, _, _, _| {
            crate::ui::RightPane::Model.set_width(712.); // room for every column
            v.panel = Some(super::SidePanel::Bom);
        }),
        ("Configurations", |v, _, _, _, _| {
            crate::ui::RightPane::Model.set_width(400.);
            v.panel = Some(super::SidePanel::Configurations);
        }),
        ("Configurations, a list's default cut beside its button", |v, _, _, w, cx| {
            crate::ui::RightPane::Model.set_width(450.);
            v.panel = Some(super::SidePanel::Configurations);
            v.add_asm_config_input("List", w, cx);
        }),
        ("Configurations, a list in a narrow panel", |v, _, _, w, cx| {
            crate::ui::RightPane::Model.set_width(240.);
            v.panel = Some(super::SidePanel::Configurations);
            v.add_asm_config_input("List", w, cx);
        }),
        ("Variable table", |v, _, _, _, _| v.panel = Some(super::SidePanel::Variables)),
        ("Exploded view's step", |v, i, _, w, cx| {
            v.panel = Some(super::SidePanel::Explode);
            v.add_exploded_view(cx);
            let step = serde_json::from_value(json!({ "instances": [i], "translation": [0.0, 0.0, 0.006], "rotation_axis": null, "rotation_angle": 0.0 })).unwrap();
            v.push_explode_step(step, cx);
            v.open_step_edit(0, true, w, cx);
        }),
        ("Named position", |v, _, _, _, cx| v.add_named_position_row(None, cx)),
        ("Zebra stripes", |v, _, _, w, cx| v.open_zebra(w, cx)),
        ("Customize toolbar", |v, _, _, w, cx| v.start_toolbar_customize(w, cx)),
        ("Replace instance", |v, i, _, _, cx| v.open_replace(i, cx)),
        ("Shortcut toolbar", |v, _, _, _, cx| v.toggle_mini_toolbar(cx)),
        ("Derived mirror", |v, i, _, _, _| {
            v.ui.derived_mirror = Some(super::panels::DerivedMirrorDialog { node: i, source: v.tab, rows: Default::default(), strategy_open: false });
        }),
        ("Derived mirror's strategy", |v, i, _, _, _| {
            v.ui.derived_mirror = Some(super::panels::DerivedMirrorDialog { node: i, source: v.tab, rows: Default::default(), strategy_open: true });
        }),
        ("A section's value", |v, i, m, w, cx| {
            v.selected_mate = Some(m);
            let face = v.result.occurrences.iter().find(|o| o.top() == i).unwrap().face_refs[0].clone();
            v.ui.entity_sel = vec![(vec![i], face)];
            v.toggle_section(w, cx);
            let plane0 = v.ui.section.as_ref().expect("Section view is open").planes[0].clone();
            let handle = crate::assembly_scene::SectionHandle::Arrow;
            let drag = super::behaviors::SectionDrag { handle, plane0, s0: 0., v0: Default::default(), grab0: Default::default(), value: 0.002, moved: true, snap: None };
            v.open_section_value(&drag, w, cx);
        }),
    ];
    cx.update(gpui_kit::init);
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    for (k, (what, open)) in dialogs.into_iter().enumerate() {
        let path = pattern_document(cx, &format!("menu-dialog-{k}"));
        let (window, view) = open_assembly_with_front(cx, &path);
        cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.start_mate(MateType::Revolute, w, cx);
                let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
                v.deliver_connector(a, w, cx);
                v.deliver_connector(b, w, cx);
                v.accept_mate(w, cx);
            })
        })
        .unwrap();
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        draw(cx, window);
        let areas = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).pointer_areas();
        cx.update(|cx| {
            view.update(cx, |v, cx| {
                v.selected = vec![instance(v, "Part 1 <1>", cx)];
                cx.notify();
            })
        });
        draw(cx, window);
        let before = areas(cx);
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let part = instance(v, "Part 1 <1>", cx);
                let mate = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").id;
                open(v, part, mate, w, cx);
                cx.notify();
            })
        })
        .unwrap();
        cx.run_until_parked();
        draw(cx, window);
        assert!(areas(cx).iter().any(|area| !before.contains(area)), "{what} opens");
        ruler.measure(cx, window, what);
        ruler.measure_hovered(cx, window, &format!("{what}, hovered"), draw);
        if what == "Insert" {
            ruler.measure_sources(cx, window, what, draw);
        }
    }
    ruler.assert_on_scale();
}

/// The same of the settings Insert asks for of a configured Part Studio: a list, a switch and a number.
#[gpui::test]
fn every_box_of_a_configuration_in_insert_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_a_configuration_in_insert_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    let path = two_parts_document(cx, "insert-config-scale", |ctx| {
        for (kind, name) in [("list", "Size"), ("checkbox", "Holes")] {
            call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": kind, "name": name }));
        }
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "variable", "name": "d", "value": "10 mm", "range": ["1 mm", "100 mm"] }));
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "variable", "variable_kind": "TEXT", "name": "label", "value": "A1" }));
    });
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
        })
    })
    .unwrap();
    let named = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).named_areas().iter().any(|(name, _)| name.starts_with("inscfg-"));
    for _ in 0..200 {
        draw(cx, window);
        if named(cx) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(named(cx), "the configuration's switch");
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    ruler.measure(cx, window, "a configuration in Insert");
    ruler.measure_hovered(cx, window, "a configuration in Insert, hovered", draw);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            let top = v.assembly(cx).unwrap().instances[0].id;
            v.open_config(top, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).config_panel.is_some()), "an instance's configuration is open");
    ruler.measure_hovered(cx, window, "an instance's configuration", draw);
    ruler.assert_on_scale();
}

/// What is typed in the Insert dialog's search field, and its placeholder, has the field's width in every theme.
#[gpui::test]
fn the_insert_dialogs_search_shows_its_text(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_insert_dialogs_search_shows_its_text", crate::theme::set_dark).is_some() {
        return;
    }
    let path = two_parts_document(cx, "insert-search-text", |_| ());
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.insert_memory = Some(noshape_ops::prefs::InsertMemory::default());
            v.toggle_insert(w, cx);
        })
    })
    .unwrap();
    let mut text = None;
    for _ in 0..200 {
        draw(cx, window);
        text = cx.update(|cx| view.read(cx).ui.insert_search.as_ref().and_then(|s| s.read(cx).text_bounds()));
        if text.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let open = cx.update(|cx| view.read(cx).insert_open);
    let text = text.unwrap_or_else(|| panic!("the search field isn't drawn (dialog open: {open})"));
    assert!(f32::from(text.size.width) > 150., "the text has no room: {text:?}");
}

/// A mate's dialog in a window too low for it: it ends above the tabs.
#[gpui::test]
fn a_mate_dialog_ends_above_the_tab_bar(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_mate_dialog_ends_above_the_tab_bar", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let path = pattern_document(cx, "new-look-low-mate");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(MateType::Revolute, w, cx))).unwrap();
    let end = |cx: &mut TestAppContext, height: f32| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1280.), px(height)));
        // The dialog opens once the assembly is worked out.
        (0..200)
            .find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(10));
                draw(cx, window);
                draw(cx, window);
                gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("asm-left-dialogs")
            })
            .expect("the mate's dialog")
            .bottom()
    };
    let whole = end(cx, 1400.);
    let room = whole - px(40.);
    assert_eq!(end(cx, f32::from(room)).round(), room.round(), "a window 40 px too low for the dialog");
}

/// docs/DESIGN.md "Tooltips" over twelve instance rows.
#[gpui::test]
fn a_sweep_over_the_instances_leaves_only_the_resting_ones_tooltip(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "tip-sweep");
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path.to_str().unwrap() }));
    for _ in 2..=12 {
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    }
    drop(ctx);
    let (window, _) = open_assembly(cx, &path);
    draw(cx, window);
    let stops: Vec<_> = (1..=12).map(|n| format!("Part 1 <{n}>")).map(|name| {
        // (Left of the row's icons, which have tooltips of their own.)
        let at = row_at(cx, window, &name);
        (gpui_kit::point(at.x - px(80.), at.y), name)
    }).collect();
    let read = |_: &mut TestAppContext| {
        let shown = crate::ui_script::shown_tooltip();
        crate::ui_script::clear_tooltip();
        shown
    };
    noshape_ui_test_support::tips::sweep(cx, window, &stops, gpui_kit::point(px(900.), px(500.)), &read);
}

/// The kit's own tooltips (a row's eye, a Button's) are drawn as every other, and none shows while a menu is open: over
/// another row's icon beside it, or a pixel on from where it was opened.
#[gpui::test]
fn a_rows_icon_shows_no_tooltip_while_a_menu_is_open(cx: &mut TestAppContext) {
    let path = pattern_document(cx, "tip-under-menu");
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path.to_str().unwrap() }));
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    drop(ctx);
    let (window, _) = open_assembly_with_front(cx, &path);
    draw(cx, window);
    let to = |cx: &mut TestAppContext, p: Point<gpui_kit::Pixels>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Default::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(420));
        draw(cx, window);
        draw(cx, window);
    };
    let tip = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("tip-text").is_some();
    let kit = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("kit-tip").is_some();
    let eye = |cx: &mut TestAppContext, name: &str| {
        let row = row_at(cx, window, name);
        to(cx, row);
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("eye {name}").into_boxed_str())).unwrap_or_else(|| panic!("{name}'s eye")).center()
    };
    let (first, second) = (eye(cx, "Part 1 <1>"), eye(cx, "Part 1 <2>"));
    to(cx, first);
    assert!(tip(cx), "the eye's tooltip, drawn as every other");
    assert!(!kit(cx), "not the kit's own look");
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(second, None, Default::default());
    v.simulate_mouse_down(second, gpui_kit::MouseButton::Right, Default::default());
    v.simulate_mouse_up(second, gpui_kit::MouseButton::Right, Default::default());
    draw(cx, window);
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "the row's menu");
    for (p, at) in [(second, "where it was opened"), (gpui_kit::point(second.x - px(1.), second.y), "a pixel on"), (first, "over the row above")] {
        to(cx, p);
        assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "{at}: the menu stays");
        assert!(!tip(cx) && !kit(cx), "{at}: a tooltip over the open menu");
    }
}

/// A new result under a resting pointer (a preview, a solve, an undo) keeps the connector where it is: it jumped to the
/// face's middle, the point of a pointer only just come onto it, and a click took that.
#[gpui::test]
fn a_new_result_keeps_the_connector_under_a_resting_pointer(cx: &mut TestAppContext) {
    use noshape_scene::{asm_scene::AsmPickTarget, builder::PickKind};
    let (window, view) = pattern_assembly(cx, "infer-new-result");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Fastened, w, cx);
            let top = face_connector(v, "Part 1 <1>", true, cx);
            let Reference::Implicit { on, .. } = &top.reference else { panic!("a face's centroid") };
            let occ = v.result.occurrences.iter().position(|o| o.top() == top.instance).unwrap();
            let point = |v: &AssemblyView, k: usize, cx: &gpui_kit::App| {
                let (_, occ, cands) = v.infer.as_ref().expect("the face's points");
                v.viewport.read(cx).project(v.result.occurrences[*occ].transform.transform_point3(cands[k].frame.origin)).expect("on screen")
            };
            v.hover = Some(AsmPickTarget { path: vec![top.instance], reference: (**on).clone(), kind: PickKind::Face, occ, anchor: None });
            v.update_inference(cx);
            let n = v.infer.as_ref().expect("the face's points").2.len();
            let middle = v.infer_choice.expect("the middle first");
            // The pointer on the point farthest from the middle.
            let mid = point(v, middle, cx);
            let far = (0..n).max_by(|a, b| point(v, *a, cx).distance(mid).total_cmp(&point(v, *b, cx).distance(mid))).unwrap();
            let at = point(v, far, cx);
            std::thread::sleep(std::time::Duration::from_millis(60));
            v.pointer = at;
            v.update_inference(cx);
            assert_eq!(v.infer_choice, Some(far), "the point under the pointer");
            let shown = v.connector_from_hover(cx).expect("a connector");
            v.apply_result(v.result.clone(), w, cx);
            assert_eq!((v.infer.is_some(), v.infer_choice), (true, Some(far)), "still shown");
            assert_eq!(v.connector_from_hover(cx).expect("a connector"), shown, "what a click takes");
        })
    })
    .unwrap();
}

/// Insert and go to assembly puts the parts in while the assembly it opens is still being evaluated: the click never
/// waits for that.
#[gpui::test]
fn parts_from_a_studio_in_context_go_in_while_the_assembly_is_evaluated(cx: &mut TestAppContext) {
    let path = two_parts_document(cx, "insert-go-busy", |_| {});
    let (_window, view) = open_assembly_with_front(cx, &path);
    let (evaluator, studio, body) = cx.update(|cx| {
        let v = view.read(cx);
        let noshape_model::assembly::InstanceSource::Part { studio, body, .. } = &v.assembly(cx).unwrap().instances[0].source else { panic!("a part") };
        (v.evaluator.clone(), *studio, body.clone())
    });
    let (held, holding) = std::sync::mpsc::channel();
    let (done, finished) = std::sync::mpsc::channel::<()>();
    let evaluation = std::thread::spawn(move || {
        let _busy = evaluator.lock();
        held.send(()).unwrap();
        finished.recv_timeout(std::time::Duration::from_secs(4)).is_ok()
    });
    holding.recv().unwrap();
    cx.update(|cx| view.update(cx, |v, cx| v.insert_from_context(studio, vec![(body, "Lid".into())], Vec::new(), Default::default(), cx)));
    let _ = done.send(());
    assert!(evaluation.join().unwrap(), "the parts go in before the evaluation ends");
    cx.update(|cx| assert_eq!(view.read(cx).assembly(cx).unwrap().instances.last().unwrap().name, "Lid <1>"));
}

/// The strip of buttons, the graphics and the bar at its bottom end at the open panel's edge while its splitter is
/// dragged, at every width and in every window (live 386, 1293, 2553); each button opens its panel and closes it again.
#[gpui::test]
fn the_strip_follows_the_edge_of_the_open_panel(cx: &mut TestAppContext) {
    use super::SidePanel;
    use gpui_kit::Modifiers;
    const TEST: &str = "the_strip_follows_the_edge_of_the_open_panel";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    const PANELS: [(&str, SidePanel); 5] = [
        ("rail-bom", SidePanel::Bom),
        ("rail-config", SidePanel::Configurations),
        ("rail-explode", SidePanel::Explode),
        ("rail-named", SidePanel::Positions),
        ("rail-variables", SidePanel::Variables),
    ];
    let path = pattern_document(cx, "strip-at-panel");
    let (window, view) = open_assembly_with_front(cx, &path);
    let tab = cx.update(|cx| view.read(cx).tab);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    // (Classic: the open button covers the panel's border.)
    let gap = if noshape_ui::floating() { noshape_ui::t().shell.side } else { -noshape_ui::t().size.border };
    let near = |a: f32, b: f32| (a - b).abs() <= 1.5;
    // The panel's width, once the strip, the graphics and the bar end where it begins.
    let beside = |cx: &mut gpui_kit::VisualTestContext, at: &str| {
        draw(cx, window);
        let [pane, strip, bar] = ["docked-pane", "asm-rail", "asm-eval-tools"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{at}: {id}")));
        let list = crate::ui::left_panel_w(tab);
        let graphics = list + cx.update(|_, cx| view.read(cx).viewport.read(cx).size().x as f32);
        assert!(near(f32::from(pane.left() - strip.right()), gap), "{at}: {strip:?} at {pane:?}");
        assert!(strip.left() >= px(list), "{at}: {strip:?} over the list, {list} px wide");
        assert!(near(graphics, f32::from(pane.left()) - 5.) && bar.right() <= pane.left(), "{at}: the graphics end at {graphics}, {bar:?}, beside {pane:?}");
        assert!(!noshape_ui::floating() || near(f32::from(bar.right()), f32::from(strip.right())), "{at}: {bar:?} not under {strip:?}");
        f32::from(pane.size.width)
    };
    let toggle_each = |cx: &mut gpui_kit::VisualTestContext, at: &str| {
        for (id, panel) in PANELS {
            let at = format!("{at}, {id}");
            for open in [true, false] {
                let button = cx.debug_bounds(id).unwrap_or_else(|| panic!("{at}"));
                cx.simulate_click(button.center(), Modifiers::default());
                assert_eq!(cx.update(|_, cx| view.read(cx).panel), open.then_some(panel), "{at}: its button, open {open}");
                if open {
                    beside(cx, &at);
                }
                draw(cx, window);
            }
        }
    };
    let press_bom = |cx: &mut gpui_kit::VisualTestContext| {
        let button = cx.debug_bounds("rail-bom").expect("the strip").center();
        cx.simulate_click(button, Modifiers::default());
    };
    cx.simulate_resize(size(px(1600.), px(900.)));
    draw(&mut cx, window);
    press_bom(&mut cx);
    beside(&mut cx, "opened");
    // Far past the narrowest, 400, 1000 (each with the 6 px beside the panel, where its splitter is), far past the widest.
    for (x, width) in [(1590., Some(229.)), (1600. - gap - 406., Some(400.)), (1600. - gap - 1006., Some(1000.)), (3., None)] {
        let from = cx.debug_bounds("docked-pane").expect("the panel");
        let (grip, y) = (f32::from(from.left()) - 3., f32::from(from.center().y));
        cx.simulate_mouse_move(gpui_kit::point(px(grip), px(y)), None, Modifiers::default());
        cx.simulate_mouse_down(gpui_kit::point(px(grip), px(y)), gpui_kit::MouseButton::Left, Modifiers::default());
        let mut last = 0.;
        for step in 1..=4 {
            let to = gpui_kit::point(px(grip + (x - grip) * step as f32 / 4.), px(y));
            cx.simulate_mouse_move(to, Some(gpui_kit::MouseButton::Left), Modifiers::default());
            last = beside(&mut cx, &format!("dragged to {to:?}"));
        }
        cx.simulate_mouse_up(gpui_kit::point(px(x), px(y)), gpui_kit::MouseButton::Left, Modifiers::default());
        assert!(width.is_none_or(|w| near(last, w)), "dragged to {x}: {last} px wide, not {width:?}");
        assert!(width.is_some() || last > 1000., "the widest: {last}");
        press_bom(&mut cx);
        draw(&mut cx, window);
        toggle_each(&mut cx, &format!("{last} px"));
        press_bom(&mut cx);
        draw(&mut cx, window);
    }
    press_bom(&mut cx);
    // The widest panel in smaller windows, then beside the widest list.
    let least = noshape_ui::length::least_window();
    for (room, list) in [(size(px(1200.), px(800.)), None), (least, None), (least, Some(f32::from(least.width) - 160.)), (size(px(1600.), px(900.)), None)] {
        crate::ui::remember_left_panel_w(tab, list.unwrap_or(0.));
        cx.simulate_resize(room);
        cx.update(|window, _| window.refresh());
        draw(&mut cx, window);
        toggle_each(&mut cx, &format!("{room:?}, the list {list:?}"));
    }
}

/// The Configurations box over the instances: the names begin on the title's line, the switches end their rows, and
/// the rows, the fields, the split button and the list's filter end in one line. A click anywhere on a row turns it on.
#[gpui::test]
fn the_configurations_boxs_switches_end_their_rows(cx: &mut TestAppContext) {
    let name = "the_configurations_boxs_switches_end_their_rows";
    if noshape_ui_test_support::run_in_each_theme(module_path!(), name, crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let path = pattern_document(cx, "new-look-asm-config-switches");
    let (window, view) = open_assembly_with_front(cx, &path);
    let (boxes, fields) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let added = v.edit("Configure", cx, |a| {
                let mut add = |kind: &str, name: &str| noshape_ops::asm_config::add_input(a, kind, Some(name));
                ([add("Checkbox", "Lid"), add("Checkbox", "Feet under the case")], [add("List", "Size"), add("Variable", "Height")])
            });
            cx.notify();
            added.expect("the inputs added")
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut at = |name: String| vcx.debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} drawn"));
    let rows = boxes.each_ref().map(|id| at(format!("acfgbox-cb-{id}")));
    let texts = boxes.each_ref().map(|id| at(format!("cfgbox-label-{id}")));
    let ends = fields.each_ref().map(|id| at(format!("cfgbox-field-{id}")));
    let names = fields.each_ref().map(|id| at(format!("cfgbox-label-{id}")));
    let (title, split) = (at("acfgbox-title".into()), at("acfgbox-split".into()));
    let (start, end) = (title.left(), split.right());
    for left in names.iter().chain(&texts).map(|t| t.left()) {
        assert!((left - start).abs() < px(0.5), "a name begins at {left:?}, the title at {start:?}");
    }
    for right in ends.iter().chain(&rows).map(|b| b.right()) {
        assert!((right - end).abs() < px(0.5), "a row or a field ends at {right:?}, the split button at {end:?}");
    }
    // As in a Part Studio's box.
    let (row_h, gap, item_gap) = (px(noshape_ui::setting_row(0.)), px(noshape_ui::row_gap(0.)), px(noshape_ui::t().size.item_gap));
    assert_eq!((rows[0].top() - split.top(), rows[1].top() - rows[0].top()), (row_h + (gap - item_gap) / 2., row_h));
    let size = &noshape_ui::t().size;
    let inset = px((size.row - size.xs.height) / 2.);
    let shapes = vcx.filled_shapes();
    for ((row, text), id) in rows.iter().zip(&texts).zip(&boxes) {
        let tracks = shapes.iter().map(|(b, _)| *b).filter(|b| b.size.height == px(size.xs.height) && row.contains(&b.center()));
        let track = tracks.max_by(|a, b| a.size.width.partial_cmp(&b.size.width).unwrap()).expect("the switch drawn");
        assert!((row.right() - track.right() - inset).abs() < px(0.5), "the switch {track:?} stands at the end of {row:?}");
        assert!(text.right() < track.left(), "the name {text:?} stands before its switch {track:?}");
        // Between the name and the switch, where nothing is drawn.
        vcx.simulate_click(gpui_kit::point((text.right() + track.left()) / 2., row.center().y), gpui_kit::Modifiers::default());
        let on = vcx.update(|_, cx| view.read(cx).ui.config_values.0.get(id).cloned());
        assert_eq!(on.as_deref(), Some("true"), "a click on the row of {id} turns it on");
    }
}

/// As in a Part Studio's: a name in the Configurations box keeps the names' room to its field, a long one by being cut.
#[gpui::test]
fn names_in_the_configurations_box_keep_their_room_to_the_fields(cx: &mut TestAppContext) {
    let name = "names_in_the_configurations_box_keep_their_room_to_the_fields";
    if noshape_ui_test_support::run_in_each_theme(module_path!(), name, crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let path = pattern_document(cx, "new-look-asm-config-names");
    let (window, view) = open_assembly_with_front(cx, &path);
    let ids = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let added = v.edit("Configure", cx, |a| {
                [("List", "Case size"), ("List", "The material of the case and of its lid"), ("Variable", "Height"), ("Variable", "The distance from the wall to the case")]
                    .map(|(kind, name)| noshape_ops::asm_config::add_input(a, kind, Some(name)))
            });
            v.ui.cfg_box.height = Some(300.);
            cx.notify();
            added.expect("the inputs added")
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut at = |name: String| vcx.debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} drawn"));
    let split = at("acfgbox-split".into());
    for id in &ids {
        let (name, field) = (at(format!("cfgbox-label-{id}")), at(format!("cfgbox-field-{id}")));
        assert!(field.left() - name.right() > px(11.9), "the name {name:?} too close to its field {field:?}");
        assert!(field.size.width > noshape_ui::length::field_md() - px(0.5), "the field {field:?} too narrow");
        assert!((field.right() - split.right()).abs() < px(0.5), "the field {field:?} ends elsewhere than the split button {split:?}");
        assert!(name.size.width > px(30.), "the name {name:?} squeezed away");
    }
}

/// Live (asm-config-variable, 12-30): a configuration variable's value is a field in an assembly's Configurations box
/// too. A number typed there takes the workspace's unit and applies on Enter; what isn't a value stays, not applied.
#[gpui::test]
fn a_configuration_variable_is_typed_in_the_configurations_box(cx: &mut TestAppContext) {
    let name = "a_configuration_variable_is_typed_in_the_configurations_box";
    if noshape_ui_test_support::run_in_each_theme(module_path!(), name, crate::theme::set_dark).is_some() {
        return;
    }
    let path = pattern_document(cx, "asm-config-variable-typed");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    let id = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let added = v.edit("Configure", cx, |a| {
                let id = noshape_ops::asm_config::add_input(a, "Variable", Some("Height"));
                noshape_ops::asm_config::set_variable_default(a, &id, "40 mm");
                id
            });
            cx.notify();
            added.expect("the variable added")
        })
    });
    draw(cx, window);
    draw(cx, window);
    let shown = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            (v.ui.cfg_fields.shown(&id, cx).unwrap_or_default(), v.ui.config_values.0.get(&id).cloned())
        })
    };
    assert_eq!(shown(cx), ("40 mm".to_string(), None), "the default, before anything is typed");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let field = vcx.debug_bounds(Box::leak(format!("cfgbox-field-{id}").into_boxed_str())).expect("the field drawn");
    vcx.simulate_click(field.center(), gpui_kit::Modifiers::default());
    let focused = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.read(cx).ui.cfg_fields.state(&id, cx).unwrap().read(cx).focus_handle(cx).is_focused(w)).unwrap()
    };
    assert!(focused(cx), "a click in the field puts the keyboard there");
    let focus = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let st = view.read(cx).ui.cfg_fields.state(&id, cx).unwrap();
            st.update(cx, |s, cx| s.focus(w, cx));
        })
        .unwrap();
        draw(cx, window);
    };
    let enter = |cx: &mut TestAppContext, text: &str| {
        cx.update_window(window, |_, w, cx| {
            let st = view.read(cx).ui.cfg_fields.state(&id, cx).unwrap();
            st.update(cx, |s, cx| s.set_value(text.to_string(), w, cx));
        })
        .unwrap();
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("enter");
        draw(cx, window);
        draw(cx, window);
        shown(cx)
    };
    assert_eq!(enter(cx, "55"), ("55 mm".to_string(), Some("55 mm".to_string())), "a bare number takes the unit and applies");
    assert_eq!(enter(cx, "abc"), ("abc".to_string(), Some("55 mm".to_string())), "not a value: kept, not applied");
    let was = Some("55 mm".to_string());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert_eq!((shown(cx), focused(cx)), (("55 mm".to_string(), was.clone()), false), "Escape goes back to the last good value");
    focus(cx);
    assert_eq!(enter(cx, "500 mm x"), ("500 mm x".to_string(), was.clone()), "refused again");
    assert_eq!(enter(cx, "12 mm").1.as_deref(), Some("12 mm"), "a good value applies again");
    // Emptied: the text from before is back and the keyboard stays.
    assert_eq!((enter(cx, ""), focused(cx)), (("12 mm".to_string(), Some("12 mm".to_string())), true));
    // An expression reads as typed with the keyboard in it, as its value without.
    let sum = Some("(20+5) mm".to_string());
    assert_eq!(enter(cx, "20+5"), ("(20+5) mm".to_string(), sum.clone()));
    let blur = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| w.blur(cx)).unwrap();
        draw(cx, window);
        draw(cx, window);
    };
    blur(cx);
    assert_eq!(shown(cx), ("25 mm".to_string(), sum.clone()));
    focus(cx);
    draw(cx, window);
    assert_eq!(shown(cx), ("(20+5) mm".to_string(), sum.clone()));
    blur(cx);
    assert_eq!(shown(cx), ("25 mm".to_string(), sum.clone()), "leaving it changes nothing");
    // Each value is an undo step.
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    for (undo, text, value) in [(true, "12 mm", "12 mm"), (true, "55 mm", "55 mm"), (false, "12 mm", "12 mm"), (false, "25 mm", "(20+5) mm")] {
        cx.update(|cx| doc.update(cx, |d, cx| if undo { d.undo(cx) } else { d.redo(cx) }));
        draw(cx, window);
        draw(cx, window);
        assert_eq!(shown(cx), (text.to_string(), Some(value.to_string())), "undo {undo}");
    }
}

/// The row over the BOM's table at every width of its panel, also in German (live hm1230-bomrow): nothing in it is cut or
/// leaves; where "Add column" and ⋯ don't fit beside the type they stand on a line of their own, at its two ends.
#[gpui::test]
fn the_boms_top_row_takes_a_second_line_in_a_narrow_panel(cx: &mut TestAppContext) {
    use gpui_kit::Modifiers;
    const TEST: &str = "the_boms_top_row_takes_a_second_line_in_a_narrow_panel";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let path = pattern_document(cx, "bom-top-row");
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update(|cx| view.update(cx, |v, _| v.panel = Some(super::SidePanel::Bom)));
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    cx.simulate_resize(size(px(1600.), px(900.)));
    let new_look = noshape_ui::floating();
    let side = if new_look { noshape_ui::t().form.pad } else { 6. };
    let caption_side = if new_look { noshape_ui::text_inset() } else { px(0.) };
    let mut cuts = 0;
    for lang in ["en", "de"] {
        crate::i18n::set_current(lang);
        let mut lines_before = 2;
        let mut one_line_top = None;
        let mut list_width = px(0.);
        for width in [235., 260., 300., 340., 380., 420., 480., 717.] {
            crate::ui::set_right_panel_w(width);
            cx.update(|window, _| window.refresh());
            draw(&mut cx, window);
            let at = format!("{lang}, {width} px");
            let [pane, more, list, add, caption] =
                ["docked-pane", "bom-more", "bom-type", "bom-add-column", "bom-type-caption"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{at}: {id}")));
            println!("{at}: pane {pane:?} caption {caption:?} list {list:?} add {add:?} more {more:?}");
            assert!((f32::from(pane.size.width) - width).abs() <= 1.5, "{at}: {pane:?}");
            assert!((f32::from(pane.right() - more.right()) - side).abs() <= 1.5, "{at}: ⋯ at the right end: {more:?} in {pane:?}");
            assert!(if lang == "en" { list.size.width == noshape_ui::text_width(120.) } else { list.size.width >= noshape_ui::text_width(120.) }, "{at}: {list:?}");
            assert!(caption.left() >= pane.left() && caption.right() <= list.left() && list.right() < pane.right(), "{at}: {caption:?} {list:?}");
            assert!(add.right() <= more.left() && (add.center().y - more.center().y).abs() <= px(1.), "{at}: {add:?} {more:?} on one line");
            list_width = list.size.width;
            let one_line = (add.center().y - list.center().y).abs() <= px(1.);
            if one_line {
                assert!(list.right() < add.left() && more.left() - add.right() <= px(9.), "{at}: {add:?} beside ⋯, right of {list:?}");
                assert!(*one_line_top.get_or_insert(list.top()) == list.top(), "{at}: {list:?}");
            } else {
                assert!(add.top() >= list.bottom() - px(1.) && add.left() - pane.left() <= px(side + 2.), "{at}: {add:?} under {list:?}, at the left end");
                let down = f32::from(add.center().y - list.center().y);
                assert!(new_look || (down - 26.).abs() <= 1., "{at}: 26 px lower, not {down}");
            }
            let lines = if one_line { 1 } else { 2 };
            assert!(lines <= lines_before, "{at}: a wider panel takes no more lines");
            assert!(lang != "en" || (width > 340. || lines == 2) && (width < 420. || lines == 1), "{at}: {lines} lines");
            assert!(width < 700. || lines == 1, "{at}: {lines} lines");
            lines_before = lines;
            // A cut caption shows all of it when hovered, a whole one nothing.
            let text = crate::i18n::tr("BOM type:");
            let whole = px(cx.update(|w, _| crate::ui::text_width(w, &text, f32::from(noshape_ui::text_step(14.))))) + caption_side + noshape_ui::spaced(10.);
            let cut = whole > caption.size.width + px(1.);
            assert!(!cut || (lang == "de" && width < 300.), "{at}: {caption:?} holds {whole:?}");
            cuts += u32::from(cut);
            cx.simulate_mouse_move(caption.center(), None, Modifiers::default());
            cx.executor().advance_clock(std::time::Duration::from_millis(900));
            draw(&mut cx, window);
            draw(&mut cx, window);
            assert_eq!(cx.debug_bounds("tip-text").is_some(), cut, "{at}: the caption's tooltip");
            cx.simulate_mouse_move(gpui_kit::point(pane.center().x, pane.bottom() - px(40.)), None, Modifiers::default());
            draw(&mut cx, window);
            // Both open their menus where they stand now.
            for (place, item) in [(add, "Mass"), (more, "Copy table")] {
                cx.simulate_click(place.center(), Modifiers::default());
                draw(&mut cx, window);
                let labels = cx.update(|_, cx| crate::os_menu::open_labels(cx));
                assert!(labels.iter().any(|l| l == item), "{at}: {item} in {labels:?}");
                cx.simulate_click(gpui_kit::point(pane.center().x, pane.bottom() - px(40.)), Modifiers::default());
                assert!(!cx.update(|_, cx| crate::os_menu::is_open(cx)), "{at}: a click beside the menu closes it");
                draw(&mut cx, window);
            }
        }
        // Its longest name keeps 6 px to the arrow.
        for kind in ["Structured", "Flattened"] {
            let text = crate::i18n::tr(kind);
            let wide = px(cx.update(|w, _| crate::ui::text_width(w, &text, f32::from(noshape_ui::text_step(14.)))));
            assert!(wide + noshape_ui::spaced(12.) + px(6. + 14.) <= list_width, "{lang}: {text} is {wide:?} wide in {list_width:?}");
        }
    }
    assert!(cuts > 0, "German's caption is cut at the narrowest");
    if new_look {
        return;
    }
    // Live's row is on two lines at 331 px and on one at 341. The app's Roboto writes "BOM type:" 63.9 px wide and
    // "Add column" 69.5, the tests' text system wider: the row grows by the difference.
    crate::i18n::set_current("en");
    let text = cx.update(|w, _| crate::ui::text_width(w, "BOM type:", 14.) + crate::ui::text_width(w, "Add column", 13.));
    for (row, lines) in [(331., 2), (341., 1)] {
        crate::ui::set_right_panel_w(row + 14. + text - (63.9 + 69.5));
        cx.update(|window, _| window.refresh());
        draw(&mut cx, window);
        let [list, add] = ["bom-type", "bom-add-column"].map(|id| cx.debug_bounds(id).unwrap());
        let one_line = (add.center().y - list.center().y).abs() <= px(1.);
        println!("a row of {row} px, text {text}: {list:?} {add:?}");
        assert_eq!(if one_line { 1 } else { 2 }, lines, "a row of {row} px: {list:?} {add:?}");
    }
}

/// The words of an assembly's empty panels and the link under them, in the narrowest panel and a wide one, also in German.
#[gpui::test]
fn the_words_of_the_empty_panels_wrap_inside_a_narrow_panel(cx: &mut TestAppContext) {
    const TEST: &str = "the_words_of_the_empty_panels_wrap_inside_a_narrow_panel";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let path = pattern_document(cx, "empty-panels");
    let (window, view) = open_assembly_with_front(cx, &path);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    cx.simulate_resize(size(px(1600.), px(900.)));
    let mut wrapped = 0;
    for (panel, name) in [(super::SidePanel::Configurations, "Configurations"), (super::SidePanel::Explode, "Exploded views"), (super::SidePanel::Positions, "Named positions")] {
        cx.update(|_, cx| view.update(cx, |v, cx| {
            v.panel = Some(panel);
            cx.notify();
        }));
        for lang in ["en", "de"] {
            crate::i18n::set_current(lang);
            for width in [229., 600.] {
                crate::ui::set_right_panel_w(width);
                cx.update(|window, _| window.refresh());
                draw(&mut cx, window);
                let lines = noshape_ui_test_support::assert_empty_words_stand_inside(&mut cx, "docked-pane", &format!("{name}, {lang}, {width} px"));
                assert!(width < 300. || lines == 1, "{name}, {lang}, {width} px: {lines} lines");
                wrapped += usize::from(lines > 1);
            }
        }
        crate::i18n::set_current("en");
    }
    assert!(wrapped > 0, "no link wrapped");
}

/// Live hm1230-asm-cfgvarbox3: the Configurations box's configuration variable applies on Enter, its text selected, or
/// when the field is left, each value an undo step; one out of range or not a value stays in the field, whatever Undo
/// does, and Esc brings the last good one back; so does Enter in an emptied field.
#[gpui::test]
fn the_configurations_box_takes_a_typed_variable(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "cfg-variable");
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("escape", gpui_kit::component::input::Escape, Some("Input"))]));
    let (id, list) = cx.update(|cx| view.update(cx, |v, cx| v.edit("Configure", cx, |a| {
        let list = noshape_ops::asm_config::add_input(a, "List", Some("Finish"));
        let id = noshape_ops::asm_config::add_input(a, "Variable", Some("Height"));
        let input = a.configuration.inputs.iter_mut().find(|i| i.id == id).unwrap();
        let noshape_model::configuration::ConfigInputKind::Variable { min, max, .. } = &mut input.kind else { panic!("a variable") };
        (*min, *max) = (Some(noshape_units::ExprValue::new("5 mm")), Some(noshape_units::ExprValue::new("100 mm")));
        (id, list)
    }).unwrap()));
    cx.update_window(window, |_, w, cx| {
        w.activate_window();
        view.update(cx, |v, _| v.ui.cfg_box.height = Some(150.));
    }).unwrap();
    draw(cx, window);
    draw(cx, window);
    let field: &'static str = Box::leak(format!("cfgbox-val-{id}").into_boxed_str());
    let press = |cx: &mut TestAppContext, keys: &str| gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(keys);
    let typed = |cx: &mut TestAppContext, text: &str| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(field).expect("Height's field").center();
        vcx.simulate_click(at, gpui_kit::Modifiers::default());
        vcx.simulate_keystrokes("secondary-a");
        vcx.simulate_input(text);
    };
    let leave = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
        }).unwrap();
    };
    let read = |cx: &mut TestAppContext| {
        draw(cx, window);
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            (v.ui.cfg_fields.shown(&id, cx).expect("Height's field"), v.variable_scope(cx).get(&id).map(|q| (q.value * 1e6).round() / 1e3))
        })
    };
    let selected = |cx: &mut TestAppContext| {
        let state = cx.update(|cx| view.read(cx).ui.cfg_fields.state(&id, cx)).expect("Height's field");
        cx.update_window(window, |_, w, cx| {
            let focused = gpui_kit::Focusable::focus_handle(state.read(cx), cx).is_focused(w);
            (focused, state.read(cx).selected_value().to_string())
        }).unwrap()
    };
    let step = |cx: &mut TestAppContext, undo: bool| {
        let doc = cx.update(|cx| view.read(cx).doc.clone());
        cx.update(|cx| doc.update(cx, |d, cx| if undo { d.undo(cx) } else { d.redo(cx) }));
    };
    let is = |shown: &str, mm: f64| (shown.to_string(), Some(mm));
    assert_eq!(read(cx), is("10 mm", 10.), "the default");
    typed(cx, "55");
    assert_eq!(read(cx), is("55", 10.), "nothing applies while it is typed");
    press(cx, "enter");
    assert_eq!(read(cx), is("55 mm", 55.), "Enter applies it, the unit added");
    assert_eq!(selected(cx), (true, "55 mm".to_string()), "its text selected");
    typed(cx, "60");
    leave(cx);
    assert_eq!(read(cx), is("60 mm", 60.), "so does leaving the field");
    step(cx, true);
    assert_eq!(read(cx), is("55 mm", 55.), "Undo takes one value back");
    step(cx, true);
    assert_eq!(read(cx), is("10 mm", 10.), "and the one before");
    step(cx, false);
    step(cx, false);
    assert_eq!(read(cx), is("60 mm", 60.), "Redo brings both back");
    let picked = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.config_values.0.get(&list).cloned());
    let before = picked(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_active_config(&list, "picked".into(), w, cx))).unwrap();
    step(cx, true);
    assert_eq!((picked(cx), read(cx)), (before, is("60 mm", 60.)), "a list's pick is a step too (hm1230-asm-cfgvarbox4)");
    step(cx, false);
    assert_eq!(picked(cx).as_deref(), Some("picked"), "and Redo picks it again");
    step(cx, true);
    for (text, stays) in [("500", "500 mm"), ("abc", "abc")] {
        typed(cx, text);
        press(cx, "enter");
        assert_eq!(read(cx), is(stays, 60.), "{text} is refused");
        assert_eq!(selected(cx), (true, stays.to_string()), "{text} selected");
    }
    leave(cx);
    step(cx, true);
    assert_eq!(read(cx), is("abc", 55.), "Undo leaves a refused text");
    step(cx, false);
    typed(cx, "500");
    press(cx, "enter escape");
    assert_eq!(read(cx), is("60 mm", 60.), "Esc brings the last good value back");
    assert!(!selected(cx).0, "and leaves the field");
    typed(cx, "");
    press(cx, "backspace enter");
    assert_eq!(read(cx), is("60 mm", 60.), "Enter in an emptied field too");
    assert_eq!(selected(cx), (true, String::new()), "nothing selected then");
    typed(cx, "20+5");
    press(cx, "enter");
    assert_eq!(read(cx), is("(20+5) mm", 25.), "a sum stays as typed");
    typed(cx, "");
    press(cx, "backspace enter");
    assert_eq!(read(cx), is("(20+5) mm", 25.), "and comes back so in the emptied field");
    let state = cx.update(|cx| view.read(cx).ui.cfg_fields.state(&id, cx)).unwrap();
    assert_eq!(cx.update(|cx| state.read(cx).selected_range()), 9..9, "the caret at its end");
    press(cx, "escape");
    assert!(!selected(cx).0, "Esc leaves the field with nothing typed too");
    assert_eq!(read(cx), is("25 mm", 25.), "it reads as its value once left");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let position = vcx.debug_bounds(field).unwrap().center();
    vcx.simulate_click(position, gpui_kit::Modifiers::default());
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position, click_count: 2, ..Default::default() });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position, click_count: 2, ..Default::default() });
    assert_eq!(selected(cx), (true, "(20+5) mm".to_string()), "a double click selects the whole text");
    leave(cx);
    for _ in 0..4 {
        step(cx, true);
    }
    draw(cx, window);
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.cfg_fields.is_empty()), "no field without the input");
}

/// Live 12-30: with three inputs the assembly's Configurations box stays 80 px high, a header of 35 px over rows 28 px
/// apart, and they scroll; its splitter makes it higher.
#[gpui::test]
fn the_configurations_box_keeps_its_height_and_scrolls(cx: &mut TestAppContext) {
    let (window, view) = pattern_assembly(cx, "cfg-box-height");
    let add = |cx: &mut TestAppContext, kind: &'static str, name: &'static str| {
        let id = cx.update(|cx| view.update(cx, |v, cx| v.edit("Configure", cx, |a| noshape_ops::asm_config::add_input(a, kind, Some(name))).unwrap()));
        draw(cx, window);
        draw(cx, window);
        id
    };
    let bounds = |cx: &mut TestAppContext, name: String| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(name.into_boxed_str()));
    let height = |cx: &mut TestAppContext| f32::from(bounds(cx, "cfg-box".into()).expect("the box").size.height);
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    let variant = add(cx, "List", "Variant");
    let one = height(cx);
    assert!(near(one, 80.), "one input: {one}");
    let size = add(cx, "Variable", "Height");
    add(cx, "List", "Finish");
    let three = height(cx);
    assert!(near(three, 80.), "three inputs: {three}");
    assert!(cx.update(|cx| view.read(cx).ui.cfg_box.overflows()), "the others scroll");
    let pane = bounds(cx, "cfg-box".into()).unwrap();
    let field = |cx: &mut TestAppContext, id: &str| bounds(cx, format!("cfgbox-field-{id}")).expect("the input's field");
    let (first, second) = (field(cx, &variant), field(cx, &size));
    assert!(near(f32::from(second.center().y - first.center().y), 28.), "rows 28 px apart: {first:?} {second:?}");
    assert!(near(f32::from(pane.right() - first.right()), 25.), "room for the scrollbar: {first:?} in {pane:?}");
    let grip = gpui_kit::point(pane.center().x, pane.bottom());
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(grip, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    for by in [10., 60., 100.] {
        vcx.simulate_mouse_move(grip + gpui_kit::point(px(0.), px(by)), gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    }
    vcx.simulate_mouse_up(grip + gpui_kit::point(px(0.), px(100.)), gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    draw(cx, window);
    draw(cx, window);
    let dragged = height(cx);
    assert!((dragged - 180.).abs() < 2., "dragged 100 px down: {dragged}");
    assert!(!cx.update(|cx| view.read(cx).ui.cfg_box.overflows()), "all three show");
}

/// An assembly whose named positions and whose configuration table (its input's id is returned) have a column beside Name.
fn assembly_with_wide_tables(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>, String) {
    use noshape_model::assembly::config::{ConfigTarget, param};
    let path = pattern_document(cx, name);
    let (window, view) = open_assembly_with_front(cx, &path);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_mate(MateType::Revolute, w, cx);
            let (a, b) = (face_connector(v, "Part 2 <1>", false, cx), face_connector(v, "Part 1 <1>", true, cx));
            v.deliver_connector(a, w, cx);
            v.deliver_connector(b, w, cx);
            v.accept_mate(w, cx);
        });
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(100));
    cx.run_until_parked();
    let list = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mate = v.assembly(cx).unwrap().mates.iter().find(|m| m.name == "Revolute 1").expect("Revolute 1").id;
            v.open_np_driver(mate, cx);
            v.toggle_np_driver(mate, 0, cx);
            v.accept_np_driver(cx);
            let pattern = v.assembly(cx).unwrap().patterns[0].id;
            let mut list = String::new();
            v.edit("Rows", cx, |a| {
                let first = a.named_positions[0].clone();
                a.named_positions.extend((2..=30).map(|n| noshape_model::assembly::NamedPosition { name: format!("Named position {n}"), key: None, ..first.clone() }));
                list = noshape_ops::asm_config::add_input(a, "List", Some("Size"));
                for n in 0..12 {
                    noshape_ops::asm_config::add_option(a, &list, &format!("Option {n}"));
                }
                assert!(noshape_ops::asm_config::configure(a, &list, ConfigTarget::Pattern(pattern), param::DISTANCE));
            });
            v.ui.np_count = 30;
            list
        })
    });
    (window, view, list)
}

/// The new look's tables that are wider than their panel: as far from its right side as from its left, there their columns
/// scroll sideways; names start where every text on the panel does.
#[gpui::test]
fn a_wide_table_keeps_its_room_on_both_sides_of_its_panel(cx: &mut TestAppContext) {
    use noshape_ui_test_support::WideTable;
    const TEST: &str = "a_wide_table_keeps_its_room_on_both_sides_of_its_panel";
    if noshape_ui_test_support::run_in_each_theme(module_path!(), TEST, crate::theme::set_dark).is_some() {
        return;
    }
    let (window, view, list) = assembly_with_wide_tables(cx, "wide-tables");
    let configured: &'static str = format!("acfg-table-{list}").leak();
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    crate::ui::set_right_panel_w(crate::ui::RIGHT_PANEL_MIN);
    let form = &noshape_ui::t().form;
    for (panel, table, row, names) in [
        (super::SidePanel::Bom, "bom-columns", "bom-columns", &["Bill of materials", "BOM type:"][..]),
        (super::SidePanel::Positions, "np-table", "np-table", &["Named positions"][..]),
        (super::SidePanel::Configurations, configured, configured, &[][..]),
    ] {
        cx.simulate_resize(size(px(1200.), px(800.)));
        cx.update(|_, cx| {
            view.update(cx, |v, cx| {
                v.panel = Some(panel);
                cx.notify();
            })
        });
        draw(&mut cx, window);
        WideTable { panel: "docked-pane", table, row, names, room: form.pad, text: form.pad + form.text_inset }.check(&mut cx, table);
    }
}

/// In a panel too narrow for its table the cell that is typed in comes into view as in live, and Name stays at the left
/// (live hm1231-asm-narrownp2; the configuration table's as the Part Studio's, hm1231-ps-narrowcfg).
#[gpui::test]
fn a_narrow_tables_cell_comes_into_view_beside_its_name(cx: &mut TestAppContext) {
    const TEST: &str = "a_narrow_tables_cell_comes_into_view_beside_its_name";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let (window, view, list) = assembly_with_wide_tables(cx, "narrow-tables");
    let option = cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.edit("Columns", cx, |a| {
                let mate = a.position_drivers[0].0;
                a.position_drivers = vec![(mate, 0), (mate, 1), (mate, 2)];
            });
            v.asm_configuration(cx).inputs.iter().find(|i| i.id == list).and_then(|i| match &i.kind {
                noshape_model::configuration::ConfigInputKind::List { options, .. } => Some(options[0].id.clone()),
                _ => None,
            })
        })
    });
    let option = option.expect("the list's first option");
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    crate::ui::set_right_panel_w(crate::ui::RIGHT_PANEL_MIN);
    cx.simulate_resize(size(px(1200.), px(800.)));
    let select = |cx: &mut gpui_kit::VisualTestContext, panel: super::SidePanel, col: Option<usize>| {
        cx.update(|window, cx| {
            view.update(cx, |v, cx| {
                v.panel = Some(panel);
                match (panel, col) {
                    (super::SidePanel::Positions, Some(col)) => v.edit_np_cell(1, col, "1".into(), window, cx),
                    (_, Some(0)) => v.frame_cfg_cell(format!("opt-{list}-{option}"), window, cx),
                    (_, Some(col)) => v.frame_cfg_cell(format!("cv-{}-{option}", col - 1), window, cx),
                    _ => {}
                }
                cx.notify();
            })
        });
        draw(cx, window);
    };
    for (panel, head, columns, back) in [(super::SidePanel::Positions, "np-head", 3, 44.), (super::SidePanel::Configurations, "acfg-head", 1, f32::MAX)] {
        let at = |cx: &mut gpui_kit::VisualTestContext, col: &str| cx.debug_bounds(format!("{head}-{col}").leak()).unwrap_or_else(|| panic!("{head}-{col} drawn"));
        select(&mut cx, panel, None);
        let (table, name, start) = (cx.debug_bounds("wide-table").unwrap(), at(&mut cx, "name"), at(&mut cx, "0"));
        assert!(start.left() < table.right() && start.right() > table.right(), "{panel:?}: the panel cuts the first column: {start:?} in {table:?}");
        for col in 1..=columns {
            select(&mut cx, panel, Some(col));
            let cell = at(&mut cx, &(col - 1).to_string());
            assert!((cell.right() - table.right()).abs() <= px(1.5), "{panel:?}: column {col} ends with the table: {cell:?} in {table:?}");
            assert_eq!(at(&mut cx, "name"), name, "Name stays in place");
        }
        let far = at(&mut cx, "0").left();
        select(&mut cx, panel, Some(0));
        let moved = f32::from(at(&mut cx, "0").left() - far);
        assert!((moved - f32::from(start.left() - far).min(back)).abs() <= 1., "{panel:?}: back on Name by {moved}");
    }
}

/// Live hm1231-asm-cfgclick: a click on another configuration's name or value only selects the cell, a second click too;
/// a double-click on the name opens it for renaming.
#[gpui::test]
fn a_click_on_an_assemblys_configuration_row_doesnt_switch_to_it(cx: &mut TestAppContext) {
    let (window, view, list) = assembly_with_wide_tables(cx, "config-click");
    let other = cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.panel = Some(super::SidePanel::Configurations);
            cx.notify();
            let a = v.assembly(cx).expect("the assembly");
            match &a.configuration.inputs.iter().find(|i| i.id == list).expect("the list").kind {
                noshape_model::configuration::ConfigInputKind::List { options, .. } => options[1].id.clone(),
                _ => unreachable!("a list"),
            }
        })
    });
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    cx.simulate_resize(size(px(1600.), px(900.)));
    draw(&mut cx, window);
    let shown = |cx: &gpui_kit::VisualTestContext| view.read_with(cx, |v, _| v.ui.config_values.0.get(&list).cloned());
    let before = shown(&cx);
    assert_ne!(before.as_deref(), Some(other.as_str()));
    let row = cx.debug_bounds(Box::leak(format!("acfg-row {list} {other}").into_boxed_str())).expect("the second option's row");
    for (what, x) in [("its name", 40.), ("its name again", 40.), ("its value", f32::from(row.size.width) - 20.)] {
        cx.simulate_click(row.origin + gpui_kit::point(px(x), row.size.height / 2.), Default::default());
        draw(&mut cx, window);
        assert_eq!(shown(&cx), before, "a click on {what} switches nothing");
    }
    let position = row.origin + gpui_kit::point(px(40.), row.size.height / 2.);
    cx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position, click_count: 2, ..Default::default() });
    cx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position, click_count: 2, ..Default::default() });
    draw(&mut cx, window);
    let edited = view.read_with(&cx, |v, _| v.ui.cfg_edit.as_ref().map(|e| e.key.clone()));
    assert_eq!(edited, Some(format!("opt-{list}-{other}")), "a double-click renames it");
    assert_eq!(shown(&cx), before, "and doesn't switch");
}

/// ← and → go round in a row of Named positions, Tab and Shift+Tab through all its cells and the empty last row (live
/// hm1231-asm-narrownp2); a click selects, Enter and typing edit (live hm1231-asm-narrownp).
#[gpui::test]
fn arrows_and_tab_go_through_the_named_positions_cells(cx: &mut TestAppContext) {
    let (window, view, _) = assembly_with_wide_tables(cx, "position-keys");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.edit("Two rows, a driven and a subassembly column", cx, |a| {
                a.named_positions.truncate(2);
                a.position_subs = vec![a.instances[0].id];
            });
            v.panel = Some(super::SidePanel::Positions);
            cx.notify();
        })
    });
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    cx.simulate_resize(size(px(1600.), px(900.)));
    draw(&mut cx, window);
    let table = cx.debug_bounds("np-table").expect("the table");
    let name = cx.debug_bounds("np-head-name").expect("its Name column");
    let first = gpui_kit::point(name.center().x, name.bottom() + px(17.));
    assert!(table.contains(&first), "the first row's name: {first:?} in {table:?}");
    let chosen = |cx: &mut gpui_kit::VisualTestContext| {
        draw(cx, window);
        assert!(cx.debug_bounds("np-selected").is_some(), "the selected cell has its frame");
        view.read_with(cx, |v, _| v.ui.np_selected.as_ref().map(|c| (c.row, c.col)))
    };
    cx.simulate_click(first, Default::default());
    assert_eq!(chosen(&mut cx), Some((0, 0)), "a click selects");
    assert!(view.read_with(&cx, |v, _| v.ui.np_cell.is_none()), "and opens no input");
    for (n, (key, cell)) in [
        ("left", (0, 2)),
        ("right", (0, 0)),
        ("tab", (0, 1)),
        ("tab", (0, 2)),
        ("tab", (1, 0)),
        ("shift-tab", (0, 2)),
        ("tab", (1, 0)),
        ("left", (1, 2)),
        ("tab", (2, 0)),
        ("right", (2, 0)),
        ("tab", (0, 0)),
        ("shift-tab", (2, 0)),
        ("tab", (0, 0)),
        // The empty row is left out.
        ("down", (1, 0)),
        ("down", (0, 0)),
        ("up", (1, 0)),
        ("up", (0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        cx.simulate_keystrokes(key);
        assert_eq!(chosen(&mut cx), Some(cell), "after {key}, step {n}");
    }
    let typed = |cx: &mut gpui_kit::VisualTestContext| view.read_with(cx, |v, cx| v.ui.np_cell.as_ref().map(|c| c.input.read(cx).value().to_string()));
    cx.simulate_keystrokes("enter");
    draw(&mut cx, window);
    assert_eq!(typed(&mut cx).as_deref(), Some("Named position 1"), "Enter edits what is there");
    cx.simulate_keystrokes("enter");
    assert_eq!(chosen(&mut cx), Some((1, 0)), "Enter in the edit goes to the row below");
    cx.simulate_keystrokes("enter");
    draw(&mut cx, window);
    cx.simulate_keystrokes("enter");
    assert_eq!(chosen(&mut cx), Some((1, 0)), "the last row stays");
    cx.simulate_click(first, Default::default());
    chosen(&mut cx);
    cx.simulate_keystrokes("o p e n enter");
    draw(&mut cx, window);
    let names = |cx: &mut gpui_kit::VisualTestContext| -> Vec<String> { view.read_with(cx, |v, cx| v.assembly(cx).unwrap().named_positions.iter().map(|p| p.name.clone()).collect()) };
    assert_eq!(names(&mut cx), ["open", "Named position 2"], "typing replaces it, no key is a shortcut");
    cx.simulate_keystrokes("up");
    assert_eq!(chosen(&mut cx), Some((0, 0)));
    for (key, text) in [("space", "open"), ("backspace", ""), ("x", "x")] {
        cx.simulate_keystrokes(key);
        draw(&mut cx, window);
        assert_eq!(typed(&mut cx).as_deref(), Some(text), "{key} edits");
        cx.simulate_keystrokes("escape");
        assert_eq!(chosen(&mut cx), Some((0, 0)), "Escape in the edit selects its cell");
        assert_eq!((typed(&mut cx), names(&mut cx)[0].as_str()), (None, "open"), "after {key} and Escape");
    }
    for key in ["escape", "delete"] {
        cx.simulate_keystrokes(key);
        assert_eq!(chosen(&mut cx), Some((0, 0)), "{key} keeps the selected cell");
        assert_eq!((typed(&mut cx), names(&mut cx)[0].as_str()), (None, "open"), "{key} changes nothing");
    }
    cx.simulate_keystrokes("s h u t tab");
    assert_eq!(chosen(&mut cx), Some((0, 1)), "Tab in the edit goes on");
    assert_eq!(names(&mut cx), ["shut", "Named position 2"], "with what was typed");
    cx.simulate_keystrokes("shift-tab enter shift-tab");
    assert_eq!(chosen(&mut cx), Some((2, 0)), "Shift+Tab in the edit goes back");
}
