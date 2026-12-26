# look: handoff (2026-12-26, 00:56 UTC)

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

## NOW 1: queued to land (`land.sh --status` in each worktree)
- **Screens `130b0d3252`** (`agent/look-split`, status in look-panels), queued 26 Dec 00:02; the queue runs the tests (none by hand since the rebase).
- **The 18 feature icons in their final form `194d7b1c`** (`agent/look-feature18`, status in look-notes), queued 00:39; equal to `/root/keep/lead/icons-final/*.svg`.

## NOW 2: my screens' pictures
- `fin` (`/root/look-scratch/win/fin/p8x2/{light,dark}/<scene>/NN.png`, 3200 x 2000) is looked through in both themes: sound but for four insets, mended in `f6ee0d6973` (`agent/look-drop`, look-panels:
  `noshape_ui::under_name`). The Classic compare of the screens (`hc1`, `hc2`) shows no difference but the blinking caret.
- Waiting on spark as one ticket: `dg` (the drag marks' eight) with `fin2` (the 14 whose insets changed) inside it, app `bin/s12`; then `hd`, the Classic compare of `s12` with v0.4.111 (`hd.cmp`).
- Then: look at 200 %, whole windows with `keep.py`, ONE message to the lead with the paths, light and dark, of Preferences, company settings, history, releases, Feature Studio, Documents, Create version, empty history.
- For design (it is over 200k): in dark a disabled button is lighter than an enabled one (`#333336` against `#2c2c30` on `#232326`; Apply and Close in the release review); in light it is `#eeeeef` against `#f3f3f4`.
- **Two-tone** `agent/look-twotone` (`beaab9061e`): clippy green, tests `2t-t` wait on ymini2; green and Classic clean, then land alone.
- **Drag marks** `agent/look-drop` (`b457739ba2`, then the insets): compiled on spark; clippy `dr-c`, tests `dr-t` wait on ymini2 (`dr.sh`; the copy there has the insets too). Pictures and `hd` clean, then land.

## NOW 3: the 58 icons: GO from an independent reviewer (00:53, no MUST left); committed, not queued
- `agent/look-58` (`63ad47b256`, look-notes, on the 18). The sheet went to the lead at 00:54: `/root/look-scratch/for-lead/features58.png`. On the lead's yes: `land.sh` from look-notes.
- **The assembly's 26 are not mine any more** (the lead, 00:35: the Blender agent draws them); my drafts stay in `g58/outa`.
- Rules: docs/DESIGN.md "Icons" with "Balance of the block icons" (lines cut out of a dark piece 1.5 wide, neat numbers, dark about half), `/root/keep/lead/icons9/notes.md` for the block. In doubt model it in Blender (`model.py` there).
- Generator `/root/look-scratch/g58`: `t5.py` (over `t4.py`, `t3.py`, `t2.py`, `t1.py`; about 25 s) writes the 58 to `out/`; Python `/root/look-scratch/icons-venv/bin/python3 -B`. `D=<folder> bash pics.sh <px> <cols> <out.png> <l|d> <names>`
  draws a sheet, `sheet.py` the lead's, `chk.py <files>` measures gap and frame, `/root/keep/lead/icons7/corners.py` the corners; names in `/root/look-scratch/f56/p7.names`; the reviewer reads `mixb/` and `rvd/`.

## NOW 4: waits for design's branches
- Section view, Draft, Flatten and the analysis panels (`section_dialog.rs`, `draft_tool.rs`, `flatten_tool.rs`, `analysis_tools.rs`) draw their picks with design's pick boxes: take these four files from `agent/look-panels`
  (`75ed520661`), rebased, with tests, pictures and a Classic compare, when design-screens is on main.
- When design says `agent/design-scale` is on main: `/root/look-scratch/after-design-scale.txt` (five popup lists onto `popup_under`, history's rows and the menu rows of release-ui and start-ui onto `xs/sm/md/lg/xl`; until
  then no newly typed heights there), the update card's small buttons, the notices button's `focus_ring`, concentric tiles.
- List of things drawn twice: `/root/lead-scratch/design/drawn-twice-look.md`, points 1 to 17 (17: the drag marks).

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
- look-panels (on `agent/look-drop`), look-notes (on `agent/look-58`), look-next (on `agent/look-handoff`, for the handoff and spark's builds). Remove look-next and its copies (`~/agents/look-next` on spark and vibe2) when no build uses it.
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
