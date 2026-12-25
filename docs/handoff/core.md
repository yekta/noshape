# core: state

Brought up to date 19:45 UTC, 12-25. The lead's order (19:18): chain vertex (3) to a landable state, then work jumps (3a), then foot loop (3b); core-regr first as soon as bool says its part is on main; tell the lead when 0047 is ready for all five places.
**The cleanup took tmp/core-s4 on both Macs (over their caps, 19:21) and core-vertex's target on ymini2.** What I need again lives in ~/noshape-host/core-keep (not touched by the cleanup): ymini2 q252 (195 documents), ymini docs (221, with cf-straight-spline). The scripts of 1 and 1a still name tmp/core-s4: change the path, rebuild the baselines.
A finding of qa on a release comes before everything. 08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
ymini and ymini2: at most one ticket on each.

## 1. FIRST (P1, lead 12-25): FILLET-AFTER-DELETED: cause found, fix built and tested, checks running (core-regr = parked/core-regr, on main of 11:50)
**Cause**: not the body (unchanged to the byte). kernel/src/boolean.rs's DeclineMemo (bool, 315226fd94, 11-04) sat in the Regenerator for the whole session: once our Boolean declined late in one feature, every later feature of that type, with the same op and number of objects, went straight to OCCT's, also after the first was deleted. The rail's second fillet: our Boolean 1.1 s, OCCT's 7.4 s and 73,837 steps (past the bound of 40,000: refused). Seen on Linux with a CLI from qa-bisect: core-scratch/reg1225/lin (c.sh, pb8.py, h/), `NOSHAPE_KERNEL_PROFILE=1`: boolean.rust missing after pick 24 or 25, there again after reopening.
**Fix**: the memo is `DeclineScope::default().run(..)` around one feature's evaluation; nothing is kept between features. Tests: kernel bool_patterns a_late_decline_.. (changed), model engine.rs a_deleted_feature_leaves_the_next_ones_boolean_alone (new, passes).
**qa's red on v0.4.114 (12:15) is settled**: the four refused face picks had wrong bodies in v0.4.113, exempt (DECISIONS). Ticket FILLET-FACE-FOOT-LOOP; live2 asked (relay file). Scripts in core-scratch/red14.
**The lead's terms (11:55; the rule is in DECISIONS)**: it goes into the release after v0.4.114. Before queueing:
1. **cf-straight-spline (6.7 -> 8.4 s): WAITS FOR BOOL** (asked 13:20, it has taken it; it tells me when its part has landed). The fix stays parked, nothing to change in it. Looking a decline up by its bodies can't help: each of the 54 features cuts a body of its own, once. And of the four features that decide it only 52 declines; in 48, 49 and 53 our Boolean succeeds, only slower than OCCT's. Ours / OCCT's cut, ms, medians of 3 on ymini2: 48 255 / 114, 49 270 / 116, 53 301 / 124 (one section after another, 142 to 192 of it); 52 271 lost ("no point inside a face piece", arrange.rs:240), then OCCT's 112. 23 more decline with "a short section from a corner", 2 with "a non-manifold result". Of all 58 cuts 32 are taken, 0 differ from OCCT, 8 equivalent. Recordings: core-scratch/spline54 (rec, replay.txt); scripts core-scratch/reg1225: prof.sh, rec.sh, rp1.sh, cmp.py.
2. 200 pairs in both orders, the same result AND the same Boolean path, with Extrude, Hole and Shell: `.pairs2.py` through `.p2.sh own/cli` (ymini2, 9 minutes). First run, the fix as it is (/tmp/core-p2.log): 390 pairs, 641 results the same, 69 pairs not measured (no part or too few flat faces; one, c2-config-parts-nuts, ran out of its 90 s), 1 differs = FILLET-RANDOM-STANDOFFS, which is chance and not history. Shell's steps are NOT in the path compared (all "no Boolean": it calls boolean.rust.direct inside op_shell_solid; widen STEP in .pairs2.py). The landed CLI fails the check on the rail (core-scratch/red14/pp), as it must. Run it again after step 1's change.
3. Every document: DONE for the fix as it is, again after step 1. 195 documents, 3,118 features: 0 shapes differ, 0 status changes, 0 slower (q252 has no cf-straight-spline). Parity: the SCORE sums I compared are equal, four areas of one "Pipe" (Loft 1, Loft 2, Fillet 1, Fillet 2) move by 0.0002 mm²; three more model lines on the new side (420 -> 423), the usual missing ones: look at them once.
4. The full gate (bool's) before the queue; vibe2 is kept for the candidate until qa's verdict on the 17:00 cut.
**Done on ymini2 (.pr.sh)**: the rail's 28; 24,28; 25,28,20,28 all Ok; kernel 773 and model 876 tests pass; of 4,216 fillet picks none Ok before is lost, 2 differ (the rail's edge Error -> Ok; c2-tpd-fillet-variable's face (-70, 37.143, 4.9593): one edge more, 0.001 mm³); 700 fillets of .pairs.py the same in both orders.
**ymini**: `.dg.sh` does steps 1 and 3 in 20 minutes once it has the slot (moves regr/out to regr/base only if there is no base: clear regr/out first, by name). `.pb3.py <doc> <cli>...` alone gives the medians in turns; v0.4.113's CLI is tmp/core-s4/r113cli. Scripts also in core-scratch/reg1225.
**Then**: clippy (no C++ touched, so no g++-13), land, close the ticket, report.
**.pairs2.py now also** reads Shell's Boolean steps, and with PAIRS_KEEP=1 keeps both features, reopens the document and compares; .p2.sh runs both (tried on one document only).

## 1a. NOW (P1, lead 13:15 and 15:15): FILLET-RANDOM-STANDOFFS: fix done, whole-document checks running, worktree core-stand = parked/core-stand (f5cbfe1fa9, on main of 15:2x)
Cause: OCCT's BRepCheck_Analyzer on the thread pool: an edge's faces shared one adaptor of its 3D curve, and a B-spline's adaptor keeps the last span it evaluated.
The lead's two questions (15:15), read in the source and tried in a probe:
- Curves: BRepCheck_Edge is the only place with a shared adaptor. BRepLib_ValidateEdge only borrows what it is given; its other callers (ShapeAnalysis_Edge, BOPTools_AlgoTools, BRepOffset_SimpleOffset) make their own per edge; GeomLib_CheckCurveOnSurface copies per thread. ShallowCopy never takes the cache along.
- Surfaces: none is shared: Edge, Wire and Face make a new surface adaptor for each check.
- Found beside it: BRepCheck_Wire::Closed says "done" before its result is there: two faces on one wire object. Probe core-scratch/p47/probe/pw.cpp: 43 of 622 checks wrong, 0 of 665 with the change. BRepCheck_Shell::Closed / Orientation / IsUnorientable have the same pattern for two solids on one shell: read, NOT seen to fail in the probe (0 of about 1,600). All three now hold the lock to the end.
Fix: patches/occt/0047-brepcheck-on-many-threads.patch (renamed; Edge, Wire, Shell). Tests in kernel tests/features.rs: faces_on_the_same_spline_edges_..., faces_on_the_same_wire_... (new, not run yet before .s7.sh).
Measured with the first version (Edge only), s6.log: spline test 97 of 100 refused with the installed OCCT, 0 with 0047; standoffs 7 of 64 fail before, 0 of 256 after; kernel 774 and model 875 tests pass.
**Libraries for the lead: only libTKTopAlgo.a changes** (install.sh's list L must say that one). Without 0047 each of the three objects is the installed one byte for byte, and only those three members change: core-scratch/p47/{vibe,vibe2}/ (the same file, bd5a3df75f04; was 671034199049), p47/ymini2/ (427f78c7b00b; was 4ca0837817df). ymini and spark: unit `core-late47` (p47/libs47/late.sh, log p47/late.log) builds them once the v0.4.114 release is published; then read libs47/{ymini,spark}.out (want "P47 OK" and three "same as installed"), copy the libraries (ymini agents/core-stand47/lib, spark ~/keep/core/p47/lib) to p47/ymini and p47/spark, write p47/SUMS, tell the lead. Installed BEFORE the commit lands: both tests fail without it.
**DONE, .s7.sh on ymini2 (p47/s7.log, 15:3x to 16:1x)**, both sides from one tree (tmp/core-s4/pf/sw7/{b,n}/{cli,par}: b = installed OCCT, n = 0047): with the installed OCCT the spline test fails and the run then crashes (SIGSEGV; by the order in the wire test, not proven); with 0047 both pass, kernel 775 and model 875 tests pass; standoffs with 12 busy processes beside it: 5 of 64 refused before, 0 of 256 after; 195 documents, 3,118 features: 0 differ.
**Running, both started 16:14:**
- **Picks DONE (s8.log, 16:26)**: 4,188 in 195 documents, none Ok before is lost, one result differs: c2-loft-paths-guides' edge (29.8283, -349.1823, 11.53) with propagation, HANG (over the run's time limit) without 0047, Error with it, the pick that usually swaps between the two.
- kbin-n on vibe2: both race tests pass (gate/build.out).
- **Parity and times DONE (s9.log, 17:02)**: the SCORE rows are the same line for line, the detail lines too but for random custom-feature ids; 7 model lines missing in the diff are in both logs with the same counts. 195 documents, 3,118 features, 0 status changes; 116.2 s before, 106.0 s with 0047. Two called slower, probably noise (single times overlap): cf-surface-pattern Surface Pattern 3, c2-sm-rocker-enclosure-sm Extrude 3. Unit `core-s10` (ymini2, after core-v5) times both and the standoffs in turns: p47/s10.log. g++-13 (vibe2): build 0.
- **The gate runs again since 19:44 (unit core-gate47, now gate/gate2.sh, log gate.log)**, on the lead's order of 19:4x: guard at load 60 instead of 40, nice 15, the host's memory limits as before, qa's tickets off vibe2, bool's g3 and the land queue beside it. The build isn't repeated, a part that ended with rc 0 is never run again; stopped at the limit it tries again below 45, up to 40 times. No part has finished yet (bool b was stopped four times at the old limit). Judge it by geometry, not time. **When "GATE47 END" is there: read verdict and shells, then tell the lead: it installs.**
- s10.log (17:56, in turns): the two "slower" ones were noise.
- unit `core-gate47` (vibe2; p47/gate/gate.sh, log gate.log, build in build.out): builds kbin-b (/opt/occt) and kbin-n (0047) and compiles with g++-13, then bool's gate, 10 slot tickets (bool, parity, heavy, knurls for b and n each, then verdict and shells for both; part-*.out). Files on vibe2: ~/tmp/core/g47. The slot had 13 waiting at 16:14.
Still to do:
1. **The libraries for all five places are ready** (19:33): core-scratch/p47/{vibe,vibe2,ymini,ymini2,spark}/libTKTopAlgo.a, checksums in p47/SUMS (checked). They stay there until the gate is through; the lead knows.
2. clippy (land.sh's own precheck does it).
3. Lead installs, land, close the ticket in docs/TICKETS.md, clean up: worktree, branches, ymini2 agents/core-stand and tmp/core-s4/pf, ymini agents/core-stand47, spark ~/keep/core/p47, vibe2 ~/tmp/core/g47 and agents/core-stand.

## 1b. core-regr LANDED 11:30 as d5e3896995 (in the 17:00 version)
All green: 875 model tests, 20 of 20 repeats, parity sums equal (2,562/2,681), 0 of 3,118 features differ in 195 documents, 0 slower. qa times crash957 again on the candidate (0.04 to 0.34 s, at the 0.3 s limit; ymini was busy).
The worktree core-regr is still used for the probes (.dg.*, .pairs.py, .pr.sh untracked). After the P1: remove it, branches (core-regr-pre too), parked/core-regr, the copies on ymini, ymini2, vibe2 and tmp/core-s4/regr, reg, pb on both Macs, ~/tmp/core/pb on spark.

## 2. core-leftpick: landed (0aab51da) and cleaned up
Worktree, branches and all host copies are gone; its scripts and kept picks are in core-scratch/gentle. r.py and t3.py on the Macs read shapes.py from tmp/core-s4/tools now.

## 3. FILLET-FACE-CHAIN-VERTEX: core-vertex = parked/core-vertex, rebased on main of 19:3x; its first TWO commits (4838e023a5, d11205a38c) are this ticket and land alone (model-core only: no C++, no bool gate)
- **Three of the five cases were right all along**: small face, small two edges, big face at 5 mm. Live's volumes are off by about 1e-6 of the part; integrated from live's surfaces (core-scratch/foot/exact3.py) the right changes are -38.3675, -2.7084, big -226.8 (1 mm), -5675.62 (5 mm), -12.375 (two edges), and in the small cases all face areas are ours. The test now wants these within 5e-4.
- Still wrong before today's change: the big duct at 1 mm (whole face and two edges): "could not orient a face at the edge": the step off the edge is 1e-4 of the part's size, 0.1 mm there. d11205a38c tries 1e-5 and 1e-6 where that fails.
- **Running: unit core-w1 (.w1.sh, ymini2, log p47/w1.log)**: the lip test with debug lines and the tests beside it; it was still in the queue at 19:30. (It holds the state before the rebase: same change.)
- Then the check, main (b) against the fix (v), all in core-keep/y on ymini2: `bash .vf.sh d11205a38c` here (puts both sides' files under .v/; done, again after any change), then as separate tickets .y1.sh (builds both), .y2.sh (picks), .y3.sh (parity, shapes, times). Then squash the two, land, close the ticket.

## 3a. FILLET-WORK-JUMPS: cause found, WIP on top in core-vertex (96d5fd99bc)
Cause: a work bound (`with_work`, ScopedWork) counts only the calling thread's steps, while our Boolean's sections run on the pool: the count is the share the caller happened to do. The linear rail's fillet, locally: 2,110 to 8,512 steps with the pool (with and without address randomisation), 37,417 to 37,772 with one pool thread. So on a busy or small machine the count is up to 18 times larger and a bound of 15,000 or 20,000 refuses the fillet: the same input, another result.
Change: with_work and the bounds in features.cpp count all threads (`all_threads`, bool's 4ebb7984c9 did it for Shell's sheets), and with_work no longer makes OCCT's pairs serial. The Rust bounds are ten times larger FOR MEASURING ONLY (ROLLED_OFF 400k, ROLL_OFF 150k, corners 800k / 200k, OFFSET 2M).
**DONE, .v5.sh on ymini2 (p47/v5.log, 17:25)**: the rail's two fillets count the same in all 24 runs, whatever the pool (full, 1, 3 threads): 24,650 and 22,913 steps; 385 to 444 ms. Kernel 773 pass; model 875 pass, 2 fail (the lip's and the blade's, 3 and 3b).
Largest counts in the kernel and model tests that stayed inside their bound (in brackets: runs that spent theirs): fillet.try 24,668 (0), boolean.offset 196 (0), blend.past_end.defeature 22,303 (0; the rail spends its 150,000), fillet 18,315 (4), defeature 71,064 (0), draft 57 (1). fillet.tools has no bound (up to 1,264,064).
Then: set each bound to at least 3 times the largest that succeeds; how long a refusal then takes (at most 0.3 s more than v0.4.113); picks, shapes, parity, times; touches kernel C++, so g++-13 and bool's gate (a bound inside op_boolean's callers). Ticket line in docs/TICKETS.md is still the old one.
Seen beside it: the rail's fillet takes 9.7 s here, 5.9 s of it one op_loft_tool, 1.5 s blend.past_end.defeature that runs out of its bound: no ticket yet.
- Then the whole check as .rg.sh.

## 3b. FILLET-FACE-FOOT-LOOP (P3, lead 16:3x): cause STILL OPEN, the first idea was wrong (45b26e3d5f and 828e2e97b8, on top in core-vertex)
- Idea tried: the ball's steps can't get under 1e-12 of the radius where the faces are 1.9° apart. **Built and run: it changes nothing**, all seven picks of .foot.sh still end in "no rolling ball fits". Take that change out again unless a measurement shows it is needed. The words stand at four places in blend_section.rs (rolling_ball_by, crease_sections, and two in the stations' loop, where both contacts lie off their faces or no face beside takes one): first give each its own words, then see which one it is and at which station.
- Live answered (relay file 12:41; live/core/fillet-foot-loop-1225): the side face rounds the top loop and the foot's sides and back arc and leaves the foot's front arc sharp. That arc is concave in the synthetic blade, the sides convex, so our chain's stop at a change of convexity should give the same. New test with live's areas: model features_a.rs a_blades_side_is_rounded_with_its_almost_flat_foot_edge.
- **The blade's wrong Ok is old: v0.4.113 gives it too** (core-scratch/foot/blade.py <cli>): ticket FILLET-FACE-LOST-EDGE. The tangent chain fails, the fillet then takes the picked face's own edges (detail.rs, `how.faces_run_on` false), and of the two sharp ones (top 19.1 mm, foot 52 mm) only the top's round is in the result: the foot's tool cuts nothing and nobody notices. Wanted: a tool that leaves no face behind is a failure (the flat foot's edge is only 0.1 um off its round, so look at the names, not the distance).
- 828e2e97b8 takes the 1e-12 change out and gives the four places their own words. **Next: .w2.sh on ymini2** (builds, prints where the blade's foot stops). My guess: "it leaves both faces at once": the foot's joints between line and arc lie over each other in both walls, so both contacts pass at the same station, and the code only carries one on to the face beside.
- cli-suppress-stall's face: a 0.5 mm chamfer cone, 0.707 wide, with a 1 mm round on both rims: they overlap from 0.854 mm on. Asked live2 at 16:36 (synthetic block and cylinder) whether live refuses.
- cli-delete-crash's face: a cone sector 3 mm wide (radius 6 to 3.879) between two chamfered walls, "a concave edge's rolling ball"; the right volume isn't worked out.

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
