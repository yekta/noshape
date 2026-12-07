# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-07 12:50 UTC.

## RESUME HERE (12-07 15:13 UTC)
- QUEUED 65aff0c9 (bool-gen, 2 commits: HALTER fuse taken, Mac release "Fillet Stevenrohr zum Halter" 3187 -> 1333 ms,
  live 54; rest is core's fillet). Its gate FAILed only on the Halter fuse itself (parity56 551c0611: OCCT's counts, valid,
  volume; history differs where OCCT is asymmetric across the mirror plane, ours = OCCT's +y both sides): lead 12-07 landed
  it (DECISIONS). Remove worktree bool-gen and vibex8 ~/agents/bool-gen once on main. bool-tan/bool-thk landed, removed.
- NOW, GENESIS (lead 12-07, 1-day timebox from ~12:10; report at day's end whether it can land, else parked). Live times
  (live.jsonl 12-07): "3" 330 ms, Fillet 1 116, 1.5 295, 3.7 85, Rib 1 404.
  (a) bool-gns 85b4a37a03 (on bool-gen): the 1+30 fuse (ef2c54da) is FILLET 1, not "3": sloped_side (a planar sliver 1.5
  deg off another tool's face is on its side) + the self-touching decline (7de67304) removed: one shell, the two 0.28 mm
  edges in four faces, = OCCT exactly (614/1660/1040, 1 solid). cli-chamfer-hang-pre test passes both ways (no longer
  reaches that branch). T1 genesis_wedges_fused_touching_each_other_along_edges (+ data ef2c54da896537d9); bool_patterns
  201 ok, brep ok. Mac release A/B alternated x2: Fillet 1 513 -> 128 ms (live 116); "3" unchanged 2085.
  GATE RUNNING: unit bool-gate-gns (gate-gns.sh) -> /root/bool-scratch/gate-gns.out; flagged 551c0611 is decided. On
  clean: land from bool-gns (diff --stat, touch -c, NOSHAPE_LAND_QUEUE_HOST=vibe2 land.sh), report (case list in body).
  (b) Fillet "3" 2130 ms = op_boolean 1566 (NOSHAPE_KERNEL_PROFILE): a 1+16 cut (object 156 faces, 16 wedge prisms
  5/9/6, tol 1e-7) declined twice: 74a0cf6c (OCCT 880 ms, "a piece's point on another solid's face") and cbe9def1
  (fused tools, 616 ms, "a piece's point near its face's boundary" = parked grazing class). OCCT's own result is INVALID
  both times (2 solids, edges in 3 faces, 6.7 mm vertices); the recorded fused-tools path gave valid 178 faces. So the bar
  is live: body 242 faces (Mirror 1) -> 284 at "3" (ours differs from #62 3.7 on, core's slivers). PROBE RUNNING on the
  Mac: gnc2-mac.sh (TMPDBG prints at both decline sites, bool-mt worktree, uncommitted debug in boolean.rs + probe diff)
  -> ymini2 ~/noshape-host/tmp/bool-perfeat/gnc/<case>-dbg. Cases: .../genrec (all 77 genesis Booleans, recorded with
  bin-ops-b). If not takeable today: report "stays parked" with that evidence.
- Probe kit (never commit): /root/bool-scratch/gns-probe-replay.diff (probe_b26 + solids/shells + edges in >2 faces),
  scripts gns1-4.sh (vibex8 agents/bool-keep), gen{c,p,r}-mac.sh + gnc{1,2}-mac.sh (ymini2 ~/noshape-host/bool-keep).
- Decline ranking (12-07): vibex8 ~/tmp/bool/recdec/decl.txt, docmap/map.txt (case -> doc).
- Worktrees: bool-gen (queued), bool-gns (genesis, gating), bool-mt (Mac, detached at old 6eed87e417 + debug edits:
  git checkout before reuse), bool-gate-base, bool-rec, bool-handoff. vibex8 cleaned 12-07 (67%): keep bool-gate/occt
  (OCCT result cache). Mac release binaries ymini2 ~/noshape-host/tmp/bool-perfeat (bin-ops-a = bool-gen, -b = bool-gns).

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
