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

## NOW (2026-12-23 05:52 UTC; read this section first)

**1. Hover fix: branch psui-hover (f7e9a3ab2a), one commit, lands on its own; NOT LANDED.** Its test's own loop hung twice (this branch's `Pointer::frame` asks for a frame each time, so one was always in flight); the loop now only delivers. Unit of proof: /root/psui-scratch/mini3.sh runs on ymini (log mini3.log, ends MINI3-DONE): both tests ok, then after NOFIX the new one must FAIL. Then `git checkout psui-hover` in psui-handoff, touch -c, land.sh. The other 416 hover/feel tests, app-core and render passed with the fix (mini1).

**2. GPU lock (answered from the code).** `gpu_lock()` (crates/ops/src/doc.rs) is a static, one per PROCESS: each shard has its own, 4 shards draw 4 at once, nothing waits across shards. In one process all renderers share one device and its one queue, so more holders inside a process should still take turns (not measured: share_probe does it); another process has its own device. So the change is more shards, not more holders; a real GPU keeps 4.
- Old code: 7.4 of spark's 10 cores busy (5756 CPU s in 775 s), so more at once gives ~600 s at best. New code: 4.1 cores, there it helps. The new code's old timings (633 s, 712 s at 8 shards) had other jobs beside them: don't use them.
- **Branch psui-fast (a706cbad42, worktree psui-spark; WIP, NOT compiled as a whole)** = the hover commit (older test: rebase onto main once it lands) + slow tests (frames only when something changed) + shared pipelines and shader (a second renderer on the Mac: 1-2 ms; main's not measured) + par-test.py: on Linux up to 8 at a time (cores / 2), twice as many shards, LP_NUM_THREADS = cores / jobs + the longest tests: the two *_crops tests (102 s, 35 s) drew a whole frame with a new renderer per crop and threw it away unless NOSHAPE_HOVER_MATRIX_DUMP is set, no check read it: now drawn only then (moves, clicks and settling stay); the vertex reach test (119 s, ~1000 pointer moves) and the feature list matrix (89 s, a fresh Part Studio per row and scale) are four tests each, same rows and checks.
- Other slow ones compare whole pictures for real (sk_hovering_whats_selected 45 s, combined_hover_in_extrude 41 s): a renderer and a 4x frame per crop; the shared pipelines should help.
- Running: /root/psui-scratch/fast2.sh on **vibe2** (log fast2.log, FAST-DONE): waits for bool's build slot; probe (threads against processes), then the crate as `new-2-16x8`. The three split test files were copied into its tree. Unit probe-spark.log: renderer cost on spark, new then main's (waits for spark's lock).
- Before landing: drop crates/render/examples/share_probe.rs; memory at 8 at a time on vibe2 (30 GB; 4 took 5.7 GB); the whole crate and assembly-ui green; one commit each for tests, pipelines, par-test. Before/after minutes to the lead.

**3. psui-tix (worktree psui-uf3).**
- db017e11a2 Reference manager: QUEUED to land 05:12 (7 Mac tests green). **live2 has answered FRAME-LIBRARY-VERSIONS: the frame libraries are all V2, except 40 Series V3 and AISC profiles V6.** The queued commit has 10 Series V2 and the others V1: a follow-up in crates/ops/src/workspace_update.rs `library_documents` and its test; then tick FRAME-LIBRARY-DOC-VERSION. qa (12-23): its take frame-feature-menu-update-linked (recorded again, on main) still differs at step 5: live keeps the panel's text under `panels` with an empty `dialog`, ours puts title and rows in `dialog`; the runner has to compare the two.
- 4ea06732a4 a text right-clicked beside a letter's straight edge has Align view (hm1217-tdel-dt s74): tests run on ymini2 (align.log). Open: s92 at (19.31, 5.56) has it too, 9.3 px from any straight edge; ask live2 which edge lights there.
- 103d6621e7 WIP the view cube's hit area 1.5 px higher and CORNER_HIT 0.41: fitted on 16 recorded clicks (all right, ours missed 2), hover map 733 of 831 cells (700). NOT compiled or tested: render `cube_hover_map`, app-core `view_cube`. isometric_corner_and_rotations: its Top point moved from 12 to 14.5 px. Also a hidden cube face is clicked where Trimetric has it (if356-cube-right). Scorer: /root/psui-scratch/cubehit.

**4. spark tickets.** tixapp built 05:18 (main + db017e11a2's code). `tix` (68 takes) and `tix3` (20) are queued in the slot, not started at 05:48; results ~/tmp/psui/tix/*.txt, tix3/*.txt, *.done. They decide ASM-MEASURE-436 (P1; -instance-row's click order is in the code already), UIP-CLICK-PIXEL-TOL (P1, hm1217-flow), DEPTH-2021 (sec456's base click has a fix and a test), CASCADE-438, the EV1212 folder rows, TABS-VERSIONS, TAG-*, DEPTH-0157, DRW-DIMENSION-PALETTE (MAX/MIN is fixed). hm1219-boxhist s171 isn't ours to fix: live differs between its own takes (14 of 20 as ours). RUNNER-TARGETS left: if356 and if358-cube-* (item 3), if358-asm-box-* (live's box starts above the canvas: the runner refuses it).
- The Xvfb :5976 to :5981 on spark are skasm's.

**5. The 13 commits:** on main, matrix rows too (dcfdf06034). Tick DRW-CENTERLINE-END-GRIPS and FEEL-DRW-CENTERLINE-GRIPS with the drw-centerline takes in `tix`.

**6. After that:** qa's sample-3 rows when they come (before the P2s); open tickets P0, P1, P2 (`tickets.py` lists them). live2: the centerline tip squares' rim colour is still to ask (0x4d4d4d is a guess). rev591-spline-down is skasm's (SKETCH-SPLINE-END-VERTICAL).

**Cleanup when done, by exact name:** branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup, psui-tix-backup (now), psui-slow, psui-slowtests, psui-slow2, psui-slow3, psui-pipes (after 3); /tmp/psf; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,pst,pst-p1,pst-new,pst-old,perf1.data} and ~/agents/psui-spark/target (47 GB, after 3); vibe2 ~/tmp/psui/{pstbin,pst1}; ymini ~/noshape-host/agents/psui-spark (after 2); ymini2 ~/noshape-host/agents/{psui-uf3,psui-handoff}.
