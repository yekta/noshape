#!/usr/bin/env python3
"""Builds tools/ui-parity/universe/part-studio.json and sketch.json from live's recordings (tests/ui-parity/live/*.json):
every context-menu row, toolbar / view menu row, dialog field, dialog tab and dropdown option live showed in a Part
Studio or a sketch, with `via` chains for tools/ui-parity/coverage_universe.py. The toolbar, sketch tools and
shortcuts stay with coverage.py (its lists are live's toolbar and Keyboard shortcuts sheet).

    tools/ui-parity/universe_harvest.py [--write]
"""
import argparse
import json
import re
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SC = ROOT / "tests/ui-parity"
# Other areas' takes (their universes are their own files).
OTHER = ("asm", "dr", "drw", "docs", "doc-", "vs-", "fs-", "rel-", "ver", "prefs", "history", "tm-")
NAME = re.compile(r"\b(?:[A-Z][A-Za-z]*(?: [a-z]+)*) \d+\b")
# Names of things in the start documents that appear in rows ("Copy Bracket", "Switch to \"Large\"").
DOC_NAMES = ["Bracket <A", "Bracket", "Hole block", "Plate/v2: x", "uip-blend-block.step", "dx-image.png", '"Large"',
             '"Copy of Default"', "Boss sketch", "Front plane", "Top plane", "Right plane"]
GEOM = ["face", "edge", "vertex", "part", "plane", "origin", "feature", "sketch_point", "world"]
# A right-click target's group: which menu it opens.
GROUPS = {"empty": "graphics", "world": "graphics", "px": "graphics", "chip/field": "field"}
NOT_PS = {"doc_tab", "history_row", "cp_header", "", "annotation"}
NO_TOOL = {"on": {"tool": "*"}}
LONG_LIST = 25
# Dialogs whose numbers are results, not inputs.
READOUTS = {"Mass and section properties", "Measure"}


def norm_row(r):
    r = NAME.sub("‹n›", r)
    for n in DOC_NAMES:
        r = r.replace(n, "‹n›")
    return re.sub(r"^\d+ ", "‹k› ", r).strip()


def row_pat(r):
    if "‹" not in r:
        return r
    return "re:" + re.escape(r).replace("‹n›", ".+").replace("‹k›", r"\d+")


def dialog_type(title):
    t = re.sub(r" \d+$", "", title.strip())
    if re.match(r"^(Ø|M\d|\d+/\d+-\d+|#\d+-\d+)", t) and ("↧" in t or "THRU" in t):
        return "Hole"
    if t.startswith("Routing curve ("):
        return "Routing curve"
    if t.startswith("#"):
        return "Variable"
    if re.match(r"^Export \d+ Parts$", t):
        return "Export"
    if re.match(r"^(Create version from|Restoring changes|Merging changes|Create workspace from|Create Release)", t):
        return None
    return t


def sketch_tools():
    src = (ROOT / "crates/ops/src/coverage.rs").read_text()
    block = src[src.index("pub const SHORTCUTS"):]
    block = block[: block.index("\n];")]
    return {m.group(1).rstrip("*") for m in re.finditer(r'^\s*\("sketch:([^"]+)"', block, re.M)}


def slug(*parts):
    return re.sub(r"[^a-z0-9]+", "-", " ".join(parts).lower().replace("‹n›", "n").replace("‹k›", "k")).strip("-")[:90]


