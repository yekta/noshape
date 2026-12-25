# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-25 12:09 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now

**The lead's orders in force (12:1x, 12-25):** queue b4 once its two runs are green, then the differing takes by cause, the cause with the most first. b3 and b4
go into the release after v0.4.114 (17:00), no deadline. On spark no slot job over 40 minutes, 5 apps side by side. At most 40 lines per command, waits
in the background with the turn ended, handoff at 180k (measured: 229k at 12:1x, so stop earlier).

**0. DONE: the undo regression.** On main 12:07: 6074498b53 (fix), 407fdeba74 (tests). It is in v0.4.114's candidate; qa replayed five undo-redo takes in the app, 5 of 5,
238 of 238 states (both tile-over-*-line-tool takes, redo at s39 included). The revert isn't needed (branch deleted).

**1. LANDED: the stack of 19 (07:57, d008838589) and the batch of 25 (10:27, 4d28c912f7 to 6af0befe74).** qa and psui are told. To do: docs/TICKETS.md
(landed hashes, ticks: CONSTRAINTS, ELLIPSE, SESSIONS). The batch over all 3,049 takes (all9.res): 2,861 match, 188 differ.

**2. b3 = 4319bf41, in the land queue since 11:50** (agent/skasm-b3, worktree skasm-par), four commits: Ctrl+Y in the player on a Mac; a second line's VERTICAL
(sn187 s23); a circle's radius where two circles of another sketch touch (tc586 s31, s53: only the app shows it); `config_files` in 15 takes. Tests and clippy green;
over all takes (b3p) two better, none worse but sketch-trim-drag (wall time). Once it's on main: tell the lead; worktree skasm-par and its host copies can go.

**3. b4 = 28eea0ec14** (agent/skasm-b4, worktree skasm-next, on the undo fix and b3), four commits of its own, not queued:
- 644e4e1e56 a centre point arc's end takes no curve of another sketch (tc586 s77); e63d6a8f71 Horizontal/Vertical/Coincident between two bare lines' ends takes the
  second line along (sk544, sk546); f586384489 a Spline's (and Bezier's) point takes no tangent, parallel or square (ev1214-sketch-chamfer/-fillet-tool-hover-arc-
  spline-circle s24); 28eea0ec14 a pattern's dragged copy or centre keeps the grab's offset and goes in 0.1 mm steps, the centre within 7 px of the Origin's
  level goes on it with a HORIZONTAL (hm1219-patseed-b, -d, -d1, -d2, -d3; plumb with the Origin is by symmetry, no take shows it).
