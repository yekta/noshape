# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 20:06 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **On main:** P1 (the click lost after press, hold, drag) and b12 (d0d76143, 17:28, both of its sentences in the v0.4.118 notes, eight tickets ticked).
- **edgecoin (76b82c9c, worktree skasm-exact; don't touch it) is in the land check since 19:33** (daemon.log on vibe2, `grep -a skasm-exact`). A constraint tool's unused
  copy of a part's edge goes with the tool; a part edge's middle reaches as far with no tool as with one. When it's on main: one sentence for the notes to the lead ("In a
  sketch, a click on a part's edge right after a constraint tool selects the edge again instead of nothing"), tick SKETCH-EDGE-CLICK-AFTER-TOOL, delete vibe2's
  ~/agents/skasm-exact/target (6 GB; keep its src while p9.sh reads the takes there). If it fails: ~/land/results/*-skasm-exact-*.out, fix forward, by 22:00 for the 05:00 cut.
  Stays different in edgecoin t1: s206 (P3), s213, s225 ... s297 (focus, b13).
- **b13 = agent/skasm-b13 (worktree skasm-next), head da15f4dcdd, eighteen commits, all committed, still on the OLD edgecoin (feaaafac36); next cut, not tonight.** The newest five:
  1. 169906393c the rest of the Parallel rule (fixed end passed over, double tie the right end, a joined end slides along the third line): green on spark, 23 of live2's
     pulls as tests. It lands only once live2's second takes agree.
  2. 75a4f8e514 an assembly opened again from the store builds no source of a stored studio: tests green (assembly 192); the time is still to be measured. Before, on
     spark's scissor-lift: 25.6 s with a full store, 29 s without. That the test fails without the fix hasn't been checked.
  3. c539cd7560 tests only: a drawing tool's first click over icons, values and an open box. 4. 4d7f325d6d Offset's arrow within 4 px on screen. 5. 63d576c71d a finished
     pattern's spacing once, where the tool had it (SKETCH-PATTERN-SPACING-TWICE). **3 to 5 have not been compiled or run yet.**
- **Running, don't start again** (watch each unit with systemctl is-active, results in /root/tmp/skasm):
  skasm-tz (spark, building the release CLI, then mq3.py: two openings with an empty store, three with a full one; tz2.txt), then skasm-tq (spark: scene, the pattern,
  a_step_of_a_take and first-click UI tests of 3 to 5; tq.txt); skasm-j2 (ymini2, set aside behind the release's: sketch, scene, first-click, model-core; j2.txt; its waiting copy
  has 3 to 5); skasm-pk2 (ymini 52011: Infento 1dc32b, scissor-lift 2d82a0 and d7ea10, every feature that differs with and without the fix; pk2.txt).
- **After edgecoin is on main:** git rebase --onto origin/main feaaafac36, then the full run: sketch, scene, whole UI crate with no filter, model-core, assembly, ops, clippy, and
  the takes on vibe2 (p9.sh PROGRAM SRC LIST OUT PARTS; lowest priority, pause above load 60 with skasm-unlp's script unlp.sh). List b12f/y27.lst (3,689 = the 2,003 and the 1,686);
  baselines e9.res and ec-unl.res (both edgecoin's build). Look at sketch-offset, sketch-offset-open-chain, sc183-chamfer-drag, sk37-linear-pattern-then-dim-edit, sk38-linear-*.
- **The 1,686 recordings that were in none of my lists have all played on edgecoin's build:** 1,469 match, 124 partly played, 93 differ (ec-unl.res; the takes in unl/). New: the
  pattern's spacing, and P3 SKETCH-POINT-ONTO-CIRCLE-TOP. Read and left: three lines made Parallel (known, no rule), el466-*, cp465*, dimown-*, rim590/rim592 (a click read
  while the circle is still being drawn), used22-* s33/s34 (the player's model), skdim18-circle-rims-normal s19 (an exact tie, live's two takes differ), sh419 s29 (one old
  take whose pointer jumps), tc586-rim-tangent s77 and tr165-* (known kinds, not traced further).
- **Infento 1dc32b (20:01, ymini): 343 of 349 features differ with and without the pick fix, and it isn't the app: our translator** takes the disc of radius 25 for the
  ring of 35 at feature 6 (Extrude 3), since it never read a packed query's side of a circle; everything after it is compared with the wrong hub. Fixed in b13 (da15f4dcdd, with a
  test); unit skasm-rs builds and tests it on ymini (rs.txt) and keeps the release program as skasm-keep/pk/bin-side. Then a ticket of its own: 1dc32b with bin-side,
  and the c2-config-parts-* models (parts-links, -screws, -standoffs, -pulleys, -linear-rail, c2-loft-paths-guides, c2-lofted-basic, cf-transform-pattern use the
  same form). scissor-lift 2d82a0 (171) and d7ea10 (94) differ the same with and without the pick fix. Tell core once the new count is there.
- **The Spline's lost first click: no fault** (constraint icons were shown; the take plays with them hidden since e844260eb5). P1's round 2 on spark is cancelled.
- **live2 still to come:** hm1226-tie-equal, hm1226-tie-block, second takes of the four Parallel takes (change the rule only if they say otherwise), chadrag t2,
  the four bk471 retakes, a text's second click on a free point, a line's end and a corner. REQUESTS.md is closed; relay /root/lead-scratch/relay/live2-c153-0750.md.
- skasm-b17 (app replays) is set aside on spark by the owner's order (~/.slot-aside-first): leave it.

## The 93 of the 1,686 that differ, by cause (20:06; caus.py DIR NAMES in /root/tmp/skasm, d93.txt)

| Cause | Takes | Whose |
| --- | --- | --- |
| A finished pattern's spacing shown twice (sk37-linear-pattern-then-dim-edit) | 1 | skasm, fixed in b13 |
| Offset typed larger than the circle's radius: live keeps the pointer's 1.98 inside, ours makes 5 outside (sketch-offset-too-large-inward) | 1 | skasm, b13's Offset fix may cover it; look in its full run |
| Horizontal on a line whose one end is on another line and whose midpoint is tied (ev1214-session-sketch-heavy s61 and its probe): live puts the free end at the mean of its turn and its drop (55.69, ours 55.07) and also moves the slot beside it by 2.1 mm, for no reason the takes show | 2 | nobody, listed. A plain line with one held end is right in ours |
| A spline's middle point 1 px beside a model's spline edge isn't put on it (rev591-spline-up, -down s77) | 2 | skasm, app replay queued |
| A second length on a line whose first was only confirmed with Enter: live makes it without a value, ours nothing (sketch-dim-overdefine) | 1 | skasm, P3 |
| Mirror, the Origin picked first: live mirrors about the Front plane, ours about the Right (sketch-mirror-about-point-refused) | 1 | skasm, one old take |
| A line parallel to another sketch's 45.4 degree line isn't Parallel to it (hm1218-parx s161) | 2 | the player's: both takes matched in the app 12-23 (SKETCH-PARALLEL-OTHER-SKETCH-WAKE) |
| A point dropped on a circle's top also Vertical (hms1215-none-f): its way passes the centre at 6.5 px, which likely wakes it | 2 | skasm, SKETCH-POINT-ONTO-CIRCLE-TOP, asked of live2 |
| A tilted view: a value's double-click misses in the player, which has no font (ss-sketch-mid-constraint-dim-edits s134) | 1 | the player's; app replay queued |
| Paste lands elsewhere (cp465*) | 4 | the player's: with the pointer over the feature list the copy goes where the pointer last was over the graphics. Live's four copies lie on the straight way from the last hover to the list, 56 to 84 % along (whichever move the browser delivered last); the player jumps to the list with no way between. The app has the rule (cp465-paste-constraints matched there 12-09); app replay of all four queued |
| An ellipse pulled at its rim or axis end gets another size, 0.2 to 3.1 mm (el466) | 6 | nobody, ours stays by ruling; cause found 20:10 (el2.py, el3.py): at each solve live adds the pointer's step to the curve's point nearest the pointer's NEW place, so sideways pulls overshoot, more the fewer of the 21 moves it solves. With 3 to 8 even solves (rim about 20) all eight recorded sizes come out within 0.1 mm; ours puts the curve under the pointer. Ruling 12-26 20:18 (DECISIONS): ours stays, the curve under the pointer; count these 6 as expected. A slow drag asked of live2 (should end at 18.5, not 19.65) only checks it |
| One screen pixel or less (tr165 4, sk39 3, fl458 2, drag16 2, sk36 2, tc583, tc586, tc586b, sk38, ss-drag, bezier) | 19 | nobody, no fault |
| Live's solver turns or moves finished shapes, no rule in the takes (hm1224-rimup: a line up from a rim turned by 15 degrees and the circle moved 2.2 mm; ev1213's rims 6; three lines Parallel 1) | 9 | nobody, listed |
| Read while the shape was still being drawn (rim590 and rim592 6, dimown 6, hooksnap 2, skdim18-matrix, sk35) | 16 | the recording's |
| The recording's tool field or a lost click in old single takes (Construction and Offset read 4; Dimension's click lost 4; chamfer-typed, linear-pattern-typed-count, whose 72 younger takes agree with us, mirror-box-select) | 11 | the recording's |
| Old takes whose pointer jumps to the click (sh419, hole17, rect-r-after-corner, trim-dimensioned, ta1218-vert-f26, offset jump-js) | 6 | the recording's |
| hm1217-ellarc-below (known wrong recording) 2, an exact tie (skdim18-circle-rims-normal) 1, the player's model used22 6 | 9 | known |

## Next

1. Open: 22 + 13 undecided "Show constraints" takes, SPLINE-ARM-DRAG-IN-APP (1 to 2 um), SKETCH-OFFSET-DISTANCE-FROM-CLICK, MEASURE-ARCS-MIN-MAX, SK28-SELECT-FOCUS,
   P3 SKETCH-EDGE-BEHIND-EDGE, SKETCH-EDGE-REACH-HALF-PIXEL, SKETCH-UNSOLVABLE-LINE-STRETCHED. ue470-depth-25 s153 is psui's.
2. Infento's speed: the 37 s of CPU by feature type on a quiet Mac, take only the largest part, time it once in the app.
3. The app replays (skasm-b17) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, SKETCH-POLYGON-ELLIPSE-CONIC, SKETCH-FILLET-ARROW-458, DEPTH-0750,
   SKETCH-LINE-FROM-EDGE-VERTICAL, ASM-SELECT-OTHER-POPUP, ASM-FASTENED-EDGE-ORIENTATION, ASM-INSERT-TWO-CLICKS-ONE-INSTANCE.
4. scissor-lift's second opening: before 25.6 s (29 s without a store); after waits in spark's slot (skasm-tz, tz2.txt), then b13's scene and pattern tests (skasm-tq). ymini2 is away since 20:03. skasm-lab (vibe2, lab/app.txt): sixteen app replays, two at a time (sw210-reverse-chain, sw148-chain, ex135-fixed-part and -rotation added). skasm-nf (spark, nf.txt, after skasm-tq): the store test without and with its fix, then the sketch crate.
5. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.
6. Then the next open sketch and mates tickets by priority, daily work first.

## Clean up (look first, exact names)

- After skasm-rs (starts by timer 23:00 on ymini: the translator's tests with PARITY-CIRCLE-SIDE, keeps pk/bin-side; then recount 1dc32b): ymini agents/skasm-next (48 GB), skasm-keep pk, pk-m.sh, pk.diff, sci, mqw, inf. After b13: ymini2 agents/skasm-next.
- After edgecoin: vibe2 ~/agents/skasm-exact, ~/tmp/skasm/p1/{e9,ec}, ks, bk, b13a, spd. spark ~/tmp/skasm/{p1x, pp, appr, mb17, mdq, dqs}, agents/skasm-exact.
- Tags skasm-b11-pre*, skasm-b8-pre, skasm-pre-trimdrop, skasm-b13-wip, skasm-b13-pre, skasm-edgecoin-pre.

## How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.
