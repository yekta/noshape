# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 02:24 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **State 03:30, 12-27.** b13 (84862d3026) has been in its land check since 03:03. No heavy runs on vibe2 before 04:30 (lead); land.sh's clippy is fine. Never run a test binary there outside the slot.
- **Split P0 (e01cb74e29): custom_features 95 passed, clippy clean, whole model suite 889 of 890 (the last one, a Shell test, stopped by hand).** live2 confirmed the sheet rule (02:33). Left before queuing: the six cf-* models that use a split, on spark (unit skasm-sps, /root/tmp/skasm/sps.txt; waits for spark's build window). Good = no DIFF besides cf-surface-pattern's 3. If another differs, build the base too. Then land.sh from skasm-next in a unit, delete ~/agents/skasm-next/target on vibe2 (by 04:15), then agent/skasm-split2 (not compiled).
- **perp and pcb** sit on b13's queued head (perp 326329629e, pcb 62ece64996). j8 part A (ymini2, 02:59): model, ops parity and coverage green; scene had one red, the wide text on a lone point: only four of the box's points were moved; fixed and folded in. j8's other parts wait; then j9: scene and sketch crates, perpthird, parx three times, tie-block.
- **The lab takes (lead 02:31: not before 04:45):** timer skasm-labs, 04:46, spark, two tickets of at most 40 minutes, played once (labs/res.txt; on spark ~/tmp/skasm/labs/out/pace-*.txt has step, seconds and load every 20 s). hm1224-dimown-diameter took over 25 minutes because 967 to 1,042 of its 1,544 s are live's own pointer pace, waits and settling; the rest is 0.1 s a pointer move at load 40 to 50: compare with spark before calling it load.
- **1dc32b after the spline fix (334 rows): the first real difference is now Extrude 12 (row 31), +5,026.5 mm³ = pi x 4² x 100, the 8 mm hole filled.** Its profile is qSketchRegion(…, true) and one picked ring; a projected line at x = 0 cuts the hole's disc in two halves, each bounded by circle and line, and `enclosed` / `in_hole_of` in crates/ops/src/parity.rs (about 3405 to 3440) only know a disc bounded by one whole curve. Fix: two regions with the same two curves, one a circle that a third region round them also has, count as that disc (test beside parity.rs:3707). Rows 33 on (Swivel 4" wheel house) follow from it. The tyre's box (171.77 against 169) is live's loose box, its volume agrees.
- **02:26: b13 is QUEUED as 84862d3026 (02:24, precheck clean); its target on vibe2 is deleted (81 % full).** The next line is how it got there. The whole UI crate runs on this head for the first time in the land check.
- **b13 = agent/skasm-b13 (worktree skasm-b13, 36976bacc4, rebased on main 02:15), failed its land check at 01:42 on two faults, both fixed:** the 131st typed-in height (`pattern_label_frame`, style guard green) and the spline that kept one of three clicks: a press with no move before it took the last click's snap; `snap_at` in sketch.rs now snaps at the press, as the release did. Both named tests green at 02:21; the whole UI crate not run on it (the land check does). Unit **skasm-land13** runs land.sh since 02:21 (land13.txt; QUEUED or an error); **skasm-rm13** deletes its target on vibe2 (16 GB) as soon as it says QUEUED (rm13.txt, RM13DONE; if it says NOTQUEUED, by hand). When it's on main: `git worktree remove` it, look into and delete ~/agents/skasm-b13 on vibe2, tick (`python3 /root/tmp/skasm/ticks.py NOTE NAME…` in skasm-handoff) SKETCH-HOVER-PLANE-POINT-PLACE, SKETCH-LINE-END-PULLED-PLUMB, SKETCH-OFFSET-DISTANCE-FROM-CLICK (open chain), SKETCH-PATTERN-SPACING-TWICE, PARITY-CIRCLE-SIDE, SKETCH-TILTED-VALUE-MISSED, SKETCH-OK-CLEARS-PICKED-EDGE, MEASURE-ARCS-MIN-MAX; update SPEED-ASM-OPEN; one line to qa.
- **The split bugs of the user's report (P0): agent/skasm-split (worktree skasm-next, e01cb74e29, on main, independent of b13), four commits:** one piece per query; attributes on both pieces; a tool that ends inside throws SPLIT_FAILED and one that misses is an info; a flat or round face, or a sheet of ONE such face, cuts with its endless surface unless useTrimmed (live2's correction of 02:03 and 02:08: only a spline sheet, flat or not, and a sheet of several faces end where they end; second run of the sheets still to come in the relay).
  - Unit **skasm-spt2** (vibe2, spt.txt: custom_features tests FEWDONE, clippy CLIPPYDONE), then **skasm-spm4** (spm.txt: every cf-* model before (base) and after (new), SPMDONE; none may get more DIFF with new, cf-part-draft above all). Both good: `land.sh` from skasm-next in a unit, tick FS-SPLIT-PIECE-FINDS-SIBLINGS, FS-SPLIT-ATTRIBUTE-ONE-PIECE, FS-SPLIT-NO-CHANGE-SILENT, FS-SPLIT-FLAT-FACE-TOOL, tell the lead. Leave that tree alone until spm.txt says BUILT.
