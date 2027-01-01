"""run.py stops the app it started when the run ends: `python3 -I tools/ui-parity/test_app_stop.py` (no output when it holds)."""
import os
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RUN = str(Path(__file__).with_name("run.py"))
# A run that starts a stand-in app (a sleep), prints its pid, then waits to be stopped, or ends by itself with "exit".
CHILD = """
import importlib.util, subprocess, sys, time
spec = importlib.util.spec_from_file_location("run", sys.argv[1])
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)
run.guard_apps()
app = run.spawn_app(["sleep", "300"])
if sys.argv[2] != "exit":
    run.PLAYING = ("take", sys.argv[3], 141)
print(app.pid, flush=True)
if sys.argv[2] == "waiting":
    app.wait()
elif sys.argv[2] != "exit":
    time.sleep(300)
"""


def gone(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return True
    # A zombie of the run's own (reaped with it) counts as gone.
    try:
        return Path(f"/proc/{pid}/stat").read_text().split(") ")[1].startswith("Z")
    except OSError:
        return True


# A run stopped from outside says where its take was (spark 12-23: a slow take counted as "no result").
LOG = tempfile.NamedTemporaryFile("w", suffix=".log")
LOG.write("UI-SCRIPT step 9 click at (1, 1)\nUI-SCRIPT step 127 click at (2, 2)\n")
LOG.flush()

for how in ("SIGTERM", "SIGINT", "SIGHUP", "waiting", "exit"):
    run = subprocess.Popen([sys.executable, "-I", "-c", CHILD, RUN, how, LOG.name], stdout=subprocess.PIPE, text=True)
    app = int(run.stdout.readline())
    if how == "waiting":
        time.sleep(1)  # until it is in app.wait()
    if how != "exit":
        run.send_signal(getattr(signal, "SIGTERM" if how == "waiting" else how))
    run.wait(timeout=10)
    said = run.stdout.read()
    assert how == "exit" or "stopped from outside" in said and "step 127 of 141" in said, f"{how}: {said!r}"
    for _ in range(50):
        if gone(app):
            break
        time.sleep(0.1)
    else:
        os.kill(app, signal.SIGKILL)
        raise AssertionError(f"{how}: the app {app} outlived its run")

# A take without a recording plays (`--all`): here an app that ends at once, so the run names that, no traceback.
import importlib.util
spec = importlib.util.spec_from_file_location("run", RUN)
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
with tempfile.TemporaryDirectory() as d:
    take = Path(d) / "take.json"
    take.write_text('{"name": "take", "start": "empty", "steps": []}')
    problem = runner.run_one("/bin/true", take, Path(d) / "out.json", ":0", 10, None, Path(d) / "live" / "take.json")
    assert isinstance(problem, str) and problem, problem

# A take whose start document starts.json doesn't have: named, never played.
with tempfile.TemporaryDirectory() as d:
    Path(d, "starts.json").write_text('{"empty": {}}')
    Path(d, "take.json").write_text('{"name": "take", "start": "no-such-start", "steps": []}')
    ran = subprocess.run([sys.executable, str(RUN), "--app", "/bin/true", "--scenarios", d, "--out", str(Path(d, "out")), "--all", "take"], capture_output=True, text=True)
    assert "take: its start document `no-such-start` isn't in" in ran.stdout, ran.stdout + ran.stderr

# A take with a step that can't be played ends as not played (exit 3), and its old recording is gone.
with tempfile.TemporaryDirectory() as d:
    Path(d, "starts.json").write_text('{"empty": {}}')
    Path(d, "take.json").write_text('{"name": "take", "start": "empty", "steps": [{"do": "js", "file": "/x/new-script.js"}]}')
    old = Path(d, "out", "take.json")
    old.parent.mkdir()
    old.write_text('{"steps": []}')
    ran = subprocess.run([sys.executable, str(RUN), "--app", "/bin/true", "--scenarios", d, "--out", str(old.parent), "--all", "take"], capture_output=True, text=True)
    assert "NOT PLAYED, step 1 of 1" in ran.stdout and ran.returncode == 3 and not old.exists(), (ran.returncode, ran.stdout + ran.stderr)
