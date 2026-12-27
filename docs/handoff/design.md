# design: current state (2026-12-27 00:50 UTC)

## FIRST (12-27 01:31 UTC, wins over everything below)

- **00:50: the lead stopped `design-ty3`** (ymini2, 3 minutes in; the corners' old ruler fails every crate with a toolbar on "h 48 r 16 toolbar-card"). Don't start it again as it is, and nothing below about it waiting holds any more. **Once `b43d0d0df8` and look-after are both on main**: rebase `design-cut`, then queue the tests on ymini2 as **two tickets of at most 40 minutes each, clippy in the second** (split `ty3-host.sh`). The app build on spark and the pictures stay as they are.
- **Next cut = tag `design-cut` = `18cae1ef1a`**, 22 commits on look's `agent/look-after` = `2b3c127ceb` (which stands on the lead's corners `cf2553e847`; neither on main yet: the lead's is in its land check, look sends the landed sha). Rebased, look's and the lead's values kept. Syntax and guard pass, the theme's 21 tests pass here; **not compiled, no crate tests, pictures or Classic comparison yet**.
- **Both waiting copies hold it** (checksums compared, 00:18): ymini2 (unit `design-ty3`, ticket 38112, among those the lead set aside; `ty3.log`) and spark (unit `design-tyapp`, until about 01:50). Then unit `design-cut` takes pictures and the comparison (`cut/cut.out`).
- `ty3-host.sh` now runs `stands_on_the_scale` in all eight crates the lead named (assembly-ui and variable-studio-ui with their whole suites, part-studio-ui through `new_look`).
- **Popups sorted**: 12 (`page_popover`) for the notifications, the history filter and a Variable Studio's help (a rounded box 3 px inside it); look had done the calendar, colours, degree of freedom, sketch tolerance, Bezier degree. The rest keeps 8 (`page_card`): filter help, drawing tool help, exploding note, file card, tab preview, tab switcher (its tiles stand 10 px in).
- **Cut after that = `agent/design-typed` = `4ce3e1e5f6`** (tag `design-typed-full`), eight commits on `design-cut`: dialog feet; 159 heights and places; thin text, thick lines, faded marks; Mirror strategy's table and Material's values; then, done 12-27: sketch.rs + workspace.rs + all help marks; the whole drawing-ui; the whole assembly-ui; Select other's height. **Not compiled and no crate test yet**: only chk.sh (syntax, guard) and the theme's 21 tests, after each. Expect type errors at the first build (Rgba / Hsla, `label_style` takes an `Rgba` now, `help_mark` anything that is `Into<Hsla>`, `theme::help_dot` is gone).
  - New theme keys: `icon.help*`, `[view3d.sketch-label]`, `[shell.switcher]`, `shell.wordmark`, `shell.tab.*` (add, add-off, cell-hover, compare-off, drop, crumb-shadow), `view3d.sheet.sign*`, `[drawing]`, `[assembly]`, `state.sunken`, `picture.tab-*`. Used through `noshape_ui::role::drawing_*()`, `assembly_*()`, or `t()`.
  - Two faults of the new look fixed on the way (rows counted as 26 / 24 px, drawn 28): an exploded view's rollback bar landed on the wrong row, Select other's list was too short. Both to play in the app.
  - To look at in pictures, light and dark (New changed a little): a sketch's snap sign by the pointer (now a tile's colours), the conic slider's grip, the app's name and the + in the tab bar in dark, the Ctrl+Tab card, a selected sheet's row, drawing dialogs in dark.
  - Help marks were changed in look's files too (one word in feature_studio.rs and merge_dialog.rs, also section_dialog.rs and isolate_ui.rs): told in note-design-to-look.txt.
