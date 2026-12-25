# look: handoff (2026-12-25, 01:09 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Preferences, the lead's review points, and since 21:11 look-paper (`1671213497`, `6d6969a8ea`): a dark view prints and downloads in the light
theme's colours, the test that hovered and selected show at once, arrows and checks in the icons' line. For the 05:00 release the lead has `/root/lead-scratch/design/look-shas-0500.txt` (38 commits, all on main).

**Lead's orders that hold (25 Dec):**
- **First: the Documents pictures.** The user waits for exactly those: `show-docs-{light,dark}.png` with real previews and one hovered card; tell the lead at once. SLOT_FIRST on spark is allowed for Documents rounds until they are good (01:05), nothing else;
  build inside that job (`u8j.sh`). Previews of a tall, a wide and a square part must be whole on rows, on cards and in Details. If a round isn't clean, only Documents in the next ones.
- Every page of mine at 200 %, light and dark, before a picture goes out: rule "No divider next to a card" in docs/DESIGN.md. Pictures are whole windows: `keep.py` refuses others.
- vibe2 only for the land queue until qa's verdict on the release. spark: one job at a time, in its queue; if it stops answering, start nothing and tell the lead. ymini2: qa's release checks go first. Never wait for the lead. End the turn at 180k.

## NOW: look-screens (worktree `look-screens`, branch `agent/look-screens` = `parked/look-screens`, `e6128bc5bc`)

Land it once the Classic compare is clean and ck12, ck14, ck15 are green; no deadline. design rebases on it after: tell it then the split tool's hard right edge when picked (`split_tool`, button.rs), the line above Parts (8 px room left,
13 right), the assembly toolbar's fit sums, the lower style_guard counts.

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

**Runs, all detached (`systemctl is-active look-<unit>`), results in `/root/look-scratch/<name>.finished`. Start none twice:**

| Unit | Host | What |
|---|---|---|
| u8 | spark | `u8j.sh u8`: build, Documents (`win/u8/docs-*`: 1 rest, 2 hovered card, 3 Motor plate picked, 4 both, 5 tall part picked, 6 wide part picked), shortcuts, company |
| ck12, ck14, ck15 | ymini2 | clippy and tests of its crates, one after the other; rsync later commits into the copy before a run starts |

**Then:** 1. Documents to the lead. 2. The rest on spark with ordinary tickets, `kk.sh` one after the other: u4 (lead's four points, PDF tab, analysis labels, snippets, merge), ka and kb (Classic compare against v0.4.111), u5 (41 menus and dialogs), kc
(the same in Classic); their units were stopped at 01:07 to free the queue. 3. `ccmp.py ka|kb|u4|kc`: a difference can come from another agent's work since v0.4.111. 4. Re-save `show-feature-studio`, `show-history`, `show-compare` with `keep.py`.
5. Rebase, style guard, land (`land1.sh look-screens lscreens` detached), tell design and the lead. 6. Remove `~/tmp/look` and `~/agents/look-*` on vibe2 and spark, the copies on ymini and ymini2, the tag `look-s1`, the worktrees look-next and look-screens.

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
