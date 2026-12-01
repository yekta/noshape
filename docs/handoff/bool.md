# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History: docs/handoff/archive/bool.md (the logs of
11-19 .. 12-01 are at its end). Rulings: docs/DECISIONS.md. Updated 12-01 20:00 UTC.

## NOW
- 620253d9 (corpus6 sh-new2, a user doc's Shell slab Common, OCCT 0.56 s): FIXED 23713e1eed (worktree bool-apexkey, on
  1124049e): piece_key skips Geo::Apex sedges (coincident cones differed by each input's own apex edge); a shell whose
  chord volume is ~0 is measured again by shell_volume(on_face) (fans from the boundary mean put on its
  cylinder/cone/sphere: a cone tip whose edges lie in the planes z=2.5 and y=6). Case: path rust, 95/211/110, 10773.2554
  mm3 = OCCT. T1 bool_patterns::a_cones_halves_common_with_slabs_and_with_the_cone_as_occt (cone case fails without fix
  1, "tips swapped" without fix 2). Gate unit bool-gate-23713e1eed-x8 (after bool-slab50's) -> chain-23713e1eed.out;
  CHECK/PASS -> rebase on main once 1124049e is there, land, tell lead.
- bool-slab50 16c659b511 (50 um Shell slab rule removed: +19 cases taken; gate exception gpf ba29571089c4a8f5 citing
  live/bool/mirror-union-tilted-plane-1201: live merges a mirrored half's coplanar faces across x=0, as ours, OCCT keeps
  them apart). Gate unit bool-gate-16c659b511-x8 -> chain-16c659b511.out; CHECK/PASS with only gpf + the 3 slab
  exceptions differing -> from worktree bool-slab50: fetch, rebase origin/main, land, tell lead.
- Apex fix QUEUED 1124049e. After it lands: remove worktree bool-conetip (+ vibex8 ~/agents/bool-conetip).

## Landed / queued 12-01
- Seam fix (joint rule at a cylinder's seam) c919a977; Shell slab fuse (apex angle, coincident pieces by identical
  curves, apex sedges apart per input, C++ degenerate_pcurve) d2384256 with gate exceptions SLAB_VERTEX_OFF_PLANE
  (d5cd8b8d05820322, b0c36850ebb3b255, 9f2625292f252147: OCCT's INTERNAL vertex 1.085 mm off z=0; ours 91/201/106 vs
  91/201/108, volume exact; lead 12-01 13:1x).
- Apex fix 1124049e (coaxial cones of unlike slopes meeting at an apex: no section, the apex alone; T1
  cones_apex_to_apex_of_unlike_slopes_meet_at_the_apex_alone_as_occt).
- OCCT-UNIFY-PCURVE-PI patch 38544e2300; 0038 stack; ticket BOOL-COAXIAL-HOLE-CUT (P3, with skasm's a04711 Extrude 4
  numbers, b3e73ea36d; skasm's 10 um fuzzy-retry patch kept at /root/bool-scratch/skasm-e4-retry.patch).
- P0 speed 12-01 (d715 vs 0.4.79): not bool's (qa: CLI vs CI artifact, like for like level).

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
