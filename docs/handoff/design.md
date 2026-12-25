# design: current state (2026-12-25 16:44 UTC)

**Output rule (lead)**: at most 40 lines per command, cut to 160 characters (`| cut -c1-160 | head -40`), only the lines of a file needed.

## NOW: one scale, one ring, one menu (the user, through the lead, 12-25). Rules in docs/DESIGN.md
"Rounding is a scale", "One focus ring", "A menu stands 4 px from what opened it", "Items come in five sizes", "One thing is drawn by one
component". Order: **the ring, the menu's place and Create land first**, then the scale in small lands (crates/theme and crates/ui first, so
look can move its screens), then my screens. Classic pixel for pixel. Report when points 1 to 3 of the scale are on main, five lines at most.
look has the title bar (40 px), the cut shadows and its own screens: keep out of the fills and clipping in shell.rs.

### A. Ring, menu's place, Create: branch `agent/design-ring` (noshape-wt/design-ring, from main `b5556615f0`, `4e64f58b91`), NOT COMPILED YET
Written:
- vendor/gpui-pre window.rs: `Window::focus_came_by_key()`, set in `focus()` (true when a key moved the focus; the pointer moving later doesn't
  change it). vendor/gpui-component: styled.rs ring 2 px in the full colour and only then, input.rs a field's focus on its own line.
- crates/ui/src/focus.rs: `focus_ring(item, &handle, classic)` (called last: reads the item's corners and lines, draws 2 px outside, corners
  + 2; Classic keeps `.focus(classic)`), `ring_around`, `shadow_ring(color, width)`, `shadow_underline(color)`; lib.rs `menu_gap(own)` (4).
  Used in toggle.rs, feature_dialog.rs (tab stops, Final), menus.rs (eval buttons), assembly_panels.rs (flips, help), workspace.rs (notices).
- Create: `start_create(button, &focus, open, focused)`: pressed fill while open, ring by key only; width 203 -> 204 in light.toml (203 in the
  220 px column stood on half a pixel: the menu's 1 px).
- app-core os_menu.rs: `open_under(bounds, own, right, …)`, `open_over(bounds, own_y, right, …)`: 4 px, edges in line, flipped 4 px above.
  os_dropdown_menu, os_dropup_menu, select fields and 11 callers use it; the native list's blue ring is gone in the new look.
To do:
- the dialogs' `t.focus_ring = floating()` and `t.ring` in crates/app/src/main.rs `fill_kit_theme`; `select_focus` (ui/menu.rs, used at
  os_ui.rs select fields with `.focus(..)`) to `focus_ring`; Cargo.toml's NOSHAPE PATCH notes for the vendored lines.
- menus that get a point, not their button: feature_studio.rs (history, commit, snippets, undo, import, monitor, tools), fs_search, fs_notices,
  assembly_config and variable_config `kinds_menu`, assembly_bom (2), assembly_mass, assembly_view 7751 (camera), view_cube 145 (look's: tell it),
  config_panel 2548, start_search `under`, start_window 3965, history_panel `under`, workspace.rs 1292, 1737, 1835, 3816, drawing_hatch 566,
  drawing_view `open_tool_menu`. Idea: gpui notes the clicked element's drawn bounds (div.rs, where the click listeners run, less
  `shape_inset`) as `window.click_bounds()`, and one `os_menu` helper places the menu by them; a split tool's menu starts at the group's
  left edge (`-TOOL_CELL`), not the arrow's.
- library menus (`dropdown_menu`): popover.rs's gap is `rem * 0.25` = 3.5 px: a global for 4 px and for flipping; `shift_x` to the group's
  left edge also in assembly_toolbar 140, sketch.rs 8169 and 8322, custom_features 244 (mod.rs 5058 has it).
- selected table cells: one component, a 2 px inner line in the cell's own rounding (`border_2` in blue in config_panel, sheet_metal_panel,
  assembly_bom, assembly_positions, preferences_window, variable_studio, variable_config, start_window 4937 and 5643): second land.
