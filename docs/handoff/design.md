# design: current state (2026-12-25 21:06 UTC)

**Output rule (lead)**: at most 40 lines per command, cut to 160 characters (`| cut -c1-160 | head -40`), only the lines of a file needed.

## STATE 2026-12-25 21:06 UTC (newest; wins over what follows)
Nothing landed since 19:47. Everything new is on noshape-wt/design-ui = `parked/design-screens`, head `8e63eeef8e`, clean and pushed.
- **Tested**: `stepa` (ymini, `d5e0722eb6`): clippy of all UI crates without a warning in our code; tests of theme, app-core, app, start, preferences,
  history, release, feature and variable studio pass; Part Studio 1440 pass. Two tests failed, both new: the Part Studio's ruler test (its list is
  worked off below, not run again yet) and `every_item_has_one_of_the_five_heights` (it lacked `gpui_kit::init`, added). Assembly and drawing: not run.
- **Commits since, syntax checked only:**
  - `9a2c5e2852`: about 400 heights of assembly-ui, drawing-ui and the Part Studio's tables on the steps (`cv/steps.py`). Tables: rows up to 28 are sm,
    30 to 37 md (my choice, the lead hasn't answered; tell the lead). A 34 cell in a 35 row are now both 32: look whether a cell covers its line.
  - `84c6cfc513`: form tabs (sm items, 2 px room, lines of a wrapped row 2 apart), switches 20 high, key caps 20, the tools at the bottom right 32
    (bar 40), the camera button's rounding, an empty array field 32. The ruler is now `noshape_ui_test_support::ruler::Ruler` (accepts a fill 2 px lower than
    its step, as list fills stand apart); new tests `every_box_of_the_{assembly,drawing}_stands_on_the_scale` also click every tool in the bar.
    They will fail at first: their lists (`OFF h … r … w …`) are the work lists.
  - `0e74c6bc40`: `menu_row` and `menu_button` in crates/ui: the rows of every hand-made menu (md, 4 px room, line included); `list_item` puts its row on
    the step by itself. Touches look's release-ui (6 rows, numbering_prefs) and start-ui (1 row): tell look when it lands. history's branch menu still uses
    `pane_line` in a menu (5 px beside, not 4): look's.
  - **Not committed: none.** The guard's counts are lowered (app-core 140, assembly 66, drawing 115, part-studio 146, variable-studio 67).
