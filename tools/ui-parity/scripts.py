"""What live's own scripts (a scenario's `js` steps) do: `scripts.json` lists those that only read the page and those that
act on it (click, press, move, type, reload). run.py stops a take at a script that acts and that it can't play, and at one
the list doesn't name. `python3 tools/ui-parity/scripts.py [scenarios folder]` adds the scenarios' new scripts, read from
their own files (run it where live's recordings are made); look its answer over. An acting script's value there names the
field of its answer that is empty when it had nothing to do."""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
LIST = HERE / "scripts.json"
ACTS = re.compile(r"\bmouse\.(?:click|dblclick|down|up|move|wheel)\b|\bkeyboard\.(?:press|type|down|up|insertText)\b|\bpage\.(?:click|dblclick|hover|fill|type|press|reload|goto|setViewportSize)\b|\.click\(|dblclick\(|dispatchEvent|\.focus\(|insertText|Input\.dispatch")


def acts(source):
    return bool(ACTS.search(re.sub(r"(?m)^\s*//.*$", "", source)))


def scripts_of(scenario):
    steps = scenario.get("steps") if isinstance(scenario, dict) else None
    return {s["file"] for s in steps or [] if isinstance(s, dict) and s.get("do") == "js" and s.get("file")}


def main():
    known = json.loads(LIST.read_text()) if LIST.exists() else {"reads": [], "acts": {}}
    files = {}
    folder = Path(sys.argv[1]) if sys.argv[1:] else HERE.parents[1] / "tests" / "ui-parity"
    for p in folder.glob("*.json"):
        for f in scripts_of(json.loads(p.read_text())):
            files.setdefault(Path(f).name, set()).add(f)
    lost = []
    for name, paths in sorted(files.items()):
        if name in known["acts"] or name in known["reads"]:
            continue
        sources = [Path(p).read_text(errors="replace") for p in paths if Path(p).exists()]
        if not sources:
            lost.append(name)
        elif any(map(acts, sources)):
            known["acts"][name] = None
            print(name, "acts")
        else:
            known["reads"].append(name)
            print(name, "reads")
    known["reads"].sort()
    known["acts"] = dict(sorted(known["acts"].items()))
    LIST.write_text(json.dumps(known, indent=1) + "\n")
    if lost:
        print("no source here:", *lost)
    return bool(lost)


if __name__ == "__main__":
    sys.exit(main())
