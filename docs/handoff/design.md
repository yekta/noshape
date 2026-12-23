# design: current state (2026-12-23 10:36 UTC)

I own crates/theme, crates/ui, crates/gallery, the guard and the migration of the screens. Brief:
`/root/lead-scratch/design/prompt-common.txt` and `prompt-design.txt`; plan: docs/DESIGN.md. Nothing of mine has landed yet.

## In flight: step 1.1 (the theme crate, Classic as theme files)

Worktree `/root/projects/noshape-wt/design-theme`, branch `agent/design-theme`, one WIP commit on af5ea233d4. **Nothing in it is
checked yet** except `crates/theme` alone: it compiled, 6 of 9 tests passed. The other 3 failed on the tests' expectations and the
missing list of Classic's known contrast shortfalls. I have changed those since and not seen them run.

Written:
- `crates/theme`: `tokens.rs` (the types, by macro), `parse.rs` (TOML, inheritance, references, errors with file, line and key),
  `contrast.rs`, `color.rs`, `lib.rs` (`shipped`, `current`, `set_current`), `themes/classic-light.toml`, `themes/classic-dark.toml`.
- `crates/scene/src/palette.rs`: the colour constants are gone; `view()` gives the `[view3d]` tokens, `linear(Color)` converts one with
  its opacity. Call sites in scene, part-studio-ui, drawing-ui and app-core (view cube) moved over.
- `crates/app-core/src/theme.rs`: `p()` and `light()` come from the theme's `[bridge]`, dark's hex table from `[bridge-hex]`.
- `docs/CRATES.md`: the crate's row.

Running when I stopped (both were waiting for a build slot, or had just got one):
- vibe2: `/root/design-scratch/check1.sh`, log `check1.log` there: tests of theme, app-core and scene, then the app, copied to
  `~/tmp/design/noshape-new` on vibe2.
- spark: `cargo clippy --workspace --all-targets`, log `/root/design-scratch/clippy.log`.

Left before it lands:
1. Read both logs and fix. Classic dark's contrast shortfalls are not known yet: its list in `crates/theme/src/tests.rs` is empty.
2. `crates/app-core/src/theme_proof.rs` (and its `mod` line at the end of lib.rs) compares the new values with the old constants.
   It is one-off: see it pass, then delete both.
3. The picture compare on vibe2, through `~/bin/slot`: `~/tmp/design/pxcmp.sh <checkout> ~/green/noshape ~/tmp/design/noshape-new <out>`
   runs 20 recordings in light and dark with both binaries and compares every step's window. Not run yet. `~/green` there was
   945c2fec47, whose crates and vendor equal af5ea233d4's; check its SHA again first. Run a differing one twice with the old binary
   before blaming the change.
4. `noshape-theme` adds `toml` 1 to normal builds (it was a build dependency before): check `cargo hakari generate --diff`.
5. Squash the WIP commit, land.sh, and tell look in one line when it is on main.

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

1. The guard. My plan: a test in `crates/app/tests` (app depends on every UI crate, so it should run for all of them), with a budget
   file of counts per crate and kind: hex colours, literal `px(…)` sizes, radii, shadows, opacities, font names. Test code excluded.
2. `light` and `dark` with their own palettes, the UI font, `NOSHAPE_THEME`.
3. `crates/ui`, then `crates/gallery`, as in the brief. Then the gallery's pictures to the lead, and on to the Part Studio screen.

Scratch: `/root/design-scratch`; on vibe2 `~/tmp/design` and `~/agents/design-theme`; on spark `~/agents/design-theme`.
