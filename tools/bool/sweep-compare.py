#!/usr/bin/env python3
# sweep-compare.py <ours.jsonl> <occt.jsonl> [--show N]: the bool_sweep models (crates/ops/tests/bool_sweep.rs) with
# noshape's own Boolean against OCCT's: per seed the first step where the status, the part count or a volume differs
# (the models part ways after it), else the parts' validity at the end; the mismatches by class, with seeds.
import json, re, sys, collections

def load(path):
    out = {}
    for line in open(path, errors="replace"):
        line = line.strip()
        if line:
            r = json.loads(line)
            out[r["seed"]] = r
    return out

def kind(status):
    return status.split(":")[0] if status else "?"

def what(step):
    p = step.get("params", {})
    bits = [step["step"], step["type"]]
    if step["type"] == "extrude":
        bits.append(p.get("operationType", "NEW"))
        bits.append(p.get("endBound", "BLIND"))
        if "booleanScope" in p:
            bits.append("scope")
        if p.get("oppositeDirection"):
            bits.append("flipped")
    elif step["type"] == "booleanBodies":
        bits.append(p.get("operationType", ""))
    return " ".join(bits)

def close(a, b):
    return abs(a - b) <= 1e-3 + 1e-6 * max(abs(a), abs(b))

ID = re.compile(r"\b(region|body|face|edge|vertex|feature|sketch|plane):[A-Za-z0-9.:,_-]+")

def canonical(steps, key="params"):
    """The steps' `key` with each entity id replaced by its order of first appearance (feature ids are random per
    document, so the same pick has different ids in the two runs)."""
    seen = {}
    def sub(m):
        return f"{m.group(1)}#{seen.setdefault(m.group(0), len(seen))}"
    return [ID.sub(sub, json.dumps(s.get(key), sort_keys=True)) for s in steps]

def first_difference(a, b):
    pa, pb = canonical(a.get("steps", [])), canonical(b.get("steps", []))
    # (Names after the params' ids, so a part's id maps alike in both.)
    na = canonical([{"x": [s.get("params"), s.get("names")]} for s in a.get("steps", [])], "x")
    nb = canonical([{"x": [s.get("params"), s.get("names")]} for s in b.get("steps", [])], "x")
    for i, (x, y) in enumerate(zip(a.get("steps", []), b.get("steps", []))):
        if x["step"] != y["step"] or pa[i] != pb[i] or x.get("picks") != y.get("picks"):
            return i, "diverged", f"inputs differ (ours {x['step']} {x.get('picks')}, OCCT {y['step']} {y.get('picks')})"
        if kind(x["status"]) != kind(y["status"]):
            return i, f"status ours {kind(x['status'])} / OCCT {kind(y['status'])}", f"ours: {x['status'][:160]} | OCCT: {y['status'][:160]}"
        if x["parts"] != y["parts"]:
            return i, "part count", f"ours {x['parts']} OCCT {y['parts']}"
        if not all(close(p, q) for p, q in zip(x["volumes"], y["volumes"])):
            return i, "volume", f"ours {x['volumes']} OCCT {y['volumes']}"
        if x.get("topology") != y.get("topology"):
            return i, "topology", f"ours {x.get('topology')} OCCT {y.get('topology')}"
        if na[i] != nb[i]:
            return i, "naming", f"ours {x.get('names')} OCCT {y.get('names')}"
    if len(a.get("steps", [])) != len(b.get("steps", [])):
        return None, "step count", f"ours {len(a.get('steps', []))} OCCT {len(b.get('steps', []))}"
    va = [p.get("valid") for p in a.get("end", [])]
    vb = [p.get("valid") for p in b.get("end", [])]
    if va != vb:
        return None, "validity", f"ours {va} OCCT {vb}"
    return None

def main():
    ours, occt = load(sys.argv[1]), load(sys.argv[2])
    show = int(sys.argv[sys.argv.index("--show") + 1]) if "--show" in sys.argv else 3
    classes = collections.defaultdict(list)
    errors = 0
    seeds = sorted(set(ours) & set(occt))
    alone = [f"{s} ({'OCCT' if s in ours else 'ours'} has none)" for s in sorted(set(ours) ^ set(occt))]
    for s in seeds:
        a, b = ours[s], occt[s]
        if "error" in a or "error" in b:
            errors += 1
            classes[("run error", f"ours {a.get('error')} OCCT {b.get('error')}")].append((s, None, ""))
            continue
        d = first_difference(a, b)
        if d is None:
            continue
        i, cls, detail = d
        step = a["steps"][i] if i is not None else None
        classes[(cls, what(step) if step else "end")].append((s, i, detail))
    ms = sum(len(v) for v in classes.values())
    print(f"{len(seeds)} seeds compared, {ms} differ ({errors} run errors)")
    # How much of it noshape's own Boolean did: steps whose last Boolean it took, and why it declined the others.
    steps = [x for s in seeds for x in ours[s].get("steps", []) if "decline" in x]
    declines = collections.Counter(x["decline"] for x in steps if x["decline"] and not x["decline"].startswith("not tried"))
    print(f"ours: {len(steps)} steps, {sum(declines.values())} with the last Boolean declined; top reasons:")
    for why, n in declines.most_common(8):
        print(f"{n:7d}  {why[:150]}")
    for (cls, w), xs in sorted(classes.items(), key=lambda kv: -len(kv[1])):
        print(f"{len(xs):5d}  {cls:28s} {w}")
        for s, i, detail in xs[:show]:
            print(f"         seed {s} step {i}: {detail[:300]}")
    if alone or not seeds:
        sys.exit(f"NOT MEASURED: {len(alone)} seeds in one file only: {', '.join(alone[:20])}" if alone else "NOT MEASURED: no seeds")

main()
