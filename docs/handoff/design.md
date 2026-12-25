# design: current state (2026-12-25 09:05 UTC)

## NOW: one build with these mends, then retake
parked/design-screens = noshape-wt/design-ui, **`62a6b59e86`** (guard green, syntax clean; not compiled yet): on top of `118a4caadd` the number boxes'
7 px side (`value_side`: sketch.rs, quantity_field.rs), the Appearance editor's colour rows, Bill of materials and Named positions at the panel's
margin with the title at the left, the Exploded views' hint card, Create Drawing's Document column.
App build of it on spark: unit `design-app` (`scrapp.out`, `scrapp.log`), started  UTC. It is only a compile check: the mends below come first,
then ONE build and ONE retake.

**The lead's points (two messages of this morning, after group 1 to 4's paths), to mend in that build; hold every group to them:**
1. Feature list: icon 1 to 2 px from its label, a hidden sketch's badge touches the text: look's shared 6 px gap, also in the assembly tree and
   the parts list. In the tree the gap counts from the warning mark ("Fastened 1"), not from the icon.
2. A selected row ("Sketch 5") and its icon stand 1 px further right than the others: selecting must not move a row's contents.
3. Search tools: text almost on the first key chip. Mended in look-narrow (4 px between chips, 8 px after the text): build on that commit.
4. Hovering Extrude 2 (ds-part): the wall's lower edge is drawn across the boss in front of it. Check our recordings: if Onshape does it, keep it;
   if not, the edge stays behind the boss; no recording: ask live2 through the relay file.
