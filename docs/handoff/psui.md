# psui (Part Studio UI): current state
Updated 2026-12-24 00:55 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (2026-12-24 02:15 UTC)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread (my own guess was 100k too low at 23:2x). Report only lands and blockers, at most 40 lines per command. SLOT_FIRST only for live2's sketch sessions, up to 15 min, until 12-24 05:00.

**1. Landed, nothing queued:** 5332323d 01:45 (box select, tile reach, Redo and a moved tile, the wrong "has been canceled"; the doubled dimension); cd8d323c 02:06 (a click on a part edge's lit middle takes the middle, not the hidden copy of an edge picked earlier). psui-uf3 and psui-spark hold nothing unlanded; branch psui-mid holds the 10 px commit.

**2. Held:**
- **branch psui-mid (884e2589bb): held.** Middle taken up to 10 px instead of 9 with Dimension, Coincident, Midpoint. Live's takes show 10 / 11 px with Dimension ONLY; Coincident and Midpoint only at 0, 6, 14 px, behaviours.md 55094 says more than the takes. Asked: EDGE-MIDDLE-COINCIDENT in REQUESTS.md. Nothing in the app changes for them before the answer.

**3. Open faults:**
- **edgemid t1 / t2 s208 to s283:** on the straight edge whose middle lies on the Origin, live measures to the edge's middle in space (12.248, selection EDGE), ours in the plane (11.181, two SKETCH_ENTITY). Likely: `is_origin` (scene sketch_mode.rs ~12163) takes ANY hidden external point at (0, 0) for the Origin, so the middle's hidden point reads as the Origin. Not proven; needs a test with the edge's middle on the sketch's Origin.
- **edgemid2 s98:** Midpoint tool 6 px beside the arc's middle: the app makes MIDPOINT, live holds point + edge and waits. The click order isn't the cause (feel test).
- **Flange (FLANGE-EDIT-HISTORY-ERROR, P2), prb3 read:** the wrong pick isn't bound to a point or to the first pick. In e (sketch edit only) the first pick at (-5, 8.66, 8) takes the face; in d (whole history) the 1st and 2nd take the edge, the 3rd nothing, the 4th the face; f (reorder and suppress) is all right. The point is 0.4 px off the edge, reach is 6 px, so not the reach. A stale hover is ruled out by reading: the click makes its own pick at its own place and waits for the frame when one is behind (viewport.rs click_at, frame_behind). d and e run again with pick dumps in the uf4 set below. Outputs in p3.
- **dlg3, 32 of 37:** sc17 edge- and face-preselect: 82aa634d. sc17-insert-glide-edge s8: second take asked for in REQUESTS.md. un414-inch and -radian: units changed in steps the take doesn't replay, not ours.

**uf4 replays (02:15, app v2app2 = main + 5332323d's two, WITHOUT cd8d323c), only the result lines read; outputs vibe2 ~/tmp/psui/v2uf4:**
- match: tilefast t1 and t2 (106 states each), feel-on-edges t1 (105).
- edgemid t1 and t2: 239 of 270, first difference s163, readout 10.107, live 13.729. edgemid2 t1 57 of 68 (s68 tooltip: ours has the description too), t2 60 of 68 (s98, selection live 2, ours 0).
- feel-on-edges t2: 104 of 105, s3 title live ok, ours error. tileblue t1: 100 of 102, s148 live says "None of the selected entities could be deleted.", ours nothing.
- sc17-edge- and -face-preselect-insert-ok: 10 of 16, s10 undo live true, ours false.
- userflow6 t1 and t2: stopped by my 1200 s limit at s551 and s549 of 568: no result, run again with a longer one.
- flange d and e have no live take, so no score: read their pick dumps by hand.

**4. Next, in order:** say for each uf4 miss whether app, runner or recording is wrong; the flange dumps; a test for edgemid s208 (section 3); a new app with cd8d323c for edgemid, edgemid2, userflow6; tick TILE-DRAG-MIDDLE (tilefast matches twice; tileblue s148 first) and check which tickets dlg3's 32 matches cover (UNITS-PRESSURE-SEED, DIALOG-FIELDS-1223, PICKS-1223); edgemid's readout, edgemid2 s98; live2's hm1223-autosize (records now) and its sketch sessions; open tickets, P1 first (EV1212-TOP-DROP-ROW-TOOLTIP P3 needs a second live take).

**5. vibe2's disk (86% at 23:55):** my app copy and read outputs are deleted; ~/tmp/psui/v2src (1.9 GB), v2app2 and v2uf4 go once uf4 is read. Local copies of the outputs: l3, p3.

**Open with others:** live2: hm1223-autosize (fastener sizes, records now), sc17-insert-glide-edge take 2, a dimension across another sketch's construction line, Tab after a greyed field in assembly and drawing dialogs. skasm: feel-hook s46, sketch-hover-dimension-states s10, sketch-hover-over-b s74; feel-zoom t2 s137 is fixed on main per skasm. Replays: psui zoom, on-edges, hook; skasm flange, tilted, states.

**Scripts (/root/psui-scratch):** alldiff.py `<take> <ours dir> [s]` every differing step; lo.py `<take> <from> <to> [ours dir] [keys]` live beside ours; boxes.py sketch boxes in all takes; run33.sh psui-spark in full; run36.sh the app crate; v2refresh.sh merged source to vibe2; vibe2 ~/tmp/psui/v2runs3.sh `<list> <s a take> <display> [timeout]`. Local copies of the outputs: f3 (feel3), d3 (dlg3).
