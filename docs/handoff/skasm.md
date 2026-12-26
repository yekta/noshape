# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 21:01 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **On main:** P1 (the click lost after press, hold, drag) and b12 (d0d76143, 17:28, both of its sentences in the v0.4.118 notes, eight tickets ticked).
- **edgecoin is on main** (20:25: 48ee9be753, 6292bb20d7), ticket ticked, worktree and host copy gone. Stays different in edgecoin t1: s206 (P3), s213, s225 ... s297 (focus, b13).
- **b13 = agent/skasm-b13 (worktree skasm-next), twenty commits, head 29ef33a122, rebased on main at 21:05; next cut.** What isn't proven yet:
  1. The Parallel rule is **final and compared with the code (21:05): all four points match** (nearest before the pull, a tie within 0.01 mm; a fixed end left out, one on a third line
     stays in; the partner's at a tie, of its two the right one; the giving end at the foot of the perpendicular, the partner's other end still). Tests hold live's pulls. The slide along
     a third line (parfree, paron, pardist, parpast) has one take each: kept as it is, second takes tonight.
  2. An assembly opened again from the store builds no source of a stored studio: assembly 192 green; the time after is still to be measured (before, on spark's
     scissor-lift: 25.6 s with a full store, 29 s without). skasm-nf checks that its test fails without the fix.
  3. Not compiled or run yet: a drawing tool's first click (tests only), Offset's arrow within 4 px, a pattern's spacing once, the packed query's circle side
     (Infento), and new: a value in a tilted view takes the pointer over live's plate, slanted with the sketch (3a6dd21d67, SKETCH-TILTED-VALUE-MISSED), and a model pick kept after a sketch's check mark (29ef33a122).
- **Running, don't start again** (systemctl is-active, results in /root/tmp/skasm): **timer skasm-j5, 01:05 on 12-27, ymini2: b13's
  full check in one ticket** (sketch, scene, render's labels, the UI tests b13 touches, clippy of the seven crates; at most 40 minutes, 4 jobs, peak memory logged, a part is skipped and says
  SKIPPED when the time is out; j5.txt; the lead: only once the 05:00 candidate is picked; skasm-j3 and -j4 were withdrawn for it);
  skasm-tz (spark: scissor-lift after, tz2.txt), then skasm-nf (spark: the store test without and with its fix, sketch; nf.txt); skasm-labq (vibe2: what is
  left of the app replays, in rounds, none above load 60; lab/app2.txt, the list left.txt on vibe2); timer skasm-rs (ymini 23:00:30: ops `parity::`, keeps bin-side).
