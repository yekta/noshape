# look: handoff (2026-12-23, 13:04 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## State: branch `agent/look-icons`, worktree `/root/projects/noshape-wt/look-icons`

Pushed as `parked/look-icons` (`111ff62aa9`), tree clean. Bottom to top:

- **Queued to land:** `c65d13f2` (loader, 355 icons, solid view cube, icon test). Its batch went red on design's and core's
  changes, not on this one; the queue checks it again by itself.
- **Lands as soon as that is on main** (lead, approved): up to **`e9e34cd2bc`**: the whole set (782 icons), the cube's idle arrows
  raised in dark, the lead's second review (drawing dimensions and tables, tangent mate, fixed instance, `labs` names), the
  second tone a step brighter in dark, `tools/icongen/toolbars.py`. `assets::` tests passed on it before the tone change
  (`icon_roles` has a contrast test: run `cargo test -p noshape-app-core --lib icon` once more before land.sh).
- `08ae7c2ee9`: docs/VIEW3D-LOOK.md and the GPU benchmark (works; numbers in the next commit's text).
- `85ae5a6850`: **3D look steps 1 to 3**: `render/src/look.rs` (`Look` in `Style`, one uniform block), soft light, ground shadow
  (`ground_shadow.rs`, `.wgsl`), Graphics preferences "Ground shadow" and "Soft light" (rows only in the new look; op
  `ui preferences`), values in `scene/src/view_look.rs` until the theme files have them, `ops/tests/view_look_pictures.rs`. render
  and scene compiled and drew right on the Mac (n2); app-core and ops not compiled since the settings came in.
- `111ff62aa9`: **step 4, half**: rounded planes (whole rectangle still picked). Not compiled.
- Not proven yet: Classic pixel for pixel the same (compare `*-classic.png` with pictures from code before `85ae5a6850`).

## The GPU baseline (Apple M6, NIST file turning, ms a frame)

1600x1000: 3.2 to 3.5 without occlusion, 8.3 to 9.0 with it (the default). 3200x2000: 5.3, and 15 to 19. The three occlusion
passes cost more than all the rest. The 1 ms is judged without occlusion: those runs repeat within 0.3 ms. Run through
`bash -c 'NOSHAPE_PERF=1 NOSHAPE_PERF_PASSES=1 cargo test -p noshape-ops --test all frame_gpu_perf:: -- --ignored --nocapture'`.

## Running (don't start again; each log ends with its exit lines)

- ymini2, four runs ahead of it at 13:05: `85ae5a6850`: pictures, benchmark of both looks, render tests -> `/root/look-scratch/p4.log`,
  pictures to `/root/look-scratch/shots/n3`.
- spark, waiting for its slot: clippy of render, scene, app-core, ops -> `/root/look-scratch/c1.log`.

## Pictures

- Lead's folder `/root/lead-scratch/design/`: `icons-all-*.png`, `toolbars-{light,dark}-{1x,2x}.png` (approved).
- `/root/look-scratch/out/n2.png`: Classic, light, dark side by side with the new light and the ground shadow (three models).
- `/root/look-scratch/mac-look.sh <new name>` draws the working tree's pictures on the Mac into `shots/<name>`;
  `draw/grid.py folder out.png` lays them out.
- The cube: `out/app2/cube-states.png` (light), `out/app3/dark-all.png` (dark, still with the old faint arrows).

## Tools

- Drawing scripts `/root/look-scratch/draw` (`geo.py`, `r1`–`r4.py`, `b1`–`b9.py`, `conv7.py`); `ink.py folder` checks roles and ink;
  `big.py folder out.png` the large sheet. Output folders must be new. The SVGs in `icons/flat/` are the source.
- `/root/look-scratch/shot.sh` = vibe2 `~/agents/look-shot.sh <light|dark> <file> <out.png> [x y …]`; needs a new app build there for the
  new icons and arrows. Only at load below 24; the lead: vibe2 after 13:00, a Mac first.
- `NOSHAPE_THEME` only turns the new look on; light or dark follows the app's own dark mode until `noshape-theme` decides it.

## Found

- The cube has no edge targets (hit zones are Classic's); along the outline the hidden face's outer edges light instead.
- The solid cube hides the axis parts behind it; Classic shows them at 30 %. Its face labels still use the sketch text font.

## Next

1. `p4.log`, `c1.log`; fix what they say. Compare Classic before and after. Put both looks' numbers into VIEW3D-LOOK.md.
2. `c65d13f2` on main: land up to `e9e34cd2bc`, then the benchmark commit, then steps 1 to 4 once green.
3. App build on vibe2 (load was 86 at 13:03; below 24 only): dark arrows, new icons in toolbars and dialogs, shadow and planes.
4. Shadow still to decide or do: none while sketching; fixed map bounds during a mate drag; a rotated part's ground uses its
   box, so it can lie a little low. Plane names in the theme's font. Then highlights (step 5) and sketch graphics (step 6).
5. When `noshape-theme` is on main (`design-theme-64293edf`, in check): the icon roles, `solid_colors` and `view_look.rs` move
   into its theme files; neutral parts come from `parts.default`.
