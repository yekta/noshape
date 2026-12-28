# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-28 17:43 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-28 17:43 UTC)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
A0. THE SHELL STACK MOVES TO THE RELEASE AFTER 0.4.122 (17:00 UTC 12-29; lead 17:12). 4fe267e975 MUST NOT LAND. Its mend is parked/bool-stackmend = 2d2b57a5be
   (on 4fe267e975): C++ built as the driver vb/ws.s21, NOT built in Rust, NO test run yet. Sources c2/ss6/{cpp,w}, edits c2/ss6/e*.py, sha c2/ss6/mend.sha.
   MENDED: (1) sprockets' lost Shell was a CRASH the app caught: the stack's work bound stopped OCCT's offset inside BRepOffset_Tool::Inter3D, whose half-done
   intersection it then read (SIGSEGV). Now that bound stops it only between two intersections (WorkBudget::between). Stopped at 8 bounds from 1 to 5,500 steps:
   a clean refusal each time. The user's cancel and the 30 s limit can still hit the same place, on main too: needs an OCCT patch (HasErrors after Perform in
   Inter3D), NO TICKET YET: write one. (2) links: 40 faces and more first without the sheets that bound no hollow. (3) screws: the same for a B-spline of over
   100 poles. (4) a creased kept face ends the Shell at once again, as on main. (5) "do the walls fill the part" asks a few points first, then exactly.
   One core, processor s, main / stack / mended: links 2.0 / 79 / 2.7 (same body), screws 4.2 / over 150 / 5.4 (Error in all), loft-paths-guides and
   surfaces-lofts-projected 0.1 / over 60 / 0.1. OPEN: c2-valve-config 1 mm 44 against 87 (before s21, whose last try with all sheets is a short one, 150,000
   steps); cli-draft-segv 1 mm 50 / 58. s21 against main runs now: unit bool-tri6 -> /root/tmp/bool/five/tri6.out ("TRI END" twice; parts dmp-*, trib.sh, one.sh).
   loftmir-loft and britatap: Error in BOTH programs here on one core (30 s limit); 2133 and b184: the stack hits that limit here; real or load is still open.
   OUTWARD picks (killed near the end by vibe2's memory, 743 of 788 compared): 0 lost, 90 newly Ok, 46 other bodies to judge, 9,154 -> 5,921 s. Slower under load:
   links, cli-suppress-stall, cli-delete-crash, draft-segv, tablet-stand, clamp-hms (c2/ss2/gate/pout-judged.log). Its times were withdrawn.
   NEXT: read tri6.out; s21 over the 211 private parts and the made-up rows against the stack (pattern c2/ss4/run13.sh, cmp13.py): no body lost; Rust tests (new:
   an_offset_stopped_at_its_bound_only_refuses, a_threaded_rods_shell_leaves_its_threads_offset_out); then THE LEAD'S SHORT CHECK before any full gate, quiet or
   in turns: the 5 lost picks on both versions with the 30 s limit out of reach, links 1 mm, screws' refusal, about 20 picks that were right this morning.
   sprockets must work; a refusal must end within about main's time. Only then the full gate. vibe2 order: core's seven tickets, T2, then the stack.
A. CORE'S FILLET CHANGE, GATED ON MAIN ALONE (switched 17:10): 4ee11193c5 on 09129003a6, gate copy 2d3847e5df. DON'T LAND IT EVEN IF GREEN (lead 17:13): knifehandle
   face (-76.8, ...) comes back Ok with a wrong shape. Core sends a new sha (relay file core-to-bool-1228.md, read its lists when judging). The gate goes on, its
   results count for all the fix doesn't touch. NEW SHA: in full only the picks and documents the fix can reach, plus a normal sample, then land (~02:30, 05:00 cut).
   FOR EVERY PICK Error -> Ok compare the part's own volume with its mesh's volume (the validity check didn't see this one).
   Five named picks may be slower in 0.4.122 (DECISIONS 17:12). Units bool-mcb2 -> c2/mc/build.out "MCB END" (waits for vibe2's one cargo slot), bool-mc -> gate.out
   "MC END" (its first line names the old sha), logs c2/mc/<part>.log. The seven tickets kept their places: trim/mcq.sh maps their old sha to trim/mc.sha (the copy
   before is mcq.before; c2/mc/late/on is set). A ticket whose turn comes before cli-mc is built ends with 74 and queues again behind the others.
   mc.sh walks the baseline (cli-mb) too, so basewalk.sh isn't needed. Tell core keepvert goes with bool-sewn's gate.
A2. THE SHELL STACK: bool-stackland = parked/bool-stackland = 4fe267e975 (the bool-soon worktree stands on it, leave it there). x86: brep green 14:42, the kernel
   suite GREEN 14:55 (824 ok, 0 failed, 144 ignored; unit bool-x86 -> c2/stk/x86/all.out "X86 END brep 0 kernel 0"). WALK GREEN 16:30: 0 lost, the same 8 of 3,031 features as at 11:45, all judged then
   (cli-delete-gpf Shell 5 159,347.07 -> 157,783.15 is an improvement, the lead; cli-draft-hang2 Shell 1 and cli-draft-segv Shell 7 Error -> Ok, right; cli-fillet2-segv Shell 3
   edges only). PIN RED (A0), then pout, times. Main's kernel and brep still = the gate's baseline, the stack merges clean on it (16:31): when STG3 END is
   green, land at once: NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh. The gate trial (dry2) went through every step. The plain windowed tube: 62.5 s, main 64.1.
   Program built 15:26, its four tickets queued 15:26 behind qa's; the lead holds them in ~/.slot-aside-first until qa's last run is through (~16:45), THEN THEY FOLLOW BY THEMSELVES (cli-stack = bd2a5817fb): unit bool-stg ->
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
   (-100 0.0036 3.1922) out 1 mm NOT MEASURED (ended from outside), draft-pool-hang-2133: CLOSED 16:26, Ok and the same body in all five programs (0.4.118 to main).
   "slow" (g1225/tick.sh slow) and hv/run2.sh: ended by vibe2's guard 13:30 while waiting, NOT RUN; queue again after core's gate.
B1a. 17:05 SHEETS BEFORE SLABS: all 211 private rows done: same bodies but the three new Oks (right by points), 662 -> 618 s. LONG13's odd rows cone-side-m-5-0-2,
   m-5-1-2, m-6-0-1 (error) are the starved core's doing (28 of 28 runs right alone, the stack's bodies): run its differing rows again alone at the end (spl/tri.sh
   <names>, long13j.py lists them). bool-five/bool-fslow freeze bool-long13 and thaw it: `systemctl thaw bool-long13` if they were cut off.
   ROUNDED WINDOWS: our own Fillet makes a sound tube (driver vb/fil, ss4/j/own15.brep, case own15.txt; no point edge), so SHELL-ROUNDED-WINDOWS's part is that one now;
   its Shell gives up after 80 s of slabs. The sheets refuse it needlessly: "a closed face folds off its smooth end" (shell_sheets.cpp, the opened-face branch) for a
   ring round a window that never folds nor crosses the opened line (first 96, 0 breaks). It needs a closed cut in both sheets. One private part, 2ada6f4312b79476, has
   a 1.4 mm rounding edge marked as a point (ovl/degs finds them, ovl/degl prints them); its Shell is Ok. ss5/cpp has two more debug prints.
B1b. SLOW REAL SHELLS, OFFSET SHEETS BEFORE THE SLABS: parked/bool-sheetsfirst 4e259bdd1d on bool-sheetfast; sources c2/ss4/cpp (= the branch), driver vb/ws.s13.
   Inward, just before the slabs: one go with all the sheets, 400k steps. A cell part hollow, part wall ("torn") or a free-form face with a pole makes it give up.
   CPU s before -> now: 21497e46 24 -> 1.6, 82ac5e9a 26 -> 1.8, 2756e521 14.5 -> 3.9, 13655d43 none -> 1.5, 26e07a19 none -> 3.5, 5e01d142 none -> 38;
   a plain tube with four windows (ss4/j/win0.brep, win.txt) 64 -> 3.1, same body.
   RIGHT BY POINTS (16:30): the three new Oks (what 13655d43 and 5e01d142 "lack" is the wall's flat end at an inside corner of the opening).
   ROWS: private 182 of 211 at 16:18 all the same bodies, none slower (08f5dc59: 107 s on the stack, 114 now, an error both ways); MADE13 done, same bodies.
   STILL RUNNING: bool-r13priv -> /root/tmp/bool/shc13/rows "PRIV13 END" (`python3 c2/ss4/cmp13.py`); bool-long13 -> spl/long13.tsv, long13.out "LONG13 END"
   (`python3 c2/spl/long13j.py`; 249 of 1,232 at 16:43). Its Ok -> error rows cone-ring-m/p-0-0-2: the OLD stack's body was wrong (22,432 points missing), 4fe267e975 refuses it too.
   QUESTION FOR THE STACK (its late sheets lack the "torn" refusal): none of its Oks known to be such a body so far.
   RUST TESTS: unit bool-x86s13 (worktree bool-regroup, now on 4e259bdd1d) -> c2/ss4/x86/all.out "X86 END"; waits for vibe2's build slot. THEN one gate with B0.
   SHELL-ROUNDED-WINDOWS (P2, on main 904d75e68f): NEEDS CORRECTING. Its test tube (ovl/mkwin, ss4/j/win10.brep) is faulty: OCCT's fillet marked one edge between two rim halves
   as degenerated, with one vertex, though it is 2.1 mm long (14,0,13.5)-(12.5,0,15) (ovl/rimedges <brep> <face>). So one cut is missing and each half lies on the other: the
   slow fuse. FIRST: do our own fillets (features.cpp) make such an edge on a windowed tube, and does the private part have it? If so mend it there or on the way into Shell.
   A true fault of ours found on the way, in ss5/cpp (driver ws.s14, NOT in the branch): own_curve() (a half of a closed surface was cut at the other half's side) with
   ss4/halfface.patch (such a half isn't closed); without the two debug prints they can go into the branch after the rows are run again.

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
   TEST DRIVERS BUILD ON VIBE2 in about a minute: from c2, `bash vb/b.sh <name> <absolute kernel cpp dir> 0 vb/ws.<x>=w`. vibe2 ~/agents/bool-lpar/target is kept for the gates;
   drop it after GATE55 END. Look at free memory before heavy parts.
01. GOGGLES, more of D: parked/bool-outside 191e68ae6e (the 52 rims, share_beside_crossing) and parked/bool-sewn (common_of_pieces "occt_sewn", common_agrees by 1,024 points,
   the same retry for a Shell's own overlap, a synthetic test a_chamfered_tubes_shell_isnt_lost_with_its_overlap) share one gate, c2/outs/g2/go.sh. The rims still want:
   the 52 holes give 106 edges as live (c2/rim2/ex.py, tan.py). A Cut or Union going Ok to Error: the lead. The bodies are private: no test can hold them.
   parked/bool-groups 482d5486c2 (own gate): MOTOR-MOUNT-JACK's hole walls in four pieces each; want 31 faces (live asked 12-28 05:11, SHELL-TUBE-OVAL-HOLES).
02. 0055 (parked/bool-lost2 298db63a81, on 0.4.120): gate by unit bool-g55f after ISECT END and CORN END -> c2/o55/gate/go5.out "GATE55 END"; its CI isn't started. 0056's FOUR
   MEMORY PICKS HAVE NOT RUN, NOT GREEN: unit bool-g56v after GATE55 END -> c2/slit/g56v/go.out "G56V END"; its full gate after that.
   Rail Shells: parked/bool-newton2 a238dc2847; unit bool-rounds -> c2/newton/rounds/go.out "COUNT END": which recorded Booleans found MORE groups in a later round and
   still ended Ok; none: decline at the first growth over 50.
03. ROUND HOLE, what is left (parked/bool-round6 is in the stack): draft-pool-hang 2133 and b184 (right: 39 faces, 22,634.76 and 22,869.87 mm3).
04. P1 INTERFERENCE-ERROR-SAYS-NONE: first step on main (2d2ccc04d3). Causes known: vertices with a tolerance of millimetres (small case c2/ovl/sm.cpp: 40 mm3 shared, empty
   without a warning at 2 and 4 mm; not yet tried through kernel::common). Then P2: interference_misses takes over 2 min (qa's GOGGLES-OPEN-TWO-MINUTES).
Limits: at most 3 worktrees, 40 lines of 160 characters per command, the turn ends at 180k.

## WAITING UNITS (start nothing twice)
- bool-g55f: 0055's gate, see 02. New parts joined (the join check under 5 % of OCCT-made unions' processor time) and times0-7 (all 231 documents);
  g55-verdict.py ends it with GATE55 GREEN or NOT GREEN by part. The parts themselves have not run. Unions still unlike go into the ticket by name.
- The rail's 32 Shells (parked/bool-newton c7778706ce): same results, not faster; 90 slabs want five rounds of merged vertices. Next: decline where
  hundreds are found in round 0; why the slabs' vertices are 1e-5 apart (c2/newton/{nm,diag-3,diag-12}.err). Later release.
- The lead's order units set tickets aside (slotq.aside, ~/.slot-aside*): leave them alone.

## WORKTREES (exactly three)
- bool-regroup 86e605bb21, clean.
- bool-soon = detached 4fe267e975 (the stack): test runs take their source from it, leave it.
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
