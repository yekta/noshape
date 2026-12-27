# look: handoff (2026-12-27, 10:58 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- **Orders (lead, about 10:50)**: (1) the picture branch lands as it is, **in the queue by 14:00**: no drag number from a Mac by 12:45 means one comparison on spark or vibe2, both versions
  alternating in one run; letting go in the 200-curve sketch less than 20 % or 0.1 s slower: land it without asking. (2) Then SKETCH-INK-BY-WHAT-LIES-BEHIND (DECISIONS, DESIGN; next release, before
  the mesh commit). Show the lead the dark sketch on a light part, on a dark part and across the part's edge, checked at 200 %; a text keeps one ink, chosen under its middle, no flicker while the view
  turns; the 200-curve sketch no slower to draw. (3) The mesh commit: next release; tell the lead when it is measured, before its gate, which comes after bool's 0055 gate.
- Order (lead, 08:49): 242a83fe may stay as it is in the mesh commit (its own P2 ticket, a fix in a commit and gate of its own); tickets with the counts at the limit itself and all six bodies; the release note may not promise "no gaps": large trimmed faces and narrow fillet ends no longer show black, missing or collapsed.
- Mac clean-up: a copy unused for an hour goes when the Mac is over its cap (mine went at 12:00 Mac time): touch it while a ticket waits (`ff9.sh` does).
- Context fills fast (262k in 13 minutes): never list `*.finished` or whole folders, no whole-window pictures (small crops only), code in pieces of at most 40 lines, one `grep` instead of several files at once.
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
| `agent/look-fields` | look-faults | **`19d5d2386d`**: the picture branch (faults 1 to 6 in it), on main `c8b5b4e191`. All seen and tested except its last commit (section view and Flatten panels: one button had two hover looks, a debug build stopped there, main too; a test opens the panels in each new theme) and the drag timing |
| `agent/look-ink` | look-sketch | `50c5a9d94a` on look-fields: the ink rule, **not compiled yet** (below) |
| `agent/look-mesh` | look-mesh | **`66bb891ce0`**, the one mesh commit, on main `c8b5b4e191` with OCCT 0053/0054; a step's loss measured in eighths. **Green (10:53)**: 50 mesher tests, 4000 made-up slivers at 4 qualities. `look-edge` (`d84e79a5bd`) = b0's edge fix, own gate after it |

