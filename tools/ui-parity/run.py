#!/usr/bin/env python3
"""Interaction parity suite runner (tests/ui-parity/README.md).

Runs scenarios in noshape (NOSHAPE_UI_SCRIPT), then compares each recording with
live's (tests/ui-parity/live/<name>.json) step by step and names the first step
and key that differ. Prints one line per scenario and the score.

  tools/ui-parity/run.py --app $CARGO_TARGET_DIR/debug/noshape [--display :102] [names...]
  tools/ui-parity/run.py --compare-only            # recordings already in --out

Without names: every scenario that has a live recording (--all: every scenario).
On X11 without a window manager the app's window is focused with xdotool, so
fields get focus events as on a desktop.
"""

import argparse
import atexit
import datetime
import json
import math
import re
import os
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CAUSES = {}
KEYS = ["focus", "dialog", "list", "selection", "features", "parts", "message", "tooltip"]
# Added later (README "undo", "sketch", "assembly"): compared once live's recording has them.
LATER_KEYS = ["undo", "sketch", "assembly", "drawing", "document", "documents", "preferences", "variables", "featurestudio", "camera", "measure", "part_data", "configurations"]
# Read from the main page, which a drawing's iframe leaves alone (README "### Drawings"): not compared there.
NOT_IN_DRAWINGS = {"selection", "undo", "assembly"}


def remembered_settings(seed):
    """A scenario's "remembered" (what live's account last committed per feature type, behaviours 1987) as the app's
    feature_settings.json: type → group ("", "length:Millimeter", "angle:Degree") → parameter → value. Plain values:
    a list is a Lookup path, a bool a Bool, a string in a length / angle group an expression, {"text": …} a Text (a
    reference, e.g. Form's "library:circle-emboss"), else an Enum."""
    def value(group, v):
        if isinstance(v, dict) and set(v) == {"text"}:
            return {"t": "Text", "v": v["text"]}
        if isinstance(v, list):
            return {"t": "Lookup", "v": v}
        if isinstance(v, bool):
            return {"t": "Bool", "v": v}
        if group or isinstance(v, (int, float)):
            return {"t": "Expr", "v": {"text": str(v)}}
        return {"t": "Enum", "v": v}
    return {ty: {g: {p: value(g, v) for p, v in params.items()} for g, params in groups.items()} for ty, groups in seed.items()}


# ops/src/export.rs's lists, by index (OPTIONS, UNITS, RESOLUTIONS, STEP_PREPROCESSING and the formats' versions).
INSERT_VIEW_OPTIONS = {"Top", "Left", "Right", "Front", "Back", "Bottom", "Isometric", "None", "Absolute", "Ratio to studio", "Ratio to part", "Auto"}
EXPORT_OPTIONS = ["Download", "Download and store file in a new tab", "Store file in a new tab"]
EXPORT_UNITS = ["Centimeter", "Foot", "Inch", "Meter", "Millimeter", "Yard"]
EXPORT_RESOLUTIONS = ["Coarse", "Medium", "Fine", "Custom"]
EXPORT_PREPROCESSING = ["None", "Automatic", "Remove small entities only (advanced)", "Remove small entities only (basic)",
                        "Remove small entities only (advanced) and convert all surfaces to b-surfaces"]
EXPORT_VERSIONS = {"STEP": ["AP242", "AP214", "AP203"], "RHINO": ["8", "7", "6", "5", "4", "3", "2"],
                   "PARASOLID": ["38.1", "37.1", "37.0", "36.0", "35.1", "34.1", "34.0", "33.1", "33.0", "32.1", "32.0", "31.1",
                                 "31.0", "30.1", "30.0", "29.1", "29.0", "28.1", "28.0", "27.1", "27.0", "26.1", "26.0", "25.1", "25.0"]}


def remembered_export(seed):
    """A scenario's "remembered": {"export": {label: value}} (README) as the app's export_solid.json
    (ops SolidExportPrefs), for a part or assembly format; None for a drawing's (PDF, DXF, DWG)."""
    fmt = seed.get("Format")
    if fmt is None or fmt in ("PDF", "DXF", "DWG", "DRAWING_JSON"):
        return None
    out = {"format": fmt, "step": {}}
    index = lambda lst, v: lst.index(v) if v in lst else None
    if "Export models oriented Y axis up" in seed:
        out["y_up"] = bool(seed["Export models oriented Y axis up"])
    if "Include hidden instances in export" in seed:
        out["hidden"] = bool(seed["Include hidden instances in export"])
    if "Export unique parts as individual files" in seed:
        out["individual"] = bool(seed["Export unique parts as individual files"])
    if "Apply export rules to contents" in seed:
        out["apply_rules"] = bool(seed["Apply export rules to contents"])
    if index(EXPORT_OPTIONS, seed.get("Options")) is not None:
        out["options"] = EXPORT_OPTIONS.index(seed["Options"])
    res = index(EXPORT_RESOLUTIONS, seed.get("Resolution"))
    # Live remembers each format's own fields: {"STL": {label: value}} (or "STEP", "PARASOLID", "3MF"...) is that
    # format's while the last export was another one.
    stl = seed if fmt == "STL" else seed.get("STL") or {}
    if index(EXPORT_RESOLUTIONS, stl.get("Resolution")) is not None:
        out["stl_resolution"] = EXPORT_RESOLUTIONS.index(stl["Resolution"])
    if index(EXPORT_UNITS, stl.get("Units")) is not None:
        out["stl_units"] = EXPORT_UNITS.index(stl["Units"])
    if "STL Format" in stl:
        out["stl_text"] = stl["STL Format"] == "Text"
    custom = {key: float(stl[label]) for label, key in (("Chordal tolerance (mm)", "chordal_mm"), ("Angular deviation (deg)", "angular_deg"),
                                                     ("Minimum facet width (mm)", "min_facet_mm")) if label in stl}
    if custom:
        out["custom"] = custom
    if fmt != "STL" and res is not None:
        out["mesh_resolution"] = res
    for mesh in ("3MF", "OBJ", "GLTF", "GLB"):
        if fmt != mesh and index(EXPORT_RESOLUTIONS, (seed.get(mesh) or {}).get("Resolution")) is not None:
            out["mesh_resolution"] = EXPORT_RESOLUTIONS.index(seed[mesh]["Resolution"])
    version = lambda s, f: {"latest": bool(s.get("Use latest version", True)), "version": index(EXPORT_VERSIONS.get(f, []), s.get("Version")) or 0}
    stp = seed if fmt == "STEP" else seed.get("STEP")
    if stp:
        step = out["step"]
        step["version"] = version(stp, "STEP")
        if index(EXPORT_PREPROCESSING, stp.get("Preprocessing")) is not None:
            step["preprocessing"] = EXPORT_PREPROCESSING.index(stp["Preprocessing"])
        for label, key in (("Use custom units for export", "custom_units"), ("Include derived tolerances in export", "derived_tolerances"),
                           ("Use custom annotation text height for MBD export", "mbd_text_height")):
            if label in stp:
                step[key] = bool(stp[label])
        if index(EXPORT_UNITS, stp.get("Units")) is not None:
            step["units"] = EXPORT_UNITS.index(stp["Units"])
    for f in ("PARASOLID", "RHINO"):
        own = seed if fmt == f else seed.get(f)
        if own:
            out[f.lower()] = version(own, f)
    for f in ("GLTF", "GLB"):
        own = seed if fmt == f else seed.get(f) or {}
        if "Compress" in own:
            out[f.lower() + "_compress"] = bool(own["Compress"])
    return out


def recorded_window_height(live):
    """The height of live's page in a take (its runners' Chrome windows were 1919 x 992 and, on some of live2's lanes
    from 11-14, 1919 x 1079), read from the take: the recorder's app.viewport, else a camera's graphics area (886 or 973 px, 106 px under the page's
    height), else a drawing's sheet_point click against the sheet's fit (ANSI A paper 926 px of the canvas, 15 px below
    its centre: camera_ops::drawing_fit). None: the app's default."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError):
        return None
    vp = (d.get("app") or {}).get("viewport")
    if isinstance(vp, list) and len(vp) == 2 and isinstance(vp[1], (int, float)):
        return round(vp[1])
    def cameras(o):
        if isinstance(o, dict):
            if isinstance(o.get("height_mm"), (int, float)) and o.get("mmPerPixel"):
                yield o
            for v in o.values():
                yield from cameras(v)
        elif isinstance(o, list):
            for v in o:
                yield from cameras(v)
    for cam in cameras(d.get("steps")):
        return round(cam["height_mm"] / cam["mmPerPixel"]) + 106
    for s in d.get("steps") or []:
        on = (s.get("do") or {}).get("on") or {}
        at = s.get("at")
        if not (isinstance(on, dict) and isinstance(on.get("sheet_point"), list) and isinstance(at, list)):
            continue
        (px, py), (x, y) = on["sheet_point"], at
        a = (py - 215.9 / 2) / 215.9
        canvas = (y - 76 - 15 - 47 * a) / (0.5 - a)
        # Only an ANSI A sheet at its fit: its x lands where that zoom puts it.
        if abs(x - (40 + 1879 / 2 + (px - 279.4 / 2) * (canvas - 47) / 215.9)) > 3:
            return None
        return 1079 if canvas > 930 else 992
    return None


def take_lane(take):
    """A take's live2 lane (or None) and when it was recorded (epoch seconds, or None). Both stand above the take's steps,
    so its first lines are enough; a take written another way is read whole."""
    try:
        with open(take, encoding="utf-8", errors="replace") as f:
            head = f.read(8192)
            if head.startswith("{\n") and "\n \"start\": " in head:
                d = json.loads(head[: head.index("\n \"start\": ")].rstrip().rstrip(",") + "}")
            else:
                d = json.loads(head + f.read())
        at = d.get("recorded") or ""
        return (d.get("live") or {}).get("runner"), datetime.datetime.fromisoformat(at.replace("Z", "+00:00")).timestamp()
    except (OSError, ValueError, AttributeError):
        return None, None


class WindowHeights:
    """Each take's page height: its own (recorded_window_height), else that of the nearest take of the same live2 lane
    within 6 h (a lane's Chrome window keeps its size for hours: lane 1 at 1079 from 11-13 17:22, lane 2 from 11-14 11:19, lane 4
    at 1079 from 11-14 05:32 to 06:24; lane 3 and live's own runner at 992). The other takes are read only for a take
    without its own."""

    def __init__(self, live_dir):
        self.live_dir, self.lanes = Path(live_dir), None

    def get(self, name):
        take = self.live_dir / f"{name}.json"
        height = recorded_window_height(take)
        if height:
            return height
        lane, at = take_lane(take)
        if not lane or at is None:
            return None
        if self.lanes is None:
            self.lanes = {}
            for f in self.live_dir.glob("*.json"):
                its_lane, its_at = take_lane(f)
                if its_lane and its_at is not None:
                    self.lanes.setdefault(its_lane, []).append((its_at, f))
        near = sorted((t for t in self.lanes.get(lane, []) if abs(t[0] - at) < 6 * 3600), key=lambda t: abs(t[0] - at))
        return next((h for h in (recorded_window_height(f) for _, f in near) if h), None)


# Live's recorder gives Chrome the unrounded target pixel, which Chrome truncates: the click is floor(exact); `at` is
# Math.round of it. Only a sketch_point target is clicked at round(px) from 11-26 14:05 on (recorder 11-26.1). Takes from
# 12-01 14:58 carry `atExact` (= `at` for a sketch_point). The app floors `atExact` or its own projection (lead 12-01,
# SKETCH-CLICK-ONE-PIXEL; live 12-01 15:26; fillet-edge-reach-1201: mf57-preselect3 s3 clicked (1121, 499), `at`
# (1121, 500)). `at` also places the fixed empty spot from 11-26 14:05 on.
LIVE_AT_SINCE = "2026-11-26T14:05"


def live_walks_paths(live):
    """Whether the take's recorder walked each button-up move in <= 10 px steps (live2 recorder 12-08.10 on, DECISIONS
    7eda2b2e77): what the pointer passes on the way acquires inferences (sk28-trim-drag-through-undo s23)."""
    try:
        rec = json.loads(Path(live).read_text()).get("app", {}).get("recorder", "")
    except (OSError, ValueError, TypeError, AttributeError):
        return False
    m = re.search(r"live2 (\d{4}-\d{2}-\d{2})\.(\d+)", rec or "")
    return bool(m) and (m.group(1), int(m.group(2))) >= ("2026-12-08", 10)


def live_clicks(live):
    """The take's click pixel per scenario step (its `at`, steps numbered from 1; none before 11-26 14:05), its exact
    pixel (`atExact`, when the take has it) and whether its sketch points were clicked at round(px)."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None, None, False
    pair = lambda a: isinstance(a, list) and len(a) == 2 and all(isinstance(x, (int, float)) for x in a)
    at, exact = [], []
    for s in d.get("steps") or []:
        n = s.get("step")
        if not isinstance(n, int) or n < 1:
            continue
        for out, a in ((at, s.get("at")), (exact, s.get("atExact"))):
            if pair(a):
                out += [None] * (n - len(out))
                out[n - 1] = a
    rounded = str(d.get("recorded") or "") >= LIVE_AT_SINCE
    return (at if rounded else []), exact, rounded


def live_move_times(live):
    """Each step's move times as live's recorder logged them (a step's `mt`, ms; steps numbered from 1), None where the
    take has none: the replay walks at that pace, else 34 ms a move (lead 12-18, hm1218-parx); a hover moved once is one
    move (hm1219-p26far-d30h s22)."""
    d = json.loads(Path(live).read_text())
    out = []
    for s in d.get("steps") or []:
        n = s.get("step")
        mt = s.get("mt")
        if isinstance(n, int) and n >= 1 and isinstance(mt, list) and mt:
            out += [None] * (n - len(out))
            out[n - 1] = mt
    return out


def live_press_rests(live):
    """Each drag step's rest at its start before the press (ms, live's `tdown` less its `tmove`; steps numbered from 1),
    None elsewhere (hm1218-hovcomb-ps P2: the press came 1.8 s after the pointer, the Front plane lit by then)."""
    d = json.loads(Path(live).read_text())
    out = []
    for s in d.get("steps") or []:
        n, down, move = s.get("step"), s.get("tdown"), s.get("tmove")
        if isinstance(n, int) and n >= 1 and (s.get("do") or {}).get("do") == "drag" and isinstance(down, (int, float)) and isinstance(move, (int, float)):
            out += [None] * (n - len(out))
            out[n - 1] = max(0, down - move)
    return out


def live_pointer_from(live):
    """Where live's pointer rested before each scenario step (steps numbered from 1): the last place the take records it,
    a key step's `pointer.at` (where the recorder left it, e.g. parked at the canvas corner) or a click's `at`. Each
    click's approach starts there (lead 11-26, SKETCH-ISO-ORIGIN-ALIGN: the moves on the way acquire inferences)."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    xy = lambda a: a if isinstance(a, list) and len(a) == 2 and all(isinstance(x, (int, float)) for x in a) else None
    out, last = [], None
    # (A take without a camera, its area's width told by the Origin alone, had another zoom (0.265 mm a pixel, ours 0.251):
    # live's pixel of a sketch point lies beside ours, near enough to wake it for the restarted tool
    # (sketch-dim-parallel-lines s9), so the moves go on from ours.)
    other_zoom, clicked = origin_canvas_width(d) is not None, None
    for s in d.get("steps") or []:
        n = s.get("step")
        if not isinstance(n, int) or n < 1:
            continue
        ours = clicked and last and max(abs(a - b) for a, b in zip(last, clicked)) <= 1
        out += [last] * (n - len(out))
        out[n - 1] = None if ours else last
        if other_zoom and isinstance((s.get("do") or {}).get("on"), dict) and "sketch_point" in s["do"]["on"]:
            clicked = xy(s.get("at"))
        timed = (s.get("liveTiming") or {}).get("at") if isinstance(s.get("liveTiming"), dict) else None
        # With the keyboard in a drawing's iframe the recorder's pointer is stale: its top-window mousemove listener
        # never sees the moves inside the iframe (dp142-tol-back-none s14: "(830, 33)" on the navbar, the pointer on
        # the palette); the last click is where it rests.
        focus = (s.get("state") or {}).get("focus") if isinstance(s.get("state"), dict) else None
        in_iframe = isinstance(focus, dict) and focus.get("tag") == "iframe"
        parked = None if in_iframe else xy((s.get("pointer") or {}).get("at") if isinstance(s.get("pointer"), dict) else None)
        # A drag's `at` is its start and end: the pointer rests at the end (ta466-line-dragback s25: from the start, the
        # Line chain's end, the click's approach went back over it and turned the chain to a tangent arc).
        drag_end = xy(s["at"][-1]) if isinstance(s.get("at"), list) and s["at"] and isinstance(s["at"][-1], list) else None
        # (A click's exact pixel when the take has it: the recorder walks on from there, live2 hm1220-zreach-fit-wake-62:
        # its moves from (1101.15, 482.7), not the (1101, 483) it clicked.)
        # A key step's pointer is the browser's whole pixel of that exact one: the recorder walks on from the exact
        # pixel (live2 hm1220-zreach-fit-wake-54 s26: from (1101.15, 482.7), its keys' pointer (1101, 482)).
        if parked and last and [math.floor(x) for x in last] == parked:
            parked = last
        last = parked or xy(s.get("atExact")) or xy(s.get("at")) or drag_end or xy(timed) or last
    return out


def live_jumps(live):
    """Per scenario step (numbered from 1), whether live's recorder jumped the pointer straight to it: a timed step
    (`liveTiming`, no `moves`) clicks where it measures, without the moves on the way (sel27-select-menu-face-chain s5:
    from Select ▸ to its submenu's row without crossing the main menu's rows, which closes the submenu). A `subclick`
    read clicked the next step's submenu row in the page, so that click jumps too (es233-loft3-click-3 s43: a diagonal
    path to the third row crosses Show dimensions, which closes Edit sketches ▸ in live and ours)."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return []
    out = []
    for s in d.get("steps") or []:
        n = s.get("step")
        if isinstance(n, int) and n >= 1 and isinstance(s.get("liveTiming"), dict) and "moves" not in s:
            out += [False] * (n - len(out))
            out[n - 1] = True
        if isinstance(n, int) and n >= 1 and any(str(r.get("read") or "").startswith("subclick") for r in s.get("liveRead") or [] if isinstance(r, dict)):
            out += [False] * (n + 1 - len(out))
            out[n] = True
    return out


def select_other_rows_as_live(steps, live):
    """A Select other row picked by position (`"select_other_row": "*"`, `index`) as the row live had there: its text and
    which of that text's rows it is. Live's order varies at one pixel (select_other_as_set), so a position alone would
    pick another entity in ours (sel27-other-twice-cycles s4, -key-boss s6). None when no step picks one."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    states = {s.get("step"): s.get("state") or {} for s in d.get("steps") or []}
    changed = False
    for i, step in enumerate(steps, 1):
        on = step.get("on") if isinstance(step, dict) else None
        if not (isinstance(on, dict) and on.get("select_other_row") == "*"):
            continue
        lst = states.get(i - 1, {}).get("list") or {}
        rows, k = lst.get("rows") or [], on.get("index", 1)
        # `index` counts from 1 (live's runner: rows[(index || 1) - 1]).
        k = k - 1 if isinstance(k, int) else -1
        if lst.get("kind") != "select-other" or not 0 <= k < len(rows):
            continue
        step["on"] = dict(on, select_other_row=rows[k], index=rows[:k].count(rows[k]) + 1)
        changed = True
    return steps if changed else None


def popup_buttons_as_live(steps, live):
    """A ✓ / ✗ click live made on the Create variable popup (its runner's `cvok` / `cvcancel`, var45-create-from-field
    s10) as the popup's buttons, not the feature dialog's: the step only says `{"button": "ok"}`. None when no step
    has one."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    js = {s.get("step"): ((s.get("liveAction") or {}).get("js")) for s in d.get("steps") or []}
    changed = False
    for i, step in enumerate(steps, 1):
        on = step.get("on") if isinstance(step, dict) else None
        if isinstance(on, dict) and on.get("button") in ("ok", "cancel") and js.get(i) == "cv" + on["button"]:
            step["on"] = dict(on, button="cv-" + on["button"])
            changed = True
    return steps if changed else None


def insert_view_as_live(steps, live):
    """A script step that opened the drawing's Insert view panel with a click on its tool (`insopen.js`,
    hm1230-drw-firsta4 s242) as that click. None when no step has one."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    if not (d.get("start") or {}).get("drawing"):
        return None
    js = {s.get("step"): s.get("js") for s in d.get("steps") or []}
    changed = False
    for i, step in enumerate(steps, 1):
        if not isinstance(step, dict) or step.get("do") != "js" or not str(step.get("file")).endswith("/insopen.js"):
            continue
        if isinstance(js.get(i), dict) and js[i].get("clicks"):
            steps[i - 1] = {"do": "click", "on": {"tool": "Insert view"}}
            changed = True
    return steps if changed else None


VALUE_SCRIPTS = re.compile(r"(slotdbl[23]?|ofsdbl|dimdbl\w*)\.js")


def opened_values_as_live(steps, live):
    """A dimension's value that a script of live's runner opened (a double-click on it) as a
    double-click where the take says the value stood, unless the step has its own `ours`. None when no step opened one."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    taken = {s.get("step"): s for s in d.get("steps") or []}
    out = list(steps)
    for i, step in enumerate(steps, 1):
        if not isinstance(step, dict) or step.get("do") != "js" or "ours" in step or not VALUE_SCRIPTS.fullmatch(Path(step.get("file") or "").name):
            continue
        take = taken.get(i) or {}
        js = take.get("js") if isinstance(take.get("js"), dict) else {}
        at = (js.get("hit") or {}).get("at") or js.get("label")
        if at and ((take.get("state") or {}).get("focus") or {}).get("tag") == "input":
            out[i - 1] = dict(step, ours={"do": "dblclick", "on": {"sketch_point": [round(x, 4) for x in at[:2]]}})
    return out if out != steps else None


def script_steps(steps, live):
    """The `js` steps without an `ours`: (number, step, its step in the take)."""
    try:
        taken = {s.get("step"): s for s in json.loads(Path(live).read_text()).get("steps") or []} if live else {}
    except (OSError, ValueError):
        taken = {}
    return [(i, s, taken.get(i) or {}) for i, s in enumerate(steps, 1) if isinstance(s, dict) and s.get("do") == "js" and not isinstance(s.get("ours"), (dict, list))]


def small_scripts_as_live(steps, live):
    """What four more scripts of live's did, as ours: a double-click or click on a value where it stood (`dimopen.js`),
    Escape on a menu still open (`hidmenu.js`), one Undo (`undoif.js`, `slotundo.js`). None when none of them acted."""
    out = list(steps)
    for i, step, take in script_steps(steps, live):
        js = take["js"] if isinstance(take.get("js"), dict) else {}
        name, ours = Path(step.get("file") or "").name, None
        if name == "dimopen.js" and js.get("px"):
            ours = {"do": "click" if step.get("act") == "click" else "dblclick", "on": {"px": js["px"][:2]}}
        elif name == "hidmenu.js" and js.get("wasOpen"):
            ours = {"do": "key", "key": "Escape"}
        elif name == "undoif.js" and js.get("moved") or name == "slotundo.js" and js.get("undos") == 1:
            ours = {"do": "key", "key": "mod+z"}
        if ours:
            out[i - 1] = dict(step, ours=ours)
    return out if out != steps else None


def offset_arrow_drag(js):
    """Live's drag of an Offset's preview arrow (`ofsarrow_*.js`): `k` px along the arrow, out when the offset grew (the
    arrow stands at its base + its direction * the offset). None when nothing was dragged."""
    held = (js.get("held") or {}).get("m") if isinstance(js.get("held"), dict) else None
    read = [t[1] for t in js.get("tr") or [] if t[1] is not None]
    if not held or not js.get("k") or len(read) < 2 or read[0] == read[-1]:
        return None
    x, y = held[0]["dir"][0], -held[0]["dir"][1]
    k = js["k"] * (1 if read[-1] > read[0] else -1) / math.hypot(x, y)
    return [round(x * k, 2), round(y * k, 2)]


def sketch_point_at(px, i, takes):
    """A window pixel of step `i` as a sketch point: from the nearest step that clicked a sketch point at a known pixel
    in the same view. The pixel itself when no step did."""
    camera = lambda s: (s.get("state") or {}).get("camera") if isinstance(s.get("state"), dict) else None
    view = camera(takes.get(i) or {})
    if not view or not view.get("mmPerPixel"):
        return {"px": px}
    for n in sorted(takes, key=lambda n: abs(n - i)):
        on, at = (takes[n].get("do") or {}).get("on"), takes[n].get("atExact") or takes[n].get("at")
        point = on.get("sketch_point") if isinstance(on, dict) else None
        if point and at and isinstance(at[0], (int, float)) and camera(takes[n]) == view:
            mm = view["mmPerPixel"]
            return {"sketch_point": [round(point[0] + (px[0] - at[0]) * mm, 4), round(point[1] - (px[1] - at[1]) * mm, 4)]}
    return {"px": px}


def sheet_row_clicked(js):
    """The row of a drawing's Sheets panel that live's script clicked (`viewrow-*.js`, `rowclk-*.js`, `rowctl-*.js`: the
    pixel `at`, its rows' places in the drawing's own frame, 40 px down), in our single spaces."""
    near = [r for r in js.get("rows") or [] if js.get("at") and abs(r[2] + 40 - js["at"][1]) < 8]
    return " ".join(near[0][0].split()) if len(near) == 1 else None


def acting_script_as_live(step, js, i, takes):
    """What live's script at step `i` did (`js`, its answer), as one or more steps of ours; None when this player can't say."""
    name = Path(step.get("file") or "").name
    click = lambda on, **more: dict({"do": "click", "on": on}, **more)
    hit = js.get("hit") if isinstance(js.get("hit"), list) else None
    if name == "ofsarrow.js" and hit:
        return click(sketch_point_at(hit, i, takes))
    if re.fullmatch(r"ofsarrow(drag|_\w+)\.js", name) and hit and (by := offset_arrow_drag(js)):
        return {"do": "drag", "from": sketch_point_at(hit, i, takes), "to": {"path_px": [by], "pause_ms": 150}}
    if name == "ofslabclk.js" and js.get("px"):
        on = {"px": js["px"][:2]}
        return [{"do": "dblclick", "on": on}, {"do": "key", "key": "Escape"}, {"do": "wait", "until": "ms", "ms": 400}, {"do": "hover", "on": {"px": [on["px"][0] - 60, on["px"][1] - 60]}, "ms": 300}, click(on)]
    if name == "hidshow.js" and js.get("clicked"):
        rows = [{"part" if re.match(r"Part \d", row) else "feature": row} for row in js["clicked"]]
        return [s for on in rows for s in ({"do": "hover", "on": on, "ms": 350}, click(dict(on, button="eye")))]
    if name == "asmshowall.js" and "showAll" in js:
        return [{"do": "rclick", "on": {"px": [1500, 820]}}, {"do": "wait", "until": "ms", "ms": 1000}, click({"menu": "Show all"}) if js["showAll"] else {"do": "key", "key": "Escape"}]
    if name == "locksub.js" and js.get("clicked"):
        sub = re.fullmatch(r"Lock (.+) at current position", str((js.get("tips") or [None])[0]))
        return sub and [{"do": "rclick", "on": {"instance": sub[1]}}, click({"menu": "Lock/follow position to…"}), click({"menu": "Lock current position"})]
    if re.fullmatch(r"(viewrow|rowclk|rowctl)-\w+\.js", name) and (row := sheet_row_clicked(js)):
        return dict({"do": "rclick" if name.startswith("viewrow") else "click", "on": {"sheet_view": row}}, **({"mods": "ctrl"} if name.startswith("rowctl") else {}))
    if name == "reppart1.js" and js.get("row"):
        return click({"list_row": js["row"][0]})
    if name == "cfgflag.js" and js.get("clicked"):
        return click({"checkbox": js["clicked"]["t"]})
    if name == "cfgopen.js" and js.get("p"):
        return click({"config_param": "Configuration"})
    if name in ("appedit3.js", "appmenu.js", "appmenu2.js", "appeditlast.js") and (js.get("rows") or []).count(js.get("clicked")) == 1:
        return click({"menu": js["clicked"]})
    return None


def acting_scripts_as_live(steps, live):
    """Each script of live's that did something ours can do, with an `ours` (`acting_script_as_live`). None when none did."""
    out = list(steps)
    taken = script_steps(steps, live)
    takes = {s.get("step"): s for s in json.loads(Path(live).read_text()).get("steps") or []} if taken and live else {}
    for i, step, take in taken:
        ours = acting_script_as_live(step, take["js"], i, takes) if isinstance(take.get("js"), dict) else None
        if ours:
            out[i - 1] = dict(step, ours=ours)
    return out if out != steps else None


def unfolded(steps):
    """(the steps as the app plays them, the number of the scenario's step each belongs to): a step whose `ours` is a list
    becomes that many steps."""
    out, of = [], []
    for i, s in enumerate(steps, 1):
        ours = s.get("ours") if isinstance(s, dict) else None
        ours = [dict(s, ours=o) for o in ours] if isinstance(ours, list) else [s]
        out += ours
        of += [i] * len(ours)
    return out, of


