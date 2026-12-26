# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 08:39 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **FIRST: b11's play is done (4,094 takes, b17q.res; 08:40): 5 takes really worse, so b11 is NOT queued.** te150e-r1b and -r2b s32 (Trim, a click at (35, 0) 15.5 px from a line's free end: live trims nothing, ours now trims the piece; the hover 600 ms before was at the same place), sketch-trim-key s12 (a constraint missing), sketch-undo-trim s7 and sketch-trim-drag s8 (one click of the Line tool makes two lines). The three sketch-* takes are old recordings in a tilted view without `atExact`, so the player's "oldest takes" part (7eba17c154) may do it; te150e has its pixels and may be a real change. b11q.res (the run before) is of 00:29, so the cause is in a commit since then: tags skasm-b11-pre (02:28) to -pre5, or one of the commits squashed. Snap traces of the five run on ymini (unit skasm-y16, y16.txt; logs skasm-keep/v16/TAKE.log, b11's rebased tree). Fix them, or take that one commit out, play the five again, then land.sh (branch b11 in skasm-next, rebased on main 08:39, clean).
- **skasm-exact is on main (ffb10ec9, 08:26).** To do: tell core (Extrude 51, Fillet 2's crank, Chamfer 3 on a rebuilt document), remove its worktree, branch and the copies on ymini2 and vibe2.
- **infento's opening, release CLI on ymini with asmopen in (y14.txt):** 12.5, 13.8 and 15.6 s with an empty store (load 6 to 11 from others; 32 s of CPU), a second reading 0.6 s; live 8.9 to 11.3 s, so 1.1 to 1.8 times live. The Mac wasn't quiet. "Filled" runs gave the same, because the CLI's assemblies get no result store at all (0 MB written): crates/ops/src/doc.rs:111 and :119 call `assembly_evaluator` without it; the app passes it (app-core doc_model.rs:146). Small fix: use `assembly_evaluator_with_store(cache, result_store())` there. Call graphs: ymini skasm-keep/v14/empty.txt, filled.txt, not read.
- **b11 = agent/skasm-b11 (worktree skasm-next, checked out, 33 commits on main of 07:33, clean).** For the 17:00 cut, on main by 12:30. All suites green on that tree (ymini2, 07:53): scene 702 and 11, solver 79 and 283, UI 1,456, assembly-ui 324. b17 plays on spark since 07:43 (slot of 40 min; long takes at the end: it may need a second slot; about 2,610 of 4,094 at 07:58). **The first 2,464 compared (b17p.res): 0 really worse, 8 better.** cmpres.py lists 32 "worse", all at steps the old player never reached: use `python3 truew.py b11q.res b17q.res`, which counts only what lies before the old stop. When the rest shows 0 too: rebase, land.sh in a unit, from skasm-next on branch b11.
- **b12 = agent/skasm-b12 (on b11, 7 commits), its own batch after b11.** The profile's sums per kind; what a dragged line is Parallel or Perpendicular to (live2 hm1225-unturned, hm1226-unturned2); MIDPOINT to the opposite edge's middle; new: both direction rules only when the dragged line is held by its FIRST end (sk546 and ev1213 pull the second one: those were the two red tests), and a part's edge in a sketch taken from 5 px over its face, not 6, with no tool and Dimension (hm1225-edgebox2). Its suites run on ymini2 since 07:55 (unit skasm-y15, y15.txt; logs skasm-keep/v15).
- **The longer player's new differences (32 in the first 2,464), read 07:58:**
  - to trace: hm1217-walkmidsq (3 takes) and ibjoin-3 (2): a line's start at a line's middle takes HORIZONTAL with the Origin (0.5 px away) in ours, MIDPOINT in live. ev1212-*-undo-redo (7): a circle at a boss's centre gets no CONCENTRIC in ours, perhaps the player's (no model edges in a second sketch). ev1214-session-hover-on-selected s30: HORIZONTAL twice instead of PERPENDICULAR. ev1211-use-face-locate-hole s46: a dimension placed that live doesn't place.
  - y16.sh and tr.lst (on ymini2) trace those five: `y14run.sh ymini2 y16.sh y16.txt` in a unit after y15, with the worktree on b12.
  - not targets: ev1214-probe-dim-line-*, sketch-hover-over-c from s50 and ev1212-revolve-remove-groove-* (their own live_defects); hm1223-chainarc (Line or Tangent arc by the pointer's way, live's three takes differ from one another); hm1220-sk3r-label2 (half pixels of a rel_px move).
  - small, open: hm1218-arcs, -arcs-sk, hm1223-arcsdrag (8 takes): a drag that can't move anything shifts a free point by 0.011 mm. Not looked into: ev1214-*sketch-heavy* s61 (Horizontal, 2 takes), hm1219-sktools3-intersect (the player plays no Intersect).
- **SPEED-ASM-OPEN:** measured again with asmopen in (unit skasm-y14, ymini, release CLI, mq2.py: three openings with an empty store, three with a filled one, two call graphs; y14.txt). Live: 8.9 to 11.3 s.
- **Core has** infento's errors (INFENTO-MORE-ERRORS): 1dc32b Extrude 51, 42, 79, Fillet 3 and 12 still fail with b11's sketches; f0eedd Fillet 3, 2, Chamfer 2; 74d3d6 Fillet 10.
- **live2 still owes (relay):** which end stays for a Parallel partner drawn the other way round, and a Perpendicular line pulled by either end (asked 07:35); a lock on a renamed or deleted named position (ASM-AUDIT-P2). Back edge: its takes agree with skasm-middle's rule, nothing to do.

## Next

1. After b11: tick EXTEND-ONTO-ITSELF, LEVEL-TIED-END-SLIDES, DIMENSION-ON-TILE-MARGIN, SKETCH-WAKE-TOO-LONG, CHAMFER-INSIDE-CORNER, SKETCH-TANGENT-ARC-END-VERTICAL, ELLARC-END-ON-AXIS-DRAG, TAKE-PLAYER-STOPS-EARLY, USED-LINE-DIM-SCALES, USE-OVER-OTHER-REGION, USED-ENDS-FALSE-TIE, SKETCH-FILLET-GAP-ESCAPE, PICK-WITHOUT-HOVER; one line to qa on what changed for the user.
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. ASM-SELECT-OTHER-POPUP: the popup is in ours since 11-26; asm-face-menu-select-other is in appr.lst to judge it.
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up when b11 is on main (look first, exact names)

ymini2 skasm-keep b9s, mb9s, pm-*, mpm, ue-m.sh, dq*, mdq, dqs, v9.log, v12, v14, v15, v16, x1; ymini skasm-keep dqs, mdq, v4*, v8 to v11.log, v13, v14, mqw, inf (after core); agents/skasm-next on both; spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs, agents/skasm-next's target; vibe2 ~/tmp/skasm b9*, b10*, b11*, wx-*, dbg, dbe, hv*, spd, mf.sh, agents/skasm-next; tags skasm-b8-pre, skasm-b11-pre to -pre5; branches agent/skasm-b6 to -b10, -c114 (after the release), -perplevel (3 unlanded commits, not judged).

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
