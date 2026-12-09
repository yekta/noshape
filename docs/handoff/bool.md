# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-09 23:45 UTC.

## RESUME HERE (12-09 23:45 UTC)
- HOSTS: vibex8 GONE: bool gates/corpora on vibe2 (free -g >= 15 GB first; land queue there too). vibex9: crate tests
  + probes (`cd <wt> && NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`).
  Mac ymini (lead 23:3x: its slot is ours for kernel/model crate tests, macOS pre-land): main's rb.sh knows ymini,
  /root/bool-scratch/rb-ymini.sh (copy of main's tools/tiers/rb.sh); scripts in ymini ~/noshape-host/bool-keep
  (/Users/yekta/noshape-host/bool-keep/t1223mac.sh). systemd units always. NEVER `~/bin/slot --help`.
- GATE RULE (lead 23:2x): gate replays in slot tickets <= 90 min (one per corpus group), never one 2 h+ hold.
- SHELLORDER GATE FAILED (eacc78a793, 22:22, /root/bool-scratch/gate-shellorder.out): 3 shells newly differ ours vs
  OCCT (17488d26: ours 23 faces vs OCCT 27; a237eca5: 32 vs 34; abf39e20: ours "took too long" 30 s, OCCT 19 s, base
  23 s on a loaded host) + crate tests. BISECT (bisect-so.out, worktree bool-shellorder-gate on vibex9):
  e9ebc846f6 moves seed 117's e2e (shell_of_a_disc_with_a_boss_and_a_block_fills_its_corners_on_both_booleans) 4168.47/41
  -> 4278.63/44 (both Booleans); 96a9c1be43 (cylinders_on_one_frame) moves 117 -> 4280.04/34, seed 897's e2e
  (block_added_to_a_mirrored_shelled_disc_unifies_on_both_booleans) 79537.46 -> 79573.89 (both), and kernel
  shell::a_shell_by_slabs_has_the_same_faces_with_our_booleans_as_with_occts: face 3 ours 21 faces vs OCCT 26 on x86
  (passes on ymini aarch64). LEAD (23:4x): live decides 117/897's pins (REQUESTS "bool 12-09 23:40", front of live2's
  queue, files live/bool/sweep-117-897-1209/); the x86/aarch64 split must be fixed first (not landable otherwise).
- 21-vs-26 PROBE (bool-shellorder-gate = eacc78a793 + TMP_CYL prints in cylinders_on_one_frame and after unify; TMPFACE
  in the kernel test; script vibex9 agents/bool-keep/tcyl-x9.sh): ell_part face 3, OCCT path: the r6 hole wall's 6
  pieces (all on one frame after the move, u pi..3pi) STAY 6 faces after UnifySameDomain; ours merges them into 1. Next:
  why unify won't merge OCCT's pieces (suspect: OCCT's split pieces share one Geom_Surface handle, so moving one face's
  pcurves / a turn shift breaks its neighbours' shared edges; or tie-broken "largest" target by float area noise
  (four pieces of 150.796447 mm2, `o.area > to->area` strict) picking different frames on x86 vs aarch64). Make the
  target choice deterministic (area within 1e-9 rel, then lowest u/v) and give moved faces their own surface copies.
- 1223 SHELL 2 FIXED in worktree bool-1223fix (UNCOMMITTED, on eacc78a793): (1) shell.cpp narrow_new_vertices (by_slabs
  end, before the validity check): vertices of the result the part doesn't share get the tolerance their edges need
  (ShapeAnalysis_Edge::CheckVertexTolerance 3D + per face) when theirs is > 10x that. Root cause: Shell 1's fuse
  merged a vertex at 0.38 mm; after the common all its edges end exactly on it, but the tolerance stayed and Shell 2's
  slab fuse failed. (2) "TMP blind" as a real fix (blind_hole_floor_too_thin only for a hole sharing an edge with a
  removed face). (3) model-core detail.rs closed_boss_wall + shell(): Inside, every removed face a convex cylinder all
  round -> "Could not shell part with selections." + error part (no field marked: live sh124-cyl-side); with another
  face removed those walls are dropped from the removed list (DECISIONS 12-09). Tests: features_c
  shell_keeps_a_boss_wall_whole_as_live; ops sweep_seed_1223_second_shell_hollows_the_part now live's 1814.3143 +- 0.05
  and 23 faces (ours 1814.307/23). ymini: kernel 676 + model 794 pass. CAUTION: the boss-wall rule moves seed 117 to
  5658.31/37 (its disc rim is a removed closed cylinder?): wait for live's 117 answer before committing. Commit
  message when ready: "bool: Shell 2 of seed 1223 as live: a merged vertex's tolerance narrowed, a boss's whole wall
  kept". Remove worktree bool-1223 (probes only; ubis dumps in vibex9 ~/agents/bool-keep/ubis) once 1223fix lands.
