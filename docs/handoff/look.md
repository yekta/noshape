# look: handoff (2026-12-29, 04:25 UTC)

The older text is in docs/handoff/archive/look.md. Scratch: `/root/look-scratch` (S below). Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## In flight
1. **Shipped in 0.4.122:** the icons (`c7728466`), the error badge and mate tip (`20b312ee`, picture `S/pg/badge41b.png`). Worktree look-edges and its copies are gone.
2. **Mesh, gated commit `1ee1df153d`** (worktree look-mesh-gate, branches `agent/look-thin` = `agent/look-mesh2`; keep). Unit look-gate8: waits for bool's P57 gate and infento run, then `dock.finished`, then
   `tools/bool/gate.sh 1ee1df153d --host vibe2` -> `S/gate2.finished` -> look-fin -> `S/fin.finished`, `S/ordloc/{ar-final,lt-main,lt-final}.out`. Must stop when vibe2 has less than 8 GB free or bool needs the slot.
   PASS: `python3 S/tickland.py S/ordloc/ar-final.out <out>` as a docs commit on top, land once, sha to the lead and psui. Tickets MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH.
   Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps"). Then remove look-mesh-gate-gate (here and vibe2), vibe2 `~/agents/look-mesh`.
   Bar: no body 20 % and 0.1 s slower than main, all 873 within 10 %, no more open sides, every face within its area error. Never loosen the "boundary node off the surface" check.
3. **Thin rounds (MESH-THIN-TORUS-COARSE), lands with 2, never 2 alone** (2 alone fails an export when its second mesh fails or takes over 60 s): branch `agent/look-rounds`, `1f7c1c7273` + `d8eaad4f93` on
   `1ee1df153d` (checked out in look-mesh-gate; `.y/` there is never committed). Kernel only: `cut_strays`, `Round`, `areas_off`, `redo_faces` in `mesh_repair.rs`, `tessellate_export` in `mesh.rs`. 118 kernel tests, 2 inline
   ones, clippy 0; `a_thin_rounds_export_keeps_to_its_tolerance` holds down to 0.002 mm and fails with the cut taken out. 163 public bodies on ymini without -> with the cut: coarse 1282 -> 1331 ms, fine 1960 -> 2070,
   0.006 mm 3079 -> 3836 (triangles +12 %), no more open sides. For 0.4.123: parked until the lead says the 0.4.122 cut is made.
   Missing: the dock, main and mine in turns (display mesh, exports, time, memory; both built on the OCCT installed 04:13): unit look-cmp (`S/cmp-run.sh`, `.y/cmp.sh`, `.y/zz_turn.rs`) waits for bool's check
   and qa's check of psui's arrows on vibe2 -> `S/cmp.finished`, and `S/dock.finished`, which starts look-gate8's gate. 20 % and 0.1 s slower, or gigabytes more memory, holds the change. Then the numbers go in the ticket.
   The dock is private: vibe2 or here only; the repo's test uses my own part.
4. **Look stack:** clone `S/next`, detached `fcbf5c40f2` on main `8dbb71cf62` (tag look-stack-old: `3503bcdc09`, which the pictures show). Theme, render and scene tests pass. UI tests and clippy pass on the old base, the style guard on the new. Unit look-stackpics (spark) -> `S/win/stk/p8x2/{light,dark}/<scene>/NN.png`, `S/stackpics.finished`. Each at 200 % in both themes, also the open
   Measure over the three small buttons lower right; then the icon reviewer, rebase, land. Message `S/msg.txt`, ticket text `S/ticket-sketch-ink.md`. Then tell design that dark is good (they hold back dark
   pictures with a picked part). The clone's origin is the local one: `git fetch /root/projects/noshape-wt/look-mesh-gate refs/remotes/origin/main:refs/look/main`.

## Next
- `cost.sh` (400 round bosses, a Remove's dialog open, orbit and meshing) again with the stack's app; `whole.sh` before New becomes the default.
- Insert's results as list: `afe9af8932` (branch look-list-land), once live2's hm1228-ctxfilter t2 agrees; tick INSERT-RESULTS-AS-LIST-DEAD.
- Thickness analysis with a part picked: after live2's THICKNESS-PICKED-PART. DEFAULT-TOLERANCES: my request of 28 Dec 13:54 in REQUESTS.md.
- docs/TICKETS.md has ICON-EDGES-DARK twice: remove the open one. MESH-EDGE-PAST-END has its own gate.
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
vibe2 `~/agents/look-keep` (`mk`, `three`, `dock`), `~/agents/{look-mesh,look-sketch}`, `~/tmp/look*`; spark `~/tmp/look`, `~/agents/{look-dead,look-sketch}`; ymini and ymini2 `~/noshape-host/look-corpus`, ymini2
`~/noshape-host/look-dots`; here in S: `dock/priv`, `gog`, `three`, `ordloc`, `corpus-mac`, `dots/raw`, `pg/gog1.png`, `gogck.out`, `next`, `wgslck`, `band`; old look-* branches.
