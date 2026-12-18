# psui (Part Studio UI): current state
Updated 2026-12-18 09:1x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 09:1x UTC

First after compaction: psui-anim dd25338a FAILED tests in the land queue at 08:10 (vibe2 ~/land/results.tsv,
daemon.log): read which test, fix forward in /root/projects/noshape-wt/psui-anim (view animation lights what passes
under the resting pointer; feel_tests `a_view_animation_lights_what_passes_under_the_resting_pointer`), land again.

Landed: DIM-PLACE a4011b6f (07:18), psui-fl aadb2f4d (07:41); their worktrees removed.
Queued: psui-svs 25ed126f, START-VIEW-SCALE (a): run.py `take_layout` gives the app live's list width
(NOSHAPE_UI_LEFT_PANEL_W = 206 + 1673 - canvas; 592 repo takes are 1292 px, live's 587 px list), app-core
`set_default_left_panel_w`; TICKETS row now P3 ((b) waits on live2's new-document layout capture, REQUESTS ~07:5x; no factor).

In flight: psui-thin (worktree /root/projects/noshape-wt/psui-thin, uncommitted), qa FACE-MENU-LAST-FEATURE.
- Finding: live2's thinreach "chamfer face" is the rim EDGE (lit ring = ~5 px line at the outer rim, front and back;
  menu = the edge menu). The miss was our edge reach over a face: live keeps an edge while its line is within ~0.5 device
  px of its 11 x 11 pick square (DEFAULT_LINE_WIDTH 1, rect centre = pointer + 0.5 px, not pixel-aligned). Fit: edge to
  0.44 past the square (7.3-7.5 px on the diagonal, s157 = same pixel as ch1-front-7px), face from 0.91; ellipse-back 0.83
  face. Outlier: ch3-front-8px edge at 1.2 (t1 = t2). Scripts /root/psui-scratch/thin/{fit,sq,s157,occ}.py.
- Change: render `segment_square_distance`, EdgeDistanceFn takes (centre, half) and returns (dist, len, square dist);
  pick_reaching_exact keeps an edge over its own part's face when square dist <= far_exact (pixels Chebyshev <= r+1);
  viewport EDGE_OVER_FACE_EXACT 0.6 device px; scene builder computes it. Tests: render
  `an_edge_over_its_face_reaches_past_the_square_by_far_exact`, `a_segments_distance_from_a_square`; GPU
  feel `an_edge_reaches_over_its_face_to_the_pick_squares_corner` (s157 rim + menu, 1 px left the face; at_scale 1.0).
- Status: full render lib 22/22 and part-studio-ui lib 1295 ok, only the new test failed (it ran at scale 2: correct
  per the rule); fixed with at_scale(1.0); rerun log /root/psui-scratch/thin/t4.log. If green: commit
  "psui: an edge over its face reaches to live's pick square plus its 1 px line (…s157…)", fetch/rebase, land.
- The interaction-feel.md row landed with this handoff (says "≠ until psui-thin lands": flip it to = then); tell the
  lead (qa rescore of hm1218-edit s157).

Next:
- hm1218-hovcomb-sk / -ps: t1/t2 in; Part Studio re-takes after t3 (~10:1x). Score, fix, update interaction-feel.md.
- live2 told (09:0x): JIB is the rim edge; the rebate stage's Extrude 2 seems to have lowered the whole top.
- Later: facelit follow-up (Line re-pressed after a line), emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay,
  tdel-dt-n1 menus, nout replay, rr12 rev591 s77, dimslope2-s05 s135, shown-sketch line through-face look.
