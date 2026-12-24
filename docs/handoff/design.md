# design: current state (2026-12-24 11:15 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md. At most ~40 lines per call; end the turn at
180k tokens, unasked. Worktrees: noshape-wt/design-ui (agent/design-corners, the next stack), design-handoff
(agent/design-next, landing), design-theme (detached, only for this file). Scratch: /root/design-scratch. spark's ~/agents was deleted by mistake at 08:32
(first builds are full); ~/tmp/design is still there; data to keep goes to ~/keep/design.

## Lands

- On main: land 1, land 2 (a41b4c7589), design-ui (`e232b38473`).
- **design-next is QUEUED as `9c58b122`** (precheck passed, 11:11): the five points and the hover shapes, stacked on look's five commits
  `14dc906e0d..f8ac29b725` (queue/look-empty, in the batch checked since 10:32; both change the gallery's list of pages, that was the conflict that
  failed `e3bfa944`). If look's batch fails, fix forward with look's reason in mind; the lead reports. Its worktree (design-handoff) and host copies
  go once it is on main AND near.sh is done.
- look owns `crates/preferences-ui`. Tell look (when below 200k tokens): a normal rebase onto main is enough; `noshape_ui::list_item` is the row for
  its hand-made lists (material_libraries.rs:132), `corner` and the `page_*` helpers (crates/ui/src/pane.rs) are there for its panes.

## What runs where (lead 11:10)

Both Macs are bool's until about 12:45: nothing of mine there. spark: one short picture ticket, behind skasm's replays. vibe2: load 50 to 87, one
build slot. In the background since about 11:10 (2 h limit):
- `u2pics.sh ds-rows ds-extrude ds-menu ds-sketch-part ds-sketch ds-docs ds-asm`: waits for look's app ~/tmp/look/bin/u2 on spark (its tree look-notes
  has the hover shapes and the five points), then one slot ticket, light and dark; pictures into /root/design-scratch/u2/<theme>/<scene>/, log u2pics.log.
  `ds-rows` is the feature list: Extrude 2 selected, Fillet 1 under it hovered. If the wait ends without pictures, start it again.
- `near.sh ds-fillet ds-extrude ds-hold` (vibe2, design-handoff's tree of 10:48): the app's build waits for the slot; the fallback for the same pictures
  (`ds-rows` is on vibe2 too: `ssh vibe2 "~/bin/slot bash ~/tmp/design/pics-host.sh ds-rows"` once the app is built).
nx.sh (design-handoff) and cx.sh (design-ui) always end with 0: read their "exit" line. Background runs need timeout 7200000.

## FIRST: "Hover shapes never touch" (the user, through the lead, 12-24; DESIGN.md has the rule)

Done and landing with design-next. Tests on the Macs, all green: theme 10, ui 16 (every kind: shapes 2 px apart, every pixel between two neighbours
belongs to one), assembly-ui 306, part-studio-ui 1413, app-core, start-ui, drawing-ui and the other studios. The part-studio, app-core, start-ui and
assembly runs were before the last small changes (document tabs hover, `segment`); the app crate itself is only checked by the land queue.
- How: `Styled::shape_inset` (vendor/gpui-pre) draws fill, border and shadow smaller, layout and hit area stay; `PopupMenu::row_inset`; tokens
  `[size] item-gap` (0 / 2), `[row] side` (0 / 4); `apart*` and `list_item` in crates/ui/src/lib.rs; ~60 hand-made lists call them
  (`python3 /root/design-scratch/hovd.py <crate>` lists hover sites that don't). Not done: assembly_panels 996, 3176, 3314, assembly_view 5572.
- New with it: idle document tabs show a hover in the new look (Classic: none, as before); the rail's open button shows on the gallery sheet.
- The sheet looked at once (10:35): right in light and dark; it was cut off at the bottom, page height is 1720 now.
- **OWED to the lead**, names in /root/lead-scratch/design/ (none exists yet): `near-features-light.png`, `near-features-dark.png` (whole 1600x1000
  windows from near/pics: feature list with a hovered row beside a selected one; add a scene if none of the three shows it) and `near-gallery.png`
  (neighbours.png of the gallery: shots/ has only the old one that is cut off; draw it again on a Mac after 12:45 with
  `rb.sh bash -c "cargo run -q -p noshape-gallery --features shots -- --shots target-shots"`). Look at them first; check that `list_item`'s 4 px margin doesn't crowd rows with little padding.
- Also owed: Classic picture compare of three scenes against e232b38473 before the 17:00 cut (not done; design-next landed on tests and tokens only).

## design-corners (branch agent/design-corners in noshape-wt/design-ui, parked/design-corners, `10a5d94bbf`): the next stack

Four commits on design-next's `221a574163` (once that is on main: `git rebase --onto origin/main 221a574163 agent/design-corners`). The first three compiled
before the rebase, but for the assembly's last fix; the fourth and the rebased tree were NEVER COMPILED. Guard passes. Next, after 12:45:
`cx.sh ymini cxcheck "cargo clippy --keep-going -p noshape -p noshape-assembly-ui -p noshape-gallery --all-targets && cargo test --no-fail-fast -p …"`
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
