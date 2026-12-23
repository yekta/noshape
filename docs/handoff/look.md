# look: handoff (2026-12-23, 21:45 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix (`e47f4488b8`), the 3D icons (`33298e2ab4`), darker thin lines and the cut-open Revolve (`66c2b3d656`), and the
3D look from the theme files with the lead's picture notes (`c9ca16b5a0`, `b307408268`, `9689a9eb1b`). Nothing of mine is queued.

## Waiting on others

- **The lead's review** of the real-app pictures in `/root/lead-scratch/design/`: `windows-{light,dark}.png` (bracket, imported part,
  assembly, hole callout) and `icons-app-{light,dark}-{1x,2x}.png` (toolbars, 24 menus, feature list).
  They were taken from design's land 2 plus my work, on spark, where a switch draws the contact shadow the software renderer leaves out.
- **design's land 2:** it changes `tokens.rs`, the theme files and `sketch_mode.rs` too. On top of its `dd58a2e4f3` only the plane tones in
  light.toml and dark.toml conflicted: keep main's `[view3d]` values.
- **design's `[icon]` table** (branch `agent/design-ui`) has `secondary-line` with my two values. design says when it lands; then
  `icon_roles.rs` reads it and its own table goes.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads): `#a6a6ab` light, `#808086` dark.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. Check in the windows: cube arrows in dark, constraint tiles, the two preference rows.
2. The theme's font for cube and plane names, dimension label boxes (`dimension_label_colors`, `pattern_label_box`).
3. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- Only `look-handoff` is left (this file, from `agent/look-docs` at main). Commit it by name (`git commit docs/handoff/look.md`), never `-a`:
  `f81dbc1b89` put design's handoff back to an older version that way.
- The branch `agent/look-window` (**pictures only, never to land**) stays in git; its worktree and all copies on spark and the Macs are removed.
  New pictures after land 2: main plus its three commits "pictures only: the software renderer draws the shadow", "a weaker fill light" (check
  if still needed) and the `NOSHAPE_PICTURES` switch they use.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

- `mac-tok.sh <new name> ["scene app ops pictures bench"]` (ymini; it uses a worktree look-icons: make it again first): clippy, build, the groups side
  by side. Classic compare: `python3 -W ignore draw/count.py shots/b0 shots/<name>` prints nothing when it is the same.
- Pictures: `host/build-icons.sh` and `host/run4.sh <run>` on spark (`~/tmp/look/`, jobs in `jobs-<run>.txt`, needs a worktree look-window there), `fetch.sh <run>`,
  `draw/icsheet.py <run> <new folder> light1` (and `dark1`, `light2`, `dark2`). `job.sh` gives each app its own `TMPDIR` (else a document opens in another job's app) and sets
  `GPUI_X11_SCALE_FACTOR` for 2x (Xft.dpi has no effect).
- The bracket's holes are drilled from below: `sc/lk-hole.json` turns to Bottom, where the callout reads upright.
- Icons aren't generated in the repo: `ico/{k,model,first,second,rev}.py` draw them, `ico/lines.py` sorts line tones, `ico/mask.py` checks all roles in seconds.
- Before a squash, rebase first: `reset --soft` onto a newer main reverts other agents' files. `land.sh` takes 6 min of clippy: run it in the background.

**Context (lead 19:53):** crop to the few icons you are judging, at most 800 px wide, at most 40 printed lines per command. End the turn at 180k.
