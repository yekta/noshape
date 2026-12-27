# look: handoff (2026-12-27, 12:45 UTC)

Owns the icons, the 3D view's look and the view cube, sketch mode's look, and the new look of Documents, Preferences, company settings, history, releases,
Feature Studio, section view, analysis panels, tool search and About (docs/DESIGN.md; briefs in `/root/lead-scratch/design/prompt-common.txt` and `prompt-look.txt`).
The new look shows only with `NOSHAPE_THEME=light|dark` or the choice in Preferences (design's); Classic stays pixel for pixel v0.4.111, but for smoother sketch curves.

## The lead's orders in force (27 Dec, 12:37 and 12:40)
The picture branch goes into the **05:00 release (28 Dec)**, not tonight's. `ee388f11` was withdrawn from the queue by the lead at 12:38 (the daemon's log says so).
1. **Nothing heavy on vibe2 before 15:15 UTC.** Until then: the ink rule into the picture branch, the pictures' script ready. Time left: read and write the mesh commit's code only.
2. **As soon as design's cut `948c13cc` is on main, rebase the branch onto it** and settle the clashes then (`app-core`, `part-studio-ui`, `start-ui`, `crates/ui`, `light.toml`), not in the evening.
3. **From 15:15**: the drag timing on ymini, old and new by turns. Bar: letting go in the 200-curve sketch 20 % or 0.1 s slower at most. Then the pictures: a light part, a dark part, a sketch
   across the edge, light and dark. Check them at 200 % (sketch lines and dimension texts where a light part meets a dark background), then send the lead the folder.
4. **Queued by 22:00 at the latest**, all green. `land.sh` works as usual.
5. The mesh commit's gate comes after bool's 0055, and only after the lead has been told the numbers.
- One copy of mine per host. At most 40 lines cut at 160 characters per command; end the turn at 180k. Reports of at most 5 lines: pictures, a landing, a failure.
- Corners: no item rounder than 8; dialogs and messages 12; feature dialogs and side panels 16. No typed-in colours, sizes, radii. Never change what is hit. Names stay whole.
- Before queueing: guard, theme test, box tests (`stands_on_the_scale`) of the ui crates touched. Before New becomes the default: whole new look against whole Classic (`whole.sh`, ymini2).
- spark: one small job at a time, at most 40 min; `sk4` stays. Never `slot --list` on any host (it queues a job called `--list`).

## Branches
| Branch | Worktree | State |
|---|---|---|
| `agent/look-fields` | look-faults | **`ee388f1131`**, the picture branch, 12 commits on main of 12:32. Guard and the landing's clippy pass. |
| `agent/look-ink` | look-sketch | **`b182190640`**, two commits (`50c5a9d94a`, `b182190640`) on the branch's OLD head `19d5d2386d`. **Not compiled since its last fix.** |
| `agent/look-mesh` | look-mesh | **`66bb891ce0`** and an uncommitted change in `crates/brep/src/mesh/mod.rs` (`Bends`), to be amended into it once green. Not compiled. |

Never commit: look-sketch `.y/`; look-mesh `crates/kernel/tests/zz_probe.rs`, `mod zz_probe;` in `crates/kernel/tests/all.rs`, `.zz*`. Backups: `look-mesh-q`, `look-edge` (MESH-EDGE-PAST-END, own gate later),
`look-mesh-steps`, `look-mesh-pre`, `agent/look-after-before`, `-old`, `look-top`, `look-stack`, `look-faults-wip`.

## 1. The ink rule into the picture branch
- `cd look-faults; git cherry-pick 50c5a9d94a b182190640` (they touch files the branch has; no clash expected).
- **How it works**: tokens `view3d.other-ink`. Parts that ask for the other ink are marked in the stencil where they are front-most (section caps too), and each ink of a line is drawn on its side only.
  Texts (`part_studio/value_ink.rs`): one ink each, by the part under the middle (`scene/src/under.rs`), chosen anew only while the view stands still. A sketch in the flat view keeps the theme's own ink.
- **Checked**: render 49 tests pass; render, scene, app-core compile. `part-studio-ui` had six errors, fixed since (the closure `ink_of` moved below the places that write `self.ui`; imports of the tests).
  Not seen yet: the scene tests after `under.rs` was changed (values sorted by x), `new_look_tests::` (two new ones), any picture, the drag time.
