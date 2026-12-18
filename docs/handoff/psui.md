# psui (Part Studio UI): current state
Updated 2026-12-16 06:03 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
- App builds and replays on vibex9 (lead 11-29 13:00; vibe2 is the land queue's alone): `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
  bash -c "$(cat script)"` until the rb-hosts change (psui* → vibex9) lands; replays through ~/bin/slot there, ≤3 apps, ≤90 min per
  ticket. The script exports OCCT_ROOT=/opt/occt CARGO_PROFILE_DEV_DEBUG=line-tables-only TMPDIR=$HOME/tmp/psui;
  `git diff --name-only origin/main | xargs -r touch -c` first. Scripts in /root/psui-scratch/run*.sh (b18/b19 scripts still name
  vibe2 paths: point them at vibex9). The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
- Land only with `tools/tiers/land.sh` (`--status` for results). Start an rb.sh run, wait until it builds (its sync
  done), then land.sh: land.sh's rebase during an rb.sh sync breaks that build.
- Live: Chrome on :107, CDP 127.0.0.1:9333, helpers /root/live-pw; captures are asked of live2 in
  onshape-research/live/REQUESTS.md (dated `date -u`). Recorded behaviour: onshape-research/live/behaviours.md.
- Private documents: work on a mode-700 copy in ~/tmp, delete it after.
- GPUI tests: platform keys as "secondary-…"; marks (`ui_script::mark`) only record while a scenario runs, so tests
  find controls by `debug_selector`.
- psui owns docs/parity/interaction-feel.md (the feel matrices; all matched as of 11-15): keep it current.
- A new menu label needs its line in crates/ops/src/coverage.rs (`cargo test -p noshape-ops --test all coverage::`).

## Tools (/root/psui-scratch)

- `uip-some.sh <out> <names…>`: release build on the rb host, then the named ui-parity scenarios on one Xvfb (:392).
  Run: `NOSHAPE_RB_HOST=vibex7 tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/ngyekta/… paths). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## STATE 2026-12-18 00:00 UTC

FIRST after compaction:
1. b6e90de77e (worktree psui-tm; full UI 1290 green): "psui: a sketch text's menu has Curve/surface analysis…
   before Section view… (live2 hm1217-tdel-dt-n1 s40)". land.sh precheck was running at 00:00
   (/root/psui-scratch/tm-land.log). Check main by subject; then remove psui-tm (+ host copies). Failed -> fix forward.
   Live menus b/c/d of that take (an outline: analysis + Align view with vertical axis; d: Copy/Transform) are not
   compared with ours yet.
2. rr14 (vibex9, replay tree psui-rr = origin/main 813de53e83, a30dc2ef escsel on main; never push psui-rr):
   hm1217-escsel-sk--t1/t2. Results ~/tmp/psui/rr14-{0,1} on vibex9; score with
   `python3 /root/psui-scratch/alldiff2.py /root/projects/noshape-wt/psui-rr <seed> <ours.json>`.
   rr13 (older build): Escape keeps the selection as live in all 4 takes; ps t1/t2 154/154. sk s56 = carry drag
   (fixed by skasm 7c9ed53491). sk--t2 s34: a plain click at (9,10) on the level line (px 1133,463) didn't select
   in ours (t1's same click did). LEAD: if it repeats on main it is a REAL bug (the user's complaint): find it, fix
   it with a test. Both pass -> note it, move on. Report the count to the lead.
3. DIMENSION SLOPE (live2 dimslope2, queued ef7b0b18, t1 = t2): Dimension click reach above/below the line:
   0 deg 6/5, 5 deg 7/5, 15 deg 7-8/6, 30-45 deg 8/6-7. Lead: check whether one screen-aligned SQUARE pick window
   (half-size ~6 px, pointer spot moved half a pixel down as in dc497d348d) explains all five; if so, make the
   Dimension pick a square instead of a distance (with a test per slope). Hover reach = pick reach (live2
   hm1217-hovreach, queued e6ed6281): the 6/5 rule holds for hover too; dimslope2's "2 px" hover was an artefact.
   This replaces the OPEN NOTE about slanted lines.
4. New cell (live2): after a pick + Escape, the hover stays off until the pointer leaves: a 1 px step doesn't
   relight it, re-arriving from far does. Check ours (test), fix if different.
5. Then the oldest psui items in qa's emptyq3 results.
   rim592 is with live2 (REQUESTS "psui 2026-12-17 21:10 UTC": ext6 retake; s153 cross-sketch PARALLEL probe).
6. live2 nout takes (on main 3349fbeab1): replay (n with a side face -> dir (-1,0,0), target face centre slid along
   the view axis, zoom kept; 2nd n -> back; Front plane -> target 0; nothing selected -> nothing).
7. rr12 rev591-spline-* s77 (low).
qa: its harness clicked nominal points (1 px off live's 'at'); told to use atExact. Not an app bug.

Landed today: c997751f43, 96db3131b3, 369589c0ca, 7f3f0f9630 (Windows CI tests), dc497d348d (Dimension reach),
dc6bbc7ad6 (Pierce on Intersection, Vertical on a line).
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Next after these: cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material retakes, r3a/r3b, flange
s126.
