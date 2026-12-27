# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-27 19:16 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-27 19:16 UTC)
1. CORE'S GATE on f3a10e43c0 (counts for core's landing commit), vibe2, unit bool-coreg. Verdict to core and the lead
   BEFORE 22:00; core lands on it. Ticket 1 GREEN 18:55 (bool, knurls, heavy).
   - Ticket 2 (parity, pid 3417075) starts when qa's run ends, 19:35 at the latest. Result: c2/gate/coreg/parity.out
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
2. CORE'S TIMING on ymini2, unit bool-coreft, pid 76179, after core's own tests there: c2/coreft/ft.out "FTC END". 221
   public documents against v0.4.118. Holds core's land only if something is both 20 % and 0.1 s slower.
3. SPARK'S PICKS for slit edges + round hole (1,688). 1,055 have results; half 2 was ended 19:06:56 by the slot scope's
   24 GB limit (too many lanes), so 633 are left. Spark is held by the lead (disk); then these run by themselves:
   - picks4.sh, pid 2551054, first in the lead's order: the 633 on fewer lanes (under 20 GB, about 35 min) and 35 of the
     49 comparison picks. fin.out "FIN END" (its cmp.txt is not final).
   - unit bool-fin2 (fin2.out) then queues picks6.sh, the comparison picks still left: SEND THE LEAD ITS PID when
     "FIN2 results" is printed, the lead puts it first. "ALL OVER" = everything is in.
   - Then python3 c2/slit/pk/verdict.py (SLIT, ROUND), pk/cmp.txt against v0.4.117 (Linux-only losses must also be lost
     with cli-base; new Oks checked by points). Picks without a result: left.list. At the end append "PK END" to
     pk/go.out (bool-g56 waits for it).
4. SHELL-SHEETS-SLIT-EDGES (bool-slit 98c28c6f11 = parked/bool-slit; merges cleanly with main at 19:03): all green but
   the picks. QUEUE BY 22:00 for the 05:00 release: check the branch out in worktree bool-newton, then
   `bash c2/ball/land-go.sh <worktree> /root/bool-scratch/c2/slit/mac/mac-land.out slit 2`, read its log to QUEUED.
5. SHELL-ROUND-HOLE-LOSES-FILLETS (P1; 603262b5b1 = parked/bool-round5 on core's branch, 4ff1054424 on main): into
   05:00 only if the picks are green by 21:30, as its own commit after the slit edges; else the next release. Tell qa
   which picks change on purpose.
6. NEW, for the stack (next release): OCCT's offset gave a wrong body as Ok in two ways, found by the made-up set
   (cone-side, a cone out of a block's side): the opened face stayed closed over a sealed hollow (face 6, 1 mm), and the
   boss stayed solid (face 5, 2 mm). Two checks in by_offset (shell.cpp) turn it down, and the slabs then build it.
   Diff on 6b9c6d4065: c2/cl/offset-checks.diff (tree c2/cl; driver c2/q/ws has it, ws.before not).
   - Of 76 made-up Shells the offset builds only the 4 wrong ones change. Face 6: both twins 3,487.36 mm3, points clean.
     Face 5: 6,873.82 mm3, nothing extra, 1 and 3 points missing (to look at); the twins have 20 and 28 faces.
   - Kept set (264 inward) and 4 private Shells the offset builds: none differs (/root/tmp/bool/cl/kept.out, c2/cl/ab.sh;
     it only compares Shells the offset builds: 4 of the 268).
   - Then: commit on the stack once bool-stk has ended, a test with cone-side, a ticket, the Mac tests again.
   - Ticket to file too: cone-ring face 6 outward (a step 0.5 mm wide in a bore, 1 and 2 mm walls): the slabs' body
     differs between mirrored twins (1,617.21 and 1,579.39 mm3), wrong on both.
   - c2/soon/ef/wall reads only a result's first body: use `walls` (all bodies). "on rim" misses past an opening are fine.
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
- bool-cell (here, after bool-hol): the 211 private Shells with 6b9c6d4065 (ws.cell) against the stack before it,
  /root/tmp/bool/cell/end.txt; no difference expected.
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
  NOSHAPE_LAND_QUEUE_HOST=vibe2, then back to bool-newton. Next number: ho248. This file stays short: old state goes
  to the archive, not into longer lines.

## CLEAN UP (exact paths, after searching queued tickets)
- After core's gate: worktree bool-coreg; g1225/{bnd,cli-tn-coreg,cli-tb-coreg,kbin-b-coreg,kbin-n-coreg,cli-b-coreg,
  cli-n-coreg,run-coreg}. After its timing: ymini2 bool-keep/coreft.
- After the slit and round lands: their parked branches, c2/slit, c2/half, /root/tmp/bool/{slit,round}, spark
  ~/agents/{bool-slitp,bool-drv-slit}, ymini2 bool-keep/{slit,round} (newton's run reads round/cli-round).
- After NEWTON END: c2/rail/{cli,cli.sym,tools,tools2}, vibe2 ~/tmp/bool/cli119-sym, ymini2 bool-keep/newton.
- The long list for everything older: item 29 of /root/bool-scratch/state-1227-1842.md (this machine only).
