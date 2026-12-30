"""macOS: a release, installed as a user installs it, is ended by Quit in the Dock's menu with a document open: it must
end by itself with the last edit in the document's file, no crash report, nothing left beside the file, and open the
document again as it was.

  python3 dock_quit.py --app /Applications/noshape.app --out <dir>

Two rounds. In the first the app is started as from the Finder and has been still for a while; in the second it is this
script's child (its exit status shows how it ended) and an edit comes right before Quit, the model still being worked out.
The Dock's own menu is used through System Events; where the Dock can't be reached the app gets the quit event the Dock
sends, and the report says so.

Not checked here: a quit that has to wait ("Saving…"). ✓ stores an edit at once, however heavy the model; Quit waits only
for a value that was still being worked out at ✓ (an arrow just let go), and no click on a runner hits that moment every
time. crates/app/src/quit_tests.rs and workspace_tests.rs (a_waiting_quit_says_so) hold it still and check it.
"""
import argparse
import glob
import os
import sqlite3
import subprocess
import sys
import time

from PIL import ImageGrab

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "release"))
import update_document as ud  # noqa: E402

a = argparse.ArgumentParser()
a.add_argument("--app", required=True)
a.add_argument("--out", required=True)
args = a.parse_args()
exe = os.path.join(args.app, "Contents/MacOS/noshape")
os.makedirs(args.out, exist_ok=True)
drawn = os.path.join(args.out, "drawn")
os.makedirs(drawn, exist_ok=True)
doc = os.path.expanduser("~/Documents/dock quit check.noshape")
ENV = {"NOSHAPE_NO_SETUP_PROMPT": "1", "NOSHAPE_NO_UPDATES": "1"}
QUIT_WITHIN = 15
t0, notes = time.time(), []


def say(m):
    print(f"[{time.time() - t0:5.1f} s] {m}", flush=True)
    notes.append(m)


def finish(why=None):
    if why:
        say(f"FAILED: {why}")
        shot("failed")
    head = ":x: Quit from the Dock" if why else ":white_check_mark: Quit from the Dock"
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as f:
            f.write(f"### {head}\n\n" + "\n".join(f"- {n}" for n in notes) + "\n")
    sys.exit(1 if why else 0)


def shot(name):
    try:
        ImageGrab.grab().save(os.path.join(args.out, f"{name}.png"))
    except Exception as e:  # a picture is evidence, not the check
        say(f"screenshot {name}: {e}")


def osa(script):
    r = subprocess.run(["osascript", "-e", script], capture_output=True, text=True, timeout=60)
    return r.returncode, (r.stdout or r.stderr).strip()


ICON = 'tell application "System Events" to tell process "Dock" to tell (first UI element of list 1 whose name is "Noshape")'


def dock_menu():
    """Opens the menu of the app's icon in the Dock; its items, or None where the Dock can't be reached."""
    rc, said = osa(ICON + '\nperform action "AXShowMenu"\ndelay 1\nreturn name of menu items of menu 1\nend tell')
    say(f"the Dock's menu: {said}")
    return said if rc == 0 and "Quit" in said else None


def quit_from_dock():
    rc, said = osa(ICON + '\nclick menu item "Quit" of menu 1\nend tell')
    if rc:
        finish(f"Quit in the Dock's menu couldn't be clicked: {said}")


def quit_event():
    rc, said = osa('tell application id "app.noshape.noshape" to quit')
    say(f"sent the quit event the Dock sends, not the Dock's own menu (exit {rc} {said})")


def alive(pid):
    # A child that ended stays a zombie until its status is read.
    r = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True)
    return r.stdout.strip() not in ("",) and not r.stdout.strip().startswith("Z")


def crash_reports():
    folders = ["~/Library/Logs/DiagnosticReports", "/Library/Logs/DiagnosticReports"]
    return {f for d in folders for f in glob.glob(os.path.join(os.path.expanduser(d), "[Nn]oshape*"))}


def wait_ended(pid, since):
    while alive(pid):
        if time.time() - since > QUIT_WITHIN:
            finish(f"the app still runs {QUIT_WITHIN} s after Quit")
        time.sleep(0.05)
    say(f"the app ended {time.time() - since:.1f} s after Quit")


