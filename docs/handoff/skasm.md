# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## NEWEST, 12-28 17:44 (read first; it wins over everything below)

**P0 SKETCH-SLOT-CAP-FOLDS-IN is coded and on the landing branch.** Ticket filed (da0159d464), cause told to the lead, live2 asked.
- **Landing candidate: agent/skasm-land2 = 4c51d1aa96** (full worktree skasm-next): the old land2 (4a3ed3a5eb), then 446e316806 (a late pick put out the text lit by a right-click on its tile's rim; that test failed 3 times
  of 3 on vibe2 without it, not run yet with it), ba09a70c14 (the slot), 4c51d1aa96 (its drag test in steps). agent/skasm-slot (skasm-dev, sparse) is the slot alone. skasm-perp stands detached on it; its own branch is agent/skasm-after.
- **Code:** tools.rs `line_arc_chain_slot` (was `line_chain_slot`): lines and arcs piece by piece in the order picked; no TANGENT between the sides at a smooth joint, the solver implies it (equations.rs `slot_joints` ->
  `offset_joints`); the Ø on the cap of the first picked piece that ENDS free (none: the first that starts free). Chains with a spline keep the old path, its sign mended. sketch.rs: `SavedSketch` -> `unfold_slot_caps` turns a cap
  folded by the old tool round on loading (only: centred on the path's own end, ends on the two OffsetPair copies of the last curve, EQUAL to the other cap both ways).
- **live2 (relay 17:28, 17:39; hm1228-sk-slots t1, slotuser t1):** two tangent arcs +8 COINCIDENT +4 TANGENT +5 OFFSET, matched by a test. On the user's exact shape live's first width is 20, the ends run into each other and its Ø0.8
  then FAILS; ours makes the narrow slot (more than live, fine). To come: slotuser3 (narrow, then 4, 0.8, #w), slotuser2 (line + arc, a corner), which cap takes the Ø when both pieces end at the joint, a clockwise arc's left.
- **Tests:** sketch/tests/slot_chains.rs, scene `a_slot_over_two_tangent_arcs_rounds_both_ends_outwards`, model features_c.rs `a_slot_round_two_arcs_follows_its_width_variable` and `a_saved_slot_with_a_folded_cap_opens_with_its_part`.
  ymini 17:41, tree ba09a70c14: sketch lib 82 ok, tests 315 ok, 1 red: `a_dragged_path_keeps_its_caps_outside` ("solved and at the target" false after one pull of about 7 mm; which half is not known). The rewritten one says the state and the
  place; NOT RUN yet. If the end doesn't follow the pointer, look at `Sketch::drag` with a slot on the path before landing: a user's drag would do the same. Scene, model and app tests of the slot: no result yet.
  Still to do: check by hand that each test fails without its fix.
- **The user's document** (Sketch 1, Extrude 1 takes two regions: the slot and the disc of the circle they drew on the folded end): NOT checked yet. Regions are found again by their curves when a cap turns round, so it should keep its
  part; that is an expectation. Copy and script on vibe2 ~/agents/skasm-pr/clip700 (mode 700): `check.sh CLI` prints volume and status as saved, at wall_thickness 1.4, 0.5 and back 0.8; compare an old CLI (~/target-watch/debug/noshape-cli,
  look at its date) with one built from land2. If its part changes or a feature fails: don't mend where another curve lies on the cap. The lead wants two lines when it's queued: is the saved sketch right after the update, or what must the user do.

**Runs (units; waiters in the background):**
- skasm-mac (ymini, slotmac.sh -> slotmac.txt, started on ba09a70c14): sketch, scene, model features_c, 92 takes, app tests whole, clippy; ends with MACALL. One ticket per Mac (lead 17:42: either Mac may be used). Afterwards start it again for
  4c51d1aa96 (at least the sketch crate). Compare its TAKES part with st1-run.txt by cmpt.py: none worse.
- skasm-v2 (vibe2, land1's tree): app tests killed at 17:37 after 910 ok (143, memory), one red (the text's tile, see above); 605 takes still playing; ops/model building; then NEG (two tests must FAIL).
- skasm-v2b starts when v2 ends and takes skasm-next's crates as they are then (sketch, scene, part-studio-ui; not crates/model: copy crates/model/tests/features_c.rs to vibe2 ~/agents/skasm-next/src once v2's build B is done).
  v2b.host.sh now also runs the app tests no run finished, scene, model features_c, clippy of three crates. If ymini is green first, v2b is a second copy: stop it.
- Spark's slot run is cancelled (nothing of it left there). skasm-pr's probe (s175, s185) was replaced by the slot's tests: start pr.sh again when the slot is done. br3/br4/br6/tick/whole4 as below.
- **Land by 20:00 UTC:** green as above -> from skasm-next `NOSHAPE_LAND_QUEUE_HOST=vibe2 bash tools/tiers/land.sh`, sha to the lead, landdocs.py, one line to qa.

SKETCH-POINT-PLUMB-WITH-CORNER has a rule now (relay 17:03: the part's CORNER lit in passing, not the edge); code it after plumbcorner5.

## 12-28 17:10 (where the section above differs, that one holds)

**P0 from the user, first of all: SKETCH-SLOT-CAP-FOLDS-IN** (brief: /root/lead-scratch/relay/skasm-slot-cap-1228.md; ticket not filed yet, I file it; the lead wants the cause in two lines once it's coded). For the 05:00 UTC release of 12-29.
- **Cause (read in the code, seen in the user's sketch, no test run yet):** `Sketch::slot_chains`, crates/sketch/src/tools.rs, the branch for chains with an arc or a spline in them (lines alone go through `line_chain_slot` and are right; one curve alone through `slot_around`, right). For the chain's END (`at_start` false) the tangent's sign is turned twice, so `out_dir` points into the chain and the end cap is always made the inner half. It is the cap that carries the Ø. No test covers a chain with an arc.
- **Second fault there:** the open chain's sides are held only by OffsetPair and Equal (their Distance removed), no Tangent to the caps, so a side's end can slide round the cap when the width changes.
- **Plan:** (1) make `line_chain_slot` take arcs too: per piece and side a line or an arc with its own centre point, `Offset { reference: end_cap, curve, master_ref: pn, master, side }` (arc: +1 outside, -1 inside; left of an arc run forward is its inside), joints Coincident, Tangent between the sides at a tangent joint with an arc (else crossing inside, arc round the vertex outside, as for lines), caps from right side to left at the end, sides `clockwise` as their source. Refuse where r - h <= 0. (2) Chains with a spline stay in the old branch with the sign mended: out = -tangent at the start, +tangent at the end, along the chain. (3) A saved folded cap: put right on loading, only with the old tool's fingerprint: arc whose centre id is an endpoint of a curve, its ends the ends of two copies that are OffsetPairs of the chain, Equal to the other cap twice (a,b and b,a), bulging into the chain; swap start and end. `Sketch` derives Deserialize (crates/sketch/src/sketch.rs:68), no load hook exists yet. (4) Tests as in the brief (four drawing directions, arcs under/exactly/over 180, line + arc, closed path, width changed twice and by a variable, both caps, region area = length x width + circle). (5) Ask live2 in REQUESTS.md: the same synthetic sketch, cap shape and constraints before and after a width change.
- **The user's sketch** (PRIVATE; my copy /root/keep/skasm-clip/clip.noshape, mode 700, reader rd.py there: `python3 -I rd.py features/7/`): features/7 "Sketch 1": arc 7 centre 4 (0, 0) r15 from (15, 0) to (-15, 0) mm, clockwise flag; arc 10 centre 8 (-1.557, 0) from 9 (-16.972, 6.041) to 5, Tangent; sides 13, 18 round 8 and 15, 20 round 4; caps 21 (centre 9, right) and 22 (centre 6, start 14 (-14.6, 0), end 19 (-15.4, 0): the upper half, folded; outside is below); Equal 21-22 and 22-21, Ø 0.8 on 22. The user has since worked round it: circle 28 r0.4 on that end, and features/11 with a right outline swept. Putting the cap right on loading must leave those features working (check on a copy here or on vibe2 only).

**Landing for 20:00 UTC: agent/skasm-land2 = 4a3ed3a5eb** (checked out in skasm-next; land1 95efbdc1ed without 03e0d95bf5, which bent the profile's free arc inward at s175 and made s170 worse, because rim pulls are turned into Point handles). Units: skasm-v2 (land1's binary; so far solver lib, scene, clippy green, the one red solver test is that commit's own; takes, UI, ops/model, NEG running; its solver source is land2's from build B on), then skasm-v2b by itself (land2: build, solver tests, sketch UI tests, 81 takes with drags and arcs, clippy; v2b.txt, land2-takes.txt). Both green and `cmpt.py st1-run.txt` of cand-takes.txt and land2-takes.txt none worse: land from skasm-next, sha to the lead (s175 not fixed, ticket stays open), docs with landdocs.py (already changed for that). The slot fix goes on top or alone, whichever is ready first.
- skasm-pr (vibe2 agents/skasm-pr, waits for the build slot): a probe of s175 and s185 with prints; pr.txt. After the slot: mend 03e0d95bf5 (only for a point the user pulls, the kept fillet's arc end held), and s185 (a free arc's rim pull moves nothing: ticket text SKETCH-PROFILE-FREE-ARC-PULL is in landdocs.py).
- agent/skasm-second has linetile on top now (90c1340809; live2's hm1228-sk-tilerows t1 confirms it), not built; its copy of 03e0d95bf5 (0765763820) must come out or be mended before it lands.

## Before that, 12-28 16:12 (read this first; where it differs from the sections below, it wins)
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

## 12-28 15:37 (read first; it wins over everything below)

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