def harvest():
    sk_tools = sketch_tools()
    menus = defaultdict(set)      # (area, group, row) -> takes
    tbmenus = defaultdict(set)    # (area, opener, row) -> takes
    fields = defaultdict(set)     # (area, T, kind, label) -> takes
    values = defaultdict(set)     # (T, label) -> what an enum field showed
    tabs = defaultdict(set)       # (area, T, tab) -> takes
    opts = defaultdict(set)       # (area, T, option) -> takes
    entries = defaultdict(set)    # T -> entry step patterns (json)
    defaults = defaultdict(Counter)  # T -> what its first state shows (tab:…, enum:…, active:…)
    firsts = Counter()
    ntakes = 0
    for f in sorted((SC / "live").glob("*.json")):
        n = f.stem
        if n.startswith(OTHER):
            continue
        try:
            take = json.loads(f.read_text())
            start = json.loads((SC / f"{n}.json").read_text()).get("start", "")
        except (ValueError, OSError):
            continue
        if any(k in start for k in ("drawing", "asm", "two-blocks", "docs")):
            continue
        ntakes += 1
        group = None
        prev_t = None
        in_sketch = False
        for s in take.get("steps", []):
            S = s.get("state") or {}
            d = s.get("do") or {}
            if S.get("assembly") or S.get("drawing"):
                prev_t = None
                continue
            D = S.get("dialog") or {}
            in_sketch = D.get("kind") == "sketch" or in_sketch and bool(D.get("title"))
            area = "sketch" if in_sketch else "ps"
            L = S.get("list") or {}
            on = d.get("on") if isinstance(d.get("on"), dict) else {}
            if d.get("do") == "rclick":
                k = "/".join(sorted(x for x in on if x not in ("ms", "instance", "index", "set", "chip")))
                group = None if k in NOT_PS else (area, GROUPS.get(k, k))
            elif d.get("do") not in ("wait", "hover", "shot", "js", "move"):
                group = None if L.get("kind") != "context-menu" else group
            if L.get("kind") == "context-menu" and group:
                rows = L.get("rows") or []
                if not any(r in ("Instance properties…", "Hide other instances", "Open in new browser tab") for r in rows):
                    for r in rows:
                        if r.strip():
                            menus[group + (norm_row(r),)].add(n)
            if L.get("kind") in ("menu", "camera-menu", "camera-submenu") and (on.get("tool") or on.get("caret") or L["kind"] != "menu"):
                opener = "view" if L["kind"] != "menu" else (on.get("tool") or on.get("caret"))
                for r in L.get("rows") or []:
                    if r.strip():
                        tbmenus[(area, opener, norm_row(r))].add(n)
            T = dialog_type(D["title"]) if D.get("title") else None
            if not T:
                prev_t = None
                continue
            tarea = "sketch" if D.get("kind") == "sketch" or in_sketch and T in sk_tools else "ps"
            if T != prev_t:
                firsts[T] += 1
                menu = on.get("menu") or ""
                opens = on.get("tool") or T.lower() in menu.lower() or menu.endswith("…") and not menu.startswith(("Edit", "Rename"))
                if opens:
                    entries[T].add(json.dumps({"on": {x: on[x] for x in ("tool", "menu") if x in on}}, ensure_ascii=False))
                elif on.get("button") and on["button"] not in ("ok", "cancel", "x", "?", "modal-ok", "modal-cancel"):
                    entries[T].add(json.dumps({"on": {"button": on["button"]}}, ensure_ascii=False))
                elif d.get("do") == "dblclick" and on.get("feature"):
                    entries[T].add(json.dumps({"do": "dblclick", "on": {"feature": on["feature"]}}, ensure_ascii=False))
                elif d.get("do") == "key" and d.get("key") and T != "Sketch":
                    entries[T].add(json.dumps({"do": "key", "key": d["key"]}))
                for t in D.get("tabs") or []:
                    if t.get("selected"):
                        defaults[T]["tab:" + t["label"]] += 1
                for fl in D.get("fields") or []:
                    if fl.get("kind") == "enum" and fl.get("text"):
                        defaults[T]["enum:" + fl["text"]] += 1
                    if fl.get("kind") == "query" and fl.get("active"):
                        defaults[T]["active:" + (fl.get("label") or "")] += 1
            prev_t = T
            for fl in D.get("fields") or []:
                lab = (fl.get("label") or "").strip()
                if lab and not lab.startswith("icon:") and len(lab) < 60:
                    fields[(tarea, T, fl.get("kind") or "", lab)].add(n)
                    if fl.get("kind") in ("enum", "select") and fl.get("text"):
                        values[(T, lab)].add(fl["text"])
            for t in D.get("tabs") or []:
                if t.get("label"):
                    tabs[(tarea, T, t["label"])].add(n)
            rows = [r.strip() for r in L.get("rows") or [] if r.strip()] if L.get("kind") == "dropdown" else []
            # A size table (Hole, External thread: hundreds of standard sizes) is one item: a pick from it.
            for r in rows if len(rows) <= LONG_LIST else [f"a size from its {rows[0]} … {rows[-1]} list"]:
                opts[(tarea, T, r)].add(n)
    return ntakes, menus, tbmenus, fields, values, tabs, opts, entries, defaults, firsts