def unfolded_list(per_step, of):
    """A list with one entry per scenario step for the unfolded steps: a step's entry goes to its first one."""
    empty = False if any(isinstance(x, bool) for x in per_step) else None
    return [(per_step[i - 1] if i <= len(per_step) else empty) if k == 0 or of[k - 1] != i else empty for k, i in enumerate(of)]


def folded(recording, steps, of, shots=None):
    """Our recording of unfolded steps under the scenario's own numbers: of a step's several the last one's state, and the
    first error. Its pictures (`shots`, their folder) likewise."""
    out = {}
    for s in recording.get("steps") or []:
        i = of[s["step"] - 1]
        last = dict(s, step=i, do=steps[i - 1])
        before = out.get(i)
        if before:
            last["ok"] = before.get("ok") is not False and s.get("ok")
            if before.get("error"):
                last["error"] = before["error"]
        out[i] = last
    for k, i in enumerate(of, 1) if shots else ():
        for kind in ("png", "shapes"):
            picture = Path(shots, f"{k:02}.{kind}")
            if k != i and picture.exists():
                picture.replace(Path(shots, f"{i:02}.{kind}"))
    return dict(recording, steps=list(out.values()))


SCRIPTS = json.loads(Path(__file__).with_name("scripts.json").read_text())
# Raised with every new rewrite in `steps_as_live`, here and in the app (crates/app/src/ui_script.rs `PLAYER`): an app
# refuses a run.py older than its own.
PLAYER = 2


def scripts_played(steps, live):
    """(the steps, each script that ours may pass over marked `reads`; why the take can't be played, or None). Ours may
    pass over a script that only read live's page, or that had nothing to do there (scripts.json names the field of its
    answer that says so; a value script opened no field). Any other one did something in live that ours would leave out,
    and a script the list doesn't name needs a newer run.py."""
    out = list(steps)
    for i, step, take in script_steps(steps, live):
        name = Path(step.get("file") or "").name
        js = take["js"] if isinstance(take.get("js"), dict) else {}
        if name in SCRIPTS["acts"]:
            said = SCRIPTS["acts"][name]
            opened_none = VALUE_SCRIPTS.fullmatch(name) and take and ((take.get("state") or {}).get("focus") or {}).get("tag") != "input"
            no_row = name.startswith(("viewrow-", "rowclk-", "rowctl-", "reppart1.")) and js.get("error")
            ready = name == "drwready.js" and js.get("ready")
            if not opened_none and not no_row and not ready and not (said and take and not js.get(said)):
                return out, f"step {i} of {len(steps)}: {name} did something in live that this player can't do"
        elif name not in SCRIPTS["reads"]:
            return out, f"step {i} of {len(steps)}: this player doesn't know {name} (an old run.py, or tools/ui-parity/scripts.py wasn't run)"
        out[i - 1] = dict(step, reads=True)
    return out, None


def steps_played(asked, live):
    """(what ours plays of a scenario's steps `asked` beside the take `live`, why it can't or None)."""
    asked = json.loads(json.dumps(asked or []))  # (a rewrite may change them in place)
    return scripts_played((steps_as_live(asked, live) if live else None) or asked, live)


def not_played(asked, ours, live):
    """Why our recording `ours` of the steps `asked` says nothing: a script in them can't be played, or the run.py that
    made it was an older player and passed over a script that this one plays. None when it counts."""
    steps, why = steps_played(asked, live)
    if why or ours.get("player", 0) >= PLAYER:
        return why
    then = [s for s in asked or [] if isinstance(s, dict)]
    lost = next((i for i, (a, b) in enumerate(zip(then, steps), 1) if a.get("do") == "js" and not a.get("ours") and b.get("ours")), None)
    return lost and f"step {lost} of {len(steps)}: recorded by an old run.py that passed over {Path(then[lost - 1].get('file') or '').name}; play it again"


def hover_rests_as_live(steps, live):
    """A toolbar tool's hover whose description live read (2.5 s or more after the pointer reached the tool: its `t` less
    its `tmove`, 39 takes; it unfolds at 2.2 s) rests that long in ours, at most 3 s. Counted from the pointer's last
    move it came out as little as 2.0 s, and ours showed the title alone (hm1224-ses-editlate t2 s38, hm1221-userflow3
    s109). A read with the title alone was taken before it unfolded, however late the step's `t` is (hm1223-edgemid2 t1
    s68), and stays as it is. None when no step changes."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    rest = {}
    for s in d.get("steps") or []:
        moved = s.get("tmove")
        # A description is a sentence, a title never has a full stop.
        if isinstance(s.get("t"), (int, float)) and isinstance(moved, (int, float)) and "." in str((s.get("state") or {}).get("tooltip")):
            rest[s.get("step")] = s["t"] - moved
    changed = False
    for i, step in enumerate(steps, 1):
        on = step.get("on") if isinstance(step, dict) else None
        if isinstance(on, dict) and "tool" in on and step.get("do") == "hover" and rest.get(i, 0) >= 2300 and step.get("ms", 0) < 2300:
            step["ms"] = round(min(rest[i], 3000))
            changed = True
    return steps if changed else None


def recorded_canvas_width(live):
    """The width of live's graphics area in a take (px; its cameras' width_mm / mmPerPixel, a drawing's left out), None
    without one."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    for o in [d.get("start")] + [s.get("state") for s in d.get("steps") or []]:
        cam = (o or {}).get("camera") if isinstance(o, dict) and not o.get("drawing") else None
        if isinstance(cam, dict) and isinstance(cam.get("width_mm"), (int, float)) and cam.get("mmPerPixel"):
            return round(cam["width_mm"] / cam["mmPerPixel"])
    return origin_canvas_width(d)


def origin_canvas_width(take):
    """The same from a take without cameras, begun in an empty document: its first click on a sketch's Origin is the
    area's middle. None within 20 px of the app's own middle (the pixel doesn't tell the width's parity)."""
    steps = take.get("steps") or []
    if (take.get("live") or {}).get("start") != "empty" or any(isinstance((s.get("state") or {}).get("camera"), dict) for s in steps if isinstance(s.get("state"), dict)):
        return None
    for s in steps:
        do, at = s.get("do") or {}, s.get("at")
        if do.get("do") in ("drag", "scroll", "wheel", "orbit", "pan", "zoom"):
            return None
        on = do.get("on")
        if isinstance(on, dict) and on.get("sketch_point") == [0, 0] and isinstance(at, list) and len(at) == 2 and all(isinstance(x, (int, float)) for x in at):
            width = round(2 * (1919 - at[0]))
            return width if abs(width - APP_CANVAS_WIDTH) > 40 else None
    return None


# The app's graphics area in a 1919 px window (live's usual one too). The view's centre sits on a pixel's edge when its
# width is even and on a pixel's middle when odd, so a sketch point clicked at a whole pixel lands half a pixel apart
# between the two (`take_layout`).
APP_CANVAS_WIDTH = 1673
# The app's feature list's default width (app-core LEFT_PANEL_W).
APP_LIST_WIDTH = 206


# The heights of live's usual window (1919 px wide).
USUAL_HEIGHTS = (992, 1079)


def take_layout(canvas, height=None):
    """The app's env for a take whose graphics area was `canvas` px wide: a narrower one had a wider feature list (a lane
    with a 587 px list: 1292 px, qa START-VIEW-SCALE), which the app's list takes on, the same area then; a wider one of
    the other parity replays one pixel narrower. A window of another height was a smaller one with the usual list
    (hm1220-zreach-w1440-*, -w1280-*): with a wider list instead, live's rest pixel lay 479 px left of ours and each
    approach started there."""
    if not canvas:
        return {}
    if canvas < APP_CANVAS_WIDTH and height and height not in USUAL_HEIGHTS:
        return {"NOSHAPE_UI_WINDOW_WIDTH": str(1919 - APP_CANVAS_WIDTH + canvas)}
    if canvas < APP_CANVAS_WIDTH:
        return {"NOSHAPE_UI_LEFT_PANEL_W": str(APP_LIST_WIDTH + APP_CANVAS_WIDTH - canvas)}
    if (canvas - APP_CANVAS_WIDTH) % 2:
        return {"NOSHAPE_UI_WINDOW_WIDTH": "1918"}
    return {}



# The apps this run started: stopped by their own pids however the run ends (a TERM, INT or HUP, an exception, exit),
# so none outlives a killed run.py (qa: an app kept running after its run was stopped).
APPS = set()
# How far the take being played is, for a run stopped from outside: (its name, the app's log, its number of steps).
PLAYING = None


def spawn_app(cmd, **kw):
    proc = subprocess.Popen(cmd, **kw)
    APPS.add(proc)
    return proc


def stop_apps():
    for p in list(APPS):
        if p.poll() is None:
            p.kill()
            p.wait()
        APPS.discard(p)


def step_reached(log, steps):
    """"step 127 of 141": the last step the app's log names (pointer steps only, so it may be a few further)."""
    try:
        seen = re.findall(r"UI-SCRIPT step (\d+)", Path(log).read_text(encoding="utf-8", errors="replace"))
    except OSError:
        seen = []
    return f"step {seen[-1] if seen else 0} of {steps}"


def _stop_apps_and_exit(sig, _frame):
    # Only killed here: the interrupted code may hold the Popen's wait lock, so a wait() in the handler hangs for good
    # (spark's slot, 12-23). The exit unwinds that code, then atexit's stop_apps waits for them.
    for p in list(APPS):
        p.kill()
    if PLAYING:
        # (Not print: the interrupted code may be inside one.)
        os.write(1, f"{PLAYING[0]}: stopped from outside ({signal.Signals(sig).name}, a time limit?), {step_reached(*PLAYING[1:])}\n".encode())
    sys.exit(128 + sig)


def guard_apps():
    atexit.register(stop_apps)
    for name in ("SIGTERM", "SIGINT", "SIGHUP"):
        if hasattr(signal, name):
            signal.signal(getattr(signal, name), _stop_apps_and_exit)


def tab_drops_as_live(steps, live):
    """A tab dragged to another tab's `edge`: live's recorder from 2026-11-30 on (a drag's pixels in `dragPx`) releases it
    on the tab's middle all the same (tab46-delete-active-reorder: 179 and 381 on 202 px tabs from 78; the older
    doc-tab-drag-reorder at 85), so ours does too. None when nothing changes."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    out = json.loads(json.dumps(steps))
    for s, l in zip(out, d.get("steps") or []):
        to = s.get("to")
        if s.get("do") == "drag" and isinstance(to, dict) and "doc_tab" in to and "edge" in to and l.get("dragPx"):
            del to["edge"]
    return out if out != steps else None


def assembly_points_as_live(steps, live):
    """A drag between sketch points in an assembly (live2's boxes beside the parts, hm1224-asm-box3): there is no sketch to
    place them in, so ours drags between live's pixels (`dragPx`). None when nothing changes."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    out = json.loads(json.dumps(steps))
    for s, l in zip(out, d.get("steps") or []):
        ends = [s.get("from"), s.get("to")] if s.get("do") == "drag" else []
        px = l.get("dragPx") or []
        if len(px) < 2 or not (l.get("state") or {}).get("assembly") or not all(isinstance(e, dict) and "sketch_point" in e for e in ends):
            continue
        s["from"], s["to"] = ({"px": p[:2]} for p in px[:2])
    return out if out != steps else None


def triad_as_live(steps, live):
    """The assembly's move triad where live's recorder pressed it: it aims from where the triad stood when it opened, so
    after a turn its press may miss the ring or take it elsewhere (hm1224-asm-triad3 s54, -triad5 s13, -triaddrag s88).
    Ours goes to live's pixels (`at`, `dragPx`), not to where its own handle stands. A right-click keeps its own handle: the
    recording rounds the pixel, and live's pointer between two pixels lit the menu's last row (asm-triad-axis-menu). None
    when nothing changes."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    out = json.loads(json.dumps(steps))
    for s, l in zip(out, d.get("steps") or []):
        if s.get("do") == "rclick" or s.get("do") != (l.get("do") or {}).get("do") or not (l.get("state") or {}).get("assembly"):
            continue
        keys, px = (("from", "to"), l.get("dragPx") or []) if s.get("do") == "drag" else (("on",), [l.get("at")])
        if "triad" not in (s.get(keys[0]) or {}) or len(px) < len(keys) or not all(isinstance(p, list) and len(p) >= 2 for p in px):
            continue
        for k, p in zip(keys, px):
            s[k] = {"px": p[:2]}
            s.pop("ours_" + k, None)
    return out if out != steps else None


def held_pixels_as_live(steps, live):
    """A hover at a window pixel while a part's drag is held (hm1226-cylhold): ours holds the part up to a pixel from
    live's pixel, and a pin near its farthest reach turns 5 degrees in one. Ours goes as many whole pixels from its own
    press as live's went from live's (`dragPx`). None when nothing changes."""
    try:
        d = json.loads(Path(live).read_text())
    except (OSError, ValueError, TypeError):
        return None
    out = json.loads(json.dumps(steps))
    press = None
    for s, l in zip(out, d.get("steps") or []):
        px = (s.get("on") or {}).get("px") if s.get("do") == "hover" else None
        if s.get("do") == "drag":
            held = s.get("hold") and "instance" in (s.get("from") or {})
            press = (l.get("dragPx") or [None])[0] if held else None
        elif s.get("do") == "release":
            press = None
        elif press and px:
            s.pop("on")
            s.update({"do": "move", "rel_px": [math.floor(a) - math.floor(b) for a, b in zip(px, press[:2])]})
    return out if out != steps else None


def steps_as_live(steps, live):
    """A scenario's steps as its take (`live`, a file) recorded them, each rewrite over the last. None when none changes."""
    out = None
    for rewrite in (select_other_rows_as_live, popup_buttons_as_live, insert_view_as_live, opened_values_as_live, small_scripts_as_live, acting_scripts_as_live, hover_rests_as_live, tab_drops_as_live, assembly_points_as_live, triad_as_live, held_pixels_as_live):
        out = rewrite(out or steps, live) or out
    return out


def start_config(data, live):
    """The app's config files a scenario starts with: its own `config_files`, and Show constraints as its take (`live`, a
    file) found it. Unticked where live's was ticked, ours clicks it, and the way back from the dialog wakes the part's
    edges it crosses (hs442-presel-line-dim-toolbar s15: a line PERPENDICULAR to one, live's HORIZONTAL)."""
    files = dict(data.get("config_files") or {})
    try:
        steps = json.loads(Path(live).read_text())["steps"] if live else []
    except (OSError, ValueError, KeyError):
        steps = []
    for s in steps:
        on = (s.get("do") or {}).get("on")
        if isinstance(on, dict) and on.get("checkbox") == "Show constraints":
            if isinstance(s.get("checked_before"), bool):
                files["sketch-options.json"] = {"show_constraints": s["checked_before"], **files.get("sketch-options.json", {})}
            break
    return files


def run_one(app, scenario, out, display, timeout, height=None, live=None):
    global PLAYING
    # `--all` plays takes without a recording too, at the runner's own pace and places.
    live = live if live and Path(live).exists() else None
    data = json.loads(Path(scenario).read_text())
    steps, unplayed = steps_played(data.get("steps"), live)
    if unplayed:
        out.unlink(missing_ok=True)
        return f"NOT PLAYED, {unplayed}"
    asked, (steps, of) = steps, unfolded(steps)
    env = dict(os.environ, NOSHAPE_UI_PLAYER=str(PLAYER))
    if height:
        env["NOSHAPE_UI_WINDOW_HEIGHT"] = str(height)
    env.update(take_layout(recorded_canvas_width(live) if live else None, height))
    at, exact, rounded = live_clicks(live) if live else (None, None, False)
    if rounded:
        env["NOSHAPE_UI_SKETCH_POINTS_ROUND"] = "1"
    if live and live_walks_paths(live):
        env["NOSHAPE_UI_PATH_STEP_PX"] = "10"
    start = live_pointer_from(live) if live else None
    if start and any(start):
        env["NOSHAPE_UI_LIVE_FROM"] = json.dumps(start)
    jumps = live_jumps(live) if live else []
    if any(jumps):
        env["NOSHAPE_UI_LIVE_JUMP"] = json.dumps(jumps)
    if at and any(at):
        env["NOSHAPE_UI_LIVE_AT"] = json.dumps(at)
    if exact and any(exact):
        env["NOSHAPE_UI_LIVE_EXACT"] = json.dumps(exact)
    move_ms = live_move_times(live) if live else []
    if any(move_ms):
        env["NOSHAPE_UI_LIVE_MOVE_MS"] = json.dumps(move_ms)
    rests = live_press_rests(live) if live else []
    if any(r is not None for r in rests):
        env["NOSHAPE_UI_LIVE_PRESS_MS"] = json.dumps(rests)
    config = tempfile.mkdtemp(prefix="noshape-uip-config-")
    if len(steps) != len(asked):
        for k in [k for k in env if k.startswith("NOSHAPE_UI_LIVE_")]:
            env[k] = json.dumps(unfolded_list(json.loads(env[k]), of))
    # Linux caps one variable at 128 KB: a long take's list goes in a file the app reads (`@<file>`).
    for k, v in list(env.items()):
        if k.startswith("NOSHAPE_UI_LIVE_") and len(v) > 100_000:
            Path(config, k).write_text(v)
            env[k] = "@" + str(Path(config, k))
    seed = dict(json.loads(Path(scenario).read_text()).get("remembered") or {})
    export = remembered_export(seed.pop("export", None) or {})
    if export:
        Path(config, "export_solid.json").write_text(json.dumps(export))
    if seed:
        Path(config, "feature_settings.json").write_text(json.dumps(remembered_settings(seed)))
        env["NOSHAPE_UI_REMEMBERED"] = "1"
    # Other choices live's account remembers, as the app's own config files (README "config_files").
    for name, content in start_config(data, live).items():
        Path(config, name).write_text(json.dumps(content))
    script = scenario
    if steps != data.get("steps"):
        script = Path(config, Path(scenario).name)
        script.write_text(json.dumps(dict(data, steps=steps)))
        env.setdefault("NOSHAPE_UI_STARTS", str(Path(scenario).with_name("starts.json")))
    env.update({
        "NOSHAPE_UI_SCRIPT": str(script),
        "NOSHAPE_UI_STATE_OUT": str(out),
        "NOSHAPE_CONFIG_DIR": config,
        # The documents page's "Owned by me" (a page start's documents; new documents), never the user's.
        "NOSHAPE_DOCUMENTS_DIR": str(Path(config, "documents")),
        "NOSHAPE_NO_NATIVE_DIALOGS": "1",
        # A release older than the newest would download it into the scratch folder (513 MB) while it plays.
        "NOSHAPE_NO_UPDATES": "1",
        "DISPLAY": display,
    })
    if out.exists():
        out.unlink()
    # The app's log goes to a file, never a pipe read at the end: a full pipe (16 KB at first on macOS) stops the app.
    log = open(Path(config, "stderr.log"), "w+", encoding="utf-8", errors="replace")
    proc = spawn_app([app], env=env, stdout=subprocess.DEVNULL, stderr=log)
    # Past the scenario's own waits, as the app's watchdog.
    steps = []
    try:
        steps = [x for x in json.loads(Path(scenario).read_text()).get("steps", []) if isinstance(x, dict)]
        timeout += sum(x.get("ms", 0) for x in steps) / 1000 + 3 * len(steps)
    except (OSError, ValueError, AttributeError):
        pass
    PLAYING = (Path(scenario).stem, log.name, len(steps))
    t = time.time()
    while proc.poll() is None and time.time() - t < timeout:
        # Focus it until its first frames are up (a window not mapped yet ignores it).
        if display and time.time() - t < 6:
            # The window by its pid, else by its title (one app per display).
            w = subprocess.run(["xdotool", "search", "--pid", str(proc.pid), "--name", "noshape"], env=env, capture_output=True, text=True).stdout.split()
            w = w or subprocess.run(["xdotool", "search", "--onlyvisible", "--name", "noshape"], env=env, capture_output=True, text=True).stdout.split()
            if w:
                subprocess.run(["xdotool", "windowfocus", w[-1]], env=env, capture_output=True)
        time.sleep(0.2)
    timed_out = proc.poll() is None
    if timed_out:
        proc.kill()
        proc.wait()
    APPS.discard(proc)
    PLAYING = None
    log.seek(0)
    err = log.read()
    log.close()
    if timed_out:
        if os.environ.get("NOSHAPE_UIP_LOGS"):
            Path(str(out) + ".stderr").write_text(err)
        return f"stopped at the time limit ({timeout:.0f} s), {step_reached(log.name, len(steps))}"
    # NOSHAPE_UIP_LOGS=1: the app's own log (its UI-SCRIPT lines: where each step clicked) beside the recording.
    # With NOSHAPE_UIP_DUMP=1 too, a UI-DUMP line per pointer step: the glyph tiles, the glyph and margin under the
    # resting pointer, the sketch hover, selection and inference, before the press (what a click will pick).
    if os.environ.get("NOSHAPE_UIP_LOGS"):
        Path(str(out) + ".stderr").write_text(err)
    if not out.exists():
        lines = err.splitlines()
        # A panic first, with its message (the line after "panicked at"), then why the script failed, then the steps that ran.
        why = [" ".join(lines[i:i + 2]) for i, l in enumerate(lines) if "panicked" in l][:1] + [l for l in lines if "UI-SCRIPT FAIL" in l]
        return "no recording: " + " | ".join(why + [l for l in lines if "UI-SCRIPT" in l and "UI-SCRIPT FAIL" not in l])[:600]
    try:
        ours = json.loads(out.read_text())
        if len(of) != len(asked):
            ours = folded(ours, asked, of, os.environ.get("NOSHAPE_UI_SHOTS"))
        out.write_text(json.dumps(dict(ours, player=PLAYER)))
    except (OSError, ValueError) as e:
        return f"no recording: {e}"
    return None


# Live's recorder reads a selection field's invalid state (behaviours "psui (2144)") in its recordings from 2026-11-06
# 10:52 on; before, it always read "ok", so older recordings don't say.
QUERY_STATE_SINCE = "2026-11-06T10:50"


# Live's recorder reads the Section view panel and the appearance editor as dialogs in its recordings from 2026-11-06
# 15:20 on; before, they were no dialog, so ours isn't compared against those.
PANEL_DIALOGS_SINCE = "2026-11-06T15:00"


def is_panel_dialog(d):
    t = (d or {}).get("title") if isinstance(d, dict) else None
    return t in ("Section view", "Appearance") or bool(re.match(r"Face appearance \d+$", str(t or "")))


# Live's recorder reads Select other and the Folder name popover as panels in its recordings from 2026-11-12 on (the
# live2 recorder); before, they were no dialog.
POPOVER_PANELS_SINCE = "2026-11-12T00:00"


def is_popover_panel(d):
    return isinstance(d, dict) and d.get("kind") == "panel" and d.get("title") in ("Select other", "Folder name")


# Live's runtime of 12-11 19:2x reads an empty selection field the feature asks for as an error, Sketch plane
# included (live empty-query-1211, psui e0f0ac6e01); before, "ok".
EMPTY_QUERY_ERROR_SINCE = "2026-12-11T19:20"


def forget_old_query_states(live):
    """Drop the selection fields' `state` from a recording made before live's recorder could read it, and an empty
    one's from a recording made before live read it as an error."""
    recorded = str(live.get("recorded", ""))
    if recorded >= EMPTY_QUERY_ERROR_SINCE:
        return live
    for step in [{"state": live.get("start")}] + live.get("steps", []):
        for d in [(step.get("state") or {}).get("dialog")] + list((step.get("state") or {}).get("dialogs") or []):
            for f in (d or {}).get("fields", []) if isinstance(d, dict) else []:
                # (An array's box too: live ui-parity loft-dialog's Profiles read "ok" then.)
                old = recorded < QUERY_STATE_SINCE and f.get("kind") in ("query", "other") if isinstance(f, dict) else False
                empty = isinstance(f, dict) and f.get("kind") == "query" and not f.get("items")
                if old or empty:
                    f.pop("state", None)
    return live


# Live's recorder reads an assembly's instances from the page in its recordings from live2 2026-11-28.5 on
# (HANDOFF-live): the Instances list's rows (a collapsed Replicate's copies aren't, asm26-replicate-timed s10) and the
# viewer's transforms (as drawn: a mate dialog's preview); before, all of them over REST. Ours gives the REST transform
# as `restTransform` where it differs.
PAGE_TRANSFORMS_SINCE = (2026, 11, 28, 5)
# From 2026-12-03.1 (live batch 133) it also reads a Replicate's or pattern's copies, which have no rows, from the viewer.
PATTERN_COPIES_SINCE = (2026, 12, 3, 1)
PATTERN_ROW = re.compile(r"^(Replicate|Linear pattern|Circular pattern|Curve pattern|Pattern) \d+$")


def recorder_version(live):
    m = re.search(r"live2 (\d+)-(\d+)-(\d+)\.(\d+)", str((live.get("app") or {}).get("recorder", "")))
    return tuple(int(x) for x in m.groups()) if m else (0,)


# Live's recorders up to 2026-11-28 read an open submenu as the list; from live2 11-29 on (12-03 the first take with
# one) they read the menu it hangs from, its row lit (DECISIONS e67545864e). Ours gives both: the menu as `list`, the
# open submenu as its `submenu`.
TOP_MENU_SINCE = (2026, 11, 29, 0)


def submenu_as_read(a, b, top_menu):
    """Ours' list as the take's recorder read it: the open submenu for an older take, else the menu (its `submenu` kept
    only where live's list has one too)."""
    bl = (b or {}).get("list")
    if not isinstance(bl, dict) or "submenu" not in bl:
        return b
    b = dict(b)
    if not top_menu:
        # (A drawing's submenu is the drawing's too: `recorder_form` drops it for a recorder that read no drawing menus.)
        sub = bl["submenu"]
        b["list"] = dict(sub, drawing=True) if bl.get("drawing") and isinstance(sub, dict) else sub
    elif not (isinstance((a or {}).get("list"), dict) and "submenu" in a["list"]):
        b["list"] = {k: v for k, v in bl.items() if k != "submenu"}
    return b


def transforms_as_read(live, ours):
    """Ours' instance transforms as the take's recorder read them."""
    page = recorder_version(live) >= PAGE_TRANSFORMS_SINCE
    copies = recorder_version(live) >= PATTERN_COPIES_SINCE
    start = ours.get("start") if isinstance(ours.get("start"), dict) else {}
    for st in [start.get("state", start)] + [s.get("state") for s in ours.get("steps") or []]:
        asm = st.get("assembly") if isinstance(st, dict) else None
        if not isinstance(asm, dict):
            continue
        for i in asm.get("instances") or []:
            rest = i.pop("restTransform", None) if isinstance(i, dict) else None
            if rest is not None and not page:
                i["transform"] = rest
        rows = {r.get("name") for r in ((st.get("features") or {}).get("rows") or []) if isinstance(r, dict)}
        if copies and any(PATTERN_ROW.match(str(r)) for r in rows):
            continue
        if page and rows and isinstance(asm.get("instances"), list):
            asm["instances"] = [i for i in asm["instances"] if not isinstance(i, dict) or i.get("name") in rows]
    return ours


def select_kept_steps(steps):
    """Live's steps from a native select's pick through the waits and shots after it, where its focus stayed put: live's
    runner sets the option without a click, which focuses the select (ours reads "none"; app44-appearance s17)."""
    kept_at, before, kept = set(), None, False
    for st in steps:
        do = st.get("do") or {}
        on = do.get("on") if isinstance(do.get("on"), dict) else {}
        focus = (st.get("state") or {}).get("focus")
        if do.get("do") == "click" and on.get("dropdown") and "pick" in on:
            kept = focus == before and isinstance(focus, dict) and focus.get("kind") == "field"
        elif do.get("do") not in ("wait", "shot"):
            kept = False
        if kept:
            kept_at.add(f"step {st.get('step')}")
        before = focus
    return kept_at


def import_units_as_read(live, ours):
    """Ours without the Import dialog's Units select where live's recorder skipped it (on the page, its text says
    "Units", but not among its fields: import24-stl-* 11-29; imp44-stl-inch 11-30 reads it, behaviours G35b)."""
    for lst, ost in zip(live.get("steps") or [], ours.get("steps") or []):
        ld = (lst.get("state") or {}).get("dialog") if isinstance(lst, dict) else None
        od = (ost.get("state") or {}).get("dialog") if isinstance(ost, dict) else None
        if not (isinstance(ld, dict) and isinstance(od, dict) and ld.get("title") == "Import to Onshape" and od.get("title") in ("Import to Onshape", "Import to Noshape")):
            continue
        if "Units" in str(ld.get("text", "")) and not any(isinstance(f, dict) and f.get("label") == "Units" for f in ld.get("fields") or []):
            od["fields"] = [f for f in od.get("fields") or [] if not (isinstance(f, dict) and f.get("label") == "Units")]
    return ours


def same_position(path, k, a, b):
    """A drawing view's or annotation's sheet position (live2 11-12, sheet mm): equal within 2 mm, compared where both
    sides have one."""
    if k != "position" or not path.startswith(".drawing"):
        return False
    pa, pb = a[k], b[k]
    return pa is None or pb is None or (len(pa) == len(pb) and all(abs(x - y) <= 2.0 for x, y in zip(pa, pb)))


GEOMETRY_TOL_MM = 0.01


# Live records an offset spline (a slot's sides, an Offset) as the control points of Parasolid's cubic B-spline, ~40 of
# them, without knots; ours records the fit points it puts on the exact offset, and its `curve` (a ~1 um tessellation).
# The two are compared as curves, both ways. Live's is the even cubic of its points: over 30 recorded copies at most
# 0.030 mm off the exact offset, where the control points themselves lie up to 0.2 mm off it in a tight bend.
SPLINE_CURVE_TOL_MM = 0.04


def clamped_cubic(poles):
    """Points along the cubic B-spline of 2-D control points with even knots and clamped ends (de Boor)."""
    spans = len(poles) - 3
    if spans < 1:
        return poles
    knots = [0.0] * 3 + [float(i) for i in range(spans + 1)] + [float(spans)] * 3
    out = []
    for i in range(4 * spans + 1):
        u = i / 4
        k = min(int(u), spans - 1) + 3
        d = [poles[j] for j in range(k - 3, k + 1)]
        for r in range(1, 4):
            for j in range(3, r - 1, -1):
                w = (u - knots[j + k - 3]) / (knots[j + 1 + k - r] - knots[j + k - 3])
                d[j] = [(1 - w) * d[j - 1][c] + w * d[j][c] for c in (0, 1)]
        out.append(d[3])
    return out


def same_spline_curve(x, y):
    """Two records of one offset spline: the same ends, and each within SPLINE_CURVE_TOL_MM of the other's curve
    (ours' `curve`, the cubic of live's control points)."""
    ours, live = (x, y) if "curve" in x else (y, x)
    curve, poles = ours.get("curve"), live.get("points")
    if "spline" not in str(x.get("kind")) or not curve or not poles or len(curve) < 2 or len(poles) < 2:
        return False
    if any(math.dist(ours["points"][i], poles[i]) > GEOMETRY_TOL_MM for i in (0, -1)):
        return False

    def off(q, poly):
        best = math.inf
        for a, b in zip(poly, poly[1:]):
            ax, ay = b[0] - a[0], b[1] - a[1]
            ll = ax * ax + ay * ay
            t = max(0.0, min(1.0, ((q[0] - a[0]) * ax + (q[1] - a[1]) * ay) / ll)) if ll else 0.0
            best = min(best, math.dist(q, (a[0] + t * ax, a[1] + t * ay)))
        return best

    cubic = clamped_cubic(poles)
    return all(off(q, curve) <= SPLINE_CURVE_TOL_MM for q in cubic) and all(off(q, cubic) <= SPLINE_CURVE_TOL_MM for q in curve)


def near_geometry(x, y):
    """The same entity, each number within GEOMETRY_TOL_MM; what only one side records isn't compared."""
    if isinstance(x, dict) and isinstance(y, dict):
        if x.get("kind") == y.get("kind") and len(x.get("points") or []) != len(y.get("points") or []):
            return same_spline_curve(x, y)
        same = all(near_geometry(x[i], y[i]) for i in x if i in y) and x.get("kind") == y.get("kind")
        # Two fits of one offset may have as many points by chance (a drawn spline's record has its `derivatives`).
        fits = len(x.get("points") or []) > 3 and "derivatives" not in x and "derivatives" not in y
        return same or (fits and same_spline_curve(x, y))
    if isinstance(x, list) and isinstance(y, list):
        return len(x) == len(y) and all(near_geometry(i, j) for i, j in zip(x, y))
    if isinstance(x, (int, float)) and isinstance(y, (int, float)) and not isinstance(x, bool):
        return abs(x - y) <= GEOMETRY_TOL_MM
    return x == y


def is_geometry(path, k, a, b):
    return path == ".sketch" and k == "geometry" and isinstance(a[k], list) and isinstance(b[k], list)


def geometry_differences(path, a, b):
    """A sketch's entity geometry (UIS-STATE-GEOMETRY, sketch mm), compared in any order: the entities without a partner,
    each beside the nearest one left of its kind, as first_difference's (path, live, ours) of the first number apart."""
    rest, alone = list(b), []
    for i, x in enumerate(a):
        j = next((j for j, y in enumerate(rest) if near_geometry(x, y)), None)
        if j is None:
            alone.append((i, x))
        else:
            del rest[j]

    def far(x, y):
        p, q = x.get("points") or [], y.get("points") or []
        return sum(math.dist(i, j) for i, j in zip(p, q)) + abs((x.get("radius") or 0) - (y.get("radius") or 0))

    def number_apart(path, x, y):
        if isinstance(x, dict) and isinstance(y, dict):
            return next((d for d in (number_apart(f"{path}.{k}", x[k], y[k]) for k in x if k in y) if d), None)
        if isinstance(x, list) and isinstance(y, list) and x and y:
            both = range(len(x)) if len(x) == len(y) else (0, -1)
            apart = next((d for d in (number_apart(f"{path}[{i}]", x[i], y[i]) for i in both) if d), None)
            return apart or (None if len(x) == len(y) else (path, f"{len(x)} points", f"{len(y)} points"))
        return None if near_geometry(x, y) else (path, x, y)

    out = []
    for i, x in alone:
        same_kind = [y for y in rest if isinstance(x, dict) and isinstance(y, dict) and x.get("kind") == y.get("kind")]
        y = min(same_kind, key=lambda y: far(x, y), default=None)
        if y is not None:
            rest.remove(y)
        out.append(number_apart(f"{path}[{i}]", x, y))
    return out + [(f"{path}.length", len(a), len(b))] * (len(a) != len(b))


def first_difference(a, b, path=""):
    """The first key path where `a` (live) and `b` (ours) differ, with both values. Keys only one side records
    (a side's debugging aids) are not compared; the selection compares its count only until both record kind and owner."""
    if isinstance(a, dict) and isinstance(b, dict):
        for k in a:
            if k not in b:
                continue
            # Create Drawing's name field: live's recorder reads it from 11-08 on (older recordings list no fields).
            if path == ".dialog" and k == "fields" and a.get("title") == "Create Drawing: New drawing name" and a[k] == []:
                continue
            # Live's recorder couldn't read the sketch (`"error": "sketch model not reached"`, before a plane is picked).
            if path == ".sketch" and a.get("error") and k in ("entities", "constraints", "dimensions", "geometry"):
                continue
            if path == ".selection" and k == "items" and not all("owner" in i and i.get("kind") for i in (a[k] or [])):
                continue
            # A flip button has no label of its own (live records its icon's name).
            if k == "label" and a.get("kind") == "toggle":
                continue
            if same_position(path, k, a, b):
                continue
            if is_geometry(path, k, a, b):
                d = next(iter(geometry_differences(f"{path}.{k}", a[k], b[k])), None)
                if d:
                    return d
                continue
            d = first_difference(a[k], b[k], f"{path}.{k}")
            if d:
                return d
        return None
    if isinstance(a, list) and isinstance(b, list):
        for i, (x, y) in enumerate(zip(a, b)):
            d = first_difference(x, y, f"{path}[{i}]")
            if d:
                return d
        if len(a) != len(b):
            return (f"{path}.length", len(a), len(b))
        return None
    return None if a == b else (path, a, b)


def all_differences(a, b, path=""):
    """Every key path where `a` (live) and `b` (ours) differ (the rules of first_difference)."""
    if isinstance(a, dict) and isinstance(b, dict):
        out = []
        for k in a:
            if k not in b or (path == ".selection" and k == "items" and not all("owner" in i and i.get("kind") for i in (a[k] or []))):
                continue
            if k == "label" and a.get("kind") == "toggle":
                continue
            if same_position(path, k, a, b):
                continue
            if is_geometry(path, k, a, b):
                out += geometry_differences(f"{path}.{k}", a[k], b[k])
                continue
            out += all_differences(a[k], b[k], f"{path}.{k}")
        return out
    if isinstance(a, list) and isinstance(b, list):
        out = [d for i, (x, y) in enumerate(zip(a, b)) for d in all_differences(x, y, f"{path}[{i}]")]
        return out + ([(f"{path}.length", len(a), len(b))] if len(a) != len(b) else [])
    return [] if a == b else [(path, a, b)]


# Cloud features noshape leaves out (AGENTS.md: comments, sharing…): not compared in live's menus.
# Live's info bubbles hide by themselves after ≈4.4 s (live TOAST-AUTOHIDE; app workspace.rs).
TOAST_MS = 4400
INPUT_BUTTONS = {"Apply", "Cancel", "Save", "OK"}

# Tooltips live draws as an element's native `title` (the OS's tooltip, which its recorder can't read): ours' is read as
# none while live's is (dom/panel-versions-history.txt: a history row's tip="Open version V1").
# The merge dialog's ⓘ too (live2 ver-merge-drawing-info: hovered, read as none).
NATIVE_TITLE_TOOLTIPS = re.compile(r"^(Open (version|workspace) |For this tab type, edits from separate branches cannot be merged\.$)")
CLOUD_ONLY = {"View support tickets", "App Store dev portal", "Sign out", "Add comment", "Copy link", "Share…", "Transfer ownership…", "Applications", "Create CAM Studio", "Create PCB Studio",
              "Create Render Studio", "Create tutorial…", "Explore Onshape", "What's new", "Forums", "Report a bug",
              "Import from", "Create task…"}
# Rows live showed for a while and no longer has (live 2336: the + menu's "Create table" only in its 05:00–06:20
# recordings, in no document since).
# After live's last Free-plan take (2026-11-13 19:30; its first Professional reading 2026-11-14 02:13, live2). Free
# takes list Release management's rows with an Upgrade badge in every menu; a Professional company shows them only
# with managed workflows on (ours by default off): those rows aren't compared in Free takes.
LIVE_PROFESSIONAL_FROM = "2026-11-13T19:31:00Z"
FREE_PLAN_ROWS = {"Release…", "Releases", "Revision history", "Revision history…"}
# A drawing tab's Change to version… showed with only Start before the account went Professional (11-05 to 11-13
# takes on block-drawing, doc-tab-menu-change-to-version at 19:28); since, only in a document with a version (live
# REQUESTS studios 17:02 (e), drw-export-formats 11-21). Ours is the Professional one.
FREE_PLAN_ROWS |= {"Change to version…"}


# Live's recorder reads a drawing's open part picker (Select a part or assembly) as a feature dialog since 11-14;
# before, the panel beside it (ours keeps that reading in the picker's `panel`).
PICKER_READ_SINCE = "2026-11-14T00:00:00Z"


def picker_as_read(state, since):
    """Ours with the drawing picker's dialog as the take's recorder read it."""
    dlg = (state or {}).get("dialog")
    if isinstance(dlg, dict) and "panel" in dlg:
        state["dialog"] = {k: v for k, v in dlg.items() if k != "panel"} if since else dlg["panel"]
    return state


UNIT_NAMES = {"Centimeter", "Foot", "Inch", "Meter", "Millimeter", "Yard"}


def export_fields_by_label(state):
    """The Export modal's fields by label, once each, on both sides: live's recorder reads them in page order, which
    puts STL's own fields before File name (in "Export 2 Parts" too) and lists a mesh format's Resolution twice (export-format-stl, -3mf). The
    same for Export as DXF/DWG, whose units list the 11-10 recorder reads first and labels "Use workspace units" after
    the checkbox above it (face-rclick-export-dxf; the 11-06 one, sketch-row-menu-export-dxf: in order, "Units")."""
    d = (state or {}).get("dialog")
    if isinstance(d, dict) and (d.get("title") in ("Export", "Export as DXF/DWG") or re.fullmatch(r"Export \d+ Parts", str(d.get("title")))) and isinstance(d.get("fields"), list) and all(isinstance(f, dict) for f in d["fields"]):
        seen = []
        for f in d["fields"]:
            # Live reads a checkbox's label with the link beside it ("Apply export rules to contents View export rules").
            if isinstance(f.get("label"), str) and f["label"].endswith(" View export rules"):
                f = {**f, "label": f["label"][: -len(" View export rules")]}
            if d["title"] == "Export as DXF/DWG" and f.get("kind") == "select" and f.get("value") in UNIT_NAMES:
                f = {**f, "label": "Units"}
            if f not in seen:
                seen.append(f)
        d["fields"] = sorted(seen, key=lambda f: str(f.get("label")))
    return state


def without_free_plan_rows(state):
    """`state` with Release management's menu rows dropped (a Free-plan take's and ours)."""
    lst = (state or {}).get("list")
    if isinstance(lst, dict) and any(r in FREE_PLAN_ROWS for r in lst.get("rows") or []):
        rows = lst["rows"]
        hl = lst.get("highlighted")
        hl_row = rows[hl] if isinstance(hl, int) and 0 <= hl < len(rows) else None
        lst["rows"] = [r for r in rows if r not in FREE_PLAN_ROWS]
        lst["highlighted"] = kept_index(rows, hl, FREE_PLAN_ROWS, lst["rows"], hl_row)
        if isinstance(lst.get("disabled"), list):
            kept = [i for i, r in enumerate(rows) if r not in FREE_PLAN_ROWS]
            lst["disabled"] = [kept.index(i) for i in lst["disabled"] if i in kept]
    return state

# A drawing tab's Change to version… needed a version (or another document's) until live's November release; since
# (by 12-07, tm446-tab-menu-empty-then-view) it shows once the drawing references a studio, with only Start. Older
# takes on a drawing with views that lack it don't hold our row against us.
CHANGE_TO_VERSION_ON_VIEWS_SINCE = "2026-11-28T00:00"


def old_drawing_menu_without_change_to_version(a, b, recorded):
    """Ours without Change to version… where live's take predates its showing on any drawing with views and lacks it."""
    la, lb = (a or {}).get("list"), (b or {}).get("list")
    if str(recorded or "9") >= CHANGE_TO_VERSION_ON_VIEWS_SINCE or not isinstance(la, dict) or not isinstance(lb, dict):
        return b
    row = "Change to version\u2026"
    rows = lb.get("rows")
    if not isinstance(rows, list) or row not in rows or row in (la.get("rows") or []):
        return b
    kept = [r for r in rows if r != row]
    hl = lb.get("highlighted")
    hl_row = rows[hl] if isinstance(hl, int) and 0 <= hl < len(rows) else None
    nl = dict(lb, rows=kept, highlighted=kept_index(rows, hl, {row}, kept, hl_row) if hl is not None else None)
    if isinstance(lb.get("disabled"), list):
        idx = [i for i, r in enumerate(rows) if r != row]
        nl["disabled"] = [idx.index(i) for i in lb["disabled"] if i in idx]
    return dict(b, list=nl)


LIVE_TRANSIENT_ROWS = {"Create table"}
# Rows of live's Professional plan (the research account since 2026-11-14): ours always has them (offline, no plan);
# older takes, recorded on the free plan, don't.
PRO_SINCE = "2026-11-14T00:00"
PRO_ROWS = {"Where used…"}


def live_annotation_text(t):
    """An annotation's text in live's drawing data in ours' terms: DXF's %%c is ⌀ (live drw-hole-callout-palette:
    "3X %%c.197"), and a fit's MTEXT codes go (live2 drw-hcallout-fit: "\\A1;3X %%c.197\\S^;", its alignment and an
    empty stacked fit)."""
    return re.sub(r"\\A\d+;|\\S[^;]*;", "", t.replace("%%c", "⌀"))


# Live's brand in text ours names Noshape (AGENTS.md: no Onshape brand marks; TICKETS BRAND-IN-UI-TEXT, prefs line).
LIVE_BRAND = [
    ("your Onshape documents", "your Noshape documents"),
    ("within Onshape on your behalf", "within Noshape on your behalf"),
    ("Onshape does not warrant", "Noshape does not warrant"),
    ("color scheme for Onshape featuring", "color scheme for Noshape featuring"),
    ("Onshape (default)", "Noshape (default)"),
    ("Onshape (Standard)", "Noshape (Standard)"),
    ("Onshape Material Library", "Noshape Material Library"),
    ("Onshape Default BOM", "Noshape Default BOM"),
    ("Onshape Version", "Noshape Version"),
    ("Onshape Workspace", "Noshape Workspace"),
    ("Onshape Default revision table", "Noshape Default revision table"),
    ("Onshape default", "Noshape default"),
    ("Onshape controlled", "Noshape controlled"),
    ("Show Onshape drawing templates", "Show Noshape drawing templates"),
    ("Import to Onshape", "Import to Noshape"),
    ("Onshape images", "Noshape images"),
    ("Onshape form tools", "Noshape form tools"),
    ("Onshape form library", "Noshape form library"),
    ("Onshape sheet metal forms", "Noshape sheet metal forms"),
    ("Onshape frame profiles", "Noshape frame profiles"),
]


def own_words():
    """Explanations we word ourselves: live's text, then ours (own_words.tsv)."""
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "own_words.tsv"), encoding="utf-8") as f:
        return [tuple(line.rstrip("\n").split("\t")) for line in f]


