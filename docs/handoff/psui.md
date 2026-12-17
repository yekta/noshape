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

## STATE 2026-12-17 03:47 UTC

In flight
- psui-be (uncommitted on top of the failed land 3bef3521 "a click at a sketch line's middle picks its midpoint"):
  - a_face_double_clicked_over_its_selected_sketch_line_clears_both moved to the 28% point (passes).
  - New test a_double_click_at_a_sketch_lines_middle_through_a_face_selects_nothing (live2 dc574-dblmid-sel/unsel):
    each case now shows Sketch 1 with show_all_sketches (the take's list Show; a face double-click set dblclick_related
    and changed the double-click), the selected case jumps once from 28% to the middle (the take's 1 move).
    Unselected case passes. Selected case failed: the hover at the middle was the top FACE (live: nothing new lit).
  - Fix under test (sketch.rs shown_sketch_hover_id): a lit SELECTED sketch curve holds over a face pick
    (`open` treats Face as open when the hover is selected). Run be8 (task bg6zjgrem, Mac slot, log
    /root/psui-scratch/be8.log; filters a_double_click_at_a_sketch_lines_middle a_face_double_clicked a_sketch_line
    shown_sketch sketch_curve). If green: amend 3bef3521, rebase, touch -c, land.sh from psui-be.
- psui-cm: committed "psui: multi-selection context menus as live's cm1216 takes..." and land.sh started 03:4x
  (log /root/psui-scratch/land-cm.log). Menu tests green on the Mac (52+2).
- Queued: f1bfddf9 corner rule.

zcm replay results (extrude-region + cm1216, 4/13 match)
- Fixed in psui-cm: edge+vertex (no Fillet/Chamfer, no Align), face+midpoint (face rclick keeps View normal to, empty
  rclick takes the face's rows), part row+face (no Copy Part 1), glyph over a selected line ("Delete 2 sketch entities").
- extrude-region-pre s30 EDGE vs POINT: fixed by 3bef3521 (ui_script Implicit-on-sketch-entity = EDGE).
- To route to skasm (not yet sent): cm1216-sk-point s22, the Point tool's new point under an unmoved pointer after Esc:
  live re-hovers on a 0-delta move (JFI), ours holds until >0.5 px (28fa120802, sketch.rs PointerMove release).
- Open (Measure task): cm1216-vertex s30, an empty click at (1500,300) clears a selected vertex in live; ours keeps it
  (mod.rs empty-click arm keeps lone vertices/midpoints from ev1213-selected-vertex-empty-click-twice, which clicked at
  (1560,960): probably live's Point readout box there). Check the readout's bounds before changing the rule.

Next, in order
1. psui-be land. 2. Report the zcm results + sk-point routing to the lead. 3. Measure readout replay: zrep4 psui-cm
   :395 zm hms1215-dim-a/line-a/none-a/offset-c/trim-c--t1, plus the vertex empty-click question. 4. hms1215
   line-h-iso s109: live selection 1 / ours 0 (empty click at (985,585), Right plane).

Done / routed
- Part 2 replay (ze) 9/17; hms1215 g/h (zh2) 7/11, s65 + s36 with skasm.
- Worktrees psui-av, psui-q, psui-r12: check landed before removing. psui-bc, psui-bd: remove once f1bfddf9 lands.
