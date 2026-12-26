# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 16:44 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **State at 16:44, newest (the older states below are history where they differ):**
  - **P1 is on main (c385848a).** Round 2 on spark (unit skasm-p1t, waiting) only confirms: `python3 /root/tmp/skasm/p1tab.py 2` after fetching r2-new and r2-old.
  - **b12 = agent/skasm-b12, queued as 35838868, in a land check since 16:42.** Green before: 667 takes (worse only slowcreep t1 s94 and t2 s211, and the four
    bk471 takes at s139 on purpose), sc183-chamfer-drag 3 of 3, crate tests, clippy, 1,458 UI tests. The full UI crate found one real fault, fixed in b12's last commit:
    Offset left with Escape kept the unseen copy of the edge it took (test a_press_right_after_a_jump_takes_what_lies_there); 72 offset takes unchanged after it.
    **My older crate scripts ran only 270 of the UI crate's 1,472 tests: the filters `feel_tests::` and `take_player_tests::` match nothing (they are `ui_tests::feel::`).
    Run the whole crate, no filter** (vibe2: 28 min beside a land check and a second suite; two suites at once wait for each other's GPU lock).
    If it fails: `~/land/results/*-skasm-next-35838868*.out`. **skasm-next holds b13 now:** check out agent/skasm-b12 there before land.sh.
    When it is on main: tick the tickets of the list below (b12), DIM-INSIDE-OUTLINE among them, ask live2 for the four bk471 retakes, tell qa, delete ymini's
    agents/skasm-next (48 GB).
  - **edgecoin on its own = agent/skasm-edgecoin (worktree skasm-exact), 16319b5ae3 and feaaafac36 on b12's b414cf835f:** a constraint tool's (and Offset's) unused copy
    goes with the tool, by Escape or by another tool; a part edge's middle with no tool reaches as with one. Running on vibe2 by themselves: unit skasm-ecb
    (/root/tmp/skasm/ecb.txt: app, clippy, whole UI crate, ends "ecb DONE") and skasm-e9 (e9.log: all 2,003 takes to ~/tmp/skasm/p1/e9/o, then qa's four takes in the
    app, edgecoin's build and main's side by side: ec2.sh, results ~/tmp/skasm/p1/ec/r-new and r-old). Then: rsync e9/o to /root/tmp/skasm/e9, `bash cmpv.sh e9`,
    `python3 cv.py v24n e9` and `cv.py v9 e9`. Green, and b12 on main: land.sh from skasm-exact in a unit (a rebase drops b12's commits), tick SKETCH-EDGE-CLICK-AFTER-TOOL.
    Known to stay different in edgecoin t1: s206 (P3) and s213, s225 ... s297 (focus, fixed in b13).
  - **b13 = agent/skasm-b13 (skasm-next), head d6cbd0fc75, on edgecoin, nine commits, one fix each:** trimmed line's Symmetric, edge-on plane, chamfer drag, value's press
    10.8 px, tile's 20 pixels, a tool pressed with no plane takes the keyboard, arcs at 0.000 mm, Infento's pick, and the chamfer drag limited to lines with loose far ends
    (on a closed outline the corner goes as far as the pointer: sc183 s39). The sketch crate had 289 of 290 green on ymini2; the one red was the new rectangle test's own
    set-up (no ORIGIN there), now a Fix. Unit skasm-b13s (vibe2, b13s.txt, waits for the build slot) runs the sketch crate and clippy on ops. Then: the full run (sketch,
    scene, whole UI crate, model-core, ops, the 2,003 takes with ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, sc183, clippy).
  - **The Spline click, P1 SKETCH-CLICK-LOST-SPLINE-START (qa 16:03, sketch-hover-face s21 and s33): not proven, don't start it yet.** Both plays had the constraints' icons
    shown, live's pictures have them hidden, and a click on an icon would be lost the same way. qa plays both settings (spark 2887818; the take is corrected in e844260eb5).
    Icons hidden and the clicks land: the row closes or drops. Still lost: next after edgecoin. The two lost clicks are over the block's top face; the same clicks on Top work.
  - **Infento's pick fix (b13's 0a13cfd28e, crates/ops/src/parity.rs):** clippy compiles it in skasm-b13s; not run yet. Check on vibe2 with
    `NOSHAPE_PARITY_ONLY=asm-infento-subs NOSHAPE_PARITY_MODELS=$HOME/parity/models NOSHAPE_PARITY_TRACE=1 <ops-bin> parity::parity_models --ignored --nocapture`:
    Studio 1dc32b's Fillet 2 must go from 162.188 mm3 too much to about -5.771. Then the other models with an INTERSECT edge of more than two faces (12 or so, asm-scissor-lift
    among them), before and after. /root/tmp/skasm/isect.py collects the 2,662 packed names (isect.pkl); isect2.py should list the models, but its parser fails on
    every one so far (probably a prefix before the packed value; the format is crates/custom's host/packed.rs). Result to core, no hurry.
  - **The second line's end (lead 14:32):** closed, ours is as live (hm1226-secondend t1: 115 of 115 states). live2 is asked to retake the two old recordings.
  - **Parallel partner (b13 or later, build nothing yet):** hm1226-tie-pardist t1 is in, -parpast being recorded (`python3 /root/tmp/skasm/pard.py NAME` prints each pull).
    Pulled line x 5.2 to 30, partner above it: inside its span (30 or 45 mm above, also with a short pulled line) the partner stays and the line slides level, at either end.
    Long partner (-24.8 to 50.1): left end pulled, it stays; right end pulled, the line turns and the partner keeps its left end. Partner half past the left end
    (-2.8 to 9.1): the line turns at either pull, the partner keeps its left end both times. That speaks against "keeps its far end" when the left end is pulled.
  - Units: skasm-ecb, skasm-e9, skasm-b13s, skasm-p1t (running or waiting); skasm-b17 is set aside on spark.
- **State at 15:26:**
  - **P1 (eb2013f8)** is in a land check (batch of 15:19).
  - **b12 = agent/skasm-b12, 1e6b20a5ec, on top of P1:** the chamfer drag (2a0c1ccafe) is out, in b13 now; DIM-INSIDE-OUTLINE is in with its test (inside,
    outside, both orders, level, upright, slanted, a side already dimensioned). Not compiled yet. Its run waits in ymini's queue: unit skasm-y26,
    /root/tmp/skasm/y26.txt, results skasm-keep/v26: all touched crates, clippy, the 667 takes with Dimension or a drag (b12f/y26.lst, 403 with a drag, all
    chamfer and corner ones among them), sc183-chamfer-drag three times. Then: copy v26/out here, `cv.py v24n` and v20; expected worse only the two slowcreep takes;
    bk471-hole-fillet, -shell-pattern, -drawing-view, -drawing-probe s139 differ on purpose. Green: rebase on main, land.sh in a unit by 23:00.
    ymini's agents/skasm-next (48 GB) is that run's copy: delete it when b12 is on main.
  - **b13 = agent/skasm-b13 (in skasm-next), split, one fix per commit, on b12:** trimmed line's Symmetric, edge-on plane, chamfer drag (must be narrowed to free lines
    first: sc183 s39), value's press 10.8 px, tile's 20 pixels, a constraint tool's unseen copy pruned, middle with no tool, a tool pressed with no plane
    takes the keyboard from the Sketch plane field (edgecoin s213 and seven more), arcs reading 0.000 mm list Min before Max. None compiled but the first two.
    Unit skasm-et (vibe2, old tree without the pruning: "picked before" on the arc must fail there), then skasm-b13a runs the quick tests (b13a.txt).
  - **Parallel partner, an exception (live2 15:14, hm1226-tie-parfree):** partner left or right of the pulled line: the pulled line's end far from it: partner stays, the
    line slides level; the near end: the partner keeps its FAR end. live2's guess: the point nearest the pulled end gives way (the line's own other
    end or one of the partner's). The take that decides comes next. Code: sketch/src/drag_hold.rs `leave_unturned_lines` and `square_shapes`. b13.
  - **asm-infento-subs 1dc32b's Fillet 2 (core 12-26):** its edge query names four faces (the plate's cap, two merges, the boss's side); ours took the whole
    plate face. b13's top commit (crates/ops/src/parity.rs, `extrude_name_from_tree`) takes the one edge those faces share; only when there is exactly one, else as
    before. Not compiled. Check: rebuild Studio 1dc32b (ours 162.188 mm3 too much must drop to core's own 5.771), then the parity models (12 studios' worth of such names,
    asm-scissor-lift too). NOSHAPE_PARITY_TRACE prints the faces. Core rebuilds the slivers itself.
  - hm1226-secondend's scenarios are ready, its live takes not recorded yet.
  - psui: edgemid-face s109 matches (the comparison read EDGE for a Point), `at_edge_midpoint` stays. edgecoin s206 left open: two edges one behind the
    other from above, live takes the lower one (z 0) in all 12 clicks, ours the upper one for the arc with the Midpoint tool (P3, same place seen from above).
- **State at 15:17:**
  - **P1 (eb2013f8) is still queued.** Round 2 on spark as below.
  - **b12's full run (y24, ymini) is done, 15:13, crates green, one take worse:** UI suite, sketch, scene, app-core, assembly, model-data, assembly-ui, ops 0 failed; clippy 0;
    2,003 of 2,003 takes played. Against v20 (cv.py v20 v24n): the only takes worse are hm1225-slowcreep t1
    s94 and t2 s211 (known: each differs from one of live's two takes) and **sc183-chamfer-drag s39, a real step
    back that blocks b12**: it matched in all 24 earlier runs; 2a0c1ccafe (a chamfer's line dragged puts its corner under the pointer) breaks it. A closed
    rectangle's chamfer dragged from (57.5, 37.5) to (50, 30): live's corner stops at (52.59, 32.63), ours goes to (50.12, 30.15). hm1226-chadrag, the
    take behind the commit, has free lines: make the commit hold only there, or else move it to b13, before b12 lands. Better: the five bk471 takes go on from s67/s84. 122 differ as before.
  - **b12 still gets one more commit, DIM-INSIDE-LOOP (daily, on main since 12-11, 1f991c3b8b):** Dimension, two parallel sides of a closed outline picked,
    placed INSIDE it: ours made nothing. live2 answered on 12-23 (live/sketch/dimloop.json) that live always makes it, 14 of 14; our rule was never taken
    out. Rule removed, test `a_two_line_dimension_is_made_inside_their_closed_region_too` (scene). bk471-hole-fillet, -shell-pattern, -drawing-view and
    -drawing-probe s139 made none in live's recording and will differ there (live2 couldn't bring that back): ask for retakes. bk471-sketch-extrude s113
    should then match. It is in b13's WIP commit: split it out, cherry-pick it onto agent/skasm-b12, rebase on main with P1, land by 23:00.
  - **b13 (agent/skasm-b13, checked out in skasm-next; bf6608ca2b is a WIP commit, NOT compiled: split it, one fix per commit):**
    1. Edge-on plane, Dimension's second click (bf352c8f81): its test passes, 369 Dimension takes: none worse than v20 (v8n). Done.
    2. **hm1224-edgecoin's cause (qa: 161 of 182), not the distance from the middle.** With the Midpoint tool the picks agree (live names the middle "EDGE",
       its readout says Point). The rest starts at s218, where the take's undo has taken the tool and the plane away, so the clicks are made with NO tool:
       (a) the arc (s230, s254, s278, s302) takes nothing: a constraint tool's pick leaves an unseen copy of the edge (reference_only) in the sketch,
       Escape pruned it only for Dimension, and the next click takes the copy. Read from the code, not proven yet. Fix: `had_picks` in Escape and
       `picking` in `set_tool` (part_studio/sketch.rs) prune for the constraint tools too. (b) the line at 1073 (s242): with no tool the middle reaches as
       far as with the tools (1073 in, 1072 out): `at_tool_midpoint` in behaviors.rs and `middle_with_no_tool`.
       Test: feel_tests `a_click_with_no_tool_takes_a_part_edges_middle_or_the_edge` (fresh, picked before, plane again).
    3. A constraint tile's box is half open (`glyph_under`): arcprofile s170, a press right below the tile drags the arc.
    4. PressHold::BOX_PX 11 -> 10.8: a value dragged 12 px in the first half second (hm1226-valueslow2 s138, s208, s278): live keeps the next click, ours
       lost it. The same lines are in P1, so rebase with care.
  - **Running: skasm-et** (vibe2, waits for bool's build slot; et.txt): the test of 2. and its neighbours. Its source has the dimension fix, (b), 3 and 4, but on purpose
    NOT the pruning: "picked before" on the arc must fail there, which proves (a). Then rb.sh again with the pruning.
  - **Then b13's full run on ymini2** (y24-m.sh as model, without app-core, assembly, data, ops): sketch, scene, UI, 2,003 takes, clippy.
  - **live2's new takes, played with b13 (`nt.sh` on vibe2, `cmpn.sh nto2` here, takes laid into /root/tmp/skasm/ovl):** tie-perpfree t1 matches (224 states); tie-perpon
    t1: all 16 pulls within 0.07 mm, so the rule holds for Perpendicular in 32 of 32; it differs only in which line turns by 0.1 degree when the
    constraint is added (asked live2 at 15:10 with a partner 12 degrees off). tilemargin-on t1 matches (261). valueslow2 t1: see 4; s218 (a Point) live once
    lost, twice kept. Parallel (parfree, paron) and hm1226-secondend still to come.
  - Local disk: old batches b7q to b17q, v17q, v19, v23n, v5n, v6n, all9, wx-* deleted (their .res files stay); /root/tmp/skasm is at 1.5 GB.
- **State at 14:56, newer than everything below:**
  - **P1 is QUEUED to land, alone: eb2013f8 (queued 14:53, five commits, worktree skasm-exact, branch agent/skasm-p1; clippy precheck green).** If it fails: `~/land/results/*-skasm-exact-eb2013f8*.out` on vibe2, fix, land.sh again; by 20:00.
  - **Round 1 on spark (done 14:47), selected entities after the step, live / P1 / main:**

    | take, step | live | P1 | main |
    |---|---|---|---|
    | holdstart t2 s124 | 1 | 1 | 1 |
    | s138 | 0 | 0 | 0 |
    | s208 | 1 | 1 | **0** |
    | s222 | 0 | 0 | 0 |
    | s250, s264, s278, s292, s320 | 1 | 1 | 1 |
    | s306 | 0 | 0 | **1** |
    | holdstart t2, whole take | | **228 of 228 states match** | 216 of 228 |
    | slowplane t1, whole take | | 202 of 214, first s307 | the same (SKETCH-SLOW-DRAG-VERTICAL, fixed in b12) |
    | valueslow t1, whole take | | 112 of 112 match | not played |

  - **Round 2 (spark ticket 1620193, after qa's mustB, about 16:45; unit skasm-p1t, slot-2.log ends with "p1r 2 DONE") only confirms:** holdstart t2 s124 and s208 select, s138, s222, s306 lost; slowplane first differs at s307 on both; valueslow t2 matches. Table: rsync r2-new and r2-old from spark ~/tmp/skasm/p1x to /root/tmp/skasm/p1x, `python3 /root/tmp/skasm/p1tab.py 2`. If s124 or s208 is lost, or s138 or s222 selects: stop the land and tell the lead.
  - **b12 (agent/skasm-b12, 2ecac792aa, NOT checked out: skasm-next holds b13):** one commit more than y24 tests, a scenario setting only (sketch-hover-glyph-states with Show constraints on). Its full run **y24 waits on ymini** (y24.txt, results skasm-keep/v24, 2,003 takes, clippy at the end). Then rsync to /root/tmp/skasm/v24n, `cmpv.sh v24n`, `cv.py v20 v24n`; rebase on main with P1 in, land by 23:00.
  - **b13 (agent/skasm-b13, bf352c8f81, on b12, checked out in skasm-next):**
    1. A trimmed line keeps the Symmetric with its copy: its tests green, 150 trim and mirror takes no worse than v20 (v7n; arcprofile goes on from s151 to s170).
    2. A Dimension's second click on a plane seen edge on picks the plane, also for a line level with it (hm1224-lowlevel s539 twice; the rule against it came from a misread old take). Test `the_dimensions_second_click_on_an_edge_on_planes_trace_picks_the_plane`. **Not compiled yet: unit skasm-p8 on vibe2 runs it and 369 Dimension takes** (p8.txt; takes in ~/tmp/skasm/p1/p8/o there, compare as v8n with v20). Don't switch branches until p8 has built.
  - **Next in b13:** arcprofile s170 (also in v20): the press on the arc's rim at (1101, 573) goes to a Tangent tile whose centre is 10 px above it, exactly on the tile's edge; live drags the arc. Show constraints was on in live, its pictures are gone. Look at `glyph_under` (part_studio/sketch.rs:978): is the 20 px box half open, as live's tile in hm-glyph-states (pixels 1411 to 1430)?
  - **Looked through, no code:** SK28-SELECT-FOCUS (four-corners is live's one-off: 90 other corner clicks are taken; the others are single states that match at the next step); SKETCH-EDGE-REACH-HALF-PIXEL (half a pixel only); tx161-undo s33 (our redo, DECISIONS 12-14); roundval-mm s104 (the player's edges only, the app's reach agrees).
  - Chamfer drag matches in every state while dragged; left: live moves one free end 0.4 mm at the release (hm1226-chadrag--t1 s367), not fitted.
  - **live2, 14:44 (hm1226-tie-perpfree t1):** a partner tied only by Perpendicular with a free end never moves in 16 pulls; the pulled line stays level, its other end keeps x and takes the new height. As in tieend; play the take against b12 once it is landed. Third line, then Parallel follow.
  - **SKETCH-SECOND-LINE-END-NOT-TIED (lead 14:32, P1):** live's own recordings disagree, see the ticket. live2 plays hm1226-secondend (three ways of moving, two takes), answer in the relay file. In small steps ours ties the end; lead 14:48: into b12 only if the rule is small and proven by replays, otherwise b13.
  - **live2 on the 44 takes marked "Show constraints on" by date:** seven more were wrong (530d714945); 22 have no pictures left, 13 undecided (relay file). Tile margins: second takes last in live2's queue, not needed for b12; the margin run (mg, 352 takes) is done and removed from vibe2.
  - Lead 14:22: runs on vibe2 use at most 4 processes at nice 19 (p6.sh is set so). Print only differing fields: `dd.py TAKE STEP`, `cv.py OLD NEW` in /root/tmp/skasm.
  - Units still running: skasm-p1t (spark, round 2), skasm-y24 (ymini), skasm-p8 (vibe2), skasm-b17 (set aside on spark).
  - What is left in the player's list was gone through at 14:28: the rest are the player's limits (no part edges), last digits, or takes where live disagrees with itself (hm1223-chainarc, feel-tilted s97: no rule in the grid).

- **FIRST: P1, the click lost after press, 0.4 s hold, drag (lead 13:06 to 13:44): land by 20:00 on 12-26, alone, for the 05:00 cut.** holdstart t2, live / v0.4.117 / v0.4.116: s124 and s208 selects / lost / selects; s138 and s222 lost / lost / selects; s306 lost / selects / selects.
  - Branch **agent/skasm-p1, worktree skasm-exact**, five commits on main of 13:43 (skasm-ray is on main, c797abdd): moves timed by the OS's event times (vendored gpui on all three systems: the cut's CI run must cover it), a value dragged from a long press loses the next click, the take player with the stall test, a value's limit is 11 px (live2 hm1226-valueslow t1 = t2, settled 14:00: 9 px lost, 14 kept, at 10 px a value loses it and a Point doesn't; points and lines stay at 7), the replay's clock per thread.
  - **ymini2, first run (14:07):** core 136, scene 705, app green; the UI suite 1,457 ok, **1 failed: a_stall_as_a_drag_starts_keeps_the_next_click**, without any stall. A fault of the tests, not the app: the replay's clock was one counter for the whole process and the player tests beside it moved it on. Now thread-local; **second run (unit skasm-p1mr, p1m.txt: scene, ui, app) must be green before the land.**
  - **Spark:** P1's app is built (13:48, with the 11 px, without the clock commit, which changes nothing in the app). Tickets p1r 1 and 2 wait behind qa's mustA (unit skasm-p1t, ~/tmp/skasm/p1x/slot-1.log, slot-2.log); each round now also plays hm1226-valueslow (t1 in round 1, t2 in 2). Good when s124 and s208 select, s138, s222, s306 are lost, s250 to s320's other value drags select, slowplane is no worse than main's app, and valueslow loses only the 3, 6 and 15 s ones. Then `tools/tiers/land.sh` from skasm-exact in a unit.
  - hm1225-slowcreep t1 s94 and t2 s211 differ from one of live's two takes each, where live's takes differ from each other (5 to 8 px at half a second).
- **Lead 13:40, in force:** "your P1 goes first everywhere: spark 1618687 and 1620193 right after qa's mustA (about 14:25), ymini2 26372 as the next job. From qa's mustA, not new (v0.4.116's solver does the same on all 28 pulls): in tieend t1/t2 and unturned2 t1, when a line is pulled, a partner tied to it only by Parallel or Perpendicular turns about the wrong end, or turns where live leaves it alone. qa files the ticket; it is P1 for b12 after the lost click, since pulling lines is everyday work."
  - The app for the two spark tickets still has to be built (build queue 1798291816607304161.1631825, last of seven at 13:34): if a ticket says "no app", queue it again (`~/tmp/skasm/p1t.sh`).
  - The pulled line: b12 already holds five commits on just this (5cd53d569a, ec3e975bd8, def0f2876b, fe8ea75e9f, fb030dc4b9 before the rebase; hm1225-unturned, tieend). qa's mustA played main, without them. **In b12's run on ymini2 (y23, take player) tieend t1, t2 (224 states) and unturned2 t1, t2 (474) all match live**, so the fix is in b12 already. To do: tell the lead and qa, tick qa's ticket when b12 lands, and have the app play them once.
- **The rest of b12 (queue by 23:00):** agent/skasm-b12, worktree skasm-next, on agent/skasm-p1 as of 13:59 (without its clock commit: rebase once P1 is on main), all committed. Sketch 288 and 79, scene 715 green (vibe2, 14:06). **Both faults of p5 are out:**
  1. **Perpendicular:** a line started plumb with one line's woken middle, beside the line, is Perpendicular (sk28 s24); plumb with the Origin (hm1218-arcs s61, hm1223-arcsdrag s57) or passing another line's middle on the same plumb (hm1218-arcs s207, arcsdrag s169) Vertical. In the player all six and sk28 are where they were or better.
  2. **sk28 s24's line:** the take's settings were wrong, not the app: the 12-15 audit (d5a5e45ffb) gave it Show constraints on by its date, live's own pictures of it show no tile. Default now, the line is drawn; the tile rule made for it (`passing_tiles`) is out again, the test compares the entities too. **44 more takes were marked by date** (/root/tmp/skasm/showon.lst; sketch-hover-construction-states shows no tile either): live2 asked to check them (13:51).
  3. **The four drag takes** (sc183-fillet-drag-arc, ses-slotplate2, armdrag2-f3, splhandle): the player's fault, its first drag move came with the press and dragged nothing. It now comes as late as live's; all four match again.
  4. **New:** a chamfer's line dragged puts the corner under the pointer, free lines keep their far ends (live2 hm1226-chadrag--t1, raw in /root/live2-scratch/l24/rt; second take later today; hm1225-rare-edit s115). A lone Point tied level with a line's end takes the Origin's level (hm1225-levelpull t2 s398); only a Point tied to nothing doesn't.
  5. **Running: p6** (vibe2, unit skasm-p6, p6.txt, v6n.res): p5's 218 takes, 56 with chamfers or lone Points, then chadrag and valueslow (last lines of p6.txt, by cn.py). Compare v6n.res with v20.res; nothing may be worse but slowcreep and "partly played" ones.
  6. y24 (ymini) runs with the two old faults in it: its crate results still count. b12 needs one more full run of all takes on its final state, clippy, then land.
  7. **Pulled lines (lead 13:40):** hm1226-tieend t1/t2 (224 states) and hm1226-unturned2 t1/t2 (474) match in b12's player (y23); live2 records four more pairs (hm1226-tie-parfree, -paron, -perpfree, -perpon): play them (`nt.sh` on vibe2 plays live2's raw takes from ~/tmp/skasm/nt), and have the app play tieend and unturned2 t1 once.
  8. The six ev1212-*-undo-redo takes (a Concentric on a boss's top) need the app's replay, the player has no part edges there.
- **b11 is on main (d3d4292462, 12-26 11:07)**, tickets ticked, qa told (11:28). qa plays te150e-r1b, -r2b, hm1221-userflow2, ue470-depth-25 and ue470-point-on-front on main from 11:45 and writes only if one fails; a fix must be in by 12:30, or the lead takes b11 out of the 17:00 cut.
- **CLI result store: on main (b6e785ac71).** Its test fails without the store half of the fix; the wait at the process's end has no test that catches it.
- **Running, don't start again (units here, results /root/tmp/skasm/NAME.txt):** `skasm-p1t` (spark's two tickets), `skasm-p1mr` (ymini2, P1's second run, p1m.txt), `skasm-p6` (vibe2, p6.txt), `skasm-y24` (ymini, y24.txt), `skasm-mg` (vibe2's slot, behind qa), `skasm-b17` (spark, set aside). `gap.sh SCRIPT` runs a script once no land check runs on vibe2.
- **agent/skasm-ray is on main (c797abdd, 13:41).**
- **scissor-lift (y22, 13:35):** 29.2 to 31.5 s without the store, **25.3 to 25.7 s with it** (live 8.3 to 10.7). First find why the store hardly helps: ymini skasm-keep/sci (filled.txt and empty.txt are samples, prof.log the features; 27 and 20 MB, never read whole).
- **infento, less checking (agent/skasm-ray, worktree skasm-exact, now 1 commit, a9d41ed827 on 5bb6bf5190's parent):** the kernel's ray check gave nothing on any feature, so it is out (tag skasm-raycheck). What stays: a solid only moved or grouped isn't checked again (Transform 1 284 ms to under 170, the only measured gain). Land it alone when y22's tests are green.
- **infento with the store (y22, 13:16, load 4 to 6):** 2.05 to 2.33 s; without it 12.7 to 14.3 s; live 8.9 to 11.3 s. In the ticket and told to the lead. Only the first opening is slower than live.
- **Three lines made Parallel (live2, hm1226-par3g-*):** all free: the line drawn first keeps its direction, the others turn about their middles (in b12, `parallel_kept`). Two held at both ends: the first drawn of those (hm1225-par3-drawn321, in b12). Held at one end no rule yet, ours averages as before: line 1 on the Origin: line 3 stays; 1 and 2 held: line 1; all three: line 3. Asked 11:30: five cells (hm1226-par3g-va to -ve), after origin2 and the four-line takes.
- **Deleted named position:** done in b12 (`own()` in eval.rs, tested: the parts follow the subassembly), as hm1226-nplock3.
- **The longer player's differences (268 of 4,094 in b17q.res), grouped 09:30:**
  - traced (v18tr, `show18.py TAKE:STEP`): the six ev1212-*boss* takes are the player's (no picture of the parts, the app matches); sk1216-inf-mid-origin s85: 6 px from the Origin and 8 from a midpoint live takes the Origin, ours a place level with it on the line; **sketch-dim-ellipse-axes s17, ours, next to fix (daily):** in the tilted view a Dimension click on the ellipse's top (0, 15) picks the Right plane, live the ellipse (then MAJOR_DIAMETER); cc153-ellipse-dim-top, the same seen square on, matches. `sketch_pick_at` (sketch.rs) returns nothing there although the rim (minor 15.2957) lies under the pixel. First step: print sketch_pick_at and the hovered reference in `ui_pick_dump`, play that take with NOSHAPE_SNAP_TRACE after y19; hm1223-feel-flange s216 another tile lies under the pixel; hm1219-sktools2-point s153, hm1220-ptcircref s127: one constraint in crowded places.
  - not targets: hm1217-walkmidsq and ibjoin-3 (live's takes disagree), hm1223-chainarc, ev1214-probe-dim-line-*, ev1212-revolve-remove-groove-*, hm1219-sktools-fillet (a fillet over a fillet), hm1223-feel-hook s240 (a 0 mm dimension between crossing arcs), sketch-offset-circle-inward s10 (live's hover was stale), hm1219-sktools3-use (each used line twice).
  - small, open: hm1218-arcs, -arcs-sk, hm1223-arcsdrag (a free point moves 0.011 mm), ev1214-*sketch-heavy* s61, hm1219-sktools3-intersect.
  - own.py lists picks whose owner differs from live's: nothing new.
- **infento's first opening:** 12.5 to 15.6 s (release CLI, a Mac at load 6 to 11), live 8.9 to 11.3 s. Studio 1dc32b alone is 12.4 s of 14.6: its features run one after another, 2.8 cores busy; OCCT's Boolean 4.5 s, fillets 1.9, unify 1.5, drafts 1.5, has_inside_out_solid 0.95. To do on a quiet Mac: the release app three times without the store and three times with it.
- **Differing takes gone through again (v19.res, 134):** all but the ellipse, par3 and roundval-mm s104 (a dimension placed 6 px beside the block's edge picks the edge in ours) are listed as not targets, crowded places, or need the app (dov357-line-origin s34, sk547-* s15, ev1214-session-hover-on-selected s30: part edges).

- **infento, where the time goes (prof.log, Studio 1dc32b, 11.0 s):** six features take 6.0 s: Extrude 51 1.55, Draft 1 1.35, Fillet 5 0.98, Boolean 2 0.78, Boolean 4 0.74, Extrude 52 0.56 (it changes nothing). Unit skasm-ray (ymini, running or waiting) times agent/skasm-ray against main, three runs each (ray.txt).
- Scores to write into TICKETS.md with b11's ticks: sp466-* and ar466-3pt-inference match (DEPTH-0252-SKETCH done), tf203-* match, all ue470 takes match in the player at s102 (UE470: judge in the app); us201-extend-to-used and -tangent-circle s62 stay.

## Next

1. The P1 above, landed by 20:00, then s306. Then the rest of b12 (list above): tests green, one more full run, clippy, queue by 23:00; tick SKETCH-LINE-OVER-LEVEL-LINES, SKETCH-SLOW-DRAG-VERTICAL, SKETCH-SPLIT-PERPENDICULAR, LEVEL-PULL-ONTO-AXIS, TRANSFORM-FOCUS-AFTER-DRAG (tr185-dim-line), SPLINE-ARM-DRAG-IN-APP, SKETCH-OFFSET-DISTANCE-FROM-CLICK where the takes match.
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. ASM-SELECT-OTHER-POPUP: the popup is in ours since 11-26; asm-face-menu-select-other is in appr.lst to judge it.
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up (look first, exact names)

When b12 is on main: vibe2 ~/tmp/skasm/p1 and ~/tmp/skasm/mg (a 519 MB player); ymini2 skasm-keep v23, y23.lst; tag skasm-b12-pre2; vibe2 ~/agents/skasm-next (new since 12:01); ymini2 skasm-keep z1, z1d, z1d.lst, z1.sh, v19, v20, y19.*, y20.*, e1*, e2*, o1*, y18m.sh; ymini skasm-keep ray, ray-m.sh, v21, y21-m.sh, mqw, inf (after core), y22-m.sh, sci, agents/skasm-exact; agents/skasm-next on both Macs; vibe2 ~/tmp/skasm/spd (infento and scissor-lift timing); spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs and agents/skasm-next's target; tags skasm-b12-pre, skasm-raycheck.

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
