# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 22:45 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now (12-24 22:45 UTC)

**The lead's order (21:08):** 1) the line-waking stack: the player over all 3,002 takes, five of the 23 in the app (short
ticket on vibe2), tests; land after the lead has named the 05:00 candidate (around midnight). 2) qa's three sketch tickets.
3) b095b83b9a (answered: 89e928bbdc, the screen's y was the wrong way round with a view). 4) the rest of the 144, biggest cause first. **Newest (22:40): vibe2 is kept for the release until qa's
verdict on the 05:00 candidate: nothing of mine runs there.** Builds, tests and replays go to spark (open since 22:20, one at a time,
through ~/bin/slot; NOSHAPE_RB_HOST=spark); ymini's slot is fine for tests. If spark stops answering: start nothing there, tell the lead.
p17v-ac, pr-00 and pq-01 are out of the queue (units skasm-a72, -pq, -pq3, -v18 stopped); the Macs stay with the release.

**1. The stack: agent/skasm-next = c0d750a46c (worktree /root/projects/noshape-wt/skasm-next), 19 commits on 69c7a51044, one fix
each.** NOT landed. The first test run (22:12) had 8 failures, all fixed and folded into their commits; sketch and scene passed at
22:29, before the last two changes (the plumb rule from a chain's third line on; Trim keeps a selected construction curve).
docs/TICKETS.md still names older hashes: put the landed ones there.
- 4ff6d9cb28 skasm: before a line's first click a line's end the pointer lights in passing wakes (live2 ev1215-sketch-line2-midpoint-wake)
- 90762c0fec skasm: a level line drawn across one drawn downward is Perpendicular either way, and above the middle of one ending level with the Origin (live2 hm1224-crossway)
- 1bfa51b933 skasm: a centre point arc's end clicked near the Origin or a point off its circle takes neither (live ac476-arc-end-origin-1..3, cparc-end-1121)
- 6988186223 skasm: Enter with a line and then a corner picked for Sketch fillet rounds the corner (live2 hm1221-skfillet-boxclick s308)
- 19b301f4c2 skasm: Sketch fillet of two lines never lengthens them: when the arc would miss one, both stay picked and Enter makes nothing (live2 hm1219-sktools-fillet s240)
- b1089b6834 skasm: a level or plumb line's end takes a curve ahead within a point's reach only, not 8.2 px off (live2 hm1218-vperp2 s429)
- a80a8cc6e1 skasm: an ellipse goes through its third click; one clicked beyond the major axis' end is refused with live's words (live2 hm1224-rare-snap s127, rare-level s55)
- 89a7114a5c skasm: with a line square to it picked, a plane seen edge on is the Dimension tool's second pick (live2 hm1224-ses-editlate s97)
- 08099d41e4 skasm: the script runner finds a toolbar button named with its key (live2 hm1224-ses-arcprofile s102)
- 89e928bbdc skasm: a spline handle's tip levels 7.5 px above the Origin in the app too, not only without a view (live sp154r-handle-drag s38)
- 5001566784 skasm: Equal on an arc and a circle keeps the one further left, as with two circles (live cg573-place-curves s64)
- 993c9ab200 skasm: a chain's square line ends plumb with a point or the Origin before level with one (live2 hm1224-perplevel, hm1224-perppoint)
- 1206099431 skasm: the take player plays a sketch's ok and cancel, and the next sketch after them
- ced989565d skasm: Shift keeps a 3 point arc's third click off the half circle (live2 hm1224-dimown4 s139, 20 arcs)
- 1c0dc1561f skasm: a line's midpoint less than 0.4 px from a point's vertical or level is taken (live2 hm1224-ses-slotplate s180)
- 5a3a338803 skasm: a line's end dropped on a point brings its line there as it was, the point's own geometry unmoved (live2 hms1215-none-g-line_end s65)
- c8eabf7686 skasm: Split cuts an arc by its middle too, where clicked (live2 arcmidsplit, hm1219-sktools2-split s152)
- 04b28e621e skasm: Equal and Horizontal on several lines keep each line's held start; Equal takes the shortest's length (live ev1214-sketch-three-lines-selected-toolbar-equal, -horizontal)
- c0d750a46c skasm: under Trim a selected construction curve stays selected as the pointer crosses it, so a click on it only unselects it (live cq173-trim-construction s46-47)
- Open beside them: Parallel on three lines (live keeps the third, one take only: not fitted).

**2. Running and still to run (scripts and logs in /root/tmp/skasm; units skasm-p5, -p6, -p8, -p9, -p10 are stopped, nothing left on vibe2):**
- **skasm-s1 (s1.sh, s1.log; on spark, one step after the other):** build of c0d750a46c (BUILD, s1b.log; player ~/tmp/skasm/play7),
  the 188 takes of first.lst (FIRST; first7.res), full tests of sketch, scene, part-studio-ui (TESTS, 0 is green; s1t.log), then all
  takes of sel5.lst (all7.res), END. NEW and WORSE are against all1 to all4.res.
- **Played already, not to be played again:** play5 (the stack before its corrections) over 2,916 of 3,022 takes on vibe2: all5.res,
  2,667 match, 45 new, 82 worse (worse5.lst), 106 not played (missing5.lst). first.lst is those 82 and 106. Some of the 82 failed
  only from vibe2's load (four did, and matched alone), some from the 0.9 px midpoint limit, now 0.4 px (hm1223-levcirc-b s41).
- **The app: none of the 40 takes was played** (p6 was still waiting in vibe2's queue). noshape's ui_script tests passed there (22:36).
  To do on spark, after skasm-s1: build the app of c0d750a46c, then the list in p6.sh (three apps at a time, `/skasm/` in the
  command): eight line2-midpoint-wake of the 23, crossway, perplevel, perppoint, sp154r, te150-split-arc, sktools2-split and the
  rest. The lead wants five of the 23 seen in the app before the stack lands. app-73 on vibe2 is x86 and two changes older.
- **The debug build** (p10.sh, written for vibe2: set the host to spark first; dbg.py patches skasm-par and takes it back; never
  commit it): prints which snap takes the block's corner from 8 to 9 px at 0.0889 mm/px in hm1218-snapprio (s2505, s2523; live
  stops below 8 px).
- live2 (relay, 22:20): ELLIPSE-CLICKS first take: an ellipse's 2nd and 3rd click take only a line's end or a Point (QUADRANT, then
  COINCIDENT), never a midpoint or a line; an elliptical arc's start beyond the long axis' end is not refused (minor = half the
  major). Code it when hm1224-ellclick has its second take. Asked at 22:21: RIM-AT-LINE-END, LINE-UP-FROM-RIM.
- Read and left: ta1218-vert-f26 (our rule covers it, the player differs), sn152-on-line (0.36 mm in a turned view),
  te150g-p2 (one take against the measured reach), sketch-mirror-box-select (its sibling take disagrees).
- **Worktree skasm-par** (/root/projects/noshape-wt/skasm-par, branch agent/skasm-midwake) belongs to skasm-s1: don't edit
  or reset it while they run. If its tests fail: stop skasm-s1, fix in skasm-next, reset
  skasm-par to it, start it again (systemd-run line as in "How to run").

**What comes next:** read s1.log: fix or drop a commit that makes a take worse. Then the app: the eight line takes and
the fixed takes must match in the app. Then wait for the lead to name the 05:00 candidate (around midnight), rebase on main,
land.sh in a unit, tick off the tickets, remove worktree skasm-next. Meanwhile section 4.

**3. qa's tickets are written (docs/TICKETS.md, 88a36f478c):** CONSTRAINTS, ELLIPSE and SESSIONS with their causes,
SPLINE-TIP-LEVEL reopened, SPLIT-ARC-MIDDLE new, the crowded snaps at 799 of 807. Tick them off once seen in the app.

**4. Still open:**
- SKETCH-SNAP-PRIORITY-CROWDED (P1), eight states, t1 = t2: play with starts.json beside the takes, read with clus.py / cells2.py
  (vibe2 ~/tmp/skasm, results sn-out). Best lead: s2507, s2525 (close zoom, 0.0889 mm/px): ours takes the block's corner over a
  line's midpoint from 8.6 px, live from under 7.5; at 0.1778 mm/px both agree. `plane_vertex_snap` limits it to 7.5, so the
  corner comes from somewhere else (sketch.rs `unhovered_snap`'s `hovered`?): needs a debug build.
- cc192-symmetric-arcs s58, cn163-sym-lines s54: the first pick, exactly on the curve's middle, selects nothing in the player;
  p6 shows whether the app does it.
- hm1219-hooksnap s460 (ours PERPENDICULAR, live on the curve 4.8 px off): see whether 46ba638931 (level line's end) changes it.
- one take each, not looked into: ev1213-sketch-circle-rim-on-line-endpoint s17 (live TANGENT, ours COINCIDENT with the end),
  sketch-mirror-box-select s16 (same), ev1213-sketch-line-from-circle-rim-upward s17, te150g-p2 s21, sn152-on-line s25,
  sk28-trim-drag-through-undo s24 (likely the crossway rule), cq173-trim-construction s47.
- Not targets: sketch-offset-circle-inward s10 (two newer takes place the default), hm1224-rare-drag s31 (overshoot depends on
  live's moves), dimown-radius and -diameter (live's dialog lay over those clicks), rim590-touch-*, om400-circle-on-line and
  bk471-* (read a step late), unwake2-chain2 / -chain3 (one setup). DIMFIL matches to 0.0001 mm: done.
- The rest by cause: /root/skasm-scratch/takes-by-cause.txt. A difference of the player's counts only once the app shows it.

**5. Waiting for live2** (relay file /root/lead-scratch/relay/live2-c153-0750.md): ELLIPSE-CLICKS, LEVEL-ACROSS-LOW, FILLET-GAP,
DIM-EDGE-ON-PLANE. The third takes are in (21:06): chainarc = t1 (from s174 t1 = t2), rare-drag s126 = t2, ibjoin-3 = t2,
feel-flange = t2, patseed-d and -d3 = t1.

**6. After that:** tell qa and psui through the relay that the player is on main, with the landed shas; psui may ask how to
play edgemid* (the player picks no part edges: the app). Tickets to add or close once replayed: POINT-TOOL-LINGER,
LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433.

**7. Clean up after use:** vibe2 ~/tmp/skasm (playe, play3, play4, play5, epp-*, nt, nt-out, va-out, va-g, all1 to all5,
all4-old, app-71 to app-73, g1-*, ab0, ab1, snp, dr); spark app-69, app-70, app-base, ~/tmp/skasm/tk, plb, pl, pa1;
skasm-open's copies on ymini and spark; branches agent/skasm-undo, -l1 to -l3, -rim, -mate, -all; worktree skasm-next once
landed. /root/skasm-scratch/shellcorpus stays: one of the last copies of the Shell corpus.

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
