# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-07 18:58 UTC.

## RESUME HERE (12-07 18:58 UTC)
- NOW (lead 12-07 17:3x): OUR BOOLEAN'S OWN SHARE of impeller-loft's fillets (Mac release boolean.rust: Halter 372-476 ms
  / 16 calls, Fillet 3 230-267 / 11, Fillet 4 118-134 / 1, Chamfer Stevenrohr 62-90 / 4). Stay in crates/brep (core told
  12-07 18:5x: boolean.rs + boolean/free.rs only; core owns op_fillet / min_distance / op_split).
- IN FLIGHT: c6fd18e667 on branch bool-gns (worktree bool-gns): free::apart's Bézier patch hulls made once (cached with
  the patches in GFace.bez, passed down bez_hulls_apart's halvings; off_face same order, cached hulls). Bit-identical
  answers. vibex8 replay (RT=4): Halter big fuse 304da0a8 apart 57.6 -> 6.8 ms; 0095c99a 8 -> 1.6; brep lib 73 ok.
  GATE RUNNING: unit bool-gate-gns2 -> /root/bool-scratch/gate-gns.out (started 18:44; NOTE gate.sh gates the BRANCH named
  like the worktree: `git checkout -B bool-gns` first). MAC A/B RUNNING: unit bool-abimp (/root/bool-scratch/abimp.sh:
  bool-mt at merge-base -> bin-ops-a, at HEAD -> bin-ops-b, impeller a,b,a,b with NOSHAPE_KERNEL_PROFILE) -> ymini2
  ~/noshape-host/tmp/bool-perfeat/abimp-{a,b}{1,2}.out; per feature: featlaps.py (below) or grep "^  <feature>: ".
  On clean gate: land from bool-gns (diff --stat, touch -c, land.sh), report with the A/B feature times.
- WHERE THE TIME GOES (Mac per feature, TMPPROF laps; vibex8 per case): Halter = 16 calls; the big fuse 304da0a8 runs
  twice (round 1 finds vertices to merge at the crossings -> boolean_with redoes it, ~60 ms Mac redone, sections kept).
  Per Halter: `ahead` 155 (OCCT sections_ahead 112 + march::own), face_pair 66-74 (edges_in_pair + nurbs_pair Rust),
  pairs_trial 67 (edges_trial: edges_in_pair done then rolled back, then done again in face_pair), states 43, place
  26-41, C++ build 53 + check 45. Fillet 3: one big call (ahead 57, face_pair 55-81, trial 20). Fillet 4 (ead99ef5):
  ahead 39-44, face_pair 33. Chamfer: ahead 30. edge_in_face is the edges_in_pair cost (projected pcurves ~1/3, the
  rest spread: past_face bisection 60 steps, beyond_face, bound). OCCT ahead jobs: 15-44% of their thread time on pairs
  whose section comes back EMPTY (BSpline x BSpline / extrusion x BSpline, likely faces touching along a shared edge,
  off_shared_edges drops it): a safe skip test would be the next big win, risky (grazing). Next candidates: memo
  free::projected across trial/real pass (exact key: f, e, path ends, t0, t1, tol); `states` sub-profile.
- Kit (never commit): /root/bool-scratch/tmpprof-full.diff (TMPPROF laps in boolean_in, TMPACC sub-timers
  edges_in_pair/nurbs_pair/apart/edges_trial/e_in_face/on17, TMPAHEAD per-job print in occt_ahead; env NOSHAPE_TMPPROF=1),
  imprf2.sh (vibex8 replay of agents/bool-keep/imprec = impeller's 39 recordings, laps2.py + ahead.py),
  implap-mac.sh / abimp-mac.sh (ymini2 bool-keep), featlaps.py (per feature laps from a parity run). Perf on vibex8
  can't unwind the kernel test binary (use the laps).
- Worktrees: bool-gns (branch bool-gns = c6fd18e667, gating), bool-mt (Mac, used by bool-abimp), bool-gate-base,
  bool-rec, bool-handoff. vibex8: ~/agents/bool-gns/target dropped 12-07 18:58 (84% -> 77%); bool-gns-gate in use by
  the gate. Mac A/B binaries bin-ops-a/-b: drop after the A/B.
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