- **agent/skasm-split2 (on it, 5a93523321, not compiled yet; checked out nowhere), two commits:** pieces are created by what made the body and a picked part finds a Boolean's pieces too (FS-SPLIT-CREATED-BY); the std Split by a sheet of one round face cuts with its whole cylinder. Once the first stack is queued: `git checkout agent/skasm-split2` in skasm-next and start `/root/tmp/skasm/spl5.sh` in a unit (vibe2, spl5.txt: tests, clippy, then cf-*, sheet metal, split and surface models with the first stack (new) and with this (two), SPL5DONE). c2-sm-rocker-enclosure-sm is the one to watch: a comment said std's MODEL attribute check takes such a body as one. Lands after the first stack.
- **vibe2's disk (lead 02:20): bool's gate needs room from 04:30.** ~/agents/skasm-perp is deleted there. skasm-next's target (7.9 GB) goes once spt2, spm4 and the first stack's land.sh are through, at the latest by 04:15: then stop what still uses it (spl5 waits until after the gate).
- vibe2's one build slot isn't first come, first served: only one build of mine there at a time. ~/agents/skasm-perp/target there is emptied (01:24, disk 77 %): skasm-perp's and skasm-pcb's tests go to ymini2 now.
- Order (lead): b13, the split fixes, then skasm-perp, then skasm-pcb. On the Macs tickets of at most 40 minutes.
- **agent/skasm-perp (head 326329629e) and agent/skasm-pcb on it (checked out in worktree skasm-perp), both rebased at 02:26 onto the queued b13 (84862d3026), no conflicts, all 15 commits unchanged, fixups folded** (the state before: branch skasm-pcb-pre, da81b019c6). `git checkout agent/skasm-perp` before
  landing perp.
  - Since then pcb's head is 1aea0f38e2 (hm1226-tie-block s901: a Parallel line pulled by an end takes a third line drawn from its other end along; `only_joined_line` in drag_hold.rs; not compiled or run). Before landing: noshape-sketch's tests and tie-block t1 and t2 replayed.
  - **My ymini2 ticket (skasm-j8) is set aside by the owner's order since 01:50: leave it.** skasm-j9 is stopped; start it again (`j9.sh`) once j8 has run.
  - hm1226-tie-perpthird s44, cause found: our chains keep a joint as ONE point of both lines, without a Coincident, so `turn_tied_line` never saw the third line. Fixed in perp's first commit (test
    `the_second_line_of_a_chain_turns_onto_a_new_perpendicular_about_the_joint`, sketch_mode.rs). Parallel's `tied` in `place_second_line` doesn't count such a joint either: no take for it, not changed.
  - pcb: Finish flex PCB, half circle's side, Parallel's free line, chamfers before V2211, spline's side: green (parity:: and coverage:: 164 passed at 01:16). Not run yet: the text wider than its box, the
    chamfer's first side (`older_in_loop`, `is_first` in detail.rs, for core's red "from (40, 10)": 1080 for live's 1160 mm2).
  - Unit **skasm-j8** (ymini2, j8.txt, two tickets: named tests, sketch, scene, parity, J8ADONE; then UI, model whole, clippy, J8BDONE), then unit **skasm-j9** (j9.txt: perpthird and its neighbours and hm1218-parx--t1 through the
    player, three runs, J9DONE; parx s107: ours has PARALLEL and 2 HORIZONTAL on a new line where live has none, was s161 on base; see whether it repeats). Logs there: skasm-keep/j8, j9. The T2 test
    `chamfer_distance_one_face_matches_onshape` still to run by hand.
  - **When the chamfer rule is on main tell core** (INFENTO-PEDAL-FILLET: 1dc32b's Chamfer 3, 24 faces, 66 edges, 87,057.04 mm3 in live).
- **skasm-cv has ended (cvm.txt, 01:26): no model has more DIFF than before** (eleven Studios and three models, all counts equal: f0eedd 144, 74d3d6 173). So old chamfers change no count there: read with chg.py whether
  f0eedd's Chamfer 2 is right now. skasm-cw (ymini, cwm.txt: 1dc32b with the new translator, then eight c2-* models; CWDONE, CXDONE) waits in line there.
- Takes: hm1226-tie-block s901 (5.2319 for 3.9987) not looked at. `ps3.py NAME FROM TO` in /root/tmp/skasm, our takes in vibe2 ~/tmp/skasm/tk2/o (copy to tk1/).
- **Running, don't start again:** also skasm-tz (spark, tz2.txt: scissor-lift's second opening after the fix; before 25.6 s with a full store, 29 s without; report to the lead at once), skasm-nf (spark,
  nf.txt: the store test must fail without the fix), skasm-labq (vibe2, lab/app2.txt). skasm-b17 (spark) is set aside by the owner's order: leave it.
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
