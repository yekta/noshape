# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-07 20:58 UTC.

## RESUME HERE (12-07 20:58 UTC)
- P0 FIRST (lead 12-07 20:3x, user): an Add or Remove extrude sketched exactly on the target part's face fails "Selected
  tools and targets do not intersect" (Add: tool touches the target along a whole face, live merges into one part;
  Remove: goes into the part and cuts). Reproduce through ops on a block, also with NOSHAPE_BOOL_RUST=0 (ours or the
  classification before it), fix, e2e test in crates/ops/tests/e2e.rs, clean gate, report the sha.
  State: NOT reproduced yet. Worktree bool-p0add (branch bool-p0add at origin/main 53fe6467de, empty) for the fix.
  Scratch repro (uncommitted, in worktree bool-gns's crates/ops/tests/e2e.rs: #[ignore] fn tmp_repro_on_face; run
  vibex8 `rb-main.sh bash ~/agents/bool-keep/repro.sh` from bool-gns, release, warm target; prints TMPREPRO lines, both
  Booleans). Results: block from Top/Front/Right plane, centred 80x40x20 and offset [10,5]-[50,35]x15, every one of
  the 6 faces, small circle at the face centroid (sketch frame from sketch_get "frame"): ADD and REMOVE all Ok, both
  Booleans. Whole-outline rectangle on the top face: ADD +16000 / REMOVE -16000 Ok. A profile straddling the face edge
  is split by the face's edges into regions (regions[0] was the outside part: correct "No merge scope" / "do not
  intersect", NOT the bug). Whole-outline rectangle (corners from the face's vertices) on every face/plane/offset:
  all 72 Ok, both Booleans. Next if still no repro: other end types (Up to next/face, Through all), a
  face of a part made by a Boolean (ours), face picked as the extrude entity, sketch via the app path; the errors are
  raised in model-core regen/eval.rs:1296 (all_as_before after boolean_into_with) and features/basic.rs:210.
  Lead 12-07 21:0x: no user document (never ask the user); likely an agent building geometry through the MCP; hunt
  <= 1 h after compaction, cases: (1) sketch on an offset / mate-connector plane whose offset equals the face height
  only by arithmetic (inch values, 25.4 conversions, 0.1+0.2, expressions); (2) faces of parts made by Booleans,
  patterns, Transform/Move, mirror; (3) Remove extruded AWAY from the part (does live say exactly "Selected tools and
  targets do not intersect"? check live behaviours.md), Add touching only along a face with a reversed normal;
  (4) Up to / Through all ends. Not reproduced -> report to the lead how it was tried (passed to the user). Remove tmp_repro_on_face from bool-gns after.
- THEN (lead 12-07 20:0x): speed of the C++ build + check in rust_boolean.cpp and of the OCCT sections ahead, in
  every own-Boolean call; measure across the 140-model survey (total + features moved under 2x live); clean gate;
  not op_fillet. Mac baseline DONE: bin-ops-a = c6fd18e667 (bool-gns HEAD), profiled survey (NOSHAPE_KERNEL_PROFILE)
  in ymini2 ~/noshape-host/tmp/bool-perfeat/sv-a/<model>.out (svp-mac.sh <tag>; local driver svp-a.sh). Findings:
  boolean.rust.build's timer spans check too (build itself ~0.17 s of impeller's 1.1 s; check 0.94 s, vibex8).
  Impeller checks: 92 calls, 1230 ms, 2888 result faces, 1836 an input's own unchanged ("Same") faces; inputs
  almost never our checked results (myCheckedValid) and almost never the same input twice (65 faces), so skipping
  checked inputs' Same faces (/root/bool-scratch/chk-known.diff) saves ~nothing: dropped. Probe:
  chk-probe2.diff. Next idea: whether input faces can be taken valid (OCCT-made inputs) needs a lead ruling; else
  the check's own cost (BRepCheck per face) and the sections ahead's empty pairs.
