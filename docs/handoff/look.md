# look: handoff (2026-12-27, 03:54 UTC)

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
| `agent/look-mesh` | look-mesh | `55fd4b2ce8` (areas right at every quality) and `b852fbb6d7` on it (simpler, and copies of an edge split together): **not ready for bool's gate**, see the mesh part. Backups `agent/look-mesh-before`, `agent/look-mesh-debug`. Uncommitted probe files (`tests/all.rs`, `zz_probe.rs`, `.zzb.sh`, `.zzt.sh`): never commit |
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
- `look-ff3` (`ff3.sh` -> `ffpics.log`, `ffpics.finished`, pictures in `win/ff/<theme>/<scene>/NN.png`), ymini2, ticket 1798339914.23056, in `slotq.aside` since 03:03, still there at 03:50 (it never had the slot; the ticket seen at 02:48 was an older one, stopped): no new pictures yet; one ticket for the app, the pictures, the Part Studio zoom test, the drag in a
  sketch of 400 circles (split and `NOSPLIT=1`, three rounds each; it may be no slower split), then the box tests if under 25 min. It replaces `look-ffb` (its result: the missing import, scene tests green) and `look-ffpics` (1798338109.280, stopped).
- `look-stlb` (`stlb.sh` -> `stlb.log`, `stlb.finished`), ymini, queued 02:21: ops export and coverage tests, the app checked.
- Mesh, build and measure (vibe2 builds, this machine measures): `meshp.sh w` -> `meshp.done`, `gog/l-w` (all four files, the version without the untested safeguards, before the copies' fix).
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view. Needs the worktree look-sketch and ymini2 `agents/look-panels`.
- spark `look-sk4` waits aside. The lead moves ymini2's tickets between `slotq` and `slotq.aside`: leave them.

## The mesh faults (P1, the user's report; files are PRIVATE)
MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error. Never loosen "a boundary node off the surface". An export that can't be closed says so (`agent/look-stl`).
- **Where it stands (local probe `l-v`, `python3 -I psum.py l-<tag>` in `/root/look-scratch/gog`)**: b6v1 and the pinched part have every face ours, no open side and every area within 3 % at very fine, fine and medium (coarse within 6 %), STL included. The plate and the hollow fillet were last measured in `p-s` (closed); `l-w` measures them again.
  The plate's display at very fine / fine has 2 / 1 sides used four times (triangles under 1 um at its tip, turned by the display's `tidy_triangles`): no hole, not visible, but not clean.
- **What this round added** (`crates/brep/src/mesh/mod.rs`): `coarse_steps` counts triangles that stand up from the surface or lie turned over, takes each side's error on its own on freeform faces (`BOTH_SIDES`) and splits every step over its fair share; the triangulation's plane is stretched by the bend, not by a narrow face's own width (`stretch`); `too_flat` gives a wide fillet more points across its bend; narrow faces are redone alone and their large neighbours once at the end (b6v1 at medium 1.15 s -> about 0.35 s here, BRepMesh with holes 0.06 s; at very fine 10 s -> 4.5 s).
- **PROBLEM, found on the 873 ordinary bodies against main (`ordl.sh` -> `ordloc/ordl.done`, `python3 -I ordcmp.py`), version `55fd4b2ce8`:**
  1. **New gaps**: 29 bodies have more open sides than with main, several of them closed there (e.g. `corpus2/00ad0e5eb8a62ede`: 21 at medium). It was already so in `7a7721bf18`. Cause found for that one: a pattern's copies of a face reuse the first one's mesh, but only the first one's edge was split finer. `b852fbb6d7` splits all copies of an edge together (`MeshNurbs::copies`, from `mesh_rust.cpp`; test `a_copy_of_an_edge_takes_its_finer_steps`). **That test fails** (`brt.done`: `test result: FAILED. 36 passed; 1 failed; 1 ignored; 0 measured; 59 filtered out`, first pair without copies, second with; the other 36 pass), so the fix or the test is wrong: look there first. The kernel part has never been compiled, and whether it closes all 29 is open.
  2. **Slower and more triangles**: fine 4.66 -> 6.08 s and +2 % triangles, medium 2.97 -> 4.62 s and +19 % (best of two). Worst: `corpus2/e001fa8eb5dbfe24`, `7482578355c4dd0e`, `corpus5/45b63a7e58434a79`, `8dc3e8d4da1ab5af` (three times the triangles at medium, five times the time). A speed regression is a P0: not to land so. `ordloc/sl-{old,prev,new}.txt` has the 14 slowest (they are 1.28 of the 1.65 s added at medium) with main, `7a7721bf18` and `55fd4b2ce8`.
- **Which tests fail without their fix (`mut.py`)**: `stretch`, standing triangles, the number of rounds and the closed edge do. No test needs the fair share or `CROSSED_AGAIN`; the older `OVER` checks had none and are out in `b852fbb6d7`. `folded` and `with_loops_turned` have tests that call them directly.
- **Next**: 1. The failing test, then `meshp.sh x` (compiles the kernel part) with `LP=lprobe4`. 2. `ordl.sh` again: no body with more open sides than main. 3. Find what makes the slow bodies slow (which faces ask for finer steps, and whether they need it). 4. The export's time. 5. Only then squash, `tools/bool/gate.sh <sha>`, land, tickets. 6. Delete the private copies (vibe2 `~/tmp/look-gog`, local `gog/`), `ordloc`, `probe-bin`, vibe2 `bin-new`, `bin-old`, the backups.
- **How**: `bash /root/look-scratch/meshp.sh <tag>` builds on vibe2 (one build slot), then measures here one at a time (`LP=lprobe4` for all four files; `WAIT=<file>` to wait first); `meshp.show` prints it. `brt.sh` runs only the mesher's tests. `mod.zz.rs` is the older version with area lines (`ZZ_AREA=1`), `clean_zz.py` takes such lines out.

## After that
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
