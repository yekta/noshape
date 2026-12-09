# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-08 21:43 UTC.

## RESUME HERE (12-09 07:2x UTC)
- HOSTS: vibex8 DOWN since ~05:40 (user knows). Lead 06:5x: the Shell gate WAITS for vibex8 (the gate's corpora
  ~/agents/bool-corpora exist only there; no partial gate on vibex9). Tests via rb.sh on vibex9, heavy runs ~/bin/slot.
- WAITERS / GATES (systemd, local; `systemctl is-active <unit>` + the .out; never land.sh --status):
  - bool-land-p0c (/root/bool-scratch/land-p0.sh, out land-p0.out): waits for core's subject "a Remove missing by its
    direction names oppositeDirection" on main (core 2a6ea8c3), then `git rebase --onto origin/main a6174d40` in
    bool-p0front, expects 3 commits (528100d7c3 Front Remove `hint` e2e + TICKETS; eb43a1bd58 Union of parts apart
    INFO + hint; 06efe8c848 gate.sh target keeper), land.sh. TODO: QUEUED sha to lead. REBASE FAILED / STACK NOT 3:
    by hand (e2e.rs append conflicts so far: keep both tests), land.sh, report.
  - bool-gate-shellorder (/root/bool-scratch/gate-chain3.sh, out gate-shellorder.out): waits for vibex8 up and no
    ~/.slot-quiet, then gates e9ebc846f6 (worktree bool-shellorder). Clean (GATE DONE rc 3) -> land.sh from
    bool-shellorder (e2e/tests conflicts by hand), QUEUED sha to lead.
- QUEUED this session: 1703 32cf9f42 (05:3x, hand rebase of e2e.rs), 345 f248d02e, split names e0a10a62.
- SHELL FACE ORDER DONE (e9ebc846f6, gate pending): not face order: the two inputs' cylinders have different seams, and
  one order's split half is invalid; by_slabs' piece fix tested validity AFTER slab(), whose simple offset widens the
  piece's edges' tolerances, so it passed as valid and lost its wall. Validity now taken before. 599 ours 10632.785 /
  occt 10633.034; 1930 both 18249.665 (OCCT order had lost the wall: 14091.8). T1 kernel shell:: 40 pass (vibex9);
  test shell.rs a_closed_faces_invalid_half_keeps_its_wall_in_either_face_order, fixtures data/shell/seed*-input.brep.
  RERUN 12-09 08:0x on e9ebc846f6 (Mac sseed-mac.sh, out ~/tmp/bool/sseed3): 1791 FIXED (all steps = OCCT). 2732: same
  volume, ours 27/70/45 vs 15/35/22 after the shell (kernel Shell on either dumped input gives 15 faces, so the extra
  faces come from elsewhere in the rust-mode regen: not looked at yet). 1223: 2nd shell (0.847 mm, faces 0,22) ours
  Error, OCCT 1491.504. Dumps (NOSHAPE_DUMP_OPS, sdump-mac.sh) ~/tmp/bool/sdump/<seed>-<rust>/shell-<n>.brep.
  1223 CAUSE 1: the 1st shell (1.5 mm) on ours' face order: Shell's slab fuse (ours declines "a piece's point near its
  face's boundary", OCCT's fuse) widens a vertex to 0.384 mm (tools 1e-5); the part keeps it. FIX uncommitted in
  bool-shellorder (diff /root/bool-scratch/shell-fuse-tol.diff): after the fuse, where the union's widest vertex >
  10x the slabs' and it shares nothing with the part, BRepLib::UpdateTolerances(union_) -> 1e-5, result valid, same
  volume. Needs a test (fixture = sdump/1223-1/shell-1.brep, face 3, 1.5 mm; no vertex-tolerance API: maybe check via
  the 2nd shell once CAUSE 2 is fixed).
  CAUSE 2 (open): the 2nd shell fails with Rust on or off: quick_boolean's OCCT fuse of the 64 slab tools returns an
  EMPTY shape, warning BOPAlgo_AlertBadPositioning (TMP_QB_DIR dump). The same tools dumped AT the fuse call
  (TMP_FUSE_DIR, Mac bool-keep/tools1223c) fuse to 1516.7 via kernel boolean() (op_boolean_built), plain or scaled.
  Ruled out in Shell: tool copies, BRep round trip (at tools and at the fuse call), NOSHAPE_BOOL_NO_SCALE,
  SetNonDestructive, skipping the tools' UpdateTolerances, our Boolean (off); TMP_GROUP (group_disjoint) gives
  SelfInterferingShape instead. So op_boolean_built must succeed through a RETRY: unit bool-fuse5 (in flight) prints
  last_boolean_path() for that fuse -> /root/bool-scratch/fuse5.out. Then give Shell's slab fuse the same fallback
  (or call op_boolean's path) when OCCT returns empty / a union below its largest tool.
  Probe tree bool-mt: detached e9ebc846f6 + /root/bool-scratch/mt-probe-1223.diff (TMP_SH/TMP_FUSE tests in
  kernel tests/shell.rs; TMP_* hooks in shell.cpp, rust_boolean.cpp TMP_ND/TMP_QB_DIR, boolean.cpp group_disjoint
  made non-static, brep TMPNEAR). Mac scripts bool-keep/tmp*.sh; specs /root/bool-scratch/sh1223?.spec (f = 2nd shell
  on the fixed 1st shell's result, Mac bool-keep/shchain). Run Mac probes as systemd units (a foreground one was
  killed, 137). bool-mt's #4 probes: /root/bool-scratch/mt-probe-p4.diff (on bool-par's base).
  Then re-arm bool-gate-shellorder with the new top sha (bool-gate-par chains after it).