- style_guard: refuses a shadow with a spread and a typed-in `border_2` on new-look screens (count may only fall). Tests: ring = item + 2, no
  ring after a click, menu 4 px below and above, Classic unchanged. Then compile, clippy, tests, Classic, land.
- pictures: "Create open, light and dark, 200 %" and "Tab onto Create".

### B. The scale: not started, only read. Plan
1. crates/theme: steps xs, sm, md, lg, xl with height (20, 28, 32, 40, 48), rounding (4, 6, 8, 12, 16), side room, text and icon size; "+"
   computed. In light.toml a component's key becomes a reference to a step or a sum (`"radius.md + menu.inset"`: parse.rs needs the sum), Classic's
   files keep their numbers; a test refuses a typed number for a height or radius key in light/dark. Every own number goes: list.row 30, menu.row
   28, size.row 30, control-small 26, rail-button 34, tab 36, start.create 34, nav label 30, title 40, form header 52, foot 36/26, tooltip 28,
   dimension 28/36, keys 18, and the radii (shell.tab, list, menu, row, tooltip, small, control, least, popup, panel). Uses in crates: radius.small
   96, control 253, popup 37, panel 18; size.control 25, control_small 10, row 9. More text steps are fine, more heights are not.
2. Every popup of the UI library takes our menu: md rows, 4 px room, md+ box (its 4 and 5: crates/app/src/main.rs:179-180; rows in
   vendor/gpui-component/src/menu/popup_menu.rs 1279 and 1536 to 1580). A global from the app, as `CodeGutterMetrics`.
3. Wrappers concentric: menus, lists, segmented, tab bar, rail, toolbar (32 + 2 x 8 = 48, rounding 16), chip fields, cards.
4. Tests: wrapper = item + room; every item in the gallery measures a step; style_guard refuses typed-in radii and item heights on new-look
   screens (its count may only fall). Long menus scroll in a small window. Click areas never get smaller.
5. Then my screens (Part Studio, dialogs, drawing, assembly). Pictures at 200 %, light and dark: toolbar with its menu open, dropdown,
   right-click menu, feature list, Extrude, tab bar.
Every new colour role needs its row in classic.txt (`cv/table.py <tree>`). parked/design-screens goes in with this: rebase it on these lands.

## design-screens: ready to land but for the Classic compare
`parked/design-screens` = noshape-wt/design-ui, **`8b46724fd7`**, 54 commits, tree clean, on main as of 13:15 UTC (look-screens and look-narrow are on main).
**look's agent/look-panels stands on `8b46724fd7`**: new commits go on top; if a rebase rewrites it, tell look.
- Green: clippy of all UI crates and the tests of part-studio (1430) and app on `8b46724fd7` itself; theme, ui, app-core, variable-studio and assembly on
  `a40f094fab`, drawing on `765735adf4` (the same commits before the last rebases). Guard and colour table fine.
- **Open: the Classic compare**, units `design-pc1` to `design-pc4` (`pc1.out`…), and **the pictures**, unit `design-round12` (`round12.out` says ROUND DONE;
  29 scenes of `l12s.txt`, light and dark, into `s12l`/`s12d`). Both use the app of `a40f094fab` (spark `~/tmp/design/app`): don't build over it before they
  are through. The compare's other side is look's older `~/tmp/look/bin/s3` (`5cb2a399c2`; only read it, tell look when done), so differences may be look's or main's: go through each.
- They wait on spark: the lead's `lead-qa-first2.sh` set all jobs but qa's aside (`~/.slot-aside-qa`) and gives them back by itself 10 min after qa's
  last job, at about 18:28 UTC at the latest. Don't move the tickets, don't start the jobs again.
- Then: land.sh with `NOSHAPE_LAND_QUEUE_HOST=vibe2`, in the background.

## The pictures
- Not seen in a picture yet (new look): Appearance's place and footer, parts rows' width, pattern rows, the "Editing …" bar, number rows, Reference manager, Insert
  view, chooser, Variable input, Configurations, one header and footer for the panels of the left bar (`side_header`, `side_footer` in ui/shell.rs: Performance,
  Document notes, Where used, Tab manager; scenes d-perf, d-notes, d-where, d-tabs), and ds-hole with the hole sketch on the plate's top face.
