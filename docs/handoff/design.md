# design: current state (2026-12-27 10:40 UTC)

## State 12-27 10:40 UTC (newest)
- **The cut is queued**: `82821bdc30` (58 commits with psui's 27) since 10:16, behind psui's `cd079693` and two of skasm's. If it or psui's change fails: the lead at once, back in the queue by 14:00. ymini was green after the rebase (clippy, assembly-ui 342, app-core 139, whole app checked). When landed: tag, remove landed copies.
- **design-next** (tip `dc5e15c3ed`): the app at `e4f62b0662`+veil built and played; all 18 scenes looked at, light and dark (`/root/design-scratch/nx13`, crops with `two.py`, `runs.py`). Right: points 1-7, 10, 12, Export's locked field, camera button.
  Fixed since, NOT compiled or seen: datum's triangle black beside the sheet in dark (`drawing_view.rs`, fills unlit on a dark desk); Drawing properties (straight line at the right edge, fields 15 short of the line below, values faint); Sheet properties (Scale 32 beside 28, rows 36 apart); Adjust linestyle (edge chip 1 too high, dropdown texts at 11 instead of 12: `choice_value`); Select other's list (frame on the card's edge, square rows); the assembly's funnel and title as the Part Studio's (`search_sign`); the pattern row's text; Insert view's dimmed arrows.
  Running: unit `design-cxp` (`cxp.sh`, `cxp.log`: app -> `ringnx`, then `nx13.sh` through the slot; put it first with `~/lead/first.sh <pid>` until 15:00), `design-cxn` (clippy on spark, `cxn.log`), `design-ty5` (clippy and tests on ymini, `ty5.log`).
  Then: rsync `spark:tmp/design/nx13/`, look again at drw-datum-target-panel/03, drw-drawing-properties-panel/02, drw-sheet-properties/04, t-linestyle/04, q-chooser/06, f-select-other/03, r-asm, r-asm-pattern/01; whole windows to `/root/lead-scratch/design/next-13/`, folder to the lead. Still to see: the rollback bar in f-explode-bar (frame 42 shows only its dialog), t-bar.
- Waits for look's `TextBoxLook`: Dashes 1.00, Sheet scale, the variable table's Name start 2-3 beside the others. For look: the camera button's caret is the old triangle; Section view's plane button stands between its label and field.
- design-next merges with main without conflicts; with `agent/look-fields` seven files (config_visibility, main.rs, config_ids, input_propagation, release_dialog, pane.rs, variable_config).
- Everything after this block is older where it differs.

## State 12-27 08:21 UTC (older)

- **The cut** (worktree `design-typed`, tip `ff3733b784`): the lead has looked at all of `cut-1700` and lets it in as tested. Only the two Mac runs are left (units `design-ty4a` ymini, `design-ty4b` ymini2, logs `/root/design-scratch/ty4{a,b}.log`, both still empty: waiting for their slots). Both green: tag `design-cut`, land from that worktree, by 14:00 UTC. Nothing new goes into it.
- **design-next** (tip `0df9e90223`, NOT compiled, only `chk.sh`; ty5 on ymini waits for the cut's run, it shares its target): the lead's list `/root/lead-scratch/design/review-1227.md`, written, no pictures yet:
  1 fields (`select.left` 11, `typed_side`, `field_side`; inputs without a px of their own need look's `TextBoxLook`), 2 "Features (N)", 3 camera button, 4 pattern rows (`param_checkbox` keeps the row gap), 5 `failing_ink`, `edited_bold`, 6 constraint manager (`found_box` filled, `grid_cell`, `line_inside`), 9 Adjust linestyle (`Button::label_size` in the vendored kit, set by `choice_value` and `outlined`; `page_swatch`'s edge is border.control), 10 section side, 12 Variable Studio (toolbar's left, check mark, round side buttons).
  Open: 7 Insert view's dimmed arrows, 8 ink off the sheet in dark (`drawing_view.rs`, the overlay's ink), 13 Drawing properties (`render_drawing_props`) and Sheets as cards. 11 (Folder icon) is look's, noted there.

## 12-27 08:06 UTC: the cut (this block is newer than what follows)
- Cut = worktree `design-typed`, tip `ff3733b784` (code `e3472e34fc` + tickets ticked). Compiles, clippy clean on spark, app `ringty` is built from it. Classic compared on the scenes its fixes touch (`cut/rt2.log`): 157 same, 17 differ, all caret blinks or a neighbouring step, 0 left. NOT yet done: the Mac tests (units `design-ty4a` ymini, `design-ty4b` ymini2; tickets set aside by the lead, copies hold the tip's code), waiter `b9cexj1pj`; r-dr-tol dark 08 (taken once, ended by its time limit; spark ticket cut-pid-8, `cut/one.log`, waiter copies it to `cut/pic`).
- Pictures looked at, whole windows: `/root/lead-scratch/design/cut-1700/<screen>-{light,dark}.png` (list `cut/give.txt`); hole, mate, export, configuration, assembly-pattern, insert-part, drawing, constraint-manager, named-views, tab-manager, camera-menu, dimension-button are of the build `cc9ac2cf87`, the others of the tip. The tolerance palette is to be added when its dark picture is there.
- Then: Mac tests green, move tag `design-cut`, land.sh from `design-typed` (unit design-land0), by 14:00.
- Next cut `design-next`: rebased on `e3472e34fc`, tip `76fb48284d` (34 commits), first compile errors fixed, NOT compiled since; run ty5 on ymini once ty4 is through. `newh.py`: nothing. Scripts: `rc.sh` + `tokmerge.py` = a rebase whose conflicts are merged word by word.
- Finds for `design-next`: Adjust linestyle's select texts smaller than its field text; Name placeholder 1 pt left of the names (Variable Studio); drawing properties' bands end 12 before the panel's right side; Insert view in dark: the free field's caret dim, the locked ones' bright; Datum's Targets field has no fill; Sheet properties: Scale 30 high beside 28, its text 4 further in; Material's list cuts its last row.

## State 07:22 UTC, 12-27 (newest; where it differs from below, this holds)

- **design-cut, for 17:00, queue by 14:00.** Tag `design-cut` = `cc9ac2cf87` (all tests passed; app `ringty` on spark is this one).
  Worktree `design-typed` is two commits further, **`69abf34b3c`, never compiled**: `652b4e5250` (Section view's plane button and
  Flatten's flip button had two hovers: a debug build panicked, that's why q-section had no pictures; also cherry-picked into
  design-next), `69abf34b3c` (tabs' room at the track's ends 3 -> 2, `table_title` for the variable and assembly configuration
  tables, Material's texts at 12 and its list over the help sign, no white ring on the rail's badge in dark). New look only.
- **Classic compare** (`cc9ac2cf87` against main `6f548acc4f`): five pictures differ. Three takes of both versions are queued on spark
  (local waiter `cut/rt-run.sh`, script `~/tmp/design/retake.sh`, out `cut/rt.log`): "MATCH" = one take of each is the same to the
  pixel, so timing; "NEVER THE SAME" = real, must go. **Don't rebuild `ringty` before it has ended.**
- **Looked at, 200 %, light and dark** (`python3 -I crop.py <out> <scene>/<NN>:x0,y0,x1,y1`, in `/root/design-scratch/cut`, `T/` = tall):
  right: r-hole (tall too), r-mate, r-export, r-config, r-asm-pattern, q-insert, r-text 04, r-drawing.
  Fixed in `69abf34b3c`, picture to retake: r-material, r-vars, q-chooser, q-section.
- **Still to fix in the cut**: Adjust linestyle (`drawing_linestyle.rs`): 2 pt under the Edges box instead of 8, its dropdowns end
  10 pt before the box; dropdown texts in drawing dialogs start 5 pt in (`os_select`; `[select] left = 9`), feature dialogs 12;
  the variable table's empty Name cell is 1 px narrower than its column. Asked nobody yet: export's locked Version field is darker
  than a free one in light; thumbnails in Insert have a jagged light edge in dark (look's).
- **Not looked at**: r-dr-tol, r-cons, r-bom-props (dialog seen, right but for the dropdown texts), r-sheet-props, r-named,
  r-tab-manager, drw-drawing-properties-panel, drw-dimension-hover-matrix, view-cube-iso, tall view-cube-iso, r-text's other steps.
- **Then**: chk, compile and tests (Mac), app on spark (`cxs.sh` -> `ringty`), pictures of the changed scenes, Classic compare of the
  scenes with tabs, tables and the Material dialog once more, paths to the lead, move the tag, land.sh from design-typed. The lead
  has no paths yet. Tick the four tickets below and NEW-LOOK-TWO-DEAD-GAPS (`7aca2aa302`).
- Tell look: `config_panel.rs` has the same short line over its tables (`pane_head`; `table_title` once it is on main).
- **agent/design-typed** (worktree design-next): 34 commits on `cc9ac2cf87`. First compile on ymini failed: `grabbed` missing in
  `part_studio/section_manip.rs:664`, `veil` in `crates/ui/src/classic_tests.rs:355`, an unused `gpui_kit::px` in
  `app-core/src/quantity_field.rs:146`, an empty line after a doc comment in `drawing_props.rs:77` (`probs.py ty5.log`; more may
  follow, part-studio-ui stopped there). Fix, `all.sh`, `cm.sh`, `syncn.sh 59875e2d7b spark ymini`, run ty5 again. spark ticket
  `design-cxn` was set aside by the lead: leave it. Guard sum 207.
- `twoh.py` (run in a tree) lists elements that may get two hovers.
- **look**: release_prefs, numbering_prefs, release_add_source, revision_template, custom_props, release_thumbs are mine;
  `agent/look-fields` also changes `start_window.rs` and `behaviors.rs`: whoever lands second rebases.
- Export's title row (look's "52 instead of 48"): 48 by the code, still to be measured in r-export's picture.
- Values changed in the new look by design-typed, still to see: assembly dialogs' column, code compare, mate tooltip, drawing
  dialogs' gaps, Zoom to selection beside the dialog, feature and instance list edges, Details with labels, all Preferences pages,
  release settings, numbering's drawing, revision template while dragging, version dots, Tab manager, Print setup.

## NEWEST (12-27 05:46 UTC, wins over everything below)
- **Runs not started yet, don't start again** (units active at 05:45): `design-cxs` (spark: app of `design-cut` = `cc9ac2cf87`, then unit `design-cut` = pictures + Classic compare -> `cut/cut.out`), `design-cxn` (spark: app + clippy of the cut after next), `design-ty4c` (ymini2, rerun of my fixed menu test; `ty4c.log`). spark is held by qa's takes, then skasm.
- **Lead (05:3x)**: design-cut goes into the 17:00 release: rerun, app, pictures, Classic compare; every picture looked at at 200 %, light and dark, whole windows (rounding, dividers touching cards, cut shadows, text against its box) before the paths go to the lead; then queue it with land.sh without waiting. Meanwhile `agent/design-typed`. **At most 40 lines cut at 160 characters per command: grep, don't print files. End at 180k.**
- **`agent/design-typed` (worktree design-next) tip `19c8b9c3b6`**, spark's waiting copy synced to it. Never compiled. Guard **574** (was 874).
  `050f1526dc` Feature Studio's four files at 0 (keys in `[typing]`, `button.rest*`, `aslant_shadow`); `19c8b9c3b6` history-ui's compare_mode, history_panel, merge_dialog at 0 (section `[compare]`, struct `ComparePage`; `[version-graph]` lanes, release, badges; `OsMenuItem::badge` takes an `Rgba` now).
- **look agreed (05:4x)**: feature-studio-ui, history-ui, start-ui, preferences-ui are mine for this; it has no edits there. Leave alone: release_dialog, version_properties, config_visibility, input_propagation, config_ids, config_panel, variable_config. `look-faults` also changes ui/src/{modal,pane,start}.rs, light.toml, THEMES.md: who lands second rebases. A field without a frame gets less side room in New through the shared `Input` (look-fields).
- **Next files**: start-ui/start_window.rs (166), preferences-ui (preferences_window 43, prefs_general 18, prefs_export_rules 16, units, mouse, theming, material, drawing), start_search 10, release-ui except release_dialog (release_prefs 17, numbering_prefs 12, release_add_source 9, ...: ask look first, release-ui wasn't in the list it agreed to).
- **How**: `bash f.sh <crate/src/file.rs>` lists the values; write `k15.py` after `k13.py`/`k14.py`; `python3 -I addk.py k15.py` from the tree's root (lists all wrong counts, writes nothing then; `new` may be a pair (light, dark)); `bash all.sh` = chk, theme tests, roleck, dups, list side by side; `bash cm.sh "design: ..."` lowers the guard and commits. **Look first whether a struct's name exists already** (addk takes the first one; `CompareLook` is the 3D view's).
- To see in pictures: Feature Studio (its lists 4 px under their buttons, the snippet cell 52 wide, import list, notices), Compare (the ? 28 px, slider, code compare), history (graph, chips, badges), merge dialog.

## FIRST (12-27 04:33 UTC, wins over everything below it)
- **04:55: `design-cut` = `cc9ac2cf87`.** Half b green (ymini: 228 passed, clippy OK). Half a (ymini2): 434 passed, one test of mine failed in its own measuring (`a_menu_never_covers_the_button_that_opened_it`: `open_bounds` is taken inside the menu's 1 px line); fixed in the test only. Unit `design-ty4c` (ymini2, waiting; `ty4c.log`) runs that crate's new-look tests again: green = all tests of the cut are through. App, pictures and Classic compare still wait on spark (`design-cxs`, `design-cut`).
- **`agent/design-typed` (worktree design-next) tip `101e715b70`**, 19 commits on `design-cut`; spark's waiting copy for `design-cxn` synced, checksums same. **Never compiled.** The shas below are older.
- New there: `5b193efa60` scene (keys `view3d.highlight.{mate-pick,previewed-edge,previewed-hidden,hidden,ghost-edge}`, `view3d.edge.mesh`, `view3d.part.neutral`, `view3d.error.overlap`, `view3d.mate.{point-paper,origin*}`; `graphics_prefs::DEFAULTS`), `ad52fafe6c` the texts of DESIGN.md (menu beside its button, where a dialog stands, "Writing a screen", the guard's exceptions) and THEMES.md's guide (written in `crates/theme/src/page.rs`), `101e715b70` small leftovers (`inner_ring`, `shell.camera-open`, `part-studio.custom-line`).
- Guard: **874** left; scene 0. What is left in my crates is look's or held files, or `dead-space` rows I read one by one (file_tab_view, notifications, variable_insert, variable_config, workspace_protection, workspace, doc_dialogs, material_library_view, drawing_datum, drawing_ui): room inside one item or round plain text, no two neighbours to click; not read: tab_manager:599, variable_config:1230, drawing_linestyle, drawing_section, drawing_section_edit. The guard doesn't see colours typed as bytes (`[0x52, 0x78, 0xa8, 255]`): about 25 in asm_scene.rs and builder.rs, mostly Classic's side of `view_look::handle` / `mark`.
- look was told (note file): `view_look::hovered_line` has no caller any more there.
- Next without a build: those byte colours (with look, its `view_look`), the five unread rows.
- To see in pictures too: custom colour squares in the drawing's colour dialog (18 -> 20), revision's anchor dots, camera button while its menu is open.
- **Branch `agent/design-typed` (worktree design-next) tip is `cfee4ca6a2`**: 16 commits on `design-cut`; `design-cxn`'s waiting copy on spark synced to it, checksums same. **Never compiled**: expect type errors.
- New since `d82ac7b1f4`: `42e9b1c5a5` variable studio + main.rs (sections `[typing]`, `field.wrong-cell`), `0f89420d4c` shortcut sheet, mixer, notifications, properties, previews (`[preview]`), dates; `cfee4ca6a2` the app crate, dialogs, toolbar's editor. Helpers: `form_place_in_window()`, `cast(y, blur)`, `length::{caret_sm,md,lg, help_window…}`, `os_menu::open_under_pointer/open_over_pointer`.
- `modal_top` existed twice in crates/ui (would not have compiled): the one for a dialog's distance from the top is now `modal_from_top`. `dups.py` (scratch, in the tree) finds such pairs: run it with chk.sh and roleck.py before a build.
- Checked on the tip: chk.sh, roleck.py, dups.py, theme's 21 tests, the guard's 2, Classic's table (rows only added).
- Typed-in values left: 909 (was 1,105): app 5, app-core 64 (print_setup, viewport, isolate_ui, config_visibility, section_dialog stay or are look's), scene 23, drawing 9, part-studio 35, variable-studio 3, assembly 0; the other 770 in look's crates.
- To see in the new look's pictures (values changed, not only named): insert-variables dialog and the file flyout now stand where feature dialogs do; dialog backdrop 32 % instead of 50 %; text selection, squiggles, line numbers; JSON preview in dark; Close button of Properties; date field; history filter's line; mixer's marks; About; import ticks; shadow of the toolbar's editor.
- Rules read in the code with `/root/design-scratch/rules.py origin/main <width>` (added lines with hand-made dividers, radii above 8, own heights): radii above 8 are dialogs only; dividers and heights of my crates looked through, history/release/start/feature-studio/preferences left out (look's). To see in the pictures: `config_visibility.rs` rule header (45), `toolbar_customize.rs` head and foot (43/42), two-line tabs (46).

- **State 02:53**: nothing of the queued runs has started. My tickets on both Macs are set aside behind others (the lead's doing: leave them); on spark `design-cxs` (the cut's app) is first in the line behind skasm's job, qa's takes and `design-cxn` after it. No Mac can build the app for the pictures: they need Linux.
- **`design-cxn` (earlier) compiled state** (its waiting copy on spark synced at 03:34, checksums same): three commits on `agent/design-typed`, tip `6b18c5aa84`: menus/base widgets/Part Studio list (`e2c5ac052d`), drawing-ui's last sizes (`c25ccdfeb4`: `corner_dot`, `picture_text`, `chosen_line`, `size.border-chosen`, `glyph.anchor-dot`, `picture.part`, `drawing.search-glow` is a shadow list now), Part Studio's other files (`6b18c5aa84`: section `[part-studio]` with 29 colours, `crossed_line`, `length::drop_end`, `ui::COLUMN_GRIP` pub, 7 more `MEASURED` names, `role::border_focus`). Guard 1,154 (was 1,316). chk.sh, theme's 21 tests, guard's 2 and `roleck.py` pass; **never compiled**.
  To look at: dragging a row onto another in the dark, part numbers and states in the Parts list, a dialog's disabled tick in light, the narrowest width of a feature dialog (now 288 as it opens), Create selection beside the dialog.
- **look-after is on main** (last commit `632275a2f9`), the lead's corners too. **Next cut = tag `design-cut` = `ede95e880d`**, 22 commits, rebased on main without a conflict; chk.sh and theme's 21 tests pass. Queue exactly this commit (plus fixes).
  Not run yet: crate tests, clippy, pictures, Classic compare.
- **Worktrees**: `design-typed` stands detached on `design-cut` (leave it there while its tests run); **`design-next`** has `agent/design-typed`, the cut after next, 8 commits on `design-cut` (chk.sh, theme's tests pass; guard SUM 1,435, the cut's 2,134). `design-ui` is gone: give chk.sh the tree.
- **Tests of `design-cut`** (at most 40 minutes each, one per Mac): unit `design-ty4`, ymini2, UI crates (`ty4a.log`); unit `design-ty4b`, ymini, app-core, app, ops `coverage::`, clippy (`ty4b.log`). `ty4.sh <a|b> <host>`; `design-ty4`'s own second half does nothing any more.
- **spark, in this order, each a slot ticket**: 1. unit `design-cxs` builds **`design-cut`'s app** -> `ringty` (`cxs.log`, ends with BUILT; its copy `agents/design-typed/src` was brought to `ede95e880d`, checksums compared).
  2. unit `design-cxn` (worktree and copy `design-next`): the cut after next's app -> `~/tmp/design/ringnx`, then clippy (`cxn.log`, summary `cxn.out`). 3. unit `design-cut` (`cut/cutrun2.sh`, starts when 1 has ended): pictures and Classic compare in five tickets -> `cut/cut.out`, `cut/pic`, `cut/tall`.
  Waiters for `design-ty4`, `design-ty4b`, `design-cut`, `design-cxn` die after 2 h (about 04:20): restart only the waiter. Classic is compared with `ringop` (main `6f548acc4f`): a difference can be look's or psui's.
  Then the two fixed faults: `ssh spark '~/bin/slot bash ~/tmp/design/nxpic.sh'` plays `f-explode-bar` (five steps, bar held and dropped twice) and `f-select-other` at 200 %, light and dark -> spark `~/tmp/design/nx/{light,dark}/<scene>`.
  It needs `ringnx`. Look at them yourself, then send the lead the paths. The scenes were never played: a step may miss.
- After that on spark: `tymeas.sh` (lines that touch a card; the list goes to the lead).
- **spark's rules** (lead 02:11): its memory guard kills everything of ours below 15 GB free and holds until 35 GB were free for 60 s (`/run/noshape-hold`: wait while it is there). What ended at 02:05 counts as not run. No sudo, not even `sudo -n true`.
- **Order (lead)**: compile the cut after next before changing more files; play the two faults and send pictures; `design-cut`: tests, pictures, paths of what changed most (light, dark) to the lead, queue without waiting for an answer. Tick in TICKETS once played:
  NEW-LOOK-CAMERA-MENU-CUT, NEW-LOOK-DARK-DIMENSION-BUTTON, NEW-LOOK-TALL-DIALOG-OVER-TABS, LOOK-SWITCH-ROW-HOVER-STAYS.
- **look edits next** (not landed): release_dialog.rs, version_properties.rs, config_visibility.rs, input_propagation.rs, text layer in vendor/gpui-base. All four .rs files are changed in `design-cut` too: whoever lands second rebases; no new edits of mine there until then.
  look measured a dialog's title row at 52 px; the token `[modal] header` is 48, as DESIGN.md says: measure it in a picture of the cut and fix the row, not the doc.
- Cut after next, what is in it: dialog feet; heights and places; thin text, thick lines, faded marks; Mirror strategy's table, Material's values; sketch.rs, workspace.rs, all of drawing-ui and assembly-ui. New theme keys: `icon.help*`, `[view3d.sketch-label]`, `[shell.switcher]`,
  `shell.wordmark`, `shell.tab.*`, `view3d.sheet.sign*`, `[drawing]`, `[assembly]`, `state.sunken`, `picture.tab-*`. To look at, light and dark: the snap sign by the pointer, conic slider's grip, app's name and + in the tab bar, Ctrl+Tab card, selected sheet's row, drawing dialogs.
- Next files there: `app/src/main.rs`, `behaviors.rs`, `file_tab_view.rs`, `config_panel.rs`, `feature_dialog.rs`; `app/src/ui_script.rs` is no look: a named rule. Tools: `guard2/list.sh <tree>`, `f.sh <crate/src/file.rs>`, `cr.py`, `sec.py`, `ln.py`, `tt.sh <tree>`.
- `tt.sh <tree>` writes docs/THEMES.md through one shared folder: run it for one tree at a time and look at `git status` of both worktrees afterwards (12-27: it put the next cut's page into the cut's tree; restored).
- Corner rule: an item is never rounder than 8; the outer corner is inner + room only where two rounded shapes stand 8 px or less apart. Dialogs and messages 12, feature dialogs and side panels 16. `page_popover` 12, `page_card` 8.
- History icon: a few pixels differ between panel open and closed, P3 if it is more than the panel's state.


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
