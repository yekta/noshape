# look: handoff (2026-12-23, 13:28 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## State: branch `agent/look-icons`, worktree `/root/projects/noshape-wt/look-icons`

Pushed as `parked/look-icons` (`1a98166b3c`), tree clean. Bottom to top:

- **Queued to land:** `c65d13f2` (loader, 355 icons, solid view cube, icon test). Red twice only through design's and core's
  changes in its batch; retested alone since 13:12.
- **Lands as soon as that is on main** (lead, approved): up to **`6cb0be3485`**: the whole set (782 icons), the cube's idle arrows
  raised in dark, the lead's second review, the second tone a step brighter in dark, `tools/icongen/toolbars.py`. app-core
  `--lib` had one failure, the old tone written in an `icon_roles` test; corrected in this commit, **not run since**: run
  `cargo test -p noshape-app-core --lib icon` and `assets::`, then land.sh.
- `14a69dac71`: docs/VIEW3D-LOOK.md and the GPU benchmark (passes). Lands next.
- `58ea9d673f`: 3D look steps 1 to 3: `render/src/look.rs` (`Look` in `Style`, one uniform block), soft light, ground shadow
  (`ground_shadow.rs`, `.wgsl`), Graphics preferences "Ground shadow" and "Soft light" (rows only in the new look; op
  `ui preferences`), values in `scene/src/view_look.rs` until the theme files have them, `ops/tests/view_look_pictures.rs`.
- `1a98166b3c`: rounded planes, picked by their whole rectangle; names inside the corner (this last bit not compiled yet).
- **Tests (13:13, Mac):** render, scene, ops `prefs` green with all of it but the last bit; Classic pictures not compared yet.

## Speed (Apple M6, NIST file turning, occlusion off, ms a frame)

1600x1000: Classic 3.47 to 3.51, new look 3.73 to 3.80. 3200x2000: 5.35, and 5.47 to 5.49. So at most 0.3 of the 1 ms is used.
With occlusion (the default) 8 to 9 and 13 to 19 in both looks: its three passes cost more than all the rest and vary with the
GPU's clock. Tables in VIEW3D-LOOK.md.

## Running (don't start again)

- ymini2, three runs ahead at 13:29: Classic drawn by the code before the look -> `/root/look-scratch/shots/b0`, log `shots-b0.log`.
  Then `python3 /root/look-scratch/draw/same.py shots/b0 shots/n4` (in `/root/look-scratch`): every box must be None.
- spark, waiting for its slot since 12:47: clippy of render, scene, app-core, ops (an older tree) -> `/root/look-scratch/c1.log`.

## Pictures

- Lead's folder `/root/lead-scratch/design/`: `icons-all-*.png`, `toolbars-{light,dark}-{1x,2x}.png` (approved).
- `/root/look-scratch/out/n4.png`: planes, low camera, section view; `out/n2.png`: three models. Classic, light, dark side by side.
- The cube: `out/app2/cube-states.png` (light), `out/app3/dark-all.png` (dark, still with the old faint arrows).
- `/root/look-scratch/mac-all.sh <new name>`: pictures, benchmark and the crates' tests on the Mac (log `mac-<name>.log`, pictures
  `shots/<name>`); `mac-look.sh <new name>`: only the pictures; `draw/grid.py folder out.png` lays them out.
- **Edits made before the Mac's last build ended are skipped by cargo:** first
  `git diff --name-only 1d1b45af42 HEAD | xargs touch -c`.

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

1. `b0` against `n4`: Classic the same pixel for pixel. Then `mac-all.sh n5` (touch first) on the tip, and look at the plane names.
2. `c65d13f2` on main: land up to `6cb0be3485`, then `14a69dac71`, then the two 3D look commits once 1. is green and clippy clean.
3. App build on vibe2 (below load 24 only; 84 at 13:28): dark arrows, new icons in toolbars and dialogs, shadow and planes.
4. Shadow still to do: none while sketching; fixed map bounds during a mate drag; a rotated part's ground uses its box, so it can
   lie a little low; its making measured on its own. Plane names in the theme's font.
5. Highlights (plan step 5: a colour of its own for hovered while selected, per kind; they stay warm), sketch graphics (step 6).
6. When `noshape-theme` is on main (design's land 1): the icon roles, `solid_colors` and `view_look.rs` move into its theme files;
   neutral parts come from `parts.default`.

End the turn at 180k (lead, 13:29).