- **`look-ink3`** (unit, ymini2, ticket 1798372566.72647, put aside by the lead's order of tickets): builds the app from `b182190640`'s code, takes `ink-parts` in dark and light
  -> `win/ink3/{dark,light}/ink-parts/NN.png`, then `new_look_tests::` -> `ink3.finished`. It copied the code before the rebase: good for a first look and for compiling, not the final pictures.
  The script for those is `ink3.sh` itself, started again from the finished branch (it reads the worktree look-sketch: change the path to look-faults).

## 2. The drag timing (nothing sound yet)
- Numbers so far, vibe2 at load 35 to 130, finer curves on (always first) / off, medians: 200 lines + 400 circles 53.5 / 32.1 ms (10 pairs); 1200 lines + 2400 circles 485 / 249 ms (3 pairs). Splitting itself 4 to 15 ms.
- Each process has only **two sound releases**: at run 2 the test's own check "the corner lit under the pointer" fails (`latency_tests.rs`), on vibe2 and on the Mac. Cause unknown, the test or the app: look at its message.
- `ffpatch2.py` (scratch, host copy only) turns the finer curves on and off in one program; `OLD_FIRST=1` starts with the old one, `SIZE=S200|S1200`, `RUNS=2`. `ffi.sh` runs 6 + 6 and 5 + 5 processes on vibe2:
  **write its ymini version** (slotq ticket as in `ffm.sh`; own TMPDIR, NOSHAPE_CONFIG_DIR, NOSHAPE_CACHE_DIR; at most 40 min).
- `fipatch.py`, `inkb.sh`: the same drag over a light plate, ink rule on and off by turns, untried and written for vibe2. The 200-curve sketch must not get slower to draw.
- If the big sketch really is slower: a fix before queueing. qa has the vibe2 numbers and waits for the swapped-order ones; zooming is not timed by anyone yet.

## 3. The mesh commit (next release after)
- Tests were green at `66bb891ce0` (50 mesher tests, `mesh_repair` 5). Against main, 873 bodies: faces over the allowed error, coarse 101/257, medium 158/547, fine 132/376, very fine 78/95; triangles
  +8.6/+4.5/+1.1/+1.2 %; open bodies in the export 227/228, 227/228, 227/227; the four private files 0 open sides.
- **Too slow**: +12 % at fine and medium (3981 -> 4461 ms, 2494 -> 2804 ms), bar 10 %. Cause: splines measured at eighths, twice per edge and round. `Bends` measures each step once for both faces and all rounds; arcs by formula.
- `mpc.sh` was stopped before it compiled: tests, areas (`ar.cmp`), then `ordmore.sh` against main -> `mpc.finished`. After 15:15, and after the picture branch.
- Then: amend; `muts.sh` (`none` passes; `steps`, `seed`, `off`, `dome` fail a test); `ckp.sh` (242a83fe's cause into `tickets-mesh.diff` at CAUSE_HERE, counts updated); tell the lead; gate `tools/bool/gate.sh <sha>`.
- Release note, no promise of "no gaps": large trimmed faces and narrow fillet ends no longer show black, missing or collapsed; the export warning still covers parts that do have gaps.
- **Private files** (vibe2 `~/lead-private/goggles-1227`): mode-700 copies on vibe2 or local only, never spark or a Mac. Never repeat the parts' names; tests use made-up sizes.
- When landed: tell psui the sha; delete vibe2 `~/tmp/look-gog`, `~/agents/look-mesh`, local `gog/`, `ordloc`, `probe-bin`, `pg/gog1.png`, `/tmp/look-{old,new}.perf`, `/tmp/ffp`, `parked/look-mesh`, the worktree
  `look-mesh-gate`, spark's `agents/look-mesh`.

## 4. After that
1. MESH-EDGE-PAST-END (`look-edge`) with its own gate. 2. `whole.sh` on ymini2 (needs look-sketch `.y/{bench,whole}.rs`).
3. Clean up: ymini2 `agents/look-panels`, `look-sketch`, `look-shots`; ymini `agents/look-panels`, `look-shots`; `cubelab`; spark `agents/look-audit`, `look-sketch`; backup branches.

## Settled with others
- design rebases onto us or we onto it; it takes our side in `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head`. Title rows are 48 everywhere already. Typed text starts 12 px from a field's
  outer edge; design goes through its own fields once `TextBoxLook` is on main: don't change any in its files. `pane_switch` and `take_out` come with `948c13cc`.
- qa: smoother sketch curves in Classic are no fault; points that look different in Classic are one.

## How to run
- Guard: `bash /root/look-scratch/guard.sh <worktree>`; theme test local with `CARGO_TARGET_DIR=/root/look-scratch/theme-target CARGO_BUILD_JOBS=3 nice -n 15`.
- Land: unit `look-land` running `/root/look-scratch/landv.sh <worktree name>` -> `land-<name>.log`; queue host vibe2.
- Pictures: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt`; ymini2 `pgm.sh`, `ink3.sh`. WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files. One run per tree and host at a time.
