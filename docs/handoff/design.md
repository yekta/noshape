# design: current state (2026-12-23 13:28 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md; the lead's review:
/root/lead-scratch/design/review-design-1.md. Print at most ~40
lines per call; end the turn at 180k tokens, unasked. Worktrees: noshape-wt/design-theme (now holds
land 1, branch agent/design-base), design-ui (branch agent/design-ui, pushed as parked/design-ui, stacked on it), design-handoff
(detached, only for this file). Scratch: /root/design-scratch.

## In the land queue

- af98fb52, queued 13:17: the theme crate (step 1.1; its own land 64293edf failed 13:12 on the third-party notices only, which the
  last commit regenerates) and **land 1**: guard, light and dark, noshape-ui, gallery. Bigger failures: fix in design-theme. When `git log origin/main --grep "design: the theme crate"` finds it,
  **tell look in one line** (id from /root/lead-scratch/roster.md): the format, `[view3d]` in crates/theme/themes/*.toml,
  `noshape_theme::current().view3d`.

## Land 2, on agent/design-ui (e9ef662c4b, rebased on main 7ff622169b)

Everything after "gallery: whole pages": tooltips, toolbar buttons, checkboxes and switches, icon buttons, menu rows, keys, shared
dialog buttons; the feature dialog; the document window (title bar, toolbar, rail and list as cards, tabs); list rows (30 px in
the new look), the rollback bar; header, OK and Cancel, corners and shadow of the Part Studio's and app-core's other dialogs.
One code path: noshape-ui's functions draw from tokens, Classic's tokens hold today's values, shape tokens (`form.tabs`,
`field.style`, `form.action.marks`, `panel.style` …) choose the drawing.

- Tests of 29cc66b3df (Part Studio's and assembly's dialogs included) on the Mac: all UI crates and the app, 0 failed.
- **e9ef662c4b (menus, corner tools, notices, toolbar over the rail) isn't compiled anywhere yet.** `allcheck.sh ymini2`, then
  `mactest.sh ymini2 …` for it started 13:26 in the background (allcheck.log, mactest-ymini2.log): read them first.
- **Before it lands**: a Classic pixel compare, main's green build against this one, light and dark:
  spark `~/bin/slot bash ~/tmp/design/pxcmp.sh ~/agents/design-ui/src ~/tmp/design/noshape-old ~/agents/design-ui/target/debug/noshape
  ~/tmp/design/px [recordings]`; noshape-old there is main but for one Shell fix in the kernel. pxrep.sh repeats the ones that
  differ (its paths need an edit). The same two files are on vibe2 (noshape-old = 7ff622169b), only below load 24 there.

## Pictures

- For the lead, in /root/lead-scratch/design/: part-studio-{extrude,hole}-{light,dark}.png, whole windows of 26ae8a0990.
- `buildpics.sh spark ds-extrude ds-fillet ds-menu ds-measure ds-appearance` runs (logs appbuild-spark.log, pics.log; pictures in
  pics/<theme>/<scene>/): e9ef662c4b with the toolbar over the rail, the feature's icon in the dialog, 30 px rows, thin rollback
  bar, menus, corner tools as a card, notices under the toolbar. It waited behind
  psui's and bool's builds at 13:28, so no picture of e9ef662c4b exists yet. Look at them, fix, copy new ones to the lead's folder.

## Open in the new look

- The assembly's dialogs still have typed-in headers and OK/Cancel: hdr-asm.py and box.py in the scratch folder do the same
  edit there (assembly-ui's `.opacity(0.2)` for a blocked ✓ needs `accept_box` too).
- Zebra stripes' ✓ keeps its own green. Rows of tolerances and arrays in the dialog, the buttons at the bottom right.
- The view ends at its area; the cards stand on the same background colour, the model isn't drawn under them.
- look's icons aren't on main yet (parked as parked/look-icons, queued by look).
- The gallery's live reload isn't tried and it has no picture test.
- psui has part_studio/mod.rs (613 to 2336), sketch.rs, inference.rs, ui_script.rs and viewport.rs open.

## Scripts (/root/design-scratch)

`allcheck.sh <host>` clippy of all UI crates; `mactest.sh <host> <crates>` tests; `appbuild.sh <host>` app and gallery;
`resync.sh <host>`; `pics.sh <host> ds-extrude ds-fillet ds-hole` whole windows, 1600x1000, light and dark, into pics/;
`probs.py <log>`; `guard/guard` (`CARGO_MANIFEST_DIR=<design-ui>/crates/app [LOWER_STYLE_GUARD=1]`).
ymini and ymini2 are one Mac. vibe2 has one slot and often a load over 24; spark (aarch64) can build and draw too.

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

## Next

1. Land 1 on main, tell look. Then the checks above and land 2.
2. The pictures of e9ef662c4b, one line to the lead.
3. The rest of the Part Studio screen (list above), then the sketch toolbar and dimension fields.
