# look: handoff (2026-12-24, 11:58 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (`10cafa07`), the performance
fixes (`11a078b208`, `bf7aee12ae`), DM Sans in the 3D view and the dimension and pattern label boxes (`0ecae8e6eb`, `0c654e038e`), a selected plane's name (`251c113279`), the lead's six points on the state sheets
(`9d2e92d182`, `2488170aca`: `Look::solid_marks`, regions one amber, filled plane handles). Point 4: live shows no difference for a selected face,
vertex or plane under the pointer (behaviours.md, "Hover / select look matrix"; an edge adds its midpoint mark), so our brighter amber is gone.

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`; `wake.sh <name>...` waits for the first)

**Order (lead, 11:56):** (1) in light, lines, edges and points that are hovered or picked have at least 3:1 on the background and the sketch plane, a darker amber (faces' fill stays soft, dark stays; hover and
picked told apart from each other, error red and warning), both in the contrast test, state sheets again; (2) look-sheet green on ymini2, land it, pictures after; (3) spark is qa's until about 14:45, then the
user's show set; (4) the candidate's numbers for Linux and Windows.

1. **On main:** the 23 Documents page icons, the view cube's labels, the sketch's dark fixes, empty pages, spinner and icon tones (`001dc8137a`).
2. **The theme's colours for the 3D view's and the drawings' marks: branch `agent/look-marks`** (worktree look-marks, nine commits): drawing sheet marks, drag handles, mate signs, hidden edges, shown dimensions,
   selection boxes, inference lines, contrast of all of them. Tests passed in `sh6` (six crates), clippy fixed since. **Landing: unit `look-land-mk` -> `land-mk.finished`** (vibe2's queue). Red: the next task.
3. **The darker amber: `agent/look-sheet` = `parked/look-sheet`** (worktree look-handoff, four commits on top of item 2): `[view3d.highlight] hover #c47000, selected #a84a00, chip #7c8500` for lines, edges and
   points (3.1 to 5.2:1 on the background and on a plane), `hover-fill, selected-fill, chip-fill` keep the soft ambers for faces, parts and regions; `Look::marks` hands them to the shader (None in Classic
   and in drawings: `Style`'s colours). Points, Trim's and Mirror's lines, and hovered and picked lines on a drawing's paper follow. Dark names its old values, except that a hovered or picked whole part's
   outline takes the theme's hover and picked colours there too. `contrast.rs` checks every one.
   No colour of 3:1 on light grey in this hue is far from the warning's `#b26a00`; no line in the 3D view has the warning's colour, and warnings in panels carry their sign.
   **Unit `look-am1` -> `am1.finished`** (ymini2, waits behind four runs of others): clippy and tests of theme, render, scene, app-core, drawing-ui, assembly-ui, part-studio-ui (source as of the first two
   commits). Green: rebase onto main and land.
4. **Preferences: `agent/look-prefs` = `parked/look-prefs`** on top of item 3; clippy and tests passed before the rebase (`pn1`), not seen on screen. After its pictures: fix, run preferences-ui and ui again, land.
5. **Pictures: unit `look-u4` -> `u4.finished`** (log `u4.log`): sleeps until 14:45, then builds `pics/u4` (items 2 to 4 and main; worktree look-notes must be on that branch at 14:45) on spark, then
   `jobs-u4.txt` into `win/u4/`:
   - `show/*/lk-show`, `showx2`: the user's set (part `look-flange`; shot 04 = edge picked and face hovered, 05 = pointer away; planes and the cube must show). Look first, fix, copy to
     `/root/lead-scratch/design/show-{light,dark}-*.png` (whole window), tell the lead the paths. A small fillet's edge is dashed at 1x in spark's software renderer: take 2x.
   - `states/*/lk-states`, `lk-sk`, `lk-lines`: the state sheets (`draw/states6.py u4 u4 <new folder>`), copy to `/root/lead-scratch/design/look-states-{light,dark}.png`.
   - `docs-nav-places`, `docs-labels`: the Documents page. `lk-prefs`, `lk-prefs2`: Preferences; `clu1` against `clu2`: Classic before and after must be the same on changed pages.
   - `lk-tiles`, `lk-off`, `lk-pol2`, `tools/*` (3D tools), `sheet/*` (drawings). Still to add: shown dimensions, flat pattern, hidden edges, an inference line, a crossing box.
   Remove `bin/u1` and `bin/u2` on spark when done.
6. Every Classic icon but the kept nine has a new one; assembly and drawing toolbars' icons were looked at beside the fillet family: none need redrawing.
7. Worktrees: look-notes (`pics/u4`, and this file), look-handoff (item 3), look-marks (item 2; remove with its host copies once landed).
8. **GitHub performance.** The candidate's CI (51576835062) holds only builds and tests: `perf.yml` runs when the Release workflow completes, and Linux and Windows can only measure a released build. Unit
   `look-gh-main` writes `gh-main.finished` with that run, unit `look-ci` writes `ci.finished` with the candidate's jobs. Before my fixes both failed (51463304602: Linux failed, Windows hit the 90 min limit). Red: the next cause.

After editing files while a run of that worktree waits or compiles, `touch -c` them before the next run (cargo skipped `scene` in `sh2`).

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer (a circular pattern's
count, right after the click) keeps its resting text colour until the pointer moves: GPUI switches a hover's text only then.
In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

`~/agents` on spark and vibe2 was emptied at 08:32, so `host/job.sh` runs from `~/tmp/look/src`. The style guard runs here in seconds:
`cd crates/app; CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/g`, then run it.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. The gold outline of a configured dimension (`0xffc20e` in sketch.rs) is a fixed colour; it shows in both themes.
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- See item 7. This file: `git checkout --detach origin/main` in look-notes, commit it by name (never `-a`: `f81dbc1b89` put design's handoff back to an older version that way), land, back to `pics/u4`.
- `agent/look-window` stays in git for its pictures-only commits (the shadow, the `NOSHAPE_PICTURES` switch); never to land.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

- `r1.sh <name> <host> <worktree> <crates>`: clippy and tests. `w.sh <run>`: `jobs-<run>.txt` on spark with a binary that is there. `pics.sh <name>`: the 3D pictures test on ymini. `bore/f.py`: builds the flange with the CLI.
- `mac-font.sh <name>` (ymini, look-handoff), `mac-empty.sh <name> [clippy]` and `gal.sh <name>` (ymini2, look-empty), `v2/get.sh <run>` (vibe2, jobs in `v2/jobs-<run>.txt`,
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
