# psui (Part Studio UI): current state
Updated 2026-12-23 02:12 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (2026-12-23 02:12 UTC)

**1. NEXT, from the lead (02:1x): the land check's noshape_part_studio_ui tests take 10+ min on vibe2, nearly all Mesa software rendering (llvmpipe).** It speeds up everyone's lands.
Seen 02:00-02:11 on skasm's batch: each test shard uses 3-5 cores in llvmpipe threads, load 50. compare_graphics.rs:127 a_compared_side_regenerates_with_its_document and :156 a_selected_compare_row_lights_its_features_faces headed two shards of ~480 s,
but a shard is a whole `--exact` list, so the slow test may be another in it. LP_NUM_THREADS isn't set in tools/tiers/par-test.py, so each shard starts 16 raster threads on a 16-core host. To do:
- (1) time the crate's tests one by one (on spark, or on vibe2 only at load < 16) and list the ten slowest;
- (2) find why they render that long: a redraw loop that never settles, a full-size viewport where a small one would do, or a wait on the GPU lock;
- (3) compare LP_NUM_THREADS unset, 2 and 4 for the whole crate at the same shard count;
- (4) fix what I find without removing or weakening a check. A redraw loop that also happens in the app is a P0: tell the lead at once. Report before/after minutes for the crate.
Known: `--lib -- reopened tag refill feel dialogs` = 186 tests in 402 s on spark, 5 cores used (02:12).

**2. Batch 3** (branch psui-next3, worktree psui-spark, tip c9914a75f5): NOT queued. `bash /root/psui-scratch/land-b3.sh` (background) only when a NEW core-* batch is in check in new lines of vibe2 ~/land/daemon.log (at 02:10 core-folds:64f27da6 and core-ftool:f692f728 were in ~/land/pending).
If core's fix isn't in check by 03:30, ask the lead before queuing. The stopped 867cef91 will show as FAILED: expected, don't requeue it; if it comes back to the front by itself, tell the lead. Never stop a batch already in its check.
When it's on main: in psui-handoff `python3 /root/psui-scratch/b3-ticks.py <main sha>`, land the docs, tell qa overlap-two-parts-menu-rows and rp517-chip-x are fixed.

**3. My tickets, code in psui-uf3** (branch psui-tix, one WIP commit d2cb9c4ca7 on 164dcacb; split into separate commits before landing with land-eh2.sh). `/root/psui-scratch/tix2.sh` builds the app to spark ~/tmp/psui/tixapp and runs the tests (log tix2.log; started 02:10; a compaction may cut it off):
- Tag refill (tg166-tag-reedit s42): a pick clicked off and on in a reopened Tag moves on to the next field, wherever the keyboard is.
- Version Properties lists Description. run.py: views within the last digit are one view.
- Centerline end grips (DRW-CENTERLINE-END-GRIPS ~578 = FEEL-DRW-CENTERLINE-GRIPS ~2957, tick both): tips and discs drag as live; op action attach_centerline; docs/AGENT_API.md must be regenerated (tix2.sh copies it to /root/psui-scratch/AGENT_API.md). The tip square's rim colour 0x4d4d4d is a guess: ask live2.
- DIA-ARROW-NEAR-RIM: a radial dimension's arrows go inside when its leader has no room.
- Hole (hole452-chain-metric s50, -chain-inch s56): a level picked anew keeps the deeper levels the new branch still has (`hole_tables::repicked_path`).
- Mass Override (mp413-override-mass s23): the behaviour was right, only the state reader missed the open box's text and focus.
- Replicate's / pattern's row related while a copy is picked or in the open scope (rp517-features-two s9, -repick-removes s12, -copy-row-tip s17); it is now drawn too, not only reported.
- View labels hang under the view's frame, 5 % of its longer side out, at least 0.68 in high (`frame_gap`; vp136-scale-ratio, drw-view-properties-scale-typed). Not yet compiled; run the drawing tests, and the exchange suite's label positions.
Then: matrix rows with their takes; the replay ticket `ssh spark 'nohup setsid bash -c "~/bin/slot bash ~/tmp/psui/tix.sh" > ~/tmp/psui/tix.wait 2>&1 < /dev/null &'` once tixapp is there (33 takes, results ~/tmp/psui/tix/*.txt).

**4. Replays:** m1 is done, 34 of 41 match; its real differences are fixed above, the rest are the reader's (drw-dimension-text-above-below s9, drw-vprops-orientation-top-ok s4, frame-feature-menu-update-linked s5: live lists no fields in the Update dialog, ours two). m2 is running
(25 of 40 done at 02:11, one difference: drw-chooser-config-caret s5, its list row "audit 1990" isn't in our document). Tick with evidence: EV1212-FOLDER-ROLLBACK-UNPACK-RENAME, BRIDGING-CURVE-PICKS (cv50), DRW-INSERT-VIEW-DOC-PICKER (tm446), ASM-MEASURE-436 (verify).
Still open after that: UIP-CLICK-PIXEL-TOL, DEPTH-0157-HOLE, DEPTH-2021-PSUI, CASCADE-438, TABS-VERSIONS-378-381, TAG-FIRST-FIELD, DRW-VIEW-SCALE-ON-OK, RUNNER-TARGETS-356-413 (all in tix), SKETCH-PARALLEL-OTHER-SKETCH-WAKE (m2), FEEL-NAV-INERTIA; metal parked. 30 tickets were ticked in 5c7645457c.

**5. qa's sample-3** rows go ahead of the P2s when they come. **live2's open answers:** FOLDER-EXPAND-HOVER, MEASURE-ESC-THREE-FACES, DRW-REFCARD (a)(b), hm1222-matetips2, EXTEND-PICKED-LINE-COLOUR, DIM-INSIDE-LOOP, matrix row 721.

**6. Clean up when all has landed:** worktree psui-spark; branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,tixapp} by exact name (b2app after m2, tixapp after tix); ymini2 ~/noshape-host/agents/psui-uf3.
