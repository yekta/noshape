# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-27 20:27 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-27 20:27 UTC)
1. CORE'S GATE on f3a10e43c0 (counts for core's landing commit), vibe2, unit bool-coreg. Verdict to core AND the lead
   BEFORE 22:00, as soon as the picks are through; core lands on it.
   - Ticket 1 GREEN 18:55 (bool, knurls, heavy). Ticket 2: shells rc 0 at 19:37; parity 108 of 122 shards at 20:26, no
     verdict yet, paused 20:05-20:08 (3 GB free); then points and verdict: c2/gate/coreg/parity.out.
   - Ticket 3 (picks, pid 3585715, unit bool-corepk) behind it: c2/gate/pk2/out.txt "PICKS END"; then "GATE END coreg" in
     c2/gate/coreg.out. A lost Ok in the picks: check it with cli-b-coreg too.
   - Bounds check (unit bool-bndfirst) starts by itself after the verdict: v0.4.119 against the branch on 1 and 8 threads,
     c2/gate/bnd/first.out "FIRST END"; python3 c2/gate/bnd/judge.py c2/gate/bnd/out1.jsonl. Nothing that built may stop
     early. Its second half only if the verdict needs it; tell the lead then.
   - Misses under load over 60 are run once more, alone. A red case: name it to core and the lead at once; is it only
     Enclose (109.2 mm3 right, 146.9 the broken mesh)? Free memory under 4 GB on vibe2: tell the lead with the pids.
   - Timing GREEN (221 documents, 3,702 features against v0.4.118, 0 slower, 0 status changes): core isn't told yet.
2. SLIT EDGES (SHELL-SHEETS-SLIT-EDGES): LAND STARTED 20:24, 7630ca5235 on branch bool-slit, log
   /root/bool-scratch/land-slit.out. Read it until QUEUED (deadline 22:00), then tell the lead. If its check failed, fix
   and land again from branch bool-slit.
   - picks6 over 20:22, verdict clean: 71 picks with main's CLI and the slit edges' alone, no status differs, 8 bodies differ
     only in edges, the same volumes. All 11 lost Oks are errors with main too (in SHELL-RAIL-OUR-FUSE-SLOW).
   - picks7 (unit bool-big, spark ~/agents/bool-slitp/big.out, "BIG END" in c2/slit/pk/big.log): the 16 that went over 7 GB,
     main and slit in turn. So far 3 pairs, all errors on both, CPU s and GB main / slit: sprockets (18.29 -12.22 0)
     2 mm 111 / 114, 9.05 / 9.07; screws (-1.299 0.75 2.912) 1 mm 85 / 92, 7.77 / 7.33; sprockets (-18.29 12.22 0) 2 mm
     109 / 105, 9.05 / 9.22. Send the lead the rest when it ends; where main goes over 20 GB too: a ticket with names.
3. ROUND HOLE: NOT in the 05:00 release. The new Oks of the big run belong to it, not to the slit edges: the CLI was both
   changes together. Housing's four are right. c2-config-parts-screws, 1 mm, two socket sides: WRONG (the shank's core
   stays solid). draft-pool-hang 2133 and b184: the right body isn't exported yet (c2/cl/bod/body.py took a 13-face body;
   the wanted one has 39 faces, 22,634.76 and 22,869.87 mm3). Linear rail (-70 0 4.675) 1 mm: c2/slit/wn's body misses 2
   of 327 points, near face 24's rim at z = 3; not judged. Fix the screws (right or an error), then the next release.
4. STACK, next release: the cone fixes are finished, local branch bool-stack4 = 275d96991e on 6b9c6d4065 (not pushed).
   - Compared: made-up, kept and private Shells, in and out: only cone-ring and cone-side change (both right by points) and
     two private bodies lose two edges at the same volume. Runs left alone: c2/cl/left.out "LEFT END" (13655d43da6b7386,
     cone-side 7-0-2: no result in 100 s before and after).
   - The stack's driver (c2/q/ws.fin) turns down the screws' 1 mm Shell only after 60 to 257 s: refusal too slow.
   - Then: bool-soon on bool-stack4 once bool-stk ended, the five hollows' rows for expected.tsv from
     made_up_shells_keep_their_hollows, push as parked/bool-stack4, g++ 13, kernel tests, Mac tests, corpora, gate.
   - live2 (19:5x): loft-mirrored outward 2 mm, top removed: 4,078.9043 mm3, 11 faces; ours 4,078.967 and, mirrored,
     4,078.387. The same on main, holds nothing. The TOP removed inwards is 1,547.1023 (1 mm) and 2,807.4767 (2 mm),
     11 faces; 1,185.1608 and 2,220.5731 are the FLAT SIDE. No test or table of mine uses those two.
     Data: live/bool/shell-smooth-rim-1227/lofttop-t*.json, loftout-t*.json.
5. NEW P1 AFTER TONIGHT'S LANDINGS: INTERFERENCE-ERROR-SAYS-NONE. In the private goggles file 0.4.118 and today's
   candidate find 0 of 2 overlaps; main of 12-26 found both (1,897.6 and 1,294.9 mm3). First the silent pair: its Boolean
   answers "nothing in common". A check takes 8 minutes and 2.5 GB: cut the two parts into a small case first. The file
   stays on vibe2 and this machine.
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
- bool-g56 (spark): 0056's memory numbers, c2/slit/g56/go.out "G56 END"; waits for BIG END, 36 GB free per pick.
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
  NOSHAPE_LAND_QUEUE_HOST=vibe2, then back to bool-newton. Next number: ho250. This file stays short: old state goes
  to the archive, not into longer lines.

## CLEAN UP (exact paths, after searching queued tickets)
- After core's gate: worktree bool-coreg; g1225/{bnd,cli-tn-coreg,cli-tb-coreg,kbin-b-coreg,kbin-n-coreg,cli-b-coreg,
  cli-n-coreg,run-coreg}. After its timing: ymini2 bool-keep/coreft.
- After the slit and round lands: their parked branches, c2/slit, c2/half, /root/tmp/bool/{slit,round}, spark
  ~/agents/{bool-slitp,bool-drv-slit}, ymini2 bool-keep/{slit,round} (newton's run reads round/cli-round).
- After NEWTON END: c2/rail/{cli,cli.sym,tools,tools2}, vibe2 ~/tmp/bool/cli119-sym, ymini2 bool-keep/newton.
- The long list for everything older: item 29 of /root/bool-scratch/state-1227-1842.md (this machine only).
