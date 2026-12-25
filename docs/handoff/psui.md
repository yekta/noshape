# psui (Part Studio UI): current state
Updated 2026-12-25 07:10 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-25 07:10)

- **Orders (lead):** triad and midpoint land as two separate stacks, each when its tests are green; then the drawing drags, then the next tickets. spark tickets of at most 40 min, 5 apps wide. Report only a land or a
  failure; end the turn at 180k. The lead took psui-spark for landed: it isn't (drawing dimension drag, 2b190eea83 and the commit on top), so it stays until that lands.
- Runs are system units on the Macs, NOSHAPE_RB_ONLY=1, by /root/psui-scratch/mac5.sh `<host> <worktree> <tag> <clippy crates> -- <test crates>`; `<tag>.out` ends MAC5-DONE.
- **1. Triad: QUEUED 06:52 as 4e352e2c** (branch psui-ctrlbox in psui-uf3). After it lands: tick TAKE-ASM-TRIAD-FIELD (only if the replays below match) and TAKE-ASM-BOX-CTRL, matrix rows (also for the landed Ctrl box and
  leader cases). First replays: triad4 t1 matches; triad3 s54, triad5 s13, triaddrag s88 differ because live's recorder pressed where a ring stood before it was turned and ours followed the ring. New rewrite `triad_as_live`
  in run.py (ours goes to live's pixels; commit on psui-flushdrag, not landed); q6.lst on spark plays 18 triad takes with it (app tappx = tapp; q6.out Q5-DONE, s-q5/tappx).
- **2. Midpoint rule without the edge reach**: full part-studio-ui tests (1425) and clippy green on ymini2; land.sh runs from psui-handoff, branch psui-midedge (unit psui-land-mid, /root/psui-scratch/land-mid.log).
  Replays on mapp (which has the reach too): edgemid-move t1, t2 match; edgemid-face t1, t2 differ from s109 only because live's reader calls an edge's midpoint EDGE and ours POINT of EDGE: every click takes the middle where live's
  does, but one (s173, a jump to 8 px inside: live the middle, ours the face; 6 px inside is the face in both). To do in run.py: a Part Studio POINT "of EDGE" compares as EDGE. capp plays the same takes (q6.lst) to compare.
  **Real fault, next fix:** Midpoint with a sketch point picked first, then a model edge's middle point: live makes nothing and keeps both picked, ours makes MIDPOINT (hm1224-edgemidp t2 s73; behaviours.md ~55096). Not from this change by its diff; capp will tell.
  edgemid2 t2 s108 (2 picked in live, 0 in ours) not looked at. The reach (psui-flange3: 2919974658, a434cd672b) waits for pd2's replays.
- **3. Drawing drags** (worktree psui-spark, branch psui-dimdrag): 2b190eea83 dimension drag (lead: queue it when its replays match, then remove psui-spark and its copies; the commit on top needs a worktree first); on top the cutting line's end sliding along its line and staying there (new `cut_ends` on the view, `cut_line_points` in build.rs),
  its arrow dragged selects the line, a detail circle moves by its centre grip only when it's selected, its rim moves nothing. Two new tests, not compiled yet: dim6 on ymini (builds since 07:09) (model-data, drawing, scene, drawing-ui;
  clippy with ops). Replays of detail3, sectline, sectline2, sectiondrag (t1, t2) are in spark's q5.lst on dapp, which has the dimension drag only: they show where ours still differs in how views move.
  Still missing against live: a letter of the cutting line dragged moves alone (needs a place of its own per letter, and cut_line_looks takes the arrows' direction from the letters); the detail circle's centre
  pressed while it isn't selected moves nothing; the cutting line pressed in its middle selects nothing in the new takes, the parent view in drw-tools-1119 (ours): settle by a second look before changing; ops' drag has no
  way to move an end or a letter. A slanted straight line's end still moves freely (not measured).
  The dimension drag's five differing takes concern what live's reader calls an EDGE under the pointer: if capp differs at the same steps they don't count.
- **TAKE-ASM-FLUSH-PARALLEL-DRAG** (docs/TICKETS.md): a part with a Parallel mate isn't dragged at hm1224-asm-ctrlbox2 s23. The press lies where Part 2's top is flush with the fixed Part 1's; guess: ours takes the fixed one.
  Test `a_part_mated_flush_in_a_fixed_parts_face_is_dragged_from_there` (branch psui-flushdrag in psui-uf3, on top of the queued triad and run.py's commit) builds on ymini2 (unit psui-flush, flush.log): if it passes, the guess is wrong.
- **spark:** dapp's sectline t1, t2 ended with "no result (exit 0)" after 600 s: see why (log ends in "score:"), play again; pd-sp's ticket ends 07:20 at the latest, what is left of q5.lst goes again as its own ticket. q5.lst (29 lines) is played first by the slot ticket pd-sp.sh, then the pick comparison (pd2.out PD2-DONE; s-pd/ok, s-pd/diff; of the first 87 takes 15 pick differently: play those on capp and mapp). tapp and mapp
  are built (06:25). If they weren't built when the ticket ran: `~/tmp/psui/q5.sh ~/tmp/psui/q5.lst` again (skips what is done). edgemid-move, -face and the eight drawing takes were copied
  there by hand (a sync of that worktree removes them until it is rebased).
- **TAKES-1225-SELECT:** the click after a sketch selection box. The recordings disagree and seem to go by how long the box was held (over about 2.45 s mostly keeps the selection, up to 1.8 s always clears). Asked of live2
  in the relay (12-25 06:07): boxes held 0.3 to 1.5 s. Change nothing before both takes.
- **BOM panel:** nothing left for me; design's change on main does what live does, design checks the hovered-row case.
- **Then:** second take of the hole table; spark's uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112, not looked at);
  BSURF-ONE-U-ONE-V, PICKS-1223, DIALOG-FIELDS-1223, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15, TAKE-DRW-LEADER-SELECT s68, edgemid2 t2 s108, FLANGE-EDIT-HISTORY-ERROR (comes with the edge reach). When done with
  them, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, mapp and s-* on spark by name.
