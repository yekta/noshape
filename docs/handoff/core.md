# core: state

Brought up to date 09:28 UTC, 12-25.
A finding of qa on a release comes before everything. 08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
ymini and ymini2: at most one ticket on each. The lead names the 17:00 candidate around 11:00.

## 1. FIRST: linear-rail at 2 mm, the only fillet regression left (qa, lead). Not solved by about 10:30: use the step cap so the fix can be queued in time
c2-config-parts-linear-rail, edge (-91.0196, -1.4909, 0.0869), 2 mm with propagation, an Error in v0.4.113 too: 0.46 s there, over 60 s with 75ae248b2a (qa, alone, ymini). Limit 0.76 s alone (DECISIONS fb478b749d: 0.3 s more).
- **The sha to queue: none yet.** Worktree core-regr = parked/core-regr: 9ef11a0a6d + 75ae248b2a (all else measured good by qa) + **fc538930be** (WIP, never built, never measured), on 4c514b7e5a. When it is good: squash fc538930be into a real commit, rebase on origin/main (4c514b7e5a drops once on main), land.sh in the background, send qa the full sha and the folder on ymini2 (only ymini has a build so far; qa runs all its checks again), tell the lead.
- Measured with a probe build on ymini (loaded, load 7 to 11; r111cli 594 ms in the same minutes): with the Boolean stopped after 1, 2,000, 5,000, 10,000 or 15,000 steps the pick still takes 2.2 to 2.6 s. About 1.7 s of it is `k::loft_tool` for the round's surface, before any Boolean: 63 sections, 8 on the edge and 51 from the ball's fine walk off the part. The Boolean's 10,000 steps take 0.4 s.
- **So the step cap on the Boolean alone does not reach 0.76 s.** At 1 mm the same edge (must keep building, live and the test a_rim_edge_beside_a_hole_is_rounded_past_the_hole) walks as far: 66 sections, loft 1.0 s, Boolean 4,127 steps with and 7,761 without propagation. A cap on the number of sections can't tell the two sizes apart.
- fc538930be: the fine walk turns up to 6 degrees a step instead of 3 (0.9945 / 0.9986 for 0.9986 / 0.99965), so about half the sections; `ToolsBound::new(ROLLED_OFF_WORK)`, 15,000 steps, wherever `rolled_off`. That it is faster is a guess: a local ThruSections probe (core-scratch/reg1225/lp) with smooth made-up sections took 16 ms for 66, uneven or kinked ones 60 to 70 ms, so the real sections have something else that makes OCCT's fit slow.
- **Waiting on spark** (build queue, behind a slot job; /tmp/core-pbs.log): worktree core-gentle with uncommitted probe edits (NOT for landing; `git checkout crates` there afterwards). Then pbs-wait.sh runs pbs2.sh by itself (core-scratch/reg1225, output /tmp/core-pbs2.log): the synthetic rail edge (test pb_rim_edge) at 1 and 2 mm with a turn per step of 3, 6 and 12 degrees: loft ms, status by faces, volume (1 mm: -0.10855 mm3, new face 2.1372 mm2). It also dumps the real sections (core-scratch/reg1225/lp/secs.tgz) to find out locally why the fit is slow. It is not known yet whether 2 mm is slow on the synthetic part too.
- **Third in ymini's queue at 09:23**: unit core-rg4, /tmp/core-rg4.log, .rg.sh with fc538930be's code: neg972, the hang, linear-rail and the timed refusals (t3.py, linear-rail 2 mm included), tests, parity, shapes, times, 4,217 picks against LN; ends with "## RG DONE". New code before its slot: tar the files into ymini's noshape-host/agents/core-regr/src.
- If fewer sections aren't enough, the choices are: loft the walk in pieces, or leave the fine walk out (`Some(true)` never set; linear-rail back at the old time, but the 1 mm rail edge is an Error again as in v0.4.113 and its test goes; that is d203eaf9b1's change).
- Done, leave as is: neg972 54 faces, no open edges; Fillet 4 0.10 s; segv, spring, screws 0.69 s, crash957 within the limit; exercise-martinl equal to v0.4.113. The 12 refused picks don't block: ticket FILLET-BESIDE-CURVED-WALL (48fedaf369).
- No parity, shapes or tests result exists for 75ae248b2a: its run on ymini2 (core-rg3) was stopped at 09:03 for the probe build, and that slot went at 09:15 when the local task ended. pm75-0/1.json in ymini's regr/out: its picks.
- Probe tools on ymini tmp/core-s4/pb: cli (75ae248b2a + PB_ROLL, PB_CURVED), pb2.py (linear-rail once, with trace), tr/cli + ts.py (ms per line).

## 2. core-leftpick with the wide round: 4c514b7e5a (worktree core-gentle), in the land queue's checks since 08:28; not on main at 09:23
Look once. If FAILED: fix forward from core-gentle. If landed, report in 5 lines at most: 16 picks refused now because main left a picked edge sharp; at wide angles ours rounds both halves where live refuses; standoffs' circle builds; the step limit stays 20,000. Then clean up one name at a time after a look inside: core-gentle on spark, vibe2, ymini, ymini2 (r.py, n2.py and duct2.py on the Macs load shapes.py from its src: after 1 and 3 are done), its worktree, branch core-leftpick, parked/core-leftpick, tmp/core-s4 LP, LN, RC, lnw, rcw on both Macs. Its scripts are saved in core-scratch/leftpick/scripts.

## 3. FILLET-FACE-CHAIN-VERTEX (the duct's lip underside): worktree core-vertex (branch core-vertex = parked/core-vertex, 1b383df074, on 4c514b7e5a), written, not yet built
- LN already gives both tori: -38.3463 mm3, 23 faces against live's -38.1136, 20 (small duct, 1 mm). Missing is only the small cylinder: the second pass also rounded the knife edge at the vertex from its wrong side.
- The change: `in_line` (four edges at a vertex: a concave pick, two convex ones in line) counts as a mixed corner, the knife edge stays out (`stands_out`), the edge in line is rounded first; in blend_section.rs `folds_back` lets the ball run straight on along the wall instead of round the arc's circle. It also holds the two fixes of 1 (drop them at the rebase).
- Test `a_lips_underside_is_rounded_with_the_edge_in_line_beside_it` (live's five cases, small and big duct).
- No ticket: its ymini2 one was used for core-regr and is gone. ymini2's agents/core-vertex/src holds core-regr's probe code, so a run syncs it again; script .v1.sh (= .v2.sh; copies in core-scratch/duct/scripts-1225): CLI, duct cases, tests.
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
