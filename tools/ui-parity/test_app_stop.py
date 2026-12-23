"""run.py stops the app it started when the run ends: `python3 -I tools/ui-parity/test_app_stop.py` (no output when it holds)."""
import os
import signal
import subprocess
import sys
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


for how in ("SIGTERM", "SIGINT", "SIGHUP", "waiting", "exit"):
    run = subprocess.Popen([sys.executable, "-I", "-c", CHILD, RUN, how], stdout=subprocess.PIPE, text=True)
    app = int(run.stdout.readline())
    if how == "waiting":
        time.sleep(1)  # until it is in app.wait()
    if how != "exit":
        run.send_signal(getattr(signal, "SIGTERM" if how == "waiting" else how))
    run.wait(timeout=10)
    for _ in range(50):
        if gone(app):
            break
        time.sleep(0.1)
    else:
        os.kill(app, signal.SIGKILL)
        raise AssertionError(f"{how}: the app {app} outlived its run")
