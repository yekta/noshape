# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 12:01 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 12:01 UTC (newest)
- Print less per command: cap every listing with head; no code ranges over 60 lines, see.py 2 steps at most. Context cap 200k.
- ON MAIN and in green 21e0728b44 (for the 17:00 cut): the seven commits up to 4ec269a6c8, then WAKE-JUMP b96fee35d8, an ANGLE inside its closed loop
  1c7ea55325, Mirror's last side 037f02c4ef, a patterned slot's corners a41e9d2d6d.
- NOT LANDED: 2 commits, worktree skasm-mac, branch agent/skasm-wakejump (crates/sketch/src/inference.rs, crates/scene/src/sketch_mode.rs):
  1. the empty click after a spline handle's drag keeps the selection (`BoxClick::SplineHandle`; 12 of 12 in live). 2. a line ending over an arc's
  missing span is tangent to the arc, over a perpendicular the last move snapped to (10 of 10 takes, ev1214 / ev1215 probe-below-profile).
  GREEN: sketch, scene, clippy both; the full UI tests run on ymini2 (~/tmp/skasm/missui.log, mc2.out). Then land.sh.
  Commit 1 alone (64077a6a) failed in the queue at 10:57 on ops `e2e::urdf_export_joints_from_mates_and_one_link_for_fastened_parts`, which it doesn't
  touch; the "is not one of" text (`off_list`, crates/ops/src/registry.rs) hides the export's own error. Requeue; if it fails again, tell the lead.
- POOL (spark, the code of green 21e0728b44), takes matching / steps:
  - USER-FLOW-4 t1 and t2: 534 of 534, every step (so every look step counts).
  - hooksnap t1 648/668: s529 (live ignored a Ctrl+Z, one take: leave it), s629, s649. t2 650/668: s629, s649 (arc radius: CHAIN-DRAG).
  - all match: boxclick t1, k1, snapk2-a / -b, sktools3 cparc / use / intersect, unwake plain / shift (t1), both sketch-spline-insert-points takes.
  - k3 183/184 (s466) and k3d 116/117 (s104): live varies. extend2 t1 137/157: s130, live varies.
  - sktools2-split t1 / t2 152/171: s152 (ARC-MID-SPLIT). splhandle t1 / t2 148/266: s126, the handle drag with a selection, no rule.
  - ev1214-probe-below-profile-hover 49/122: s47, commit 2 above. ev1214-session-sketch-2 104/169: s101, a spline arm drag with a selection.
  - hm1218-snapprio--t2 s1822 is replay timing: 3 of 3 short runs match.
- NEXT (lead, 12:0x): 1. the pool's rest by cause, biggest first (splhandle: 2 takes x 118 steps, and ev1214-session-sketch-2). 2. CHAIN-DRAG when live2
  has answered (first in its list). 3. the sketch takes of qa's 1,160-take sample, as qa posts them. 4. until then the open sketch rows in TICKETS.md,
  P0 and P1 first, not those waiting for live.
- After landing: replay ev1214-probe-below-profile-hover, the ev1215-probe-below-profile-end takes, ev1214-session-sketch-heavy and splhandle on a new
  spark build (tickets of about 30 min).
- Asked of live2, open: CHAIN-DRAG, PTCIRCLE-LEVEL, DRAGCLICK (a)-(e), (g), MIDSPAN, ARC-MID-SPLIT, DIM-INSIDE-LOOP, the WAKE-JUMP leftovers.
- LISTED, not fitted (lead: list, don't fit): WAKE-JUMP's sd385-glyph-parallel and ev1213-sketch-selected-line-hover-its-end-and-other-line, and its
  "only line" (one take); splhandle s125, s171, s197, s223, s249; ptcdist 0-circle-4 / -5; four fillet runs where live slides one more line (none/h BL,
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
