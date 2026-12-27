# look: handoff (2026-12-27, 20:40 UTC)
## Newest (27 Dec, 20:40 UTC; wins over what is below)
Lead's orders of 20:08 and 20:13: 1. now: the two picture faults of `/root/lead-scratch/relay/design-1930.md`; 2. the mesh stack is for the release after 05:00: kernel tests on a Mac, or on vibe2 after bool's fillet gate
(about 21:00), then bool's gate for it. **Nothing of mine on vibe2 before bool reports that gate through.** The goggles file stays on vibe2 and here. 3. dragged-corner pictures. Mesh debug output into files.

### 0. The lead's order of 20:18: the 3D view's states (items 1 to 3)
**3 (outline closed at every angle): written**, `dddd9099d3` on agent/look-marks. The smooth band missed what its four samples missed: at corners under about 40 degrees the tip stayed open, thin sheets broke up. It now takes the
distance to the nearest pixel across the boundary; an 8 x 8 tile pass finds the pixels near it. Test `a_picked_parts_outline_is_closed_from_every_side` (block, blades of 40 and 12 degrees, sheet; 12 turns, 1x and 2x) walks it.
CPU model `/root/look-scratch/band/`; shader valid in naga. `rtest.finished` (unit look-rtest, spark) = its tests and clippy. The picture ticket on ymini2 has not got this commit. GPU time not measured (must not be slower).

**State:** 1 done (below), 2 not started, 3 written, not proven. Spark's run (`rtest.finished`: outline tests, clippy): still running at this handoff. Next: read it, fix, sync `dddd9099d3` to ymini2 for the pictures, measure GPU time, land look-marks; then 2.
Lead: build such tables by script into a file and print only the odd rows, never the code; read shaders and builder.rs by the lines named here. Contrasts: `states.py > states.txt`, then `grep "<3" states.txt`.

**1 (table, new look, from the code; `python3 /root/look-scratch/states.py` computes the contrasts).** hover = `highlight.hover`, sel = `highlight.selected`, each with a `-fill` for faces. Contrast light | dark; **bold: under 3:1**; T: typed in.
| what | plain | pointed at | picked | both | dimmed |
|---|---|---|---|---|---|
| part | `part.*`, ground **1.3** \| 12.9 | outline hover 3.3 \| 11.8; band T: 2 px at 1x, 1.5 px at 2x | `selected-fill` + outline sel 5.2 \| 9.4, same band; assembly, through an entity: T #ffa033 **1.8** \| 8.9; mate pick T #f2c36c 85 % **1.4** \| 8.2 | as picked | T 78 % (Isolate), 71 % (see-through) to white, also in dark; assembly T 12 %, snap 30 % |
| face | the part's | boundary hover, T 2 device px; on the part **2.6** \| **1.1** | `selected-fill` on the part **1.4** \| **1.4**; boundary sel, T 2 device px, 4.1 \| **1.4**, on its own fill 3.0 \| **1.0** | as picked | with the part |
| edge | `edge.part-base` + share, T 1 px, on the part 3.7 \| 3.3, on the ground 4.2 \| **1.7** | hover, T 5 px; part **2.6** \| **1.1**, ground 3.3 \| 11.8 | sel, T 5 px; part 4.1 \| **1.4**, ground 5.2 \| 9.4 | as picked | to white with the part, **1.4** \| **1.3** |
| vertex | not drawn (T 6 px to pick) | hover disc T 11 px, contrast as edge | sel disc T 11 px | hover disc over sel's | none |
| sketch line | `sketch.defined` 13.1 \| 15.5, `under-defined` 4.9 \| 7.7, 2 px (user's); out of the sketch `inactive` 1 px, ground 3.1 \| 4.5, part **2.5** \| **2.9** | hover, twice its width (4 / 2 px) | sel, twice its width | as picked | none |
| sketch point | dot 6, hollow 8, out of the sketch T 4 px | `sketch-mark.lit` 10 px | the same | as picked | none |
| plane | `plane.outline` 50 \| 42 %, `plane.width` 1.25, **2.0** \| **2.6**; fill **1.1** \| **1.1** | border hover, T 3 px, 3.1 \| 10.6 | fill `plane.selected` **1.3** \| 7.4, border sel T 3 px, on it 4.0 \| **1.3** | as picked | T 4 % of the outline, no fill |
| region | `region.fill` | outline hover T 3 px | `region.picked`, outline sel T 3 px | as picked | none |
| mate connector | `mate.paper` T 80 %, rim `edge.shaded` T 1 px, ground 10.0 \| **1.3**; axes T 3 and 2.5 px | `hover-fill` T 40 % **1.1** \| **2.9**, same rim | `selected-fill` T 50 % **1.3** \| 3.2, same rim | as picked | T 55 % (placed) |
Also typed in and used by the new look: the frame's accent #ffc20e (a hovered row's part, 55 %: **1.1** \| **1.1**) and error #bd3039 (5.2 \| 3.1), both from `Style::default`; hidden half of a hovered circle 5 px. Hover against picked: **1.6** \| **1.3**, so
telling them apart rests on the fill, not on the line. Pale fills (part, plane, `selected-fill`) are soft on purpose: their line has to carry the 3:1.

