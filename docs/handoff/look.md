# look: handoff (2026-12-23, 17:20 UTC)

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

## First: a fault on main, in the new look only

**A datum plane in front of a part takes the part's hover and click.** Seen in the window pictures: the click on the bracket's face
(scenes lk-face, lk-both) selects the Front plane; before the 3D look it selected the face. Cause: `shown_as` in `scene/src/builder.rs`
(`b270d47c0c`) makes a rounded plane's whole rectangle `pick_only`, and `render/src/renderer.rs` (about line 1369) puts pick-only meshes
into `pick_priority`, ahead of everything. It must be picked where a see-through plane was before. design asked to leave `builder.rs`
alone for now, so fix it in `renderer.rs` / `scene.rs`, or agree it with design. It needs a test in the new look: a pick on a part's
face with a plane in front of it gives the face, one on the plane's bare corner the plane. My tests and pictures had no such pick.

## Window pictures (run b2 is done, nothing runs)

- Good, in `/root/lead-scratch/design/`: `look3d-bracket.png`, `look3d-bracket-selected.png` (before/after by light/dark).
- To take again, after the fix: "before" of big-plate, nist and pins is black, "after" of big-plate too (`host/job.sh` takes two equal
  black pictures for a finished window: ask for one that isn't one colour); ds-hole "after" shows big-plate's window (two jobs on one
  display, cause not found); lk-asm and lk-asmsel run but take no picture (cause not found).
- `/root/look-scratch/win/b2/<before|after>/<light|dark>/<scene>/`; `python3 draw/pair.py b2 <scene> <picture> <out.png>` lays out a sheet.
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

1. The fault above, with its test; then Classic compare, pictures again and the rest of the windows for the lead.
2. Check in the windows: cube arrows in dark, toolbar icons, constraint tiles, the hole callout, the two preference rows.
3. After design's land: tokens, the theme's font for cube and plane names, dimension label boxes (`dimension_label_colors`,
   `pattern_label_box`).
4. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

End the turn at 180k (lead).
