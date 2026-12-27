# look: handoff (2026-12-27, 00:36 UTC)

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
| `agent/look-after` | look-sketch | `2b3c127ceb`, 18 commits on the lead's `cf2553e847` (corners, queued): sketch, version graph and import switches, panels, round joints, narrow windows, releases, 12 px insets, cards at 8, dialogs at 12. Theme tests and guard green; not compiled beyond the theme since the last two commits. **Next cut** |

`agent/look-after-before`, `agent/look-after-old`, `agent/look-top`, `agent/look-stack` are backups.
In crates/ui: `page_card` is 8 (text or a picture in it), `page_popover` 12 (buttons, fields or rows close to its corners), `form_edge` 16 (feature dialogs).

## In flight (units, don't start again; background waits die after 2 h)
- ymini2 `look-pgm`, ticket 1798327111.84854 (the lead orders the queue there) -> `pgm.finished`, `win/pgm/<theme>/<scene>/NN.png`: builds `2b3c127ceb` with a scratch patch that saves each
  window's picture (`v3/host/macpatch.py`, never committed, not yet proven to compile), then 36 scenes, at most 20 minutes. Scenes marked LATE need a second ticket.
- ymini2 `look-scale`, ticket 1798330272.68425 -> `scale.finished`: `stands_on_the_scale` in the eight ui crates, on `2b3c127ceb`. Green before look-after is queued.
- spark `look-chk8` (slot ticket 4133092): the older pictures; stop it once the Mac's are usable. `look-sk4` waits aside.
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view, 12 rounds, the part alone and with its sketch open.
  The bench (`look-sketch/.y/whole.rs`) has been read through, not compiled. It needs the worktree look-sketch and ymini2 `agents/look-panels`.

Sketch frame times (ymini2, 12 rounds, Classic's lines -> new, medians): fins-400 6.60 -> 6.57 ms, the 400-curve plate 5.05 -> 4.79, live-30 8.85 -> 8.71: not slower. Building the scene
takes about 0.05 ms more per hover step on the 400-curve plate; the lead took it as it is.

## Next
0. **P1 MESH-BLACK-BIG-FACE** (TICKETS, "lead 12-27"; the user's report), right after look-after is queued. Large trimmed B-spline faces drawn black or partly missing at some tessellation
   qualities. Start with plt_notongue.noshape: 10 faces, reported black at medium and very_fine, right at fine. Files: vibe2 `~/lead-private/goggles-1227` (`tess.py`: the view and the pixel count).
   **Private**: work on a mode-700 copy, vibe2 or local only, never spark or a Mac, nothing heavy on local. First: the mesh or the normals, ours or BRepMesh's (`NOSHAPE_MESH_RUST=0`).
   Then fix the cause, with a test on a synthetic face of the same kind. A change in crates/brep passes `tools/bool/gate.sh` before it lands.
1. `pgm.finished`: check the pictures, stop `look-chk8`, rebase on main once `989771c4a7` is there (`git rebase --exec /root/look-scratch/page.sh origin/main`), theme test, guard, then
   `systemd-run -q --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/landv.sh look-sketch`.
2. Read `whole.finished`.
3. The interface around the view, Classic against New: `uiaudit-run.sh <app> <src> <out>` in one spark slot (an app built with `--profile ui-bench`, look-after in it), then `uiaudit-cmp.py <out>`.
   Both are written; the comparison is tried on made-up numbers only, the run not at all.
4. Tell design: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48, `page_card` 8 and `page_popover` 12.
5. Clean up when landed: `look-sketch/.y`; ymini2 `agents/look-panels` (after `whole.finished`), `agents/look-sketch`, `look-shots/{cube,pg7,pg7-in}`; `cubelab/{target,target-rel,surf}`; the backup branches.
   `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. On ymini2: `pgm.sh`.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
