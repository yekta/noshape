# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-28 15:47 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-28 15:47 UTC)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
A. LEAD'S ORDER (14:32): THE SHELL STACK'S GATE FIRST, THEN core's fillet change, gated ON core + stack (on core alone if the stack fails). Both for 0.4.122
   (05:00 cut), both on main by ~02:30; if there is time for one only, the green one lands and the other waits for the next release. All on vibe2; nothing big there
   outside its slot; its builds pause and go on by themselves, never restart one. Until about 16:45 qa's three candidate runs go first in the slot.
   core's final sha comes "by 17:00" (relay file core-to-bool-1228.md; branch parked/core-all5, not final; d03cc3d311 merges clean on the stack). THEN ONE COMMAND:
   `bash c2/mc/again.sh <sha> stack` (or `main` if the stack has failed). It makes the gate copy, builds it (unit bool-mcb2 -> c2/mc/build.out "MCB END") and queues all seven
   tickets at once (unit bool-mc, c2/mc/gate.sh -> gate.out "MC END"; ticket pids in c2/mc/tickets): pair1 = 242 documents + own chamfer picks, pair2 = own edge +
   face, pair3 = public edge + chamfer, pair4 = public face, times0-2 alone. A ticket looks for the program at its turn (vibe2 trim/mcq.sh); not there: says so, ends, queues again.
   ITS TICKETS IN BEFORE 17:12 (the nightly tests queue then). If the sha is late: send the lead the ticket pids, they get put ahead of the nightly tests.
   On `stack` the baseline is cli-stack (trim/mcs.sh), so only core's own differences show. On `main` it is cli-mb (09129003a6, BUILT 14:46): start c2/mc/basewalk.sh as unit
   bool-basewalk first (the baseline's half of the walk; output c2/mc/basewalk.out).
   By name in the times: core's changed place, dock's "USB Pencere R" (253 ms in v0.4.120), "Kapak Alt R" (156 ms). Tell core keepvert goes with bool-sewn's gate.
A2. THE SHELL STACK: bool-stackland = parked/bool-stackland = 4fe267e975 (the bool-soon worktree stands on it, leave it there). x86: brep green 14:42, the kernel
   suite GREEN 14:55 (824 ok, 0 failed, 144 ignored; unit bool-x86 -> c2/stk/x86/all.out "X86 END brep 0 kernel 0"). PROGRAM BUILT 15:26, ITS FOUR TICKETS QUEUED 15:26 behind qa's (cli-stack = bd2a5817fb): unit bool-stg ->
   c2/ss2/gate/go3.out: walk, pin, pout, times, a ticket each, "STG3 END"; its program is built ahead by unit bool-pre (ss2/gate/pre.out "PRE OK"; gate copy bd2a5817fb,
   tag bool-stack-gate). Baseline = cli-seal's stored results (main's kernel has changed since only in mesh*.cpp). The trial in small runs before it in the slot:
   unit bool-dry2 -> c2/mc/dry/dry2.out "DRYRUN END": READ IT when it has run (the lead set its ticket and the pool's behind qa's, ~/.slot-aside-after). ymini2: unit bool-mact -> c2/stk/mg/all.out "MACT END", a bonus.
   If a test is red: mend it first, name it to the lead. Then clippy, rebase, land.
   After landing tell the lead: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; SHELL-INWARD-WALL-STOPS-SHORT by name for qa;
   neck-to-a-folding-block 0, 2, 5; three-blocks_05/27 outward; the slower ones by name; documents whose volume changes; send qa the slow cases.
A3. SLOW MADE-UP SHELLS (GO4 END: 1,232 rows, c2/ss2/slowrow.py): covered by the ruling (DECISIONS 178a790388, 83d44a4a7e): the nine, neck_03_i1, neck_09_i2,
   neck_11_i1/_i2, three-blocks_09/16/21_i2 (inward; their walls really are too thin). Name them in SHELL-GIVE-UP-SOONER when landing. The outward four: mended (A2).
   bool-sooner (a716ff33a9, c2/ss2/soon) helps little: not in the stack.
   parked/bool-housing2's last commit takes about a third to a half of the extra time off them (one round each, c2/ss2/h2t.out), none of it all.
A4. INTERFERENCE SPEED-UP: parked/bool-isect2 rebased = 4d8e0bc2c3. Its gate has NOT run (the build refused, main had moved): c2/isect/v/go2.sh 4d8e0bc2c3 after core's
   gate, "ISECT2 END 0" and 0 differ, then land.
