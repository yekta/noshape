# look: handoff (2026-12-24, 15:10 UTC)

Owns the icons, the 3D view's look and the view cube (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt`
and `prompt-look.txt`). Everything shows only with `NOSHAPE_THEME=light|dark`; Classic is unchanged.

**On main:** the icons, the 3D look, the view cube, the performance fixes, Documents page icons, sheet and sketch marks, the darker amber for lines and points in light, the assembly's colours, the Feature Studio's
icons, one frame for the value boxes over the 3D view, the named views' remove button, a configured dimension's outline as a token.

**Lead's orders that hold (14:21, 15:00):** pictures on vibe2, not spark: cargo with 6 jobs directly (`~/.cargo/bin/cargo`, no slot), at most 3 apps at once, one line to the lead for each group: show set, Documents page,
Preferences, then the state sheets. A picture that shows something wrong is fixed first. **Preferences lands only with a Classic compare.** Remove the vibe2 copy after the last picture (design asked to keep the app there; the
lead's word counts, so shoot design's scenes first). Tests on ymini, one slot ticket at a time.

## In flight

1. **`pics/u4` = `parked/look-pics` (`187b7ec637`), 8 commits on main `6c79cf9bee`, not landed** (worktree look-notes): two for Preferences; scripted scenes keep a list row's margin (`ui_script::wrap_row`: the recorded box let it
   out, so feature rows stood 28 px apart in scenarios and 30 in the app; the same loss in Classic scenarios, qa and psui should know when it lands); the app's name and text boxes in Preferences; dialogs on `surface.panel`;
   the lead's points of 15:00 (a row's tooltip clears the list's tab, "Noshape" as strong in light as in dark, a list that goes on is marked at its end). Plane names: only that view angle, left as they are.
   Style guard passes. Clippy and tests have not run on the six newest commits.

2. **OPEN, blocks the show set and any land: the 3D view is wrong in the newest builds.** Part red, selected edges blue, planes nearly invisible, light and dark; panels and lists are right. Apps on vibe2 in `~/tmp/look/bin`:
   `u2` (`e7c5ba35b5`) and `u3` (`5be57015f4`) are right; `u4` and `u5` (both `187b7ec637`, u5 after `cargo clean -p` of theme, scene, ui, app-core, part-studio-ui, assembly-ui) are wrong. u3 and u4 shot side by side:
   the binary, not the host. Between them: `c0cfc8b50a` (tokens `shell.more-shadow` and `more-height`, the shadow at the list's end) and `187b7ec637` (dialogs' surface). A list that doesn't overflow
   is red too, so it is not the shadow being drawn.
   **Bisect: `c0cfc8b50a` causes it.** `a1` (`187b7ec637` without that commit, same clean target) is right. How is not known: the diff only adds two tokens to `[shell]` in tokens.rs and the theme files and draws the shadow from
   them. Next: the tokens alone or `shell.rs` alone (2 min each), and find out why, since any new token could do the same; not just around it. Test: a bin's name in `v3/jobs-t2.txt`, `v.sh t2`,
   `win/t2/*/light/lk-show/01.png`; the pixel at 940,470 is about 167,169,171 when right and 188,57,53 when wrong.

3. **Pictures.** In `/root/lead-scratch/design/`:
   - there and looked at: `show-gap-{light,dark}` (the lead has them), `show-docs-*`, `show-prefs-*`, `show-prefs-dialog-*`, `show-prefs-keys-*` (light and dark, from u3; the lead has seen docs and prefs),
     `look-states-*` and `look-cube-*` (from u2, looked at, clean; the lead has not been told);
   - `show-prefs-dialog-dark` still has the older dialog surface (`raised`): its fields vanish in dark in the export rule dialog. Shoot it again after 2;
   - missing: the show set itself (`show-{light,dark}-*.png`: selected edge, hovered face, planes, cube). u3's pictures in `win/s1/show/*/lk-show` are right in 3D, but their list end has the older fade;
   - missing: design's `ds-docs`, `ds-extrude`, `ds-menu`, `ds-sketch-part`, `ds-sketch`, `ds-asm` (`v3/jobs-ds.txt`), the 83 of `v3/jobs-re.txt` (tools, Feature Studio icons, drawings), flat pattern, a hovered mate, the merge dialog.