OWN_WORDS = own_words()


# Live's brand as a whole string (Create Drawing's template source "Onshape").
LIVE_BRAND_WHOLE = {"Onshape": "Noshape"}


def noshape_names(x):
    """`x` with live's brand phrases in ours' words (`LIVE_BRAND`, `LIVE_BRAND_WHOLE`), in every string."""
    if isinstance(x, str):
        if x in LIVE_BRAND_WHOLE:
            return LIVE_BRAND_WHOLE[x]
        if len(x) >= 40:
            # The recorder cuts a control's text: ours is cut at the same length.
            x = next((new[: len(x)] for old, new in OWN_WORDS if old.startswith(x)), x)
        for a, b in LIVE_BRAND + OWN_WORDS:
            x = x.replace(a, b)
        return x
    if isinstance(x, list):
        return [noshape_names(v) for v in x]
    if isinstance(x, dict):
        return {k: noshape_names(v) for k, v in x.items()}
    return x


def section_tabs_as_now(dialog):
    """A Section view dialog of a take from before live's change of 12-12 (sv1212): its Exclude | Include tabs are the
    unlabelled select under "Section planes" now, on the new Standard | Intersection's first tab."""
    tabs, fields = dialog.get("tabs"), dialog.get("fields")
    if dialog.get("title") != "Section view" or not isinstance(tabs, list) or [t.get("label") for t in tabs] != ["Exclude", "Include"] or not isinstance(fields, list):
        return
    chosen = next((t["label"] for t in tabs if t.get("selected")), "Exclude")
    dialog["tabs"] = [{"label": "Standard", "selected": True}, {"label": "Intersection", "selected": False}]
    at = next((i + 1 for i, x in enumerate(fields) if x.get("label") == "Section planes"), 0)
    fields.insert(at, {"label": None, "kind": "enum", "text": chosen, "state": "ok"})


def lost_plane_click(steps):
    """The steps from a click on a default plane that live lost (its Sketch dialog still asks for the plane; 11 of 254
    such clicks, all in hm1225-levelpull and hm1226-tieend) to the click that picks it."""
    def asks(state):
        dialog = (state or {}).get("dialog") or {}
        fields = dialog.get("fields") or [{}]
        return str(dialog.get("title", "")).startswith("Sketch") and fields[0].get("label") == "Sketch plane" and not fields[0].get("items")
    lost, on = set(), False
    for s in steps:
        do = s.get("do") if isinstance(s.get("do"), dict) else {}
        if do.get("do") == "click" and isinstance(do.get("on"), dict) and do["on"].get("plane"):
            on = asks(s.get("state"))
        elif s.get("state") and not asks(s["state"]):
            on = False
        if on:
            lost.add(f"step {s.get('step')}")
    return lost


def without_close(message):
    """Live's notices without the text of each one's close button."""
    return " / ".join(m.strip().removesuffix("× Close").strip() for m in message.split(" / "))


# Live's runner works in a copy of a start's assembly with its own configuration ("start three cfg Copy 1", its drawing
# "start three cfg Copy 1 Drawing 1"); ours has the start's own name.
CFG_COPY = re.compile(r"\b(start[ \u00a0][\w-]+[ \u00a0]cfg)(?:[ \u00a0]Copy[ \u00a0]\d+)+", re.I)


def uncopied_names(value):
    if isinstance(value, str):
        return CFG_COPY.sub(r"\1", value)
    if isinstance(value, list):
        return [uncopied_names(v) for v in value]
    if isinstance(value, dict):
        return {k: uncopied_names(v) for k, v in value.items()}
    return value


def normalize_live(state):
    """Live's state in the agreed form: cloud-only menu rows dropped, no highlighted row as null (live: -1)."""
    if isinstance(state, dict):
        state.update(uncopied_names(noshape_names(state)))
        if isinstance(state.get("dialog"), dict):
            section_tabs_as_now(state["dialog"])
    # A focused checkbox: the DOM gives its value "on" and no selection; it has no text.
    focus = (state or {}).get("focus")
    # (A checkbox's value attribute: "on" by default, IGES compatibility mode's "individual".)
    if isinstance(focus, dict) and focus.get("text") in ("on", "individual") and focus.get("selection") == [None, None]:
        focus["text"], focus["selection"] = None, None
        # A clicked checkbox (an <input> with no selection): no text field (README "Focus").
        if focus.get("tag") == "input":
            focus["tag"] = "checkbox"
    # An assembly's "Items (0)" folder is shown only in a company-owned document (live items-folder-1119: managed
    # workflows on and off alike; a personal one on the same Pro account has none): ours are personal documents.
    feats = (state or {}).get("features")
    if isinstance(feats, dict) and isinstance(feats.get("rows"), list):
        feats["rows"] = [r for r in feats["rows"] if not (isinstance(r, dict) and r.get("name") == "Items (0)" and r.get("cls") == "is-folder")]
    # The Tabs panel's Sort menu hangs inside the panel's header: live's recorder reads its rows into the panel's name.
    doc, lst = (state or {}).get("document"), (state or {}).get("list")
    if isinstance(doc, dict) and isinstance(lst, dict) and isinstance(doc.get("panel"), str) and lst.get("rows"):
        if doc["panel"] == "Tabs " + " ".join(lst["rows"]):
            doc["panel"] = "Tabs"
    # The Feature Studio's code editor: Ace's hidden textarea holds a piece of the text around the caret, not a field's
    # text; the editor's own `featurestudio.caret` is compared instead.
    if isinstance(focus, dict) and focus.get("tag") == "textarea" and (state or {}).get("featurestudio"):
        state["focus"] = {"kind": "other"}
    # Live's recorder leaves an instance's owner empty when a command selected it (Select instances with same
    # configuration, Dynamic suppression's panel), not a click: compared by kind.
    sel = (state or {}).get("selection")
    if isinstance(sel, dict):
        for it in sel.get("items") or []:
            if isinstance(it, dict) and it.get("kind") == "INSTANCE" and it.get("owner") is None and it.get("id") != "assemblyRoot":
                it.pop("owner", None)
            # Nor a sketch's entities the step itself made (Paste sketch: the new sketch isn't in its list yet when it
            # reads, sketch-row-copy-paste-onto-front).
            if isinstance(it, dict) and it.get("kind") == "SKETCH_ENTITY" and it.get("owner") is None:
                it.pop("owner", None)
    # A Professional plan's assembly list has "Simulation features (N)": simulation is a cloud feature ours leaves out.
    feats = (state or {}).get("features")
    if isinstance(feats, dict) and isinstance(feats.get("rows"), list):
        feats["rows"] = [r for r in feats["rows"] if not (isinstance(r, dict) and str(r.get("name", "")).startswith("Simulation features ("))]
    # A mate dialog's "Simulation connection" (and its Faces to connect): simulation is left out (DECISIONS 11-16).
    for dlg in [(state or {}).get("dialog")] + list((state or {}).get("dialogs") or []):
        if isinstance(dlg, dict) and isinstance(dlg.get("fields"), list):
            dlg["fields"] = [f for f in dlg["fields"] if not (isinstance(f, dict) and f.get("label") in ("Simulation connection", "Faces to connect"))]
    # So is a mate row tooltip's last row (asm26-hinge-limits-ok s28: "Revolute 1 (Hidden) Revolute Offset Limits Simulation connection").
    tip = (state or {}).get("tooltip")
    if isinstance(tip, str) and re.search(r"\s+Simulation connection$", tip):
        state["tooltip"] = re.sub(r"\s+Simulation connection$", "", tip)
    # Ctrl+Space's card: an empty one (its div stays in the page) is none (live 2414).
    doc = (state or {}).get("document")
    if isinstance(doc, dict) and isinstance(doc.get("switcher"), dict) and not doc["switcher"].get("items"):
        doc["switcher"] = None
    # The bubble's close button is part of live's text ("Select a sketch plane × Close").
    if isinstance((state or {}).get("message"), str):
        state["message"] = without_close(state["message"])
    # A flip button's state is its icon in live's DOM ("…-opposite": not flipped); its "checked" isn't kept.
    for f in ((state or {}).get("dialog") or {}).get("fields") or []:
        if f.get("kind") == "toggle" and str(f.get("label", "")).startswith("icon:"):
            f["checked"] = not str(f["label"]).endswith("-opposite")
            # (Its recorders before 2026-11-07 named it "toggle", as ours does.)
            f["label"] = "toggle"
    # Live's runner opens a copy of the start's Assembly, whose root row can read "<name> Copy 1" while it opens.
    for r in (((state or {}).get("features") or {}).get("rows") or []):
        if "is-instance" in str(r.get("cls", "")) and isinstance(r.get("name"), str):
            r["name"] = re.sub(r" Copy \d+$", "", r["name"])
    # The sketch model is read from live's page once a canvas event touched it: before, its lists are null
    # ("not recorded", not empty) and aren't compared.
    sk = (state or {}).get("sketch")
    if isinstance(sk, dict):
        # The same constraint on the same entities counts once (docs/DECISIONS.md, 12-23): `constraintRefs`, where live's
        # recorder keeps it, is each constraint's name and sorted entity ids (a pattern names none: each counts).
        refs = sk.pop("constraintRefs", None)
        if refs and sk.get("constraints") is not None and len(refs) == len(sk["constraints"]):
            named = {(r[0], tuple(r[1])) for r in refs if r[1]}
            sk["constraints"] = sorted([name for name, _ in named] + [r[0] for r in refs if not r[1]])
        for k in ("entities", "constraints", "dimensions", "geometry"):
            if sk.get(k) is None:
                sk.pop(k, None)
        sk.pop("error", None)
    # A drawing live's recorder couldn't read (only its `error`, e.g. after Switch to reference left the drawing tab:
    # live2 drw-sheet-ref-switch) isn't compared.
    dr = (state or {}).get("drawing")
    if isinstance(dr, dict) and set(dr) == {"error"}:
        state.pop("drawing")
    # Live's runner works in a copy of the start, its Part Studio "start <name> Copy 1" in a drawing panel.
    d = (state or {}).get("dialog")
    if isinstance(d, dict) and d.get("kind") == "drawing-panel":
        d["text"] = [re.sub(r"^start \S+ Copy \d+( |$)", r"Part Studio 1\1", t) if isinstance(t, str) else t for t in d.get("text") or []]
        # A list open inside the panel (the Hatch region dialog's Pattern, Scale, Angle: live2 drw-hatch-panel) adds its
        # rows to the panel's text, after the panel's own; ours' list is its own menu.
        rows = ((state or {}).get("list") or {}).get("rows")
        if isinstance(rows, list) and rows:
            while d["text"] and d["text"][-1] in rows:
                d["text"].pop()
    # The same name in a modal's File name ("start block Copy 1 - Sketch 1": Export as DXF/DWG; an assembly's instance
    # Export…: "start two-blocks - Part 2"), and as the focus' text.
    focus = (state or {}).get("focus")
    if isinstance(focus, dict) and isinstance(focus.get("text"), str) and re.match(r"^start \S+ Copy \d+ - ", focus["text"]):
        n = len(focus["text"])
        focus["text"] = re.sub(r"^start \S+ Copy \d+ - ", "Part Studio 1 - ", focus["text"])
        if focus.get("selection") == [0, n]:
            focus["selection"] = [0, len(focus["text"])]
    if isinstance(d, dict) and d.get("kind") == "modal" and isinstance(d.get("fields"), list):
        # Live's recorder reads an <input type="button"> (Workspace protection's Apply / Cancel) as a field: a button.
        is_button = lambda f: isinstance(f, dict) and f.get("label") is None and f.get("kind") == "input" and f.get("value") in INPUT_BUTTONS
        buttons = [f["value"] for f in d["fields"] if is_button(f)]
        if buttons:
            d["fields"] = [f for f in d["fields"] if not is_button(f)]
            d["buttons"] = (d.get("buttons") or []) + [b for b in buttons if b not in (d.get("buttons") or [])]
    if isinstance(d, dict) and d.get("kind") == "modal":
        # A modal titled after the copy ("Input propagation for start two-blocks asm Copy 2").
        if isinstance(d.get("title"), str):
            d["title"] = re.sub(r" Copy \d+$", "", d["title"])
        for f in d.get("fields") or []:
            if isinstance(f, dict) and str(f.get("label", "")).startswith("File name") and isinstance(f.get("value"), str):
                # Alone, the copy's Part Studio tab ("Export 2 Parts": "start spline-fillet-asm Copy 1"); an assembly
                # tab's copy keeps its name without " Copy N".
                f["value"] = re.sub(r"^start \S+( Copy \d+)?( - |$)", r"Part Studio 1\2", f["value"])
                f["value"] = re.sub(r" Copy \d+( - |$)", r"\1", f["value"])
    # The export toast names the file as the File name does ("start spline-fillet-asm Copy 1 - Part 1 is being prepared
    # for export. …": export-step-spline-part, export-asm-instances-stl).
    msg = (state or {}).get("message")
    if isinstance(msg, str) and (m := re.match(r"^(.*)( is being prepared for export\..*)$", msg, re.S)):
        name = re.sub(r"^start \S+( Copy \d+)?( - |$)", r"Part Studio 1\2", m.group(1))
        state["message"] = re.sub(r" Copy \d+( - |$)", r"\1", name) + m.group(2)
    # The Properties modal as live's recorder reads it since 2026-11-08 (the category row labelled by its value, Undo /
    # Redo named), in its earlier form, ours' (part-menu-properties): "Category", the icon buttons unnamed. (Description
    # is ours too now: live pp467-where-shows.)
    d = (state or {}).get("dialog")
    if isinstance(d, dict) and d.get("title") == "Properties" and isinstance(d.get("fields"), list):
        f = list(d["fields"])
        for x in f:
            if isinstance(x, dict) and str(x.get("label", "")).startswith(("Onshape ", "Noshape ")):
                x["label"], x["value"] = "Category", ""
        # Live's recorder from 2026-11-13.1 reads a part's Mass group first (its Override checkbox and the greyed
        # computed value, parts-multi-properties); ours' Override checkbox and Mass field come last.
        o = [x for x in f[:2] if isinstance(x, dict) and x.get("label") == "Override"]
        if len(o) == 2 and o[0].get("kind") == "checkbox" and o[1].get("kind") == "input":
            f = f[2:] + [o[0], dict(o[1], label="Mass")]
        # From 2026-11-15 (rel-props-after-release): the category row labelled by its kind ("Part", empty), the Mass
        # group last as an Override checkbox and a "Mass" field.
        if len(f) > 1 and isinstance(f[1], dict) and f[1].get("label") in ("Part", "Assembly", "Drawing", "Part Studio", "Variable Studio", "Feature Studio", "File") and f[1].get("value") == "":
            f[1] = dict(f[1], label="Category")
        d["fields"] = f
        for k in ("buttons", "disabledButtons"):
            if isinstance(d.get(k), list):
                d[k] = ["" if b in ("Undo", "Redo") else b for b in d[k]]
    # Live's Free plan makes public documents: "Create public document" (New document, Copy workspace / version) is a
    # paid plan's and ours' "Create document".
    if isinstance(d, dict) and isinstance(d.get("buttons"), list):
        d["buttons"] = ["Create document" if b == "Create public document" else b for b in d["buttons"]]
    # A REST-built start's history reads "Add feature" where the UI's (ours) reads "Insert feature" (live2 2258).
    doc = (state or {}).get("document")
    if isinstance(doc, dict):
        for h in doc.get("history") or []:
            if isinstance(h, dict) and isinstance(h.get("name"), str):
                h["name"] = h["name"].replace(" :: Add feature : ", " :: Insert feature : ")
        cmp = doc.get("compare")
        if isinstance(cmp, dict):
            for k in ("target", "source"):
                if isinstance(cmp.get(k), str):
                    cmp[k] = cmp[k].replace(" :: Add feature : ", " :: Insert feature : ")
    if isinstance(state, dict) and isinstance(state.get("tooltip"), str) and ": Change by " in state["tooltip"]:
        state["tooltip"] = state["tooltip"].replace(" :: Add feature : ", " :: Insert feature : ")
    # A studios run's document is "live2 uip <start> <time>" in live, "<start>" in ours (the navbar's rename field).
    focus = (state or {}).get("focus")
    # A dialog titled after live's document copy ("live2 uip doc-versions <time>": the release's Add items picker).
    dd = (state or {}).get("dialog")
    if isinstance(dd, dict) and isinstance(dd.get("title"), str):
        dd["title"] = re.sub(r"^live2? uip (\S+) \d{4}-\d\d-\d\dT[\d:]+$", r"\1", dd["title"])
    if isinstance(focus, dict) and isinstance(focus.get("text"), str) and re.match(r"^live2 uip \S+ \d{4}-\d\d-\d\dT[\d:]+", focus["text"]):
        n = len(focus["text"])
        focus["text"] = re.sub(r"^live2 uip (\S+) \d{4}-\d\d-\d\dT[\d:]+", r"\1", focus["text"])
        if focus.get("selection") == [0, n]:
            focus["selection"] = [0, len(focus["text"])]
    for an in (((state or {}).get("drawing") or {}).get("annotations") or []):
        if isinstance(an, dict) and isinstance(an.get("text"), str):
            an["text"] = live_annotation_text(an["text"])
            # A custom table's cells come in MTEXT groups (live drw-table-cell-menu: "{Part} {Faces} {Part 1} {6}").
            if an.get("kind") == "table":
                an["text"] = re.sub(r"[{}]", "", an["text"])
    # The dimension palette's value (live drw-hole-callout-palette: "∅ .197 THRU"): live's palette spells the diameter
    # ∅ (U+2205) apart from the number, ours (and its drawings) ⌀ (U+2300) before it.
    pd = (state or {}).get("dialog")
    if isinstance(pd, dict) and pd.get("kind") == "palette":
        for f in pd.get("fields") or []:
            if isinstance(f, dict) and f.get("label") == "Value" and isinstance(f.get("value"), str):
                f["value"] = re.sub(r"∅ ?", "⌀", f["value"])
    lst = (state or {}).get("list")
    # Live's recorder from 2026-11-15.2 reads a drawing's context menu (its "RmbMenu", live2 drw-surface-finish-flip)
    # with the separators as "" rows and a check flag a row; ours leaves separators out and has no checks there. A table
    # cell's menu is its "NoteContextMenus" (live2 drw-hole-table-cell-rmb), the Note editor's lists "NoteContextMenus…"
    # (drw-note-panel-dropdowns: "NoteContextMenusLineSpacing").
    # (The 2026-11-18.1 recorder reads a drawing's Sheets-panel row menu, unnamed, with its separators too: live2
    # drw-bom-row-replace.)
    unnamed_seps = isinstance(lst, dict) and lst.get("name") is None and lst.get("kind") == "menu" and "" in (lst.get("rows") or [])
    if isinstance(lst, dict) and (unnamed_seps or lst.get("name") == "RmbMenu" or str(lst.get("name") or "").startswith("NoteContextMenus")):
        rows = lst.get("rows") or []
        keep = [i for i, r in enumerate(rows) if r != ""]
        hl = lst.get("highlighted")
        lst["highlighted"] = keep.index(hl) if isinstance(hl, int) and hl in keep else None
        for k in ("checked", "disabled"):
            if isinstance(lst.get(k), list) and len(lst[k]) == len(rows):
                lst[k] = [lst[k][i] for i in keep]
        lst["rows"] = [rows[i] for i in keep]
        if not any(lst.get("checked") or []):
            lst.pop("checked", None)
    # A menu's name (recorder 2026-11-15.3: "Custom tables more", fs-tables-switch-to-studio): ours names none.
    if isinstance(lst, dict):
        # (A drawing panel's list: its hovered row is never read, `drawing_menu_hover`.)
        if str(lst.pop("name", "")).endswith("_Menu"):
            lst["hover_unread"] = True
    # Live's recorder from 2026-11-15.1 gives a menu's disabled rows as one flag per row (live
    # drw-hole-table-cell-format), before as the rows' indices (ours); the view cube's menus were always flags, on both
    # sides (camera-menu-*).
    camera = isinstance(lst, dict) and str(lst.get("kind", "")).startswith("camera")
    if isinstance(lst, dict) and not camera and isinstance(lst.get("disabled"), list) and lst["disabled"] and all(isinstance(v, bool) for v in lst["disabled"]):
        lst["disabled"] = [i for i, v in enumerate(lst["disabled"]) if v]
    if isinstance(lst, dict):
        rows = lst.get("rows") or []
        hl = lst.get("highlighted")
        hl_row = rows[hl] if isinstance(hl, int) and 0 <= hl < len(rows) else None
        lst["rows"] = [r for r in rows if r not in CLOUD_ONLY | LIVE_TRANSIENT_ROWS]
        # A panel's ⋯ menu: live's recorder names it "menu" (ours "context-menu": the same rows to a user), and in the
        # assembly's panels reads each row twice (asm-bom-copy-table: "Copy table", "Copy table", …).
        if lst.get("kind") == "menu":
            lst["kind"] = "context-menu"
            r = lst["rows"]
            if r and len(r) % 2 == 0 and all(r[i] == r[i + 1] for i in range(0, len(r), 2)):
                lst["rows"] = r[::2]
        # An assembly start's names in menu rows: live's Part Studio is "start <name>" (ours "Part Studio 1") and its
        # runner works in a copy of the assembly ("start <name> asm Copy 2").
        lst["rows"] = [re.sub(r" asm Copy \d+…$", " asm…", re.sub(r"^Switch to start \S+$", "Switch to Part Studio 1", r)) if isinstance(r, str) else r for r in lst["rows"]]
        lst["highlighted"] = kept_index(rows, hl, CLOUD_ONLY | LIVE_TRANSIENT_ROWS, lst["rows"], hl_row)
        # A row fewer, the menu sits elsewhere when it has to move to fit (live's flipped up under the still pointer,
        # ours fitted below it: face-rclick-menu): which row the pointer is over isn't compared then.
        if len(lst["rows"]) != len(rows):
            lst["moved"] = True
    return state


