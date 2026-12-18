# psui (Part Studio UI): current state
Updated 2026-12-18 06:23 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 06:23 UTC

In flight (worktrees under /root/projects/noshape-wt):
- psui-dpc (bc9246fa57): P0 DIM-PLACE-PICKS-CURVE (qa TICKETS 7889b2cd15). Cause: the Dimension square's corner reached
  circle 2's rim 8.1 px inside it at 48deg (live lights nothing). Fix: in_sketch_reach takes a circle's/arc's rim by true
  distance from the same point (dim_at, 5.76 px); lines keep the square (dimreach c1/c2/d: a second click still picks at
  5-6 px, so placement can't skip picking). Test the_dimension_placement_click_inside_a_rim_at_48_degrees_places_the_dimension
  (sets the camera to Top first; the old square reaches 5.1-5.7 px there). 66 Dimension tests green. land.sh was running
  (log psui-scratch/dpc-land.log). When LANDED: tell qa (roster) to rescore hm1217-flow and dimslope2 s05; remove psui-dpc.
- psui-shv QUEUED c1dd1612 (Fillet corner preselects the upright via ui.preview_before; selhov-ps feel test, strict: no-tool
  edge midpoint = Implicit Midpoint (live draws its ~10 px ringed disc, pixel-checked s58 vs s92), Fillet = plain edge).
  Remove psui-shv once on main.
- psui-fl (fe770adfd4, stacked on shv's 92a4749039): a drawing tool lights no model face while the sketch is empty
  (sketch.rs unlit_face). Feel test a_drawing_tool_on_an_empty_sketch_preselects_no_face + sketch_ui test
  the_face_being_sketched_on_lights_once_a_line_is_drawn_and_the_tool_ended. Face tests 170/170. Land AFTER shv lands:
  fetch, rebase (shv's commit drops out), diff --stat, land.sh. NOTE: live2's facelit relay misread its take: the Escape
  after the line ends the Line tool (tool None from s63), so its lit faces were with no tool; hover-gaps-1211 likely the
  same. REQUESTS 12-18 ~06:0x asks live2 for Line re-pressed after a line + mid-chain. If faces never light under a
  drawing tool, simplify to "never under a drawing tool" (lead ruled; drop own_face lighting then).
- psui-anim (uncommitted, origin/main base): hover during view animations (lead: next item after facelit, its own land,
  full app-core + part-studio-ui runs). app-core viewport.rs: request_hover no longer gated on anim; draw() asks a hover
  pick each rehover while anim runs (else schedule_hover_refresh); on_pick Hover accepts while anim.is_some(). Feel test
  a_view_animation_lights_what_passes_under_the_resting_pointer (pan_step slides the part under the resting pointer).
  Targeted run log psui-scratch/anim-t1.log (filter a_view_). Then full noshape-app-core lib + part-studio-ui lib, land.

rr17 scored (12/15 match; ext6 TANGENT ok, sktface, parxr, parx-hid1, hovreach, escdist-t1):
- parx t1/t2 s161 no PARALLEL: live lit Sketch 1's line under the resting pointer during the n animation -> psui-anim.
- selhov-ps s50 Fillet radius live 4.5 / ours 5: live's Fillet and Chamfer open with the last OK'd value (live2, per
  account, survives reload/new doc; Cancel not kept; Extrude/Shell don't); take 2 confirming. Mine after psui-anim:
  an app-wide preference (lead 06:2x).
- escdist-t2 s23 extra HORIZONTALs (start aligned to the first line's end): t1 + qa's run fine; recheck in next replay.
- dimslope2-s05 s135 (live picks a 5deg line 7.3 px above, right after the previous probe picked it): open, low.

Replays: /root/psui-scratch/zrep6.sh as a systemd unit (systemd-run --unit=psui-rrNN ...), check "BUILT <sha>".

Next after these:
1. emptyq3: qa files psui rows in TICKETS when done; take the oldest psui rows.
2. hm1218-qprobe replay when on main (unit test covers it).
3. live tdel-dt-n1 menus b/c/d; nout takes replay; rr12 rev591-spline s77 (low).
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Later: cm1216 *--t2, none-g takes, Boolean-in look, material retakes, r3a/r3b, flange s126.
