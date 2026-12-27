# look: handoff (2026-12-27, 00:46 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- `look-after` lands when its pictures are right at 200 %, light and dark; no further word needed. Then the paths of three sketch pictures to the lead, light and dark:
  with dimensions, a hovered and a selected line, an open sketch on a part. Design's cut lands on top: tell design the landed sha.
- Corners (DECISIONS): no item rounder than 8; the outer corner is the inner one plus the room only between two rounded shapes 8 px or less apart; dialogs and messages 12;
  feature dialogs and side panels 16. Check any 8 px card in or beside a 12 px one of the same kind in the pictures.
- The theme page goes into the commit that adds the keys; run the theme test here before queueing anything (`CARGO_TARGET_DIR=/root/look-scratch/theme-target`, seconds when warm).
- Before New becomes the default: the whole new look against whole Classic, same three documents and size, one ticket on ymini2 after 05:00.
- `sk4` on spark stays aside until 27 December. The cube's corner patch narrows on a steep face and stays as it is. One highlight colour. Names stay whole. Never change what is hit.
- At most 40 lines cut at 160 characters per command; pictures as crops of at most 800 x 600; send only pictures I've checked.
- spark (the user's machine): through its queue, 5 apps, at most 40 min. One copy of mine per host. End the turn at 180k.

## Branches
| Branch | Worktree | State |
|---|---|---|
| (on main) | - | the pages, the cube's light and its test on a tie (`1729fc2c75`) |
| `agent/look-after` | look-sketch | `2b3c127ceb`, 18 commits on the lead's `cf2553e847` (corners, queued; not on main at 00:43): sketch, version graph and import switches, panels, round joints, narrow windows, releases, 12 px insets, cards at 8, dialogs at 12. Theme tests and guard green; not compiled beyond the theme since the last two commits. **Next cut** |

`agent/look-after-before`, `agent/look-after-old`, `agent/look-top`, `agent/look-stack` are backups.
In crates/ui: `page_card` is 8 (text or a picture in it), `page_popover` 12 (buttons, fields or rows close to its corners), `form_edge` 16 (feature dialogs).

## In flight (units, don't start again; background waits die after 2 h; the lead orders ymini2's queue through `slotq.aside`)
- ymini2 `look-pgm2`, ticket 1798331840.78990 -> `pgm2.finished`, `win/pgm/<theme>/<scene>/NN.png` (NN = step + 1, 3200 x 2000): the 21 scenes the first ticket had no time for and `sk-part`
  (new: a sketch on a part, zoomed in; shots `rest`, `turned` are its last ones). It uses the app the first ticket built from `2b3c127ceb`; if another build ran in `agents/look-panels` first, check it is still there.
- ymini2 `look-scale`, ticket 1798330272.68425 (set aside at 00:42) -> `scale.finished`: `stands_on_the_scale` in the eight ui crates on `2b3c127ceb`. Green before look-after is queued.
- spark `look-chk8` (slot ticket 4133092): the older pictures, no longer needed once `pgm2.finished` is usable: stop it then. `look-sk4` waits aside.
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view, 12 rounds, the part alone and with its sketch open.
  The bench (`look-sketch/.y/whole.rs`) has been read through, not compiled. It needs the worktree look-sketch and ymini2 `agents/look-panels`.

**Pictures.** Looked at in crops at 200 % and right: version graph (`look-graph-round` 07, light and dark), Documents with a picked folder (06, light) and a hovered one (11, dark), document rows and Details (11, light),
the list view (16, dark), sketch mode's dialog, dimensions and a selected line (`sk-look` 137, light and dark). Seen only small: `sk-look` 132 and 139, `sk-face`, `look-graph-pick` 09.
Still to look at: those, the other theme of each Documents picture, `asm-bom-panel`, `asm-config-add-input`, `config-configure-part-studio`, `pg-edge-hist-small`, `s-prefs-matlib-add-cancel`
(light are there, dark come with pgm2), and all of pgm2: `look-rail-panels`, `key-s-shortcut-toolbar`, `pg-details`, `pg-edge-prefs-small`, `pg-edge-rel-none`, `pg-edge-rel-small`, `pg-help-small`, `s-rel-settings`, `sk-part`.
Watch for: dialogs at 12, an 8 px card in or beside a 12 px one of its kind, insets, panel heads, the BOM line, narrow windows.
For the lead: `sk-look` 132 (dimensions), 139 (hovered and selected), `sk-part` turned; `sk-face` is too small to judge.

Sketch frame times (ymini2, 12 rounds, Classic's lines -> new, medians): fins-400 6.60 -> 6.57 ms, the 400-curve plate 5.05 -> 4.79, live-30 8.85 -> 8.71: not slower. Building the scene
takes about 0.05 ms more per hover step on the 400-curve plate; the lead took it as it is.

## Next
1. `pgm2.finished` and `scale.finished`: check the pictures, stop `look-chk8`. When `cf2553e847` is on main (it wasn't at 00:43): `git rebase --exec /root/look-scratch/page.sh origin/main`, theme test, guard, then
   `systemd-run -q --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/landv.sh look-sketch`. The picture paths go to the lead; the landed sha goes to design, whose cut stands on `2b3c127ceb`.
2. **P1 MESH-BLACK-BIG-FACE and STL-OPEN-BIG-FACE**, below.
3. Read `whole.finished`.
4. The interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (an app built with `--profile ui-bench`, look-after in it), then `uiaudit-cmp.py <out>`.
   Both are written; the comparison is tried on made-up numbers only, the run not at all.
5. Tell design: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48. (They know about `page_card` and `page_popover`.)
6. Clean up when landed: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches.
   `bin/s3` on spark stays until design is done.

## The two mesh tickets (the user's report; files are PRIVATE)
Files: vibe2 `~/lead-private/goggles-1227` (`plt_*.noshape`; `bug7/b6v1.noshape`, Part 1: 857 open edges at Fine, 66 at Coarse, the same with `NOSHAPE_MESH_RUST=0`; its `jn.py` wasn't there at 00:39).
vibe2 or local only, mode 700, never spark or a Mac, nothing heavy on local. My copies: vibe2 `~/tmp/look-gog` (`gog.py`: black pixels per quality; `gogx.py`: STEP export; app `~/keep/qa/clis/6f548acc`,
`PYTHONPATH=~/keep/qa/pylib`), local `/root/look-scratch/gog/{big,b6}.step` (`big` = plt_notongue; `b6` is b6v1's Part 2, not Part 1: `gogx.py` takes the biggest part). Delete all of them when done.
Worktree for the fix: look-mesh, `agent/look-mesh`, on main, nothing changed yet.
- **Reproduced** on `6f548acc`, near-black pixels: medium 335,745, fine 22, very_fine 52,747; the same with `NOSHAPE_MESH_RUST=0`.
- **It is the mesh, not the normals**: at medium the whole front face is missing and one sees the inside of the back; at very_fine a strip of it is missing.
- **Ours declines, then BRepMesh gets it wrong.** `NOSHAPE_MESH_DEBUG=1`: at medium three of the five B-spline faces fail here, two with "the triangulation failed", one with "a loop across the seam", so all ten faces go to BRepMesh.
  Fine still has to be compared.
- **Likely cause (from the STEP, not proven in the mesher)**: the front face (STEP #160) has two hairpin edges (81 and 83, degree 8): from (-9.394, -20) mm up to about (-8.16, -18.27) and back to (-9.261, -20), 0.13 mm wide
  at the foot. The display mesh is set by angle alone (`display_deflection`: linear = the part's whole diagonal), so segments may be longer than the slit is wide and its two sides can cross. Edge 81 sampled finely also
  crosses itself at the tip, over about 1 micrometre. The back face (#169) has no such edge and showed no crossing of its own, so which two faces fail, and why the second does, is open. "A loop across the seam" (one of the
  walls #161, #164, #168, closed in u) is open too: while one face fails, the whole body goes to BRepMesh.
- **Next step**: a probe test in `crates/brep/src/mesh/tests.rs` (not committed) that reads the faces from a text file written by `/root/look-scratch/stp.py` (its `faces()` and `B`; a curve edge's t0 and t1 have to be found from
  its vertices: edges 80, 82 and 84 are trimmed), run on vibe2 with `cargo test -p noshape-brep --lib` alone. Deflections: linear = diagonal x q, angular = 4 pi / 72 x q, q = 6, 3, 1, 0.24 (coarse to very_fine).
- **Idea for the fix, not tried**: in `mesh_body_with`, after the edges' nodes are made, look for crossings of a face's outline on the parameter plane. Where two segments cross, halve both on their shared edges; where one edge
  loops over itself far below the deflection, drop the loop's nodes. Both act on the edge's nodes, which its two faces share, so the mesh stays closed.
- Then: a test on a synthetic face with a narrow hairpin slit, the open edges of b6v1's Part 1, and `tools/bool/gate.sh` (give it the sha) before landing.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
