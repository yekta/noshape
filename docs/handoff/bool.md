# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-08 06:43 UTC.

## RESUME HERE (12-08 06:43 UTC)
- SWEEP (lead 12-08, NOW). Generator: worktree bool-sweep (uncommitted): crates/ops/tests/bool_sweep.rs (T2 `sweep`,
  NOSHAPE_SWEEP_SEEDS=a..b, NOSHAPE_SWEEP_OUT; per step status, volumes, centroids, part names, topology f/e/v,
  `picks` (where each clicked entity is, sketch frames, regions), `decline`), all.rs merged, tools/bool/sweep-compare.py
  (different picks = "diverged"). Picks are CLICKS (lead 06:2x): the face/edge/part nearest a random point in the
  parts' box (query_entities `near`, limit 1); the region whose bounds hold the drawn shape's centre. Never by list order.
  NOTE: our BLEND runs in both modes. TMP probe (never commit) in crates/kernel/tests/bool_replay.rs: corpus_case_probe
  (NOSHAPE_BOOL_CASE=<dir>/<hash>; inputs' faces, ours + OCCT); Mac copy: bool-mt + ymini2 noshape-host/bool-keep.
- RUNS: vibex8 only (rb-main.sh NOSHAPE_RB_HOST=vibex8; heavy runs in ~/bin/slot). Local unit bool-sweep-chain2
  (/root/bool-scratch/sweep-chain.sh): 10 seeds (vibex8 agents/bool-keep/sweep-seeds.sh; out seeds-run.out,
  vibex8 ~/tmp/bool/sweep/seeds-*.jsonl), then the full 0..3000 in two slot tickets (sweep-run.sh; out
  sweep-full-{0,1500}.out; results vibex8 ~/tmp/bool/sweep/{ours,occt}.jsonl). Done marker sweep-chain.done.
  Split-order keys vs every OCCT split: /root/bool-scratch/split-keys.py occt.jsonl.
- FINDINGS 12-08: class (2) is NOT our Boolean: all 5 recorded cases (1429, 1461, 643, 2281, 391) give ours == OCCT on
  the same inputs (Mac probes, /root/bool-scratch/probes-mac.out); the runs had picked differently (now clicks).
  602 / 1874 are OCCT's extra seam faces (ours 4/3/0 and 3/2/0, cleaner). Class (4) = 33, 2276: OCCT gives Part 1 to
  the smaller piece in both; pick the key from the full sweep's splits. Status flips: 2146 / 2252 ours says "no
  geometry change" where volumes are equal (OCCT Ok); 689 ours leaves a 0.33 mm3 sliver part (real: record + probe);
  1401 after a tolerance-level through-all length.
- QUEUED 07bc8325 (08:2x): SEED 2276 fixed (eval.rs same_edges matched edges only in coordinate order; now either way
  round; ops e2e remove_up_to_next_outward_from_a_face_misses_on_both_booleans). 689 CLOSED (old generator's index
  picks; lead 08:4x). CLASS (4) RULED (lead 08:4x): keep our current split order (111/117 as OCCT; no geometric key:
  best, volume desc, 97/117); switch both paths to live's rule when REQUESTS 9199 (+ core's 8875) answer; don't chase
  the equal-volume mirrored pieces (276, 609, 1626, 2186). Test the first-face hypothesis meanwhile (low priority).
- NOW (lead: priority) SEED 552, ours INVALID at the end, OCCT valid (old generator; full sweep 08:00). Step 5 Add
  up to the filleted cap y=-30 from a rectangle region inside a r4.05 blind hole (region clipped by the hole circle):
  fuse 41b1c3ad9be6e1cd, recorded on the Mac ymini2 noshape-host/bool-keep/rec-552/ (raw BREPs -ours/-occt.brep
  there and here ~/tmp/bool/c552/). Our raw fuse is VALID and matches OCCT's (18 faces, same surfaces, same face UV
  bounds, 21 V / 36 E / 19 W); unify_same_domain then gives ours 17 faces, cap face INVALID, OCCT's 16, valid. The hole
  wall's two strips either side of its seam line (x 0, z -4.05; faces 4 and 8 of ours) stay apart in ours, merge in
  OCCT's, so the cap keeps a vertex at (0,-30,-4.05) and its rebuilt face fails BRepCheck. Seam edge records look
  alike (both "3 c2d c2d C0 surf 4"); next: compare the two pcurves of that edge and of the 2.784 mm arcs beside it
  (parse Curve2ds properly: entries span lines) and the vertices' params; suspect rust_boolean.cpp ~2580 two_curves /
  ~2756 seam-line pcurves. Probe: bool-mt (DETACHED at 5d6a4b2346 = fix + old generator, TMP bool_replay.rs edits
  print cap/strip faces, bad faces, write the BREPs; reset before any landing run), Mac script
  noshape-host/bool-keep/probe552.sh via NOSHAPE_RB_HOST=ymini2 rb.sh. Trace any old-generator seed on the Mac:
  bool-keep/trace-seed.sh <seed> (records Booleans in rec-<seed>).
- RERUN of the 71 differing seeds on top of 07bc8325 (unit bool-rerun-diff, vibex8; output
  ~/tmp/bool/sweep/seeds-{ours,occt}.jsonl there; compare with tools/bool/sweep-compare.py). Full sweep results:
  local ~/tmp/bool/sweep/{ours,occt,compare-all}.jsonl/txt (102 of 3000 differ; many no-change flips both ways, the
  same_edges bug). Then take its classes (status flips, fillet/chamfer volumes = class 1, mirror topology 2827, 1591).
- GENERATOR (lead 08:3x) widened, UNCOMMITTED in bool-sweep (on top of its commit 5d6a4b2346): Shell (clicked faces,
  sometimes the last cut's, or hollow), fillet/chamfer on the last cut's edges (created_by), feature pattern / mirror
  of the last cut, Split by a sketch face on an offset plane through a click. Not compiled yet: build + a 20-seed
  trial (Mac slot or vibex8 after the rerun), then commit and run the next full sweep.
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
