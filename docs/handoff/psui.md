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

## RESUME HERE: NOW-54 (12-05 03:11)
- QUEUED 00f6bc67 (pl134/sl134 ✓ off, tg166-frame-pick s4 dropdown re-pick, TICKETS dup row). Local, not landed, on top:
  abdf516297 (crossed mate limits: preview solved without them, assembly_view effective(); test crossed_limits_turn_the_
  title_red_on_enter fails without), 45f804fdbe (Tag Sketch profile = query, no pick limit; tests_schema skips FeatureList
  limits; test a_tags_sketch_profile_takes_a_faces_feature_beside_its_sketch). UNCOMMITTED: mod.rs Tag row tooltip names
  no inputs (`no_parents`, tg130-form-parts s19) + list_feel_tests a_tag_rows_menu… hover check. A background rb.sh
  (fx13, vibex8) ran that test WITH THE FIX REVERTED and re-applies /root/psui-scratch/tagtip.patch at its end: check
  `git diff --stat` shows mod.rs changed (else `git apply /root/psui-scratch/tagtip.patch`). Then: full part-studio-ui lib
  (fx10.sh) + assembly-ui, commit, land.
- r91 (32 takes) 18/32, r92 (18) 15/18. Still open: tg166-tag-reedit / -transform-rolled-back s1 focus live "Part to
  add" ours "Sketch profile" (reopened Form tag); fa113-face-toggled/-two-faces s8 .undo.undo live true ours false;
  lf115-surface-normal s7 focus live none (Loft Surface tab click); cs105-tol-small s31 field text live "2.621e-4 mm" ours
  "0.028 mm"; cfg46-pin-suppression/-switch s11 "No features are configured" twice in live; fl91-curvature-front,
  -tangent-front, sw93-twist-flip s27 titleState live error ours ok. vp136 s18/s8: left (live re-resolve, lead ruling).
- TICKETS to close (replays match): GUSSET-FRAME-CORNER-ERRORS (gu78 x4), CHIP-NAMES-SKETCH-AND-ORIGIN,
  UI-SCRIPT-CHIP-X-AND-ARRAY-ITEM, FEATURE-LIST-FOLDER-CLICK (fl47 x2), SWEEP-TAB-CLICK-FOCUS (sw93-none, -path-apart);
  narrow FIELD-FOCUS-AFTER-PICK-AND-TAB to lf115 (et112 x2, fa113-mixer match) and FIELD-FOCUS-AND-TAB (bs101-magnitude,
  ec73-side-face match; cs105-tol-small s31 is a value). Replay lists on vibex9: ~/tmp/psui/list-fy.txt, list-fz.txt.
- vibex8 psui-p0 target can go (rm ~/agents/psui-p0/target).
- Lead: leave the scale-on-OK dropdown click-through as is. vp136-orientation-iso s5 EDGE: left (lead).
- Crate tests on vibex8 (~/agents/psui; keep <20 GB). fx*.sh scripts in /root/psui-scratch.
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
