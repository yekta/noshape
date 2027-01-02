# core: state

(09:37 01-02 UTC. Older notes: docs/handoff/archive/core.md, newest on top. Every run and log: STATE.md in /root/core-scratch/off and /root/core-scratch/p47, newest at the end.)

## First now
- **core-tip 3fc93a6540** (drill tips in moved and patterned parts; Fillet's rare crash): bool's gate runs on exactly this commit, its own tests run on spark (off/tip-test.log). To be queued by 12:30 on 01-02, for today's release. Left: the saved documents, the cost, the 300 repeats with the cure.
- **Part ids, for 0.4.130 (queued by 00:30, landed by 02:00 on 01-03), branch core-derive2, two commits, not compiled yet:**
  - 98b5d5f5e3: every feature that makes parts keeps the number of each by what it is made from (`Feature::part_numbers`, model-data/src/part_numbers.rs). The list is read from the state before the first change that can move parts and stored with that change (ops/src/part_numbers.rs); opening writes nothing and no saved reference is rewritten.
  - 7c6c15b23e: the same for Derived, and a studio derived from a changed one notes its parts in the same change.
  - Left: compile (spark, core-der-check), tests, qa's `family.sh <program> core`, the time on large documents (`core-keep/der/time.sh`), the saved documents (`docs.sh`), the form of the ids to look and psui.
- **Box fixes 2, 5, B4, d, B6:** branch core-box2 (worktree core-boxr), one commit each, B6 last; full tests wait on spark (off/boxset-step6.log). B5 is in the land queue.
- **Box 1's picks:** the first quarter has no pick that goes from Ok to an error (3 mm whole, 1 mm three quarters); the second waits on spark, two more by 15:00.

## Then
- **Builds waiting on the Macs, a worktree each:** core-loft 0353564dd2 (Shell of a loft; its sha goes to bool), core-booloff 25489fead3 (Subtract with Offset), core-hollow 730cfcc18c (a Fillet that breaks into a hollow), core-roundwall 8d2b618e3c.
- **Piece names (core-piecemark):** on top of bool's B7 once that is on main: relay/piece-names-0102.md.
- **IMPORT-ALLOW-FAULTY-PARTS goes to look:** branch core-faulty ba69bbf4d2, state in /root/core-scratch/off/faulty/NOTE-look.md.
- **core-regionsplit** 79f8ecfd1e (EXTRUDE-SPLIT-COPY-ONE-LOOP, sliver regions): not compiled; its build is to be queued again.
- **core-step** 9786bd6468 (STEP import, small loft, loft surface, guided lofts): documents, then four landings.
- The Infento document is to be translated again (Extrude 52); qa gets old and new files first.
- Every opening check compares bodies and places as well: /root/keep/core/opencheck.py.

## Landed since 12-28
- The fillet cures for 0.4.124, last the fins' mend (5b319c775d, the release commit). Every body they change: ticket FILLET-BODIES-CHANGED-0124.
- Sketch Offset: a cut, split or filleted copy takes a new distance and the original stays (OFFSET-EDIT-KEEPS-THE-ORIGINAL), and the sketch keeps its freedom count after it (b7b83c55).
- The app's test of a typed Offset distance (54703999a0). The Shell stack is reverted (a2efa1b6dd).

## In 0.4.126
1. **P0 PREVIEW-REBUILD-CRASH-IMPELLER** landed at 14:35 on 12-31: 53886cfd2e (patch 0059, the library is on vibe2, here, both Macs and spark) and f473fd29b8. CI run 52983076614 on it at 15:21: Linux build, release build, Test 2 and 3 green; Linux Test 1, macOS and Windows still running, nothing failed. Red because of the library: `cd /root/core-scratch/off/occt59 && bash go.sh back`, then tell the lead. `go.sh`, the kit59 folders and the `.pre0059` libraries stay until the lead says 0.4.126 is published. qa's crash runs of app0059: 26 clean; five more on qa's own app are to come.

## For the release after 0.4.127
2. **core-second c6a564d9ac** (on main 78a73135af). ad3164c362 is green on the Mac (model 963, model-core 182); 0ae890998b (C++), a7346d7718 and c6a564d9ac wait for their tests (off/sec30t.log). Ticks FILLET-IMPELLER-TWICE-AS-SLOW, FILLET-SECOND-BUILD-COSTS, FILLET-STUB-PAST-INNER-FACE, FILLET-BALL-ON-THE-AXIS-MINUTES, FILLET-TIP-PAST-A-NARROW-FLAT, FILLET-RUNS-ON-ALONG-SEAM and the five STRETCH-MISSING rows.
   - **1,196 named picks of a7346d7718 against main (off/pkr/first27.jsonl):** 386 newly Ok, 106 from Ok to refused. Each of the 106 is shown to be a wrong, hanging body on main; the list goes to the lead by name. Every newly building group is checked by hand volume, ball check or sections. c6a564d9ac gives back 8 picks (c2-opt-shell-outward-hole-last, crash957-after-del-sk4) and rounds every outer wall of a thin open box; to be confirmed by off/pk-boss-3.log, which runs the same picks.
   - Since 122de76334: a face beside a curved wall builds again (the three picks of bushing2-0-joshua and cf-lighten), a concave round hanging over another's cut is refused, sprockets' slower rounds are cured. 24dce2987e is green on the Mac (model 959, model-core 182, clippy 0).
   - **Slow refusals cured (feaeb214a4):** 903 picks on a Mac, no result changed. Just over the limit: c2-valve-config face (0.8694,47.6923,6.5003) with propagation, 3 mm, 1.17 to 2.37 s, and the allowed socket face (0,-1.5,2.912) with propagation, 1 mm, 0.51 to 1.13 s. The lead expects to accept both.
   - **Two newly building picks were wrong, both cured:** cli-delete-crash face (60,20.265,11.3648), 1 and 3 mm (the foot round of a 0.1 mm high round pin hung over the rim's round; only feet between flat faces were checked), and cli-suppress-stall edges (7.4512,34.0748,±20), 1 mm (the round cut a 0.1 mm deep dish's floor free and the build dropped it).
   - Replays of e08312b82c against main, 34,170 picks each: 3 mm 105 lost, 216 newly Ok, 138 other bodies; 1 mm 47 lost, 183 newly Ok, 139 other bodies. About 80 of the 105 are main's rounds that hang over a narrow ring; 0f5d4d349d builds them as main again (to be confirmed by sec26). Each group of the same shape is checked: 3 mm done but six (off/q3.log), 1 mm running (off/q1.log).
   - Wrong on both builds: c2-housing-draft face (-12.36,-13.2115,1.779) alone, 1 mm: a lip hangs over a shelf that narrows to nothing (0.04 mm³ before, 0.16 now).
   - Left: those picks and tests, then the full replays at 3 and 1 mm (`bash /root/core-scratch/off/go30.sh`, then re-chain core-cutsw after pk30-1), the rest of the x86 picks (off/pkx18b.sh), then one report to the lead. bool's gate starts on the lead's word.
   - Nearly equal bodies at 3 mm (362 picks, x86): compared face by face with main, the largest difference in area is 0.0007 mm². The same at 1 mm is running (off/f23/near1.log), and a ball check of one pick per group (off/ball1.log).
   - The whole 3 mm replay of 01a1ddd88e: 33,410 picks, 31 lost, all allowed by name; 206 newly Ok, each group checked (STATE.md); 133 bodies changed, judged.
   - **For a ruling (1 mm, main's body has a round hanging in the air):** draft-pool-hang-2133 and -b184 face (35.0154,-1.3388,3), clamp-guillem faces (92.5|7.5,-7,8), (-27.5,0,23.0634), cli-suppress-stall face (1,-39.431,-0.569). Also crash957 face (38.8131,20.5,-5.4385), cov2 face (359.3299,4,19.3299) at 3 mm and cli-draft-segv face (57.9193,19.8258,2.0984) at 1 mm.
   - cli-suppress-segv "Chamfer 4" now builds (accepted by name). Its Part 5 is 52217.9657 mm³ after Chamfer 3, main 52217.9533, by hand 52217.9529: 0.013 mm³ whose cause is inferred, not proven.
   - Open: motor-mount-jack face (0,0,-3) at 1 mm (refused once; a second refusal is a red for me), and every pick at 3 and 1 mm against main (runs core-pk-sec9-*, core-pk-secbase-*).
   - **Picks that go from working to refused: 32, each face with propagation off and on, mirrored and repeated counterparts tried on both builds. These 32 are allowed by name.**
     | radius | document | faces | picks | before (0.4.124) | ruling |
     |---|---|---|---|---|---|
     | 1 mm | c2-config-parts-screws, last tab | (1.299,-0.75,2.912), (-1.299,0.75,2.912), (-1.299,-0.75,2.912), (1.299,0.75,2.912), (0,-1.5,2.912), (0,1.5,2.912) | 12 | four flat stubs; live refuses it | FILLET-SOCKET-WALL-MAY-REFUSE |
     | 1 mm | c2-housing-draft | (-12.36,13.2115,1.779) | 2 | a picked 8 mm edge stays sharp | FILLET-DRAFTED-TOP-MAY-REFUSE |
     | 3 mm | neg972-before-mirror | (8.3461,20,10), (-8.3461,20,10), (8.3461,-20,10), (-8.3461,-20,10), (31.6539,20,10), (-31.6539,20,10), (31.6539,-20,10), (-31.6539,-20,10) | 16 | corners half sharp, 36.4 mm³ missing; live refuses it | FILLET-LOW-WALL-MAY-REFUSE |
     | 3 mm | cf-transform-pattern | (5.548,-37.5958,27.5) | 2 | a fin 1 mm high; live refuses it | FILLET-LOW-WALL-MAY-REFUSE |

     Counterparts that aren't lost: c2-housing-draft's other three corners (12.36,13.2115), (12.36,-13.2115), (-12.36,-13.2115) build before and after, with a wrong body in both; cf-transform-pattern's copy (5.548,-40.8414,27.5) fails in 0.4.124 too.
     The rulings are extended to 0.4.127 (3372a5a3fc). In 0.4.128 the socket picks must refuse within 0.3 s of 0.4.124's time.
   - **16 more, found by the whole 3 mm replay. Three are cured, thirteen may refuse (FILLET-WRONG-BODY-MAY-REFUSE, 71254433f1).**
     - Cured, with tests, in b7f27b501d: clamp-guillem edges (0|-55,-13,40) with propagation (38.3645 mm³, by hand 38.3596, main 38.6283) and c2-rib-wrap edge (2.8393,-15.1623,45.5934) with propagation (main's 2.6264 mm³ again).
     - May refuse: cli-delete-crash edges (16.25,25.9825,±1.9393), (23.7853,25.9603,±1.9393) alone; c2-config-parts-linear-rail faces (-50|-30|-10,0,3), off and on; c2-rib-wrap face (-11.8831,-11.6993,35.0128), off and on; c2-config-parts-sprockets edge (-2.3275,19.5243,0) alone.
     - **Also may refuse (f04cde01dc), x86 only:** cf-parameter-pattern faces (20.8816|25.8816,15,6) and (23.3816,12.5|17.5,6), 3 mm, off and on: main cuts a groove into the plate beside the boss. The ruling's condition is met: v0.4.123 and v0.4.125 (x86) refuse all four, off and on, 16 of 16 picks. Live is asked with a made-up shape (hm0101-lowboss): if it builds, a P1 for core; if it refuses, a note in the ruling.
     - **v0.4.123 checked:** all thirteen give the same wrong or unchanged body there as on main (+16.7497, -1.0900, -1.6630, 0.0000 mm³), and the four edges at 1 mm the same hanging bar (+1.5800 mm³). None was ever right.
     - Live refuses the rail's hole and the rib's post at 3 mm too (local shapes rebuilt from numbers), noted in the ruling. At 0.5 mm the letter's foot corners differ: FILLET-FOOT-CORNER-ON-A-SHAFT (P2).
   - Two faults of the cures themselves, found by their tests, are corrected and green: a foot on a cylinder's seam with propagation on (now 0.3898 mm³, by hand the same), and a wrapped letter's foot cut on its curved wall at one end only (2.6247 mm³, 13 faces).
   - **Newly building, 3 mm:** cf-transform-pattern (35.8476,-26.7266,12.3495); draft-pool-hang-2133 (20,19.9466,10.5572) and, with propagation, (31.8388,33.444,13.5554); c2-extension-spring edges (-0.728,0.5,3) and (10.8019,0.5,1.8298) with propagation, with slivers (FILLET-SPRING-END-SLIVERS).
   - **Other body, checked against exact numbers:** draft-pool-hang-2133 and -b184, corner face (1.1428,40.8572), 3 mm: -183.96 mm³ (exact -183.94, before -10.99); their hole face (20,-19.95): nearer the exact round than before.
   - **Other body, still wrong:** c2-config-parts-screws edge (-1.7321,0,3), 1 and 3 mm with propagation: wrong in 0.4.124, wrong in another way now (P1 FILLET-SOCKET-EDGE-ENDS).
   - **Saved fillets with propagation off:** 4 of 217, in 3 of about 220 documents: c2-body-draft-naming "Fillet 1", c2-impeller-loft "Fillet 1" and "Fillet Stevenrohr zum Halter", c2-surf-workshop-pipe "Fillet - Inner". None changes.
   - **Private documents (bool's walk):** no body changes in AppleWatchDock, dock, hat8, hat15, hat15b, macmini-m6, rack and rack2. goggles-1227 isn't walked yet; bool does it.
   - Saved documents whose body changes: cli-suppress-segv "Chamfer 4" now builds; draft-pool-hang-2133 by 0.01 mm³; draft-pool-hang-b184 by two edges and under 0.0003 mm³; bop-pairs-gpf-5267 Part Studio 1 "Shell 4" (Part 6) 13198.5581 to 13205.7863 mm³, 25 to 23 faces, right now and wrong before (Mirror 9 and Linear pattern 5 carry it), its Shell step 17.4 to 18.8 s of processor time instead of 9.6 to 10.3; allowed (DECISIONS SHELL-WALL-CUT-SQUARE-5267, SHELL-5267-SLOWER: before 0.4.127 is cut it is back to main's time, or shown to build with a 20 s limit).
   - **P1s with cure and test written, waiting for the Macs** (each its own commit; each then every pick at 1 and 3 mm against core-second with pk2.py and pkdiff.py in /root/core-scratch/off, every pick that goes from working to refused by name to the lead):
     | run | carries |
     |---|---|
     | ymini: core-led15 | FILLET-SEAM-BESIDE-A-CURVED-WALL. led14: right as live, 963 model tests pass, only the new test counted its edges wrongly; corrected |
     | ymini: core-cuts, -cutsb, -cutsc | SPEED-ASM-OPEN: tests on the new base, opening times in turns, features and parts of the saved documents |
     | ymini: core-sharp4 | FILLET-PICKED-EDGE-LEFT-SHARP; on top of it FILLET-ROUND-WALL-ON-ITS-TANGENT-PLANE (`.lugb.patch`, off/lugb), checked against live, with tests for mirrored and repeated lugs |
     | ymini: core-pk-sharp-3, -1 | the picks with the sharp-edge guard |
     | ymini2: core-pk-boss-3, -1 | FILLET-FOOT-ONE-SIDE (P1: a round boss as wide as its plate, Ok with up to 50,210 mm³ cut away) and variable rounds along closed outlines, five commits on core-foot9. All its tests are green (model 954, model-core 191, kernel 806, clippy 0); these are its picks |
     | ymini2: core-low5 | FILLET-LOW-POCKET-WALL, FILLET-SOCKET-EDGE-ENDS, FILLET-POCKET-WALL-FLAT-STRIPS, FILLET-WALL-OF-A-DRAFTED-POCKET, FILLET-SOCKET-WALL-WIDE-COUNTERSINK (live is right by hand: 133.7917 and 133.848 mm³). FILLET-LOW-RIB-WALL is green and committed alone: 2ae718defe, lands after core-second once its picks are clean |
     | ymini2: core-mend | FILLET-ROUND-WITH-A-STRETCH-MISSING on core-mend: at a helical groove's bottom OCCT leaves out a 0.15 mm edge and ends everything at one loose corner. The edge is put back (new corner_edges.cpp), and a sprocket tooth's round keeps the arcs OCCT collapsed to a point; 06a5967242, three commits, run queued on ymini2. Live gives the groove +0.417 / +1.499 / +3.036 mm³ at 0.5 / 1 / 1.5 mm, ours with the cure +0.445 / +1.674: the difference is to be explained first. Needs bool's gate |
     | ymini: core-cap | FILLET-END-CAP-HUGE-VOLUME (P1), branch core-cap in worktree core-boss |
     | ymini2: core-slit, core-slitd | INFENTO-EXTRUDE-51-SLIT-ARC (P1, lead 01-01), branch core-slit on main, in worktree core-cuts: an arc several holes lie on is cut out of the outline as a line already was, and regions that differ only by slivers unite. The sketch crate's tests pass (473). slitx: the three crates' tests, and the new tests against main's code; slitd: every saved document against main |

**After core-second, in this order (lead 01-01):**
   1. Patterns: landed and green (7967f108f0, 11477a9baf). What is left of the time is SPEED-VALIDITY-CHECK-LARGE-FACES (P2).
   2. core-step (worktree core-dip, f32e1ce3dc on 2ee0125635), four commits that land one by one, each with bool's gate: 4fdb44bbd7 STEP-IMPORT-REFUSED-FOR-A-TINY-FACE, 7af9cb8f03 LOFT-UNDER-A-MILLIMETRE-INSIDE-OUT, b30350a1b7 LOFT-SPACING-OF-THE-PROFILES, f32e1ce3dc LOFT-GUIDES-DROPPED-IN-A-FEATURE-STUDIO and LOFT-GUIDED-SOLID-THREE-PROFILES (never compiled yet; run off/loftrun2.log). Live's rule for the profiles' spacing is found: step = mean − least + least²/mean of the distances at the quarters of each side; it gives eight made-up lofts to 4e-7. 35 lofts of 25 saved documents are the same as on main, the moved ones are listed in STATE.md with live's numbers.
   3. INFENTO-EXTRUDE-51-SLIT-ARC: c5ac233c is in the land queue (worktree core-slitland). On top of it 30d88945d3 makes the renamed edges and corners lead to the same place (run off/nam2.log); it lands second, before the next release. **If the next release uses 0.4.126's crates/sketch again, the change to regions.rs in c5ac233c goes on top.** Infento is translated again once qa has given its verdict on 0.4.127, then tell qa.
   4. **core-wall** 4decc2d3e9 (worktree core-plate): nothing since c053b21b80 is built. Its first run had 256 green and 8 red tests, all eight cured since; run off/wall4.log on vibe2. Before landing: on top of core-second, one commit per fix:
      - FILLET-FACE-BESIDE-CURVED-WALL. Live's rule: the rim's ball rolls round the foot's cylinder at the bottom (-93.909 mm³ with a 10 mm post, by hand the same), and in the notch between the post and the rim's own round where the post goes on (-74.917). A single rim ends on the post (-34.2726). Ticket text: off/wall-ticket.md.
      - FILLET-SHALLOW-EDGE-IGNORED. The first pass succeeded and left the edge sharp, so the cure never ran; it is now tried there.
      - FILLET-BREAKS-INTO-A-HOLLOW, rounds and chamfers: refused where the blend's foot lies outside the body (new thin_wall.rs). Live refuses too, from R 10.2426 mm.
      - 6fda8bee79, 871c939eeb, f6abe1ee9d: FILLET-VARIABLE-CLOSED-LOOP and FILLET-VARIABLE-END-RADIUS-RUNS-ON: one law all the way round.
      - 64bcef2ab0: FILLET-PIN-FOOT-HANGS-OVER, the test only. Live refuses a round on a ring too narrow for two of them; the wider rule of e08312b82c gives live's answer in all nine cases. 0f5d4d349d narrowed it: widen it again when this is rebased. About 80 picks then go from Ok to refused, for the lead to rule.
   5. core-plate's own three: FILLET-UNDER-PLATE-ONE-ROUNDED-CORNER, FILLET-CONE-WALL-ROUND, FILLET-LOW-BOSS-FOOT-CORNERS: tests in the same run, then picks. FILLET-TOP-BETWEEN-DRAFTED-WALLS is parked on branch core-lug (e01c18ce9d).

## The rest of the fillet stack, each on the one before
3. **core-ledge** 084ce0f96a (worktree core-arcc): the lead's three P1s of 12-30, FILLET-LEDGE-CUT-OFF, -RUN-ON-CUT-BY-ANOTHER-FACE, -INTO-AN-EARLIER-ROUNDS-SEAM, -CORNER-BESIDE-THIN-WALL, BOOLEAN-INTERSECT-THREE-PARTS, BOOLEAN-SUBTRACT-OFFSET-DROPPED, five of Infento's failures. Three red tests in run led6, all three changed since and not committed: a crease that runs out at 1 mm (its loft is only approximated: run led7 on ymini2 tries a finer tolerance), a lost edge name, Subtract's offset at 9.9 mm.
4. **core-ps4** 45006d0181 (branch): FILLET-LOST-SINCE-113, -FOOT-ONE-SIDE, INFENTO-1DC32B-PARTS, BLEND-SCALED-NOT-CHECKED, patterns, Move face, thin walls, FILLET-ROUND-OVER-SMALL-TOP. Not built on this base.
5. **core-ofil8** 419b0c6f4f (worktree core-cand): fillets of open bodies, joints, corners, slanted tabs, a round behind a thin rib. Runs of14a and of14b (ymini, after the P0's) build and test it.
   - A rail edge at 0.1 mm goes from a wrong round to an error (RAIL-EDGE-FILLET-SMALL stays open).
   - The inside-out check without the volume (928560347e, for SPEED-ASM-OPEN): 220 saved documents, none differs; no wrongly kept solid in 1050 checks. Needs bool's gate.
   - FILLET-SEAM-BESIDE-A-CURVED-WALL: cause found (cuts a full turn off along a bowed round), cure uncommitted in core-arcc, run core-led14 on ymini. All three written cures (this, the low walls and socket edge, the round beside a round wall) have tests that check live's volume, faces and edges.
Plan: one replay of all picks and saved documents on the tip instead of one per change.
8. **core-cuts** 5941ba1c07 (now on main dbf5b1d185, not on core-second; lead 12-31 23:30), SPEED-ASM-OPEN, two commits. If bool's Shell candidate lands first, it goes on top of that.
   - First commit: the search for the nearest point on a face, 2.3 times faster (crates/kernel/cpp/geom.cpp `face_project_point`, used by every fillet, not only this one).
   - Second commit: a cut by many tools that leaves loose pieces of them or a body cut into itself is done right (crates/kernel/cpp/boolean.cpp `op_boolean`), with its test in crates/kernel/tests/boolean_groups.rs.
   - **crates/brep: not touched. Shared Boolean code: touched (`op_boolean`). So it needs bool's gate**; the sha goes to the lead when the times and the list of changed features are in.
   - Recorded cuts of the gear assembly: 79.5 to 43.2 s of processor time. Three of them change their body: 38cf0bf45f5aa690 112265.3923 to 114038.9960 mm³, fc71a2b95ef55405 22539.9284 to 22540.0431, cdefde6e6cfca9f2 22539.3164 to 22539.4057. All three were broken before; accepted by name. Checked with sample points against the plate and its tools: 38cf0bf45f5aa690 is right now (0 of 52,736 wrong; main's was up to 20.6 mm off), fc71a2b95ef55405 right in both, cdefde6e6cfca9f2 broken in both.
   - Opening times in turns on a Mac: asm-scissor-lift 30.1 to 25.1 s, asm-infento-subs 10.0 s on both; no part is placed differently.
   - Scissor lift's saved features differ in 12 places. Replace face 3 of studio 0139f2 builds now as in live (3258.29 mm³); two plates of 0da59a change by 50 mm³, which one is right is open (off/cutsw.log).

## The sketch line
- **core-free2** 92062db34f (worktree core-ofsreach): Offset's click past a line's end, live's rule for a click between a line and a circle, a free sharp chain's new distance, dragging a line by its body. All its tests, 252 recordings and 220 saved documents were green before the last rebase; since then only the sketch tests and clippy have run. Lands only after qa's replay of the clicks.

## Known differences from live
- In a split copy whose middle piece is deleted, live moves only the piece that holds the dimension; ours moves every piece. On an open spline live's original moves a little too, ours never does (DECISIONS).
- A new distance on a free closed chain: live's side changes from edit to edit, ours keeps the original (P3 SKETCH-OFFSET-EDIT-FREE-SIDES).
- Two rounds over a square end wall: live refuses above the wall's width, ours builds them where the body is right.

## Waiting for live2
- Chamfer 5.9, 6.1, 8 mm and Fillet 10.2, 10.3 mm beside a shelled wall (REQUESTS.md, core 13:59 01-01).
- Which pieces an Extrude keeps when a straight-sided copy splits (EXTRUDE-SPLIT-COPY-ONE-LOOP). For splines it's settled: ours stays as it is.

## After 0.4.124
- PATTERN-RIB-LOSES-ROUNDS: add the time of dock's Halka Rib Dizisi (0.80 to 2.26 s) as P2. FILLET-VARIABLE-RUN-LOOSE-END, INFENTO-MORE-ERRORS, SPEED-ASM-OPEN, SPEED-IMPELLER; Offset's P3s. Delete the branches core-cand124, core-revert-tied and core-revert-0120.

## Rules learnt
- A mesh or an algorithm of OCCT can be stopped between any two steps (a cancelled preview): what it leaves half made must not be read afterwards.
- Work limits of a fillet's tries, counted on all threads: ThirdUnpicked 260k, ThirdUnpickedSquare 125k, ROLL_OFF 20k, ROLLED_OFF 75k.
- OCCT carries a round on past a corner of up to 5.73 degrees; live stops from 0.1. Our own smooth limit is 1.15.
- `working_scale()` is 1000 (mm). A body valid in metres can still have a face that takes no mesh: test the mesh, not only `is_valid`.
- Ball stations at even parameters crowd in tight corners and the lofted tool strays; even arc lengths fix it.
- With Reapply features a pattern counts a sketch as a feature that ran (std patternUtils).
- A sparse worktree leaves tests/ui-parity out: `an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it` then fails on every host. Write the file from git first.
- OCCT's round in metres makes one corner of two a strip's width apart on a lofted part's rim; at the working scale it is one clean face.
- On spark a `timeout` around the cargo wrapper counts its wait: `~/bin/slot ~/bin/capped nice -n 10 timeout 1140 cargo …`.
- OCCT keeps a variable round's law by length but reads it at the parameter of the B-spline it joins the edges to: with a spline edge the radii move (`laws_at_spine_parameter`).
- Macs and x86 give slightly different fillets for some picks: judge bool's gate lines on x86.
- Compare a fillet's volume change with its mesh's change: a shape's own volume can be wrong by 100 cm3. On walls that curve the mesh's own error is up to 30 mm3.
- A round comes through a thin wall when its radius is above 3.414 times the thickness; live refuses it there. live refuses a collar's round only when nothing of the top is left and the collar touches the flats.

## How to run
- `NOSHAPE_RB_ONLY=1 NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; other env prefixes don't reach the host. Long jobs as a systemd unit that writes an ENDED marker.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep.
- Gates: model-core only: parity, model-core --lib, model --test all. Fillet builders: also kernel tests, g++-13 (`core-scratch/g13/g.sh`), shapes, picks, bool's gate.
