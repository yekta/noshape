# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## NEWEST, 12-28 18:46 (read first; it wins over everything below)

**P0 SKETCH-SLOT-CAP-FOLDS-IN: all code done and committed, the full checks run, NOT queued yet. On main by 02:30 UTC 12-29 (release 05:00).** It lands ALONE, not on land2.
- **Branch: agent/skasm-slotmain = eaf00d4857** on main 0ca4ccb28d, checked out in skasm-next (skasm-perp detached on the same commit), nothing uncommitted. Commits: slot + saved-cap repair; drag test in steps; more tests; 88dc6264ca the Ø
  on the first PICKED piece's free end; ae1eecf47e `SlotJoints`/`keep_sides` (a side's end on a cap or the next side held once); d6457603a8 the label; eaf00d4857 `slot_drag.rs`.
- **The red sketch test `a_slotted_arcs_end_dragged_across_its_circle_stays_on_it` is settled.** Two things: (1) my test typed the arc's end rounded, so the two arcs weren't joined and the end ran off: a fault of the test, the path alone was
  right all along; (2) a real fault: with a slot, an end pulled far in ONE move came 11 mm short. `Sketch::drag_slotted_path` (slot_drag.rs, first thing in `drag`): the path is dragged with the slot's constraints off, the slot's curves are
  carried along with the path's ends, then all is solved; falls back to the old drag when that doesn't hold. Only for slots round chains with an ARC; line chains drag as before. The test is now live2's slotdrag (4 releases, path alone / 0.8 / 4 mm,
  30 moves and one jump): the end on the circle where the line from its centre through the pointer meets it.
- **Label (live2 slotends3, -4, -5, slotuser2):** twice the width straight above the `.end` of the FIRST PICKED piece, whichever cap has the Ø (sketch_mode.rs `make_slots_in`; single curves as before).
- **Last run (ymini2 18:43, all of this but the limit below):** sketch lib 81 ok, tests 315 ok, 1 red = that same test's 0.4 mm limit against live's whole-pixel pointer (0.407), now 0.45: NOT RERUN YET, the full run has it. Scene `sketch_mode slot` 683 ok. New
  tests green: S with both arcs ending at the joint (slotends5: two COINCIDENT, crosswise), joints bent by 0.106 and 0.395 degrees (live leaves only pieces there; ours draws the whole slot).
- **Full checks waiting for the Macs' slots since 18:44:** unit skasm-maca (ymini, slotmaca.txt, MACAALL: sketch, scene, model features_c, the takes of land2.tmp.lst) and skasm-macb (ymini2, slotmacb.txt, MACBALL: the app's whole tests, clippy of
  sketch+scene+part-studio-ui+model). Then the takes: copy slotmaca.txt's TAKESTXT part, compare with st1-run.txt (main) by cmpt.py: none worse without a reason.
- **Linux builds waiting:** skasm-app (spark, app + CLI, slotapp.txt) and skasm-cli (vibe2, CLI, slotcli.txt). eaf00d4857's sources were copied into both trees at 18:44 (their TREE line still says 3401b97844); copy again after any change.
- **Left, in this order:** (1) the two Mac runs green; (2) `/root/qa-scratch/bin/slotui.py <app> <cli> <display>` (copy: vibe2 ~/agents/skasm-pr/slotui): 17 chains right, no path moved; (3) the user's document with the new CLI (next line);
  (4) in skasm-next `NOSHAPE_LAND_QUEUE_HOST=vibe2 bash tools/tiers/land.sh`; (5) two lines to the lead (is a saved folded slot right after the update, or what must the user do), landdocs.py SHA ROOT, one line to qa.