- To tick in TICKETS once played: NEW-LOOK-CAMERA-MENU-CUT, NEW-LOOK-DARK-DIMENSION-BUTTON, NEW-LOOK-TALL-DIALOG-OVER-TABS, LOOK-SWITCH-ROW-HOVER-STAYS.
- **Now** (needs no machine), next files on `agent/design-typed`: app-core's `os_menu.rs` (32) and `ui.rs` (27), then `part_studio/mod.rs` (27), `app/src/main.rs` (27), `behaviors.rs` (24), `file_tab_view.rs` (23), `config_panel.rs`, `feature_dialog.rs`; `app/src/ui_script.rs` (32) is no look: a named rule. drawing_palette.rs keeps 11 sizes of its small pictures' text. The lead's four files are done. Guard: 1,435 left (1,879 before), about 600 of them look's.
- The lead's corners are in the land check again as **`b43d0d0df8`** (was `cf2553e847`): `ruler.rs` has one more exception, the toolbar card around its buttons. My cut and look's `2b3c127ceb` still stand on the old one, so on ymini2 a `stands_on_the_scale` test that fails on the toolbar's card alone is this, not a fault; the rebase brings the exception.
- Waiters (restart only these when they die after 2 h, never the units): design-tyapp's dies about 02:34, design-cut's about 02:52 (both units still waiting for spark at 01:30, design-tymeas too). An error in `tyapp.out` older than its unit's end is from an earlier run.
- Order: ty3 green, look-after on main, rebase, pictures, paths to the lead, queue `design-cut` alone (the branch goes on afterwards).
- **Corner rule**: an item is never rounder than 8, however high; the outer corner is inner + room only where two rounded shapes stand 8 px or less apart. Dialogs and messages 12, feature dialogs and side panels 16.
- Scripts new (in /root/design-scratch): `f.sh <crate/src/file.rs>` lists a file's typed values after `guard2/list.sh`; `cr.py <crate>` a crate's colours; `sec.py <spec>` makes a theme section with its roles and puts it to use (specs `s_draw.py`, `s_asm.py` as examples; its "unused" may be used through `t()`); `ln.py <file> line:N=helper` swaps `px(N)`; `tt.sh` theme tests, adds new Classic rows, writes THEMES.md. A `[bridge-hex]` colour that Classic dark maps keeps that value in classic-dark.toml.

## STATE 22:56 UTC (what the part above doesn't change still holds)

- v0.4.118's candidate is cut (`1729fc2c75`), main is open. **Order**: look lands `look-after` first (now `d0ea4b27e4`, the same 16 commits on newer main) and
  tells its sha; I rebase on it, send the lead the pictures' paths, then queue without waiting for an answer.
- **Next cut = tag `design-cut` = `6a34f169e6`** (worktree design-typed, `agent/design-typed`, on `d0ea4b27e4`; the BOM conflict with psui's related rows is resolved).
  Queue exactly this commit, from a detached checkout or a branch of its own.
- **ymini2, tree before the rebase (`ty2.log`), done**: every crate's tests pass (ui 62, theme 21, app-core 139, start-ui 41, assembly-ui 333, drawing-ui 271, feature-studio-ui 35,
  part-studio-ui 1475, history-ui 20, release-ui 16, preferences-ui 12, app 70 + 7) but one: a field in Import variable was 30 px high. Clippy: only the wrong path in the
  tall dialog's test. Both are fixed in the cut (text lines inside a field's box use `text_line`, not `item_height`), not run yet.
- **Running: unit `design-ty3`** (ymini2, `ty3.log`, tree `design-cut`): tests of variable-studio-ui, assembly-ui, ui, app, part of part-studio-ui, ops `coverage::`, then clippy of all UI crates, app and ops.
- **Running: unit `design-tyapp`** (spark; its copy was brought to `design-cut` while it waited) -> `~/tmp/design/ringty`; then unit **`design-cut`** (`cut/cutrun.sh` -> `cut/cut.out`), five slot tickets:
  200 % pictures (`cut/pic/{light,dark}/<scene>`, the Hole dialog at 1280x800 in `cut/tall`), Classic against `ringop` (main `6f548acc4f`) in spark `px-cut1..3`. psui's BOM rows are newer than `ringop`: a difference there is theirs.
  A picture that differs is taken three times more before it counts.
- Then: look at the crops, pictures of what changed most, light and dark, to the lead; tick NEW-LOOK-TALL-DIALOG-OVER-TABS and NEW-LOOK-DARK-DIMENSION-BUTTON (`drw-dimension-hover-matrix` step 15).
- **For the cut after next**, on top, only chk.sh passed: `51dc24b4ef` feet of Properties, Input visibility and Propagate inputs take `modal_foot` (look at Properties inside a page too),
  `c4c6ddfd53` heights, widths and places through `text_line`, `text_width`, `spaced`. Guard SUM 1,943.
- Rail and look switch: Classic settled with the lead and qa (the 16 px in r-material is the caret). `design-railapp` is gone. History icon: a few pixels differ between panel open and closed, P3 if it is more than the panel's state.
- Next: typed-in looks, biggest file first (sketch.rs 57, workspace.rs 51, drawing_drawprops.rs 39, assembly_panels.rs 37, os_menu.rs 33); colours without a role (mostly used once), `rounded_md` & co
  (sketch.rs 6391, 6549, 8507, 8540); `app/src/ui_script.rs` (32) is no look: a named rule. Then Mirror strategy's table (`ms-row`), Material's underlined values, the folders' guide lines.
  Helpers, all after `guard2/list.sh <tree>`: `one.py <file>`, `pat.py`, `hh.py h|w from to`, `newtyped.py <old rev> <dirs>`, `scale.py <tree> [--go]`.
