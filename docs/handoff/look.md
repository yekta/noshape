# look: handoff (2026-12-31, 15:35 UTC)

Older text: docs/handoff/archive/look.md. Scratch `/root/look-scratch` (S below); its `look-handoff.md` has the details of 30 and 31 December.
Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## Where things stand
- **0.4.124's mesher is on main again** (take-out `dabfb5b99c`, 31 Dec): picks and fill3 at 0.4.124's times, checked in turns. The fixes come back in two changes, both for 0.4.126.
- **Shading (`ao.wgsl`) stayed on main.** Looked at with the old mesh on two parts: 4 to 6 of 255 levels lighter at most, no edge or shape changed.

## 1. Export fixes: branch `agent/look-export-fixes` = `fca94ca8d5` (S/thinland, on main `28975ffffe`)
STL, OBJ and 3MF only. The view's files (brep `mesh/`, `mesh_rust.cpp`, `mesh_bridge.rs`, model-core) are byte for byte main's.
- New: brep `export_mesh/`, kernel `mesh_repair.rs`, `mesh_bridge_closed.rs`, `cpp/mesh_rust_closed.cpp`; changed: `nurbs.rs`, kernel `mesh.rs`, `geom.rs`, `cpp/{mesh,geom,common}.cpp`, tests.
- **Not built or tested yet.** Queued: spark `S/cure-spark.sh` (lines `CU ex-…`, `CU-EXPORT-DONE` in `S/cure-spark.log`); vibe2 `F/gov1.sh` -> `S/bodies/bin/all-ex` (line `BODIES-DONE gov ex`). F = `S/bodies/fix`.
- Then: the bodies with `all-ex` against `all-baseo` (0.4.124): same triangles, volumes and open sides in the view, same speed in turns; the public STL set (`S/fillet/ets/pub.sh`); brep gate on vibe2; queue; tell the lead.
- Closes: MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE (part 1), MESH-THIN-TORUS-COARSE, MESH-FILLET-PINCH, MESH-EDGE-PAST-END, STL-OPEN-UNTICKETED. Files `S/tickets-cure.md` (two new P3).

