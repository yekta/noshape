# psui (Part Studio UI): current state
Updated 2026-12-04 16:4x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-48 (12-04 16:4x)
- 5a32f90d LANDED (all of it). TICKETS: RUNNER-ROW fold 4cd8e1120c; UI-SCRIPT-UNLABELLED-DROPDOWN-AND-FLIP +
  SKETCH-USED-BOX-SELECT ticked ad967165cf (r84 du 20/20, 552/552). Composite owner: r84 co 8/8 (185/185) on main, the WIP
  patch DROPPED (not needed).
- Worktree psui = origin/main a903e3cb8b + 6b65f73951 (committed, Mac 76/76: Overrides row × marked `button:x:Overrides:k`;
  Overrides reads as a selection once any entry shows Frames) + UNCOMMITTED:
  (a) feature_dialog.rs `activate_entry_query` after a labelled entry's × (+ debug_selector rm-{path}-{k}); test appended to
      `cut_list_overrides_read_each_title_from_the_applied_text` (untested). Fixes cl100-delete-row s20 focus (r85 on
      vibex8: cl100 11/12, only that diff).
  (b) FIELD-FOCUS-AND-TAB ec73-side-face s9: Blur sets `applied_typed` when the text differs from its baseline (Tab on a
      retyped value is an undo step, as Enter). Test `tab_after_retyping_a_value_is_an_undo_step` (end of
      dialogs_feel_tests.rs) FAILS before the fix is reached: after focus_field_selected("offsetDistance") ui_focus is
      still "Faces" (selection 0..0) and "0" doesn't land: End cap's INITIAL_FOCUS Faces keeps the keyboard. Try another
      draw/run_until_parked before focusing, or click the input; then drop the diagnostics in that test.
  Mac: /root/psui-scratch/t61.sh (dialogs history fields_feel), t61one.sh (that one test). Edits made during a Mac run: touch.
- NEXT: get (a)+(b) green on the Mac, commit, replay cl100 (12) + ec73-side-face: `r65 10 cl100` (list-cl100 on vibex9 and
  vibex8; vibex9 slot often 2 deep behind qa: vibex8 has a warm psui release target now, rm it after, <20 GB). cl100 12/12 ->
  tick ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS; then land.sh. FIELD-FOCUS-AND-TAB: cs105-tol-small s27 already matches in qa
  1204-1201 (now s31 = CONSTRAINED-SURFACE-DEVIATION), bs101-magnitude not run since.
- Then the next feel item (TICKETS psui rows: PARTS-ROW-AFTER-SHOW-ALL, FEATURE-LIST-FOLDER-CLICK, TAG-*).
- Disk: Mac targets cold-cleared 12-04 (reuse names psui / psui-p0 only). vibex9 ~/tmp/psui lists get pruned.
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
