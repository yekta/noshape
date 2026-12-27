# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 19:18 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Newest (12-27 19:18, wins over what stands below)
- **One stack now, agent/skasm-all a8f98a4913** (checked out in worktree skasm-next), three parts in landing order, all for 05:00, queue by 22:00:
  1. piece names: agent/skasm-look-m 4f07063e25 (SPLIT-PIECE-NAME-COLOUR, 1 commit); 2. midpoint: agent/skasm-both 6a3fef291c (7 commits); 3. arcs: 3 commits (from skasm-perp's working files by rmu/split.py = agent/skasm-arcfix).
  Land each from skasm-next; a later land must contain the earlier one. agent/skasm-midbox, -arcfix, -arcdrag are the parts' older bases.
- **Arc dragged by its centre:** live2's rule (63 drags, no exception): the right end stays if it is at least 25 degrees lower than the left one, measured along the line between the ends; in every other case the left end stays. Ours, the end furthest
  towards 22.5 degrees left of straight down (`ARC_KEPT_TOWARDS`), is the same rule with its threshold at 22.5; my fit of 62 drags allows 20.25 to 25. live2 records 21 to 24 degrees, and ends one above the other: then
  run `bash /root/tmp/skasm/ac9.sh` (fit, rewrites the table test in skasm-perp), set the constant, check ends one above the other (ours keeps the lower), run rmu/split.py, replay onto agent/skasm-both.
  Not the cause: lower end 50 of 62, written first 33, larger parameter 29 (ac10.py). The table test hasn't run yet.
- **Runs:** none of the corrected code has been tested yet.
  - skasm-mid5 (ymini, waiting; host copy = skasm-all's tree): sketch and scene tests, player over 3,717 takes, UI crate. mid5/mid5.txt; host skasm-keep/mid5/run2.txt, compare with mid2/cmp3.py (cmp2.py read the wrong half of both.txt).
  - skasm-look10 (spark, /root/tmp/skasm/look10/look10.txt): CLI, saved files (CKB with main6f548acc as v0.4.118), nine documents, PIECES, OPS, FULL, SLOW, CLIPPY. Afterwards copy ~/tmp/skasm/look10/w/new.json to pn/new.json,
    extract old.json from pn/old.tgz, python3 pn/judge.py: expected "FILES 15 bad 0". Nine: "new" must equal "old" in nine.jsonl. Its tree = piece names + midpoint + arcs.
  - skasm-arcs2 (spark, arcs2.txt): sketch tests and clippy on skasm-perp. skasm-box6 (spark): its CLIPPY and UI steps now build the same tree; SCENE and TWO were red on the older code (below).
  - skasm-arc1 = ymini2 ticket 66652 (rmu/arc1.txt), running since about 19:17: piece names + arcs. SKETCH failed on the old compile error; the corrected crates/sketch went into its copy at 19:19, after PIECES,
    FULL and CLIPPY had failed on it as well. At most its SLOW counts; look10 (spark) answers for the piece names, or a new ymini2 ticket with skasm-all's tree.
  - skasm-judq (spark, after bool's picks): replays, jud/judq.txt.
- **Fixed today after the player's run of the older midpoint code (worse 4, better 10):**
  a point tied to nothing that stood by the Origin's level before the drag takes no Vertical (hm1225-slowplane s306, t1 and t2); an ellipse's second click wakes no middle (hm1224-rare-snap s123);
  a middle wakes while an alignment is lit too (sk28-trim-drag-through-undo s23). Open: sk550-trim-b-top s15, ours HORIZONTAL, live PERPENDICULAR (matched before): look at it in mid5's result. us201-tangent-circle: its first
  take is worse, --t2 and --t3 now match (live's takes differ).
- **Spark's disk limit is 512 GB for the whole account** (hold 19:13 to 19:17, cleared by the lead). Mine: skasm-next/target 49 GB. Release folder and old test programs deleted; scis/cli kept.
- Core knows the chamfer rule is on main (ac557433ae, c2eed77c09, fe7dccfdf6, 1c7d987c44; not 193c540f5f) and checks the pedal's Chamfer 3 itself. If it is off, it comes back to me.
- Tickets ticked and landed: de9ac6b5ce. Still to play in the app on spark: hm1227-sk-planeedge, -planeedge2, hm1226-edgeback, then after the landings hm1224-ses-arcprofile, hm1224-rare-drag, em2-mini, hm1224-edgemid2, hm1223-feel-hook,
  sp154c-tangent-arcs. Then delete the old branches (skasm-c3land, -stack-c3, -pcb, -cbreak, -horord, -rel, -try, -round3, -mid2, -mid3, -mid4, -droprest, -stack-c, -stack-c2, -look, -look-c3) and tags skasm-pcb-pre, skasm-pcb-old.
- After the look: agent/skasm-stack-d 5d672519ae (FS-SPLIT-CREATED-BY), rebase, slow set, land; it replaces skasm-split2 and skasm-ids.

## Now
- **vibe2: no builds or tests before 16:30 UTC** (the lead; qa's release takes). land.sh may queue (it skips its clippy while the hold lasts), checks start at 16:31.
- **1. SPLIT-PIECE-NAME-COLOUR (05:00 release):** agent/skasm-look **34216bd419**. The renumbered pieces' colours by code now move along with them (eval.rs `new_piece_id`). Unit skasm-look8 (spark, worktree skasm-next, look8.txt, LOOK8END; logs spark
  ~/tmp/skasm/look8): PIECES, OPS, SLOW, FULL, CLIPPY. Green: land.sh from skasm-perp (free) in a unit, the sha to the lead, one line to qa. After 16:30 on vibe2: build the CLI, ck.py (its last verdict was lost; expected bad 0) and nine.py (last: 9
  documents, differ 0); commands in rr3/look7-host.tmp.sh.
- **2. Corner break + chamfer stack: QUEUED 14:49 as e2389980** (skasm-perp, 16 commits; checks from 16:31). Tested: slow set 617 passed (the 3 failures known or since fixed), SKETCH, SCENE, OPSLIB green; ymini's `an_under_sized_corner_relief_warns` is
  SM-ROUND-RELIEF-FAILS on a Mac, fixed by item 4. Clippy not run yet. Landed: **tell core the chamfer rule is on main** (INFENTO-PEDAL-FILLET: 24 faces, 66 edges, 87,057.04 mm³), delete branches skasm-cbreak, skasm-pcb, skasm-horord, skasm-rel,
  skasm-try, skasm-round3 and tags skasm-pcb-pre, skasm-pcb-old. MODELS-1222-SHEET-METAL then has hem-jog and loft-basic left (both rare, studied, optional).
- **3 + 4. Flange on a split edge, plane seen edge on, round relief:** agent/skasm-stack-c3 **0eb32a46a7** (4 commits on main; stack-c2 + the relief). Unit skasm-eon3 (ymini2, my ONE ticket there; eon3.txt, EON3END; logs ymini2 skasm-keep/eon3): FLANGE,
  EDGE, SLOW, UI, CLIPPY. Green: land from skasm-perp after item 1. Then play hm1227-sk-planeedge, -planeedge2, hm1226-edgeback and hm1227-sk-dimtile t1, t2 in the app on spark (live2's takes are not on main yet at 14:53).
  **Round relief, cause of the 0.09 to 0.17 mm³:** live's own evVolume. All 25 faces have live's areas within 0.001 mm²; the volume live's faces enclose (plates' areas + 3 x the inner cylinders') is ours within 0.006 mm³ at all six sizes, and equal to live's
  volume wherever no wall is lofted (1 mm, square reliefs). rr4/volcheck.py, rr4/facecmp.py. The test compares with that volume at the same 0.01 mm³.
- **5. agent/skasm-stack-d 70706c1d40** = skasm-look + skasm-split2 + skasm-ids rebased (4 commits; the wireOp one is on main already): needs PIECES' slow set (look8.tmp.sh) on spark after look8, then land. Delete skasm-split2, skasm-ids, skasm-tmp after.
- **TESTS-LEAVE-FOLDERS landed** (fd2d2b8342).
- **skasm-mid2** (midpoint box) waits for its turn on ymini (mid2/mid2.txt, MID2END; compare with mid2/cmp2.py). Never list ~/tmp/skasm/ck on vibe2 (hundreds of files).
- **Missing dimension (12-26 20:57), solved by live2 (hm1227-sk-dimtile t1 = t2):** a second click on a constraint tile, or 5 px beside its edge, places no dimension; 16 px beside it does. Main has that rule since b11
  (sketch.rs ~8116, DIMENSION-ON-TILE-MARGIN), so nothing to code yet: play both takes once they're on main, then see why the old take differed (its red tile, over-defined sketch, 2 to 3 px from the click).
- **SKETCH-MIDDLE-BACK-EDGE (P1): the cause written here at 12:10 was WRONG.** The view there is from below (N pressed twice, direction +z), so id 8 (z 0, CapStart) IS the front edge and the Mac
  player picks it right at all three places. Don't write the "look among the part's edges" fix. The fault shows only in the app: /root/tmp/skasm/em2/o1 (Linux), step 88 gives z 5.000, steps 101 and 114 z 0.
  Suspect: `midpoint_armed` in `update_hover` (behaviors.rs ~5121-5149): a snapped edge stays armed while the pointer is in the middle's window, also when the raw pick is no edge. Not shown yet.
  Unit skasm-em3 builds a traced app on spark (em3/em3-patch.tmp.py: PICK, HOVER, MIDDLE lines; em3.txt, EM3BUILT) into ~/tmp/skasm/jud/app-em3; my waiting job skasm-jud plays em2-mini with it if the
  app is there when it starts (jud/out/em3/em2-mini.json.stderr, "DONE3"); if it wasn't, one slot ticket of its own. Then read the HOVER lines round step 87-88: which edge is armed, and since when.
- **SKETCH-MIDPOINT-SNAP-8PX (skasm-mid):** the six reach takes: 30 and 45 degrees match, 60 differs at s83 (live COINCIDENT, ours HORIZONTAL; 100 of 108 states, both takes): look at it before landing. The old and
  new rule compared over bad.lst: after OLDNEW in the same file: **WORSE, don't land f0790188ff as it is**: ev1215-probe-wake-stop…quarter-150ms and -300ms (both takes each) match with the old rule and get a constraint too many at s29 with the new one, hm1218-vperp2 loses 18 states. The box must not hold there (a point woken by a stop?): read those takes first. hm1226-edgeback s710 confirmed with graphics, both takes (live makes the Coincident with the plane seen edge on, ours nothing): file it, fix it.
- **The lead (04:17): the go-ahead holds for everything on this list, always; never end a turn waiting for it, take the next ticket.**
- **Landed and ticked:** the goggles seam fix 3a8bdac9, the work limit 3d67f472. 7dfc312a (long lines, Split colour) and ec3100a8 (CPU clock), 12:53; the note lines went to the lead. aece49ef2d (fold) is being checked.
- **NO-APPROVAL-PROMPTS (DECISIONS 12-27):** never a variable or $(...) in a delete's path, not in scripts or here-documents either: full exact names, scripts that delete through the Write tool.
- **SKETCH-MIDPOINT-SNAP-8PX: agent/skasm-mid f0790188ff** (on ec3100a8): live2 confirmed the box at 10:34 (its numbers count from the point the click stands for, 0.5 px right of and 0.46 px above the
  pixel; ours from the pixel: every click fits). Solver tests green; 3,709 takes played (ymini skasm-keep/mid/run.txt; sel.py lists those the new reach touches: 151, 51 of them not a match, bad.lst).
  Unit skasm-em2 plays live2's six hm1227-midreach takes (REACH lines) and bad.lst with the old rule and the new (OLDNEW lines: a diff). Nothing worse: land it from skasm-next.
- **SKETCH-MIDDLE-BACK-EDGE (P1, reopened):** the mini take /root/tmp/skasm/em2/sc/em2-mini.json (120 steps) shows it in the app at step 89. `PickRules::front` (viewport.rs) doesn't bring the
  front edge there; the click's own search leaves hidden edges out, so it's the lit edge that is wrong. Unit skasm-em2 plays it traced (em2/em2.txt: PICK, FRONT, MIDDLE, PLACED lines; ticket set
  aside on ymini since 10:58 by the lead's order, comes back by itself). The app takes 4 minutes for it here: build hosts only.
- **dimown-diameter, -radius (TAKES-1225-SKETCH):** the rule is in the code and tested; three short takes (dimo/sc) are in skasm-jud's list on spark. dimown-dia-a: dimo/judge.py on ours' output, the
  geometry mustn't change after step 60 (live's states hold more entities, so run.py's verdict means nothing there). Both good: tick the ticket.
- **skasm-jud (spark, waits for the slot; jud/jud.txt):** 41 app replays with qa's build of main 1729fc2c; they judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750,
  SKETCH-LINE-FROM-EDGE-VERTICAL, ASM-INSERT-TWO-CLICKS, ASM-FASTENED-EDGE-ORIENTATION, SKETCH-EDGE-BEHIND-EDGE.
- **skasm-cy (1dc32b with bin-hd, cyq.sh, ymini):** queue it again after em2.
- **CONSTRAINED-SURFACE-NORMAL-EDGE** is fixed within 1% (248c543656, its kernel test); play cs105-normal-edge once, then tick it.
- scissor-lift's second opening again on a quiet spark (tz2.txt: load 11 to 21, too busy to say). The store test must fail without its fix: still to do, any host.
- SKETCH-DROP-LEVEL-NEEDS-REST waits for live2's rest times (hm1226-ptvert3 t2).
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
