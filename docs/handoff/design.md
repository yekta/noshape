# design: current state (2026-12-23 15:58 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md; the lead's reviews:
/root/lead-scratch/design/review-design-1.md and -2.md. Print at most ~40 lines per call; end the turn at 180k tokens, unasked.
Worktrees: noshape-wt/design-theme (land 1, branch agent/design-base), design-ui (branch agent/design-ui, pushed as
parked/design-ui, stacked on it), design-handoff (detached, only for this file). Scratch: /root/design-scratch.

## In the land queue

- **Land 1**: agent/design-base `d462867fc9` (theme crate, guard, light and dark, noshape-ui, gallery), queued again 13:49 as
  `fc7a285b`: look's icon colours, landed 13:45, had pushed app-core over the guard's count. The guard now leaves out `icon_roles.rs` and
  `view_look.rs` and has three to spare per count (lower it again once landed: `LOWER_STYLE_GUARD=1`). A background wait reports the
  result. Failures: fix in design-theme. Once on main, **tell look in one line** (id from /root/lead-scratch/roster.md): the format,
  `[view3d]` in crates/theme/themes/*.toml, `noshape_theme::current().view3d`, planes now 6 % and 24-26 % in light and dark, and that
  `ICON_ROLES` can move to the theme files.

## agent/design-ui (parked/design-ui, stacked on land 1, base 255c7ae7a1 with look's icons)

**`32d8795bfb` is what is to be queued, as one** (land 2, review 2's points, menus and lists, the Documents page, `[modal]`, the fixes for Classic).
It needs: half a green, and the Classic compare explained picture by picture. Check it out detached in design-handoff and run land.sh there
(design-theme's name would fold land 1), once land 1 is on main.
- Half b: green on f253ccb511 (0 problems, 746 passed). Half a on f253ccb511 failed in the theme's own tests: the light theme named a colour
  that doesn't exist (`text.muted`); fixed in 32d8795bfb, the only change since. `python3 /root/design-scratch/refs.py` finds such names at once:
  run it after every edit of a theme file.
- The first compare (4f2768959a, 142 pictures) had 130 different: bold button texts, checkbox outlines; fixed in f819d9a20e, **not confirmed by a new
  compare yet**. Unexplained: a 768 px, very faint difference in drw-bom-table.light; view-cube-iso (the old app there, 7ff622169b, is 19 commits
  older than our base, look's view cube among them; if needed build 255c7ae7a1 as the old app).

**`e220c1cba6`** on top: the Measure panel and Mass and section properties, Part Studio and assembly (`[measure]`, crates/ui/src/measure.rs).
**Not compiled when written**; the drawing's Measure panel (drawing_keys.rs) is still old.
Left on the Documents page: the panel's fields, the history filter, columns menu, advanced search, prompts, label checklist, folders caption.

rb.sh syncs at its start: don't start one for a host whose run is still compiling or testing; `resync.sh` only while it waits.

**Running since 15:52**: `check2.sh ymini2 a` on 32d8795bfb (check-a.log); `quick.sh ymini theme ui app-core part-studio-ui assembly-ui` on
e220c1cba6 (quick-ymini.log); on spark, 32d8795bfb: `appbuild.sh spark` again (appbuild-spark.log; the binary there of 15:51 is f253ccb511,
whose light and dark don't load, Classic does) and `sparkchain.sh`, whose compare waits for its slot (pxspark.log) and then draws all scenes
(pics.log): its pictures are only good if the new build came first. It ends by its limit about 17:20. `waitland.sh` for land 1.
My older ticket on spark (pics-host.sh, 14:47) is ahead of it and draws five scenes to ~/tmp/design there.

## Pictures

- For the lead, in /root/lead-scratch/design/: part-studio-{extrude,hole}-{light,dark}.png, of 26ae8a0990, before review 2.
- No picture after 26ae8a0990 has been looked at yet.
- Asked for by the lead (14:37), light and dark, into /root/lead-scratch/design/, one line when they're there: the Part Studio's extrude and hole
  with look's icons, a sketch with a dimension field open (`ds-sketch`), a dropdown and a context menu open (`ds-extrude`, `ds-menu`), the
  Documents page (`ds-docs`: row picked with its panel, then the row's menu). All scenes are written; ds-sketch and ds-docs never ran.

## Next

Checks, compare, queue 32d8795bfb, pictures for the lead, fixes from them. Then app-core's section_dialog.rs `render` (tabs: `measure_tab`, fields:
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
