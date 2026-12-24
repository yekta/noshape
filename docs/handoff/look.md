# look: handoff (2026-12-24, 17:45 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Preferences, the lead's review points; since 17:24 also the shine fix (`view3d.light.gloss`), `os::dimmed`, the preview slider in dark and Classic's
unused gloss (`38304dd36f`). Their pictures (`show-*`, `state-*`, `look-states`, `look-cube` in `/root/lead-scratch/design/`) are final and the lead has seen the state sheet.

**Lead's orders that hold (24 Dec, 15:15 and later):** builds on spark or ymini; at most 40 lines of output per command; look at a contact sheet or one crop, never at each full picture; end the turn at 180k with this
file landed; never wait for the lead. Preferences lands only with a Classic compare against v0.4.111 (done, below).

## NOW: screens taken over from design (lead, 24 Dec, 17:05)

"Isolate's panel and slider, the command palette, the section and analysis panels, Feature Studio, history (versions, branches, compare) and releases." design keeps drawings, the assembly and the shared parts in `crates/ui`; use its
components, and ask it for a missing one. Per screen: light and dark, 2 px drawn gap without dead space, instant hover and selected, Classic unchanged (compare against v0.4.111 before it lands), full-window pictures
`show-<screen>-{light,dark}.png` in `/root/lead-scratch/design/`, names to the lead. Builds on ymini, ymini2 or spark.

**Code:** worktree `look-screens`, branch `agent/look-screens` = `parked/look-screens` (`d3e02bc0da`), 4 commits on design's `parked/design-corners` `8e41f44a6b`. It can land only after design's Classic branch and corners are on main; then
rebase onto main. No picture of it has been looked at yet. First pass, written:

- **History, compare, merge:** version, change and branch rows, the branch menu and Properties' tree are `pane_line`; workspace chips a soft fill of their lane's colour (`lane_chip`, new token `opacity.soft`; in dark they had light text on
  light); filter panel's fields filled; nine more colours in `[bridge-hex]` (compare's rows and code marks kept light's in dark).
- **Releases:** Add dialog's tree, picked items, version graph and drafts are `pane_line`; config options and check boxes; Company settings stands on Preferences' page (`page_ground`, `page_bar`, `page_side`, `page_sheet`, `start_nav`).
- **Feature Studio:** notices, search, import and outline rows; toolbar tools `pane_tool`.
- **Isolate:** the settings in a body with a dialog's room, slider within it, filled type field. **Analysis panels:** selection fields `pane_picks`, tabs, flip buttons `pane_flip`, ✓ and ✕ as in dialogs, `pane_form` for the room.
  **Tool search (the command palette), Part Studio and assembly:** rows `pane_line`. **Section panel:** design had done it (`ui/src/section.rs`), nothing changed.
- New helpers in `crates/ui/src/pane.rs`: `pane_line`, `pane_tool`, `pane_form`, `pane_picks`, `pane_flip`. design was told I would ask for shared pieces instead of adding them: tell it about these five.

**Runs, all detached (`systemctl is-active look-<unit>`), results in `/root/look-scratch/`. Start none twice:**

| Unit | Host | What | Log, result |
|---|---|---|---|
| (ended) | ymini | clippy of theme, ui, app-core, history, release, feature-studio, part-studio and assembly-ui: exit 0 at 17:39, before the last commit (`pane_tool`), which nothing has compiled yet | ck3.log, ck3.finished |
| tt1 | ymini, queued | clippy and tests of theme, ui, history, release, feature-studio, app-core, copied there before the last commit | tt1.log, tt1.finished |
| b1 | spark, build queue | the app, `~/tmp/look/bin/s1`; the newest files were copied there before it began | b-s1.log, b-s1.finished |
| relink | here | points `bin/cur` on spark at s1 when b1 ends (until then design's app `2cf9de085e`) | relink-s1.finished |
| s0 | spark, slot ticket of 17:15 | 212 windows, 3 at a time: 53 scenes with `bin/cur` in light and dark, and with v0.4.111 (`~/keep/qa/apps/base111`) in both Classic themes | s0.finished; pictures come to win/s0/s0/light, dark and win/s0/clu1/classic-* |
| gh-main | here | GitHub's performance run after the 17:00 release | gh-main.finished |

If s0 ran before b1 was done, its light and dark pictures are the old state: shoot again (`v5.sh <run>`, which takes a slot ticket).

**Then:**
1. `tt1` red or `b1` failed: fix, `touch -c` files edited during a build. part-studio-ui and assembly-ui still need their tests, all crates a clippy run of the last commit.
2. Look at the pictures as contact sheets: `python3 /root/look-scratch/sheet.py s0 light out.png <scene>[:NN] …` (scene without `s-`; NN is the step's number from 1, default the last; many scenes end by closing the dialog, so name the step.
   `v3/mk.py` makes the scenes and prints each one's steps from 0). Not judged yet: compare's blue and red bars on rounded rows, merge table's stripes, Isolate's legend track, the notices' ✕, measured values' lines, release dialog's bands.
3. Classic compare: jobs with s1 as `clu2` in `classic-light` and `classic-dark` (as `v3/jobs-c0.txt` with the other binary) into the same run folder, then `ccmp.py`.
4. Final pictures, names to the lead, land after design's branches. Then remove s1, `cur`, the copies on spark and ymini, and the worktree.

Until 17:12 my picture runs on spark took no slot ticket (`v4.sh`); from now on only `v5.sh`.

**GitHub performance:** the last run seen, 51463304602: Linux failed, Windows cancelled at 90 min. Red: the next cause.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `v6b.sh <bin>` builds look-screens as checked out (`v4b.sh`: look-notes) on spark into `~/tmp/look/bin/<bin>` (log `b-<bin>.log`); `v5.sh <run>` shoots `v3/jobs-<run>.txt` there (3 apps) into `win/<run>`;
`seq7.sh` does one after the other. `v3/sc` holds the scenes, `v3/host/job.sh` one window. Pages are 992 px tall on a 1000 px display: crop them. `flange.noshape` with `flange.xdo` is the app without a script.
`wake.sh <name>...` waits for the first `<name>.finished`; `landed.sh <sha> <worktree> <name>` writes one when a land is on main or failed; `r3.sh start <name> <host> look-notes <crates>` is clippy and tests
(`touch start.finished` first). The land queue runs clippy and the full tests itself, so with ymini and spark busy go straight there.

## What still shows the old look in my area (read in the code, 13:20)

- The 3D view, sketch and cube: nothing found. Fixed greys that read in both themes stay: control polygons, a sketch's dots in an assembly, a picked region's corner dots, the interfering material's red, the analyses'
  colour scales. Previews in black and white lie on white paper.
- Print and Download image in dark put the view on white paper, so light sketch lines should vanish there. Read in the code only, Classic dark looks the same; not checked in live.
- Glyphs still Classic's: arrows left and right, close, chevrons, check and cross (plain lines, they fit).
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; LOWER_STYLE_GUARD=1 CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/g`. Contrast: `python3 /root/look-scratch/contrast/new.py`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3; gloss 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- look-screens (code, above) and look-notes (only for this file): `git checkout --detach origin/main` in look-notes, commit it by name (never `-a`: `f81dbc1b89` put design's handoff back to an older version that way), land, back to `pics/u4`.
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
