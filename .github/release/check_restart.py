"""A previous release, installed as a user installs it, updates itself to the newest release on GitHub through its
own update card (release.yml's after-publish job; no test hook: a release build only reads GitHub's releases/latest
and only restarts when Restart is pressed). Started with a document, it must find, download and verify the release;
the card's Restart button (found on the screen by its colour) is clicked; then the new version must run with the
document reopened and be the one installed. Watched through the app's log (NOSHAPE_UPDATE_LOG, read by every build).
The document holds a part and a drawing the previous release made (update_document.py): every feature has the same
status after the update, and part and drawing are drawn the same, with a screenshot of each in the new version.
With NOSHAPE_CHECK_RESTARTS=<n> (qa-os.yml) the app is closed and started n times while the update waits, before Restart:
each time it must be ready again with the same download, not a new one (from 0.4.126 on; 0.4.125 downloads it again).
The settings folder's `updates` is looked at too (updates_folder.py): old downloads gone, a user's files still there.

  python check_restart.py --want <version> --exe <installed program> --log <log> --doc <document> --shots <dir> -- <start command...>

The start command starts the installed app with the document, as a user does (the log and NOSHAPE_NO_SETUP_PROMPT are
in its environment). GitHub allows 60 unauthenticated requests an hour per address and the runners share addresses:
a rate-limited app waits as long as GitHub says (up to an hour), so the wait for the release is long. Exits 1 with
the reason (also in the job summary) on any failure.
"""
import argparse
import ctypes
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time

from PIL import ImageGrab

import update_document
import updates_folder

a = argparse.ArgumentParser()
a.add_argument("--want", required=True)
a.add_argument("--exe", required=True)
a.add_argument("--log", required=True)
a.add_argument("--doc", required=True)
a.add_argument("--shots", required=True)
a.add_argument("--label", default="")
a.add_argument("--find-minutes", type=float, default=75)
a.add_argument("--card-wait", type=float, default=0, help="seconds on the card before Restart (default: pressed at once)")
a.add_argument("start", nargs=argparse.REMAINDER)
args = a.parse_args()
start_cmd = args.start[1:] if args.start[:1] == ["--"] else args.start
os.makedirs(args.shots, exist_ok=True)
BLUE = (0x16, 0x51, 0xB0)  # the card's Restart button (crates/app updates.rs card_button)
t0 = time.time()


def say(m):
    print(f"[{time.time() - t0:6.0f} s] {m}", flush=True)


def fail(why):
    say(f"FAILED: {why}")
    say("app log:\n" + read_log())
    if sys.platform == "win32":  # an app that ended by itself is in Windows' own record
        ps = ("Get-Process noshape -ErrorAction SilentlyContinue | Format-List Id, StartTime, Responding; Get-WinEvent -FilterHashtable @{LogName='Application'; "
              "StartTime=(Get-Date).AddMinutes(-15)} -ErrorAction SilentlyContinue | Where-Object { $_.Message -match 'noshape' } | Select-Object -First 12 | Format-List TimeCreated, ProviderName, Id, Message")
        r = subprocess.run(["powershell.exe", "-NoProfile", "-Command", ps], capture_output=True, text=True, timeout=120)
        say("noshape in Windows' record:\n" + r.stdout[-9000:])
    shot("failed")
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as f:
            f.write(f"### :x: The installed previous release didn't update itself to v{args.want}{' (' + args.label + ')' if args.label else ''}\n\n{why}\n\n")
    sys.exit(1)


def read_log():
    try:
        return open(args.log, encoding="utf-8", errors="replace").read()
    except OSError:
        return ""


def wait_for(lines, minutes, stop=()):
    """Every string of `lines`, in order, in the log within `minutes`; a line with a `stop` string ends the wait."""
    end, last_note = time.time() + minutes * 60, ""
    while True:
        text, want = read_log(), list(lines)
        for line in text.splitlines():
            if want and want[0] in line:
                want.pop(0)
            if any(s in line for s in stop):
                fail(f"the app said: {line.strip()}")
        if not want:
            return text
        notes = [l for l in text.splitlines() if "rate limited" in l or "check:" in l]
        if notes and notes[-1] != last_note:
            last_note = notes[-1]
            say(last_note.strip())
        if time.time() > end:
            fail(f"no log line with {want[0]!r} after {minutes:.0f} min" + (f" (last: {last_note.strip()})" if last_note else ""))
        time.sleep(2)


