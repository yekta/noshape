# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 21:47 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now (12-24 21:47 UTC)

**The lead's order (21:08):** 1) the line-waking stack: the player over all 3,002 takes, five of the 23 in the app (short
ticket on vibe2), tests; land after the lead has named the 05:00 candidate (around midnight). 2) qa's three sketch tickets.
3) b095b83b9a (answered: 8acecb713d, the screen's y was the wrong way round with a view). 4) the rest of the 144, biggest cause first. **spark is away: start and retry nothing
there until the lead says so, also when it answers again.** vibe2's slot is short: only what must be seen in the app.
p17v-ac, pr-00 and pq-01 are out of the queue (units skasm-a72, -pq, -pq3, -v18 stopped); the Macs stay with the release.

**1. The stack: agent/skasm-next = 3a81cc1958 (worktree /root/projects/noshape-wt/skasm-next), 18 commits on 69c7a51044, one fix
each.** NOT landed. Clippy is clean over scene, sketch, part-studio-ui and noshape with their tests (21:29); NO test has run yet.
The hashes changed at 21:28 (a fillet test that didn't compile was folded into its commit): docs/TICKETS.md still names the old
ones (f935f88e1e, 2a7b28cd26, eb446d57d9, fff48cd6bf, ef3ed406f6, e2701aa6b8, 981aaea1d7, e85ba368bd, 684f2f81f8). Put
the landed ones there.
- 4ff6d9cb28 skasm: before a line's first click a line's end the pointer lights in passing wakes (live2 ev1215-sketch-line2-midpoint-wake)
- 90762c0fec skasm: a level line drawn across one drawn downward is Perpendicular either way, and above the middle of one ending level with the Origin
- 1bfa51b933 skasm: a centre point arc's end clicked near the Origin or a point off its circle takes neither (live ac476-arc-end-origin-1..3, cparc-en
- 6988186223 skasm: Enter with a line and then a corner picked for Sketch fillet rounds the corner (live2 hm1221-skfillet-boxclick s308)
- 19b301f4c2 skasm: Sketch fillet of two lines never lengthens them: when the arc would miss one, both stay picked and Enter makes nothing (live2 hm12
- 46ba638931 skasm: a level or plumb line's end takes a curve ahead within a point's reach only, not 8.2 px off (live2 hm1218-vperp2 s429)
- 267922b901 skasm: an ellipse goes through its third click; one clicked beyond the major axis' end is refused with live's words (live2 hm1224-rare-sn
- da8e2dd934 skasm: with a line square to it picked, a plane seen edge on is the Dimension tool's second pick (live2 hm1224-ses-editlate s97)
- 88e2d60296 skasm: the script runner finds a toolbar button named with its key (live2 hm1224-ses-arcprofile s102)
- 8acecb713d skasm: a spline handle's tip levels 7.5 px above the Origin in the app too, not only without a view (live sp154r-handle-drag s38)
- 82cde8d594 skasm: Equal on an arc and a circle keeps the one further left, as with two circles (live cg573-place-curves s64)
- b34871bed8 skasm: a chain's square line ends plumb with a point or the Origin before level with one (live2 hm1224-perplevel, hm1224-perppoint)
- 06e4648f31 skasm: the take player plays a sketch's ok and cancel, and the next sketch after them
- 1392cdf91e skasm: Shift keeps a 3 point arc's third click off the half circle (live2 hm1224-dimown4 s139, 20 arcs)
- 061b9e7f44 skasm: a line's midpoint less than a pixel from a point's vertical or level is taken (live2 hm1224-ses-slotplate s180)
- a86ec465f7 skasm: a line's end dropped on a point brings its line there as it was, the point's own geometry unmoved (live2 hms1215-none-g-line_end s
- 1c59ba2773 skasm: Split cuts an arc by its middle too, where clicked (live2 arcmidsplit, hm1219-sktools2-split s152)
- 3a81cc1958 skasm: Equal and Horizontal on several lines keep each line's held start; Equal takes the shortest's length (live ev1214-sketch-three-lin
- Open beside 3a81cc1958: Parallel on three lines (live keeps the third, one take only: not fitted).

**2. Running (units on this server, logs in /root/tmp/skasm):**
- **skasm-p5** (script p5.sh; summary **/root/tmp/skasm/p5.log**, test output **/root/tmp/skasm/p5t.log**): it got the slot and was compiling at 21:46. It had waited for
  vibe2's one build slot ("cargo: waiting for one of 1 build slots" is p5t.log's last line; held by look-screens since 21:27).
  The slot has no order: whoever polls first gets it. It runs: full tests of app-core, sketch, scene, part-studio-ui
  (TESTS n, 0 is green), the player's binary (BUILD), all takes, `played / NEW / WORSE / END`; results all5.res.
  The new player goes on after a sketch's ok and cancel, so a take that "worsens" may only have gone further than before.
- **skasm-p6** (p6.sh; p6.log, p6b.log, p6t.log): waits for p5's BUILD line, then builds the app (vibe2 ~/tmp/skasm/app-73), runs
  noshape's ui_script tests, and plays about 40 takes in the app (list and results vibe2 ~/tmp/skasm/p6, p6.log): eight
  line2-midpoint-wake of the 23, crossway, perplevel, perppoint, sp154r, te150-split-arc, sktools2-split and the rest. Ends with END.
- **Worktree skasm-par** (/root/projects/noshape-wt/skasm-par, branch agent/skasm-midwake) is at 3a81cc1958 for both: don't edit
  or reset it while they run. If p5 fails: stop skasm-p6, fix in skasm-next, reset skasm-par to it, `bash clip.sh` (clippy,
  needs no build slot), start both again (systemd-run lines as in "How to run").
- Background watchers wait on p5's TESTS and END lines; they die at 2 h, the units don't.

**What comes next:** read p5, then NEW / WORSE: fix or drop a commit that makes a take worse. Read p6: the eight line takes and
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