def build():
    ntakes, menus, tbmenus, fields, values, tabs, opts, entries, defaults, firsts = harvest()

    def freq(takes):
        return 1 if len(takes) >= 20 else 2 if len(takes) >= 4 else 3

    def src(takes):
        return "live takes: " + ", ".join(sorted(takes)[:3]) + (f" (+{len(takes) - 3})" if len(takes) > 3 else "")

    def entry(T):
        pats = [{"on": {"tool": T}}, {"on": {"menu": "re:" + re.escape(T) + "…?"}},
                {"do": "dblclick", "on": {"feature": "re:" + re.escape(T) + r" \d+"}}]
        pats += [json.loads(e) for e in sorted(entries.get(T, ()))]
        uniq = []
        for p in pats:
            if p not in uniq:
                uniq.append(p)
        return [{"_any": uniq}]

    def is_default(T, key):
        return defaults[T][key] * 2 >= max(firsts[T], 1)

    def after(T, pat):
        # A dialog's control after its opening, with no other tool started in between (a sketch's own tools aside).
        return pat if T == "Sketch" else dict(pat, _no=NO_TOOL)

    out = {"ps": [], "sketch": []}
    for (area, group, row), takes in menus.items():
        keys = [k for k, g in GROUPS.items() if g == group and "/" not in k] if group in GROUPS.values() else [group.split("/")[0]]
        out[area].append({"category": "context menu", "name": row, "where": f"right-click {group}",
                          "via": [[{"_any": [{"do": "rclick", "on": {k: "*"}} for k in keys]}, {"_next": True, "on": {"menu": row_pat(row)}}]], "takes": takes})
    for (area, opener, row), takes in tbmenus.items():
        out[area].append({"category": "toolbar / view menu", "name": row, "where": f"{opener} ▾" if opener != "view" else "view cube / camera menu",
                          "via": [[{"on": {"menu": row_pat(row)}}]], "takes": takes})
    for (area, T, kind, lab), takes in fields.items():
        if T in READOUTS and kind == "number":
            out[area].append({"category": "dialog field", "name": f"{T} › {lab}", "where": f"{T} dialog (readout)", "via": [[e] for e in entry(T)], "takes": takes})
            continue
        if kind in ("boolean", "checkbox"):
            pats = [{"on": {"checkbox": lab}}]
        elif kind in ("enum", "select"):
            # A dropdown is named by its label or by the value it shows ({"dropdown": "Blind", "pick": "Up to next"});
            # some show as tabs (Hole type: Counterbore).
            vals = sorted(values.get((T, lab), ()))
            pats = [{"_any": [{"on": {"dropdown": lab}}, {"on": {"field": lab}}] + [{"on": {k: v}} for v in vals for k in ("dropdown", "tab", "pick")]}]
        else:
            pats = [{"on": {"field": lab}}]
        via = [[e, after(T, p)] for e in entry(T) for p in pats]
        if kind == "query" and is_default(T, "active:" + lab):
            via += [[e, after(T, {"_any": [{"on": {g: "*"}} for g in GEOM]})] for e in entry(T)]
        out[area].append({"category": "dialog field", "name": f"{T} › {lab}", "where": f"{T} dialog ({kind})", "via": via, "takes": takes})
    for (area, T, tab), takes in tabs.items():
        via = [[e] for e in entry(T)] if is_default(T, "tab:" + tab) else [[e, after(T, {"on": {"tab": tab}})] for e in entry(T)]
        out[area].append({"category": "dialog tab", "name": f"{T} › {tab}", "where": f"{T} dialog", "via": via, "takes": takes})
    for (area, T, opt), takes in opts.items():
        if is_default(T, "enum:" + opt):
            via = [[e] for e in entry(T)]
        elif opt.startswith("a size from its "):
            via = [[e, after(T, {"_any": [{"on": {"pick": "*"}}, {"on": {"list_row": "*"}}]})] for e in entry(T)]
        else:
            via = [[e, after(T, {"_any": [{"on": {k: opt}} for k in ("pick", "list_row", "menu")]})] for e in entry(T)]
        out[area].append({"category": "dropdown option", "name": f"{T} › {opt}", "where": f"{T} dialog", "via": via, "takes": takes})
    files = {}
    for area, fname, about in (("ps", "part-studio", "Part Studio"), ("sketch", "sketch", "Sketch")):
        items, seen = [], set()
        for it in sorted(out[area], key=lambda i: (i["category"], i["where"], i["name"])):
            iid = slug(area, it["category"], it["where"], it["name"])
            while iid in seen:
                iid += "-2"
            seen.add(iid)
            takes = it.pop("takes")
            items.append({"id": iid, "category": it["category"], "name": it["name"], "where": it["where"], "freq": freq(takes),
                          "cloud": it["name"] in ("Add comment", "Create task…"), "source": src(takes), "via": it["via"]})
        files[fname] = {
            "area": fname,
            "generated": subprocess.run(["date", "-u"], capture_output=True, text=True).stdout.strip(),
            "items": items,
            "gaps": ["Rows, fields and options live has but no take has shown yet (menus never opened in a recording): "
                     "filled by live crawl batches, then re-harvested."],
            "about": f"{about}: every context-menu row, toolbar / view menu row, dialog field, tab and dropdown option live "
                     f"showed in {ntakes} Part Studio and sketch recordings (tests/ui-parity/live), by "
                     "tools/ui-parity/universe_harvest.py. The toolbar, sketch tools and shortcuts are coverage.py's.",
        }
    return files


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true", help="write tools/ui-parity/universe/{part-studio,sketch}.json")
    args = ap.parse_args()
    files = build()
    for name, u in files.items():
        cats = Counter(i["category"] for i in u["items"])
        print(name, len(u["items"]), dict(cats))
        if args.write:
            # One item per line (the file is large; diffs stay readable).
            head = json.dumps({k: v for k, v in u.items() if k != "items"}, indent=1, ensure_ascii=False)[:-2]
            rows = ",\n".join("  " + json.dumps(i, ensure_ascii=False) for i in u["items"])
            (Path(__file__).parent / "universe" / f"{name}.json").write_text(f'{head},\n "items": [\n{rows}\n ]\n}}\n')


if __name__ == "__main__":
    raise SystemExit(main())
