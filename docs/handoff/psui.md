# psui (Part Studio UI): current state
Updated 2026-12-15 04:44 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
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

## STATE 2026-12-15 14:37 UTC
- Landed: psui-ab 24fdc369d6, psui-ag (Move face arrow at 0 mm flips nothing).
- psui-ah (worktree, rebased on main, 5 commits, NOT landed): ww defects + remembered seeds (draft, tt row-keep); a
  box into Boolean's Tools takes its parts newest first + caret at the start under a Create variable popup; a box
  filling a parts field keeps the keyboard; picked parts named as before the edited feature (ui_script made() reads
  before_context first). zj replay 13/16 (fillet seed + revolve s19 handled elsewhere). Replay zk (8 owner-related
  seeds: tt-bool-union-*, subtract-row, pp467, split-part-front-face-ok, rc56, part-rename-both) on vibex9; if it
  matches: touch -c, check diff --stat, land.sh.
- psui-ai (worktree, 3 commits, not replayed): ue470 probes + session-delete-move-offset remembered blocks (M5 tapped
  Hole, heal Cap); an edge between two merged faces lights both merged features (enclosure s103); fillet-full-round
  seed remembered = live 12-15 (CIRCULAR/Distance, 2.5 mm). Replay ev1214-probe-ue470-*, ev1214-probe-enclosure-
  chip-names, ev1212-fillet-full-round-undo-redo, ev1214-session-delete-move-offset; then land.
- psui-aj (worktree from main, uncommitted, check aj-check1 on ymini): what the active field refuses gives way to the
  nearest it takes in the pick square, hover (behaviors rehover + field_refuses) and click (mod.rs after `gone`);
  GPU test a_refused_face_gives_way_to_the_nearest_face_the_field_takes (feel_tests). Then replay live2's hm1215-
  extrude-a/b (c8e1e38a) and hm1215-fillet-a/b (b68df638) with tools/ui-parity/hover_matrix/table.py --shots.
- TODO feat19-revolve-up-to-face s19: live draws NO Revolve direction arrow and hit-tests none while the Revolve is in
  error (relay "added 14:1x 12-15"); ours draws it at the profile and the Back-view click flips it. Fix in
  manipulators.rs (no flip arrow for a failing Revolve), test, replay.
- Hover matrix rows 1-3 (live/psui/hover-matrix-1215): colours, Esc keeps selection, vertex survives empty click
  already match; row 3: fillet face never preselects (tangent edges take it), region no hover in Fillet - verify by replay.
- Part-menu seeds 137e80ef: ours already right (Where used…, no Release… with managed workflows off, Create task…
  CLOUD_ONLY); replay the 5 once landed.
- Closed: phone-stand s15 (fixed on main by 7f3e08b2ac; qa's base was older).
- Crate tests on ymini (NOSHAPE_RB_HOST=ymini); replays on vibex9 via ~/bin/slot (zrep2.sh).
- Next after these: r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
