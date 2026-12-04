# psui (Part Studio UI): current state
Updated 2026-12-04 14:2x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-47 (12-04 14:2x)
- 1ace55bf LANDED (region tint test at live's face-on 20 %).
- QUEUED 5a32f90d (5 commits, worktree psui): Edit curve keeps Control point indices active (ec67-override s17); an
  entry's same-label field count (iso72-point s13); an array number's typed state; an array entry's number out of range
  turns ✓ off and previews its last valid value (iso72-location-out s13: OK disabled, the curve stays); TICKETS
  (CHECKBOX-CLICK-TAKES-FOCUS closed, FILLET-VARIABLE-AND-CONIC + EDIT-CURVE-POINT-OVERRIDE verified,
  SKETCH-CAP-FACE-FRAME-ORIGIN for core, one RUNNER-ROW-SCROLL-SHELL row); fv51-asymmetric seeds otherRadius "7 mm".
  Mac part-studio-ui dialogs/history/fields_feel 76/76; vibex9 r82 ai 9/9 (202/202).
- r83 IN FLIGHT (/root/psui-scratch/r83.log, background task; `r65 10 cl100`, 12 takes, built 14:07, waiting for
  vibex9's slot behind qa's uishards parts): the last open part of ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS (cl100 s11:
  "? = ?" + Column/Value fields). All pass -> tick the row (next requeue). If the task died: `ls ~/tmp/psui/r63-cl100`
  on vibex9, else rerun `r65 10 cl100`.
- THEN composite owner: vibex9 ~/tmp/psui/list-co.txt (fr121-top-loop, -merge-off, rc56-cp-* x6; copy in
  /root/psui-scratch/list-co.txt) -> `r65 10 co`. b1f052d343 (psui, closed composite fillet) and a53ab8d2bd (skasm,
  Frame closed composite) landed since; the WIP patch (/root/psui-scratch/composite-owner-wip.patch, 51 lines: ui_script
  owner + measure_matrix test) only if fr121-top-loop s18 "Composite parts (1)" still differs; never queue unproven.
- Disk: vibex9 ran out at 12:10 (psui target 31 GB): debug + release/incremental removed (12 GB). Mac targets were
  cleared by the lead (348 GB): reuse worktree names psui (and psui-p0 only) on the Mac; next Mac build is cold.
- vibex9 ~/tmp/psui lists get pruned: fv51 = `ls tests/ui-parity/live | grep ^fv51-`; ai = iso72-equal-off
  -location-0 -location-out -two-curves -no-face -point ec67-override ft63-preselect fv51-asymmetric.
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
- NEXT: cl100, composite owner (above); then the next open psui rows in TICKETS (UI-SCRIPT-UNLABELLED-DROPDOWN-AND-FLIP, SKETCH-USED-BOX-SELECT).
