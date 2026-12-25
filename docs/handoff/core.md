# core: state

Brought up to date 02:21 UTC, 12-25.
**Lead 01:45: ymini2 is open again, ONE ticket of mine at a time; ymini not yet (qa times Shells there).** Order: the fillet stack's picks and shapes, queue it; then CHAMFER-FAIL-RETRIES.
Runs waiting on spark that fit on ymini2 may move there. The land queue on vibe2 is held until the lead opens it (queue as usual, with today's land.sh; clippy on spark before it, as land.sh
skips it now). vibe2 only for the land queue until qa's verdict on v0.4.113 (a GCC 13 check there waits too). A finding of qa on the release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.

## Running now
- ymini2, unit core-chain4 (/tmp/core-chain4.log): its second ticket was still waiting for the slot at 02:20. On the host its script .chk0.sh is swapped for .r3.sh: builds TI from ccb654239f, parity
  against the kept DM log, then the picks (.r2.sh). Check first that the log shows "built TI", a new TI/cli and a parity diff: if it shows picks and shapes instead, the old code was tested.
- Then unit core-chain6 (/tmp/core-chain6.log): the stack's .chk0.sh TI (shapes, times, work lists; "## STACK DONE"), then the wide chamfer's .cp.sh a and b. One ticket at a time.
- spark: core-gaparc's .fp.sh (/tmp/core-fp.log): the new test (prints only), features_a, model-core, clippy on ccb654239f.
- Land queue on vibe2: the gentle Fill c002fe7069 and Move face bc3b547cdd, both held.

## 1. The fillet stack: branch core-stack = parked/core-stack ccb654239f (WIP on top of five commits on 2f67e5c52c), in core-gaparc, no C++
1 HELIX-START-ANGLE. 2 RAIL-EDGE-FILLET-ALONE at 1 mm. 3 FILLET-TIGHT-CORNER. 4 FILLET-RUN-ON-OVERCUT + FILLET-L-CORNER. 5 the bracket's corner on one side.
Main changed no kernel or model file since 2f67e5c52c (02:00), so checks on that base count after the rebase; git merge-tree is clean.
- **The picks of e55af3137b (02:13, both halves; before that only half 0 had been read): 37 "Ok before, Error now"** (kept: core-scratch/duct/core-worse.txt). 7 known, 2 a killed CLI on picks that failed before
  too (c2-loft-paths-guides edge (29.8283,-349.1823,11.53), c2-config-parts-nuts face (-3.0311,1.75,2.0303)). Of the other 28, 26 are the known class: a straight edge between two CONCAVE arcs
  picked alone (refused by AtConcaveArc::RunsIn before any building; main cut 1.2 to 20 times the edge's length), live refuses it: right. c2-config-parts-standoffs' circle (0,0,0.125): main's tool had no volume: right.
  **exercise-chino's face with propagation was a real loss:** the second try (the face's own edges) was refused as if picked alone. Fixed: the rule only holds without propagation. Expect 36 or fewer now, chino's "alone" among them.
