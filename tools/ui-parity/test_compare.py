"""The comparer's rules: `python3 -I tools/ui-parity/test_compare.py` (no output when they hold)."""
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location("run", Path(__file__).with_name("run.py"))
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)

line = {"kind": "line", "points": [[0.0, 0.0], [40.0, 0.0]]}
spline = {"kind": "spline", "points": [[0.0, 50.0], [20.0, 70.0]], "derivatives": [[5.0, 5.0], [5.0, -5.0]]}
live = {"sketch": {"entities": ["line", "spline"], "geometry": [line, spline]}}

# Within 0.01 mm: the same.
ours = {"sketch": {"entities": ["line", "spline"], "geometry": [{**line, "points": [[0.004, 0.0], [40.0, -0.006]]}, spline]}}
assert run.first_difference(live, ours) is None, run.first_difference(live, ours)
# A moved handle: named at its derivative.
moved = {**spline, "derivatives": [[5.0, 5.0], [5.0, -4.0]]}
ours = {"sketch": {"entities": ["line", "spline"], "geometry": [line, moved]}}
assert run.first_difference(live, ours) == (".sketch.geometry[1].derivatives[1][1]", -5.0, -4.0), run.first_difference(live, ours)
assert [d[0] for d in run.all_differences(live, ours)] == [".sketch.geometry[1].derivatives[1][1]"]
# A recording without geometry (live's before UIS-STATE-GEOMETRY) compares the kinds only.
assert run.first_difference({"sketch": {"entities": ["line", "spline"]}}, ours) is None
# Each side's own order: sorted by kind and points before comparing.
ours = {"sketch": {"geometry": [spline, {**line, "points": [[0.0, 0.0], [40.0, 0.0]]}]}}
assert run.first_difference({"sketch": {"geometry": [line, spline]}}, ours) is None
# What is told is the entity that is off, not a neighbour within the tolerance (hm1228-sk-ofsarcheld2 s221: a circle's
# radius of -0.85 was told as an arc 0.0001 mm off).
arc = {"kind": "arc", "points": [[5.0, 5.0]], "radius": 2.0}
circles = [{"kind": "circle", "points": [[60.03, 35.109]], "radius": r} for r in (10.1451, -0.8549)]
told = run.first_difference({"sketch": {"geometry": [arc, circles[0]]}},
                            {"sketch": {"geometry": [{**arc, "radius": 2.0001}, circles[1]]}})
assert told == (".sketch.geometry[1].radius", 10.1451, -0.8549), told
# Two entities either side of a tenth of a millimetre are the same two in any order.
pair = [{"kind": "point", "points": [[x, y]]} for x, y in ((1.0499, 5.0), (1.0501, 2.0))]
moved = [{"kind": "point", "points": [[x, y]]} for x, y in ((1.0501, 5.0), (1.0499, 2.0))]
assert run.first_difference({"sketch": {"geometry": pair}}, {"sketch": {"geometry": moved}}) is None
# One entity more or less.
told = run.first_difference({"sketch": {"geometry": [line, spline]}}, {"sketch": {"geometry": [spline]}})
assert told[0] == ".sketch.geometry[0]" and told[2] is None, told
assert run.first_difference({"sketch": {"geometry": [spline]}}, {"sketch": {"geometry": [line, spline]}}) == (".sketch.geometry.length", 1, 2)

# An offset spline: live's control points against ours' fit points and curve, compared along the cubic they describe.
import math
arc = lambda r, n: [[round(r * math.cos(math.pi / 2 * i / n), 4), round(r * math.sin(math.pi / 2 * i / n), 4)] for i in range(n + 1)]
ours = {"kind": "spline", "points": arc(30.0, 4), "curve": arc(30.0, 400)}


def poles(r, spans):
    """The control points of the even clamped cubic along that arc: each at the mean of its three knots, pushed out."""
    knots, h, out = [0, 0, 0] + list(range(1, spans)) + [spans] * 3, math.pi / 2 / spans, []
    for a, b, c in zip(knots, knots[1:], knots[2:]):
        mid = (a + b + c) / 3
        out_by = r * (1 + h * h * (mid * mid - (a * b + b * c + a * c) / 3) / 2)
        out.append([out_by * math.cos(h * mid), out_by * math.sin(h * mid)])
    return out


def offset(points, **more):
    return {"sketch": {"geometry": [{"kind": "spline", "points": points, **more}]}}


ours = {"sketch": {"geometry": [ours]}}
# (With 15 spans the control points of an arc of 30 lie 0.055 mm outside it, with 12 spans 0.086.)
for n in (15, 12):
    assert run.first_difference(offset(poles(30.0, n)), ours) is None, run.first_difference(offset(poles(30.0, n)), ours)
off = [[30.0, 0.0]] + poles(30.05, 40)[1:-1] + [[0.0, 30.0]]
assert run.first_difference(offset(off), ours) is not None, "0.05 mm off the curve differs"
# As many points by chance: still by the curve. A drawn spline's own points are compared one by one.
live = poles(30.0, 12)
chance = arc(30.0, 20)[:len(live) - 1] + [[0.0, 30.0]]
assert run.first_difference(offset(live), offset(chance, curve=arc(30.0, 400))) is None, "as many points by chance"
ends = [[0.0, 47.0], [-47.0, 0.0]]
drawn = run.first_difference(offset(live, derivatives=ends), offset(chance, curve=arc(30.0, 400), derivatives=ends))
assert drawn is not None, "a drawn spline's points differ"
short = {"sketch": {"geometry": [{"kind": "spline", "points": [[30.0, 0.0]] + arc(30.0, 40)[1:-2] + [[1.0, 29.98]]}]}}
assert run.first_difference(short, ours) is not None, "another end differs"

# Live's click pixels (SKETCH-CLICK-ONE-PIXEL): per scenario step, the take's `at` (from 11-26 14:05 on, when its sketch
# points were clicked at round(px)) and `atExact`.
import json, tempfile
with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
    json.dump({"recorded": "2026-11-26T14:06:45.447Z", "steps": [{"step": 1, "at": [155, 58]}, {"step": 3, "do": "key"}, {"step": 4, "at": [1083, 562]}, {"step": 5, "at": [[1, 2], [3, 4]]}]}, f)
assert run.live_clicks(f.name) == ([[155, 58], None, None, [1083, 562]], [], True), run.live_clicks(f.name)
with open(f.name, "w") as g:
    json.dump({"recorded": "2026-11-26T13:56:18.350Z", "steps": [{"step": 1, "at": [155, 58]}]}, g)
assert run.live_clicks(f.name) == ([], [], False)
with open(f.name, "w") as g:
    json.dump({"recorded": "2026-12-01T15:01:00.292Z", "steps": [{"step": 2, "at": [1121, 500], "atExact": [1121.223, 499.725]}]}, g)
assert run.live_clicks(f.name) == ([None, [1121, 500]], [None, [1121.223, 499.725]], True), run.live_clicks(f.name)
# Where live's pointer rested before each step: a click's `at`, then a key step's parked `pointer.at` (lead 11-26).
with open(f.name, "w") as g:
    json.dump({"steps": [{"step": 1, "at": [155, 58]}, {"step": 2, "at": [1083, 568]}, {"step": 3, "pointer": {"at": [1889, 932]}}, {"step": 4, "at": [1107, 516]}, {"step": 5, "do": "wait"}]}, g)
