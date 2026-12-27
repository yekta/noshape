# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 14:00 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now
- **State 12-27 13:47.** aece49ef2d (FS-FOLD-AFTER-SPLIT-FAILS) is in the release branch and reaches main with the lead's stack 612f0a23db (queued 13:33, about 14:20). **Once that's on main I may queue the corner break and the
  chamfer stack** (the lead, 13:37): rebase first, run the slow sheet metal and FeatureScript tests before each. vibe2: small runs at low priority until about 16:30; spark full until about 15:00.
- When aece49ef2d is on main: tick the ticket; delete ymini skasm-keep/p0 (my files only, look first), vibe2 ~/keep/skasm/fold, local /root/tmp/skasm/fold and /root/tmp/skasm/p0t.
- **SPLIT-PIECE-NAME-COLOUR** (05:00 release): agent/skasm-look **84d1293d8a**. First run (14:00): compiles, but a later piece lost a colour set by code in the same feature: the ids are renamed at the feature's end
  (custom/host/mod.rs), `part_appearance` wasn't; fixed. Unit **skasm-look7** (rr3/look7.txt, LOOK7END, vibe2) reruns everything on it plus the whole model and custom crates. Before it: unit skasm-eon (rr3/look6.sh, vibe2, after skasm-stc; rr3/look.txt, LOOKEND) compiles it, runs its two tests, builds its CLI (~/tmp/skasm/ck/cli-look),
  then ck.py (files saved by v0.4.118, main and the fix, each opened by the others: main itself fails only "new renamed 0" and "new renamed 2", as it should) and qa's nine split documents (nine.py: "differ 0"). Then the full
  model, custom, ops, assembly(-ui) and part-studio-ui tests, the slow split tests, the sha to the lead, land. Files from v0.4.118 open as in main (later pieces have their own numbers there, SPLIT-PIECE-IDS).
- **SM-ROUND-RELIEF-FAILS:** agent/skasm-round3 builds all six sizes with live's 25 faces and 53 edges; volumes 0.09 to 0.17 mm³ above live's (8 mm: 8468.3340, live 8468.1680), the base's is exact. Unit skasm-rr4 (ymini2, after
  skasm-rr3; rr4/rr4.txt, RR4END) measures it with 16 to 128 sections and lists the faces at 8 mm (log skasm-keep/rr4/s32.log) against live's (round-relief-1227/relief-t1.json). It edits worktree skasm-perp: before using that
  worktree restore crates/custom/src/custom/host/sheetmetal.rs and crates/model/tests/sheetmetal_std.rs there. Don't widen the test's 0.01 mm³ without the cause.
- **Flange on both pieces (agent/skasm-stack-c2):** its test's notch failed as an Extrude ("failed: None") also with the merge scope; rr4 cuts in both directions (rr4/std-flange.rs = the clean file). Green there: commit it.
- **Plane seen edge on (stack-c2):** the whole UI crate is green (1490 passed, 13:50). Next the app replay of hm1226-edgeback (t1, t2) on spark. Dimension: live2's first run says the plane lights and is taken up to 5 or 6 px over
  a face, with or without a pick, the face never; Coincident the same. **Code nothing for that before live2's second run and its clean Coincident take.**
- **Slow sheet metal / FeatureScript tests of agent/skasm-try:** 250 passed, the 2 failed are the relief volumes and the flange test above (13:48; they take 81 s).
- **Corner break (agent/skasm-cbreak ab373b3730):** skasm-cbk2 (ymini, about 17 tickets there) → skasm-mid2 (midpoint box).
- **Chamfer stack:** agent/skasm-pcb d7da81a1a5; lp/lp.diff goes in as its own commit; tell core when it's on main. **agent/skasm-horord efb2de4f5b** on top: only its test was wrong (the point is drawn AFTER the line, as in live's
  take; main's rule in `level_lines` turns what was drawn later); needs one run of the scene tests.
- agent/skasm-ids and agent/skasm-split2 are green, their slow tests still to run.
- **skasm-em3 and skasm-jud** (spark, after 15:00): start again with em3/em3.sh and jud/jud.sh (the deletes are written out now).
- **Missing dimension (12-26 20:57), solved by live2 (hm1227-sk-dimtile t1 = t2):** a second click on a constraint tile, or 5 px beside its edge, places no dimension; 16 px beside it does. Main has that rule since b11
  (sketch.rs ~8116, DIMENSION-ON-TILE-MARGIN), so nothing to code yet: play both takes once they're on main, then see why the old take differed (its red tile, over-defined sketch, 2 to 3 px from the click).
