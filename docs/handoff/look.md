# look: handoff (2026-12-27, 07:44 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- Order (lead, 05:52): two more small faults, the drag speed and the three Configuration visibility rows on one branch; look at both points at 200 %, light and dark, **then queue the branch without asking** and send the lead the new sketch picture's path (`sk-fill/134.png`) for the user. The drag within 5 % of main **in an optimised build**. The mesh commit by 12:00 matters more; **tell the lead before starting its gate**. design owns the feature panel's filter field, rows and bar: leave them.
- Context fills fast (262k in 13 minutes): never list `*.finished` or whole folders, no whole-window pictures (small crops only), code in pieces of at most 40 lines, one `grep` instead of several files at once.
- Order (lead, 05:42): **go straight on with the thin torus face** (below). New mesh commit by **12:00**, then the lead fits its gate in for the 17:00 release; not right by then: the next release, the bar stays. Six pictures separately: paths as soon as all six are right (200 %, light and dark, whole windows). A failed land of the export change comes first. One ticket per Mac. After a gate that passes: rebase, mesher's tests again, queue the land without asking.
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
| `agent/look-faults` | (branch only) | `8d97b5e6ad`: faults 1 to 6 and the dialog leftovers. Compiled, box tests of all eight ui crates passed, all six pictures approved by the lead (05:52). Lands together with `agent/look-fields` |
| `agent/look-fields` | look-faults | **`9b4c07605c`** on look-faults: typed text starts at one distance; Configuration fields end where the filter box does; sketch points write no depth in the new look; documents table ends where the folders do; Configuration visibility rows in line; and new: a big sketch's curves and fills are split on every core (rayon in crates/scene), **not compiled yet** |
| `agent/look-mesh` | look-mesh | **`5b446141e9`** (work in progress on `4d86a00072`; base `e900033f25`: keep it until the gate). **Not compiled, not tested**; last measured version `4d86a00072` |
| `agent/look-stl` | look-sketch | **queued to land 05:01 as `5d9759cfff`**: an export whose mesh has gaps says so. Its tests passed on ymini (ops 18, coverage 12, app checked) |

