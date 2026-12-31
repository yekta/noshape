"""A take's graphics area sets the app's layout: `python3 -I tools/ui-parity/test_take_layout.py` (no output when it holds)."""
import importlib.util
import json
import tempfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("run", Path(__file__).with_name("run.py"))
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)


def take(*states):
    f = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
    json.dump({"start": {"camera": None}, "steps": [{"state": s} for s in states]}, f)
    f.close()
    return f.name


def camera(width_px):
    return {"camera": {"width_mm": width_px * 0.25, "mmPerPixel": 0.25}}


cases = [
    # Live's lane with a 587 px list (qa START-VIEW-SCALE, fields-bo128-pin-sub-offset-61): the app's list as wide.
    (take(camera(1292)), {"NOSHAPE_UI_LEFT_PANEL_W": "587"}),
    (take(camera(1673)), {}),
    # A wider area of the other parity: one pixel narrower.
    (take(camera(1674)), {"NOSHAPE_UI_WINDOW_WIDTH": "1918"}),
    # A drawing's camera (a view's preview) is not the graphics area.
    (take(dict(camera(955), drawing={"sheet": "Sheet1"})), {}),
    (take(dict(camera(955), drawing={"sheet": "Sheet1"}), camera(1292)), {"NOSHAPE_UI_LEFT_PANEL_W": "587"}),
    (take({"camera": None}), {}),
]
for path, want in cases:
    got = run.take_layout(run.recorded_canvas_width(path))
    if got != want:
        print(f"{json.loads(Path(path).read_text())['steps']}: {got}, want {want}")
    Path(path).unlink()
# A 1440 x 900 window (its page 813 px high): the window as narrow, the usual list (hm1220-zreach-w1440-preach-36).
if (got := run.take_layout(1194, 813)) != {"NOSHAPE_UI_WINDOW_WIDTH": "1440"}:
    print(f"a 1440 px window: {got}")
if (got := run.take_layout(1292, 992)) != {"NOSHAPE_UI_LEFT_PANEL_W": "587"}:
    print(f"a 587 px list: {got}")
# No camera in a take: its first click on the sketch's Origin is the area's middle (sketch-split-at-crossing: 190 px right of the
# app's, where each approach started, and a new line came out Vertical, not Perpendicular to the one it crossed).
for x, start, want in ((1273, "empty", 1292), (1082, "empty", None), (1273, "a document", None)):
    live = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
    json.dump({"live": {"start": start}, "steps": [{"do": {"do": "key", "key": "l"}}, {"do": {"do": "click", "on": {"sketch_point": [0, 0]}}, "at": [x, 562]}]}, live)
    live.close()
    if (got := run.recorded_canvas_width(live.name)) != want:
        print(f"the Origin at {x} px, {start}: {got}, want {want}")
    Path(live.name).unlink()
# Such a take had another zoom: the moves after a sketch point's click go on from our own pixel of it, the others from live's.
points = [{"step": 1, "do": {"do": "click", "on": {"sketch_point": [0, 0]}}, "at": [1273, 562]}, {"step": 2, "do": {"do": "click", "on": {"sketch_point": [40, 0]}}, "at": [1403, 600]},
          {"step": 3, "do": {"do": "key", "key": "l"}, "pointer": {"at": [1403, 599]}}, {"step": 4, "do": {"do": "click", "on": {"tool": "Line"}}, "at": [536, 58]}, {"step": 5, "do": {"do": "key", "key": "l"}}]
lives = [[1403, 600], [1403, 599], [536, 58]]
for x, camera, want in ((1273, None, [None, None, None, None, [536, 58]]), (1082, None, [None, [1082, 562], *lives]), (1273, {"mmPerPixel": 0.25}, [None, [1273, 562], *lives])):
    points[0].update(at=[x, 562], state={"camera": camera})
    live = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
    json.dump({"live": {"start": "empty"}, "steps": points}, live)
    live.close()
    if (got := run.live_pointer_from(live.name)) != want:
        print(f"the moves' starts with the Origin at {x} px, camera {camera}: {got}, want {want}")
    Path(live.name).unlink()
# The move triad: a press goes to live's pixel, a right-click stays on ours' own handle (asm-triad-axis-menu: live's pointer
# lay between two pixels, over the menu's last row).
triad = [{"do": d, "on": {"triad": "x"}} for d in ("click", "rclick")]
live = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
json.dump({"steps": [{"do": s, "at": [1457, 716], "state": {"assembly": {"instances": []}}} for s in triad]}, live)
live.close()
if (got := run.triad_as_live(triad, live.name)) != [{"do": "click", "on": {"px": [1457, 716]}}, triad[1]]:
    print(f"the triad's presses: {got}")
Path(live.name).unlink()
# A pixel hovered while a part is held: as many whole pixels from ours' own press as live's went from live's (hm1226-cylhold).
held = [
    {"do": "drag", "from": {"face": [80, 10, 0], "instance": "Part 2 <1>"}, "to": {"rel_px": [5, 0]}, "hold": True},
    {"do": "hover", "on": {"px": [958.76, 212.92]}, "ms": 100},
    {"do": "release"},
    {"do": "hover", "on": {"px": [958.76, 212.92]}, "ms": 100},
]
live = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
json.dump({"steps": [{"do": held[0], "dragPx": [[948.7615, 212.9161, "canvas"], [953.7615, 212.9161]]}] + [{"do": s} for s in held[1:]]}, live)
live.close()
if (got := run.held_pixels_as_live(held, live.name)) != [held[0], {"do": "move", "ms": 100, "rel_px": [10, 0]}, *held[2:]]:
    print(f"a held hover: {got}")
Path(live.name).unlink()
# Live's graphics area in the app's window: as wide as in the take, at the page's right edge (hs442-presel-line-dim-toolbar);
# none without a camera.
for state, want in [({"camera": {"width_mm": 167.3, "mmPerPixel": 0.1}}, [246, 76, 1673, 973]), ({}, None)]:
    live = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
    json.dump({"app": {"viewport": [1919, 1079]}, "start": state, "steps": [{"state": state}]}, live)
    live.close()
    if (got := run.live_canvas(live.name, 1079)) != want:
        print(f"live's graphics area with {state}: {got}, want {want}")
    Path(live.name).unlink()
