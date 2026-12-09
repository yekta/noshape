# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-09 15:15 UTC.

## RESUME HERE (12-09 16:10 UTC)
- HOSTS: vibex8 DOWN (bool gates wait for it). Kernel tests/probes on the Mac slot (bool-mt via `cd bool-mt &&
  NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-main.sh bash /Users/yekta/noshape-host/bool-keep/<script>`, systemd
  units; other shas via the WIP dance, runner = `sed -e 's/4f0648b5e5/<sha>/' -e 's/probe-mac.sh/<script>/'
  probe-run.sh`). vibex9: release CLIs ~/tmp/bool/x9/cli-{base,fix,v2,v3} (x9-build.sh <name> via rb.sh), docs
  fillet-hang/delete-crash/draft-segv there. NEVER `~/bin/slot --help`.
- QUEUED: P0 front stack bcfbca3b (bool-p0front, rebased past core's a6174d40 at 15:2x: its fix_hint replaced my
  direction_hint, union_apart_hint chained after it; ops e2e 371/371 on vibex9). qa: cli-v3 GO (draft-segv 0.94x,
  delete-crash 0.99x, fillet-hang 1.05x); lead re-cuts v0.4.92 once 60d465a3 lands.
- NEXT after 1223 (lead 16:0x): core's parity run, Boolean/merge count diffs in 6 docs (16 features lost downstream),
  worst first: fan-blade Boolean 2; gamma + wire-clip Boolean 2 (+1 edge); rocker Extrude 11; cf-surface-pattern;
  curve-pattern (0.016 mm3). First difference against live per doc, fix ours.
- QUEUED (lead reports results; never poll): split names 002d696b (bool-splitg c0c60a1276: tests moved mid-e2e.rs
  after views_and_split_take_planes_and_sketches_by_name, away from the queue's end-of-file appends); SHELL-SPEED-0492
  fix 60d465a3 (bool-retry: 4ce7a180a8 v2 + 019af709ca v3). Remove bool-retry/bool-splitg trees once landed.
- SHELL-SPEED-0492 (P0, v0.4.92 tag): 1eeff709d0's OCCT retry. Unify turns the slab common's own edges into seams IN
  PLACE, so `split` (read after unify) is not the common any more: v1 (`valid_solid(split)`) lost seed 195, v2 (its
  cylinder test after unify) retried fillet-hang's invalid common (~2.5 s wasted). v3: `opposite` = opposite-axis
  cylinder pair AND valid_solid(r), both read BEFORE unify. vibex9 cli-v3: fillet-hang 4.53/4.59 s, no retry
  (v0.4.91 4.35-4.86); qa's cli-v2 runs: draft-segv 0.97x, delete-crash 0.96x. qa times cli-v3 vs v0.4.91.
  Mac: e2e 361/361 (195 at 20 faces), kernel shell 49/49. For the vibex8 gate list: 60d465a3.
- SEED 1223 (live/bool/shell-1223-1209, REQUESTS "bool 12-09 11:16" + "14:32"): the sweep's first pick is the part
  pick. Live: up-to-face Extrude and the 2-face Opposite Shell (r 5.37 cyl + top) ERROR in live too (ours the same).
  Shell 1 (top z 7.44, 1.5 in): live 1904.1012 / 18 faces, r 5.37 wall 594.15. Shell 2 (side y -5.88 + r 5.37 cyl,
  0.8467 in): live 1814.3143 / 23. Ours was 1891.88/28 then 1491.50/50.
  FIX in bool-shellorder 91a66d8c5f (clip_behind_openings: grow past the outline only where the kept face doesn't run
  on past it; mouth = the removed face itself when nothing grows): Shell 1 1903.88 / 21 faces, r 5.37 594.147. Left:
  0.22 mm3, the void r 3.87 in two frames (UNIFY-OPPOSITE-CYLINDER-FRAMES) + 2 flat faces z 6..7.44 at (3.67, 4.73)
  and (0.78, -0.90) near where the void meets the cavity walls. Shell 2 now 1482.52 / 51 (live 1814.31 / 23): live
  KEEPS the removed r 5.37 wall whole (594.15, faces-1432-C.txt) and only pockets the side y -5.88 (floor y -5.23, rim
  0.85, ~89.3 mm3 = all it removes); ours also cuts a band r 4.72-5.37 from the boss's 1.5 wall. Rule unknown: REQUESTS
  "bool 12-09 15:13" asks (d) cylinder alone, (e) at 0.5 mm, (f) boss top alone, (g) two plane walls. NEXT when answered.
  1223 SHELL 1 ROOT CAUSE (16:00): the 0.22 mm3 + the 2 flat faces = the concave fillers at the boss/side edges
  (cylinder x y 5.88 and x 0, z 4.5..7.44) left on their tangent mitre: "concave filler on the offsets: failed",
  because extended_slab of the CLOSED r 5.37 face (du >= pi) is one seamed face, slab() gives null. WIP fix
  (/root/bool-scratch/fill-round-wip.diff, whole bool-mt diff; the new parts: extended_slab all round = two halves'
  slabs fused; cylinders_on_one_frame + round_halves_apart before unify, both turned out NOT needed, drop them): the
  common is then 1904.0998 valid = live. BUT unify then breaks the OUTER r 5.37 wall: its z 6..21.63 band merged into
  one face with u -1.54..7.89 (1.5 turns), 1 wire, 5 edges, a BSpline split edge at (0.38, 8.36); UnorientableShape;
  fallback `split` is corrupted in place (same mechanism as SHELL-SPEED) -> result invalid 2562. Next: why the
  r 5.37 pieces' pcurves span > 2pi (pieces cut by the new filler faces?) or normalise them before unify; else
  unify on a copy (BRepBuilderAPI_Copy) when it breaks. Probe sh1223c-mac.sh (TMP_COPY/TMP_FACES/TMPBAD).
  91a66d8c5f's kernel test asserts live exactly (1904.1012 +-0.01, 18 faces) and FAILS; the sweep 1223 test (1491.504
  in 469a49ce5e) fails too: settle both before re-arming the gate. Probe: sh1223-mac.sh (TMP_FACES on the kernel
  test) in bool-mt, which has clip2.diff applied on its WIP.
- SHELL-SLAB-SHORT-OF-OPENING DONE as bc288bb408 (run_on_round; 2732 = 13 faces at live's volume, Mac tests pass).
  Gate unit bool-gate-shellorder re-armed on bc288bb408 (stack 469a49ce5e + bc288bb408); re-arm on the top of the
  stack once 1223's tests pass. bool-gate-par (8408acc9c5) chains after it.
- bool-land-p0c (land-p0.sh) still waits for core's oppositeDirection commit (its fetch errors are transient).
- TMP commits (never land): 4f0648b5e5, c34815a1eb, fb99700807, 81b119dfd7, 9ede5db9d9 (TMPCHK BRepCheck probe).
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
