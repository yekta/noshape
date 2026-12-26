# look: handoff (2026-12-26, 13:27 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark`; Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- 12:50: cube ready to land, then Documents, Preferences, company settings, history and releases; everything for the 05:00 cut queued by 23:00; the cube's and sketch mode's
  sheets at 200 %, light and dark, once I have checked them. design adds "Look: New / Classic" in Preferences (agent/design-switch): leave that section to it.
- 12:23: sketch mode (new look only): even line weights on whole pixels at 100 % and 200 %, one set of sizes, two-tone tiles, crisp values, colours that read on a face and
  on the empty ground. Same places, click targets and behaviour. A list of what was typed in with 200 % crops (`/root/look-scratch/sketch-list.md`).
- A stopped change is out only when the land queue's log says so. Never wait for the lead; end the turn at 180k.
- At most 40 lines cut at 160 characters per command; pictures as crops of at most 800 x 600, and only when a script has shown that they changed.
- Every page at 200 %, light and dark, before a picture goes out; "No divider next to a card"; an icon or word that doesn't fit whole is hidden.
- Shared fixes go into crates/ui, app-core's `ui.rs` and `os_ui.rs`, not into one screen; design hears which commit has them.
- spark (the user's machine): one job at a time in its queue, 5 apps, at most 40 min. If it stops answering, start nothing there and tell the lead.

## NOW: the view cube, the lead's six points on `cube-r3` (12:59)
Order: cube first, then sketch mode on top of it, then the pages; all queued to land by 23:00. If the sketch isn't ready by then, the cube lands alone.
`agent/look-cube` (worktree look-panels), on main: all six points are done and looked at in light and dark, at 400 %, on this machine (`cubelab`, no names in its pictures):
1. Curved arrows: the head lies along the arc, the line meets the middle of its base.
2. and 3. `tile()`: faces, edges and corners are tiles with one inner radius and a drawn gap of 1 px; outer edges follow the cube.
4. `view3d.cube.solid.shade` (new token): in light Top #f5f7fc, Front #dbdde2, Right #c8cace; dark as it was.
5. Axes: the same gap in every view, round ends, the short piece at least 8 px; they no longer jump while the cube turns (9 px before, now 0.7 px per half degree).
6. `every_spot_picks_what_it_always_did` compares every third pixel of seven views with `cube_targets.txt`, recorded from `6543e7314a`. Once by hand: every pixel of 27 views is the same.
Speed (`ct.sh`, old new-look cube against this one, same run): 0.67 ms -> 0.30 ms at rest, 0.71 -> 0.41 with a lit face (Classic 0.33).
**Left:** unit `cube5` on ymini2 -> `cube-r5.log`, `shots/cube-r5/`, `cube-r5.finished` (tests of theme, render, scene, app-core; sheets; clippy). Then look at the sheets (names on the
faces, "Bottom"; letters at the axes), `python v3d/cubes.py sheet` -> `v3d/sheet-cube-{100,200-light,200-dark}.png` (old left, new right), send them to the lead, `landv.sh look-panels`.

## Also in flight
| Branch | Worktree | State |
|---|---|---|
| `agent/look-sketch` | look-sketch | rebased onto the cube; never compiled successfully, no picture |
| `agent/look-pages` | look-pages | Documents page, its search and the history filter on the theme's steps, one left edge in the side panels; the shortcuts and System check dialogs too; not tested. Preferences, company settings, history and releases had no typed gaps or text sizes left |

Units active at 13:27 (`systemctl status look-<name>`, scripts in `/root/look-scratch`; don't start again; background waits die after 2 h, units don't):
- ymini2, in this order: `pgt` (pages: clippy and tests -> `pgt.finished`), `cube5`, `sk2` (sketch: clippy and tests -> `sk2.finished`).
- spark: `sk1` (sketch before -> `win/sk1`), `sk3` (sketch app `bin/s17`, then `win/sk2`), `pg` (pages before -> `win/pg`), `pgb` (after sk3: app `bin/s18`, then `win/pg2`), `lp`, `ltd`.
- To start after them: `ks.sh pg3 5` and `ks.sh pg4 5` (shortcuts and System check, before and after).

## Next, after the cube
1. Sketch: clippy and tests (`sk2.sh`), compare `win/sk1` and `win/sk2` (light, dark, 100 and 200 %, on a face and turned), Classic compare, sheets at 200 % to the lead, land.
2. Pages: judge `win/pg` and `win/pg2` (Preferences and company settings also as tall windows), fix, Classic compare, land.
3. People popup of the release dialog (`win/lp`): 1 px off its field?
4. When design-screens is on main: `pane_switch` (release_add_source.rs, fs_import.rs), `take_out` (release_dialog.rs, release_workflow.rs), the four panels of
   `agent/look-panels` (`75ed520661`), the update card's small buttons, the notices button's ring, concentric tiles.
5. Clean-up: branches `agent/look-cube-old`, `agent/look-sketch-old`; ymini2 `look-before`, `look-shots/L*`, `look-shots/cube`; spark `~/agents/look-next`; `cubelab/target`; `bin/s3` stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. `pg-tall-*` scenes are 3600 px high.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
- On main since 12:12: look-view, look-rules, look-light (`6543e7314a`).