def shot(name):
    try:
        img = grab()
        img.save(os.path.join(args.shots, f"{name}.png"))
        return img
    except Exception as e:  # a screenshot is evidence, not the check
        say(f"screenshot {name}: {e}")


if sys.platform == "win32":
    ctypes.windll.user32.SetProcessDPIAware()


def grab():
    return ImageGrab.grab(all_screens=True) if sys.platform == "win32" else ImageGrab.grab()


def screen_scale(img):
    """Screenshot pixels per click unit (macOS clicks in points; a Retina screenshot has two pixels per point)."""
    if sys.platform != "darwin":
        return 1.0
    cg = ctypes.cdll.LoadLibrary("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")

    class Rect(ctypes.Structure):
        _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double), ("w", ctypes.c_double), ("h", ctypes.c_double)]

    cg.CGMainDisplayID.restype = ctypes.c_uint32
    cg.CGDisplayBounds.restype = Rect
    cg.CGDisplayBounds.argtypes = [ctypes.c_uint32]
    return img.width / cg.CGDisplayBounds(cg.CGMainDisplayID()).w


def find_button(img):
    """The centre of the blue button lowest on the screen (at least 30 px wide and 12 rows tall; its white label
    breaks the rows in its middle), or None."""
    px, (w, h) = img.convert("RGB").load(), img.size
    near = lambda c: all(abs(c[i] - BLUE[i]) <= 8 for i in range(3))
    found, group = None, []
    for y in list(range(h // 3, h)) + [None]:
        row = None
        if y is not None:
            run = best = end = count = 0
            for x in range(w):
                if near(px[x, y]):
                    run, count = run + 1, count + 1
                    if run > best:
                        best, end = run, x
                else:
                    run = 0
            if best >= 30 or (best >= 6 and count >= 25):
                row = (y, end - best + 1, end, best >= 30)
        if row:
            group.append(row)
            continue
        solid = [g for g in group if g[3]]
        if len(group) >= 12 and solid:
            found = ((min(g[1] for g in solid) + max(g[2] for g in solid)) // 2, (group[0][0] + group[-1][0]) // 2)
        group = []
    return found


def click(x, y):
    if sys.platform == "win32":
        u = ctypes.windll.user32
        u.SetCursorPos(x, y)
        time.sleep(0.3)
        u.mouse_event(0x0002, 0, 0, 0, 0)
        time.sleep(0.08)
        u.mouse_event(0x0004, 0, 0, 0, 0)
    elif sys.platform == "darwin":
        cg = ctypes.cdll.LoadLibrary("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")

        class Point(ctypes.Structure):
            _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double)]

        cg.CGEventCreateMouseEvent.restype = ctypes.c_void_p
        cg.CGEventCreateMouseEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint32, Point, ctypes.c_uint32]
        cg.CGEventPost.argtypes = [ctypes.c_uint32, ctypes.c_void_p]
        for kind in (5, 1, 2):  # moved, left down, left up
            cg.CGEventPost(0, cg.CGEventCreateMouseEvent(None, kind, Point(x, y), 0))
            time.sleep(0.1)
    else:
        subprocess.run(["xdotool", "mousemove", str(x), str(y), "sleep", "0.3", "click", "1"], check=True)


def film():
    """The screen twice a second, a picture named by its milliseconds whenever it changed (NOSHAPE_CHECK_FILM: qa-os.yml's
    update job; a film is made of them afterwards, so the runner needs no encoder)."""
    folder, last = os.path.join(args.shots, "film"), None
    os.makedirs(folder, exist_ok=True)
    while True:
        try:
            img = grab().convert("RGB")
            img.thumbnail((1280, 1280))
            if img.tobytes() != last:
                last = img.tobytes()
                img.save(os.path.join(folder, f"{int((time.time() - t0) * 1000):08}.jpg"), quality=80)
        except Exception as e:
            say(f"film: {e}")
            time.sleep(5)
        time.sleep(0.5)


