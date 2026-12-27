# look: handoff (2026-12-27, 18:46 UTC)
## Newest (27 Dec, ~19:10 UTC; wins over what is below)
Lead's order 18:48: 62110501 needs no watching (the lead says when it lands; then its sha on main to design). Dragged-corner pictures from spark (~19:45): check at 200 %, then show the lead. Then coarse-test's and the open sides' results, then the open mesh faults, goggles bodies first. No ten-minute waits.
- **Units running** (each writes `/root/look-scratch/<name>.finished`): look-inkdrag, then look-lastpics (spark); look-coarset (ymini2, first in the Mac's queue; its mesh.cpp there is now `8d19c5d8b2`'s with the angle limit, so one run is enough); look-cof (vibe2, in the slot queue); look-cr12 (waits for cof.finished, then builds and runs on vibe2). Start a background wait for each after waking.
- **Pictures**: when inkdrag.finished exists run `python3 dragba.py` (crops before/after into `ink-drag-ba/`, prints what changed), look at 200 %, send the paths with `ink-ba/` in one message.
- **Goggles bodies, what is left:**
  1. A flat ring 20 to 170 um wide between two ovals was given up at coarse, and 103 of 147 faces with it. Cause: 6 rounds of halving the crossing steps, it takes 9 to 11. `CROSSED_ROUNDS` is 12 now, with the test `a_flat_ring_between_two_ovals_is_meshed_at_every_quality` (2 of 200 made-up rings are given up at 6 rounds, none at 12). Uncommitted in worktree look-mesh; 53 mesher tests pass in the local copy. Not run on the real body or the 873 yet: cr12.sh does that.
  2. The other body: one edge ends 1.5e-7 past its curve, 73 of 207 faces go to OCCT's mesher. `look-edge` (`d84e79a5bd`, MESH-EDGE-PAST-END) cures it: 0 open sides at every quality (12 / 44 / 59 at fine / medium / coarse without), areas right but for two faces 4 % off at medium. Suggest to the lead: both commits through one run of bool's gate.
  3. The few slivers 2 to 9 % off at every quality are about 40 um wide with edge tolerances of 8 to 45 um: I take that for the file's own, not a fault of the mesher.
