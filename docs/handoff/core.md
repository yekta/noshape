# core: state

Brought up to date 13:13 UTC, 12-25.
A finding of qa on a release comes before everything. 08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
ymini and ymini2: at most one ticket on each.

## 1. FIRST (P1, lead 12-25): FILLET-AFTER-DELETED: cause found, fix built and tested, checks running (core-regr = parked/core-regr, on main of 11:50)
**Cause**: not the body (unchanged to the byte). kernel/src/boolean.rs's DeclineMemo (bool, 315226fd94, 11-04) sat in the Regenerator for the whole session: once our Boolean declined late in one feature, every later feature of that type, with the same op and number of objects, went straight to OCCT's, also after the first was deleted. The rail's second fillet: our Boolean 1.1 s, OCCT's 7.4 s and 73,837 steps (past the bound of 40,000: refused). Seen on Linux with a CLI from qa-bisect: core-scratch/reg1225/lin (c.sh, pb8.py, h/), `NOSHAPE_KERNEL_PROFILE=1`: boolean.rust missing after pick 24 or 25, there again after reopening.
**Fix**: the memo is `DeclineScope::default().run(..)` around one feature's evaluation; nothing is kept between features. Tests: kernel bool_patterns a_late_decline_.. (changed), model engine.rs a_deleted_feature_leaves_the_next_ones_boolean_alone (new, passes).
**qa's red on v0.4.114 (12:15) is settled**: the four refused face picks had wrong bodies in v0.4.113, exempt (DECISIONS). Ticket FILLET-FACE-FOOT-LOOP; live2 asked (relay file). Scripts in core-scratch/red14.
**The lead's terms (11:55; the rule is in DECISIONS)**: it goes into the release after v0.4.114. Before queueing:
1. **cf-straight-spline is TOO SLOW: this is the next step.** ymini, medians of five turns: v0.4.113 6.7 s, landed 6.7 s, new 8.4 s (+24 %; the bar is 20 % and 0.1 s in one feature). Features "SAE Straight-Sided Spline Feature" 52: 163 -> 433 ms, 53: 179 -> 318, 49: 172 -> 288, 48: 166 -> 270; feature 47 is quicker, 422 -> 267. It is what the memo was made for (315226fd94). Don't widen the memo; look a decline up by the bodies and the operation it came from. Making late declines quicker is bool's.
   To settle first: do the 54 features cut the same bodies, or a body each? A key of the inputs' content only helps a cut made again with the same input, so not the first opening if each body differs (not looked at yet). My proposal then: a decline belongs to the result of the feature that made it and is found through the body the next feature works on (same feature type, op, object count). It goes when that feature is deleted, and depends on the feature list alone, so a reopened document takes the same path. The danger: the rail with BOTH fillets kept would send the second to OCCT again (past the 40,000 bound: refused), so leave fillets and chamfers out of it, and test both kept, in both orders and after reopening. Tell the lead which way it goes before landing.
2. 200 pairs in both orders, the same result AND the same Boolean path, with Extrude, Hole and Shell: `.pairs2.py` through `.p2.sh own/cli` (ymini2, 9 minutes). First run, the fix as it is (/tmp/core-p2.log): 390 pairs, 641 results the same, 69 pairs not measured (no part or too few flat faces; one, c2-config-parts-nuts, ran out of its 90 s), 1 differs = FILLET-RANDOM-STANDOFFS, which is chance and not history. Shell's steps are NOT in the path compared (all "no Boolean": it calls boolean.rust.direct inside op_shell_solid; widen STEP in .pairs2.py). The landed CLI fails the check on the rail (core-scratch/red14/pp), as it must. Run it again after step 1's change.
3. Every document: DONE for the fix as it is, again after step 1. 195 documents, 3,118 features: 0 shapes differ, 0 status changes, 0 slower (q252 has no cf-straight-spline). Parity: the SCORE sums I compared are equal, four areas of one "Pipe" (Loft 1, Loft 2, Fillet 1, Fillet 2) move by 0.0002 mm²; three more model lines on the new side (420 -> 423), the usual missing ones: look at them once.
4. The full gate (bool's) before the queue; vibe2 is kept for the candidate until qa's verdict on the 17:00 cut.
**Done on ymini2 (.pr.sh)**: the rail's 28; 24,28; 25,28,20,28 all Ok; kernel 773 and model 876 tests pass; of 4,216 fillet picks none Ok before is lost, 2 differ (the rail's edge Error -> Ok; c2-tpd-fillet-variable's face (-70, 37.143, 4.9593): one edge more, 0.001 mm³); 700 fillets of .pairs.py the same in both orders.
**ymini**: `.dg.sh` does steps 1 and 3 in 20 minutes once it has the slot (moves regr/out to regr/base only if there is no base: clear regr/out first, by name). `.pb3.py <doc> <cli>...` alone gives the medians in turns; v0.4.113's CLI is tmp/core-s4/r113cli. Scripts also in core-scratch/reg1225.
**Then**: clippy (no C++ touched, so no g++-13), land, close the ticket, report.
**FILLET-WORK-JUMPS** is another matter: fresh runs differ (1,281 to 10,102 steps) inside our own Boolean, whose steps are its watch's looks; OCCT's count is the same every time (73,837 in five runs).

## 1b. core-regr LANDED 11:30 as d5e3896995 (in the 17:00 version)
All green: 875 model tests, 20 of 20 repeats, parity sums equal (2,562/2,681), 0 of 3,118 features differ in 195 documents, 0 slower. qa times crash957 again on the candidate (0.04 to 0.34 s, at the 0.3 s limit; ymini was busy).
The worktree core-regr is still used for the probes (.dg.*, .pairs.py, .pr.sh untracked). After the P1: remove it, branches (core-regr-pre too), parked/core-regr, the copies on ymini, ymini2, vibe2 and tmp/core-s4/regr, reg, pb on both Macs, ~/tmp/core/pb on spark.

## 2. core-leftpick: landed (0aab51da) and cleaned up
Worktree, branches and all host copies are gone; its scripts and kept picks are in core-scratch/gentle. r.py and t3.py on the Macs read shapes.py from tmp/core-s4/tools now.

## 3. FILLET-FACE-CHAIN-VERTEX (the duct's lip underside): worktree core-vertex (branch core-vertex = parked/core-vertex, 1b383df074, on 4c514b7e5a), written, not yet built
- LN already gives both tori: -38.3463 mm3, 23 faces against live's -38.1136, 20 (small duct, 1 mm). Missing is only the small cylinder: the second pass also rounded the knife edge at the vertex from its wrong side.
- The change: `in_line` (four edges at a vertex: a concave pick, two convex ones in line) counts as a mixed corner, the knife edge stays out (`stands_out`), the edge in line is rounded first; in blend_section.rs `folds_back` lets the ball run straight on along the wall instead of round the arc's circle. It also holds the two fixes of 1 (drop them at the rebase).
- Test `a_lips_underside_is_rounded_with_the_edge_in_line_beside_it` (live's five cases, small and big duct).
- No ticket: its ymini2 one was used for core-regr and is gone. ymini2's agents/core-vertex/src holds core-regr's probe code, so a run syncs it again; script .v1.sh (= .v2.sh; copies in core-scratch/duct/scripts-1225): CLI, duct cases, tests.
- Then the whole check as .rg.sh, after the P1. core-scratch/duct/lv.py prints live's faces at a vertex.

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
