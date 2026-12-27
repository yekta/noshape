# look: handoff (2026-12-27, 01:32 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- Order (01:24): queue look-after, then the six faults below, then the mesh faults as one job (through bool's gate, as crates/brep changes). Pictures of faults 1 to 4 on a build with the corners in
  (`99adf290d4`), light and dark, plus one of a sketch on a part that fills the window. The user sees nothing of the new look until then.
- Corners (DECISIONS): no item rounder than 8; the outer corner is the inner one plus the room only between two rounded shapes 8 px or less apart; dialogs and messages 12; feature dialogs and side panels 16.
- The theme page goes into the commit that adds the keys; theme test (`CARGO_TARGET_DIR=/root/look-scratch/theme-target`), guard and the box tests (`stands_on_the_scale`) of the ui crates touched before queueing.
- Before New becomes the default: the whole new look against whole Classic, one ticket on ymini2 after 05:00 (timer below). One highlight colour. Names stay whole. Never change what is hit.
- At most 40 lines cut at 160 characters per command; pictures as crops of at most 800 x 600; send only pictures I've checked at 200 %. End the turn at 180k.
- spark: through its queue, 5 apps, at most 40 min; `sk4` stays aside until told. One copy of mine per host. No messages to agents above 200k tokens (design was at 212k at 01:26); the lead always.

## Branches (three worktrees, the most allowed)
| Branch | Worktree | State |
|---|---|---|
| `agent/look-after` | look-sketch | 18 commits, rebased by land.sh; box tests green on `34f8ead090`; `look-land` was in its clippy check at 01:32 -> `/root/look-scratch/land-look-sketch.log` (`QUEUED <sha>`) |
| `agent/look-faults` | look-faults | `f59ce897f2`, 2 commits on look-after: faults 2 to 6. Theme test and guard green; **not compiled yet**, no pictures |
| `agent/look-mesh` | look-mesh | uncommitted, see the mesh part |

`agent/look-after-before`, `-old`, `agent/look-top`, `agent/look-stack` are backups. Once look-after is queued: check out `agent/look-faults` in look-sketch (warm copies on the hosts) and remove the worktree look-faults.
When it lands: tell design the sha, that faults 4 to 6 touch `release_dialog.rs` (design's branch does too), and: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48.

## The six faults (lead, from the pictures at 200 %)
1. **Sketch curves look angular: to do.** At most 0.1 px off at any zoom, both looks; snapping and picking as they are; measure a drag in a large sketch before and after; tell qa the Classic pictures change.
   The lead's guess (`sketch_mode.rs` `screen_outline`) is only box selection's. The curves come from `sketch_display` (`crates/model-core/src/regen/display.rs:618`): `tol` = sketch size x 2.5e-4, whatever the zoom.
   Plan, not begun: `SketchCurveDisplay` keeps its exact curve (`#[serde(skip)] Option<Curve2>`, not for lines); `SceneOptions` gets the sag allowed in the world; the builder (`builder.rs:1201`, 1302, 1318 and the lit
   curve at 350) splits the curve by it; the Part Studio sets it from the view's scale in steps of two and rebuilds once the camera rests at a finer step (`ViewportEvent::CameraChanged`, `part_studio/mod.rs:3173`).
   In `sketch_mode.rs` the drawn calls of `tessellate` (11378 to 12014: 0.25, 0.5 and 1 px) take 0.05 px (logical, 0.1 on a 2x screen), as `ARC_PREVIEW_TOL_PX` does. Regions' fills use the same `tol` and stay chords: check them zoomed in.
2. The picture box stays on hovered and picked tiles and rows (`start_picture`: the tile's own fill there). Done, to be seen.
3. Create is 195 wide, as the rows (light.toml `start.create.width`). Done, to be seen.
4. Release dialog: search, lines, title, "..." and buttons at `modal.left` (`dialog_line_over/under` in `crates/ui/src/pane.rs`, `modal_side`). Done, to be seen. Still to check for the same: the other large dialogs
   (`fs_import.rs`, `fs_notices.rs`, `version_properties.rs`, `compare_mode.rs` use `line_over/under`; `config_visibility.rs`, `input_propagation.rs`, `shortcut_sheet.rs` use `modal_top`).
5. Text 10 px from every field's edge (`select.left` + its line): name (`px(0)` before `input_box`), text boxes (new global `TextBoxLook` in the vendored input, set in `main.rs` for the new look only). Done, to be seen.
6. Scrolled notes are cut at their padding (`TextBoxLook`, `text_layer.rs`; not in code editors). Done, to be seen.

## In flight (units, don't start again)
- `look-land`: see above. `look-meshb` (tag `c`): vibe2, waits for the one build slot; then brep's `mesh::` tests, the kernel test binary and the private probes -> `meshb.log`, `meshb.done`, vibe2 `~/tmp/look-gog/p-c/`.
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view. Needs the worktree look-sketch and ymini2 `agents/look-panels`. The bench has not been compiled.
- spark `look-sk4` waits aside. `look-chk8` is stopped (its pictures came from ymini2).

Pictures of look-after (from `2b3c127ceb`) are in `/root/look-scratch/win/pgm/<theme>/<scene>/NN.png`; paths sent to the lead at 01:23; sketch look, version graph and folder tile approved.

## The mesh faults (P1, the user's report; files are PRIVATE)
MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces. Same with `NOSHAPE_MESH_RUST=0`.
- **In look-mesh, uncommitted** (`crates/brep/src/mesh/{mod,cdt,tests}.rs`, `crates/kernel/src/{mesh,mesh_repair}.rs`):
  crossing outlines split again (`uncross`, in each pass before the B-spline faces); faces across a closed B-spline's seam; outlines that touch themselves at a node (`join_twins`); two nodes on one parameter at a
  fillet's tip (`apart_on_a_tip`); the closing check measured on the surface, not in parameters ("a loop round the surface"); nodes nearer than 1e-6 of the diagonal dropped per edge, not per face (`thin`: the plate was
  all ours in probe `b` but had 111 open sides); the STL export takes ours when BRepMesh's is open and ours less so.
- **Results of probe `b`** (before the last four): plate 10 of 10 faces ours; pinched fillet 0 of 14, 2 to 3 declined; display_mesh_fillet 10 of 64, 2 declined; Part 1 44 of 147, open sides 859 at Fine. Probe `c` has them all.
- **Remove before committing**: `zz_dump` and its calls, the "ZZ" eprintlns, `.zzb.sh`, `crates/kernel/tests/zz_probe.rs` and `mod zz_probe;` in `tests/all.rs`.
- **Then**: check the new tests fail without their fix, brep and kernel tests, speed, the real documents (vibe2 `gog.py`; `jn.py` counts open edges: `python3 jn.py <app> <file> <out dir> Fine`), commit, `tools/bool/gate.sh <sha>`, land, tickets.

## After that
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
