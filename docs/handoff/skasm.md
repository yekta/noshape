# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-25 01:21 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now

**The lead's orders in force (01:44, 12-25):** the stack first. On spark no slot job over 40 minutes, one at a time, behind the others.
ymini2 is free again: clippy and crate tests may run there; never queue the same run twice. **ymini is not free (qa times there).** If
spark stops answering, start nothing there and tell the lead. Queue the stack when its checks are green: fetch first, land.sh from
today's main (the land queue is held until about 02:10, it waits there). While runs go, take the next sketch takes that differ.

**1. The stack: agent/skasm-next = c0d750a46c, 19 commits on 69c7a51044, one fix each.** NOT landed; it merged cleanly with
fb6ed5490a. docs/TICKETS.md still names older hashes: put the landed ones there. The worktree skasm-next is now on the branch
agent/skasm-ell (the next batch, see 3): `git checkout agent/skasm-next` before landing.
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

**2. What runs where (scripts and logs in /root/tmp/skasm, units skasm-<name>):**
- **Crate tests: green.** sketch, scene, part-studio-ui on ymini2 at 00:04, 2,451 passed, none failed (s5.log).
- **Clippy: 0** (s8, ymini2, 01:50) on sketch, scene, part-studio-ui, noshape, for the stack and the batch up to 3b12004b2b.
- **s15 (ymini2, its own ticket): crate tests of agent/skasm-ell** (sketch, scene, part-studio-ui), then the app's ui_script tests.
  s15.log: TESTS 0, APPTESTS 0, END; still running at 01:59. In spark's place (s13 there is withdrawn, and s2's APPTESTS).
- **s14 (spark) took over from s2, which is stopped.** p6.lst's first job (since 00:59) ends once the takes then playing are done; its
  results are in p6.res. The takes not played yet follow as a new slot job, 40 minutes at most (none starts after 16), again and again
  until each has a line. **No DONE counts: s14.log's "TAKES p6.lst N match of M played, K NOT PLAYED" is full only when K is 0.** Then all
  takes with the player in jobs of 38 minutes: "PLAYED all7 N of 3022", "all7 played ... NEW ... WORSE" (all7.res), END.
- **p6 so far (01:49):** 26 of 40 played, 18 match, nothing that counts against the stack. The other 14 wait for the slot (p6.lst.r1) behind
  psui's two jobs. The eight that differ: perplevel t1 s34, ses-editlate t2 s38, ses-arcprofile t1 s102: only when a message or tooltip
  shows (arcprofile t2 passes s102). perppoint t1 s323: see 6. rare-snap t2 s127, rare-level t2 s73, ses-editlate t1 s97, ses-arcprofile t2
  s151: the next batch's (see 3). `ov.py DIR TAKE STEP` prints live against ours at a step (p6o/ holds four of these app runs).
- **Look first in all7: sk28-trim-drag-through-undo s24.** In all5 (the stack) our line isn't drawn at all; all1 to all4 drew it with
  VERTICAL for live's PERPENDICULAR. Load, or one of the stack's commits: replay it alone if it's still so.
- **s6 (spark, after s14): the baseline.** The same player on the code before the stack (agent/skasm-basep), over every take that differs in
  all7 or first7: base7.res. **Only a take worse there than here counts against the stack**: compare by take, first step and field.
- **s12 (spark, after s6): 100 short takes the player sees differ, in app-74** (p8.lst, p8.res): what differs there too is real.
- **s17 (ymini2, after s16; replaces s3): the debug run** for the crowded corner (dbg.py patches skasm-next and s17 takes it back;
  s17.log, SNAPDBG lines): don't touch skasm-next until its END. Only the block's corner (40, 30) beside a line's midpoint is off, by 2 px.
- App takes on spark run 5 apps at once (bis2.sh, DECISIONS 02:16); one that times out or differs only at a timed step again with 3
  (`bis2.sh LIST 3`).
- s14, s6 and s12 use the worktree skasm-par, s6 switches its branch: don't touch it until s12's END. The jobs: rounds.inc
  (takes, plays), bis2.sh and pl2.sh on spark: use these for every list from now on.
- **The first 188 takes (first7.res): 172 match, 11 marked worse, none shown to be the stack's.** tc583, tc586, rim592-mirror, parx s161
  draw a second sketch over the first and take the first one's geometry: that needs the GPU's picks, which the player hasn't
  (NOSHAPE_TAKES_GRAPHICS would), so only the app counts there. sketch-trim-drag and sketch-undo-trim: replay each alone.
