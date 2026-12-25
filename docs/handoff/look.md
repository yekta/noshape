# look: handoff (2026-12-25, 09:55 UTC)

Owns the icons, the 3D view's look and the view cube, and the new look of Documents, Preferences, company settings, history, releases, Feature Studio, shortcuts, help (docs/DESIGN.md; briefs in
`/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`). The new look shows only with `NOSHAPE_THEME=light|dark`; Classic is to stay v0.4.111's, pixel for pixel.

**Lead's orders that hold (25 Dec):**
- Every page at 200 %, light and dark, all four edges and every line, before a picture goes out; rule "No divider next to a card" (docs/DESIGN.md). Pictures are whole windows. Look at crops, not at whole pictures.
- In every narrow pane, at the smallest width, fields and buttons stay inside; send the paths after.
- An icon or word that doesn't fit whole is hidden, never drawn half.
- Shared fixes go into the shared components (crates/ui, app-core's `ui.rs` and `os_ui.rs`), not into one screen. Design hears which commit has them; it was over 200k, so the lead passes on `/root/lead-scratch/design/note-look-to-design.txt`.
- spark (the user's machine): replays, pictures and the builds they need, one job at a time in its queue, 5 apps, at most 40 min; if it stops answering, start nothing and tell the lead. Checks on ymini and ymini2, never the same twice. vibe2 only for the land queue.
- `bin/s3` on spark (= `5cb2a399c2`): design's Classic compare reads it; leave it until design says it is done.
- Never wait for the lead; end the turn at 180k. Read crops of what is suspect, never whole pictures (this session reached 331k).

## NOW 1: look-screens (`071660ff54`, worktree `look-screens`; 44 commits): fixed, must be queued by 10:15 for 17:00

It failed at 09:24 on `ctrl_a_takes_every_row_…` (start-ui). The cause was mine, not the load: `run_in_each_theme` (ui-test-support) starts the test program again, and the child made its documents folder inside its
parent's, where a Documents test running beside it listed it as a row. `071660ff54` gives the child folders of its own; test `a_themes_process_keeps_its_folders_out_of_the_others`.
- Unit `look-rep`: start-ui's tests 20 times, both crates' clippy and the support crate's tests, on ymini (2nd in line there, right after core-regr): `/root/look-scratch/rep.log`, `rep.finished`.
- Unit `look-landscr` (`landscr.sh`) queues it by itself once `rep.finished` is there, **or at 09:55 even if the runs haven't ended**; a red run seen by then stops it. Result in `lscr.finished`: "QUEUED", or "NOT queued: a red run".
- **First thing to check: is it queued?** (`land.sh --status` in look-screens.) If not: `systemd-run --unit=look-land2 -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/land1.sh look-screens lscr`. If the runs turn red after the queueing: fix, queue again from the same worktree.
- design-screens stands on this branch.

## NOW 2: look-narrow (worktree `look-next`, branch `agent/look-narrow`, `0829018487`, still on `7c55fa4864`; new look only)

| Commit | What |
|---|---|
| up to `590a8cd010` | windows of 900 x 560: toolbars, panes, dialogs, legend, Documents' menus |
| `664578ff55` | the left bar shows whole icons only (`rail()`) |
| `fadb494453`, `1420da72ea`, `cf36fd5209` | shared (for design): one 6 px gap between icon and name, key chips, centred split arrows, one dropdown (32 high), one closing cross, no negative margins |
| `c156d8890a`, `1bb70a68f4` | release settings (the lead's five points), the workflow window without a line inside its card, the smallest Feature Studio toolbar |
| `ba2c669b2b` | the workflow's labels in the middle of their arrows, 8 px clear; toolbars leave out the sets that don't fit whole (`toolbar_sets` in shell.rs: Part Studio, sketch, assembly); custom properties' columns, the settings page's chart and the release dialog's buttons stay inside a narrow window; the history filter's labels stand level |
| `5ee6c35232` | those toolbars count "Sketch" and "Insert" with their names (a tool's arrow was still cut) |
| `0829018487` | author and time on a comparison's blue row readable in dark (was 3.3 to 1) |

"Line 4 , Column 1" keeps its space: live writes it so (`behaviours.md:2128`).

**Checks, clippy 0 and tests 0:** app-core (`cf36fd5209`), feature-studio-ui (`1bb70a68f4`), ui, release-ui, history-ui (`ba2c669b2b`), start-ui (`590a8cd010`), preferences-ui and variable-studio-ui (`c156d8890a`).
- `ckt` (part-studio-ui, assembly-ui, noshape at `ba2c669b2b`): clippy 0; one test failed, `the_toolbar_never_cuts_a_tool_off` (it now starts at 500 px), rightly: mended in `5ee6c35232`.
- Unit `look-tb` on ymini2 (in its queue) runs part-studio-ui's new-look tests and clippy with that fix: `tb.log`, `tb.finished`.
- **Checked by nothing yet:** `5ee6c35232`'s assembly part (`assembly_toolbar.rs`) and `0829018487` (history-ui). Run clippy and tests of assembly-ui and history-ui once (`r3.sh go <name> <host> look-next noshape-assembly-ui noshape-history-ui`).
- Style guard passes at `0829018487`.

**On spark (its queue, one after the other):**
- unit `look-chain5`: `nk`, Classic of the changed scenes, v0.4.111 against `s6` (`ba2c669b2b`); result `nk.cmp`.
- unit `look-chain6`, after `nk`: builds `s6` new from look-next, then `ns`: compare at 1600 x 1000, and the narrow toolbars, history and filter, light and dark. If the build doesn't run, `ns.finished` says so.
- Classic so far: `kc` 428 pictures, nothing of ours differs (clock, text cursors, the player's own row distance and dark editor, one picture taken before the 3D view settled); `s-company`'s box is the temp folder's name.

**Left:**
1. look-screens queued, then on main.
2. tb green; assembly-ui and history-ui checked; `nk` compared; `ns` judged as crops at 200 % (no cut arrow in the toolbars, the blue row in dark).
3. **show-compare**: from `win/ns/u12/{light,dark}/s-ver-compare-no-differences/04.png`, saved with `keep.py doc-versions-tabs <from> <to>`; the path to the lead. The crops of the older shot were clean but for the blue row's grey text.
4. Rebase look-narrow once look-screens is on main, style guard (`guard/n` in look-next, `guard/g` in look-screens), then
   `systemd-run --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/land1.sh look-next lnarrow`; the sha to design.

For design (its list): the Custom tables panel is still square and flush with the window's right edge; Measure's row at the card's edge and dropdowns without a fill (in the note).

## Pictures

In `/root/lead-scratch/design/` (`show-<name>-light.png`, `-dark.png`), looked at as crops at 200 %, light and dark:
- shown to the user or taken by the lead: `show-shortcuts`, `show-docs`, `show-custom-properties`, `show-numbering`, `show-feature-studio`, `show-feature-studio-search`, `show-release-settings`, `show-workflow`, `show-history`;
- to be replaced: `show-compare` (above).

A run can play first in another's ticket: its name in `v3/first-<other run>` (copied to spark), then `np.sh <run>` fetches it.

**Then:** when landed, remove `~/tmp/look` and `~/agents/look-*` on vibe2 and spark, the copies on ymini and ymini2, the tag `look-s1`, the worktrees look-next and look-screens. Compare job.sh with the player's dark: done, both stay (above).

- Toolbars: `toolbar_room` and `toolbar_set_gap` (shell.rs) give the fit the new look's own widths; test `the_toolbar_never_cuts_a_tool_off` (500 to 2000 px, with linked custom features too).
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
