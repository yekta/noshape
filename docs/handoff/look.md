# look: handoff (2026-12-25, 13:55 UTC)

Owns the icons, the 3D view's look and the view cube, and the new look of Documents, Preferences, company settings, history, releases, Feature Studio, section view, Isolate, the analysis panels, tool search, shortcuts, help
(docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`). The new look shows only with `NOSHAPE_THEME=light|dark`; Classic is to stay v0.4.111's, pixel for pixel.

**Lead's orders that hold (25 Dec):**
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

**What filled the context from 13:24 to 13:54 (72k to 234k):** no picture was read. About 255,000 characters of command output did it: whole stretches of Rust read at up to 260 characters a line (version dialogs, both tool searches and their tests, the dialogs with large titles), the
list of every shared helper in crates/ui (21,000 alone), this file (14,000) and two full diffs after scripted edits. From now on: `grep -n` first, then at most 40 lines cut at 160 characters; `git diff --stat` instead of the diff.

## Done: look-screens (`e38c0a655d`) and look-narrow (`eef78eec2b`) are on main

Worktree look-next, its copies on both Macs and the three old tags are removed. **On spark `~/agents/look-next` stays: the picture ticket builds look-panels' source there** (same path, so only what changed compiles); remove it once look-panels has landed.

## NOW 1: look-panels (`1bf20c02fb`, 10 commits on design's `765735adf4`), not queued to land

New look only, Classic's branches kept. It lands after design-screens, which was not on main at 13:32: then rebase on main, land. In it:
- Section view, Isolate, the analysis panels, Draft, Flatten in the Mate dialog's layout; system check's even rows; Preferences' header; the release dialog's button heights; merge and restore dialogs.
- Tool search in Part Studio and assembly (`crates/ui/src/finder.rs`): one ground, one margin, `pane_margin()` off the window's edge, no line between the list and the text. About (`about.rs`, `compact`): as tall as its text, the version under the name.
- Titles that dialogs drew themselves: `os_ui::modal_words`, `os_ui::modal_cross`, `noshape_ui::modal_word`, `modal_top` (versions, publish, merge, workspace protection, revision history, release candidate, add items, configuration IDs, input propagation, visibility
  conditions, Properties, Instance properties, FeatureScript notices).
- New tests: `the_new_looks_about_is_as_tall_as_its_text`, `the_tool_search_keeps_the_cards_margin`.

**Checks:** clippy clean on eight crates at `c6c099b99f` (`pc.finished`). Tests of app-core, release-ui, history-ui, preferences-ui and noshape passed at 13:32 (`pd.finished`); the source was sent as that run started, so its last small commit may not be in it. Style guard passes.
**Running:** unit `look-pe2` on ymini2: clippy on all ten changed crates, tests of ui, part-studio-ui, assembly-ui, feature-studio-ui, variable-studio-ui -> `pe.finished` (no output yet at 13:54). The tool search's new test has not run yet.

## NOW 2: the pictures, one ticket on spark (unit `look-chain6`, waits behind qa's until about 16:20)

The ticket `ns` lies in `~/.slot-aside-qa` and comes back by itself; never move it by hand. No new picture was taken yet. In the ticket, in this order:
1. `jobs-ns.txt`, 14 jobs with `s6`: Compare (`u12`), narrow windows (`u-min`: s-tb-sketch, s-tb-asm, s-ver-filter-types, s-ver-restore-confirm), the workflow window in Classic (`clu1` against `clu2`) -> `ns.finished`, `win/ns`.
2. `before-pn` builds look-panels as `bin/s7` (its output: `pn.before`). `sy7.sh` sends the newest source and lists; run it again after every commit, until the ticket starts.
3. `jobs-pn.txt`, 258 jobs with `s7`: 33 scenes in light and dark (`p7`), most also at 900 x 560 (`p7-min`), then Classic against v0.4.111 (`clu1`, `clu2`) -> `pn.finished`, `win/pn` (unit `look-colpn` fetches it).
The ticket ends after 1150 s: what is cut off are the last Classic pictures; run those again in a ticket of their own.
- Then: `python3 ccmp2.py ns` and `ccmp2.py pn` (Classic; dark must be really dark); crops at 200 % of the new look's; Compare with `python3 keep.py doc-versions-tabs win/ns/u12/{light,dark}/s-ver-compare-no-differences/04.png /root/lead-scratch/design/show-compare-{light,dark}.png`; the others as show-<screen>-{light,dark}.png; the message to the lead.

## My screens and their state

| Screen | State |
|---|---|
| Documents, shortcuts, custom properties, numbering, Feature Studio and its search, release settings, workflow, history | on main; pictures shown or taken by the lead |
| Compare | on main with the readable blue row; picture to be taken again (NOW 2) |
| Section view, Isolate, analysis panels, tool search, About, system check, merge and restore, workspace protection, publish, version Properties, configuration dialogs, revision history, release candidate | in look-panels; no picture yet (NOW 2) |
| Release dialog, Preferences | small changes in look-panels; `show-release`, `show-prefs`, `show-prefs-dialog`, `show-prefs-keys` to be taken again with `s7` |
| Help window | clean in crops at 200 % (900 x 560, light); not shown yet |
| Create version | title changed in look-panels; not judged |
| Empty history | on main; `show-history-empty` is from 24 Dec 22:02 |
| Icons, 3D view, view cube | on main; nothing open but the list below |

Not done: Compare's document names are still 18 px (`compare_mode.rs`), left so that its picture shows main.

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

- look-panels (branch `agent/look-panels`); look-notes only for this file: `git checkout --detach origin/main` there, commit it by name (never `-a`), land. Three is the limit.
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
