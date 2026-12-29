# look: handoff (2026-12-29, 14:00 UTC)

The older text is in docs/handoff/archive/look.md. Scratch: `/root/look-scratch` (S below). Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## In flight
1. **The 3D view's mesh and the thin rounds, landed together (goes first).** Worktree look-mesh-gate, branch `agent/look-mesh-land` = `0892bcf3f9` (27 commits on main of 12:52; the mesh code is that of `6e096ec1c7`, which the gate measures).
   The lead's order (12:48): "don't split it"; queue it without asking again once these four are fine, then send the lead the sha and the worst case of each check, and psui the sha:
   a. *Same code*: the gate's commit and the landing's have identical mesh code; if not, run the gate again on the final commit.
   b. *Gate*: no part gains open sides or changes its volume; name any part over 0.1 s slower than main or over twice the triangles.
   c. *Pictures*: the dock and two other parts with thin rounds, main against mine, in both looks. The dock's stay on vibe2 and here.
   d. *Cut outline* of the section view, in the same pictures.
   Dock, main -> mine: view 10 -> 18 ms, 33,462 -> 52,830 triangles, 540 -> 0 open, 0.071 -> 0.036 mm; coarse 21 -> 68, medium 45 -> 82, fine 193 -> 175, 0.03 mm 196 -> 387, 0.006 mm 433 -> 549 ms (0.116 -> 0.006 mm). Accepted by the lead; they go in the ticket.
   Check a passes (13:12). Units: look-gate10 (`S/gate10.sh`, 4 jobs, starts at 12 GB free, stops below 8, up to 20 tries, what is finished is kept; log `S/gate8.log`) -> `S/gate2.finished` -> look-fin (`S/fin.sh`) -> `S/fin.finished`, `S/ordloc/{ar-final,lt-main,lt-final}.out` -> look-dockpics -> `S/dockpics.finished`, `S/dock/priv/pics/`.
   Per part: `scp vibe2:agents/look-keep/three/bar-{main,final}.out S/ordloc/`, then `python3 S/barcmp.py S/ordloc/bar-main.out S/ordloc/bar-final.out`. The probe is checked. fin-run's slot limit is 4500 s: watch for a timeout.
   Two other parts: `r-bar` and `r-knob` (`S/win/rn0/`) look the same in main and mine, the cut's outline is whole; but they are too simple to show the change, so `S/rounds/mk2.py` made `r-wall` and `r-cap` (thin rounds ended by leaning slots). Unit look-rn1 on spark -> `S/rn1.finished` (triangles, open sides, volume of both apps' STL by `S/rounds/tri.py`), `S/win/rn1/` (`mainx2` beside `newx2`, light and dark).
   To stop the gate: stop the units, `ssh vibe2 "bash -s <sha>" < S/gatestop.sh`; it must stop below 8 GB free or when bool needs the slot.
   Then: `S/tickland.py S/ordloc/ar-final.out <out>` and `S/thinland.py` as a ticket commit on top, rebase, queue. Tickets MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH, MESH-THIN-TORUS-COARSE, MESH-EDGE-PAST-END.
   Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps"). Never loosen the "boundary node off the surface" check.
2. **Look stack:** clone `S/next`, detached `3b8f93e844`, 6 commits on main `7dc8701361` (merges cleanly with main of 13:55), plus three uncommitted changes: the Bezier test with odd sizes, the origin's test (draws the origin now; passes, and fails with the fix out), the tab preview card's pointer beside the card (`tab_thumbs.rs`, `NOTCH_W`).
   Unit look-stk9 on spark (clippy, app `stack-app5`, pictures of the tab card) -> `S/stackpics9.finished`, `S/win/stk9/`. The other pictures are looked at and fine. Then commit the three, send `S/rev-msg.txt` to the icon reviewer, look myself at 200 %, land; ticket text `S/ticket-sketch-ink.md`; tell design whether dark is good.
   The clone's origin is the local one: `git fetch /root/projects/noshape-wt/look-mesh-gate refs/remotes/origin/main:refs/look/main`.
3. **Two small fixes to land by themselves** (worktree and branch look-tol, cherry-pick onto main): `c91323fc35` no dark line on a cutting tool's round sides, `669425b179` outline of the Appearance dialog's chosen colour. Units look-sw -> `S/sw.finished`, look-tool2 -> `S/tool2.finished`.
   **Default tolerances' search** `80165a1fe3`, same branch, waits for live2 (REQUESTS.md, 28 Dec 13:54): do its rows look and act as the Form picker's, what do the tabs Current document (its Variable Studios) and Other documents do on a click. Those two tabs stay empty until then.

## Next
- `cost.sh` (400 round bosses, a Remove's dialog open, orbit and meshing) again with the stack's app (its `new-app` on spark is deleted: copy `stack-app5` there); `whole.sh` before New becomes the default.
- Insert's results as list: `afe9af8932` (branch look-list-land), once live2's hm1228-ctxfilter t2 agrees; tick INSERT-RESULTS-AS-LIST-DEAD.
- Thickness analysis with a part picked: after live2's THICKNESS-PICKED-PART.
- design's next stack comes later: leave `measure_low` alone until then.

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
Cleaned 12-29 07:49 (vibe2 53 -> 60 GB free, spark's `~/tmp/look` 15 -> 3.2 GB, both Macs' look-shots and look-logs). Left: vibe2 `~/agents/look-keep/{dock,three,pics}`, `~/agents/{look-mesh,look-mesh-gate}`; spark `~/tmp/look`;
ymini and ymini2 `~/noshape-host/look-corpus`; here worktree look-mesh-gate-gate once the gate is through, and in S: `dock/priv`, `rounds`, `gog`, `three`, `ordloc`, `corpus-mac`, `dots/raw`, `pg/gog1.png`, `gogck.out`, `next`, `wgslck`, `band`; old look-* branches.