assert run.live_pointer_from(f.name) == [None, [155, 58], [1083, 568], [1889, 932], [1107, 516]], run.live_pointer_from(f.name)
Path(f.name).unlink()
# Remembered export settings per format (EXPORT-REMEMBERED-START): STL's own Units while the last export was STEP.
seed = {"Format": "STEP", "Options": "Store file in a new tab", "STL": {"STL Format": "Binary", "Units": "Millimeter", "Resolution": "Medium"}}
got = run.remembered_export(seed)
assert (got["format"], got["options"], got["stl_units"], got["stl_resolution"], got["stl_text"]) == ("STEP", 2, 4, 1, False), got
assert "mesh_resolution" not in run.remembered_export({"Format": "STL", "Resolution": "Fine"}), "STL's resolution is its own"
got = run.remembered_export({"Format": "OBJ", "STEP": {"Version": "AP214", "Use latest version": False, "Include derived tolerances in export": True}})
assert got["step"] == {"version": {"latest": False, "version": 1}, "derived_tolerances": True}, got
assert run.remembered_export({"Format": "PARASOLID", "Version": "37.1", "Use latest version": False})["parasolid"] == {"latest": False, "version": 1}
assert run.remembered_export({"Format": "STL", "GLB": {"Resolution": "Fine", "Compress": True}})["glb_compress"] is True, "GLB keeps its own Compress"
# Live's export toast names the start copy's file as its File name does.
for live_msg, ours in (("start spline-fillet-asm Copy 1 - Part 1 is being prepared for export. You will receive a notification with its status.", "Part Studio 1 - Part 1"),
                       ("start spline-fillet-asm asm Copy 1 is being prepared for export. You will receive a notification with its status.", "start spline-fillet-asm asm")):
    st = {"message": live_msg}
    run.normalize_live(st)
    assert st["message"] == ours + " is being prepared for export.", st

# Select ▸ open: live's recorder reads its menu with the Select row highlighted, ours the submenu; any other row stays.
menu = {"kind": "context-menu", "rows": ["Edit Extrude 1…", "Select", "Select other…"], "highlighted": 1, "disabled": []}
sub = {"kind": "context-menu", "rows": ["Protrusion faces", "Create selection…"], "highlighted": None, "disabled": []}
a, b = {"list": dict(menu)}, {"list": dict(sub)}
run.select_submenu_unread(a, b)
assert b["list"] == menu, b
a, b = {"list": dict(menu, highlighted=2)}, {"list": dict(sub)}
run.select_submenu_unread(a, b)
assert b["list"] == sub, b
menu = {"kind": "context-menu", "rows": ["Rename", "Edit…", "Edit sketches", "Delete"], "highlighted": 2, "disabled": []}
sub = {"kind": "context-menu", "rows": ["Edit Sketch 2…", "Edit Sketch 3…"], "highlighted": None, "disabled": []}
a, b = {"list": dict(menu)}, {"list": dict(sub)}
run.select_submenu_unread(a, b)
assert b["list"] == menu, b
a, b = {"list": dict(menu, highlighted=1)}, {"list": dict(sub)}
run.select_submenu_unread(a, b)
assert b["list"] == sub, b

# Select other: the same rows in another order match when the first row is live's; another first row or set doesn't.
live_rows = ["Face of Extrude 2", "Part 1", "Edge of Extrude 2", "Front plane"]
for rows, same in [(["Face of Extrude 2", "Front plane", "Edge of Extrude 2", "Part 1"], True),
                   (["Part 1", "Face of Extrude 2", "Edge of Extrude 2", "Front plane"], False),
                   (["Face of Extrude 2", "Part 1", "Front plane"], False)]:
    a, b = {"list": {"kind": "select-other", "rows": live_rows}}, {"list": {"kind": "select-other", "rows": rows}}
    run.select_other_as_set(a, b)
    assert (b["list"]["rows"] == live_rows) == same, (rows, b)

# A timed step (liveTiming, no moves) is a jump; a step with its moves is not.
import json, tempfile
with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
    json.dump({"steps": [{"step": 1, "moves": 1, "at": [1, 2]}, {"step": 3, "liveTiming": {"at": [5, 6]}}]}, f)
assert run.live_jumps(f.name) == [False, False, True], run.live_jumps(f.name)
assert run.live_pointer_from(f.name)[3:] == [] and run.live_pointer_from(f.name)[2] == [1, 2], run.live_pointer_from(f.name)
Path(f.name).unlink()

# The Import dialog's Units select live's recorder skipped (in its text, not its fields): ours' isn't compared.
units = {"label": "Units", "kind": "select", "value": "Millimeter"}
y_up = {"label": "Orient imported models with Y Axis Up", "kind": "checkbox", "value": False}
skipped = {"steps": [{"state": {"dialog": {"title": "Import to Onshape", "fields": [y_up], "text": "Orient … Units Centimeter Foot"}}}]}
ours = {"steps": [{"state": {"dialog": {"title": "Import to Noshape", "fields": [y_up, units]}}}]}
assert run.import_units_as_read(skipped, ours)["steps"][0]["state"]["dialog"]["fields"] == [y_up]
read = {"steps": [{"state": {"dialog": {"title": "Import to Onshape", "fields": [y_up, units], "text": "Orient … Units Centimeter Foot"}}}]}
ours = {"steps": [{"state": {"dialog": {"title": "Import to Onshape", "fields": [y_up, units]}}}]}
assert run.import_units_as_read(read, ours)["steps"][0]["state"]["dialog"]["fields"] == [y_up, units]

# A native select's pick that left live's focus in the hex field: that step and its wait, not the next type.
hexf = {"kind": "field", "text": "FF0000"}
steps = [{"step": 15, "do": {"do": "shot"}, "state": {"focus": hexf}},
         {"step": 16, "do": {"do": "click", "on": {"dropdown": "Tessellation quality", "pick": "Fine"}}, "state": {"focus": hexf}},
         {"step": 17, "do": {"do": "wait"}, "state": {"focus": hexf}},
         {"step": 18, "do": {"do": "type", "text": "1"}, "state": {"focus": hexf}}]
assert run.select_kept_steps(steps) == {"step 16", "step 17"}, run.select_kept_steps(steps)

# Spline end derivatives read alike as the fits of their own click-placed points stay alike once a drag keeps them
# (sk39-spline-end-drag s33).
def drawn(y, end):
    pts = [[0.0, 0.0], [15.1451, y], [30.0148, 0.0], end]
    fit = [[round(c, 4) for c in d] for d in run.fit_derivatives([[0.0, 0.0], [15.1451, y], [30.0148, 0.0], [45.1599, y]])]
    return {"sketch": {"geometry": [{"kind": "spline", "points": pts, "derivatives": fit}]}}
a, b = drawn(10.0508, [45.1599, 10.0508]), drawn(9.7755, [45.1599, 9.7755])
run.click_placed_points(a, b, 0.275)
assert b == a, (a, b)
a, b = drawn(10.0508, [49.8411, 20.0328]), drawn(9.7755, [49.8411, 19.964])
run.click_placed_points(a, b, 0.275)
assert b == a, (a, b)
b = drawn(9.7755, [49.8411, 19.964])
b["sketch"]["geometry"][0]["derivatives"][0][0] += 1
run.click_placed_points(a, b, 0.275)
assert b != a, "a pair never read alike differs"

# A spline's middle point snapped onto a curve after its fit: the derivatives are the fit of the clicked point, within the
# click's two pixels (rev591-spline-down s77, s85).
def snapped(mid, d0, d1):
    return {"sketch": {"geometry": [{"kind": "spline", "points": [[20.1017, 35.1091], mid, [20.1017, 5.0943]], "derivatives": [d0, d1]}]}}
for mid in ([26.1446, 20.2399], [26.1597, 20.24]):
    a = snapped(mid, [18.153, -29.7781], [-18.1051, -30.2508])
    b = snapped([26.1597, 20.2364], [18.1663, -29.7842], [-18.1197, -30.2448])
    run.click_placed_points(a, b, 0.18)
    assert b == a, (a, b)
