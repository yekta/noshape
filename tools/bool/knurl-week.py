#!/usr/bin/env python3
"""The weekly knurl run's work on the host and its verdict (tools/bool/knurl-week.sh drives it).

The knurls' cuts (the corpus "kall", 15 by name in knurl-volumes.txt) are too heavy for OCCT (35-50 GB a cut), so noshape's
own Boolean runs alone, in the last release and in main, and three things are judged, none of which asks OCCT:
  - V(A - B) + V(A * B) = V(A), and tool by tool V(b - A) + V(b * A) = V(b); every body valid, closed, not inside out;
  - the cut's volume is the proven one of knurl-volumes.txt;
  - main gives the release's volume and counts.
A case without an answer is red, like a case missing from either list; a known fault (a "known" line, with its ticket) is
named and doesn't count, and is red again once it changes or heals.

  knurl-week.py run --bin PROGRAM --corpus DIR --out DIR [--budget SECONDS] [--case-time SECONDS] [--memory-gb N]
      each case not yet in DIR, one process a case; exit 75 when the budget ended first (run again)
  knurl-week.py clear --root DIR [--bin-but NAME ...] [FOLDER ...]
      the run's own folders under DIR (src, target, runs/<name>), and the programs in DIR/bin but those named
  knurl-week.py judge --volumes FILE --release DIR --main DIR
"""
import argparse, os, re, resource, shutil, subprocess, sys, time

TEST = ["knurl_sums::knurl_sums_probe", "--exact", "--ignored", "--nocapture"]
LINE = re.compile(r"SUMS (\S+) A (\S+) cut (\S+) common (\S+) off (\S+) counts (\S+ \S+ \S+) tools (\d+)/(\d+) "
                  r"worst (\S+) inside (\S+) ms (\d+) all (\d+) path (\S+) faults (.*)")
REL = 1e-6  # of A's volume, as the corpora's


def volumes(path):
    """{case: (mm3, source)}, {case: (version or "both", ticket, fault)}"""
    want, known = {}, {}
    for n, line in enumerate(open(path), 1):
        f = line.split("#")[0].split()
        if not f:
            continue
        if f[0] == "known" and len(f) >= 4:
            known[f[1]] = (f[2], " ".join(f[3:]))
        elif f[0] != "known" and len(f) >= 3:
            if f[0] in want:
                sys.exit(f"{path}:{n}: {f[0]} twice")
            want[f[0]] = (None if f[1] == "-" else float(f[1]), " ".join(f[2:]))
        else:
            sys.exit(f"{path}:{n}: not a case")
    return want, known


def run(a):
    os.makedirs(a.out, exist_ok=True)
    cases = sorted(f[:-4] for f in os.listdir(a.corpus) if f.endswith(".txt"))
    if not cases:
        sys.exit(f"no cases in {a.corpus}")
    begun = time.monotonic()
    limit = a.memory_gb << 30
    for case in cases:
        at = os.path.join(a.out, case + ".out")
        if os.path.exists(at):
            continue
        if time.monotonic() - begun > a.budget:
            print(f"budget spent before {case}", flush=True)
            sys.exit(75)
        env = dict(os.environ, SUMS_CASE=os.path.join(a.corpus, case), NOSHAPE_BOOL_FALLBACK="0")
        t = time.monotonic()
        with open(at + ".part", "w") as log:
            try:
                rc = subprocess.run([a.bin, *TEST], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=a.case_time,
                                    preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_DATA, (limit, limit))).returncode
            except subprocess.TimeoutExpired:
                rc = "time"
            log.write(f"\nEXIT {rc}\n")
        # (Ended from outside, by the memory guard or a stop: no result, so the case runs again.)
        if rc in (-15, -9):
            print(f"{case} ended from outside ({rc})", flush=True)
            sys.exit(75)
        os.rename(at + ".part", at)
        print(f"{case} exit {rc} {time.monotonic() - t:.0f} s", flush=True)


def clear(a):
    if os.path.basename(os.path.realpath(a.root)) != "bool-knurl":
        sys.exit(f"{a.root} isn't the weekly run's folder")
    for name in a.folders:
        if not re.fullmatch(r"src|target|runs/[0-9a-f]+-[0-9a-f]+", name):
            sys.exit(f"{name}: not a folder of the weekly run")
        shutil.rmtree(os.path.join(a.root, name), ignore_errors=True)
    for name in os.listdir(os.path.join(a.root, "bin")) if a.bin_but else []:
        if name not in a.bin_but:
            os.remove(os.path.join(a.root, "bin", name))


