# look: handoff (2026-12-24, 18:45 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Preferences, the lead's review points; since 17:24 also the shine fix (`view3d.light.gloss`), `os::dimmed`, the preview slider in dark and Classic's
unused gloss (`38304dd36f`). Their pictures (`show-*`, `state-*`, `look-states`, `look-cube` in `/root/lead-scratch/design/`) are final and the lead has seen the state sheet.

**Lead's orders that hold (24 Dec, 15:15 and later):** builds on spark or ymini; at most 40 lines of output per command; look at a contact sheet or one crop, never at each full picture; end the turn at 180k with this
file landed; never wait for the lead. Preferences lands only with a Classic compare against v0.4.111 (done, below).

## NOW: screens taken over from design (lead, 24 Dec, 17:05)

"Isolate's panel and slider, the command palette, the section and analysis panels, Feature Studio, history (versions, branches, compare) and releases." design keeps drawings, the assembly and the shared parts in `crates/ui`; use its
components, and ask it for a missing one. Per screen: light and dark, 2 px drawn gap without dead space, instant hover and selected, Classic unchanged (compare against v0.4.111 before it lands), full-window pictures
`show-<screen>-{light,dark}.png` in `/root/lead-scratch/design/`, names to the lead. Builds on ymini, ymini2 or spark.

**Code:** worktree `look-screens`, branch `agent/look-screens` = `parked/look-screens` (`f8fba44c9b`), 6 commits on design's `parked/design-corners` `bb705e69b8` (rebased 18:30, no conflicts). It lands only after design's Classic branch
and corners are on main; then rebase onto main. With `parked/design-screens` it still conflicts in `ui/src/pane.rs` and `variable_config.rs` (whoever lands second). design uses the pane helpers and knows them. **No picture of it has been looked at yet.** Written:

- **History, compare, merge:** rows and Properties' tree are `pane_line`; workspace chips a soft fill of their lane's colour (`lane_chip`, token `opacity.soft`); nine more colours in `[bridge-hex]`.
- **Releases:** Add dialog, drafts, version graph `pane_line`; Company settings stands on Preferences' page. **Feature Studio:** notices, search, import, outline rows; toolbar tools `pane_tool`.
- **Isolate, analysis panels, tool search:** `pane_form`, `pane_picks`, `pane_flip`, rows `pane_line`. Section panel: design had done it.
- **Empty, error and loading states (17:55):** empty lists use `empty_line`; errors in lists and forms `pane_error` (new, soft red line); a new scheme without a name has a red outline; Compare revisions shows a spinner until its pictures are drawn.

## Three code tasks (lead, 18:30): worktree `look-paper`, branch `agent/look-paper` = `parked/look-paper`, 2 commits on main `256f626896`

Independent of design, so it lands first, as soon as its tests are green. Nothing of it has compiled yet.

1. `49e124ac7a` **Print and Download image in dark** (new look only; Classic prints what it shows): `print_setup::source` builds the scene once under the light theme (`noshape_theme::scoped`, `print::paper_theme`), takes it for the page and builds it again as it was;
   the `print` op does the same. In the assembly it waits for a background build that holds the cache. Light theme's finished sketch line `view3d.sketch.inactive` went from `#999999` (2.85:1 on white) to `#8a8a8a`, on screen too, and is now in the theme's contrast check.
   A colour the user picked in Graphics preferences stays. Test `a_sketch_line_reads_on_the_printed_page` (`part_studio/new_look_tests.rs`): a finished, a selected and an edited sketch's line at least 3:1, and the view as before afterwards.
