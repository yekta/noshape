# look: handoff (2026-12-27, 05:44 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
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
| `agent/look-faults` | (branch only) | `8d97b5e6ad`, five proper commits: faults 1 to 6 and the dialog leftovers. Theme test and guard green; the last commit isn't compiled yet (`ff4` does it) |
| `agent/look-fields` | look-faults | `b2053ac4a0`, two commits on look-faults: what is typed starts at one distance in every dialog's field (`TextBoxLook.bare`), the Configuration fields end where the filter box does. Not compiled yet (`ff5`). **Lands after its pictures; for look-faults check out `agent/look-faults` first** |
| `agent/look-mesh` | look-mesh | `fa6aeeee1e`, one clean commit on main `e900033f25`: **NOT READY** (thin torus face, below). Fix on top, squash, keep the base `e900033f25` until the gate (main's side is built for it). `parked/look-mesh` is this old version. Steps before: `agent/look-mesh-wip`. Never commit `crates/kernel/tests/zz_probe.rs`, `mod zz_probe;` in `tests/all.rs`, `.zzb.sh`, `.zzt.sh` |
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
- `look-gate` on vibe2 is **stopped for good for `fa6aeeee1e`**: its main script (pid 1730564 here) stands still (SIGSTOP), my branch's build is killed; only main's build (`bool-gate-base`) goes on, the new version uses it. When `/root/look-mesh-scratch/gate-build-base.log` ends in "Finished": `systemctl stop look-gate`. New gate: not before qa's takes are done (about 06:45), and its replays only after `/root/bool-scratch/c2/o53/gate.out` ends with END (bool's 0053+0054 first; `gatehold.sh <pid of the new gate's main script>` does it, change the sha in its check).
- `look-audit` (`audit1.sh` -> `audit1.finished`): Classic against New step by step on spark, waits behind qa's takes. qa's dev build `main1729fc2c`: only the ratio counts.
- `look-ff5` (`ff5.sh` -> `ff5.finished`, `win/ff5/light/...`): waits for `whole.finished`, then builds `agent/look-fields` from the worktree look-faults on ymini2 and draws 13 dialogs. **Start no other rb.sh to ymini2 from look-faults before `ff4` has run: it would replace its source.**
- `look-mut3` (`mut3.sh` -> `mut3.finished`), ymini ticket 1798347547.29593, aside: the mesher's tests with one rule broken at a time (`off`, `noswap`, `hair`, `seed`, `bent`; `none` must pass). It copied the source at 04:59. `seed` must fail `a_face_whose_sides_meet_at_a_pinch_starts_on_the_right_one`; if it doesn't, that test proves nothing.
- spark `look-sk4` waits aside.

## The mesh faults (P1, the user's report; files are PRIVATE)
MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH. Files: vibe2 `~/lead-private/goggles-1227` (`native/mesh_pinch_fillet.noshape`, `native/display_mesh_fillet.noshape`, `bug7/b6v1.noshape` Part 1).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies, to delete when done: vibe2 `~/tmp/look-gog`, local `/root/look-scratch/gog/`.
- **Cause, one for all three**: one face our mesher declines sends the faces on its curved edges, often the whole part, to BRepMesh, which leaves holes or distorts faces.
- **The bar (lead)**: no open edges at any quality, display and export, on all four files; each face's area within the quality's own error. Never loosen "a boundary node off the surface". An export that can't be closed says so (`agent/look-stl`).
- **Where it stands**: `fa6aeeee1e` holds both bars on the four files and the 873 bodies (+3 % fine, +7 % medium), **but psui found it worse than main on `s48.step`, face 3** (0-based; all 41 faces ours): area +20 % at q 3, +210 % at q 6, 9 open sides at q 1 (faces 18, 21), `GAPS` 11606 / 4918 (sides used twice the same way round), 70847 triangles against 9202, 530 ms against 8. Main: face 0 wound wrong in places (area +45 % at q 3), cured by mine. Files (private): `gog/ps/{s48,b0}.step`, outputs `gog/ps/{main,new}`, psui's `/root/psui-scratch/gg/{prm,pr}` and vibe2 `~/tmp/psui/gg`.
- **What face 3 is**: a quarter round (tube radius 0.2) all the way round a ring (radius about 15), two whole-circle rims and a seam; beside it a flat ring about 1 mm wide (plane 5) and a cylinder. A step's sag at coarse is larger than the round is wide.
- **Cause, as far as read** (`mesh_body_with`'s loop and `coarse_steps` in `crates/brep/src/mesh/mod.rs`; not proved, no trace yet): `coarse_steps` picks the largest steps until the *sum* over the face is in budget, so it halves one rim and not the other (plane 5 alone asks for rim 27 again and again: the debug lines say "edges {27} split again"). Then the round has one fine and one coarse rim, its triangles run from side to side and stand up. Idea: a chosen step takes the steps across from it along (the other rim's, when they are longer than half of it and their sag is a good part of the width there), and a round of cuts that makes a face's error larger is not kept.
- **Next**: 1. A test with made-up sizes in `crates/brep/src/mesh/tests.rs` (flat ring, thin quarter round, cylinder; `mesh_body`; every face's area against the exact one and no side used twice the same way round, at q 6 / 3 / 1 / 0.24: `linear 0.1 q, angular 10 deg x q`), beside `a_thin_ring_keeps_its_area_at_every_quality`. It must fail on `fa6aeeee1e`. Builds of made-up tests may run on spark or a Mac (`NOSHAPE_RB_HOST=spark tools/tiers/rb.sh cargo test -p noshape-brep --lib mesh::`), those with the private files only on vibe2 (load 112 at 05:42) and here.
  2. Wider (lead): thin torus faces made up too: narrow strips, across the seam, nearly closed rings (a notch 0.1 mm wide, as face 0). And **every face's area of the 873 bodies against its true area at every quality, each face worse than on main listed** (the probe's `off` compares with the finest mesh only; `ord` prints no areas yet), and `GAPS` against main in all files: mine has 128 in the big plate at very fine and 3 in the hollow part at fine, main's not looked at.
  3. `b0.step` (209 faces, 15 B-spline): 134 of 207 ours with main and mine, 12 to 60 open sides. Same cause: put it in; otherwise a ticket and next (lead: it doesn't hold this up).
  4. The four files and the 873 bodies again, `mut3.finished` (`none` must pass, `seed` must fail `a_face_whose_sides_meet_at_a_pinch_starts_on_the_right_one`), squash, guard, sha to the lead **and to psui** (it renders its section again), gate.
- **When landed** (look inside each first): delete vibe2 `~/tmp/look-gog`, local `gog/` (with `gog/ps`), `ordloc`, `probe-bin`, `pg/gog1.png`, the worktree `look-mesh-gate` and its copy on vibe2, `parked/look-mesh`. Release note given to the lead: "Parts with large trimmed faces or very narrow fillet ends no longer show black, missing or collapsed faces, and their STL files have no gaps."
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