def quantity(text):
    """(number, unit) of a value box's text ("29.73371 mm"), else None."""
    m = re.fullmatch(r"\s*(-?[0-9.]+)\s*([a-z°]*)\s*", str(text or ""))
    return (float(m.group(1)), m.group(2)) if m else None


def close(x, y, rel=0.1):
    return abs(x - y) <= rel * max(abs(x), abs(y), 1e-9)


def drawn_sizes(a, b):
    """Sizes that come from where a click landed (a drawn line's length in its value box or dimension, before a value is
    typed) differ by a pixel or two between the two sides: within 10 % ours reads as live's (README "Comparison")."""
    fa, fb = (a or {}).get("focus"), (b or {}).get("focus")
    if isinstance(fa, dict) and isinstance(fb, dict) and fa.get("kind") == "other" == fb.get("kind"):
        qa, qb = quantity(fa.get("text")), quantity(fb.get("text"))
        if qa and qb and qa[1] == qb[1] and close(qa[0], qb[0]):
            fb["text"], fb["selection"] = fa.get("text"), fa.get("selection")
    da = ((a or {}).get("sketch") or {}).get("dimensions")
    db = ((b or {}).get("sketch") or {}).get("dimensions")
    if isinstance(da, list) and isinstance(db, list):
        # Live lists them in its model's map order (sketch-dim-hv-two-points, sketch-dim-arc-length: the newest
        # first), nothing the user sees: both sides by kind, then value, the driven ones (no value) last.
        order = lambda x: (str(x.get("kind")), not isinstance(x.get("value"), (int, float)), x.get("value") if isinstance(x.get("value"), (int, float)) else 0)
        da.sort(key=order)
        db.sort(key=order)
        for x, y in zip(da, db):
            if x.get("kind") == y.get("kind") and isinstance(x.get("value"), (int, float)) and isinstance(y.get("value"), (int, float)) and close(x["value"], y["value"]):
                y["value"] = x["value"]


PLACE_AT_REST = (0.01, 0.01)  # mm, degrees
VIEW_CLICKS = ("empty", "px", "dpx", "view_point", "world")


def place_of(t):
    """A transform's place, or None unless it is a whole one."""
    ok = isinstance(t, list) and len(t) == 16 and all(isinstance(v, (int, float)) for v in t)
    return [float(v) for v in t] if ok else None


def place_offset(t, u):
    """How far two places are apart: (mm, degrees)."""
    turn = math.sqrt(sum((t[4 * r + c] - u[4 * r + c]) ** 2 for r in range(3) for c in range(3)))
    return max(abs(t[k] - u[k]) for k in (3, 7, 11)), math.degrees(2 * math.asin(min(1.0, turn / (2 * math.sqrt(2)))))


def pointer_near(t, u):
    return all(abs(t[k] - u[k]) <= (0.5 if k in (3, 7, 11) else 0.002) for k in range(16))


def places_by_name(instances):
    """{(name, which of that name): (instance, place)}: two instances of one name keep their order between them."""
    out, count = {}, {}
    for i in instances:
        if isinstance(i, dict):
            n = count[i.get("name")] = count.get(i.get("name"), 0) + 1
            out[(i.get("name"), n)] = (i, place_of(i.get("transform")))
    return out


def view_apart(a, b):
    """Two views' zoom or aim, as (live's, ours), when a click at one pixel lands more than a pixel apart in them; how
    far along its own direction a view aims moves nothing on screen."""
    ca, cb = (a or {}).get("camera"), (b or {}).get("camera")
    if not (isinstance(ca, dict) and isinstance(cb, dict)):
        return None
    ta, tb, d, wa, wb = ca.get("target_mm"), cb.get("target_mm"), ca.get("direction"), ca.get("width_mm"), cb.get("width_mm")
    if not (ta and tb and d and wa and wb):
        return None
    off = [q - p for p, q in zip(ta, tb)]
    along = sum(o * v for o, v in zip(off, d))
    aside = math.sqrt(sum((o - along * v) ** 2 for o, v in zip(off, d)))
    pixel = ca.get("mmPerPixel") or wa / 1500
    if aside <= pixel and abs(wa - wb) <= 2 * pixel:
        return None
    return {"aim": ta, "width": wa}, {"aim": tb, "width": wb}


