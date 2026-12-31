# look: handoff (2026-12-31, 22:19 UTC)

Older text: docs/handoff/archive/look.md. Scratch `/root/look-scratch` (S below); its `look-handoff.md` has the details, newest at the end.
Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`. B = `S/bodies`, F = `B/fix`. Every result line goes to `B/log`.

## Where things stand
- **0.4.124's mesher is on main** (take-out `dabfb5b99c`). Its fixes come back in two changes: exports first (in its gate now), the 3D view second.
- **Shading (`ao.wgsl`): closed.** 48 cases in turns against 0.4.124: -0.09 to +0.05 ms a frame, looks the same.
- **Preferences switches:** design has them (my commit `10c682416a`) and lands them.

## 1. Export fixes: `agent/look-export-more` = `26617e0f06` (S/thinland, on main `6a08e8b3c9`, 3 commits)
STL, OBJ and 3MF only, with a mesher of their own (`crates/brep/src/export_mesh`, `cpp/mesh_rust_closed.cpp`).
- Measured: the view's mesh is unchanged (2,679 rows, 0 differ); exports' gaps fell (coarse 1153 > 80, medium 1497 > 123, fine 3769 > 254; all three with section 2's build), no body more open.
- **Gate running on vibe2** (`S/gate13.sh`, logs `S/gate13.log`, `gate13-say.log`): parts "bool" and "parity" are through, "heavy" runs since 22:13. Its line: `BODIES-DONE gov gate13 VERDICT …`.
- By themselves after it: timings in turns (`B/w3x/turns.txt`, `BODIES-DONE whole-ex turns …`), then the mesh cache's test green and red (`BODIES-DONE gov cachered …`).
- All good -> `python3 S/split/close.py <tree> 1`, `land.sh`, tell the lead. What lands must be the gate's commit, or differ from it in docs only.
  Closes MESH-THIN-TORUS-COARSE, MESH-EDGE-PAST-END, STL-OPEN-UNTICKETED. STL-OPEN-BIG-FACE only once the whisk has 0 open sides (`close.py … 1 also`).

### MESH-THIN-TORUS-COARSE
- **Cause (from a model of the code, not yet from a run of it):** main's `grid_face` (`cpp/mesh.cpp`) asks for enough rows, then triangulates in true lengths. A thin round's cells are long and flat
  (3 mm by 0.03), so an outline node between two columns is joined straight across to the other rim. With the ticket's sizes the model is 0.1157 mm off, one chord, at Fine, 0.03 and 0.006;
  with the outline's nodes on the columns, or in the grid's own indices (as B-splines are done), it keeps to the tolerance. `python3 S/thintorus/strip.py`.
- **Test alone on main:** `agent/look-thin-torus-test` = `4caa8554d1` (S/next's clone), `rust_mesh::a_thin_rounds_export_keeps_to_its_tolerance`. Not compiled or run yet; it should fail on main.
  It isn't for landing by itself: branch 1 has the test and the fix.

## 2. Smooth surfaces in the view: `agent/look-smooth` = `a5db2a233f` (on 1)
Worked on in `noshape-wt/look-thinround`, `agent/look-ringfix` = `2dadb3e76d` (the same brep). Remaking it after a change: the scratch handoff.
Bar (lead): every named pick at 0.4.124's time, no body with more open edges, the whole fillet pick matrix in turns; nothing 20 % and 0.1 s slower; as smooth as in the pictures the user saw.
- Last full measurement (`0643cf5acb`, 893 bodies): view 2142 > 1921 ms, preview 1539 > 1207, very fine 19339 > 6173; gaps preview 177 > 52, view 278 > 119, very fine 939 > 340. No body more open.
- The tip mends one body whose preview got far too many triangles. Its test `a_node_past_a_new_one_is_searched_for_from_there` **hasn't been seen green or red**.
- By itself on vibe2 after section 1's runs (or a red gate): that test, the 893 bodies (`B/w4/cmp.txt`, `BODIES-DONE whole4 …`), timings in turns (`B/w4/turns4.txt`). On spark: `S/cure-spark.sh`, public bodies.
- Then on the final commit: turned-over triangles on four bodies; the 93 slow picks (`S/fillet/matrix-list.sh d fil1`, qa's five first); fill3; both onepicks lists; STL of 16 public documents (0 open); impeller at Coarse
  (at most 904 mm³ off); brep gate. Then qa gets the commit; land; app and pictures. Closes VIEW-SMOOTH-SURFACES, MESH-BLACK-BIG-FACE, MESH-FILLET-PINCH.

## 3. Look stack: S/stackland, `agent/look-stack` = `6343969d0b`, 12 commits on main `d804ee443f`
- **Not compiled on this base.** On the one before: clippy of 14 crates clean, tests of app-core, history-ui, scene, ui and part-studio-ui green but for two tests, mended since.
- Queued on ymini (`S/stk5.sh` -> `S/stk4-all.log`): those two tests green, the slider test red without its fix, clippy, library tests. Lines `STK 5-…`, `STK-DONE 5`. It runs the tree before the rebase, `fa7de80c8e`.
- Queued on spark (`S/stkpics.sh` -> `S/stkpics.log`): the app and 36 pictures -> `S/win/stk15/`. New in it: a feature with a warning (`mk-warn`), the Section view's plane popup (`sec-popup`, `sec-popup-list`).
- **A second rebase** when design's `724e0042` (old colour table out, 198 files) is on main, a third with the Preferences switches (`custom_props.rs`: design's version, then my 4 lines). Clippy and tests again after them.
- Then: icon reviewer (5e628222), me at 200 %; `S/cost.sh`, `S/whole.sh`; land. In a rebase design's lines win.

## Next, in this order
1. Sections 1, 3, 2 as their results come.
2. Thin rounds in the view (`c24a498bb6`): not ready, 4 bodies with more open edges, 13 slower. Whisk (STL-OPEN-BIG-FACE part 2, `S/whisk4.sh`, spark; Part 2 at Fine on vibe2 must have 0 open).
3. Foam: first picture and orbiting, after qa's checks; not needed for the release; a ticket only if orbiting is noticeably slower.
4. FIRST-TURN-SLOW-FRAME (P3), last: `S/nopersist.py`, `S/sampmac.sh`, ymini2.
5. `80165a1fe3` (`agent/look-tolerances`, default tolerances' search) waits for live2's recording (REQUESTS.md, 28 Dec 13:54).

## Orders that stay
- Message the lead only for a decision, a blocker, pictures to check, or finished and queued work.
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing: icon reviewer, then me at 200 %, light and dark, whole windows.
- No test or limit is loosened; never loosen the "boundary node off the surface" check. A new test must be seen red without its fix. Smoothness isn't given up for time without showing the lead the picture.
- No typed-in colours, sizes, radii or opacities. Faults in Classic are fixed too. New must not get slower than New in the release before.
- Builds and tests never on this machine; small checks here one at a time under 4 GB. spark: public bodies only, through its queue, one ticket of at most 90 minutes; no Boolean gate, no T2. Macs only below `~/noshape-host`, one ticket each.
- vibe2: `free -g` first (10 GB for a build, 12 for a heavy part); nothing starts while `~/tmp/bool/g1225/trim/hold-cs` exists; gate tickets at most 40 minutes; the nightly has it from 05:30 UTC.
- Timings and gates on vibe2, in turns, four or more rounds. My own CLI builds have no link-time optimisation, the watcher's have: never compare across the two.
- Private (goggles, patchy-surface, the dock, the 893 bodies, untraced cases): mode-700 copies on vibe2 or here only, deleted when done.

## To clean when landed
The full lists are in `S/look-handoff.md`. The big ones: S/thinland-gate, vibe2 `~/agents/{thinland-gate,look-keep,look-thinround}`, `~/tmp/look*`; spark `~/agents/{thinland,stackland,look-thinround}`, `~/tmp/look`;
ymini `~/noshape-host/agents/{stackland,next}`, ymini2 `~/noshape-host/agents/thinland`; here `B/bin`, `B/all870`, `S/patchy`, `S/ao`, `S/split`; branches agent/look-* whose work is on main.
