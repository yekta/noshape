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

## STATE 2026-12-15 19:36 UTC
- In the land queue: psui-ah d69f527a (6 commits: box into Tools, caret under popup, box keeps a parts field's keyboard,
  part names before the feature, + fix: a parts box skips the edited feature's preview, cp227 test); psui-al 28d5a477
  (test: a tool search that finds no tool keeps its text + keyboard); psui-aj df1c6f5b (a hover/click the field refuses
  gives way to the nearest face it takes; preview picks left to their own handling). If one fails: fix forward, re-land.
- psui-ai (worktree, 3 commits, builds): replay zl running (zrep3.sh, ue470 probes, enclosure chip names, fillet
  full round, delete-move-offset); if they match, land.
- psui-ak (worktree, 1 commit 4995a20e91, test + clippy green): a Revolve in error has no flip arrow (manipulators.rs
  revolve_handles, title_red). Replay zn (feat19-revolve-up-to-face) running; if s19 matches, land.
- hm1215 replays on psui-aj: extrude-a/b t1 + fillet-b t1 match. fillet-a s144: ours blames the lone tangent edge JIB
  (R5 fails) with a red entry/field; live field ok. live2 is reading the title tooltip: if not "Failed to fillet
  selections.", match the message and drop the blame (model-core detail.rs fillet/blamed_at_regen).
- Replay all hm1215 seeds (none/extrude/fillet/measure, t1+t2; live2: t2 = t1 everywhere) on main + table.py.
- pp467-where-shows / -material-where re-recorded (on main 4b1ff63567, 193a108adb): replay. (The old takes went
  through Search tools: live's 12-07 recorder didn't find the corner Mass properties button.)
- Part-menu seeds 137e80ef: ours already right; replay the 5.
- Crate tests on ymini; replays via /root/psui-scratch/zrep3.sh <wt> <display> <out> <seeds…> (release build outside
  the slot, one vibex9 slot ticket for the replay only; zrep2 built inside the ticket and timed out).
- Next after these: r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