2. Same commit, test `hovered_and_selected_show_at_once`: every frame the 3D view shows while an edge or the cube's top face is hovered has the old or the final colour, none between; a feature row's first frame after the move or click equals its last.
   Both tests start themselves once per theme (`NOSHAPE_THEME` is the process's).
3. `48b35d86e5` **Glyphs:** the icon set (`icons/flat`) already has its own arrows, checks and crosses, 2 to 2.25 units with round ends. Typed-in ones in `os_ui.rs` that differed now go through `os::plain(glyph, size)`: chevrons from 14 points up, the bold check,
   the dialog's x and the small bold cross (heavier line, shown at 10 points). They match and stay: `GLYPH_CLOSE`, `GLYPH_EXPANDED`, `GLYPH_COLLAPSED`, chevrons up to 12 points. Not touched: drawing-ui's two select carets (filled, design's area).

**Runs, all detached (`systemctl is-active look-<unit>`), results in `/root/look-scratch/`. Start none twice:**

| Unit | Host | What | Log, result |
|---|---|---|---|
| p1 | ymini2 | look-paper: clippy, then only the two new tests; synced before the glyph commit | p1.log, p1.finished |
| ck4 | ymini | look-screens as rebased: clippy and tests of 8 crates | ck4.log, ck4.finished |
| s0 | spark, slot ticket of 17:15 | 212 windows: 53 scenes with `bin/cur` in light and dark, and v0.4.111 in both Classic themes | s0.finished; win/s0/s0/{light,dark}, win/s0/clu1/classic-* |
| e1 | spark, ticket of 17:58 | 19 scenes of the empty, error and loading states, light and dark (`v3/mk2.py`) | e1.finished, win/e1/e1 |
| c1 | spark, ticket of 17:58 | the 53 scenes with our app in both Classic themes | c1.finished, win/c1/clu2/classic-* |
| gh-main | here | GitHub's performance run after the 17:00 release | gh-main.finished |

Finished: tt1 and tt2 (clippy and tests of the seven crates before the rebase): exit 0. The app `s1` on spark (`bin/cur` points at it) was built at 17:58 from the code before the rebase (tag `look-s1`), with the empty states in it.
Asked the lead whether s0 and e1 may go to the front of spark's queue (`SLOT_FIRST=1`); not answered yet, so they keep their place.

**Then:**
1. p1: fix what is red; then `touch -c` the files of both commits and run `p1.sh p2 ymini2` (all tests of its crates; add `-p noshape-history-ui` for the glyphs), then land look-paper.
2. ck4 red: fix. Its result covers all of look-screens.
3. **The user is waiting for pictures.** Contact sheets first: `python3 /root/look-scratch/sheet.py s0 light out.png <scene>[:NN] ...` (scene without `s-`; NN is the step's number from 1, default the last; many scenes end by closing the dialog, so name the step), never at full size. Mend, then send the lead the names of the best
   full-window ones of history, releases, Feature Studio and the empty states, light and dark (`show-<screen>-{light,dark}.png` in `/root/lead-scratch/design/`). Not judged yet: compare's blue and red bars on rounded rows, merge table's stripes, Isolate's legend track, notices' x,
   measured values' lines, release dialog's bands. In e1, `e-rel-add-none` clicks a tab at a guessed place (560,300), so it may show the wrong tab.
4. Classic compare: move `win/c1/clu2` into `win/s0/`, then `ccmp.py s0`. After the last code change, build again (`v6b.sh s2`) and repeat it, because s1 is from before the rebase.
5. Land look-screens after design's branches. Then remove s1, `cur`, the copies on spark, ymini and ymini2, the tag and the worktrees.

**GitHub performance:** the last run seen, 51463304602: Linux failed, Windows cancelled at 90 min. Red: the next cause.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `v6b.sh <bin>` builds look-screens as checked out (`v4b.sh`: look-notes) on spark into `~/tmp/look/bin/<bin>` (log `b-<bin>.log`); `v5.sh <run>` shoots `v3/jobs-<run>.txt` there (3 apps) into `win/<run>`;
`seq7.sh` does one after the other. `v3/sc` holds the scenes, `v3/host/job.sh` one window. Pages are 992 px tall on a 1000 px display: crop them. `flange.noshape` with `flange.xdo` is the app without a script.
`wake.sh <name>...` waits for the first `<name>.finished`; `landed.sh <sha> <worktree> <name>` writes one when a land is on main or failed; `r3.sh start <name> <host> look-notes <crates>` is clippy and tests
(`touch start.finished` first). The land queue runs clippy and the full tests itself, so with ymini and spark busy go straight there.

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
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; look-paper has the test, not run yet.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- look-screens and look-paper (code, above) and look-notes (only for this file): `git checkout --detach origin/main` in look-notes, commit it by name (never `-a`: `f81dbc1b89` put design's handoff back to an older version that way), land, back to `pics/u4`.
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
