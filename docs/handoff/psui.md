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

## STATE 2026-12-18 07:2x UTC

Queued (land queue; remove each worktree by exact name once its subject is on origin/main):
- psui-dpc d11d4ba7: P0 DIM-PLACE-PICKS-CURVE (Dimension reaches a circle/arc rim by true distance, lines keep the square).
  The lead passes qa the hm1217-flow + dimslope2 s05 rescore.
- psui-fl 4e633c63: a drawing tool lights no model face while the sketch is empty. NOTE: the Escape after the line in
  live2's facelit take ended the Line tool, so faces lit with no tool. REQUESTS 12-18 ~06:0x asks for Line re-pressed
  after a line. If faces never light under a drawing tool, simplify to "never under a drawing tool" (lead ruled).
- psui-anim dd25338a: hover during view animations (viewport request_hover not gated on anim; draw asks a hover pick
  each rehover while anim runs; on_pick Hover accepts during anim). Feel test a_view_animation_lights_what_passes_under_
  the_resting_pointer (accepts an edge or a face: an edge sits under the pointer at the end). Full app-core + psui green.
- psui-shv eac04d97 is on main (worktree removed). The selhov midpoint cell is done there: no tool = ringed midpoint mark
  (live, pixel-checked s58 vs s92), Fillet = plain edge; strict test.

Done, no code: LASTVAL (Fillet radius / Chamfer distance remembered on OK) already exists: app-core feature_settings.rs,
REMEMBER_PREVIOUS_VALUE hints, tests in sketch_ui_tests (only_radius_and_measurement_carry_and_a_cancel_remembers_nothing).
Replay seed: scenario key "remembered" (tools/ui-parity/run.py -> feature_settings.json + NOSHAPE_UI_REMEMBERED).

START-VIEW-SCALE (TICKETS "qa 12-17 14:39"), lead 07:4x: (a) do now, after thinreach: only fields-bo128-pin-sub-offset-61
differs, from its `f` (step 7): live recorded it with a 381 px wider feature list (graphics 1292 px vs 1673; 0.338893/0.261872 =
1673/1292), the other 10 measure-matrix takes match at 0.357036. Fix in run.py: pass live's canvas width (recorded_canvas_width)
as an env the app reads in app-core ui.rs left_panel_w's default under the UI script (list width = 206 + 1673 - canvas), test.
(b) P3 (mark in TICKETS with the next land, with "(a) harness, (b) P3, lead 12-18 07:4x"): live's new document's first Part
Studio opens 247.88 mm tall vs 243.97 (ours, other studios, 2432 empty takes). No magic factor: first check whether live's first
studio has a shorter graphics area at open (banner / toast / bar) via a REQUESTS row; match the layout if so.
hover-combined-1218 (REQUESTS 12-18 07:3x) runs on live2 L2 as hm1218-hovcomb-sk / -ps (3 takes each); score when in.

Waiting: qa P1 FACE-MENU-LAST-FEATURE (TICKETS 29a8001717), hm1218-edit s157. It's a pick difference, not ownership:
live picked the 1 mm chamfer cone face (JJF; lit band r 6.2-7.7 mm, pixel-checked) 7.62 px from the pointer over the top
face (computed from the take's camera). Ours takes the top face. Live2 batch hm1218-thinreach (REQUESTS 12-18 06:57):
reach 2-12 px front/back, 3 mm chamfer, r1 fillet, 1x1 rebate, menus. Score it, then make the rule + a test from s157.

rr17 scored (12/15 match; ext6 TANGENT ok, sktface, parxr, parx-hid1, hovreach, escdist-t1):
- parx t1/t2 s161 no PARALLEL -> psui-anim (queued).
- selhov-ps s50 Fillet radius 4.5: live's remembered value; qa seeds it ("remembered").
- escdist-t2 s23 extra HORIZONTALs (start aligned to the first line's end): t1 + qa's run fine; recheck in next replay.
- dimslope2-s05 s135 (live picks a 5deg line 7.3 px above, right after the previous probe picked it): open, low.

Replays: /root/psui-scratch/zrep6.sh as a systemd unit (systemd-run --unit=psui-rrNN ...), check "BUILT <sha>".

Next after these:
1. emptyq3: qa files psui rows in TICKETS when done; take the oldest psui rows.
2. hm1218-qprobe replay when on main (unit test covers it).
3. live tdel-dt-n1 menus b/c/d; nout takes replay; rr12 rev591-spline s77 (low).
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Later: cm1216 *--t2, none-g takes, Boolean-in look, material retakes, r3a/r3b, flange s126.
