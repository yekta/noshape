# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 01:15 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **FIRST (lead, 12-27, from the user's own bug report): the split bugs** (docs/TICKETS.md "lead 12-27"; cases in /root/keep/lead/goggles-1227/*.fs). Live's answers are in, read twice alike: behaviours.md, last
  section, and the relay at 00:42 and 00:56. **agent/skasm-split (worktree skasm-next, on b13), three commits, head 9e24e8f44f, all written, none run yet:**
  1. P0: a query evaluated after opSplitPart names one piece; one evaluated before finds nothing (KEEP_FRONT / KEEP_BACK and a Boolean that cuts in two as well); a picked part (`definition.part`, cf-part-draft)
     and startTracking find every piece. `pick`, `split_body` in custom/host/mod.rs, `from_ref_with_pieces` in query.rs, `query_of_picks` for run.rs.
  2. P1: both pieces carry the body's attributes (`copy_attributes` in ops.rs). 3. P2: a sheet ending inside the body throws SPLIT_FAILED; a miss was already the operation's INFO, as live.
  - Tests in crates/model/tests/custom_features.rs: a_query_evaluated_after_a_split…, a_picked_part_finds…, both_pieces_of_a_split…, a_split_that_cuts_nothing….
  - Unit **skasm-spl2** (vibe2, spl2.txt, logs ~/tmp/skasm/spl): these tests (FEWDONE), both crates whole (ALLDONE), clippy (CLIPPYDONE). Then unit **skasm-spm** (spm.txt; ~/keep/skasm/split): all 47 cf-* models
    before (base) and after (new), SPMDONE; no model may get more DIFF with new, cf-part-draft above all. Leave skasm-next's tree alone until spm has printed BUILT. Clean: land.sh from skasm-next, after b13.
  - Live's answers were read twice alike; live2 took back only the reading "std Split gives INFO with both sheets" (its query took the default planes too), a new one comes in the relay. Our core Split has an error for a
    tool that reaches part way in: compare then.
  - **Next commit on this branch (after spm's BUILT):** opSplitPart with a planar FACE as tool, live2 01:10 (one run, a second follows): without useTrimmed always the whole plane, also when the face lies beside the
    block; useTrimmed: beside = INFO SPLIT_NO_CHANGE, over a part = SPLIT_FAILED, over all = cut. A sheet BODY is never extended.
  - Seen beside it, not done, tickets to write when it lands: qCreatedBy(split, BODY) finds a piece in ours, none in live; a face or edge a cut changed has a new transient id in live (the old query finds 0), ours
    still finds it; opSplitPart with a planar FACE as tool must cut as its whole plane unless useTrimmed (std's own text; the core Split does it in `resolve_tool`, opSplitPart takes the trimmed face, and ignores
    keepType for it).
- **b13 = agent/skasm-b13, twenty commits, in its own short-lived worktree /root/projects/noshape-wt/skasm-b13:** checked on ymini2, all green but one new test, which was wrong itself (Enter alone doesn't leave the
  Spline tool): fixed, not run alone (its ymini2 ticket was set aside; the land queue runs the whole UI crate). **Precheck clean, in the land queue since 01:14 (not on main yet; look in ~/land/daemon.log for skasm-b13).** **When it's on main: `git worktree remove` it, delete
  ~/agents/skasm-b13 on vibe2, tick the tickets** (`python3 /root/tmp/skasm/ticks.py NOTE NAME…` in skasm-handoff): SKETCH-HOVER-PLANE-POINT-PLACE, SKETCH-LINE-END-PULLED-PLUMB,
  SKETCH-OFFSET-DISTANCE-FROM-CLICK (open chain), SKETCH-PATTERN-SPACING-TWICE, PARITY-CIRCLE-SIDE, SKETCH-TILTED-VALUE-MISSED, SKETCH-OK-CLEARS-PICKED-EDGE, MEASURE-ARCS-MIN-MAX; update SPEED-ASM-OPEN.
- **vibe2's one build slot isn't first come, first served, and my own runs take it from each other.** skasm-spl2 was still waiting at 01:15; so unit skasm-pwk2 ends skasm-pwz after its
  parity step. Start no other build of mine there until spl2 is through.
- Order (lead): b13, the split fixes, then skasm-perp, then skasm-pcb. On ymini tickets of at most 40 minutes.
- **agent/skasm-perp, five commits on b13, head 295c67c976:** its rim test is green now. `git checkout agent/skasm-perp` in worktree skasm-perp before landing it.
- **agent/skasm-pcb (checked out in worktree skasm-perp, on perp), head: see git log;** two of its commits are `fixup!`: `git rebase -i --autosquash` before landing.
  1. Finish flex PCB model unfolds the part: the cause was std's pcbEnd, which builds the part again after our Unfold. Now std finishes first and our Unfold follows on the model data the part had
     (`finish_then_unfold` in std_route.rs); not run yet.
  2. The translator's half of a split circle. 3. Parallel turns the free one of two lines. Both green.
  4. Chamfers saved before V2211 measure Distance 1 left of the edge: green.
  5. The translator takes a spline's side of a packed region: the test lacked the sketch's frame (`sketches`), added; not run yet. 1dc32b's Extrude 10 is the real case (skasm-cw).
  6. **Chamfer, taken over from core:** core's 6134e8ada2 cherry-picked (a face merged of two extrudes counts as the older one's), and the edge picked first decides for its connected chain (`picked` in
     `distance_one_faces`; opChamfer in scripts passes none). Before V2211 an edge whose left face is known still goes first, then the pick order. Live's 1064 / 816 / 1092 mm2 are in
     `distance_one_on_faces_merged_of_two_extrudes`; not run yet. The case: INFENTO-PEDAL-FILLET, 1dc32b's Chamfer 3 (24 faces, 66 edges, 87,057.04 mm3 in live). **Tell core when it's on main.**
  7. A text wider than its drawn box slides back from a LONE point under its second corner, the point stays; narrower, the point comes to its end; a line's free end always comes (live2 hm1226-text-end3,
     hm1227-text-end4, two takes each; c601d41d72, sketch_mode.rs, test `a_text_wider_than_its_box_slides_back_from_a_lone_point`). Not run yet.
  8. The profile's first side counts as first only if it is the loop's first segment (`older_in_loop`, `is_first` in `face_order_in`, detail.rs): core's test was red for "from (40, 10)", the two y edges 1080 for
     live's 1160 mm2. Not run yet, not even compiled. It changes the order for every two-distance chamfer: run the T2 test `chamfer_distance_one_face_matches_onshape` and the chamfer models too.
  - skasm-pwz (pwz.txt), on the commits before 7 and 8: the flex PCB test, the chamfers before V2211 and the picked-first numbers are green; only core's test was red (8). parity:: was running at 01:15.
    **To do after spl2:** run pwz.sh again whole on the new head (its filter has no scene test: add `cargo test -p noshape-scene -- text`, and noshape-sketch).
