# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 22:46 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## First of all (12-27 22:46, wins over what stands below)
- **In the land queue:** 98d497b44a (FS-SPLIT-CREATED-BY, worktree skasm-next, agent/skasm-stack-e; its tests were running at 22:43, no failure logged) and
  **0b624969** (midpoint and arcs, 15 commits, queued 22:33, worktree skasm-perp, agent/skasm-all2). Don't switch or commit on either branch before it is through.
  Landed: tick, sha to the lead, a line to qa. Failed: first job. The `regen::a_kept_regeneration_reopens_without_evaluating` failure that `land.sh --status` prints under
  98d497b4 is this morning's (its line 298 is the old file's; the assertion is at 309 now): nothing to do.
- **Not committed in skasm-perp** (all of it: /root/tmp/skasm/perp-all-2246.patch):
  - Second length made driven (sketch_mode.rs, /root/tmp/skasm/len2/second-length.patch) and the trim's Coincident tile in the cutter's row (constraints.rs, tools.rs,
    sketch_mode.rs, /root/tmp/skasm/tile2/trim-tile.patch): their tests and all other sketch_mode tests pass (682, 0 failed, 22:45). Left: two commits, the takes
    (hm1227-dim-twice-*, sk550-trim-b-top, hm1227-coinc-tile, all others against main), clippy, UI crate. live2 22:40: dd458-redundant-dup is confirmed by two takes of today
    and gets replaced with live2's next landing; ours fails it until the second length is on main.
  - onshape_ux.rs: the mirrored cases of the two arc profile tests (keep) and `zz_probe_mirrored` (temporary; without it: /root/tmp/skasm/onshape_ux.before-probe.rs).
  - solver.rs: temporary `diag`: `cp /root/tmp/skasm/solver.before-diag.rs crates/sketch/src/solver.rs` before any commit.
- **SKETCH-ARC-PROFILE-DRAG, the mirrored profile:** the held move is not refused, as I had written: it solves and reports `drag_solved`, but its points miss their places:
  centre (-19.93, -14.97) for (-19.80, -14.87), c (-39.48, 10.22) for (-39.74, 10.07). With the arc's lower end b not held, c stops exactly halfway (-29.77 between
  -19.80 and -39.74), the centre stays. So something else pulls as strongly as the held points. Not the loose lines (`lines_only_turned`): ends in a Symmetric count as held.
  Not known yet what it is. **Running: unit skasm-probe1** (ymini2; /root/tmp/skasm/probe1.txt, result probe1-run.txt, `PRB` lines): the sketch's entities and constraints, the held
  drag with each constraint taken out in turn, and the same points set by hand and solved. Whether live itself keeps the top's height: no, it ends 0.7 mm lower (9.39).
  Then: `drag` in solver.rs should also ask that the held points are met before it takes the held move.
- **drw431-dim-frame-edge (answered by live2, relay 21:46, 21:51, 22:36; nothing written yet):** Dimension tool, the sheet frame's line first, a view's edge after it doesn't pair;
  a click on empty paper draws the frame line's own dimension (7.740 in) there, unfinished and not listed; Escape finishes it (tool off), so does any next click, on an edge
  (which it also picks) or on empty paper (tool stays on): always at the FIRST click's place. The 12-15 takes (-reads, -reads2) never made the placing click, so our rule
  "makes nothing" (drawing_tools.rs: `frame_pick`, the arm at ~1371 and `pending_annotation` ~704; test `the_dimension_tool_makes_nothing_from_the_frame_line`) is wrong.
  Plan: a field on the editor with the placed annotation, shown by `update_preview`, committed by the next click (then handled as a fresh one) and in `cancel`.
  Not recorded: another tool chosen while it is unfinished; whether it stays selected. Second takes are queued at live2.
- **After midpoint and arcs land:** the app replays and ticks listed under "Newest of all"; SKETCH-ARC-PROFILE-DRAG stays open (at s169 and s174 its take is as on main).
- **Explode dialog click (EXPLODE-TRIAD-DRAG):** 97b9d57550 on branch **agent/skasm-stack-d**. Its own test is wrong: in
  `a_click_beside_an_explode_steps_fields_takes_the_keyboard_off_them` (assembly_ui_tests.rs) open with
  `open_assembly_with_front(cx, &pattern_document(cx, "explode-blank"))` for `pattern_assembly`. After stack-e: cherry-pick onto main in skasm-next, run assembly-ui, land.
- live2 22:41: sketch-offset-circle-inward makes nothing today; hm1227-offset-circle-look follows (SKETCH-OFFSET-DISTANCE-FROM-CLICK).

