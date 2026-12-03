# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History: docs/handoff/archive/bool.md (the logs of
11-19 .. 12-01 are at its end). Rulings: docs/DECISIONS.md. Updated 12-03 08:29 UTC.

## RESUME HERE (12-03 08:29 UTC, moved to a fresh thread)
- IN FLIGHT: gate unit bool-gate-9764079c2640 (started 07:52, built 08:11, running; out
  /root/bool-hat-scratch/chain-9764079c2640b6f10551e7c66b4a8742ba7deb00.out; clean = "VERDICT CHECK", rc 3). Commit
  9764079c26 in worktree bool-snaprim (branch bool-snaprim off main 96bd52e651, crates/kernel/cpp/shell.cpp only):
  "bool: Shell builds its walls directly where two flat rims meet at a round's corner". When clean, land from
  bool-snaprim: diff --stat vs merge-base, `git diff --name-only origin/main HEAD | xargs touch -c`,
  `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`; tell the lead. If it shows differences, read them before
  anything else (the fix changes only by_quadrics vertices where every face is tangent to a removed plane and
  normal_near's fallback).
  - What it fixes: cf-snap-hook Shell 1, Mac release 205 -> 16 ms (live 6); model 214 ms vs live 278, parity 18/18.
    (1) my fd10192dc5 regression: normal_near's local foot from a vertex's uv past a cone's 2 pi bound landed 38 mm
    off (normal 7.9 deg wrong); now taken only if no farther than the start, else the whole projection. (2) new
    vertex kind (rim_point / SplitCorner.at_vertex): a removed plane + cylinder + cone + torus all tangent, two flat
    rims ending at the vertex; the bridge goes straight down to the offsets' corner, no skin pieces there. Both needed
    (the "two flat rims meet" debug line fires at both such vertices).
  - Evidence: kernel shell:: T1 38/38 (release, vibex8); the dump's quadrics wall 1.17750614e-4 m3 vs slabs
    1.17750679e-4 (5.5e-7 rel: shell_corpus_time's 1e-9 bench check prints DIFFER; the input solid's volume itself
    differs 2.7e-7 between the two measures). The full shell corpus run hit its 20 min timeout (no result); the gate
    covers it. A null-piece guard (end_piece) was added after the Mac/T1 runs; it is in the gated commit.
- QUEUED: nothing (12-02's f2082ec5, 9a110582, 2cff0c41, 1f17b0f4, 0660eafc are all on main).
- NEXT: impeller Chamfer Stevenrohr Halterung (Mac 287 ms vs live 15; op_boolean 212, OCCT 92 of it on cut
  4fc1f5b436e6ed7f): the tool's 12 um lens (edges 82/91): on_free_surface's grey band puts both on the part's face 2
  ("two edges leave a vertex in one direction"); a probe fix moved the decline to the lens face's point 8.4 um from
  face 3. Then Fillet Bohrungssitz Ansaugflasch (3.45 s vs 246 ms) once core's F29 46309fd3 is on main. Then knifehandle
  Chamfer 1 273/34, impeller Shell Gehaeuse 159/29 (kprof2 ranking).
- PARKED 12-03 (lead told): impeller Fillet 3 (3b980b9f, BOOL-IMPELLER-COINCIDENT-BSPLINE) and knifehandle Fillet 3's cut
  73a134f8 (a tool B-spline edge 10-20 um off the Handle's B-spline face, past both bands; OCCT's result invalid): same class.
- bool-btfix (worktree bool-khprobe, 4 commits 32a0089f31, 6864b6f9ec, 8ed78abfd5, 238fa471e6) HELD for core's
  FILLET-CUTTER-RAILS-OFF-BODY (britatap Fillet 1's cut 5715b3485f2de3d7).
- Units: bool-kall-nightly (standing, daily). bool-cpprof: stale since 12-02 18:51 (a perf report on vibex8,
  ~/agents/bool-keep/cpprof.sh, hung in `perf report`): stop the unit; its vibex8 processes are mine, stop only by
  their own unit / exact own pid. Failed units bool-i4fc1c, bool-p620fix, bool-s3rep4 are old (reset-failed).
- Cleanup (all now due): vibex8 ~/tmp/bool/{s3,cli-pcyl,cli-spd2,i3,i3top,i3one,kh3,cfsh,snaprim}, agents/bool-s3probe;
  Mac ~/noshape-host/tmp/bool-s3, tmp/bool-perfeat/{rec3,rec4,rec5,cfs,i3.tgz}, agents/bool-s3probe, bool-s3speed;
  worktree bool-s3speed's target; after the land, bool-snaprim's target. Exact names only. Probe worktrees (never
  commit): bool-shprobe, bool-qaexp, bool-khprobe, bool-s3probe, bool-imp3probe (only a PER probe in parity.rs).
- Mac per-feature timing of one model: /root/bool-scratch/snaprim-mac.sh (release ops build of the tree,
  NOSHAPE_PARITY_ONLY=<model> prints "  <feature>: N ms, live M ms"; Shell paths with NOSHAPE_SHELL_DEBUG=1).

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