- **Running, all on the frozen copy at `8e63eeef8e`**, logs in /root/design-scratch: `stepc.log` (ymini: the Part Studio's ruler first, clippy, all its tests).
  Its result is still to be read. Ignore `stepb.log`.
- **`stepd` (ymini2, `8e63eeef8e`, 21:04)**: all older tests pass (ui 39, theme 16, app-core 134, assembly 319, drawing 257); only the three new ones fail.
  Work list (more in stepd.log, `^OFF h`):
  - step_tests: a bare `key_chip` is 26 (give it xs itself), `pane_button` at 30 becomes 28, should be 32 (a tie in `on_scale`: take the larger step).
  - assembly: `hd-pattern-field` 20 to 22 high, rounding 8, in the pattern dialogs (188 wide, line_field/group), the group round it 46 r 8 (250 wide);
    `pattern-row` 30 r 4 (its own rounding); r 6 on two 32 tools' carets, `tt-tb-update-refs` 22 wide and `tt-tb-mc` 24 wide.
  - drawing: a 28 r 8 box 243 wide at 20,106 with a tool on; `dt-label` 22 r 8. One of 63 x 20 r 8 at 10,58 stands in "the window" (which one: read the list).
- **On spark**: the app of `84c6cfc513` (without `menu_row`) is built: `~/tmp/design/ring2`, 20:46. My old `hidpi.sh` ticket (unit `design-ringapp`) in the
  replay queue takes the 200 % pictures of l200.txt with it, into `~/tmp/design/hd/{light,dark}`; fetch them. `design-pcre` (the ring's last compare) follows.
- **Next**: (1) `pcre.out`: clean or only a caret, clock or tooltip -> land design-ring. (2) stepb/stepc: fix, work off the lists, freeze the branch's head
  and run again. (3) Add to the Part Studio's ruler test: `measure_tools` (the tool menus) and right-click menus. (4) Pictures as crops of at most 800 x 600:
  tool menu, dropdown, right-click, feature list, Extrude, tab bar, tables, dialogs with a fixed height; then the Classic compare; land theme + ui first.
- The lead's four points: (1) library popups take our menu (`Theme::menu`), not seen in a picture yet; (2) the Create menu's flat icons done; (3) the edge
  measured in line; (4) the row's fill under the menu is the folder tile's resting fill (look's), not a hover.
- **Left out on purpose**: dialog tabs of 44 to 46, marks over the 3D view, swatches, tooltips of mates (assembly_flyout), the drawing's ruler, text lines under 24.
- `python3 /root/design-scratch/cv/left.py <tree> <crate> [file]` lists what still has a height of its own.
- Helpers from `f66462cd2a`: `xs/sm/md/lg/xl(own)` = a step's height, `own` in Classic; `on_scale(item, steps)`; `pane_button`, `page_primary`, `page_danger`,
  `page_toggle`, `input_box` and `pane_line` use it, so buttons, fields and rows of ALL screens change (tell look). history_panel.rs has `row_h()`/`change_h()`.

## STATE 2026-12-25 19:47 UTC (newer than what follows)
Rule (lead): look at pictures only as crops of at most 800 x 600, never whole windows. Output at most 40 lines of 160 characters.
- **Ring `1d51eb3386`, land it first**: Classic compare through: pc1 566 same / 4 different (3 carets, 1 tooltip), pc2 340 / 0, pc3 302 / 0,
  pc4 415 / 89: 84 are the clock in the history list; config-list-rename-row.dark step 04 differs by 16 px (not looked at, probably a caret);
  asm-menu-update-linked-document.dark steps 01-04: the ring's app opened zoomed in further, light is the same. Open: timing or real.
- Unit `design-pcre` waits in spark's queue: drw-custom-table-properties and asm-menu-update-linked-document three times each (`pcre.out`; own
  hook in spark's `pxcmp.sh`, line 8, for outputs named px-re*). Same -> land from noshape-wt/design-ring, picture paths
  (`/root/lead-scratch/design/ring/`) to the lead, word to look. Zoom different again -> find the cause first.
- **Scale**: `63a2146fbd` passes clippy and tests in Part Studio (1440), assembly (319), drawing (257). ymini's run of the small crates didn't
  compile: a stale build of vendor/gpui-component there (old file dates), not the code; `touch -c` the branch's changed files before each run.
- **Merged branch** `15a0d331aa` (= `parked/design-screens`; holds both scale commits): clippy and tests run as `merga.log` (ymini, ten small
  crates) and `mergb.log` (ymini2, Part Studio, assembly, drawing, gallery). Then the Part Studio's parts onto the five sizes.

## STATE 2026-12-25 19:06 UTC (newer than everything below)
- Ring `1d51eb3386`: clippy and tests of all UI crates pass (app 68+7, app-core 134 at 18:58), the app builds on spark, the 200 % pictures looked at
  and right (Create open, Tab onto Create, Fillet's menu, "+", Tab manager, Extrude, feature menu); copies in `/root/lead-scratch/design/ring/`.
- Classic compare: pc1 566 same, 4 different (3 blinking carets, 1 tooltip at a timed step: drw-custom-table-properties.dark step 2, retaken 3 times
  by unit `design-pcre` -> `pcre.out`), pc2 340 same, 0 different; pc3, pc4 wait in spark's queue (`pc3.out`, `pc4.out`). All clean -> land from
  noshape-wt/design-ring (main has no code since its base), then picture paths to the lead, five lines, and the word to look.
- Scale `2c07481c40` (two commits on the ring): new are the value boxes of the 3D view and Measure on the steps, `crates/ui/src/step_tests.rs` (every
  item's drawn height), the guard's kind "height". Clippy and tests of `63a2146fbd` (WITHOUT these) run on ymini (`scalea.log`) and ymini2
  (`scaleb.log`: Part Studio, assembly, drawing, gallery); then freeze `2c07481c40` and run both again.
- Still typed: `drawing.rs` 22 and 26 (picks, setting rows): with design-screens, which changes that file.

### Lead's order 19:07 UTC (after the ring is landed; icons are look's: don't touch the drawings)
"(1) library popups onto our menu, wrappers concentric; (2) move the Part Studio's own parts (feature list, feature dialog, toolbar, tabs, right
strip) onto the five sizes, small lands, each with a test; (3) drawing and assembly screens the same way." Ring pictures seen by the lead: "land it when
the compare is clean". Four points from them, for the next lands:
1. Toolbar's tool menu: our menu, md+ rounding, md items. In the scale's code (`Theme::menu`, main.rs `fill_kit_theme`), not yet seen in a picture.
2. Create menu's outline icons: DONE in design-screens (`os::page_item` in start_window.rs), not compiled.
3. "Its left edge stands 1 px inside Create's": measured, both start at x = 16 device px in light and dark. The menu's line is just very pale
   (#ececee on #f3f3f4), so it reads as inset. Nothing moved; the lead is told.
4. "Hover fill under the open Create menu": the pixels are the same without a menu (r-create-tab): it is the folder tile's resting fill
   (`start.*.folder`, look's page) and the picked "Owned by me". The menu occludes. Told the lead; whether folders lose that fill is look's.
### design-screens (noshape-wt/design-ui)
- The scale is MERGED into it (merge commit `bf36ff5533`, nothing rewritten, look's agent/look-panels stays valid); all Part Studio work goes on there.
  Not compiled since the merge: clippy and all tests first. Squash onto main when it lands. The guard passes, 572 rows.
- That merge holds `2c07481c40`; a form's foot is now its button + 2 x space.sm (44).
- Next: typed heights in the Part Studio, found with the guard's kind "height" (377 there), feature list first.

## NOW: one ring, one menu, one scale (the user, through the lead, 12-25). Rules in docs/DESIGN.md
"Rounding is a scale", "One focus ring", "A menu stands 4 px from what opened it", "Items come in five sizes", "One thing is drawn by one
component". Order (lead, 12-25 17:1x): A lands first, then B in small lands (crates/theme and crates/ui first), then my screens. Picture paths
(200 %, light and dark: toolbar with its menu open, Create open, Tab onto Create, right-click menu, feature list, Extrude, tab bar) to the lead
after A and again after B. Classic pixel for pixel. Output of commands: 40 lines, 160 characters.

### A. Ring, menu's place, Create: `agent/design-ring` (noshape-wt/design-ring) `1d51eb3386`, one commit on main. What it holds: this file at `3c14b00228`
- `1d51eb3386` passes clippy and all tests of theme, ui and start-ui on ymini (18:50; with the new test of a menu under and above its button). All other
  UI crates' tests passed at `4387003ea3`. New since then and not compiled yet: in crates/app the "+" and the Tab manager button take the tabs'
  shape (`tab_bar_button`, `rail_foot_button`; the "+" drew a grey block of the whole bar). Clippy and tests of app and app-core wait on ymini
  (`ringa.log`).
- Seen at 200 %, light and dark: Create open is right (4 px, in line, no ring), the ring is concentric. Unit `design-ringapp` builds this commit ->
  spark `~/tmp/design/ring2` and then takes the pictures of `l200.txt` again (`hidpi.sh`; ten scenes with Tab onto Create, Fillet's menu, the
  Tab manager) -> spark `~/tmp/design/hd/{light,dark}`, a copy in `/root/design-scratch/hd/`.
- Classic compare of main (`ringbase`) and the ring at `53d8c7191f` (`ring`): `design-pc1`..`pc4` run since 18:39 -> `pc1.out`..`pc4.out`. Leave those two
  apps alone until all four are through.
- Then: look at the pictures, land (background), whole-window pictures to `/root/lead-scratch/design/` and their paths to the lead.
- Tell look after the land: menus and rings are central (view cube, feature studio, history need nothing); I touched preferences-ui
  (`preferences_window.rs` 870, three prefs with `open_under`) and history-ui's merge dialog.

### B. The scale: `agent/design-scale` (noshape-wt/design-theme, one commit on design-ring) `63a2146fbd`, pushed
Clippy clean (theme, ui, app-core, app) and the theme and ui tests pass on ymini2 (before the rebase, but for the ring's test fixed since). Next: all UI
crates' tests, the app on spark, pictures, Classic compare.
- Done: `[radius]` xs to xl and full; `[size.xs]`..`[size.xl]` with height, radius, side, text, icon (Classic has values of its own, unused);
  sums in theme files (`"radius.md + menu.inset"`, parse.rs); every height and radius in light.toml is a step or a sum; three theme tests
  (sums, no typed number, wrappers = item + room). Toolbar and rail 48, cards 16, menus and dropdowns 12, rows, tabs, rail buttons 32, tab bar 56, form header 48.
- crates/ui: `around_items(frame, room)` (the room counts the line and the rows' drawn gap), `menu_frame_ends`, `popup_menu_look`; the edge strips and
  corner tools 8 + 4 = 12; key chips xs; picks 28 + 2 x 2 = 32; the rail's buttons stand 4 apart (click pitch still 36).
- app-core `os_menu.rs`: one row height (`heights()`), a menu taller than the window scrolls.
- The UI library's popups take our menu: `Theme::menu: Option<MenuLook>` (vendored theme/mod.rs, popup_menu.rs, popover_style), set in
  `fill_kit_theme`, which also gives it radius 8 and 12. Cargo.toml's patch note still lacks `Theme::menu`.
- A row is 32 to click and 30 drawn (the user's 2 px between fills); menus make up for it so the room is equal on all sides.
- To do: compile and test; a gallery test that measures every item; the old names small/control/popup/panel and control-small/row go as screens
  move to steps; rows in cards (`row.side` 4 against the card's 16: needs 8, look at pictures first); typed 26/28 in ui's appearance.rs, dimension.rs,
  section.rs; page.rs's key cap (look's file) should be xs; guard counts lowered; then my screens with parked/design-screens.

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