- **cr12.finished**: compare `ordloc/ar-{c0,cr12,cr12e}.out` (arcmp.py, absrank.py) and `lt-*` times (c0 = 6 rounds, cr12 = 12, cr12e = 12 and the edge fix): none 20 % and 0.1 s slower.
- **Missing-face fix on the goggles bodies** (`ordloc/gogck.out`): at coarse one goes from 59 to 44 open sides, the other from 19 to 29 (as many as at medium).
- **Offset surfaces (started, not compiled)**: 13 of parity56's 56 bodies have offset faces (a Shell's inner wall); ours doesn't take them, so they and their neighbours go to OCCT's mesher. Most of MESH-FACE-AREA-REST's worst faces are in those bodies. At very fine a 128 cm2 face loses 2.2 % (242a83fe f17, 1c242229 f9, 82dc181e f14; 742533fc f10 2.4 %), on main too; not looked at in a picture. `offs/apply.py <mesh dir>` adds `MeshSurface::Offset { index, by }`, `GridOffset` and `moved_derivs` to mod.rs (applied in `brepmut/`, copy `offs/mod-with-offset.rs`; brepall.sh and oval*.py overwrite brepmut). To do: compile; tests (slopes against differences, a point's parameters found again on both sides, a quarter round's inner and outer wall by area); the kernel's side (mesh_rust.cpp: basis through bspline_of, surface kind 7 with where it starts and the distance, times the location's scale, minus if mirrored; pcurves also for kind 7 at line 608; mesh_bridge.rs reads it). Own commit after the mesh commit, bool's gate.
- `tickets-mesh.diff`: the cause of MESH-OPEN-242A83FE is filled in; put the sha of look-coarse on main where it says COARSE_SHA. It no longer applies as a patch: insert its + lines by script.

## Orders in force (lead, 17:18), in this order
1. The picture branch: queued 17:24 as `62110501`; the lead: in the land queue's tests since 18:33. When it lands: its sha on main to design (rebases onto it) and the lead. If it fails: fix at once, by 22:00 for the 05:00 release.
2. Dragged-corner pictures (spark, after bool's second half, about 19:30): check at 200 % first, faults fixed before 22:00.
3. `agent/look-last` in a build gap on spark or on ymini2. 4. Body 242a83fe's open sides and the mesher checks on vibe2, one job at a time there.
Deletes: full literal paths only (NO-APPROVAL-PROMPTS). 40 lines at 160 characters per command. End the turn at 180k.

## Picture branch: agent/look-fields, worktree look-faults, clean, clippy clean over every crate it touches (ymini2)
- Backups look-fields-before-main, -before-stack, -before-cut: delete once landed, also ymini `look-shots/rt`.
- Pictures: `/root/look-scratch/ink-ba/` (before/after crops, sheet-dark.png, sheet-light.png) right at 200 %, not sent yet.
- unit look-inkdrag (waits on spark) -> `inkdrag.finished`. It still has to show: the dragged corner before (`win/inkdo/p8x2/<theme>/ink-drag`) and after (`win/inknew/p8x2/<theme>/ink-drag`),
  frames held-0, held-1, let-go-0, let-go-1, after: lines and points in the right ink on the light and dark part, nothing coarse left after the release, no flicker of a text's ink.
  Make crops like inkba.py, look at 200 %, send the lead all paths in one message.

## agent/look-last (worktree look-sketch, on design's 5bdad19d84), 3 commits, HEAD 21042a9f53
- The last typed-in looks as tokens, darker drag arrows in light: clippy, theme tests, guard, render's overlay tests green on ymini2 on this base (last3.finished).
- `21042a9f53`: hover and open fills of the title bar's buttons (`pointed`, new `held`), `note_box` for the blue notes in Configurations, Variable Studio and input propagation, one folder icon, the camera menu's arrow. Guard green,
  syntax checked, NOT compiled: clippy again (`last-build3.sh` is the pattern) and pictures of the title bar, tab bar with a folder, Configurations' empty note.
- One box test fails in design's own screens (circularPattern, hole, sheetMetalStart: fields 2 to 3 px under their names); design fixes it and sends me its final sha. Don't rebase before that; land after design's branch.
- unit look-lastpics: after inkdrag.finished it builds the app on spark -> `lastpics.finished`, `win/last1` (light and dark; arrows against /root/design-scratch/s10l and s10d; Section view's plane button level with its field).
- Looked at for design: the new MBD status icon is right.

## agent/look-coarse (off main, worktree look-mesh-gate), one commit `8d19c5d8b2`
- 242a83fe's cause: 7 offset faces aren't ours, so 131 of 185 faces go to BRepMesh; at coarse the outline of flat face 97 cuts through holes 0.25 mm from it and BRepMesh leaves
  the whole face out. Fix in crates/kernel/cpp/mesh.cpp: all BRepMesh's faces again at half, then a quarter of the steps. No crates/brep, so no bool gate.
- Measured on vibe2: open sides at coarse 147 -> 5, with our mesher and with main's. Round plates with a hole beside the rim: no face left out at q 6 and 3 (2 before).
- At fine the retry made 9 open sides of 6 (one 0.2 mm sliver for another): since then only at steps above 10 degrees (`prm.Angle > 0.18`). The numbers above are from before that limit, which changes nothing at q 6 and 3.
- unit look-coarset (ymini2, compiling since 18:15) -> `coarse-test.finished`. It still has to show: `cargo test -p noshape-kernel --test all mesh` green (last lines `kernel exit 0`), with the new test
  `planar_mesh::a_hole_beside_a_coarse_rim_keeps_its_faces` (q 9, 6, 3). It runs the commit without the limit; run it once more with it.
- unit look-cof (vibe2, waiting for the slot) -> `cof.finished`, `ordloc/lf-{new,main}-{with,without}.out`, 873 bodies, `LO <file> | left ms` for display 6, 3, 1 and export 6, 3, before each its `faces out` lines.
  It still has to show: nobody 20 % and 0.1 s slower at q 6 and 3; whether the second try ever helps where the first didn't (if not, drop it); then the private files' check of `hair` (below).
- Known limit: when only some faces are new (after an edit) and get finer steps, their edges can stand a little off their cached neighbours at coarse. Look at how often in the lf counts before deciding.
- Then clippy, land.

## The three mesher rules
- `noswap` and `bent` have a test now: `a_thin_round_between_splines_keeps_its_area_with_few_triangles` (tests.rs, uncommitted in look-mesh); passes, and fails with either rule off (1316 triangles; -19.7 %).
- `hair` (LOOP_HAIR) changes nothing in 873 bodies: take it out if hairchk.sh (last lines of cof.finished) shows 0 lines different on the three private bodies too (they are in vibe2 `~/tmp/look-gog/brep` now).

## 3. The mesh commit (next release after)
- Tests were green at `66bb891ce0` (50 mesher tests, `mesh_repair` 5). Against main, 873 bodies: faces over the allowed error, coarse 101/257, medium 158/547, fine 132/376, very fine 78/95; triangles
  +8.6/+4.5/+1.1/+1.2 %; open bodies in the export 227/228, 227/228, 227/227; the four private files 0 open sides.
- Speed is right now (uncommitted `Bends`: each spline step measured once, arcs by formula): fine +6 %, medium +0 % (bar 10 %), nobody 20 % and 0.1 s slower. Tests 51 + 5
  pass; over allowed 102/159/134/78 (main 257/547/376/95). Never commit `zz_probe.rs`, its `mod` line in `crates/kernel/tests/all.rs`, `.zz*`.
- Then: amend; `muts.sh` (`none` passes; `steps`, `seed`, `off`, `dome` fail a test); 242a83fe's cause (above) into `tickets-mesh.diff` at CAUSE_HERE (its other numbers are the newest ones, `tickgen.py`); tell the lead; gate `tools/bool/gate.sh <sha>`.
- Release note, no promise of "no gaps": large trimmed faces and narrow fillet ends no longer show black, missing or collapsed; the export warning still covers parts that do have gaps.
- **Private files** (vibe2 `~/lead-private/goggles-1227`): mode-700 copies on vibe2 or local only, never spark or a Mac. Never repeat the parts' names; tests use made-up sizes.
- When landed: tell psui the sha; delete vibe2 `~/tmp/look-gog`, `~/agents/look-mesh`, local `gog/`, `ordloc`, `probe-bin`, `pg/gog1.png`, `/tmp/look-{old,new}.perf`, `/tmp/ffp`, `parked/look-mesh`, the worktree
  `look-mesh-gate`, spark's `agents/look-mesh`.

## 4. After that
1. MESH-EDGE-PAST-END (`look-edge`) with its own gate. 2. `whole.sh` on ymini2 (needs look-sketch `.y/{bench,whole}.rs`).
3. Clean up: ymini2 `agents/look-sketch`, `look-shots`; ymini `look-shots`; `cubelab`; spark `agents/look-audit`, `look-sketch`; backup branches.

## Settled with others
- design rebases onto us or we onto it; it takes our side in `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head`. Title rows are 48 everywhere already. Typed text starts 12 px from a field's
  outer edge; design goes through its own fields once `TextBoxLook` is on main: don't change any in its files. `pane_switch` and `take_out` come with `948c13cc`.
- qa: smoother sketch curves in Classic are no fault; points that look different in Classic are one.

## How to run
- Guard: `bash /root/look-scratch/guard.sh <worktree>`; theme test local with `CARGO_TARGET_DIR=/root/look-scratch/theme-target CARGO_BUILD_JOBS=3 nice -n 15`.
- Land: unit `look-land` running `/root/look-scratch/landv.sh <worktree name>` -> `land-<name>.log`; queue host vibe2.
- Pictures: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt`; ymini2 `pgm.sh`, `ink3.sh`. WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files. One run per tree and host at a time.
