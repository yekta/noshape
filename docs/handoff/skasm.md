# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 09:10 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **The lead (04:17): the go-ahead holds for everything on this list, always; never end a turn waiting for it, take the next ticket.** b13 LANDED at 04:00 as 8748555067, its copies are deleted, its tickets ticked.
- **FIRST: 5205bb63 (FS-SPLIT-SAVED-IDS-SWAPPED + PIECE-ID-KEEPS-ITS-NUMBER, agent/skasm-pieceids) is QUEUED since 08:59, in land slot 2, not landed at
  09:08.** 34cfc271aa before it failed on a_kept_regeneration_reopens_without_evaluating: a chance failure (the result's key took the File tabs of whichever
  document was compiled last, another test's); 5205bb63 has that test fixed. Landed: tick both tickets, one note line to the lead (qa knows, its watcher
  must start on the new sha: tell qa 5205bb63 as it lands on main). Failed: read ~/land/results/*-skasm-next-5205bb63.out on vibe2 first.
- **SECOND, release blocker GOGGLES-SPLIT-SEAM-INSIDE (DECISIONS SPLIT-SEAM-INSIDE): NOT QUEUED; queue by 14:00, tell the lead at 13:00 if not green.**
  agent/skasm-slit c5c133d854, on 5205bb63. Green: a_second_split_finishes_the_first_ones_slit and a_split_that_cuts_nothing_says_so (caught) on ymini
  09:06; featurescript, model-core and custom in full at 08:45; lower shell 134,397.24 mm3, 9 faces, 1 body (sh4.py, cli2).
  - Still open: the status of all 176 features. Unit skasm-gog2 (since 08:50, timeout 2,400 s, so ends 09:31 at the latest; here): /root/tmp/skasm/gog/g2.log
    (count not ok) and g2-f.json; `python3 run1.py g2-gog.err` prints each custom run's wall, CPU, steps, natives. 9 of 16 custom runs were through at 09:08, all ok.
    My first run (stat2.py) hit my own 1,500 s limit: no answer. If gog2 is cut too, run it again alone with a longer limit.
  - Baseline: v0.4.118's RELEASED CLI (gog/rel, rel.log) on this machine under load 20: 14 of 176 not ok, "Goggles shells" by the 60 s clock, 13 after it, 429 s.
  - So the seam fix alone isn't enough: under load 20, Goggles shells takes 88 s (65 s CPU), Shell creases 138 s (104), others 45 to 190 s (cli2, no clock).
    **The work limit goes right behind it: agent/skasm-worklimit 43fc4ca979**; the release needs both. The lead was told so at 09:02.
- **THIRD, the stack behind, each its own land:** agent/skasm-worklimit 43fc4ca979, agent/skasm-lex a02592225e (FS-LONG-LINES-SLOW), agent/skasm-colour
  3d63570706 (FS-SET-APPEARANCE). skasm-next is on agent/skasm-colour with four untracked .tmp files (move to /root/tmp/skasm/lim2 before land.sh).
  Tag skasm-stack-b = the same stack in the old order; delete it and skasm-colour-old when landed.
  - Limit's numbers now: WORK_LIMIT 600 M, a call 40, a query 3,000, an operation 20,000, 1,000 per face made or changed. **Not measured in a build yet:** unit
    skasm-meas (vibe2, waits for the build slot or builds; lim2/meas.txt, COPIED) makes gog/cli2 with them; the present runs use cli2a's counts (2 G; 100,000 per
    operation, 10,000 per query): largest goggles run so far 15 M steps, by the older counts 81 M.
  - Endless scripts by cli2a, busy machine: at 2 G plus 358 s, num 311 s, text 99 s, distance 102 s, query 2.8 s, union over 14 min (stopped); at 600 M plus 110 s,
    num 97 s, text 20 s. With the new build: `endless4.py ./cli2 600000000 e7 <case>` for query, distance, union (wanted: a minute or two), gog2.py once with
    600 M; then the three results into CUSTOM-FEATURE-60-S-LIMIT.
  - Colour: only a_coloured_face_keeps_its_colour_through_later_features/replace was red. Fixed in two places (keep_face_colour in direct.rs; rename_created in
    custom host/mod.rs also renames face_appearance), NOT RUN: unit skasm-col, ymini ticket 1798362444.45318, lim2/col.txt (COLDONE). Not green by 14:00: leave it out.
- **If the seam fix isn't green: what comes out with cd934f02dd** (the split commits since v0.4.118, all mine): 2dbabd1990, 53bb7138b5, 570b114464,
  f73c1ee5ab, a16d55079e, 3270cde896 (also the sheet metal Tab), 37b912e7a3, cd934f02dd; on top cd5cb2bf23 (wireOp; same files, independent in meaning)
  and the piece ids (5205bb63's first commit, needs cd934f02dd). The smallest cut: only 570b114464's four lines in ops.rs and its test.
- **Library 0053 + 0054 (08:37):** libcheck.sh no longer stops at a new library: it makes the kernel link again (RELINK) and goes on; on ymini2 too.
- **Units:** skasm-gog2, skasm-meas, skasm-col (above); skasm-j10 (ymini2, solver tests and takes); skasm-ids (waits for j10, then queues idsq.sh again: its first
  run found the host copy agents/skasm-next deleted on ymini2, no result). skasm-tz ended, tz2.txt: spark at load 11 to 21, empty store 45 and 55 s,
  filled 53, 74, 56 s: too busy to say anything, run again on a quiet spark before reporting.
- **TESTS-LEAVE-FOLDERS: agent/skasm-tmp a96a39fd99, ready** (tools/tiers only: one temp folder per run of t0, t1, t2, land-checks and rb.sh, removed at its
  end; tried over ssh and here, exit codes kept). Land it from worktree skasm-handoff when the blockers are through; then tick the ticket.
- 1dc32b with bin-hd (skasm-cy) was ended for these; queue it again later (cyq.sh). lim2's goggles run on vibe2 is done.
- **3. skasm-pcb:** j10 (ymini2, after skasm-ids; the lead put psui's run before it), then land; skasm-cx2 is green (152 parity tests, eight models DIFF 0). Then FS-SPLIT-CREATED-BY: agent/skasm-split2 and agent/skasm-ids are rebased on wireop (ids b0621ec634), wait for ids.txt.
- FS-SKETCH-ENTITY-WIREOP LANDED 07:25 (cd5cb2bf23), ticked, in the notes. 1dc32b with bin-hd: unit skasm-cy on ymini (cy.txt, CYDONE).
- spark: ended the pace comparison (skasm-labs), the old app replays (skasm-b17) and skasm-nf (store test must fail without its fix: still to do, any host). Only skasm-tz (scissor-lift) waits there.
- Notes: send the lead one line per landing. Don't write to the lead until woken after the compaction.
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
