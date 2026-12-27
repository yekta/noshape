# look: handoff (2026-12-27, 04:52 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- Order (lead, 02:13): the six picture faults (look at the new pictures at 200 %, light and dark, whole windows; send paths only when all six are right), then the mesh faults to their bar, then bool's gate. (02:20) **One ticket per Mac**: one at a time on ymini2, one on ymini, at most 40 minutes each. (03:57) **The mesh bar**: every face within the quality's error in all four files, the hollow part's two included, measured on the version handed over; none of the 873 ordinary bodies with more open sides than main; their total time within 10 % of main and none 20 % and 0.1 s slower; more triangles only where a face needs them; repair only faces that fail a cheap check. For the 17:00 release: tell the lead when it is ready for bool's gate, or **by 11:00 how it stands**. If the picture build fails, fix it, queue it again the same minute, one line to the lead. After a compaction go straight on.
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
| `agent/look-mesh` | look-mesh | `55fd4b2ce8`, `b852fbb6d7`, `f088c1abc0`, and on them `444110c865` (work in progress, **with log lines `ZZ_AREA`: take them out**, `clean_zz.py`, then squash). Not ready for bool's gate. Uncommitted, never commit: `crates/kernel/tests/zz_probe.rs`, `mod zz_probe;` in `tests/all.rs`, `.zzb.sh`, `.zzt.sh`. Backups: `agent/look-mesh-before`, `-debug` |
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
- `look-ff3` (`ff3.sh` -> `ffpics.finished`, pictures in `win/ff/<theme>/<scene>/NN.png`), ymini2. The first ticket (23056) ended in a second: the Mac's clean-up had deleted `agents/look-faults` while it waited. Copied and queued again at 04:33 as **1798346374.86479**; at 04:50 it held the slot and the app was compiling in `agents/look-panels`. One ticket for the app, the pictures, the drag in a sketch of 400 circles (split and `NOSPLIT=1`, three rounds each; it may be no slower split), then the box tests if under 25 min. If the app fails to compile: fix, queue again the same minute, one line to the lead.
- `look-stlb` (`stlb.sh` -> `stlb.log`, `stlb.finished`), ymini, queued 02:21: ops export and coverage tests, the app checked.
- Mesh: unit `look-meshm` (`zm.sh zm`) waits for `meshp.done` of the run before (`zl`), then builds the worktree on vibe2, runs the mesher's tests, measures the 24 slowest bodies (`ords.txt`), then the four files -> `gog/l-zm`, `meshp.done`. It has the last two changes (faces left out with a failed one, the test of a sheared round) for the first time.
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view. Needs the worktree look-sketch and ymini2 `agents/look-panels`.
- spark `look-sk4` waits aside. The lead moves ymini2's tickets between `slotq` and `slotq.aside`: leave them.

## The mesh faults (P1, the user's report; files are PRIVATE)
MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error. Never loosen "a boundary node off the surface". An export that can't be closed says so (`agent/look-stl`).
- **Where it stands (04:52)**: in all four files (`l-zi`, `l-zk`, read whole except the last STL lines of `l-zk`) every face is ours in the display and nothing is open; worst area at medium -2.3 % (allowed 2.4), coarse -8.4 % (9.5), fine about 0.6 %, the STL files closed. The plate (`big`) has 2 sides at very fine and 1 at fine that are used four times: no hole. `l-zl` and `l-zm` are not read yet.
- **More open sides than main**: 4 of 873 bodies (`0b6ca7f8e0`, `5f8af489de`, `a0f2a43e21`, `04d73ddb9f`). **Checked: all are open sheets**, every open side lies on an edge with one face (probe test `free`, 0 others at four qualities). No new gap.
- **Changed since `b852fbb6d7`** (`crates/brep/src/mesh/mod.rs`): the `OVER` checks are back (without them b6v1's faces 14 and 22 were 12 % too large at medium); an edge's steps may miss what a ball loses at that angle (`area_off`, twice the earlier budget, the bar's own error); the rule that added up steps that cancel out (`BOTH_SIDES`) is gone, it made most slow bodies slow (test `a_wavy_side_whose_steps_make_up_for_each_other_keeps_them`, not yet shown to fail with the old rule); a face's own curves start the search for its nodes; a loop closes when its ends are within 1/1000 of its size (`LOOP_HAIR`; the fine export declined over 1.1 um; no test yet); planar faces that will ask go first (`may_lose`).
- **Changed since `f088c1abc0`** (all in `444110c865`): a swap is kept only where it brings the area nearer; sides are cut in place (`cut_sides`) instead of triangulating the face again, which had undone the swaps, for bent sides too (then a local clean-up in the flat plane: `swap_sides` with `from`); a face's sampling (`Steps`, `steps_over`) is kept for its next round, up to `KEPT_CELLS`; maps use `crate::fxhash`; a few cheap faces are meshed on the calling thread (`THREADS_FROM`); faces that go to BRepMesh with a failed one ask for nothing more (`fell`, `live`).
- **Speed against main** (dev build, this machine at load 8 to 11, so +/- several %): all 873 bodies with `l-zj` (before the cuts in place): fine 5508 -> 6398 ms (**+16 %**), medium 3637 -> 4380 (**+20 %**), triangles +0.2 / +2.9 %; over 20 % and 0.1 s only `338cd2af5b` at fine (396 -> 538). The 24 slowest with `l-zl`: fine +17 %, medium +27 %, no body over the bar. The bar is 10 % for the total. Before: +59 / +27 %.
- **What is left of it**: `2175fb8374` (57 -> 110 ms at medium: one round face takes several rounds of cuts), `269c06e46d` (6 -> 30: it falls back to BRepMesh anyway; `fell` is meant to cure it, not measured), and 0.3 to 0.6 ms on every small body, partly thread starts (`THREADS_FROM`) and partly noise: a profile of 250 small bodies showed 688 against 689 ms at fine, 672 against 655 at medium.
- **Next**: 1. `meshp.log` (tests), `ords.txt`, and in `gog` `python3 -I psum.py l-zm | grep ' q \|export'`. 2. `systemd-run` `ordall.sh` (4 min, nothing else of mine measuring) -> `ordloc/ordall.done`; `python3 -I /root/look-scratch/spread.py` in `ordloc` splits it by body size. 3. `python3 ../ts.py new` in `ordloc` gives one body's timeline. 4. `mut2.py` on vibe2 when no build runs: it breaks the area rounds, the swaps, `LOOP_HAIR`, the curves' seed and the bent rounds in turn; each should fail a test (**never run yet**; the seed has no test I know of; the sheared round's triangle limits are guesses). Also show that the wavy side's test fails with the old rule. 5. Take out `ZZ_AREA`, squash, guard, `tools/bool/gate.sh <sha>`, land. For the 17:00 release: tell the lead when it is ready for the gate, or by 11:00 how it stands. 6. Tickets, then delete the private copies.
- **How**: `bash /root/look-scratch/meshp.sh <tag>` builds on vibe2 (one build slot), then measures here one at a time (`LP=lprobe4` for all four files; `WAIT=<file>` to wait first); `meshp.show` prints it. `brt.sh` runs only the mesher's tests. `mod.zz.rs` is the older version with area lines (`ZZ_AREA=1`), `clean_zz.py` takes such lines out. `ords.sh`: the 24 slowest bodies in under a minute; `ordp.sh <0..3>`: a quarter of all; `lfine.sh`: only b6v1's STL.

## After that
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
