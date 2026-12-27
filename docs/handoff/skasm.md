# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 04:59 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **The lead (04:17): the go-ahead holds for everything on this list, always; never end a turn waiting for it, take the next ticket.** b13 LANDED at 04:00 as 8748555067, its copies are deleted, its tickets ticked.
- **0. The FeatureScript stack, one branch on the other (worktree skasm-next; `git log` names the commits), cases in /root/keep/lead/integra-1227 (`python3 run.py <case>`):**
  - **skasm-lim done 06:24:** fs, custom and split tests green (but the two of split2), clippy clean, all 47 cf-* models no worse (setback-fillet 1, surface-pattern 3, both known). WORK_LIMIT 10 G and OPERATION_STEPS 250,000 STAY: a plain loop takes about 60 M steps/s (stops after about 3 min), the largest cf-* feature 25 M steps in 2 s, "Goggles shells" (82 s) at most about half the limit; confirm it on vibe2 after the cut.
  - live2 confirmed FS-SET-APPEARANCE (04:57). **After split lands: wireop, limit and appear can go in one land (three commits: `git checkout agent/skasm-appear`).** split2 and ids wait for ids.txt.
  - FS-DEFAULT-PLANES-ARE-SHEETS: only query.rs "EVERYTHING" for bodies needs the three `Ent::Datum`; what Delete, Transform and Pattern of qEverything(BODY) do with them is asked of live2 (relay 06:2x).
  - MODELS-1222-SHEET-METAL: cx2-m.sh ends with the three sheet metal models saved to ymini skasm-keep/pk/smsave (SMDONE). c2-cov2-sm-hem-jog first: live has five edges under 0.04 mm at the closed hem corner (two ellipses 0.011, two splines 0.0276, one arc 0.0312; hemk.py lists them), likely the five ours lacks; compare with our saved document.
  - **State 06:54 (the lead's newest order, in force):** the split stack LANDED 06:52 as cd934f02dd, tickets ticked, lead told.
    1. **agent/skasm-wireop 6426acb27a goes in ALONE:** unit skasm-landw (precheck and queue by itself, lands.txt; worktree skasm-next is on it, don't switch it before the precheck ends). When landed: tick FS-SKETCH-ENTITY-WIREOP, tell the lead: "Custom features that look up a sketch line by its wire operation, such as fCone, now work."
    2. **Work limit: NOT queued until measured** (commit 665ec1f037, on be0d1ec05c's branch agent/skasm-appear). Three results into ticket CUSTOM-FEATURE-60-S-LIMIT: (a) "Goggles shells" (82 s of work) finishes, its steps (gog-host.sh, vibe2 only, private); (b) a feature that never ends stops with its error in a time a user accepts: 10 billion steps are about 3 min for a plain loop by estimate (60 M steps/s), so time it really, and lower WORK_LIMIT if (a) leaves room; largest cf-* model 25.2 M steps; (c) the same document gives the same result on a busy and a quiet machine (run it twice, once beside load, same steps and statuses).
    3. **Set-appearance be0d1ec05c: HELD** for live2's last case (a later feature changing the coloured face or part; asked in the relay file 12-27 06:54). Part, face, alpha, order, twice and the part's own property are confirmed.
    4. agent/skasm-appear = limit + appearance on top of wireop 887bac0257. After the wireop's precheck rebase it and the upper branches: `git rebase --onto agent/skasm-wireop 887bac0257 agent/skasm-appear`, then `git rebase --onto agent/skasm-appear 6d8e7006d9 agent/skasm-ids --update-refs` (split2 is in it). split2 doesn't need limit or appearance: if ids.txt is green, land split2's three commits before them by `git rebase --onto origin/main 6d8e7006d9 agent/skasm-split2`. Queue by 14:00 for the 17:00 release.
    5. vibe2's agents/skasm-next target (7 GB) stays until the goggles measurement, then delete it.
  - **agent/skasm-split d6d8710f17 (P0, 17:00 cut):** the four split fixes (custom_features 95 passed, clippy clean, model suite 889 of 890 on e01cb74e29), FS-SPLIT-DELETES-PIECE by ids, the same fault in the face Boolean
    (New 12-27 05:26: `replace_body` gave the pieces of two bodies cut by one feature the same id, so opSplitPart over two targets named one piece twice: `new_piece_ids` in regen/eval.rs. Found by the test on ymini; the other 96 of custom_features, the Tab tests and clippy were green. skasm-lim tests the fix (its CFDONE): that one green + skasm-cw's six models good = land.)
    and in the sheet metal Tab, of two tool sheets only the first cuts (live2 04:50, first run), with tests. The new part is NOT COMPILED yet.
  - **agent/skasm-wireop 974d6fd751 (P1, lands on its own after it):** a sketch's curve under its "wireOp", fCone. Not compiled yet.
  - **Both are tested by my waiting ticket on ymini (unit skasm-cw, 46792; cwm.txt; script p0-m.sh in the place of cx-m.sh, sources in agents/skasm-next there):** custom_features (CFDONE), the Tab tests, clippy, the six cf-*
    models, P0DONE. **Good = all green and no DIFF except cf-surface-pattern's 3. Then `git checkout agent/skasm-split` in skasm-next, land.sh in a unit, without asking;** once that has landed the same with agent/skasm-wireop.
    A fix made before the ticket starts: copy the file into agents/skasm-next/src on ymini. The Shell test `kernel_robustness::a_cup_with_a_bent_hose_shells_in_the_studio_as_live`, which I stopped by hand once, must run
    to its end in the land check. After the precheck delete ~/agents/skasm-next/target on vibe2.
    Tick then FS-SPLIT-PIECE-FINDS-SIBLINGS, -ATTRIBUTE-ONE-PIECE, -NO-CHANGE-SILENT, -FLAT-FACE-TOOL, -DELETES-PIECE and FS-SKETCH-ENTITY-WIREOP. Unit skasm-sps (spark) runs the same six on e01cb74e29: a second look only.
  - **agent/skasm-limit af881bc668 (P1 CUSTOM-FEATURE-60-S-LIMIT):** a feature's limit counts steps (10e9; an operation counts 250,000), not the clock; the dialog's 15 s stay by the clock. The two numbers are guesses until
    skasm-lim's run says what the cf-* models take and how fast a loop runs; then "Goggles shells" on vibe2 with NOSHAPE_FS_PROFILE=1 (private: vibe2 only).
  - **agent/skasm-appear 760a0b691c (P2 FS-SET-APPEARANCE, live2 04:53, first run):** setProperty's APPEARANCE on a part or a face.
  - **agent/skasm-split2 622f3bafb2:** (new top commit: the walls on a cut-off piece are the Boolean's; its two red tests expect 2, live gives 2; checked by skasm-ids) FS-SPLIT-CREATED-BY (live2 again 04:50: none by the split) and the std Split by a sheet of one round face.
  - **agent/skasm-ids 9c8e9134d4 (on split2):** a debug check after every feature that no two bodies share an id; unit skasm-ids (ymini2, after skasm-j9; ids.txt: IDSDONE = full tests of model, model-core, custom, featurescript with the whole stack; HORDONE, HORCLIPPYDONE = scene with skasm-horord). Fix what it finds, then land it.
  - These three are tested by unit skasm-lim (ymini, starts by itself after skasm-cw; lim.txt: FSDONE, CFDONE, CLIPPYDONE, then all 47 cf-* models with their steps and DIFF, LIMDONE). Watch c2-sm-rocker-enclosure-sm for split2.
- **2. agent/skasm-perp LANDED 06:38 as 8d2ad8c1c7**, tickets ticked. Left: SKETCH-MIDPOINT-SNAP-8PX (grid asked of live2). New: SKETCH-DROP-LEVEL-NEEDS-REST (wait for ptvert3 t2 and its move times). skasm-j10 also plays live2's new takes once (after "new" in j10.txt: nine L profiles, edgeback, edgetop, chafree, horord, tie-perpfree, ptvert1): replay a difference in the app before it counts; horord differs until agent/skasm-horord is in.
  **skasm-j9's sketch and take results don't count for the last pcb commits:** ymini2 used a solver library older than its source (rsync keeps old times). /root/tmp/skasm/libcheck.sh (sourced by ids-m.sh and j10.sh, copy it to skasm-keep on a Mac; lead 12-27 06:47) stops a run with OCCTCHANGED when the installed OCCT isn't the one its target was built with, and touches each source whose content changed. **Goggles steps:** gog-host.sh (vibe2 only, private; put it and libcheck.sh into worktree skasm-next as gog-host.tmp.sh and libcheck.tmp.sh, run by rb.sh with NOSHAPE_RB_HOST=vibe2 OCCT_ROOT=/opt/occt) only after the split stack has landed and skasm-appear is queued: it takes the one build slot. Unit skasm-j10 runs them again after skasm-ids (j10.txt, J10DONE), with `touch -c` first; `a_dragged_fillets_corner_goes_under_the_pointer` must be green there.
- **3. agent/skasm-pcb bf74b0ec15 (13 more on it, code read again; checked out in worktree skasm-perp):** after j8 and unit skasm-j9 (starts by itself after j8: scene and solver tests, among them the text wider than its box, whose fix isn't
  run yet; then perpthird, perpadd, perpfar, paron, parx, tie-block three times). Also run the T2 test `chamfer_distance_one_face_matches_onshape` by hand. **When the chamfer rule is on main tell core**
  (INFENTO-PEDAL-FILLET: 1dc32b's Chamfer 3, 24 faces, 66 edges, 87,057.04 mm3 in live).
  - New since 04:20, run by j9 with the solver tests (tools.rs): a fillet's arc between two free lines, dragged, puts its corner under the pointer (`fillet_corner_of`, solver.rs; live2 hm1226-chadrag s425, s454), and a test
    alone, a line pulled by an end leaves its Perpendicular partner (hm1226-tie-perpfree, -perpon). If the test is red the rule is missing: write it. Then play hm1226-chadrag and hm1226-tie-perpon t1, t2 in the player.
  - Also new: a hole a line cuts in two is no region of qSketchRegion(…, true) (1dc32b's Extrude 12, +5,026.5 mm3, row 31; rows 33 on hang on it). Not compiled yet: unit skasm-cx2 (ymini, after
    skasm-lim) builds it, runs parity:: and then eight c2-*/cf-* models before and after (cx2.txt, CXDONE). Then 1dc32b again with bin-hd (cw-m.sh's lines, 334 rows before).
- **4. New from live2 (04:27, 04:37):** a chamfer or fillet dragged between two FREE lines (hm1226-chafree, two takes): the far ends stand still, the lines turn about them; tools.rs
  `a_dragged_chamfers_corner_goes_under_the_pointer` tests that already, play the take with skasm-pcb. **agent/skasm-horord 8bcc47b583 (one commit on skasm-pcb, NOT COMPILED):** Horizontal / Vertical on two points: the
  one picked first stays, a free line whose end is picked second turns whole (hm1226-horord, two takes; land after skasm-pcb; tested by unit skasm-ids, HORDONE; scene test `horizontal_on_two_points_turns_the_second_about_the_first`).
- **The release (05:00) goes first on every host until then:** the lead's order.sh (spark) and mac-order.sh hold my tickets back. Leave them there, don't queue a second one. Nothing heavy on vibe2 before 04:30.
- **Running, don't start again:** skasm-sps, skasm-tz (spark, tz2.txt: scissor-lift's second opening after the fix; before 25.6 s with a full store, 29 s without; report to the lead at once), skasm-nf (spark, nf.txt: the
  store test must fail without the fix), skasm-j8, skasm-j9 (ymini2), skasm-cw (ymini), timer skasm-labs (04:46, spark, two tickets, labs/res.txt; pace-*.txt settles load or slowdown for hm1224-dimown-diameter).
- live2's Split dialog takes (hm1227-split-dialog, -dialog3): the words and states are ours already (features_b.rs); they and fl458-arrow-drag-* (SKETCH-FILLET-ARROW-458) are in skasm-labs' second list.
- App replays so far (green main): cp465-paste-*, cp465p-*, tr185-dim-line, sw148-chain, ex135-fixed-part and -rotation match; sw210-reverse-chain is fixed in skasm-perp; tr171-default-jsdrag-empty can't be replayed.
  By the rest close or work on ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, ASM-INSERT-TWO-CLICKS, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL.
- live2 still to come: parpast t2. Relay /root/lead-scratch/relay/live2-c153-0750.md; REQUESTS.md is closed.
- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.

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
