# look: handoff (2026-12-27, 05:38 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- Order (lead, 05:35): mesh gate after bool's; if it passes: rebase, the mesher's tests again, queue the land without asking. Six pictures: look at each at 200 %, light and dark, whole windows, send the paths only when all six are right. A failed land of the export change comes before anything else. One ticket per Mac.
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
| `agent/look-faults` | (branch only) | `8d97b5e6ad`, five proper commits: faults 1 to 6 and the dialog leftovers. Theme test and guard green; the last commit isn't compiled yet (`ff4` does it) |
| `agent/look-fields` | look-faults | `cb0a85fc3a` on top of look-faults: what is typed starts at one distance in every dialog's field (`TextBoxLook.bare`, new look only). Not compiled yet (`ff5`). **Lands after its pictures, not with look-faults: check out `agent/look-faults` first** |
| `agent/look-mesh` | look-mesh | **`fa6aeeee1e`**, one clean commit on main `e900033f25`, also `parked/look-mesh`; the steps before are in `agent/look-mesh-wip`. Never commit `crates/kernel/tests/zz_probe.rs`, `mod zz_probe;` in `tests/all.rs`, `.zzb.sh`, `.zzt.sh` (remove them before landing) |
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
Scripts and logs are in `/root/look-scratch`; each `.finished` / `.done` file appears when its run is over.
- `look-ff4` (`ff4.sh` -> `ff4.log`, `ff4.finished`, pictures `win/ff4/<theme>/<scene>/NN.png`), ymini2 ticket 1798348347.18478, in `slotq.aside` at 05:19 (the lead's script moves it; leave it). Builds the app, then `rel-pics`, `s-cfg-visibility`, `s-ver-version-menu-properties`, `s-rel-rc-add-items` in both themes, `s-shortcut-shift-slash` and `sk-look` in dark, the box tests, the drag. **Then it starts `whole.sh` itself** (Classic against New in the 3D view -> `whole.finished`); I stopped the 05:10 timer for that, so that the pictures come first. `whole.sh` needs the worktree look-sketch (`.y/whole.rs`) and ymini2 `agents/look-panels`.
- `look-gate` (`tools/bool/gate.sh fa6aeeee1e` on vibe2 -> `gate.log`, `gate.finished`; its own log `/root/look-mesh-scratch/`): started 05:31. Its builds go on; `look-gatehold` (`gatehold.sh 1730564`, `gatehold.log`) has its main script stopped until `/root/bool-scratch/c2/o53/gate.out` ends with END or says "gate not started" (lead: bool's 0053+0054 gate first), then lets it go on by itself.
- `look-ff5` (`ff5.sh` -> `ff5.finished`, `win/ff5/light/...`): waits for `whole.finished`, then builds `agent/look-fields` from the worktree look-faults on ymini2 and draws 13 dialogs. **Start no other rb.sh to ymini2 from look-faults before `ff4` has run: it would replace its source.**
- `look-mut3` (`mut3.sh` -> `mut3.finished`), ymini ticket 1798347547.29593, aside: the mesher's tests with one rule broken at a time (`off`, `noswap`, `hair`, `seed`, `bent`; `none` must pass). It copied the source at 04:59. `seed` must fail `a_face_whose_sides_meet_at_a_pinch_starts_on_the_right_one`; if it doesn't, that test proves nothing.
- spark `look-sk4` waits aside.

## The mesh faults (P1, the user's report; files are PRIVATE)
MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error. Never loosen "a boundary node off the surface". An export that can't be closed says so (`agent/look-stl`).
- **Where it stands (05:38)**: both bars hold on `fa6aeeee1e` (no log lines). Four files: 0 open at every quality, view and STL; areas within the error (worst medium -2.3 %, coarse +9.2 %). The plate has one side used by four triangles at fine and very fine: closed. 873 bodies: fine 4329 -> 4452 ms (+3 %), medium 2737 -> 2931 (+7 %); none over 20 % and 0.1 s. Four open sheets have more free sides than on main, none a gap (lead: fine).
- **Next**: `gate.finished`. PASS: remove the probe files, rebase, the mesher's tests again (`cargo test -p noshape-brep --lib mesh::`, kernel `mesh_repair::`), guard, land. FAIL or CHECK: fix, gate again. Then `mut3.finished`: `none` must pass, `seed` must fail `a_face_whose_sides_meet_at_a_pinch_starts_on_the_right_one`, or that test proves nothing.
- **When landed** (look inside each first): delete vibe2 `~/tmp/look-gog`, local `gog/`, `ordloc`, `probe-bin`, `pg/gog1.png`, the worktree `look-mesh-gate` and its copy on vibe2, `parked/look-mesh`. Release note given to the lead: "Parts with large trimmed faces or very narrow fillet ends no longer show black, missing or collapsed faces, and their STL files have no gaps."
- **How**: `bash /root/look-scratch/meshp.sh <tag>` builds on vibe2 (one build slot), then measures here one at a time (`LP=lprobe4` for all four files; `WAIT=<file>` to wait first); `meshp.show` prints it. `brt.sh` runs only the mesher's tests. `mod.zz.rs` is the older version with area lines (`ZZ_AREA=1`), `clean_zz.py` takes such lines out. `ords.sh`: the 24 slowest bodies in under a minute; `ordp.sh <0..3>`: a quarter of all; `lfine.sh`: only b6v1's STL.

## After that
0. Pictures: read `ff4.finished` and look at `win/ff4` at full size, light and dark. If the app didn't compile: fix, queue again the same minute, one line to the lead. When all six are right: paths to the lead, qa told that Classic's sketch pictures change, land `agent/look-faults`, design told (above).
1. Read `whole.finished`; then the interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (a `--profile ui-bench` build), `uiaudit-cmp.py <out>`. The run is untried.
2. Clean up: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches. `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
