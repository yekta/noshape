# look: handoff (2026-12-24, 14:21 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Documents page icons, sheet and sketch marks, the darker amber for lines and points in light, the assembly's colours, the Feature Studio's
icons, one frame for the value boxes over the 3D view, the named views' remove button, a configured dimension's outline as a token.

**Lead's orders that hold (11:56, 12:22, 12:26):** the picture app builds on spark only once the lead says the candidate is done (about 14:45); one app build for design and me, from main. Tests on ymini
(`NOSHAPE_RB_HOST=ymini`), one slot ticket at a time. No replays on vibe2. Then the user's set (`show-*.png`, light and dark) and the state sheets again, right after 14:45.

## In flight

1. **Preferences and the pictures: `pics/u4` = `parked/look-pics` = `parked/look-prefs`, 2 commits on main** (worktree look-notes, which must stay on that branch while a build syncs). Clippy and tests of the 12 crates were
   green on ymini on the same commits before the last rebase. It lands after its pictures have been looked at.
   When the lead says so: put it on the newest main, merge design's `parked/design-pics` if it exists and is green, then
   `systemd-run -q -u look-u4 -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/u4.sh`. It builds into spark's `~/tmp/look/bin/u2` (2 jobs also need `bin/u1`) and takes the 105 pictures of `jobs-u4.txt` into
   `/root/look-scratch/win/u4/`; log `u4.log`, result `u4.finished`. Design uses `bin/u2` too, and my Documents page pictures. In it:
   - `show/*/lk-show`, `showx2`: the user's set (04 = edge selected and face hovered, 05 = pointer away). Look first, fix, copy to `/root/lead-scratch/design/show-{light,dark}-*.png` (whole window), tell the lead;
   - `states/*`: `draw/states6.py u4 u4 <new folder>`, then `/root/lead-scratch/design/look-states-{light,dark}.png`;
   - `docs-nav-places`, `docs-labels` (Documents page), `lk-prefs`, `lk-prefs2` (Preferences; `clu1` and `clu2` Classic must be the same), `lk-tiles`, `lk-off`, `lk-pol2`;
   - `tools/*` (3D tools, value boxes, conic Rho, Transform, named views), `fs/*` (Feature Studio icons), `sheet/*` (drawings).
   Nothing that landed on 24 December after the state sheets has been seen on screen yet. Still without a picture: flat pattern, a hovered mate, the merge dialog.
   Remove `bin/u1` and `bin/u2` on spark when design and I are done.
2. **GitHub performance:** unit `look-gh-main` writes `gh-main.finished` after the release (`perf.yml` runs when a Release run completes). Its last run, 51463304602: Linux failed, Windows cancelled at 90 min. Red: the
   next cause.

`wake.sh <name>...` waits for the first `/root/look-scratch/<name>.finished`; `landed.sh <sha> <worktree> <name>` writes one when a land is on main or failed. After editing files while a run of that worktree waits or
compiles, `touch -c` them before the next run.

## What still shows the old look in my area (read in the code, 13:20)

- The 3D view, sketch and cube: nothing found. Fixed greys that read in both themes stay: control polygons, a sketch's dots in an assembly, a picked region's corner dots, the interfering material's red, the analyses'
  colour scales. Previews in black and white lie on white paper.
- Isolate's panel and slider, the command palette, the section and analysis panels, the drawings' dialogs and panes: hand-drawn, on design's list.
- Print and Download image in dark put the view on white paper, so light sketch lines should vanish there. Read in the code only, Classic dark looks the same; not checked in live.
- Glyphs still Classic's: arrows left and right, close, chevrons, check and cross (plain lines, they fit).
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; LOWER_STYLE_GUARD=1 CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/g`. Contrast: `python3 /root/look-scratch/contrast/new.py`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- Only look-notes. This file: `git checkout --detach origin/main` in look-notes, commit it by name (never `-a`: `f81dbc1b89` put design's handoff back to an older version that way), land, back to `pics/u4`.
- `agent/look-window` stays in git for its pictures-only commits (the shadow, the `NOSHAPE_PICTURES` switch); never to land.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

- `r1.sh <name> <host> <worktree> <crates>`: clippy and tests. `w.sh <run>`: `jobs-<run>.txt` on spark with a binary that is there. `pics.sh <name>`: the 3D pictures test on ymini. `bore/f.py`: builds the flange with the CLI.
- `mac-font.sh <name>` (ymini; its worktree is gone, change the path to look-notes), `mac-empty.sh <name> [clippy]` and `gal.sh <name>` (ymini2, look-empty), `v2/get.sh <run>` (vibe2, jobs in `v2/jobs-<run>.txt`,
  copied there first). Start them with `systemd-run -u look-<name> -E HOME=/root -E PATH="$PATH"`: a wait inside the harness ends after two hours at most.
- `mac-notes.sh <new name> ["scene app ops pictures bench"]` (ymini, worktree look-notes): clippy, build, the groups side
  by side. Classic compare: `python3 -W ignore draw/count.py shots/b0 shots/<name>` prints nothing when it is the same.
- Pictures: `host/build-icons.sh` and `host/run4.sh <run>` on spark (`~/tmp/look/`, jobs in `jobs-<run>.txt`, runs from look-notes there), `fetch.sh <run>`,
  `draw/icsheet.py <run> <new folder> light1` (and `dark1`, `light2`, `dark2`). `job.sh` gives each app its own `TMPDIR` (else a document opens in another job's app) and sets
  `GPUI_X11_SCALE_FACTOR` for 2x (Xft.dpi has no effect).
- The bracket's holes are drilled from below: `sc/lk-hole.json` turns to Bottom, where the callout reads upright.
- Icons aren't generated in the repo: `ico/{k,model,first,second,rev}.py` draw them, `ico/lines.py` sorts line tones, `ico/mask.py` checks all roles in seconds.
- Before a squash, rebase first: `reset --soft` onto a newer main reverts other agents' files. `land.sh` takes 6 min of clippy: run it in the background.

**Context (lead 19:53):** crop to the few icons you are judging, at most 800 px wide, at most 40 printed lines per command. End the turn at 180k.
