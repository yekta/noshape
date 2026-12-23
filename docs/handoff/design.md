# design: current state (2026-12-23 19:56 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md; the lead's reviews:
/root/lead-scratch/design/review-design-1.md and -2.md. Print at most ~40 lines per call; end the turn at 180k tokens, unasked.
Worktrees: noshape-wt/design-handoff (detached at land 2, run land.sh for it there), design-ui (branch agent/design-ui, pushed as
parked/design-ui), design-theme (detached, only for this file). Scratch: /root/design-scratch.

## Land 1 is on main (f3f939f9); look has been told

## Land 2: `41379bd238` (parked/design-land2), checked out in design-handoff; not queued yet

- `7fb5d135f4` passed its tests (1534). Its Classic compare: 125 of 142 pictures different (list: spark ~/tmp/design/pxsum.txt), few causes, all
  fixed in `dd58a2e4f3` and `41379bd238` (a missing export), **not compared yet**: the named tool's room (it moved the whole toolbar 2 px), checkbox text,
  corners and hover, the brand's colour, button padding, a running tool's hover fill, the slider's ends, and the drawing editor turning dark in
  Classic dark. For that last one `noshape_ui::t()` gives the theme's light sibling inside `gpui_kit::with_light_colors`
  (`noshape_theme::set_light_part`, set by app-core's `install`).
- Taken for noise, to be confirmed by the new compare: outlines in the 3D view in measure-two-faces 02 and 05 and view-cube-iso 03 (the model still moving?).
- **Spark**: build and second compare wait for the slot (ticket 1798051886743022584.149436, task bft4boctz, log land2cmp.log). The source under
  it was synced to `41379bd238` at 19:28, before its turn. Pictures: ~/tmp/design/px2, old against `noshape-new`; for a summary point pxsum.sh at px2.
- Tests of theme, ui, app-core, part-studio-ui and drawing-ui passed on ymini at 19:38 on `41379bd238`: 1794 passed, 0 failed.
- Compare good: run land.sh from design-handoff in the background with NOSHAPE_LAND_QUEUE_HOST=vibe2.
- The pictures for the lead are in /root/design-scratch/pics (84, fetched 19:32), of the build before the rebase, these fixes and the 24 pt icons;
  **not looked at yet**, none copied to /root/lead-scratch/design/.
- Then rebase agent/design-ui: `git rebase --onto <land 2> 4d91da735f`. Expect conflicts in button.rs (`tool_button`), app-core's ui.rs (24 pt
  icons) and tokens; a sketch tool's icon (`sketch_split_tool_button`) must then take `bar_icon()` too.

## agent/design-ui's tip `57e5304e2e` (parked/design-ui), on top of land 2's older state

- On `91e4498139` (since then only joined_tests.rs changed): tests of app-core, assembly-ui, part-studio-ui and start-ui passed on ymini at 19:13: 1867 passed, 0 failed, 13 ignored.
- Clippy clean: theme, ui, app-core, part-studio-ui, drawing-ui, start-ui, app; the theme's 10 tests pass. Not run: clippy of assembly-ui and
  history-ui, tests of drawing-ui, history-ui and app.
- **Pointer walks: 10 of 13 pass in all four themes; three groups are really wrong** (log walk.log, run with `cargo test -p noshape-ui`):
  document_tabs, light and dark: nothing under the pointer along the bar's top edge; rail_buttons, light and dark: nothing along the first
  (left) side; strip_buttons, light and dark: nothing along the last side, and in both Classics two buttons overlap where they meet (at 33.5 and
  66.5 of 100 px, both take the click).
- Scripts: uit.sh <host>, apt.sh <host> <log> <crates…>.