- Unit `design-tymeas` (spark, waiting -> `tymeas.out`, `dividers.txt`): the lines that touch a card; the list goes to the lead. It measures whatever `ringty` is when its turn comes.

## STATE 21:45 UTC (what the part above doesn't change still holds)

- **On main**: the P0 (look switch emptied the view) `32d31280b0`; the rail fix with the split buttons `6f548acc4f`; look's 17 commits (last `aedf59f97e`). The P0's test fails without the fix, passes with it (ymini);
  clippy and the app's 70 tests clean. qa checks the switch with real clicks, then the rail and the split buttons.
- **Lead's orders (21:4x)**: 1. Rail pictures at 200 %, light and dark, panel open and closed, to the lead. 2. Classic comparison: if it differs by even one pixel beyond what is in the tickets, tell the lead and qa at once;
  a fix still makes tonight if it is queued by 00:20. 3. Next cut: go on on ymini2 (one ticket, target under 5 GB); queue it only after the 05:00 candidate is picked, about 01:00.
- **Spark**: unit `design-pxop` (ticket 2219093, next after psui's a2 run) -> `pxop.out`, pictures `op2/{light,dark}/op-rail` (step 0 opens the panel, step 2 closes it), comparison `ringsw` against `ringop` in spark `~/tmp/design/px-op`.
  Its pictures use `ringrl` (main's code, unit `design-railapp`, `ringrl.log`) if that is built by then, else `ringop` (20:50, without look's lines). Then unit `design-tymeas` -> `tymeas.out`, `dividers.txt` (lines that reach
  their card's edge, in the old next-cut app `ringty`): the list goes to the lead. The 283-scene walk (old app) was dropped; start it again only with a new app.
- **Next cut = parked/design-after2** (worktree design-typed, `agent/design-typed`), on main `6f548acc4f`. In it: typed looks to roles and steps (guard SUM 2,146), lines short of their card (`line_above` / `line_below(part, own)`),
  P3 NEW-LOOK-TWO-DEAD-GAPS, four uneven corners, P2 NEW-LOOK-DARK-DIMENSION-BUTTON (`on_paper` in drawing_view.rs), P2 NEW-LOOK-TALL-DIALOG-OVER-TABS (`form_held`, `form_layer`, `form_end` in ui/src/form.rs: the 3D view reaches
  behind the tab bar, the dialog now ends above it; test `new_look_tests::a_tall_dialog_ends_above_the_tab_bar`), `tools/ui-parity/dividers.py`.
  Unit `design-ty2` (ymini2, `ty2.sh` -> `ty2.log`): clippy of the UI crates and the app, on the code before the last rebase, found only a missing module path in that new test (fixed since, not checked by clippy again); then the
  tests crate by crate. Its copy there is the tree before the rebase. To do: read it; when look's `agent/look-after` is on main rebase, taking look's `side_header`, `panel_side`, `search_row`; clippy again, ops and app tests;
  app on spark; Classic compare (material, linestyle, drawing properties, section, crop, note, pattern menu, custom table, feature filter, config, Variable Studio, Insert, mate, S toolbars, chooser, relation, heads and feet); 200 %
  pictures light and dark (Hole at 1280x800; drw-dimension-hover-matrix step 15); land; tick the tickets.
- Of the 22 uneven surfaces four were real and are fixed; look's: Documents page, FeatureScript notices' header, history's header buttons (32 at 2). The rest isn't real (what stands behind, groups without a fill).
- Still to make: worst corners before/after (before: spark `heights-before`). Old look left, to look at: Mirror strategy's table (`ms-row`), Material's values each underlined, folders' guide lines.
- P3 LOOK-SWITCH-ROW-HOVER-STAYS: later. Switch, known gaps: a mistake in an own theme shows only in the bell and in red on the page; Mac window buttons keep their place until a new window; a missing font isn't reported.
- Typed values left, most: sketch.rs 89, workspace.rs 63, select_item.rs, drawing_drawprops.rs 44, assembly_view.rs 42, assembly_panels.rs 40; `app/src/ui_script.rs` (32) is no look: a named rule. Look's crates about 600.
  Tools: `guard2/list.sh <tree>`, `guard2/s.py KIND REGEX [n]`, `newroles.py` + `addroles.py`, `roleize.py`, `lens.py <tree> [--go]`, `ours.py` (conflicts take HEAD's side).
- `cxu.sh <host> <log> '<cmd>'` runs a cargo command on worktree design-ui; `opapp.sh` / `tyapp.sh` build the apps of design-ui / design-typed on spark; `swop.sh`, `opic.sh`, `tymeas.sh` measure and picture.
  Pictures in a heights folder are offset: the window stands at (242,49) of the 1920 px screen.
- On main: screens `cd9c41bf61`, look switch `63ff2eb39a`.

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
