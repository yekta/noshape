# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 12:58 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 12:58 UTC (newest)
- Print less per command: cap every listing with head; no code ranges over 60 lines, see.py 2 steps at most. Context cap 200k.
- ON MAIN and in green 21e0728b44 (for the 17:00 cut): the seven commits up to 4ec269a6c8, then WAKE-JUMP b96fee35d8, an ANGLE inside its closed loop
  1c7ea55325, Mirror's last side 037f02c4ef, a patterned slot's corners a41e9d2d6d.
- IN THE LAND QUEUE since 12:16: 9959dc2f (2 commits, all tests green): the empty click after a spline handle's drag keeps the selection; a line ending
  over an arc's missing span is tangent to it. Its first try (64077a6a) failed on ops `e2e::urdf_export_joints_from_mates...`, which it doesn't touch: the
  "is not one of" text (`off_list`, crates/ops/src/registry.rs) hides the export's own error (URDF isn't in export_parts' `format` list, so any failure
  reads so). If it fails there again, tell the lead / dx. Requeue only from skasm-mac, once it has landed or failed.
- NOT LANDED, worktree skasm-mac (branch agent/skasm-wakejump), 2 commits over 9959dc2f, both from psui's USER-FLOW-4 looks:
  1. 3762b078e8 a line only held to first order is under-defined (s267-s444; `free_to_second_order`, solver.rs). 2. 5f7dd6ed6f a linear pattern's squares,
  labels and spacing dimension hang from its direction line's start (s492-s525; `leading_point`, `linear_anchor`, sketch_mode.rs; live's pixels:
  ~/tmp/skasm/patpx.py). GREEN: sketch, scene, clippy (with the PARALLEL commit below them; not rerun without it). RUNNING: the UI tests in two halves
  (~/tmp/skasm/ui2.sh anch -> anch-1.out on ymini2, anch-2.out on ymini) and, on spark, the time of a solve with and without commit 1
  (~/tmp/skasm/timing.log: "TIMING n ..", new first, then after OLD the old solver). Land both when the UI is green and a large sketch isn't slower to
  notice; if it is, limit the check. Then answer psui: both done, its (1270, 838) was the "3x"'s right end; the leader starts on the slot's lower edge.
  skasm-uf3 has the timing test and solver-old.txt uncommitted: `git checkout . && rm crates/sketch/solver-old.txt` there after reading the log.
- HELD, branch agent/skasm-parallel-steep (3d2b17640a): PARALLEL to a woken line reaches 7.5 px from half a pixel right of and below the pointer, not 8 px
  each way (`parallel_in_reach`; with WAKE-JUMP's angle cases). It fits every live line, but the snap matrix row wake/sketch-line/parallel (a steep line,
  7.39 px off as probed) then fails, and no take has a steep line. PARALLEL-STEEP asked of live2 (10 clicks): half a pixel right and down, or one pixel
  down. Don't change the row without it. After the answer: set the shift, cherry-pick, run sketch, scene and UI.
- REPLAYS queued on spark since 12:04, behind bool and psui (units skasm-tk0..3; logs ~/tmp/skasm/tk<n>.log end "tk<n>.txt DONE"; output spark
  ~/tmp/skasm/tk/). They run the app in ~/agents/skasm-uf3/target: built 12:30 from 3d2b17640a = 9959dc2f + the PARALLEL commit, WITHOUT 3762b078e8 and
  5f7dd6ed6f (spark's timing run builds only the sketch crate's tests). tk0 = 11 takes for 9959dc2f (the ev1214 / ev1215 probe-below-profile takes, splhandle t1,
  ev1214-session-sketch-2); tk1, tk2 = 97 takes (5,729 steps) of the open sketch tickets, none in qa's sample (~/tmp/skasm/tix.txt: ticket line, name,
  take, steps); tk3 = hm1218-snapprio k2, k4, k5, k6 (P1 SKETCH-SNAP-PRIORITY-CROWDED; k1 matches, k3 / k3d differ only where live varies).
  THEN: update the tickets in one docs commit (also close SKETCH-SPLINE-INSERT-POINT-CONSTRAINTS, l. 12092, both takes match), fix the biggest cause.
