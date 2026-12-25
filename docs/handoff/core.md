# core: state

Brought up to date 15:02 UTC, 12-25.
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
**FILLET-WORK-JUMPS** is another matter: fresh runs differ (1,281 to 10,102 steps) inside our own Boolean, whose steps are its watch's looks; OCCT's count is the same every time (73,837 in five runs).

## 1a. NOW (P1, lead 13:15 and 15:15): FILLET-RANDOM-STANDOFFS: fix done, whole-document checks running, worktree core-stand = parked/core-stand (f5cbfe1fa9, on main of 15:2x)
Cause: OCCT's BRepCheck_Analyzer on the thread pool: an edge's faces shared one adaptor of its 3D curve, and a B-spline's adaptor keeps the last span it evaluated.
The lead's two questions (15:15), read in the source and tried in a probe:
- Curves: BRepCheck_Edge is the only place with a shared adaptor. BRepLib_ValidateEdge only borrows what it is given; its other callers (ShapeAnalysis_Edge, BOPTools_AlgoTools, BRepOffset_SimpleOffset) make their own per edge; GeomLib_CheckCurveOnSurface copies per thread. ShallowCopy never takes the cache along.
- Surfaces: none is shared: Edge, Wire and Face make a new surface adaptor for each check.
- Found beside it: BRepCheck_Wire::Closed says "done" before its result is there: two faces on one wire object. Probe core-scratch/p47/probe/pw.cpp: 43 of 622 checks wrong, 0 of 665 with the change. BRepCheck_Shell::Closed / Orientation / IsUnorientable have the same pattern for two solids on one shell: read, NOT seen to fail in the probe (0 of about 1,600). All three now hold the lock to the end.
Fix: patches/occt/0047-brepcheck-on-many-threads.patch (renamed; Edge, Wire, Shell). Tests in kernel tests/features.rs: faces_on_the_same_spline_edges_..., faces_on_the_same_wire_... (new, not run yet before .s7.sh).
Measured with the first version (Edge only), s6.log: spline test 97 of 100 refused with the installed OCCT, 0 with 0047; standoffs 7 of 64 fail before, 0 of 256 after; kernel 774 and model 875 tests pass.
**Libraries for the lead: only libTKTopAlgo.a changes** (install.sh's list L must say that one). Without 0047 each of the three objects is the installed one byte for byte, and only those three members change: core-scratch/p47/{vibe,vibe2}/ (the same file, bd5a3df75f04; was 671034199049), p47/ymini2/ (427f78c7b00b; was 4ca0837817df). ymini and spark: unit `core-late47` (p47/libs47/late.sh, log p47/late.log) builds them once the v0.4.114 release is published; then read libs47/{ymini,spark}.out (want "P47 OK" and three "same as installed"), copy the libraries (ymini agents/core-stand47/lib, spark ~/keep/core/p47/lib) to p47/ymini and p47/spark, write p47/SUMS, tell the lead. Installed BEFORE the commit lands: both tests fail without it.
Running since 15:3x: unit `core-s7` (.s7.sh on ymini2, log core-scratch/p47/s7.log, copy in p47/scripts): both CLIs and parity programs from ONE tree (tmp/core-s4/pf/sw7/{b,n}/{cli,par}: b = installed OCCT, n = 0047), the two tests with the installed OCCT (want rc 101), kernel and model tests, the standoffs fillet with 12 busy processes beside it (64 runs b, 256 n), shapes over 195 documents.
State at 15:48: programs b built; with the installed OCCT the two tests end in rc 101 as wanted: the spline test fails, and the run then CRASHES (SIGSEGV; by the order the wire test, its result line is missing: check .t7o.log on ymini2). So the wire race may crash the program, not only refuse a body: a further reason for 0047, say so to the lead with the libraries. The 0047 half (programs n, all tests, standoffs under load, shapes) still runs; nothing of it is through yet. core-late47 still waits for the release: ymini's and spark's libraries are NOT built; vibe, vibe2, ymini2 are.
Then, each its own ticket on ymini2 (nothing on ymini or spark before the release is out):
1. picks: .cmatrix.py with b/cli as OLD and n/cli as NEW over q252 (how: .pr.sh in core-regr); name each changed result.
2. parity with b/par and n/par, and feature_times.py b against n (how: .dg.sh in core-regr).
3. clippy; g++-13 (/root/tmp/core/.g13.sh; vibe2 through the slot, or spark after the release).
4. bool's gate with a private OCCT on vibe2, each part its own slot ticket: copy c2/ball/{ball-build,ball-part,gate-ball2}.sh and c2/ge/guard.sh from /root/bool-scratch (OCCT_ROOT = a copy of /opt/occt with p47/vibe2's library); base = main's program with /opt/occt. vibe2's slot had 15 tickets at 15:21.
5. Lead installs, land, close the ticket in docs/TICKETS.md, clean up: worktree, branches, ymini2 agents/core-stand and tmp/core-s4/pf, ymini agents/core-stand47, spark ~/keep/core/p47.

## 1b. core-regr LANDED 11:30 as d5e3896995 (in the 17:00 version)
All green: 875 model tests, 20 of 20 repeats, parity sums equal (2,562/2,681), 0 of 3,118 features differ in 195 documents, 0 slower. qa times crash957 again on the candidate (0.04 to 0.34 s, at the 0.3 s limit; ymini was busy).
The worktree core-regr is still used for the probes (.dg.*, .pairs.py, .pr.sh untracked). After the P1: remove it, branches (core-regr-pre too), parked/core-regr, the copies on ymini, ymini2, vibe2 and tmp/core-s4/regr, reg, pb on both Macs, ~/tmp/core/pb on spark.

## 2. core-leftpick: landed (0aab51da) and cleaned up
Worktree, branches and all host copies are gone; its scripts and kept picks are in core-scratch/gentle. r.py and t3.py on the Macs read shapes.py from tmp/core-s4/tools now.

## 3. FILLET-FACE-CHAIN-VERTEX (the duct's lip underside): worktree core-vertex = parked/core-vertex, on main of 14:38, first test run done 14:5x
- The change: `in_line` (four edges at a vertex: a concave pick, two convex ones in line) counts as a mixed corner, the knife edge stays out (`stands_out`), the edge in line is rounded first; in blend_section.rs `folds_back` lets the ball run straight on along the wall instead of round the arc's circle. The old copy of the self-crossing-loft fix is dropped.
- ymini, .v3.sh (log core-scratch/reg1225/v3.log): 15 other lip, rail and bracket tests pass; `a_lips_underside_is_rounded_with_the_edge_in_line_beside_it` fails in all five cases. Ours / live, faces and mm3:
  small face 1 mm: 20, -38.3676 / 20, -38.1136 (2 tori, right). small two edges: 17, -2.7085 / 17, -2.7129. big face 1 mm: 22, -215.3913, no torus / 20, -216.1467. big face 5 mm: 20, -5675.6171, 2 tori / 20, -5621.7882. big two edges 1 mm: nothing cut (12 faces) / 17, -12.5125.
- Next: compare ours with live's faces one by one, the small duct first (live/core/fillet-face-chain-duct-1224/t1*.json, core-scratch/duct/lv.py prints live's faces at a vertex; .duct2.py builds the parts by CLI). Its target on ymini: agents/core-vertex, cloned from core-regr.
- Then the whole check as .rg.sh.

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
