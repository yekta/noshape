# look: handoff (2026-12-25, 08:08 UTC)

Owns the icons, the 3D view's look and the view cube, and the new look of Documents, Preferences, company settings, history, releases, Feature Studio, shortcuts, help (docs/DESIGN.md; briefs in
`/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`). The new look shows only with `NOSHAPE_THEME=light|dark`; Classic is to stay v0.4.111's, pixel for pixel.

**Lead's orders that hold (25 Dec):**
- Every page at 200 %, light and dark, all four edges and every line, before a picture goes out; rule "No divider next to a card" (docs/DESIGN.md). Pictures are whole windows. Look at crops, not at whole pictures.
- In every narrow pane, at the smallest width, fields and buttons stay inside; send the paths after.
- **08:06: the half-cut third icon in Feature Studio's left bar: hide an icon that doesn't fit whole, never draw half of one.**
- spark (the user's machine): replays, pictures and the builds they need, one job at a time in its queue, 5 apps, at most 40 min; if it stops answering, start nothing and tell the lead. Checks on ymini and ymini2, never the same twice. vibe2 only for the land queue.
- `bin/s3` on spark (= `5cb2a399c2`): design's Classic compare reads it; leave it until design says it is done.
- Never wait for the lead; end the turn at 180k.

## NOW 1: look-screens: queued, being checked (`7c55fa4864`, worktree `look-screens` = `parked/look-screens`; 43 commits)

In the land queue since 07:33, checked in a batch of 3 since 07:53. A failure is the next task. design-screens (`a2e1596b7f`) stands on this commit and lands after it; design has my notes for its screens.
- Clippy and tests green (theme, ui, app-core, history-ui on ymini2; feature-studio-ui, start-ui, noshape on ymini with look-narrow on top).
- **kr (kb's three scenes, three plays per build): timing, no change of ours.** The section view is the same in all six plays; the two compare scenes differ between plays of v0.4.111 itself, and plays of both builds are equal at times (`krcmp.py`). The lead knows.
- **kf (Classic against v0.4.111 with the latest fixes): 30 pictures, light and dark, no difference**, the split arrow included. ka2, ka3, ks, kb before it: only the arrow, which is mended; no picture was "NOT DARK".

## NOW 2: look-narrow (worktree `look-next`, branch `agent/look-narrow` = `parked/look-narrow`, `590a8cd010`, on `7c55fa4864`; new look only)

Windows of 900 x 560: Feature Studio's toolbar (`ToolbarFit::icons_only`), its panes (at most half the window), the Import panel ends above the window's edge, the release dialog's list gives way so that its buttons show (`rc_list_h`), the left bar cuts (`rail()`),
the Section view's fields without a line (design's finding). `590a8cd010`: Documents' menus and the shortcut sheet's legend; the first try didn't work (the title bar counts the search box at its fixed width; the sheet had a legend of its own, now `shortcut_sheet::legend` for both).
Test `the_menus_stay_in_the_smallest_window`.

**Running (08:08); each writes `/root/look-scratch/<name>.finished`:**

| Name | Where | Question | Good answer |
|---|---|---|---|
| ckl | ymini | start-ui, app-core, noshape at `590a8cd010` (feature-studio-ui, release-ui, theme, ui were green in ckn, before the rebase; theme without the Section view's line) | `clippy exit 0`, `tests exit 0` |
| b16 (unit look-b17) | spark | app `s6` from `590a8cd010` | `BUILT` |
| no (unit look-nn) | spark | 48 scenes: the 26 narrow ones in dark, `s-win-shortcuts` and `s-company` in light again, Section view light and dark (`u12`), Classic of the sheet, search pane, notices and Documents | `ccmp2.py no` empty; `small2.py <out> no dark 2 <scene/nn>…`. If b16 finishes after `no` starts, the legend and Documents are still the old ones: shoot those again |
| u4, u5, kc, nv | spark (chain4) | analysis labels, snippets, diagrams, compare, PDF tab; more menus; the same in Classic; v0.4.111 narrow | at 200 %; `ccmp2.py kc` |

**Left before look-narrow is queued:**
1. The left bar's icons (lead, 08:06): `rail()` in `crates/ui/src/shell.rs`, used in `crates/app/src/workspace.rs:2287`: leave out a button that doesn't fit whole, test at 900 x 560 with the search pane open (two whole icons, no third). Classic as it is.
2. ckl green, then theme, ui and noshape once more with that change; build `s6` again (`b16.sh`), shoot `s-fs-search-pane` light and dark.
3. `no` read: dark at 200 %, Classic without a difference.
4. look-screens on main; `git fetch`, rebase, style guard (`guard/n` is look-next's, `guard/g` look-screens').
5. `systemd-run --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/land1.sh look-next lnarrow`; the sha to design, the paths to the lead.

## Pictures

Clean at 200 %, light and dark, in `/root/lead-scratch/design/` (`show-<name>-light.png`, `-dark.png`): `show-shortcuts` and `show-docs` (approved), `show-custom-properties` (lead: fine in dark), `show-numbering`, `show-release-settings`, `show-feature-studio-search` (paths sent 07:28).
Clean at 200 % in light only, 900 x 560, `/root/look-scratch/win/nn/u-min/light/`: `s-fs-search-pane/03` (but the half icon), `s-fs-notices-monitor-dropdown/02`, `s-fs-import-other-documents/03`, `s-rel-rc-edit-props/03`. The other narrow scenes are seen as an overview only. Dark: from `no`.
Left: `show-feature-studio`, `show-history`, `show-compare` are older; new ones from u4 and u5. Save with `keep.py`; when job.sh's `windows` list is empty, measure the window's edges in the picture (company settings is a window of its own, 1280 x 900, over Documents).

**Then:** when landed, remove `~/tmp/look` and `~/agents/look-*` on vibe2 and spark, the copies on ymini and ymini2, the tag `look-s1`, the worktrees look-next and look-screens. Compare job.sh with the player's dark: done, both stay (above).

- Toolbars: `toolbar_room` and `toolbar_set_gap` (shell.rs) give the fit the new look's own widths; test `the_toolbar_never_cuts_a_tool_off` (1100 to 2000 px, with linked custom features too).
- **The style guard binary knows its worktree from when it was compiled**: `CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/g` in that worktree's crates/app first. On `8226090b3c` it passes.

**GitHub performance:** green on all systems after the 17:00 release of 24 Dec.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `b15.sh` builds look-screens on spark as `s5` (touches the changed files first, refuses a build that is the same as before); `ks.sh <run> [apps]` shoots `v3/jobs-<run>.txt` there in one ticket into `win/<run>/` and survives a dropped connection; `col.sh <run>` only fetches; a run without `done` was
cut off: run the missing jobs. `ccmp2.py <run>` writes `<run>.cmp` (second box leaves the update bar out). `sheet11.py <out> u11 <scene/nn> x y w h…` light above dark at 200 %, `pairs.py`, `small.py` overviews. design's `ground_lines.py` lists lines on the ground (dimmed studios,
dialogs' own edges, key caps are harmless). `r3.sh <after> <name> <host> <worktree> <crates>` is clippy and tests once `<after>.finished` is there (`go.finished` is); it never falls back to vibe2. `v3/sc` holds the scenes, `v3/host/job.sh` one window; names ending in `-min` run at 900 x 560.
Start everything detached: `systemd-run --unit=look-<x> -E HOME=/root -E PATH="$PATH" bash …`. land.sh takes over 10 minutes at times.

## What still shows the old look in my area (read in the code, 13:20)

- The 3D view, sketch and cube: nothing found. Fixed greys that read in both themes stay: control polygons, a sketch's dots in an assembly, a picked region's corner dots, the interfering material's red, the analyses'
  colour scales. Previews in black and white lie on white paper.
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; LOWER_STYLE_GUARD=1 CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/g`. Contrast: `python3 /root/look-scratch/contrast/new.py`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3; gloss 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; test `hovered_and_selected_show_at_once`.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- look-screens and look-next (branch `agent/look-narrow`), both above; look-notes only for this file: `git checkout --detach origin/main` there, commit it by name (never `-a`), land. Three is the limit.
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
