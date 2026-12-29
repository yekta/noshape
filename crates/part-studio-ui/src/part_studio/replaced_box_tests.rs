//! A custom feature's arrow changes the value of the number box that has the keyboard: the box is made again with the
//! new value, and the old box losing the keyboard writes nothing.

use super::late_arrow::wait_a_bit;
use super::*;
use gpui_kit::App;
use noshape_model::display::FeatureManipulator;

const SLIDER: &str = r#"FeatureScript 3112;
import(path : "onshape/std/common.fs", version : "3112.0");
annotation { "Feature Type Name" : "Slider", "Manipulator Change Function" : "sliderChange" }
export const slider = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size" }
        isLength(definition.size, LENGTH_BOUNDS);
        annotation { "Name" : "Height" }
        isLength(definition.height, LENGTH_BOUNDS);
    }
    {
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * millimeter, "corner2" : vector(definition.size, 20 * millimeter, definition.height) });
        addManipulators(context, id, { "heightArrow" : linearManipulator({ "base" : vector(5, 10, 0) * millimeter, "direction" : vector(0, 0, 1), "offset" : definition.height, "primaryParameterId" : "height" }) });
    });
export function sliderChange(context is Context, definition is map, newManipulators is map) returns map
{
    definition.height = abs(newManipulators["heightArrow"].offset);
    return definition;
}
"#;

struct Slider {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
}

impl Slider {
    /// The feature's dialog: a new one (the document's first), or "Slider 1" (Size 12, Height 20, no units) edited.
    fn open(cx: &mut TestAppContext, scratch: &str, new: bool) -> Self {
        let mut ty = String::new();
        let (window, view) = part_studio_with(cx, scratch, |path| {
            drop(crate::session::Session::create(path, crate::user_units::new_document()).unwrap());
            let mut ctx = noshape_ops::Ctx::new();
            let mut call = |tool: &str, args: serde_json::Value| noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
            call("document_open", serde_json::json!({ "path": path.to_str().unwrap() }));
            call("tab_create", serde_json::json!({ "kind": "featurestudio", "name": "Slider" }));
            call("featurestudio_edit", serde_json::json!({ "tab": "Slider", "source": SLIDER }));
            let types = call("featurestudio_commit", serde_json::json!({ "tab": "Slider" }));
            ty = types["feature_types"].as_array().unwrap().iter().find(|t| t["name"] == "Slider").and_then(|t| t["type"].as_str()).expect("the feature type").to_string();
            if !new {
                call("feature_add", serde_json::json!({ "tab": "Part Studio 1", "type": ty, "name": "Slider 1", "params": { "size": "12", "height": "20" } }));
            }
            drop(ctx);
            crate::session::Session::open(path).unwrap()
        });
        let s = Self { window, view };
        cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
        s.settle(cx);
        s.act(cx, |v, w, cx| match v.studio(cx).and_then(|s| s.features.last().map(|f| f.id)) {
            Some(id) if !new => v.edit_feature(id, w, cx),
            _ => v.start_feature(&ty, w, cx),
        });
        wait_until(cx, window, |cx| {
            let v = s.view.read(cx);
            !v.ui_busy() && v.ui.before_context.is_some() && !v.feature_manipulators(cx).is_empty()
        });
        draw(cx, window);
        s
    }

    fn act<R>(&self, cx: &mut TestAppContext, f: impl FnOnce(&mut PartStudioView, &mut Window, &mut gpui_kit::Context<PartStudioView>) -> R) -> R {
        cx.update_window(self.window, |_, w, cx| self.view.update(cx, |v, cx| f(v, w, cx))).unwrap()
    }

    fn settle(&self, cx: &mut TestAppContext) {
        wait_until(cx, self.window, |cx| self.view.read(cx).ui.std_manip_task.is_none() && !self.view.read(cx).ui_busy());
        draw(cx, self.window);
        wait_until(cx, self.window, |cx| !self.view.read(cx).ui_busy());
    }

    fn click(&self, cx: &mut TestAppContext, selector: &'static str) {
        let mut cx = gpui_kit::VisualTestContext::from_window(self.window, cx);
        let at = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector}")).center();
        cx.simulate_click(at, Modifiers::default());
    }

    fn typed(&self, cx: &mut TestAppContext, field: &'static str, keys: &str) {
        self.click(cx, field);
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_keystrokes(&format!("secondary-a {keys} tab"));
        self.settle(cx);
    }

    /// Height's arrow held at `to` metres.
    fn drag(&self, cx: &mut TestAppContext, to: f64) {
        self.act(cx, |v, _, cx| {
            let (_, mut arrow) = v.feature_manipulators(cx).swap_remove(0);
            let FeatureManipulator::Linear { offset, .. } = &mut arrow else { panic!("no arrow: {arrow:?}") };
            *offset = to;
            v.std_manip_change(0, arrow, cx);
        });
    }

    /// Height's arrow let go at `to` metres, the answer waited for.
    fn arrow(&self, cx: &mut TestAppContext, to: f64) {
        self.drag(cx, to);
        self.settle(cx);
        self.act(cx, |v, w, cx| v.std_manip_end(Some("height".into()), w, cx));
        self.settle(cx);
    }

    /// The part on the screen, in mm.
    fn part(&self, cx: &mut TestAppContext) -> [f64; 3] {
        let (lo, hi) = cx.update(|cx| self.view.read(cx).display.bodies.last().and_then(|b| b.bounds)).expect("the part");
        [hi.x - lo.x, hi.y - lo.y, hi.z - lo.z].map(|l| (l * 1e4).round() / 10.0)
    }
}

