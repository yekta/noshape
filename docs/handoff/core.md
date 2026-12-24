# core: state

Rewritten 22:57 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Lead 22:5x: NO rb.sh run of mine on vibe2 until qa's verdict on the 05:00 release (DECISIONS 22:40), GCC 13 checks wait for it too. ymini for everything (ymini2 after qa's
timings); spark only for small tests, one at a time (DECISIONS; if it stops answering, start nothing there and tell the lead).
Order: the fillet stack with the one-edge corner, full checks, land AFTER THE LEAD HAS NAMED THE 05:00 CANDIDATE (about midnight); then RAIL-EDGE-FILLET-ALONE,
FILL-G0-LAYOUT. If a saved document changes shape, name it and say which shape is right. A finding of qa on the release comes before everything.
**parked/core-t2red = a9ea39e380 (the draft fix): bool's gate tests that exact commit; don't rebase it or push to it.** The dock landed (479a8b793f, on the 05:00 list).

## 1. The stack: branch core-stack (parked/core-stack, checked out in core-gaparc), five commits on 479a8b793f + two WIP ones (fold both into the fifth)
4f1416032f, 63290fbabc, acb7b083ed, b2603d6c4a, 6353c71e68, WIP 4114f58ffb (concave_first before OCCT only at square corners), WIP 93d38c9760 (head: work budget, MEASURING).
1 HELIX-START-ANGLE. 2 RAIL-EDGE-FILLET-ALONE at 1 mm (its 0.1 mm: RAIL-EDGE-FILLET-SMALL, P3). 3 FILLET-TIGHT-CORNER. 4 FILLET-RUN-ON-OVERCUT + FILLET-L-CORNER.
5 The bracket's corner on one side, live2's 12 cases as a test (features_a.rs a_brackets_inner_corner_is_rounded_as_in_live). No C++.
**With 4114f58ffb (binary tmp/core-s4/TI on ymini, 22:17 UTC):** features_a 190 passed; parity: no value differs from main's kept logs. First pick half (97 documents,
ymini tmp/core-s4/shp/TI-pm0.txt): 104 differ; c2-steak-mold-draft and c2-housing-draft equal main again. 7 "Ok before, Error now" (exercise-jonathan, cf-point-pattern,
clamp-guillem, c2-cov-frame-gusset: a straight edge between concave arcs, alone): main cut 1.2 to 1.7 times what the edge's length allows; live refuses it (bracket case f):
the error is right. Ok -> Ok: tori for B-spline corners as live's (knob-tim, bushing2-0-joshua, cf-mortise-and-tenon); the outline rounded on past the face with
propagation (exercise-evana, exercise-anthony). NOT LOOKED AT: Ok -> Ok faces of c2-duct-multipart, c2-rib-wrap, cf-transform-pattern, clamp-guillem.
**BLOCKS THE LAND: picks that end in an error got slower**, the corner try after OCCT failed (ThirdUnpicked) works for seconds in its tools' Booleans: c2-rib-wrap face
(2.4684, -16.4921, 40.2491) 0.24 -> 12 s, c2-loft-paths-guides faces (50.4624, -89.7621, 8.0887) 0.6 -> 6.8 s, cf-wiring 2 -> 7 s, cf-hose-routing 10 -> 30 s,
bracket03-mattie 1.2 -> 3.8 s, c2-tpd-fillet-variable 0.7 -> 2.1 s (one measurement each). 93d38c9760: a corner try's Booleans share one budget (CORNER_WORK in detail.rs, with_tools_work and
TOOLS_LEFT in blend_section.rs), and a square corner that failed before OCCT isn't tried again after it. NEXT: read the measured steps, set CORNER_WORK well above the largest
accepted try, REMOVE the eprintln "work: corner" in concave_first and put the doc comment and the const back in order (it stands between them), then rebuild TI and repeat
features_a, parity and both pick halves. Also possible: refuse a lofted tool of negative volume before its Boolean (c2-loft-paths-guides' first tool, -2.7e-4 mm3); whether an
accepted fillet has one: `grep -l "volume Ok(-" ~/noshape-host/tmp/core-s4/negk/t.*` on ymini after .chk0.sh's walk (/tmp/core-keep.log here says "patched" when the traces are kept).

**Runs going on by themselves on ymini, each a systemd unit here:**
- `core-chain` (core-scratch/duct/chain.sh, /tmp/core-chain.log, /tmp/core-job.log; worktree core-tight5, still the code of 4114f58ffb, don't edit it): .tb.sh and .pick0.sh TI 0/2 done,
  .chk0.sh TI running (fil1 picks, shapes of 195 documents, the tools' work, times against DB and r111cli), then .pick0.sh TI 1/2, "## CHAIN DONE".
- `core-chain2` (duct/chain2.sh, /tmp/core-chain2.log, /tmp/core-job2.log): core-gentle's .t2.sh (kernel, model-core, model tests, builds tmp/core-s4/GF, parity) -> core-gaparc's
  .hang.sh (builds 93d38c9760 as tmp/core-s4/TC, .meas.sh: each corner try's steps, "ok" and "no", in tmp/core-s4/meas/sum; then the nine slow picks of .hang.list, DB against TC,
  420 s at most) -> core-gentle's .chkg.sh GF (patches.py, shapes, times).
- `core-cc`: clippy of 93d38c9760 on spark (.cs.sh in core-gaparc; the run on vibe2 was stopped, nothing of mine is left there): /tmp/core-cc.log. NOT COMPILED before this. If it doesn't compile, fix it in core-gaparc before core-chain2 gets to .hang.sh.
DB (main 7cca160432) is older than the dock 479a8b793f: a difference in rib rounds or their times can be the dock's.
Then: fold, rebase, doubled ticket rows, .m6.sh on the rebased branch, land.sh from core-gaparc (after the 05:00 candidate is named). Then remove core-tight5, core-gaparc, their
host copies, branches core-tightcorner, core-runon, core-tight5, core-fil3 and their parked copies, vibe2 ~/tmp/core/ref, ymini tmp/core-s4/{hang,hangq,meas,negk,TC}.
Probes: core-scratch/duct/wp.py, wq.py (a pick's edges, what it removed, new faces, main against TI), lc.py (the bracket).

## 2. FILL-G0-LAYOUT, a part that can land: worktree core-gentle (parked/core-gentle, head e413eebaac, WIP commits on 2f9e3ce55c: squash them)
A Fill of position-only edges no steeper than 45 degrees bends as live's (|D3|^2 + |D2|^2 / area over the whole box) over its plain projection: 0.01 to 0.74 mm off live's on seven
synthetic triangles of 100 mm (C++, test a_gentle_g0_fill_bends_as_live), 0.4 to 3.4 in a Python model of today's fill. Two or more edges only, and not round a near conic
(off_conic > 0.04): there a bowl costs that bending nothing and the height doesn't settle (live's closed spline 0.4 to 6.6 mm off with the mesh and the rim's weight, an octagon
moves by 0.3; core-scratch/fill/uv/r2-r5.py). Those and steep rims keep today's fill; the ticket says so and stays open.
g++-13 build 0 (e413eebaac's C++). An earlier version (without the conic rule) passed all kernel, model-core and model tests but the closed spline's case, since taken out. Left: core-chain2's steps, then an own land after the stack.

## 3. Next
- FILLET-REFUSAL-MINUTES: TOOLS_WORK (blend_section.rs, still u64::MAX / 2) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- RAIL-EDGE-FILLET-SMALL (P3, 0.0008 mm3). FILLET-FACE-CHAIN-VERTEX (P2; the duct's eS + eF with propagation leaves eF out without a word, live: Error).
- KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest (P3). MOVE-FACE-EXTEND, IMPELLER-47-SPEED.
- bool's stack carries a9ea39e380; two fillets of c2-impeller-loft fail with it ("Ansaugflansch zum Gehaeuse", "Flansch zum Stroemungskanal"): if bool asks, help find whether they run out of steps.
- Requests to live2 go at the end of /root/lead-scratch/relay/live2-c153-0750.md; none open.

## Check set on ymini2 (tmp/core-s4)
q252 holds 195 documents. DB = main of 7cca160432 (cli, par, shp/DB walks), DK = the dock branch, GP = core-dockspeed, r111cli = v0.4.111;
pk + pkdocs: qa's picks. Copies of the check scripts: core-scratch/rail. Never load env.sh over plain ssh while my own job holds the slot.

## Known
- BRITATAP-FILL-VOLUME is parked, inside live's band (core-scratch/bsurf/NOTE.txt, end).
- CHAMFER-FAIL-RETRIES: skipping a too wide chamfer's retries would save 60 ms at most and could lose one that builds.
- c2-surf-workshop-pipe: Fill end's missing vertex is the smooth tip of the inner revolved face, not the Fill (REVOLVE-POLE-VERTEX, live2).
- core-scratch/ncmp.sh <tmp folder> (over ssh, bash -s) compares two parity runs' lines, times and random ids taken out. .fin3.sh and .fin4.sh
  never write BA/n, so their own diff line fails: use ncmp.sh.

## Waiting on others
- c2-config-parts-standoffs Revolve 1 and c2-sm-rocker-enclosure-body: sketch translation (skasm).
- asm-bjr-config: Kerf Compensation 1's input (dx), Extrude 55 (bool). c2-hunting-knife f24: refetch 15-24 (live).

## How to run
- Ids: /root/lead-scratch/roster.md only. Hosts and limits: DECISIONS 7cb755fa3f, 33f87ca19e.
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host.
- Gates: model-core only: full Mac parity + model-core --lib + model --test all (f1bedcbd58). Fillet builders: also kernel tests, g++-13,
  shapes.py (096f115deb). Surface builders: patches.py over both saves. build.cpp, boolean.cpp, shell, crates/brep: bool's gate.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`;
  NOSHAPE_PARITY_SAVE=<dir> keeps the document. A T2 test "passing" in 0.00 s didn't find its models.
- Dumps: NOSHAPE_DUMP_OPS=<dir>; replay with NOSHAPE_REPLAY=<dir>/<name> and kernel crash_inputs::replay_one. Profile: NOSHAPE_KERNEL_PROFILE=1
  (core-scratch/prof.py <cli> <doc> <log>: every feature over 40 ms).
- TRAP: the Macs' cleanup takes tmp folders idle for a day: a check script must count its documents first.
- TRAP: a script that swaps a source file on a host and puts it back must `touch` it, or cargo doesn't rebuild.
- Private documents: mode-700 copies on vibe2 only, deleted after.
