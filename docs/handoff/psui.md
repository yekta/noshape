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

## NOW (2026-12-23 06:59 UTC; read this section first)

**1. In the land queue (vibe2), in this order:**
- bf76cf72 hover fix (psui-hover), being checked since 06:15 in slot 1 with skasm-land and skasm-letter. Proof on ymini (mini4.log): passes with the fix, lights another edge without it. The old test hung because its loop never called `deliver_frames`.
- 78fdb90b (worktree psui-uf3, 5 commits): letter edge menu; view cube takes the pointer 1.5 px higher, CORNER_HIT 0.41 (16 of 16 recorded clicks, 14 before); frame library versions (V2, 40 Series V3, AISC profiles V6) and the comparer reading live's Reference manager from `panels`; runner: an assembly's `world` drag may start above the canvas, a tab dropped where live's recorder released it. Part Studio, assembly, app-core, render green on ymini2.
- psui-fast (worktree psui-spark, 3 commits on top of bf76cf72: shared pipelines, par-test shards, tests that draw less): in land.sh's precheck, unit psui-landfast, log /root/psui-scratch/land-fast.log (ends LANDSH-EXIT). If the hover fix fails, this fails with it.

**2. Slow land tests: measured.** Part Studio's tests on spark 253 s (before 712-777 s), CPU 1688 s (5080-5970), peak 4.0 GB, 1388 pass; assembly 49 s, 303 pass. vibe2 with 8 at once: peak 5.3 GB (474 s at load 80: no timing). More GPU-lock holders don't help: threads of one process share one queue (30 frames each: 1 thread 4.5 s, 2 9.1, 4 18; 4 processes 5.1). The lead has these numbers (06:43). After it lands: read the land check's own minutes on vibe2 and report them.

**3. spark tickets.** `tix3` (20 takes) and `tix` (68) are first in the slot's queue, none started at 06:59; results ~/tmp/psui/tix/*.txt, tix3/*.txt, *.done (tixapp = main + db017e11a2, so without item 1's commits). They decide ASM-MEASURE-436 (P1), UIP-CLICK-PIXEL-TOL (P1, hm1217-flow), DEPTH-2021, CASCADE-438, the EV1212 folder rows, TABS-VERSIONS, TAG-*, DEPTH-0157, DRW-DIMENSION-PALETTE, skdim18, and DRW-CENTERLINE-END-GRIPS / FEEL-DRW-CENTERLINE-GRIPS (drw-centerline takes).
- Once item 1 is on main, a second small ticket with a new app: frame-feature-menu-update-linked (then tick FRAME-LIBRARY-DOC-VERSION), if356-cube-right, if358-cube-corner, if358-cube-edge-top-front, if358-asm-box-lr-all, if358-asm-box-rl-cross (RUNNER-TARGETS-356-413), tab378-move-drag-undo, hm1217-tdel-dt-n1--t1.

**4. live2 is recording for me** (answers come in the relay as "live2→psui"): hm1217-tdel-dt s92 at (19.31, 5.56): JFB is probably the bottom line of the text's box (y = 5), not a letter edge; don't code it before the answer. The centerline end squares' rim colour (ours #4d4d4d is a guess).

**5. After that:** qa's sample-3 rows when they come (before the P2s); open tickets P0, P1, P2 (`tickets.py` lists them). TAB-DRAG-DROP-SLOT ticked. rev591-spline-down is skasm's.

**Cleanup when done, by exact name:** branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup, psui-tix-backup (now), psui-slow, psui-slowtests, psui-slow2, psui-slow3, psui-pipes (after 3); /tmp/psf; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,pst,pst-p1,pst-new,pst-old,perf1.data} and ~/agents/psui-spark/target (47 GB, after 3); vibe2 ~/tmp/psui/{pstbin,pst1}; ymini ~/noshape-host/agents/psui-spark (after 2); ymini2 ~/noshape-host/agents/{psui-uf3,psui-handoff}.