- `put.py <show>=<scene>…` (reads s12l/s12d) copies to /root/lead-scratch/design/show-<show>-{light,dark}.png (names and groups: to-show.md; there now:
  `118a4caadd`). The lead's order: groups 1 to 3 in one message once clean, then Create Drawing, group 4's other dialogs in dark, group 5. This round
  still has the old corners, and the new scale changes every screen.
- `con4.py <out> <dir> <four scenes>` contact picture, `two.py <out> <scale> <file.png:l,t,r,b>…` crops. The 97 lines on the ground (`s10.txt`) are judged: table
  lines, card edges and split buttons' inner lines stay, Performance's are mended.
- KEEP the line across the boss in show-part (live draws a selected face's outline through). The hole callout on bottom faces is psui's P1 ticket.
- Scenes that show nothing of their subject: face-menu-select-other, n-face-menu-select-create-selection, d-palette, n-asm-menu-release-workflows-on,
  drw-view-replicate-annotations-dialog.
- look's, not twice: 6 px between icon and label, key chips, split arrows, the dropdowns' one height, the panels' `pane_picks`.

## OLDER STATE (12-24 23:52), what still holds

0. **Hosts** (lead 23:37, 23:43): main is open (candidate `fb6ed5490a` named). vibe2 only for the land queue until qa's verdict. spark: one job at a time through its queue
   (waiting builds and crate tests go before replays there: a long "running:" empty is normal); if it stops answering, start nothing there and tell the lead at once. My clippy and
   tests go to ymini (`allcheck.sh`, `mactest.sh`, both from the frozen copy; one ticket at a time).
5. **Classic compare**: `pcrun.sh pc1` (34 drawing scenes), `pc2` (33 assembly and Part Studio scenes), `pc3`, `pc4` (44 dialog scenes); prints DIFF lines and a total.
6. Open from pictures: number fields, merge cards' gap, table heads, Insert group, explode's active row, menu row widths, B/I in drawing properties, tolerance dialog with two rows,
   note colours in dark, hatch dialog, drag pills, print setup, hole table's corners, the folder path; margins of the 265 to 440 px wide dialogs (Named views, Reference manager,
   Material, Where used, Mass properties: 5 px beside the rows, 12 in the header). Colours typed in on purpose or still open: `boxes2.py crates/<crate>`.
7. By hand still: `[view3d.dimension] callout`, gallery live reload and picture test.
8. look owns Isolate, command palette, section and analysis panels, feature-studio-ui, history-ui, release-ui, preferences-ui, page.rs: leave those files alone.
9. When all is done, delete by name: spark ~/tmp/design (app, tree, noshape-*, l2tree, px*), vibe2 ~/tmp/design.

A background waiter ends after 2 h at most; the unit it waits for runs on: start the waiter again, not the unit.

## Lands

- On main: land 1, land 2 (a41b4c7589), design-ui (`e232b38473`), **design-next (`c048b0d8e2`, 12:02): the five points and the hover shapes.** Its worktree
  (design-handoff) and host copies can go once the gallery sheet and the feature list are drawn from it (or draw them from design-ui).
- look owns `crates/preferences-ui`. Tell look (when below 200k tokens): `noshape_ui::list_item` is the row for its hand-made lists
  (material_libraries.rs:132), `corner` and the `page_*` helpers (crates/ui/src/pane.rs) are there for its panes.

## What runs where (lead 11:46 and 12:10)

The release candidate goes first on vibe2, spark, ymini and ymini2 until about 14:45. Until then: screens in code, no builds beyond what is queued.
- `mac2.sh` (background, once): design-ui's clippy and all tests on ymini2, behind qa's tickets: cxcheck.log. Clippy of noshape, assembly-ui and gallery
  had passed in the run the lead stopped at 12:07 (older base); no test had run. `push.sh ymini2 design-ui` puts newer files into the waiting copy.
