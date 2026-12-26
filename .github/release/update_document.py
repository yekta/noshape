"""The document check_restart.py takes through an update: a part and a drawing of it, made by the previous release.
The running app is asked what it shows before and after the update (its live mode: one line of JSON over localhost,
crates/ops/src/live.rs), so both answers come from the installed app itself, on Windows from the user's account too.

  make(exe, doc)                    the document, saved by the installed release
  app = App(doc)                    the running app that has it open
  app.look(folder, "before")        its features, bodies and views, with part and drawing drawn to PNG files
  differences(before, after)        what the new version shows otherwise, one line each (empty: nothing)
"""
import glob
import json
import os
import socket
import subprocess
import sys
import tempfile
import time

from PIL import Image, ImageChops, ImageFilter

PART = "Part Studio 1"


def make(exe, doc):
    def op(name, **args):
        r = subprocess.run([exe, "call", name, json.dumps(args)], capture_output=True, text=True, encoding="utf-8", timeout=300)
        if r.returncode:
            raise RuntimeError(f"{name}: exit {r.returncode}: {(r.stderr or r.stdout).strip()[:500]}")
        return json.loads(r.stdout)

    op("document_create", path=doc, length_unit="mm")
    sketch = op("sketch_create", doc=doc, plane="plane:top")["sketch"]
    op("sketch_draw", doc=doc, sketch=sketch, tool="corner_rectangle", points=[[0, 0], [60, 40]])
    op("sketch_draw", doc=doc, sketch=sketch, tool="circle", points=[[30, 20], [39, 20]])
    plate = max(op("sketch_get", doc=doc, sketch=sketch)["regions"], key=lambda r: r["area"])
    op("feature_add", doc=doc, type="extrude", params={"entities": [plate["id"]], "depth": "15 mm"})
    corners = op("query_entities", doc=doc, kind="edges", curve="line", direction=[0, 0, 1])["edges"]
    op("feature_add", doc=doc, type="fillet", params={"entities": [e["id"] for e in corners], "radius": "6 mm"})
    rim = op("query_entities", doc=doc, kind="edges", curve="circle", near=[30, 20, 15], limit=1)["edges"]
    op("feature_add", doc=doc, type="chamfer", params={"entities": [e["id"] for e in rim], "width": "2 mm"})
    op("drawing_create", doc=doc, source=PART, template="ISO A3", suggested_views=True)


def live_folders():
    """The temporary folders an app of this machine may have written its port to (another account's on Windows)."""
    dirs = [tempfile.gettempdir(), os.environ.get("TMPDIR", "")]
    if sys.platform == "win32":
        dirs += glob.glob(r"C:\Users\*\AppData\Local\Temp")
    elif sys.platform == "darwin":
        dirs.append(subprocess.run(["getconf", "DARWIN_USER_TEMP_DIR"], capture_output=True, text=True).stdout.strip())
    return {os.path.join(os.path.realpath(d), "noshape-live") for d in dirs if d}


class App:
    def __init__(self, doc, seconds=60):
        self.doc, end, why = doc, time.time() + seconds, "no app serves it"
        while time.time() < end:
            for f in (f for d in live_folders() for f in glob.glob(os.path.join(d, "*.json"))):
                try:
                    with open(f, encoding="utf-8") as s:
                        self.server = json.load(s)
                    if os.path.basename(self.op("document_info")["path"]) == os.path.basename(doc):
                        return
                except (OSError, ValueError, KeyError, RuntimeError) as e:  # an app that is gone, or another document
                    why = f"{f}: {e}"
            time.sleep(1)
        raise RuntimeError(f"the running app doesn't answer for {doc} ({why})")

    def op(self, name, **args):
        with socket.create_connection(("127.0.0.1", self.server["port"]), timeout=180) as s:
            s.sendall(json.dumps({"token": self.server["token"], "tool": name, "args": dict(args, doc=self.doc)}).encode() + b"\n")
            with s.makefile("r", encoding="utf-8") as answer:
                r = json.loads(answer.readline())
        if "error" in r:
            raise RuntimeError(f"{name}: {json.dumps(r['error'])[:500]}")
        return r["value"]

    def drawing(self):
        return next(t["name"] for t in self.op("document_info")["tabs"] if t["kind"] == "Drawing")

    def show(self, tab):
        self.op("tab_activate", tab=tab)

    def look(self, folder, name):
        files = {k: os.path.join(folder, f"{name}-{k}.png") for k in ("part", "drawing")}
        for f in files.values():
            if os.path.exists(f):
                os.remove(f)
        drawing = self.drawing()
        self.op("render_image", tab=PART, view="isometric", file=files["part"])
        self.op("drawing_export", drawing=drawing, format="PNG", file=files["drawing"])
        views = self.op("drawing_get", drawing=drawing, edges=False)["views"]
        return {
            "features": [(f["name"], f["status"]) for f in self.op("feature_list", tab=PART)["features"]],
            "bodies": [(p["name"], p["faces"], p["edges"], p["volume"]) for p in self.op("query_parts", tab=PART)["parts"]],
            "views": [(v.get("kind"), v.get("scale"), v.get("error")) for v in views],
            "files": files,
            "process": self.server["pid"],
        }


def on_screen(shot):
    """Whether a screenshot of the app shows a part or a drawing: dark edges in the middle, where an empty view has none."""
    img, (w, h) = shot.convert("L"), shot.size
    return sum(img.crop((int(w * 0.22), int(h * 0.12), int(w * 0.95), int(h * 0.94))).histogram()[:100]) > 300


def drawn(path):
    """The picture, and where something is drawn on it (whatever isn't the corner's background)."""
    img = Image.open(path).convert("RGB")
    off = ImageChops.difference(img, Image.new("RGB", img.size, img.getpixel((0, 0))))
    r, g, b = off.split()
    return img, ImageChops.lighter(ImageChops.lighter(r, g), b).point(lambda v: 255 if v > 24 else 0)


def count(mask):
    return mask.histogram()[255]


def differences(before, after, say=print):
    if before["process"] == after["process"]:
        return [f"the app that answered after the update is the one from before it (process {after['process']})"]
    out = [f"{k}: {before[k]} before the update, {after[k]} after" for k in ("features", "views") if before[k] != after[k]]
    a, b = before["bodies"], after["bodies"]
    if [x[:3] for x in a] != [x[:3] for x in b] or any(abs(x[3] - y[3]) > 1e-6 * abs(x[3]) for x, y in zip(a, b)):
        out.append(f"bodies: {a} before the update, {b} after")
    for k in ("part", "drawing"):
        (old, was), (new, now) = drawn(before["files"][k]), drawn(after["files"][k])
        if count(was) < 1000:
            out.append(f"{k}: the picture before the update is empty")
        elif old.size != new.size:
            out.append(f"{k}: a picture of {old.size} before the update, {new.size} after")
        elif ImageChops.difference(old, new).getbbox() is None:
            say(f"{k}: the same picture before and after, pixel for pixel")
        else:
            # A release may change colours or shading: the same lines and faces within 2 px are the same drawing.
            near = ImageFilter.MaxFilter(5)
            lost = count(ImageChops.subtract(was, now.filter(near))) / count(was)
            added = count(ImageChops.subtract(now, was.filter(near))) / count(was)
            line = f"{k}: {lost:.1%} of what was drawn before the update is missing, {added:.1%} is new"
            if max(lost, added) > 0.02:
                out.append(line)
            else:
                say(f"{line}: the same shape in other colours")
    return out