/// Size typed and left with Tab (Height gets the keyboard), Height's arrow moved to each of `offsets`, then ✓: the
/// Height shown before ✓, Size and Height as saved.
fn saved_after(cx: &mut TestAppContext, scratch: &str, offsets: &[f64]) -> (Option<String>, [Option<String>; 2]) {
    let s = Slider::open(cx, scratch, false);
    s.typed(cx, "numf-size", "4 1");
    for &to in offsets {
        s.arrow(cx, to);
    }
    let shown = cx.update(|cx| s.view.read(cx).edit.as_ref().and_then(|e| e.dialog.read(cx).shown_text("height", cx)));
    s.click(cx, "dialog-ok");
    s.settle(cx);
    assert!(cx.update(|cx| s.view.read(cx).edit.is_none()), "✓ closes the dialog");
    let saved = cx.update(|cx| s.view.read(cx).studio(cx).map(|s| ["size", "height"].map(|k| s.features.last().and_then(|f| f.params.expr(k).map(|e| e.text.clone())))));
    (shown, saved.expect("the Part Studio"))
}

fn text(s: &str) -> Option<String> {
    Some(s.to_string())
}

/// The old box's "20", given its unit as it loses the keyboard, took the arrow's value back.
#[gpui::test]
fn an_arrows_value_isnt_taken_back_by_the_box_it_replaces(cx: &mut TestAppContext) {
    assert_eq!(saved_after(cx, "replaced-box", &[0.0263]), (text("26.3 mm"), [text("41 mm"), text("26.3 mm")]));
}

/// The second answer's box showed 30.2 mm, and ✓ saved the first one's 26.3 mm.
#[gpui::test]
fn an_arrows_earlier_value_doesnt_come_back(cx: &mut TestAppContext) {
    assert_eq!(saved_after(cx, "replaced-box-twice", &[0.0263, 0.0302]), (text("30.2 mm"), [text("41 mm"), text("30.2 mm")]));
}

/// The part follows the dialog's values, typed and dragged, in the document's first custom feature and in an edited one.
#[gpui::test]
fn the_preview_follows_the_dialog(cx: &mut TestAppContext) {
    for new in [true, false] {
        let s = Slider::open(cx, if new { "slider-new" } else { "slider-edited" }, new);
        s.typed(cx, "numf-size", "4 1");
        assert_eq!(s.part(cx)[0], 41.0, "Size typed, new {new}");
        s.typed(cx, "numf-height", "3 3");
        assert_eq!(s.part(cx), [41.0, 20.0, 33.0], "Height typed, new {new}");
        s.arrow(cx, 0.0263);
        assert_eq!(s.part(cx), [41.0, 20.0, 26.3], "the arrow, new {new}");
        s.typed(cx, "numf-size", "1 5");
        assert_eq!(s.part(cx), [15.0, 20.0, 26.3], "Size typed again, new {new}");
    }
}

/// ✓ and Undo before the arrow's last answer, then Redo once it has come: the typed Size and the Height let go at come
/// back together, in a new custom feature and in an edited one, with and without an answer from partway through the drag.
#[gpui::test]
fn a_late_arrow_value_comes_back_with_redo_in_a_custom_feature(cx: &mut TestAppContext) {
    for (new, partway) in [(true, false), (true, true), (false, false), (false, true)] {
        let case = format!("new {new}, partway {partway}");
        let s = Slider::open(cx, &format!("slider-redo-{new}-{partway}"), new);
        let view = s.view.clone();
        let saved = move |cx: &App| {
            let feature = view.read(cx).studio(cx)?.features.iter().rfind(|f| f.params.expr("size").is_some())?;
            Some(["size", "height"].map(|k| feature.params.expr(k).map(|e| e.text.clone())))
        };
        let before = cx.update(|cx| saved(cx));
        s.typed(cx, "numf-size", "4 1");
        s.typed(cx, "numf-height", "2 0");
        if partway {
            s.drag(cx, 0.0251);
            s.settle(cx);
        }
        s.drag(cx, 0.0302);
        s.act(cx, |v, w, cx| {
            v.std_manip_end(Some("height".into()), w, cx);
            v.accept_edit(false, w, cx);
            v.doc.update(cx, |d, cx| d.undo(cx));
        });
        for _ in 0..50 {
            wait_a_bit(cx, s.window);
        }
        s.settle(cx);
        assert_eq!(cx.update(|cx| saved(cx)), before, "undone, {case}");
        s.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.redo(cx)));
        for _ in 0..200 {
            wait_a_bit(cx, s.window);
        }
        s.settle(cx);
        assert_eq!(cx.update(|cx| saved(cx)), Some([text("41 mm"), text("30.2 mm")]), "redone, {case}");
        assert_eq!(s.part(cx), [41.0, 20.0, 30.2], "the part, {case}");
    }
}