b = snapped([26.1597, 20.2364], [18.1663, -29.7842], [-18.2197, -30.2448])
run.click_placed_points(a, b, 0.18)
assert b != a, "an end that no clicked point fits differs"
b = snapped([26.1597, 20.2364], [20.5, -29.7842], [-20.45, -30.2448])
run.click_placed_points(a, b, 0.18)
assert b != a, "the fit of a point farther off differs"

# A three-point arc's centre, amplified from a third click within two pixels, reads as live's (sketch-dim-arc-angle s6,
# live's iso camera: 0.56 mm a pixel on Top); a third click farther off still differs.
def arc(c, end):
    return {"sketch": {"geometry": [{"kind": "arc", "points": [c, [end, 0], [0, 0]], "radius": round(math.dist(c, [0, 0]), 4)}]}}
a, b = arc([9.9213, -4.9087], 19.8427), arc([10.0617, -6.0534], 20.1234)
run.click_placed_points(a, b, 0.56)
assert b == a, (a, b)
a, b = arc([9.9213, -4.9087], 19.8427), arc([10.0617, -9.0534], 20.1234)
run.click_placed_points(a, b, 0.56)
assert b != a, "a third click 1.7 mm off differs"

# A face of a sketch the take made: live's reader names its body, "Sketch" (maker-extrude-offset-ring s18).
live = {"selection": {"count": 1, "items": [{"kind": "FACE", "owner": "Sketch", "id": "JKC"}]}}
ours = {"selection": {"count": 1, "items": [{"kind": "FACE", "owner": "Sketch 2"}]}}
run.created_feature_owner(live, ours)
assert run.first_difference(live, ours) is None, run.first_difference(live, ours)
ours = {"selection": {"count": 1, "items": [{"kind": "FACE", "owner": "Part 1"}]}}
run.created_feature_owner(live, ours)
assert run.first_difference(live, ours) is not None, "a part's face still differs"

# A mate renamed while selected: live's reader keeps its old name, its row has the new one (hm1222-userflow5 s191).
def picked(owner, row):
    return {"selection": {"count": 1, "items": [{"kind": "FEATURE", "owner": owner}]}, "features": {"rows": [{"name": row, "selected": True}]}}
live, ours = picked("Revolute 1", "Arm hinge"), picked("Arm hinge", "Arm hinge")
run.renamed_feature_owner(live, ours)
assert run.first_difference(live, ours) is None, run.first_difference(live, ours)
live, ours = picked("Revolute 1", "Revolute 1"), picked("Arm hinge", "Revolute 1")
run.renamed_feature_owner(live, ours)
assert run.first_difference(live, ours) is not None, "another feature selected still differs"

# A measure readout within one in its last shown digit reads as live's; two off, or other digits, still differ.
def readout(v):
    return {"measure": {"readout": [{"name": "Area", "value": v, "units": "mm^2"}]}}
for ours_v, alike in (("46.429", True), ("46.431", True), ("46.428", False), ("46.43", False)):
    a, b = readout("46.430"), readout(ours_v)
    run.shown_digit_readouts(a, b)
    assert (b == a) == alike, (ours_v, b)

# A ✓ live clicked on the Create variable popup (`cvok`) is the popup's, the feature dialog's ✓ (`fok`) stays "ok".
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "live.json")
    live.write_text(json.dumps({"steps": [{"step": 1, "liveAction": {"js": "cvok"}}, {"step": 2, "liveAction": {"js": "fok"}}, {"step": 3, "liveAction": {"js": "cvcancel"}}]}))
    steps = [{"do": "click", "on": {"button": "ok"}}, {"do": "click", "on": {"button": "ok"}}, {"do": "click", "on": {"button": "cancel"}}]
    assert [s["on"]["button"] for s in run.popup_buttons_as_live(steps, live)] == ["cv-ok", "ok", "cv-cancel"]
    assert run.popup_buttons_as_live([{"do": "click", "on": {"button": "ok"}}], Path(d, "none.json")) is None

# A script step that opened Insert view with a click is that click on the tool; one that found it open stays a script step.
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "live.json")
    script = {"do": "js", "file": "/x/insopen.js"}
    ran = [{"step": 1, "js": {"clicks": 1}}, {"step": 2, "js": {"clicks": 0}}]
    live.write_text(json.dumps({"start": {"drawing": {"tab": "D"}}, "steps": ran}))
    assert run.insert_view_as_live([dict(script), dict(script)], live) == [{"do": "click", "on": {"tool": "Insert view"}}, script]
    live.write_text(json.dumps({"start": {"drawing": None}, "steps": ran}))
    assert run.insert_view_as_live([dict(script)], live) is None

# A value live's own script double-clicked is a double-click where it stood; one it didn't open, or with an `ours`, stays.
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "live.json")
    shown = {"focus": {"tag": "input"}}
    live.write_text(json.dumps({"steps": [
        {"step": 1, "js": {"hit": {"at": [44.492653, 12.37, ".label"]}}, "state": shown}, {"step": 2, "js": {"label": [1.5, -2]}, "state": shown},
        {"step": 3, "js": {"hit": None}, "state": {"focus": None}}, {"step": 4, "js": {"label": [1, 2]}, "state": shown}, {"step": 5, "js": {"label": [1, 2]}, "state": shown},
        {"step": 6, "js": {"hit": {"at": [-12, 5, "placed"]}}, "state": shown}]}))
    script = lambda name, **more: dict({"do": "js", "file": f"/a/{name}.js"}, **more)
    steps = [script("ofsdbl"), script("slotdbl"), script("slotdbl3"), script("slotdbl", ours={"do": "wait"}), script("skcons"), script("dimdbl20b")]
    opened = run.opened_values_as_live(steps, live)
    assert [s["ours"]["on"]["sketch_point"] for s in opened[:2] + opened[5:]] == [[44.4927, 12.37], [1.5, -2], [-12, 5]], opened
    assert opened[2:5] == steps[2:5] and run.opened_values_as_live([steps[4]], live) is None, opened

# A click that unfolds a drawing chooser's Part Studio (the next one is on a row in it) leaves an open one open; the last
# pick, a click on the same row again and other takes' rows stay plain clicks.
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "live.json")
    live.write_text(json.dumps({"start": {"drawing": {"tab": "D"}}, "steps": []}))
    row = lambda name: {"do": "click", "on": {"list_row": name}}
    studio, part = row("Part Studio 1"), row("Part 1")
    assert run.studio_unfolds_as_live([row("Part Studio 1"), {"do": "wait"}, row("Part 1")], live) == [{**studio, "unfold": True}, {"do": "wait"}, part]
    assert run.studio_unfolds_as_live([row("Part Studio 1"), row("Part Studio 1")], live) is None
    assert run.studio_unfolds_as_live([row("Part 1"), {"do": "click", "on": {"button": "ok"}}], live) is None
    live.write_text(json.dumps({"start": {"drawing": None}, "steps": []}))
    assert run.studio_unfolds_as_live([row("Part Studio 1"), row("Part 1")], live) is None

# live2's scripts for the Insert dialog: the field's click with its text selected, Tab and Generate; one that only read,
# or found no field, stays.
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "live.json")
    names = ["inslen", "insmark", "insgen", "instab", "insrd", "inslen"]
    script = lambda n: {"do": "js", "file": f"/x/{n}.js"}
    results = [{"p": [1, 2], "v": "20 mm"}, {"p": [1, 3], "v": ""}, [{"p": [4, 5], "dis": True}, [2, "{}"]], [[2, "{}"]], {"title": ""}, {"noinput": 1}]
    ran = [{"step": i, "js": r} for i, r in enumerate(results, 1)]
    live.write_text(json.dumps({"start": {"assembly": {"mates": []}}, "steps": ran}))
    field = lambda n: {"do": "click", "on": {"field": n}, "then": "mod+a"}
    acted = [field("len"), field("mark"), {"do": "click", "on": {"button": "Generate"}}, {"do": "key", "key": "Tab"}]
    assert run.insert_dialog_as_live([script(n) for n in names], live) == acted + [script("insrd"), script("inslen")]
    assert run.insert_dialog_as_live([script("insrd")], live) is None

