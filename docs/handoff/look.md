# look: handoff (2026-12-24, 09:16 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (`10cafa07`), the performance
fixes (`11a078b208`, `bf7aee12ae`), DM Sans in the 3D view and the dimension and pattern label boxes (`0ecae8e6eb`, `0c654e038e`), a selected plane's name (`251c113279`), the lead's six points on the state sheets
(`9d2e92d182`, `2488170aca`: `Look::solid_marks`, regions one amber, filled plane handles). Point 4: live shows no difference for a selected face,
vertex or plane under the pointer (behaviours.md, "Hover / select look matrix"; an edge adds its midpoint mark), so our brighter amber is gone.

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`; `wake.sh <name>...` waits for the first)

**What runs where at 09:16:** `look-ct1` (ymini2, render's tests, waiting), `look-e2b` (ymini2, look-empty's tests, waiting), `look-u1` (spark, the app's build, compiling; then its pictures after 12:30),
`look-gh-main` (watches GitHub). No harness waker is needed: read the `.finished` files.
**Next, in order:** item 0 (icons), read ct1 and e2t, compile and test `54cb061235` on ymini, land item 3, land item 2 once design-ui is on main, item 6, and after 12:30 the pictures of item 4.

The lead's order of 08:33: 1 the two red T2 tests, 2 the parked empty pages, 3 constraint tiles and preference rows, then docs/DESIGN.md's order, 4 the `show-*.png` pictures.

0. **First: icons for the Documents page** (design's order, the lead wants that page in the new look; nothing drawn yet). Flat icons `crates/app/assets/icons/flat/<name>.svg`, role colours, 20 pt grid like
   the feature list's, two tones, no blue inside; shown at 20 (rows, sidebar), 18 and 16 (buttons), so they must read at 16:
   page-owned (person), page-recent (clock), page-folder, page-folder-library, page-folder-list (all folders), page-label, page-label-add, page-trash, page-document, page-sort, page-list, page-grid,
   page-tiles (the third view), page-workspace (branch), page-created, page-open, page-home, page-back, page-search, page-plus, page-grip, page-help, page-user.
   design wires them by these names (a missing file shows today's glyph), so land them alone, on main, as soon as they are ready. Classic keeps its glyphs. design restyles `start_window.rs`
   (rows, sidebar, tiles, Details); its empty and loading branches stay mine.
1. **The two red T2 tests: done, on main** (`11ee023a90`). They were tools run by hand, wrongly marked "T2"; neither spark nor the look was the reason, and they have no bar.
2. **Empty pages, spinner, icon tones:** worktree look-empty, `agent/look-empty` = `parked/look-empty`, five commits on design's `377f46eb6e` (design confirmed that hash;
   design-ui is in its precheck). On top, only for the pictures' build: `10a0375379` (the same change as in 3; leave it out when landing).
   Unit `look-e2b` -> `e2t.finished`: clippy and tests of its crates on ymini2. Then: look at the icon tones (run u1), and land once design-ui is on main.
3. **Worktree look-handoff, `agent/look-cube-text` = `parked/look-cube-text`,** two commits on main, new look only:
   - `a65577b9a0` the cube's labels by exact pixel coverage (`crates/render/src/overlay/coverage.rs`); unit `look-ct1` -> `ct1.finished`: clippy and tests of render (it runs the tree before the next commit).
     Its time per frame is not measured: do it (labels are filled every frame of a turn) before landing.
   - `54cb061235` in the dark theme Offset's distance was black on dark, the polygon's readout a white chip, the ƒ mark too dark. **Not compiled yet.** Test part-studio-ui, then
     look at `lk-off`, `lk-pol2` (in `v2/`, not on spark yet).
4. **Pictures.** Unit `look-u1` -> `u1.finished`: builds the app from look-empty on spark (`~/tmp/look/bin/u1`; waits behind bool's gate), then `jobs-u1.txt`, into `win/u1/`:
   - `show/*/lk-show` and `showx2`: the user's set (part `look-flange` in `sc/starts.json`; shot 04 = edge selected + face hovered, 05 = pointer away). Pick, check, copy to
     `/root/lead-scratch/design/show-{light,dark}-*.png`, tell the lead. Seen so far only in light with an old build and a closed bore: clean, but see 5.
   - `show/*/lk-tiles`: a sketch with every kind of constraint tile. `tools/*`: 14 scenes of 3D tools (triad, section, measure, exploded view, mates, draft, curvature, isolate) to look for fixed colours.
   - **Spark is bool's until about 12:30 UTC (the lead, 09:16):** no other build or picture job of mine there before; next builds and tests go to ymini (`NOSHAPE_RB_HOST=ymini`), not ymini2.
     u1's build was already running; its pictures wait for 12:30 by themselves (`w.sh`). The preview `w0` is stopped.
5. **A small fillet's edge line, dashed at 1x in spark's pictures:** whole on a Mac's GPU, Classic and light, 1x (`shots/pf1/`; 2x not looked at). It is spark's software renderer: nothing to fix.
   For the user's set take 2x from spark, or check that rim before showing it.
6. **Preferences (`crates/preferences-ui`) is mine** (agreed with design), nothing written yet. The page still has Classic's shape in the new look: nav, headings with a black rule, browser
   checkboxes, tabs, key chips, legend, lists, save buttons, "No tools added". Plan: a `page.rs` in `crates/ui` in the pattern of `start.rs` / `empty.rs` (`if !floating() { return as it was }`), from tokens that exist
   (`start.nav`, `modal.check-*`, `button()`), then use it in `preferences_window.rs`, `prefs_general.rs` and the others. It needs design-ui, so it is stacked on 2.
   From design's next stack: `noshape_ui::toggle` has no side padding (add no offset), `GLYPH_CARET` becomes the chevron by itself, and `flat/ui-caret-*` are design's until that lands.
7. The constraint tiles have the new look already (theme `[view3d.tile]`), seen idle, hovered and selected, light and dark; run u1 shows all kinds.
8. For the lead's review: `/root/lead-scratch/design/look-states-{light,dark}.png`, `look-cube-{light,dark}.png`.
9. **GitHub performance.** Unit `look-gh-main` writes `gh-main.finished` with the first run on main after the next release (v0.4.112, 17:00). Linux and Windows are still unproven. Red: the next cause.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer (a circular pattern's
count, right after the click) keeps its resting text colour until the pointer moves: GPUI switches a hover's text only then.
In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

To clean up: `bin/u1` on spark once no more pictures are wanted. `~/agents` on spark and vibe2 was emptied at 08:32, so `host/job.sh` now runs from `~/tmp/look/src`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. The gold outline of a configured dimension (`0xffc20e` in sketch.rs) is a fixed colour; it shows in both themes.
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- `look-handoff` (item 3), `look-empty` (items 2 and 6), `look-notes` (this file, detached; `agent/look-pics` = `parked/look-pics` is the scratch commit of item 5, never to land).
  Commit this file by name, never `-a`: `f81dbc1b89` put design's handoff back to an older version that way.
- `agent/look-window` stays in git for its pictures-only commits (the shadow, the `NOSHAPE_PICTURES` switch); never to land.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

- `r1.sh <name> <host> <worktree> <crates>`: clippy and tests. `w.sh <run>`: `jobs-<run>.txt` on spark with a binary that is there. `pics.sh <name>`: the 3D pictures test on ymini. `bore/f.py`: builds the flange with the CLI.
- `mac-font.sh <name>` (ymini, look-handoff), `mac-empty.sh <name> [clippy]` and `gal.sh <name>` (ymini2, look-empty), `v2/get.sh <run>` (vibe2, jobs in `v2/jobs-<run>.txt`,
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
