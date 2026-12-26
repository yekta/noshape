# look: handoff (2026-12-26, 19:46 UTC)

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
- 13:49: one copy of mine per host. ymini2: `agents/look-panels` (warm) plus look-pages' sources only: `agents/look-pages` there can go.
  spark: `agents/look-sketch`. If the stack fails, fix it and queue one new ticket for the whole stack; sketch and pages may land apart, each green. The cube doesn't wait for them.
- Pictures for the lead: before and after side by side, 200 %, light and dark, crops of at most 800 x 600, sketch mode first.
- 19:33 (newest): four page faults, "one commit, queued by 22:00 if green, else the next cut": lines that touch a card; compare's parameter column in the dialogs' own field rows; one
  window margin, 12, agreed with design; history and compare pictures again after design moved the rail (P1, a panel's opening moves it). Then releases, narrow windows, the sketch states.
  Sketch frame times not in by 21:30: sketch goes into the next cut. One ticket for the Mac runs (done). The user has the Documents pictures; Documents and Feature Studio are clean.
- The cube's corner patch on a steep face stays as it is. Landing precheck takes 15 to 20 min: start by 21:40 for the 05:00 cut.

## Branches (checked at 19:44: neither `44c13088` nor `18e2f674` was on main yet)
| Branch | Worktree | State |
|---|---|---|
| `agent/look-cube` | look-panels | `18e2f674`, what lights lies on the cube's surface: in the land check |
| `agent/look-pages` | (no worktree) | `44c13088`, 10 page commits: in the land check since 19:33, in a batch of four |
| `agent/look-next` | look-pages | **next to land**: the pages, the release text inset, then `782945b05d` `70cf54cb4f` `1fd2d2a91d` `6a75e1db56`. No sketch. **Not compiled yet** |
| `agent/look-after` | look-sketch | everything on main of 19:41: pages, 6 sketch commits, two of panels, the round joints (`a7098b880f`), the same four page commits (last `950fba0a75`). Not compiled |
| `agent/look-top` | none | pages and sketch before today's evening fixes; `agent/look-after-old`, `agent/look-stack` are backups |

What the last four page commits hold (new look only):
- `782945b05d`: workspace names are one chip, the protection dialog's text under its title, a wrong date fills its field, properties buttons one size, compared code has the editor's line numbers.
- `70cf54cb4f`: Documents' group headings under the title, an empty list's note in the middle of what shows.
- `1fd2d2a91d`: `line_over`, `line_under` (crates/ui pane.rs): a line in a card ends 12 px short of its edges; `page_foot` uses them, so every panel's footer has it. Compare's column: `form_field`,
  `read_field`, `read_tab`, 12 px in on both sides, fields 32 high. `start.page-gap` is gone, the window's margin is `shell.side` (12) everywhere, `start.nav.side` too.
  docs/THEMES.md edited by hand to match: the theme test in chk5 says whether it is exact (else `UPDATE_DOCS=1 cargo test -p noshape-theme` on a host).
- `6a75e1db56`: the same lines in the release dialogs, the drafts panel, Feature Studio's notices and import, version properties, Documents' details.
- Left: `pane_head` keeps its full line (it seems to stand inside a table's margin; not checked in a picture). Vertical lines of the release table still run to the lines above and below.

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
- spark `look-chk5` -> `chk5.finished`, `chk5.log`: builds the app of look-after (all commits above) -> `bin/s18`, then theme, ui and history tests. Waited behind skasm-next at 19:44.
- spark `look-pg3` -> `win/pg3` (app s17, before today's evening fixes): releases, narrow windows, S toolbar, tall company and preferences, release settings. `look-sk4` -> `win/sk4`: sketch states.
- spark `look-pg4` -> `win/pg4` (app s18): compare, history with branches, no differences, Documents, details; light and dark. It plays in pg3's ticket if chk5 is done before that starts.
- ymini2 `look-join` (pid 16880; the lead keeps its ticket in `slotq.aside` behind core and psui-undo) -> `join.finished`: round joints with the old and the new shader (the old must fail),
  12 rounds of frame times of a sketch open on its part (`SK` lines), `cargo check -p noshape --tests`, tests of ui, history-ui and start-ui.

Frame times so far (before -> after, medians): live-30 3.94 -> 3.94 ms, big-plate 7.38 -> 7.41 (scene build 0.59 -> 0.82 per hover step), fins-400 4.86 -> 6.93, but the Mac's clock wandered (3.99 to 7.32
before): not proven either way, which is why it repeats.

## Next
1. chk5 green, `44c13088` on main, `win/pg4` checked at 200 % in light and dark (lines, compare's column, 12 px margin): in look-pages rebase `agent/look-next` on origin/main (the page commits
   drop out), take the fixes over from look-after if any, docs/THEMES.md may conflict, `touch -c` the changed files, then
   `systemd-run -q --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/landv.sh look-pages`.
2. `join.finished`: old shader fails, new passes, frames no slower -> land the 6 sketch commits and `a7098b880f`. Slower -> fix first. By 21:30, else the next cut.
3. `win/pg3`, `win/sk4`: check, fix, send the lead the paths (releases first). Release dialog: its fields stand at 12, its title at 16: check. History and compare again after design's rail commit.
   Best whole windows so far: `/root/look-scratch/pages/`.
4. Then the panels' two commits (`dbf02e2601`, `2624e5ee03`) with pictures; concentric tiles; people popup of the release dialog 1 px off its field?
5. Tell design: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48.
6. Clean up when landed: `look-sketch/.y` (the bench) and `.x`, never commit them; ymini2 `agents/look-pages`, `agents/look-sketch`, `look-shots/cube`; `cubelab/{target,target-rel,surf}`; branches
   `agent/look-{cube,sketch,pages}-old`, `agent/look-after-old`, `agent/look-stack`, `agent/look-panels`; `bin/s3` stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. `pg-tall-*` scenes are 3600 px high.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
- On main since 12:12: look-view, look-rules, look-light (`6543e7314a`).
