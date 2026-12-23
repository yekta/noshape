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

## NOW (2026-12-23 04:56 UTC; read this section first)

**1. The 13 commits (77b73e9a) are ON MAIN (up to 1577e2c081).** Still to do:
- matrix rows with takes: tg166-tag-reedit s42; hole452-chain-metric s50, -chain-inch s56; mp413-override-mass s23; rp517-features-two s9, -repick-removes s12, -copy-row-tip s17; vp136-scale-ratio, drw-view-properties-scale-typed; rev591-line-up s77; mp410-face-tab s5; msp372-pick-then-open s13; hm1222-extband2 (Extend's line).
- tick DRW-CENTERLINE-END-GRIPS, FEEL-DRW-CENTERLINE-GRIPS.

**2. Hover fix: worktree psui-spark, branch psui-hover (64d5ce31c4), one commit, lands on its own.** Its first test failed on ymini because it counted on a slow renderer; it now holds the frame slots itself (`hold_frame_slots`). The changed test has NOT run yet: unit psui-mini2 waits for mini1 to end, log /root/psui-scratch/mini2.log: with the fix it must pass, after the line NOFIX it must FAIL; ends MINI2-DONE. mini1.log (ends MINI1-DONE) has the other hover/feel tests, app-core and render; the only failure so far is the old version of that test.
- Then in psui-spark: `git diff --name-only origin/main | xargs -r touch -c; tools/tiers/land.sh` in the background.
- Main's code hits this bug in tests too: `a_selected_edge_keeps_its_selection_while_its_neighbours_preselect` failed in old-2 on spark.

**3. Slow land tests (lead): the wait is the GPU lock, inside each shard.**
- `noshape_ops::doc::gpu_lock()` is one lock per process, so 4 shards already draw 4 at once; within a shard every drawing test waits in line. Evidence (spark, main's code): one test at a time per shard (old-0-4-1, partial at 1154 of 1380 tests) adds up to 480-598 s a shard, about what 10 test threads take (485-777 s). So a shard's wall time = the sum of its drawing tests; threads add nothing.
- Main's code, 4 shards: LP_NUM_THREADS unset 777 s wall / 5969 s CPU, 2 threads 718 / 5080, 4 threads 712 / 5482; peak 5.7-5.9 GB in all, one shard 3.0. Slow-test tree (older version, LP 2): 633 / 2592; 8 shards 712 s with one killed (signal 9, under the old memory limit; it's 24 GB, 21 a job now, DECISIONS 33f87ca19e). LP_NUM_THREADS alone isn't worth landing.
- 96 tests over 5 s take 1281 s of the 2270 s so far. Slowest (one at a time): a_vertex_hovers_in_a_14_px_square_round_it 119 s, part_studio_hover_matrix_crops 102, the_feature_list_matrix_matches_live 89, sk_hovering_whats_selected_changes_nothing 45, combined_hover_in_extrude_previews_as_live 41. What each spends it on: not measured yet.
- `assembly_mate_dialog` and `part_studio::analysis/appearance` in vibe2's process list are only the first names of a shard's `--exact` list; the analysis/appearance tests take 0.000 s. (assembly-ui itself not timed.)
- Next, lead's idea: with a software renderer several holders at once (4 at LP_NUM_THREADS 2-4), a real GPU keeps one. Careful: the lock exists because Vulkan crashed with devices made on several threads of one process; since then every offscreen renderer uses one device (`shared_device`, GPU-TEST-SEGV), so it may be safe now, but run it several times before trusting it. The tests also set process-wide modes (`full_frames_only`, `moving_frames_only`, RENDERING is per thread): two holders at once would change each other's mode, so make those per renderer first, or use more shards (processes) instead. Watch memory.
- Branch **psui-pipes** (WIP on psui-slow3, not compiled yet): offscreen renderers share one set of pipelines a process instead of compiling ~40 each. `crates/render/examples/share_probe.rs` (scratch, drop before landing) prints what each renderer after the first costs; run queued on ymini2, log /root/psui-scratch/probe-mac.log (`^PROBE`, compile errors `^error`). Needs the same on spark's software renderer.
- Branch **psui-slow3** = the slow-test change + hover fix as one tree on fd422b71a5: after the hover fix is on main, take its `crates` difference to main as the slow-test commit. (psui-slow2, psui-slowtests are older.)
- spark: pstd.sh stopped at 04:56 (lead), the pass under way (old-0-4-1) ends by itself and frees the slot; no assembly-ui passes follow. Run further passes one per start, so the slot is free between them: `pstgo.sh psui-spark new "new-0" ""`-style, not chains (pstd.sh runs assembly-ui as well: give it one set or cut that part). Read `grep -E "^PST|slowest" ~/tmp/psui/pstd-old.log`.

**4. Reference manager (live2 hm1223-refdlg, FRAME-LIBRARY-DOC-VERSION): 545b6c399d on psui-tix (worktree psui-uf3), not tested or landed.** Update selected stays off when the ticked row changes nothing; an assembly's Update to latest lists and moves only what has a newer version; 10 Series at V2. Tests queued on ymini2: unit psui-mac7, /root/psui-scratch/mac7.log, ends MAC7-DONE. If green: `bash /root/psui-scratch/land-eh2.sh`, then tick the ticket. live2 was asked for the versions of the other profile libraries (ours V1, a guess).

**5. Replays.** Unit psui-tixgo builds tixapp from psui-uf3 on spark (waits for the lock) and then queues two slot tickets itself (tix 400 s, displays 450+; tix3 1200 s, 456+); log /root/psui-scratch/tixgo.log ends TIXGO-DONE; results on spark ~/tmp/psui/tix/*.txt, tix3/*.txt, `TIX-DONE` in ~/tmp/psui/tix.done, tix3.done. They cover the folder rows, ASM-MEASURE-436, CASCADE-438, RUNNER-TARGETS, TABS-VERSIONS and hm1217-flow (UIP-CLICK-PIXEL-TOL). Tick or fix with evidence. m2's differences: /root/psui-scratch/m2-diff.txt.

**6. After that:** qa's sample-3 rows when they come (before the P2s); open tickets P0, P1, P2 (`tickets.py` lists them). live2: the centerline tip squares' rim colour is still to ask (0x4d4d4d is a guess). rev591-spline-down is skasm's (SKETCH-SPLINE-END-VERTICAL).

**Cleanup when done, by exact name:** branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup, psui-tix-backup (now), psui-slow, psui-slowtests, psui-slow2, psui-slow3, psui-pipes (after 3); /tmp/psf; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,pst,pst-p1,pst-new,pst-old,perf1.data} and ~/agents/psui-spark/target (47 GB, after 3); vibe2 ~/tmp/psui/{pstbin,pst1}; ymini ~/noshape-host/agents/psui-spark (after 2); ymini2 ~/noshape-host/agents/{psui-uf3,psui-handoff}.
