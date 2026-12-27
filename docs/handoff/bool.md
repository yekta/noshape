# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-27 19:44 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-27 19:44 UTC)
1. CORE'S GATE on f3a10e43c0 (counts for core's landing commit), vibe2, unit bool-coreg. Verdict to core and the lead
   BEFORE 22:00; core lands on it. Ticket 1 GREEN 18:55 (bool, knurls, heavy).
   - Ticket 2 (parity, pid 3417075) runs since 19:32, binaries checked. Result: c2/gate/coreg/parity.out
     (parity, shells, points, verdict); while it runs: g1225/run-coreg/part-*.out.
   - Ticket 3 (both pick sizes in one, pid 3585715, unit bool-corepk) is right behind it: c2/gate/pk2/out.txt "PICKS
     END". The gate's own picks1/picks2 tickets then only print those results and end ("GATE END coreg").
   - The lead keeps other tickets away while a part-coreg.sh ticket waits or runs (until 22:30): keep that name.
   - Misses seen while the load is over 60 (HOST line) are run once more, alone, at the end. "WRONG BINARY" stops it.
   - A red case: name it to core AND the lead at once; is it only Enclose (its volume 109.2 mm3; 146.9 = broken mesh)?
   - A lost Ok in the picks: check it with cli-b-coreg too (the picks run only the branch).
   - Bounds check (unit bool-bndfirst, starts after the verdict): v0.4.119 against the branch on 1 and 8 threads,
     c2/gate/bnd/first.out "FIRST END"; judge: python3 c2/gate/bnd/judge.py c2/gate/bnd/out1.jsonl. Nothing that built
     may stop early. Its second half only if the verdict needs it; tell the lead then.
2. CORE'S TIMING: GREEN (19:22, c2/coreft/ft.out): 221 documents, 3,702 features against v0.4.118, 0 slower, 0 status
   changes, 31.8 against 31.4 s and 24.7 against 24.1 s. The lead knows; put it into the gate's verdict for core too.
3. SPARK'S PICKS for slit edges + round hole (1,688). picks4 ended 19:40, peak 9.2 GB: 1,672 have results.
   - Against v0.4.117's Mac record (c2/slit/pk/cmp.txt): 0 take less out, 1 differs in volume (which one: not looked at),
     11 Ok -> Error (10 of the linear rail, motor-mount-jack (0 0 -1.5) 1 mm), 4 hang -> error, 9 error -> Ok.
   - Slit edges alone against main, 35 picks: 4 differ, all only in edge counts (draft-pool-hang 2133 and b184 fewer,
     loftmir-loft 2 mm twice one more: 54/55 and 51/52). Round hole: 3 new Oks of housing-draft in those 35, and
     draft-pool-hang-2133 (25.406 38 10.816), nothing lost.
   - LAST TICKET: picks6.sh, pid 3455273, first on spark behind skasm's job (the lead has the pid): 38 picks with main's
     CLI and the slit edges' alone, 2 x 7 GB. It holds the rail and jack picks: they must be errors with main's CLI
     (base2.jsonl) too. "ALL OVER" in fin2.out = everything is in; then python3 c2/slit/pk/verdict.py.
   - 16 picks (sprockets, screws) never gave a result: left.list.
   - New Oks by points: housing's four (faces 27, 14, 20, 19 of c2/half/hd.brep) run now, unit bool-hdpts, c2/cl/
     housing.out "HD END". Still to do: linear rail (-70 0 4.675) 1 mm, two screws, draft-pool-hang 2133 and b184.
   - At the end append "PK END" to pk/go.out (bool-g56 waits for it).
4. SHELL-SHEETS-SLIT-EDGES (bool-slit 98c28c6f11 = parked/bool-slit; merges cleanly with main at 19:03): all green but
   the picks. QUEUE BY 22:00 for the 05:00 release: check the branch out in worktree bool-newton, then
   `bash c2/ball/land-go.sh <worktree> /root/bool-scratch/c2/slit/mac/mac-land.out slit 2`, read its log to QUEUED.