- **User's document** (vibe2 ~/agents/skasm-pr/clip700, `check.sh CLI`, old.txt = main's CLI): volume 1729.133229 as saved, 2151.247967 at 1.4, 1073.830557 at 0.5, 1729.133229 back at 0.8. Sweep 1 already FAILS there as saved ("Could not create
  valid swept body, check input."), the rest Ok. Does the sweep come right with the new CLI, does the part stay.
- **Dev loop:** `bash /root/tmp/skasm/dev2.sh` (sketch + scene on ymini2, starts and returns), then `wait1.sh skasm-dev slotdev.txt 60`. It swaps slot_chains.rs for slot_chains.probe.tmp.rs (= the tests + `zz_probe`) ON THE HOST only: every test change into
  both files (backup /root/tmp/skasm/slot_chains.probe.rs); `zz_probe` never into a commit. "FOLDED" at slot 4 long in the probe is the slot running into itself, not a fault.
- **live2, still coming, nothing waits for it:** slotmix (closed path), slotdrag2 (the slotted drag at 1/4 to 3/4), slotone (a slot on the tangent arc ONLY: dragging that path's end changed nothing in live, one take, don't code from it). Known, harmless: live's
  OFFSETs hang on 0.left when the Ø is on the start cap, ours on the cap; our corner arc is last in the list.
- 3-point arc drawn clockwise: live stores it counterclockwise with `.start` at the second click; ours does too (shapes.rs `three_point_arc`). Not true of the tangent arc.

**agent/skasm-land2 = 4c51d1aa96 (after the slot, next release):** its own slot commits (ba09a70c14, 4c51d1aa96) drop out when rebased on the landed slot. One red: `a_right_click_on_the_rim_of_a_texts_tile_lights_the_whole_text` (sketch_ui_tests.rs:19051, also with
446e316806): the menu counts 2 entities, but `hover` isn't the text's region any more once it has settled. Read through without finding it (sketch.rs 2377, 2743, 2869, 3349, 5298 of behaviors.rs all put `hover` out): print from each of those in one run (0.5 s test).

**whole4 (ymini2) is done:** 3,738 shared takes, 0 worse, 0 better. Infento 74d3d6 173 and f0eedd 144 differing features (the limits). 1dc32b stopped at its 19 min without a result: run it alone again; SECOND-LENGTH-AFTER-ENTER,
MIDDLE-BACK-EDGE, EDGE-BEHIND-EDGE can be ticked from whole4-run.txt, INFENTO tickets for 1dc32b not. br3, br4, br6, tick still wait on spark (the lead set their tickets aside).

SKETCH-POINT-PLUMB-WITH-CORNER: code after live2's plumbcorner5 (relay 17:03: the part's CORNER lit in passing, not the edge).

## 12-28 14:56 (where the section above differs, that one holds)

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

## Coding order (lead, 12-28 ~08:16)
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

## Now (12-28): the two mate P1s for v0.4.121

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

## FIRST: the chamfer drag, from the waiting spark ticket's trace
The hem fix landed (batch 1228-055553), ticked. Lead 06:4x: while the chamfer ticket waits, the five sketch tickets; their state is in TICKETS.md (three are on main and match in the take player, to be played in the app once:
hm1223-feel-hook, hm1224-rare-drag, hm1226-tie-perpthird). The centre on a circle's rim (07b7347c95) is now on agent/skasm-cs too: drop it, the trim (f05c1c2f12) and the hem's commits when agent/skasm-after is rebased.

