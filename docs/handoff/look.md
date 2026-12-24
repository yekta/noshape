# look: handoff (2026-12-24, 22:45 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Preferences, the lead's review points, and since 21:11 look-paper (`1671213497`, `6d6969a8ea`): a dark view prints and downloads in the light
theme's colours, the test that hovered and selected show at once, arrows and checks in the icons' line. For the 05:00 release the lead has `/root/lead-scratch/design/look-shas-0500.txt` (38 commits, all on main).

**Lead's orders that hold (24 Dec, 22:40):** until qa's verdict on the 05:00 release **vibe2 is kept for the release: no builds, no tickets there** (so the Classic compare waits too). **spark is open for small jobs** (docs/DECISIONS.md, 22:19): one job
at a time, through its slot; if it stops answering, start nothing again and tell the lead at once. ymini's tickets stay as they are; ymini2 stays quiet for qa. At most 40 lines of output per command; contact sheets or one crop, never each full picture; end
the turn at 180k with this file landed; never wait for the lead.

## NOW: look-screens (worktree `look-screens`, branch `agent/look-screens` = `parked/look-screens`, `261816ac46`, 14 commits on main `6df9afda98`)

Isolate, tool search, analysis panels, Feature Studio, history, releases (design has drawings, assemblies and the shared parts). Up to `9b96c3fcf9` clippy and the tests of its crates are green (ymini); the last two commits are in ck10. **It stays parked until the
Classic compare is clean, then it lands, for the release after 25 Dec 05:00.** design lands after it (`parked/design-screens` sits on `e14dcebf09`): tell design when it's in, and before then if `side_body`, `list_panel` or `toolbar_slot` change.

| Screen | State |
|---|---|
| Isolate: panel, slider, Make transparent | done; seen in the s0 pictures |
| Tool search | done; seen |
| Analysis panels (curvature, draft, thickness, zebra, deviation, interference, connection, mass, measure) | done; the angle labels' ink in dark mended after s0, not seen again |
| Section panel | design's, done |
| Feature Studio | done, seen in u1; real code with a notice comes with u2 |
| History, compare, merge, protection | the panel as a card is clean in u1; Compare's bar now stands on the toolbar's card (`toolbar_notice`, `notice_row` in shell.rs; version and protection bars too), its units no longer cut off: judge in u2 |
| Releases, drafts, Company settings (numbering schemes) | numbering schemes opens; mended after u1, judge in u2: Approvers' help icon (was an empty box), workflow diagrams in the theme's colours (were white in dark), Preferences' headings, one left edge |
| Empty, error, loading | done; the empty history is clean and copied (`show-history-empty-{light,dark}.png`) |
| Printing: 3D view | light colours in every new theme (on main) |
| Printing: drawing | takes no colour from the theme; test `a_drawing_prints_the_same_in_every_theme`, parts' colours equal in light and dark (theme test) |

