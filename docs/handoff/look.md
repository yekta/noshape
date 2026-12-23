# look: handoff (2026-12-23, 17:50 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

## On main, all of it (`4b0b68510e`)

The icon set (782), the solid view cube, the benchmark, and the 3D look: soft light, ground shadow (with their two preferences),
rounded planes, part colours and edges, hole callout, hovered-while-selected amber, sketch values and constraint tiles, hidden-line
faces, cut faces. Unlanded: the two commits below.

- 21 commits went in at 15:59 **without the queue's check**: a race in `land.sh` took them for docs only. The lead fixed the script
  (`25b85e206b`): rebase before the next land. The lead's word: they stay.
- Checked after: watcher green on `e6a8269f9e`; Mac clippy of the workspace, 1,596 tests of ops, app-core and the crates over it;
  spark clippy `-D warnings` and T0. Open: CI run 51379592894 (macOS, Windows), started by the lead, who tells me of a failure.
  The revert, not pushed and only for a failure I can't fix: `1211020d21`, branch `agent/look-revert`.
- **Classic compare: 9 of 9 pictures the same pixel for pixel** (`shots/b0` against `shots/n11`). Fragile: it depends on how Metal's
  compiler rounds (without the soft light's branch 11 pixels differ by 1 level). Repeat after every change of the shaders.
- Speed (docs/VIEW3D-LOOK.md): turning at most 0.15 ms more; in a drag the shadow's making adds 0.3 to 0.7 ms. The Mac's clock moves,
  so compare rows of one run.

## 1. Icons, first (the lead's order of 17:37, word for word)

> from the user: "I actually liked the fillet, chamfer and draft icons I set, you should base the style of the 3d icons around them", meaning the ones in the first mockups. That changes the feature icons, and it comes right after the plane click fault, before the 3D picture polish and the missing windows.
> Look at: /root/lead-scratch/design/mockup-icons-fcd.png (those three, then rib, shell and hole, 6x, light and dark), mockup-icons-row.png (the whole row), and the originals mockup-light.png / mockup-dark.png (3200 px, 1.6x).
> What makes them work: one big pale solid block that fills the icon, with soft corners (two of them cut more than the others); one bold dark shape laid over it, showing the changed part; an even thin gap in the background's colour around the dark shape. No thin outlines, no small bits. Tones measured there: light #D1D1D1 and #333333, dark #5E5E61 and #E6E6E8. Ours are thinner, the grey is much darker, and the two tones compete.
> Do:
> 1. Fillet, chamfer and draft as in the mockup, as close as you can draw them (measure them in the original). They are the pattern. The secondary role gets the mockup's tones; it no longer needs 3:1 (docs/DESIGN.md "Icons" and DECISIONS are updated on main). The primary shape alone must say what the icon is.
> 2. Redraw all 3D icons that way: the Part Studio toolbar and its menus, sheet metal, the feature list, assembly tools and mates, parts / tabs. The user also called some of the mockup's icons odd, so take its style, not every drawing: revolve, sweep, loft and helix need a better idea in the same style. Sketch and drawing tools stay line icons, with the new tones; check that their pale parts can still be read, and make a part primary where it carries the meaning.
> 3. Neighbours must still differ at 16 points: fillet / chamfer, shell / hole, mirror / pattern.
> First send me one sheet of about 24 icons in the real toolbar, 1x and 2x, light and dark, with the mockup's row above ours; I show it to the user. Go on with the rest without waiting. Classic stays untouched.

- All paths above are in `/root/lead-scratch/design/`. The sheet goes there too. Read pictures at reduced size: they fill the context fast.
- The tones are in `crates/app-core/src/icon_roles.rs` (`secondary` 0x8f929a / 0x888b94, and the test `secondary_reads_and_primary_leads`,
  which asks for 3:1 and must change). design's queued theme commits may move them: look at main first.
- The drawings are made by `tools/icongen/{base,part,assembly,sketch,drawing,app,constraints,fixes}.py` and `main.py`; `sheet.py out.png [name …]`,
  `toolbars.py <folder>` (the real toolbars at 1x and 2x, and the neighbours that look most alike). Files: `crates/app/assets/icons/flat/`.

## 2. The plane click fault: fixed, not tested yet, not queued

In the new look a datum plane in front of a part takes the part's hover and click (on main; Classic is not affected).

- **Fix:** branch `agent/look-planes` (checked out in look-icons), one commit `4e86d482be` on design's `90acf843`. The rounded shape is the picked
  one, in the passes of Classic's quad and border; `shown_as` is gone. It is in `builder.rs`, since the cut-off corner can't be known in
  the renderer; design agreed ("the plane block in builder.rs is yours"), and keeps out of `crates/scene`.
- **The user, 17:41:** "the planes should have much less rounding, they should almost be square, just with little rounding": the corner is 1.5 %
  of the shorter side now (was 6 %), in the same commit (`corner` in `view_look.rs`, light and dark).
- **Test:** `crates/scene/tests/plane_picks.rs`, run in Classic, light and dark (its own process for each new one): face, edge and corner of the part
  through a plane, the plane's bare part, a cut-off corner (seen from close by, since the smaller corner is within the pick square from afar).
- **Checks:** Mac run `n12` started from the commit before the radius (6 %, the older corner test): `/root/look-scratch/mac-n12/`. Then a run of
  `4e86d482be`: `mac-check.sh n13 "scene app ops pictures"`, `draw/count.py shots/b0 shots/n13` (Classic compare), and the test
  must fail with the old `builder.rs`. b0 is from before design's theme crate: a difference may be design's, so compare with `90acf843` too.
- **Land** alone, rebased, only when design's `90acf843` is on main (design writes when it is). At 17:46 it was not.

## 3. The lead's notes on the 3D pictures

Branch `agent/look-tune` = the fix and `9323e98369`: lighter parts and light, fills 6.5 % / 6 %, names quieter, borders one smooth 1.25 px line whose pieces
no longer overlap (`LineSegment::FLUSH`; the overlaps were the dots; picked as 2 px as before). Compiled only as part of look-window's app. It changes
the shader: Classic compare before it lands. Judge it in the pictures below.

- The contact shadow was missing in the pictures because spark draws with llvmpipe and software adapters get none on purpose; look-window has
  a pictures-only commit that draws it there.
- **Run b3** (36 windows: bracket, hole callout, two assemblies from starts, nist, live-30-features, pins; before/after, light/dark) waits in spark's
  slot. Its app `~/tmp/look/bin/after` was still the one with 6 % corners at 17:46; the new one is being built (`appbuild-5.log`, then copied over).
  **If b3 ran before that copy, queue it again under a new name** (jobs in `/root/look-scratch/jobs-b3.txt`). Then `fetch.sh b3`.
- `host/job.sh` now takes a free display for each job (`Xvfb -displayfd`) and turns away pictures of 60 colours or fewer (`BAD`). lk-asm and lk-asmsel had no
  start model in `starts.json`; it is there now.
- Sheets go to `/root/lead-scratch/design/`; `python3 draw/pair.py <run> <scene> <picture> <out.png>`. There now: `look3d-bracket.png`, `look3d-bracket-selected.png`.

## design

`90acf843` (the theme crate on this look) is queued. **Land nothing of `view_look.rs`, `asm_scene.rs`, `builder.rs` and `palette.rs` in `crates/scene/src`
until design says it is on main.** Then: the Classic compare again, and the values of `view_look.rs`, the icon roles and `solid_colors` move
to `crates/theme/themes/*.toml` as `[view3d]` tokens, the callout's text among them; tell design the names.

## Worktrees

- `look-icons` (branches `agent/look-icons`, `agent/look-planes`, `agent/look-tune`): work and lands (its folder on vibe2 is warm).
- `look-window` (branch `agent/look-window`): design-ui (`e4cdcd0017`) with the commits above, **for pictures only, never to land**. Remove it with its copy
  on spark (`~/agents/look-window`, `~/tmp/look/bin`) when the pictures are done.
- `look-handoff`: detached at main, only to land this file.

## Tools, in `/root/look-scratch`

- `mac-check.sh <new name> ["scene app ops pictures bench"]`: one build and clippy on ymini2, the groups side by side; logs `mac-<name>/`,
  pictures `shots/<name>`. `mac-rest.sh <new name>`: clippy of the workspace, ops and the crates over app-core.
- `draw/count.py shots/b0 shots/<name>`: Classic compare (prints nothing when the same). `variants.sh`: shader variants against it.
- New window pictures: write `~/tmp/look/jobs-<run>.txt` on spark (app, before|after, theme, scene), then
  `setsid -f bash ~/tmp/look/host/run.sh <run>` there and `fetch.sh <run>` here. `shots.sh` is superseded (a lost connection stops it).
- Hosts: Macs and spark, not vibe2 for builds. `rb.sh` without `NOSHAPE_RB_HOST` picks the host with the shortest queue.

## Next, after the three above

1. Check in the windows: cube arrows in dark, toolbar icons, constraint tiles, the hole callout, the two preference rows.
2. After design's land: tokens, the theme's font for cube and plane names, dimension label boxes (`dimension_label_colors`, `pattern_label_box`).
3. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

End the turn at 180k (lead).
