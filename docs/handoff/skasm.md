# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 21:05 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now (12-24 21:05 UTC)

**The lead's order (20:41):** run the player over all 3,002 takes for the whole stack; play at least five of the 23 newly
matching line takes in the app; land once the lead has named the 05:00 candidate (around midnight). Meanwhile the open
differences, biggest cause first, qa's three sketch tickets first (TAKE-ASM-BOX-CTRL is psui's). The sha list for 05:00
is sent (23 commits, all on main, 426c0b09ad and b095b83b9a included).

**1. The stack: agent/skasm-next (worktree skasm-next), 11 commits on 69c7a51044, one fix each, NOT compiled or tested yet:**
- 4ff6d9cb28 a line's end lit in passing wakes before Line's first click (alone, on the Line takes: 23 new matches, 0 worse)
- 90762c0fec a level line across a downward one is Perpendicular (live2's twelve crossway cases are its test)
- 1bfa51b933 a centre point arc's end takes no point off its circle nor the Origin (ac476-1 to -3)
- 6988186223 Enter with a line, then a corner picked for Sketch fillet; 5a624db1d7 Sketch fillet never lengthens two lines
- f935f88e1e a level line's end takes a curve ahead within a point's reach only (hm1218-vperp2 s429)
- 2a7b28cd26 an ellipse through its third click, or refused (rare-level s55, rare-snap s127)
- eb446d57d9 Dimension's second pick takes a plane edge on when a line square to it is picked (ses-editlate s97)
- fff48cd6bf the script runner finds "Construction (Q)" (ses-arcprofile s102; crate noshape, not in p5's tests)
- ef3ed406f6 a spline handle's tip levels 7.5 px above the Origin with a view too: b095b83b9a had the screen's y the wrong
  way round, and its test ran without a view (sp154r-handle-drag s38)
- 984f8f5c78 Equal on an arc and a circle keeps the one further left (cg573-place-curves s64)

**2. Running (units, logs in /root/tmp/skasm). At 21:02 both still waited for vibe2's one build slot:**
- **skasm-p5** (p5.sh; p5.log, p5t.log): full tests of app-core, sketch, scene, part-studio-ui, then the player's build, then
  all 3,002 takes plus crossway, crosslevel, perppoint, arcrad, dimown and --t3. Ends with `played / NEW / WORSE / END`;
  results all5.res. skasm-par is reset to 984f8f5c78 and its changed files are copied to vibe2, checked by md5: don't edit
  skasm-par while p5 or p6 runs. A compile error in the seven later commits shows in p5t.log: fix it in skasm-next, reset
  skasm-par to it, restart p5.
- **skasm-p6** (p6.sh; p6.log, p6b.log): after p5's build, the app (vibe2 ~/tmp/skasm/app-73), then 36 takes in it, list
  ~/tmp/skasm/p6, results ~/tmp/skasm/p6.log: eight line2-midpoint-wake, ac476, sp154r, crossway, vperp2, rare-*, ses-*,
  the fillets, and leftovers only the app can judge (cc192, cn163, sp154c, keysel, patseed-b, cg573, dt157,
  mirror-circle-chain, sketch-dim-escape).
- **skasm-a72, -pq, -pq3, -v18**: app replays in vibe2's slot queue. p17v-ac's ticket holds pr-00's lines (app-72, with
  426c0b09ad: the fillet takes; tell the lead only if one differs), pr-00's ticket the old p17v-ac lines (app-71). Results
  vibe2 ~/tmp/skasm/<list>.log. The log p17v-ac.log didn't exist yet at 20:51.
- Background watchers wait on p5 and on p17v-ac.log; they die at 2 h, the units don't.

**3. qa's tickets, to write into docs/TICKETS.md once p5 and p6 are read (none of it written yet):**
- TAKE-SKETCH-CONSTRAINTS: vperp2 and sp154r fixed in the stack (reopen the ticket behind b095b83b9a with qa's result and
  the cause above); ptcircref2 s185 listed (exact tie).
- TAKE-SKETCH-ELLIPSE: rare-level and rare-snap s127 fixed; rare-snap's second click (live takes no midpoint) asked of live2;
  rare-drag s31 (live scale 1.5009, ours 1.4541) waits for the third take.
- TAKE-SKETCH-SESSIONS: editlate and arcprofile fixed; editlate2 s164 is Onshape's own failure: after that undo its sketch
  takes nothing any more, Use, Line and a drag alike, in both takes. Not a target.
- hole17-sketch-three-points-ok starts from a prepared document, the player can't: play it in the app before a release.

**4. Found in this round, still open:**
- cc192-symmetric-arcs s58, cn163-sym-lines s54, in the player only so far: the first pick, a click at (1028, 494) on the
  arc's middle, selects nothing, twice in a row too and with graphics; 15 px along the arc it selects. Not the Escapes, not
  key n. Don't know what lies there; p6 shows whether the app does it too.
- sp154c-tangent-arcs s45: with graphics the tool is right, the shape isn't: live keeps the second arc and slides the
  first's centre (radius 11.2495 to 11.4909), ours moves the second. One take only: listed, not fitted.
- keysel s177: the player picks no region without graphics; p6 decides.
- sketch-offset-circle-inward s10 (iso view, second click 9 px from the first): live 2.9656 inward, ours the default 5.0
  outward. I was looking for where a second click takes the default (sketch_mode.rs, offset_*).
- In the player: dimown4 s139, dimown-radius s59 / s63, dimown-diameter s72. Not looked at.
- PERP-PLUMB-NO-ORIGIN: a and b are settled (PERPENDICULAR to the second line and VERTICAL with the point two back, or
  with the Origin): redo 7b09cbedd2 from agent/skasm-perplevel; c open. DIMFIL: check a press on a fillet value's leader
  (hm1224-dimfil, feel-bracket s230).
- The rest: sktools2-split s152, userflow4 s331, patseed-b s57, dt157 s28, ea167-drag-top s30, slotplate s180,
  rim590-touch s15, sketch-dim-escape s9, mirror-circle-chain s26, SKETCH-SNAP-PRIORITY-CROWDED (P1; the full takes
  hm1218-snapprio--t1/-t2 can be played), tr185 s61, used22 s54, text23-off-face, POINT-TOOL-JUMP-SNAP,
  TEXT-LETTER-HOVER-WHOLE, none-f s124, WAKE-JUMP, sp202 s35, boxhist-n0--t2 s171, tx161 s40 / s58, SPLINE-ARM-DRAG-RESHAPE.
  All by cause: /root/skasm-scratch/takes-by-cause.txt. A difference of the player's counts only once the app shows it.
- Listed, not fitted: the archive's list of 12-24 20:07, plus the jump takes ev1213-selected-line s17, sn187-intersection
  s23, dim-cutoff-showcons s24, cc184 s28, which contradict each other.

**5. Waiting for live2** (relay file /root/lead-scratch/relay/live2-c153-0750.md, asked 20:44): ELLIPSE-CLICKS,
LEVEL-ACROSS-LOW, FILLET-GAP, DIM-EDGE-ON-PLANE; third takes of chainarc, rare-drag, ibjoin-3, feel-flange.

**6. After that:** tell qa and psui through the relay that the player is on main, with the landed shas; psui may ask how to
play edgemid* (the player picks no part edges: the app). Tickets to add or close once replayed: POINT-TOOL-LINGER,
LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433.

**7. Clean up after use:** vibe2 ~/tmp/skasm (playe, play3, play4, play5, epp-*, nt, nt-out, va-out, va-g, all1 to all5,
all4-old, app-71 to app-73, g1-*, ab0, ab1, snp, dr); spark app-69, app-70, app-base, ~/tmp/skasm/tk, plb, pl, pa1;
skasm-open's copies on ymini and spark; branches agent/skasm-undo, -l1 to -l3, -rim, -mate, -all; worktree skasm-next once
landed. /root/skasm-scratch/shellcorpus stays: one of the last copies of the Shell corpus.

## How to run
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
