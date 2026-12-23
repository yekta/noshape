# look: handoff (2026-12-23, 12:20 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## State: branch `agent/look-icons`, worktree `/root/projects/noshape-wt/look-icons`

Pushed as `parked/look-icons` (`d280e3ad7f`), tree clean.

- **Queued to land:** `c65d13f2` (loader, 355 icons, solid view cube, icon test). In check on vibe2, alone in its batch since
  12:12. Approved by the lead.
- **On top, not queued yet:** `af1ffbc052`, `16395520b1`, `db0b46ee46`, `fa188d2c30`, `1d1b45af42`: 427 more icons (**the set is
  complete, 782**), the cube's idle arrows raised in dark (not looked at in the app yet), the aligned rectangle's base line in
  the secondary tone, `sheet.py` for any canvas shape, the blank check by ink sum. Left as Classic's on purpose: colour
  legends (`connectivity-analysis-*`, `dihedral-*`), `noshape-logo`, `tab-card-notch`.
- **Last commit, `d280e3ad7f`:** docs/VIEW3D-LOOK.md (the 3D look's plan) and `crates/ops/tests/frame_gpu_perf.rs`.
- **Tests:** app-core `--lib` on the 782 icons before `1d1b45af42`: 132 passed, 1 failed (`flat_icons_hold_roles_only`:
  auto-version, hide-auto-versions, hatch-2-0). `1d1b45af42` fixes the three; `draw/mask.py`, a copy of that check, finds
  nothing more. The real test hasn't run on the fix yet.

## The GPU benchmark

`NOSHAPE_PERF=1 cargo test -p noshape-ops --test all frame_gpu_perf:: -- --ignored --nocapture`: the NIST file turning, offscreen, at
1600x1000 and 3200x2000 (2x), with occlusion off and at the default 37.5 %, three rounds; it prints `BENCH` lines. **No number yet.** The file
holds a Part Studio of about 400 parts, no assembly tab: the first version stopped on that; the corrected one hasn't
compiled yet. rb.sh drops env prefixes: run it through `bash -c 'NOSHAPE_PERF=1 …'`.

## Running (ymini2, waiting for its one slot at 12:17)

- app-core `--lib` on the fixed icons -> `/root/look-scratch/t12.log`; the benchmark -> `/root/look-scratch/p2.log`. Each ends with
  `exit N`. Check the logs before starting either again.

## Pictures (`/root/look-scratch/out`)

- **All 782 icons:** `/root/lead-scratch/design/icons-all-light.png` and `icons-all-dark.png` (made by `draw/all.py`).
- `final-b8.png`, `final-b9.png` (every icon of the last two batches, large and at 20 px), `b7-114746.png` (hatches, welds,
  light and dark), `b8-115139.png` (batch 8 light and dark, before the circular flip and Add mate connector were redrawn).
- App: `app2/cube-states.png` (light, all hover states), `app3/dark-all.png` (dark, with the old faint arrows).

## Tools

- Drawing scripts `/root/look-scratch/draw` (`geo.py`, `r1`–`r4.py`, `b1`–`b9.py`, `conv7.py`); `ink.py folder` checks roles and ink;
  `big.py folder out.png` the large sheet. Output folders must be new. The SVGs in `icons/flat/` are the source.
- `/root/look-scratch/shot.sh` = vibe2 `~/agents/look-shot.sh <light|dark> <file> <out.png> [x y …]`; needs a new app build there for the
  new icons and arrows. Only at load below 24; the lead: vibe2 after 13:00, a Mac first.
- `NOSHAPE_THEME` only turns the new look on; light or dark follows the app's own dark mode until `noshape-theme` decides it.

## Found

- The cube has no edge targets (hit zones are Classic's); along the outline the hidden face's outer edges light instead.
- The solid cube hides the axis parts behind it; Classic shows them at 30 %. Its face labels still use the sketch text font.

## Next

1. The land's result; if it failed, fix first.
2. `t12.log` green: land the icons and arrows up to `1d1b45af42`. `p2.log`: put the numbers in VIEW3D-LOOK.md "Speed" (it says
   "Not measured yet"), then land that commit.
3. Build the app on vibe2 (after 13:00, load below 24), look at the dark arrows and the new icons in toolbars and dialogs.
4. The 3D look in the plan's order once `noshape-theme` is on main (queued as `design-theme-64293edf`): uniform block and
   `new_look` constant first, Classic proven unchanged. Move the role table and `solid_colors` into its theme files.
