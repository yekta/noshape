# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-08 09:13 UTC.

## RESUME HERE (12-08 11:13 UTC; moved to the Ubeyd account, lead 11:1x)
- RULES: never kill computed pids; no glob rm in shared dirs; Mac writes only in ~/noshape-host; scripts run via
  rb.sh on the Mac live on the Mac (noshape-host/bool-keep); bool-mt = the one Mac tree (NOW detached 86d4edb1cf + TMP
  probe edits in bool_replay.rs + TMP seed-195 test at the end of ops e2e.rs: never commit; its earlier TMP diffs in
  /root/bool-scratch/mt-probe-1984.diff). Mac runs: systemd-run unit -> `NOSHAPE_RB_HOST=ymini2
  /root/bool-scratch/rb-main.sh bash /Users/yekta/noshape-host/bool-keep/<script>` from bool-mt.
- 0041 (lead-approved, DECISIONS 1f464f8aff): COMMITTED a326074ce6 in worktree bool-p41 (patch
  patches/occt/0041-brepcheck-periodic-edge-range.patch + ops e2e rectangle_added_through_a_hole_keeps_the_part_valid_
  on_both_booleans; body says the user-visible effect: feature Ok, part check invalid on our path). Stock T1 confirmed
  rust=true invalid (valid false). LIBS STAGED (not installed), all RC 0:
    vibex8 ~/tmp/bool/p41/libTKTopAlgo.a sha256 671034199049b63fffabce11201b03db9d07150f4339f8368dc1e44d0e75b5c2
    vibex9 ~/tmp/bool/p41/libTKTopAlgo.a sha256 629126f36c522b0092f11207ade2ac77d1ca1e5d84d80472793c01be17c0bf89
    Mac ~/noshape-host/bool-keep/p41/libTKTopAlgo.a sha256 520520518470a18842cceb3f241953892e146a0b15021929a175a7d7f4f5a77e
  (full installs ~/agents/bool-keep/occt0041 on vibex8/vibex9, noshape-host/bool-keep/occt0041 on the Mac; host ~/tmp
  is pruned after 6-12 h: re-copy lib/libTKTopAlgo.a from those installs if gone). Mac with occt0041 (bool-mt at
  a326074ce6): brep 73 ok, kernel 674 ok, the 552 test ok (/root/bool-scratch/p41-tests-mac.out).
  GATE RUNNING: unit bool-gate-p41 (/root/bool-scratch/gate-p41-run.sh, GATE_REF=a326074ce6, copy of
  bool-p41/tools/bool/gate-p41.sh = gate.sh + branch side OCCT_ROOT=occt0041; UNTRACKED, never commit). Out
  /root/bool-scratch/gate-p41.out (started 09:51, built 10:43, both sides cache miss). NEXT: read its VERDICT; list
  model-suite "changed/better" lines where an "invalid solid" disappears (= check verdicts invalid -> valid, the
  lead's condition 1); send the lead the 3 staged paths + sha256s + gate verdict + that list; land.sh from bool-p41
  ONLY when the lead says the libs are installed.
- SEED 1984 FIXED, COMMITTED a3322c9cff in worktree bool-1984 (eval.rs unchanged(): the box test allows the shapes'
  max edge tolerance: our Boolean returned a missed part at 1e-7 tolerance where it had 7.8e-7, its box 0.7 um smaller
  read as changed -> Remove said Ok, live/OCCT Info). Test ops e2e remove_beside_an_intersected_cylinder_misses_on_
  both_booleans (a replica of the seed's chamfer + fillets + Intersect; fails on our path before the fix). Mac:
  test ok, model-core --lib 154 ok, model 790 ok. NEXT: gate by sha on vibex8 after 0041's gate (one at a time:
  copy gate.sh like gate-chk.sh, GATE_REF=a3322c9cff), then land.sh from bool-1984.
- GENERATOR: 5d6a4b2346 + 2214002072 had NOT landed; rebased onto main and QUEUED 86d4edb1 (11:0x, bool-sweep; its
  TMP replay diff saved /root/bool-scratch/sweep-tmp-replay.diff). Mac trial seeds 0..300 (new generator): 8 differ
  (~/tmp/bool/s300/compare.txt): fillet volume 18/79, chamfer 30, fillet status 215 (ours Ok, OCCT Error), diverged
  picks 15/196, SHELL 117 (volume 4153.3 ours vs 4168.5, ours 61 faces vs 41; ours decline "a piece's point near its
  face's boundary") and SHELL 195. Full sweep on vibex8 when the gates are done (gentrial-mac.sh shape, or the old
  sweep-run.sh with the new binary).
- SEED 195 (NOW, ours): Hollow Shell (0.119 in) of a moved copy of a rounded disc + block: ours 33 faces / 73 edges
  (edge tolerance 0.01 mm) vs OCCT 20 / 33, same volume 27601.014. Shell = shell.cpp slab path: quick_boolean fuse of
  19 slabs (direct_rust_slab_union), common with the solid (direct_rust), then ShapeUpgrade_UnifySameDomain(1e-7 lin,
  1e-10 rad) at shell.cpp ~11640: on our pieces it leaves splits. Repro: TMP test hollow_shell_of_a_copied_rounded_
  disc_merges_its_faces_on_both_booleans at the end of bool-mt's ops e2e.rs (Mac script t195-mac.sh; unit
  bool-t195b-mac printed each face as "TMPF <rust> {json}" into /root/bool-scratch/t195-mac.out: compare which faces
  stay split on rust=true). Recordings Mac noshape-host/bool-keep/rec-195-{ours,occt} (common b43bf82b vs a08de574;
  the probe's replay of b43bf82b gave 40457 mm3, not the recorded 27601: check the probe before trusting it).
  Likely fix: our pieces of one surface carry tolerances/surfaces USD's 1e-7 refuses; try the kernel's own unify
  there, or our Boolean's same-surface pieces sharing one surface. Then a test (move the TMP one to a bool-195 branch).
- RERUN CLASSES (on 2276's fix, ~/tmp/bool/rerun/compare.txt): 1473 + 824: the Up-to-next TOOL differs by path
  (extrude.rs next_parts = compound of all parts incl. a pattern's overlapping instances; op_prism_until splits a long
  prism by them, results depend on the parts' face order): 1473 asked live (REQUESTS "bool 12-08 10:5x"); wait for it.
  2119: same tool both paths, ours unifies two pieces of one cylinder (r 11.21) that OCCT's result leaves apart: ours
  looks right (7 faces vs 8): an OCCT-path unify miss, low priority. 2804/462: OCCT path calls a no-op changed
  (fallback only). Rest: fillet/chamfer class 1, mirror 1591/2124/2827/1002, 12 topology.
- ORDER (lead): real Boolean differences first (a test each, Mac brep+kernel tests before land.sh, gate by sha);
  then status flips; then attribute (1) fillet/chamfer topology.
- (4) RULING (lead 12-08, DECISIONS e8c30ed07f): split pieces named by ONE kernel-independent rule, live's. Capture
  filed REQUESTS line 9199 (bool 12-08 04:50). Until it lands: reproduce the OCCT path's piece order with a geometric
  key applied to our Boolean's pieces (eval.rs ~1556: piece 0 keeps the target's id); switch to live's on capture.
- QUEUED 5c3bee8d = bc28aca0a2 (OCCT asked ahead for no same-surface sections): gate clean (85 -> 85 +0 -0, shells
  8 = 8, crate tests pass, knurls not run), Mac brep+kernel pass. vibex8 ~/agents/bool-gns-gate removed; disk 79 %.
- LANDED 12-08: 5fe347281c (check skips kept input faces; survey own Boolean 23.5 -> 22.8 s, check 2.8 -> 1.9 s, no
  feature under 2x live) and b8c5abe7fc (P0 extrude Remove + merge scope; e2e feature_add_on_a_face_with_its_merge_scope).
  5fe347281c's first gate had tested a stale branch (gate.sh resolves its arg as a ref: ALWAYS GATE_REF=<sha> with
  /root/bool-scratch/gate-chk.sh, check the first line); its real gate (bool-gate-chk2, 02:31) was clean: replay
  4886 -> 4886, differing 85 -> 85, suites equal.
- Sections ahead findings (probes: /root/bool-scratch/ahead-probe2.diff = TMPAHEAD/TMPSTAGE/TMPPAIR; ahead-cpp.diff):
  all job time is IntTools_FaceFace::Perform; empty sections 27 % of it (1.6 s found nothing, 1.1 s only along shared
  edges); sharing an edge predicts nothing (134 such pairs non-empty, 134 empty); the rest is spread over ~10 pair
  kinds, none > 160 ms. Converting offset faces to B-splines (ShapeCustom) hangs: dropped. No feature over 2x live
  gets under it from the ahead alone (their excess is mostly the fillet's own work, core's). Impeller Boolean
  Flansch+Gehaeuse (200 vs live 96) is one OCCT section, offset vs extrusion, 230 ms on vibex8.
- A/B on vibex8: agents/bool-keep/kab-build.sh <tag> (via rb-main.sh from the worktree) and kab-run.sh <rounds>.
  Mac ymini2 unreachable since 12-07 22:25. Survey driver (Mac): svp-ab.sh <a> <b>; gaps: survey-gaps.py.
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
- Worktrees: bool-sweep (generator, uncommitted), bool-gns (bc28aca0a2 queued), bool-mt (Mac copy, at bc28aca0a2), bool-gate-base, bool-rec, bool-handoff. vibex8 79%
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