# live2's scripts that click a row of the Sheets panel or of Replace's list are those clicks; one that found no row stays.
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "live.json")
    rows = [["Sheet1 (1)", 79, 118], ["Front", 113, 169], ["Section  A - A", 158, 247]]
    scripts = [{"do": "js", "file": f"/x/{n}.js"} for n in ("rowclk-Front", "rowctl-Front", "viewrow-Section", "viewrow-Back", "reppart1", "cfgflag", "clickauto", "cfgflag")]
    ran = [{"step": i, "js": {"rows": rows, "at": [1, 1]}} for i in (1, 2, 3)]
    ran += [{"step": 4, "js": {"rows": rows, "error": "rows named Back: 0"}}, {"step": 5, "js": {"before": [["Part Studio 1", 1, 1], ["Part 1", 1, 1]], "row": ["Part 1", 1, 1]}}]
    ran += [{"step": 6, "js": {"clicked": {"t": "Flag"}, "on": "page"}}, {"step": 7, "js": {"clicked": "Auto"}}, {"step": 8, "js": {"none": True}}]
    live.write_text(json.dumps({"steps": ran}))
    front = {"sheet_view": "Front"}
    clicks = [{"do": "click", "on": front}, {"do": "click", "on": front, "mods": "ctrl"}, {"do": "rclick", "on": {"sheet_view": "Section A - A"}}, scripts[3], {"do": "click", "on": {"list_row": "Part 1"}}]
    clicks += [{"do": "click", "on": {"checkbox": "Flag"}}, {"do": "click", "on": {"field": "Scale"}, "then": "mod+a"}, scripts[7]]
    assert run.panel_rows_as_live([dict(s) for s in scripts], live) == clicks

# The Pressure unit a take's Material dialog shows goes into the start's document (hm1227-cfg-mass4), unless named already.
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "take.json")
    live.write_text(json.dumps({"steps": [{"state": {"dialogs": [{"text": "Young's modulus (psi) / Tensile"}]}}]}))
    assert run.pressure_as_live({}, live) == "Pound per square inch" and run.pressure_as_live({"pressure": "Pascal"}, live) is None
    live.write_text(json.dumps({"steps": [{"state": {"dialogs": [{"text": "Young's modulus (Pa)"}]}}]}))
    assert run.pressure_as_live({}, live) is None and run.pressure_as_live({}, None) is None

# "Assembly 1" clicked in a start with an assembly: live's root row says whether it's the document's own empty one
# (hm1227-asm-chgcfg-large, which needs it in ours' start too) or the start's (cfg29-asm-change-configuration).
with tempfile.TemporaryDirectory() as d:
    live = Path(d, "take.json")
    steps = [{"do": "wait", "until": "ms", "ms": 1}, {"do": "click", "on": {"doc_tab": "Assembly 1"}}]
    opened = lambda *rows: live.write_text(json.dumps({"steps": [{"step": 1, "state": {}}, {"step": 2, "state": {"features": {"rows": [{"name": r} for r in rows]}}}]}))
    start = {"assembly": {"instances": []}, "features": []}
    opened("Assembly 1", "Origin", "Mate features (0)")
    assert run.start_as_live(start, steps, live) == dict(start, tabs=[{"name": "Assembly 1", "kind": "assembly"}])
    assert run.start_as_live(start, steps[:1], live) is None and run.start_as_live({"features": []}, steps, live) is None
    opened("start config-blocks asm Copy 1", "Origin", "Part 1 <1>")
    assert run.start_as_live(start, steps, live) is None

# A Part Studio's Variable table, never read by live's 11-08 recorder (no `configurations`): none on ours either; read by a
# newer one, or in a Variable Studio, it counts.
table = {"tables": [{"title": "Variable Studio 1", "rows": []}]}
tab = lambda kind: {"tabs": [{"name": "T", "kind": kind, "active": True}]}
b = run.old_reader_variables({"variables": None}, {"variables": dict(table), "document": tab("partstudio")})
assert b["variables"] is None, b
b = run.old_reader_variables({"variables": None, "configurations": None}, {"variables": dict(table), "document": tab("partstudio")})
assert b["variables"] == table, b
b = run.old_reader_variables({"variables": None}, {"variables": dict(table), "document": tab("variablestudio")})
assert b["variables"] == table, b

# An Assembly live read with its Part Studio readers (no `assembly` key): its empty Variable table is ours' none.
live_vars = {"tables": [], "configuration": None}
b = run.assembly_read_as_part_studio({"variables": live_vars}, {"assembly": {"instances": []}, "variables": None})
assert b["variables"] == live_vars, b
closed = {"tables": [], "configuration": None, "insert_into_all": None, "configuration_panel": False, "help": None}
b = run.assembly_read_as_part_studio({"assembly": {"instances": []}, "variables": closed}, {"assembly": {"instances": []}, "variables": None})
assert b["variables"] == closed, b
b = run.assembly_read_as_part_studio({"assembly": {"instances": []}, "variables": dict(closed, configuration_panel=True)}, {"assembly": {"instances": []}, "variables": None})
assert b["variables"] is None, b
b = run.assembly_read_as_part_studio({"assembly": {}, "variables": live_vars}, {"assembly": {"instances": []}, "variables": None})
assert b["variables"] is None, b

# Mates live's recorder missed (sc17-edge-preselect-insert-ok s10): ours' are live's list rows, name by name; one more or
# another name stays a difference.
def with_mates(rows, mates):
    return {"features": {"rows": [{"name": r} for r in rows]}, "assembly": {"mates": mates}}
seen = ["Items (1)", "Mate features (1)", "Fastened 1"]
for rows, names, left in [(seen, ["Fastened 1"], 0), (seen, ["Revolute 1"], 1), (seen, ["Fastened 1", "Fastened 2"], 2), (["Mate features (0)"], ["Fastened 1"], 1)]:
    b = run.mates_read_from_the_tree(with_mates(rows, []), with_mates(rows, [{"name": n} for n in names]))
    assert len(b["assembly"]["mates"]) == left, (rows, names, b)

# A readout within one in its last shown digit reads as live's, "mm2" being ours' "mm²" (text23-delete s22).
a = {"measure": {"readout": [{"name": "Area", "value": "46.430", "units": "mm2"}]}}
b = {"measure": {"readout": [{"name": "Area", "value": "46.429", "units": "mm²"}]}}
run.shown_digit_readouts(a, b)
assert b["measure"]["readout"][0] == a["measure"]["readout"][0], b
b = {"measure": {"readout": [{"name": "Area", "value": "232.695", "units": "mm²"}]}}
run.shown_digit_readouts(a, b)
assert b["measure"]["readout"][0]["value"] == "232.695", b

# A native select's list in an open panel isn't in live's reading (cell217-font-list s10): from its click on.
cell = {"kind": "cell-format", "title": "Cell", "fields": [{"label": "Font", "kind": "select", "value": "Noto Sans"}]}
a, b = {"dialog": dict(cell), "list": None}, {"dialog": dict(cell), "list": {"kind": "dropdown", "rows": ["Noto Sans"]}}
run.select_unread(a, b, {"do": "wait"}, "Font")
assert b["list"] is None, b
a, b = {"dialog": dict(cell), "list": None}, {"dialog": dict(cell), "list": {"kind": "dropdown", "rows": ["Noto Sans"]}}
run.select_unread(a, b, {"do": "wait"}, "Text height")
assert b["list"] is not None, b

