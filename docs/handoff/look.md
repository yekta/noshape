# look: handoff (2026-12-25, 01:59 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Preferences, the lead's review points, and since 21:11 look-paper (`1671213497`, `6d6969a8ea`): a dark view prints and downloads in the light
theme's colours, the test that hovered and selected show at once, arrows and checks in the icons' line. For the 05:00 release the lead has `/root/lead-scratch/design/look-shas-0500.txt` (38 commits, all on main).

**Hold (lead, 01:20): until qa's release checks on the Macs are done, start nothing new on ymini or ymini2.** Nothing of mine waits or runs there; the checks run on spark instead.

**Lead's orders that hold (25 Dec):**
- **Documents is approved** (`show-docs-{light,dark}.png`; the quiet pill in dark stays), so SLOT_FIRST is over: ordinary tickets only. Next: shortcuts dialog and company settings (pictures there, see below), Classic compare, the remaining checks, then queue
  look-screens. The land queue is held until qa's last recordings are through: it can wait there.
- Every page of mine at 200 %, light and dark, before a picture goes out: rule "No divider next to a card" in docs/DESIGN.md. Pictures are whole windows: `keep.py` refuses others.
- vibe2 only for the land queue until qa's verdict on the release. spark: one job at a time, in its queue; if it stops answering, start nothing and tell the lead. ymini2: qa's release checks go first. Never wait for the lead. End the turn at 180k.

## NOW: look-screens (worktree `look-screens`, branch `agent/look-screens` = `parked/look-screens`, `6760028bea`, 32 commits, rebased on main at 01:58; not on main)

Land it once ka and kb are clean and ck14, ck15 and ck16 are green; no deadline. design rebases on it after: tell it then the split tool's hard right edge when picked (`split_tool`, button.rs), the line above Parts (8 px room left,
13 right), the assembly toolbar's fit sums, the lower style_guard counts.

New since 01:25: the arrow under Folders (`start_split_line`, `start_split_button` in ui/src/start.rs: 15 px high so that a 1 px line meets its middle, the line stops 6 px short; click area unchanged); a hovered or picked document's picture tile gives way to its
card's or row's colour (`start_picture(picture, group, on)`); company settings' pages start at one left edge, the revision table's line has the same room on both sides; the rule about controls on a line in docs/DESIGN.md. No other screen has a handle on a divider.

Since 24 Dec 23:35: Documents, Preferences, company settings, shortcuts, help, system check on the window's ground with one card (`page_top`, `page_alone`); notices' lines to the card's edges; the current line's band; previews whole and without a
light rim (`decode_thumbnail`, `small_thumbnail`; gpui makes an image at least as tall as its own proportions ask for unless `aspect_ratio` is set); the shortcuts dialog; custom properties' table.

| Screen | State |
|---|---|
| Isolate: panel, slider, Make transparent | done; seen in the s0 pictures |
| Tool search | done; seen |
| Analysis panels (curvature, draft, thickness, zebra, deviation, interference, connection, mass, measure) | done; the angle labels' ink in dark mended after s0, not seen again |
| Section panel | design's, done |
| Feature Studio | done, seen in u1; code with a notice comes with u3 |
| History, compare, merge, protection | the panel as a card is clean in u1; Compare's bar now stands on the toolbar's card (`toolbar_notice`, `notice_row` in shell.rs; version and protection bars too), its units no longer cut off: judge in u2 |
| Releases, drafts, Company settings (numbering schemes) | numbering schemes opens; mended after u1: clean in u2 but the workflow popup (u3): Approvers' help icon (was an empty box), workflow diagrams in the theme's colours (were white in dark), Preferences' headings, one left edge |
| Empty, error, loading | done; the empty history is clean and copied (`show-history-empty-{light,dark}.png`) |
| Printing: 3D view | light colours in every new theme (on main) |
| Printing: drawing | takes no colour from the theme; test `a_drawing_prints_the_same_in_every_theme`, parts' colours equal in light and dark (theme test) |