- `u2pics.sh ds-rows ds-extrude ds-menu ds-sketch-part ds-sketch ds-docs ds-asm` (background): waits for look's app ~/tmp/look/bin/u2 on spark, then one
  slot ticket, light and dark; pictures into /root/design-scratch/u2/<theme>/<scene>/. `ds-rows` is the feature list: Extrude 2 selected, Fillet 1 under
  it hovered. If the wait ended without pictures (2 h limit, about 13:10), start it again.
- The gallery's pages can't be drawn on a Mac over ssh (no headless GPU): spark or vibe2, after 14:45 or in a gap.
cx.sh (design-ui) always ends with 0: read its "exit" line. Background runs need timeout 7200000. Never retry a run the lead stopped.

## FIRST: "Hover shapes never touch" (the user, through the lead, 12-24; DESIGN.md has the rule)

On main (`c048b0d8e2`). Tests on the Macs, all green: theme 10, ui 16 (every kind: shapes 2 px apart, every pixel between two neighbours
belongs to one), assembly-ui 306, part-studio-ui 1413, app-core, start-ui, drawing-ui and the other studios. The part-studio, app-core, start-ui and
assembly runs were before the last small changes (document tabs hover, `segment`); the app crate itself is only checked by the land queue.
- How: `Styled::shape_inset` (vendor/gpui-pre) draws fill, border and shadow smaller, layout and hit area stay; `PopupMenu::row_inset`; tokens
  `[size] item-gap` (0 / 2), `[row] side` (0 / 4); `apart*` and `list_item` in crates/ui/src/lib.rs; ~60 hand-made lists call them
  (`python3 /root/design-scratch/hovd.py <crate>` lists hover sites that don't). Not done: assembly_panels 996, 3176, 3314, assembly_view 5572.
- New with it: idle document tabs show a hover in the new look (Classic: none, as before); the rail's open button shows on the gallery sheet.
- The sheet looked at once (10:35): right in light and dark; it was cut off at the bottom, page height is 1720 now.
- **OWED to the lead**, names in /root/lead-scratch/design/ (none exists yet): `near-features-light.png`, `near-features-dark.png` (whole 1600x1000
  windows from near/pics: feature list with a hovered row beside a selected one; add a scene if none of the three shows it) and `near-gallery.png`
  (neighbours.png of the gallery: shots/ has only the old one that is cut off; draw it again on spark or vibe2 with
  `rb.sh bash -c "cargo run -q -p noshape-gallery --features shots -- --shots target-shots"`). Look at them first; check that `list_item`'s 4 px margin doesn't crowd rows with little padding.
- Also owed: Classic picture compare of three scenes against e232b38473 before the 17:00 cut (not done; design-next landed on tests and tokens only).

## Pictures

- Looked at from the build before (spark ~/tmp/design/pics): Part Studio, sketch, menu, assembly dark are good apart from what design-next fixes.
  New ones after design-next builds: buildpics.sh / pics-host.sh on spark still name design-ui; point them at design-handoff. Copy the best to
  /root/lead-scratch/design/ and give the lead the names. The swatch in Classic dark is fixed for every theme (say so with the pictures).
- **Survey for step 4**: 43 scenes of every studio in /root/design-scratch/sv, on spark ~/tmp/design/sv; `survey.sh <display> <theme> <part> <parts>`
  there puts each scene's last picture into sv-<theme>/ (not run yet, needs design-handoff's app). Look at them at 1000 px, list what still
  looks old, fix by screen: assemblies, drawings, Variable and Feature Studios, history, releases, Preferences; then the switch-over (step 5).

## Open

About 200 places without the no-dead-space rule (dead.py; mostly forms and footers); ~470 hand-drawn borders; typed.py ranks what is typed in.
Zebra stripes' own green ✓, tolerance and array rows, print setup's header, a conic's Rho box, the primary button with a second opacity in
part_studio/sketch.rs, `[view3d.dimension] callout` unused, the gallery's live reload and picture test. look owns icons, view cube, 3D view, empty and
loading states (ui/src/empty.rs, progress.rs). After landing: remove noshape-old, -old2, -base, l2tree, px* on spark by exact name.