- **SKETCH-MIDDLE-BACK-EDGE (P1): the cause written here at 12:10 was WRONG.** The view there is from below (N pressed twice, direction +z), so id 8 (z 0, CapStart) IS the front edge and the Mac
  player picks it right at all three places. Don't write the "look among the part's edges" fix. The fault shows only in the app: /root/tmp/skasm/em2/o1 (Linux), step 88 gives z 5.000, steps 101 and 114 z 0.
  Suspect: `midpoint_armed` in `update_hover` (behaviors.rs ~5121-5149): a snapped edge stays armed while the pointer is in the middle's window, also when the raw pick is no edge. Not shown yet.
  Unit skasm-em3 builds a traced app on spark (em3/em3-patch.tmp.py: PICK, HOVER, MIDDLE lines; em3.txt, EM3BUILT) into ~/tmp/skasm/jud/app-em3; my waiting job skasm-jud plays em2-mini with it if the
  app is there when it starts (jud/out/em3/em2-mini.json.stderr, "DONE3"); if it wasn't, one slot ticket of its own. Then read the HOVER lines round step 87-88: which edge is armed, and since when.
- **SKETCH-COINCIDENT-PLANE-EDGE-ON (P1, new ticket; hm1226-edgeback s709, both takes):** Coincident, a sketch point picked, then (0, 30) on the Right plane's trace over the disc's face: live COINCIDENT with
  JEC, the point goes to x = 0; ours nothing. With nothing picked ours takes the plane there as live does (s544). Read so far: the click path takes a lit plane, `pick_kinds` doesn't filter;
  left: `dimension_skips_plane`'s off_outline (2 px), `external_entity`, or the hover after a pick. Next: a UI test like `the_dimensions_second_click_on_an_edge_on_planes_trace_picks_the_plane` with
  Tool::Constraint(Coincident) and a point, with and without a face under the pointer; print which condition refuses it.
- **SKETCH-MIDPOINT-SNAP-8PX (skasm-mid):** the six reach takes: 30 and 45 degrees match, 60 differs at s83 (live COINCIDENT, ours HORIZONTAL; 100 of 108 states, both takes): look at it before landing. The old and
  new rule compared over bad.lst: after OLDNEW in the same file: **WORSE, don't land f0790188ff as it is**: ev1215-probe-wake-stop…quarter-150ms and -300ms (both takes each) match with the old rule and get a constraint too many at s29 with the new one, hm1218-vperp2 loses 18 states. The box must not hold there (a point woken by a stop?): read those takes first. hm1226-edgeback s710 confirmed with graphics, both takes (live makes the Coincident with the plane seen edge on, ours nothing): file it, fix it.
- Unit skasm-cbk (ymini) runs the corner break's tests; skasm-cbreak stays checked out in skasm-next until CBKDONE.
- **The lead (04:17): the go-ahead holds for everything on this list, always; never end a turn waiting for it, take the next ticket.**
- **Landed and ticked:** the goggles seam fix 3a8bdac9, the work limit 3d67f472. 7dfc312a (long lines, Split colour) and ec3100a8 (CPU clock), 12:53; the note lines went to the lead. aece49ef2d (fold) is being checked.
- **NO-APPROVAL-PROMPTS (DECISIONS 12-27):** never a variable or $(...) in a delete's path, not in scripts or here-documents either: full exact names, scripts that delete through the Write tool.
- **Running 12:56:** skasm-eon (vibe2: UI tests of the plane seen edge on and the front edge's middle, branch agent/skasm-edgeon; eon.txt), then skasm-rr (vibe2: round reliefs of 8 to 15 mm against live's volumes, old cutter and new; branch agent/skasm-round, wip with a trace; rr.txt). Then switch skasm-next to agent/skasm-mid2 and start /root/tmp/skasm/mid2/mid2.sh (ymini; compare with cmp2.py): a middle wakes from the old reach, a click takes the wide box.
- **SKETCH-MIDPOINT-SNAP-8PX: agent/skasm-mid f0790188ff** (on ec3100a8): live2 confirmed the box at 10:34 (its numbers count from the point the click stands for, 0.5 px right of and 0.46 px above the
  pixel; ours from the pixel: every click fits). Solver tests green; 3,709 takes played (ymini skasm-keep/mid/run.txt; sel.py lists those the new reach touches: 151, 51 of them not a match, bad.lst).
  Unit skasm-em2 plays live2's six hm1227-midreach takes (REACH lines) and bad.lst with the old rule and the new (OLDNEW lines: a diff). Nothing worse: land it from skasm-next.
