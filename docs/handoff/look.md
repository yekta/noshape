# look: handoff (2026-12-23, 14:38 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## On main and in the queue

- On main (`2a1335817e`): the icon loader, 355 icons, the solid view cube, the icon test.
- Queued as `4c077462` (8 commits): the full set (782 icons, approved by the lead), the cube's idle arrows raised in dark, the
  second tone a step brighter in dark, docs/VIEW3D-LOOK.md and the benchmark `ops/tests/frame_gpu_perf.rs`.

## Branch `agent/look-icons` = `parked/look-icons`, worktree `/root/projects/noshape-wt/look-icons`, tree clean

Above the queued part (`450767d18c`), bottom to top, none queued yet:

- `e11082ae92` soft light, ground shadow, their Graphics preferences; `b270d47c0c` rounded planes; `531c9da256` part colours, edges in
  their part's shade, hole callout readable on any background; `7c50171cea` hovered-while-selected amber, no shadow while sketching.
- `acc25e39ed` sketch tool values and constraint tiles; `eb958b2d83` hidden-line faces; `fd5608203f` op docs; `95c6951e0e` a type fix.
- `03a3882c81` cut faces: outline in the part's shade, quieter hatch (`CapLook`). **Not compiled yet.**

Values: `render/src/look.rs` (`Look`, one uniform block; Classic = `Look::default()`) and `scene/src/view_look.rs`.

## Tests (ymini2)

- Up to `7c50171cea`: clippy clean, render, scene, app-core, part-studio-ui, coverage, prefs, pictures and benchmark green.
- The sketch and hidden-line commits: render, scene, prefs, pictures green; clippy and app tests run again as `n8`.
- **Classic compare, old code against new: not every box is None.** 5 of 9 are; the other four differ in 14 pixels in all, each by
  1 level of 255 (big-plate 1, live-30-features 3, its cut view 3, nist-low 7), the same in repeated runs. Cause not proven.
- Speed: at most 0.3 ms of the 1 ms (1600x1000 and 3200x2000, NIST file, occlusion off), measured before the later commits. A repeat
  was too noisy to use (Classic 5.8 to 9.0 ms); do it again on a quiet Mac with a section view and both states.

## Running (don't start again)

- ymini2: `/root/look-scratch/mac-check.sh n8 app` (clippy, app tests; logs `mac-n8/`). Then `mac-check.sh n9` for the tip.
- spark: app build of worktree `look-window` (log `appbuild-2.log`), and `shots.sh b1 before …`; both wait behind qa, about 15:45.

## Worktrees

- `look-window` (branch `agent/look-window`): `origin/parked/design-ui` merged with this branch **for pictures only, never to land**; lacks
  `03a3882c81`. Remove it, and its copy on spark, when the pictures are done.
- `look-handoff`: detached at main, only to land this file.

## Tools, in `/root/look-scratch`

- `mac-check.sh <new name> ["scene app ops pictures"]`: one build, clippy, the test groups side by side; pictures `shots/<name>`.
  `mac-step.sh <name> full` also has the benchmark and the op docs' coverage.
- `draw/same.py`, `draw/count.py old new`: Classic compare. `n5-sheet.png`, `n7-sheet.png`: Classic, light and dark.
- `shots.sh <run> <"before after"> <"light dark"> <scene or document on spark …>`: whole 1600x1000 windows into `win/<run>/…`. "before" is
  design-ui's binary on spark, "after" look-window's. Not proven to work yet.
- Hosts: Macs and spark (one heavy job at a time, through the slot); not vibe2 (its disk was full; the lead removed our output there).
- Edited files need `touch -c` if a build ran meanwhile; never sync a worktree while its run compiles.

## Found

- The cube has no edge targets (hit zones are Classic's); along the outline the hidden face's outer edges light instead.
- The solid cube hides the axis parts behind it; Classic shows them at 30 %. Its face labels still use the sketch text font.

## Next

1. `n8`, then `n9` on the tip; Classic pictures `n7` against `n9` must be the same; look at the cut views. Track down the 14 pixels.
2. Merge the tip into look-window, build on spark, window pictures before and after in light and dark (bracket, imported part, one
   assembly) into `/root/lead-scratch/design/`, one line to the lead. Check there: cube arrows, toolbar icons, the two preference rows,
   constraint tiles, hidden line, hole callout in dark.
3. Land the 3D commits when green and after `4c077462`.
4. When `noshape-theme` is on main (design tells): move `view_look.rs`, the icon roles and `solid_colors` into the theme files as
   `[view3d]` tokens, the callout text among them; the theme's font for cube and plane names; dimension label boxes.
5. Shadow: fixed map bounds during a mate drag; a rotated part's ground uses its box; its making measured on its own.

End the turn at 180k (lead).
