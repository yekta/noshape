# design: current state (2026-12-24 10:31 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md. At most ~40 lines per call; end the turn at
180k tokens, unasked. Worktrees: noshape-wt/design-ui (landed, free), design-handoff (agent/design-next,
the stack after it), design-theme (detached, only for this file). Scratch: /root/design-scratch. spark's ~/agents was deleted by mistake at 08:32
(first builds are full); ~/tmp/design is still there; data to keep goes to ~/keep/design.

## Lands

- Land 1 and land 2 are on main (a41b4c7589).
- **design-ui is on main: `e232b38473`** (landed 09:53; queued as 377f46eb6e). Its worktree is free for the next screens.
- look's five commits (empty pages) sit on 377f46eb6e: look rebases onto main (git skips my commits there). Not told yet: look was at 302k tokens.
  design-next: `git rebase --onto origin/main 377f46eb6e agent/design-next` once the running builds are done.
- look owns `crates/preferences-ui` now (rows, buttons, "No tools added"). look draws the 23 `flat/page-*.svg` icons next and lands them alone;
  look leaves `flat/ui-caret-*` to design-next. Its empty and loading branches in start_window.rs will overlap a little with design-next.

## What runs where (lead 09:16)

Until about 12:30 spark is bool's release gate's: no build and no picture job there. Builds go to ymini (NOSHAPE_RB_HOST=ymini); on ymini2 only short
tickets. No pictures on the Macs; the lead allows vibe2's slot for the few pictures of "FIRST" below. Running (all on design-next `581fbd4c80`):
- `near.sh ds-fillet ds-extrude ds-hold` on vibe2: gallery pages, theme and ui tests (nxui.log), the app's build, then light and dark windows on the
  slot; near.log, results in /root/design-scratch/shots/neighbours.png and /root/design-scratch/near/pics/<theme>/<scene>/.
- `nx.sh ymini nxcore` (tests of app-core and start-ui), `nx.sh ymini2 nxasm` (tests of assembly-ui). Then part-studio-ui and the other edited crates.
  nx.sh always ends with 0: read its "exit" line. Background runs need timeout 7200000, the queues take over half an hour.

## FIRST: "Hover shapes never touch" (the user, through the lead, 12-24; DESIGN.md has the rule), before the five points

Written, compile errors of theme, ui, gallery and start-ui fixed as they came, first full compile still to pass; commits `cbeb59b1ff` to `581fbd4c80` of design-next (squash into one); guard passes. Lands with design-next or before it, whichever is sooner.
- vendor/gpui-pre: `Styled::shape_inset(x, y)` draws fill, border and shadow smaller than the element; layout and hit area stay whole (style.rs).
  vendor/gpui-component: `PopupMenu::row_inset` (toolbar dropdowns, whose rows have 1 px between them). app-core/src/ui.rs:896 calls it.
- Tokens `[size] item-gap` (Classic 0, light 2) and `[row] side` (0 / 4). crates/ui/src/lib.rs: `apart`, `apart_down`, `apart_across`, `apart_both` and
  `list_item` (a row of a hand-made list: inset, corner, margin). In the components: row, menu_item, menu_row_corner, dropdown_row, form_tab,
  start_nav. Rail, strip, toolbar, segments, document tabs, chips and cards already have 2 px or more between them.
- About 60 hand-made lists in the app crates call `list_item` or `apart_down` (list: `python3 /root/design-scratch/hovd.py <crate>` prints the hover
  sites that do not). The app's own tree rows (`list_band`) already had 2 px: they gained the corner. Not done: `crates/preferences-ui` (look's:
  material_libraries.rs:132; tell look the helper's name), assembly_panels 996, 3176, 3314 and assembly_view 5572 (look at them).
- Test: crates/ui/src/joined_tests.rs walks every kind and now also checks that the drawn shapes stay item-gap apart; new kinds rows_made_by_hand
  and sidebar_places. Gallery page "Neighbours" (hovered beside selected, every kind).
- State 10:31: no full compile, no test result and NO PICTURES yet; all three runs above wait in their queues (background, 2 h limit from 10:29).
- OWED to the lead, under these names in /root/lead-scratch/design/ (none exists yet): `near-features-light.png`, `near-features-dark.png` (whole
  1600x1000 windows from near/pics, feature list with a hovered row next to a selected one: check that a scene of ds-fillet, ds-extrude or ds-hold
  shows that, else add one) and `near-gallery.png` (shots/neighbours.png; page height 1500, raise it in gallery/src/pages.rs if it is cut off).
  Look at them first; check that `list_item`'s 4 px margin does not crowd rows with little padding.
- Then: squash, rebase onto main, refs-land2.py, guard2/runnx.sh, the edited crates' tests, land.

## design-next (parked/design-next, WIP commit `ac6ac521f4` on `377f46eb6e`; reword it): the lead's five points of 08:45. NO FULL COMPILE YET, guard passes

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
