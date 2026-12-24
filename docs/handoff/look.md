# look: handoff (2026-12-24, 11:04 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (`10cafa07`), the performance
fixes (`11a078b208`, `bf7aee12ae`), DM Sans in the 3D view and the dimension and pattern label boxes (`0ecae8e6eb`, `0c654e038e`), a selected plane's name (`251c113279`), the lead's six points on the state sheets
(`9d2e92d182`, `2488170aca`: `Look::solid_marks`, regions one amber, filled plane handles). Point 4: live shows no difference for a selected face,
vertex or plane under the pointer (behaviours.md, "Hover / select look matrix"; an edge adds its midpoint mark), so our brighter amber is gone.

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`; `wake.sh <name>...` waits for the first)

**Order (lead, 10:35):** see the lands through (fix forward), the pictures (Preferences, then land it; the Documents page; the user's show set), then docs/DESIGN.md's order. Builds on ymini
(`NOSHAPE_RB_HOST=ymini`). Bool's gate on spark is over; skasm's replays go before my pictures there.

1. **On main:** the 23 Documents page icons (`26a6abd482`; design wires them with `page_icon`, in design-next). **In the land queue:** cube labels and the sketch's dark fixes (`90067769`, checking since 10:13),
   empty pages, spinner and icon tones (`f8ac29b7`, checking since 10:32). Red: the next task.
2. **Pictures: unit `look-u3` -> `u3.finished`** (log `u3.log`, `u3.built` when the app is built). Its app build waits in spark's build queue behind skasm's replays (source copied 10:46), then the pictures of
   `jobs-u3.txt` go into `win/u3/` after skasm's first list (`/root/tmp/skasm/b12.log` END). The app is branch `pics/u3` (= `parked/look-pics`, never lands): Preferences, cube labels, empty pages, page icons and
   design-next as of 581fbd4c80. It compiles (`chk3`). In it:
   - `show/*/lk-show`, `showx2`: the user's set (part `look-flange`; shot 04 = edge selected and face hovered, 05 = pointer away; planes and the cube must show). Look first, fix, copy to
     `/root/lead-scratch/design/show-{light,dark}-*.png` (whole window), tell the lead the paths. A small fillet's edge is dashed at 1x in spark's software renderer: take 2x.
   - `show/*/docs-nav-places`, `docs-labels`: the Documents page with the new icons. `lk-prefs`, `lk-prefs2`: Preferences; `clu1` against `clu2`: Classic before and after, the changed pages must be the same.
   - `lk-tiles`, `lk-off`, `lk-pol2` (Offset, polygon in dark). `tools/*`: 14 scenes of 3D tools. `sheet/*`: drawings, with the OLD sheet colours (item 4 is not in this build).
   Remove `bin/u1` and `bin/u2` on spark when done.
3. **Preferences: `agent/look-prefs` = `parked/look-prefs`** (`6963c6fb19`, on `agent/look-empty`): clippy and tests pass (`pn1`), not seen on screen yet. Before landing: look at the pictures, fix, rebase onto main
   once the empty pages and design-next are there, and cherry-pick `80c12a3675` from `pics/u3` (`page_pick` uses design's `list_item`, 2 px between rows).
4. **Drawing sheet and 3D handles: `agent/look-sheet` = `parked/look-sheet`** (worktree look-handoff, three commits on main, not landed): `[view3d.sheet]` (hover, selected, snap, guide, ghost ... on a drawing; plain
   values, the paper is white in dark too; `drawing_view::sheet_marks()`), `[view3d.handle]` (`view_look::handle(state, classic)` hands Classic its own colours back: Part Studio and assembly arrows and triads, section
   handles, the sketch's move and rotate handles), `[view3d.mate]`, the mate connector's disc. Theme, scene and drawing-ui's tests passed for the first commit. **Unit `look-sh3` -> `sh3.finished`** (ymini) runs
   clippy and tests of theme, scene, drawing-ui, assembly-ui, part-studio-ui for all three (`sh2` failed only on a stale build of `scene` and an unused import, since removed). Then a second short set of pictures
   (`sheet` and `tools` lines of `jobs-u3.txt`, light and dark), look, land. The style guard's counts are lowered already.
5. Assembly and drawing toolbars' icons were looked at beside the fillet family: none need redrawing. Every Classic icon but the kept nine has a new one.
6. Worktrees: look-notes (`pics/u3`), look-handoff (`agent/look-sheet`), look-empty (`agent/look-empty`; remove with its host copies once landed).
7. For the lead's review: `/root/lead-scratch/design/look-states-{light,dark}.png`, `look-cube-{light,dark}.png`.
8. **GitHub performance.** Unit `look-gh-main` writes `gh-main.finished` with the first run on main after the next release (v0.4.112, 17:00). Linux and Windows are still unproven. Red: the next cause.

After editing files while a run of that worktree waits or compiles, `touch -c` them before the next run (cargo skipped `scene` in `sh2`).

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
