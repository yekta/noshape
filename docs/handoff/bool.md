# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-11 00:0x UTC.

## RESUME HERE (12-11 00:0x UTC): Shell stack re-land QUEUED 48ffe92f; next = real-doc Boolean/Shell diffs
- QUEUED 48ffe92f (worktree bool-gpf, branch bool-reland; 6 commits): revert of the revert 539d44beca (the Shell
  stack), seed 345 merge back, gpf Shell 3, known-shells cleanup, cli-fillet2-segv Shell 2 guard (removes_a_cavity,
  pin kernel_robustness::fillet2_segv_shell2_fails_and_shell3_shells_as_live), and the mac/win fix (below).
  Evidence: CI 48652151485 (dispatch on bool-reland at e1043d5d89) green on Linux, macOS, Windows; each Test job's log
  checks out e1043d5d89 (a dispatch passes ref '' = the run's sha; only the 3-hourly schedule uses tag last-green).
  Gate e1043d5d89 (vibe2): 0 new; replay differing 85 -> 83; shells 3 (main 8); suite 157 -> 157; crate tests pass;
  CHECK = knurls only. ymini2 (no-FMA): disc-boss e2e ok, kernel 683/0, kernel_robustness 73/0.
- When it lands: qa reruns cli-fillet2-segv (Shell 2 Error as live, Shell 3 Ok, Fillet 5 Ok) and cli-shell-gpf
  Shell 3 on that green (qa messaged 00:01; if qa hasn't answered, a REQUESTS/TICKETS row). Close ticket
  SHELL-DISC-BOSS-CI-MAC-WIN. Remove worktree bool-gpf by exact path and vibex9/vibe2 ~/agents/bool-gpf target;
  branches bool-reland, bool-fs-fix, bool-1223fix-pre-rebase on origin can go.
- THE MAC/WIN FIX (e1043d5d89, shell.cpp by_slabs after the loop): macOS/Windows builds (-ffp-contract=off, no FMA;
  the release's flags) unify the OCCT common's 186 slab pieces of seed 117's disc+boss into 33 faces with a seam edge
  of the r 4.0546 fillet cylinder (axis x at y -6.09 z 3.66, top x 6.09..6.35) in 3 faces (InvalidMultiConnexity);
  Shell fell back to the split, 177 faces. Now: an invalid unify gets ShapeFix_Shape + unify again (lin 1e-7, ang
  1e-10), kept when valid and within 1e-5 of the split's volume (28 faces, 4278.1289 = Linux), else the split.
  ShapeFix alone gave 29 valid. Linux never takes the branch here (its unify is valid).
- SHELLS_KNOWN: the gate says abf39e20 is now as OCCT's; kept (lead's timing-only ruling: it crosses the 30 s budget
  on a loaded host).
- Macs: ymini/ymini2 build with -ffp-contract=off (env.sh CFLAGS/CXXFLAGS) against the no-FMA OCCT
  (~/noshape-host/occt; old FMA build = occt-fma, drop when nobody needs it). Mac scripts ~/noshape-host/bool-keep:
  tfix.sh (e2e shell + kernel + kernel_robustness), up.sh (disc-boss with NOSHAPE_SHELL_DEBUG), tcr.sh, te2e.sh.
  bool-mt (the Mac tree) = 996feeb8a4 + the fix uncommitted; probes saved /root/bool-scratch/unify-probe.diff.
- Cleanup owed: vibex9 ~/agents/bool-keep/fs/*, ~/tmp/bool/fs.

## NEXT (lead 12-11 00:0x): live-vs-ours Shell/Boolean doc diffs, real documents first
- IN FLIGHT (12-11 00:1x): unit bool-pdiff (worktree bool-pdiff at 8daa5c1944) runs vibex9 pdiff.sh on c2-fan-blade-sweep,
  c2-gamma-imported, c2-wire-clip-imported, c2-curve-pattern-composite -> /root/bool-scratch/pdiff.out ("DBG-DONE");
  read its "first difference" lines, pick the largest real-doc Boolean diff left.
- PARITY DIFFS (core's run /root/core-scratch/pall-base.cmp; rerun on the current green first): fan-blade Boolean 2
  (56/139/84 vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0
  mm3), curve-pattern Curve pattern 1 (0.016 mm3). cf-surface-pattern SP3 stays parked (nurbs x sphere = OCCT's).
  Worktree bool-pdiff; probe via vibex9 agents/bool-keep/pdiff.sh <docs> (NOSHAPE_PARITY_ONLY) ->
  /root/bool-scratch/pdiff.out.
- Then the fuzz shells vs live (live2 captures /root/onshape-research/live/bool/shell-gate-1210/): 8b2df1c3 (ours one
  vertex more at the countersink's seam; extending cylinders_on_one_frame to cones made it worse), f815832c (neither
  as live: ours 0.65 mm3 short in 7 small faces).
- Then: J (feature_add runs the dialog's steps in order, P2 REMOVE-GIVEN-DIRECTION-SCOPE), the shell sweep (44 seeds),
  large fillet/chamfer seeds (942, 1073, 853, 575). Older detail: the archive's 12-11 section.
- Pending docs: SCORE row from /root/lead-scratch/bool-share/<date>*.txt (every 2 days 03:10 UTC on vibe2).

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
- Gate: a copy of the tree's tools/bool/gate.sh run with `<sha> --host vibe2` (env GATE_HERE=<wt>/tools/bool) as a
  systemd-run unit bool-gate-<topic> -> /root/bool-scratch/gate-<topic>.out ("GATE DONE rc N"; rc 3 = VERDICT CHECK,
  knurls not run, accepted). One gate at a time. Exceptions: tools/bool/gate-host.py REPLAY_EXCEPTIONS (case hash -> reason citing a live capture; lead
  approves). Cached TSVs compare: ssh vibex8 'cd ~/agents/bool-gate && python3 bin/gate-host.py cmpfiles <a> <b>'.
- T1s: bool_patterns:: on vibex8 (agents/bool-keep/bpat.sh; "rc 0" + "test result: ok"); Mac kernel + brep crate tests
  before land.sh when the Mac slot is free.
- Land: `git diff --stat $(git merge-base origin/main HEAD) HEAD`; `git diff --name-only origin/main HEAD | xargs touch
  -c`; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`. Never poll --status. Handoff edits land alone (docs-only,
  own worktree).
- Hosts (vibex8 gone 12-09): gates on vibe2 (`free -g` >= 15 GB first; the land queue is there too), crate tests and
  probes on vibex9 (`NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`),
  Mac runs from bool-mt via `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash
  /Users/yekta/noshape-host/bool-keep/<s>`. Older vibex8 paths below moved with the corpora to vibe2/vibex9. Long runs
  as systemd-run units. Delete probe / A-B binaries after use. Agent ids only from /root/lead-scratch/roster.md.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay NOSHAPE_BOOL_CORPUS=<dir>
  bool_replay::bool_corpus_replay --ignored (prints each case's path and decline).
