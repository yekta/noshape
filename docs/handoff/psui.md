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

## RESUME HERE: NOW-53 (12-05 02:0x)
- QUEUED 00f6bc67 (7 commits on main; folds d5e164efc5's rest): + pl134/sl134 s22 (crossed limits: recorded ✓ off,
  assembly_ui_state), tg166-frame-pick s4 (feature dialog dropdown: re-picking the shown option is no edit, ✓ stays
  off; test a_tags_purpose_picked_again_leaves_ok_off), TICKETS duplicate TAG-FOCUS-AFTER-COLUMN-CLEAR row dropped.
- vp136-projected-suppress-alignment s18 / -scale-ratio s8: live's selection re-resolve after the preview regen (VIEW ->
  the right-clicked EDGE or nothing), same as orientation-iso s5: left (lead's ruling).
- Replays queued on vibex9 behind qa's depth run (~03:30): r91 = `r65 10 fy` (fx 18 + et112/fa113/lf115 focus takes +
  bs101-magnitude cs105-tol-small ec73-side-face fl47 x2 cfg46 x2 sw93-none; log /root/psui-scratch/r91.log), r92 =
  `r65 10 fz` (18 takes of open psui TICKETS rows that look fixed in code: gu78, bs101, cs105, ft103, iso72, fv51, fl91,
  sw93, tg110-col-clear; log r92.log). Close every row whose takes match; diagnose what still differs.
- FEATURE-LIST-FOLDER-CLICK: folder half fixed in code (select_folder); the hover-tooltip half (fl47-reorder s19) is
  live's no-mouseenter after a drop: leave.
- vibex8 psui-p0 target can go (rm ~/agents/psui-p0/target).
- Lead: leave the scale-on-OK dropdown click-through as is. vp136-orientation-iso s5 EDGE: left (lead).
- Crate tests on vibex8 (~/agents/psui; keep <20 GB). fx*.sh scripts in /root/psui-scratch.
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
