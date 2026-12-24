# look: handoff (2026-12-24, 00:55 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (the shadow falls to the
side, the callout's halo, darker cube arrows: `10cafa07`), and the performance fixes (`11a078b208`, `bf7aee12ae`). Nothing is queued.

## In flight

- **"Viewport performance" (perf.yml):** red since v0.4.44, because the result store and the cached display lost the mesh a pattern's instances
  share: 1,000 uploads on a reopen wedged GitHub's virtual GPU, and the WindowServer with it. Fixed; ymini shows 2 tessellated and none uploaded
  on every open. The proof is bench run 51463304602 (branch `agent/look-perf`, built from source). When it is green: delete that branch on origin,
  and `~/noshape-host/look-perf` on both Macs. The next release's run (05:00 UTC) shows it on main.
- **State sheets** (lead, 00:40): each thing at rest, under the pointer, selected and both, light and dark. Scenarios `v2/lk-{states,sk,cube}.json`
  on vibe2 (`~/tmp/look/`, run s1, the newest green app; its software renderer leaves out the contact shadow).
- **Bracket and callout pictures:** run n1 on spark waits for a build of `agent/look-pics` (worktree look-notes: main plus "pictures only: the
  software renderer draws the shadow"; never to land).

## Waiting on others

- **design's land 2:** then the constraint tiles and the two preference rows. Keep main's `[view3d]` values where its theme files conflict.
- **design's `[icon]` table** has `secondary-line` with my two values; when it is on main, `icon_roles.rs` reads it and its own table goes.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads): `#a6a6ab` light, `#808086` dark.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. The theme's font for cube and plane names, dimension label boxes (`dimension_label_colors`, `pattern_label_box`).
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- `look-handoff` (this file, branch `agent/look-docs`) and `look-notes` (pictures). Commit this file by name, never `-a`: `f81dbc1b89` put
  design's handoff back to an older version that way.
- `agent/look-window` stays in git for its pictures-only commits (the shadow, the `NOSHAPE_PICTURES` switch); never to land.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

- `mac-notes.sh <new name> ["scene app ops pictures bench"]` (ymini, worktree look-notes): clippy, build, the groups side
  by side. Classic compare: `python3 -W ignore draw/count.py shots/b0 shots/<name>` prints nothing when it is the same.
- Pictures: `host/build-icons.sh` and `host/run4.sh <run>` on spark (`~/tmp/look/`, jobs in `jobs-<run>.txt`, runs from look-notes there), `fetch.sh <run>`,
  `draw/icsheet.py <run> <new folder> light1` (and `dark1`, `light2`, `dark2`). `job.sh` gives each app its own `TMPDIR` (else a document opens in another job's app) and sets
  `GPUI_X11_SCALE_FACTOR` for 2x (Xft.dpi has no effect).
- The bracket's holes are drilled from below: `sc/lk-hole.json` turns to Bottom, where the callout reads upright.
- Icons aren't generated in the repo: `ico/{k,model,first,second,rev}.py` draw them, `ico/lines.py` sorts line tones, `ico/mask.py` checks all roles in seconds.
- Before a squash, rebase first: `reset --soft` onto a newer main reverts other agents' files. `land.sh` takes 6 min of clippy: run it in the background.

**Context (lead 19:53):** crop to the few icons you are judging, at most 800 px wide, at most 40 printed lines per command. End the turn at 180k.
