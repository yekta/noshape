# core: state

Rewritten 21:24 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Lead 21:0x: spark is closed until the lead says so, start and retry nothing there. The stack's tests and checks on ymini (ymini2 after qa's timings).
Order: the fillet stack with the one-edge corner, full checks, land AFTER THE LEAD HAS NAMED THE 05:00 CANDIDATE (about midnight); then RAIL-EDGE-FILLET-ALONE,
FILL-G0-LAYOUT. If a saved document changes shape, name it and say which shape is right. A finding of qa on the release comes before everything.
**parked/core-t2red = a9ea39e380 (the draft fix): bool's gate tests that exact commit; don't rebase it or push to it.** The dock landed (479a8b793f, on the 05:00 list).

## 1. The stack: branch core-stack (parked/core-stack, checked out in core-gaparc), five commits + a WIP one (fold it into the fifth)
1 HELIX-START-ANGLE. 2 RAIL-EDGE-FILLET-ALONE at 1 mm (its 0.1 mm: RAIL-EDGE-FILLET-SMALL, P3). 3 FILLET-TIGHT-CORNER. 4 FILLET-RUN-ON-OVERCUT + FILLET-L-CORNER.
5 The bracket's corner on one side, live2's 12 cases as a test (features_a.rs a_brackets_inner_corner_is_rounded_as_in_live).
Same code, uncommitted, in core-tight5 (the runs' worktree). No C++.
**First pick half (97 documents, old commit 5) read:** gains on 15 documents (Error -> Ok). 7 "Ok before, Error now" (exercise-jonathan, cf-point-pattern, clamp-guillem,
c2-cov-frame-gusset: a straight edge between concave arcs, alone): main cut 1.2 to 1.7 times what the edge's length allows, into the part; live refuses it (bracket case f):
the error is right. Ok -> Ok changes: tori for B-spline corners as live's (knob-tim, bushing2-0-joshua, cf-mortise-and-tenon), and with propagation the outline
rounded on past the face (exercise-evana, exercise-anthony; main left it sharp). WRONG: drafted corners came out in splinters (c2-steak-mold-draft, c2-housing-draft), and
c2-loft-paths-guides got slow (0.8 -> 9 s, one pick hangs > 120 s, an Error in main).
**So the WIP commit:** concave_first before OCCT only where every concave edge ends square on a plane (MixedCorners::ThirdUnpickedSquare), after the refusals; elsewhere
only after OCCT failed, as in commit 4.
**Runs going on by themselves (ymini, core-tight5, output /tmp/core-tick.log):** the job named ".pick.sh TI 1/2" was swapped in the queue for .m8.sh (fillet tests), .bld4.sh (new TI
binaries, parity against main) and .pick0.sh TI 0/2; then .chk0.sh TI (fil1 picks, shapes, tools' work, times against main and v0.4.111); then .pick0.sh TI 1/2.
Full pick results: ymini tmp/core-s4/shp/TI-pm0.txt and TI-pm1.txt (WORSE / DIFFERS lines). Read them: steak-mold, housing-draft and loft-paths-guides must equal main again.
Then: rebase, doubled ticket rows, .m6.sh once more on the rebased branch, land.sh from core-gaparc. Then remove core-tight5, core-gaparc, their host copies, branches
core-tightcorner, core-runon, core-tight5, core-fil3 and their parked copies, vibe2 ~/tmp/core/ref.
Probes: core-scratch/duct/wp.py, wq.py (a pick's edges, what it removed, new faces, main against TI), lc.py (the bracket).

## 2. FILL-G0-LAYOUT, a part that can land: worktree core-gentle (parked/core-gentle, one WIP commit on 2f9e3ce55c)
A Fill of position-only edges no steeper than 45 degrees bends as live's (|D3|^2 + |D2|^2 / area over the whole box) over its plain projection: 0.003 to 0.8 mm per 100 mm off
live's in the Python study, today 0.4 to 3.4. Steeper ones stay as they are (live's own layout isn't known; notes: core-scratch/fill/NOTES-1221.md, end).
C++ in fair_g1_fill (`gentle`, `thirds`), test a_gentle_g0_fill_bends_as_live (seven triangles against live's points). NOT COMPILED YET: .t1.sh waits in ymini's queue,
/tmp/core-gentle-t1.log. Then: g++-13 on vibe2, all kernel and model tests, parity, patches.py, shapes.py, feature times; own land after the stack, own ticket text
(FILL-G0-LAYOUT stays open for steep rims). A single closed edge now goes this way too: check it against live's D (fill-algo-1210).

## 3. Next
- FILLET-REFUSAL-MINUTES: TOOLS_WORK (blend_section.rs, still u64::MAX / 2) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks: c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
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
