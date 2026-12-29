# look: handoff (2026-12-29, 11:45 UTC)

The older text is in docs/handoff/archive/look.md. Scratch: `/root/look-scratch` (S below). Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## In flight
1. **3D view's mesh on the dock (goes first).** Worktree look-mesh-gate, branch `agent/look-rounds` = `6e096ec1c7`, 27 commits rebased on main of 11:25 (mesh and thin rounds, landing together for 0.4.123; `agent/look-mesh2`,
   `look-thin` and `S/gate6.go` moved to it). The comparison of 11:17 missed the bar: 36 open sides in the 3D view, 12 triangles folded over beside a slanted end (an end's node between two rows, a column not lined up with it).
   Fixed in `Band::nodes`, with cases in `a_thin_round_with_mitred_ends_keeps_its_area_with_few_triangles` that fail without it; the dock's view then has 0 open sides and 52,830 triangles. Dock on vibe2, main -> mine (11:17, before that fix):
   3D view 12 -> 22 ms, 33,462 -> 52,782 triangles, 0.071 -> 0.036 mm off; coarse 22 -> 66 ms, medium 42 -> 101, fine 236 -> 214 (0.115 -> 0.059 mm); set to 0.03 mm 198 -> 450 ms (0.115 -> 0.009 mm);
   set to 0.006 mm 433 -> 677 ms (0.116 -> 0.006 mm). Bar for the view: at most 0.1 s over main, about 67,000 triangles, 0 open sides.
   Running: look-cmp (vibe2's slot, 5 turns again) -> `S/cmp.finished`, `python3 S/cmpread.py`; look-clip (ymini: brep's tests, clippy, the kernel's tests) -> `S/clip.finished`. look-gate8 starts by itself when the comparison ends
   (stop it if the numbers miss the bar: `S/gatestop.sh` on vibe2). `.y/` and `S/dbg.py`'s prints are never committed. `python3 S/thinland.py <TICKETS.md> <out>` ticks MESH-THIN-TORUS-COARSE with the numbers of `cmp.finished`.
   The lead asks in the report: the dock's time and triangles with thin rounds, and whether the mesh fix can land without them.
2. **Mesh gate**: unit look-gate8 (`S/gate8.sh`), waits for `S/dock.finished` (1) -> `S/gate2.finished` -> look-fin -> `S/fin.finished`, `S/ordloc/{ar-final,lt-main,lt-final}.out`.
   It must stop when vibe2 has less than 8 GB free or bool needs the slot. It makes `look-mesh-gate-gate` here and on vibe2 again (0.3 GB here; the old 2.3 GB one is deleted in both places). Remove both after it.
   PASS: `python3 S/tickland.py S/ordloc/ar-final.out <out>` as a docs commit on top, the numbers above in MESH-THIN-TORUS-COARSE, land once, numbers and sha to the lead, sha to psui. Tickets MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE,
   MESH-FILLET-PINCH, MESH-THIN-TORUS-COARSE. Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps").
   Bar: no body 20 % and 0.1 s slower than main, all 873 within 10 %, no more open sides, every face within its area error. Never loosen the "boundary node off the surface" check.
   Thin rounds: kernel only (`cut_strays`, `Round`, `areas_off`, `redo_faces` in `mesh_repair.rs`, `tessellate_export` in `mesh.rs`); without them an export fails when its second mesh fails or takes over 60 s.
3. **Look stack:** clone `S/next`, detached `089a2e334e`, 4 commits rebased on main of 11:40 without conflicts, style guard good. Third pictures all good, the cut outline within 0.12 px of a straight line. Running on spark: look-stk5
   (`S/stackpics5.sh`: tests -> `S/stack5.finished`, app, pictures `S/win/stk5` + `stk6` -> `S/stackpics5.finished`; `stk7` on spark, to fetch by hand: tab folder, empty Configuration panel, mate with limits), then look-marks
   (tests and clippy of HEAD -> `S/marks.finished`). If the app doesn't compile, `stackpics5.finished` says so. Then the icon reviewer, my own look at 200 %, land; message `S/msg.txt`, ticket text `S/ticket-sketch-ink.md`; tell design whether dark is good.
   The clone's origin is the local one: `git fetch /root/projects/noshape-wt/look-mesh-gate refs/remotes/origin/main:refs/look/main`.
4. **Two small fixes to land by themselves** (worktree and branch look-tol, cherry-pick onto main): `2b65ee4058` no dark line on a cutting tool's round sides (unit look-tool -> `S/tool.finished`), `4aeaf0a73d` outline of the Appearance dialog's chosen colour (unit look-sw -> `S/sw.finished`).
   **Default tolerances' search** `80165a1fe3`, same branch: 1557 passed, 4 take tests lacked recordings (run again in look-tool); test `the_default_tolerances_search_finds_a_standard_and_applies_it`
   (`select_item.rs`) are shared for it. Waits for live2 (REQUESTS.md, 28 Dec 13:54): do its rows look and act as the Form picker's, what do the tabs Current document (its Variable Studios) and Other documents do on a click. Those two tabs stay empty until then.

## Next
- `cost.sh` (400 round bosses, a Remove's dialog open, orbit and meshing) again with the stack's app (its `new-app` on spark is deleted: copy the stack's there); `whole.sh` before New becomes the default.
- Insert's results as list: `afe9af8932` (branch look-list-land), once live2's hm1228-ctxfilter t2 agrees; tick INSERT-RESULTS-AS-LIST-DEAD.
- Thickness analysis with a part picked: after live2's THICKNESS-PICKED-PART.
- design's next stack comes later: leave `measure_low` alone until then.
- Pictures still to take: the drawing's shaded view (the rest is in stk5 to stk7).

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
