# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-08 21:43 UTC.

## RESUME HERE (12-09 11:5x UTC)
- HOSTS: vibex8 DOWN since ~05:40. Shell/par gates WAIT for vibex8. All kernel debugging/tests/profiles on the Mac slot
  (bool-mt via `cd bool-mt && NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-main.sh bash /Users/yekta/noshape-host/
  bool-keep/<script>` as systemd units), not vibex9 (qa's P0 bisect). qa's v0.4.92 bisect landing on one of my commits
  (773f13d8ad is in its window) goes FIRST.
- WAITERS (systemd, local; never land.sh --status):
  - bool-land-p0c (land-p0.sh, out land-p0.out): waits for core's "a Remove missing by its direction names
    oppositeDirection" on main, rebases bool-p0front (3 commits), land.sh. TODO: QUEUED sha to lead; failure -> by hand.
  - bool-gate-shellorder: gate-chain3.sh bool-shellorder 469a49ce5e (AMENDED from 6761d978f6: 2732 test faces <= 14,
    message cites live 13). Clean (GATE DONE rc 3) -> land.sh from bool-shellorder, QUEUED sha to lead.
  - bool-gate-par: chains after it, gates bool-par 8408acc9c5 (par fix + sphere prune); clean -> land.sh, report ms per
    doc vs live. Mac A/B (par off/on, median of 3, ms): impeller 1627->1570, surface-pattern 1071->1045 (SP3 cut
    487->456), parting-line 682->640, curve-pattern 169->168, loft-paths 145->142, hunting-knife 178->174. Main hasn't
    touched brep/kernel since its base. Live regen sums: impeller 2506, hunting-knife 604 (behaviours.md 43257/43310).
- J (feature_add runs the dialog's steps in order, P2 REMOVE-GIVEN-DIRECTION-SCOPE): after p0c lands.
- SHELL (469a49ce5e, one commit): 1223 fuse empty/inside-out -> fuse_tree_scaled, vertex tolerance put back; 2732
  unmerged neighbours -> OCCT retry, Kept/back_to_kept. Sweep 1223 = 1491.504 (OCCT mode too). Tests pass on the Mac.
  Live 2732 = 13 faces (live/bool/shell-2732-1209); ours 14, OCCT 15. TICKETS (8d081da089): UNIFY-OPPOSITE-CYLINDER-
  FRAMES (PARKED by lead; 1223's walls on +z/-z frames; REQUESTS "bool 12-09 11:16" asks live for 1223) and
  SHELL-SLAB-SHORT-OF-OPENING (2732's 4.27 mm2 flat strip at the inner wall's end).
- RESUME HERE (12-09 ~16:00 UTC, compacted again). Order: A v0.4.92 retry fix, B SHELL-SLAB-SHORT-OF-OPENING.
- SPLIT NAMES RELANDED: QUEUED e95ae9ae (bool-splitg 8a7ec90c3b). The e2e failure was my rebase: the e2e.rs conflict
  brought back old `symmetric: true` lines in two of main's tests; main's lines restored, 363 ops e2e pass (Mac).
- A v0.4.92 P0 = 1eeff709d0's OCCT retry in by_slabs (the loop `for which : {Either, Occt}`: when unify leaves an
  invalid solid on our Boolean's pieces, fuse + common again on OCCT's). Mac release CLI, draft-segv Shell 7:
  1338-1393 ms with it, 813-907 without, same Error (its common is invalid before unify on both Booleans; OCCT fuse
  523-767 ms). 11d7378200 (into_face convexity) only switches the retry on there (old test, no retry 1133-1242).
  delete-crash / fillet-hang never reach the retry on the Mac (no change with either toggle).
  FIX v1 e28a731e1f (worktree bool-retry, branch bool-retry): retry only if `valid_solid(split)`. Shell 7 783-795 ms,
  kernel shell tests 49 pass, BUT e2e hollow_shell_of_a_copied_rounded_disc_merges_its_faces_on_both_booleans FAILS
  (33 faces, want 20): seed 195 IS an invalid-before-unify common that OCCT's retry repairs. NOT landed.
  FIX v2 (lead agreed): retry when valid before unify OR our pieces left one cylinder on two opposite axes (seed 195).
  Edit script ready: `cd bool-retry && python3 /root/bool-scratch/retry2-edit.py` (helper opposite_axis_cylinders(r)
  before by_slabs; `const bool opposite = which == QuickWhich::Either && opposite_axis_cylinders(r);` before
  `split = single_solid(r)`; break unless `valid_solid(split) || opposite`). Apply ONLY after the bool-x9 unit has
  built cli-fix (it checks bool-retry out at the parent, then back to the branch). Amend into e28a731e1f, then Mac:
  retry-mac.sh pattern (ops e2e:: + kernel shell + draft-segv timing; runner from probe-run.sh with the sha), then
  vibex9 timing (x9-run.sh/x9-time.sh) and land.sh from bool-retry; report QUEUED sha + whether fillet-hang /
  delete-crash come back on vibex9 (lead). Note it in the gate list for vibex8.
  IN FLIGHT: (1) unit bool-x9 (/root/bool-scratch/x9.out): vibex9 release CLIs ~/tmp/bool/x9/cli-base (parent, built)
  and cli-fix (v1), then `~/bin/slot bash ~/agents/bool-keep/x9-time.sh`: fillet-hang + delete-crash 2 alternating
  runs each + one NOSHAPE_SHELL_DEBUG run (does the retry fire on Linux?). v1 timing = upper bound of v2's gain.
  (2) DONE Mac 236 parity models (probe 81b119dfd7, old retry vs v1): TMPRETRY 0 in both: the retry never fires
  there, so neither fix changes a parity model. (The 2535 replay cases are single Booleans: they can't see it.)
  TMP commits (never land): 4f0648b5e5 probe, c34815a1eb / fb99700807 toggles, 81b119dfd7 retry probe.
  NEVER `~/bin/slot --help` (it queues "--help" as a job).
- 3 SHELL-SLAB-SHORT-OF-OPENING (lead: fix the slab to reach the opening, stack on 469a49ce5e for the gate, 2732 test
  == 13). bool-shellorder (on 469a49ce5e) UNCOMMITTED: shell.cpp round_run_on + run_on_round (a kept cylinder piece's
  slab grown by an angle past a convex axis-line edge on a removed plane, the grown wedge past the plane cut off; the
  edge's tangent filler skipped via ShapeIMap ran_round) + bool_sweep.rs 2732 test == 13 and |v-3757.4686|<0.004.
  First try (separate band filler, slab()) gave v 3757.469 (= live) but 16 faces: the band's revolved frame (z2.19 +z)
  differs from the wall pieces' (z0 +z / z13.1 -z; unify needs equal directions) and it missed the run-on below
  z2.19 (0.4 mm2 piece). The run_on_round version is NOT yet built/tested. bool-mt still has the OLD try applied
  (/root/bool-scratch/roundfill.diff): `git apply -R roundfill.diff` then `git apply roundfill2.diff` (regenerate it:
  git -C ../bool-shellorder diff HEAD -- crates/kernel/cpp/shell.cpp), then run rf2-mac.sh via rb-main (sweep 2732/
  1223 tests, kernel shell:: tests (41 passed before), TMP_FACES listing both modes).
- SURFACE-PATTERN-FS-TIME: DROPPED by lead (attribution in TICKETS 2dc4cf2f8f; (a) restarts only if sp-cut 990256f0's
  doc is >=2x and >=100 ms behind live). bool-mt TMP probes (stage marks, TMP_TOOLS, TMP_ROUNDS, TMP_FACES): never land.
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