`agent/look-after-before`, `-old`, `agent/look-top`, `agent/look-stack`, `agent/look-faults-wip` are backups. The worktree look-sketch also holds `.y/whole.rs` for the 05:10 run (never commit it): keep it until then. design's `design-cut` changes the same four dialog files as look-faults: whoever lands second rebases.
When it lands: tell design the sha, that faults 4 to 6 touch `release_dialog.rs` (design's branch does too), and: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48.

## The six faults (lead, from the pictures at 200 %)
Seen at full size in `win/ffp/{light,dark}/<scene>/NN.png` (whole windows, 3200 wide):
- **Right, light and dark**: 1 sketch curves (`sk-fill/134`, `137`), 2 picture box (`docs-pics/07`, `14`), 3 Create. **Right in light, the text and notes too**: 4 to 6 in the release dialog (`rel-pics/20`, `24`), dark seen in the overview. `sk-look` right in light.
- **Leftovers fixed in `8d97b5e6ad`, to be seen in `ff4`**: the row's corner mark at the dialog's outer edge; Revision and Part number text 13 px in instead of 10 (`typed_side`); Add Items' left column 8 px left of the title (`modal_beside`); Configuration visibility: grey ground (`modal_frame`, also input propagation and both configuration id dialogs) and its heading further in than the title.
- Input propagation's dialog wasn't seen: the test document has no references (a notice comes instead).
- Box tests (`stands_on_the_scale`) of all eight ui crates passed before that commit; `ff4` runs them again. The test of a circle zoomed into passed.
- **The drag has no timing yet**: `live_speed_1125` stopped on its own set-up in the third drag, with and without the split. `ff4` does two drags a run instead.
- The ~35 fields in other dialogs that start their text 13 to 15 px in: `agent/look-fields`, one change in the shared component; `ff5` shows the dialogs.

## In flight (units, don't start again)

- `look-ff7` (`ff7.sh` -> `ff7.log`, `ff7.finished`, pictures `win/ff7/<theme>/<scene>/NN.png`): ymini2, queued 07:14. Builds `agent/look-fields`; `docs-pics` and `s-cfg-visibility` dark, 12 dialogs with fields light (left out while someone is at the Mac, a second try at its end), box tests, then the drag six times with and without the finer curves; then `whole.sh` (-> `whole.finished`).
- Its forerunner `ff6.finished`: **right at 200 %**: sketch point light and dark (no smudge), table lines' right ends, Configuration visibility light. **Drag too slow before `9b4c07605c`**: biggest sketch a move +10 % (least +3 %), letting go +34 % (least +15 %); the bar is 5 %. Hence the work on every core; `ff7` measures it.
- `look-who` (`who.sh` -> `who.log`, `who.finished`; vibe2, waiting for its one build slot since 07:36): mesher's tests and the probe of `5b446141e9`'s mesher without the dome test -> `ordloc/ar-who`.
- `look-br` (`br.sh` -> `br.finished`; ymini, queued 07:38): the mesher's tests with the new dome test, then again without the domes' rounds (the dome test must fail there, else it proves nothing).
- `look-audit` (spark slot -> `audit1.finished`): still waiting in the queue at 07:41; my shell that waited for it ran out of time, the unit goes on.
- The old gate (`fa6aeeee1e`) was ended by the lead.

## The mesh faults (P1, the user's report; files are PRIVATE)

MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error. Never loosen "a boundary node off the surface". An export that can't be closed says so (`agent/look-stl`).
- **Newest (07:44), `5b446141e9` on `4d86a00072`**: `4d86a00072` is over the speed limit: 873 bodies +8 % at fine, **+13 % at medium** (limit 10 %; measured while other probes of mine ran), no body 20 % and 0.1 s slower. Traced in 2175fb and 6c7570: a face is refined for its area though its edges are about to be split and it is meshed again (6 rounds of ~5 ms in 6c7570). The change: `Outline.asks`/`asked`, `Asked.rough`, `coarse_steps(.., before)`: such a face skips the area rounds; one still rough at the end is meshed once more. It can change results, so every measurement is to be repeated on it. New test `a_dome_keeps_its_area_at_every_quality`.
- **Faces off in s48 and b0, not judged yet** (`4d86a00072`, both 0 open at every quality): s48 face 0 -4.1 % at fine; b0 14 -0.7, 20 -0.6 % at fine, 12 +4.1, 11 +3.7 % at medium; p1d face 20 +0.6 % at fine. These compare with our own very fine mesh, not the true area. `zz_probe::areas` now reads .step too (`ORD`=a list of paths): run it with `ar-who`.
- **d63a at coarse explained**: faces 46 to 49 against 58 to 61 use sides the same way round; main has the same at q 3, 1 and 0.24, and in its display at 6. No new fault.
- **Before 07:44**: `agent/look-mesh` = `4d86a00072`, on `109763c0e1`, `def09dfd81` (b0's edge, a fault of its own), `0e1b0e350a`, `9c85c3aae2`, `e08848b78f`, `fa6aeeee1e`. Nothing uncommitted but the probe files (never commit: `zz_probe.rs`, `mod zz_probe;`, `.zz*`).
- **Thin rounds, proved causes**: rows between the rims kept coarse steps of their own while the rims were cut finer (now `narrow` also asks the rows' own sag); a neighbour's narrow ring cut one rim later (now `rims_alike` runs after every `halve`, `finer_steps` joins both rims' steps); `coarse_steps` guessed a strip's area (now `strip_area` says it, budget of the face's own area); `near` per edge from its faces' size, not the body's.
- **Made-up rounds** (boss, bore, chamfer; whole, across the seam, nearly closed): 187 wrong of 3,000 before, 0 of 9,000 now; 240 of them are a test (`rounds_of_any_size_beside_any_ring_keep_their_area`). `sweep.sh` runs the large one (`sweep.rs`).
- **873 bodies, every face against its true area** (`ordloc/ar.cmp`, `ar.full`; of `4d86a00072`), faces over the allowed error, ours against main: coarse 112/257, medium 174/547, fine 151/376, very fine 78/95; triangles +8/+4/+1/+1 %. **Worse than main and over the error only**: d5cd faces 40, 45, 50, 55 (broken cones, tip 0.77 mm off: 4.8 against 1.6 % fine) and 6c75 face 5 (0.17 mm2: -0.91 against -0.61 % fine).
- **Open sides (export)**: bodies 227/228, 227/228, 227/227, 228/228. The six with more than main (04d7, 09489, 0b6c, 5f8a, a0f2, 242a) have them only on edges with one face (open sheets, finer steps there), checked with `zz_probe::free`; 242a is alike in the display. Open question: d63a at coarse has 26 sides used twice the same way (main 0, and main has one face 28.7 % wrong there); look which face, probably the display's winding.
- **Fixed 06:40 to 07:15**: 50a8/763e (`near_v`); ae90a's 21 open sides (a kinked B-spline edge was halved down to nanometres before the kink: `from_inside`, test `a_kink_in_an_edge_leaves_no_run_of_ever_shorter_steps`); fe89 (rows cut finer stand up against the next: `off_area(.., everywhere)`); d4ee (faces with a pole are now repaired too when too flat, undone if a round does not help).
- **s48 is closed at every quality** (its faces: see Newest). **b0 found**: one edge ends 1.5e-7 past its curve's end, was refused, 73 faces went to BRepMesh. With `def09dfd81`: 207 of 207 ours, 0 open at every quality. The lead's rule: another cause = a ticket and next; ask whether its five lines may go through the same gate.
- **Next**: 1. `who.finished` and `br.finished`: compile errors, tests. 2. True areas of s48, b0 and p1d; fix what is over the error. 3. On the version handed over: `arnew.sh` (areas, open sides), `ordall.sh` (speed; copies: `ordloc/bin-new` must be the new probe, and no other probe of mine at the same time), `lprobe4.sh` (four private files, needs `probe-bin`), `sweep.sh`, `mut3.sh`, kernel `mesh_repair::` tests. 4. Squash on `e900033f25` without the probe files, guard, sha to the lead (with the faces worse than main) and psui; **tell the lead before the gate**, which waits for END in `/root/bool-scratch/c2/o53/gate.out` (at `l1`, 07:40). 5. b0's edge fix (`def09dfd81`) as its own commit in the same gate: asked the lead three times, no answer; without a yes it is left out and gets a ticket.
- `tsx.py <bin> <list> [n]` prints a mesh's debug lines with their times; single bodies `ordloc/one-<id>.txt`.
- **One run in this tree at a time**: rb.sh's copy is shared; before a build after `arnew.sh old` run `xargs touch -c < /tmp/look-zzl` (else main's kernel files stay in it and our mesher takes 0 faces). Scripts: `quick.sh` (tests and probe `ordloc/ar-dbg` in one build), `dbg.sh` (probe with debug prints `ordloc/ar-dbz`, `ZR=<face>`; test `zz_probe::who` with `PROBE_Q` lists open sides by face), `arnew.sh` (unit `look-arnew`, 2 to 4 min), `sweep.sh`, `torx.py`, `anyx.py`.
- **When landed** (look inside each first): delete vibe2 `~/tmp/look-gog`, local `gog/` (with `gog/ps`), `ordloc`, `probe-bin`, `pg/gog1.png`, the worktree `look-mesh-gate` and its copy on vibe2, `parked/look-mesh`. Release note given to the lead: "Parts with large trimmed faces or very narrow fillet ends no longer show black, missing or collapsed faces, and their STL files have no gaps."
- **How**: `bash /root/look-scratch/meshp.sh <tag>` builds on vibe2 (one build slot), then measures here one at a time (`LP=lprobe4` for all four files; `WAIT=<file>` to wait first); `meshp.show` prints it. `brt.sh` runs only the mesher's tests. `mod.zz.rs` is the older version with area lines (`ZZ_AREA=1`), `clean_zz.py` takes such lines out. `ords.sh`: the 24 slowest bodies in under a minute; `ordp.sh <0..3>`: a quarter of all; `lfine.sh`: only b6v1's STL.

## After that
0. Pictures: when `ff7.finished` is there: the fields of the 12 dialogs, tables and Configuration visibility in dark, crops only; if someone was at the Mac again, queue them once more. Right and the drag within 5 %: queue `agent/look-fields` (landv.sh look-faults), the path to the lead, qa told that Classic's sketch pictures change, design told (above).
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
