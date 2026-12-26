# look: handoff (2026-12-26, 18:45 UTC)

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
| `agent/look-cube` | look-panels | names on main (`710aa3c0`); what lights lies on the cube's surface: queued 18:41 as `18e2f674` |
| `agent/look-sketch` | look-sketch | 6 commits on `origin/main` of 18:44, bottom of the stack |
| `agent/look-pages` | look-pages | the top (16 commits), style guard green; lands with `landv.sh look-pages` once the frame times below are no worse. By 22:00 for the 05:00 cut |

## Review of the pages against docs/DESIGN.md without a build (lead 14:58): done, last commit `017de64a1a`
- Fixed: a document tile's picture concentric with the tile (16 outside, 8 inside, 8 px all round); the column list's checkbox is the theme's; view buttons 28 x 28; the feet of
  Add Items to Release, the release candidate and Material libraries as high as every dialog's (`noshape_ui::modal_foot`); the shortcut sheet's title row; the folder tile's trash button
  (`start_tile_tools`); buttons side by side without dead space (export rules, profiles).
- Long names end in an ellipsis where the row has a fixed height (`noshape_ui::one_line`): release lists, version and merge titles, compare, folder path. Add Items to Release fits a low window.
- Left as it is: Properties dialogs' 62 px foot (app-core and version_properties count with it), the dialog title row is 52 in the theme while DESIGN.md says 48 (design's).
- 15:48: Documents' side buttons, the shortcut tabs in Preferences and in the sheet have no dead space (joined). No animations; every divider goes through the theme's helpers.
- Empty, long and narrow states: `/root/look-scratch/edge-list.md` says which picture shows each.

## The cube's light: on its surface (user, lead 18:19), `18e2f674`
- `border()` walks round an edge's or a corner's piece on the rounded body, `seen()` keeps what faces the viewer and follows the outline where the piece turns behind. An edge's ends are cuts at
  `EDGE_END`, a corner's sides at `CORNER_FROM`. Which edge lights still goes by the old flat band (`reach()`): `cube_lights.txt` holds it, `?` where two are as near.
- A corner's patch keeps its size on the cube, the disc that picks it is round on screen: up to 8 px between pointer and patch on a steep face.
- Lab: `cubelab` (`t.sh`: all cube tests side by side, 15 s; `SHEET=1`, `MAP=120`, `TIME=1`; `surf/oldsrc` = before). Sheets: `sheets/sheet-cube-surface-200-{light,dark}.png`.

## In flight (units, don't start again; background waits die after 2 h)
- ymini2: `look-both` -> `both.finished`: frame and build time of a sketch open on its part (before and after in turns; the bench is `bench-sketch.rs`, not committed), then the cube's sheets
  from the real renderer -> `shots/cube-{before,after}`.
- spark: `look-sk4` -> `sk4.log`, `win/sk4`: the sketch scenes whole (hover, selected, value field, over-defined), two "before", and four narrow windows. 13 tickets before it at 18:42.

## Next
1. `both.finished`: after no worse than before -> land look-pages. Worse -> fix first.
2. `win/sk4`: check the states and the narrow windows at 200 %, fix, send the lead the paths. Seen and good in `win/pg2`: the sketch at rest, Documents, Preferences, history, compare, Feature Studio,
   shortcuts (picture number = step number in `v3/sc/<scene>.json`). Not seen: the release dialog with long names (its scene typed into the part studio) and Preferences' rule and library dialogs.
3. Clean up when landed: ymini2 `agents/look-pages`, `look-shots/cube`, `cubelab/{target,target-rel,surf}`, branches `agent/look-{cube,sketch,pages}-old`.
4. When design-screens is on main: `pane_switch` (release_add_source.rs, fs_import.rs), `take_out` (release_dialog.rs, release_workflow.rs), the four panels of
   `agent/look-panels` (`75ed520661`), the update card's small buttons, the notices button's ring, concentric tiles. People popup of the release dialog: 1 px off its field?
5. Clean-up: branches `agent/look-{cube,sketch,pages}-old`; ymini2 `look-before`, `look-shots/L*`, `look-shots/cube`; `cubelab/target`; `bin/s3` stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. `pg-tall-*` scenes are 3600 px high.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
- On main since 12:12: look-view, look-rules, look-light (`6543e7314a`).