# 1. The installed release and a document, then the app started as a user starts it.
v = subprocess.run([args.exe, "--version"], capture_output=True, text=True, timeout=120).stdout.strip()
say(f"installed: {v}; updating to v{args.want}")
fresh = args.want in v.split()
if fresh and not os.environ.get("NOSHAPE_CHECK_FRESH"):
    fail(f"v{args.want} is installed already: nothing to update")
if os.path.exists(args.doc):
    fail(f"{args.doc} exists already: the check makes its own document")
try:
    update_document.make(args.exe, args.doc)
except Exception as e:
    fail(f"the document couldn't be made with {v}: {e}")
if os.path.exists(args.log):
    os.remove(args.log)
env = dict(os.environ, NOSHAPE_UPDATE_LOG=args.log, NOSHAPE_NO_SETUP_PROMPT="1")
env.pop("NOSHAPE_NO_UPDATES", None)
if os.environ.get("NOSHAPE_CHECK_FILM"):
    threading.Thread(target=film, daemon=True).start()
say(f"starting: {start_cmd}")
subprocess.Popen(start_cmd, env=env, stdin=subprocess.DEVNULL, start_new_session=sys.platform != "win32")

# 2. What the previous release shows of its document.
wait_for(["started "], 5)
drawn = os.path.join(os.path.dirname(args.log), "drawn")  # written by the app: on Windows another account's
os.makedirs(drawn, exist_ok=True)


def look(name):
    try:
        app = update_document.App(args.doc)
        seen = app.look(drawn, name)
        for f in seen["files"].values():
            shutil.copy(f, args.shots)
        for tab in (app.drawing(), update_document.PART):  # ends on the part, as a user leaves it
            app.show(tab)
            kind, end = "part" if tab == update_document.PART else "drawing", time.time() + 60
            while True:  # a drawing opened for the first time is worked out first
                time.sleep(3)
                img = shot(f"{name}-app-{kind}")
                if img is None or update_document.on_screen(img):
                    break
                if time.time() > end:
                    fail(f"the {kind} doesn't show in the window {name} the update")
        return seen
    except Exception as e:
        fail(f"the document in the app, {name} the update: {e}")


before = look("before")
say(f"before the update: {before['features']}, {before['bodies']}, {len(before['views'])} views")
if len(before["features"]) < 4 or not before["bodies"] or not before["views"] or any(s != "Ok" for _, s in before["features"]):
    fail("the previous release doesn't show its own document right")
if fresh:  # qa-os.yml: the newest release itself installed, nothing to update
    say(f"OK: v{args.want} installed, its part and drawing shown")
    sys.exit(0)

try:
    say(f"old downloads and a user's files put into {updates_folder.put(args.doc, args.exe)}")
except Exception as e:
    fail(f"the updates folder: {e}")

# 3. Found on GitHub, downloaded and verified (the card says "Updated - restart to finish").
wait_for([f"found {args.want}", f"verified {args.want}"], args.find_minutes, stop=[f"refused {args.want}", "manual:"])
say(f"verified; the card shows Restart: pressed {'at once, as users do' if not args.card_wait else f'after {args.card_wait:.0f} s'}")
time.sleep(args.card_wait)



def closed(pid, seconds):
    end = time.time() + seconds
    while time.time() < end:
        if sys.platform == "win32":
            r = subprocess.run(["tasklist", "/FI", f"PID eq {pid}", "/NH"], capture_output=True, text=True, timeout=60)
            gone = str(pid) not in r.stdout.split()
        else:
            try:
                os.kill(pid, 0)
                gone = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True).stdout.strip().startswith("Z")
            except ProcessLookupError:
                gone = True
        if gone:
            return True
        time.sleep(1)
    return False


def close_app():
    """The running app, by the number in its own log: asked to close, ended by force if it doesn't within 20 s."""
    pid = int(re.findall(r"^app (\d+): started ", read_log(), re.M)[-1])
    for how in ("asked to close", "ended by force"):
        force = how != "asked to close"
        if sys.platform == "win32":
            subprocess.run(["taskkill", "/PID", str(pid)] + (["/F"] if force else []), capture_output=True, timeout=60)
        else:
            os.kill(pid, signal.SIGKILL if force else signal.SIGTERM)
        if closed(pid, 20):
            say(f"app {pid} {how}")
            return
    fail(f"app {pid} doesn't close")