## 2. Smooth surfaces in the view: branch `agent/look-smooth` = `a45c59e54a` (on 1)
Worked on in `/root/projects/noshape-wt/look-thinround`, `agent/look-ringfix` = `08c9d2b979` **plus uncommitted work** in brep `mesh/mod.rs`, `mesh/tests.rs`.
Bar (lead): every named pick at 0.4.124's time, no body with more open edges, the whole fillet pick matrix in turns; nothing 20 % and 0.1 s slower; as smooth as in the pictures the user saw.
- **One body left: "draft"** in the view: 4 open sides (0.4.124: 0), 445 ms (149; limit 249). Both causes are known:
  - Gap: outline nodes that fall together were closed only on counter-clockwise outlines (`between_merged`).
  - Time: an edge step too short to be cut used up the face's area budget, so its neighbours were cut three times, a whole mesh each (`coarse_steps`).
  - First build with both: 0 open where it meshed, but one face fell back to BRepMesh and it took 640 to 778 ms, because the triangles that fill the gap were charged to the long steps.
    `Outline.merged` now leaves them out. **Not measured yet:** queued on vibe2 (`F/wait-gov.sh cure`, lines `BODIES-DONE gov cure`, `gov tests`; tests' output `F/brt.out`).
  - Then `bash F/draftcheck.sh cure` (draft, proj, fan1; six qualities), `S/bodies/turns.sh slow.draft 4 4 baseo cure prev,view,very -v`.
- Measured with `51dd55c5be`: pick matrix 2,300 picks, sum 1,322 s (0.4.124) against 1,311 s, none different, none newly failing. 93 single-run times over the bar must be repeated. fill3: bodies equal, no pick over the bar.
- Measured with an earlier build: 893 bodies, none with more open edges, gaps coarse 1153 > 80, fine 3769 > 254, view 278 > 112; STL of 16 public documents 5 open > 0; impeller at Coarse at most 904 mm³ off.
- **To measure again on the final commit:** those 893, the picks, the STL set, the impeller, the pictures; brep gate. Then `python3 S/split/make.py <commit>`, redo branch 2, give qa the commit, land. Closes VIEW-SMOOTH-SURFACES.

## 3. vibe2: what waits, and for whom
- qa's five crash runs go first in the slot. **I took both my slot tickets back at 15:17** (the repeat of the 93 picks, `S/fillet/matrix-list.sh d fil1`; the app and its pictures, `S/bodies/pics-vibe2.sh`).
  Start them again only when qa's five are through **and** the cure is final: both should measure the final build. The steps are the last lines of `S/fillet/fill3.sh` and `S/bodies/pics-go.sh`.
- My two builds stand behind qa's build in the build slot.
- Before anything starts there: `free -g` (10 GB for a build, 12 for a slot ticket) and no `~/tmp/bool/g1225/trim/hold-cs`.

## 4. Shading against 0.4.124, measured
`bash S/ao/go.sh`, queued on ymini2 -> `S/ao/verdict.txt`, `S/ao/pics/`, line `AO-DONE` in `S/bodies/log`. Worse means: a corner of 20° or more loses over 30 % of its shade; a 10° fold draws a line;
a pixel over 3 levels darker; the pass 5 % and 0.1 ms, or the frame 5 % and 0.3 ms slower. Worse -> it comes out too.

## 5. Look stack: S/stackland, `agent/look-stack` = `a3baf7f0a6`, 8 commits on `b5cae7923e` (for 0.4.126)
Queued on ymini: `S/stk2.sh` -> `S/stk-all.log` (`STK …`, `STK-END`). The first run had clippy and the library tests green and 4 failures from the rebase, fixed in the tip, not seen green yet.
Then: history-ui's `the_compared_features_stand_under_their_rows` must fail without the fix; app and pictures; icon reviewer (5e628222), me at 200 %; `S/cost.sh`, `S/whole.sh`; land.
The axis letters and typed-in sizes (point 11) and NEW-DEFAULT-APPEARANCE-STORES-THEME are design's: when rebasing, design's lines win.

## Next, in this order
1. Thin rounds (`c24a498bb6`): not ready, 4 bodies with more open edges, 13 slower. Whisk (STL-OPEN-BIG-FACE part 2, `S/whisk4.sh`, spark; Part 2 at Fine on vibe2 must have 0 open).
2. Slit fix `02536726ff` and the STL writer `1d5dd1d6ee`: check what branch 1 already holds, the rest with its own gate, after bool's.
3. Foam: first picture and orbiting, after qa's checks; not needed for the release; a ticket only if orbiting is noticeably slower.
4. PREFERENCES-PAGE-SWITCHES (P3): switches at the row's end, `page_check` in `crates/ui/src/page.rs`; after the stack.
5. FIRST-TURN-SLOW-FRAME (P3), last: `S/nopersist.py`, `S/sampmac.sh`, ymini2.
6. `80165a1fe3` (`agent/look-tolerances`, default tolerances' search) waits for live2's recording (REQUESTS.md, 28 Dec 13:54).

## Orders that stay
- Message the lead only for a decision, a blocker, pictures to check, or finished and queued work.
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing: icon reviewer, then me at 200 %, light and dark, whole windows.
- No test or limit is loosened; never loosen the "boundary node off the surface" check. A new test must be seen red without its fix. Smoothness isn't given up for time without showing the lead the picture.
- No typed-in colours, sizes, radii or opacities. Faults in Classic are fixed too. New must not get slower than New in the release before.
- Builds and tests never on this machine; small checks here one at a time under 4 GB. spark: public bodies only, through its queue, one ticket of at most 90 minutes; no Boolean gate, no T2. Macs only below `~/noshape-host`, one ticket each.
- Timings and gates on vibe2, in turns, four or more rounds. My own CLI builds have no link-time optimisation, the watcher's have: never compare across the two.
- Private (goggles, patchy-surface, the dock, the 893 bodies, untraced cases): mode-700 copies on vibe2 or here only, deleted when done.
- Each build on vibe2 sends its own archive (`now-ex.tgz`, `now.tgz`): with one shared name the second overwrites the first while it waits.

## To clean when landed
The full lists are in `S/look-handoff.md`. The big ones: vibe2 `~/agents/look-keep`, `~/agents/look-thinround/{target,target-base}`, `~/tmp/look*`; spark `~/agents/{thinland,look-thinround}`; ymini and ymini2 `~/noshape-host/agents/{thinland,stackland}`;
here `S/bodies/bin`, `S/patchy`, `S/rel/pics`, `S/ao`, `S/split`; branches agent/look-* and look-* whose work is on main.
