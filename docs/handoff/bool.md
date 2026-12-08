# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-08 09:13 UTC.

## RESUME HERE (12-08 09:13 UTC)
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
- NOW: SEED 552 = OCCT CHECK BUG, patch 0041 APPROVED (lead 09:1x, DECISIONS 1f464f8aff). Our fuse and the merge
  equal OCCT's point for point; BRepCheck_Face::Intersect (and IntersectWires' boxes) cap an edge's pcurve range at a
  periodic curve's LastParameter (2 pi): the hole mouth's arc 5.52..7.04 is cut at 2 pi, its domain no longer meets
  its end points, and the coincident arcs of the same circle "overlap" -> IntersectingWires, only for some orders of
  the face's wires (OCCT's own result fails in 2 of 6 orders). Probe tool: vibex8 ~/tmp/bool/usd/usd.cpp (plain USD on
  a BREP, per-wire-pair checks, a copy of OCCT's Intersect capped/uncapped). Branch bool-p41 (worktree, on origin/main
  09:0x): patches/occt/0041-brepcheck-periodic-edge-range.patch + ops e2e
  rectangle_added_through_a_hole_keeps_the_part_valid_on_both_booleans (uncommitted until the stock T1 result).
  LEAD'S CONDITIONS: (1) gate full corpus + parity56 at 0 differences + kernel crate tests with patched libs; LIST any
  corpus check verdict that changes (invalid -> valid); (2) libs built as CI (gcc-15 -march=x86-64, vibex8 unit
  bool-occt41-x8 -> install ~/agents/bool-keep/occt0041, staged ~/tmp/bool/p41/libTKTopAlgo.a), g++-13 on vibex9
  (unit bool-occt41-x9, same paths there), arm64 Mac (unit bool-occt41-mac, from bool-mt: noshape-host/bool-keep/
  occt0041 + p41/libTKTopAlgo.a); NOT installed anywhere; (3) send lead the staged paths; lead installs on vibe2,
  vibex8, vibex9, Mac (backups) when my land is next; CI's cache key hashes patches/occt/** (checked); (4) ONE land:
  patch + test, the user-visible effect in the body. Gate copy: bool-p41/tools/bool/gate-p41.sh (UNTRACKED, never
  commit; branch side OCCT_ROOT=~/agents/bool-keep/occt0041). Stock T1: unit bool-p41-t1 (/root/bool-scratch/
  p41-t1-stock.out): expect rust=true invalid; waiters were harness tasks (lost at compaction): check the units
  (systemctl is-active bool-occt41-x8 bool-occt41-x9 bool-occt41-mac bool-p41-t1) and their .out files in
  /root/bool-scratch. THEN: commit patch + test in bool-p41 (body: user-visible effect = what the stock T1 shows),
  gate by sha with GATE_REF=<sha> bash tools/bool/gate-p41.sh (from bool-p41; check its first line), kernel crate
  tests with OCCT_ROOT patched (gate runs them), Mac brep+kernel tests with the Mac's occt0041, send lead the 3 staged
  paths + sha256s + corpus verdict changes; land.sh only when the lead says installed.
- RERUN DONE (on 2276's fix): 54 of 71 differ; classes in ~/tmp/bool/rerun/compare.txt. Boolean status flips are all
  no-ops (volume + topology equal): 2804 step 3 / 462 step 2 the OCCT path calls a no-op changed (fallback only);
  1984 step 7 OURS says Ok on a Remove through all that changed nothing (OCCT Info): NEXT after 552. Its recorded
  cut vibex8 ~/tmp/bool/sweep/rec-1984-ours/862883ea5eb5bfe1 (input = common 2d654c53e5b4dae8's result: 3 faces /
  3 edges / 2 vertices, 1142.828 mm3) came back from OUR path as 5 faces / 9 edges / 6 vertices at the same volume:
  ours SPLITS the cylinder's faces where the tool misses (or only touches) -> unchanged() says changed. Probe it with
  corpus_case_probe (Mac bool-mt after its OCCT build; scp -3 the case dir to ymini2 noshape-host/bool-keep/rec-1984). Recordings on
  vibex8 ~/tmp/bool/sweep/rec-<seed>-{ours,occt}, calls calls-<seed>-*.txt (ops-sweep there = the rerun's binary).
  Rest: fillet/chamfer volumes + status (class 1), topology 12/824/2119, mirror 1591/2124/2827/1002, 1473 volume.
- GENERATOR COMMITTED 2214002072 in bool-sweep (on 5d6a4b2346 on 07bc8325): Shell, fillet/chamfer on a cut's edges,
  pattern/mirror of a cut (spacing 0.05-0.3 of the part), Split by a sketch face. Mac trial 20 seeds: 2 differ
  (fillet volume 18, a pick tie 15). Next full sweep on vibex8 when the gate is done.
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