# sp209-split-twice: from a Split's ✓ on, selection owners aren't compared (live core/split-names-1206).
split_steps = [{"step": 1, "do": {"do": "click", "on": {"tool": "Split"}}, "state": {"dialog": {"title": "Split 1"}}},
               {"step": 2, "do": {"do": "click", "on": {"button": "ok"}}, "state": {"dialog": None}},
               {"step": 3, "do": {"do": "click", "on": {"face": [1, 2, 3]}}, "state": {}}]
assert run.steps_after_split({"start": {}}, split_steps) == {"step 2", "step 3"}
sa, sb = {"selection": {"count": 1, "items": [{"kind": "BODY", "owner": "Part 2"}]}}, {"selection": {"count": 1, "items": [{"kind": "BODY", "owner": "Part 1"}]}}
run.unowned_selection(sa, sb)
assert sa == sb and sa["selection"]["items"][0] == {"kind": "BODY", "owner": None}

# A drawing tab's Change to version… on a drawing with views: dropped from ours only in takes before live showed it there.
_a = {"list": {"rows": ["Copy to clipboard", "Select as document thumbnail"], "highlighted": None}}
_b = {"list": {"rows": ["Copy to clipboard", "Change to version…", "Select as document thumbnail"], "highlighted": 2}}
assert run.old_drawing_menu_without_change_to_version(_a, _b, "2026-11-27T10:18")["list"] == {"rows": _a["list"]["rows"], "highlighted": 1}
assert run.old_drawing_menu_without_change_to_version(_a, _b, "2026-12-07T04:35") is _b

