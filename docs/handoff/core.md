# core: state

Brought up to date 10:45 UTC, 12-25.
A finding of qa on a release comes before everything. 08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
ymini and ymini2: at most one ticket on each. The lead waits for the fillet fix until 12:00 (tell them if it is not queued by 11:40).

## 1. FIRST: queue the fillet fix (linear-rail at 2 mm) when tests and picks are green
**Branch core-regr = parked/core-regr, 9f13f577ac** (three commits, rebased on main; the code measured on the hosts is 333bd0d6c5, the same but for main's own changes). Queue without asking the lead; then one message with the sha to the lead and qa.
- Cause of the slowness: a cone section's sides were splines with knots of their own, so a tool lofted through 62 sections had sides of 1,308 poles. Now `even_spline` (even parameters, shared knots; only the `deep` branch of ball_section_deep), the fine walk turns up to 6 degrees a step (0.9945 / 0.9986; 0.9986 needs 79k steps on the test's part, 0.9965 and 0.99 give bad bodies on the rail), Boolean bounded by ROLLED_OFF_WORK = 40,000.
- With the bound at 15,000 (ymini2): linear-rail 2 mm 0.42 s, mirrored edge 0.40 s, 1 mm builds on both, Fillet 4 0.09 s, 17 model tests green. The bound is 40,000 because the step count changes from run to run (ticket FILLET-WORK-JUMPS); a probe build at 40,000: 0.59 to 0.66 s on a busy ymini2. Limit 0.76 s; Fillet 4 0.43 s.
- **Running on ymini2**: unit core-tp, /tmp/core-tp.log (.tp.sh: CLI, both checks, the picked tests, 4,217 picks against LN, then all model tests; ends "## TP DONE"). Expected differences only: the 12 refused picks (bushing2-0 4, c2-rib-wrap 2, cf-syncro-rotator 2, learning-center-ivan 4), screws HANG to Error, martinl 41 faces. linear-rail's mirrored edge must be Ok.
- Unit core-rep, /tmp/core-rep.log: after the picks, the mirrored edge at 1 mm 20 times in a row (the lead's condition: 20 Ok).
- Clippy of the rebased tree on vibe2: /tmp/core-clip.log (rc in its task's output).
- **Then**: `touch -c` the changed files, land.sh from core-regr in the background with NOSHAPE_LAND_QUEUE_HOST=vibe2.
- **Third in ymini's queue**: unit core-rg6, /tmp/core-rg6.log (.rg.sh with the same code: also parity, shapes, times; ends "## RG DONE"). Need not be done before queueing; tell the lead at once if something differs. The run before it (a43bd6c5a2: finer walk, bound 15,000) had parity equal, shapes 0 differ, times 0 slower.
- ymini2's tmp/core-s4 was found empty at 10:23 (q252, r111cli, baselines); q252, kept-ln.json, r.py, sig.py are copied there again from ymini, r111cli and the walks are not.
- After landing: remove core-regr's worktree, branches (core-regr-pre too), copies on ymini, ymini2, vibe2, and tmp/core-s4/regr, reg, pb.

## 2. core-leftpick (4c514b7e5a) LANDED 09:53 as 0aab51da
Not yet cleaned up: worktree core-gentle (uncommitted probe edits, not for landing: drop them), branch core-leftpick, parked/core-leftpick, copies on spark, vibe2, ymini, ymini2 (look inside each first), tmp/core-s4 LP, RC, lnw, rcw, LN. Only after 1's checks: r.py and t3.py load shapes.py from agents/core-gentle/src.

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
