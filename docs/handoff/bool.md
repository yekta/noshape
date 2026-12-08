# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-08 20:38 UTC.

## RESUME HERE (12-08 20:38 UTC)
- LANDED: 195, 1984 (worktrees removed); 117 5072e538 still queued (remove bool-117 + bool-117-gate once landed).
- SEED 897: QUEUED f005845f (20:15; gate clean). Reported.
- SEED 1009 GATING: unit bool-gate-1009 started 20:13 (GATE_REF=87d45dba9e, out /root/bool-scratch/gate-1009.out).
  When GATE DONE rc 3 + clean: land.sh from bool-1009, report.
- SPLIT NAMES: COMMITTED 7fca4b9da6 on branch bool-split in bool-mt (Mac tree), NOT to land until live answers.
  The vertex rule FAILED on our order (our block lists (0,0) first: origin piece came out Part 1; told lead 19:3x).
  Rule implemented instead: split.rs first_kept_face_order + sides_round_the_profile: an Extrude's faces = first side,
  start cap, end cap, other sides ROUND THE PROFILE LOOP CCW about the extrude direction from the first side (not the
  sketch's entity order: our rectangle stores bottom, top, left, right); Part 1 = piece alone keeping the earliest.
  Used in eval.rs boolean_into (pieces reordered before ids/names) and in split.rs's names. e2e
  a_block_cut_apart_lists_its_pieces_as_live = live cases 1, 2, 3, 6, 7 on both paths: PASS (Mac).
  REQUESTS "bool 12-08 19:23" filed with predictions (A cylinder split by Top+5: z 0-5 slice Part 1; B L drawn from
  (0,60)->(0,0) slotted x 18-22: leg Part 1; C block drawn (100,40)->(0,0) split by a sketch face at x 60: x 0-60
  Part 1; D split of a split: Part 1 x 64-100, Part 2 x 0-30, Part 3 x 34-60). Probe /root/bool-scratch/tsplitp.rs
  (append, run, never commit): ours = A, B, C as predicted; D ours lists the new x 34-60 piece right after its parent
  (Part 2 = x 34-60, Part 3 = x 0-30: renumber_default_names by list order; insert at ti + k): asked live which.
  When answered: all match -> full gate (model-core change, piece order moves ids) then land; else report misses.
  Note: Remove Through all from Top with neither direction flag said "do not intersect"? (only symmetric worked in
  the test: check whether a one-direction Through all Remove from the block's bottom plane is a bug.)
- SEED 345 FIXED: 3cec7831bd on branch bool-345 (worktree /root/projects/noshape-wt/bool-345, from origin/main; also
  728535e604 on bool-mt over the split commit). merge_cylinder_groups: loops that don't go round the axis become the
  merged face's holes; when the one seam pair crosses a hole and both ends are whole circles, both circles are made
  again (remake lambda, swaps list) from the middle of the widest angle no hole reaches. e2e
  rod_mirrored_onto_itself_is_one_face_on_both_booleans PASSES (Mac). GATE QUEUED: unit bool-gate-345 waits for
  gate-1009.out's GATE DONE, then gates GATE_REF=3cec7831bd (out /root/bool-scratch/gate-345.out). Clean -> land.sh
  from bool-345, report.
- 1703 RESOLVED for ours: the sweep's feature_add runs std extrudeEditLogic, which FLIPS Extrude 3 (oppositeDirection
  true, not in the call params); live2 built over REST (no edit logic). Unflipped, ours = live exactly (Extrude 3
  3240.914; pattern 3129.558949, 13 faces). OCCT path wrong: 3077.17 / 14 faces (instance removes Extrude 3's whole
  volume again; its up-to trim). Probes: /root/bool-scratch/t1703-probes.diff (tmp1703b: pin x opp x rust; tmp1703r
  replay fails: ids random). NEXT: check 2100/714/2464/1952/2441 for the same edit-logic flip (sseed traces: an
  extrude without oppositeDirection in params, on a plane, Remove/Intersect) before fixing; then OCCT path up-to.
  20:55: 2100 / 714 / 2464 diverge the same way (feature pattern/mirror step; OCCT path removes more, +1 face).
  OCCT PATH BUG LOCATED: drawn-over Up to next cut = 3129.56 on BOTH paths; only the pattern (no Reapply ->
  geometric_feature_pattern -> faces_tool / apply_tools / overhang_growth, pattern.rs ~904-1232, ~1518 "reaching
  past it") gives 3077.17 on OCCT = 2 x 163.74 removals. Per-instance eval (instance_body) is NOT used here. Next:
  TMP eprint in apply_tools/overhang_growth (tool volume + centroid per path; probes diff has tmp1703b with
  set_rust_boolean loop; Mac script bool-keep/t1703t-mac.sh sets TMP1703=1).
  21:00 ROOT CAUSE: a feature pattern of a Remove (no Reapply) cuts with copies of the seed's faces via apply_tools
  -> boolean_into_with Cut, Glue::InsideChecked (glue 4). OCCT's glued cut by a copy that POKES OUT of the part (the
  seed's wall patch moved 3.5 mm outward: its corners 12.9 mm from the axis, r 10.38) removes the copy's whole volume
  (163.74) and so PASSES cut_volumes_add_up (boolean.cpp ~7198; check at ~12026, whose comment wrongly says tools
  reaching out fail it). FIX PLAN: in the glue == 4 recheck at ~12026 also require every tool vertex IN/ON an arg
  (BRepClass3d_SolidClassifier, Perform(p, max(vertex tol, Confusion)); helper next to cut_volumes_add_up), else the
  plain cut runs. Watch speed (face patterns x1000 / knurls: classifier per vertex); the gate's speed lines tell.
  Test: e2e from tmp1703b (pattern after Extrude 3 unflipped, both paths = 3129.5589 / 13 faces, live's value).
  Then re-run sseed 2100 714 2464 (and 1952 2441 have no trace) on both paths.
- DONE, no action: 2304 (face order); 2274/2991 (OCCT path keeps the chunk; ours right); 1473 (live = ours).
- SEED 18: OURS TODO: fillet 1/8 in of the arc + x 20.735 edge on the flipped state: live 2529.4044 (= OCCT 2529.42),
  ours 2524.196 (same picked edges).
- ORDER: 1009 land, 345 gate+land, (on live's answer) split names, 1703 class check (above), seed 18 fillet.
- SWEEP order after these: shell (44 seeds), large fillet/chamfer (942, 1073, 853, 575). compare
  ~/tmp/bool/sw1208/compare.txt; traces ~/tmp/bool/sseed/<seed>-{1,0}.{jsonl,txt} (sseed-mac.sh <seeds> on the Mac).
- Mac: bool-mt = branch bool-split (7fca4b9da6) + uncommitted 345 work; its target was pruned once mid-build (mac-prune), rerun.
- TRIAL 0..300 REST (Mac trial-{ours,occt}.jsonl, copy ~/tmp/bool): fillet 18/79, chamfer 30, picks 196 = FACE ORDER
  only (same geometry/picks; OCCT's fillet ends a two-edge corner by face order: seed 18 standalone 2480 vs 2506 mm3,
  harness vibex8 ~/agents/bool-keep/usd/fil <brep> <r> <edges>; dumps ~/tmp/bool/s18). Live asked (REQUESTS bool
  12-08 13:00). DECIDED (a), DECISIONS ecc3f0feef: face-order class = known sweep noise, filed per seed, live's
  capture decides; no input sort (b' broke 8 blend/model tests that match live). bool-order branch dropped. 215 (ours Ok, OCCT Error) fine; 15 = 3e-6 relative noise on 1.6e6 mm3 parts.
- NEXT after the gates: full generator sweep on vibex8; then the rerun classes below.
- RULES: never kill computed pids; no glob rm in shared dirs; Mac writes only in ~/noshape-host; scripts run via
  rb.sh on the Mac live on the Mac (noshape-host/bool-keep); bool-mt = the one Mac tree (TMP probes never committed; saved diffs /root/bool-scratch/mt-probe-*.diff). Mac runs: systemd-run unit -> `NOSHAPE_RB_HOST=ymini2
  /root/bool-scratch/rb-main.sh bash /Users/yekta/noshape-host/bool-keep/<script>` from bool-mt.
- GENERATOR: 5d6a4b2346 + 2214002072 had NOT landed; rebased onto main and QUEUED 86d4edb1 (11:0x, bool-sweep; its
  TMP replay diff saved /root/bool-scratch/sweep-tmp-replay.diff). Mac trial seeds 0..300 (new generator): 8 differ
  (~/tmp/bool/s300/compare.txt): fillet volume 18/79, chamfer 30, fillet status 215 (ours Ok, OCCT Error), diverged
  picks 15/196, SHELL 117 (volume 4153.3 ours vs 4168.5, ours 61 faces vs 41; ours decline "a piece's point near its
  face's boundary") and SHELL 195. Full sweep on vibex8 when the gates are done (gentrial-mac.sh shape, or the old
  sweep-run.sh with the new binary).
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
