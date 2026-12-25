# core: state

Brought up to date 04:48 UTC, 12-25.
**Lead ~04:44: v0.4.113 is cut, the land queue is open, both Macs are free for everyone: use the one with the shorter queue, at most one ticket on each.** Order: fold and queue the fillet stack (name to the lead any
saved document whose shape changes), then the wide chamfer and core-leftpick on top. The GCC 13 check on vibe2 is allowed again. A finding of qa on a release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
Landed: the gentle Fill (c88e031fb4) and Move face turned over (abb7d9f9e4), both cleaned up.

## Running now
- ymini: core-gaparc's .tm.sh (/tmp/core-tm.log): 64 picks that looked slower timed in turns, main against the stack (.turns.sh, "## TURNS"), then the never tried documents (.miss2.sh, "## MISS").
- spark: core-gaparc's .sp.sh (/tmp/core-sp.log): clippy, model-core, model's features_ on the rebased stack.
- ymini2, unit core-chain7 (/tmp/core-chain7.log): the wide chamfer's .cpx.sh a and b ("## CHAIN7 DONE").

## 1. The fillet stack: branch core-stack = parked/core-stack 28618d7b1d, in core-gaparc, rebased on main, the three WIPs folded into one "WIP fold", no C++
1 HELIX-START-ANGLE. 2 RAIL-EDGE-FILLET-ALONE at 1 mm. 3 FILLET-TIGHT-CORNER. 4 FILLET-RUN-ON-OVERCUT + FILLET-L-CORNER. 5 the bracket's corner on one side.
- **The whole round on the final code is clean (ymini2, 04:31):** parity no difference; **0 of 3118 features differ in the 195 documents, so no saved document changes shape**; no feature slower than main; against v0.4.111 only cli-suppress-segv's
  Shell 6 (89 -> 211 ms, main has it too, not a fillet). qa's picks: 4,170, 194 differ, 121 Error -> Ok, the same 34 Ok -> Error as before, all judged right (core-scratch/duct/new/worse.txt).
- Left: read the timings (cli-draft-segv, rib-wrap and screws were the three slow ones), reword the "WIP fold" commit with them, land.sh, sha to the lead.
  After the land remove core-gaparc and its host copies, branches core-stack-pre, core-tightcorner, core-runon, core-tight5, core-fil3 and their parked copies, vibe2 ~/tmp/core/ref, ymini tmp/core-s4/{hang,hangq,meas,negk,TC}, ymini2 tmp/core-s4/why.
- MakeFillet's work over the saved documents: 121 builds, none spent, the largest 7,433 steps (FILLET_WORK = 50000 in features.cpp; FILLET-FAIL-BOUND-SPEED). core-leftpick's .lx.sh lists it over all picks too.

## 2. A chamfer too wide for its faces says so sooner: core-widechamfer = parked/core-widechamfer 1d4c0b24f1 (WIP), in core-tight5, on main (CHAMFER-FAIL-RETRIES)
A plain plate, 6 mm rounded corners, top rim chamfered 7 mm: 337 ms to the error in v0.4.111 (here, one run). Two parts: (a) detail.rs `face_reach` asks whether a point is on the face from the farthest down, not for all 169: same
answer, about 70 ms; (b) features.cpp op_chamfer: no retries a hair smaller where `too_wide()`, about 120 ms. (b) could lose a chamfer that only a retry builds: keep it only if the picks show none.
spark, 02:13: kernel 776, model-core 165, model 867 passed, no clippy warning. Left: .cpx.sh a and b on ymini2 (chain7.sh; WC-cm1.5/4/12.txt, WC-diff.txt in tmp/core-s4/shp): keep (b) only if no pick over all documents is lost, else (a) alone;
then times and parity, g++-13 if (b) stays, a real commit message with measured numbers, close the ticket, land.

## 3. Two edges in line on different faces: core-leftpick = parked/core-leftpick ff639ef810 (WIPs), in core-gentle, rebased onto the stack (part of FILLET-FACE-CHAIN-VERTEX's rest)
A lip's edge going on in line as a slanted face's edge, both picked (or one with propagation): live refuses; ours gave the lip's round the slanted face's section. Now an error where no ball touches all the faces at such a
junction (blend_section.rs `junction`), and where OCCT leaves a picked edge sharp (`left_sharp`, detail.rs). Its test and features_a passed on spark before the rebase.
Left: `.lx.sh` on ymini once .tm.sh is through (builds LP, compares with the stack TI: parity, picks, MakeFillet's work, shapes, times; "## LP DONE"): no saved document may turn into an error, else a ScopeRule. Squash, clippy, land after the stack.

## 4. Next
- FILLET-REFUSAL-MINUTES: a bound for every tool Boolean (blend_section.rs tools_boolean; TOOLS_WORK is gone; a bound makes them run on one thread, 3 times as long, so weigh that) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- Oldest open P2s of mine that are real: CHAMFER-FAIL-RETRIES (2); IMPORT-ANALYTIC and IMPORT-SPLIT-TOUCHING-LOOPS were already fixed on main and are closed. P3: RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. IMPELLER-47-SPEED.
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
