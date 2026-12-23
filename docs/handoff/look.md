# look: handoff (2026-12-23, 12:00 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## State: branch `agent/look-icons`, worktree `/root/projects/noshape-wt/look-icons`

- **Queued to land:** `c65d13f2` (loader, 355 icons, solid view cube, icon test). In check on vibe2 since 11:44. Approved by the lead.
- **On top, not queued yet:**
  - `af1ffbc052` 108 icons (files, FeatureScript, versions, releases, tables, text, inspection).
  - `16395520b1` 115 hatches and weld signs (colours to roles only), the cube's idle arrows raised in dark (not looked at in the
    app yet), aligned rectangle's base line in the secondary tone, `sheet.py` draws any canvas shape, blank check by ink sum.
  - `db0b46ee46` 169 and `fa188d2c30` 36 icons: **the set is complete, 782.** Left as Classic's on purpose: colour legends
    (`connectivity-analysis-*`, `dihedral-*`), `noshape-logo`, `tab-card-notch`.
  - `3e819b84fd` docs/VIEW3D-LOOK.md (the 3D look's plan) and `crates/ops/tests/frame_gpu_perf.rs` (NIST GPU time per frame).
    **The benchmark has not compiled yet.**
- app-core `--lib` last ran on the 577-icon tree: 132 passed, 1 failed, only because the test's floor said 578. Floor now 782.

## Running

- ymini2 (one slot, six waiting at 12:00): app-core `--lib` -> `/root/look-scratch/t11.log`; the GPU benchmark ->
  `/root/look-scratch/p1.log`. Each log ends with `exit N`.

## Pictures (`/root/look-scratch/out`)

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
2. Read `t11.log`; green: land the icons and arrows (up to `fa188d2c30`). Read `p1.log`: put the numbers in VIEW3D-LOOK.md
   "Speed", then land that commit.
3. Build the app on vibe2 (after 13:00, load below 24), look at the dark arrows and the new icons in toolbars and dialogs.
4. The 3D look in the plan's order once `noshape-theme` is on main (queued as `design-theme-64293edf`): uniform block and
   `new_look` constant first, Classic proven unchanged. Move the role table and `solid_colors` into its theme files.
