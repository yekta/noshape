# psui (Part Studio UI): current state
Updated 2026-12-25 06:20 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-25 06:20)

- **Orders (lead):** triad and midpoint land as two separate stacks, each when its tests are green; then the drawing drags, then the next tickets. spark tickets of at most 40 min, 5 apps wide. Report only a land or a
  failure; end the turn at 180k. The lead took psui-spark for landed: it isn't (drawing dimension drag, 2b190eea83 and the commit on top), so it stays until that lands.
- Runs are system units on the Macs, NOSHAPE_RB_ONLY=1, by /root/psui-scratch/mac5.sh `<host> <worktree> <tag> <clippy crates> -- <test crates>`; `<tag>.out` ends MAC5-DONE.
- **1. Triad** (worktree psui-uf3, branch psui-ctrlbox: 9ca9dc9f66, 6d67234318, 4b24ef0c5c, 2cd91b8368, ab2bfd037b; the first three commits there have landed, they drop in the rebase). Full assembly-ui tests green 06:17
  (316 passed); clippy ran after (tri5.out). Clean: rebase on main, land as a unit, tick TAKE-ASM-TRIAD-FIELD and TAKE-ASM-BOX-CTRL, matrix rows (also for the landed Ctrl box and leader cases, only the leader's line has one).
  Replays on tapp (s-q5/tapp on spark) still to come: a difference there is fixed after the land.
- **2. Midpoint rule** (worktree psui-handoff, branch psui-flange3: 0eac5cb5f8, 8eb738c896, 451b30ce93). mid5 on ymini2: full part-studio-ui, then clippy of part-studio-ui, app-core, render. The same branch holds the edge
  reach (2919974658, a434cd672b), which may land only after its replays (pd2 on spark: no take that matches now may stop): take those two out for the midpoint's land and test again if the midpoint's code leans on them.
- **3. Drawing drags** (worktree psui-spark, branch psui-dimdrag): 2b190eea83 dimension drag; on top the cutting line's end sliding along its line and staying there (new `cut_ends` on the view, `cut_line_points` in build.rs),
  its arrow dragged selects the line, a detail circle moves by its centre grip only when it's selected, its rim moves nothing. Two new tests, not compiled yet: dim6 on ymini after tri5 (model-data, drawing, scene, drawing-ui;
  clippy with ops). Replays of detail3, sectline, sectline2, sectiondrag (t1, t2) are in spark's q5.lst on dapp, which has the dimension drag only: they show where ours still differs in how views move.
  Still missing against live: a letter of the cutting line dragged moves alone (needs a place of its own per letter, and cut_line_looks takes the arrows' direction from the letters); the detail circle's centre
  pressed while it isn't selected moves nothing; the cutting line pressed in its middle selects nothing in the new takes, the parent view in drw-tools-1119 (ours): settle by a second look before changing; ops' drag has no
  way to move an end or a letter. A slanted straight line's end still moves freely (not measured).
  The dimension drag's five differing takes concern what live's reader calls an EDGE under the pointer: if capp differs at the same steps they don't count.
- **Fault, own ticket to write: a part with a Parallel mate doesn't move when dragged** (hm1224-asm-ctrlbox2 t1/t2 s23: live moves Part 2 by 47, 22.7, -6.6 mm, ours by nothing, nothing selected, no message). The test
  `a_dragged_part_with_a_parallel_mate_goes_with_the_pointer` passes, so the solver is fine and the press is at fault: it starts at (61, 1, 30) beside Mate connector 1's glyph (connector or mate overlay under the press, or a
  selection box started before the hover came).
- **spark:** q5.lst (29 lines) is played first by the slot ticket pd-sp.sh, then the pick comparison (pd2.out PD2-DONE; s-pd/ok, s-pd/diff; of the first 87 takes 15 pick differently: play those on capp and mapp). tapp and mapp
  come from apps2.sh (waiting for the cargo queue). If they weren't built when the ticket ran: `~/tmp/psui/q5.sh ~/tmp/psui/q5.lst` again (skips what is done). edgemid-move, -face and the eight drawing takes were copied
  there by hand (a sync of that worktree removes them until it is rebased).
- **TAKES-1225-SELECT:** the click after a sketch selection box. The recordings disagree and seem to go by how long the box was held (over about 2.45 s mostly keeps the selection, up to 1.8 s always clears). Asked of live2
  in the relay (12-25 06:07): boxes held 0.3 to 1.5 s. Change nothing before both takes.
- **BOM panel:** nothing left for me; design's change on main does what live does, design checks the hovered-row case.
- **Then:** second take of the hole table; spark's uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112, not looked at);
  BSURF-ONE-U-ONE-V, PICKS-1223, DIALOG-FIELDS-1223, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15, TAKE-DRW-LEADER-SELECT s68, edgemid2 t2 s108, FLANGE-EDIT-HISTORY-ERROR (comes with the edge reach). When done with
  them, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, mapp and s-* on spark by name.
