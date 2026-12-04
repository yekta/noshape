# psui (Part Studio UI): current state
Updated 2026-12-04 21:11 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-50 (12-04 21:11)
- P0 Windows arc reach: QUEUED e39bb5a1 (4df7dc264b, worktree psui-p0): lines with an exact distance are looked for over
  ceil(LINE_EXACT*scale) px (render pick_reaching_exact 5th reach `line_scan`). Pixel-snap theory disproved (lead told).
  vibex8: render 1/1, feel:: 29/29. The lead dispatched ci.yml on queue/psui-p0-e39bb5a1, run 47412973932: WATCH its
  "Windows x86_64 (MSVC) / Test" job for feel::a_shown_sketch_curve_reaches_6_75 and REPORT to the lead
  (`gh run view 47412973932 --json jobs`). (Linux full lib in psui, without the fix, also failed it: "ours []".)
- psui worktree stack (not landed) = 40d6283b1a + b037e1491d + c34c180a81 + UNCOMMITTED crates/app/src/ui_script.rs:
  - c34c180a81: cl100 (× activation waits in `entry_query_pending` till std's editing logic shows the entry's Frames:
    isFirst is set by cutlist.fs), ec73 (Blur: retyped also when `typed_pending`; the app draws the field unfocused and
    resets its baseline before Blur), fl47 (held row released only after ROW_TIP_RELEASE 250 ms off it: the runner jumps
    to live's resting pixel over another row). Diagnosis by PSDIAG eprintln replay r87 (removed). vibex8 lib 958 ok, 1
    fail = the arc test (fixed by e39bb5a1).
  - uncommitted: ui_script.rs `field:X` falls back to `checkbox:X` (MOVE-FACE-UP-TO-OFFSET-CHECKBOX, mf132 s17). Commit
    it on its own ("psui: …"), replay mf132-up-to-face-offset.
  - r88 (vibex9, `r65 10 r86`, 15 takes: cl100 x12, ec73-side-face, fl47 x2) was running at 21:1x: log
    /root/psui-scratch/r88.log, results ~/tmp/psui/r63-r86 on vibex9. If the 3 targets match: rebase on origin/main
    (after e39bb5a1 lands), land the stack; else read the replay's .stderr.
- Queue after that (TICKETS): DRW-VIEW-PROPS-FIELDS P2 (vp136: Rotation angle field, a projected view's orientation
  dropdown, duplicate Name accepted), MOVE-FACE-UP-TO-OFFSET-CHECKBOX P2 (above), DRW-VIEW-SCALE-ON-OK P3, then qa's P3s
  TAG-FORM-RELATED-ROW, TAG-HEADER-TOOLTIP, MATERIAL-SEARCH-ESCAPE, LIMIT-RED-WHILE-TYPING (depth 127-136, 1581d16147).
- TAG-* rows: replay list ~/tmp/psui/list-tg.txt on vibex9 (11 takes): `r65 10 tg` (script /root/psui-scratch/resp/r65.sh;
  run from worktree psui with NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat …)" r65 10 tg).
- Mac slot was queued 30+ min 12-04 19:xx: crate tests went to vibex8 (~/agents/psui, psui-p0 targets there: rm psui-p0's
  after the land; keep <20 GB).
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
