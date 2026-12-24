# look: handoff (2026-12-24, 12:21 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the performance fixes, the state sheets' points, 23 Documents page icons, cube labels, sketch dark fixes, empty pages, spinner, icon tones.

**Lead's orders that hold (11:56, 12:26):** amber lines, edges and points in light at least 3:1 on the 3D background and the sketch plane, fills soft, dark stays. No other builds until about 14:45
(ymini is the candidate's, spark is qa's, on ymini2 qa goes first). One app build on spark for design and me. Then the user's set (`show-*.png`, light and dark), the state sheets again. No replays on vibe2.

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`; `wake.sh <name>...` waits for the first)

1. **`agent/look-marks`, 9 commits, in vibe2's land queue as `ee39493a`** since 12:12 (sheet marks, handles, mate signs, hidden edges, shown dimensions, select boxes, inference lines, contrast). Precheck
   passed; not on main at 12:20. On main: remove worktree look-marks and its host copies. Red: the next task.
2. **`agent/look-sheet` = `parked/look-sheet` (`21f466276b`), the darker amber, 4 commits on `ee39493a`.** Light: hover `#c47000`, selected `#a84a00`, chip `#7c8500`; fills have their own tokens
   (`hover-fill`, `selected-fill`, `chip-fill`); the same on a drawing's paper; the theme's contrast test checks each on the background and the plane.
   **Test: unit `look-am1` on ymini2** (clippy and tests of theme, render, scene, app-core, drawing-ui, assembly-ui, part-studio-ui). It was COMPILING at 12:20, no result yet: `/root/look-scratch/am1.finished`, log
   `am1.log`. Its copy there holds the final values (light.toml and contrast.rs copied in before it started). Green: rebase onto main once 1 is there, land. Red: fix.
3. **`agent/look-asm` = `parked/look-asm` (`ca6c3c916c`), 2 commits on 2, rebased onto main. NOT COMPILED** (no builds allowed), style guard passes:
   - assembly and Part Studio: in dark the mates' dots, trails and explode lines were `#333` on black (now `view3d.origin`); a hovered mate's square was white on light (new token `[view3d.mate] hover`);
     the interference box, a connector's owner, a mate's previewed part, a hidden selected part and a picked face under a preview take the theme's amber or chip colour; a pattern's seed dot shows on light;
   - icons: 11 for the Feature Studio (`page-code-*`, `page-import`, `page-format`, `page-profile`, `page-new-feature`, `page-expand-all`, `page-collapse-all`; `draw/b11.py`), looked at on a sheet only;
     the merge cards and 15 folder, document, home, back and search glyphs in dialogs and tabs use the new art (`os_ui::page_icon`, `page_item`).
   Next: clippy and tests of theme, scene, app-core, part-studio-ui, assembly-ui, feature-studio-ui, variable-studio-ui, history-ui, app; then land.
4. **Preferences: `agent/look-prefs` = `parked/look-prefs` = `pics/u4` (`56254a4140`), 2 commits on 3.** Its tests passed on the older base; not seen on screen. Look at the pictures, fix, run ui and preferences-ui, land.
5. **Pictures: unit `look-u4` -> `u4.finished`** (log `u4.log`). It sleeps until 14:45 UTC, then builds `pics/u4` (worktree look-notes, which must stay on that branch) on spark into `~/tmp/look/bin/u2` and takes the 95
   pictures of `jobs-u4.txt` into `/root/look-scratch/win/u4/`. A compile error shows in `u4.log` within minutes: fix, start the unit again. **At about 14:35:** put `pics/u4` on the newest main, and merge design's
   `parked/design-pics` if it exists (they push it only if clippy is green before 14:30). Design then uses `bin/u2` for its own pictures and takes the Documents page from mine. In it:
   - `show/*/lk-show`, `showx2`: the user's set (04 = edge selected and face hovered, 05 = pointer away; 2x if a small fillet's edge is dashed). Look first, fix, copy to
     `/root/lead-scratch/design/show-{light,dark}-*.png` (whole window), tell the lead the paths;
   - `states/*`: `draw/states6.py u4 u4 <new folder>`, then `/root/lead-scratch/design/look-states-{light,dark}.png`;
   - `show/*/docs-nav-places`, `docs-labels` (Documents page), `lk-prefs`, `lk-prefs2` (Preferences; `clu1` and `clu2` Classic must be the same), `lk-tiles`, `lk-off`, `lk-pol2`;
   - `tools/*` (3D tools, now also hidden edges, shown dimensions, interference, box select, Extend, inference line, zoom window, explode lines), `fs/*` (Feature Studio icons), `sheet/*` (drawings).
   Still without a picture: flat pattern, a hovered mate, the merge dialog. Remove `bin/u1` and `bin/u2` on spark when design and I are done.
6. **GitHub performance.** The candidate's CI 51576835062 was cancelled at about 12:06 (not by me) and holds no performance jobs: `perf.yml` runs when a Release run completes. Its last run, 51463304602: Linux failed,
   Windows cancelled at 90 min. Linux and Windows are unproven. Unit `look-gh-main` writes `gh-main.finished` after the release. Red: the next cause.
7. Worktrees: look-notes (`pics/u4`, and this file), look-handoff (`agent/look-asm`; look-sheet is a branch in the same tree), look-marks. Host copies left: ymini and ymini2 look-handoff and look-notes, vibe2 the same two, spark look-notes.

After editing files while a run of that worktree waits or compiles, `touch -c` them before the next run.

## What still shows the old look in my area (read in the code, 12:20)

- **Next, small:** the 75 x 26 value boxes over the 3D view (`section.rs` `section_box`, `triad.rs` `triad_value_box`) and the drawn labels (`ValueBox` in `section.rs` and `analysis_tools.rs`) have square corners
  and Classic's border. Plan: one `handle_box` in `crates/ui/src/dimension.rs` from `t().dimension` (`fill`, `drawing` for the edge, `floating()` for corners and shadow; first check that Classic's `drawing` is `#1651b0`).
- Isolate's panel and slider, the command palette, the section and analysis panels: hand-drawn panes, on design's list.
- Fixed greys that read in both themes, left: control polygons `#808080` and `#909090`, a sketch's dots in an assembly and a picked region's corner dots, the interfering material's red, the analyses' colour scales.
- Drawing previews in black and white lie on white paper in both themes: right as they are.
- Print and Download image in dark put the view on white paper, so light sketch lines should vanish there. Read in the code only, Classic dark looks the same; not checked in live.
- Glyphs still Classic's: arrows left and right, close, chevrons, check and cross (plain lines, they fit), the named views' remove button.
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/g`. Contrast: `python3 /root/look-scratch/contrast/new.py` (reads the themes in look-handoff).

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. The gold outline of a configured dimension (`0xffc20e` in sketch.rs) is a fixed colour; it shows in both themes.
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- See item 7 above. This file: `git checkout --detach origin/main` in look-notes, commit it by name (never `-a`: `f81dbc1b89` put design's handoff back to an older version that way), land, back to `pics/u4`.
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
