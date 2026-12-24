# look: handoff (2026-12-24, 01:15 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (the shadow falls to the
side, the callout's halo, darker cube arrows: `10cafa07`), and the performance fixes (`11a078b208`, `bf7aee12ae`). Queued: `1cf2ea00`.

## In flight (the jobs go on by themselves)

1. **Queued to land, `1cf2ea00`** (two commits, worktree look-handoff, branch `agent/look-font`; log `/root/look-scratch/land-font.log`):
   plane names, the cube's names and values in the 3D view in DM Sans; hovered and selected dimension and pattern label boxes in the constraint
   tiles' colours. Tested on ymini as `f1` (before the box change, which only clippy has checked); Classic's pictures are the same.
   Still to look at in the app: the boxes, in light and dark.
2. **GitHub performance run 51463304602** (`gh run view 51463304602`; branch `agent/look-perf`, bench jobs only, built from source): at 01:10 still in
   "Build (macOS, from source)" since 23:26, limit 240 min; the bench jobs stop after 90. Cause and fix: since v0.4.44 the result store and the
   cached display lost the mesh a pattern's instances share, so a reopen uploaded 1,000 meshes and wedged GitHub's virtual GPU. On ymini every open
   now tessellates 2 and uploads none (`/root/look-scratch/perf/fixed.log`). Green: say how long it took, delete `agent/look-perf` on origin and
   `~/noshape-host/look-perf` on both Macs. The first run on main is the one after the 05:00 UTC release: read it too. Red: the next cause.
3. **State sheets**, run `s1` on vibe2 (`~/tmp/look/s1.out`, "done" at the end; second in the slot's line at 01:10): at rest, under the pointer,
   selected, both, light and dark, for face, edge, vertex, plane, sketch region, line, point, and in the sketch line, point, region, constraint tile.
   Scenarios `/root/look-scratch/v2/lk-{states,sk,cube}.json`, app = green `45a23067b8` (without item 1). A local job fetches them to
   `/root/look-scratch/win/s1` and writes `/root/look-scratch/states1/{states,cube}-{light,dark}.png`; if it is gone:
   `rsync -a --exclude out --exclude none vibe2:tmp/look/s1/ win/s1/`, then `draw/states.py s1 states1`.
   Not covered yet: the cube's corner and an arrow under the pointer (add `px` steps once the cube's place is read from `cube-*.png`). The cube has no edge
   targets (an edge lights a face) and no selected state (a click turns the view). Look at crops of at most 800 px, then give the lead the
   paths in `/root/lead-scratch/design/` with one line on what to change.
4. **Bracket and callout pictures**, run `n1` on spark (`~/tmp/look/n1.out`; the app is built, `/root/look-scratch/n1-build.log`; sixth in the slot's line):
   scenes lk-rest, lk-hole, lk-states, with the shadow, from `agent/look-pics` (main plus "pictures only: the software renderer draws the shadow";
   never to land). They land in `/root/look-scratch/win/n1/notes/<theme>/<scene>`; if the local job is gone: `fetch.sh n1`.

## Waiting on others

- **design's land 2.** After it: the constraint tiles again (new sheet), the two preference rows, and the state sheets once more if its colours
  change them. Keep main's `[view3d]` values where its theme files conflict.
- **design's `[icon]` table** has `secondary-line` with my two values; when it is on main, `icon_roles.rs` reads it and its own table goes.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads): `#a6a6ab` light, `#808086` dark.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. Gold outline of a configured dimension (`0xffc20e` in sketch.rs) is still a fixed colour.
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- `look-handoff` (item 1, until it is on main) and `look-notes` (this file, branch `agent/look-docs`; for pictures check out `agent/look-pics`). Commit this file by name, never `-a`: `f81dbc1b89` put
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
