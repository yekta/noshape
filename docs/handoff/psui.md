# psui (Part Studio UI): current state
Updated 2026-12-25 11:00 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-flushdrag), psui-handoff (branch psui-boxclick), psui-undo (branch psui-letter; docs on psui-ho). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (12-25 13:40)

**14:02 update (first):** order from the lead 11:45: what returns from the runs, the click after a box, the letter, the parallel-mate drag, edge reach. One ticket of mine per Mac.
- **Box click QUEUED 13:29** (0c3b4b2d, psui-handoff; box4 all green). Once on main: matrix row, and TAKES-1225-SELECT with q10's evidence.
- **psui-letter is landing** (6e23033961 letter, 1d57798f09 detail circle's centre, 2bad53511d the line's end; let2 and the full ops tests green): land-let.log, unit psui-land, from psui-undo. Not QUEUED there: run land.sh again.
  Open: the line's MIDDLE dragged reads an edge of Top (state, two takes), the parent view in drw-tools-1119 cm-3 (pixels), "nothing" in live2's note; ours selects the parent. Asked live2 at 12:56, change nothing before the answer.
- **psui-callout** (branch on psui-letter, **4cb37d66bd**, not compiled): HOLE-CALLOUT-BOTTOM-FACE. live2 12:50, first take: the leader and shelf stay, the text's up turns to the viewer (`text_up` in
  hole_callout.rs with its test). Land it only after live2's second take, and check what live2 sees from behind (does it turn round in its plane too?). Test and clippy `-p noshape-part-studio-ui`.
- **fl8 is back (14:02): do NOT land psui-flushdrag yet, 450611bad1 fails its own two tests.** Everything else is green (189 assembly, 317 assembly-ui, model, clippy; probes 14 answered, 7 match: compare with main).
  1) `a_drag_a_move_can_follow_turns_nothing` (solver.rs:2932), Parallel, direction (-0.433, 0.75, -0.5): moved (-46.4, 184.4, -114.4) mm, live (46.96, 22.7, -6.62): the least move slides far along the line of sight.
  2) `a_part_mated_flush_in_a_fixed_parts_face_is_dragged_from_there` still turns 0.0852 rad: the no-turn path isn't taken there. The branch's other 3 commits (aee21a8178 and two run.py) can land without it.
- psui-letter QUEUED 13:5x as b3caa6e4. The background, before that run:
- **psui-fl8** (fl8.log, takes the first Mac that box4 or let leaves): psui-uf3, branch psui-flushdrag + **450611bad1**. The cause of ctrlbox2 s23: live NEVER turns a part under a Parallel or Planar mate
  while a move alone reaches the pointer (ctrlbox2 t1/t2, drag16-asm-parallel/-planar, behaviours.md:50684, 51276); ours turned it 13 deg. (The older note "a Parallel mate lets the part turn" was wrong.) Solver:
  `moved_only` (shared with drag_free_group) and `drag_moves_only`, tried first in solve_dragged_only. fl8: ONE, TWO, PROBES (live's drag probes, compare "N match" with main's), TEST, MODEL, CLIPPY.
- **q9 on spark** (napp, built before some fixes): copies in /root/psui-scratch/q9r, all differences with `alld9.py <takes>`. Midpoint edgemidp t1 AND t2 s73, edgemid2 t1/t2 s108: still MIDPOINT, live two picks.
  detail3 s62: the circle after a rim press reads EDGE in live, VIEW in ours (reader).
  edgemid2 t1 s68: tooltip "Midpoint (shift+m)" + "Con..." in ours only. triad5 s13/s51/s59: settled, no fault: live's triad centre lies 2 px off the click on that round face (the same in 5 takes), and with that centre our ring_snap gives live's 100, 55 and free 17.7 deg. sectline t1/t2 hit the 586 s limit: play again with 3 apps. Held-only differences: ignore.
- **psui-burst** (53c80dc7a2 on psui-boxclick, checked out in psui-handoff): burst.log (ymini2: TEST, CLIPPY, END of `-p noshape`). Green: land it from psui-handoff once 0c3b4b2d is on main, then replay hm1225-boxhold2/3.
- spark plays only qa's v0.4.114 takes until about 16:30; q9 (rest), q10 (69 takes on bapp) and pd3 (625 left, 30 differing) wait there and start by themselves. Their local waits end after 2 h: arm them again (waitq.sh).
- Order after that: psui-letter (let.log), psui-flushdrag (fl7.log), edge reach. The lead (11:2x): all for the next release, test properly, no hurry for 17:00.


- **Orders (lead, ~09:00):** what is finished and green goes into the queue, else into the next release; then edge reach. At most 40 lines per command, waits in the background with the turn ended; spark
  tickets of at most 40 min, 5 apps wide; report only a land or a failure; end the turn at 180k.