## Scripts (/root/design-scratch)

`quick.sh <host> <crates>` clippy only (run it in the background: the slot's wait can be long); `pxspark.sh` the pixel compare on spark after a build there;
`check2.sh <host> <a|b>` clippy and tests in two halves, one per Mac at the same time; `mactest.sh <host> <crates>` tests; `appbuild.sh <host>` app
and gallery; `resync.sh <host>` newest files for a run that still waits; `pics.sh <host> <scenes>` whole windows, 1600x1000, light and
dark, into pics/; `probs.py <log>`; `guard/guard` counts design-ui, `guard/guard-theme` design-theme (each has its path compiled in).
ymini and ymini2 are two Macs, one 6-job slot each, both with a warm design-ui folder; qa's release build goes first on ymini.

## Classic's contrast shortfalls (listed in crates/theme/src/tests.rs, not to be fixed)

Light: faint text on the four surfaces, control outline, hovered button text, success text on its soft fill, warning fill. Dark:
faint text on the four surfaces, button text in three states, danger text on its soft fill, unshaded 3D edges.

## The token format, as decided

- TOML, tables nested as the types are; keys are the field names with dashes. `extends = "<theme>"` gives only what differs, and
  references see the values the extending theme changed. A theme that extends nothing must have every token.
- A colour is `"#rgb"`, `"#rrggbb"`, `"#rrggbbaa"`, a palette colour (`"gray.200"`, from `[palette]`) or another token
  (`"text.primary"`), with an optional opacity: `"… / 40%"`, `"… / 0.4"`, `"… / opacity.muted"`. A number may name another number.
- A shadow is a list of layers `{ x, y, blur, spread, color }`; a font is a list of families, first match wins.
- All problems of a file are reported at once, unknown keys with the nearest real one.
- To add a token: a field in `tokens.rs` and its value in the themes that extend nothing. look adds `[view3d]` values this way.
- `[icon]` has primary, secondary, accent, success, warning, danger, axis-x, axis-y, axis-z.
- `[bridge]` holds today's 58 `theme::p()` roles and `[bridge-hex]` the typed-in colours by their Classic light value. Both go at
  the switch-over.
- Classic light and dark are exempt from the contrast rule only for the pairs listed in the test.
- `NOSHAPE_THEME=light|dark` (on agent/design-ui) shows the new look; without it the app is Classic.
- `[button]`, `[tool]`, `[row]`, `[keys]`, `[tooltip]` (on agent/design-ui) hold what Classic and the new look draw differently.

## What is left until the whole app can switch (counted 12-24 in design-next: typed-in colours / corners / borders)

Typed-in colours already follow the theme through `[bridge-hex]`; corners, borders, shadows and buttons drawn by hand do not. In DESIGN.md's order:
- Assembly (265 / 68 / 137): Insert dialog (render_insert_other, render_insert_part), standard content, explode, named positions, tool search, BOM, mass.
- Drawing (527 / 109 / 239, the largest): palette, datum and tolerance dialogs, drawing properties, section, sheet bar, tables, references, hatch.
- Variable Studio (91 / 30 / 63): insert dialog, table view, configuration panel, import. Feature Studio (70 / 20 / 27): import, notices, search, bars.
- History (87 / 24 / 49): panel, merge, compare, version properties. Release (125 / 43 / 71): release dialog, workflow, numbering, add source.
- Preferences (62 / 22 / 35): look. Start page (66 / 30 / 32): done with design-next apart from its dialogs.
- Part Studio's rest (511 / 126 / 251): select_item.rs, configuration panel, custom tables, inspection tools, mini toolbars, sketch extras.
- app-core and app (317 / 102 / 144): properties, print setup, version bar, notifications, tab manager, file tabs, visibility, share-like dialogs.
- Idea to save time: a corner bridge like bridge-hex, `rounded(px(3.))` (430 places, mostly 2, 3, 4) through one function with a table in the theme.
- Then step 5: the new look for everyone; Classic, the bridge and the hex table go.
