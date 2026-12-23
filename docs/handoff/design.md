# design: current state (2026-12-23 11:34 UTC)

Brief: /root/lead-scratch/design/prompt-common.txt and prompt-design.txt; the plan is docs/DESIGN.md. Print at most ~40
lines per call. Worktrees: noshape-wt/design-theme (branch agent/design-theme, step 1.1), design-ui (agent/design-ui, stacked
on it), design-handoff (detached, only for this file). Scratch: /root/design-scratch.

## Step 1.1 (theme crate, Classic as theme files): being queued to land

- One commit on agent/design-theme. `/root/design-scratch/land1.log` has land.sh's answer (its clippy precheck runs first);
  look for QUEUED there, then `git log origin/main --grep "design: the theme crate"`. **look is not told yet**: one line once it
  is on main (id from /root/lead-scratch/roster.md): the format, `[view3d]` in crates/theme/themes/*.toml,
  `noshape_theme::current().view3d`.
- Proven: `proof_same_values` (every old constant against its token, both themes) passed by name; the proof is deleted now.
  app-core and scene tests green; scene's T2 tests (11 ignored) not run. Clippy over the workspace clean (before the
  workspace-hack change and the squash).
- Not run yet: the theme tests with Classic dark's shortfalls listed (its first run found exactly those 9; the queue runs them),
  and the tests of part-studio-ui, assembly-ui, drawing-ui and start-ui (the queue runs the edited crates').
- `cargo hakari generate` was needed (toml 1): workspace-hack and Cargo.lock are in the commit.
- **Owed: the picture compare**, old against new. On vibe2: `~/tmp/design/noshape-old` (green 23b75ea528, same crates as my base),
  `noshape-new` (step 1.1 before the squash; only a test and workspace-hack changed since), `pxcmp.sh`. A background wait
  (/root/design-scratch/pxwait.sh, 2 h limit, started 11:21) runs it once vibe2's load is under 24; log px1.log, pictures
  ~/tmp/design/px1. If it stopped: a Mac's or spark's software renderer, or vibe2 after ~13:00 (the release). A recording
  that differs: run it twice with the old binary first. Delete both binaries (2.3 GB) afterwards.

## Stacked on agent/design-ui, not landed (four commits)

1. **Guard** (1.2): crates/app/tests/style_guard.rs counts typed-in colours, sizes, radii, shadows, opacities and fonts per UI
   crate. Its table style_guard.txt is **empty**: fill it at landing time, from main's counts. LOWER_STYLE_GUARD=1 only
   lowers, so the first filling needs the counts of the failing test's message (or a one-off script). Compiled alone it
   counts today's code; not run through cargo yet.
2. **light and dark** (1.3): themes, NOSHAPE_THEME=light|dark (`theme::start`), DM Sans in four weights with aligned
   figures added by tools/fonts/make-ui-font.py (OFL). gpui's `set_hex_theme` now takes `dark` apart from the table, as `light`
   has a table too. /root/design-scratch/contrast.py finds no shortfall in either; the crate's own contrast test has not run on
   them. The app has not been built or looked at with them. Open: a fallback font for Greek, Cyrillic and Vietnamese (DM
   Sans has none; ja and ko come from the system as today).
3. **noshape-ui** (1.4): button, icon, tool and split buttons, rail button, field, selection field with chips, dropdown field,
   segmented, toggle (switch or checkbox), row, section header, menu, tooltip, panel, toolbar, dialog. These are **looks only**:
   app-core's behaviour (typing, focus and tab order, keys, tooltip delays, quantity stepping, OsSelect, OsMenu) is not moved over
   yet, and no screen uses the crate.
4. **noshape-gallery** (1.5): light and dark side by side (`noshape_theme::scoped`), reload on save (not tried), pictures with
   /root/design-scratch/shots.sh (into /root/design-scratch/shots). The four pages drew; three fixes since are not redrawn.
   No picture test yet. Tool icons are a stand-in magnifier.

/root/design-scratch/uicheck.sh is clippy of theme, ui and gallery on vibe2 (clippy needs no build slot there). It was clean
before the last commit and the rebase.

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
- `NOSHAPE_THEME` isn't read yet; it comes with `light` and `dark`.

## Next

1. Step 1.1 on main, tell look; the picture compare.
2. Rebase design-ui, fill the guard's table, run its tests, land guard, themes, components one after the other.
3. Look at the app with NOSHAPE_THEME=light and dark. Move the widgets' behaviour from app-core into noshape-ui with its
   tests; the gallery's picture test.
4. Send the lead the gallery's pictures, then step 2 of docs/DESIGN.md: the Part Studio screen (ask psui before editing a file of
   crates/part-studio-ui it has open).