- **The panel as a card (lead's wish, 20:35):** `ui/src/shell.rs`: `side_panel(panel, width)` beside the left bar, `side_body(root)`, `set_side_panel_open` (once, in workspace.rs; `list_panel`, `toolbar_slot`, `studio_sheet` follow it), `compare_pane`.
  Create version is a dialog and there is no Comments panel, so neither needed it.
- **Tests:** `every_page_of_company_settings_opens_in_every_theme` (release-ui; the crash in Numbering schemes was a second `.hover()`), `a_drawing_prints_the_same_in_every_theme` (drawing-ui), `parts_have_the_same_colours_in_dark` (theme).
  A test that needs the new look starts itself per theme with `noshape_ui_test_support::run_in_each_theme`.
- `python3 /root/look-scratch/unmapped.py [part of a path]` lists typed-in colours that no theme maps. What it still shows in assemblies and drawings is design's; black ones are shadows.

**What runs, all on spark, started 01:59** (`systemctl is-active look-chain3 look-cks`; `ssh spark '~/bin/slot --status'`; the pictures wait in the slot queue, the checks in the build queue, one lock for both). Each writes `/root/look-scratch/<name>.finished` when done;
`wake.sh <names>` in the background waits for the first unseen one. If spark stops answering (`doesn't answer` in a result), chain3 stops by itself: tell the lead.

`chain3.sh`, pictures, one ticket of at most 20 minutes after the other, with the binaries that are there (`s2` = `1993514aae`, look-screens before the rebase; `v111` = v0.4.111), results in `win/<run>/`:

| Run | Question | How to read |
|---|---|---|
| ka, kb | is Classic pixel for pixel as v0.4.111? (106 windows, `clu1` before, `clu2` after) | `python3 ccmp.py ka`, `ccmp.py kb`: lists each picture that differs with its box, or "missing"; 0 differ = clean. A difference can be another agent's work since v0.4.111: look at the box, then `git log v0.4.111..origin/main` for that file |
| u4 | new look, light and dark: analysis labels in dark, snippets, search pane, workflow diagrams, compare without differences, PDF tab | look at them at 200 %; `ccmp.py u4` for the PDF tab in Classic |
| u5 | new look: 41 more menus and dialogs, light and dark | contact sheets (`sheet.py`), then 200 % where something looks off |
| kc | the same menus and dialogs in Classic against v0.4.111 (82 windows) | `ccmp.py kc` |

A run cut off at 20 minutes has no `done` in its `.finished`: run the missing jobs again (`jobs-<run>.txt` in `v3/`, `kk.sh <run>`).

`cks.sh`, checks of the rebased source, one after the other (`t1.sh`, `r3.sh`); green = `clippy exit 0` and `tests exit 0`:
- **ck14:** clippy of ui, part-studio-ui, assembly-ui; part-studio-ui's `new_look` tests: does the toolbar cut a tool off (failed in ck13 on the test's own widths, mended in "the toolbar's test measures Search tools…")?
- **ck15:** ui, theme, start-ui, with the new test `a_rows_preview_is_whole`.
- **ck16:** app-core, release-ui, history-ui, feature-studio-ui, preferences-ui, noshape. ck12 had these tests green before the rebase, and one clippy error, since mended.
Don't rsync or build look-screens on spark while they run. Files edited meanwhile: `touch -c` them.

**Pictures clean and saved in `/root/lead-scratch/design/` (light and dark):** `show-docs`, `show-shortcuts`, `show-release-settings`, `show-numbering`, `show-custom-properties`. The last four are new since the lead's approval of Documents: name them in the next report.

**Then:** 1. Judge ka, kb and the checks as they come; mend, commit, run only what failed again. 2. Style guard, `git fetch`, rebase if main moved, `land1.sh look-screens lscreens` detached (it may wait in the held queue); tell design and the lead the sha.
3. u4, u5, kc; what they show goes in a commit of its own if look-screens is already queued. 4. Re-save `show-feature-studio`, `show-history`, `show-compare` with `keep.py` (from u4 and u5). 5. When landed, remove `~/tmp/look` and `~/agents/look-*` on vibe2 and
spark, the copies on ymini and ymini2, the tag `look-s1`, the worktrees look-next and look-screens.

A picture round of an edited look-screens: `u8j.sh <run>` as a unit builds and shoots in one ticket, but takes SLOT_FIRST: drop that word from it first.

- Toolbars: `toolbar_room` and `toolbar_set_gap` (shell.rs) give the fit the new look's own widths; test `the_toolbar_never_cuts_a_tool_off` (1100 to 2000 px, with linked custom features too).
- **The style guard binary knows its worktree from when it was compiled**: `CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/g` in that worktree's crates/app first. On `8226090b3c` it passes.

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
