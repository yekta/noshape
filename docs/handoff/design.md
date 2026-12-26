# design: current state (2026-12-26 11:21 UTC)

## STATE 2026-12-26 11:07 UTC (newest; wins over what follows)

- **To land: `fb5229bf35`** (`parked/design-screens`), not `f65ef48dd7` as written below. Both Macs are clean on it (clippy; ui, theme, app-core, start-ui, gallery, assembly,
  drawing, variable-studio, Part Studio, all menu tests); a test merge with main of 10:59 had no conflicts.
- **11:21: first replay half read: 625 of 685 pictures alike, two things to mend before the land, on `fb5229bf35`** (r1.out; crops in /root/design-scratch/x3):
  1. cl-tool-menu-keys 11, 12 (light and dark): a letter typed while a split tool's menu is open closes it; before, it stayed open. Cause: os_menu.rs:1054, OsMenu's shortcut rule,
     which the old library menus of tools didn't have. Mend: `if !this.page && !this.tools && ...`, with a test (letter leaves a tools menu open), then play the scene again.
  2. cs62-tolerance 07 to 22 (light and dark): the Deviation row and everything under it in Constrained surface stand 1 px higher (Optimize's row unchanged). Not found yet: the base
     app lnew is 96343dbcfd, older than the branch's base 97a749f391, so look first whether main did it (git log 96343dbcfd..97a749f391 on feature_dialog.rs, surface.rs, vendor),
     then the diff of feature_dialog.rs around the group header (3396, 3764).
  The rest is no fault: carets (1x16), one pixel in insert-dxf, sketch-text-bold-italic 04, 06, 33 (the 3D view still turning after n and f). cfg29-sml-variable-per-row was stopped by its
  90 s limit in both themes: play it again alone. The three assembly scenes with the first zoom are alike now.
- **Replays on spark** (unit `design-cmp6`): the first half runs since 11:04, the second comes right after look's plays or itself; results in /root/design-scratch/r1.out and r2.out (`grep "^same"`,
  "DIFF name.theme NN.png N px"). Read r1 as soon as it is there, fix a real fault at once. Both clean: `stack.sh origin/main fb5229bf35` (six commits), touch -c, chk.sh,
  cv/table.py, land.sh with vibe2, no need to ask. After 12:30 it goes into the 05:00 cut. Then tell look that `pane_switch` and `take_out` are on main.
- **Walk through the app** (unit `design-walk`, spark ticket 1798283175498299321.240821, behind both halves): 283 scenes, light and dark, app of `fb5229bf35`, last four pictures of each in
  spark `~/tmp/design/walk/{light,dark}/<scene>.<n>.png` + `.shapes`; output walk.out. Then copy them to /root/design-scratch/walk and run `oldcol.py walk 100` (colours no token of
  the theme gives, only inside panels; 17 s for 92 pictures of 200 %) and `tools/ui-parity/shapes.py`: that gives the confirmed list. It resumes if cut.
- **Where the old look is left (Lead 10:23), most used first.** Checked so far with oldcol.py on 92 pictures of 46 screens at 200 % (an older app, f6d77a8083): no old colour left except
  the drawing value box's sky-blue focus glow, which the newer branch has mended already. The code list below is therefore much shorter than its 67 places: most of them only draw
  Classic's line before a crates/ui helper replaces it. Really left, from the code (kitbtn.py: buttons of the old library with no helper; 19):
  1. sketch: "Edit pattern" in the pattern's right-click menu (done on design-after); 2. drawing: Cancel/OK of the colour dialog and of the panels without a check mark, Done of
  the custom table picker and of the BOM stack bar (done on design-after); Create Drawing's close (drawing_create.rs:662, 36x32, look at it), "more" of the inspection
  list (drawing_panels.rs:168), line style's colour (drawing_linestyle.rs:213), sheet scale's arrow (drawing_sheetprops.rs:253); 3. assembly: the check of a rename (done),
  the eyes of feature, connector and mate rows (assembly_behaviors.rs:2022, assembly_panels.rs:1104, assembly_view.rs:5643; 20 px, on the xs step), reflection's image
  (assembly_reflection.rs:268); 4. analysis: the surface comb's table (analysis_tools.rs:1698: typed white and shadow). Not yet seen: everything the walk will show.
