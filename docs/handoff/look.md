# look: handoff (2026-12-25, 16:45 UTC)

Owns the icons, the 3D view's look and the view cube, and the new look of Documents, Preferences, company settings, history, releases, Feature Studio, section view, Isolate, the analysis panels, tool search, shortcuts, help
(docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`). The new look shows only with `NOSHAPE_THEME=light|dark`; Classic is to stay v0.4.111's, pixel for pixel.

**Lead's orders that hold (25 Dec):**
- 13:54: after the compaction read a picture only when a script has shown that it changed (`ccmp2.py`, `keep.py`); then crops of the changed place.
- 13:24: one message with the paths once Compare, the narrow windows and look-panels are checked at 200 %, light and dark.
- Every page at 200 %, light and dark, all four edges and every line, before a picture goes out; rule "No divider next to a card" (docs/DESIGN.md). Pictures are whole windows. Look at crops, not at whole pictures.
- In every narrow pane, at the smallest width, fields and buttons stay inside; send the paths after.
- An icon or word that doesn't fit whole is hidden, never drawn half.
- Shared fixes go into the shared components (crates/ui, app-core's `ui.rs` and `os_ui.rs`), not into one screen. Design hears which commit has them; it was over 200k, so the lead passes on `/root/lead-scratch/design/note-look-to-design.txt`.
- spark (the user's machine): replays, pictures and the builds they need, one job at a time in its queue, 5 apps, at most 40 min; if it stops answering, start nothing and tell the lead. Checks on ymini and ymini2, never the same twice. vibe2 only for the land queue.
- While I work the turn ends with waits in the background; at most 40 lines per command.
- `bin/s3` on spark (= `5cb2a399c2`): design's Classic compare reads it; leave it until design says it is done.
- Never wait for the lead; end the turn at 180k. Read crops of what is suspect, never whole pictures (sessions reached 331k and 246k).

**Context:** `grep -n` first, at most 40 lines cut at 160 characters, `git diff --stat` instead of the diff; a picture only when a script has shown that it changed.

## NOW 1: two jobs from the user (lead, 16:36 and later), before everything else

Rules on main (`ec2c9b350f`, docs/DESIGN.md): "A shadow is never cut", "Rounding is a scale", "One thing is drawn by one component", "Items come in five sizes" (the last two: `git fetch`, then read them; not read yet).

**A. Cut shadows. Worktree `/root/projects/noshape-wt/look-shadow`, branch `agent/look-shadow` on main `ec2c9b350f`, one commit `08df3ea893`. Not compiled yet, not queued.**
- Cause: a studio's 3D view is an opaque picture that starts exactly 8 px below the toolbar's card (slot 54, card 46) and is painted after it, so the shadow ends there (243 at once instead of 239). The drawing's sheet, the list's and the side panel's right edge: the same. `notice_row` (the bar over the
  toolbar) also painted the ground over the shadow.
- Fix: a layer under everything. `Window::paint_behind` (patch in `vendor/gpui-pre/src/{scene,window}.rs`: `push_behind`/`pop_behind`, replayed with cached views; what is inside gets orders below `FRONT`). `crates/ui/src/ground.rs`: `ground()` (the one ground, first child of the window), `behind(content)` (a view's picture),
  `ground_fill(own)` (a fill between cards: clear in the new look, `own` in Classic). Used in `viewport.rs`, `drawing_view.rs`, `workspace.rs` (root and title bar), `shell.rs` (tab bar, `notice_row`: no fill, no second shadow), `assembly_view.rs`, `part_studio/mod.rs` (the area no longer clips its dialogs' shadows, only the marks'
  layer is clipped), `feature_studio.rs`. Classic: the relative order is unchanged, so no pixel should differ; compare before landing.
- Checks written: `ground_tests.rs` (`a_view_lies_under_the_shadows_of_the_cards`, light and dark; uses the new `painted_shadows()`), and `tools/ui-parity/shadow_edges.py <light|dark> <pictures>`: reads pixels on all four sides, ends with 1 at a jump of 2 levels or more to the bare ground along 40 px. On the old show pictures
  it finds the user's cut (below, y 106, 4 levels light, 2 dark) in 25 of 37 light and 24 of 37 dark ones.
- Running: unit `look-sa` on ymini, clippy of ui, app-core, part-studio-ui, assembly-ui, drawing-ui, feature-studio-ui -> `sa.finished`. `noshape` (workspace.rs) isn't in it. Then tests of ui, app-core and noshape (with `t3.sh`; crate names need the `noshape-` prefix, the app is `noshape`).
- Still to look at: dialogs in the drawing's canvas (still `overflow_hidden`, so their shadow can end at the strip); cards in scrolling areas; Documents, Preferences, company settings (their page card is painted last, no cut found by reading); `border_t_1` on the drawing's canvas; the document window while it loads (`files.rs:87`).
- Then an app build on spark for pictures (light and dark; Part Studio, assembly, drawing, Variable and Feature Studio, Documents, Preferences, a dialog, a popover), `shadow_edges.py` over all of them, Classic against v0.4.111, land at once. Pictures at 200 % of a few places to the lead with the paths.
- In shell.rs only fills and clipping: design changes the radii there.

**B. One title bar in crates/ui for all windows, 40 px high (nothing written yet).** With A in one go; pictures of both windows' top at 200 %, light and dark, with the shadow ones.
- Today by hand: `crates/app/src/workspace.rs` `render_title_bar` (about line 1015; "navbar-logo": logo 24, gap 10, 125 wide, `ml(-2)`, focus ring 2 px, Enter and click open Documents, menu's ink at x 147), `crates/start-ui/src/start_window.rs` `render_title_bar` (about line 3024; "start-logo": 220 wide, logo 22, gap 5, `pl(8)`,
  `noshape_ui::brand()`; the menus' block 388 wide), `crates/app/src/files.rs:90` (the loading document's bar). Look for others with `grep -rn "TitleBar::new()" crates`.
- Wanted: logo 22 and 5 px as on the Documents page (the user says that one is right), the same x in every window; `shell.navbar` 52 -> 40 (light.toml; `navbar_h()`; check what hangs from it: the bell's panel, menus, toolbar's top); everything on the middle line: logo, name, menu, document name, search field (32), buttons at the right,
  the Mac's window buttons (now about y 16 with the logo at 26: their position in the window options), Windows' and Linux's window buttons too. The room to the first card stays even with the sides. Focus ring, click and hit areas stay. New look only, Classic pixel for pixel.

**C. The list for the lead (not started):** what my screens draw by hand that another screen draws too (search fields, headers, dropdown buttons, empty states), with file and line, most visible first; fix those in my screens on the way.

**D. When design's scales are on main** (rounding xs, sm, md, lg, xl and the computed "+"; sizes xs 20, sm 28, md 32, lg 40, xl 48; until then the existing 32): move Documents, Preferences, company settings, history, releases and Feature Studio to them.

## NOW 2: look-panels (12 commits on design's `8b46724fd7`), not queued to land

New look only, Classic's branches kept. It lands after design-screens (not on main at 16:42; design leaves `8b46724fd7` as it is and says so if a rebase rewrites it). In it: section view, Isolate, analysis panels, tool search (`finder.rs`), About, system check, merge and restore, dialogs' titles (`modal_words`, `modal_cross`, `modal_word`,
`modal_top`), Compare's version names and the large headings of Preferences, merge, Where used, custom properties and release comments in the title size (`name_size`).
**Checks on this base:** clippy clean on all ten crates (14:12); tests of ui, app-core, history-ui, release-ui, preferences-ui and noshape passed (14:30). part-studio-ui, assembly-ui, feature-studio-ui and variable-studio-ui passed before the rebase; run them once design-screens is on main. Style guard passes.
Then: Classic against v0.4.111 from the pictures, land.sh. Afterwards remove its worktree and the copies `~/agents/look-next` (spark) and `~/noshape-host/agents/look-panels` (ymini2).

## NOW 3: its pictures, one ticket on spark (unit `look-chain6`), still behind qa's at 16:42

The ticket `ns` lies in `~/.slot-aside-qa` and comes back by itself; never move it by hand. `jobs-ns.txt` (12 jobs with `s6`: narrow windows, Classic workflow), then `before-pn` builds look-panels as `bin/s7`, then `jobs-pn.txt` (278 jobs: Compare four ways, Preferences, Where used, the panels and dialogs in light and dark, most also at
900 x 560, then Classic `clu1` against `clu2`). `sy7.sh` sends the newest source and lists; run it after every commit while the ticket waits. A ticket ends after 1150 s: rerun what was cut off. Unit `look-colpn` fetches; `wake.sh ns pn` waits at most 2 h ("nothing after 2 h" means start it again).
Then `ccmp2.py ns` and `pn` for Classic, `shadow_edges.py` and crops at 200 % for the new look, Compare as show-compare-{light,dark}.png, the others as show-<screen>-{light,dark}.png, one message to the lead with the paths. These pictures still have the cut shadow; if the ticket hasn't started when A is good, put A's commit into its source first.

## My screens and their state

| Screen | State |
|---|---|
| Documents, shortcuts, custom properties, numbering, Feature Studio and its search, release settings, workflow, history | on main; pictures shown or taken by the lead |
| Compare | on main with the readable blue row; picture to be taken again (NOW 3) |
| Section view, Isolate, analysis panels, tool search, About, system check, merge and restore, workspace protection, publish, version Properties, configuration dialogs, revision history, release candidate | in look-panels; no picture yet (NOW 3) |
| Release dialog, Preferences | small changes in look-panels; `show-release`, `show-prefs`, `show-prefs-dialog`, `show-prefs-keys` to be taken again with `s7` |
| Help window | clean in crops at 200 % (900 x 560, light); not shown yet |
| Create version | title changed in look-panels; not judged |
| Empty history | on main; `show-history-empty` is from 24 Dec 22:02 |
| Icons, 3D view, view cube | on main; nothing open but the list below |

For design (its list): the Custom tables panel is still square and flush with the window's right edge; Measure's row at the card's edge and dropdowns without a fill (in the note).

A run can play first in another's ticket: its name in `v3/first-<other run>` (copied to spark), then `np.sh <run>` fetches it.

`~/tmp/look` on spark goes only once design is done with `bin/s3`.

- Toolbars: `toolbar_room` and `toolbar_set_gap` (shell.rs) give the fit the new look's own widths; test `the_toolbar_never_cuts_a_tool_off` (500 to 2000 px, with linked custom features too).
- **The style guard binary knows its worktree from when it was compiled**: `CARGO_MANIFEST_DIR=$PWD rustc --edition 2024 --test tests/style_guard.rs -o /root/look-scratch/guard/p` in that worktree's crates/app first. On `8226090b3c` it passes.

**GitHub performance:** green on all systems after the 17:00 release of 24 Dec.

**Two traps.** Never stop a compile: a killed one left stale objects and drew a red part (check the pixel at 940,470 of `lk-show/01.png`, light about 167,169,171). And rb.sh keeps file times: `touch -c` files edited while
a run of the same worktree was building, or the next run compiles the old ones.

**How to run, `/root/look-scratch`:** `c3.sh <name> <host> <worktree> <crates>` is clippy alone, `t3.sh` (same arguments) tests alone, `r4.sh <after> <name> <host> <worktree> "<clippy crates>" "<test crates>"` both after another run; `syncq.sh <worktree> <mac> [commits]` hands the newest source to a run that still waits in a Mac's queue. `b16.sh` (old: its worktree is gone; `v3/before-pn` builds now) built look-next on spark as `s6` (touches the changed files first, refuses a build that is the same as before); `ks.sh <run> [apps]` shoots `v3/jobs-<run>.txt` there in one ticket into `win/<run>/` and survives a dropped connection; `col.sh <run>` only fetches; a run without `done` was
cut off: run the missing jobs. `ccmp2.py <run>` writes `<run>.cmp` (second box leaves the update bar out). `sheet11.py <out> u11 <scene/nn> x y w h…` light above dark at 200 %, `pairs.py`, `small.py` overviews. design's `ground_lines.py` lists lines on the ground (dimmed studios,
dialogs' own edges, key caps are harmless). `r3.sh <after> <name> <host> <worktree> <crates>` is clippy and tests once `<after>.finished` is there (`go.finished` is); it never falls back to vibe2. `v3/sc` holds the scenes, `v3/host/job.sh` one window; names ending in `-min` run at 900 x 560.
Start everything detached: `systemd-run --unit=look-<x> -E HOME=/root -E PATH="$PATH" bash …`. land.sh takes over 10 minutes at times.

## What still shows the old look in my area (read in the code, 13:20)

- The 3D view, sketch and cube: nothing found. Fixed greys that read in both themes stay: control polygons, a sketch's dots in an assembly, a picked region's corner dots, the interfering material's red, the analyses'
  colour scales. Previews in black and white lie on white paper.
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; LOWER_STYLE_GUARD=1 CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/p`. Contrast: `python3 /root/look-scratch/contrast/new.py`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3; gloss 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; test `hovered_and_selected_show_at_once`.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- look-shadow (`agent/look-shadow`), look-panels (`agent/look-panels`); look-notes only for this file: `git checkout --detach origin/main` there, commit it by name (never `-a`), land. Three is the limit.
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
