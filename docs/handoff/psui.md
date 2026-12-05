# psui (Part Studio UI): current state
Updated 2026-12-05 00:42 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh …`.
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

## RESUME HERE: NOW-55 (12-05 04:55)
- LANDING (land.sh started 04:51 from worktree psui; if it didn't queue, rerun it): abdf516297 (crossed mate limits),
  45f804fdbe (Tag Sketch profile), d91c13475d (Tag row tooltip, tg130 s19), 9b9e79187a (TICKETS: rows the replays
  match marked to verify, FIELD-FOCUS narrowed), 3934d45183 P0 Windows arc-reach stale pick (app-core viewport.rs):
  clicks/context menus made while camera or scene is ahead of the last sent frame wait for it (picks_after_frame,
  frame_behind), and a click answer whose layout epoch is stale is asked again. Test a_click_after_a_camera_move_picks_in_
  the_new_view (hold_frame_slots test hook) gives [Plane(Top)] like CI without the fix; with both parts 36/36 green
  (2/5 with the click_at part only; the re-ask branch never printed in traced runs, so the exact path is unproven).
  If CI Windows fails again: trace on_pick Click (layout_epoch, frame cache adopt path, shown_sketch_hover_id's
  pick_at_pointer_without on the stale pick_cache).
- NEXT (qa depth 137-158, TICKETS 48d1f00473): DRW-CELL-FIELDS-HIDDEN P2, DRW-DIM-PALETTE-FIELDS P2,
  DELETE-FACE-FILLET-TOOLTIP P2, CONFIG-FOCUS P3, VARIABLE-STUDIO-INSERT P3, sp147-presel P3.
- r93 replay (fy, build of the stack minus the P0): 20/32. pl134/sl134-limits-inverted s22 STILL differ
  (transform live -45 / ours -50; live 30 / ours 10): abdf516297 doesn't give live's pose, look again. fz part's score
  in /root/psui-scratch/r93.log / vibex9 ~/tmp/psui/r63-fz/score.log.
- fa113-face-toggled/-two-faces s8 undo: ours, a graphics click doesn't change the Appearance dialog's faces at all (no
  code path), so /root/psui-scratch/apundo.patch (Undo on a faces change) is not enough: first make the click toggle
  the face in EditTarget::Faces, then Undo follows.
- Still open from r91/r92: tg166-tag-reedit / -transform-rolled-back s1 focus live "Part to add" ours "Sketch profile";
  lf115-surface-normal s7 focus none; cs105-tol-small s31 "2.621e-4 mm" vs "0.028 mm"; cfg46 x2 s11 message twice in
  live; fl91 x2 / sw93-twist-flip s27 titleState live error (sw93: Twist on a flipped path fails live, Sweep path red:
  likely evaluator, core/skasm). vp136 s18/s8: left (lead ruling).
- Lead: leave the scale-on-OK dropdown click-through as is. vp136-orientation-iso s5 EDGE: left (lead).
- Crate tests on vibex8 (~/agents/psui; keep <20 GB); a stale render build there once needed renderer.rs touched.
  fx*.sh scripts in /root/psui-scratch (fx16 = targeted + full libs, fx19 = P0 tests xN). Replays: r65.sh on vibex9.
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