- QUEUED c1c2aa3d (c6fd18e667: free::apart's Bézier hulls made once; bit-identical). Gate clean (rc 3 knurls; replay
  4886 -> 4886, differing 85 -> 85). Mac A/B boolean.rust: Halter 473/430 -> 368/350 ms, Fillet 3 296/254 -> 244/232,
  Fillet 4 140/146 -> 129/125, Chamfer 85/77 -> 61/60.
- WHERE THE TIME GOES (Halter big fuse 304da0a8, vibex8 1 thread): ahead 246 (OCCT sections 148), round 1 + round 2
  each pairs_trial 29, face_pair 25, place 30 (round 2: vertex groups found only while splitting curves after the
  crossings; can't stop earlier), states 68 (= ray_state: 1218 NURBS rays, 14377 Newton starts 51 ms, 7551 of them on
  839 pieces x 9 starts), C++ build 85 + check 69. Mac per Halter: ahead 155, build 53 + check 45, states 43. OCCT ahead
  jobs: 15-44% of their time on pairs whose section comes back EMPTY (likely faces touching along a shared edge).
- Kit (never commit): /root/bool-scratch/tmpprof-full.diff (TMPPROF laps in boolean_in, TMPACC sub-timers
  edges_in_pair/nurbs_pair/apart/edges_trial/e_in_face/on17, TMPAHEAD per-job print in occt_ahead; env NOSHAPE_TMPPROF=1),
  imprf2.sh (vibex8 replay of agents/bool-keep/imprec = impeller's 39 recordings, laps2.py + ahead.py),
  implap-mac.sh / abimp-mac.sh (ymini2 bool-keep), featlaps.py (per feature laps from a parity run). Perf on vibex8
  can't unwind the kernel test binary (use the laps).
- Worktrees: bool-gns (c6fd18e667 queued), bool-mt (Mac, clean), bool-gate-base, bool-rec, bool-handoff. vibex8 66%
  (bool-gns-gate removed 12-07 19:5x); Mac A/B binaries removed. states timers: /root/bool-scratch/tmpprof-states.diff.
- GRAZING parked again 12-07 (DECISIONS): impeller e9fce85c, genesis 74a0cf6c / cbe9def1; kit grz-dbg-full.diff,
  grz1-6.sh, imp1-2.sh (vibex8 agents/bool-keep). LANDED 12-07: d2d86535e7 (Halter fuse), 223b7c1c9c (genesis Fillet 1).

## Parked (lead)
- Grazing sections (a section touching a face edge near-tangent; re-parked 12-07, see RESUME): genesis fillet "3"'s 1+16 cut (74a0cf6c, cbe9def1), impeller Bohrungssitz cut e9fce85c, 4fa221df (sliver pieces 0.5-1.4 um off the
  bound, tol 12 um, OCCT 2.6 s), 8bcb1d20, 674f398f; britatap Fillet 1, Halter, genesis 1+30 fuses.