- **Then b13's full run:** whole UI crate with no filter, model-core, assembly, ops, and the takes on vibe2 (p9.sh PROGRAM SRC LIST OUT PARTS; lowest priority, pause above load 60).
  List b12f/y27.lst (3,689 = the 2,003 and the 1,686); baselines e9.res and ec-unl.res (both edgecoin's build). Look at sketch-offset, sketch-offset-open-chain,
  sketch-offset-too-large-inward, sc183-chamfer-drag, sk37-linear-pattern-then-dim-edit, sk38-linear-*, and every take with a value in a tilted view.
- **Branch agent/skasm-perp (worktree skasm-perp, on top of b13), 21:55:** Perpendicular on a line whose foot is on a third line (`turn_tied_line`, crates/sketch/src/constructive.rs; test
  a_line_whose_foot_is_on_a_third_turns_onto_a_perpendicular_as_live); the take player finds a sketch's region under a click in a feature's dialog (its regions are shown 1 um above the plane, the
  player took 0.1 um): about 80 takes that stop "in a dialog" should play on (hm1218-vperp, -bracket, ue470-*). Unit skasm-pq (ymini2, short: the sketch crate and its clippy; pq.txt). Play the
  "partly played" ones of e9.res again with it after b13's full run, not before: its baseline has the old player.
- **State at 22:10:** all worktrees committed (skasm-next 29ef33a122 = b13, skasm-perp 23fdbb40e1, neither run yet in their last commits). skasm-tz and skasm-nf still wait in spark's slot, skasm-pq on
  ymini2, skasm-labq on vibe2 (16 takes in left.txt, the last three hm1218-vperp--t1, -vperp2--t1, -bracket--t1). Next: read tz2.txt (scissor-lift's time after, before 25.6 s; report it to the lead at once),
  pq.txt (fix skasm-perp if red), then rs.txt after 23:00 and settle INFENTO-MORE-ERRORS, then j5.txt after 01:05. In f0eedd compare Extrude 6 to Transform 5 first (live: 7, 9, 17, 22, 22 faces),
  then Extrude 10 (33) and Fillet 1 (53) before Fillet 2 (79). Scripts: /root/tmp/skasm/inf3 (q.py and lv.py by feature number, refs.py by live's index).
- **skasm-rs (ymini 23:00) also runs f0eedd, 74d3d6 and 1dc32b and eight c2-* models with bin-side against bin-new** (rs.txt: `DIFF` counts and the first seven; full in skasm-keep/pk/*.side.diff.log). What
  differs before a fillet is ours or the translator's; a fillet that alone differs goes to core or bool with its cause (INFENTO-MORE-ERRORS). spark's agents/skasm-exact is deleted (21:47).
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
- **live2 still to come:** second takes of parfree, paron, pardist, parpast (the ties and tie-block are final), chadrag t2,
  the four bk471 retakes, a text's second click on a free point, a line's end and a corner. REQUESTS.md is closed; relay /root/lead-scratch/relay/live2-c153-0750.md.
- skasm-b17 (app replays) is set aside on spark by the owner's order (~/.slot-aside-first): leave it.

## The 93 of the 1,686 that differ, by cause (20:06; caus.py DIR NAMES in /root/tmp/skasm, d93.txt)

| Cause | Takes | Whose |
| --- | --- | --- |
| A finished pattern's spacing shown twice (sk37-linear-pattern-then-dim-edit) | 1 | skasm, fixed in b13 |
| Offset typed larger than the circle's radius: live keeps the pointer's 1.98 inside, ours makes 5 outside (sketch-offset-too-large-inward) | 1 | skasm, b13's Offset fix may cover it; look in its full run |
| Horizontal on a line whose one end is on another line and whose midpoint is tied (ev1214-session-sketch-heavy s61 and its probe): live puts the free end at the mean of its turn and its drop (55.69, ours 55.07) and also moves the slot beside it by 2.1 mm, for no reason the takes show | 2 | nobody, listed. A plain line with one held end is right in ours |
| A spline's middle point 1 px beside a model's spline edge isn't put on it (rev591-spline-up, -down s77) | 2 | the player's: -down matches in the app (141 states, 20:50) |
| A second length on a line whose first was only confirmed with Enter: live makes it without a value, ours nothing (sketch-dim-overdefine) | 1 | skasm, P3 |
| Mirror, the Origin picked first (sketch-mirror-about-point-refused) | 1 | the player's: matches in the app (18 states, 20:48) |
| A line parallel to another sketch's 45.4 degree line isn't Parallel to it (hm1218-parx s161) | 2 | the player's: both takes matched in the app 12-23 (SKETCH-PARALLEL-OTHER-SKETCH-WAKE) |
| A point dropped on a circle's top also Vertical (hms1215-none-f): its way passes the centre at 6.5 px, which likely wakes it | 2 | skasm, SKETCH-POINT-ONTO-CIRCLE-TOP, asked of live2 |
| A tilted view: a value's double-click misses, in the app too (ss-sketch-mid-constraint-dim-edits s134) | 1 | skasm, fixed in b13: the hit box was upright and 4 px round the text, live's is slanted and about 10 px |
| Paste lands elsewhere (cp465*) | 4 | the player's: three match in the app (69 states each, 20:50), the fourth queued |
| An ellipse pulled at its rim or axis end gets another size, 0.2 to 3.1 mm (el466) | 6 | nobody, ours stays by ruling; cause found 20:10 (el2.py, el3.py): at each solve live adds the pointer's step to the curve's point nearest the pointer's NEW place, so sideways pulls overshoot, more the fewer of the 21 moves it solves. With 3 to 8 even solves (rim about 20) all eight recorded sizes come out within 0.1 mm; ours puts the curve under the pointer. Ruling 12-26 20:18 (DECISIONS): ours stays, the curve under the pointer; count these 6 as expected. A slow drag asked of live2 (should end at 18.5, not 19.65) only checks it |
| One screen pixel or less (tr165 4, sk39 3, fl458 2, drag16 2, sk36 2, tc583, tc586, tc586b, sk38, ss-drag, bezier) | 19 | nobody, no fault |
| Live's solver turns or moves finished shapes, no rule in the takes (hm1224-rimup: a line up from a rim turned by 15 degrees and the circle moved 2.2 mm; ev1213's rims 6; three lines Parallel 1) | 9 | nobody, listed |
| Read while the shape was still being drawn (rim590 and rim592 6, dimown 6, hooksnap 2, skdim18-matrix, sk35) | 16 | the recording's |
| The recording's tool field or a lost click in old single takes (Construction and Offset read 4; Dimension's click lost 4; chamfer-typed, linear-pattern-typed-count, whose 72 younger takes agree with us, mirror-box-select) | 11 | the recording's |
| Old takes whose pointer jumps to the click (sh419, hole17, rect-r-after-corner, trim-dimensioned, ta1218-vert-f26, offset jump-js) | 6 | the recording's |
| hm1217-ellarc-below (known wrong recording) 2, an exact tie (skdim18-circle-rims-normal) 1, the player's model used22 6 | 9 | known |

## 22:23

- agent/skasm-perp (on b13, head d8c3d72741) also has: Dimension takes a rim in the line's box (SKETCH-DIMENSION-RIM-DIAGONAL), the player chooses rows of the sketch's
  right-click menus. Its sketch tests are unit skasm-pq, its UI tests and clippy skasm-pu (after pq, ymini2; pu.txt).
- vibe2's app replays (skasm-labq, lab/left.txt) also hold the takes of ASM-MATE-DRAG-433, ASM-INSERT-TWO-CLICKS (spline-part-ok), drw431-dim-frame-edge, ex135-*: close those tickets by them.
- tk.py FIRST LAST in /root/tmp/skasm: the takes named in those lines of TICKETS.md with their newest results; tk2.txt: all open tickets.

## Next

1. Open: SKETCH-OFFSET-DISTANCE-FROM-CLICK, MEASURE-ARCS-MIN-MAX (the 22 + 13 "Show constraints" takes can't be decided: no pictures left, live2),
   P3 SKETCH-EDGE-BEHIND-EDGE, SKETCH-UNSOLVABLE-LINE-STRETCHED. ue470-depth-25 s153 is psui's.
2. Infento's speed: the 37 s of CPU by feature type on a quiet Mac, take only the largest part, time it once in the app.
3. The app replays (skasm-b17) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, SKETCH-POLYGON-ELLIPSE-CONIC, SKETCH-FILLET-ARROW-458, DEPTH-0750,
   SKETCH-LINE-FROM-EDGE-VERTICAL, ASM-SELECT-OTHER-POPUP, ASM-FASTENED-EDGE-ORIENTATION, ASM-INSERT-TWO-CLICKS-ONE-INSTANCE.
4. scissor-lift's second opening: before 25.6 s (29 s without a store); after waits in spark's slot (skasm-tz, tz2.txt). skasm-lab (vibe2, lab/app.txt): sixteen app replays, two at a time (sw210-reverse-chain, sw148-chain, ex135-fixed-part and -rotation added). skasm-nf (spark, nf.txt, after skasm-tq): the store test without and with its fix, then the sketch crate.
5. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.
6. Then the next open sketch and mates tickets by priority, daily work first.

## Clean up (look first, exact names)

- After skasm-rs (starts by timer 23:00 on ymini: the translator's tests with PARITY-CIRCLE-SIDE, keeps pk/bin-side; then recount 1dc32b): ymini agents/skasm-next (48 GB), skasm-keep pk, pk-m.sh, pk.diff, sci, mqw, inf. After b13: ymini2 agents/skasm-next.
- After b13's full run: vibe2 ~/tmp/skasm/p1/{e9,ec}, ks, bk, b13a, spd. spark ~/tmp/skasm/{p1x, pp, appr, mb17, mdq, dqs}, agents/skasm-exact.
- Tags skasm-b11-pre*, skasm-b8-pre, skasm-pre-trimdrop, skasm-b13-wip, skasm-b13-pre, skasm-b13-pre2.

## How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.