- PAR gate (8408acc9c5) waits for shellorder. SEED 30 QUEUED 99490d08 (remove bool-s30 + vibex9 agents/bool-s30 once
  landed).
- Mac bool-mt: at a75812f53f (TMP tools probe) + the uncommitted ubis probe; old WIP 4bc278805d (TMP).
- PARITY DIFFS (lead 16:0x, after 1223), core's run /root/core-scratch/pall-base.cmp: fan-blade Boolean 2 (56/139/84
  vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0 mm3),
  cf-surface-pattern Surface Pattern 3 (129/386/259 vs 131/387/258), curve-pattern Curve pattern 1 (0.016 mm3), rocker
  matched there. Worktree bool-pdiff (origin/main a4a2518d4b); probe unit bool-pdiff (vibex9 agents/bool-keep/
  pdiff.sh <docs>, NOSHAPE_PARITY_ONLY) -> /root/bool-scratch/pdiff.out.
- QUEUED (lead reports; never poll): P0 front bcfbca3b (bool-p0front), split names 002d696b (bool-splitg), retry v3
  60d465a3 (bool-retry). Remove those worktrees by exact name once landed.
- TMP commits (never land): 4f0648b5e5, c34815a1eb, fb99700807, 81b119dfd7, 9ede5db9d9, 4bc278805d.
- J (feature_add runs the dialog's steps in order, P2 REMOVE-GIVEN-DIRECTION-SCOPE): after the P0 stack lands.
- 1703 CLASS FIX QUEUED 32cf9f42 (glued cut: tool vertices + 4 points per edge IN/ON an arg).
- SPLIT NAMES (QUEUED e0a10a62): live's id-order rule (lead yes): pieces of a part cut apart listed after the
  untouched parts; a user name passes to every piece (ctx name + part_source); a hole keeps the part's place. e2e
  a_part_cut_apart_follows_the_parts_left_alone_as_live (live D/E/F) + a_block_cut_apart_lists_its_pieces_as_live PASS.
- SEED 897: QUEUED f005845f (20:15). LANDED: 195, 1984; 117 5072e538 queued (rm bool-117 + bool-117-gate once landed).
- SEED 345 (QUEUED f248d02e) (merge_cylinder_groups: loops not round the axis = holes; seam pair moved to the
  widest hole-free angle; e2e rod_mirrored_onto_itself_is_one_face_on_both_booleans PASS).
- 1703 note: the sweep's feature_add runs std extrudeEditLogic, which FLIPS a Remove with no oppositeDirection (same
  as the P0); live2's REST captures don't. Unflipped, ours = live.
- DONE, no action: 2304 (face order); 2274/2991 (OCCT path keeps the chunk; ours right); 1473 (live = ours).
- ORDER: waiters + gates above; then J (feature_add runs the dialog's steps in order; after the P0 stack lands, it touches feature.rs), shell sweep.
- SWEEP order after these: shell (44 seeds), large fillet/chamfer (942, 1073, 853, 575). compare
  ~/tmp/bool/sw1208/compare.txt; traces ~/tmp/bool/sseed/<seed>-{1,0}.{jsonl,txt} (sseed-mac.sh <seeds> on the Mac).
- Mac: bool-mt (the one Mac tree) switches branches: bool-1703-mt (711ff50a29), bool-split2 (a898135f6e); probes as diffs in /root/bool-scratch (mt-probe-tfront.diff).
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