- nurbs x sphere sections stay OCCT's for good (cf-surface-pattern SP3: live 131/387/258, ours with them 129/382/255).
- knifehandle Fillet 1: the trimmed round (DECISIONS cdbe49cf21), core's.
- BOOL-COAXIAL-HOLE-CUT P3 (a04711 Extrude 4: OCCT leaves Part 3 whole and non-manifold; live 9/22/15).
- Ball 9 (a) and Ex14/Ex15 of a04711 (isaac 127/129 > live's 126).
- Short section from a corner (parity56, 30 cases of one doc's pattern cuts, OCCT 250-500 ms): OCCT's stub C->P
  6-18 um; a join needs rust_boolean.cpp's edge_section to rebuild section edges by more than OCCT's curve id.
- "a piece's point on another solid's face" (shfall: hex prisms 2.4-4.8 um off each other's planes), 0599 "a cylinder
  face without curved edges", 1234 "no point inside a face piece": left to OCCT.
- TANGENT-SECTION-MARCH P2 (impeller Flansch+Gehaeuse: extrusion touching an offset B-spline face; OCCT's by design).
- BOOL-TOL4-DRAFT-VOLUME, FAN-OFFSET-SLIVER, GAMMA-2UM-ROUND-SNAP, SURFACE-PATTERN-GRAZING-SLIVERS: P3 rows in TICKETS.
- Shell by_quadrics general trimming (SHELL-HANG thin walls): after the Boolean declines.

## NEXT (lead 12-01)
The Boolean difference or decline costing real documents the most (corpus or parity56, by features blocked or OCCT
seconds lost). A decline costs only speed (OCCT gives the result): work one only if it is in a user or corpus document
and OCCT takes >= 0.5 s there, time-boxed. Survey: the decline ranking above, or the gate's replay TSVs (vibex8
~/agents/bool-gate/cache/*-replay.tsv: case, path, reason, OCCT ms) grouped by reason.

## How to run
- Worktrees (/root/projects/noshape-wt): bool-mt (the one Mac tree, synced by rb.sh to ymini2), bool-<topic> per fix,
  removed by exact path once landed. Probe diffs (never commit) in /root/bool-scratch (mt-probe-*.diff).
- Mac: `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-main.sh bash tools/<script>` from bool-mt; per-feature timing:
  NOSHAPE_PARITY_ONLY=<model> on a release ops test build prints "  <feature>: N ms, live M ms" (kh-tan.sh pattern).
  Replay a case dir with the Mac kernel binary: ~/noshape-host/bool-keep/why-mac.sh.
- Probe a corpus case: scripts vibex8 ~/agents/bool-keep/b26q*.sh, p620-fix.sh (env NOSHAPE_B26_DIR=<corpus dir>
  NOSHAPE_B26_CASE=<hash> NOSHAPE_B26_HEAD=1 NOSHAPE_B26_RES=1 cargo test --release -p noshape-kernel --test all
  bool_replay::probe_b26 -- --ignored --nocapture; prints path, decline, counts, volume, ours vs OCCT). Run through
  `NOSHAPE_RB_HOST=vibex8 tools/tiers/rb.sh bash /home/ngyekta/agents/bool-keep/<script>` (remote paths: rb.sh drops
  env prefixes, use `rb.sh env A=b bash <script>`) inside a systemd-run unit.
- Corpora: vibex8 ~/agents/bool-corpora/<corpus>/<hash>.brep + .txt (op, counts, volume, OCCT ms, path).
- Gate: /root/bool-scratch/gate-<topic>.sh (copy of gate-tan.sh: runs the tree's tools/bool/gate.sh on vibex8) as a
  systemd-run unit bool-gate-<topic> -> /root/bool-scratch/gate-<topic>.out ("GATE DONE rc N"; rc 3 = VERDICT CHECK,
  knurls not run, accepted). One gate at a time. Exceptions: tools/bool/gate-host.py REPLAY_EXCEPTIONS (case hash -> reason citing a live capture; lead
  approves). Cached TSVs compare: ssh vibex8 'cd ~/agents/bool-gate && python3 bin/gate-host.py cmpfiles <a> <b>'.
- T1s: bool_patterns:: on vibex8 (agents/bool-keep/bpat.sh; "rc 0" + "test result: ok"); Mac kernel + brep crate tests
  before land.sh when the Mac slot is free.
- Land: `git diff --stat $(git merge-base origin/main HEAD) HEAD`; `git diff --name-only origin/main HEAD | xargs touch
  -c`; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`. Never poll --status. Handoff edits land alone (docs-only,
  own worktree).
- Hosts: bool gates, replays, probes on vibex8 (replays via ~/bin/slot); builds rb.sh NOSHAPE_RB_HOST=vibex8; long runs
  as systemd-run units. Delete probe / A-B binaries after use. Agent ids only from /root/lead-scratch/roster.md.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay NOSHAPE_BOOL_CORPUS=<dir>
  bool_replay::bool_corpus_replay --ignored (prints each case's path and decline).
