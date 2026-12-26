# look: handoff (2026-12-26, 15:50 UTC)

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
- 13:49: one copy of mine per host. ymini2: `agents/look-panels` (warm) plus look-pages' sources only: delete `agents/look-pages` there once ticket 95255 has copied from it.
  spark: `agents/look-sketch`. If the stack fails, fix it and queue one new ticket for the whole stack; sketch and pages may land apart, each green. The cube doesn't wait for them.
- Pictures for the lead: before and after side by side, 200 %, light and dark, crops of at most 800 x 600, sketch mode first.

## The stack: cube -> sketch -> pages
| Branch | Worktree | State |
|---|---|---|
| `agent/look-cube` | look-panels | lit pieces on main 15:46 (`9e9d7c6e`); the one tint `dabad1e9c1` on top, lands by itself once top3 is green |
| `agent/look-sketch` | look-sketch | `24327bd83f`, on the tint; tests green before the tint |
| `agent/look-pages` | look-pages | `017de64a1a` = the top of the stack; tests green before the tint, the last review commits are compiled by top3 (clippy) |

After `agent/look-cube` has landed, rebase the sketch with `--onto origin/main dabad1e9c1`, then the pages with `--onto agent/look-sketch 24327bd83f`.

## Review of the pages against docs/DESIGN.md without a build (lead 14:58): done, last commit `017de64a1a`
- Fixed: a document tile's picture concentric with the tile (16 outside, 8 inside, 8 px all round); the column list's checkbox is the theme's; view buttons 28 x 28; the feet of
  Add Items to Release, the release candidate and Material libraries as high as every dialog's (`noshape_ui::modal_foot`); the shortcut sheet's title row; the folder tile's trash button
  (`start_tile_tools`); buttons side by side without dead space (export rules, profiles).
- Long names end in an ellipsis where the row has a fixed height (`noshape_ui::one_line`): release lists, version and merge titles, compare, folder path. Add Items to Release fits a low window.
- Left as it is: Properties dialogs' 62 px foot (app-core and version_properties count with it), the dialog title row is 52 in the theme while DESIGN.md says 48 (design's).
- 15:48: Documents' side buttons, the shortcut tabs in Preferences and in the sheet have no dead space (joined). No animations; every divider goes through the theme's helpers.
- Empty, long and narrow states: `/root/look-scratch/edge-list.md` says which picture shows each.

## The cube's light: one tint (lead 15:16), `dabad1e9c1`
- Faces, edges and corners share `view3d.cube.solid.hover`, a see-through blue over the cube, so shading and rounding show. Names are drawn over it (`names_stay_whole`, seven views).
- Measured in the lab at 200 %: light lit/unlit at least 1.68, name on lit 5.65; dark 1.53 (1 % of one corner below 1.5) and 4.80. `contrast.rs` holds 1.5 and 4.5.
- The dark cube's brightest faces and its rim are darker: no single tint could meet both contrasts on them.
- What lights is in docs/VIEW3D-LOOK.md. Lab: `cubelab/run.sh` (80 s, in the background), tests 13 s. Never run `cube5.sh`: it is the old ymini2 ticket.

## In flight (units, don't start again; background waits die after 2 h)
- ymini2: `look-top3`, the one ticket for the whole stack (1798299129.15265): tests, clippy, the cube's sheets -> `top3.log`, `top3.finished`, `shots/cube-r7`.
  `look-after3` then builds `sheets/sheet-cube-200-{light,dark}.png` (main left, new right), measures the contrasts and lands look-panels only if every part is green -> `after3.log`.
- spark: `look-pg` is the one picture run: 83 new pictures first (`s17`, `win/pg2`), then 46 before (`s15`, `win/pg`); `look-top2` fetches the new ones. `s17` has the pages' review
  up to 15:05, not the tint or `017de64a1a`. If the ticket's 1150 s cut jobs off, queue only the rest.

## Next
1. `after3.log`: look at the sheets as crops, send the lead the paths. If something failed, fix it and queue one new ticket for the whole stack.
2. The tint on main: rebase sketch and pages (above). Then delete ymini2 `agents/look-pages`. Frame time of a sketch with values on a part must not be worse (Mac, both apps in one run).
3. Pictures: `win/pg2` against `win/pg`, sketch first (on a face and turned), then pages, then `edge-list.md`; judge the 22 px "≠ < >" marks of the compare list and the card corners
   under the code compare; fix; Classic compare; crops to the lead; land sketch and pages, each green.
4. When design-screens is on main: `pane_switch` (release_add_source.rs, fs_import.rs), `take_out` (release_dialog.rs, release_workflow.rs), the four panels of
   `agent/look-panels` (`75ed520661`), the update card's small buttons, the notices button's ring, concentric tiles. People popup of the release dialog: 1 px off its field?
5. Clean-up: branches `agent/look-{cube,sketch,pages}-old`; ymini2 `look-before`, `look-shots/L*`, `look-shots/cube`; `cubelab/target`; `bin/s3` stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. `pg-tall-*` scenes are 3600 px high.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
- On main since 12:12: look-view, look-rules, look-light (`6543e7314a`).
