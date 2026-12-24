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

## NOW (2026-12-23 23:53 UTC)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread (my own guess was 100k too low at 23:2x). Report only lands and blockers, at most 40 lines per command. SLOT_FIRST only for live2's sketch sessions, up to 15 min, until 12-24 05:00.

**1. Queued on vibe2, not on main yet at 23:5x:** bfac2fe4a0 (psui-spark, 4 commits): Midpoint on a part's arc edge, Midpoint's third point, Auto-size, the replay runner's --all. On main: tick UIP-ALL-NEEDS-RECORDING (evidence: test_app_stop.py fails without it).

**2. Committed, NOT queued (both for the 17:00 release, not the 05:00 cut):**
- **psui-uf3, three commits, top 74317d1ab4.** run40.sh ymini2 (started 23:5x, scene and part-studio-ui in full, run40.log) tests all three; green: land-tix.sh. run35 (the tile test alone) passed.
  - 4b998ed449: box select leaves hidden copies of model geometry, a tile's reach from the drawn pixel, Redo and a moved tile, the wrong "has been canceled" notice.
  - 9838ffd976: a dimension from a point to a part's straight edge, label across the edge, read DOUBLE (18.036, live 9.018: hm1223-edgemid s315): the edge's hidden copy counted as a construction line. In v0.4.111 too, so no P0 for the cut.
  - 74317d1ab4: Dimension, Coincident and Midpoint take a part edge's middle up to 10 px along it (live: 10 yes, 11 no, arc and line; ours 9).
- **psui-spark, af4bc500a6** on top of the queued four: a fastener inserted on a preselected hole leaves nothing selected. Now 62f1a5f86d: run39 (run39.log) failed only its new test, whose starting expectation was wrong (an edge clicked also selects its instance); corrected, app code unchanged. run41 (assembly-ui in full, ymini, run41.log) reruns it; run39's part-studio-ui half was still going at 00:05. Both green: land psui-spark. run39 also shows one compiler warning in part-studio-ui's lib test: remove it before landing.

**3. Open faults found in the replays (app v2app2, built 22:45, without section 2):**
- **edgemid t1 / t2 (long3, read; host load 80, both takes alike):** besides the two fixes above, s208 to s283: on the straight edge whose middle lies on the Origin, live measures the edge's own middle (selection EDGE of Part 1, 12.248), ours an in-plane sketch point (two SKETCH_ENTITY, 11.181). The dimension's value is the same, only the readout and selection differ. On the arc's middle ours is right. Cause not found; the sketch Origin winning is unlikely (its reach is 5.5 px, this happens at 9 px too). Look at sketch_measure_key's `linked` and external_entity's reuse. /root/psui-scratch/em.py `<take> <ours dir> 0.27536` prints live beside ours per pixel distance; outputs in l3.
- **edgemid2 s98:** Midpoint tool 6 px beside the arc's middle: the app makes MIDPOINT, live holds point + edge and waits. The click order isn't the cause (feel test).
- **Flange (FLANGE-EDIT-HISTORY-ERROR, P2), prb3 read:** the wrong pick isn't bound to a point or to the first pick. In e (sketch edit only) the first pick at (-5, 8.66, 8) takes the face; in d (whole history) the 1st and 2nd take the edge, the 3rd nothing, the 4th the face; f (reorder and suppress) is all right. The point is 0.4 px off the edge, reach is 6 px, so not the reach. INFERENCE, not proven: the hover is still that of a place the pointer crossed (the bore: nothing; the plate: the face), 450 ms after the move, on a loaded host. Next: run e again on a quiet host, and check whether a click waits for a hover pick that is still pending (viewport.rs, frame_cache and the paused pre-highlight). If a click can take a stale hover, that is P1 for users with slow frames. Outputs in p3.
- **dlg3, 32 of 37:** sc17 edge- and face-preselect: af4bc500a6. sc17-insert-glide-edge s8: second take asked for in REQUESTS.md. un414-inch and -radian: units changed in steps the take doesn't replay, not ours.

**4. Next, in order:** run40 -> land psui-uf3; run39 -> land psui-spark; the flange's stale hover; a new app with section 2 on vibe2, replay tilefast, tileblue, on-edges, userflow6, edgemid, edgemid2 and sc17 preselect, then tick TILE-DRAG-MIDDLE and check which tickets dlg3's 32 matches cover (UNITS-PRESSURE-SEED, DIALOG-FIELDS-1223, PICKS-1223); edgemid's readout, edgemid2 s98; live2's hm1223-autosize (records now) and its sketch sessions; open tickets, P1 first (EV1212-TOP-DROP-ROW-TOOLTIP P3 needs a second live take).

**5. vibe2's disk (86% at 23:55):** my app copy and read outputs are deleted; only ~/tmp/psui/v2src (1.9 GB) is left, for the next app build. Local copies of the outputs: l3, p3.

**Open with others:** live2: hm1223-autosize (fastener sizes, records now), sc17-insert-glide-edge take 2, a dimension across another sketch's construction line, Tab after a greyed field in assembly and drawing dialogs. skasm: feel-hook s46, sketch-hover-dimension-states s10, sketch-hover-over-b s74; feel-zoom t2 s137 is fixed on main per skasm. Replays: psui zoom, on-edges, hook; skasm flange, tilted, states.

**Scripts (/root/psui-scratch):** alldiff.py `<take> <ours dir> [s]` every differing step; lo.py `<take> <from> <to> [ours dir] [keys]` live beside ours; boxes.py sketch boxes in all takes; run33.sh psui-spark in full; run36.sh the app crate; v2refresh.sh merged source to vibe2; vibe2 ~/tmp/psui/v2runs3.sh `<list> <s a take> <display> [timeout]`. Local copies of the outputs: f3 (feel3), d3 (dlg3).
