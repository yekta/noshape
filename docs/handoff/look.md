# look: handoff (2026-12-24, 07:17 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (`10cafa07`), the performance
fixes (`11a078b208`, `bf7aee12ae`), DM Sans in the 3D view and the dimension and pattern label boxes (`0ecae8e6eb`, `0c654e038e`), a selected plane's name (`251c113279`), the lead's six points on the state sheets
(`9d2e92d182`, `2488170aca`: `Look::solid_marks`, regions one amber, filled plane handles). Point 4: live shows no difference for a selected face,
vertex or plane under the pointer (behaviours.md, "Hover / select look matrix"; an edge adds its midpoint mark), so our brighter amber is gone.

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`; `wake.sh <name>...` waits for the first)

1. **Two small fixes**, worktree look-handoff, not landed: `c19e4d52d8` (a region picked outside its sketch as clear an amber as in it) and `8297225895`
   (a lit edge's midpoint ring lies whole on the solid band). Unit `look-s4`: theme, scene and part-studio-ui's hover tests on ymini (`t4.finished`), and
   the app on spark behind bool's suite (never ahead of bool's gate), then every scene, light and dark, to `win/s4/states/<theme>/<scene>` (`s4.finished`). Green: land both.
2. **The final state sheets**, from s4: `python3 -W ignore draw/states3.py s4 s4 states4`, look at crops (constraint tile row, regions, midpoint ring), full sheets to
   `/root/lead-scratch/design/look-states-{light,dark}.png` (the ones there are the old look), paths into this file and to the lead, who reviews
   them before the user sees them. Point 4's answer: live shows no difference for a selected face, point or plane under the pointer; an edge and a
   shown sketch line only add the midpoint mark; ours does the same.
   The same run takes `lk-prefs` (shortcut and toolbar rows of Preferences), `lk-dim`, `lk-lpat`, `lk-spat` (label boxes): look at them too.
3. **Empty pages, spinner, loading states and the icons' tones from the theme**, worktree look-empty, branch `agent/look-empty`, pushed as `parked/look-empty` (without the last
   commit, the icon tones, until unit `look-i1` is green), five commits on design's `d973508424`. Empty pages: tests, style guard, pictures and the Classic compare are done.
   It waits for design's new hash (the lead, 24 Dec 07:3x: don't rebase onto a guess; the lead itself is stopped by the user), then `git rebase --onto <new> d973508424`, check, land.
   Not done: preferences' "No tools added" (that crate has no noshape-ui); the panels' "Learn more" links keep their mapped colour.
   The gallery's pictures on a Mac: `gal.sh <name>` with line 515 of `vendor/gpui-pre-wgpu/src/wgpu_context.rs` patched to include `METAL`, as `g4.sh` does; never commit that.
4. **GitHub performance.** Both macOS jobs are green (branch run 51463304602). Linux and Windows never reached the benchmark there. Unit `look-gh-main` writes
   `gh-main.finished` with the first run on main after the 05:00 UTC release: read it. Red: the next cause.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well).

To clean up when item 2 is done: `noshape-green`, `noshape-lit`, `s3.ready` in vibe2 `~/tmp/look/`; `bin/{gbase,ge3,s4}` and their `.ready` files on spark.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. Gold outline of a configured dimension (`0xffc20e` in sketch.rs) is still a fixed colour.
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- `look-handoff` (item 1; the pictures test runs from it), `look-empty` (item 3) and `look-notes` (this file, detached; for pictures check out `agent/look-pics`). Commit this file by name, never `-a`: `f81dbc1b89` put
  design's handoff back to an older version that way.
- `agent/look-window` stays in git for its pictures-only commits (the shadow, the `NOSHAPE_PICTURES` switch); never to land.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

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
