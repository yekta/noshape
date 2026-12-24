# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 21:30 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now (12-24 21:30 UTC)

**The lead's order (21:08):** 1) the line-waking stack: the player over all 3,002 takes, five of the 23 in the app (short
ticket on vibe2), tests; land after the lead has named the 05:00 candidate (around midnight). 2) qa's three sketch tickets.
3) b095b83b9a (answered: ef3ed406f6). 4) the rest of the 144, biggest cause first. **spark is away: start and retry nothing
there until the lead says so, also when it answers again.** vibe2's slot is short: only what must be seen in the app.
p17v-ac, pr-00 and pq-01 are out of the queue (units skasm-a72, -pq, -pq3, -v18 stopped); the Macs stay with the release.

**1. The stack: agent/skasm-next (worktree skasm-next), 18 commits on 69c7a51044, one fix each.** Clippy on scene,
part-studio-ui and noshape is clean up to 684f2f81f8; no test has run yet on the last fourteen.
- 4ff6d9cb28 line's end wakes in passing; 90762c0fec crossway; 1bfa51b933 centre point arc's end; 6988186223 and 5a624db1d7
  Sketch fillet; f935f88e1e level line's end; 2a7b28cd26 ellipse's third click; eb446d57d9 Dimension takes a plane edge on;
  fff48cd6bf script runner "Construction (Q)"; ef3ed406f6 spline tip's level with a view; 984f8f5c78 Equal, arc and circle
- e2701aa6b8 a chain's square line ends plumb (point or Origin) before level with one (hm1224-perplevel, -perppoint)
- 1e029dfe23 the take player plays a sketch's ok and cancel, and the next sketch after them
- 981aaea1d7 Shift keeps a 3 point arc's third click off the half circle (hm1224-dimown4, 20 arcs)
- "a line's midpoint less than a pixel from a point's vertical" (hm1224-ses-slotplate s180; the limit was 0.1 px, now 0.9)
- e85ba368bd a line's end dropped on a point leaves that point's geometry (hms1215-none-g-line_end, four takes)
- 684f2f81f8 Split cuts an arc by its middle too (live2 arcmidsplit; in te150-split-arc an icon covered it: replay in the app)
- db6ecdfe0a Equal / Horizontal on several lines keep held starts (three-lines-selected-*; NOT in the running p5, no clippy yet).
  -parallel stays open: live keeps the third line, one take only, not fitted.

**2. Running (units, logs in /root/tmp/skasm):**
- **skasm-p5** (p5.log, p5t.log) got the build slot at 21:27 with everything up to 684f2f81f8: full tests of app-core, sketch,
  scene, part-studio-ui, then all takes; ends with `played / NEW / WORSE / END`, results all5.res. The new player plays on
  after ok and cancel, so a take that "worsens" may only have gone further: compare the step with the old one's last.
- **skasm-p6** (p6.log, p6b.log): then the app (vibe2 ~/tmp/skasm/app-73) and about 38 takes in it. Add te150-split-arc.
- Don't edit skasm-par while p5 or p6 runs. After them: reset it to agent/skasm-next, clippy with `bash /root/tmp/skasm/clip.sh`
  (needs no build slot), then the full tests again for db6ecdfe0a, crate noshape included (ui_script.rs).
- vibe2's build slot isn't first come, first served; a waiting run loses nothing by a restart.

**3. qa's tickets are written (docs/TICKETS.md, 88a36f478c):** CONSTRAINTS, ELLIPSE and SESSIONS with their causes,
SPLINE-TIP-LEVEL reopened, SPLIT-ARC-MIDDLE new, the crowded snaps at 799 of 807. Tick them off once seen in the app.

**4. Still open:**
- SKETCH-SNAP-PRIORITY-CROWDED (P1), eight states, t1 = t2: play with starts.json beside the takes, read with clus.py / cells2.py
  (vibe2 ~/tmp/skasm, results sn-out). Best lead: s2507, s2525 (close zoom, 0.0889 mm/px): ours takes the block's corner over a
  line's midpoint from 8.6 px, live from under 7.5; at 0.1778 mm/px both agree. `plane_vertex_snap` limits it to 7.5, so the
  corner comes from somewhere else (sketch.rs `unhovered_snap`'s `hovered`?): needs a debug build.
- cc192-symmetric-arcs s58, cn163-sym-lines s54: the first pick, exactly on the curve's middle, selects nothing in the player;
  p6 shows whether the app does it.
- hm1219-hooksnap s460 (ours PERPENDICULAR, live on the curve 4.8 px off): see whether f935f88e1e changes it.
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
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