5. SHELL-ROUND-HOLE-LOSES-FILLETS (P1; 603262b5b1 = parked/bool-round5 on core's branch, 4ff1054424 on main): into
   05:00 only if the picks are green by 21:30, as its own commit after the slit edges; else the next release. Tell qa
   which picks change on purpose.
6. NEW, for the stack (next release), all only in the tree c2/cl (copy of 6b9c6d4065's crates/kernel/cpp), not committed:
   a. offset-checks.diff: two checks in by_offset turn down OCCT's wrong bodies (cone-side: the opened cone closed over a
      hollow, 1 mm; the cone left solid, 2 mm). DONE: points clean on both twins, no other body changes.
   b. ring-fix.diff (on top of a): cone-ring face 6 outward was wrong on both twins; now 1,580.3343 and 3,826.0140 mm3,
      exactly the volumes by hand. revolved_band dropped its band on mirrored parts (gp_Ax1::IsCoaxial wants both axes to
      point alike; now on_one_axis) and ended flat instead of along the opened cone; in_front_of trims by a cone too.
   c. OPEN, blocks b: with b, cone-side face 6 outward 2 mm on twin p is a WRONG body as Ok: 226.19 mm3 (only the disc on
      top). Twin m gives 8,783.85, before b both 8,837.69. The slabs' fuse is right on both (union 8,793.45 mm3, 34
      tools); the cut of the part from it (by_slabs, "Outward: the wall is outside the solid") then loses the wall, with
      OCCT's Boolean as with ours. At 1 mm both twins give 4,070.56 (before 4,083.01): check these by points (wallo).
      - Unit bool-conedump: c2/cl/dump.out "DUMP END" tries that cut five ways on both twins (cl/cut.cpp).
      - Plan: a guard in by_slabs after the cut: where the cut's volume is under 0.9 of the union's, a point half a wall
        over each kept face, in the union, outside the part and before the openings' planes, must be in the result; else
        the way dump.out shows to work, else an error. (keeps_its_wall isn't asked outward: it refused right bodies.)
      - The line marked TMPDUMP in c2/cl's shell.cpp is only for that dump: TAKE IT OUT.
   d. Comparison before/after (unit bool-conecmp, driver c2/q/ws.ring = a + b): c2/cl/cmp.out "CMP END". Made-up set over:
      only cone-ring and cone-side differ (the rest of its DIFF lines are times in error texts). Kept set in and out and
      the 211 private Shells still run.
   e. Then: commit a to c on the stack once bool-stk has ended, with cl/hollows (cone-side m/p, boss, pock, sink: rows for
      expected.tsv from the test's own output, checked against c2/hol/res.tsv), cl/ring + cl/ring-test.rs,
      cl/tickets.txt; g++ 13, Mac tests again. cone-ring face 5 outward (1,270.82 and 3,078.85): right body not known.
   - The 211 private Shells don't change with 6b9c6d4065 (bool-cell ended, 0 differ). c2/soon/ef/walls reads all bodies;
     "on rim" misses past an opening are fine.
Limits: at most 3 worktrees, 40 lines of 160 characters per command, the turn ends at 180k.

## WAITING UNITS (start nothing twice)
- bool-g55c: 0055's gate (after core's), c2/o55/gate/go4.out "GATE55 END". Every changed body by points; the share of
  "boolean.joined" under 5 %; unions still unlike go into the ticket by name. Then feature_times, the lead installs.
- bool-pv: 1,688 picks of the stack on vibe2 after it, c2/pv/go.out "PV END", pv/cmp.txt. No Ok of v0.4.117 lost; the
  five sprockets stay Ok; loftmir 2 mm stays an error unless live2 confirms it.
- bool-gouts: bool-outside's gate after 0055's, c2/gate/outs.out. bool-outsm: its Mac tests, c2/outs/mac3.out.
- bool-newton2 (ymini2): c2/newton/go.out "NEWTON END"; fetch bool-keep/newton/{nm.jsonl,nm.err,diag-*.err} by hand.
- bool-stk (ymini): all kernel tests + clippy of the stack 6b9c6d4065, c2/stk/mac.out "STK END". It starts after "MDIAG
  END" in c2/mouth/mac/diag.out; bool-mdiag is withdrawn (its pid 21877 ended by me): if that line is missing, append it.
- bool-g56 (spark): 0056's memory numbers, c2/slit/g56/go.out "G56 END".
- bool-jf ended: the imported jack builds at faces 1 and 6 to 11 where it hit the limit before, none lost. bool-hol ended:
  504 made-up Shells, only what point 6 names is wrong or unlike its twin (c2/hol/res.tsv).
- The lead's order units set tickets aside (slotq.aside, ~/.slot-aside*): leave them alone.
- CI of parked/bool-outside-ci2 starts again by itself after the release's CI.

## WORKTREES (exactly three)
- bool-coreg (f3a10e43c0): core's gate; remove when it has ended. Then g55c makes bool-loose, gouts bool-regroup.
- bool-soon (6b9c6d4065 = parked/bool-stack3): keep clean until bool-stk has started. The header links in c2/ball/inc,
  c2/g/inc, c2/g/inc2 point at it: repoint them before it goes.
- bool-newton (89235c25d4 = parked/bool-newton): also borrowed for handoff lands and the slit land.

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
  NOSHAPE_LAND_QUEUE_HOST=vibe2, then back to bool-newton. Next number: ho249. This file stays short: old state goes
  to the archive, not into longer lines.

## CLEAN UP (exact paths, after searching queued tickets)
- After core's gate: worktree bool-coreg; g1225/{bnd,cli-tn-coreg,cli-tb-coreg,kbin-b-coreg,kbin-n-coreg,cli-b-coreg,
  cli-n-coreg,run-coreg}. After its timing: ymini2 bool-keep/coreft.
- After the slit and round lands: their parked branches, c2/slit, c2/half, /root/tmp/bool/{slit,round}, spark
  ~/agents/{bool-slitp,bool-drv-slit}, ymini2 bool-keep/{slit,round} (newton's run reads round/cli-round).
- After NEWTON END: c2/rail/{cli,cli.sym,tools,tools2}, vibe2 ~/tmp/bool/cli119-sym, ymini2 bool-keep/newton.
- The long list for everything older: item 29 of /root/bool-scratch/state-1227-1842.md (this machine only).