- **The panel as a card (lead's wish, 20:35):** `ui/src/shell.rs`: `side_panel(panel, width)` beside the left bar, `side_body(root)`, `set_side_panel_open` (once, in workspace.rs; `list_panel`, `toolbar_slot`, `studio_sheet` follow it), `compare_pane`.
  Create version is a dialog and there is no Comments panel, so neither needed it.
- **Tests:** `every_page_of_company_settings_opens_in_every_theme` (release-ui; the crash in Numbering schemes was a second `.hover()`), `a_drawing_prints_the_same_in_every_theme` (drawing-ui), `parts_have_the_same_colours_in_dark` (theme).
  A test that needs the new look starts itself per theme with `noshape_ui_test_support::run_in_each_theme`.
- `python3 /root/look-scratch/unmapped.py [part of a path]` lists typed-in colours that no theme maps. What it still shows in assemblies and drawings is design's; black ones are shadows.

**Runs, all detached (`systemctl is-active look-<unit>`), results in `/root/look-scratch/`. Start none twice:**

| Unit | Host | What | Log, result |
|---|---|---|---|
| ck8, ck9, mut (finished) | ymini | clippy and tests of all its crates at `9b96c3fcf9`: exit 0. The settings test fails without the crash's fix and passes with it | ck8.log, ck9.log, mut.finished |
| ck10 | ymini | clippy and tests of ui, release-ui, history-ui, app-core, feature-studio-ui, noshape at `261816ac46` | ck10.log, ck10.finished |
| sp (`sp.sh s2 u2`) | spark | the app of `261816ac46` is built there (exit 0, 22:4x); shoots 12 windows in its slot (at most 20 min): `s-rel-rc-dialog s-rel-view-workflow s-rel-settings s-fs-code-notice s-ver-compare-no-differences s-ver-history-open`, light and dark. No retries | b-s2.log, u2.finished (`NO APP` when the build failed), win/u2/u2 |

My ticket u2 is out of vibe2's queue. vibe2 still has the app of about 22:16 (`~/tmp/look/bin/s2`) and v0.4.111 (`v111`), for the Classic compare. `/root/look-scratch/v3/jobs-u2.txt` has spark's paths, `jobs-k*.txt` vibe2's.

ops' spawn guard (its allowed file is now `ui-test-support/src/lib.rs`) has not run; the land queue runs it.

**Then:**
1. Judge with `sheet.py u2 light out.png <scene without s->[:NN]` (the dialog is step 2 of rel-rc-dialog, numbering schemes and releases are steps 3 and 4 of rel-settings, Compare is step 3), mend, copy the best full windows to
   `/root/lead-scratch/design/show-<screen>-{light,dark}.png` (history's too, now with the card) and send the lead the names, with `show-history-empty`. Company settings is a window of its own, 1280 x 900 at the top left: crop to it.
2. **Classic compare on vibe2**, only after qa's verdict on the 05:00 release (not queued yet): `v3/jobs-k1.txt` to `jobs-k6.txt` (212 windows: 53 scenes, both Classic themes, `v111` as clu1 and `s2` as clu2), one ticket each: `v7.sh k1` ... `v7.sh k6` in detached
   units one after the other, then `ccmp.py k1` ... `k6`. A difference can also come from another agent's work since v0.4.111: look before mending. Check first that `s2` there is from the commit to land, else build (`vb2.sh s2`).
3. Rebase, `land1.sh look-screens <name>` detached, tell design and the lead the sha. Then remove `~/tmp/look` and `~/agents/look-screens` on vibe2, the copy on ymini, on spark `~/tmp/look` and `~/agents/look-*`, the tag `look-s1`, the worktree.

**GitHub performance:** green on all systems after the 17:00 release of 24 Dec.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `vb2.sh <bin>` builds look-screens as checked out on vibe2 into `~/tmp/look/bin/<bin>`; `v7.sh <run>` shoots `v3/jobs-<run>.txt` there (3 apps, one ticket of 1150 s, app `s2`) into `win/<run>`
(on spark: `sp.sh <bin> <run>`, build and pictures one after the other). `v3/sc` holds the scenes, `v3/host/job.sh` one window. Pages are 992 px tall on a 1000 px display: crop them. `flange.noshape` with `flange.xdo` is the app without a script.
`wake.sh <name>...` waits for the first unseen `<name>.finished`; `landed.sh <sha> <worktree> <name>` writes one when a land is on main or failed; `r3.sh <after> <name> <host> <worktree> <crates>` is clippy and tests once `<after>.finished` is there
(`now.finished` is). land.sh takes over 10 minutes at times: only detached. A run waiting for a slot was synced when it started: rsync later commits into its copy as rb.sh does, before it starts.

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

- look-screens (code, above) and look-notes (only for this file): `git checkout --detach origin/main` in look-notes, commit it by name (never `-a`: `f81dbc1b89` put design's handoff back to an older version that way), land, back to `pics/u4`.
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
