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

## RESUME HERE: NOW-52 (12-05 00:42)
- QUEUED d5e164efc5 (13 commits, folds 30f8a243/fd02b915; the f3b2ac43 stack landed as 83506da4a5): MATERIAL-SEARCH-ESCAPE,
  LIMIT-RED-WHILE-TYPING (+ limit fields "error" on Enter), TAG-HEADER-TOOLTIP, DRW-VIEW-PROPS-FIELDS + SCALE-ON-OK
  (+ preview scale labels out of the recorder, vp-orient on a projected view clears the selection), TAG-FORM-RELATED-ROW
  (live tg166), mf132 focus label, tg110-align-point (sketch.rs shown_sketch_hover_id: a whole-sketch field reaches a
  shown sketch's points/curves; GPU test fails without it), tg110-suppress (Tag row menu: no Edit Sketch / Show
  dimensions / Zoom), tg110-form-add-flat (flatFormSketch no pick limit as std; core row TAG-FORM-TWO-FLAT-SKETCHES for
  std's >1 error, wording needs live), tg166-tag-reedit/-transform-rolled-back seeded remembered Tag purpose Form.
  TICKETS rows marked fixed. Lead told up to 30f8a243; tell it about the rest.
- Replay r90 (vibex9 00:37, binary before the tg110/flat/seed fixes): 6/18. Still open, not yet looked at:
  pl134/sl134-limits-inverted s22 .dialog.ok live "disabled" ours "enabled" (crossed limits on Enter disable OK?);
  vp136-projected-suppress-alignment s18 selection live 0 ours 1; vp136-scale-ratio s8 selection[0].kind live EDGE
  ours VIEW; tg166-frame-pick s4 .dialog.ok live disabled ours enabled. Expected fixed by the new commits: tg110 x3,
  tg130-form-parts s12, tg166-transform-after-tag s12, tg166-tag-reedit/-transform-rolled-back s1 (seed).
- Next: rerun `r65 10 fx` on vibex9 after the land (script /root/psui-scratch/resp/r65.sh, list on host), diagnose the
  four open diffs above.
- vibex8 psui-p0 target can go (rm ~/agents/psui-p0/target).
- Lead: leave the scale-on-OK dropdown click-through as is. vp136-orientation-iso s5 EDGE: left (lead).
- Crate tests on vibex8 (~/agents/psui; keep <20 GB). fx*.sh scripts in /root/psui-scratch.
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