- Scans over a player run (from anywhere): drags.py DIR and clicks.py DIR list every drag / click that starts equal and ends different, not
  only a take's first difference; cs.py DIR TAKE STEP.. shows the clicks with what lies near; mv.py DIR TAKE A B what moves.

**What comes next:** read s14.log, s6.log, s15.log, s16.log. If nothing is worse than the baseline: check out agent/skasm-next,
rebase on origin/main, `git diff --stat origin/main...HEAD`, land.sh in a unit; then the tickets with the landed hashes. If a commit makes
a take worse, take that one commit out or fix it.

**3. Next batch, on agent/skasm-ell (on top of the stack, not in it), tests not run yet:**
- 71411896d2 ellipse clicks (live2 hm1224-ellclick): the 2nd and 3rd click take a point or a line's end, never a line or its middle.
- a337a87fb4 a tilted rectangle's dragged corner keeps the sides' directions and the corner across (dt157-aligned-rect-drag-c, -free).
- 4c57cc95b0 the take player opens each take with its own Show constraints (four cd458 / cd463 fillet drags differed by that alone).
- 2690429a28 a side of a level slot drags the slot across itself only (hm1224-ses-slotplate2 s205).
- 3070280dd5 a circle or arc sized through another curve moves by its rim (slotplate2 s215, s235).
- 3b12004b2b the test an_angled_lines_end_stops_nearest_the_pointer (feel-hook s272, two takes: live stops at the
  foot, 46.61 mm along; ours 48.75). If it passes, the cause is in the rest of that sketch, not in the angle.
- 54f982f93f a trimmed mirrored line hands its end's Symmetric to the point on it (ses-arcprofile s151, both takes)
- c9ee67d9cf a conic's ends level with each other only are not Horizontal (rare-drag s52, rare-level s73)
- 129b78e6a6 a line and an edge-on plane read "Perp line and plane angle" in a sketch (ses-editlate s97, both takes)
- (02:03 to 02:15, tests not run yet:)
- 878f55acdb a direction held from the way there never beats a curve under a line's end (live2 hm1219-hooksnap s460)
- 8ea4e09d4c the slot drag's test sizes its slot, as the recording's (2690429a28)
- 0191c1eb1e a dimensioned angle's free end stops nearest the pointer on its line (live2 hm1223-feel-hook s272)
- fb285959b7 a circle centred plumb over a line's end is tangent there, not on the end (live2 hm1224-rimend)
- dcc50ec282 a point on a rim as near to two of its chords goes by the first round it (live ev1213-sketch-circle-centre-4-off, -2p2-right-2-up)
- f3ec3273ca an end dropped on a rim lands where a click there does (live ev1213-sketch-drag-line-end-1p5-outside-circle-rim)
- 5ad8073619 what a drag holds stays put, not 1 % along (live2 hm1223-feel-bracket s217)
- a5a9b3bd4f a dimension's value covers a curve up to 14 px below its middle (live2 hm1224-dimown4 s487)
- f6e576f1d9 a level line with an end on a slanted one goes all the way with the pointer (live2 hm1221-userflow4 s331)
- s15 (02:05, ymini2, batch up to 3b12004b2b): crate tests green but the two new tests a_level_slots_side_... (its test lacked the slot's
  width, fixed) and an_angled_lines_end_... (fixed by angled_line_foot); its app tests run after. **s16 (ymini2, after s15)** runs the
  crate tests and clippy of whatever agent/skasm-ell is then: s16.log TREE, TESTS, CLIPPY, END. If the still-weight commit (100 to 1e4)
  breaks other drags, take that one commit out.
- Clippy (s8) of the stack and the batch up to 3b12004b2b: 0, at 01:50.

**4. qa's three tickets:**
- CONSTRAINTS: sp154r s38 matches in the app now. vperp2 s429 should be fixed by b1089b6834 (in the app list). ptcircref2 s185: open.
- SESSIONS: arcprofile s102 (08099d41e4) and editlate s97 (89a7114a5c) should be fixed (in the app list). editlate2 s164 is no target: live's
  own sketch stops responding there (a new line and a drag do nothing).
