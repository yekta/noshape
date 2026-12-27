# look: handoff (2026-12-27, 03:11 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- Order (lead, 02:13): the six picture faults (look at the new pictures at 200 %, light and dark, whole windows; send paths only when all six are right), then the mesh faults to their bar, then bool's gate. (02:20) **One ticket per Mac**: one at a time on ymini2, one on ymini, at most 40 minutes each.
  corners in (`99adf290d4`), light and dark, plus one of a sketch on a part that fills the window. The user sees nothing of the new look until then.
- Corners (DECISIONS): no item rounder than 8; the outer corner is the inner one plus the room only between two rounded shapes 8 px or less apart; dialogs and messages 12; feature dialogs and side panels 16.
- The theme page goes into the commit that adds the keys; theme test (`CARGO_TARGET_DIR=/root/look-scratch/theme-target`), guard and the box tests (`stands_on_the_scale`) of the ui crates touched before queueing.
- Before New becomes the default: the whole new look against whole Classic, one ticket on ymini2 after 05:00 (timer below). One highlight colour. Names stay whole. Never change what is hit.
- At most 40 lines cut at 160 characters per command; pictures as crops of at most 800 x 600; send only pictures I've checked at 200 %. End the turn at 180k.
- spark: through its queue, 5 apps, at most 40 min; `sk4` stays aside until told. One copy of mine per host. No messages to agents above 200k tokens (design was at 212k at 01:26); the lead always.

## Branches (three worktrees, the most allowed)
| Branch | Worktree | State |
|---|---|---|
| `agent/look-after` | (none) | **landed**, last commit `632275a2f9`, design told; the copies on vibe2 are deleted |
| `agent/look-faults` | look-faults | `0cef02885f`, four proper commits (a missing import fixed since): faults 1 to 6. Theme test and guard green, 719 scene tests pass on ymini2; the app is compiled again by `look-ff3` |
| `agent/look-mesh` | look-mesh | `7a7721bf18`, one clean commit on main (`fc20c36c81`): the mesh faults. Left: the check against main and bool's gate, see the mesh part. `agent/look-mesh-debug` is the same with the debug lines. The worktree has the probe back, uncommitted (`tests/all.rs`, `zz_probe.rs`, `.zzb.sh`): never commit it |
| `agent/look-stl` | look-sketch | `e8d47eeff9` on main: an export whose mesh has gaps says so (bell, file tab message, op's `warning` and `open_parts`). Its compile and tests: `look-stlb`; lands on its own |

`agent/look-after-before`, `-old`, `agent/look-top`, `agent/look-stack`, `agent/look-faults-wip` are backups. The worktree look-sketch also holds `.y/whole.rs` for the 05:10 run (never commit it): keep it until then. design's `design-cut` changes the same four dialog files as look-faults: whoever lands second rebases.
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
- `look-ff3` (`ff3.sh` -> `ffpics.log`, `ffpics.finished`, pictures in `win/ff/<theme>/<scene>/NN.png`), ymini2, ticket 1798339914.23056, put aside by the lead at 03:03: one ticket for the app, the pictures, the Part Studio zoom test, the drag in a
  sketch of 400 circles (split and `NOSPLIT=1`, three rounds each; it may be no slower split), then the box tests if under 25 min. It replaces `look-ffb` (its result: the missing import, scene tests green) and `look-ffpics` (1798338109.280, stopped).
- `look-stlb` (`stlb.sh` -> `stlb.log`, `stlb.finished`), ymini, queued 02:21: ops export and coverage tests, the app checked.
- `look-meshb` (`meshchain.sh s` -> `meshb.done`, then `meshord.done`), vibe2, started 03:10: the clean commit's brep `mesh::` tests, kernel `mesh_repair::` tests, the private probes (`p-s`), then 873 ordinary bodies against main.
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view. Needs the worktree look-sketch and ymini2 `agents/look-panels`.
- spark `look-sk4` waits aside. The lead moves ymini2's tickets between `slotq` and `slotq.aside`: leave them.

## The mesh faults (P1, the user's report; files are PRIVATE)
MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error. Never loosen "a boundary node off the surface". An export that can't be closed says so (`agent/look-stl`).
- **Where it stands (probe `r`, 03:09, before the squash; `python3 -I psum.py p-<tag>` in vibe2 `~/tmp/look-gog`)**: every STL quality of the four files has no open side and no side used twice the same way. Display: every face ours and none open at every
  quality measured (b6v1 at coarse ran out of time on the loaded host: see `p-s`). Areas: fine and very fine all within 3 %. **Not at the bar yet at medium**: the pinched part's face 12 3.4 % too small; b6v1's narrow faces 12 (3.2 for 3.37 mm2), 14 (0.94 for 0.81),
  16 (0.59 for 0.62) and the sliver 11: faces that curve in their own plane; `too_bent`'s `OVER` and `coarse_steps`' signed sum (losses and gains cancel) are where to look. b6v1's STL Medium has only the sliver, STL Coarse also face 12 (3.2 %).
  Left on the plate's display at fine and very fine: triangles under 1 um at its tip that the display's `tidy_triangles` turns by their normals; not visible.
- **What the last builds added** (each with a test): a vertex whose curves end in two places gets one vertex at each and the section between them, stored as a point, meshed as the arc it is (`at_curves`, the pinched fillet); a loop part that runs against
  the faces beyond it is turned (`with_loops_turned`, b6v1's face 2); a closed edge is never one step; nodes that turn a triangle over are left out (`folded`); inner sides that cut across a narrow face's own turn are split (`too_bent`); edges that cut off
  too much area have 4 rounds of their own after the crossings'; `orient_by_neighbours` and `repair_folded_faces` leave a side with two triangles each way alone.
- **Next**: read `meshb.done` (33 brep tests, 6 kernel) and `p-s`; `meshord.done`, then `python3 -I ordcmp.py` (time, triangles against main; vibe2 was at load 37 at 03:09, so compare only the interleaved runs); the export's time (it always meshes with ours
  too); each new test fails without its fix; `tools/bool/gate.sh <sha>`; land; tickets; delete the private copies and vibe2 `bin-new`, `bin-old`, `agent/look-mesh-debug`.
- **How**: `systemd-run ... bash /root/look-scratch/meshb.sh <tag>` builds on vibe2 and runs the probes. The probe's source is also in `/root/look-scratch/zz_probe.rs`. Real documents: vibe2 `gog.py`; `python3 jn.py <app> <file> <out dir> Fine` counts open edges.

## After that
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
