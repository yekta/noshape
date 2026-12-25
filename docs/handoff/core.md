# core: state

Rewritten 23:51 UTC, 12-24.
**Lead 23:3x: the v0.4.113 candidate is named (fb6ed5490a), main is open: land the fillet stack once its whole round is clean on the final code, then the gentle Fill; no deadline. vibe2 only for the land queue until qa's verdict.**
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Lead 22:5x: NO rb.sh run of mine on vibe2 until qa's verdict on the 05:00 release (DECISIONS 22:40), GCC 13 checks wait for it too. ymini for everything (ymini2 after qa's
timings); spark only for small tests, one at a time (DECISIONS; if it stops answering, start nothing there and tell the lead).
Order: the fillet stack with the one-edge corner, full checks, land (the go is given, above); then RAIL-EDGE-FILLET-ALONE,
FILL-G0-LAYOUT. If a saved document changes shape, name it and say which shape is right. A finding of qa on the release comes before everything.
**parked/core-t2red = a9ea39e380 (the draft fix): bool's gate tests that exact commit; don't rebase it or push to it.** The dock landed (479a8b793f, on the 05:00 list).

**00:15 UTC, 12-25, newer than what stands below:**
- Lead: vibe2's land queue is held until about 03:00. Queue as usual, but fetch first and use land.sh from today's main (it skips clippy on vibe2); clippy on ymini2 or spark before that.
- Stack head is now e55af3137b (a clippy warning in tight.rs fixed; the copy waiting on ymini2 has it, .stack.patch too). Spark, before that fix: features_a 70, model-core 166, model 871 passed, 0 failed; kernel running (/tmp/core-cc.log).
  Final head e55af3137b on spark: clippy without a warning, features_a 190 passed; kernel 776 passed. Only core-chain3's round on ymini2 is left (waiting for its slot at 00:24), then queue.
- Gentle Fill e413eebaac: ALL CHECKS CLEAN (parity, 34 patches 0 to look at, 0 of 3118 features differ, 0 slower than main). Left: read its times against v0.4.111 (/tmp/core-chain2.log), squash, rebase, clippy, land.sh.
- Move face turned over: parked/core-turnedface amended (the face found by its plane), clippy and 19 move_face tests green. Left: shapes over all documents, live2's angles.

