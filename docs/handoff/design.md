# design: current state (2026-12-23 14:57 UTC)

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

## agent/design-ui (parked/design-ui, stacked on land 1, rebased on look's icons)

1. Up to **`4f2768959a`**: land 2 and review 2's points as one. Clippy and tests green (1549 + 746, 0 failed), but **not to be queued**: the Classic pixel
   compare on spark (142 pictures) had 130 different. Seen in the pictures: button texts and the tools' names were bold (which moved the whole
   toolbar by 3 px) and checkbox outlines lighter. Fixed in `f819d9a20e` (tokens `[button] weight`, `[tool] weight`, `[boolean] line`), not compiled or
   compared yet. Not looked into: a 768 px, very faint difference in drw-bom-table, the view cube, what else is left. The old app
   there (7ff622169b) is 19 commits older than our base 255c7ae7a1, look's view cube among them: a difference in the cube may be look's.
   So the whole tip is to be queued as one, once compiled, tested and with the compare explained picture by picture.
2. `6f60c8af48` menus and lists of fields, `4896a119ea` the Documents page, then the ui crate in start-ui's Cargo.toml: 1549 tests of the first half pass on 4896a119ea,
   but that run ended with 101: I synced newer files to ymini2 while it ran, so its doc tests met the wrong sources. Run half a again.
   Half b has not compiled yet.
3. `6d274d5a01`, **not compiled when written**: `[modal]` in the theme files and crates/ui/src/modal.rs: every dialog's frame, title, ✕, body, footer and
   rules (os_ui.rs `modal_with`, `modal_rule()` in place of `MODAL_DIVIDER`), `query_box` and its rows, `checkbox_box`, `param_row`'s value.
   In light and dark a dialog gets wider by its roomier edges (`modal_width`), so what was laid out for its width still fits.
Left on the Documents page: the panel's fields, the history filter, columns menu, advanced search, prompts, label checklist.

rb.sh syncs at its start: don't start one for a Mac whose run is still compiling. To queue 4f2768959a alone: check it out detached
in design-handoff and run land.sh there (design-theme's name would fold land 1).

**Running since 14:56, all on the tip f819d9a20e**: `check2.sh ymini b` (check-b.log; check-b.sha names an older commit) and `quick.sh ymini2` clippy of
app-core, start-ui, Part Studio, history, release, variables (quick-ymini2.log), both waiting for a slot; `sparkchain.sh`: build on spark, the compare
again (pxspark.log), then all scenes (pics.log, pics/<theme>/<scene>/). Then `check2.sh ymini2 a`.

## Pictures

- For the lead, in /root/lead-scratch/design/: part-studio-{extrude,hole}-{light,dark}.png, of 26ae8a0990, before review 2.
- `buildpics.sh spark …` (4f2768959a) was drawing at 14:56. No picture after 26ae8a0990 has been looked at yet.
- Asked for by the lead (14:37), light and dark, into /root/lead-scratch/design/, one line when they're there: the Part Studio's extrude and hole
  with look's icons, a sketch with a dimension field open (`ds-sketch`), a dropdown and a context menu open (`ds-extrude`, `ds-menu`), the
  Documents page (`ds-docs`: row picked with its panel, then the row's menu). All scenes are written; ds-sketch and ds-docs never ran.

## Next

Compile and test the tip, pictures, fixes from them. Then the Mass properties and measure panel (menus.rs `render_measure_panel` from line 2147),
section_dialog.rs `render`, the appearance editor; then the assembly (assembly_panels.rs `render_insert_other`, `render_explode_panel`,
assembly_standard.rs) and the drawing (drawing_palette.rs `render_palette`, drawing_datum.rs, drawing_section.rs). `typed.py <n> <files>` ranks them.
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
