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

## STATE 2026-12-18 05:15 UTC

Landed since last: b2ec2a78 (d9257b89): a line of another shown sketch the pointer crossed while drawing wakes like a
model edge (EDGE_WAKE_REST, looked up in sketch_lines too) and a Line drawn along it takes PARALLEL
(SketchEditor::woken_sketch_line_parallel, scene sketch_mode.rs; PARALLEL_REACH_PX/DEG now pub in sketch inference);
model edges still never PARALLEL; hidden sketches never in sketch_lines. Test q_toggles_a_selected_line_and_the_mode_as_live:
ours already matched live2 hm1218-qprobe (q on a selected line toggles it + the mode; Esc out of Line ends the mode).
Worktrees removed: psui-av/bc/bd/q/r12/qcm/dsq (patch of r12's superseded diff: psui-scratch/psui-r12-1214.patch).

Replays: use /root/psui-scratch/zrep6.sh (same args as zrep5) - it touches every crates/*.rs changed since the tree's
last verified build (/root/psui-scratch/<tree>.built), checks the remote copies' md5 and that each crate's rlib is newer,
and prints "BUILT <sha>"; no replay on a stale binary (rr14's escsel diff was a stale binary, lead 03:10). Run it as a
systemd unit (systemd-run --unit=psui-rrNN ...) so a local time limit can't kill the slot wait (rr15 died that way).

FIRST after compaction:
0. P0 DIM-PLACE-PICKS-CURVE (qa, TICKETS 7889b2cd15): since 976f87fe92 hm1217-flow fails 0/2 at s123: the Dimension
   placement click at (30,26) adds a second curve to the selection instead of placing the dimension (the square pick
   in in_sketch_reach reaches a curve at the placement click: the placement must not pick). Fix + test, land first.
1. psui-shv (commit 92a4749039, NOT landed): in Fillet a corner the preview rounded off preselects the upright of the
   model before the feature (edge_for_refused_corner looks in ui.preview_before first) + feel test
   a_selected_edge_keeps_its_selection_while_its_neighbours_preselect (live2 hm1217-selhov-ps, strict: no-tool edge
   midpoint = Implicit Midpoint on the edge - live draws a ~10 px ringed disc there, checked by pixels s58 vs s92; in
   Fillet the plain edge). Full part-studio-ui lib was running (log /root/psui-scratch/shv-t6.log); if green: fetch,
   rebase, land.sh.
2. sktface-sk HELD (lead): live2 hm1217-sktface-sk lights 0 px on top/front/right faces with Line/CornerRect/Circle
   (pixel-checked), but hover-gaps-1211 (our rule 3ed4e47983, sketch.rs ~1843 own_face) lit the sketched-on top face
   with Line. REQUESTS 12-18 05:01 asks live2 to split jump/walk x line drawn/not. Test saved:
   /root/psui-scratch/sktface-test.rs (append to feel_tests.rs; uses block_isometric). Act only on live2's answer.
3. rr17 (unit psui-rr17, BUILT f304837e10 = main + the parallel fix; out /root/psui-scratch/rr17.out, RR17-END marks
   the end; results vibex9 ~/tmp/psui/rr17-{0,1,2}): selhov-ps t1/t2, sktface-sk t1/t2, escdist t1/t2 (qa already
   630/630, skip), hovreach t1, ext6 t1/t2 (check live TANGENT r 3.6995), parx t1/t2, parx-hid1 t1, parxr t1/t2.
   Score with alldiff2.py; fix differences with tests. Waiting on vibex9's slot (qa emptyq3).
4. emptyq3: qa files psui rows in TICKETS when done; take the oldest psui rows.
5. hm1218-qprobe replay when it reaches main (unit test already covers it).
6. live tdel-dt-n1 menus b/c/d not compared yet (outline: analysis + Align view with vertical axis; d: Copy/Transform).
7. live2 nout takes (main 3349fbeab1): replay (n with a side face -> dir (-1,0,0), target face centre slid along the
   view axis, zoom kept; 2nd n -> back; Front plane -> target 0; nothing selected -> nothing).
8. rr12 rev591-spline-* s77 (low).

Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Next after these: cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material retakes, r3a/r3b, flange
s126.
