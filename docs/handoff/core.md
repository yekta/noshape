# core: state

Brought up to date 08:22 UTC, 12-25.
A finding of qa on a release comes before everything. 08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
ymini and ymini2: at most one ticket on each. The lead names the 17:00 candidate around 11:00.

## 1. FIRST: qa's two fillet regressions on main (b1e3f68935) against v0.4.113: both fixed and tested on main by about 11:00 UTC, no exemption, else the commit that causes one comes out
Worktree **core-regr** (branch core-regr = parked/core-regr, ab54cab402, on 4c514b7e5a, so it lands after core-leftpick): only the two fixes and one test (`a_plates_end_beside_a_round_boss_is_rounded_onto_the_boss`). WRITTEN, NOT YET BUILT OR TESTED.
- **neg972-before-mirror** (1 mm on the end face at (-43.6056, -8, 10): 57 faces, open mesh; 54 is right). Reproduced: v0.4.111 and DM (before the stack) 54, TI (main) and LN (core-leftpick) 57. Cause: `concave_first` ThirdUnpickedSquare (detail.rs, `concave_rounds_first`; that route before OCCT is from 39b011338c): `section_blend` sets a straight edge's section against its faces' tangents, so the concave edge between the plate's end and the R14 boss is rounded onto the boss's tangent plane, not the boss. Fix: `between_planes`: beside unpicked edges every straight edge must lie between planes, else None (OCCT's round, as before).
- **cli-draft-hang, Fillet 4** (Error, 0.13 s -> 21.5 s; qa: not the OCCT patches). Reproduced; a sample shows it in fillet_in -> rolling_ball_blend -> sections -> tools_boolean, an OCCT Boolean without a bound. The last lines before it: "ball run-on at end 0: 49 steps, fine true, off the part Some(true), turned -0.699, 46 sections", then "ball loft: 56 sections (9 on the edge): valid false". So most likely the fine walk of d203eaf9b1 (a round past a hole rolls round and off the part). Fix: `sound` in ball_tools: a fine walk whose loft isn't valid is dropped for the long one, as before that commit. NOT YET SHOWN to bring back 0.13 s: the other loft (42 sections) is invalid as well, and only the walk's own part is checked, not the whole loft. If it doesn't, compare the debug output (NOSHAPE_BLEND_DEBUG=1) with DM's.
- **Running: systemd unit core-rg**, ymini, /tmp/core-rg.log, script .rg.sh (copy in core-scratch/reg1225): CLI, the two documents (90 s cap), the tests, parity, shapes and times (195 documents) and 4,218 fillet picks against LN. Ends with "## RG DONE". A pick lost by `between_planes` must be looked at: was main's result right (closed, on the wall)?
- Then: land.sh from core-regr (rebase drops 4c514b7e5a once it is on main), tell qa and the lead in 5 lines at most. Inputs: core-scratch/reg1225 (documents, r.py, n2.py), ymini tmp/core-s4/regr, ymini2 tmp/core-s4/reg.

## 2. core-leftpick with the wide round: QUEUED 08:06 as 4c514b7e5a (worktree core-gentle); not on main at 08:21
Look once. If FAILED: fix forward from core-gentle. If landed, report in 5 lines at most: 16 picks refused now because main left a picked edge sharp; at wide angles ours rounds both halves where live refuses; standoffs' circle builds; the step limit stays 20,000. Then clean up one name at a time after a look inside: core-gentle on spark, vibe2, ymini, ymini2 (r.py, n2.py and duct2.py on the Macs load shapes.py from its src: after 1 and 3 are done), its worktree, branch core-leftpick, parked/core-leftpick, tmp/core-s4 LP, LN, RC, lnw, rcw on both Macs. Its scripts are saved in core-scratch/leftpick/scripts.

## 3. FILLET-FACE-CHAIN-VERTEX (the duct's lip underside): worktree core-vertex (branch core-vertex = parked/core-vertex, 1b383df074, on 4c514b7e5a), written, not yet built
- LN already gives both tori: -38.3463 mm3, 23 faces against live's -38.1136, 20 (small duct, 1 mm). Missing is only the small cylinder: the second pass also rounded the knife edge at the vertex from its wrong side.
- The change: `in_line` (four edges at a vertex: a concave pick, two convex ones in line) counts as a mixed corner, the knife edge stays out (`stands_out`), the edge in line is rounded first; in blend_section.rs `folds_back` lets the ball run straight on along the wall instead of round the arc's circle. It also holds the two fixes of 1 (drop them at the rebase).
- Test `a_lips_underside_is_rounded_with_the_edge_in_line_beside_it` (live's five cases, small and big duct).
- **Waiting: ticket on ymini2**, /tmp/core-v1.log, script .v1.sh (= .v2.sh; copies in core-scratch/duct/scripts-1225): CLI, duct cases, the two regression documents, tests. It gives the first answer to 1 if it gets its slot before core-rg.
- Then the whole check as .rg.sh, but only after 1 has landed. core-scratch/duct/lv.py prints live's faces at a vertex.

## 4. Next
- FILLET-REFUSAL-MINUTES: a bound for every tool Boolean (FILLET-FAIL-BOUND-SPEED: FILLET_WORK = 50000 in features.cpp; the saved documents' 121 builds take 7,433 at most, .lx.sh lists all picks') (blend_section.rs tools_boolean; TOOLS_WORK is gone; a bound makes them run on one thread, 3 times as long, so weigh that) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- Oldest open P2s of mine that are real: IMPORT-ANALYTIC and IMPORT-SPLIT-TOUCHING-LOOPS were already fixed on main and are closed. P3: RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. IMPELLER-47-SPEED.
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
