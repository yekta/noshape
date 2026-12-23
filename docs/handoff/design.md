# design: current state (2026-12-23 12:23 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md. Print at most ~40
lines per call. Worktrees: noshape-wt/design-theme (branch agent/design-theme, step 1.1), design-ui (agent/design-ui, stacked
on it, pushed as parked/design-ui, 3bc487e454), design-handoff (detached, only for this file). Scratch: /root/design-scratch.

## Step 1.1 (theme crate, Classic as theme files): in the land queue

- 64293edf, queued 11:38, CHECKING at 12:22. When `git log origin/main --grep "design: the theme crate"` finds it, **tell look
  in one line** (id from /root/lead-scratch/roster.md, not told yet): the format, `[view3d]` in crates/theme/themes/*.toml,
  `noshape_theme::current().view3d`. If it failed, fix that first.
- Proven: every old constant against its token (the proof test is deleted). The picture compare, old build against new, 20
  recordings in Classic light and dark, 142 pictures: 103 equal at once. The 24 recordings with a difference ran twice more
  with both builds: 85 of their 88 steps have an old and a new picture that are equal to the pixel. Not matched:
  view-cube-iso.dark 01 (looked at: same colours, lines not smoothed yet when the picture was taken), and
  measure-two-faces.light 05 and view-cube-iso.dark 03 (the old build differs from itself there too; not looked at).
  Both binaries, the pictures and design-theme's copy on vibe2 are deleted.

## On agent/design-ui, not landed

1. a53955fd21 **guard** (1.2): counts of typed-in looks per UI crate, filled; LOWER_STYLE_GUARD=1 lowers them. Without cargo:
   `CARGO_MANIFEST_DIR=<design-ui>/crates/app [LOWER_STYLE_GUARD=1] /root/design-scratch/guard/guard`. Main may have moved: refresh.
2. a95b532ee7 **light and dark** (1.3), DM Sans, NOSHAPE_THEME. No fallback font needed: no language of the app lacks letters in
   DM Sans that the system didn't already supply; typed Greek and Cyrillic names should come from Roboto (not looked at).
3. cfeb78c6a4, 6bcaabbb3e **noshape-ui and noshape-gallery** (1.4, 1.5).
4. 5861c3aa04 tooltips and toolbar buttons; d7c9c00401 dialog checkboxes (switches in the new look); 1766d6faac icon buttons, menu
   rows, shortcut keys, separators, tree rows; e43833e8dd the shared dialogs' buttons and checkboxes (os_ui), with a solid fill
   and disabled colours added to the vendored gpui-component button (`ButtonCustomVariant::solid`).
5. 3bc487e454 the feature dialog's switches cut their labels off; they get their label and the whole row now.

Checked: theme's 10 tests (after 1766d6faac); clippy of theme, ui, gallery, app-core and app-core's 130 tests on e43833e8dd, clean.
**Not checked:** 3bc487e454 isn't compiled. Its run waits on spark since 12:17 (`pstest.sh spark`, log pstest.log: clippy, then
the tests of theme, app-core, part-studio-ui). No other studio's tests have run with the new widgets, no ui-parity recording in
light or dark was compared, the gallery's live reload isn't tried, and it has no picture test yet.

The app was looked at in light and dark (build of 1766d6faac): Isolate and Extrude, coherent in both. Still in the old look
there: the feature dialog's selection box, dropdown, fields and tabs, square panels, the rollback bar, toolbar and tab bar shape.

Kept for later: wrappers in app-core that no longer need `cx` still take it (`_: &App`), as psui has their callers open;
`checkbox_box` (Preferences' native look) and `search_tools_toggle` are not moved.

## Pictures

- /root/lead-scratch/design/: gallery-buttons, -fields, -lists, -panels.png (light left, dark right in each) and app-extrude-,
  app-documents-{light,dark}.png. All from before e43833e8dd: the gallery still shows ⇧ (now "Shift") and no Cancel button,
  the Extrude pictures the cut labels.
- `/root/design-scratch/shots.sh vibe2` redraws the gallery into /root/design-scratch/shots (the Mac has no GPU for it).
- `/root/design-scratch/appbuild.sh vibe2` builds the app and draws the gallery (16 min cold), then
  `/root/design-scratch/themes.sh <recordings>` shows it in both themes. themes.sh needs two edits first: drop the noshape-old
  part, and write `~/tmp/design/themes/sc` itself (starts.json, a link to files) instead of copying `try/sc`, which is deleted.
- Edits made while an rb.sh build runs may be skipped by the next one: `touch -c` them.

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

1. 1.1 on main, tell look.
2. Read pstest.log, fix. Rebase design-ui on main, refresh the guard, land in small pieces in the order above.
3. The feature dialog (feature_dialog.rs and os_ui.rs are free; psui has part_studio/mod.rs, sketch.rs, input*.rs and
   app-core's viewport.rs open): selection box with chips, dropdown, fields, tabs, from noshape-ui's looks.
4. The gallery's picture test; then the rest of step 2 of docs/DESIGN.md, the Part Studio screen.
