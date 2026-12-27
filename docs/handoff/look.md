# look: handoff (2026-12-27, 19:46 UTC)
## Newest (27 Dec, 19:46 UTC; wins over what is below)
Lead's orders of 19:29, in this order: 1. mesh faults, goggles first (this machine and vibe2 only; in the land queue by 22:00 for the 05:00 release, crates/brep through bool's gate first);
2. the two picture faults of `/root/lead-scratch/relay/design-1930.md`; 3. dragged-corner pictures, checked at 200 %. **Print counts and the few lines needed, all other output into a file.**

### 1. Mesh (goggles)
- **The stack is committed** on `agent/look-mesh` (worktree look-mesh, base c8b5b4e191, not rebased): `f9f8088a37` the mesh commit (now 12 rounds, spline bends measured once, LOOP_HAIR gone,
  rasters kept by the count of B-spline faces, a derivative grid summed a row at a time, quarters instead of halves after 6 rounds), `07d3728c65` edge past its curve's end,
  `08b0848d4c` walls beside a freeform face (offset surfaces). Uncommitted there on purpose, never commit: `mod zz_probe` in kernel tests/all.rs, ZZ_NOFINER in cpp/mesh.cpp, `.zz*`, zz_probe.rs.
- **Proven** with `ordloc/bin-all` (19:38 build: 12 rounds, edge, offset, loose, rasters by splines; without the grid sums and the quarters): all three goggles bodies wholly ours
  (147/147, 207/207, 41/41) and 0 open sides at all four qualities; faces past the area limit add up to under 0.1 mm2 on each of the first two bodies; the third has one, f0 +0.9 % of 52.6 mm2 at fine
  (the same before today's changes; main has -1.6 %). LOOP_HAIR changed no line on the three private bodies. The loose-edge test and the wall test passed in `planar_mesh::`.
- `mesh::` and `nurbs::` tests in brepmut: 61 passed, 1 ignored, with the grid sums, but without quarters, edge fix and offset surfaces. `rust_mesh::` was cut off at 58 s: 11 passed and 2 ignored up to there;
  `a_degenerate_face_doesnt_hold_the_display_mesh` fails locally only because its data file lies at vibe2's path. Run the rest in parts.
- **Not proven**: the final stack as committed. `cr15.finished` (unit look-cr15, vibe2) = the stack built just before the ring code came out, with the brep mesh and nurbs tests; its binary is `ordloc/bin-15`.
  Removing the ring code (it helped none of the 3 bodies: their walls are spindle rings, minor 5 over major 2 mm by my reading) is not compiled.
- **Speed is the open point** (bar: nobody 20 % and 0.1 s slower). With offsets, 6 rounds against bin-cr12o of 19:21, one core, coarse/medium/fine: 82dc181e 502/382/408 -> 1102/1192/1214 ms
  (bin-all: 922/965/1151); plate 9babac52 38/28/22 -> 67/68/187 ms, the other four plates alike; 242a83fe 636/1398/14832 -> 1436/1165/2679 ms. The grid sums and the quarters were written for these two causes:
  time `zz_probe::left` with bin-15 on `ordloc/offb.txt` first (split it, under a minute each).
- **cr13** (unit look-cr13, waits in vibe2's slot): its cr12 and cr12e binaries had main's C++ in them (rsync kept old times; touch the sources before a build there). Rebuilt 19:41 and swapped in; cr12o is replaced by cr15's.
  Read `cr13.finished`, `ordloc/ar-{c0,cr12,cr12e,cr12o}.out`, `lt-*.out`: no body over the bar, total within 10 %, no new open sides. cr12/cr12e/first cr12o results from before 19:41 don't count.
- **agent/look-coarse** (worktree look-mesh-gate, off main, kernel only, no bool gate): `8d19c5d8b2` + `aa6b8935c8` loose edge inside a flat face. Wait for `coarse-test.finished` (ymini2, first commit only)
  and `cof.finished` (`lf-*`: nobody over the bar at q 6 and 3); then land.
- **Next**: bin-15 times -> fix or drop what is over the bar -> cr13's numbers -> rebase, `tools/bool/gate.sh <sha>` on the whole stack (asked the lead whether all three may go in one run; no answer yet) -> land,
  tickets from `tickets-mesh.diff` (COARSE_SHA, new counts), tell psui the sha, clean-up below. New P3 for the ring walls (020d3fc3, 723bdbe1, 76b75cf7).

### 2. The lead's two picture faults: `agent/look-marks`, worktree look-faults, off main, one commit `9bd714301c`
- Outline: assemblies pushed a selected part's faces out one by one, so corners stayed open. The new look now uses the Part Studio's band round the whole image (`BAND`, `scene.body_outline`).
- Marks: new `crates/scene/src/handle_marks.rs`: one outline round all strokes that touch, the small rings and the triads' heads filled; the pointer still hits the old strokes (a pick-only copy). Also in Part Studio's
  `section_manip.rs` and `triad.rs`. Faded handles (while another is dragged) stay hollow. Classic draws as before by the code; not compared in pictures.
- Syntax and guard ok; **not compiled, no picture yet**. The same change lies uncommitted in look-sketch (on look-last), where it is built: `marks-build.finished` (ymini2: clippy, 3 new tests, assembly tests),
  `lastpics.finished` (section view, `win/last1`), then `markpics.finished` (`win/marks`: mk-explode, mk-asmsect, mk-asmsel, light and dark). Check at 200 %, fix, land look-marks, send the lead the crops.
  Once landed, drop the uncommitted copy in look-sketch before look-last is rebased.

### 3. Dragged corner
- Unit look-inkdrag still waits in spark's queue. When `inkdrag.finished` exists: `python3 /root/look-scratch/dragba.py`, look at `ink-drag-ba/` at 200 %, then send the lead those paths with `ink-ba/`.

### Kept from before
- Picture branch landed as `5baae8555f`: branches look-fields and its three backups and ymini `look-shots/rt` can go (the worktree look-faults now holds look-marks).
- Left aside: 269c06e4 is a broken input (edge tolerance 2.5 mm); 09489f90 f17/f19 are endless planes; 818552c9, 91923f72 loose edges not looked into.
- New copies to delete at the end: vibe2 `~/tmp/look-gog/bin-*`; local `ordloc/bin-*`, `ordloc/{hl,aa,ck,wb,wv}-*`, `/tmp/look-82.perf`; branch `look-mesh-1945` (the stack before today's amend).

## Orders in force (lead, 17:18), in this order
1. The picture branch: landed as `5baae8555f`.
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
