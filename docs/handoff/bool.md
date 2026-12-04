# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History: docs/handoff/archive/bool.md (the logs of
11-19 .. 12-01 are at its end). Rulings: docs/DECISIONS.md. Updated 12-04 06:58 UTC.

## RESUME HERE (12-04 06:58 UTC)
- IN FLIGHT: gate unit bool-gate-738d6e04f6 (out /root/bool-hat-scratch/chain-738d6e04f60087800a64f31f6950f72f6f52304a.out;
  clean = "VERDICT CHECK", rc 3), worktree bool-f3 (2 commits, crates/kernel/cpp boolean.cpp): 95de7a007d a split's cut
  takes the sections its common made (knifehandle Fillet 3 547 -> 518 ms Mac release) and 738d6e04f6 a split's closed
  edge keeps its whole range (BRep_Builder::UpdateVertex of a closed edge's end needs the vertex REVERSED, else the range
  collapses to one point and BRepFeat falls back to the general fuse; mutualtrim Fillet 1 134 -> 88 ms, live 24). When
  clean: land from bool-f3, tell the lead.
- (A), lead 12-04 OK: a fast B-spline curve x surface intersection in IntTools_EdgeFace, OCCT's path kept for tangent and
  near-tangent touches and double roots (small |f| without a sign change, or a near-zero derivative). Gate: every corpus
  + parity56 at 0 OCCT differences, land in stages. Saves ~600 ms over knifehandle Chamfer 1, Fillet 3 and impeller
  Ansaugflansch. Profile (Mac sample of knifehandle split 12, 107 ms): 77% in BOPAlgo PerformEF -> BeanFaceIntersector::
  ComputeAroundExactIntersection -> IntCurveSurface_HInter -> ProcessSortedPoints (seeds from polygon x polyhedron
  interference, IntCurveSurface_InterUtils.pxx) -> IntImp_IntCS::Perform (math_FunctionSetRoot, retried from the
  curve's ends w0, w1 when the first run finds no root); most surface evaluations take Geom_BSplineSurface::LocalD1 (the
  Newton at the face's parametric bound). Worktree bool-ics: TEMP probe patch patches/occt/0099-probe-intcs.patch and
  tmp_split_probe in kernel tests/core.rs (never commit); private OCCT build on vibex8 ~/agents/bool-occt
  (~/agents/bool-keep/ics-x8.sh split-N reps; dumps ~/tmp/bool/khsplit). Next: the probe's counts (Newton runs and
  iterations that find no root), then the patch (new patches/occt/00NN; OCCT install order: the lib after its test update).
- DROPPED 12-04: knifehandle Chamfer 1's chord feet from face edges (e73f27e346, branch bool-kh): the edge fallback
  broke two features_c blade tests (conic round, offset chamfer: 7/15/10 vs 11/27/18); without it the A/B gain is noise.
- PARKED: knifehandle Fillet 1 (core's FILLET-CUTTER-RAILS-OFF-BODY), Fillet 3's rest (tangent sections, ~170 ms),
  impeller Shell Gehaeuse (80-130 ms over live).
- Cleanup due: Mac ~/noshape-host bin-pr, bin-kh, bin-f3, bin-ef, bin-ss, khsplit/khbool dumps; vibex8 ~/tmp/bool/{khsplit,
  khbool,p0,shg}, ~/agents/bool-occt after (A). Probe worktrees (never commit): bool-sbprobe, bool-ics's TEMP files.
- Mac per-feature timing: NOSHAPE_PARITY_ONLY=<model> on a release ops build prints "  <feature>: N ms, live M ms".

## Parked (lead)
- BOOL-COAXIAL-HOLE-CUT P3 (a04711 Extrude 4: OCCT leaves Part 3 whole and non-manifold; live 9/22/15).
- Ball 9 (a) and Ex14/Ex15 of a04711 (isaac 127/129 > live's 126).
- Short section from a corner (parity56, 30 cases of one doc's pattern cuts, OCCT 250-500 ms): OCCT's stub C->P
  6-18 um; a join needs rust_boolean.cpp's edge_section to rebuild section edges by more than OCCT's curve id. Diffs
  /root/bool-scratch/corner-attempt1*.diff.
- "a piece's point on another solid's face" (shfall 5 cases: hex prisms whose corners are 2.4-4.8 um off each other's
  planes), 0599 "a cylinder face without curved edges" (a degenerate 52 um tool strip), 1234 "no point inside a face
  piece" (4.7 um tolerance arg): left to OCCT. Probe diffs in /root/bool-scratch.
- TANGENT-SECTION-MARCH P2 (impeller Flansch+Gehaeuse: extrusion touching an offset B-spline face; OCCT's by design).
- BOOL-TOL4-DRAFT-VOLUME, FAN-OFFSET-SLIVER, GAMMA-2UM-ROUND-SNAP, SURFACE-PATTERN-GRAZING-SLIVERS: P3 rows in TICKETS.
- Shell by_quadrics general trimming (SHELL-HANG thin walls): the lead's order puts it after the Boolean declines.

## NEXT (lead 12-01)
The Boolean difference or decline costing real documents the most (corpus or parity56, by features blocked or OCCT
seconds lost). A decline costs only speed (OCCT gives the result): work one only if it is in a user or corpus document
and OCCT takes >= 0.5 s there, time-boxed. Survey: the gate's replay TSVs (vibex8 ~/agents/bool-gate/cache/*-replay.tsv,
columns: case, path, reason, OCCT ms) grouped by reason, summed OCCT ms.

## How to run
- Worktrees (/root/projects/noshape-wt): bool-tube (gate tree, detached by the gate script), bool-b9p (PROBES ONLY,
  never commit: probe_b26 in crates/kernel/tests/bool_replay.rs; its diff /root/bool-scratch/b9p-replay-probe.patch
  applies on main for a quick probe in another worktree, reverted before commit).
- Probe a corpus case: scripts vibex8 ~/agents/bool-keep/b26q*.sh, p620-fix.sh (env NOSHAPE_B26_DIR=<corpus dir>
  NOSHAPE_B26_CASE=<hash> NOSHAPE_B26_HEAD=1 NOSHAPE_B26_RES=1 cargo test --release -p noshape-kernel --test all
  bool_replay::probe_b26 -- --ignored --nocapture; prints path, decline, counts, volume, ours vs OCCT). Run through
  `NOSHAPE_RB_HOST=vibex8 tools/tiers/rb.sh bash /home/ngyekta/agents/bool-keep/<script>` (remote paths: rb.sh drops
  env prefixes, use `rb.sh env A=b bash <script>`) inside a systemd-run unit.
- Corpora: vibex8 ~/agents/bool-corpora/<corpus>/<hash>.brep + .txt (op, counts, volume, OCCT ms, path).
- Gate: `systemd-run -q -E HOME=/root -E PATH=$PATH --unit bool-gate-<sha12> bash /root/bool-scratch/gate-chain.sh
  <full sha>` (bool-tube detached at origin/main runs tools/bool/gate.sh on vibex8) -> /root/bool-hat-scratch/chain-<sha>.out
  ("CHAIN DONE rc N"; VERDICT CHECK = knurls not run, accepted), log /root/bool-tube-scratch/gate-<sha9>.log. One gate
  at a time. Exceptions: tools/bool/gate-host.py REPLAY_EXCEPTIONS (case hash -> reason citing a live capture; lead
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
