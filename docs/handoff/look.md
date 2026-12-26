# look: handoff (2026-12-26, 15:06 UTC)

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
| `agent/look-cube` | look-panels | six points done, sheets approved by the lead (14:14); on main since 14:45; the lit pieces are one commit on top of main |
| `agent/look-sketch` | look-sketch | on the cube; guard green, clippy and tests green 14:28. Review 13:53: tiles 4 px and the box behind a value 6 px from the theme, frames concentric, a value's rim drawn 4 times, not 8 |
| `agent/look-pages` | look-pages | on the sketch = the top of the stack; Documents, history, compare, version graph, Feature Studio, shortcuts, System check. Clippy and tests green 14:28; the two commits of 15:02 and 15:05 (below) are not compiled yet |

After `agent/look-cube` has landed, rebase the sketch with `--onto origin/main <old cube head>`, then the pages with `--onto agent/look-sketch <old sketch head>`.

## Review of the pages against docs/DESIGN.md without a build (lead 14:58): done, `6aff486169` and `405885fd36` on `agent/look-pages`
- Fixed: a document tile's picture concentric with the tile (16 outside, 8 inside, 8 px all round); the column list's checkbox is the theme's; view buttons 28 x 28; the feet of
  Add Items to Release, the release candidate and Material libraries as high as every dialog's (`noshape_ui::modal_foot`); the shortcut sheet's title row; the folder tile's trash button
  (`start_tile_tools`); buttons side by side without dead space (export rules, profiles).
- Long names end in an ellipsis where the row has a fixed height (`noshape_ui::one_line`): release lists, version and merge titles, compare, folder path. Add Items to Release fits a low window.
- Left as it is: Properties dialogs' 62 px foot (app-core and version_properties count with it), the dialog title row is 52 in the theme while DESIGN.md says 48 (design's).
- Both files are in the waiting copies on ymini2 and spark. Empty, long and narrow states: `/root/look-scratch/edge-list.md` says which picture shows each; scenes `pg-edge-*`
  (`v3/mk-edge.py`), 8 more pictures jobs at the end of `jobs-pg2.txt`.

## The lit piece of the cube: done, one commit on `agent/look-cube`, not landed
Every lit piece is one shape on screen (`lit`, `cap`, `band` in `solid_cube.rs`): a face's patch as large as what picks it; an edge's band 10 px wide (17 %), square and rounded at its ends;
a corner's cap round the disc that picks it, sides along the cube's edges (30 % of the width from the front); both cut off at the cube's outline.
- In the gaps and beside the outline a click picks a face turned away. Before, that lit edges up to 50 px off; now `lit_at` lights the one edge under the pointer (the hover state
  holds an edge there, a click still goes through `widget_hit`; Classic too).
- `what_lights_is_under_the_pointer`: every px of the widget in seven views, at most 2 px (beside the cube: 2 px more than to the cube itself). `every_spot_picks_what_it_always_did` is unchanged.
- One of the lead's points can't hold with the others: a face takes the pointer up to 1.5 px beyond where a 17 % edge begins, so the edge's band laps 3 px over the face's patch instead of
  leaving 1 px between them. Only one of them is ever lit.
- Lab: `cubelab`, `bash ../lit5.sh <out> <row:col ...>` draws and crops (50 s), tests as before (11, 15 s). Sheets: `cube5.sh r6` -> `shots/cube-r6`.

## In flight (units, don't start again; background waits die after 2 h)
- ymini2: `look-cube6` (`cube-r6.log`: sheets, tests, clippy of the cube with the lit pieces), then `look-top1` (the whole stack: `top1.log`, `top1.finished`); delete `agents/look-pages` there
  when it has copied from it. The first run of the stack (95255) was green but for a cube test that was already fixed.
- spark: `look-sk3` builds the top of the stack (sources in `agents/look-sketch/src`) -> `bin/s17`; `look-pg` is the one picture run: 46 before (`s15`) -> `win/pg`; `look-top2` then lets
  65 after (`s17`) -> `win/pg2` follow in the same ticket. They wait for qa's run there.

## Next
1. `cube-r6` green: sheets to the lead (`v3d/cubes.py`), then land the commit (look-panels).
2. `top1.finished`: fix what fails; frame time of a sketch with values on a part must not be worse (Mac, both apps in one run).
3. Pictures: look at `win/pg` and `win/pg2`, sketch first (on a face and turned); judge the 22 px "≠ < >" marks of the compare list and the card corners under the code compare; fix; Classic
   compare; crops to the lead; land.
4. When design-screens is on main: `pane_switch` (release_add_source.rs, fs_import.rs), `take_out` (release_dialog.rs, release_workflow.rs), the four panels of
   `agent/look-panels` (`75ed520661`), the update card's small buttons, the notices button's ring, concentric tiles. People popup of the release dialog: 1 px off its field?
5. Clean-up: branches `agent/look-{cube,sketch,pages}-old`; ymini2 `look-before`, `look-shots/L*`, `look-shots/cube`; `cubelab/target`; `bin/s3` stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. `pg-tall-*` scenes are 3600 px high.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
- On main since 12:12: look-view, look-rules, look-light (`6543e7314a`).
