# psui (Part Studio UI): current state
Updated 2026-12-04 09:4x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-45 (12-04 09:4x)
- QUEUED 1ace55bf (27 commits, worktree psui, folds b89a2e4e which FAILED scene edge_looks: the region test expected
  live's 34 % tint, an iso value; face-on from Top live preview-shade-1129 reads ~20 %: test updated, f3853c3036).
- UNQUEUED on top (2 commits; requeue from worktree psui after r79):
  a20ac0ada5 feature_dialog focus_first_field: an INITIAL_FOCUS array opened active (Edit curve's Control point indices)
  stays active (ec67-override s17); ui_state script_entry_field_name counts same-label fields within an entry
  (iso72-point s13: "Select point" #1 is the box under its checkbox); an array number's reported state reads its
  applied text while typed (iso72-location-out s12: live keeps the pre-typing state, 1164/1164 typed states).
  Mac part-studio-ui dialogs/history/fields_feel 76/76.
  25dbb395f2 TICKETS (CHECKBOX-CLICK-TAKES-FOCUS closed, FILLET-VARIABLE-AND-CONIC verified, new SKETCH-CAP-FACE-FRAME-ORIGIN
  for core) + fv51-asymmetric seeds remembered otherRadius "7 mm".
- r79 IN FLIGHT (/root/psui-scratch/r79.log, `r65 10 ai`, vibex9 list-ai.txt = 8 ai takes + fv51-asymmetric): r78
  showed the 3 ai diffs unchanged because the edits were older than r76's build (rb.sh keeps mtimes): touched, rebuilt
  09:39. Expect 9/9; then requeue (git diff origin/main --name-only | xargs touch -c; land.sh).
- Replays this session: x11 11/11 (328/328); fv51 12/12 with the seed; mt102 9/9 checkbox takes; bo128: wall-*/pin-* s12
  = SKETCH-CAP-FACE-FRAME-ORIGIN (core), cross-/sphere-sub s26 = live's state lagging a tab click (262/271 update at once).
- P0 63d42b12 (stale-centre hover test, 20/20 under load) LANDED.
- vibex9 ~/tmp/psui lists get pruned (list-fv51 was): fv51 names = `ls tests/ui-parity/live | grep ^fv51-`.
- NEXT: requeue; then ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS / EDIT-CURVE-POINT-OVERRIDE (TICKETS) by replay of their takes;
  composite owner (~/tmp/psui/composite-owner-wip.patch on vibex9, never queue unproven).
