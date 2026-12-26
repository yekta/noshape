# look: handoff (2026-12-26, 06:30 UTC)

Owns the icons, the 3D view's look and the view cube, and the new look of Documents, Preferences, company settings, history, releases, Feature Studio, section view, Isolate, the analysis panels, tool search, shortcuts, help
(docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`). The new look shows only with `NOSHAPE_THEME=light|dark`; Classic is to stay v0.4.111's, pixel for pixel.

**Lead's orders that hold (25 Dec):**
- **A stopped change is out only when the land queue's log says so** (`land.sh --status`), never because its content looks cancelled out (the lead, ~20:58).
- ~19:42: pictures only as crops of at most 800 x 600, never whole 200 % windows or whole sheets; at most 40 lines of output per command (334k after 25 minutes).
- 13:54: after the compaction read a picture only when a script has shown that it changed (`ccmp2.py`, `keep.py`); then crops of the changed place.
- 13:24: one message with the paths once Compare, the narrow windows and look-panels are checked at 200 %, light and dark.
- Every page at 200 %, light and dark, all four edges and every line, before a picture goes out; rule "No divider next to a card" (docs/DESIGN.md). Pictures are whole windows. Look at crops, not at whole pictures.
- In every narrow pane, at the smallest width, fields and buttons stay inside; send the paths after.
- An icon or word that doesn't fit whole is hidden, never drawn half.
- Shared fixes go into the shared components (crates/ui, app-core's `ui.rs` and `os_ui.rs`), not into one screen. Design hears which commit has them; it was over 200k, so the lead passes on `/root/lead-scratch/design/note-look-to-design.txt`.
- spark (the user's machine): replays, pictures and the builds they need, one job at a time in its queue, 5 apps, at most 40 min; if it stops answering, start nothing and tell the lead. Checks on ymini and ymini2, never the same twice. vibe2 only for the land queue.
- While I work the turn ends with waits in the background; at most 40 lines per command.
- `bin/s3` on spark (= `5cb2a399c2`): design's Classic compare reads it; leave it until design says it is done. `bin/s11` is the picture app, the old `s2` to `s10` are deleted. Never call `~/bin/slot --list` there: it queues itself as a job.
- Never wait for the lead; end the turn at 180k. Read crops of what is suspect, never whole pictures (sessions reached 331k and 246k).

**Context:** `grep -n` first, at most 40 lines cut at 160 characters, `git diff --stat` instead of the diff; a picture only when a script has shown that it changed.

## NOW 1: order of the lead, 08:46
Land `agent/look-view` and `agent/look-rules` when their tests, pictures and Classic compare are clean, by 12:30 if possible (17:00 cut); then `agent/look-light`. Before/after pictures at 200 %, light and dark, of the same part.
On main: icons (217), two tones, drag marks. Nothing of mine is in the land queue. My copies on vibe2 are deleted.

Units (don't start again; a result is there when its file is; background waits die after 2 h, units don't), all in `/root/look-scratch`:
- **look-b18**: 66 plays of look-view (app `bin/s14`), waits for spark's slot -> `vw.compared`, `vw.cmp`, pictures `win/vw/`.
- **look-lr** (ymini): look-rules clippy and tests -> `lr.finished`. **look-lrb**: its app `bin/s16`, then plays `lr` -> `lr.cmp`, `lr.compared`.
- **look-ltc**: look-light's app `bin/s15`, then plays `lt` after b18 and lrb -> `lt.cmp`, `lt.compared`.
- **look-ml1** (ymini2, `ml.sh L1 bench`): look-light's 3D view drawn by the Mac's GPU -> `shots/L1`, frame times in `ml-L1.log`. **look-lt2** behind it: tests and clippy -> `lt2.finished`.

## NOW 2: `agent/look-view` (worktree look-view, 8 commits): every colour of the 3D view from the theme
- Tests and clippy green. Left: look at the changed pictures at 200 %, judge the Classic compare, rebase, land first.
- Known differences of main against v0.4.111, not mine: toolbar dropdown rows 36 px, fewer automatic Verticals, a hover that no longer stays.
- Left typed on purpose: the analyses' colour scales, the purple of an assembly context's references, zebra stripes.

## NOW 3: `agent/look-rules` (worktree look-notes, `3a14ebcb76`): heights, corners and popups of my screens
- Rebased on design's sizes. Look at the release dialog's people popup (may sit 1 px off its field) and the history rows (48 / 32) at 200 %.
- Tell design about shared code when it lands: `search_end`, `page_key`, `start_head`, `close_box`, `tall_tabs`, `lane_name`, `name_chip`, `bar_edge`; it knows `under`, `over`, `popup_under_right`.

## NOW 4: `agent/look-light` (worktree look-panels): new look only
- Parts lit from the upper left like the cube (first commit: clippy and all tests of five crates green, 08:46).
- The ground shadow has a narrow dark part where a part touches the ground (`contact` in `[view3d.light]`, second channel of the same map).
- The view cube's names are a quarter larger, long ones shrink to the face's flat part (`solid_cube::name_size`); its outline is one shape.
- A hovered or picked part's outline had hard steps: smooth now (`hover_outline.wgsl`, `smooth_band`), five reads a pixel as before away from it.
- Plane names have 8 px of room on both sides. The part edges were looked at 8 times enlarged: smooth and even, left alone.
- Spark's pictures never show the ground shadow (software renderer): judge it in `shots/L1` (before: `shots/t3`).
- Conflicts with look-view in one place of `view_look.rs`: rebase after look-view is on main. Frame times: not slower than before, compare with docs/VIEW3D-LOOK.md "Speed".

## NOW 5: waits for design
- Until design says they are on main: `pane_switch` (release_add_source.rs, fs_import.rs), `take_out` (release_dialog.rs, release_workflow.rs). design takes `past(..)` out of ui/src/drop.rs; I leave that file alone.
- After design-screens: Section view, Draft, Flatten and the analysis panels from `agent/look-panels` (`75ed520661`), rebased, with tests, pictures and a Classic compare; the update card's small buttons, the notices button's ring, concentric tiles.
- design has the dark drawing toolbar. For design: in dark a disabled button is lighter than an enabled one (`#333336` against `#2c2c30`).
- Clean-up: branch `parked/look-rules-0826`; on spark `~/agents/look-next` once the pictures are approved; `bin/s3` stays until design is done with it.

## My screens and their state

| Screen | State |
|---|---|
| Documents, shortcuts, custom properties, numbering, Feature Studio and its search, release settings, workflow, history | on main; pictures shown or taken by the lead |
| Compare | on main with the readable blue row; picture to be taken again (run si) |
| Section view, Isolate, analysis panels, tool search, About, system check, merge and restore, workspace protection, publish, version Properties, configuration dialogs, revision history, release candidate | in look-panels; no picture yet (run si) |
| Preferences, company settings, history, releases, Feature Studio, tool search | in `11133b93ed`; pictures from run `fin` |
| Help window | clean in crops at 200 % (900 x 560, light); not shown yet |
| Create version | title changed in look-panels; not judged |
| Empty history | on main; `show-history-empty` is from 24 Dec 22:02 |
| Icons, 3D view, view cube | on main; nothing open but the list below |

For design (its list): the Custom tables panel is still square and flush with the window's right edge; Measure's row at the card's edge and dropdowns without a fill (in the note).

A run can play first in another's ticket: its name in `v3/first-<other run>` (copied to spark), then `np.sh <run>` fetches it.

`~/tmp/look` on spark goes only once design is done with `bin/s3`.

- Toolbars: `toolbar_room` and `toolbar_set_gap` (shell.rs) give the fit the new look's own widths; test `the_toolbar_never_cuts_a_tool_off` (500 to 2000 px, with linked custom features too).
- **The style guard binary knows its worktree from when it was compiled**: `CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/p` in that worktree's crates/app first. On `8226090b3c` it passes.

**GitHub performance:** green on all systems after the 17:00 release of 24 Dec.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `c3.sh <name> <host> <worktree> <crates>` is clippy alone, `t3.sh` (same arguments) tests alone, `r4.sh <after> <name> <host> <worktree> "<clippy crates>" "<test crates>"` both after another run; `syncq.sh <worktree> <mac> [commits]` hands the newest source to a run that still waits in a Mac's queue. `b16.sh` (old: its worktree is gone; `v3/before-pn` builds now) built look-next on spark as `s6` (touches the changed files first, refuses a build that is the same as before); `ks.sh <run> [apps]` shoots `v3/jobs-<run>.txt` there in one ticket into `win/<run>/` and survives a dropped connection; `col.sh <run>` only fetches; a run without `done` was
cut off: run the missing jobs. `ccmp2.py <run>` writes `<run>.cmp` (second box leaves the update bar out). `sheet11.py <out> u11 <scene/nn> x y w h…` light above dark at 200 %, `pairs.py`, `small.py` overviews. design's `ground_lines.py` lists lines on the ground (dimmed studios,
dialogs' own edges, key caps are harmless). `r3.sh <after> <name> <host> <worktree> <crates>` is clippy and tests once `<after>.finished` is there (`go.finished` is); it never falls back to vibe2. `v3/sc` holds the scenes, `v3/host/job.sh` one window; names ending in `-min` run at 900 x 560.
Start everything detached: `systemd-run --unit=look-<x> -E HOME=/root -E PATH="$PATH" bash …`. land.sh takes over 10 minutes at times.

## What still shows the old look in my area (read in the code, 13:20)

- The 3D view, sketch and cube: nothing found. Fixed greys that read in both themes stay: control polygons, a sketch's dots in an assembly, a picked region's corner dots, the interfering material's red, the analyses'
  colour scales. Previews in black and white lie on white paper.
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; LOWER_STYLE_GUARD=1 CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/p`. Contrast: `python3 /root/look-scratch/contrast/new.py`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3; gloss 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; test `hovered_and_selected_show_at_once`.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- `/root/look-scratch/guard.sh <worktree>` builds and runs the style guard there.
- look-panels (on `agent/look-asm`), look-notes (on `agent/look-rules`), look-view (on `agent/look-view`): three is the most. look-next is gone; its copy on spark (`~/agents/look-next`) goes once the pictures are approved.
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