- **`agent/design-after` = `38d4ce41c8`** (`parked/design-after`): Material, Change line style, Material's two tabs, the buttons above. Not compiled; syntax and guard pass. Needs a build, the Mac
  tests of drawing-ui, part-studio-ui and assembly-ui, and a Classic compare of its own (material-*, *linestyle*, sketch pattern menu, drawing colour, custom table).
  Not in the list (look's): Feature Studio, Preferences, Release, empty states, isolate_ui.rs.
- **To land: `f65ef48dd7`** (`agent/design-screens` = `parked/design-screens` = `frozen`): the screens, six commits. Nothing newer goes in; the replays and the
  Macs check exactly this. All four Classic compares are read (1383 pictures alike, one real fault, fixed: split tools' menu outline in dark).
- **Running, don't start again**: unit `design-cmp6` (54 names in two halves, spark tickets ...3875745 and ...3875746, after look's two; results r1.out, r2.out,
  pictures `~/tmp/design/px-r1`, `px-r2`); x1 (ymini: ui, theme, app-core, start, gallery, assembly, drawing, variable studio), x2 (ymini2: Part Studio, app
  clippy); `python3 probs.py x1.log` lists problems. In the replays look at the three assembly scenes that differed by the first zoom
  (asm-empty-menu-isometric, asm-menu-fix-instance, asm-show-mates-mode) and at cl-tool-menus, cl-tool-menu-keys in dark.
- **Read the first half when it ends**, fix a fault at once. Both halves and both Macs clean -> fetch, `stack.sh origin/main f65ef48dd7`, land.sh
  (`NOSHAPE_LAND_QUEUE_HOST=vibe2`), without asking. After 12:30 it is for the 05:00 cut. If one commit is the only thing not clean, land the other five.
  Then tell look that `pane_switch` and `take_out` are on main.
- **New work: `agent/design-after`** (`parked/design-after`, commit with `park2.sh "<message>"`; the worktree design-ui is on it) = `d7b1856c03`, on top of the screens,
  syntax and guard pass, NOT compiled: Material (search text in line with the other fields, 8 px between the rows, + square, Custom and Variable on the shared
  setting rows), Change line style's edges as pick rows. Lands after the screens, with its own Classic compare (material-*, *linestyle*).
- **Pictures**: ring6 = `f65ef48dd7` at 200 %, `hidpi6.sh` on spark (ticket ...3948152, 46 scenes of l6.txt, light and dark -> `~/tmp/design/hd6`, log hidpi6.log). New
  scenes t-* (local t200/, spark sv200/): tooltips t-rail, t-side, t-bar, t-head, t-tabmgr, t-title; drop lines t-drop, t-drop-asm, t-drop-tab; drawing toolbar
  menus t-drmenu, t-drmenu2; t-note, t-skdim (sketch dimension's box: then add a click on its tolerance button by px), t-hcallout, t-hcallout-fit, t-linestyle,
  t-mat-custom, t-mat-var. Then the best 4 or 5 as show-* in /root/lead-scratch/design/, paths to the lead.
- **The lead's three faults and the BOM dialog**: all in `f65ef48dd7`. Seen: the guide line's foot has no tick. Tooltips, drop line, BOM: wait for hd6.
- Looked at, 200 %, clean: configurations, tab manager, part menu, tab menu, face menu, sheet menu, pattern dialog, Export, hatch. Material: faults fixed, see above.
- Old look left: Create Drawing's close button (a kit button of its own, drawing_create.rs:662: look at q-create-drawing), Material's values of the picked material (each
  underlined). by-hand.md is read through except the mass table (assembly_panels.rs:2794); the crosses all use the shared one. dead.py: 59 places outside look's
  crates, the first 24 read as mostly labels and forms.

## STATE 2026-12-26 08:50 UTC (what the part above doesn't change still holds)
- **First land (sizes) is on main** as `807c3eb22c`; look knows. vibe2's copies (design-theme, design-ui) are deleted, `park.sh` no longer writes there.
- **Screens** = `e544906a6d` (`agent/design-screens`, `parked/design-screens`, `frozen`): `3da2caa3f1` (one commit on main of 08:28, what the lead's order means)
  plus three small ones: table dialogs, dimension box and Text dialog, a rename. Guard and syntax ok. **Not compiled yet as a whole**: x1.log (ymini: clippy + tests of
  ui, theme, app-core, start, gallery, assembly, drawing, variable studio; the first try found two name clashes, fixed), x2.log (ymini2: Part Studio, app clippy).
  `python3 probs.py x1.log` lists problems. Both hosts' folder `design-ui` holds `e544906a6d`.
- **Classic compare**: unit `design-scr`, spark tickets 2292894, 2292890, 2292892, 2292944 (build `42069188b1`); results s1..4.out, cmp5.out. It does not cover the drag
  marks, the tooltips and the three small commits: replay those scenes (drag, tooltip, drawing tables, dimension palette, sketch text) with a build of the newest tree.
  Clean and tests green -> fetch, rebase, `stack.sh origin/main <sha>` (six commits, never HEAD), `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`, watch until
  LANDED, by 12:30 for the 17:00 cut. If only the small ones have trouble, land `3da2caa3f1`. Then tell look that `pane_switch` and `take_out` are on main.
- **The lead's three faults**: tooltips 4 px clear of the bars and centred on the button (`TipSide::Bar`), the drop line as long as the rows (`list_drop_line`, `past`
  gone), no tick at the guide line's foot (`group_tick`). All in the code, none seen in a picture yet: hd7 is older.
- **New since hd7, not seen yet**: BOM and custom table properties (`table_setting`, `table_field`, `table_value`: one left edge for names, fields 8 px apart, long names
  end in "...", corner tiles centred), `drawing_badge` ("In progress", xs), dimension box (`drawing_palette`: 8 px room, all boxes md, our focus line instead of the glow,
  no rule under the grip), sketch Text dialog (md font list, four md toggles, `tool_ink`, preview in line with the edit box), `form_fill` (four dialogs let 5 % of the
  view through), Appearance's two colour blocks in line. Pictures: build the newest tree on spark, scenes r-bom-props, r-dr-tol, r-text, r-sk-look, r-ctables, hidpi5q.sh.
- **Still in the old look, most used first**: (1) sketch: Constraint manager and Profile inspector (`diag_dialog`; the first stands 3 px lower than the other cards),
  Insert DXF / image, the sketch dimension's value box (no picture of it yet: add a scene); (2) right-click menus are done, look at r-context, r-face-menu, r-part-menu;
  (3) drawing toolbar in dark: r-drawing dark looked right, its open menus have no picture; note bar (drawing_note.rs: B / I / U), dimension box of a hole callout and with
  Fit; (4) Variable Studio: arrows of the type column 1 px below the text; (5) hand-drawn rows in by-hand.md; (6) places without the no-dead-space rule (dead.py).
- hd7 crops still to look at, light and dark: r-cfg-more's panel (2360,180,3160,780), r-config, r-hatch, r-tab-menu, r-tab-manager, r-material, r-export, r-sheet-props,
  r-asm-pattern. Then the best 4 or 5 as show-* in /root/lead-scratch/design/, paths to the lead.
- look: `agent/look-rules` (`3a14ebcb76`) brings `under`, `over`, `popup_under_right` (use them, don't write own ones); `agent/look-light` changes `[view3d.plane]` and
  `[view3d.light]` in the theme files (tell look before touching those). look leaves ui/src/drop.rs to me.

## STATE 2026-12-26 02:25 UTC (what the part above doesn't change still holds)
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
