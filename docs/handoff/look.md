# look: handoff (2026-12-25, 06:00 UTC)

Owns the icons, the 3D view's look and the view cube, and the new look of Documents, Preferences, company settings, history, releases, Feature Studio, shortcuts, help (docs/DESIGN.md; briefs in
`/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`). The new look shows only with `NOSHAPE_THEME=light|dark`; Classic is to stay v0.4.111's, pixel for pixel.

**Lead's orders that hold (25 Dec):**
- Queue look-screens once the arrow fix, ka2 and kb's three scenes are done; send its commit (design rebases on it). If each build always gives its own picture of those scenes, it is a real change: tell the lead.
- Every page at 200 %, light and dark, all four edges and every line, before a picture goes out; rule "No divider next to a card" (docs/DESIGN.md). Pictures are whole windows. Look at crops, not at whole pictures.
- In every narrow pane, at the smallest width, fields and buttons stay inside; send the paths after.
- spark (the user's machine): replays, pictures and the builds they need, one job at a time in its queue, 5 apps, at most 40 min; if it stops answering, start nothing and tell the lead. Checks on ymini and ymini2, never the same twice. vibe2 only for the land queue.
- `bin/s3` on spark (= `5cb2a399c2`): design's Classic compare reads it; leave it until design says it is done.
- Never wait for the lead; end the turn at 180k.

## NOW 1: look-screens (worktree `look-screens` = `parked/look-screens`, `faf5976c68`; not on main; merged cleanly with main at 05:41)

On top of `9a7f9628a3` (design-screens stands on that one):
- `a408d0edf2`: Classic's split tool and held buttons. ka3 showed the arrow half darker than its tool in dark (also in v0.4.113; the lead knows: no release of its own). From the code, light too: the arrow pointed at was paler, held tools and secondary buttons
  darker. New token `tool.arrow`; Classic light's `state.pressed` is `#eaeaea`; tests `a_split_tools_halves_keep_their_fills`, `a_held_button_keeps_its_fill`. In Classic light the arrow is a step darker than its tool (`#d7d7d7`), as in v0.4.111: the lead asked for equal
  halves in light and dark, the test holds each theme to its own old value (told).
- `52d8cc5cba`: text fields without a hard line (`page_input`; `modal_input` for all dialogs). `faf5976c68`: the clippy line in the new test.

**Compared with v0.4.111 so far:** ka2 (60 pictures) identical. ka3 (160, dark) nothing but the arrow. ks (101, dark) and kb (286): the arrow, test folder paths, clock times, carets, the recorder's rows (24 px, now 26 as the app itself always drew: `831d697edb`), and kb's three scenes below.
No picture was "NOT DARK". A dark compare against v0.4.111 needs dark in the scenario's preferences.json (job.sh does it): the player's fix `e8f4473913` isn't in v0.4.111.

**Running (06:00); each writes `/root/look-scratch/<name>.finished`:**

| Name | Where | Question | Good answer |
|---|---|---|---|
| ckp | done | theme and ui with the arrow fix | 41 tests passed; clippy failed on one line, mended in `faf5976c68` |
| ckq | ymini2 | app-core, noshape, feature-studio-ui, history-ui, start-ui with the filled fields | `clippy exit 0`, `tests exit 0` (its log can still name the `.last()` line only if noshape-ui's tests are linted: they aren't) |
| cks | ymini2, after ckq | theme and ui at `faf5976c68` | the same |
| kr | spark | kb's three scenes, three plays per build (`v1`-`v3` = v0.4.111, `n1`-`n3` = s3, 3 apps): section-view-include-tab step 4 dark (the hint "Select a plane…"), ver-compare-feature step 3 and ver-compare-entries step 4 (the part's edges and contact shadow) | the plays of one build differ among themselves, or v and n show the same: timing. If every v differs from every n in the same way: real, tell the lead. ccmp2.py reads only clu1/clu2: compare `win/kr/{v,n}{1,2,3}/…` by hand |
| kf | spark | today's fixes, app `s5` (`310efd69aad2bad6`, built from `52d8cc5cba`): Classic against v0.4.111 for five scenes, new look `u12` light and dark, `u-min` at 900 x 560 | `ccmp2.py kf`: the split arrow (ver-panel-open-close, fs-import-panel) equal again. In `win/kf/u12`: the fields of the search pane and the module outline without a line |
| u4 | spark (chain3) | analysis labels in dark, snippets, workflow diagrams, compare, PDF tab; app s4 | at 200 %; then u5 (41 more menus and dialogs) and kc (the same in Classic, `ccmp2.py kc`) follow by themselves |
| nv | spark | v0.4.111 at 900 x 560, ten scenes | only to see which narrow faults are old |
| ckr | ymini | look-narrow, see NOW 2 | `clippy exit 0`, `tests exit 0` |

