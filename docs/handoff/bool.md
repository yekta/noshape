# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-27 21:23 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-27 22:14 UTC)
0. FIRST WHEN IT COMES: THE GATE OF CORE'S SPEED FIX (0.4.119 waits for it). The commit will be core's f2d7607814 (origin/parked/
   core-foot-cheap) PLUS A TEST CHANGE, so a new id: BUILD AND START ONLY WHEN CORE CONFIRMS THE FULL ID (lead, 21:52). b781b5a9f7
   and older are dropped. VERDICT TO THE LEAD BY 03:30; anything worse at once.
   - COMPARE WITH f3a10e43c0 (vibe2 g1225/trim/cli-base, has the bounds' trace). The run also covers 3c75834c46, 7e07346bb6 and skasm's
     chamfer and sheet metal changes since. A difference: say which of the three it comes from.
   - START: `systemd-run --unit=bool-trimfix -E HOME=/root -E PATH=$PATH bash -c "bash /root/bool-scratch/c2/gate/trim/fix.sh <sha> >
     /root/bool-scratch/c2/gate/trim/fix.out 2>&1"`. Builds in vibe2 ~/agents/bool-lpar, the folder cli-doubt is built in too: only
     after "BUILT doubt" in c2/doubt/v2.out, or stop unit bool-doubtv5 and its remote cargo first. One traced build, used for the times
     too (lead). Then group 1 Shell picks, group 2 Fillet picks + bounds, dock, times. About 1 h 40, an estimate; never run yet.
     group.sh starts its parts one by one, the next only at 9 GB free (lead).
   - It needs main's records (kept-*.json) from unit bool-trimbase ("BASE END" in trim/base.out), whose tickets wait behind the picks.
     When the fix comes before the picks end: stop bool-pk6 and its remote run, let the base run, then the fix.
   - VERDICT MUST GIVE: 403 and 405 for 0.4.118, main and the fix, and every other feature over 0.1 s slower.
   - Numbers from core for b781b5a9f7 (not the final code): 403 59 -> 58 ms, 405 467 -> 512 ms. 7e07346bb6 has 405 at 782 against 425:
     core timed a program with the same fillet files, so mine is not built any more.
   - 0055's gate part (unit bool-g55c, c2/o55/gate/hold2.sh) is WITHDRAWN for this fix: queue it again after the gate.
1. CORE'S GATE IS GREEN (told core and the lead 21:06; accepted): f3a10e43c0 against main f087fd214a. core lands it as 7e07346bb6.
   - Picks: 12 WORSE, all Error in v0.4.111 too; the -9 was pickmatrix.py's own 120 s limit. Again on main and branch in turn, by
     processor time (c2/gate/pk4: pkrun.py, out1.txt, out2.txt, reader cmp.py): the same error on both, no real difference in time
     or memory. The 7 old Oks the run never reached: same bodies (ok.txt). Bounds: 231 documents, 924 runs, 8,238 statuses, 0 differ.
   - PICKS AT 22:14: 262 of about 404 lines (202 picks, two versions), running. TELL THE LEAD AT 22:30 HOW FAR THEY ARE. Nothing
     worse so far in the first 63 lines. A PICK THAT RAN THROUGH A MEMORY PAUSE DOESN'T COUNT (21:46:04 to 21:48:38, 21:54:59 to
     21:55:08): cmp.py lists them as THROUGH A PAUSE; repeat them at the end, one lane: a list in g1225/pk4-re.list, OUT=$PWD/pk4-re.out
     python3 pkslot.py 240 1 pk4-re.list main=$PWD/cli-b-coreg new=$PWD/cli-n-coreg. Two repeated already, alike on both:
     draft-pool-hang-2133 -30.4021 out 1 mm (Ok; Error in the pause) and linear-rail -100.0 0.0036 out 1 mm (Error on both).
     Read: scp vibe2 g1225/pk4-all.out to c2/gate/pk4/part.out, python3 cmp.py part.out.
   - STILL OWED, to the lead by 04:30: one slot ticket on vibe2, pid 711725, behind qa's speed check (until about 21:44): the 25
     picks that differ from v0.4.111 and the 177 it has no result for, main and branch in turn. Unit bool-pk6; vibe2
     g1225/pkslot.sh, results g1225/pk4-all.out (it goes on where that ends; queue the script again if it stops). When
     c2/gate/pk4/slot.out says "SLOT END": copy pk4-all.out here, `python3 c2/gate/pk4/cmp.py <file>`: DIFF, SLOWER, MEM and ONLY
     lines are what counts. An Ok that becomes an Error, or another body: the lead takes the change out again. 8 pairs done: same.
   - POINTS PART, before the next gate (lead): it judged NOTHING. Cause: its test bool_replay::recorded_results_looked_over isn't in
     the binaries, and points.py doesn't split joined corpus names ("bool-corpus,corpus2"). Wanted: with no changed body it says "no
     body changed, nothing to judge" and how many it compared; if it compared nothing it FAILS.
   - Worktree bool-coreg now holds branch bool-doubt (item 5). Its vibe2 files (cli-b-coreg, cli-n-coreg) go after the 202 picks.
