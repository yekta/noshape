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

## STATE 2026-12-15 04:44 UTC
- Landed 12-15: psui-ab 24fdc369d6 (ev1214 replays: failed pattern skip rings, Create variable keeps #t * 4, seeds).
- Queued: psui-ac 877586d7 (ev1214-session-variables s166 Variables below the edited one read as typed; s154-s157 the
  Create variable popup's Value reads its result, Tab under it moves on to Depth's button); psui-ae (individual-files zip
  entries named by the user's Part export rule when Apply export rules to contents is on, live2 (rr)) as 10032e4a.
- In flight, worktree psui-af (stacked on psui-ac): live2 (ww): Extrude's ✓ under an open Create variable popup does
  nothing; a feature row double-clicked next (accept_open_dialog) creates the variable above the feature, then commits it.
  Live then stores Depth as its value (22.7 mm), not the expression: asked the lead (looks like a live bug); ours keeps it.
- Open: live2 (xx) a collapsed folder's row refused Fillet 1 / Extrude 3 / Sketch 3 (red ghost) right after New folder;
  feel/featurelist.json says its middle third drops inside. Likely cause: Block still selected, so the drag carries it
  ("inside a selected folder" is invalid). Replay the xx-folder-drag-* seeds to see ours.
- Replay zf (vibex9 ~/tmp/psui/zf, worktree psui-ad): the 7 vv-move-face-offset-* seeds; expect ours = live.
- Differs, not built: drawing centerline end grips on referenced centerlines (drawing area).
- Next: r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