- ELLIPSE: rare-snap s127 is fixed by 71411896d2, rare-level s73 by c9ee67d9cf (both differed in the app without them). rare-drag s31: open.

**5. live2's answers and what I asked (relay, 01:15):**
- LEVEL-ACROSS-LOW, first take: after a hover HORIZONTAL in all seven cells, by a jump PERPENDICULAR from 15 mm above the end on. It
  contradicts hm1224-crossway t1 and t2 (after a hover, PERPENDICULAR). The level line is 12 mm to each side against 10: I asked
  for both widths. 90762c0fec stays, it matches crossway; look again with the answer.
- LINE-UP-FROM-RIM, first take: from a rim's rightmost point straight up is TANGENT, never VERTICAL (ours). Code it with t2.
- FILLET-GAP (nothing made, both stay picked) agrees with 19b301f4c2; DIM-EDGE-ON-PLANE with 89a7114a5c. dimreach is settled:
  the curve lights up to 7 px, the value from 7.5 px on. RIM-AT-LINE-END is being recorded.
- Read and left: ta1218-vert-f26, sn152-on-line (0.36 mm in a turned view), te150g-p2, sketch-mirror-box-select.

**6. Still open:**
- perppoint s323, s403, s483: asked live2 (SQUARE-OR-PLUMB, 01:37): the place further right on the screen, or which side the view is
  from. ev1213-sketch-circle-rim-on-line-endpoint s17: asked (RIM-ON-LINE-END). sp154-equal-arcs s45 (live r 14.003, ours 14.616) and
  sp188-horizontal-ends s35: one take each, no solver step I tried gives live's numbers: listed, not fitted.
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
- Looked into 02:03 to 02:15, not targets: the ellipse rim drags (el466-*, rare-drag s31, pg164-ell-drag-rim): live adds each pointer
  step to the nearest point of the ellipse, so it overshoots by the replay's step size; with fine moves it ends where ours does.
  sktools2-point s153 and a pointer exactly on a circle's 0 deg quadrant (ev1213-sketch-circle-centre-on-other-circle-rim,
  -drag-line-end-onto-circle-rim): live's seam there. hm1217-ellarc-below: the recording's points are wrong (settled 12-17).
  hms1215-none-f s124: another sketch's circle (the app). all5.res was a loaded run: of its 82 takes worse than before, first7
  has all but about ten matching; take the list from all7.res. A geometry difference's first number is not the real one:
  geo.py RES DIR lists what really differs, gd.py DIR TAKE STEP shows before / live / ours.
- Not targets: sketch-offset-circle-inward s10 (two newer takes place the default), hm1224-rare-drag s31, s35, s39 (live's scale 1.5009, 1.5563, 1.5613, through the pointer 1.4541, 1.5547, 1.5558; overshoot depends on
  live's moves), dimown-radius and -diameter (live's dialog lay over those clicks), rim590-touch-*, om400-circle-on-line and
  bk471-* (read a step late), unwake2-chain2 / -chain3 (one setup), sktools-fillet s292 (a line and arc already filleted, picked
  again: live lays a second identical arc on the first, ours refuses), feel-flange s190 and sf468-fillet-then-dims* s44 (Front seen
  edge-on picked by Dimension: the player has no plane picks, the app shows). DIMFIL matches to 0.0001 mm: done.
- The rest by cause: /root/skasm-scratch/takes-by-cause.txt. A difference of the player's counts only once the app shows it.

**5. Waiting for live2** (relay file /root/lead-scratch/relay/live2-c153-0750.md): ELLIPSE-CLICKS, LEVEL-ACROSS-LOW, FILLET-GAP,
DIM-EDGE-ON-PLANE. The third takes are in (21:06): chainarc = t1 (from s174 t1 = t2), rare-drag s126 = t2, ibjoin-3 = t2,
feel-flange = t2, patseed-d and -d3 = t1.

**6. After that:** tell qa and psui through the relay that the player is on main, with the landed shas; psui may ask how to
play edgemid* (the player picks no part edges: the app). Tickets to add or close once replayed: POINT-TOOL-LINGER,
LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433.

**7. Clean up after use:** agent/skasm-basep and spark playb, base7, app-74, bis; vibe2 ~/tmp/skasm (playe, play3, play4, play5, epp-*, nt, nt-out, va-out, va-g, all1 to all5,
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
