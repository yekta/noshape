"""After a document is closed in the app on Windows, its file can be renamed and its folder deleted (the app still running).
  python winclose.py <label> <noshape.exe> <new folder>      made-up documents only; exits 1 when a file stays held"""
import ctypes, os, shutil, subprocess, sys, tempfile, time
from ctypes import wintypes as W
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "release"))
import update_document as U
label, exe, root = sys.argv[1], os.path.abspath(sys.argv[2]), os.path.abspath(sys.argv[3])
os.makedirs(root)
env = dict(os.environ, NOSHAPE_NO_UPDATES="1", NOSHAPE_CONFIG_DIR=root + r"\config", NOSHAPE_CACHE_DIR=root + r"\cache", NOSHAPE_DOCUMENTS_DIR=root + r"\docs")
os.makedirs(root + r"\docs"); os.environ.update(env)
u, bad = ctypes.windll.user32, []
def say(m): print(f"{label}: {m}", flush=True)
def windows(pid):
    out = []
    def one(h, _):
        p = W.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == pid and u.IsWindowVisible(h):
            b = ctypes.create_unicode_buffer(300); u.GetWindowTextW(h, b, 300); out.append((h, b.value))
        return True
    u.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, W.HWND, W.LPARAM)(one), 0)
    return out
def held(path):
    try: os.rename(path, path + ".moved"); os.rename(path + ".moved", path); return None
    except OSError as e: return f"os error {e.winerror}"
def close(pid, name):
    w = [x for x in windows(pid) if name in x[1]]
    if not w: raise RuntimeError(f"no window named {name}: {windows(pid)}")
    u.PostMessageW(W.HWND(w[0][0]), 0x10, 0, 0); return time.time()
def free(path, t, what, alive):
    while (why := held(path)) and time.time() - t < 60: time.sleep(0.05)
    took = time.time() - t; folder = os.path.dirname(path)
    if why: bad.append(what); return say(f"FAIL {what}: still held after 60 s ({why}), app {'runs' if alive() else 'over'}")
    time.sleep(2); again, left = held(path), sorted(os.listdir(folder))
    try: shutil.rmtree(folder); gone = not os.path.exists(folder)
    except OSError as e: gone = f"os error {e.winerror}"
    ok = gone is True and not again and alive()
    if not ok: bad.append(what)
    say(f"{'ok  ' if ok else 'FAIL'} {what}: free {took:.2f} s after the close, held again {again}, folder deleted {gone} (had {left}), app {'still runs' if alive() else 'NOT RUNNING: nothing shown'}")
base = root + r"\base.noshape"; U.make(exe, base)
def copy(n): d = os.path.join(root, n); os.makedirs(d); p = os.path.join(d, n + ".noshape"); shutil.copy(base, p); return p
def start(p): return subprocess.Popen([exe, p], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
def depth(a, v):
    f = next(f for f in a.op("feature_list", tab=U.PART)["features"] if f["name"].startswith("Extrude"))
    a.op("feature_edit", tab=U.PART, feature=f["id"], params={"depth": v})
def play(what, act, second=False):
    p = copy(what.replace(" ", "-")); app = start(p); other = None
    try:
        a = U.App(p, 120); time.sleep(4)
        if second: other = copy(what.replace(" ", "-") + "-other"); start(other); U.App(other, 90); time.sleep(3)
        say(f"{what}: windows {[t for _, t in windows(app.pid)]}; while open: {held(p) or 'NOT held'}")
        act(a); free(p, close(app.pid, os.path.basename(p)[:-8]), what, lambda: app.poll() is None)
        if other: say(f"{what}: the other document's file {held(other) or 'NOT held'} (still open)")
    except Exception as e: bad.append(what); say(f"NOT MEASURED {what}: {type(e).__name__}: {str(e)[:500]}; windows {windows(app.pid)}; exit {app.poll()}")
    finally:
        app.kill(); app.wait(30); time.sleep(2)
play("opened and closed", lambda a: None)
play("edited then closed", lambda a: (depth(a, "18 mm"), time.sleep(3)))
play("closed right after an edit", lambda a: depth(a, "21 mm"))
play("drawing looked at", lambda a: (a.show(a.drawing()), time.sleep(4), a.show(U.PART), time.sleep(2)))
play("version made", lambda a: (a.op("history_create_version", name="V1"), time.sleep(2)))
play("another stays open", lambda a: None, second=True)
say(f"WINCLOSE-END {len(bad)} bad {bad}"); sys.exit(bool(bad))
