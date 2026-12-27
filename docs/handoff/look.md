# look: handoff (2026-12-27, 01:46 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- Order (lead, 01:31): don't wait for look-after's check; go on with fault 1 and the other five picture faults; then the mesh faults as one job (their bar is below). Pictures of faults 1 to 4 on a build with the
  corners in (`99adf290d4`), light and dark, plus one of a sketch on a part that fills the window. The user sees nothing of the new look until then.
- Corners (DECISIONS): no item rounder than 8; the outer corner is the inner one plus the room only between two rounded shapes 8 px or less apart; dialogs and messages 12; feature dialogs and side panels 16.
- The theme page goes into the commit that adds the keys; theme test (`CARGO_TARGET_DIR=/root/look-scratch/theme-target`), guard and the box tests (`stands_on_the_scale`) of the ui crates touched before queueing.
- Before New becomes the default: the whole new look against whole Classic, one ticket on ymini2 after 05:00 (timer below). One highlight colour. Names stay whole. Never change what is hit.
- At most 40 lines cut at 160 characters per command; pictures as crops of at most 800 x 600; send only pictures I've checked at 200 %. End the turn at 180k.
- spark: through its queue, 5 apps, at most 40 min; `sk4` stays aside until told. One copy of mine per host. No messages to agents above 200k tokens (design was at 212k at 01:26); the lead always.