def answer(folder, case):
    """(what the case gave, None) or (None, why it gave nothing)"""
    try:
        text = open(os.path.join(folder, case + ".out"), errors="replace").read()
    except OSError:
        return None, "not run"
    m = LINE.search(text)
    if m:
        return m.groups(), None
    rc = re.findall(r"^EXIT (\S+)", text, re.M)
    return None, {"time": "no answer in its time"}.get(rc[-1] if rc else "", f"no answer (exit {rc[-1] if rc else '?'})")


def faults(got, want):
    _, a, cut, common, off, counts, measured, tools, worst, inside, ms, every, path, said = got
    a, out = float(a), []
    if said != "none":
        out.append(said)
    if off == "-" or abs(float(off)) > REL * a:
        out.append(f"A-B and A*B miss A by {off} mm3")
    if measured != tools:
        out.append(f"{measured} of {tools} tools measured")
    if abs(float(worst)) > REL * a:
        out.append(f"a tool's two parts miss it by {worst} mm3")
    if want is not None and cut != "-" and abs(float(cut) - want) > REL * a:
        out.append(f"volume {cut}, proven {want}")
    return out


def judge(a):
    want, known = volumes(a.volumes)
    red, notes, good = [], [], 0
    if not want:
        red.append("no cases in the list")
    for side, folder in (("release", a.release), ("main", a.main)):
        there = {f[:-4] for f in os.listdir(folder) if f.endswith(".out")} if os.path.isdir(folder) else set()
        red += [f"{c}: {side}: not in the list of cases" for c in sorted(there - set(want))]
    for case, (volume, _) in sorted(want.items()):
        new, why = answer(a.main, case)
        old, old_why = answer(a.release, case)
        mine = [why] if why else faults(new, volume)
        if volume is None:
            mine.append("no proven volume")
        if case in known:
            ticket, fault = known[case]
            if any(fault in m for m in mine) and all(fault in m or "no proven volume" == m for m in mine):
                notes.append(f"{case}: known ({ticket}): {'; '.join(mine)}")
            elif mine:
                red.append(f"{case}: main: {'; '.join(mine)} (known for another fault: {ticket})")
            else:
                red.append(f"{case}: the known fault is gone ({ticket}): take its line out of the list")
            continue
        red += [f"{case}: main: {m}" for m in mine]
        good += not mine
        if old_why:
            red.append(f"{case}: release: {old_why}")
            continue
        if mine or why:
            continue
        # (The release's own faults are news only where main has none: main cured it.)
        was = faults(old, volume)
        if was:
            notes.append(f"{case}: cured since the release ({'; '.join(was)})")
        elif abs(float(new[2]) - float(old[2])) > REL * float(new[1]) or new[5] != old[5]:
            red.append(f"{case}: changed since the release: volume {old[2]} -> {new[2]}, faces/edges/vertices {old[5]} -> {new[5]}")
        elif int(new[10]) > 1.2 * int(old[10]) and int(new[10]) > int(old[10]) + 5000:
            notes.append(f"{case}: slower, {int(old[10]) / 1000:.1f} -> {int(new[10]) / 1000:.1f} s (one run each)")
    for line in notes:
        print("note", line)
    for line in red:
        print("RED", line)
    print(f"measured: {good} of {len(want)} right, {len(known)} known")
    print("VERDICT", "RED" if red else "GREEN")
    sys.exit(1 if red else 0)


p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
s = p.add_subparsers(dest="what", required=True)
r = s.add_parser("run")
for name in ("--bin", "--corpus", "--out"):
    r.add_argument(name, required=True)
r.add_argument("--budget", type=int, default=2400)
r.add_argument("--case-time", type=int, default=1800)
r.add_argument("--memory-gb", type=int, default=8)
c = s.add_parser("clear")
c.add_argument("--root", required=True)
c.add_argument("--bin-but", nargs="+")
c.add_argument("folders", nargs="*")
j = s.add_parser("judge")
for name in ("--volumes", "--release", "--main"):
    j.add_argument(name, required=True)
args = p.parse_args()
{"run": run, "clear": clear, "judge": judge}[args.what](args)
