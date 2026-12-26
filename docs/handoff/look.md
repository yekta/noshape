# look: handoff (2026-12-26, 22:20 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111.

**Lead's orders that hold:**
- 22:16, first before anything: CI's macOS run is red with the cube's test. Land the fix alone by 23:15; if the Mac shows another spot, fix it on top.
- 21:05: sketch and `agent/look-after` are queued after the 05:00 candidate is picked (around 01:00), not before: tests green, the 30 pictures checked at 200 %.
  Then three sketch pictures to the lead, light and dark: with dimensions, a hovered and a selected line, an open sketch on a part.
- The theme page goes into the commit that adds the keys; run the theme test here before queueing anything (`CARGO_TARGET_DIR=/root/look-scratch/theme-target`, seconds when warm).
- Before New becomes the default: the whole new look against whole Classic, same three documents and size, one ticket on ymini2 after 05:00.
- `sk4` on spark stays aside until 27 December. Tell design when a sha it builds on changes.
- The cube's corner patch narrows on a steep face and stays as it is. One highlight colour. Names stay whole. Never change what is hit in sketch mode.
- At most 40 lines cut at 160 characters per command; pictures as crops of at most 800 x 600; send only pictures I've checked at 200 %, light and dark.
- spark (the user's machine): through its queue, 5 apps, at most 40 min. One copy of mine per host. End the turn at 180k.

## Branches
| Branch | Worktree | State |
|---|---|---|
| (on main) | - | the 17 page commits, last `aedf59f97e`; the cube's light (`d87bb040b2`); design's rail fix on top |
| `agent/look-mac` | look-mac | `ca58f34b6d`, the cube's light test on a tie: queued on vibe2 at 22:17, nothing ahead of it |
| `agent/look-after` | look-sketch | `38a5c1ee4d`, 16 commits on main of 21:41: sketch, version graph and import switches, panels, round joints, narrow windows, releases, 12 px insets. **Next cut** |

`agent/look-after-before`, `agent/look-after-old`, `agent/look-top`, `agent/look-stack` are backups.

## The red macOS test
`every_spot_lights_what_it_always_did`, view 4, row 10: the spot is 6.59 px from both edges, the two distances 2.7e-15 px apart. Only the test was too strict: what a click picks
passed on CI's Mac. The test now takes the other edge only where both can light and their distances differ by less than 1e-9 px. 28 of 1,710 spots are such ties, the next closest is
0.001 px apart. `edges_from` was split out of `lit_at` for it; what the app does is unchanged.

## In flight (units, don't start again; background waits die after 2 h)
- ymini2 `look-mac1`, ticket 1798323232.81330 -> `mac1.finished`: noshape-render's lib tests. The copy there lists every row that differs (this is not in the commit).
- spark `look-th9` -> `th9.finished`: tests of theme, ui, history, release and start on `38a5c1ee4d` (waits in the build queue).
- spark `look-chk8` -> `pg7.finished`, `win/pg7`: 30 pictures, app `bin/s19` built from `a7f1c0ec35`, so without what landed since. Waits in the slot queue.
- `look-whole.timer`, 05:10 UTC on 27 December: `whole.sh` on ymini2 -> `whole.finished`: Classic against New in the 3D view, 12 rounds, the part alone and with its sketch open.
  The bench (`look-sketch/.y/whole.rs`) has not been compiled yet. It needs the worktree look-sketch. The panels and toolbars around the view are not in it.

Sketch frame times (ymini2, 12 rounds, Classic's lines -> new, medians): fins-400 6.60 -> 6.57 ms, the 400-curve plate 5.05 -> 4.79, live-30 8.85 -> 8.71: not slower. Building the scene
takes about 0.05 ms more per hover step on the 400-curve plate; the lead took it as it is.

## Next
1. The Mac's result and the land of `ca58f34b6d`; then remove worktree look-mac (and ymini2 `agents/look-mac`).
2. `th9.finished` green, `win/pg7` checked (insets, panel heads, BOM line, releases, narrow windows, properties, sketch), three sketch pictures to the lead.
3. Around 01:00, after the candidate is picked: rebase look-after (`git rebase --exec /root/look-scratch/page.sh origin/main` keeps the theme page in its commits), guard, theme test, then
   `systemd-run -q --unit=look-land -E HOME=/root -E PATH="$PATH" bash /root/look-scratch/landv.sh look-sketch`.
4. Read `whole.finished`; then the UI around the view (`tools/perf/ui-audit.sh` in Classic and New), not started.
5. Tell design: `modal_foot`, `one_line`, `page_second` on the button scale, dialog title row 52 against DESIGN.md's 48.
6. Clean up when landed: `look-sketch/.y`; ymini2 `agents/look-panels` (warm target, in use), `agents/look-sketch`, `look-shots/cube`; `cubelab/{target,target-rel,surf}`; the backup branches.
   `bin/s3` on spark stays until design is done.

## How to run
- Style guard: `bash /root/look-scratch/guard.sh <worktree>`; menus: `menus.sh <worktree>`; typed gaps and text sizes left: `python3 -I /root/look-scratch/steps.py <file> <last line>`.
- Pictures on spark: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt` (`<app> <p8|p8x2> <light|dark> <scene>`), `ks.sh <run> 5` -> `win/<run>/<p8|p8x2>/<theme>/<scene>/NN.png`. `pg-tall-*` scenes are 3600 px high.
- WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`. GPU pictures and frame times only on the Macs, compared alternately in one run.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files.
- On main since 12:12: look-view, look-rules, look-light (`6543e7314a`).