def waiting_download():
    d = updates_folder.folder()
    names = [n for n in updates_folder.archives(args.want, args.exe) if os.path.isfile(os.path.join(d, n))]
    return {n: (os.path.getsize(os.path.join(d, n)), os.stat(os.path.join(d, n)).st_mtime_ns, updates_folder.digest(os.path.join(d, n))) for n in names}


for n in range(1, int(os.environ.get("NOSHAPE_CHECK_RESTARTS") or 0) + 1):
    waits = waiting_download()
    if not waits:
        fail(f"no download of v{args.want} waits in {updates_folder.folder()}: {sorted(os.listdir(updates_folder.folder()))}")
    close_app()
    if waiting_download() != waits:
        fail(f"closing the app changed the waiting download: {waits} before, {waiting_download()} after")
    with open(os.path.join(args.shots, f"log-before-restart-{n}.txt"), "w", encoding="utf-8") as f:
        f.write(read_log())
    os.remove(args.log)
    subprocess.Popen(start_cmd, env=env, stdin=subprocess.DEVNULL, start_new_session=sys.platform != "win32")
    began = time.time()
    wait_for(["started ", f"verified {args.want}"], args.find_minutes, stop=[f"refused {args.want}", "manual:"])
    if waiting_download() != waits:
        fail(f"restart {n}: v{args.want} was downloaded again: {waits} before, {waiting_download()} after")
    say(f"restart {n} of the waiting update: ready again after {time.time() - began:.0f} s with the same download {', '.join(waits)}")
    shot(f"waiting-{n}")

# 4. Restart pressed: the button found on the screen, clicked until the app says it restarts.
for attempt in range(6):
    img = shot(f"ready-{attempt}")
    at = find_button(img) if img else None
    if not at:
        say("no Restart button on the screen yet")
        time.sleep(5)
        continue
    s = screen_scale(img)
    x, y = int(at[0] / s), int(at[1] / s)
    say(f"Restart at {x},{y}")
    click(x, y)
    deadline = time.time() + 15
    while time.time() < deadline and "restarting into" not in read_log():
        time.sleep(1)
    if "restarting into" in read_log():
        break
else:
    fail("Restart never took: no button found or no restart after clicking it (screenshots in the artifact)")

# 5. The new version runs with the document and is the one installed.
text = wait_for([f"restarting into {args.want} with 1 document(s)", "helper: swapped", f"started {args.want}", "reopened 1 document(s)"], 10, stop=["update failed", "helper: failed"])
time.sleep(5)
shot("after")
v = subprocess.run([args.exe, "--version"], capture_output=True, text=True, timeout=120).stdout.strip()
if args.want not in v.split():
    fail(f"the new version runs, but {args.exe} --version says {v!r}")
say("app log:\n" + text)
after = look("after")
say(f"after the update: {after['features']}, {after['bodies']}, {len(after['views'])} views")
wrong = update_document.differences(before, after, say)
if wrong:
    fail("the document isn't the same after the update: " + "; ".join(wrong))
say("the part and the drawing are the same after the update")
lines, wrong = updates_folder.look(args.want)
say("the updates folder after the update:\n" + "\n".join(lines))
say("updates folder: " + ("; ".join(wrong) if wrong else "only what is needed and the user's files"))
if any("not the updater's" in w for w in wrong) or (wrong and updates_folder.required(args.want)):
    fail("the updates folder after the update: " + "; ".join(wrong))
say(f"OK: updated to {v} through the update card's Restart, document reopened")
summary = os.environ.get("GITHUB_STEP_SUMMARY")
if summary:
    with open(summary, "a", encoding="utf-8") as f:
        f.write(f"### :white_check_mark: The installed previous release updated itself to v{args.want}{' (' + args.label + ')' if args.label else ''}\n\nFound, downloaded and verified from GitHub, Restart pressed, document reopened with its part and drawing unchanged ({time.time() - t0:.0f} s).\n\n")
