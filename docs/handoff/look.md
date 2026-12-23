# look: handoff (2026-12-23, 19:55 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main now:** the click fix (`e47f4488b8`: a part behind a plane gets the pointer; planes almost square) and the
3D icons (`33298e2ab4`).

**Land order (lead):** 1. the icon follow-up. 2. the theme tokens with the 3D notes. 3. window pictures: bracket, imported part, assembly, hole callout.

## 1. Icon follow-up: drawn and tested, not queued

Branch `agent/look-icons2` (worktree look-handoff), one commit `a444037c4e` on top of the icons' old copy `fcef60af`. The lead's order:

> 1. The pale tone is too weak on line icons. On a big block it works, but on a 2-unit line the second line of Parallel, the dimension tools, the centerlines and the drawing's arrows almost disappear, most of all in light. Give thin lines their own role, `secondary-line`, clearly darker than the block tone and still behind the primary. Start around #A6A6AB in light and #808086 in dark, and judge it at 1x. Let fcef60af land as it is and send this as a small follow-up.
> 2. Revolve is still the weakest one: at 1x it's a pale drum with a stroke across it. Try a dark half body turning around a pale axis, or the mockup's cut disc drawn more clearly.

- `secondary-line` has the lead's two values, 45 % as one ink (`PALE_ALPHAS` in `icon_roles.rs`). About 330 icons: strokes up to 2.75 units, thin fills, small
  dots and arrow heads beside a line; blocks stay pale. The sorting is `/root/look-scratch/ico/lines.py [--write]`.
- Revolve is the mockup's dark disc, cut open round its axis (`ico/rev.py`); Revolute keeps the drum and arrow.
- Passed on the Mac: app-core lib 133, style guard 2 (`cargo test -p noshape --test all style_guard::`), the ops icon test. Clippy: only land.sh's, still to run.
- **Next:** in look-handoff `git switch agent/look-icons2`, `git rebase origin/main` (drops the landed commit), `land.sh` in the background (its clippy takes 6 min).
- **design doesn't know the new role yet:** its `[icon]` table needs `secondary-line` too. Once `[icon]` is on main, `icon_roles.rs` reads it and its own table goes.
- Drawn sheets: `/root/lead-scratch/design/toolbars-lines-{light,dark}-{1x,2x}.png` (made just before five small line-tone corrections).

## 2. Theme tokens and the 3D notes: last test run in progress

Branch `agent/look-tokens` (worktree look-icons): the landed fix's old copy `dcd02419`, then `8d5aad2ddc` (tuning), `de06be773b` (tokens), `529d41a7df` (light and names).

- **Tokens:** all values of `view_look.rs` and `solid_colors` are in the four theme files under `[view3d]`. design's land 2 changes `tokens.rs`, the theme files and
  `sketch_mode.rs` too: whoever lands second merges. On top of its `dd58a2e4f3` only the plane tones in light.toml and dark.toml conflicted: take ours.
- **The lead's notes:** clean 1.25 px plane outline, weaker fills, soft contact shadow, lighter parts. `529d41a7df` lights the front faces: they were 109 to 134 of 255
  against 213 on top. Measured with fill 0.28: top 223, right 198, front 164; on the NIST box right 213, left 190, too close, so fill is now 0.22 (not yet seen).
- **Plane names** in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`). In dark they are dimmer.
- **Checks:** `t1` (before the light change): clippy, all groups, Classic pixel for pixel the same, at most 0.8 ms more a frame. `t2` (fill 0.28, lighter names): Classic the same,
  scene, ops and pictures fine, but the names failed the readability test and clippy had one warning; both fixed. **`t3`** runs on ymini with the final values
  ("scene app ops pictures"; logs `/root/look-scratch/mac-t3/`, summary `t3.out`).
- **Next, when t3 is green:** `python3 -W ignore draw/count.py shots/b0 shots/t3` (prints nothing when Classic is the same), rebase on main, `land.sh`.

## 3. The pictures of the real app: waiting on spark

- Run `b4`, 38 jobs (`~/tmp/look/jobs-b4.txt`): bracket (`lk-rest`), imported part (NIST), assembly (`lk-asm`), hole callout (`ds-hole`), two selection scenes, the 30-feature
  document, and the icon scenes at 1x and 2x, light and dark. It was fourth in the slot's queue at 19:41 (`host/run4.sh b4`, started with setsid, so it outlives a session).
- Its app is `~/tmp/look/bin/b4`, from look-window: design's land 2, both icon commits, the tokens. A rebuild with the last light values was started at 19:49; if
  it isn't done when the slot comes, the pictures show fill 0.28 and the light names.
- `/root/look-scratch/fetch.sh b4` fetches them to `win/b4/`. Icon sheets: `python3 draw/icsheet.py b4 <new folder> light1` (and `dark1`, `light2`, `dark2`, four at once).
  Put sheets in `/root/lead-scratch/design/`, then one line to the lead.
- **Found in run b3:** the renderer draws no contact shadow without a graphics card, which is why the lead never saw it on the bracket; look-window draws it when
  `NOSHAPE_PICTURES` is set. Two displays started at once could get the same number, so windows came out black: `job.sh` now starts them one at a time.
- `/root/lead-scratch/design/windows-{light,dark}.png` are from b3: no shadow, the old light, and black documents in light. Replace them.
- In b3 the block icons (old Revolve, old line tone) looked right in the app's toolbars at 24 pt, the menus and the feature list.

## Worktrees

- `look-icons` (`agent/look-tokens`): 3D work. `look-handoff` (`agent/look-icons2`): the icons, and this file from a branch at main.
- `look-window` (`agent/look-window`): **for pictures only, never to land**. Remove it with its copies on spark (`~/agents/look-window`, `~/tmp/look/bin`)
  when the pictures are done.
- Don't sync a worktree to a host while its earlier run there waits or compiles.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

- `mac-tok.sh <new name> ["scene app ops pictures bench"]` (ymini, tree look-icons): clippy, build, the groups side by side; logs `mac-<name>/`, pictures `shots/<name>`.
- Icons aren't generated in the repo: `ico/{k,model,first,second}.py` draw the blocks, `ico/mask.py` checks all files' roles in seconds, `ico/cmp.py out.png name…` compares a few.
- Before a squash, rebase first: `reset --soft` onto a newer main reverts other agents' files.

## Later

1. Check in the windows: cube arrows in dark, constraint tiles, the hole callout, the two preference rows.
2. The theme's font for cube and plane names, dimension label boxes (`dimension_label_colors`, `pattern_label_box`).
3. Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

**Context (lead 19:53):** "From now on don't read whole sheets into your context: crop to the few icons you are judging, at most 800 px wide, and print at most 40 lines per
command." End the turn at 180k.
