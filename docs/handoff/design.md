# design: current state (2026-12-26 02:25 UTC)

**Output rule (lead)**: at most 40 lines per command, cut to 160 characters (`| cut -c1-160 | head -40`), only the lines of a file needed.

## STATE 2026-12-26 02:25 UTC (newest; wins over what follows)
- **Screens** = `3168214c11` (`parked/design-screens`, noshape-wt/design-ui, clean; also in `frozen` and copied into `tst3`'s tree on ymini2,
  which still waited: `tst3` compiles this code). NOT compiled yet; syntax, exports and guard pass. ring3 (pictures) is still `9c4d80129f`.
- **Menu piece is written.** No screen builds on the library's PopupMenu any more. `menu_row_box(row, text, side)`, `menu_row_icon(icon, size,
  left, row)` (crates/ui/menu.rs) draw os_menu's rows, separators apart, and `menu_item`'s. `tool_menu_row`, `menu_tool_item`, `fit_tool_menu`,
  `fit_split_menu` are gone. The five toolbar arrows: `os_ui::tool_menu(arrow, group, |m, w, cx| …)` with rows from `ui::tool_item(name, icon,
  keys)`; `OsMenu::tool_list()` has Classic's numbers (row 32, 1 px apart, icon 6, text 30, min 180, max 500, corner 3, 75 % of the window,
  Chrome's scrollbar) in one branch of render; in the new look a menu too long scrolls with the kit's scrollbar, tools at 75 % too.
  `OsMenu::right_click(f)` gives the last row its own right-click menu (added custom features), the list stays open under it; choosing or Esc
  there closes both (before, Esc closed only the upper one: look at it). `choices` and `tools` give no `ui_state`, as before.
- Known Classic differences to look for in the compare: a tools menu near the window's right edge (shifted before it is kept inside, not after),
  a letter key with such a menu open closes it and goes on to the page.
- **Tests written, never run**: part-studio-ui `classic_menu_tests.rs` (choice list, 3 tools, 16 tools with scrollbar: same boxes and name
  places as the library's list), `new_look_tests.rs` `a_features_menu_lines_up_and_hides_what_is_under_it`, start-ui `create_and_its_menu` (names
  in one column, nothing under the menu lights).
- **by-hand.md** has the better row search (`byhand.py <tree>`: looks at an element's own calls): library menus 0, popups with a shadow and no
  helper near 30, rows 30. READ in Part Studio: default_tolerances, tolerance popup, degree label, tool search, sm Select other all have their
  helper; nothing left there but select_item.rs:1995 (Derived's chips). Moved to `list_item` in `3168214c11`: material list, Properties of several
  parts (row xl), missing annotations. Next: the document bar (workspace.rs 1689, 2463, 3736), assembly_panels.rs:2794 (mass table) and
  assembly_positions.rs:779, agent_setup.rs:290, custom_tables.rs:320, the filter toggles (assembly_panels.rs:5607, assembly_view.rs:6896,
  drawing_palette.rs:526). isolate_ui.rs is look's.
- Small open picture faults and the cleanup list of 12-24: `git show ddcef8484e:docs/handoff/design.md`, lines 142-156.
- Waiting: `tst3` (ymini2), `land1c` (ymini), the four Classic compares and `design-pics` (spark, from 03:00). None had begun. look-panels is
  queued again (`95ec121b`), the first size land follows it.

## STATE 2026-12-26 01:32 UTC (what the part above doesn't change still holds)

- **First size land** `96343dbcfd` (`parked/design-scale`, noshape-wt/design-theme; on look's `130b0d3252`, not on main at 01:27): app builds
  (spark `~/tmp/design/lnew`); theme, ui (the `self_start` test too), app-core tests and clippy with the app GREEN on ymini (land1b). Running:
  `land1c` on ymini (`land1c.log`, background): clippy, then tests of the nine other UI crates. The four Classic compares (unit `design-landapps`,
  `l1.out`..`l4.out`) stand in spark's `~/.slot-aside-first`, put there by the lead: leave them. Land only when all of these are clean and look's
  land is on main (then rebase; if it failed: tag `design-scale-before-look`). Then tell look.
- **Screens** `9c4d80129f` (`parked/design-screens`, noshape-wt/design-ui; also in `frozen`). Since `cee16a5ac2`: two missing names fixed (`apart`,
  `menu_columns` not exported); the library's ticked rows and separators have our menu's columns and line (`MenuLook.column`); `menu_item` uses
  the same columns; gallery page "Menus" (six kinds); ui test `every_menu_starts_its_names_in_one_place`. Guard and Classic table clean; not
  compiled yet. Waiting: `tst3` on ymini2 (clippy + tests; its host copy is corrected to `9c4d80129f`); unit `design-ring3` (`ring3.sh`,
  `ring3.log`: the app on spark, copy corrected too); unit `design-pics` (`pics3.sh`): after BUILT the 29 scenes at 200 %, both themes -> `hd5/`.
- **Next**: look at hd5 at 200 % (first tool menu, Extrude, assembly pattern, tab manager, Configurations, hatch, drawing, tab menu), fix, send the
  lead the best 4-5, light and dark (replace /root/lead-scratch/design/show-tool-menu-*: old 33 px rows). Clippy of noshape-gallery (not in tst3) and
  its "Menus" page as a picture (spark, `--features shots`; the page height 900 is a guess).
- Checked and left: a field's list starts its names 12 px in, under the field's own value (menus 14); popups drawn by hand in my crates all take
  their new look from a helper. `exports.py <tree>` finds `noshape_ui::` names that aren't exported (run it beside syn.sh).
- After that: `a9b07df886` (os_menu's right side = its left, new look only): NOT in `frozen`, tst3 or ring3; not compiled. ring3 is BUILT (`9c4d80129f`).
- **Lead 12-26 ~01:35, in work**: "the popups of the library on our one menu component, then the Create menu and the right-click menus, each with its gallery
  scene and tests; list every place that still draws a menu, popup or list row by hand (file:line)"; spark is the release's until about 02:45; don't touch
  icon files (look brings 293). List: /root/lead-scratch/design/by-hand.md (`byhand.py <tree>`; candidates by pattern, not read yet). Left to write: the
  library's `.dropdown_menu` callers (list there) onto `os_menu::open_under`; os_menu's rows and key chips drawn by the ui crate's own functions
  (`shortcut`, one row function shared with `menu_item`), a test in app-core of a right-click menu and of Create; then the list, one by one.
- r-vars has no variables in its start, r-material's dialog doesn't show: both scenes need another start or longer wait.

## STATE 2026-12-26 00:58 UTC (what the part above doesn't change still holds)
**Lead's order (00:4x)**: look at the pictures at 200 % (even margins, concentric, no cut shadow, no divider touching a card, text and icon in line), fix, send the best 4 or 5 scenes light and dark;
meanwhile library popups, Create menu, right-click menus WITH their gallery scenes; queue the first size land as soon as its ui test and the four Classic compares are green (it stands on look's
panels land, still waiting on vibe2). Icons are look's. Tables: 28 = sm, 30 to 37 = md. Output <= 40 lines per command, crops <= 800x600.
- **First land of the sizes**: `agent/design-scale` = noshape-wt/design-theme `96343dbcfd` (= `parked/design-scale`; was `31ed8eb1a0`, which didn't compile: `side_room` and `name_size` stood twice in
  ui/form.rs). One commit on look's queued `130b0d3252` (not on main at 00:46). When that lands: rebase onto main; if it fails: tag `design-scale-before-look`. NOTHING of `96343dbcfd` is compiled or
  tested yet; the ui test's fix (`self_start` in `document_tab`) neither. Left: land1b (below), then clippy + tests of the nine other UI crates (`cx1.sh ymini land1c '...'`), the four compares, land.sh from
  design-theme in the background, then tell look (it waits for that word: five popup lists onto `popup_under`, row heights; after it agent/look-drop).
- **Screens**: noshape-wt/design-ui = `parked/design-screens` `cee16a5ac2`: three commits on the first land. NOT compiled; syntax, guard and classic table are clean. Later landed crate by crate.
  New (`cee16a5ac2`), all from the pictures, new look only unless said:
  - every menu has the same columns (`noshape_ui::menu_columns`: icon 10 px in, text at 34, without icons 10; kit's `MenuLook.side`); the toolbar menu's rows were 33 high, now 32; separators in line;
  - `form.pad` 12 -> 8 (theme): the check and cross stand 8 px from top AND side, concentric with the card (8 + 8 = 16), as the feature list's field does; header and foot follow it;
  - segments of dialog tabs: 2 px from the track on all sides (were 3 beside, 2 above);
  - Configurations box: its button 8 px from the card (was 15), names in line with "Features"; assembly's filter text where Part Studio's is;
  - tab manager: the selected row is a list row like the others (hard blue outline and bar only in Classic);
  - drawing toolbar: tools 32 (were 30), carets 18, starts where the others do; it folds at windows wider by 32/30;
  - value rows of small dialogs (`param_row`, `param_row_plain`: pattern, Animate, relation, zebra, reflection): name above, field 32, value at the left, icon button beside it 32 (`field_button`, `icon_beside`);
  - hatch panel: fields 32, 8 apart, to the card's edge; ticked checkboxes are `action.fill` everywhere, as switches;
  - a tab's right-click menu opens with `open_over`, 4 px from the tab (was 12; Classic's place is meant to be the same: check in the compare).
- **Pictures**: `hd4/{light,dark}` = 29 scenes of the OLD app `d07ea8f62d` (before the fixes above). Seen in light: all but r-mate's siblings; in dark: extrude, tool, create, tab, feature, "+" menus, asm.
  Copied for the lead: /root/lead-scratch/design/show-{create-menu,plus-menu,feature-menu,tool-menu,assembly}-{light,dark}.png. Of these the tool menu shows its old 33 px rows. RETAKE all 29 from `ring3`
  (below), first r-extrude, r-asm-pattern, r-tab-manager, r-config, r-hatch, r-drawing, r-tab-menu, r-tool-menu. r-material and r-vars show nothing of their subject.
  Draft analysis (outlined pick box, 26 px field, ? at the edge) is look's panel: not told to look yet.
  `python3 two.py <out> <scale> <file.png:l,t,r,b>`; contact sheets: `python3 sheet.py <out> <columns> <scale> <files>`.
- **Next**: gallery scenes of the menus (pages.rs:123 and :198 show only `menu_item`: add the tool menu, a menu with and without icons, a field's list, a right-click menu, with a test that measures them);
  a test for `menu_columns` in app-core (tool row, right-click menu and field list start their text at the same x); tests that measured the old values (dialog pad, header, param rows) will need new ones.
- **Running / waiting, don't start again** (waiters end after 2 h: start only the waiter again):
  - spark: unit `design-landapps` (`landapps.out`, `lnew.log`): builds `96343dbcfd` -> `lnew` (`lbase` = `130b0d3252` is there), then the four Classic compares (`l1.out`..`l4.out`, spark `~/tmp/design/px-l1`..`4`)
    and beside them the screens -> `~/tmp/design/ring3` (`ring3.log`; it takes what `frozen` holds when it starts: `cee16a5ac2`). At 00:55 it waited behind a 40 min qa job started 00:41.
  - ymini `land1b` (`land1b.log`; host copy = `96343dbcfd`): theme, ui, app-core tests, clippy of those and the app. ymini2 `tst3` (`tst3.log`): the screens. The lead has both tickets set aside
    (`~/noshape-host/slotq.aside`): leave them. tst3's host copy was being brought to `cee16a5ac2` at 00:58 (background bd1f5f9xn): check that it ended with "mac2 ok".
- **Frozen copies**: frozen1 = first land, frozen = screens, frozenb = the compare's base (sha in each HEAD).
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
