# look: handoff (2026-12-23)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`; review 1 in `review-look-1.md` there, worked in). Everything shows only with `NOSHAPE_THEME=light|dark`;
Classic is unchanged.

## State

Branch `agent/look-icons`, worktree `/root/projects/noshape-wt/look-icons`.

- **Queued to land** (vibe2, 11:4x UTC): commits up to `c65d13f2e5` "the icon test reads pixels as clippy asks": the loader, 355 icons,
  the solid view cube. Clippy passed. app-core's `--lib` tests passed on the Mac (133) before the last commit, which only changes how
  the icon test reads pixels, and before land.sh's rebase; render's tests passed earlier on the same cube code.
- **Committed on top, not queued:** `af1ffbc052`, 108 more icons (files, FeatureScript, versions, releases, table cells, text,
  inspection), 463 in all. app-core's tests haven't run on it. Land it when the first land is through.
- **View cube:** `crates/render/src/overlay/solid_cube.rs`, colours in `solid_colors` (`crates/app-core/src/view_cube.rs`). Seen in the app in
  light, idle only: `/root/look-scratch/out/app1/l1.png` (good). **Not seen yet: dark, and every hover state.**

## Icons

- `crates/app/assets/icons/flat/*.svg`, 24-unit grid, `var(--role)`; an icon without a flat drawing falls back to Classic's art.
  Roles and colours: `crates/app-core/src/icon_roles.rs`. Test `flat_icons_hold_roles_only` (raise its `checked >=` with each batch).
- The blank check asks for 1/32 of the pixels to be solid (it was 1/16, which refused chevrons, minus and the three dots).
- `tools/icongen/sheet.py [--from folder] out.png [name …]` draws a contact sheet, plus `-1x.png`.
- Sheets in `/root/look-scratch/out`: `review1-sheet.png` (first 80), `b2.png` + `b2b.png` (Part Studio), `b3-1115.png` (common UI),
  `b4-1.png` + `rev-1.png` (assembly, views), `b5-111051.png` + `b5-111110.png` (drawings; ordinate-dim changed once more after),
  `b6-111442.png` (files … inspection).
- Drawing scripts: `/root/look-scratch/draw` (`geo.py` helpers, `b1`–`b6.py`, each imports the one before; the output folder must be new).
- **Next batch, begun:** `conv7.py` turns the colours of the 115 hatch and weld icons into roles, geometry unchanged; output in
  `out/b7a-111513`, not looked at. `hatch-2-18` still has a white fill; hatches keep their own opacities; the thin weld strokes will
  fail the blank check, which needs a rule for them.
- Left after that: hole dimensions, mate limits, axis arrows, list and tab overlays, `cfg-*`, `cm-*`, `src-*`, `sheet-metal-*`, `ui-*`,
  `perf-*`, `tm-*`, merge cards (canvas 24×48), import tiles (150×150), empty-state pictures. A flat icon needs its original's canvas shape.
- `aligned-rectangle` and `three-point-rectangle` differ by one dot only; `feature-folder` uses `folder`'s art.

## Found

- The cube has no edge targets (hit zones are Classic's). In gaps and along the outline the pointer takes the hidden face, whose whole
  outer edges light; from an inner gap that light is away from the pointer.
- The face labels still use the sketch text font; they should get the theme's font.

## Running

- A local loop waits until about 11:50 UTC for vibe2's load to fall below 24, then writes the light and dark hover pictures to
  `/root/look-scratch/out/app2` (`h-light*.png`, `h-dark*.png`: idle, then front face, corner, top edge, outline edge, arrow, arc). If that
  folder is missing, run it again: `~/agents/look-shot.sh <light|dark> <file> <out.png> [x y …]` on vibe2. **Look at the load first**;
  no app runs there at 24 or more. It uses `~/agents/look-icons/target/debug/noshape`, built with 277 icons and the present cube.

## Next

1. If the land fails, fix it first. Then app-core's `--lib` tests on `af1ffbc052` and land it.
2. Judge the hover and dark pictures, adjust the cube, send the lead the paths.
3. The 3D look, once `noshape-theme` is on main (not there at the last look): everything in `[view3d]`, light, edges, planes, ground shadow,
   highlights, sketch graphics; at most 1 ms more GPU time per frame on the NIST assembly, measured on a Mac before and after. Move the
   role table and `solid_colors` into the theme files.
4. The remaining icons, a contact sheet per batch.
