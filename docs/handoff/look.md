# look: handoff (2026-12-25, 13:15 UTC)

Owns the icons, the 3D view's look and the view cube, and the new look of Documents, Preferences, company settings, history, releases, Feature Studio, section view, Isolate, the analysis panels, tool search, shortcuts, help
(docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`). The new look shows only with `NOSHAPE_THEME=light|dark`; Classic is to stay v0.4.111's, pixel for pixel.

**Lead's orders that hold (25 Dec):**
- Every page at 200 %, light and dark, all four edges and every line, before a picture goes out; rule "No divider next to a card" (docs/DESIGN.md). Pictures are whole windows. Look at crops, not at whole pictures.
- In every narrow pane, at the smallest width, fields and buttons stay inside; send the paths after.
- An icon or word that doesn't fit whole is hidden, never drawn half.
- Shared fixes go into the shared components (crates/ui, app-core's `ui.rs` and `os_ui.rs`), not into one screen. Design hears which commit has them; it was over 200k, so the lead passes on `/root/lead-scratch/design/note-look-to-design.txt`.
- spark (the user's machine): replays, pictures and the builds they need, one job at a time in its queue, 5 apps, at most 40 min; if it stops answering, start nothing and tell the lead. Checks on ymini and ymini2, never the same twice. vibe2 only for the land queue.
- While I work the turn ends with waits in the background; at most 40 lines per command.
- `bin/s3` on spark (= `5cb2a399c2`): design's Classic compare reads it; leave it until design says it is done.
- Never wait for the lead; end the turn at 180k. Read crops of what is suspect, never whole pictures (sessions reached 331k and 246k).

## Done: look-screens (`e38c0a655d`) and look-narrow (`eef78eec2b`, 12:41) are on main, both in the 17:00 release

look-narrow's clippy and tests were clean on all its crates. Not compared with v0.4.111 yet: the workflow window in Classic (in the code everything changed there sits behind `floating()`); run `ns` below does it, a difference is fixed on top.
**To remove now:** the worktree `look-next` with its copies `~/agents/look-next` on spark and `~/noshape-host/agents/look-next` on ymini and ymini2 (look first that nothing runs in them), the tags `look-s1`, `look-narrow-old`, `look-panels-old`. `b16.sh` builds look-next: change its path to look-panels and its binary to `s7` first.

## NOW 1: pictures, run `ns` on spark (unit `look-chain6`, waits)

The lead put qa's release checks first (`/root/lead-scratch/spark/lead-qa-first2.sh`): all other tickets lie in `~/.slot-aside-qa` and come back by themselves. Never move them by hand. **No picture was retaken yet**; show-compare is still the one from 24 Dec 22:49.
38 jobs with `s6` (= look-narrow as it landed), result `ns.finished`, pictures in `win/ns/`. Wait with `wake.sh pc ns` in the background.
- `u-min/{light,dark}`: `s-tb-sketch`, `s-tb-asm` (no arrow or icon cut), `s-ver-filter-types`, `s-ver-restore-confirm`: crops at 200 %. In dark also help, system check, tool search, Preferences.
- `u12/{light,dark}/s-ver-compare-no-differences/04.png`: the blue row readable in dark, then `python3 keep.py doc-versions-tabs <from> /root/lead-scratch/design/show-compare-{light,dark}.png`.
- `u12/{light,dark}`, the next screens: `s-tool-search-fil`, `s-win-help`, `s-win-syscheck`, `lk-prefs`, `lk-prefs3`, `s-prefs-page`, `s-rel-obsolete`, `s-ver-create-version-named`, `s-ver-merge-dialog`, `s-ver-restore-confirm`. What NOW 2 lists as fixed still shows its old state in them.
- `clu1` (v0.4.111) against `clu2`, `classic-{light,dark}/s-rel-workflow-px`: `python3 ccmp2.py ns` writes `ns.cmp`.
- **Then one message to the lead with the paths** of Compare and the narrow windows (lead's order, 11:45).

## NOW 2: look-panels (worktree and branch of that name, `c6c099b99f`, 6 commits on design's `765735adf4`)

It lands after design-screens (rebase on main then; design rebased onto look-narrow and lands once its checks are clean). New look only, no picture yet of any of it:
- Section view, Isolate, the analysis panels, Draft, Flatten in the Mate dialog's layout (`dialog_width`, `group_label`, `pane_text`, `pane_row`, `QuantitySpec::tall()`, `panel_check`); picks and results are design's shared rows (`query_row`, `query_x`, `result_box`, `result_row`). The assembly's Interference panel is design's own.
- System check: even gaps between the rows. Preferences' header reads "My account > Preferences" with a chevron, like the company settings'.
- Release dialog: its buttons all have the control height (they were 30, 32 and 34). History: the open workspace's name stands under the versions' (it was 4 px to the right).
- Merge and restore dialogs: one margin (`modal.pad`), tiles as wide as the dialog with their text centred, the table's rows as list rows without lines.
- **Checks:** tests of ui, app-core, part-studio-ui, assembly-ui, preferences-ui, noshape passed at 13:02 (`pb.finished`) on `2af7bca3cd`; clippy then found one unused variable, removed since. **Not compiled since `2af7bca3cd`:** unit `look-pc` on ymini2 runs clippy on those crates and release-ui, history-ui with the newest source (`pc.log`, `pc.finished`; at 13:10 it waited behind core-regr). Then: tests of app-core, release-ui, history-ui, preferences-ui, noshape.
- Style guard (`guard/p`) passes.
- **Then:** build it on spark as `s7`; play `s-analysis-*`, `s-section-view-*`, `s-part-row-isolate-panel`, `chk21-isolate`, `chk21-section-front-plane`, `s-win-syscheck`, `s-prefs-page`, `s-rel-obsolete`, `s-ver-merge-dialog`, `s-ver-restore-confirm` in light and dark at 1600 x 1000 and 900 x 560; crops at 200 %; the same scenes in Classic against v0.4.111 (dark must be really dark).

## My screens and their state

| Screen | State |
|---|---|
| Documents, shortcuts, custom properties, numbering, Feature Studio and its search, release settings, workflow, history | on main; pictures clean at 200 % and shown to the user or taken by the lead |
| Compare | on main with the readable blue row; picture to be replaced (NOW 1) |
| Section view, Isolate, analysis panels (draft, thickness, curvature, deviation, interference, connection, zebra, reflection, dihedral, flatten) | NOW 2, no picture yet |
| Tool search (command palette) | restyled, on main; no new-look picture judged at 200 %: `s-tool-search-fil` in `ns` |
| Help window | clean in the crops I looked at at 200 % (900 x 560, light); not shown yet |
| System check | fix in NOW 2; picture after `s7` |
| About | restyled, on main; no scene yet, not judged |
| Release dialog | clean at 200 % (900 x 560) but for the buttons' height, fixed in NOW 2; `show-release` is from 24 Dec 22:49, take it again with `s7` |
| Preferences | top of the page clean at 200 %; header changed in NOW 2; `show-prefs`, `show-prefs-dialog`, `show-prefs-keys` are from 24 Dec 15:47, take them again with `s7` |
| Merge and restore dialogs | rebuilt in NOW 2, no picture yet |
| Empty history, Create version | on main; `show-history-empty` is from 24 Dec 22:02, Create version not judged (`ns` has it) |
| Icons, 3D view, view cube | on main; nothing open but the list below |

In that order after NOW 2.

For design (its list): the Custom tables panel is still square and flush with the window's right edge; Measure's row at the card's edge and dropdowns without a fill (in the note).

A run can play first in another's ticket: its name in `v3/first-<other run>` (copied to spark), then `np.sh <run>` fetches it.

`~/tmp/look` on spark goes only once design is done with `bin/s3`.

- Toolbars: `toolbar_room` and `toolbar_set_gap` (shell.rs) give the fit the new look's own widths; test `the_toolbar_never_cuts_a_tool_off` (500 to 2000 px, with linked custom features too).
- **The style guard binary knows its worktree from when it was compiled**: `CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/n` in that worktree's crates/app first. On `8226090b3c` it passes.

**GitHub performance:** green on all systems after the 17:00 release of 24 Dec.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `c3.sh <name> <host> <worktree> <crates>` is clippy alone; `syncq.sh <worktree> <mac> [commits]` hands the newest source to a run that still waits in a Mac's queue. `b16.sh` builds look-next on spark as `s6` (touches the changed files first, refuses a build that is the same as before); `ks.sh <run> [apps]` shoots `v3/jobs-<run>.txt` there in one ticket into `win/<run>/` and survives a dropped connection; `col.sh <run>` only fetches; a run without `done` was
cut off: run the missing jobs. `ccmp2.py <run>` writes `<run>.cmp` (second box leaves the update bar out). `sheet11.py <out> u11 <scene/nn> x y w h…` light above dark at 200 %, `pairs.py`, `small.py` overviews. design's `ground_lines.py` lists lines on the ground (dimmed studios,
dialogs' own edges, key caps are harmless). `r3.sh <after> <name> <host> <worktree> <crates>` is clippy and tests once `<after>.finished` is there (`go.finished` is); it never falls back to vibe2. `v3/sc` holds the scenes, `v3/host/job.sh` one window; names ending in `-min` run at 900 x 560.
Start everything detached: `systemd-run --unit=look-<x> -E HOME=/root -E PATH="$PATH" bash …`. land.sh takes over 10 minutes at times.

## What still shows the old look in my area (read in the code, 13:20)

- The 3D view, sketch and cube: nothing found. Fixed greys that read in both themes stay: control polygons, a sketch's dots in an assembly, a picked region's corner dots, the interfering material's red, the analyses'
  colour scales. Previews in black and white lie on white paper.
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; LOWER_STYLE_GUARD=1 CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/n`. Contrast: `python3 /root/look-scratch/contrast/new.py`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3; gloss 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; test `hovered_and_selected_show_at_once`.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- look-panels (branch `agent/look-panels`), look-next (landed, to be removed); look-notes only for this file: `git checkout --detach origin/main` there, commit it by name (never `-a`), land. Three is the limit.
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
