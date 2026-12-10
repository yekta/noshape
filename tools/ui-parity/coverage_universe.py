#!/usr/bin/env python3
"""Coverage of an area by the interaction suite, against the area's universe (tools/ui-parity/universe/<area>.json):
every tool, menu row, shortcut, dialog and Preferences control live has there, from live's captures (each item's
`source`). Cloud features (`"cloud": true`: sign-in, sharing, comments, App Store, plan upsells) are listed but not
counted.

    tools/ui-parity/coverage_universe.py <area> [--markdown] [--uncovered]

An item counts as covered by a scenario whose steps contain one of its `via` chains in order (other steps may come
between). A chain is a list of step patterns: `{"do": "rclick", "on": {"doc_tab": "*"}}`, `{"on": {"menu":
"Duplicate"}}`, `{"do": "key", "key": "alt+t"}`; a value "*" matches anything, "re:<regex>" a regular expression
(whole value), and an `on` pattern matches a target holding those keys with those values. `"_next": true` asks for the
very next action (waits, hovers, moves and shots may come between; a context menu's row right after its right-click);
`"_no": <pattern>` for no step matching it between the previous one and this one; `"_any": [<pattern>…]` matches a step
matching one of them. A scenario's view
(`"window"` / `"theme"`) is a first step `{"do": "view", "width": 1480, "theme": "dark"}`. An item without `via` is
not covered by anything yet.
"""
import argparse
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def value_matches(pat, val):
    if pat == "*":
        return val is not None
    if isinstance(pat, str) and pat.startswith("re:"):
        # (A number, as a view's width, by its digits.)
        val = str(val) if isinstance(val, (int, float)) and not isinstance(val, bool) else val
        return isinstance(val, str) and re.fullmatch(pat[3:], val) is not None
    if isinstance(pat, dict):
        return isinstance(val, dict) and all(value_matches(v, val.get(k)) for k, v in pat.items())
    return pat == val


def step_matches(pat, step):
    if "_any" in pat and not any(step_matches(p, step) for p in pat["_any"]):
        return False
    for k, v in pat.items():
        if k.startswith("_"):
            continue
        if k == "key":
            if norm_key(step.get("key", "")) != norm_key(v):
                return False
        elif not value_matches(v, step.get(k)):
            return False
    return True


def norm_key(k):
    return "+".join(sorted(p for p in k.lower().replace("ctrl", "mod").replace("cmd", "mod").split("+") if p))


PASSIVE = ("wait", "hover", "move", "shot")


def chain_in(chain, steps, k=0, start=0):
    if k == len(chain):
        return True
    pat = chain[k]
    for j in range(start, len(steps)):
        if step_matches(pat, steps[j]):
            if chain_in(chain, steps, k + 1, j + 1):
                return True
            if k == 0:
                continue
        if k and pat.get("_next") and steps[j].get("do") not in PASSIVE:
            return False
        if k and "_no" in pat and step_matches(pat["_no"], steps[j]):
            return False
    return False


class Index:
    """Which scenarios hold which plain values, so a chain is only tried where all its literal values occur."""

    def __init__(self, scenarios):
        self.by_value = defaultdict(set)
        for i, (_, steps) in enumerate(scenarios):
            for v in values_of(steps):
                self.by_value[v].add(i)
        self.regex = {}

    def of_value(self, v):
        if not isinstance(v, str) or v == "*":
            return None
        if not v.startswith("re:"):
            return self.by_value.get(v, set())
        if v not in self.regex:
            rx = re.compile(v[3:])
            self.regex[v] = set().union(*(s for val, s in self.by_value.items() if rx.fullmatch(val)))
        return self.regex[v]

    def of_pattern(self, pat):
        out = None
        if "_any" in pat:
            subs = [self.of_pattern(p) for p in pat["_any"]]
            out = None if any(x is None for x in subs) else set().union(*subs)
        for k, v in pat.items():
            if k.startswith("_") or k == "key":
                continue
            for c in (self.of_pattern(v),) if isinstance(v, dict) else (self.of_value(v),):
                if c is not None:
                    out = c if out is None else out & c
        return out

    def of_chain(self, chain, every):
        out = every
        for pat in chain:
            c = self.of_pattern(pat)
            if c is not None:
                out = out & c
        return out


