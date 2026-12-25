# look: handoff (2026-12-25, 23:17 UTC)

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
- `bin/s3` on spark (= `5cb2a399c2`): design's Classic compare reads it; leave it until design says it is done.
- Never wait for the lead; end the turn at 180k. Read crops of what is suspect, never whole pictures (sessions reached 331k and 246k).

**Context:** `grep -n` first, at most 40 lines cut at 160 characters, `git diff --stat` instead of the diff; a picture only when a script has shown that it changed.

## NOW 1: my screens, one commit on main: `9ee34acf53` (branch `agent/look-split`, worktree look-panels), not queued to land yet
Preferences, company settings, history, releases, Feature Studio and tool search with shared parts and the theme's steps, without design's branch (the lead's order, ~21:45: land what doesn't wait
for design, split it if a part stands alone).
- Clippy clean on 12 crates (`ls1`, 22:32). That run's copy was refreshed by hand while it waited; land.sh runs clippy once more. Tests `lt1` of the same crates run on ymini2.
- App of this commit on spark: `~/tmp/look/bin/s10`. One ticket there plays `fin` (20 jobs, 200 %, light and dark: Preferences, export rules, company, history, release candidate, revision
  history, Feature Studio compare, tool search, Documents `ds-docs`, section view), then `hc1` and `hc2` (Classic against v0.4.111). One background script fetches all three and prints what differs.
- Classic with the older app `s9` was clean in both halves (pictures in `win/hc1-s9`, `win/hc2-s9`): only a temporary folder's name (y 973 to 984, or 1061 to 1072), a clock's minute and a blinking text cursor differ.
- **Then:** `lt1` green and Classic clean -> `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` in look-panels. `fin` in crops at 200 % (cut shadows, dividers touching cards, uneven rounding), whole windows
  saved with `keep.py`, and one message to the lead with the paths, light and dark, of Preferences, company settings, history, releases, Feature Studio and Documents. **These pictures come before the icons.**
- Tell the lead with them: the one wanted Classic difference, Search history's filter lists open under their field, as live.
- Look at what was mended and not yet seen: the room above Preferences' section names (`section_gap`, was 24 to 46 px), its library table's indent, the orange mark of a changed release field (`field_mark` follows the
  round corner), the release table's cells under their names, Modified over its times, tool search's rows and key chips (`finder_row`, `finder_keys`).
- When landed: remove worktree look-next (made only to build for spark), then the copies `~/agents/look-next` on spark and vibe2 and `~/noshape-host/agents/look-panels` on ymini2 once nothing needs them.
## NOW 2: the icons (rules: docs/DESIGN.md "Icons", read them again first)
The lead's orders of 25 Dec, ~23:13, in its words:
1. "Third tone: yes, merge secondary-line into secondary, redraw none; the scrollbar's hover, the empty pages' art and the release links get a token of their own with
   today's value. Its own small land, with the Classic compare."
2. "The 18 have changed again (n20.py, n21.py) and are being reviewed. **Don't queue at 23:45: wait for my word.**"
3. "The user is angry about uneven rounding, so new rule: no icon picture goes to them before an independent reviewer and corners.py have passed it. Do this with your 58:
   run /root/lead-scratch/icons7/corners.py over them (along a gap both edges must be round or both sharp); copy n20.py's way: rp() with exact arcs and a radius per corner,
   fine() for the outlines (3 decimals, snapped, no facets), dark 1.1 inside, the pale edge around it 2.1, an inner bend 2.1 on BOTH edges, everything within 3..21, gap 1.00
   measured from both edges; one block for all (B0), kinks at 6.6; then start a fresh subagent as a strict icon designer who hasn't drawn them; give it pictures at 480 px per
   icon, the rules and the user's words from DESIGN.md "Icons", fix everything it finds, and repeat until it says GO. Then send me the sheet. The assembly's 26 come after that,
   the same way."
4. "Screens' pictures and look-panels as you planned."

State:
- **Third tone:** branch `agent/look-twotone` (`3a78445f83`, pushed) does exactly this with the new token `icon.quiet`. Not compiled, no test run, no Classic compare, not queued.
- **The 18:** not queued; the 23:45 timer is stopped. When the lead says so: worktree look-notes, new branch from origin/main, copy the files the lead names into
  `crates/app/assets/icons/flat`, look at 16, 20 and 24 pt in both themes (`tools/icongen/sheet.py`), compare by `md5sum` right before queuing, land alone.
  Branch `agent/look-icons18` is an old copy: don't use it.
- **The 58:** first version in `/root/look-scratch/f56` (`final/*.svg`, `features58.png`; scripts `p1.py` to `p7.py`, on `n15.py`). `go.sh p7 l|d` draws, `gap.py` measures gaps from the dark
  edge only, `cor.py` corners, `sheet.py` the sheet (Python: `/root/look-scratch/icons-venv/bin/python3 -B`). Not yet by the new rule: not run through corners.py, outlines are
  facets with 2 decimals, several reach past 3..21 (Edit curve, Isoparametric, Bridging and Routing curve, Fill's sheet), no reviewer has seen them.
- **Assembly:** 23 drawn the same first way (`f56/a1.py`, `a2.py`, `final-assembly`, `assembly23.png`); undo, redo and update are left as they are. Only after the 58.

## NOW 3: waits for design's branch (`agent/look-panels`, `75ed520661`)
Section view, Draft, Flatten and the analysis panels (`section_dialog.rs`, `draft_tool.rs`, `flatten_tool.rs`, `analysis_tools.rs`) draw their picks with design's pick boxes (`query_x`, `result_box`,
`result_row`), so `9ee34acf53` keeps main's files. When design-screens is on main: take these four files from `agent/look-panels`, rebased, with tests, pictures and a Classic compare. Then my screens onto
design's five sizes (only `room`, `item_height`, `text_step` change), popups with a fixed `top` onto `menu_gap`, the update card's small buttons, the notices button's `focus_ring`, concentric tiles.
- design knows (its handoff has it): where we overlap it takes my side, except `popup_bar`, `inset`, `seam` and `centred_title`; and its field fill no longer covers Feature Studio's code (`2640c0b4da`, not compiled when told).
- List of things drawn twice: `/root/lead-scratch/design/drawn-twice-look.md`, points 1 to 16.
Landed since the last handoff: `4c226d73` (shadows, title bar, Documents' icons), its worktree and copies are gone.
## My screens and their state

| Screen | State |
|---|---|
| Documents, shortcuts, custom properties, numbering, Feature Studio and its search, release settings, workflow, history | on main; pictures shown or taken by the lead |
| Compare | on main with the readable blue row; picture to be taken again (run si) |
| Section view, Isolate, analysis panels, tool search, About, system check, merge and restore, workspace protection, publish, version Properties, configuration dialogs, revision history, release candidate | in look-panels; no picture yet (run si) |
| Preferences, company settings, history, releases, Feature Studio, tool search | in `9ee34acf53`; pictures from run `fin` |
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
- look-panels (now on `agent/look-split`), look-next (detached, only for spark's build); look-notes for this file and small lands of its own: `git checkout --detach origin/main` there, commit it by name (never `-a`), land. Three is the limit.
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
