# psui (Part Studio UI): current state
Updated 2026-12-18 13:3x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 13:3x UTC
Landed today: DIM-PLACE a4011b6f, psui-fl aadb2f4d, psui-svs 309d6b4d (START-VIEW-SCALE (a)), psui-anim f540e58941 (its test on a
test clock), psui-thin 3e386d81c4 (edge over its face to the 11x11 pick square + 0.6 device px; interaction-feel row =),
psui-linelit cb88c3cd1a (a drawing tool lights no model face, lines drawn or not; live2 hm1218-linelit). All worktrees removed.
Rescored on green 40a38bc83 and closed in TICKETS (498929d841): VARIABLE-DIALOG-OK, VARIABLE-TABLE-CELLS, DRAG-FOCUS-224-232,
NORMAL-TO-RECENTRE (camera after n = live, pi176-int). New P2 VT469-FILTER-ESCAPE-LIT (vt469-delete-used-13 s20: after the row
menu's Filter feature list, Escape drops ours' lit rows, live keeps them; ours lit them via config_panel.rs var_hover on_hover).

In flight:
- Replay unit psui-rr42 (tree psui-rr at green 459a4bb6d, out g45hc): hovcomb-sk t1-3, -ps t1-3, hm1217-dimslope2-s05 t1/t2.
  Results: grep -E ": (match|step)|^score" /root/psui-scratch/g45hc.log; ours on vibex9 tmp/psui/g45hc-{0,1,2}/.
  Score them, fix diffs, update interaction-feel.md. dimslope2-s05 = qa P1 DIM-PICK-SLOPE5 (d84d25ea4f: after d, a click at px
  (763,333) near the 5 deg line selects it in live (s135 count 1), nothing in ours).
- SKETCH-PARALLEL-OTHER-SKETCH-WAKE (P2, owner psui): parx t1 s161 matches 180/180 on my vibex9 replay, fails on qa's vibe2 (2 apps,
  loaded). Cause: the wake needs model_snap (sketch.rs ~970) to see Sketch 1's line via self.hover (async GPU) on two moves >= 60 ms
  apart (sketch_mode.rs EDGE_WAKE_REST, edge_acquiring ~3163/3456); the runner walks in 20 ms moves. qa rerun queued
  (qa-uis-zzzparx2). If it fails again: make the wake independent of hover latency (geometric proximity to ed.sketch_lines) but
  not through the part (occlusion).

Next (lead 13:3x, first after compaction): FACE-MENU-LAST-FEATURE remainder (qa 65991c845c): hm1218-edit t1+t2 now stop at s243:
a moved vertex's right-click menu says "Edit Extrude 1..." in live, "Edit Move face 1..." in ours. Find live's rule (the feature
that created the vertex vs the last one to touch it), match it, with a test.
Then: hovcomb diffs, DIM-PICK-SLOPE5, VT469-FILTER-ESCAPE-LIT, START-VIEW-SCALE (b) P3 (live2: a real new document opens at
243.974 mm like an inserted tab; doc-new/dxf-fix-file/imp377 takes start from a template that fits at 247.877, so replays of those
should start from the take's camera: harness).
- Later: emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay, tdel-dt-n1 menus, nout replay, rr12 rev591 s77,
  shown-sketch line through-face look.
