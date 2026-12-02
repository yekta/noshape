# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History: docs/handoff/archive/bool.md (the logs of
11-19 .. 12-01 are at its end). Rulings: docs/DECISIONS.md. Updated 12-02 00:56 UTC.

## NOW
- bool-slab50 bc36e9b026 (worktree bool-slab50, on 0039): 50 um Shell slab rule removed (tolerant slabs are ours),
  curve2 segment-arc touch gives one point, SHELLS_KNOWN + b6d529b5, 7606a33e, d4d9563e (lead-approved 12-01). Gate
  chain /root/bool-hat-scratch/chain-bc36e9b026.out (branch on vibex8 ~/agents/bool-keep/occt0039-full); CHECK with
  only the knurls unrun / PASS, shells only SHELLS_KNOWN -> land, tell lead.
- Next item: parity-docs recording (vibex8 ~/agents/bool-keep/recpar-run.sh, started after that gate: 4 shards of the
  parity docs on main's gate binaries recording every Boolean, replayed -> ~/agents/bool-keep/recpar-dec.tsv: OCCT ms,
  case, reason). Take the top real-doc decline.
- Dropped as stale (lead 12-01 23:40): corpus6 addb9a14 (72-slab Shell fuse), corpus2-5 b2511301 and corpus6 f516559d
  (40-tool fuse, "two edges leave a vertex in one direction"): recorded 10-29 before shell.cpp's INTERNAL-face strip; no
  current T1 or model test makes them; OCCT's results invalid. corpus6 is the 10-29 kernel + model T1s: not today's docs.

## Landed / queued 12-01 .. 12-02
- OCCT 0039 (UnifySameDomain TransformPCurves: a cone's axial v shift divided by cos(semi-angle), so pieces of one cone
  made from different bases merge into one face of their area; fuzz shell 2756e521 ours = OCCT): QUEUED a9c59768, lib
  installed on all hosts + Mac (lead 12-02 00:05). walls_usd tests now 30 faces / 71 edges (three pieces of one 45-deg
  cone one face); 17488d26 off SHELLS_KNOWN.
- 620253d9 fix 79ef8f42f1 (coincident cones match without each input's apex edge; a shell of cone pieces in two planes
  measured from points on its faces; corpus4 3cca316c in SLAB_VERTEX_OFF_PLANE) and apex fix 53799ffcb3.
- Seam fix dd1128092b; Shell slab fuse 1cd2bbf954 (SLAB_VERTEX_OFF_PLANE d5cd8b8d05820322, b0c36850ebb3b255,
  9f2625292f252147: OCCT's INTERNAL vertex 1.085 mm off z=0; volume exact; lead 12-01 13:1x).
- OCCT 0038 05123e492c; ticket BOOL-COAXIAL-HOLE-CUT (P3, b3e73ea36d; skasm's 10 um fuzzy-retry patch at
  /root/bool-scratch/skasm-e4-retry.patch).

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
- Gate: `systemd-run -q -E HOME=/root -E PATH=$PATH --unit bool-gate-<sha>-x8 bash /root/bool-scratch/gate-chain-own.sh
  <sha>` (detaches bool-tube at the sha, tools/bool/gate.sh on vibex8) -> /root/bool-hat-scratch/chain-<sha>.out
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