B0. LANDS AFTER THE STACK, one gate for all: parked/bool-housing2 3ae3de93f7 (long splines + housing, on the stack; driver vb/ws.h3) + parked/bool-sheetfast 698f0efedb
   on it (B2; it also mends boolean.cpp's Apple clang warning). No Rust tests, no gate yet. bool-longspline, bool-housing and their spark run are replaced by this.
   STOPPED (I had deleted its driver; spl/long7.py with ws.s7 takes its place, see B1b): bool-long11 -> spl/priv11.out "PRIV11 END" (the "DIFFERS" so far were only timeouts), spl/long11.out "LONG11 END" (then python3 spl/long11j.py), cure.out (C).
B1. LEFTOVER PICKS, judged (vibe2 g1225/pjudge.py <out>): redo 40 of 40, ps 10 of 10 same; all: 197 of 202 same, 3 springs slower (known), linear-rail
   (-100 0.0036 3.1922) out 1 mm NOT MEASURED (ended from outside), draft-pool-hang-2133 (-30.4021 -3.3864 21.33) out 1 mm Ok -> Error between two OLD programs: run
   again with 0.4.118, 0.4.120, cli-main, cli-seal: unit bool-pool -> c2/gate/rep/pool.out "POOL END". A real lost Ok: to the lead with the case.
   "slow" (g1225/tick.sh slow) and hv/run2.sh: ended by vibe2's guard 13:30 while waiting, NOT RUN; queue again after core's gate.
B1b. SLOW REAL SHELLS, OFFSET SHEETS BEFORE THE SLABS (15:48): parked/bool-sheetsfirst 09b5b84208 on bool-sheetfast, COMPILED (vb/ws.s8); sources c2/ss4/cpp (= the
   branch; clean copy ss4/shell_sheets.clean.cpp). Inward, just before the slabs: one go with all the sheets, 400k steps. Also in it: drop_loose (a wall piece that
   hangs on no kept face goes: plate-with-rounded-hole face 8, 2 mm, had a loose ring of 127.48 mm3; now the table's 13,893.00), loops_in_turn (a cylinder's window whose
   curves the fuse left a turn off made the cavity invalid; tool ovl/inv <brep> names invalid sub-shapes), and "nothing left to hollow" said at any of the sheets' turns.
   CPU s: jack 1 mm (face 15) none -> Ok 11,191.5662, 14.7 s, no point missing; jack 2 mm 11,597.3885, 10.2 s; 054060d1's refusal 15 -> 0.43; 13655d43, 26e07a19 none -> ~3.
   The ten neck-to-a-folding-block 2 mm bodies (faces 0, 1, 2, 4, 5, 6, 12-15; table "error") are right by points: put them in expected.tsv (volumes ss4/r8/nf.txt).
   RUNNING: unit bool-after8 (60 s CPU a row): /root/tmp/bool/shc8/rows "PRIV8 END", ss4/r8/rows "MADE8 END", then all 1,232 made-up Shells spl/long8.tsv, long8.out
   "LONG8 END" -> python3 spl/long8j.py. OPEN: (1) 06c4d99b (0.1 mm wall) gave Ok 1,228.3549 after 60 s but no cells when traced: unit bool-d6 -> /root/tmp/bool/shc8/
   {d,q}{1,2}.log, d6.end "D6 END"; same input must give the same answer; (2) a plain tube with four windows, rims rounded 1.5 mm (synthetic, ovl/mkwin.cpp, ss4/j/win45.brep,
   win.txt) "shell failed" in every version: open_at takes a rim's half face for closed (it owns v 0..0.0158 of a closed B-spline's 0..0.0317): mend, and use it as the
   test of loops_in_turn if it comes to that; (3) 2286404a, 08f5dc59 refused by the sheets (state file). THEN: no row over 20 % slower (else lower the bound), Rust tests,
   one gate with B0.

B2. OFFSET SHEETS SOONER, parked/bool-sheetfast 698f0efedb (sources c2/ss3, driver vb/ws.s6): corners measured only where boxes meet; points told by outlines
   (BRepTopAdaptor_FClass2d); balls and rings know how far a point is (Spread::straight/feet); a ring's volume by nine points a turn (common.cpp inner_round); too_thick
   asks a far point by itself, since a test line 1 um under a face missed where it goes in, and a right wall was refused. Public sprocket (c2/tooth, W_METHOD=5 forces
   the sheets), CPU s: tip 2 mm 103 -> 50..59 (7,104.1513 mm3), tip 1 mm refused -> 3,204.7405 mm3, gullet 1 mm over 84 -> 54 (3,190.4822); flat 2 mm refused at
   the step limit (58 s). A shorter run-on saves only 5 %: dropped. The rest of the time is spread evenly. Voids blocks in turns: 3 to 5 % sooner than h3.
   Running: 728 made-up rows (unit bool-rows6 -> ss3/rows/s6/rows; `python3 c2/ss3/cmp.py s6`: 90 rows, 0 off the table), the 211 private ones h3 and s6 in turns
   (unit bool-shc6 -> /root/tmp/bool/shc6/rows "SHC6 END": 28 cases by 14:56, all alike). Then the Rust tests and the gate with B0.