5. Mate dialog: "Mate connectors" is 26 px high with smaller text, the same box is 34 px in Extrude and Hole: one height and one text size for ALL
   selection boxes (`pick_list` in app-core's os_ui.rs `query_box_tip`, against `picks_box` in crates/ui/src/form.rs; assembly patterns too).
6. Hole: the "Ø7 THRU" callout is upside down and over the part's edge. Recordings: if Onshape does it, keep it; if not, give it to psui as a bug
   and choose a view where it reads.
7. Insert: "Inserted: 0" stands closer to the line below than to the list above: the same space as the footer's text.

Then retake: ds-part d-extrude ds-sketch-part ds-hole ds-fillet d-appearance n-named-views-add b-show-mate asm-insert-open-escape a-show-assembly
asm-bom-panel asm-named-positions-panel asm-explode-add-view asm-circular-pattern-open-escape n-doc-plus-create-drawing, light and dark (`round10.sh`).
**Send groups 1 to 3 together, once, when all are clean.** Then groups 4 and 5.

## The pictures
`/root/design-scratch/s10l` and `s10d` (74 scenes of `l10s.txt`, app of `118a4caadd`). `put.py <show>=<scene>…` copies a scene light and dark to
/root/lead-scratch/design/show-<show>-{light,dark}.png (names: to-show.md); `crops.py <out> <cols> <scale> <l,t,r,b> <dir/scene>…` sets the same area of
many side by side; `sheet.py c.png s10l 2 800 <four>`; suspects with `lc.py z.png 2 s10l <scene:l,t,r,b>…` (coordinates of the whole window).
- Looked at, light and dark: groups 1, 2, 3 (sent; the lead holds them back for the points above).
- Group 4: show-drawing-sheet and show-drawing-table clean, sent; the lead shows the table one. Create Drawing waits for the build. Still to look
  at in dark: the other drawing dialogs (drw-*, n-drw-*).
- Group 5: only one small contact picture seen (d-vs, n-config-panel-more-menu, config-variable-input-dialog-fields, n-config-list-rename-row):
  nothing wrong at that size; not judged at 200 %, not sent.
- Not judged: d-perf, d-mirror-strategy, ds-regen, n-doc-file-txt-viewer, n-hist25-branch-edit-merge, drw-view-replicate-annotations-dialog,
  drw-chooser-sort, drw-insert-view-orientation-left. `s10.txt`: 97 lines on the ground to go through.
- Three dialogs still to mend (scenes not in l10s.txt): Edge condition (drawing_edge_condition.rs, d-edge: the two value boxes at the right are square,
  uneven fill, the left one low); Reference manager (drawing_refs.rs, n-drw-ref-update-linked-document, n-asm-menu-update-linked-document: lines start
  9 px in instead of 12, the icon touches its text); Dependencies (face-rclick-show-dependencies: arrow rows are grey bands between lines).

## Checks
- `design-checks11` (ymini, `118a4caadd`): clippy 0 problems (09:00); tests of theme, ui, app-core, variable-studio, assembly / drawing / part-studio / app running. `checks11.out`.
- `design-checks10` (ymini2, an older tree): no output since 08:18. Don't start either again.
- After the mends: guard, clippy, all these tests again, for the new head.
- To land: right after look-screens (`7c55fa4864`) is on main (it wasn't at 09:01): `rebase9.sh`, guard, `cv/table.py`, clippy, tests, Classic compare
  `pcrun.sh pc1`–`pc4`, then land.sh through vibe2's queue. look-narrow lands after look-screens. Tell look when done with `~/tmp/look/bin/s3`.
- Look's part (lead 08:16: not twice): the dropdowns' one height, 6 px between icon and label, key chips, split arrows. Its open tree also touches
  config_panel, assembly_config, variable_studio, variable_insert, app-core/src/ui.rs (where `key_row` collides, keep look's).
- Scenes that show nothing of their subject: face-menu-select-other, n-face-menu-select-create-selection, d-palette, n-asm-menu-release-workflows-on.
- Tests of dialog heights in the new look may need form.foot.height 42 and `list_header`'s new gap.
- Release list of 05:00, unchanged: `f77ced11a5`, `6740c250a8`, `4940bcc201`, `603b78c6ae`.

## STATE OF 23:52

0. **Hosts** (lead 23:37, 23:43): main is open (candidate `fb6ed5490a` named). vibe2 only for the land queue until qa's verdict. spark: one job at a time through its queue
   (waiting builds and crate tests go before replays there: a long "running:" empty is normal); if it stops answering, start nothing there and tell the lead at once. My clippy and
   tests go to **ymini2** (qa's release checks first there), no longer ymini.
1. **Release list for 05:00**: unchanged: `f77ced11a5`, `6740c250a8`, `4940bcc201`, `603b78c6ae`.
2. **design-screens**: see NOW. Tests last ran on `24f13440b2` (2259 passed). `own.py [file]` lists boxes with a typed-in frame, corner or shadow and no design function: only table cells' focus frames, sheet guides and
   Classic-only branches are left.
5. **Classic compare**: `pcrun.sh pc1` (34 drawing scenes), then `pcrun.sh pc2` (33 assembly and Part Studio scenes), `pc3` and `pc4` (44 scenes of the dialogs changed since): each one slot ticket on spark, 1500 s at most, light and dark,
   my app (~/tmp/design/app) against look's (~/tmp/look/bin/s3 is exactly `5cb2a399c2`, only read it; look waits for my word that I am done with it; pcrun.sh uses it). Prints DIFF lines and a total. Not started.
6. Open from pictures: number fields, merge cards' gap, table heads, Insert group, explode's active row, menu row widths, B/I in drawing properties, tolerance dialog with two rows,
   note colours in dark, hatch dialog, drag pills, print setup, hole table's corners, the folder path; margins of the 265 to 440 px wide dialogs (Named views, Reference manager,
   Material, Where used, Mass properties: 5 px beside the rows, 12 in the header). Colours typed in on purpose or still open: `boxes2.py crates/<crate>`.
7. By hand still: `[view3d.dimension] callout`, gallery live reload and picture test.
8. look owns Isolate, command palette, section and analysis panels, feature-studio-ui, history-ui, release-ui, preferences-ui, page.rs: leave those files alone.
9. When all is done, delete by name: spark ~/tmp/design (app, tree, noshape-*, l2tree, px*), vibe2 ~/tmp/design.

A background waiter ends after 2 h at most; the unit it waits for runs on: start the waiter again, not the unit.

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
