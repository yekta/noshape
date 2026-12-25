# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-25 08:37 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now

**The lead's orders in force (06:45, 12-25):** the stack of 19 on main by about 11:00, for the 17:00 release; the batch after it; b3 after that as its
own stack. Both Macs are open (ymini before ymini2, one ticket at a time each). On spark no slot job over 40 minutes, 5 apps side by side
(DECISIONS 02:16); no app takes that only repeat the player.

**1. The stack of 19 LANDED 07:57 (d008838589, 18 before it).** Once the batch is on main too: docs/TICKETS.md (landed hashes, ticks), and the
relay to qa and psui that the player is on main.

**2. Batch of 24: FAILED in the queue twice over; the fix is in test and queues itself (unit skasm-s37, s37.log).** Worktree skasm-next, branch
agent/skasm-ell = 139b32fdff: the 24 rebased on main (the landed stack's old copies gone) and one more commit. Not in the lead's 17:00 train unless on main by about 11:00.
- Failure 1, ops parity::lives_ellipse_mirror_and_handle_constraints_translate (3.03 mm, MINOR_DIAMETER). Cause: the batch's first commit (2dd1217ebf, an
  elliptical arc goes through its start). The translator (crates/ops/src/parity.rs, "third") clicked the start at b across the major axis, which gave the minor
  radius under the old rule only. NOT the drag weight (d2090df13b): that try was wrong and is dropped.
- Fix 139b32fdff: sketch_draw takes `minor_radius` for an elliptical_arc (SketchEditor::arc_minor), the translator passes live's b; test
  an_elliptical_arc_goes_through_its_start_or_takes_its_minor_radius in e2e.rs. NOT PROVEN yet when this was written.
- Failure 2, a rebase conflict in crates/scene/src/sketch_mode.rs at 08:28 with a change being checked (look-screens 7c55fa48, bool-races 6139acf9).
- s37 does: AGENT_API.md made on vibe2 and copied back, all ops tests, TESTED; waits until those two have landed or failed; rebases on main; land.sh; END.
  "END rebase conflict, by hand": rebase agent/skasm-ell on origin/main by hand, land.sh from skasm-next. "END ops failed": read s37ops.txt. If it can't be
  fixed by about 10:15, take 2dd1217ebf and 139b32fdff out and queue the rest. Solver (353) and scene (692) tests passed on the batch without 139b32fdff.
- The batch's player over all takes hasn't run yet (s22 played 27 only, stopped): it is part of s36 below (all9).
The 24 commits: `git log origin/main..agent/skasm-ell`.

**3. New batch b3: agent/skasm-b3 = f96d77e9f4, three commits on 139b32fdff** (worktree skasm-par), its own stack after the batch:
- b658943e8a the player redoes with Ctrl+Y on a Mac; 9ccd84f0ce a second line takes the VERTICAL only when the first already has a constraint (sn187 s23);
  f96d77e9f4 a circle's radius where two circles of another sketch touch (tc586 s31, s53).
- Taken out: 163b5e4d93 (no VERTICAL for a line walked to, JUMP_PX): its first full check (s31: UI 1,425 passed, clippy 0) failed the scene test
  a_line_drawn_the_same_way_over_the_last_ones_points_takes_one_vertical and made about 23 takes worse.
- 38 takes worse than all7 in that run (w38.lst, 2,845 of 3,049 match): the others are 12 ev1214-sketch-trim-* (ours trims at the click, live and all7 a step
  later), sketch-dim(ension)-escape s9, ev1211-tile-over-* s36. Batch, b3 or the player's timing: s36 tells.
- **s36 (ymini2, one ticket, s36.log):** w38 one by one with the batch's player (wa) and old b3's (wb), all takes with the batch's (all9); FIRSTREAD; then new
  b3's solver, scene, UI tests, clippy, player (b3p); END. It ran on b3 before the last rebase (with the dropped weight try under it). Compare with
  `python3 cmpres.py all7.res all9.res`. Worse because of a batch commit: fix forward or take it out. b3 green and nothing worse: rebase, land.sh from skasm-par.
- Spline's chord with a Tangent: wait for live2's hm1225-spline-chord (two takes).

**3b. Next batch b4 (no branch yet), from:** b4a.py (a centre point arc's end takes no curve of another sketch, tc586 s77, with a test; not run);
- hm1218-snapprio t1/t2: 799 of 807, s1822 fixed; left s1914, s2335, s2543, s2683, s3045, s3783, s3843, s3851 (what each does: /root/tmp/skasm/snapprio-notes.md);
- the 880 takes that start from a document, all played now (ns.res; `df.py ns 3 TAKE` shows the differences): 820 match. Real ones first: sk544-coincident-presel-order
  s36 (live moves line B whole, ours its end), sk544-/sk546- horizontal points s35, hm1217-escsel-sk s78, hm1217-dragst-sk, sk550-trim-*, sk547-line-tool-hover-line
  s15. The player picks no model edges or faces: feel-on-edges, tilefast, us566, of468, ev1213-face, dov357 count in the app only.
- 78 open takes with b3 (n1.res): 22 match. Not targets: cc184-parallel-line-ellipse s28 (the player glides over the quadrant live jumps past),
  skdim18 s13, sk35-coincident-points-ba s16 and sk28-fillet-four-corners s24 (live missed the quick second click or Enter), mistake-sketch-mirror-no-line*
  (live picks a plane seen edge on; the app shows), centreother s77 (another sketch's centre; the app). Open: tc586 s77 (b4a.py),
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
