# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 11:05 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now
- **P0 FS-FOLD-AFTER-SPLIT-FAILS: QUEUED aece49ef2d (11:58, agent/skasm-fold, one commit on main).** Cause: since 53bb7138b5 a solid's edge keeps its sheet metal attribute under its CURRENT name when a
  cut renames it; accept.rs `definition_type` looked under the pick's saved name and dropped the pick. The document is as v0.4.118's again (32 / 82 / 9226.6846), noshape-custom and -model green (897), the 81
  public sheet metal / custom documents on ymini differ from live in 7, the same 7 without the fix. A parity run reads documents with today's names, so it can't see such a fault: only a SAVED document can (qa's 191).
  When landed: tick the ticket; delete ymini skasm-keep/p0, vibe2 ~/keep/skasm/fold, local /root/tmp/skasm/{fold,p0t}.
- **SM-ROUND-RELIEF-FAILS (P1, new ticket): a sized round corner relief is an Error at most sizes,** in v0.4.118 too; found by the T2 test an_under_sized_corner_relief_warns, red on the Mac only (12 mm). Next after the two sketch tickets.
- Asked of live2 in the relay file (11:55): a Flange on an edge a later cut splits in two, one piece or both (ours one).
- **Corner break (agent/skasm-cbreak ab373b3730, now on aece49ef2d, no longer on skasm-mid):** crates' tests and clippy green 12:2x. Unit skasm-cbk2 (ymini, cbk2.txt, CBK2DONE): its parity model and all slow
  sheet metal / FeatureScript tests. Green (only an_under_sized_corner_relief_warns may fail): land it for the next release, once aece49ef2d is on main.
- **Order from the lead (12:2x):** 1 SKETCH-MIDDLE-BACK-EDGE, then the plane seen edge on; 2 the midpoint box (hm1218-vperp2, the four wake-stop takes) before anything lands; 3 SM-ROUND-RELIEF-FAILS;
- **Waiting runs (13:20):** vibe2: skasm-rr (round reliefs, rr.txt, RREND; clean commit ready: agent/skasm-round2) → skasm-stc (agent/skasm-stack-c = split-edge flange + plane seen edge on; model sheetmetal tests, then the whole UI crate; flsp/stc.txt, STCEND) → ymini, after skasm-cbk2 too: skasm-mid2 (switches the worktree skasm-next to agent/skasm-mid2 itself; mid2/mid2.txt, MID2END). Don't switch skasm-next while these run; new commits go through a temporary index (GIT_INDEX_FILE, commit-tree). skasm-stack-c before queuing: the slow sheet metal and FeatureScript tests, and the app replay of hm1226-edgeback.
- **SKETCH-MIDDLE-BACK-EDGE:** the UI test (in agent/skasm-stack-c) passes on lavapipe, so it doesn't show the fault: the traced app on spark (skasm-em3, skasm-jud) is next.
- **State 12-27 13:35. Queue nothing to land before the lead says the 0.4.119 branch is cut.** vibe2 is for the release until about 16:30 (small, low-priority runs only); spark is full until about 15:00 (2 GB free, hold set at 13:24).
- **SPLIT-PIECE-NAME-COLOUR** (05:00 release, the lead: no rush): written on agent/skasm-look (bc03ad5ce3, off main f6aa866bdc), not compiled yet. `PartProperties::pieces` keeps the pieces' look per cutting feature, `StudioDisplay::pieces` / `Context::pieces` say which part a piece is of, every writer of a name or colour calls `keep_pieces_look`. Tests `a_cuts_pieces_keep_their_parts_name_and_colour` (model) and `the_first_piece_of_a_cut_is_renamed_alone` (ops e2e). Unit skasm-eon (behind skasm-stc, vibe2, worktree skasm-next detached): /root/tmp/skasm/rr3/look.txt. Before landing: noshape-model, -custom, -ops, -assembly full tests, the slow split tests, the nine split documents unchanged, a file saved by the current main opens the same. Send the lead the sha.
- **Unit skasm-rr3** (ymini2, waits for its slot; /root/tmp/skasm/rr3/rr3.txt): agent/skasm-try = agent/skasm-stack-c2 (flange, plane seen edge on, the flange test's scope set) + agent/skasm-round3 (round relief cutter stops short of the bend's axis). ROUNDDONE = the sizes, SLOWDONE = the slow sheet metal and FeatureScript tests. skasm-round and skasm-round2 failed at every size (13:15).
- **skasm-stc** (vibe2): the flange test failed only for want of a merge scope in the test (fixed in stack-c2); its UI part still ran at 13:30 (flsp/stc.txt): the two new edge-on tests must be ok.
- **skasm-ids is green** (model 894 + 167 passed, IDSDONE): agent/skasm-ids and agent/skasm-split2 may land after their slow tests. **agent/skasm-horord failed**: `horizontal_on_two_points_turns_the_second_about_the_first`, the point picked second stayed at (15.145, 7.022), live (13.849, 12.254); something moves the line's end before `level_points` (not `place_second_line` or `carry_free_line`): trace it on ymini2.
- **skasm-em3 and skasm-jud ended without a run** (spark: ssh rc 255; the replays still waited for the slot). Start both again when spark is free (em3/em3.sh, jud/jud.sh; rewrite the variable deletes in them first).
- skasm-cbk2 (ymini) still waits, then skasm-mid2.
- **Missing dimension:** live2's four cases all place it; likely a red constraint tile 2 to 3 px from the second click. No code until live2's next take.
  4 the chamfer stack goes in after the release branch is cut (about 15:15, the lead says when). qa passed all 253 documents with the fold fix; nothing more from me for tonight.
- /root/tmp/skasm/gog and idssrc are deleted (5 GB).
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
