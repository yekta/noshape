# look: handoff (2026-12-24, 10:08 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (`10cafa07`), the performance
fixes (`11a078b208`, `bf7aee12ae`), DM Sans in the 3D view and the dimension and pattern label boxes (`0ecae8e6eb`, `0c654e038e`), a selected plane's name (`251c113279`), the lead's six points on the state sheets
(`9d2e92d182`, `2488170aca`: `Look::solid_marks`, regions one amber, filled plane handles). Point 4: live shows no difference for a selected face,
vertex or plane under the pointer (behaviours.md, "Hover / select look matrix"; an edge adds its midpoint mark), so our brighter amber is gone.

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`; `wake.sh <name>...` waits for the first)

**Order (lead, 08:33 and 09:22):** Documents page icons, constraint tiles, cube labels, empty pages, Preferences, then docs/DESIGN.md's order; the user's pictures after 12:30. Builds on ymini until then
(spark is bool's gate's until about 12:30 UTC).

0. **Documents page icons: written, in the land queue** (`5646d9fa`, 23 `flat/page-*.svg`; `ico/page.py` draws them, `ico/pagesheet.py` shows them at 16, 18, 20). The icon test now lets `page-*` stand without a
   Classic twin. design wires them by name (`page_icon` in `os_ui.rs`). One tone only: label, back, plus, grip.
1. **Cube labels and the sketch's dark fixes: landing** (worktree look-handoff, two commits, unit `look-land-cube` -> `land-cube.finished`). Measured in a release build on ymini: 14 us a frame at 1x, 24 at 2x,
   before 66. Part-studio-ui's 1413 tests and render's pass; two loops were rewritten for clippy after that run, so the queue's tests are their first. Not looked at yet: Offset and polygon in dark (`lk-off`, `lk-pol2`, in run u2).
2. **Empty pages, spinner, icon tones: landing** (worktree look-empty, `agent/look-empty`, five commits on main with design-ui, unit `look-land-empty` -> `land-empty.finished`). All its crates' tests passed (run e2t, on the older base).
   Icon tones looked at in light and dark: right. `tools/icongen/sheet.py` reads the tones from the theme files now.
3. **Preferences: written, not looked at yet.** `agent/look-prefs` = `parked/look-prefs`, one commit on `agent/look-empty`, checked out in worktree look-notes. `crates/ui/src/page.rs` holds the pieces (each hands Classic its argument
   back). The page keeps checkboxes, not switches: its settings wait for a Save button. The same commit gives the selection box the theme's colours. It compiles and its tests pass; clippy is run again by
   unit `look-pn1` (ymini) -> `pn1.finished`. Look at the pictures of u2 (light, dark, and Classic before and after), fix, then land once 2 is on main.
4. **Pictures: unit `look-u2` -> `u2.finished`, waits for 12:30 by itself,** then builds the app from worktree **look-notes (leave it on `agent/look-prefs` until the build has started)** on spark and takes `jobs-u2.txt` into `win/u2/`:
   - `show/*/lk-show`, `showx2`: the user's set (part `look-flange`; shot 04 = edge selected and face hovered, 05 = pointer away). Pick, check, copy to `/root/lead-scratch/design/show-{light,dark}-*.png`, tell the lead.
   - `show/*/lk-prefs`, `lk-prefs2`: Preferences. `clu1` and `clu2`: Classic before and after, must be the same. `show/*/lk-tiles`: every kind of constraint tile. `lk-off`, `lk-pol2`: see 1.
   - `tools/*`: 14 scenes of 3D tools to look through for fixed colours. Read in the code: few are left (hidden instance's ghost, assembly preview edges, selected dimension's text), all amber or brown.
   u1 was stopped (older state); its binary `bin/u1` on spark is Classic's "before". Remove `bin/u1` and `bin/u2` when done.
5. A small fillet's edge line is dashed at 1x in spark's pictures (its software renderer; whole on a Mac's GPU). For the user's set take 2x or check that rim.
6. Constraint tiles have the new look already (seen idle, hovered, selected, light and dark); the other kinds come with u2.
7. For the lead's review: `/root/lead-scratch/design/look-states-{light,dark}.png`, `look-cube-{light,dark}.png`.
8. **GitHub performance.** Unit `look-gh-main` writes `gh-main.finished` with the first run on main after the next release (v0.4.112, 17:00). Linux and Windows are still unproven. Red: the next cause.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer (a circular pattern's
count, right after the click) keeps its resting text colour until the pointer moves: GPUI switches a hover's text only then.
In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

`~/agents` on spark and vibe2 was emptied at 08:32, so `host/job.sh` runs from `~/tmp/look/src`. The style guard runs here in seconds:
`cd crates/app; CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/g`, then run it.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. The gold outline of a configured dimension (`0xffc20e` in sketch.rs) is a fixed colour; it shows in both themes.
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- `look-handoff` (item 1), `look-empty` (item 2), `look-notes` (item 3, and this file: `git checkout --detach origin/main` first, back to `agent/look-prefs` after).
  `agent/look-pics` = `parked/look-pics` is a scratch commit, never to land. Commit this file by name, never `-a`: `f81dbc1b89` put design's handoff back to an older version that way.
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
