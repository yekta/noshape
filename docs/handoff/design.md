# design: current state (2026-12-24 17:04 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md. At most ~40 lines per call; end the turn at
180k tokens, unasked. Worktrees: noshape-wt/design-ui (agent/design-corners, the next stack), design-handoff
(agent/classic-land), design-theme (detached, only for this file). Scratch: /root/design-scratch. spark's ~/agents was deleted by mistake at 08:32
(first builds are full); ~/tmp/design is still there; data to keep goes to ~/keep/design.

## FIRST NOW (17:45): Classic on its way to main, before 22:30 for the 05:00 release

`ae5faece97` (branch agent/classic-land, worktree design-handoff, 25 commits): the Classic fix with corners, on main `7d98bf7cf3`. Its first landing
(`007f95e6d0`) FAILED at 17:19 on a conflict with look's change in `crates/ui/src/lib.rs`. Resolved (both names kept), look's new `form.foot.knob-off` is in
Classic's table, guard 2 passed. **Not on main.** Unit ck3d checks it on ymini (clippy, theme and ui tests); unit land7 then runs land.sh once if green.

The 48 pictures of `2cf9de085e`, all explained (qa's list by place: /root/qa-scratch/suites/oldlook/2cf9de08-where.txt):
- 34 of the 48 are drawing takes: #009400 drawn as #009500. Mended, one token each.
- `doc-tab-manager-type-filter` and part of `ver-filter-types`: the icon buttons outside the toolbar had 5 px corners, ours 3. Mended: `page_icon_button`,
  `[tool] page-radius`; pressed they take the fill of a running tool, as before.
- `ver-restore-keep-cards.dark` 08.png: the disabled Restore's text is paler in ours. By the code not a difference a user sees: the picture tool turns dark
  on (`ui_script.rs` apply_view) after the app filled the kit's theme, so v0.4.111 drew the light theme's #666 there, and the app itself #ccc as ours.
  Read in the code, not tried in a real dark app. It stays in every compare of this take.
- `ver-filter-types`: the rest is the clock (…32 AM / …33 AM). Help's system check and the profile's total: expected.
- `sketch-tool-insert-image`: "Noshape images" is expected; in dark (04, 06, 08) also the open sketch's name in the 3D view, #90cef1 instead of #def1fb.
  Mended in classic-dark.toml. Classic's table held the wrong value: a role that replaces a mapped `rgb(…)` needs the mapped colour in dark.

| Unit | Host | What | Log |
|---|---|---|---|
| ck3d, land7 | ymini, here | the Classic branch: check, then land.sh once, else NOT LANDED and why | ck3.log, land1.out |
| c29app | spark | builds the app of `730523acfb` into design-handoff's target there (waits for other builds) | c28app.log |
| c27own | spark, queued | was the compare of `f8602829c2`; I made its ticket serve the new commit: its list is now 9 takes (fix9.list), its app is that same target file | /root/qa-scratch/suites/oldlook/**f8602829-classic.txt (the name is wrong: it holds `730523acfb`)** |
| survey | spark, queued | 43 scenes, light and dark, app of `2cf9de085e` | survey2.log; pictures to svl/ and svd/ |

1. Read land1.out, then `NOSHAPE_LAND_QUEUE_HOST=vibe2 land.sh --status` once 2 minutes after QUEUED (a conflict shows at once) and again after an hour. Failed: rebase,
   `cv/table.py`, guard, ck3d and land7 again: `systemd-run … ck2.sh`, then `ck3wait.sh` (it waits for a unit named design-ck3d and writes ck3.out).
2. c27own: it only counts if c28app ended with BUILT before the compare began (compare the app file's time on spark with host.log's). Otherwise run the 9 takes
   again with the new app. Expected left over: `ver-filter-types` (clock) and `ver-restore-keep-cards.dark` 08. The app is newer than v0.4.111 by all of
   main, so another agent's change can show too.
   The fix of the sketch's name was copied into both waiting trees (ymini, spark) after their runs were queued and before they built: check that the app
   has it (sketch-tool-insert-image dark 04 without the name's difference).
   17:01: the rebase was clean for git but didn't compile: look's new `ui/src/page.rs` has `page_button`, `page_tab` and `page_head` too. Mine (pane.rs) are now
   `pane_button`, `pane_tab`, `pane_head`: after rebasing design-corners run `/root/design-scratch/rename3.sh <tree>`, then clippy before anything else.
3. The three corners commits are rebased onto `007f95e6d0`: agent/design-corners, `8e41f44a6b`, `parked/design-corners`; `[form.foot]` is left to look's
   `553b7e9e68`; guard 2 and table.py clean, clippy and the tests of the 11 crates passed on ymini at 17:29. To do: rebase again after the Classic branch is on main, then their own compare
   (`/root/qa-scratch/bin/classic27.sh <HEAD>`), then land.
   - `53fd331a89`: tolerance rows, `page_swatch`, small boxes, `.joined()` on 45 groups (only hit areas change in Classic). `rgb_hex` was `hex`.
   - `d2c4eef12d`: preview slider in dark (`[form.foot]` in dark.toml), related rows in a faint blue without a line, measured values with room
     (`corner_values`, `corner_values_alone`), Print setup's buttons.
   - `6fbf55cfd4`: `page_primary`, `page_danger`, `page_second`, `page_option`, `primary_at_rest`, `page_accept_box`, `page_cancel_box`, `on_accent`; the kit's
     main button takes `[action]` (app/src/main.rs; Classic's values are the same #1651b0). Used in the release, properties, reference, import, numbering
     and toolbar dialogs, version bar, Feature Studio's Commit, update card. Ticks are `check_ink`, now `text.on-accent` (dark on the light blue of
     dark). Test: `a_screens_own_buttons_take_the_look`. Guard 2 passed.
4. Pictures looked at so far, look's, in /root/lead-scratch/design/: show-extrude in light and dark; show-part, show-menu and show-prefs-dialog only in light;
   show-rows and show-prefs only in dark. Not looked at: the other themes of those, and show-prefs-keys. All are older than the fixes of point 3. When the survey ends: look at each picture, fix, copy the good ones as
   show-<screen>-light/dark.png and tell the lead the names.
   look lands `[form.foot]` in dark.toml (the preview slider) and `os::dimmed(button, off)`: when rebasing `d2c4eef12d` take look's section and drop mine;
   then put `os::dimmed` where ~10 dialogs of mine still dim their main button with `opacity(0.4)`. Preferences in the new look is on main.
5. Tell look: preferences-ui's own ticks (mouse_prefs 86, units_prefs 323, preferences_window 593) take `noshape_ui::check_ink`, its blue main buttons
   (`rgb_static(0x1651b0)` in drawing, mouse, units and material prefs) `page_primary`; a new Classic role needs a row in classic.txt.
6. spark: ~/tmp/design/app is a hard link to qa's main2cf9de08; ~/tmp/design/tree is a copy of the scripts. Delete both by name when the survey is done.

## FIRST: CLASSIC-LOOK-1224, on main (the rule and what was wrong)

- Branch `agent/classic-land` (worktree design-handoff, `parked/classic-land`), on its way to main, see FIRST NOW.
- The rule in code: `crates/theme/src/classic.txt` (role, light, dark) against every colour of both Classic themes
  (`tests::classic_draws_v0_4_111s_colours`); a new role needs a row, by `/root/design-scratch/cv/table.py <tree>`, which also says what differs from
  c41700a5's own theme files. `cv/pairs.py <tree>`: roles whose light/dark pair v0.4.111's source never drew; look at each new one before writing
  the table. The table can't see a screen that takes the wrong role: those places are in `crates/ui/src/classic_tests.rs`, and in qa's pictures.
- Causes, each fixed: main button (was a fixed #1651b0 in dark) and its disabled fill (15 % see-through, not mixed with the panel); error outlines of the
  feature dialog (`[form] error`, #bd3039 in dark); release dialog's frame (`[modal] form-line`); swatches (mapped in Classic dark, true colours in
  the new look); an icon button that is on (hover as the others'); the Repair button of the right strip (`strip_close`); a dialog's checkbox
  (`modal_toggle`) and an opening tooltip's title (`tip_title`), both 1 px.
- The drawing dialogs' green ✓: #009500 is `drawing_accept`, #009400 `drawing_apply` (tables, sheets, line style, datum, crop).
- Not differences: clock times, free memory, the temp folder's name, the profile's ms, "Noshape images" (renamed on purpose).
- design-corners comes behind it and touches the same files: rebase, run `table.py` and look at each new row before committing the table, and keep
  its new `check_*`, `tip_*` and `page_*` helpers from bringing the differences back.

## What the corners commits hold (landing with the Classic fix)

- 14:26: `QuantityInput` is a filled box in the new look (it was underlined in every assembly dialog: `hover_line(now, own)`, `fields_underlined()`),
  its box 1 px inside its 26 px row; mate dialog (small tools round, axis dropdown filled, picked rows as `list_item` in `os::query_row`), the merge
  dialog's three cards as `page_tiles`/`page_tile`, `page_frame` for lists and tables a dialog frames itself (start page's trash and move lists, material
  table, Select other, interferences, visibility, inspection, shortcut legend), `head_fill(own)` under table column names, `rule()` on 117 more table and
  pane lines (`lines.py [--fix] <crate>`), section dialog's popup buttons, compare's value boxes.
- 13:25 to 14:13: `page_track`/`page_knob`, `page_banner`, `page_switch`, Insert's sort buttons, the release dialog's bands, Rho and Bézier boxes.
- Check in pictures: number fields in assembly dialogs (height, focus ring, error), the merge cards' gap, table heads without a grey band, the banners over
  the toolbar, Rho's grip row, isolate's legend track (unchanged).
- **look has these screens now (17:15): Isolate, command palette, section and analysis panels, feature-studio-ui, history-ui, release-ui.** Drawings and the assembly
  stay mine (lead). Don't edit look's files. look builds on parked/design-corners and follows its pushes; a shared piece look needs in crates/ui is mine to add.
- design-screens (branch agent/design-screens, worktree design-ui, on top of design-corners, `9254be0013`; clippy, theme and ui tests passed 17:44; not seen in pictures): `drag_pill` (every ghost that follows the pointer),
  `tab_ghost`, `page_flyout` (print setup), three old ✕ as `page_cancel_box`. Lands after design-corners, with its own compare. GD&T, swatches and key chips
  were done already. `dead.py` counted groups that were joined; corrected, its 45 places are containers and wrappers: no dead gaps are left to do.
- Next: `os::dimmed` for the dialogs' main buttons at opacity 0.4 (doc_dialogs 66 and 123, agent_setup 332, import_dialog 315, workspace_protection 134,
  start_window 2860) once look's commit is on main; then the survey's pictures.

## Added 12-24 12:20: two commits of design-corners

On `parked/design-corners` (worktree design-ui), after the four commits named below:
- `[bridge-hex]` in light.toml: 126 more typed-in colours (addhex.py; unmapped.py lists what is left). #000000 is left out on purpose: `rgba()` shadows go through
  the table too. #d0dbe5 is now `border.subtle` (was `surface.tooltip`).
- lib.rs: `rule(own)` lines and table grids, `chosen(own)` chosen rows, `ink(own)` black text. pane.rs: `page_notice`, `key_chip`, `page_head`, `page_foot`.
  All give back what they got in Classic; `input_box`, `page_button`, `page_menu`, `page_card` laid over about 160 more frames in every studio.
- `FontWeight::BOLD` is `noshape_ui::bold()` (202 places; Classic 700, new look 600). Assembly: explode rows, rollback line, standard content.
- **Check when it compiles**: `let grid/border/line` are now `Hsla` (were `Rgba`); config_panel.rs `input_cell_filled`; unused `FontWeight` imports; `input_box` on `Button`s.
- **Check in pictures**: split buttons without an inner line, the Insert group of standard content, table heads and pane feet without a grey band, explode's
  active row (its blue left border follows the round corner), search buttons joined to a field, coloured notes without outline.
- Scripts: `boxes2.py <crate>` frames without a shared look, `under.py` underlined fields without one, `lay.py` / `laybg.py` / `layb.py` lay a function over the
  frame on a line (`<fn> <file> <line>…` on stdin), `chains.py side|box`.
- Next in code: assembly's flyout, mate HUD, mate dialog, tool search, BOM's selected cells; then hand-drawn checkboxes (size 11 to 14), drawing's palette and
  tolerance slots, the frames boxes2.py still lists.
- ymini2 has one waiting run (clippy, then tests; `mac2.sh`, log cxcheck.log); push.sh brought it these files. The lead's names for the first pictures:
  `/root/lead-scratch/design/show-gap-*.png` (feature list hovered next to selected, gallery sheet) and `show-docs-*.png` (Documents), light and dark, whole window.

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

## design-corners (branch agent/design-corners in noshape-wt/design-ui, parked/design-corners, `1a8dd59d0a`): the next stack

Four commits on main `4ad31cc11d`. Compiled so far: clippy of the app, assembly-ui and gallery, before the last rebase; tests never ran. Guard passes.
Next: read cxcheck.log (the queued run is this line):
`cx.sh ymini2 cxcheck "cargo clippy --keep-going -p noshape -p noshape-assembly-ui -p noshape-gallery --all-targets && cargo test --no-fail-fast -p …"`
(theme, ui, app-core, start-, assembly-, drawing-, variable-studio-, feature-studio-, history-, release-, part-studio-ui), refs, Classic compare, land.
The newest commit: `page_menu`, `page_card`, `page_dialog`, `page_modal` in crates/ui/src/pane.rs, laid over 51 boxes that type their own shadow (boxes.py
holds the list; Classic: no change). To look at in the pictures: square header fills at round corners, lists whose lines touch the edge. After it: the
hand-drawn panes by `hand.py <crate>` (assembly: render_insert_other, render_standard_content, render_bom_panel, render_np_pane, render_explode_panel).
The first three:
1. ~430 typed corners: 2, 3 and 4 px are Classic's radius tokens small, control and popup, so they take the token; other corners of control-sized
   things go through `noshape_ui::corner(own)`, at least `[radius] least` (Classic 0, light 8). Script corn.py; what it left typed (small swatches,
   marks): corn-left.txt. preferences-ui is left out (look's).
2. crates/ui/src/pane.rs, laid over a screen's own chain, nothing in Classic: `page_tabs` on the row and `page_tab(d, on)` on the tab (33 blue
   underlined strips became the dialogs' pills), `page_toggle(d, on)` (4 filter toggles).
3. `page_button` (66 grey outlined buttons are filled; an outline with a colour stays). Scripts tabs.py, pbtn.py; btns.py lists what is left (long).
After it lands: the survey pictures (survey.sh, 43 scenes) to see what still looks old; then the hand-drawn panes, pane header lines, table cells.

## design-next: the lead's five points of 08:45, what they hold (tests green, NO PICTURES looked at yet)

1. Dialog rows: a switch, a name over a field and the header start and end at the card's padding (330 to 594), no inset of their own.
2. toolbar_card is as wide as its place (the sketch's ended after the search field).
3. The assembly strip's 16 px gap was the place of Onshape's Simulation button, not a group: closed in the new look.
4. Plane names in the app's font: already on main from look (0ecae8e6eb).
5. Documents page: `os_ui::page_icon` draws look's flat icons by name (page-owned, page-recent, page-folder, page-label, page-trash ...; the list went to
   look at 08:40) and today's glyph where a file is missing. Labels' row on the others' grid, its arrow after the name; Details without
   lines, off the window's edge, a placeholder where the preview is empty; documents without a picture get the same calm box.
   Dark and the cards with real pictures are still to be looked at.
- Also: every filled arrow (GLYPH_CARET, ui-caret-*) is the one chevron in the new look; the sketch dialog's diagnostics button has no frame.
- Next: read nxcheck.log, fix, touch -c, tests on ymini in short runs (theme and ui; app-core and start-ui; part-studio-ui; assembly-ui),
  refs-land2.py and guard2/runnx.sh; after 12:30 on spark the app build, a Classic compare of three scenes against design-ui, the pictures; then land.

## Fades: settled

On hover of a tool, the rail and the strip the fill is complete in the first changed frame. The later changes are the tooltip's shadow at the
picture's edge (at most 5 levels). open-dialog is the row's pressed look, then the dialog. Nothing to remove.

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