# A tab live's lane document already had gets " (2)", and so does Export…'s file name taken from it (dr441-export-dxf).
_st = lambda tab: {"drawing": {"tab": tab}, "dialog": {"fields": [{"label": "File name", "kind": "input", "value": tab}]}}
_l = {"steps": [{"step": 1, "do": {"do": "wait"}, "state": _st("Part 1 Drawing 1 (2)")}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": _st("Part 1 Drawing 1")}]})[2] is None
assert run.compare(_l, {"steps": [{"step": 1, "state": _st("Part 1 Drawing 2")}]})[2] is not None

# Assembly instances match by name, whatever order live's recorder lists them in (asm-import-step-fastened-top-to-
# spline-face-ok: Part 2, 3, 1 at the start, then Blend block, 3, 2, 1); two of one name keep their order between them.
_i = lambda name, x: {"name": name, "fixed": False, "transform": [1, 0, 0, x, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]}
_l = {"steps": [{"step": 1, "do": {"do": "wait"}, "state": {"assembly": {"instances": [_i("Blend block <1>", 50.0), _i("Part 3 <1>", 0), _i("Part 1 <1>", 0), _i("Part 1 <2>", 10.0), _i("Part 1 <2>", 20.0)]}}}]}
_o = lambda blend, dup: {"steps": [{"step": 1, "state": {"assembly": {"instances": [_i("Part 1 <1>", 0), _i("Part 1 <2>", dup[0]), _i("Part 3 <1>", 0), _i("Part 1 <2>", dup[1]), _i("Blend block <1>", blend)]}}}]}
assert run.compare(_l, _o(50.0, (10.0, 20.0)))[2] is None, run.compare(_l, _o(50.0, (10.0, 20.0)))[2]
assert run.compare(_l, _o(60.0, (10.0, 20.0)))[2] is not None
assert run.compare(_l, _o(50.0, (20.0, 10.0)))[2] is not None

# A part's place: 0.01 mm and 0.01 degrees at rest; what the pointer placed 0.5 mm and 0.002, until both sides agree at
# rest again. A drop through another zoom counts the view once, not the part.
def _placed(xs, dos, aim=(0, 0, 0), width=100.0, turn=0.0):
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    cam = {"direction": [0, 0, -1], "up": [0, 1, 0], "target_mm": list(aim), "width_mm": width, "mmPerPixel": width / 1000}
    return {"steps": [{"step": n + 1, "do": do, "state": {"camera": dict(cam), "assembly": {"instances": [{"name": "Part 1 <1>", "transform": [c, -s, 0, x, s, c, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]}]}}} for n, (x, do) in enumerate(zip(xs, dos))]}


_ok, _drag, _drop = {"do": "click", "on": {"button": "ok"}}, {"do": "drag"}, {"do": "click", "on": {"empty": True}}
for _dos, _live, _ours, _kw, _want in (
    ([_ok, _ok], [0, 10], [0, 10.009], {}, None),
    ([_ok, _ok], [0, 10], [0, 10.02], {}, "step 2"),
    ([_ok, _ok], [0, 10], [0, 10], {"turn": 0.009}, None),
    ([_ok, _ok], [0, 10], [0, 10], {"turn": 0.02}, "step 1"),
    ([_ok, _drag], [0, 10], [0, 10.4], {}, None),
    ([_ok, _drag], [0, 10], [0, 10.6], {}, "step 2"),
    ([_ok, _drag, _ok], [0, 10, 10], [0, 10.4, 10.4], {}, None),
    ([_ok, _drag, _ok, _ok], [0, 10, 5, 7], [0, 10.4, 5, 7.4], {}, "step 4"),
    ([_ok, _drag], [0, 0], [0, 0.4], {}, "step 2"),
    ([_ok, _drop], [0, 10], [0, 30], {"aim": (0, 0, 50)}, "step 2"),
):
    a, b = _placed(_live, _dos), _placed(_ours, _dos, **_kw)
    _d = run.compare(a, b)[2]
    assert (_d and _d[0]) == _want, (_live, _ours, _kw, _d)
for _kw in ({"aim": (5, 0, 0)}, {"width": 140.0}):
    _d = run.compare(_placed([0, 10], [_ok, _drop]), _placed([0, 30], [_ok, _drop], **_kw))[2]
    assert _d and _d[0] == "step 2" and _d[1].startswith(".assembly.view"), (_kw, _d)
_d = run.compare(_placed([0, 10], [_ok, _ok]), _placed([0, 30], [_ok, _ok], width=140.0))[2]
assert _d and "transform" in _d[1], _d

# Places a take's own script listed count as the recorder's.
for _x, _want in ((10.0, None), (10.02, "step 2")):
    a, b = _placed([0, 10], [_ok, _ok]), _placed([0, _x], [_ok, _ok])
    for s in a["steps"]:
        del s["state"]["assembly"]
    a["steps"][1]["js"] = {"pos": [["Part 1 <1>", [10.0, 0, 0], [1, 1, 1]]]}
    _d = run.compare(a, b)[2]
    assert (_d and _d[0]) == _want, (_x, _d)

# A drawing's views while a drag is held: live's stay where they were until the release, which is compared.
_v = lambda n, do, x: {"step": n, "do": do, "state": {"drawing": {"views": [{"name": "Front", "position": [x, 81]}]}}}
_l = {"steps": [_v(1, {"do": "shot"}, 81), _v(2, {"do": "drag", "hold": True}, 81), _v(3, {"do": "shot"}, 81), _v(4, {"do": "release"}, 96)]}
_o = lambda end: {"steps": [_v(1, None, 81), _v(2, None, 96), _v(3, None, 96), _v(4, None, end)]}
assert run.compare(_l, _o(96))[2] is None, run.compare(_l, _o(96))[2]
assert run.compare(_l, _o(81))[2] is not None

# A quick hover live's recorder read nothing at (its state null) isn't compared (ev1214-sketch-hover-state-matrix s86).
_l = {"steps": [{"step": 1, "do": {"do": "hover", "on": {"px": [1029, 582]}, "quick": True}, "state": None}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": {"dialog": {"title": "Sketch 1"}}}]})[2] is None
# Live's start import toast in a take that imports nothing isn't compared (hd579-extrude-field s12); after a pick it is.
_l = {"recorded": "2026-12-09T22:07:00Z", "steps": [{"step": 1, "do": {"do": "wait", "until": "dialog"}, "state": {"message": "uip-hole-block.step has been imported. Open document × Close"}}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": {"message": None}}]})[2] is None
_l["steps"].insert(0, {"step": 0, "do": {"do": "pick_files", "files": ["a.step"]}, "state": {"message": None}})
assert run.compare(_l, {"steps": [{"step": 0, "state": {"message": None}}, {"step": 1, "state": {"message": None}}]})[2] is not None

# Two notices under each other each end in their close button's text (hm1225-levelpull s81).
_l = {"steps": [{"step": 1, "do": {"do": "click", "on": {"tool": "Sketch"}}, "state": {"message": "Select a sketch plane × Close / Sketch 1 has been canceled. Restore × Close"}}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": {"message": "Select a sketch plane / Sketch 1 has been canceled. Restore"}}]})[2] is None
assert run.compare(_l, {"steps": [{"step": 1, "state": {"message": "Sketch 1 has been canceled. Restore"}}]})[2] is not None

# A notice live had dropped by its timeout isn't compared at a checkbox step without a read time either (hm1225-spllevel s143).
_box = {"step": 2, "do": {"do": "click", "on": {"checkbox": "Show constraints", "set": False}}, "state": {"message": None}}
_l = lambda te: {"steps": [{"step": 1, "do": {"do": "click", "on": {"button": "cancel"}}, "t": 1000, "state": {"message": "Gone"}}, dict(_box, ti=te - 90, te=te)]}
_o = {"steps": [{"step": 1, "state": {"message": "Gone"}}, {"step": 2, "state": {"message": "Gone"}}]}
assert run.compare(_l(22000), _o)[2] is None and run.compare(_l(1500), _o)[2] is not None

# A picked edge's midpoint that live's reader names EDGE while its readout says Point is ours' POINT of that edge.
_pick = lambda kind, name, **of: {"selection": {"count": 1, "items": [{"kind": kind, "owner": "Part 3", **of}]}, "measure": {"readout": [{"name": name, "value": "1.000", "units": "mm"}]}}
_pair = lambda live, ours: run.compare({"steps": [{"step": 1, "do": {"do": "shot"}, "state": live}]}, {"steps": [{"step": 1, "state": ours}]})[2]
assert _pair(_pick("EDGE", "Point"), _pick("POINT", "Point", of="EDGE")) is None
assert _pair(_pick("EDGE", "Length"), _pick("POINT", "Point", of="EDGE")) is not None
assert _pair(_pick("EDGE", "Point"), _pick("EDGE", "Length")) is not None
# An edge picked in a sketch with no tool has no kind in live: its part is the `name`, its Length tells which edge.
_bare = _pick(None, "Length")
_bare["selection"]["items"][0].update(owner="Extrude 1", name="Part 3")
assert _pair(json.loads(json.dumps(_bare)), _pick("EDGE", "Length")) is None
assert _pair(json.loads(json.dumps(_bare)), _pick("EDGE", "Radius")) is not None

# A click on a default plane that live lost isn't compared until its next click picks the plane (hm1225-levelpull s83).
_ask = {"dialog": {"title": "Sketch 1", "titleState": "error", "fields": [{"label": "Sketch plane", "kind": "query", "items": [], "state": "error"}]}}
_got = {"dialog": {"title": "Sketch 1", "titleState": "ok", "fields": [{"label": "Sketch plane", "kind": "query", "items": ["Top plane"], "state": "ok"}]}}
_l = {"steps": [{"step": 1, "do": {"do": "click", "on": {"plane": "Top"}}, "state": _ask}, {"step": 2, "do": {"do": "click", "on": {"sketch_point": [0, 0]}}, "state": _got}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": _got}, {"step": 2, "state": _got}]})[2] is None
assert run.compare(_l, {"steps": [{"step": 1, "state": _got}, {"step": 2, "state": _ask}]})[2] is not None

# A checkbox step live's runner made no mouse call for doesn't compare the tooltip (df144-presel s13); a clicked one does.
_cb = {"do": "click", "on": {"checkbox": "Delete fillet faces", "set": True}}
_l = {"steps": [{"step": 1, "do": _cb, "via": "already ticked: no click", "state": {"tooltip": "Delete fillet faces"}}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": {"tooltip": None}}]})[2] is None
_l["steps"][0].pop("via")
assert run.compare(_l, {"steps": [{"step": 1, "state": {"tooltip": None}}]})[2] is not None

# A folder's Collapse hovered: live's menu stays (no submenu), ours' shows the submenu: accepted; another menu's isn't.
_fm = {"kind": "context-menu", "rows": ["Rename", "Collapse", "Delete", "Unpack folder"], "highlighted": None, "disabled": []}
_sub = {"kind": "context-menu", "rows": ["Collapse selected", "Collapse all"], "highlighted": None, "disabled": []}
_l = {"steps": [{"step": 1, "do": {"do": "hover", "on": {"menu": "Collapse"}, "ms": 600}, "state": {"list": _fm}}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": {"list": _sub}}]})[2] is None
_l["steps"][0]["state"]["list"] = {**_fm, "rows": ["Suppress", "Collapse", "Delete"]}
assert run.compare(_l, {"steps": [{"step": 1, "state": {"list": _sub}}]})[2] is not None

# A rolled-back Variable feature: live's reader gives its name's template (live2 hm1218-vars-e s81), ours its name.
_sel = lambda owner, kind="FEATURE": {"selection": {"count": 1, "items": [{"kind": kind, "owner": owner}]}}
_l = {"steps": [{"step": 1, "state": _sel("###name = #value")}]}
assert run.compare(_l, {"steps": [{"step": 1, "state": _sel("Variable 1")}]})[2] is None
assert run.compare(_l, {"steps": [{"step": 1, "state": _sel("Variable 1", "FACE")}]})[2] is not None
assert run.compare({"steps": [{"step": 1, "state": _sel("Sketch 1")}]}, {"steps": [{"step": 1, "state": _sel("Variable 1")}]})[2] is not None

# The Material dialog's Variable tab, new in live on 12-12: allowed against an older take, asked of a newer one.
def material(*labels):
    return {"dialog": {"kind": "material", "title": "Material", "tabs": [{"label": l, "selected": l == "Library"} for l in labels], "fields": [{"label": "Search", "value": ""}]}}
_one = lambda state: {"steps": [{"step": 1, "do": {"do": "wait"}, "state": state}]}
two, three = _one(material("Library", "Custom")), _one(material("Library", "Custom", "Variable"))
assert run.compare(two, three)[2] is None, run.compare(two, three)[2]
assert run.compare(three, two)[2] is not None
# The Revision table and its pick: read by live's recorder only from 11-27 on.
row = {"kind": "table", "text": "Revision Revision description Date approved Approver A* - -", "position": None}
placed = _one({"drawing": {"annotations": [row], "selection": [{"kind": "TABLE", "owner": "Revision table"}]}})
none = _one({"drawing": {"annotations": [], "selection": []}})
assert run.compare(placed, none)[2] is None, run.compare(placed, none)[2]
# A weld symbol: read by live's recorder only from 12-27 on.
weld = _one({"drawing": {"annotations": [{"kind": "weldsymbol", "text": None, "position": None}]}})
bare = _one({"drawing": {"annotations": []}})
assert run.compare(dict(bare, recorded="2026-11-07"), weld)[2] is None
assert run.compare(dict(bare, recorded="2026-12-28"), weld)[2] is not None
assert run.compare(dict(weld, recorded="2026-12-28"), bare)[2] is not None
# A variable renamed beside an unchanged Extrude: ours keeps the new name where live shows and stores the dead one, a known
# difference at those steps of those takes only, and only while ours is sound.
def renamed(step, text, state="ok"):
    return {"scenario": "hm1231-var-renopened--t2", "steps": [{"step": step, "do": {"do": "wait"}, "state": {
        "dialog": {"kind": "feature", "title": "Extrude 1", "fields": [{"label": "Depth", "kind": "quantity", "text": text, "state": state}]},
        "features": {"rows": [{"name": "Extrude 1", "state": state}]}}}]}
assert run.compare(renamed(81, "#a", "error"), renamed(81, "#b"))[2] is None
assert run.compare(renamed(81, "#a", "error"), renamed(81, "#b", "error"))[2] is not None
assert run.compare(renamed(81, "#a"), renamed(81, "#a", "error"))[2] is not None
assert run.compare(renamed(97, "#a"), renamed(97, "#b"))[2] is not None
assert run.compare(dict(renamed(81, "#a"), scenario="hm1231-var-renopened5"), renamed(81, "#b"))[2] is not None
# Section view's Exclude | Include tabs became a select on the Standard tab in live on 12-12: an older take reads as now.
planes = {"label": "Section planes", "kind": "query", "items": [], "state": "ok"}
old = {"dialog": {"title": "Section view", "tabs": [{"label": "Exclude", "selected": False}, {"label": "Include", "selected": True}], "fields": [dict(planes)]}}
run.normalize_live(old)
assert [t["label"] for t in old["dialog"]["tabs"]] == ["Standard", "Intersection"], old
assert old["dialog"]["fields"] == [planes, {"label": None, "kind": "enum", "text": "Include", "state": "ok"}], old
# A selected view with its light frame: a take of before 12-22 says EDGE for it, a corrected one VIEW; one whose view has
# the dark frame can't read as an edge.
_view = lambda kind, **more: _one({"drawing": {"selection": [{"kind": kind, "owner": "Section", **more}]}})
for theirs in ("EDGE", "VIEW"):
    assert run.compare(_view(theirs), _view("VIEW", light=True))[2] is None, theirs
assert run.compare(_view("EDGE"), _view("VIEW"))[2] is not None
# A placed hole table live's reader has no name for; a BOM table it names must be there.
_table = lambda *names: _one({"drawing": {"selection": [{"kind": "TABLE", "owner": n} for n in names]}})
assert run.compare(_table(), _table("Hole table"))[2] is None
assert run.compare(_table(), _table("BOM table"))[2] is not None
assert run.compare(_table("Hole table"), _table())[2] is not None
# A view whose third decimal rounds the other way is the same view; one further off isn't.
_cam = lambda y: _one({"camera": {"direction": [0.896181, y, -0.334682], "up": [-0.053687, 0.819966, 0.569889], "orthographic": True}})
assert run.compare(_cam(0.291286), _cam(0.291871))[2] is None
assert run.compare(_cam(0.291286), _cam(0.293871))[2] is not None
# The Reference manager read as tabs alone, its texts and checkboxes under `panels`: a version, a tick or a name that
# differs still does.
_tabs = [{"label": "Update to latest", "selected": False}, {"label": "Selective update", "selected": True}]
_refs = {"dialog": {"title": None, "kind": "feature", "tabs": _tabs, "fields": [], "error": None, "ok": None, "titleState": "ok"},
         "panels": [{"id": "external-reference-update-dialog", "title": "Reference manager", "inputs": [{"placeholder": None, "value": False}],
                     "text": "Reference manager / Update to latest / Selective update / Newer versions available for 0 documents / 10 Series / V2 / \u21e8 / V2 / Update selected"}]}
_ours = lambda name="10 Series", text="V2 \u21e8 V2", on=False: _one({"dialog": {"title": "Reference manager", "kind": "feature", "tabs": _tabs, "error": None, "ok": "disabled", "fields": [
    {"label": "Newer versions available for 0 documents", "kind": "text", "text": ""}, {"label": name, "kind": "boolean", "checked": on, "text": text}]}})
_live = lambda: _one(json.loads(json.dumps(_refs)))
assert run.compare(_live(), _ours())[2] is None, run.compare(_live(), _ours())
# A version's name of two words stays one text.
_named = json.loads(json.dumps(_refs).replace("\\u21e8 / V2", "\\u21e8 / new version"))
assert run.compare(_one(_named), _ours(text="V2 \u21e8 new version"))[2] is None, run.compare(_one(_named), _ours(text="V2 \u21e8 new version"))
for other in (_ours(text="V1 \u21e8 V1"), _ours(on=True), _ours(name="15 Series")):
    assert run.compare(_live(), other)[2] is not None
# A tab dragged to another's left edge drops where live's recorder released it: on its middle from `dragPx` on.
# A view held in a drag reads EDGE in live until its release (hm1224-drw-sectiondrag s94-97, -sectline2 s30-33).
for _from in ({"view": "Front"}, {"view_point": {"view": "Front", "at": [12, 7, 10]}}, {"view_edge": {"view": "Front", "at": [20, 0, 10]}}):
    _held = [{"do": "hover"}, {"do": "drag", "from": _from, "hold": True}, {"do": "wait"}, {"do": "shot"}, {"do": "release"}, {"do": "shot"}]
    _late = run.frame_late_steps([{"step": i, "do": d} for i, d in enumerate(_held)])
    assert _late == {"step 1": "*", "step 2": "*", "step 3": "*"}, _late
_ours = {"drawing": {"selection": [{"kind": "VIEW", "owner": "Front"}]}}
run.view_frame_late({"drawing": {"selection": [{"kind": "EDGE", "owner": "Front"}]}}, _ours, "Front")
assert _ours["drawing"]["selection"] == [{"kind": "EDGE", "owner": "Front"}], _ours
# All of them where several are held (hm1224-drw-viewdrag s59), and none of the others where one was only clicked.
_two = lambda kind: {"drawing": {"selection": [{"kind": kind, "owner": "Front"}, {"kind": kind, "owner": "Isometric"}]}}
for _which, _same in (("*", True), ("Front", False)):
    _ours = _two("VIEW")
    run.view_frame_late(_two("EDGE"), _ours, _which)
    assert (_ours == _two("EDGE")) == _same, _ours
assert not run.frame_late_steps([{"step": 0, "do": {"do": "drag", "from": {"view": "Front"}}}])

_drag = [{"do": "drag", "from": {"doc_tab": "B"}, "to": {"doc_tab": "A", "edge": "left"}}]
with tempfile.TemporaryDirectory() as d:
    take = Path(d, "take.json")
    take.write_text(json.dumps({"steps": [{"dragPx": [[583, 975], [179, 975]]}]}))
    assert run.steps_as_live(_drag, take) == [{**_drag[0], "to": {"doc_tab": "A"}}]
    take.write_text(json.dumps({"steps": [{"at": [[785, 976], [85, 976]]}]}))
    assert run.steps_as_live(_drag, take) is None
# A tool's hover rests as long as live's only where live read its description; the title alone was read before it unfolded.
_hover = [{"do": "hover", "on": {"tool": "Midpoint"}, "ms": 350}]
with tempfile.TemporaryDirectory() as d:
    take = Path(d, "take.json")
    for tip, ms in (("Midpoint (shift+m)", None), ("Midpoint (shift+m) Constrain a sketch point to the midpoint of a line or arc.", 2700)):
        take.write_text(json.dumps({"steps": [{"step": 1, "tmove": 0, "mt": [0, 600], "t": 2700, "state": {"tooltip": tip}}]}))
        _rests = run.hover_rests_as_live([dict(s) for s in _hover], take)
        assert (_rests and _rests[0]["ms"]) == ms, (tip, _rests)
# Every rewrite takes a scenario and its take's file as `run_one` hands them over.
_dir = Path(run.__file__).resolve().parents[2] / "tests" / "ui-parity"
_dropped = 0
for take in sorted((_dir / "live").glob("tab*.json")):
    if (_dir / take.name).exists():
        _dropped += run.steps_as_live(json.loads((_dir / take.name).read_text()).get("steps") or [], take) is not None
assert _dropped, "no tab drag of the recorded takes is rewritten"

# The same constraint twice on the same entities counts once; one on other entities, or of another kind, still counts.
twice = {"sketch": {"constraints": ["COINCIDENT", "COINCIDENT", "COINCIDENT"], "constraintRefs": [["COINCIDENT", ["A", "B"]], ["COINCIDENT", ["A", "B"]], ["COINCIDENT", ["A", "C"]]]}}
run.normalize_live(twice)
assert twice["sketch"] == {"constraints": ["COINCIDENT", "COINCIDENT"]}, twice
assert run.first_difference(twice, {"sketch": {"constraints": ["COINCIDENT"]}}) is not None

# A mate being animated is read at another moment in each app; its unit, and whether it plays at all, still count.
def _anim(text, x):
    return {"dialog": {"title": "Animate mate", "fields": [{"label": "Current value", "text": text}]},
            "assembly": {"instances": [{"name": "A", "fixed": True, "transform": [0]}, {"name": "B", "fixed": False, "transform": [x]}]}}


for _live, _ours, _same in (("334.8 deg", "93.6 deg", True), ("334.8 deg", "93.6 mm", False), ("334.8 deg", " ", False), (" ", " ", False)):
    a, b = _anim(_live, 1), _anim(_ours, 2)
    run.same_animation_moment(a, b)
    assert (a == b) == _same, (_live, _ours, b)

# A part picked in Insert, not placed: left out of ours' places only while live's own rows name it and the dialog is open.
def _insert(names, rows, title="Insert parts and assemblies"):
    return {"dialog": {"title": title}, "features": {"rows": [{"name": n} for n in rows]}, "assembly": {"instances": [{"name": n} for n in names]}}


for _rows, _title, _same in ((["A", "B"], "Insert parts and assemblies", True), (["A"], "Insert parts and assemblies", False), (["A", "B"], "Mate", False)):
    a, b = _insert(["A"], _rows, _title), _insert(["A", "B"], ["A", "B"], _title)
    run.insert_pending_unsaved(a, b)
    assert (a["assembly"] == b["assembly"]) == _same, (_rows, _title, b)

# A Part Studio's tab beside an open assembly: live's page lists no instances there, ours the assembly's. On the assembly's
# tab, or where live did read some, they are compared.
def _beside(kind, *names):
    return {"document": {"tabs": [{"name": "A", "kind": "drawing"}, {"name": "B", "kind": kind, "active": True}]}, "assembly": {"instances": [{"name": n} for n in names], "mates": []}}


for _a, _b, _same in (
    (_beside("partstudio"), _beside("partstudio", "Part 1 <1>"), True),
    (_beside("assembly"), _beside("assembly", "Part 1 <1>"), False),
    (_beside("partstudio", "Part 2 <1>"), _beside("partstudio", "Part 1 <1>"), False),
    (_beside("partstudio"), _beside("assembly", "Part 1 <1>"), False),
):
    run.page_without_assembly(_a, _b)
    assert (_a["assembly"] == _b["assembly"]) == _same, (_a, _b)

# A turn live's own takes disagree about: ours is turned to live's angle; another height, tilt or axis still differs.
def _turned(deg, height=30.0, tilt=0.0, centre=(20.0, 20.0)):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    ct, st = math.cos(math.radians(tilt)), math.sin(math.radians(tilt))
    x, y = centre[0] - 70 * c, centre[1] - 70 * s
    return {"steps": [{"step": 35, "state": {"assembly": {"instances": [{"name": "Part 2 <1>", "transform": [c, s * ct, -s * st, x, s, -c * ct, c * st, y, 0.0, -st, -ct, height, 0.0, 0.0, 0.0, 1.0]}]}}}]}


_free = [{"steps": [[35, 36]], "instance": "Part 2 <1>", "axis": [[20, 20, 0], [0, 0, 1]]}]
for _ours, _turns, _same in ((_turned(0), _free, True), (_turned(-170), _free, True), (_turned(0), [], False), (_turned(0, height=29), _free, False), (_turned(0, tilt=3), _free, False), (_turned(0, centre=(21, 20)), _free, False)):
    a = _turned(-20.14)
    run.turned_as_live(a, _ours, _turns)
    run.places_as_live([(None, a["steps"][0]["state"], _ours["steps"][0]["state"], None, None, None)])
    assert (a == _ours) == _same, (_ours, _same)

# The triad stands where the pointer picked: its menu's turn has the pointer's limits, any other menu's the resting ones.
def _placed(x):
    return {"assembly": {"instances": [{"name": "Part 2 <1>", "transform": [0, 0, 1, x, 0, 1, 0, 0, -1, 0, 0, 79.9, 0, 0, 0, 1]}]}}


for _on, _x, _same in (({"triad": "ring-z"}, 59.927, True), ({"triad": "ring-z"}, 59.4, False), ({"tree": "Part 2 <1>"}, 59.927, False)):
    a, b = _placed(60.004), _placed(_x)
    _start = lambda: _placed(0.0)
    run.places_as_live([(2, _start(), _start(), None, None, {"do": "rclick", "on": _on}), (3, a, b, None, None, {"do": "click", "on": {"menu": "Rotate 90 deg"}})])
    assert (a == b) == _same, (_on, _x, b)

# A tool's description is worded by us: its title and shortcut are compared, the words after them aren't.
words = next(x for x in run.TOOL_DESCRIPTIONS if x.startswith("Pull a sketch"))
a = {"tooltip": "Extrude (shift+e) Live's own words.", "focus": {"text": "Extrude (shift+e) Live's own words."}}
b = {"tooltip": f"Extrude (shift+e) {words}", "focus": {"text": f"Extrude (shift+e) {words}"}}
run.without_tool_descriptions(a, b)
assert a == b == {"tooltip": "Extrude (shift+e)", "focus": {"text": "Extrude (shift+e)"}}, (a, b)
a, b = {"tooltip": "Extrude (shift+e) Live's own words."}, {"tooltip": f"Revolve (shift+w) {words}"}
run.without_tool_descriptions(a, b)
assert a["tooltip"] != b["tooltip"]

# An explanation we word ourselves: live's text reads as ours, whole, inside a longer text and cut by the recorder.
old, new = next(x for x in run.OWN_WORDS if x[0].startswith("Models built in"))
assert run.noshape_names([old, f"Note {old} End", old[:40], old[:20]]) == [new, f"Note {new} End", new[:40], old[:20]]

# A copied assembly with its own configuration reads as the start's own, in every text; another start's name stays.
copied = {"drawing": {"tab": "start three cfg Copy 2 Drawing 1"}, "panels": [{"text": "live2 doc / Main / start three cfg Copy 1 / Kind"}], "message": "start block Copy 1"}
run.normalize_live(copied)
assert copied["drawing"]["tab"] == "start three cfg Drawing 1", copied
assert copied["panels"][0]["text"] == "live2 doc / Main / start three cfg / Kind", copied
assert copied["message"] == "start block Copy 1", copied
