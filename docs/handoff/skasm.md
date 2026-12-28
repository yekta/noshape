# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## NEWEST, 12-28 22:13 (read first; it wins over everything below)

**Order of attention (lead): the slot fix, then 0057. Both green and on main by 02:30 UTC for 0.4.122, else 0.4.123.** One app at a time on this machine, no builds here.
At 22:11 a command of mine was declined with "stop and wait for the user"; I started nothing after it but the reading and this handoff the lead then asked for. The lead sends me on after the compaction.

**1. Slot fix (P0 SKETCH-SLOT-CAP-FOLDS-IN): agent/skasm-slotfix = 9849ac9d95, committed, NOT queued, NOT landed, core NOT told** (skasm-perp, full worktree). On top of 997d6c7cf7, four commits:
- 9c83e7077b a free path stays at every width; its test drags a 0.8 slot's side in 16 steps (4 mm in one jump ends up to 0.25 mm past the pointer; main is as bad or doesn't solve: in the ticket).
- fe1ca98a45 every folded slot of a saved sketch is put right on opening. Before it only a slot with its width on the folded cap was: found in the app run's document with two slots, whose second stayed folded.
- a547e63a3c several slots on one width variable leave their paths, whatever else the variable sets.
- 9849ac9d95 sized paths stay too, as in every sized take of live (slotpin, slotuser3, slotorder's sized half).
- *Mac, this exact code (probe3.txt from "== ROUND3"):* each new test fails without its fix; sketch 81 + 315, scene 739 + 11, model features_c and sketch 269, 0 failed; the 17 chains by CLI on one variable: caps, areas right and no path moves at any width. No clippy yet (land.sh runs it). origin/main was 124 commits ahead at 21:54; conflicts not checked.
- *The app run (spark, 21:32 to 21:43) was f07df7afd9, BEFORE the last three commits:* no step failed; the user's two arcs right at 20, 0.8, 6 and 0.8 then 6, caps and covered areas (slotmove/union2.py: measure.py's "A" at 20 and 6 is its own fault, it doesn't allow for a slot that overlaps itself); the path moves with a dragged end, a tied line, the slot's side, R 33 at 0.8. "R 30 to 33" at 20 was not tested by it: the script slotted only the lower arc there, in all three builds; the scene test covers it.
- *Still open before landing:* spark's unit skasm-recs (ticket 611218, waiting at 22:12 behind land-ticket.sh). It now builds app and CLI from this exact code, opens the saved folded slots (folded.sh by pixels, union.py; caps by slotmove/caps.py on the r120 JSONs), runs the 17 chains, then the 44 recordings, those not matching again with main8a590b2d. Output: spark ~/agents/skasm/slotui/recs2.out (FIRST DONE, then RECSEND). It has to be seen that BOTH caps of r120-u20 come right.
- *Lead's landing terms:* nothing worse than v0.4.120's code (main8a590b2d), areas right, the user's two arcs right at 20, 0.8 and 6, a saved folded slot right by itself on opening (seen), the 44 none worse. All met: land from skasm-perp with `NOSHAPE_LAND_QUEUE_HOST=vibe2 bash tools/tiers/land.sh`, then **tell core at once** (it builds Offset on it in core-skoff).
- *Then:* `python3 /root/tmp/skasm/slotdocs.py SHA ROOT` from a docs worktree (ticket-slotclosed.md and ticket-slotarc.md are up to date), one line to qa, two lines for the user to the lead: nothing to do for a slot they have, the caps come right on opening (a path v0.4.120 had already moved stays where it saved it); profile widths 0.45, 0.5 and 0.55 mm can crash the app until 0057 is out.
- *Live, free paths (match after the landing, no rule before live2's hm1228-sk-slotpick2):* an arc moves only while its radius is free, and not always. Stay: lone arc; line, arc, line; free line and arc tilted or level. Move: line and arc with VERTICAL; free S and C; two free arcs (slotorder: upper arc and joint stay, lower R = 22.4548 + w/2, no history). Ours holds them all: fine for tonight (lead, said for line and arc).

**2. P0 SWEEP-CORNER-TRIM-CRASH: agent/skasm-trim = 671e5bd984** (patch 0057, test `a_bead_round_a_kinked_slot_is_a_body_or_an_error`), lib sha1 47440038a0423ce433aad13ff752163500bd6db3. No library installed anywhere. If patch or library changes, bool needs the new checksum at once.
- Check 1 done: without 0057, 9 bad accesses, all in BOPDS_DS::Paves. **Check 2 done, clean:** plain and with glibc's malloc checker 921 passed, 0 failed, all 58 cases; valgrind reached its 1 h limit after 4 cases (0.45, 0.50, 0.55 twice, the widths that crashed): 0 errors. bool was told at 22:10.
- **bool's gate has its go** (vibe2's slot, two tickets ahead of it, no end time): the 36 pipe documents without and with the patch, the kernel suite, both again under the malloc checker, then the missing parity models and dji-goggles-integra-ref.
- **Check 4 NOT done:** its first run (22:10) was cut off by my own 100 s limit before it printed anything. Run it again in the background with 1800 s, from vibe2 ~/agents/skasm-pr: `python3 -I slotui/user57.py clip700/clip.noshape p57/cli-old p57/cli-new`; look first for leftover u57-*.noshape copies of the private document (its T folder) and remove them by exact name. bool wants the volume at each width next to its mesh's volume; user57.py prints only the volume. Then `python3 -I slotui/same.py p57/cli-old p57/cli-new clip700/clip.noshape` in ~/agents/skasm-pr.
- Left: check 3 (0.3 to 1.6 each a right body or a normal error; the 58 checker cases are its memory half), a case that builds a right body through TrimShellCorner (none found yet), g++-13, the lead BEFORE any OCCT install, library on all hosts before the test lands.

**3. Runs:** waiter `bash /root/tmp/skasm/wait1.sh UNIT FILE LINES` (timeout 7200000), always a new output file. Running: skasm-recs (above, two local waiters), skasm-spl (spl.txt, spark: hm1218-armdrag2-e5/-f5 for SKETCH-SPLINE-HANDLE-BY-CLICK). Set aside by the lead: skasm-br3, -br4, -br6, -tick. Ended: slotfree, apprun, arcslot, p57, chk2, probe2, probe3.

**4. Offset (SKETCH-OFFSET-CURVES, core leads):** 9c2e2e32cc and 70ec25376a are core's now, don't land them. What I know is in /root/lead-scratch/relay/skasm-to-core-offset.md. **agent/skasm-land3 = b42bd4562e**, rebased onto f07df7afd9 without the two offset commits, not compiled: rebase again onto the landed slot fix (6330ae3211 was its head before: the landing after the slot; sketch 82 + 321, scene 749, takes 0 worse / 12 better, snaps 69 / 69, UI 1530, clippy clean) holds copies (3f77abcd95, fdffaeab7d): drop them when rebasing. Core builds on slotfix.

**5. agent/skasm-closed = 7be5d4889f** (skasm-dev, sparse; never land from it): a slot over a closed path or circle has one width; not compiled. Rebase over slotfix and drop its own copy of the free-path commit. Live: sized circle and sized stadium stay, free circle scales, free stadium grows by half on one side (one take, open).

**6. Clean up when done (exact names, look first):** /root/tmp/skasm/{vg, slotmove, p57/vg}, vibe2 ~/agents/skasm-pr/{clip700,p57} and ~/agents/skasm-occt57, spark ~/agents/skasm/{slotui,recs}, ymini2 …/skasm-next/p57out, /root/keep/skasm-clip.

**After these:** pr.sh (s175, s185); SKETCH-PROFILE-FREE-ARC-PULL; SKETCH-POINT-PLUMB-WITH-CORNER after live2's plumbcorner5; agent/skasm-second (0765763820); 1a8fa4244f into a landing; tick SECOND-LENGTH-AFTER-ENTER, MIDDLE-BACK-EDGE, EDGE-BEHIND-EDGE from whole4-run.txt; Infento 1dc32b alone.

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