`agent/look-after-before`, `-old`, `agent/look-top`, `agent/look-stack`, `agent/look-faults-wip` are backups. The worktree look-sketch also holds `.y/whole.rs` for the 05:10 run (never commit it): keep it until then. design's `design-cut` changes the same four dialog files as look-faults: whoever lands second rebases.
When it lands: tell design the sha, that faults 4 to 6 touch `release_dialog.rs` (design's branch does too), and: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48.

## The six faults (lead, from the pictures at 200 %)
Seen at full size in `win/ffp/{light,dark}/<scene>/NN.png` (whole windows, 3200 wide):
- **Right, light and dark**: 1 sketch curves (`sk-fill/134`, `137`), 2 picture box (`docs-pics/07`, `14`), 3 Create. **Right in light, the text and notes too**: 4 to 6 in the release dialog (`rel-pics/20`, `24`), dark seen in the overview. `sk-look` right in light.
- **Leftovers fixed in `8d97b5e6ad`, to be seen in `ff4`**: the row's corner mark at the dialog's outer edge; Revision and Part number text 13 px in instead of 10 (`typed_side`); Add Items' left column 8 px left of the title (`modal_beside`); Configuration visibility: grey ground (`modal_frame`, also input propagation and both configuration id dialogs) and its heading further in than the title.
- Input propagation's dialog wasn't seen: the test document has no references (a notice comes instead).
- Box tests (`stands_on_the_scale`) of all eight ui crates passed before that commit; `ff4` runs them again. The test of a circle zoomed into passed.
- The ~35 fields in other dialogs that start their text 13 to 15 px in: `agent/look-fields`, one change in the shared component; `ff5` shows the dialogs.

## In flight (units, don't start again; results `/root/look-scratch/<name>.finished`, running logs `<name>.log`)
- `look-ff11` (ymini2, queued): app built with the Mac picture patch, the two section view scripts in light and dark (`win/ff11`; none may say 0 pictures), `new_look_tests::` of part-studio-ui.
- `look-ffm` (ymini2, starts after ff11): the drag on the GPU, with and without the finer curves, six pairs. `python3 ffstat.py ffm.finished` gives medians and paired ratios. vibe2's run (no GPU, load 50) gave
  S200 release 3.0 by the medians, but pairs from 0.9 to 12, values either ~100 or ~600 ms in both versions: noise.
- `look-mpb` (vibe2): the kernel probes of the mesh commit and of main on the new OCCT -> `ordloc/ar-eig`, `ordloc/ar-main`, and `mesh_repair`'s tests.
- `look-ink` (vibe2, after mpb): compiles `agent/look-ink`, tests of render and scene. **The worktree look-sketch must be on `agent/look-ink` then.**
- `look-audit` (spark): still in the queue. ymini's queue is held for core and skasm (`slotq.aside`).

**Then, picture branch**: ff11 right and ffm under the bar -> guard, `landv.sh look-faults`; tell the lead the sha, qa that Classic's sketch pictures change (smoother curves), design the sha and what touches its files
(faults 4 to 6, `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head`, dialog title row 52 against 48, typed-text start in fields).
**Then, mesh**: areas and speed of `ar-eig` against `ar-main` (`arrun.sh`, `ordall.sh`, `lprobe4.sh` read `ordloc/ar-old`, `bin-old`, `bin-new`, `probe-bin`: put the new ones there, `ar-main` measured first
for `ar-old.out`), `muts.sh`, then `ckp.sh` (242a83fe's cause), tell the lead.

## The ink rule (`agent/look-ink`)
- **Done**: tokens `view3d.other-ink` (Light holds Dark's inks and the other way round; a test keeps them equal; theme tests green). `Instance::asks_other_ink` marks parts, `Instance::ink` (`Own`, `Other`) lines and
  points: the parts are marked in the stencil where they are front-most (bit 4), each ink is drawn on its side only, so a line changes exactly at the part's edge. `view_look::asks_other_ink(colour)` picks the
  ink with the better contrast; `in_other_ink` maps a sketch's colours. Builder and `sketch_overlay` draw both only when a part asks. Hovered and picked lines take the other ink's in the shader.
- **Left**: the texts (`sketch_dimension_fills`, the labels below it, `dimension_label_colors`, `ring_text`, shown sketches' dimensions in `shown_dims.rs`): one ink per value from what the ray through its middle meets
  first (`noshape_model::interaction::entities_along_ray`), chosen anew only while the view stands still. Cut faces of a section (caps) don't mark yet. WGSL check, a render test (one line over a light part, a dark
  part and the ground), pictures, drag time against look-fields.

## The mesh faults (P1, the user's report; files are PRIVATE)

MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error. Never loosen "a boundary node off the surface". An export that can't be closed says so (`agent/look-stl`).
- **Counts at the limit itself, now / main** (the 08:45 numbers below left out faces up to a tenth past it): coarse 133/317, medium 180/574, fine 157/392, very fine 80/101. Five faces are further off than on main: d5cd8b8d's 40, 45, 50, 55 and 6c757095's 5.
- **242a83fe**: open on main at every quality; export at coarse 197 open sides against 186; its display mesh has 147 on both, none on an outer edge, 50 of them at four edges where three faces meet. The other five with more are open sheets' outer edges. Whether the 11 are gaps: `ckp.finished`.
- **Tickets written, not landed**: `/root/look-scratch/tickets-mesh.diff` (MESH-FACE-AREA-REST with every face at fine, MESH-OPEN-242A83FE; put its cause where it says CAUSE_HERE). They describe the fixed mesher: land them with the mesh commit, or say so in them.
- **Newest (08:45), `4f00793289`, all measured on it** (`ordloc/ar-noedge`): 873 bodies' faces over the error, ours/main: coarse 110/257, medium 162/547, fine 141/376, very fine 78/95; triangles +8.6/+4.5/+1/+1 %; open export bodies 227/228, 227/228, 227/227, 228/228. Speed: fine 5369 -> 5471 ms (+2 %), medium 3614 -> 3604 (0 %), no body 20 % and 0.1 s slower. The four private files: no open side at any quality, display and STL (`gog/l-zu.txt`). mesh_repair's 5 tests pass.
- **Private parts' areas against main** (`gog/tcmp.py gog/true-ar-old.out gog/true-ar-noedge.out`): no face worse than on main but p1d's (11 of 0.0 mm²; 14, 15, 20, 22, 41, 98: the file's edges and surface disagree, OCCT's own very fine mesh is off alike). b0 without the edge fix is exactly main's (134 of 207 faces ours, up to 59 open sides at coarse); with it (`ar-who`, `eb52cf1b5a`) 207 of 207, 0 open, only faces 11 and 12 over at medium, no worse than main: measure them again with the sliver fix.
- **Flat slivers, the cause**: `most_sag` took a step's loss for an arc's (a twelfth of turn x chord²); a spline that bends in one place loses an eighth, so the quick check passed faces it should have looked at. Now an eighth.
- **`seed`**: the pinch test now starts the outline from each of the four sides; whether it fails without the rule is in `muts.finished`. If it still passes, drop the rule or find the face it is for (private files, x86 build on vibe2).
- **d63a at coarse explained**: faces 46 to 49 against 58 to 61 use sides the same way round; main has the same at q 3, 1 and 0.24, and in its display at 6. No new fault.
- **Before 07:44**: `agent/look-mesh` = `4d86a00072`, on `109763c0e1`, `def09dfd81` (b0's edge, a fault of its own), `0e1b0e350a`, `9c85c3aae2`, `e08848b78f`, `fa6aeeee1e`. Nothing uncommitted but the probe files (never commit: `zz_probe.rs`, `mod zz_probe;`, `.zz*`).
- **Thin rounds, proved causes**: rows between the rims kept coarse steps of their own while the rims were cut finer (now `narrow` also asks the rows' own sag); a neighbour's narrow ring cut one rim later (now `rims_alike` runs after every `halve`, `finer_steps` joins both rims' steps); `coarse_steps` guessed a strip's area (now `strip_area` says it, budget of the face's own area); `near` per edge from its faces' size, not the body's.
- **Made-up rounds** (boss, bore, chamfer; whole, across the seam, nearly closed): 187 wrong of 3,000 before, 0 of 9,000 now; 240 of them are a test (`rounds_of_any_size_beside_any_ring_keep_their_area`). `sweep.sh` runs the large one (`sweep.rs`).
- **873 bodies, every face against its true area** (`ordloc/ar.cmp`, `ar.full`; of `4d86a00072`), faces over the allowed error, ours against main: coarse 112/257, medium 174/547, fine 151/376, very fine 78/95; triangles +8/+4/+1/+1 %. **Worse than main and over the error only**: d5cd faces 40, 45, 50, 55 (broken cones, tip 0.77 mm off: 4.8 against 1.6 % fine) and 6c75 face 5 (0.17 mm2: -0.91 against -0.61 % fine).
- **Open sides (export)**: open bodies, now / main: 227/228, 227/228, 227/227, 228/228. Six have more open sides than on main: 242a83fe above, the rest open sheets' outer edges. No body closed on main is open now.
- **Fixed 06:40 to 07:15**: 50a8/763e (`near_v`); ae90a's 21 open sides (a kinked B-spline edge was halved down to nanometres before the kink: `from_inside`, test `a_kink_in_an_edge_leaves_no_run_of_ever_shorter_steps`); fe89 (rows cut finer stand up against the next: `off_area(.., everywhere)`); d4ee (faces with a pole are now repaired too when too flat, undone if a round does not help).
- **s48 is closed at every quality** (its faces: see Newest). **b0 found**: one edge ends 1.5e-7 past its curve's end, was refused, 73 faces went to BRepMesh. With `def09dfd81`: 207 of 207 ours, 0 open at every quality. The lead's rule: another cause = a ticket and next; ask whether its five lines may go through the same gate.
- `tsx.py <bin> <list> [n]` prints a mesh's debug lines with their times; single bodies `ordloc/one-<id>.txt`.
- **One run in this tree at a time**: rb.sh's copy is shared; before a build after `arnew.sh old` run `xargs touch -c < /tmp/look-zzl` (else main's kernel files stay in it and our mesher takes 0 faces). Scripts: `quick.sh` (tests and probe `ordloc/ar-dbg` in one build), `dbg.sh` (probe with debug prints `ordloc/ar-dbz`, `ZR=<face>`; test `zz_probe::who` with `PROBE_Q` lists open sides by face), `arnew.sh` (unit `look-arnew`, 2 to 4 min), `sweep.sh`, `torx.py`, `anyx.py`.
- **When landed** (look inside each first): delete vibe2 `~/tmp/look-gog`, local `gog/` (with `gog/ps`), `ordloc`, `probe-bin`, `pg/gog1.png`, the worktree `look-mesh-gate` and its copy on vibe2, `parked/look-mesh`. Release note given to the lead: "Parts with large trimmed faces or very narrow fillet ends no longer show black, missing or collapsed faces, and their STL files have no gaps."
- **How**: `bash /root/look-scratch/meshp.sh <tag>` builds on vibe2 (one build slot), then measures here one at a time (`LP=lprobe4` for all four files; `WAIT=<file>` to wait first); `meshp.show` prints it. `brt.sh` runs only the mesher's tests. `mod.zz.rs` is the older version with area lines (`ZZ_AREA=1`), `clean_zz.py` takes such lines out. `ords.sh`: the 24 slowest bodies in under a minute; `ordp.sh <0..3>`: a quarter of all; `lfine.sh`: only b6v1's STL.

## After that
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
