# look: handoff (2026-12-29, 08:00 UTC)

The older text is in docs/handoff/archive/look.md. Scratch: `/root/look-scratch` (S below). Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## In flight
1. **3D view's mesh on the dock (goes first).** Worktree look-mesh-gate, branch `agent/look-rounds` = `agent/look-mesh2` = `agent/look-thin` = `b538851f04` (mesh and thin rounds, landing together for 0.4.123; fix and test of MESH-EDGE-PAST-END are in it).
   The dock on vibe2, main -> mine, both on the OCCT of 04:13:
   | | ms | triangles | open sides | mm off |
   |---|---|---|---|---|
   | 3D view | 10 -> 1008, **fails** | 33,462 -> 477,342 | 540 -> 0 | |
   | coarse / medium / fine | 20 -> 66 / 37 -> 78 / 186 -> 181 | 12,830 -> 12,920 / 35,410 -> 36,212 / 203,436 -> 238,680 | 0 | fine 0.1153 -> 0.0588 |
   | set to 0.03 mm | 188 -> 305 (accepted by the lead) | 203,412 -> 269,122 | 0 | 0.1153 -> 0.0294 |
   | set to 0.006 mm | 419 -> 604 (accepted by the lead) | 425,124 -> 1,044,286 | 0 | 0.1157 -> 0.0059 |
   Bar for the view: at most 0.1 s over main, about 67,000 triangles, 0 open sides. Cause: thin rounds of about 340 degrees whose one rim is two arcs and whose ends are mitred: the strip mesher refused them and the grid's rows
   didn't meet the rims, so the area check halved the edges seven times. Fix written, **uncommitted, not compiled yet**, in `crates/brep/src/mesh/{mod,tests}.rs`, test `a_thin_round_with_mitred_ends_keeps_its_area_with_few_triangles`.
   Unit look-mitre (`S/mitre-run.sh`, ymini) -> `S/mitre.finished`; with `was` in `S/mitre.arg` it runs the new test on the committed mesher (must fail). Then brep and kernel tests, clippy, commit, the dock again
   (unit look-cmp, `S/cmp-run.sh`, `python3 S/cmpread.py`; `.y/base` = main's sources, refresh after a rebase), the 873 bodies. `.y/` is never committed.
2. **Mesh gate**, stopped 07:11, starts again after 1: rebase, move the branches and `S/gate6.go` to the new sha, unit look-gate8 (`S/gate8.sh`) -> `S/gate2.finished` -> look-fin -> `S/fin.finished`, `S/ordloc/{ar-final,lt-main,lt-final}.out`.
   It must stop when vibe2 has less than 8 GB free or bool needs the slot. It makes `look-mesh-gate-gate` on vibe2 again (2.3 GB).
   PASS: `python3 S/tickland.py S/ordloc/ar-final.out <out>` as a docs commit on top, the numbers above in MESH-THIN-TORUS-COARSE, land once, numbers and sha to the lead, sha to psui. Tickets MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE,
   MESH-FILLET-PINCH, MESH-THIN-TORUS-COARSE. Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps").
   Bar: no body 20 % and 0.1 s slower than main, all 873 within 10 %, no more open sides, every face within its area error. Never loosen the "boundary node off the surface" check.
   Thin rounds: kernel only (`cut_strays`, `Round`, `areas_off`, `redo_faces` in `mesh_repair.rs`, `tessellate_export` in `mesh.rs`); without them an export fails when its second mesh fails or takes over 60 s.
3. **Look stack:** clone `S/next`, detached `68f79baad6` on main `12dc600170`. Tests on ymini2, unit look-m1: `S/m1a.finished` good, `m1b`, `m1c` running. Third pictures on spark, units look-stackpics3 and 4 -> `S/win/stk/p8x2/{light,dark}/<scene>/NN.png`,
   `S/stackpics{3,4}.finished`. Then the icon reviewer, my own look at 200 %, rebase, land; message `S/msg.txt`, ticket text `S/ticket-sketch-ink.md`; tell design whether dark is good. Don't edit in `S/next` while the units use it.
   The clone's origin is the local one: `git fetch /root/projects/noshape-wt/look-mesh-gate refs/remotes/origin/main:refs/look/main`.
4. **Default tolerances' search:** `4345d42927` (worktree and branch look-tol, on main `be43aa40d1`), written and not compiled; test `the_default_tolerances_search_finds_a_standard_and_applies_it`. The libraries' search box, keys and list
   (`select_item.rs`) are shared for it. Waits for live2 (REQUESTS.md, 28 Dec 13:54): do its rows look and act as the Form picker's, what do the tabs Current document (its Variable Studios) and Other documents do on a click. Those two tabs stay empty until then.

## Next
- `cost.sh` (400 round bosses, a Remove's dialog open, orbit and meshing) again with the stack's app (its `new-app` on spark is deleted: copy the stack's there); `whole.sh` before New becomes the default.
- Insert's results as list: `afe9af8932` (branch look-list-land), once live2's hm1228-ctxfilter t2 agrees; tick INSERT-RESULTS-AS-LIST-DEAD.
- Thickness analysis with a part picked: after live2's THICKNESS-PICKED-PART.
- design's next stack comes later: leave `measure_low` alone until then.
- Pictures still to take: title bar, tab bar with a folder, Configurations' empty note, section view, drag arrows, analysis marks, mate values and axes, exploded view, the drawing's shaded view.

## Orders that stay
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing. Icon reviewer: thread 5e628222; then I look myself at 200 %, light and dark, whole windows.
- Different things keep different icons; solids keep two tones. No typed-in colours, sizes, radii, opacities. Faults in Classic are fixed too. No slower orbiting or typing with a dialog open.
- Live's recorded behaviour first; not recorded: a request for live2 at the end of REQUESTS.md, then the next ticket. A test for each fix, and a run with the fix taken out.
- docs/DECISIONS.md and handoffs land alone. Reports only for a landing, pictures or a failure, 5 lines at most.
- Builds on spark (5 apps, goes of 20 minutes, through its queue), ymini, ymini2 (one ticket each, 40 minutes) or vibe2 (one job of mine), never here.
- Private files (goggles, b0/s48.step, the dock, corpus cases of unknown origin = the 873 bodies): vibe2 and here only, mode 700, never spark or a Mac; no part names; deleted when done.
- ymini is the user's own Mac with their Noshape running: own TMPDIR, NOSHAPE_CONFIG_DIR, NOSHAPE_CACHE_DIR; no screencapture.

## Settled
- Live draws a round with 72 sides at every zoom. `linear_deflection` of an export is twice the chord asked for, calibrated against live: don't change.
- Broken input, not the mesher: 269c06e4 (edge tolerance 2.5 mm); 09489f90 f17/f19 (endless planes). Two solids sharing a face or an edge look open and aren't.
- A picked cylinder's side: `silhouette_edges` pairs triangles by position, not by vertex number (`agent/look-seam` `60bee792d2`).
- design's own fields, not to change: `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head`.
- Left typed in on purpose: analysis scales, appearance palettes, environment maps, the drawing's paper.

## How to run
- Style guard: `bash S/guard-any.sh x 14 <folder>`. Syntax: `rustfmt --edition 2024 --check --config-path /dev/null <file> 2>&1 | grep "^error"` (always after a rebase).
- Land: unit running `bash S/landv.sh <worktree name>` -> `S/land-<name>.log`; requeue from the same worktree name. The queue's truth: vibe2 `~/land/daemon.log`, `pending`, `run/*/check.log`.
- Units: `systemd-run -q --unit=… -E HOME=/root -E PATH="$PATH" /usr/bin/bash <script>`. rb.sh copies the code when it starts; `touch -c` edited files. Never edit a script a unit reads.
- Pictures: `S/stackpics.sh`; scenes `S/v3/sc/*.json`; sheets `sheet.sh`, `crop.sh`. Corpus run: `S/export-run.sh`, totals `python3 S/extot.py <log>`. Dock: `S/cmp-run.sh`.
- vibe2's mesher kit: `~/agents/look-keep/mk`, sources `S/mk`, `vq.sh build <name>`.

## To delete when done (after a look inside)
Cleaned 12-29 07:49 (vibe2 53 -> 60 GB free, spark's `~/tmp/look` 15 -> 3.2 GB, both Macs' look-shots and look-logs). Left: vibe2 `~/agents/look-keep/{dock,three}`, `~/agents/{look-mesh,look-mesh-gate}`; spark `~/tmp/look`;
ymini and ymini2 `~/noshape-host/look-corpus`; here worktree look-mesh-gate-gate once the gate is through, and in S: `dock/priv`, `gog`, `three`, `ordloc`, `corpus-mac`, `dots/raw`, `pg/gog1.png`, `gogck.out`, `next`, `wgslck`, `band`; old look-* branches.
