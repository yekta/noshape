# look: handoff (2026-12-24, 02:20 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the click fix, the 3D icons, thin lines, the 3D look from the theme files, the lead's picture notes (`10cafa07`), the performance
fixes (`11a078b208`, `bf7aee12ae`), DM Sans in the 3D view and the dimension and pattern label boxes (`0ecae8e6eb`, `0c654e038e`; the boxes
have not been looked at in the app yet, light and dark).

## In flight (systemd units on vibe; each writes `/root/look-scratch/<name>.finished`)

1. **A selected plane's name stays readable, `33e187ff33`** (was `093ae3734e`; worktree look-handoff, branch `agent/look-font`, on main of 02:15).
   Its first check (`p1`) did not compile, a slip of mine in builder.rs; fixed, **not compiled since**. Unit `look-p2` (ymini): clippy, tests, pictures.
   Then: look at `shots/p2/live-30-features-plane-{light,dark}.png` (new), Classic must equal `f1` (`draw/count.py shots/f1 shots/p2`), land.
2. **Empty pages and loading states, `982239f3e9`** (worktree look-empty, branch `agent/look-empty`, on design's `d973508424`). **Neither compiled nor
   seen yet.** Unit `look-e1` (ymini2, waits for the slot): clippy, unit tests, the style guard; log `mac-e1/`.
   - design left these to me: `crates/ui/src/{empty,progress}.rs` (new), app-core `display_cache.rs` and `notifications.rs`, part_studio `pending.rs` and
     `thickness.rs`, the empty and loading branches of `start_window.rs`, the panels' "No ..." lines; tables `[empty]` and `[progress]`.
   - Done: one shared spinner (`noshape_ui::spinner`), the loading page, the ring over the 3D view, the update's bar, the import steps' colours, the
     Documents page's sign per place, one size and ink for the panels' pictures, the "No ..." lines, a gallery page "Empty and loading".
   - Not done: `thickness.rs`; preferences' "No tools added" (that crate has no noshape-ui); the panels' "Learn more" links keep their mapped colour.
   - Next: `gal.sh g1` (the gallery's pictures, ymini2) only after e1 has ended (same tree), look at them, then the app in light and dark. Classic is the
     same by calculation only: compare it. design sends its new hash when it rebases: `git rebase --onto <new> d973508424`. It lands after design-ui.
3. **Pictures `s2` on vibe2**, unit `look-s2` (`~/tmp/look/s2.out`, waits for the slot behind psui's build; starts only at a load under 24): the edge and the
   sketch line away from their midpoints, the cube's corner, edge and arrows under the pointer, the bracket (lk-rest) and the hole callout (lk-hole),
   light and dark, app = green `45a23067b8` (no contact shadow, no DM Sans in the 3D view). They come to `win/s2/states/<theme>/<scene>`. Then
   `draw/states.py s1 s2 states2` makes the full sheets (`look-states-*.png`, `look-cube-*.png` in `/root/lead-scratch/design/` are the ones without them).
4. **`n1` on spark is to be withdrawn once s2 has delivered** (lead): end my `run4.sh n1` there (pid 2829243, its slot 2829244: check with `ps` that they still are)
   and see that its ticket `~/.slot-q/1798073525419235663.2829244` is gone.
5. **The lead's points on the state sheets** come in `/root/lead-scratch/design/review-look-states.md`: read it first.
6. **GitHub performance run 51463304602** (branch `agent/look-perf`, bench jobs only): at 02:15 still in "Build (macOS, from source)" since 23:26, limit 240 min.
   Unit `look-gh-perf` writes `gh-perf.finished`. Green: say how long it took, delete `agent/look-perf` on origin and `~/noshape-host/look-perf` on both
   Macs. The first run on main is the one after the 05:00 UTC release: read it too. Red: the next cause (the fix: a pattern's instances share one mesh again
   after a reopen; `perf/fixed.log`).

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

- `look-handoff` (item 1), `look-empty` (item 2) and `look-notes` (this file, detached; for pictures check out `agent/look-pics`). Commit this file by name, never `-a`: `f81dbc1b89` put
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
