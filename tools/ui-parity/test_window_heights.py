"""A take's page height: its own, else its lane's nearest within 6 h: `python3 -I tools/ui-parity/test_window_heights.py` (no output when it holds)."""
import importlib.util
import json
import tempfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("run", Path(__file__).with_name("run.py"))
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)

takes = {
    "own": ("lane 1", "2026-12-01T10:00:00Z", 813, 1),
    "near": ("lane 1", "2026-12-01T12:00:00Z", 1079, 1),
    "without": ("lane 1", "2026-12-01T11:30:00Z", None, 1),
    "beside-without": ("lane 1", "2026-12-01T11:20:00Z", None, 1),
    "too-long-after": ("lane 1", "2026-12-01T18:00:01Z", None, 1),
    "other-lane": ("lane 2", "2026-12-01T11:30:00Z", None, 1),
    "no-lane": (None, "2026-12-01T11:30:00Z", None, 1),
    "one-line": ("lane 1", "2026-12-01T10:10:00Z", None, None),
}
want = {"own": 813, "near": 1079, "without": 1079, "beside-without": 1079, "too-long-after": None, "other-lane": None, "no-lane": None, "one-line": 813, "missing": None}
with tempfile.TemporaryDirectory() as folder:
    for name, (lane, at, height, indent) in takes.items():
        app = {"name": "live", **({"viewport": [1919, height]} if height else {})}
        take = {"scenario": name, "recorded": at, "app": app, "live": {"runner": lane} if lane else {}, "start": {}, "steps": []}
        (Path(folder) / f"{name}.json").write_text(json.dumps(take, indent=indent))
    (Path(folder) / "broken.json").write_text("{")
    heights = run.WindowHeights(folder)
    for name, height in want.items():
        if (got := heights.get(name)) != height:
            print(f"{name}: {got}, want {height}")
