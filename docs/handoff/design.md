# design: current state (2026-12-26 17:24 UTC)

## STATE 17:24 UTC (wins over everything below)
- **Screens**: `design-screens-land` = `7b2b2150b5` (parked/design-screens-land), six commits on main of 16:53 (psui's tooltips and mates merged: the kit's
  plain tooltips are drawn by the app's `kit_tooltip` now), same tree as `design-merge`; syntax, guard, table pass; checked out in worktree design-ui
  (`agent/design-after` = `13b77097a0` is clean and pushed: check it out again once landed). r2: no fault (carets; docs-notes-panel dark is the clock, 11:41 against
  11:42). Last replay (unit `design-last` -> `last.out`): clean at 17:07: 685 same, 11 different (carets, one settling view). QUEUED 17:22 as `418c06ee76` (clippy clean, #4 in the queue; same six commits on newer main). After LANDED: tell look `pane_switch` and `take_out` are on main.
- **Preferences pictures**: `/root/lead-scratch/design/show-preferences-{light,dark}.png`, checked (corners, shadows whole, 8 pt to the window's edge). When the lead has seen them and the
  screens are queued before 22:00: queue the switch right behind (sw5: 3,526 passed, 0 failed, clippy 0). The rest of unit `design-swh` (heights, popups) still runs.
- **Typed looks on the switch = `design-after2` = `d622905d7e`** (parked/design-after2), one commit on `agent/design-switch`; the 12 type errors da1 found are fixed, ten conflicts
  resolved; syntax and table fine, guard: one colour too many in preferences-ui (theming.rs, `grey` under a choice). Next: check it out in worktree design-ui after QUEUED, name that
  colour, UPDATE_DOCS (THEMES.md, 21 theme tests), then `after.sh` on ymini (it has ops). It replaces `agent/design-after`.
- **Ops tests belong in every full run (lead)**: `sw4.sh` and `after.sh` have them; put them into any other script before using it.
- **Look switch = `71240cbda7`** (last commit: NEW-LOOK-DARK-MENU-NO-HOVER from qa, `noshape_ui::menu_hover`, not compiled yet; `design-after2` still sits on the commit before it) (parked/design-switch), rebased onto `7b2b2150b5` (tag before: `design-switch-before-rebase4`; sw5 tests `836951993d` = tag -rebase3). `c134734722` was fully green (15:59); two commits of corners follow (below), their full run is unit
  `design-sw5` (ymini2) -> `sw5.out`: clippy and all tests of theme, ui, gallery, part-studio, scene, app-core, ops, preferences, start, drawing, app.
  Not green in time: leave the two corner commits out (`c134734722` is the green state) and land them later. Lead 16:17: it lands right after the screens the same evening if the Preferences pictures are
  fine. Tag before the rebase: `design-switch-before-rebase2`.
- **Corners of everything that floats (lead 16:17, item 4)**: `tools/ui-parity/popups.py [--all] <folder>` (on design-after `13b77097a0`; copy on spark
  `~/tmp/design/popups.py`) prints outer rounding, inner rounding and room of each menu, dropdown, tooltip, dialog, toast and card, OFF where outer isn't
  inner + room; "corner" is an item in the corner (a real fault), "side" one along an edge. `swh` runs it on all ten groups -> `swh/heights-popups-<group>.txt`
  (from the app BEFORE the two commits: what they fix still shows). On the old pictures (hd7): 16 of 73 surfaces off.
  Fixed on the switch, not yet seen in a picture: a dialog's "Final" (md, 32), side panels' headers (48, 8 px room), the Tab manager's keys and search,
  messages (40 high, corner 12, a 28 px box round the x), dialogs' x (32, 8 px room; it was 28 in 12), a dialog's foot (16 all round), edge strips (12, was 16).
  Next: read the popups lists, fix the rest, build the app again (`swapp.sh`), run it once more and send the lead the full list and pictures.
- App of the switch for spark is BUILT (`c134734722`): spark `~/tmp/design/ringsw` (good for the pictures; the list of clickable items is
  patched into that copy on spark only). Then unit `design-swh` -> `swh.out` takes ONE slot ticket by itself: `sw.sh` (Preferences at 200 %, light and dark)
  and the heights of all ten screen groups; results come to `/root/design-scratch/swh/out/*.png` and `swh/heights-<group>.txt`. Look at the pictures, then
  paths to the lead.
- **Typed-in looks = `00fcc290b3`** (+ popups.py `13b77097a0`) (agent/design-after, parked/design-after; tag `design-after-before-rebase`): theme's 16 tests, guard and chk.sh pass
  here, NOT compiled: unit `design-da1` (ymini, ticket 97448, set aside by the lead behind skasm's b12 and bool's H) -> `da1.out`. Its copy was brought up to
  this commit at 15:59; its command has no ops: run ops `coverage::` with the next.
  The guard: 11,713 -> 4,824 -> 2,777 -> **2,129**: colour 762, size 1,050, height 145, radius 42, shadow 9, opacity 29, font 20, ring 36, dead-space 36.
  Two kinds of fall since 2,777, say so with the number: about 290 are named tokens (31 new colours in `role::*`: border.pane-active, surface.info, text.refused
  ...; `size.border-strong` = `strong_line()`; `glyph_step(own)`, `dot(own)`, `text_step` from 17 up is the heading), about 360 are widths and line heights
  that stay typed but grow with the theme's text (`text_width(own)`, `text_line(own)`: the same px in the shipped themes).
  Changes the new look slightly: signs of 9, 11, 13, 15 are 10, 12, 14, 16; titles of 19 to 24 are 18. Needs pictures and its own Classic compare.
  After da1: UPDATE_DOCS for docs/THEMES.md once it meets design-switch.
  Tools: `guard2/list.sh <tree>` writes every counted place to `guard2/list.txt`, `guard2/s.py KIND REGEX [n]` shows them, `newroles.py` + `addroles.py` add
  colours, `roleize.py`, `lens.py <tree> [--go]` convert. All leave look's crates and files out.
- **`tools/ui-parity/heights.py <folder>`** (lead 15:45, item 2) lists clickable items that aren't 20, 28, 32, 40 or 48 high, with the code line that makes them;
  debug builds write them into the `.shapes` files (`Window::pressed_items`, vendor/gpui-pre). Not run yet. By hand on spark: `~/bin/slot bash
  ~/tmp/design/heights.sh <group>` (groups in `~/tmp/design/heights.txt`, 14 scenes each, five apps, meant to stay under a minute).
- **Rows against the five sizes (lead 14:59, item 2): fixed in the code, still to be MEASURED in the running app** (`debug_bounds` or shapes.py). All 65 clickable
  boxes at an odd typed height were read (`offbox.py`; `offstep.py` lists every height): most get a step from a component. 29 places didn't and now do: read-only
  lines of 21/22 on xs, check rows, small buttons, rename fields and chips of 21 to 26 on sm, rows of 38 on lg. Left on purpose: values on the canvas (22, 27),
  sheet and folder tabs (27), headers and bars (37, 41 to 58), look's section panel, the "CLEAR" of a list's header (feature_dialog 4660, 24).
- Left in the guard outside look's crates: canvases, positions, `ui_script.rs`, os_menu.rs and ui.rs (about 50 together), colours used 1 to 3 times. In look's
  crates about 600: feature-studio, history, release, preferences, start (history's `LANES` want keys).
- Space: `agents/design-ui` on ymini2 deleted (lead). On ymini its target is 60 GB: clear it after 97448 if the next run doesn't need it.

## LOOK SWITCH (lead 12:43; branch `agent/design-switch`, worktree design-switch, on `design-screens-land`): the plan
**State 13:15: written with its tests, NOT compiled** (`5ee16d56e8`, three commits on `design-screens-land`, parked/design-switch; chk.sh passes). Clippy of theme, scene, app-core, ops, preferences-ui, start-ui
and app is third in ymini2's queue: unit `design-sw1` -> `/root/design-scratch/sw1.out`; it checks this newest state (its copy there was brought up to date by hand). `cxs.sh <host> <log> '<cmd>'` runs the worktree itself: don't edit while it syncs.
New since 13:00: `preferences-ui/src/theming_tests.rs` (4 tests, each in a process of its own through `ui-test-support` `run_alone`: every window at once and kept, what an agent saves, NOSHAPE_THEME wins, a file of one's own live
with a mistake and gone), the first *installed* font of a theme counts (app-core `installed_first`, `know_fonts`), an open drawing's marks follow the look (drawing-ui: add it to clippy and tests), `look` in ops/src/examples.rs.
Next: read sw1.out and fix; tests of theme, scene, app-core, ops, preferences-ui, start-ui, drawing-ui, app; `UPDATE_DOCS=1 cargo test -p noshape-ops --test all coverage::` (copy docs/AGENT_API.md back). ops' own test of `look`/`mode` is tests/prefs.rs (needs
a process of its own; e2e.rs shares one). Then `swapp.sh` (app -> spark `ringsw`) and spark `~/tmp/design/sw.sh` through `~/bin/slot`: Preferences page at 200 % after New / Dark are chosen on it, and one open document through Classic, New, dark with a
menu, an own theme, the same saved again, one with a mistake, Classic again (compared with the first) -> `~/tmp/design/sw/out/*.png`; look, then paths to the lead. The live prefs scenarios too (the page is longer). When the screens are on main: rebase onto it
(conflict in theme/src/tokens.rs with look's new tokens: they need words, then UPDATE_DOCS for docs/THEMES.md). Into the 05:00 cut only if fully green by 23:00; the screens don't wait for it.
Known: a mistake in an own theme is said in the bell and in red on the page, no bubble in the other windows yet; Mac window buttons keep their place until a window is opened anew (step 3).
1. `preferences.json` gets `look` ("classic" when absent, "new", or an own theme's file name) and `mode` ("light", "dark", "system"; absent: the old `darkMode` counts).
2. `crates/theme/src/own.rs`: reads `<config>/themes/*.toml`; each theme with its name, mode, or every fault as file, line, key, words. `extends` must lead to light or dark; numbers have limits, so none can crash.
3. app-core `theme.rs`: one `show(look, mode)` installs any theme; `new_look()`, icons (cache per look) and the light part of a drawing follow the theme installed, not NOSHAPE_THEME, which still wins.
4. preferences-ui: one `apply` for the page, the account menu and the agent API: palette, component library, icons, 3D scenes, every window. The mode "system" follows the window's appearance while open.
5. Preferences > Theming: Look (New, Classic, own themes by name, a broken one with its first fault), then Light / Dark / Same as system, then Save theme as today; a link opens the themes folder with an example in it.
6. While an own theme shows, its files are looked at twice a second off the UI thread: saved -> shown at once; a mistake -> the last good look stays and a message says which key.
7. Tokens list themselves: `tokens!` keeps each `///` line, so key, kind, value and what it does come from one place; `docs/THEMES.md` is generated (UPDATE_DOCS=1), a test fails when it is old or a key has no words.
8. `ui_preferences` gets `look` and `mode` and says which themes there are and what is wrong with one; e2e test, coverage.rs, AGENT_API.md.
9. Tests: env wins, choice is kept, switch in open windows (3D view, drawing, a menu) without a restart, wrong files, live saving, doc whole. Classic unchanged except the new rows on that page.
10. Pictures of the page and of one document in Classic, New and an own theme; land after the screens. Live has no "as the system" choice (Light and Dark only); I add it because the lead asked for it.

**Done 12:50 (first commit, `parked/design-switch`)**: steps 2 and 7. `crates/theme/src/own.rs` (`own(folder, id)`, `own_themes(folder)`, `EXAMPLE`), `parse_own` and limits in parse.rs, `listed.rs` (key, kind,
words), `page.rs` -> `docs/THEMES.md` (every key, light and dark value), words beside about 170 tokens. Tested alone on this machine, 20 of 20 (`/root/design-scratch/tw/crates/theme`, a tiny project with
links to the worktree: `CARGO_TARGET_DIR=/root/design-scratch/tw/target cargo test --offline`). No clippy yet, nothing else of the plan is built.
- ui/title_bar.rs `window_options`: the Mac's window buttons get their place when a window is made; an open window keeps the old place after a switch (vendor/gpui-pre-macos has no way to change it yet).
**Missing in crates/theme**: a font family that isn't installed isn't reported; `motion.*` and `font.line.tight` are read by nothing; the typed-in
sizes and colours of the old-look list don't follow a theme until `design-after` is in. Colours, rounding, sizes, shadows and font sizes are all reachable.

## SCREENS: state 12:24 UTC (wins over what follows; at 12:50 mc8 is clean and apps8 has BUILT both apps, the rest still waits)

Order (lead 11:51, 12:16): the screens go into tomorrow's 05:00 cut: **queued to land tonight by 23:00**. The Macs take only qa's checks until about 14:20, spark until about 14:00; then the runs below start by themselves.

- **The screens**: `468ff54d99` (`agent/design-screens` = `parked/design-screens` = `frozen`) on base `97a749f391`: what the replay checks. New since `fb5229bf35`, both with a test that hasn't run yet:
  1. a letter leaves a split tool's list and a button's list of choices open (os_menu.rs; classic_menu_tests `a_letter_leaves_the_lists_of_tools_and_choices_open`);
  2. the 1 px in Constrained surface: this branch's (`live_h` carries fractions of a pixel from row to row and was skipped once something was picked), not look's drag marks
     (feature_dialog.rs; ps_audit_feel_tests `a_pick_leaves_the_rows_below_as_high`).
- **What lands**: local branch `design-merge` = the screens merged with main `23e66b7dfa` (look's pieces taken in history_panel.rs; my `name_chip` is now `taken_chip`). `stack.sh origin/main design-merge`
  made six commits on main, `design-screens-land` = `61428ca35a`, SAME TREE, pushed as `parked/design-screens-land`; syntax and guard pass. `frozenm/design-ui` is that tree. Before the land: `git fetch`,
  check out `design-merge`, merge `agent/design-screens` (if it got fixes) and `origin/main`, look for `pub fn` names that exist twice, stack.sh again, `touch -c`, chk.sh, cv/table.py, land.sh with vibe2; no need to ask.
  table.py names 15 DIFFERS: 4 known, 11 `view3d.tile.*` that main itself changed (classic-dark.toml).
- **Waiting (systemd units, don't start twice)**: on the Macs `design-mt8`, `design-mc8` (small: app-core, Part Studio), then `design-mfull` by itself: all tests (mtm.out, ymini) and clippy (mcm.out, ymini2) of
  12 crates; the Macs' folder `design-ui` already holds the merged tree, so all four check what lands. **Don't sync another tree there before they end.** On spark `design-apps8`: `97a749f391` -> `~/tmp/design/cbase8`,
  `468ff54d99` -> `ring8` ("BUILT" in cbase8.log, ring8.log); `design-cmp6`: second replay half, old apps, says only what else to look at (r2.out); `design-walk`: 283 scenes (walk.out).
- **Then**: read r2.out; copy spark's pxcmp4.sh with `A=~/tmp/design/cbase8 B=~/tmp/design/ring8` and replay once: every scene that differed or didn't finish in r1.out and r2.out (with
  cl-tool-menu-keys, cl-tool-menus, cs62-tolerance; cfg29-sml-variable-per-row alone, it hit the 90 s limit), light and dark, 3 apps, at most 40 minutes a job. Clean: land as above, then tell look that
  `pane_switch` and `take_out` are on main. r1.out's other differences are no fault: carets (1x16), one pixel in insert-dxf, sketch-text-bold-italic 04, 06, 33 (the view still turning).
- **`agent/design-after` = `bd20129841`** (`parked/design-after`, checked out in design-ui), now on `design-screens-land`, so look's pieces are there. **Not compiled**: only syntax and guard pass. In it: Material, Change line
  style, the last push buttons, eyes of assembly rows, reflection's image, small list arrows in drawings, 50 rows' and small buttons' fills, 17 drawing toggles, the "N changes" notes, Drawing properties'
  tabs and fields; new today: error fills and lines, sheets, table lines, column edges, the feature filter's clear cross, the mirror's strategy button, the pick lists of "Origin of new Part Studio" and
  "Driving mate selector", Create Drawing's close. Helpers in ui/src/lib.rs: `pointed`, `button_pointed`, `switched`, `related`, `wrong`, `wrong_line`, `keyed`, `column_grip`, `veil` (all take Classic's own colour;
  test `typed_colours_stay_in_classic_and_follow_the_theme_elsewhere`). Needs: Mac clippy and tests of ui, app-core, app, drawing-ui, assembly-ui, part-studio-ui, variable-studio-ui, a build, its own Classic
  compare (material-*, *linestyle*, drw-drawing-properties-panel, section, crop, note, pattern menu, custom table, feature filter, config panel, variable studio), pictures at 200 %.
- **Old look still left**: no more known by reading; what typed.py still lists is on the drawing's paper, in the 3D view, a drop mark or not mine. To look at in pictures: Mirror strategy's table, Material's values
  (each underlined), the guide lines of folders. The rest comes from the walk: copy `~/tmp/design/walk/{light,dark}` to /root/design-scratch/walk, `oldcol.py walk 100`, shapes.py.
  Not mine: Feature Studio, Preferences, Release, empty states, start screen, isolate_ui.rs.

## STATE 2026-12-26 08:50 UTC (what the part above doesn't change still holds)
- **First land (sizes) is on main** as `807c3eb22c`; look knows. vibe2's copies (design-theme, design-ui) are deleted, `park.sh` no longer writes there.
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
