# look: handoff (2026-12-29, 02:55 UTC)

The older text is in docs/handoff/archive/look.md. Scratch: `/root/look-scratch` (S below). Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## In flight
1. **Error badge and mate tip (0.4.123):** `453f5d6940` in worktree look-edges, icon reviewer said ship, queued on vibe2 as `ed35aecb`. When landed: lead gets the sha and `S/pg/badge41b.png`; remove the worktree and
   its copies (ymini2, spark `~/agents/look-edges`). The icons of 0.4.122 are on main as `c7728466`.
2. **Mesh, gated commit `1ee1df153d`** (worktree look-mesh-gate, branches `agent/look-thin` = `agent/look-mesh2`; keep). Unit look-gate7: waits for bool's P57 gate and infento run, then `dock.finished`, then
   `tools/bool/gate.sh 1ee1df153d --host vibe2` -> `S/gate2.finished` -> look-fin -> `S/fin.finished`, `S/ordloc/{ar-final,lt-main,lt-final}.out`. Must stop when vibe2 has less than 8 GB free or bool needs the slot.
   PASS: `python3 S/tickland.py S/ordloc/ar-final.out <out>` as a docs commit on top, land once, sha to the lead and psui. Tickets MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH.
   Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps"). Then remove look-mesh-gate-gate (here and vibe2), vibe2 `~/agents/look-mesh`.
   Bar: no body 20 % and 0.1 s slower than main, all 873 within 10 %, no more open sides, every face within its area error. Never loosen the "boundary node off the surface" check.
3. **Thin rounds (MESH-THIN-TORUS-COARSE), not in that landing:** its own commit on `1ee1df153d`, branch `agent/look-rounds` (checked out in look-mesh-gate; `.y/` there is never committed). Kernel only (`cut_strays` in
   `mesh_repair.rs`, `mesh.rs`, test `a_thin_rounds_export_keeps_to_its_tolerance`). On my own parts every setting holds within 0.2 %. 163 public bodies, without and with it (ymini): coarse 907 -> 955 ms, fine 1662 -> 1736,
   0.006 mm 2768 -> 3394 (triangles +20 %: they were too far off before); no more open sides. 118 kernel tests, clippy 0, the test fails with the cut taken out. Missing: the dock itself (unit look-dock, vibe2 after bool's
   infento run -> `S/dock.finished`). Then error + triangles + time next to main's in the ticket; close it only if 0.006 holds on the dock; land after the gated commit. If 0.03 needs many more triangles: numbers to the lead.
   The dock is private: vibe2 or here only; the repo's test uses my own part.
4. **Look stack:** clone `S/next`, detached `3503bcdc09` on main `f3644210ed` (57 commits in one). Theme, render and scene tests pass. Unit look-stack step c (ymini2: THEMES.md, UI tests, clippy) -> `S/stack-c.finished`;
   copy `docs/THEMES.md` back from ymini2 `~/noshape-host/agents/next/src/docs/`. Unit look-stackpics (spark) -> `S/win/stk/p8x2/{light,dark}/<scene>/NN.png`, `S/stackpics.finished`. Each at 200 % in both themes, also the open
   Measure over the three small buttons lower right; then the icon reviewer, rebase, land. Message `S/msg.txt`, ticket text `S/ticket-sketch-ink.md`. Then tell design that dark is good (they hold back dark
   pictures with a picked part). The clone's origin is the local one: `git fetch /root/projects/noshape-wt/look-edges refs/remotes/origin/main:refs/look/main`.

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
- Pictures: `S/stackpics.sh`; scenes `S/v3/sc/*.json`; sheets `sheet.sh`, `crop.sh`. Corpus run: `S/export-run.sh`, totals `python3 S/extot.py <log>`. Dock: `S/dock-run.sh`.
- vibe2's mesher kit: `~/agents/look-keep/mk`, sources `S/mk`, `vq.sh build <name>`.

## To delete when done (after a look inside)
vibe2 `~/agents/look-keep` (`mk`, `three`, `dock`), `~/agents/{look-mesh,look-sketch}`, `~/tmp/look*`; spark `~/tmp/look`, `~/agents/{look-dead,look-sketch,look-edges}`; ymini and ymini2 `~/noshape-host/look-corpus`, ymini2
`~/noshape-host/look-dots`; here in S: `dock/priv`, `gog`, `three`, `ordloc`, `corpus-mac`, `dots/raw`, `pg/gog1.png`, `gogck.out`, `next`, `wgslck`, `band`; old look-* branches.
