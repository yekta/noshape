# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 05:45 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now

**State 12-26 07:30 (read this first; the 06:16 state below holds where it isn't changed here).** Lead: b17 goes first on spark, right after bool's run, so that b11 lands by 12:30.
- **skasm-exact:** tests green on ymini2 (scene 698, sketch 79 and 11, ops `sketch` 74 with the new one). land.sh started 07:26 (unit skasm-land-x, landx.txt; in its clippy check at 07:30: see whether it says QUEUED). When on main: tell core, remove its worktree and ymini2's copy.
- **b11: its three red tests are green on spark** (corner tile and fillet 36, scene 702; 06:20), and mb17 there is the player of that same tree. ymini2 (tree before the Fillet fix): scene 702, sketch 283, assembly-ui 323, UI 1,454, red only the tile test that fix mends. Left: b17's play of all takes, cmpres.py b11q.res b17q.res, newd.py, land.
- **hover-over-c's trace printed nothing** (v12 ended ONE 101; ymini2 skasm-keep/v12/one.log, not read).
- **b12 isn't ready:** the 20 drags and the MIDPOINT test pass; two older tests are red (v13, ymini skasm-keep/v13): `a_parallel_lines_dragged_end_turns_the_other_line` ("both starts stay", onshape_ux.rs:2200; likely the second-end rule for a Parallel partner) and `drags_with_relations_move_the_latest_drawn_point_first` ("B moves whole", sketch_mode.rs:22178; likely `square_shapes`). Neither cause is checked: read the live takes behind both before changing a rule.
- **SPEED-ASM-OPEN, infento-subs on ymini, release CLI:** open and first assembly_list 12.9 s with an empty store, 12.0 and 12.1 s filled; live 8.9-11.3 s: no 2x gap. Not explained: the filled store saves only 1 s (615 MB written; mq.py kills the CLI right after the reply). The ticket still has the old numbers. scissor-lift waits for core's Move face fix.
- **The failing features are the same as sent to core;** Extrude 22 has 13 parts (3 are composites, core).

**State 12-26 06:16 (read this first; what follows holds where it isn't changed here).**
- **1) skasm-exact (own worktree, one commit on main): core waits for it, land it first.** sketch_draw put a line's end on a circle up to 1 µm along it (since 7bc7b12367, 12-22: live's chords, meant for clicks only); a place given exactly stays exact now (inference.rs, sketch_mode.rs; e2e test `sketch_draw_ends_a_line_on_a_circle_where_it_was_given`). Every parity document rebuilt since 12-22 can have the slip (infento's hub: 10 extra faces). Tests: unit skasm-x1 (ymini2, x1.txt; not run yet), then land.sh in a unit, then tell core.
- **2) b11 = agent/skasm-b11** (worktree skasm-next, squashed on main of 05:45, 33 commits). On spark: scene 702 passed. Corner tile test: the Select cases pass; Fillet was red because all tiles were hidden in Sketch fillet, also with Show constraints on; fixed in d9247d97eb's successor, its run is unit skasm-b17p (b17p.txt: tile and fillet tests, then scene). The same script puts the player of the newest tree in spark's ~/tmp/skasm/mb17, so b17 (unit skasm-b17, waiting in spark's slot) plays the final tree. Then `cmpres.py b11q.res b17q.res`, newd.py, land with 0 worse by about 12:30 for the 17:00 cut. b17-m.sh's last tile check (line 19) looks for code that has changed since: its CORNER AND FACE OUT line says nothing about the tile.
- **skasm-v12 (ymini2, tree of 05:48, before the Fillet fix: its tile test will be red):** scene, sketch, UI, assembly-ui suites, then a trace of sketch-hover-over-c (SKDBG lines: what holds the press at s50-52).
- **3) b12 = agent/skasm-b12** (on b11's tree before the Fillet fix; rebase it): the profile's sums; the 20-drag test; `square_shapes` (what a dragged free line is Perpendicular to is held, the line slides level: live2's final answer, 05:41); a Parallel partner turns about its second end; a line from one edge's middle to the opposite one takes MIDPOINT (hm1223-tilefast s17, 5 takes). Nothing of it compiled yet: unit skasm-v13 (ymini, v13.txt) runs sketch and scene, builds a release CLI and runs mq.py: the opening of infento-subs with an empty and a filled store, the failing features, the part counts of Extrude 22, 26 and Fillet 2.
- **SPEED-ASM-OPEN:** infento-subs rebuilt with b11 on ymini (skasm-keep/inf/save, 396 MB; profile inf/prof.log). All features 13.8 s on the idle Mac, one studio after the other (1dc32b 11.0 s; the 50 s were vibe2 at load 28); live opens in 8.9-11.3 s. The opening itself comes with mq.py; then update the ticket. skasm-asmopen is on main (7b42d99776), its worktree and copies are gone, skasm-middle's too.
- **Core has:** Extrude 42, 79 (they follow Extrude 51), Fillet 12, f0eedd's Fillet 3, 2 and Chamfer 2, 74d3d6's Fillet 10 (INFENTO-MORE-ERRORS). Both wheel holder sketches solve now. Core rechecks Extrude 51, Fillet 2 and Chamfer 3 on a document rebuilt with skasm-exact.
- **The differing takes of b11q were grouped again (grp.py DIR):** nothing new besides the MIDPOINT group; THREE-LINES-PARALLEL read again, still no single rule.
- **Left on hosts:** ymini and ymini2 agents/skasm-next, skasm-keep/{v12,v13,x1,inf}; ymini2 agents/skasm-exact; vibe2 ~/agents/skasm-next, ~/tmp/skasm/spd. live2 still owes: the back-edge take, slowface's second take, the lock on a named position.

**State 12-26 05:45 (read this first; what follows holds where it isn't changed here).**
- **skasm-middle is on main (dbc75537ce)**, its ticket ticked, its worktree gone; its copy on vibe2 (~/agents/skasm-middle, 4.8 GB) is still there: look for users, then remove. live2's back-edge take (relay) still has to be compared with the rule.
- **skasm-asmopen (df0c3522)** is being checked since 05:34 (batch 1226-053419 with psui-uf3). When landed: worktree and copies (vibe2, ymini2 9 GB) go.
- **skasm-inf (ymini) runs since 05:37:** builds ops in release, then rebuilds asm-infento-subs with the b11 tree (45 min at most), then its profile. inf.txt here; logs on ymini in ~/noshape-host/skasm-keep/inf (run.log, sample*.txt, prof.log). Then tell core: do Extrude 42, 79 and Fillet 12 of 1dc32b still fail; also whether these still differ (core measured them without b11): Extrude 22 gives 13 parts (live 10), Extrude 26's 7" Wheel hub 36 faces (live 26), Fillet 2's Peddle crank 47,062 mm3 (live 47,224). Expect Extrude 51 and Fillet 3 to fail: core's fixes aren't on main. That needs a CLI built from the same tree. core-regr-gate is gone from vibe2 (rp2.sh, warm.py and spd.py there need another CLI); pf/infento is deleted, fin/ is kept.
- **The three red b11 tests, causes read from the traces, fixes committed as two fixups on skasm-next, NOT compiled or run:**
  1. corner tile: two lines drawn on from one another share the corner's point, so there is no Coincident to count; the rule now also takes a point that two lines or arcs share (sketch.rs, `shared`). b17-m.sh's sed for that rule (`if tied.len() > 1 && tied.contains`) no longer matches: change it before the next run.
  2. the profile closed on the centre line: my reading is that the snap held from the start (the Origin, `held_target`) replaces the crossing on the line; the hold now gives way there too (`ends_on_own_line`). Not proved until the test runs.
  3. the line across three middles: the test itself was wrong (choosing Line twice switches the tool off, so its first line was missing). Mended; it hasn't run with all three lines, so whether ours draws the line there is open again.
- **b12 = the three commits before the fixups** (branch agent/skasm-b12, 447041b8fe): the profile's sums per kind; the test of 20 drags (live2 hm1225-unturned, hm1226-unturned2, both takes alike); a line turned by Parallel turns about its second end (not run). Without that last one the test had 10 of 20 wrong: a line WITHOUT Horizontal whose far end should slide level when a Perpendicular ties a rectangle, an open L or a dimensioned line to it (ours turns both), and an open L stretched even with Horizontal. Those 8 are open. Autosquash, then land b11 without these three.
- **Next:** one ticket for scene --lib, the corner tile and sketch's constraints_more; then b17 (spark; it waits in the slot with the tree of 05:15, without the fixes: play the final tree again before landing).
- v7 (ymini2, 05:30) green: scene 700, take player 3, chain 11, without the two new scene tests. PICK-WITHOUT-HOVER can be ticked with b11.
- Asked live2 (relay 05:26): what a lock on a renamed, deleted or changed named position does (ASM-AUDIT-P2).

**State 12-26 05:24 (read this first; what follows holds where it isn't changed here).** Lead's order (05:17): 1) skasm-middle, then skasm-asmopen land by themselves; 2) save2 on vibe2 stopped (05:17, no document), core told that core-regr-gate is free; 3) b11's corner tile, then b17; 4) with b11's build: do Extrude 42, 79 and Fillet 12 of 1dc32b still fail? Tell core.
- **skasm-inf (ymini, one ticket, since 05:18, inf.txt; script skasm-keep/inf-m.sh there):** solver tests (v11.log), the two red scene tests with traces (v10.log), the corner tile (v9.log), a release build of ops, asm-infento-subs rebuilt (skasm-keep/inf/run.log, 45 min at most, three `sample`s), its document in inf/save or inf/prof, then its profile with sums per kind of feature (inf/prof.log).
- **skasm-next is squashed onto main (35 commits, no fixups; tag skasm-b11-pre3 is the tree before).** New: the profile's sums, and a test of 16 drags from live2's hm1225-unturned (`a_dragged_line_leaves_the_shapes_tied_to_it_by_direction`, not run yet: a free Parallel line turns about its second end, its first goes to the foot of the perpendicular). b17 has 07eb05ca83, so without these two.
- **v8 (05:16):** both new scene tests are red: `a_profile_closed_on_the_centre_line..` (still VERTICAL with the Origin) and `a_line_from_under_one_middle..` (one of the three lines the test draws first is missing: maybe the same lost click as in the take). v7 waits on ymini2 (old tree); v9 was folded into skasm-inf.
- **PICK-WITHOUT-HOVER:** its tile-margin rest (ea167-q s28, sp154c s40) and gt479-click-r5 match in b11q: tick it when b11 lands.

**State 12-26 05:02 (read this first; the 04:38 state below holds where it isn't changed here).** Lead's order (04:46): 1) skasm-middle lands, live2's back-edge measurement checked against its rule; 2) skasm-asmopen lands, then its copies go; 3) v6's results, the corner tile, then b17; 4) core gets Move face and 1dc32b's slow features (table sent 04:49), I keep the opening itself.
- **skasm-middle** queued as 9d9023a4, being checked since 04:54. live2 writes the back-edge take now (relay, 04:47).
- **skasm-asmopen** failed at 04:54 on psui's `the_feature_list_matrix_matches_live_3` (a tooltip row, vibe2 overloaded; psui has it, 33e7bcdb82) and is queued again unchanged as df0c3522 (04:57; waiting at 05:07, behind skasm-middle and core-regr). If that row fails again: queue it again and send psui the row and how long the test part took.
- **skasm-next, tip 07eb05ca83, clean.** Two commits since 04:43: e246b603f4 (a line ending on the vertical centre line through the Origin is tied to that line, not VERTICAL with the Origin: `along_own_line` counts any line the point lies on, hm1221-userflow2 s60, both takes) and 07eb05ca83 (only a test, sk28-trim-drag-through-undo s24: ours draws no line, cause not found, so this test may fail). Neither has been compiled or run; v7 has them.
- **v6 (ymini2, fad4cd6fee, 05:03):** sketch 283, scene 700 (its four reds gone), take player 3, ops `use` 28: all green. Red: `a_corners_tile_takes_the_click_inside_the_corner` (the point is taken, not the tile); the filter dropped the line with the tiles' places, so skasm-v9 (ymini2, after v7) runs it again with the message -> v9.txt. Fix it from there; b17 copies the tree at 05:15 without that fix.
- **Clippy on 4e0f3cd794:** clip2-skasm-next.txt ended with 0 at 04:45. v4's UI part (old tree) showed the same two reds as v3.
- **Running or waiting:** skasm-v8 (ymini, the two new tests, v8.txt), v7 then v9 (ymini2), b17 (spark, copies the tree from 05:15), save2 (vibe2, infento's assembly).
- **save2 (lead, 05:1x):** save2.sh on vibe2 (pid 932608, asm-infento-subs) runs since 04:28, nothing in its log since 04:29, though it uses CPU. It may run until 05:35. If ~/tmp/skasm/spd/inf2 has no document then, stop it by its pid (check its args first) and do the rebuild on ymini once a slot is free (a public corpus model). It holds core-regr-gate's 10 GB on vibe2, so tell core when that copy is free.
- **Core** has the cause of Extrude 51 and filed INFENTO-PEDAL-FILLET for Fillet 3 of the same studio (1dc32b).
- **Opening, measured on vibe2 at load 40 to 45 with core-regr-gate's CLI (warm.py):** Studio 1dc32b 80.9 s with an empty result store (13.5 s of that is query_parts' own work), 2.3 to 2.9 s with a filled one. The app keeps such a store per build and shows the last display at once, another build's too; so the long wait is the first opening in a new build, or of a document never regenerated here. Not measured: the assembly, a quiet host, the app itself.
- **Read, no change made:** sketch-hover-over-c s50-52: a lit constraint or glyph makes `hover_by_place` return early, so a tile probably takes the press (not proved; the player doesn't draw), the app replay judges. pi193 s55: the centre lies exactly 8 px left of the pointer and ours counts it in its square, live takes the circle; one take, not fitted.
- **ASM-AUDIT-P2:** a subassembly's lock keeps the named position's name (`SubassemblyLock::Named(String)`), and neither rename (UI nor op) updates it. Live's behaviour on rename and delete isn't known; ask live2 before changing it.

**State 12-26 04:38.** Lead's order (04:17 and 04:27): 1) b10/b11's tests on ymini2, one ticket; for each of scene's four red tests say whether the test was old or the branch wrong (done); 2) SKETCH-MIDDLE-BACK-EDGE on its own small branch for the 17:00 cut, whatever b11 does; 3) b17.sh on spark from about 05:15, land with 0 worse; 4) SPEED-ASM-OPEN: infento-subs' number now, ours against live's, scissor-lift after core's fix. At most 40 lines cut at 160 per command.
- **skasm-middle = agent/skasm-middle** (worktree of its own, one commit): of two edges or corners one behind the other the front one is picked (P1). Its test passes on ymini2 and none of the UI suite's two reds is about it. Unit skasm-land-mid runs land.sh -> /root/tmp/skasm/land-mid.txt (precheck running at 04:38). s513 (click 9.5 px beside the middle, ours takes the whole edge) is still open: read ours' atExact in the app replay (live clicks pixel 1073, the middle is at 1082.5, our window takes 8.75 of 9).
- **skasm-asmopen = agent/skasm-asmopen**: SPEED-ASM-OPEN's first part (studios with derived parts side by side, each source once), in the land queue since 04:20 as 361f95c1 (tests and clippy green). Remove the worktree and its copies (vibe2, ymini2 9 GB) once it's on main.
- **skasm-next = agent/skasm-b11, clean**, 7 commits after 6ae025c77d: six `fixup!` (squash with `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash origin/main` before landing, not while an rsync runs) and the Use fix.
  - Full run of 6ae025c77d on ymini2 (v3.txt): scene 4 red, UI 1,452 green and 2 red. Scene's four are fixed: a tile's slow drag lost its next click only up to 7 px instead of 11 (b11 wrong); a click on the pasted text itself (b11 wrong: a press there is DragState::Text); the circle made three circles ago (new test wrong: no halfway move); the distance to a model edge (test old: edge not marked reference_only).
  - UI's two: `a_step_of_a_take..` te151-ext-reopen s35 (Extend's second click by the line's end left nothing selected; fixed, not run yet) and `a_corners_tile_takes_the_click_inside_the_corner` (5 px inside the corner ours takes the point; not explained, the test now prints the tiles' places).
  - **Use fix** (22fc0f43a5): a round edge used from the side was tied by both ends to its one vertex, so the sketch didn't solve (USED-ENDS-FALSE-TIE, `4" wheel holder side` in infento-subs; `.. top` not looked at). Test in ops e2e, `a_rim_used_from_the_side..`, not run yet.
  - **Rerun on ymini (v4, 04:38): two more reds, both changed since, not run yet.** Sketch `a_dragged_level_line_leaves_the_free_line_perpendicular_to_it`: the level line's far end drifted 0.003 mm (live: not at all); `Sketch::drag` now drags once more with the free line's ends held as further handles. Scene's circle test still failed with the halfway move (what wakes the centre there isn't understood), so the recorded take itself (hm1217-dimreach-c1--t1 to s78) is the test now, in take_player_tests.rs. v6 runs sketch, scene, corners_tile, take_player and ops `use` on the new tree.
  - **04:43:** assembly-ui green (323). The traces are in /root/tmp/skasm/dqs (part*.log, one .json per take; cmpone.py lists each take's first difference). **ue470 s102 explained and changed** (own commit, the branch's last): the level was named Perpendicular there, so the rule "level and edge, alignment dropped" missed it. The take test `a_takes_clicks_give_lives_constraints` (take_player_tests.rs) checks it and the circle grid. skasm-v7 (ymini2, after v6: scene, take_player, chain -> v7.txt) and clippy (clip2-skasm-next.txt) run on it.
  - **sketch-hover-over-c s50-52 (open):** part0.log lines 780-804: the press finds the rectangle's side (entities 35, 32, 36), but the hover by place is empty and nothing gets selected; s53, with the hover lit, selects. Look at `reference_at` / `hover_by_place` in the tilted view. It, sketch-hover-defined and ue470-delete-right-redraw are now in appr.lst (246), so the app replay says whether a user gets it. Not read yet in cmpone.py's list: sk28-trim-drag-through-undo s24 (live 4 lines and a point, ours 3 lines), hm1221-userflow2 s60 (a VERTICAL too many), us201-extend-to-used s62 (a line too many).
