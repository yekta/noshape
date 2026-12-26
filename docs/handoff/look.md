# look: handoff (2026-12-26, 13:07 UTC)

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
Code: `agent/look-cube` (worktree look-panels), last commit `60220128ba`: **unfinished, has never been compiled as a whole or seen as a picture.** All in `crates/render/src/overlay/solid_cube.rs`.

| # | The lead's point | Done in code | Left |
|---|---|---|---|
| 1 | Curved arrows: the head along the arc's direction at its tip, the line centred on its base | `arrow_polys`: base centred on the arc at 48 degrees, 9 px long, 9 px wide, `fill_exact` | look at 400 % |
| 2 | Hovered corner from the front: the corner piece itself, outer edge follows the cube's rounding, inner corners the face patch's small radius | `tile()` | look |
| 3 | Face, edge and corner patches fit like tiles: one inner radius, an even 1 px gap, drawn only | `tile()`: `TILE` 0.77 of the half edge, `TILE_GAP` 1, `TILE_ROUND` 2.5; `name_size` keeps names on the face's tile | look; is the longest name (Bottom) still readable? |
| 4 | Light theme: Top near white, Front about #dcdee3, Right about #c9ccd2, Bottom about #b4b7be, from tokens, edges readable (dark is good, keep it) | new `SolidColors.shade` (how much of the light's shade the faces take); my sum: body #edeff4, shade 0.54 in light; dark keeps its body with shade 1 | **the token is missing:** `shade: f32` in `SolidCube` (crates/theme/src/tokens.rs:1343), light, dark and classic-light.toml, classic.txt if its test asks, `solid_colors()` in crates/app-core/src/view_cube.rs, and `in_light` in crates/theme/src/contrast.rs must use it; then measure the four faces, look at the edges |
| 5 | Axis lines: the same gap in every view, about 2 px; round ends; the short green piece long enough to read | `axes_start` (gap `AXIS_OFF` 2.75 px to the line's middle), `axis_lines` (`AXIS_LEAST` 8 px), `bar`; letters move along | look in every view, also while turning (no jump) |
| 6 | Tests compare the clickable areas before and after point by point | nothing yet; `widget_hit`, clicks, arrows and menu are untouched | a test against a map recorded from the code before (`6543e7314a`) |

The highlighted face's uneven corners in the angled view are perspective: leave them.
- `cubelab` (`/root/look-scratch/cubelab`, `run.sh <body> <shade> <rim> <outline>`): draws that file's cube on this machine, without names, to `o1.png` and `o2.png` (rows: seven views in light, then dark; columns: rest, face, corner, gap, arrow); `crop.py <out> <zoom> <row:col ...>` -> `pg/<out>.png`. Its first run was still building at 13:06.
- Before side: `shots/cube-r1` (the old cube, at 100 and 200 %). The new sheets go to `cube-r5`: `cubeb.sh r5 ymini2`; then put that name in `v3d/cubes.py`.
- Then: one ticket on ymini2 for the cube (tests and sheets), Classic compare, guard, sheets to the lead, `landv.sh look-panels`. I withdrew the tickets that tested the old code (`lm`, `cube4`, `sk2`); they need new runs.

## Also in flight
| Branch | Worktree | State |
|---|---|---|
| `agent/look-sketch` | look-sketch | on the cube's commit `3d06111f88`: rebase onto the finished cube; never compiled successfully, no picture |
| `agent/look-pages` | look-pages | Documents page, its search and the history filter on the theme's steps, one left edge in the side panels; not tested. Preferences, company settings, history and releases had no typed gaps or text sizes left |

Units active at 13:06 (`systemctl status look-<name>`, scripts in `/root/look-scratch`; don't start again; background waits die after 2 h, units don't):
- ymini2: `pgt` (pages: clippy and tests -> `pgt.finished`).
- spark: `sk1` (sketch before -> `win/sk1`), `sk3` (sketch app `bin/s17`, then `win/sk2`; its code can be refreshed while its log only says "waiting": `rsync -aR <files> spark:agents/look-sketch/src/`, look up the folder first), `pg` (pages before -> `win/pg`), `pgb` (after sk3: moves its folder to look-pages, app `bin/s18`, then `win/pg2`), `lp` (people popup), `ltd` (`win/lt`).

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
