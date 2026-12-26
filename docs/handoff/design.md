# design: current state (2026-12-26 00:17 UTC)

**Output rule (lead)**: at most 40 lines per command, cut to 160 characters (`| cut -c1-160 | head -40`), only the lines of a file needed.

## STATE 2026-12-26 00:17 UTC (newest; wins over what follows)
**Lead's order (after midnight)**: land the first size land when its remaining tests and the Classic compare are clean, NOT before; meanwhile build the next pieces on top of it (library popups on our
menu, Create menu, right-click menus). Pictures of menus, popups and title bar come before further code (the user has seen no finished screen since the evening of 12-25): look at each one at
200 %, fix what you see, before anything goes to the lead. Check: rounding concentric and from the scale; shadows not cut; items side by side 2 px apart, no dead space; heights from the five
sizes; no divider touches a card. Then the four or five best scenes, light AND dark, paths to the lead. Tables: 28 = sm, 30 to 37 = md. Icons are look's. Crops <= 800x600.
- **First land of the sizes**: `agent/design-scale` = noshape-wt/design-theme `31ed8eb1a0` (= `parked/design-scale`), one commit on top of look's queued land `130b0d3252`
  (origin/queue/look-panels-130b0d32; NOT on main yet at 00:12). If that lands: `git rebase` onto main; if it fails: tag `design-scale-before-look` (`d2d20198fe`) is the state without it.
  Checked so far only as `8b387472ec` (before look's panels): clippy clean, all tests green but `a_button_beside_the_tabs...` (ui), since put right (a document tab keeps its top margin in any
  bar: `self_start`). Of `31ed8eb1a0` nothing is compiled yet. Left: land1b (below), then the same for assembly-ui, drawing-ui, part-studio-ui, history-ui, release-ui, start-ui,
  variable-studio-ui, preferences-ui, feature-studio-ui (clippy + tests: `cx1.sh ymini land1c '...'`), the Classic compare, then land.sh. Then tell look (it waits for that word: five popup lists
  onto `popup_under`, history's, release's and start's rows onto the sizes; after its panels comes agent/look-drop, crates/ui/src/drop.rs).
- **Screens**: noshape-wt/design-ui = `parked/design-screens` `a93cdc1b3c`: two commits on top of the first land (all screens in one; tag `design-screens-before3` = the old history). Merged with look's
  panels (look's side where we met; menu rows of release's lists are `menu_row`). NOT compiled since `d07ea8f62d`'s parent. Later landed crate by crate (`git checkout a93cdc1b3c -- crates/<crate>`,
  its rows of style_guard.txt; vendor, ui, app-core, main.rs with the first).
  New tonight: lists under a custom table's name, the library searches of Select item and Where used stand 4 px under their field; Where used's lists are drawn over the rows below (also in Classic,
  where the rows painted over them); test `a_menus_row_is_concentric` for the Create menu and a document's right-click menu (start-ui, light and dark). Every hand-drawn popup of my crates goes through
  `page_menu` / `page_card` / `form_edge` now; library popups, Create and right-click menus are written, their pictures are not seen yet.
- **Running / waiting, don't start again** (background tasks end after 2 h: start only the waiter again):
  - spark: unit `design-app2`: 29 scenes at 200 % of the app `d07ea8f62d`, pictures to `/root/design-scratch/hd4/{light,dark}`; the lead put its ticket right after look's.
  - spark: unit `design-landapps` (`landapps.sh`, out `landapps.out`, logs `lbase.log`, `lnew.log`): builds `130b0d3252` and `31ed8eb1a0`, then the four Classic compares (`l1.out`..`l4.out`,
    pictures in spark's `~/tmp/design/px-l1`..`4`). The old compares s1..s4 are stopped (they compared the screens' app). Known: caret, clock, tooltip-delay differences.
  - ymini: `land1b` (log `land1b.log`, `31ed8eb1a0`): tests of theme, ui, app-core, then clippy of those and the app.
  - ymini2: `tst3` (log `tst3.log`, the screens at `c0bf4ea96b`): ui, app-core, then the size, tooltip, dropdown and menu tests of four screens. Not in it: start-ui's new test; clippy of design-ui.
- **Frozen copies**: frozen1 = first land (sha in frozen1/HEAD), frozen = screens (`c0bf4ea96b`, one commit behind), frozenb = the compare's base.
- **Typed heights left** (`cv/left.py`): text lines, dialog feet of shared parts, marks over the 3D view, the "make a copy" bar, Classic-only boxes. `cv/round.py <tree>`: what it still prints is right.
- **Pictures**: `python3 two.py <out> <scale> <light/r-x.png:l,t,r,b>`; good crops (200 % pixels): r-tool-menu 760,60,1200,360 and 600,0,1700,800; r-create-open 0,60,640,560; r-face-menu 900,500,1700,1100;
  r-feature-menu 120,200,720,1200; r-tab-menu 560,1560,1100,2000; r-plus-menu 60,1350,660,2000; r-asm-menu 2080,0,2600,600; r-dropdown 620,560,1220,1160; r-config 2480,150,3200,750; r-extrude 0,80,1300,1500.
  NOTHING of the scale has been sent to the lead yet.
- `~/bin/slot` on spark has no `--list` (it queues it as a job): `~/bin/slot --status`.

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

### A. Ring, menu's place, Create: `agent/design-ring` (noshape-wt/design-ring) `945f4c1574`, one commit on main. What it holds: this file at `3c14b00228`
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