**2 (fixes, not started; on agent/look-last, after cherry-picking `dddd9099d3`; Classic must keep its numbers):**
- One width: new `[view3d.line] lit = 3` (Classic 0 = its own), never under the line's own width + 1 px. `Look::lit_line` into a pad of `LookUniform` and wgsl `Look`; `line_vertex`: when it is > 0, not in a drawing (`g.depth_unit.y`) and not picking,
  every lit line takes it (edge, face boundary, region, sketch, error) and goes the EVEN way (round ends, no notch at corners), instead of 5 px / 2 device px / twice. `band_line` in renderer.rs = half of it each way. Scene: plane border and region
  outline (width 3.0), `hidden_hover` (5.0), `sketch-mark.band` 4 -> 3, `vertex_disc` 11 -> `sketch-mark.lit`. The pick pass keeps its widths.
- Dark, lines on a light part (1.1 to 1.4): a part that `asks_other_ink` gives its edges and lit lines `other-ink.hover / selected` (`g.look.other_hover` is in the shader; needs an instance flag of its own, `Ink::Other` draws only over such parts).
  Both must hold 3:1 on `part.first` and on the ground: luminance 0.124 to 0.20 in dark. #a84a00 does; #c47000 is 2.6 on the part in both themes, so darken hover to #b46600 (3.1 on the part, 3.9 and 4.2 on the ground); hover against picked is then only 1.3, so the fill or the width has to tell them apart.
- renderer.rs `body_rgb`: #ffa033 and #f2c36c -> `marks.selected` in the new look. Accent and error: into `Marks` from `highlight.hover-fill` and `error.line`.
- Dimmed: mix to the ground, not to white (`vec3(1.0)` in `mesh_shade`, `ghost_color` in builder.rs), strengths as tokens. Mate connector: a token group (fills with opacity, rim, widths), rim in hover / sel when lit, light in dark.
- `contrast.rs`: lit lines on `part.first` too, plane outline to 3:1, connector rim on the ground. docs/THEMES.md by the theme test (UPDATE_DOCS=1).

### 1. The two picture faults: `agent/look-marks`, worktree look-faults, off main, two commits, tip `dddd9099d3`
- Outline: assemblies pushed a selected part's faces out one by one, so corners stayed open. The new look now uses the Part Studio's band round the whole image (`BAND`, `scene.body_outline`).
- Marks: new `crates/scene/src/handle_marks.rs`: one outline round all strokes that touch, the small rings and the triads' heads filled; the pointer still hits the old strokes (a pick-only copy). Also in Part Studio's
  `section_manip.rs` and `triad.rs`. Faded handles stay hollow. Classic keeps its drawing order (read in the code; no picture compared). `handle_marks.rs` alone compiles and passes its 3 tests and clippy
  against stubs (`/root/look-scratch/hmstub`); the rest is not compiled yet.