## Newest of all (12-27 21:28, wins over what stands below)
- **Piece names: LANDED bde015f377**, ticket ticked, lead and qa told. Copies deleted (vibe2 skasm-next, spark skasm-perp, ymini2 skasm-keep pn, sa6, sa7; ymini mid5, mid, em2).
- **Midpoint and arcs: next release (17:00), not 05:00.** agent/skasm-all2 **a48fe62558** (skasm-perp), rebased onto main with the piece names.
  - The UI crate was green on a769d64f39 (66699: 1,501 passed). a48fe62558 changes the scene crate, so it has to run again.
  - **The 4 worse takes: played again on both versions, worse again, one cause, FIXED in a48fe62558.** ev1215-probe-wake-stop-vs-walk-a-stop-quarter-150ms, -300ms, t1, t2.
    The walk stops ON the steep line, 9 px in from its lower end. `infer_at` keeps the end's pick square from taking over when the pointer is on a curve, but
    asked that only of an OnCurve snap. The new middle box makes it a Midpoint there, so `square_point_snap` gave the lower end, which woke. Now asked of a Midpoint too.
    Test: scene `a_stop_on_a_line_beside_its_end_doesnt_wake_that_end`. (/root/tmp/skasm/q4/grid.py moves a take's stop over a grid with ready players, no build.)
  - **The failing scene test was wrong, not the code:** 8.5 px left of a level line's middle a click takes the line only (live sk28-trim-drag-through-undo s23: 8.62 px left
    doesn't take the middle). It now expects that, and still that nothing wakes there (hm1218-vperp2). NOT run yet.
  - **Running: unit skasm-sa9, ymini2 ticket 1798406761.10609** (behind psui's, the lead's order): solver and scene tests, the four takes, clippy, 3,719 takes
    (the lprof-lieneg and text-end3 ones too). /root/tmp/skasm/mid5/sa9.txt, host skasm-keep/sa9. Read by `wt.sh`; compare its run.txt with
    mid5/pmain-run.txt (REAL main) by `python3 ab2.py`. **Then a second ticket: the whole UI crate** (ui8-host.tmp.sh, 14 min). All green: land.sh from skasm-perp.
    The lead: if the midpoint part is green by itself and the arcs aren't, queue the midpoint alone.
  - After landing: app replays (em2-mini, em2-rev with -e, hm1224-edgemid2, hm1223-feel-hook, sp154c-tangent-arcs, hm1224-ses-arcprofile, rare-drag, hm1227-sk-dimtile t1/t2),
    then tick SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDDLE-BACK-EDGE, -MIDPOINT-SNAP-8PX, -POINT-ONTO-CIRCLE-TOP, -ARC-PROFILE-DRAG, -ARC-CENTRE-DRAG,
    -SPLIT-PERPENDICULAR-AGAIN (it was the take player's), MEASURE-ARCS-MIN-MAX. live2 21:15: the arc rule is confirmed by arccentre6 too.
    On main already, tick once sa9 has played them: SKETCH-LPROF-LINE-ENDS-ELSEWHERE (d767ee2810), SKETCH-TEXT-END-WIDTH (c3bacb2ce5).
- **agent/skasm-stack-d 97b9d57550** (skasm-next; 4 FS-SPLIT-CREATED-BY commits + the Explode dialog's click focus): unit skasm-stackd, ymini ticket 1798406241.43635, waiting.
  /root/tmp/skasm/stackd/stackd.txt: model crates, slow set, assembly-ui, clippy. Green: land.sh from skasm-next, tick FS-SPLIT-CREATED-BY, EXPLODE-TRIAD-DRAG.
  Its asm-scissor-lift opening (SPEED-ASM-OPEN) was left out: no release CLI of this commit is built.
- **SKETCH-TRIM-CLICK-BY-TILE: cause found, waits for live2.** Live's second click hits the trim's new Coincident tile (hm1227-trim-b-hover t1): it stands as the second tile
  in the CUTTING line's own row (x 1168.5 to 1188.5), ours up-left of the cut end (`glyph_entities`, `point_at_cut` in tools.rs). Size and row spacing are right. Live's
  constraintRefs are sorted by name, so they don't show which entity comes first. Asked live2 21:27 (relay): other trims, a circle as the cutter, a line drawn onto a line.
  Plan: a hint on the constraint, as `Hints::trim_snap`; don't swap a and b, the solver expects the point first in places.
- Waiting for live2 in the relay: SKETCH-SECOND-LENGTH-AFTER-ENTER, drw431-dim-frame-edge (a fault would be psui's).
- FS-DEFAULT-PLANES-ARE-SHEETS and FS-CHANGED-FACE-OLD-QUERY: looked at 12-27 and left (they reach display, sketch planes and measure; low value).
- asm-insert-spline-part-ok s4: a loose box round spline faces, proposal: leave it. asm-spline-revolute-pin-to-spline-face-ok s5: psui's rework.
- Clean-up left: ymini2 skasm-keep/{pmain,ui8} and ymini skasm-keep/sa8 once sa9 is compared; agents/skasm-perp's target (39 GB, ymini2) and agents/skasm-next (85 GB, ymini) once
  their branches land. ymini skasm-keep/{pk,inf,sci,endl}: SPEED-ASM-OPEN's, look first.

## Before that (12-27 19:59)
Everything for 05:00 is in the land queue by 22:00. Midpoint and arcs only if all is green, otherwise the next release.
- **Piece names (SPLIT-PIECE-NAME-COLOUR): QUEUED 19:54 as 1a35da94e6** from worktree skasm-next (agent/skasm-look-l), job
  1798401259702576595-skasm-next-1a35da94 in vibe2 ~/land/pending, behind two batches being checked. No other run needed. After landing:
  sha to the lead, one line to qa, tick the ticket. Don't land anything else from worktree skasm-next before it is through (it would
  swallow the job).
- **Midpoint and arcs: agent/skasm-all2 43a78f042d**, checked out in skasm-perp, still on be1dd4a4e9: rebase onto 1a35da94e6 or main.
  - Arc by its centre: live2's number is in (threshold 21.1 degrees, live between 20.84 and 21.35; ends one above the other: the lower
    stays, confirmed); 11 rows of hm1227-arccentre7 in the table test; all 64 drags fit.
  - `a_profiles_bottom_pulled_leaves_its_top` failed again in sa6: a fillet turns the line's Length into a Distance to the old corner,
    so my exemption never matched. Fixed in 112e0931d7 (`dimensioned` in `lives_line_body_drag`), NOT RUN YET.
  - **Open failure:** UI test `a_takes_clicks_give_lives_constraints`, sk28-trim-drag-through-undo step 24 (live 4 lines and a point with
    MIDPOINT; ours no point). The take WALKS (10 px steps): the walk to step 23 passes 6 px under the first line's middle, the first two
    moves of step 24 pass 3 and 6 px from it, so it must wake. That line lies on the Origin's level, which my Origin exception (the waking
    `mid` match in sketch_mode.rs) hands to the Origin. The uia run tries four variants by the variable SKV (a as committed, b the
    exception not for a middle on that very level, c no exception, d main's waking) with a trace, then plays everything with the first
    that passes. SKV, SKTRACE and the trace in take_player_tests.rs are temporary, uncommitted in skasm-perp: take them out.
  - Runs: skasm-sa6 (ymini2, on the tree BEFORE the Length fix; /root/tmp/skasm/mid5/sa6.txt; was playing the 3,709 takes at 19:58):
    `scp ymini2:noshape-host/skasm-keep/sa6/run.txt`, `python3 mid2/cmp3.py FILE`; expected worse: only us201-tangent-circle, sk550.
    skasm-uia (ymini, behind one ticket; /root/tmp/skasm/uia/uia.txt, host skasm-keep/uia): sketch and scene tests, then the whole UI
    crate, on 43a78f042d (checksums checked at its start). After the last fix the solver tests and the player need one more run.
  - Then land from skasm-perp or skasm-next once the piece names are through, play em2-mini, hm1224-edgemid2, hm1223-feel-hook,
    sp154c-tangent-arcs, hm1224-ses-arcprofile, rare-drag in the app and tick the seven tickets (list under Next).
- sk550-trim-b-top and us201-tangent-circle: explained, no regressions (live recorded again; noted in the take).
- **ASM-MATE-DRAG-433, Cylindrical: psui has it coded (psui-cyl), leave it alone** (relay file, 11:12).
- **Spark's judn (qa's main5aeafcf4), 33 of 44 done at 19:49**, results: `grep states\|match ~/tmp/skasm/jud/outq.log` there. All six fl458 match:
  close SKETCH-FILLET-ARROW-458. ex135: five match, ex135-two-instances s16 differs in the focus (live none, ours a field).
  cp415-two-lines-coincident matches. asm433: rev-* and slider-* fine (rev spin 0.2 degrees off), cyl as above. Open:
  asm-spline-revolute-pin-to-spline-face-ok s5, asm-insert-spline-part-ok s4. em2-mini and em2-rev did NOT run (judn.sh tests a JSON file
  with -x, must be -e): queue them again (SKETCH-MIDDLE-BACK-EDGE).
- Done: 18 old branches and 2 tags deleted (tips in /root/tmp/skasm/branch-tips-1227.txt). SKETCH-OFFSET-DISTANCE-FROM-CLICK: only two
  takes with a jumping pointer left, live2 asked to record them again (relay file). What is left in the player's list was judged on 12-27
  at 14:28 (archive): don't go through it again.
- When nothing uses them: delete the skasm-next copies on spark (44 GB) and ymini (64 GB; skasm-uia uses it).
- **Next stack:** agent/skasm-stack-d e7ed9b582c (FS-SPLIT-CREATED-BY, 4 commits), rebased onto the piece names, checked out in skasm-next,
  untested: run /root/tmp/skasm/stackd-host.tmp.sh on ymini after uia, then land (not before the piece names are through).
- qa's new tickets of 20:00: SKETCH-SPLIT-PERPENDICULAR-AGAIN matches in the player with the midpoint stack: tick it with that landing.
  SKETCH-LPROF-LINE-ENDS-ELSEWHERE: the rule is in constructive.rs with its test (4940b2c7b5), the app still misses: play lieneg in the
  player, then look at what the app does differently.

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
