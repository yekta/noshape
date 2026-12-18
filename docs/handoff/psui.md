# psui (Part Studio UI): current state
Updated 2026-12-18 15:0x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 15:0x UTC
Landed earlier today: DIM-PLACE a4011b6f, psui-fl, psui-svs 309d6b4d, psui-anim f540e58941, psui-thin 3e386d81c4, psui-linelit
cb88c3cd1a; TICKETS 498929d841 closed VARIABLE-DIALOG-OK, VARIABLE-TABLE-CELLS, DRAG-FOCUS-224-232, NORMAL-TO-RECENTRE.

Queued to land (land.sh in clippy precheck at 14:35; check landing by subject in origin/main's log, then remove the worktrees
by exact name + their vibex9/vibe2/ymini copies):
- psui-vmenu (2 commits): "psui: a moved corner's menu names the feature that made it (Move face keeps its faces)":
  superseded by a third commit (re-landed 15:0x, log land-vmenu2.log): "psui: an edge's or vertex's menu names the earliest of its
  faces' features, a fillet's or chamfer's on one": menus.rs fn made_by. Evidence: hm1218-edit s243 (moved corner: Extrude 1),
  qa 04e91d2304 hm1218-thinreach-rb s277/s284 (the y=1 rebate edge's midpoint, hover JHV, between Extrude 1's top and Extrude 2's
  wall: Extrude 1), chamfer rim s157 (Chamfer 1), fillet tangent edge (Fillet 1). Tests a_moved_corner_names_the_feature_that_made_it,
  a_cut_edge_in_an_older_face_names_the_older_feature. Faces keep n.creator() (a moved face says Move face 1): live2's
  hm1218-mface-menu t1/t2 (queued ~15:05) right-click the moved face, edge (65,15,15), top face: check them, adjust faces if needed. And "psui: a line the hover lights after the
  pointer's last move wakes once rested on": sketch_mode edge_wake_due / wake_rested_edge + ui.edge_wake_task timer in
  snap_to_hover; scene test a_line_lit_after_the_last_move_wakes_at_rest. Log /root/psui-scratch/land-vmenu.log.
- psui-walk: "psui: ui-parity walks a click's approach at live's pace (each move's recorded time, else 34 ms a move)": ui_script.rs
  LIVE_MOVE_MS 34 / live_move_gaps (NOSHAPE_UI_LIVE_MOVE_MS), run.py live_move_times (a step's `mt`). Lead 14:4x approved (live's
  recorder: median 33.7 ms a move over 2027 moves; our 20 ms walk crossed hm1218-parx's Sketch 1 line, near 90 deg, too fast for a
  loaded host's hover: SKETCH-PARALLEL-OTHER-SKETCH-WAKE). live2's recorder logs `mt` since 2026-12-18.4 (every take from 15:00 on).
  Log /root/psui-scratch/land-walk.log. After it lands: ask qa to rerun parx (t1/t2) on the green with it.

Both re-queued at 15:0x (vmenu with the 3rd commit, walk), LAND-EXIT 0. Coordinate with skasm before touching sketch.rs ~2365
(Dimension tool's corner/Origin picks: skasm fixes rp97 s325/s339 there, lead 14:4x).

In flight:
- Replay unit psui-rr42 (tree psui-rr at green 459a4bb6d, out g45hc), waiting in vibex9's slot queue at 14:35 behind qa's
  emptyq4: hovcomb-sk t1-3, -ps t1-3, hm1217-dimslope2-s05 t1/t2. Watcher task bs5n9voj5 (dies with the session; re-arm:
  until grep -q ZREP-END /root/psui-scratch/g45hc.out; do sleep 30; done; grep -E ": (match|step)|^score" /root/psui-scratch/g45hc.log).
  Ours on vibex9 tmp/psui/g45hc-{0,1,2}/. Score, fix diffs, update interaction-feel.md. dimslope2-s05 = qa P1 DIM-PICK-SLOPE5
  (after d, a click at px (763,333) near the 5 deg line selects it in live (s135 count 1), nothing in ours).

Next:
1. hovcomb diffs, DIM-PICK-SLOPE5 (from g45hc).
2. VT469-FILTER-ESCAPE-LIT (P2): vt469-delete-used-13 s17-23. Live: after the name cell's row menu "Filter feature list", the list
   filters (rows "..." + #width, Extrude 1) and #width + Extrude 1 stay related-highlight through two Escapes. Ours lights both at
   s17 then drops them at the first Escape (filter kept). Ours' lighting is behaviors.rs variable_users: ui.var_hover (row on_hover,
   config_panel.rs ~998) or ui.pvar_cell (left press only; rclick doesn't select the cell). Not yet found what Escape clears:
   reproduce with a rib_variables test (sketch_ui_tests ~6680), right-click the name cell, set_filter(":variable width"), Escape.
   Live may light filter matches themselves (cls related-highlight): check filter_features lighting vs hover.
3. START-VIEW-SCALE (b) P3 (harness: doc-new/dxf-fix-file/imp377 replays start from the take's camera).
- Later: emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay, tdel-dt-n1 menus, nout replay, rr12 rev591 s77,
  shown-sketch line through-face look.
