# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-28 03:45 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-28 03:45 UTC)
00. YMINI IS LEFT ALONE UNTIL 17:40 UTC ON 12-28 (the user, by the lead): no ssh, builds, runs or copies there; its tunnel is closed.
00a. THE SHELL STACK IS REBASED: **parked/bool-shellstack 917f086ebc** (worktree bool-newton, branch bool-shellstack) = bool-round6 (sealed
   hollows + round hole, on the release) + the stack's four commits + the cone commit + the narrow strip's and the boss wall's (below). Five small conflicts; where faces fold the
   sealed hollows' rule replaces the stack's "wait for the slabs". It takes the place of bool-stack3/bool-stack4 in point 4.
   - Its kernel and brep tests: unit bool-stk5 on ymini2 (c2/stk/again.sh -> c2/stk/mac.out "STK END"), queued; NOTHING has run yet.
   - Made-up Shells, driver c2/slit/ws.ss (units bool-ss, bool-ssagain; c2/ss/cmp.out). The cone and touch parts: 504, 0 differ, 0 slower. The
     728 others: all as in the test's table (python3 c2/ss/exp.py c2/ss/hm/res.tsv). Against the sealed hollows alone (c.py c2/ss/hm/res.tsv
     c2/seal/hm2/res.tsv s) 49 differ: 46 walls the slab route lost, right in the stack, and three that go from Ok to an error, ruled right by the
     lead 12-28: neck-to-a-folding-block faces 0, 2, 5 at 1 mm outward (1.19 mm3 left of two 40 mm blocks; seen Ok in the driver only).
   - SLOWER, MENDED BUT NOT BUILT: three-blocks at 2 mm outward (3.4 -> 7.7 s of processor time) and blocks-with-voids_17_o2 (2.90 -> 3.56), same
     bodies. 401cbdf620 (mark_dead) and 917f086ebc (walls_past and cut_lost_wall load each body once) are for that. THE LEAD'S RULE FOR LANDING, by
     processor time in turns: same body, right in both: at most 20 % slower or under 0.1 s; a body that was wrong before may take longer, named in the
     ticket. Still too slow: a cheap test that no sheet is needed. Unit bool-rule (c2/ss2/rule.out "RULE END", rule.tsv: no OVER, every DIFFERS named).
   - The 211 private Shells on ws.ss: 207 as the sealed hollows'; two new Oks, both right by points; two crashed ONLY because the driver lacked
     shell_smooth.cpp (c2/slit/build.sh now links it and refuses a driver with functions missing): unit bool-two -> c2/ss2/two.out "TWO END",
     wanted: the first Ok with 44 faces, the second an error as now. Not counted as passed before that. Run all 211 again on ws.ss2.
   - When it lands: neck-to-a-folding-block faces 0, 2, 5 go into the ticket on main (dad756b5de has the text).
   - THE SLOW REFUSAL (the screws' 1 mm Shell, c2/rnd/s2.*) IS FOUND: 27 of its 35 s of processor time were up to 87,000 exact point-in-face
     tests on one narrow strip (the stack's own search, not on main or in a release). da9340deaf asks the face's outline first from the
     third grid on; the two coarse grids stay exact, so other faces get the same points.
   - A LOST WALL (SHELL-OUTWARD-BOSS-PAST-OPENING; main's builder too): the slab route cuts an outward wall at the whole plane of the opened
     face, so a boss past it, or another block's face in the same plane, loses its wall. THE PROGRAM SAYS ERROR THERE, not a wrong body: a
     check refuses it (tried in 0.4.110 and on main's of 12-27). Only the local driver, without that check, says Ok.
     Mended in by_slabs (walls_past): d78df86a6e, and b3538e6866 for faces in the opened plane. After the build, try it in the program:
     c2/ss/app.py (two blocks on a web, y=0 opened: right is 18,716.33) and app2.py (plate and cone boss: 4,342.30 and 9,348.91).
     The five cone parts
     were missing from the made-up Shells' test (hollows/expected.tsv); 168 rows added. By plain formulas (c2/ss/csg.py) 164 of 166 volumes
     and all 440 differing points are right; the other two are the lost wall's, their rows hold the right volume. Two rows (cone-side-m and
     -p face 7 Inside 2 mm) say "error" UNCONFIRMED: the local driver gave nothing in 100 s; see what the Mac says.
   - NONE OF THE FOUR LAST COMMITS IS BUILT YET: unit bool-ss2 (c2/ss2/go.sh, source ss2/src -> go.out "BUILT", the screws' row, "side5" twice: 9,348.91 mm3,
     "HOL2 DONE", "SS2 END") builds on spark after 03:50, when the recordings there are done, and runs every made-up Shell again. Compare
     ss2/{hol,hm}/res.tsv (key s) with ss/{hol,hm}/res.tsv: only outward Shells with the part past the opening may differ, by the wall.
     bool-stk5's tests on ymini2 run on da9340deaf, before the boss wall and the new rows: the made-up test has to run again on 917f086ebc.
   - Order (lead 12-28 03:03): sealed hollows' gate and landing, then this stack, then the leftover picks, then core's parked/core-corners (one stack, for my gate).
00a2. THE GOGGLES' MISSED OVERLAPS, DESIGN (lead 12-28; nothing coded). OCCT's common hands out whole pieces of solids: one open edge anywhere in the pieces inside
   leaves the body unsplit, so the ENTIRE overlap is lost, no error. That fits both known pairs (read in its source; to be shown by the probe).
   - PROBE FIRST: c2/ovl/why.cpp, unit bool-why (after bool-ss2's small build; here only) -> why.out "WHY END", w-de7b.out, w-de7b-t.out, w-ca61.out,
     w-ca61-t.out: the merged edges by name, dropped crossings, faces whose pieces don't add up, open edges inside, and the pieces sewn at 1 to 50 um.
     It has not been compiled yet: "WHY NO BUILD" = mend it. bool-ovl2 asks all 308 empties by points (c2/ovl/all2.log "OVL2 END", all2.out).
   - (1) TELL: where two faces cross at an angle, inside both, the two bodies share material and the crossing is an edge of any right result (two bodies). So
     a section edge missing from the result = wrong; costs next to nothing and sees thin strips. With it 0055's points per face, for lost crossings.
   - (2) MEND, each try judged by (1) and by volume: copies with tolerances brought down (finds the first pair, 1,196.13 mm3); then the pieces inside
     the other, by points, sewn to a closed valid body from the same intersection (only if the probe shows they close). Halving and fuzzy values don't help.
   - (3) Else Interference names the pair as overlapping, not computed; never "apart". A Cut or Union that would go from Ok to Error: the lead first.
00a3. THE 52 RIMS (CUT-HOLE-RIM-TWO-EDGES): CAUSE FOUND, FIX CODED, NOT BUILT, NO TEST: parked/bool-rim2 9307ef983f (on main). The hole (9, -4.5) alone, main of 12-27:
   OCCT starts the rim 3.4 degrees beside the seam and closes with a two-point chord, 0.0013 mm off the wall, at 0.0296 rad to the rim, so join_loop_pieces
   leaves it. Now chord_on_faces makes the faces' true curve there and the pieces join; saved documents (legacy topology) keep theirs. TO DO: a test
   (the lofted body of features_c.rs "the_round_rims_of_many_dimples…"; the 8 holes of the ticket: one edge a rim, volume as before; its picks become exactly 13),
   build, 52 holes: 106 edges as live, then the full gate. Tools: c2/rim2/ex.py, tan.py.
00b. LINEAR RAIL (-70 0 4.675) 1 mm inward: ITS NEW OK IS RIGHT (Error in 0.4.115-0.4.118 on Macs, Ok since 0.4.119, 3,081.6719 mm3). By
   points: all 19 missing are nearest the rim of the opened hole's floor (r 3, z 3) and lie outside the hole's opened wall (r > 3), where no
   wall belongs; the 8 extra are corners where two offset faces meet.
00c. DISK: vibe2 ~/agents/bool-lpar/target (6.8 GB) is KEPT: the sealed hollows' gate and 0055's build in it; drop it after GATE55 END.
00d. THE SEALED HOLLOWS' GATE IS READY (35 slowest made-up Shells, three runs each: at most 1.1 times main's processor time) and starts by itself after qa's VIBE120-DONE (bool-free). Its walk and times parts said "fine" with
   nothing compared; now they end "NOT COMPLETE" unless every document was read (c2/seal/gate/sg.sh, the same on vibe2).
0. CORE'S SPEED FIX: NOTHING OPEN ON BOOL'S SIDE (lead, after 01:08). Gate green (00:21), queued for main as db897576, release 8a590b2d.
   SPRINGS (told the lead 01:08): 12 runs each, the same error, 0.4.118 / old main / fix 1,546 / 1,643 / 1,559 s of CPU, peak 5.3 / 5.4 /
   4.8 GB: no slowdown. Three of the 36 readings ran into a memory pause and read too low.
   LOFTMIR-LOFT AND MOTOR-MOUNT-JACK (hung on main, Ok with the fix and 0.4.118): right by points, 781 of 782 and 464 of 465.
   Tool: c2/soon/ef/wallm <part> <removed faces, by commas, from 0> <result> 0.001 4000 (winding numbers over a mesh; OCCT's classifier,
   which `wall` uses, misread 124 points of the loft).
0a. THE JACK: CLOSED. Five runs each on vibe2, in turn: fcd512dd 73 faces, 8a590b2d 59, the same volume and time, never another answer. Not
   chance and not the machine: fcd512dd's branch lacks d04b245634, which takes out edges inside faces (SHELL-SPLIT-OUTER-FACES closed).
   c2-extension-spring out 1 mm (-12.2578 0 1.8298): qa's Mac table has 63 s in 0.4.118 and 49 s in 8a590b2d, Error in both: not slower.
0b. THE QUEUE ON VIBE2, all by itself, each part after the one before, tickets of 38 minutes at most:
   bool-free waits for qa's alert "vibe2 8a590b2d: VIBE120-DONE" (its wait for "USERDOCS" would never have ended; repaired 01:20), then
   the leftover picks (c2/gate/rep/run2.out "ALL END") and the sealed hollows' programs (c2/seal/gate/build.out "BUILD END 0");
   bool-sealgate (c2/seal/gate/gate.out "GATE END"); bool-isectv (c2/isect/v/go.out "ISECT END");
   bool-g55e: 0055's gate (c2/o55/gate/go5.out "GATE55 END"); bool-rounds: the rail Shells' count (c2/newton/rounds/go.out "COUNT END").
   0055 is rebased on the release: parked/bool-lost2 298db63a81 (one conflict, lib.rs's list). ITS CI ISN'T STARTED: start it after the cut.
   The rail work is rebased: parked/bool-newton2 a238dc2847. The count says which recorded Booleans found MORE groups in a later round and
   still ended Ok (GROWS, end Ok): those an early decline would lose. None: decline at the first growth over 50.
0c. 0056's FOUR MEMORY PICKS HAVE NOT RUN. NOT GREEN. c2/slit/g56/go.sh stopped after its build; its program went with spark's bool-slitp
   (deleted 01:01, tables in c2/slit/pk/spark-last). Library: /root/keep/bool/occt56/spark. Build again after the cut.
1. CORE'S GATE IS GREEN (told core and the lead 21:06; accepted): f3a10e43c0 against main f087fd214a. core lands it as 7e07346bb6.
   - Picks: 12 WORSE, all Error in v0.4.111 too; the -9 was pickmatrix.py's own 120 s limit. Again on main and branch in turn, by
     processor time (c2/gate/pk4: pkrun.py, out1.txt, out2.txt, reader cmp.py): the same error on both, no real difference in time
     or memory. The 7 old Oks the run never reached: same bodies (ok.txt). Bounds: 231 documents, 924 runs, 8,238 statuses, 0 differ.
   - THE 202 PICKS (main before core's gate, cli-b-coreg, against f3a10e43c0, cli-n-coreg): 185 have run on both, no Ok became an
     Error. I ended the run at 22:26 for memory. The ones a pause fell into and the 17 left run after the gate by themselves: unit
     bool-pkafter2 (g1225/pklate.sh -> pk4-re.out, pk4-all.out; c2/gate/pk4/late.out "LATE END"). Read: copy the file
     to c2/gate/pk4/part.out, `python3 cmp.py part.out`: DIFF, SLOWER, MEM and ONLY count.
   - MAYBE WORSE, in work: c2-extension-spring, Shell 1 mm outwards, same error on both, but CPU and peak in one run: (-0.728 0 2)
     38 -> 97 s, 1.2 -> 2.4 GB; (-0.7919 0.5 2.5) 31 -> 56 s, 1.1 -> 1.7 GB; (10.8019 0 1.8298) 55 -> 178 s, 1.8 -> 5.4 GB;
     (11.8332 0 4.7423) 143 -> 134 s. Unit bool-pkafter2 runs all four three times, one at a time (g1225/pk4-sp1..3.out; c2/gate/pk4/re.out
     "RE END"). If it is real (lead): name the commit (first guess: the work counted on every thread, 13eaf8c74a) and send the case
     with both numbers to core BEFORE 03:30; the lead then decides.
2. SLIT EDGES: LANDED 21:37 as d04b2456 (7630ca5235). Now picks7's comparison against main as it is, save the tables, then the spark clean-up. picks6 clean. picks7 through: all 16 fail on main and slit alike,
   at most 15 % more CPU and 4 % more memory (told the lead; table c2/slit/pk/big7-final.jsonl, reader cmp7.sh). None over
   20 GB. Once LANDED: save the tables, then delete spark ~/agents/bool-slitp and my picks output folders there (lead), but
   bool-g56 (0056's picks, c2/slit/g56) runs in bool-slitp since 20:41: let it end first.
3. ROUND HOLE: NOT in the 05:00 release. The new Oks of the big run belong to it, not to the slit edges: the CLI was both
   changes together. Housing's four are right. c2-config-parts-screws, 1 mm, two socket sides: WRONG (the shank's core
   stays solid). draft-pool-hang 2133 and b184: the right body isn't exported yet (c2/cl/bod/body.py took a 13-face body;
   the wanted one has 39 faces, 22,634.76 and 22,869.87 mm3). Linear rail (-70 0 4.675) 1 mm: c2/slit/wn's body misses 2
   of 327 points, near face 24's rim at z = 3; not judged. Fix the screws (right or an error), then the next release.
4. (22:21: shell.rs:1286 fixed: 1439e5e62f = parked/bool-stack3, 6b9c6d4065 with that one line changed. Its kernel and brep tests are
   queued on ymini: unit bool-stk2, c2/stk/mac.out "STK END". bool-stack4 still sits on 6b9c6d4065: rebase it.)
   STACK, next release: the cone fixes are finished, local branch bool-stack4 = 275d96991e on 6b9c6d4065 (not pushed).
   - Compared: made-up, kept and private Shells, in and out: only cone-ring and cone-side change (both right by points) and
     two private bodies lose two edges at the same volume. Runs left alone, ended (c2/cl/left.out): 13655d43da6b7386 the same
     error before and after (76 / 71 s); cone-side 7-0-2 no result in 280 s before or after.
   - The stack's driver (c2/q/ws.fin) turns down the screws' 1 mm Shell only after 60 to 257 s: refusal too slow.
   - Then: bool-soon on bool-stack4 once bool-stk ended, the five hollows' rows for expected.tsv from
     made_up_shells_keep_their_hollows, push as parked/bool-stack4, g++ 13, kernel tests, Mac tests, corpora, gate.
   - live2 (19:5x): loft-mirrored outward 2 mm, top removed: 4,078.9043 mm3, 11 faces; ours 4,078.967 and, mirrored,
     4,078.387. The same on main, holds nothing. The TOP removed inwards is 1,547.1023 (1 mm) and 2,807.4767 (2 mm),
     11 faces; 1,185.1608 and 2,220.5731 are the FLAT SIDE. No test or table of mine uses those two.
     Data: live/bool/shell-smooth-rim-1227/lofttop-t*.json, loftout-t*.json.
4b. SEALED HOLLOWS (lead's ruling 12-27 23:11): a Shell also hollows what its opening can't reach, as live. parked/bool-seal2 =
   **88b475e0a2** (worktree bool-coreg, 7 commits on core's db897576; changes common.cpp, shell.cpp, shell_sheets.cpp and tests). NOT TO LAND
   before v0.4.120 is cut. ITS GATE RUNS BY ITSELF:
   - Programs: unit bool-sealbuild (c2/seal/gate/build.out "BUILD END"), after the springs: vibe2 trim/cli-main = db897576, cli-seal.
   - Unit bool-sealgate (c2/seal/gate/gate.sh -> gate.out "walk END", "pin END", "times END", "pout END", "GATE END"; <part>.log; vibe2
     trim/sg.sh): walk = every body after every feature of the 37 public documents with a Shell and the private ones: trim/walk.diff IS THE
     LIST OF CHANGED VOLUMES BY NAME the lead wants; pin / pout = 796 inward and 788 outward Shell picks at both sizes, judged
     by pickpair.py (LOST, newly Ok, other body, dearer, NOT MEASURED; fails with nothing to compare); times = features_times on the 37.
   - Mac: every kernel test and clippy, c2/seal/mac5.out "SEAL END" (unit bool-seal5; the earlier run of the Shell tests was green but for
     shell_corpus_time, which needs a corpus the Mac hasn't).
   - Every recorded and made-up Shell against main again: c2/seal/cmp2.out "CMP END" (unit bool-sealcmp), then in c2/seal
     `python3 diff.py hm2/res.tsv` and `python3 diff.py /root/tmp/bool/seal2/res.tsv` (private, stays here). Before the last merge: 728
     made-up 0 differ; 211 recorded 3 differ: 1b21da33 (48 faces, live's 49 with one imported face more; 4 s instead of 23), two refusals
     (0b0f65ef 0.80 -> 1.52 s, 26e07a19 45 -> 53 s of CPU).
   - All three of live's bodies right: 4470, 3510.7298, 3515.3773. 88b475e0a2's last commit makes the test setting NOSHAPE_OCCT_THREADS wait
     for a busy pool (it ended the program): compiled, tests running.
4b2. ITS PART ON THE MAC AND THE RECORDED SHELLS (01:14): unit bool-sealmac (c2/seal/mg/run.sh -> run.out "in END", "out END", "spring END",
   "MAC END"; in-N.log, out-N.log): both programs are built on ymini2 (~/noshape-host/bool-keep/seal), 359 inward, 353 outward and 32 spring
   picks of 27 public documents wait there in 35-minute tickets behind qa (qa goes first till 04:00). Clean up afterwards: that folder,
   agents/bool-newton/target, agents/bool-coreg. Mac tests and clippy: GREEN (mac5.out rc 0). Recorded and made-up Shells (CMP END):
   728 made-up, no body differs (6 slower rows, taken while the core was shared: time them again); 211 recorded, no Ok lost: 1b21da33 has 48
   faces for 49, both 381 of 382 points, 4 s for 23; 13655d43 builds in 67 s where main's side had no result within its shorter limit.
4b3. ROUND HOLE'S TWO PICKS ARE RIGHT (01:21, c2/rnd/ptm3.out): draft-pool-hang 2133 and b184, 39 faces, 22,634.7563 and 22,869.8700 mm3.
   887 of 894 and 877 of 884 points; the 7 left all lie past the opened face's plane, beyond the rim; the 2 extra each lie in the mitre
   at a reentrant edge (within 1 mm of both faces' planes, 1.34 and 1.21 mm from their edge). Left: its own gate, after the cut.
4c. ROUND HOLE (SHELL-ROUND-HOLE-LOSES-FILLETS): parked/bool-round6 = 9d9b973dee, on 4b (worktree bool-newton). The slit edges are on main
   (d04b245634). The two doubtful screws picks (body c2/rnd/s2.brep) are errors on it on this machine, as on main, so right by the ruling "right or
   an error". Unit bool-rnd (after CMP END): draft-pool-hang 2133 and b184 by points, c2/rnd/run.out "RND END". Then its own gate with
   the same tools (a third program: put shell_sheets.cpp into the tree as trim/seal.sh does).
4d. INTERFERENCE SPEED-UP: parked/bool-isect2 = c298b067fb on db897576. Unit bool-isectv (c2/isect/v/go.sh -> go.out "ISECT END"), after the inward
   picks: builds vibe2 trim/cli-isect, then Interference on every public tab and the goggles, main's program against it. 0 differ -> land.
5. P1 INTERFERENCE-ERROR-SAYS-NONE. FIRST STEP LANDED as 2d2ccc04d3 (an empty common with OCCT's acquired-self-intersection warning is an
   error for Interference: path "occt_doubtful", common_sure). Its copies on spark and vibe2 and parked/bool-doubt are deleted.
   - TESTS GREEN on ymini 22:05 (5 of 5). PUBLIC CHECK DONE there: 231 documents, 504 tabs, no failed tab, SIX pairs newly named:
     cli-fillet-segv Part 1 with Parts 3, 4, 13, 14, 15; cli-draft-hang Part 2 with Part 3 (c2/doubt/out-mac.jsonl, reader named.py).
   - THE NEWLY NAMED PAIRS ARE RIGHT TO BE NAMED: by 4,000 points each the five of cli-fillet-segv share about 540 to 670 mm3 that
     Interference left out until now. The sixth (cli-draft-hang, record f8fef91e in c2/doubt/rec): see the state file's last lines.
   - GOGGLES FILE GREEN 22:31 (c2/doubt/gog.jsonl): Lower shell x Face foam named in the assembly (= de7b0b7f), Face foam x Face
     plate in the studio Face side (= ca6165a9; one rigid instance, so the assembly doesn't compare them). Lower shell x Face frame
     named as before ("inside out"). Nothing that is apart is named. The sixth public pair overlaps too, about 29,363 mm3.
   - ON TOP, SPEED: parked/bool-isect 05b3c78a91 leaves out pairs of one rigid instance (the goggles check took 276 s). Tests green on ymini.
     Before landing: its CLI on the goggles file (vibe2) and the public documents: same names, less time. c2/doubt/gog.sh, survey.py.
   AFTER IT, P2: interference_misses takes over 2 min (qa checks 0.4.118). Pairs run one after the other, single empty commons take
   up to 76 s, and assembly/analysis.rs instance_interferences also computes pairs of ONE rigid instance and drops them. Plan: skip
   those, run pairs side by side, a cheap check for "really apart" before OCCT.
   HALVING IS NO FIX (c2/ovl/sp.cpp, sq.cpp): ca6165a9 all pieces unsure or wrong; de7b0b7f tightened gives 1,196.13, but common
   and rest miss 96 mm3 of the whole. Tightening vertices alone made it empty WITHOUT a warning.
   FIRST PAIR, cause found: record de7b0b7f in /root/tmp/bool/gog/rec (private; vibe2 and here only): the
   88,747 and 70,494 mm3 bodies. OCCT's common is empty and "valid"; right is 1,196.13 mm3, 10 faces (points: about 890 to 970).
   - Two vertices of the first body have a tolerance of 3.8 mm though they lie exactly on their edges' ends. With both bodies copied
     and tolerances tightened (ShapeFix_ShapeTolerance 1e-7, BRepLib::SameParameter, UpdateTolerances) OCCT finds the overlap, valid.
   - SMALL CASE from plain numbers (c2/ovl/sm.cpp): box (0,0,0)-(40,40,20) mm, its two vertices at x = 40, z = 20 with 1 mm
     tolerance, and box (39,-10,19)-(50,50,30): 40 mm3 shared, answer empty. OCCT warns BOPAlgo_AlertAcquiredSelfIntersection at
     1 mm, but at 2 and 4 mm it is empty WITHOUT a warning. One wide edge, 1 mm, under a plate: 1,244 for 1,600 mm3, not empty.
     Not yet tried through our own kernel (kernel::common).
   - FIRST STEP, next release (lead): warning and an empty common = an error, so the check names the pair as not computed.
   - THEN: boolean.cpp's retry for "no interaction" (~12412) asks tools_reach_in, which looks only just inside each face's middle and
     misses this pair; and when no retry helps it keeps the empty answer without a word. Add: again on copies with tightened
     tolerances (as the retry with baked locations does, history by index), where an input's vertex is far looser than its edges
     need. Our Cut or Union going from Ok to Error: the lead first.
   - SECOND SILENT PAIR, record ca6165a9: the 70,494 and 46,572 mm3 bodies, roughly 190 mm3 shared by points (2 of 2,000, so only
     about; e.g. at (56.02, -28.21, 11.75) mm). ANOTHER CAUSE: widest tolerance 0.005 mm, and tightened it is empty all the same
     (40 s), but OCCT warns, so the first step should name it. Its real cause is open.
   - All 106 empty commons by OCCT looked at with 250 points each: these two share, a small overlap could still be missed; the
     empties of our own Boolean (path rust) are not looked at. The whole check took 1,995 s here and named only Lower shell and
     Face side ("inside out"), which isn't tried with tightened tolerances yet.
   - Tools: c2/ovl (ovl = volume shared by points, cc = OCCT's common whole or trimmed, tt = needed tolerances; b.sh builds on vibe2).
   Then SHELL-ROUND-HOLE-LOSES-FILLETS, then the slow rail Shells.
Limits: at most 3 worktrees, 40 lines of 160 characters per command, the turn ends at 180k.

## WAITING UNITS (start nothing twice)
- bool-g55e (bool-g55c is dead, never use go4): 0055's gate, see 0b. Script finished 12-28: new parts joined (the join check under 5 % of OCCT-made unions'
  processor time, g55-joined.py) and times0-7 (feature_times, all documents), and g55-verdict.py ends it with GATE55 GREEN or NOT GREEN by part.
  Both scripts pass their own planted cases; the parts themselves have not run. Unions still unlike go into the ticket by name; the lead installs.
- bool-pv: 1,688 picks of the stack on vibe2 after it, c2/pv/go.out "PV END", pv/cmp.txt. No Ok of v0.4.117 lost; the
  five sprockets stay Ok; loftmir 2 mm stays an error unless live2 confirms it.
- bool-gouts: bool-outside's gate after 0055's, c2/gate/outs.out. bool-outsm: its Mac tests, c2/outs/mac3.out.
- (bool-newton2 has ended: parked/bool-newton now c7778706ce, clippy repaired but not rerun; the Mac tested 93cb5e9388 only: brep green, CLI
  built. The rail's 32 Shells: same results, NOT faster (510 -> 503 s). The union of 90 slabs wants 5 rounds of merged vertices (1395, 1792, 3994,
  446, 80 groups), then "two edges leave a vertex in one direction"; more rounds are slower. Next: decline where hundreds are found in round 0,
  and why the slabs' vertices are 1e-5 apart. c2/newton/{nm,diag-3,diag-12}.err. Later release.)
- bool-stk (ymini): all kernel tests + clippy of the stack 6b9c6d4065, c2/stk/mac.out "STK END". It starts after "MDIAG
  END" in c2/mouth/mac/diag.out; bool-mdiag is withdrawn (its pid 21877 ended by me): if that line is missing, append it.
- bool-g56 (spark): 0056's memory numbers, c2/slit/g56/go.out "G56 END"; waits for BIG END, 36 GB free per pick.
- bool-jf ended: the imported jack builds at faces 1 and 6 to 11 where it hit the limit before, none lost. bool-hol ended:
  504 made-up Shells, only what point 6 names is wrong or unlike its twin (c2/hol/res.tsv).
- The lead's order units set tickets aside (slotq.aside, ~/.slot-aside*): leave them alone.
- CI of parked/bool-outside-ci2 starts again by itself after the release's CI.

## WORKTREES (exactly three)
- bool-coreg (f3a10e43c0): core's gate; remove when it has ended. Then g55c makes bool-loose, gouts bool-regroup.
- bool-soon (6b9c6d4065 = parked/bool-stack3): keep clean until bool-stk has started. The header links in c2/ball/inc,
  c2/g/inc, c2/g/inc2 point at it: repoint them before it goes.
- bool-newton (c7778706ce = parked/bool-newton): also borrowed for handoff lands and the slit land.

## BRANCHES (all pushed)
- **parked/bool-stack3** = 77f1dda76a + one tmp commit (slit + round; drop it once both landed) + H, F, sculpt and
  fixes. Next release: private 211 Shells, made-up set, Mac tests, clippy, CI, feature_times, full gate.
  - The red chamfered-hole test is FIXED in 6b9c6d4065 (cells_of in shell_sheets.cpp): OCCT put a boundary lying round the
    hole's small pocket into that pocket, depending on how the part lies. 15 of 15 turned, moved and mirrored copies are
    right here (c2/mouth/mv.sh; 7 were wrong before), g++ 13 compiles it; the Mac's tests are still to run.
  - Notes for landing: n1 also becomes an error, draft-pool-hang goes back to today's body. Release-note line: "Shells to
    the outside of a part whose opened face runs smoothly into a rounded edge now go on past the opening, as in Onshape".
- **parked/bool-outside** 86e605bb21: BOOL-FOIL-LOSES-WALLS (tell psui), CUT-HOLE-RIM-TWO-EDGES (tell core),
  SOLID-NEGATIVE-VOLUME (STATUS rows of c2/pile/late3.sh on spark decide the script guard; restart it after PK END and
  G56 END). An Ok that turns into an error needs the lead's word.
- **parked/bool-newton**: SHELL-RAIL-OUR-FUSE-SLOW and the slabs our Boolean declines. New tests never compiled; needs
  bool's gate (corpus, parity56, knurls at 0 differences) and feature_times.
- **parked/bool-lost** 63f1f897e6: OCCT patch 0055 (GOGGLES-BOOLEANS, P1), CI green on all three systems. Library in
  /root/keep/bool/occt55, NOT installed; own gate, own install.
- **parked/bool-grid** 3755d72caa: 0056 (SHELL-NUTS-MEMORY's rest: sprocket 8.4 GB, screw 6.4 GB). Kit
  /root/keep/bool/occt56, NOT installed; own gate after 0055.
- **parked/bool-loose-m** 8194564fbc: E, needs 0050 installed; only n08, n09, n10 may be new Oks.
- **parked/bool-beside** 68e450f265: 0051 + test. WORK in crash_inputs.rs is a placeholder: set it between 224,332 (with
  0051) and the count without it. Gate: c2/o51/gate/g51-go.sh <worktree>. Tell core (fixes 80169a's fillet fuse).
- **parked/bool-oppose-m** 36503c7647: UNIFY-OPPOSITE-CYLINDER-FRAMES, own gate after H, lands alone; ticket heading.
- parked/bool-step-rims, -torus, -piece (0052), -sprocket, -sleeve-seams, -sleeve-lines; core's parked/core-sections
  (bb6227d88c) goes into a gate after H and E.

## WAITS FOR LIVE2 (live/REQUESTS.md, 12-27 09:02 and 11:09; 12-26 07:58 part C)
SHELL-LOFTMIR-1MM-RIM-TWICE, SHELL-JACK-THIN-SPOTS (c2/jt/VERDICT.txt), the neck rule.

## NEXT, WHEN NOTHING ABOVE IS READY
- Made-up Shells for the gate for good: about 5 mirrored cone parts and 5 to 7 touching walls from c2/hol/b, once
  known right (twins equal, points clean): tests/data/shell/hollows + rows in expected.tsv, on the stack.
- SHELL-INWARD-HALF-HOLLOW: housing-draft's bottom face takes 51 s; only if it comes under 30 s.
- SHELL-OUTWARD-LEAVES-SLIVER (build it), SHELL-SPROCKET-OUTWARD, SHELL-OUTWARD-CORNER-GAP, SHELL-FUSE-EMPTY-SHELL,
  the picks still wrong in SHELL-OUTWARD-SMOOTH-RIM, sculpt's strips and concave sharp edges.
- **parked/bool-rbonly** 48f799c1c2 (rb.sh: NOSHAPE_RB_ONLY=1 never builds here; vibe2 before here otherwise): tested
  with a stand-in ssh and once on spark. Land it after core's gate, so its check doesn't load vibe2.
- Other callers that trust OCCT's solid classifier alone; the overlap test into shellpicks.sh; corpus gaps.

## RULES THAT BIND ME (details in DECISIONS)
- No Ok of v0.4.116, v0.4.117 or main may be lost. A wrong body is worse than an error, so a new Ok counts only when
  checked by points. Where the sheets can't build, today's body stays. Any Ok -> Error: the case to the lead first.
- Before queuing: 211 private Shells with the change and its parent, corpus + parity56 at 0 OCCT differences, knurls,
  picks, feature_times (v0.4.118 against the change in turns): not both 20 % and 0.1 s slower.
- Bound work by steps, never by the clock. An OCCT patch gets its own gate and library; only the lead installs.
- Host rules: one ticket of mine at a time on spark and per Mac; vibe2 through ~/bin/slot at nice 15, at most 30
  minutes a part. This machine: no compiling, one core (15) at nice 19 under MemoryMax=5G.
- Private (vibe2 and here only): goggles, hat*, dock, shellcorpus, bool-corpus, parity56, /root/tmp/bool. Never to a Mac,
  spark, live or the repo.
- Deletes: full literal path, one at a time, after looking inside and searching the queued tickets for it.
- Reports to the lead: landings, verdicts, failures, decisions. Ids only from /root/lead-scratch/roster.md.

## HOW TO RUN
- Syntax check of the kernel's C++ (spark): rsync crates/kernel/cpp/ to spark:agents/bool-drv/chkout/, then
  c2/bean/chkout.sh with shell shell_sheets boolean common shell_smooth rust_boolean ("<file> rc 0").
- Whole-Shell driver of a tree: c2/q/bws.sh <tree> -> c2/q/ws; `./ws part.brep case.txt out.brep` (no Rust Boolean in it).
- Checks: c2/soon/ef/wall (inward), wallo (outward), cls (mm); two result files: c2/bean/cmpres.py <res.tsv> b,n.
- Gate: c2/gate/go.sh; 0055's: c2/o55/gate. The build checks its sources and deletes old binaries first.
- Mac tests: rb.sh with NOSHAPE_RB_ONLY=1 and NOSHAPE_RB_HOST, always as a systemd unit writing to a file. Swapped OCCT
  library: `touch crates/kernel/build.rs`.
- Handoff land: in bool-newton `git checkout -B bool-hand2 origin/main`, commit, land.sh as unit bool-land-hoNNN with
  NOSHAPE_LAND_QUEUE_HOST=vibe2, then back to bool-newton. Next number: ho260. This file stays short: old state goes
  to the archive, not into longer lines.

## CLEAN UP (exact paths, after searching queued tickets)
- After core's gate: worktree bool-coreg; g1225/{bnd,cli-tn-coreg,cli-tb-coreg,kbin-b-coreg,kbin-n-coreg,cli-b-coreg,
  cli-n-coreg,run-coreg}. After its timing: ymini2 bool-keep/coreft.
- After the slit and round lands: their parked branches, c2/slit, c2/half, /root/tmp/bool/{slit,round}, spark
  ~/agents/{bool-slitp,bool-drv-slit}, ymini2 bool-keep/{slit,round} (newton's run reads round/cli-round).
- After NEWTON END: c2/rail/{cli,cli.sym,tools,tools2}, vibe2 ~/tmp/bool/cli119-sym, ymini2 bool-keep/newton.
- The long list for everything older: item 29 of /root/bool-scratch/state-1227-1842.md (this machine only).
