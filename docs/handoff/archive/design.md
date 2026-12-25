# design: history (landed, 2026-12-24)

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

## Fades: settled

On hover of a tool, the rail and the strip the fill is complete in the first changed frame. The later changes are the tooltip's shadow at the
picture's edge (at most 5 levels). open-dialog is the row's pressed look, then the dialog. Nothing to remove.