## Branches (three worktrees, the most allowed)
| Branch | Worktree | State |
|---|---|---|
| `agent/look-after` | look-sketch | **queued to land** as `381c26e8` at 01:36 (18 commits) |
| `agent/look-faults` | look-faults | `ddd111d490`, on look-after: faults 1 to 6 written. First compile (02:05): sketch tests pass, one scene test and two lines of the text box patch were wrong, fixed; **not checked again yet** (`look-ffb`). The "work so far" commits become one with a proper message before landing |
| `agent/look-mesh` | look-mesh | parked in `c01e68bbf6` with its debug and probe, **not compiled**: not to land as it is, see the mesh part |
| `agent/look-stl` | (none) | `200106bb5e` on main: an export whose mesh has gaps says so (bell, file tab message, op's `warning` and `open_parts`). Not compiled |

`agent/look-after-before`, `-old`, `agent/look-top`, `agent/look-stack` are backups. Once look-after is queued: check out `agent/look-faults` in look-sketch (warm copies on the hosts) and remove the worktree look-faults.
When it lands: tell design the sha, that faults 4 to 6 touch `release_dialog.rs` (design's branch does too), and: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48.

## The six faults (lead, from the pictures at 200 %)
1. **Sketch curves**: written. A displayed curve keeps its exact `Curve2` (`SketchCurveDisplay::curve`, a region its `shape`, a sketch its `tolerance`); `crates/scene/src/sketch_split.rs` splits what the view shows to 0.05 logical px
   (fills to 0.5, under their line) while the scene is built (`SceneOptions::sketch_view`); `PartStudioView::split_sketches` builds the scene again off the UI thread at each camera change that needs it (split for twice the zoom and three
   times the area, made again at 1.4 times). Displayed points, picks and snaps unchanged. `sketch_mode.rs`: every preview through `drawn_sag` / `drawn_points`. Tests: geom.rs (2), sketch_split.rs (2), latency_tests.rs `a_circle_zoomed_into_...`.
   Left: compile, the drag in a large sketch with and without (`ffdrag.sh`: 400 circles, `NOSPLIT=1` in a scratch copy), ops' `render` could pass a view too, tell qa the Classic pictures change.
2. The picture box stays on hovered and picked tiles and rows (`start_picture`: the tile's own fill there). Done, to be seen.
3. Create is 195 wide, as the rows (light.toml `start.create.width`). Done, to be seen.
4. Release dialog: search, lines, title, "..." and buttons at `modal.left` (`dialog_line_over/under` in `crates/ui/src/pane.rs`, `modal_side`). Done, to be seen. The same in version properties, configuration
   visibility and input propagation (fs import, notices and compare are side panels, with their own inset). To be seen: those three and the shortcut sheet.
5. Text 10 px from every field's edge (`select.left` + its line): name (`px(0)` before `input_box`), text boxes (new global `TextBoxLook` in the vendored input, set in `main.rs` for the new look only). Done, to be seen.
6. Scrolled notes are cut at their padding (`TextBoxLook`, `text_layer.rs`; not in code editors). Done, to be seen.

## In flight (units, don't start again)
Scripts and logs are in `/root/look-scratch`; each `.finished` / `.done` file appears when its run is over.
- `look-ffb` (`ffb.sh` -> `ffb.log`, `ffb.finished`), ymini2, waiting for its slot or running since 02:10: the app checked, the scene tests, the Part Studio zoom test, then the drag in a sketch of 400 circles with the
  finer curves and without, three rounds each. Next: fix what fails; the drag may be no slower with them than without.
- `look-ffpics` (`ffpics.sh` -> `ffpics.log`, `ffpics.finished`, pictures in `win/ff/<theme>/<scene>/NN.png`), ymini2: a background shell starts it just after `look-ffb`; at 02:10 it wasn't up yet. If
  `systemctl is-active look-ffpics` says inactive and there is no `ffpics.log` from after 02:10, start it: `systemd-run -q --unit=look-ffpics -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/ffpics.sh`.
  rb.sh copies the worktree look-faults when it starts: a later fix has to be copied to ymini2 `~/noshape-host/agents/look-faults/src` while the ticket waits. Next: look at 200 %, light and dark, paths to the lead.
- `look-meshb` (`meshb.sh d` -> `meshb.log`, `meshb.done`), vibe2, waits for a build slot (since 01:51): brep's `mesh::` tests, the kernel test binary, then the probes on the four private files -> `~/tmp/look-gog/p-d/`.
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view. Needs the worktree look-sketch and ymini2 `agents/look-panels`.
- look-after's landing check (`381c26e8`), not on main at 02:10. When it lands: tell design the sha. A failed land comes first.
- spark `look-sk4` waits aside. The lead moves ymini2's tickets between `slotq` and `slotq.aside`: leave them.

## The mesh faults (P1, the user's report; files are PRIVATE)
MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces. Same with `NOSHAPE_MESH_RUST=0`.
- **New in `c01e68bbf6`, not compiled yet** (the results below are probe `c`'s, from before it):
  - A coarse edge's nodes: the search accepted a miss of up to a quarter of the step (one node 7 mm off, at the wrong corner). Now 0.02 mm at most (`OFF_SURFACE`), then it searches afresh. "a boundary node off the surface" is
    as strict as before; that this also ends those declines in the STL export is a guess until probe `d`.
  - `coarse_steps`: steps that cut off more of a face than they do of a disc at that quality (or 0.5 %) are halved, by the same rounds as crossings (`halve`, was `uncross`).
  - `cdt::triangulate_lobes`: an outline that meets itself at a node with a sliver turned inside out (b6v1's face): the lobe cut off and triangulated on its own. Local replay of the recorded outlines (`gog/cdt/cdtrun`): those
    that failed for this now pass, every side used once. Only in the last round, for faces whose triangulation failed.
  - Export: always meshes with ours too, and takes ours when it has fewer open sides, or as many and a face of BRepMesh's is over 2 % off in area. The extra time is not measured.
  - 4 new tests in `mesh/tests.rs`; check that each fails without its fix.
- **Next**: read `meshb.done` and `p-d/*.out` against the bar; then `meshord.sh` (-> `meshord.done`; new against main on 873 ordinary bodies, time, triangles, open sides) and `python3 -I ordcmp.py`; remove the debug; bool's gate.
- **In look-mesh, `585adc1070`** (`crates/brep/src/mesh/{mod,cdt,tests}.rs`, `crates/kernel/src/{mesh,mesh_repair}.rs`; brep's 22 `mesh::` tests pass on vibe2):
  crossing outlines split again (`uncross`, in each pass before the B-spline faces); faces across a closed B-spline's seam; outlines that touch themselves at a node (`join_twins`); two nodes on one parameter at a
  fillet's tip (`apart_on_a_tip`); the closing check measured on the surface, not in parameters; nodes nearer than 1e-6 of the diagonal dropped per edge, not per face (`thin`); the STL export takes ours when
  BRepMesh's is open and ours less so.
- **Results of probe `c`** (vibe2 `~/tmp/look-gog/p-c/*.{out,err}`; q 6, 3, 1, 0.24 = coarse, medium, fine, very fine):
  - plate (`big`): all 10 faces ours; open sides 0, 0, 1, 2 (between faces 0 and 4; BRepMesh 0, 13, 15, 87).
  - display_mesh_fillet (`hollow`): all 64 ours, 0 open; at medium and coarse some small faces off in area (22 and 54: 0.188 of 0.287 mm2, as BRepMesh); no picture looked at yet.
  - pinched fillet (`pinch`): all 14 ours at fine and very fine, 0 open; face 4 is 3 % small at fine (42.191 of 43.628 mm2). At medium and coarse 0 ours ("the triangulation failed", "a loop round the surface"),
    faces 2 and 4 up to half their area, 1 open at coarse. In STL export 0 ours: "a boundary node off the surface".
  - b6v1 Part 1 (`p1`): not better. Ours 44 of 147 ("the triangulation failed" 12 times, "a boundary node off the surface" twice); open sides in export 40, 27, 62 (Fine, Medium, Coarse), 859, 358, 167 with ours.
    Its faces 2 and 11 get no triangles where ours is mixed with BRepMesh's.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error (3 % too small at fine is a fault). Fix the cause of each decline; never
  loosen "a boundary node off the surface" (`off` = 0.25 x linear) to get faces through. When a part still can't be meshed closed, the export has to say so (today it writes an open STL and reports
  success): its own small change. Time and triangle count on a few ordinary documents against main, then bool's gate.
- **Remove before landing**: `zz_dump` and its calls, the "ZZ" eprintlns, `.zzb.sh` (untracked), `crates/kernel/tests/zz_probe.rs` and `mod zz_probe;` in `tests/all.rs`; squash the parked commit.
- **How**: `systemd-run ... bash /root/look-scratch/meshb.sh <tag>` builds on vibe2 (one slot, may wait) and runs the probes -> `meshb.log`, `meshb.done`, `p-<tag>/`. Check that each new test fails without its fix; brep and
  kernel tests; the real documents (vibe2 `gog.py`; `python3 jn.py <app> <file> <out dir> Fine` counts open edges); `tools/bool/gate.sh <sha>`; land; tickets.

## After that
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