## 1. The stack: branch core-stack (parked/core-stack, checked out in core-gaparc), five commits on 479a8b793f + two WIP ones (fold both into the fifth)
4f1416032f, 63290fbabc, acb7b083ed, b2603d6c4a, 6353c71e68, WIP 4114f58ffb (concave_first before OCCT only at square corners), WIP 93d38c9760 (head: work budget, MEASURING).
1 HELIX-START-ANGLE. 2 RAIL-EDGE-FILLET-ALONE at 1 mm (its 0.1 mm: RAIL-EDGE-FILLET-SMALL, P3). 3 FILLET-TIGHT-CORNER. 4 FILLET-RUN-ON-OVERCUT + FILLET-L-CORNER.
5 The bracket's corner on one side, live2's 12 cases as a test (features_a.rs a_brackets_inner_corner_is_rounded_as_in_live). No C++.
**With 4114f58ffb (binary tmp/core-s4/TI on ymini, 22:17 UTC):** features_a 190 passed; parity: no value differs from main's kept logs. First pick half (97 documents,
ymini tmp/core-s4/shp/TI-pm0.txt): 104 differ; c2-steak-mold-draft and c2-housing-draft equal main again. 7 "Ok before, Error now" (exercise-jonathan, cf-point-pattern,
clamp-guillem, c2-cov-frame-gusset: a straight edge between concave arcs, alone): main cut 1.2 to 1.7 times what the edge's length allows; live refuses it (bracket case f):
the error is right. Ok -> Ok: tori for B-spline corners as live's (knob-tim, bushing2-0-joshua, cf-mortise-and-tenon); the outline rounded on past the face with
propagation (exercise-evana, exercise-anthony). NOT LOOKED AT: Ok -> Ok faces of c2-duct-multipart, c2-rib-wrap, cf-transform-pattern, clamp-guillem.
**23:51: the budget is set and the WIPs are folded; five commits rebased on 2f67e5c52c (head 7980997ba5, pushed).** Measured over 29 documents' picks: the largest accepted corner try
took 40,058 steps at a square corner and 6,479 at another; refused ones up to 2.7 M. Budgets (MixedCorners::work in detail.rs): 240k and 60k. Not compiled yet at the time of writing.
**The whole round runs by itself on ymini2: unit core-chain3** (/tmp/core-chain3.log; step log /tmp/core-job3.log): .r1.sh (builds DM = this tree without the stack, by .stack.patch, and TI;
parity of both), .r2.sh (both pick halves, DM against TI: shp/TI-pm0.txt, -pm1.txt), .chk0.sh TI (fil1 picks, shapes of 195 documents, tools' work, times against DM and r111cli). Everything on ymini2, so times compare.
If only the stack's crates files change, write .stack.patch again (git diff origin/main..HEAD -- crates) before a rerun. Spark: clippy + features_a, model-core, model, kernel tests -> /tmp/core-cc.log (a Bash task; dies with the session).
TO READ in the picks: the slow failing ones (c2-rib-wrap face (2.4684, -16.4921, 40.2491), c2-loft-paths-guides, cf-wiring, cf-hose-routing, bracket03-mattie, c2-tpd-fillet-variable), the 7 Ok -> Error above again and no others,
the Ok -> Ok faces not looked at, "never tried" ones with .miss2.sh. Then: check doubled ticket rows (RAIL-EDGE-FILLET-ALONE stands twice on main, lines 56/57: take one out in the stack), land.sh, sha to the lead, clean up.

## 2. FILL-G0-LAYOUT, a part that can land: worktree core-gentle (parked/core-gentle, head e413eebaac, WIP commits on 2f9e3ce55c: squash them)
A Fill of position-only edges no steeper than 45 degrees bends as live's (|D3|^2 + |D2|^2 / area over the whole box) over its plain projection: 0.01 to 0.74 mm off live's on seven
synthetic triangles of 100 mm (C++, test a_gentle_g0_fill_bends_as_live), 0.4 to 3.4 in a Python model of today's fill. Two or more edges only, and not round a near conic
(off_conic > 0.04): there a bowl costs that bending nothing and the height doesn't settle (live's closed spline 0.4 to 6.6 mm off with the mesh and the rim's weight, an octagon
moves by 0.3; core-scratch/fill/uv/r2-r5.py). Those and steep rims keep today's fill; the ticket says so and stays open.
g++-13 build 0 (e413eebaac's C++). An earlier version (without the conic rule) passed all kernel, model-core and model tests but the closed spline's case, since taken out; the final one passes all (764, 165, 866). Left: core-chain2's steps, then an own land after the stack.

**Parity of the gentle Fill (GF on ymini against DB): no difference (same 2562 features and 162 models).** Left: unit core-chain2's .chkg.sh GF (patches.py, shapes, times; /tmp/core-chain2.log), then squash and land after the stack.

## 2b. New: Move face turned over (parked/core-turnedface 5ea35ccf54, on main; MOVE-FACE-ROTATE-100-NO-ERROR, P2)
A planar side rotated past its neighbour (100 degrees about its top edge) is an error, as live: the part would lie on the face's wrong side. Test move_face_rotated_past_its_neighbour_is_an_error (features_c.rs).
Tests and clippy on spark -> /tmp/core-tf.log. Before landing: shapes over all documents (no saved Ok -> Error) and live2's angles (80 to 350 degrees, asked in the relay file).

## 2c. LEFT-OUT: a pick left sharp without a word (parked/core-leftout; part of FILLET-FACE-CHAIN-VERTEX)
Unit core-lo waits for core-chain3, checks out core-leftout in core-tight5 and counts left-out picks over 195 documents (.lo.sh on ymini2, /tmp/core-lo.log). The small duct's eS,eF: the rolling balls' run-on way is the last
to work ("run on: 2 tools, 2 pieces kept", 1.716 + 0.424 mm3), the result equals eS alone (-1.9722). Live: Error; each edge alone works in ours, so the last fallback would round them one at a time.

## 3. Next
- FILLET-REFUSAL-MINUTES: TOOLS_WORK (blend_section.rs, still u64::MAX / 2) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- LEFT-OUT (part of FILLET-FACE-CHAIN-VERTEX, P2; main, v0.4.111 and the stack alike): on the synthetic duct (core-scratch/duct/duct.py, SM=1) eF with propagation, and eS + eF,
  come out Ok with only eS rounded (-1.9722 mm3): the edge picked stays sharp without a word; live: Error. Idea: after a fillet, a sharp pick whose middle still lies on an edge
  of the part (edge_middles, still_edge in detail.rs on core-leftout) makes that try an error, so the next fallback runs, the last one each edge on its own (eS alone and eF alone
  both build). FIRST the count from .lo.sh: a saved document's feature mustn't go Ok -> Error (else a ScopeRule). Which route accepts it isn't known (OCCT's own result, probably).
- RAIL-EDGE-FILLET-SMALL (P3, 0.0008 mm3). KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest (P3). IMPELLER-47-SPEED.
- Looked at 23:0x: MOVE-FACE-EXTEND was fixed 12-18 (37ad872b47), closed. Oldest open P2s of mine that are real: IMPORT-ANALYTIC, IMPORT-SPLIT-TOUCHING-LOOPS, CHAMFER-FAIL-RETRIES
  (240 ms, one fuzz document).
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