def values_of(steps):
    out = set()
    for s in steps:
        for v in s.values():
            if isinstance(v, dict):
                out |= values_of([v])
            elif isinstance(v, str):
                out.add(v)
            elif isinstance(v, (int, float)) and not isinstance(v, bool):
                # (A view's width, for a "re:" pattern.)
                out.add(str(v))
    return out


def steps_of(sc):
    # A drag's `from` is where its press is: it matches `on` patterns too.
    out = []
    # The scenario's view (live 2466: `"window": {"width": 1480}`, `"theme": "dark"`) as a first step
    # `{"do": "view", "width": …, "theme": …}`, so a chain can ask for a narrow window or the dark theme.
    if sc.get("window") or sc.get("theme"):
        out.append({"do": "view", "width": (sc.get("window") or {}).get("width", 1919), "theme": sc.get("theme", "light")})
    for s in sc.get("steps", []):
        if s.get("do") == "drag":
            s = dict(s, on=s.get("from"))
        out.append(s)
    return out


def coverage(area, scenarios_dir):
    universe = json.loads((Path(__file__).parent / "universe" / f"{area}.json").read_text())
    items = [i for i in universe["items"] if not i.get("cloud")]
    scenarios = []
    for path in sorted(Path(scenarios_dir).glob("*.json")):
        if path.stem == "starts":
            continue
        try:
            sc = json.loads(path.read_text())
        except ValueError as e:
            print(f"{path.name}: not a scenario ({e}), skipped", file=sys.stderr)
            continue
        scenarios.append((sc.get("name", path.stem), steps_of(sc)))
    index = Index(scenarios)
    every = set(range(len(scenarios)))
    hits = {}
    for item in items:
        found = set()
        for c in item.get("via") or []:
            found |= {i for i in index.of_chain(c, every) - found if chain_in(c, scenarios[i][1])}
        hits[item["id"]] = [scenarios[i][0] for i in sorted(found)]
        # A "manual capture" item (lead 11-16: what live's recorder can't read, a cursor, a held key, a browser toast):
        # covered by our GPUI test matching live2's written capture, not by a scenario.
        if (item.get("manual") or {}).get("test"):
            hits[item["id"]].append("manual:" + item["manual"]["test"])
    return universe, items, hits


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("area", help="documents | versions | variable-studio | feature-studio")
    ap.add_argument("--scenarios", default=str(ROOT / "tests/ui-parity"))
    ap.add_argument("--markdown", action="store_true")
    ap.add_argument("--uncovered", action="store_true", help="list what no scenario exercises, most used first")
    args = ap.parse_args()
    universe, items, hits = coverage(args.area, args.scenarios)
    by_cat = defaultdict(lambda: [0, 0])
    for item in items:
        by_cat[item["category"]][1] += 1
        by_cat[item["category"]][0] += bool(hits[item["id"]])
    covered = sum(c for c, _ in by_cat.values())
    total = sum(t for _, t in by_cat.values())
    cloud = sum(1 for i in universe["items"] if i.get("cloud"))
    scen = {n for h in hits.values() for n in h}
    if args.markdown:
        print(f"| {args.area}: kind | covered |")
        print("|---|---|")
        for cat, (c, t) in sorted(by_cat.items()):
            print(f"| {cat} | {c}/{t} |")
        print(f"| **all** | **{covered}/{total} ({100 * covered / max(total, 1):.1f} %)** |")
    else:
        for cat, (c, t) in sorted(by_cat.items()):
            print(f"{cat}: {c}/{t}")
    print(f"coverage {args.area}: {covered}/{total} items ({100 * covered / max(total, 1):.1f} %) by {len(scen)} scenarios; {cloud} cloud items not counted")
    if args.uncovered:
        for item in sorted(items, key=lambda i: (i.get("freq", 3), i["category"], i["id"])):
            if not hits[item["id"]]:
                pending = " [manual capture pending]" if item.get("manual") else ""
                print(f"  freq {item.get('freq', 3)}  {item['category']:15} {item['name']}  ({item['where']}){pending}")


if __name__ == "__main__":
    raise SystemExit(main())