2. SLIT EDGES: QUEUED 7630ca5235 at 20:30, not seen landed yet. picks6 clean. picks7 through: all 16 fail on main and slit alike,
   at most 15 % more CPU and 4 % more memory (told the lead; table c2/slit/pk/big7-final.jsonl, reader cmp7.sh). None over
   20 GB. Once LANDED: save the tables, then delete spark ~/agents/bool-slitp and my picks output folders there (lead), but
   bool-g56 (0056's picks, c2/slit/g56) runs in bool-slitp since 20:41: let it end first.
3. ROUND HOLE: NOT in the 05:00 release. The new Oks of the big run belong to it, not to the slit edges: the CLI was both
   changes together. Housing's four are right. c2-config-parts-screws, 1 mm, two socket sides: WRONG (the shank's core
   stays solid). draft-pool-hang 2133 and b184: the right body isn't exported yet (c2/cl/bod/body.py took a 13-face body;
   the wanted one has 39 faces, 22,634.76 and 22,869.87 mm3). Linear rail (-70 0 4.675) 1 mm: c2/slit/wn's body misses 2
   of 327 points, near face 24's rim at z = 3; not judged. Fix the screws (right or an error), then the next release.
4. (22:11: the Mac run of 6b9c6d4065 didn't compile: crates/kernel/tests/shell.rs:1286 compares last_shell_path(), a String, inside a
   tuple with "quadrics": write "quadrics".to_string() or compare it alone; do it on bool-stack4, then run again.)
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
5. P1 INTERFERENCE-ERROR-SAYS-NONE. FIRST STEP, TO BE QUEUED BY 02:00: branch bool-doubt = parked/bool-doubt **2ec6b317e3** (worktree
   bool-coreg). An empty common with OCCT's acquired-self-intersection warning gets the path "occt_doubtful"; common_sure makes it an
   error, only Interference calls that. 1a62ab7d43 was WRONG (asked the builder after b.reset(): signal 11 in OCCT commons, and the
   test took any reason); fixed, the test wants "too inexact".
   - TESTS GREEN on ymini 22:05 (5 of 5). PUBLIC CHECK DONE there: 231 documents, 504 tabs, no failed tab, SIX pairs newly named:
     cli-fillet-segv Part 1 with Parts 3, 4, 13, 14, 15; cli-draft-hang Part 2 with Part 3 (c2/doubt/out-mac.jsonl, reader named.py).
   - STILL OPEN: are the six really apart? Their records are in c2/doubt/rec (the .txt with "path occt_doubtful"); the point check
     `ovl 4000` ran out of its 110 s without a line. Run `cd c2/doubt/rec; ../../ovl/ovl 400 <record>.brep` one by one. Pairs really
     apart must not be named (lead): then a finer condition is needed before landing.
   - STILL OPEN: the goggles file with cli-doubt: unit bool-doubtv5 builds it on vibe2, then gog.sh -> c2/doubt/v2.out "V2 END",
     gog.jsonl. Both pairs (1,196 and about 190 mm3) must be named. g++-13 syntax check of boolean.cpp is clean.
   - Both good: `tools/tiers/land.sh` from bool-coreg. spark's runs of it are withdrawn.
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
  NOSHAPE_LAND_QUEUE_HOST=vibe2, then back to bool-newton. Next number: ho254. This file stays short: old state goes
  to the archive, not into longer lines.

## CLEAN UP (exact paths, after searching queued tickets)
- After core's gate: worktree bool-coreg; g1225/{bnd,cli-tn-coreg,cli-tb-coreg,kbin-b-coreg,kbin-n-coreg,cli-b-coreg,
  cli-n-coreg,run-coreg}. After its timing: ymini2 bool-keep/coreft.
- After the slit and round lands: their parked branches, c2/slit, c2/half, /root/tmp/bool/{slit,round}, spark
  ~/agents/{bool-slitp,bool-drv-slit}, ymini2 bool-keep/{slit,round} (newton's run reads round/cli-round).
- After NEWTON END: c2/rail/{cli,cli.sym,tools,tools2}, vibe2 ~/tmp/bool/cli119-sym, ymini2 bool-keep/newton.
- The long list for everything older: item 29 of /root/bool-scratch/state-1227-1842.md (this machine only).
