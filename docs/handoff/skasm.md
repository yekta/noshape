# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 07:38 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **skasm-exact (14ea4b1b36, lands ALONE, not with b11; QUEUED 07:33).** What it is: one commit, "a line drawn through the tools ends on a circle where it was given". sketch_draw put such an end up to 1 µm along the circle (since 7bc7b12367, 12-22: live's chords, meant for clicks only), which gave core 10 extra faces on infento's rebuilt hub. It touches only the headless tools (inference.rs, sketch_mode.rs with `exact_inference`, an e2e test); clicks in the app are as before. When on main: tell core (it rechecks Extrude 51, Fillet 2's crank, Chamfer 3 on a rebuilt document), remove the worktree and the copies on ymini2 and vibe2.
- **b11 = agent/skasm-b11 (worktree skasm-next, 33 commits, rebased on main 07:33, clean).** For the 17:00 cut, on main by 12:30. Left: b17's play of all takes on spark (unit skasm-b17, player mb17 = this tree), `python3 cmpres.py b11q.res b17q.res` with 0 worse, then land.sh in a unit. The two reds of 07:30 are NOT b11's but b12's.
- **b12 = agent/skasm-b12 (on b11, 7 commits), its own batch after b11.** The profile's sums per kind; what a dragged line is Parallel or Perpendicular to (live2 hm1225-unturned, hm1226-unturned2); MIDPOINT to the opposite edge's middle; new 07:37: both direction rules only when the dragged line is held by its FIRST end (sk546 and ev1213 pull the second one: those were the two red tests), and a part's edge in a sketch taken from 5 px over its face, not 6, with no tool and Dimension (hm1225-edgebox2). Its last two commits haven't been compiled yet.
- **SPEED-ASM-OPEN:** measured again with asmopen in (unit skasm-y14, ymini, release CLI, mq2.py: three openings with an empty store, three with a filled one, two call graphs; y14.txt). Live: 8.9 to 11.3 s.
- **Core has** infento's errors (INFENTO-MORE-ERRORS): 1dc32b Extrude 51, 42, 79, Fillet 3 and 12 still fail with b11's sketches; f0eedd Fillet 3, 2, Chamfer 2; 74d3d6 Fillet 10.
- **live2 still owes (relay):** which end stays for a Parallel partner drawn the other way round, and a Perpendicular line pulled by either end (asked 07:35); a lock on a renamed or deleted named position (ASM-AUDIT-P2). Back edge: its takes agree with skasm-middle's rule, nothing to do.

## Next

1. After b11: tick EXTEND-ONTO-ITSELF, LEVEL-TIED-END-SLIDES, DIMENSION-ON-TILE-MARGIN, SKETCH-WAKE-TOO-LONG, CHAMFER-INSIDE-CORNER, SKETCH-TANGENT-ARC-END-VERTICAL, ELLARC-END-ON-AXIS-DRAG, TAKE-PLAYER-STOPS-EARLY, USED-LINE-DIM-SCALES, USE-OVER-OTHER-REGION, USED-ENDS-FALSE-TIE, SKETCH-FILLET-GAP-ESCAPE, PICK-WITHOUT-HOVER; one line to qa on what changed for the user.
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. sketch-hover-over-c s50 to s52 (what holds the press: SKDBG trace, y14b on ymini2).
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up when b11 is on main (look first, exact names)

ymini2 skasm-keep b9s, mb9s, pm-*, mpm, ue-m.sh, dq*, mdq, dqs, v9.log, v12, v14, x1; ymini skasm-keep dqs, mdq, v4*, v8 to v11.log, v13, v14, mqw, inf (after core); agents/skasm-next on both; spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs, agents/skasm-next's target; vibe2 ~/tmp/skasm b9*, b10*, b11*, wx-*, dbg, dbe, hv*, spd, mf.sh, agents/skasm-next; tags skasm-b8-pre, skasm-b11-pre to -pre5; branches agent/skasm-b6 to -b10, -c114 (after the release), -perplevel (3 unlanded commits, not judged).

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
