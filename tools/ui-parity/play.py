#!/usr/bin/env python3
"""Plays live's sketch takes in a test window (crates/part-studio-ui take_player_tests.rs), many at once and without a
slot, and compares the sketch with live by run.py's rules:

    play.py <test binary> <out dir> [-j N] [--graphics] [take ...]     (no takes: every sketch take from an empty Part Studio)

The binary: `cargo test -p noshape-part-studio-ui --lib --no-run`. --graphics draws for real, so that a part's edges and
the dimensions' values take the pointer (takes on a part's face need it; slower).

A line a take: match, partly played (what it left out or where it stopped), or the first difference. A difference is replayed in the app before it
counts: the player has a test window's layout.
"""
import copy, importlib.util, json, os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
takes_dir = os.path.join(here, "..", "..", "tests", "ui-parity")


def load(path):
    try:
        with open(path) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def sketch_takes():
    for f in sorted(os.listdir(takes_dir)):
        d = load(os.path.join(takes_dir, f)) if f.endswith(".json") else None
        if isinstance(d, dict) and d.get("start") == "empty" and sum("sketch_point" in json.dumps(s) for s in d.get("steps") or []) >= 3:
            yield f[:-5]


def compare(run, name, out):
    live, ours = load(os.path.join(takes_dir, "live", name + ".json")), load(os.path.join(out, name + ".json"))
    if not live or not ours:
        return "no result"
    # Only what the player knows: the sketch.
    theirs, mine = [], []
    for a, b in zip(live["steps"], ours["steps"]):
        both = all(isinstance((x.get("state") or {}).get("sketch"), dict) for x in (a, b))
        # A timed drag's click after it: whether it selected.
        timed = both and (a.get("do") or {}).get("then_click") and all(isinstance(x["state"].get("selection"), dict) for x in (a, b))
        seen = lambda x: dict({"sketch": x["state"]["sketch"]}, **({"selection": {"count": x["state"]["selection"].get("count")}} if timed else {}))
        theirs.append(dict(a, state=seen(a) if both else None))
        mine.append(dict(a, state=seen(b) if both else None))
    try:
        passed, total, *rest = run.compare(dict(live, steps=theirs), dict(live, steps=mine))
    except TypeError as e:
        return f"not compared: {e}"
    first = next((str(r) for r in rest if r), None)
    # A step not played proves nothing: such a take is played partly, never a match.
    gaps = [f"step {g['step']} without {g['what']}" for g in ours.get("left_out") or []]
    if ours.get("stopped"):
        gaps.append(f"stopped at step {ours['stopped']['step']}: {ours['stopped']['why'][:60]}")
    end = "".join(f", {g}" for g in gaps[:3]) + (f", {len(gaps) - 3} more" if len(gaps) > 3 else "")
    if passed != total:
        return f"{first} ({passed}/{total} states{end})"
    return f"partly played ({total} states as live{end})" if gaps else f"match ({total} states)"


def main():
    args = sys.argv[1:]
    jobs = 6
    if "-j" in args:
        i = args.index("-j")
        jobs = int(args[i + 1])
        del args[i:i + 2]
    graphics = "--graphics" in args
    if graphics:
        args.remove("--graphics")
    binary, out, takes = os.path.abspath(args[0]), os.path.abspath(args[1]), args[2:] or list(sketch_takes())
    os.makedirs(out, exist_ok=True)
    listed = os.path.join(out, "takes.lst")
    with open(listed, "w") as f:
        f.write("\n".join(takes) + "\n")
    procs = []
    for i in range(jobs):
        env = dict(os.environ, NOSHAPE_TAKES=listed, NOSHAPE_TAKES_DIR=os.path.abspath(takes_dir), NOSHAPE_TAKES_OUT=out, NOSHAPE_TAKES_PART=f"{i}/{jobs}")
        if graphics:
            env["NOSHAPE_TAKES_GRAPHICS"] = "1"
        log = open(os.path.join(out, f"part{i}.log"), "w")
        procs.append(subprocess.Popen([binary, "plays_live_sketch_takes", "--ignored", "--nocapture"], env=env, stdout=log, stderr=log))
    bad = sum(p.wait() != 0 for p in procs)
    spec = importlib.util.spec_from_file_location("run", os.path.join(here, "run.py"))
    run = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(run)
    for name in takes:
        print(f"{name}: {compare(run, name, out)}", flush=True)
    if bad:
        print(f"{bad} of {jobs} parts failed: see {out}/part*.log")
        sys.exit(1)


if __name__ == "__main__":
    main()
