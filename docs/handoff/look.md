# look: handoff (2026-12-24, 04:25 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (`10cafa07`), the performance
fixes (`11a078b208`, `bf7aee12ae`), DM Sans in the 3D view and the dimension and pattern label boxes (`0ecae8e6eb`, `0c654e038e`; the boxes
have not been looked at in the app yet, light and dark), a selected plane's name (`251c113279`), the lead's six points on the state sheets
(`9d2e92d182`, `2488170aca`: `Look::solid_marks`, regions one amber, filled plane handles). Point 4: live shows no difference for a selected face,
vertex or plane under the pointer (behaviours.md, "Hover / select look matrix"; an edge adds its midpoint mark), so our brighter amber is gone.

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`; `wake.sh <name>...` waits for the first)

1. **New state sheets, run `s3`** on vibe2 (unit `look-s3`, in the slot's line; app `9d2e92d182` in `~/tmp/look/noshape-lit`, `s3.ready` there): every scene
   again with edge, sketch line, constraint tile (`lk-tile`, new: shots 3 to 7 are line hovered, tile hovered, click, line hovered, tile hovered; not tried yet)
   and cube corner, bracket and callout. Pictures come to `win/s3/states/<theme>/<scene>`. Then `draw/states.py s3 s3 states3` (add the tile row),
   look at crops, full sheets to `/root/lead-scratch/design/look-states-{light,dark}.png` (still the old ones there), paths to the lead: they go to the user.
   Plane handles and the region's amber have been seen in no picture yet: look at those first. The app lacks `2488170aca`.
2. **Empty pages and loading states**, worktree look-empty, branch `agent/look-empty`, three commits on design's `d973508424`, last `699332d051`. Clippy, all unit
   tests of the ten crates and the style guard pass; the gallery page has been looked at, light and dark (`/root/lead-scratch/design/look-empty-gallery.png`).
   - Unit `look-ge1`: the app built on spark (behind the nightly deep tests, up to 09:00 UTC; from the tree before `699332d051`), then `look-ge1-pics`: 13 scenes
     with empty pages, light and dark, to `win/ge1/empty/<theme>/<scene>`. Look at them.
   - Classic is the same by calculation only: compare it in the app before landing.
   - Not done: preferences' "No tools added" (that crate has no noshape-ui); the panels' "Learn more" links keep their mapped colour.
   - design sends its new hash when it rebases (its land 2 was queued again at 04:20): `git rebase --onto <new> d973508424`. It lands after design-ui.
   - The gallery's pictures on a Mac: `gal.sh <name>` with line 515 of `vendor/gpui-pre-wgpu/src/wgpu_context.rs` patched to include `METAL`, as `g4.sh` does
     for its run; never commit that.
3. **GitHub performance.** The branch run 51463304602: both macOS jobs green (38 and 39 min, big models included), the ones that had wedged. Linux and Windows never
   reached the benchmark (the build from source was killed, and over 90 min); normal runs download the release. The branch and the Macs' folders are deleted.
   Unit `look-gh-main` writes `gh-main.finished` with the first run on main after the 05:00 UTC release: read it. Red: the next cause.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well).

## Waiting on others

- **design's land 2.** After it: the constraint tiles again (new sheet), the two preference rows, and the state sheets once more if its colours
  change them. Keep main's `[view3d]` values where its theme files conflict.
- **design's `[icon]` table** has `secondary-line` with my two values; when it is on main, `icon_roles.rs` reads it and its own table goes.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads): `#a6a6ab` light, `#808086` dark.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

1. Gold outline of a configured dimension (`0xffc20e` in sketch.rs) is still a fixed colour.
2. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- `look-handoff` (all landed; the pictures test runs from it), `look-empty` (item 2) and `look-notes` (this file, detached; for pictures check out `agent/look-pics`). Commit this file by name, never `-a`: `f81dbc1b89` put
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
