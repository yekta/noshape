# look: handoff (2026-12-26, 14:16 UTC)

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
| `agent/look-cube` | look-panels | six points done, sheets approved by the lead (14:14); its land started 14:13 (unit `look-landcube`, `land-look-panels.log`): let it go through, a failure comes first |
| `agent/look-sketch` | look-sketch | on the cube; guard green, never compiled. Review 13:53: tiles 4 px and the box behind a value 6 px from the theme, frames concentric, a value's rim drawn 4 times, not 8 |
| `agent/look-pages` | look-pages | on the sketch = the top of the stack; Documents, history, compare, version graph, Feature Studio, shortcuts, System check. Guard green, never compiled |

After the cube has landed, rebase the sketch with `--onto origin/main <old cube head>`, then the pages with `--onto agent/look-sketch <old sketch head>`.

## NOW: the lit piece of the cube (lead 14:15), one new commit in the stack
The lit piece is much smaller than the area that lights it (`hits-old.txt` against the sheets, from the front): a corner reacts over about 30 % of the cube's width and is drawn
over about 12 %; an edge reacts over about 17 % and is drawn over about 12 % (`TILE = 0.77 * HALF_EDGE` in `crates/render/src/overlay/solid_cube.rs`; 17 % would be about 0.66).
- What each spot picks stays exactly as it is; only the drawing changes (`every_spot_picks_what_it_always_did` must stay green).
- Edge: as wide as the area that reacts, about 17 %.
- Corner: a cap over the three faces, reaching about as far along each edge as the area that reacts. Its outer edge follows the cube's rounding, its inner corners have the same
  small radius as the other pieces.
- Face: its patch ends where the edge piece begins, with the 1 px gap.
- The corner cap may cover part of where a face or edge piece would be: only one is ever lit.
- Test: at every spot in the seven views the lit piece lies under the pointer or at most 2 px away at 100 %. It replaces the loose limits in `each_target_lights_under_the_pointer`
  (9 px, 13 px for a corner, 7 of 10 spots).
- Then new sheets at 200 %, light and dark, with this and the more readable dark names (dark body `#64676f`, label `#f7f7f9`; the sheets of 14:10 were made before that) to the lead:
  the user gets those.
First on this machine: `cubelab` (its `src/overlay` is a link into look-panels, so the change must be in that worktree): `bash run.sh "#edeff4" 0.54 0.35 "#0000003d"`, then
`crop3.py`; tests with `CARGO_TARGET_DIR=$PWD/target cargo test --offline -q solid_cube` (20 s, 10 green at 14:12). Sheets on ymini2 with `cube5.sh <tag>` (it also runs the four crates'
tests and clippy), or in the stack's ticket; then `v3d/cubes.py sheet` and `v3d/zoom6.py <run> <theme> <out> <row:col ...>` (400 %); both read `shots/<run>`.

## In flight (units, don't start again; background waits die after 2 h)
- vibe2's land queue: the cube, once its clippy pre-check is through.
- ymini2, ticket 95255 (`look-top1`, `top1.sh` -> `top1.log`, `top1.finished`): clippy and the tests of theme, ui, render, scene, app-core, part-studio-ui, history-ui,
  feature-studio-ui and start-ui on the top of the stack, in look-panels' folder. While it waits, changed files can still go to `agents/look-pages/src` with `rsync -aR`.
- spark: `look-sk3` builds the top of the stack (sources in `agents/look-sketch/src`) -> `bin/s17`; `look-pg` is the one picture run: 46 before (`s15`) -> `win/pg`; `look-top2` then lets
  57 after (`s17`) -> `win/pg2` follow in the same ticket. Sketch, Documents, compare, version graph, Feature Studio in light and dark; history and versions, and release and Preferences
  (after only), in light.

## Next
1. The lit piece (above), sheets to the lead.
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