4. **Preferences: not landed.** Classic compare c1 (Preferences, 4 scenes, classic light and dark, `m1` = main + the row fix, against `u3`): 58 pictures, 0 differ (`ccmp.py c1`). It has to run again with the final app: `c2` (the
   same scenes) and `c3` (feature list, Extrude's dialog, Documents page in Classic). Then clippy and tests on ymini (theme, ui, app-core, part-studio-ui, assembly-ui, preferences-ui, app), then land. The wheel step doesn't work
   on a page, so `lk-prefs3` shows only the top and Profile.
5. **How to run, `/root/look-scratch`:** `v3b.sh <bin>` builds look-notes as checked out on vibe2 into `~/tmp/look/bin/<bin>` (log `b-<bin>.log`; leave the checkout alone while it syncs); `v.sh <run>` shoots `v3/jobs-<run>.txt`
   into `win/<run>`; `seq2.sh` waits for `b-u5` and shoots s2, p3, c2, c3, ds: change the bin names in the jobs and in it first, delete old `.finished` files. `v3/sc` holds the scenes, `v3/host/job.sh` one window;
   `flange.noshape` with `flange.xdo` is the app without a script. No unit of mine runs there now. To clean up in the end: `~/agents/look-notes` and `~/tmp/look` on vibe2, `bin/u1` on spark.
6. **GitHub performance:** unit `look-gh-main` writes `gh-main.finished` after the release (`perf.yml` runs when a Release run completes). Its last run, 51463304602: Linux failed, Windows cancelled at 90 min. Red: the
   next cause.

`wake.sh <name>...` waits for the first `/root/look-scratch/<name>.finished`; `landed.sh <sha> <worktree> <name>` writes one when a land is on main or failed. After editing files while a run of that worktree waits or
compiles, `touch -c` them before the next run.

## What still shows the old look in my area (read in the code, 13:20)

- The 3D view, sketch and cube: nothing found. Fixed greys that read in both themes stay: control polygons, a sketch's dots in an assembly, a picked region's corner dots, the interfering material's red, the analyses'
  colour scales. Previews in black and white lie on white paper.
- Isolate's panel and slider, the command palette, the section and analysis panels, the drawings' dialogs and panes: hand-drawn, on design's list.
- Print and Download image in dark put the view on white paper, so light sketch lines should vanish there. Read in the code only, Classic dark looks the same; not checked in live.
- Glyphs still Classic's: arrows left and right, close, chevrons, check and cross (plain lines, they fit).
- Kept on purpose: `connectivity-analysis-*`, `dihedral-*`, the logo, `tab-card-notch`.

Known, left as it is: the contact shadow darkens lit lines too (in Classic as well). A label that appears under a resting pointer keeps its resting text colour until the pointer moves. In dark a whole hovered or picked
part's outline takes the theme's amber, not Classic's `#ffc20e`. In a start of ui-parity, an Extrude REMOVE without `oppositeDirection` cuts the other way: write `false`.

The style guard runs here in seconds: `cd crates/app; LOWER_STYLE_GUARD=1 CARGO_MANIFEST_DIR=$PWD /root/look-scratch/guard/g`. Contrast: `python3 /root/look-scratch/contrast/new.py`.

## The look's values

- Icon tones: `primary`, `secondary` (blocks), `secondary-line` (strokes up to 2.75 units, small dots and arrow heads); the values are in the theme files' `[icon]`.
- Plane names in light stay `#5f6d88`: the lightest tone the theme's 4.5:1 test allows (`themes_can_be_read`).
- Light theme's part light: fill 0.22, key 0.44, sky 0.56, wrap 0.3.
- **States switch at once** (docs/DESIGN.md "Components"): read in the code of the cube and the 3D view, no fades found; not measured in the running app.

## Later

- Known: the cube has no edge targets (hit zones are Classic's), and hides the axis parts behind it that Classic shows at 30 %.

## Worktrees

- Only look-notes. This file: `git checkout --detach origin/main` in look-notes, commit it by name (never `-a`: `f81dbc1b89` put design's handoff back to an older version that way), land, back to `pics/u4`.
- `agent/look-window` stays in git for its pictures-only commits (the shadow, the `NOSHAPE_PICTURES` switch); never to land.
- `agent/look-revert` (`1211020d21`) takes back the first 21 commits; only for a failure that can't be fixed.

## Tools, in `/root/look-scratch`

- `r1.sh <name> <host> <worktree> <crates>`: clippy and tests. `w.sh <run>`: `jobs-<run>.txt` on spark with a binary that is there. `pics.sh <name>`: the 3D pictures test on ymini. `bore/f.py`: builds the flange with the CLI.
- `mac-font.sh <name>` (ymini; its worktree is gone, change the path to look-notes), `mac-empty.sh <name> [clippy]` and `gal.sh <name>` (ymini2, look-empty), `v2/get.sh <run>` (vibe2, jobs in `v2/jobs-<run>.txt`,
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
