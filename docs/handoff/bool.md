# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-17 17:18 UTC.

## RESUME HERE (12-17 18:47 UTC): family commit 158529542e GATING (gate-v4 "fam", vibe2, started 18:44)
- Commit 158529542e (bool-batch, on origin/main f1970b6a93; 4 cpp files): plane_normal + thin ring as a disc; slab fuse
  >= 64 slabs: ours (only when rust_boolean_on) else fuse_tree two at a time (never OCCT's serial one fuse); < 64: tree
  fallback; by_slabs_retried: PLAIN FIRST, overshoot (every simple slab from 0.25 t outside, depth 1.25 t) only when the
  plain fuse was done, a free-form face had a simple slab, and a later step failed (1b21da33's common); retry skips ours.
  Work bound SLAB_WORK 4.5 M steps (ScopedWork round both attempts; fuse_tree shares it with its OSD workers through
  WorkBudget::shared/stop, first failing pair stops the level; quick_boolean runs ours outside the bound: rayon makes
  its per-thread count vary). Probes (tests/shell.rs) uncommitted: /root/bool-scratch/probes-1850.diff; whole WIP
  before commit family-wip-1850.diff. Gate out: /root/bool-scratch/gate-fam.out (ends "== GATE DONE rc N").
- Overshoot-first was dropped: it changes the wall where a kept face meets the free-form one at a concave edge
  (2286404a 48 faces 17426.664 vs plain 47 / 17426.693; 1b21da33 likewise has B-spline 60.439 + 2.29 where live has
  61.629 + plane 1.428). Pre-checking each free-form slab's own common doesn't separate them (0 in both). Fuzzy common
  (1e-5..1e-3 mm) fails too.
- x86j (vibe2, overshoot-first, CPU budget only): 1b21 OK 10.8 s; 2286404a 10.5 s (changed, see above); bf37be35
  fails 37 s (past the budget); 0f8ff1a9 5.1 s, 34128ac8 7.3 s, ca43c447 2.8 s fail.
- x86m5 (vibe2 load 40-60, the commit): 1b21 OK 21 s wall, 3.49 M steps, 16.7 s of the 30 s thread-CPU budget left;
  2286404a OK 47 faces 14 s 1.88 M; bf37 REFUSED at the bound 28 s (was 5.63 M, 5.4 s budget left, unbounded);
  0f8 fails 4.3 s, 34128 1.9 s, ca43 2.4 s; 1b21's picks at 0.5 mm refused at the bound 24 s, at 0.1 mm fail 1.5 s.
  Mac vs13: 1b21 5.7 s, 3.43 M steps (OCCT-only mode 6.2 M before the rust_boolean_on guard).
- LIVE (live/bool/shell-fuzz-1217 timing): Shell 1 on 1b21da33 regenerates in 22-24 ms server time (27 ms at 0.5 and
  0.1 mm); 1b21's picks at 0.5 mm OK 73 faces 15544.014 mm3, at 0.1 mm OK 84 faces 3170.947 mm3. Lead 18:2x: fast
  refusal is a stopgap; P1 ticket per refused member with live's numbers. live2 capturing bf37 (faces 21+22, 0.5 mm)
  and 34128 (face 22, 0.1 mm) on the 1b21 import (REQUESTS "bool 2026-12-17 18:25"), section "bf37 / 34128".
  0f8ff1a9 / ca43c447 are other bodies, not cleared for live (decision for the lead).
- LEAD 18:4x (answers): 0f8ff1a9 / ca43c447 by SOURCE: from a synthetic set we generated (shell-fuzz etc.) -> cleared,
  send to live2; from a private doc (hat8/hat15/hat15b/dock) or a user file -> never live, P1 with our numbers marked
  "no live capture: private source". Corpus has no manifest (vibe2 ~/agents/bool-corpora/shellcorpus/cases, 12-06
  06:5x, same bodies' family): trace where the shellcorpus was dumped from (handoff archive / git log of the dump
  tool) before deciding. Also ticket: P1 SPEED 1b21 5.7 s Mac vs live 23 ms (doesn't hold the land); check the Shell's
  progress row shows during a 28 s refusal. ADD A T1 pinning 1b21's slab work steps within +-10% of 3.46 M (bound
  4.5 M, 22% headroom): expose the count like last_section_work (boolean.rs:405 / ffi.rs:817: a last_slab_work()
  set at the end of by_slabs_retried), case brep needs a home in the repo (1b21 is synthetic: allowed; 70 KB); measure
  its debug-build time (T2 if slow). Land it with or right after 158529542e.
- NEXT: gate (background wait was on gate-fam.out) -> land 158529542e (touch -c diff files, land.sh unit, probes out);
  T1 above; tickets: P1 per refused member (bf37, 34128 with live2's "bf37 / 34128" numbers when they come; 0f8, ca43
  per source rule), P1 1b21's picks at 0.5 mm (live 73 f, 15544.014) and 0.1 mm (live 84 f, 3170.947), P1 speed;
  then speed: ours declines the 96-slab fuse late (1.3 s Mac / 4.3 s x86; brep arrange.rs "a non-manifold result").
- Tickets filed (810e703e6c): SHELL-LIP-BEHIND-REMOVED-FACES (P2, the 17 mm3 lip), SHELL-TWO-VALENT-VERTEX (P2,
  17488d26: do after the family). Then SLAB-REDO-NEAR-EMPTY.
- Repro: Mac bool-mt .vs6.sh (1b21 debug + laps, ~80 s incl build); x86 bool-batch .x86c.sh (6 family cases with cpu
  times) on vibe2 or vibex9 (both slot-congested 17:00: check queue); .x86d.sh = shell_case_slab_pairs with
  NOSHAPE_PAIRS_OCCT (probe; its "BAD" pairs were 1e-6 volume noise). Family members other than 1b21/ea88/8690 only on
  vibe2/vibex9.
- Worktrees: bool-batch (0e346e3a landed + uncommitted: family WIP, probes shell_case_vs_occt / slab_pairs /
  small_faces / slab_fuse_bisect, scripts .cmp/.pairs/.small/.dbg/.bis/.exp/.shp.sh), bool-bench (landed: remove),
  bool-quad (scan + probes), bool-mt (Mac), bool-bisect, bool-boolfail, bool-gate-base, bool-boolfail-gate.
- qa: delete-crash-topo-1217 SKIPPED in live (no live counts for Part 5); for live's answer on one feature cut a minimal
  repro with picks as geometry.
- Then: SLAB-REDO-NEAR-EMPTY P2 (probe /root/bool-scratch/nearempty-probe.diff), edge-section stage 1b, rim_chamfer_cut's
  tool built directly. OPTION 2 (octree pocket pruning) DROPPED 09:56 (diff /root/bool-scratch/prune3.diff). Shell 5
  direct walls dropped (a general offset). Chain on hold: /root/bool-scratch/shell5-chain3.diff.
- TOOLS: one corpus case: NOSHAPE_BOOL_CORPUS=<dir> brep_replay::brep_corpus_replay; a doc's features:
  NOSHAPE_SAVED_DIR=<dir> regen_profile::saved_documents. Mac: NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash
  <script> from bool-mt (write only under ~/noshape-host). Shell corpus: vibe2 ~/agents/bool-corpora/shellcorpus/cases
  (face numbers from 0). Live STEPs of 3 fuzz cases: /root/bool-scratch/live-steps.

## Earlier (12-13 14:0x UTC): 1663 stack LANDED
- LANDED: f19e627a (599 + Windows heal) as 6a861201 10:45; volume switch 3a1d4b39 (df314786c2). Worktrees bool-winprobe/
  winfix/599/volume, branch bool-winprobe, host copies removed (winfix probe diff /root/bool-scratch/bool-winfix-probe.diff).
- 1663 + 2115 + tolerance retry LANDED (c2fa9d2431, b3562394cf, 06ef6465e5); worktree bool-1663, vibe2 bool-1663-gate
  and ~/tmp/bool/shf removed. Was QUEUED 88ddf506 (12:28, bool-1663; lead: no re-gate). Gate PASS rc 3 (replay 4911->4910,
  models 157 = main, shells 2 vs main 3: abf39 now = OCCT). The -1 (shfall 7c92b1d0) = the retry re-running OUR Boolean at
  fuzzy 5e-7: ours declined there, last path read "declined" (in the app: OCCT fuzzy replaced ours). Fixed: keep_tolerances
  only when last_boolean_path() != "rust" (Mac: case taken again, T1 tolerance_growth ok); + clippy literal in kernel_robustness.
  AFTER IT LANDS: remove worktree bool-1663 + vibe2 ~/agents/bool-1663-gate; vibe2 ~/tmp/bool/shf (case + binary k) delete.
- 767df955 CLOSED (box, 10:22): three stacked layers, the third not ours to derive. (1) section 1072 vs input edge
  [46,61] 4.47 um apart (TWOFIX: section split reach max(band)). (2) then non-manifold: at each corner arg 3's cylinder
  face 21 and arg 5's B-spline face 36 (NOT one surface: 0.25 mm apart elsewhere) bound the same triangle (pieces
  48/82, same 3 edges, each 1.4 um off the other's face); each classed inside the other's solid, both dropped
  (LENSFIX: keep one -> taken). (3) then ours 342 F/797 E/465 V, 13430.504 mm3 vs OCCT 350/789/449, 13430.002: at 8
  of 16 corners (x 13/14/26/27 mm, y +-20, z +-8) OCCT keeps a small piece of arg 10/22/23/26's Face0 and merges our
  4.2 um vertex pairs into 12-26 um vertices; we bound that 0.5x0.5x0.25 mm corner by the other tool's surface (0.25
  mm off) -> +0.0625 mm3 each. Keeping the other lens piece moves 0.01 mm3 only. No live value (bool-corpus).
  Probe diff /root/bool-scratch/bool-mt-probe-767d-lens.diff (TWOPROBE, NMPROBE/NMPIECE/NMSURF, TWOFIX, LENSFIX);
  bool-mt .probe-two.sh on ymini; dumps ymini ~/noshape-host/bool-keep/lensout + /root/bool-scratch/lensout.
- FAN-OFFSET-SLIVER CLOSED again 12-13 10:26 (lead's box): live's 4 extra 0.7 um edges are Parasolid's placement
  of a near-tangent meeting, 46 deg round the R4 circle from ours and OCCT's; no rule yields it (TICKETS row). Case:
  vibe2 ~/tmp/bool/fan/one (recorded with NOSHAPE_RECORD_BOOLEANS on a parity run, NOSHAPE_PARITY_ONLY).
- GAMMA-2UM-ROUND-SNAP CLOSED 12-13 10:35 (lead's box): live's snap of the lower round onto the upper's surface (2.5 um,
  inside the STEP's 5e-6 uncertainty) is Parasolid's tolerant merge; OCCT's fuzzy 5e-6 (+68 mm3) and unify linear tolerance
  (no change) don't give it (TICKETS row). Probe: /root/bool-scratch/bin/usdtol.cpp (link: g++ 15, --start-group libTK*.a);
  bool-mt brep_replay.rs SHOW_OCCT prints OCCT's unified counts; cases vibe2 ~/tmp/bool/gam/{one,fz}.
- BOOL-COAXIAL-HOLE-CUT CLOSED 12-13 12:5x (box): four stacked near-tangent layers, each a ~2 um reach past ours (TICKETS
  row has them). Linux OCCT leaves Part 3 whole at fuzzy 0..5e-6 (serial/OBB too), 9/21/14 at 1e-5; Mac right. Probe diff
  /root/bool-scratch/bool-mt-probe-coax-layers.diff (ARCMID, ANAEE/ANAEE10 section-edge reach, DUMPFACE/CYCPROBE region
  dump), script /root/bool-scratch/probe-coax.sh, OCCT probe /root/bool-scratch/bin/cutfz.cpp (fuzzy list; SERIAL/OBB/GLUE).
  Cleanup: vibe2 ~/tmp/bool/coax (ops binary, rec/, one/, faces, cutfz), ymini ~/noshape-host/bool-keep/coax + shf.
- TANGENT-SECTION-MARCH CLOSED 12-13 13:1x (box; TICKETS row): ours traces OCCT's 4 curves only with the tangent gate
  at 1e-4 (now 1e-2), then the pair still has a 4 mm section along the housing's top edge (the along-edges class): two
  lead rules for one pair. Case ymini ~/noshape-host/bool-keep/tan/one (5fc7ca84cdc683ec; its Boolean: ours 19/53 vs
  OCCT 15/43 unified, the app's path rust = live at that feature); vibe2 ~/tmp/bool/tan (rec/, delete when done).
  Probe scripts /root/bool-scratch/.probe-tan{,2,3}.sh, diff /root/bool-scratch/bool-mt-probe-tan.diff.
- TANGENT-SECTION-MARCH: lead 12-13 13:2x "keep it closed".
- NEXT (lead 12-13 14:0x): real-document Shell speed. RANKING DONE (shellrank.py: feature_list regen_ms + NOSHAPE_SHELL_DEBUG
  paths over qa's 190 + 8 private docs, /root/bool-scratch/shellrank.txt): real docs have NO hang / OCCT fallback; slowest
  impeller "Shell Gehäuse" 3.0 s vs live 29 ms (only 0.55 s in its quadrics path: the rest is outside the path timer,
  pre-checks in op_shell_solid_unbudgeted or ops-side), rings Shell 1 2.1 s (quadrics 1.25 s, no live time),
  parting-line 0.44 s (live 13), snap-hook 0.38 s (live 6); vibex9 ~3x loaded. IN FLIGHT: Mac release re-time, unit
  bool-shtime-mac (bool-mt reset to main c2fa9d2431, probes saved /root/bool-scratch/bool-mt-probe-1213-1330.diff),
  script ymini ~/noshape-host/bool-keep/shtime-mac.sh -> /root/bool-scratch/shtime-mac.out (3 runs each: Shell rows ours
  vs live + path times; outputs ymini ~/noshape-host/tmp/bool-sh/). Then profile where Gehäuse's 2.5 s go (Mac sample or
  laps around the pre-checks), fix, then rings Shell 1. Bar = live/OCCT result, gate unchanged, one-gate box.
- Fail chain PARKED (lead 12-13 14:0x): TICKETS SHELL-SLAB-FAIL-CHAIN (class breakdown, parallel-fuse numbers). Revisit
  (b) = by_quadrics collapsing-fillet trimming after the real-doc speed, with live2 STEP captures of cli-draft-hang Shell 4
  and cli-shell-gpf Shell 3. Tools: vibe2 ~/agents/bool-keep/kbin-sh (release kernel tests, main), shprobe.sh,
  slabstat.sh, slabfail.sh; dumped Shells vibe2 ~/tmp/bool/shc; fuse probes ~/tmp/bool/fusepairs, fuseall(p).
  Sweep rerun with Shell times: vibe2 ~/tmp/bool/ssw (1135 Shells: 271 slabs, 14 FAIL, 69 >= 1 s, worst 32 s).
  Cleanup when done: vibe2 ~/tmp/bool/{tan,coax,shc,ssw,tl4,sr*}, kbin-sh; vibex9 ~/tmp/bool; ymini bool-keep/tan.
- Recording a doc's Booleans: copy the gate's ops test binary (vibe2 ~/agents/<wt>-gate/target/release/deps/all-* that
  lists parity::parity_models), run NOSHAPE_PARITY_MODELS=/home/ngyekta/parity/models NOSHAPE_PARITY_ONLY=<doc>
  NOSHAPE_RECORD_BOOLEANS=<dir> <bin> parity::parity_models --exact --ignored --nocapture --test-threads=1; replay with
  the kernel all-* (brep_replay::brep_corpus_replay, NOSHAPE_BOOL_CORPUS=<dir>). Delete the copied binaries after.
- 842/1813/1833, "an internal face", "two edges" CLOSED (tables under Parked).
- Probe tree bool-mt (never land): main + core's dump-hook patch + crash_inputs probes + the 767d probe; older diffs
  /root/bool-scratch/bool-mt-probe-{1663-2729,twoedges}.diff. Crate tests on ymini (lead); gates on vibe2.

## NEXT (lead 12-11 00:0x): live-vs-ours Shell/Boolean doc diffs, real documents first
- 12-11 01:04 pdiff.out on main: first differences unchanged (fan-blade/gamma/wire-clip Boolean 2 = held P3s
  BOOL-FAN-OFFSET-SLIVER-EDGES, BOOL-GAMMA-2UM-ROUND-SNAP; curve-pattern CP1 0.016 mm3, not a Boolean). IN FLIGHT:
  unit bool-pdiff2 (pdiff2.sh: every differing feature) -> /root/bool-scratch/pdiff2.out, queued on vibex9's slot
  since 01:06. DONE 04:10: only the held P3s (fan-blade/gamma Boolean 2) + curve-pattern CP1 (not a Boolean).
- PARITY DIFFS (core's run /root/core-scratch/pall-base.cmp; rerun on the current green first): fan-blade Boolean 2
  (56/139/84 vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0
  mm3), curve-pattern Curve pattern 1 (0.016 mm3). cf-surface-pattern SP3 stays parked (nurbs x sphere = OCCT's).
  Worktree bool-pdiff; probe via vibex9 agents/bool-keep/pdiff.sh <docs> (NOSHAPE_PARITY_ONLY) ->
  /root/bool-scratch/pdiff.out.
- Fuzz shells 8b2df1c3 / f815832c: already as live on main (07b0278ee8, 731bd56c51).
- J QUEUED 70d98d11 (12-11 19:34): feature_add runs a Remove / Intersect given without booleanScope in the dialog's
  steps (selections on defaults, operation, rest); e2e a_remove_given_a_direction_that_misses_keeps_the_merge_scope_
  of_the_add; ops e2e 379/379 (vibe2). Wider staging (any op) broke the collar-New and mirrored-disc tests. After it
  lands: rm local worktree bool-j + vibe2 ~/agents/bool-j.
- NEXT: done 12-12 (shell sweep sent to live, fixes in RESUME; big seeds judged). Now the lead's 12-01 NEXT ranking.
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
- "two edges leave a vertex in one direction" CLOSED as left to OCCT (lead 12-13 09:0x; 767d after its box). 12 gate
  cases (gate TSVs), each a micrometre misfit, no common fix:
  | cases | cause | OCCT |
  | 11cc9211, dbc28f46 (bool-corpus fuse 1+4) | collinear input edges unsplit: a tol 8.7e-6 vertex 2.6 um off the chord | 0.57 s |
  | 2e097bff, 93930979 (parity56 fuse 1+1) | vertices 14 um apart unmerged, one tol 5.2e-5 | 3 ms |
  | 767df955 (fuse 1+101) | section vs tolerant edge, a B-spline/cylinder lens, OCCT's corner choice (RESUME) | 11.3 s |
  | ce16a730 (shfall fuse 1+42) | two sections ending 3.9 um apart; next "a point near two vertices" | 3.8 s |
  | 760a83ca (shfall fuse 1+25) | degenerate-edge pieces at a B-spline pole | 9.4 s |
  | 1ba3f24a, f516559d (fuse 1+40) | vertex tol 1e-4; OCCT invalid | 2.5/3.9 s |
  | 32069af5 (parity56 cut) | 1 um arc vs a long arc on a cylinder | 27 ms |
  | 711ad742 (cut) | section arc 1.6 um off an input arc's end | 23 ms |
  | fcc67670 (cut) | B-spline faces 2+3 (not probed) | 0.79 s |
- "an internal face" CLOSED (lead 12-13 08:4x): its 2 cases (corpus6 addb9a14, corpus2 b2511301, one fuse of 72 tools,
  internal faces in tools 10 + 22) decline next on "a tolerant input" (vertices to 2.1 mm) with them stripped; OCCT's
  result invalid in both.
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