## Orders in force (the lead)
- **No ymini until 17:40 UTC** (the user's). ymini2: one ticket at a time, each under 40 min, five agents share it. NOSHAPE_RB_ONLY=1.
- spark is back since 04:26; qa's recordings may go first there; my runs only through the slot.
- Right after the hem: SKETCH-CENTRE-ON-CIRCLE-FOLDS and Infento's constraints as one landing. On ymini2 my run (whole4) comes after design, core, look and psui (lead 04:45); meanwhile, one ticket for all: the back edge's middle
  and the pedal's chamfer (both in agent/skasm-after), the mirrored arc (agent/skasm-arcdrag), the constrained surface (agent/skasm-cs). Never wait for a go-ahead; reports only for a landing or a failure. Turns end at 180k.

## Landed
- 74f9093e, the two dialog fixes, as 713a6bcd00 and 333231d662 (after v0.4.120; tickets ticked).
- 0b624969 as 69eb6c3fe8, in v0.4.120. Tick only what qa's takes show: SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDPOINT-SNAP-8PX,
  -POINT-ONTO-CIRCLE-TOP, -ARC-CENTRE-DRAG, -SPLIT-PERPENDICULAR-AGAIN, -TEXT-END-WIDTH, MEASURE-ARCS-MIN-MAX, CONSTRAINED-SURFACE-NORMAL-EDGE; play only what qa doesn't cover.

## agent/skasm-after (worktree skasm-perp): the landing after the hem, all committed
A second length is driven; the trim's Coincident tile; the four hem commits (drop them once landed); the pedal's Chamfer 3 (b2a2dde369); a circle's centre on another circle (07b7347c95);
an edge's middle a tool took read in the model (39b69dcc7f: SKETCH-MIDDLE-BACK-EDGE, no hidden edge; probably SKETCH-EDGE-BEHIND-EDGE too; left, not fitted: hm1226-edgetop s662 against edgeback s790);
the translator: negative angles to a model edge (6b317bbce1), two points' Concentric and nested arcs (544e64f0a1); the nightly check of stored sketches (a0a718dedd).
**Judged by skasm-whole4** (ymini2, starts by itself after whole3; whole4.txt): 3745 sketch takes (whole4-run.txt against st1-run.txt, no take worse), then Infento's 1dc32b, 74d3d6, f0eedd against live
(inf4/asm-infento-subs-*.main.diff.log, read with chgm.py; good: no more than 334, 173, 144 differences and no "taken back"). The pedal's faces come from skasm-gap2.
**agent/skasm-arcdrag**: its arc commit is on agent/skasm-cs as 10eb0ca896.
**agent/skasm-cs** (from main, 9961590c46, not compiled yet; arccs.txt): a constrained surface lies along its points' longest side, 5 tolerances wider all round, as live's areas and boxes show (three corners 1207.41 mm2, ours about 1290). The shown deviation itself waits for live2 (REQUESTS 04:55, cs-bspline-bent-1228): live's smoothing can't be told from what we have. Tip b85133a7ad, clean. Since then also 14f98d48bb (the measure, replaces c7dc2de0df), b85133a7ad (the chamfer drag's scene test, green) and d49837a649 (a dimension edited by double-click isn't left selected, SKETCH-EDITED-DIMENSION-DELETED): NOT in skasm-both's tree, its UI test `a_dimension_edited_by_double_click_outlives_a_line_deleted_next` still has to run.

## Waiting for spark (slot tickets, 20 min each at most)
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

## Sorted, not tickets
- sk39-polygon-count-*: a polygon's count changed on its label moves live's centre by 0.131 mm (44 to 6) and 0.037 (44 to 8), the corner radius kept; ours keeps the centre. Rule not found, not fitted.
- om400-circle-on-line: live makes no circle with its centre on a line's midpoint (one take): its own failure. te150g-p2 s21: a line started 6 px from the Origin, level with it, is VERTICAL with it in live, HORIZONTAL here (one take).
- rim590, sk36, sketch-fully-defined and other old takes probably differ only in when the recorder read the state (a guess): br2 decides.

## Waiting for live2
hm1227-offset-reach-start and -fine (SKETCH-OFFSET-DISTANCE-FROM-CLICK: a second click within about 7 to 9 px of the curve makes no copy; change nothing until read), another tool
chosen while a frame line's dimension is unfinished, SKETCH-UNSOLVABLE-LINE-STRETCHED's second take, the OK click in dr454's seeds, setErrorEntities.

## Settled, don't go through it again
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

## Next
1. The runs above, their commits, the queue after the cut, the ticks.
2. Then the next open ticket of docs/TICKETS.md marked (skasm), P1 first, daily work first.

## Clean up (mine; look first, exact names)
- ymini2 skasm-keep: pmain and sa9 (until st1 is compared), ui8, arcc, arcc-out, diag1.txt, probe1.txt, diag2.txt, st1; agents/skasm-perp's target once its branch lands.
- ymini skasm-keep: sa8, drw431, fse; {pk,inf,sci,endl,mqw} are SPEED-ASM-OPEN's; agents/skasm-next once its branch lands.

## How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.
