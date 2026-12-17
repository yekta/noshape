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

## STATE 2026-12-17 01:47 UTC

In flight
- psui-be (uncommitted on top of the failed land 3bef3521 "a click at a sketch line's middle picks its midpoint"):
  - The land failed on a_face_double_clicked_over_its_selected_sketch_line_clears_both. Its pointer was at the line's
    middle; live dc574's pointer shows the back line 28% along it. The test moved to 28% (code unchanged); it passes.
  - New test a_double_click_at_a_sketch_lines_middle_through_a_face_selects_nothing (feel_tests.rs, after the dc574 one),
    from live2 dc574-dblmid 1c3356fb2e (+ text fix be81b0fa67): a double-click at the exact middle of Sketch 1's line
    through the top face selects nothing and opens nothing, line selected first (along it) or not. Selected: the midpoint
    hover preselects NOTHING. Unselected: the line in take 1, its midpoint (type 9) in take 2.
  - The new test FAILS in its 2nd half (s2796): after the first exact-middle double-click, the click at 28% takes the top
    face, not the line (Sketch 1 probably hidden again by that double-click). Fix the test's flow (show Sketch 1 again, or
    run the selected case first), then: amend, touch -c, land.sh from psui-be. GPU tests: vibex9 or the Mac slot
    (the Mac run took 10 s; check it didn't skip GPU with --nocapture | grep skipped).
- Queued: f1bfddf9 corner rule (far-end, own commit; b3_field_vertex_hovered flipped to the upright).
- psui-cm (main 93e76f8): replay of extrude-region-in/pre + the 11 cm1216 seeds (t1), output zcm, task restarted 01:2x
  (zrep4.sh psui-cm :395 zcm ...). Results: vibex9 ~/tmp/psui/zcm/run.log. If it timed out in the slot queue again
  (qa's uishards holds it), rerun. Then fix every context-menu difference (Part Studio f03ac431a5, sketch fc9d5fb0).

Next, in order
1. psui-be land (above). 2. extrude-region + context menus (zcm). 3. Measure readout: zrep4 psui-cm :395 zm
   hms1215-dim-a/line-a/none-a/offset-c/trim-c--t1 (never ran: slot timeouts). 4. hms1215 line-h-iso s109: live
   selection 1 / ours 0 (empty click at (985,585), Right plane).

Done / routed
- Part 2 replay (ze): 9/17 match. Chamfer "1 mm" / Draft "5 deg" are live's last-used values (not bugs). sweep-pre and
  loft-pre kinds: answered by live2 lkind/lmid, fixed in 3bef3521.
- hms1215 g/h (zh2) 7/11 match. Routed to skasm by the lead: none-g-point s65 (dragged point 0.2 mm from an arc's
  midpoint: live MIDPOINT, ours COINCIDENT) and c/jump/woken s36 (circle on the block's top face: live TANGENT, r 9.854
  vs ours 9.913; live2 retakes s36 for the partner).
- Removed landed worktrees psui-ax/bb/aw/ba (+ vibex9/ymini copies). psui-av, psui-q, psui-r12 still exist: check
  whether they landed before removing. psui-bc, psui-bd: remove once f1bfddf9 lands.
