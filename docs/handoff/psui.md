# psui (Part Studio UI): current state
Updated 2026-12-23 02:54 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees /root/projects/noshape-wt/psui-uf3 (code, branch psui-tix), psui-handoff (docs only), psui-spark (branch psui-next3, batch 3, see NOW). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (vibex9 is gone): **spark** first, for crate tests (`NOSHAPE_RB_HOST=spark`, cargo -j 8), app builds and replays; **ymini** is rb.sh's
  default for psui* (one FIFO build slot, see MAC below), for what needs macOS; **vibe2** only when spark is held (cargo -j 3; its
  slot is for bool's gate and qa). spark is the user's production machine: DECISIONS "spark" first.
- Crate tests on spark: NO slot (lead 05:57; the slot is for replays, suites, gates, timing). Plain cargo queues itself, one at a time: sync with
  rb.sh, then run detached there (/root/psui-scratch/gpu-cargo.sh pattern: `nohup setsid`, ends ALL-DONE), since the ssh connection drops now
  and then and ends an attached run. Never start test binaries past cargo (par-test.py): that skips the queue. rb.sh drops env prefixes: set
  them inside the script. `git diff --name-only origin/main | xargs -r touch -c` first.
- Replays: detached through ~/bin/slot on spark, <=90 min a ticket, one display per ticket:
  `ssh spark 'nohup setsid bash -c "~/bin/slot bash ~/tmp/psui/fil.sh <app> <src> <out> <names…>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`
  (/root/psui-scratch/fil.sh; ends SIX-DONE in the .wait file). Older run*.sh scripts name vibex9 / vibe2 paths.
- The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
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
  Run: `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/noshape/… paths on spark, /home/ngyekta/… on vibe2). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## NOW (2026-12-23 04:25 UTC; read this section first)

**1. psui-tix (worktree psui-uf3, 13 commits): QUEUED 77b73e9a at 04:11, in check.** Green before on ymini2: part-studio-ui 1381, assembly-ui 303, scene 625, ops 602, drawing, drawing-ui, history-ui, model-data. If it fails, fix forward from the same worktree. When it is on main:
- matrix rows with takes: tg166-tag-reedit s42; hole452-chain-metric s50, -chain-inch s56; mp413-override-mass s23; rp517-features-two s9, -repick-removes s12, -copy-row-tip s17; vp136-scale-ratio, drw-view-properties-scale-typed; rev591-line-up s77; mp410-face-tab s5; msp372-pick-then-open s13; hm1222-extband2 (Extend's line).
- tick DRW-CENTERLINE-END-GRIPS, FEEL-DRW-CENTERLINE-GRIPS. Dropped: the letter commit (built on a wrong letter scale; hm1217-tdel-dt s74/76 stays a known small difference).

**2. Hover fix: lands on its own, next (lead).** Worktree psui-spark, branch psui-hover, one commit on main e3cc8959db. A hover answered between `set_scene` with new geometry and its frame being sent read the old scene's pick ids through the new list, so another edge lit (Fillet started on an edge, slow renderer). `Viewport::ids_behind` holds it back; it is picked again with the frame. Clicks were guarded already (`frame_behind`).
- Test `a_hover_while_the_new_scenes_frame_waits_lights_no_other_edge`. NOT run yet: unit psui-mini1 waits for ymini's slot since 04:02, log /root/psui-scratch/mini1.log: hover and feel tests, app-core, render, then after the line NOFIX the new test without the fix, which must FAIL. Ends MINI1-DONE. (The sed for NOFIX only changes ymini's copy.)
- Then in psui-spark: `git diff --name-only origin/main | xargs -r touch -c; tools/tiers/land.sh` in the background.

**3. Slow land tests (lead).** Branch **psui-slow2** (tree is right; its two commits mix `full_before_log` lines: after the hover fix is on main, make the slow-test commit from the difference to main). psui-slowtests is the older version.
- Fixed since: `full_frames_only` returns what it was and `record_frames` puts it back; a_cleared_hover_shows_the_frame… draws in full (it compared a 1x frame with a 4x one). a_selected_edge_keeps… failed on spark by the fault of item 2. The new tree hasn't been run.
- On spark, whole part-studio-ui crate, 4 shards, other jobs beside it: main's code, threads unset 777 s wall, 5969 s CPU, 1380 passed, peak 5.7 GB in all (one shard 3.0). New code (older version, LP 2; 3 tests failed: the cleared hover, two letter tests since dropped) 633 s, 2592 s CPU; 8 shards 712 s, 1305 tests, one shard killed (signal 9).
- Running detached on spark: ~/tmp/psui/pstd-old.log (`^PST`, `slowest`; ends PSTD-DONE), main's code: old-2, old-4 (LP_NUM_THREADS), old-0-4-1 (one test at a time per shard: the honest slowest list), then assembly-ui old-0, old-2. If LP_NUM_THREADS helps, land it alone in tools/tiers/par-test.py first.
- Then sync the new tree and run the same sets: `ssh spark 'setsid nohup bash ~/tmp/psui/pstgo.sh psui-spark new "new-0 new-2 new-0-4-1" "new-0" < /dev/null > ~/tmp/psui/pstgo.out 2>&1 &'` (pstgo.sh sets rb.sh's environment). Sets are <old|new>-<LP, 0 unset>[-shards[-test threads]]; the name is only a label, the code is what is synced.
- The lead wants: before/after minutes, GB, and the five slowest tests with what they spend their time on. Reported times with several test threads are mostly waiting for the GPU lock.

**4. rev591-spline-down: answered, no crash** (3 of 3 runs to the end; the first one was most likely stopped by the 400 s limit). Ticket SKETCH-SPLINE-END-VERTICAL is skasm's. run.py now says "stopped at the time limit …, step N of M" (68fbb049d6, on main).

**5. Replays (spark slot).** Build tixapp from psui-uf3 (`cargo build -p noshape`, copy to ~/tmp/psui/tixapp), then two tickets: `~/bin/slot bash ~/tmp/psui/tix.sh tix 400 450` and `… tix3 1200 456` (over 100 steps the limit doubles; keep a ticket under 90 min). Tick or fix with evidence. m2's differences: /root/psui-scratch/m2-diff.txt; `tickets.py` lists the open tickets.

**6. After that:** qa's sample-3 rows when they come (before the P2s); open tickets P0, P1, P2. live2: only the centerline tip squares' rim colour is still to ask (0x4d4d4d is a guess).

**spark now (DECISIONS f7a7dc361d):** one heavy job at a time, cargo and slot share a lock, 14 GB a job. Exit -9 there doesn't count: run again.
**Cleanup when done, by exact name:** branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup, psui-tix-backup (after 1), psui-slow, psui-slowtests, psui-slow2 (after 3); /tmp/psf; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,pst,pst-p1,pst-new,pst-old,perf1.data} and ~/agents/psui-spark/target (47 GB, after 3); vibe2 ~/tmp/psui/{pstbin,pst1}; ymini ~/noshape-host/agents/psui-spark (after 2); ymini2 ~/noshape-host/agents/psui-uf3.