`wake.sh <names>` in the background returns at the first unseen one. In spark's queue before mine at 05:52: design, skasm, psui.

**Left before look-screens is queued:** 1. ckq and cks green. 2. kr read. 3. kf's Classic half clean. 4. `git fetch`, rebase if main moved, style guard. 5. `systemd-run --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/land1.sh look-screens lscreens`; then the sha
to the lead, with one line: kb found one more of the checkbox's kind, the split arrow, and the held buttons came from the code. 6. To design: the sha; two unfilled fields on lines it is changing (`file_tab_view.rs` search_row, `toolbar_customize.rs` search); Measure's
"Reference coordinate system" row touches the card's left edge (`win/nw/u-min/light/s-chk21-measure-edges/14.png`); the split tool's hard right edge when picked, the line above Parts (8 px room left, 13 right), the assembly toolbar's fit sums, the lower style_guard counts.

## NOW 2: look-narrow (worktree `look-next`, branch `agent/look-narrow` = `parked/look-narrow`, on `52d8cc5cba`; after look-screens)

nw (26 scenes, light, 900 x 560, `win/nw/u-min/light/`) showed: Documents' help and account menu outside the window; Feature Studio's toolbar cut after Monitor; its notices over all the code; its find field narrower than the filter; the left bar's icons over the
tab bar; the shortcuts window's legend cut at both ends. All mended for the new look only, not seen yet: search box shrinks; `ToolbarFit::icons_only` (last step: icons at the right, "4:1", no greyed Co-complete); panes at most half the window; `rail()` cuts; the legend wraps.
Tests `the_toolbar_fits_the_smallest_window`, `the_search_panes_row_fits_its_card` (900 px too): ckr. The toolbar's sum is an estimate: if that test fails, take more names away.
Then: build it (copy `b15.sh`, other worktree and name `s6`), shoot nw's scenes again with it, light and dark, check the legend in Classic (its entries are grouped now, same distances), send the lead the paths, land.
Not judged yet: the release dialogs at that size (columns and buttons cut below: do they scroll?), the Import popup at the window's lower edge, the custom tables panel at the right edge.

## Pictures

Clean, saved 05:46 in `/root/lead-scratch/design/`, light and dark: `show-shortcuts`, `show-custom-properties`, `show-release-settings`, `show-numbering`, `show-docs`; the lead is looking at them.
Left: `show-feature-studio` and the search pane from kf's `u12`; `show-history`, `show-compare` from u4 and u5. Save with `keep.py`; when job.sh's `windows` list is empty, measure the window's edges in the picture (company settings is a window of its own, 1280 x 900, over Documents).

**Then:** when landed, remove `~/tmp/look` and `~/agents/look-*` on vibe2 and spark, the copies on ymini and ymini2, the tag `look-s1`, the worktrees look-next and look-screens. Compare job.sh with the player's dark: done, both stay (above).

- Toolbars: `toolbar_room` and `toolbar_set_gap` (shell.rs) give the fit the new look's own widths; test `the_toolbar_never_cuts_a_tool_off` (1100 to 2000 px, with linked custom features too).
- **The style guard binary knows its worktree from when it was compiled**: `CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/g` in that worktree's crates/app first. On `8226090b3c` it passes.

**GitHub performance:** green on all systems after the 17:00 release of 24 Dec.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `b15.sh` builds look-screens on spark as `s5` (touches the changed files first, refuses a build that is the same as before); `kk.sh <run>` shoots `v3/jobs-<run>.txt` there in one ticket into `win/<run>/` (`kk3.sh`: 3 apps); a run without `done` was
cut off: run the missing jobs. `ccmp2.py <run>` writes `<run>.cmp` (second box leaves the update bar out). `sheet11.py <out> u11 <scene/nn> x y w h…` light above dark at 200 %, `pairs.py`, `small.py` overviews. design's `ground_lines.py` lists lines on the ground (dimmed studios,
dialogs' own edges, key caps are harmless). `r3.sh <after> <name> <host> <worktree> <crates>` is clippy and tests once `<after>.finished` is there (`go.finished` is). `v3/sc` holds the scenes, `v3/host/job.sh` one window; names ending in `-min` run at 900 x 560.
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
