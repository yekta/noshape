# look: handoff (2026-12-24, 16:14 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Documents page icons, sheet and sketch marks, the darker amber for lines and points in light, the assembly's colours, the Feature Studio's
icons, one frame for the value boxes over the 3D view, the named views' remove button, a configured dimension's outline as a token.

**Lead's orders that hold (24 Dec, 15:15 and later):** builds on spark or ymini; at most 40 lines of output per command; look at a contact sheet or one crop, never at each full picture; end the turn at 180k with this
file landed; never wait for the lead. Preferences lands only with a Classic compare against v0.4.111 (done, below).

## In flight

1. **In the land queue since 15:54: 12 commits up to `bccad66dc0`** (worktree look-notes; clippy passed, the queue runs the full tests). Unit `look-landed-u4` writes `landed-u4.finished` ("on main" or "FAILED"). They hold
   Preferences in the new look; `ui_script::wrap_row` (scripted scenes draw list rows as far apart as the app, 30 px, not 28: qa and psui should know when it is on main); the lead's review points: the tooltip clears the
   list's tab, "Noshape" as strong in both themes, a list that goes on fades at its end (`shell.more-height`), quiet Save buttons (`button.off`, `off-text`), check boxes 8 px from their names, a rim round plane names
   (`view3d.plane.rim`, `rim-width`; the names keep Onshape's place); the line under a related row stays inside its round corners.
2. **Two commits on top, not queued** (`pics/u4` = `parked/look-pics`): `os::dimmed` (the main button of Preferences' dialogs quiet while it can't be used; Classic dims it as before), and `view3d.light.gloss` (0.3; Classic 1):
   the shine burned pale faces out to white, seen on a flat pattern. Only the shader's `soft_fragment` changed. No clippy or tests yet for these two.
   Unit `look-seq7` builds them on spark as `v5` (`b-v5.finished`) and shoots `v3/jobs-vn.txt` (`vn.finished`, pictures in `win/vn`): lk-flat and lk-show 2x in light and dark, flange and docs-labels in Classic.
   Next: judge the shine in one crop (flat pattern: the right flange must stand off the background; the flange part: its roundings still catch light; else change `gloss`), copy `win/vn/showx2/<theme>/lk-show/04.png`
   over `show-part-<theme>.png`, link `win/<x>/clu1` to `win/cb/clu1` and `clu2` to `win/vn/clu2` and run `ccmp.py <x>` (the scenes not shot are listed as missing), then clippy and tests, rebase, land.
3. **Classic compare against v0.4.111** (qa's app `~/keep/qa/apps/base111` on spark, pictures `win/cb/clu1`): the 58 Preferences pictures are identical, with the queued commits and with `os::dimmed`. Documents differ only in
   clock times, version number and the footer's path; the flange in one pixel by one step, as main does without my commits.
4. **The red part in the 3D view was a broken build,** not the code: a killed compile had left stale objects behind. A clean build of the same commit is right. So never stop a compile, and check the pixel at 940,470 of
   `lk-show/01.png` (light about 167,169,171) after a build.
5. **Pictures, in `/root/lead-scratch/design/`, whole window, `-light` and `-dark`.** Final: `show-rows`, `show-extrude`, `show-menu`, `show-sketch`, `show-asm`, `show-docs`, `show-prefs`, `show-prefs-keys`, `show-prefs-dialog`,
   `look-states`, `look-cube`. `show-part` is good but has the old shine: replace it after 2. `show-gap` is older than the review's fixes; `show-rows` shows the same thing and replaces it.
   Looked at as sheets and clean: design's scenes, the 83 tool, Feature Studio and drawing pictures, a hovered mate, the flat pattern but for its shine, the merge dialog.
6. **Clean up:** `~/tmp/look` on vibe2 is gone. `~/agents/look-notes` there (7.7 GB) is the land precheck's warm folder: remove it after the second land is queued. On spark `~/tmp/look/bin` holds v3, v4 and v5: keep the last.
7. **GitHub performance:** unit `look-gh-main` writes `gh-main.finished` after the release (`perf.yml` runs when a Release run completes). Its last run, 51463304602: Linux failed, Windows cancelled at 90 min. Red: the
   next cause.
8. **For design:** the disabled ✓ of feature dialogs (`accept_box`) and about 10 dialogs that dim their main button by hand (`opacity(0.4)` round `os::primary_button`) still look louder than the page's quiet buttons; `os::dimmed`
   is there for the latter once 2 is on main. Drawings, Feature Studios, history and releases are design's list, so I stay out of them.

**How to run, `/root/look-scratch`:** `v4b.sh <bin>` builds look-notes as checked out on spark into `~/tmp/look/bin/<bin>` (log `b-<bin>.log`); `v4.sh <run>` shoots `v3/jobs-<run>.txt` there (3 apps) into `win/<run>`;
`seq7.sh` does one after the other. `v3/sc` holds the scenes, `v3/host/job.sh` one window. Pages are 992 px tall on a 1000 px display: crop them. `flange.noshape` with `flange.xdo` is the app without a script.
`wake.sh <name>...` waits for the first `<name>.finished`; `landed.sh <sha> <worktree> <name>` writes one when a land is on main or failed; `r3.sh start <name> <host> look-notes <crates>` is clippy and tests
(`touch start.finished` first). The land queue runs clippy and the full tests itself, so with ymini and spark busy go straight there.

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
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3; gloss 0.3 when item 2 lands.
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
