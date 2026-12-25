# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-25 07:35 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now

**The lead's orders in force (06:45, 12-25):** the stack of 19 on main by about 11:00, for the 17:00 release; the batch after it; b3 after that as its
own stack. Both Macs are open (ymini before ymini2, one ticket at a time each). On spark no slot job over 40 minutes, 5 apps side by side
(DECISIONS 02:16); no app takes that only repeat the player.

**1. The stack: agent/skasm-next = c0714d56, 19 commits. QUEUED 07:23** (worktree skasm-par). Once landed, put the landed hashes into
docs/TICKETS.md. The player over 3,022 takes: 2,767 match, none worse because of the stack. 88 had matched in an earlier run: played one by one
each with its own settings folder (pl1.sh), 76 of them match (the stack's player keeps the sketch options of the take before; the batch's doesn't),
9 differ in steps no earlier run reached, 2 are Cmd+Shift+Z (Redo on a Mac, not with Ctrl on Linux, as Onshape), sketch-trim-drag varies.
- a18ba7f62b skasm: before a line's first click a line's end the pointer lights in passing wakes (live2 ev1215-sketch-line2-midpoint-wake)
- f9b9cc9a0d skasm: a level line drawn across one drawn downward is Perpendicular either way, and above the middle of one ending level with the Origin (live2 hm1224-crossway)
- 18abfba1ea skasm: a centre point arc's end clicked near the Origin or a point off its circle takes neither (live ac476-arc-end-origin-1..3, cparc-end-1121)
- bfa38fe90b skasm: Enter with a line and then a corner picked for Sketch fillet rounds the corner (live2 hm1221-skfillet-boxclick s308)
- 400fbfd190 skasm: Sketch fillet of two lines never lengthens them: when the arc would miss one, both stay picked and Enter makes nothing (live2 hm1219-sktools-fillet s240)
- a6cf855ed1 skasm: a level or plumb line's end takes a curve ahead within a point's reach only, not 8.2 px off (live2 hm1218-vperp2 s429)
- 5dbf75e88a skasm: an ellipse goes through its third click; one clicked beyond the major axis' end is refused with live's words (live2 hm1224-rare-snap s127, rare-level s55)
- edfd437f14 skasm: with a line square to it picked, a plane seen edge on is the Dimension tool's second pick (live2 hm1224-ses-editlate s97)
- ed9b2688ae skasm: the script runner finds a toolbar button named with its key (live2 hm1224-ses-arcprofile s102)
- 7815c92cec skasm: a spline handle's tip levels 7.5 px above the Origin in the app too, not only without a view (live sp154r-handle-drag s38)
- d20a8dd646 skasm: Equal on an arc and a circle keeps the one further left, as with two circles (live cg573-place-curves s64)
- 2cb5163e93 skasm: a chain's square line ends plumb with a point or the Origin before level with one (live2 hm1224-perplevel, hm1224-perppoint)
- 4e9d4e2ff3 skasm: the take player plays a sketch's ok and cancel, and the next sketch after them
- f40b306497 skasm: Shift keeps a 3 point arc's third click off the half circle (live2 hm1224-dimown4 s139, 20 arcs)
- f2fb8e0582 skasm: a line's midpoint less than 0.4 px from a point's vertical or level is taken (live2 hm1224-ses-slotplate s180)
- 14ba9f90ba skasm: a line's end dropped on a point brings its line there as it was, the point's own geometry unmoved (live2 hms1215-none-g-line_end s65)
- bb8f9f2bf4 skasm: Split cuts an arc by its middle too, where clicked (live2 arcmidsplit, hm1219-sktools2-split s152)
- 9dc17b610b skasm: Equal and Horizontal on several lines keep each line's held start; Equal takes the shortest's length (live ev1214-sketch-three-lines-selected-toolbar-equal, -horizontal)
- c0714d569f skasm: under Trim a selected construction curve stays selected as the pointer crosses it, so a click on it only unselects it (live cq173-trim-construction s46-47)

**2. Batch: agent/skasm-ell = be460596, 24 commits on the stack. QUEUED 07:35** (worktree skasm-next). s22 (ymini2) builds agent/skasm-p-ell (the
old aa379434df plus the Mac's redo) and plays 3,049 takes (all8): s22.log at END lists NEW and WORSE than all7. A worse take: fix forward or take
that commit out.
- f16f930f11 psui: the move triad's value box has the keyboard while an arrow or ring is held, an arrow dragged again counts on, an empty click after keeps the selection, rings show no minus, a picked part's triad lies on its axes (live hm1224-asm-triaddrag, -triad2)
- d6071857db psui: an empty click in an assembly keeps a selected mate connector (live hm1224-asm-ctrlbox2, two takes alike)
- e66bdffd39 psui: Escape while a select box is held in an assembly takes the box away, the release selects nothing (live hm1224-asm-box3 s143-146)
- 8cc1f951c8 psui: a click on the triad leaves its value box, and one left with Esc doesn't take the keyboard back (live hm1224-asm-triaddrag s20, -triad2 s32-s39)
- ccb18bec37 psui: a click on the triad leaves the keyboard in its value box (live hm1224-asm-triaddrag s20, two takes); replays of triad3, triad5 press the arrow where the moved part has it
- 62065d9ac3 core: handoff (the wide chamfer's half is queued, core-leftpick and the wide round in their whole check)
- e7e1591b4e core: a chamfer too wide for its faces says so sooner
- 163ee0c9dd skasm: before a line's first click a line's end the pointer lights in passing wakes (live2 ev1215-sketch-line2-midpoint-wake)
- 4b269dae34 skasm: a level line drawn across one drawn downward is Perpendicular either way, and above the middle of one ending level with the Origin (live2 hm1224-crossway)
- 326dc3439a skasm: a centre point arc's end clicked near the Origin or a point off its circle takes neither (live ac476-arc-end-origin-1..3, cparc-end-1121)
- a8e2af2dbd skasm: Enter with a line and then a corner picked for Sketch fillet rounds the corner (live2 hm1221-skfillet-boxclick s308)
- f6a257ad7c skasm: Sketch fillet of two lines never lengthens them: when the arc would miss one, both stay picked and Enter makes nothing (live2 hm1219-sktools-fillet s240)
- cbee8d88fd skasm: a level or plumb line's end takes a curve ahead within a point's reach only, not 8.2 px off (live2 hm1218-vperp2 s429)
- b4efbf4003 skasm: an ellipse goes through its third click; one clicked beyond the major axis' end is refused with live's words (live2 hm1224-rare-snap s127, rare-level s55)
- 4ce3d46ac7 skasm: with a line square to it picked, a plane seen edge on is the Dimension tool's second pick (live2 hm1224-ses-editlate s97)
- e51e71b7fa skasm: the script runner finds a toolbar button named with its key (live2 hm1224-ses-arcprofile s102)
- 40fe9273ab skasm: a spline handle's tip levels 7.5 px above the Origin in the app too, not only without a view (live sp154r-handle-drag s38)
- 4ec14e6a5d skasm: Equal on an arc and a circle keeps the one further left, as with two circles (live cg573-place-curves s64)
- 72d8fb4702 skasm: a chain's square line ends plumb with a point or the Origin before level with one (live2 hm1224-perplevel, hm1224-perppoint)
- 1cb4a2f166 skasm: the take player plays a sketch's ok and cancel, and the next sketch after them
- a07f088702 skasm: Shift keeps a 3 point arc's third click off the half circle (live2 hm1224-dimown4 s139, 20 arcs)
- 06223eed1d skasm: a line's midpoint less than 0.4 px from a point's vertical or level is taken (live2 hm1224-ses-slotplate s180)
- 6be3d24607 skasm: a line's end dropped on a point brings its line there as it was, the point's own geometry unmoved (live2 hms1215-none-g-line_end s65)
- 718810c597 skasm: Split cuts an arc by its middle too, where clicked (live2 arcmidsplit, hm1219-sktools2-split s152)
- fe040752de skasm: Equal and Horizontal on several lines keep each line's held start; Equal takes the shortest's length (live ev1214-sketch-three-lines-selected-toolbar-equal, -horizontal)
- 2fdf851d74 skasm: under Trim a selected construction curve stays selected as the pointer crosses it, so a click on it only unselects it (live cq173-trim-construction s46-47)
- b3bcb0b30f skasm: the ellipse's radii take a point or a line's end, not a line or its middle; an elliptical arc goes through its start (live2 hm1224-ellclick)
- 60e5c4755d skasm: a tilted rectangle's dragged corner keeps the sides' directions and the corner across (live dt157-aligned-rect-drag-c s28, -free s28)
- 8488bba9c5 skasm: the take player opens each take with its own Show constraints and unticks a ticked box
- edf8396cdf skasm: a side of a slot round a level or plumb line drags the slot across itself only (live2 hm1224-ses-slotplate2 s205, two takes)
- ac7ae31740 skasm: a circle or arc sized through another curve (equal, patterned, a slot's other cap) moves by its rim (live2 hm1224-ses-slotplate2 s215, s235, two takes)
- ac922d4131 skasm: a test for an angled line's end dragged off its direction (live2 hm1223-feel-hook s272)
- c364b082d9 skasm: a trimmed mirrored line hands its end's Symmetric to the point on it (live2 hm1224-ses-arcprofile)
- 0542fc13e2 skasm: a conic's ends level with each other only are not Horizontal (live2 hm1224-rare-drag, hm1224-rare-level)
- 3d2b9da0bf skasm: a line and an edge-on plane read "Perp line and plane angle" in a sketch (live2 hm1224-ses-editlate)
- 4442acfb63 skasm: a direction held from the way there never beats a curve under a line's end (live2 hm1219-hooksnap s460)
- 383da9ddc5 skasm: the slot drag's test sizes its slot, as the recording's (2690429a28)
- 8096215073 skasm: a dimensioned angle's free end stops nearest the pointer on its line (live2 hm1223-feel-hook s272)
- 87eb1d00e3 skasm: a circle centred plumb over a line's end is tangent there, not on the end (live2 hm1224-rimend)
- 07e97bef17 skasm: a point on a rim as near to two of its chords goes by the first round it (live ev1213-sketch-circle-centre-4-off, -2p2-right-2-up)
- 59447b69fb skasm: an end dropped on a rim lands where a click there does (live ev1213-sketch-drag-line-end-1p5-outside-circle-rim)
- 37d6468431 skasm: what a drag holds stays put, not 1 % along (live2 hm1223-feel-bracket s217)
- 8d3f63ec90 skasm: a dimension's value covers a curve up to 14 px below its middle (live2 hm1224-dimown4 s487)
- cd6cf74ff4 skasm: a level line with an end on a slanted one goes all the way with the pointer (live2 hm1221-userflow4 s331)
- 5a5e1db9ba skasm: two sketch tests at the scale and centre live recorded (a rim dropped 6 px off, a circle 1 px beside plumb over a line's end)
- b064b22941 skasm: a line from a model corner undone or escaped leaves no hidden point there, which snapped 8 px off instead of a line's midpoint
- 871d069547 skasm: a drag's still parameters weigh 1000, so that a side can still close to a point
- f5232235ed skasm: with Show constraints on, no icons at the Origin for points level or plumb with it, so they no longer take a click on a line there
- 33009aeb28 skasm: a chain's line level with a hovered Point ends square or plumb, whichever place is further right on the screen, where the two lie 1 px apart (live2 hm1225-sqplumb, hm1224-perppoint)
- be4605962e skasm: a line started on a circle's or arc's rim takes its tangent there, before level and upright (live2 hm1224-rimup)

**3. New batch: agent/skasm-b3 on be460596** (worktree skasm-par), lands as its own stack after the player, its crate tests (sketch, scene,
part-studio-ui) and clippy:
- 172c5d16a7 skasm: the take player redoes with Ctrl+Y on a Mac too
- c764ad2060 skasm: a second line over the first's points takes the VERTICAL only when the first already has a constraint (live sn187-intersection s23, 74 lines compared)
- 49cd3c5cce skasm: a circle's radius clicked where two circles of another sketch touch is tangent to the one not round its centre (live tc586 s31, s53)
- Not committed yet: a spline's chord takes no Tangent, Perpendicular or Parallel from a curve (ev1214-sketch-chamfer-tool-hover-arc-spline-circle
  s24: ours moved the arc); a second line under the first takes the VERTICAL only when the pointer jumped there (JUMP_PX). In all recordings a
  jump gives it (21 of 24 second lines, 29 of 31 later ones), a pointer that walked or rested there first never does (0 of 23). A replay's rested jump
  and a plain one look the same to the editor, so later lines stay without one (showcons s24: open, no user can do it).
- 78 open takes with b3 (n1.res): 22 match. Not targets: cc184-parallel-line-ellipse s28 (the player glides over the quadrant live jumps past),
  skdim18 s13, sk35-coincident-points-ba s16 and sk28-fillet-four-corners s24 (live missed the quick second click or Enter), mistake-sketch-mirror-no-line*
  (live picks a plane seen edge on; the app shows), centreother s77 (another sketch's centre; the app). Open: tc586 s77 (one COINCIDENT too many),
  sketch-mirror-box-select s16 (a circle tangent to a line's extension, 1.9 px), te150g-p2 s21, ta1218-vert-f26 (one cell of 40).

**4. qa's three tickets:**
- CONSTRAINTS: sp154r s38 matches in the app now. vperp2 s429 should be fixed by b1089b6834 (in the app list). ptcircref2 s185: open.
- SESSIONS: arcprofile s102 (08099d41e4) and editlate s97 (89a7114a5c) should be fixed (in the app list). editlate2 s164 is no target: live's
  own sketch stops responding there (a new line and a drag do nothing).
- ELLIPSE: rare-snap s127 is fixed by 71411896d2, rare-level s73 by c9ee67d9cf (both differed in the app without them). rare-drag s31: open.

- **Asked 06:1x: PARALLEL-N-LINES** (which of three lines stays; one take can't tell).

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
- SKETCH-SNAP-PRIORITY-CROWDED (P1), eight states, t1 = t2: s2505 and s2523 found (6e795f8ec4, a hidden point left by undo). Play the take
  again with the batch's player (starts.json beside the takes) and see which of s1822, s1914, s2335, s2683, s3045, s3783 are left.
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
