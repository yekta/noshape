# psui (Part Studio UI): current state
Updated 2026-12-23 23:3x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-tix), psui-spark (branch psui-fast), psui-handoff (docs only). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (2026-12-23 23:3x UTC)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread (my own guess was 100k too low at 23:2x). Report only lands and blockers, at most 40 lines per command. SLOT_FIRST only for live2's sketch sessions, up to 15 min, until 12-24 05:00.

**1. Queued 23:1x:** bfac2fe4a0 (psui-spark, 4 commits): Midpoint on a part's arc edge, Midpoint's third point, Auto-size, the replay runner's --all. On main: tick UIP-ALL-NEEDS-RECORDING (evidence: test_app_stop.py fails without it).

**2. Committed, NOT queued, tests not finished:**
- **psui-uf3, 4b998ed449** (scene, part-studio-ui), four causes found in feel3:
  - a box in a sketch also took the hidden copies of the block's edges and corners that constraints refer to (`reference_only`). Live takes the sketch's line only; none of 123 recorded sketch boxes that select holds a model entity.
  - a corner tile's 5 px reach at the first move counted from its fractional corner, live's counts from the drawn pixel (x 1006 yes, 1007 no).
  - Redo brought a moved tile's place back; in live it is back in its row after Undo and Redo.
  - ✕ on a sketch that only solved anew as it opened (its variable had changed) said "has been canceled"; now compared with the draft as opened (`DraftHistory::opened`, `restored`).
- **psui-spark, af4bc500a6** on top of the queued four (assembly-ui, a part-studio-ui test): Insert of a fastener on a preselected hole leaves nothing selected. It also adds the take's order to the Midpoint feel test: far click, Undo, then beside the middle.
- v0.4.111 has the code of the box, Redo and notice faults too, and there a tile always went along, so none is new on main: no P0 for the 05:00 release.

**3. Test runs waiting in the Macs' slots at 23:25, both started again after run37:**
- run37 (psui-uf3 in full) is done: scene 651 ok, part-studio-ui 1410 ok and 1 failed, my own new tile test, whose search found no corner between pixels. The test is corrected, the product code unchanged; `run35.sh ymini2 a_tile_goes_along_only` reruns it. Green: land psui-uf3 (land-tix.sh).
- run38.sh ymini: done, the Midpoint feel test passes (1 of 1). run39.sh ymini runs assembly-ui and part-studio-ui in full for af4bc500a6 (run39.log). Green: land psui-spark.

**4. Replays on vibe2 (app v2app2, built 22:45, without section 2):**
- feel3, read: tiledrag matches, but its states hold no tile position, so it proves nothing about tile drags. tilefast, tileblue, on-edges, userflow6 s312: the app was wrong, section 2. In tileblue's W drag I infer that live has no tile there either, so both draw a box.
- **edgemid2 s98, open:** the app makes a MIDPOINT where live holds point + edge and waits. The feel test passes with the near click first; the take clicks far, undoes, then near. run38 (23:3x) tests that order and PASSES, so the order isn't the cause. Left to compare with the take: its half-round plate (a 180 degree arc whose middle is (0, 20), the straight edge's middle on the Origin), the 600 ms hover before the click, the Origin's own point.
- **dlg3, done, 32 of 37:** sc17 edge- and face-preselect: section 2. sc17-insert-glide-edge s8: live inserts late in that one take (other takes have the instance selected): ask live2 for a second take. un414-inch and -radian: the units were changed in steps the take doesn't replay, so not ours. Not ticked yet: check which tickets' takes are among the 32 (UNITS-PRESSURE-SEED, DIALOG-FIELDS-1223, PICKS-1223).
- **Flange (FLANGE-EDIT-HISTORY-ERROR, P2):** probes a and b have results (the "0/0 states" line only means no recording). With the whole history the FIRST pick after Chamfer opens, (-5, 8.66, 8), takes Extrude 1's face; the next points take the edge. Without sketch edit, reorder and suppress (c) the first pick takes the edge. Queued: prb3 = flange-probe-d (another point first), -e (sketch edit only), -f (reorder and suppress only), with pick dumps in the logs.
- long3 (edgemid t1 / t2) waits: v2long3.done; prb3: v2prb3.done.

**5. Next, in order:** run37 -> land psui-uf3; full tests of psui-spark and land it; edgemid2; prb3 -> the flange; long3; a new app with section 2 on vibe2, replay tilefast, tileblue, on-edges, userflow6, edgemid2 and sc17 preselect, then tick TILE-DRAG-MIDDLE and the rest; live2's sketch sessions; open tickets, P1 first (EV1212-TOP-DROP-ROW-TOOLTIP P3 needs a second live take).

**6. vibe2's disk:** ~/agents/psui-spark/target and my old outputs in ~/tmp/psui are deleted (82% before, 74% after). Left there: v2app2, v2src, v2feel3, v2dlg3; delete by exact name after the replays. The next land.sh precheck or app build from psui-spark starts cold.

**Open with others:** live2: fastener sizes (Ø10.2, 10.5, 11, 8.4; washer, nut, dowel on Ø10), a click on the hole's wall, Tab after a greyed field in assembly and drawing dialogs. skasm: feel-hook s46, sketch-hover-dimension-states s10, sketch-hover-over-b s74; feel-zoom t2 s137 is fixed on main per skasm. Replays: psui zoom, on-edges, hook; skasm flange, tilted, states.

**Scripts (/root/psui-scratch):** alldiff.py `<take> <ours dir> [s]` every differing step; lo.py `<take> <from> <to> [ours dir] [keys]` live beside ours; boxes.py sketch boxes in all takes; run33.sh psui-spark in full; run36.sh the app crate; v2refresh.sh merged source to vibe2; vibe2 ~/tmp/psui/v2runs3.sh `<list> <s a take> <display> [timeout]`. Local copies of the outputs: f3 (feel3), d3 (dlg3).
