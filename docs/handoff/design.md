# design: current state (2026-12-23 17:50 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md; the lead's reviews:
/root/lead-scratch/design/review-design-1.md and -2.md. Print at most ~40 lines per call; end the turn at 180k tokens, unasked.
Worktrees: noshape-wt/design-theme (land 1, branch agent/design-base), design-ui (branch agent/design-ui, pushed as
parked/design-ui, stacked on it), design-handoff (detached, only for this file). Scratch: /root/design-scratch.

## In work: no functional dead space between neighbours (the user's rule, docs/DESIGN.md "Components")

WIP on agent/design-ui, `c7fef80e0d` (parked/design-ui), **not compiled or tested yet**. It sits on top of the drawing dialogs' WIP, so
it is not in land 2 (`4d91da735f`) as it stands.
- One place: `vendor/gpui-pre/src/joined.rs` and `InteractiveElement::joined()`. A joined container gives each child a cell (middle
  of the gap, the container's edge when at most 12 px away; a gap over 24 px is a break). A hitbox on the child's edge reaches to the
  cell's edge, so hover, click, drag, drop and tooltip share it. What is drawn, and the containers' `gap`, stay.
- Joined in crates/ui: menu, menu_frame, dropdown_list, segmented, toolbar, toolbar_card, rail, strip, corner_tools, tab_bar,
  form_tabs, section_header, selection_field, picks_box. In the screens: Part Studio and sketch toolbars, undo/redo, the tab strip,
  the Documents page's sidebar and folder switches.
- Tests: `crates/ui/src/joined_tests.rs` (12 pointer walks, all four themes; the segmented one clicks only, in one theme). First run
  on ymini2: background task btmslh155, log `/root/design-scratch/ui-test.log`. It synced before the last edits to the screens.
- Left: os_select's inner list (rows with a side margin stand in a scroll container that isn't joined), table rows, feature list
  header, in_context, history panel, section dialog, assembly and drawing panels; the guard (a plain `.gap` between interactive
  neighbours); clippy and the tests of app, part-studio-ui, start-ui, app-core. DragMoveEvent's bounds now include the reach: check the
  tab strip's autoscroll tests.
- Same commit: the secondary icon tone is #d1d1d1 (light) and #5e5e61 (dark), as the lead asked at 17:51. The contrast check never
  covered it. What used it as ink (list toggle's arrow, three bridge entries) takes `text.faint` now.

## Land 1 (the theme crate): queued 17:12 as `90acf843`, in the queue's checks since 17:19, not on main at 17:40

agent/design-base `90acf843b6`: theme crate, guard, light and dark, noshape-ui, gallery. It left the queue 16:37 (conflict with look's 3D look) and
was rebased by hand: look's code stays, Classic's values come from the theme (`view_look.rs` `PlaneLook` holds theme colours; its Classic branch
reads `theme::view()`), look's new-look values are untouched; `palette::{set_current, shipped}` for ops' view_look_pictures.rs.
Green on ymini: theme + scene + app-core 790 tests, ops' notices 2; clippy of theme, scene, ops, app; the guard.
A failure in the queue is fixed in design-theme, then land.sh again (NOSHAPE_LAND_QUEUE_HOST=vibe2).
`waitland.sh` says when it's on main. Then **tell look in one line** (id from /root/lead-scratch/roster.md): it's on main; `[view3d]` in
crates/theme/themes/*.toml, `noshape_theme::current().view3d`; look may touch view_look.rs, asm_scene.rs, builder.rs and palette.rs again, runs its
Classic compare and moves its values and `ICON_ROLES` to the theme files, sending me the token names (the hole callout's text too).
Until then I leave those files alone; look has a fix for the plane block in builder.rs (planes taking a part's click) and
queues it once land 1 is on main (agreed: nothing of mine changes crates/scene). Afterwards lower the guard's counts (`LOWER_STYLE_GUARD=1`).

## agent/design-ui (parked/design-ui), rebased on land 1's `90acf843b6`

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
