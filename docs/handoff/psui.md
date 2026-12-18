# psui (Part Studio UI): current state
Updated 2026-12-18 02:48 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 02:48 UTC

Landed since last: c5d9b025a8 (text menu: analysis before Section view), 976f87fe92 (Dimension tool picks through a
screen SQUARE, half side 5.76 px round the pointer's pixel centre +(0.5,-0.25) px = live fit (0.5,0.75) from the
clicked pixel, 159/160 dimslope2 probes; a Dimension pick dropped by Esc stays unlit until the pick under the pointer
changes: UiState.sketch_hover_spent, live2 hovreach c/e + hm1218-escdist). Fit script /root/psui-scratch/dimsq/fit.py.
qa rescores hm1217-flow, dimslope2 x5, hovreach, escdist on the first green with 976f87fe92 (auto, reports to psui).
rr14: escsel sk--t2 s34 missed click does NOT repeat on main (both takes pass). s56 (selected line 1 carried only in y
when line 2's end is dropped onto it; live +1.07,-15.11) sent to skasm by the lead. hm1217-flow 598/598 (qa).
Worktree psui-dsq: landed, remove it (+ vibex9/vibe2/ymini copies) after checking main.

FIRST after compaction:
1. rr15 running (background, /root/psui-scratch/rr15.out, results vibex9 ~/tmp/psui/rr15-{0,1,2}; tree psui-rr =
   main cb44693382 + the Dimension commit): hm1217-selhov-ps--t1/t2, hm1217-sktface-sk--t1/t2, hm1218-escdist-t1/t2,
   hm1217-hovreach-t1. Score each with alldiff2.py; fix differences with tests. live2's cells: selhov-ps = a selected
   edge stays selected while hovering its faces/vertex/other edge/face (each preselects; hovering the selected edge
   itself preselects it, pre=sel); in Fillet with the edge in its field the end vertex preselects a neighbour, not
   the vertex. sktface-sk = in a sketch faces preselect with no tool; with Line/Rectangle/Circle (and mid-line) no
   face preselects; a face preselected before pressing l stays lit until the first pointermove (a 0 px repeat clears).
2. Next replay batch (rr16, after rr15; never two zrep5 runs from psui-rr at once): hm1218-ext6--t1/t2,
   hm1218-parx--t1/t2, hm1218-parx-hid1--t1, hm1218-parxr (when on main), hm1218-qprobe (when on main).
3. PARALLEL-AFTER-HOVER (live2, rule confirmed by parxr): another shown sketch's line becomes an inference reference
   (PARALLEL) only after the pointer has hovered it; a hidden sketch's lines never (parx-hid1: no constraint, end at
   the pointer). parx: hovered JFF -> PARALLEL, end (-29.91,85.40); parxr: routed round it -> none, end (-29.74,85.23)
   at 45 deg. Ours: other sketches' lines are SketchEditor.sketch_lines (filled by other_sketch_lines in
   part-studio-ui sketch.rs ~8842; used for a circle's TANGENT ~2773); model edges wake through woken_edge (which gives
   perpendicular / end alignments, never parallel, live2 wake-parallel). Implement: a hovered other-sketch line wakes
   and offers PARALLEL; test hovered / hidden / routed-around. ext6: live TANGENT r 3.6995 (check ours' radius).
4. Q CONSTRUCTION (lead, live2 hm1218-qprobe): live q toggles the selection's construction AND the mode; nothing
   selected toggles only the mode, and lines drawn after stay construction until q again. Ours:
   SketchEditor::toggle_construction (scene sketch_mode.rs ~8887); our test construction_mode_as_live says Escape out
   of Line ends the mode (live 1853 addendum) - check against qprobe; fix with a test if different (solver side ->
   pull skasm in).
5. emptyq3: qa files psui rows by owner (sketch first); take the oldest psui items.
6. live tdel-dt-n1 menus b/c/d not compared yet (outline: analysis + Align view with vertical axis; d: Copy/Transform).
7. live2 nout takes (main 3349fbeab1): replay (n with a side face -> dir (-1,0,0), target face centre slid along the
   view axis, zoom kept; 2nd n -> back; Front plane -> target 0; nothing selected -> nothing).
8. rr12 rev591-spline-* s77 (low).

Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Next after these: cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material retakes, r3a/r3b, flange
s126.