- **SKETCH-MIDDLE-BACK-EDGE (P1, reopened):** the mini take /root/tmp/skasm/em2/sc/em2-mini.json (120 steps) shows it in the app at step 89. `PickRules::front` (viewport.rs) doesn't bring the
  front edge there; the click's own search leaves hidden edges out, so it's the lit edge that is wrong. Unit skasm-em2 plays it traced (em2/em2.txt: PICK, FRONT, MIDDLE, PLACED lines; ticket set
  aside on ymini since 10:58 by the lead's order, comes back by itself). The app takes 4 minutes for it here: build hosts only.
- **New, to confirm in the same run (REACH hm1226-edgeback, with graphics):** step 710: Coincident on a sketch point, then the Right plane seen edge on (JEC): live makes the constraint, ours
  nothing; with nothing picked before (step 546) ours takes the plane as live. Confirmed: file it and fix it.
- **dimown-diameter, -radius (TAKES-1225-SKETCH):** the rule is in the code and tested; three short takes (dimo/sc) are in skasm-jud's list on spark. dimown-dia-a: dimo/judge.py on ours' output, the
  geometry mustn't change after step 60 (live's states hold more entities, so run.py's verdict means nothing there). Both good: tick the ticket.
- **skasm-pcb (13 commits, rebased on main 10:26, checked out in worktree skasm-perp; old tip in tag skasm-pcb-old):** j10 is green (solver tests; takes differ by 0.0001 mm at most, but for
  hm1226-lprof-lieneg and -lowrev, edgeback s710, all new takes). Unit skasm-pcbt (ymini2, after skasm-ids; pcbt.txt, PCB1DONE, PCB2DONE): full tests, the parity tests, the T2 chamfer
  test, the UI crate. Green: land from skasm-perp and **tell core the chamfer rule is on main** (INFENTO-PEDAL-FILLET: 24 faces, 66 edges, 87,057.04 mm3). Then agent/skasm-horord 8bcc47b583 on it (HORDONE).
- **L profile drawn the other way round (hm1226-lprof-lowrev, -lieneg):** the step's line is Perpendicular there, not Horizontal, and the rule in constructive.rs passed it over. Written, not
  compiled: /root/tmp/skasm/lp/lp.diff (patch -p1; solver and its test). skasm-pcbt's part 2 tries it after PCB2DONE (tests lpsketch, all lprof takes, LPDONE). Green: its own commit after skasm-pcb.
- **Chamfer stack (skasm-pcb d7da81a1a5, worktree skasm-perp): ALL GREEN 12:14** (model crates 895, parity 152, the T2 chamfer test, sketch and scene, the UI crate, takes: only 0.0001 mm). The L profile fix
  on top (/root/tmp/skasm/lp/lp.diff) is green too: solver tests and all hm1226-lprof takes match. Not queued on purpose: it changes chamfers of saved documents, so AFTER tonight's cut. Then: run the T2
  sheet metal tests once (it has the flex PCB's Finish), commit lp.diff as its own commit, land.sh from skasm-perp, tell core the chamfer rule is on main (INFENTO-PEDAL-FILLET waits for it).
- **Corner break's Curvature section: agent/skasm-cbreak 91021cdc78** (on skasm-mid; checked out in worktree skasm-next, don't switch it while unit skasm-cbk waits). Unit skasm-cbk (ymini,
  after skasm-em2; cbk.txt: tests break / all / clippy, the parity model, CBKDONE). Not compiled before. Green: lands together with skasm-mid (one commit each); if skasm-mid needs a change,
  cherry-pick 91021cdc78 onto the new one. MODELS-1222-SHEET-METAL then has hem-jog and loft-basic left.
- **skasm-ids (ymini2, after skasm-pcbt; ids.txt, IDSDONE):** its first run tested nothing (the script's log folder was overwritten by libcheck's K; fixed). split2 and ids; green: FS-SPLIT-CREATED-BY (agent/skasm-split2 54fc50eb13), then agent/skasm-ids b0621ec634.
- **TESTS-LEAVE-FOLDERS: agent/skasm-tmp**, rebased and tried (rb.sh, nested runs, exit codes). Land it from worktree skasm-handoff once the three release changes are on main: it changes land-checks.sh.
- **skasm-jud (spark, waits for the slot; jud/jud.txt):** 41 app replays with qa's build of main 1729fc2c; they judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750,
  SKETCH-LINE-FROM-EDGE-VERTICAL, ASM-INSERT-TWO-CLICKS, ASM-FASTENED-EDGE-ORIENTATION, SKETCH-EDGE-BEHIND-EDGE.
- **skasm-cy (1dc32b with bin-hd, cyq.sh, ymini):** queue it again after em2.
- **CONSTRAINED-SURFACE-NORMAL-EDGE** is fixed within 1% (248c543656, its kernel test); play cs105-normal-edge once, then tick it.
- scissor-lift's second opening again on a quiet spark (tz2.txt: load 11 to 21, too busy to say). The store test must fail without its fix: still to do, any host.
- SKETCH-DROP-LEVEL-NEEDS-REST waits for live2's rest times (hm1226-ptvert3 t2).
- Deleted 10:20: skasm-perp's copies on vibe2 and ymini, ymini's skasm-next debug/incremental. ymini2's copy and the worktree stay until skasm-pcb has landed.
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
