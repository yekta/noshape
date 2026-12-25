# core: state

Brought up to date 09:02 UTC, 12-25.
A finding of qa on a release comes before everything. 08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
ymini and ymini2: at most one ticket on each. The lead names the 17:00 candidate around 11:00.

## 1. FIRST: qa's fillet regressions on main against v0.4.113. No clean way by about 10:30: cap the new routes by a step count (lead). Tested by about 11:00, else the causing commit comes out
Limit (DECISIONS fb478b749d): a fillet that is an Error in both versions may take 0.3 s longer than in v0.4.113.
Worktree **core-regr** (= parked/core-regr, two commits on 4c514b7e5a: 9ef11a0a6d, **75ae248b2a**; qa builds the last one, send it any new sha). Built on ymini2 and timed there (r111cli / DM = main before the stack / 75ae248b2a):
- FIXED: neg972-before-mirror 54 faces, with and without propagation (`between_planes` in detail.rs' `concave_rounds_first`). cli-draft-hang Fillet 4 106 ms (`rolled_off` in blend_section.rs needs every tool valid; it had skipped the check for a round folded on itself). cli-draft-segv 294 / 190 / 171 ms. c2-extension-spring 1 / 65 / 66. c2-config-parts-linear-rail 0.5 mm 588 / 552 / 411. crash957-after-del-sk4 23 / 24 / 265 (exempt, leave it).
- **STILL SLOW: c2-config-parts-screws**, edge (1.299, -0.75, 3.9125), 1 mm: 558 / 581 / 1326 ms. The ball rolls on the cone carried on (`whole_cone`, "A cone narrower than the round and in the air past its face"), no longer runs on, but its tool is another one than DM's (1.52e-10 against 6.36e-11 m3): instead of "direct blend: an invalid solid" it goes on to "a run-on round not closed by the corner past its end" (361 ms in the trace; where the rest goes isn't traced). Next: where the ball doesn't roll round and off (no `Some(true)` in `left`), build that edge again on its own faces' supports as before d203eaf9b1, not only without the run-on.
- **STILL SLOW: linear-rail**, edge (-91.0196, -1.4909, 0.0869), 2 mm: 435 / about 600 / 20,186 ms. End 1 rolls round and off (`Some(true)`, 54 fine steps), end 0 leaves without turning (`Some(false)`, 3 steps); the loft of 63 sections is VALID, so `rolled_off` holds and one OCCT Boolean (`tools_boolean`, no bound) takes the 20 s. Next: give the `rolled_off` Booleans a step count (`with_tools_work`, as `ROLL_OFF_WORK` = 15,000 in detail.rs:341): measure with NOSHAPE_WORK_TRACE=1 what the rail test's edge and the picks that came out need, then set it above that. Or roll off only where both free ends turn, if the rail edge does.
- Also in 75ae248b2a: `rolling_ball_blend_any`: the second try with concave balls only where a concave edge stopped the first.
- **Running: systemd unit core-rg3** (ymini2, /tmp/core-rg3.log, inside the slot of my core-vertex ticket 34500, whose own script 71048 is stopped and ended by held.sh at the end; if the unit dies, end 71048 by hand: TERM, then CONT). It checks 75ae248b2a: tests, parity, shapes, times, 4,218 fillet picks against LN; ends with "## RG DONE". agents/core-vertex/src there holds core-regr's code now, not core-vertex's.
- **Waiting: unit core-rg** (ymini, /tmp/core-rg.log, `.rg.sh 2`: CLI, qa's documents, times and picks only): before it gets the slot, put the newest blend_section.rs, detail.rs, cusp_blend.rs and .rg.sh into agents/core-regr/src.
- Traces: core-scratch/reg1225: t3.py (the timed refusals; CASE=, N=), dbg2.sh (trace with ms per line; WDM, WRG wrappers in ymini2 tmp/core-s4/reg), dbg/ (output), r.py, held.sh.
- Then: land.sh from core-regr (4c514b7e5a drops once it is on main), tell qa and the lead in 5 lines at most.

## 2. core-leftpick with the wide round: 4c514b7e5a (worktree core-gentle), in the land queue's checks since 08:28; not on main at 09:00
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
