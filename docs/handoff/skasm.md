# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 01:33 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **FIRST (lead, 12-27, from the user's own bug report): the split bugs** (docs/TICKETS.md "lead 12-27"; cases in /root/keep/lead/goggles-1227/*.fs; live's answers: behaviours.md, last section).
  **agent/skasm-split (worktree skasm-next, on b13's old head afaf47e06b), four commits, head 1d0aaf4ef0:**
  1. P0: a query evaluated after opSplitPart names one piece, one from before finds nothing, a picked part finds every piece. 2. P1: attributes on both pieces and on both halves of a cut face and edge (attributed
     faces and edges were followed on sheets only: `attribute_snapshot` in query.rs, now on solids too). 3. P2: a tool that ends inside throws SPLIT_FAILED. 4. FS-SPLIT-FLAT-FACE-TOOL: a flat face cuts with its whole
     plane unless useTrimmed (`a_flat_face_splits_with_its_whole_plane_unless_trimmed`), written, not run.
  - Run of 01:26 (vibe2, before the solids' change): custom and model whole 886 passed, 2 failed (the two tests put right since: face and edge attributes, and one expectation about a Boolean that live was never asked);
    the P0's test part for opSplitPart, the picked part, the silent split and cf-part-draft's own test were green.
  - Unit **skasm-spl3** (vibe2, spl3.txt, commits 1 to 3 only: named tests FEWDONE, both crates whole ALLDONE, clippy CLIPPYDONE), then unit **skasm-spm3** (spm.txt; takes the tree with commit 4: all 47 cf-* models before
    (base) and after (new), SPMDONE; no model may get more DIFF with new, cf-part-draft above all). Leave skasm-next's tree alone until spm.txt says BUILT twice. Then run commit 4's test (or let the land queue do it),
    land.sh from skasm-next after b13, tick the four FS-SPLIT tickets, tell the lead.
  - New tickets on main (a08709bd30): FS-SPLIT-FLAT-FACE-TOOL, SPLIT-SHEET-BESIDE-CUTS (core), FS-SPLIT-CREATED-BY, FS-CHANGED-FACE-OLD-QUERY. live2 is asked for a Boolean's history queries and a round face as tool (relay 01:30).
- **b13 = agent/skasm-b13 (6dd3b9b5), in the land queue since 01:14, being checked in slot 1** (~/land/daemon.log on vibe2). **When it's on main: `git worktree remove` /root/projects/noshape-wt/skasm-b13, delete
  ~/agents/skasm-b13 on vibe2, tick** (`python3 /root/tmp/skasm/ticks.py NOTE NAME…` in skasm-handoff): SKETCH-HOVER-PLANE-POINT-PLACE, SKETCH-LINE-END-PULLED-PLUMB, SKETCH-OFFSET-DISTANCE-FROM-CLICK (open chain),
  SKETCH-PATTERN-SPACING-TWICE, PARITY-CIRCLE-SIDE, SKETCH-TILTED-VALUE-MISSED, SKETCH-OK-CLEARS-PICKED-EDGE, MEASURE-ARCS-MIN-MAX; update SPEED-ASM-OPEN; one line to qa on what changed.
- vibe2's one build slot isn't first come, first served: only one build of mine there at a time. ~/agents/skasm-perp/target there is emptied (01:24, disk 77 %): skasm-perp's and skasm-pcb's tests go to ymini2 now.
- Order (lead): b13, the split fixes, then skasm-perp, then skasm-pcb. On the Macs tickets of at most 40 minutes.
- **agent/skasm-perp (head 6a01aeae6f) and agent/skasm-pcb on it (checked out in worktree skasm-perp), both rebased onto b13's 6dd3b9b5, fixups folded** (the state before: branch skasm-pcb-pre). `git checkout agent/skasm-perp` before
  landing perp.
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