- **Running:** skasm-v6 (ymini2, since 04:41: extend, corners_tile, a_step_of_a_take, ops `use`) -> v6.txt; skasm-v4 (ymini: sketch and scene whole, then UI, tree 959950d8f3) -> v4.txt; skasm-b17 (spark, starts 05:15 and copies skasm-next as it is then) -> b17.txt; skasm-save2 (vibe2, since 04:28, at most 2.5 h) -> save2.txt, document in vibe2 ~/tmp/skasm/spd/inf2.
- **Then:** `python3 cmpres.py b11q.res b17q.res`, land skasm-next in a unit with 0 worse, tick its tickets.
- **The opening measurement:** infento-subs: the first rebuild had all 14 studios (vibe2 ~/tmp/skasm/spd/fin/infento-subs.noshape) but not the assembly. Regenerating its studios on busy vibe2 (load 28; rp.sh infento -> pf/infento.log): 1dc32b 50.0 s, 74d3d6 7.0, f0eedd 4.5, the derived source 2c9baa 2.9; live opens the whole document in 8.9-11.3 s. In 1dc32b: Extrude 51 8.8 s (fails; live's is OK), Draft 1 5.5, Fillet 5 4.0, Extrude 52 3.8, Boolean 2 3.6, Circular pattern 3 2.3, Boolean 4 2.1. When save2 ends: `spd.py CLI DOC` with the old CLI and one of skasm-asmopen, numbers to the lead, tickets for the slow features (core, bool). A gap will be left: the ticket is mine.
- **MOVE-FACE-OFFSET-HANGS** (P1, core has it; old, 0.4.107 on): scissor-lift can't be rebuilt before that is fixed. Repro vibe2 ~/keep/skasm/roll.py (each run has its own scratch file).
- **Home-view traces without waiting:** vibe2 `bash ~/tmp/skasm/hv.sh TAKE..` plays takes with last night's player binary, a home camera written in, log hv.log (lines SKDBG and snap-trace). It can't play Text fields or a click on a feature row, so not ue470 or hover-over-c.
- **Read and not new:** the geometry differences of b11q (65 takes, gsum.py; gm.py DIR TAKE:STEP shows the shapes that differ, both in /root/tmp/skasm) are those judged below. hm1224-lowlevel s539: Dimension, a line, then a click at (20, 0): live takes the Front plane seen edge on and makes no dimension, ours in the player places the value; look at it in the app.
- **SKETCH-FILLET-GAP-ESCAPE:** in b11q both lines are let go at s405, s407, s455 and s457 as in live (t1 read; t2 first differs at s539 too); tick it once b17q shows the same.

**State 12-26 00:52 (where it differs, the state above holds).** Lead's order: land b9, then b10 and the tilted-view clicks (done), then the differing takes.
- **b9** (e2bd9ade67): tests green at the tip (sketch 79 + 279, scene, render, UI 1,447; b11s.txt), second full play 3,896 of 4,086, 0 worse. Queued from skasm-next at 00:51 on b8.
- **b8** 3ea1f74c is checked alone since 00:38 (vibe2 slot 2, on psui-uf3). assembly-ui's the_triads_x_arrow_drags_as_live is psui's random red: don't chase it.
- **b10** = a155172398 in skasm-edgemid (the two elliptical arc tests are in; they pass, so ea167-drag-top s30's fault is in the press in the view, not the solver).
  Don't edit skasm-edgemid until unit skasm-b13 (vibe2) is done: its later runs copy the tree again.
- **rim592 s68 settled, listed:** live takes Sketch 1's line there, but the sketch's own, nearer one at the same spot in hm1218-ext6, -parx, -parxr, -parx-hid1 (7 takes), as ours. No app replay.
- **tc586 s31, s53 (real):** another sketch's circle isn't found by place before the hover is back, only its lines are. Patch with a test: /root/tmp/skasm/curves/curves.patch
  (unpicked_sketch_curve_snap, `sketch_rounds`), for b11, on b10, in skasm-next once b9 is queued. Not built yet; needs the full play (it touches every tool).
- **Player with more steps** (player_new.rs): built on spark, runs on ymini2 (unit skasm-pm: one, stopa, stop.lst), psui's ticket goes first.

**State 12-25 23:57.** Orders in force: b9's suite in parts where a Mac or spark has room, then queue b9 on b8; when b8 is on main tick its ticket and tell
psui (the lead sees lands); then the tilted-view clicks (done, below). At most 40 lines per command, hand off at 180k.
**On main:** b6 (41dbad6934 to 0f18f2f710) and b7 (2618e957).
**b8 = agent/skasm-b8 (0cf898c17f), QUEUED 23:14**, not landed yet (no worktree: skasm-edgemid now holds b10). Full run: 4,076 takes, 3,871 match, 0 worse than b7.
Once LANDED: tell psui (b8's jump test is the pattern for its press outside sketches), tick SKETCH-FILLET-GAP-ESCAPE with the commit.
**b9 = agent/skasm-b9 (worktree skasm-next, tip e2bd9ade67), FROZEN: no more fixes.** Done so far: renderer tests 37 of 37 (ymini2); UI suite 1,447 passed, 0 failed
(ymini, at fa7b50eb77). a_step_of_a_take fails without the Midpoint rule and without the plane rule; a_press_right_after_a_jump passes without the Midpoint
rule even with a GPU (the hover is back within its click), so the take's step is the proof.
**b9's full play at fa7b50eb77: done, 4,086 of 4,086; 3,894 match (b8: 3,871), 16 better, 0 worse** (b10q.res, b10q.cmp); it merges cleanly with main.
**Running (units):** skasm-b11s (ymini2: sketch, scene, render and UI tests at b9's tip -> b11s.txt); skasm-b11n (ymini: all takes at the tip -> b11q, b11g,
b11y.log, b11q.cmp). skasm-next must stay clean until both have synced. Then rebase on origin/main once b8 is there, land, tick SPLINE-ARM-DRAG-RESHAPE and
the "skasm 12-25" tickets of b8 and b9.
**b10 = agent/skasm-b10 (worktree skasm-edgemid, on b9's tip, cf8dfab5ab), not queued, four fixes:** 843a2a42bf Extend's second click on its own line keeps it
selected (its first version failed its own test: the extended line never lights, so it goes by position now); a45035d783 a quick press on a tile's margin takes
the curve it gives way to; c3de72b4e0 a dimension placed on a tile's margin is a press on the tile; cf8dfab5ab an end tied level or plumb to a pulled point
slides along its own line. Checks: skasm-b12r / b12r2 (9 + 2 takes on vibe2 -> dbe.log, dbe-1.log, dbe/), skasm-b12v (sketch, scene, take test -> b12v.txt),
skasm-b12w (take test with, without the margin rule, without the Extend rule -> b12t.txt: it must fail without each). Then all takes, land after b9.
**Asked of live2 (relay 23:50):** CORNER-INSIDE (Sketch chamfer 8 px inside a corner takes nothing in live, ours the corner; one cell).
**The differing takes left were read again (23:50):** nothing new with a cause; Point tool: 786 of 797 clicks alike, the 11 are known or a recording's blink.
**App replays:** skasm-appr (spark, qa's app main6220c584 = b7, 74 takes, appr.lst -> appr.log).
**Tilted-view clicks: all explained.** over-d and the patterned circle fixed in b9; construction-states = its live_defects; spline-states match drawn;
sketch-hover-face s32/s33: live had Show constraints off there, the scenario turns it on. Open single: gt479-click-r5 s51 (our R5 value over the old corner).
**Lists:** late.py RES DIR LIVEDIR = takes that really differ (allows live's late reads), geo.py / cons.py TAKE A B [DIR], tick.py = open tickets against the full run,
ell.py = every ellipse drag. The player draws no Sketch dialog: hm1224-dimown-diameter s72 clicked on it in live. cp465p pastes = the player's path.
**The 961, by cause:** done. Of 35 that needed drawing 10 match drawn (b9g.res). bo128 x8 = the player's (SKETCH-CAP-FACE-FRAME-ORIGIN); sk547 x4: live itself
goes both ways on the same clicks (wake on a jump), not fitted; js steps (hm1219-sktools*) = the player's.
Singles, listed: ev1213-face-sketch-line-ends s18 (ours VERTICAL, 6 px), ev1212-revolve-remove-groove-n s9, hole17 s7, sk550-trim-b-top s37, sk31-busy s46,
sketch-hover-spline-states s18, ses-slotplate2 s187, pg205-ipoly-q-side2 s30, offset-circle-inward s9, hm1220-roundval-mm s104 and sk546-drag-horizontal-points s45.
Newly seen selection differences to look at after b10q (same on b7): a click on a curve takes nothing in gt479-click-r5 s51, sp154c-tangent-arcs s40,
rim590-cparc s40, ea167-q s28, te151-ext-reopen s35. Selection scripts: selcmp.py, foct.py, qdes.py, offsel.py, seedc.py DIR (/root/tmp/skasm).
Asked live2 (relay): hm1225-levelpull (sk546-drag-horizontal-points), hm1225-edgebox (hm1220-roundval-mm), feel-flange s216's tiles, hm1225-circretake.
**Clean up later:** ymini skasm-keep b9q, b9g, mb9, then b10q, b10g, mb10; ymini2 skasm-keep b9s, mb9s; spark and vibe2 agents/skasm-next after b9.
**Differing takes, read 19:20:** of the 148 with b6, 28 (24 recordings) weren't noted before. No new cause to fix: 4 match with b7, the rest are in known.txt, under
0.1 mm, or single oddities. Unexplained: rim592-mirror-vs-b590 s67 (live TANGENT, ours none), tc586b-rim-offset-from-line s15 (radius 9.618 / 9.982), both clicked
by screen pixel. The three TAKE-SKETCH tickets are closed on main (d0a0888e42).

The differing takes: 148 of 3,049 with b6 (b6q.res). Judged since: hm1218-parx s161 (matched in the app: the player's), skdim18-circle-rims-normal
   s19 (live's record is mid-change), hm1225-spline-chord s278 (7.5 px, on the edge of a reach), hm1225-poly-drag2 s69 (0.05 mm), tc583 s37 and
   sk36-trim-dimensioned-line s16 (one old take each): no targets. Older notes, with b5: 152 of 3,049, 121 recordings. **Correction: "0.0001 mm (rounding)" was wrong.** A geometry that
   differs is reported by its first number; the real difference is elsewhere. `big.py RES DIR` gives the real one, `near.py TAKE STEP DIR`
   the entities that differ (big5.txt: 67 takes). Largest, not worked out: hm1224-rare-poly s210 (a polygon drag, 6.1 mm; look again with
   b7), om190-offset-ellipse s32, ea167-drag-top s30, sp154-equal-arcs s45 (0.9 mm), hm1224-dimown4 s583, lineorder-e/-g s59 (0.05 mm).
   Read, no target: the 3.593 mm three (a circle's exact 0 degree point), ellarc-below and ellclick s274 (the recorder), sn152-on-line
   s25 and tc586b-rim-offset s15 (one pixel, the older recorder), rare-onto s82 and rare-onto2 s65 (0.35 px along a curve).
   PARALLEL on three lines (hm1225-par3-*, ev1214-sketch-three-lines-selected s40): one line keeps its direction, a different one in each
   of three drawings, ours turns all; no rule fits, listed. hm1225-spline-chord s278: ours adds a point and a MIDPOINT, not read yet.
   Other open ones: ev1214-sketch-rect-r-after-corner s30, hm1218-parx s161, sk36-trim-dimensioned-line s16, ev1214-session-turned-part
   s20, skdim18-circle-rims-normal s19, tc583 s37, sketch-offset-too-large-inward s12, bk471 x5 s84 (0.046 mm), cp465 x4 (app).
   Read before, no target: ss-sketch-mid-constraint-dim-edits s134/s175, sketch-undo-redo-keys s26, ev1214-sketch-three-segments-undo-
   twice s27 (Shift+Ctrl+Z: the player only).
   Tools in /root/tmp/skasm: lo.py TAKE FROM TO [DIR], cons.py and near.py TAKE STEP DIR, pol.py TAKE [DIR] (polygon drags), cmpv.sh DIR,
   t7.sh / s7.sh FILTER = scene (vibe2) / solver (ymini) tests of skasm-edgemid.

**Clean up after b8:** ymini skasm-keep b7q, b8q, mb7, mb8, later b9q, b9g, mb9, agents/skasm-next; ymini2 skasm-keep b6q, mb6 and
agents/skasm-next, skasm-edgemid; vibe2 agents/skasm-edgemid (12 GB, the lead asked), ~/tmp/skasm/b6q, dbg; the local worktree skasm-next. Gone: vibe2 agents/skasm-next. Done 18:3x: older results, binaries and 23 branches,
spark's copy. New tools in /root/tmp/skasm: stp.py TAKE A B DIR (both sides per step), cl.py TAKE A B (live's clicks with pixels),
nomove.py (drags that move nothing: selection live / ours), ell2.py, spl2.py (ellipse and spline clicks), chk7.sh.

**Causes read 13:16 to 13:24:** spline arm drags (hm1218-armdrag2-*): fixed in b9. hm1224-ellclick
s274: the recorder writes a clockwise elliptical arc mirrored (as hm1217-ellarc-below), no target. hm1224-rimup s50 to s150: a circle's exact 0
degree point, no target. sp154-equal-arcs s45, sp188-horizontal-ends s35: listed. ev1214-sketch-rect-r-after-corner s30 (ours adds
HORIZONTAL), hm1218-parx s161 (live PARALLEL, ours none), ss-sketch-mid-constraint-dim-edits s139 (value 39 / 36 mm): not worked out yet.
Scripts: dl.py DIR TAKE A B only = the steps that differ, only what changed; ella.py, jump.py, k1.sh FILTER / k2.sh = solver tests.

**What fills the context:** source ranges and long greps (178k in ten minutes at 13:16). grep for the line, read 60 at most, counts only.

**0. DONE: the undo regression.** On main 12:07: 6074498b53 (fix), 407fdeba74 (tests). It is in v0.4.114's candidate; qa replayed five undo-redo takes in the app, 5 of 5,
238 of 238 states (both tile-over-*-line-tool takes, redo at s39 included). The revert isn't needed (branch deleted).

**1. LANDED: the stack of 19 (07:57, d008838589) and the batch of 25 (10:27, 4d28c912f7 to 6af0befe74).** qa and psui are told. To do: docs/TICKETS.md
(landed hashes, ticks: CONSTRAINTS, ELLIPSE, SESSIONS). The batch over all 3,049 takes (all9.res): 2,861 match, 188 differ.

**2. LANDED: b3**, on main (3fc942519e, 858d184d18, 6a3d8a28fb, 3211691306). Worktree skasm-par, its branch and its copies on vibe2 and ymini are gone.
In the app still: sn187, tc586 s31, s53.

**3. b4 = 28eea0ec14** (agent/skasm-b4, worktree skasm-next, on the undo fix and b3), four commits of its own, LANDED (57aa462aea):
- 644e4e1e56 a centre point arc's end takes no curve of another sketch (tc586 s77); e63d6a8f71 Horizontal/Vertical/Coincident between two bare lines' ends takes the
  second line along (sk544, sk546); f586384489 a Spline's (and Bezier's) point takes no tangent, parallel or square (ev1214-sketch-chamfer/-fillet-tool-hover-arc-
  spline-circle s24); 28eea0ec14 a pattern's dragged copy or centre keeps the grab's offset and goes in 0.1 mm steps, the centre within 7 px of the Origin's
  level goes on it with a HORIZONTAL (hm1219-patseed-b, -d, -d1, -d2, -d3; plumb with the Origin is by symmetry, no take shows it).
- Solver and scene tests (vibe2, 12:06): all ok but the spline's new test, whose own mistake (it switched the tool off) is mended; the 28 spline tests ok since (12:08).
- **skasm-s52 (ymini, last of six tickets at 12:0x; s52.log):** the whole UI suite, then the player over all 3,049 takes -> /root/tmp/skasm/b4p. Its tree has b4 without
  the test's correction. Then: `cmpdir.py b3p b4p x.lst` (which outputs changed), cmp1.py on those only. Expected: patseed (14 takes), the two spline
  takes and the two tile-over undo takes match; sk544/sk546 better; nothing worse. Still to run: clippy (land.sh's precheck does it).
- Green: rebase on main (b3's commits and the undo fix drop out), check `git diff --stat origin/main...HEAD`, land.sh in a unit.
- s41 is done (159 takes with Show constraints on): no further take is explained by icons, nothing to add. Two matches were b3's, two are Cmd+Shift+Z on a Mac.

**4. Next, in this order (190 takes differ, minus b3's and b4's):**
- **DRAG-HOLD-CLICK (P1), live2's first take (relay 12:05):** the click after a line's end was dragged ACTS in 16 of 17 cells (ours swallows it after EVERY geometry
  drag: `self.after_box = Some(BoxClick::Any)`, sketch_mode.rs ~8560). The box rule doesn't carry over. Short pulls (15 to 43 px) held about 1.5 s swallowed
  it in older takes; hm1225-draghold t2 and draghold2 test that. live2: leave the code until then.
- **b5 = 1190cd42eb** (agent/skasm-b5, checked out in skasm-next, stacked on b4), five commits, not queued:
  51a169fb07 a conic's Offset as live's 25-pole copy with its DISTANCE (om204 s35; the copy's fit tolerance 8e-8 -> 7.45e-8 m, sampled twice as densely: a spline's
  stays at 39 poles); 53abbf2d7f the player lets a key go (Enter on a focused button) and knows Control+z / Control+arrows; 93cba58cbe a 3 point arc's third point takes
  nothing from a curve beside it (ar466 s49); f80723ef20 a dimension's value typed again is no undo step (ev1212-*-retyped-same s38); 1190cd42eb Transform with
  nothing selected stays on after a press on white space (tf203 s40). Tests so far (vibe2): solver all ok, scene 688 ok with all five commits (12:36), UI tests named
  "dimension" 79 ok. The five takes these fixes are for match in the player (12:38; om204 and
  tf203 up to where the finished sketch is reopened, which it can't play). To do before queuing: the whole UI
  suite and the player over all takes against b4p (one Mac ticket, only after b4's).
- **By cause, read on 12-25 12:15 to 12:35:**
  - Offset: done but for ev1214-probe-sketch-offset-how s59 (live's tool still reads Construction after a click on Offset: unclear, listed). sk28-offset-box-ui was the player's
    (Tab then Enter works in the app, a UI test has it). Not targets: *-inside-jump-js (a js step the player can't play), om190-offset-ellipse (0.004 mm, the copy's
    points written elsewhere on the curve), sketch-offset-too-large-inward and -circle-inward (11-27: the distance follows the pointer; the ev1214 takes keep 5 mm).
  - 3 point arc: the rest aren't targets: -ends-on-circle-rim (the exact 0 deg quadrant moves the point by 42.5 deg, as in ev1213-sketch-line-from-circle-rim-upward),
    -start-1p5-outside (live's centre is 0.05 mm off the MIDPOINT it says), the two collinear ones (0.02 mm in a radius of 367 mm).
  - The missing VERTICAL of ev1214-probe-dim-cutoff-showcons s24: in b7 (edf2665c52). ta1218-vert-f26 and te150g-p2: left, as before.
  - Show constraints on, a click on a curve selects nothing: pg205-ipoly-q-side2 s30, sp154c-tangent-arcs s40: the player's, not ours: a tile's clear margin gives way
    to what the GPU picks (`sketch_gpu_hover`), which the player lacks. ea167-drag-top s30 (the drag moves nothing) is probably the same. In the app list.
  - Tool state: hm1217-keysel (a region picked: the app only), ev1214-probe-construction-after-spline-click (live's js step clears the selection): not targets.
  - Refused by rules of ours that have live takes behind them: sketch-dim-overdefine s13 (a second length on a line whose first was never typed), hm1223-feel-hook s240 (0 mm
    between an arc and what ends on it): listed.
  - sketch-linear-pattern-typed-count (live's quick click missed the circle), fl458-arrow-drag-in/-mid (match in the app, qa 12-08): not targets.
  - **Not read yet:** ss-sketch-mid-constraint-dim-edits s134 (iso view: our double-click misses the value at (1156, 546), live's opens it), ev1214-sketch-rect-r-after-corner s30
    (a centre rectangle's centre level with a corner of ANOTHER sketch: ours adds HORIZONTAL, live none), hm1218-parx s161 (PARALLEL to another sketch's line), hm1224-ellclick
    s274 (the arc mirrored in live), hm1224-dimfil s323, hm1224-rimup s50, sp154-equal-arcs s45, sp188-horizontal-ends s35, and the spline arm drags (hm1218-armdrag2-e3, -e5,
    -f3, -f5: OUR start ends exactly level with the end, live's doesn't; no constraint does it).
  - Only the app shows it: sp202-arc-centre-origin (the player can't pick the Origin; a UI test covers it), planes seen edge on as mirror line (sk28-mirror-circle-chain,
    sketch-mirror-about-point-refused), pasting with the pointer outside the view (cp465*).
  - feel-bracket s233: Ctrl+Z after a drag that moved nothing: live nothing, ours the step before; one setup, 7 others agree: listed, not fitted.
- real.py RES DIR LIVEDIR (in /root/tmp/skasm) lists each open take's first difference that LASTS (order of entities, last digit and half-drawn shapes left out);
  known.txt holds the names already judged (parts of names, separated by spaces). geo.py RESDIR TAKE:STEP shows what differs there and the last clicks.
- `Control+z` (5 takes) and `Control+ArrowUp` (18) play with b5's player: look again at sk550-trim-escape-undo s41, -wide-escape-undo s41, sk553-trim-drag-slow-zoom s46.
- Small tools in /root/tmp/skasm: dbg.sh TAKE.. plays takes on vibe2 (states in dbg/), t1.sh / u1.sh run scene / UI tests there, df.py DIR TAKE:STEP what differs,
  seq.py DIR TAKE A B and st.py DIR TAKE A B step by step, near.py TAKE STEP what lies under a click.
- sk550-trim-b-top s37: live's click at (18, 7) does nothing with Show constraints on (an icon?), ours trims.
- live2 answered SPLINE-CHORD-DIRECTION (10:17): a Spline's point takes no direction at all (no TANGENT, PARALLEL, PERPENDICULAR), only points, level and plumb;
  the Line takes PARALLEL and PERPENDICULAR up to 3 px off. Check ours. Three parallel lines and poly-drag2's second take still come.
- hm1218-snapprio t1/t2: 799 of 807, s1822 fixed; left s1914, s2335, s2543, s2683, s3045, s3783, s3843, s3851 (what each does: /root/tmp/skasm/snapprio-notes.md);
- the 880 takes that start from a document, all played now (ns.res; `df.py ns 3 TAKE` shows the differences): 820 match. Left: sk547-line-tool-hover-line s15,
  dimdraw s542, rimend s520 (sk544/sk546 are in b4, escsel and dragst are DRAG-HOLD-CLICK). The player picks no model edges or faces: feel-on-edges, tilefast, us566, of468, ev1213-face, dov357 count in the app only.
- 78 open takes with b3 (n1.res): 22 match. Not targets: cc184-parallel-line-ellipse s28 (the player glides over the quadrant live jumps past),
  skdim18 s13, sk35-coincident-points-ba s16 and sk28-fillet-four-corners s24 (live missed the quick second click or Enter), mistake-sketch-mirror-no-line*
  (live picks a plane seen edge on; the app shows), centreother s77 (another sketch's centre; the app). Open: tc586 s77 (b4a.py),
  sketch-mirror-box-select s16 (a circle tangent to a line's extension, 1.9 px), te150g-p2 s21, ta1218-vert-f26 (one cell of 40).

**5. qa's three tickets:**
- CONSTRAINTS: sp154r s38 matches in the app now. vperp2 s429 should be fixed by b1089b6834 (in the app list). ptcircref2 s185: open.
- SESSIONS: arcprofile s102 (08099d41e4) and editlate s97 (89a7114a5c) should be fixed (in the app list). editlate2 s164 is no target: live's
  own sketch stops responding there (a new line and a drag do nothing).
- ELLIPSE: rare-snap s127 is fixed by 71411896d2, rare-level s73 by c9ee67d9cf (both differed in the app without them). rare-drag s31: open.

- PARALLEL-N-LINES: answered (hm1225-par3-*), no single rule, listed above.

**6. live2's answers and what I asked (relay, 01:15):**
- LEVEL-ACROSS-LOW, first take (OUTDATED: it was "Show constraints", see Now): after a hover HORIZONTAL in all seven cells, by a jump PERPENDICULAR from 15 mm above the end on. It
  contradicts hm1224-crossway t1 and t2 (after a hover, PERPENDICULAR). The level line is 12 mm to each side against 10: I asked
  for both widths. 90762c0fec stays, it matches crossway; look again with the answer.
- LINE-UP-FROM-RIM, first take: from a rim's rightmost point straight up is TANGENT, never VERTICAL (ours). Code it with t2.
- FILLET-GAP (nothing made, both stay picked) agrees with 19b301f4c2; DIM-EDGE-ON-PLANE with 89a7114a5c. dimreach is settled:
  the curve lights up to 7 px, the value from 7.5 px on. RIM-AT-LINE-END is being recorded.
- Read and left: ta1218-vert-f26, sn152-on-line (0.36 mm in a turned view), te150g-p2, sketch-mirror-box-select.

**7. Still open:**
- perppoint s323, s403, s483: asked live2 (SQUARE-OR-PLUMB, 01:37): the place further right on the screen, or which side the view is
  from. ev1213-sketch-circle-rim-on-line-endpoint s17: asked (RIM-ON-LINE-END). sp154-equal-arcs s45 (live r 14.003, ours 14.616) and
  sp188-horizontal-ends s35: one take each, no solver step I tried gives live's numbers: listed, not fitted.
- SKETCH-SNAP-PRIORITY-CROWDED (P1), eight states, t1 = t2: s2505 and s2523 found (6e795f8ec4, a hidden point left by undo). Play the take
  again with the batch's player (starts.json beside the takes) and see which of s1822, s1914, s2335, s2683, s3045, s3783 are left.
- hm1219-hooksnap s460 (ours PERPENDICULAR, live on the curve 4.8 px off): see whether 46ba638931 (level line's end) changes it.
- one take each, not looked into: ev1213-sketch-circle-rim-on-line-endpoint s17 (live TANGENT, ours COINCIDENT with the end),
  sketch-mirror-box-select s16 (same), ev1213-sketch-line-from-circle-rim-upward s17, te150g-p2 s21, sn152-on-line s25,
  sk28-trim-drag-through-undo s24 (likely the crossway rule), cq173-trim-construction s47.
- Looked into 02:03 to 02:15, not targets: the ellipse rim drags (el466-*, rare-drag s31, pg164-ell-drag-rim): live adds each pointer
  step to the nearest point of the ellipse, so it overshoots by the replay's step size; with fine moves it ends where ours does.
  sktools2-point s153 and a pointer exactly on a circle's 0 deg quadrant (ev1213-sketch-circle-centre-on-other-circle-rim,
  -drag-line-end-onto-circle-rim): live's seam there. hm1217-ellarc-below: the recording's points are wrong (settled 12-17).
  hms1215-none-f s124: another sketch's circle (the app). all5.res was a loaded run: of its 82 takes worse than before, first7
  has all but about ten matching; take the list from all7.res. A geometry difference's first number is not the real one:
  geo.py RES DIR lists what really differs, gd.py DIR TAKE STEP shows before / live / ours.
- Not targets: sketch-offset-circle-inward s10 (two newer takes place the default), hm1224-rare-drag s31, s35, s39 (live's scale 1.5009, 1.5563, 1.5613, through the pointer 1.4541, 1.5547, 1.5558; overshoot depends on
  live's moves), dimown-radius and -diameter (live's dialog lay over those clicks), rim590-touch-*, om400-circle-on-line and
  bk471-* (read a step late), unwake2-chain2 / -chain3 (one setup), sktools-fillet s292 (a line and arc already filleted, picked
  again: live lays a second identical arc on the first, ours refuses), feel-flange s190 and sf468-fillet-then-dims* s44 (Front seen
  edge-on picked by Dimension: the player has no plane picks, the app shows). DIMFIL matches to 0.0001 mm: done.
- The rest by cause: /root/skasm-scratch/takes-by-cause.txt. A difference of the player's counts only once the app shows it.

**8. Waiting for live2** (relay file /root/lead-scratch/relay/live2-c153-0750.md): ELLIPSE-CLICKS, LEVEL-ACROSS-LOW, FILLET-GAP,
DIM-EDGE-ON-PLANE. The third takes are in (21:06): chainarc = t1 (from s174 t1 = t2), rare-drag s126 = t2, ibjoin-3 = t2,
feel-flange = t2, patseed-d and -d3 = t1.

**9. After that:** tell qa and psui through the relay that the player is on main, with the landed shas; psui may ask how to
play edgemid* (the player picks no part edges: the app). Tickets to add or close once replayed: POINT-TOOL-LINGER,
LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433.

**10. Clean up after use (also: ymini ~/noshape-host/skasm-keep; ymini2 wa, wb, all9, mbatch, mb3; spark so, so-*, so5/so6):** agent/skasm-basep and spark playb, base7, app-74, bis; vibe2 ~/tmp/skasm (playe, play3, play4, play5, epp-*, nt, nt-out, va-out, va-g, all1 to all5,
all4-old, app-71 to app-73, g1-*, ab0, ab1, snp, dr); spark app-69, app-70, app-base, ~/tmp/skasm/tk, plb, pl, pa1;
skasm-open's copies on ymini and spark; branches agent/skasm-undo, -l1 to -l3, -rim, -mate, -all; worktree skasm-next once
landed. /root/skasm-scratch/shellcorpus stays: one of the last copies of the Shell corpus.

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
