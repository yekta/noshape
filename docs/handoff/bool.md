# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History: docs/handoff/archive/bool.md (the logs of
11-19 .. 12-01 are at its end). Rulings: docs/DECISIONS.md. Updated 12-03 04:39 UTC.

## NOW
- Shell 3 of cli-shell-gpf (lead 12-02 22:4x: well under the 30 s budget): QUEUED f2082ec5 (0a63d39c30 on the
  win-back a3ec509e, gate clean: replay/shells 8 -> 8, suite 292 -> 279 s). Simple-offset slabs from a copy (the Mac's
  Shell 3 failed: OCCT's offset set a part edge's tolerance to 1.77 m); a slab reaching several cavity pieces waits
  whole when ours declines one as non-manifold; a declined cut goes to OCCT's alone; a piece is a sliver only by its
  exact volume (OCCT's adaptive integral gave 0 for the 12540 mm3 cavity). Shell 3: vibex8 16 -> 10 s, Mac 2.9 s;
  Part 2 91 faces, 53628.935 mm3 (OCCT's cut order 53629.125). After land: delete vibex8 ~/tmp/bool/s3 + cli-*,
  agents/bool-s3probe; Mac ~/noshape-host/tmp/bool-s3, agents/bool-s3probe, bool-s3speed.
- NEXT (lead 12-03): impeller Chamfer Stevenrohr Halterung (Mac 287 ms vs live 15; op_boolean 212 ms, OCCT 92 ms of it
  on cut 4fc1f5b436e6ed7f). The tool has a 12 um lens (edges 82/91, 0.31 mm): on_free_surface's grey band puts both
  on the part's face 2, identical in its parameters ("two edges leave a vertex in one direction"). Probe fix (a
  grey-band edge isn't on a face its sibling edge is on) moves the decline to the lens face's point 8.4 um from face 3.
  Then Fillet Bohrungssitz Ansaugflasch (3.45 s vs 246 ms) once core's F29 46309fd3 is on main.
- bool-btfix (worktree bool-khprobe, 4 commits 32a0089f31, 6864b6f9ec, 8ed78abfd5, 238fa471e6) HELD for core's
  FILLET-CUTTER-RAILS-OFF-BODY: britatap Fillet 1's cut 5715b3485f2de3d7 still declines on main 0dbd7a4e2 (also with
  the layers), 795a07e5 now "a face lost" (12-02 21:5x, core told).

## Landed / queued 12-02
- Flansch off_shared_edges (nearest of 65 samples + Newton foot point): QUEUED 9a110582; Mac 0c55 op_boolean 161 ms vs
  live 96 (stop, lead agreed).
- P1 cli-shell-gpf: Shell slab Booleans with 50 um inputs to OCCT: QUEUED 49cb39ed (the win-back above replaces it).
- bool-xbox spline_face_box (Bezier-patch branch and bound for B-spline face boxes; Loft 5 cold 145-190 -> 32-53 ms):
  QUEUED 2cff0c41. d6cf7ed927 2D crossings cells (impellerraum Boolean 3.1 -> 0.7 s Mac): QUEUED 1f17b0f4.
- impeller Shell 122 -> 104 ms QUEUED 0660eafc. OCCT 0039 a9c59768 (cone pieces' pcurves, lib on all hosts).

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