- #3 CLOSED (lead 07:xx, option b): the 3 docs' late declines are one class, the round touching the body
  tangentially; our decline is right and stays (no partial-on-face path). Numbers + causes in TICKETS
  ROUND-DIRECT-MERGE (core), which is the fix. Recorded cases on vibex9 ~/agents/bool-keep/{khc,c-pipe,c-brita};
  probe vibex9 ~/agents/bool-keep/rec.sh <doc> <tag> (records once, then tmp_decline_probe), bool-mt TMP probes
  (TMP_NM: TMPF face uv segs, TMPO on_free_surface, TMPG get_sedge, TMPS pair samples, TMPP unsettled on-face piece)
  uncommitted, never land them.
- NOW: #4 SPEED (lead 12-09: go; full gate when vibex8 is back; report ms per doc vs live when each lands).
  Findings sent to lead: Surface Pattern 3's ~500 ms outside the kernel is FeatureScript (TICKETS SURFACE-PATTERN-FS-TIME,
  afe399fdee, core, lead routes). Boolean costs are diffuse; blend's fillets dominate impeller's gaps.
  bool-par = (1) 934883fc1c PAR FIX (par_map -> par_map_each for of_face pieces, crossings, classify; same results)
  + (2) 8408acc9c5 SPHERE PRUNE (free::apart off_ball + patches_off + test b_spline_strip_off_a_ball; surface-pattern
  OCCT-ahead pairs 989 -> 815, same ok/declined in all 6 docs). Tests: brep lib 74 (vibex9 + Mac), kernel 674 (Mac), 0
  warnings. Mac A/B (par off/on, median of 3, ms): impeller 1627->1570, surface-pattern 1071->1045 (SP3 cut 487->456),
  parting-line 682->640, curve-pattern 169->168, loft-paths 145->142, hunting-knife 178->174.
  Gate waiter unit bool-gate-par: gate-chain3.sh bool-par 8408acc9c5 par after bool-gate-shellorder ends (out
  /root/bool-scratch/gate-par.out, "GATE DONE rc N"). On a clean gate: land.sh from bool-par, report ms per doc vs live.
  (3) EMPTY-PAIR PRUNE: DROPPED (lead 12-09 agreed: below human scale). OCCT-empty ahead pairs (raw 0): impeller B-spline/B-spline 44 (75
  cpu-ms), plane/B-spline 39 (61), cylinder/B-spline 15 (25), the rest <20 each; parting-line ~2 cpu-ms. Hulls overlap
  (near faces); on 6 threads the wall saving is <~40 ms of impeller's 1570, below human scale.
  Profiles: Mac p4-mac.sh from bool-mt (corpora Mac bool-keep/c4/c4-<doc>, copy /root/bool-scratch/c4); logs ->
  /root/bool-scratch/p4m; p4sum-mac.py (phases), p4ah.py (ahead pairs). TMP probes in bool-mt (never land):
  /root/bool-scratch/mt-probe-p4.diff (TMPPL/TMPOF prints inflate pl_place; turn off for timing).
- SEED 18 DONE: TICKETS FILLET-CORNER-EDGE-ORDER (blend), not a Boolean bug.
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