- Solver and scene tests (vibe2, 12:06): all ok but the spline's new test, whose own mistake (it switched the tool off) is mended; the 28 spline tests ok since (12:08).
- **skasm-s52 (ymini, last of six tickets at 12:0x; s52.log):** the whole UI suite, then the player over all 3,049 takes -> /root/tmp/skasm/b4p. Its tree has b4 without
  the test's correction. Then: `cmpdir.py b3p b4p x.lst` (which outputs changed), cmp1.py on those only. Expected: patseed (14 takes), the two spline
  takes and the two tile-over undo takes match; sk544/sk546 better; nothing worse. Still to run: clippy (land.sh's precheck does it).
- Green: rebase on main (b3's commits and the undo fix drop out), check `git diff --stat origin/main...HEAD`, land.sh in a unit.
- s41 is done (159 takes with Show constraints on): no further take is explained by icons, nothing to add. Two matches were b3's, two are Cmd+Shift+Z on a Mac.

**4. Next, in this order (190 takes differ, minus b3's and b4's):**
- **DRAG-HOLD-CLICK (P1), live2's first take (relay 12:05):** the click after a line's end was dragged ACTS in 16 of 17 cells (ours swallows it after EVERY geometry
  drag: `self.after_box = Some(BoxClick::Any)`, sketch_mode.rs ~8560). The box rule doesn't carry over. Short pulls (15 to 43 px) held about 1.5 s swallowed
  it in older takes; hm1225-draghold t2 and draghold2 test that. live2: leave the code until then.
- **By cause, not judged yet (setups; first lasting difference), from all9 without b3's and b4's:**
  - Offset, 6: sk28-offset-box-ui s25 (Enter doesn't commit in ours), ev1214-sketch-offset-circle-click-inside-jump-js s22 (no OFFSET), om190-offset-ellipse s32,
    om204-offset-conic s35 (one dimension missing in ours), sketch-offset-too-large-inward s12, ev1214-probe-sketch-offset-how s59 (the tool). **Start here.**
  - 3 point arc, 5: ar466-3pt-inference s49 (0.5 mm), ev1213-sketch-arc-ends-on-circle-rim s18 (ours + MIDPOINT), ev1213-sketch-arc-start-1p5-outside-circle-rim s18,
    dt186-3pt-arc-collinear s18 and sp202-arc3-collinear s18 (0.02).
  - The VERTICAL ours lacks, 3 setups: ev1214-probe-dim-cutoff-showcons-t1..t3 s24, ta1218-vert-f26 s19, te150g-p2 s21 (ours HORIZONTAL).
  - Spline arm drags, 4 setups, 8 takes: hm1218-armdrag2-e3, -e5, -f3, -f5. Studied before, unexplained. New clue: in all four OUR start ends exactly level
    with the end (11.9784 = 11.9784), live's doesn't, so something in ours holds them level; no constraint does.
  - Constraint clicks: sp154-equal-arcs s45 (Equal's radius: live 14.0033), sp188-horizontal-ends s35 (the spline's end moves 0.28 mm in x in live), sp154c-tangent-arcs s40
    (the click on the first arc, (17, -17.5) px from the Origin, selects nothing in ours, so no TANGENT; guess, not shown: a hidden icon takes it. A UI test in the
    tilted test window picks the arc: it needs the view turned normal).
  - Tool state: hm1217-keysel s177, pg205-ipoly-q-side2 s30, tf203-construction s40, ev1214-probe-construction-after-spline-click s101.
  - Single: hm1224-ellclick s274 (6 mm), hm1224-dimfil s323, hm1223-feel-hook s240 (a dimension), hm1224-rimup s50 = ev1213-sketch-line-from-circle-rim-upward s17 (3 mm),
    ea167-drag-top s30 (6 mm), hm1218-parx s161 (a PARALLEL missing), ev1212-sketch-dimension-dblclick-retyped-same s38, fl458-arrow-drag-in/-mid s33 (0.1),
    ss-sketch-mid-constraint-dim-edits s139, ev1214-sketch-rect-r-after-corner s30, sketch-dim-overdefine s13, sketch-linear-pattern-typed-count s14.
  - Only the app shows it: sp202-arc-centre-origin (the player can't pick the Origin; a UI test covers it), planes seen edge on as mirror line (sk28-mirror-circle-chain,
    sketch-mirror-about-point-refused), pasting with the pointer outside the view (cp465*).
  - feel-bracket s233: Ctrl+Z after a drag that moved nothing: live nothing, ours the step before; one setup, 7 others agree: listed, not fitted.
- real.py RES DIR LIVEDIR (in /root/tmp/skasm) lists each open take's first difference that LASTS (order of entities, last digit and half-drawn shapes left out);
  known.txt holds the names already judged (parts of names, separated by spaces). geo.py RESDIR TAKE:STEP shows what differs there and the last clicks.
- The player: `Control+z` in 5 takes and `Control+ArrowUp` in 18 isn't understood (take_player_tests.rs ~193 replaces mod+ and ctrl+ only): that explains
  sk550-trim-escape-undo s41, -wide-escape-undo s41, sk553-trim-drag-slow-zoom s46.
- sk550-trim-b-top s37: live's click at (18, 7) does nothing with Show constraints on (an icon?), ours trims.
- live2 answered SPLINE-CHORD-DIRECTION (10:17): a Spline's point takes no direction at all (no TANGENT, PARALLEL, PERPENDICULAR), only points, level and plumb;
  the Line takes PARALLEL and PERPENDICULAR up to 3 px off. Check ours. Three parallel lines and poly-drag2's second take still come.
- hm1218-snapprio t1/t2: 799 of 807, s1822 fixed; left s1914, s2335, s2543, s2683, s3045, s3783, s3843, s3851 (what each does: /root/tmp/skasm/snapprio-notes.md);
- the 880 takes that start from a document, all played now (ns.res; `df.py ns 3 TAKE` shows the differences): 820 match. Left: sk547-line-tool-hover-line s15,
  dimdraw s542, rimend s520 (sk544/sk546 are in b4, escsel and dragst are DRAG-HOLD-CLICK). The player picks no model edges or faces: feel-on-edges, tilefast, us566, of468, ev1213-face, dov357 count in the app only.
- 78 open takes with b3 (n1.res): 22 match. Not targets: cc184-parallel-line-ellipse s28 (the player glides over the quadrant live jumps past),
  skdim18 s13, sk35-coincident-points-ba s16 and sk28-fillet-four-corners s24 (live missed the quick second click or Enter), mistake-sketch-mirror-no-line*
  (live picks a plane seen edge on; the app shows), centreother s77 (another sketch's centre; the app). Open: tc586 s77 (b4a.py),
  sketch-mirror-box-select s16 (a circle tangent to a line's extension, 1.9 px), te150g-p2 s21, ta1218-vert-f26 (one cell of 40).

**5. qa's three tickets:**
- CONSTRAINTS: sp154r s38 matches in the app now. vperp2 s429 should be fixed by b1089b6834 (in the app list). ptcircref2 s185: open.
- SESSIONS: arcprofile s102 (08099d41e4) and editlate s97 (89a7114a5c) should be fixed (in the app list). editlate2 s164 is no target: live's
  own sketch stops responding there (a new line and a drag do nothing).
- ELLIPSE: rare-snap s127 is fixed by 71411896d2, rare-level s73 by c9ee67d9cf (both differed in the app without them). rare-drag s31: open.

- **Asked 06:1x: PARALLEL-N-LINES** (which of three lines stays; one take can't tell).

**6. live2's answers and what I asked (relay, 01:15):**
- LEVEL-ACROSS-LOW, first take: after a hover HORIZONTAL in all seven cells, by a jump PERPENDICULAR from 15 mm above the end on. It
  contradicts hm1224-crossway t1 and t2 (after a hover, PERPENDICULAR). The level line is 12 mm to each side against 10: I asked
  for both widths. 90762c0fec stays, it matches crossway; look again with the answer.
- LINE-UP-FROM-RIM, first take: from a rim's rightmost point straight up is TANGENT, never VERTICAL (ours). Code it with t2.
- FILLET-GAP (nothing made, both stay picked) agrees with 19b301f4c2; DIM-EDGE-ON-PLANE with 89a7114a5c. dimreach is settled:
  the curve lights up to 7 px, the value from 7.5 px on. RIM-AT-LINE-END is being recorded.
- Read and left: ta1218-vert-f26, sn152-on-line (0.36 mm in a turned view), te150g-p2, sketch-mirror-box-select.

**7. Still open:**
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

**8. Waiting for live2** (relay file /root/lead-scratch/relay/live2-c153-0750.md): ELLIPSE-CLICKS, LEVEL-ACROSS-LOW, FILLET-GAP,
DIM-EDGE-ON-PLANE. The third takes are in (21:06): chainarc = t1 (from s174 t1 = t2), rare-drag s126 = t2, ibjoin-3 = t2,
feel-flange = t2, patseed-d and -d3 = t1.

**9. After that:** tell qa and psui through the relay that the player is on main, with the landed shas; psui may ask how to
play edgemid* (the player picks no part edges: the app). Tickets to add or close once replayed: POINT-TOOL-LINGER,
LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433.

**10. Clean up after use (also: ymini ~/noshape-host/skasm-keep; ymini2 wa, wb, all9, mbatch, mb3; spark so, so-*, so5/so6):** agent/skasm-basep and spark playb, base7, app-74, bis; vibe2 ~/tmp/skasm (playe, play3, play4, play5, epp-*, nt, nt-out, va-out, va-g, all1 to all5,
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
