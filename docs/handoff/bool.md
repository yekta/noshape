# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-07 21:50 UTC.

## RESUME HERE (12-07 21:50 UTC)
- P0 extrude-on-face (lead 12-07): FIXED, QUEUED 0a9a73d0 (worktree bool-p0add), reported to the lead 21:28. Cause:
  ops feature_add given operationType REMOVE + booleanScope ran std's editing logic with the scope "specified", so
  canSetBooleanFlip skipped the flip (Remove pointed away: "Selected tools and targets do not intersect.", both
  Booleans). Fix: ops feature.rs dialog_logic leaves booleanScope out of `specified` when operationType is given too
  (the dialog picks the operation first). e2e feature_add_on_a_face_with_its_merge_scope; ops suite 540 ok (Mac).
  Scratch matrix (offset planes by arithmetic, Boolean/pattern/mirror/Move parts, Blind/Through all/Up to next) clean
  after the fix; the scratch tests were removed from bool-gns. If 0a9a73d0 fails: fix forward in bool-p0add.
- IN FLIGHT (12-07 21:50): C++ check change f3af9f1bb3 (worktree bool-gns, branch bool-chk at origin/main 77b6e00b95):
  the result check skips the inputs' faces kept as they were (kind 0 Same = the input's own TopoDS_Face): made_valid
  (any=true) checks only made faces (cheaply_valid, else BRepCheck) + shells_valid(out). Lead ruling 911878e603: OK,
  land on a gate with 0 differences; report the survey total before/after + any feature moved under 2x live.
  Gate: systemd unit bool-gate-chk -> /root/bool-scratch/gate-chk.out ("GATE DONE rc N"; rc 3 accepted).
  Mac A/B: /root/bool-scratch/svp-ab.sh 77b6e00b95 f3af9f1bb3 (bin-ops-a2 / bin-ops-b, interleaved per model by
  ymini2 ~/noshape-host/bool-keep/svp-ab-mac.sh) -> ~/noshape-host/tmp/bool-perfeat/sv-a2/, sv-b/; local log
  /root/bool-scratch/svp-ab.out ("SVPAB-DONE"). Compare boolean.rust totals per model (awk over the .out kernel
  profiles) and gaps with survey-gaps.py; then land.sh from bool-gns; delete Mac bin-ops-a, a2, b after.
  Survey baseline (sv-a, c6fd18e667): own Boolean 27.1 s; sections_ahead 5.0 s, build 4.1 s incl. check 2.9 s.
  Next after: sections ahead (impeller 1.0 s, parting-line 0.8 s, genesis 0.5 s, britatap/knifehandle 0.37 s):
  pairs reach OCCT after free::apart (free.rs:1263; bez_apart budget 20k); empty pairs are 15-44 % of ahead time.
  perf on vibex8 works for self time only (dwarf call graphs don't unwind); perfchk.sh in bool-keep.
- (lead 12-07 20:0x): speed of the C++ build + check in rust_boolean.cpp and of the OCCT sections ahead, in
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
