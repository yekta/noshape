# design: current state (2026-12-24 02:48 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md; the lead's reviews:
/root/lead-scratch/design/review-design-1.md and -2.md. Print at most ~40 lines per call; end the turn at 180k tokens, unasked.
Worktrees: noshape-wt/design-handoff (detached at land 2, run land.sh for it there), design-ui (branch agent/design-ui, pushed as
parked/design-ui), design-theme (detached, only for this file). Scratch: /root/design-scratch.

## Land 1 is on main (f3f939f9); look has been told

## Land 2: `99eb38f2` (parked/design-land2 holds an older copy), queued 04:01 from design-handoff, being checked at 04:14

- The first try (`b780cb04`) failed at 03:29: theme test `every_mistake_is_reported`, broken by my ring fix (a reference to `border.focus`; now the
  colour itself). Tests of theme and ui pass since. After any theme file change run `cargo test -p noshape-theme -p noshape-ui` before land.sh.
- Classic against main on spark: extrude-symmetric, fillet-asymmetric-toggle, sketch-key-m, light and dark: 18 same, 0 different.
- **view-cube-iso 01, 03 and measure-two-faces 05 are noise**: a build differs from itself there.

## design-ui: `1b9f2e7e32` (parked/design-ui), on land 2's `764537a607`: when land 2 is on main, `git rebase --onto origin/main 764537a607 agent/design-ui`

- Clippy of all 14 app crates clean and all their tests 2319 passed, 0 failed (ymini2) on `62ae1b681f`; since then theme values only, tests of ui and theme
  pass on `1b9f2e7e32`.
- Full Classic compare against land 2 (spark ~/tmp/design/uicmp.log, 02:45): 122 same, 20 different. Six are the noise above (and 2 px of an
  edge in measure-two-faces.light 02). appearance-part-mixer-tab.dark 02 03 is the swatch, fixed for every theme (agreed). The other 12 were
  the assembly's "show as list" button, 12 px too far left: `[search] beside` is 24 in Classic now.
  - uire.sh is queued on spark (uire.log, "ui recheck done"): the assembly's two scenes and the three small ones against noshape-old2.
    When it says "different 0": rebase on main once land 2 is there, touch -c, run the tests of theme and ui, land.sh from design-ui.
- Then tell look (the empty and loading states, stacked on `d973508424`): the new hash, `git rebase --onto <new> d973508424`; and
  `[icon] secondary-line` is on main. I stay out of look's files: ui/src/empty.rs, progress.rs, display_cache.rs, pending.rs, thickness.rs,
  notifications, the empty and loading branches of start_window.rs and of the panels.
- **Pictures** are done on spark, none looked at yet: ~/tmp/design/pics/light and dark (ds-extrude ds-sketch-part ds-menu ds-docs ds-hole ds-measure
  ds-appearance ds-asm). Look at them (the five points too), copy the best to /root/lead-scratch/design/, send the lead the paths, a line each.
