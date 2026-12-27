#!/usr/bin/env python3
"""pick-bodies.py BASE.jsonl NEW.jsonl...: the Shell picks whose new result takes less out than main's (a hollow left
solid), body by body. A line is one pick: doc, mm, at, out, st, b = [faces, edges, mm3] of each body, as qa keeps them.

Prints LOST rows (Ok in both, and a body over 0.1 % bigger, or other bodies whose sum is), the picks no longer Ok, and
how many picks were compared. Exit 1 with a LOST row, a pick of BASE never tried or nothing compared."""
import json, sys


def picks(paths):
    got = {}
    for p in paths:
        for j in (json.loads(l) for l in open(p) if l.startswith("{")):
            got[(j["doc"], *(round(float(x), 3) + 0.0 for x in j["at"]), int(j["out"]), float(j["mm"]))] = (j["st"], sorted(b[2] for b in j.get("b") or []))
    return got


base, new = picks(sys.argv[1:2]), picks(sys.argv[2:])
both, lost, other, not_ok = [k for k in base if k in new], 0, 0, 0
for k in both:
    (s, b), (t, n) = base[k], new[k]
    name = f"{k[0]} {k[1]:g} {k[2]:g} {k[3]:g} {'outward' if k[4] else 'inward'} {k[5]:g} mm"
    if s != "Ok" or t != "Ok":
        not_ok += s == "Ok"
        if s != t:
            print(f"{s} -> {t}: {name}")
        continue
    bigger = any(v > u * 1.001 for u, v in zip(b, n)) if len(b) == len(n) else sum(n) > sum(b) * 1.001
    other += len(b) != len(n) or any(abs(v - u) > 1e-5 * u for u, v in zip(b, n))
    if bigger:
        lost += 1
        print(f"LOST {name}: {[(u, v) for u, v in zip(b, n) if v > u * 1.001] or (b, n)} mm3")
print(f"PICK-BODIES {len(both)} of {len(base)} picks compared, {lost} take less out, {other} differ in volume, {not_ok} Ok before and not now, {len(base) - len(both)} never tried")
sys.exit(1 if lost or not both or len(both) < len(base) else 0)
