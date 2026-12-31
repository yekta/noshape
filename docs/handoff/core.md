# core: state

(17:35 12-31 UTC. Older notes: docs/handoff/archive/core.md, newest on top. Every run and log: STATE.md in /root/core-scratch/off and /root/core-scratch/p47, newest at the end.)

## Landed since 12-28
- The fillet cures for 0.4.124, last the fins' mend (5b319c775d, the release commit). Every body they change: ticket FILLET-BODIES-CHANGED-0124.
- Sketch Offset: a cut, split or filleted copy takes a new distance and the original stays (OFFSET-EDIT-KEEPS-THE-ORIGINAL), and the sketch keeps its freedom count after it (b7b83c55).
- The app's test of a typed Offset distance (54703999a0). The Shell stack is reverted (a2efa1b6dd).

## In 0.4.126
1. **P0 PREVIEW-REBUILD-CRASH-IMPELLER** landed at 14:35 on 12-31: 53886cfd2e (patch 0059, the library is on vibe2, here, both Macs and spark) and f473fd29b8. CI run 52983076614 on it at 15:21: Linux build, release build, Test 2 and 3 green; Linux Test 1, macOS and Windows still running, nothing failed. Red because of the library: `cd /root/core-scratch/off/occt59 && bash go.sh back`, then tell the lead. `go.sh`, the kit59 folders and the `.pre0059` libraries stay until the lead says 0.4.126 is published. qa's crash runs of app0059: 26 clean; five more on qa's own app are to come.

