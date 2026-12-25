# psui (Part Studio UI): current state
Updated 2026-12-25 06:08 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-25 06:08)

- **Orders (lead):** triad and midpoint land as two separate stacks, each as soon as its tests and replays are green; then the drawing dimension drag, then the next tickets. spark tickets of at most 40 min, 5 apps
  wide. Report only a land or a failure; end the turn at 180k.
- **1. Triad** (worktree psui-uf3, branch psui-ctrlbox: 9ca9dc9f66, 6d67234318, 4b24ef0c5c, 2cd91b8368, ab2bfd037b; the first three commits there have landed, they drop in the rebase). Found: a click on the triad comes
  as ToolDown + ToolUp of a drag that never started, not as a Click, so the refocus belongs in ToolUp (ab2bfd037b). triad3 s11 and triad5 s13 were the test's: live's recorder aims from where the triad stood before the
  first drag, `dpx` holds that drag's move; ours' scripts now have `ours_from` / `ours_on` (same commit). triad4 t2 s94: t1 matches, live differs between takes.
  Queued on ymini: tri3-t.log (tests named triad), tri4.sh (full assembly-ui, clippy; tri4.out, TRI4-DONE), both in /root/psui-scratch; bool's p46/mac.sh held that Mac at 06:08.
  Green: rebase, land as a unit, tick TAKE-ASM-TRIAD-FIELD and TAKE-ASM-BOX-CTRL, matrix rows (also for the landed Ctrl box and leader cases, only the leader's line has one).
- **New fault, own ticket to write: a part with a Parallel mate doesn't move when dragged** (hm1224-asm-ctrlbox2 t1/t2 s23; I called it rounding before, wrong: live moves Part 2 by 47, 22.7, -6.6 mm, ours by nothing, nothing
  selected, no message). Test `a_dragged_part_with_a_parallel_mate_goes_with_the_pointer` (in ab2bfd037b, first run in tri4). If it passes, the solver is fine and the press is at fault: the drag starts at (61, 1, 30) beside Mate connector 1's
  glyph (connector or mate overlay under the press, or a selection box started before the hover came). If it fails and the fix takes long, take the test out of the triad stack and land that first.
- **2. Midpoint rule and edge reach** (worktree psui-handoff, branch psui-flange3: 2919974658, a434cd672b, 0eac5cb5f8, 8eb738c896, and the matrix test on top). The three red hover_matrix cells jumped onto the middle; they
  come onto it by `approach` now, as their comment says. Queued on ymini2: mid3-t.log (full part-studio-ui), then mid3-c.log (clippy part-studio-ui, app-core, render). If the reach's replays take long, land the midpoint apart from it.
- **spark:** apps2.sh builds tapp (psui-uf3) and mapp (psui-handoff), waiting for the cargo queue (apps2.out, APPS2-DONE; <app>-build.log). The slot ticket of pd2.sh (second in line) plays q5.lst first (q5.sh: triad on tapp,
  edgemid on mapp, four drawing takes on capp; s-q5/<app>/<take>.txt), then the pick comparison with the time left (pd2.out PD2-DONE; s-pd/ok, s-pd/diff; of the first 87 takes 15 pick differently somewhere: play those on
  capp and mapp, none that matches now may stop). If the apps weren't built when the ticket ran: `~/tmp/psui/q5.sh ~/tmp/psui/q5.lst` again (skips what is done). edgemid-move and -face were copied there by hand
  (a sync of psui-handoff removes them until it is rebased).
- **3. Drawing dimension drag** (branch psui-dimdrag, 2b190eea83, worktree psui-spark). 8 of 13 takes match. The other five differ in what live's reader calls an EDGE under the pointer (a hover): if capp differs at the same steps
  they don't count; then rebase, full drawing-ui, drawing, scene tests, land; matrix row.
- **TAKES-1225-SELECT:** the click after a sketch selection box. The recordings disagree with each other and seem to go by how long the box was held (over about 2.45 s mostly keeps the selection, up to 1.8 s always clears), so
  BoxClick in sketch_mode.rs (window keeps, crossing drops what it added) may only fit the recorder's slow boxes. Asked of live2 in the relay (12-25 06:07): boxes held 0.3 to 1.5 s. Change nothing before both takes.
- **BOM panel:** answered (live lights nothing until the mouse moves), sent to design; design's change on main does that. Done.
- **Then:** detail view drag (two takes now, behaviours.md), section view drag (two takes); second takes of section line ends and hole table; spark's uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue;
  qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112, not looked at); BSURF-ONE-U-ONE-V, PICKS-1223, DIALOG-FIELDS-1223, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15, TAKE-DRW-LEADER-SELECT s68,
  edgemid2 t2 s108, FLANGE-EDIT-HISTORY-ERROR (comes with the edge reach). When done with them, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, mapp and s-* on spark by name.