def script_places(live, ours):
    """A take whose own script listed the instances' places (`js.pos`, hm1227-asm-insert-rows-again3) where the recorder
    read no assembly: both sides' instances there, ours from its last reading, the turn as ours'."""
    last, read = None, {o.get("step"): o for o in ours.get("steps") or []}
    for s in live.get("steps") or []:
        o = read.get(s.get("step")) or {}
        own = ((o.get("state") or {}).get("assembly") or {}).get("instances")
        last = own if isinstance(own, list) else last
        pos = s["js"].get("pos") if isinstance(s.get("js"), dict) else None
        a, b = s.get("state"), o.get("state")
        if not isinstance(pos, list) or last is None or not isinstance(a, dict) or not isinstance(b, dict) or a.get("assembly"):
            continue
        ours_at = {i.get("name"): place_of(i.get("transform")) for i in last if isinstance(i, dict)}
        whole = lambda n, at: [at[k // 4] if k % 4 == 3 else v for k, v in enumerate((ours_at.get(n) or [0.0] * 12)[:12])] + [0.0, 0.0, 0.0, 1.0]
        a["assembly"] = {"instances": [{"name": p[0], "transform": whole(p[0], p[1])} for p in pos]}
        b["assembly"] = {"instances": [{"name": n, "transform": t} for n, t in ours_at.items()]}


def places_as_live(pairs):
    """Every instance's place against live's (README "Comparison"): 0.01 mm and 0.01 degrees at rest. A part a drag, a
    click in the view or the triad's menu (which turns about the picked point) placed keeps the pointer's limits (0.5 mm,
    0.002 in a rotation entry) until the two sides agree at rest again; where the view itself was another, the view is the
    difference, not each part placed through it."""
    by_pointer, before, moved, view, triad_menu = set(), {}, False, None, False
    for _, a, b, failed, _, do in pairs:
        do = do if isinstance(do, dict) else {}
        on = do.get("on") if isinstance(do.get("on"), dict) else {}
        moved = moved or triad_menu and do.get("do") == "click" and "menu" in on
        triad_menu = do.get("do") == "rclick" and "triad" in on
        if do.get("do") in ("drag", "move", "release") or do.get("do") == "click" and any(k in on for k in VIEW_CLICKS):
            moved = True
        lists = [((s or {}).get("assembly") or {}).get("instances") if isinstance(s, dict) else None for s in (a, b)]
        seen = all(isinstance(s, dict) and s.get("camera") for s in (a, b))
        if failed or not all(isinstance(x, list) for x in lists):
            view = view_apart(a, b) if seen else view
            continue
        live, ours = places_by_name(lists[0]), places_by_name(lists[1])
        if moved:
            by_pointer |= {k for k, (_, t) in live.items() if t and (before.get(k) is None or max(place_offset(t, before[k])) > 0.001)}
        apart = False
        for k, (i, u) in ours.items():
            t = live.get(k, (None, None))[1]
            if not (t and u):
                continue
            mm, deg = place_offset(t, u)
            if mm <= PLACE_AT_REST[0] and deg <= PLACE_AT_REST[1]:
                if not moved:
                    by_pointer.discard(k)
            elif k not in by_pointer or not (view or pointer_near(t, u)):
                continue
            elif not pointer_near(t, u):
                apart = True
            i["transform"] = live[k][0]["transform"]
        if apart:
            a["assembly"]["view"], b["assembly"]["view"] = view
        before, moved = {k: t for k, (_, t) in live.items()}, False
        view = view_apart(a, b) if seen else view


def placed_alike(a, b):
    """Live reads the instances over REST, in no order the list shows: compared by name (their places:
    [`places_as_live`])."""
    ia = ((a or {}).get("assembly") or {}).get("instances")
    ib = ((b or {}).get("assembly") or {}).get("instances")
    if isinstance(ia, list) and isinstance(ib, list):
        ia.sort(key=lambda i: str(i.get("name")))
        ib.sort(key=lambda i: str(i.get("name")))


def turned_as_live(live, ours, turns):
    """Ours' part turned about its mate's axis to live's angle, on the steps where live's own takes disagree about that
    angle (README "free_turns"): its height, its tilt and the axis are still compared."""
    def placed(rec, n, name):
        for s in rec.get("steps") or []:
            if s.get("step") == n and isinstance(s.get("state"), dict):
                for i in (s["state"].get("assembly") or {}).get("instances") or []:
                    t = i.get("transform")
                    if i.get("name") == name and isinstance(t, list) and len(t) == 16:
                        return i
        return None

    for t in turns:
        (cx, cy, cz), (x, y, z) = t["axis"]
        for n in (n for a, b in t["steps"] for n in range(a, b + 1)):
            a, b = placed(live, n, t["instance"]), placed(ours, n, t["instance"])
            if a is None or b is None:
                continue
            m, o = a["transform"], b["transform"]
            rel = [[sum(m[4 * i + k] * o[4 * j + k] for k in range(3)) for j in range(3)] for i in range(3)]
            sin = x * (rel[2][1] - rel[1][2]) + y * (rel[0][2] - rel[2][0]) + z * (rel[1][0] - rel[0][1])
            turn = math.atan2(sin, rel[0][0] + rel[1][1] + rel[2][2] - 1)
            c, s, k = math.cos(turn), math.sin(turn), 1 - math.cos(turn)
            about = [[c + x * x * k, x * y * k - z * s, x * z * k + y * s], [x * y * k + z * s, c + y * y * k, y * z * k - x * s], [x * z * k - y * s, y * z * k + x * s, c + z * z * k]]
            at = [o[3] - cx, o[7] - cy, o[11] - cz]
            b["transform"] = [v for i in range(3) for v in [sum(about[i][q] * o[4 * q + j] for q in range(3)) for j in range(3)] + [sum(about[i][q] * at[q] for q in range(3)) + (cx, cy, cz)[i]]] + o[12:]


PLANE_NORMALS = {"Top": (0.0, 0.0, 1.0), "Front": (0.0, 1.0, 0.0), "Right": (1.0, 0.0, 0.0)}


def sketch_plane_normal(steps):
    """The normal of the default plane the scenario sketches on (`{"plane": "Top"}`), or None (a face, none)."""
    for st in steps:
        on = (st.get("do") or {}).get("on")
        if isinstance(on, dict) and on.get("plane") in PLANE_NORMALS:
            return PLANE_NORMALS[on["plane"]]
    return None


def pixel_on_plane(camera, normal):
    """How far one screen pixel moves a click on the sketch plane, in mm: the larger of the screen's two axes projected
    along the view onto the plane (an orthographic camera; a plane seen at a slant stretches one axis). Without a
    plane or a usable camera, the camera's mmPerPixel."""
    mm = (camera or {}).get("mmPerPixel")
    d, u = (camera or {}).get("direction"), (camera or {}).get("up")
    if not mm or not normal or not (isinstance(d, list) and isinstance(u, list) and len(d) == len(u) == 3):
        return mm
    dot = lambda p, q: sum(x * y for x, y in zip(p, q))
    r = (d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0])
    dn = dot(d, normal)
    if abs(dn) < 0.05:
        return mm
    def onto(s):
        k = dot(s, normal) / dn
        return mm * sum((x - k * y) ** 2 for x, y in zip(s, d)) ** 0.5
    return max(onto(r), onto(u))


def click_placed_readouts(a, b, pixel):
    """A measure readout (mm) of sketch points placed by free clicks (`pixel`: one screen pixel on the sketch plane in
    mm, [`pixel_on_plane`]): live's camera after Sketch on a plane sits at a
    sub-pixel offset of its own, so the same pixel lands up to a pixel away in the model. Within one screen pixel on
    the sketch plane per click (live's camera at that step; the larger axis where the plane is seen at a slant),
    doubled for a measure between two clicks (lengths, distances; a diameter twice that; an angle by the turn
    that gives its two shortest lines), ours reads as live's; a
    whole-mm value on either side (snapped or typed) stays exact (README "Comparison", lead 11-15, 11-16)."""
    ra = ((a or {}).get("measure") or {}).get("readout")
    rb = ((b or {}).get("measure") or {}).get("readout")
    if not (pixel and isinstance(ra, list) and isinstance(rb, list)):
        return
    # An angle between two clicked lines: each far end two pixels off turns its line by up to 2 px / its length
    # (skdim18-angle-previews: live's (20, 20) click at (20.01, 20.14), ours at (20.41, 19.73): 45.182 / 44.036°).
    lines = [g.get("points") for g in ((a or {}).get("sketch") or {}).get("geometry") or [] if isinstance(g, dict) and g.get("kind") == "line"]
    lengths = sorted(math.dist(p[0], p[1]) for p in lines if isinstance(p, list) and len(p) == 2 and all(isinstance(q, list) and len(q) == 2 for q in p))
    turn = math.degrees(sum(2 * pixel / n for n in lengths[:2])) if len(lengths) >= 2 and lengths[0] > 10 * pixel else None
    for x, y in zip(ra, rb):
        if not (isinstance(x, dict) and isinstance(y, dict) and x.get("units") == y.get("units") and x.get("units") in ("mm", "deg")):
            continue
        try:
            u, w = float(x.get("value")), float(y.get("value"))
        except (TypeError, ValueError):
            continue
        # (An angle between clicked lines may land whole on one side: live's normal view puts (20, 20) at (20.2393,
        # 20.2393), 45.000; skdim18-matrix-angle.)
        whole = [abs(v - round(v)) <= 0.0005 for v in (u, w)]
        free = not any(whole) if x.get("units") == "mm" else not all(whole)
        # (A diameter is two radii: twice a measure between two clicks; skdim18-matrix-circle-alone 11.565 / 12.116.)
        within = (4 if x.get("name") == "Diameter" else 2) * pixel if x.get("units") == "mm" else turn
        if free and within and abs(u - w) <= within:
            y["value"] = x.get("value")


def shown_digit_readouts(a, b):
    """A measure readout (a length, an area, ...) shown to the same digits on both sides reads as live's within one in
    its last shown digit (text23-delete s22: live's area 46.430, ours 46.429; lead 12-02)."""
    ra = ((a or {}).get("measure") or {}).get("readout")
    rb = ((b or {}).get("measure") or {}).get("readout")
    if not (isinstance(ra, list) and isinstance(rb, list)):
        return
    for x, y in zip(ra, rb):
        # Live's recorder writes "mm2" for ours' "mm²".
        unit = lambda d: str(d.get("units")).replace("²", "2").replace("³", "3")
        if not (isinstance(x, dict) and isinstance(y, dict) and unit(x) == unit(y)):
            continue
        y["units"] = x.get("units")
        u, w = x.get("value"), y.get("value")
        if not (isinstance(u, str) and isinstance(w, str)) or u == w:
            continue
        digits = [len(v.partition(".")[2]) for v in (u, w)]
        try:
            fu, fw = float(u), float(w)
        except ValueError:
            continue
        if digits[0] == digits[1] and abs(fu - fw) <= 1.5 * 10 ** -digits[0]:
            y["value"] = u


def solver_noise_parallel(a, b):
    """SOLVER_NOISE_PARALLEL (lead 12-06, DECISIONS): two slanted sketch lines held parallel by a Parallel constraint
    read "Angle 0.000 deg" in live (its parallel test is tighter than its solver's residue) and "Parallel dist" in ours;
    an allowance, not a target (sd385-glyph-parallel s39). Ours stands in while its sketch has two such lines, parallel
    and off the axes."""
    ra = ((a or {}).get("measure") or {}).get("readout")
    rb = ((b or {}).get("measure") or {}).get("readout")
    if not (isinstance(ra, list) and isinstance(rb, list) and len(ra) == 1 and len(rb) == 1):
        return
    x, y = ra[0], rb[0]
    if not (isinstance(x, dict) and isinstance(y, dict) and x.get("name") == "Angle" and x.get("value") in ("0.000", "180.000") and y.get("name") == "Parallel dist"):
        return
    if ((a or {}).get("selection") or {}).get("count") != 2 or ((b or {}).get("selection") or {}).get("count") != 2:
        return
    dirs = []
    for g in ((b.get("sketch") or {}).get("geometry") or []):
        pts = g.get("points") if isinstance(g, dict) and g.get("kind") == "line" else None
        if not (isinstance(pts, list) and len(pts) == 2):
            continue
        dx, dy = pts[1][0] - pts[0][0], pts[1][1] - pts[0][1]
        n = (dx * dx + dy * dy) ** 0.5
        if n > 1e-6 and abs(dx) > 1e-3 and abs(dy) > 1e-3:
            dirs.append((dx / n, dy / n))
    if any(abs(u[0] * v[1] - u[1] * v[0]) < 1e-4 for i, u in enumerate(dirs) for v in dirs[i + 1:]):
        rb[0] = dict(x)


def click_placed_points(a, b, pixel):
    """A sketch's geometry placed by free `sketch_point` clicks: a coordinate off whole mm on both sides, within two screen
    pixels on the sketch plane, reads as live's (the readouts' rule, [`click_placed_readouts`]: live's camera after Sketch
    sits at a sub-pixel offset of its own; qa SKETCH-CLICK-OFFSET-EMPTY-TOP, 7 scenarios at (-0.275, +0.477) mm). Two, as
    a measure between two clicks: a dimension then scales the others' offset with the sketch (mistake-sketch-dimension-
    driven: width 40 typed, 0.477 → 0.62 mm in the height)."""
    ga, gb = ((s.get("sketch") or {}).get("geometry") if isinstance(s, dict) else None for s in (a, b))
    if not (pixel and isinstance(ga, list) and isinstance(gb, list) and len(ga) == len(gb)):
        return
    def key(g):
        pts = g.get("points") if isinstance(g, dict) else None
        return (str(g.get("kind")) if isinstance(g, dict) else "", [[round(c) for c in p] for p in pts or []])
    ga.sort(key=key)
    gb.sort(key=key)
    def free(v):
        return isinstance(v, (int, float)) and not isinstance(v, bool) and abs(v - round(v)) > 0.0005
    for x, y in zip(ga, gb):
        pa, pb = (x or {}).get("points"), (y or {}).get("points")
        if not (isinstance(pa, list) and isinstance(pb, list) and len(pa) == len(pb)):
            continue
        # A circle's radius between two clicks, as a measure between them (skdim18-matrix-circle-alone: 5.7827 / 6.058).
        if free(x.get("radius")) and free(y.get("radius")) and abs(x["radius"] - y["radius"]) <= 2 * pixel:
            y["radius"] = x["radius"]
        ours = [list(q) if isinstance(q, list) else q for q in pb]
        for p, q in zip(pa, pb):
            if isinstance(p, list) and isinstance(q, list):
                for i, (u, w) in enumerate(zip(p, q)):
                    if free(u) and free(w) and abs(u - w) <= 2 * pixel:
                        q[i] = u
        # A three-point arc's centre follows its third click, which it amplifies: read it as live's when the ends and the
        # arcs' midpoints lie within the clicks' two pixels (sketch-dim-arc-angle s6: centre y live -4.9087 / ours
        # -6.0534, midpoints 0.47 mm apart).
        if x.get("kind") == y.get("kind") == "arc" and len(pa) == 3 and pb[1:] == pa[1:] and pb[0] != pa[0]:
            ma, mb = arc_mid(pa), arc_mid(ours)
            if ma and mb and math.dist(ma, mb) <= 2 * pixel:
                pb[0] = list(pa[0])
                y["radius"] = x.get("radius")
        # A free spline's end derivatives follow its points (Onshape's fit is the natural centripetal cubic): read as
        # live's when both are that fit of their own points (sketch-used-click-line s13: 18.1242 from our points,
        # 17.8292 from live's 0.4 mm away).
        # A drag then keeps both as stored, off the fit of the moved points: the pair read alike stays alike
        # (sk39-spline-end-drag s33: live 45.5205 / ours 45.5173, as drawn one pixel apart).
        if x.get("kind") == "spline" and pa == pb and x.get("derivatives") != y.get("derivatives"):
            pair = json.dumps([x.get("derivatives"), y.get("derivatives")])
            if pair in EQUATED_DERIVATIVES or (fit_of_clicks(pa, x.get("derivatives"), 2 * pixel) and fit_of_clicks(ours, y.get("derivatives"), 2 * pixel)):
                EQUATED_DERIVATIVES.add(pair)
                y["derivatives"] = x.get("derivatives")


def arc_mid(pts):
    """The midpoint of an arc stored as [centre, end, start] (the minor arc's), or None."""
    if not all(isinstance(p, list) and len(p) == 2 and all(isinstance(c, (int, float)) for c in p) for p in pts):
        return None
    c, e, s = pts
    d = ((e[0] + s[0]) / 2 - c[0], (e[1] + s[1]) / 2 - c[1])
    n = math.hypot(*d)
    if n < 1e-9:
        return None
    r = math.dist(c, e)
    return (c[0] + r * d[0] / n, c[1] + r * d[1] / n)


# Live's and our spline end derivatives once read alike as the fits of their own points (`click_placed_points`).
EQUATED_DERIVATIVES = set()


def near(fit, ds, tol=2e-3):
    """Recorded end derivatives [[x, y], [x, y]] within `tol` of `fit`'s (the recordings round to 1e-4)."""
    if fit is None or not (isinstance(ds, list) and len(ds) == 2 and all(isinstance(d, list) and len(d) == 2 for d in ds)):
        return False
    try:
        return all(abs(float(u) - v) <= tol for d, f in zip(ds, fit) for u, v in zip(d, f))
    except (TypeError, ValueError):
        return False


def fit_of_clicks(pts, ds, reach):
    """Whether end derivatives `ds` are the fit of `pts`, or for a three-point spline of a middle point within `reach` of
    its own: one snapped onto a curve after the fit moves off it (rev591-spline-down s77, s85: Sketch 1's spline)."""
    fit = fit_derivatives(pts)
    if near(fit, ds):
        return True
    if fit is None or len(pts) != 3 or not near(ds, ds):
        return False
    mid = list(pts[1])
    # Newton on the first end's derivative; the second end then has to agree.
    for _ in range(8):
        at = lambda m: fit_derivatives([pts[0], m, pts[2]])
        f, e = at(mid), 1e-4
        if f is None:
            return False
        gx, gy = at([mid[0] + e, mid[1]]), at([mid[0], mid[1] + e])
        a, c = (gx[0][0] - f[0][0]) / e, (gx[0][1] - f[0][1]) / e
        b, d = (gy[0][0] - f[0][0]) / e, (gy[0][1] - f[0][1]) / e
        det = a * d - b * c
        if abs(det) < 1e-9:
            return False
        u, v = ds[0][0] - f[0][0], ds[0][1] - f[0][1]
        mid = [mid[0] + (d * u - b * v) / det, mid[1] + (a * v - c * u) / det]
        if math.dist(mid, pts[1]) > 4 * reach:
            return False
    return math.dist(mid, pts[1]) <= reach and near(fit_derivatives([pts[0], mid, pts[2]]), ds)


def fit_derivatives(pts):
    """The end derivatives (per unit of the 0-1 parameter) of the natural cubic through 2-D `pts` at centripetal
    parameters, as Onshape's free sketch spline; None for fewer than 3 points or coincident ones."""
    try:
        P = [(float(p[0]), float(p[1])) for p in pts]
    except (TypeError, ValueError, IndexError):
        return None
    n = len(P)
    if n < 3:
        return None
    w = [math.hypot(P[k + 1][0] - P[k][0], P[k + 1][1] - P[k][1]) ** 0.5 for k in range(n - 1)]
    if min(w) <= 0:
        return None
    total = sum(w)
    h = [v / total for v in w]
    # Second derivatives M (M0 = Mn-1 = 0) by the tridiagonal system, per coordinate.
    out = []
    for c in range(2):
        y = [p[c] for p in P]
        a, b, r = [0.0] * n, [1.0] * n, [0.0] * n
        cc = [0.0] * n
        for k in range(1, n - 1):
            a[k], b[k], cc[k] = h[k - 1], 2 * (h[k - 1] + h[k]), h[k]
            r[k] = 6 * ((y[k + 1] - y[k]) / h[k] - (y[k] - y[k - 1]) / h[k - 1])
        for k in range(1, n):
            m = a[k] / b[k - 1]
            b[k] -= m * cc[k - 1]
            r[k] -= m * r[k - 1]
        M = [0.0] * n
        M[n - 1] = r[n - 1] / b[n - 1]
        for k in range(n - 2, -1, -1):
            M[k] = (r[k] - cc[k] * M[k + 1]) / b[k]
        d0 = (y[1] - y[0]) / h[0] - h[0] * (2 * M[0] + M[1]) / 6
        d1 = (y[n - 1] - y[n - 2]) / h[n - 2] + h[n - 2] * (M[n - 2] + 2 * M[n - 1]) / 6
        out.append((d0, d1))
    return [[out[0][0], out[1][0]], [out[0][1], out[1][1]]]


def cloud_menu(a, b):
    """A menu that lost live's cloud-only rows ([`normalize_live`]): the row under a pointer that didn't move isn't
    compared (the shorter menu may fit where live's had to move under the pointer)."""
    la, lb = (a or {}).get("list"), (b or {}).get("list")
    if isinstance(la, dict) and la.pop("moved", False) and isinstance(lb, dict):
        lb["highlighted"] = la.get("highlighted")


def select_submenu_unread(a, b):
    """Select ▸ (or Edit sketches ▸) open over a menu: live's recorder (since 11-29) reads its menu with the Select row
    highlighted, ours the submenu (sel27-select-menu-top-face s3; the 11-12 takes read the submenu, as ours). Ours'
    submenu stands for that reading."""
    la, lb = (a or {}).get("list"), (b or {}).get("list")
    if not (isinstance(la, dict) and isinstance(lb, dict) and la.get("kind") == lb.get("kind") == "context-menu"):
        return
    rows, hl, sub = la.get("rows") or [], la.get("highlighted"), lb.get("rows") or []
    if not (isinstance(hl, int) and 0 <= hl < len(rows) and sub):
        return
    # Edit sketches ▸ (es233-bs-click-1 s21) is read the same way.
    if (rows[hl] == "Select" and sub[-1] == "Create selection…") or (
            rows[hl] == "Edit sketches" and all(r.startswith("Edit Sketch ") for r in sub)):
        b["list"] = la


def select_other_as_set(a, b):
    """Select other's list compares as a set with live's first entry first: live's order of the rest varies at the
    same pixel (sel27-other-key-boss and sel27-other-twice-cycles at the boss face, 1107,487; also -keeps-pick,
    -rclick-overlap), its first entry doesn't (lead 11-30)."""
    la, lb = (a or {}).get("list"), (b or {}).get("list")
    if not (isinstance(la, dict) and isinstance(lb, dict) and la.get("kind") == lb.get("kind") == "select-other"):
        return
    ra, rb = la.get("rows") or [], lb.get("rows") or []
    if ra and rb and ra[0] == rb[0] and sorted(ra) == sorted(rb):
        lb["rows"] = ra
    # The Select other panel's text is the same list.
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    if not (isinstance(da, dict) and isinstance(db, dict) and da.get("title") == db.get("title") == "Select other"):
        return
    ta, tb = da.get("text") or [], db.get("text") or []
    if ta and tb and ta[0] == tb[0] and sorted(ta) == sorted(tb):
        db["text"] = ta


def drawing_menu_hover(a, b):
    """A drawing panel's list (Graebert's "<control>_Menu"): live's recorder never reads its hovered row (32 of 32
    readings -1, drw-gtol-type-list s5 after a drag down its rows), so ours' isn't compared."""
    la, lb = (a or {}).get("list"), (b or {}).get("list")
    if isinstance(la, dict) and la.pop("hover_unread", False) and isinstance(lb, dict):
        lb["highlighted"] = la.get("highlighted")


# Live's drawing reader counted orange pixels inside a view's box a pixel short before 11-14 (live2): an edge on the box
# (block-drawing's Front top edge, picked first in a Dimension tool) read as no selection. Ours' Dimension picks aren't
# compared against those takes until they are re-recorded.
DIM_PICK_READ_SINCE = "2026-11-14T00:00:00Z"


def old_dimension_pick(a, b, recorded):
    if recorded >= DIM_PICK_READ_SINCE:
        return
    la, lb = ((a or {}).get("drawing") or {}), ((b or {}).get("drawing") or {})
    if "imension" in str(lb.get("tool") or "") and la.get("selection") == [] and isinstance(lb.get("selection"), list):
        lb["selection"] = [x for x in lb["selection"] if not (isinstance(x, dict) and x.get("kind") == "EDGE")]


def panel_list_over_view(a, b):
    """A list a drawing panel opened over a view: live's selection reader counts its pixels inside the view's box and says
    EDGE <view> while it is open (live2 drw-note-panel-dropdowns s34: the Note editor's 22-row Insert drawing property
    list over Front, [] again once closed). Ours draws its list as a menu, so such an EDGE isn't compared."""
    la, lb = ((a or {}).get("drawing") or {}), ((b or {}).get("drawing") or {})
    panel = ((a or {}).get("dialog") or {}).get("kind") in ("cell-format", "drawing-panel")
    if not (panel and isinstance((a or {}).get("list"), dict) and isinstance(la.get("selection"), list) and isinstance(lb.get("selection"), list)):
        return
    if not any(isinstance(x, dict) and x.get("kind") == "EDGE" for x in lb["selection"]):
        la["selection"] = [x for x in la["selection"] if not (isinstance(x, dict) and x.get("kind") == "EDGE")]


def panel_fields_unread(a, b, recorded, recorder):
    """A drawing panel's fields: live's recorder read none before 11-10 (drw-inspection-table-export-csv, 11-07:
    "fields": []) and a panel's checkboxes from 11-14 on (live2's reader; drw-section-vertical 11-12: "fields": []), so
    ours' aren't compared against a take that read none before 11-15, or by a recorder without live2's reader (none of
    its eight drawing takes reads a panel's fields: drw-custom-table-add, 11-20)."""
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    if (recorded < "2026-11-15" or "live2" not in recorder) and isinstance(da, dict) and isinstance(db, dict) and da.get("kind") == "drawing-panel" and not da.get("fields") and db.get("fields"):
        db["fields"] = []


def select_unread(a, b, step, field=None):
    """A field's drop-down list where live's recorder read neither the panel nor a list (the documents page's Advanced
    search before 11-15: docs-adv-state-list, docs-adv-type-list read null throughout; a native select's list isn't in
    its page): ours' list isn't compared. So for a native select of an open panel, from its click (`field`) until the
    next click or key (cell217-font-list: the Cell panel's Font)."""
    da = (a or {}).get("dialog") if isinstance(a, dict) else None
    if field and isinstance(da, dict) and isinstance(b, dict) and a.get("list") is None and b.get("list") is not None \
            and any(isinstance(f, dict) and f.get("label") == field and f.get("kind") == "select" for f in da.get("fields") or []):
        b["list"] = None
        return
    on = (step or {}).get("on")
    if (step or {}).get("do") != "click" or not (isinstance(on, dict) and isinstance(on.get("field"), str)):
        return
    if isinstance(a, dict) and isinstance(b, dict) and a.get("list") is None and a.get("dialog") is None and b.get("dialog") is None and b.get("list") is not None:
        b["list"] = None


def box_selection_order(a, b, boxed):
    """The selection after a drag (a box select) until the next click: live lists the boxed entities in its own
    id order, ours in pick order, so they compare as a set of kind and owner (drag16-ps-box-*)."""
    if not boxed:
        return
    for side in (a, b):
        sel = side.get("selection") if isinstance(side, dict) else None
        if isinstance(sel, dict) and isinstance(sel.get("items"), list) and all(isinstance(i, dict) for i in sel["items"]):
            sel["items"] = sorted(sel["items"], key=lambda i: (str(i.get("kind")), str(i.get("owner"))))


def deleted_paint_read(a, b, paint):
    """A step after a menu's Delete, before the next click: live's recorder reads the deleted item's left-over paint as
    the selection it had before (`paint`); ours, repainted at once, reads what is there. Not compared while live's
    reading is that paint."""
    if not paint or not (isinstance(a, dict) and isinstance(b, dict)):
        return
    da, db = a.get("drawing"), b.get("drawing")
    if isinstance(da, dict) and isinstance(db, dict) and da.get("selection") == paint:
        db["selection"] = da["selection"]


def document_loading(a, b):
    """A document live's recorder read before its page had loaded (docs-doc-menu-versions-and-history: Versions and
    history from the documents page, read at once: no workspace, no tabs, no features yet), where ours has it open:
    the document's state isn't compared that step."""
    if not (isinstance(a, dict) and isinstance(b, dict)):
        return
    da, db = a.get("document"), b.get("document")
    if isinstance(da, dict) and da.get("workspace") is None and da.get("tabs") == [] and isinstance(db, dict) and db.get("workspace"):
        for k in ("document", "features", "parts", "partsHeading"):
            if k in a:
                b[k] = a[k]


def texts_late(a, b, later):
    """Annotation texts live's drawing data takes up to two steps late (`later`: its next states' texts; a palette's
    edit is written ~0.6 s after the Esc that closes it, live drw-hole-callout-palette): where ours differs, live's next
    different text is compared instead."""
    la, lb = ((a or {}).get("drawing") or {}).get("annotations"), ((b or {}).get("drawing") or {}).get("annotations")
    if not (isinstance(la, list) and isinstance(lb, list) and len(la) == len(lb)):
        return
    for k, (x, y) in enumerate(zip(la, lb)):
        if not (isinstance(x, dict) and isinstance(y, dict)) or x.get("text") == y.get("text"):
            continue
        nxt = next((t[k] for t in (later or []) if len(t) == len(la) and t[k] is not None and t[k] != x.get("text")), None)
        if nxt is not None:
            x["text"] = nxt


def recorder_form(b, live):
    """Ours reports a panel as live's recorder reads it since 2026-11-15.1 (its controls: the Cell panel's
    "cell-format") with `old`, the reading of older recorders (its texts); a take from before gets `old`. Likewise a
    dropdown open over the drawing (`drawing`), which older recorders didn't read."""
    m = re.search(r"live2 (\d{4}-\d\d-\d\d)\.(\d+)", str(((live or {}).get("app") or {}).get("recorder") or ""))
    new = m is not None and (m.group(1), int(m.group(2))) >= ("2026-11-15", 1)
    # A dropdown open over the drawing: older recorders didn't see it.
    lst = (b or {}).get("list")
    if isinstance(lst, dict) and lst.pop("drawing", False) and not new:
        b["list"] = None
    # What only the 11-15 recorder reads (`new`: a datum target's anchor) or only older ones (`old`: the Projected
    # tool's parent as EDGE, the 11-15 one VIEW).
    sel = ((b or {}).get("drawing") or {}).get("selection")
    if isinstance(sel, list):
        def kept(x):
            if not isinstance(x, dict):
                return True
            n, o = x.pop("new", False), x.pop("old", False)
            # Read only by recorders from that version on (`since`: a selected table, live2 2026-11-18.1).
            since = x.pop("since", None)
            if since and not (m is not None and (m.group(1), int(m.group(2))) >= tuple([since.split(".")[0], int(since.split(".")[1])])):
                return False
            return not (n and not new) and not (o and new)
        sel[:] = [x for x in sel if kept(x)]
    # The Appearance editor: read as its colour fields since live2 2026-11-27.4 (README "The Appearance editor"), as a
    # feature dialog before (ours' `feature`).
    d = (b or {}).get("dialog")
    if isinstance(d, dict) and d.get("kind") == "appearance" and "feature" in d:
        feature = d.pop("feature")
        if not (m is not None and (m.group(1), int(m.group(2))) >= ("2026-11-27", 4)):
            b["dialog"] = feature
    d = (b or {}).get("dialog")
    if not isinstance(d, dict):
        return
    full = m is not None and (m.group(1), int(m.group(2))) >= ("2026-11-17", 3)
    panel_text_form(d, full)
    # Text inputs with a placeholder are fields since 2026-11-17.7 (live2: Section id, Detail id).
    if not (m is not None and (m.group(1), int(m.group(2))) >= ("2026-11-17", 7)):
        for x in [d, d.get("old")]:
            if isinstance(x, dict) and isinstance(x.get("fields"), list):
                x["fields"] = [f for f in x["fields"] if not (isinstance(f, dict) and f.get("kind") == "text" and "placeholder" in f)]
    if "old" not in d:
        return
    old = d.pop("old")
    if not new:
        panel_text_form(old, full)
        b["dialog"] = old


def panel_text_form(d, full):
    """A drawing panel's `text` as live's recorder reads it: before 2026-11-17.3 the first 30 lines with each select's
    options (ours lists their indices in `options`), from it without the options (the fields hold the values) and at
    most 120 (live 11-17: the Font list's 22 options filled the 30, drw-dprops-chamfer)."""
    if not isinstance(d, dict) or d.get("kind") != "drawing-panel" or not isinstance(d.get("text"), list):
        return
    opts = set(d.pop("options", None) or [])
    if full:
        d["text"] = [t for i, t in enumerate(d["text"]) if i not in opts][:120]
    else:
        d["text"] = d["text"][:30]


def hole_callout_export_text(a, b):
    """A hole callout's text in live's drawing data is its count and diameter alone ("3X %%c.197", live 11-15: no THRU,
    depth or end type in the export), where ours is the whole callout ("3X ⌀.197 THRU"): ours is compared up to live's."""
    la, lb = ((a or {}).get("drawing") or {}).get("annotations"), ((b or {}).get("drawing") or {}).get("annotations")
    if not (isinstance(la, list) and isinstance(lb, list)):
        return
    for x, y in zip(la, lb):
        if isinstance(x, dict) and isinstance(y, dict) and x.get("kind") == y.get("kind") == "callout":
            tx, ty = x.get("text"), y.get("text")
            if isinstance(tx, str) and isinstance(ty, str) and "⌀" in tx and ty.startswith(tx + " "):
                y["text"] = tx
            # With its dual shown, live's text is the bracketed dual alone, without the count ("[⌀5.00 THRU]", live2
            # drw-hcallout-palette-dual), where ours is the whole callout ("[3X ⌀5.00 THRU] 3X ⌀.197 THRU").
            elif isinstance(tx, str) and isinstance(ty, str) and tx.startswith("[") and tx.endswith("]"):
                dual = re.sub(r"^\[\d+[Xx-] ", "[", ty.split("] ")[0] + "]") if ty.startswith("[") else None
                if dual == tx:
                    y["text"] = tx


def section_cut_point_read(a, b):
    """A section's parent read EDGE while ours has nothing of it selected: live leaves an orange dot on the cutting
    line's picked point inside the parent's box (from the Section view tool's click on), which its reader takes for a
    picked edge (live2 section-q (1),
    drw-section-edit-depth-direction: Top's clicked edge is drawn black)."""
    da, db = (a or {}).get("drawing"), (b or {}).get("drawing")
    if not (isinstance(da, dict) and isinstance(db, dict) and isinstance(da.get("selection"), list) and isinstance(db.get("selection"), list)):
        return
    parents = {v.get("parent") for v in da.get("views") or [] if isinstance(v, dict) and v.get("kind") == "section"}
    picking = da.get("tool") == "Section view"
    ours = {x.get("owner") for x in db["selection"] if isinstance(x, dict)}
    da["selection"] = [x for x in da["selection"] if not (isinstance(x, dict) and x.get("kind") == "EDGE" and (picking or x.get("owner") in parents) and x.get("owner") not in ours)]


def midpoint_named_edge(a, b):
    """Live's reader names a picked model edge's midpoint EDGE since 12-23 (POINT of EDGE before): its measure readout
    still says Point, with the midpoint's coordinates (hm1225-edgemid-face s111). An edge itself reads its Length."""
    la, lb = ((a or {}).get("selection") or {}).get("items"), ((b or {}).get("selection") or {}).get("items")
    if not (isinstance(la, list) and isinstance(lb, list) and len(la) == len(lb) == 1 and isinstance(la[0], dict) and isinstance(lb[0], dict)):
        return
    readout = ((a or {}).get("measure") or {}).get("readout") or [{}]
    edge, point = la[0], lb[0]
    if edge.get("kind") == "EDGE" and edge.get("owner") == point.get("owner") and (point.get("kind"), point.get("of")) == ("POINT", "EDGE") \
            and readout[0].get("name") == "Point":
        point["kind"] = "EDGE"
        point.pop("of")


def edge_without_kind(a, b):
    """A model edge picked in a sketch with no tool: live's reader gives no kind, the feature that made it as `owner` and
    its part as `name` (hm1224-edgecoin s266). The measure readout says whether both took the same edge."""
    la, lb = ((a or {}).get("selection") or {}).get("items"), ((b or {}).get("selection") or {}).get("items")
    if not (isinstance(la, list) and isinstance(lb, list) and len(la) == len(lb) == 1 and isinstance(la[0], dict) and isinstance(lb[0], dict)):
        return
    ra, rb = ((a.get("measure") or {}).get("readout"), (b.get("measure") or {}).get("readout"))
    if "kind" in la[0] and la[0]["kind"] is None and lb[0].get("kind") == "EDGE" and la[0].get("name") == lb[0].get("owner") and ra and ra == rb:
        la[0].clear()
        la[0].update(lb[0])


def light_frame_read(a, b):
    """A selected view ours marks `light` (its frame tan under the pointer, or a section, auxiliary or detail view):
    recorders before live2's of 2026-12-22 18:31 took it for an edge. A take that still says EDGE for it means the view."""
    la, lb = ((a or {}).get("drawing") or {}).get("selection"), ((b or {}).get("drawing") or {}).get("selection")
    if not isinstance(lb, list):
        return
    for x in lb:
        if isinstance(x, dict) and x.pop("light", False) and isinstance(la, list):
            edge, view = {"kind": "EDGE", "owner": x.get("owner")}, {"kind": "VIEW", "owner": x.get("owner")}
            if edge in la and view not in la and edge not in lb:
                x["kind"] = "EDGE"
    lb.sort(key=lambda x: (str(x.get("kind")), str(x.get("owner"))) if isinstance(x, dict) else ("", ""))


def hole_table_unread(a, b):
    """Live's reader names a selected BOM or revision table, never a hole table: with one placed it says nothing, while
    its shots show the table's orange frame (live2 2026-12-22 19:13, drw-hole-table s5-s6)."""
    la, lb = ((a or {}).get("drawing") or {}).get("selection"), ((b or {}).get("drawing") or {}).get("selection")
    if not (isinstance(la, list) and isinstance(lb, list)):
        return
    hole = lambda x: isinstance(x, dict) and x.get("kind") == "TABLE" and x.get("owner") == "Hole table"
    if not any(map(hole, la)):
        lb[:] = [x for x in lb if not hole(x)]


def frame_late_steps(steps):
    """The view a click or right-click is on, until a step moves the pointer, or "*" for those held in a drag until its
    release (view_frame_late), by step name."""
    late, clicked = {}, None
    for s in steps:
        do = s.get("do") if isinstance(s.get("do"), dict) else {}
        on = do.get("on") if isinstance(do.get("on"), dict) else {}
        if do.get("do") in ("click", "rclick"):
            clicked = on.get("view") if isinstance(on.get("view"), str) else None
        elif do.get("do") == "drag" and do.get("hold"):
            held = do.get("from") if isinstance(do.get("from"), dict) else {}
            of = [held.get("view")] + [held[k].get("view") for k in ("view_point", "view_edge") if isinstance(held.get(k), dict)]
            clicked = "*" if any(isinstance(v, str) for v in of) else None
        elif do.get("do") not in ("wait", "key", "type", "shot"):
            clicked = None
        if clicked:
            late[f"step {s.get('step')}"] = clicked
    return late


def view_frame_late(a, b, clicked):
    """A view clicked this step, or by an earlier one with no pointer move since (`clicked`): live draws its dark frame
    only after the click's read, by its next pointer move (live2 11-15: 0.25-0.4 s; drw-toolbar-tips-view-showhide: a
    right-clicked view still EDGE after a 1 s wait, VIEW once the menu's row is hovered), so its recorder says EDGE
    for that view where ours says VIEW (drw-views-shift-select-properties, drw-view-replicate-annotations). Every view
    held in a drag ("*") reads EDGE too, until the release (hm1224-drw-sectiondrag s94, hm1225-drw-detail3 s113,
    hm1224-drw-viewdrag s59 and -viewdrag2 s35 with two selected; both takes each)."""
    if not isinstance(clicked, str):
        return
    la, lb = ((a or {}).get("drawing") or {}), ((b or {}).get("drawing") or {})
    edges = [x for x in la.get("selection") or [] if isinstance(x, dict) and x == {"kind": "EDGE", "owner": x.get("owner")} and clicked in ("*", x["owner"])]
    if edges and isinstance(lb.get("selection"), list):
        as_live = lambda x: next((e for e in edges if x == {"kind": "VIEW", "owner": e["owner"]}), x)
        lb["selection"] = sorted(map(as_live, lb["selection"]), key=lambda x: (str(x.get("kind")), str(x.get("owner"))) if isinstance(x, dict) else ("", ""))


def sheets_ref_hover_after_menu(a, b, resting):
    """The Sheets panel's reference row reads "<part> In progress[ V1]" while hovered (drw-ref-pin-reference). Right
    after a menu item's click the pointer rests where the item was, over whichever row: Chrome hovers it or not by its
    own fake mouse events (live drw-sheet-rename: hovered; drw-sheet-properties: not), so a row's hover text there is
    not compared, until the pointer moves again (`resting`)."""
    if not resting:
        return
    for side in (a, b):
        d = (side or {}).get("dialog")
        if not isinstance(d, dict) or d.get("kind") != "drawing-panel" or not isinstance(d.get("text"), list):
            continue
        t = d["text"]
        hovered = {f"{t[i + 1]} In progress" for i in range(len(t) - 1) if t[i] == "In progress"}
        d["text"] = [x for x in t if not any(isinstance(x, str) and (x == h or x.startswith(h + " ")) for h in hovered)]


def menu_badges(a, b):
    """A menu row's badge (Releases ▸: "Released" on green) is read apart from its name, as `badges` (live2's recorder
    from 2026-11-14 on; null for a row without one): compared only when live's take has them, all-null as none."""
    la, lb = (a or {}).get("list"), (b or {}).get("list")
    if not isinstance(la, dict) or not isinstance(lb, dict):
        return
    if not any(la.get("badges") or []):
        la.pop("badges", None)
        lb.pop("badges", None)


# The scenarios' start documents (starts.json), read in main.
STARTS = {}


# Rows only a local app has (a document's file in the OS's file manager, the command line and coding agents; user 11-07):
# not compared.
LOCAL_ROWS = {"Show in folder", "Show in Explorer", "Show in Finder", "Install command line tool…", "Connect to coding agents…"}


# Rows that depend on what the clipboard held before the scenario (live's runner keeps one browser session, so a copy
# from an earlier scenario shows Paste into sketch in a later one): compared only in scenarios that copy something.
CLIPBOARD_ROWS = {"Paste into sketch", "Paste sketch", "Paste sketch entities", "Paste tab", "Paste inputs"}


def copies(live):
    """Whether a scenario copies something itself (a Copy… menu row or Ctrl/Cmd+C)."""
    for s in live.get("steps", []):
        do = s.get("do") or {}
        menu = str((do.get("on") or {}).get("menu") or "")
        if menu.startswith("Copy") or str(do.get("key", "")).lower() in ("mod+c", "ctrl+c", "cmd+c", "secondary-c"):
            return True
    return False


# Rows only Onshape's paid plans show (live's account is free: its Show analysis tools menu has no Thickness
# analysis); ours has them, as parity is behaviour, not a plan's limits. Not compared.
# The account menu's Company settings: a company plan's (live's account is free; ours keeps the company's settings).
PLAN_ROWS = {"Thickness analysis…", "Edit thickness analysis", "Turn thickness analysis off", "Company settings"}


def fold_start_edits(state):
    """A start's sketch is one history row in live's REST-built starts (and after a sketch's ✓ in the UI); ours' start
    builder adds its shapes in a second edit: its "<tab> :: Edit : <sketch>" right after "<tab> :: Insert feature :
    <sketch>" is folded into that row (on both sides)."""
    doc = (state or {}).get("document")
    rows = doc.get("history") if isinstance(doc, dict) else None
    if not isinstance(rows, list):
        return state
    # (Newest first: the edit is the row before its insert.)
    names = [r.get("name") if isinstance(r, dict) else None for r in rows]
    doc["history"] = [r for i, r in enumerate(rows) if not (isinstance(names[i], str) and " :: Edit : " in names[i] and i + 1 < len(rows) and names[i + 1] == names[i].replace(" :: Edit : ", " :: Insert feature : "))]
    return state


TEXT_TAGS = {"input", "textarea", "select"}


def no_field_focus(focus):
    """Whether no text field has the keyboard: "none", or "other" on a button, a row, a menu (live: Chrome focuses a
    clicked button; ours' buttons take no focus), or a feature dialog's button or link ("field" with tag button / a:
    vs-insert-help, vs-insert-version-graph), or a checkbox. Two such are compared as equal (README "Focus")."""
    if not isinstance(focus, dict):
        return focus is None
    if focus.get("kind") == "none":
        return True
    if focus.get("kind") == "field" and focus.get("tag") in ("button", "a") and not focus.get("text"):
        return True
    # A native <select> holding the keyboard (its value is the field's state, compared there; live reads Angular's
    # "0: hertz" as its text: doc-units-workspace-units-frequency-unit, prefs-units-frequency).
    if focus.get("tag") == "select":
        return True
    # A checkbox (an <input> whose value reads "on", no text selection: live ver-branch-no-open).
    if focus.get("tag") == "input" and focus.get("text") in ("on", "off") and focus.get("selection") in (None, [None, None]):
        return True
    return focus.get("kind") == "other" and focus.get("tag") not in TEXT_TAGS and not focus.get("text") and focus.get("selection") in (None, [None, None])


def same_fieldless_focus(a, b):
    """Live's and ours' focus when neither has a text field: ours takes live's (the rule above)."""
    if isinstance(a, dict) and isinstance(b, dict) and no_field_focus(a.get("focus")) and no_field_focus(b.get("focus")):
        b["focus"] = a.get("focus")
    return b


def button_focused(a, b, after_button):
    """After a click on a dialog's button live's Chrome focuses the button (no field); ours keeps its query field active
    (a selection box: no text). Ours takes live's (README "Focus"; qa EXTRUDE-OPEN-SKETCH-FOCUS: ✓ on a failing Extrude)."""
    if not (after_button and isinstance(a, dict) and isinstance(b, dict) and no_field_focus(a.get("focus"))):
        return
    f = b.get("focus")
    if isinstance(f, dict) and f.get("kind") == "field" and f.get("tag") not in TEXT_TAGS and f.get("text") is None and f.get("selection") is None:
        b["focus"] = a.get("focus")


def unnamed_at_open(a, b, at_tool):
    """At the click on a tool live's dialog reads the feature's bare name for a frame before it is numbered ("Isocline",
    then "Isocline 1": il118-sphere-split-30 s3); ours is numbered at once. Ours takes live's title there."""
    da, db = a.get("dialog"), b.get("dialog")
    if not (at_tool and isinstance(da, dict) and isinstance(db, dict) and isinstance(da.get("title"), str)):
        return
    t = da["title"]
    if not re.fullmatch(re.escape(t) + r" \d+", str(db.get("title"))):
        return
    numbered = db["title"]
    db["title"] = t
    f = b.get("focus")
    if isinstance(f, dict) and f.get("dialog") == numbered:
        f["dialog"] = t


def steps_after_split(live, steps):
    """The steps from a Split's ✓ on: live's recorder keeps the owner names parts had before the Split renamed them
    (live core/split-names-1206: the tool, "Part 1" in the Parts list, read as "Part 2"; sp209-split-twice s29)."""
    out, split, prev = set(), False, live.get("start")
    for s in steps:
        do = s.get("do") if isinstance(s.get("do"), dict) else {}
        on = do.get("on") if isinstance(do.get("on"), dict) else {}
        title = str(((prev or {}).get("dialog") or {}).get("title") or "")
        ok = (do.get("do") == "click" and on.get("button") == "ok") or (do.get("do") == "key" and do.get("key") == "Enter")
        split = split or (ok and re.fullmatch(r"Split \d+", title) is not None)
        if split:
            out.add(f"step {s.get('step')}")
        prev = s.get("state") if "state" in s else prev
    return out


def unowned_selection(a, b):
    """The selection's items compared by kind, their owners blanked (see steps_after_split)."""
    for side in (a, b):
        if not isinstance(side, dict) or side.get("selection") is None:
            continue
        side["selection"] = sel = json.loads(json.dumps(side["selection"]))
        items = sel.get("items") if isinstance(sel, dict) else sel
        for it in items if isinstance(items, list) else []:
            if isinstance(it, dict) and "owner" in it:
                it["owner"] = None


def renamed_feature_owner(a, b):
    """A feature renamed while selected: live's reader goes on naming its owner as it was, though its row, still
    selected, has the new name (hm1222-userflow5 s191, "Revolute 1" renamed "Arm hinge"). Ours' name is taken for it
    where it is that of live's one selected row and live's is on no row at all."""
    ia, ib = (((x or {}).get("selection") or {}).get("items") if isinstance(x, dict) else None for x in (a, b))
    if not (isinstance(ia, list) and isinstance(ib, list) and len(ia) == len(ib) == 1):
        return
    x, y = ia[0], ib[0]
    if not (isinstance(x, dict) and isinstance(y, dict) and x.get("kind") == "FEATURE" == y.get("kind") and x.get("owner")):
        return
    rows = [r for r in ((a.get("features") or {}).get("rows") or []) if isinstance(r, dict)]
    if [r.get("name") for r in rows if r.get("selected")] == [y.get("owner")] and all(r.get("name") != x["owner"] for r in rows):
        y["owner"] = x["owner"]


def created_feature_owner(a, b):
    """A feature picked in the list that the take created: live's reader names no owner for it (its names come from the
    document as opened: mistake-extrude-open-sketch s12, mistake-sketch-gap-profile-extrude s13; features there before
    the take have theirs). Ours' owner isn't compared where live's is null. Nor a face of a sketch the take made: live's
    reader names it by its body, "Sketch" (maker-extrude-offset-ring s18, sketch-used-select-submenu-line s40)."""
    ia, ib = (((x or {}).get("selection") or {}).get("items") if isinstance(x, dict) else None for x in (a, b))
    if not (isinstance(ia, list) and isinstance(ib, list) and len(ia) == len(ib)):
        return
    for x, y in zip(ia, ib):
        if isinstance(x, dict) and isinstance(y, dict) and x.get("kind") == "FEATURE" == y.get("kind") and x.get("owner") is None:
            y["owner"] = None
        if isinstance(x, dict) and isinstance(y, dict) and x.get("kind") == "FACE" == y.get("kind") and x.get("owner") == "Sketch" \
                and re.fullmatch(r"Sketch \d+", str(y.get("owner"))):
            y["owner"] = "Sketch"


def animation_value(state):
    dialog = (state or {}).get("dialog")
    if not isinstance(dialog, dict) or dialog.get("title") != "Animate mate":
        return None
    return next((f for f in dialog.get("fields") or [] if isinstance(f, dict) and f.get("label") == "Current value" and str(f.get("text") or "").strip()), None)


def insert_pending_unsaved(a, b):
    """A part picked in Insert and not placed yet: live's list shows its row, its saved assembly (where the places are
    read) gets it with ✓ (asm-insert-ok-pending s2-s4). The rows are compared; the place once live has one."""
    for s in (a, b):
        if not isinstance(s.get("dialog"), dict) or s["dialog"].get("title") != "Insert parts and assemblies" or not isinstance((s.get("assembly") or {}).get("instances"), list):
            return
    rows = {r.get("name") for r in (a.get("features") or {}).get("rows") or [] if isinstance(r, dict)}
    saved = {i.get("name") for i in a["assembly"]["instances"]}
    b["assembly"] = dict(b["assembly"], instances=[i for i in b["assembly"]["instances"] if i.get("name") in saved or i.get("name") not in rows])


def same_animation_moment(a, b):
    """A mate being animated, or stopped, stands wherever the reading or the Stop caught it (live asm433-rev-animate-play:
    334.8, 93.6, 264, 187.2 deg at four readings): once both have played, ours takes live's value (the unit is compared)
    and the moving parts' places."""
    va, vb = animation_value(a), animation_value(b)
    if not va or not vb or str(va["text"]).split()[-1] != str(vb["text"]).split()[-1]:
        return
    vb["text"] = va["text"]
    rows = lambda s: [r for r in ((s.get("assembly") or {}).get("instances") or []) if isinstance(r, dict)]
    places = {r.get("name"): r.get("transform") for r in rows(a) if not r.get("fixed")}
    for r in rows(b):
        if not r.get("fixed") and r.get("name") in places:
            r["transform"] = places[r["name"]]


def sorted_child_rows(fields):
    out, run = [], []
    for f in fields + [None]:
        if isinstance(f, dict) and f.get("child") is True:
            run.append(f)
            continue
        out += sorted(run, key=lambda x: str(x.get("label")))
        run = []
        if f is not None:
            out.append(f)
    return out


def drop_rows(state, drop):
    lst = (state or {}).get("list")
    if not isinstance(lst, dict) or lst.get("kind") != "context-menu":
        return state
    rows = lst.get("rows") or []
    hl = lst.get("highlighted")
    hl_row = rows[hl] if isinstance(hl, int) and 0 <= hl < len(rows) else None
    lst["rows"] = [r for r in rows if r not in drop]
    lst["highlighted"] = kept_index(rows, hl, drop, lst["rows"], hl_row)
    return state


def kept_index(rows, hl, dropped, kept, hl_row):
    """The highlighted row's index once `dropped` rows are gone: by position (rows can repeat: a function's overloads,
    fs-ac-fn-overloads), else by its text after a renaming; None when it was dropped."""
    if isinstance(hl, int) and 0 <= hl < len(rows) and rows[hl] not in dropped and len(kept) == sum(1 for r in rows if r not in dropped):
        return sum(1 for r in rows[:hl] if r not in dropped)
    return kept.index(hl_row) if hl_row in kept else None


# The Insert dialog's fixed text (live reads its rows too, but its lane document holds other runs' studios). Not the
# search box: live's runner types the start studio's name there to find it (asm-insert-spline-part-ok s2), ours finds
# it without (ASM-INSERT-DIALOG-LIST, ASM-INSERT-PANEL-PART-LIST).
INSERT_FIXED = {"Current document", "Other documents", "Standard content", "Part Studios", "Assemblies"}
# Panels live's recorder read only from these times on: ours isn't compared against older takes there.
PANELS_READ_SINCE = {"Insert parts and assemblies": "2026-11-09T00:00", "Named views": "2026-11-12T00:00", "Material": "2026-11-12T00:00", "Dependencies of": "2026-11-12T00:00"}


def panel_read_since(title):
    """When live's recorder started reading a panel (a "Dependencies of …" panel by its prefix)."""
    title = str(title or "")
    return PANELS_READ_SINCE.get(title) or next((v for k, v in PANELS_READ_SINCE.items() if k.endswith(" of") and title.startswith(k + " ")), "")


def reference_manager_as_panel(a, b):
    """Live's recorder reads the Reference manager as a panel of texts in its recordings from 2026-11-10 on (before, as a
    feature dialog with tabs and fields): ours' dialog put in that form when live's is."""
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    # From 2026-12-23 on the dialog has only the tabs, and its texts and checkboxes are under `panels`
    # (frame-feature-menu-update-linked). The button's label, last there, isn't in ours' state.
    pn = next((p for p in (a or {}).get("panels") or [] if isinstance(p, dict) and p.get("id") == "external-reference-update-dialog"), None)
    if pn and isinstance(da, dict) and da.get("kind") == "feature" and da.get("title") is None and not da.get("fields"):
        text, boxes = str(pn.get("text") or "").split(" / "), [i.get("value") for i in pn.get("inputs") or []]
        text = text[1:-1] if text[-1] in ("Update all", "Update selected") else text[1:]
        if any(t.get("label") == "Selective update" and t.get("selected") for t in da.get("tabs") or []):
            rows = [i - 2 for i, t in enumerate(text) if t == "\u21e8"]
            for i, on in reversed(list(zip(rows, boxes))):
                text.insert(i, "[x] " if on else "[ ] ")
        da = a["dialog"] = {"kind": "panel", "title": pn.get("title"), "text": text}
    if not (isinstance(da, dict) and isinstance(db, dict) and da.get("title") == db.get("title") == "Reference manager"
            and da.get("kind") == "panel" and db.get("kind") == "feature"):
        return b
    text = [t.get("label") for t in db.get("tabs") or []]
    for f in db.get("fields") or []:
        if f.get("kind") == "text":
            text.append(f.get("label"))
            continue
        if f.get("kind") == "boolean":
            text.append("[x] " if f.get("checked") else "[ ] ")
        text.append(f.get("label"))
        text += [t for t in re.split(r"\s+(\u21e8)\s+", str(f.get("text") or "")) if t]
    text.append(db.get("okLabel"))
    return dict(b, dialog={"kind": "panel", "title": "Reference manager", "text": [t for t in text if t is not None]})


def material_as_panel(a, b):
    """Live's recorder reads the Material panel in full (kind "material": tabs, fields, "assigned", the list's choices) in
    its recordings from runner 2026-11-14.11 on; before, as a panel of texts (its tabs, the picker's text, "No material
    assigned"): ours' put in that form when live's is."""
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    # Live's panel still loading its library (no tabs, no fields; material-custom-tab-cancel's step 2, its tabs 1.5 s
    # later): its wait, not a state of its own; ours, drawn at once, is read as that.
    # Live's Material dialog has had a Variable tab since 12-12 (ev1212-view-menu-assign-material-escape); the takes to
    # 12-10 show Library and Custom alone.
    if isinstance(da, dict) and isinstance(db, dict) and [t.get("label") for t in da.get("tabs") or []] == ["Library", "Custom"]:
        db = dict(db, tabs=[t for t in db.get("tabs") or [] if t.get("label") != "Variable"])
        b = dict(b, dialog=db)
    if isinstance(da, dict) and isinstance(db, dict) and da.get("kind") == "material" == db.get("kind") and not da.get("tabs") and not da.get("fields"):
        return dict(b, dialog={k: (da[k] if k in ("tabs", "fields") else db.get(k)) for k in da})
    if not (isinstance(da, dict) and isinstance(db, dict) and da.get("kind") == "panel" and da.get("title") == "Material"
            and db.get("kind") == "material"):
        return b
    text = ["Library", "Custom"]
    custom = any(t.get("selected") for t in db.get("tabs") or [] if t.get("label") == "Custom")
    if not custom:
        text += [f.get("value") for f in db.get("fields") or [] if f.get("label") == "Material"]
        if db.get("assigned"):
            text.append(db["assigned"])
    return dict(b, dialog={"kind": "panel", "title": "Material", "text": text})


def camera_compared(state):
    """`camera` (live's recorder since 2026-11-12): compared by where it looks from, its view direction and up to 3
    decimals, and its projection; zoom and the window's size are each side's own."""
    c = (state or {}).get("camera")
    if not isinstance(c, dict):
        return state
    r = lambda v: [round(x, 3) + 0.0 for x in v] if isinstance(v, list) else v
    return dict(state, camera={"direction": r(c.get("direction")), "up": r(c.get("up")), "orthographic": c.get("orthographic")})


def last_digit_camera(a, b):
    """Two views within one in the third decimal of each other are one view: a right-drag's end rounds either way
    (vw388-previous-view s3: 0.291 / 0.292), as a measure readout's last digit (shown_digit_readouts)."""
    x, y = (a or {}).get("camera"), (b or {}).get("camera")
    if not (isinstance(x, dict) and isinstance(y, dict)):
        return
    pairs = [(p, q) for k in ("direction", "up") for p, q in zip(x.get(k) or [], y.get(k) or [])]
    if len(pairs) == 6 and all(abs(p - q) < 0.0015 for p, q in pairs):
        y["direction"], y["up"] = x["direction"], x["up"]


def unknown_picks(a, b):
    """A start feature's pick built over REST by a point ("edge through [...]") reads "Unknown of Extrude 1" in live's
    chips (fillet-edit-cancel-keeps); a user's pick never does: ours' "Edge of Extrude 1" is the same pick."""
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    if not (isinstance(da, dict) and isinstance(db, dict)):
        return a
    fields = []
    for x, y in zip(da.get("fields") or [], db.get("fields") or []):
        if isinstance(x, dict) and isinstance(y, dict) and isinstance(x.get("items"), list) and isinstance(y.get("items"), list) and len(x["items"]) == len(y["items"]):
            same = lambda u, v: u == v or (isinstance(u, str) and isinstance(v, str) and u.startswith("Unknown of ") and re.fullmatch(r"(Edge|Face|Vertex) of " + re.escape(u[len("Unknown of "):]), v))
            x = dict(x, items=[v if same(u, v) else u for u, v in zip(x["items"], y["items"])])
        fields.append(x)
    return dict(a, dialog=dict(da, fields=fields + (da.get("fields") or [])[len(fields):]))


def old_workspace_labels(a, b):
    """The Create workspace modal's fields read before live's 2026-11-10 recorder (live 2418): the name unlabelled and
    the description by its hint; ours names them as the new one does."""
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    if not (isinstance(da, dict) and isinstance(db, dict) and str(da.get("title", "")).startswith("Create workspace from")):
        return b
    fa, fb = da.get("fields") or [], db.get("fields") or []
    old = {None: "Name", "Description cannot contain HTML.": "Description"}
    fields = [dict(y, label=x.get("label")) if isinstance(x, dict) and isinstance(y, dict) and old.get(x.get("label"), object()) == y.get("label") else y for x, y in zip(fa, fb)] + fb[len(fa):]
    return dict(b, dialog=dict(db, fields=fields))


MASS_VARIANCE = 1e-3


def mass_within_variance(a, b):
    """Live's Mass properties numbers are Parasolid's approximate nominal, ±0.08 % about the exact value (core 11-28:
    REST 33586.249 [33559.393, 33613.105] mm³; TICKETS MASS-PROPERTIES-VARIANCE-COMPARE): ours' value within 0.1 % of
    live's, in the same unit, reads as live's."""
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    if not (isinstance(da, dict) and isinstance(db, dict) and da.get("title") == db.get("title") == "Mass and section properties"):
        return b
    num = re.compile(r"^(-?[0-9][0-9,]*(?:\.[0-9]+)?)(.*)$")
    fields = []
    for x, y in zip(da.get("fields") or [], db.get("fields") or []):
        ma = num.match(str(x.get("text") or "")) if isinstance(x, dict) else None
        mb = num.match(str(y.get("text") or "")) if isinstance(y, dict) else None
        if ma and mb and ma.group(2) == mb.group(2) and x.get("label") == y.get("label"):
            va, vb = float(ma.group(1).replace(",", "")), float(mb.group(1).replace(",", ""))
            if abs(va - vb) <= MASS_VARIANCE * max(abs(va), abs(vb)):
                y = dict(y, text=x.get("text"))
        fields.append(y)
    fields += (db.get("fields") or [])[len(fields):]
    return dict(b, dialog=dict(db, fields=fields))


INSERT_TABS = ["Current document", "Other documents", "Standard content"]


def insert_as_panel(state):
    """Live's recorder 2026-11-27.3 reads the Insert panel as a feature dialog, untitled or titled by its list's first row (its tabs, the search box
    and the list's rows as boxes; TICKETS ASM-IMPORT-INSERT-AS-FEATURE): put back in the panel form every other take and
    ours read. The search box reads by its placeholder: live's runner types the start's name in it to find the Part
    Studio, a step of its own the scenarios don't have."""
    d = (state or {}).get("dialog")
    if not (isinstance(d, dict) and d.get("kind") == "feature" and [t.get("label") for t in d.get("tabs") or []][:3] == INSERT_TABS):
        return state
    text = [t.get("label") for t in d.get("tabs") or []]
    text += [f"({f.get('label')})" for f in d.get("fields") or [] if f.get("kind") == "string"]
    state["dialog"] = {"kind": "panel", "title": "Insert parts and assemblies", "text": text}
    return state


def clicked_caret(a, b, step):
    """A click on a text field leaves a caret where the pointer landed in its text: a caret on both sides in the same
    text reads as live's (export-stl-custom-deviation: live [0, 0], ours where the field's centre falls)."""
    on = (step or {}).get("on")
    fa, fb = (a or {}).get("focus"), (b or {}).get("focus")
    if not ((step or {}).get("do") == "click" and isinstance(on, dict) and "field" in on and isinstance(fa, dict) and isinstance(fb, dict)):
        return b
    sa, sb = fa.get("selection"), fb.get("selection")
    if fa.get("text") == fb.get("text") and isinstance(sa, list) and isinstance(sb, list) and len(sa) == len(sb) == 2 and sa[0] == sa[1] and sb[0] == sb[1]:
        fb["selection"] = sa
    return b


def undo_after_new_subassembly(a, b, step, since):
    """Live has no undo for Move to new subassembly; ours undoes it, an accepted difference (DECISIONS 2026-12-23): Undo
    on in ours alone reads as live's from that command until live's own Undo comes on. `since`: the scenario's flag."""
    on = (step or {}).get("on")
    if (step or {}).get("do") == "click" and isinstance(on, dict) and on.get("menu") == "Move to new subassembly":
        since["on"] = True
    ua, ub = (a or {}).get("undo"), (b or {}).get("undo")
    if not since.get("on") or not (isinstance(ua, dict) and isinstance(ub, dict)):
        return b
    if ua.get("undo"):
        since["on"] = False
        return b
    return dict(b, undo=dict(ub, undo=False))


def old_reader_variables(a, b):
    """Live's older recorder (states with no `configurations`) read no Part Studio configuration: `variables` null
    outside a Variable Studio. Ours' Part Studio reads null against it, its Variable table too (13 vs-ps-* takes of
    11-08 to 11-11): what the table holds is compared only against a newer take."""
    if not (isinstance(a, dict) and isinstance(b, dict)) or "configurations" in a or a.get("variables") is not None:
        return b
    v = b.get("variables")
    tabs = (b.get("document") or {}).get("tabs") or []
    in_part_studio = any(isinstance(t, dict) and t.get("active") and t.get("kind") == "partstudio" for t in tabs)
    if isinstance(v, dict) and (in_part_studio or not v.get("tables")):
        b["variables"] = None
    return b


def empty_feature_list(a, b):
    """A Variable Studio has no feature list: live's recorder since live2 12-16 reads its tab's empty one (hm1218-vars-c
    s4: rows [], no rollback bar), older ones and ours null."""
    if isinstance(a, dict) and isinstance(b, dict) and b.get("features") is None and a.get("features") == {"rows": [], "rollbackAfter": None}:
        return dict(b, features=a["features"])
    return b


def assembly_read_as_part_studio(a, b):
    """In an Assembly live's recorder reads the closed, empty Variable table of the Part Studio left before (no `assembly`
    key: tab46-delete-active-reorder s7; with one: cfg29-asm-change-configuration s25); ours reads no variables outside
    Part Studios and Variable Studios."""
    if not (isinstance(a, dict) and isinstance(b, dict)) or not isinstance(b.get("assembly"), dict):
        return b
    v = a.get("variables")
    if b.get("variables") is None and isinstance(v, dict) and not v.get("tables") and ("assembly" not in a or (v.get("configuration_panel") is False and not any(v.values()))):
        b["variables"] = v
    return b


def mates_read_from_the_tree(a, b):
    """Live's recorder of 11-29 read no mates where its list shows them ("Fastened 1" after a bolt inserted on a selected
    hole, sc17-edge-preselect-insert-ok s10, sc17-face-preselect-insert-ok): ours' are compared with live's list rows."""
    if not (isinstance(a, dict) and isinstance(b, dict)):
        return b
    x, y = a.get("assembly"), b.get("assembly")
    if not (isinstance(x, dict) and isinstance(y, dict)) or x.get("mates") != [] or not y.get("mates"):
        return b
    rows = [r.get("name") for r in ((a.get("features") or {}).get("rows") or []) if isinstance(r, dict)]
    at = next((i for i, n in enumerate(rows) if str(n).startswith("Mate features (")), None)
    if at is not None and rows[at + 1:at + 1 + len(y["mates"])] == [m.get("name") for m in y["mates"]] and rows[at] == f"Mate features ({len(y['mates'])})":
        y["mates"] = []
    return b


def variable_template_owner(a, b):
    """Live's reader names a rolled-back Variable feature by its name's template, never filled in (live2 hm1218-vars-e
    s81-89: "###name = #value"); ours by the feature's name."""
    sa, sb = (x.get("selection") if isinstance(x, dict) else None for x in (a, b))
    if not (isinstance(sa, dict) and isinstance(sb, dict)):
        return b
    ia, ib = sa.get("items") or [], sb.get("items") or []
    if len(ia) != len(ib) or not any(isinstance(x, dict) and x.get("owner") == "###name = #value" for x in ia):
        return b
    items = [dict(y, owner=x["owner"]) if isinstance(x, dict) and isinstance(y, dict) and x.get("owner") == "###name = #value"
             and x.get("kind") == y.get("kind") == "FEATURE" else y for x, y in zip(ia, ib)]
    return dict(b, selection=dict(sb, items=items))


def old_reader_measure_panel(a, b):
    """Live's older recorder (key-bracket-measure, 11-07) read neither the Part Studio's Measure panel nor its rows:
    `dialog` and `measure` null with the panel's field focused. Ours' panel reads null against it."""
    if not (isinstance(a, dict) and isinstance(b, dict)) or a.get("dialog") is not None or a.get("measure") is not None:
        return b
    d = b.get("dialog")
    if not (isinstance(d, dict) and d.get("kind") == "panel" and d.get("title") == "Measure"):
        return b
    if ((a.get("focus") or {}).get("label")) != "Select entities to measure":
        return b
    b["dialog"], b["dialogs"] = None, [x for x in b.get("dialogs") or [] if x != d]
    m = b.get("measure")
    if isinstance(m, dict) and m.get("panel") is not None:
        b["measure"] = None
    return b


def old_reader_insert_view(live, ours):
    """Insert view's orientation and simplification options: live's recorder listed them until 11-15 and reads the
    selects as fields since (live dr441-insert-diagonal, drw-insert-view-back): ours drops them (and the source, its
    `options` too) where live's doesn't list them."""
    ld, od = (live or {}).get("dialog"), (ours or {}).get("dialog")
    if not (isinstance(ld, dict) and isinstance(od, dict) and ld.get("title") == od.get("title") == "Insert view"):
        return ours
    if any(t in INSERT_VIEW_OPTIONS for t in ld.get("text") or []):
        return ours
    marked = set(od.pop("options", None) or [])
    od["text"] = [t for i, t in enumerate(od.get("text") or []) if i not in marked and t not in INSERT_VIEW_OPTIONS]
    return ours


def view_chooser_as_panel(a, b):
    """Insert view's chooser ("Select a part or assembly") open beside its panel: two takes of 12-10 (drw-chooser-sort,
    -config-caret) read the chooser as the dialog, every other take and ours the panel. Ours' chooser is its panel's
    `texts`: where they hold live's title and tabs, live's reading stands."""
    da, db = (a or {}).get("dialog"), (b or {}).get("dialog")
    if not (isinstance(da, dict) and isinstance(db, dict) and da.get("kind") == "feature" and db.get("title") == "Insert view"):
        return b
    title = next((p.get("title") for p in a.get("panels") or [] if p.get("id") == "_OSDRAWINGVIEW"), None)
    tabs = [t.get("label") for t in da.get("tabs") or []][:2]
    texts = db.get("texts") or []
    return dict(b, dialog=da) if title and len(tabs) == 2 and all(t in texts for t in [title, *tabs]) else b


def insert_panel(state):
    d = (state or {}).get("dialog")
    if isinstance(d, dict) and d.get("kind") == "panel" and d.get("title") == "Insert parts and assemblies":
        d["text"] = [t for t in d.get("text") or [] if t in INSERT_FIXED]
    return state


def company_row(state):
    """The account menu's "<company> company settings": live's company is its account's (Loopelf), ours the local user
    (whoever runs the suite): the row reads alike on both sides."""
    lst = (state or {}).get("list")
    if isinstance(lst, dict) and isinstance(lst.get("rows"), list):
        lst["rows"] = [re.sub(r"^.+ company settings$", "<company> company settings", r) if isinstance(r, str) else r for r in lst["rows"]]
    return state


def runner_names(state, start, live_side):
    """A panel's text naming the runners' own documents (asm-menu-change-configuration, -change-to-version): live2's
    document ("noshape ui parity live2-1") and ours (the start's name) read alike, and live2's Part Studio, which its
    runner names after the start, as ours' "Part Studio 1"."""
    # The export bubble names the Part Studio: live2's copy of the start ("start block Copy 2 - Part 1 is being
    # prepared…", export-stl-download), ours' "Part Studio 1".
    msg = (state or {}).get("message")
    if live_side and start and isinstance(msg, str):
        state["message"] = re.sub(rf"^start {re.escape(start)}( Copy \d+)? - ", "Part Studio 1 - ", msg)
    d = (state or {}).get("dialog")
    if not (isinstance(d, dict) and start):
        return state
    def name(t):
        if live_side and isinstance(t, str) and re.fullmatch(r"noshape ui parity( (live2|lane\d+)-\d+[a-z]?)?", t):
            return "<document>"
        # live2's per-start documents since 11-13 ("live2 uip block-drawing-v1 2026-11-13T19:06:18").
        if live_side and isinstance(t, str) and re.fullmatch(rf"live2 uip {re.escape(start)}( \S+)?", t):
            return "<document>"
        if live_side and t == f"start {start}":
            return "Part Studio 1"
        if not live_side and t == start:
            return "<document>"
        return t
    if d.get("kind") == "panel" and isinstance(d.get("text"), list):
        d["text"] = [name(t) for t in d["text"]]
    # A feature dialog's rows by their labels (the Reference manager's documents, drw-ref-selective-update-pin).
    if d.get("kind") == "feature" and isinstance(d.get("fields"), list):
        for f in d["fields"]:
            if isinstance(f, dict) and "label" in f:
                f["label"] = name(f["label"])
    return state


def drawn_rows_only(a, b):
    """Live's page draws a long feature list's rows on screen only (ver-show-more-changes: 25 of 62): ours is compared
    on those rows, and a rollback bar past them (which live's reader can't reach) isn't compared."""
    fa, fb = (a or {}).get("features"), (b or {}).get("features")
    if not (isinstance(fa, dict) and isinstance(fb, dict)):
        return b
    ra, rb = fa.get("rows") or [], fb.get("rows") or []
    if len(ra) < 20 or len(ra) >= len(rb) or [r.get("name") for r in ra] != [r.get("name") for r in rb[:len(ra)]]:
        return b
    fb = dict(fb, rows=rb[:len(ra)])
    shown = {r.get("name") for r in ra}
    if fa.get("rollbackAfter") is None and fb.get("rollbackAfter") not in shown:
        fb["rollbackAfter"] = None
    return dict(b, features=fb)


def scenario_start(name):
    try:
        return json.loads((ROOT / "tests" / "ui-parity" / f"{name}.json").read_text()).get("start")
    except (OSError, ValueError, TypeError):
        return None


# Live's current std release, the header of a new Feature Studio (core 8631c5717). Recordings keep the version of their
# day (3112 before 11-22), so the number is compared only in fs-open, against this (lead 11-22: a change is studios').
LIVE_FS_VERSION = 3132
FS_VERSION_CHECK = "fs-open"


def fs_version_line(state, scenario, is_live):
    """The "FeatureScript NNNN;" header's and std imports' version as `<v>`, except in FS_VERSION_CHECK, where live reads LIVE_FS_VERSION."""
    def sub(x):
        if isinstance(x, str):
            if scenario == FS_VERSION_CHECK and not is_live:
                return x
            n = str(LIVE_FS_VERSION) if scenario == FS_VERSION_CHECK else "<v>"
            x = re.sub(r"\bFeatureScript \d+;", f"FeatureScript {n};", x)
            return re.sub(r'(path : \\?"onshape/std/[\w/.]+\\?", version : \\?")\d+\.0', rf"\g<1>{n}.0", x)
        if isinstance(x, list):
            return [sub(v) for v in x]
        if isinstance(x, dict):
            return {k: sub(v) for k, v in x.items()}
        return x
    return sub(state)


def held_drawing_positions(steps, ours_steps):
    """While a drag is held in a drawing live's document still has every view and annotation where it was before (it
    writes them on release); ours reads where they are drawn. Ours takes live's there while live's haven't changed
    (hm1224-drw-viewdrag2, -sectiondrag); the release compares them."""
    def places(st):
        d = (st or {}).get("drawing")
        return {(k, i, x.get("name") if k == "views" else x.get("kind")): x["position"] for k in ("views", "annotations") for i, x in enumerate(d.get(k) or []) if isinstance(x, dict) and x.get("position")} if isinstance(d, dict) else {}
    held, before = False, {}
    for s in steps:
        do = s.get("do") or {}
        now = places(s.get("state"))
        if do.get("do") in ("drag", "release"):
            held = do.get("do") == "drag" and bool(do.get("hold"))
        if not held:
            before = now or before
            continue
        before = before or now
        o = ours_steps.get(s.get("step")) or {}
        if not now or now != before or not places(o.get("state")).keys() >= now.keys():  # (a table has no place in live's)
            continue
        for (k, i, _), at in now.items():
            o["state"]["drawing"][k][i]["position"] = at


def tool_descriptions():
    """The app's own descriptions of the tools (crates/app-core/src/tool_text.rs)."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "crates", "app-core", "src", "tool_text.rs")
    if not os.path.exists(path):
        return ()
    with open(path, encoding="utf-8") as f:
        rows = re.findall(r'^\s*\("(?:[^"\\]|\\.)*",\s*"((?:[^"\\]|\\.)*)"\),?$', f.read(), re.M)
    return tuple(sorted({json.loads(f'"{row}"') for row in rows}, key=len, reverse=True))


TOOL_DESCRIPTIONS = tool_descriptions()


def without_tool_descriptions(live, ours):
    """A tool's title and shortcut are compared, its description isn't: the words are ours (DECISIONS 12-28)."""
    titles = set()

    def each(value, change):
        items = value.items() if isinstance(value, dict) else enumerate(value) if isinstance(value, list) else ()
        for key, item in items:
            if isinstance(item, str):
                value[key] = change(item)
            else:
                each(item, change)

    def cut_ours(text):
        flat = " ".join(text.split())
        for words in TOOL_DESCRIPTIONS:
            if flat.endswith(" " + words):
                titles.add(flat[: -len(words) - 1])
                return flat[: -len(words) - 1]
        return text

    def cut_live(text):
        flat = " ".join(text.split())
        return next((title for title in titles if flat.startswith(title + " ") and flat.endswith((".", ":"))), text)

    each(ours, cut_ours)
    if titles:
        each(live, cut_live)


def compare(live, ours, whole_document=True):
    """(matched steps, total steps, first difference or None). `whole_document`: the scenario starts on a whole
    document or a page (README "Documents, tabs and preferences"); otherwise live's runner works in a lane copy whose
    tab bar isn't the start's, so `document` isn't compared."""
    script_places(live, ours)
    pairs = [("start", live.get("start"), ours.get("start"), None, None, None)]
    # A scenario whose first step clicks a tab: which tab the start shows is the runners' convention (live2's opened
    # on that tab until 11-08, on the start's own since: ver-create-version-drawings-warning), not compared.
    first = (live.get("steps") or [{}])[0].get("do") or {}
    if isinstance(first, dict) and isinstance(first.get("on"), dict) and "doc_tab" in first["on"]:
        pairs = []
    clipboard_free = not copies(live)
    ours_steps = {s.get("step"): s for s in ours.get("steps", [])}
    held_drawing_positions(live.get("steps", []), ours_steps)
    # Live still loading: a menu click that changed nothing in live but close the menu, followed by a wait for its
    # result (the pasted tab of doc-tab-menu-copy-paste shows ~1 s later); ours, done at once, is compared after the
    # wait.
    steps = live.get("steps", [])
    loading = set()
    settled = lambda st: {k: v for k, v in (st or {}).items() if k not in ("list", "focus", "tooltip")}
    # A checkbox step live's runner made no mouse call for ("already ticked: no click"): a tooltip it reads there is
    # Chrome's hover under the resting pointer (df144-presel s13: Delete fillet faces), not compared (lead 12-12).
    no_click = {f"step {s.get('step')}" for s in steps if "no click" in str(s.get("via") or "")}
    for i, s in enumerate(steps[:-1]):
        prev = steps[i - 1].get("state") if i > 0 else live.get("start")
        nxt, do = steps[i + 1].get("do") or {}, s.get("do") or {}
        if isinstance(nxt, dict) and nxt.get("do") == "wait" and isinstance(do.get("on"), dict) and "menu" in do["on"] and settled(s.get("state")) == settled(prev):
            loading.add(s.get("step"))
        # A dialog live still prepares, its fields to come ("Preparing Release candidate…", rel-*): ours, ready at once,
        # is compared after the wait (parity is the result, not live's slowness).
        dlg = (s.get("state") or {}).get("dialog")
        if isinstance(nxt, dict) and nxt.get("do") == "wait" and isinstance(dlg, dict) and dlg.get("fields") == [] and "Preparing " in str(dlg.get("text") or ""):
            loading.add(s.get("step"))
    for s in steps:
        if s.get("step") in loading:
            continue
        # A step live's recorder didn't read (batch 31's approach hovers, read at the hover they lead to; a `quick` hover's
        # null state, ev1214-sketch-hover-state-matrix s86): nothing to compare.
        if s.get("state") is None:
            continue
        # A "quick" step live read nothing at (a null state: live2's timing takes, ev1214-view-front-key-40ms-after-wheel
        # s4-s6, where a read would have delayed the next key): nothing to compare.
        if s.get("quick") and not s.get("state"):
            continue
        # Live's page died before the read ("Error: page.evaluate: Target crashed", asm-cylindrical-limits): nothing read.
        if str((s.get("state") or {}).get("error") or "").startswith("Error: page.evaluate"):
            continue
        o = ours_steps.get(s.get("step"), {})
        # A step ours couldn't do (its target not found) while live did: a difference, whatever the state after.
        failed = o.get("error") if o.get("ok") is False and s.get("ok") is not False else None
        # (A checkbox that was already as asked has no `t`, only when its step began and ended: hm1225-spllevel s143.)
        pairs.append((f"step {s.get('step')}", s.get("state"), o.get("state"), failed, s.get("t", s.get("te")), s.get("do")))
    matched, first = 0, None
    # Live's toasts by when they first showed (live's own clock, `t` ms): one live had dropped by its timeout (an
    # info bubble ≈4.4 s, TOAST-AUTOHIDE) while ours still shows it isn't a difference: the runner doesn't wait live's
    # seconds between steps (sketch-dim-menu-unconfigure, feature-menu-edit-expression, vs-cfg-value-unconfigure).
    toast_shown = {}
    # Ours' alerts by whether they first showed at a step live took a toast's lifetime or longer over.
    ours_slow, prev_t = {}, None
    # The first step's toast shows from its action (section-view-spline-part-front: the Section view click's prompt, gone
    # 8 s later at the plane pick's reading).
    first_ti = steps[0].get("ti") if steps else None
    start_name = scenario_start(live.get("scenario")) if isinstance(live.get("scenario"), str) else None
    free_plan = str(live.get("recorded") or "9") < LIVE_PROFESSIONAL_FROM
    picker_read = str(live.get("recorded") or "9") >= PICKER_READ_SINCE
    top_menu = recorder_version(live) >= TOP_MENU_SINCE
    # Each step's next live message, for toasts live shows a step late.
    late_message = {}
    # Each step's next live annotation texts, for drawing data live writes a step late (a palette's edit, written
    # on the server ~0.6 s after the Esc that closes it: live drw-hole-callout-palette).
    late_texts = {}
    for i, st in enumerate(steps[:-1]):
        later = []
        for nx in steps[i + 1:i + 3]:
            anns = ((nx.get("state") or {}).get("drawing") or {}).get("annotations")
            if isinstance(anns, list):
                later.append([live_annotation_text(x["text"]) if isinstance(x.get("text"), str) else x.get("text") for x in anns if isinstance(x, dict)])
        late_texts[f"step {st.get('step')}"] = later
    # Each step's next live Undo / Redo when that next step only waits: live's history answers after its server's round
    # trip (Create version and update in assembly: Undo on only once the wait is over, context-create-version-update).
    late_undo = {}
    for i, st in enumerate(steps[:-1]):
        nx = steps[i + 1]
        if (nx.get("do") or {}).get("do") == "wait" and isinstance((nx.get("state") or {}).get("undo"), dict):
            late_undo[f"step {st.get('step')}"] = nx["state"]["undo"]
    # And the document's tabs: an import's part studio tab once its server has translated the file (live imp44-stl-inch
    # s11: CAD Imports at once, uip-box by the next wait), ours at once.
    # Live's import toast again once its server has translated the file (import24-stl-flow s18, minutes after the
    # first): ours translates at once and shows it once.
    import_toast_again = set()
    shown, gone = set(), False
    for st in steps:
        m = (st.get("state") or {}).get("message")
        if isinstance(m, str) and " has been imported." in m:
            if m in shown and gone:
                import_toast_again.add(f"step {st.get('step')}")
            shown.add(m)
        elif shown:
            gone = True
    late_tabs = {}
    for i, st in enumerate(steps[:-1]):
        nx = steps[i + 1]
        if (nx.get("do") or {}).get("do") == "wait" and isinstance(((nx.get("state") or {}).get("document") or {}).get("tabs"), list):
            late_tabs[f"step {st.get('step')}"] = nx["state"]["document"]["tabs"]
    select_kept = select_kept_steps(steps)
    # Likewise a modal live fills in after its server's answer ("Adding selection to Release candidate…", the added rows
    # by the next step's wait: live2 rel-flow-two-parts), ours at once.
    late_modal = {}
    for i, st in enumerate(steps[:-1]):
        nx = steps[i + 1]
        if (nx.get("do") or {}).get("do") == "wait" and isinstance((nx.get("state") or {}).get("dialog"), dict) and (nx["state"]["dialog"].get("kind") == "modal"):
            late_modal[f"step {st.get('step')}"] = nx["state"]["dialog"]
    # A wait never adds or removes a centermark: where live's count changes over one, its reader lists the take's
    # centermarks only some of the time (the plate's hole: 1, 1, 1, 0 after a plain wait, 0, 1, 0, 1 in live2
    # drw-centermark-align; one read before any was placed in drw-centermark), so they aren't compared there.
    def centermarks(st):
        anns = ((st.get("state") or {}).get("drawing") or {}).get("annotations")
        return sum(1 for x in anns if isinstance(x, dict) and x.get("kind") == "centermark") if isinstance(anns, list) else None
    counts = [centermarks(st) for st in steps]
    centermarks_unread = any((st.get("do") or {}).get("do") == "wait" and None not in (counts[i - 1], counts[i]) and counts[i - 1] != counts[i] for i, st in enumerate(steps) if i > 0)
    # A panel live shows only by the wait after a click whose drawing it failed to read (live2 drw-hole-table-cell-bold
    # s12: "translation failed", the Cell popup at s13): its next state's panel, ours shown at once.
    late_dialog = {}
    for i, st in enumerate(steps[:-1]):
        cur, nx = st.get("state") or {}, steps[i + 1]
        unread = isinstance(cur.get("drawing"), dict) and cur["drawing"].get("selection") is None
        if unread and cur.get("dialog") is None and (nx.get("do") or {}).get("do") == "wait" and isinstance((nx.get("state") or {}).get("dialog"), dict):
            late_dialog[f"step {st.get('step')}"] = nx["state"]["dialog"]
    for i, st in enumerate(steps[:-1]):
        m = (steps[i + 1].get("state") or {}).get("message")
        if isinstance(m, str):
            late_message[f"step {st.get('step')}"] = without_close(m)
    # The pointer rests where a menu item was clicked until a step moves it (a wait or a key doesn't).
    resting, rest = set(), False
    for s in steps:
        do = s.get("do") if isinstance(s.get("do"), dict) else {}
        if do.get("do") == "click" and isinstance(do.get("on"), dict) and "menu" in do["on"]:
            rest = True
        elif do.get("do") not in ("wait", "key", "type"):
            rest = False
        if rest:
            resting.add(f"step {s.get('step')}")
    # A menu's Delete: live keeps painting what it deleted (its orange frame and grips) until the next click repaints
    # the sheet, and its recorder reads that paint as the selection it had (live retake 2 of drw-revision-table-delete,
    # behaviours 11-20: "EDGE Top" 3 s after Delete, gone after a click on empty sheet). Each step from the Delete to
    # that click: live's reading before the Delete.
    deleted_paint, before, paint = {}, None, None
    for s in steps:
        do = s.get("do") if isinstance(s.get("do"), dict) else {}
        on = do.get("on") if isinstance(do.get("on"), dict) else {}
        if do.get("do") == "click" and on.get("menu") == "Delete":
            paint = before
        elif do.get("do") in ("click", "rclick", "dclick"):
            paint = None
        if paint is not None:
            deleted_paint[f"step {s.get('step')}"] = paint
        before = ((s.get("state") or {}).get("drawing") or {}).get("selection")
    lost_plane = lost_plane_click(steps)
    frame_late = frame_late_steps(steps)
    # The steps since a click on a dialog's button, until the next click or key; a hover or a shot moves no focus
    # (button_focused; mistake-extrude-open-sketch s17: the failing Extrude's row hovered after ✓; ip117-cyl s14: the
    # shot after Add Curve).
    button_late, on_button = set(), False
    for s in steps:
        do = s.get("do") if isinstance(s.get("do"), dict) else {}
        if do.get("do") not in ("wait", "hover", "shot"):
            on_button = do.get("do") == "click" and isinstance(do.get("on"), dict) and "button" in do["on"]
        if on_button:
            button_late.add(f"step {s.get('step')}")
    # The steps since a click on a field, until the next click or key: that field's label (select_unread).
    field_late, on_field = {}, None
    for s in steps:
        do = s.get("do") if isinstance(s.get("do"), dict) else {}
        if do.get("do") not in ("wait", "hover", "shot"):
            on = do.get("on") if isinstance(do.get("on"), dict) else {}
            on_field = on.get("field") if do.get("do") == "click" and isinstance(on.get("field"), str) else None
        if on_field:
            field_late[f"step {s.get('step')}"] = on_field
    tool_clicks = {f"step {s.get('step')}" for s in steps if isinstance(s.get("do"), dict) and s["do"].get("do") == "click" and isinstance(s["do"].get("on"), dict) and "tool" in s["do"]["on"]}
    after_split = steps_after_split(live, steps)
    # (A drag's free end too: hist25-ver-history-entries drags a circle's centre to a sketch_point.)
    free_clicks = any(isinstance((st.get("do") or {}).get(k), dict) and "sketch_point" in st["do"][k] for st in steps for k in ("on", "to"))
    plane_normal = sketch_plane_normal(steps)
    native_open = native_esc = False
    boxed = False
    left_open = None
    # Live's start document came from an import whose toast can still show in the first steps (hd579-extrude-field s12):
    # in a take that imports nothing it isn't compared.
    imports = any((s.get("do") or {}).get("do") == "pick_files" for s in steps)
    places_as_live(pairs)
    since_move = {}
    for name, a, b, failed, t, step in pairs:
        do_kind = (step or {}).get("do")
        boxed = do_kind == "drag" or (boxed and do_kind not in ("click", "dblclick", "rclick"))
        pixel = pixel_on_plane((a or {}).get("camera"), plane_normal) if free_clicks else None
        if failed:
            if first is None:
                first = (name, ".step", "ok", f"failed: {failed}")
            CAUSES.setdefault(".step", [0, f"ok / failed: {failed}"])[0] += 1
            continue
        # Live's document runner (run.mjs) blanks the tooltip after every step but a hover; its page runner (a state
        # with `url`: docs-*, prefs-*) reads it.
        tip_blanked = isinstance(a, dict) and "url" not in a and (step or {}).get("do") != "hover"
        if isinstance(a, dict) and isinstance(b, dict) and a.get("dialog") is None and isinstance(b.get("dialog"), dict) and name in late_dialog:
            a = dict(a, dialog=late_dialog[name])
        a = company_row(insert_panel(insert_as_panel(runner_names(normalize_live(json.loads(json.dumps(a))), start_name, True))))
        b = company_row(insert_panel(runner_names(old_workspace_labels(a, reference_manager_as_panel(a, material_as_panel(a, json.loads(json.dumps(b))))), start_name, False)))
        if free_plan:
            a, b = without_free_plan_rows(a), without_free_plan_rows(b)
        b = picker_as_read(b, picker_read)
        b = submenu_as_read(a, b, top_menu)
        b = mass_within_variance(a, b)
        b = old_reader_variables(a, b)
        b = undo_after_new_subassembly(a, b, step, since_move)
        b = empty_feature_list(a, b)
        b = assembly_read_as_part_studio(a, b)
        b = mates_read_from_the_tree(a, b)
        b = old_reader_measure_panel(a, b)
        b = variable_template_owner(a, b)
        b = old_reader_insert_view(a, b)
        b = view_chooser_as_panel(a, b)
        b = old_drawing_menu_without_change_to_version(a, b, live.get("recorded"))
        b = clicked_caret(a, b, step)
        a = unknown_picks(a, b)
        a, b = camera_compared(a), camera_compared(b)
        last_digit_camera(a, b)
        if name in lost_plane:
            a = b = None
        a, b = export_fields_by_label(a), export_fields_by_label(b)
        a, b = fs_version_line(a, live.get("scenario"), True), fs_version_line(b, live.get("scenario"), False)
        bl = (b or {}).get("list")
        if isinstance(bl, dict) and isinstance(bl.get("rows"), list) and str(live.get("recorded", "")) < PRO_SINCE:
            # (The pointer's row keeps its place: the rows above it that go move it up.)
            rows = bl["rows"]
            pro = {r for r in rows if r in PRO_ROWS or str(r).startswith("Where used for ")}
            kept = [r for r in rows if r not in pro]
            hl = bl.get("highlighted")
            hl_row = rows[hl] if isinstance(hl, int) and 0 <= hl < len(rows) else None
            b = dict(b, list=dict(bl, rows=kept, highlighted=kept_index(rows, hl, pro, kept, hl_row) if hl is not None else None))
        bd = (b or {}).get("dialog")
        if isinstance(bd, dict) and str(live.get("recorded", "")) < panel_read_since(bd.get("title")) and (a or {}).get("dialog") is None:
            b = dict(b, dialog=None)
        # A file picked for an import: ours imports at once, live's upload takes seconds and its "… has been imported"
        # toast shows only in the next wait (doc-file-tab-update, doc-plus-import-png; psui 11-12): not compared at the
        # pick, live's slowness isn't copied.
        if (step or {}).get("do") == "pick_files" and (a or {}).get("message") is None and "has been imported" in str((b or {}).get("message") or ""):
            b = dict(b, message=None)
        if not imports and (b or {}).get("message") is None and "has been imported" in str((a or {}).get("message") or ""):
            a = dict(a, message=None)
        # The same upload: live's new tab still reads as a plain file at the pick (doc-plus-import-png's image tab).
        if (step or {}).get("do") == "pick_files":
            ta, tb = (((a or {}).get("document") or {}).get("tabs") or []), (((b or {}).get("document") or {}).get("tabs") or [])
            for x, y in zip(ta, tb):
                if isinstance(x, dict) and isinstance(y, dict) and x.get("kind") == "file" and x.get("name") == y.get("name"):
                    y["kind"] = "file"
        # A side panel live read before it had loaded (its text still empty: face-rclick-assign-material's Material panel
        # filled by the next step) shows ours' loaded one: not compared there.
        ad = (a or {}).get("dialog")
        if isinstance(ad, dict) and isinstance(bd, dict) and ad.get("kind") == "panel" and bd.get("kind") == "panel" \
                and ad.get("title") == bd.get("title") and ad.get("text") == [] and bd.get("text"):
            b = dict(b, dialog=dict(bd, text=[]))
        # A toast shows from the action that raised it: after the step before's reading (ver-protection-enable: live's
        # was gone 3.4 s after the reading that first showed it, 7.5 s after the step before).
        if isinstance((a or {}).get("message"), str) and t is not None:
            toast_shown.setdefault(a["message"], prev_t if prev_t is not None else first_ti if first_ti is not None else t)
        if a is not None and a.get("message") is None and isinstance((b or {}).get("message"), str) and t is not None \
                and t - toast_shown.get(b["message"], t) >= TOAST_MS:
            b = dict(b, message=None)
        # Live showing something else there (a dialog's notice): ours' toast hides what is under it, so the message
        # isn't compared (ver-protection-enable: the runner reopened the dialog before ours' toast timed out).
        elif a is not None and isinstance(a.get("message"), str) and isinstance((b or {}).get("message"), str) and a["message"] != b["message"] \
                and t is not None and t - toast_shown.get(b["message"], t) >= TOAST_MS:
            a, b = dict(a, message=None), dict(b, message=None)
        # A page (documents, preferences, help: live's state has its `url`) has no parts list: live's reader gives [], ours
        # null (prefs-units-learn-more).
        if isinstance(a, dict) and "url" in a and a.get("parts") == [] and isinstance(b, dict) and b.get("parts") is None:
            b = dict(b, parts=[])
        # A toast of ours raised at a step live's runner took longer than a toast lives (its 12 s steps: live 2477's
        # vs-cfg-value-unconfigure) was gone before live read the page: not compared there nor after, unless live shows it.
        if isinstance(a, dict) and isinstance((b or {}).get("message"), str) and t is not None:
            shown = a.get("message") if isinstance(a.get("message"), str) else ""
            slow = prev_t is not None and t - prev_t >= TOAST_MS
            kept = [m for m in b["message"].split(" / ") if m in shown or not ours_slow.setdefault(m, slow)]
            b = dict(b, message=" / ".join(kept) or None)
        if t is not None:
            prev_t = t
        # Live's runner on an assembly start's Part Studio (the lane's shared start, live 2418) still reads the lane's
        # assembly: no assembly where ours shows the Part Studio.
        if isinstance(a, dict) and a.get("assembly") is not None and a.get("partsHeading") is not None and (b or {}).get("assembly") is None \
                and (b or {}).get("partsHeading") is not None:
            a = dict(a, assembly=None)
        # (camera and measure: also once our side records them, the Part Studio's for now.)
        keys = KEYS + [k for k in LATER_KEYS if k in (a or {}) and (whole_document or k != "document") and (k not in ("camera", "measure") or k in (b or {}))]
        # (Also where live's drawing read failed and was dropped: ours' drawing says it is one.)
        if (a or {}).get("drawing") or (b or {}).get("drawing"):
            keys = [k for k in keys if k not in NOT_IN_DRAWINGS]
        # A take with `part_data` (live2 2026-11-27.4 on) reads the open Appearances panel too (README "Part Studio
        # panels"); its other panels aren't compared.
        if "part_data" in (a or {}):
            keys = keys + ["panels"]
        a = {k: (a or {}).get(k) for k in keys}
        b = json.loads(json.dumps({k: (b or {}).get(k) for k in keys}))
        if "panels" in keys:
            for side in (a, b):
                side["panels"] = [pn for pn in side.get("panels") or [] if isinstance(pn, dict) and pn.get("id") == "appearances"]
        if str(live.get("recorded", "")) < PANEL_DIALOGS_SINCE and a.get("dialog") is None and is_panel_dialog(b.get("dialog")):
            b["dialog"] = None
        if str(live.get("recorded", "")) < POPOVER_PANELS_SINCE and a.get("dialog") is None and is_popover_panel(b.get("dialog")):
            b["dialog"] = None
        drop = PLAN_ROWS | LOCAL_ROWS | (CLIPBOARD_ROWS if clipboard_free else set())
        a, b = fold_start_edits(drop_rows(a, drop)), fold_start_edits(drop_rows(b, drop))
        b = drawn_rows_only(a, b)
        b = same_fieldless_focus(a, b)
        button_focused(a, b, name in button_late)
        unnamed_at_open(a, b, name in tool_clicks)
        created_feature_owner(a, b)
        renamed_feature_owner(a, b)
        if name in after_split:
            unowned_selection(a, b)
        # A native <select> picked from: live's pointer stays on it and its title (the picked value) shows as a
        # tooltip; ours' pointer is on the list's row it picked (ver-filter-tab).
        pick = ((step or {}).get("on") or {}).get("pick") if isinstance(step, dict) else None
        if isinstance(pick, str) and a.get("tooltip") == pick and b.get("tooltip") is None:
            b["tooltip"] = pick
        if name in no_click:
            b["tooltip"] = a.get("tooltip")
        # A folder's Collapse / Expand hovered: live's opens no submenu, its menu stays (live2 FOLDER-SUBMENU, 600 and
        # 1500 ms shots alike); ours' OS menu opens the submenu on hover: accepted (lead 12-12, folder-menu-collapse-*).
        hovered = ((step or {}).get("on") or {}).get("menu") if isinstance(step, dict) and step.get("do") == "hover" else None
        la, lb = a.get("list"), b.get("list")
        if hovered in ("Collapse", "Expand") and isinstance(la, dict) and isinstance(lb, dict) and "Unpack folder" in (la.get("rows") or []) and lb.get("rows") == [f"{hovered} selected", f"{hovered} all"]:
            b["list"] = la
        # A left panel live's account left open in the document (Where used from the start, hist25-ver-create-restore):
        # ours opens none; not compared until live's panel changes.
        da, db = a.get("document"), b.get("document")
        if isinstance(da, dict) and isinstance(db, dict):
            if name == "start" and isinstance(da.get("panel"), str) and db.get("panel") is None:
                left_open = da["panel"]
            if left_open is not None and da.get("panel") == left_open and db.get("panel") is None:
                da["panel"] = None
            else:
                left_open = None
        # Versions and history right after a restore's or a merge's confirm: live's panel reloads its list (empty for a
        # moment, back by the next step, hist25-ver-restore-undo-redo, ver46-branch-tab-merge s33).
        da, db = a.get("document"), b.get("document")
        if isinstance(da, dict) and isinstance(db, dict) and da.get("history") == [] and db.get("history") and ((step or {}).get("on") or {}).get("button") in ("modal-ok", "Merge"):
            db["history"] = []
        if a.get("tooltip") is None and isinstance(b.get("tooltip"), str) and (tip_blanked or NATIVE_TITLE_TOOLTIPS.match(b["tooltip"])):
            b["tooltip"] = None
        # A page's native <select> holding the keyboard: its open list is the OS's popup, which live's recorder can't read.
        if isinstance(a.get("focus"), dict) and a["focus"].get("tag") == "select" and a.get("list") is None:
            b["list"] = None
        # Likewise a drawing panel's native <select> opened by a click (Drawing properties: live's focus stays on the
        # drawing's iframe, live2 drw-dprops-*; the Note editor's font, live2 drw-note-panel-dropdowns).
        # (And through the waits after it.)
        on = ((step or {}).get("on") or {}) if isinstance(step, dict) else {}
        if isinstance(step, dict) and step.get("do") != "wait":
            # CDP's Escape under a drawing panel's open native <select> reaches the page: live's panel closes with its
            # popup (live2 drw-sheet-properties-iso s6); a user's first Esc closes only the list, as ours does, so ours'
            # panel left open then reads closed (and through the waits after it).
            native_esc = native_open and step.get("do") == "key" and step.get("key") == "Escape"
            native_open = step.get("do") == "click" and "dropdown" in on and "pick" not in on
        if native_esc and isinstance(a, dict) and a.get("dialog") is None and isinstance(b, dict) and (b.get("dialog") or {}).get("kind") == "drawing-panel":
            b = dict(b, dialog=None)
        if native_open and a.get("list") is None and (a.get("dialog") or {}).get("kind") in ("drawing-panel", "cell-format"):
            b["list"] = None
        # A feature-style panel whose header live's recorder doesn't read (Insert Variable Studio: `title` null, so
        # its `titleState` and `ok` are defaults).
        if isinstance(a.get("dialog"), dict) and isinstance(b.get("dialog"), dict) and a["dialog"].get("kind") == "feature" and a["dialog"].get("title") is None:
            b["dialog"] = dict(b["dialog"], title=None, **{k: a["dialog"][k] for k in ("titleState", "ok") if k in a["dialog"]})
        # The Insert dialog's "Inserted: N": live's recorder (2026-11-14.1) puts it on the dialog's panels entry, ours
        # on the dialog (asm-insert-esc-pending / -ok-pending, where pending instances show only after ✓).
        for side in (a, b):
            dl = side.get("dialog")
            if isinstance(dl, dict) and dl.get("title") == "Insert parts and assemblies" and "inserted" not in dl:
                for pn in side.get("panels") or []:
                    if isinstance(pn, dict) and pn.get("id") == "assembly-insert-dialog" and "inserted" in pn:
                        dl["inserted"] = pn["inserted"]
        if isinstance(a.get("dialog"), dict) and isinstance(b.get("dialog"), dict) and ("inserted" in a["dialog"]) != ("inserted" in b["dialog"]):
            a["dialog"].pop("inserted", None)
            b["dialog"].pop("inserted", None)
        insert_pending_unsaved(a, b)
        # A drawing panel's `fields` (live2's recorder from 2026-11-14: each checkbox's and select's value): compared
        # once both sides read them.
        da, db = a.get("dialog"), b.get("dialog")
        # Drawing properties' tabs: live's recorder reads the panel's own header ("Drawing properties", then the tab's)
        # in some takes and starts at the tab's in others (Dimensions: drw-properties-dimensions against
        # drw-dprops-sketch-points-sharps-chamfer, same runtime): one reading, the tab's.
        for x, y in ((da, db), (db, da)):
            if isinstance(x, dict) and isinstance(y, dict) and x.get("kind") == y.get("kind") == "drawing-panel":
                tx, ty = x.get("text") or [], y.get("text") or []
                if len(tx) > 1 and tx[0] == "Drawing properties" and ty and ty[0] == tx[1] and ty[0] != "Drawing properties":
                    x["text"], x["title"] = tx[1:], y.get("title")
                    # (The footer comes with the header reading.)
                    footer = ["Update properties from a template...", "Lock drawing properties"]
                    if x["text"][-2:] == footer and ty[-2:] != footer:
                        x["text"] = x["text"][:-2]
        if isinstance(da, dict) and isinstance(db, dict) and da.get("kind") == "drawing-panel" and ("fields" in da) != ("fields" in db):
            da.pop("fields", None)
            db.pop("fields", None)
        # A Feature Studio's notices while the autocomplete list is open (typing): live's count changes from run to run
        # at the same step (its compile runs on its own time), as ours.
        for side in (a, b):
            if isinstance(side.get("list"), dict) and side["list"].get("kind") == "autocomplete" and isinstance(side.get("featurestudio"), dict):
                side["featurestudio"].pop("notices", None)
        # A profile's times (Feature Studio Monitor › Profile: its badge, line bars and their tooltips) are the machine's.
        timed = lambda t: re.sub(r"\b\d+(\.\d+)? ?(ms|s)\b", "<time>", t) if isinstance(t, str) else t
        for side in (a, b):
            if isinstance(side.get("featurestudio"), dict):
                side["tooltip"] = timed(side.get("tooltip"))
                for pn in side.get("panels") or []:
                    if isinstance(pn, dict):
                        pn["text"] = timed(pn.get("text"))
        same_animation_moment(a, b)
        # Live lists a studio's child rows (Insert Variable Studio's variables) in a different order on each run.
        for side in (a, b):
            if isinstance(side.get("dialog"), dict) and isinstance(side["dialog"].get("fields"), list):
                side["dialog"]["fields"] = sorted_child_rows(side["dialog"]["fields"])
        # Create version's "Publish custom features and tables" shows when the workspace has a Feature Studio (live 2481):
        # live's lane document holds other runs' studios, so on a lane start live's checkbox is the lane's, not the
        # start's (ver-insert-create-version, ver-create-version-drawings-warning).
        publish = "Publish custom features and tables"
        ad, bd = a.get("dialog"), b.get("dialog")
        if not whole_document and isinstance(ad, dict) and isinstance(bd, dict) and ad.get("title") == bd.get("title") == "Create version from Main" \
                and any(isinstance(f, dict) and f.get("label") == publish for f in ad.get("fields") or []) \
                and not any(isinstance(f, dict) and f.get("label") == publish for f in bd.get("fields") or []):
            a["dialog"] = dict(ad, fields=[f for f in ad["fields"] if not (isinstance(f, dict) and f.get("label") == publish)])
        # A new subassembly is "Assembly <n>" with the document's next free number, which differs between live's lane
        # documents and ours ("Assembly 2 <1>" / "Assembly 1 <1>"): compared as one name.
        for side in (a, b):
            new_asm = lambda t: re.sub(r"\bAssembly \d+\b", "Assembly N", t) if isinstance(t, str) else t
            for r in ((side.get("features") or {}).get("rows") or []):
                r["name"] = new_asm(r.get("name"))
            lst = side.get("list")
            if isinstance(lst, dict):
                lst["rows"] = [new_asm(r) for r in lst.get("rows") or []]
            side["message"] = new_asm(side.get("message"))
            for i in ((side.get("assembly") or {}).get("instances") or []):
                i["name"] = new_asm(i.get("name"))
            for i in ((side.get("selection") or {}).get("items") or []):
                if isinstance(i, dict) and "owner" in i:
                    i["owner"] = new_asm(i["owner"])
        # Both runners name the start's assembly after it ("start pin-block asm Copy 2" / "start pin-block-asm-drawing asm").
        for side in (a, b):
            # (Its root row in the assembly's list too: drw-bom-switch-to-bom.)
            for r in ((side.get("features") or {}).get("rows") or []):
                if isinstance(r.get("name"), str):
                    r["name"] = re.sub(r"^start \S+ asm( Copy \d+)?$", "start asm", r["name"])
            d = side.get("dialog")
            if isinstance(d, dict) and d.get("kind") == "drawing-panel":
                # Live's DOM text keeps its no-break spaces ("Part\u00a01"); a document's name is each side's own. (First:
                # the names below are matched with spaces, "BOM\u00a0:\u00a0start\u00a0pin-block\u00a0asm", live2
                # drw-bom-table-properties.)
                d["text"] = [t.replace("\u00a0", " ") if isinstance(t, str) else t for t in d.get("text") or []]
                d["text"] = [re.sub(r"\bstart \S+ asm( Copy \d+)?\b", "start asm", t) if isinstance(t, str) else t for t in d["text"]]
                # Live's start studio is named after its start document ("start block Copy 1", live2 drw-custom-table-*; a copy of a
                # copy "start block Copy 1 Copy 1", live drw-custom-table-split).
                d["text"] = [re.sub(r"^start [\w-]+( Copy \d+)*$", "Part Studio 1", t) if isinstance(t, str) else t for t in d["text"]]
                # A select's value naming it too (Sheet properties › Reference "start block Copy 1 Part 1", live2
                # drw-sheet-properties-custom-zones; Custom table's "Use existing Part Studio", live drw-custom-table-cell).
                for fld in d.get("fields") or []:
                    if isinstance(fld, dict) and isinstance(fld.get("value"), str):
                        # (A BOM's source assembly, live's runner's copy of it: "Use existing", live2's drw-bom-* retakes.)
                        fld["value"] = re.sub(r"\bstart \S+ asm( Copy \d+)?$", "start asm", fld["value"])
                        fld["value"] = re.sub(r"^start (?!asm )[\w-]+( Copy \d+)*(?= |$)", "Part Studio 1", fld["value"])
                if d.get("title") in ("View properties", "BOM table properties", "Cut list table properties", "Custom table properties", "Image properties") and len(d["text"]) > 2 and d["text"][1] in ("Document", "Document:"):
                    d["text"][2] = "<document>"
            dr = side.get("drawing")
            if isinstance(dr, dict) and isinstance(dr.get("tab"), str):
                dr["tab"] = re.sub(r"^start \S+ asm( Copy \d+)? ", "start asm ", dr["tab"])
                # A drawing of live's start studio is named after it, as its dialogs' texts above ("start frame-drawing
                # Copy 1 Drawing 1", live2 drw-cut-list-table-properties).
                dr["tab"] = re.sub(r"^start (?!asm )[\w-]+( Copy \d+)* ", "Part Studio 1 ", dr["tab"])
                # A tab name live's lane document already had gets " (1)" (live2 drw-detail-view), and so does a note
                # showing it (Insert drawing property › Drawing name, upper case: drw-note-insert-drawing-property).
                m = re.fullmatch(r"(.*) \(\d+\)", dr["tab"])
                if m and isinstance(dr.get("annotations"), list):
                    for x in dr["annotations"]:
                        if isinstance(x, dict) and isinstance(x.get("text"), str):
                            x["text"] = re.sub(re.escape(dr["tab"]), lambda t: t.group(0)[:len(m.group(1))], x["text"], flags=re.IGNORECASE)
                # So does a dialog's file name taken from it (Export…'s "Part 1 Drawing 1 (2)", live dr441-export-dxf).
                dlg = side.get("dialog")
                for fld in (dlg.get("fields") or []) if m and isinstance(dlg, dict) else []:
                    if isinstance(fld, dict) and fld.get("value") == dr["tab"]:
                        fld["value"] = m.group(1)
                dr["tab"] = re.sub(r" \(\d+\)$", "", dr["tab"])
        # A view's menu names its source as the dialogs do ("Insert custom table of start block Copy 1 ...", "Switch to
        # start block Copy 1": live2 drw-view-align-horizontally).
        for side in (a, b):
            lst = side.get("list")
            if isinstance(lst, dict) and isinstance(lst.get("rows"), list):
                lst["rows"] = [re.sub(r"\bstart (?!asm\b)[\w-]+( Copy \d+)*(?= \.\.\.$|$)", "Part Studio 1", r) if isinstance(r, str) else r for r in lst["rows"]]
                # An assembly's, as the dialogs' texts ("Insert BOM for start pin-block asm Copy 1 ...", ours "... start
                # pin-block-asm-drawing asm ...": live2 drw-view-properties-simplification-absolute).
                lst["rows"] = [re.sub(r"\bstart \S+ asm( Copy \d+)?\b", "start asm", r) if isinstance(r, str) else r for r in lst["rows"]]
        # Live's pixel reader lists what is drawn selected in its own scan order ([Top, Detail] for a detail view and its
        # boundary in the parent, drw-view-rotate-*): compared as a set.
        for side in (a, b):
            dr = side.get("drawing")
            if isinstance(dr, dict) and isinstance(dr.get("selection"), list):
                dr["selection"] = sorted(dr["selection"], key=lambda s: json.dumps(s, sort_keys=True))
        # Annotations alike in kind and text are listed in the drawing's order on live's side (its views' labels: Front,
        # Right, Top, Isometric), by position on ours: both sorted by kind, text and position.
        for side in (a, b):
            dr = side.get("drawing")
            if isinstance(dr, dict) and isinstance(dr.get("annotations"), list):
                dr["annotations"] = sorted(dr["annotations"], key=lambda x: (str(x.get("kind")), str(x.get("text")), [round(v) for v in (x.get("position") or [])]))
        # Live's recorder reads the Revision table from the 11-27 takes on, and the table picked by placing it; ours reads
        # it in neither, as the earlier takes (drw-revision-table, -delete): dropped from live's.
        def revision(x):
            return x == {"kind": "TABLE", "owner": "Revision table"} or (x.get("kind") == "table" and str(x.get("text")).startswith("Revision Revision description "))
        for k in ("annotations", "selection"):
            if isinstance((a.get("drawing") or {}).get(k), list):
                a["drawing"][k] = [x for x in a["drawing"][k] if not revision(x)]
        # Live's recorder reads a table cell's text with its MText codes ("{\\pxql;AB}", live2 drw-table-cell-dblclick-type),
        # which it strips from notes: read as the plain text (underline, overline and strike, "\\L\\K", take no ";":
        # cell139-underline-strike).
        for x in ((a.get("drawing") or {}).get("annotations") or []):
            if x.get("kind") == "table" and isinstance(x.get("text"), str):
                x["text"] = " ".join(re.sub(r"[{}]", "", re.sub(r"\\[LlOoKk]", "", re.sub(r"\\[A-Za-z][^;{}]*;", "", x["text"]))).split())
        # Live's recorder can't read a table's cells (its text is null there).
        anns = [((side.get("drawing") or {}).get("annotations") or []) for side in (a, b)]
        if any(x.get("kind") == "table" and x.get("text") is None for x in anns[0]):
            for x in anns[1]:
                if x.get("kind") == "table":
                    x["text"] = None
        # Live's recorder lists an added sheet's format, its border and title block, as text-less lines (and the
        # projection symbol's circles) and the title block's notes ("DWG NO.", "----": 35 on an inserted sheet, 94 on
        # block-drawing's duplicate), not Sheet1's, though both sheets' are selectable item by item alike (live2
        # 2416): where live lists ten text-less lines or more and ours no line or note, live's lines, circles and
        # notes are left out.
        if sum(1 for x in anns[0] if x.get("kind") == "line" and x.get("text") is None) >= 10 and not any(x.get("kind") in ("line", "note") for x in anns[1]):
            dr = a.get("drawing")
            if isinstance(dr, dict):
                dr["annotations"] = [x for x in anns[0] if x.get("kind") not in ("line", "circle", "note")]
        without_tool_descriptions(a, b)
        # Live's tooltip text reads its line breaks as spaces ("…to fillet. 1 missing selection").
        for side in (a, b):
            if isinstance(side.get("tooltip"), str):
                side["tooltip"] = " ".join(side["tooltip"].split())
                # A drawing tool's tooltip with its help ("title / title help"): the help's wording is ours, live's
                # structure (DECISIONS 11-18), so only the title part is compared.
                m = re.match(r"^(.+?) / \1 ", side["tooltip"])
                if m:
                    side["tooltip"] = f"{m.group(1)} / {m.group(1)} …"
                # A history change row's "…: Change by <user> at 7:00 PM Today": the account and the clock are each side's.
                side["tooltip"] = re.sub(r": Change by .+ at \d{1,2}:\d\d [AP]M\b", ": Change by <user> at <time>", side["tooltip"])
        # A configuration input's FeatureScript id is random ("List_WkWAMF6ZpKo2kz"): compared as one.
        for side in (a, b):
            d = side.get("dialog")
            if isinstance(d, dict):
                for f in d.get("fields") or []:
                    if isinstance(f, dict) and isinstance(f.get("value"), str):
                        f["value"] = re.sub(r"^List_[A-Za-z0-9]{14}$", "List_<id>", f["value"])
        # Live's account has folders, our run's scratch folder none: a location box's "No additional folders" notice
        # (ver-view-version-copy) is ours alone; and live's documents are named "live2 uip <start> <time>" where ours
        # are named after the start, so a "<document> - Copy" default compares as "<start> - Copy".
        if a.get("message") is None and b.get("message") == "No additional folders":
            b["message"] = None
        if isinstance(a.get("dialog"), dict):
            for f in a["dialog"].get("fields") or []:
                if isinstance(f, dict) and isinstance(f.get("value"), str):
                    f["value"] = re.sub(r"^live2? uip (\S+) \S+ - Copy$", r"\1 - Copy", f["value"])
        # Ours' in-app stand-in for the OS's file dialog (the runner has none): live's recorder can't read the OS's
        # (doc-plus-import, docs-create-import-files).
        if a.get("dialog") is None and isinstance(b.get("dialog"), dict) and b["dialog"].get("native"):
            b["dialog"], b["focus"] = None, a.get("focus")
        if isinstance(b.get("dialog"), dict):
            b["dialog"].pop("native", None)
        # The keyboard shortcuts sheet's search: live's reader labels it "Search shortcuts" in a Part Studio start and
        # by the sheet's header run together in a whole document's (shortcut-shift-slash / doc-shortcuts-search).
        for side in (a, b):
            for f in ((side.get("dialog") or {}).get("fields") or []) if isinstance(side.get("dialog"), dict) else []:
                if isinstance(f, dict) and f.get("label") == "Keyboard shortcutsCustomize keyboard shortcuts":
                    f["label"] = "Search shortcuts"
        # A paid plan's upsell tooltip (docs-account-my-account: "Try Onshape Professional") and those of the site's own links
        # (hm1220-zreach-w1280-preach-36 rests on one as it starts): ours has neither.
        if isinstance(a.get("tooltip"), str) and b.get("tooltip") is None and (
            "Onshape Professional" in a["tooltip"] or a["tooltip"] in ("Go to Learning Center", "Go to Explore Onshape")
        ):
            b["tooltip"] = a["tooltip"]
        # A user's name (live's account's, ours the system's): Drawn by (doc-tab-properties-drawing).
        for side in (a, b):
            for f in ((side.get("dialog") or {}).get("fields") or []) if isinstance(side.get("dialog"), dict) else []:
                if isinstance(f, dict) and f.get("label") == "Drawn by" and f.get("value"):
                    f["value"] = "<user>"
                # A date the day sets (Date drawn, Last changed date: today's on each side) as a date, not the literal.
                if isinstance(f, dict) and "date" in str(f.get("label") or "").lower() and isinstance(f.get("value"), str) and re.fullmatch(r"\d{2}/\d{2}/\d{4}", f["value"]):
                    f["value"] = "<MM/DD/YYYY>"
        # The Free plan's public-document icon's tooltip under the pointer (docs-row-menu): ours has no public documents.
        if a.get("tooltip") == "This is a public document." and b.get("tooltip") is None:
            b["tooltip"] = a["tooltip"]
        # Live's Free plan answers a paid feature (Release…, vs-tab-release) with its upgrade modal where ours opens the
        # feature's dialog: a plan's limit, not compared (as PLAN_ROWS).
        if isinstance(a.get("dialog"), dict) and "Start Professional Trial" in (a["dialog"].get("buttons") or []):
            b["dialog"], b["focus"] = a["dialog"], a.get("focus")
        drawn_sizes(a, b)
        sheets_ref_hover_after_menu(a, b, name in resting)
        # A toast live shows only by its next step (its server's answer: "R1 release candidate is saved in your release
        # drafts." after Save draft, rel-drafts-panel), ours at once: not a difference.
        if isinstance(a, dict) and isinstance(b, dict) and a.get("message") is None and b.get("message") and late_message.get(name) == b.get("message"):
            a["message"] = b["message"]
        texts_late(a, b, late_texts.get(name))
        if isinstance(a, dict) and isinstance(b, dict) and a.get("undo") != b.get("undo") and late_undo.get(name) == b.get("undo"):
            a["undo"] = b["undo"]
        if isinstance(a, dict) and isinstance(b, dict) and name in select_kept and (b.get("focus") or {}).get("kind") == "none":
            a["focus"] = b["focus"]
        if isinstance(a, dict) and isinstance(b, dict) and b.get("message") is None and name in import_toast_again:
            a["message"] = None
        da, db = (a or {}).get("document") if isinstance(a, dict) else None, (b or {}).get("document") if isinstance(b, dict) else None
        if isinstance(da, dict) and isinstance(db, dict) and da.get("tabs") != db.get("tabs") and late_tabs.get(name) == db.get("tabs"):
            da["tabs"] = db["tabs"]
        old_dimension_pick(a, b, str(live.get("recorded") or ""))
        recorder_form(b, live)
        nm, bd = late_modal.get(name), (b or {}).get("dialog") if isinstance(b, dict) else None
        if isinstance(a, dict) and isinstance(nm, dict) and isinstance(bd, dict) and a.get("dialog") != bd and all(nm.get(k) == bd.get(k) for k in ("title", "fields", "buttons")):
            a["dialog"] = nm
        panel_fields_unread(a, b, str(live.get("recorded") or ""), str((live.get("app") or {}).get("recorder") or ""))
        panel_list_over_view(a, b)
        if centermarks_unread:
            for side in (a, b):
                dr = (side or {}).get("drawing")
                if isinstance(dr, dict) and isinstance(dr.get("annotations"), list):
                    dr["annotations"] = [x for x in dr["annotations"] if not (isinstance(x, dict) and x.get("kind") == "centermark")]
        select_unread(a, b, step, field_late.get(name))
        box_selection_order(a, b, boxed)
        deleted_paint_read(a, b, deleted_paint.get(name))
        document_loading(a, b)
        hole_callout_export_text(a, b)
        light_frame_read(a, b)
        midpoint_named_edge(a, b)
        edge_without_kind(a, b)
        hole_table_unread(a, b)
        view_frame_late(a, b, frame_late.get(name))
        section_cut_point_read(a, b)
        placed_alike(a, b)
        click_placed_readouts(a, b, pixel)
        shown_digit_readouts(a, b)
        solver_noise_parallel(a, b)
        click_placed_points(a, b, pixel)
        cloud_menu(a, b)
        select_submenu_unread(a, b)
        select_other_as_set(a, b)
        drawing_menu_hover(a, b)
        menu_badges(a, b)
        d = first_difference(a, b)
        if d is None:
            matched += 1
        elif first is None:
            first = (name,) + d
        for path, x, y in all_differences(a, b):
            # Causes: the key path without row indices, with one example.
            key = re.sub(r"\[\d+\]", "[]", path)
            CAUSES.setdefault(key, [0, f"{json.dumps(x, ensure_ascii=False)} / {json.dumps(y, ensure_ascii=False)}"])[0] += 1
    return matched, len(pairs), first


def check_expect(scenario, ours):
    """qa's `expect` entries (live facts it knows) against our recording: the failed ones, as text."""
    steps = {s.get("step"): s.get("state") or {} for s in ours.get("steps", [])}
    failed = []
    for e in scenario.get("expect", []):
        st = steps.get(e.get("after"))
        if st is None:
            continue
        focus, dialog, lst = st.get("focus") or {}, st.get("dialog") or {}, st.get("list") or {}
        checks = []
        if "tooltip" in e:
            checks.append(("tooltip", st.get("tooltip") == e["tooltip"], st.get("tooltip")))
        if "selection" in e:
            sel = focus.get("selection") or [None, None]
            ok = focus.get("label") == e.get("field") and (focus.get("all") if e["selection"] == "all" else sel[0] == sel[1])
            checks.append(("selection", ok, focus))
        elif "text" in e and "field" in e:
            f = next((f for f in dialog.get("fields", []) if f.get("label") == e["field"]), {})
            checks.append(("text", f.get("text") == e["text"], f.get("text")))
        if "list" in e:
            checks.append(("list", lst.get("rows") == e["list"] and lst.get("highlighted") == e.get("highlighted", lst.get("highlighted")), lst))
        # Our own count of placed centermarks where live's reader can't be compared (README "Drawings": centermarks).
        if "centermarks" in e:
            anns = (st.get("drawing") or {}).get("annotations") or []
            n = sum(1 for x in anns if isinstance(x, dict) and x.get("kind") == "centermark")
            checks.append(("centermarks", n == e["centermarks"], n))
        if "popup" in e:
            name = next((f.get("text") for f in dialog.get("fields", []) if f.get("label") == "Name"), None)
            checks.append(("popup", dialog.get("title") == e["popup"] and name == e.get("name", name), dialog.get("title")))
        failed += [f"after {e.get('after')} {what}: ours {json.dumps(got, ensure_ascii=False)[:120]}" for what, ok, got in checks if not ok]
    return failed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("names", nargs="*")
    ap.add_argument("--app", default=os.path.join(os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")), "debug", "noshape"))
    ap.add_argument("--scenarios", default=str(ROOT / "tests" / "ui-parity"))
    ap.add_argument("--live", default=None, help="live recordings (default: <scenarios>/live)")
    ap.add_argument("--out", default=os.path.join(tempfile.gettempdir(), "noshape-ui-parity"))
    ap.add_argument("--display", default=os.environ.get("DISPLAY", ""))
    ap.add_argument("--timeout", type=float, default=240)
    ap.add_argument("--all", action="store_true", help="every scenario, live recording or not")
    ap.add_argument("--compare-only", action="store_true")
    args = ap.parse_args()
    scen_dir, out_dir = Path(args.scenarios), Path(args.out)
    live_dir = Path(args.live) if args.live else scen_dir / "live"
    global STARTS
    STARTS = json.loads((scen_dir / "starts.json").read_text())
    out_dir.mkdir(parents=True, exist_ok=True)
    names = args.names or sorted(p.stem for p in scen_dir.glob("*.json") if p.stem != "starts" and (args.all or (live_dir / p.name).exists()))
    if not names:
        print(f"no scenarios with a live recording in {live_dir} (--all runs them anyway)")
        return 1
    score, steps_ok, steps_all, unplayed = 0, 0, 0, 0
    heights = WindowHeights(live_dir)
    for name in names:
        out = out_dir / f"{name}.json"
        if not (scen_dir / f"{name}.json").exists():
            print(f"{name}: no scenario file")
            continue
        start = json.loads((scen_dir / f"{name}.json").read_text()).get("start")
        if isinstance(start, str) and start not in STARTS and "NOSHAPE_UI_STARTS" not in os.environ:
            print(f"{name}: its start document `{start}` isn't in {scen_dir / 'starts.json'}")
            continue
        if not args.compare_only:
            height = heights.get(name)
            problem = run_one(args.app, scen_dir / f"{name}.json", out, args.display, args.timeout, height, live_dir / f"{name}.json")
            # The display refusing a new client now and then (Xvfb): once more.
            if problem and "platform.rs" in problem:
                time.sleep(2)
                problem = run_one(args.app, scen_dir / f"{name}.json", out, args.display, args.timeout, height, live_dir / f"{name}.json")
            if problem:
                print(f"{name}: {problem}")
                unplayed += problem.startswith("NOT PLAYED")
                continue
        live = live_dir / f"{name}.json"
        if not out.exists():
            print(f"{name}: not run")
            continue
        if not live.exists():
            try:
                failed = check_expect(json.loads((scen_dir / f"{name}.json").read_text()), json.loads(out.read_text()))
            except (OSError, ValueError) as e:
                failed = [str(e)]
            print(f"{name}: recorded, no live recording" + (f"; expect FAILED: {'; '.join(failed)}" if failed else ""))
            continue
        try:
            ours = json.loads(out.read_text())
        except (OSError, ValueError) as e:
            print(f"{name}: {e}")
            continue
        scenario = json.loads((scen_dir / f"{name}.json").read_text())
        why = not_played(scenario.get("steps"), ours, live)
        if why:
            print(f"{name}: NOT PLAYED, {why}")
            unplayed += 1
            continue
        start = scenario.get("start")
        whole = isinstance(start, str) and any(k in STARTS.get(start, {}) for k in ("tabs", "page"))
        live_rec = forget_old_query_states(json.loads(live.read_text()))
        transforms_as_read(live_rec, ours)
        import_units_as_read(live_rec, ours)
        turned_as_live(live_rec, ours, scenario.get("free_turns") or [])
        # A live defect or a left-out cloud feature's effect (README "live_defects", "excluded"): live's states from
        # that step on aren't compared.
        defect = min((d["from_step"] for d in scenario.get("live_defects") or [] if "keys" not in d), default=None)
        excluded = min((d["from_step"] for d in scenario.get("excluded") or []), default=None)
        cut = min((c for c in (defect, excluded) if c is not None), default=None)
        if cut is not None:
            live_rec["steps"] = [s for s in live_rec.get("steps", []) if s.get("step", 0) < cut]
        note = "" if cut is None else f", live defect from step {cut} not compared" if cut == defect else f", excluded feature from step {cut} not compared"
        # Keys live's reader reads from committed data while its screen previews (README "reader_artefacts").
        # A live defect in some keys over some steps (README "live_defects"): those keys aren't compared there.
        dropped = [{"step": n, "keys": d["keys"]} for d in scenario.get("live_defects") or [] if "keys" in d for a, b in d["steps"] for n in range(a, b + 1)]
        if dropped:
            note += f", live defect in {', '.join(dropped[0]['keys'])} over {len(dropped)} steps not compared"
        for r in (scenario.get("reader_artefacts") or []) + dropped:
            for side in (live_rec, ours):
                for s in side.get("steps") or []:
                    if s.get("step") == r["step"] and isinstance(s.get("state"), dict):
                        for key in r["keys"]:
                            *path, last = key.split(".")
                            node = s["state"]
                            for k in path:
                                node = node[int(k)] if isinstance(node, list) and k.isdigit() and int(k) < len(node) else node.get(k) if isinstance(node, dict) else None
                            if isinstance(node, dict):
                                node.pop(last, None)
        m, n, first = compare(live_rec, ours, whole)
        # Ours' own expected values where live's reader can't be compared (the `centermarks` entries): a miss fails.
        own = check_expect({"expect": [e for e in scenario.get("expect") or [] if "centermarks" in e]}, ours)
        if own and first is None:
            first = ("expect", "", "as expected", own[0])
        steps_ok, steps_all = steps_ok + m, steps_all + n
        if first is None:
            score += 1
            print(f"{name}: match ({n} states{note})")
        else:
            where, path, a, b = first
            print(f"{name}: {where} differs at {path}: live {json.dumps(a, ensure_ascii=False)} / ours {json.dumps(b, ensure_ascii=False)} ({m}/{n} states{note})")
    print(f"score: {score}/{len(names)} scenarios, {steps_ok}/{steps_all} states")
    if unplayed:
        print(f"{unplayed} not played: they say nothing about the app")
    if CAUSES:
        print("differences by key (states, live / ours example):")
        for key, (n, ex) in sorted(CAUSES.items(), key=lambda kv: -kv[1][0])[:15]:
            print(f"  {n:4d}  {key}: {ex[:140]}")
    return 3 if unplayed else 0


if __name__ == "__main__":
    guard_apps()
    sys.exit(main())
