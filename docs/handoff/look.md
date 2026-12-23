# look: handoff (2026-12-23, 18:30 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**Land order (lead 17:57): 1. the click fix, alone. 2. the icons, in one or two batches. 3. the 3D notes with the theme tokens, the missing
windows.** Nothing of the three is queued yet.

## 1. The plane click fault: written, checks running

In the new look a datum plane in front of a part takes the part's hover and click (on main; Classic is not affected).

- **Fix:** branch `agent/look-planes`, one commit `46cb4d5224`, rebased on main after design's theme crate (`f3f939f9`), so it may land now. The plane's
  rounded shape is the picked one, in the passes of Classic's quad and border. Corners are 1.5 % of the shorter side (user 17:41: "almost
  square, just with little rounding").
- **Test:** `crates/scene/tests/plane_picks.rs`, in Classic, light and dark: face, edge and corner of the part through a plane, the bare plane, a cut-off corner.
- **Checks:** run `n14` on ymini2 (`/root/look-scratch/mac-n14/`): clippy, build, scene and ops passed at 18:27; the app group, the pictures and `oldcode`
  were still to come. `oldcode` puts the old `builder.rs` back and **must fail**: it shows that the test catches the fault.
- **Then:** `draw/count.py shots/b0 shots/n14` (Classic compare, prints nothing when the same; b0 is older than design's crate, so a difference may be
  design's), `git checkout agent/look-planes` in look-icons, rebase, `land.sh`. Tell the lead when it is queued.

## 2. Icons: the 3D set is drawn, not tested, not landed

Branch `agent/look-icons2`, one commit `d4e19fd31f` (124 icons, `icon_roles.rs`, docs/DESIGN.md, `tools/icongen/toolbars.py`).

- **106 tools** are blocks now: Part Studio toolbar and menus, sheet metal, assembly tools and mates. Fillet, chamfer and draft are measured from the
  mockup. Left as they were, since they read in the new tones: the cubes (assembly, part studio, views, section), display modes, tabs.
- About 20 sketch, drawing and small icons got a dark part where the pale one carried the meaning (axis letters, clock, concentric, merge's x).
- Tones: secondary #D1D1D1 / #5E5E61, primary #333333 / #E6E6E8; as one ink the secondary is 26 % (`SECONDARY_ALPHA` 0x42). Gap 1 unit.
  `icon.secondary` in the theme is **design's** (on its branch); once on main, `icon_roles.rs` reads `[icon]` and its table goes.
- Pictures: `/root/lead-scratch/design/icons-block-24.png` (shown to the user, approved as the pattern), `icons-toolbars.png` (all toolbars, 24 pt, after
  the corrections below; the lead hasn't judged it yet).
- **Drawn by** `/root/look-scratch/ico/{k,model,first,second}.py` (`icons-venv/bin/python second.py` writes `ico/out2/`, then copy to
  `crates/app/assets/icons/flat/`), not in the repo. `lab.py`, `quick.py`: labelled sheets. `fit.py`: fillet, chamfer, draft against the mockup.
- **Tests:** app-core lib, `style_guard`, the ops icon tests: queued on ymini, log `/root/look-scratch/icons-t1.log` (empty at 18:27).

The lead's points of 17:57, all drawn; check them again in the app's windows:

> - Size: 24 pt in the toolbar, as in the mockup, with the same buttons and spacing as now. I've told design. Other places keep their sizes.
> - Extrude: ours reads as a cube, which already means "part". Use the mockup's idea: a bold dark slab raised off a pale base, with the arrow. Keep it clearly different from the "arrow up in a block" icon further right.
> - Linear pattern: four equal squares read as an app menu. Use the mockup's version, one piece that stands out from its three copies, or a row with a direction. Circular pattern should pair with it.
> - Delete part and delete face: both are a block with an x. Make the face one show the face being removed, not only a different place for the x.
> - Revolve: the arrow hides the body at normal size. Give the body more room.

As drawn: extrude is a dark slab with an arrow over a pale base; linear and circular pattern have one dark piece among pale copies; delete face is a dark top face
with the x cut into it; revolve's arrow runs round the lower half of the body. design does the 24 pt size in app-core.

The order of 17:37, word for word (pictures in `/root/lead-scratch/design/`):

> from the user: "I actually liked the fillet, chamfer and draft icons I set, you should base the style of the 3d icons around them", meaning the ones in the first mockups. That changes the feature icons, and it comes right after the plane click fault, before the 3D picture polish and the missing windows.
> Look at: /root/lead-scratch/design/mockup-icons-fcd.png (those three, then rib, shell and hole, 6x, light and dark), mockup-icons-row.png (the whole row), and the originals mockup-light.png / mockup-dark.png (3200 px, 1.6x).
> What makes them work: one big pale solid block that fills the icon, with soft corners (two of them cut more than the others); one bold dark shape laid over it, showing the changed part; an even thin gap in the background's colour around the dark shape. No thin outlines, no small bits. Tones measured there: light #D1D1D1 and #333333, dark #5E5E61 and #E6E6E8. Ours are thinner, the grey is much darker, and the two tones compete.
> Do:
> 1. Fillet, chamfer and draft as in the mockup, as close as you can draw them (measure them in the original). They are the pattern. The secondary role gets the mockup's tones; it no longer needs 3:1 (docs/DESIGN.md "Icons" and DECISIONS are updated on main). The primary shape alone must say what the icon is.
> 2. Redraw all 3D icons that way: the Part Studio toolbar and its menus, sheet metal, the feature list, assembly tools and mates, parts / tabs. The user also called some of the mockup's icons odd, so take its style, not every drawing: revolve, sweep, loft and helix need a better idea in the same style. Sketch and drawing tools stay line icons, with the new tones; check that their pale parts can still be read, and make a part primary where it carries the meaning.
> 3. Neighbours must still differ at 16 points: fillet / chamfer, shell / hole, mirror / pattern.
> First send me one sheet of about 24 icons in the real toolbar, 1x and 2x, light and dark, with the mockup's row above ours; I show it to the user. Go on with the rest without waiting. Classic stays untouched.


## 3. The 3D notes and the theme tokens

Branch `agent/look-tokens` (checked out in look-icons) = the fix, then `29205ee466` (tuning), then `20fac829f7` (tokens). **Not compiled yet:** run `t1` waits
on ymini (`mac-tok.sh t1`, logs `mac-t1/`, with pictures and bench).

- **Tuning:** lighter parts and light, planes' fills 6.5 % / 6 %, quieter names, a smooth 1.25 px border whose pieces don't overlap (`LineSegment::FLUSH`; the
  overlaps were the dots). It changes the shader: Classic compare and the 1 ms budget before it lands. `agent/look-tune` is its older copy.
- **Tokens:** all values of `view_look.rs` and `solid_colors` are in the four theme files: `view3d.unshaded-face`, `plane.corner/width`,
  `edge.ink/part-*/dark-part-*`, `highlight.both*`, `part.*`, `light.*`, `section.*`, `callout.*`, `sketch-tool.*`, `tile.*`, `cube.solid.*`. design has the
  names. `new_look()` stays for the icons and `part_color`. design's branch changes `tokens.rs`, the theme files, `view_cube.rs` and
  `sketch_mode.rs` too: whoever lands second merges.
- The lead's notes of 17:20: lighter faces with more contrast, a soft but visible contact shadow, clean thin plane outlines, lighter names, less fill
  where planes overlap. spark's pictures lack the shadow (llvmpipe gets none on purpose); look-window draws it there.
- **Missing windows:** imported part, assembly, hole callout. Run `b3` (36 windows) waits in spark's slot; its app `~/tmp/look/bin/after` (12:51 there) has the
  tuning and the 1.5 % corners. `fetch.sh b3` waits for it here; start it again if the session ended. Sheets go to `/root/lead-scratch/design/`
  (`python3 draw/pair.py <run> <scene> <picture> <out.png>`), then one line to the lead.

## On main (`4b0b68510e`)

The icon set in its first style (782), the solid view cube, the benchmark, the 3D look and its two preferences.

- 21 commits went in at 15:59 **without the queue's check**: a race in `land.sh` took them for docs only. The lead fixed the script
  (`25b85e206b`): rebase before the next land. The lead's word: they stay.
- Checked after: watcher green on `e6a8269f9e`; Mac clippy of the workspace, 1,596 tests of ops, app-core and the crates over it;
  spark clippy `-D warnings` and T0. Open: CI run 51379592894 (macOS, Windows), started by the lead, who tells me of a failure.
  The revert, not pushed and only for a failure I can't fix: `1211020d21`, branch `agent/look-revert`.
- **Classic compare: 9 of 9 pictures the same pixel for pixel** (`shots/b0` against `shots/n11`). Fragile: it depends on how Metal's
  compiler rounds (without the soft light's branch 11 pixels differ by 1 level). Repeat after every change of the shaders.
- Speed (docs/VIEW3D-LOOK.md): turning at most 0.15 ms more; in a drag the shadow's making adds 0.3 to 0.7 ms. The Mac's clock moves,
  so compare rows of one run.

## Worktrees

- `look-icons` (branches `agent/look-planes`, `agent/look-tokens`, `agent/look-tune`): 3D work, and lands (its folder on vibe2 is warm).
- `look-handoff` (branch `agent/look-icons2`; detached at main to land this file): the icons.
- `look-window` (`agent/look-window`): **for pictures only, never to land**. Remove it with its copy on spark (`~/agents/look-window`,
  `~/tmp/look/bin`) when the pictures are done.
- Don't sync a worktree to a host while its earlier run there waits or compiles.

## Tools, in `/root/look-scratch`

- `mac-fix.sh` (ymini2, with `oldcode`), `mac-tok.sh` (ymini, with the theme crate), `mac-check.sh`: `<new name> ["scene app ops pictures bench"]`; one build and
  clippy, the groups side by side; logs `mac-<name>/`, pictures `shots/<name>`.
- `draw/count.py shots/b0 shots/<name>`: Classic compare. `ico/sheet24.py out.png`: the mockup's row above ours.
- New window pictures: `~/tmp/look/jobs-<run>.txt` on spark (app, before|after, theme, scene), `setsid -f bash ~/tmp/look/host/run.sh <run>` there,
  `fetch.sh <run>` here.
- Before a squash, rebase first: `reset --soft` onto a newer main reverts other agents' files.

## Later

1. Check in the windows: cube arrows in dark, toolbar icons, constraint tiles, the hole callout, the two preference rows.
2. The theme's font for cube and plane names, dimension label boxes (`dimension_label_colors`, `pattern_label_box`).
3. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

End the turn at 180k (lead). Read pictures at reduced size.