- **On main:** triad (ccb18bec37), midpoint rule (d914bda61e), dimension drag (8016e8a512), **section and detail drags (0a03936549), Undo in a drawing leaves nothing selected (db884d280a)**. Still owed for them: rows in
  docs/parity/interaction-feel.md with their takes (also the Ctrl box and leader cases; the view-drag row's Undo is "nothing selected" now), once napp's replays confirm; TAKE-ASM-BOX-CTRL and -TRIAD-FIELD ticked with a take.
- **1. Parallel-mate drag** (TAKE-ASM-FLUSH-PARALLEL-DRAG; psui-uf3, branch psui-flushdrag, three commits, test edit NOT committed): the drag itself passes, clippy green; the test's last click missed the connector (fl6), most
  likely because the mate lets the part turn while dragged. The test places that click through the part's whole frame now and prints hover and turn: unit psui-flush on ymini, /root/psui-scratch/fl7.log ends "END rc". TEST and
  CLIPPY rc 0: commit as a fixup of aee21a8178, land psui-uf3 as a unit; tick this and TAKE-DRW-HELD-POSITION. Still failing: the message says whether the part turned or the app misses the glyph after a drag.
- **2. The click after a selection box** (TAKES-1225-SELECT; psui-handoff, branch **psui-boxclick**, ad8f8406f8): live's rule is a long press: held 0.5 s with the pointer still within 10 px of the press (x and y apart), then the
  next click does nothing, wherever it lands; else it acts. Fits 49 of 50 long presses recorded and all quick ones (boxrule.py), so the cases by box size and direction are gone. `ed.hold` (PressHold) is set for every sketch
  press. The geometry drag's `after_box = Any` is skasm's (told in the relay). Full scene + part-studio-ui tests on ymini2: unit psui-box, box1.out ends "MAC5-DONE". Land when green AND live2's boxhold2 t2 agrees (relay,
  after 10:17). Asked of live2: the same in a Part Studio and an assembly?
- **3. A cutting line's letter dragged alone** (psui-undo, branch **psui-letter**, e3c6df8c00; also drawing_move's `part` end / letter): unit psui-let on ymini, let.log ends "END rc" (DOCS, ONE, TEST, OPS, CLIPPY). Then copy
  docs/AGENT_API.md back from ymini (~/noshape-host/agents/psui-undo/src), commit, run the full ops tests, land. Left: an unselected circle's centre pressed moves nothing; the line's middle dragged selects nothing
  in the new takes, the parent view in drw-tools-1119 (second look first).
- **4. Midpoint, a sketch point first, then a straight part edge near its middle** (branch psui-midtest, 5a7867e2a3, two tests, both pass): live up to 10 px from the middle: two picks, no constraint; from 11 px MIDPOINT with the
  edge. In the replays (edgemidp s73, edgemid2 t2 s108) ours takes the EDGE where the middle lies over the Origin; shape, one jump or five moves, and a rest don't cause it. Left to try: the press held 100 ms, planes shown, the
  tool and points clicked with the real pointer, the odd canvas width. First napp's s73; if still MIDPOINT, play the take to s73 with the hover printed.
- **On spark** (jobs of mine wait in this order; its slot was busy with pd3 since 10:35, builds have their 20 minutes after each ticket): q9.sh = 22 takes on napp (s-q5/napp, q9.out "Q9-DONE"); bb.sh builds bapp (main + 1 + 2;
  bb.out "BB-DONE"), then q10.sh plays q10.lst on it (69 takes: every sketch box take, userflow6 and the other PICKS / DIALOG-FIELDS ones; q10.out "Q10-DONE"). Don't sync psui-undo there before q9 and q10 are through: they read
  its take scripts.
- **5. Edge reach** (branch psui-flange3: 2919974658, a434cd672b): in the 18 takes where old and new rule pick differently never worse, four better (flange-edit-history matches in full). pd3.sh plays the other 886 (pd3.out,
  "PD3-DONE", 764 left at 10:25; stop file pd3.stop); names in s-pd/diff not in diff18.txt go on capp and mapp with q5.sh. None that matches now may stop matching.
- **HOLE-CALLOUT-BOTTOM-FACE** (P1): waits for live2's views from below (asked 09:29 in live2-c153-0750.md, not answered at 10:50).
- **Triad:** ring_snap stays unless napp's triad2/3/5 differ. triad4 t2 s94: one still selected (live none). The seven asm-triad-* takes differ at step 2 in the menu's lit row (live 25/26, ours null) or its rows: not looked at.
- **run.py:** a Part Studio POINT "of EDGE" against live's EDGE (edgemid-face s109): older takes do read POINT of EDGE, so don't excuse it before a second reading. A dragged view reads EDGE while held in live, VIEW in ours.
- **TAKE-DRW-LEADER-SELECT s68:** the reader's gap (live never lists a selected note or dimension); close it once napp's leaderdrag2 shows no other difference. sectline t1/t2 with 3 apps if they time out.
- **Then:** mate dialog hovers (3a6b8c4012) replayed on ours; hole table (second take in, 775e6e8874); spark: remove ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue;
  qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); BSURF-ONE-U-ONE-V, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15. When done, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp,
  bapp and s-* on spark by name.
