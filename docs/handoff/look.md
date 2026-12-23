# look: handoff (2026-12-23, 17:12 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## On main, all of it (`4b0b68510e`)

The icon set (782), the solid view cube, the benchmark, and the 3D look: soft light, ground shadow (with their two preferences),
rounded planes, part colours and edges, hole callout, hovered-while-selected amber, sketch values and constraint tiles, hidden-line
faces, cut faces. Nothing of mine is unlanded.

- 21 commits went in at 15:59 **without the queue's check**: a race in `land.sh` took them for docs only. The lead fixed the script
  (`25b85e206b`): rebase before the next land. The lead's word: they stay.
- Checked after: watcher green on `e6a8269f9e`; Mac clippy of the workspace, 1,596 tests of ops, app-core and the crates over it;
  spark clippy `-D warnings` and T0. Open: CI run 51379592894 (macOS, Windows), started by the lead, who tells me of a failure.
  The revert, not pushed and only for a failure I can't fix: `1211020d21`, branch `agent/look-revert`.
- **Classic compare: 9 of 9 pictures the same pixel for pixel** (`shots/b0` against `shots/n11`). Fragile: it depends on how Metal's
  compiler rounds (without the soft light's branch 11 pixels differ by 1 level). Repeat after every change of the shaders.
- Speed (docs/VIEW3D-LOOK.md): turning at most 0.15 ms more; in a drag the shadow's making adds 0.3 to 0.7 ms. The Mac's clock moves,
  so compare rows of one run.

## Running (don't start again)

- **Window pictures "b2" on spark**: 48 windows, 1600x1000, before and after, light and dark. The lead put the ticket first, after
  skasm's replays. It runs detached there (`~/tmp/look/b2.out`, last line "done"). `/root/look-scratch/fetch.sh b2` waits and copies to
  `/root/look-scratch/win/b2/<before|after>/<light|dark>/<scene>/`; run it again if it timed out.
- Then: `python3 draw/pair.py b2 <scene> <picture> <out.png>` (in `/root/look-scratch`) lays out before/after by light/dark. Look at them,
  put the sheets into `/root/lead-scratch/design/`, one line to the lead. Scenes: lk-rest, lk-face, lk-both, lk-edge, lk-part, ds-hole
  (bracket), big-plate, live-30-features, nist-mtc-crada-assembly (imported part), lk-asm, lk-asmsel, pins-assembly-1000 (assemblies);
  numbered pictures `01.png` …, documents `0.png`.
- What the lead looks for: planes stay behind the part (weak fill, thin outline, small quiet names); thin crisp edges, not black in
  dark; warm amber for hover and selection; a soft contact shadow that hides nothing; clean part colours; the callout readable in dark.
- "Before" = design's app of 16:02 without the 3D look, "after" = worktree look-window; copies in spark `~/tmp/look/bin`. "After" still
  has the 512 px shadow map (main: 256; at most 3 levels of 255 apart).

## design

Rebases the theme crate onto this now. **Leave `view_look.rs`, `asm_scene.rs`, `builder.rs` and `palette.rs` in `crates/scene/src` unlanded
until design says it is on main.** Then: the Classic compare again, and the values of `view_look.rs`, the icon roles and `solid_colors` move
to `crates/theme/themes/*.toml` as `[view3d]` tokens, the callout's text among them; tell design the names.

## Worktrees

- `look-icons` (branch `agent/look-icons`, level with main): work and lands (its folder on vibe2 is warm).
- `look-window` (branch `agent/look-window`): design-ui merged with the look, **for pictures only, never to land**. Remove it with its copy
  on spark (`~/agents/look-window`, `~/tmp/look/bin`) when the pictures are done.
- `look-handoff`: detached at main, only to land this file.

## Tools, in `/root/look-scratch`

- `mac-check.sh <new name> ["scene app ops pictures bench"]`: one build and clippy on ymini2, the groups side by side; logs `mac-<name>/`,
  pictures `shots/<name>`. `mac-rest.sh <new name>`: clippy of the workspace, ops and the crates over app-core.
- `draw/count.py shots/b0 shots/<name>`: Classic compare (prints nothing when the same). `variants.sh`: shader variants against it.
- New window pictures: write `~/tmp/look/jobs-<run>.txt` on spark (display, app, before|after, theme, scene), then
  `setsid -f bash ~/tmp/look/host/run.sh <run>` there and `fetch.sh <run>` here. `shots.sh` is superseded (a lost connection stops it).
- Hosts: Macs and spark, not vibe2 for builds. `rb.sh` without `NOSHAPE_RB_HOST` picks the host with the shortest queue.

## Next

1. The window pictures (above). Check in them too: cube arrows in dark, toolbar icons, constraint tiles.
2. What they show to be wrong, then the "Ground shadow" and "Soft light" rows in the preferences.
3. After design's land: tokens, the theme's font for cube and plane names, dimension label boxes (`dimension_label_colors`,
   `pattern_label_box`).
4. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

End the turn at 180k (lead).