- **No functional dead space (the user's rule, docs/DESIGN.md "Components")**: one place, `vendor/gpui-pre/src/joined.rs` and
  `InteractiveElement::joined()`. A joined container gives each child a cell (middle of the gap, the container's edge when at most 12 px
  away; a gap over 24 px is a break; children without width or height don't count). A hitbox on the child's edge reaches to the cell's edge,
  so hover, click, drag, drop and tooltip share it. What is drawn, and the containers' `gap`, stay. The cell is part of the cached views' key.
- Joined in crates/ui: menu, menu_frame, dropdown_list, segmented, toolbar, toolbar_card, rail, strip, corner_tools, tab_bar, form_tabs,
  section_header, selection_field, picks_box, list_panel. In the screens: Part Studio and sketch toolbars, undo/redo, the tab strip, the document
  bar, the feature list and the parts list, os_select's rows, the Documents page's sidebar, folder switches and Properties footer, the mate
  bar, Insert's header, the drawing's cell panel, the history header.
- Tests: `crates/ui/src/joined_tests.rs`: 13 pointer walks, along the middle and both sides of each group, all four themes (the segmented one clicks
  only, one theme). The walks along the sides are new: a group that fails there may only need a larger `edge`.
- The guard has a kind `dead-space`: plain gaps with two or more things to click, read off the indentation; numbers per crate only go
  down (its two tests pass, run alone with /root/design-scratch/guard2/run.sh; dead.py <part of a path…> lists the places). DragMoveEvent's
  bounds include the reach: check the tab strip's autoscroll tests.
- Left for the rule: table rows, in_context, the places dead.py lists (many are only rows with a button inside).
- **24 pt toolbar icons** (lead 17:57): `size.icon-tool` (24; Classic 20) replaces the unused `icon-large`; `bar_icon()` in app-core/src/ui.rs; same
  buttons, a labelled one gives the 4 px from its own room. Panel headers, rail and menus keep 20. To be seen in pictures.
- The secondary icon tone is #d1d1d1 (light) and #5e5e61 (dark); what used it as ink takes `text.faint`.
- The drawing's Measure panel (`[drawing-dialog.picks]`), and one header and name (`drawing_bar`, `drawing_title`) for the drawing's dialogs.
  Left by hand: drawing_extra.rs Rename, the custom table's picker, the choosers' ✕.

## agent/design-ui (parked/design-ui), older notes

**`e4cdcd0017` is the end of land 2** (review 2's points, menus and lists, the Documents page, `[modal]`, the fixes for Classic); on top `4d91da735f`,
the Measure panel and Mass and section properties (`[measure]`, crates/ui/src/measure.rs), goes with it if its tests are green.
Check it out detached in design-handoff and run land.sh there (design-theme's name would fold land 1), once land 1 is on main, half a and b are
green and the Classic compare is explained picture by picture.
- **Both halves are green on the rebased tip** (0734f86136, with Measure and Mass): 1549 and 746 passed, 0 failed, no problems. Since then only land 1's
  re-export in scene's palette.rs and its fix in ops' tests came in underneath. rb.sh syncs at its start: none for a host whose run still works.
- The first compare (4f2768959a, 142 pictures) had 130 different: bold button texts, checkbox outlines; fixed since, **not confirmed by a new compare
  yet**: it waits for its slot on spark (~/tmp/design, pxcmp.sh; read with pxrep.sh). Unexplained: a 768 px, very faint difference in
  drw-bom-table.light; view-cube-iso (the old app there, 7ff622169b, lacks look's view cube; build a newer old app if needed).
- hole_callout.rs keeps look's `view_look::label()`, so `[view3d.dimension] callout` is unused for now.
- `python3 /root/design-scratch/refs.py` after every edit of a theme file: it finds token names that don't exist.
**On top, not in land 2:** `3633633fed` the appearance editor and the section dialog (`[appearance]`, `[section]`; crates/ui/src/appearance.rs, section.rs):
not through clippy yet. `6553330ec4` and `340bc25746` the drawing's dialogs share one frame, header, ✓ and ✕ (`[drawing-dialog]`,
crates/ui/src/drawing.rs; 133 places by script dr.py): **not compiled yet**; clippy of
both runs on ymini since about 17:35 (`quick.sh`, quick-ymini.log): look for h_flex, pal and BoxShadow imports now unused. A few ✓ used
`pal.accept` and are now `#009500` in Classic too: check that against the compare.
Found in the dark pictures: the appearance palette's swatches were recoloured by `[bridge-hex]`, so a swatch showed another colour than it gave (in
Classic dark on main too; fixed for every theme, **say so to the lead**), and its R, G, B and A numbers are black on dark: readable now in light and
dark, left as it is in Classic dark (one more contrast shortfall for the list).
The compare's "before" app: main's 8772ae22d5, built on spark by `oldbuild.sh`, in place as `noshape-old` since 17:23, before the
compare began; so every difference left is mine.
Left on the Documents page: the panel's fields, the history filter, columns menu, advanced search, prompts, label checklist, folders caption.
The drawing's Measure panel (drawing_keys.rs) is still old.

## Pictures

- For the lead, in /root/lead-scratch/design/: part-studio-{extrude,hole}-{light,dark}.png, of 26ae8a0990, before review 2.
- Seen, of the build before the rebase (/root/design-scratch/pics): the extrude with its dropdown open (light) and the context menu (dark) are good;
  Mass there is still the old one.
- Asked for by the lead (14:37), light and dark, into /root/lead-scratch/design/, one line when they're there: the Part Studio's extrude and hole
  with look's icons, a sketch with a dimension field open (`ds-sketch`), a dropdown and a context menu open (`ds-extrude`, `ds-menu`), the
  Documents page (`ds-docs`: row picked with its panel, then the row's menu). All scenes are written; ds-sketch and ds-docs never ran.
- `pics.sh spark` (seven scenes, the rebased app built 17:16 there) waits in spark's queue since 17:17; its pictures come to
  /root/design-scratch/pics/<theme>/<scene>/. Look at them, copy the asked ones over, one line to the lead. ds-appearance needs a newer build.

## Next

Land 1, tell look, checks, compare, queue land 2, pictures for the lead, fixes from them. Then app-core's section_dialog.rs `render` (tabs: `measure_tab`, fields:
`measure_picks` fit it), the appearance editor (appearance.rs from line 772); then the assembly (assembly_panels.rs `render_insert_other`,
`render_explode_panel`, assembly_standard.rs) and the drawing (drawing_palette.rs `render_palette`, drawing_datum.rs, drawing_gdt.rs,
drawing_section.rs, drawing_keys.rs `render_measure`). `typed.py <n> <files>` ranks them.
Open: zebra stripes' ✓ keeps its own green; tolerance and array rows in the dialog; the model isn't drawn under the cards; the
gallery's live reload isn't tried and it has no picture test; a conic's Rho box. psui has part_studio/mod.rs (613 to 2336), sketch.rs,
inference.rs, ui_script.rs and viewport.rs open.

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
