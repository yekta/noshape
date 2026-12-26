# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 23:55 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- Order (lead, 12-26 23:18): read skasm-pv's run (vibe2), start the takes, land b13 when clean (it holds the final Parallel rule), then skasm-perp. INFENTO-MORE-ERRORS below. The text question waits
  for live2's sharper take ("H", "HHHH").
- **b13 = agent/skasm-b13 (worktree skasm-next), nineteen commits, head 0bc175a73e.** Its check is unit **skasm-j6** (ymini2, j5.txt; ticket 37869, set aside behind look's, psui's and core's by
  the owner's order: leave it): sketch, scene, render's labels, the UI tests it touches, clippy; a part is skipped (SKIPPED) after 40 minutes.
- **agent/skasm-perp (worktree skasm-perp, on b13), five commits, head c2ef75c02d.** skasm-pv's run is read: sketch, scene, app-core and clippy green; three tests of this branch were red and are fixed:
  the rim test used the tilted start view; the Dimension tool's wider box took a polygon's construction circle (hm1223-polyscan s121: only drawn-solid rims have the box now, construction rims keep the
  true distance); std's opSweep handed on a solid that meets itself (sw210-reverse-chain s14: refused now on straight paths, as the Sweep feature does). The first takes showed that the Perpendicular
  rule never ran in the app, only in a regeneration: `solve_after_constraint` places the second line itself. It calls `turn_onto_new_perpendicular` first now, with a test through that path.
- **agent/skasm-pcb (the same worktree, checked out there now, on perp), three commits, head b306875448: `git checkout agent/skasm-perp` before landing perp.**
  1. Finish flex PCB model unfolds the part (std's Unfold only marks the bends, our rebuild ignored the marks; `finish_pcb` in std_route.rs). Test `finish_flex_pcb_unfolds_the_part_as_live`.
  2. The translator took the wrong half of a split circle (74d3d6's Extrude 9): `regions_elsewhere` in ops/src/parity.rs. Test `a_half_ring_is_the_half_at_lives_place`.
  3. Parallel turns the free one of two lines where the later drawn is held at an end (hm1226-tie-paron s53, both takes; ours turned the held one).
- **Unit skasm-pwx (vibe2, pwx.txt) tests all of it:** sketch, scene, sweep + flex PCB (noshape-model), the UI tests it touches, COPIED (the UI test program to ~/keep/skasm/ui-pwx), parity::, the whole
  UI crate, the whole model crate, clippy; PWXDONE.
- **Takes:** unit **skasm-tk** plays all 3,709 on the build before those fixes (vibe2 ~/tmp/skasm/tk/o; `bash /root/tmp/skasm/cmp1.sh` compares what is there with the two baselines). Of the first 774
  only hm1226-tie-perpadd, -perpfar and -paron differ anew (fixed since) and ev1212-bool-union s101 (a click 6 px from a centre in a tilted view, the player's layout). Then unit **skasm-tk2** (tk2.txt)
  plays on the fixed build every take that didn't match and the 321 with Parallel, Perpendicular or Dimension on a circle (y29.lst, y30.lst) and writes f3.res. Look at sketch-offset*,
  sc183-chamfer-drag, sk37-linear-pattern-then-dim-edit, sk38-linear-*, every value in a tilted view.
- **Running, don't start again:** also skasm-tz (spark, tz2.txt: scissor-lift's second opening after the fix; before 25.6 s with a full store, 29 s without; report to the lead at once), skasm-nf (spark,
  nf.txt: the store test must fail without the fix), skasm-labq (vibe2, lab/app2.txt; asm-spline-revolute-pin-to-fillet-arc-ok and -fastened-block-to-fillet-edge-ok added for ASM-FASTENED-EDGE-ORIENTATION),
  skasm-rs (ymini, rs.txt: 1dc32b and eight c2-* models left). skasm-b17 (spark) is set aside by the owner's order: leave it.
- **INFENTO-MORE-ERRORS, state 23:36** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes; the rebuilt documents f0.noshape and i74.noshape are there and in vibe2
  ~/tmp/skasm/i74, ed.py DOC FEATURE N prints a feature's edges and faces before it):
  - f0eedd: all 61 region picks lie as live's, so nothing is the translator's. Loft 1 and 2 (rounded square to circle): live makes one side face, ours nine, 0.5 % less volume: core. Fillet 3 (2 mm,
    0.04 mm step in the outline) and Fillet 2 (1 mm, the part before it equals live's, 53 faces): core. **Chamfer 2**: Distance 1 (5 mm) lies on the flat top in live (303.69 mm3 gone), ours puts it down
    the 3 mm rim and fails: `distance_one_faces` in detail.rs; the disc is two regions (circle with a hexagon in it) plus an Add. Grid asked of live2 (relay 23:33); core's or mine when it's in.
  - 74d3d6: L-joint's Fillet 2 (3 mm: 41 faces for 49, 17 mm3) is core's. The rest hangs on Extrude 9's half ring; run 74d3d6 again with skasm-pcb's fix (rs-m.sh, only that studio, one ticket on ymini
    after skasm-rs), then see Extrude 24 (three-point Plane 1 leans by 1.3 degrees), Extrude 32 (its text's whole region is taken for live's pieces) and Fillet 10.
  - Core has f0eedd's Fillet 3 and Fillet 2, its two Lofts and 74d3d6's Fillet 2 (message 23:52, with the documents).
  - 1dc32b: read when rs.txt has it; Fillet 2 should go from 162.188 mm3 too much to about -5.771.
- App replays so far (green main): cp465-paste-*, cp465p-*, tr185-dim-line, sw148-chain, ex135-fixed-part and -rotation match; sw210-reverse-chain is fixed in skasm-perp; tr171-default-jsdrag-empty can't
  be replayed. By the rest close or work on ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, ASM-INSERT-TWO-CLICKS, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL.
- live2 still to come: parpast t2, chadrag t2, "H" and "HHHH", a line's end and a corner, the chamfer grid. Relay /root/lead-scratch/relay/live2-c153-0750.md; REQUESTS.md is closed.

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