C. NEW, OCCT PATCH 0057: parked/bool-planar 2b86d09ee9 (one commit on bool-sheetfast). OCCT asked whether the endless offset of an extruded curve is a plane at points 2e100 away; with a
   direction off an axis by rounding (a quarter turn's 6e-17; exact ones are fine) a curved wall counted as flat and was joined with the next: Shell error.
   Checked with the patched file linked in (c2/plan, ws.st9p): the five errors build with the unturned volumes. NEEDS A LIBRARY: the lead is asked (11:05) whether it goes
   with 0055's or 0056's (I proposed 0056's); no answer yet. NOT RUN: plan/cure.py needs a driver again (ws.st9p deleted), output /root/tmp/bool/cure.out (private) "CURE END": every plain error again with it.
D. GOGGLES OVERLAPS: parked/bool-sewn 2c315a5024 (bool-newton stands on it). Both lost pairs are found: de7b0b7f 1,196.1302 mm3 (43 s), ca6165a9 296.06 (80 s).
   RUNNING: bool-outsp -> c2/outs/g2/sp.out "OUTSP END" and "PARTS" (in line on spark); bool-p308 -> c2/ovl/p308.out "P308 END", 29 of 310, FROZEN until GO4
   END (bool-thaw; else systemctl thaw bool-p308). "NO ANSWER" = over 900 s: again alone. An overlap found where the check said none: by points, to the lead.
   THEN outs/g2/go.sh 2c315a5024 by hand (refuses while bool-corn, bool-g55f or bool-isectv run). NOT RUN: any Rust test, any corpus.
E. ORDER from the lead (12:18): core's fillet change (A), the mend of the three red tests and the stack's gate (A2), then
   0055's. LEFTOVER PICKS: ps is through, 10 of 10 the same in both (vibe2 g1225/pk4-re.out); all and slow left: bool-rep2 -> c2/gate/rep/run2.out "ALL END".
   bool-g55f waits for ALL, ISECT and CORN END; then 0056's memory picks (bool-g56v; NOT RUN, don't count them as green). bool-rounds; bool-sealmac.
F. Clean up when through: vibe2 agents/bool-stk, c2/stk/new, c2/ss2/{src6,src7,src8,src10}, vb/ws.{st7,st8,st8b,st10}, /root/tmp/bool/{ch,dbg-*,h9-*,h10-*},
   c2/spl/{r,tr}, c2/plan/q.
G. Short runs of my own ahead of the long ones on core 15: bash c2/q15.sh <seconds> "<command>" (from c2).

00. YMINI IS LEFT ALONE UNTIL 17:40 UTC ON 12-28 (the user, by the lead): no ssh, builds, runs or copies there; its tunnel is closed.
   V0.4.120 IS TAGGED AND VIBE2'S SLOT IS MINE (the lead, 05:56): sealed hollows' gate first, then the Shell stack, then 0055's gate. Look at free memory
   before heavy parts (land queue and qa's takes run there too). 05:56: unit bool-sealbuild builds the gate's two programs (c2/seal/gate/build.out "BUILD END
   0"); bool-sealgate then queues its own parts (gate.out "GATE END"). THE LEFTOVER PICKS ARE NOT STARTED: by hand once the gate's parts are through, unit
   bool-run2 = the last line of c2/gate/rep/free2.sh without its wait -> c2/gate/rep/run2.out "ALL END" (0055's gate waits for that too).
   GATE SO FAR: both programs built. walk DONE 06:46, rc 0: 48 documents, 3,031 features, no volume changes; ONE feature differs, cli-fillet2-segv Shell 3
   (17,146.74 mm3 both, 73 -> 71 edges). pin, times and pout each have a ticket on vibe2 now (qa's 40-minute runs go in between, first come). times and pout run by
   units bool-early-times/-pout -> c2/seal/gate/early.out "<part> EARLY END rc"; their done-<part> file makes gate.sh's own run of them a formality.
   The one feature is a PASS (12-28 07:20): the sheets build it now (0.7 s, the slabs took 5.3); main had one circle in five pieces (21.6042 mm in both) and one
   ellipse in two (6.3457 mm): same faces, points and volume (c2/seal/two/edg.txt).
   pin ran since 07:26 (1,490 of 1,592 answers at 07:39). ALL FOUR PARTS GREEN -> LAND (rebase of bool-coreg on main is clean, 07:30). Don't wait for ymini2's part
   (744 of the same kind of picks, no slot for it in 6 hours): it goes on after the landing; read it when "MAC END" is in c2/seal/mg/run.out.
   TEST DRIVERS NOW BUILD ON VIBE2 in about 3 minutes, no spark ticket: c2/vb/b.sh <name> <cpp dir> <groups 0|1> <out=driver ...>. BUILT:
   c2/vb/ws.ss5 (the stack, b0c42d21eb), c2/vb/ws.ss4 (663d0711a2), c2/vb/ws.jc5 (jack on it), c2/vb/ws.ss3 (the stack, fc4ac10025) and c2/vb/ws.gg (the sealed hollows), same compiler. Unit bool-go3 (c2/ss2/go3.sh -> go3.out "GO3 END") runs them
   after "JCALL END" (point 00a0): side5 twice (9,348.91), the two crashed private Shells, every made-up Shell (ss2/{hol3,hm3}/res.tsv), then the lead's time
   rule (rule3.tsv: no OVER, every DIFFERS named). It replaces units bool-ss4, bool-two, bool-rule and driver ws.ss2 (stopped).
00a. THE SHELL STACK: **parked/bool-shellstack b0c42d21eb**, tested TOGETHER WITH THE JACK as **parked/bool-jack ee8ef3ce7a** (worktree bool-newton, branch bool-shellstack) = bool-round6 (sealed
   hollows + round hole, on the release) + the stack's four commits + the cone commit + the narrow strip's and the boss wall's (below). Five small conflicts; where faces fold the
   sealed hollows' rule replaces the stack's "wait for the slabs". It takes the place of bool-stack3/bool-stack4 in point 4.
   - Its tests: on SPARK, unit bool-stk7 (c2/stk/sp/go.sh, bool-soon on the new tip): build, shell, brep, kernel, a ticket each; build queued since 06:54
     -> c2/stk/mac.out "STK END", live sp/run.1. It still waited at 07:28 (the lead's order), so spark's files are now those of ce0fc15f0b (stack + jack, ee8ef3ce7a
     without its ticket rows); bool-soon stands there too; the folder on spark is still called stk-663d0711a2. If only the jack's two tests fail, land the stack alone. (The old tip's Shell part: 116 green, 1 failed, mended in 70cace8d55.)
   - The 211 private Shells on ws.ss: 207 as the sealed hollows'; two new Oks, both right by points; two crashed ONLY because the driver lacked
     shell_smooth.cpp (c2/slit/build.sh now links it and refuses a driver with functions missing):
     asked again: 2756e521fec08ecc Ok, 44 faces, 32,253.1569 both ways; 26e07a19ca0a7133 and ea88061493ac8fb1 the two new Oks again (27,430.0132, 6,885.9738).
     86905a5b924022e6: see the fault above. Run all 211 again on c2/vb/ws.ss4.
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
   - Compare ss2/{hol3,hm3}/res.tsv (key s) with ss/{hol,hm}/res.tsv: only outward Shells with the part past the opening may differ, by the wall.
   - Order (lead 12-28 03:03): sealed hollows' gate and landing, this stack, the leftover picks, then core's parked/core-corners.
00a0. THE JACK'S 2 mm SHELL IS DONE BUT FOR ITS GATE: **parked/bool-jack ee8ef3ce7a** (three commits on b0c42d21eb; local branch bool-jack; its C++ compiles as
   c2/vb/ws.jc5, its tests never compiled). In the app's 30 s limit (W_APP=1): Ok, 11,597.3885 mm3 (right 11,597.29), 43 faces, 17.3 s of processor time.
   The first form gave ONE WRONG BODY: private b64c8b4edacba88f kept two sealed pockets of 38.34 mm3 solid. Mended: a pocket no folding face bounds is hollowed
   however shallow (43,184.7206 as today, 1.87 -> 0.87 s). In the first form the 157 made-up inward ones were all the same.
   Private ones with a curved opening (47, second form): same but for the three known new Oks (13655d43da6b7386, 26e07a19ca0a7133, 2756e521fec08ecc). Points of the first:
   unit bool-w13b -> /root/tmp/bool/jc/w13.txt "W13 END" (some points miss wall near the opening; count them). Rest running with ws.jc5: unit bool-jc5 (c2/jc/all5.out: PRIV5, HMI5, HOL5 END; python3 cmp5.py, hcmp5.py in c2/jc). Known from the first run: 13655d43da6b7386
   Ok 18,620.09 where the stack's list has no answer; 97.7 s of processor time: ask the stack (ws.ss4) too, in turns, with W_APP=1.
   Two tests: the cup live confirmed (7,979.0505, 9 faces, by the sheets) and a synthetic plate opened at a round notch (38,649.7768 by integration).
   TODAY'S PROGRAM IS WRONG ON THAT PLATE: 38,605.35, its walls end square at the notch's edges. Live asked (REQUESTS 12-28 07:03). Until then a changed volume
   at a curved opening is judged by points (c2/ovl/wall <part> <faces> <mm> <seconds> <results>).
00a1. THE JACK AT 2 mm (SHELL-JACK-THIN-SPOTS, P2) MUST NOT HOLD THE STACK (lead 05:1x). Right is 11,597.29 mm3 (live's cup confirms our rule). The
   stack: an error; neighbouring slots' walls graze by 0.005 mm, the fuse widens a vertex to 0.94 mm, the common fails. The 92 s are the driver's, which has
   no 30 s limit; W_APP=1 (c2/q/w.cpp, from the next driver on) gives it the app's. Main's driver: Ok after 58.6 s of processor time with 11,646.64, WRONG; in the
   app both stop at 30 s, but a fast Mac may finish main's: tell the lead when landing that a wrong Ok may become an error there.
   If the sheets don't get in, the stack lands without it once W_APP=1 shows it fails no slower than v0.4.118. (Slabs cut one by one: right too, but 63 to 70 s.)
00a2. THE GOGGLES' MISSED OVERLAPS, THE 52 RIMS, THE JACK'S FACES: **parked/bool-sewn 08aaed0020** (the C++ compiles; tests not compiled).
   ca6165a9 (07:16): NOT found, named after 85.6 s. By 44,019 lines the true overlap is 295.65 mm3 (0.02 to 4 mm deep, both sides alike), so it is real. OCCT's
   pieces of 10 of 12 split faces don't add up (they overlap; the skins cross at 1.5 to 1.9 degrees; two corners of B 0.011 mm apart with 5 um tolerance).
   Next: unit bool-whyt -> c2/ovl/w-ca61-t.out "WHYT END" (the same on tight copies).
   de7b0b7f IS FOUND: 1,196.1302 mm3 on tight copies ("occt_tight"), 51.8 s of clock time (was named only, 152 s; recorded 20.5 s and 0 mm3). RIGHT: along 4,386
   lines (c2/ovl/ray) it holds exactly what the two share. Our own check had refused it: the point classifier puts points outside a sculpted body inside it. The check
   now goes along lines and refuses only where the classifier agrees: 3.5 s instead of 35.6. No test can hold that (the bodies are private).
   Unit bool-ca runs ca6165a9 (0 mm3, 87 s before), then the pair of bodies -> c2/ovl/ca.out "CA END", "TWO7 END". ca6165a9 is harder: OCCT drops 26 crossings
   (486 mm), nothing closes (c2/ovl/w-ca61.out). Then tubes and all 308 pairs with c2/ovl/ovc (go4.sh, by hand). bool-ovl2 waits for a line "OVS BUILT" in
   c2/ovl/ovs.out that no unit writes: write it by hand when core 15 is free.
   - **parked/bool-outside 191e68ae6e**: the 52 rims and the first overlap mend: share_beside_crossing (a point inside both solids beside a crossing proves
     an overlap), again with tight tolerances (path "occt_tight"), else "occt_lost" and Interference names the pair as not computed.
   - **parked/bool-sewn 5d94066329** = that + seven commits: common_of_pieces ("occt_sewn": the pieces inside the other part, sewn; kept only closed, valid,
     right by points); an overlap missing beside others found ("occt_part"); the same retry for a Shell's own overlap (quick_boolean); the synthetic test
     a_chamfered_tubes_shell_isnt_lost_with_its_overlap (kernel shell.rs; an error today, right 6,123.2775 mm3 and 14 faces);
     a common that comes out inside out asked again on tight copies, else sewn; every overlap found on a retry must agree by points (common_agrees: both
     sides of the middle of each of its faces, and 1,024 points over all the two could share).
     THE INSIDE-OUT PAIR (Lower shell x Face frame) was never recorded because it fails: its bodies are sides 0 of gog/rec/de7b0b7f (88,747 mm3) and
     0284df76 (7,626.5 mm3); joined by c2/ovl/join.py into /root/tmp/bool/gog/frame/pair.brep. By points they share 79 mm3 or so (1 of 3,000), not the
     1,155 of the old report. OCCT plain: four pieces, 22.9 mm3, one of -4.68; tightened: 77.94, with 1e-6 fuzzy 38.52 or 40.02, all "valid": hence the check.
     ov/go.sh asks the new code ("two-de7b"): want 77.94 or named.
     ITS CAUSE IS CORE'S: the shell's fillet "Housing lip" leaves four corners of 0.7 to 1.0 mm (relay/bool-to-core-fillet-corners-1228.md, told core 05:41).
   - `bash c2/ovl/ov/refresh.sh "<message>"` (on branch bool-sewn in bool-newton) commits, parks, and gives the change to both waiting builds.
     First compile and tests: unit bool-outmac on ymini2 after STK END and MAC END -> c2/outs/g2/mac.out "OUTMAC END".
     GATE, not started: `bash c2/outs/g2/go.sh <sha>` as a unit, after a rebase -> "OUTS END".
   - **parked/bool-groups 482d5486c2** (on main; its own gate): MOTOR-MOUNT-JACK 59/73 FACES. The same body, 11,142.1385 mm3; its seven oval hole walls stay in
     four pieces each, for unify is all or nothing and its fallback keeps every periodic pair apart. Now only the group that merges wrongly stays apart.
     Want 31 faces, as many as surfaces. Neither 59 nor 73 is likely live's: live2 asked 05:11 with made-up tubes (SHELL-TUBE-OVAL-HOLES).
   - RIMS (CUT-HOLE-RIM-TWO-EDGES): a rim closed beside the seam with a two-point chord joins as the arc it stands for (chord_joint, rounded_chord). TO DO:
     the 52 holes give 106 edges as live (c2/rim2/ex.py, tan.py), then the full gate. A Cut or Union going Ok to Error: the lead.
00a3. CORE'S STACK (parked/core-corners): ITS GATE IS QUEUED behind the sealed hollows' (unit bool-corn, c2/corn/gate.sh -> gate.out "CORN END"): cli-main of
   that gate against main's tree + the stack (tag bool-corn-gate): every body of 138 documents (walk2.diff, by name), all 3,328 recorded fillet picks
   (edge.log, face.log), times0-2. Differences go into the relay file for core.
00a4. THE DOCUMENTS ON VIBE2 (g1225/bnd/docs, 231): 66 had an older -wal beside a newer file, 4 of them unreadable: mended from qa's docs190 on 12-28.
00b. LINEAR RAIL (-70 0 4.675) 1 mm inward: ITS NEW OK IS RIGHT (Error in 0.4.115-0.4.118 on Macs, Ok since 0.4.119, 3,081.6719 mm3). By
   points: all 19 missing are nearest the rim of the opened hole's floor (r 3, z 3) and lie outside the hole's opened wall (r > 3), where no
   wall belongs; the 8 extra are corners where two offset faces meet.
00c. DISK: vibe2 ~/agents/bool-lpar/target (6.8 GB) is KEPT: the sealed hollows' gate and 0055's build in it; drop it after GATE55 END.
00d. THE SEALED HOLLOWS' GATE IS READY (35 slowest made-up Shells, three runs each: at most 1.1 times main's processor time) and starts once bool-free2 runs (see 00). Its walk and times parts said "fine" with
   nothing compared; now they end "NOT COMPLETE" unless every document was read (c2/seal/gate/sg.sh, the same on vibe2).
0b. THE QUEUE ON VIBE2, all by itself, each part after the one before, tickets of 38 minutes at most:
   bool-free2, started by hand on the lead's word (see 00), then
   the leftover picks (c2/gate/rep/run2.out "ALL END") and the sealed hollows' programs (c2/seal/gate/build.out "BUILD END 0");
   bool-sealgate (c2/seal/gate/gate.out "GATE END"); bool-isectv (c2/isect/v/go.out "ISECT END");
   bool-corn (00a3); bool-g55f: 0055's gate (c2/o55/gate/go5.out "GATE55 END"); bool-rounds: the rail Shells' count (c2/newton/rounds/go.out "COUNT END").
   0055 is rebased on the release: parked/bool-lost2 298db63a81 (one conflict, lib.rs's list). ITS CI ISN'T STARTED: start it after the cut.
   The rail work is rebased: parked/bool-newton2 a238dc2847. The count says which recorded Booleans found MORE groups in a later round and
   still ended Ok (GROWS, end Ok): those an early decline would lose. None: decline at the first growth over 50.
0c. 0056's FOUR MEMORY PICKS HAVE NOT RUN. NOT GREEN. Unit bool-g56v runs them on vibe2 after GATE55 END (c2/slit/g56v/go.sh -> go.out "G56V END":
   processor time and memory with and without the patch). Its full gate comes after that.
3. ROUND HOLE: NOT in the 05:00 release. The new Oks of the big run belong to it, not to the slit edges: the CLI was both
   changes together. Housing's four are right. c2-config-parts-screws, 1 mm, two socket sides: WRONG (the shank's core
   stays solid). draft-pool-hang 2133 and b184: the right body isn't exported yet (c2/cl/bod/body.py took a 13-face body;
   the wanted one has 39 faces, 22,634.76 and 22,869.87 mm3). Linear rail (-70 0 4.675) 1 mm: c2/slit/wn's body misses 2
   of 327 points, near face 24's rim at z = 3; not judged. Fix the screws (right or an error), then the next release.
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
4c. ROUND HOLE (SHELL-ROUND-HOLE-LOSES-FILLETS): parked/bool-round6 = 9d9b973dee, on 4b (worktree bool-newton). The slit edges are on main
   (d04b245634). The two doubtful screws picks (body c2/rnd/s2.brep) are errors on it on this machine, as on main, so right by the ruling "right or
   an error". Unit bool-rnd (after CMP END): draft-pool-hang 2133 and b184 by points, c2/rnd/run.out "RND END". Then its own gate with
   the same tools (a third program: put shell_sheets.cpp into the tree as trim/seal.sh does).
4d. INTERFERENCE SPEED-UP: parked/bool-isect2 = c298b067fb on db897576. Unit bool-isectv (c2/isect/v/go.sh -> go.out "ISECT END"), after the inward
   picks: builds vibe2 trim/cli-isect, then Interference on every public tab and the goggles, main's program against it. 0 differ -> land.
5. P1 INTERFERENCE-ERROR-SAYS-NONE. FIRST STEP LANDED as 2d2ccc04d3 (an empty common with OCCT's acquired-self-intersection warning is an
   error for Interference: path "occt_doubtful", common_sure). Its copies on spark and vibe2 and parked/bool-doubt are deleted.
   - ON TOP, SPEED: parked/bool-isect 05b3c78a91 leaves out pairs of one rigid instance (the goggles check took 276 s). Tests green on ymini.
     Before landing: its CLI on the goggles file (vibe2) and the public documents: same names, less time. c2/doubt/gog.sh, survey.py.
   AFTER IT, P2: interference_misses takes over 2 min (qa checks 0.4.118). Pairs run one after the other, single empty commons take
   up to 76 s, and assembly/analysis.rs instance_interferences also computes pairs of ONE rigid instance and drops them. Plan: skip
   those, run pairs side by side, a cheap check for "really apart" before OCCT.
   - Two vertices of the first body have a tolerance of 3.8 mm though they lie exactly on their edges' ends. With both bodies copied
     and tolerances tightened (ShapeFix_ShapeTolerance 1e-7, BRepLib::SameParameter, UpdateTolerances) OCCT finds the overlap, valid.
   - SMALL CASE from plain numbers (c2/ovl/sm.cpp): box (0,0,0)-(40,40,20) mm, its two vertices at x = 40, z = 20 with 1 mm
     tolerance, and box (39,-10,19)-(50,50,30): 40 mm3 shared, answer empty. OCCT warns BOPAlgo_AlertAcquiredSelfIntersection at
     1 mm, but at 2 and 4 mm it is empty WITHOUT a warning. One wide edge, 1 mm, under a plate: 1,244 for 1,600 mm3, not empty.
     Not yet tried through our own kernel (kernel::common).
   - FIRST STEP, next release (lead): warning and an empty common = an error, so the check names the pair as not computed.
   - SECOND SILENT PAIR, record ca6165a9: the 70,494 and 46,572 mm3 bodies, roughly 190 mm3 shared by points (2 of 2,000, so only
     about; e.g. at (56.02, -28.21, 11.75) mm). ANOTHER CAUSE: widest tolerance 0.005 mm, and tightened it is empty all the same
     (40 s), but OCCT warns, so the first step should name it. Its real cause is open.
   - All 106 empty commons by OCCT looked at with 250 points each: these two share, a small overlap could still be missed; the
     empties of our own Boolean (path rust) are not looked at. The whole check took 1,995 s here and named only Lower shell and
     Face side ("inside out"): now in parked/bool-sewn, see 00a2.
   - Tools: c2/ovl (ovl = volume shared by points, cc = OCCT's common whole or trimmed, tt = needed tolerances; b.sh builds on vibe2).
   Then SHELL-ROUND-HOLE-LOSES-FILLETS, then the slow rail Shells.
Limits: at most 3 worktrees, 40 lines of 160 characters per command, the turn ends at 180k.

## WAITING UNITS (start nothing twice)
- bool-g55f: 0055's gate, see 0b. New parts joined (the join check under 5 % of OCCT-made unions' processor time) and times0-7 (all 231 documents);
  g55-verdict.py ends it with GATE55 GREEN or NOT GREEN by part. The parts themselves have not run. Unions still unlike go into the ticket by name.
- The rail's 32 Shells (parked/bool-newton c7778706ce): same results, not faster; 90 slabs want five rounds of merged vertices. Next: decline where
  hundreds are found in round 0; why the slabs' vertices are 1e-5 apart (c2/newton/{nm,diag-3,diag-12}.err). Later release.
- The lead's order units set tickets aside (slotq.aside, ~/.slot-aside*): leave them alone.

## WORKTREES (exactly three)
- bool-coreg = on bool-housing ee6ab80fed (parked/bool-housing), clean.
- bool-soon = detached ce0fc15f0b: clean until STK END; then bool-outmac moves it. The header links in c2/ball/inc, c2/g/inc, c2/g/inc2 point at it.
- bool-newton = branch bool-sewn 2c315a5024 (bool-shellstack, bool-jack, bool-sewn, bool-keepvert beside it): also borrowed for handoff landings (c2/cl/hoNNN.sh).

## BRANCHES (all pushed)
- **parked/bool-outside**: see 00a2; also BOOL-FOIL-LOSES-WALLS (tell psui) and SOLID-NEGATIVE-VOLUME (STATUS rows of c2/pile/late3.sh on spark decide
  the script guard). An Ok that turns into an error needs the lead's word. (parked/bool-outside-ci2: older, its CI was cancelled.)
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
SHELL-LOFTMIR-1MM-RIM-TWICE, the neck rule; 12-28 05:11: SHELL-TUBE-OVAL-HOLES (faces of a tube's oval hole walls).

## NEXT, WHEN NOTHING ABOVE IS READY
- SHELL-INWARD-HALF-HOLLOW: housing-draft's bottom face takes 51 s; only if it comes under 30 s. Over half of that is the sheets' own checks ("told", "not
  thin"), not the fuse: making those cheaper helps every Shell by sheets. On its lug side (c2/half/n/p20.rep) OCCT's
  point-to-face distance is 22 % of the processor time, its point-in-face test 17 %, the fuse 16 %. Idea, not written: in too_thin (shell_sheets.cpp), for a
  plane, cylinder, cone, sphere or torus whose foot lies inside the face, that distance is exact; OCCT's search only for the rest. First see bool-rule's times.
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
- Syntax check of the kernel's C++ (spark, OFF): rsync crates/kernel/cpp/ to spark:agents/bool-drv/chkout/, then
  c2/bean/chkout.sh with shell shell_sheets boolean common shell_smooth rust_boolean ("<file> rc 0").
- Whole-Shell driver of a tree: c2/q/bws.sh <tree> -> c2/q/ws; `./ws part.brep case.txt out.brep` (no Rust Boolean in it).
- Checks: c2/soon/ef/wall (inward), wallo (outward), cls (mm); two result files: c2/bean/cmpres.py <res.tsv> b,n.
- Gate: c2/gate/go.sh; 0055's: c2/o55/gate. The build checks its sources and deletes old binaries first.
- Mac tests: rb.sh with NOSHAPE_RB_ONLY=1 and NOSHAPE_RB_HOST, always as a systemd unit writing to a file. Swapped OCCT
  library: `touch crates/kernel/build.rs`.
- Handoff land: in bool-newton `git checkout -B bool-hand2 origin/main`, commit, land.sh as unit bool-land-hoNNN with
  NOSHAPE_LAND_QUEUE_HOST=vibe2, then back to bool-shellstack. Next number: ho288. This file stays short: old state goes
  to the archive, not into longer lines.

## CLEAN UP (exact paths, after searching queued tickets)
- After core's gate: worktree bool-coreg; g1225/{bnd,cli-tn-coreg,cli-tb-coreg,kbin-b-coreg,kbin-n-coreg,cli-b-coreg,
  cli-n-coreg,run-coreg}. After its timing: ymini2 bool-keep/coreft.
- After the slit and round lands: their parked branches, c2/slit, c2/half, /root/tmp/bool/{slit,round}, spark
  ~/agents/{bool-slitp,bool-drv-slit}, ymini2 bool-keep/{slit,round} (newton's run reads round/cli-round).
- After NEWTON END: c2/rail/{cli,cli.sym,tools,tools2}, vibe2 ~/tmp/bool/cli119-sym, ymini2 bool-keep/newton.
- The long list for everything older: item 29 of /root/bool-scratch/state-1227-1842.md (this machine only).