## For 0.4.127
2. **core-second** 32595fb72c (13 commits) plus the test 9c20b09943 (branch core-dip, green on vibe2): FILLET-IMPELLER-TWICE-AS-SLOW, FILLET-SECOND-BUILD-COSTS, FILLET-STUB-PAST-INNER-FACE, FILLET-TIP-PAST-A-NARROW-FLAT. bool's gate runs on 32595fb72c.
   - **Picks that go from working to refused: 32, each face with propagation off and on, mirrored and repeated counterparts tried on both builds. All are allowed by name.**
     | radius | document | faces | picks | before (0.4.124) | ruling |
     |---|---|---|---|---|---|
     | 1 mm | c2-config-parts-screws, last tab | (1.299,-0.75,2.912), (-1.299,0.75,2.912), (-1.299,-0.75,2.912), (1.299,0.75,2.912), (0,-1.5,2.912), (0,1.5,2.912) | 12 | four flat stubs; live refuses it | FILLET-SOCKET-WALL-MAY-REFUSE |
     | 1 mm | c2-housing-draft | (-12.36,13.2115,1.779) | 2 | a picked 8 mm edge stays sharp | FILLET-DRAFTED-TOP-MAY-REFUSE |
     | 3 mm | neg972-before-mirror | (8.3461,20,10), (-8.3461,20,10), (8.3461,-20,10), (-8.3461,-20,10), (31.6539,20,10), (-31.6539,20,10), (31.6539,-20,10), (-31.6539,-20,10) | 16 | corners half sharp, 36.4 mm³ missing; live refuses it | FILLET-LOW-WALL-MAY-REFUSE |
     | 3 mm | cf-transform-pattern | (5.548,-37.5958,27.5) | 2 | a fin 1 mm high; live refuses it | FILLET-LOW-WALL-MAY-REFUSE |

     Counterparts that aren't lost: c2-housing-draft's other three corners (12.36,13.2115), (12.36,-13.2115), (-12.36,-13.2115) build before and after, with a wrong body in both; cf-transform-pattern's copy (5.548,-40.8414,27.5) fails in 0.4.124 too.
     The rulings are extended to 0.4.127 (3372a5a3fc). In 0.4.128 the socket picks must refuse within 0.3 s of 0.4.124's time.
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
     | ymini: core-foot9t | SPEED-ASM-OPEN: opening times of the gear assembly's studios and all saved documents. core-foot9b (kernel, model-core, model tests, clippy) is green |
     | ymini: core-sharp2 | FILLET-PICKED-EDGE-LEFT-SHARP; on top of it FILLET-ROUND-WALL-ON-ITS-TANGENT-PLANE (`.lugb.patch`, off/lugb), checked against live, with tests for mirrored and repeated lugs |
     | ymini: core-pk-sharp-3, -1 | the picks with the sharp-edge guard |
     | ymini2: core-lug4 | FILLET-TOP-BETWEEN-DRAFTED-WALLS (P1). lug3: all 996 other model tests pass, its own failed; cause found (the round wall's seam counted as an edge), corrected. core-second doesn't wait for it |
     | ymini2: core-boss2 | FILLET-FOOT-ONE-SIDE (P1: a round boss as wide as its plate, Ok with up to 50,210 mm³ cut away) and variable rounds along closed outlines, five commits on core-foot9 |
     | ymini2: core-low4 | FILLET-LOW-RIB-WALL, FILLET-LOW-POCKET-WALL (3 mm refused, as live), FILLET-SOCKET-EDGE-ENDS, FILLET-POCKET-WALL-FLAT-STRIPS, FILLET-WALL-OF-A-DRAFTED-POCKET (new P1). low3: 950 model tests pass, three of the new ones failed; corrected since. The low walls checked against live, with a test for two ribs (opposite walls, single edges). Touches boolean.cpp (`op_merge_on_surfaces`), so bool's gate |
     | ymini2: core-pk-sec8-3, -1 | the picks with core-second, the baseline |

## The rest of the fillet stack, each on the one before
3. **core-ledge** 084ce0f96a (worktree core-arcc): the lead's three P1s of 12-30, FILLET-LEDGE-CUT-OFF, -RUN-ON-CUT-BY-ANOTHER-FACE, -INTO-AN-EARLIER-ROUNDS-SEAM, -CORNER-BESIDE-THIN-WALL, BOOLEAN-INTERSECT-THREE-PARTS, BOOLEAN-SUBTRACT-OFFSET-DROPPED, five of Infento's failures. Three red tests in run led6, all three changed since and not committed: a crease that runs out at 1 mm (its loft is only approximated: run led7 on ymini2 tries a finer tolerance), a lost edge name, Subtract's offset at 9.9 mm.
4. **core-ps4** 45006d0181 (branch): FILLET-LOST-SINCE-113, -FOOT-ONE-SIDE, INFENTO-1DC32B-PARTS, BLEND-SCALED-NOT-CHECKED, patterns, Move face, thin walls, FILLET-ROUND-OVER-SMALL-TOP. Not built on this base.
5. **core-ofil8** 419b0c6f4f (worktree core-cand): fillets of open bodies, joints, corners, slanted tabs, a round behind a thin rib. Runs of14a and of14b (ymini, after the P0's) build and test it.
   - A rail edge at 0.1 mm goes from a wrong round to an error (RAIL-EDGE-FILLET-SMALL stays open).
   - The inside-out check without the volume (928560347e, for SPEED-ASM-OPEN): 220 saved documents, none differs; no wrongly kept solid in 1050 checks. Needs bool's gate.
   - FILLET-SEAM-BESIDE-A-CURVED-WALL: cause found (cuts a full turn off along a bowed round), cure uncommitted in core-arcc, run core-led14 on ymini. All three written cures (this, the low walls and socket edge, the round beside a round wall) have tests that check live's volume, faces and edges.
Plan: one replay of all picks and saved documents on the tip instead of one per change.
8. **core-cuts** bea68dc3ef (core-foot9 rebased on main 1f0faa67d0, same sources), SPEED-ASM-OPEN: ready, two commits, lands right after core-second (2.) and before core-ledge (3.).
   - First commit: the search for the nearest point on a face, 2.3 times faster (crates/kernel/cpp/geom.cpp `face_project_point`, used by every fillet, not only this one).
   - Second commit: a cut by many tools that leaves loose pieces of them or a body cut into itself is done right (crates/kernel/cpp/boolean.cpp `op_boolean`), with its test in crates/kernel/tests/boolean_groups.rs.
   - **crates/brep: not touched. Shared Boolean code: touched (`op_boolean`). So it needs bool's gate**, on the sha that sits on core-second; bool knows, I send the sha when core-second has landed.
   - Recorded cuts of the gear assembly: 79.5 to 43.2 s of processor time. Three of them change their body: 38cf0bf45f5aa690 112265.3923 to 114038.9960 mm³, fc71a2b95ef55405 22539.9284 to 22540.0431, cdefde6e6cfca9f2 22539.3164 to 22539.4057.
   - A trial merge with main and core-second has no conflict. core-foot9b on ymini is green (kernel 804, model-core 178, model 944, clippy 0), on core-foot9's base; core-foot9t (times, saved documents) still runs.
   - Next: Fillet 31 of 2d82a0.

## The sketch line
- **core-free2** 92062db34f (worktree core-ofsreach): Offset's click past a line's end, live's rule for a click between a line and a circle, a free sharp chain's new distance, dragging a line by its body. All its tests, 252 recordings and 220 saved documents were green before the last rebase; since then only the sketch tests and clippy have run. Lands only after qa's replay of the clicks.

## Known differences from live
- In a split copy whose middle piece is deleted, live moves only the piece that holds the dimension; ours moves every piece. On an open spline live's original moves a little too, ours never does (DECISIONS).
- A new distance on a free closed chain: live's side changes from edit to edit, ours keeps the original (P3 SKETCH-OFFSET-EDIT-FREE-SIDES).
- Two rounds over a square end wall: live refuses above the wall's width, ours builds them where the body is right.

## Waiting for live2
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
