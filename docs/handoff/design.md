# design: current state (2026-12-23 13:42 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md; the lead's reviews:
/root/lead-scratch/design/review-design-1.md and -2.md. Print at most ~40 lines per call; end the turn at 180k tokens, unasked.
Worktrees: noshape-wt/design-theme (land 1, branch agent/design-base), design-ui (branch agent/design-ui, pushed as
parked/design-ui, stacked on it), design-handoff (detached, only for this file). Scratch: /root/design-scratch.

## In the land queue

- af98fb52, queued 13:17: the theme crate (step 1.1) and **land 1**: guard, light and dark, noshape-ui, gallery. Failures: fix in
  design-theme. When `git log origin/main --grep "design: the theme crate"` finds it, **tell look in one line** (id from
  /root/lead-scratch/roster.md): the format, `[view3d]` in crates/theme/themes/*.toml, `noshape_theme::current().view3d`, and that
  light and dark's plane fill and outline are now 6 % and 24-26 % (review 2, point 9; the names' size and weight are look's).

## Land 2: agent/design-ui up to 548e248b8b

The feature dialog, document window, lists, rollback bar, all other dialogs, menus, notices, corner tools. Clippy of it is clean but for one
  unused import, fixed in 891b072a1d. Its tests run on ymini2 (`check-ymini2.log`; at 13:42 the first seven groups were green, the
  Part Studio's under way).
- **Before it lands**: a Classic pixel compare, main's green build against this one, light and dark:
  spark `~/bin/slot bash ~/tmp/design/pxcmp.sh ~/agents/design-ui/src ~/tmp/design/noshape-old ~/agents/design-ui/target/debug/noshape
  ~/tmp/design/px [recordings]`; noshape-old there is main 7ff622169b but for one Shell fix in the kernel. pxrep.sh repeats the
  ones that differ (its paths need an edit). Not on vibe2 before 16:00 (qa's release checks).

## Review 2's points, on top (land 3)

891b072a1d, pushed. 04d1b82fcc compiled with one warning (fixed in 891b072a1d); clippy and all UI tests of 891b072a1d run on ymini since
13:41 (`check-ymini.log`). Nothing of it has been seen in a picture. If both runs are green, land 2 and 3 may go as one.

1 selected rows on the soft fill, the edited one medium weight (`row.edited-weight`); 2 rollback 2 px with a grip
(`rollback.grip-width`); 3 the list's button is a 10 px tab between list and dialog (`list_toggle` draws it, same click area);
4 corner tools were done in land 2; 5 notices are cards (`[notice]`, `noshape_ui::notice`); 6 the callout is
`view3d.dimension.callout`; 7 slider and Final (`form.foot.*`, `slider`, `foot_button`), Hole's levels as stacked fields
(`level_field`); 8 document name 15 px medium, the workspace a chip (`shell.name`, `document_name`, `workspace_name`); 9 weaker planes.
10 waits for look's icons. Also the sketch's dimension box as a card (`[dimension]`, crates/ui/src/dimension.rs); a conic's Rho
box keeps the old drawing.

## Pictures

- For the lead, in /root/lead-scratch/design/: part-studio-{extrude,hole}-{light,dark}.png, whole windows of 26ae8a0990.
- `buildpics.sh spark ds-extrude ds-fillet ds-menu ds-measure ds-appearance` waits since 13:18: a run of skasm's (bis.sh) has held spark's
  one slot since 12:33, and builds of psui and bool and a run of qa's wait too. Its files are 891b072a1d's since 13:42
  (appbuild-spark.log, pics.log; pictures in pics/<theme>/<scene>/). sc/ds-sketch.json is new: a rectangle, then a circle being drawn.
  Next for the lead: the same four pictures again plus ds-sketch, light and dark, one line when they're there.

## Next

Pictures, then fixes; look's icons once on main; the sketch toolbar's look in ds-sketch; dropdown lists and context menus seen in a
picture; then the Documents page (start-ui: start_window.rs 6200 lines, nothing moved yet), assembly, drawing.
Open: zebra stripes' ✓ keeps its own green; tolerance and array rows in the dialog; the model isn't drawn under the cards; the
gallery's live reload isn't tried and it has no picture test. psui has part_studio/mod.rs (613 to 2336), sketch.rs, inference.rs,
ui_script.rs and viewport.rs open.

## Scripts (/root/design-scratch)

`allcheck.sh <host>` clippy of all UI crates; `mactest.sh <host> <crates>` tests; `appbuild.sh <host>` app and gallery;
`resync.sh <host>`; `pics.sh <host> ds-extrude ds-fillet ds-hole` whole windows, 1600x1000, light and dark, into pics/;
`probs.py <log>`; `guard/guard` (`CARGO_MANIFEST_DIR=<design-ui>/crates/app [LOWER_STYLE_GUARD=1]`).
`check.sh <host>` clippy, then all UI tests, from one sync. ymini and ymini2 are two Macs, one 6-job slot each; ymini2's
build folder is the warm one. vibe2 has one slot and often a load over 24; spark (aarch64) can build and draw too.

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