- Unit **look-mkmac** (`mkmac.sh`, ymini2, ticket 5513, after qa's timing and design's build) builds look-last (old base) + marks, takes pictures into `win/mk/<theme>/<scene>/`, then tests and clippy -> `mkmac.finished`.
  Check at 200 %, light and dark; fix; `landv.sh look-faults`; send the lead the crops.

### 2. Mesh stack: `agent/look-mesh`, worktree look-mesh, three commits, tip `9addee6312` on today's main
- Uncommitted there on purpose, never commit: `mod zz_probe` in kernel tests/all.rs, ZZ_NOFINER in cpp/mesh.cpp, `.zz*`, zz_probe.rs.
- Proven: goggles bodies 207/207, 147/147, 41/41 faces ours, 0 open sides at all four qualities; brep --lib 115 passed. Times at opt 3 are inside the bar on 4 cores (the lead has the numbers); on one core four plates at fine are not.
- Unit **look-kmac** (`kmac.sh`, ymini, from the clean worktree look-mesh-gate, detached at 9addee6312): kernel mesh tests and brep clippy -> `kmac.finished`.
- After bool's gate: `bash /root/look-scratch/aftergate.sh` (starts cr19 kernel tests, cr20 clippy + brep tests + `tools/bool/gate.sh 9addee6312` -> `gate-stack.finished`, cr13b all 873 bodies -> `cr13.finished`, then
  `cof.finished` for look-coarse). If kmac is green, leave cr19 out.
- Then `tickgen.py` on `ordloc/ar-cr12o.out` for the counts in `tickets-mesh.diff` (COARSE_SHA; MESH-OPEN-242A83FE is closed now; new P3 for the ring walls of 020d3fc3, 723bdbe1, 76b75cf7), land with the tickets, send the
  lead and psui the sha. Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps").

### 3. The rest
- `agent/look-coarse`: `8d19c5d8b2`, `aa6b8935c8`, kernel only, no bool gate. `coarse-test.sh` (ymini2) again after mkmac: it runs in look-mesh-gate, so check the branch out there first. Then `cof.finished`, clippy, land.
- `agent/look-last` (worktree look-sketch): my 3 commits rebased at 20:16 onto design's `79a03d61fc`, theme tests and guard green, not compiled there; on top the marks commit, to drop once look-marks is on main.
  Lands after design's. Backup `look-last-2016`. To check in pictures: title bar, tab bar with a folder, Configurations' empty note, Section view, drag arrows, analysis marks.
- Dragged corner: unit look-inkdrag waits on spark (ticket 2140942, the lead's aside list) -> `inkdrag.finished`, `python3 /root/look-scratch/dragba.py`, check at 200 %, send with `ink-ba/`.
- Delete at the end: private copies (vibe2 `~/tmp/look-gog`; local `gog/`, `pg/gog1.png`, `ordloc/{gb0,gb6}.*`, `gogck.out`, `g-*.txt`, `gg-*.out`, `hl-*`, `aa-*`, `ck-*`, `wb-*`, `wv-*`), `ordloc/bin-*`, `ordloc/o3-*`,
  `hmstub`, `/tmp/look-82.perf`, branches look-mesh-1945, look-mesh-2005, look-last-2016.
- Left aside: 269c06e4 is a broken input (edge tolerance 2.5 mm); 09489f90 f17/f19 are endless planes; 818552c9, 91923f72 loose edges not looked into.

## Orders in force (lead, 17:18), in this order
1. The picture branch: landed as `5baae8555f`.
2. Dragged-corner pictures (spark, after bool's second half, about 19:30): check at 200 % first, faults fixed before 22:00.
3. `agent/look-last` in a build gap on spark or on ymini2. 4. Body 242a83fe's open sides and the mesher checks on vibe2, one job at a time there.
Deletes: full literal paths only (NO-APPROVAL-PROMPTS). 40 lines at 160 characters per command. End the turn at 180k.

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
