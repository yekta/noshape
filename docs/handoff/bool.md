# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-10 00:16 UTC.

## RESUME HERE (12-10 00:50 UTC)
- HOSTS: vibex8 GONE: bool gates/corpora on vibe2 (free -g >= 15 GB first; land queue there too). vibex9: crate tests
  + probes (`cd <wt> && NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`).
  Mac ymini: kernel/model crate tests, macOS pre-land: `NOSHAPE_RB_HOST=ymini /root/bool-scratch/rb-ymini.sh bash
  /Users/yekta/noshape-host/bool-keep/<s>` (tkall.sh = full kernel, tfix.sh). systemd units always. NEVER `~/bin/slot --help`.
- GATE RULE (lead): gate replays in slot tickets <= 90 min (one per corpus group), never one 2 h+ hold.
- STACK (branch bool-shellorder, worktree of that name): eacc78a793 (shellorder) + 352001e8e0 (x86/aarch64 FIX: in
  cylinders_on_one_frame the target among equal-area pieces (1e-9 rel) is the lowest u0, then v0, then centre; cause:
  OCCT's four 150.796447 mm2 pieces of ell_part's r6 hole wall share one surface, last bits of their areas differ by
  arch; target u pi..2pi (x86) -> unify left 6 faces). Kernel test pins the wall at 1 face (face 3, both paths):
  passes vibex9 + ymini; full kernel x86 682/682, ymini 676/676. bool-1223fix = 352001e8e0 + 68797905bb (1223fix) + 1568500574 (sector).
  Cherry-pick of 352001e8e0 alone onto origin/main CONFLICTS (cylinders_on_one_frame is 96a9c1be43's, not on main):
  it lands with the stack (lead told 00:2x).
- LEAD ORDER (00:2x): (1) done; (2) DONE 00:3x: case (b) errors (new model test
  shell_outward_without_a_boss_wall_and_the_top_next_to_it_errors_as_live); boss rule fixed: a 2-loop live wall is ONE
  wire in OCCT (seam), check is wires()==1; model tests + 1223 sweep pass (1814.31/23). (3) CAUSE: the r1.54 hole wall
  (thinner than the 2.515 wall): extended_slab toward its axis was null -> under_offset null. FIX 1568500574: that slab is
  blend_sector (solid sector). All rebuilds ok; 117 now 4273.95/39 (live 4278.14/28). NEXT on 117: live's r14.35 rim
  face reaches z 7.715 over the r4.055 tube's end; ours ends it with a 14.19 mm2 B-spline filler at (-13.44,-4.03,5.04)
  (fillers are trimmed only by REMOVED PLANES: in_front_of / run_on_past_openings, shell.cpp ~11240); tube in 12 pieces
  (live 261.756 + 18.328). Then pin the 117 e2e (still asserts old 4168.47/41) at live B; (4) the shell gates.
- 117 WIP (UNCOMMITTED in bool-1223fix shell.cpp, `git diff HEAD`): (a) in_front_of(fill, gp_Cylinder, ...) trims a
  filler at a removed CYLINDER too (no effect on 117); (b) run_on_past_curved_opening (before run_on_round in the slab
  loop): a kept cylinder piece whose removed-face edges are on curved faces at one axis end and whose kept edges are
  circles at the other gets its slab over the v box run on 4|d| past the open end. It classifies f's edges (pieces of
  split closed faces have NEW edges, not in ef); the first try on p's edges never fired. Latest run: still no
  "slabs: run on past a round opening" line, 117 still 4273.95/39 -> check why it bails for the r1.54 hole (kept
  bottom edge at x 6.35 is it a circle at v0/v1? the mouth edge's faces in ef?). Probe: t117e-x9.sh (vibex9 bool-keep),
  out /root/bool-scratch/t117f.out.
- SEED 897 (live2 00:5x, live/bool/sweep-117-897-1209/index.md): Extrude 1-4 equal; Shell 1 live 45640.2075/18 (6 cyl,
  12 pl), ours 45673.4533/33. Live Mirror PART defaults to NEW (two bodies); ours merges (78928.27): reported to lead
  (not bool's). Shell 2 live 66771.2905 total, mirror body 21131.0830/25. Fillet + Extrude 5 ERROR in live.
- SHELLORDER GATE FAILED (eacc78a793, gate-shellorder.out): shells 17488d26 (ours 23 vs OCCT 27 faces), a237eca5 (32 vs
  34), abf39e20 (ours > 30 s). Bisect: e9ebc846f6 + 96a9c1be43 move 117 and 897 (both Booleans). Re-gate (<= 90 min
  tickets) after 117.
- 117 TARGET = live variant B (lead 00:1x; Extrude 3 direction is NOT a bug: variant A was REST-built): Shell OK
  4278.1381 mm3, 28 faces (8 cyl, 20 plane); removed = rim cyl r14.35 (3 loops) + top z 9.7 (both open). Live face list
  live/bool/sweep-117-897-1209/faces-117B.txt ("A" rows = after Shell). OURS (shellorder, both paths) 4280.04/34:
  extra = two 22.5-degree sloped planes (normal 0,.383,+-.924; 12.7 + 29.6 mm2 near x 0, y -3.7), a B-spline 14.2 mm2
  at (-13.4,-4.0,5.0), a 0.23 mm2 plane at x -8.79, the r4.055 tube in 4 pieces (227 mm2) vs live's 2 (261.756 +
  18.328); y -2.985 plane 182.1 vs live 168.98. CAUSE (NOSHAPE_SHELL_DEBUG): slabs path; "concave filler on the
  offsets: failed" (3 of 7) and "a corner on the offsets: failed" (2 of 6): their polygon approximations stay as tools
  (shell.cpp ~11290 within_offsets(sweep_section(...)) and ~11520). NEXT: why within_offsets fails for those
  (the r1.54 hole's offset tube meets the block's inner walls). Probe tree bool-shellorder-gate (detached 352001e8e0,
  TMPF face print in e2e.rs 117 test; scripts t117-x9.sh, t117d-x9.sh -> /root/bool-scratch/t117*.out).
- 897: live2 still running it (429s). Pin when it comes (live over OCCT).
- RULE (DECISIONS 121129a82c): a removed wall is kept whole only when it is a boss wall: 2 loops, convex full turn,
  not adjacent to another removed face; all removed faces boss walls -> "Could not shell part with selections." In
  fbdb3c86f9 (detail.rs `boss` + `next_to`); features_c shell_keeps_a_boss_wall_whole_as_live now uses the block
  side (not adjacent), as live 1223 (c). Checked vs captures (live/bool/shell-1223-1209/index.md): (c) side y -5.88
  not adjacent -> kept (live 1814.3143/23); (d)/(e) alone -> error; (f)/(g) don't remove the wall; (b) boss + adjacent
  top z 7.44 -> both removed -> live ERROR: CHECK ours still errors (untested). NOT YET RUN after the rule change:
  model features_c test, ops sweep_seed_1223_second_shell_hollows_the_part, 117 e2e (expect 4280.04/34, not 5658).
- PAR gate (8408acc9c5) waits for shellorder. SEED 30 QUEUED 99490d08 (remove bool-s30 + vibex9 agents/bool-s30 once
  landed). Remove worktree bool-1223 (probes) once 1223fix lands.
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
