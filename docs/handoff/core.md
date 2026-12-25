# core: state

Rewritten 01:21 UTC, 12-25; brought up to date 01:32.
**Lead 01:20: "Until qa's release checks on the Macs are done: your running Move face parity on ymini may finish, start nothing new on either Mac."** spark stays open for small tests, one at a time.
Lead: vibe2 only for the land queue until qa's verdict on v0.4.113 (a GCC 13 check there waits too); that queue is held until about 03:00: queue as usual, fetch first, land.sh from today's main,
clippy on spark (or ymini2 once the Macs are free) before it, as land.sh skips it now. A finding of qa on the release comes before everything.
Order: the fillet stack once its round is clean on the final code (if a saved document changes shape, name it and say which shape is right), then the oldest open P1/P2 tickets.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes <host> <core-name>. Kept data: ~/keep/core.

## Running now (nothing else of mine runs or waits on a Mac)
- Land queue on vibe2: Move face bc3b547cdd (QUEUED 01:24), behind the gentle Fill.
- spark, both waiting behind skasm's job: the left-out-edge test (core-gentle, .lp.sh; /tmp/core-lp.log), then the wide chamfer's tests and clippy (core-tight5, .wc.sh; /tmp/core-wc.log).
- Land queue on vibe2: the gentle Fill c002fe7069 (QUEUED 00:59, checked once the hold ends).

## 1. The fillet stack: branch core-stack = parked/core-stack e55af3137b, checked out in core-gaparc, five commits on 2f67e5c52c, no C++
1 HELIX-START-ANGLE. 2 RAIL-EDGE-FILLET-ALONE at 1 mm. 3 FILLET-TIGHT-CORNER. 4 FILLET-RUN-ON-OVERCUT + FILLET-L-CORNER. 5 the bracket's corner on one side, live2's 12 cases as a test.
- Done on this head: clippy without a warning, features_a 190, kernel 776 (spark); before the clippy fix model-core 166, model 871. **Parity on ymini2: no difference** (DM = main without the stack, TI = with it:
  2562 features and 162 models match in both; the one extra line is a print artefact).
- NOT DONE: the picks, shapes and times. They were waiting for ymini2's slot, never started; I took them out of the queue at 01:21 (units core-chain3 and core-lo stopped).
  **When the Macs are free:** `systemd-run -q --unit core-chain4 -E HOME=/root -E PATH="$PATH" -E TERM=xterm bash /root/core-scratch/duct/chain4.sh` -> /tmp/core-chain4.log, ends "## CHAIN4 DONE". It runs .r2.sh (both pick
  halves, DM against TI: ymini2 tmp/core-s4/shp/TI-pm0.txt, -pm1.txt), then .chk0.sh TI (fil1 picks, shapes of 195 documents, tools' work, times against DM and v0.4.111). The binaries DM and TI are built; if the folder
  was cleaned (idle a day) run .r1.sh first. If crates change: write .stack.patch again (git diff origin/main..HEAD -- crates, on the same base).
- TO READ in the picks: "Ok before, Error now" only at the 7 known ones, where main over-cuts 1.2 to 1.7 times and live refuses (exercise-jonathan edge (60,45,0), faces (60,25,1), (60,45,1); cf-point-pattern edge
  (0,-111.125,6.35); clamp-guillem edge (-27.5,-6,40); c2-cov-frame-gusset edges (23.2918,0,500), (776.7082,0,500)). Ok -> Ok explained: knob-tim, bushing2-0-joshua, cf-mortise-and-tenon, exercise-evana, exercise-anthony.
  Not looked at: c2-duct-multipart faces (-226.2015,282.9761,227.3256), (-130,125,50), (-300,429.1633,325); c2-rib-wrap face (16.1357,4.2096,30.4602); cf-transform-pattern face (5.548,-37.5958,27.5); clamp-guillem faces
  (17.5,-12.5,11.25), (-27.5,-3,21.3815), (89.5,-8.5,9.7321). Slow failing ones to time again: c2-rib-wrap face (2.4684,-16.4921,40.2491) 0.24 -> 12 s, c2-loft-paths-guides, cf-wiring, cf-hose-routing,
  bracket03-mattie, c2-tpd-fillet-variable, c2-surf-workshop-singularities, c2-housing-draft (from before the corner tries' work budget). "never tried": .miss2.sh (put DM and TI in it).
- Then: rebase on origin/main, take one of the two RAIL-EDGE-FILLET-ALONE rows out of TICKETS.md, look for other doubled rows, land.sh, sha to the lead. After the land remove core-gaparc and its host copies (spark, vibe2 too),
  branches core-tightcorner, core-runon, core-tight5, core-fil3 and their parked copies, vibe2 ~/tmp/core/ref, ymini tmp/core-s4/{hang,hangq,meas,negk,TC}.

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
Left: the spark run, then with the Macs free `.cp.sh` through rb.sh (ymini: builds WB and WC, chamfer picks at 1.5, 4 and 12 mm over 195 documents, all shapes; tmp/core-s4/shp/WC-*), times, parity, g++-13 if (b) stays.

## 4. A picked edge left sharp without a word: core-leftpick = parked/core-leftpick b8e5f4ed26 (WIP), in core-gentle, on the stack's head (part of FILLET-FACE-CHAIN-VERTEX, P2; main and v0.4.111 alike)
Synthetic duct, eS + eF at 1 mm or eF with propagation: Ok with only eS rounded (-1.9722 mm3). The rolling balls' run-on way makes both tools and its Boolean loses one; nothing checked it. Written, not yet compiled:
`edge_left` at the end of `sections` (blend_section.rs) refuses a result where a rounded edge's middle still lies on an edge, and `one_after_another` (detail.rs, the last fallback) rounds edges in line one by one.
Live refuses these picks; each alone is -1.9732 / -2.0782 in live, so both should give about -4.05. The test a_lips_round_stops_where... (features_a.rs) prints the four picks' values: put the right ones in as asserts.
Before landing: the count over all documents (`bash /root/core-scratch/duct/lo.sh`, now waits for unit core-chain4, checks core-leftout out in core-tight5, ymini2, /tmp/core-lo.log: only when the Macs are free and core-tight5 is),
the usual round, no saved Ok -> Error (else a ScopeRule).

## 5. Next
- FILLET-REFUSAL-MINUTES: TOOLS_WORK (blend_section.rs, still u64::MAX / 2) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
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
