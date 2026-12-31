"""A take starts with Show constraints as live's was: `python3 -I tools/ui-parity/test_start_config.py` (no output when it holds)."""
import importlib.util
import json
import tempfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("run", Path(__file__).with_name("run.py"))
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)


def shown(before, own=None):
    click = {"do": {"do": "click", "on": {"checkbox": "Show constraints", "set": True}}}
    if before is not None:
        click["checked_before"] = before
    with tempfile.NamedTemporaryFile("w", suffix=".json") as f:
        json.dump({"steps": [{"do": {"do": "key", "key": "f"}}, click, dict(click, checked_before=True)]}, f)
        f.flush()
        return run.start_config({"config_files": {"sketch-options.json": own}} if own else {}, f.name).get("sketch-options.json")


assert shown(True) == {"show_constraints": True}
assert shown(False) == {"show_constraints": False}
assert shown(None) is None, "an older take doesn't say"
assert shown(True, {"show_constraints": False}) == {"show_constraints": False}, "the scenario's own choice stands"
assert run.start_config({}, None) == {}