- **Takes: skasm-tk2 has ended (732 takes, f3.res against base.res):** no take that matched differs now; of those that changed 69 go further, 7 differ at the same step, one earlier. Look at:
  - hm1218-parx--t1 s107 (was s161): with older lines on, ours snaps a new line's end 0.27 mm off and adds PARALLEL / HORIZONTAL; live has no constraint there (print the constraints per step, scripts below).
  - hm1226-tie-perpthird t1, t2 s44: level line drawn first, a slanted one joined end to end to another; made Perpendicular (level line picked first), live turns the slanted one about the joint and the level line stays,
    ours turns the level line. perp's 54f06ba8e9 (`turn_tied_line`, `turn_onto_new_perpendicular` in constructive.rs) means to cover it and its test is green, but the app's path doesn't: find out why.
    **skasm-perp shouldn't land claiming this case; perpadd and perpfar match.**
  - hm1226-tie-paron s365 (0.0001 mm, rounding), hm1226-tie-block s901 (5.2319 for 3.9987, not looked at). Tools: `ps3.py NAME FROM TO` in /root/tmp/skasm, our takes in vibe2 ~/tmp/skasm/tk2/o (copy to tk1/).
- **Running, don't start again:** also skasm-tz (spark, tz2.txt: scissor-lift's second opening after the fix; before 25.6 s with a full store, 29 s without; report to the lead at once), skasm-nf (spark,
  nf.txt: the store test must fail without the fix), skasm-labq (vibe2, lab/app2.txt), **skasm-cv** (ymini, cvm.txt, under 40 min: builds skasm-pcb and plays the eleven models with old chamfers before
  (side) and after (cv), with f0eedd and 74d3d6; CVDONE), then **skasm-cw** (ymini, cwm.txt, two tickets: 1dc32b with the new translator, about 30 min; the eight c2-* models; CWDONE, CXDONE). No model may
  get more DIFF than with `side`. skasm-b17 (spark) is set aside by the owner's order: leave it.
- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.
- App replays so far (green main): cp465-paste-*, cp465p-*, tr185-dim-line, sw148-chain, ex135-fixed-part and -rotation match; sw210-reverse-chain is fixed in skasm-perp; tr171-default-jsdrag-empty can't
  be replayed. By the rest close or work on ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, ASM-INSERT-TWO-CLICKS, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL.
- live2 still to come: parpast t2, chadrag t2. Relay /root/lead-scratch/relay/live2-c153-0750.md; REQUESTS.md is closed.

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