- **Slower picks, the cause found:** k::with_work_counted runs a Boolean on ONE thread (ScopedWork sets the face pairs serial), and every fillet's tool Boolean was counted: the same Boolean 1.4 -> 3.9 s (bracket03-mattie),
  2.1 -> 6.3 s (knifehandle), 0.7 -> 2.2 s (loft-periodic-trim-thin). Now counted only under a bound (with_tools_work) or with NOSHAPE_WORK_TRACE. The try that rolls off at an arc had no bound (c2-config-parts-screws' faces 0.007 -> 18 to 25 s to the same error):
  60,000 steps now; the square corner's 240,000 -> 120,000 (the largest accepted took 40,058). To check in the new picks: those, c2-rib-wrap face (2.4684,-16.4921,40.2491). None of this is measured yet on the new build.
- .chk0.sh also lists MakeFillet's work (builds, spent, the largest unspent): for FILLET-FAIL-BOUND-SPEED (FILLET_WORK = 50000 in features.cpp).
- Ok -> Ok explained: knob-tim, bushing2-0-joshua, cf-mortise-and-tenon, exercise-evana, exercise-anthony. Not looked at: c2-duct-multipart faces (-226.2015,282.9761,227.3256), (-130,125,50), (-300,429.1633,325);
  c2-rib-wrap face (16.1357,4.2096,30.4602); cf-transform-pattern face (5.548,-37.5958,27.5); clamp-guillem faces (17.5,-12.5,11.25), (-27.5,-3,21.3815), (89.5,-8.5,9.7321); half 1's (96 differ), e.g. c2-config-parts-screws (1.299,-0.75,2.912) 49 -> 45 faces.
  "never tried" (cf-hose-routing, cf-wave-spring, screws, standoffs): .miss2.sh <docs> with DM/TI. One pick by itself with its trace: core-scratch/duct/core-dbg.py, core-dbg5.py (run over ssh, a few seconds each).
- The new test a_face_beside_an_inner_round_is_rounded_with_propagation (features_a.rs) only prints: put asserts in from /tmp/core-fp.log, or drop it if the synthetic bracket doesn't need the second try.
- Then: fold the WIP commit in with a real message and measured numbers, fetch, rebase, take one of the two RAIL-EDGE-FILLET-ALONE rows out of TICKETS.md, look for other doubled rows, land.sh, sha to the lead (if a saved document changes shape, name it and say which is right).
  After the land remove core-gaparc and its host copies, branches core-tightcorner, core-runon, core-tight5, core-fil3 and their parked copies, vibe2 ~/tmp/core/ref, ymini tmp/core-s4/{hang,hangq,meas,negk,TC}, ymini2 tmp/core-s4/why.

## 2. The gentle Fill (FILL-G0-LAYOUT, a part): c002fe7069, queued; parked/core-gentle
A Fill of position-only edges no steeper than 45 degrees bends as live's, 0.01 to 0.74 mm off on 100 mm triangles (0.4 to 3.4 before, in a model). All checks clean: parity, 34 patches, 0 of 3118 features differ, no feature slower than
main (against v0.4.111 only five Shells, which this change doesn't touch), kernel 777 passed after the rebase, no clippy warning, g++-13 build 0. If it fails in the queue: its commit is on parked/core-gentle, the worktree
core-gentle holds another branch now. The ticket stays open for steep rims (live's (u, v) layout isn't known).

## 3. Move face turned over: bc3b547cdd, queued; parked/core-turnedface (MOVE-FACE-ROTATE-100-NO-ERROR, closed in the commit)
A planar side rotated past its neighbour is an error, as live. All checks clean: parity no difference (2562 features, 162 models), 0 of 3118 features differ, model-core 165, model 868, clippy. If it fails in the queue: the commit
is on the parked branch; core-tight5 holds core-widechamfer now. After the land: remove both branches, ymini tmp/core-s4/{MB,MF}. live2's angles (80 to 350 degrees) are asked for in the relay file, no answer yet.

## 3b. A chamfer too wide for its faces says so sooner: core-widechamfer = parked/core-widechamfer 1d4c0b24f1 (WIP), in core-tight5, on main (CHAMFER-FAIL-RETRIES)
A plain plate, 6 mm rounded corners, top rim chamfered 7 mm: 337 ms to the error in v0.4.111 (here, one run). Two parts: (a) detail.rs `face_reach` asks whether a point is on the face from the farthest down, not for all 169: same
answer, about 70 ms; (b) features.cpp op_chamfer: no retries a hair smaller where `too_wide()`, about 120 ms. (b) could lose a chamfer that only a retry builds: keep it only if the picks show none.
spark, 02:13: kernel 776, model-core 165, model 867 passed, no clippy warning. Left: .cp.sh a and b on ymini2 (unit core-chain6; WC-cm1.5/4/12.txt, WC-diff.txt in tmp/core-s4/shp): keep (b) only if no pick over all documents is lost, else (a) alone;
then times and parity, g++-13 if (b) stays, a real commit message with measured numbers, close the ticket, land.

## 4. A picked edge left sharp without a word: core-leftpick = parked/core-leftpick b44596cdd0 (WIP), in core-gentle, on the stack's old head (part of FILLET-FACE-CHAIN-VERTEX's rest)
Synthetic duct, both edges in line at 1 mm, or either with propagation: Ok, 13 faces, -1.9721 mm3, only the slanted edge rounded. Live refuses these picks; each alone is -1.9732 / -2.0782 in live, so both should give about -4.05.
`none_left` (blend_section.rs) now stands at every way out of `sections` and, with `one_after_another` (detail.rs), after OCCT's result. **It still doesn't fire** (spark, 02:13), although the picked edge's volume isn't cut.
The result comes right after "run on: 2 tools, 2 pieces kept", so from that branch's blend_direct. Next: print in none_left the middles, and the edges near (-0.09, 0.067, 0.05) m with their distances: either the edge is
no longer there exactly (then what is?), or the test is wrong. Then asserts in a_lips_round_stops_where..., the count over all documents (core-scratch/duct/lo.sh; needs core-tight5 free), the usual round, no saved Ok -> Error (else a ScopeRule).

## 5. Next
- FILLET-REFUSAL-MINUTES: a bound for every tool Boolean (blend_section.rs tools_boolean; TOOLS_WORK is gone; a bound makes them run on one thread, 3 times as long, so weigh that) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- Oldest open P2s of mine that are real: CHAMFER-FAIL-RETRIES (3b); IMPORT-ANALYTIC and IMPORT-SPLIT-TOUCHING-LOOPS were already fixed on main and are closed. P3: RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. IMPELLER-47-SPEED.
- The draft fix is on main (b1c61bcf6c, was parked/core-t2red a9ea39e380). If bool asks about c2-impeller-loft's two fillets ("Ansaugflansch zum Gehaeuse", "Flansch zum Stroemungskanal"): find out whether they run out of steps.
- Requests to live2 go at the end of /root/lead-scratch/relay/live2-c153-0750.md; one open (Move face Rotate angles).

## Check set on ymini2 (tmp/core-s4; ymini has the same q252, pk, pkdocs, r111cli)
q252 holds 195 documents, r111cli = v0.4.111, pk + pkdocs: qa's picks. Copies of the check scripts: core-scratch/rail. Never load env.sh over plain ssh while my own job holds the slot.

## Known
- BRITATAP-FILL-VOLUME is parked, inside live's band (core-scratch/bsurf/NOTE.txt, end).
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
