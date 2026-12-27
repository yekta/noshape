# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 21:14 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Newest of all (12-27 21:14, wins over what stands below)
- **Midpoint and arcs (agent/skasm-all2 a769d64f39, skasm-perp): RED, not queued.** By the lead's rule (all green by 21:45, nothing half-checked) they go into
  the next release, unless a fix has been through solver tests, takes, clippy and the UI crate by then.
  - ymini2 pmain, REAL main (be1dd4a4e9 + the player fix): done 21:04, 3,709 takes. Built 20:51:19, before ui8 copied its sources there at 20:51:41.
  - ymini 91613 (sa8, a769d64f39): done 21:12. Named takes rc 0, 3,715 takes played, clippy rc 0, **solver and scene tests rc 101** (one failure).
  - ymini2 66699 (ui8, whole UI crate, a769d64f39): started 21:04, still running at the last look. mid5/ui8.txt; host skasm-keep/ui8/ui.log.
  - Compare again with `bash /root/tmp/skasm/mid5/final.sh`. Against real main: 7 takes better, **4 worse**, the six hm1227-midreach takes were not played on main
    (the three t1 match on mine). Each worse take was played once per version; the lead wants both versions played once more before it is called a fault.
  - **The failing test:** scene `a_middle_wakes_from_nearer_than_a_click_takes_it` (sketch_mode.rs 20241): at 8.5 px left of a level line's middle it expects the
    click to snap to the middle. The corrected box ends at 8.05 px (live: 8 snaps, 9 doesn't), so that expectation is from the old box; that it wakes nothing
    there (hm1218-vperp2) still stands. The loop stops at this case, so the last one has not run.
  - **The 4 worse takes:** ev1215-probe-wake-stop-vs-walk-a-stop-quarter-150ms and -300ms, t1 and t2, step 29: ours adds a HORIZONTAL and ends the line at y 20.2393,
    the height of the steep line's LOWER END (40.2033, 20.2393), not of its middle (24.2321). Live and main: no constraint, end at (20.6524, 22.1669).
    sa7's output for 150ms t1 is the same, so the first box had it too; the wrong baseline hid it.
    Cause NOT found. Known: the stop at pixel (1233, 438) is 4 px left of and 6.5 px below the middle (origin px (1082, 519.5), 0.275365 mm per px). By the
    code my box snaps to the middle there and main's (7.63 px along, limit 7.5) doesn't; `wakes_middle` says no there. The lower end lies 0.05 px
    outside the square `lit_from` lights points in. Read without finding it: the waking part of `pointer_move` (4150-4410), `lit_from`, `wake_mid`.
    Next: a scene test that jumps (70, 20), (41.58, 22.44), (-5, 32), then clicks (-5, 32) and (20.65, 22.17), printing `woken`, `woken_mids` and the inference
    after each move. States: /root/tmp/skasm/q/{main,sa7,mine}.json.
  - sk550-trim-b-top step 15: the take player's fault; main and mine both match live there and both differ first at step 37 (SKETCH-TRIM-CLICK-BY-TILE).
    sketch-split-at-crossing: main with the player fix matches in full, so SKETCH-SPLIT-PERPENDICULAR-AGAIN was the player's too: tick when the player fix lands.
    sk28-trim-drag-through-undo matches on both. us201-tangent-circle: the same on both (step 62; t2, t3 match).
- Piece names (1a35da94e6): not looked at again since 20:21; the lead said at the start of this turn that they were still in the land queue's tests.
- agent/skasm-stack-d 97b9d57550: checked out in skasm-next, read through (custom host, split.rs, the Explode dialog), no fault found, not compiled. ymini has no
  ticket of mine any more.

## Newest (12-27 20:55, wins over what stands below)
- **Piece names (SPLIT-PIECE-NAME-COLOUR): green, QUEUED since 19:54** as 1a35da94e6 (= 4f07063e25 rebased), third behind psui-bom and 776dfea9 in
  vibe2 ~/land/pending; no run needed. The `skasm-next` in ~/land/failed is an old one (08:26). After landing: sha to the lead, a line to qa, tick.
- **Midpoint and arcs: agent/skasm-all2 a769d64f39 (skasm-perp), queue only if every run below is green by 21:45-22:00; else the next release (lead).**
  - ymini2 24862 and ymini 42439 (tree c0bd59e53c and before) were green but for sk28 step 24, in all four waking variants. Cause: the box round a
    line's middle sat half a pixel off. Exact offsets from live's coordinates (/root/tmp/skasm/fit2.py, origin px (1082, 519.5)): 8 px left snaps, 8.62
    left with 7.42 below doesn't; 7 below snaps, 7.25 doesn't; 7.75 above snaps, 8.75 doesn't. Now the square a pointer lights points in (a769d64f39).
    The SKV variants and the Origin exception are gone, no recording needs them.
  - **THREE runs, started by units here, no hand needed.** Commit under test: a769d64f39 (checked by checksum on both Macs; NOT 0734604a75, which still holds the Origin
    exception in sketch_mode.rs). pmain's player was built before ui8 synced its sources over the same folder: it is real main.
    1. ymini2 pmain: REAL main (be1dd4a4e9 + the player fix), 3,709 takes; built 20:51, playing. mid5/pmain.txt, skasm-keep/pmain/run.txt.
    2. ymini 1798404591.91613 (sa8): named takes, 3,715 takes, solver + scene tests, clippy; about 26 min. mid5/sa8.txt, skasm-keep/sa8/run.txt.
    3. ymini2 1798404702.66699 (ui8): the whole UI crate, about 15 min, behind psui's 63725. mid5/ui8.txt, skasm-keep/ui8/ui.log.
  - **Then: `bash /root/tmp/skasm/mid5/final.sh`** (fetches both, prints the return codes and every take worse than real main). Queue from skasm-perp with
    tools/tiers/land.sh only if: TWO, TESTS, CLIPPY and UI rc 0, no take worse without a named reason (us201-tangent-circle has one: its t2, t3 match),
    sk550 step 15 right on mine (and main's result named). **Anything red or missing at 21:45: next release**, no discussion.
    The piece names be1dd4a4e9 at the branch's foot are the same patch as the queued 1a35da94e6: land.sh's rebase drops them once those are landed.
  - **mid/both.txt is NOT main**: that build already had the first box. Every "worse than main" count up to 20:47 was against it (also ab.py's).
  - **sk550 step 15:** the take player left its pointer on the face after the click on Show constraints, so it never crossed the block's edge as live's
    did. Fixed in c0bd59e53c; my version now gives live's PERPENDICULAR; main's side comes from pmain. Step 37 is a difference of its own, before and after (SKETCH-TRIM-CLICK-BY-TILE).
  - **Arcs:** live2's rule is in: the left end stays unless the right one lies more than 21.1 degrees lower; one above the other: the lower stays. All 64 drags fit.
  - 937c17ee15: a constraint's tile is hit up to 24 px right of its left edge (hm1227-sk-dimtile s96); play t1 and t2 in the app after it.
- **agent/skasm-stack-d is now 97b9d57550** (branch only: checked out in skasm-next again; read through 12-27, untested): the 4 FS-SPLIT-CREATED-BY commits + a click on the Explode step dialog beside its
  fields takes the keyboard off them (ex135-two-instances s16: live's click at (456, 308) hits the dialog, not the part). After uia run
  /root/tmp/skasm/stackd-host.tmp.sh on ymini (copy it into skasm-next, rb.sh from there): model crates, slow set, assembly-ui, clippy, then
  asm-scissor-lift's opening with a release CLI already there (SPEED-ASM-OPEN: the old samples are from before 6939ddf9cf). Land after the piece names.
- **Fixed on main already, only qa's candidate 4a5f765cbc lacked them; tick once played:** SKETCH-LPROF-LINE-ENDS-ELSEWHERE (d767ee2810), SKETCH-TEXT-END-WIDTH
  (c3bacb2ce5). Add hm1226-lprof-lieneg t1, t2 and hm1226-text-end3 t1, t2 to the player's list (sa6.tmp.lst holds neither).
- asm-insert-spline-part-ok s4: ours 1.129 mm (x) and 0.146 mm (z) off. By the numbers live's box round the part is 2.26 mm wider and 0.29 mm taller
  than ours; my reading: a loose box round spline and fillet faces. One take; proposal: leave it.
  asm-spline-revolute-pin-to-spline-face-ok s5: the connector on a spline side, psui's rework.
- **The drawing step (drw431-dim-frame-edge s10): handed over 20:33** (relay live2-c153-0750.md). Live lists the frame line's 7.740 only after Escape, ours once
  placed; both retakes left out the placing click. live2 is asked for a new take; a fault would be psui's.
- Clean-up: spark's skasm-next copy is gone (44 GB). ymini2 agents/skasm-perp (33 GB target) and skasm-keep/{sa6,sa7,pmain,pn} go once the runs above are read.
- FS-DEFAULT-PLANES-ARE-SHEETS: looked at 12-27, left: live moves and deletes the default planes and the Origin for every later feature too, so it
  reaches display, sketch planes and measure; what live's view shows of a deleted plane is not recorded.
- SKETCH-SECOND-LENGTH-AFTER-ENTER: live2 asked for a second take (relay file, 20:58).
- c2-cov2-sm-hem-jog and c2-sm-loft-basic: studied before, rare, optional. Every other open P1 has another owner.
- Spark's judn is DONE. Without a result at the 540 s limit: hm1218-vperp--t2, -vperp2 t1 and t2, hm1224-edgecoin t1 and t2 (cut them or give them longer);
  em2-mini, em2-rev never ran (judn.sh needs -e, not -x).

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
