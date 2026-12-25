# look: handoff (2026-12-25, 09:02 UTC)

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

## NOW 1: look-screens: in the land queue (`7c55fa4864`, worktree `look-screens` = `parked/look-screens`; 43 commits)

Queued 07:33; at 09:00 CHECKING in a batch of 1 since 08:58, not on main. It shared a batch with skasm's 24 sketch fixes, where one test failed; the lead puts that down to skasm. **If it comes back failed for that, queue it again unchanged**; any other failure is
the next task. design-screens stands on this commit. Status: run `land.sh --status` in that worktree (it only shows its own).

## NOW 2: look-narrow (worktree `look-next`, branch `agent/look-narrow` = `parked/look-narrow`, `cf36fd5209`, on `7c55fa4864`; new look only)

| Commit | What |
|---|---|
| up to `590a8cd010` | windows of 900 x 560: toolbars, panes, dialogs, legend, Documents' menus |
| `664578ff55` | the left bar shows whole icons only: `rail()` wraps, the second column lies out of sight and out of reach; test `a_low_rail_shows_whole_buttons_only` |
| `fadb494453` | shared: `icon_gap` (6 px to the eye; `[tool] icon-room`), key chips 8 and 4 px apart, `split_arrow`, `split_box`, `os_ui::split_glyph`, `arrow_size`, `os_ui::select_arrow`, select height = `size.control` (32), `close_mark` (one cross); DESIGN.md says so; test `a_split_buttons_arrow_is_centred` |
| `c156d8890a` | release settings (the lead's five points), workflow window without its inner line and with the normal cross |
| `1bb70a68f4` | an arrow has no negative margin (it narrowed the whole button); "Search tools…" leaves out its keys in the smallest Feature Studio toolbar (`search_tools_box`); workflow page's corners |
| `1420da72ea`, `cf36fd5209` | `GLYPH_CLOSE` is the same cross; `menu_arrow` without a negative margin |

"Line 4 , Column 1" keeps its space: live writes it so (`behaviours.md:2128`).

**Checks:**
- ckl (start-ui, app-core, noshape at `590a8cd010`): clippy 0, tests 0.
- ckp (theme, ui, app-core, release-ui, preferences-ui, feature-studio-ui, variable-studio-ui at `c156d8890a`): clippy 0; one test failed, `the_toolbar_fits_the_smallest_window`, meant to be mended by `1bb70a68f4`.
- **Running at 09:00, no result yet:** `ckv` (ymini: app-core, feature-studio-ui, release-ui at `1bb70a68f4`) and `ckt` (ymini2: part-studio-ui, assembly-ui, noshape; its files were copied at about `c156d8890a`). Results in `/root/look-scratch/<name>.finished`, `clippy exit 0` and `tests exit 0` are good.
- **Not checked by anything yet:** `1420da72ea` and `cf36fd5209` (both in app-core), beyond the first one building on spark.
- Style guard passed at `1bb70a68f4`'s code.
- App `s6` on spark (`97aad04b0f785cb8`) was started from `1420da72ea`; `cf36fd5209` changes no size in use here.

**Pictures of `no` (08:40, `/root/look-scratch/win/no/`), fetched, not judged:**
- `u-min/dark`: the 26 narrow scenes; `u-min/light`: `s-win-shortcuts`, `s-company`. `u12`: Section view light and dark. Judge crops at 200 %: the left bar with the search pane open (`s-fs-search-pane/03`: whole icons only), legend, Documents' menus. The left bar in light at 900 x 560 has to be shot again (nn is older than the fix).
- They may have been taken with the build before `1420da72ea` (build and run both ended 08:40).
- Classic against v0.4.111: 42 pictures, 23 differ, all listed boxes at the very bottom (y 973 to 992). In the two I cropped it is the version number, "(0.4.111)" against "(0.0.0-dev)". In `s-company` the box starts at x 321, and what differs at its left end I haven't looked at.

**Left before look-narrow is queued:**
1. ckv and ckt green; then app-core once more at the last commit.
2. `no` judged as above; the left end of `s-company`'s Classic difference.
3. look-screens on main; `git fetch`, rebase, style guard (`guard/n` is look-next's, `guard/g` look-screens').
4. `systemd-run --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/land1.sh look-next lnarrow`; the sha to design, the narrow pictures' paths to the lead.

**Still queued on spark (unit look-chain4):** u5 (menus of history, with `s6`), kc (Classic, v0.4.111 against `s6`), after nv (v0.4.111 narrow). Measure's faults (a row at the card's edge in the Part Studio, dropdowns without a fill) are design's, in the note.

## Pictures

In `/root/lead-scratch/design/` (`show-<name>-light.png`, `-dark.png`), looked at as crops at 200 %, light and dark, paths sent:
- approved or shown: `show-shortcuts`, `show-docs`, `show-custom-properties`, `show-numbering` (saved again 08:3x with the shared dropdown);
- with the lead: `show-release-settings`, `show-feature-studio-search`, `show-feature-studio`, `show-workflow`. The search pane's cross got the shared drawing after its picture.
- Older: `show-history`, `show-compare`. Newer shots are in `win/np/u12/{light,dark}/s-ver-version-menu/03` and `s-ver-compare-no-differences/04`: the crops I saw were clean but for history's thinner cross, mended in `1420da72ea`; shoot them again, then save with `keep.py`.
- Light, 900 x 560, `win/nn/u-min/light/`: `s-fs-notices-monitor-dropdown/02`, `s-fs-import-other-documents/03`, `s-rel-rc-edit-props/03` clean; the others seen as an overview only.

A run can play first in another's ticket: its name in `v3/first-<other run>` (copied to spark), then `np.sh <run>` fetches it.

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
