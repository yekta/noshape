# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-07 12:50 UTC.

## RESUME HERE (12-07 12:50 UTC)
- QUEUED 2d8dbda3 (bool-tan, Fillet 3 tangent section) and a01705a8 (bool-thk, THICKEN-CORNERED-SHEET-JOINED). The lead
  tells skasm (thin rows). Remove bool-tan / bool-thk / bool-thk-gate trees and vibex8 ~/agents/bool-thk* when landed.
- NOW, lead 12-07 ~12:10, 1-day timebox (report at the end of 12-07 whether it can land, else it stays parked): HALTER.
  impeller "Fillet Stevenrohr zum Halter" Mac release 3187 ms vs live 54. Worktree bool-gen (2 commits on main 5eb37e6949):
  a4fef1680c = the parked ab68 commit (2b408189fa) + 6299d67e4d edge_in_face: an edge leaving a free-form face's surface
  inside the face (nearest face-edge point > 10 gaps) ends at a new point; it had snapped to a vertex 0.37 mm off and grown
  it to 0.55 mm (OCCT 44 um). Fuse 0386c2c0 taken: 55/142/90 valid, volume within 1e-6 of OCCT; T1
  halter_round_edge_leaving_a_round_inside_its_face (+ data 0386c2c03206f4f4). bool_patterns 199 ok, brep 73 ok.
  Mac release with it: Halter 3187 -> 1333 ms (rest is the fillet, core's), parity 29/48 as main. (Bohrungssitz 1267 ->
  1796 in one unalternated run: recheck alternating if the gate's speed line says so.)
  GATE RUNNING: unit bool-gate-gen (gate-gen.sh) -> /root/bool-scratch/gate-gen.out ("== GATE DONE rc N"; rc 3 = knurls
  only = clean). On clean: land from bool-gen, report to the lead. OCCT makes the tolerant crossing vertex on -y only
  (both 0386c2c0 and 551c06); ours is symmetric = OCCT's +y side (history-only differences land: DECISIONS 12-06).
  Probe kit (never commit): /root/bool-scratch/halt-probe-replay.diff (probe_b26 + NOSHAPE_B26_VT), halt-debug.diff
  (TMPDBG prints), vibex8 scripts agents/bool-keep/halt{1,3,4,5}.sh, case copy vibex8 ~/tmp/bool/halt/in.
- NEXT, GENESIS (lead 12-07): c2-genesis-trunk-hanger fillet "3" (#67) 2045 ms on the Mac release (Fillet 1 503, 1.5 356,
  3.7 279); live's per-feature times requested (live/REQUESTS.md "bool 12-07 11:5x"). If >= 100 ms and >= 2x live, 1-day
  timebox: the 1+30 fuse (ef2c54da/ed44226a, recdec docmap) with our Boolean as OCCT's result INCLUDING its non-manifold
  edge (rule 7de67304), checked against live's part counts; sloped_side from /root/bool-scratch/halter-probes.patch (no
  longer applies; ~45 lines, rebase by hand). TICKETS BOOL-TRUNKHANGER-EDGE-TOUCH. Also genesis cut 1+16 (df91e5d9,
  a41861d8): OCCT result invalid.
- Decline ranking (12-07): vibex8 ~/tmp/bool/recdec/decl.txt, docmap/map.txt (case -> doc).
- Worktrees: bool-gen (Halter), bool-mt (Mac runs, detached), bool-thk, bool-tan, bool-thk-gate, bool-gate-base, bool-rec,
  bool-handoff. Old trees' patches: /root/bool-scratch/wt-archive-1207/. Mac release binary + per-feature outputs:
  ymini2 ~/noshape-host/tmp/bool-perfeat (gen-mac.sh / genb-mac.sh in ~/noshape-host/bool-keep).

## Parked (lead)
- Grazing sections (a section touching a face edge near-tangent): genesis 4fa221df (sliver pieces 0.5-1.4 um off the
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
