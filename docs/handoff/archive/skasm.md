# skasm handoff archive (history; the current state is docs/handoff/skasm.md)

Moved here 2026-11-15 19:22 UTC, newest first, as it stood.

## States of 12-28 and 12-29 (moved 12-29 09:28 UTC)

### NEWEST, 12-29 06:05 (read first; it wins over everything below)

**Nothing of mine is in the land queue.** 0057 is on main (9f154c8f47), and so is core's Offset follow-up (0051aeb43e). Order of landing, each only after the lead says 0.4.122 is cut: land6, closed2, then the rest.

**1. agent/skasm-land6** (worktree skasm-next, 57f943b4bf, 45 commits, rebased 06:04 on main 7324e24272 without a conflict): the bundle for 0.4.123, PARKED. **Running: /root/tmp/skasm/l8.txt** (ymini: sketch, scene and part-studio-ui tests, the CLI's slot replays, clippy; ends with L7DONE). Was green on 6bfc11de5c. The tip before the rebase: agent/skasm-land6-main1229.

**2. agent/skasm-closed2** (f00fb3f939, on the old land6), green: one width for a closed path, a distance between two caps. Rebase onto land6 before landing.

**3. agent/skasm-after3** (worktree skasm-perp, 264bba58ec) = closed2 + agent/skasm-second2's nine commits + the mirrored profile's drag (d077d61608) + two fixes of 12-29:
- 53a1b77b01: Trim in a line's middle put the far piece's Coincident in the cutter's tile row (live te150-trim-twice, te151-trim-again). The near piece's tile stays in the row: no picture of live's for a middle trim yet.
- 264bba58ec: `debug` drew a point twice; five model tests count the default planes and the Origin as bodies.
- **Running: /root/tmp/skasm/sc.txt** (ymini2: sketch, custom, scene, model, part-studio-ui, the 642 takes against base48 and c3new, clippy; ends with SCDONE). Before the two fixes: 466 of 642 takes match, main 442; only the two trim takes were worse.
- **Running: /root/tmp/skasm/sb.txt** (ymini): only Infento 1dc32b's parity is left of it. The slow sheet metal, frame, custom feature and std tests are green.
- Then: check by hand that each new test fails without its fix.

**4. Looked at, no code:** ses-arcprofile s170 (see SKETCH-ARC-PROFILE-DRAG); feel-hook s240, ses-editlate/2/5 s61, edgecoin s213, edgemid2 s495 are limits of the take player, not faults.

**5. Waiting for live2:** pullsame t2, pullsame2 t2 and pullsame3 (SKETCH-PULL-POINT-OR-END) (its ticket is on agent/skasm-after3; so far: of several line ends in one place the first drawn is taken, a Point or a circle's centre against a line end has no rule yet), slotbreak3 t2, slotbreak5, closedstay t2, beadslot2 t2, slotwide2, slotpin2, tilerows t2, plumbcorner5.

**6. On landing:** one line to qa (slots saved askew move their sides on opening on purpose; judge paths by the file); tick the tickets. After the bundle: one spark ticket with a new app for qa's 44 recordings, br3, br4, br6 and the spline pair.

**7. Clean up when done (exact names, look first):** vibe2 ~/agents/skasm-pr/{clip700 (private), p57, slotui}; ~/agents/skasm-occt57 (ask bool first). Here /root/tmp/skasm, /root/keep/skasm-clip. Branches agent/skasm-land4, -land4-bak, -land5, -land6-old, -land6-pre, -land6-main1229, -closed2-pre, -closed2-wip, -after3-pre, -dragbefore, -probe-level after the landings; agent/skasm-second after second2 has landed. The clip is private: this machine or vibe2 only, 4 GB, one at a time.

### 12-28 14:56 (where the section above differs, that one holds)

**Lead's order of 14:51:** while the runs wait, code on (with tests, same branch or a new one), in this order: SKETCH-OFFSET-CLOCKWISE-ARC, SKETCH-SPLINE-HANDLE-BY-CLICK, SKETCH-EDGE-BEHIND-EDGE, TEXT-LETTER-HOVER-WHOLE, SKETCH-SECOND-LENGTH-AFTER-ENTER, CONSTRAINED-SURFACE-NORMAL-EDGE, ASM-INSERT-TWO-CLICKS-ONE-INSTANCE (-spline-part), then the assembly opening time (SPEED-ASM-OPEN). A ticket that needs a live rule: ask live2 and take the next. Then close the tickets in the list that my own later runs already settled. **For the 05:00 cut he wants shas by 20:00 UTC of what has compiled and passed: arc profile drag, centre-on-circle, edited dimension deleted and the chamfer drag first.**

**Landing branch: agent/skasm-land1, 084547beb5** (checked out in worktree skasm-next): 34 commits on main 6cc4c56467 = all of agent/skasm-cs without its Tangent and connector commits (on main already) and without 1a8fa4244f; the arc profile's two commits squashed into one. It holds everything of agent/skasm-sk, so sk needs no landing of its own and sk3c no waiting for. All four fixes the lead wants first are in it. In it too: 6f18cf98c2 (point joined to a held one), which lands only if hm1223-feel-hook s240 is better.
- **Extend:** 1a8fa4244f on agent/skasm-cs (goes to the last crossing passed, whichever curve) stays out until live2's hm1228-sk-extcross t2 says the same as t1. Pick it onto land1 with /root/tmp/skasm/pickonto.sh.
- **skasm-tile3** (vibe2, tile3.txt, TILE3END, waiter running): its source was synced to land1 while it waited, so it tests land1: solver tests, scene's sketch_mode, part of the UI tests, clippy, 153 takes before (player.base, an older main) and after. Green: run the whole UI lib once more with ~/agents/skasm-next/player.new, then land.sh from a full checkout of land1, sha to the lead, tickets, a line to qa.
- **skasm-two** (spark): synced earlier with the old base (09bb444d41's tree). If tile3 reports first, stop two and run only its TEXTS and MODEL parts. **skasm-arc6** and **skasm-neg** sync when they start, so they take land1; the six neg patches fit it (dry run). skasm-cs5, -br3, -tick, -whole4 as below.
- tile2 ended at its 2 h limit; its one red test was the arc profile's old one.

**The lead's list, one by one:**
1. SKETCH-OFFSET-CLOCKWISE-ARC: coded (70ec25376a), in land1.
2. SKETCH-SPLINE-HANDLE-BY-CLICK: test with the hover in land1 (a_click_beside_a_five_point_splines_handle_takes_the_handle), not run; br3 plays it in the app. Test green and app wrong: trace the app.
3. SKETCH-EDGE-BEHIND-EDGE: a6cc1da0bb on agent/skasm-after2 should cover it; play hm1224-edgecoin t1 in the app (whole4).
4. **TEXT-LETTER-HOVER-WHOLE: the rule is known, no recording needed; next thing to code.** It has nothing to do with the letter B. From below the text's Horizontal tile (20 px, middle (1081.5, 516.5)) lights in 30 x 30 px; every "Delete 2 sketch entities" of hm1217-tcnt-abc-n2, -tcnt-il-n2 and -tdel-ab-n2 lies in that box outside its inner 10 x 10, every single letter outside the box. So: a right-click on the tile's rim lights the whole text (no letter) and counts the text plus the letter's outline or box line in reach. On the inner 10 x 10 the tile's own menu ("Delete sketch entity", Copy sketch). From above (hm1217-tdel-*-n1) always 1, no tile there. Ours: `right_press_on_tile` and `light_behind_glyph` in part-studio-ui/src/part_studio/sketch.rs give the hover to the outline behind the tile; the count is `whole_text` / `preselected` in `open_sketch_context_menu`, which wants the hover to be the letter's SketchRegion. Likely fix: with the hover given back through the tile (`glyph_through`), a text's outline becomes its letter's region / the whole text. Table of all right-clicks: `python3 /root/tmp/skasm/txmenu.py` in the worktree. Not checked yet: which hover ours has there.
5. SKETCH-SECOND-LENGTH-AFTER-ENTER: coded, 38d772331e on agent/skasm-after2 (waits for whole4).
6. CONSTRAINED-SURFACE-NORMAL-EDGE: on main since 12-03 (248c543656, within 1 %); play cs105-normal-edge once, then tick.
7. ASM-INSERT-TWO-CLICKS-ONE-INSTANCE: -place-twice and -config-large match; only -spline-part's loose box is left, the same as ASM-INSERT-DROP-ANCHOR-SPLINE-PART (parked, no rule from our geometry): tick it with that reference.
8. SPEED-ASM-OPEN: not started again. Left is the first opening only (scissor-lift 26 s against live's 8.3 to 10.7; infento 13 against 9 to 11): fillets 60 to 70 %, Move face, the Boolean, `solid_inside_out`'s exact volume (0.95 s of infento, only the sign is asked for: a cheaper test there is the smallest win).
- SKETCH-UNSOLVABLE-LINE-STRETCHED: parked, live2 asks to wait for four short cases.

**12-28 14:25, wins over everything below it.**
- **Lead's orders:** write code while runs wait, sketch first, on agent/skasm-cs, for v0.4.122; a ticket for each difference before coding it; no second copies of queued runs. Send the lead the sha once the five
  fixes below are compiled and green. If `skasm-two` is still queued on spark at 16:00: move those tests to whichever machine is free first and take the old ticket out. ymini off limits until 17:40. End turns with
  "compact me" at 180k.
- **agent/skasm-cs is at 09bb444d41**, clean. Order after 9d65b58591: 5aa27c701f 529ed8da2f d9d5942e88 2bc9e325ed 2c03e11cdc 6f18cf98c2 95a33b9efe 4cbbb49486, then **not compiled yet**: e8b13608ba (fillet corner
  not tied to its own arc), eb68e486e9 (chamfer pulled by its end keeps the far ends), f9787e4c2d (Midpoint takes no plane seen edge on), b586972f9c (a rectangle's first corner leaves no middle point),
  6d5c0ea201 (text box width), 09bb444d41 (take player). 10eb0ca896 is an ancestor and must not land.
- **The five fixes were read again against their takes** (14:10). One thing taken out of the rectangle's (was a31b36348c): it shared an existing midpoint point for every tool, which no recording shows. By reading, each
  test fails without its fix; that is not run. To prove it, revert each source change alone once and run its test.
- **Take player, 09bb444d41:** each step also has `ties` (what each constraint ties: origin, model, end, centre, item), and play.py names the first step where that differs from live's `constraintRefs` (377 live files have
  them), as a hint that isn't counted. Our comparison only had the constraints' names, so a Horizontal with the wrong point passed. Never run: look at the first output for noise before believing it.
- **Runs** (unit, file in /root/tmp/skasm). spark's connection dropped at 14:10 and ended my local side of all of them:
  - skasm-two, spark, two.txt, TWOEND: started again; its sync ran as 09bb444d41 was being written, so check that ui tests compiled the `ties` code. The files aren't emptied at a restart: read only what is new.
  - fs2a, fs2b, sk3c, br2: their tickets on spark survived with their places. Their scripts now write to spark ~/keep/skasm/tick/NAME.out; unit skasm-tick fetches these to /root/tmp/skasm/tick every 2 min and
    prints TICKEND when all four are done (FS2DONE, FS2DONE, SK3DONE, BR2DONE). Units skasm-fs2a, -fs2b, -sk3c, -br2b are over: don't start them again.
  - (14:47) tile2 ended at its 2 h limit with only the solver and scene tests run (red: the arc profile's test, rewritten since in 5ac28dc69c). In its place skasm-tile3, vibe2, tile3.txt, TILE3END: the tip's solver, scene and UI tests, clippy, 153 takes before and after. If it reports before spark's two: stop two, only its TEXTS and MODEL parts are still needed. Branch tip now 1a8fa4244f (Extend to the last crossing; lands only after live2's hm1228-sk-extcross t2).
  - skasm-tile2, vibe2, tile2.txt, TILE2END: 143 takes before and after, up to 95a33b9efe, waits for the build slot since 13:41. Green: land 5aa27c701f 529ed8da2f d9d5942e88 95a33b9efe 2bc9e325ed 2c03e11cdc, and
    6f18cf98c2 if feel-hook s240 is better for it, with /root/tmp/skasm/pickonto.sh, from a full checkout.
  - skasm-whole4, ymini2, whole4.txt, WHOLE4UNITEND: agent/skasm-after2 (fff4cc08be) against st1.
- **SKETCH-ARC-PROFILE-DRAG, skasm-arc5 is done** (arc5.txt; experiment arc5b.diff, `git apply` it; test a_mirrored_profiles_pulls_are_lives): places off from live, of all its pulls: NV 0, 1, 2: 16; NV 4: 11; **NV 5
  and 6: 6**. The solver's other 303 tests pass with each. 5 and 6 give the same numbers. With 20 steps they leave one: Equal without Vertical, the bottom pull ends at y -17.27, live -17.63. The other five are the
  pull in one step (bottom: x -82.7 for -19.17, y 24.6 for -17.63; the rim 0.1 to 1.4 mm off). Not decided: whether the one-step pull counts (live's drags have many moves: check the take's `mt`), and why it goes the other
  way. Bits: 1, the Coincident chain goes through points only; 2, it takes a curve but not past it; 4, Symmetric twins of what is dragged count as dragged. Next: 5's rule in `drag_weights` without the switches,
  hm1224-ses-arcprofile s170 no worse, one commit, tests again. No variant passes the test whole, so it isn't fixed yet.
- **After two is green:** build a new player, play hm1226-chafree, -chadrag, -edgeback, -tilemargin-offn, -tilemargin-on, hm1227-text-end4, hm1226-text-end3, sketch-hover-plane (s49) and tile2's takes. No take worse than
  before without a named reason. Then land from a full checkout.
- **Takes nobody had played: none left with a sketch that the player can play.** 60 more ran at 14:18 (new2out; new2cmp.py compares), no new difference: hm1227-sk-planeedge s18 is SKETCH-POINT-PLUMB-WITH-CORNER
  (parked), -planeedge2 s88 SKETCH-PLANE-EDGE-REACH (coded), hm1219-planesk s296 the player's own limit (planes parallel to the sketch; the app has a test). 17 of them stop early (menus, clicks on parts). live2's two newest,
  hm1226-re-sketch-offset-too-large-inward and hm1226-tilemargin-on, match (15 of 15, 261 of 261 states). Next: hm1226-re-sketch-offset-open-chain, which live2 was still recording. hm1226-valueslow2 s218 is nothing: live's
  two takes disagree. Mate drags are qa's and psui's (ASM-TURN-DRAG-ENDS-ELSEWHERE).
- **Both mate fixes are on main** (0bd808ddff) and in the v0.4.121 candidate. Left: ASM-TANGENT-HALF-ROUND (live2). SKETCH-DROP-LEVEL-STOOD-NEAR: asked live2 14:05.
- Live's text width rule: last letter's right edge + a quarter of the font's space, from 19 recorded texts (/root/tmp/skasm/texts2.py). Italics are 0.03 to 0.06 em wider still, two samples, no rule.
- SKETCH-DROP-BESIDE-CIRCLE-TOP: no rule from live2's t1; t2 queued there. Extend's crossings are being recorded.
- skasm-handoff's worktree and its vibe2 copy were removed (14:13; all of it was on main). For a handoff: `git worktree add --no-checkout`, sparse docs/handoff and tools, remove it after landing.
- Clean up when tile2 and the replay are done: vibe2 ~/agents/skasm-play, local newtk, new2tk, new3tk, newout, new2out, new3out, unp2, dragout, font, ho-*.lst.

**12-28 12:10. What stands above "Coding order" wins over everything below it.**
- **Mates: landed.** Notes still to add once played: MIDPOINT-SNAP-8PX (tie-perpthird matches) and ARC-CENTRE-DRAG (rare-drag t1 still differs at s31, radius 26.86 against 26.03).
- **The Tangent's rule:** a pin not parallel to the face falls the short way; the point kept is on the end its axis points away from (`v0`), opposite the surface's x.
  Known for pins drawn on Top; Front, Right and downwards are asked of live2 (REQUESTS.md, 11:47).
- **SKETCH-CHAMFER-LINE-DRAG: coded** on agent/skasm-cs, 529ed8da2f (points tied by Coincidents share one strip of tiles, `tied_points`) and 5aa27c701f (a point's
  tiles 22 px apart, measured in cg572-stack-z1; ours 20). Live's chamfer: 5 Coincidents at the corner (first entities visualSharp 2, distanceAId.start 2,
  distanceBId.start 1), 2 at each end. That live shares the strip is a conclusion, not a reading: a lone tile would cover the press (674, 437), five clear it by 19 px. live2's c434/chtile.js
  measures it (asked 10:46); also the ends' tiles, where ours has one and live perhaps two. Don't land these two before that answer and tile1.
- **skasm-tile1** (vibe2, since 12:00; tile1.txt, TILE1END; logs TB, TT, TN, TO, TS, TC in agents/skasm-next): the glyph tests (56 ok, 1 failed: a_selected_points_glyph_sits_above_it had the
  20 px pitch; its numbers are changed since, not run again), 111 takes before and after, scene's chamfer tests, clippy.
- **Runs** (unit, output): spark skasm-br2b (br2.txt, BR2END), skasm-fs2a and fs2b (fs2a.txt, fs2b.txt, FS2UNITEND), skasm-sk3c (sk3c.txt, SK3CUNITEND), all still waiting
  for the slot; ymini2 skasm-whole4 (whole4.txt), not started, it builds in agents/skasm-perp/target there (keep it). Waiters stop after 2 h: `bash /root/tmp/skasm/wt.sh UNIT FILE REGEX`.
- **After them:** sk3c, fs2a and fs2b green: land agent/skasm-sk (abe968560e) and agent/skasm-fs (cc44435162) from a full checkout, tick their tickets (not ARC-PROFILE-DRAG, CHAMFER-LINE-DRAG,
  DIM-CURVE-OWN-POINT). whole4 green: agent/skasm-after2. br2b: sort the real differences, look at hm1218-armdrag2-e5 and -f5 s31 (SPLINE-HANDLE-BY-CLICK).
- Deleted: skasm-perp's build output on vibe2. End turns with "compact me" at 180k.
- **SKETCH-ARC-PROFILE-DRAG, 10eb0ca896 is wrong: don't land it as it is** (agent/skasm-sk is without it since abe968560e). It makes the rim pull 0.7 mm off, right without it
  (20 steps), and the bottom pull 8 to 11 mm off instead of 160. In the player at s170 nothing moves at all, with it or without: perhaps the press takes a tile, not traced. Switchable variants (NV bits)
  ran on spark (/root/tmp/skasm/trc/arc.log, sources /root/tmp/skasm/arcv.py): bit 32, a dragged curve's mirrored copy counts as dragged too, puts the rim right with 20 steps;
  bit 1, the axis not held, brings the bottom to within 5.4 mm at the arc's top end, its centre right. No variant passes whole. The second experiment runs in spark's sk3c ticket (ARC3.log), formerly **skasm-arc2** on vibe2
  (arcv2.py; bit 128: the far end of an arc a dragged line touches stays, bit 256: copies only for a rim pull; ARC.log, lines NV, OFF, suite, PROBES). Tell the numbers with 20 steps.
- **feel-hook s240** (SKETCH-DIM-CURVE-OWN-POINT) still differs in the player though the scene test is green: at s237 two entities are picked in both, then ours makes no dimension. Suspect, not checked:
  `sketch_reach_pick` (part-studio-ui sketch.rs) hands a held point over to `free_point_over_fixed`, which can swap the line's end for the arc's own at the same place.
  s325's Offset: one copied line runs the other way round and ours has one Coincident more; not looked into.
- **agent/skasm-after2** (fff4cc08be): agent/skasm-after's six commits not on main yet, on main of 10:29; merges cleanly with mates, sk and fs. Use it instead of skasm-after when whole4 is green.

### Coding order (lead, 12-28 ~08:16)
"Don't stand still while runs wait: there is coding left that needs no run." In order, one branch, tested together; a run that reports comes first; v0.4.120 is
published, so green work may land:
1. SKETCH-CENTRE-ON-CIRCLE-FOLDS: coded, 2b8ee30f6a on agent/skasm-cs, not tested yet (skasm-sk2 on spark tests it).
2. SKETCH-ARC-PROFILE-DRAG: now on agent/skasm-cs (10eb0ca896), not run yet there. Its test asks only the recorded kinds (fillets Equal and / or the axis Vertical);
   with neither, never recorded, 20 steps end 10 mm off: skasm-arc's ARC.log (CASE / PROBE / AT lines) says why, and spark's sk2 ticket traces it too.
3. TANGENT-TILE-ON-LINE, ARC-CENTRE-DRAG, MIDPOINT-SNAP-8PX: on main and in v0.4.120, nothing left to code; one app play each is in spark's asm1 ticket.
4. Coded 08:25: an arc with a Radius dragged by its rim (hm1224-dimown-radius s486, s510, s534, in no ticket of its own, part of TAKES-1225-SKETCH): the centre goes
   as before, each free end straight onto the moved circle (136b2311d8, test `a_dimensioned_arcs_free_ends_go_straight_onto_its_moved_circle`; not run yet).
   dimown-diameter and dimown4 match in the app (12-26; dimown4 but for a tooltip's reading).
5. SKETCH-SPLINE-HANDLE-BY-CLICK: test a618822c48 (agent/skasm-cs's tip), written to show the fault; cause not found by reading. Unit **skasm-spl** runs it on vibe2
   after skasm-tan9b (spl.txt, SPLEND, SPL.log). Drop or fix it before landing: red until the cause is fixed.
6. SKETCH-EDGE-BEHIND-EDGE: likely the cause of SKETCH-MIDDLE-BACK-EDGE (cf532edd5c on agent/skasm-after): play hm1224-edgecoin t1 in the app with it.
7. Next to look at: app-only misses with no ticket checked yet: sketch-hover-plane s49, sketch-hover-face s25, tr185-dim-line s61 (the player matches it),
   hm1226-lprof-lieneg and -lowrev s63 (5 mm, app at load 37 and 50 only). Then LINE-END-ONTO-ELLIPSE-SPOT (no rule), TEXT-FEATURE-REGION-KINDS (kind only).
   Not codable now: HORIZONTAL-MOVES-OTHER, POINT-PLUMB-WITH-CORNER, DROP-BESIDE-CIRCLE-TOP, EDITED-DIMENSION-DELETED, POINT-ONTO-CIRCLE-TOP,
   UNSOLVABLE-LINE-STRETCHED (live2), TEXT-LETTER-HOVER-WHOLE, TEXT-DELETE-COUNT, ASM-INSERT-DROP-ANCHOR-SPLINE-PART (no rule), Infento's rest (after whole4).
   Settled: ASM-BALL-LIMITS-FLIP is psui's and done; ev1213-sketch-line-from-circle-rim-upward is live's jumping; ea167-drag-rim s30 (0.3 mm on an elliptical arc)
   fits no simple rule from its one take.
**Spark's sk2 ticket** holds agent/skasm-cs with agent/skasm-fs as of 136b2311d8 (without the spline test) and plays 26 more drag takes for 2 and 4
(arcprofile, dimown-radius, sc183-fillet-drag-arc, mirror, slot, equal drags), all but arcprofile and dimown-radius matching in st1-run.txt. To send a newer
tree: `sk2up.sh TREE`.

### Now (12-28): the two mate P1s for v0.4.121

- **ASM-FASTENED-SPLINE-SIDE: coded** on agent/skasm-cs (its tip, one commit, not compiled yet). Cause: over a face's first
  move `choose` (crates/assembly/src/assembly/inference.rs) shows the face's own centre; a B-spline side has none, so ours
  took its first edge's middle (112 px off) where live takes the spline's bottom end 37 px off. Now a face whose first point
  is an edge's Midpoint takes a point in reach at once. Test in `a_connector_on_a_spline_side_takes_its_first_edge`. The
  first-edge rule itself is psui's (side.rs, on main, not in v0.4.120). To run: `cargo test -p noshape-assembly`, then the takes
  asm-spline-fastened-{flip-on,block-to}-spline-face-ok, asm-import-step-fastened-top-to-spline-face-ok,
  asm-spline-{revolute-pin-to,slider-block-on}-spline-face-ok, hm1227-asm-mc-spline-*, hm1227-ps-mc-*.
  MATE-FLIP-STARTS-CHECKED and ASM-FASTENED-SPLINE-FACE-BOX should go with it.
- **ASM-TANGENT-OTHER-PLACE: coded** on agent/skasm-cs (782fe8cfca reworked by the commit after it). Live's rule, from hm1228-asm-tangent-{picks,raised,tilted,
  tilted2} to 0.001 mm: a pin not along the face falls the short way (square to it, either way up: its axis goes to W x n), the end of its seam on the +axis side
  keeps its place over the face, it always ends behind the face, and turns half round its axis when the seam looks out of the face; the flip changes the side and
  that half turn. `lay_tangent_pins` (solver.rs), `cylinder_seam` and `tangent_lies_inside` (eval.rs), `Mate::starts_inside`; only a whole outer cylinder with no
  other mate on a fixed part. Along the face already: coded 12-28 (83e17b99fa). Holes, half round parts, other mates: as on main; asked of live2 (REQUESTS.md 12-28 07:52).
  Tests: `a_tangent_lays_a_pin_as_live`, mate_flip.rs. Running: skasm-tan9b on vibe2 (tan9b.txt: ASM, FLIP, CLIPPY; tan9.txt says nothing, its pipe cut the runs off);
  spark's waiting asm1 ticket has the new tree, live2's four takes and one play each of hm1223-feel-hook, hm1224-rare-drag, hm1226-tie-perpthird.
- **SKETCH-ARC-PROFILE-DRAG's trace** also runs on vibe2 (skasm-arc: arc.txt, ARC.log; PROBE lines), so sk2's ARC step isn't needed for it.
- Disk errand done 07:55 (/root/tmp/skasm 4.7 -> 2.2 GB; the merged trees come back with `git merge-tree --write-tree` and `git archive`).
- Next after these: SKETCH-CENTRE-ON-CIRCLE-FOLDS and SKETCH-ARC-PROFILE-DRAG (both coded, waiting for skasm-sk2), the chamfer drag's
  trace first as soon as sk2 ends. sk2's tree has neither of the mate commits.
- Local scripts: /root/tmp/skasm/asmt.py TAKE… (each part's places per step in live), run from a worktree root.

### FIRST: the chamfer drag, from the waiting spark ticket's trace
The hem fix landed (batch 1228-055553), ticked. Lead 06:4x: while the chamfer ticket waits, the five sketch tickets; their state is in TICKETS.md (three are on main and match in the take player, to be played in the app once:
hm1223-feel-hook, hm1224-rare-drag, hm1226-tie-perpthird). The centre on a circle's rim (07b7347c95) is now on agent/skasm-cs too: drop it, the trim (f05c1c2f12) and the hem's commits when agent/skasm-after is rebased.

### Orders in force (the lead)
- **No ymini until 17:40 UTC** (the user's). ymini2: one ticket at a time, each under 40 min, five agents share it. NOSHAPE_RB_ONLY=1.
- spark is back since 04:26; qa's recordings may go first there; my runs only through the slot.
- Right after the hem: SKETCH-CENTRE-ON-CIRCLE-FOLDS and Infento's constraints as one landing. On ymini2 my run (whole4) comes after design, core, look and psui (lead 04:45); meanwhile, one ticket for all: the back edge's middle
  and the pedal's chamfer (both in agent/skasm-after), the mirrored arc (agent/skasm-arcdrag), the constrained surface (agent/skasm-cs). Never wait for a go-ahead; reports only for a landing or a failure. Turns end at 180k.

### Landed
- 74f9093e, the two dialog fixes, as 713a6bcd00 and 333231d662 (after v0.4.120; tickets ticked).
- 0b624969 as 69eb6c3fe8, in v0.4.120. Tick only what qa's takes show: SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDPOINT-SNAP-8PX,
  -POINT-ONTO-CIRCLE-TOP, -ARC-CENTRE-DRAG, -SPLIT-PERPENDICULAR-AGAIN, -TEXT-END-WIDTH, MEASURE-ARCS-MIN-MAX, CONSTRAINED-SURFACE-NORMAL-EDGE; play only what qa doesn't cover.

### agent/skasm-after (worktree skasm-perp): the landing after the hem, all committed
A second length is driven; the trim's Coincident tile; the four hem commits (drop them once landed); the pedal's Chamfer 3 (b2a2dde369); a circle's centre on another circle (07b7347c95);
an edge's middle a tool took read in the model (39b69dcc7f: SKETCH-MIDDLE-BACK-EDGE, no hidden edge; probably SKETCH-EDGE-BEHIND-EDGE too; left, not fitted: hm1226-edgetop s662 against edgeback s790);
the translator: negative angles to a model edge (6b317bbce1), two points' Concentric and nested arcs (544e64f0a1); the nightly check of stored sketches (a0a718dedd).
**Judged by skasm-whole4** (ymini2, starts by itself after whole3; whole4.txt): 3745 sketch takes (whole4-run.txt against st1-run.txt, no take worse), then Infento's 1dc32b, 74d3d6, f0eedd against live
(inf4/asm-infento-subs-*.main.diff.log, read with chgm.py; good: no more than 334, 173, 144 differences and no "taken back"). The pedal's faces come from skasm-gap2.
**agent/skasm-arcdrag**: its arc commit is on agent/skasm-cs as 10eb0ca896.
**agent/skasm-cs** (from main, 9961590c46, not compiled yet; arccs.txt): a constrained surface lies along its points' longest side, 5 tolerances wider all round, as live's areas and boxes show (three corners 1207.41 mm2, ours about 1290). The shown deviation itself waits for live2 (REQUESTS 04:55, cs-bspline-bent-1228): live's smoothing can't be told from what we have. Tip b85133a7ad, clean. Since then also 14f98d48bb (the measure, replaces c7dc2de0df), b85133a7ad (the chamfer drag's scene test, green) and d49837a649 (a dimension edited by double-click isn't left selected, SKETCH-EDITED-DIMENSION-DELETED): NOT in skasm-both's tree, its UI test `a_dimension_edited_by_double_click_outlives_a_line_deleted_next` still has to run.

### Waiting for spark (slot tickets, 20 min each at most)
- **skasm-sk2, its content changed 06:55** (it hadn't started; sk2up.sh TREE does it): agent/skasm-cs's tip 2b8ee30f6a with agent/skasm-fs (merged tree df8d812646). New since 06:37: Offset of a clockwise arc (70ec25376a, take hm1223-feel-hook), the centre on a circle's rim. Added to the list below: the plane's reach (hm1227-sk-planeedge2),
  the trim by a tile (f05c1c2f12 taken over from agent/skasm-after), the takes sketch-split-at-crossing, sk550-trim-b-top, hm1224-ses-editlate/2/5, a SOLVER step; the interface's tests run beside scene's, the solver's and clippy.
  To do after it: the chamfer drag from its trace, then the model crate and the slow sheet metal and FeatureScript tests, then both branches land. Horizontal's shift waits for live2 (REQUESTS 12-28).
- **skasm-sk2** (sk2.txt, gap/sk2-host.sh, sk2.sh; queued on spark 05:58 behind skasm-both, at most 20 minutes; waiter bs2bigqxc, ends SK2UNITEND): the tip of agent/skasm-cs with agent/skasm-fs (merged tree 91c960ffc3). In order: UIBUILD, the player on hm1225-rare-edit--t1 and hm1226-chadrag--t1 with a trace (`SKT down / step / entity / constraint / stepped` lines in sk2/out/part*.log), UIFULL (all UI tests, among them the edited dimension's), SCENEFULL, CLIPPY (scene, UI, kernel, model-core, custom).
  **The chamfer drag, where it stands:** the solver's test and the sketch editor's test (same three points, no H or V, 5 mm) are both green, hm1226-chadrag is green in the app, rare-edit s115 fails in the app and the player with nothing moved. So the difference is in what the take did before (three L's, the second chamfer picked by its two lines, a third left unmade with "4" typed) or in what the window hands the press. Compare the two takes' first `SKT down` (hovered, label, glyph, tool, sel) and `SKT stepped` (held, with): held true = `held_in_place`; no step at all = a label or tile took the press; constraints: `chamfered_lines_end_loose` or `chamfer_corner_of` says no.
  Left to run before cs and fs land: the model crate whole, the slow sheet metal and FeatureScript tests (gap/fs1-host.sh).
- **skasm-both** (both.txt, both-host.sh; on spark since 05:53, waiter b07sofd4l): agent/skasm-cs with agent/skasm-fs (merged tree 200942fe8f). So far (05:58): the scene's 38 named tests green but `a_plane_picked_edge_on_reads_no_measure` (Max dist came back by an early return: fixed in 14f98d48bb, not run), CSKERNEL 27 and MODELONE 2 green. Still running then: TEXTEND done,
  (scene: the chamfer drag of rare-edit s115, text end, level points, a plane measured with an arc), CSKERNEL, MODELONE, UNDO, ARC (the mirrored arc's trace, arcprobe-spark.log), FS1ALL. NOT in it, needed before landing: clippy on the
  touched crates, the model crate's full and slow sheet metal / FeatureScript tests (gap/fs1-host.sh), the UI crate's full tests.
- **skasm-br2's ticket now runs the two mate fixes first** (07:30): agents/skasm-perp/asm1-host.sh on spark (tests, the app, 18 takes in asm1/names, clippy; steps ASMFIRST, ASMALL, FLIP, ASMAPP, ASMUI, ASMCLIPPY; out asm1out), its output in br2.txt. The 80 sketch takes below are then queued again with keep/skasm/br2/br2-real.sh.
- **skasm-br2** (br2.txt; the lead set it aside at 05:3x): 80 sketch takes that no app run covers, each cut just past its first difference, in v0.4.120's app. It says which of the headless differences are real.
- Not started again: lone (stored sketches alone), br (hm1218-bracket, vperp2, dimown-radius in the app).
- **gap2 is done and judges nothing**: the stored inf.noshape's Chamfer 3 has no `asVersion`, and the fix (b2a2dde369) only acts below V2211. 25 faces, 87,303.827 mm3 there, as before. whole4 builds Infento
  anew with the translator and judges it (live 24 faces, 66 edges, 87,057.04; Fillet 3 80 / 182, 86,652.962).

### Sorted, not tickets
- sk39-polygon-count-*: a polygon's count changed on its label moves live's centre by 0.131 mm (44 to 6) and 0.037 (44 to 8), the corner radius kept; ours keeps the centre. Rule not found, not fitted.
- om400-circle-on-line: live makes no circle with its centre on a line's midpoint (one take): its own failure. te150g-p2 s21: a line started 6 px from the Origin, level with it, is VERTICAL with it in live, HORIZONTAL here (one take).
- rim590, sk36, sketch-fully-defined and other old takes probably differ only in when the recorder read the state (a guess): br2 decides.

### Waiting for live2
hm1227-offset-reach-start and -fine (SKETCH-OFFSET-DISTANCE-FROM-CLICK: a second click within about 7 to 9 px of the curve makes no copy; change nothing until read), another tool
chosen while a frame line's dimension is unfinished, SKETCH-UNSOLVABLE-LINE-STRETCHED's second take, the OK click in dr454's seeds, setErrorEntities.

### Settled, don't go through it again
- ASM-MATE-DRAG-433, Cylindrical: psui's (psui-cyl). rev-* and slider-* are fine. ue470-depth-25 s153: psui's.
- asm-insert-spline-part-ok s4: a loose box round spline faces: leave it. MODELS-1222-SHEET-METAL: hem-jog and loft-basic left, both rare.
- FS-DEFAULT-PLANES-ARE-SHEETS, FS-CHANGED-FACE-OLD-QUERY: low value. ERR-SM-BEND-WORDS: parked with the split piece names.
- LOFT-WIRE-3-PROFILES-SHAPE = LOFT-MID-KNOT (core, parked): with live's knot our face is exact; the knot's rule is not known.
- hm1227 arccentre5/7: coded, fe66947560.

- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.

### Next
1. The runs above, their commits, the queue after the cut, the ticks.
2. Then the next open ticket of docs/TICKETS.md marked (skasm), P1 first, daily work first.

### Clean up (mine; look first, exact names)
- ymini2 skasm-keep: pmain and sa9 (until st1 is compared), ui8, arcc, arcc-out, diag1.txt, probe1.txt, diag2.txt, st1; agents/skasm-perp's target once its branch lands.
- ymini skasm-keep: sa8, drw431, fse; {pk,inf,sci,endl,mqw} are SPEED-ASM-OPEN's; agents/skasm-next once its branch lands.

### How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.

## States of 12-25 and 12-26 (moved 12-26 07:40 UTC)

**State 12-26 07:30 (read this first; the 06:16 state below holds where it isn't changed here).** Lead: b17 goes first on spark, right after bool's run, so that b11 lands by 12:30.
- **skasm-exact:** tests green on ymini2 (scene 698, sketch 79 and 11, ops `sketch` 74 with the new one). land.sh started 07:26 (unit skasm-land-x, landx.txt; in its clippy check at 07:30: see whether it says QUEUED). When on main: tell core, remove its worktree and ymini2's copy.
- **b11: its three red tests are green on spark** (corner tile and fillet 36, scene 702; 06:20), and mb17 there is the player of that same tree. ymini2 (tree before the Fillet fix): scene 702, sketch 283, assembly-ui 323, UI 1,454, red only the tile test that fix mends. Left: b17's play of all takes, cmpres.py b11q.res b17q.res, newd.py, land.
- **hover-over-c's trace printed nothing** (v12 ended ONE 101; ymini2 skasm-keep/v12/one.log, not read).
- **b12 isn't ready:** the 20 drags and the MIDPOINT test pass; two older tests are red (v13, ymini skasm-keep/v13): `a_parallel_lines_dragged_end_turns_the_other_line` ("both starts stay", onshape_ux.rs:2200; likely the second-end rule for a Parallel partner) and `drags_with_relations_move_the_latest_drawn_point_first` ("B moves whole", sketch_mode.rs:22178; likely `square_shapes`). Neither cause is checked: read the live takes behind both before changing a rule.
- **SPEED-ASM-OPEN, infento-subs on ymini, release CLI:** open and first assembly_list 12.9 s with an empty store, 12.0 and 12.1 s filled; live 8.9-11.3 s: no 2x gap. Not explained: the filled store saves only 1 s (615 MB written; mq.py kills the CLI right after the reply). The ticket still has the old numbers. scissor-lift waits for core's Move face fix.
- **The failing features are the same as sent to core;** Extrude 22 has 13 parts (3 are composites, core).

**State 12-26 06:16 (read this first; what follows holds where it isn't changed here).**
- **1) skasm-exact (own worktree, one commit on main): core waits for it, land it first.** sketch_draw put a line's end on a circle up to 1 µm along it (since 7bc7b12367, 12-22: live's chords, meant for clicks only); a place given exactly stays exact now (inference.rs, sketch_mode.rs; e2e test `sketch_draw_ends_a_line_on_a_circle_where_it_was_given`). Every parity document rebuilt since 12-22 can have the slip (infento's hub: 10 extra faces). Tests: unit skasm-x1 (ymini2, x1.txt; not run yet), then land.sh in a unit, then tell core.
- **2) b11 = agent/skasm-b11** (worktree skasm-next, squashed on main of 05:45, 33 commits). On spark: scene 702 passed. Corner tile test: the Select cases pass; Fillet was red because all tiles were hidden in Sketch fillet, also with Show constraints on; fixed in d9247d97eb's successor, its run is unit skasm-b17p (b17p.txt: tile and fillet tests, then scene). The same script puts the player of the newest tree in spark's ~/tmp/skasm/mb17, so b17 (unit skasm-b17, waiting in spark's slot) plays the final tree. Then `cmpres.py b11q.res b17q.res`, newd.py, land with 0 worse by about 12:30 for the 17:00 cut. b17-m.sh's last tile check (line 19) looks for code that has changed since: its CORNER AND FACE OUT line says nothing about the tile.
- **skasm-v12 (ymini2, tree of 05:48, before the Fillet fix: its tile test will be red):** scene, sketch, UI, assembly-ui suites, then a trace of sketch-hover-over-c (SKDBG lines: what holds the press at s50-52).
- **3) b12 = agent/skasm-b12** (on b11's tree before the Fillet fix; rebase it): the profile's sums; the 20-drag test; `square_shapes` (what a dragged free line is Perpendicular to is held, the line slides level: live2's final answer, 05:41); a Parallel partner turns about its second end; a line from one edge's middle to the opposite one takes MIDPOINT (hm1223-tilefast s17, 5 takes). Nothing of it compiled yet: unit skasm-v13 (ymini, v13.txt) runs sketch and scene, builds a release CLI and runs mq.py: the opening of infento-subs with an empty and a filled store, the failing features, the part counts of Extrude 22, 26 and Fillet 2.
- **SPEED-ASM-OPEN:** infento-subs rebuilt with b11 on ymini (skasm-keep/inf/save, 396 MB; profile inf/prof.log). All features 13.8 s on the idle Mac, one studio after the other (1dc32b 11.0 s; the 50 s were vibe2 at load 28); live opens in 8.9-11.3 s. The opening itself comes with mq.py; then update the ticket. skasm-asmopen is on main (7b42d99776), its worktree and copies are gone, skasm-middle's too.
- **Core has:** Extrude 42, 79 (they follow Extrude 51), Fillet 12, f0eedd's Fillet 3, 2 and Chamfer 2, 74d3d6's Fillet 10 (INFENTO-MORE-ERRORS). Both wheel holder sketches solve now. Core rechecks Extrude 51, Fillet 2 and Chamfer 3 on a document rebuilt with skasm-exact.
- **The differing takes of b11q were grouped again (grp.py DIR):** nothing new besides the MIDPOINT group; THREE-LINES-PARALLEL read again, still no single rule.
- **Left on hosts:** ymini and ymini2 agents/skasm-next, skasm-keep/{v12,v13,x1,inf}; ymini2 agents/skasm-exact; vibe2 ~/agents/skasm-next, ~/tmp/skasm/spd. live2 still owes: the back-edge take, slowface's second take, the lock on a named position.

**State 12-26 05:45 (read this first; what follows holds where it isn't changed here).**
- **skasm-middle is on main (dbc75537ce)**, its ticket ticked, its worktree gone; its copy on vibe2 (~/agents/skasm-middle, 4.8 GB) is still there: look for users, then remove. live2's back-edge take (relay) still has to be compared with the rule.
- **skasm-asmopen (df0c3522)** is being checked since 05:34 (batch 1226-053419 with psui-uf3). When landed: worktree and copies (vibe2, ymini2 9 GB) go.
- **skasm-inf (ymini) runs since 05:37:** builds ops in release, then rebuilds asm-infento-subs with the b11 tree (45 min at most), then its profile. inf.txt here; logs on ymini in ~/noshape-host/skasm-keep/inf (run.log, sample*.txt, prof.log). Then tell core: do Extrude 42, 79 and Fillet 12 of 1dc32b still fail; also whether these still differ (core measured them without b11): Extrude 22 gives 13 parts (live 10), Extrude 26's 7" Wheel hub 36 faces (live 26), Fillet 2's Peddle crank 47,062 mm3 (live 47,224). Expect Extrude 51 and Fillet 3 to fail: core's fixes aren't on main. That needs a CLI built from the same tree. core-regr-gate is gone from vibe2 (rp2.sh, warm.py and spd.py there need another CLI); pf/infento is deleted, fin/ is kept.
- **The three red b11 tests, causes read from the traces, fixes committed as two fixups on skasm-next, NOT compiled or run:**
  1. corner tile: two lines drawn on from one another share the corner's point, so there is no Coincident to count; the rule now also takes a point that two lines or arcs share (sketch.rs, `shared`). b17-m.sh's sed for that rule (`if tied.len() > 1 && tied.contains`) no longer matches: change it before the next run.
  2. the profile closed on the centre line: my reading is that the snap held from the start (the Origin, `held_target`) replaces the crossing on the line; the hold now gives way there too (`ends_on_own_line`). Not proved until the test runs.
  3. the line across three middles: the test itself was wrong (choosing Line twice switches the tool off, so its first line was missing). Mended; it hasn't run with all three lines, so whether ours draws the line there is open again.
- **b12 = the three commits before the fixups** (branch agent/skasm-b12, 447041b8fe): the profile's sums per kind; the test of 20 drags (live2 hm1225-unturned, hm1226-unturned2, both takes alike); a line turned by Parallel turns about its second end (not run). Without that last one the test had 10 of 20 wrong: a line WITHOUT Horizontal whose far end should slide level when a Perpendicular ties a rectangle, an open L or a dimensioned line to it (ours turns both), and an open L stretched even with Horizontal. Those 8 are open. Autosquash, then land b11 without these three.
- **Next:** one ticket for scene --lib, the corner tile and sketch's constraints_more; then b17 (spark; it waits in the slot with the tree of 05:15, without the fixes: play the final tree again before landing).
- v7 (ymini2, 05:30) green: scene 700, take player 3, chain 11, without the two new scene tests. PICK-WITHOUT-HOVER can be ticked with b11.
- Asked live2 (relay 05:26): what a lock on a renamed, deleted or changed named position does (ASM-AUDIT-P2).

**State 12-26 05:24 (read this first; what follows holds where it isn't changed here).** Lead's order (05:17): 1) skasm-middle, then skasm-asmopen land by themselves; 2) save2 on vibe2 stopped (05:17, no document), core told that core-regr-gate is free; 3) b11's corner tile, then b17; 4) with b11's build: do Extrude 42, 79 and Fillet 12 of 1dc32b still fail? Tell core.
- **skasm-inf (ymini, one ticket, since 05:18, inf.txt; script skasm-keep/inf-m.sh there):** solver tests (v11.log), the two red scene tests with traces (v10.log), the corner tile (v9.log), a release build of ops, asm-infento-subs rebuilt (skasm-keep/inf/run.log, 45 min at most, three `sample`s), its document in inf/save or inf/prof, then its profile with sums per kind of feature (inf/prof.log).
- **skasm-next is squashed onto main (35 commits, no fixups; tag skasm-b11-pre3 is the tree before).** New: the profile's sums, and a test of 16 drags from live2's hm1225-unturned (`a_dragged_line_leaves_the_shapes_tied_to_it_by_direction`, not run yet: a free Parallel line turns about its second end, its first goes to the foot of the perpendicular). b17 has 07eb05ca83, so without these two.
- **v8 (05:16):** both new scene tests are red: `a_profile_closed_on_the_centre_line..` (still VERTICAL with the Origin) and `a_line_from_under_one_middle..` (one of the three lines the test draws first is missing: maybe the same lost click as in the take). v7 waits on ymini2 (old tree); v9 was folded into skasm-inf.
- **PICK-WITHOUT-HOVER:** its tile-margin rest (ea167-q s28, sp154c s40) and gt479-click-r5 match in b11q: tick it when b11 lands.

**State 12-26 05:02 (read this first; the 04:38 state below holds where it isn't changed here).** Lead's order (04:46): 1) skasm-middle lands, live2's back-edge measurement checked against its rule; 2) skasm-asmopen lands, then its copies go; 3) v6's results, the corner tile, then b17; 4) core gets Move face and 1dc32b's slow features (table sent 04:49), I keep the opening itself.
- **skasm-middle** queued as 9d9023a4, being checked since 04:54. live2 writes the back-edge take now (relay, 04:47).
- **skasm-asmopen** failed at 04:54 on psui's `the_feature_list_matrix_matches_live_3` (a tooltip row, vibe2 overloaded; psui has it, 33e7bcdb82) and is queued again unchanged as df0c3522 (04:57; waiting at 05:07, behind skasm-middle and core-regr). If that row fails again: queue it again and send psui the row and how long the test part took.
- **skasm-next, tip 07eb05ca83, clean.** Two commits since 04:43: e246b603f4 (a line ending on the vertical centre line through the Origin is tied to that line, not VERTICAL with the Origin: `along_own_line` counts any line the point lies on, hm1221-userflow2 s60, both takes) and 07eb05ca83 (only a test, sk28-trim-drag-through-undo s24: ours draws no line, cause not found, so this test may fail). Neither has been compiled or run; v7 has them.
- **v6 (ymini2, fad4cd6fee, 05:03):** sketch 283, scene 700 (its four reds gone), take player 3, ops `use` 28: all green. Red: `a_corners_tile_takes_the_click_inside_the_corner` (the point is taken, not the tile); the filter dropped the line with the tiles' places, so skasm-v9 (ymini2, after v7) runs it again with the message -> v9.txt. Fix it from there; b17 copies the tree at 05:15 without that fix.
- **Clippy on 4e0f3cd794:** clip2-skasm-next.txt ended with 0 at 04:45. v4's UI part (old tree) showed the same two reds as v3.
- **Running or waiting:** skasm-v8 (ymini, the two new tests, v8.txt), v7 then v9 (ymini2), b17 (spark, copies the tree from 05:15), save2 (vibe2, infento's assembly).
- **save2 (lead, 05:1x):** save2.sh on vibe2 (pid 932608, asm-infento-subs) runs since 04:28, nothing in its log since 04:29, though it uses CPU. It may run until 05:35. If ~/tmp/skasm/spd/inf2 has no document then, stop it by its pid (check its args first) and do the rebuild on ymini once a slot is free (a public corpus model). It holds core-regr-gate's 10 GB on vibe2, so tell core when that copy is free.
- **Core** has the cause of Extrude 51 and filed INFENTO-PEDAL-FILLET for Fillet 3 of the same studio (1dc32b).
- **Opening, measured on vibe2 at load 40 to 45 with core-regr-gate's CLI (warm.py):** Studio 1dc32b 80.9 s with an empty result store (13.5 s of that is query_parts' own work), 2.3 to 2.9 s with a filled one. The app keeps such a store per build and shows the last display at once, another build's too; so the long wait is the first opening in a new build, or of a document never regenerated here. Not measured: the assembly, a quiet host, the app itself.
- **Read, no change made:** sketch-hover-over-c s50-52: a lit constraint or glyph makes `hover_by_place` return early, so a tile probably takes the press (not proved; the player doesn't draw), the app replay judges. pi193 s55: the centre lies exactly 8 px left of the pointer and ours counts it in its square, live takes the circle; one take, not fitted.
- **ASM-AUDIT-P2:** a subassembly's lock keeps the named position's name (`SubassemblyLock::Named(String)`), and neither rename (UI nor op) updates it. Live's behaviour on rename and delete isn't known; ask live2 before changing it.

**State 12-26 04:38.** Lead's order (04:17 and 04:27): 1) b10/b11's tests on ymini2, one ticket; for each of scene's four red tests say whether the test was old or the branch wrong (done); 2) SKETCH-MIDDLE-BACK-EDGE on its own small branch for the 17:00 cut, whatever b11 does; 3) b17.sh on spark from about 05:15, land with 0 worse; 4) SPEED-ASM-OPEN: infento-subs' number now, ours against live's, scissor-lift after core's fix. At most 40 lines cut at 160 per command.
- **skasm-middle = agent/skasm-middle** (worktree of its own, one commit): of two edges or corners one behind the other the front one is picked (P1). Its test passes on ymini2 and none of the UI suite's two reds is about it. Unit skasm-land-mid runs land.sh -> /root/tmp/skasm/land-mid.txt (precheck running at 04:38). s513 (click 9.5 px beside the middle, ours takes the whole edge) is still open: read ours' atExact in the app replay (live clicks pixel 1073, the middle is at 1082.5, our window takes 8.75 of 9).
- **skasm-asmopen = agent/skasm-asmopen**: SPEED-ASM-OPEN's first part (studios with derived parts side by side, each source once), in the land queue since 04:20 as 361f95c1 (tests and clippy green). Remove the worktree and its copies (vibe2, ymini2 9 GB) once it's on main.
- **skasm-next = agent/skasm-b11, clean**, 7 commits after 6ae025c77d: six `fixup!` (squash with `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash origin/main` before landing, not while an rsync runs) and the Use fix.
  - Full run of 6ae025c77d on ymini2 (v3.txt): scene 4 red, UI 1,452 green and 2 red. Scene's four are fixed: a tile's slow drag lost its next click only up to 7 px instead of 11 (b11 wrong); a click on the pasted text itself (b11 wrong: a press there is DragState::Text); the circle made three circles ago (new test wrong: no halfway move); the distance to a model edge (test old: edge not marked reference_only).
  - UI's two: `a_step_of_a_take..` te151-ext-reopen s35 (Extend's second click by the line's end left nothing selected; fixed, not run yet) and `a_corners_tile_takes_the_click_inside_the_corner` (5 px inside the corner ours takes the point; not explained, the test now prints the tiles' places).
  - **Use fix** (22fc0f43a5): a round edge used from the side was tied by both ends to its one vertex, so the sketch didn't solve (USED-ENDS-FALSE-TIE, `4" wheel holder side` in infento-subs; `.. top` not looked at). Test in ops e2e, `a_rim_used_from_the_side..`, not run yet.
  - **Rerun on ymini (v4, 04:38): two more reds, both changed since, not run yet.** Sketch `a_dragged_level_line_leaves_the_free_line_perpendicular_to_it`: the level line's far end drifted 0.003 mm (live: not at all); `Sketch::drag` now drags once more with the free line's ends held as further handles. Scene's circle test still failed with the halfway move (what wakes the centre there isn't understood), so the recorded take itself (hm1217-dimreach-c1--t1 to s78) is the test now, in take_player_tests.rs. v6 runs sketch, scene, corners_tile, take_player and ops `use` on the new tree.
  - **04:43:** assembly-ui green (323). The traces are in /root/tmp/skasm/dqs (part*.log, one .json per take; cmpone.py lists each take's first difference). **ue470 s102 explained and changed** (own commit, the branch's last): the level was named Perpendicular there, so the rule "level and edge, alignment dropped" missed it. The take test `a_takes_clicks_give_lives_constraints` (take_player_tests.rs) checks it and the circle grid. skasm-v7 (ymini2, after v6: scene, take_player, chain -> v7.txt) and clippy (clip2-skasm-next.txt) run on it.
  - **sketch-hover-over-c s50-52 (open):** part0.log lines 780-804: the press finds the rectangle's side (entities 35, 32, 36), but the hover by place is empty and nothing gets selected; s53, with the hover lit, selects. Look at `reference_at` / `hover_by_place` in the tilted view. It, sketch-hover-defined and ue470-delete-right-redraw are now in appr.lst (246), so the app replay says whether a user gets it. Not read yet in cmpone.py's list: sk28-trim-drag-through-undo s24 (live 4 lines and a point, ours 3 lines), hm1221-userflow2 s60 (a VERTICAL too many), us201-extend-to-used s62 (a line too many).
- **Running:** skasm-v6 (ymini2, since 04:41: extend, corners_tile, a_step_of_a_take, ops `use`) -> v6.txt; skasm-v4 (ymini: sketch and scene whole, then UI, tree 959950d8f3) -> v4.txt; skasm-b17 (spark, starts 05:15 and copies skasm-next as it is then) -> b17.txt; skasm-save2 (vibe2, since 04:28, at most 2.5 h) -> save2.txt, document in vibe2 ~/tmp/skasm/spd/inf2.
- **Then:** `python3 cmpres.py b11q.res b17q.res`, land skasm-next in a unit with 0 worse, tick its tickets.
- **The opening measurement:** infento-subs: the first rebuild had all 14 studios (vibe2 ~/tmp/skasm/spd/fin/infento-subs.noshape) but not the assembly. Regenerating its studios on busy vibe2 (load 28; rp.sh infento -> pf/infento.log): 1dc32b 50.0 s, 74d3d6 7.0, f0eedd 4.5, the derived source 2c9baa 2.9; live opens the whole document in 8.9-11.3 s. In 1dc32b: Extrude 51 8.8 s (fails; live's is OK), Draft 1 5.5, Fillet 5 4.0, Extrude 52 3.8, Boolean 2 3.6, Circular pattern 3 2.3, Boolean 4 2.1. When save2 ends: `spd.py CLI DOC` with the old CLI and one of skasm-asmopen, numbers to the lead, tickets for the slow features (core, bool). A gap will be left: the ticket is mine.
- **MOVE-FACE-OFFSET-HANGS** (P1, core has it; old, 0.4.107 on): scissor-lift can't be rebuilt before that is fixed. Repro vibe2 ~/keep/skasm/roll.py (each run has its own scratch file).
- **Home-view traces without waiting:** vibe2 `bash ~/tmp/skasm/hv.sh TAKE..` plays takes with last night's player binary, a home camera written in, log hv.log (lines SKDBG and snap-trace). It can't play Text fields or a click on a feature row, so not ue470 or hover-over-c.
- **Read and not new:** the geometry differences of b11q (65 takes, gsum.py; gm.py DIR TAKE:STEP shows the shapes that differ, both in /root/tmp/skasm) are those judged below. hm1224-lowlevel s539: Dimension, a line, then a click at (20, 0): live takes the Front plane seen edge on and makes no dimension, ours in the player places the value; look at it in the app.
- **SKETCH-FILLET-GAP-ESCAPE:** in b11q both lines are let go at s405, s407, s455 and s457 as in live (t1 read; t2 first differs at s539 too); tick it once b17q shows the same.

**State 12-26 00:52 (where it differs, the state above holds).** Lead's order: land b9, then b10 and the tilted-view clicks (done), then the differing takes.
- **b9** (e2bd9ade67): tests green at the tip (sketch 79 + 279, scene, render, UI 1,447; b11s.txt), second full play 3,896 of 4,086, 0 worse. Queued from skasm-next at 00:51 on b8.
- **b8** 3ea1f74c is checked alone since 00:38 (vibe2 slot 2, on psui-uf3). assembly-ui's the_triads_x_arrow_drags_as_live is psui's random red: don't chase it.
- **b10** = a155172398 in skasm-edgemid (the two elliptical arc tests are in; they pass, so ea167-drag-top s30's fault is in the press in the view, not the solver).
  Don't edit skasm-edgemid until unit skasm-b13 (vibe2) is done: its later runs copy the tree again.
- **rim592 s68 settled, listed:** live takes Sketch 1's line there, but the sketch's own, nearer one at the same spot in hm1218-ext6, -parx, -parxr, -parx-hid1 (7 takes), as ours. No app replay.
- **tc586 s31, s53 (real):** another sketch's circle isn't found by place before the hover is back, only its lines are. Patch with a test: /root/tmp/skasm/curves/curves.patch
  (unpicked_sketch_curve_snap, `sketch_rounds`), for b11, on b10, in skasm-next once b9 is queued. Not built yet; needs the full play (it touches every tool).
- **Player with more steps** (player_new.rs): built on spark, runs on ymini2 (unit skasm-pm: one, stopa, stop.lst), psui's ticket goes first.

**State 12-25 23:57.** Orders in force: b9's suite in parts where a Mac or spark has room, then queue b9 on b8; when b8 is on main tick its ticket and tell
psui (the lead sees lands); then the tilted-view clicks (done, below). At most 40 lines per command, hand off at 180k.
**On main:** b6 (41dbad6934 to 0f18f2f710) and b7 (2618e957).
**b8 = agent/skasm-b8 (0cf898c17f), QUEUED 23:14**, not landed yet (no worktree: skasm-edgemid now holds b10). Full run: 4,076 takes, 3,871 match, 0 worse than b7.
Once LANDED: tell psui (b8's jump test is the pattern for its press outside sketches), tick SKETCH-FILLET-GAP-ESCAPE with the commit.
**b9 = agent/skasm-b9 (worktree skasm-next, tip e2bd9ade67), FROZEN: no more fixes.** Done so far: renderer tests 37 of 37 (ymini2); UI suite 1,447 passed, 0 failed
(ymini, at fa7b50eb77). a_step_of_a_take fails without the Midpoint rule and without the plane rule; a_press_right_after_a_jump passes without the Midpoint
rule even with a GPU (the hover is back within its click), so the take's step is the proof.
**b9's full play at fa7b50eb77: done, 4,086 of 4,086; 3,894 match (b8: 3,871), 16 better, 0 worse** (b10q.res, b10q.cmp); it merges cleanly with main.
**Running (units):** skasm-b11s (ymini2: sketch, scene, render and UI tests at b9's tip -> b11s.txt); skasm-b11n (ymini: all takes at the tip -> b11q, b11g,
b11y.log, b11q.cmp). skasm-next must stay clean until both have synced. Then rebase on origin/main once b8 is there, land, tick SPLINE-ARM-DRAG-RESHAPE and
the "skasm 12-25" tickets of b8 and b9.
**b10 = agent/skasm-b10 (worktree skasm-edgemid, on b9's tip, cf8dfab5ab), not queued, four fixes:** 843a2a42bf Extend's second click on its own line keeps it
selected (its first version failed its own test: the extended line never lights, so it goes by position now); a45035d783 a quick press on a tile's margin takes
the curve it gives way to; c3de72b4e0 a dimension placed on a tile's margin is a press on the tile; cf8dfab5ab an end tied level or plumb to a pulled point
slides along its own line. Checks: skasm-b12r / b12r2 (9 + 2 takes on vibe2 -> dbe.log, dbe-1.log, dbe/), skasm-b12v (sketch, scene, take test -> b12v.txt),
skasm-b12w (take test with, without the margin rule, without the Extend rule -> b12t.txt: it must fail without each). Then all takes, land after b9.
**Asked of live2 (relay 23:50):** CORNER-INSIDE (Sketch chamfer 8 px inside a corner takes nothing in live, ours the corner; one cell).
**The differing takes left were read again (23:50):** nothing new with a cause; Point tool: 786 of 797 clicks alike, the 11 are known or a recording's blink.
**App replays:** skasm-appr (spark, qa's app main6220c584 = b7, 74 takes, appr.lst -> appr.log).
**Tilted-view clicks: all explained.** over-d and the patterned circle fixed in b9; construction-states = its live_defects; spline-states match drawn;
sketch-hover-face s32/s33: live had Show constraints off there, the scenario turns it on. Open single: gt479-click-r5 s51 (our R5 value over the old corner).
**Lists:** late.py RES DIR LIVEDIR = takes that really differ (allows live's late reads), geo.py / cons.py TAKE A B [DIR], tick.py = open tickets against the full run,
ell.py = every ellipse drag. The player draws no Sketch dialog: hm1224-dimown-diameter s72 clicked on it in live. cp465p pastes = the player's path.
**The 961, by cause:** done. Of 35 that needed drawing 10 match drawn (b9g.res). bo128 x8 = the player's (SKETCH-CAP-FACE-FRAME-ORIGIN); sk547 x4: live itself
goes both ways on the same clicks (wake on a jump), not fitted; js steps (hm1219-sktools*) = the player's.
Singles, listed: ev1213-face-sketch-line-ends s18 (ours VERTICAL, 6 px), ev1212-revolve-remove-groove-n s9, hole17 s7, sk550-trim-b-top s37, sk31-busy s46,
sketch-hover-spline-states s18, ses-slotplate2 s187, pg205-ipoly-q-side2 s30, offset-circle-inward s9, hm1220-roundval-mm s104 and sk546-drag-horizontal-points s45.
Newly seen selection differences to look at after b10q (same on b7): a click on a curve takes nothing in gt479-click-r5 s51, sp154c-tangent-arcs s40,
rim590-cparc s40, ea167-q s28, te151-ext-reopen s35. Selection scripts: selcmp.py, foct.py, qdes.py, offsel.py, seedc.py DIR (/root/tmp/skasm).
Asked live2 (relay): hm1225-levelpull (sk546-drag-horizontal-points), hm1225-edgebox (hm1220-roundval-mm), feel-flange s216's tiles, hm1225-circretake.
**Clean up later:** ymini skasm-keep b9q, b9g, mb9, then b10q, b10g, mb10; ymini2 skasm-keep b9s, mb9s; spark and vibe2 agents/skasm-next after b9.
**Differing takes, read 19:20:** of the 148 with b6, 28 (24 recordings) weren't noted before. No new cause to fix: 4 match with b7, the rest are in known.txt, under
0.1 mm, or single oddities. Unexplained: rim592-mirror-vs-b590 s67 (live TANGENT, ours none), tc586b-rim-offset-from-line s15 (radius 9.618 / 9.982), both clicked
by screen pixel. The three TAKE-SKETCH tickets are closed on main (d0a0888e42).

The differing takes: 148 of 3,049 with b6 (b6q.res). Judged since: hm1218-parx s161 (matched in the app: the player's), skdim18-circle-rims-normal
   s19 (live's record is mid-change), hm1225-spline-chord s278 (7.5 px, on the edge of a reach), hm1225-poly-drag2 s69 (0.05 mm), tc583 s37 and
   sk36-trim-dimensioned-line s16 (one old take each): no targets. Older notes, with b5: 152 of 3,049, 121 recordings. **Correction: "0.0001 mm (rounding)" was wrong.** A geometry that
   differs is reported by its first number; the real difference is elsewhere. `big.py RES DIR` gives the real one, `near.py TAKE STEP DIR`
   the entities that differ (big5.txt: 67 takes). Largest, not worked out: hm1224-rare-poly s210 (a polygon drag, 6.1 mm; look again with
   b7), om190-offset-ellipse s32, ea167-drag-top s30, sp154-equal-arcs s45 (0.9 mm), hm1224-dimown4 s583, lineorder-e/-g s59 (0.05 mm).
   Read, no target: the 3.593 mm three (a circle's exact 0 degree point), ellarc-below and ellclick s274 (the recorder), sn152-on-line
   s25 and tc586b-rim-offset s15 (one pixel, the older recorder), rare-onto s82 and rare-onto2 s65 (0.35 px along a curve).
   PARALLEL on three lines (hm1225-par3-*, ev1214-sketch-three-lines-selected s40): one line keeps its direction, a different one in each
   of three drawings, ours turns all; no rule fits, listed. hm1225-spline-chord s278: ours adds a point and a MIDPOINT, not read yet.
   Other open ones: ev1214-sketch-rect-r-after-corner s30, hm1218-parx s161, sk36-trim-dimensioned-line s16, ev1214-session-turned-part
   s20, skdim18-circle-rims-normal s19, tc583 s37, sketch-offset-too-large-inward s12, bk471 x5 s84 (0.046 mm), cp465 x4 (app).
   Read before, no target: ss-sketch-mid-constraint-dim-edits s134/s175, sketch-undo-redo-keys s26, ev1214-sketch-three-segments-undo-
   twice s27 (Shift+Ctrl+Z: the player only).
   Tools in /root/tmp/skasm: lo.py TAKE FROM TO [DIR], cons.py and near.py TAKE STEP DIR, pol.py TAKE [DIR] (polygon drags), cmpv.sh DIR,
   t7.sh / s7.sh FILTER = scene (vibe2) / solver (ymini) tests of skasm-edgemid.

**Clean up after b8:** ymini skasm-keep b7q, b8q, mb7, mb8, later b9q, b9g, mb9, agents/skasm-next; ymini2 skasm-keep b6q, mb6 and
agents/skasm-next, skasm-edgemid; vibe2 agents/skasm-edgemid (12 GB, the lead asked), ~/tmp/skasm/b6q, dbg; the local worktree skasm-next. Gone: vibe2 agents/skasm-next. Done 18:3x: older results, binaries and 23 branches,
spark's copy. New tools in /root/tmp/skasm: stp.py TAKE A B DIR (both sides per step), cl.py TAKE A B (live's clicks with pixels),
nomove.py (drags that move nothing: selection live / ours), ell2.py, spl2.py (ellipse and spline clicks), chk7.sh.

**Causes read 13:16 to 13:24:** spline arm drags (hm1218-armdrag2-*): fixed in b9. hm1224-ellclick
s274: the recorder writes a clockwise elliptical arc mirrored (as hm1217-ellarc-below), no target. hm1224-rimup s50 to s150: a circle's exact 0
degree point, no target. sp154-equal-arcs s45, sp188-horizontal-ends s35: listed. ev1214-sketch-rect-r-after-corner s30 (ours adds
HORIZONTAL), hm1218-parx s161 (live PARALLEL, ours none), ss-sketch-mid-constraint-dim-edits s139 (value 39 / 36 mm): not worked out yet.
Scripts: dl.py DIR TAKE A B only = the steps that differ, only what changed; ella.py, jump.py, k1.sh FILTER / k2.sh = solver tests.

**What fills the context:** source ranges and long greps (178k in ten minutes at 13:16). grep for the line, read 60 at most, counts only.

**0. DONE: the undo regression.** On main 12:07: 6074498b53 (fix), 407fdeba74 (tests). It is in v0.4.114's candidate; qa replayed five undo-redo takes in the app, 5 of 5,
238 of 238 states (both tile-over-*-line-tool takes, redo at s39 included). The revert isn't needed (branch deleted).

**1. LANDED: the stack of 19 (07:57, d008838589) and the batch of 25 (10:27, 4d28c912f7 to 6af0befe74).** qa and psui are told. To do: docs/TICKETS.md
(landed hashes, ticks: CONSTRAINTS, ELLIPSE, SESSIONS). The batch over all 3,049 takes (all9.res): 2,861 match, 188 differ.

**2. LANDED: b3**, on main (3fc942519e, 858d184d18, 6a3d8a28fb, 3211691306). Worktree skasm-par, its branch and its copies on vibe2 and ymini are gone.
In the app still: sn187, tc586 s31, s53.

**3. b4 = 28eea0ec14** (agent/skasm-b4, worktree skasm-next, on the undo fix and b3), four commits of its own, LANDED (57aa462aea):
- 644e4e1e56 a centre point arc's end takes no curve of another sketch (tc586 s77); e63d6a8f71 Horizontal/Vertical/Coincident between two bare lines' ends takes the
  second line along (sk544, sk546); f586384489 a Spline's (and Bezier's) point takes no tangent, parallel or square (ev1214-sketch-chamfer/-fillet-tool-hover-arc-
  spline-circle s24); 28eea0ec14 a pattern's dragged copy or centre keeps the grab's offset and goes in 0.1 mm steps, the centre within 7 px of the Origin's
  level goes on it with a HORIZONTAL (hm1219-patseed-b, -d, -d1, -d2, -d3; plumb with the Origin is by symmetry, no take shows it).
- Solver and scene tests (vibe2, 12:06): all ok but the spline's new test, whose own mistake (it switched the tool off) is mended; the 28 spline tests ok since (12:08).
- **skasm-s52 (ymini, last of six tickets at 12:0x; s52.log):** the whole UI suite, then the player over all 3,049 takes -> /root/tmp/skasm/b4p. Its tree has b4 without
  the test's correction. Then: `cmpdir.py b3p b4p x.lst` (which outputs changed), cmp1.py on those only. Expected: patseed (14 takes), the two spline
  takes and the two tile-over undo takes match; sk544/sk546 better; nothing worse. Still to run: clippy (land.sh's precheck does it).
- Green: rebase on main (b3's commits and the undo fix drop out), check `git diff --stat origin/main...HEAD`, land.sh in a unit.
- s41 is done (159 takes with Show constraints on): no further take is explained by icons, nothing to add. Two matches were b3's, two are Cmd+Shift+Z on a Mac.

**4. Next, in this order (190 takes differ, minus b3's and b4's):**
- **DRAG-HOLD-CLICK (P1), live2's first take (relay 12:05):** the click after a line's end was dragged ACTS in 16 of 17 cells (ours swallows it after EVERY geometry
  drag: `self.after_box = Some(BoxClick::Any)`, sketch_mode.rs ~8560). The box rule doesn't carry over. Short pulls (15 to 43 px) held about 1.5 s swallowed
  it in older takes; hm1225-draghold t2 and draghold2 test that. live2: leave the code until then.
- **b5 = 1190cd42eb** (agent/skasm-b5, checked out in skasm-next, stacked on b4), five commits, not queued:
  51a169fb07 a conic's Offset as live's 25-pole copy with its DISTANCE (om204 s35; the copy's fit tolerance 8e-8 -> 7.45e-8 m, sampled twice as densely: a spline's
  stays at 39 poles); 53abbf2d7f the player lets a key go (Enter on a focused button) and knows Control+z / Control+arrows; 93cba58cbe a 3 point arc's third point takes
  nothing from a curve beside it (ar466 s49); f80723ef20 a dimension's value typed again is no undo step (ev1212-*-retyped-same s38); 1190cd42eb Transform with
  nothing selected stays on after a press on white space (tf203 s40). Tests so far (vibe2): solver all ok, scene 688 ok with all five commits (12:36), UI tests named
  "dimension" 79 ok. The five takes these fixes are for match in the player (12:38; om204 and
  tf203 up to where the finished sketch is reopened, which it can't play). To do before queuing: the whole UI
  suite and the player over all takes against b4p (one Mac ticket, only after b4's).
- **By cause, read on 12-25 12:15 to 12:35:**
  - Offset: done but for ev1214-probe-sketch-offset-how s59 (live's tool still reads Construction after a click on Offset: unclear, listed). sk28-offset-box-ui was the player's
    (Tab then Enter works in the app, a UI test has it). Not targets: *-inside-jump-js (a js step the player can't play), om190-offset-ellipse (0.004 mm, the copy's
    points written elsewhere on the curve), sketch-offset-too-large-inward and -circle-inward (11-27: the distance follows the pointer; the ev1214 takes keep 5 mm).
  - 3 point arc: the rest aren't targets: -ends-on-circle-rim (the exact 0 deg quadrant moves the point by 42.5 deg, as in ev1213-sketch-line-from-circle-rim-upward),
    -start-1p5-outside (live's centre is 0.05 mm off the MIDPOINT it says), the two collinear ones (0.02 mm in a radius of 367 mm).
  - The missing VERTICAL of ev1214-probe-dim-cutoff-showcons s24: in b7 (edf2665c52). ta1218-vert-f26 and te150g-p2: left, as before.
  - Show constraints on, a click on a curve selects nothing: pg205-ipoly-q-side2 s30, sp154c-tangent-arcs s40: the player's, not ours: a tile's clear margin gives way
    to what the GPU picks (`sketch_gpu_hover`), which the player lacks. ea167-drag-top s30 (the drag moves nothing) is probably the same. In the app list.
  - Tool state: hm1217-keysel (a region picked: the app only), ev1214-probe-construction-after-spline-click (live's js step clears the selection): not targets.
  - Refused by rules of ours that have live takes behind them: sketch-dim-overdefine s13 (a second length on a line whose first was never typed), hm1223-feel-hook s240 (0 mm
    between an arc and what ends on it): listed.
  - sketch-linear-pattern-typed-count (live's quick click missed the circle), fl458-arrow-drag-in/-mid (match in the app, qa 12-08): not targets.
  - **Not read yet:** ss-sketch-mid-constraint-dim-edits s134 (iso view: our double-click misses the value at (1156, 546), live's opens it), ev1214-sketch-rect-r-after-corner s30
    (a centre rectangle's centre level with a corner of ANOTHER sketch: ours adds HORIZONTAL, live none), hm1218-parx s161 (PARALLEL to another sketch's line), hm1224-ellclick
    s274 (the arc mirrored in live), hm1224-dimfil s323, hm1224-rimup s50, sp154-equal-arcs s45, sp188-horizontal-ends s35, and the spline arm drags (hm1218-armdrag2-e3, -e5,
    -f3, -f5: OUR start ends exactly level with the end, live's doesn't; no constraint does it).
  - Only the app shows it: sp202-arc-centre-origin (the player can't pick the Origin; a UI test covers it), planes seen edge on as mirror line (sk28-mirror-circle-chain,
    sketch-mirror-about-point-refused), pasting with the pointer outside the view (cp465*).
  - feel-bracket s233: Ctrl+Z after a drag that moved nothing: live nothing, ours the step before; one setup, 7 others agree: listed, not fitted.
- real.py RES DIR LIVEDIR (in /root/tmp/skasm) lists each open take's first difference that LASTS (order of entities, last digit and half-drawn shapes left out);
  known.txt holds the names already judged (parts of names, separated by spaces). geo.py RESDIR TAKE:STEP shows what differs there and the last clicks.
- `Control+z` (5 takes) and `Control+ArrowUp` (18) play with b5's player: look again at sk550-trim-escape-undo s41, -wide-escape-undo s41, sk553-trim-drag-slow-zoom s46.
- Small tools in /root/tmp/skasm: dbg.sh TAKE.. plays takes on vibe2 (states in dbg/), t1.sh / u1.sh run scene / UI tests there, df.py DIR TAKE:STEP what differs,
  seq.py DIR TAKE A B and st.py DIR TAKE A B step by step, near.py TAKE STEP what lies under a click.
- sk550-trim-b-top s37: live's click at (18, 7) does nothing with Show constraints on (an icon?), ours trims.
- live2 answered SPLINE-CHORD-DIRECTION (10:17): a Spline's point takes no direction at all (no TANGENT, PARALLEL, PERPENDICULAR), only points, level and plumb;
  the Line takes PARALLEL and PERPENDICULAR up to 3 px off. Check ours. Three parallel lines and poly-drag2's second take still come.
- hm1218-snapprio t1/t2: 799 of 807, s1822 fixed; left s1914, s2335, s2543, s2683, s3045, s3783, s3843, s3851 (what each does: /root/tmp/skasm/snapprio-notes.md);
- the 880 takes that start from a document, all played now (ns.res; `df.py ns 3 TAKE` shows the differences): 820 match. Left: sk547-line-tool-hover-line s15,
  dimdraw s542, rimend s520 (sk544/sk546 are in b4, escsel and dragst are DRAG-HOLD-CLICK). The player picks no model edges or faces: feel-on-edges, tilefast, us566, of468, ev1213-face, dov357 count in the app only.
- 78 open takes with b3 (n1.res): 22 match. Not targets: cc184-parallel-line-ellipse s28 (the player glides over the quadrant live jumps past),
  skdim18 s13, sk35-coincident-points-ba s16 and sk28-fillet-four-corners s24 (live missed the quick second click or Enter), mistake-sketch-mirror-no-line*
  (live picks a plane seen edge on; the app shows), centreother s77 (another sketch's centre; the app). Open: tc586 s77 (b4a.py),
  sketch-mirror-box-select s16 (a circle tangent to a line's extension, 1.9 px), te150g-p2 s21, ta1218-vert-f26 (one cell of 40).

**5. qa's three tickets:**
- CONSTRAINTS: sp154r s38 matches in the app now. vperp2 s429 should be fixed by b1089b6834 (in the app list). ptcircref2 s185: open.
- SESSIONS: arcprofile s102 (08099d41e4) and editlate s97 (89a7114a5c) should be fixed (in the app list). editlate2 s164 is no target: live's
  own sketch stops responding there (a new line and a drag do nothing).
- ELLIPSE: rare-snap s127 is fixed by 71411896d2, rare-level s73 by c9ee67d9cf (both differed in the app without them). rare-drag s31: open.

- PARALLEL-N-LINES: answered (hm1225-par3-*), no single rule, listed above.

**6. live2's answers and what I asked (relay, 01:15):**
- LEVEL-ACROSS-LOW, first take (OUTDATED: it was "Show constraints", see Now): after a hover HORIZONTAL in all seven cells, by a jump PERPENDICULAR from 15 mm above the end on. It
  contradicts hm1224-crossway t1 and t2 (after a hover, PERPENDICULAR). The level line is 12 mm to each side against 10: I asked
  for both widths. 90762c0fec stays, it matches crossway; look again with the answer.
- LINE-UP-FROM-RIM, first take: from a rim's rightmost point straight up is TANGENT, never VERTICAL (ours). Code it with t2.
- FILLET-GAP (nothing made, both stay picked) agrees with 19b301f4c2; DIM-EDGE-ON-PLANE with 89a7114a5c. dimreach is settled:
  the curve lights up to 7 px, the value from 7.5 px on. RIM-AT-LINE-END is being recorded.
- Read and left: ta1218-vert-f26, sn152-on-line (0.36 mm in a turned view), te150g-p2, sketch-mirror-box-select.

**7. Still open:**
- perppoint s323, s403, s483: asked live2 (SQUARE-OR-PLUMB, 01:37): the place further right on the screen, or which side the view is
  from. ev1213-sketch-circle-rim-on-line-endpoint s17: asked (RIM-ON-LINE-END). sp154-equal-arcs s45 (live r 14.003, ours 14.616) and
  sp188-horizontal-ends s35: one take each, no solver step I tried gives live's numbers: listed, not fitted.
- SKETCH-SNAP-PRIORITY-CROWDED (P1), eight states, t1 = t2: s2505 and s2523 found (6e795f8ec4, a hidden point left by undo). Play the take
  again with the batch's player (starts.json beside the takes) and see which of s1822, s1914, s2335, s2683, s3045, s3783 are left.
- hm1219-hooksnap s460 (ours PERPENDICULAR, live on the curve 4.8 px off): see whether 46ba638931 (level line's end) changes it.
- one take each, not looked into: ev1213-sketch-circle-rim-on-line-endpoint s17 (live TANGENT, ours COINCIDENT with the end),
  sketch-mirror-box-select s16 (same), ev1213-sketch-line-from-circle-rim-upward s17, te150g-p2 s21, sn152-on-line s25,
  sk28-trim-drag-through-undo s24 (likely the crossway rule), cq173-trim-construction s47.
- Looked into 02:03 to 02:15, not targets: the ellipse rim drags (el466-*, rare-drag s31, pg164-ell-drag-rim): live adds each pointer
  step to the nearest point of the ellipse, so it overshoots by the replay's step size; with fine moves it ends where ours does.
  sktools2-point s153 and a pointer exactly on a circle's 0 deg quadrant (ev1213-sketch-circle-centre-on-other-circle-rim,
  -drag-line-end-onto-circle-rim): live's seam there. hm1217-ellarc-below: the recording's points are wrong (settled 12-17).
  hms1215-none-f s124: another sketch's circle (the app). all5.res was a loaded run: of its 82 takes worse than before, first7
  has all but about ten matching; take the list from all7.res. A geometry difference's first number is not the real one:
  geo.py RES DIR lists what really differs, gd.py DIR TAKE STEP shows before / live / ours.
- Not targets: sketch-offset-circle-inward s10 (two newer takes place the default), hm1224-rare-drag s31, s35, s39 (live's scale 1.5009, 1.5563, 1.5613, through the pointer 1.4541, 1.5547, 1.5558; overshoot depends on
  live's moves), dimown-radius and -diameter (live's dialog lay over those clicks), rim590-touch-*, om400-circle-on-line and
  bk471-* (read a step late), unwake2-chain2 / -chain3 (one setup), sktools-fillet s292 (a line and arc already filleted, picked
  again: live lays a second identical arc on the first, ours refuses), feel-flange s190 and sf468-fillet-then-dims* s44 (Front seen
  edge-on picked by Dimension: the player has no plane picks, the app shows). DIMFIL matches to 0.0001 mm: done.
- The rest by cause: /root/skasm-scratch/takes-by-cause.txt. A difference of the player's counts only once the app shows it.

**8. Waiting for live2** (relay file /root/lead-scratch/relay/live2-c153-0750.md): ELLIPSE-CLICKS, LEVEL-ACROSS-LOW, FILLET-GAP,
DIM-EDGE-ON-PLANE. The third takes are in (21:06): chainarc = t1 (from s174 t1 = t2), rare-drag s126 = t2, ibjoin-3 = t2,
feel-flange = t2, patseed-d and -d3 = t1.

**9. After that:** tell qa and psui through the relay that the player is on main, with the landed shas; psui may ask how to
play edgemid* (the player picks no part edges: the app). Tickets to add or close once replayed: POINT-TOOL-LINGER,
LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433.

**10. Clean up after use (also: ymini ~/noshape-host/skasm-keep; ymini2 wa, wb, all9, mbatch, mb3; spark so, so-*, so5/so6):** agent/skasm-basep and spark playb, base7, app-74, bis; vibe2 ~/tmp/skasm (playe, play3, play4, play5, epp-*, nt, nt-out, va-out, va-g, all1 to all5,
all4-old, app-71 to app-73, g1-*, ab0, ab1, snp, dr); spark app-69, app-70, app-base, ~/tmp/skasm/tk, plb, pl, pa1;
skasm-open's copies on ymini and spark; branches agent/skasm-undo, -l1 to -l3, -rim, -mate, -all; worktree skasm-next once
landed. /root/skasm-scratch/shellcorpus stays: one of the last copies of the Shell corpus.

## Resume here (2026-11-15 18:21 UTC): sketch patterns as live (psui's sketch rows)
- 58a0bd16 (queued): a circular pattern of circles holds their radii in CircularPatternLink, no Equal (live
  sketch-circular-pattern-click-commit: [CP, CP, H]).
- Linear pattern (this entry's commit): PatternLink holds circles' radii (no Equal); live's direction line: a
  construction line seed -> first instance, both ends Coincident, H / V along an axis, Length = spacing; it goes in
  the first instance group so an edit replaces it (T1 a_linear_pattern_draws_its_direction_line_as_live).
  psui's exporter lists CIRCULAR_PATTERN per (seed point, centre) and LINEAR_PATTERN per constraint, live lists
  each pattern twice; and our tool stays "Linear pattern" after commit (live null): told psui.
- Speed: shaped-flange's time is bool's Booleans (recordings handed to bool). Tried square bend-end cuts in
  host/sheetmetal.rs: no gain, dropped.

## Resume here (2026-11-15 16:46 UTC): Offset of model edges landed; frame numbering; waiting on 3 live captures
- 215050df (lead's decision): sketch Offset takes model edges / other sketches' curves (op `sketch_offset`, app
  Offset tool, translator's externalMaster / externalSecond via link_sketch_offset): a hidden reference-only
  projection is the source, the copies keep OffsetPair + Distance to it and follow the model (e2e
  sketch_offset_of_model_edges_follows_the_model). An ellipse edge seen as a circle projects to a circle / arc
  (features_b T1). Suite 16:10 (vibe6): constraints left to the solved geometry 99 -> 83 (external OFFSET 10 -> 0),
  knife 33 -> 46/52; hats / dock userdocs ALL-SAME vs 0.4.52 (candidate CLI built on vibe6, copied to vibe5 with
  scp -3). The suite's 4 Hole documents lost at 16:10 were studios' 8aea0c3c4 (fixed 253c08ee).
- Face picks for Offset not built: REQUESTS 15:30 asks live (a face, chains, preselection, model change).
- c66198ae (queued): frame members numbered in std frame.fs's sweep order from the first selected edge
  (FramePath.stable / sweep_rank; body ids unchanged): psui's end-cap-* / gusset-rectangle-aligned rows.
- psui's tab / bend-relief labels: ours keeps a rebuilt sheet metal face's earlier name (keep_names); live names the
  plate's top "Face of Flange 1", its bottom "Sheet metal model 1", the miter vertex "Vertex of Flange 1" (ours
  Flange 2). REQUESTS 16:27 asks live for every label at each rollback of sm-box.
- Refs for ~30 dropped constraints in 16 documents: REQUESTS 14:58 (live).

## Resume here (2026-11-15 15:24 UTC): dropped constraints wait on live's refs; psui's sheet metal rows
- Exchange: live imports model-plus's STEP / IGES as 58/151/94 since 6f5b151e (dx: "live imports ours" 43/48; the
  rest are dx's / deliberate). Corner-break (qa P0) after bool's plane pcurves: vibe6, 5 interleaved pairs, median
  1850 ms main vs 1997 before (live 1972); told qa to re-time in a quiet window.
- Dropped sketch constraints, full suite 13:00 (vibe6, suite-1300.log): 99 (80/87, 882/947). cc96cc97: a
  constraint's model query without ids takes the ids of live's refs line for that constraint (refs.jsonl
  `constraintId` / `parameter`, LiveRef.constraints): knife 19 -> 13, fan blade unchanged. 3ec41add: a Concentric
  between an arc's centre and a point takes the arc (learning-center-frank). Left: ~30 "query not mapped (no live
  geometry for <id>)" in 16 documents: REQUESTS.md 14:58 asks live for the same refs capture (dx/q1113/run.js);
  rerun those documents when it lands. OFFSET of model edges (10: knife, impeller, point-pattern, surface-pattern)
  needs our sketch Offset to take model edges (not built: decision for the lead). Knife: Ic / Id (Sketch 6's own
  later entities), Sketch 12's 5 Uses (blade B-splines), Sketch 17 Concentric to a spline edge; fan blade: fillet
  zero-length sides.
- psui's ui-parity rows (11-15 run): a3eac522 (queued) Jog shows the angle std sets, read-only (bendAngleReadOnly,
  jog-anchor-nominal / jog-bounding-thickness-outside). Gusset 20 / 10 vs 25: live's remembered values (take
  artefact, told psui). Open: tab-new-edit-reedit "Face of Flange 1" (ours Sheet metal model 1) and bend-relief
  "Vertex of Flange 1" (ours Flange 2): the feature a sheet metal face / vertex is named after; frames (end-cap-*,
  gusset-rectangle-aligned): the +x member of frame-l is Part 1 in live, Part 2 in ours (std frame's path order vs
  our body order).

## Resume here (2026-11-15 12:53 UTC): PS-INEXACT-INTERSECTION-EDGES (dx) done on our side; dropped constraints next
- a5b52aae: export rebuilds plane / plane, plane / spline-extrusion (and its offset) edges exact (`exact_edges`,
  io.cpp). 6f5b151e (queued): adjacent planar faces on one plane up to rounding (vertices within 1 um of the other's
  plane) are put on one exact plane (`snap_coplanar`): model-plus had 3 pairs off by up to 5 nm / 7.5e-5 rad, and
  live's importer merges faces only on bit-equal planes (61 vs 58). Exchange suite unchanged (48 / 39 / 47); all 12
  coplanar pairs exact (/root/skasm-scratch/bin/stepadj.py). Files for live's re-import: vibe7
  ~/agents/skasm-keep/exch-mp/ours-snap.*; dx asked. STL row is dx's (mesher).
- Translator (a5b52aae): default plane / origin ids (JDC / JCC / JEC / IB) before refs lines; SILHOUETTED curves used
  from their face. PIERCE tried and reverted (knife Sketch 13 moved 11.8 mm).

## Resume here (2026-11-15 10:40 UTC): dropped sketch constraints (lead); corner-break re-measure when bool lands
- Speed P0 c2-sm-corner-break (qa): qa's 2444 ms was v0.4.48 (before baf11b6ad). 4e33cb8d (with 1427fe4db): a face's
  point / normal at uv and find_plane use unrestricted adaptors (40 -> 0.7 us a call on the Boolean's planes, whose
  pcurves aren't stored; -0.25 s CPU, results identical). Mac now 899 ms vs live 1972. bool is gating pcurves on
  every made plane (classifier / uv-bounds calls, ~0.3 s CPU more): then re-measure on vibe7 (after dx's gate) and
  tell qa. Profile: NOSHAPE_KERNEL_PROFILE=cpu (vibe hosts block perf), Mac `sample` of one CLI run
  (/root/skasm-scratch/bin/sample_under.py <sample> <root symbol>). A/B by process CPU while hosts are loaded.
- Probes 11 landed b9cff22a: s226 over defined (a constructive placement shrank a line; such placements dropped);
  place_quad takes an Angle to a staying line (one side), relations round the loop, Equal (first takes the second's
  length), a Distance to unplaced geometry; both resized sides away from the anchor: the side before them stays
  whole, the last closes (s210); a loop held by its own H / V shifts for a Distance. Fuzz error 2554 -> 2417 mm,
  no case worse, 769 / 830 (s226 3 um off: live's anchor drifts 2.6 um). T1 a_quad_turned_by_an_angle_keeps_its_anchor.
  Probes 11 still 0 / 30 at 1 um (s218 / s236 families untouched).

## Resume here (2026-11-15 05:37 UTC): live fuzz probes 20 (s228) 11/11; P0 hats fixed
- P0 (lead 05:00): the hats' "Seat lip 45° chamfer" warning came from 74bbe81ba (sampled projections' samples on the
  edge): Riser legs / Seat lip project the Mac mini's rounded corners as 13-point fits; on the edge they made the
  region 0.67 mm2 larger and the seat lip merge split Fan Riser's faces. Reverted (db0fbba8); edge-on lines
  (65d808387) kept: hats identical with or without it. Bisect binaries: vibe5 ~/agents/skasm-keep/cli-*; scripts
  in vibe5 ~/tmp/skasm (userdocs.py copy, frsk.py sketch dump); never keep the private documents' outputs. The dock
  difference isn't ours (lead: from b5e3174a).
- Probes 20 (s228 leave-one-out) 0 -> 11/11, fuzz 769 of 830, no case worse, other probes unchanged:
  `grow_slot` (a free slot whose arcs grow keeps the side with fewer Tangents, first on a tie; arcs grow away),
  `turn_loop_whole` (a loop of lines that only turns: whole, about its first line's start), `place_quad` (a
  four-sided loop that turns and resizes: anchor = first side's start when placed geometry turns it, else the H/V
  corner; two sides placed from it with new / own direction and length, the other two close). T1
  live_fuzz::a_growing_slot_keeps_its_less_tied_side. Mac: write_batch's "generator changed" there is float digits
  (aarch64), not a change.
- Probes 11 (s218 / s236 / s226 leave-one-outs, 0/30), 06:36: live solves the three linked quads of s236 at once:
  quad 1 ends identical in the base and 4 leave-one-outs ((-4.23, 0.39) (7.91, 0.39) (7.91, 14.28) (-4.23, 13.36):
  its free top keeps its direction, its corner on the Distance to quad 2 and its own diagonal); without that Distance
  (k20) it keeps its top-right corner and the diagonal's direction. Not a sequential placement: per-case rules don't
  converge (decision for the lead). /root/skasm-scratch/fz/cmpprobe.sh <set> <case> prints initial / ours / live.
- db0fbba8 (the hats' revert) failed twice on dx's red drawing test; requeue when 233c023c lands (main green).

## Resume here (2026-11-15 04:25 UTC): sketch constraints the model suite leaves to the solved geometry (lead)
- 04:25: 269 -> 107 (full suite, vibe7: 80/87, 878/947; only knife changed, main's). Since 03:10: dx's mesh points
  link hex-bookcase's Uses (PROJECTED 46 -> 29); ellipse centres and conic points mapped; Use of a circular edge's
  centre (`implicit:center:<edge>`, app + regeneration, e2e) and the translator tries circle centres for point Uses;
  a Coincident linked by where live solved it is undone when it over-defines the sketch (hex's clip: polygon corners
  on mesh nodes, a hair off). Left unmapped: fillets' zero-length leftover sides (11), text right / centre lines (4,
  on purpose: our font's advances), a circle ours draws as a spline (1).
- Probes 20 answered (fixture sketch-probe-20.live.json, 0/11 match): live keeps the slot's line with fewer
  tangencies (l1 on a tie) and moves the other; ours keeps the arcs' centres. The pass keeps l1, l3 and a4 then falls
  back to a symmetric solve: next fuzz work.
- Dropped constraints, full suite on vibe6 (/root/skasm-scratch/bin/dropped.py on the suite log): 269 -> 132
  (PROJECTED 146 -> 46, COINCIDENT to model geometry 68 -> 16); documents and features unchanged (80/87, 870/947).
- Fixed: a used line's `.start` / `.end` PROJECTED counted as its line's; orphan Uses (no reference in live either)
  not counted; co-edge queries take their edge; `use_nearest`: a Use with no named geometry (or landing elsewhere)
  tries the 6 model edges / vertices nearest where it's stored, keeping one that lands exactly; `model_at`: a
  Coincident to an id-only model reference takes the vertex where live solved the point, else the one line / circle
  edge through it; Use of the Origin (app: sketch_use "origin", kept on regeneration).
- Left (owners): hex-bookcase 25 Uses + 11 Coincidents on the derived mesh part (dx: Reference::MeshPoint, then
  route bare ids through use_nearest / model_at); knife 6 (blade geometry, core); valve-config 6 (our edge ends 10
  µm short of live's); duct 4 (live's stored projections of other sketches' lines are stale: ours is on the same line,
  other ends); bracket03 4 (Uses of a circular edge's centre: no such Use in ours yet); bottle-split 1 (a second Use of
  an already-used circle makes nothing). 24 constraints now read "(its sketch entity not translated)": fillet arcs /
  sharp corners, spline inner points, text box sides of ours not mapped to live's ids.

## Resume here (2026-11-14 23:44 UTC): sketch Mirror, sketch side (lead: the user's priority)
- Split with psui (4d0a82b2): psui owns the tool's flow (model-edge / plane / other-sketch line as mirror line, box
  select, preselected batch, preview) and had landed live's constraint set for lines / arcs / circles / points
  (f2dce9629). Mine: a mirrored spline as live's: one MIRROR on the curve + begCons / endCons; its inner fit points and
  handles held through the curve (live's coi0 / coi1 tie Onshape's separate end points: ours are the fit points
  themselves, nothing to add). The solver takes Symmetric between two splines (BSpline / FitSpline / Conic, pointwise).
  Impeller's Stefevenrohr Führung: its spline MIRROR (was "1 MIRROR rejected") now translates; still 1.9 µm.
- psui runs live's 10 sketch-mirror-* takes when they land and sends me sketch-side rows that differ. Next: P2 fuzz.
- Lead 23:5x: live's takes (behaviours "Mirror ui-parity takes") show no batch: box mirrors nothing, a preselection
  makes one copy, mod+z undoes the last copy: all the tool's flow (psui). Nothing else sketch-side.
- Fuzz (00:00): 768 of 830 (was 766): s222 / s1057 fixed: after a group solve, a neighbour the solve moved that still
  fits where it was goes back (a second outline tied only by Parallel / Perpendicular stays exactly; T1
  live_fuzz::a_neighbour_that_still_fits_stays_put). Error sum 2561.82 -> 2561.66 mm, no case worse, probes unchanged.
- s228 (7 mm, open): a free slot's new radius (Equal arcs): live keeps l1 (the bottom, Parallel to a tilted rectangle
  that turns to it) and moves the top; ours keeps the arcs' centres. The dimensioned slots s320 / s377 / s408 / s422 /
  s492 (H on l1, centre Distance) keep the top instead (they match): needs a probe, no rule to guess yet.

## Resume here (2026-11-14 20:07 UTC): sketch differences in the model suite (lead: after the jog)
- Jog at its reduced angle: fixed (the unfold goes through two rolled bends that meet; flat 100 mm, no overlap);
  REQUESTS 11-14 19:30 asks live for that jog's flat to confirm. The collision check compares bend zones again.
- Translator: negative stored distances (live's flip done) and live's current configuration variables fixed.
- The sketches that moved (probe /root/skasm-scratch/probes/zz_skdump.rs on a sketch dumped just before the moving
  edit; /root/skasm-scratch/skdump-trace.diff makes the dumps):
  - cf-sheet-metal-hem's derived Sketch 3: fixed (a MIDPOINT between two model vertices, slot order).
  - c2-rings-loft Sketch 1 (2.86 mm): a circle seen edge-on was sampled into a fit spline doubling back on itself;
    now an exact line (project_edge_any). The first try (tessellation ends, single precision) broke c2-fan-blade-
    sweep's Sketch 5: a Use joined to another edge's exact end missed it by 3 nm (two fixed points Coincident); the
    ends now come from the exact geometry. Probe for a translated sketch's conflict: /root/skasm-scratch/probes/
    zz_sksolve.rs on a sketch dumped with SKDUMP_ALL (patch: the dump block after `self.dimensions` in parity.rs).
  - Sampled projections now take their samples on the edge (closest point), not the tessellation's chords:
    c2-impeller-loft's Stefevenrohr Führung moves 1.9 µm instead of 5.5 (the rest is the 13-sample fit of what is a
    B-spline in our model). Its Sketch Bohrung Ansaugflansch: JrB is a straight 80 mm edge at x = −44 in live, a
    different edge in ours (upstream geometry); now dimensionable, its 5 mm distance moves the sketch 44 mm and the
    sketch's edits are taken back (before, that one distance was skipped). Core's geometry first.
  - c2-impeller-loft's Sketch Bohrung Flansch (2.6 mm): not the solver. Its external KmZB / KmZD resolve to other edges
    (ours a 67.6 mm spline at x = 0 and a full R29.5 circle; live a 52.7 mm edge at x = −44 and a 33.2 mm arc): the
    impeller's geometry differs from feature 12 on (core's). Live (behaviours "skasm (11-14) point on a spline past
    its end"): no spline extension and no µm tolerance for a point Coincident with a fixed spline (it fails), so our
    clamp to the spline's range is right.
- Jog at its reduced angle: live's capture (behaviours "skasm (11-14) reduced-angle jog flat") matches ours: flat
  100 × 40 mm, 4000 mm², part 8014.3306 mm³ (features_c::jog_preserve_material_off_and_errors checks them).
- Knife: its first difference (feature 24) is Curve pattern 1's 3 B-spline edges in live vs 3 lines in ours, not a
  sketch; for core.

## Resume here (2026-11-14 12:22 UTC): config-assembly's sheet metal studio 08590a (asm's item; lead: first difference, fix or hand on)
- Run it alone in the model suite: copy `<asm>/studios/08590a….{json,live.jsonl,sketches.json,mass.json}` to
  `~/tmp/skasm/cfgm/cfg-08590a/{features.json,live.jsonl,sketches.json,mass.json}` on vibe7, then
  /root/skasm-scratch/bin/cfg.sh through rb.sh (NOSHAPE_PARITY_TRACE=1, DIFFERING; log ~/tmp/skasm/cfgm.log).
- Fixed (7/42 -> 22/42 features): Hole 1's connector on a CAP_EDGE of the plate's `wallThicken` through Flange 1's
  `copyWalls`; Flange 1 Outer beside an R 20 arc tangent to the bend line (the pull-back strip ran past the 3 mm step
  and cut the plate's corner; the bend got a lofted B-spline end 87 nm off, so Sketch 2's HORIZONTAL conflicted);
  Fillet 2's two R 5 corner breaks across a 10 mm end (made one at a time, the second failed); Hole 2's connector on
  Sheet metal model 2's outer cap (a region was taken, then Sheet metal model 1's extrude named in a disambiguation).
- Then (12:00): Mate connector 1 (live: a Part Studio connector on a cylinder / cone axis takes world X across the
  axis, world Y for an axis along X; assembly implicit connectors keep the surface's frame, oracle R3); a Bend relief
  past an Outer step (sheetmetal_frames::corner_break_and_relief_and_tab had failed since the bend-end rule); Fillet 3's
  corner breaks on a U's collinear wall corners; Hole 3 (a pre-V2 Hole storing isV2 false lost its ISO 5 standard and
  took inch units: 1/4"). Every feature's geometry now matches but Fillet 4 (Arm Cover: two R5 fillets meeting across
  a 10 mm top, live merges their halves, 11 vs our 12 faces; handed to blend 11-14 12:20; blend landed 3a6fc428: 11/24/16 as live). The collision INFO: flat pieces not joined by a bend that overlap or share an edge (flat.rs `pieces_collide`); the studio is 42/42 run alone. Two bend strips aren't compared: in a jog at its reduced angle (bends adjacent, the middle wall gone) our flat lays
  the two strips 0.73 mm over each other (features_c::jog_preserve_material_off_and_errors' second case); live's
  doesn't. Cause: at the reduced angle the jog's definition has two middle faces, parallel but 0.79 mm apart, joined
  by an edge, so `coplanar_rip` doesn't join them and `unfold` places them in two separate chains (from the plate and
  from the end wall). Open: how our Jog builds that definition (a live capture of the reduced-angle jog's flat
  length would pin the answer).
- Knife Sketch 7 (live 3041: JTd the R750 blade arc, JIl a line): the 0.3 mm Distance to the arc took our centre mode;
  now inferred as for local circles (blade 9301.21 -> 9306.43 mm³, live 9306.25). The knife's first difference stays
  at feature 24 (3 lines / 3 "other" edges vs live, from Curve pattern 1's or the Loft's side, not the sketch).
- Left: (1) Flange 1 … Mirror 1 have live's INFO "Collision in sheet metal flat pattern." (zero-gap contact at the
  tear; our flat's union has no overlap by area, so not reported; a contact rule is needed, not an area check);
  (2) the assembly suite lists any non-OK status as a difference without comparing live's (Fillet 2 / 3 "use Corner
  break" are live's own) — asm's.

## Resume here (2026-11-14 06:24 UTC): sketch speed (lead: solve, regeneration and drag, then fix the slowest)
- Probe (not in the repo): /root/skasm-scratch/probes/zz_sketch_speed.rs (copy into crates/ops/tests + a `mod` line in
  all.rs; run with /root/skasm-scratch/bin/probe.sh through rb.sh: SKETCH_DOCS = a dir / list of .noshape files, each
  opened from a mode-600 copy in PROBE_TMP and removed). Documents: the model suite saved by NOSHAPE_PARITY_SAVE on
  vibe7 (~/tmp/skasm/pm) plus hat8 / hat15 / dock copies (~/tmp/skasm, mode 700; delete when done).
- Found: all 450 sketches solve in under 9 ms cold; every drag step (restore + drag + regions, as the editor) under 16
  ms on the 10 largest (avg 0.4-4.5 ms; flange-josh 15 ms at its limit). The cost users feel is regeneration: a sketch
  whose expression-driven dimensions changed runs the constructive placement, 5-49 ms a sketch (dock 332 ms over 102
  sketches) for a 0.2-0.5 ms plain solve. Of it, ~90 % was failed trial solves still walking the homotopy and
  conflict search, then O(n^2) constraint removal and SipHash id maps.
- Fixed (43a7f9e2a, 548c17ffb): `Sketch::solve_trial` (one solve, no walk / exclusion: the walk rescued 1 trial of
  40,000 and changed no placement), `retain_constraints`, `ids::IdHasher` for the entity / constraint maps. Same
  placements (43 dumped real sketches fingerprinted), live fuzz 766 / 830 as before, sketch tests 9.5 -> 3.4 s.
- vibe7, same build, main vs mine: all sketches' regeneration 1107 -> 604 ms; dock 332 -> 115, hat8 197 -> 79, hat15
  174 -> 81, hex-bookcase 47 -> 21, louver 51 -> 38. Drags unchanged (they never ran the constructive pass).
- Drag (f214d8c6, landed): components already within tolerance set up no factorisation, `still_reps` uses sets: a
  2,950-entity synthetic sketch's step 12.5 -> 9.7 ms (interleaved min of 8; vibe7 has no HW counters for perf stat).
- Imprint (5c20d5ba5): a sketch on a face tested every imprinted region against its own with `Region::contains`
  (re-tessellating each call) behind exact spline boxes (tessellations too): now `Region::tester` (polygons once,
  same tolerance) behind `Region::hull_bbox`. imprint cf-fix-pcb Sketch 4 10.3 -> 3.1 ms, impeller flange 17.8 -> 9.5,
  "0.2" 10.0 -> 5.7. All sketches' regeneration 604 -> 553 ms (loaded vibe7).
- Left (first-time costs, all memoized after): a NURBS curve's box is a tessellation (2-5 ms for a sketch's splines;
  a coarser one could shrink a box and miss a crossing, so not changed) and crossings with a face's B-spline edges.
  Per-stage timers: /root/skasm-scratch/probe-instr.diff (model-core sketch.rs laps, NOSHAPE_SKPROF=1; reapply by hand).

## Resume here (2026-11-14 01:02 UTC): the 7 model-suite documents not matching (Mac 80/87, 870/947)
- c2-hunting-knife, c2-impeller-loft: core's (the user's split). c2-fan-blade-sweep Boolean 2: bool (sent by core).
  cf-setback-fillet: blend (SETBACK-FILL-PATCH). cf-surface-pattern Surface Pattern 3 (85-sphere cut): bool.
- c2-gamma-imported / c2-wire-clip-imported (one model twice): Boolean 2's 24 import-tag queries had no live geometry.
  f8918ece (landing): an id-less query takes only the refs.jsonl rows of its own query index (`LiveRef::query`), and an
  import query resolved once (Transform 1 has live's boxes) names the same bodies later (`import_bodies`). Boolean 2
  builds; its union is 914/2428/1344 vs live 884/2405/1344, +121 mm², -2.4 mm³ with all 88 inputs matching: sent to bool
  (01:00).
- Asked live (REQUESTS 01:02, P3): the knife's Sketch 7 externals JTd / JIl at rollback 21.
- Suite pairs now need a fresh base: main moves (base worktree /root/projects/noshape-wt/skasm-base at origin/main;
  rebase my branch first, else the patch reverts others' changes).

## Resume here (2026-11-13 21:04 UTC, restarted on a new account)
- State of my area (qa's 16:41 suite, 0ff2c5e9): every sheet metal document matches to the end (louver 36/36,
  corner-break 11/11, model-plus 14/14, ...). Agreed with core (20:58): I take c2-hunting-knife's Sketch 7 / 8 /
  Sketch 12 (Loft 1's profile) and sheet metal speed (corner-break, model-plus); core keeps the knife's Loft 3
  (the 2.8 mm³ that makes feature 24 the first difference).
- Knife Sketch 8's 12.5 mm Distance between two mirrored R60.65 arcs (centres 108.8 apart): the circles overlap, so
  live measures the overlap on the centre line (helpParameters -pi / pi); ours was d - r1 - r2 = -12.5: "Sketch could
  not be solved". The Minimum circle-circle distance now takes the side it is drawn on (`Hints::sign`, overlap
  r1 + r2 - d); T1 constraints_more::a_minimum_distance_between_overlapping_circles_is_their_overlap.
- Knife translation (287fac05c), all past core's Loft 3 so the score stays 24/52 until the blade matches:
  - Sketch 12 (Loft 1's profile, a Use of the guard's edges): its arcs were moved to live's solved geometry
    (`solved_entity`) but its stored B-splines weren't, so they no longer met (0.34 mm). A `splineSegment` now takes
    live's re-projected poles (live's knot list comes cut to the pole count: the stored knots kept when they begin the
    same); Use ends live projects onto one vertex but stores up to 0.15 µm apart are joined (`join_use_ends`, 1 µm).
    Loft 1 builds, and with it Extrude 8 / 9 and Revolve 1 (they had "No merge scope selected.").
  - Fillet 5's CAP_EDGE of Extrude 5 on an arc: our edge "midpoint" is its centre of mass (off any arc) and Fillet 4
    had trimmed it: a cap edge on an arc is now found by its circle (centre, radius, its ends within the arc) at the
    cap's level. Fillet 5 builds: volume 1486.045 vs live 1486.040, its faces B-splines where live has 5 tori (blend).
  - Left in the knife after Loft 3: Fillet 7 "Select vertices on fillet chain." (a variable fillet's vertexSettings:
    blend), Extrude 10 "Failed to extrude selections" (Up to surface, both ways, to the blade's B-spline face RxBG:
    core), Sketch 7's Distances to JTd / JIl (no live geometry; geometry left as live's).
- Knife Fillet 5 / 7 (461b224c2): blend made Fillet 5's tori. Fillet 7's vertexSettings: our packed-query codec gave
  a boolean a value-table slot (live doesn't: every `R` after an `isStart` F was one off, packed.rs
  `a_boolean_takes_no_value_slot`), and an INTERSECT of three faces is now their common vertex (`common_vertex`).
  Its four vertices land as mirror pairs; the result is still asymmetric (centroid y 0.013): blend's variable fillet.
- Knife Loft 1's profile (cd4045f46): live's Sketch 12 joints are 5.7e-6 rad (arc-spline) and 2.35e-4 (spline-line), ours
  were up to 4.4e-4 (the 1 µm join pulled the spline end across its 0.38 mm first span). `smooth_use_splines` puts a Used
  B-spline's end on the Used line / arc end it meets within 2e-3 rad and turns its next pole along it (a Tangent
  constraint moved the ends off Loft 1's guides instead). Our loft then needs core's smooth-closed-profile loft
  (core-loftsmooth 4f6a20fc5, gating); core checks Loft 1 / Extrude 10 against live once both are on main.
- Bend relief on a bend that runs out to the sheet's edge (cd11fa080, ui-parity bend-relief-new-edit-reedit): live's
  evCornerType is NOT_A_CORNER there ("Selection is not a bend relief."); one bend alone is BEND_END only when a free
  edge at the point carries on along the bend's line (a partial flange's end). T2 sheetmetal_std
  bend_relief_takes_only_a_bend_end_with_a_relief; all 45 sheetmetal_std T2 pass.
- bool takes build_part's glued fuse (a touch-only path; 22:5x): don't sew / change that fuse in build_part.
- Suite pairs on the Mac for every land today: 80/87, 870/947, every document identical to the base.
- Sheet metal speed. Profiling: macOS `sample` on the Mac (/root/skasm-scratch/bin/sample.sh, run there from
  ~/agents/skasm; sample_incl.py / sample_children.py / sample_parents.py read its call graph), plus NOSHAPE_SMPROF
  (core's /root/core-scratch/rmx/smprof.patch), NOSHAPE_KERNEL_PROFILE, NOSHAPE_FS_PROFILE.
  - 68a078e78: the flat's union check (flat.rs `union_planar`) measured every piece and face with the adaptive Gauss
    integral: now `planar_area`, exact from lines and arcs (Gauss only for other curves). corner-break 956 -> 834 ms on
    the Mac (live 1972; vibe5 had it at x1.0).
  - What's left in corner-break (Mac samples of regeneration): update_sheet_metal_geometry 83 %, of it build_part
    ~58 % (the glued `fuse_all` of walls and bends through OCCT ~half, relief cuts ~third), flat_of ~1/3 (unfold,
    flat_from_pieces). model-plus (437 ms, live 917): Extrude 4 = std's performSheetMetalBoolean ~50 % (bool's Rust
    Boolean) + the rebuild ~50 % (build_part's glued fuse). The glued fuse is the next lever: sent to bool (22:33) with the samples.
- Hosts (lead 11-14, latest): model / assembly suites on vibe7 or vibe5 (vibe6 overloaded); the Mac only for short builds and crate tests,
  one slot shared by everyone. Suite script: /root/skasm-scratch/bin/suite.sh (copy into the worktree as suite-tmp.sh, never commit it), e.g.
  `NOSHAPE_RB_HOST=vibe7 tools/tiers/rb.sh env DOC=c2-hunting-knife bash suite-tmp.sh`.

## From psui (2026-11-10 20:36 UTC, lead: the sheet metal flat as a sketchable body, SUITE-LOUVER-SKETCH-9)
- Took it, in skasm's area. Live 2468 (behaviours "psui (2468)", psui/q2468): the flat is the folded part placed by
  its fixed face (the face of the first sketch segment on the sketch line): each point p goes to (p·x, p·y, (p−o)·n)
  with that face's evPlane (o, x, n), so the flat lies under z = 0 (z −t…0), sketch side +Z, in-plane coordinates
  kept. Never drawn in the main view nor in whole-part queries (only qCorrespondingInFlat); in the flat view its faces
  pick as "Flat pattern of Part 1" (cross-highlighting the folded face), their menu has New sketch…, and a sketch on
  one lives (and shows) only in the flat view. Built:
  - Placement: std's flat carries `FlatPlace` (shape space → the flat's place; the fixed face is the model's first
    WALL, `model_id`'s ".0"): the definition normal goes to +Z, so an Extrude model with Opposite direction lies at
    z −t…0 (live's five probes, T2 `sheetmetal_std::the_flat_lies_where_its_first_wall_puts_it`) and a Thicken without
    it at 0…+t (c2-sm-louver's S2E6G at +2.032). The native route keeps its old placement (no live case yet).
  - A flat face is `sheetmetal::flat_face_name(part, i)` (the part's feature with the flat bit, `Copy { instance: the
    part's index, of: New(i) }`); a sketch on one resolves to the flat (`flat_face_frame`: origin the face's own
    centre, as live's evPlane there), shows only in the flat view (`SketchDisplay::on_flat`). sheetmetal_table lists
    `flat_faces`; e2e `a_sketch_on_the_sheet_metal_flat`; the translator's `face_on_plane` falls back to them.
  - c2-sm-louver 31 -> 32/36 (Sketch 9 matches; next is Extrude 3, bool's OCCT case). Model suite against main
    f8378048c: 820 -> 821/947, the louver only, nothing worse.
  - Flat view: a click selects the flat's face (the main view lights the part's base wall face on that side), New
    sketch… on the right-clicked one, the flat's sketches drawn there. A sketch on the flat is edited inside the flat
    view (as live): it shows the Part Studio's scene less the parts, planes and origin, plus the flat (the picks stay
    the main scene's), its viewport events go to sketch mode with `active_vp` set (`PartStudioView::vp()` is what
    sketch mode reads), its dimension labels drawn there; GPUI test `a_sketch_on_the_flat_is_drawn_in_the_flat_view`.
    A selected flat face lights the part's face it shows (`flat_face_counterpart`: back through its wall's map,
    `FlatPlace::walls`; a bend strip falls back to the base wall's face). The sketch's GPUI boxes (dimension box,
    glyphs, counts) go over the flat view too (`render_sketch_labels` with `active_vp`).

## From psui (2026-11-10 18:35 UTC, lead: c2-hex-bookcase-derived's text, skasm paused)
- Took SUITE-HEX-BOOKCASE-TEXT. On main its text was already live's (core's `rejoin_pieces`, 11-09 18:40) and the µm
  slivers gone: "text indent" matches, "cut in half" takes our Boolean (12 ms, live 22), the document 158 ms (live 290).
  What was left (15/17) was the translation, now 17/17, matching to the end:
  - feature 10 "cross-section": its point is an in-feature cPoint "Edge point" (live 2422: `subFeatures`, parameter
    0.5 on "0.2"'s cap edge). ops takes a selection item `{"point": {cPoint parameters}}` (as `{"mate_connector": …}`):
    a cPoint sub-feature named by its vertex (`Feature::point_vertex`); the regeneration drops its point body after
    the feature (as live: nothing in the lists); the translator passes live's cPoint sub-features there. e2e
    `a_plane_through_an_in_feature_edge_point`.
  - feature 16 "mirror": "mirror plane"'s CAP_VERTEX of "cut in half" picked a vertex of the part over the same corner
    at y 175 (the cross-section's), not the cut's cap at y 90: a cap vertex is now one on a face the extrude made.
  Live's "Mesh point" sub-features in sketches end / clip / top-circle / bottom-circle / mirror-guide stay untranslated
  (those sketches match without them).

## From core (2026-11-09 14:23 UTC, lead: core takes skasm's suite failures while skasm is paused)
- core works on TICKETS SUITE-HEX-BOOKCASE-TEXT (c2-hex-bookcase-derived's "text indent", 13 features lost) first,
  then SUITE-LOUVER-SKETCH-9 (c2-sm-louver's Sketch 9, 5 lost), then any other skasm ticket the suite shows. What
  changes is written here.
- 14:33: hex bookcase "text indent" (AllertaStencil "0.2", 10 regions, REMOVE): ours 43/111/70 for live 31/87/58.
  Every one of live's small glyph walls is one of ours plus a tiny piece where the wall meets the part's face
  (0.737 = 0.732 + 0.0054, 0.795 = 0.779 + 0.0155 mm², at y 66 / 70 / 81 / 85 / 104-114): 12 tiny faces. The same with
  OCCT's Boolean and ours, with or without unify: the glyph prisms (the cut's tools, dump vibe5 ~/core-cases/dumphb/
  boolean-0) already have the thin faces (0.016 / 0.021 mm² over the prisms' length: ~µm wide). The font's outline
  has no such piece (layout_text: one 2e-3 box-unit segment, live has it too, behaviours "skasm (2229)": one curve
  per TrueType segment, no merging). So the µm pieces come from the sketch regions / profile faces (stencil pieces
  touching?). Next: list the text sketch's region loops and the profile edges per glyph (probe:
  /root/core-scratch/imp/features-with-hb-probe.rs `probe_boolean_faces`).
- From bool (11-09 20:40 UTC): the same 0.0054 mm2 piece (object face 20, an extrusion 8 um wide at x 7.37-7.57,
  y 66.04-66.05, poking 52 um above the top face) makes noshape's Boolean decline "cut in half" ("a piece's point on
  another solid's face": its point is 21 um under the tool's coincident top face), so OCCT runs it in 91 ms (live's
  feature 22 ms). Without the µm pieces that cut likely takes our path (~5-10 ms), and the document (ours 332 ms,
  live 290 on vibe4) would come under live: a speed flip too.
- 18:40: found and fixed (regions.rs `rejoin_pieces`, nurbs.rs `Nurbs::joined`): the sketch's own regions are right
  (16 / 17 / 8 / 33 segments per glyph contour), but the sketch lies on a part face whose edges cross each contour 4
  times (imprinting). `union_touching` joined the pieces back into one region per glyph, yet kept each glyph curve
  split where the face edge crossed it: 4 extra walls per contour, 12 in all (live's gap). A united region's
  consecutive pieces of one entity are now one segment again (lines, arcs, ellipse arcs; splines concatenated and the
  split knot removed exactly). The ellipse slot of `touching_regions_unite_without_their_shared_line` is now one
  segment (live: one wall face). Suite on main 805 -> 816/947: hex bookcase 4 -> 15/17, nothing else; assemblies
  the same (24/24).
  Hex's next difference, feature 10 "cross-section": its point is `qCreatedBy` of a feature that is in neither the
  studio nor its derived source, yet live builds it (asked live, REQUESTS 18:04).
- c2-sm-louver Sketch 9: live's plane S2E6G (z 2.032 mm = the sheet's thickness, 17210 mm², body R3ED, which isn't
  one of the five parts, at x -708 mm, away from every part) looks like **Sheet metal model 2's flat pattern's top
  face**: the sketch was made on the flat. Nothing later uses Sketch 9. Matching it needs the flat as a body a sketch
  can reference (live's placement) and New sketch on the flat using the flat's face (ours picks the folded face): a
  design question, put to the lead.

## From psui (2026-11-09 10:12 UTC, lead: sketch-* is psui's while skasm is paused)
- Part Studio and sketch ui-parity (574 recorded, all prefixes but drw / asm / doc / docs / ver / vs / fs / prefs):
  564 match (the 09:26 UTC build, vibe3 + vibe5). Every sketch-* matches now; the one that didn't,
  sketch-row-copy-paste-onto-front, was live's reader (a just-pasted sketch's entities have no owner yet: run.py
  reads them as unnamed). psui fixed for the Part Studio: Undo off while the Dynamic suppression panel is open
  (feature-menu-edit-expression), a missing pick's selection reads as the feature that made it
  (fillet-chip-*), Face mirror passes the focus to "Faces to mirror" (mirror-face-type).
- Left, live-side (asked or noted): analysis-thickness* (live's free plan has no Thickness analysis),
  config-variable-edit-definition (live2's lane names the Part Studio "start config-blocks"), external-thread-tool
  and sm-form-tool (sizes / forms live's account remembers), feature-menu-suppress-unsuppress (live shows the
  sketch only after the server's regeneration), dialog-number-rclick-menu (live's Esc past the browser's menu).

## From dx (11-08 09:29 UTC): c2-sm-louver now 31/36 (UI-fetch surface types unknown); Sketch 9's plane is no part face
Live's UI-method lines (`settle_ms`) no longer give face / edge types (your Feature 6 finding): 31/36. The first
difference is now Sketch 9: its plane S2E6G (live 2290: plane z = 2.032 mm, normal +z, 17210 mm², owner R3ED) is on no
face of any part in live either (Part 2's box starts at z = 2.485 mm): a sheet metal definition face. Ours has no face
there and sketch_create takes no free plane, so the translator can't place it yet (yours or mine to decide: a sketch
on an SM definition face).

## From dx (11-08 07:09 UTC): c2-sm-corner-break's Corner break 1 now translates, ours fails (fixed 11-08 07:45: 11/11)
Live's refs.jsonl (REQUESTS 2290) places all 40 of its vertices: corners of the sheet metal part RnCD itself (e.g.
SCCAD (0.663, 0.3615, 0.02), SCC4H (-0.66298, 0.37229, 0.05707)); the translator maps them to our part's vertices.
Ours then fails: ERROR "Failed to break selected corners." (live OK: 222/548/328, ours stays 182/428/248). Fillet
corner break, radius 5 mm. Run: `NOSHAPE_PARITY_MODELS=/home/ngyekta/parity/models NOSHAPE_PARITY_ONLY=c2-sm-corner-break
cargo test -p noshape-ops --release --test all parity::parity_models -- --ignored --nocapture` (vibe4). c2-sm-louver's
Sketch 9 builds now too (its plane S2E6G from refs.jsonl); it still stops at feature 6 (above).

## From dx (11-08 06:26 UTC): c2-sm-louver feature 6 "Louver" is sheet metal, not translation (answered 11-08 07:45: the UI fetch's PLANE label, live 2143; see Resume here)
The translation is live's: an extrude-process sheet metal model of Sketch 3's chain (Uzf…, eUw…, XXK…, FI7…: 25.2,
8.5, 23.8, 23.8 mm; live's 85969 mm³ = 1.628 × 687.6 × ~76.8 mm developed, the whole chain). The chain is nearly
straight: XXK… runs at 44.27° between neighbours at 45° (two 0.73° kinks; Uzf-eUw collinear; plus a zero-length line).
Live bends at the two kinks but its bend faces are **planes**: thin strips REBu / REBq / REBi / REBm (normals between
the walls', 31.8-111.9 mm²; and the 0.11-0.20 mm² end faces), Part 2 22 planes / 44 lines; ours makes them cylinders
(4 cylinder faces, 8 circle edges). Live's line 6 in ~/parity/models/c2-sm-louver/live.jsonl has every face's normal
and area.

## From blend (11-07 22:30 UTC, lead's decision): SETBACK-FILL-PATCH is blend's now
Blends are blend's (fillets, chamfers, face blends): cf-setback-fillet's Setback Fillet 1 (RABC, the third corner patch,
35.641 mm² against live 34.464) moves to blend with TICKETS SETBACK-FILL-PATCH, starting from your notes and
/root/skasm-scratch/corner. Please leave `fair_g1_fill` / op_fill's G1 path and the blend corners to blend from now;
tell blend (handoff/blend.md) if something of yours needs them.

## From dx (11-07 16:07 UTC): your c2 first differences (2132 refetch by REST, sketch bodies in; run at 46e48dc6)
Report: vibe5 ~/parity/report.json (copy /root/dx-scratch/report-c2.json); dx's handoff "2132 rerun" has every owner's.
- c2-duct-multipart: feature 10 "Extrude 3" ERROR "Boolean operation would result in non-manifold body", live OK
  (live's Part 2 14/30/18, 92868196 mm³; ours 10/24/16, 128993195 mm³); Plane 4 / Split 1 then fail on it.
- c2-sm-louver: feature 6 "Louver" (sheetMetalStart): Part 2 has 4 cylinder faces / 8 circle edges where live has planes
  and lines (22 plane, 44 line). Feature 11 "Sheet metal model 1": Part 3 10/24/16, 26654 mm³ for live's 22/60/40,
  138034 mm³; then Flange 3, Flange 4 (ERROR "Cannot create flange on an edge that is a joint…"), Flange 9.

## Parity translator changes by asm (assembly corpus; lead 11-07: one line each, so nobody fixes them twice)
- 2026-11-07 09:35 UTC: `rebuild_assembly` synthesizes a studio's configuration variables from its instances' configuration strings
  when live's fetch has none (standard-content studios: #Pitch, #HeadChamfer…), and inserts each instance with its own
  values (`instance_config_values`). Assembly corpus: gearbox-std 11 → 23/23, config-assembly 1 → 16/25.
- 2026-11-07 09:35 UTC: Translator `part_order` (`partOrder` in a studio's JSON, from `.mass.json` part ids): an id-only part query
  without live's geometry maps to all our solid parts when the counts agree (only assembly corpus studios set it).
- 2026-11-07 09:35 UTC: `rebuild_assembly` maps live part names to ours by name, the only part, or live's `.mass.json` volume band
  (alike parts one each); the assembly suite reads part names from the assembly when no parts list was fetched.
- 2026-11-07 09:46 UTC: a qSketchRegion query naming more regions than our sketch has (live's sketch split finer) gives all of ours
  (was: not mapped); fewer named is still left to the parts it made.
- 2026-11-07 09:46 UTC: a legacy Hole's `style` (no `styleV2`) maps to `styleV2`; shared sketch vertices within 1e-7 m (was 1e-9).
- 2026-11-07 09:46 UTC: an id-only region query without live's geometry: the regions whose blind/symmetric NEW extrude has a final
  part's `.mass.json` volume (`partVolumes`, `regions_by_volume`), else for one id the sketch's only region inside no
  other's hole (`outer_region`).
- 2026-11-07 09:46 UTC: an id-only `booleanScope` without live's geometry (studios with `partOrder`) is all our solid parts when it names
  as many (`parts_by_count`).
- 2026-11-07 10:28 UTC: an id-only revolve axis in a sketch without a centreline: the profile's longest line with all of the
  profile on one side of it (`last_sketch_axis`; a screw's flat side along its axis).
- 2026-11-07 15:11 UTC: an id-only part query or merge scope without live's geometry, when the counts don't settle it: each part by
  the feature that made it (`part_by_creator`: Onshape gives ids out in creation order; the one feature that made a part
  of ours before the first feature naming a later id). `rebuild_assembly` maps an instance's part the same way after
  name, only part and volume band.
- 2026-11-07 15:11 UTC: an Import without `foreignId` (assembly corpus) takes its file from `blobData`'s namespace (`e<element>::m…`);
  the assembly suite passes live's studios/foreign/foreign.json as `foreignFiles`; instances insert from the Import's tab.
- 2026-11-07 18:24 UTC: `part_by_creator` reads ids by their creation counter (`onshape_counter`: `J`+c+type, then `R`+c+`B`+type;
  `K…` ids don't count up and are ignored) and takes the feature whose own references come last below the id
  (gearbox-std's merge scopes picked the first part when `KMCB` sorted above `J7D`).
- 2026-11-07 18:24 UTC: the assembly suite passes live's per-studio `<element>.live.jsonl` (live2 11-07) to the translator as its refs
  (a studio's `live` lines → `refs_from_bodies`), and a suppressed last feature's empty parts line no longer empties
  the studio's parts list. gearbox-std 23/23 with 4/4 mates; scissor-lift 186/242.

## Resume here (2026-11-08 07:45 UTC)
- **c2-sm-corner-break 6 -> 11/11** (dx's item 1): Corner break on a definition face's hole corners (the louver panel's
  40 slot and flange-tip corners): `sm_flat::broken_loop` rounds a corner of any loop, the face rebuilt with its holes,
  every corner of a sheet broken before one sew. A slot with rounded corners and a bend on a side keeps its arcs: the
  pulled side added as strips fused to the exact hole (sheetmetal.rs; the polygon of `wall_loop` made each arc two
  chords, 20 planes for 40 cylinders). T2 sheetmetal_std corner_break_rounds_a_slots_corners_beside_its_flange. Suite
  732 -> 754/951 with others' lands, 71 -> 74/87, nothing lower; louver / fill-pattern A/B unchanged. The document
  regenerates in ~2.6 s against live's 1.97 (Corner break 0.89 s, live 0.75; Flange 1 / Extrude 2 ~0.7 s each).
- **c2-sm-louver feature 6 (dx's item 2) is the UI fetch, not ours**: live.jsonl is the UI method (source.json:
  "surface PLANE when all facet normals agree", chord 0.1 mm / 0.1 rad), and live 2143 read /bodydetails at that
  rollback: REBu is a CYLINDER R 1.628 (55.935 mm²), 18 planes + 4 cylinders, as ours. The strips are each bend's one
  facet (0.08 / 0.16 mm wide = R θ and (R + t) θ). Needs the comparison to trust only REST surface types (dx).
- Paused again after these (lead 11-08 07:10).

## Resume here (2026-11-08 05:50 UTC)
- **Constraint refusals as live (2270), SKETCH-SPLINE-HANDLE-ARM closed**: `constraint_command` refuses a selection a
  constraint can't take with std's words (`refusal_words`, `constraint_refusal` for a curve's own two points) in
  `SketchEditor::refusal`, which the Part Studio shows as the Warning banner (kept until the next message, × or a
  constraint added); the selection clears and no tool starts. A selection more picks could complete (`completes_later`:
  Midpoint on points, Symmetric under three, one entity of a two-entity constraint) starts the tool with it as picks;
  Escape drops them. No constraint button is dimmed any more. ui-parity sketch-constraint-refusals (live's q2270
  recording, shots dropped, one 4 s wait kept) 91/91.
- Then paused again (lead 11-08 05:19).

## Resume here (2026-11-08 01:00 UTC)
- **Paused (lead 11-08 01:10, session quota)** until live answers REQUESTS 01:05; then build live's constraint
  refusal messages (below). Not the polygon constraints (SKETCH-POLYGON-CONSTRAINTS, P3) for now. The two Boolean
  cases (louver Extrude 3, valve-config Extrude 3) are with bool. Queued: e9ea16b6 (face frames) + 22fcc0c4 (handoff);
  check `tools/tiers/land.sh --status` first.
- Landed / queued by the previous agent: louver's part pattern (6a180588) and Fillet 1 corner break (d4b69fba).
- **Planar face frames, live 2256** (ScopeRule 15, `legacy_tilted_face_frames`): x = the reference axis of the normal's
  largest component projected into the plane (+X facing mostly ±Z, else Z × the signed axis; ties go to X, then Z).
  `PlaneFrame::face_x`; the old rule is `face_x_1897`, `Context::planar_face_x` picks by the studio's rules; sketches
  on construction planes take the same rule (their old Y-facing Z × n kept for studios saved before).
  c2-duct-multipart 17 -> 19/19; suite 730 -> 732/934, 70 -> 71/86, nothing lower.
- **c2-sm-louver Extrude 3 is an OCCT Boolean failure (bool's, told in handoff/bool.md)**: std's sheet metal boolean
  intersects the thickened definition face (83 faces, the plate with its teeth) with the extrude (9 faces): OCCT's
  Common is empty and its Cut removes nothing though Fuse loses the right 102 mm³ (live cuts 101.46: the tooth, region
  RVHC); crates/brep declines ("a non-manifold result"); fuzzy / glue / scaled don't help. Case:
  /root/skasm-scratch/bool-louver-ex3/ffd805e1d0def55a.{brep,txt} (bool_corpus format). The regions themselves are
  right now (646 + 159.77 + 341.49 mm², the split at y -46.537 as live's).
- Louver otherwise: feature 6 and Sketch 9 are the UI fetch's (dx / live).
- Not mine, told: c2-valve-config's Extrude 3 circle (the cut's, op_prism_until: bool), c2-sm-corner-break's Corner break 1
  (its 40 vertex queries have no live geometry: dx / live), cf-snap-hook's Plane 1 (its point, a fillet's BLEND_VERTEX
  without live geometry, translated to Sketch 1's arc: dx's translator).
- SKETCH-SPLINE-HANDLE-ARM's last part, a constraint a selection can't take: ours dims the button (an early guess, no
  live evidence) where live (2187) dims none and refuses with std's message; asked live for every constraint's
  message and what the tool does after (REQUESTS 01:05).

## Resume here (2026-11-07 23:40 UTC, restarted on a pinned account)
- c2-sm-louver: Flange 4's "Cannot create flange with selected alignment" was fixed before the restart (b933b1d3).
  Flange 9's same error was std's edge change refusing a wall with holes (edge_change.rs `outer_and_holes`: the
  holes kept as they are); Part 5 now = live; model suite otherwise unchanged (70/86, 711/934).
- Flange 3 (live 2254): our tab beside the 0.275 mm step was cut back to the bend's tangent line (the curved-wall
  fallback `pulled_face` ran the bend's strip on past the flange's end over a short step side; now it stops there:
  the whole 10.37 mm³). The relief's round is centred d × R × tan(angle / 2) in from the bend's edge (d × R at 90°,
  as the plain-plate probes and cf-sheet-metal-model-plus; on the tangent line at the louver's 51.5°, d 1), the step
  counted signed. T2 sheetmetal_std a_bend_reliefs_round_is_centred_on_the_tangent_line (50° Inner flange).
  c2-sm-louver 11 -> 24/36. Past 90° the relief keeps d × R (live's rule there not probed).
- louver feature 6 "Louver" (live all-PLANE bends) is the UI-method fetch's artefact (live 2143: a bend of any angle
  is a cylinder in live); its live.jsonl is still the UI fetch (float32 boxes): a REST refetch is dx's / live's.
- louver Linear pattern 2 (std's sheet metal part pattern): its copies lost their bends (a plate and loose flange
  walls) because our `startTracking` is geometric and never found the copies, so std's reapplyJointAttributes put no
  joints on them. opPattern's body-copy transforms are now recorded (`pattern_moves`, with their op sequence) and a
  TRACKING query also looks where those after its start moved the tracked points. louver 24 -> 27/36. T2
  sheetmetal_std a_pattern_of_a_flanged_part_copies_it_whole. - louver Fillet 1: a fillet / chamfer of an active sheet metal part runs std's (sheetMetalAwareFillet: a corner
  break, live's info "For active sheet metal parts use Corner break."); an OK `reportFeatureStatus` no longer clears
  an earlier info / warning / error (std's processSubfeatureStatus reports the corner break's OK after the info).
  Sheet metal aware core features (fillet, chamfer, extrude, patterns...) stay reusable by incremental regeneration
  when no active sheet metal is before them (`std_route::sheet_metal_aware`). louver 27 -> 30/36, suite 730/934.
- Left in louver: Sketch 9 NOT BUILT (its plane's face S2E6G has no live geometry: the UI fetch, dx / live), feature 6
  (the UI fetch), Extrude 3: live's Sketch 11 region RVHO (646 mm², down to z -46.27) has no counterpart in ours; live
  splits the 6-line polygon along y -46.537 (SVHFE, 46.267 mm, z 0 to -46.27) where ours doesn't: why (imprint of
  what?) is next.
- c2-valve-config Extrude 3 (11 circle / 48 other edges for 9 / 50): not the text. Open Sans Bold's "6" has a straight
  13-unit segment (356,780)-(369,780) in both; Extrude 3 runs it up to Revolve 1's REVOLVED face, which a plane
  square to its axis cuts in a circle (Parasolid says so; OCCT's splitter gives a B-spline). Bool's `op_prism_until`.
- c2-duct-multipart Sketch 6 / 7 frames: live's x on a tilted extruded face isn't core's 1897 normal rule (Sketch 7:
  live x (0.834, 0, 0.552) = the profile line's direction, the rule's (0, 1, 0)); asked of live (REQUESTS 23:16).

## Resume here (2026-11-05 03:01 UTC)
- Landed 11-05: ScopeRule 11 blend finish (b0595b8f; core.md), subassembly "Add to named positions…" + the
  Lock/follow submenu as live (941e629a1), ellipse value boxes (b39029065). The mate dialog's undo pause (4200ad954)
  was reverted by the watcher for cli_mode / coverage failures; re-applied on main, cli_mode 3/3 (`-p noshape --test
  all cli_mode`) and coverage 9/9 pass, AGENT_API.md unchanged; re-queued (d52bf3b5).
- Waiting on live: sm-model-thicken / sm-hem-edge / sm-edit-model-thickness re-records (account-remembered values),
  Apply limit position on a UI-made Revolute (REQUESTS 01:42), which end a free line's length edit moves (19:21).
- Open, no rule yet: Search tools order in a sketch (row 2.10, 8 live samples). Not mine: cf-sheet-metal-shaped-flange
  Make joint 1 (dx's, waiting on core's opExtendSheetBody).

## Resume here (2026-11-04 22:28 UTC)
- Sheet metal (lead 22:10): TAB-RIPPED-CORNER fixed with a native @opDerip (edge_change.rs; opEdgeChange takes an
  option's `face`); T1 a_bend_through_a_ripped_corner_is_refused pins live's B2. workflow-sheet-metal.md's status
  table is all ✅; the std flange / tab / bend / rip / flat / table rows hold. New: 7 sheet metal ui-parity scenarios
  (sm-*, starts sm-sketch / plate), asked of live (REQUESTS 22:26).
- Parity models (sheet metal, run 22:20 on a copy in /root/skasm-scratch/pm): shaped-flange's first difference is
  std's Make joint 1 ("An internal edge cannot be used to create a joint."): ours has one shared definition edge
  where std wants two free ones; live's definition asked with a probe (live/skasm/smdef-probe.fs, REQUESTS 22:21).
  overcut-dogbone (Fold SM, custom), hem (Offset surface), model-plus ("Sheet Metal Up to Part": a custom copy of
  Sheet metal model whose up-to-body extrude runs to x = 9000 mm; its stale endBoundEntityFace (2 ids) is
  rejected but unused) are custom-feature / core work: told dx below.

## Resume here (2026-11-04 21:16 UTC)
- ui-parity: all 81 recorded sketch scenarios match live (836 / 836 states; Extend's first pick now takes the line
  even 2 mm from its end and selects it, Esc drops it). Assembly: 5 of 6 run here match; asm-fastened-undo-picks
  differs at step 4 (live's re-pick on Part 2 after Ctrl+Z picks nothing): asked of live by hand (REQUESTS 20:03).
- Fuzz 766 of 830: s1043 / s1044 fixed (a line whose ends mirror about an axis joined to other geometry resizes
  about it; a free axis still moves, s653 / s547). s1057 open: live moves the centre a little there (0.6 mm).
- After the server restart Xvfb :103 was gone (restarted by hand); 9 part-studio-ui sketch::ui_tests fail on this
  machine on the base commit as well (main's watcher is green), so they're the machine's, not the code's.

## Resume here (2026-11-04 19:30 UTC)
- Sketch audit 1969 applied: Confirm bezier (no "Escape bezier"; Confirm spline / bezier turn the tool off), the
  degree editor (✓ / ×, 16 → pink and ✓ greyed, no message), "Cannot add sketch fillet.", Alt+arrows do nothing,
  one line's dimension is always aligned, linear pattern previews 7 per direction (the 7th dashed), Shift no longer
  shows every glyph, Extend takes the curve then its boundary (infinite line / circle; op `sketch_extend` takes click
  pairs), a point dropped by a line's midpoint gets MIDPOINT, a refused value (negative radius) marks the box
  invalid instead of a message. Open: which end a free line's length edit moves (audit vs probes 1774, asked
  19:21), the tool search's order in a sketch (row 2.10), keyed shaft (s1043 / s1044 / s1057).
- Live's Mac key list (behaviours "Keys on macOS (lead, 2026-11-04 14:54)") applied to sketch / assembly: the
  sketch canvas takes no Cmd (`mac_cmd` gone: graphics selection uses no modifier), the mate list row takes Ctrl or
  Cmd on every OS (live lists: `metaKey || ctrlKey`), snap mode's tap and value-box stepping are Control only.
  **For the lead / psui (app-core actions.rs, not changed):** live binds each ctrl/cmd pair to BOTH Control and Cmd
  on a Mac (Ctrl+Z and Cmd+Z undo there; ours: `secondary-z` = Cmd only), and Redo is only Ctrl+Y and Shift+Cmd+Z
  (ours also takes Ctrl+Shift+Z on Linux / Windows).

## Resume here (2026-11-04 14:17 UTC)
- The assembly's mate connector hover now draws psui's `InferenceMarks` (camera geometry, cached per points /
  choice), as the Part Studio; the scene's `light_dots` / `inference_glyph` are gone. Live 1851: the glyph matches,
  the dots are smaller than live's (ticket MC-INFERENCE-DOTS, psui's).
- Cmd beside Ctrl counts on macOS only (`mac_cmd` in part-studio-ui sketch.rs; snap mode's tap in assembly_view.rs).
  **When live's Mac key list lands** (lead 11-04): keep Cmd on macOS only where Onshape's Mac list or behaviour has
  it, else take it out (the user confirms Ctrl is right on a Mac for some of these). Sites: sketch badges, dimension
  labels, the canvas press (additive), assembly snap tap and mate row (Ctrl+click), value-box stepping (app-core
  `quantity_field::step_ctrl`, used by the sketch's dimension stepping too). Ctrl+M stays Control+M.

## Resume here (2026-11-04 02:58 UTC)
Lead 02:5x round: s996 fixed (a rounded plate whose radius changes keeps its one resized side's lowest point; 727 of
790); batch 22 sent (s1021-s1060: two slots in a plate, a bolt-circle flange, a keyed shaft; ours solves 40/40);
sketch.md: 76 rows matched to live captures, 108 asked of live in one session (REQUESTS 02:58); workflow-sketch-tools
and audit-sketch-assembly already cite live. Live's nine midpoint re-recordings (02:24-02:40) select the line after a
rest, contradicting 1937 / 1954 and two older recordings: the sketch rule is reverted (ours selects), asked of live
again (psui's edge dwell may need the same check). asm-fastened-undo-picks: its second pick moved 5 mm (live's runner
got no hover at the same pixel), re-record asked. Waiting: batch 22, the sketch audit, those re-records.

## Resume here (2026-11-04 02:43 UTC)
Lead 01:5x round done: batch 21 answered (37/40 first; s993 / s998 fixed: `hold_the_base` orders pieces by their
lowest point, level ones leftmost first; batches 1-21 726 of 790; s996 left, 0.24 mm); the mate dialog's Ctrl+Z
(live 1962: Undo / Redo take its picks back, newest first, the dialog stays; the toolbar pair shows that history);
same-instance picks flagged "Mate connectors are on same instance." (1956); all six live assembly recordings match
(asm-fastened-undo-picks asked). psui's midpoint note (1954): a still rest (250 ms) within 9 px of a sketch line's
midpoint, then a click, selects nothing. With it the sketch recordings are 71 of 81: the nine that select the line
there (made before live's runner rested) are asked of live for a re-record (02:43); sketch-extend-to-line: live
never extends there (1912; its runner), left as is.

## Resume here (2026-11-04 01:02 UTC)
Since 23:22 landed: Show constraints default off (6083a99f); live's two assembly recordings match (0e2eb1cf: the
list's root "start <name> asm" row, Origin, "Mate features (n)"; the full mate dialog; a mate row is a FEATURE item
that an instance click keeps; README "start" documents it); live's 38-row audit (behaviours "skasm (2026-11-03
23:11, P3) assembly parity audit") applied (5da7fdaa: snap drag release keeps the place, no mate; triad handle
right-click = its items + the instance menu, "Rotate 90 deg"; no cone apex inference; Origin row ignored by a mate
dialog; Ball cone "No maximum"; no Fix for a subassembly; right-click joins the selection). parity_assemblies: 10/10
documents as live, 13/13 mates (asm-dx + models/asm-*; data rsynced to vibe5:~/agents/skasm/parity-asm). Sketch:
Mirror takes a lone preselected line as its line; the recorder reads the sketch prompt as `message`; the fillet /
polygon / offset hints removed (live has none); Offset keeps its picks selected, an empty click drops the preview;
a lingering hover badge sits at the hover offset (sketch-equal / sketch-offset match). Use falls back to the model edge under the pointer when the GPU hover lags (sketch-use-edges); the mate row tooltip
lists a limit's values on their own rows (audit (3) card). Sketch recordings (live's newest, /root/parity/ui/live):
78 of 81. Left: sketch-delete-line / -vertical-constraint (live selected nothing at a line's midpoint) and
sketch-extend-to-line (a quick click selects nothing): live's 1937 rule ("a rested midpoint click selects nothing")
was tried and reverted: 9 recordings, several made after live's runner started resting (22:02-22:15), select the
line there, so live is inconsistent; ours selects the line. Asked of live 00:22: E1 vs audit (4) (two connectors
on one instance), triad right-click without a prior click, snap drag of a top-level instance. The Line value box
(1952) is answered: live = ours.

## Resume here (2026-11-03 23:22 UTC)
Lead's 22:3x round: (1) SKETCH-SPLINE-END-DERIVATIVES closed (handles drawn, drag, a handle alone dimensions as its
length). (2) Assembly speed measured (Speed targets below: every PLAN target met; a1000 insert 22 ms is the worst,
a whole evaluation, spread). (3) assembly.md: 80 rows never checked against live → 42 now matched to live captures
(K / T rows equal live's dumps tab by tab; menus, dialogs, Insert, triad, snap, animate); 38 asked of live in one
session (REQUESTS 23:11). Show constraints now defaults OFF (live 1940: today's template unticked; sketch/311 was an
older one); a hovered line's badges sit ~40 px above (1938). Batch 20: 40/40 first (687 of 750). Waiting on live:
the assembly runner (psui 1941 says next), the 38-row capture. Open sketch fuzz: P2 random ones; s784 / s829
(live's numerics).

## Resume here, earlier
Since 16:00 landed: Slot's picked curve stays selected while its preview is pending (SKETCH-TOOL-PICK-SELECTION
closed; Extend's selected line was one live recording's), `hold_the_base` (s653 / s725: a component the pass can't
place keeps its unchanged units, lowest first; fuzz 487 of 550), angle value boxes read " deg" (queued e6777140).
Assembly drag probes: done (the rest is live's pointer landing on 5 mm levers, 16:59 note below). Sketch ui-parity
on my 16:46 build: 54/61 of live's sketch recordings; the 7 left are live-side (4 runner misses asked in REQUESTS
17:25: `origin` clicks the feature list's Origin row, a flaky line click, a missed Ø10 circle; extend-to-line's
re-record asked 16:57), psui's extrude-new-sketch-row-selected (Add preview lists "Part 2"; for psui) and the angle
box (fixed). Probes 14 answered (17:53): a point-to-line Distance in one loop keeps the member with its own Length (C channel's
outer side, rectangle's bottom): s747 / q5 fixed, fuzz 488 of 550, probes 14 6/8. A trapezoid keeps its top (and its
top-left corner) every way (q2 / q4, s753, s713): upper, drawn later or shorter? SKETCH-REDUNDANT-SOLVES landed 6d7cfeb3 (a dimension inside a dependency over-defines; chain slots without their offsets' distances); dx's parity_models with and without it: no document changes (cf-parameter-pattern flips 8/9 / 9/9 run to run). Probes 15 answered (18:39): a trapezoid keeps its **shorter** side (upright or inverted, drawn either way, the Distance
either way); `kept_across` hands such a shape to `hold_the_base` with that side held first (resized: from its lowest
point, or from the Distance's corner when the other side resizes too: s713). Probes 14 8/8, 15 6/6; fuzz 490 of 550
(s713, s753 fixed). FUZZ_PROBE takes `14:q2` (names repeat across sets). Batch 16 answered (19:42): 39/40 first, 40/40 now (s811: a construction line with a new Length is placed first, then arcs centred on its ends); batches 1-16 530 of 590. Batch 17 answered (19:54): 33/40 first; batches 1-17 563 of 630. Probes 16 answered (20:01): 4/4 match ours (a trapezoid's resized shorter top keeps its left end, at the origin or
away, growing or shrinking), so s829 (same constraints, same order, symmetric legs; keeps the right corner) differs
by its proportions or place only: next probe = s829's own coordinates, then shifted / scaled / its top's change
halved. Probes 17 answered (20:1x, 20:19 fixed u1-u5): a T's resized stem keeps the side whose height is dimensioned (`stem_anchor`
pins that corner first in `hold_the_base`; the overhangs must point away from the stem, else a flange's top matches
too): s838 / s841 / s857 fixed, s784 (a T beside a rectangle) keeps the other side and now fails; batches 1-17 565
of 630, probes 17 8/15. v3 / s835 fixed too (a resized line one line away from a resized corner arc goes first on a rank tie): 566 of 630,
probes 17 9/15. Left from probes 17: w1 / w2 (V with a circle: angle, radius), x1-x4 (s829's trapezoid keeps its right corner at any place or
size; the 40/20/20 ones keep the left). Batch 18 answered (21:06): 35/40 first; 21:09: s875 fixed (`scale_for_circle`: a free component whose one change is a circle's size scales about its centre: the polygon tool's octagon); 602 of 670; s892 fixed (a Distance's kept side isn't kept first when a line joined to it resizes): 603. s893 / s830 fixed with probes 19 (6/6: resized lines sharing their lowest point pin it first in `hold_the_base`): 605 of 670. Left: s891, s877 (V circle again: in w1 / s845 / s877 live's answer is the circle's centre kept, then the whole shifted perpendicular to the new bisector; the shift's length follows none of: the corner's x, the old corner projected, least change). 21:48, with s904
(batch 19, 39/40 first; 644 of 710): the rule found, exact on all four: the slanted leg turns about the old corner,
the circle keeps its contact on it at the old distance from the old corner, the Horizontal leg moves to stay
tangent (so the corner slides along the new leg by r/tan(θ0/2) − r/tan(θ/2)). Ours keeps the Horizontal leg (the
Angle's direction rule) and fits the circle in: needs the circle placed from its contact on the turned leg before the
kept leg, an exception to the Angle keep when a circle touches both legs. Done (`turn_v_about_circle`): w1, s845, s877, s904
match; 647 of 710, probes 17 10/15. Batch 20 answered (22:24): 40/40 on the first answer; batches 1-20 687 of 750. Probes 18 answered (20:46): V: the corner moves only with the circle tangent to both legs (w4 no circle, w5 one
tangent: corner kept, as ours); w1's answer = the circle's centre kept, then everything translated (−1.905, 1.94) mm:
the translation unexplained. w6 is our harness's: Onshape's ANGLE has clockwise / aligned / flipped and live honours
`clockwise: false` (CCW from the first line), so a V drawn the other way round flips; real documents store the drawn
sense. Trapezoids: y2-y4 (48/20, 40/22, 48/22) keep the top's right corner like s829, y1 (40/20 but 24 high) and the
40/20/20 ones its left: no rule found yet. 21:01: tabulated all 13 answered trapezoids:
x1 (48.74/21.73→19.70, h 24.18) keeps the right corner, y4 (48/22→20, h 24) the left: near-identical shapes, and no
ratio (top/base, h/base, leg slope or length) separates the groups: live's choice there reads as its solver's
numerics, not a rule: s829 closed as not matchable; s784's T likewise (its controlled probes follow ours). s784's T keeps its undimensioned side alone too (z1-z3): the rectangle
isn't the cause; its flange thickness changes too (u4 did too and kept the dimensioned side): its proportions again.
s830 (20:4x): the rounded-corner rectangle's top (l10) is placed before its right side (tie broken by x: the
top's anchor is further left) at its old length (shape 2), so the right side can't reach the arc and the component
falls back, where the right side (steady, lowest) is held: live keeps the lower-left corner, the top grows to the arc.
Pinning the lowest point in the fallback broke 13 (20:0x, reverted). Batch 17's other misses, as first noted (tried and reverted at 20:00):
- s838 / s841 (T, the stem's bottom resized): live keeps the stem's side whose height is dimensioned and the flange
  recentres; but s784 (a T too) keeps the other side. Holding dimensioned units first in `hold_the_base` fixed s838 /
  s857, broke s784 and s841 (564 vs 563): reverted. Keeping a resized line's end at a dimensioned neighbour broke 120.
  Probe: the same T, stem width changed, the stem height dimensioned on the left / right / both / neither side.
- s835 (L-bracket with its inner corner rounded; the fillet radius and the foot's thickness change): ours slides the
  fillet first (its lines held), so the foot's bottom rises; live keeps the bottom, the foot's top comes down, then the
  fillet grows. Probe: radius alone, thickness alone, both.
- s845 (V with a circle tangent to both legs, the angle 72 → 89°): live moves the V's corner up by exactly the circle
  centre's change along the first leg (1.924 mm) and slides nothing else as ours does; rule unknown. Probe: angle,
  radius, a leg's length, one at a time.
- s830 (75 mm), s857 (7 mm, a U bend beside a stepped shaft): not looked at yet.

## 2026-11-03 12:55 UTC
Live 1866 answered and done (queued b5a2cf4c): a line square to a woken line whose direction a constraint holds is
Perpendicular to it (inference.rs `direction_held`, `square_to`); wake is now geometric too (9 px pick, the GPU hover
came a move late); psui's driver moves the pointer like live's runner (3 moves to a click, 15 in a drag). Suites: my
25 sketch recordings 23/25, qa's 33 32/33. Left in them: Extend's / Slot's picked line in the selection (asked 11:08:
drawn selected or only in the list? live couldn't reproduce Extend's) and live's step-1 timing in sketch-key-shift-q.
Waiting on live: **batch 13** (s661–s700: copy the .live.json into crates/sketch/tests/fixtures/live_fuzz/, run
live_fuzz::live_matches; 369 of 430 match now, list in /root/skasm-scratch/fz/new6.txt) and the P2 ball drags (09:40).
Batch 13 answered (13:40): 38/40 first, 40/40 after the rounded-loop anchor fix (a loop keeps its leftmost Vertical only when that one is steady; else its lower-left corner); batches 1-13 409 of 470 (list /root/skasm-scratch/fz/new7.txt). Batch 14 answered (14:00): 36/40 first, 38/40 now (s710: an arc between alike legs at one level keeps its centre; s711: a point-to-line Distance in one loop keeps the point's member); batches 1-14 447 of 510. Left: s713 (trapezoid with base and top both resized: the base is placed keeping its start before the Equal legs centre it, then the loop falls back; its filleted L-bracket falls back too) and s725 (a T whose top widens, as s653). Tried (14:15, reverted): retrying a failed component with resized lines growing about their middles: the T's x positions then match live exactly, but its level doesn't (the top, placed first, keeps its height and the thinner flange lifts the stem; live keeps the stem's bottom): the retry would need to place bottom-up as well. Batch 15 answered (14:45): 36/40 first, 38/40 now (s754 / s769: a line slid by an arc whose far end is on the arc's unplaced Equal partner slides on a rail, unplaced, so the partner places it); batches 1-15 485 of 550. Left: s747 (a C channel's new web thickness: live keeps the outer side and moves the inner web, which owns the Distance's point: the opposite of s711's trapezoid rule) and s753 (a trapezoid's base resized: live keeps the top, the Equal legs centre the base). 16:40: s653 / s725 fixed (`hold_the_base`: a component the pass can't place holds its unchanged units, lowest first, each while the rest solves, then the rest at least change); batches 1-15 487 of 550; s6 / s213 / s713 nearer live, s226 further (58 -> 120 mm). Ball drags answered (live 1870, fuzz/skasm-asm-drag-4.live.jsonl): top-view drags toward
+x / +y all end at the same 6.38° tilt (corner z 14.97, its plan direction pointing at the pointer) for 5 to 40 mm of
travel; −y 17.57°, front view 9.13°. 13:30: rule found and queued (1ff7b433): an arcball about the ball's centre
whose sphere passes through the grabbed point's screen place at half its depth (R² = p0² + (d/2)²), the pointer on
its rim beyond reach (`Prepared::ball_drag`, only a part whose sole mate is a Ball to fixed geometry); all six within
0.15° (the rest is live's pixel rounding). Drag probes T2 7/14. Still off: d1 / d5 (Revolute, 1.2°), d4 / d7 (C
through a chain), d8. 16:59: these are live's pointer landing, not a rule: each grab point is 5 mm from its
axis, so 0.1 mm (under live's 0.17 mm/px) turns the part 1.15° (d5's pure +x drag, 0° by any rule, turned −1.15° in
live; d4's +x drag −2.11°); d8 (40 mm lever) is 0.12° off; live's middle link stays in d4 / d7 as ours. Assembly
drag probes done. Older state follows.

## 2026-11-03 04:20 UTC
Since 01:30, landed: assembly drag from the drag's start (`drag_substeps`), s548 slide, batch 9 / 10 / probes 13 / asm
probes 4 / asm drag 3 fixtures, SKETCH-UNDO-REDO-STATE reopen (history starts when the sketch editor opens),
SKETCH-TANGENT-SPLINE-CIRCLE (queued: circle / arc Tangent to an unjoined fit spline = contact, EqKind::FitContact;
the Spur Gear's defaults now in live's band, its "changed" case 3670 vs 4029–4063 mm3 noted in the ticket for its
owner). 04:50: s555 fixed (pair rung: the changed leg with its joined Equal partner, anchored neighbours held);
batch 10 38/40; 05:00 s547 fixed (corner arcs slide early); 05:15 s556 fixed: batch 10 40/40; batch 11 (s581–s620, all 17 kinds) 40/40 on its first answer (live 1846). Next: the P2 fuzz list (s6, s102, s218, s236, s226, s209, s230, s210; f54 for assemblies). Older state
follows.

06:00 (lead 11-03: parity suite scenarios for everyday sketch use): the suite's state has two more keys, `undo`
and `sketch` (README; PartStudioView::ui_sketch_state / ui_undo_state; run.py compares them once live records them:
asked in REQUESTS "two more state keys"). 19 new scenarios tests/ui-parity/sketch-* (generator
/root/skasm-scratch/scen/gen.py): inference (H / V / close on start / midpoint / on a line / Shift), value boxes (line,
circle, rectangle: two clicks then type), Escape mid-line, Enter with no tool, undo / redo of a line and a trim,
extend, box select + Delete, trim by drag, arc radius and point-to-point dimensions, delete a dimension. Found and
fixed on the way: `a` / `q` in a sketch were taken by the feature dialog's keys (landed 641a3846); the Origin's hidden
stand-in made an undo step (queued). Known driver gaps (psui's, noted in docs/handoff/psui.md): the Dimension /
constraint tools' curve picks don't resolve in driver runs (hover), sketch toolbar tools aren't marked (no dropdown
tools). Next: once live records the keys, run `tools/ui-parity/run.py --app … sketch-…` and fix the differences in
my area first; meanwhile the P2 fuzz list.

06:50: live records `undo` / `sketch` now (behaviours "ui-parity runner (2026-11-03, P1 request 1848)"; null lists =
not read yet, run.py skips them). Ran the 25 live sketch-* recordings (qa's; mine aren't recorded yet): fixed the
Dimension tool's placement click (taken by a plane's area / a glyph in the iso start view), the box's 1e-8 m precision
and the state differences (selection, related row, Construction, tool names; queued 60050f25). Left: **Undo after the
plane pick** (live's runs: on; qa's earlier check: off; the runner picks Top in the canvas, qa in the list) asked in
REQUESTS 06:10 with the Construction-button question; clicked lengths differ by a pixel (noted for psui / qa). Score
before: 0/16, 74/157 states; now every scenario's only differences are that Undo and the pixel values. Next: when live
answers, fix Undo; when my 19 scenarios are recorded, run them (`run.py --app /root/target-skasm/debug/noshape
--display :103 --live /root/parity/ui/live --out /root/skasm-scratch/uip <names>`, per-step differences:
/root/skasm-scratch/uipdiff.py /root/skasm-scratch/uip).

07:55: SKETCH-SPLINE-CENTRIPETAL done (landed d3711409 with live 1853's Undo / construction fixes): fit splines are
cubics with knots at centripetal parameters, natural ends without handles, periodic when the points list ends on
its own first point (structural: `FitEnds::of`; a Coincident joining an open spline's ends doesn't make it periodic).
That landing was a speed regression on sk211's closed 94-point spline (now periodic: 36 -> 252 ms, a finite-difference
seam gradient); fix-forward queued f92189d2: the seam gradient by the cyclic system's adjoint (`nurbs::Seam`, O(n)).
vibe3 solve_time after the fix vs main 231f04d7: Coincident 28 -> 15 ms, the over-defined Distance 36 -> 63 ms (the
periodic spline takes 120 LM iterations to its plateau instead of 61; per iteration equal, ~0.35 ms), regions 24 ->
23 ms. Spur Gear defaults now in band but 202 faces (OCCT fillet splits each root fillet; noted for core in the
ticket). Parity suite: 22/30 sketch scenarios, 232/247 states (the rest: lengths clicked a pixel apart).

09:30 (resumed on a new account after the 08:5x limit): landed 0c7380d3 (toolbar tools marked for the driver, 6
dropdown scenarios). Queued 1fb5937f: sketch box select is the screen rectangle (iso view), the focus state reads a
sketch value box (psui's ui_script.rs, one line), and after Enter in a rectangle's first box the height box waits on
the canvas until typed into (live: focus none; ours had focused it). Live's 19 recordings of my scenarios: **13/19,
194/213 states**. Left: (1) PERPENDICULAR vs VERTICAL for a vertical line from a midpoint / across Line-tool
horizontals (3 scenarios, 13 states): REQUESTS 1866 (two theories fit: a woken / touched line whose direction is
already fixed gives Perpendicular, a free one Vertical; and Horizontal still beats Parallel in trim-drag step 9); (2)
sketch-extend-to-line selection after `x` (1866's addition); (3) sketch-trim-drag step 1 is live's timing (its
other 18 read "error" there too; asked to re-record). Asked live (09:15) to record the 6 dropdown scenarios. Spline:
live 1861's 4-point fit (centripetal, natural ends) matched to 1e-6 mm, now in T1 tools::fit_splines_are_centripetal…;
09:50 gear: live 1830's "changed" gear was REST-made, so its pitch stayed 25 mm (no editGearLogic); our circle stuck
with the contact stepped past the spline's start (clamped t). Fixed (the spline goes on along its end tangent in
FitContact): r 0.2495895 = live's, changed 4048.55 mm3 / 203 faces in band (T2 public_spur_gear_as_live still stops
at the defaults' 202 faces vs 152: core's fillet split). T1 onshape_ux::spur_gear_root_circles_as_live. Run the T2
with the gear source in the untracked .parity-fs: `rb.sh env NOSHAPE_PARITY_FS=../../.parity-fs cargo test -p
noshape-model --test all custom_features::public_spur_gear_as_live -- --ignored --nocapture`.

10:00: qa's 33 sketch recordings (/root/parity/ui/live-x40): 32/33 (the one: live's step-1 timing, as trim-drag);
my 25 in /root/parity/ui/live: 19/25 with the value box fix (the rest: 1866's Perpendicular, extend's selection,
trim-drag's timing, arc-radius recorded before its 08:27 change: asked to re-record). f54 checked: its loop is
consistent, so ours flags nothing; live flags 2 of 3 there but all 3 in probes 4: no rule from one case, stays KNOWN.
Sent sketch batch 12 (REQUESTS 09:42; s621–s660, 3 new kinds: T profile, U bend, stepped shaft half; ours 40/40
solved). Asked live (09:40) for ball drags at 5 distances / 2 views (d6's objective). T2 live_fuzz::write_batch
passes again (spline end derivatives left out of its check). Assembly drag substeps are now
`Prepared::solve_drag`, shared by the app, assembly_perf and oracle_asm's drag probes (which had their own loops).
Measured on the real path, 03:55's substeps had slowed a1000's drag frame 8.2 -> 10.6 ms; now one solve is tried
while the steps land (substeps only for turns / held-off drags; poses as before within 1e-6 mm). vibe3 release,
substeps -> now: a200 in-plane drag 0.89 -> 0.22 ms, off-plane 1.07 -> 1.06, 1000 pins 0.64 -> 0.16, a1000 frame
10.6 -> 3.7 ms (270 fps).
11:05: sketch batch 12 answered (live 1872): 36/40 on the first answer; s622 / s645 fixed (an H / V line joined at
both ends with no size takes a neighbour's change: rung (1,1) before (0,3)); batches 1-12 368 of 430; 11:45 s633 fixed too (two such lines meeting, both pulled at their joints, are placed together): 369. Left: s653 (a T
whose stem and top both change: live keeps the stem bottom and grows the two Equal overhangs l8 / l12 by half the
top's change each, the left underside keeping its level; ours carries l8 whole before the top is placed, the top
grows only leftward, the stem bottom can't close, the whole component falls back. Tried: the lowest of tied resizing
lines first (places the stem first, as live, but changes no result): needs the overhangs, top and their Equal placed
as one group) (s633 done 11:45). Trace: /root/skasm-scratch/fz/tr2.sh <seed> (points per
placement). Driver: a tool not on the toolbar goes through Search tools (qa's sketch-slot ran with "tool:Slot is not
shown"). New recordings: 6 dropdown scenarios + arc-radius match; slot-on-line differs only in selection after the
slot (live keeps 1 selected).
GUI note (10:40): on :103 an assembly drag shows no motion until release, in green too: NOSHAPE_PERF shows the drag
solves running (2–7 ms) but llvmpipe frames taking 3.7–4.1 s (g.submit_to_frame) on the loaded box; not the app.
Use a fresh NOSHAPE_CONFIG_DIR for GUI checks (the shared config has a feature panel dragged across the window).

## State at 01:30 UTC
Landed overnight (all on main by dabe8513): sketch drag far hold (g6) and levels + farthest point (g4); drag from the
drag's start (live drag probes 12: the result depends only on where the drag ends) in dragged components of <= 60
curves (`Sketch::begin_drag` / `restore_geometry`, editor `drag_origin`; bigger ones step from the last, for speed);
repeated pointer positions not re-solved (sketch + assembly); constructive: s11 (Equal partner left out of a group,
touching tie-break, end-carried resized line keeps its direction), transitive aliasing (s485 / s496), chamfer slide
(s465), per-component fallback (s464 / s475); T2 readers (asm spec probes, probes 11 robust); fixtures batch 8 +
probes 11. Queued: SKETCH-UNDO-REDO-STATE (P2; sketch toolbar Undo / Redo follow the sketch's history; ticket [x]).
vibe3 scene sketch_perf, main 689c6070 -> dabe8513: S300 mixed point drag 7.7 -> 6.0 ms, the rest equal (179-curve
corner 1.11, drag frame 2.8, drag step 2.04 ms). GUI (my build): bolt-circle drag keeps c3, c4 radial from its start
whatever the path; sketch Undo / Redo greyed on entering, Undo on after a drag.
Numbers: drag probes 7 8/8, 9 6/6; edit 6/6; probes 1-6 all; batch 8 40/40; batch 10 36/40; **batch 9 40/40 on its first answer**
(live 1837, everyday profiles s501–s540 with tonight's rules); batches 1-9 1194 mm (k-sum, all in batches 1-3).
End-of-day walk (02:20, green 8254441b, has tonight's drag work): sketch on Top (Undo / Redo greyed on entering; N
then N again flips to Bottom as live), corner rectangle with live's glyphs, corner drag (Undo on after), assembly
Revolute pin drag only spins it: no regressions (screens /root/skasm-scratch/walk1103/). Sent batch 10 (s541–s580,
3 new kinds: isosceles triangle, one rounded corner, two-hole flange).
**Batch 10 answered (live 1841): 36/40 on the first answer.** Next (P1, everyday kinds), in order:
1. s548 fixed (04:20: placed neighbour lines slide too). Left: s556 / s547 (tried: own-size-first tie-break (orders
   l5 second but the arc is then carried before the top: no change); the slide rung before carrying for arcs: s547
   exact but s214 0.4 -> 69, s223, s202, s238 worse). Original note: s548 / s556 / s547 (rectangle with one rounded corner; width / height / radius change): live keeps the left, bottom
   AND top lines' levels (the bottom-left corner), the right side shortens and the arc grows into the corner. Ours
   places l1, carries l2 up whole (shape 3, its length kept), so the bigger arc can't meet l4's level and l4 fails ->
   the whole component falls back to least squares (splits the change about the middle). Needs: an H / V line whose
   own relations hold keeps its level while placing its neighbours (the drag's `still_across` idea in the pass), or
   l2 placed with the arc (group) before being carried whole.
2. s555 (isosceles triangle, leg length changed): live keeps the base, the apex goes straight up. Ours: the chamfer
   slide rung slides both legs' ends (breaking the legs' Equal) -> rejected -> least squares (base -2.7, apex +5.4).
   Tried: no slide when a neighbour is tied by an Equal + a group attempt holding the lowest unplaced neighbour: the
   pass then frees the leg first and moves the base (worse, 16 -> 37 mm). Needed: place the leg with its Equal partner
   as a pair, the base held.
Flanges (s546 / s550 / s565: the spacing changes, the line's start hole stays) already match.
3. Assembly drags (live 1843, asm-drag-3.live.jsonl): the end pose depends only on where the drag ends (3 paths,
   bit-identical; d6 B tilted 6.38°). Done (03:55): each instance-drag step solves from the drag's start
   (`DragState::origin`) in `drag_substeps` (one per 2 mm, at most 4; one solve alone left d1 12° off); nested
   (flexible subassembly) drags still step from the last. GUI: a free block follows the pointer. The background
   drag solve now costs up to 4 solves per step (assembly_perf drives the evaluator directly, not this path). d6's 6.38° isn't the nearest point on the
   ray (ours 12°) nor the target at the start depth (5.4°); live's rotation axis (−0.43, 0.71, 0.56) carries a spin
   the minimal rotation doesn't: probe live's objective (e.g. the same Ball drag from other view directions).
Asm probes 4 answered (live 1807): closing a coaxial loop of joints over three bodies flags every mate of the loop
"Mate overdefines the assembly." (any closing type, any order); duplicates on one pair stay OK. Ours matches all 7
(asm_spec_probes 19/21, known f53par / a3). f54 itself still differs: there live leaves the closing Slider 2 OK and
flags only Cylindrical 1 / 3, ours flags none (f54 also has C on Slider 1 and D on Cylindrical 2): f54 stays KNOWN.
Open (P2, need live data, nothing to guess): s6, s102 (probes 10), s218 / s236 / s226 (probes 11: s226's spline
loop moves rigidly in live; s236's third quad down in live, up in ours; s218's chain turns only through k19), s209 / s11
(probes 13 sent), s230 (tried keeping the Length side's Equal partner: worse elsewhere), s210 (an Angle with an H line
keeping the H member made s210 worse). Asm: f50 f53 f54 f55 f64; asm probes 4 and slow d6 (asm-drag-3) with live.
Tried and dropped tonight (fuzz k-sum worse): keeping a Length side's Equal partner out of the keep step (s230;
s211 / s228 worse), an Angle with an H / V member keeping that member (s210 32 -> 86), applying turn relations to
unplaced H / V lines while placing (s226's cause: the quad is placed without its Angle to the loop's Horizontal l2,
which then can't close; doing that broke 10 everyday cases, s426 / s467 / s489 …). Sent batch 9 (s501–s540) to check
tonight's rules generalise. Probes 13 answered (live 1824; 3/13 match): s209 keeps the l3 / l4 corner whenever both k6
(Angle l2–l4) and k11 (Distance l4.end–l3.start) are there, l1 = l4 then take the new length (32.098); just not
keeping l4 in the keep step made s209 worse (42.9 -> 70.6): the corner has to be what's kept (a point keep, not a
unit keep). s11's remaining probe differences come from the two Equals together (r11-k10 / k11 match).
s240 (06:30): fixed: a closed loop whose only change is a Distance between two of its own points (not one curve's
two ends: fuzz s5), with no size or Fix of its own, scales about the Distance's first point at the loop anchors and
stays (live scales the rectangle uniformly about that corner). Batches 1-11 1194 -> 1142 mm.
Live's single-jump rule (one drag event after the threshold moves nothing) not done: the agent API's drag op would
need an extra step first (P3).
Lead's list (20:15), in order:
1. Done: dx's X1 (B), other documents' assemblies (27549ea9; note to dx in docs/handoff/dx.md "From skasm (11-02)").
   If dx asks for more (configurations of another document's assembly aren't offered), that comes first.
2. Open sketch-fuzz cases. P1 drag probes g4 / g6: done (above; g6 c4 waits on live's probes 12). P2 (random batches 1–3,
   sums in /root/skasm-scratch/fz/*.k; `fz/runall.sh <tag> [ENV=..]` runs all, `fz/cmp.sh <batch> <seed>` one case,
   `fz/tr.sh <seed|probe>` traces the pass): s6 170 mm, s218 95, s236 81, s102 79, s226 58, s209 43, s11 10.
   Asm known: f50 f53 f54 f55 f64 (f64: live turns C 93.9° where the smallest turn, ours, is 90°: no rule yet).
3. With live (REQUESTS.md, not yet answered at this time): sketch batch 8 (REQUESTS.md line 1815,
   fuzz/skasm-sketch-8.json → .live.json: copy to crates/sketch/tests/fixtures/live_fuzz/sketch-8.live.json and run
   live_fuzz::live_matches), sketch probes 11 (leave-one-out of s218 / s236 / s226 → sketch-probe-11.live.json,
   compared by live_fuzz::probe_matches; per-case errors via fz/p10.sh-style parsing), asm probes 4 (c1–c7, f54's
   redundant coaxial loop reads "overdefines" in live → asm-probe-4.live.jsonl; no T2 reader yet: add one to
   oracle_asm like asm_probes_match_live).
4. End of day (~04:00 UTC): GUI walk of sketch + assembly workflows in /root/green/noshape against live; regressions
   to docs/TICKETS.md.

Area (PLAN 2.3): crates/sketch, crates/scene/src/sketch_mode.rs, sketch behaviour in the app (part_studio/sketch.rs),
crates/app/src/assembly_*.rs + assembly_view.rs, crates/model/src/assembly, standard content, and since 10-29 19:40
(lead) **sheet metal end to end**: model-core's crates/model-core/src/sheetmetal + regen/features/sheetmetal*.rs, the
FS host's custom/host/sheetmetal.rs (moved from core), the dialogs and the table / flat view in the Part Studio UI
(psui's crate: name psui in such commits). Checklist docs/parity/workflow-sheet-metal.md. Older notes:
docs/handoff/sketch-behaviour.md, docs/handoff/assembly-behaviour.md (skb), checklists docs/parity/sketch.md,
docs/parity/assembly.md.

Setup: worktree /root/projects/noshape-wt/skasm (branch agent/skasm), CARGO_TARGET_DIR=/root/target-skasm, env in
/root/skasm-scratch/env.sh, detached jobs via /root/skasm-scratch/run.sh <log> "<cmd>". GUI: /root/skasm-scratch/ui/
(start.sh, sketch_top.sh, shot.sh, stop.sh; DISPLAY=:103). Live: my own Chrome tab via /root/skasm-scratch/live/r.mjs
(copy of live-pw/r.mjs; tab id in .skasm-tab; CDP connect takes ~35 s under load); scratch Part Studio "skasm poly"
(569dabca19a397e932f2db54) in noshape mm test.

## Landed on main
- 10-27 13:xx (new session, Yekta account): f34c32be SKETCH-SOLVE-SPLINE-SLOW (P0): fit spline equations
  (FitPoint, FitEndDir, FitFitDir, CurvatureNum) have their own gradients from the fit's factored system
  (sketch/src/equations.rs FitDiff; nurbs.rs FitSystem, the fit's banded system; linalg.rs BandLu) instead of
  re-fitting per input. qa's sk211 (94-point spline): Coincident 68 s → 0.3–0.7 s in the sketch crate, CLI 175 s →
  2–4 s (dev build, load 35–50); T1 test solve_time::sk211_… (fixture tests/fixtures/solve/sk211-step89.json).
  26c7a498: a new mate between free parts of one Part Studio moves the later part's instance (live: the plate, Part 2,
  onto the smaller block, Part 1); other studios keep the size rule. Test of live's mate edits (Flip primary axis
  brings the pin back upright, Offset Z 5 mm): mate_flip::editing_a_mate_between_free_parts_moves_the_pin_back_upright.
  00956cb2 DIN 6908 (the previous session's). 2d9a275c speed-target tests; fbfe810c ISO 10511 / 7040 = live;
  0537ac91 OTF-FIRST-KEY; c8d26735 UI keystroke tests on GPUI's test platform (noshape-ui-test-support,
  Gpu::headless, docs/TESTS.md "UI keystroke tests"; first tests: OTF-FIRST-KEY's keystrokes). ee23767c drags beside
  conflicting constraints (UI test a_point_drags_beside_conflicting_dimensions fails without it).
  189663bf DIM-AC-ENTER + EXPR-PARSE-JUNK (Enter commits the dimension box with the unit list open; UI test);
  05dab13c ASM-DIR-NO-HOVER (linear pattern Direction picks the edge, highlighted on hover); dad69aa3 UI test of
  the drag beside conflicting constraints.
  dbc15478 value boxes of center rectangle / tangent arc (live 1503); 4d29be6a Derived mirror in XY (live's exact
  transform); 03915b0f ring snap as live's (5° / 1° / 0.1° by distance). Open (P3): ANSI taper pin crowned ends (behaviours
  "… ANSI Commercial class taper pin B-rep (request 1504)": spheres R = d + 0.010 in through the d/2 circle; the
  cone's end offset needs live's /features, 429 until ~22:45 UTC: dom/skasm-sc-gaps/ANSI_taper_pin__features.json).
  0b0f1abd sketch regions with long splines 36× faster (qa's fuzz sketch 1.46 s → 40 ms; fixture
  tests/fixtures/solve/fz211-final.json). qa's skfuzz 211 on the dev CLI: slowest step 0.74 s (qa: 290 s).
- 10-27 afternoon (after the app split): 3d99e40d sketch value boxes as live's rule capture (corner rectangle, 3 point
  circle, center point arc, 3 point arc); 12740dfc REPLICATE-EDGE-DEFAULT; 71bc6f56 ISO 10512 nut (= live's B-rep);
  DIN 6908 washer (= live).
- e5e45de1 + 3f354c8c center point circle's value box opposite the rim click (4 live samples in my tab); the
  committed dimension keeps its usual place (where live puts it after Enter is not recorded). 4b5ac4fe used circle /
  arc centre is construction (live).
- 44180351 sketch edit fuzz (T2) `fuzz::random_sketch_edits_never_panic` (`SKETCH_FUZZ_SEEDS=1..100 SKETCH_FUZZ_STEPS=150
  cargo test -p noshape-sketch --test all fuzz::random_sketch_edits -- --ignored`: clean, 744 s).
- be0dd33e new mate between two free parts: the part live keeps stays (`eval::new_mate_stays`: exact flip → sign rule,
  else the smaller part moves; ties → the negative-Z one), in the mate dialog and assembly_mate (was: the second
  connector's part always stayed). Live runs in my own tab, behaviours "skasm (2026-10-27) follow-up: which part
  moves" (14 + 13 runs). d249b08a the solver holds the unturned part in an exact flip.
- 25dc002f fixed main (RED from psui's 79460041 graphics-menu "Cancel"): coverage entry → history_undo (Ui entries
  are rejected by coverage::no_ui_only_entries). 103ee7cd MidpointOf round-trip test.
- 10-27 07:00: sketch trim pieces Coincident curve to curve (live); exact-flip moving part by the common Z's sign.
- 10-27 06:45: sketch tools as live's REST spec (behaviours "spec: skasm sketch tools"): center point rectangle =
  construction centre point, `ConstraintKind::MidpointOf` of both diagonals (no diagonal line); 3 point circle's 3
  construction points; ellipse Horizontal / Vertical from the major-axis click; corner rectangle Horizontal /
  Perpendicular by click order; midpoint line from the clicked end. Slot, Dimension-tool and BOM specs already matched.
- 10-27 06:xx: assembly sweep, configured-assembly, exploded / named positions and parity/assembly G5, LA43, C25, A6,
  LA14 all rechecked in the GUI; NP2 header 3 px; empty relation dialog's title error; Select default plane popup.
- 10-27 06:00: assembly Section view "Select default plane" popup (Top / Front / Right, Flip plane, ✓ ✕), as
  the Part Studio's; f08016a2 a pending pattern row's badge repeats the dialog title's error.
- cdde1c06 F19 Width mate in any pick order + DOF cache across evaluations, per-group DOF length scale.
- c76cdcf4 assembly least change measured at the bodies' mate connectors (oracle_asm R1 matches live; R1 out of KNOWN;
  R3/C1 now keep rz 0, still KNOWN for live's −157.5°).
- 2d4c73d2 first insert into an empty assembly fitted beside the 300 px Insert dialog (qa5 A1).
- 7dc7aee4 assembly Section view: a clicked face fills Section planes (an instance press had armed a part drag, so the
  click became a selection; `update_capture` now treats the open dialog as busy).
- eb076e34, d1cf1ff7: tests for the secondary-axis and Replicate-nothing-matches texts.
- 8016ded6 committed polygon's grey-boxed Ø readout (live colours) until the next polygon.
- e5567eca SKETCH-DRAG-BIG in the app: the DOF analysis once before a drag (Sketch::refresh_analysis): 42–125 → 13–18 ms
  per step on qa's 1000-entity sketch (dev build, load ~40).
- ac0645bc SKETCH-PASTE: the Transform triad on the copy.
- dcd3cd30 oracle_asm R3 / C1 as live: exactly opposed axial connectors turn over about world Z × w (live's constant);
  KNOWN now holds only M1 (live's own over-constrained case).
- c95ed870 closing Animate mate gives the keyboard back (Alt+C search got no typing).
- a239abb0, 782944e5 sketch polygon side count per 10 px, click commits without a next polygon, a tool session starts
  at 6 sides; circle / polygon Ø readout halfway or outside as live.
- b154b333, 507ce0e5, 57cab72a: test of the assembly error texts against live's (assembly sweep rows checked).
- 4ca39911 assembly fuzz test (T2).
- 3bcb5145 SKETCH-DRAG-BIG: sketch regions' hole search by bounding box (regions 38 → 3.5 ms, regen 47 → 12 ms per
  drag step on 1000 entities; perf test scene sketch_perf::big_shape_sketch_drag_step_parts).
- 6329b168 sketch: polygons as live (seed + circular pattern; Inscribed = edge middle, Circumscribed = vertex; no Ø
  dimension), Point tool on the Origin, paste at the pointer + Transform (SKETCH-PASTE), unsolvable constraint keeps
  the shape; API polygon descriptions.

## Speed targets (PLAN 2.7), current numbers
On vibe3 (tools/tiers/perf.sh: release, the machine to itself, 3 runs; 10-30 evening at 94056b26). Each is a timed
T2/perf test with the target as its gate. (The 10-27 dev-profile numbers on this machine are superseded.)
- Sketch, 11-04 04:29 UTC (vibe3, 3 runs, medians; PLAN 2.7: drag step under a 60 Hz frame, a 200-entity solve < 8 ms):
  speed_target (219 entities) drag step 2.15 ms (solve 0.77, regeneration 1.38), full solve with DOF 0.36 ms: as
  11-03 (two runs of d9d85e08 vary 2.2-3.7 ms: take best of 3). s300 drag a point 4.2 ms (worst 13.5), drag a corner
  5.8 ms; 1000 entities drag 4.2 ms (worst 13.4). The model suite's biggest sketches (ops sketch_open_perf: cf-fix-pcb
  Sketch 3, cf-straight-spline, the screw creator, flange-josh): open, a dimension change, a drag step all under 6 ms.
  The worst are the broken spline fixtures: sk211 (94-point spline) open 9.8 / a dimension 11.8 / drag 2.1 ms; qa's
  fz211 (438 entities, five splines, over defined) after 78462fa1: re-solve 58.8 (62.5), with DOF 75.0 (78.8), a
  dimension 121 (139), drag 14.7 (15.9) ms. Its time: the conflict search (up to 8 full rebuild + solve rounds) and the
  fit spline gradients (probes + basis ~45%); next: re-solve only the components a round's exclusion touches.
- Sketch drag step, ~200 entities (219 entities, 178 constraints; pointer move + solve + the sketch's regeneration):
  11-03 17:31 at d9d85e08 (vibe3, 3 runs): **median 2.2 ms** (solve 0.77, regeneration 1.42), worst 5.0-5.4 ms, always
  step 61 and in the regeneration (the slowest solve 1.1 ms, step 1); target < 8 ms. 10-30 it was 1.37 (solve 0.43,
  regeneration ~0.94), worst 1.64: the solve's +0.34 ms is the drag parity work since 11-02 (dimensioned curves held,
  each step from the drag's start, far geometry kept); the regeneration's +0.5 ms and its step-61 spike are core's
  (asked under Requests to the lead). Full solve with the DOF analysis **0.36 ms**
  (worst 0.38). `tools/tiers/perf.sh -p noshape-scene --test all sketch_perf::speed_target -- --ignored --nocapture
  --test-threads=1`.
- Assembly, 200 instances / 300 mates: drag frame with the scene **median 0.75 ms** in plane (worst 0.91), **1.03 ms**
  off plane (worst 1.19); target 8.33 ms (120 fps). First evaluation 10.7 ms, again 2.8 ms; adding a mate 4.3 ms;
  inserting a pin **2.8 ms** (target ≤ 20 ms). 1000 free pins: drag frame 0.38 ms, insert 1.3 ms.
  `tools/tiers/perf.sh -p noshape-ops --test all assembly_perf:: -- --ignored --nocapture --test-threads=1`.
- Assembly, 11-03 23:02 (vibe3, 661fdabf, one run each; PLAN 2.7: drag 120 fps at 200 instances, insert ≤ 20 ms at
  300 mates): assembly_perf 200 / 300: add a mate 3.5 ms, drag frame 0.29 ms (off plane 1.15), insert 1.4 ms; 1000
  free pins: frame 0.37 ms, insert 2.4 ms. big_assembly_perf (open first evaluation / evaluate again / regenerate /
  add a mate / drag frame / insert): a200 (378 mates) 37 / 4.9 / 24 / 15 / 0.67 / 5.0 ms; a200-live 36 / 5.2 / 31 /
  16 / 0.54 / 4.7; a1000 (2380 mates) 79 / 22 / 87 / 38 / 4.2 (240 fps) / 22.4; a1000-live 75 / 16 / 71 / 29 / 3.0 /
  16. Every PLAN target met at its size; no regression against 11-02's table (a1000 regenerate 403 → 87). a1000's
  insert (22 ms) is a whole evaluation: on vibe5, prepare 8.5 (instances 3.7, connectors / mates 4.2), solve 5.6,
  occurrences 0.8: spread, no hotspot; next if wanted: keep the prepared mates across an insert of a free instance.
- Live (behaviours "speed: skasm sketch and assembly", request 1501; server-solved, one request in flight): sketch
  drag ≈ 400 ms a step at 188 entities (≈ 310 ms at 20) → ours ≈ 4–5 ms (dev build), ~80× faster; adding a
  dimension ≈ 2.2 s and a Coincident ≈ 1.7 s of server solve → ours ≈ 1 ms; assembly drag ≈ 1.2 s a step at 200
  instances → ours 1.5–6 ms; insert 1.3–2.2 s to the assembly data → ours 6–12 ms.
- Next for speed: the sketch step's regeneration (3.7 of 5.2 ms in the dev build; JSON serialization in the regen
  path is the largest single item: core's code).

## Sheet metal (since 10-29 19:40)
- **Std route is the default** (10-29): the built-in sheet metal features run std's own FeatureScript through the host
  (`model-core/src/regen/std_route.rs`; `NOSHAPE_STD_SHEET_METAL=0` = native; without the FS host registered, a bare
  model-core regen, native too). Tests that use sheet metal call `noshape_model::custom::register()` in their helpers.
- Fixed to get there: std Jog's `ownExistingImprints` split (split.rs `NO_SPLIT`); FIX on an arc = centre + radius
  and DISTANCE `direction` HORIZONTAL / VERTICAL / MINIMUM in the host's skConstraint (std's tear drop hem); form
  up/down by the side the tools reach past the sheet; the std flat holds only while the part is as the sheet metal
  feature built it (`FlatPattern::built_for`, `body_key`), else the native flattener on std's data (a later Hole's
  hole and counterbore heads); per-vertex Bend relief settings (`Definition::reliefs`); pulled wall sides that come
  out reversed are dropped (Modify joint radius on a corner a later flange shortened); ops' table skips stale parts.
- Table letters (10-30): `Context::sm_births`, the std rebuild's first-sight registry of definition edges (end points
  plus the boxes of the faces beside them) and rolled faces (box). An edge is new when its ends move, a face beside it
  is cut down (the Hem's trim of the plate renews the plate's bends) or gains a wall (a Flange); a face that only
  grows (a Tab merged in) keeps it. New ones: renewed-in-place first, then moved / new, each in definition order.
  Bend / Rip `birth`; the panel sorts joints by it (live 1604, 1614; T2 joint_births_follow_live_letters,
  qa5_letters_follow_live).
- Slanted bend ends (10-30, loft rect → triangle, live 1612): build_part's `skew` ends: where both walls stop on free
  sides (or a rip) at different places, the bend runs on and is cut back by a lofted ruled cutter; the definition-side
  arc lies on the plane of the two sides through the vertex, eased linearly onto a rip's pulled-back side. Edge-joint
  rips pull each wall back clearance / (1 − cos) of the walls' in-plane directions (0.02 at 90°, 0.018071 at 96.1°).
- Cuts across bends (10-30, qa4 S1, live 1617): four FS host fixes made std's sheetMetalAwareBoolean work on a flanged
  part: opThicken of a face thickened its whole body too; INTERSECTION ignored keepTools (std trims its tool by each
  thickened definition face in turn); attributes follow every piece of a split edge (`relocated_pieces`) and are
  re-keyed when their entity is renamed under them (else `sm_attribute`'s equality lookup missed the x = 100 bend).
  Walls with curved free sides (the notch arc) are built from the definition face less a strip per pulled side
  (`pulled_face`, `run_inside` for the pulled sides' exact ends), unified; a free side in line with a rip is pulled
  with it (the wall beside a Hem's end).
- Flat unfold (10-30): `place_from` chose a bend's turn by `dot > 0`, which both turns pass under 45°: the loft's
  33.8° bend stood its walls up out of the flat (area 2.6 % high). Now the nearer turn (T2 a_shallow_flange_unfolds_flat).
- Form library (10-30, live 1616, dom/sm-forms-v4/): `sheetmetal::forms` (model-core): each form a built-in Part Studio
  `library:<id>` (inputs named as live's variables so std's Form fills `thickness`; one hidden `smFormTool` feature per
  tool, then std `tag` FORM; two tools from one feature lost the negative one's attribute in std's instantiation), the
  regeneration's derived provider wrapped (`WithLibrary`). UI: the Select Part Studio panel's Libraries tab
  (select_item.rs `library_sources`, `input_label`). Done: Circle emboss, Circle extrusion, Countersink,
  Slot extrusion, Louver, Bridge lance, Lance (exact at live's measured configurations: NB the crawl's part figures are at each studio's
  currentConfiguration, not its defaults), Slot emboss (no live figures). Circle knockout too: all 9. Pictures: each
  form's Add material. Lance Straight, Slot emboss and Lance's placement checked
  against live 1618. Left: the preview. Flat sketches (10-30 evening): the circle and slot forms' studios have a "Form profile"
  (an smFormTool part SKETCH: the Ø d circle, clearance hole or width slot) as the Tag's flatFormSketch; the host's
  qModifiableEntityFilter keeps sketch bodies in a studio loaded for a derive (`CtxState.loaded`; std derive dropped
  them; everywhere else std's sheet metal needs them not modifiable: custom_features sm3 got 3 extra "parts"), opMergeContexts / opPattern copy sketches
  under op-marker ids (qCreatedBy finds them), moved, with their attributes, hidden (`Context.hidden_sketches`);
  `flat_of` draws the footprint plus the sketch's closed wires (live's Circle emboss flat: r 9.1569 + r 2.5).
  All forms but Lance have their sketch (live 1623 DXFs): non-construction = tear, construction = outline; the flat
  shows only the sketch. Louver placed at defaults: 0.15 mm³ over live's /massproperties, its evVolume pending (1623 (c)). Mate connectors still don't come through the derive (std deletes them; merge has no connectors).
  Copy Flat pattern needs an assembly instance source for a flat body (assembly crate, not mine).
- Open (10-30 morning): (1) (was: table letters, done above). (2) evaluateQuery order generally: live returns faces in
  creation order (rebuilt faces last; request 1608); the host lists a body only one Extrude made in live's order
  (first side, start cap, end cap, other sides: query.rs `creation_order`, which fixed the Convert's Butt Direction 1),
  other bodies in body order. (3) rect→triangle loft: done (request 1612; build_part's
  `skew` ends and rip_offset's edge-joint rule). (4) Flat view: Copy Flat pattern (live pastes a flat part
  instance into an assembly) is left. A bend line's Curve/surface analysis… / Shift+C (the bend's straight 3D edge:
  live analyses the flat's own edge, chip "Edge") and Select other… (Edge of <model>, Face of <feature> × 2, live
  1622) are done (130d51d3); the Form picker is live's layout (22f7b473). Bend lines select by a 5 px screen hit test, draw orange, and have Zoom to fit / Zoom to selection / Align view
  with vertical axis; a right-click anywhere while one is selected shows that menu, as live 1605). An open sketch on a
  face of the flat's part shows that face's box (+6 %) and the sketch's name in the flat view (live 1605 g-4). Closed corner: done (live's regen
  volume 8535.1655548, request 1606; its 8535.0418 was /massproperties).
- Cuts on sheet metal (10-30): Extrude / Revolve / Sweep / Loft adding to or cutting an active sheet metal part run by
  std (`std_route::SHEET_METAL_AWARE`), so the cut goes into the definition and lasts (host @opCreateOutline, planar
  faces; the rebuild cuts each wall's inner loops). Simple Holes on active sheet metal cut through std's booleanBodies
  from the native Hole (hole.rs `cut_sheet_metal`); counterbores / countersinks through std's
  registerSheetMetalBooleanTools from an internal FS feature (custom/sm_cut.rs, host hook `sheet_metal_cut`): the
  rebuild cuts the walls' cuttingToolBodyIds and `flat_of` draws the heads.
- Done 10-30: partial Outer flange (opEdgeChange steps a moved piece of an edge off its collinear neighbours and keeps
  the edges' names; the relief reaches its depth past a moved-in bend edge; request 1599 (a): 6027.5617 / 6204.5617
  exact); SM-FACES passes on std (3211.3274 mm³, 14 faces).
- Speed: see "10-30 evening batch" above (sheet metal model ~300 ms, Hem ~181 ms on vibe3 release after the
  keep_names box test and the glued fuse; was 1321 / 1089 ms).

- Std rebuild naming (10-29): part faces lying on the replaced part's faces keep their names (`keep_names`, several
  pieces: splits), the part its name and colour. Before, every face was new: a Flange dialog couldn't pick a second
  edge once the first previewed (PREVIEW-SELF-PICK guard), and the part changed colour.
- Old documents (10-29, P1 found in the GUI pass): studios saved while sheet metal ran natively reference native face
  names, so by std their Flange / Hem lost their edges ("Select edges to flange.", qa's smf.noshape a bare plate).
  ScopeRule 5: on load an older studio with sheet metal gets `PartStudio::legacy_sheet_metal` and keeps the native
  evaluators (`std_route::LegacySheetMetal`, set per regeneration, nested Derived ones restore it). New studios run
  std. Documents saved by main builds 10-29 21:07–23:50 (std default, still ScopeRule 4) load as native now and lose
  their std-named references; only scratch documents were made in that window as far as I know.

## WIP on agent/skasm
(none after the 19:30 land. Land only with tools/tiers/land.sh, run detached: /root/skasm-scratch/run.sh landsh.log
"tools/tiers/land.sh".)

## 10-31 19:30 (resumed on a new account)
- 15109d5b (SM-CLOSED-BUTT flat) passed its land checks but the final rebase hit the uncommitted Group work; it lands
  together with: **Group holds patterns** (live 1681): a pick on a pattern's copy, in the graphics or the list, takes the
  pattern ("Linear pattern 1" chip, no message; the copies drawn selected); ✓ with only a pattern is valid. Stored as
  `Group::patterns` (model-data), members = `Assembly::group_members` (own instances + the patterns' copies) in the
  solve, connectivity and the same-group error; a group goes with its pattern when nothing else is left in it.
  assembly_group takes a copy the same way. LA55's Near connector confirmed by live 1639.
- The never-checked rows the lead listed at 18:50 were already settled by the 10-31 (4) pass (counts from before it).
- Landed df144507 (Group holds patterns, + 15109d5b) and 4e9b054e (forward edges). GUI :103 checked the Group dialog
  as live 1681 (copy click → "Linear pattern 1" chip, copy drawn selected, ✓ with only the pattern, Edit shows it).
  Then: the open Group dialog highlights its instances' and patterns' rows in the list (live 1681: the pattern row);
  the assembly fuzz makes and deletes groups (seeds 1..60 × 120 clean; 400..480 before it clean).
- 8e85b590 landed (group rows, fuzz). T2 `butt_joint_plate_point_follows_gap_radius_and_thickness`: live 1680's (b) gap
  0.1, (c) R 4, (d) T 1 — the flat's plate cut at P = R + (K T + gap)/√2 exactly, volumes within 0.2 of live's Mass
  properties figures (their HIGH evVolumes are still pending at live). Live request 22:20: which list rows a Group
  dialog highlights (ours: its instances and patterns).
- c7fd2571 landed (1680 test). AssemblyView UI tests on GPUI's test platform (assembly_ui_tests.rs: a document made
  through the agent API, the real view, inert `assembly_hooks::register_for_tests`), first test the Group dialog's
  pattern pick (0.5 s). Add assembly dialog flows there as they are touched.
- **11-01 night (lead: knurl, then the unchecked rows):** the knurl's 16 → 138 s was bool's 2afca924 (declined the
  grooves), fixed by bool e9e0f8bc; not the forward edges. Sheets: the rows with an empty Verified cell re-checked and
  stamped (CLI scripts in skasm-scratch/feat: l17.py, adv2.py, adv.py, c2.py, imp; T2 runs; GUI where noted).
  Found: Thicken 4 (L17) now = live; navigation 1.18's zoom-out stop needs live's plane-size rule (REQUESTS 03:00);
  SM-THICKEN-SKETCH-INFO and SM-MAKE-JOINT-ONE-EDGE (TICKETS, live G34 c2). assembly.md: ten rows had their evidence
  one column late (moved into Verified), LA12's `||` split its row.
- 11-04 01:47 (psui): live 1954 answered the midpoint question: a click **resting** on a sketch line's midpoint selects
  **nothing** (off the midpoint it selects the line): sketch-delete-line / sketch-vertical-constraint / sketch-offset's
  differences are that. In the Part Studio ours now snaps a still dwell (250 ms) on an edge's midpoint to the
  midpoint point (behaviors.rs MIDPOINT_DWELL); the sketch side is yours.
- 11-01 03:00–04:00: landed b6ba4390 (SM-THICKEN-SKETCH-INFO), 42ce4965 (a dimension's menu starts Configure dimension,
  live's toast). GUI-stamped rows: assembly.md LA8/9/16/25/26/29/30/33/34/38/40/41/46/48/50, I13, K10, K28; advanced
  ADV3 / TAB1 rows; sketch 4.33 / 12.9. **Still unverified**: assembly.md K9 / K11 (snap-mode q / Ctrl: in snap mode
  the moving instance doesn't preview at the target here, so q's turn can't be seen; needs a careful run), I14 (snap
  insert with explicit connectors), workflow-assembly SV2 (the base-handle press missed and box-selected: retry),
  navigation 1.18 (live request 03:00, plane size). RUST-SM-CUT-VOLUME filed for bool (qa4_s1 T2 7 mm³ over live on
  the Rust Boolean; passes with NOSHAPE_BOOL_RUST=0).
- 11-01 ~05:00, live answers folded in: 1703 (a dimension's Configure dimension ▸ submenu with several inputs, "angle"
  in the toast, a configured dimension has only Unconfigure dimension with "… removed from <input>"), 1694 (groups have
  Hide / Show like mates, new ones hidden; shown = black row "Group 1"; the edited group's row selected, name bold;
  a new group's pending row bold grey), 1695 (the sheet metal table over both parts = the a5ab5f91 fix). Navigation
  1.18 answered (1701): the planes don't grow, the zoom bounds grow by Mate connector 1's constant-pixel glyph
  (disc 18 px, triad +33 px x / y, +23 px z) — next.
- 11-01 ~07:20: landed d4e4a52f (navigation 1.18: connector glyph extent in the zoom bounds), e85234b8 (snap
  insert click places with a Fastened mate, live 1704). **Builds now run on vibe4 via tools/tiers/rb.sh** (lead):
  `export CARGO_TARGET_DIR=/root/target-skasm` before `rb.sh --get noshape cargo build -p noshape` (else the binary
  goes to the worktree's target/), and the vibe4 binary reads icons from /home/ngyekta/agents/skasm/src/crates/app/assets
  (copied there). Open next: SNAP-INSERT-FACE leftovers (face-centroid target; Part Studio circle-edge connector frame
  vs live, request 07:15), assembly.md K9 / K11 (snap-mode q / Ctrl), SM-MAKE-JOINT-ONE-EDGE, RUST-SM-CUT-VOLUME (bool).
- 11-01 ~08:00: b88b7699 (a snap drag's Ctrl cycles only explicit connectors, live 570; K9 / K11 checked). **The nine
  sheets the lead listed have no unverified row left** (feature-sweep, navigation, sheet-metal, import-edit, assembly,
  sketch, workflow-assembly, advanced, sheet-metal-joints). Open: SNAP-INSERT-FACE leftovers (live 07:15),
  SM-MAKE-JOINT-ONE-EDGE (P3), RUST-SM-CUT-VOLUME (bool).
- 11-01 ~08:40: d318c8dc (Part Studio mate connector at a circular edge's CENTER: Z out through the bounded planar face,
  X the sketch x, live 1708). Still open: SNAP-INSERT-FACE's face-centroid snap target (live 1704: at A the triad sat on
  the face centroid; ours takes the nearest inference point); SM-MAKE-JOINT-ONE-EDGE (the two coincident edges have
  different ids, so the double mapping is inside std's getSMDefinitionEntities over our attributes: probe it with a
  Feature Studio feature printing evaluateQuery sizes); RUST-SM-CUT-VOLUME still fails on main (bool's).
- **End-of-day walk 11-01 03:40, green b6ba4390:** line chain 40 / 25 typed; rectangle boxes (Tab on a typed value
  stays, as live); Revolute via tool search, both picks → HUD ✓ commits and starts Revolute 2 (= live), the pattern
  copy follows its seed; dragging the mated pin keeps it seated. No regressions.
- **SM-TABLE-PART-ORDER (psui's report, 11-01):** e2e `sheet_metal_table_ops` ended in a different table in ~half its
  runs. Once Convert to rip leaves Bend B's wall a part of its own, the model has two parts each with its own
  SheetMetalData, and the ops table (and the app's panel, psui's crate) took the model's "first" part from
  `context.sheet_metal`, a BTreeMap keyed by BodyId, whose ids carry random feature ids: half the runs got Part 2's
  data (only the rip, lettered "Joint A", no Bend A). Now `sheetmetal::model_joints` (model-core) merges a model's parts
  in part-list order (walls / bends offset, a rip between two parts once; `bend_of` maps rows back to each part's flat)
  and `models_of` lists models in part order; ops and the panel use them. The test now checks the whole table after
  every step (old code: 6/10 runs fail; new: 20/20 pass). Live asked whether its table lists both parts' joints
  (REQUESTS 11-01 01:40); the letters already run over the whole model.
- **Forward-oriented edges landed with core's patch** (kernel common.cpp `handed_out`: every edge FORWARD). What sheet
  metal read from the stored orientation, now explicit: (1) `wall_loop` chained a wall's outer loop from its edges' start
  / end, so it ran the face's way only while edges came stored that way: now turned counter-clockwise about the face
  normal (the plate's flat face, so the counterbore head's sections, sat on the wrong side); (2) the host's
  evEdgeTangentLines with a `face`: parameter 0 is the end the edge starts from running round that face (Parasolid's
  coedge; std's getOrderedEdgeVertices pairs vertices with it), decided once at mid-edge; before, only the tangent
  flipped (Flange 2 on the adjacent edge collided: its wall ran past the first flange); (3) flat bend lines run as
  their edge runs round wall a (live's DXF), not the edge's stored way; (4) a form's up / down from its added tools'
  reach (the cut + added reaches tie on a symmetric form, so rounding decided). T1 features_c / e2e sheet metal and all
  36 T2 sheetmetal_std pass with the patch and without it.

## 10-31 evening (after the never-checked rows)
- **Landed:** e7562f23 SKETCH-DEGENERATE-SOLVE (a fillet R6 → R20 that shrinks the next line to a point solves as live:
  Parallel / Perpendicular / point-on-line normalise by max(length, 1 µm); dimension edits may collapse a line,
  `SolveOptions::allow_collapse`, constraint edits keep CON-HV-COLLAPSE's refusal). 69ee2fc6 live 1668: thin loft of
  closed planar profiles = offsets lofted (outer less inner), Delete face whose Heal leaves the faces fails, Offset
  surface past a cylinder's axis fails, crossing Boundary surface profiles fail. 80ed96d6 live 1667 / 1671 / 1672:
  one-sided Body draft at a mid plane (only the pull side, a ledge), Show mates mode as live (no banner / pin, Esc stays,
  click = selection), Insert footer hint, named position toasts close by themselves, a new position is current.
- **Fuzz:** sketch seeds 400..480 × 150 steps clean (673 s); assembly seeds 300..400 × 120 clean (424 s); sketch 1..40
  after the solver change clean.
- **Open:** SM-CLOSED-BUTT (P3): live's flat rule is known (one cubic Bézier per bend end, handles 0.5 / 0.1 × chord, see the ticket), the plate point P isn't (a 3D clearance rule gives ~2.63 vs live 2.650538); a WIP cutter is parked in skasm-scratch/sm-closed-butt-wip.patch; live asked for P at other clearances / radii / thicknesses (REQUESTS 17:00). Thin loft of open / closed planar profiles = live 1668 / 1677 (69ee2fc6, c30d87d8). THIN-LOFT-TRIM-ENDS (P2, core):
  tapered closed lofts 0.15–0.3 % over live (live offsets the sheet along its normal), Trim ends ☐ ends; open profiles
  still use k::thicken. MODAL-HELP-MARK (psui).

## Lead 10-31 (4): never-checked rows (resumed 10:50 on a new account)
- **Landed:** aaa85f6a, 2ce42c21, ba8472f0 (and this handoff).
  - Move face through the far side of a part now fails with live's texts (Offset left an empty 0 mm³ part, Translate an
    inverted 1333 mm³ one, both "Ok"). core's direct.rs, T features_a::move_face_through_the_part_fails.
  - Body draft parted at the top face with the pull up: live's info "The draft has no effect for the given angle.", part
    unchanged (live 1664 (c)); every other case of live's matrix = ours (CLI skasm-scratch/feat/bdraft.py).
  - Flat pattern Export as DXF/DWG: no notice after Export (live 1665 (b)); the checkboxes come back as last exported.
  - Assembly: Alt+C popover and menus over the right strip; the popover footer's "?".
  - **Mate dialog regression (from psui's auto-advance 9f288920 / 720ef464, 10-31 morning):** the full last field keeps
    the focus (live R5), so `awaiting_pick()` stays true; the HUD, the default flip on the 2nd pick, the mate indicator
    and the X / Y / Z letters had all stopped. Now keyed on `MateDialog::connectors_complete()`. Anything else that
    reads "no field takes picks" as "dialog complete" may have the same problem (Part Studio dialogs are psui's).
- **Sheets:** sheet-metal-joints row 5 (T2 butt_joint_after_a_closed_corner_matches_live; SM-CLOSED-BUTT P3, 1.92 mm³
  short: live re-closes both bends against the through wall; REQUESTS 11:40 asks for the end curves). feature-sweep
  failure rows run by CLI (errsweep4/5.py): Pattern Reapply and Enclose texts = live; Draft / Delete / Offset surface /
  Replace / thin Loft / Boundary surface edge cases asked of live (REQUESTS 11:10 (a)–(k)): ours returns Ok for an 80°
  inward draft (a 5-face roof), a cylinder offset inwards past its axis (r 1), a thin loft of 4 × 4 squares (226.67 mm³
  at 1 mm: suspicious), crossing / coincident boundary profiles. assembly.md LA10, LA22, LA23, LA28, LA31, LA35–37,
  LA45, LA47 checked in the GUI. p2-look AL7 fixed (above). navigation 3.7 was already verified.
- **Open live requests (mine):** 10:05 (show mates mode), 11:10 (direct edits / loft / boundary), 11:40 (SM-CLOSED-BUTT
  curves), 12:00 (named position toast), 12:20 (one-sided body draft at a mid plane).

## Lead 10-31 (3): the view cube "Bottom"; the unowned sheets (import-edit, bracket, sheet-metal-joints, undo, document, derived, units, account)
- **n twice / view cube:** the GUI already matched live: Bottom drawn mirrored, X to the left, labels mirrored (GUI :103, ui/nn12.png). Only the CLI's `standard_view` field was null. It now names the view cube face looked at square on (`bottom`), T e2e view_camera_menus.
- **workflow-import-edit:** I1 = live within its bounds: SAT 7582.989, X_T 7583.001, STEP 7582.978 vs 7582.912 ± 4.22 (main CLI). Same-name imports "g25-b (1)", "(2)" = live. I4 / I6 / TAB1 / API1 / API2 point at their fixes.
- **workflow-bracket:**
  - ADV9: covered by T2 bracket_perf (every feature Ok, 67191.3275 / 20 faces, 73262.555 after the edit).
  - REG1: live's dialog. RD1: no part volume in the readout, and the measure cache is cleared on every geometry change.
  - PERF2: faster than live on vibe3 (perf.sh, release): open 26.5 ms, depth edit 27.4 ms (Onshape 77 / 70).
- **workflow-sheet-metal-joints:** SML1, SM4, RIP1, BEND1 / 2, JOG1 and the dialogs are fixed by later passes. The tab volume is exact by construction.
- **workflow-undo:** UNDO1 is fixed. **UNDO3** (live: a drawing note is two undo steps, the first invisible) stays with dx (drawing editor code).
- **workflow-document:** DOC1 IGES and I5 Parasolid headers re-checked by CLI. The Parasolid header has live's schema and names noshape as the application. "B1" prefill = live.
- **workflow-derived:**
  - Rows 6 / 9 / 11 = live ("qa5 derived" (2), (3), (6)); the row menu's only difference is the cloud-only Add comment.
  - Plane readout = live (none). DER4 / 13 / 14, CRASH1 fixed.
  - Live request "skasm (2026-10-31 09:30)": (a) context icon on another part of the same studio, (b) Ctrl+C on a part.
- **workflow-units:** an edited value shows converted, and as typed while focused, = live. Live's Pound units come from its imperial account Preferences, the same mechanism as ours.
- **account.md:** every ❌ / ⏳ row is built now (preferences.md is the current sheet). Only Labs (cloud) is left.
- **Live's derived answer (request 1648):**
  - (a) Every other instance of the context's studio gets the dashed ⇦; ours now too (assembly_props.rs).
  - (b) A part's Ctrl+V does nothing in a Part Studio and inserts it in an Assembly. The DOC3 paste → Derived is removed, and the Copy toast too. psui told.
- **psui's SM4i / SM4k (lead 10-31), model side done; psui told (psui.md):**
  - SM4i: std (the default) Modify joint restyles a rip and turns it into a bend (T2 `modify_joint_restyles_a_rip_and_turns_it_into_a_bend`). The native "already a rip" path is legacy only and was left as is.
  - SM4k: the flat pattern's shape is split along both sides of every bend zone (`split_bend_zones`, flat.rs). The outline loops are untouched. GUI: the zone edges draw.

## Lead 10-31 (2): sheet metal / advanced / booleans / surfaces / p1-pass / analysis / tabs re-checked
- **workflow-sheet-metal:** every row re-checked on main.
  - T2 sheetmetal_std passes 34/34.
  - GUI: SM5 "Up", SM9 2nd Esc cancels, SM11 no tooltip over an open list.
  - Rows carry the status table's evidence.
- **workflow-advanced-part-studio:** every row ✅.
  - GUI: ADV1 the Plane 1 row, ADV3 sweep / helix tooltips with the prefix, ADV4 countersink rows, TAB1 tab switch.
  - CLI: ADV7 thread faces.
- **workflow-booleans:**
  - qa's boolmatrix matches live except a Remove that only touches a part. Fixed bf3312aa: live's "Selected tools and targets do not intersect." info, and the touched part keeps its edges (REMOVE-NO-HIT-INFO).
  - GUI: DEL1 / DEL2 / MENU1 / BOOL4.
  - Open with bool: RUST-UNION-MERGES-DISJOINT-FACES (boolgrid 15 #42 and 38 #12).
- **workflow-surfaces:** SF4 = live; row 12 = live. Boundary surface with one U and one V profile that don't meet now marks U profiles.
- **workflow-p1-pass:** all ✅ except "n twice", which is asked of live.
  - P1-1 / P1-2 header, P1-18 ⚠ row badge: GUI.
  - P2-D2 drawing not out of date after an unrelated import: CLI.
- **workflow-analysis:** AN1–AN4 and rows 5 / 11 / 13–17 ✅ (GUI / CLI).
  - Draft analysis now opens at the bottom right with Entities to check empty, as live.
  - Curve/surface analysis labels now read as live. Knot points / Details are asked of live.
- **workflow-tabs:** all ✅ except row 3 (rename to an existing name), which is asked of live.
- **Live answers folded in (all requests from this batch are answered):**
  - **Thin loft:** Trim ends fails as live with a two-sided wall or three profiles (solid_a.rs, T engine). Live's volumes are in TICKETS THIN-LOFT-TRIM-ENDS. Ours are 18–21 % short. That is core's thicken, now P2.
  - **Curve/surface analysis:** as live (fresh defaults, Knot points, violet / red U / blue V control grids, Details hover table). Analysis row 18 ✅.
  - **Tabs row 3:** duplicate names are allowed, = live.
  - **n twice:** toggles normal ↔ the plane's back with Y kept up, = live (CLI view_camera ×4). The view cube label on the back side reads no standard view where live says "Bottom": cosmetic, not filed.
- **Stale old pass rows in the seven sheets:** the ✗ / ? cells whose fix was verified in a later row or ticket now carry "→ now ✅" with the reference (SPLIT1, BOOL1b / 3 / 4 / 4b, FILL-MERGE-WITH-ALL, Keep tools auto-on, Flange / Hem labels (behaviours 5831 / 5836), P1-8 / P1-9 (columns were swapped), P2-D1, DOC6, TABS1).
- **Only open ✗ left in these sheets:** booleans 141 / 142 / 144, bool's Rust / OCCT union cases (OCCT-UNION-OFFSET-CYL, RUST-UNION-MERGES-DISJOINT-FACES).
## Own areas, lead 10-31: workflow-assembly / navigation / workflow-sketch-tools
- **workflow-assembly.md: every row ✅.**
  - A9b re-checked by CLI. Edge directions now follow live in the assembly and in the Part Studio Part pattern: (a) +X, (b) −X, (c) −Z.
  - SV3, the coplanar section cap, matches live in the GUI.
  - The rest point at their fixes.
- **navigation.md: all ✅ except 2.9** (macOS only; needs a Mac).
  - 3.3 / 3.9: new T `step_rotation_is_linear_and_view_animations_smootherstep`.
  - 7.11 is n/a (mobile apps).
- **workflow-sketch-tools.md: all ✅.** The sketch tool search matches live by CLI.
- **sketch.md: all ✅.** 14.41 SKETCH-VDIM-SIDE-ARROWS, corner Coincident glyphs and the line highlight colours checked in the GUI.
- **assembly.md: standard content settled against live's dumps.**
  - All 333 components and their size lists are there, including failing sizes. All 2919 default Length lists match (skasm-scratch/sc/cmp3.py; compare.py over-reports).
  - LA54: the #8 Type VI mouth fillet builds (T `flat_countersunk_type_vi_mouth_fillet`).
  - T11: the assembly toolbar order matches live.
  - LA55's NAS Near connector is asked of live: REQUESTS "skasm (2026-10-31 04:10)".
- **workflow-configured-assembly and workflow-undo rows settled.**
  - Tab ops aren't undoable, as live (CLI).
  - The app clears undo / redo on reopen; the CLI keeps them on purpose.
  - UNDO3 (a drawing note takes two undo steps in live) goes to dx.
- GUI tip: a Line's value box exists only after the segment's second click (click, click, then type 6 Enter), as qa's flow. Typing after the first click does nothing, and that isn't a display problem.

## Part Studio feature parity (lead 10-30 21:00), 10-31
- workflow-feature-sweep.md: 136 of 141 main rows ✅ (errors, dialogs, std-routed features; Fill / Decal now run their
  editing logic: FILL-MERGE-WITH-ALL, 333f6a69). Left:
  - Loft 8 ◐: a thin loft's Trim ends is ticketed to core as THIN-LOFT-TRIM-ENDS. Our thicken of a creased sheet already
    self-intersects. My extension attempt is parked in /root/skasm-scratch/thinloft-trim.patch.
  - Loft 8 ◐ also: Show isocurves, drawn by no feature yet. Waiting for the live picture (REQUESTS "skasm (2026-10-31 03:40)" (e)).
  - Draft 10 ✅: our sides come from the geometry, so std's hint faces aren't needed.
  - Body draft 7: no live case.
  - Thicken 4: L17 join, core's.
- workflow-advanced-part-studio.md: every main-table row ✅ except 1.7 (a click on the circle's centre: point or
  region?), live request "skasm (2026-10-31 03:10)".
  - ADV2 withdrawn: live's evVolume HIGH 5927.754323 = ours; 5927.728 was /massproperties.
  - HOLE-MISS-MSG withdrawn: live auto-flips a bottom-face hole too.
  - ADV12: live's row is the whole callout.
- Later 10-31, other sheets re-checked against live answers / main CLI and marked:
  - surfaces SF1 / SF2 / SF5 / SF6, Split naming;
  - booleans NAME2 / COPY1;
  - core-workflow 3.5 ✅ / 3.6 ◐ (G46 shell 1 mm +1.19 mm³ → core);
  - p1-pass P1-6 / P1-16;
  - bracket ADV9;
  - derived 7 / 10 / 15 / 18 / 19;
  - import-edit I3;
  - assembly K27 / D21.
  PATTERN-REAPPLY-CUT-ONLY closed (live = ours). Landed SKETCH-DIM-CURVE-PAIR-PREVIEW (640f0c7c).
- Live answered 10-31: advanced 1.7 (centre click = point, region off it) and the search ranking ("Fill" lists Fillet first, Enter opens Fillet): both = ours.
- Live requests open:
  - "03:40": thin loft + the Show isocurves picture. Show isocurves is done from the help's colour (#d403f9) and pictures; compare with live's (e) when it's answered.
  - "04:50": part colours after Split / Mirror / pattern, SF4.
- Sketch: SKETCH-DEGENERATE-SOLVE (P3). Live solves a fillet R6 → R20 on a 20 × 10 rectangle with the top line shrunk to a
  point; ours stalls at 4e-10. Needs degenerate-line equations or a revised `collapsed_lines` rule.

## 10-30 evening batch (lead 16:55: Copy Flat pattern, Form ▾ pictures, perf.sh figures, then the rows left)
- Landed: Copy Flat pattern (flat body ids `noshape_model::sheetmetal::flat_body_id`; the assembly evaluates such a
  Part instance to the flat view's solid, "Flat pattern of <part>"; T1 a_flat_pattern_instance_is_the_flat; GUI: pasted
  into Assembly 1 as live), OsSelect pictures (`set_pictures`; Form ▾ rows 70 × 40, psui.md line), the partial cylinder
  Radius readout (MEASURE-PARTIAL-CYL-RADIUS), a user form studio's flat sketch (T1), the rebuild speed-up (keep_names
  box test, glued wall/bend fuse: the Hem's host rebuild 2.4 s → 0.47 s dev build), no comb on a straight curve.
- Louver settled: live's evVolume HIGH 19611.187053 = ours (its /massproperties was 0.15 low); T2 within 1e-4 for all three.
- workflow-sheet-metal.md: every row ✅. workflow-drawing-sheet-metal.md re-checked (DSM2 / DSM3 ✅). The assembly /
  configured-assembly / sketch docs' open-looking rows are all fixed in later passes (A7, A10, A19, CA4–6, D17, D18,
  C17 / ASM-PATTERN-SUBASSEMBLY verified fd036a5c).
- Speed (vibe3, release, perf.sh at 7f7364d3, `regen_profile::sheet_metal_profile`): the sheet metal model (200 × 150
  plate, 4 flanges, hem) **~300 ms** a regeneration (was 1321), **Hem ~181 ms** (was 1089), **Flange ~105 ms** (was
  ~225); cold = warm (std's module load is cheap in release: my "first-run load" explanation was wrong; the startup
  prewarm of the sheet metal modules I added is at most a small help). The full `regen_profile` run that still showed
  the Hem at ~1.1 s "at a88e8c29" most likely built stale sources (see the perf.sh request below): locally the same
  dev build gives the Hem 465 ms alone and 472–528 ms after the big fixtures, so no fixture effect.

## 11-01 morning: SNAP-INSERT-FACE landed b311fa26; the whole-surface audit (user 11-01)
docs/parity/audit-sketch-assembly.md: every live surface of sketch / assembly / sheet metal against ours (14 surfaces,
9 gaps, 7 fixed in one commit: tooltips, the top row's fix-within texts). Tools: /root/skasm-scratch/audit/extract.py
<dump> lists a dump's labels missing from our sources. Waiting on live: REQUESTS "sketch tool options whole dump"
(then ask the exploded-views / named-positions menus per state for G6). Next: the sketch tool options once answered,
a UI test pinning the assembly menus to live's dumps, G7 (vendor input clear-button tooltip).
11-01 later: audit 18 surfaces, 16 gaps, 9 fixed. Landed 1183f939 (tooltips); next commit: the **Flow** sketch constraint
(G12, P1, live 1716: tangent + G2 + equal dκ/ds; sketch equations FlowSide / FlowNum, Nurbs::eval_ders3), the BOM
excluded-row tooltip, assembly-ui UI test the_instance_and_top_row_menus_are_lives. Open in order: G16 (Curvature/Flow
from a far start with an arc don't converge; live moves the arc), G11 Insert DXF dialog, G13 Insert image Libraries,
G14 Constraint manager types / In context, G6 (live request posted 10:00), G15, G7. Flow isn't in Preferences ›
Shortcut toolbars (SKETCH_PREFS_LIST, from an older live dump): check when live's list is re-dumped.

## 11-01 midday: audit 18 surfaces, 18 gaps, 17 fixed (docs/parity/audit-sketch-assembly.md)
Landed: 660bd350 Flow constraint, ec909181 G2/G3 residual scaling (G16), 67cb2d16 Constraint manager / Profile
inspector / no Text option box. This commit: G6 inactive exploded-view menu (Activate / Reset starting position /
Duplicate), G18 no fix icon on parts inside subassemblies, G11 Insert DXF or DWG and G13 Insert image as live's
select-item dialog (ReferenceKind::Drawing2d; SelectItemPanel gained `ok` (✓) and `title`). Open: G7 (vendor input's
clear-button tooltip), G13 Libraries tab (no image library), Flow glyph position, "In context" constraint mode.
Landing now queues (land.sh returns QUEUED; `land.sh --status`); while iterating run single tests only.
Later 11-01: queued 17a951a9 (Flow glyph two-thirds along), f9137d7b (G7 Clear search, vendor input), 3be177d6
(Constraint manager In context mode). Audit: 18 surfaces, 18 gaps, 18 fixed (G13 Libraries open). Waiting on live
request "remaining assembly right-click menus" (REQUESTS 12:30): connector / relation / pattern / mirror / replicate
rows, mate folders, graphics mate indicators, nested rows, empty list space. Then: whether live's Customize shortcuts
and Shortcut toolbars lists now include Flow.
11-01 afternoon: live 1723 (remaining assembly menus) done: G20-G25, G27 fixed and queued (f363df06, 27efdc47).
Audit now 19 surfaces, 28 gaps, 26 fixed. Open, in order: G26 nested instance rows' menu (needs occurrence-level
hide / isolate / fix in the model: Instance has only `nested` placements), G28 a menu for several selected mates
(needs multi-select of mates: `selected_mate` is one id), G13 Insert image's Libraries tab (no image library).
Later: G27 (dynamic suppression on patterns / relations / connectors) and G28 (several mates, Ctrl+click) fixed too;
audit 19 surfaces, 28 gaps, 27 fixed; G26 planned in the audit doc (paths for hide / isolate). SM-MAKE-JOINT-ONE-EDGE:
two FS probes, see the ticket (each definition entity gets two association attributes). Live request "Preferences
shortcut lists" posted 12:05 (does Flow appear there).

## 11-01 afternoon (user: G26, G13, SM-MAKE-JOINT, keep auditing)
Done and queued: G26 per-occurrence state (Assembly::occurrences; isolate / transparent as occurrence paths in
scene, picking and ops; nested row menu; agent API paths "Sub <1>/Part 1 <1>"), G29 Flow in the Preferences lists,
G13 Insert image Libraries (our generated environment maps), SM-MAKE-JOINT-ONE-EDGE (root cause: two models' parts
named their fresh faces alike; a part whose names are taken now gets its own). Audit: 25 surfaces, 30 gaps, 29 fixed.
G30 Display states fixed (25f9e103 queued). Audit 26 surfaces, 31 gaps, 30 fixed (G31 variance: request to the
lead). a409fa87 failed land (registry_matches_onshape_lists counted 54 sketch shortcuts; fixed in 1b7767e2, which
re-queues everything after it). Waiting: live request 13:45
(assembly Mass and section properties panel whole dump). Not done in G26: Move to new subassembly from a nested row.

## 11-01 late afternoon (user: G26 remainder, then the document-level audit)
- G26 remainder done: a nested row's Move to new subassembly (6a810b33). All of G26 is fixed.
- New audit area: the document-level surfaces, in docs/parity/audit-document.md. 19 surfaces, 8 gaps, 7 fixed. Queued as 3aa350f6, which carries the whole stack.
  - D3: the version window's ☰ menu (Copy version…, Version properties…).
  - D10: ☰ › Workspace properties… opens the metadata modal.
  - D7: the Documents search header and empty text.
  - D8 (P1): part / tab search results get a row each. Each workspace keeps an index of its parts, written with the thumbnail (`app-core/search_index.rs`).
  - D6: Documents › Versions and history (graph, Show changes…, tooltip).
  - D9 and D11: tooltips.
- Landed 64023b00 (16:43): the whole stack (G26, G13, G29, G30, SM-MAKE-JOINT, the document audit D2-D15).
- For dx: your queued drawing_behind (a drawing pinned to an older version of this document) and my D12 put the same out-of-date icon on tabs in workspace.rs's tab bar; keep one icon shown when either holds (`self.behind.contains(&id) || drawing_behind(...)`).
- D2 fixed later with ops' `drawing::old_state`, and so was D15 (the Workspace protection notice).
- Later: D12 tab out-of-date icon; D13 the search box takes the query as text (`type:part name:pvz`). Audit at 25 surfaces, 15 gaps, 15 fixed (live 1738 answered: D16 Tab › Properties… per kind, D17 Document details…, D18 the copy dialogs; landed 61ef991d 17:25). The three P3s left after it are done too (Part Studio Properties card, Create version's drawing links, the Documents panel's Search history ▾).

## Solver fuzz against live (user 11-02 09:40): counts
Cases, generators and live's answers are T2 tests: sketches `-p noshape-sketch --test all live_fuzz:: -- --ignored`
(fixtures/live_fuzz/sketch-N.json: ready-to-post BTMSketch JSON + ours; sketch-N.live.json: live's answers),
assemblies `-p noshape-model --test all oracle_asm::asm_fuzz -- --ignored` (fixtures/live_fuzz/asm-N.json in the
fs-oracle-asm vocabulary, mates added one at a time as live does; asm-N.live.jsonl: live's lines);
`oracle_asm::asm_fuzz_trace` (FUZZ_CASE=<seed>) prints one case mate by mate.
| batch | cases | sent to live | answered | match | differences fixed |
|---|---|---|---|---|---|
| sketch 1 (lines, arcs, circles; 11 drags) | 20 | REQUESTS 09:45 | 20 + drags + curve colours | solvability 19 → 20; positions 0–1 (least change) | 1: a redundant dimension |
| least-change probes 1 | 14 | REQUESTS 11:30 | 14 | 4 → 14 | the least-change rule |
| least-change probes 2 | 10 | REQUESTS 12:15 | 10 | 0 → 10 | the least-change rule |
| asm 1 (BLOCK / PLATE / PIN, 1–4 mates) | 20 | REQUESTS 10:05 | 20 | 15 → 20 | perpendicular start; Slider pivot; "not consistent" rule; exact flip turns the free part |
| sketch probes 3 (rectangles) | 10 | REQUESTS 15:10 | 10 | 10 | – |
| sketch probes 4 (rectangle + line) | 8 | REQUESTS 1780 | 8 | 5 → 8 | follow check, order |
| sketch 3 (40, splines / conics / angles) | 40 | REQUESTS 1777 | 40 | solvability 40/40; positions open | – |
| asm 2 (3–5 instances, 99 mates) | 30 | REQUESTS 15:40 | – | – | – |
| asm probes (1776: a1–a6, b1–b5) | 11 | REQUESTS 14:00 | 11 | 8/8 encoded | – |
| sketch 2 (+ fit splines, conics, angles) | 20 | REQUESTS 10:40 | 10 (10 spline cases refused: our spline JSON form, live reposts) | solvability 10/10 | – |
Fixed before live answered: an axial mate whose connectors start exactly perpendicular (a part inserted square to its
mate) could solve reversed: the residual is as flat both ways, the orientation pass only turned parts more than 90°
off. The old code accepted the reversed pose as OK; the 11-02 conflict rule then flagged it. Now the moving part is
turned the shortest way onto the alignment first (T1 a_perpendicular_start_ends_aligned); asm batch 1's mates in error
went 9 → 5 (the rest are deliberate conflicts).
Sketch batch 1 against live (11-02 11:20): solvability (solved vs "Sketch could not be solved.") 19/20 → 20/20 after
fixing s7: **a driving dimension the rest already fixes over-defines the sketch** (a radius dimensioned twice at the
same value), where redundant relations (a second Perpendicular, an Equal twice) stay fine; ours called it "redundant"
and solved (constraints_more updated). Live, like ours, solves the rest of an over-defined sketch (its "could not be
solved" sketches still moved, up to 22 mm; only 3 kept the posted positions); tried and reverted keeping the geometry.
Positions: 1/20 exact. Live keeps well-tied geometry exactly where it was and moves free ends (a dimensioned line's
free end, the lone line an Equal ties to a rectangle), where ours spreads every change by a weighted minimum norm
(sum of squared moves: live 3153, ours 1270 over 6 cases). Weighting by constraint counts got 3/11 at best, so not
that; 14 minimal probes sent (REQUESTS 11:30) to pin the rule before changing the solver. live_matches fails on
solvability only and prints position differences until then.
Least-change probes (sketch-probe-1, live 11-02 10:04; 4/14 match: the four concentric pairs): live behaves as if
a line were (start point, direction, length) and nothing is split between entities:
- a length change moves the END only (p1 lone line, p2 horizontal, p4 an L's second line); when the end is tied and
  the start free, the START moves (p10 line, tangent arc, line: the arc and the other line stay exactly);
- what hangs on a moved end is carried rigidly (p3: the L's second line translates whole; p9: a rectangle's right side
  moves, its left stays);
- Parallel turns the second line about its start, whatever the argument order (p11, p12); Equal makes the 20 mm line
  10 mm, whatever the order (p13, p14); concentric: the second circle's center moves onto the first's (p5–p8, = ours).
Ours (weighted minimum norm over point coordinates) splits each change (p1: both ends 2.5 mm). Minimum norm in
(start, angle, length) gets p1, p2, p4 but still splits p3 (37.5 < live's 50), so live isn't a minimum norm at all:
it reads as a constructive solve (keep what is tied, move what dangles, carry rigid pieces), like the assembly tree
placement. That's the next solver change (it also governs the app's dimension edits: dimension_edit_options only
special-cases an arc's radius, so editing a line's length moves both its ends today, live moves the end).
Probes 2 (live 10:10, 10 cases, 1 match: q9 concentric) separate the readings: a lone line keeps its endpoint with
the SMALLER x whatever way it was drawn (q1 (100,50)→(120,50) keeps 100; q2 (20,0)→(0,0) keeps the end at 0, its start
goes to 15; q3 (−20,0)→(0,0) keeps −20, the end at 0 moves); Equal shrinks the longer line to the shorter in either
creation order (q5, q6); Parallel turns the line at the larger angle to the smaller, about its lower start (q7; q8 5° /
10° → both 5°); concentric moves the circle at larger coordinates (q9). Structure first: a dimensioned line whose end is
tied to an arc moves its free start (p10), what hangs on a moved end is carried rigidly (p3, p9, q4, q10).
Design for the solver change (next): a constructive pass like the assembly tree placement: entities ordered by how
constrained they are (ties: the "smaller" first: lower point, shorter, smaller angle), each solved alone against the
placed ones in its own (lower endpoint, angle, length) terms with the least change there, then every constraint
checked; anything unheld falls back to today's weighted minimum norm. Probes 1+2 (24 cases) and batch 1 are its tests.
**Done (11-02 11:00, constructive.rs):** a regeneration's solve and a dimension edit (SolveOptions::constructive,
default off: the tools rely on the solve to pull new geometry onto its inferences, live places it there exactly) first
place each component whose constraints don't hold (Sketch::unheld_constraints: one evaluation, plus coincident points
/ concentric centers apart, which the solver aliases): the next entity is one with a constraint to placed geometry
that doesn't hold; one hanging on it alone follows rigidly (carried onto the shared point), tied neighbours are held;
its size (length / radius) is kept when it can be; a relation that doesn't hold keeps its smaller member as is; an
entity that can't close a loop alone goes with its neighbours (the change shared within that group); kept only when
the regular solve then finds everything held where it was put, else today's weighted minimum norm. Probes 4/24 →
24/24 (all of live's answers); batch 1: positions now match in s3 and s12, the solved s1, s5, s6, s8, s10, s11, s14,
s17 still differ (loops, tangent chains: next, case by case); onshape_ux's "length edit moves both ends by half"
(never checked against live) now moves the far end as live. S300 timings unchanged on vibe3.
Batch 1/2 case work (11-02 11:30): positions now match live in s1, s3, s10, s12 (batch 1) and s106, s116 (batch 2);
s8 is 0.024 mm off (a vertical line's free end). Rules added from them: only joining constraints (shared points,
tangency, point on curve, concentric) hold neighbours, relations to unplaced geometry (Equal, Parallel…) wait for it
(s10); a relation keeps its member with more tied points before the size / angle / position key (s1: a rectangle side
kept, the lone line with a free end lengthened); a broken relation's kept member is settled before single dimensions
(s8: the dimensioned circle of a concentric pair moves onto the other); conics / splines are placed too, at their
lowest point (s116). Left among the solved: s5, s6, s11, s14, s17, s102, s104, s115 (loops / tangent chains), the
curve colours (live shows some lines black that ours calls under defined: s10 l1, s116 l2), the drags.
11-02 12:30: s5 matches too (a line placed alone keeps its length and direction first: a side carried by a distance
translates). Live's curve colours "fully" on dimensioned lines in an under-defined sketch (s5, s10, s116) look like the
black dimension label at the sampled midpoint; asked live to re-sample. Open, with what they show:
- s104 (a rectangle's diagonal dimensioned): live = minimum norm with the lower-left corner pinned (width and height
  grow in proportion); ours keeps the whole "kept" side. Suggests the model is "pin the smaller anchor of each change,
  then least change in line terms (start, direction, length)" rather than unit-by-unit placement;
- s115 (a rectangle's bottom shrunk, right side grown): live kept the TOP-RIGHT corner; probes 3 (REQUESTS 15:10,
  r1–r10 rectangles) asked to separate the rule;
- s17 (slot, the arc's chord dimensioned): live shrinks that arc about its center and shortens both lines at the far
  end (the other arc 1.309 mm further in); not derived yet;
- drags (s1, s3, s12, batch 2's 7): live keeps dimensioned geometry and changes free sizes (s3: l3 with its length
  stays, the arc's radius and l1's length change); ours drags by weighted minimum norm. Needs the drag routed through
  the constructive pass with backtracking (an entity revisited with less of its shape held when a later one can't
  be placed), and a cheap path for the editor's drag steps.
UI drags (11 in batch 1) compare ours dragged to where live's pointer ended (live lands within 0.2 mm): s12's differs
the same way (what follows the dragged point).
Assembly batch 1 against live (11-02 12:00): 15/20 match (statuses, messages, transforms to 1e-3 mm / 1e-6;
live's tooltips carry "<mate> has error: " and both solvers stop near 1e-7, so the first comparison's 8/20 was
mostly that). Open, as KNOWN in asm_fuzz_live_matches: f1 / f7 a conflicting Fastened reads "Mate overdefines the
assembly." in live where ours (1764 (5)'s rule: a Fastened that failed before the solve) says "not consistent"; the
orientation-holds refinement didn't separate them (one live data point for "not consistent"): needs a probe. f8 / f12:
a Slider's free value after a large reorientation lands 44 / 47 / 33 mm further along its axis in live (ours keeps the
connector's start position along the axis): live measures that least change about another pivot. f16: live leaves a
Parallel of the conflicting loop OK.
Assembly probes (live 1776, 11-02 11:20) settled two rules, both now ours (T2 oracle_asm::asm_probes_match_live, 8
probes; asm batch 1 15 → 19/20, f16 left): (a) a Fastened that can't hold reads "Mate is not consistent." only when
the failing mates around it span three rigid pieces or more (bodies a failing Fastened joins count as one, ground as
one: a4 / 1764 (5), a chain of Planars back to ground); otherwise every mate in the conflict "overdefines" (a1 a second
mate on the pair, a6 through a fastened intermediate, fuzz f1 / f7). (b) A Slider started perpendicular turns the part
about its connector's foot on the other connector's axis line, then slides it onto the axis (b1–b5: the slide value is
the start position along the axis less the connector's drop onto it); the Slider joins the orientation pass for that
(its residual holds the whole turn, so it never needed it otherwise). A Cylindrical keeps turning about its connector
(f2 / f3 / f4 / f9 match that way; the foot there broke them).
f16 (11-02 11:50): from D's side, as the lead asked: after Parallel 1 ours already matched live (C flipped onto B); at
Parallel 2 (D onto C, an exact half-turn with neither fixed) the R3 rule turned C, breaking it off Parallel 1; live
turned D, the part with no other mates. Now in an exact flip the part held by other mates stays and the free one
turns; between two free (or two held) parts the R3 rule as before. asm batch 1 20/20, oracle unchanged.
Probes 3 (rectangles, live 11:25): 10/10 already: a lone rectangle keeps its lower-left corner whatever is
dimensioned (r9 / r10 = s115's rectangle alone). So s115's top-right corner comes from the Perpendicular tying its
left side to the dimensioned chain line l1: geometry related to changing geometry gives way. One case; left open.
Live's batch-2 colour correction (1778): every "fully" was a dimension arrow / label artifact; they are blue as ours.
Next batches: splines / conics / angles (once live confirms their REST form), assemblies with drags and patterns.

11-02 12:00–13:30 (constructive.rs, from batch 1/2 cases, probes 4 and batch 3; summed position error over the solved
non-drag cases printed per case by live_matches, `one_case` with FUZZ_SEED / FUZZ_PROBE prints one): batches 1+2
435 → 388 mm (s8 exact; s11's triangle, s14's slot and arc chain, s104's rectangle and arc exact), all three batches
1855 → 1829 mm, probes 1–4 42/42 (probes 4 were 5/8), batch 3 solvability 40/40. Rules added: an arc placed alone
keeps its end directions; a loop the change can't pass pins the change's lower point and least-changes the rest
(a rectangle's diagonal scales it about the lower-left, s104); a distance between one curve's own ends (through shared
points) is that curve's size (s17); a relation member whose own H / V / dimension fixes the related value stays (s8);
a relation's keep waits for a chain of its kind to a dimension (s11), keeps only the shortest / smallest angle in
[0°, 180°) of its class (s14) and only a line agreeing with its Parallel / Perpendicular class; a released neighbour
must be able to follow (stretch along itself, or be carried across by neighbours that stretch; probe t1, s5, s8);
units ordered by pending, then joining constraints, then the lower one (t4); a line's least change measured from
before it was carried; sizes / directions kept are as the pass started (corner rectangles share points: the land
of 963fae85 failed e2e::configurations on that, fixed with T1 onshape_ux::corner_rectangle_width_edit_keeps_its_height).
Tried and dropped: keeping the other member when the relation's choice can't stay (s226 −62 mm but broke s1, exact).
Open, biggest first: s215 (331 mm), s6 (170), s102 (162), s236 (114), s226 (120), s218 (76), s209 (71); s17 live
scaled the whole slot about a2's center (a4 moved 1.309 mm in; no rule yet, probe it); s104's triangle turned about
the intersection of l9 with l3 (the Perpendicular's lines; one case, probe it); s11's quad kept the LONGER of an
Equal pair (l5) where its ends are both tied. Probes 5 next: Perpendicular pivot, slot scaling, Equal between tied lines.
11-02 13:00–13:40: probes 5 answered (10/10 now; probes 1–5 52/52): a Perpendicular turn pivots about the two lines'
intersection; a line moved at its end keeps its start and turns (one free in direction can always follow; u8 / s8);
Equal keeps the member whose far end lies further left (`equal_key`: lone lines the longer shrinks, a quad the
shorter grows); an arc with a new radius keeps its end on a held neighbour with its own dimension, else the lower end
(`lower_shared`); an arc's chord dimension scales a free component about the arc's centre (`scale_for_chord`).
Batches 1–3 summed error 1829 → 1700 mm (s17, s214, s223, s234 exact). Live 1775: a dimension typed in the EDITOR
grows a lone line about its midpoint (dimension_edit_options no longer constructive; the regeneration with one new
value still is: model-core regen/features/sketch.rs). Asked live: the same edit on a corner rectangle.
Assembly batch 2 answered: statuses / texts 89/89, transforms 27 → 48/50 after f43 (a part > 90° off an axial
mate turns the shortest way, not over about its X). Known: f40 (a Slider 67° off: live 31.7 mm further along; the
foot pivot gives 43.9), f50 (a Revolute in conflict with a Cylindrical still slid the plate along the axis); asked
live for asm probes 2. Tried and dropped (net worse): y-first "lower" points (s215 −183 mm but s1 broke), keeping the
Distance member at the lower point, releasing every moved unit when a loop can't close (s6 170 → 403).
Open, biggest: s215 (331: live moved the whole triangle 30 mm, kept the slot's bottom), s6 (170: the constructive
pass fails at the last side, l9's Equal length set before its partner settled), s226 (120), s236 (116), s102 (107).
13:40: landed the axis key (lines related by Parallel / Perpendicular: the one nearer an axis stays, ties the smaller
angle; s102 −28 mm; batches 1–3 1666 mm) and drags holding dimensioned curves (s3's drag exact; T2 drags now step 25
times as live's UI). Sent to live: probes 6 (w1–w10: a distance between two separate loops, which one moves: s226 /
s236 / s215 disagree), drag probes 7 (d1–d8, UI: s1 shows live translating a dragged rectangle whole, the other loop
untouched; our point-space least norm deforms it: the drag wants the shape-keeping placement, pending d1–d8), sketch
batch 4 (s301–s340, everyday profiles regenerated with new values), asm probes 2 (f40 slider, f50 conflict), the
corner-rectangle editor edit. T2 tests: live_fuzz::drag_probe_matches, batch 4 in live_matches once answered.
13:40–14:00 (all landed): probes 6 (10/10): a distance between two separate loops keeps the loop with more vertices
(`loop_points`: curve ends, a circle one), between equal ones the one at the smaller coordinate along it; the other
moves whole (`shift_loops_for_distances`, at the start and again once the kept loop settled), or rigidly onto several
relations to the kept loop (`place_loop_rigidly`: spokes from two vertices; s215 241 → 40 mm). Batches 1–3 now
1266 mm (from 1829 this morning). Drag probes 7: 8/8 (live confirms ours: undimensioned sizes give way, dimensioned
pieces translate). Live 1785: a length / distance typed in the EDITOR scales the free geometry uniformly about its
centre or its Origin point (`Sketch::scale_for_edit`, called by sketch_mode before the edit's solve; not radii:
SK5). Assembly: Slider = one turn about a point of the slide axis (probes 1786 sa1–sa6, f40 matches); an axial mate
opposed to the part's other axial mates still moves the part where its flipped self would (cb1, f50's B; C's free
Ball 2e-6 off: f50 stays KNOWN). Asm batches 1+2: 49/50.
Open: s6 (170: the pass fails at the last side, see above), s236 (93), s226 (58), s102 (79), s218 (90: a chain with
two distances to a merged loop that live translates, ours turns slightly; the direction-hold tweak didn't reach it),
batch 4 pending.
14:00–14:15: batch 4 (everyday profiles, s301–s340) answered: positions 14/40 at first, now 25/40 (24 exact + s332
curve colour only; b4338a57's message says "14 -> 24": counted before the hub rule); 2522 → 1662 mm. Rules from it:
a relation's keep decided by that relation alone (`kept_first_in`: slot centre distances), a line with its own length
can't stretch to follow (L-brackets), of tied candidates one that can be carried whole first (`can_keep_shape`), of
two equal loops the one more tied to other loops stays (bolt circles). Batches 1–3: 1266 mm.
NEXT (biggest left, the filleted rectangles s319 / s321 / s324 / s325, ~260 mm, constructive pass fails): live
(s321) keeps the leftmost UNCHANGED side (the left vertical) and walks round the loop from it: the corner arc next to
it grows about its end on that side (taking its new radius through the Equal chain to the dimensioned arc), the
dimensioned bottom is then carried from that arc's end and takes its length keeping its start, the next arc grows from
the bottom's end, the right side translates, and so on round. Ours places the dimensioned bottom first (own unheld
Length) keeping its own lower end, and fails to close. Needs: an anchor unit kept first when a closed loop changes
only in its sizes (its leftmost unit whose constraints hold), candidates adjacent to placed geometry first, and an
Equal partner of a dimensioned curve taking that value in its own placement. Also open: s307 (which side a slot's
new radius keeps: live kept the free top line, the bottom had Horizontal; s201 / s223 disagree on "dimensioned
neighbour first"), s6 (170), s226 (58), s236 (83), s102 (79), s218 (90).
14:30: the filleted-rectangle plan landed as `loop_anchors` (a closed loop changing only within itself keeps its
leftmost unchanged H / V line; its curves next to placed geometry first; `chained_size`: an Equal partner of a
dimension takes that size and counts as changing): s308, s316, s318, s324, s325 exact; batch 4 now 31/40 on
positions (s326, s332 only curve colours), batches 1–4 1412 mm. S300 timings unchanged (vibe5). Sent batch 5
(s341–s380, same everyday generator, new seeds) to check the rules generalise: compare its first answer with batch
4's first 14/40. Left in batch 4: s321 (two filleted rectangles: the second shifts 2 mm, a keep step on its arcs),
s307, s319 (26), s303, s331, s334, s335, s340, s320.
15:05: batch 5 (s341–s380, sent before its rules were tuned): live counted 22/40 against ours as sent (batch 4's
first answer: 14/40), so the rules generalise. Since then (all landed or queued): tied candidates the placed geometry
pulls furthest first (`pulled_by`); an own H / V reading unheld only through a moved shared end isn't pending; a
joining constraint reading unheld only that way (`aliased`) doesn't trigger the keep; an arc pinned to placed
geometry with its size held can't follow a carried neighbour; loop anchors only Vertical lines (and only loops with
arcs); `lower_shared` prefers a neighbour without its own H / V (a slot keeps its free top over its Horizontal
bottom). Now batch 4: 39/40 on positions (s303 left; s326 / s332 / s340 curve colours only), batch 5: 39/40 (s354
left), batches 1–5 1315 mm (1829 this morning on 1–3 alone, which are now ~1100). Asm batch 3 (f51–f80) is with
live. Next: s303 / s354, then batches 1–3's s6 (170), s226 (94), s218 (90), s236 (81), s102 (79).
15:55: asm batch 3 (f51–f80) answered: 23/30 on the first try (batch 2: 27/30, batch 1: 15/20). Landed (queued
a4b7006a): an exact flip treats a part held only by a Ball, or by a Fastened to a part nothing else holds, as free to
turn (f53's false "overdefines" gone). Known, asked live (asm probes 3): which mates of a conflicting loop read red (f80
spares a Fastened, f79 flags its Fastened mates: a "Fastened that held before stays OK" rule broke f62 / f79, dropped),
f69 "not consistent" on a Parallel, f53's half-turn axis with both parts held, f52 / f55 / f64 free poses. Sent UI edit
probes 8 (editor edits on dimensioned profiles). Tried and dropped for s303 / s354 (slot with a new centre distance
AND radius: live keeps the left arc's centre x and the free top): forcing the kept-but-resized arc to be placed next
(with and without a hold-one-neighbour shape-3 step) made both worse.
16:05: editor edit probes 8 answered (live 1793): with other dimensions present an editor edit is NOT scaled nor
split: the far side (right / up) takes all of it, a slot's radius keeps its top line, a filleted rectangle's radius
keeps its left side: i.e. live's least-change placement. So `dimension_edit_options` is constructive again, after
`scale_for_edit` (free profiles only: 1775 / 1785). 6/6 with T1 width_edit_with_other_dimensions_moves_the_far_side.
That test found the pass skipped curves SHARING point entities (the tools' rectangles / polylines have no Coincident
constraints, so the pass saw four unrelated lines and fell back to "both by half"): `place_constructively` now runs on
a copy with the shared points split (`split_shared_points`). Probes now: 52 + drags 8 + edits 6, all match; batches
1–5 1282 mm.
16:13: asm probes 3 (live 1798): (a) a conflict loop through a Slider spares the Fastened links that held (the
Slider(s) and the closing mate red), loops of Fastened / Revolute links read red throughout; (b) a Parallel that held,
caught in a conflict over three pieces, reads "Mate is not consistent." (flip either way); (c) f53's half-turn point
depends on what the turned part carries (not done). In (queued 3e346cfe) with: the orientation pass turns a part with
the parts Fastened to it (`turn_carrying`: f80's block left behind made its Fastened read failing). Asm batches 1–3
74/80; known: f50 (C's Ball 2e-6), f52 / f55 / f64 (free poses through Ball / Cylindrical / Slider chains), f53 (half-turn
point), f54 (a loop of Cylindricals: live flags Cylindrical 1 and 3). Tried, not needed: flagging exactly the loop the
failing mate closes (cut edges between its parts): no change once the carry was in.
With live now (16:30): sketch batch 6 (s381–s420: the everyday kinds plus washers, a plate with a located hole, a D
shape; generator kinds 5–7 only from seed 381, so batches 4–5 stay as sent) and drag probes 9 (g1–g6, everyday
profiles; `drag_probe_matches` runs probes 7 and 9). Tried and dropped: Equal relations not freezing a unit in the keep
step (s201 −26 but s214 / s209 +27 each; s6 still fails at l11, see above).
16:45: batch 6 answered: 37/40 on its FIRST answer (batch 5: 22/40, batch 4: 14/40): the rules generalise to new
everyday profiles and the three new kinds. The three (washers with a changing diameter) fixed: a Concentric pair tied
to nothing else places its kept circle first, not holding the other (40/40). Now: everyday batches 4 / 5 / 6 at
39 / 39 / 40 of 40, probes 52 + drags 8 + edits 6 all match, batches 1–6 1281 mm; drag probes 9 with live.
16:46: drag probes 9 (live 1801, everyday profiles): 4/6 match (fully dimensioned L-bracket / slot translate whole,
undimensioned sizes next to the dragged point give way, the filleted rectangle translates in x and grows up). Open:
g4 (an undimensioned slot's top corner dragged: live keeps the bottom line still and the radius grows; ours, least
norm, lowers the bottom 0.68 mm), g6 (a fully dimensioned bolt circle, one hole dragged: live turns the pattern
rigidly about the undragged lower-left hole; ours moves the pattern centre). Both say a drag keeps far geometry
stiller than our point-space least norm: the next drag change (weights growing with distance from the dragged point,
or the constructive pass with the dragged point pinned), with drag_probe_matches (7 + 9) as its test.
17:20: tried for the drags, both dropped: distance-falloff weights (never exact, no probe changes), the constructive
pass with the dragged point pinned (probes 7 8 → 3/8). Asked live for assembly drag probes d1–d6 (Revolute pin,
Slider, Planar, a two-link arm, Cylindrical, Ball); T2 oracle_asm::asm_drag_probes_match_live is ready for its
answer (`asm-drag-1.live.jsonl`; cases built from live's own input by `spec_assembly`, 25-step view-plane drags,
positions within 0.3 mm for the pointer's landing). Tried for f53: half-turning about the Ball's point: no change
(live's half-turn AXIS differs: about world y there).
17:48: assembly drag probes (live 1802): a drag moves only along the dragged part's own freedom (Planar follows,
Revolute turns to the pointer's angle, a Slider / radial pull on a Cylindrical do ~nothing, a Ball pivots, a two-link
arm turns only the dragged link). In (queued a7d3bf69): `solve_dragged_only` keeps a dragged part that moved alone
(its group moves only when it can't, a linkage); the pointer is a ray (`DragTarget::along`, eval
`SolveOptions::drag_view`, set by assembly_view from the drag plane's normal = camera forward). The two solver tests
that assumed whole-chain following now assert d4's rule (the iteration budget measured on its own following copy).
T2 asm_drag_probes_match_live: 2/6 within 0.3 mm (d2, d3); d1 / d5 / d6 differ by live's pointer lag (1–2°), d4's
small turn size. Asked live for drag probes 2 (a tangential pull on the arm, a Fastened link, a four-bar) to confirm
the own-freedom rule beyond a radial pull.
18:10: a7d3bf69 landed; GUI (asmchk copy, Revolute pin): a drag across the pin leaves it in place (it only spins).
s303 / s354 fixed: an arc the keep step keeps but whose Equal chain resizes it keeps the end it shares with its
`lower_shared` neighbour instead (that neighbour stays, the arc is placed next from it): the slot's free top line
stays and grows from its left end, the arcs grow down (T1 onshape_ux::slot_with_new_radius_and_centre_distance_keeps_its_top_line).
Everyday batches 4 / 5 / 6 now 40 / 40 / 40 on positions; batches 1–6 1295 → 1262 mm; probes unchanged. Tried and
dropped: skipping such an arc in the keep step (s303 12 → 55 mm: the right arc then keeps its x). Sent live sketch
probes 10 (s6 and s102, batches 1–2's largest, each with one relation left out: which relation moves what; T2 in
`probe_matches`, fixture sketch-probe-10.json).
18:28: probes 10 answered (live 1804, s6 / s102 leave-one-out). In s6 the middle rectangle grows only through k29
(l11's length) carried by k26 (l9 = l7) and the rectangle; without k29 (r6-k29) or k26 live keeps the middle rectangle
and brings the right one onto it whole. Fixed (r6-k26, r6-k29 exact): in the group fallback a closed loop (curves
joined end to end, `ring_of`) tied to another loop's placed curve gives way whole first, unless the pass kept one of
its curves (T1 onshape_ux::a_tilted_rectangle_comes_onto_the_kept_one). Batches unchanged (1262 mm). Still open in
s6: with k29, live keeps l11's start y (the middle rectangle comes down 7.8 mm) and both rectangles end 0.323 mm left
of where the distance alone puts them; r6-k28 (no distance) has the same 0.323 at the right rectangle's right side.
That shift needs k19 / k26 / k27 / k28 / k29 together; no rule found for it yet (looks like a least-squares share).
s102's l4 halves only with all of k10 / k11 / k14 / k15 (live's numeric share across two Equals and two distances).
Assembly drag probes 2 (live 1803): d7, a tangential pull on the arm's outer pin, turns only the pin about its joint
(B stays); d8, the pin Fastened to B, turns B (with C) about A's hole toward the pointer's angle: both as ours (the
own-freedom rule, a7d3bf69). In T2 asm_drag_probes_match_live (now probes 1 + 2, prints each miss as degrees / mm):
d7 1.6°, d8 0.12°, d1 1.3°, d5 1.2°, d4 2.1° (live's pointer landing); d6 (Ball) 6.3°: ours tips the block 12° (the
point nearest the pointer's ray), live 6.9° (a target in the drag plane at the point's start depth gives 5.4°):
open. d9 (four-bar) didn't close in live with vertex connectors (not a probe).
18:37: the keep step no longer keeps a unit with an unheld relation to placed geometry (s218's l10, its end due on
the kept l2, was kept by its Angle and the pass couldn't close): batches 1–6 1262 → 1223 mm (s215 40 → 16, s219 35 →
13, s218 90 → 95: now placed, but live keeps neither l8 nor l9, see the trace). Probes / drags / edits unchanged.
18:42: sent live sketch batch 7 (s421–s460: everyday kinds plus a rectangle Symmetric about a Vertical construction
line, a triangle with an Angle, a plate with a hole at a construction diagonal's Midpoint; generator kinds 8–10 from
seed 421, `Case::construction / symmetric / midpoint`) and asm probes 4 (c1–c7: f54's consistent coaxial loop reads
Cylindrical 1 and 3 "overdefines" in live, all OK in ours, while 1764's consistent Planar / Parallel loops were OK).
Tried for g4 (drag): only the dragged point's curves light in an undimensioned sketch: no change (the bottom line and
the far arc weigh the same; live's answer needs the H bottom kept, as the constructive `lower_shared`).
19:06: P0 SKETCH-CONSTRUCTIVE-RECURSION (qa, v0.4.21; landed 7607128b, qa verified on green fff177bd): a closed spline
repeats its first point id, so `split_shared_points` saw a shared point and `place_constructively` recursed on the
copy forever (stack overflow opening qa's sk211-step89.noshape). Fixed: each curve counted once, the copy placed by
`place_split` directly (no recursion left in constructive.rs). Tests: ops sketch_recursion (the document, fixture
crates/ops/tests/fixtures), sketch solver_basic closed spline / two 4000-curve chains.
19:32: the drag rule (a Horizontal / Vertical line away from the dragged point keeps its level: `SolveOptions::still_across`;
g4's bottom exact, s12's drag exact) is parked on branch skasm-drag-across (f1a81069): it makes the held-first step run
for most drags, the 1549-curve bench drag 12.3 → 14.6 ms avg on vibe3 (+18 %: a speed regression). Skipping the
weighted solve after a held-first step that converged breaks drags (probes 7 8 → 4/8, 9 4 → 0/6: that solve brings the
point onto the pointer). To land it the hold must cost nothing extra (inside the one weighted solve, or the held-first
only on the dragged component).
20:49: lead 20:15 item 1 (dx's X1 (B)): another document's Assembly was already evaluable (External key on an Assembly
tab: `external_assembly`); added the API path (assembly_insert `document` + `version`; part / Part Studio / Assembly),
live's "Versioned assembly from other document" tip, e2e assembly_inserts_another_documents_assembly_at_a_version
(landed 27549ea9). Told dx in docs/handoff/dx.md "From skasm (11-02)". App check: a document made by the CLI
(assembly_insert of another document's Assembly 1 at V1) shows "Assembly 1 <1>" with its parts, an expand arrow and
the version icon, tip "Versioned assembly from other document". Next: lead items 2 (open fuzz cases, P1 first)
and 3 (batch 7, asm probes 4 when live answers).
20:51: sketch batch 7 answered (live 1806): 40/40 match on the first answer, the new kinds too (a Symmetric rectangle's
width: left side kept, right side moves, the free centre line by half, as ours). Live's REST: Symmetric is `MIRROR`,
Midpoint `localEntity1` / `localEntity2` (the generator writes those now; sketch-7.json rewritten, same cases). Open
P1: drag probes g4 (parked, speed) and g6 (live keeps the lower-left hole, moves the centre on its circle, projects the
free hole radially: a constructive drag, not least norm; the constructive-drag try broke probes 7 before).
21:26: asm f52 fixed (a pin C, Parallel to A and on a Revolute in D's hole, kept its 137.3° turn in live; ours turned it
23°): `least_change` took free directions at σ ≤ 1e-4 σmax (its eigenvalue cut) but its correction's SVD inverted down to
1e-10 σmax, so a 1e-8 residual read along the free turn undid it and the rounds diverged (the result was then thrown
away). The correction now uses the same cut. Asm batches 1–3 75/80 (KNOWN f50 f53 f54 f55 f64); probes and drags
unchanged. Sent live sketch batch 8 (hexagon, chamfered rectangle, parallelogram kinds, s461–s500) and probes 11
(leave-one-out of s218 / s236 / s226).
Drag rule, second try (not landed): no held-first for undimensioned drags, the levels weighed 1e5 in the one solve:
g4's bottom 8e-6 off, but probes 7 8 → 7/8 and 9 4 → 3/6, and the bench (dimensioned) stays slow: its extra cost is
the held-first step with the levels fixed too (it fails more often and the weighted solve runs after it). A free
version must not add coordinates to the held-first step of dimensioned drags.

## Speed vs Onshape (user 11-01 evening): big assemblies and sketches
Cases (T2, `tools/tiers/perf.sh -n 3 -p noshape-ops --test all big_assembly_perf::big_assembly_ -- --ignored --nocapture --test-threads=1`;
sketch: `-p noshape-scene --test all sketch_perf::s300 -- --ignored --nocapture`):
- **a200**: 195 instances (420 occurrences), 378 mates. 8 stacks of 15 pins (Planar on the one below, Parallel to the
  base and to the one below); 20 instances of a flexible subassembly "Sub" (10 pins, 9 Planar) each Fastened on its own
  fixed pin; 30 standard content bolts Fastened on stack pins; a linear pattern of Sub <1> × 6.
- **a1000**: 1009 instances (1630 occurrences), 2380 mates: 40 stacks of 20, 60 Subs, 80 bolts, pattern × 10.
- **S300**: 80 corner rectangles (4 × 20, 10 × 6 mm, 15 mm pitch), width and height dimensioned: 640 entities, 480
  constraints.
- Steps as the app runs them: open (load, first evaluation from the saved solved positions, scene), evaluate again,
  regenerate (the pin's Extrude depth edited, then the assembly), add a mate (Parallel between two stack tops), drag a
  stack's top pin (solve + scene retransform per pointer move), insert a pin; sketch: open for edit (solve with DOF,
  regions, regeneration), change a dimension, drag a corner, add a dimension.

Numbers on vibe3 (release, 3 runs, medians), before (2f715f2d) → after (7e269c42 solver, connector frames, drag step; a5cec47e regenerate):
| | a200 | a1000 |
|---|---|---|
| open: first evaluation | 105 → 78 ms | 327 → 237 ms |
| evaluate again | 32 → 6.1 ms | 106 → 24 ms |
| regenerate | **621 → 177 ms** | **3693 → 840 ms** |
| add a mate | 42 → 15 ms | 120 → 37 ms |
| drag frame | 2.1 → 1.4 ms (723 fps) | **20.7 → 8.2 ms (48 → 123 fps)** |
| insert a pin | 33 → 6.1 ms | 107 → 24 ms |
S300 against live (live 1741, behaviours "skasm (2026-11-01, P1 speed vs Onshape) part 1"; live's sketch is the same
80 rectangles with its own corner-rectangle constraints, ≈ 800 constraints; ours on vibe4, loaded):
| | Onshape | noshape |
|---|---|---|
| open the sketch for edit | 1.2–1.9 s | 4.4 ms |
| change a dimension | 1.1 s | 3.5 ms |
| drag a corner | 3.8 fps, 1.6 solves/s (its VM's software renderer caps it; 2.9 fps with one circle) | 3.2 ms a step (≈ 300 fps) |
| add a dimension | 1.7 s | 3.4 ms |
Each Onshape solve ships the whole sketch (≈ 190 KB + 127 KB) over its WebSocket. Assemblies A200 / A1000: live's REST
calls are rate-limited until ~04:05 UTC 11-02 (≈ 600 / 3 500 calls to build them).
Live: asked (REQUESTS 18:30, scripting allowed); the old figures (request 1501): an assembly drag step ≈ 1.2 s at 200
instances, insert 1.3–2.2 s, sketch drag ≈ 400 ms a step at 188 entities.

Sketches on vibe3 (perf.sh, 11-02 09:30), `-p noshape-scene --test all sketch_perf::s300 -- --ignored --nocapture`:
| | live (S300, lines) | S300 (640 entities, lines) | S300 mixed (840 entities, 330 curves: slots, circles, fit splines, conics) |
|---|---|---|---|
| open for edit | 1.2–1.9 s | 3.4 ms | 12 → 7.2 ms |
| change a dimension | 1.1 s | 2.9 ms | 3.1 ms |
| drag | 3.8 fps | 2.7 ms (370 fps) | 11.3 → 6.6 ms (88 → 151 fps): solve 0.6, regions 1.7, regeneration 4.9 |
| add a dimension | 1.7 s | 2.9 ms | 9 → 6.0 ms |
| Part Studio, all 151 regions extruded (119 parts), a dimension changed | (asked) | | 265 ms (the one Extrude rebuilds every part) |
Fix (c202cb3f): a NURBS curve's box (a tessellation) and each curve pair's crossings are kept by the curves' exact
values, so a step only recomputes what moved (results identical). Left: the drag's sketch regeneration (curve and
region tessellation, 4.9 ms), the extrude of unchanged regions (regeneration, not the sketch).

Fixes so far (5bde395b / 34aa527a):
1. Profile (perf on vibe4/vibe5, sudo): ~70 % of an evaluation was dense SVD / symmetric eigendecomposition in the
   solver's `least_change`, group after group on one thread.
2. Groups solved and DOF-analysed in parallel (rayon; groups share no free body, so bit for bit the same results).
3. Groups already solved (residual < 1e-10, where LM stops without a move) skipped before copying the poses.
4. `least_change` stops at the finite-difference noise floor (step < 1e-12 instead of 1e-15; the rounds after the
   first moved ~1e-13 back and forth). Live oracle (oracle_asm, T2) and the assembly unit tests unchanged.
5. A subassembly's preparation and solve shared by all its instances within one evaluation (same tab, configuration,
   lock and stored positions).
6. Mate connector frames kept by the evaluator across evaluations (by the part's regeneration `Arc`, held so its
   address stays its own; dropped when nothing else holds it, all of them when the units change): an unchanged a1000
   evaluation spent a quarter of its time integrating the same face centroids (OCCT BRepGProp).
7. `orient_axial_mates` (run before every solve) copied every body's pose for every mate: one list kept in step
   (a1000: 5 of 7 ms of a drag step, and part of every evaluation).
8. `least_change` also stops when the free-direction pull is under the null basis's tilt (1e-8 of the pull-back,
   mates held): after a regenerate the rounds after the first only chased that leak (×0.66 a round); 12 → ~3.5.
9. The bench folds nested positions as the app does (`ops::assembly::fold_solved`); without it every evaluation
   re-solved each flexible subassembly from its unsolved start.
Tried and dropped: one SVD instead of the eigendecomposition + SVD per `least_change` round (changes which directions
count as free near the threshold: the live oracle failed).

A200 against live (live 1741 part 2; live built it by REST with **a Planar alone on each stack pin**, 162 mates, a pattern
of 7, since its Parallels as requested disagreed with the Planars; our bench case a200-live is the same; live on its software-GL VM,
wall clock; ours vibe3, release, median of 3):
| | Onshape | noshape (a200-live) |
|---|---|---|
| open | instance list 12–15 s, graphics stable 22–25 s | 44 ms (load 2.6 + first evaluation 37 + scene 4) |
| regenerate (Pins depth 10 → 12 mm) | view changes at 12.9 s, stable at 15.6 s | 63 ms |
| add a mate | 1.9 s to the answer (it overdefined), view at 7.5 s | 14 ms |
| drag a top pin | one update every 2.3–2.5 s (≈ 0.4 a second) | 0.6 ms a frame (≈ 1700 fps) |
| insert a pin | 5.0 s | 4.4 ms |
A1000: live left it for the lead (≈ 2800 more REST calls).
(The "refuses consistent redundant mates" gap noted here was wrong: 1764 shows live accepts them; 1741's Parallels
disagreed with the Planars. See "Redundant mates = live 1764" below.)

Pattern copies (11-02, user: decide against live; live 1754): Onshape's copies of a patterned (flexible) subassembly
have no freedom of their own. Their children keep the seed's positions; a drag on any copy's child turns every copy's,
the seed's too; a mate on a copy's child is solved by moving the seed's child; with the seed free (Planar) a mate on a
copy slides the whole pattern; a copy mate that would pull a copy off the pattern overdefines (nothing moves; the new
mate, the seed's grounding mate and the pattern red: "Mate overdefines the assembly."); copies show no DOF of their own.
So "seed first, then copies" was wrong; the solver now eliminates copies instead (solver::Driven, e37a02d0): a copy and
a flexible copy's every child are placed from their seed (and pattern axis) wherever poses change, never unknowns;
their mates constrain the seeds (finite-difference Jacobian through the placement). a1000's patterned subassembly:
600 unknowns → the seed's 60. T1 a_patterned_flexible_subassembly_follows_its_seed (fails on the old code: only the
dragged copy turned). Open (P2): the overdefinition messages and the red pattern of live's (C).
Also landed: one residual pass for status and convergence (99588045), the drag step's per-mate memo (16c76701).

vibe3, before (16c76701, benches open with no DOF cached) → after (e37a02d0):
| | a200 | a1000 |
|---|---|---|
| open: first evaluation | 77 → 47 → 39 ms | 258 → 102 → 78 ms (a216a0b9: a Sub's DOF analysed once per evaluation) |
| regenerate | 179 → 70 ms | 852 → 403 ms |
| drag frame | 0.73 → 0.75 ms | 4.1 → 4.7 ms (211 fps; ~0.5 ms of per-step follower work left) |
| evaluate again / add a mate / insert | 6 / 15 / 6 ms | 24 / 38 / 24 ms |
Against the start (2f715f2d): a1000 regenerate 3693 → 403 ms, first evaluation 327 → 102 ms, drag 20.7 → 4.7 ms.

Drag step bookkeeping (11-02 07:00, profile of 6000 a1000 drag steps on vibe4: the solve's maths was half a step, the
rest per-step setup): a drag step's two passes share one Driven, Prepared::solve copies the mates once (borrowed when
all are enforced), sizes its output maps up front, keeps no Placement copies, drops a dead relation-values pass. vibe3
a1000 drag: solve 3.5 → 2.5 ms, frame 4.6 → 3.4–3.7 ms (217 → 268–292 fps); a200-live 0.6 ms.

a1000 regenerate (380 ms on vibe3): the bench's stored poses are depth 10's, so the 12 mm side re-solves all 40 stacks
(365 ms) and the 10 mm side finds them solved (26 ms). Of the 365, ~80 % is the stacks' dense eig(JᵀJ) + SVD in
least_change (120 unknowns a stack). The block fix (place a mate tree body by body from the ground) changes the answer
when a parent's free direction could share a child's correction (global least change splits it); asked live which
(REQUESTS 07:20, P1 "which instances absorb a regenerate's change along a mate chain").

Parity (11-02, user: correctness before more speed):
- **Pattern copy conflict = live 1754 (C)** (done): a solve group that can't hold its mates, one of the failing mates on a
  pattern copy, keeps its start poses (nothing moves); the failing mates (the copy's new mate and the seed's grounding
  mate, as live) get "Mate overdefines the assembly.", the copy's follower fails, so the pattern row gets the same message
  and its copies (and all under them) are red with just their name as tooltip; the root badge follows. T1: part (C) of
  a_patterned_flexible_subassembly_follows_its_seed.
- **Redundant mates = live 1764** (done): live ACCEPTS consistent redundant mates (Planar + agreeing Parallel, a chain
  closed by a Parallel, a duplicate Planar: all OK; 1741's "refused" Parallels disagreed with the Planars by their
  default alignment, so the earlier gap note here was wrong and ours already matched). A conflict moves nothing (poses
  as before the mate), puts "Mate overdefines the assembly." on the mates the group's compromise fails, "Mate is not
  consistent." on a Fastened that already failed before the solve (1764 (5)), and the group shows no DOF. Ours did a
  compromise solve, and a disagreeing axial mate wasn't seen at all (residuals ignore the axis sign; the orientation
  pass turned the part over for the later mate, silently breaking the earlier). Now: a group whose solve leaves a mate
  failing, or an axial mate's Z against its alignment, keeps its start poses (from before the orientation pass) and
  flags as above; the pattern-copy rule above is its special case. T1 redundant_mates_are_fine_until_they_disagree
  (cases 1, 3, 4, 4', 5, 6); oracle M1 now reads "overdefines" on both mates as live and keeps B upright (its position is
  live's after the Revolute was added alone first; known list updated).
  1764 (4') (a chain A–B–C closed by a disagreeing Parallel) matches too: Planar 2 and the Parallel red, Planar 1 OK
  (the orientation pass turns C for the Parallel, so only C's Planar disagrees).

- **Mate chain regenerate = live 1763** (done): live keeps every instance whose geometry didn't change where it is
  (C's part moved +10 mm in its own coordinates: only C's transform changes, −10 mm; P, free on its Planar, and D on C
  stay). Ours split it (P slid 3.3 mm). Now a group whose mates form a tree hanging from fixed parts (no relations,
  drags or pattern copies; several mates on one pair allowed) is placed body by body from the ground, each body alone
  against its parent's mates (LM, then least change measured at its connectors over the whole group); anything left
  unheld falls back to the whole-group solve. T1 a_regenerate_moves_only_the_changed_instance_along_a_chain (fails on
  the old code); oracle_asm and the assembly suites unchanged.
  vibe3 regenerate: a200 69 → 34 ms, a200-live 63 → 19 ms (live 13–16 s), a1000 380 → 280 ms (its stacks' redundant
  Parallels close loops, so they aren't trees). New case a1000-live (A1000 with the Planar alone, 900 mates):
  open 6 + 67 + 14 ms, evaluate again 15 ms, regenerate 65 ms, add a mate 28 ms, drag 2.2–2.4 ms a frame (≈ 430 fps),
  insert 15 ms. Live's A1000 is not being timed (lead 11-02: REST budget for parity questions).

- **Placement order generalised** (11-02 08:30): the next body placed is the one most held (residual rows) by mates to
  the fixed and already placed bodies, solved against all of them, so a stack closed by consistent redundant mates
  (a1000's Parallels to the base) goes pin by pin too; a loop one body can't close (a linkage) falls back to the group
  solve. Trees are placed as before. vibe3 a1000 regenerate 280 → 79 ms (3693 ms at the start of the speed work),
  a1000-live 66 ms.
- Tried and dropped (11-02 08:50): the DOF analysis by tree blocks (each joint's 6-column null space carried down its
  subtree; ~a third of a1000's open is the dense eig). A debug cross-check against the dense analysis failed on
  chain_drag_follows_in_few_iterations (19 Revolutes): the joints' finite-difference noise grows with the levers (an
  absolute rank cut over-counts, a relative one drops genuine near-collinear directions). Needs exact joint null spaces
  (central differences or per-mate analytic freedoms) before it can be identical.
- RUST-SM-CUT-VOLUME closed: sheetmetal_std::qa4_s1_enclosure_as_live passes on main (20805.4123 / 61).

Next: each Sub instance's own solve from its
stored positions; whether live keeps a changed PARENT's children in place too (P's sketch moved: does C follow P's
moved top, or does P's transform absorb it? ours: C follows) — ask live if it matters.

## Next, in order
Lead 10-27 order: P0/P1 tickets → PLAN 2.7 speed (met; numbers above, live's beside them) → assembly.md 🔧 rows
(standard content) → mates/assembly workflow gaps (all ✅, UNCONFIRMED all answered 10-27) → standard content.
1. 10-29 night: landed ASM-PATTERN-SUBASSEMBLY a277db14 (dependent patterns move with their seeds, live's confirm modal
   only when there are dependents), SKETCH-F-FIT b7e933c3 (per live request 1583: F in a sketch = F outside, whole canvas,
   no dialog inset; my sketch-only fit and insets were wrong and are gone), ASM-INTERFERENCE-NONE 24aaab66,
   ASM-OVERDEFINED-TEXT 8ed2eeb4, ASM-TRIAD-VALUE-STAYS 9d70ff72, ASM-SELECT-OTHER 681183a9, SKETCH-VDIM-SIDE-ARROWS
   (+ RECT-DIM-GLYPHS (a)), SKETCH-DIM-CURVE-PAIR's warning bubble. SKETCH-MODEL-EDGE-SELECT residual answered (display
   latency: :103 frames cost 0.6–1.1 s GPU under load). An expanded subassembly row now lists its instances, its patterns (copies
   under their caret) and its own Mate features folder (live request 1582). Move to new subassembly / Dissolve subassembly
   take no undo step and turn the assembly's Undo off, as live (store NOT_UNDOABLE_PURGING; live re-enables the older
   history after a dissolve, ours can't safely: whole-tab undo). :103 note: this session xdotool digits didn't reach the app
   (letters did); windowfocus --sync before keys helps with letters.
   Older: open tickets (10-28 18:30): SKETCH-RECT-DIM-GLYPHS (a) vertical edge glyph side, (b) corner Coincident glyphs,
   (c) the top-edge glyphs on the height dimension's arrow: see its note (needs our rectangle's edges to run as live's,
   or a direction rule, and per-corner coincident glyphs for shared points). Fixed 10-28 afternoon: MATE-LIMITS-OPPOSITE-
   SIGN c725f68f, ASM-K-IMPLICIT-MCS 81519593, ASM-XT-ROUNDTRIP-NAMES b09814de, ASM-MC-LIST-ORDER 97c7aae3, dimension
   labels vs glyphs f3c804b9 + 103cd81d, MATE-CONNECTOR-PANEL-HIGHLIGHT c9ed5cdb, SKETCH-START-INFERENCE b7cd7b8c,
   SKETCH-MODEL-EDGE-SELECT 52ff661c, INSTANCE-NAME-STALE ff379982, SKETCH-HINT-OVERLAP + SKETCH-RECT-DROPDOWN-NAME
   df97926c, ASM-TRIAD-MENU + GROUP-ROW-ERROR 19f2d38a, MATE-EXACT-FLIP-MOVER 556b8fcf (UI rule: the first pick moves);
   SKETCH-MENU-ESC not a bug (live behaves as ours, behaviours ~197). Fixed 10-28 evening: SKETCH-USE-PRESELECT 000dfaf4,
   SKETCH-F-FIT f2b44e7a (F in a sketch fits its own curves); SKETCH-MODEL-EDGE-SELECT residual answered: every click
   is right (logged), the :103 frame takes 0.6–1.1 s GPU + 0.3 s present under load, so screenshots lag (see the ticket).
   Next: ASM-PATTERN-SUBASSEMBLY (P2), then the P3s. Fixed 10-28 later: SKETCH-FILLET-EQUAL + the fillet tool reworked to
   live's request-1530 answer (4ca44aa8), RECT-TAB-LIVE (c1b58ff7), SKETCH-ENTER-NO-PLANE (b08165c0, qa verified),
   ASM-MENU-WRAP + ASM-MATE-MENU-SEPARATORS (6444d892), ASM-SELECTED-EDGES-DARK (0d05bd3b). Earlier 10-28:
   SKETCH-FILLET-STUCK-RADIUS twice more, ASM-TOOLSEARCH,
   ASM-CHANGE-CONFIG-ICON, ASM-FILTER-PATTERN-INSTANCES with the filter's help popover). 10-27 late: Fixed this round: dc9db0a4 CONFLICT-COLLAPSE-ON-DRAG (a drag
   solves only the dragged components; the others stay as they are, also faster), 1ca0cf14 ASM-RENAME-ESC +
   J-KEY-NO-EFFECT, 07ead631 MATE-ANGLE-360, 5bc2e08e ORIGIN-COINCIDENT-GLYPH (a point on the Origin is coincident
   with it, no longer merged into it: circles centred on the Origin now carry a Coincident too, as live),
   bf1edd44 SKETCH-PATTERN-GLYPH-HOVER. e52e8015 point menus as live; UI keystroke tests 9.
2. (Tried: writing back solved components between conflict-exclusion retries: no gain measured, dropped.)
3. UI keystroke tests (docs/TESTS.md, part-studio-ui sketch_ui_tests.rs, 13 tests with psui's). Added 10-28: Tab
   in a rectangle's boxes as live (behaviours "skasm (2026-10-28) sketch value boxes: Tab": on a typed value it applies
   nothing and stays, "30" → "30 mm" selected; with nothing typed the other hint is active), `=#len` in a Line box (sketch_in builds on a studio
   prepared first). The value box's keys are bound per test App (entry_key_bindings). The harness
   is part-studio-ui only; assembly-ui could opt in the same way (dev-dependency on noshape-ui-test-support + gpui).
4. Standard content (P3), 10-29: DIN 923 6e3b291b and ISO 7379 7cc04a30 as live's components (raw /features: revolved
   profile = live's face types and volume; shoulderScrew / socketShoulderScrew script features, shoulder end at z = 0 =
   live's "Near"); DIN 7050 / 7051 / 967 tapping screws 345bf2c5 with live's lists, names and table values on the
   generic screw (generic cross recess and cone tip: live's drafted Type H / Z recess sketches and C / F / R tips are in
   dom/skasm-sc-gaps/*_features.json to match next). A size label's "{l}" places the length ("… 6.5 x 10 x M5x0.8",
   "…ST2.2x4.5"; 7049 repeated it before). NAS 1129 blind / thru 5166e6dd (standoff feature; a size's lengthDims /
   lengthNames for the hole depth per length, nameWithoutLength), NASM 45938/4 f85f4917 (flushNut; the Sheet thickness
   select per size, a param's names at the label's "{Sheet thickness}"); all = live's face types and volumes. Already
   there: DIN 6908, ISO 10512. Still missing: NASM 45938 *with* self-locking threads (48 faces, 2 B-spline: our form 10
   body + Revolve 2's conical lip under EDia, two crimp cuts from Plane 1 (Sketch 3: EDia*0.955 flats, EDia/6), two
   fillets; dom/skasm-sc-gaps/NAS_*45938__features.json) and PEM ×52. DIN 967 tapping head as live's dome 895ac8b6
   (87.36 vs live 87.06 mm³); DIN 7051 4 % heavy, 7050 within 0.02 %. Caveat: these three studio defaults are not the
   dialog's (7050 HeadDiameter 5.5 vs the table's 6.3 and tip R; 7051 / 967 Type Z recess), so their recorded volumes
   only roughly compare; match them per feature (head sketch, recess H / Z, tips C / F / R) rather than by volume. PEM plan: /features for all 52 are in dom/skb-sc-fsrules/PEM_PEM_*__features.json (10-29).
   Geometry is NAS 1129's pattern (revolved profile + extruded hex corners; the standoff feature can grow a PEM
   form: serration grooves at CDia/25, CDia/30, 0.98 / 0.9333 CDia). The blocker is naming: pem.json is empty, and
   live's names are part numbers from material + finish. Done 10-29 (live request 1591 gave the dialog): a component's
   materialCodes (material -> type code, its one finish, finish code), label "PEM {type}-<PEM_SIZE>-{l}", Unified
   lengths via lengthNames (LENGTH_CODE); pemStandoff forms 0 SO unthreaded 3b350963, 1 SO threaded 94df73d6, 2 BSO
   blind, 3 TSO 0e1689b3 (STYLE A through / B blind per length, decoded from the body details' face boxes); pemPin
   forms 0 TPS/TP4 38180516 (the Type select names it: param names at "{Type}"), 1 TPXS bff815ca; all = live's face
   types. Generator: /root/skasm-scratch/pemgen.py (build(cat, class, name, form, row_of, dims_of, lenrow_of) +
   add([...]); examples pem_so_threaded.py, pem_bso.py, pem_tso.py, pem_tps.py); /root/skasm-scratch/bd.py prints a
   body-details file's faces (type, radius / angle, z range, area): the fastest way to read live's profile. FH pins
   9660fad9 (pemPin form 2: 12 serration slots + Sketch 3's disc added back; undimensioned radii come from MIDPOINT
   constraints; ~2 s a part, the size sweep is T2). Keep that construction: one combined boolean split the r1 face
   (63 cylinders instead of 27). FH studs b13a2459 (pemPin form 3; the thread-start split by opSplitFace, as the
   askew bolt; a size can offer fewer materials: Size.materials / materials_for, pemgen handles it). Done: SO
   unthreaded / threaded, BSO, TSO, TPS, TPXS, FH pins, FH studs, FH4 ba0d267a, FHL 10f9970c (pemPin form 4: the
   slotted head and the shank built apart and united, so the shank's cylinder runs up each slot as one face as
   live's), TFH 1c68ed37 (form 5, new pemPin param td = T_DIM; steel names "PEM TFH-M3-6 ZI" as live's instance
   names), HFLH 07144d0c (form 6, param st = SHEET_THICKNESS; one material without a table: pemgen build(..., fixed=(material,
   code, finish, finish code))) (Metric + Unified each; the slotted ones' size sweep is the T2
   pem_fh_pin_sizes_build). The sketches in live's /features are pre-solve: read positions from the body details
   (TFH's thread start is from the head's underside, not the sketch's -1.8). Heavy-duty HFH / HF109 / HFG8 (form 7)
   and HFE / THFE (form 8: slots hd / 8; the Type select's options per size via Size.values, THFE's own T_DIM etc.
   as "td@Type=THFE" dims). FS `?:` is left-associative as live's: parenthesise nested ternaries. Heavy-duty 6c106f19.
   FHX 06c8d526 (flushHeadPin form 9: FH studs' serrations and disc, X-Press neck and 25° taper). SGPC (form 10:
   the collar knurled by cutting outside a 28-point star whose tips sit on it; ~350 s for the T2 sweep now). All
   PEM studs done. SGPC 563fc67c. DSO (pemStandoff form 4: SO's profile, round head knurled by knurlCut, the
   helper SGPC uses too) fbd2536c. SOSG (form 5: one groove, hex flats ±X, 32 V notches over the bottom tt by
   knurlCut) 9786920b. All PEM studs and standoffs done. Nuts: shape PemNut (pemNut), the length select is
   "Sheet thickness" (lengthLabel; lengths = its options, lengthNames = shank codes, lengthDims al = A_LEN),
   Size.typeCodes for per-size codes (M5 SS / CLSS); /root/skasm-scratch/pemnut.py build_nut(). S / SS / CLS / CLSS /
   SP done (form 0). Live's nuts' SWEEP faces are the engraved "PEM" (Sketch 3 text, OpenSans-Regular.ttf, one face
   per quadratic segment of Open Sans 1.10): sketch text's Open Sans is now the 1.10 drawing files (was the
   variable font: P 11 + M 6 curved walls instead of live's 7 + 2) 765e618c. CLA (form 0, aluminum only) and SMPS
   (form 1: al / 4.5 shank, 10° cone, chamfered body edges, engraved tl / 100; no Sheet thickness select: a size
   without lengths hides the length row) 3022b70b. SH (form 2: chamfers de / 80, de / 60; "PEM" + "SH", fixed
   letter height mh, tops 0.635 mm inside the chamfer). The T2 sweep pem_fh_pin_sizes_build takes ~10 min now.
   Letter placement per form: read the text entities' centre angle / radius / ascent (see /root/skasm-scratch
   notes in pem_sh.py); widths are live's box width / ascent. SH 044f90a6. S-RT (form 3: PEM + RT, 0.5 mm gaps,
   roundings de / 80 and de / 40), SL (form 4: SH's body, PEM in the middle third, 3 triangular pockets dm / 20
   deep, outer corner on that third's inner circle, inner corners on the bore's), H (form 5: 24 round scallops in
   the ring, one size, no Sheet thickness) 13a6130e. HNL (form 6: H's scallops with the ring's foot at live's literal
   1.47214 mm, flats 0.94 de apart 0.15 tl high, tabs 1.6 al wide hanging 0.8 al, coned inside from 0.35 de to (de
   - al) / 2, "PEM" between) 78557b36. All of live's PEM® catalogue is in. Read-only rows: Size.holeSize (every PEM
   size, HOLE_IN_SHEET), MaterialCode.recommended (nuts and standoffs: RECOMMENDED_MATERIAL, else the crawl's
   default), plain text under Length in the dialog, also in the ops info (hole_size, recommended_sheet_material);
   /root/skasm-scratch/pem_rows.py fills them d6f85faf. NASM 45938 with self-locking threads (nut form
   NUT_CLINCH_LOCKING = 11: the "without" nut's body, only the top edge rounded, a coned skirt cut to two tabs by
   flats and a band, the tab ends rounded de / 60; matches live's B-rep faces and area at 1/4-20 and 3/8-16). Every
   component of live's standard content (ANSI, DIN, ISO, NAS, PEM, SAE crawls) is now in the catalogue 96d4e856.
   SKETCH-RECT-DIM-GLYPHS (b): shared-point Coincident glyphs (sketch_mode SHARED_GLYPH_BASE ids, like the Use
   glyphs; Delete splits the point via Sketch::split_point). Locally, part-studio-ui's
   polygon_sides_typed_before_the_rim_click and section_rotate_handles fail with the shared config dir and pass
   with NOSHAPE_CONFIG_DIR empty (environment, not code). Not shown yet: the read-only Hole size / Recommended sheet material rows.
   Live's studio defaults sometimes differ from the table (NAS 1129 thru minor 0.067 vs 0.0667, NASM 45938/4 ax 0.0225
   vs 0.028125): check the construction at the studio values, then test ours at the table's.
   Earlier: ANSI taper pin crowned ends 10-27.
5. Broken-sketch solve time: a constraint on qa's 438-entity fuzz sketch ~85–125 ms in the sketch crate (9
   exclusion attempts of ~15 ms, the failing component's LM each time). Measured 10-29 (fz211-final.json, a
   Horizontal added): System::build ~0.3 ms, solve 12–19 ms per attempt at 4–9 LM iterations (~2 ms each, one big
   failing component); the residual stays ~1.48e-3 attempt after attempt until the culprit is excluded, then drops
   to 1e-12 (the plain re-solve converges only at attempt 8), so stopping when an exclusion doesn't lower the
   residual breaks sk211 (it needs 3 such attempts). Left as is: what's left is the LM cost of the failing
   component (live takes seconds on these anyway).
6. Assembly fuzz (T2) `random_assembly_edits_never_panic`: `ASM_FUZZ_SEEDS=1..200 ASM_FUZZ_STEPS=120 cargo test -p
   noshape-assembly --lib assembly::tests::random_assembly_edits_never_panic -- --ignored --nocapture`.
7. End-of-day walk (~04:00 UTC) on the newest /root/green/noshape against live: line chain + dimension, value boxes
   (line, rectangle, circle, center rectangle, tangent arc), polygon, mate dialog, Revolute + drag, linear pattern
   direction pick.

Dimension labels vs glyph rows (live 10-28, behaviours "skasm (2026-10-28) dimension labels vs glyph rows" and
"… rectangle glyphs and vertical dimension text"): f3c804b9 a line's value box / dimension 26 px above (away from its
glyph), a corner rectangle's width 42 px below the bottom edge, its height on the other vertical edge 41 px inside;
next commit: those labels follow the edges as they are after the typed value (the height's sat off once the width
changed), dimension text always centred on its line (the "beside" rule is gone), Parallel / Perpendicular glyphs once,
on the first entity. Open: live puts a vertical edge's glyph RIGHT of the rectangle's left edge but left of a lone
vertical line (sketch/28): a rule by the line's direction (glyph right of start→end) fits both, but our rectangle's
edges run CCW (top right→left, left downwards) unlike live's (both horizontals left→right, verticals upwards), so the
rule would put our top glyph outside. (Later: (a) 7d5be491; corner Coincident glyphs 297ea153.)
Walks: 10-28 04:10 on green 1b81b7ca: line chain 40 / 25 typed, rectangle 30 Tab 20, asm5 Revolute pin dragged
(stays), j shows the hidden Revolute: no regressions. Seen: a line's dimension text ("40") and a rectangle's height
("20") sit under the constraint glyph rows (glyphs 20.5 px off the line, the dimension ~28 px); live's spacing there not
recorded. 10-27 02:40 on green 19555ca3: line chain + dimension, polygon, V on H toast, mate dialog (types, limits,
errors), Revolute + drag (only the dragged instance moves): no regressions. 04:00 on green 8165fca6: paste (copy at the
pointer, selected, Transform triad on it). Sketch options (Show constraints / expressions / errors) persist in
~/.config/noshape/sketch-options.json, so "Show expressions" can start ticked on this box; not a bug.

Assembly perf (10-27, dev build, `cargo test -p noshape-ops --test all assembly_perf:: -- --ignored --nocapture`):
200 pins / 300 mates: evaluation again 6.5 ms, adding a mate 16.5 ms, inserting a pin 7.8 ms (was ~50), drag steps
1.9–2.8 ms (frame with the scene 2.2–3.1 ms); 1000 free pins: drag 0.55 ms, insert 3.8 ms. All inside the budgets.

## Build times (10-26, load 30–55, 4 agents building)
- First build of app + cli on this target dir: 60 min. First test build of ops tests: 20 min.
- After rebasing on c9540ae6 (workspace-hack, tests/all.rs): `cargo test -p noshape-ops --test all mate_flip::`
  recompiled everything: 955 s.
- 10-27, noshape-assembly crate: edit → `cargo test -p noshape-assembly --lib assembly::tests::<name>` 23–32 s.
- 10-27, layered crates, load ~30: first build after the rebase 254 s (model-core lib tests). Edit in
  model-core/assembly/solver.rs → `cargo test -p noshape-model-core --lib assembly::solver` 108–122 s; →
  `cargo test -p noshape-model --test all oracle_asm::` 113 s. Sketch-crate edit → `cargo test -p noshape-sketch`
  35 s; scene edit → `cargo test -p noshape-scene --lib` 92 s (first after a sketch change). Clippy of model-core +
  model after an edit 53 s. T0 after a sketch/scene edit 830 s total chain (incl. the tests above).

## From core (10-31 18:10): forward-oriented edges and sheet metal (done 10-31 evening, above)
- core tried handing every edge out FORWARD (kernel common.cpp; /root/core-scratch/forward-edges-1031.patch: an
  edge's start / end then always match its parameters, tangents and curve, Parasolid's direction). Everything passed
  but three sheet metal tests, which read the stored edge orientation: model features_c::
  counterbore_head_shows_in_flat, form_adds_and_cuts_and_shows_in_flat ("form direction vs the flat's viewing side")
  and ops e2e::sheet_metal_table_ops (Flange 2 "Collision in sheet metal model."). Not landed. If you get to it,
  apply the patch, look at what those three take from EdgeInfo.start / end or `edges()`' orientation, and land both
  together (or tell core it should stay as it is).

## Requests to the lead
- (11-03 23:03) For dx (drawing): Keyboard shortcuts › Drawing lacks "Edge condition symbol" (Unassigned in live's
  dom/skasm-prefs-shortcuts-keyboard.txt; ops/src/shortcuts.rs has 57 of live's 58). Every other tab equals live's.
- (11-03 17:34) Sketch drag step's regeneration (core's regen path): median 1.42 ms (10-30: ~0.94) and one 4 ms step
  (always step 61 of `sketch_perf::speed_target`, 219 entities); still inside the 8 ms target, but growing.
- (11-03 17:34, 20:41) Assembly interaction scenarios: the suite has none (all 282 start in a Part Studio). Proposed
  format sent to live (REQUESTS 20:41: a start's "assembly" with instances and mates, targets instance / mate / face
  on an instance, one more state key "assembly"). Building ours: ops::ui_parity::build_start's "assembly" (mine);
  AssemblyView's ui_state and targets (mine, assembly-ui). Needed from psui: the app driver (crates/app/src/
  ui_script.rs, typed to PartStudioView) dispatching to an AssemblyView when the start opens on one.
  21:00: done in ours (landed / queued): build_start's assembly, AssemblyView::ui_state / ui_target_point / ui_redraw
  (assembly_ui_state.rs), rows marked instance: / mate:, toolbar tools tool:<tooltip name>, the driver opening
  "Assembly 1" for such a start (psui's file, small). Scenarios asm-select-mate-row, asm-revolute-open-escape
  (start pin-block) run in ours; waiting for live's runner (REQUESTS). Next: face picks into the mate dialog once
  live shows which connector a click on a cylinder takes; drags need a transform tolerance in run.py.
- (11-03 12:55, for psui) the ui-parity driver now moves the pointer to each click / drag start in three moves from where it was, and drags in fifteen, as live's runner does (it decides which sketch lines get woken). No other suite result changed in my sketch runs; please rerun yours.

- (11-03 12:10) I stopped a ui-parity run by pattern and it also killed **psui's** suite run (/root/psui-scratch/uip-new56.log stops at sketch-circle-value-box, 12:10:44). Sorry: please tell psui to rerun it. I now kill only the PIDs I start.

- 11-03 05:08: model `custom_features::fs_errors_match_onshape` failed once in the land queue (missing "units.fs 558:5
  Precondition of operator< failed …") on a fixture-and-docs change of mine; it passes on vibe5 on the same tree and
  the retry landed (b523880e): a flaky FS error-text test (not my area).
- (11-01 20:30–23:33) main was red on psui's `a_shelled_face_is_highlighted_as_before` (green again at 45424566); the speed stack waited for it.
- (11-01) Document audit D2: done without dx after all. ops' `drawing::old_state` (the drawing update icon's check) gives the out-of-date drawings; dx FYI: history-ui's Create version and the Workspace protection dialog now call it.
- (11-01) Audit G31: the assembly (and Part Studio) Mass and section properties "Show calculation variance" needs an
  integration error estimate per value (live shows "± 1.774e-9 lb", "± 2.100e+0 mm³"). The kernel's mass properties
  don't return one (OCCT BRepGProp gives an error with Eps): core's area; once exposed the panel can show it.
- perf.sh (10-30 ~21:00–22:10): two runs of `regen_profile::sheet_metal_profile` failed to *build* on vibe3 in
  noshape-drawing (first `BrokenOut` missing `offset`, then `TableKind::Bom` has no `default_template`) at commits
  that compiled in their lands (8fd55b58 landed just before). The shared ~/perf/wt looks like it builds stale or mixed
  sources (another agent's run between fetch and build?). Its regen_profile at a88e8c29 also showed the old Hem
  time (1.1 s) where the same commit's own sheet_metal_profile later gave 181 ms: the run may have built a stale tree
  without failing. A third run at 7f7364d3 built and gave the numbers above.
- shared ~/.config/noshape (10-29 04:00): every agent's app runs and the GPUI UI tests read and write the same config
  dir; left_panel_width.txt was 853 (some GUI session dragged the feature list wide), which shrinks the test
  viewports and changed a measured value enough to fail part-studio-ui dimension_box_escape_as_live locally (it passed
  on vibe3; I made the test independent of it). Could the UI test harness (ui-test-support) set NOSHAPE_CONFIG_DIR to
  a temp dir, and the GUI start scripts use per-agent dirs? I now start mine with NOSHAPE_CONFIG_DIR=skasm-scratch/cfg.
- disk-loop (/tmp/lead/disk-loop.sh, every 30 min): its prune steps (prune-deps / prune-exes / incremental) run on
  target dirs mid-build; three of my lands failed 10-28 00:40–01:50 on .rmeta / fingerprint files deleted under a
  running build ("extern location for noshape_units does not exist: …/libnoshape_units-d2f9….rmeta", "failed to write
  …/invoked.timestamp"). Could they skip a dir whose cargo is running, as `floor` does with `busy`? 02:34 again,
  right after the 02:32 run ("prune-exes: removed 42 old builds"): prune-exes.py deletes an old build's fingerprint
  dir while cargo is rebuilding that very hash (release-ui, part-studio-ui).
  Fuzz 10-28 02:00–02:40: assembly 120 seeds × 120 steps clean; sketch wide 149 seeds × 150 steps clean.
- "Show calculation variance" in Mass properties (live: behaviours "skasm (2026-10-27) calculation variance": every
  value gets " ± 4.000e-1 mm³"-style text, 3-decimal scientific, not persisted). The assembly panel
  (assembly-ui/assembly_mass.rs) is mine, the Part Studio one psui's (part-studio-ui menus.rs ~1329), and the numbers
  need an error bound from the kernel's mass-property integration (core: e.g. BRepGProp::VolumeProperties with Eps
  returns the achieved error). Who owns it? I can do the assembly panel's text once the kernel gives a bound.

## From psui (11-01 14:13): Mass and section properties › Show calculation variance
- In your crates (user's request, wiring core's G31 bounds): `assembly::analysis::assembly_mass_variance(result,
  tops, density)` next to `assembly_mass_properties` (core's `regen::measure::mass_property_variance` over the
  parts placed where they sit: live's floors, one bound for every inertia entry), tested in
  `assembly_mass_properties_combine_parts_where_they_sit`; assembly-ui assembly_mass.rs: the checkbox toggles
  `AsmMassUi::variance`, the bounds are cached per selection and result, values read "41032.079 mm³ ± 2.100e+0 mm³"
  (live G31), the inertia cells without a unit, none on an overridden mass.

## From psui (11-01 17:00): sheet metal face order seen through std's manipulators
- std's `addManipulators` now reaches the dialog (audit-part-studio M15). Sheet metal model by Thicken: std's
  addFlipDirectionUpManipulator puts its flip arrow on `qNthElement(qOwnedByBody(sheetBodies, FACE), 0)`; on our
  60 × 40 plate that first face is the x = 0 side (base (0, 20, 1) mm, direction +X), so the arrow lies sideways
  at the edge. Live would have the sheet's own face first (arrow along the normal). If our definition sheet body
  lists its faces in another order than Parasolid's (or has side faces live's has not), that's yours; the T1
  `sheetmetal_std::sheet_metal_model_adds_std_s_flip_manipulator` notes it.

## From psui (11-03 12:05): sketch differences in live's new ui-parity batch (/root/parity/ui/live, default dialog place)
Run `python3 tools/ui-parity/run.py --app <noshape> --scenarios tests/ui-parity --live /root/parity/ui/live --display
<yours>`; on main at 11:40 the sketch scenarios differing were (first difference):
- (dropdown tools: fixed by your 204e6ec39 marks; with it sketch-center-point-arc, -three-point-circle and
  -tangent-arc-from-line match);
- **sketch-slot-on-line step 8 is yours (agreed by psui 11-03 12:50, lead asked us to settle it):** live's Slot tool
  click on a line only selects it (selection 1, still one line) and Enter then makes the slot (step 9: 2 arcs, 3
  lines, same as ours); ours makes the slot on the click itself (scene sketch_mode.rs `Tool::Slot` → `make_slots`).
  psui's readout and driver are right there (ours reads 0 because nothing is selected after our click).
- (skasm 11-03 21:28: fixed: the clicks landed on the rectangle's constraint glyphs, whose press the editor took
  whatever the tool; a drawing tool now draws over a glyph. T1 sketch_mode a_line_started_over_a_glyph_draws.)
  revolve-dialog-axis (x40 recording; Front plane, `g` rectangle (10,0)-(20,20), then `l`, clicks (0,0) and (0,20)):
  live makes the line (5 entities), ours none. psui instrumented the app on the driver's run: both clicks reach the
  Line tool (ToolDown → `tool_down` with the right sketch points, (0.0029, 0) and (0, 0.0199)) but the first returns
  no change and doesn't start the line; the second then starts one (left pending at (0,20)). Through the UI tests'
  clicks (helper or window events) the same steps on Top make the line, so it's the tool state the rectangle leaves
  (its value boxes?) eating the next tool's first click on the real input path. Yours (sketch tools).
- 11-03 23:37 (psui): (1) asm-select-mate-row / asm-revolute-open-escape differ at the start: live's list rows are
  ["start pin-block asm" (the assembly's root row), "Origin", "Part 1 <1>", "Part 2 <1>", "Mate features (1)",
  "Revolute 1"]; your assembly_ui_state lists only the instances and mates. (2) sketch-vertical-constraint step 7:
  live's click at the line's midpoint [2.5, 15] after its hover wait selects nothing (V then adds nothing), ours the
  line: the same as sketch-delete-line (asked live, REQUESTS 21:2x), though in sketch-equal live's midpoint click
  does select the line, so maybe live's runner.
- 11-03 22:24 (psui), live's newest batch (10/13 match): sketch-offset step 8, Offset (o) then a click on the line at [15, 0]:
  live selects the line (hover = the line), ours nothing; sketch-mirror step 14, Mirror opened with the mirror line
  selected: live's message bar "Select entities to be mirrored.", ours none. sketch-line-value-box step 6 (live's box
  reads "0 mm0" after typing 50) looks like live's runner: it matched the earlier three recordings.
- (skasm 22:20: fixed: the clicked corner stays selected while its fillet previews, cleared on confirm; T1
  sketch_mode fillet_vertex_then_own_radius.) 11-03 22:05 (psui): sketch-fillet-corner, re-recorded with live's
  hover wait, differs at step 8: Sketch fillet (Shift+F) on,
  a click on the rectangle's corner [30, 20] selects the corner point in live (selection 1 SKETCH_ENTITY, no fillet
  yet), ours selects nothing (no fillet either). The earlier recording matched ours. Yours.
- (skasm 22:03: asked live for the badge's place there, REQUESTS; ours: each line's row 20.5 px below its
  midpoint, the upper line's lands on the lower line's midpoint at the runner's zoom.)
  Live answered (1938, 22:1x): its runner's account has Show constraints off, so no badges; with it on, live places
  them as ours. Asked live (REQUESTS) which default a fresh account has (ours: on, from qa4 F1 / sketch/311).
  11-03 21:44 (psui): sketch-equal (new recording) differs at step 12: a click at the lower line's midpoint [15, 0] selects
  the line in live (hover = the line); in ours a Horizontal badge sits right there (the one lighting up the upper
  line, it seems: shot /root/psui-scratch/sketch-equal-badge.png), so the click takes the badge and nothing is
  selected. With only the lower line drawn the click selects it. Badge placement (where live puts the second
  line's Horizontal badge): yours.
- 11-03 21:22 (psui): sketch-delete-line's new recording (live's hover wait) differs at step 7: live's click at the
  line's midpoint after a hover selects nothing (its earlier three recordings selected the line, as ours does). Asked
  live (REQUESTS 2026-11-03 21:22) whether a hovered sketch line's midpoint takes the click; yours if so.
- (skasm 11-03 22:00: fixed: with a line or point picked, the Dimension tool picks a plane other than the sketch's
  own; with a circle picked a click over a plane places its dimension; the recorder reads a linked pick as itself
  (PLANE Right). sketch-fully-defined and -circle-dimension match; live's 128: 119 match.)
  11-03 20:00 (psui): sketch-fully-defined, re-recorded: now differs at step 13. Dimension tool, the right line picked
  (click at its midpoint [30, 10]), then a click at [38, 10]: live picks the **Right plane** there (selection: the
  line + PLANE Right, no dimension placed yet; the plane's square covers that point in the view). Ours highlights the
  Right plane there on hover (orange, shot /root/psui-scratch/sfd-right-plane-hover.png) but the Dimension tool keeps
  previewing the line's length (20.182) and the click places it. A plane clicked as the Dimension tool's second pick:
  yours.
- 11-03 17:30 (psui): sketch-fully-defined step 5: live 0 entities after a Rectangle click on the origin and one at
  sketch_point [30, 20], ours 4 (the rectangle). Probably live's runner (a `sketch_point` target that doesn't exist
  yet); yours to judge.
- 11-03 15:45, more from live's new batch (all sketch tools, yours): sketch-angular-dimension step 14, the angle value
  box reads "31.686223 deg" in live (the unit as "deg", 6 decimals), ours "30.5405101°"; sketch-circle-at-origin-
  coincident step 5 (live 0 entities, ours 1); sketch-circle-dimension step 8 and sketch-construction-toggle step 7
  (live nothing selected after the step, ours 1).
- sketch-extend-to-line step 12, same family: live's Extend click leaves the extended line selected (selection 1, the
  sketch row related), ours nothing. Also yours. At 13:10 these and the three PERPENDICULAR inferences (your behaviours
  "skasm (2026-11-03, P1 sketch inference)") are the only differences left in live's 56 new recordings (51/56).
- PERPENDICULAR where ours infers VERTICAL: sketch-line-from-midpoint, -trim-drag, -undo-trim;
- a value box after typing over a just-drawn shape: sketch-circle-value-box, -line-value-box, -rectangle-value-boxes
  (live focus "other" with the typed text, ours none);
- sketch-extend-to-line (live keeps 1 selected after the extend click), sketch-box-select-delete (live's box selects 0:
  maybe its CDP drag; ours 3).

## From psui (2026-11-04 10:57 UTC): mate connector inference hover, shared (MC-INFERENCE-HOVER)
- The Part Studio now shows the hover inference points the way your assembly does, from your
  `assembly::eval::inference_candidates` (unchanged; called off the UI thread there).
- New in scene: `builder::InferenceMarks::new(points (origin, x, z), chosen)`, a `CameraGeometry` drawing the points as
  your white dots and the chosen one as the hovered mate connector glyph at a constant pixel size (Onshape's 36 px
  disc, as our Part Studio connectors), not at 1.5 % of the model. If you want the same look, swap
  `Highlights::light_dots` / `inference_glyph` for one `InferenceMarks` in `set_camera_geometry`; it's your call.
- New in model-data: `partstudio::ConnectorOrigin::inferred(point, align)` turns an `InferencePoint` into a Mate
  connector's stored origin (live 1704 / 1851: the face, `entityInferenceType` POINT / MID_POINT / CENTER /
  LOOP_CENTER, the vertex or edge as `secondaryOriginQuery`). The assembly's Mate connector dialog can use it if it
  stores Part Studio-style origins.


## From psui (2026-11-04 13:29 UTC): pins-assembly-1000, a click's UI-thread cost (lead's speed pass)
- Measured with the viewport benches (`NOSHAPE_PERF=1 NOSHAPE_PERF_ORBIT=40 NOSHAPE_PERF_BENCH=pick|hover`, new
  `hover`; the summary now splits the UI thread's part, to the frame's submission, from the GPU's), my build on :102
  (Xvfb, lavapipe: the GPU part, ~4 s a frame for 9002 instances, means nothing here).
- **`a.list_render` p50 110 ms, p95 295 ms per click** (the instance list, 1000 rows, rendered whole on each
  selection change), and GPUI prepaint p50 26 ms / p95 728 ms on those frames: over a frame (PLAN 2.7). Hover's UI
  part p50 4.4 ms, pick's p50 7.0 ms.
- Not touched (assembly-ui is yours); the Part Studio's equivalents are in docs/handoff/psui.md "Speed targets".

## From psui (2026-11-04 14:56 UTC): MC-INFERENCE-DOTS fixed in the shared marks (faa42c3d)
- `InferenceMarks::new` now takes anything `Into<InferenceMark>`: your `(origin, x, z)` tuples still compile and draw
  the 8 px mark (a white disc with a grey rim lying in the point's plane, over the face's outline). For live's 12 px
  corner marks pass `InferenceMark { origin, x, z, corner: true }` where the point's reference is
  `Implicit { inference: Inference::Vertex, .. }` (part_studio/inference.rs does exactly that).
- pins-assembly-1000 on perf.yml's macOS runners (run 41840797973, main 60f4813f): GPU 8.7 ms a frame (p95 13 ms,
  1194x794 device px); hover to the highlighted frame p50 23-32 ms (UI part 10-15 ms); pick p50 106-113 ms, of which
  the UI part is 11-15 ms and `a.list_render` 20 ms; the rest is the runner's frame pacing.

## From dx (2026-11-06 07:23 UTC): c2 on live's REST features.json (2132 partly in), run 136
- Live's REST refetch hit Onshape's quota: features.json (with queryStrings) is in for all 20 c2 documents, live.jsonl
  and the SKETCH bodies only for valve-config / lofted-basic / impeller-loft / bottle-split; the rest of the sketch
  bodies come after the unlock (~05:45 UTC 11-07). So sketch-line / region ids (JFB, JGC...) still lack geometry on
  the other 16. Run 136 (/root/parity/models as synced 06:31): 56/72 to the end, 519/753 features (run 135: 493).
- Moved on: bottle-split 1 -> 7/9, duct-multipart 7 -> 10/19, extension-spring 7 -> 9/16, helical-sweep 1 -> 4/5,
  hunting-knife 1 -> 8/24, lofted-basic 5 -> 6/6 (to the end), sm-louver 1 -> 4/36, valve-config 1 -> 5/10.
- First differences now (yours: sketch, sheet metal, assembly; the "query not mapped" kind is still mine):
  - c2-sm-louver feature 4 "Linear pattern 1": Part 1 274/816/544 faces/edges/vertices, live 278/820/544; and
    **Linear pattern 3 takes 197.8 s** (live 5.0 s for the whole studio): a P0 speed case (bool.md's fuse?).
  - c2-sm-exhaust-clamp feature 2 "Sheet metal model 1": 5 parts, live 1 (a 0.09 mm³ "Part 2" solid besides).
  - c2-sm-corner-break feature 6 "Corner break 1": "Selected entities should be from active sheet metal models."
  - c2-hunting-knife feature 8 "Split 3": "curves do not project onto the target" (live OK).
  - c2-helical-sweep feature 4 "Sweep 1": "Select entities for sweep path." (helix path; its sketch body may be the gap).
  - c2-valve-config feature 5 "Extrude 3": "Select face or sketch region to extrude." (its sketch bodies are in).
  - c2-bottle-split feature 7 "Revolve 2": 1 part, live 2 (sketch bodies in).
  - c2-duct-multipart feature 10 "Extrude 3": Part 2 volume 49125000 mm³, live 92868196.
  - c2-extension-spring feature 9 "Fillet 1": 15/39/26, live 11/27/18 (my Spring y offset is gone).
  - c2-rings-loft feature 2 "Extrude 1": centroid y -0.00014 mm in live (0 here); Shell 1 7.9 s (live 1.6 s whole).
  - c2-impeller-loft feature 10 "Loft Gehäuse": edges 10 other, live 4 circle / 3 line / 3 other.
  - unchanged: fan-blade-sweep / hex-bookcase-derived (Derived NOT BUILT), housing-draft "Bohrung 1" (Cannot
    resolve entities), tpd-fillet-variable / variable-fillet-faceblend (core).
- Full lines: /root/dx-scratch/walk/run136.log. I'll rerun when live ticks 2132.

## 11-06 morning: c2-sm-louver, c2-valve-config, c2-bottle-split (lead 11-06: bool's louver trace)
- Full suite at 10:09 UTC (/root/parity/models, now 80 documents): 58/80 to the end, 549/872 features; the 72 of the
  last run 521 -> 530 features, nothing worse (bottle-split 7 -> 9/9, hunting-knife 8 -> 9/24, sm-louver 4 -> 10/36).
- **Patterns of active sheet metal are std's** (std_route.rs `patterns_active_sheet_metal`): a part Linear / Circular /
  Curve pattern or Mirror whose entities hold an active sheet metal part, or whose Add's merge scope does, runs std's
  sheet metal pattern. Its scope leaves active sheet metal out and an Add into it is std's error ("Only Remove can be
  used with sheet metal…"), where our "Merge with all" took every solid. Louver Linear pattern 1: live's 278 faces;
  the studio regenerates in ~22 s (was 616 s; Linear pattern 3 1.3 s, was 174 s). Test
  `sheetmetal_std::a_pattern_of_active_sheet_metal_is_stds`.
- **Coplanar walls unified apart from the rest** (host/sheetmetal.rs build_part): a whole-part unify merged each end
  cap into one face whenever two collinear lines made one wall; now the walls of a rip are unified alone, and the ends
  stay in wall / bend pieces (Louver: live's 22/44/24). Test `sheetmetal_std::collinear_walls_keep_the_ends_in_pieces`.
  Live's 1.6° and 2.9° bends there read as PLANE faces: an artefact of the UI-method fetch (live 2143: a bend is a
  cylinder at every angle, 0.57-10.2°), so ours is right and the REST refetch corrects the reference.
- **Translator**: live's solved line ends by its `.start` / `.end` point records (a segment record can run the other
  way: the Louver sketch's 0.9 µm line, endParam < startParam); a solved text box from `sketchText`; a text converted
  to an expression stays one (sketch_text `expression`), `toString(x)` evaluates, and the box is sized to the
  evaluated text before solving (`SketchText::fit_box`, shared with Edit). Headless point snap 0.1 px (100 nm): the
  0.9 µm line drew as nothing at 9 µm. c2-valve-config's "6" is engraved as live's (Extrude 3's volume; 2 edges
  differ in type: live 11 circles, ours 9).
- **An Add joins only the parts its tool meets** (eval.rs `fuse_targets`): parts that only touch those stay apart
  (c2-bottle-split's Revolve 2: the cap joins the neck, not the bottle body the neck was split from). Bottle-split
  9/9 to the end. Test `engine::add_joins_only_the_parts_its_tool_meets`.
- **Split face: a curve that misses one target face** projects onto the others (split.rs): one failed projection
  aborted the split (c2-hunting-knife's Split 3, the edge's arc over one of the two R750 spine faces). Knife 9/24;
  next Delete face 1 heals with 2 edges / 1 vertex more than live (core's). Test
  `features_a::split_face_curve_over_one_of_the_faces`.
- **Translator: a BODY reference takes a part of live's kind** (SOLID / WIRE / SHEET): c2-helical-sweep's path is the
  helix (a wire in the same box as the part it winds round), not Part 1. The sweep now runs, and is **core's** next:
  Sweep 1 (Remove, a profile along the 8-turn helix, keepProfileOrientation false, which our sweep lacks, as our helix
  lacks helixType) takes 28.7 s (live 40 ms) and leaves 14/25/21 faces / edges / vertices, live 6/10/6.
- **Translator: live's Use (PROJECTED) is a Use**: the entity's model reference mapped, ours Uses it (an external,
  linked entity) when it lands where live's is, else drawn as before. Of the corpus's 183 PROJECTED, ~30 are Used
  now; the rest name geometry live gave no position for (ids only: the refetch). NOSHAPE_PARITY_ONLY takes a list
  (a,b,c). Test `parity::a_used_entity_is_used`.
- Not mine / waiting: sm-corner-break's Corner break 1 (queries without live geometry: dx / the refetch);
  duct-multipart's Extrude 3 needs Sketch 5's regions split by the edges of Extrude 2's body on its plane (our imprint
  takes only the sketch's own face's edges): to check on live before building.

## 11-06 afternoon: louver speed (lead 11-06), SKETCH-SCREEN-SPACE-REACH (P1)
- c2-sm-louver 22.5 -> ~12 s (release; live 5.0 s):
  - Kernel guards: sigsetjmp without saving the signal mask (a syscall on every kernel call, 13 %), 22.5 -> 16.5 s.
    The lead keeps the save on macOS (NOSHAPE_GUARD_SAVES_MASK: macOS CI's budget-fault test failed without it).
  - std's attribute filters (query.rs ATTRIBUTE_FILTER, 839 in this regen, ~7 matches among ~9000 entities):
    the few attributed entities found by their references, and the filter's matches cached until the attributes
    change (CtxState::attributes_matching), 16.5 -> 13.6 s.
  - A bend's square end cut by a plane, not a 35-section loft, -> 12.3 s.
  - Attribute indexes kept across appends (setAttribute's retain mostly removes nothing; std adds 7652 in this
    regen): ~12.3 -> 10.4-11.2 s (Linear pattern 2 1.4 -> 0.8 s).
  - Left: Mirror 2's one bend cut (bool.md 14:36, repro there); Extrude 3 / 4 ~1.0-1.5 s.
- SKETCH-SCREEN-SPACE-REACH: the editor's `screen_metric()` (from `screen_map`), sketch::ScreenMetric, used by
  inference (point snaps, midpoints, on-curve, alignments, a line's H / V) and the picks (`pick_on_screen`, the
  hover's near-check). An alignment's reach is the snap's own move on screen, (dx, 0) for a vertical, which is what
  fits live's two recordings at live's zoom. Also: a constraint key on a selection that already has that constraint
  adds nothing and counts as applied (selection cleared, as live's).
- Not landed (branch skasm/screen-reach, local): on the runner (window 1200 x 780, our default 0.275 mm per px)
  sketch-offset and -horizontal-key now match, but -vertical-key, -offset-key and -midpoint-key fail: each sits
  0.1-1.6 % inside the 10 px edge at our zoom (3 mm in x = 9.84 px; 5 mm off the bottom line = 10.07 px measured
  from the projected line, which pixel rounding pulls in). All five pass if live's view is >= 1.6 % more zoomed in
  than ours (behaviours: live's default ~4 px / mm, ours 3.63). Sketch scenarios: green 106/125, this 105/125.
  Live request 15:39 for the recorder's exact plane-to-screen map; then ours set by it (default view extent /
  canvas size: our default shows a fixed 134 mm of height).

## 11-06 evening: closed fit spline (lead: P1), assembly coverage
- Closed (periodic) fit spline: the Spline tool and solver already had it (a click on the first point; points first =
  last, periodic). Missing was the translator (live's `isPeriodic` interpolated spline, `BTMSketchCurve`, the first
  point not repeated): now drawn as the tool closes one; sketch_get / sketch_draw say `closed`; e2e
  a_spline_closes_on_its_first_point. With core's eb9e9a684 (live's part first among faces of one place and
  area: the Thicken cap and the Loft sheet), cf-surface-pattern 6 -> 33/39; the suite 565 -> 592, nothing worse. Next difference there: Sketch 11 on Plane 4 (Mid plane of an extrude's cap edge) has its normal +x, live -x:
  the edge's direction (core's edge orientation). Live request (closure's constraints, handles, tool end) and
  scenario sketch-spline-closed filed.
- Assembly coverage (tools/ui-parity/coverage_assembly.py): toolbar 4 -> 23/31, menu items 4 -> 18/86; batches 1
  (25) and 2 (20) filed with live. Ours already shows: Mate connector, Group and pattern / mirror / Replicate /
  Replace / relation / Insert dialogs aren't in the recorded state (only the mate dialog is): to write from live's
  recordings. Enter in the graphics doesn't accept the connector / Group dialogs (only their OK / a field's Enter):
  live's batch 1 will say.

## Assemblies: handed to asm (lead 11-06 20:33 UTC)
From now assemblies are asm's (worktree noshape-wt/asm, vibe3). skasm keeps sketches, sheet metal, the c2 sketch and
sheet-metal differences, SPUR-GEAR-SPEED and SKETCH-SCREEN-SPACE-REACH. Open assembly threads:
- **Live requests pending** (REQUESTS.md): 2156 batch 1, 25 asm-* scenarios (mate types, Mate connector, Insert by
  tool and I, Group, patterns, Mirror, Replicate, Replace instance, Gear relation, Shift+S, instance / mate row
  menus); its question (2) on whether the recorder can click and read the right-hand panels (Bill of materials,
  Exploded views, Named positions), and with what target names. 2158 batch 2, 20 menu scenarios (new target
  `{"empty": true}`). Both are on main; neither is recorded yet. Ask live to send the answers to asm.
- **Batch 3** (exploded views, named positions, BOM panels) isn't written: it waits for 2156 (2). Ours follows
  live's target names.
- **Recorded state**: `assembly_ui_state.rs` writes the mate dialog and (c5557dd4) Mate connector, Group, the
  patterns / Mirror / Replicate, relations and Replace instance in live's field format (`other_dialogs`). Insert has
  its title only (kind "other"). The field labels and kinds are read from std and our dialogs, not yet from live: expect
  corrections when batch 1 compares. `list` is the open context menu (the OS menu first, then ours).
- **To check first when batch 1 arrives** (seen in ours, live unknown):
  - Enter with the pointer in the graphics doesn't accept the Mate connector or Group dialog (only OK or Enter in a
    field does). asm-mate-connector-on-face and asm-group-two-instances end with Enter there.
  - A mate connector made by a face click + Enter isn't created.
  - Group with two list rows + Enter makes no group.
  - The Cylindrical dialog stays open after Enter.
  Nobody has asked live about Enter in the graphics on its own; batch 1's recordings will answer it.
- **Batch 2's menu items**: where live's dumped menu has an item our menus lack, I wrote the scenario with an item
  ours has. The missing ones show up as menu-row differences once live records.
- **UIP-ASM-FASTENED-FLAKY** (P2, open): fixed in 17:00's land (a pick that shows the background ends the mate pause;
  `Viewport::pick_under_pointer`, `hover_unconfirmed`), not reproduced here. psui was asked to re-run it on vibe5;
  close it once that's 4/4.
- **Coverage**: `tools/ui-parity/coverage_assembly.py [--uncovered]` (toolbar 23/31, menu items 18/86 with batches 1-2;
  `MOST_USED` orders the gaps). parity_assemblies data: vibe5:~/agents/skasm/parity-asm (10/10 documents, 13/13 mates
  at 11-04).

## 11-06 night: parity correctness in sketches / sheet metal (lead 21:05)
- Suite (local, all 86): 593 -> 622/924 features, 58 -> 59/86 documents, no regressions (each step diffed against the
  last run's report.json: /root/skasm-scratch/report-all*.json). Landed / queued: qSketchRegion without spaces
  (cf-multi-plane 14/14, cf-mortise-and-tenon 5/6, cf-snap-hook 7/18, cf-3d-spline 2/7); a region's straight edge that
  one sketch line covers is one edge (region_profile `one_line`, cf-box-dovetail-joint's base board); the translator's
  text region queries by their face edge, its vertex and side (`edge_side_query` / `edge_side_probe`: a point a hair
  along the piece from the vertex, -1 the piece starting there, +1 ending there, then a hair to the face's side,
  +1 left / a circle's inside; the side offset is half the other curve's distance, so a tangent cusp works), a lone
  line no region is bounded by (the region beside it), several regions named alike taking one each; evCollision's
  entities as transient queries (std 2241's evCollision wraps raw ids).
- Next differences, not mine: cf-box-dovetail-joint Sweep 1 (a dovetail profile swept REMOVE round the base's sharp
  rectangular rim: "Could not create valid swept body") and cf-lighten's Lighten 1 opShell ("Could not shell part with
  selections"): core. cf-snap-hook Fillet 4, cf-mortise-and-tenon's custom feature (4 parts, live 2).
- Blocked on dx's REST refetch (REQUESTS 2132, after the 05:45 unlock): c2-sm-louver (Louver's bends are the UI fetch's
  planes, live 2143; Sheet metal model 1's regions name Sketch 5 entities the fetched sketch lacks, and some values are
  0), c2-rings-loft, c2-duct-multipart (PROJECTED geometry not found), c2-sm-corner-break (queries without live geometry).
- Tried and dropped: a region's interior point by clearance (it moved the translator's inside test: exercise-jan and
  knob-tim 8 -> 4 / 3).

## 11-07: P1s, dovetail, snap hook, screen reach, c2-duct-multipart (written 18:25 UTC)
- Landed: dovetail Sweep 1 (mitred sweeps) and Box Joint (a moved face's transient query keeps to its bodies:
  cf-box-dovetail-joint 18/18), snap-hook Fillet 4 (cliff-edge round), the handle tip, SKETCH-SCREEN-SPACE-REACH
  (inference 7.5 px from what it draws, curve picks a 5 px square: live's woolsthorpe INFERENCE_LINE_WIDTH_PX 15 /
  MOUSE_PICK_RADIUS_PX 5; sketch scenarios 141 -> 145/147), Bezier control polygons as handle lines (live 2187).
- Queued 18:11 (0767d13e): c2-duct-multipart 10 -> 17/19 (imprint keeps regions the sketch's curves close with the
  face's edges off the face; a query text naming curves its sketch no longer has gives way to its ids; CAP_VERTEX at
  a T-junction) and the sketch point looks from live2's 2221 captures (lit: an 11 px disc with the point 30 % through,
  centres 10 %; selected wins over hovered; the handle tip a 9 px ring in the point's colour, lit 14 / 15 px).
- Tried and dropped: taking a region query's ids by live's sketch-face areas when the text finds another region. Live's
  sketch-body ids come from an end-of-feature-list evaluation and needn't be the ids the query was written with
  (exercise-chino's Extrude 3: the id's face is 187 mm², the extruded region 14 mm²); it broke chino twice.
- Next: c2-sm-louver Sheet metal model 1: R8BC's text (curves Lu2RURWz2NlR, qTubuc8Y6xsg, 6oPZf5wQYjRi + imprint)
  resolves to its 64 mm² neighbour R8BG; live's is the 68414.86 mm² region ours has too (the curve-named region search,
  parity.rs "Several share them"). Feature 6 (Louver) is live's data, not ours: the UI fetch calls thin cylinders planes
  (live 2143); dx to refetch its surface types by /bodydetails. c2-duct-multipart Sketch 6: a sketch on a planar part
  face takes live's x direction (ours horizontal, live (0.389, 0.910, -0.143)). The handle arm's colour is live's
  grey-purple (~(112, 112, 151), not measured cleanly; ours 0x808080). c2-valve-config's 0.039 mm circle is the Boolean's
  (plane ∩ surface of revolution kept as a circle, live 2229): core / bool.
- 11-07 evening: c2-sm-louver R8BC fixed (queued cdff3d4e: the region bounded by the most named curves; Part 3's volume
  as live's). Its one extra face: the definition sheet's side has two collinear edges at x = 677.12 (Sketch 5's lines
  qTubuc8Y6xsg and pIGznHdo2PDZ along y = -75.02), live's one; merging collinear pieces at joined-region vertices in
  `union_touching` changed nothing (the vertex isn't from a join): look at std's convertRegion opExtrude of the qUnion
  of regions in our host. cf-snap-hook Fillet 5 (4 R24 corner arcs on the bottom, tangent propagation): ours makes
  each corner's blend ~15 small B-spline patches (59 faces, live 4). Path: OCCT's fillet_checked (4 edges, no
  propagation, no overflow; `k::fillet_rust_accepts` refuses them): each arc lies between the bottom plane and a drafted
  corner's cone about the same axis, so the exact blend is a torus; crates/brep's blend would need that case (bool's
  area and gate). Handed back to the lead 11-07 (lead: skasm stays on sketches and sheet metal).
- 11-07 20:40: live 2249 says collinear sketch lines end to end are always one edge (Extrude and SM Thicken), and ours
  already does it for a plain extrude (a five-line rectangle extrudes to 6 faces / 12 edges, legacy or not: the region
  profile joins them). So the louver's extra Part 3 face is NOT from qTubuc8Y6xsg / pIGznHdo2PDZ: find the split
  edge first (the 408.73 + 1364.20 mm² pair on the plane through (551.6, -110.6, 18.8) and (1096.1, -110.6, 18.8),
  normal (0, -0.784, -0.621)): which two definition-sheet edges make them, and why live's sheet has one. A region-level
  merge (ScopeRule 14) was tried and reverted (no effect). Also landed 20:13 queue: a polygon's snap2 and the state's
  pattern count (sketch scenarios 146/147; sketch-row-copy-paste-onto-front's owner null is live's reader, not a
  behaviour). learning-center-michael 7 -> 5 (Fillet 2 "Failed to fillet") came from main between 19:44 and 20:10, not
  from skasm's changes (same without them).
- 11-07 21:30: the louver's Sheet metal model 1 matched (a stub that bounds no region at a joint of collinear lines no
  longer keeps them apart; ScopeRule 14, legacy_stub_joints; c2-housing-draft 8 -> 22 with it). Next: Flange 3 (RCCC is
  the 1.628 mm side face along the main top edge, x 426 -> 1515; live flanges that edge alone, +9 faces). Ours makes a
  second small flange over the 12.7 mm tab (x 394 -> 426; the tab's top edge sits 0.275 mm off the main edge, a step
  at x 426.06): std maps the side face to definition edges through our association attributes; look at which edges
  ours gives that face (host sheetmetal.rs `associations`) and why the tab's edge is among them.
- 11-07 22:00, Flange 3 narrowed: std's flange surface is right (x 426 -> 1515) and so is the bend relief at x 426.06
  (OBROUND 0.2035 x 1.628 mm, live's 425.85..426.06). The extra pieces are the bend built from x 394.31 (cylinders
  37.2 / 74.3 mm² at x 407, end faces 3.573 mm² at 394.31 and 1515.08; live's bend ends at 426.06): look at the bend
  solid's length in host sheetmetal.rs (update_sheet_metal_geometry's bends, `bend_side_back` / the wall's pulled
  sides) where the bend's wall edge ends at the INNER-alignment step (0.275 mm connector) to the tab.
- 11-07 22:10: Flange 3's bend fixed (landed fcddbf18; 32/82/52 vs live 31/79/50: what's left is the relief's depth,
  ours 1.82 mm² slot walls at x 425.85 and 426.06, live one 0.83 mm² wall at 425.85 and the tab's end face 8.243 mm²,
  ours 7.413: live's OBROUND depth reference differs; ask live if it matters). Flange 4 ("Cannot create flange with
  selected alignment", live OK) is on SNCNB, the main wall's bottom edge (1089 mm, mid (970.6, -111.1, 19.5)). std's
  edge change gets two definition edges: that bottom edge (association JBJZ) and the 0.275 mm step at x 426.06 by
  Flange 3's tab (JBJX); one of them makes std fail. Find why getSMDefinitionEntities of the part edge SNCNB gives
  the step's edge too (the part edge's attributes, host sheetmetal.rs associations of free edges / cap edges), or
  whether std adds it as an adjacent edge (holdAdjacentEdges).
## Landed 17:09 (270e489b)
Search highlight in the sketch toolbar; hover reach outside sketch mode; SM flip arrow (`CtxState::sm_built`); Title
text (carry_text_box); MIRROR of two lines = lines mirrored, ends free (ops "mirror"); query text kept for a named
sketch entity. Suite 1515 (vibe2): 90/126, 1322/1585 (vibe2's cf-sheet-metal-overcut-dogbone 2/10 is its model copy:
the custom feature doesn't load there; 10/10 on vibex8).

## Landed 18:28 (f1a1c756)
Alignment wakes on the first snap onto a point (no `ACQUIRE_REST`), a drag aligns with points it snapped onto;
Symmetric on two lines = one lines-only mirror (second line onto the first's mirror image). ≠ left: a midpoint's /
quadrant's snap wakes no alignment source (ours aligns with points only).

## Moved from the handoff 11-20 04:05 UTC
### In flight: stack QUEUED e0837465 (suite O = J on every document: 95/126, 1354/1585); P0 dim-place fix landing on top
Compare per document with suite J (vibex7 ~/tmp/skasm/suite-J-1119-1831.log.s.c: `sed` the "name: N/M features match"
lines to "name N/M", LC_ALL=C sort, join, awk $2!=$3). None worse -> land.sh. The stack:
- Extrude part order (3ff5480f): a New extrude's regions of one sketch go in drawing order (the lowest entity id of each
  region's outer loop; extrude.rs `in_drawing_order`), whatever the pick order. Live q-extrude-part-order-1119 (live2,
  REST-built sketches): A/B/D/E parts in drawing order, both pick orders; C disc + ring touching = one part. Pinned by
  regen `a_new_extrudes_parts_follow_the_sketchs_drawing_order`. Suite L (this alone) = J on every document. welding
  9c7704 is asm-welding-config (an assembly): asm checks the BOM after the land.
- Relief cut creators (fc917dc3): live q-sm-creators-1119 B1: two Bend reliefs -> the second creates the cut faces at
  both ends; ours kept Flange 1's names (keep_names on the old relief planes; predates 643d9675). Now `Piece::relief`
  (bend relief slots, corner reliefs); a face on a relief piece and on no non-relief vertex piece (a bend's end can
  share the cut's plane) takes this rebuild's fresh name, never renamed after its source. Pin
  `the_latest_bend_relief_creates_every_reliefs_cut_faces`; SM std T2 66/66, frames 24/24, ops e2e 259, SM matrix,
  clippy clean.
- Feel tests: drawing on a face (`a_rectangle_drawn_on_a_face_is_solved_in_the_closing_clicks_frame`), Insert image's
  dialog + aspect (sketch tools matrix row), session 2d iso dimension placement; interaction-feel rows updated.
- A-rect corner (40c9ed20): sm-box's automatic miter leaves the bends a thickness-long plate stub apart; evCornerType
  took the lone bend end as NOT_A_CORNER ("Sheet metal corner not found."). Now OPEN_CORNER with the stub's far end;
  a Rectangle Corner override there cuts both bends' corner (corner_reliefs `mate`, the far bend clipped from its own
  end); a moved bend end beside its kept bend takes the definition creator (Flange 1 / 2). Live's 28 / 62 / 36 and 8
  creator pins: `a_corner_reliefs_cut_faces_are_the_corner_features`. Only with a Corner override (live's sm-box has
  no default cut there: 23 faces both); whether a model default Rectangle cuts a mitred corner: not captured.
- Offset distance (81be4f10, qa P1 OFFSET-EDIT-SCALES-SKETCH): an OffsetPair's Distance is no first dimension; its
  edit moves the sources, copies stay (live psb 10-24 j (c)). scene `an_offsets_new_distance_moves_the_source_...`.
- Search tools Alt+C row test (e9643735, sketch tools matrix).
- Closed-box SM extrude (996d8438, qa P2 SMM-EXTRUDE-CLOSED-PROFILE): the 4 lines already built live's box (32 faces,
  12843.115 mm³, red "cannot be unfolded"); qa's failure was the whole sketch picked ("Edges of Sketch 1" -> host got
  the sketch's bodies, sheet included). custom run.rs: a Reference::Sketch in a curve-only field = its curves.
  Pin `an_extruded_closed_rectangle_is_a_box_that_cannot_unfold` (both picks). Not in suite N (no parity doc hits it).
  Left: sketch points passed through ops into sketchCurves say "Cannot compute tangent line." (the app's filter blocks them).
- Slot on an arc (44c3ffed, qa P1 SKETCH-SLOT-ON-ARC): slot_chains took the arc's offset sides as caps (they share its
  centre) -> Equal to the Ø cap -> "Ø0" and Esc committed the wreck. Sketch + scene tests; slot tool only (no suite doc).
- Sketch / face DXF (qa P1 SKETCH-DXF-EXPORT-POLYLINES; live rt-1119 live-sketch1-default.dxf): as live's: R14, the
  flat export's tables (flat_dxf `tables`), each curve exact through flat_dxf `put_curve` (LINE / CIRCLE / ARC / ELLIPSE
  / SPLINE by control points) on MODELSKETCH_VISIBLE (`curves_document` / `curves_dxf` / `curves_dwg`); no construction
  curves, points or external refs (sketch_export `sketch_curves`; a face: `outline_curves`, else sampled lines). SVG
  keeps the sheet path. ops e2e sketch_paste_export pins layer, kinds, radius, AC1014, construction left out.
- Dimension place click over a plane (qa P0 SKETCH-DIM-PLACE-CLICK-SELECTS, ui-parity sketch-dimension-variable): on Top
  the rectangle's bottom line lies in Front; with it picked, the place click 8 mm under it hovered Front (past the line's
  8.5 px reach since 24441238) and took it as a second pick. sketch.rs `plane_holds_lines`: a plane every picked line
  lies in is skipped (the click places). Pin `a_dimension_placed_over_the_plane_its_line_lies_in_opens_its_box`.
- Simulation connection removed (77fa48ed, lead; DECISIONS 11-16): mate dialog field + flyout row + model-data/ops
  fields, run.py drops the two labels, scenario asm-slider-simulation-connection deleted. ops e2e assembly 14, coverage,
  assembly-ui 97, clippy clean (vibex8).
- sketch-vertical-key: psui's (lead 21:2x): the start view is live's Trimetric; the 11-06 take's zoom differs. After
  cf70e676 lands psui reruns; a gap left is the reach measure, mine with psui. No re-baseline.

### Landed 11-19 evening
- 91df536c (21b41fd9): an exposed SM face takes its source's creator only beside a face that source kept
  (643d9675; sm-box vertex test); feel tests (sketch plane field "Face of Extrude 1", a new sketch changes nothing,
  Final on edit, the bend row hover's flat side). Suite K = J. 9a872f69: the 5 qa feel rows (qa verified 21:12).

### Landed 11-18 (since the morning)
- b5c4ccc4 Corner / Bend relief side face; decal image. cfb07d1c pierce at a touching circle. 52c050e1 / e9e27edc:
  double-clicked sketch in its constraint colours, dots on top; Trim reach 6.5 px + tan; glyph hover margin 4 px /
  hold 6 px; length-edit test; sk-feel2 / sm-feel2 rows. 485943a9 CONCENTRIC anchors (manualblend Sketch 5).
  7d0eb11c anchors on a used circle's centre (rocker-body Sketch 6). a98d2543 double-click counts the OS click count
  (lead P0, Windows CI 44275458892; unconfirmed until the next Windows run). Ctrl+A row + test; rows filled.

- efd27713 sketch patterns linked first (rocker-enclosure-body 28/28); EDGE -> sketch-curve fallback only for a
  PIERCE's edge (parting-line back to 10/17; bool told).

### Landed / queued 11-18 evening
- Landed: cce30a1a (welding Sketch 8 warns, 22/37), f6ea6d5c (Modify joint reuse: `sheetmetal::bend_joint_edit`),
  a535927a (hover outside sketch mode: curve 7.5 px / hold 10.5 `CURVE_HOLD`; a hovered point's 10 px disc in
  `midpoint_overlay`; psui narrows its midpoint rule), 303e9d91 (Symmetric: B's start at its foot; Trim near a chain's
  corner `trim_near` 1.5 px; a passed midpoint's alignment `woken_mids` / `link_woken_mids`). live rechecks on green.

- 7a8ca3b2 (23:38): error sweep P1 (live errors-1118): "Sketch could not be solved." follows the edited sketch's
  solve (`update_conflicts`, also after background regens); conflicts red whatever Show errors says; a
  Dimension-tool dimension placed driven takes a typed value as driving (`apply_dimension`); regeneration warns and
  keeps the last shape on any unsolved report. Solver `redundant_nearby` (singular redundancy kept: welding 9c7704
  Sketch 13); translator: Use'd B-spline ends by first pole (asm-suspension 805e29 Sketch 2), line-across-circle
  minimum distance r - d (`h.internal`, 995636 Sketch 4), `sketch_draw` `apart` + `loose_ends` (995636 Sketch 13);
  the Origin selectable in a sketch (qa session-1118). Suite A/B: identical (90/126, 1325/1585).
- Landed 65fd9adb (00:14): shown point reach 8.5 px (qa: lit at 10, live 9) + stale feel rows.
- asm-suspension still: Fillet 3 / 4, Body / Joint / Lower Control Arm offsets: our edges B-splines where live's are
  r40 circles (core's; asm routes). asm-tvc-mount ring: not cce30a1a (A/B identical); asm bisects.

### State 09:42 (11-19)
- Landed today: 4104b148, 24792169, dceaee62, cd1acebd, 2dbf7d61 (conflict colours, live rechecked). live rechecked
  on green bfe09bcd: crossing row 67, conflict row 110, bend-face click row 1704 all =.
- Lead's missing-functionality list (order set by the lead): #1 / #2 export follow-ups, then #3, then #4 / #5.
  - LANDED 32f60584 (#1 flat DXF exact curves `FlatCurve` / `outline_curves`) as 1021a0c1; 0dae1e11 (ELLIPSE; #2
    "Include visible sketches" on MODELSKETCH_VISIBLE, export options) landed as debcf7d1. Live truth: live/skasm/q-flat-dxf-1119.
  - LOCAL, to land together (suite G 10:55: 92/126, 1336/1585 vs F 91 / 1335; per document only clamp-guillem 24 -> 25; G holds the first
    two; the last two are inert outside flats): a1a00fce4 bend centreline split around a hole (`FlatPattern::clip_to_flat`); 63eb8b124 #3 pattern / mirror
    of active sheet metal forms each copy (live q-sm-pattern-1119, 9638.003952 mm³ each; `body_moves`,
    `moved_form_tools` / `moved_tools`, FormTools.moved; T2 `a_pattern_or_mirror_of_sheet_metal_carries_its_form_and_hole`
    now also asserts one form per flat); 6f2318e4c a flat keeps a form beside a hole (`lone_face`: the wall's flat with
    holes cut was a compound, no plane, form skipped; T2 `a_flat_keeps_its_form_beside_a_hole`); 5bbbdc5e0 #4 step 1.
    SM T2 81/81, sm matrix 17/17, custom 16, ops e2e 252, clippy clean (10:2x).
  - #4 step 1 (5bbbdc5e0): Extrude with domain FLAT routes to std (`adds_to_active_sheet_metal`); `Context::flat_sketches`
    (sketch eval records a sketch on a flat face); host SM_FLAT_FILTER / PARTS_ATTACHED_TO / queryContainsFlattenedSheetMetal
    know flat sketch entities (`QueryCx::flat_part`); `opSMFlatOperation` (sheetmetal.rs): Remove = region ∩ each wall's
    flat face, mapped back by FlatPlace.walls' transform, cut from the definition sheet; Add = region off the flat, onto
    the touching wall, oriented as it, fused (unify). ops no longer calls always-hidden params ignored. e2e
    `an_extrude_in_the_flat_cuts_and_adds` (±200 mm³). Open for live (REQUESTS 10:31, q-flat-ops-1119): how the app
    picks domain FLAT (flat view focus? flat region?), regions across a bend, Add errors (SM_FLAT_OP_ADD_CROSSES_EDGE),
    the feature list entry; then the app side.
  - API audit (lead 11:0x) QUEUED 4d2730e3: sketch tools / options, SM table, flat export, SM features matched;
    added ui_preferences.sketch_options (Sketch dialog checkboxes, scene `save_sketch_options` pub) and sketch_draw
    `rho` (conic). AGENT_API regenerated (regenerate + scp in ONE rb.sh call: a later rb.sh sync overwrites it).
  - #4 / #5 to live2's q-flat-ops-1119 (behaviours 'skasm (11-19): extrude in the flat…' + Leftovers): LANDED d998d255 as e87a2b3e
    (flat Add: across a bend/outline SM_FLAT_OP_ADD_CROSSES_EDGE, inside a wall SHEET_METAL_REBUILD_ERROR, floating an
    INFO SM_FLAT_OP_PARTIAL_INTERSECT, part unchanged; corner break at a bend's end INVALID_INPUT in sm_flat.rs; e2e
    `a_corner_break_beside_a_bend` with live's Fillet 5 7034.757 / Chamfer 5 7020.487). QUEUED f1dd7113 (82be6b025):
    the flat Extrude form: schema hides all but flatOperationType + entities under domain FLAT; `extrude::domain_logic`
    (model-core) sets domain from the regions, run in the app (start_feature preselection, auto_operation on picks) and
    in ops feature_add when domain isn't given; UI test `extrude_on_a_flat_region_opens_the_flat_form`.
  - rocker-enclosure-sm (lead 14:3x: mine, core told): 14/14 to the end locally. LOCAL dc43d78a7 (translator
    `context_from_refs` / `self_made_edges`: in-context entities without context.jsonl from refs.jsonl's self-made
    edges; Sketch 4's 4 holes) and cf7a34648 (host: a split wall face's attributes go to its `TopoName::Split` pieces by
    name, query.rs `relocated_pieces`; ops.rs `split_off_pieces`: a subtraction's new piece of a definition sheet gets
    its body attributes + hidden + `splits` (NOT split_from: std's MODEL check then saw 2 bodies); T2
    `a_cut_across_a_sheet_metal_plate_leaves_two_parts`). SM 98/98, matrix 17/17, custom 16, clippy clean. Suite H
    (dc43 only) running on vibe2 (orphaned, ~/agents/skasm-keep/suite-H-1119-1511.log), suite I (both) queued after
    (/root/skasm-scratch/suitei.out); land both when I >= G (92/126, 1336/1585) per document.
  - Sketch fuzz 10x (lead 11:3x): 550 seeds, 0 panics / wrong solves; 800-step random webs (1300-2000 entities) solve in
    1-4 s: lead left it (not a real sketch). fuzz.rs reports SLOW steps (SKETCH_FUZZ_SLOW_MS; needs --nocapture).
- Open (low: geometry matches): infento Part grid's four 80 mm LENGTHs (seed side V2HoieiIDMV9, the pattern's
  direction lines len1 / len2, one more) end driven in ours (E, F and 07:2x builds alike; TRACE "set driven"): live's
  grid instances are tied corner to corner by 401 PATTERN COINCIDENTs, so the spacings follow from the seed's size and
  our solver calls the LENGTHs redundant; live keeps them driving and solves 80 -> 80.8. Needs live: what moves (seed,
  spacings, instances) when the 80 is edited. Data: vibe2 ~/tmp/skasm/inf1 (rebuilt 07:1x, Part grid only), pg.sh.
- welding Sketch 12: ours = live's geometry; its 2 PROJECTED are live's split Use (`.orphan` USE_END + MIDPOINT);
  translator could Use + split + point Use of the far vertex (low value).
- Waiting on live: rocker-enclosure sketches.json (REQUESTS 02:20); rechecks of sketch keys, errors 82-85.

### Form speed P0 (closed 17:4x): no regression; live2's app A/B overlaps (A 2.3–4.0 s, B 2.9–3.4 s, by load); model
regen no slower (release, debug). Binaries in /root/skasm-scratch/apps (delete when done).


## Loft apex 11-21 (moved from the handoff 2026-11-22 04:50 UTC)
- Loft apex (c2-sm-loft-basic 38 vs 40 faces): box rule still open after live's 12:32 copies. Samples:
  live/skasm/sm-loft-fans-1121/<name> (chordal 0.1 / 0.05 / 0.035 / 0.022 in = 3-6 bends; "-plane4" = Plane 1 at 4 in,
  two apexes, other differences too; fan-tol0p05 = loft-basic itself; 0p022 / 0p035 -simple / -sized1 / -round1 with
  edge-ends.json). Parity on them: copy the dirs to Mac ~/noshape-host/tmp-skasm/fans, set NOSHAPE_PARITY_MODELS;
  skasm-scratch/loft/ours.sh saves + dumps ours. Scratch: skasm-scratch/loft/flat.py develops live's walls / bends at
  the neutral radius into bend m = floor(n/2)'s plane (u along it, from its cylinder's origin: sized1's origin differs
  by 1.0954 mm, the others agree; canonical u = from the definition corner A (0, 203.2, 0)'s foot on bend m's axis);
  rect.py corners, rnd.py round centres, cen.py centre lines, arc.py, verts.py. FOUND: live cuts the apex by ONE
  rectangle in the flat, open toward the tip: u < uP (square to bend m) and vlo < v < vhi (lines along bend m).
  Rectangle = scale x a box about its centre (0p022 at 1.0 / 1.2 to 1e-4 mm). Round (Scaled 1.0) = one circle centred
  where the first and last bends' centre lines cross (both samples, 1e-4 mm), radius = to the box's far corner
  (umax, vmin) (0p022 5.1083). Simple: every wall ends on one arc in the flat (0p022 centre canonical (-1.4033,
  0.0699), r 5.3194; the bend strips end where their tangent lines cross it). Sized 1 mm: under-sized warning, each
  bend squared at its wall corners (= ours today). Box (canonical mm, scale 1): 0p022 u -0.1395..4.1965, v
  -1.2643..0.7095; 0p035 u -0.1030..3.9320, v -0.7085..0.8526 (u from the round's radius). vmax = the last wall's
  corner v (free edge x its bend's tangent line); umin = bend 0's wall-0 tangent line's point nearest A (0.6 / 0.3 µm,
  float32 captures); umax, vmin unexplained (tried: strip overlaps, square bend ends, A's feet, virtual sharps, arc
  hits, 3D bbox in bend m's frame). Ours: each bend squared at its corners.

## Landed items moved from the handoff 2026-11-22 04:50 UTC
- LANDED 0f86a0f8: flat-face sketches (louver 36/36, modify-joint 11/11) + Rip 1 (c2-cov-sm-rip 5/5); 6a4ac440
  Recognize 6/6. SM 25 docs (Mac): 22/24 docs, 291/295 features.
- LANDED bc92cab1 (P1): sketch regions over tiny gaps: an end joins a Use'd curve's end, or a circular-pattern copy's
  of one, within ~20 µm (live use-rule.json); plain ends and text outlines' (fixed curves sharing ends) only 0.2 µm.
  Untested in live: linear-pattern / mirror copies of Use'd curves, pattern copies of plain lines.
- LANDED 6d80df66: Unfold unrolls only its bend, Refold puts back the held side (unfold-refold 6/6, 212/295).
- LANDED eca6e645: Thicken / Convert flat lies by the largest wall (`Definition::extracted`); Sized relief ends
  depth + R tan(a/2) in (live 8.3 mm). 201 -> 209/295.
00c. LANDED 5cf3fc94: a feature pattern re-runs each seed once per group: rocker-enclosure-body Mirror 3 200 -> 88 ms.
   Left: nested seeds re-run as tools (Mirror 1 / 2 inside Mirror 3).
00d. LANDED 01d8226a: an edge with no curve of live's type within 5 % of live's length takes the nearest of any type
   within 5 % (live's part first): surf-intro Boundary surface 1 builds (boundary conditions WARNING is core's).
00e. LANDED 8ac743df (Corner+Joint): SIZED_ROUND corner relief under its bend-allowance square warns
   SHEET_METAL_CORNER_UNDER_SIZED, not cut; the translator truncates a selection over the dialog's limit.
00f. LANDED 1d354191 11-21 (Mac A/B 1976 -> 1990/2680, no doc worse): Bounds::trim with a solid start (start-extrude 19 ->
   29/34); one bend's end at rips = BEND_END (corner-break 20 -> 23/37); frame trim by a surface body (frame 16 ->
   17/23); edge-on circle Use (loft-paths-guides Sketch 4) and a constraint's non-part edge = an earlier sketch's
   line (Sketch 6); a part edge between two definition faces with no joint = their shared definition edge (hem-jog's
   TANGENT side); opPattern of a sketch body by a scale scales its geometry (std Hem's arc copy: hem-jog builds, INFO
   flat collision, 27/52/27 vs live 29/61/34).
   Next: corner-break model F convert of a filleted box (live 3 parts; ours "cannot be built"); start-extrude "arcs as
   bends" (2 bend-end arcs not circles: rolled_bend's thicken_plain leaves the r 11.5 offset's end edges B-splines;
   503396456 took the exact rebuild off sheet metal for tablet-stand's vertex refs: try k::thicken in rolled_bend only); frame Trim group 66 vs 64 edges, End cap signal 11, gusset on +y (live -y);
   hem-jog flat collision. Loft 3 (37 vs 33 edges) is core's (TICKETS LOFT3-EDGES).

## Moved from the handoff 2026-11-22 06:15 UTC
## In flight (11-21 04:30 UTC)
- QUEUED ca26da57 (06:43): hem-plus Offset surface 1 (Mac-only; OCCT's joined offset fails in metres on the Mac,
  op_offset_shape retries in millimetres: Mac 6/6, other offset docs unchanged; g++-13 build clean on vibex8).
- Handed to core 11-21 10:50: infento a3f7a1 Linear pattern 1's direction JMx = Chamfer 2's new edge on Extrude 1's
  ring (ours runs -y, live +y); and P0 c2-genesis-trunk-hanger 20 -> 12/73 = core's 18354ec79 (bisected; fixed by
  8631c5717, Mac 20/73 on that tree; main still 12/73 from a second cause core is bisecting).
- QUEUED f78f42fa 04:10 (10 commits: the 3 that failed on main's red prefs test + hem-jog curve_ends + handoffs).
  Told lead, core (scissor mappings), qa (walk P0s; qa-skre re-runs them when green). If it fails: fix forward first.
  overcut-dogbone 10/10; base ab6-base.out vibe2, new vibex7 ~/agents/skasm-keep/ab6-new.out):
  - parity.rs: ruled_piece_from_query (mutualtrim SWEPT_*), region_query_sketch hint + pieces rule (scissor
    b58244 Extrude 1 KICB 445 mm², 0139f2 Extrude 8 Sketch 6's regions); recheck sc-* in vibe2 ~/tmp/skasm/scm.
  - sheetmetal.rs rolled_bend: k::thicken (exact; start-extrude 29 -> 34/34) on the face `tightened(1e-7)` (new
    kernel Shape::tightened / tighten_tolerances: the hem corner trim leaves 6e-5 m edges, the fuse closed the 0.02 mm
    R0.01 hem slot; hem-jog Part 1 27 -> 29 faces, 18904.9 -> 18842.05 mm³, live 18842.62; edges 56 vs 61, flat
    "Collision" INFO left). SM docs otherwise unchanged (23/27). Curved-rip experiment dropped (no effect).
  - equations.rs PointOnEllipse scaled by b as a constant (core 11-21: knifehandle P4's free minor radius moved
    16.63 -> 15.95); test constraints_more::ellipse_held_at_its_major_ends_keeps_its_minor_radius.
  - inference.rs Perpendicular reach (live "Reach brackets" 11-21, 13 takes): start within 22.5 px of the held line
    (infinite) or 30 px of its midpoint -> Perpendicular; on it off the midpoint / chain from its end: Vertical.
  - kernel common.cpp tighten_tolerances (ShapeFix_ShapeTolerance + SameParameter + UpdateTolerances on a copy).
  - scissor single-docs (vibe2, base -> new2): 0139f2 13 -> 17/36 (Extrude 8 matches); b58244 norefs 2 -> 6/106.
- Sketch-tool feel P0s (qa walk 3, TICKETS 11-21 20:5x), in the same land, scene tests green (203):
  - FEEL-SKFILLET-FLOW: no arc on a hovered corner; the arrow / "R" leader only while pending (`fillet_handle`).
  - FEEL-CHAIN-ORIGIN-DROP: a Line chain goes on through the Origin (not "closed"); FEEL-TANGENT-ARC-AT-ORIGIN: an
    own point on the Origin wins over the Origin inference; Slot takes a hovered end point's one curve.
  - FEEL-SPLINE-PREVIEW-VANISHES: the cursor point equal to the last click isn't added to the preview fit.
  - FEEL-OFFSET-PREVIEW-LOOK (live 20:55 answer): end points drawn; hollow arrow's tail on the preview line; black
    dimension line + 2 filled 5 px arrowheads; "d" label always (in the gap from 13.5 px, else on the picked line
    with the line run past it); hover: arrow #4674af/#9bb2cc, label tan #ccb396 edge #d99c3e, arrowheads hidden
    (`offset_label_hovered`, set by the label's on_hover). Open: the tiny "—" tick by the tail (x4-2-z1-hovers). FEEL-POLYGON-SPINNER-DRIFT closed (live 10-27).
    FEEL-EXTEND-NO-EXTEND closed (two picks as live 2992); the stub's look unknown (live's (8) retake did nothing).
  - FEEL-TEXT-BOX-PREVIEW (qa walk 4, in 6ef0420c): the Text tool draws only the dash-dot box between its two clicks and
    4 corner points, no text, until ✓ (live sketch/132, 134). Live's box looked ~3.3:1 for 4:1 clicks: unconfirmed.
- asm 11-21 22:0x: asm-scissor-lift fed22d (Top Openings 15.5 -> 23.0 mm, Sketch 32 PARALLEL left): not c721b3513
  (draw-time inference only) nor 1d3541912's sketch-curve rule (A/B on vibe2 scm/sc-fed22d: same 28/60, 14.95 mm
  both); its plane face query differs base vs main. Told asm (rerun after b3345866).
- loft-paths-guides: Sketch 4 / 6 match now (16/29; first diff Loft 3 edges, Loft 4 ERROR: loft owner's).
- hem-jog curve_ends COMMITTED ("skasm: sheet metal walls and bends ... curve ends", not landed): walls / bends from
  the edges' curve ends. SM A/B 27 docs on vibex7 (~/tmp/skasm/smrun.sh <tags>, binaries ~/agents/skasm-keep/parity-<tag>,
  built by vibex8 ~/tmp/skasm/bnew2.sh <tag> through rb.sh): base and new both 24/27, 328/353; only hem-jog changes:
  volume 18842.051 -> matches live 18842.623. Clippy custom clean, custom + model sheetmetal tests green. Land with the re-queue.
  Counts still 29/56/29 vs live 29/61/34: live keeps the plate corner (1.51, 78.49), hem corners (1.5241, 78.49) /
  (1.51, 78.4759) and the R0.01 bend's 0.011 / 0.0276 edges apart; ours merges all in one ~0.02 mm vertex.
  Tried: exact non-uniform transform (kernel AffineAxial for std closed hem's scaleNonuniformly; patch
  /root/skasm-scratch/affine-axial.patch, test passed): counts unchanged, volume worse (18842.655), and live's corner
  has SPLINE faces (Parasolid approximates too): DROPPED. Tolerances (SKDBG=1 with
  /root/skasm-scratch/hj-dbg-only.patch, vibex7 ~/tmp/skasm/hj-dbg.out): std closed hem's scaleNonuniformly
  (k::transform -> GTransform) turns the cylinder into a B-spline Extrusion at tol 5.2e-5 m; the definition carries
  5.2e-5, two rolled bend faces 1.5e-5 (tightened(1e-7) can't lower them), the fuse 3.3e-5 > live's 0.014 mm gaps.
  AffineAxial (exact) didn't change the counts, so a 2nd source: next = AffineAxial + the prints together. Then "Collision".
- Core's scissor region mappings (b58244 KICB, 0139f2 Extrude 8; 665cf3 derives) and qa's walk 3-5 skasm P0s are all in
  the 3 commits to re-queue; walks 6-9 have no skasm rows.
- Next after that (lead 11-21): the next item of "Next, in order"; sketch-solver parity rows if sheet metal has none.
- LANDED 59d5c18a: forms 21/21 (c2-sheet-metal-forms 10 -> 21/21).
- asm-scissor-lift 0da59a: "our parts []" because its 6 Derived sources (other documents) were never fetched:
  live REQUESTS skasm 11-21. Re-run scissor when live installs them.
- P0 11-21 (tablet-stand Sketch 3 warning): f9ad07b50's exact-thicken step; core's 199faacf fixes (verified by
  compat userdocs.py on vibex7). Compat repro: ~/tmp/skasm/compat on vibex7 (userdocs.py copy).
- SM suite (Mac 11-21 12:30, my build after bc92cab1): 22/23 docs, 259/260 features; only c2-sm-loft-basic's apex left.
- Loft apex (c2-sm-loft-basic 38 vs 40 faces): open; notes moved to the archive ("Loft apex 11-21").
- Debug std: throw a custom regenError message (FS println goes to notices, not stderr); restore edited files with a
  fresh mtime (rb.sh rsync keeps the old one and cargo skips the rebuild). NOSHAPE_FS_TRACE=1 names the throw's line.
- Rejected: extract surface's faces in body order (hem-flange SM model 2 7 -> 4/8, frames BUTT/BUTT2 swap);
  patch ~/agents/skasm-keep/extract-order.patch (local).
- c2-hgr-riser-weldment: dx's (lead 11-20).
- Rip 1 (c2-cov-sm-rip) 3 -> 5/5: host merge_coplanar_rips builds a wall split by a rip ending at real corners as one
  face (the bends beside it square); not where the rip ends inside a straight run (louver's in-line walls stay pieces).
- Tools: /root/skasm-scratch/pm.sh (ONLY=, SAVE=, build + run), pmrun.sh (TRACE run of the kept binary), smlist.txt
  (24 SM docs), CLI batch on saved docs: ~/tmp/skasm/saved (copy .noshape + -wal), hemq*.sh / jq.sh / jogq.sh.
- Feel stack 4e51cce3 verified by qa (green f380b6928); P2 drawn_failed LANDED 8fd60c7a.
- cf-sheet-metal-model-plus P1 line (SUITE-REGRESSIONS-1108) closed: 318 ms vs live 917.

## UNCOMMITTED (04:50; all in /root/skasm-scratch/wip-0450.patch; land.sh needs a clean tree)
- qa P1 SKETCH-LENGTH-LABEL-IN-PLANE: the Line tool's active on-the-fly length box drawn in the sketch plane (sketch.rs
  otf_box_in_plane, sketch_mode otf_active_in_plane; screen box skipped; the typing Input stays on screen): upright along
  the sketch x (live wf05 box slants with the front edge = x, and a vertical line's box is horizontal in a normal view),
  white 80 % fill, #788188 border + text. Seen on screen (wf05 step 10, in plane). Box width now from label_width_px
  (it was ~25 % narrower than live's): CHECK on screen again, then land. Scene test only_a_line_length_box_lies_in_the_plane.
- qa P1 SM-TABLE-HEM-NAME: a rolled bend is "Hem" only when std's joint has bendType HEM (Joints/Definition `hems`);
  a Bend feature's arc is "Bend" (replay wf11: table now Bend A / Bend B). Test: bend_keeps_flat_length asserts it.
- qa P0 SKETCH-USE-VERTEX-OTHER-SKETCH (wf12): a Select click on another sketch's entity (SketchEntity) now joins the
  model selection, so u projects it (use_preselection). NOT built / replayed yet.
- Build + check: vibex7 rb.sh `cargo build -p noshape`, clippy custom/part-studio-ui/model/scene, model test
  `--ignored sheetmetal_std::bend_keeps_flat_length`. Replay kit: vibe2 ~/tmp/skasm/wf (qa's run.sh, starts.json, 05, 11
  json; copy 12/13 from /root/qa-scratch/hm2/wf): `cd ~/tmp/skasm/wf && GLOB="05*" XD=:493 bash run.sh
  ~/tmp/skasm/noshape ~/tmp/skasm/out-wf` (one app copy at ~/tmp/skasm/noshape, scp -3 from vibex7; a new XD per run).
## qa tickets open (TICKETS "qa, 2026-11-22 03:4x", crops /root/qa-scratch/tickets/wf*.png, live left)
- P0 FEEL-BEND-FACE-PICKED-LOOK (wf11 step 12): ours advances to "Sheet metal face to bend", filled by std onBendChange
  with a Part 1 face, but lights only one edge of it under the preview; live outlines the whole pre-Bend plate face
  (60 x 40) orange + tan fill. Find why the dialog highlight of a consumed input face draws only an edge.
- P1 SM-FLAT-VIEW-FIT (wf11 step 18): ours lays the flat as in the model (bend lines along y, vertical) and the fit
  runs off the pane (no margin, cube over it); live turns it 90° (flange strip at the top, bend lines across) and fits
  with margins. Orientation = flat_place's fixed face (sheetmetal.rs flat_place): needs live's flat faces for wf11's
  plate-bend (ask live). Fit: flat_view.rs pending_fit / zoom_to_fit(false).
- P1 SKETCH-SELECTED-GLYPH-OFFSET (wf13): Show constraints off, fixed rectangle corner selected: our Coincident/Fix
  glyph pair ~23 px right of live's (tickets/wf13-glyph-offset.png).
- Host note: vibex8 still "held for a speed run" (qa, set 03:21) at 04:45.



# Moved from the handoff 11-25 08:55
## core's sketch cases (2026-11-16), queue item 3
- c2-sm-rocker-enclosure-sm Extrude 2 (now its first difference once core's split-face attributes fix lands, 8/14):
  Sketch 4's four circles are PROJECTED (Use) constraints whose live external edges (refs.jsonl
  AjhQtHt4MbMf.{0..3}.project: x 45–60 mm, y ±78, z −91 / −21) aren't on our part. Our sketch comes out with two
  circles (both rows map onto one), so Extrude 2 names one region twice ([0, 19] twice) and cuts 2 holes of live's 4
  (ours 26/52/24, live 28/56/24). Probe: `NOSHAPE_PROBE_SKETCH="Sketch 4" NOSHAPE_PROBE_PARAM=entities` in
  parity::bodies_after_feature_probe (core's probe patch).
- c2-loft-guide-curves-wave-washer Loft 1 ("Could not create loft", 6/7): live says JHk / JH4 are Sketch 2's points
  (POINT bodies JHb / JHv at (0, ±25.4, 3.81) mm); our Sketch 4 now coincides with them but solves its rectangles
  outward (live's stored geometry is inconsistent): waiting on live's sketches.json (REQUESTS 06:2x).
- c2-surf-workshop-manualblend Sweep 2 (11/19): Sketch 5's CONCENTRIC to vertex JNE now kept (anchors_off counts a
  CONCENTRIC in the plane, within 10 µm when the stored was 0.1 mm+ off); our sweep now lies where live's does (x
  −60.9…−26.3), but it takes the path's name "Curve 2" and the wire becomes "Surface 3": Sweep's body identity (core).
- c2-sm-rocker-enclosure-body Extrude 6 (15/28): Sketch 6 now kept (its hexagon's pattern centre COINCIDENT with
  the Use of JRR's centre, which live's refs `center` has; the stored was 2.8 mm off). Extrude 6's counts now match
  (39/97/58); volume 379696 vs live 379830 mm³ (live cuts only the hexagon pocket, 66.81 mm² x 5 = 334.07 mm³; ours
  134 more = 26.8 mm² x 5). Extrude 6's ids JtC / JtG map by text (ids fail): our regions 110.97 + 22.94 mm², live
  84.16 + 22.94. Our first region runs past the hexagon (x -86.01 vs -84.04, y to 43.01 vs 41.04) to the pocket
  floor's imprinted corner arcs (boundary entities >= 2^30): how regions meet imprinted face edges differs.
  Sketch 5's take-back is right: its circles are stored on live's centres, our Use of JZB lands 6.43 mm off (our
  model's edge: core's split-face fix).
- Settled 11-18: config-parts links / pulleys / linear-rail / standoffs / sprockets match to the end; cpcurves has no
  sketch difference left (first: 3D fit spline 1, "Cannot evaluate tangency for end condition.").

## P1 TABLET-STAND-FACE-NAMES: DONE 11-22 (acf660cb)
- Cause (not the fuse): a rolled bend's planar end caps with exact arcs get tighter boxes (x 67.999994 vs the B-spline
  arcs' 68.066990), so their geometric `Role::New` key fell before the bend cylinder's (68.000000): New 11/12/13 swapped.
- Fix: rolled_bend also thickens plain and keys each cap by its plain twin's box (NameKey); fresh_part_names uses it.
  Saved tablet-stand copy: all Ok, names identical to the plain build's (probe /root/skasm-scratch/probes/zz_smnames.rs,
  bin/smn.sh). T2 sheetmetal_std a_rolled_walls_faces_keep_their_names_with_exact_arcs.

## Closed 11-19: big-sketch feel (no row >= 100 ms and >= 2x live; live: open 2.6-25 s, edit 2.7-13 s, press 31-56 ms;
ours: press 3-25 ms, drag 4-15 ms/step, edit 14-20 ms). Probe: /root/skasm-scratch/probes/zz_sketch_speed.rs (REDRAW too).
Sketch keys (shortcuts-sk-1118, 6 rows) landed a4b5d946; live confirmed all six on green.

## NOW (11-25 20:33) — read first
- QUEUED 69415bd6 (32 commits, rebased after 1db32be0's conflict with psui 5a6910ab; SKT timers dropped). A failure = fix forward.
- P0 scissor 97ad5f (528c169ba) ANSWERED to lead, no regions change: the studio differs from live from Delete face 1 (ours
  Error both ways; live 1606.6 -> 1704.7 mm3), so Sketch 2 lands on another face. Old tolerances: Sketch 2 = one bogus
  zero-area region, Extrude 2 "Ok" by extruding the strip ~34.6 mm the wrong way (+2875 mm3; live: bridges a 4 mm gap,
  +592 mm3). New: correct regions (148 mm2 strip + 838 mm2 face region, 6 holes); Extrude 2 up to a face behind it fails.
  Evidence vibex6 ~/tmp/skasm/sc (save/ new, save-old/ old, a0.log / a-old.log). Waiting on the lead (Delete face 1 owner).
- Speed (now): pt0 (vibex6 ~/tmp/skasm/pt0/run.log) sketch case >=100 ms & >=2x: "Profile for Tail Fin" 195-285 ms vs live
  19-24 in c2-surf-intro-{ruled,fill,mutualtrim,boundary}. FOUND (11-25 20:30): ~all of it is sketch.rs section_face ->
  kernel section_plane (BRepAlgoAPI_Section of 3 intersected faces: 122 + 44 + 26 ms; solve/imprint/update are us-level).
  Tried, NO gain: Approximation(false); a plane face bounded to the face's box. Next: profile the section (Mac sample,
  skasm-scratch/bin sample_*.py) or intersect surface x plane directly (only 13 samples / exact line-arc are needed,
  SECTION_SAMPLES); a cache by face (keep the Shape, is_same) helps only repeat regens (sketch edits). Timers + both
  switches: /root/skasm-scratch/skt2.patch (git apply; uncommitted, never land; scripts skt.sh / skt2.sh).
  The rest of pt0's >=2x list is fillets/Booleans/Derived (not mine).
- Live user-action timings: live/qa/speed-1125/index.md (median of 5, SwiftShader; compare ratios on a similar host).
  Ours not measured as user actions yet; regen proxies show none >=2x (rings-loft rollback 20->31 ~220 ms ours vs 1335).
  To do: T2 timings in part-studio-ui latency_tests.rs (S50/S200 drag + dim edit, DXF ✓) and assembly-ui (scissor Drive
  part drag, Fastened/Revolute ✓); fix only >=100 ms and >=2x live.
- P2 after speed (lead, qa green b1a672244): HINGE-LIMITS-EDIT-KEEPS-ANGLE: Limits 0/110 + ✓ on the hinge Revolute keeps
  -36.52 deg in ours; live goes back to 0 deg.
- Later: GLYPH-CIRCLE (live gl5): a lone glyph ~38 px from its point at an angle set by screen position (~15 deg from up on
  the left to ~84 deg on the right, flips left at the right edge); a taken spot moves round the same circle.

## NOW (11-25 18:40) — read first
- QUEUED 5af8d24a (27 commits: 1db32be0's 25 + handoff + first-week/mistakes-3): unresolved mate chips "Missing mate
  connector of <instance>" (MateDialog.unresolved keeps the instance name); a face sketch's imprinted region left out
  of the whole-sketch "Faces of" chip count (mod.rs region_counts); T1s a_text_sketchs_extrude_on_a_part_adds_into_it,
  a_new_plane_opens_offset_25_mm_then_on_the_last_type, e2e first_hour_assembly_mistakes_as_live,
  an_unresolved_mates_chips_say_missing_mate_connector_of_their_instance.
- Already as live (no change): Text dialog (32 fonts, Default text, 12/250, own ✓), Plane defaults, delete instance
  takes its mate in one undo step, wrong-face Fastened OK moving the first pick.
- Open (lead): live's stacked "insert twice" was a REST insert; ours (ops + dialog) offsets 1/8 box as live's dialog (A18).
- Open: a reopened unresolved mate's chips turn red only once its evaluation returns (~one debounce).
- Arc connector T1 + TICKETS dedupe in this land; tail fin still core's (3567.145 vs 3567.188, derived vertex 0.39 um).

- Was: QUEUED 7ec8a1b3 (23 commits; replaces c9f9e1ac, failed on a feedback_feel_tests.rs conflict with psui 8a62f4834:
  both tests kept). Carries: screws translator, API Warning, l.706 sketch feel, e2e same-part mate made in error,
  SKETCH-DRAG-SOLVE (3 px start, grab offset kept; latency slow-drag test expects the offset), centre point arc
  start/end VERTICAL/HORIZONTAL to its own centre (ARC_CENTRE placeholder, not offered when the centre is on a point),
  glyph-taken (a later selected point's row whose spot is taken, 6 px margin, goes to (-40,-12)), pattern tiles in
  live's colours (213,189,158 / 213,163,100), no Recently used in a sketch's Alt+C (row + T1).
- Routed: lora f39 "Ribs" to core (translator checked: 26 profiles, sketch lines to 0.000 mm; 4 r1.1 circles).
- Open: glyph-taken at 30+ px unmeasured (live 9/16/25 px moved); live's centre "woken" for the arc H/V (ours always).
- Open note: labels stored absolute; live labelDistance/labelRatio; whether a label follows a dragged line unchecked.
- NEXT: ask the lead.

## (was NOW) (11-25 21:5x) — read first
- LANDED f0822ca5 (3e25fe40): 34 commits incl. 69415bd6 / 5af8d24a / 1db32be0. Scissor 97ad5f P0 answered (no regions
  change; differs from live at Delete face 1; lead to assign). Tail Fin plane section -> bool (lead), leave it.
- UNCOMMITTED in the worktree (run bcihsrlre: log ~/tmp/skasm/tall2.log; script skasm-scratch/bin/tall2.sh via rb.sh vibex6):
  1. Speed T2s for live/qa/speed-1125 rows:
     - part-studio-ui latency_tests.rs live_speed_1125_sketch_rows (speed_grid / sketch_on_top: S50 12 rects 4 cols +
       circle + line, S200 50 rects 10 cols; drag the (10, 6) corner +60/-40 px at 60 Hz, release->!ui_busy; width
       12<->10 typed; Insert DXF tests/perf/gear-logo.dxf (new file, copied from live's kit, our own drawing) x5).
       Status: the corner point isn't found after finish+reopen (ids change?); tall2 prints the sketch's points on that
       failure. Before reopen was added, hover at the corner was None (origin hit at (0,0) first; then unknown).
     - assembly-ui assembly_feel_tests.rs live_speed_1125_assembly_rows (NOSHAPE_SPEED_SCISSOR=vibex6
       ~/agents/skasm-keep/scissor.noshape, tab "Sub 6ed9b2" = Drive, view Front; Bearing Mount <1> drag 20 moves,
       per-move placement-changed lag + release settled_ms (900 ms quiet, live's "settled"); Fastened 608 <2> -> T8
       leadscrew, Revolute 608 <2> -> "6mm to 8mm <1>" via planar_face_connector + deliver_connector, ✓ timed, doc undo).
       open_from_top_on now calls open_tab_from_top(tab name). Not yet run past hook registration (fixed).
     - Prior evidence: S300 T2 drag step 15 ms, dim 55 ms vs live 654-1049 / 667-758: sketch rows can't be >=2x.
  2. HINGE-LIMITS-EDIT-KEEPS-ANGLE fix (live/asm/hinge-limits-1125: any real edit -> 0 then clamp into limits; ✓ unchanged
     keeps the angle, no undo entry; Ctrl+Z restores): assembly_view.rs accept_mate: editing && mate changed vs
     effective_mate (new fn, configuration applied) && not Fastened/Tangent/Width -> prepared.solve(locks (id,
     held_in_limits(m, ix, 0))) + apply_solved before the edit. T1 assembly_ui_tests an_edited_revolute_goes_home_into_its_limits
     (40 deg; unchanged ✓ keeps; 10/110 -> 10; undo 40; -120/110 -> 0). First compile failed on SolveOptions path (fixed).
  3. qa extraAssemblies (lead): crates/ops/tests/parity.rs parity_assemblies builds cases = each dir + each source.json
     extraAssemblies entry as "<doc>+<name lowercased, '-'>" (asm-scissor-lift+assembly-3) from <dir>/<entry.dir>
     (assembly.json, bom.json, mate-messages.json or mate-statuses.json), studios limited to entry.studios;
     NOSHAPE_PARITY_ONLY=<name>[,..] filters. Not run yet: skasm-scratch/bin/pa3.sh (saves to vibex6
     ~/agents/skasm-keep/pa3/). Then land and tell qa the case name + saved file (cells 91-93).
- Next after those: commit (tests + fix + parity), land; report speed table (ours vs live, same host) to lead; GLYPH-CIRCLE.

# Moved from the handoff 11-27 15:10

## NOW (11-26 23:35 UTC)
- 09cb32fd's failure was the land slot's link (mold undefined hashbrown symbol in noshape-ops), not ours; the Split 4
  fix had landed (bf81ed84), handoffs landed docs-only (db5d67ef1).
- Fillet 8 fix queued (features.cpp: Scaled carries kept marks; join_split_lines keeps kept_ends vertices). A/B over
  all 190 corpus docs: only hunting-knife moves, HANDLE 16/34/20 -> 16/36/22 (live 15/37/25). T1
  blend::a_loft_profiles_kept_halves_stay_through_a_fillet (data/blend/hunting-knife-fillet8.brep.zst).
- Remaining on Fillet 8 (parked): our fillet 2 faces split at y=0 (live 1); live's loft rail split at the loft's
  C1 knots s 1.05/3.70/31.77 mm per side, not at 38.69: rule unknown.
- bool took /root/skasm-scratch/nuts-helical-cyl.patch into its gate: never land it separately.
- knifehandle Mutual trim 1 (Surface 2 1485.338 vs live 1485.680 mm², counts match): our split is exact (trim curve
  within 1e-8 m of both surfaces, 140.7525 vs live 140.7601 mm). The cause is upstream, hidden by the freeform area
  band: Sweep 1's Surface 2 ends are moved copies of the r 19.8535 half circle (62.3717, live 62.346), rails 53.51256
  (live 53.51052); Handle's edge 69.13068 (live 69.1459: Loft 1, core's KNIFEHANDLE-LOFT1). Asked live:
  KNIFEHANDLE-SWEEP1-ENDS (REQUESTS 23:49). Probes: /root/skasm-scratch/kh-probes.patch (sk_split_probe,
  sk_sweep_probe in crash_inputs.rs; bin/sp.sh, bin/swp.sh: sweep-1 is Sweep 1, split-12/13 the trim).
- Scripts: bin/ab8.sh (suite A/B with/without ~/tmp/skasm/corp/f8.patch on vibex7), bin/kt8.sh; after a remote
  patch -R, touch the local file before the next rb.sh (sync restores the older mtime: stale C++ object).

## RESUME HERE (11-26 21:55 UTC) — read first

Queued: df113102 (Mirror skips the sketch's regions), 8742ccbc (parity connector, 14->15/27), 0a0a16acf (kernel
shown_topology: crosses_closure walks the seam past later rings' vertices; hunting-knife Split 4 48 -> 51/52; the full
corpus run with a print showed only hunting-knife takes the new path; T1 a_ring_round_a_lofts_closure_keeps_a_vertex_there).
NOW (lead 22:1x, core told): hunting-knife Fillet 8 "HANDLE" 16/34/20 vs live 15/37/25 (feature 51, dump index 51 with
bin/edgedbg.sh c2-hunting-knife + skdbg-parity.patch; edgecmp.py ... "Fillet 8" HANDLE corp/edges 51 3), then
c2-surf-workshop-knifehandle Mutual trim 1 (core's list). SURF-INTRO-CAR waits on live.
surf-intro-offset Offset surfaces 1 (22:07): NOT the offset. Its source, Derived 1's "Car" (derived studio b7635b82,
run as its own doc: cp models/c2-surf-intro-offset/derived/b7635b82*/* models/zz-surf-derived on vibex7; its wire-count
DIFFs are the recording's), differs from Loft 1 on: Loft 1 sheet 12748.845 mm2 vs 12749.860 (two projected curves),
Lofts 2-4 about -2 mm2; Car's end at y 254: fillet ends z 15.31 on the side (live 15.206), end edges 20.145/24.733 (live
20.042/24.800). Tried: projected curves by arc length (edge_by_arc_length) -> loft areas match live but the Car's edges
move 5x further from live's (sum |dl| 2.07 vs 0.39 mm) and surf-intro boundary/fill/ruled/mutualtrim lose a feature
(Tail fin up to a Car vertex): reverted. Asked live: REQUESTS SURF-INTRO-CAR (that studio edge by edge). Next on answer.
Debug: git apply /root/skasm-scratch/skdbg-parity.patch (SKDBG edges/vertices/faces-N.json per traced feature),
bin/edgedbg.sh <doc> on vibex7 (~/tmp/skasm/corp/edges; edges-old = before the arc-length try), bin/edgecmp.py.
Lead 21:xx: nuts Sweep 1 + parting-line Rib 1. Both are NOT sketch/translation: reported back for core/bool.
- nuts Sweep 1: profile + helix right; live 3 cylinders/2 other, ours 2/3: the thread's flat (a profile line parallel
  to the axis, r 2.0 mm) sweeps a multi-turn helical strip on a cylinder, ours a B-spline. Patch
  /root/skasm-scratch/nuts-helical-cyl.patch (features.cpp exact_helical_cylinders takes lines + unwrapped_cylinder_pcurves,
  with SKDBG prints) makes both strips exact cylinders (valid faces) but OCCT's Boolean then fails "non-manifold"
  (also with only the r 2.0 one): bool's merge territory (merge_cylinder_* in boolean.cpp).
- parting-line Rib 1: rib profiles right (their 3 mm ends match live). Ours merges the drafted side wall's edge at
  y ±21.77 into one (68.79 mm) where live has 41.30 + 27.52 (a vertex near x -15.5, z ~32), and splits a 0.224 mm piece
  at (-21.5, 9.95, 3) off live's 8.56 mm line: edge merging after the union (core/bool). Edge dump: temporary SKDBG
  writer in parity.rs our_parts (removed) -> ~/tmp/skasm/corp/edges/edges-13.json on vibex7.
SKETCH-ISO-ORIGIN-ALIGN: no inference bug (T1); psui takes the replay approach fix (their 1e9efbed7).
MEASURE-MAX-TIE: live 17:16 says no geometric rule (kernel vertex order): closed as note, nothing to match.
ASM-DRAG-REVOLUTE-ANGLE: live 16:45 confirms the pin turns AGAINST the pointer (+20/+40/+80/−40/148−8 px →
−11.82/−21.95/−33.96/+24.04/−39.55°, iso 0.0632 mm/px). No rule fits all five: the angle of the pointer's hit on a plane
square to the axis fits the three rightward takes within 1.3° only with the grab behind the axis (R≈5–6 mm, 70° from
screen-right), −40 gives +30 (live +24). New REQUESTS "skasm 11-26 … the angle along ONE drag" (stepped drag, upward
drag, second press point). Drag code: assembly_view.rs ~3838 (grab) and ~4450 (SolveOptions drags, drag_view).

DONE (lead 18:0x translator side of the 11-26 refills): 27 refilled docs on vibex7 (bin/corp.sh, corp3.sh): 14/27 -> 15/27,
395 -> 397/483 features: prize-wheel-tim (a mate connector known only as a point BODY keeps its query: parity.rs
connector_known_only_as_a_body + T1). No other translator cause; c2-surf-intro-ruled's Ruled surface sits behind the old
Tail Fin spline area (1.2e-5). To core/bool: nuts Sweep 1, screws Move face 3, gamma/wire-clip Boolean 2 (imported),
hunting-knife Split 4, impeller Fillet 3, parting-line Rib 1, surf-intro-offset Offset surfaces 1, knifehandle Mutual trim 1.

QUEUED df113102: mirror-no-line s11 still differs on green 20:13 (e709bc2d1's T1 fed the plane's pick directly). The real
pick past the selected circle found the circle's own REGION; fix (UNCOMMITTED): sketch.rs sketch_hover_id's Mirror skip
also passes over the open sketch's regions; T1 sketch_ui_tests mirror_before_its_line_passes_over_the_sketch_region.
uip2.sh: both mirror-no-line scenarios match (28/28 states); mirror tests 6/0.

Host: every build and test on **vibex7** (`NOSHAPE_RB_HOST=vibex7`). Run: `cd /root/projects/noshape-wt/skasm && git diff
--name-only | xargs touch -c && NOSHAPE_RB_HOST=vibex7 timeout N tools/tiers/rb.sh bash -c "$(cat /root/skasm-scratch/bin/<s>.sh)"
> ~/tmp/skasm/<x>.log 2>&1` (run_in_background, no &). Speed T2: sp3.sh (sp4.sh = same with SKTRACE, trace code removed).

Queued (land queue, 12:4x): everything since 00ff2b12c (speed T2 guard, polygon/len-2022/search/fonts tests, fillet
radius per document, S1200 row) plus 11-26 afternoon: fe43422e9, 5e5082003, 9b2574ea5 (audit tests), 74d349406 + b31478903
(qa 11-26 assembly tickets), TICKETS rows.

First-drag P0 (lead 11-26) closed: the 712 / 377 ms were the test's wait for the hover pick readback, not the drag;
begin_drag 0.25 ms cold. T2 guard: first move <= 54 ms (S50 7.7 / 15.0, S200 11.5 / 24.5, S1200 27.7 / 47.2 ms).

qa 11-26 12:3x assembly tickets: ASM-MEASURE-BRACKET-KEY (state didn't report the open panel), ASM-REPLICATE-MATED-PIN-ROW
(no target scope = incomplete), ASM-FASTENED-SAME-INSTANCE-FLIP (one instance: icon unturned) fixed + tests.
ASM-DRAG-REVOLUTE-ANGLE waits on live (REQUESTS "psui 11-26 11:33"): live's take turns the grabbed point AGAINST the pointer
(-39.3 deg CW), no pointer-following rule gives that (+21..24 CCW; ours +27.9 CCW). Drag code: assembly_view.rs ~3838.

Lead 11-26 13:15 order: (1) qa's 4 asm rows: 3 fixed + T1s (59b79d850, 92fca7922, in land 4ef66cf5), DRAG-REVOLUTE-ANGLE
waits on live. (2) first-week rows: Replicate's mate list fixed (assembly_list `mates` = the Mate features list, a
pattern's mates under its `patterns` entry; ASM-REPLICATE-MATE-LIST); REPLICATE-INSTANCE-ORDER was db75ab510 (landed, row
ticked); MEASURE-MAX-TIE (P3) needs a second live tie take (noted in its row). (3) then the 1866 (d) retake when live
answers.

Sketch feel-coverage audit (lead): DONE 11-26 13:10, all 95 sections of /root/skasm-scratch/audit-sections.txt
checked (notes per row in /root/skasm-scratch/audit-checked.txt). Last batch: SKETCH-PIERCE-CURVE-RIGID fixed (a curve
tied by nothing else slides the shortest way onto the pierce point before the solve, `Sketch::slide_pierced_curves`;
only Pierce: live data covers no point-on-curve Coincident to a fixed point), row 3 (Enter with Line and nothing pending
assert). Still waiting on live: inference-1866 (d) (REQUESTS skasm 11-26 12:51).

qa notes (no action): translator 423d6b45 on 57033e1c9: 34 gap docs, 5 better, 0 worse (cf-surface-pattern 9->36/39,
lora-enclosure-ribs 46/46 MATCH); Assembly 3 numbers pending (qa-tr4). Driver fix ada3263b: asm-face-menu/fastened 9/10;
only asm-face-menu-select-other differs (no Select other popup in assemblies; asm's, routed to the lead by qa).

## In flight (11-22 17:45 UTC)
- CHECKING 2c5bffa7 (17:29, carries ab6987cc + the BEND-FACE-RECLICK fix): corner breaks in the flat (sm_flat.rs Break::
  Chamfer / ChamferAngle / FilletWidth / Conic(first, second, rho): asymmetric = ellipse quadrant w = sin θ/2, conic w =
  rho/(1-rho), a rational Bezier via make_bspline; first side n·(d1×d2) > 0) + model F (curved rips pulled back by the
  clearance; build_part refuses only curved bends). T2 sheetmetal_frames corner_break_*.
- 2f05e73c4 (committed, not queued yet): parity LIVE_SCATTER + LIVE_LINES_AS_OTHER for corner-break from feature 34
  (lead 11-22: live's conic / asymmetric / curvature corners are B-spline approximations, live/skasm/cb-curves-1122;
  our exact conics stay). Doc 35/37: 35/36 differ on the curvature corner (magnitude 0.7), still a circle on purpose
  (live's curve fits any G2 quartic/quintic to its 1.6 µm noise).
- Lead 18:0x: took from psui SKETCH-DIM-PLACE-PICKS-PLANE (fixed 18:2x, dimension_skips_plane checks the outline at the
  press) and the Part Studio FEEL-MC-* inference P0s. Plan: move asm's chooser (assembly_view.rs ~3170: 47.5 px square,
  midpoint reach, 15 px edge ends, MidAxis, entered -> centroid, Shift lock) into one pure fn by inference_candidates
  (crates/assembly eval.rs), both views call it; AFTER psui 3ff88768b (Shift lock, ConnectorLook::Placed, hover mask
  "with" layer) and asm f028bfc94 (dots on top = CAP-MARKER-HIDDEN, infer_vertex_glyph) land (asm keeps off the chooser
  meanwhile). Then MARKER-SHAPES (midpoints squares), EDGE-TRIAD-HIDDEN (Z on top), PS-VERTEX-LOOK, EDGE-PICK-RADIUS
  (~6 px, rim back half), MARKER-REACH (REQUESTS 18:08), PICKED-OWNER / SHIFT-NEAREST re-scored after psui's land.
- Live sketch-edit-feel-1122 (lead P0 feel set item 1; behaviours "skasm sketch editing feel gaps"), IN PROGRESS:
  S1 dim box: applies only on Enter; a canvas click keeps it open, unfocused, formatted (format_dim_box, commit_text);
  Tab (SketchDimBoxTab in key context "SketchDimBox") formats, stays focused; Esc reverts to dim_box_focus_text;
  underline #1651B0 focused / #d7d7d7; a press on the unfocused box refocuses all selected. Test
  dimension_box_applies_only_on_enter. S2: radial_dim leaders (outside: text→rim, arrow in; inside: Ø whole diameter,
  R centre→arc; off an arc's ends: leader to the nearer end); angles keep the placed sector (Sketch::
  orient_angle_sector at add_dimension, Hints.sector flag so old docs keep the label sector) and the arc runs on to
  text outside it. S3: selected glyph's entities unlit with the pointer away (SketchEditor::lit_picks); #fab601, box
  never picks glyphs, tiles drag: already so. S4: Trim circle pieces already so; Extend two clicks already so, but
  past the boundary: 11-18 (click 42 px past stops at the crossing) vs 11-22 (preview runs past): REQUESTS 18:08 R6.
  Open: the dimensioned line lit light orange while the box is open (check).
- (landed or queued) SK-BOX-FILL (scene SketchEditor::box_ends; psui sketch.rs render_sketch_labels draws app-core
  box_overlay, the polyline box gone; screen_to_plane cfg(test)); test backtick_on_a_clicked_sketch_line_opens_select_
  other_by_the_pointer. qa's SK-CTRL-BOX / SK-SELECT-OTHER were on green dc779d69f (15:58), before 905188129 (16:21)
  fixed both; sketch_boxes_take_whats_inside passes (GPU test, vibex8). Next: sgd.sh run -> commit, TICKETS rows
  "fixed, to verify", land.
- QUEUED ab6987cc (16:32): closed straight hems at a corner unfold off their own edges (rolled_strip tests the axis by
  the edge's curve ends; a closed corner's shared vertex is off the hem line): cov2-sm-hem-jog no false flat collision
  INFO; T2 sheetmetal_std closed_straight_hems_unfold_off_their_edges. SM docs (26): 23/26 match, nothing worse.
  hem-jog left: Part 1 29/56/29 vs live 29/61/34 at the closed corner (live: 2 mitre planes + 4 spline faces,
  behaviours "skasm (11-21 19:26)"), optional.
- FAILED b1998f3d (16:48, handoff rebase conflict; the same commit rides under ab6987cc's job): BEND-FACE-RECLICK-EMPTIES fixed again (held_face_under: kept wherever the preview has ANY
  face at the held face's depth, face_depths; a Flange before the Bend renames the plate's face); sm_feel test now with
  Flange 1 + the field clicked, fails on 049f4e313. TICKETS row "fixed again ... to verify".
- LANDED 16:21 0cc55505 (sketch gesture cells + CI e2e scratch name) as 04cc09dc; 16:26 3af78749 (frames: trim group
  unify, end cap circle at offset radius, gusset offset/aligned as std: cov2-frame-corners 23/23; UIS-ASM-START-FIRST-
  INSTANCE fixed) as a21fba49.
- Report to the lead when the queue is empty: 0cc55505/3af78749 landed, b1998f3d + ab6987cc results, model F state.
- Sketch long press: live = a release selects only if held < ~0.5 s (<= 504 ms selects, >= 533 nothing), same on a
  sketch line. psui adds app-core Viewport `long_press_cancels` (Part Studio 520 ms) for Drag::Pending(Left) clicks;
  sketch ToolDown/ToolUp picks (press_on_capture_pick / tool_captures_left) are mine once psui's change is on main.
- Open: live lists "Face of Sketch 3" twice in sketch Select other (we list once); a circle centred level with the
  Origin adds a construction Origin point a window box takes (not asked of live).
- Model suite 14:2x (vibex6, suite-1122b.log): 130/188 docs, 2021/2680 features; no doc's first difference is a sketch.
- REQUESTS 12:32 ANSWERED (live/skasm/lenbox-1122, behaviours "skasm length box side"): the line's length box sits LEFT of
  the drawing direction, centred on the perpendicular through the middle, near edge ~13-14 px off (A right-to-left: below
  +25 px; B downward: right +41; C 2nd segment: above -27; D down-left: 35 px down-right on the normal); only the last
  finished segment has a box; in iso it lies in the sketch plane. Midpoint: from (20,15.5) the level wins (end (0,15.713),
  HORIZONTAL + VERTICAL to the midpoint, no diamond); from (20,25) diamond + MIDPOINT, end exactly (0,15). Box side +
  offset (13 + 27.5|nx| + 12.5|ny| px) done 18:4x (scene line_length_field). TODO (P1): ours ends level ∩ the EDGE
  (coincident, glyphs horizontal + coincident: apply_external_snap's direction_onto with midpoint: true); live ends level ∩
  the VERTICAL through the edge's midpoint, constraints HORIZONTAL (line) + VERTICAL (end, external midpoint), glyphs
  — and |, dashed guides along the level and through the midpoint (E.json); differs on a slanted edge. Needs an external
  midpoint point; test a_level_line_onto_a_model_edges_midpoint_ends_where_the_level_meets_it to update.
- REQUESTS 14:30 ANSWERED: /root/parity/models/c2-constrained-surface/refs.jsonl (1254 lines): feature 4's 1121 vertices
  refs resolved (id, VERTEX, point, body, createdBy: Linear pattern 1 960, Sketch 1 80, Sketch 2 80, Origin 1 IB) + the
  Sketch 1/2 constraint externals (IB origin, JEC mirror face, JDC angle face); Sketch 2's DISTANCE BEDuJiRx8D0e
  externalFirst = IF, a VERTEX at (0,0,0) on body JFD. TODO after the P0s.
- REQUESTS 18:08 (open, live): mc-reach-1122 (the Part Studio inference reach: ratio vs px margin to the centroid).
- SM firsts left: corner-break model F (in flight), sm-loft-basic apex (archive "Loft apex 11-21"), hem-jog corner counts.
- REVERTED ab958b87b (Bend split-piece naming, bend-twice) by core in bad9c09e (11-24): it broke c2-sm-rocker-enclosure-sm (Bend 2 "Select a planar sheet metal face.", the rest cascades). Parked; redo later with the rocker as a counter-case. Rebase on bad9c09e once it lands.

## Next
- 850efe Extrude 6: bool's (P1 for them, 3b6725b2). Extrude 1-5 match live; Extrude 6's union leaves its r4 tool cylinders and
  Extrude 2's coaxial r4 ones unmerged (ours 33, OCCT 31 with a bad merge, live 28). Axes exact to 1e-12 mm: not the sketch.
- Midpoint alignment landed (303e9d91); live has no circle quadrant inference, nor do we: nothing left there.
- Handed: surf-intro-simple Loft 1 (core), surf-intro-examples Fill 1 overshoot (lead to route), welding-config
  Extrude 8 (core, fixing), manualblend Sweep 2 area / Move boundary (core).
- Form speed P0 binaries /root/skasm-scratch/apps: delete (done).

## Waiting on live (REQUESTS)
- skasm 11-26 12:51: a Line started ON a held line off its midpoint, PERPENDICULAR (1866 d) or VERTICAL (ours, 11-19)?
- skasm 11-24 20:15: sketch dimension text in iso, in the plane or upright (the Offset's "5" is in-plane; ours all upright).
- REQUESTS 6628 (glyph row moved off a taken spot, wf13 s14): live tried 3 runs, no clean boxes yet.
- Answered 11-18 13:xx: wave-washer sketches.json (Sketch 4 / 3 solved inward) and surf-intro Derived 1 sources
  (c2-surf-intro-*/derived/<id>/, live.jsonl by rollback): rerun wave-washer and the surf-intro docs.

## qa tickets waiting
- None open for me: all marked fixed / to verify in TICKETS (11-22 10:2x). Next: whatever qa / the lead files; else the
  "Next, in order" list below (glyph row off taken spots, hem-jog counts are optional).

## Next, in order
00. lead 11-20 SM suite models / qa 00d: all match but c2-sm-loft-basic (apex, above). Mac 12:30: 22/23, 259/260.
00b. qa P2 SUITE-INTRO-TAILFIN-INTERSECTED: LANDED 37638c76: an Intersection lands within 1 µm of live's ends (ours 0.19 µm
   off): no INTERSECTED left / no take-back in surf-intro boundary/fill/mutualtrim/ruled (A/B over the 7 INTERSECTED
   docs: nothing else changed). Left: Tail fin surface area 1.2e-5 off (3567.145 vs 3567.188 mm², ~0.6 µm of profile
   length, cause not found) and 3D fit spline 1's shape (starts x 32.70, live 33.94, same ends and start direction):
   core's (fit spline), told via the lead; Boundary surface 1 fails on it.
00g. A/B 11-21 18:50 (core's asks): asm-scissor-lift (asm P0) and c2-surf-intro-mutualtrim, parity.rs only.
   Studio 0139f2 Extrude 8: region_at tied Sketch 1's regions with Sketch 6's projected ones (same plane, point, area);
   by_geometry now takes the sketch the region query names. b582441a Extrude 1 KICB (as a Derived source, no refs):
   region_from_query's exact-boundary rule took a sliver beside one of three named pieces of the slot line; a region
   must have as many pieces of each named curve. mutualtrim: SWEPT_* of a Ruled surface (`<f>.….patch`) = its part,
   its face on the curve, its edge from the curve's start / end (ruled_piece_from_query), not the sketch edge.
   Plus curved rips with no pull (corner-break model F). A/B on vibe2: skasm-scratch/ab6.sh (~/tmp/skasm/scm/sc-<doc>:
   studio copies + refs.jsonl, mode 700, delete after). Default builds on vibe2; the Mac only via its one 4-job nice-19 slot (DECISIONS a16b39297).
0. USER P0 feel: rows of docs/parity/interaction-feel.md in my areas are "=" now; Hover timing is psui's.
0b. DONE 11-21 13:35: sketch-line-from-midpoint / sketch-bezier-polygon / sketch-spline-handle-arm match with the camera
   (3/3, 40/40 states, green 6241cf347 on vibe2; skasm-scratch/bin/uipg.sh); the 7 asm takes are asm's.
1. LANDING 11-21: a DISTANCE to a model circle in a sketch without live's frame takes our frame (loft-paths-guides
   Sketch 2 solved, Mac suite otherwise identical). loft-paths-guides left: Sketch 4's 3 PROJECTED; Sketch 6's take-back
   (0.5 in to JUV, Extrude 1's seam line at x -50.8, ours elsewhere: 390 mm move; older than this). (Sketch 5's PIERCEs on its
   Intersection's ends are skipped as the tool's own). The other PIERCE take-backs (09:20, sec.log) all sit behind an
   upstream difference: surf-intro tail fins (Intersection face from the unbuilt Derived 1), manualblend Sketch 6 / 7
   (sections on Sweep 2, wrong after Sketch 5's CONCENTRIC), pipe (core's Loft first), knifehandle (Sweep 2 first).
   Unfound PROJECTED (45): mostly qCompressed queries with no ids (hunting-knife Sketch
   12, no feature lost); rocker-enclosure's wait on core's split-face fix.
2. Suite 11-18 05:45 vibex8 (~/agents/skasm-keep/suite-0545.log): 88/126 docs, 1292/1585; untranslated sketch
   constraints 121 (45 PROJECTED model geometry not found, 24 PIERCE rejected: loft-paths-guides, surf-intro tail fin,
   manualblend Sketch 6/7). surf-intro-examples Fill 1 (area 2.6x live) and -simple Extrude 1, -mutualtrim Title next.
3. core's sketch cases below. Rocker-enclosure Sketch 4's projected circles: bodies RXBD.. outside the part box
   (x 45-60 mm), waiting on core's split-face fix.

## Agents
Thread ids only in /root/lead-scratch/roster.md (lead 11-19 23:00): read it before every message_agent; never copy ids.

## Waiting on others
- psui: told 20:3x the tab row is a pick difference (live hit Flange 1's wall).
- dx: cf-spur-gear's per-host Sketch 2 failure = the near-singular sketch 62893b1ed takes back (told 21:3x).
- Not mine (handed): knife / impeller geometry (core); fan-blade Boolean 2, gamma / wire-clip Boolean 2, shaped-flange
  Booleans, surface-pattern sphere cuts (bool); setback fillet (blend); hex-bookcase mesh Uses (dx).

## Open questions (none blocking)
- hat15b Sketch 1 (inserted in the doc's last microversion 1229, 11-17 ~17:30): its used point 19 (Vertex ref) was
  stored at (33.679, 45.182) mm but resolves to the vertex at x 34.75 in 0.4.43…main; nothing of the model lies at the
  stored x in any build. Not upstream geometry (not core's). Not reproduced: today's snap there stores 34.749999642 (the
  mesh's f32), now the vertex's exact point (`a_model_vertex_snaps_to_its_exact_point`); no edge or vertex of any part
  lies at the stored x. 8b481251 makes the editor take the solve on opening, so the doc edits right.
- s236 (fuzz probes 11): live solves three linked quads at once; per-case placement rules don't converge. Decision
  for the lead if fuzz work resumes there. s228 has its rule (grow_slot); s226 is 3 µm off (live's anchor drifts).
- Jog at its reduced angle: our flat lays two bend strips 0.73 mm over each other (features_c
  jog_preserve_material_off_and_errors' second case; live's doesn't): the jog's definition has two middle faces 0.79
  mm apart, so coplanar_rip doesn't join them.
- Sheet metal "Collision in sheet metal flat pattern." INFO for zero-gap contact at a tear (config-assembly 08590a's
  Flange 1 … Mirror 1): needs a contact rule, not an area check. (tablet-stand's was the curved wall: fixed in A.)

## Current numbers
- Model suite 2026-11-16 00:01 vibex6 (suite-2354.log): 80/111 documents, 1019/1292 features (24 documents new to the
  set). Sketch constraints left to the solved geometry: 586 over all, 74 over the 87 of 2026-11-15 (16:10: 83).
- Sheet metal speed, quiet vibex6 19:00, ops binary of 17:43 (ours vs live ms): corner-break 1637-1782 / 1972,
  shaped-flange 809 / 1026, overcut-dogbone 210 / 270, hem 65 / 95. All four are faster than live; the suite's slower
  figures were host load.
- Exchange: model-plus STEP / IGES import in live as 58/151/94 (6f5b151e snap_coplanar); dx "live imports ours" 43/48.
- Sketch fuzz vs live: 801 of 801 counted (29 live defects, 29 known settles, of 830); probes 20 11/11.

## Hosts and rules (mine; DECISIONS.md has the general ones)
- Builds and crate tests on the Mac: `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c '…'` (one slot; rb.sh keeps file
  times: touch an edited file inside the command when a result looks cached). No suites, pairs or app runs there.
- Suites and A/B pairs on vibex7 (lead 11-26; not vibex6) through `~/bin/slot <cmd>` there. ~/tmp on vibe hosts is pruned after
  6-12 h: lasting binaries in ~/agents/skasm-keep (cli-*, ops-a / ops-b).
- Any change touching projection / Use: userdocs check (hats hat8 / hat15 / hat15b, dock) on vibe5 against 0.4.52
  (~/qa-rel/0.4.52/noshape-cli) before landing: candidate CLI built on vibex6 (buildcli.sh), copied with `scp -3` via
  this host (vibex6 can't reach vibe5). The private documents only as mode-700 copies in ~/tmp/skasm (or userdocs.py's
  ~/tmp/qa/ud-<pid>), deleted after with their outputs; never in the repo.
- Live captures: append to /root/onshape-research/live/REQUESTS.md (timestamps from `date -u`).

## How to run my tools (/root/skasm-scratch/bin)
- fullsuite.sh <log>: the whole model suite through rb.sh on $HOST (default vibex6); wrap the remote command in
  `~/bin/slot`. dropped.py <log>: count the constraints a suite log leaves to the solved geometry.
- ut3t.sh <doc>: one model-suite document with NOSHAPE_PARITY_TRACE (translator TRACE lines, untranslated, DIFFs).
  ut3p.sh <docs,comma> <models dir>: the same from another models dir (a fresh copy), binary kept as skasm-keep/ops-c.
- smab.sh: release ops test binaries for skasm-base (A, /root/projects/noshape-wt/skasm-base: reset it to my
  branch's base first) and skasm (B) on vibex6 -> ~/agents/skasm-keep/ops-{a,b}; vibex6 ~/tmp/skasm/smrun.sh <runs>
  <docs,comma> interleaves them (A/B by the match lines' times).
- buildcli.sh <name>: release noshape-cli -> ~/agents/skasm-keep/<name>.
- Profiling: NOSHAPE_KERNEL_PROFILE=cpu, NOSHAPE_FS_PROFILE=1, NOSHAPE_RECORD_BOOLEANS=<dir> (one .brep + .txt per
  distinct Boolean); Mac `sample` + sample_under.py <sample> <root symbol>.
- Fuzz: fz/cmpprobe.sh <set> <case> (initial / ours / live); probe.sh runs a probes/zz_*.rs test copied into
  crates/ops/tests (zz_sketch_speed, zz_skdump, zz_sksolve; never committed).
- stepadj.py: coplanar adjacent planes in a STEP file. cfg.sh: one assembly studio alone in the model suite
  (archive: "config-assembly's sheet metal studio 08590a").
- Parity translator changes asm made for the assembly corpus: archive section "Parity translator changes by asm".


## Moved from the handoff 11-29 13:5x
## NOW (11-27 19:50 UTC)
- QUEUED (lead reports): 1748d8ca (skasm-base, ASM-MISTAKE-ERRORS), fdd7c592 (spline Horizontal). Landed: f06aa0b2.
- A/B NOT RUN: the abrun.sh task hit the 2 h background limit at 20:2x still waiting for vibex8's slot (qa's 17:48 suite held it). Restart it step by step after the tests (each abb.sh / abs2.sh call its own background run; skasm-main is on branch skasm-snap-wake2 or detached main, check before building): ~/tmp/skasm/ab-base/score.log vs ab-new/score.log on vibex8; land skasm-snap-wake2 only if new >= base; then rm ~/tmp/skasm/ns-base ns-new.
- UNCOMMITTED in worktree skasm (on top of 39eb9a022a), all with T1 tests, waiting for vibex8's slot (runs: t8s.sh revolute test, tsc.sh "" scene lib, tsk.sh sketch + part-studio-ui the_parity_state_lists_sketch_geometry):
  - ASM-DRAG-REVOLUTE-ANGLE: assembly_view.rs drag start: instance_dof 1 + a Revolute on it -> plane_normal = the mate frame's z (live rev-drag-1127; fit: centripetal angle in the plane square to the axis). T1 a_part_on_a_revolute_is_dragged_in_the_plane_square_to_its_axis. Then replay asm-drag-revolute-turns + live/skasm/rev-drag-1127; close one of the 3 duplicate TICKETS rows.
  - SPLINE-END-DERIVATIVES: our curve already is live's (natural cubic, centripetal params: matches live to 0.01 on 3 takes); only the state reported handle offsets. ui_script.rs now reports nurbs::handle_ends (made pub). Test assert (40,60)/(40,-60).
  - DELETE-CORNER-KEEPS-LINES (delete_selection drops line/arc end points), RECT-ZERO-SIZE-SECOND-CLICK (first corner kept), DIM-ZERO-ACCEPTED (line Length takes 0), SLOT-ON-CIRCLE-REFUSED (circle/ellipse: picked, next click "A slot could not be created for the selected curve."), CHAMFER-CORNER-POINT (sketch tools.rs: sharp stays a plain point, legs on own start points coincident; onshape_ux test expectation corrected per live state), DIM-SAME-ARC-TWICE (picked curve clicked again unpicks), SPLIT-CLOSED-TWO-POINTS (Sketch::split_closed + Split asks "Select a second point to split closed curve."), CIRCLE-RIM-ON-LINE-TANGENT (rim at the perpendicular foot on a line within 6 px, not near its ends: TANGENT).
  - TRIM-COINCIDENT-AT-CUT: test a_trimmed_rectangle_edge_ends_coincident_on_the_crossing_line is a probe (point_at_cut already adds one); if it passes, the live 6 vs ours 5 is elsewhere (origin coincident?).
- PARKED for live captures (REQUESTS.md "skasm 11-27 19:44"): 3PT-ARC-SEMICIRCLE-SNAP (live snapped 14.5 px off vs arcmid 7.5 px), PATTERN-EMPTY-CLICK-COMMITS (click-commit commits, two-entities not), MIRROR-ABOUT-POINT (our pick passes the point to the axis behind; live copies onto the circle with SYMMETRIC).
- After the tests: debug build + uip3.sh replay of the batch-6 takes (sketch-spline-*, slot-on-circle, mistake-delete-rect-corner, rect-zero-size-click, dim-typed-zero, dim-arc-angle, chamfer-too-large, split-circle, circle-rim-on-line, trim-rect-edge-at-crossing) on vibex8, then commit + land.sh.
- Remaining batch-6: SLOT-ON-SPLINE, INFERENCE-HORIZONTAL-RANGE, OFFSET-DISTANCE-FROM-CLICK (3 takes); P3s SLOT-CONSTRAINTS, ARC-ENDPOINT-ORDER, DIM-NEGATIVE-KEPT, DIM-INVALID-TEXT-SELECTED, Q-SELECTION-LEAVES-TOOL. Then Fillet 1 + Move extension, SKETCH-LINE-ON-LINE-INFERENCE, ASM-DISPLAY-STATE-CREATE, ASM-PART-STUDIO-IN-CONTEXT-ORIGIN.
- live 11-27: batch 7 (spline-fillet-asm, 33 takes) and 7b (asm-import-step-*, 13 takes) queued; behaviours "Depth batch 7"/"7b".
- Lead 11-27: SM-LOUVER-PATTERN-SLOWER / KNIFEHANDLE under the 11-18 bar, not P0. Hosts: skasm on vibex8 via ~/bin/slot only.
- Scripts (/root/skasm-scratch/bin): uip3.sh <names>, t8s.sh <assembly-ui test>, tsc.sh <scene filter>, tsk.sh <part-studio-ui test>, t7b/t8b/t9b.sh (skasm-base), abb.sh/abs2.sh (A/B).

## NOW (11-27 06:3x UTC): Fillet 1 (knifehandle) diagnosed, waiting on live (REQUESTS 06:26 KNIFEHANDLE-FILLET1-TIP). The jump checks are NOT the cause: with all checks off (SKJUMPGO) the loft is "inside out". Stations are uniform in edge parameter (pstep 0.65-7.4 mm), so the big centre steps are sparse stations, not jumps. Real geometry (SKN=296 dense run, /root/skasm-scratch/f1st2.txt: p, centre, gap, contacts t0/t1 per station): (1) near the tip the edge bends at R~3.4 mm < ball offset ~5 mm: the centres run BACKWARDS (swallowtail) at y -6.5..-9.3 and +6.6..+9.3; (2) at y -10.9 and +10.6 the contact on support 0 JUMPS 4.3/5.6 mm in a 0.25 mm step (ball touches face 0 at two places: top z~11.3 vs side z~8.9) = a crease; live has 6/10/7. Fix needs live's face layout (trim/crease). Core OK'd jump-check edits (checks are in ball_tools; core WIP core-rf changes the incremental one: keep it reading centres, room for 1 longer end step). Debug: f1dbg.patch + SKST/SKAREA/SKN prints, bin/khblend.sh. SKETCH-LINE-ON-LINE-INFERENCE: 1 mm asked live (REQUESTS 06:12); 3/12 mm: ours' line 4 ((-3,-10) on rect top edge to (-3,0)) gets COINCIDENT+HORIZONTAL+PERPENDICULAR+VERTICAL, live without VERTICAL (likely pt-pt vertical with line 3's start x -3); REPRODUCED headless (/root/skasm-scratch/lineinf-probe2.patch, Esc = ed.cancel(), the runner's 8-step approach at 0.27559 mm/px): the approach to line 4's start passes 6.8 px from line 3's start (-3,10) -> our snap (7.5 px, no rest) wakes it -> line 4's START takes VERTICAL with it. Live's recorder (live2-scratch/uip/run.mjs) sends the 8 steps back to back; our ui_script sleeps 20 ms per step; live feel 11-18: a 10 ms rest wakes, a fast pass doesn't. Decision asked (lead 06:5x): app wake needs the snap held >= ~10 ms + runner steps back to back?
- LEAD 11-27 06:1x: knifehandle Fillet 1 is MINE (blend parked, core busy with the impeller); coordinate with core before touching blend_section.rs (core edits it now). After compaction: 1) Fillet 1 rolling balls near the tip, 2) SKETCH-LINE-ON-LINE-INFERENCE after asking live about the 1 mm contradiction. Fillet 8 stays parked.
- LEAD 11-27 06:4x APPROVED (do after compaction): (1) snap wakes a point only after it is held ~10 ms (sketch_mode.rs pointer_move's `snapped` wake; wake on the next move/click if held >= 10 ms) + a T1 (the probe in /root/skasm-scratch/lineinf-probe2.patch -> a real test), and update psui's docs/parity/interaction-feel.md row "Alignment with another point"; (2) crates/app/src/ui_script.rs approach moves back to back (drop the 20 ms sleep between the 8 steps, as live run.mjs). psui told 06:4x (owns ui_script.rs); psui's 17dc749b6 (not landed yet, within the hour) adds a `rests` closure at the approach's start: rebase onto it and keep it. Before land: rerun the full Part Studio + sketch shard and an assembly sample (the count must not drop). Fillet 1 waits for live (REQUESTS 06:26).
- STATE 11-27 08:08: commit 'skasm: a snapped point wakes ... back to back' in the worktree (not landed): POINT_WAKE_HOLD 10 ms (a click on the point wakes it at once: the bracket UI test), ui_script.rs approach + drag approach back to back (psui's 17dc749b6 `rests` not on main yet: rebase keeps it), feel row 101 updated. Green on vibex7: scene 269, part-studio-ui 658, app 54+5. RUNNING vibex8 (restarted 09:14, task btp04pcm9; check ~/tmp/skasm/ns-new mtime > 09:14 and ns-base exist): bin/abrel.sh with the current wake-code.patch (click fix included); rerun if lost, then bin/abshards.sh <bin> <out> ~/tmp/skasm/ab-names.txt (1138 PS+sketch + 53 asm sample) on ns-new, then the non-matches on ns-base; count must not drop; then land.
- queued (qa 11-27 08:1x, TICKETS 5073bdabd, suites/uipdep4-1127): P2 ASM-REPLICATE-ADDS-MATES (live no mates for replicated pins; ours Revolute 2,3), P2 ASM-PATTERN-SECOND-DIRECTION-COUNT (3x3: live 10 instances, ours 7), P3 ASM-PATTERN-CENTERED-ORDER (live <3> 60, <4> -60), P2 ASM-MISTAKE-ERRORS (realign to other instance's edge: 'Mate connector cannot be defined on multiple instances.'; Replicate nothing picked: 'A target scope must be selected.'; mistake-asm-replicate-no-other-hole HANGS after the check in ours: first).
- WIP 11-27 10:5x (UNCOMMITTED in worktree, on top of the snap-wake commit 5eed842c7): (a) ASM-REPLICATE-ADDS-MATES: assembly_ui_state.rs state mates skip generated ones + T1 a_replicates_own_mates_are_not_among_the_assemblys_mates; (b) ASM-PATTERN-SECOND-DIRECTION-COUNT: app-core quantity_field.rs PressEnter counts typed-over text as a change (T1 enter_after_typing_the_same_value_applies_it_and_keeps_the_pattern_open) + Second direction checkbox puts focus on its Direction when first filled (assembly_panels.rs `moved`); (c) hang + ASM-MISTAKE-ERRORS part 2: accept_pattern adds an unscoped/unmatched Replicate in error (unscoped_replicate helper; matched Err -> Some(empty) for Replicate), eval.rs records matched_targets errors for empty Replicate/part patterns in pattern_errors, analysis.rs scope-empty error = 'A target scope must be selected.', state rows list patterns with no copies (before Mate features) with error state; T1 extended a_replicate_without_its_target_scope_keeps_its_row_red. RUNNING vibex7: bin/t4.sh (app-core, assembly-ui, assembly --lib, part-studio-ui; started BEFORE the focus change: rerun assembly-ui). Then replay the batch-4 asm scenarios with bin/uip2.sh (asm-replicate-parts-block-ok, asm-linear-pattern-two-directions-ok, mistake-asm-replicate-no-other-hole, mistake-asm-replicate-features-nothing). Open: ASM-MISTAKE-ERRORS part 1 (MC realign to other instance's edge error), ASM-PATTERN-CENTERED-ORDER, opposite-direction button ('Opposite direction is not shown' in asm-*-pattern-*-opposite/flipped-ok).
- live 11-27 ~10:3x answered KNIFEHANDLE-FILLET1-TIP (REQUESTS ~7222, live/skasm/knifehandle-fillet1-tip-1127/out.json; Handle 6/10/7): no crease edges; fillet = 4 B-spline faces: main band 487.873 mm2, tip cap 118.459 (y +-8.22, z 6.13-11.41), two 3-edge corner faces 16.270 / 16.311; every vertex/edge in out.json. Next after the asm tickets. SKETCH-LINE-ON-LINE (i)-(iv)+1 mm control being recorded.
- queued (qa 11-27): P2 SKETCH-LINE-ON-LINE-INFERENCE (TICKETS acbf0b6b4): Line started on a line off its midpoint, drawn perpendicular: 1 mm off live VERTICAL (ours PERPENDICULAR); 3/12 mm off live COINCIDENT+PERPENDICULAR only (ours adds VERTICAL). tools/ui-parity/run.py sketch-line-started-on-line-off-midpoint-{1,3,12}mm
- queued: ASM-DRAG-REVOLUTE-ANGLE answered (REQUESTS ~7090, live/skasm/rev-drag-1127): no path dependence (150->40 = straight +40 = -21.95; 150->80 -33.96); r60 -29.23, r100 -37.04, r150 -41.26; up u30 +6.24 u40 +7.84 u60 +10.56 u80 +12.81; down 40 -79.18; left flank +40 -22.71, -40 +20.61. r10-r30 read 0.00 (recorder artefact?; 2 px retakes to come in the same answer)
- queued (qa 11-27, TICKETS 22f824cc5, P2): SKETCH-CHAMFER-KEEPS-CORNER-POINT (live 8 ent/17 cons, ours 7/15), ASM-DISPLAY-STATE-CREATE (typed name not in field, Enter creates nothing), ASM-PART-STUDIO-IN-CONTEXT-ORIGIN (origin click not filling the field; check mark does not open the new Part Studio). run.py sketch-chamfer-finished asm-display-states-create asm-create-part-studio-in-context-finished
- 0b33ec60 (pattern "No merge scope selected." + a WRONG Up to part far-side rule) was CHECKING 02:06. Fix forward in
  the worktree: features.cpp op_prism_until leaves out pieces reaching the long prism's end while one stops at the part
  (Part 3 500 mm³; gap case fails); extrude.rs far_side reverted; T1s + e2e pass (vibex8 02:4x). Corpus A/B queued on
  vibex7 (abp.sh upto2.patch = features.cpp + extrude.rs; rerun 03:2x as task bjzr3476d with the 2 h limit after the 30 min one killed the first; build.cpp/core.rs already parked in extend-straight.patch, `git apply` it after the land). Then suites, land
  ONLY those files (+ tests, TICKETS, handoff): park build.cpp/core.rs first (saved: /root/skasm-scratch/extend-straight.patch).
- KNIFEHANDLE-LOFT1 found: live's Extend handle (maintainCurvature false) = Loft 1 ruled straight on along its v
  derivative (B(u,v) = A(u,0) + v A_v(u,0), exact to 1e-15 in live's net), new edge 20 mm along each ruling (live's edge
  midpoint matched to 0.002 mm). Ours: OCCT ExtendSurfByLength (curved, cut at one v) 69.1307. Live's own Loft 1 edge
  is P1 exactly (135.1709 = our 2 x 67.5857); live's reported lengths run ~0.015 short (67.5691 for 67.5854).
  extend-straight.patch (build.cpp extended_straight + extend_face_at straight path; T1 core::a_moved_boundary_runs_straight_on):
  Mutual trim 1 now matches (31/32), BUT Fillet 1 fails ("Failed to fillet selections.", 15 s; was OK): likely the
  C1 joint (curvature jump at v=0, as live's) under the fillet's trim edge. Next: find where the fillet fails (no
  "fillet" kernel dump with NOSHAPE_DUMP_OPS, and RUST_LOG=debug prints nothing in the parity child: put an eprintln
  of the kernel error in detail.rs blend_failed, or a probe on the extend_face_at-42 dump + Mutual trim), e.g. split the
  face at C1 knots for OCCT and join back. Our loft's end tangent
  is up to 0.04 deg off live's (khtan.py): straight on our loft = 69.1754 vs live's surface 69.1591.
  Scripts: khcmp.py, khtan.py, khmid.py, kstep.py (STEP B-spline surfaces), bin/kx-ns.sh, bin/khf1-ns.sh; dump in
  /root/skasm-scratch/khdump.
- hunting-knife Fillet 8 (16/36/22, live 15/37/25): the fillet is between Loft 1 (face 213 in parts-50.step) and the
  Revolve 1 sphere butt; edge at Extrude 10 one closed edge as live (81.399, live 81.385). fillet_split_closed splits
  it in two -> 2 faces (live 1). Live's loft-side boundary is 6 edges, split at 1.056/3.734/31.796 mm from the bottom
  = our loft's double knots with a curvature jump (±1.022/3.621/31.594 on the rim; hkknots.py), not the smooth one at
  the bottom (0.5); but ours also has one at ±38.73 (jump 0.076|0.173) where live has none. Asked live:
  HUNTING-KNIFE-FILLET8-SPLITS answered (live/skasm/knife-fillet8-1127): live's loft has every interior u knot double
  and curvature jumps at all five span-group boundaries 0.0214/0.0593(small)/0.0719/0.3888/0.4674 (livek.py), but
  splits only at 0.0214/0.0719/0.3888; not a curvature, ratio or radius rule (Fillet 8 r = 1 mm). Rule unknown:
  parked (P2). Next idea: the 3 splits/half = a 6-entity profile (bottom, 2 sides x 2, top; Sketch 13 has 6 segments,
  unchecked which sketch Loft 1 uses) while 0.0593/0.4674 come from the other profile. Dump: /root/skasm-scratch/hkdump (bin/f8dbg-ns.sh).
- SURF-INTRO-CAR answered (behaviours "four geometry requests", 11-27 02:25): edge-by-edge in
  derived/b7635b82…/live-edges.jsonl; Fillet 1 end arc 24.8077 mm, side line top z 15.206.
- vibex7 holds ~/.slot-quiet 02:00-04:00: heavy runs then on vibex8 (~/tmp/skasm/corp/models has knifehandle only).
- skdbg-parity.patch applied in the worktree for the dumps: revert crates/ops/src/parity.rs before committing.

## (moved from the handoff 11-30 08:4x: 11-28 sections)
## REPLAY 1128 part 1 (14:3x): 4/21. 13 sketch-used-* stop at step 13 on ONE setup diff: .sketch.geometry[1].derivatives[0][0] live 17.8292 / ours 18.1242 (the setup spline's start derivative) -> fix first, reruns all 13. Others: sketch-rclick-line-circle-menu step 10 constraints 2 vs 3; sketch-slot-on-arc step 6 points[0][1] -4.9087 vs -6.0534; sketch-used-select-equal-circle / submenu-box: import message null at step 12-13.
## NOW (11-28 13:24 UTC): QUEUED d80d6cdd (slot on a spline) and 7487b30e (USE-MID: a Use click within 11.5 px of a model edge's midpoint makes a point; a used edge's glyph still re-uses the edge). Replay running on vibex8 (part 1 of /root/skasm-scratch/bin/replay1128.txt = words 1-21, log ~/tmp/skasm/rep1.log here; part 2 = words 22-41 after).
NEXT: ASM-SLIDER-FILLET-FACE-ORIENTATION: waiting on live REQUESTS 'skasm 11-28 13:3x' (Slider 1 matedCS + fillet connector rule + why REST shows the move before ✓ in slider/revolute takes but not fastened). Survey of /root/parity/models matedCS: X follows the curve's/surface's own frame (Z=±x gives ±y or ±z), not one rule; ours: world X projected, else Y (assembly eval.rs connector_frame / implicit.rs mkx). ui-state reads stored placements while a mate dialog is open (assembly_ui_state.rs 'previewing').
QUEUE after: cf-surface-pattern Loft 1 (wire loft through 3 profiles) 20482.36 mm² vs live ~20480 (Part 1 +0.02 % at Thicken 1); bool files the TICKETS row; likely the section pairing / parameterisation fixed for surf-intro (lead 11-28).
All three items coded, not committed:
1. Offset: live's (10,-4) and (10,-8) clicks FLIP the side (shots: copy -5 -> +5), they hit the hollow arrow (tail on the
   copy, running to -22). Ours: `offset_arrow_at` (whole arrow, 10 px from the segment) for click + hover look;
   `offset_label_hot` (label hover yields to the arrow); ps-ui sketch.rs label click skips when the arrow is under it,
   both label hover boxes use offset_label_hot. Scene T1 a_click_on_the_offset_arrows_tail_flips_the_side PASSED (Mac).
   ps-ui offset_a_click_beside_the_picked_side_drops_it FAILED (live sketch-offset: a click 7 px off the picked line
   drops it; the arrow took it). Fixed after: the scene arrow branch skips when `hovered` is a pending curve. RERUN
   /root/skasm-scratch/bin/toff4.sh on the Mac (scene+ps-ui offset, clippy), then tnext.sh.
2. Chamfer: sketch tools.rs `chamfer` adds Coincident(startA, startB) (live's 13th COINCIDENT: distanceA/B starts on each
   other; point-point coincidents are union-find, no redundancy row). T1 onshape_ux chamfer_corner_cuts_both_lines_... extended.
3. MC corner: already reconciled by 5637f3887c (corner = straight side's end, VertexEnd Z = -tangent = into the edge).
   tests.rs spline_face_inferences_are_its_edges_points now also checks the top corner (40,30,20) Z -z, X +x (live
   rq-1128). Not yet run: tnext.sh (sketch all, scene lib, assembly spline_face, clippy sketch+assembly).
TICKETS: offset + chamfer rows noted; dropped stale union duplicates of ASM-MC-FRAME / ASM-MC-SPLINE rows (re-grep
before land). Then commit, touch -c, land.sh.
Replay: vibex8's slot busy (qa uip 4 h, bool gate, ops); no wait of mine left there. Re-queue bn02so8gg's set
(sketch-rclick-line-circle-menu, sketch-horizontal-key, sketch-vertical-key, sketch-3pt-arc-reversed-sides,
sketch-slot-on-arc + /root/skasm-scratch/used.txt), add sketch-offset-open-chain, then the asm replay.
- QUEUED f5233e5e (the matrix + trim + pattern); handoff commit c6807d5839 rides with the next land.

## NOW (11-28 10:0x UTC): the sketch hover × state matrix
- docs/parity/sketch-hover-matrix.md: 48 =, 0 ?, 0 ✗, 40 L of 88 (14 new GPU cells in hover_matrix_tests, all green on
  the Mac; glyph colours `constraint_glyph_colors` + T1; used points take the constrained colour). The 40 L asked in
  live/REQUESTS.md "skasm 11-28 09:2x" (batch 12): add a cell per new take when it lands.
- Same commit: live rq-1128 answers: Trim hands a cut-off corner to its Coincident partner (point on the trimmed line,
  origin moves with it; sketch tools.rs `hand_over_trimmed_ends`), Linear pattern with a line selected ignores an empty
  click (asked live: line alone / two circles / circular, REQUESTS 09:3x). OPEN from rq-1128: the too-large chamfer's 9
  CHAMFER COINCIDENTs; Offset's 2nd click must not open the box (where is live's label?); ASM-MC top corner takes the
  VERTICAL edge (Z -z), unlike probe-mcq's spline end: reconcile (TICKETS 50).
- Scripts: tmx.sh (scene look + ps-ui hover_matrix::sk_ + glyph T1 + clippy), ttrim.sh (sketch + scene lib + clippy).

## NOW (11-28 08:45 UTC)
- QUEUED (land.sh, no results yet; each carries the earlier ones): 75280e34, dd0fa834, 8728537c, ff59d97f, ab49ca2c
  (Mirror before its line passes over the Origin), 3196c652 (a free line's end Coincident with a used/fixed edge carries
  the whole line = SKETCH-COINCIDENT-FREE-LINE-SLIDES), then: midpoint start on an older held line is Vertical
  (SKETCH-LINE-ON-LINE-INFERENCE: live's rule = Perpendicular only when no held line along it was drawn after its
  Parallel/Perpendicular group), spline derivative T1 (SKETCH-SPLINE-END-DERIVATIVES: the diff was the old state export;
  ours = live), Enter in Display states' name box saves (ASM-DISPLAY-STATE-CREATE), Create Part Studio in context takes
  the clicked origin glyph (ASM-PART-STUDIO-IN-CONTEXT-ORIGIN). skasm-main: 3bb2265e + 643348c2. Fix forward on any fail.
- TICKETS: union-merge duplicates dropped; checked against qa's 1128-0410 replay: ASM-MEASURE-BRACKET-KEY,
  REPLICATE-MATED-PIN-ROW, MATE-ROTATION-SIGN, PATTERN-CENTERED-ORDER match. Batch 6 rows "to verify by replay".
- Blocked/parked: SKETCH-TRIM-COINCIDENT-AT-CUT (needs live's constraint entities), PATTERN-EMPTY-CLICK (REQUESTS 4),
  OFFSET-DISTANCE-FROM-CLICK (live's preview side after the 2nd click), SLOT-ON-SPLINE 3 OFFSET (spline-spline OFFSET),
  TANGENT-ARC-SPAN (complex), ARC-ENDPOINT-ORDER (P3), ASM-DRAG-REVOLUTE-ANGLE (batch 6, verify), ASM-MC-* (50/51).
- REPLAY bn02so8gg waiting in the vibex8 slot (qa's 471-scenario shards since 06:29): rclick-line-circle-menu,
  horizontal/vertical-key, 3pt-arc-reversed-sides, slot-on-arc + 19 sketch-used retakes (out ~/tmp/skasm/uip). After
  the lands: asm replay (mistake-asm-spline-mate-same-part, asm-mc-on-spline-face, display-states-create, in-context).
- Live REQUESTS 1-4 (skasm 06:5x) answered 08:39 (live/rq-1128): see the 10:0x section.
- Hosts: builds + crate tests on the Mac (rb.sh NOSHAPE_RB_HOST=mac, writes only in ~/noshape-host, CLI only); replays on
  vibex8 via ~/bin/slot (uipr.sh). Mac clippy's 6 cocoa deprecation warnings are vendor/: not ours.
- Scripts /root/skasm-scratch/bin: tal.sh (scene + ps-ui sketch ui), tinf.sh (sketch + scene + ps-ui filter), tds.sh
  (assembly-ui filter + clippy), tve.sh, tasmui.sh, tdoc.sh, uipr.sh, used.txt, cmp.py SCENARIO (newest qa replay vs
  live: dialog/focus/selection/tooltip diffs per step).

## NOW (11-28 05:55 UTC)
- LANDING (skasm, re-queued after 29a170e1's handoff rebase conflict): Q on a mixed selection all construction
  (construction_from_selection), refused dim text selected + 2 Escs leave Dimension, alignment hold at BAND_HOLD_PX 8
  (sketch_mode.rs held_snap: is_alignment(prev); live rclick-line-circle-menu: circle centre 9.4 px off the origin's level
  let go). T1s green (scene 279, ps-ui sketch::ui_tests 609, clippy).
- QUEUED 3bb2265e (skasm-main): a B-spline face's corner = its straight side's end, new Inference::VertexEnd (edge end, Z
  back into the edge; implicit.rs), "Edge of", Z +z at (40,30,0) as live (assembly 18 + assembly-ui 240 green). OPEN: ops
  CONNECTOR_DOC / error text don't list vertex_end (needs UPDATE_DOCS regen of AGENT_API.md).
- REPLAY running (bg, vibex8 slot, ~/tmp/skasm/uip): rclick-line-circle-menu, horizontal/vertical-key, the 19 sketch-used
  retakes (qa: verifies the used-pick fix). Then: the asm replay (13/21 before; 6 should flip with 3bb2265e).
- Offset/slot replay (05:0x): 3/8. offset-open-chain: live's 2nd click (10,-4), 8 px off the line, does nothing; ours hits the
  distance label (box "5 mm"): needs live (flip arrow?); TICKETS SKETCH-OFFSET-DISTANCE-FROM-CLICK annotated. Rest click noise.
- Batch 6: TRIM COINCIDENT short (needs live's constraint list). Parked: SKETCH-DIM-NEGATIVE-KEPT. Next: replay results,
  asm replay, HORIZONTAL-RANGE, ASM-MATE-ERROR-ROW.
- Scripts /root/skasm-scratch/bin: tal.sh (scene + ps-ui sketch ui), tve.sh (assembly + ops refs + clippy), tasmui.sh, uipr.sh.

## NOW (11-28 04:00 UTC)
- QUEUED 1249059f (skasm, 11 commits incl. batch 6 43a610f3; c6081900 FAILED 03:48 on use_on_a_shelled_boxs_rim_uses_its_
  outer_loop: batch 6 let an edge in reach beat a lit face on the Use press; now only a SketchRegion (fix 30abeafc)). Also in
  it: a circle's Offset follows the pointer (offset_follow in sketch_mode.rs; a line's keeps the preview, workflows-1122 22
  s18), Slot on a spline (shapes.rs slot_around: offset sides + caps, 1 OFFSET where live has 3: solver has none between
  splines). T1s green (sketch, scene 278, ps-ui use_/rim/offset/slot/used 27, clippy).
- QUEUED 69a56fd5 (skasm-main): an edge midpoint on a B-spline/Bezier/Extrusion face runs along that face's loop
  (align = the face; resolve_connector_aligned Face arm uses edge_orientation_in). Fits live's 3 readings (Fillet 2 edge on
  the spline face -y, top face's fillet edge +y, spline bottom +y). OPEN: the curved side's top corners (no live data).
  LANDED a9e00c4f, 572c7b23.
- Replays (both bg rb.sh runs, waiting in vibex8's slot behind bool's gate + live's exchange test, as of 03:45):
  bvo7yas7q = 6 sketch-used-* + 8 batch-6 (from skasm), b2jdtmu2r = 21 asm-spline-*/asm-mc-* (from skasm-main). Both write
  ~/tmp/skasm/uip on vibex8 (serialised by the slot; compare lines print in the task output). If gone after compaction:
  `ssh vibex8 ~/bin/slot --status`, rerun uipr.sh. NEVER call `slot --help` (it queues "--help" as a job).
- Third replay queued 04:05 (bg bokbi5vff, from skasm): sketch-rclick-line-circle-menu + 6 sketch-offset-* + sketch-slot-on-spline.
  HORIZONTAL-RANGE analysis: live's click (50,5) is 9.3 px off the horizontal through (30,0) on screen (iso, 3.26 px/mm
  along x): no snap is right; our off_line metric looks right, but ours ends at (50.43, 0): the x shift says another snap or
  path (pointer_rests wake without ctx.screen?). Read the replay's step 9-10 state first.
- Next: replay diffs; SKETCH-INFERENCE-HORIZONTAL-RANGE (above);
  OFFSET open bits (picked-curve look, open chain's Escape); batch-6 P3s; ASM-MATE-ERROR-ROW (P3).
- rb.sh syncs each worktree to ~/agents/<worktree>/src and cds there: scripts carry no cd. Crate T1s via rb.sh without
  ~/bin/slot; slot only for replays/suites. Scripts: /root/skasm-scratch/bin (tasm, tso, tuse, uipr, tb6).

## Moved 11-30 19:3x (11-29 state)
- 11-29 17:5x QUEUED cb8ef5b6 (land14, ~/tmp/skasm/land14.log; one commit rebased onto main: the 5 older branch commits were already on main): batch 22 Use fixes + mated-frame default turn + spline-end test (expects X (-1,-1), our frame was right). Mac: asm 183/0, ps-ui 582/0, ops 526/0, scene ok. The 62 used22 take files moved to /root/skasm-scratch/used22-takes/ (list.txt; put back when 147a6fd4 is on main).
- land15 (after land14): line-from-used-end: a line drawn from a used curve's end shares its point; ui_script counts that shared point as live's COINCIDENT (T1 a_line_from_a_used_end_along_a_model_edge_ends_on_it; the edge end's link was always there). Mac tb70: ps-ui 583/0, clippy clean. Next: replay batch 22 again once 147a6fd4 is on main (put the 62 takes back), then "A constraint has missing references." (delete-failed + unsuppress).
- land16: used22-delete-failed: a used curve deleted while its model geometry is missing is kept in SketchData.dropped_refs (ops sketch_use::delete_selection, app + op); regen then says "A constraint has missing references." once nothing is missing (T1 a_used_line_deleted_while_failed_leaves_the_sketch_in_error). Open: live's ✓ kept the errored sketch open in delete-failed/hover-failed but closed it in box-failed/break-open (recorder? check on replay).
- 23:07 UTC. P0 hand drill (lead): my 69a56fd591 resolve fallback fixed (5a905f5e14) but NOT the cause: hand drill 42/67 with or without 69a5 (vibex9 A/B, identical lists). 67->47 = qa's bisect (before 70464cfa7c; bool/core); Balls 1-6 fail on the Gearbox Housing end's CENTER edge (studio e0abe1). 47->42 = studio 7ed710: Chamfer 1 now builds, Sweep 2 (thread along Helix 1, REMOVE) + Extrude 8/9/10 'do not intersect' -> Cylindrical 6/15/26/27, Planar 10 lose their instance. Suspects core 6b61012db4/ccbc496800, bool f9ce46d105. Reported to lead for routing. Script: skasm-scratch/bin/hdrill9.sh (vibex9, rb.sh direct; NOSHAPE_PARITY_TRACE=1 for traces).
- QUEUED 8e83d0ef 02:0x 11-30 (land20 = land19 3dfa6351, failed 01:24 on ops coverage "Edit text" unlisted, fixed forward + hist25/text23 fixes below). Mac OFF until 2026-11-30 10:00 UTC (user): NOSHAPE_RB_HOST=vibex9 on every rb.sh.
- 00:3x 11-30 hist25 rerun (vibex8, ~/tmp/skasm/uip-hist25 there; ours' copies /root/skasm-scratch/h25o): 8/20, 377/536. Fixed: f357e50bed remembered 4 mm fillet seed (dlg-undo-pick, rb-dialog-open match); 45aa5e5cb4 chain joint near a held line stays Vertical (chain-in-sketch; T1 a_chain_square_to_its_level_segment_is_vertical); cef7a423f4 editing logic without isCreating not run on edits (branch-undo-per-workspace s6 New->Add; model/custom/psui/ops e2e green). Live artefacts (routed to live by the lead 00:4x): 5 takes Fillet error = live starts' qContainsPoint edge query (K.qs) breaks when Depth changes; 8 live takes start with 'Where used' open; ver-restore-undo-redo s7 live's reload flash; ver-panel-timing account user/time. Open: branch-edit-merge s41 (ours keeps the merge notice when Extrude 1 opens, Cancel click doesn't close it), ver-history-entries s3 (drag lands 12.06 vs live 11.78).
- 01:2x text23 part 1 rerun (vibex9): 11/19, 625/675. Fixed c8878a760b (a text's menu as live + one selected entity: edit-cancel/later/rclick s22, delete s22) and 20e3ad48be (model pick + construction corner shows Dimension: dim-corner s26); scene + psui sketch green. Open: box-select s22 (window: live 2 entities, ours 1), char-limit s19, empty s19 (SKETCH-TEXT-EMPTY-OK-FOCUS). LAND20 = all of the above, queued after land19 (3dfa6351, CHECKING since 00:10) lands. RUNNING: text23 part 2 (vibex8, uip-text23p2), asm26 part 1 (vibex9, uip-asm26p1; part 2 list /root/skasm-scratch/asm26-p2.txt).
- 01:3x text23 part 2 rerun (vibex8, uip-text23p2; copies /root/skasm-scratch/t23p2): 12/19, 687/750 (ran before the one-entity selection fix). Fixed 159c84abad (selected text: no Construction; a font without italic drops it), 6e0a812aa5 (selected text: Area of its letters). Ticketed WRAP-SURFACE-PER-PIECE (core), SKETCH-TEXT-FEATURE-REGION-KINDS. engrave-wrong-way s44: live retakes it (lead 01:4x; feat19 says ✓ commits), ours kept. Open: drag message (needs a capture: shown at drag start, gone 700 ms later), hover inside letter, window box, char-limit, empty.
- 02:1x: ae0ef4f94c (after land20) hover inside a letter lights the text's strokes (T1 in a_text_right_clicked). Running: t23x replay on vibex8 (box-select, hover-select, font-orbitron; log /root/tmp/skasm/t23x.log, outputs ~/tmp/skasm/uip-t23x). SKETCH-TEXT-WINDOW-BOX: live's window box selects the 2 vertical box lines (32.475 mm apart), ours 1: check ours' box width in t23x (guess: wider, right line outside the window); live keeps the selection through Escape and the crossing box adds the 2 horizontals (4).
- THEN: asm26 p1 (vibex9 slot, ~/tmp/skasm/asm26p1.log) then p2 (asm26-p2.txt); rerun text23 both parts after land20; batch 28 sketch rows when on main; used22 retakes (d892253a).
  (1) ASM-INSERT-TWO-CLICKS: assembly_ui_state.rs lists Insert's copy from the row click and reports an instance on the pointer at identity (live s2-s3); "empty" box filter; test a_copy_of_an_inserted_part_is_listed_from_its_rows_click (tb76 failed on the old stored-offset version; fixed).
  (2) SKETCH-EQUAL-TO-USED (qa row): scene place_second_line: a pinned (used/Fix) second line makes Equal grow the first from its start; T1 equal_with_a_used_line_second_changes_the_own_line.
  (3) used22-break-open s66: psui mod.rs suppressed-row menu with a sketch entity selected adds Zoom to selection, Clear selection, Edit sketch appearance…; list_feel row "menu / a suppressed row with a sketch entity selected".
  (5) asm-insert-place-twice s8: close_insert ✓ deselects the session's inserted instances (test assert). uip76: config-large match; spline-part drop anchor filed ASM-INSERT-DROP-ANCHOR-SPLINE-PART.
  (4) used22-use-face-side s9: USE_FACE_PARTLY moved to scene (ops re-exports); set_tool keeps it (T1 uses_partial_face_notice_outlives_the_tool).
  TICKETS: filed MEASURE-FAILED-USED-LINES (box-failed s54 readout) and UIP-SKETCH-CLICK-PHASE (harness: live canvas 1292 px vs ours 1673).
- BATCH 22 replay DONE (my branch, /root/skasm-scratch/uip22/): part 1 10/16, part 2 9/15 (old binary). Open after (1)-(4): click phase (break-*, delete-failed, hover-failed, upstream-depth, use-sketch-curve r 6.044 vs 5.8663 = 1 px), upstream-follow(-probe) = live recorder keeps pre-edit used points (take's about), box-failed measure.
- qa's 8 rows (TICKETS "qa 11-29 19:4x", green 295071c38 lacks my queued land14-16): USE-OTHER-SKETCH-REGION, CONSTRUCTION-TOOL-STATE, USED-FAILED-IS-ERROR, USE-SAME-EDGE-TWICE, LINE-FROM-USED-END match in my replay; EQUAL-TO-USED (2), USE-SIDE-FACE (4); CIRCLE-RADIUS-FROM-CLICKS + qa's UIP-USED22-RECTANGLE-MODE are the click phase (ours IS centre-point). Mark them at land17 after rebase.
- NEXT: batch 23 (text23-*, 3f59476a32 on main) replay; batch 25 hist25-* queued 48a3e371.
- ASM-FASTENED-EDGE-ORIENTATION: rep73 spline-edge Fastened/Slider, flip-on-spline-face, revolute-pin-to-spline-face MATCH; open: fillet-edge (52,15,18) picked as an edge: ours runs +y (edge pick = Midpoint with align None, eval.rs ~2250), live −y (= the spline face's loop, as a face pick's align rule eval.rs ~1935); fillet arc (2,0.536,20) Revolute: x live (.7071,.7071,0), ours (0,0,1). Waiting on live REQUESTS edge-pick-connectors-1129 (18:15) before changing the edge-pick rule.
- Waiting on live too: mated-frame-tie-1129 (take (g) all-four tie), chamfer-dir-fillet-mc-1129, circle-rim-retake-1129, REVOLVE-CONTAINED-ADD-NOTE (b).
- land14/15/16 QUEUED (59fb2a6f carries all three); not on main at 18:00.
- mated-frame (g) (all four turns tie on y1.y2'): no two-level axis-dot rule fits the 10 takes (/root/skasm-scratch/tiesearch.py); displacement equal for all turns. Asked live: REQUESTS mated-frame-tie-1129 (17:37). Wait for it.
- 11-29 17:00 IN FLIGHT (uncommitted, land14 after tb66): tb63's items + spline-end test now expects X (-1,-1) (the test spline arrives steeper than its end tangent, bends toward (1,1); our frame was right). Batch 22 rows: Use on a sketch region uses its bounding curves (e2e in sketch_use_intersection...); Use on the sketch's own used line uses its model edge again (used_source; was a self-reference -> "Some external references are missing"); used ends join in a COINCIDENT per model vertex (sketch_use join_used_ends, 3D), ui_script PROJECTED = used ends - their coincidents (use-twice, use-face-side, maker); Construction button counts used curves (construction_shown). Mac tb64/tb65: ps-ui 582/0, ops 526/0, scene ok, clippy clean. Left: line-from-used-end (our line end on the model edge gets no COINCIDENT; needs a T1), 0.1778 = replay click precision (not a product diff), use-sketch-curve radius = same, upstream-follow* = recorder stale points (shots). Then replay batch 22 again.
- 11-30 land28 QUEUED 329a7181 (carries land27 0cc9cd32; reported): solver far_ends_kept (sk28 trim-click-drag-undo s30).
- 11-30 batch 31 (sk31-*, live queued d1ba6eff, not on main yet: replay sk31 on vibex9 once it is). live's winners:
  python3 skasm-scratch/bin/infs.py <take> (liveRead getInference). land26 QUEUED: ui_script 3-move approach (sk28 p2
  425/471). land27: scene infer() crossings: an acquired point's alignment x a curve / alignment beats a Midpoint or
  Quadrant (not an end or centre), takes priority 1 (else a held OnCurve/Tangent won it back via held_snap), and a
  tangent line's touching point on its own circle sorts after other crossings; T1s sketch_mode tests sk31_* (6, all
  pass; scene lib 307 + all 10, ps-ui lib 600 green). Not matched: live's crossing at 8.6 px off the vertical (ours 7.5).
- 11-30 sk28 (lead: carry on, T1 each, small lands; batch 31 sketch feel on a busy face is mine next).
  QUEUED (carried in one chain, logs ~/tmp/skasm/land22-24.log): 2e27f189 part 1 fixes (dim box margin, chamfer box
  Escape, line-circle pick clear, chamfer sharp point, chamfer leg edit, pattern centre held); 3e55a282 a drag from a
  corner on the Origin box-selects + a box never picks the Origin (offset-loop-drag s32, offset-loop-typed s38) + a plain
  drag short of its pointer settles from the start by least change (split-point-drag s22, sketch drag_hold.rs
  settle_short_drag); 07bb994a Transform arrow box opens while held, stays after Enter (transform-shaft-drag s16,
  transform-dimensioned s24/s30; psui show_xf_value).
  sk28 part 2 replay (vibex9, 4/13, 396/471; ours' states in /root/skasm-scratch/sk28p2/, compare: bin/cmp.py take a b keys).
  OPEN part 2: offset-circle-typed-drag s16 (live Enter after hover off the rim = default 5 mm, ours follows the pointer;
  asked live: REQUESTS 'skasm 11-30 03:59 offset-circle-hover-1130'); trim-drag-through-undo s23: live's recorder
  (live2-scratch/uip/run.mjs) moves 3 steps to every click, then 8 more ON the point; our ui_script took 8 on the way and
  woke the bottom line's midpoint -> ui_script now 3 (uncommitted; replay sk28p2b on vibex9 ~/tmp/skasm/sk28p2b.log, then
  part 1 again with it). trim-click-drag-undo s30 FIXED (land28: solver far_ends_kept, T1 a_trimmed_crossings_upright_*)
  (settle_short_drag may cover it). offset-box-ui s25: live's Tab from focus none focused a button, Enter then committed
  AND opened an empty Measure panel: asked live REQUESTS 'skasm 11-30 04:29 offset-tab-focus-1130'. Replay sk28 part 1
  again after the lands
  (crossing-lines s20 didn't reproduce in a UI test).
- t23x: font-orbitron match; box-select s22 sel live 2/ours 1; hover-select s24 measure readout 46.43 vs 232.695: open.

## Moved 2026-12-01 00:5x (11-30 state: land30-33 blocks, sk38/39 replay notes, text23)
- UNCOMMITTED in worktree (git apply'd /root/skasm-scratch/sk39-wip.patch + the display-state fix below). Mac run
  task scps (log /root/tmp/skasm/scps.log, SCPSDONE; script skasm-scratch/bin/skscps.sh): scene 313/0 green, ps-ui
  lib was at 480/876, 0 failed. Then run assembly-ui --lib display_states on the Mac, commit (sk39 fixes, display state),
  touch -c, land33.
  (a) sketch_mode.rs selection_readout: an ellipse reads "Min radius" = the smaller radius (live sk38-ellipse-rim-
  dim-then-drag s29 "Min radius 7.159"); T1 in selection_readout_matches_the_live_status_line.
  (b) polygon side count: round(base + 10 (d - r) / r), a side per tenth of the 2nd click's radius (was floor per 10 px;
  fits all 10 rows of behaviours "sketch polygon side count" and sk39-polygon-* s18: 44 sides, ours had 19). Tests
  polygon_sides_typed_and_midpoint_line + polygon_side_count_follows_the_radial_distance updated, sk39 case added.
  (c) part_studio/mod.rs accept_edit: ✓ with the Transform tool on keeps no selection (live: leaving Transform always
  deselects, 12 cases: Esc, ✓, empty click; sk39-transform-free-rect s41, -dimensioned-* s71/74).
- qa uipver2-1129 (TICKETS 38ce0d42d9): ASM-DISPLAY-STATE-CREATE REOPENED (s5 focus stayed on the name field): Enter did
  let go (T1), but ui_state reported ds_name as focus whenever the panel was open. UNCOMMITTED fix: ui.ds_name_let_go
  (set by Enter's save, cleared by toggle_display_states and a press on the box), ui_state filters on it; T1
  display_states_enter_saves_the_typed_name now checks state focus. Run: assembly-ui --lib display_states (Mac).
  ASM-DRAG-REVOLUTE-ANGLE NOT FIXED (s1 0.915 vs live 0.774): live rev-drag-1127 (REQUESTS ~7090, 14 usable takes;
  fits in /root/skasm-scratch/revfit.py, revfit2.py, run with python3 -I): the general linear plane-hit model (any 2x2 map
  screen -> plane, angle about the axis) is best at 1.59 deg rms with a pattern (small drags under, r150 over: live
  saturates sooner); nearest point on the projected circle 3.6 deg rms. Neither is live's rule; next: perspective
  (take files' camera) or ask live for the press point's 3-D position and the axis. SKT-INFER-STORED PARTLY (conic
  matches; the other takes not rerun: wait for qa). ASM-PART-STUDIO-IN-CONTEXT-ORIGIN VERIFIED.
- Replays (vibex9 uipr2.sh; ours copied to /root/tmp/skasm/b38o, ob39; skasm-scratch/bin/lvo.py NAME STEP keys [ourdir]):
  sk38 2/13 (602/746) before the fixes; sk39 1/14 (629/789). Open:
  PATTERN EDIT LATER (sk38 linear/circular-count-edit-later, linear-spacing-edit-later s43): live keeps a finished
  pattern editable: reopening the sketch shows its count/spacing labels, double-click opens an inline input ("3" / "25 mm"
  all selected), Enter re-counts. Ours keeps only PatternLink constraints: needs a persistent pattern record (count,
  spacing) in SketchData. Same design change as separate pattern seeds (*-count-typed s29: live clears the selection
  on the label double-click). Not started.
  sk39-transform-dimensioned-rect s71: a Transform drag on a fixed rect moves nothing; live undo stays false, ours true.
  Not the click path (apply_pattern clears the selection; ours kept 4) nor the handle release: write a scene test.
  sk39-paste-dimensioned-line / paste-then-edit-original s51: live pastes the dimension too (dimensions[1] "30 mm").
  sk39-paste-free-rect s34: live measure readout "Length 100.233" (perimeter?) ours none.
  sk39-spline-* s33/s58: derivatives 45.5205 vs 45.5173 (0.007%): fit-spline end tangents, not looked at.
- 03:5x P0 asm-robotic-arm DONE (reported to lead): main is 37/37 mates, 31/31, 18/18 (vibex8 debug parity_assemblies,
  script /root/skasm-scratch/bin/armab.sh). Also 37/37 with cda's frames reverted and with 39c252f30c reverted: already
  fixed on main, most likely by 4275832e30 (edge X away from centre replaced cda's binormal). No fix needed; qa reruns.
- 03:0x QUEUED c72dc516 (land21): land20 8e83d0ef failed 02:34 on a rebase conflict with psui's 5bfcdd19; rebased on
  origin/queue/psui-5bfcdd19 (psui's 7 commits under mine), conflict in assembly_ui_state.rs merged (psui's drawn/
  restTransform + my on_pointer identity). Includes 90198048f0 text char-limit caret + empty ✓ unfocuses (text23 s19 both).
  Dropped my mate-preview commit (psui's d25b5374 does it). engrave-wrong-way: rescore after live's f1cd3fd9 lands.
- 11-30 17:41 QUEUED 10900234 (land30, 29 commits: re-land onto psui's chain, rebased --onto main from 6d0c48809b;
  includes mirror-drag first-pass fix, split-rect follow_one_axis, used-edge toolbar, live-fuzz 1e-12, used-edge 3-D
  readout). Mac pre-land: sketch green, scene 313/0, ps-ui 613/0. Lead told. If it FAILS: fix forward, land.sh again.
- 11-30 18:41 COMMITTED (e8ccc04aaa), not landed (on top of 10900234): sk38 fixes (a) sketch readout Angle of two lines = from
  where they meet toward each middle (sketch_mode.rs selection_readout; live sk38-angle-on-horizontal s32 126.807,
  T1 in selection_readout_matches_the_live_status_line); (b) solver.rs scale_for_edit: an Angle whose first line is
  free but for the corner turns that line exactly about the corner, length kept (free_angle_corner /
  turn_free_angle_line; live sk38-angle-free-lines s37; T1 onshape_ux an_angle_between_free_lines_turns_the_first_line).
  Mac: sketch 47+205/0, ps-ui 613/0, scene 313/0 (last readout-assert tweak: rerun scene lib, sksc.sh, then land).
- sk38/sk39 replay (vibex9, ~/tmp/skasm/uip-b38 then uip-b39; logs /root/tmp/skasm/b38.log, b39.log; ours copied
  to /root/tmp/skasm/ob38; LD=tests/ui-parity/live OD=/root/tmp/skasm/ob38 sd.py). First 5 of 13 sk38: angle-free-lines
  s38 + angle-on-horizontal/lengths-defined readout: fixed above (rerun). circular-count-typed s29: live CLEARS the
  selection when the count label is dblclicked (ours keeps the seed): our pattern tool takes seeds from ed.selection
  (apply_pattern) -> needs separate pattern seeds: design change, open. circular-count-edit-later s43: focus live
  "other" / ours "none": not looked at. Rest of b38 + b39: read the logs when done.
- 11-30 09:2x COMMITTED, not queued (go with the re-land above; all T1s green on vibex8: ps-ui 602/0, scene 311/0,
  sketch 47+200/0):
  5b76cdf983 sk31: run.py skips live steps with no "state"; a press-drag line's release snaps onto model edges (ps-ui
  link_external_snaps, editor press_released_at/release_inferred); a point dropped OnCurve goes onto the curve, the curve
  stays. sk31 was 5/9 before these. OPEN busy-drag-dim-onedge s73: asked live REQUESTS 'dim-onedge-drop-1130'.
  99278f8cc5 batch 34: first dimension scales about one Fixed point; a circle's rim counts in the box; a first distance
  origin->line scales about the origin across the line, the box middle along it.
  aadb6337aa batch 35: Equal changes the BIGGER of two lines/circles in either pick order (live data; the heads-up said
  "smaller"), a level line's own Horizontal no longer blocks it.
  59cada3689 batch 35: a bare line's end Coincident with a free line's end, or Midpoint of a line, carries the whole line.
  8e4c3471fe batch 35: a drag holds arcs' free ends (Sketch::drag_weights still), so a tangent arc's centre/radius give.
  Probed and already as live: Horizontal (about the middle), Tangent line-circle (circle along the normal, both orders),
  point Coincident onto a level line (the line comes up), tangent-arc end/arc drags, over-define message.
- 11-30 11:5x COMMITTED (go with the re-land; T1s green: scene 312, ps-ui 601 + text 21 on vibex8):
  e1f5cf4468 Edit text shows the Text tool active (scene shown_tool; ui_script uses it).
  dff1356826 text23: letter drags hold still with "Drag sketch text by its text box." (flash 3 s; live gone by 4.6 s)
  and move on release; Area readout = letter regions only (text_letter_glyph); a lone box corner reads as a Point;
  OK on an empty text: no "Enter text" message.
- text23 replay (part 1 t23a -> /root/tmp/skasm/t23ao, part 2 t23b -> t23bout) 27/38 matched before these fixes.
  STILL OPEN: box-select s22 (window box: live 2 entities JIJ/JIN, a crossing box over the middle adds JIB/JIF; ours
  1; what are live's 2? needs a live capture); off-face s27 (whole-text Extrude: live 8 SKETCH_ENTITY + 1 FACE region,
  ours 9 letter regions); pin-use-face s10 (Use on a cylinder face from Front: live 2 SILHOUETTED lines x=+-5, ours 6
  PROJECTED: silhouette Use is missing); dim-corner s26 (origin click picks a block EDGE in live, ours the VERTEX).
- RE-LAND: psui re-queued as 07148c87 (40d9e368 will never land). Watch task bmi7cdp5i waits for main to show
  "psui: handoff: batch 29 diffs fixed"; then rebase + land as in the recipe above (all queued commits + the batch
  36/37 commit below).
## Moved from the handoff 2026-12-01 05:00 UTC (state up to 12-01 02:40)
- 12-01 02:40 (previous): QUEUED land37 dbadf4dc (carries land35/36; reported to the lead) with: 06cb5175b8 a label keeps its
  double-click over geometry >= 4 px off (GEOMETRY_OVER_LABEL_PX; T1 a_line_6px_off_under_a_dimension_label...);
  f8d59d6c8c polygons are circular patterns (SketchPattern.polygon, record_polygon, set_polygon_count,
  Sketch::regular_polygon_seed + polygon_sides; label 36 px out; ops sketch_circular_pattern {pattern, count}; T1s
  scene a_polygons_count_label..., ps-ui a_finished_polygons_count_label..., e2e sketch_polygon_count_retyped; ours
  x 28.71 vs live 28.84, live's solver nudge). Transform s71: already fixed (apply_pattern's identity check), the old
  replay predates it. paste-then-edit s71 is not undo: live moves the START on 30->40, ours the end; one sample,
  REQUESTS line-length-edit-end-1201. Replays r38 (vibex9, ~/tmp/skasm/uip-r38.log) and r39 (vibex8) queued on
  06cb5175 (no polygon; full T1s green: sketch 47+208, scene 315+10, clippy clean). Next: when r38/r39 finish
  (grep '^[a-z].*: |^score' in their logs) fix their diffs; rerun the 4 sk39-polygon takes on the polygon build; read
  live's line-length-edit-end-1201 / ellipse-held-rim-drag-1201 answers. Handoff lands alone once land35 is on main.
- 12-01 02:11 NEXT (lead order, in this order): (1) the angle label double-click (sk38-angle-on-horizontal s52,
  angle-lengths-defined s76: live opens the '120 deg' box at (31,5); ours: nothing selected, no box). (2)
  sk39-paste-then-edit-original s71 and sk39-transform-dimensioned-rect s71: live has nothing to undo there (undo
  false). (3) P2, bigger: a finished polygon's count label retyped on a double-click (sk39-polygon-count-* s32, live
  (40.3,15) opens '44'; ours: polygons aren't patterns). (4) Rerun the 27 sk38/39 takes with today's fixes
  (uipr2.sh via rb.sh, vibex8 or vibex9 slot). Handoff edits: only here (skasm-handoff), landed alone after land35.
- 12-01 02:06 RESUME HERE: QUEUED land35 6e2d98c7 (51 commits) and land36 55a0d6d6 (+c2fe22d610, 931bfa1006):
  c2fe22d610 slot centre-line end drag from the drag's start (Sketch::drag_implied: the implied-relations trial in
  1/64-size steps; T1 onshape_ux a_slot_follows... now solves from origin) + held-major ellipse rim drag translates
  (T1 constraints_more a_dimensioned_ellipse_rim_drag_moves_it_through_the_pointer; live minor rule unknown: REQUESTS
  ellipse-held-rim-drag-1201); 931bfa1006 no 'related' sketch row while a pattern box is open, the spacing box's
  autofill list (SketchUi.count_completion, pattern_box(); T1 in a_finished_patterns_count_label...; ps-ui pattern 4/0,
  sketch 208+47, scene 314). When land35 lands: commit + land this handoff alone from this worktree. Replays: b3839b 9/27 (old build), open10 3/10 (before c2fe). Open: angle label
  dblclick at (31,5) opens no box (sk38-angle-on-horizontal s52, angle-lengths-defined s76; our label is stored at
  the click, selection stays 0: find what the dblclick hits); finished polygon count label retype (sk39-polygon-count-*
  s32: live dblclick (40.3,15) opens '44'; our polygons aren't patterns); sk39-paste-then-edit-original s71 x -4.76 vs
  5.24; sk39-transform-dimensioned-rect s71 undo false vs true; spline derivatives 0.007%.
- 12-01 00:50 (read first). QUEUED land33 03946ed3 (sk39 sketch fixes + display-state focus; in the batch with live
  and psui) and land34 b0d94b49 (44 commits: land33 + 145a60c608 identity Transform applies nothing, 1182715425
  pasted dimension keeps its expression, c24fbd2b0a pasted selection reads its total Length, + the dimension/polygon
  commit: a picked curve is unpicked only while picks < 2 (sk38-angle-on-horizontal s34); Inscribed polygon rim
  Horizontal/Vertical with its centre (sk39-polygon-* s18); a drag release adds no Level constraint between points
  already tied level/plumb by Coincident/H/V constraints (level_tied, sketch_mode.rs)). Mac: scene 314/0, ps-ui
  polygon+dimension ok, ps-ui "sketch" 689/0 before my 50-min timeout (GPU hover_matrix slow, not failing).
- COMMITTED, NOT QUEUED: e930800f14 lead P2 (12-01): Move to new subassembly is one undo step (store
  NOT_UNDOABLE_PURGING now only Dissolve subassembly; ops session keep_tab_bar(revive) lets a redo bring back the tab
  its edit made; e2e assembly_instance_menu undoes (instances 3, tab gone, can_undo) and redoes). Mac: ops session
  10/0, undo 3/0, e2e::assembly 17/0, tab 32/0. Replay asm43-sub-move queued on vibex9 (~/tmp/skasm/uip-asm43
  there, log /root/tmp/skasm/uip-asm43.log); then land35.
- COMMITTED, NOT QUEUED (12-01 00:5x, after the replays were synced): ff149871bd finished pattern labels (no tool on:
  SketchEditor::finished_pattern_labels; dblclick opens the box (ui.finished_edit), Enter -> edit_finished_pattern:
  re-patterns, Select tool, nothing selected; T1 a_finished_patterns_count_label_retypes_its_count), cba7d30da2 no
  selection reads while a pattern box is open (pattern_box_open in ui_script; asserted in
  pattern_labels_pick_on_a_click_and_open_on_a_double_click_as_live), 0b492998f7 typed ellipse major radius scales a
  free minor (Sketch::scale_free_minor; T1 a_typed_major_radius_scales_a_free_minor). Mac: sketch 47+207, scene 314,
  ps-ui pattern 4/0. Land as land35 with e930800f14 once asm43-sub-move replays.
- Replay b3839b (all 27 sk38/sk39, the land34 tree) queued in vibex8's slot (log /root/tmp/skasm/uip-b3839b.log).
  b3839 before it: 6/27, 1268/1535. Open after it: count-edit-later x3 s43 (live dblclick on the count/spacing label
  opens an input "3"; wire it to edit_pattern), *-count-typed x3 s29 (live clears the selection on the label
  dblclick), ellipse-rim-dim-then-drag s34 minor 2.36 vs 7.16, slot-line-end-drag s48 x -21.58 vs 10.19 (recheck),
  angle-lengths-defined s58, spline derivatives 0.007% x3 (tolerance). Our sketch points sit ~0.27 mm (1 px) lower in
  y than live's: camera framing.
  Rerun: NOSHAPE_RB_HOST=vibex8 rb.sh bash -c "$(cat skasm-scratch/bin/uipr2.sh)" _ <out> <names>; compare with lvo.py
  NAME STEP keys <ourdir> (scp the out dir to /root/tmp/skasm first).
- 11-30 12:56 sk36/37 replay s3637b DONE (vibex9; ours copied to /root/tmp/skasm/o3637, live in
  /root/tmp/skasm/sk3637/live; viewer python3 /root/skasm-scratch/bin/sd.py <take> <step>): 8/25, 1525/1760.
  COMMITTED 13:03 (not landed; Mac bi9w0bors: sketch 247/0, scene 313/0, ps-ui 602/0, no own-crate warnings):
  - mod.rs DraftHistory::can(): no `|| self.dragging` (Undo on only at a held drag's release; T1 extended:
    a_held_drag_reads_the_sketch_as_pressed_until_the_release).
  - sketch_mode.rs inference: a crossing exactly on a point-like inference becomes that point; a Vertical/Horizontal
    direction along a woken midpoint's alignment becomes the alignment (sk36-trim-dimensioned-line s16: point +
    MIDPOINT + VERTICAL end-to-point). T1 a_line_drawn_through_a_passed_midpoint_aligns_with_it.
  - inference.rs InferenceContext.opened_below + SketchEditor.opened_below (set in sketch.rs where the editor is
    made, from Sketch::max_entity_id, now pub): lines from before a re-entered sketch, unwoken, give no Perpendicular
    (sk36-trim-rect-top-dims s58). T1 in square_to_a_held_line_from_near_it_is_perpendicular.
  - sketch.rs: opening a sketch drops its own SketchEntity/SketchRegion refs from self.selection (stale readout,
    sk37-construction-* s57/s71).
  - behaviors.rs related_features: a Dimension-tool pick of a used (sourced) entity doesn't light the sketch
    (sk36-use-edge-dim-line-then-resize s25).
  - tools.rs chamfer: the line runs clockwise about the corner (sk37-chamfer-defined-corner; ONE live sample);
    onshape_ux.rs chamfer_corner test's end order flipped.
  Not ours / artefacts (tell lead): split-dimensioned-line s29, construction-dimensioned-line s29 = live runner's
  1 px click offset (DECISIONS 11-26) surviving a first-dimension scale (live's y lands whole: 10.0508*40/40.2033 =
  10); run.py click_placed_points only forgives free-vs-free. offset-rect-then-width-edit s42 = live read before its
  solve returned (right one step later).
  linear-pattern-rect-then-dim s27 = mostly the 1 px offset: ours picks the top-right corner 8.26 px along the right
  edge (live's is 9.26 px; feel doc row 38: point at 8, line at 9), so "Min dist" vs live's "Perp lines angle". Rule
  gap, one sample: eval.rs pick_impl takes any point within 10 px over a line 0.5 px off; live keeps the line at 9.26.
- 11-30 14:04 s3637c (17 differing takes, vibex9, ours in /root/tmp/skasm/o3637c; OD=o3637c sd.py): 9/17 match.
  Left: split/trim/construction s29/s36 = 1 px offset; offset-rect s42 = live's early read; linear-pattern s27 (above);
  split-rect-bottom-then-drag s79 and use-edge-dim-line-then-resize s25: fixed (below).
  14:43 COMMITTED (one commit on top of 87dfd4a44e, replaces WIP 88bd0f900c): (1) mirror drag: System::build drops
  each duplicate SymMid/SymPerp row (neighbouring mirrored lines share an end; all-or-nothing per constraint left
  duplicates, rank-deficient, the dragged point pulled back); drag_levels: far point not a mirror copy, axis held.
  (2) split-rect s79: a held solve that converges short of a single point's pointer (it set the point ON the
  target, then pulled it back along rotated parallels: x 12.5) now takes follow_one_axis (from start, x or y only)
  when that lands nearer the pointer. (3) used-edge s24: construction_shown counts a tool-picked model edge
  (construction + reference_only) as solid. T1s: tools.rs a_mirrored_rectangles..., a_split_rectangle...,
  sketch_mode a_picked_circle_centre_shows_construction. Mac: sketch all green, scene 313/0, ps-ui lib 602/0.
  Replay s3637d (vibex9) queued: first try had '~' quoted (must be /home/ngyekta/tmp/skasm/sk3637): rerun.
  The psui watch (sha) expired at 16:28: re-arm on the SUBJECT (above), one until-loop, 300 s.
  Sketch T2s on the Mac: write_batch failed on macOS libm last digits: COMMITTED fix (same_within, 1e-12; lead
  16:5x: land with the stack), passes on the Mac, clippy clean. ops sketch tests 60/0 (Mac).
  16:4x replay s3637e (vibex9, 17 takes): 11/17, mirror-rect + split-rect now MATCH. Left: offset-rect s42 (live's
  early read), split/trim/construction s29/s36 (1 px), linear-pattern s27 (pick gap), and use-edge-dim-line-then-
  resize now at s26 (was s25): measure readout live "18.117" / ours "15.107": FIXED 17:3x (sketch.rs mixed_key: a model
  edge/vertex a tool took in measures as the 3-D model entity; T1 a_model_edge_taken_into_a_sketch_measures_as_itself).
  Open: trim-dimensioned-line s53
  after Trim live has 2 points + 2 COINCIDENT (ours 1 COINCIDENT): re-check after the midpoint fix; replay s3637 again
  after commit.
- NEXT (live 14:5x): batch 38 on main (31abcf439e + 5e37bbf156: 13 sk38-* takes, pattern counts/spacing on labels, ellipses,
  slots, angular dims) and batch 39 on main (555affc356: sk39-* polygon counts, splines, Transform, paste): replay both after
  the re-land, main's takes. asm40-*/41/42 are assembly (not mine).
- NEXT: replay batches 33-35 (33 now on main 781893ec90; 34-36 queued as cfff62aa: once on main use main's takes,
  else ~/tmp/skasm/sk3435 on vibex9 with starts.json: uipr2.sh <name> --scenarios /home/ngyekta/tmp/skasm/sk3435 <takes>;
  lists /root/tmp/skasm/sk3435.list (29), b33.list (15)), then hist25-*.
- NEXT live batch 36 (docs/parity/sketch-tools-live-1130.json): Trim/Split delete the dimension on the cut entity, keep
  the others; a trimmed circle's diameter stays on the arc; Split pieces stay in line when dragged; Offset/Mirror copies
  follow edits and drags; used edges follow a base resize; Extend's click only selects.
- NEXT live batch 37 (docs/parity/sketch-fillet-pattern-live-1130.json): Fillet trims both edges, adds RADIUS + 2
  TANGENT, dimensions on the filleted edges become DISTANCE; Chamfer keeps the corner as 2 construction lines; q keeps
  dimensions and positions; patterns follow seed edits; with the diameter the only dimension, a diameter edit scales the
  centres too.
- NEXT batch 33 (docs/parity/sketch-solid-live-1130.json, efbaa269da): a preselected sketch takes all 3 regions of
  overlapping circles but only the outer frame of nested rectangles; check first-dimension scaling there too.
- 11-29 15:56 IN FLIGHT (uncommitted; land14 after tb63): (1) used22-break-suppress: ui_script reports a red-drawn Warning row as "error" (live's ns-list-item-error), T1 a_sketch_whose_used_edge_is_suppressed_reads_as_an_error_row (vibex9 pass; ps-ui lib 580/0 Mac). (2) live mated-frame-turn-1129 part 2: ops::assembly::default_reorient/turn_for_axes (max y1·y2 turned, ties PLUS_X; 9/10 takes, (g) open) used by the mate op and the UI dialog (set_reorient); unit test default_turn_brings_the_y_axes_together_as_live. (3) implicit.rs edge_x: land12's at_end plane-normal exception reverted (live conn x (.64,.768,0); +z was the turned matedCS), test a_bent_spline_end_connector_takes_x_away_from_its_bend. (4) TICKETS: ERR-SM-BEND-WORDS P2 parked (lead 15:1x). tb63 = clippy + ops lib/all + assembly + asm-ui on vibex9 (~/tmp/skasm/tb63.log). used22-* files are written UNCOMMITTED into tests/ui-parity from 147a6fd44c: rm them (exact names, git status) before land.sh if 147a6fd4 is still not on main.
- 16:1x tb63 (vibex9): clippy clean, ops lib 8/0 (turn test passes), ops all 526/0, asm-ui lib 256/0; assembly lib 182/1: a_bent_spline_end_connector_takes_x_away_from_its_bend FAILS: my expected (.6402,.7682,0) is live's imported spline's, not the test spline's (end derivative (-0.03,0.03) -> tangent (-.707,.707)): expect x in-plane, ⊥ the end tangent, away from the bend (~(.707,.707,0)); rerun that test alone with full output first. Also NEW uncommitted: accept_edit keeps the sketch's selected entities selected after ✓ (Reference::SketchEntity; live used22-box-window/-crossing/-held/-failed, break-open, hover-select-held all first differ there), T1 selected_sketch_entities_stay_selected_after_closing_the_sketch (not yet run). Next run on the Mac (cargo clean -p noshape-kernel first): assembly lib + ps-ui lib (skip hover_matrix) + clippy ps-ui/assembly; then commit + land14.
- batch 22 replay (vibex8, ~/tmp/skasm/uip22.log): 9/31, 902/1090. To fix, T1 each: box select of used lines selects nothing (box-*, hover-select-held, break-open: live 2/4/1); used rect step 33 points[0][0] live 0 / ours 0.1778 (6 takes: break-*, delete-failed, hover-failed, upstream-depth; the boss rectangle is centre-point in live's account (10,10)-(20,20) = 20x20 from 0,0: check our setup first); .sketch.tool "Construction" after q (3 takes; maybe recorder); line-from-used-end constraint[1] COINCIDENT vs PROJECTED; use-face-side constraint order; use-region message "That geometry can't be used in this sketch" (live none); use-sketch-curve radius 5.8663 vs 6.044; use-twice titleState error (live ok); equal-to-used / upstream-follow = stale recorder points (compare shots).
- 11-29 15:0x IN FLIGHT (uncommitted until tb59/tb60 pass): (1) lead decision: run.py same_spline_curve, offset splines compared
  as curves both ways (SPLINE_CURVE_TOL_MM 0.06 = live slot-on-spline's measured 0.053 + margin); ours exports a 1 um `curve`
  per spline (ui_script.rs sketch_geometry; T1 the_parity_state_lists_sketch_geometry; test_compare.py). (2) batch 22:
  Use on a face square to the sketch leaves out end-on edges + "Some of the face edges could not be used in the sketch."
  (sketch_use Model::end_on/face_edges_left_out, USE_FACE_PARTLY; UI + op tool_message; e2e sketch_use_intersection_and_model_references).
  NEXT: batch 22 replays (used22-*, once 147a6fd4 is on main; compare shots after upstream edits); open there: broken
  reference row error (ours Warning?), "A constraint has missing references.", driven LINEAR dim on a used line.
  THEN P0 ERR-SM-BEND-WORDS bend-twice (qa 15:0x: ab958b87b reverted by core ebcd90710a: rocker enclosure Bend 2 must build).
- live batch 22 (147a6fd4, used geometry, behaviours "Depth batch 22"): after an upstream edit the recorder keeps the used curves' old points while the screen follows: compare shots there, not stored points.
- 11-29 13:07: LAND11 queued cad81cb6 (~/tmp/skasm/land11.log): one squashed commit on main = land9 + land10 contents + the
  circle-rim tie (near/far judged along the first-to-second centre line, square-to-it picks: near on the first, far on the
  second; T1 tie case). land10 f82cf0a4 FAILED 12:28 on var_complete.rs vs psui's queued 9e3e1f6b30 (same typed-unit rule):
  my var_complete.rs edit dropped, psui's wins (told). Mac tb53/tb54: sketch 46+192, scene 292, ps-ui 579/0.
  Replay rver2 on vibex9 (~/tmp/skasm/rver2.log): 4 circle-circle scenarios + verify2-sk.txt (19 "to verify" sketch rows);
  then verify2-asm.txt (8 asm rows) as its own slot ticket.
- 11-29 13:18: circle-rims-normal s19 (both tops square to the centres) still differs: live's BOX reads 25.058 (near/far) but
  its stored dimension is 32.768 (far/far) before and after Enter; ours (tie rule in cad81cb6) stores 25.058. Live asked
  (REQUESTS circle-rim-tie-1129); the 1129 rule itself is from stored values (extension lines), keep it. rver2 died with
  the session; rver3 (vibex9, ~/tmp/skasm/rver3.log) = matrix-circle-circle, rims-iso + verify2-sk.
- 11-29 13:40: rver3 DONE 7/21, 303/504. [x] in TICKETS: DRAG-ARC-CENTRE-OFF-AXIS, DELETE-CORNER-KEEPS-LINES, RECT-ZERO-SIZE,
  DIM-ZERO-ACCEPTED, TANGENT-ARC-SPAN (uncommitted). Real diffs to work: sketch-slot-on-spline s12 points[1][0] live 7.0992 /
  ours -6.9821 (slot side flipped? new since the COINCIDENT fix run); sketch-chamfer-finished s14 + chamfer-too-large s12
  geometry[5] x live 25.12 / ours 30.12 (5 mm); drag16-sk-spline-end/-point s15 derivative 30.022 / ours 30.557.
  Click-landing setup diffs (not ours to fix): circle radius 9.8566 vs 10.2479 (offset-circle-inward, slot-on-circle,
  split-circle, too-large 5.055/5.347), mirror-about-point r 3.219/2.989, hover-over-a, hover-spline-states, dim-arc-angle.
  matrix-circle-circle s19 = the tie (circle-rim-tie-1129). rver4 = verify2-asm.txt RUNNING (vibex9, ~/tmp/skasm/rver4.log), score it; then lead's order:
  oldest open sketch P1/P2 rows not replay-blocked, T1 each (slot-on-spline s12 and chamfer x first).
- 11-29 14:36: rver5 0/3 21/33: slider-fixed-part-moves = quarter-turn question (REQUESTS mated-frame-turn-1129; land12 edge_x end = matedCS of the Fastened, not the connector: revisit with the answer).
- 11-29 14:31: LAND12 QUEUED 7e811454 (~/tmp/skasm/land12.log; reported to lead; on top of land11 ca5763fc, which likely FAILS in the queue on ops
  e2e::sketch_extrude_fillet_pattern_export_render: land11's first-diameter scaling; land12 fixes the test by setting the
  length before the diameter). land12 = spline end drop keeps loose derivatives (loose_fit_spline_ends(handle)); slot caps
  clockwise; edge_x: an edge END takes the plane normal (ASM-FASTEN-SPLINE-FACE-ORIENTATION). Tests: Mac tb56 sketch/scene/
  assembly/ps-ui green, model 2 lofts fail on macOS only (pass on vibex9 tb57: not mine); vibex9 tb58 ops 526/0.
  rver5 (vibex8, ~/tmp/skasm/rver5.log: fastened, slider-fixed-part-moves, revolute-pin-spline-fillet) still waiting for
  the slot: score it (slider-fixed-part-moves s5 live X (.64,.768,0) vs ours +z before the fix: check). Rectangle edge order
  change REVERTED (broke lofts + ops). Waiting on live: REQUESTS chamfer-dir-fillet-mc-1129 (a) chamfer direction per
  corner, (b) fillet-face edge-midpoint connector Z; circle-rim-retake-1129; REVOLVE-CONTAINED-ADD-NOTE (b).
- rver4 (vibex8) 4/8, 68/82: slider-pin-r4-fillet, mc-on-spline-face, mc-on-spline-fillet-face, mc-spline-face-move match
  (qa verified the first two too). Open: fastened s9 (insert placement, live-varies row), drag-revolute-turns s1 (0.774 vs
  0.915, ASM-DRAG-REVOLUTE-ANGLE), revolute-pin-spline-fillet s5 (X sign, live asked (b)), slider-fixed-part-moves s5 (rerun
  with (3)).
- Tie settled by live (circle-rim-tie-1129): box = stored in all 4 cases, the half rule (pick at column + 0.5) matches ours;
  skdim18's stored 32.768 is the odd recording -> REQUESTS circle-rim-retake-1129 (re-record circle-rims-normal and
  matrix-circle-circle). No code change. REVOLVE-CONTAINED-ADD-NOTE waits on live (b).
- 11-29 10:2x: LAND9 queued (log ~/tmp/skasm/land9.log) with everything below; Mac tb47 (model text 14+6) and tb48 (scene lib 290/0,
  drag T1 fails with the fix off, sketch lib 46/0, spline 20/0) green. TICKETS: 8 stale union-merge duplicate rows dropped.
  REQUESTS 10:1x offset-pick-sel-1129 (Offset's picked curve selected? lines yes, circle no in the takes). Replay rver (vibex8,
  ~/tmp/skasm/rver.log, verify1129.txt) still queued behind bool's gate: score, mark rows 76/77/150/235/236/239/240.
- 11-29 09:56 (landed in land9; was uncommitted):
  * hover matrix complete 88/88 (doc updated): regen features/sketch.rs gives text glyphs Over when their box is over-defined;
    cells sk_text_over_defined + sk_a_dimension_on_a_face_is_gold_as_on_a_plane (dimension_line_cell shared), all green on Mac (tb46).
  * scene sketch_mode.rs tool_up: no drop constraint for a dragged point that didn't move (drag_origin taken at release);
    T1 a_point_the_drag_cant_move_takes_no_constraint_where_it_is_let_go (tb48 also checks it fails without the fix).
  * sketch solver.rs loose_spline_ends: own-point COINCIDENTs don't stop the end-derivative keep; scene T1
    a_drawn_spline_keeps_its_end_derivatives_through_an_end_drag.
  * TICKETS: 4 drag16 rows [x], arc-centre + spline rows annotated (mark [x] after land + replay).
  * Background: tb47 (Mac: model-core lib text/sketch + model text), then run tb48 (scene T1s + negative check, sketch spline, scene lib);
    rver (vibex8: /root/tmp/skasm/rver.log, verify1129.txt takes = rows 76/77/150/235/236/239/240 + circle-rims): mark rows that match.
  * drag16 sketch replay: 16/20; dimension-text fail is live's import toast (tell the lead).
- 11-29 08:46: mate-pick-1129 settled (screen moves at 2nd pick, REST at ✓; ours does both); live re-records the 7 drag16-asm takes by REST. circle-rims: facing→near, outer→far, centres→centre already ours (scene sketch_mode.rs circle_mode ~9580: decides on the 2nd pick vs the other centre). The tops picks sit exactly on the perpendicular: normal (1 px outside) → far, iso (1.4 px inside) → centre; ours → far for both. No rule from two boundary takes: REQUESTS 11-29 08:46 circle-rim-modes-1129 (angle sweep). Replay both rims takes after rsk16 finishes (still waiting on a vibex8 slot).
- 11-29 08:36: QUEUED 0823934b (batch 18 part 2). drag16-asm vs ps125: same mate types (Planar/Slider) → lead: newer 11-28 take wins, but ours stays on ps125 until live recheck (REQUESTS 11-29 08:36 mate-pick-1129). Next: skdim18-circle-rims-{normal,iso} (r4 circles at (10,10),(35,10); live: tops 32.768 far rims, facing 17.348 near, outer 32.768 far, centres 25.058). sk16 replay (bw9mghr63, rsk16.log) still waiting for a vibex8 slot. (2026-11-29 08:27 UTC): batch 18 part 2 uncommitted in the worktree; Mac suite tb45 running
- land12 (86bb2899, batch 18 part 1) QUEUED earlier; check land.sh --status once.
- UNCOMMITTED (all T1s pass on the Mac; full suite /root/skasm-scratch/bin/tb45.sh -> /root/tmp/skasm/tb45.log,
  bg task bp2n3e9ko: sketch all + lib, scene lib, app-core var_complete, ps-ui lib --skip hover_matrix). If green:
  commit + land (touch -c first). Contents:
  - Dimension text drag (skdim18-angle-text-drag-quadrant, -diameter-text-drag-around; replay already matched):
    T1 sketch_ui_tests a_dimensions_text_dragged_keeps_its_value_type_and_geometry (angle 40° behind the vertex,
    Ø16 round to the lower left: value, type, geometry same held and released; label moved).
  - Constraint vs dimension delete (delete-dimension-frees and delete-line-takes-dims already matched): T1
    delete_on_a_horizontal_glyph_removes_only_the_constraint (Show constraints on, glyph pressed with WINDOW mouse
    events: the tile's own on_mouse_down; Delete; end drags to (45,20)). The replay's take can't match: its glyph
    click is a px click after live-only Show-constraints steps (ours shows no glyph there). Runner `ours_on` would
    need a constraint_glyph target + glyph shown: not done.
  - Esc after a click away from a NEW dimension box (box stays blurred, live sketch-edit-feel-1122) ends the
    Dimension tool and the box together (skdim18-point-line-order s37): sketch.rs canvas_escape (sketch Cancel
    action + mod.rs canvas Cancel). T1 esc_after_a_click_away_from_a_new_box_ends_the_dimension_tool.
  - Unit autocomplete after a number: functions only by what follows a SHORTER unit the word starts with ("45 mm" ->
    mm, max(, min(; "3 cm"/"0.1 ft"/"0.5 rad" -> unit alone; fits all 16 live states; "1abc" now no list).
    app-core var_complete.rs + tests.
  - scale_for_edit: HorizontalDistance/VerticalDistance too; the edited dimension's own outside point gives the
    pivot along its axis, box centre across (skdim18-point-origin-previews: 9.978 -> 12 scales x1.2027). T1
    onshape_ux a_sketchs_first_horizontal_distance_to_the_origin_scales_it.
  - Drag: a point that can't reach the pointer follows it on one axis (solver.rs drag_leaving last fallback;
    skdim18-drag-defined-vs-free: rect on origin, width 30, corner -> (40,30) gives height 30). T1 onshape_ux
    a_corner_held_on_one_axis_follows_the_pointer_on_the_other. Watch the full sketch suite for drags that used to stop.
  - TICKETS: not yet edited. Mark ASM-MATE-FIRST-PICK-MOVES (row ~103) [x]: all 15 takes match (replay 07:4x).
- Replay scores (vibex8, pre-fix trees): skdim18 23/38, 1137/1233 (rdim.log). Remaining after the fixes above:
  angle takes (angle-previews, -text-drag-quadrant s16, typed-angle-rad, matrix-angle) and typed-variable-expr,
  matrix-circle-*, circle-circle-previews = click-pixel mapping: our clicks land 0.2-0.5 mm off live's (different
  per take), amplified by scaling; runner/camera question, not dimension code. dblclick-click-away fixed by land12.
  asm15: 16/23, 290/366 (rasm.log): all 15 ASM-MATE takes match; 7 drag16-asm fail at s3 (live Part 2 at -50 after
  the 2nd pick, ours 0). DECISION NEEDED (lead): drag16 reads transforms via live-only asm16.js ("occurrence
  transforms", recorder 11-28.13) = moved at the 2nd pick; the ps125 takes (recorder 11-18.1) read unmoved before ✓
  for the same steps on the same start. Ours follows ps125 (03a23b3d18 hides the preview onto a fixed instance).
  Which read is live's truth? sk16 (20 drag16-sk) replay RUNNING (bw9mghr63, /root/tmp/skasm/rsk16.log): score it,
  then mark psui's drag16 TICKETS rows [x] where they pass.
- Report to the lead after landing (<=5 lines, include the decision above).
- Later: skdim18-circle-rims-{iso,normal} (live 7aa37d32), mate items (Fillet 2 edge midpoint Z, revolute fillet-arc
  X sign, spline-face flip checkbox).
## FIRST (11-28 15:5x UTC): QUEUED 0b1191aa (land7: USE-MID + ui-parity free spline derivatives + used-line menu test fix; ps-ui lib 698/0 Mac) and 12e62dfa (land8: new Slider/Revolute preview in the state, Fastened/edit keeps MateSession.opened_at; asm-ui lib 244/0 Mac). Replay part 2 on vibex8 (~/tmp/skasm/rep2.log). Report to lead on land: also the 15 sketch-used-* now stop at step 28 (Tangent vs Horizontal hinges on the click pixel: SKETCH-CLICK-ONE-PIXEL, lead's call). Waiting on live: slider orientation (REQUESTS 13:3x), loft (15:1x).
## NOW (16:3x): land9 = sketch pattern empty click (one entity commits, 2+ keep the tool, live pattern-click-1128), clockwise tangent arc stored clockwise + exported from its start (tangent-arc-from-line-start s10), a slot's own curve clicked again commits (slot-on-spline s12). Replay part 2 (fixed comparator): 10/18, 348/623; open: used-* step 28 TANGENT vs HORIZONTAL (lead 16:4x: recorder artefact, not a product gap; live retakes the sketch-used set clicking (0,39) unambiguously; no code change), mistake-asm-spline-mate-same-part s7 tooltip (live's reads '(Hidden) Fastened Offset Simulation connection' after the error: likely its reader). Probe patch now /root/skasm-scratch/skloft2.patch (SKLOFT sections/rows/len + SKLOFT_V=p).
## LOFT (11-28 16:1x): cf-surface-pattern Loft 1: live (live/skasm/loft-1128) = ours in sections (centripetal knots), u pairing (by each profile's parameter) and natural cubic columns; ONLY the middle section's v differs: live 0.496872, ours (mean chord) 0.500333 -> 20482.36 vs evArea 20480.0518 (live.jsonl's 20480.53 is mass props). Pole-centroid spacing (SKLOFT_V=p) gives 0.496759 / 20479.985: close, not exact. A/B (bin/loftab.sh, Mac, 21 loft models, 17:4x): pole centroid REJECTED: worse on c2-hunting-knife 51->49, c2-loft-guide-curves-wave-washer 7->6, c2-loft-paths-guides 29->16, c2-surf-workshop-knifehandle 30->9 (surf-workshop-loft 11->12 only); cf-surface-pattern's first difference stays feature 36. Probe reverted (patch kept at /root/skasm-scratch/skloft2.patch). Loft v rule still open, P3: no single-rule fit found.
- 12-01 19:26 RESUME HERE (previous). land45 f4a0dc53 queued (result from the lead). Code worktree skasm commits, unlanded:
  704b2be9a9 chamfer-dir + 23900f5f04 overlap fix ("imprinted face edge keeps a piece ... a04711 Extrude 1 as live";
  regions.rs IMPRINT_PIECE_JOIN/dir_t + tests/regions.rs + ops parity.rs ellipse fit). a04711 now 7/91 (Extrude 1 9/19/10).
  - SWEEP: background rb.sh to vibex9 (s2.sh -> /root/tmp/skasm/s2.log; cargo started 19:15 after 89 min slot wait,
    host pid 3243550 = my slot wrapper). Read s2.log DIFF lines (vs vibex9 ~/parity/report.json, main 17:39). No model
    dropping -> move the offset WIP aside (git diff > /root/tmp/skasm/offset-hover.patch; git checkout the file), git fetch
    -q origin && git diff --name-only origin/main | xargs touch -c, tools/tiers/land.sh > /root/tmp/skasm/land46.log,
    then git apply the patch back. A drop -> probe that model first.
  - a04711 Extrude 4 non-manifold: HANDED TO BOOL (lead 19:1x): P3 BOOL-COAXIAL-HOLE-CUT, patch kept by bool. Done here.
  - UNCOMMITTED WIP (interaction-feel row offset-circle-hover-1130): crates/scene/src/sketch_mode.rs: hover no longer
    moves a pending circle offset (removed the offset_follow call in pointer_move; a click away still places it);
    T1 renamed a_circles_offset_goes_to_the_click_not_the_hover_a_lines_stays. Mac: scene 318 green, psui offset 3 green;
    running: clippy scene + full psui lib (mac-t23.sh -> /root/tmp/skasm/t23.log). Green -> commit "skasm: a circle's
    offset preview stays put while hovering, as live (Enter places 5 mm out)" and land after land46. OPEN: live (d)
    hover (13,0) + click there committed 5 mm (maybe the click hit the 5 mm preview ring 6 px away); ours places 3 mm.
  - Next rows: offset-tab-focus-1130, dim-onedge-drop-1130, text-box-select-1130 (captures done: REQUESTS.md ~7960-7990,
    live/skasm/<name>/index.md), macSelectionCursor-N; then re-check fillet-arc s5.
  - HOSTS: vibex8 quiet until qa reports; Mac scratch ~/noshape-host/skasm-tmp (mods/m-a04711... copied there).
- 12-01 17:48 RESUME HERE (previous). land45 QUEUED f4a0dc53 (no result yet). Code worktree skasm, on top of it:
  - COMMITTED 704b2be9a9 chamfer-dir (tools.rs chamfer from the lower-id line; shapes.rs corner_rectangle stores
    bottom, top, left, right). Not landed yet: land it with the overlap fix.
  - UNCOMMITTED a04711 overlap fix: regions.rs build_edges(own) (an imprinted face edge keeps a piece shared with a sketch
    curve) + join_short_imprint_pieces (IMPRINT_PIECE_JOIN 1 um: an imprint piece under 1 um joins its ends into one
    vertex; the face ellipse crosses L4 0.71 um from II) + Edge.dir_t (a piece carried over a dropped piece is sorted by its
    direction at the old split, else the near-tangent ellipse sorts on the wrong side of L4 -> 3 parts). Tests:
    tests/regions.rs T1s an_imprinted_face_edge_keeps_the_piece_a_sketch_curve_shares and
    an_imprinted_face_edges_piece_under_a_micron_is_a_vertex. Plus parity.rs on_fitted_ellipse(_3d) (in-context ELLIPSE fit).
    a04711: Extrude 1 MATCHES (7/91, was 1/91); next diff Extrude 4 "non-manifold body" (live OK; Part 2 4/4/0 vs 6/12/8).
    Mac t18 green: sketch 47+216, model 701; psui 877 + clippy green on the earlier variant (t15).
  - RUNNING: full parity sweep on vibex9 (/root/tmp/skasm/s2.sh -> s2.log; build s1 done) vs ~/parity/report.json there
    (main 17:39; my unlanded stack may explain some diffs). If no model drops: commit regions.rs + tests/regions.rs +
    parity.rs ("skasm: an imprinted face edge keeps a piece it shares with a sketch curve, and its sub-micron pieces are a
    vertex (a04711 Extrude 1 as live)"), git fetch + touch -c, land.sh > land46.log. A model dropping: probe it first.
  - HOSTS: vibex8 quiet until qa reports (lead 17:2x: qa P0 speed timing); runs go to vibex9. a04711 model dir rebuilt
    from asm-isaac-ball/studios/a04711* into vibex8 ~/tmp/skasm/mods/m-a04711... (features.json etc.; recipe = cp
    <eid>.json features.json + live/refs/sketches/context/mass/metadata). Mac scratch moved to ~/noshape-host/skasm-tmp;
    use /root/tmp/skasm/mac-t*.sh (paths fixed), never ~/tmp on the Mac.
  - Then: Extrude 4 non-manifold on a04711, then the queue below (mated-frame-tie/edge-pick done in land45).
- 12-01 13:36 RESUME HERE (previous). Code worktree skasm: land44 QUEUED 81a66465 (64 commits = everything since 11-30
  17:15 incl. bb72b79da0 feel + 6f3e1d8129 a04711 regions + 81a664659f P0 fix). The 12:27 land failure (ops
  parity::lives_ellipse_mirror_and_handle_constraints_translate) was my 356ff75b84: an alignment crossing a curve beat a
  Quadrant snap at the same point; fixed (crossing within 0.5 px of the mid/quadrant doesn't replace it). vibex8: ops
  parity:: 142/0, scene sketch_mode 285/0, clippy ok. Lead told.
  - cae2540435 NOT queued yet (rides the next land): ui-parity live_defects may name "steps" ranges + "keys" (run.py,
    README); circle-rims s19-25 and matrix s19-25/31-37/43-49 sketch.dimensions dropped (lead 12-01: live bug).
  - WIP uncommitted (code worktree):
    - parity.rs: on_fitted_ellipse (2D, context_face) + on_fitted_ellipse_3d (context_wire) + T1. Live's ELLIPSE points
      fit exactly (resid 1e-15; JFJ radii 4.00081/4.0 at (-0.9033,-0.9964) mm face coords). With it our Sketch 1
      regions = live's (255.168919, 31.553401, 11.592477, sliver 0.006003) but we have a 7th region 11.506955 and
      Extrude 1 still 8/16/8. Not yet run: full parity lib, so commit only after p17-style run.
    - chamfer-dir: tools.rs chamfer() recurses with (b, a, d2, d1) when b < a, line always pa->pb (from the line stored
      first; A leg on it); shapes.rs corner_rectangle stores lines bottom, top, left, right (curves list unchanged:
      bottom, right, top, left); onshape_ux T1 a_rectangles_chamfers_run_from_its_bottom_or_top_to_its_side + old test
      flipped to (8,0)->(10,3). t12 (sketch/scene/model green; psui cut off). RUNNING on vibex8 (13:58): /root/tmp/skasm/t13.sh (sketch,
      model, psui, clippy, a04711, full parity sweep vs pall-base.json) -> /root/tmp/skasm/t13.log. Rectangle id order may break tests with fixed ids.
      Mac q1 run (redundant P0 repro, /root/tmp/skasm/q1.log) may still hold a Mac slot: ignore its result.
  - a04711 FINDING (13:30): Extrude 1 picks live's 4 regions (ring 0,2,.. / sliver 0,41,.. / JHW / JHa). Subsets
    (/root/tmp/skasm/p20.sh): C 13 faces, CS 9/20/12, ACS 9, BCS 8/16/8, ABC 11/25/14, ABCS 8/16/8. Union debug
    (p21.sh, reverted): all 4 unite in 2D into L4 > A20 WHOLE > L7 > A16 (+ holes): the sliver's ellipse piece is
    dropped as shared with C and A20's pieces rejoin. Live: L4 > vertex II > ellipse 1.71 mm > JIg > arc 155.5°, i.e.
    live's ellipse passes through A20's end vertex II (where L4 meets the arc, (91.730,-58.914) mm sketch) and the
    sliver lies outside the arc there; ours passes beside it (our sliver's third side is in-context line JFN ..26).
    13:50 SOLVED: live's Sketch 1 has 7 faces too (JHO 11.507 is live's). Live's A20 and the face ellipse overlap II->JHo
    (1.71 mm) and the ELLIPSE keeps the piece (own face). WIP regions.rs build_edges(own): an imprinted face edge takes a
    duplicate piece from a sketch curve; T1 regions::an_imprinted_face_edge_keeps_the_piece_a_sketch_curve_shares.
    Expect a04711 9/19/10; check the sweep for other models moving (region keys change; find_region_in falls back).
  - LIVE a04711-extrude1-faces-1201: live 9/19/10: JIi cylinder 155.5° (65.1855) + JIe 10.2709 from the ELLIPSE,
    1.71182 mm/cap, II..JIg; split edge JIR. KIFB centre 2.517 µm from the hole centre (ours the same: arc 20 R4.003079
    centre (91.729754,-54.910962), hole (91.729754,-54.913479)).
  - LIVE chamfer-dir-fillet-mc-1129 (all 4 corners): sketch chamfer: chamferPolyline starts at the horizontal line's
    trimmed end (bottom/top) and ends at the vertical's (left/right); distanceAId on the horizontal, distanceBId on the
    vertical, both starting at the corner (LENGTH dims MINIMUM, ALIGNED); corner point visualSharp coincident to both;
    the rectangle's corner coincident there is removed. (b) Revolute 2nd pick on uip-blend-block Part 1: fillet face or
    spline side -> MID_POINT edge JJB (52,14.9952,18) z (-0.00077,-1,0); top face -> MID_POINT JJJ (50,14.9987,20) z +y.
  - 15:30 LAND45 QUEUED f4a0dc53 (67 commits: the whole stack rebased on main after the 15:14 test_compare.py conflict,
    both sides kept; incl. cae2540435 circle-rim, 07e629df48 mated-frame turn (22 takes), bccdf27c3a edge connectors =
    part X off the tangent, Mac assembly/ops/asm-ui green). land45.log. 81a66465/62f786e7 are superseded by it.
  - UNCOMMITTED WIP in skasm (stash restored): chamfer-dir (tools.rs, shapes.rs, onshape_ux.rs) + a04711 overlap fix
    (regions.rs build_edges(own), tests/regions.rs) + parity.rs ellipse fit. t13 on vibex8: sketch, model 695, psui 873,
    clippy all GREEN; a04711 parity NOT run (vibex8 ~/tmp/skasm/mods pruned: re-copy m-a04711 from ~/parity/models) and the
    full sweep was cut at the 2 h task limit (rerun p13-style sweep in its own task; baseline pall-base.json may be pruned
    too: then compare against ~/parity/report.json). Next: a04711 parity (expect Extrude 1 9/19/10) + sweep, then commit
    chamfer-dir and a04711 separately and land.
  - LIVE mated-frame-tie-1129 (index + an2-out.json): ties: MINUS_Y on the ±x faces (conn1 x = world y: g1/g2/g6),
    PLUS_X on the ±y faces (g3/g4); g6 (Part 2 moved 40 mm) = g1 (position irrelevant); g5 (no tie) MINUS_Y 120° though
    PLUS_X gives 90° and y1·y' +1; g7 (order reversed) MINUS_Y 90°. All 7 reproduce live's R; no dot rule fits all.
  - LIVE edge-pick-connectors-1129 (e1-e5): 2nd connector = MID_POINT of the edge: origin midpoint, z = tangent in
    bodydetails start->end direction (e1 runs -y); on arcs x points at the centre; e5 alone stored
    secondaryAxisAlignment PLUS_Y.
  - Queue after a04711 + chamfer-dir: mated-frame-tie, edge-pick-connectors, then the sketch interaction-feel rows
    (dim-onedge-drop, text-box-select, offset-circle-hover, offset-tab-focus (1130 captures), macSelectionCursor-N).
    Polygon centre drag = no change (live's inradius non-monotonic, solver artifact): tell the lead in the next report.
- 12-01 06:05 (previous). Probe reverted; land41 QUEUED 4a346fe1 (b7ff734340, carries land40).
  - sk39-transform-dimensioned-rect s71 cause (r43 probe): the drag from (9,9) mm presses a constraint glyph
    (key 2:8: the top line's glyph row, left ~11 mm below the line by the shift-click hover) and the release
    stores glyph_offsets -> a draft checkpoint -> Undo on. Live: nothing changes. Asked live:
    REQUESTS "transform-glyph-press-1201" (where the rows sit; do glyphs drag while Transform is active). Fix
    after the answer (scene sketch_mode.rs ~2994 pressed_glyph -> DragState::Glyph, or the row placement).
  - Mac t3 green (land38-40 tree): psui lib 868 ok / 11 ignored, ops e2e:: 324 ok.
  - r44/r45 (land41 tree): sk38 11/13, sk39 12/14. Open: sk38-ellipse-rim-dim-then-drag s52 (no live rule),
    sk38-linear-spacing-edit-later s48 radius (live scales the pattern about the first copy by new/old: WIP below),
    sk39-polygon-count-then-centre-drag s55 (live polygon-centre-drag-1201), sk39-transform s71 (live transform-glyph-press-1201).
  - Lead 12-01: interaction-feel sketch combined rows (hover x selected x dragging x dialog-open; P0). The doc's sketch
    rows are all "=", and sk-hover-matrix-1123/1124 cells are all tested. Found with live data (behaviours "cursors"):
    ours showed `move` over a hovered constraint GLYPH (hover_constraint) and over it with a tool on; live: move only
    over a dimension value (also while dragged), glyph = default / the tool's crosshair. WIP uncommitted: psui mod.rs
    viewport_overlay_cursor skips constraints in ui.glyph_boxes; test sketch_label_feel_tests
    a_dimension_value_shows_move_and_a_glyph_keeps_the_tools_cursor. Mac t5 (bqy0tohh1, /root/tmp/skasm/t5.log; filter `--lib -- sketch_label sketch_glyph`) runs
    sketch_label + sketch_glyph + clippy psui; then commit, land43. No live data -> REQUESTS sk-hover-combined-1201
    (drags over targets, value box open, selected glyph).
  - land42 QUEUED c1ccecb5: 604a7990c3 a retyped spacing scales the pattern about its first copy (scene
    pattern_seed_move = Transform::Scale, centre = seeds' centre + dir*old, factor new/old; Mac scene pattern 12 ok,
    clippy scene clean). One live sample only (s48).
- 12-01 05:45 (previous).
  - b7ff734340: a spacing typed in the pattern tool's box is its dimension's text (SketchEditor.pattern_typed +
    type_pattern_value, psui sketch.rs PressEnter; live sk38-linear-spacing-typed s37 "15 mm"); a finished pattern's
    retyped spacing keeps its first copy (pattern_seed_shift in apply_pattern's edit branch; seeds held by Fix or
    anything outside them stay; live sk38-linear-spacing-edit-later s48: 25,35,45). Also the scene test
    a_transform_drag_that_moves_nothing_changes_nothing now covers the take's origin + 30/20 dims setup and exact
    data equality (passes). vibex9: scene 318+10, clippy scene+psui clean. Next: revert probe, touch -c, land41.
  - In flight: r43 (vibex8 slot; /root/tmp/skasm/uip-r43.log; bsmkl5gss) replays sk39-transform-dimensioned-rect
    with the probe: `ssh vibex8 'grep CKPT2 ~/tmp/skasm/uip-r43/sk39-transform-dimensioned-rect.json.stderr'` gives
    which push (checkpoint/step_unchanged), the first differing feature JSON path, and the psui/scene frames. r42
    showed doc_edited_in_dialog false (UNDO-PROBE silent), so the s71 undo=true is the draft history.
  - Mac t3 (bdaoqp4ya, /root/tmp/skasm/t3.log): full ps-ui lib + ops e2e:: on the land38-40 tree (before b7ff).
  r42 (pre-land38 tree): circular/linear-count-typed match; spacing-typed s37 + edit-later s48 fixed by b7ff.
- 12-01 05:00 (previous). QUEUED (stacked; each carries the ones before; land35/36/37 not on main yet):
  - land38 0d9fc42b: 54386af314 a pasted line's retyped length moves its start (solver free_line_edit_options: the
    line's own Horizontal/Vertical no longer blocks it; live line-length-edit-end-1201 (e), sk39-paste-then-edit-
    original s71); 4694ed8cc3 a pattern's count box hides the measure readout (psui sketch_readout, sk38 count-typed
    s29) + a retyped spacing keeps its typed text (scene edit_finished_pattern `typed`, spacing-edit-later s48).
  - land39 4c3ca664: 98fbaffd3a a held ellipse's other rim keeps its centre, that radius = the pointer's distance
    (solver drag_targets Ellipse; live ellipse-held-rim-drag-1201 (c)/(d); T1s constraints_more a_major_held_... /
    a_minor_held_...). The held rim itself still translates the ellipse (s52).
  - land40 3762a343: 3762a343c6 run.py: spline end derivatives once read alike (fits of each side's click-placed
    points) stay alike after a drag keeps them (EQUATED_DERIVATIVES; sk39 spline-end/fit-point/dim-then-drag 3/3 on
    the r39 recordings). test_compare.py case added.
  Mac before land38-40: sketch 47+211, scene 316+10, ps-ui subset 144/0, ops e2e::sketch_ 19/0, clippy clean.
  If a land fails: fix forward in the code worktree (skasm), land.sh again.
- 12-02 02:5x RESUME HERE (newest). 107f7e2a (land46 fix + land47, 20 commits) QUEUED, no result yet. On top, unlanded
  (land48): 829931eb 3+ selected sketch curves read their total Length (MEASURE-FAILED-USED-LINES closed; psui
  menus.rs selection_readout `curves` branch; psui test failed_used_lines_kept_selected_after_closing_measure; Mac t48
  green: psui measure/readout 26 + clippy); feeebc3f TICKETS (SKETCH-FIRST-CIRCLES-DISTANCE-SCALES and
  SKETCH-USE-CYLINDER-SILHOUETTE closed). Land48 = land.sh after 107f7e2a lands (fetch, touch -c, land.sh).
  r49 (code = 107f7e2a, BEFORE 829931eb): 0/4, 127/155. TODO next, in order:
  1. text23-delete s22: measure value live 46.430 (letters' area) / ours 232.695: likely my whole_texts change (the
     selected text = 5 box lines) broke SKETCH-TEXT-SELECTED-AREA's letters-area path in psui: grep the text area code
     (sketch.rs ~5177 of_text / text_letter_glyph) and check what it keys on.
  2. text23-box-select s22: readout live "Parallel dist" (left side + middle line, 32.475 apart) / ours "Area": the
     sketch readout takes the 2 box lines as the text; make the partial-box case measure the lines.
  3. text23-pin-use-face s17: geometry[1].points[0][0] live 5 / ours -5: live lists the x=+5 silhouette line second
     at s17 (check s12-s17 steps: what reorders; the s10 order already matches).
  4. used22-box-failed s55: fixed by 829931eb (re-check in r50).
  Then r50 = those 4 + the "to verify by replay" sketch rows (TICKETS 194, 239, 240, 405, 406, 419, 425).

## Moved from the handoff 2026-12-03 00:24
- 12-02 21:50 RESUME HERE (newest). Landed: land48 (50d8152ace) and the five psui rows + Create variable fix (fc8748791d).
  QUEUED 9533b8b4 = skasm-fill (4 commits: Fill's Adjacent faces drawn inside Edges (fl91 s24); entry fields named per open entry
  (fl91-tangent-two s28); TICKETS core row FILL-ADJACENT-FACE-ERROR; ui-parity reads a 3-point arc's centre as live's when its
  third click is within 2 px (sketch-dim-arc-angle 17/17) + RIB-SELECT-ALL-FOCUS closed: live keeps the checkbox focused, ours
  matches). Mac t72/t73 green (psui 894/896). Check: `git log origin/main | grep "three-point arc's centre"`.
- NEXT: skasm-mirror (worktree skasm, f6dafaa56b on top of 9533b8b4) = MIRROR-FEATURES-ORDER (feature-only query fields sort
  by feature list order; dialog.feature_order closure set in part_studio/mod.rs; T1 features_to_mirror_list_in_feature_order).
  Mac t74 GREEN (psui 897 passed, clippy clean), replay r63 mi54-feature-fillet 43/43 match. When 9533b8b4 is on main: switch
  skasm-mirror, rebase origin/main, touch -c, TICKETS dup check (mark MIRROR-FEATURES-ORDER [x] with the commit), land.sh.
- Then (lead 21:4x): take sketch rows qa files from live depth batches 98-111; keep the Mac slot busy.
- Fill replays r61 (vibex8, with psui's Fill commits): 10/16; remaining fl91 diffs are core titleState (FILL-ADJACENT-FACE-ERROR,
  FILL-LOOP-ERRORS). psui took fl91-tangent-two s31 (8cab220cfb), fl91-face-click s6, iso72 s8 and ISO-CURVE-ADD-CURVE (its
  queued 1db4761254). psui's script_item_name (1db4761254) and my script_entry_field_name (ff483f19d7) sit at the same spot in
  ui_state.rs: whoever lands second keeps both.
- Mac scripts: /root/tmp/skasm/mac-t74.sh (psui lib + clippy psui --tests); copy to t75. Replays: uipr2.sh on vibex8 (rNN).
- 12-02 12:48 RESUME HERE (previous). LAND48 QUEUED c1da87f0 (11 commits, from worktree /root/projects/noshape-wt/land48/skasm,
  branch land48-tmp; test_compare.py conflict resolved keeping both tests). When it lands: git worktree remove that dir,
  git branch -D land48-tmp.
  agent/skasm (NOT rebased, old base) = land48's old shas + 2e440f7544 (batch 45-49: the five psui rows) + f5f69beba1
  (follow-ups) + 1b0518902b (popup closes to no active query field; dialog Esc closes only the popup; a second Esc
  restores the field via new kit fn InputState::set_escape_text (vendor/gpui-base); rows below an edited feature open on
  double-click). t69 on 1b05 GREEN: psui lib 890/890, history-ui 18, app workspace_tests 21.
  UNCOMMITTED: feature_dialog idle_query (the query the popup left inactive still gives active_refs, so its picks stay
  the selection) + fields_feel_tests selection count check. r58 with it: var45-create-from-field, var45-ps-order,
  var45-undefined-selfref, vs45-errors ALL MATCH (190/190); r57 var45-ps-use-edit match. tab46 s11 = TAB-DRAG-DROP-SLOT.
  t70 (psui fields + clippy psui) running on the Mac -> commit "skasm: the Create variable popup keeps its field's picks
  selected, as live".
  NEXT (lead): after land48 lands: rebase agent/skasm on main (expect the test_compare.py conflict: keep both), fetch +
  touch -c, three-dot TICKETS dup check, land.sh (the five psui rows + follow-ups). Report each land (<=5 lines).
- 12-02 06:05 (older). 107f7e2a still QUEUED, not on main. LAND48 = whole branch agent/skasm on 107f7e2a:
    829931eb feeebc3f 38bf2899 99db443e | 35ef4cc3 Suppress keeps other sketches' selection | e591c4e4 Esc keeps the slot
    refusal message | 72eec833 edge-on circle Use line ends at its start vertex (+TICKETS) | ac730908 TICKETS split-circle
    verified, dim-arc-angle waits on live re-take | c3760731 tangent arc start click leaves the line unselected (test;
    P0 SKT-TANGENT-ARC-START-LINE-AMBER was fixed by 211e180e on main 11-29, qa's v1129 predates it; row says qa to
    verify) | adf6f48f scene test uses_partial_face_notice_outlives_the_tool: its "other message" no longer SLOT_REFUSED.
  Mac t57 (up to c3760731): psui lib 885 ok, ops 532 ok, clippy scene+psui clean; scene lib FAILED only on
  uses_partial_face_notice_outlives_the_tool (fixed in adf6f48f). NEXT: run /root/tmp/skasm/mac-t58.sh (scene lib +
  clippy scene) on the Mac; green -> land48 when 107f7e2a is on main (fetch, touch -c, three-dot TICKETS dup check,
  land.sh). t56 covered model/model-core/ops for 72eec833.
  r51: text23-pin-use-face, used22-box-failed, sketch-slot-on-circle MATCH. r52: sketch-split-circle MATCH;
  sketch-dim-arc-angle s6 = live take clicked during the view's turn to Top (live REQUESTS 12-02 05:09 re-take asked).
  Click-phase stops (hover-over-a s6, hover-spline-states s10, slot-on-spline s12): live's pixel->world mapping differs
  0.1-0.7 mm (camera), not sketch logic; psui 8f7960a0 changes the pointer pixel to pos+(0.5,-0.5) (may help).
  psui told: latency_tests.rs:643 fz211 offset updated in their 8f7960a0. Next: sketch-feel rows (TICKETS P0/P1 skasm:
  FEEL-MC-PS-ORIGIN-CORNER-MARKER, FEEL-SK-LONGPRESS-SELECTS, FEEL-SPLINE-PLACED-POINTS are "fixed, to verify":
  replay/verify them), text23-delete 46.429 vs 46.430 (tell lead).
- 12-02 03:55 RESUME HERE (previous). 107f7e2a still QUEUED (#6 at 03:5x), not on main.
  Branch agent/skasm on top of 107f7e2a, oldest first (old tip kept as branch skasm-pre-seam-drop):
    829931eb 3+ curves Length | feeebc3f TICKETS | 38bf2899 text region area | 99db443e TICKETS row |
    35ef4cc3 psui Suppress/Unsuppress keep other sketches' entities selected (used22-box-failed s59) |
    e591c4e4 Esc keeps the slot refusal message (sketch-slot-on-circle s10; scene a_slot_on_a_circle_is_refused) |
    72eec833 a whole circle seen edge-on is Used as a line ENDING at its start vertex (model-core sketch.rs
    project_edge_with; model sketch_assoc a_circle_seen_edge_on_is_used_toward_its_start) + TICKETS (row renamed
    SKETCH-USE-EDGE-ON-CIRCLE-DIRECTION [x]; SKETCH-DRAG-SPLINE-KEEPS-END-TANGENTS [x], r50 match).
  All Mac-green (t56: model 710, model-core 141, ops 532, scene slot, psui failed_used_lines/suppress/list_feel/slot,
  clippy model-core model scene psui).
  LAND48 = the whole branch (lead 03:5x: the Use-line fix rides with land48, no gate: no kernel/brep change). When
  107f7e2a is on main: fetch, `git diff --name-only origin/main | xargs touch -c`, three-dot TICKETS dup check, land.sh.
  SEAM: 349bcd05 DROPPED. Our seam was already Parasolid's: op_prism seat_circles restarts swept circles at gp_Ax2's
  default x for z = -sweep (-X for a pin on Top; live fs 10-26 b (a) "z -z x -x"); a whole circle reaches the kernel
  as Segment2d::Circle (no start angle), so whole_closed's angle had no effect. Lead correcting DECISIONS c03567f515.
  r51 running on vibex8 (log /root/tmp/skasm/uip-r51.log): text23-pin-use-face used22-box-failed sketch-slot-on-circle
  dim-arc-angle split-circle. Then: r50's click-phase stops (sketch-hover-over-a s6, -spline-states s10, slot-on-spline
  s12, 0.1-0.7 mm); text23-delete 46.429 vs 46.430 (tell lead: no area tolerance in run.py).
- 12-02 03:11 RESUME HERE (previous; the +X seam part is WRONG, see above). 107f7e2a (land46 fix + land47) still QUEUED, not on main at 03:11.
  Branch agent/skasm on top of 107f7e2a, oldest first:
    829931eb 3+ curves total Length (Mac t48 green) | feeebc3f TICKETS | 38bf2899 text picked inside a region measures
    that region (O's counter 46.43) + partial box sides measure as lines (Mac t49 green: psui 54 + clippy) |
    99db443e TICKETS SKETCH-CIRCLE-START-AT-X pending | 349bcd05 +X CIRCLE START (own land, see below) |
    70eb00ab psui Suppress/Unsuppress keep other sketches' entities selected (used22-box-failed s59; test
    failed_used_lines_kept_selected_after_closing_measure_and_unsuppress) NOT YET TESTED.
  LAND48 = 829931eb feeebc3f 38bf2899 99db443e 70eb00ab, WITHOUT 349bcd05. When 107f7e2a is on main: test 70eb00ab
  on the Mac (psui: failed_used_lines, suppress, list_feel; clippy psui), then reorder: `git branch skasm-seam HEAD;
  git reset --hard 99db443e; git cherry-pick 70eb00ab` (tree clean first), fetch, touch -c, land.sh. Then put the seam
  back: `git cherry-pick 349bcd05` on top of the landed branch.
  +X CIRCLE START (DECISIONS c03567f515, lead (a)): 349bcd05 eval.rs whole_closed: a whole circle's profile arc starts
  at angle 0 (end -= start; start = 0); model test sketch_assoc a_circle_seen_edge_on_is_used_from_its_start (pin's
  top edge from Front = (5,30)->(-5,30)). Mac t53 running at 03:11 (model all, model-core lib, ops all, clippy; log
  /root/tmp/skasm/mac-t53.log). Then bool's gate: tools/bool/gate.sh <commit> on vibex8 (after bool's bisect frees the
  slot; one gate per host), EVERY OCCT difference explained before landing; send bool (roster) the commit id (its
  corpora move). Lands alone after land48. s17 is PENDING, not accepted.
  r50 (code = 38bf2899 + a first, wrong pin attempt): 2/9, 202/320. text23-box-select MATCH, drag16-sk-spline-end MATCH
  (close TICKETS row SKETCH-DRAG-SPLINE-KEEPS-END-TANGENTS ~194). text23-delete s22 46.429 vs live 46.430 (exact font
  area 46.432; both tessellated; no readout tolerance in run.py: tell lead / leave). text23-pin-use-face s17 (seam
  fix). used22-box-failed s59 (70eb00ab). Still stopping on click phase: sketch-hover-over-a s6, -spline-states s10,
  slot-on-spline s12 (0.1-0.7 mm); slot-on-circle s11 live message "A slot could not be created for the selected
  curve." ours null (look at this next). Next replay r51: text23-pin-use-face used22-box-failed sketch-slot-on-circle
  dim-arc-angle split-circle (TICKETS 419, 425).
- 12-02 01:37 RESUME HERE (previous). land46 ee8b13be FAILED 00:59 (ops e2e coincident_on_one_point: it took
  lines[3] of a corner rectangle, whose order c7203a63 changed). Fixed forward; the whole stack (land46 + land47,
  20 commits) QUEUED 107f7e2a 01:3x (9 ahead). Mac-green before it (t42-t46): ops full, sketch full, model-core lib,
  model-data lib, scene/psui text+tab+offset+selection_cursor, sketch_assoc, clippy (model-data scene psui ops core).
  New since 23:4x, all in 107f7e2a:
  - 9424a905 a used cylinder's silhouette lines run round one loop (live (-5,0)-(-5,30), (5,30)-(5,0)); core T1.
  - 9eca8300 + whole-text commit: a whole text (all 5 box lines) is 1 entity in ui_script's selection; some sides
    count apart and show Construction (SketchData::whole_texts; scene construction_shown; scene T1 asserts it).
  - c0eee836 model T1: a lost used edge still measures (sketch_assoc a_lost_used_edge_stays_as_free_geometry).
  - e2e corner by point id; parity.rs text box pattern [bottom, _, _, left, ..] (the middle line made 5 lines).
  Replays: r47 5/7 (skdim18 x5 match). r48 (before the whole-text fix): pin-use-face to s17 (geometry[1] x live 5 /
  ours -5: the line ORDER now, live lists x=+5 first at s17), box-select to s22 tool Construction (fixed since),
  text23-delete s22 count 5 (fixed since). NEXT: replay r49 = text23-pin-use-face text23-box-select text23-delete
  used22-box-failed after 107f7e2a; MEASURE-FAILED-USED-LINES: model measures a lost used edge fine (T1), so the gap
  is in psui (the readout after ✓, menus.rs selection_measurement / its ctx) or the face-use refs: see r49 s54.
  Close SKETCH-USE-CYLINDER-SILHOUETTE when r49 passes s10.
- 12-01 22:24 RESUME HERE (newest). land46 (c7203a63 + ee8b13be) still not on main at 22:24. Committed on top in
  skasm, NOT queued: 7418b400 (6c), c1a76472 (offset hover), 0ba36235 text box middle line (window over the left half
  selects left side + middle), 6797971d Tab in a sketch -> Measure, Enter/click there commits a pending offset
  (psui commit_sketch_offset; Measure's on_click), 8aac7401 sk31 dim-onedge live_defects (user: the duplicate
  COINCIDENT is an Onshape defect), and the cursor fix (selection cursor counts sketch regions + model picks; a glyph
  stays default: hm-sk-1122 c3b, sk-hover-combined-1201 6). Mac t33-t35: scene text 11, psui 66 + 2 ok, clippy clean.
  -> land47 once land46 lands: fetch, touch -c, land.sh > /root/tmp/skasm/land47.log.
  - 23:36: also committed (Mac full scene 321, sketch 47+217, psui 882 + angle 12 green, clippy clean): 9509fed7 T1 two
    circles' first distance scaling (live numbers); the reflex angle (an angle placed behind the lines' common end =
    315, scene angle_sector + solver hints for value > 180 + orient_angle_sector reflex inside); TICKETS: 3 first-dim
    rows + 4 text rows closed as done. Open: SKETCH-FIRST-CIRCLES-DISTANCE-SCALES kind (live HORIZONTAL centres,
    ours aligned/rim mode): replay skdim18-circle-circle-previews (r47 after r46, vibex8).
  - 23:39: + SILHOUETTED (psui ui_script: a used curved face's lines; Mac psui use 33 ok, clippy clean) + TICKETS
    notes. Branch = land46's 2 + 12 commits for land47 (all Mac-green). r46 done: fillet-edge/-arc s5 still differ
    (assembly connector frames, numbers on TICKETS ~233; not a sketch row, left).
  - In flight: r47 (vibex8, /root/tmp/skasm/uip-r47.log): skdim18-circle-circle-previews (kind: live HORIZONTAL),
    -arc-and-circle-kinds, -point-origin-previews, -drag-defined-vs-free, -matrix-angle (reflex), text23-pin-use-face
    (SILHOUETTED, ticket 143 open till then), text23-box-select. Then: MEASURE-FAILED-USED-LINES (TICKETS ~135).
  - NEXT AFTER COMPACTION (lead 23:4x): the offset-tab-focus + text-box-select Mac tests are DONE and green (t33-t36:
    psui full lib 882 ok, scene 321, clippy clean), so go straight to land47 once land46 (ee8b13be) is on main:
    fetch, `git diff --name-only origin/main | xargs touch -c`, land.sh > /root/tmp/skasm/land47.log; then this
    handoff alone (docs-only) from skasm-handoff. Then read r47, then MEASURE-FAILED-USED-LINES.
  - MEASURE-FAILED-USED-LINES (in progress, nothing edited): after OK the 4 box-selected used lines measure through
    model-core regen/measure.rs Reference::SketchEntity -> ctx.sketch_holding -> SketchResult::holds (bodies None ->
    entity exists; lost used entities are kept as free geometry, features/sketch.rs ~146). So check first whether
    the failed sketch reaches ctx.sketches at all, or whether psui maps the pick to its model Edge (sketch.rs ~2362
    external_refs). Repro: a model T1 (Extrude box, Sketch Use of its edges, suppress the Extrude, measure).
- 12-01 21:49 RESUME HERE (previous). land46 QUEUED ee8b13be 21:33 (c7203a63 chamfer-dir + ee8b13be regions
  overlap with the jog fix amended in: a face edge takes a shared piece only when its curve kind differs; Mac: regions::
  23 ok, parity jog 12/12, a04711 7 matching as before). On top, committed, NOT queued (wait for land46, then land47 =
  fetch, touch -c, land.sh > /root/tmp/skasm/land47.log): 7418b400 cell 6c (a dimension's value over a glyph tile takes
  the hover and click) + a tile's first drag starts from its drawn place (scene pressed_glyph_at; before, an unmoved tile
  jumped by its row offset); Mac psui sketch_label/glyph/hover 44 ok, scene glyph 15 ok, clippy clean. c1a76472 offset
  hover patch (green on the older base). Mac target note: an interrupted build left app-core's rlib missing symbols;
  `cargo clean -p noshape-app-core -p noshape-part-studio-ui` fixed it.
  - Next rows: offset-tab-focus-1130, dim-onedge-drop-1130, text-box-select-1130.
- 12-01 21:18 RESUME HERE (previous). Nothing landed since land45. Code worktree skasm (branch agent/skasm): commits
  704b2be9a9 chamfer-dir + 23900f5f04 regions overlap (land46, NOT landed: 23900f5f04 regresses c2-sm-jog-panel);
  uncommitted WIP in two files (regions.rs, psui sketch.rs + sketch_label_feel_tests.rs); offset WIP set aside as patch.
  - Sweep s2 (vibex9, ours-s2 report /root/tmp/skasm/ours-s2.json): 137/189 docs, 2266/2681 features vs vibex8 14:47 full
    report (base-x8.json) 139/2351. 9 models differ; rerun at base f4a0dc539a (s3.log): 8 equal base (other agents' work),
    c2-sm-jog-panel 12 -> 9 is MINE: Extrude 1 (REMOVE, region RDEC from Sketch 2's 7.5x15 rect on a panel face) errors
    "Select face or sketch region": 23900f5f04 lets an imprinted face edge take over a sketch line it overlaps.
  - jog fix WIP (crates/sketch/src/regions.rs): curve_kind(); the face edge takes the shared piece only when its kind
    differs (a04711's arc over the ellipse). Mac t24 (/root/tmp/skasm/t24.log): clippy sketch clean; regions:: 21 ok,
    1 FAILED: my own tests/regions.rs an_imprinted_face_edge_keeps_the_piece_a_sketch_curve_shares (line over line,
    expects the face to win) -> rewrite it with an ellipse/arc face edge (a04711's real case) + add a jog-like line-over-line
    test (sketch line keeps it). The t24 parity probe printed no numbers: the report is written next to the models dir
    (~/noshape-host/skasm-tmp/report.json, not mods2/report.json): fix the python path in /root/tmp/skasm/mac-t24.sh, rerun
    to confirm jog 12/12 and a04711 Extrude 1 still as live (7 matching). Then amend into 23900f5f04 (or a fixup commit).
  - Cell 6c WIP (live sk-hover-combined-1201 6c: H tile under D1's text -> D1 lights): psui sketch.rs PointerMove
    `on_label` (label_hover) stops the glyph taking hover_constraint; the tile's mouse-down `lit` ignores glyph_tile when
    on a label. Test sketch_label_feel_tests a_dimension_value_over_a_glyph_tile_takes_the_hover_and_the_click (drags a
    side glyph onto the width value, hovers, clicks). Not yet run: /root/tmp/skasm/mac-t25.sh (clippy psui + sketch_label,
    sketch_glyph, sketch_hover). Commit "skasm: a dimension's value over a glyph tile takes the hover and the click, as live".
    The rest of sk-hover-combined-1201 is already on main (fbe2da1ce5) and tested; 6c/d cursor uses selection_count (ok).
  - Offset hover fix: /root/tmp/skasm/offset-hover.patch (69 lines, scene sketch_mode.rs; Mac clippy clean + psui lib
    877 ok). Apply with git apply after land46, commit "skasm: a circle's offset preview stays put while hovering, as
    live (Enter places 5 mm out)", land after.
  - Order (user 12-01): fix jog -> (rerun jog + a04711 on Mac) -> land46 (fetch, touch -c, land.sh > land46.log) ->
    offset patch commit + 6c commit -> land47. Then this handoff alone from skasm-handoff.
- Open:
  - sk39-transform-dimensioned-rect s71: undo true vs live false. Draft history unchanged there (CKPT-PROBE r41), so
    doc_edited_in_dialog: the doc's undo top moves while the sketch is open. r42 (vibex8 slot, waiting since 04:02;
    /root/tmp/skasm/uip-r42.log) replays it with a temporary UNDO-PROBE build (already synced there; the probe is
    reverted in the worktree and never committed): `ssh vibex8 'grep UNDO-PROBE ~/tmp/skasm/uip-r42/sk39-transform-
    dimensioned-rect.json.stderr | head'`. r42 also reruns 4 sk38 pattern takes on fixes land38.
  - sk39-polygon-count-then-centre-drag s55: live's centre drag shrinks the octagon (inradius 9.18 -> 5.70), ours
    ~translates it (10.19); least squares would translate. Asked live: REQUESTS polygon-centre-drag-1201 (05:0x).
  - sk38-ellipse-rim-dim-then-drag s52: held-major rim drag: live's minor grows with no rule (7.15/7.16/10.45/16.12
    at pointer x 27/30/35/40); ours keeps it. Left open.
  - Older open items (skdim18 circle rims, mate items, ...) are in the archive's 12-01 05:00 section.
- Replays: r38 (sk38) 8/13 before land38; r39 (sk39) 6/14; r40 (polygons) 3/4. Run: rb.sh on vibex8/vibex9 with
  ~/skasm-scratch/bin/uipr2.sh `_ <out> <takes...>` (uipr3.sh: + NOSHAPE_UIP_LOGS stderr); output host ~/tmp/skasm/uip-<out>.
- Next: r42 -> the transform undo fix; live's polygon answer; then a full sk38/sk39 rerun on main once land40 lands.
  This handoff lands alone after land35 is on main (rebase on origin/main, commit, land.sh from this worktree).


## Archived 2026-12-03 08:3x UTC (older RESUME blocks)
- 12-03 07:32 RESUME HERE (newest; supersedes the blocks below).
  - Queued (each folds the one before, same worktree skasm): stack a90428a8 -> core6 86b10127 -> core7 080e1173 (16
    commits on 7b3b1e637d): fill, mirror, verro, gusset row, core5, core6 (Constrained surface deviation field,
    Transform Missing Edge point, Face blend too large, CompositeInfo member names), core7 (Cut list empty Column ->
    "Column cannot be blank." faulty "columnOverrides.<i>.column" via new FeatureError.faulty_items; Isoparametric
    Select point empty -> std text, Error when no position left). Mac green for stack + core6; core7 T1s + clippy ok.
    On land: tell psui (rc56 lookup switch; cl100/iso72 UI).
  - Delete face 2 speed: PARKED under IMPELLER-HALTER-F29-MITRE (b0476a445a): input differs (111 vs 65 faces).
  - psui P0 hover test sketch_hover::a_shown_circles_centre... fails on Linux (vibex8 log ~/tmp/skasm/hover-1.txt),
    passes on Mac; psui has it.
  - MEASURE MATRIX P1 (live files on main 06:46): run 1 = 19/443 strict (vibex9 ~/tmp/skasm/t93m.txt, ours JSONs
    ~/tmp/skasm/mm-ours). Local notes + classifier: /root/tmp/skasm/next.md, mmcmp.py (copy live files to
    /root/tmp/skasm/mm-live first). Classes: sketch context 110/110 ours empty (harness/app; debug print
    MEASURE_DEBUG in measure_matrix_tests.rs, run MEASURE_SEL="s-line#15"); 47 part-studio ours empty (mate
    connector / whole part pairs); panel layout (Point/Center one row vs live label + 3 AlongX/Y/Z rows; Min/Max dist
    sub-row icons X/Y/ZLinearLimitMin/Max: ours exports ""); measure.rs: revolved pairs lack Center axes dist /
    Parallel axes dist / Perp axes angle (+Max dist); plane + cone/cyl -> Perp axes angle; ellipse edge rows (Min
    radius, Ellipse center, Min rad pt, Max radius, Max rad pt, Length; our ellipse edge length 58.207 vs 58.131:
    not an exact ellipse?).
  - UNCOMMITTED in worktree skasm (branch skasm-core7, rebased on origin/main): measure.rs partial arc -> Radius,
    measure() drops Reference::Origin (Part Studio only; behaviours.md:977 "Vertex of Origin" Min dist conflicts:
    ask live), T1 features_a::an_arc_measures_its_radius_and_the_origin_measures_nothing (not run yet), harness
    MEASURE_DEBUG print (drop before commit). Next: run T1 + model all + psui measure_feel on vibex9, commit, land.
- 12-03 05:26 RESUME HERE (older).
  - Land queue 04:44: skasm-fill 9533b8b4 FAILED (rebase conflict, psui's db6dae47/d7aac46c); mirror 7968b058, verro
    ec950a11, core5 5ce1d153 superseded; f8c716cf (measure harness) LANDED 04:52. Lead: ONE land.sh with fill, gusset,
    core5, mirror, verro together, after a Mac test.
  - Worktree skasm, branch skasm-stack (from origin/main of ~05:00), DONE rebasing, clean, 14 commits: fill (4), mirror (2),
    verro (3) = old skasm-verro rebased; then the gusset TICKETS row; core5 code + TICKETS; one TICKETS fix commit.
    - ui_state.rs conflict: kept BOTH psui's script_item_name and my script_entry_field_name (resolved, committed).
    - Gusset: core landed the same fix (5658b091eb, with a test): my code commit 8b191fa5b0 DROPPED (main's frames.rs
      kept); only c426d375's TICKETS row cherry-picked, reworded "fixed core 5658b091eb, as skasm 12-02".
    - The rebase doubled two TICKETS rows (old open RIB-SELECT-ALL-FOCUS, old RULED-SURFACE-NO-CHANGE-MESSAGE): dropped in
      commit "TICKETS: rows the rebase doubled dropped".
  - Running at 05:2x: vibex8 t86 (log /root/tmp/skasm/x8-t86.log: part-studio-ui, custom, model --test all, clippy of
    the 4). NEXT: read it narrowly; Mac test of skasm-stack (model --test all, custom, part-studio-ui, clippy; script
    like /root/tmp/skasm/mac-t81.sh); if green: `git fetch -q origin && git diff --name-only origin/main | xargs touch -c`
    then tools/tiers/land.sh once from skasm-stack.
  - Branch skasm-core6 (on OLD core5, committed, NOT in the stack): lead's + psui's rows of 04:0x:
    Constrained surface deviation in the disabled maxDeviation field (computed, no warning: cs105-tol-small, cs105-limit,
    cs62-tolerance title states); Transform Line or points: an Implicit edge point -> ev.refused ("Missing Edge point",
    tr96-line); Face blend rolling ball past a planar wall -> FACE_BLEND_DIMENSION_TOO_LARGE on side1+side2 (fb90-r20,
    detail_a.rs ball_overruns_walls); CompositeInfo member_names + face/edge/vertex_members and
    BodyDisplay::composite_member_name (rc56-cp-then-fillet; tell psui when it lands so ui_script selection_kind_owner
    uses it). T1s: features_c constrained_surface_from_points_and_mesh, a_transform_line_from_an_edge_point_is_missing,
    features_a face_blend_adjacent_faces, qa_regressions open_composite_keeps_its_members: green on x8; Mac t84 green
    (before the composite part). After the stack lands: rebase core6 (drop the 2 old core5 commits), add a TICKETS commit
    (CONSTRAINED-SURFACE-DEVIATION title fixed; fb90-r20, tr96-line, rc56 notes), Mac test, land.
  - Title-state rows checked: fb90-r2-flip, fl91-two-loops, fl91-skew-add fixed by core's 03:50 lands (after psui's 03:22
    build); bs101-match-faces fixed in core5; cs105-normal-edge open (parametric fit; TICKETS row added in core5);
    sw93-scale-flip: live INFO with no message recorded, stays in SWEEP-FAILS-IN-LIVE. pc104-ts-sketch1 is in core5.
  - Open, reported: END-CAP-OFFSET-ERROR needs a kernel sharp-join face offset; cs105-normal-edge a parametric fit.
  - Measure P1: harness landed; live's matrix files not on main yet (watch docs/parity/measure-matrix-live-*.json).
- 12-03 00:59 RESUME HERE (newest). Read this block and the P1 block below it.
  - HARNESS DONE, branch skasm-measure (worktree skasm), commit "skasm: measure matrix harness…" (not landed; land it
    with the first rule fixes): crates/part-studio-ui/src/part_studio/measure_matrix_tests.rs (mod measure_matrix in
    sketch_ui_tests.rs), test the_measure_matrix_matches_lives_files. Reads starts.json "measure-matrix" + every
    docs/parity/measure-matrix-live-<kind>.json; Part Studio selections first, then each sketch's with it open; each
    selection from an empty selection; quick = state measure.readout (panel closed), panel = ui.measure_panel_state
    items (panel opened with "["). CHECKED (kinds enforced) and GAPS ("<kind>#<i>") consts start empty: a file is only
    reported until listed. Env: MEASURE_MATRIX_OUT=<dir> dumps measure-matrix-ours-<kind>.json; MEASURE_SEL filters.
    Also crates/ops ui_parity.rs: "Sketch 5 edge through [x,y,z]" (sketch_line_through) + T1
    a_starts_revolve_axis_is_its_sketchs_line_through_a_point (ops ui_parity:: 14/14 green).
  - LIVE'S FORMAT (adopted, live 12-03 00:4x): {"kind", "selections": [{"context": "part studio"|"sketch", "picks":
    [...], "quick": [...], "panel": [...]}]}; extra pick kinds "whole part" {"part": "Part 1"} and "sketch region"
    {"at", "sketch"}; planes Top/Front/Plane 1; "origin"; "Mate connector 1". Live's files land part by part (live
    tells me); draft start /root/live2-scratch/l24/mm/start-mm.json.
  - Test run: /root/tmp/skasm/x8-m2.sh on vibex8 (rb.sh), output vibex8 ~/tmp/skasm/m2p.txt, dump ~/tmp/skasm/mm-out/.
    UNCOMMITTED test inputs in worktree skasm (NEVER commit): tests/ui-parity/starts.json = main's + the draft start
    (restore: cp /root/tmp/skasm/starts-orig.json tests/ui-parity/starts.json, or git checkout it) and
    docs/parity/measure-matrix-live-sample.json (my guesses, delete before committing).
    x8-m1 findings (ours): whole part showed the previous selection's line (measure_last_line kept when
    selection_measurement is None for a Body: likely bug, check live's "whole part" file); mate connector + face, and a
    sketch region, read nothing; sketch-context panel was empty (fixed in the harness: x8-m2 checks it).
  - NEXT: when live's files land: run the harness with the dump, fix rules in model-core measure.rs (measure_with /
    measure_shapes / quick_line / row_type) row by row, list each fixed kind in CHECKED. Read live's files and sources
    with python/grep printing only the needed fields (lead 12-03: context grew too fast).
  - skasm-verro now has 2 commits: d3115dfe67 + "the read-only version test waits for each regeneration" (t77: the test
    failed in the full psui run under load, passed alone in t78). Mac t79 GREEN (dialogs:: 47/47, clippy psui clean).
  - LANDS (lead 12-03 01:0x): skasm-mirror (MIRROR-FEATURES-ORDER, t74 green) once skasm-fill 9533b8b4 is on main
    (`git log --oneline origin/main -600 | grep "three-point arc's centre"`; background watch b1e7jkj1g was on it):
    worktree skasm must first be clean: restore starts.json (git checkout tests/ui-parity/starts.json), move the
    sample file out (mv docs/parity/measure-matrix-live-sample.json /root/tmp/skasm/), then git switch skasm-mirror,
    rebase origin/main, TICKETS MIRROR-FEATURES-ORDER [x] own commit, fetch + touch -c, dup check, land.sh. Then
    skasm-verro: rebase on origin/main (after mirror lands), TICKETS VER-FEATURE-DIALOG-READ-ONLY [x] own commit,
    land.sh. Report each land (<=5 lines). Back to skasm-measure afterwards (re-copy the inputs to run the harness).
  - x8-m2 (harness rerun with panel rows read directly) was running on vibex8 at 01:0x: log /root/tmp/skasm/x8-m2.log.
- 12-03 00:24 (P1 block, still valid; its STEP 1 is done above).
- P1 FROM THE USER (lead 12-03 00:0x), now my main task: MEASURE-MATRIX. The quick readout for two picks sometimes
  shows the wrong quantity (live a length, ours an angle). Make ours match live for every entity kind x kind, in the
  Part Studio and in a sketch, singles and some triples. Code: model-core regen/measure.rs (measure_with,
  measure_shapes, quick_line, row_type); the UI's 3+ sketch-curves "Length" total in part-studio-ui
  part_studio/menus.rs selection_readout (~l.1326); the in-sketch readout is scene sketch_mode.rs
  SketchEditor::selection_readout (~l.4795); sketch + model picks: part_studio/sketch.rs update_sketch_mixed_measure.
  psui's measure_feel_tests show the UI side. Tell psui if a fix touches the quick view's UI. Tests on the Mac.
  - LIVE'S FORMAT (live 12-03): start key "measure-matrix" in tests/ui-parity/starts.json (its feature list lands with
    part 1). Files docs/parity/measure-matrix-live-<kind>.json, one per entity row. Entity = {"kind", "at": [x,y,z] mm,
    + "sketch"/"plane"/"feature" where relevant}. Per selection: picks in order A, B(, C); quick readout rows
    [{name, value, units}] in order; then the Measure panel rows in order. Both pick orders for mixed pairs whose rows
    can flip (point/line/plane), A->B for the rest.
  - STEP 1 (next): dump harness crates/ops/tests/measure_matrix.rs (python3 tools/tiers/merge-tests.py . after adding).
    Plan: build_start(ctx, path, &starts["measure-matrix"]) (noshape_ops::ui_parity), ctx.open(path)?.regenerate(tab,
    None) -> RegenResult; resolve each pick by kind + "at": vertex/edge/face = nearest body vertex/edge/face within
    0.01 mm (k::make_vertex + k::distance; names body.vertices/edges/faces -> Reference::Vertex/Edge/Face); "plane" ->
    Reference::Plane(DatumPlane); origin; sketch entities = nearest in the sketch's SketchData (feature param
    "sketch", ParamValue::Sketch; Curve2::closest, to_local via display.sketches[].frame) -> Reference::SketchEntity.
    Part Studio context: measure_with(&ctx, &[], refs) + quick_line (and the UI's 3+ sketch-curves rule: move it into
    model measure.rs so harness and UI share it). Sketch context: noshape_scene::sketch_mode::SketchEditor::new(feature,
    frame), set .selection, selection_readout(data, units). An #[ignore = "T2: dump"] test writes ours beside live's
    rows (env var for the out path); the T1 then checks every recorded selection (names, order, values within the
    last shown digit).
  - STEP 2: fix the rules row by row (label, order, which quantities), one table-driven T1 over all live files.
- Queued / in flight (12-03 00:2x):
  - skasm-fill 9533b8b4 QUEUED since 12-02 21:4x (not on main at 23:58); gusset c426d375 QUEUED on top (carries it):
    8b191fa5b0 aligned Gusset fails as std when the lines don't meet (GUSSET_ALIGNMENT_NO_INTERSECTION) + TICKETS row.
    gu78-aligned-flip 43/43 (r67); aligned-top waits on psui's s7 pick fix (psui told).
  - skasm-mirror (f6dafaa56b on 9533b8b48e) = MIRROR-FEATURES-ORDER, t74 green, r63 43/43: once 9533b8b4 is on main
    (`git log --oneline origin/main -600 | grep "three-point arc's centre"`), rebase on origin/main (keep psui's
    script_item_name beside my script_entry_field_name in ui_state.rs if they conflict), mark MIRROR-FEATURES-ORDER [x]
    in TICKETS as its own commit, touch -c, dup check, land.sh.
  - skasm-verro (d3115dfe67 on skasm-mirror) = VER-FEATURE-DIALOG-READ-ONLY: a feature opened in a version / history
    point is read-only (read_only flag set from session.viewing; Num/Bool disabled; no active query; no picks
    selected). r66 ver46-version-keep-editing-view 52/52. Mac t77 (psui lib + clippy) was running at 00:0x: log
    /root/tmp/skasm/mac-t77.log, Mac file ~/noshape-host/skasm-tmp/t77p.txt / t77c.txt. Land after skasm-mirror,
    then mark VER-FEATURE-DIALOG-READ-ONLY [x].
  - Code worktree /root/projects/noshape-wt/skasm is on skasm-verro (clean). Branch skasm-gusset is the queued one.
- 12-06 22:56 RESUME HERE (newest; the 22:12 block below still holds for skasm-qa/skasm-thin).
  skasm-qa 75b5f7d5 not landed at 22:56 (the lead reports; don't poll). Then do the 22:12 NEXT list.
  NEW worktree skasm-xf (branch agent/skasm-xf) = skasm-thin + dacd888220: (1) a Transform arrow drag under 10 px
  is dropped at release, box reads 0 (scene sketch_mode.rs XF_ARROW_MIN_DRAG_PX; live xf-mirror-1206 tf399-x-drag-2/4/10;
  tf203-x-type/-y-type-neg); (2) Mirror refuses a circle crossing its line, silently, line unselected
  (circle_crosses_line; om399-mirror-across2 = om204-mirror-across2). Mac: scene 342 ok (2 new tests), psui 991 ok.
  Replay xf1 RUNNING on vibex8 (uip-xf1; local log /root/skasm-scratch/xf1.log; scenarios /home/ngyekta/tmp/skasm/xf1:
  tf203/tr165/tr171/sk28/sketch-transform/mirror + the 4 new takes). Green -> queue skasm-xf after skasm-thin
  (same rebase care), tick tf203-x-type/-y-type-neg, om204-mirror-across2. Staged next: xf2 (offset/slot set,
  /home/ngyekta/tmp/skasm/xf2) — replay it to see what's left of om204 conic/slot rows (conic points fix is on main).
  om204-mirror-across (no circle near a line's midpoint): live flags a possible runner effect: parked, needs a hand check.
  SPLINE OFFSET (om204-slot-spline, om190-offset-spline), found, NOT landed: live's copy = clamped cubic over the
  source's parameter, poles by interpolating the exact offset at Greville points, knots dyadic, spans halved while the
  fit strays > ~8e-8 m (15 samples/span; exact on both takes, tol 7.6e-8..8.8e-8). Patch:
  /root/skasm-scratch/slot/greville-offset.patch (tools.rs greville_offset + sketch test, passes). Dropped because
  equations.rs offset_pairs pairs copy↔master by offset chord length and place_spline_offsets refits with fit_offset:
  onshape_ux a_slot_on_a_spline_wraps_it / _follows_a_big_move fail. Needs pairing by source parameter for such copies
  (old docs' chord-length copies must keep theirs) + the refit via greville_offset. Scripts /root/skasm-scratch/slot/.
  Conic/ellipse sources: live's knots aren't dyadic in Bezier param or arc length: unsolved.
  Worktrees: skasm-qa, skasm-thin, skasm-xf, skasm-handoff, skasm-mac (Mac at a6eaa94ce2, refetch). Mac scripts macqa23
  (scene sketch_mode), macqa24 (psui part_studio), macqa25 (sketch all + scene).
- 12-06 22:12 RESUME HERE (newest; replaces the 20:56 block).
  skasm-qa QUEUED 75b5f7d5 (not landed at 22:12). psui's stack rebases onto it: if 75b5f7d5 FAILS, tell psui (roster id)
  and fix forward from skasm-qa (same worktree requeue).
  skasm-thin = 9a442a618c (skasm-qa) + 9df2411ebc (sw93-thin UI test) + 95f53253b1 (sw93-thin fix: a straight wall wire
  is planeless; OCCT find_plane lent it a face's plane) + 56c13acf4d (msr397 fix: inference.rs anchor-chain branch
  offers no Perpendicular to a horizontal/vertical previous segment; the H/V hint tied with it, noise picked).
  All verified: replays sw93-thin 28/28, msr397 + 8 chain scenarios 201/201; Mac sketch 50, scene 340, psui 991,
  model thin 33. NEXT when 75b5f7d5 lands: rebase skasm-thin onto origin/main (drops 9a442a618c), squash only after a
  clean rebase, land.sh, report QUEUED; tick TICKETS (docs-only): SWEEP-FAILS-IN-LIVE sw93-twist-flip,
  us201-construction-dim (row ~108), SWEEP-L-PATH-AND-THIN sw93-thin, SKETCH-POLYLINE-CORNER-HORIZONTAL-397;
  rm skasm-qa + host copies (vibe2/vibex8/Mac ~/agents/skasm-qa); rm vibex8 ~/tmp/skasm/th1.
  NEXT after: parked rows (om204-slot-spline, om204-offset-conic, tf203-x-type/-y-type-neg, om204-mirror-across,
  us201-tangent-circle/-copy-paste/-extend-to-used, pg164 polygon rows).
  Worktrees: skasm-qa, skasm-thin, skasm-handoff, skasm-mac. Mac scripts macqa14 (scene+psui ~25 min),
  macqa18 (model all + model-core lib), macqa20 (pre-land set), macqa21 (model thin + thin UI test), macqa22 (sketch+scene+psui).

## moved 12-09 11:03 from the handoff
- 12-08 19:26 RESUME HERE (older).
  QUEUED 9ce518cf from skasm-b454 (folds e59a692a/1a514020 if still pending): d890fb12 cp465 paste at the last pointer
  over the graphics + runner row hover at live's pixel (live2 19:2x: live's spot on that path varies per take; the last
  canvas move is the nearest fixed rule, i.e. ours); 2bedb58d sp466: collapsed_lines skips handle arms (a tip dropped on
  the spline's start solves; Mac sketch crate + sketch_assoc green); 41e94caf dr463 edge-on circle keeps the click (Mac
  drawing-ui + scene green). Fails: fix forward from skasm-b454. After landing tell qa: of468 x2 + cp465 + sp466 +
  dr463 match; dr463 s23 is a 70 s live stall (artefact).
  cd458-fillet-arc-end-drag s37: live2 18:53: Show constraints on, a Coincident tile sits over the arc end (live shot
  tile x 1175-1195 y 476-496, point (1182,483)); ours puts it up-left (over the old corner's tiles) so our point hovers
  and drags. Asked live for the tile layout round a fillet (REQUESTS 12-08 19:24); fix the point-glyph placement then.
  ta466 run.py (UNCOMMITTED in skasm-b454, copy /root/tmp/skasm/run-py-ta466.patch): p0 42/52 (known), p1 53/55
  (fl-rollback-then-extrude-new-feature s4, fl221-two-edges-drag s20: compare with /root/tmp/skasm/run_old.py); p2
  queued on vibex8 (bk4nm8l02, log /root/tmp/skasm/ta466-3.log). Then land run.py alone.
  ue470: n pressed while already normal flips sides (psui owns); re-replay ue470 from main still open.
- 12-08 16:57 RESUME HERE (older).
  QUEUED ab49ba12 (skasm-b454: 75fee672 runner dblclick, 51eae221 offset readout/region, a006f8b0 asm drag with a mate
  dialog open: viewport `click_at` pub, capture when mate open + hover on part, a non-drag press = viewport click, no
  Move edit inside the dialog so Esc rolls back). Replay hud453 confirms: pin turns, Esc restores (s19).
  UNCOMMITTED in skasm-b454: (1) assembly_view ToolDown keeps `mate_field_focus` through a drag (live s13 focus "field"),
  test asserts it; Mac full assembly-ui run in flight (log /root/tmp/skasm/mac-asm3.log; 280 passed before this edit).
  Commit + land when green. (2) tools/ui-parity/run.py live_pointer_from takes a drag step's `at` end (ta466 cause: the
  click after a drag approached from the chain end, toggling tangent arc). It changes 159 takes' approach: validate by
  replaying them (3 slot tickets, vibex8) before landing; compare failures against the old runner. (3) TEMP debug field
  `"dbg"` in part-studio-ui ui_script.rs selection items: REVERT before any commit (kept until the ue470dbg build ran).
  IN FLIGHT vibex8: ue470dbg (trimmed take to s81, log /root/tmp/skasm/ue470dbg.log, out ~/tmp/skasm/uip-ue470dbg):
  read selection item `dbg` at s81 (ours SKETCH_ENTITY owner "Sketch 1", live VERTEX Origin IB; Sketch 1 hidden in both;
  hidden sketches are skipped by scene picks and snaps, so the source is unknown).
  dr463: second callout on Front (0,-5,25) = pin top edge midpoint, where its axis would cross; ours "----". Suspect the
  anchor (dimension_anchor / centermark_point / any_point in drawing_tools.rs ~1468); needs an app-side look.
  asm453-revolute + hud: pin 0.4399 vs live 0.4486 (0.55 deg), open.
- 12-08 15:21 RESUME HERE (older; then the 14:00 block).
  QUEUED 51eae221 from skasm-b454 (folds bbbc4849): + 75fee672de runner dblclick (crates/app ui_script.rs press(): each
  press of a double click in its own update; lead+psui told; sf468b 117/117) + 51eae2216c of468: a face picked by Offset
  reads its Area (menus.rs offset_face_pick, model_picks/sketch_model_readout/sketch_readout) and Offset drops a
  preselected region (apply_preselection, before the empty guard). Mac: scene offset 13, psui offset 7 ok.
  IN FLIGHT: asm453-hud-commit-then-drag: GPUI test a_drag_with_a_new_mates_dialog_open_turns_the_pinned_part
  (uncommitted in skasm-b454 assembly_ui_tests.rs; drag_the_pin with/without dialog). With the dialog the drag starts
  (drag.started) but the pin doesn't turn: check the solve (an empty preview mate in result.prepared?) and the release.
  Mac run bpebfu5x0 -> /root/tmp/skasm/mac-asm.log.
  ue470 (lead 14:5x: 17 takes share the build-up): s26 (11 takes) = live placed NO dimension after a click jump with
  no hovers (later suppress-* takes hover and get 60.0296): asked the lead (decision: retake, not copy). s81 (8 takes):
  live's click at face (0,0,15) after `n` picks the Origin (VERTEX IB), ours a SKETCH_ENTITY: next after asm453. Core's
  diffs: /root/core-scratch/uip/b470.log. My ue470 replay (b8ev3pyoj, capped copies + starts.json) waits on vibex8.
  cd458-fillet-arc-end-drag: live hovers nothing at the fillet's tangent end and the drag moves nothing: REQUESTS 14:37.
  Still open: ta466/dr463 (rerun them with the runner fix), cp465 s60, asm453-revolute 0.55 deg, el466.
- 12-08 14:00 RESUME HERE (newest; replaces the 13:10 block).
  LANDED (main): a5b6bb8855 ARC-CENTRE-ORIGIN + LINE-RCLICK-PLANES (qa VERIFIED); 00761a3ac5.
  QUEUED bbbc4849 from skasm-b454 (folds 135c5c5f/0c665272), 4 commits: own-face pick, Offset reads face, plane
  edge-on no measure, spline handle degenerate (sp466-handle-shorten s34), fillet arrow grab, paste edge rule; Mirror of
  a circle centred on its line (mirror-about-point-refused s14); slot on a clockwise arc (ARC-CENTRE-ORIGIN s38);
  NEW fb38f99fae: a spline keeps its end derivatives when a through point is added/deleted (DEPTH-0252 sp466-point-add
  s26, -point-delete s26, -delete-4 s28; sketch onshape_ux + scene test) + psui tests: a double click on a fillet arc
  leaves nothing selected (plain and real events; SKETCH-FILLET-DIMS s43 does NOT reproduce in them);
  NEW b0fdc9ec20: a text right-clicked on a straight letter stroke has Align view with vertical axis (tx466 row 11).
  Mac: sketch 233+52, scene 396, psui text 33 / menu 45 / fillet-dbl 2 ok. Fails: fix forward from skasm-b454.
  NOT OURS / ASKED: tx466-font-width s22 = scenario defect (live's runner switched the font with no step: only waits
  between s21 and s22); SKETCH-FILLET-DIMS s44 retake asked (REQUESTS 13:50: first Dimension after a fillet placed
  nothing in a slow live session); el466 ellipse drags: live is path-dependent (major-turn x1.90 vs our rim-through-
  pointer x1.74, rim-drag matches within 0.7%): needs live per-move states; ar466-3pt-inference already fixed (b466 old).
  B470: the takes are ~300 steps with 150 s of live waits: the app's 180 s UI-script watchdog kills them (core's fix in
  core-uip, not landed). My copies in vibex8 ~/tmp/skasm/ue470 have waits capped at 400 ms (~64 s). Our Sketch 2
  chip already reads "Face of Extrude 1" (only a deleted creator reads Missing Entity), field ok, title error; the Hole
  rename "M5x0.80 ↧ 12 mm" is core's.
  RUNNING vibex8 (slot queue, in order): b1200 (bu0ekpdwi, then ue470 in the same task), sf468 (bb8o2a825:
  label-dblclick, fillet-then-dims, fillet-status), b1040b (buu4y6bcg: cd458 x3, dd458 x2, asm453 x2: the 7 takes the
  hung b1040 never ran; its Xvfb died with its wrapper, run.py stopped 13:55). Logs /root/tmp/skasm/<name>.log end in
  UIPRDONE; states vibex8 ~/tmp/skasm/uip-<name>/. b1040 scored: 5/10 (rest above / fixed in bbbc4849).
  OPEN: cp465 s60 (capture asked), sf468 s44 (retake asked), dr454 hole-table + hover-over-a s54 (captures asked),
  el466 (needs live data), ASM-453 revolute 0.55 deg (b1040b), ta466/dr463 (b1200 on a fresh build; if they fail,
  probe the app), B470 rows (ue470).
  Mac tests: skasm-mac worktree, copy changed files, NOSHAPE_RB_HOST=ymini2 rb.sh; grep -v noshape-kernel@ first (kernel
  warnings flood). Scripts /root/skasm-scratch/bin (uipr3.sh), /root/tmp/skasm/mac-*.sh. Read narrow.

## Moved from the handoff 12-09 16:23
- 12-09 14:33 RESUME HERE (newest). FIRST (lead order): c30d917d FAILED in the land queue at 14:05 (tests, batch of 1):
  part-studio-ui `part_studio::sketch::ui_tests::a_double_click_on_a_fillet_arc_leaves_nothing_selected_with_real_events`
  (sketch_ui_tests.rs:13018; 1078 pass, 1 fail). e8c78dc1 folds it (CHECKING since 14:05), likely fails the same way.
  Fix forward in skasm-drag: read the test (and its sibling at :12993), likely 8ac1711533's fillet R label on the arc's
  end / dimension-click change catching the double click. Run `cargo test -p noshape-part-studio-ui --lib
  a_double_click_on_a_fillet_arc` on vibex9 (NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh), then the whole psui lib, then
  land.sh from skasm-drag, report the QUEUED sha to the lead.
  UNCOMMITTED in skasm-drag (tested: scene lib all pass, sketch onshape_ux new test passes, psui check clean; the
  psui sketch lib run was in flight): circle radius by a model edge TANGENT to it (apply_external_snap + link_edge_snap,
  test a_circles_rim_clicked_near_a_model_edge_is_tangent_to_it); extend reaching a line selects it (te150 s45 test
  updated); Trim keeps its selection on a glyph (`on_glyph` set by the host before pointer_move); tests
  trimming_both_arms_of_a_cross_leaves_one_coincident_at_the_corner (sketch) and
  a_slow_trim_drag_through_two_arms_of_a_cross_leaves_one_coincident (scene) both pass (dep6's trim diff was a build
  from before 8ac1711533); new GPU UI test a_line_tools_click_on_a_lit_glyph_selects_it_and_starts_no_line (live2
  glyph-click-line-tool-1209), not yet run: run it, fix if red. TICKETS has dep5/dep6 + live2 14:30 paragraphs.
  Commit all of it with or after the fix. dep2 (dr443) 7/7 match. ue470 replay (skasm-ue470 unit, log
  /root/tmp/skasm/ue470.log) still waits for vibex9's slot. Next replay takes: /root/tmp/skasm/next-replay.txt
  (cd458-arc-end-hover for qa, sk553 x5, sk550-trim-hover-selected).
- 12-09 12:50 RESUME HERE (older).
  - QUEUED e8c78dc1 from skasm-drag (folds c30d917d + 766e16a7a0 B547 offset: a click on the face under a pending
    offset places it). Mac: psui offset 7/7, scene, clippy clean. If it fails: fix forward in skasm-drag.
  - skasm-drag UNCOMMITTED: docs/TICKETS.md DEPTH-2234 "replay dep5 (B550)" paragraph; ride it with the next code commit.
  - dep5 B550 15/20 read: artefacts (trim-b-top glyph click; trim-wide-drag / trim-hover-selected burst moves);
    extend-(wide-)to-circle second HORIZONTAL: REQUESTS "skasm 12-09 12:45". B547 trim-hover-selected: REQUESTS
    "skasm 12-09 12:19". No code change until live answers.
  - Units skasm-deprun (dep2 dr443) and skasm-deprun6 (dep6 B553) still wait on vibex9's slot; logs /root/tmp/skasm/depN.log.
  - After e8c78dc1 lands: rerun sk537-tangent-arc-end-drag, cd458-fillet-arc-end-drag. Then delete skasm-b454's
    untracked sk537/sk542/sk547 take copies by exact name (after dep2/dep6 finish).
  - LEAD ORDER 12-09 12:50: 1. P1 UE470-SKETCH-CLICK-PICKS-RIGHT-PLANE rescore vs live retakes (d8815952/9681249266),
    fix; 2. sp466-handle-shorten s34 + cp465-paste-constraints s60; 3. DEPTH-2234 leftovers; then DRW441 drawing rows.
  - 12:53 state: ONE replay unit covers all of it: systemd skasm-ue470 (/root/tmp/skasm/ue470run.sh: waits for
    skasm-deprun6, then rb.sh vibex9 slot from skasm-drag; list in /root/tmp/skasm/ue470.sh: the 9 ue470 part-a takes,
    sp466-handle-shorten, cp465-paste-constraints, cd458-fillet-arc-end-drag, cd458-rect-corner-origin,
    sk537-tangent-arc-end-drag, dr441 dim-two-views/export-dxf/export-empty-drawing/insert-above-below/insert-diagonal/
    insert-esc-before-place/view-delete-parent). Log /root/tmp/skasm/ue470.log; outputs vibex9 ~/tmp/skasm/uip-ue470/.
    qa's own qa-v-ue470d/e units rescore all 28 ue470 too (/root/qa-scratch/suites/uipv-ue470d-1209.out).
  - Notes: sp466 s33/s34 fix b56c197173 and cp465 s60 fix 5106cbabfa landed AFTER the failing green f1c68b69: likely
    match now. DRW441 (qa run-0750 on 12-07): 7 of 13 matched; tab-name diffs ("Drawing 2") are take artefacts; the
    "Change to version…" drawing tab row exists now; dim-two-views s6: smart_click already ignores another view's
    pick, but if smart_pick finds nothing the click places (check the replay); view-delete-parent s3: live's rclick on
    the view landed on an edge (EDGE), ours VIEW: target resolution.
  - NEXT on resume: when /root/tmp/skasm/ue470.log ends "EXIT" (a local waiter watched it; it dies with the session),
    read its diffs (st5.py-style, outputs scp'd from vibex9 ~/tmp/skasm/uip-ue470/), fix in skasm-drag with tests
    (Mac via skasm-mac), commit with the uncommitted TICKETS dep5 paragraph, land.sh. view-delete-parent: our {"view"}
    target clicks the view box's centre (drawing_ui_state.rs ~45); live's landed on an edge at px (727,693).
  - vibex9's slot was held by a mistaken qa hold until ~12:50 (lead released it); vibex8 down.
- 12-09 12:10 RESUME HERE (older).
  - QUEUED c30d917d from skasm-drag: 4b2c057e75 (Perpendicular turns the later drawn) + 9b3ce257ab: drag holds the
    other points of a small undimensioned line/arc/circle group, releasing latest id first, Equal-only last
    (Sketch::hold_order in drag_hold.rs, hold_latest_first + SolveOptions::least_change polish in solver.rs); fillet R
    label stored on the arc's upper end, its box via dim_edit.at (gt479 pixel diff: 20 px label centred on T);
    dimension click clears curve selection; labels_inert() with a drawing tool; tests for B546 a-d, sk537 tangent arc,
    B553 slow drag-trim/delete, B555 box select. Mac (skasm-mac worktree, /root/tmp/skasm/mac-drag2.sh): sketch 287,
    scene 406, clippy green; vibex9 UI tests 57 ok. If the land fails: fix forward in skasm-drag.
  - B544, B553/b, B556 box select: = live after this land (probe notes in TICKETS DEPTH-2234).
  - REPLAYS (vibex9 slot, qa uishards held it from 07:17): dep1 22/28 (own-start fixed on main; tangent-arc + fillet
    fixed in c30d917d; drw431/dr454 already ticketed), dep3 sk542 11/11. Waiting: skasm-deprun (dep2 dr443),
    -deprun4 (B547), -deprun5 (B550), -deprun6 (B553). Logs /root/tmp/skasm/depN.log end in EXIT. sh455 retakes
    already match in dep1: no dep7 needed. NEXT: read each as it ends, ticket/fix diffs; rerun dep1's sk537-tangent and
    cd458-fillet after c30d917d lands. Then delete skasm-b454's untracked sk537/sk542 copies by exact name.
- 12-09 11:03 RESUME HERE (older).
  - IN FLIGHT, worktree skasm-drag (rebased on main 11:0x, untracked take copies removed: B547/B550 are on main):
    UNCOMMITTED fix in crates/scene/src/sketch_mode.rs place_second_line: Parallel/Perpendicular on two lines both
    free to turn turns the LATER DRAWN one whatever the pick order (`later_first`; live sk546-drag-perpendicular-end
    vs sk544-perpendicular-tool-sticky) + test `perpendicular_on_two_free_lines_turns_the_later_drawn`. Scene lib
    tests + clippy running on vibex9 as unit skasm-scene (log /root/tmp/skasm/x9-scene.log, ends EXIT n). If green:
    commit "skasm: Perpendicular on two free lines turns the later drawn, in either pick order (live sk546-...)" and
    land.sh. If an older test breaks, check whether its live take had the older line picked second.
  - B546 DRAG DIFFS (unit probe, zz_probe_b546 reverted; output /root/tmp/skasm/x9-p546.log) still to fix:
    (a) perp drag B's end (B drawn later): live B TRANSLATES whole, A stays; ours B's start stays and A turns;
    (b) parallel drag A's end (25,8)->(25,14): live A turns about its start, B turns about ITS START (end by least
    change, B 4.66,16.99-23.17,25.42); ours B shifts/turns about its middle; (c) Equal (B then A, A Horizontal),
    drag A's end along A to 28: live A slides whole keeping its length, B unchanged; ours A stretches and B grows;
    (d) line end Coincident on a circle dragged off the rim: live circle grows about a FIXED centre (r5.61); ours the
    centre shifts 0.3 mm (r5.30). Match: tangent, concentric, equal circles, midpoint follower, chain body. Drag
    solve: crates/sketch/src/solver.rs ~2349 (keep_far in drag_hold.rs). Theme: live keeps the undragged neighbour
    and a circle's centre put; (b) is the exception (the later-drawn B gives way).
  - B544 by probe/code: Horizontal 2 points, Coincident presel, Parallel, Equal (bigger changes), Tangent = live;
    dimension tool stays active, click elsewhere drops a typed value: existing tests. Horizontal on a circle ignored:
    not probed yet.
  - NEXT after that (lead 11:0x): B553 + B553b (ffa5dba0ee, docs/parity/sketch-dim-extend-dragtrim-depth-live-1209.json):
    unit-probe: held slow Trim drag trims every crossed piece (also at fit zoom), ONE UNDO PER PIECE (check
    trimmed_pieces); Extend = two clicks (line end, then target) + COINCIDENT, single clicks/drags nothing;
    dimensions: hover lights, click selects, Delete removes only the dimension (or only a glyph's constraint), text
    drag moves it. Fix what differs, a test each.
  - Drag-trim RULING (lead 10:4x): keep behaviours.md:54574 (drag trims each crossed piece); B550's no-op drag was a
    recording problem.
  - REPLAYS queued on vibex9 slot (systemd units, logs /root/tmp/skasm/depN.log end "EXIT n"): skasm-deprun (dep1
    DEPTH-SKETCH+sk537, then dep2 dr443), skasm-deprun3 (dep3 sk542), skasm-deprun4 (dep4 B547, from skasm-drag),
    skasm-deprun5 (dep5 B550, 20 takes). Lead nudges ~12:30. B547 6 claims and B550 trim/split = live by unit probe
    (TICKETS 55663d574a); file replay diffs in TICKETS rows DEPTH-2234/-1429.
  - DONE: 4066a45f landed 3283cf3e6e; e5cce65c landed 181a28bc3f, skasm-runpy removed; sh455 retake asked (REQUESTS
    skasm 12-09 10:33). Probe scripts: /root/tmp/skasm/x9-p5NN.sh + pNNNrun.sh (rb.sh on vibex9 as systemd units:
    background Bash dies with the session). Leftover: skasm-b454 untracked sk537/sk542 copies (b537/b542-files.txt),
    delete by exact name after dep1/dep3 run.
- 12-09 08:58 RESUME HERE (older).
  - NEXT (lead 12-09 08:5x): (1) B547 replays (live2 queued them; take files from live's branch / docs/parity); (2) read
    the dep1/dep2/dep3 replay results below and fix what still differs; (3) DEPTH-SKETCH rows in TICKETS (grep
    "DEPTH-.*(skasm)"): update each with the replay's verdict; sh455-line s21 and sh455-origin-vertical s11 are LIVE
    TAKE ARTEFACTS (redo turns true at a shot with no step: the take's cut probe steps), write that in their row and ask
    live for a retake; (4) P2 DRAWING-UI-RARE-SIGSEGV stays PARKED (row below).
  - LANDED 3d017ac3 as 3337dcb404 (SKT-CPARC-END-ON-ORIGIN + stack). e5cce65c (skasm-runpy, ta466 run.py): check it landed,
    then remove worktree skasm-runpy (exact name). skasm-b454 is free (its stack landed) but holds untracked take copies
    for the replays: tests/ui-parity/{,live/}sk537-*.json and sk542-*.json (lists ~/tmp/skasm/b537-files.txt,
    b542-files.txt): delete them by exact name from those lists once the replays ran (never commit them there).
  - QUEUED 4066a45f from worktree skasm-drag (alone): B537 sk537-end-onto-own-start: a drop that merges points and then
    fails the solve retries with allow_collapse, the merge target held (light = all other points): an H+V L closed on
    its start collapses onto it, no error. Test drops_onto_curves_points_and_an_own_start_as_live (rim, centre, midpoint,
    own start). Mac scene 399/399 + clippy clean. If it fails: fix forward in skasm-drag.
  - B537 (live fd9e7e0982, on main?) Mac unit probes at 0.1 mm/px: rim drop Coincident on the rim, centre drop merged, line
    middle Midpoint, Fixed start immovable, two selected lines drag together: all = live. Only own-start differed (fixed).
  - B542 (live snapshot 739b8e4abb, docs/parity/sketch-inference-depth-live-1209.json) Mac unit probes at live's
    0.178 mm/px: near-H/near-V snap, Shift off, chain perpendicular (Vertical) / oblique (none), Origin, onto a line end,
    no level snap to another point, circle centre on a midpoint (Midpoint), line from a circle centre, end on a rim (no
    Tangent): 11/11 = live, no change. sk542-rect-corner-on-line-end not compared (live's r drew its last-used Center
    point rectangle: a session artefact).
  - DEPTH-SKETCH probes: cd458-line-end-onto-end already = live on main (the end lands on the vertical's extension at
    (30,0), point-on-line Coincident). cd458-fillet-arc-end-drag: live's R5 label covers the arc's top end, so the press
    drags the label (ours drags the arc): a label-placement question, check in the replay. te455-extend-drag,
    hs442-presel-trim: need the replay's compare (which selection field).
  - REPLAYS RUNNING (vibex9 slot, systemd units so a session end can't kill them): skasm-deprun = dep1 (16 DEPTH-SKETCH
    takes + 12 sk537) then dep2 (7 dr443); skasm-deprun3 = dep3 (11 sk542). Logs /root/tmp/skasm/dep{1,2,3}.log end in
    "<name>: match/…" lines, a "score" line and EXIT; outputs on vibex9 ~/tmp/skasm/uip-dep{1,2,3}. Scripts dep1.sh,
    dep2.sh, dep3.sh, deprun.sh, deprun3.sh (pattern of ta466-p2b.sh). vibex8 is down; vibex9's slot waits 1-2 h (a
    background Bash run dies at 2 h: use systemd-run -E HOME=/root -E PATH=$PATH).
  - Mac unit probes: write a zz_probe test in skasm-drag's sketch_mode.rs, copy the file into skasm-mac (checked out at
    the same sha), run ~/tmp/skasm/mac-probe*.sh via `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat …)"`,
    then `git checkout` the file in both trees. ~/tmp/skasm/takeview.py <take> [lo hi] prints a live take's state changes.
  - P2 DRAWING-UI-RARE-SIGSEGV (PARKED by the lead 12-09): SIGSEGV in BRepLib_MakeEdge2d::Init, the plane's vptr 0, ~1 in
    2500-7000 Mac runs of drawing_ui_tests::a_box_ / a_bom_border / a_cached_sheet (3 test threads); needs 2 tests at
    once sharing one cached SourceModel (views.rs RECENT_SOURCES). Ruled out: HLR on a copy, mesh_mutex, refcount
    underflow (1000 pins), serialised project_hlr; Guard Malloc 0/1114 (too slow). Side find: OCCT Contap_HContTool.cxx
    file statics uinf/vinf/usup/vsup race (thread_local patch later). Mac scripts in /root/tmp/skasm: mac-gm.sh,
    mac-ser.sh, mac-bis.sh, mac-pin.sh, mac-lk.sh, mac-ips3.sh.
- 12-08 21:29 RESUME HERE (older).
  1. LAND P0s (6)(7a)(8): code uncommitted in skasm-b454 (on 2fb6a1b9, the queued stack; run.py's ta466 change is
     also uncommitted there: keep it OUT of this commit, land it alone later from /root/tmp/skasm/run-py-ta466.patch).
     Mac T1s + AGENT_API regen running (bzrii4ico, log /root/tmp/skasm/mac-p0b.log; the regenerated file is fetched to
     /root/tmp/skasm/AGENT_API.md: copy it to docs/AGENT_API.md before committing). All green -> commit "skasm: ..."
     (files: crates/scene/src/sketch_mode.rs, crates/ops/src/{refs.rs,registry.rs,ops/sketch.rs,ops/render.rs,
     ops/camera.rs,ops/feature.rs}, crates/ops/tests/e2e.rs, docs/TICKETS.md (lead 12-08 20:5x section),
     docs/AGENT_API.md) and land.sh. Clippy may flag the new code; zero warnings.
     (6) text: a second click's inferred Vertical/Horizontal/Coincident goes to the box's far corner (the text's width
     from the click). Live keeps it (scene test a_text_corner_inferred_vertical_to_a_point_stays_vertical); it's now
     dropped only when the sketch solved before and can't with it. e2e a_text_box_takes_no_alignment_its_corner_is_not_on.
     (7a) lead: live's Fix stays (line held, ends free). sketch_constrain takes entities "all" and with_ends.
     e2e fix_takes_a_whole_sketch_or_lines_with_their_ends_in_one_call. Live asked (REQUESTS skasm 12-08 21:21,
     dxf-fix-1208) what Insert DXF leaves in a sketch: match its answer next.
     (8) refs::parse takes parts, planes, sketches, mate connectors by name (registry part_names gathers the display's
     planes/sketches/connectors; PART_GROUPS + render, view); render/camera normal_to use it; errors use
     refs::REFERENCE_FORMS. e2e views_and_split_take_planes_and_sketches_by_name (Split part by "Right", faces by a
     sketch name). 21:3x Mac rerun (/root/tmp/skasm/mac-p0b.log): all green (scene text 17/17, coverage 12/12,
     AGENT_API fetched) EXCEPT e2e views_and_split_take_planes_and_sketches_by_name panics at e2e.rs:1618 (read
     its message in the log; fix, rerun that one, then land).
  2. P0 SIGTRAP (TICKETS DRAWING-HLR-SIGTRAP, open): ymini2 reproduces 2/291 loops of drawing_ui_tests::a_box_* +
     a_bom_border + a_cached_sheet at 3 threads (/root/tmp/skasm/mac-trap3.sh on skasm-mac, a596130735). Both crashes are an
     xzone malloc trap (heap corrupted earlier) in Standard::Allocate under HLRBRep_InternalAlgo::Update of a rayon
     compute_view. The part is a plain block, so the ProcessEdges/UpdateVertex vertex race (real in code, curved
     shapes only) is NOT it; that copy patch (/root/tmp/skasm/hlr-copy.patch) is parked, and its test passed without
     it. NEXT: /root/tmp/skasm/mac-gm.sh (the trio under DYLD_INSERT_LIBRARIES=libgmalloc, 150 loops, prints the
     faulting thread) via `NOSHAPE_RB_HOST=ymini2 rb.sh` from skasm-mac. Cap the run (one slot ticket). Lead was told.
  3. UE470-SKETCH-CLICK-PICKS-RIGHT-PLANE (qa P1): qa scored old takes (clicks at x=0 on the edge-on Right plane);
     live retook them 18:54 (9681249266, x=15). Ask qa to rescore on the new takes; then look at what is left.
  4. Queue: 2fb6a1b9 (sp466, dr463, cp465 row) queued; tell qa after it lands (of468 x2, cp465, sp466, dr463
     match; dr463 s23 is a 70 s live stall). ta466 p2 replay bjry4xg7q waits on vibex8's slot (log
     /root/tmp/skasm/ta466-p2.log); p1's two failures are older ones (fl-rollback s4, fl221 s20).
  5. Live answers to check against ours: ac476 (arc ended on the Origin: no COINCIDENT; (3) HORIZONTAL at y=0
     crossing); dr454 hole table (panel stays open after the origin pick; nothing placed until ✓). cd458 waits on
     REQUESTS 12-08 19:24. el466, asm453-revolute parked.

## 12-09 19:3x block (moved 12-09 21:1x)
- 12-09 19:3x RESUME HERE (newest; older blocks in archive/skasm.md).
  - QUEUED bc0c3778 (P0 Windows CI, lead 18:4x): cli tool_list 40002 > 40000 after my 174cc30c93. The compact tool list
    leaves out `doc` / `tab` unless required, field notes cut at 80 chars, test limit 38_000; Linux 37733 (worktree
    skasm-occt). If it fails: fix forward there.
  - QUEUED 7b8ed085 (was cb51802c46: DRW441 Insert view's parent = EDGE + seed on the 4 fillet takes; 4434 landed as
    c0c58b5bbe).
  - NOT QUEUED: c5d03681db in skasm-seed (bulk seed, 1051 takes). Lead 18:4x: the cut-off is 12-04 ~12:00 to 12-09 18:04
    (live2 set the account back to off; B571+ takes carry show_constraints false themselves). Before land.sh: rebase and
    check no sketch take recorded before 18:04 landed since 8358c91236 without the seed. Land after seedrun chunk 0 looks
    sane; flip list after all 4 chunks (systemd skasm-seedrun, log ~/tmp/skasm/seedrun.log, anchored ^PARTDONE/^EXIT).
  - IN FLIGHT on vibex9's slot (queue 4+ deep behind qa's :478 job): skasm-rp7 (ue470 x2 + dep7, rp7.log), skasm-rp8
    (dr463-balloon-second-pick, sp466-handle-shorten, cp465-paste-constraints: fixed this morning by 2b60a1d831,
    b56c197173, 5106cbabfa; their TICKETS rows are 12-08 and unverified), skasm-rp9 (12 fixed-to-verify takes:
    om204 x2, us201, tf203 x2, tr171, sketch-vb-place-cparc (8a15b52ff5), sf468 x2 (79cd26a932), ac476 x3). Logs
    ~/tmp/skasm/rp{7,8,9}.log: `grep -E "^[a-z0-9-]+: |^score"`. Close the rows that match.
  - SIGSEGV FIRST (lead 18:4x), before the glyph layout. DRAWING-UI-RARE-SIGSEGV facts 12-09 18:4x:
    - The BRepLib::Plane eager init is already on main (occt_statics_ready). Trap run (~/tmp/skasm/mac-trap.sh +
      trap-edit.py: thePlane replaced by a TrapPlane whose destructor prints a backtrace): 2 SIGSEGVs in 1222 runs,
      NO "PLANE FREED". The plane is never released by its refcount, so its block is freed raw or overwritten: a
      double free of a stale pointer, or a use-after-free write. The old .ips had fault 0xc8 (vtable 0) and
      0x86c9e08266ddea72 (a macOS free-list pointer): the plane's block went through the free list.
    - trap2 on ymini (log ~/tmp/skasm/mac-trap2.log): 2 more SIGSEGVs in ~5200 runs; my SIGSEGV handler printed
      nothing (another handler wins: install it after the kernel's on_crash). Running and skasm-macasan on ymini2 after skasm-mactrap (ASan runtime via
      DYLD_INSERT_LIBRARIES on the plain test binary: reports a double free with alloc/free stacks; log
      ~/tmp/skasm/mac-asan.log). ReportCrash is throttled (no new .ips).
    - Known race (fix candidate, not yet the proven cause): HLRTopoBRep_DSFiller::ProcessEdges calls
      B.UpdateVertex(VF, ..., newE) on the INPUT shape's vertices; a sheet's views run HLR on one shared shape at once
      (and exact_chunked's `around` bodies are other chunks' own). ~/tmp/skasm/hlr-copy.patch (topology copy per
      view) cut the rate ~6x on 12-08 but didn't end it.
  - GLYPHS (after the SIGSEGV): live2's answer live/skasm/fillet-glyphs-1209/index.md (B571 takes gl571-*): an end's
    1-icon COINCIDENT tile 17.5 px up-left (2 icons 22.5, 3 icons 27), 20 px icons at a 22 px pitch, line strips 20 px
    below / right of the midpoint, tangents in the lines' strips, each constraint drawn once, hit = icon + 5 px
    square, nearest centre wins, glyph beats a point within its 7 px reach; the old corner keeps a tile. Lead: live2 is
    capturing every constraint type; implement our layout from that when it lands. Then un-park
    ~/tmp/skasm/glyph-end-test-full.patch.
  - extend-to-circle-refs follow-up: REQUESTS 17:38 unanswered.
  - HOSTS: vibex8 gone. Replays vibex9 via slot; crate tests via rb.sh (vibex9 unslotted, or ymini2 / ymini through
    worktree skasm-mac, detached to the change's HEAD).

## Moved from the handoff 2026-12-10 23:18 (12-10 20:40 and older)
- 12-10 20:40 RESUME HERE (newest; the block below holds where this doesn't say).
  - QUEUED 394ab6c3 (skasm-mac, with c963ae27): cg573-stack s79 Equal fix: a line held only in direction (Parallel,
    Perpendicular) is still stretched from its start (place_second_line `holds`); test
    equal_shortens_a_line_held_only_in_direction_from_its_start (live's numbers). Mac sketch_mode 380 pass.
  - REQUESTS MODEL-EDGE-WAKE-PASS (20:37) for the parked hover-face diff (edge wake on a single pass, reach).
- 12-10 20:36 (older; the 17:57 block below holds where this doesn't say).
  - QUEUED c963ae27 (skasm-mac, folds 907b3c10): fixes 1-3 (sk547 s25 Line start midpoint POINT with the line; sk547
    s37 Trim drops a selection only when the pointer comes onto a curve; es564 s43 region pick drops a dimension). The
    walk (f5ec7353) is on main. Mac sketch_mode 379 pass.
  - Walked replay of the c963 tree + hover-face (vibe2 ~/tmp/skasm/rp2t, 20:0x): sk547, es564, hs442-presel-trim,
    hover-dimension, cn163-sym-lines MATCH; cg573-stack s79 (x 3.5797 live / 6.4071 ours); hover-face s6; construction s27.
  - hover-face s6 UNCOMMITTED in skasm-mac (also ~/tmp/skasm/sm-face.diff): square_to_woken_level_edge never fires in the
    app: the walk crosses the model edge in ONE move (snap-trace step 5: OnCurve 1 px off, next move none), so the 60 ms
    EDGE_WAKE_REST never passes and woken_edge stays None. Live gives PERPENDICULAR: either live wakes on a pass or its
    edge reach is wider (2 moves). Needs live's edge reach/rest on a walked pass; parked (don't land the rewrite as is).
  - construction s27 CAUSE: ours' press at (10,10) (both lines + Front plane selected) lands in a constraint glyph tile of
    line JFB (traced: DragState::Glyph constraint 3) and the glyph release drops the entity selection; live's click hits
    the line. Line glyph rows sit off a slanted iso line along screen x (sketch.rs `line_side` branch, -10 - 11(n-1) +
    22k): a 2-glyph row reaches the line. REQUESTS GLYPH-ROW-ISO-SELECTED (20:34) asks live2 for the tile rects.
  - hover-spline s18: REQUESTS SPLINE-HORIZONTAL-PAIRS (19:31). n-yarrow-empty already matched.
  - Next: cg573-stack s79; the two REQUESTS answers; replays: `ssh vibe2 'bash ~/tmp/skasm/rp2t.sh'` (T= inside), build
    `NOSHAPE_RB_HOST=vibe2 tools/tiers/rb.sh cargo build -p noshape` from skasm-mac (TOUCH edited files first: rb.sh
    kept old mtimes once and the build was a no-op).
- 12-10 17:57 (older; the 19:25 block above wins where they differ).
  - QUEUED 6437a5cf (skasm-mac): ue470 fix (closing level onto the start's model edge stays HORIZONTAL) + tr171 fix
    (the Transform square takes a press anywhere on it + 3 px: ours missed live's press by 1.3 px; the triad sits on the
    line's start, so (15,16) is by the square, not the Y arrow). Mac: noshape-sketch + part-studio-ui full green.
    tr171 replays (vibe2): default-yarrow-empty, n-yarrow-empty, arrow-click, ring x3 match; jsdrag x5 differ s28
    (no drag step in their scripts: untouched). qa re-arms 28 ue470 takes (qa-v-ue470g1-g4) when this tip is green.
  - QUEUED f5ec7353 (skasm-repin): the walk (replays walk the pointer in 10 px steps for takes of live's 12-08.10 recorder)
    + SCORE paragraph. A/B 20/20: PASS sketch x4 (sk550-trim-wide-drag, cp465p-as-is/-hover-1500-900/-hover-963-300);
    ec499-line failed once, 4/4 reruns match (flaky). Lead, psui, qa told.
  - IN skasm-mac, uncommitted (Mac tests started 17:50, ~/tmp/skasm/mac-cq.log): construction_shown's q-from-selection rule
    also needs no model pick (live sketch-hover-construction-states s20: a click adding the Front plane turns Construction
    off; ours stayed lit). Test in construction_mode_as_live. Commit + land.sh from skasm-mac if green.
  - psui's 4 inference takes (with the walk, repin build, ~/tmp/skasm/inf4 on vibe2): hover-dimension MATCH;
    hover-construction s20 (the fix above); hover-spline s18: live's 2nd spline's last point y 3.425 for a click at y 0,
    ours 0 (odd live; look later); hover-face s6: live PERPENDICULAR / ours HORIZONTAL: line (3.65,4.69)->(13.5,4.69) on
    the block's top face; ours' click 1 snaps OnCurve to a model edge (trace step 5 "model snap edge over AlignVertical"),
    step 6 Horizontal. Live picks perpendicular to that edge. Next after sk547.
  - sk547 (traces vibe2 ~/tmp/skasm/sk547t walk, ~/tmp/skasm/sk547n no walk): live makes NO line from the Line clicks
    (15,3),(15,15) and its 1st Escape leaves the tool (no chain): ours-before alike (no inference during the moves). With the
    walk the 2nd click's path wakes the line's Midpoint, the click lands AlignVertical with it, and ours makes a POINT at
    the midpoint + MIDPOINT. Why neither makes a line is open: reproduce in a scene test (line (5.16,5.07)-(25.06,5.07),
    Line tool, hover path then clicks).
  - es564: with the walk it differs at s47 (A/B run: s43): timing-like; trace after sk547.
  - live2's sketch gap takes (83e0a9e6 text bold/italic/flip + used-line menu; ac2435eea3 face-edge menu rows,
    hide-part, background normal-confirm, line-menu planes-section, used-edge hide-revolve): replay once on main; check
    ours leaves the sketch after Extrude... + Escape.
  - Scratch: vibe2 ~/agents/skasm-glyph/target removed (landed). skasm-mac target on vibe2 holds a traced build (trace
    lines were scratch only, not committed).
- 12-10 14:20 RESUME HERE (newest; the 13:xx block below still holds).
  - Walk A/B (units skasm-walk9 / skasm-walk2 running; local wait was on "^EXIT" in both walk logs): 13:48 chunks 0 1 3 5
    done. PASS flips (sketch): sk550-trim-wide-drag, cp465p-as-is, cp465p-hover-963-300; FAIL flips: none. Still failing
    but changed: sk547-trim-hover-selected (s37 -> s25), es564-dim-click-empty (s47 -> s43, 47 -> 53/57). When both logs
    have EXIT: `python3 ~/tmp/skasm/flips.py ~/tmp/skasm/walk-vibe2.log ~/tmp/skasm/walk-vibex9.log`, report flips per area
    to the lead, one line each to psui and qa (ids from roster), look at sk547/es564, then land 20e0810e20 from skasm-repin
    (git checkout the sk28/sk36 take files unless a66d83b8 landed them; rm tools/ui-parity/run_main.py) with the PASS
    flips in SCORE. Then ue470 + tr171-default-yarrow-empty traces alone (one slot ticket).
  - NEXT after the A/B (lead 12-10 14:0x): sketch coverage vs live's universe is 116/156 (74.4 %, live2 2f11b832).
    Gap list: live/coverage/universe-gaps-1210.md (40 items). For each: does ours have the item at all? Missing = product
    gaps to build; the rest only need live2 recordings. Take the missing ones, most-used first.
- 12-10 13:16 RESUME HERE (newest; the blocks below still hold where this doesn't say).
  - QUEUED 463dda62 = ae95c59f7d seed (no flips chunks 0-3; not run at lane ends: us172-drag-body, un414-inch-sketch-dim-new,
    us162-q-mode, ue470-width-80, us189-q-twice: rerun alone).
  - QUEUED stack f83ede92 (skasm-mirror): 904939b4 arc MIRROR; 57e1f2ed text box lines 3+ picked: no measure (psui's
    text23-box-select; ours box 64.884 wide vs live 64.949: font advance widths, open); f83ede92 cn163 mirror_second_line
    slides by the MIDPOINT, length kept (live batch-1210b a/b/c exact; 11-18's API line went by its start).
  - Walk A/B: ~/tmp/skasm/flips.py walk-vibe2.log walk-vibex9.log (flips per area). Chunks 0-1: PASS sk550-trim-wide-drag;
    sk547-trim-hover-selected fails earlier (s25: ours-after adds a "point" on the (15,3)->(15,15) clicks; live and
    ours-before make nothing there; tool null in both states): look before landing 20e0810e20.
  - qa TRANSFORM-FOCUS-AFTER-DRAG: GPUI test a_transform_arrow_drag_stays_pending_through_an_empty_click_and_applies_on_the_check
    (uncommitted, skasm-mac) PASSES: drag pending through the empty click, ✓ applies. The replay differs: trace tr171-default-
    yarrow-empty after the A/B (with ue470).
- 12-10 10:29 RESUME HERE (newest; the 08:12 block below still holds where this doesn't say).
  - QUEUED 904939b4 (skasm-mirror): cc192 arc MIRROR = circle mirrored (equations Arc/Arc under hints.lines_only falls to
    the circular arm), mirror_lines_only moves the second arc onto the mirrored circle with its ends kept at their angles
    (live b601: ends (24.7162, 0.184)/(5.0232, 0.184) exactly); scene + ops mirror take arcs too; sketch + ops tests.
  - Lead's order: walk A/B flips per area (psui + qa lines) -> seed chunk 0 -> land ae95c59f7d -> ue470 trace alone.
    10:18 both A/B hosts' slots were held (vibex9 qa uishards since 08:35, vibe2 bool gate since 07:21); lead told.
    1/20 A/B tickets done (before 0: 31/54). skasm-r9h (chunk 0) queued on vibex9.
- 12-10 08:12 RESUME HERE (newest; supersedes the 01:33 block; the 23:58 block below still holds where this doesn't say).
  - LANDED a6033ac1 stack as 00982bf8 (Symmetric, s29, ue470 psui test, sk575, glyphs). 67c9dc25 (rim TANGENT within
    INFERENCE_PX 7.5 px of the touch point; live b590, rim592) FAILED on a rebase conflict; rebased clean, QUEUED 9343dc89.
    QUEUED a2a818c4 (skasm-repin): sketch-mirror-preselected-batch re-pinned to live2's 12-10 re-run (no TANGENT at s16).
    sketch-trim-drag keeps its 11-19 pin (only live's view scale moved).
  - 10 px path walk (lead 12-10: I own it; psui's NOSHAPE_UI_WALK copy dropped): 20e0810e20 in skasm-repin (run.py sets
    NOSHAPE_UI_PATH_STEP_PX=10 for takes whose app.recorder has live2 >= 2026-12-08.10; ui_script walks the approach
    in max(3, ceil(d/10)) moves, as live2's recorder). NOT landed. Lead's conditions: (1) A/B all walk takes (536 + new
    sk28/sk36 = 538, ~/tmp/skasm/walkc0-9.txt) before/after, flips per area (scenario "area"); (2) one line each to psui
    and qa with their flips; (3) flips to fail looked at before land, flips to pass into SCORE with the land. Then the
    sk28/sk36 re-pins (live2 queued a66d83b8 + 2a7ca76c7e).
    A/B units: skasm-walk9 (vibex9, chunks 0 2 4 6 8, log ~/tmp/skasm/walk-vibex9.log) and skasm-walk2 (vibe2, 1 3 5 7 9,
    walk-vibe2.log). One binary per host; before = tools/ui-parity/run_main.py (UNTRACKED copy of main's run.py in
    skasm-repin), after = run.py. Remote outputs ~/tmp/skasm/walk/out-K-MODE. Lines "before K name: ..." / "after K ...".
    skasm-repin's working tree ALSO holds live2's new sk28 + sk36 takes uncommitted: before land.sh, `git checkout` those
    two files and delete run_main.py; don't edit skasm-repin while the A/B runs (rb.sh syncs it each ticket).
  - Seed check (ae95c59f7d, skasm-seed): chunks 1-3 no flips ("not run" lane ends: us172-drag-body, un414-inch-sketch-dim-
    new, us162-q-mode: rerun alone). Chunk 0 failed twice (disk guard ate the binary; then qa's orphaned Xvfb :471-473 on
    vibex9, lead told). Seed displays now :481-483. Rerun unit skasm-r9h -> ~/tmp/skasm/s0c.log ("EXIT"). Then land
    ae95c59f7d from skasm-seed with the flip list to the lead.
  - r9b replay (vibex9, glyph build): 9/15. Match: cg573 place-points/-curves/lines-z4, cc206, cn163 points/line-first/
    circles, cc153, us201. Differ: cg573-stack s79 (geometry), cn163-sym-lines s54 (x 22.99 live / 26.11 ours),
    cc192-symmetric-arcs s58 (arc end y 0.184 / 0), ue470 x3 s101-102 (ours lacks HORIZONTAL on the closing line; same
    geometry; the psui test passes with and without 400 ms hovers: uncommitted variant in skasm-glyph + skasm-mac).
  - live2 batch 601 (live/skasm/batch601-1210/summary.md, refs + coordinates per step):
    1. Midpoint wake on a 10 px walk: wakes at 2/4/6 px off the line (MIDPOINT + VERTICAL), not at 8/10/14 (ours: the
       midpoint's snap reach; check sk28/sk36 in the walk A/B).
    2. cc192 s58: live's arc MIRROR mirrors the CIRCLE only (centre + radius), the arc's ends float (right arc ends at
       y 0.184). Ours (crates/sketch/src/equations.rs, Symmetric Arc/Arc) pins sa<->eb + SymPerp: ends at y 0. Next: in
       the Symmetric tool (scene apply_constraint_tool's `lines` -> lines or arcs, `mirror_lines_only`), and in equations
       Arc/Arc under hints.lines_only, mirror centre + equal radius only. Keep the serde name `lines_only` (saved docs).
       cn163-sym-lines s54: live's right line is the infinite-line mirror (start (19.83, 0) on y = 0 from its HORIZONTAL
       to the Origin), end (22.99, -3.20); ours places it by mirror_second_line (keeps length) -> end x 26.11. Live's end
       rule unclear (not the foot of the old end, not the kept length): ask live2 for one more take before changing.
    3. ue470 s101: line 1 PERPENDICULAR to the external edge, line 3 HORIZONTAL; ours drops line 3's HORIZONTAL. The take
       does NOT use "u": its first click on the model edge projects it. Test variant
       a_chain_from_a_model_edge_back_onto_it_is_level_in_the_app (uncommitted in skasm-glyph; synced to skasm-mac) runs on
       the Mac: PASSES (not reproduced, as the used-edge and hover variants). Next: replay ue470-delete-right alone with
       NOSHAPE_SNAP_TRACE=1 (part-studio-ui sketch.rs) in a slot ticket after the walk A/B and read the s101 inference.
- 12-09 23:58 block.
  - QUEUED 0d62ef25 from skasm-glyph (5 commits, folds c148361d): glyph layout, sk575 centre wake, TICKETS, and the
    Symmetric fix (what_moves: the pick right of the axis start->end is mirrored, any pick order; fits all 9 live
    Symmetric takes; test in constraints_on_curves_move_the_curve_live_moves). Mac: scene 410/410, psui 1097/1097,
    clippy clean. Lead told. Fix forward in skasm-glyph if it fails. 66db69e2 (skasm-occt) still queued.
  - Windows CI tool-list P0: explained to the lead, no change (scheduled CI tests refs/tags/last-green; run 48408668816
    tested pre-cut baf59248; main 37592 Linux / 37621 CRLF-forced < 38000).
  - Seed chunks (then land ae95c59f7d from skasm-seed, flips to the lead):
    chunk 0 on vibex9: unit skasm-r9c waits for qa's compat-remote9x slot ticket (or 00:35), then before + after
    (log ~/tmp/skasm/s0.log, ends "EXIT"). Uses the glyph binary already on vibex9 (no build).
    chunks 1-3 on vibe2: unit skasm-s2b (log s2.log): chunk 1 before 60/79 (4194/5651 states); after running.
    Compare `before K` vs `after K` lines per take.
  - cg573 app replay: unit skasm-r9b waits for EXIT in s0.log, then builds skasm-glyph (now rebased, takes tracked)
    on vibex9 and replays cg573 place-points/-curves/stack/lines-z4-collision + cc206/cn163 x4/cc153/cc192/us201
    Symmetric takes (log r9b.log). Expect place-points to match; place-curves s29 still differs.
  - place-curves s29 waits on live2's answer (how far past a line's end a circle's rim takes TANGENT); live2 has it next.
  - dr463 s23 answered by live2 (dr582-balloon-three-picks, 46353739): live's Callout panel never closes by itself;
    ours staying open is right. Leaders snap to the edge midpoint; the number follows the part (1, 2, 1).
  - ue470b (old takes) s102: ours lacks HORIZONTAL on the chain's last line onto the used right edge although scene test
    a_chain_closing_level_onto_a_model_edge_is_horizontal passes: the app path differs (psui snap_to_hover ->
    unhovered_snap -> apply_external_snap; own-entity hover?). Needs a psui test (sketch_on_top_face + Use) or a replay
    with logging. skasm-v2 stopped.
- 12-09 23:21 block (superseded where the 23:53 block says so).
  - QUEUED 66db69e2 (skasm-occt: SQLite ARM race fix + MCP tool list cut) and c148361d (skasm-glyph, folds 130d450b:
    glyphs once per constraint, arc row 20 px out, hit squares; sk575 centre wake 171281d348; TICKETS). Fix forward
    in that worktree if one fails.
  - r575 replay (vibex9, build of 171281d348, out ~/tmp/skasm/uip-r575 there): sk575 x3, cg573-act-click/delete/hover/
    rclick/shift, cg573-place-lines, dm455, sk553-extend MATCH (11/13). Two open:
    (1) cg573-place-curves s29: ours TANGENT on circle 2 (radius snapped 14.59 to the line's infinite extension, touch
        point 15.5 mm past the end; `circle_tangents` in scene sketch_mode.rs uses the infinite line); live none.
        REQUESTS "how far past a line's end" filed; fix once answered.
    (2) cg573-place-points s71: Symmetric on points (53,20) then (72.5,23) about a line: live keeps the FIRST point and
        moves the second to (77.08,17.31); ours moves the first to (58.83,24.97). Find where an added constraint picks
        what moves (ConstraintTool::Symmetric at sketch_mode.rs ~10926 builds it; the solve after adding it decides).
    cg573-stack + cg573-lines-z4-collision (queue branch 776dfea9-f5f50a9c): replay once landed. Point tile offsets:
    ours 17.07 px = live leaderOffset 0.8536 x 20 (live2's 17.5 is pixel measurement): no change.
  - SEED ae95c59f7d (skasm-seed) STAYS (DECISIONS 76ad9cf2ae; from B571 on a take's own show_constraints_account).
    Chunk 0 runs on vibex9 after r575 (unit skasm-r9, log ~/tmp/skasm/s0.log, before then after). When both done:
    compare as `before 0`/`after 0` lines, land ae95c59f7d from skasm-seed, send the lead the flips. Old pre-glyph
    chunk 0: 61 -> 60/79 (te455-trim-hover lost; ex538-thin). Chunks 1-3 on vibe2 (unit skasm-s2b, log s2.log, build
    of 171281d348 there): flips to the lead after them.
  - Unit skasm-v2 (v2.log): rp7 ue470b + dep7, rp9 on vibe2 (old build); its seed iterations are no-ops.
  - dr463-balloon-second-pick s23: live's Callout panel closes during a wait with no input (that wait took 27 s):
    REQUESTS retake filed, no rule guessed.
  - HOSTS: vibex8 gone. Crate tests: rb.sh NOSHAPE_RB_HOST=ymini / ymini2 from skasm-mac (detach at the change's HEAD).
    Replays: ~/bin/slot on vibe2 or vibex9 (lead names which), parts <= 90 min.
- 12-03 17:27 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread pinned to Bbedward. Ids only from /root/lead-scratch/roster.md.
  - QUEUED 5cd1de87 from worktree skasm (branch skasm-core7), 5 commits: measure canvas Origin, spline reach P0,
    circle 7 px + part midpoint P0s, the line/ellipse 7 px test, End cap Offset. It folds 8b8042a2/b0aa138a (8b8042a2
    conflicted with psui f7e29253 in measure_matrix_tests.rs: my tests now sit above the_measure_matrix_matches_lives_files,
    clean in both orders). The lead reports lands; on a failure, fix forward from worktree skasm.
    After the land: close TICKETS rows FEEL-SKETCH-SPLINE-PICK-REACH, FEEL-SKETCH-CIRCLE-REACH-7PX (qa widened it to
    the line and ellipse: covered, test clicks_7_px_off_a_sketch_line_and_ellipse_take_them_as_live),
    FEEL-SKETCH-OPEN-PART-POINT-PICK and END-CAP-OFFSET-ERROR (docs-only from this worktree).
    Sketch picks: OUTSIDE_SQUARE 5.5 (live's 5 px round the pointer's pixel); eval.rs screen_box_distance_to measures
    curves through a polyline. Tests use StandardView::Trimetric (qa/live takes' default camera, not Isometric).
    End cap: loop_offset.rs offset_outward (carriers moved, joined, bridged, outer_boundary, merged); `joined` ignores
    carrier meets farther than 100x the profile size (40-4093's slot wall and lip step are parallel but for rounding).
    Oracle 216/216 (dump test removed; old dump_all is in /root/tmp/skasm/loop_offset.rs.bak, checkdump.py with
    /root/tmp/skasm/venv/bin/python3). Last round t139 (Mac): model-core lib 149, sheetmetal_frames 10, clippy clean.
  - QUEUED 75c75c0e from worktree skasm-sw93 (2 commits, also on skasm's branch after 5cd1de87): sw93 Sweep fails
    as live: path running in the profile's plane where nearest it (solid_a.rs along_its_plane, SWEEP_SELF_INT) and an
    empty OCCT fuse of solids (eval.rs, non-manifold error, part kept; twisted sweep about the block's edge). T1s
    features_a a_sweep_along_the_profiles_own_plane_intersects_itself, a_twisted_sweep_about_the_parts_edge_is_non_manifold.
    sw93-scale-flip already matches (live INFO = list state ok). After the land: close SWEEP-FAILS-IN-LIVE.
  - 12-03 16:3x: TAB-DRAG-DROPS-AFTER closed as the scenario's: r69 tab46 18/18 + doc-tab-drag-reorder 2/2; QUEUED
    4b4c6270 from this worktree (tab46 drags without "edge", row closed). Mac: app workspace_tests 21/21.
  - cs105 QUEUED 7897e1a1 from skasm-cs105 (folds 0cf0bde5): surfacing.rs energy_patch: 5x5 bicubic over the points'
    box, min ∫|Suu|²+μ|Suv|²+μ²|Svv|² (live's energy, exact on all 8 takes), points hard, Su/Sv at the Normal's point;
    μ and the turned tangent's size are PROVISIONAL power laws of the aspect along the Normal (provisional_energy_fit),
    fitted to live/skasm/cs-bspline-1203 + cs-bspline-vary-1203: area vs live row1 −0.20%, both −0.20%, sq +0.66%,
    wide +1.01%, yedge −2.19%. Mac kernel tests + clippy green; c2-constrained-surface unchanged (4/5, no Normals).
    TICKETS note eaf05a36b2. Open: live's μ rule (it isn't any integral ratio of the final surface), its knot
    refinement toward the Normal (yedge 7x4, sq 5x6), the z5 take (tilted points, untested). Scripts
    /root/skasm-scratch/cs105/ (ana5.py identifies μ/tangents per take, sim.py/rule.py replay our rule). After the land:
    keep CONSTRAINED-SURFACE-NORMAL-EDGE open (provisional).
  - Sketch family (lead 16:4x: lowest in qa's suite, feel first). r71a (14 sketch-hover/-used): 5/14, 636/841;
    r71b (16 sketch-used): 15/16, 1451/1454. Local copies of ours: /root/tmp/skasm/ours-h*.json; r71b states on vibex8
    ~/tmp/skasm/uip-r71b. Live states: tests/ui-parity/live/<name>.json. Our recorder records no hover: compare live's
    "hover" by hand.
    In flight (12-04 11:27 UTC), worktrees under /root/projects/noshape-wt/ (lead told of every QUEUED):
    - QUEUED ebe548e8 skasm-sweepfast (P0, holds v0.4.84; replaces 3be8f78b, which failed 11:17 on a rebase conflict
      with psui 101688ad2d (in psui:1ace55bf): it makes along_its_plane pub on the line next to my insert). Now
      along_its_plane_at_an_end is its own fn, called first at Sweep's call site; clean with psui's commit in either
      order. Sweep tests 21+3 green (Mac). qa + lead told; qa re-checks on green. Delete vibex9 ~/tmp/skasm/hx/c-cli
      after. Follow-up once psui's lands: its custom opSweep (ops.rs) calls along_its_plane without the end check.
    - QUEUED 12676515 skasm-linemid (2 commits, all 6 sketch-line fails + mid-i). After the land: rerun the family.
    - QUEUED 8771c064 skasm-keyt (3 commits; folds f5f32485, which FAILED 13:21 on ops e2e::sketch_fillet_chamfer_offset:
      it asserted two R4 dims, now one + Equal as live four-corners). f5f32485's content: key-t s10/s11 (a constraint tool's pick drives the readout,
      dimension_skips_plane covers constraint tools); sk28 fillet (same radius -> EQUAL + the first box reopens; a click
      with the first box open only closes it, with the Equal box open it picks); label-over-line press with no hover;
      draft_undo keeps Select's selection; export skips an offset circle's centre; run.py sorts concentric circles by
      radius. Replays 59/66; the 6 others fail the same on main base 06ce6c66 (appearance-editor-rgb s5, sk36-offset-
      rect-then-width-edit s42, sketch-constraint-refusals s9, sketch-hover-over-d s73, sketch-offset-circle-inward s9,
      sketch-offset-too-large-inward s9: Offset's click selects the circle, live 0). Mac: scene 326, psui 943 green.
    - In 8771c064: 9192a106f5 an Equal fillet's value box opens at that fillet (DimEdit.at, label_pos; fillet_box_at),
      not at the session fillet's label (live sk28-vbox 12-04 12:25, /root/live2-scratch/l24/rt/out/sk28-vbox.json).
      Mac scene 326, psui 933, ops e2e 326 green. Replay box1 (vibex8 uip-box1): 13/14 fillet scenarios match;
      four-corners now fails s30 at .focus.kind live "none" / ours "other" (after the 4th corner's click; live's
      sk28-vbox read 38: no box then). FIXED in b2ca6370.
    - QUEUED aa5dfdd6 skasm-tangent (3 commits): Tangent arc tool's end aligns with its start (sk35 s23); a rect side
      dragged by its body moves only across itself (solver lives_line_body_drag `across`, sk34 edge-free-rect s27);
      Horizontal on a line from the Origin turns it about its middle first (level_lines on_fixed; live 30.83).
      Family replay tan1 (main) 8/15 380/453 -> tan2 25/30 911/933 (+drag16/sk34 drags, no regressions), tan3 2/2.
      Mac scene 329, psui 946. After the land: rm vibex8 ~/agents/skasm-tangent/target.
    - Family fails left: sk34-drag-corner-defined s60 (undo.undo live false / ours true); sk35-coincident-points-ba s15
      = live recorder lag (the -ab take reads 2 lines there), needs a re-take; sketch-parallel(-key) s9: live (12:25)
      has ONE VERTICAL on line 2's start (with the Origin); ours adds a second. A scene probe (3 approach moves + 8 on
      the point) gives live's one: the extra comes from the app replay's pointer path. Replay par1 with
      NOSHAPE_UIP_LOGS=1 (/root/skasm-scratch/bin/uipr2l.sh) for the UI-SCRIPT pixels.
    - Hosts (lead 12-04): targets on vibex8 only (vibex9 disk full 12:10; vibex9 linemid/textmid targets deleted,
      skasm-main/skasm-keyt there go once keyt lands). Mac: one reused worktree, /root/projects/noshape-wt/skasm-mac
      (git checkout --detach <sha>, then rb.sh from it); mac-prune caps ~/noshape-host at 120 GB.
    - DROPPED from keyt: replay Enter/Space KeyUp (/root/tmp/skasm/keyup.patch): it broke ~15 value-box takes (Enter
      opens the box, the KeyUp leaves focus none; live "other"). Real Enter also sends KeyUp: check whether the app's
      box loses focus on Enter's release (possible real bug). sk28-offset-box-ui stays open.
    - sketch-key-a s7: live reran 3x, stable (end 19.8427, r 11.0693): no mark. Ours (rep13 11-28) ends at 20.1181
      (1 px, iso): rerun on the current tree; notes /root/tmp/skasm/next.txt. text23 s24 46.429 vs 46.430 open.
    - 12-04 14:30 QUEUED b2ca6370 from skasm-keyt (folds 8771c064): + four-corners s30 (Equal box by its arc on screen,
      equal_fillet_box_at; four-corners 41/41) + sketch-parallel s14 (Parallel turns line 2 about its end held only by
      constraints). Live's 12-04 sketch-parallel re-take replays 15/15 (/root/tmp/skasm/par2live, js steps dropped; asked
      the lead that live land it; the 11-04 take fails s9: rest pixel 4 px off ours).
    - Committed after it, NOT queued: 66dcb05e94 (skasm-keyt) tool_up returns redraw when a drag moved nothing
      (moved_nothing vs drag_origin). Mac scene 332, psui 948, ops e2e::sketch 19 ok. BUT replay drag1 (vibex8
      uip-drag1, 30/34) still has sk34-drag-corner-defined s60 and sk34-origin-distance-then-width s25 undo true: psui's
      release path (ui.drag_release, sketch.rs ~2976) or the drag start must push the undo step too. NEXT: find it, then
      queue. Other drag1 fails: sk34-drag-edge-free-rect s27 (x 10.19 vs 9.63), drag16-sk-dimension-text s16 (a toast).
    - Then: live batch 150 Trim/Extend/Split (queued 7a2a989d) once it lands; 152 snapping next. sk36-trim parked.
    Open:
    - over-d: replay once b3c6a535/bdd3cec0 is on main, then recheck s100 + 107.
    - Dims: sketch-dim-arc-angle replay once live's e64803af is on main.
    - over-b s74: live slides the Fixed construction line's start to 29.8 (solver on an unsolvable sketch). Open.
    - sketch-hover-defined: replay once live's 1399bad3 is on main; drop its live_defects.
    - After the lands: rerun r71a/b (/root/tmp/skasm/r71?.list).
  - qa 12-03: measure check 17/20 on green 38113fd84; mmq-14 is the spline reach (in 5cd1de87, not landed then).
  - live a5fcab8a: EXTRUDED-CIRCLE-FRAME rows. Drop circle#14's allowance in measure_matrix_tests.rs when core lands it.
  - Mac rounds: /root/tmp/skasm/mac-t1NN.sh (t130 End cap round, t132 model suite); run
    `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits first.
    vibex8 is fine for builds when no qa timing run holds it (checked 13:23); lead: don't queue behind own Mac run.
  - ASM-INSERT-DROP-ANCHOR-SPLINE-PART parked P3 (431fcebfb3: harness canvas width + live's Parasolid loose box, which
    neither OCCT box reproduces). Delete face 2 parked.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.

- 12-11 10:57 RESUME HERE.
  - QUEUED e2da65a0 (one stack from skasm-mac, folds 8ed7af20 + 5ee2d795): TX161 majority rule (live2
    tx161-construction-1211: Construction lit when 2 x construction > selected, a whole text = 1 solid entity;
    8ed7af20's box-side rule lit (c3) wrongly) + pg164-ell-trim (woken ellipse quadrants: `woken_quads`, WOKEN_QUADS
    stand-ins, `quadrants()`; passed or snapped quadrants wake; a quadrant wins over its ellipse's centre on the same
    row/column; the click makes a point + QUADRANT). Tests: scene the_construction_button_lights_for_a_construction_majority,
    a_quadrant_passed_over_on_the_way_to_a_lines_start_aligns_it_through_a_point.
  - rp18 done: 5/6, 244/248; sc183-fillet-drag-arc s37 the arc now drags but its centre ends (61.04,12.90) vs live
    (59.48,15.24): drag compromise gap, open. rp19 (pg164 x5) waits on vibex9's slot; rp20 (pg164-ell-trim,
    tx161-horizontal-mixed, new binary) chained after it (tmp/skasm/rp20.out).
  - NEXT: rp19/rp20 results; sc183 s37 drag; open-diff list below (om204-mirror-across s39, om190-offset-delete-copy s38,
    tx161-mirror s48); TX161 (d) waits on live2.
- 12-11 10:09 RESUME HERE.
  - QUEUED c1038d9a (one stack from skasm-mac, folds 93b3000a and c62f92d4): sn200 tangent fix; PG164 centre rule
    (live2 pg164-centre-drag-1211: a free polygon's centre at the pointer, rotation kept, R = |C_new - old V2|,
    `Sketch::place_polygon_about`); side rule (a polygon pinned at its centre dragged by a side or the seed's middle
    grows till that side goes through the pointer's level, `place_polygon_by_side`; pg164-ipoly-drag-corner 12.76 ->
    15.15, -drag-side 46.99 -> 49.29). Both pre-place in `Sketch::drag`, put back if the solve fails. Tests: sketch
    shapes::a_polygons_dragged_centre..., a_held_polygons_side..., scene a_dragged_polygon_centre...,
    a_polygon_on_the_origin_dragged_by_its_side...
  - rp19 (vibex9 tmp/skasm/rp19.out, chained after a rebuild): pg164 ipoly-drag-centre/-corner/-side + cpoly-drag-corner,
    ipoly-delete-side. rp18 still waiting on vibex9's slot (load 40 at 10:00).
  - NEXT: pg164-ell-trim s28: live wakes the ellipse's bottom quadrant as the pointer passes it and the Line's start
    is VERTICAL with a new point there (QUADRANT); ours aligns with the centre. Build it like woken_mids
    (sketch_mode.rs WOKEN_MIDS / link_woken_mids): woken quadrants, stand-in ids, a point + Quadrant on the click.
    pg164-ell-drag-rim (live 25.0857 / ours 24.9917, 0.4%) parked: pointer mapping, no rule found.
    TX161 (a)+(b) QUEUED 8ed7af20 (stack folds c1038d9a): box-picked text sides keep Construction shown with a solid
    line added. (c) click on text + shift-click line, (d) construction line + box text: wait for live2's retakes.
- 12-10 23:18 RESUME HERE (newest; older blocks hold where this doesn't say; 20:40 and older moved to the archive).
  - QUEUED 08a4285d = 4c25b307 (menu/Select other) + 6c6724093c (s38: sketch menu's Curve/surface analysis… opens the
    CurveSurface panel on the right-clicked curve, Esc clears the sketch selection; s34: Make transparent/Isolate over
    a sketch reads as the dialog over it, and the sketch's Cancel capture (sketch.rs ~8000) closes it first).
    Mac psui 124 green. Code worktree skasm-mac clean.
  - EDGE-WAKE: misread (used edge is reference_only). The real hover-face s11 gap: the 3-point arc's 2nd click aligned
    with the line midpoint adds a listed point + MIDPOINT (link_woken_mids, sketch_mode.rs ~2426); live none. Waiting
    on live2 ARC-MID-ALIGN (REQUESTS 22:41, live/skasm/dim-arc-1210/).
  - bk471 BK471-DIM-TWO-PICKS (qa ticket 9c0da33fc5): waiting on live2 (same request).
  - GLYPH-ISO PARKED: a unit probe with the take's camera (dir (-0.433,0.75,-0.5), up (-0.25,0.433,0.866),
    0.275365 mm/px), lines via the Line tool, the 3rd VERTICAL and Front selected acts as live (click (10,10) keeps
    line 2); our tile offset 10+10(|nx|+|ny|) along the normal matches live's tiles. Only the full replay differs
    (ours drops both lines at s27); needs a replay that dumps ui.glyph_boxes / a shot at s26 to see what is hit.
- 12-10 21:57 RESUME HERE (newest; the 21:42 block below holds where this doesn't say).
  - ALL UNCOMMITTED in skasm-mac (nothing landed yet this round). Order: Mac tests green -> one commit -> land.sh.
    The hover-face hunks are NO LONGER parked: live2 answered, they go in this commit (sm-face.diff obsolete).
  - In the tree: the 5 menu fixes + 2 tests (21:42 block); Hide all sketches: SketchEditor.hidden_here + psui
    sketch_hidden_here() so the edited row reads hidden (test hide_all_sketches_hides_the_edited_sketch);
    Select other in a sketch (sketch_select_other): imprinted region = "Face of Sketch 2" listed right after the
    sketch's curves, regions no longer at plane depth, planes PARALLEL to the sketch dropped (was: own plane), no part
    rows in a sketch (behaviors start_select_other), edge-on planes within reach (model-core planes_along_ray gets
    `tol`; unit test extended); test select_other_in_a_sketch_on_a_face (multiset + first row, like the sel27 tests).
    Text from behind: sketch_hover_pick, seen from the plane's back (forward . normal > 0) the sketch's own
    non-imprinted region under the pointer beats a part FACE (is_imprinted_region helper). EDGE-WAKE: pointer move
    wakes a plumb/level model_lines edge within 9 screen px of a Line's anchor (no rest), so the parked
    square_to_woken_level_edge gives PERPENDICULAR; scene test a_line_square_to_a_woken_plumb_model_edge_is_perpendicular
    extended (0.8 mm -> perp, 3.65 mm with no rest -> horizontal).
  - 22:05: the first Mac run failed only hide_all_sketches_hides_the_edited_sketch (a NEW sketch isn't in the studio; its
    row is ui_script's hard-coded new-feature row): that row now reads sketch_hidden_here(), the studio assert dropped.
    Rerun: mac-all.sh in flight (~/tmp/skasm/mac-all.out).
  - Runs in flight 21:57: Mac ~/tmp/skasm/mac-ps.sh (old filter) then run ~/tmp/skasm/mac-all.sh
    (`NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat ~/tmp/skasm/mac-all.sh)"`: model-core interaction::,
    scene sketch_mode::, psui filters incl select_other/hide_all). vibe2 build + rp3 (now 12 takes incl
    sketch-hover-face, sketch-hover-construction-states, face-menu-select-other, sel27-other-keeps-pick) ->
    ~/tmp/skasm/rp3.log. Before rp3: 4/8, 340/383.
  - Expected leftovers: Select other ORDER among the block's faces/edges differs between live's two sketch takes
    (used-line s28: F, Front plane, F, F, E, E; face-edge s27: Front plane, F, F, E, F, E): not derivable, multiset only.
  - live2 answers (live/skasm/*-1210/index.md): GLYPH-ISO: in iso every tile is 1 glyph; line 1's HORIZONTAL tile
    sits 11.5 px BELOW its anchor (lo (0.31,1.08)), VERTICAL glyphs anchor at the line ENDS (point tiles), so (10,10)
    hits the line. Ours puts a 2-glyph row on line JFB (likely the VERTICAL on the line row): next fix, in sketch.rs
    `line_side` branch (~6425). SPLINE: live varies take to take (3 vs 5 HORIZONTAL with the same clicks; end stays
    at the click y -4.57): hover-spline s18 is live variance, not a target; HORIZONTAL is a point + external (origin).
- 12-10 21:42 RESUME HERE (newest; the 20:40 block below holds where this doesn't say).
  - cg573-stack MATCH on the 394ab6c3 tree (vibe2 replay 20:59). c963ae27 + 394ab6c3 queued (lead reports).
  - UNCOMMITTED in skasm-mac (besides the parked hover-face hunks, ~/tmp/skasm/sm-face.diff: `git apply -R` it
    before committing, re-apply after), live2 gap-take fixes, Mac part-studio-ui filtered 70/70 green 21:3x:
    - app ui_script.rs: `field:X` falls back to `button:X` (text dialog Bold toggle).
    - sketch.rs menu `item`: Zoom to fit/selection, Select other…, Align view, View normal to(+ sketch plane), Hide
      other/all sketches leave the right-clicked entity unselected (live2 sketch-used-line-menu-rows; Extrude…,
      analysis keep it). Test a_right_clicked_line_joins_the_selection_only_for_rows_acting_on_it.
    - sketch.rs view_sketch_normal_from_menu (+ viewport animate_to_direction_keeping): the menu's View normal to
      sketch plane centres on the sketch outline box (text: its box, not letter outlines; edit at 21:3x NOT yet
      compiled), empty sketch turns about the right-clicked point. Live matched exactly (22.511, 7.71) in
      background take. Test view_normal_from_the_menu_keeps_the_right_clicked_point_or_centres_the_outline.
    - ps ui_script.rs: a Section view in a sketch reads as the dialog, dialogs [sketch, section] (planes-section MATCH).
    - behaviors.rs hide_sketches: Hide all sketches hides the edited sketch too (used-edge-hide-revolve s12).
    - tests/ui-parity/sketch-background-menu-normal-confirm.json ours_on: (3.5,4) then (15,12) (background, not a glyph).
    - Next: compile (Mac mac-ps.sh filter "right_click menu section normal"), replay ~/tmp/skasm/rp3.sh on vibe2
      (a run was in flight 21:4x, log ~/tmp/skasm/rp3.log), commit (yekta), land.sh from skasm-mac.
  - Open after that (rp3 21:26): Select other… lists in a sketch (used-line s28, face-edge s27): live has "Face of
    Sketch 2", Front plane, no "Part 1"/Top plane; behaviors.rs start_select_other (many takes, careful). text take
    s35: after View normal flips to the back, ours' rclick (15,12) hits the part face, live the text (edited sketch
    picked through the part from behind?).
  - REQUESTS (no answers yet 21:42): GLYPH-ROW-ISO-SELECTED, SPLINE-HORIZONTAL-PAIRS, MODEL-EDGE-WAKE-PASS.


- 12-11 01:32 RESUME HERE (the 23:50 block below holds where this doesn't say).
  - QUEUED 7f8eaec3 (f5caa66c + 87433ed306 amended): bk471 refusal; arc tie fix (crates/sketch inference.rs: a woken_at
    point beats a real sketch point's best_h/best_v only by > reach*1e-6, so live2 dim-arc's arc end is HORIZONTAL to the
    line end; test a_sketch_point_wins_a_level_tie_with_a_woken_midpoint); inference_dump; UE470-SKETCH-CLICK ticket
    CLOSED (retakes match live at s24/s28; first diffs now core's Hole dialog s121/s153). The 23:50 block's (1)-(3) and
    UE470 items are DONE; the non-reproducing scene arc test and the sort/direction attempt were dropped.
  - sketch-hover-face s6 (PERPENDICULAR to the block's x=0 edge) FAILS on vibe2 with and without the tie fix: the start
    is 10.03 px beside the edge (iso), past the no-rest wake reach (9 px, sketch_mode.rs ~2706); it only passed when the
    replay's path rested on the edge. live2 edge-wake-pass "jump" = PERPENDICULAR at 10 px, never touching. Asked live2
    EDGE-START-REACH (REQUESTS 12-11 01:29, output live/skasm/edge-start-reach-1211/). Fix the reach/rule on answer.
  - GLYPH-ISO still waits on live2 GLYPH-MARGIN-VS-LINE (live/skasm/glyph-margin-1210/).
- 12-10 23:50 RESUME HERE (the 23:18 block below holds where this doesn't say).
  - QUEUED f5caa66c: s38/s34 commit + 37a0adcf12 NOSHAPE_UIP_DUMP (replay env; app log gets "UI-DUMP step N <what> {json}"
    before each pointer press: glyph tiles, glyphOn/glyphMargin, sketch hover/selection). Use: rp4.sh/rp6.sh on vibe2
    (~/tmp/skasm, export NOSHAPE_UIP_LOGS=1 NOSHAPE_UIP_DUMP=1), output <take>.json.stderr.
  - UNCOMMITTED in skasm-mac (crates/scene sketch_mode.rs + psui sketch.rs + tools/ui-parity/run.py comment):
    (1) bk471 DONE+TESTED: two-curve dimension placed inside a region both bound gives none (after
        placed_across_the_line, ~7470); test a_two_line_dimension_placed_inside_their_closed_region_gives_none passes.
    (2) dump extended: SketchEditor::inference_dump (inference kind/constraints, woken, wokenMids, wokenEdgeMid) in
        ui_pick_dump "sketch" key.
    (3) arc-midpoint ATTEMPT, UNVERIFIED: sort tie-break `at_mid` (real point before woken mid) + woken-mid direction
        block prefers a non-mid alignment. Test an_arc_end_level_with_a_line_end_and_its_woken_midpoint_aligns_with_the_end
        PASSES EVEN ON OLD CODE (does not reproduce). Suspect: the line starts on a model edge whose midpoint
        (WOKEN_EDGE_MID, level_onto_midpoint ~2960, link_woken_mids ~2430) is level with the arc ends. Background
        task: after rp5 ends, rebuild on vibe2 + rp6.sh (sketch-hover-face with dump); read
        `grep "UI-DUMP step 1[012] " vibe2:tmp/skasm/rp6/sketch-hover-face.json.stderr` -> see which alignment the
        arc's 2nd click (s11) takes, fix there, make the test reproduce (fail on old code), drop what is not needed.
  - GLYPH-ISO: dump CONFIRMED cause: s27 pointer (886,436) is 2 px left of line 2's H tile (888,432) -> glyphMargin 3
    lit -> click takes the glyph; live takes line 1 (under the pointer). Conflicts with te152-glyph-dim (margin beat the
    level line). Asked live2 GLYPH-MARGIN-VS-LINE (REQUESTS 12-10 ~23:2x; selected vs not, iso vs n). Fix on answer
    (glyph_yields_to / glyph_margin_under, sketch.rs ~835 / ~1515).
  - UE470 rescore (lead order 2): retakes now start d, click (15,20), place at (15,28) -> live sel 0. rp5.sh on vibe2
    replays ue470-width-30, depth-25, point-on-front (old binary); output ~/tmp/skasm/rp5.out locally +
    vibe2:tmp/skasm/rp5/. Compare first differences, close or fix the TICKETS row.
  - live2 spline answer (spline-h-1210 last section): 3 HORIZONTALs each to the origin, sp1 first COINCIDENT origin.

- 12-11 03:55 RESUME HERE (newest; the 03:40 block below holds where this doesn't say).
  - vibex9 binary rebuilt 03:48 from b299e86f1e (has both fixes) before any replay ran: no tx161 rerun needed. Slot
    queue at 03:50: a parity_models run (01:06) + psui d120-msa (01:16) ahead of rp9 (02:25), rp10, psui cp227, rp11.
    rp12 (rescore SKETCH-DRAW-EDGE-CASES: dt186/sn187/pg191/sp188/om190/us189, 15 takes; row from 12-05 is stale,
    dt186-line-zero etc already have tests) is chained to start after rp9's marker; output vibex9:tmp/skasm/rp12.out.
  - BK471-DIM-TWO-PICKS (P2): all 4 failing takes (new recorder, moves=2 clicks) refuse the place click at (4,16)
    INSIDE the L's region after picking the x=0 / x=8.26 lines; bk471-sketch-extrude (older click) places it. Asked
    live2 in REQUESTS "skasm 12-11 03:52 → live2: BK471-DIM-PLACE" (output live/skasm/dim-place-region-1211/); live2 was
    past 200k, not messaged. No code change until it answers.
- 12-11 03:40 RESUME HERE (newest; the 02:45 block below holds where this doesn't say).
  - QUEUED e663bb51 (stack f1dec73e + b299e86f1e): cd458 fillet R label at the box place (scene after_fillet); tx161
    s43: sketch.rs sketch_hover_pick, one of the sketch's own curves in reach beats a text's box line/letter (UI test
    a_shift_click_on_a_line_along_a_texts_baseline_adds_the_line). Mac scene 382 + psui sketch_ui_tests etc 380 green.
    TICKETS rows DEPTH-2234 + SKETCH-CONSTRUCTION-Q say FIXED, TO RESCORE.
  - LANDED 7d992263e3: TICKETS EDGE-START-REACH parked (lead 03:2x: keep the 9 px start rule; live2 EDGE-WHICH 02:53:
    the x=0 edge woke from lane 2's 10 px-step pass, not reach; too thin to model).
  - vibex9: fresh `cargo build -p noshape` of b299e86f1e via rb.sh still compiling at 03:40 (target
    ~/agents/skasm-mac/target; the 02:24 binary there lacks the tx161 fix). Slot queue (behind qa's T2 from 01:38):
    rp9 (fillet takes + tx161; rp9.out), rp10 (sketch-hover-construction-states + sketch-hover-face; rp10.out), rp11
    (rescore SKETCH-FILLET-CHAMFER-181-183 sc181/sc183 + DEPTH-1429 sh455/hs442-presel-trim; rp11.out); marker
    '^score done' in vibex9:tmp/skasm/<rpN>.out, outputs ~/tmp/skasm/<rpN>/. If rp9 ran before the build finished,
    rerun tx161 alone.
  - NEXT: confirm cd458 / tx161 with rp9 (lead), GLYPH-ISO with rp10 (live2 glyph-margin-1210: ours already right; no
    ticket row, note it in the handoff). Then rp11's first diffs -> fix the next sketch ticket (lead: sketching first,
    then sheet metal). Reports <=5 lines.
- 12-11 02:45 RESUME HERE (newest; the 02:30 block below holds where this doesn't say).
  - UNCOMMITTED in skasm-mac (scene sketch_mode.rs after_fillet): the committed fillet's R label now sits where its box
    opens (fillet_box_at, up-left of the arc), no longer centred on the arc's upper end (12c04c4cf8 read gt479's 20 px
    thing as the label; live2 glyph-tiles-1208 says it is the right end's COINCIDENT tile; behaviours 48931: the box
    opens at the R label's place). Test a_fillets_radius_box_opens_up_left_of_the_arc updated. Mac sketch/scene green.
    Binary on vibex9 ~/agents/skasm-mac/target/debug/noshape (copied from vibe2, 02:24 build).
  - QUEUED on vibex9's slot (vibe2 = qa's 02:00-04:00 timing window, lead: leave it): rp9.sh (cd458 + cd463 + sf468 +
    sk37 fillet takes + tx161-horizontal-mixed, dumps on; output vibex9:tmp/skasm/rp9.out, marker '^score done') and
    rp10.sh (sketch-hover-construction-states + sketch-hover-face; rp10.out). Fillet takes all pass -> commit + land.
    tx161 s43: read `grep "UI-DUMP step 4[23]" vibex9:tmp/skasm/rp9/tx161-horizontal-mixed.json.stderr` (guess: the
    shift-click lands on a glyph/row, not the line).
  - GLYPH-ISO: live2 glyph-margin-1210 CORRECTS glyph-iso-1210: in iso the tile wins 2.5 px outside its rect (hover +
    click, replaces the selection), as ours already does; normal view: line 1 wins (tile 8 px off). Close the ticket if
    rp10's sketch-hover-construction-states matches.
  - EDGE-START-REACH: live2 er1211: no reach limit; every start on the top face woke the x=0 edge (0.JHt) even where the
    y=0 edge was nearer (x6-x12), level lines PERPENDICULAR, an upright line PARALLEL. Asked EDGE-WHICH (REQUESTS 02:25):
    fixed first edge vs nearest plumb edge. Then change sketch_mode.rs ~2706 (reach 9 px, nearest edge) to that rule.
- 12-11 02:30 RESUME HERE (newest; the 01:32 block below holds where this doesn't say).
  - QUEUED f1dec73e (folds 7f8eaec3: arc tie + bk471 + dump; plus UIP dump before drag presses with glyphTile /
    glyphYielded / labelHover, and TICKETS: BK471 ticked FIXED, DEPTH-0625 CLOSED, DEPTH-2234 + SKETCH-CONSTRUCTION-Q
    narrowed). Lead 01:4x queue: (1) DEPTH-0625 done; (2) DEPTH-2234; (3) SKETCH-CONSTRUCTION-Q; then EDGE-START-REACH
    and GLYPH-ISO on live2's answers. Rescore script: vibe2 ~/tmp/skasm/rp7.sh (20 takes, 3 apps wide, ~12 min);
    rp8.sh = cd458-fillet-arc-end-drag alone with the dump.
  - NEXT DEPTH-2234 cd458-fillet-arc-end-drag s33 dump: press at (936,407) is on COINCIDENT tile 2684354570 (glyphTile
    = it) AND labelHover true, hover_constraint 7 (the R5 radius label). The tile's left-press listener (sketch.rs
    ~6614, `lit = (glyph_tile == cid && !on_label) || hover_constraint == cid`) refuses, the label takes nothing, so
    the point drags (ours moves the corner; live moves nothing: its tile takes the press, live2 REQUESTS 12-08 18:53 +
    glyph-tiles-1208). Check where our R5 label sits vs live's (fillet radius label placement) and which wins.
  - NEXT SKETCH-CONSTRUCTION-Q: tx161-horizontal-mixed s43 only: shift-click on a line at (50,0) with 2 selected in
    Construction (Q) mode: live selection 3 + tool stays Construction; ours selection 0 + tool off.

## Moved from the handoff 2026-12-15 10:04 (RESUME blocks 12-11 04:40 .. 12-15 08:3x)
- 12-13 14:59 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - 12-15 08:3x (NEWEST): fb08170e43 LANDED (circle 4.6 px + phone test). ddce8d6f QUEUED (Escape/Zoom-window fix +
    TICKETS: CIRCLE-AFTER-SECOND-CLICK and CIRCLE-SNAP-REACH fixed, to verify). skasm-mac LOCAL WIP 01703dc08e on top
    (NOT queued): (1) inference.rs chain-corner PERPENDICULAR (anchor_point Line arm): end within
    CHAIN_PERPENDICULAR_REACH_PX 9 of square at any length (live2 zz edge: L200 8 px yes, 10/13/16 no; L100 3/5/8 yes);
    unit test a_chain_corner_is_square_within_9_px_of_the_end_at_any_length. (2) midpoint zone = box in the curve's
    frame, MIDPOINT_ALONG 8.5 / MIDPOINT_ACROSS 7.5 px (was a 7.2 px screen square): fits snaps matrix 9 yes/10 no along
    (0.45,0.89), dfa656 7.2 across yes, ev1213 above-it pass 8.3 across no, sk28 5.9 yes, zz2 crossings 7.5 along wake,
    15/30/60 don't (zz2 controls in; lead: rule must fit both). Test a_lines_middle_reaches_8p5_px_along_it_and_7p5_across;
    snap_matrix row reach/line-midpoint now snaps 9 / not 10. t44 (Mac): sketch lib 59 ok; snaps matrix 65/67: rows
    moved "reach/line-midpoint/near-a-crossing" (6 snaps / 7.5 not straight up (0,1) = ALONG a vertical line: 7.5 now
    takes under 8.5 along; the crossing line at y=10.1 matters: maybe the midpoint loses to the crossing's on-curve point
    there; check the row's comment, live sketch-gaps 1a) and "combo/perpendicular+line/along" (chain perp along PERP_LINE,
    snaps 5.5 / not 9: now 9 px still PERPENDICULAR; live said not 9 there, so the band is 8 < r <= 9 or the combo is
    different (the end also COINCIDENT on the line): fit both, maybe reach 8.5). NEXT: fix those 2 rows, rerun t43-style
    (sketch, scene, psui `-- sketch snap`), then rp20 (vibe2 slot, queued: phone-stand, hover-state-matrix, 7 zz seeds
    from ~/tmp/skasm/zz) with a REBUILT binary (b41.sh via NOSHAPE_RB_HOST=vibe2) + ev1213 hover seeds + zz2 seeds
    (/root/live2-scratch/l24/rt/sc|out/zz2-line-mid-wake-*), then land.
    Replays: rp16 running (session seeds = (s)), rp17 (31-seed rescore 163-200 / USE-PROJECT), rp18 (11 open-row seeds:
    used22-*, sc183/sc181, dt157, te455, dm455, drw431, ea167-trim, ev1212-line-dimension-then-escape) queued on vibe2.
    rp19: used22-equal-to-used now MATCH; used22-upstream-follow s53 live reader lists old 20 mm used lines (asked live2 (uf)).
    live2 asked: (jj3) spline end-handle tip reach (live picks KFkC 8.3-9.2 px off the tip over a curve 6.8 px away; ours
    picks the curve, 8 px point square); (aa3) lone used line + Dimension: us189/us201 (edge off the plane) none, used22
    (in plane) LINEAR 40 box: controls asked; (uf). (ll) SETTLED (lead 08:3x): live picks the y=0 edge 5/5, DISTANCE
    15.30, as ours: no change, take live2's re-record. (jj) KFkC = handle, lights Construction; spline alone doesn't.
    DEPTH-2021 dr454-hole-table: seed lacks an OK click (live clicked off-script, 83-89 s step): noted in TICKETS (WIP
    commit), needs live2 seed+take fix.
  - 12-15 07:3x: b8091984 (circle-centre 4.6 px + phone test) CHECKING in the land queue (069d2329 failed
    ops e2e a_closed_polylines_last_side_* on the withdrawn closing rule). skasm-mac has LOCAL commit 6138499822 (NOT
    queued): Escape with Zoom to window armed drops the sketch tool first, also with the Sketch dialog focused (sketch.rs
    capture Cancel: zoom_first only with Tool::Select; test escape_after_the_tool_keys_keeps_the_sketch +dialog case;
    Mac psui escape 18 green, clippy clean) + TICKETS (ESCAPE-AFTER-KEYS and CIRCLE-AFTER-SECOND-CLICK fixed, to
    verify). Queue it (land.sh from skasm-mac) once b8091984 has landed. Replays on vibe2 binary 07:23 (= 6138499822,
    midpoint 7.2): rp16 = keys-sequence-2 + 11 sketch sessions (~/tmp/skasm/rp16, log rp16.log; local watcher task
    waits for RP16-DONE), rp17 = 31 seeds rescoring SKETCH-CONSTRAINT-PICKS-163-200 + SKETCH-USE-PROJECT-162-197
    (rp17.log); both via slot, detached. rp13 (6.5 midpoint binary): 11/15 hover seeds match, ss-equal-two-circles
    MATCH, rp14 near-centre circle MATCH; (m) hover-state-matrix MATCH (rp10). live2 answers: (zz) perpendicular
    reach is wider, not a hold (>= 6 px at 200 px; edge takes 8/10/13/16 px at 200, 3/5/8 at 100 pending; ours
    DIRECTION_REACH_PX2 360/len, inference.rs ~527 shared with H/V: fix only chain-perpendicular when data lands).
    (zz2) a pass 3-7 px off a middle wakes it (HORIZONTAL + MIDPOINT), BUT control takes (15/30/60 px) pending:
    wait before any rule. Asked live2: (jj) is KFkC the spline or a handle (spline has end derivatives; plain spline
    clicks in cq173-spline-q/sketch-hover-spline-states stay off); (ll) why (28,0) edge isn't picked but x=40 is;
    live2's sel.js CLEARS the selection (probe s20/s101 diffs are artefacts). Next: queue 6138499822, read rp16/rp17,
    fold live2 answers (zz edge, zz2 control, jj, ll, yy trim-spline refs), close CIRCLE-SNAP-REACH after b8091984.
  - 12-15 07:0x: 069d2329 WITHDRAWN: its chain_on_origin + closing H/V rules misread phone-stand s16 (live
    DOES take VERTICAL with the Origin there: (0, 9.68)). Requeued from skasm-mac as b8091984 = circle-centre 4.6 px
    rule + phone test with live's counts (s14-17 (H,V,P) = (2,1,1) (2,1,2) (3,2,2) (3,2,2)); Mac scene 487 green.
    Midpoint reach stays 7.2 (box): hover seeds refuse a WALK pass at (-7,-4.5) px (pixel centre) but live takes a
    rest at 8.05 box (snaps matrix 9 px along) and dfa656df68 (6.9-7.4): no reach fits -> waking by a pass differs;
    live2 asked (zz2) for a midpoint-wake probe. Phone s15: live holds PERPENDICULAR 4.6 px off at 200 px (ours
    DIRECTION_REACH 360/len = 1.8): live2 asked (zz) hold vs reach. rp13 (vibe2 ~/tmp/skasm/rp13, log rp13.log,
    slot): 15 hover seeds + phone + ss-sketch-equal-two-circles + sk28, binary built 06:35 WITH a 6.5 midpoint
    reach (experiment, not committed); rp10 (rp1110.log) also runs on that binary. Next: rp13/rp10 results, live2
    (zz)/(zz2)/(yy) answers, then (m), (s).
  - 12-15 06:3x: LANDED d6bb838d as a22f2d32 (KEYS + cutoff/tile press + s84 + midpoint 7.2 + ops fix:
    sketch_offset on 2 chains errs "Can only offset a single chain at once.", filleted-face e2e offsets the outline
    alone + TICKETS dups folded). QUEUED 069d2329 (960ec68892): a Line chain started on the Origin aligns with it no
    more (chain_on_origin; phone-stand s16); a line ended on a point plumb/level with its start takes VERTICAL /
    HORIZONTAL unless its start already is with a point there (s17; psui bracket test); Circle rim < 4.6 px from a
    centre taken from a point makes no circle ((ii) probe + 2p1-left; 4.6 = between live 4.1 none / 5.1 one). Mac:
    scene 487, psui sketch 1184 green. rp11 (vibe2 ~/tmp/skasm/rp11): r1, showcons t1-t3, over-constrained, sketch-
    dimension-edit, far-line hover MATCH; 9 hover seeds still 4 vs 3 entities at s26: ours snaps line 2's Midpoint at
    box (-7.5,-4) px on the walk (snap-trace) -> point+MIDPOINT+HORIZONTAL; the 02:28 binary may predate 7.2, or the
    app's cursor is the pixel centre (7.0 px): rp12 running (vibe2 rebuild + hover 3-right + phone-stand, task log
    ~/tmp/skasm/b39.log, out vibe2 ~/tmp/skasm/rp12). If rp12 still snaps: midpoint box reach must be < 7.0 and >
    5.9 (sk28 woken) -> try 6.5/7.5. Detached on vibe2: ~/tmp/skasm/rp1110.sh (log ~/tmp/skasm/rp1110.log; rp11 done,
    rp10 waits for the slot, uses vibe2's ~/agents/skasm-mac binary = rp12's fresh build): read rp10 for (jj) spline
    -> Construction lit (ours lights only all-construction selections), (ll) model edge (28,0) no pick in live (but
    live DOES pick the block's x=40 edge in circle-centre-to-model-edge: don't blanket), offset-pick-hexagon, (mm),
    phone-stand. CIRCLE-SNAP-REACH: all open cases covered (rim-1-off-edge in apply_external_snap; 2p1 now) -> close
    the row after rp10. Equal 2 circles: live2's ss-sketch-equal-two-circles (r 5.196 both) not on main yet: replay
    when it lands (first pick drives, as ev1211). (kk) trim-spline refs: live2 answers as (yy) after its compaction.
    Then (m) hover-state-matrix, (s).
  - 12-15 03:05: skasm-mac = 871312cd2d (KEYS, queued earlier, not yet landed) + 5f7a498868 (local, NOT
    queued): Dimension placement with picks and Show constraints ON is a tile press on the tile itself (scene tool_down
    + psui glyph mouse_down: placing_dimension() ignores the margin), cutoff withdrawn (no code cutoff existed);
    solver Analysis.over: a solve reusing the drag-kept analysis keeps a redundant dimension Overconstrained
    (over-constrained s84 MATCHES in rp9); inference in_mid: a midpoint reaches 7.2 px on screen (hover seeds
    s24 walk 7.5 px off, sk28 5.9 woken); ui_script walk moves floored to whole pixels; r1 seed pins
    show_constraints true (live2 d5a5e45ffb didn't pin r1). Mac t30 GREEN (clippy; model-core 158, scene 485,
    sketch 58/242, psui 1242). NEXT: read rp11 (vibe2 ~/tmp/skasm/rp11, log ~/tmp/skasm/rp11.log: r1, showcons
    t1-t3, over-constrained, 10 hover seeds, sk28, sketch-dimension-edit); if green-ish run land.sh from skasm-mac
    (folds the KEYS job). Then rp10 (~/tmp/skasm/rp10.sh: live2 probes (ii)-(mm) + hover-state-matrix (m)).
    Open: (jj) spline click lights Construction (KFkC: check ours' selection at session-sketch-2 s97 in rp10);
    (kk) trim-spline live adds trimCoi+startSnap+endSnap but the probe has no point refs: ask live2 for refs;
    (ll) model edge (28,0) no pick in live; (mm) end onto middle: MIDPOINT only (check rp10);
    cn180/cn195/sk35/sk28 step 1 'Sketch plane' field ok vs ours error = recording era (pre 12-11 takes), not
    behaviour. Lead 12-15 03:0x adds: (a) bracket-variables s195 '#hole' = already handled by the seed's ours
    override (type "hole": Playwright sends '#' unshifted, ours reads it as the Left view key), in 871312cd2d;
    (b) phone-stand s15-17: live PERPENDICULAR, ours VERTICAL (not started).
  - 12-15 00:5x: the 12-15 00:12 block's uncommitted work is COMMITTED + QUEUED (one commit d370962eb4-ish
    on origin/main, KEYS TICKETS row deduped into qa's row [x]); t26 green: clippy, scene 484, sketch 57+241, psui 1241;
    the hover hypothesis assert PASSED in scene (the replay's walk differs from the test's), kept. The 10-stack had
    landed already. rp8 done (vibe2 ~/tmp/skasm/rp8, log ~/tmp/skasm/rp8.log): read it first.
    NEW TOP OF QUEUE (lead, DECISIONS d31007f52e reverses 2425ed3499): REMOVE the Dimension "no dimension within 29 px"
    cutoff: it was a hit on the line's constraint tile (Show constraints ON on the main account). With it OFF (default)
    live places at 10-44 px, 3/3 takes (ev1214-probe-dim-cutoff-showcons-t1..t3, queued d7d68a33); with Show
    constraints on, a placement over a tile hits the tile as live. The r1 seed (08:27) was recorded with it ON.
    Then: rp6 over-constrained s84, (jj) Construction lit on a spline selection, (kk) trim-spline 3rd COINCIDENT,
    below-profile s25 missing-span tangent, still-duplicate TICKETS rows HOVER-WOKEN + DRAG-END (2 each on main).
  - 12-15 00:12: skasm-mac has UNCOMMITTED on top of the queued 10 (rebased on 97581a69e4):
    KEYS-WITH-SELECTION (1)-(3) coded + tests (equal_mover circle rule; Offset preselection one_chain toast; tool_down
    clears line_ends; Escape out of Offset clears the selection like Mirror; equal_changes_the_bigger test: circles
    small-first only); circle rim takes an edge-MIDPOINT snap as TANGENT (apply_external_snap; rim-1-off-model-edge);
    Fillet: a point clicked with a curve picked joins the selection, no preview (corner_click; fillet-glyph-tile-r1
    s24); bracket seed '#hole' steps get "ours" type "hole" (live's runner sends '#' unshifted; ours binds '#' = Left
    view); TICKETS KEYS row [x] + CIRCLE-SNAP note. ALSO a hypothesis assert in a_line_left_from_its_end_doesnt_wake
    (constraints count 1: no MIDPOINT with line 2's middle): EXPECTED TO FAIL -> drop it before committing unless fixed.
    t25 (Mac) green before the rim/fillet/assert edits: clippy, scene 483, sketch 57+241, psui 1241. t26 (Mac,
    ~/tmp/skasm/t26.log) runs with them. NEXT: if t26 green (minus the assert) commit (yekta), rebase non-interactively
    on origin/main, DEDUPE TICKETS (main has 2 rows each of HOVER-WOKEN-START-INFERENCE and DRAG-END-AND-MODEL-EDGE-DIM:
    merge into one), read diff --stat, requeue land.sh from skasm-mac. rp8 (vibe2 ~/tmp/skasm/rp8, 36 seeds incl. the 10
    hover seeds, key seeds, bracket, rim-1-off; NOSHAPE_SNAP_TRACE=1) running at handoff.
    Replays read: rp5 bracket: ours shows "A constraint must involve..." (answer to the lead: yes); diff was the '#'
    view (fixed by override). rp6 3/4: over-constrained s84: dragging the right line clears ours' "Sketch could not be
    solved." + titleState ok (update_conflicts sees report solved after the drag), live keeps error; geometry same:
    needs a model-level test of the drag's re-solve with a redundant 40. rp7: both rclick seeds MATCH; fillet-glyph s24
    fixed above; below-profile-hover s25: ours' circle rim TANGENT to the arc's missing span 3.3 px off (live none; but
    tc586 live tangent on a missing span at 0 px: reach on missing span smaller? no guess); session-sketch-2 s97.
    live2 probes (seeds queued 2529220e, not on main at 00:10): (ii) circle-centre-2p1: live no circle, ours right.
    (jj) s97: a spline selected with no tool lights Construction (recorder tool='Construction'); a line doesn't
    (ev1214-probe-construction-after-spline-click); s125 Offset at (-20,-20) picks the hexagon's right line, no offset
    (-offset-pick-hexagon). (kk) trim-spline: live drops startSnap, adds trimCoi + startSnap + endSnap (2->4); ours
    2->3: find which ours lacks (tools.rs trim_near/apply_interval). (ll) model edge click at (28,0) picks nothing.
    (mm) a line end DROPPED on line 2's middle: MIDPOINT only (not our walk-wake case; the hover-start seeds still need
    a probe of the walk past a short line's middle at ~7 px).
  - 12-14 22:20: skasm-mac stack of 10 QUEUED with land.sh (fold of the WIPs; js_scans_as_live
    dropped per DECISIONS 42ca3ca1fe; rmenu.js -> rclick (10,13) overrides in the two rclick seeds). Green at the rebased
    stack: clippy, scene 481, sketch 57+241, psui 1241 (Mac t23). Replays rp3b (vibe2 ~/tmp/skasm/rp3): drag 1p5/2p5,
    circle-centre-to-model-edge, arc-dimension-type-enter, hover-state-matrix 367/367 match. Open: trim-spline s47
    (geometry/derivatives exact; live 4 COINCIDENT vs ours 3, which one unknown: no guess); line-to-model-edge s18
    (live's edge click picks nothing); above-it s26 (midpoint wake on walk); session-hover-on-selected s35;
    session-boolean s60; session-sketch-2 s97: live Construction on a spline click (13 other seeds: None; one-off,
    report to lead, needs a probe) and s125 Offset picks JF1 in live (a selection id; what it is unknown, probe).
    Pending runs (vibe2 slot, behind a bool gate): rp4 (~/tmp/skasm/rp4.sh, the rp2 43-seed set: check the toolbar
    seeds after the ends' VERTICAL), rp5 (bracket-variables, now on main as 6fc4252c18: check '#hole' typed as
    shortcuts -> Equal -> Enter "A constraint must involve something from the sketch."), rp6 (sessions p+s: over-
    constrained, driven-dimension, dimension-angle-radius, -distance-edit).
    NEXT (qa P3 EV1212-SKETCH-KEYS-WITH-SELECTION, traced, not coded): (1) equal_mover for two circles: the FIRST
    pick kept unless its centre is held (Origin/fixed) and the other's isn't (fits sk35, ev1211, cn180, cn195,
    cc206, key-e); lines keep bigger-changes. (2) apply_preselection Offset: curves not one chain -> toast "Can only
    offset a single chain at once.", selection kept, no pending (two-lines-select-then-key-o). (3) tool_down: a press
    outside the Line tool clears line_ends (q-then-new-line; toolbar-off none; escape-twice keeps). Then qa P2
    CIRCLE-SNAP-REACH drag 1p5 outside rim, sessions (p)/(s) from rp6, (k). live2's 8c42968d converts the 3 js seeds
    to plain steps (relay live2-c153-0750.md "added 22:0x"): replay them. HELD: "Dimension ignores a clicked line in
    the oblique view" drift (lead: don't port yet).
  - 12-14 16:5x: skasm-mac local, NOT queued: + 6a33ea47bc (left_end only on a walk <= 15 px: the snaps
    matrix jumps from the setup line's end to its middle; trim_at reach 6.5 px; sketch inference band edge slack 1e-9:
    live takes HORIZONTAL at exactly 7.5 px, EV1212 two-crossing s9 + session-hover-on-selected s29) + e0ae1f5fbb (qa P3
    ARC-RADIUS-DIM-SOLVE-SHIFT: scale_for_edit's box leaves arc/circle centres out, takes curve extents). Sketch 241 +
    scene 478 + psui 1234 green at e0ae (Mac t5-t7). Replay rp2 (vibe2 ~/tmp/skasm/rp2, ~/tmp/skasm/rp2-cmp.txt):
    25/39 (was 18); two-crossing matches. Open: rpcons toolbar solve geometry at s39/40 (6 seeds), rclick-menu seeds (js),
    trim-spline (seed s29 is a js scan12click; ours trims with an extra cut -> 2 bad pieces; scene test now draws the
    spline with the Spline tool, uncommitted, running), hover 1p75 L/R (ours wakes line 2's short-line midpoint passing
    7.2 px from it on the walk; live doesn't: harness path or mid square?), 1p5-above, circle rim/model edge, 2p1,
    placement-distance s50 focus. Not yet replayed: then-end-above-it (qa l2c04), session-hover-on-selected,
    session-boolean, session-sketch-2, qa P2 DRAG-END-AND-MODEL-EDGE-DIM (4 seeds e22843bc1f). Queue after: (m)
    ev1214-sketch-hover-state-matrix (landed), (p) over-constrained 8abd6fb0, js-step seeds -> ours overrides
    (DECISIONS 42ca3ca1fe; drop 3d30c3268a js_scans_as_live then; non-mapping list to live2), P3 arc done.
  - 12-14 13:36 (context cap): skasm-mac local stack grows: 36fed9c589 + f3e4be972d (WIP, fold before landing):
    left_end (a line isn't woken by a walk off its own end, only while clicks are empty; also when the last cursor was on
    the end: the app's Escape leaves no hover); same-way VERTICAL skipped when either new point already has a point
    VERTICAL (rpcons toolbar 11 seeds + placement-distance setup); constraint_glyphs empty in Tool::Fillet (d551dcb6b5);
    circle centre alone + Delete keeps the circle (qa P2 DELETE-CIRCLE-CENTER); u with only own non-used curves selected
    -> USE_NOT_PROJECTED, selection cleared, no tool (qa P3 KEY-U-OWN); tests for each. A "was_on" point-wake block was
    tried and dropped (broke 2abf6100 + 7799c1fec6: live wakes the end point on the glide, not the line).
    Test run t3 (~/tmp/skasm/t3.log) in flight: earlier run had scene 476/477 (new trim_takes_a_splines_part... panics,
    see backtrace in t3) and snaps matrix line/from-a-line/perpendicular/150,300 moved (fixed by clicks.is_empty()).
    Two scene tests to drive open diffs: a_plumb_end_7p4_px_off_the_origins_level (EV1212 two-crossing s9, ours 7.4 px
    no HORIZONTAL) and the spline trim (ours no hover/trim at 6.05 px; check meets_nothing / psui trim_pick_at).
    NEXT: t3 green -> app build (Mac) -> 39-seed replay via vibe2 slot -> land stack (fold WIPs, reword e16fcc02d4,
    3698cca994) + TICKETS (2 qa P2 + 2 new qa rows). Then: rpnext diffs left (1p5-above: live's start levels with line 2's
    end woken by the hover glide 236 px away; circle rim tangent to model edge = new inference; 2p1 needs live2 sweep),
    psui r11 p2 relays (session-boolean s59 circle dragged (0,0)->(8,0) live +TANGENT; session-hover-on-selected s29 line
    on Front (50,2)-(70,2) live +HORIZONTAL, likely same as EV1212 missing HORIZONTAL), then session (k) 917bbff2
    ev1214-session-sketch-2 (Slot needs a curve, split buttons rename to last tool, Offset pick+Enter 5 mm / click clears,
    spline still selected: Construction active, c draws construction circle).
  - 12-14 09:52 (context cap): skasm-mac rebased on origin/main (09:4x), local, NOT queued, in order:
    644e5151b3 ellipse Trim test; a4f15bb0b2 corner drag snap; 02043669de model_edge_at nearest; f19ccafe22 Perpendicular
    reach past a line's end 20.2 px (fillet-separate-lines s18); 3d30c3268a run.py js_scans_as_live (a js step with
    js.hit.p -> click/hover at that px; test_compare); 60b891eca5 fillet/chamfer (second corner that can't take R:
    selected silently, Enter makes the rest + FILLET_INVALID message, no box; smooth line-arc joint: picked, Enter
    nothing (Sketch::smooth_corner); line+arc chamfer, arc end at chord d); e16fcc02d4 "WIP nearer model edge
    (unverified)" = psui unhovered_snap `nearer` + test (debug prints REMOVED): reword/fold once the replay confirms;
    bf1008d50a a line isn't woken by a move off its own end point (qa P2 EV1213-SKETCH-HOVER-WOKEN-START-INFERENCE
    1p75-right + draw-far; test fails without). Scene 472 + psui 1233 + sketch pass, clippy clean (Mac, before bf10).
    UNCOMMITTED: inference.rs test a_plumb_end_7p5_px_off_the_origins_level_takes_it (passes w/o change: qa P2
    EV1212-SKETCH-FIRST-LINE-MISSING-HORIZONTAL two-crossing-lines s9 live end snaps to the origin level 7.5 px away,
    ours 2.0652; the sketch crate does it, so the app's ctx differs: read the replay's UI-DUMP step 9).
    RUNNING (local task, log ~/tmp/skasm/rpnext-run.log): waits for rpdbg (~/tmp/skasm/rpdbg-run.log, DRAG-SNAP lines
    from the old debug binary b207 for the 2 corner seeds), then builds b208 on vibex9 and runs ~/tmp/skasm/rpnext.sh
    (39 seeds: rpcons 16 + placement-distance + 4 hover-first-line-start + 6 fillet diffs + 2 js hover seeds +
    two-crossing-lines + 2 corner + 7 circle seeds; output vibex9 ~/tmp/skasm/rpnext). rpcirc's own run was dropped
    (folded in). Fillet replay 11/17 before these fixes.
    TODO: (1) live2 glyph answer (relay file): in the Fillet tool live draws NO constraint glyph tiles: hide glyphs
    and their hold margin while Fillet is on (two-sides-click s22; seed ev1214-sketch-fillet-glyph-tile-r1, lands with
    live2's batch); picked line band +-4 px, 11 px nearest a corner go to the point. (2) hover 1p5-above-its-y: live's
    start aligns with the LAST line's end 236 px away (7 px off level) - LAST_LINE_END_PX 15 limit is refuted there,
    but unlimited breaks 4 scene tests (2abf6100, tool-off-on, strokes, 8c9300b7b7): find what differs (dump).
    (3) flange session: live's Undo button is off whenever ANY dialog opens (sketch edit, Extrude, Pattern, Fillet,
    Chamfer) until its first change; ours = doc can_undo (app-core doc_model / ui_script "undo"): cross-dialog, tell
    the lead who owns it. (4) then land the stack (squash WIP), TICKETS rows for the two qa P2s.
  - 12-14 09:00 (context cap): 88e3df3482 LANDED. skasm-mac rebased on main, local NOT queued:
    24815d49ba ellipse Trim test; 13e24cb242 corner drag snap + psui test a_line_end_dragged_near_a_model_corner
    (fails without; scene 468 + psui 1231 pass, clippy clean); 39c22ce5a5 model_edge_at nearest on screen + test.
    UNCOMMITTED (diagnosis): psui sketch.rs unhovered_snap `nearer` (hovered GPU edge vs plane_edge_snap: the plane one
    if a different edge >1 px nearer on screen: the APP path of face 2p5, model_edge_at isn't used there); test
    a_level_line_end_dragged... (slow_sketch); TEMP debug prints DRAG-SNAP/DRAG-UP + cursor_dbg/drag_snap_dbg (REMOVE
    before commit). rp62 with 13e24cb242+39c22ce5a5 in the app: still drag-corner 39.167 and 2p5 40.0 (tests pass,
    app doesn't). Debug build b207 + `~/tmp/skasm/rpdbg.sh` (2 seeds, output ~/tmp/skasm/rpdbg-run.log, task log
    vibex9 ~/tmp/skasm/rpdbg) queued: read DRAG-SNAP lines to see why the corner isn't taken.
    Queued on vibex9 (chain ~/tmp/skasm/chain207.log): rpfillet.sh (17 fillet/chamfer/trim seeds incl. 10b6eccf) then
    rpcirc.sh (qa P2 EV1213-SKETCH-CIRCLE-SNAP-REACH 74dbf4e4b5, 7 seeds). Circle analysis: line-end rim TANGENT
    diffs were fixed by c852e58abf after qa's green; 1p7-right: live doesn't snap the centre at 6.7 px with it LEFT of
    the pointer (our 6 px left reach should hold: why ours snaps = check dump); 2p1-left: live makes NO circle with the
    rim 4.1 px from the centre, makes one at 5.1 px (1p7-left): min radius between, needs a live2 sweep before
    porting; face rim-1-off-model-edge: live lights the edge (2 px) and pulls r to tangency, ours no snap.
    Fillet key timing checked: typed "2" 1.5 s after the click, no field focused in live (no box before Enter: port
    as is); 2 corners + Enter fillets only the first in live (clicks 2 s apart: not timing; conflicts with
    sketch-tools-1123 "another corner adds its own": treat as live shortcoming unless the lead rules otherwise).
    After: ~/tmp/skasm/rpcons.sh (16 seeds: 09bd4a5f constraint toolbar/rclick, 364d0f99 undo, fbccbbf3 dimension
    box: run once both on main). Lead ruling: Ctrl+Shift+Z stays redo in sketches. Read
    /root/lead-scratch/relay/live2-c153-0750.md (c152 dim-box claim void -> fbccbbf3; undo disabled in sketch edit
    in the flange session; the no-hover Dimension pick not ported).
  - 12-14 04:50 (context cap,): 88e3df3482 QUEUED (lead reports). skasm-mac local, NOT queued: afa428c847 test
    ellipse far-part Trim (live2 15900c7f; passes) + UNCOMMITTED corner drag snap (psui sketch.rs drag move:
    plane_vertex_snap before model_edge_at; release takes ExternalSnap::Vertex too; scene set_drag_external accepts
    Vertex, drop_onto_external Vertex -> Drop::Merge). App build b204 on vibex9 was running (~/tmp/skasm/b204.log);
    then `ssh vibex9 bash -s < ~/tmp/skasm/rpface.sh` (9 face seeds). Needs: drag-line-end-near-model-corner -> (40,30)
    COINCIDENT; then scene/psui tests (a test for the corner drop), clippy, commit, land.
    rp62 (vibex9, 04:4x): all 39 match; face seeds 5/9. Open face diffs: (a) line-start-2p5-off-model-corner: live takes
    the TOP edge (3.55 px on screen) and ours the RIGHT edge (4.88 px): the hovered model edge is chosen by depth/order,
    not screen distance (face map fit: screen = x*(3.157,0.910) + y*(1.811,-1.568) + (1082.2,487.4)); corner reach
    already right (2.0 = 7.0 px box in, 2.5 = 8.8 out). (b) dimension-circle-centre-to-model-edge s25 radius live
    3.73 / ours 4.96; (c) dimension-line-to-model-edge s18 selection live 0 / ours 2. live2 answered: 'r' is always
    Centre point rect, 'g' Corner (= ours); stepped/jump circle Offset takes confirm 88e3df3482.
    NEXT after that: live2 sketch FILLET seeds (be0c2190, 26a2360f; 12 seeds, lead relay): corner fillet r 5 + RADIUS
    dimension, a point kept at the old corner; 2 sides or 2 separate lines fillet (trimmed/extended); radius typed
    before Enter ignored, after Enter applies as its own undo step; preselection/box selection dropped when the tool
    opens; 2 clicked corners + Enter fillets only the first; Escape before Enter keeps nothing; tangent line-arc joint
    no fillet. CHECK the seeds' key timing before porting "typed before Enter ignored" and "only the first corner"
    (may be recorder timing or live shortcomings).
  - 12-14 04:27: 56db0680 LANDED (as 6934833161; bed4b28189 as eba0004937). QUEUED 88e3df3482 from skasm-mac (scene
    only; scene lib 468 + clippy green on vibex9): (1) tests, ours already matched: woken midpoint's point reused;
    hovered point's level line reaches 7 px above and below, not 8 (live2 7799c1fec6 line2-end-then-start-*-its-y,
    first-line-start-then-end-*-below-its-y: the "6.4/7.2 px" were mm x 3.6, live clicks whole pixels: no fit needed);
    Trim on a circle's top / a line inside (centre on the line a boundary) or outside a circle (aligned start kept as a
    point) / lone circle / arc right part (f5e3c128); Trim of a rectangle's top stub and top right part, Offset of one
    rectangle side (479565c6; live's corners are COINCIDENTs, ours shared points: counts differ, structure same).
    Offset Enter: copy 5 mm + LINEAR 5 + box focused (= commit_offset); typed "3" ignored (otf None in Offset).
    (2) CHANGE: a click in space places a CIRCLE's offset as previewed, 5 mm out (offset_follow removed; live2 ev1214-
    sketch-offset-circle-pointer-inside/-outside at rest, hover []). The old sketch-offset-circle-inward (copy at the
    click) had the circle still in live's hover list after a jump: its replay now mismatches. Asked live2 for a
    stepped no-rest take (ev1214-sketch-offset-circle-click-inside-stepped) and whether 'r' = last-used rectangle
    (live2's 'r' gave Centre point; ours Corner) - read their answer before porting anything.
    NEXT: face-sketch seeds (1e70f6dc, 844cbf3e: isometric face; best compared by replay), rp62 (~/tmp/skasm/rp62.sh,
    add the 9 ev1213-face-sketch-* as G4; needs an app build on vibex9). Then live2's coming Offset dimension edit,
    spline/ellipse Trim.
  - 22:22: fa4c4afb LANDED as 8064006bc7 (cube law). skasm-mac = ONE local commit fdfa155ae2 (rebased on origin/main,
    replaces 019222ec9d) + UNCOMMITTED edits; nothing queued. Contents:
    PARALLEL: end offset at the new line's end <= PARALLEL_REACH_PX 8.0 (asin(8/len_new), cap 7.5 deg); no PARALLEL from a
    woken line under PARALLEL_MIN_PX 58 on screen (fits ALL live2 takes: yes 5.3/6.5/6.6/7.6 px, no 8.7/9.4/11; 40 px ref
    never, 18212f97). Walked test now 6.13 yes / 7.04 no (the seeds' real angles); new test
    parallel_to_a_hovered_line_reaches_8_px_as_live2_733b98ab19; snaps matrix wake/sketch-line/parallel (7., Some(9.)).
    Uncommitted: left_ok = target may sit <= 6 px to the pointer's LEFT (POINTER_RIGHT_SHORT_PX 1.5; 7.5 elsewhere) for
    in_point, circle/arc OnCurve and the tangent-point snap (centre 1.6 right yes / 1.93 no, rim 1.5 yes / 1.75 no:
    2398c1a3, 33962d4c; drags 4c55fbd4/046171e6 fit too); 7 snaps-matrix rows probed (1,0) -> snaps 5.5 not_from 6.5
    (arc-centre, arc-midpoint, circle-rim/outside, circle-centre, point, spline-through-point, arc-end); woken-circle
    TANGENT only when the line reaches past the tangent point (line-end-1p75/2-outside-circle-rim). Tests added:
    rim_and_centre_reach_as_live2_2398c1a3, drag_and_corner_reach_as_live2_614f16bf (drag ends compared to each other).
    mt163 (vibex9: sketch + scene) was RUNNING at handoff: read ~/tmp/skasm/mt163.log. Then clippy -D warnings
    (Linux, vibex9) + psui lib on ymini2, amend into fdfa155ae2, queue from skasm-mac. Last full psui (mt156): only
    the snaps matrix failed (5 rows, fixed since; mt159 snaps 9/9 ok).
    NEXT after that: live2 L2 eq 2abf6100 (ev1213-sketch-*hover*-end-*): a hovered point (0.8 s) aligns a line end
    clicked 0.5 off it (VERTICAL to a line start, HORIZONTAL to a circle centre); no hover none; with hover the START
    also went level with line 2's end 1.8 below. Face-sketch seeds 1e70f6dc/844cbf3e (corner 2.0 yes / 2.5 no, edge
    MIDPOINT 1.0, Dimension line+model edge = LENGTH, Use projects loop, rim click 1 off an edge TANGENT). rp62 replay.
  - 20:20: fa4c4afb still QUEUED. 6th commit 019222ec9d LOCAL in skasm-mac (not queued): unwoken TANGENT for a
    circle the line clears by <= NEAR_TANGENT_PX 2.5 (0.3 mm yes, 1 mm no: fb48cd75, bc5d877260 e); in_point a pixel
    shorter to the pointer's right (1.93 right no, 2.03 left / 1.9 up/down yes: bc5d877260 d; sketch unit test
    updated); last_line_end (set by Escape on Line, woken for the next drawing tool's FIRST click within
    LAST_LINE_END_PX 15: 3 mm off -> HORIZONTAL, also for a circle centre; not an earlier line's: bc5d877260 a/c,
    a059d07bdf); PARALLEL floor 1.07 deg; tests line_end_reach_as_live2_dfa656df68, snaps_one_and_a_half_off_a_line_end
    (cac37bac66: rect corner + tangent 3pt arc, ours shares the end point, no COINCIDENT), snap_reach 1.93/2.48/left/up.
    mt150 green (scene 456, sketch 56), clippy152 -D warnings clean. psui mt147 on vibex9 was STILL COMPILING (log
    ~/tmp/skasm/mt147.log, started before the last test edits): rerun psui before queueing.
  - NEXT (fix forward): PARALLEL REFUTED: 48000/len^3 and the floor are wrong. Live2 8241cc4ffd: 76 px ref 5 deg yes, 7/8
    no (the 72 px 7 deg came from the WALK wake, 0464861b3e: different mechanism, keep its test); 250 px 1 / 1.5 deg
    yes, 2 / 2.15 no. Fits len*tan(theta) <= ~7-8 px (constant end offset, maybe the 7.5 px box); whose length (ref vs
    new line) from live2's clean 40 px retake (3/5/7/8/10/12 deg, running). Conflict: snaps matrix row
    wake/sketch-line/parallel (150 px, 3 px no) must move to the live numbers. Then queue fa4c4afb+019222ec9d+fix from
    skasm-mac (requeue folds fa4c4afb).
  - OPEN: circle centre 2.2 right / 2 up of a centre (7.9/7.2 px) lands on the RIM in live, ours the centre via
    square_point_snap (DRAW_POINT_SQUARE_PX 7.2 pixel square; sub-pixel); 4 mm-off line end gives nothing (ok).
    New live2 seeds since 19:2x: dfa656df68, 18689faab5, 4bcb675fd2, bc5d877260, cac37bac66, 8241cc4ffd. Also cac37bac66:
    selected line, tool off: hovering its own end 85 px, other line middle 345 / end 97 (renderer, with tool-on sizes).
    rp62 replay still to run (app build; ymini2 back since 19:39, vibex9 for replays).
  - 19:29: 98a52e1f LANDED (main had it: land.sh skipped the 4 cherry-picks). 5th commit QUEUED fa4c4afb: woken_curves
    (a hovered LINE stays woken across set_tool, points don't, 06d42861cf); inference.rs PARALLEL to a woken line
    reaches PARALLEL_REACH_PX3=48000 / len_px^3 rad (cap 7.5 deg): 7 deg yes / 8 no at 72 px (0464861b3e), 2 px yes /
    3 no at 150 px (snaps matrix wake/sketch-line/parallel, green); scene tests for L2 dr, 55afb12348, 86f7f17f,
    fb48cd75, 8c9300b7b7, the hovered-line wake and the 7 deg PARALLEL. mt140 green (scene 454, clippy 0); the full
    psui run was before the length^2 change (only the snaps matrix re-run): if the land queue fails psui, look there.
  - OPEN from live2 (each needs a fix + its case back in the tests): (1) a 45 deg line 0.3 outside tangency takes
    TANGENT with NO hover (fb48cd75 3834cc9b56; ours only from a woken circle); (2) a circle centre 2.48 mm right of
    a centre: live nothing, ours HORIZONTAL (but a line start 3 mm off a line END takes HORIZONTAL in live, 4 mm
    nothing; a059d07b); (3) live2 035d6163 + 2c82727a: with Line or Circle tool on, hovers draw bigger (line middle
    448 px vs 349 tool off, end 209 vs 97, rim 487, centre 260; Dimension = tool off): renderer change, seeds
    ev1213-sketch-line-tool-on-hover-*, -dimension-tool-hover-*; (4) live2 still running: line end 1.5/2.5 mm outside
    a rim, 1.5 mm off a line interior -> DONE in live2 dfa656df68: a line end 1.5 outside a rim snaps on (COINCIDENT),
    2.5 doesn't; a vertical line end 1.5 above a line's interior snaps on (COINCIDENT + VERTICAL): add both cases to
    snap_reach_as_live2_8c9300b7b7 (ours' 7.5 px curve reach should match). (5) a centre 1.93 mm (6.95 px) right of
    a centre: live no snap, ours snaps (live's point square -7..+6 px, hover-pick-1120? ours ±7.5 in inference's
    in_point); line start near a line END: 2 mm snaps, 3 mm HORIZONTAL to the end, 4 mm nothing (a059d07b). Then rp62 (replay the 39 live2 scenarios, ~/tmp/skasm/rp62.sh).
  - 16:41 LAND FAILED at precheck clippy: after land.sh's rebase (skasm-mac now 0418431b4b on main, ahead 4) the
    psui lib TESTS don't compile (1 error, likely a main change to a helper my sketch_keys_feel_tests.rs uses).
    Error being fetched: background clippy (task output only; rerun if lost): `tools/tiers/rb.sh bash -c 'cargo
    clippy -q -p noshape-part-studio-ui --all-targets 2>&1 | grep -A12 "^error"'`. Fix, amend the top commit,
    psui sketch_keys + clippy, land.sh again. MACS OFFLINE since ~15:05 (lead): rb.sh falls back to vibex9 itself
    ("ymini2 unreachable"); else NOSHAPE_RB_HOST=vibex9 (vibe2 if vibex9's queue >= 2).
  - Live2 L2 dr (land a59600cb), check ours + test each: a circle centre clicked 0.36 off an existing centre snaps
    COINCIDENT (not CONCENTRIC); hovering a circle centre wakes VERTICAL for a line start above it; a line end 0.3
    off another line's interior gets COINCIDENT with no hover.
  - 16:29: mt134 GREEN (vibex9: scene 447, psui 1208, clippy 0); 4th commit made and land.sh run from skasm-mac
    (stack of 4; check `git -C .../skasm-mac log --oneline -5`). Live2 55afb12348 (seeds ev1213-sketch-hovered-*,
    -line-started-on-line-2deg-off-perpendicular), check ours + a test each: (1) Line on, rim hovered 0.8 s, a line
    0.3 outside tangency -> TANGENT (end moves); (2) a line's MIDPOINT hovered, new line started above it -> a sketch
    point at the midpoint (MIDPOINT) + VERTICAL to the new start + PARALLEL; (3) no hover, a line started on another
    line's interior 2 deg off perpendicular -> COINCIDENT + PERPENDICULAR; (4) never EQUAL (similar length after a
    hover, or a 2nd circle after a rim hover), no COLLINEAR on an extension (live: HORIZONTAL to the end + PARALLEL).
  - 16:04 WAKE DETAILS (live2 06d42861cf, seeds ev1213-sketch-backwards-3deg-*, -third-line-after-hovering-first-
    then-second): a 0.2 s hover on a line's middle wakes it for PARALLEL; hovering a second line later doesn't cancel
    the first; a LINE's wake SURVIVES Escape and l again (ours' set_tool woken.clear() from the keeps-nothing rule
    clears lines too: keep woken LINES across Escape, drop only points? check the seeds' order: hover before or
    after the Escape); hovering a line's END wakes the point, not the direction: the new line gets VERTICAL to that
    end (start x 30.57 -> 30.01), not PARALLEL. Reconcile with ae84c8d6db (no woken point survives a line's end).
  - 15:52 CORRECTION (live2 4ab24cfd81, seeds ev1213-sketch-*-after-hovering-*): separate-line PARALLEL /
    PERPENDICULAR come from a HOVERED (woken) line, NOT the last drawn line. Line tool on, hover the first line's
    middle 0.8 s, then draw: 3 deg off after an unrelated line -> PARALLEL; 3 deg off right-to-left -> PARALLEL (END
    moves, start kept); 2 deg off perpendicular, not touching -> PERPENDICULAR. No hover: nothing (also nothing
    against the last drawn unhovered line). The earlier left-to-right 1-7 deg PARALLELs: the pointer started at the
    first line's END (the previous click), which seems to wake that line. So: ours' ctx.woken already does
    hover-woken PARALLEL/PERP (inference.rs ~640-680); check the 0.8 s rest wakes a line in ours, that a pointer
    resting on a line's end (its last click) wakes the line, the 7/8 deg bound, and that unwoken separate lines give
    nothing. The next item's "only the LAST line" reading is superseded.
  - 15:42 NEXT after the mt134 commit (live2 0464861b3e + 2a883c2200; seeds ev1213-sketch-second-line-*,
    -third-line-*, -drag-free-end-*): PARALLEL for SEPARATE lines: first (10,5)-(30,12); a second line from (12,20)
    drawn the SAME direction 1/3/5/6/7 deg steeper gets PARALLEL (end moved, start kept), 8 deg none; drawn
    right-to-left none; a third line 3 deg off the FIRST after an unrelated 2nd line: none (only the LAST line, like
    the VERTICAL rule: extend line_ends to a parallel candidate, angle < 7.5 deg). Separate lines 0.5 or 2 deg off
    perpendicular: NO PERPENDICULAR. Fit with the chain cases (5-point chain: last segment PARALLEL to segment 2,
    ~/tmp/skasm/five-point-test.rs; -fourth-point-at-second-y: only PERPENDICULAR x2). Drags: with that PARALLEL,
    line 2's end dropped on line 1's end / middle / a point along it rotates line 1, adds NO COINCIDENT/MIDPOINT
    (matches the open H,H,V middle case: a dragged point whose line is tied to the target line takes no merge);
    a free line start onto the origin adds COINCIDENT; a circle rim dragged to a line start only changes the radius
    (no constraint). Tests per seed, then a full run, a 5th commit (or fold into the 4th if not yet queued).
  - 15:06: mt133 scene 447 green except the five-point test; the Mac link dropped in psui. The five-point test is
    set aside in ~/tmp/skasm/five-point-test.rs (ours now gives NOTHING there: the wake fix removed VERTICAL and
    PERPENDICULAR, but no PARALLEL to the non-adjacent 2nd segment: chain segments aren't woken lines for
    inference.rs's parallel loop (ctx.woken). Waking them risks a PARALLEL in -fourth-point-at-second-y where live
    gives only PERPENDICULAR x2: fit both). FULL RUN mt134 (~/noshape-host/skasm-mt134.log) on the tree without it:
    if green, COMMIT + land.sh from skasm-mac (step 1 below), report to the lead.
  - skasm-mac UNCOMMITTED (4th commit for the queued stack) grew; full run mt133 (~/noshape-host/skasm-mt133.log,
    scene + full psui + clippy). If green: commit (yekta), `git diff --stat` (2 files: sketch_mode.rs,
    sketch_keys_feel_tests.rs), land.sh from skasm-mac. mt129 was green before the last 3 items below.
    On top of the 13:40 list:
    a. LEAD/LIVE2 2c8f8ecd87 + 1ccf3e4d40: the next stroke drawn the SAME WAY with both points within 0.5 px of the
       last line's points' x takes ONE point VERTICAL (put on the starts; live hides the pair). line_ends field: kept
       by Escape (cancel_step restores it after set_tool) and by the tool staying on; dropped by the Line button /
       another drawing tool (set_tool). Test a_line_drawn_the_same_way_over_the_last_ones_points_takes_one_vertical
       (11 takes). This should fix rp62 s16/s19 (two-selected-click-one-again, construction-mode-two-lines-l-again).
    b. Chains (live2 0d7bf4d745, e6ca3bf75b): UI tests a_line_chain_takes_no_point_alignment_within_it (7 cases),
       a_chain_closed_on_its_first_point_keeps_the_tool. Fix: the point a Line chain just placed under the pointer
       isn't woken (snapped-wake in pointer_move skips chain_end), so no later chain point aligns with it. Scene test
       a_five_point_chain_ends_parallel_not_aligned (live: PARALLEL only) — NEW in mt133, may fail on the PARALLEL
       (ours gave PERPENDICULAR+VERTICAL before the wake fix; parallel to a non-adjacent chain segment may be missing).
    c. Drags (live2 e6ca3bf75b): scene drags_onto_points_as_live2_e6ca3bf75b (level-with-start no H; centre onto a
       line end; H,H,V lines: end onto the other's end adds nothing). OPEN: onto the other line's MIDDLE live adds no
       MIDPOINT (both lines read 10.19..20.1); ours adds MIDPOINT. Wait for live2's free-end drags (end, middle,
       interior, origin, rim onto a line start) and fit both together.
    d. Arc case in shapes_started_on_sketch_points_take_live_constraints: third point (20,25) (the harness zoom put
       (20,12)/(20,6) inside the semicircle / middle snaps).
  - Then: rp62 after the land; qa note; older queue (13:40 block).
- 12-13 13:40 RESUME HERE (older).
  - Queued stack 2f9022fc06/75b368d1e0/00844c8da6 (not on main at 13:15). A 4th commit goes on it in skasm-mac once
    mt128 (~/noshape-host/skasm-mt128.log: scene, psui, clippy) is green; if this block is all you have, check
    `git -C /root/projects/noshape-wt/skasm-mac status` (uncommitted = mt128 not yet green or not yet committed):
    1. s27: Dimension tool on, a press dragged past the click slop takes its pick back (dim_press in sketch_mode.rs).
    2. LEAD RULING 12-13 13:2x (live2 ae84c8d6db + e144ee5ae2, a565ccec77): ENDING A LINE KEEPS NO WOKEN POINT
       (Escape once, twice, or the toolbar). escaped_woken from 00844c8da6 removed; set_tool clears woken. Tests
       ending_a_line_keeps_no_woken_point + line_strokes_after_a_line_match_live2_takes (6 takes). The 2 tests
       on the old rule deleted.
    3. L2 92-97 key-list UI tests in sketch_keys_feel_tests.rs (drag with Dimension on, undo half-placed shape,
       Backspace/Delete with Line, Enter after 1st click, shift/control click, retyped dimension steps, shapes on
       sketch points). Near-end start case lives in the scene test (UI harness doesn't hover the point).
  - NEXT: rp62 = replay the 39 once the stack lands: ~/tmp/skasm/rp62.sh (out ~/tmp/skasm/rp62, displays 5921-5923),
    app built on vibex9 (NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh, via ~/bin/slot). Expect s16/s19
    (two-selected-click-one-again, construction-mode-two-lines-l-again) to differ again: live has 3 constraints, ours 2;
    live's extra single VERTICAL (both second-line points at the first's pixel x) can't be tied to a pair: accepted
    as unexplained (live2). Then tell qa about the EV1211-SKETCH-A / EV1212-CIRCLE-AFTER-SECOND-CLICK rows.
  - Open: Command-click on the Mac adds to the selection (secondary_key); does live's Mac do the same?
  - Older queue unchanged (see the 10:50 block): used22-dim-used-alone s17, used22-upstream-follow s54,
    sketch-hover-face s25, sc183-fillet-drag-arc s37, SKETCH-USED-RESCORE-1212, om190, SKETCH-CONSTRAINT-PICKS-163-200,
    SKETCH-USE-PROJECT-162-197.
- 12-13 11:50 RESUME HERE (older).
  - skasm-mac (agent/skasm-mac) REBASED on main 11:2x: 0b72ec2a30 (offset copy; main already had its own rim
    no-own-centre fix, took main's side) + batch-91 keys + the 3 fixes below: QUEUED 12-13 ~12:40 as 2f9022fc06/75b368d1e0/00844c8da6
    (mt117/mt119 green: scene 444, psui 1197, clippy clean; old strokes test now set_tool(Select) after each cancel). Re-replay rp61 next.
    Uncommitted on top (backup ~/tmp/skasm/wip-1300.patch, 270 lines), full run mt117 (~/noshape-host/skasm-mt117.log):
    1. Dimension tool on: a label takes a press (click selects, dblclick opens its box, Delete removes it) but still no
       hover light (sketch.rs label hit / LabelHover / on_hover; label_feel test now expects (true,false) for Dimension).
       Tests: a_click_on_a_label_with_dimension_on_selects_it_for_delete, a_double_click_on_a_label_with_dimension_on_opens_its_box.
    2. escaped_woken (sketch_mode.rs): a Line ended by ONE Escape keeps its woken points + chain end for the next drawing
       tool; a 2nd Escape forgets (fits two-selected-click-one-again s16, two-lines-l-again s19, mirror-undo-midway s15,
       revolve-dialog-axis). Old line_inference_matches_live_strokes helper now cancels twice. Test
       a_line_after_one_escape_aligns_with_the_last_lines_end.
    3. Arc3 third click: link_woken_mids returns early (no woken-midpoint point + MIDPOINT; live arc-ends-on-line-endpoints
       s18). Test an_arcs_third_click_over_a_woken_midpoint_leaves_no_point.
    If mt117 green: commit the 3 as one commit, land.sh the 3-commit stack (folds df2986d6's failed job), tell qa
    EV1211-SKETCH-A / EV1212-CIRCLE-AFTER-SECOND-CLICK rows.
  - rp61 (vibex9 ~/tmp/skasm/rp61, list ~/tmp/skasm/rp61.list, 39 live2 sketch scenarios incl. L2 92-97): 30/39 before
    the fixes above. Fixed by them: dimension-dblclick-* x4 (s26 focus), dimension-select-delete s29, two-selected s16,
    two-lines-l-again s19, arc-ends-on-line-endpoints s18 (re-replay to confirm). construction-mode-then-click-line passes.
    STILL OPEN: dimensioned-line-drag-endpoint s27: Dimension tool still on, an endpoint dragged (10,5)->(5,10): live
    selects nothing; ours selects the line (measure Length 30). Look at the Dimension tool's tool_up after a point drag.
  - Tools: ~/tmp/skasm/sdiff.py <outdir> <scenario> <steps,1-based> (on vibex9 tmp/skasm too) prints live/ours state diffs.
- 12-13 10:50 RESUME HERE (older).
  - df2986d6 (offset copy distance + circle rim no centre snap) FAILED land tests 09:31: psui's
    a_circle_from_a_face_rims_centre_is_drawn counted the used rim circle too (ours = live: drawn circle + CONCENTRIC to
    the used rim). Fixed the test to count `!e.external`. UNCOMMITTED in skasm-mac on top of df2986d699, to land as ONE
    stack from skasm-mac (land.sh folds the failed job): that test fix + the live2 sketch-key fixes below.
  - Live2 sketch-key fixes (uncommitted, same tree): scene `construction_shown` (q on nothing/points: shown only while
    the selection is empty or q's own; q turning a selection off stays off while it stays, undo too), `toggle_construction`
    records construction_picked in every branch, `tool_up` ends q's empty-selection mode on a pick (Select tool);
    psui feature_dialog `focus_emptied_plane` returns true when a redo refills the plane (field inactive) and
    draft_undo then focuses the studio (the plane tab stop's focus re-activated the field in render). Tests: new
    crates/part-studio-ui/src/part_studio/sketch_keys_feel_tests.rs (10 tests, mod sketch_keys in sketch_ui_tests.rs),
    scene a_lines_end_above_a_woken_construction_end_is_vertical_to_it (passes). mt113 (full scene+psui+clippy) ran
    BEFORE the tool_up change: rerun psui lib + scene + clippy, then commit + land.sh.
  - Replays rp60 (vibex9, 18 live2 ev1212-sketch-* scenarios; scenario files copied by hand into vibex9's src, not yet
    on main for b80842d991/e4876bf2a0/ce7644e726 = live2-cov branch): 16/18. Left: construction-mode-then-click-line s23
    (fixed by the tool_up change, re-replay), construction-mode-two-lines-l-again s19 (live adds VERTICAL from the 2nd
    line's end to the construction line's woken end; ours woken [2] but inference "Horizontal" only; the scene unit test
    makes the VERTICAL, so app-path difference: trace snap_to_hover/ctx.woken_at at that click).
  - Lead's "c again after a circle keeps the tool" was wrong: live has tool null (turns it off); ours matches live.
  - Runner A/B (rp58a vs rp58b, 37 seeds): identical 29/37, 2129/2428; used22-equal-to-used still fails: runner change
    DROPPED (no decision needed). camera_still + runner WIP saved in ~/tmp/skasm/all-1013.patch (full diff incl. other
    work) / wake-runner.patch + sm-wake.patch + wake-behaviors.patch; not in the tree.
  - NEW live2 findings (lead 10:4x, L2 92-97, live2 handoff 8031e18003), check ours (replay their scenarios):
    (1) c right after a circle: tool off, circle kept (matches). (2) undo with any tool on or a shape half-placed removes
    the last finished shape and ends the tool (rect/arc match). (3) Backspace/Delete with a drawing tool on removes
    nothing, the tool stays. (4) Enter after a line's first click keeps it pending; the next click completes it.
    (5) sketch dimension double-click edits follow the typed-TEXT undo rule: '30 mm' stored, '30' or '30 mm' no step;
    '3 cm', '15+15', '30.0' one step each; same for a circle's diameter. (6) Shift-click toggles an entity in the
    selection; Control-click does nothing. (7) a line started on another line's middle: MIDPOINT + PERPENDICULAR; on an
    endpoint or circle centre: COINCIDENT; an arc on both ends of a line: two COINCIDENTs.
- 12-13 08:52 RESUME HERE (older).
  - Hosts (lead 04:45+): builds/crate tests rb-hosts default (ymini2, no override); app builds for replays on vibex9
    (rb.sh NOSHAPE_RB_HOST=vibex9); replays on vibex9 ~/bin/slot, or vibe2's slot when vibex9's queue is >=2 (DECISIONS
    a30e443a71): scp -q -3 the binary to vibe2:agents/skasm-mac/target/debug/noshape, scripts ~/tmp/skasm/rpNN.sh there
    (copy of rp53.sh), compare with python3 ~/tmp/skasm/cmp2.py ~/tmp/skasm/rpNN <seeds> in ~/agents/skasm-mac/src.
  - LANDED 04:34 ba6e9f89c3 (sc181-cpat-drag-seed). QUEUED df2986d699: offset distance edit moves the copy when the
    source is joined (ev1211-offset-side-dim-edit, qa EV1211-SKETCH-A) + circle rim drops sketch points at its own
    centre (qa EV1212-CIRCLE-AFTER-SECOND-CLICK; psui's b63221c68a did the model-centre half). rp56: both match.
    When it lands: tell qa both rows (TICKETS 6d99e28c5e / ae11d5488c).
  - used22-equal-to-used s16 (edge wake), UNCOMMITTED in skasm-mac, also ~/tmp/skasm/wake-runner.patch (git apply
    on df2986d699): SketchEditor::camera_still (set on CameraChanged; app clears it when the pointer moves >0.5 px on
    screen, ui.sketch_camera_still_at) + scene test; tests mt107 green (scene 442, psui sketch 1117, clippy). Trace
    (rp57) showed the real cause is the RUNNER: ui_script jumps the pointer to live's parked spot only at the next
    click's approach, after n/f, onto the far edge -> rest -> wake. Patch also has a runner change in
    crates/app/src/ui_script.rs "key" arm: before n/f the pointer goes to live_from() when >3 px away. Up to 555 seeds
    use n/f with a different rest (list ~/tmp/skasm/nf-hit.txt). A/B on 37 (35 sampled ~/tmp/skasm/nf-sample.txt
    + 2 used22): rp58a (old binary on vibe2, running at handoff) then rp58b (new binary vibex9:~/tmp/skasm/noshape-b,
    scp to vibe2, run ~/tmp/skasm/rp58b.sh). Then "decision needed" to the lead (runner change affects every n/f seed);
    delete vibex9 ~/tmp/skasm/noshape-b after.
  - used22-dim-used-alone s17 (no value box) and used22-upstream-follow s54 still differ; sketch-hover-face s25
    (20.35 live / 14.65 ours) differs; ue470-* s151 "Edge of Extrude 2/1" look pre-existing (core's Hole tickets).
  - NEW from lead 08:5x (live2 L2 batches 77-90; main up to ab2d8b077d, rest in land job 0c2a319a), check ours:
    (1) a tool key (l, c, a, g, d) pressed again turns that tool off; (2) q with nothing selected turns construction
    mode on until the tool ends, Escape doesn't end it, a second q does; (3) q with a selection converts it AND leaves
    construction mode on (next line construction); (4) Delete on a point / circle centre removes nothing, mod+a
    selects nothing [context per the L2 takes]; (5) undo with a drawing tool on removes the last shape and ends the
    tool; on an empty sketch undo goes back to plane selection.
  - Next after those: sc183-fillet-drag-arc s37 (needs live captures), SKETCH-USED-RESCORE-1212 rest, om190 periodic
    copy, SKETCH-CONSTRAINT-PICKS-163-200, SKETCH-USE-PROJECT-162-197.
- 12-13 03:49 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - HOSTS (lead): until 12-13 04:45 no ymini/ymini2; builds + crate tests NOSHAPE_RB_HOST=vibe2 (vibex9 overloaded),
    Xvfb replays on vibex9 (app built on vibe2, `scp -3 vibe2:agents/skasm-mac/target/debug/noshape vibex9:...`).
  - LANDED 01a6d2839e (offset dims) and docs 54fb50f7ba (SKT-CPARC-END-ON-ORIGIN closed: rp52 3/3 match).
  - QUEUED 94ea150a4c (worktree skasm-mac): sc181-cpat-drag-seed. Cause: the replay's pointer is 0.36 mm off the
    seed's Horizontal, the drag misses its target and solver.rs follow_one_axis held the other points' y, so the
    pattern translated. Fix: follow_one_axis also runs the drag itself (drag_leaving_axis, axis=false) to the
    pointer's place on the axis and takes it where it moves the sketch less. Scene test
    dragging_a_circular_patterns_seed_turns_the_copies_about_its_centre. rp53 (38 drag seeds): 36/38, the two left
    pre-existing (sc183-fillet-drag-arc s37, used22-equal-to-used s16). Also adds "wokenEdgeMm" to the UI dump.
  - UNCOMMITTED in skasm-mac (also ~/tmp/skasm/camera-still.patch): used22-equal-to-used s16 PERPENDICULAR vs live
    HORIZONTAL. Cause: after `n`, `f` the parked pointer is over the block's edge x=40; the app's late hover
    (snap_to_hover) started its wake timer with no move, and the next line got PerpendicularTo(WOKEN_EDGE). Fix: the
    editor's `camera_still` (set on ViewportEvent::CameraChanged in part-studio-ui sketch.rs, cleared by a pointer
    move) makes apply_external_snap start no edge wake. Scene test an_edge_the_view_brings_under_a_still_pointer_
    wakes_nothing. mt104 (scene lib + part-studio-ui lib + clippy, vibe2, log ~/noshape-host/skasm-mt104.log) was
    running at handoff: if green, commit, replay used22-* + the sketch-gaps / ue470 / edge-wake seeds, then land.
  - sc183-fillet-drag-arc s37 (open): rect 75.03x40.07 on the Origin, corner fillet r20, the arc grabbed at
    (69.14, 34.24) dragged to (48, 28). Live arc centre (59.48, 15.24): the pointer ends 17.2 mm from the centre,
    not on the arc; ours (61.04, 12.90) puts the pointer on the arc. Needs more live drags of a fillet arc to model.
  - NEXT after those: SKETCH-USED-RESCORE-1212 (used22-dim-used-alone s16 value box, used22-upstream-follow s54),
    om190-offset-ellipse periodic copy, SKETCH-CONSTRAINT-PICKS-163-200, SKETCH-USE-PROJECT-162-197.
- 12-12 23:45 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - HOSTS (lead, user ruling): no rb.sh / ssh on ymini or ymini2 until 12-13 04:45 UTC; pass NOSHAPE_RB_HOST=vibex9 on
    every rb.sh call until then.
  - 01a6d2839e (spline / ellipse offset dims, us189 readout) QUEUED from skasm-mac at ~23:10; the lead reports it.
  - rp52 (vibex9 ~/tmp/skasm/rp52, ac476-arc-end-origin-1..3 on the rp51 binary, which has ce23bb2ded) was still
    running: read `python3 ~/agents/skasm-keep/cmp2.py ~/tmp/skasm/rp52 ac476-arc-end-origin-1 ac476-arc-end-origin-2
    ac476-arc-end-origin-3` in ~/agents/skasm-mac/src; all match = close SKT-CPARC-END-ON-ORIGIN.
  - sc181-cpat-drag-seed (seed circle at (20, 0), HORIZONTAL to the Origin, circular pattern of 3 about the Origin,
    centre point dragged to (30, 0)): live's copies turn about a fixed centre; ours translate everything by 9.91 (the
    pattern's centre point too). The sketch crate alone does it right: a probe (circular_pattern_linked_groups,
    Horizontal to a use_external_point Origin, begin_drag + restore_geometry + drag in 4 steps) leaves the centre at 0
    and the copies at (-15.05, ±26.07). So the cause is in the scene's drag (sketch_mode.rs drag_step / DragStep::solve
    / tool_drag, or what runs after the drag); next: a scene test of the same flow (no tool, press on the centre at
    (20, 0), drag to (30, 0)).
- 12-12 22:59 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED ce23bb2ded (ac476 arc end on the Origin). QUEUED 01a6d2839e (worktree skasm-mac): an Offset of a lone
    spline or ellipse gets OFFSET + DISTANCE (tools.rs link_spline_offset; slot_around drops them for its sides); the
    solver holds the copy by equations.rs offset_eqs (caps false: each copy point at its foot on the master, a fit
    copy's points directly, OffsetRad::Value for the dimension; SplineArg::Ellipse / Point); measure and the scene's
    linear_pair go across the gap (constraints.rs spline_offset_pair); ui_script.rs: OffsetPair copies have no end
    COINCIDENTs, used ends count as PROJECTED vertices only when external (us189-fillet-corner). Sketch all pass,
    scene 438, clippy clean. rp51: om190-offset-spline, us189-fillet-corner, slot seeds MATCH.
  - rp50 (62 seeds): cn180 all match (ticket closed); sc181/183 12/14; new SKETCH-USED-RESCORE-1212 (3 used22 diffs,
    not from this change). SKT-CPARC-END-ON-ORIGIN: replay ac476-arc-end-origin-1..3 on main to close.
  - NEXT: om190-offset-ellipse's copy as live's periodic cubic (128 poles, Greville interpolation, halving where it
    strays; ours a fit spline: needs a periodic B-spline geometry and offset_eqs on unique poles), sc181-cpat-drag-seed,
    sc183-fillet-drag-arc, SKETCH-USED-RESCORE-1212, then SKETCH-CONSTRAINT-PICKS-163-200, SKETCH-USE-PROJECT-162-197.
- 12-12 20:38 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: 063a602d43 (offset label, qa's ev1211-offset-side-dim-edit; qa reruns). QUEUED ce23bb2ded (worktree
    skasm-mac): a centre point arc's end clicked on the Origin off its circle goes on the circle at the Origin's level,
    HORIZONTAL to it (scene sketch_mode.rs infer's CenterArc block + the end click's retain; test
    a_centre_point_arc_end_on_the_origin_off_its_circle_is_level_with_it). Scene 438 pass, clippy clean.
  - tx199-font-pick was a stale scenario on vibex9 (psui's 12:57 remembered bold/italic true; live2 retook it 14:28):
    rp48 MATCH 66/66; ev1212-extrude-remove-slot-along-x-undo-redo MATCH 53/53. vibex9's ~/agents/skasm-mac/src tests
    are synced only by rb.sh builds: copy changed scenarios before a replay with an old binary.
  - rp49 (vibex9, ~/tmp/skasm/rp49, 92 seeds): TRIM-EXTEND-ARC and SKT-CPARC-END-VERTICAL closed. Use
    ~/agents/skasm-keep/cmp2.py (cmp1 plus the empty Sketch plane field-state artefact at any step, e.g. us189 s37).
  - NEXT: om190-offset-ellipse / -offset-spline (sketch tools.rs offset_chain: spline / ellipse copies get no
    Distance + OffsetPair; the solver has no spline distance (equations.rs distance), so a DISTANCE there needs the copy
    re-offset on edit; ui_script.rs counts the copy's open ends as 2 COINCIDENT, live none: exclude OffsetPair copies as
    slot_sides). Then us189-fillet-corner s66 TANGENT/PROJECTED. Then the other P2 sketch tickets
    (SKETCH-CONSTRAINT-PICKS-163-200 / -180, SKETCH-USE-PROJECT-162-197, SKETCH-FILLET-CHAMFER-181-183).
  - Waiting on live2: dt157 probes, drw431 retake, tx161-copy-paste, ea167-trim.
- 12-12 18:50 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: 6ce267d0dc (model edge reach as drawn). QUEUED 40c774f9 (worktree skasm-mac): an offset's distance label
    stays where its preview showed it, the preview's in-gap test on the gap as drawn (scene sketch_mode.rs
    offset_value_label + commit_offset). qa's reopened EV1211-SKETCH-A ev1211-offset-side-dim-edit s17 (iso, 5 mm = 10 px
    across; live's double-click 5 px outside the top edge opens the value box). GPUI test
    an_offsets_dimension_in_a_narrow_iso_gap_opens_on_a_double_click_outside_the_edge (fails without); part-studio-ui
    1174 + scene 437 pass, clippy clean. qa told; qa reruns when it lands. Live's label spot inferred from the click
    (only old-take shots found).
  - rp47 (vibex9, ~/tmp/skasm/rp47, binary = main + 6ce267d0dc): 8/14 match past s1. SKETCH-CONSTRUCTION-Q closed
    (tx161-horizontal-mixed matches); SKETCH-TEXT left tx161-copy-paste (text paste: live tool Construction, selection
    kept after the click; take asked) and tx199-font-pick s9 (ours opens a new text with Bold + Italic on, fresh config,
    scenario remembers only the font; not found yet: check remembered_text_style / feature_settings in a replay of that
    seed alone). The slot seed is ev1212-extrude-remove-slot-along-x-undo-redo (rp47 used the wrong name): replay it.
  - pg164-ell-drag-rim (ellipse rim drag, live uniform x1.65636, ours through the pointer x1.65015 at live's exact
    pixels) and ea167-drag-rim (arc, live 26.19 x 12.52, ours 25.87 x 12.78): no rule fits either; residual.
  - REQUESTS (live2) 12-12 17:11: dt157 far-corner probes (3 takes), drw431-dim-frame-edge (dimension listed only after
    Escape, 26 s reads so not lag); 18:48 tx161-copy-paste text paste.
- 12-12 17:00 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: 44ec75b3 (= a33042d8c4, elliptical arc rim drag). QUEUED 6ce267d0dc (worktree skasm-mac): a model edge on
    the sketch plane reaches as drawn on screen (part_studio/sketch.rs edge_snap + drawn_distance; plane_edge_snap picks
    the nearest as drawn). Fixes ev1212-extrude-remove-slot-along-x s7 (live COINCIDENT with the block's edge on Right,
    ours HORIZONTAL with the origin: iso, pointer 6.8 px across from the edge, 9 px from the in-plane foot). GPUI test
    a_model_edge_on_the_plane_reaches_as_drawn_in_an_oblique_view (fails without the fix); part-studio-ui lib 1171 pass,
    clippy clean. Confirm in a replay of that seed.
  - rp45 (batches 26-27): bool-subtract-cylinder-through-undo-redo MATCHES (P0 done); the other first diffs are psui's.
  - dt157-aligned-rect-drag (next, SKETCH-POLYGON-ELLIPSE-CONIC): live keeps the far corner by the held one (D) at
    D0 projected on the new normal (width n.D0 = 15.22); ours least squares over C and D (18.14). Our hold_order
    (drag_hold.rs) releases latest-first and then solves the plain least-change drag; live behaves as if C (on the
    dragged corner's line) gives way and D is kept as near as it can be. One sample only: a rule needs probes (e.g.
    the same drag with A free, and a plain rectangle turned by a corner drag) before changing the hold order.
- 12-12 15:25 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: beefdb1b (perp, paste at pointer, edge-midpoint wake); 5e94bc0b (runner: plane click at live's own spot
    when it picks the plane alone). QUEUED 44ec75b3: elliptical arc rim drag (solver.rs drag target + body_drag_held).
  - rp45 (batches 26-27 + bool-subtract-cylinder-through-undo-redo, binary with the midpoint fix) running on vibex9:
    triage with `python3 ~/agents/skasm-keep/cmp1.py ~/tmp/skasm/rp45 <seeds>` (run in ~/agents/skasm-mac/src; sets
    steps 1-2 field states to live's).
  - SKETCH-POLYGON-ELLIPSE-CONIC: 12/16 match; next dt157-aligned-rect-drag (see ticket: live keeps the far corner by
    the held one nearest, ours least-squares).
  - REQUESTS today: 13:13 PERP-REACH-N, 13:19 dr454 OK click, 13:23 perp-c glyph margin, 14:37 loft offset-plane
    sketch_point (recorder), 15:09 ea167-trim line not made.
  - Lead's psui diffs: loft-rect-to-circle s32 = recorder artefact (14:37); copy-paste s23 = runner spot (5e94bc0b).
- 12-12 13:25 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - QUEUED beefdb1b = cfd173c7 (perp + paste) + 7a50605e32: a model edge midpoint the pointer passes wakes for any click
    (`woken_edge_mid` set in apply_external_snap; left out of woken_at while the pointer is within INFERENCE_PX of it;
    GPUI test a_circle_centre_aligned_with_a_passed_model_edge_midpoint_takes_a_point_there). Confirm with a replay of
    ev1212-bool-subtract-cylinder-through (rp46.sh on vibex9: + drw431-dim-frame-edge, zprobe-perp-c).
  - rp45 (batches 26-27 + bool-subtract-cylinder, binary before the midpoint fix) running: triage its sketch diffs.
  - REQUESTS: 13:13 PERP-REACH-N (TEXT-DELETE-COUNT + probes a/b), 13:19 dr454 seeds lack live's off-script OK click
    (DEPTH-2021's hole-table diffs are that), 13:23 perp-c: our Line start click lands in line 2's lit glyph's held margin
    (GLYPH_HOLD_MARGIN) and selects the constraint; live makes the line. Wait for live2's takes.
  - DEPTH-0750 drw431-dim-frame-edge s10: live lists its 7.740 frame-length dimension only at s11 (after Escape);
    check ours' text/position in rp46; likely live reader lag.
- 12-12 13:09 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED today: de098ab369, c28701c593 (Text style kept), b5850df3f2 (Offset side), e7edb3b85f (Circle centre's
    woken midpoint point made with the circle), d5e2881fd3 (Ctrl+V pastes a Copy sketch clipboard).
  - QUEUED cfd173c7: inference.rs second square line Perpendicular in a normal view within the beside reach
    (`square_view`; live2 ev1212-zprobe-perp b/d, trim-held-drag 59/59; test a_second_line_square_to_a_held_line_is_vertical
    extended) + psui paste at the pointer when a fresh sketch has no cursor. If it fails: fix forward.
  - EV1211-SKETCH-A closed (TICKETS) once cfd173c7 lands; qa told.
  - Lead 12-12 queue: (1) done (sketch-edit seeds match). (2) batches 22-25 replayed (rp42/rp44 on vibex9; batches 26-27
    not on main at 10:3x: replay them next). Sketch diffs left: copy-paste-new-sketch s23 paste spot (runner's Top-plane
    click spot differs: artefact); bool-subtract-cylinder-through s8 (live's centre VERTICAL to a model edge midpoint
    (20,0) woken on the way, ours not: path-dependent, open); plate-with-hole and revolve-remove-groove look wrong in live
    (REQUESTS 12:18, asked live2). Other first diffs are remembered dialog values (psui sticky item) or old step-1/2
    field artefacts (`~/tmp/skasm/cmpall.py <out> <seeds>` lists all diffs; cmp1.py the first past step 1).
    (3) no open P1 sketch tickets; next the oldest open P2 skasm sketch tickets.
  - TEXT-DELETE-COUNT open: two rules failed (fill: AB 1; letter hole: default text 2 and 9 old text seeds broke). Live:
    AB at (12,10) in a view from below = 2 with the whole text lit, default text = 1 (one piece lit); tx466/tx178/... = 1.
  - zprobe-perp a (first line 36 px off: live PERP, ours VERT), b (live adds HORIZONTAL start alignment), c (iso: our third
    line not made) still differ: open, need more live evidence.
- 12-11 22:33 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - Lead's queue (12-11 21:5x): 1. tx199 DONE: patch dropped (font-pick s21: our open font list covers the Text box, the
    click picks a font; live's CDP click passes under Chrome's popup; REQUESTS TX199-FONT-PICK-REAL-CLICK). 2. Sketch
    hover × state × tool: matrix rows in docs/parity/interaction-feel.md already = for selected line/arc/point, tiles and
    labels with no tool / Line; gaps requested (REQUESTS SKETCH-HOVER-STATE-GAPS 21:52): fix when live2 answers. 3. live2's
    next sketch seeds (patterns, Equal on circles, construction toggle): replay (rp30.sh copy) and fix.
  - psui 52eda465 makes the empty Sketch plane "error": once landed, drop the set-aside in ~/tmp/skasm/cmp-aside.sh.
- 12-11 21:51 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - QUEUED d6e6e292 (commit d344b996c7): the ev1211 everyday fixes, i.e. slot width scaling, Vertical kept on an aligned
    start, fillet label at the arc centre, the used-side dimension to a hole (outer-loop-only refusal), polygon spinner
    arrows 14 px, a clearly nearer curve beating the GPU's pick (hexagon side vs its circle), dump clicksMm/picks/message.
    psui lib 1156 ok on the Mac; scene 433 ok.
  - Replays (vibex9, rp30-rp32): all 6 ev1211 everyday seeds, the 13 ev1211-tile-* seeds, the 5 of 86f48a16 (fillet R
    undo step, circle diameter, tangent arc, Midpoint, rim drag) and the Mirror seed (51615dbf) MATCH live, step 1 aside.
  - Step 1 aside: since Onshape's 12-11 ~18:00 runtime a new sketch's empty Sketch plane field records "error"; psui
    owns it (live/psui/empty-query-1211.md). Score with ~/tmp/skasm/cmp-aside.sh OUTDIR seeds… on vibex9 (sets only
    Sketch plane's empty "error" to ok, via --live on a patched copy).
  - Worktrees pruned 12-11 (lead): only skasm-mac and skasm-handoff left. Saved first: ~/tmp/skasm-seed-1056-
    showconstraints.patch (seed commit 463dda62 never landed) and ~/tmp/skasm-glyph-uncommitted-tests.patch (57 lines).
  - Next: queue empty of ev1211 items; ask the lead for the next. tx199 patch still shelved (~/tmp/skasm-tx199-sketch.patch).
- 12-11 19:49 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - rp26 (ev1211 x6 on main+3a3f4219): 1/6 (offset-side matches). Uncommitted fixes in worktree skasm-mac (scene 398 ok,
    sketch crate ok; psui --lib run on the Mac pending, log ~/noshape-host/skasm-psui.log):
    - solver.rs scale_for_edit: Radius/Diameter on a tangent arc still scales when the arc's centre is Coincident
      (slot); test a_slots_width_as_first_dimension_scales_the_slot (ev1211-slot-dims s32).
    - inference.rs: new InferenceContext.start_aligned (scene: Line, first segment, first click HorizontalWith /
      VerticalWith) -> no Perpendicular to a line beside it; test a_line_started_level_with_the_origin_under_a_line_is_vertical
      (ev1211-trim s17).
    - sketch_mode.rs after_fillet: R label at the arc's centre (box still up-left); a_fillets_radius_box_opens_up_left_of_the_arc
      updated (ev1211-fillet s29 dblclick at the centre).
    - test a_used_side_to_a_circle_dimensions_to_its_near_side passes in scene, but the app makes no dim (ev1211-use-face s32:
      picks 5 + 13, placement click over the SketchRegion clears the picks). Cause in psui tool-down: open.
    - Polygon (ev1211-polygon s16): ours never commits (3 clicks, entities 0 all along); scene logic passes; app cause open.
      rp27 (vibex9 ~/tmp/skasm/rp27.sh: sk39-polygon-default-after + ev1211-polygon) queued behind qa's slot.
  - App build of these edits on vibex9 (log ~/noshape-host/skasm-app26.log) -> then replay rp26.sh again as rp28.
  - live2 correction 12-11: there is NO X-axis no-pick band; the dead ~20 px stretch is a constraint tile (20x16) taking
    the pointer (sketch edit only). TODO: check ours doesn't pick the line through a tile. Table:
    live/skasm/everyday-sketch-1211/band-1211.md.
- 12-11 19:16 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - QUEUED 3a3f4219 (5 commits) from skasm-mac: the 06a46b0f/2c0a3d32/f63e0a98 stack (rp25 5/6, 227/228: tx161-click-q,
    tx177-drag and regressions match) + 309840da cn163 Midpoint on an Origin-held line + b1827288 tx161-fix-drag s40
    (drag message from the pressed letter region) and sp154 Equal on two arcs (held arc keeps its ends; still ~0.9 mm off
    live's centre, was folding the bigger arc). Lead reports the result; a fail is the next task.
  - rp26 on vibex9 (~/tmp/skasm/rp26.sh/.out, background): live2's six ev1211 seeds (fillet radius edit, trim drag,
    offset side, Use face hole, slot width, polygon side dim; findings live/skasm/everyday-sketch-1211/index.md) against
    the rp25 app; seeds copied from origin/main into ~/agents/skasm-mac/src on x9. Fix what differs (user's top focus).
    Live: polygon undo of the 12 edit goes back to 11.45 and keeps the dimension (two undo steps).
  - Shelved, unverified: tx199-font-pick s21 (click into the Text box with the font list open selects all; live puts
    the caret). Patch ~/tmp/skasm-tx199-sketch.patch (click_places_caret on the sketch Text area) + test
    ~/tmp/skasm-tx199-test.rs (local host); the GPUI test passes without the fix, so verify by a tx199 replay first.
  - sc194-cpat-delete-seed s39 needs a live capture of what the click on the seed selects (state shows nothing).
- 12-11 17:54 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED ac18dfff 17:50 (lead). NEXT: land the UNLANDED stack below from skasm-mac (tools/tiers/land.sh) once rp25
    looks right (rp25 app build finished; replay output ~/tmp/skasm/rp25.out on x9).
  - (was) QUEUED ac18dfff (skasm-mac, 3 commits: f4cc21fb's work a9f0077f + 3b4e7679 hidden-sketch + af3f8479). f4cc21fb and
    3b4e7679 FAILED on Linux (lavapipe): a_shift_click_on_a_line_along_a_texts_baseline_adds_the_box_line. The text
    box-line rule leaned on sketch_reach_pick's distance tie between the coincident line and box bottom; now the nearest
    text box line in reach wins outright (sketch_hover_pick). Verified on vibex9 before requeueing: RUN GPU-PICK TESTS ON
    vibex9 (Linux) TOO, not only the Mac.
  - UNLANDED on skasm-mac after ac18dfff (land once ac18dfff's result is in): 06a46b0f q on a text picked by its letters
    (pressed_region) toggles construction mode, no refusal (tx161-click-q s33); the letters' drag hint lasts live's 5 s
    (tx177-drag s33); a Fix on a text box's sides is exported (in_text_box filter, tx161-fix-drag s32); 2c0a3d32 Enter
    on a conic's rho box as it stands stores no expr, no undo step (om190-conic-undo s29); f63e0a98 a pasted text reads
    as its 5 box lines (ui_script whole-text collapse skipped while selection_is_pasted, tx161-copy-paste s36).
  - rp25 (x9, 06a46b0f build) running: tx161-click-q tx177-drag tx161-fix-drag + regressions tx161-box-q text23-move-drag
    tx161-horizontal-mixed. Out ~/tmp/skasm/rp25.out (script rp25.sh). conic-undo / copy-paste need the next build.
  - rp24 (24 open diffs, all still differ). Not ours / waiting on live2 (REQUESTS 12-11 17:48, 17:52): tx466-font-width
    sets fonts by liveRead (unreplayable, retake asked); ea167-trim s31, us162-trim s60, us201-extend-to-used s62,
    cn195-dim-then-equal s38: live's Line / Dimension second click makes nothing (probe asked).
  - OPEN diffs worth work: om190-offset-ellipse/-spline, om204-offset-conic: live adds OFFSET + LINEAR 5 dim (edit box
    focused) for an ellipse/spline/conic offset (a spline copy); ours adds none (tools.rs offset: Distance + OffsetPair
    only for line/arc pairs; needs solver support for a spline copy's distance). us201-tangent-circle s62: live's centre
    VERTICAL to the used line's MIDPOINT (a point made there); our woken mids ignore it. tx199-font-pick s21: a click
    in the Text box after the font list opened selects all in ours, caret at the click in live (os_ui select_field
    dismiss eats the click). sc194-cpat-delete-seed s39: live's click at the seed's rim then Delete removes both
    CIRCULAR_PATTERN constraints, circles kept. Rest: cn163-midpoint-end-line, sp154-equal-arcs, sc194-fillet-two-corners,
    pg164-ell-drag-rim, ea167-drag-rim, dt157-aligned-rect-drag, us172-trim-top, us189-fillet-corner (rp24.out list).
  - Still OPEN: glyph selection kept through Esc (om204 s23-s38); sketch-delete-key-dimensioned s17 waits on live2
    DIM-LABEL-BOX-ISO.
- 12-11 15:21 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED eb7bf916a1 stack (Construction lit only when ALL selected is construction; Shift box-line toggle).
  - QUEUED f4cc21fb (skasm-mac, one commit): label wins over geometry under it (s17 rule reverted, 5 ps-ui tests
    flipped; SKETCH-CLICK-DIMENSIONED-LINE reopened: live's s17 click must lie outside live's label box, compare boxes);
    Mirror: a LIT glyph takes the press with the line picked, selects it, drops the line (scene test; OM204 was an app
    bug after all: our sketchSelection kept the line, the replay read was right); Revolve… takes selected sketch curves
    (SKGAP-REVOLVE-EDGE); sketch Esc closes an analysis panel first (SKGAP-ESC-KEEPS-SELECTION; the test now presses
    the real Esc); a text's box line in reach beats the curve the GPU picked over it (tx161-horizontal-mixed s43:
    rp22 41/49, the GPU hovers the solid line 14 at (50,0), live picks JFB). Tests: scene 426, part-studio-ui 1149.
  - rp21: 3/3 match. rp22: cq173-mixed-q match; tx161-horizontal-mixed s43 (fixed in f4cc21fb).
  - QUEUED 3b4e7679 (folds f4cc21fb + a sketch hidden by its own Hide all sketches stays hidden on ✓/Revolve…,
    sketch-used-edge-menu-hide-revolve s19 row hidden; ps-ui test hide_all_sketches_hides_the_edited_sketch).
  - rp23 (f4cc21fb build): 4/6, 240/250. MATCH tx161-horizontal-mixed, om204-mirror-across, sketch-used-line-menu-rows,
    om190-offset-delete-copy. sketch-used-edge-menu-hide-revolve s19 Sketch 2 hidden (fixed in 3b4e7679).
    sketch-delete-key-dimensioned s17: ours labelHover at the click (884,457); live2 label-over-curve-1211 (2): in live's
    iso view the (15,-8) label wasn't over (15,0). Live's text "30.015" spans 53 x 13 px (normal view); om190's "5" box
    17 x 25 px. Compare our label box size/placement for a dimension placed 8 mm off a line in iso.
  - rp23 running (local task; if lost: build x9, bash ~/tmp/skasm/rp23.sh > ~/tmp/skasm/rp23.out): tx161-horizontal-mixed,
    om204-mirror-across, sketch-used-line-menu-rows, sketch-used-edge-menu-hide-revolve, sketch-delete-key-dimensioned,
    om190-offset-delete-copy.
  - OPEN: we keep a selected glyph through Esc (om204-mirror-across s23-s38: sc [1] survives Esc x3 and the Mirror
    click; live's flag reads 0 before s38). Check what clears it in live (Esc or the tool) before changing.
  - NEXT: rp23 results; label box placement vs live for sketch-delete-key-dimensioned s17; TICKETS rows rp12/15/16/17.
  - PARKED sc183-fillet-drag-arc s37: live W 75.03->79.48, H 40.07->35.24 (arc away from the pointer, R20 kept), ours
    81.04 / 32.90; no pointer-minimising rule fits; drag-solve weighting, needs a live sweep if it matters.
- 12-11 09:46 RESUME HERE (the blocks below hold where this doesn't say).
  - LANDED ad04dd95a1 (+dd1c325705, 109fed4cc7): cd463 drag, sc183 arc row, paste white-click ends Transform. Docs b9f2d0c9ee:
    DEPTH-1429 + DEPTH-2234 CLOSED; cp465 x2 + ar466 match (qa 12-10 run). vibex9 binary rebuilt 09:4x from main 07b0278ee8.
  - IN FLIGHT (skasm-mac, uncommitted, on main 07b0278ee8): sn200-tangent-end s24 fix in scene sketch_mode.rs infer(): a
    tangent crossing loses only to an ALIGNED crossing (sk31), not to HorizontalLine+OnCurve; tests added: scene
    a_line_ended_by_a_circles_tangent_point_ends_there, sketch inference a_line_near_a_circles_tangent_point_takes_it_over_level_on_the_circle.
    Full scene + sketch lib tests running on the Mac -> ~/noshape-host/skasm-tan.log (grep "test result|FAILED"). Green -> commit, land.sh.
  - rp18 (vibex9 tmp/skasm/rp18.out, new binary): confirm sc183-fillet-drag-arc, cd463-select-drag, us201-copy-paste,
    sketch-paste-follows-pointer, sketch-hover-construction-states, sn200-tangent-end (old code for sn200).
  - rp12-rp17 DONE (results in vibex9 tmp/skasm/rpN.out). Open diffs to work, by ticket:
    tx161-horizontal-mixed s43 Construction lit with text box-select + solid line: REQUESTS TX161-MIXED-CONSTRUCTION-BUTTON (live2).
    om204-mirror-across s39: our VERTICAL glyph tile [1,3] at the (7,10) click takes it (live: empty click deselects axis).
    tx161-mirror s48 (text click in Mirror keeps axis; hover entity 1073807420); om190-offset-delete-copy s38 selection 0/1.
    sc149-ellarc-below s17: live y +7.89 vs ours -7.89 looks like live's recorder (about text agrees with ours): parked.
    rp15: cn163-midpoint-end-line s41, sp154-equal-arcs s45, cn195-dim-then-equal s38 focus, sc194-cpat-delete-seed s39,
    sc194-fillet-two-corners s31. rp16: pg164 x3 (PG164-CENTRE-DRAG-RULE pending live2), pg164-ell-drag-rim, -ell-trim,
    ea167-drag-rim, ea167-trim, dt157-aligned-rect-drag, us162-trim, us172-trim-top, tx161-click-q, tx177-drag,
    tx161-copy-paste, tx161-fix-drag, tx199-font-pick. rp17: om204-offset-conic s35 focus, us201-extend-to-used,
    us201-tangent-circle, tx466-font-width. rp12: om190-conic-undo, om190-offset-spline/-ellipse focus, us189-fillet-corner.
    rp14: bk471-shell-pattern s267 titleState. TICKETS rows not yet updated with rp12/15/16/17 (do it docs-only).
- 12-11 05:43 RESUME HERE (the blocks below hold where this doesn't say).
  - QUEUED as one stack from skasm-mac: ca20bdcc25 (cd463 s49 solver follow_one_axis) + 935ddfa7f9 (sc183 s37: a hovered
    arc's row 39 px above where the hover began, psui test a_hovered_arcs_row_sits_above_it_clear_of_a_press_on_it).
    GLYPH-ISO CLOSED (lead): construction-states s27 live_defects from 27 (glyph-iso-1211), queued alone.
  - TICKETS rows stale: SKETCH-CONSTRAINT-PICKS-163-200 (cc192 ellipse Tangent already fixed + tested) and
    SKETCH-POLYGON-ELLIPSE-CONIC / USE-PROJECT / TEXT (dt157 collinear message exists). Rescores on vibex9:
    rp15 (26 constraint-picks takes), rp16 (30 polygon/conic/use/text takes, chained after rp15). Then fix what's left,
    update rows. Queue order: rp12 (running 05:41), rp13, rp14 (tx161: s40 stale hover?), rp15, rp16.
  - pg164-ipoly-drag-centre: live r 7.07 / ours 10.47 (scene probe confirms); live's rule unknown: REQUESTS
    PG164-CENTRE-DRAG-RULE to live2. sc183 row request answered (sc183-arc-hover-1211).
- 12-11 04:58 RESUME HERE (the blocks below hold where this doesn't say).
  - cd463 s49 FIXED in skasm-mac commit e4fcdab8ea (solver follow_one_axis: the other points keep their other coordinate
    where it still solves; drag_leaving takes the one-axis follow when no farther from the pointer). Scene test
    a_filleted_rectangles_corner_dragged_keeps_its_height. sketch + scene tests green on the Mac; psui sketch/drag running,
    then land.sh from skasm-mac.
  - GLYPH-ISO: the take's s27 is iso, not normal view; our tile is where live's iso tile is (+2/-4 px vs +2.5/-4.7). live2's
    capture (a) at that pixel gave the tile, the take gave line 1. Lead 12-11: live2 reruns steps 24-27 3x; split -> park
    s27 as live inconsistent, agree -> follow them.
  - sc183-fillet-drag-arc s37 (rp11, 14/15): the press on the arc's middle hits glyph margin 5: the hovered arc's row
    (Show constraints off) sits +6/+6 px off the arc's midpoint (sketch.rs glyph layout fallback `(x, y, 6+22k, 6)`), live
    drags the arc. REQUESTS SC183-ARC-HOVER-ROW asks live2 where a hovered arc's row sits; place it as live, then rescore.
- 12-11 04:40 RESUME HERE (the blocks below hold where this doesn't say).
  - rp9 (binary 03:48, e663bb51): cd458-fillet-arc-end-drag MATCH (44) + cd458-arc-end-hover, all sf468/sk37 fillet takes
    match except sf468-fillet-then-dims* s44 (parked live failure). tx161-horizontal-mixed now first differs at s40: the box
    drag from (-5,-5) selects 0 (live 2); UI-DUMP step 40: at the press sketchHover is still 5 (the line, stale from the
    s30 click, 236 px away): the press 60 ms after a jump uses the old hover. Not my s43 change (it only acts on a text
    entity). rp14 (chained after rp11) reruns tx161 twice + cd463-select-drag + bk471-hole-fillet/-shell-pattern
    (vibex9:tmp/skasm/rp14.out, groups in rp14/g1..g3) to tell flake from regression. If it holds: refresh the sketch hover
    at ToolDown when the pointer moved since the last GPU pick (sketch.rs ToolDown ~1993).
  - cd463-fillet-arc-end-select-drag s49: corner (30,0) dragged to (36,-4): ours' top goes 20.06 -> 22.04 (live stays).
    Scene repro (patch ~/tmp/skasm/cd463-probe.diff, NOT committed): a pinned rect's corner dragged with any off-axis
    pull raises the top (filleted +0.15 mm, plain +0.05; level drag exact). Solver drag (sketch solver.rs drag /
    drag_unplaced / drag_leaving): an unreachable target component leaks into free dims. Next ticket candidate.
  - rp10: sketch-hover-construction-states s27: live's click at (10,10) on selected line 1 toggles it off (2 left), ours
    takes glyph margin 3 (line 2's tile at (888,432), its box over line 1 at y~436) and leaves 1. live2 glyph-margin-1210
    (c2): in the normal view that tile sits 8 px ABOVE line 1, so line 1 wins. Ours places the tile on line 1: fix the
    tile's place (not the 5 px margin). sketch-hover-face s25 differs (geometry[3] y 20.35 / 14.65; not read yet).
  - BK471-DIM-TWO-PICKS: already fixed on main by 1f991c3b8b (UE470 fix, live2 dim-arc-1210: a dimension placed inside the
    closed region its two curves bound gives none); REQUESTS entry withdrawn. TO RESCORE (rp14 has 2 of its takes).
  - Rescores queued: rp11 (sc181/sc183 + sh455/hs442), rp12 (SKETCH-DRAW-EDGE-CASES 15 takes, row stale), rp13 (DEPTH-1429
    drawing takes dr443 + si451; every diff there has a fix in code). Outputs vibex9:tmp/skasm/rpN.out ('^score done').

### STATE 12-19 09:30 UTC (newest; supersedes the blocks below where they differ)
- LANDED fcce4d93 (09:02): own-line model corner (k4 s649), runner dpx-once (k4 s647, k2 s284), rim TANGENT to a
  model edge's line (dimdraw/dimdraw2 s76), model corner on the Origin ranks as the Origin (k3 s302: the Line's first
  move ties on reach, a vertex ranked above a line's end). Lead + qa told; qa rescoring dimdraw, dimdraw2, snapA.
- QUEUED 5b46d3ef (2 commits, skasm-mac): Point tool's last point doesn't wake (hooksnap s126); the point under the
  pointer as a drawing tool starts doesn't wake on the first move off it, only after a rest (patdir-2 s21; live2
  2abf6100 / 7799c1fec6 tests now age last_move after the hover, as ev1215). Scene 536/536, clippy clean.
  WHEN IT LANDS: tell qa its landed sha (they gate hooksnap + patdir-2 rescores on it).
- dimdraw t1 s25 in rp113 (ours VERTICAL with line 1's end): same wake as patdir-2; 5b46d3ef covers it.
- NEXT k5 s559 = snapA k3 s392: ours PARALLEL to the far free line (20,-12)-(28,-18) on all 10 end clicks
  (-9.4,23.3) of k5; live end free at the pointer. Line woken somewhere before; rp114 (vibex9 ~/tmp/skasm/rp114,
  UIP_DUMP: "woken" per step) has k3 + k5: find the step it wakes, compare with live. Woken list: wake() caps 10;
  set_tool keeps woken_curves (06d42861cf).
- Then: hm1219-sktools rows (relay /root/lead-scratch/relay/live2-c153-0750.md newest skasm section; rp115 replays
  the 8 t1 takes into vibex9 ~/tmp/skasm/rp115), k1 s556, k3d t2 s104, k4 s789, vperp s211, emptyq5 sketch rows.

## Moved from the handoff 2026-12-19 17:03 UTC

### STATE 12-19 12:10 UTC
- rp116's local waiter was killed at its time limit, but its replays finished on vibex9 (fillet s203 x 27.01/26.35;
  trimdrag s149 HORIZONTAL/COINCIDENT; offset/mirror s18 PERP/VERTICAL). rp117 runs in background bupc3b9pe:
  log ~/tmp/skasm/rp117.log, out vibex9 ~/tmp/skasm/rp117. If clean, land skasm-mac (3e0db2369b 6d2fbe86a7 75ba961e78
  604e00dc1e d6c2ff4c07) and tell qa the shas.
- trim s196: worktree /root/projects/noshape-wt/skasm-trim (branch agent/skasm-trim, on d6c2ff4c07), uncommitted.
  tools.rs drop_own_end_coincidents (end of trim_near): a point Coincident on the trimmed curve that became an end of
  a piece loses that constraint (ours had 8 COINCIDENT vs live 7, geometry equal). Test
  tests/tools.rs a_trim_ending_a_line_at_a_point_coincident_on_it_drops_that_coincident. Running ~/tmp/skasm/ttrim.sh
  on vibex9 (log ~/tmp/skasm/ttrim.log). RESULT: WRONG as is: it breaks onshape_ux::trimming_both_arms_of_a_cross_leaves_
  one_coincident_at_the_corner (0 Coincidents, want 1). Our shared end point's point-on-curve Coincident stands in for
  live's point-point one, so live's s196 'coinc1' replaces trimCoi. Ours' extra Coincident is elsewhere, probably at the
  (40,20) junction (L2/L5 end/new piece start). NEXT: rebuild the s196 history in a T1 (lines (0,0)-(60,0), (0,20)-
  (60,20), (15,-10)-(15,30), (40,-10)-(40,30), (25,5)-(55,35), circle at (15,0); trims s165 (50,0), s172 (4,0),
  s184 L5 at (40,20), s196 L4 at (40,20)), print constraints with entities, and drop the real duplicate. Revert
  drop_own_end_coincidents.
- sktools2 s148 (spline handle drag): ON HOLD by the lead until live2's SPLINE-HANDLE-DRAG capture (in REQUESTS.md). Don't
  change the handle drag before it. Live keeps the undragged derivative exact, the tip lands on the cursor, and the
  selected mid point moves by the drag delta. The ends move inward (s148 start +9.4, end -7.1; s156 +5.0/-6.1), which
  we can't explain yet; ours translates the whole selected spline. Lead: first read hm1218-armdrag2-{e3,f3,e5,f5}
  (dragging a spline's end) for how live reshapes.
- live2 chain corner (hm1219-chaincorner-{a,b,c,d}, queued 9fa706fcfa, t1 = t2): the corner of an L chain is PERP
  unless the chain's first point is ON the Origin (d: VERTICAL). Level and direction don't matter; line 3 is always
  HORIZONTAL. That explains offset/mirror s18 PERP vs our VERTICAL: fit our normal-view corner rule to it (the 20 VERTICAL
  corners from chainmine.py should all start on the Origin; check). snapk2 retake with infread queued after psui's boxclick.
- qa arcs2 on 3349e80f88 (1502/2038, takes /root/qa-scratch/suites/zzzzzzzzzzzzzzzzzzzzzzzzzzzzzarcs2/): arcs and
  arcs-sk pass s78, next s235 (after Esc + 4-notch zoom out, drag sketch (20,10)->(24,10) over 20 moves: live keeps
  geometry[0] start x 30, ours moves it to 35.04; arcs 267/315, arcs-sk 268/283). vperp s211 VERTICAL/PERP (known).
- live2 snapk2 retake (be38452899, hm1219-snapk2-a/b; t1=t2, a=b): the target lit on ENTRY stays lit while the pointer
  steps in (sticky). Entering at dpx -4 gives the model corner (40,0) (ext vertex) and it stays lit at -3..-1 and at the
  press. Entering from -5 or farther gives the line end V6a.start (39.108,1.155). The approach from -30 lights the line end
  from -10 to +3 px, then the corner from +4 to +8. Fix for k2 s284: hold the entry target while the pointer steps in.
- live2 SPLINE-HANDLE-DRAG (75640da0ad, hm1219-splhandle t1/t2): with NOTHING selected an end-handle drag moves only the
  handle (tip on the pointer; start and end stay). Only with a selection do the ends move (start inward 3.5-9 mm, end
  moved too; read selx before each drag, clicks toggle). First fix, from the seeds: an unselected spline's handle drag
  moves only that handle (check that ours doesn't already do that). The selected case still needs a rule fitted from the
  splhandle numbers plus s148/s156; don't guess (lead hold).
- rp117 (12-19, timed out after ticket 1; ticket 2 never ran): k5 MATCH 233/233; k3 s466 TANGENT/COINCIDENT (179/184,
  was s302). REGRESSION: wake s33, wake2 s43, wake3 s33 live HORIZONTAL / ours VERTICAL (38/367, 48/413, 38/437). Find
  which of 75ba961e78 / 604e00dc1e / d6c2ff4c07 does it (604e00dc1e's second-line VERTICAL rule or the unwake is most
  likely); fix, then rerun wake* plus ticket 2 (unwake, unwake2, preach, extend, trimdrag, fillet, backwards-3deg)
  in chunks of 90 min or less. Not landable until then.
- Next: k1 s556 (snapchunks k1: no ours run yet; live s552 shows arcs + line, COINCIDENT/TANGENT), k3d t2 s104, then as below.

### STATE 12-19 11:49 UTC (newest; supersedes the blocks below where they differ)
- skasm-mac (NOT queued yet, on top of QUEUED 5b46d3ef): d496cdf530 came_from = lines the pointer sat on at `l` whose
  perpendicular reach its FIRST move stays in (preach s6-s12 PERP; trimdrag s87, fillet s67 VERTICAL; click_from gone,
  PERPENDICULAR_*_REACH_PX pub); 96209e880b pixel-x point VERTICAL only for the sketch's 2nd curve (extend s51,
  extend2 s39, extend3 s51); 2a17f10f25 set_tool ending a drawing tool keeps only the HOVERED woken curve (live2
  unwake2 728187762a: Escape / undo / tool switch clear a walk-woken line, chain clicks don't; 06d42861cf hovered middle
  kept). Scene 540/540, clippy clean (vibex9). Each test verified failing without its rule.
- 12-19 12:0x: skasm-mac REBASED on main: the 3 commits are now 75ba961e78, 604e00dc1e, d6c2ff4c07 (5b46d3ef stack =
  3e0db2369b, 6d2fbe86a7, still queued). Lead: land the 3 if rp117 is clean. rp117 (log ~/tmp/skasm/rp117.log, out
  vibex9 ~/tmp/skasm/rp117) starts after rp116's RP116DONE: k5 + k3 chunks, wake x3, unwake x3, unwake2 x9, preach x9,
  extend x3, trimdrag, fillet, backwards-3deg x3. Captures (k2 277-282; s18 chain a/b/c/d) filed in live/REQUESTS.md
  for live2 (lead-approved, before sktools3). Then: trim s196, then (lead) sktools2 s148 spline end handle drag:
  ours moves both tangents, live only the end one (psui found), then k1/k3d.
- rp116 (vibex9 ~/tmp/skasm/rp116, log ~/tmp/skasm/rp116.log; build = d496cdf530 only): trimdrag s87 -> s149 (149/162);
  fillet/offset/mirror + 9 preach takes still running. NEXT: rp117 with all three commits: snapchunks k5 + k3, sktools
  extend/extend2/extend3, unwake2 x9, wake/wake2/wake3, preach x9, ev1213-sketch-backwards-3deg-*; then land the 3
  commits (git diff --stat, land.sh) if preach stays green and the target rows move.
- 5c11dd77fa DROPPED (parked on branch skasm-k2-own): rp115 k2 still s284 with it. Real k2 s284 (runner fix in): the
  START click (282, dpx -1,-1): live takes the model corner (40,0) 5.4 px off over line EfNx's start (39.11,1.16) 2.9 px
  off; live infread seq over hovers 277-280 = COINC end, PERP/inf, none, COINC corner (ours: end lit throughout).
  Decision/capture needed (lead): per-step lit target at k2 277-282.
- offset s18 / mirror s18: normal view chain (-60,0)->(-45,0)->(-45,-15): live PERPENDICULAR, ours VERTICAL. Mined 20
  normal-view chain corners (chainmine.py, ~/tmp/skasm): all others VERTICAL/HORIZONTAL (bk471, om155, ev1214-*, pl468,
  sk546...); only these two (start left of the Origin on its level, second segment DOWN) + vperp s328 (model) PERP.
  Capture needed: same chain off the Origin's level / going up.
- trim s196 (junction trim of L4 at (40,20)): live adds coincCurves + coinc1 + coinc2 AND removes kex8.trimCoi (L1's end
  on L4, from s165) = net +2; ours +3 (keeps it). Fix in crates/sketch/src/tools.rs trim_near/point_at_cut: a cut at an
  existing point that was Coincident ON the trimmed curve swaps that for the point-point one. Probe needs exact
  geometry (L5 through the junction).
- k4 s789 unchanged (rp115). WHEN 5b46d3ef LANDS: send qa its landed sha.
- NEXT after rp117: trim s196, k1 s556, k3d t2 s104, vperp2 s429, vperp s211, emptyq5 sketch rows, sktools2 rows.

### STATE 12-19 06:05 UTC (NEXT: rp107c (vperp s211 trace: vibex9 ~/agents/skasm-keep/rp107, its .stderr, grep
    "UI-SCRIPT step 2(09|11)"); k5 s559 + k3 s302 (TANGENT vs PARALLEL survive wake3: trace them as rp111 did k4); k4
    reach decision from the lead; tell qa when 04687541 lands; then hooksnap, dimdraw, emptyq5.)
- vibex9 ~/tmp is pruned (snapchunks vanished 04:xx): chunks + live takes now in ~/agents/skasm-keep/snapchunks (from
  qa's suites zzzzzzzzzzzzzzzzzsnapA/B takes; ~/tmp/skasm/snapchunks is a symlink to it); vpcut in skasm-keep too.
- rp108-111 (binary 804cc0dff3 + 04687541 + k4 vertex commit): k4 231/233 (was 227) first diff still s649; k6 s485
  same (COINCIDENT vs MIDPOINT); k5 s559 TANGENT/PARALLEL (223/233); k1 s556 count 3/4 (215/231); k2 s284 x 32.18/30.58
  (213/231); k3 s302 TANGENT/PARALLEL (169/184; qa had s392 before wake3: check); k3d t2 s104 x 15.08/14.04 (112/117);
  vperp t1 216/421 s211 unchanged.
- k4 s649/s647 (rp111 snap trace, vibex9 ~/tmp/skasm/rp111): start click pointer (1166,198) vp px, midpoint 2.5 px
  off; block corner (40,30) at ~(1173.5,190.0) = box 8.0 px / 11 px Euclid at 0.0889 mm/px; plane_vertex_snap's box is
  7.5 so model snap None. Live took the corner. LEAD 06:1x: set the vertex box from live2 hm1219-pointpick seed B (on
  main 0563df9e1c; model corners in sketch mode; texts in c344/put.json; sketch points measured ~8-9 px straight on,
  10-11 px diagonal); ask live2 for a corner-reach capture only if seed B lacks model vertices from several directions.
  The `own` change (0607880637) is still right (live picks the corner with the pointer over the own line) but not
  enough alone; held, not queued.
- LANDED: aec09ebe (3ac45fd89e snapprio, 2d066d4618 glyph); ae7a366e (5e856df7de k4 s305, ed69f33144 patdir; close P2
  SKETCH-PATTERN-DIRECTION-ANCHOR once qa's patdir rescore passes); a8a3daab as 804cc0dff3 (vperp2 + wake3; qa told
  03:1x, rescoring vperp2/wake/wake2/wake3 + snapA on the first green with it).
- vperp2 + wake3 notes: PERPENDICULAR to a woken level/plumb edge only while woken_edge_lit (pointer within EDGE_LIT_PX
  11, or the sketch's first Line started within 11 px); a sketch line wakes only on a move along it from over it; a Line
  STARTED on a line wakes it (wake_curve). OPEN row: wake3 j (3.5 mm along a short line from its midpoint then a jump
  wakes it in live; our middle box 7.5 px + end box leave no waking step; never woke, not a regression).
- QUEUED 04687541 03:1x (tangent run, below).
- COMMITTED, not queued: 0607880637 k4 s649 (part-studio-ui sketch.rs unhovered_snap: over own geometry, hovered or
  plane_vertex_snap; sketch_mode's vertex_over_point then ranks the corner over the line's midpoint). t223 part-studio-ui
  1310/1310. Lands only after rp108 shows s649 passing (requeue from skasm-mac with 04687541 below it if still queued).
- tangent run (04687541) (qa arcs-sk s78, vperp s371 = A2): the Tangent arc's
  start H/V decision is taken at the end of the FIRST STRAIGHT RUN from the start (tangent_run: dir, end, turned; a move
  > TANGENT_RUN_TURN_DEG 30 off ends it), provisional on every run move. Live's recorder walks hovers in 10 px steps,
  so "first event" was always near. Fits all 11 ta1218-vert takes + s78 + vperp A1/A2/A3 (checked by script; exit-point
  reading fails f20). Test gains walked variants + straight-to-end. t221 scene 532/532, t222 part-studio-ui 1310/1310.
- vperp s211 (rp106): R2, a vertical line from the turned plate's edge midpoint (92.5,12.99): ours MIDPOINT +
  PERPENDICULAR at x 92.673 (vertical), live MIDPOINT + VERTICAL. Perpendicular to WHAT is unknown (no slanted edge
  fits a vertical line): rp107 (vibex9, cut scenario ~/tmp/skasm/vpcut, NOSHAPE_SNAP_TRACE=1) waits on vibex9's slot.
- live2 new (12-19): hm1219-hooksnap (736da602; setup snaps first: r6 eye radius took the shank x, 2 points 1.6 mm apart
  merged on the slot cap, cap snaps from ~1.35 mm; probes; drags k-n skall before/after); hm1219-dimdraw (53c5252f) +
  dimdraw2 (90150a70): circle picked on -> DIAMETER, arc length = end, end, arc (pi r), arc then its endpoint -> error
  "A dimension cannot be added between a curve and one of its points." Menus/value box = psui.
- qa baselines (sk1218 6e72f9837d 5/16, wake23 7a7c362b0b 0/4): covered by ed69f33144 (patdir) or 804cc0dff3.
- qa snapA (7a7c362b0b, 710/763; out /root/qa-scratch/suites/zzzzzzzzzzzzzzzzzsnapA/out): k1 s556 count live 3 ours 4;
  k2 s284 geometry[7] end x live 32.1755 ours 30.5756; k3 s392 live TANGENT ours PARALLEL; k3d t2 s104 geometry[5] end
  x live 15.0785 ours 14.0435. rp109 replays them on the wake3 build first.
- qa emptyq5 (8f275a8754, low priority; list /root/qa-scratch/suites/emptyq5-skasm.txt): bo128 x7 s12 (no pin
  constraint, wall start x 86.74 vs 6.65), el466/ea167 ellipse x7 (major axis 0.2-3 mm after drags), cc184 + ea167-trim
  extra entity, ce438 entities null vs ["circle"], dxf485 arc vs circle, dt157/ev1211 point x. Replay on a current
  build first. bend-relief x5 = sheet metal (parked; told qa).
- s47 (TANGENT+HORIZONTAL over PERPENDICULAR+HORIZONTAL): already on main (c8f758308b); live2 8cee04a57c 6 takes all
  tangent. live2 closed my other REQUESTS rows (dt157, drw431, tx161, row 48 x3, Offset polygon circle).
- rp103 vars d/e: told the lead (psui area).
- Moved to psui by qa: SKETCH-PARALLEL-OTHER-SKETCH-WAKE.
- LANDED earlier: preach, salign-c, SKETCH-DIM-CONCENTRIC (qa closed, flow 598/598), text box corners,
  SKETCH-DRAG-CARRY-SEL 7c9ed53491 (qa 755/755; escsel-sk also matches on my build, psui's rr14 binary was stale).
- rp69 set: 15/16 match (sk37 fixed by 24f9fc3b). spldrag a-d (live2: an end-point drag moves only that point): 4/4
  match on green e9535e74b8.
- ARM-DRAG FIT: box ran out with no fit -> P2 SPLINE-ARM-DRAG-RESHAPE ticketed (4c83acc92f; seeds, ruled-out list).
  Scripts ~/tmp/skasm/armx.py (seed loader), armfit*.py (fits). Closest: length+angle derivatives solved per pointer
  step, 0.12-0.54 mm. The armdrag2 seeds have the start tip selected (carried); hexdrag s101 has nothing selected.
- Debug patch for the arm pick: ~/tmp/skasm/dbg-arm.patch (never commit).
- Mac clippy: incremental dirs break ("failed to move dependency graph"): run clippy with CARGO_INCREMENTAL=0
  (t179/t180.sh). Mac slot is shared with psui: runs may wait 20+ min.
- Scripts ~/tmp/skasm: t180.sh (scene lib + clippy), t181.sh (dbg GPU test), rp85-89.sh, pick-hunks.py (split one
  file's diff into commits by keyword). WALK-MID c stays a gap (comment in the test).
- Run units with systemd-run (local background tasks die at a session restart): systemd-run -q --unit=skasm-tNNN
  -E HOME=/root -E PATH=$PATH -p WorkingDirectory=/root/projects/noshape-wt/skasm-mac bash -c 'NOSHAPE_RB_HOST=ymini2
  timeout 3600 tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/tNNN.sh)" > /root/tmp/skasm/tNNN.log 2>&1'.
- Not yet replayed (script ~/tmp/skasm/rp69.sh): rp63 set, dim-ppa/ppb/linea/lineb.

- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-16 00:0x RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - 12-16 20:45 STATE (newest). e7090863 LANDED 19:52 as b3ad9065df (lead). Probes for iv/i (rectangle swapped) and
    ea167 s29-s31 sent to live2 by the lead, behind its Trimetric take. t111 log: ~/tmp/skasm/t111.log. skasm-mac on top of it:
    5eb2cba0af offset-a/b, fe1fddab40 offset-d (both untested in replay), b9a8e780da Trim drop rule (committed,
    psui test trim_drops_the_selection_when_a_piece_lights ok, clippy clean), and UNCOMMITTED: (1) scene: a crossing
    within 0.01 px of a midpoint is that midpoint (was 1e-9; sk547-line-rubber-hover-mid s28: our end took the line's
    VERTICAL x the woken midpoint's level, now MIDPOINT alone, test a_line_ended_on_a_midpoint_straight_below_*); the
    old iv test (MIDPOINT, superseded take) removed; (2) psui trim_pick_at: a spline handle tip (or a fit point with an
    arm) lights the spline (item 5, jr1), assertion in trim_lights_a_lone_line_*. t111 (clippy, scene lib, psui sketch)
    was running at 20:45: if green, commit (1) and (2) as two commits, rebuild, replay sk550-trim-wide, sk547 x3,
    line-on-line-mid i-v, hms1215-offset-a/b/d, hms1215-trim-d jr1; land.sh after e7090863 lands.
    - Trim rule now (b9a8e780da, in psui's PointerMove): the kept selection drops when trim_pick_at lights something,
      except a selected curve that meets nothing (it lights whole, live shows no hover) or a glyph under the pointer.
      The scene's old rule and its `on_glyph`/`was_on_glyph` fields are gone.
    - PROBES ANSWERED (relay live2-c153-0750.md "skasm probes", rows 9371e7c5): (1) the rectangle decides iv vs i:
      without it the start pixel also reaches the Origin and live takes COINCIDENT + VERTICAL; with it, MIDPOINT. Next:
      find why the rectangle stops the Origin's vertical in ours (fit both i and iv). (2) ea167: live MAKES the line;
      the 12-04 take is stale, so ours is right there (nothing to fix; replay against the new rows).
    - (was) OPEN line-on-line-mid-iv s14: live's new take starts COINCIDENT at x 0 + VERTICAL (Origin's vertical across the
      line, 0.5 px from the midpoint) where take i, same pixel, keeps MIDPOINT; the only difference is i's rectangle.
      Our 1 px "crossing near a midpoint is the midpoint" rule fits i; dropping it fits iv and breaks i. Probe asked.
    - OPEN ea167-trim s31: no evidence for the glyph guess (IB is the alignment source, it also lit at (-20,0) while
      drawing the arc). Probe asked (shots at s29-s31, Show constraints state).
  - 12-16 19:08 STATE. QUEUED e7090863 (4 commits from skasm-mac, on main 03b492153d+): tangent to another
    sketch's line + EDGE kind; band rule + Dimension/Trim drops; Trim jr1 (lone curves light, free point lights, a
    selected fit point / spline handle drops and the fit point stays dark, Escape clears Trim's kept selection,
    `SketchEditor::trim_dropped`); runner: a "jump" step is one move (crates/app ui_script.rs). The lead reports the land.
    - Checks: Mac clippy clean (scene, psui all targets, app); scene 462, psui 1264. Replays: rp58 trim-a/b/d jr1 3/3;
      rp56 the 10 hms1216 seeds all match; rp57 21/24 (the other 3 below or fixed).
    - Not from this stack (reported to the lead): Measure "Point"+XYZ vs "Length" (dim/line/none/offset/trim-c);
      offset-a/b tool Construction vs Offset; offset-d Offset keeps the handle; line-h-iso: an empty iso click selects the
      Right plane; ea167-trim s31 Line tool; drag-over lighting (none-f/g, line-g) belongs to psui.
    - If the land fails: fix forward in skasm-mac, then land.sh again.
    - NEXT 1 (lead 15:4x): live2's drift check changed sk547 x3 and sketch-line-on-line-mid i-v (relay "live drift
      check", rows c46f8524). Recheck the inference against them. With it, sk550-trim-wide-hover-selected s38: live drops
      the selection on a single 118 px move along the selected line, which conflicts with my 12-10 "moving along keeps it"
      rule (be5a53111e, sk547 s37); our runner walks that step (live moves: 1).
    - Lead's queue (19:1x), status at 19:15. Two commits on top of the queued stack in skasm-mac, NOT queued; land them
      after e7090863 lands:
      (a) DONE 5eb2cba0af. Offset started on a selected arc or circle centre drops it and keeps the Construction button
          shown while Offset is on (`offset_centre_shown`; offset-a s136, -b s78). Test offset_on_a_selected_centre_*.
      (b) DONE fe1fddab40. Offset on a spline plus its handle offsets the spline alone (offset-d s138). Test
          offset_on_a_spline_and_its_handle_*. Scene tests 464 ok, clippy clean. Not replayed yet: rebuild, then replay
          offset-a/b/d t1+t2.
      (c) ea167-trim s31, IN PROGRESS. Live never makes the line: its first click at (0,-5), 18 px below the origin and
          ellipse centre, hovered "IB" and did not start a line ("lands on the origin": live2's seed note); the second
          click (0,15) and Escape leave nothing. Ours makes the line. Leading guess: the click hits the centre-on-origin
          COINCIDENT tile (sketch_glyph_feel_tests: a Line click on a lit glyph selects it and starts no line, and the
          next click clears it). Not verified, there are no live shots: check where ours draws that tile, or ask live2
          for a hover probe at (0,-5).
      (d) Under Trim live lights a spline's fit points and the spline (jr1: the fit point and handle tip light the same
          pixels as the spline; ours lights the arm at the tip).
      The Measure "Point" readout and the empty iso click went to psui. live2 is removing the old hms1215-trim walk seeds.
    - Drift recheck rp59 (b65 = the queued stack): 6 of 9 match (sk547-trim-hover-selected, -line-tool-hover-line,
      line-on-line-mid i/ii/iii/v). Open, my next items:
      sk547-line-rubber-hover-mid s28: live MIDPOINT, ours HORIZONTAL;
      sketch-line-on-line-mid-iv s14: live COINCIDENT (+VERTICAL), ours HORIZONTAL;
      sk550-trim-wide-hover-selected s38: selection live 0, ours 1 (a single 118 px move along the selected line;
      my be5a53111e rule, the new live take wins).
    - Old walk seeds hms1215-trim-a/b/d--t1/t2 contradict jr1: live2 to drop them.
    - Open: a-stop-quarter x4 (psui's pixel-centre point square vs live at 8 px).
  - 12-16 05:2x STATE. 8e4fff57 (fallback: the 3 px pre-click midpoint wake dropped) queued 03:11, not on main at
    04:4x (lead reports lands). b56 (= fallback) rp40: 35/42 (b55 34): 2p5-off fixed; -hover-line-middle-then-end-
    above-it, -midpoint-wake-added-point-undo-steps, -second-line-reuses-point s26 still add a point: line 2's
    midpoint (id 5) is woken between steps 17 and 24 (dump wokenMids [2,5] at s24): the jump from line 2's end to line
    1's midpoint passes ~4.5 px from line 2's midpoint (a Midpoint snap in passing if our replay steps the move; live
    "moves": 1); then the end 7.5 px off its level levels (see the reach edge below). Check how 18:59 matched (harness
    moves?) before changing the wake. rp45 on b56 + b57 build + rp46 (22 hms1215 none/line a-f seeds) chained (local
    task; vibe2 ~/tmp/skasm/rp45.log, rp46.log). Replay scripts now in vibe2 ~/agents/skasm-keep (rp.sh NAME seeds...;
    rp40.sh, rp41.sh, rp46.sh): ~/tmp/skasm prunes scripts after 12 h (rp40.sh/rp41.sh were lost 04:1x; rp41 never ran).
  - COMMITTED, not queued: 7a96d1ac89 a circle's rim on a straight model edge's line in the plane (off the edge too,
    within 6 px of the touch point, as the hovered-edge rule) is TANGENT (psui (g), live hms1215-none-c/-line-c s35);
    model_line_tangent() after infer in pointer_move and reinfer; unit test a_circle_rim_on_a_model_edges_line_is_
    tangent_to_it_as_live_hms1215. t91 Mac: clippy clean, scene 461 ok, psui lib 1258/1 (the failing
    a_part_corner_at_the_origin_clicked_into_merge_scope_is_the_origins fails on main too: lead's mac-watch 01:36,
    02:43). Land after rp46 shows none-c/line-c s35 TANGENT and none-a/b, line-a/b unchanged.
  - psui 05:0x: woken point/vertex glow missing under Line = draw (nothing reads `woken` / `woken_point`): told psui.
  - live2 hms1215 d/e/f landed (index.md rows): spline (37.5,-25) preselects the end handle; tip preselects under Line
    unselected; Trim lights the whole spline from curve/fit point/tip, the end only itself; Offset: the end lights the
    end-handle segment; dimension doesn't light under Line; drag targets light like Line hover. Replay (rp46 has
    none/line d-f; dim/trim/offset d-f next), behaviour diffs mine, look diffs to psui.
  - Reach edge (rp45 a/b/c/d series, 18 seeds): the end is 7.4998-7.5005 px (4-decimal live data) off the woken
    midpoint's level; live free, ours levels. The Origin case (ev1214-session-hover-on-selected s29) took HORIZONTAL at
    7.4997 px above the level. A plain <= 7.5 fits both; ours may measure a hair under 7.5 from our view's mm/px. Check
    our screen metric's px size vs live 0.275365 before any change; don't fit 0.0005 px.
  - REAL FIX (after): live2 00:47 rule (relay live2-c153-0750.md): a midpoint wakes when the LINE is preselected,
    points only when themselves preselected (our 7.5 px snap box: OK), ends never. Live's line pick doesn't fit one
    distance: 2p5-off rested 4 s 2.5 px off line 1 (slope 20 deg) with hover []; the grid woke at 2.8 px, not 3.7
    (line 2, 58 deg). Don't land a guess.
  - Older diffs: line-end-on-line-middle s17 and sk547-line-rubber-hover-mid s28 (live MIDPOINT snap, ours aligns
    with line 1's start), below-profile s47 TANGENT vs PERPENDICULAR.
  - LANDING (lead 23:3x): skasm-mac = the 5ea25aa9 stack + 50ad07c114 + a new commit (midpoint-only wake, perp-c,
    drw431, dr454, tx161) = 9b0b641a0a, land.sh from skasm-mac 12-16 00:0x (folds the failing 5ea25aa9): QUEUED 5c5f4ff8 (6 commits).
    t86-t89 clean (psui full lib, drawing, scene sketch_mode, clippy); a pasted text alone keeps `pasted` (reads its 5
    lines, live tx161 s36); the glyph test's centre is whole-pixel down now (the unlit wrapper is a pixel short only right).
    New commit: (1) the woken line's ENDS are out again (woken_mid_ends removed; lead: "midpoint only, as before"):
    s47 levels with the construction line's MIDPOINT (point + MIDPOINT + HORIZONTAL), walk-40ms with nothing; the
    grid's "on the line" stop levels with line 2's start: open, the grid test no longer asserts it. Lead asked live2
    for a walk-vs-stop probe on the ends: implement a split only if ONE rule matches grid, s47 and walk-40ms.
    (2) glyph reach: GLYPH_HOLD_MARGIN gone; 5 px above/left/below, 4 right fresh, 5 all round once lit (live2
    ev1215-zprobe-perp-c 4 takes f5e6985b: 534 selects coming from the right or sliding down, 535 never).
    (3) drw431: the frame line is an invisible first pick that holds the Dimension tool: nothing previews, nothing adds
    or places after it (12-15 reads/reads2: the edge after it reads nothing; 12-06's 7.740 doesn't repeat).
    (4) dr454: the hole-table origin isn't read as selected once OK starts placing. (5) tx161: a paste of texts alone
    keeps the tool (no Transform), pasted pieces stay selected.
  - b54 replays (vibe2 ~/tmp/skasm/rp4N; sc4N scenario dirs; rp4N.sh): rp43 7/12 (fixed since: perp-c from-right,
    drw431 x3, tx161), rp42 0/4 (dr454 x2 fixed since; ea167 x2 open), rp41 32/45 (s47 x7, walk-40ms x2 (ends: now out),
    arc tangent x4 open). rp40 (midpoint 29 + 13) and rp44 (dt157 x4, Offset click-space x6, hexagon t1, loft re-take
    50f16e96, hms1215-line x6) wait on vibe2's slot (local waiter task; rp44 follows RP40-DONE). After the land: build
    b55 (bNN.sh = b54.sh relabelled, NOSHAPE_RB_HOST=vibe2) and rerun rp43/rp42/rp41/rp44.
  - OPEN, next in order: (a) s47 (live: TANGENT to the circle (15.15,10.05) r 4.75 + HORIZONTAL with a point at the
    construction line's midpoint (47.6382,3.0979); ours aligns elsewhere). (b) arc-tangent takes ev1215-sketch-line-
    tangent-from-outside-arc-{upper,lower} s26: live 3 entities / ours 2 (live: the start is also HORIZONTAL with the
    arc's midpoint, y 0.1377: a point entity). (c) ea167 Trim at (-14.2,5.74): live deletes the whole elliptical arc and
    KEEPS its end points as points (-20.10,0), (0,8.12) (line-first: only (-20.10,0)); ours deletes them too.
    (d) lead 21:4x (seeds 91bff1a4, 97932d9f): dt157 corner drag keeps the rect's ANGLE and the corner OPPOSITE the
    dragged one (dt157: B dragged with A pinned adjacent turns about A); Offset 19:19: a lone circle (construction or
    plain) offsets; the polygon's construction circle pick -> no offset; made plain -> the pick takes a hexagon edge,
    preview, click still no offset; a circle preselected when Offset starts is toggled OFF by the pick.
    (e) hms1215-line matrix (b5db7a15, live/skasm/sketch-hover-matrix-1215/index.md): L clears the selection; a woken
    point keeps its hover colour + preselection off it (JFE,IB); dashed alignment from a woken sketch point 20-30 mm
    level with the pointer, none from a model vertex; Line hover glow 11 px (5 px with no tool). Same index, 9e3942a2
    (Dimension/Trim/Offset): Dimension clears a prior selection; every curve, point, centre, model edge and vertex
    preselects. Trim keeps a prior line/arc/circle/point (not a line end or centre); hovering it under Trim drops it;
    a lone line's middle, centres, the point, model edges/vertices never light. Offset: a prior line/arc/circle starts
    the offset at once (preview copy); a line end preselects its line, a model vertex its edge; centres/points never.
    Preselection under a tool 7-27 ms after the last move (52-161 ms with none). (f) loft re-take
    (50f16e96): circle on Plane 1 at its (0,0), COINCIDENT with the projected origin, r 4.957.
    (g) psui FYI: hms1215-none-c--t1 s36 (main e64743a054): sketch on the block top, block (30,45)-(70,65); Circle
    centre (20,25), rim (30,25): live [HORIZONTAL, TANGENT], ours [HORIZONTAL]: the rim on the edge x=30's extension
    below its 45..65 span makes the circle TANGENT to the model edge (its line?). 91 states left in the seed.
  - Hexagon: s101 spline end-handle drag asked live2 (REQUESTS 12-15 21:08: fit points after the drag); s134 answered
    in (d). L2EE: rp30 (4 seeds) once the stack lands, then close TICKETS row 85. Row 48 (5 line2-end-then-start-*) and
    row 873 wait on live2.

## Moved from the handoff 2026-12-22 12:05
### STATE 2026-12-22 09:32 UTC (newest)
- Print less per command: cap every listing with head; no code ranges over 60 lines, see.py 2 steps at most.
- ON MAIN since 08:5x: the seven commits, last one 4ec269a6c8 (fillet leg, handle reach, remeasured Length, a Point after one on a circle's centre, a point
  dragged with a selection, SPLIT-CROSS, the replayer's rests). The lead and qa have the sha; they go into the 17:00 cut if last-green has them by 13:00.
- NOT LANDED: 4 commits, worktree skasm-mac, branch agent/skasm-wakejump, HEAD 0699e1ec88 (on main of 09:27):
  1. 8e91a65fc3 WAKE-JUMP; 2. 4b6292230f an ANGLE placed inside the closed loop its lines bound is made (uf4 s249; bk471's refusal now only for the
  distance of two parallel lines); 3. 1cd4588a27 Mirror copies a loop's last side though both its ends are mirrored already (uf4 s437); 4. 0699e1ec88 a
  patterned slot's copies keep their 4 corners COINCIDENT (uf4 s497; linear pattern only, circular not measured).
  GREEN before the rebase: sketch 66 + 250, scene 598 + 10, clippy both. UI: all 1352 with commit 1 only; the dim filter (69) with 1-2; the mirror filter
  (10) with 1-3. RUNNING: UI filters pattern and slot on ymini2 (~/tmp/skasm/patui.log). A background script lands the stack if they pass
  (~/tmp/skasm/land4.log ends QUEUED or NOT LANDED); the queue runs the full UI tests.
- SPARK: sb.sh rebuilds the pool's app from 0699e1ec88 (worktree skasm-uf3, log sb.log): main plus these 4, so the counts are main's once they land. The
  build runs beside the slot's job.
- POOL: my ticket is parked behind bool's gate and comes back by itself (11:30 at the latest): don't restart it. 13 takes (pool.txt on spark: uf4 t1 / t2,
  hooksnap t1 / t2, boxclick t1, k1, k3, k3d, sktools2-split t1 / t2, splhandle t1 / t2, extend2 t1); output all/, pool.log ends ALL-DONE; a background wait
  tells me until about 10:05, start another after that. Next version: 3 tickets of about 30 min each (lead).
  THEN: post the uf4 score of t1 and t2 with the first step that differs, tell psui which look steps after s248 are valid, read pd.sh <take>.
- WAKE-JUMP as coded: the sketch's ONLY line; the pointer goes in one jump from its last point to within 58 px (x and y) of its first; the jump runs within
  60 deg of its direction (48 took it, 72 not); the next line is STARTED where the jump landed. Test: 28 of live2's cases, a level start, an earlier line.
  hm1218-wake3 g passes (it lands elsewhere before the click). sk537 / sk544 were never against it: 5.63 px/mm, their starts are outside the square.
  STILL OPEN, listed, not fitted: sd385-glyph-parallel (start 56 px plumb above, live none; live2's replay queued) and ev1213-sketch-selected-line-
  hover-its-end-and-other-line (55 px plumb above, line 2 aimed 5.3 deg clockwise, live none): both probably differ with the rule on. "Only line" rests on
  one take (third-line-3deg-off-second): asked live2 for a case with an earlier line (relay 09:07).
- uf4 WITHOUT the replay: s330 and the rest to s345 only followed s249; s428 was a click 5.2 px off the side s198 moved. No other new cause up to s514 in
  the 06:52 results. ~/tmp/skasm/newdiff.py <take> <from> <to> lists where a state field starts to differ (not coordinates).
- Asked of live2 at 09:07: DIM-INSIDE-LOOP (bk471-sketch-extrude s112 made the distance that four takes of the same sketch refused).
- SPLIT-CROSS: s151 differs still: live splits an arc at its middle, te150-split-arc didn't: ARC-MID-SPLIT asked.
- LEFT WINDOW (lead's question): "1-2 px wider on the left" is 7.5 px from one pixel right of the pointer, already used for the arc end, the handle and
  Split. It explains none of the steps still open.
- LEFT in hooksnap: s628: also the tangent arc keeps its radius and far end in live: one shape only, CHAIN-DRAG asked. hooksnap t1 s528: live ignored a Ctrl+Z.
- SPLHANDLE-PLUMB (live/sketch/splhandle-plumb.json, relay 06:28): plumb right 6 yes, 7 no; left 8 yes, 9 no; level 6.5 yes, below 7.5 no, above 8.5 no. The
  spline's own first and middle points snap once woken. The same 1 px shift shows in SPLIT-CROSS and the arc end: maybe general, not proven.
- Still asked of live2: PTCIRCLE-LEVEL, DRAGCLICK, MIDSPAN, CHAIN-DRAG, ARC-MID-SPLIT, DIM-INSIDE-LOOP, the WAKE-JUMP leftovers.
- qa's DRW-INSERTED-VIEW-SELECTION-KIND: EDGE holds (10 takes, 11-14 to 12-09), VIEW only in drw-insert-view-top-1to1 (11-15, the only Top at 1:1); qa asks live2 for a
  retake. Still VIEW = a real rule, code it (drawing_ui_state.rs, commit 4b745c8ad0).
- Curve reach unexplained, listed: ptcdist 0-circle-4 / -5 (4.5 px, not lit). In tests use live's own pixels (pointer = pixel + (0.5, -0.5)).
- Lead 02:22: don't loosen a test's tolerance without a live capture. HOOKPICK is final (lead). spark is open for replays (DECISIONS); one heavy job there.
- Waking rule (on main): a jump off a line doesn't wake it (hm1218-wake s154, s182, s346); a short line wakes once a walk along it leaves its middle
  (hm1219-unwake-plain, -shift s45), not from 8 px beside it (0bcd9163c0); the pool's wake and unwake takes all match.
- Older takes not in the repo (~/tmp/skasm/snapk/tests/ui-parity -> snapchunks-stage; run trials.py / stepdiffs2.py from ~/tmp/skasm/snapk): k3d
  s120 is the corner fix above; s104 varies in live (fast drag: k3 joins nothing, k3d the arc's start): not fitted. k1 matches since 12-22.
- ~/tmp/skasm/trials.py <take> <a> <b> [ours.json]: steps with pixels, live hover and constraint differences; tanspan.py: lines tangent to arcs.
- USER-FLOW-4: ignore rows from s515 on until counted on a build with psui's 4039eab1 (lead 00:47).
- ~/tmp/skasm/stepdiffs2.py = stepdiffs without constraint lists, constraint deltas printed where they change.
- DRAGCLICK: after a spline handle drag with something selected the next empty click keeps the selection (12 of 12 in live:
  splhandle s136, s182, s208, s234, s260; sktools2-spline s162), ours clears it. Other drags unknown: don't generalise yet.
- LISTED, not fitted: splhandle s125, s171, s197, s223, s249 (live bends the spline on a handle drag with a selection, ours moves
  it whole; 5 seeds, no rule); extend2 s130 (varies between live's takes).
- CLEANUP when done (vibe2's skasm-uf3 and ~/tmp/skasm are gone): local worktree skasm-uf3 and ~/tmp/skasm/all-0252; spark ~/agents/skasm-uf3 and ~/tmp/skasm; ~/tmp/skasm/wake-jump.patch (shelved, ev1213-sketch-second-line-1deg-off-parallel s16) once WAKE-JUMP is coded; the skasm-mac copies there and on the Macs are in use (land.sh precheck, tests):
  remove them only when the worktree goes (deleting vibe2's cost a 12 min cold clippy). vibex9 is gone for good.
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- Four fillet runs live slides one more line (none/h BL, w TR, w BR): keep listed until a capture explains them.
- fit-wake 50/54/58/62/in: all match on green (rp166): fit-wake-54 is closed, nothing to fit.
- USER-FLOW-3 t1 (core's list, 13:24): no sketch steps.
- USER-FLOW-3 t1 before psui's plane fix: 146/481, s1-41 (spline + tangent arc) match; s111 was the 100 mm plane
  (psui's d4e14e86c1). vibex9 ~/agents/skasm-uf3 (13 GB) to remove when it's back.
- LANDED 7cc0ab61c3 (s1822): held_square_snap, the lit point's 8.5 px square; parked/skasm-s1822 deleted.
- LANDED c151a43965: PTCIRC (Point tool aligns with the points it placed, 30/36 live clicks), s52, s85. qa: USER-FLOW-2
  299/317 on green 1f5aabf8dc, no sketch diffs left (rest psui's; Mirror 1 a ruled known diff). skasm-ptref and its
  copies (vibex9, vibe2, skasm-keep/noshape-pt) removed.
- PTCIRC unexplained (lead: list, don't fit): 190 V170 vs live V180 (tie), 280 ours adds V80 at 0.02 px, 290 H250 vs
  H280, 330 V30 vs V20 (live point landed at 332 deg, AlignBoth off the circle), 340 follows 330, 350 V10 vs V340.
- sktools2-point t1 s153: pre-existing (same on green, rp162): a click at (68,0) on a circle's rightmost point, level
  with points at y=0: live HORIZONTAL only, ours HORIZONTAL + COINCIDENT.
- use s70 -> psui (relayed). hooksnap s327 starts at s120 (Point on the slot arc, ours = foot of the pixel centre,
  0.47 px off live). Seeds (~/tmp/skasm/ptcurve.py, chordfit.py locally): pixel-centre foot fits 4/6 within 0.06 px,
  misses boxclick s148 0.88 / hooksnap s120 0.47; an 18-chord polygon from angle 0 fits all 6 within 0.19 px. One
  parameter on 6 seeds: ask lead for a live2 Point-on-circle angle sweep before fitting.
- rp141 old diffs unchanged: extend s151, extend2 s144, splhandle s103, wake/wake2 s155; dimdraw needs timeout 2400.
- fit-wake-54 also differs at its start: live levels L2's start with the Origin 7.5 px below it (pixel point), ours
  doesn't (in_h bottom edge out). Not fitted yet.
- zreach start-out: L2's end walk passes 1 px from L1's midpoint (wakes it in live too); live keeps L2's own VERTICAL,
  ours VERTICAL to a midpoint point (link_woken_mids + MIDPOINT). Check what our end click infers (rp139/140 logs).
- INTERSECT s47: INTERSECT_MISSES already exists; s47 is which face the front-top edge pixel picks (front in live, top
  in ours). intersectface takes are in rp137.
- Then: use s70; hooksnap s327, extend s151 / extend2 s144, splhandle s103 / s148, k1 s556, k3d s104.
- psui owns the sktools4 refused-pick rows (coincident, parallel, perpendicular, equal, tangent, symmetric).
- Known old diffs (not regressions): trimdrag s149, fillet s203, sk553 s35, short-hover s18, wake/wake2/wake3 PARALLEL
  s155/s135, unwake2-chain2 s51, chain3 s55, ctrl s63; transform3 s78 focus.kind (psui's).
- rp128 outputs kept in vibex9 ~/agents/skasm-keep/rp128; scenarios (with starts.json, cornerturn and p26far takes) in
  ~/agents/skasm-keep/rp127sc; rp131.sh is rp128.sh with a new take list (p26far, narrow, snapk2 now on main).

## Moved from the handoff 2026-12-24 15:24 UTC

### STATE 2026-12-23 01:50 UTC (older)

On main: the far text pick, 898a7e0df4. **In the land queue: the fillet frame d1e9818e** (worktree skasm-uf3, in check since 01:46; the lead lets it land).

**HELD by the lead (01:48): no new land from me until core's second release fix is being checked** (vibe2 ~/land/daemon.log, a new core-* batch), and the 05:00 candidate
must not grow. I stopped skasm-land's land.sh in its precheck (nothing queued, nothing left running on vibe2). Then, in this order, each on its own:
1. **agent/skasm-next, 84aafb5a18**, worktree **skasm-land**, clean, rebased at 01:21: run `tools/tiers/land.sh` there again. tknx is read: its own takes match live, or differ just
   as on green, or are fixed by the later commits below. Its old tip's later commits are NOT in it.
2. **agent/skasm-rim** (worktree skasm-nx, clean) sits on it, oldest first; hash, what, what it waits for:
   - bd3af0f552, a9c7fb0c5b, bf18b2dfa2 of before the rebase (Min dist order; Coincident width, pattern with its direction line, elliptical arc over its centre, tangent run of
     20 degrees; the arc's sweep over its centre): wait for tktip (sp154c, sk35-tangent-arc-*, hm1217-cpat-c, pg205-ellarc-other-way / -way2).
   - the rim drag (was 9349d18cd0): waits for tktip (sc183-*, rims, sketch-drag-*).
   - bb2943fbe1, a selection dragged by its Point on a slot's round end (was 1039cafc09; the user's own session): waits for a replay of hm1219-hooksnap--t1 / --t2 on a build with it;
     no ticket has it.
   - f83271c40e, sn152: the "both points at the last line's pixel x" VERTICAL took half a pixel; in the tilted view the ends are 0.09 mm apart and live adds none. Now 0.05 px.
     The new case fails without the fix, scene lib suite 626 passed. The take itself hasn't been replayed with it.
   - the tip, tools/ui-parity/run.py only: see "zreach" below.
   Suites at f83271c40e (ymini2): solver + scene + UI 2,336 passed, 0 failed. Clippy there printed only vendor warnings in its first 20 lines (the list was cut): let the
   precheck confirm it.

**tknx is done** (202 takes; app-next = old 692c2bd71c + the frame). Assembly takes: 68 match, 20 differ. asm-import-step-slider-pin-on-r4-fillet-ok matches. 18 of the 20 give
the same first difference on green, -rev-drag-spin has -drag-undo's numbers, -cyl-limits-axial-drag gave no line on green (its sibling -axial-down is the same). ex135-* (6) differ
in focus / dialog steps and gave no line on green: not compared.
- Same on green: sk35-coincident-points-ba s15, rp133-reedit-individual. Better than green: sk546 (green differs at s34, ours at s44: perhaps the rim law, not in tktip).
- **recttile2-r still differs**: the tile rule is in the build. The script: Shift+click on the upright by a walk of (-53, -80), a jump to an empty place, right-click at (+34, -23) from
  the click. Not explained; replay it with loc.sh (its dump has glyphs and glyphRow) on the first green with skasm-next.
- To read: hm1218-glyphs t1 s106 (a tangent arc's end, VERTICAL missing), hm1219-pointpick-glyph t1 s67 (a HORIZONTAL too many), snapprio-k5 s426, -k6 s500: no result on green yet. All are in tktip.

**tktip** (107 takes, unit skasm-tktip, waits on spark behind psui and qa, log ~/tmp/skasm/tktip.log): app-tip = old bf18b2dfa2 + frame + text + rim. Not in it: bb2943fbe1, f83271c40e.

**Open rows, ours:**
- **zreach in the 1440 and 1280 windows: the cause is our replayer, not the sketcher.** For a graphics area narrower than usual run.py widened the feature list (right for the lane with a
  587 px list), so the view lay 479 px further right while each walk still started at live's rest pixel: the pointer jumped off the line first. run.py now makes the window as
  narrow when the take's height isn't 992 or 1079 (66 takes, all zreach). Replayed on green with it: w1440-preach-36 t1, -preach-53 t1, -wake-in-nc t1,
  w1280-preach-36 t2 match in every state but the start's tooltip (live's recorder left the pointer on a link; 35/36, 45/46). Left: that start tooltip, and the other 62 takes.
- **te150d-perp-p1 s20** (live PERPENDICULAR, ours VERTICAL): `lines_left` (sketch_mode.rs) measures CAME_FROM_MAX_DEG = 24 in the sketch plane. This view is tilted: 45
  degrees in the plane, 24.1 on screen. Measuring on screen needs a limit just over 24.1 (the live bracket is 22 to 26). Not coded or tried; p3 is alike, p2 and p4 (a hover elsewhere
  first) are VERTICAL. Live walks to the start in 2 moves, the first 10 px off the line, ours in 5, so the reach check in the same function may matter too.
- **drag16-sk-glyph-horizontal s10**: a drag from px (1361, 543) up 60 px: live selects nothing, ours 1 item. The press is about 20 px below the line in the iso view
  and no tile shows in ours; a guess: ours box-selects the line the drag crosses.
- **pg205-ipoly-q-side2 s30**: not the tile's margin. Live takes the construction circle 1.6 px off over the polygon's side under the pointer. Asked of live2 as CIRCLE-OVER-SIDE.
- **HINGE, hm1222-userflow5 s178** (P3): live's pointer turns the part to 89.72, ours gets to 90. live/skasm/hinge-limit-1222.json has the angle per move; the pointer on the
  part's plane, the nearest on screen and one fixed arm don't fit (2.5 degrees off at best): ~/tmp/skasm/hinge.py. Nothing turns in the first two moves.
- PTCIRCLE-LEVEL is answered (level with the Origin only, 0.068 mm off the circle), not acted on. POINT-TOOL-JUMP-SNAP (P3) stays.
- qa's sample-2 is read; sample-3 and the new rest have no .score yet (spark:~/agents/qa-parity).
- **live2**: only CIRCLE-OVER-SIDE, DRAGCLICK (e) to (i), hm1222-wakejump6, MIDSPAN, ARC-MID-SPLIT, DIM-INSIDE-LOOP are open.

- **Worktrees**: skasm-mac (detached 5cca32a88d + the uncommitted debug test) isn't needed any more and can go with its copies; its target on ymini2 is deleted (53 GB). loc.sh runs from it:
  use locn.sh (the same from skasm-nx).
- **To clean up after landing**: worktrees skasm-land, skasm-nx, skasm-uf3 with their copies on ymini, ymini2, vibe2 and spark; branches agent/skasm-next-pre, agent/skasm-text; spark's app-next,
  app-tip, tk-next.sh, tk-tip.sh, tktip.bak, rp178sc; ~/tmp/skasm/s2, textfix*.patch, dbg-preach.patch.

### STATE 2026-12-22 23:04 UTC

- **ON MAIN**: a04b011a12 (lit stack), 764ab42bb4 (hinge), 0bbdc72ae2 (a point beside a constraint's second tile; in green ce23b55d47, ea167-delete and pg191-ellarc-delete match).
- **agent/skasm-next, tip 692c2bd71c, clean, NOT QUEUED, for 17:00** (worktree skasm-mac; still on top of 609cad5d38, on main as 0bbdc72ae2: a rebase drops it). The 11 commits of
  595bfe576f (hooksnap s629, sk547 s14, Equal on circles, parx, Coincident on lines, aligned rectangle, Mirror box drag, pasted text, clippy, the frame fix) and, new:
  - **4efbf8bb15 SLOT-RIM-DRAG, coded** (`place_slot_by_rim`, solver.rs): a Point dragged on a level, sized slot's round end places the whole slot (x alone where it reaches, else
    least change with y 7 times x), then the solve confirms it on a copy. The three slotrim2 cases and hooksnap s649's numbers are its test. An upright or slanted slot keeps the old drag.
  - 22c899bb72 an upright line's tile beside the walk onto it (hm1217-recttile2-r s45); e6c743a64a the replay opens the Slot / Offset group under either name (10 takes);
    692c2bd71c a test only (sk35: passes with and without the stack's changes tried, so it doesn't explain the take, which still differs on green cb76678f66).
  Tests: at 4efbf8bb15 solver 66 + 257, scene 623 + 10, clippy clean on both, UI 1,372 passed, 0 failed. After it only the 47 tile tests, app clippy and the sk35 test ran: rerun
  the scene and UI suites on the tip before queueing. Drop d55262396a from the stack if the frame lands first.
- **The fillet frame, 6ee955396a** (worktree skasm-uf3, branch agent/skasm-frame), alone, NOT QUEUED: queue it when the mate takes in tknx match.
- **REPLAY tknx** (unit skasm-tknx, third in spark's queue at 23:00, not started): 171 takes now. Its app-next was replaced at 22:59 by a build of 692c2bd71c plus one debug field
  (`linesDBG` in the UI-DUMP; not committed). Added: snapprio k5 / k6, zreach wake-nc and preach, and qa's sample-2 sketch misses (sk35, te150d-perp-p1, vperp2, drag16-sk-glyph-horizontal,
  recttile2-r / -t2 and others). `hv` in it is my own variant of sketch-hover-over-c, always "differs": read its linesDBG only. Log ~/tmp/skasm/tknx.log, results spark:tmp/skasm/tknx.
- **OPEN, a real bug: a text picked 70 px away from itself** (sketch-hover-over-c s33: two texts "HH", iso view; the click at (10,48), 1.4 px from the rectangle's top line, picks entity 26,
  a box line of the second text; live picks the line). Next: read `linesDBG` of step 33 in spark:tmp/skasm/tknx/hv.json.stderr, or ~/tmp/skasm/dbgtext.log (the same sketch built in a test).
- **qa's sample-2** (app of 14:07): my reading of its sketch misses is in the relay (23:0x). Open there: recttile2-t2 s74 (row after a jump, no rule known).
- **HINGE, hm1222-userflow5 s178**: ours 90, live 89.7217, both takes. Open, P3.
- **SETTLED: `moves` in a recording counts the recorder's calls**, not pointer moves (live2-scratch/uip/run.mjs:9).
- **WAITING FOR live2**: HINGE-LIMIT-STEPS, COINCIDENT-N-LINES-3, RIM-DRAG-PATH (new, P2: a fillet's or slot's arc pulled without a Point; the centre after each move).
- **tk9's 26 differences, what is left** (~/tmp/skasm/tk9.log; `tk/` also holds logs of an older app: check their times):
  - in the replay: sn152 s20 and ev1213-...-1p5-outside-circle-rim s17 (first move after `l`: should be fixed by the lit stack), dt157, mirror-box, tx161, parx, sk546, sk547.
  - takes to redo or leave: tx186-new-italic, tx187-style-memory (Bold / Italic carried over in live's account), tx186-edit-bold (menu row older than hm1217), ev1211 / ev1212 "Delete 2
    sketch entities" (P3, text seen from below).
  - not fitted: ea167-drag-rim s30, pg164-ell-drag-rim s27 (live scales the ellipse 1.6564, ours 1.6502; no simple reading gives live's), sc183-fillet-drag-arc s37, om190-offset-ellipse.
  - not read: tr171-default-jsdrag-empty s28, text23-off-face s27 (a region reads FACE in live), hm1220-zreach t2 / t1, hm1218-snapprio-k5 s427, -k6 s501.
- LISTED, not fitted: ev1213-sketch-chain-slanted-then-perpendicular-exact s10; session-sketch-heavy s61; psui's session-sketch-2 s139; snapprio-k4 t1 s649.
- THEN: one docs commit closes the tickets whose takes match (qa's rows first: SK-CONSTRAINT-WHICH-MOVES P1, SK-INFER-SAMPLE-1222, SK-CIRCLE-TANGENT-TO-EXTENSION, SPLINE-HANDLE-SAMPLE).
- HOSTS: rb.sh's default for skasm* is ymini2; when another build holds it, `NOSHAPE_RB_HOST=ymini tools/tiers/land.sh` (the precheck took 96 s there, 5 min of waiting on ymini2).
- CLEANUP: ~/tmp/skasm/rel (1 app) after the two takes; worktree skasm-uf3 and its copies after the frame fix lands; on spark
  app-next and tk-next.sh after tknx.

### STATE 2026-12-22 17:05 UTC
- Print less per command: cap every listing with head; no code ranges over 60 lines; never print a spline's `curve` or whole states. Context cap 200k.
- ON MAIN: everything to 3c48c01ad9 (the spline handle and arm drags).
- IN THE LAND QUEUE since 16:08: c879338eb4 (5 commits, branch agent/skasm-walkjump2): the walk rule and PARALLEL's reach, a handle picked at its tip, a drawing
  tool started with Construction lit, a click in space places no offset of a polygon. UI 483 + 878, scene 606, solver 254 + 66 passed. If it fails, that comes
  first. When it lands: its sha to the lead AND qa, for the 05:00 cut.
- NEXT TO LAND, on top of it: worktree skasm-mac, branch agent/skasm-lit, 4 commits. LAND IT when c879338e has landed (requeueing from skasm-mac before that
  folds and restarts it); UI halves on ae2178740a: ~/tmp/skasm/wq-1.log and wq-2.log.
  - a30a11c185: THE LIT RULE (`lit_line`, `lit_from`). A pointer move wakes a line when it lands within 7.5 px of it (from the middle of the pointer's pixel)
    with neither its ends nor its midpoint in the 7.5 px square round that (its middle 0.55 px right, 0.45 px down). It replaces the walk rule, its 58 px box and
    60 deg and the 45 px short line. Fits all 102 recorded places and all 833 two-line live takes (~/tmp/skasm/litall.py, litn1.py).
  - c7c1fb7608: the same rule for another shown sketch's line (hm1218-parx s160: SKETCH-PARALLEL-OTHER-SKETCH-WAKE).
  - ae2178740a: a start on a line's midpoint wakes it too (the snap matrix's two perpendicular rows).
  - the commit after it: live2's hm1222-steep6 as test cases, 12 of 12. live2 gives the ends as drawn, half a pixel off the clicked pixels: in those the midpoint
    is 1155, and 8 px before it is dead, 8 px past it wakes. PARALLEL-STEEP is closed.
- REPLAYS on spark: tk1 done, 40 takes match; hm1218-parx (the rule above) and hm1219-unwake2-chain2 / -chain3 t1 + t2 differ (ours adds HORIZONTAL to an
  unrelated line's end 7 px off the start's level: which point stays awake; one setup, listed, not fitted). tk2, tk3 and tk9 wait in the slot (units skasm-tk<n>, logs
  ~/tmp/skasm/tk<n>.log); their app is ae2178740a (worktree skasm-uf3). tk9 is short: hm1218-parx, and the old waking tickets EV1213-SKETCH-HOVER-WOKEN-START,
  EV1214-SKETCH-PARALLEL-5DEG-OFF-WAKES and EV1212-DIMENSION-SECOND-CLICK. tk2 starts with sd385-glyph-parallel, the
  offset takes and the two long sketch sessions.
  - Dropped for now: 85 more waking takes (~/tmp/skasm/w8.txt) and the 165 old skasm takes.
  - tk0 read: splhandle t1 266/266 and 8 below-profile takes match; hooksnap t1 only s529 (live varies). ev1214-session-sketch-2 (s101, s115 coded, s129 the WIP),
    ev1214-session-sketch-heavy and -heavy-mirror-after-trim (s53 coded; s61: Horizontal on a slanted construction line moves the rest 2.08 mm along x in live,
    not in ours: one session, no rule).
  - THEN one docs commit closes the tickets that match (also SKETCH-SPLINE-INSERT-POINT-CONSTRAINTS, SPLINE-ARM-DRAG-RESHAPE, EXPLODE-TRIAD-DRAG,
    SKETCH-TEXT-STYLE-MEMORY, TAKES-CENTER-ARC), and the biggest cause left is next. Replay hm1222-sd385-glyph-parallel t1 / t2 too when on main.
- If ops `e2e::urdf_export_joints_from_mates...` fails a land again: `off_list` (crates/ops/src/registry.rs) hides the export's own error, as URDF isn't in
  export_parts' `format` list. Tell the lead / dx.
- POOL (spark, the code of green 21e0728b44), takes matching / steps:
  - USER-FLOW-4 t1 and t2: 534 of 534, every step (so every look step counts).
  - hooksnap t1 648/668: s529 (live ignored a Ctrl+Z, one take: leave it), s629, s649. t2 650/668: s629, s649 (arc radius: CHAIN-DRAG).
  - all match: boxclick t1, k1, snapk2-a / -b, sktools3 cparc / use / intersect, unwake plain / shift (t1), both sketch-spline-insert-points takes.
  - k3 183/184 (s466) and k3d 116/117 (s104): live varies. extend2 t1 137/157: s130, live varies.
  - sktools2-split t1 / t2 152/171: s152 (ARC-MID-SPLIT). splhandle t1 / t2 148/266: s126, the handle drag with a selection, no rule.
  - ev1214-probe-below-profile-hover 49/122: s47, commit 2 above. ev1214-session-sketch-2 104/169: s101, a spline arm drag with a selection.
  - hm1218-snapprio--t2 s1822 is replay timing: 3 of 3 short runs match.
- CAUSES LEFT PER TAKE: sktools2-split t1 / t2 s152: ARC-MID-SPLIT. hooksnap s629, s649, coded, to confirm by tk3; splhandle s126 confirmed. hooksnap t1 s529, k3 s466, k3d s104, extend2 s130: live varies, leave them.
- NEXT (lead): the biggest cause from the replays; the sketch takes of qa's 1,160-take sample as qa posts them (after each part); then the open sketch rows in
  TICKETS.md, P0 and P1 first.
- Asked of live2, open: hm1222-wakejump6 (which near earlier line stops WAKE-JUMP), PTCIRCLE-LEVEL, DRAGCLICK (a)-(e), (g), MIDSPAN,
  ARC-MID-SPLIT, DIM-INSIDE-LOOP.
- LISTED, not fitted (lead: list, don't fit): WAKE-JUMP's sd385-glyph-parallel; splhandle s125, s171, s197, s223, s249; ptcdist 0-circle-4 / -5; four fillet runs where live slides one more line (none/h BL,
  w TR, w BR); circular pattern of a slot (not measured); PTCIRC 190, 280, 290, 330, 340, 350; hm1218-wake3 and the older rows in the archive.
- qa's DRW-INSERTED-VIEW-SELECTION-KIND: EDGE in 10 takes, VIEW only in drw-insert-view-top-1to1; live2 retake asked through qa. Still VIEW = a real
  rule, code it (drawing_ui_state.rs, commit 4b745c8ad0).
- Don't loosen a test's tolerance without a live capture. In tests use live's own pixels (pointer = pixel + (0.5, -0.5)).
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- spark: only the `noshape` login, one heavy job, never work around its guard (DECISIONS). Replay build tree there: ~/agents/skasm-uf3.
- CLEANUP when the replays are done: local worktree skasm-uf3, ~/tmp/skasm/all-0252, rp174, rp178sc, u4, mini; spark ~/agents/skasm-uf3 and
  ~/tmp/skasm. Keep skasm-mac's copies on the hosts while that worktree is in use.

# Archived 2026-12-24 21:05 UTC

## Now (12-24 20:07 UTC; this part wins over everything below)

**The lead's order (17:5x):** 1) land agent/skasm-all by 22:00 for the 05:00 release; 2) the player's run over the 3,002 takes, listed by cause, the biggest first; 3) answer psui on edgemid* if it asks (not asked yet); 4) open sketch and mate differences by priority. Updated sha list to the lead by 22:30 (message_agent). Waits in the background, 40 lines a command, end at 180k.

**1. Sha list, all on main:** a70c9cf680, b2f04cb83c, 3bbc1d5e79 (Undo and Redo while a part is dragged, a drag with a mate dialog open, the box replay; landed about 17:40), 442b36cb1d (a plane's row joins the picks), 5ff56264b4 (plumb 8 px left to 6 right), ff3253cc5a (tangent backwards), e893d264a5 (the rim drag), 8d62248891 (level line across an upright one), e3d8669e58 (named model edge), 22709095e0 (a mate's quarter turn), b095b83b9a (spline handle's tip), 426c0b09ad (a value gives way to a line's end). Add the ones below once landed.

**2. agent/skasm-all is on main (12-24 19:50), eleven commits:** dd3ddd90ae (the player), b165cadcee, 98c0c8625d, 160aec40dd, 0cb102500c (run.py and player), 2d3cef73fd (a level line toward a woken upright one), abc26be44d (the Point tool's points), ddd8348447 (the value rule), a69de329d6 (no snap along an arc's radius), ac92ef3f79 (Concentric and Normal; all six sktools4 takes match), d7449ea56b (a point on a circle's centre). Tests green, 489 takes played, none worse. To do: tell qa and psui (relay) that the player exists.

**2a. OPEN FOR THE RELEASE: 426c0b09ad** (a value gives way to a line's end) may have broken dragging a fillet's arc end: cd458-fillet-arc-end-drag s37, cd463-fillet-arc-end-select-drag / -probe s41 (live: R5's value lies over the end and takes the drag; ours moves the corner), cd458-arc-end-hover s62 (the other way round). The player shows all four, with --graphics too; app-71 matches, but it was built at 16:19, before 426c0b09ad (17:11). Unit skasm-a72 (a72.log) replays them in app-72 (current source) on vibe2, list pr-00. If app-72 differs: mend `dim_label_yields`' end_past_plate or take 426c0b09ad out before 05:00, and tell the lead.

**2b. agent/skasm-midwake** (worktree skasm-par, not committed until played): a line's or arc's end the pointer lights in passing before a Line's first click wakes (live2 ev1215-sketch-line2-midpoint-wake: the way to line 1 passes line 2's START, 8 px right of the pointer; it was never the line within 3 px). Scene tests green. Unit skasm-p4 (p4.log) plays the 2,051 Line takes against the last results (all4.res): commit and land when WORSE is 0 (sketch-trim-drag s8 differed in the last run too: check it on main first). Two earlier versions (the line's ends wake at its middle) are refuted by ev1215-probe-wake-stop-vs-walk-*.
- skasm-pq (pq-00 to -02) and skasm-pq3 (pq-03): the suspects in app-71 on vibe2, behind a load under 24. skasm-v18 too. spark: skasm-sn, skasm-b18.
- qa's tickets of 19:40 (39defbc3a3) that are mine: TAKE-ASM-BOX-CTRL, TAKE-SKETCH-CONSTRAINTS (sp154r-handle-drag s38: b095b83b9a doesn't do what it was for), TAKE-SKETCH-ELLIPSE, TAKE-SKETCH-SESSIONS.
- By the player only, the app decides (pq): ac476-arc-end-origin s18 (the app's rule is in sketch_mode.rs near "centre point arc's end"), ev1213-sketch-selected-line-hover-its-end-and-other-line s17 and ev1214-probe-dim-cutoff-showcons s24 (a VERTICAL with the last line's end, given or not by timing), sn187-intersection s23 (app-71 differs: one constraint more).
- **First after the compaction:** 1) `tail -n 4` of a72.log and p4.log; 2) if a72's replays haven't started by 22:00 (vibe2's load was 43 at 20:05, they wait for less than 24), run pr-00's 11 takes on spark (app built there from skasm-par, ordinary ticket); 3) **the sha list to the lead by 22:30** (section 1 plus section 2, with the verdict on 426c0b09ad, or "open"); 4) the two results of live2, below.
- **live2's two results come in the relay file** /root/lead-scratch/relay/live2-c153-0750.md (read its end with tail, 40 lines at most); my open requests there are listed under "waits for live2".
- Worktree skasm-par: don't edit it while p4 or a72 builds. The change of 2b is only in its working tree (crates/scene/src/sketch_mode.rs, +45 lines): commit it before any checkout.
- vibe2 cleanup after use: ~/tmp/skasm/all4-old, play3, play4, app-71, app-72.
- Scripts: span.py TAKE A B KIND, steps.py TAKE A B, wake.py TAKE... (run in skasm-par).

**3. The 3,002 takes, played: 2,762 match, 240 differ** (list by cause with every take: /root/skasm-scratch/takes-by-cause.txt; again with `final.py RES OUTDIR 60` on vibe2 in ~/agents/skasm-par/src). 96 of the 240 are set apart (~): 34 where live's recording reads a step late, 20 with an open ticket, 14 waiting for live2, 13 ties, 12 trims that did nothing in live (DECISIONS 4a21e974ae), 3 not ours. The rest, biggest first:
- 18 sk28-* at ctrl+z: mended in the player, 13 of the Line ones match now.
- 17 geometry under 0.5 px: not visible, leave.
- 10 ev1215-line2-midpoint-wake s27: see 2b.
- 10 tool (live none): 6 are the point on a circle's centre (mended); keysel t1, t2 s177 still to look at.
- 5 Line entities.length (cc184-parallel-line-ellipse s28, hm1224-ses-slotplate s180), 5 Line constraints.length, 5 Sketch fillet Enter (sktools-fillet s240, skfillet-boxclick s308), 4 cd458 / cd463: a fillet's arc end dragged and HELD doesn't move on release (the app matched them until 12-24 06:00: regression or player), 4 pastes (player, mended), 4 rim590-touch (live shows the circle after its first click), 3 ac476 s18 (arc end on the Origin), 3 sketch-dimension-escape s9, 4 constraint tools with picks made first (cc192-symmetric-arcs s58, cn163-sym-lines s54, sp154c, sp202: the tool stays on in ours).
- The app's word on 83 of them: unit skasm-pq (pq.log; results vibe2 ~/tmp/skasm/pq-00.log, -01, -02; app-71). It waits for a load under 24 on vibe2.
- Tools (/root/tmp/skasm): sd.py TAKE STEP [BACK], grp.py TAKE A B (what each click changed, live and ours), cause.py, t12b.py (recordings that disagree).
- Listed, not fitted: ptcircref2 s185, ptcircref s127, ptcircstep s138 (one exact tie at 280 degrees); sktools2-point s153; sk36-trim-dimensioned-line s16 (a passed midpoint woken or not: live's older recording and its sibling takes wake it); te150e-r1b s32 (live's Trim did nothing); hm1223-polydim s46 (live takes the construction circle with the side nearer); ev1213-sketch-chain-slanted-then-perpendicular-exact s11.

**4. Replays going on (logs in /root/tmp/skasm):**
- **skasm-v18** (v18.log; vibe2, app-71 = main with batch 2 and the mate fix): p17v-aa is running, then -ab to -ah, p18v-aa, -ab. I put 26 takes of today that were never replayed (sessions hm1224-ses-*, triaddrag, emptydrag2) and 49 older differences that were in no list at the front of -ab and after. Results vibe2 ~/tmp/skasm/<list>.log. asm-spline-revolute-pin-to-fillet-arc-ok still has to be replayed.
- p17v-aa is read: what differs there is fixed by the undo and box commits above, or listed (asm42-gear-typed s62, hm1222-userflow5 s178, polydim s46).
- **skasm-b18** (b14.log): p14x-aa is read (nothing new but the listed ones); the other p14 lists and p16 follow on spark, app-70. The pointlinger3 to 6 takes had no scenario file there: run them again, or play them. fixplane is past s45 now; s48 is only the tooltip's longer text coming early.
- **skasm-sn** (sn.log): SNAP-PRIORITY-CROWDED (P1), waiting for the slot. The player can take snapprio's chunks too.

**Waiting for live2:** ARC-END-RADIAL (does live snap along an arc's radius at all), hm1224-dimreach (hover's edge at 7.5 to 10), CROSS-DRAWN-WAY, PERP-PLUMB-NO-ORIGIN (then redo 7b09cbedd2), hm1224-dimfil (feel-bracket s230), third takes of patseed-d, -d3, chainarc, rare-drag, us201-tangent-circle, tr171-default-jsdrag-again, feel-flange, ibjoin-3 s163: fit nothing to those before. DIM-DRAG-KINDS is settled, radius and diameter alike: D = 3, 4 the value; 4.5 to 6 the curve lights and moves; 7 the curve lights, the value moves. Play hm1224-dimown4, -dimown-radius, -dimown-diameter once they are on main: 4 against 4.5 is our plate's edge, not checked. ses-slotplate2, hooksnap, splhandle, cp465, snapprio s1914 need no third take.

**Tickets to add or close once replayed:** POINT-TOOL-LINGER, LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433 (its takes are in v18). Landed shas to qa / psui through the relay. **Clean up:** skasm-open's copies on ymini, vibe2 and spark (landed, local worktree removed), branches agent/skasm-l1, -l2, -l3, -rim, -mate; app-69, app-70, app-base on spark after sn2 and p16; vibe2 ~/tmp/skasm after v18.

### 0. State and order (lead 21:41: box and tangent fixes, then the solver change ALONE, then live2's new pairs; ordinary slot tickets, no SLOT_FIRST)
1. **On main:** the stack (to 52a8dd4eab), effdd1f2 (Line chain), b71984447a, 76450ebb94 (dragged ends and level lines), c348edaf69 (a filleted corner takes no MIDPOINT on its own arc), 561083edc8 (the box fix).
3. **agent/skasm-par2 (worktree skasm-nx) holds everything; land the rest by cherry-pick from skasm-par, `touch -c`, land.sh in a unit:**
   - 2bd012a9d6 **the solver change** (a distance between two lines keeps them parallel; settles ARCS-CORNER-SLIDE, arcs s236 and arcsdrag s191 by live2's constraintRefs). ALONE, after the tangent.
   - 1731c79b9e an arc's middle rested on lines up the next line (ev1215-sketch-line-tangent-from-outside-arc-* s26, four takes).
   - 907b72e43a with Dimension on, a click exactly on a polygon's side takes the side (hm1223-polyscan s89, polygon-dims s26); with no tool the circle still wins (hm1223-circleoverside2).
   - 7d1f9674b3 a length typed beside a dimension that can't be solved moves its own line (sketch-hover-over-b s74).
   Tests on ymini2: sketch 71 + 264, scene 653 + 11, part-studio-ui 1409, only the snap matrix failed (the two rows above).
   - (new, being tested) **DRAG-KEEPS-LEVEL-CIRCLE**: `level_middles` in crates/sketch/src/drag_hold.rs, test `what_is_level_with_a_sides_middle_stays_when_a_corner_is_dragged`. After the solver change.
   - bb3585b4a4 "Onshape images" is "Noshape images" (BRAND-IN-UI-TEXT, the last part); needs assembly-ui, part-studio-ui and app-core's i18n tests.
5. **live2 has answered:** the label rule of 12-11 stays (no tool: the label wins everywhere in its lit box, also over a line's end; Dimension on: what lies under it), takes hm1223-undermid; the level circle (levcirc-b on main, -e, -f, -g to come).
6. sketch-hover-dimension-states s11 (psui) still differs: live gives the second line's end VERTICAL with the first line's end, never hovered on the way (the pointer jumps): the WAKE-JUMP family, not fitted.
7. Left, not fitted: flange s187 (core's measure.rs, P3); sp154r-handle-drag s38 (a handle let go 7.5 px off its level takes HORIZONTAL; our reach is 6.75 px, measured); none-f s124; session-sketch-heavy s61 (live's Horizontal also
   shifts the outline by 2 mm); tilted s95; POINT-TOOL-JUMP-SNAP (P3). The take's own gaps: sk28-offset-loop-drag s22 (the click never arrived), offset-pick-hexagon s127 (both retakes match).
8. Sessions are split with psui (relay 16:40): psui zoom, on-edges, hook; I flange, tilted, states. Scripts in /root/tmp/skasm: grow.py TAKE FROM TO (live's sketch as it grows), gd.py and tri.py (live beside ours; first copy the
   replay's json from spark ~/tmp/skasm/bis/APP to /root/tmp/skasm/o).
9. Untracked in skasm-nx, not to commit: live's recordings, zz-tilted-origin, tests/ui-parity/zz-solver-base.txt.
10. **New at 23:53:**
   - The level circle is committed (8d03875870, sketch 71 + 265 green). All crate tests of HEAD run on ymini (perp.log); app-core and assembly-ui are green (brand.log).
   - The image library's rename lands alone from skasm-par (agent/skasm-brand, unit skasm-land, brandland.log) once perp.log ends 0. The tangent stays on branch agent/skasm-two: check it out in skasm-par again to land it.
   - vibe2 slot, main's green app, folder ~/tmp/skasm/rp (local /root/tmp/skasm/rp): list.txt (hm1223-feel-bracket t1/t2, live2's new session; levcirc-e/-f/-g; hole17-sketch-three-points-ok), then lista.txt and listb.txt
     (124 takes of my open tickets: close what matches). Results in list.log, lista.log, listb.log there.
   - spark's p7.txt now also has levcirc-e/-f/-g, feel-bracket and hole17-sketch-three-points-ok.
   - POINT-TOOL-JUMP-SNAP: one new recording (86 ms near the point just placed: nothing; about 530 ms: VERTICAL), older faster takes nothing. Asked live2 to measure the rest (REQUESTS POINT-TOOL-LINGER); not fitted.
   - SKETCH-PICKS-OLD-1223: hover-over-d and fillet-corner-order have their fix in `construction_shown`; confirm in lista.log.

### 4. After that
- tkexp's misses are gone through: fixed in part 1 or 2, or single takes with no rule (leave): hm1218-hovcomb-ps--t1 s262 (live's OK click missing in the recording),
  hm1217-recttile2-r--t1 s46, hm1219-boxhist-n0--t2 s171, om190-offset-ellipse s32, pg205-ipoly-q-side2 s30, ev1213-sketch-drag-line-end-onto-circle-rim s23.
- Clean up once landed: worktrees skasm-p2, skasm-nx with their copies on ymini, ymini2, spark; spark's
  app-next, app-xq, app-par, tk*, bis*, fin*, base*, tile*, par.txt.
  vibe2: skasm-p1 and skasm-nx are deleted, only the small skasm-keep is left.
- Reading a take: spark ~/tmp/skasm/cmp.py TAKE FROM TO bis/APP (live beside ours per step), dmp2.py FILE.json.stderr STEPS KEYS (the UI dump).
- After a rebase `touch -c` the changed .rs files before rb.sh.

## NOW

### STATE 2026-12-23 03:55 UTC (newest; where it differs from anything below, this one holds)

- **On main**: the fillet frame c73234283e, the sketch batch **f912800332** (14 commits), tickets b07c64d539 (three closed, four say what is left). qa has the rerun list in the relay.
- **The lead's order (03:55)**: (1) Replicate: replay rp133-reedit-individual on vibe2 through its slot (qa's release takes first), then land it. (2) EXPLODE-FLIP with its op and e2e test.
  (3) Construction under Mirror: coded on the rim branch (5eedee359f), waits only for its replays. (4) the spline part, see below. (5) the rim and tktip replays when spark is back; if it isn't by
  05:00, the rim takes on vibe2 in tickets of at most 90 min (3 apps at a time).
- **Replicate**: branch **agent/skasm-rep** in worktree **skasm-land** (cherry-pick of f799033d08 on main, 2 files, assembly-ui only): `tools/tiers/land.sh` there after the replay. It only changes our
  state report: the app already dropped the copies. Tests 11 of 11 and clippy rc 0 on the Mac, on the rim branch's base.
- **agent/skasm-rim 5eedee359f** (8 commits, rebased on f912800332), checked out nowhere; hm1219-hooksnap--t1 / --t2 decide its slot commit. **agent/skasm-explode f799033d08** (worktree skasm-nx, clean) sits on it:
  17932e4588 (Explode dialog's keyboard and type menu; its 9 tests pass, clippy rc 0; not replayed) and the Replicate commit.
- **vibe2 app build** of f799033d08 (everything above) started 03:56 through rb.sh from skasm-nx: log ~/tmp/skasm/v2-build.log, app ~/tmp/skasm/app-nx on vibe2. Use it for (1), the ex135 takes and the rim takes.
- **FIRST (lead, 04:00): P1 SKETCH-TEXT-CLICK-INSIDE-LETTER-BACK** (qa 142eaa799a; text23-hover-select s23): a click inside a letter doesn't select the text; live 1 selected, area 46.430 mm2. It fails in v0.4.109
  too and worked on 12-01 (ticket SKETCH-TEXT-SELECTED-AREA). Before EXPLODE-FLIP. The far text pick 898a7e0df4 stays as it is. The same commit has four more takes, read them there.
- **spark is back; my takes were queued again at 04:00** (the old tickets stopped after their first six takes, their output had nowhere to go). Units skasm-zexp, -zrim, -ztip here; on spark ~/tmp/skasm: tk-file.sh runs
  only takes without a result and prints into tkexp.txt.log, tkrim64.txt.log, tktip.txt.log ("DONE" at the end); z*.slot has the slot's lines. One heavy job at a time there, 14 GB each (DECISIONS f7a7dc361d).
  Results of 03:23 to 03:34, or with "Killed" / exit 137, don't count. Mine so far are from 03:45 on.
  First result, app-rim: **hm1219-hooksnap--t2 matches (668), --t1 666/668 (only s529's Redo, where live's own takes vary), sn152 matches (37)**: the slot and sn152 commits hold. recttile2-r s46: live "Delete 3 sketch
  entities", ours 2; its dump is in tkrim. Still to read before the rim branch lands: tktip (107; sc183, rims, sketch-drag), zreach (64), tkexp (10).
- **EXPLODE-FLIP**: the button's behaviour is asked of live2 (relay, 02:26: the part, the Distance text, the keyboard, the icon's look, a second click, Rotation, reopened step). Known: ex135-specify-direction shows
  the icon svg-icon-flip-direction-opposite once Specify direction is on. No answer yet when this was written; look in the relay first.
- **The spline part**: asm-insert-spline-part-ok s4 (start spline-fillet-asm; Insert, Part 1's row, a click on empty space): the second Part 1 lands 1.13 mm off live in x and 0.15 mm in z, y equal. **Millimetres, not
  metres.** Likely live centres a larger bounding box of the spline face (not checked). Not coded.
- Hinge hm1222-userflow5 s178 (P3): I tried live's angles again, they don't rise evenly; no rule. PTCIRCLE-LEVEL contradicts PTCIRC's 0 deg click; not coded.
- Asked of live2, open: EXPLODE-FLIP, BOX-VERTICAL, CAME-FROM-TILTED. Don't code these before the answers.
- Cleanup left: skasm-mac's copy on spark after tktip; worktrees skasm-land and skasm-nx with their copies after landing; vibe2's app-nx after the replays.

(Older states, 12-22 17:05 to 12-23 01:50: the end of docs/handoff/archive/skasm.md.)

**State 12-26 00:21.** Lead's order after the compaction: tilted-view clicks (done), then the
differing takes, largest first, and live2's lost click after a held drag; b9 is queued when b8 is on main and its two runs are green.
- **b8** (skasm-edgemid 3ea1f74c): its batch of 4 was red (00:18, no log kept), split; now with psui-uf3 in 1226-001856.
- **Correction to every "N takes match" so far:** 1,287 of the 4,086 takes STOP early in the player and still count as match; 36,556 of 207,362 sketch states
  (18 %) were never compared (stop.lst; b10q.res says "stopped at step"). Main stops: Extrude, a sketch opened again, Variable, the Text dialog, Construction.
  **player_new.rs** (/root/tmp/skasm, not in the worktree) teaches the player those: `between` and `in_text` in take_player_tests.rs. Units skasm-pp (builds it on
  spark, pp.txt), skasm-pqa (49 of the stopped takes -> ppa.log, ppa.res). When it plays: commit on b10's successor, play all of stop.lst (pq.sh LIST OUT).
- **b10** (81a7ed37ea now; the level pull didn't compile before, a borrow): solver 359 tests green on spark. Unit skasm-b13 (vibe2) runs dbe (9 + 2 takes), b12v
  (sketch, scene, take test), b12t (with / without each rule). Uncommitted in skasm-edgemid: a solver test for the next line.
- **ea167-drag-top s30 (real, new):** an elliptical arc's end on its short axis, pulled along it, doesn't move in ours; live changes that radius. Test
  `an_elliptical_arcs_end_on_an_axis_drags_that_radius` (constraints_more.rs), unit skasm-ella2 (spark, ella2.txt): tells solver from pick.
- **How long a crossed thing stays awake (real, 6 takes):** hm1217-dimreach-c1 t1/t2 s73 (HORIZONTAL with a circle crossed three circles ago; ours keeps the last 10,
  no recording behind that number) and hm1219-unwake2-chain2/-chain3 (a rest on an empty spot forgets the point the tool started on). Units skasm-wx, -wx2 (ymini):
  variants n3, n5, n7, rim, estart over 1,184 takes -> wx2.log. Take the one that is worse nowhere, else list.
- **Explained, no fix:** hm1224-rare-poly matches since b7; rim592 s68 is TANGENT to Sketch 1's line drawn on (r 4.2111 to four digits; the player shows no other sketch:
  app replay); tc586-rim-tangent-circle-arc s31 the same kind; sp154-equal-arcs: one drawing, 28 least-change variants miss it, not fitted.
- **DRAG-HOLD-CLICK again:** live2's 00:16 rule (a drag still within 10 px after 0.5 s loses the next click, = the box's rule, `click_after_long_press`) contradicts
  hm1225-draghold's wait-600 and px-6..10; five cells asked (relay). One line at `Some(DragState::Geometry`, sketch_mode.rs ~8645, once that is in.

**State 12-26 03:46 (where it differs, the state above holds).** Lead's order (03:15): b10 and b11 through their tests and to the queue; spark is free for my replays from about 04:40; crate tests on ymini or vibe2 (one run at a time, only while no land check runs there); meanwhile the next open sketch and mates tickets by priority. Files in small parts, 40 lines of output per command.
- **b9 is on main (97014d5a, 02:42)**; qa plays it on the app for the 17:00 cut and writes only about a miss.
  a long click in a sketch selects nothing only over a shown plane; Undo off while Animate mate is open; a held mate drag adds no Undo step; the corner's coincidence tile; an unturned line keeps its shape (hm1225-unturned judges it);
  Use over another sketch's circle on a part takes the circle; a dimension to a used line moves the line (USED-LINE-DIM-SCALES); pasted text stays selected by a click on it, Escape lets go; the longer take player (its pointer leaves the sketch when a tool is clicked: hm1220-isect2x-restart).
- **Next, from about 04:40 on spark:** b17.sh again with the fixed tree, its dqs stage taken out of b17-m.sh: all takes (sel11.lst, 4,094) b17q/b17g, each rule taken out (its test must fail), app build, app replays of appr.lst (231) -> appr.log.
  Then `python3 cmpres.py b11q.res b17q.res` (0 worse without a named reason), land.sh in a unit. hm1225-slowplane and -longclick are in both lists; they are on live2's branch, so rebase first.
- **live2:** the lost click is final, in a sketch (03:25, slowplane 27 of 27) and with none open (03:45, longclick; psui builds that): both as b11 has it, also the long still click on a line. "You can land." Still to come: hm1225-unturned (judges the unturned line), then hm1225-slowface's second take. A background wait on the relay file reports them.
- **Open differences, to read in the traces:** ue470-* s102 (about 45 takes, seen from below: a chain's third line ends on the part's edge x = 30 exactly level and gets no HORIZONTAL; the new test a_chain_closing_level_onto_a_model_edge_is_horizontal may already show it); the home view (sketch-dim-parallel-lines, -circle-centres, -circle-rims, -ellipse-axes lose Dimension's first pick;
  sketch-hover-over-c s50-53 four clicks on a rectangle's sides pick nothing; sketch-hover-defined s127; sketch-split-at-crossing s11 no line). The player's camera is right for these takes (fit.py), so it isn't the mapping.
  Listed, not fitted: us201-extend-to-used s62 (live draws no line at all, both takes); pi193-pierce-circle-body s55 (a circle of 11 px on screen: ours takes its centre, live the circle).
- **Old tickets:** oldt.py lists every open skasm ticket with how its takes do in the player; run it on b17q.res and tick those that match. Ticked now: SKETCH-DIM-NEGATIVE-KEPT, SKETCH-PICKS-OLD-1223.
- **After landing, tick:** EXTEND-ONTO-ITSELF, LEVEL-TIED-END-SLIDES, DIMENSION-ON-TILE-MARGIN, SKETCH-WAKE-TOO-LONG, CHAMFER-INSIDE-CORNER, SKETCH-TANGENT-ARC-END-VERTICAL, ELLARC-END-ON-AXIS-DRAG, TAKE-PLAYER-STOPS-EARLY, USED-LINE-DIM-SCALES, USE-OVER-OTHER-REGION.
- **App replays judge:** ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, EV1212-SKETCH-ESCAPE, the asm-insert and asm-spline takes, TEXT-LETTER-HOVER-WHOLE, the trims, SKETCH-LINE-FROM-EDGE-VERTICAL.
- **Player gaps left:** Hole type list, `px` clicks, a face before a sketch, a plane's right-click menu, Edit text and driven dimension menus.
- **Scripts:** st.py DIR TAKE:A:B (action, tool, counts live | ours), pt.py TAKE A B (parts, dialog), sd.py TAKE A B [DIR] (only what differs), next.py, cmpv.sh, cmpres.py, newd.py, oldt.py, fit.py TAKE.. (an old take's camera).
- **Cleanup when b11 lands:** ymini2 ~/noshape-host/agents/skasm-edgemid and skasm-keep b9s, mb9s, pm-*, mpm; ymini skasm-keep dqs, mdq; agents/skasm-next on both Macs; spark ~/tmp/skasm/pp, appr, b17*, dqs; vibe2 ~/tmp/skasm b9*, b10*, b11*, dbg, dbe, spd; tags skasm-b8-pre, skasm-b11-pre(2), branches agent/skasm-b6 to -b10.

# State until 2026-12-26 16:44

## Now

- **State at 16:44, newest (the older states below are history where they differ):**
  - **P1 is on main (c385848a).** Round 2 on spark (unit skasm-p1t, waiting) only confirms: `python3 /root/tmp/skasm/p1tab.py 2` after fetching r2-new and r2-old.
  - **b12 = agent/skasm-b12, queued as 35838868, in a land check since 16:42.** Green before: 667 takes (worse only slowcreep t1 s94 and t2 s211, and the four
    bk471 takes at s139 on purpose), sc183-chamfer-drag 3 of 3, crate tests, clippy, 1,458 UI tests. The full UI crate found one real fault, fixed in b12's last commit:
    Offset left with Escape kept the unseen copy of the edge it took (test a_press_right_after_a_jump_takes_what_lies_there); 72 offset takes unchanged after it.
    **My older crate scripts ran only 270 of the UI crate's 1,472 tests: the filters `feel_tests::` and `take_player_tests::` match nothing (they are `ui_tests::feel::`).
    Run the whole crate, no filter** (vibe2: 28 min beside a land check and a second suite; two suites at once wait for each other's GPU lock).
    If it fails: `~/land/results/*-skasm-next-35838868*.out`. **skasm-next holds b13 now:** check out agent/skasm-b12 there before land.sh.
    When it is on main: tick the tickets of the list below (b12), DIM-INSIDE-OUTLINE among them, ask live2 for the four bk471 retakes, tell qa, delete ymini's
    agents/skasm-next (48 GB).
  - **edgecoin on its own = agent/skasm-edgecoin (worktree skasm-exact), 16319b5ae3 and feaaafac36 on b12's b414cf835f:** a constraint tool's (and Offset's) unused copy
    goes with the tool, by Escape or by another tool; a part edge's middle with no tool reaches as with one. Running on vibe2 by themselves: unit skasm-ecb
    (/root/tmp/skasm/ecb.txt: app, clippy, whole UI crate, ends "ecb DONE") and skasm-e9 (e9.log: all 2,003 takes to ~/tmp/skasm/p1/e9/o, then qa's four takes in the
    app, edgecoin's build and main's side by side: ec2.sh, results ~/tmp/skasm/p1/ec/r-new and r-old). Then: rsync e9/o to /root/tmp/skasm/e9, `bash cmpv.sh e9`,
    `python3 cv.py v24n e9` and `cv.py v9 e9`. Green, and b12 on main: land.sh from skasm-exact in a unit (a rebase drops b12's commits), tick SKETCH-EDGE-CLICK-AFTER-TOOL.
    Known to stay different in edgecoin t1: s206 (P3) and s213, s225 ... s297 (focus, fixed in b13).
  - **b13 = agent/skasm-b13 (skasm-next), head d6cbd0fc75, on edgecoin, nine commits, one fix each:** trimmed line's Symmetric, edge-on plane, chamfer drag, value's press
    10.8 px, tile's 20 pixels, a tool pressed with no plane takes the keyboard, arcs at 0.000 mm, Infento's pick, and the chamfer drag limited to lines with loose far ends
    (on a closed outline the corner goes as far as the pointer: sc183 s39). The sketch crate had 289 of 290 green on ymini2; the one red was the new rectangle test's own
    set-up (no ORIGIN there), now a Fix. Unit skasm-b13s (vibe2, b13s.txt, waits for the build slot) runs the sketch crate and clippy on ops. Then: the full run (sketch,
    scene, whole UI crate, model-core, ops, the 2,003 takes with ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, sc183, clippy).
  - **The Spline click, P1 SKETCH-CLICK-LOST-SPLINE-START (qa 16:03, sketch-hover-face s21 and s33): not proven, don't start it yet.** Both plays had the constraints' icons
    shown, live's pictures have them hidden, and a click on an icon would be lost the same way. qa plays both settings (spark 2887818; the take is corrected in e844260eb5).
    Icons hidden and the clicks land: the row closes or drops. Still lost: next after edgecoin. The two lost clicks are over the block's top face; the same clicks on Top work.
  - **Infento's pick fix (b13's 0a13cfd28e, crates/ops/src/parity.rs):** clippy compiles it in skasm-b13s; not run yet. Check on vibe2 with
    `NOSHAPE_PARITY_ONLY=asm-infento-subs NOSHAPE_PARITY_MODELS=$HOME/parity/models NOSHAPE_PARITY_TRACE=1 <ops-bin> parity::parity_models --ignored --nocapture`:
    Studio 1dc32b's Fillet 2 must go from 162.188 mm3 too much to about -5.771. Then the other models with an INTERSECT edge of more than two faces (12 or so, asm-scissor-lift
    among them), before and after. /root/tmp/skasm/isect.py collects the 2,662 packed names (isect.pkl); isect2.py should list the models, but its parser fails on
    every one so far (probably a prefix before the packed value; the format is crates/custom's host/packed.rs). Result to core, no hurry.
  - **The second line's end (lead 14:32):** closed, ours is as live (hm1226-secondend t1: 115 of 115 states). live2 is asked to retake the two old recordings.
  - **Parallel partner (b13 or later, build nothing yet):** hm1226-tie-pardist t1 is in, -parpast being recorded (`python3 /root/tmp/skasm/pard.py NAME` prints each pull).
    Pulled line x 5.2 to 30, partner above it: inside its span (30 or 45 mm above, also with a short pulled line) the partner stays and the line slides level, at either end.
    Long partner (-24.8 to 50.1): left end pulled, it stays; right end pulled, the line turns and the partner keeps its left end. Partner half past the left end
    (-2.8 to 9.1): the line turns at either pull, the partner keeps its left end both times. That speaks against "keeps its far end" when the left end is pulled.
  - Units: skasm-ecb, skasm-e9, skasm-b13s, skasm-p1t (running or waiting); skasm-b17 is set aside on spark.
- **State at 15:26:**
  - **P1 (eb2013f8)** is in a land check (batch of 15:19).
  - **b12 = agent/skasm-b12, 1e6b20a5ec, on top of P1:** the chamfer drag (2a0c1ccafe) is out, in b13 now; DIM-INSIDE-OUTLINE is in with its test (inside,
    outside, both orders, level, upright, slanted, a side already dimensioned). Not compiled yet. Its run waits in ymini's queue: unit skasm-y26,
    /root/tmp/skasm/y26.txt, results skasm-keep/v26: all touched crates, clippy, the 667 takes with Dimension or a drag (b12f/y26.lst, 403 with a drag, all
    chamfer and corner ones among them), sc183-chamfer-drag three times. Then: copy v26/out here, `cv.py v24n` and v20; expected worse only the two slowcreep takes;
    bk471-hole-fillet, -shell-pattern, -drawing-view, -drawing-probe s139 differ on purpose. Green: rebase on main, land.sh in a unit by 23:00.
    ymini's agents/skasm-next (48 GB) is that run's copy: delete it when b12 is on main.
  - **b13 = agent/skasm-b13 (in skasm-next), split, one fix per commit, on b12:** trimmed line's Symmetric, edge-on plane, chamfer drag (must be narrowed to free lines
    first: sc183 s39), value's press 10.8 px, tile's 20 pixels, a constraint tool's unseen copy pruned, middle with no tool, a tool pressed with no plane
    takes the keyboard from the Sketch plane field (edgecoin s213 and seven more), arcs reading 0.000 mm list Min before Max. None compiled but the first two.
    Unit skasm-et (vibe2, old tree without the pruning: "picked before" on the arc must fail there), then skasm-b13a runs the quick tests (b13a.txt).
  - **Parallel partner, an exception (live2 15:14, hm1226-tie-parfree):** partner left or right of the pulled line: the pulled line's end far from it: partner stays, the
    line slides level; the near end: the partner keeps its FAR end. live2's guess: the point nearest the pulled end gives way (the line's own other
    end or one of the partner's). The take that decides comes next. Code: sketch/src/drag_hold.rs `leave_unturned_lines` and `square_shapes`. b13.
  - **asm-infento-subs 1dc32b's Fillet 2 (core 12-26):** its edge query names four faces (the plate's cap, two merges, the boss's side); ours took the whole
    plate face. b13's top commit (crates/ops/src/parity.rs, `extrude_name_from_tree`) takes the one edge those faces share; only when there is exactly one, else as
    before. Not compiled. Check: rebuild Studio 1dc32b (ours 162.188 mm3 too much must drop to core's own 5.771), then the parity models (12 studios' worth of such names,
    asm-scissor-lift too). NOSHAPE_PARITY_TRACE prints the faces. Core rebuilds the slivers itself.
  - hm1226-secondend's scenarios are ready, its live takes not recorded yet.
  - psui: edgemid-face s109 matches (the comparison read EDGE for a Point), `at_edge_midpoint` stays. edgecoin s206 left open: two edges one behind the
    other from above, live takes the lower one (z 0) in all 12 clicks, ours the upper one for the arc with the Midpoint tool (P3, same place seen from above).
- **State at 15:17:**
  - **P1 (eb2013f8) is still queued.** Round 2 on spark as below.
  - **b12's full run (y24, ymini) is done, 15:13, crates green, one take worse:** UI suite, sketch, scene, app-core, assembly, model-data, assembly-ui, ops 0 failed; clippy 0;
    2,003 of 2,003 takes played. Against v20 (cv.py v20 v24n): the only takes worse are hm1225-slowcreep t1
    s94 and t2 s211 (known: each differs from one of live's two takes) and **sc183-chamfer-drag s39, a real step
    back that blocks b12**: it matched in all 24 earlier runs; 2a0c1ccafe (a chamfer's line dragged puts its corner under the pointer) breaks it. A closed
    rectangle's chamfer dragged from (57.5, 37.5) to (50, 30): live's corner stops at (52.59, 32.63), ours goes to (50.12, 30.15). hm1226-chadrag, the
    take behind the commit, has free lines: make the commit hold only there, or else move it to b13, before b12 lands. Better: the five bk471 takes go on from s67/s84. 122 differ as before.
  - **b12 still gets one more commit, DIM-INSIDE-LOOP (daily, on main since 12-11, 1f991c3b8b):** Dimension, two parallel sides of a closed outline picked,
    placed INSIDE it: ours made nothing. live2 answered on 12-23 (live/sketch/dimloop.json) that live always makes it, 14 of 14; our rule was never taken
    out. Rule removed, test `a_two_line_dimension_is_made_inside_their_closed_region_too` (scene). bk471-hole-fillet, -shell-pattern, -drawing-view and
    -drawing-probe s139 made none in live's recording and will differ there (live2 couldn't bring that back): ask for retakes. bk471-sketch-extrude s113
    should then match. It is in b13's WIP commit: split it out, cherry-pick it onto agent/skasm-b12, rebase on main with P1, land by 23:00.
  - **b13 (agent/skasm-b13, checked out in skasm-next; bf6608ca2b is a WIP commit, NOT compiled: split it, one fix per commit):**
    1. Edge-on plane, Dimension's second click (bf352c8f81): its test passes, 369 Dimension takes: none worse than v20 (v8n). Done.
    2. **hm1224-edgecoin's cause (qa: 161 of 182), not the distance from the middle.** With the Midpoint tool the picks agree (live names the middle "EDGE",
       its readout says Point). The rest starts at s218, where the take's undo has taken the tool and the plane away, so the clicks are made with NO tool:
       (a) the arc (s230, s254, s278, s302) takes nothing: a constraint tool's pick leaves an unseen copy of the edge (reference_only) in the sketch,
       Escape pruned it only for Dimension, and the next click takes the copy. Read from the code, not proven yet. Fix: `had_picks` in Escape and
       `picking` in `set_tool` (part_studio/sketch.rs) prune for the constraint tools too. (b) the line at 1073 (s242): with no tool the middle reaches as
       far as with the tools (1073 in, 1072 out): `at_tool_midpoint` in behaviors.rs and `middle_with_no_tool`.
       Test: feel_tests `a_click_with_no_tool_takes_a_part_edges_middle_or_the_edge` (fresh, picked before, plane again).
    3. A constraint tile's box is half open (`glyph_under`): arcprofile s170, a press right below the tile drags the arc.
    4. PressHold::BOX_PX 11 -> 10.8: a value dragged 12 px in the first half second (hm1226-valueslow2 s138, s208, s278): live keeps the next click, ours
       lost it. The same lines are in P1, so rebase with care.
  - **Running: skasm-et** (vibe2, waits for bool's build slot; et.txt): the test of 2. and its neighbours. Its source has the dimension fix, (b), 3 and 4, but on purpose
    NOT the pruning: "picked before" on the arc must fail there, which proves (a). Then rb.sh again with the pruning.
  - **Then b13's full run on ymini2** (y24-m.sh as model, without app-core, assembly, data, ops): sketch, scene, UI, 2,003 takes, clippy.
  - **live2's new takes, played with b13 (`nt.sh` on vibe2, `cmpn.sh nto2` here, takes laid into /root/tmp/skasm/ovl):** tie-perpfree t1 matches (224 states); tie-perpon
    t1: all 16 pulls within 0.07 mm, so the rule holds for Perpendicular in 32 of 32; it differs only in which line turns by 0.1 degree when the
    constraint is added (asked live2 at 15:10 with a partner 12 degrees off). tilemargin-on t1 matches (261). valueslow2 t1: see 4; s218 (a Point) live once
    lost, twice kept. Parallel (parfree, paron) and hm1226-secondend still to come.
  - Local disk: old batches b7q to b17q, v17q, v19, v23n, v5n, v6n, all9, wx-* deleted (their .res files stay); /root/tmp/skasm is at 1.5 GB.
- **State at 14:56, newer than everything below:**
  - **P1 is QUEUED to land, alone: eb2013f8 (queued 14:53, five commits, worktree skasm-exact, branch agent/skasm-p1; clippy precheck green).** If it fails: `~/land/results/*-skasm-exact-eb2013f8*.out` on vibe2, fix, land.sh again; by 20:00.
  - **Round 1 on spark (done 14:47), selected entities after the step, live / P1 / main:**

    | take, step | live | P1 | main |
    |---|---|---|---|
    | holdstart t2 s124 | 1 | 1 | 1 |
    | s138 | 0 | 0 | 0 |
    | s208 | 1 | 1 | **0** |
    | s222 | 0 | 0 | 0 |
    | s250, s264, s278, s292, s320 | 1 | 1 | 1 |
    | s306 | 0 | 0 | **1** |
    | holdstart t2, whole take | | **228 of 228 states match** | 216 of 228 |
    | slowplane t1, whole take | | 202 of 214, first s307 | the same (SKETCH-SLOW-DRAG-VERTICAL, fixed in b12) |
    | valueslow t1, whole take | | 112 of 112 match | not played |

  - **Round 2 (spark ticket 1620193, after qa's mustB, about 16:45; unit skasm-p1t, slot-2.log ends with "p1r 2 DONE") only confirms:** holdstart t2 s124 and s208 select, s138, s222, s306 lost; slowplane first differs at s307 on both; valueslow t2 matches. Table: rsync r2-new and r2-old from spark ~/tmp/skasm/p1x to /root/tmp/skasm/p1x, `python3 /root/tmp/skasm/p1tab.py 2`. If s124 or s208 is lost, or s138 or s222 selects: stop the land and tell the lead.
  - **b12 (agent/skasm-b12, 2ecac792aa, NOT checked out: skasm-next holds b13):** one commit more than y24 tests, a scenario setting only (sketch-hover-glyph-states with Show constraints on). Its full run **y24 waits on ymini** (y24.txt, results skasm-keep/v24, 2,003 takes, clippy at the end). Then rsync to /root/tmp/skasm/v24n, `cmpv.sh v24n`, `cv.py v20 v24n`; rebase on main with P1 in, land by 23:00.
  - **b13 (agent/skasm-b13, bf352c8f81, on b12, checked out in skasm-next):**
    1. A trimmed line keeps the Symmetric with its copy: its tests green, 150 trim and mirror takes no worse than v20 (v7n; arcprofile goes on from s151 to s170).
    2. A Dimension's second click on a plane seen edge on picks the plane, also for a line level with it (hm1224-lowlevel s539 twice; the rule against it came from a misread old take). Test `the_dimensions_second_click_on_an_edge_on_planes_trace_picks_the_plane`. **Not compiled yet: unit skasm-p8 on vibe2 runs it and 369 Dimension takes** (p8.txt; takes in ~/tmp/skasm/p1/p8/o there, compare as v8n with v20). Don't switch branches until p8 has built.
  - **Next in b13:** arcprofile s170 (also in v20): the press on the arc's rim at (1101, 573) goes to a Tangent tile whose centre is 10 px above it, exactly on the tile's edge; live drags the arc. Show constraints was on in live, its pictures are gone. Look at `glyph_under` (part_studio/sketch.rs:978): is the 20 px box half open, as live's tile in hm-glyph-states (pixels 1411 to 1430)?
  - **Looked through, no code:** SK28-SELECT-FOCUS (four-corners is live's one-off: 90 other corner clicks are taken; the others are single states that match at the next step); SKETCH-EDGE-REACH-HALF-PIXEL (half a pixel only); tx161-undo s33 (our redo, DECISIONS 12-14); roundval-mm s104 (the player's edges only, the app's reach agrees).
  - Chamfer drag matches in every state while dragged; left: live moves one free end 0.4 mm at the release (hm1226-chadrag--t1 s367), not fitted.
  - **live2, 14:44 (hm1226-tie-perpfree t1):** a partner tied only by Perpendicular with a free end never moves in 16 pulls; the pulled line stays level, its other end keeps x and takes the new height. As in tieend; play the take against b12 once it is landed. Third line, then Parallel follow.
  - **SKETCH-SECOND-LINE-END-NOT-TIED (lead 14:32, P1):** live's own recordings disagree, see the ticket. live2 plays hm1226-secondend (three ways of moving, two takes), answer in the relay file. In small steps ours ties the end; lead 14:48: into b12 only if the rule is small and proven by replays, otherwise b13.
  - **live2 on the 44 takes marked "Show constraints on" by date:** seven more were wrong (530d714945); 22 have no pictures left, 13 undecided (relay file). Tile margins: second takes last in live2's queue, not needed for b12; the margin run (mg, 352 takes) is done and removed from vibe2.
  - Lead 14:22: runs on vibe2 use at most 4 processes at nice 19 (p6.sh is set so). Print only differing fields: `dd.py TAKE STEP`, `cv.py OLD NEW` in /root/tmp/skasm.
  - Units still running: skasm-p1t (spark, round 2), skasm-y24 (ymini), skasm-p8 (vibe2), skasm-b17 (set aside on spark).
  - What is left in the player's list was gone through at 14:28: the rest are the player's limits (no part edges), last digits, or takes where live disagrees with itself (hm1223-chainarc, feel-tilted s97: no rule in the grid).

- **FIRST: P1, the click lost after press, 0.4 s hold, drag (lead 13:06 to 13:44): land by 20:00 on 12-26, alone, for the 05:00 cut.** holdstart t2, live / v0.4.117 / v0.4.116: s124 and s208 selects / lost / selects; s138 and s222 lost / lost / selects; s306 lost / selects / selects.
  - Branch **agent/skasm-p1, worktree skasm-exact**, five commits on main of 13:43 (skasm-ray is on main, c797abdd): moves timed by the OS's event times (vendored gpui on all three systems: the cut's CI run must cover it), a value dragged from a long press loses the next click, the take player with the stall test, a value's limit is 11 px (live2 hm1226-valueslow t1 = t2, settled 14:00: 9 px lost, 14 kept, at 10 px a value loses it and a Point doesn't; points and lines stay at 7), the replay's clock per thread.
  - **ymini2, first run (14:07):** core 136, scene 705, app green; the UI suite 1,457 ok, **1 failed: a_stall_as_a_drag_starts_keeps_the_next_click**, without any stall. A fault of the tests, not the app: the replay's clock was one counter for the whole process and the player tests beside it moved it on. Now thread-local; **second run (unit skasm-p1mr, p1m.txt: scene, ui, app) must be green before the land.**
  - **Spark:** P1's app is built (13:48, with the 11 px, without the clock commit, which changes nothing in the app). Tickets p1r 1 and 2 wait behind qa's mustA (unit skasm-p1t, ~/tmp/skasm/p1x/slot-1.log, slot-2.log); each round now also plays hm1226-valueslow (t1 in round 1, t2 in 2). Good when s124 and s208 select, s138, s222, s306 are lost, s250 to s320's other value drags select, slowplane is no worse than main's app, and valueslow loses only the 3, 6 and 15 s ones. Then `tools/tiers/land.sh` from skasm-exact in a unit.
  - hm1225-slowcreep t1 s94 and t2 s211 differ from one of live's two takes each, where live's takes differ from each other (5 to 8 px at half a second).
- **Lead 13:40, in force:** "your P1 goes first everywhere: spark 1618687 and 1620193 right after qa's mustA (about 14:25), ymini2 26372 as the next job. From qa's mustA, not new (v0.4.116's solver does the same on all 28 pulls): in tieend t1/t2 and unturned2 t1, when a line is pulled, a partner tied to it only by Parallel or Perpendicular turns about the wrong end, or turns where live leaves it alone. qa files the ticket; it is P1 for b12 after the lost click, since pulling lines is everyday work."
  - The app for the two spark tickets still has to be built (build queue 1798291816607304161.1631825, last of seven at 13:34): if a ticket says "no app", queue it again (`~/tmp/skasm/p1t.sh`).
  - The pulled line: b12 already holds five commits on just this (5cd53d569a, ec3e975bd8, def0f2876b, fe8ea75e9f, fb030dc4b9 before the rebase; hm1225-unturned, tieend). qa's mustA played main, without them. **In b12's run on ymini2 (y23, take player) tieend t1, t2 (224 states) and unturned2 t1, t2 (474) all match live**, so the fix is in b12 already. To do: tell the lead and qa, tick qa's ticket when b12 lands, and have the app play them once.
- **The rest of b12 (queue by 23:00):** agent/skasm-b12, worktree skasm-next, on agent/skasm-p1 as of 13:59 (without its clock commit: rebase once P1 is on main), all committed. Sketch 288 and 79, scene 715 green (vibe2, 14:06). **Both faults of p5 are out:**
  1. **Perpendicular:** a line started plumb with one line's woken middle, beside the line, is Perpendicular (sk28 s24); plumb with the Origin (hm1218-arcs s61, hm1223-arcsdrag s57) or passing another line's middle on the same plumb (hm1218-arcs s207, arcsdrag s169) Vertical. In the player all six and sk28 are where they were or better.
  2. **sk28 s24's line:** the take's settings were wrong, not the app: the 12-15 audit (d5a5e45ffb) gave it Show constraints on by its date, live's own pictures of it show no tile. Default now, the line is drawn; the tile rule made for it (`passing_tiles`) is out again, the test compares the entities too. **44 more takes were marked by date** (/root/tmp/skasm/showon.lst; sketch-hover-construction-states shows no tile either): live2 asked to check them (13:51).
  3. **The four drag takes** (sc183-fillet-drag-arc, ses-slotplate2, armdrag2-f3, splhandle): the player's fault, its first drag move came with the press and dragged nothing. It now comes as late as live's; all four match again.
  4. **New:** a chamfer's line dragged puts the corner under the pointer, free lines keep their far ends (live2 hm1226-chadrag--t1, raw in /root/live2-scratch/l24/rt; second take later today; hm1225-rare-edit s115). A lone Point tied level with a line's end takes the Origin's level (hm1225-levelpull t2 s398); only a Point tied to nothing doesn't.
  5. **Running: p6** (vibe2, unit skasm-p6, p6.txt, v6n.res): p5's 218 takes, 56 with chamfers or lone Points, then chadrag and valueslow (last lines of p6.txt, by cn.py). Compare v6n.res with v20.res; nothing may be worse but slowcreep and "partly played" ones.
  6. y24 (ymini) runs with the two old faults in it: its crate results still count. b12 needs one more full run of all takes on its final state, clippy, then land.
  7. **Pulled lines (lead 13:40):** hm1226-tieend t1/t2 (224 states) and hm1226-unturned2 t1/t2 (474) match in b12's player (y23); live2 records four more pairs (hm1226-tie-parfree, -paron, -perpfree, -perpon): play them (`nt.sh` on vibe2 plays live2's raw takes from ~/tmp/skasm/nt), and have the app play tieend and unturned2 t1 once.
  8. The six ev1212-*-undo-redo takes (a Concentric on a boss's top) need the app's replay, the player has no part edges there.
- **b11 is on main (d3d4292462, 12-26 11:07)**, tickets ticked, qa told (11:28). qa plays te150e-r1b, -r2b, hm1221-userflow2, ue470-depth-25 and ue470-point-on-front on main from 11:45 and writes only if one fails; a fix must be in by 12:30, or the lead takes b11 out of the 17:00 cut.
- **CLI result store: on main (b6e785ac71).** Its test fails without the store half of the fix; the wait at the process's end has no test that catches it.
- **Running, don't start again (units here, results /root/tmp/skasm/NAME.txt):** `skasm-p1t` (spark's two tickets), `skasm-p1mr` (ymini2, P1's second run, p1m.txt), `skasm-p6` (vibe2, p6.txt), `skasm-y24` (ymini, y24.txt), `skasm-mg` (vibe2's slot, behind qa), `skasm-b17` (spark, set aside). `gap.sh SCRIPT` runs a script once no land check runs on vibe2.
- **agent/skasm-ray is on main (c797abdd, 13:41).**
- **scissor-lift (y22, 13:35):** 29.2 to 31.5 s without the store, **25.3 to 25.7 s with it** (live 8.3 to 10.7). First find why the store hardly helps: ymini skasm-keep/sci (filled.txt and empty.txt are samples, prof.log the features; 27 and 20 MB, never read whole).
- **infento, less checking (agent/skasm-ray, worktree skasm-exact, now 1 commit, a9d41ed827 on 5bb6bf5190's parent):** the kernel's ray check gave nothing on any feature, so it is out (tag skasm-raycheck). What stays: a solid only moved or grouped isn't checked again (Transform 1 284 ms to under 170, the only measured gain). Land it alone when y22's tests are green.
- **infento with the store (y22, 13:16, load 4 to 6):** 2.05 to 2.33 s; without it 12.7 to 14.3 s; live 8.9 to 11.3 s. In the ticket and told to the lead. Only the first opening is slower than live.
- **Three lines made Parallel (live2, hm1226-par3g-*):** all free: the line drawn first keeps its direction, the others turn about their middles (in b12, `parallel_kept`). Two held at both ends: the first drawn of those (hm1225-par3-drawn321, in b12). Held at one end no rule yet, ours averages as before: line 1 on the Origin: line 3 stays; 1 and 2 held: line 1; all three: line 3. Asked 11:30: five cells (hm1226-par3g-va to -ve), after origin2 and the four-line takes.
- **Deleted named position:** done in b12 (`own()` in eval.rs, tested: the parts follow the subassembly), as hm1226-nplock3.
- **The longer player's differences (268 of 4,094 in b17q.res), grouped 09:30:**
  - traced (v18tr, `show18.py TAKE:STEP`): the six ev1212-*boss* takes are the player's (no picture of the parts, the app matches); sk1216-inf-mid-origin s85: 6 px from the Origin and 8 from a midpoint live takes the Origin, ours a place level with it on the line; **sketch-dim-ellipse-axes s17, ours, next to fix (daily):** in the tilted view a Dimension click on the ellipse's top (0, 15) picks the Right plane, live the ellipse (then MAJOR_DIAMETER); cc153-ellipse-dim-top, the same seen square on, matches. `sketch_pick_at` (sketch.rs) returns nothing there although the rim (minor 15.2957) lies under the pixel. First step: print sketch_pick_at and the hovered reference in `ui_pick_dump`, play that take with NOSHAPE_SNAP_TRACE after y19; hm1223-feel-flange s216 another tile lies under the pixel; hm1219-sktools2-point s153, hm1220-ptcircref s127: one constraint in crowded places.
  - not targets: hm1217-walkmidsq and ibjoin-3 (live's takes disagree), hm1223-chainarc, ev1214-probe-dim-line-*, ev1212-revolve-remove-groove-*, hm1219-sktools-fillet (a fillet over a fillet), hm1223-feel-hook s240 (a 0 mm dimension between crossing arcs), sketch-offset-circle-inward s10 (live's hover was stale), hm1219-sktools3-use (each used line twice).
  - small, open: hm1218-arcs, -arcs-sk, hm1223-arcsdrag (a free point moves 0.011 mm), ev1214-*sketch-heavy* s61, hm1219-sktools3-intersect.
  - own.py lists picks whose owner differs from live's: nothing new.
- **infento's first opening:** 12.5 to 15.6 s (release CLI, a Mac at load 6 to 11), live 8.9 to 11.3 s. Studio 1dc32b alone is 12.4 s of 14.6: its features run one after another, 2.8 cores busy; OCCT's Boolean 4.5 s, fillets 1.9, unify 1.5, drafts 1.5, has_inside_out_solid 0.95. To do on a quiet Mac: the release app three times without the store and three times with it.
- **Differing takes gone through again (v19.res, 134):** all but the ellipse, par3 and roundval-mm s104 (a dimension placed 6 px beside the block's edge picks the edge in ours) are listed as not targets, crowded places, or need the app (dov357-line-origin s34, sk547-* s15, ev1214-session-hover-on-selected s30: part edges).

- **infento, where the time goes (prof.log, Studio 1dc32b, 11.0 s):** six features take 6.0 s: Extrude 51 1.55, Draft 1 1.35, Fillet 5 0.98, Boolean 2 0.78, Boolean 4 0.74, Extrude 52 0.56 (it changes nothing). Unit skasm-ray (ymini, running or waiting) times agent/skasm-ray against main, three runs each (ray.txt).
- Scores to write into TICKETS.md with b11's ticks: sp466-* and ar466-3pt-inference match (DEPTH-0252-SKETCH done), tf203-* match, all ue470 takes match in the player at s102 (UE470: judge in the app); us201-extend-to-used and -tangent-circle s62 stay.

## Next

1. The P1 above, landed by 20:00, then s306. Then the rest of b12 (list above): tests green, one more full run, clippy, queue by 23:00; tick SKETCH-LINE-OVER-LEVEL-LINES, SKETCH-SLOW-DRAG-VERTICAL, SKETCH-SPLIT-PERPENDICULAR, LEVEL-PULL-ONTO-AXIS, TRANSFORM-FOCUS-AFTER-DRAG (tr185-dim-line), SPLINE-ARM-DRAG-IN-APP, SKETCH-OFFSET-DISTANCE-FROM-CLICK where the takes match.
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. ASM-SELECT-OTHER-POPUP: the popup is in ours since 11-26; asm-face-menu-select-other is in appr.lst to judge it.
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up (look first, exact names)

When b12 is on main: vibe2 ~/tmp/skasm/p1 and ~/tmp/skasm/mg (a 519 MB player); ymini2 skasm-keep v23, y23.lst; tag skasm-b12-pre2; vibe2 ~/agents/skasm-next (new since 12:01); ymini2 skasm-keep z1, z1d, z1d.lst, z1.sh, v19, v20, y19.*, y20.*, e1*, e2*, o1*, y18m.sh; ymini skasm-keep ray, ray-m.sh, v21, y21-m.sh, mqw, inf (after core), y22-m.sh, sci, agents/skasm-exact; agents/skasm-next on both Macs; vibe2 ~/tmp/skasm/spd (infento and scissor-lift timing); spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs and agents/skasm-next's target; tags skasm-b12-pre, skasm-raycheck.

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.

# State of 2026-12-27 22:46 (moved here 23:18)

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


## Moved 12-28 12:10 (state notes of 09:18 to 10:40)
**12-28 10:40, newest: spark's sk2 ticket reported (sk2.txt; states in /root/tmp/skasm/sk2new, traces in /root/tmp/skasm/trc). The mates come first still:** skasm-tan10
(vibe2) and skasm-asm1b (spark) had not started at 10:40; what to do with them is in the next section, unchanged. agent/skasm-mates merges with main cleanly.
End turns with "compact me" at 180k.
sk2: scene's whole lib 740 green, clippy green, no take worse than st1-run. The solver: 1 test red (`a_mirrored_profiles_pulls_are_lives`). UIFULL was at 681 tests, all ok, when last seen;
its ticket is cut at 10:47:52 (20 min cap), so the rest of the UI crate's tests (about 850) still has to run: UIFULL.log on spark says which ran.
Matching now: sk1216-inf-mid-origin, both slottiles2, arccentre5, offset-reach-fine and -n, par3g. Not ours to fix: sh419 s29 (the recording's pointer jumps), editlate s61 (the app matches it),
arccentre7 s229 (live's arc collapses to a point), planeedge2 s88 (the player has no graphics; the UI test with the GPU is green), offset-reach-start s20 (probably the player's half pixel: the
formula computed on live's pixels gives all of that take's clicks), dimown-radius s59 (the player's preview).
- **SKETCH-ARC-PROFILE-DRAG, 10eb0ca896 is wrong: don't land it as it is** (it is on agent/skasm-sk too: take it out of there, 136b2311d8 lies on it). It makes the rim pull 0.7 mm off, right without it
  (20 steps), and the bottom pull 8 to 11 mm off instead of 160. In the player at s170 nothing moves at all, with it or without: perhaps the press takes a tile, not traced. Switchable variants (NV bits)
  ran on spark (/root/tmp/skasm/trc/arc.log, sources /root/tmp/skasm/arcv.py): bit 32, a dragged curve's mirrored copy counts as dragged too, puts the rim right with 20 steps;
  bit 1, the axis not held, brings the bottom to within 5.4 mm at the arc's top end, its centre right. No variant passes whole. The second experiment waits in **skasm-arc2** on vibe2
  (arcv2.py; bit 128: the far end of an arc a dragged line touches stays, bit 256: copies only for a rim pull; ARC.log, lines NV, OFF, suite, PROBES). Tell the numbers with 20 steps.
- **SKETCH-CHAMFER-LINE-DRAG, cause found:** with Show constraints on, our press takes a constraint's tile, not the chamfer's line, so the tile is dragged (trc/p0.log line 717). The corner has five
  Coincidents in both apps; ours draws them in three rows (18: 2, 1: 2, 20: 1), and the lone tile of row 20 stands 7 to 27 px up-left of the corner, over the press 10 px left and 8 up of it.
  Live takes the line there, so its rows are divided otherwise; which way isn't known (live2's pictures of the take are gone). Ask live2 for the tiles' places round a chamfer's corner, Show constraints on.
  hm1226-chadrag, tiles off, drags right.
- **feel-hook s240** (SKETCH-DIM-CURVE-OWN-POINT) still differs in the player though the scene test is green: at s237 two entities are picked in both, then ours makes no dimension. Suspect, not checked:
  `sketch_reach_pick` (part-studio-ui sketch.rs) hands a held point over to `free_point_over_fixed`, which can swap the line's end for the arc's own at the same place.
  s325's Offset: one copied line runs the other way round and ours has one Coincident more; not looked into.
- **agent/skasm-after2** (fff4cc08be): agent/skasm-after's six commits not on main yet, on main of 10:29; merges cleanly with mates, sk and fs. Use it instead of skasm-after when whole4 is green.
- Filed: ASM-TANGENT-PICK-ROW (psui), landed 7e171d9740.
- Waiters (restart while the unit is active): tan10, asm1b, spl, arc2, joint, offr, whole4. joint and offr test commits that sk2's scene and clippy runs already cover in part.

**12-28 10:28: THE TANGENT WAS WRONG IN THE APP, corrected, not tested yet; don't land the mates before it is.** Spark's asm1 ticket (br2.txt, 10:03 to 10:23): the
spline takes match (ASM-FASTENED-SPLINE-SIDE is right: 9 of 11 whole; hm1227-asm-mc-spline-far s56 is the known focus kind), 200 assembly and 34 flip tests green, but
asm41-tangent, -raised and -tilted put the pin mirrored (z 3.28, live 26.72). Cause: OCCT keeps an extruded cylinder's axis against the extrusion (v from -h to 0), so
`cylinder_seam` took the near end; the solver tests had built the pin by hand with its axis up. Now the end away from the surface's origin is taken, and
`lay_tangent_pins` points the axis to it. Commit 92efe48d7c (agent/skasm-cs's tip), 5a5c9b4123 on **agent/skasm-mates** (its tip). Test with a real extruded pin:
`a_tangent_lays_an_extruded_pin_where_live_does` (ops mate_flip). The walls takes match but for the row.
Running: vibe2 **skasm-tan10** (tan10.txt, TAN10END; T10A/T10F/T10C.log) and spark **skasm-asm1b** (asm1b.txt, ASM1BEND: the Tangent takes, rare-drag, tie-perpthird, the
assembly UI's tests, clippy). Compare the takes with `/root/tmp/skasm/tancmp.py` (copy asm1out/*tangent*.json to tanout first; it pairs parts by name).
Both green and asm41-tangent's numbers as live: land agent/skasm-mates at once, alone, before 15:00 (v0.4.121), from another worktree than skasm-next.
If the Tangent still isn't right by about 13:00, land ASM-FASTENED-SPLINE-SIDE alone (its one commit efd78ebdbf on agent/skasm-mates).
**For a ticket (psui):** with a Tangent's dialog open, a face picked: live fills the row of the face's part ("Part 1 <1>" selected, asm41-tangent s5, all Tangent takes), ours doesn't.
Spark's sk2 ticket and agent/skasm-sk hold Offset's reach and the arc's centre; they don't hold the Tangent's correction (sk2 doesn't test mates).

**12-28 10:02:** the two mate P1s are green on vibe2 (skasm-tan9b: 200 assembly tests, 34 flip tests, clippy). They land from **agent/skasm-mates**
(merges with main cleanly) once spark's asm1 ticket is green too (br2.txt: takes, assembly-ui tests). Then tick both tickets, a line to qa.
**SKETCH-DIM-CURVE-OWN-POINT coded**, 6091ad5302 on agent/skasm-cs (its tip) and on agent/skasm-sk (b57302ce31): of joined points the first drawn is
picked, not the one a rounding error nearer; live's s237 is the line's end, not the arc's. In 11,172 recordings the first drawn wins 51 times; the 20
others look like curves or model vertices picked first (four of the recordings read). Tests `of_joined_points_the_first_drawn_is_picked`,
`an_arc_and_the_end_of_the_line_joined_to_it_take_a_dimension_of_0`; not compiled yet: vibe2's **skasm-joint** (joint.txt, JOINTEND; after skasm-spl
and skasm-arc2). Spark's sk2 ticket got the new tree at 09:47 (hashes checked) and plays hm1223-feel-hook t1 and t2.
**SKETCH-OFFSET-DISTANCE-FROM-CLICK coded** (9c2e2e32cc on agent/skasm-cs): Offset takes a curve in the Dimension tool's square, 5.76 px round the point
half a pixel right of the pointer's pixel and a quarter above; beyond it a second click makes the copy. All of live2's reach takes fit (lets go up to 5.66 px, copies from
5.96); sketch-offset-open-chain s12 is on the arrow (flips), not a pick. Test `offsets_second_click_lets_go_of_the_circle_in_a_square_round_the_pointer`: vibe2's
**skasm-offr** (offr.txt, OFFREND; logs OFR, OCL), after skasm-joint.
**An arc's centre let go on the Origin's level** (fe66947560, agent/skasm-cs's tip): the loose end lies on the ray from the level, not from the pointer (hm1227-arccentre5 and
7, were 0.13 to 0.37 mm off). Test `a_free_arcs_centre_dropped_on_the_origins_level_takes_its_end_along_from_there`: skasm-joint runs scene's whole lib now.
Spark's sk2 ticket has both (tree sent 10:05) and plays the offset and arccentre takes. Both are on agent/skasm-sk (4a4d81cbfd).
Mates: land them from another worktree than skasm-next while vibe2 still runs its jobs (their sources are synced from there).

**12-28 09:18:** lead: Tangent and ASM-FASTENED-SPLINE-SIDE land first, on their own. Two branches on main, made with
`/root/tmp/skasm/pickonto.sh BASE COMMIT...`: **agent/skasm-mates** (1836bc78bc, 782fe8cfca, 5ef98cd87d, 83e17b99fa; its files equal agent/skasm-cs's) and
**agent/skasm-sk** (the other 15, without the spline handle's test). Together they equal agent/skasm-cs merged with main. Mates land when skasm-tan9b
(assembly, ops mate tests, clippy) and spark's asm1 ticket (br2.txt: takes, assembly-ui tests) are green; skasm-sk after sk2.
The lead puts tan9b next in vibe2's slot; on spark asm1 is third, sk2 fifth. Both spark trees checked: they hold 83e17b99fa and 1836bc78bc.
asm1 also plays -walls, -walls3 and -tilted2 (t1). Clippy with tests is green on sketch and assembly; scene, ops and the UI crates: vibe2 skasm-next/CL2.log.

**12-28 09:11:** agent/skasm-cs is at 83e17b99fa: a pin already along the face (live2's -walls and -walls3 takes) slides straight
to it from the front; from behind it comes out in front, turned half about its own axis. Test `a_tangent_turns_an_upright_pin_that_changes_sides`;
flipped, it's taken the same way (changing sides = half a turn), which no take shows. Not run yet: vibe2's skasm-tan9b (still waiting for the build
slot) and spark's asm1 and sk2 tickets hold it. Half round pins: live2's take comes 12-29.

**12-28 08:38:** agent/skasm-cs at cd654bf6c7: the Origin takes a line's start 6 px off (SKETCH-ORIGIN-REACH-6PX,
`ORIGIN_SCREEN_REACH` 6.25 px; live's sketch point is the pointer's pixel centre, so old te152 numbers were half a pixel off).
Nothing on the branch has run yet. The waiting sk2 ticket holds this tip with skasm-fs, and traces sk1216-inf-mid-origin--t1
and sh419-construction-mode-draw (s29: one constraint more than live, cause unknown) beside the chamfer takes. skasm-arc was
cut off waiting for vibe2's build slot; skasm-arc2 runs it again after skasm-spl (arc2.txt). The app-only misses of this
morning all have closed tickets. The player's 50 differences without a ticket are read: only the two traced takes are open;
el466 (ruling), polygon count (live's 0.1 mm) and hm1220-sk3r-label2 (half a pixel, the player's) are no targets.

Updated 2026-12-28 08:28 UTC. Read docs/DECISIONS.md first; history (all states until 12-27 22:46) is in docs/handoff/archive/skasm.md.

## Before that, 12-28 16:12
- **Landing candidate: agent/skasm-textcorner 0d212c5461** (worktree skasm-dev, sparse, clean; land from skasm-next). On top of c50eaa1f4d: arc tiles 4b977b41ef, two mended tests 9ed134803c, fillet at the other end of a pulled line 03e0d95bf5 (s175), text on a rectangle's corner 0d212c5461 (text-end3 s444). The last three commits have NOT been built or run yet. Sha to the lead by 20:00 UTC (the land queue takes about 2 h).
- **Results so far:** dev3 (51568dd81e): solver, scene, clippy green, takes 0 worse and 4 better than main; its editor subset 328 ok, 1 red. dev4 (arctile): build ok, `glyph tile row constraint` 181 ok, 2 red. Both reds are the tests' own faults, mended in 9ed134803c: the text tile's right-click (didn't wait for the pick) and the chamfer strip (other tiles over its gaps; my reading, its new assertion prints all tiles). dev4's takes and clippy still ran at 16:10. dev5 (on arctile): model's text and sketch tests 62 ok; the ops tests did NOT build (rc 101, 16:09: rustc on the ops test binary ended without a compile error in the log, see ~/agents/skasm-next/D5.log, probably the short memory; not confirmed), so ops' text and sketch tests are still to run: dev5.host.sh again, once vibe2 is quieter. dev2's whole editor run was terminated at 730 of 1536 (16:03, vibe2 short of memory; cause not confirmed).
- **Units on vibe2, one after the other** (output /root/tmp/skasm/NAME.txt): skasm-sk1 (solver tests of 03e0d95bf5, own dir ~/agents/skasm-sk), skasm-dev6b (dev6.txt: build, the two mended tests, scene, solver, 155 takes against T3-dev, clippy, editor subset; syncs the worktree skasm-dev when it starts, so leave agent/skasm-textcorner checked out there), skasm-dev7 (the other 339 takes, all 492 against main's st1-run.txt with cmpt.py, the editor tests that haven't passed yet), skasm-neg8 (the three new tests must FAIL without their fixes; puts the sources back, but touch the files before the next build).
- **Then land:** in skasm-next `git checkout -B agent/skasm-land1 agent/skasm-textcorner`; `python3 /root/tmp/skasm/landdocs.py SHA ROOT` makes every docs edit (ticks, SKETCH-PROFILE-SIDE-SHIFT, SKETCH-TEXT-ON-RECTANGLE-CORNER, the interaction-feel row); it ticks SKETCH-ARC-PROFILE-DRAG, so only if s170 and s175 match in dev6's takes. Docs go alone from a docs worktree. One line to qa. If a new commit is red, land the last green one below it.
- **s175 solved:** the line's end POINT is pulled there, not the line. Live keeps the upper fillet whole, which alone gives its numbers.
- **s180 and s195 stay different** (the bottom pulled by its middle): live shifts it sideways by 0.351 of the way down (2.80 of 7.99, 2.13 of 6.06), whatever the pointer does along it. Upper corner's sharp point and fillet centre stay. Weighted sums of squares taken step by step come within about 2 %, no unweighted one does (s180d.py, s180e.py). Not coded; live2 asked in REQUESTS.md (16:05).
- **Stopped by me:** skasm-arc6 and skasm-cs5 (dev7 does their work). neg follows skasm-two on spark; neg syncs skasm-next. fs2a, fs2b, br3, br4, br6 still wait for spark's slot, whole4 runs on ymini2.
- Known, not targets: sktools-fillet s292 (a fillet over a fillet), us201-extend-to-used s62.
- Clean up too (mine): vibe2 ~/agents/skasm-sk, skasm-next/{player.dev*,D3*..D7*,T4*..T7*,t4-*,t6-dev,t7-dev,ok7.lst,left7.lst,src/*.tmp.lst}; local /root/tmp/skasm/{neg8tree,ldtry,ldtry0,dev4tree}.

## 12-28 15:47

**Landing candidate: agent/skasm-dev c50eaa1f4d** (sparse worktree skasm-dev; land it from skasm-next, a full checkout: `git checkout -B agent/skasm-land1 agent/skasm-dev`).
- dev3 (vibe2, on 51568dd81e): build, solver 82 + 304, scene 746, clippy green; 153 takes: 124 match, against main's run (141 shared) none worse, 4 better
  (chafree now matches in both takes). Its UI subset still ran (dev3.txt, "UI rc", DEV3END).
- dev2 (vibe2, whole editor suite on the commit before): one red so far, `a_right_click_on_the_rim_of_a_texts_tile_lights_the_whole_text`: the TEST's fault
  (the test sketch opens in the slanted view, so the box's line slopes away from its tile). Fixed in c50eaa1f4d (Top view; the rim is 7 px from the line, the
  limit now 7.5). Not run yet: dev4 runs it.
- **dev4** (unit skasm-dev4, dev4.txt, DEV4END; starts when dev3 ends): builds agent/skasm-arctile as it is then, UI tests `glyph tile row constraint`, the takes with
  Show constraints on (showcons.lst + arcprofile) with the new player and dev3's, clippy. **dev5** (dev5.txt, DEV5END; after dev4's build): `text sketch` tests of ops
  and model, instead of spark's skasm-two (when dev5 has reported: stop skasm-two and its spark ticket by its exact pid).
- dev2, dev3, dev4, dev5 green → land, sha to the lead by 20:00 UTC, tickets with edits2, one line to qa. main moved much in part-studio-ui; merges clean.

**SKETCH-ARC-PROFILE-DRAG s170 is found** (ticket SKETCH-TILE-ROW-COVERS-CURVE, landed bdfc95bc3d): with Show constraints on ours centres every outside row of tiles 20 px
off, so a row of two (Tangent, Symmetric) lies over a rim that faces sideways and takes the press. Live's rule: the row's middle is 10 + 10·n·|nx| + 10·|ny| px
off (n tiles DRAWN); exact for points with 1 to 5, slot caps, circles, slanted lines, lone slanted arcs.
- **agent/skasm-arctile 4b977b41ef** (on c50eaa1f4d): arcs. Test `an_arcs_row_of_tiles_leaves_its_rim_to_a_press`. If dev4 is green and no take worse, land it WITH the
  candidate and say to the lead that s170 is right too. By hand still: the test must fail without the fix.
- **agent/skasm-linetile a757a7c758** (on arctile): the same for upright lines; no recording has two drawn tiles on one, so it waits for live2 (asked in REQUESTS.md 15:46).
- Not settled: an arc with exactly two Tangents (also a sketch fillet's arc) is taken for a slot's cap, its row inside.

**What is left of ARC-PROFILE-DRAG: s175** (the bottom line pulled 6, -6): in live the lower fillet goes along with the line (centre +5.45, -6.04) and the free arc's
centre hardly moves (+1.07, -1.83; r 28.1 → 30.2; its top end stays). Ours keeps the lower fillet's x and swings the free arc's centre by (-9.4, -3.0). The sums of squared
moves are near equal (ours 219, live 222), so it is about weights: `drag_weights` in crates/sketch/src/solver.rs, where `follows(e)` only makes the fillet light.
Live's other pulls of the same profile, to check a rule against (free arc's centre / lower fillet's centre): s180 (0, -8 at x -40): (1.84, -3.35) / (2.53, -7.99);
s195: (1.39, -2.52) / (1.92, -6.06); s185, the free arc's own rim by (-7, 1): centre stays, r 35.0; s170, the rim: (-13.56, -3.87) / (-2.47, -7.06); s200: (-9.0, -3.36) / (-0.91, -6.24),
r stays 28.098. Next: a small Python model of the least-squares step, one rule for all of them, before any code.

The other runs are as at 15:37 (spark far behind: br3, br4, br6, tick, arc6, neg, cs5, two; whole4 on ymini2, its waiter ended at 2 h, the unit goes on).
New to clean up later: /root/tmp/skasm/{dev4tree,tilescan.py,tilescan2.py,cmpt.py,showcons.lst}; vibe2 agents/skasm-next/{player.dev4,t4-dev,t4-old,D4*,D5*,T4*}, src/showcons.tmp.lst.

## 12-28 15:37

**Landing (shas to the lead by 20:00 UTC: arc profile drag, centre-on-circle, edited dimension deleted, chamfer drag first): agent/skasm-dev 51568dd81e** (worktree skasm-dev, sparse: never land from it). It is land1 with these changes: without 60e914e3e2 (hm1223-feel-hook s240 no better with it: its own rule), with 88e70d10d7's TEXT-LETTER-HOVER-WHOLE, the two test changes, and **51568dd81e** (solver.rs: the arc of a dragged fillet corner goes along when both lines end loose; ours moved the far ends 0.7 mm, a real fault, not the test's).
- **skasm-dev3** (vibe2, dev3.txt, DEV3END, waiter bqu5b7ov0) tests that tip. Done, green: build, solver 82 + 304, scene 746 of 746 (the filleted corner too). To come: the 153 takes against T3-new.txt, clippy, part of the UI tests (D3-ui.log).
- **skasm-dev2** (dev2.txt, DEV2END, waiter b7x7cvzgh): the WHOLE editor test run on the tip before 51568dd81e and still with 60e914e3e2. Its scene red is the filleted corner, fixed since.
- **When both are green and no take is worse:** in skasm-next (full checkout) `git checkout -B agent/skasm-land1 agent/skasm-dev`, land.sh from there, sha to the lead, `tk.py docs/TICKETS.md < /root/tmp/skasm/edits2` (put the sha for LANDSHA; DIM-CURVE-OWN-POINT and ARC-PROFILE-DRAG are left out of it, neither is settled), a line to qa. arc6 and neg sync skasm-next when they start.
- **tile3 is done:** the branch against the build of 12:47: 116 -> 122 of 153 takes match, none worse. Against main's st1-run.txt, on the 141 takes both have, none worse either (rare-edit 67 -> 101 states, text-end3 281 -> 317). Left: hm1226-text-end3 s444 (20.2393 live, 21.7701 ours), rare-edit s169 (0.0001 mm).

**SKETCH-ARC-PROFILE-DRAG: the solver's part works, the take still doesn't move at s170.** Replayed with copies of the take (vibe2 agents/skasm-next/vara.py, varb.py, binary player.new = land1):
- The press as recorded, or 1 or 2 px lower, or 3 px higher: nothing moves, as on main. Pressed 12, 25, 50 or -25 degrees along the rim: the pull goes as live's, the worst point 1.6 mm off (the small mirrored fillets).
- So something at the arc's middle takes the press. By reading, the arc's constraint tile or its 5 px margin (Show constraints is on from step 8); not traced. v0.4.120's app stops at the same step.
- Live drags the arc from there, though live's rule (behaviours.md 55114) lets a tile take a drag up to 5 px outside it. So live's tile probably stands elsewhere than ours; where is not known. I was looking for live's screenshot hm1224-ses-arcprofile--t1-s170.png (background `find`, bipga2vlk) to read the tile's place by script. Not found: ask live2 for the arc's tile places (Show constraints on, a mirrored arc) and don't guess one.
- s175 (the bottom's pull): from 8 mm off at the top to under 1 mm; the left fillet's arc stays 5 mm off, the free arc's centre 10 mm.
- For the landing: tell the lead this plainly. The pull is right off the tile, not at the arc's middle with constraints shown. Don't tick the ticket; write the tile as its own ticket before coding it.

**Runs** (unit; output in /root/tmp/skasm; a waiter ends after 2 h though its unit goes on): br4 and br6 (spark, tick/br4.out, tick/br6.out) have lost their waiters, units still waiting; what they play:
- skasm-br4 spark, tick/br4.out, BR4DONE v0.4.120's app: cs105-normal-edge (CONSTRAINED-SURFACE-NORMAL-EDGE), sketch-split-at-crossing (SKETCH-SPLIT-PERPENDICULAR-AGAIN), sp154c-tangent-arcs (MEASURE-ARCS-MIN-MAX), hm1224-dimown-radius and -diameter t1, t2 (TAKES-1225-SKETCH).
- skasm-br6 spark, tick/br6.out, BR6DONE the same app: 16 asm433 takes (ASM-MATE-DRAG-433), cp465-paste-constraints (DEPTH-0157), hm1218-vperp, -vperp2, -bracket (SKETCH-LINE-FROM-EDGE-VERTICAL).
- skasm-two, -arc6, -neg, -cs5, -br3, -tick (spark) and -whole4 (ymini2) wait as before. neg's waiter is gone. The lead set spark's waiting build tickets aside at about 15:02 (~/.build-q-aside, mine too) for lead-toolsearch: leave that alone. tile3 has reported before two: at 16:00 stop two and run only its TEXTS and MODEL parts where a machine is free.
- arc6 and neg sync skasm-next when they start: keep that tree at land1 or a compiled successor.

**The list of 14:51:** 4 TEXT-LETTER-HOVER-WHOLE coded (88e70d10d7, not run). 7 can be ticked. 8 SPEED-ASM-OPEN: no code changed; left is the first opening of asm-scissor-lift (fillets on one thread: core's, who has fillet work in flight); infento's 13 s against 9 to 11 is under the 2x we act on. `solid_inside_out` already integrates to 5 % only; a shortcut by kept faces would miss a Draft that turns a part inside out, so not done. 1, 2, 3, 5, 6 as below.
**Ticket edits ready (edits2 has these and the landing's ticks; use edits2):** `python3 /root/tmp/skasm/tk.py docs/TICKETS.md < /root/tmp/skasm/edits1` (TEXT-LETTER, ASM-INSERT ticked, SPEED-ASM-OPEN to core); not landed; add the lines for what the runs settle (format NAME|x or -|note).
**Clean up later, also mine:** worktree skasm-dev; vibe2 agents/skasm-next/{player.dev,player.dev3,D2*,D3*,U1.log,t3-*,T3-*,vararc,vara.py,varb.py}, local arcp, vara.py, varb.py; spark keep/skasm/br2/{out4,out6}; local br4out, br6out, t.test.md.