- **Fade check**: four steps still change more than once: tool-hover (2, last at 318 ms), rail-hover (6, 402 ms), strip-hover (6, 204 ms), open-dialog (2,
  121 ms). Their frames: ~/tmp/design/fades-<step>.png. A tooltip may fade; a real transition goes (the user's rule).
- Scripts: uicmp.sh compares land 2 against main (main.patch takes l2tree back to main) and design-ui against land 2;
  where.sh <out> <scene/step>… prints the box and colours of the differing pixels.
- ~/.slot-aside on spark: tickets are set aside there on purpose and come back with their places. Don't stop and requeue.
- **After a rebase, `touch -c` the files it changed before rb.sh**: cargo reuses stale crates otherwise.
- The assembly's insert, exploded view and standard content panels: colours come through the bridge already, only the shapes (radius 3, 1 px lines)
  differ; decide from pictures.

## The lead's five points from look's window pictures (end of review-design-2.md, 21:50): all in design-ui, none seen in a picture yet

1. The slider's lit side in dark. 5. The assembly's strip and list filter. Both were done before.
2. The tab bar's folder is drawn by `document_tab`, as a tab. 4. `ui::menu_arrow`: one neutral chevron for every menu arrow in the new look.
3. The blue mark isn't "hidden": it says that the sketch isn't fully defined, as in Onshape, so it stays; in the new look it is a small grey disc
   at the icon's lower right corner (`noshape_ui::open_mark`, 8 px). Tell the lead with the pictures.

## What fills the context (measured over 21:31-21:42: 74k to 240k in 46 calls)

About 3.7k tokens per call, no single big one: two or three code listings of up to 13 kB in the same call, long thinking and scripts, and four large
picture sheets. So: at most 4 kB printed per call, one function by its name and not a range of lines, pictures compared by script with
numbers, and a crop of at most 800 px only when a number doesn't explain it. Read the size every 10 calls; at 180k stop.
Right after a compaction the context is already near 90k (22:50), so about 90k are left for work.

## Pictures (of a03c6cc285, before look's icons): fetched to /root/design-scratch/pics; not yet given to the lead

- Good: Part Studio, feature dialog, dropdown, context menu, sketch with its dimension field, hole dialog, Documents page, light and dark.
  The user's set must come from a build with look's icons: after the rebase, run buildpics.sh on spark again (ticket.sh design-ui).
- Found in them and fixed in design-ui (**not compiled when written, clip.log tells; not seen in a picture yet**): the slider's filled side in dark, the Documents
  page's menus (hard white outline), Mass and section properties (filled fields, switches, beside the list instead of over it), and nine
  other panels that open in the feature dialog's place (`form_placed`). ds-asm showed the Part Studio; its scene now starts in two-blocks.
- ds-appearance was not taken again. The "Mass" values keep lines under them.
- **Fade check run: 16 of 21 steps change once, five more often** (tool, rail and strip hover, opening a dialog, switch on). Probably tooltips
  fading in over the measured place, for the switch the flip button that appears there; not proven. fades.py now saves the frames of such
  steps (~/tmp/design/fades-<step>.png), the switch steps use Symmetric.
- Mention with the pictures: the swatch in Classic dark is fixed for every theme.

## agent/design-ui `df57814d03` (parked/design-ui), rebased onto `b7401e6c28`; what is said to be checked below was checked on `a03c6cc285`

- **New: the assembly's right strip and its list's filter field** (from look's pictures) use the Part Studio's components (`strip`, `strip_cell`;
  new `search_line`, `search_box`, `search_toggle` in crates/ui/src/form.rs, with their own pointer walk). Classic keeps its measures by
  calculation; the Classic compare must confirm it.
- **New: `noshape_ui::input_box`** on 63 hand-drawn input boxes and 9 dropdown boxes in all studios: Classic returns them untouched; the new look
  fills them and outlines them only while their line has a colour (focus, error). It was put in by script (/root/design-scratch/boxes.py): look at
  the pictures of a few dialogs. Left out: table cells, sketch and drawing in-canvas fields, datum, gdt, triad, Create drawing's name.
- Checked: clippy of all 14 app crates 0 problems (all in). Tests of ui, theme and assembly-ui 328 passed, 0 failed, but on the tree **before**
  input_box; the guard's 2 tests pass on the commit. **All app crates pass on the commit: 2282 passed,
  0 failed, 19 ignored.**

- **All 13 pointer walks pass in all four themes** (ymini2, 19:46, with theme and ui: 23 passed, 0 failed). Fixed: the tabs reach the top of their bar
  (across a container the reach is 20 px, along it 12), buttons that share a border (Classic's strip) meet in its middle. The rail's and
  the strip's dead sides were the margin outside their cards, so the rail's is now a margin and the walks leave both out.
- Clippy over all 14 app crates: no problem in our crates (ymini, 19:47).
- Tests of drawing-ui, history-ui and app: 340 passed, 0 failed, on the tree **before** the rebase and before the icon rows below.
- **Tests of all app crates on the rebased tree: 2304 passed, 0 failed, 19 ignored** (both Macs, before the state change below).
- Land it like land 2, after look's fcef60af (no conflict with it as of 19:43). No Classic compare of it has run yet: it needs one too.
- **States switch at once (user's rule, lead 19:58)**: crates/ui has no transition; the one found is the component library's checkbox tick (a
  spring, 13 checkboxes). `theme::states_at_once` (app-core, called from main.rs) sets the library's `duration_fast` and springs to zero, which
  covers its switch, tab mark, slider and field border too. The guard has a kind `animation`: allowed are only the spinner, two tooltip
  fades, the mate flyout and the document preview (5). [motion] is used by nothing yet. look read the cube and 3D view: no fades, not measured in the
  running app. Tested (crates/app/src/state_tests.rs, the guard) and clippy clean on ymini
  but for one unused import in that test, since removed.
- `[icon] secondary-line` (#a6a6ab, dark #808086, Classic as `secondary`) is in the theme for look, which reads it once this is on main; tell it then.
- Newly joined: icon and header rows in every studio (62 places). Left alone on purpose: OK / Cancel footers, forms, a document tab's inside (the ✕ would
  reach the tab's edge and close it by accident), the compare bar's links.
- Scripts: uit.sh <host>, clip.sh <host> (clippy of all), apt.sh <host> <log> <crates…>, resync.sh <host…> (only while a run waits for its slot).

- **No functional dead space (the user's rule, docs/DESIGN.md "Components")**: one place, `vendor/gpui-pre/src/joined.rs` and
  `InteractiveElement::joined()`. A joined container gives each child a cell (middle of the gap, the container's edge when at most 12 px
  away, 20 px across; a gap over 24 px is a break; children without width or height don't count). A hitbox on the child's edge reaches to the cell's edge,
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
- Left for the rule: table rows, in_context, the places dead.py still lists (mostly forms and footers).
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