- POOL (spark, the code of green 21e0728b44), takes matching / steps:
  - USER-FLOW-4 t1 and t2: 534 of 534, every step (so every look step counts).
  - hooksnap t1 648/668: s529 (live ignored a Ctrl+Z, one take: leave it), s629, s649. t2 650/668: s629, s649 (arc radius: CHAIN-DRAG).
  - all match: boxclick t1, k1, snapk2-a / -b, sktools3 cparc / use / intersect, unwake plain / shift (t1), both sketch-spline-insert-points takes.
  - k3 183/184 (s466) and k3d 116/117 (s104): live varies. extend2 t1 137/157: s130, live varies.
  - sktools2-split t1 / t2 152/171: s152 (ARC-MID-SPLIT). splhandle t1 / t2 148/266: s126, the handle drag with a selection, no rule.
  - ev1214-probe-below-profile-hover 49/122: s47, commit 2 above. ev1214-session-sketch-2 104/169: s101, a spline arm drag with a selection.
  - hm1218-snapprio--t2 s1822 is replay timing: 3 of 3 short runs match.
- CAUSES LEFT PER TAKE: hooksnap t1 / t2 s629, s649: CHAIN-DRAG. sktools2-split t1 / t2 s152: ARC-MID-SPLIT. splhandle t1 / t2 s126 and
  ev1214-session-sketch-2 s101: SPLINE-ARM-DRAG-PATH (asked 12:0x; the 2 h fit found no rule, don't fit again without it). hooksnap t1 s529, k3 s466,
  k3d s104, extend2 s130: live varies, leave them. boxclick, k1 and USER-FLOW-4: nothing left.
- NEXT (lead): the biggest cause from the four replays; CHAIN-DRAG when live2 has answered; the sketch takes of qa's 1,160-take sample as qa posts them
  (qa knows: my old takes are off its list, and it won't queue my 97); then the open sketch rows in TICKETS.md, P0 and P1 first.
- Asked of live2, open: CHAIN-DRAG (first), PARALLEL-STEEP, hm1222-wakejump6 (which near earlier line stops WAKE-JUMP: "only line" is too strict, a far
  one doesn't stop it), sd385 with Show constraints on, SPLINE-ARM-DRAG-PATH, PTCIRCLE-LEVEL, DRAGCLICK (a)-(e), (g), MIDSPAN, ARC-MID-SPLIT, DIM-INSIDE-LOOP.
- LISTED, not fitted (lead: list, don't fit): WAKE-JUMP's sd385-glyph-parallel; splhandle s125, s171, s197, s223, s249; ptcdist 0-circle-4 / -5; four fillet runs where live slides one more line (none/h BL,
  w TR, w BR); circular pattern of a slot (not measured); PTCIRC 190, 280, 290, 330, 340, 350; hm1218-wake3 and the older rows in the archive.
- qa's DRW-INSERTED-VIEW-SELECTION-KIND: EDGE in 10 takes, VIEW only in drw-insert-view-top-1to1; live2 retake asked through qa. Still VIEW = a real
  rule, code it (drawing_ui_state.rs, commit 4b745c8ad0).
- Don't loosen a test's tolerance without a live capture. In tests use live's own pixels (pointer = pixel + (0.5, -0.5)).
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- spark: only the `noshape` login, one heavy job, never work around its guard (DECISIONS). Replay build tree there: ~/agents/skasm-uf3.
- CLEANUP when the replays are done: local worktree skasm-uf3, ~/tmp/skasm/all-0252, rp174, rp178sc, u4, mini; spark ~/agents/skasm-uf3 and
  ~/tmp/skasm. Keep skasm-mac's copies on the hosts while that worktree is in use.

## How to run
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `spark-pool-b.sh` with a take list like `pool-b.txt` in its ~/tmp/skasm; build with sb.sh from worktree skasm-uf3.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
