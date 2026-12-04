# psui (Part Studio UI): current state
Updated 2026-12-04 18:5x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-49 (12-04 18:5x)
- P0 FIRST (lead): Windows CI 47366099557 (release v0.4.84) fails feel_tests a_shown_sketch_curve_reaches_6_75_px_to_its_polyline_as_live:
  "arc side 1 5.89 px at [502, 384]: ours [Plane(Top)]". Log /tmp/lead/win-rel.log 11250-11870.
  - Pixel-snap theory (f32 origin giving 501.99997, floor in viewport.rs PickRules::pick / device_px) DISPROVED on the Mac:
    a test nudge of -2e-4 px breaks 4 other cases with the old code, and 2 (line +1 6.40, arc -1 6.92) even with the snap.
    It never reproduces Windows' arc +1 case. Snap and nudge dropped.
  - Current fix, UNCOMMITTED in worktree psui-p0 (branch agent/psui-p0 = origin/main + edit), not yet run: over a Plane
    (class Plane, not Face) pick_reaching_exact scans only +-radius (5 px), so a sketch line is found only if a drawn pixel
    lies in that square. A GPU drawing the pick line thinner (WARP) loses the arc 5.89 px off. render renderer.rs: reach tuple
    gets a 5th `line_scan` (device px); the scan half = max(.., line_scan) when line_exact is finite; viewport passes
    ceil(LINE_EXACT * scale). Unit test a_line_reaches_its_exact_cap gains a 1 px line 6 px off (taken with exact 6.1, not
    without). Other classes keep their own explicit distance checks, so the wider square changes only Lines with exact.
  - NEXT: Mac (worktree name psui-p0, its target now warm): `cargo test -p noshape-render --lib a_line_reaches` + part-studio-ui
    `feel::` (script /root/psui-scratch/p0arc2.sh runs feel::), then land.sh from psui-p0. Tell the lead it is unproven on Windows
    (no Windows host); the next Windows CI run confirms it.
- psui worktree: origin/main + 40d6283b1a (Overrides × mark + query reading) + b037e1491d (activate_entry_query after an
  Overrides ×; Blur sets applied_typed). Mac 77/77. NOT landed: r86 on vibex9 (15 takes: cl100 + ec73-side-face + fl47 x2)
  = 12/15, 541/549, and all three targets still differ in the app:
  cl100-delete-row s20 focus "none" (live field); ec73-side-face s9 undo false; fl47-reorder-above-input s19 tooltip shown.
  The GPUI tests pass, so the app path differs. ec73: no completion list on either side; baselines only set at input
  creation (feature_dialog.rs:1914). Next idea: a test closer to the runner (mouse click on the field, secondary-a, "0",
  clock advanced 2 s, Tab). FEATURE-LIST-FOLDER-CLICK: the folder half is fixed (cd8ac3756a); the tooltip half (2930041f8c
  row_tip_held on drop) does not hold in the app.
- TAG-* rows: fixed by f816e6d1f7 (landed 11:22, after qa 1204-1201 ran on d03fca6b). Replay list ~/tmp/psui/list-tg.txt on
  vibex9 (11 takes): `r65 10 tg` after the P0. The 3 duplicate open TAG rows were dropped (a5b84ad542).
- PARTS-ROW-AFTER-SHOW-ALL ticked (77cf86691e: qa 1204-1201 pl47 48/48).
- Then the next feel item from the TICKETS psui rows.
- Disk: vibex9 ~/agents/psui release target (from r86); vibex8 psui release target (rm when done, <20 GB).
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
