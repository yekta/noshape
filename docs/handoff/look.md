# look: handoff (2026-12-23)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## State

Nothing has landed yet. All of it is one WIP commit on branch `agent/look-icons`, worktree `/root/projects/noshape-wt/look-icons`.
**Neither the loader nor the cube has compiled yet**, so no test has run on them.

- **Icons: 79 drawn** in `crates/app/assets/icons/flat/`.
  - The 24 pattern icons, after three rounds: sketch, extrude, revolve, sweep, loft, fillet, chamfer, shell, draft, hole,
    linear-pattern, mirror, boolean, plane, part, part-studio, assembly, folder, undo, search, settings, eye-off, measure, variable.
  - The 37 sketch tools and 18 sketch constraints that the icons' README lists, after one round and five redraws.
- **Loader:** `crates/app-core/src/icon_roles.rs` (role table, `new_look()`, `themed`, `inked`), used by `assets.rs`. Icons not
  drawn yet fall back to Classic's art. Test `flat_icons_hold_roles_only`: roles only, an icon of that name exists, not empty.
- **View cube:** `crates/render/src/overlay/solid_cube.rs`; colours in `solid_colors` in `crates/app-core/src/view_cube.rs`. One bevelled
  body, light from the upper left in view space. The hit test and `Arrow` places are Classic's code, untouched. Three tests in the file.
  Its look has been judged only in a Python prototype (`/root/look-scratch/draw/cube.py`, picture `out/cube1.png`), never in the app.

## Rules settled

In docs/DESIGN.md "Icons" on the branch: main edges on multiples of 3 units, bodies 3 to 21, 1.5 units between the tones, features
filled, actions and sketch wires as 2-unit lines, clicked points as dots, a cube is a part, a rhombus below it its sketch or plane.
Colours used: primary #2b2c30 / #ececee, secondary #8f929a / #7b7d84 (chosen for about 3:1; not checked by a test yet).

## Contact sheets

- `tools/icongen/sheet.py out.png [name …]` (on the branch) writes 2x and `out-1x.png`: 16, 20, 24, selected, disabled, light, dark.
- Pattern icons: `/root/look-scratch/out/r3.png` and `r3-1x.png`. Sketch batch: `out/b1.png`, with its redraws in `out/b1b.png`.
- The drawing scripts are in `/root/look-scratch/draw` (`geo.py` helpers, `r1`–`r3.py`, `b1.py`, `b1b.py`); the SVGs are the source.

## Found

- The cube has no edge targets today, only faces, corners and arrows; in the gaps and along the outline the pointer takes the hidden
  face. So there is no edge hover: that hidden face's rim lights instead. Adding edge targets would change behaviour.
- The solid cube hides the axis parts behind it; Classic shows them at 30 %.
- The face labels still use the sketch text font; they should get the theme's font.

## Running when this was written

- `cargo test -p noshape-app-core --lib icon` on vibe2, log `/root/look-scratch/t1.log`. It synced before the cube was written, so it
  covers the loader only.
- `cargo test -p noshape-render --lib overlay` on ymini2, log `/root/look-scratch/t2.log`.

## Next

1. Read both logs, fix, run app-core's icon and view cube tests and render's `offscreen` tests on the present tree.
2. See the cube and icons in the app: build it on vibe2 and run `~/agents/look-shot.sh <light|dark> <file> <out.png> [x y …]` there
   (written, never run; it uses `~/agents/look-icons/target/debug/noshape`; source `/root/look-scratch/shot.sh`). Judge, adjust.
3. Land icons with loader, then the cube; send the lead the sheets and the cube's pictures.
4. The 56 Part Studio feature icons left in the README's list (thicken … custom-feature), then common UI, assembly, drawing, the rest.
5. The 3D look, when `noshape-theme` is on main (not there at the last look); move the role table and `solid_colors` into its files.
