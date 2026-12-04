# psui (Part Studio UI): current state
Updated 2026-12-04 23:12 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-51 (12-04 23:12)
- P0 e39bb5a1 landed (47c6dd0ffe); Windows CI run 47412973932 green incl. feel::a_shown_sketch_curve_reaches_6_75 (lead told).
  vibex8 psui-p0 target can go (rm ~/agents/psui-p0/target).
- QUEUED f3b2ac43 (cl100/ec73/fl47 + ui_script field->checkbox), r88 15/15. Not on main at 23:12: the lead reports failures.
- psui worktree stack on top (not landed): a9f92615c3 MATERIAL-SEARCH-ESCAPE, 971ade58cd + fixup 0e91a5157d
  LIMIT-RED-WHILE-TYPING (autosquash: `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main`), f2c3c6a767
  TAG-HEADER-TOOLTIP, 0d000b0a5f DRW-VIEW-PROPS-FIELDS + DRW-VIEW-SCALE-ON-OK (ops full e2e 534 ok), 6854ae2461
  TAG-FORM-RELATED-ROW (live answered: tg166-*, on main; Tag row lit while Part to add holds a part; in-session pick
  lights the Tag not Extrude 1; reopened lights both till changed: EditSession.tag_part_at_open).
- UNCOMMITTED (tests fx1 on vibex8: /root/psui-scratch/fx1.log, script fx1.sh; commit on their own when green):
  assembly ui_fields crossed limits "state":"error" (pl134/sl134 s22) + test; feature_dialog/ui_state.rs ui_focus null
  label for a companion value (mf132-up-to-face-offset s21); drawing_ui_state.rs leaves preview-only scale labels out
  of annotations (vp136-scale-ratio s8, -suppress-alignment s18) + test; drawing_props.rs vp-orient pick on a
  projected view clears the selection (vp136-projected-orientation s5).
- Then: rebase on origin/main, replay `r65 10 fx` on vibex9 (list ~/tmp/psui/list-fx.txt there: the 7 dp diffs,
  tg130-form-parts, tg166 x6, tg110-align-point/-suppress/-form-add-flat), land, TICKETS (mark DRW-VIEW-PROPS-FIELDS,
  DRW-VIEW-SCALE-ON-OK, MOVE-FACE-UP-TO-OFFSET-CHECKBOX, MATERIAL-SEARCH-ESCAPE, LIMIT-RED-WHILE-TYPING,
  TAG-HEADER-TOOLTIP, TAG-FORM-RELATED-ROW), report to the lead.
- r89 (vibex9 23:07, before the fixes above): ma127 x12 + tg130-header-empty + tg list all match but: tg110-align-point
  s9 (vertex click (60,40,0) no longer empties Sketch profile: ours ok, live error; was fixed 12-03, maybe a regression
  from main or the P0 line reach), tg110-suppress s17 (context menu row 2: live "Add selection to folder…", ours "Edit
  Sketch 1…"), tg110-form-add-flat s16 (focus: live Sketch for flat view, ours Form origin mate connector). Check
  them in the fx replay; diagnose if they persist. vp136-orientation-iso s5 EDGE: left (lead).
- Lead: leave the scale-on-OK dropdown click-through as is.
- Mac slot was queued 30+ min 12-04 19:xx: crate tests went to vibex8 (~/agents/psui; keep <20 GB).
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
