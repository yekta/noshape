# design: current state (2026-12-23 13:58 UTC)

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

1. Up to **`4f2768959a`**: land 2 and review 2's points as one. Before the rebase land 2 (548e248b8b) passed clippy and all UI tests
   (2142, 0 failed). 891b072a1d failed 1939 tests for one reason: classic-light named "black", which it doesn't have; fixed in 4f2768959a,
   the theme's tests pass. **Checks of 4f2768959a since 13:51**: `check2.sh ymini2 a` (theme, ui, app-core, Part Studio; waited for its turn at
   13:56) and `check2.sh ymini b` (the rest, compiling); results in the tasks' outputs, logs `check-a.log`, `check-b.log`. When both are green and the Classic
   pixel compare is done: queue it.
2. `6f60c8af48`, **not compiled**: buttons' menus, fields' lists, the preferences' lists, camera and toolbar menus from `[menu]`,
   `[menu.select]`, `[menu.native]`; `select_field` from `[select]` (`noshape_ui::select_box`).
3. `4896a119ea`, **not compiled**: the Documents page from `[start]` (crates/ui/src/start.rs): bar, search, sidebar, Create, tiles, tables,
   details panel; expect a few unused `pal`. In light and dark the page is a white card on the app's grey. Left there: the panel's
   fields, the history filter, columns menu, advanced search, prompts, label checklist.

**Don't sync design-ui to ymini or ymini2 (rb.sh, resync.sh) before both checks have ended**: they build from those files.

**Classic pixel compare** (spark is taken by replays until about 15:30; a Mac can't show windows): `~/bin/slot bash ~/tmp/design/pxcmp.sh
~/agents/design-ui/src ~/tmp/design/noshape-old ~/agents/design-ui/target/debug/noshape ~/tmp/design/px [recordings]`; noshape-old there is
main 7ff622169b but for one Shell fix in the kernel. pxrep.sh repeats the ones that differ (its paths need an edit). Not on vibe2 before 16:00.

## Pictures

- For the lead, in /root/lead-scratch/design/: part-studio-{extrude,hole}-{light,dark}.png, of 26ae8a0990, before review 2.
- `buildpics.sh spark ds-extrude ds-fillet ds-menu ds-measure ds-appearance` waits for spark since 13:18; its files are 4f2768959a's, with
  look's icons (pics.log; pictures in pics/<theme>/<scene>/). Nothing after 26ae8a0990 has been seen in a picture yet.
  Then for the lead: the same four plus ds-sketch (a circle being drawn), light and dark, one line when they're there.

## Next

Checks, pixel compare, queue 4f2768959a; compile 6f60c8af48 and 4896a119ea; pictures, then fixes; measure panel, section dialog (section_dialog.rs
render), appearance editor (`typed.py <n> <files>` ranks functions by typed-in looks); a scene for the Documents page; assembly, drawing.
Open: zebra stripes' ✓ keeps its own green; tolerance and array rows in the dialog; the model isn't drawn under the cards; the
gallery's live reload isn't tried and it has no picture test; a conic's Rho box. psui has part_studio/mod.rs (613 to 2336), sketch.rs,
inference.rs, ui_script.rs and viewport.rs open.

## Scripts (/root/design-scratch)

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
