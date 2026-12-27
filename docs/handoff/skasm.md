# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 00:44 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **FIRST, before everything except landing b13 (lead, 12-27, from the user's own bug report):** docs/TICKETS.md, newest section "lead 12-27"; cases in /root/keep/lead/goggles-1227/*.fs, run.py there
  shows how to run them.
  - **FS-SPLIT-PIECE-FINDS-SIBLINGS (P0):** after opSplitPart, a transient query of the piece that kept the body's id also finds its siblings, so opDeleteBodies deletes both and the feature says Ok. The
    lead reproduced it on main 08339532e2. The rule is `split_from` in crates/custom/src/custom/host/query.rs `from_ref`, added in 6941806b70 for cf-part-draft, which has to keep building as live. The
    lead's reading, not proven: a reference taken before the split finds all pieces, one evaluated after it only its own.
  - FS-SPLIT-ATTRIBUTE-ONE-PIECE (P1) and FS-SPLIT-NO-CHANGE-SILENT (P2, a split that cuts nothing) come with it.
  - **Live's answers, FIRST reading (live2 00:42, relay live2-c153-0750.md from line 5222; the second reading follows, land after it):**
    - After the split: 2 pieces, hit 1, each transient query finds 1 piece, rest 1 and 1, all[0]==all[1] false; deleting one leaves 1. qCreatedBy(block) finds both.
    - **A transient query taken BEFORE the split finds nothing afterwards** (body, split side face, split edge): both pieces get new transient ids. So the lead's reading (one from before finds all) is wrong
      for transient queries. What a PICKED part (definition.part, cf-part-draft's case) finds after a split, and whether untouched faces and bodies keep their transient id, is still coming.
    - Attribute: on BOTH pieces, by name and legacy unnamed; also on both halves of a split face and of a split edge; the same after a Boolean that cuts the body in two.
    - A split that misses: 1 piece, nothing thrown, getFeatureStatus(id+"s") is INFO SPLIT_NO_CHANGE, the feature itself OK. A sheet that crosses only part: opSplitPart THROWS SPLIT_FAILED (also with
      useTrimmed) and the body stays whole.
    - Nothing of the three is written yet.
  - live2 is capturing live for all three and sends me the answers. Write the P0's test and code meanwhile, in its own branch from main, but **land none of the three before its live answer is in**.
  - Worktrees: three are in use (skasm-next, skasm-perp, skasm-handoff), so commit first and make the branch in skasm-perp or skasm-next only while no waiting ticket still copies from it: skasm-cw takes
    skasm-perp's tree when skasm-cv ends, skasm-j6 has copied skasm-next already.
- Order (lead, 12-27 00:16): read pwx's results on vibe2, land b13 as soon as its check on ymini2 is clean, then skasm-perp, then skasm-pcb. On ymini tickets of at most 40 minutes. The text question waits
  for live2's sharper take ("H", "HHHH").
- **b13 = agent/skasm-b13 (worktree skasm-next), nineteen commits, head 0bc175a73e.** Its check is unit **skasm-j6** (ymini2, j5.txt; ticket 37869, first in the queue at 00:28): sketch, scene, render's
  labels, the UI tests it touches, clippy; a part is skipped (SKIPPED) after 40 minutes.
- **agent/skasm-perp (worktree skasm-perp, on b13), five commits, head 295c67c976.** The rim test was red once more (its screen map was still the tilted view's): it sets a square map itself now, not run yet.
- **agent/skasm-pcb (the same worktree, checked out there now, on perp), five commits, head 15292b9f96: `git checkout agent/skasm-perp` before landing perp.**
  1. Finish flex PCB model unfolds the part: **its test is RED** with "Unfold all": the part comes out folded (box to 40.2, 25.2; 626.73 mm3 for 624.85). Either `finish_pcb` falls back to std's pcbEnd
     (part or hold face not found) or pcbEnd builds the part again after our Unfold in the same feature. vibe2's copy has PCBDBG prints in std_route.rs (not in the worktree): pwx's model run shows them in
     ~/tmp/skasm/pwx/model.log. After that copy the worktree's std_route.rs back over it and `touch -c`.
  2. The translator's half of a split circle (74d3d6's Extrude 9). 3. Parallel turns the free one of two lines (hm1226-tie-paron). Both green so far.
  4. Chamfers saved before V2211 (live2 00:11, 39 cells, drawn both ways): `left_face` in detail.rs, `asVersion` kept on the Chamfer; test
     `a_chamfer_made_before_v2211_measures_distance_1_left_of_its_edge` (not run yet). Only for edges of an extrude that isn't a cut, on lines, circles and arcs; the others keep the older face. Core knows I
     write it; the kernel needs nothing.
     **Taken over from core with it (core's message, 12-27), all of `distance_one_faces` is mine now:**
     - Written, not on main: commit 6134e8ada2 on origin/parked/core-swallow (take only this one; the rest is Move face work and conflicts with main): a face merged from two extrudes counts as the older
       one's. `Bodies::merged_into` in context.rs, a changed sort key in `distance_one_faces`, test `distance_one_on_faces_merged_of_two_extrudes` in features_c.rs.
     - Not written: the first PICKED edge decides the side for its whole connected chain, each separate chain for itself. The pick order is lost in `resolve_edges` (eval.rs, sorts) and in
       `distance_one_faces` (starts its chains by face order). Live2 hm1226-chmerge-c, two equal takes (relay live2-c153-0750.md lines 4373 and 4427), 40 x 30 block, 3 and 1 mm, the top face: 1064 mm2 with
       the back edge picked first, 816 with the x 0 edge first, 1092 with three edges and no x 0. T2 test `chamfer_distance_one_face_matches_onshape` covers the same function.
     - Open: which version live2's drawings were saved in, and so how picked-first fits with the rule before V2211 (`left` sorts known edges first now).
     - The case: INFENTO-PEDAL-FILLET, the pedal's Chamfer 3 (1dc32b, V1472): 24 faces, 66 edges, 87,057.04 mm3 in live; ours 25, 72, 87,303.83. **Tell core when the rule is on main**, the fillet after
       it is core's and waits for it.
  5. The translator takes the side of a spline that a packed region names (1dc32b's Extrude 10 took the middle region for the outer one); test `a_packed_region_named_by_a_spline_and_its_side` (not run yet).
- **skasm-pwx has ended (vibe2, 00:43):** sketch, scene and parity:: green. The whole UI crate: two red, the rim test (its fix came later) and `a_splines_clicks_over_the_sketchs_own_face_all_count`
  (sketch_label_feel_tests.rs:896, left None, right Some(3): load, or ours; look if it's red again). Model crate and clippy didn't build: the chamfer test lacked the DVec3 import, fixed.
- **Unit skasm-pwy (vibe2, pwy.txt, logs ~/tmp/skasm/pwy, no watcher) runs the rest on pcb's head:** flex (with the PCBDBG prints, then the source put back) and the chamfer tests, parity:: and coverage::,
  the two UI tests, the whole model crate, clippy; PWYDONE.
- **Takes:** skasm-tk (the build before the fixes) has ended (compare with cmp1.sh; read at 3,103 of 3,709): new against the baselines only hm1226-tie-perpadd, -perpfar, -perpthird, -paron and hm1223-polyscan s121 (all fixed since) and
  ev1212-bool-union s101 (the player's layout). Then unit **skasm-tk2** (tk2.txt) plays on the fixed build every take that didn't match and the 321 with Parallel, Perpendicular or Dimension on a circle
  and writes f3.res (`cv.py base f3`).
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
- live2 still to come: parpast t2, chadrag t2, "H" and "HHHH", a line's end and a corner. Relay /root/lead-scratch/relay/live2-c153-0750.md; REQUESTS.md is closed.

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