def file_is_whole(name):
    left = [os.path.basename(f) for f in glob.glob(glob.escape(doc) + "-*")]
    if left:
        finish(f"{name}: left beside the document: {left}")
    db = sqlite3.connect(f"file:{doc.replace(' ', '%20')}?mode=ro&immutable=1", uri=True)
    ok = db.execute("PRAGMA integrity_check").fetchone()[0]
    db.close()
    if ok != "ok":
        finish(f"{name}: the document's file: {ok}")
    say("the document's file is whole, nothing left beside it")


def depth(app):
    f = app.op("feature_get", tab=ud.PART, feature="Extrude 1")
    return str(f["params"]["depth"])


def ready(app, name):
    app.show(ud.PART)
    end = time.time() + 60
    while time.time() < end:
        time.sleep(2)
        if ud.on_screen(ImageGrab.grab()):
            break
    else:
        finish(f"{name}: the part doesn't show in the window")
    shot(name)


def round_of(n, start, new_depth, at_once):
    say(f"round {n}: started {'by this script' if start == 'child' else 'as from the Finder'}, "
        f"{'an edit right before Quit' if at_once else 'still for a while before Quit'}")
    reports = crash_reports()
    child = None
    if start == "child":
        child = subprocess.Popen([exe, doc], env=dict(os.environ, **ENV), stdin=subprocess.DEVNULL, start_new_session=True)
    else:
        subprocess.run(["open", "-a", args.app] + [x for k, v in ENV.items() for x in ("--env", f"{k}={v}")] + [doc], check=True)
    app = ud.App(doc)
    pid = app.server["pid"]
    ready(app, f"round{n}-open")
    menu = None
    if not at_once:
        app.op("feature_edit", tab=ud.PART, feature="Extrude 1", params={"depth": new_depth})
        time.sleep(5)
        menu = dock_menu()
    else:
        menu = dock_menu()
        shot(f"round{n}-dock-menu")
        app.op("feature_edit", tab=ud.PART, feature="Extrude 1", params={"depth": new_depth})
    if menu and not at_once:
        shot(f"round{n}-dock-menu")
    since = time.time()
    quit_from_dock() if menu else quit_event()
    if child:
        try:
            status = child.wait(timeout=QUIT_WITHIN)
        except subprocess.TimeoutExpired:
            finish(f"the app still runs {QUIT_WITHIN} s after Quit")
        say(f"the app ended {time.time() - since:.1f} s after Quit with exit status {status}")
        if status:
            finish(f"round {n}: exit status {status}")
    else:
        wait_ended(pid, since)
    time.sleep(8)  # a crash report is written a few seconds after the end
    new = crash_reports() - reports
    if new:
        finish(f"round {n}: crash report {sorted(new)}")
    say("no crash report")
    file_is_whole(f"round {n}")
    subprocess.run(["open", "-a", args.app] + [x for k, v in ENV.items() for x in ("--env", f"{k}={v}")] + [doc], check=True)
    app = ud.App(doc)
    if app.server["pid"] == pid:
        finish("the app that answers is the one that was quit")
    ready(app, f"round{n}-again")
    got = depth(app)
    seen = app.look(drawn, f"round{n}")
    say(f"opened again: Extrude 1 {got}, {seen['features']}, {seen['bodies']}, {len(seen['views'])} views")
    if new_depth not in got:
        finish(f"round {n}: the last edit ({new_depth}) isn't in the document: {got}")
    if any(s != "Ok" for _, s in seen["features"]) or not seen["bodies"] or not seen["views"]:
        finish(f"round {n}: the document doesn't open as it was")
    osa('tell application id "app.noshape.noshape" to quit')
    wait_ended(app.server["pid"], time.time())
    return bool(menu), seen["bodies"][0][3]


v = subprocess.run([exe, "--version"], capture_output=True, text=True, timeout=120).stdout.strip()
say(f"{v} on macOS {subprocess.run(['sw_vers', '-productVersion'], capture_output=True, text=True).stdout.strip()}")
if os.path.exists(doc):
    finish(f"{doc} exists already: the check makes its own document")
ud.make(exe, doc)
first, thick = round_of(1, "finder", "20 mm", False)
second, thicker = round_of(2, "child", "25 mm", True)
if not thicker > thick * 1.1:
    finish(f"the part's volume after the second edit is {thicker}, after the first {thick}")
say(f"OK: {'by the Dock’s own menu' if first and second else 'by the quit event the Dock sends'}, both times")
finish()
