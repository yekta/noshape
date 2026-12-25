# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-25 18:07 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now

**State 12-25 18:07.** Orders in force: the lead's of 16:36: 1. hm1224-lowlevel, 2. b6 landed, 3. sketch clicks that only take what is
lit, 4. the differing takes by cause, most frequent first; report when 1 and 2 are on main, five lines at most. At most one ticket per
Mac, at most 40 lines per command cut to 160 characters, hand off at 180k and end the turn.

**On main:** b5 (6916478908), edgemid (c72283d667, 30145f538d, d9d680b61d). EDGEMID-APP-MISS stays open until qa's hover dump at s392 on
a build with d9d680b61d shows the middle lit.

**b6 = agent/skasm-b6 in worktree skasm-next, HEAD b70e54c588, on main 201da4feda, NOT queued:**
- 78b6cc5e9f: a fillet's end or corner dragged further than its radius.
- 3fa83bb686: level with a fillet's value a drag takes the value (reach 4 px in `dim_label_yields`), the leader runs to the arc's middle.
- 58c03e8dce, **hm1224-lowlevel's rule:** "Show constraints" decides. A level line across an upright that ends level with the Origin:
  icons on = HORIZONTAL at every height; off = HORIZONTAL up to 0.36 of the upright's height, PERPENDICULAR above. lowicons, crossway,
  crosslevel match in both takes; lowlevel up to s539 (a Dimension click takes the Front plane there: the app only). 0.34 to 0.375 or
  36 to 54 px on screen fit too: asked live2 16:29 for hm1225-lowgrid (relay; not there at 17:25).
- **qa played hm1224-lowlevel in full on both releases** (table: /root/qa-scratch/tmp-ef/lowlevel-crossings.txt): v0.4.114 wrong and
  v0.4.113 right at s107, s133; v0.4.114 right and v0.4.113 wrong at s281, s303, s397, s447; both wrong at s259. Neither release's rule is
  right, so going back is no fix. In the player b6 matches live at all seven (t1 and t2 match to s539). Not played in the app yet: ask for
  these seven steps on a build with b6.
- b70e54c588: a dimension's line gives way to geometry under the pointer (`sketch_pick_at`), for the three takes that got worse
  (sc183-fillet-drag-arc s37, sc183-fillet-delete s41, cd463-fillet-arc-end-probe s53). UI tests dimension/label/hover/fillet: 464 passed.
- **Running by itself:** unit skasm-chain, ymini2: solver and scene suites green, UI suite running at 18:02, then all takes -> b6y3.log,
  b6q/, against live b6q.res, against b5 -> **/root/tmp/skasm/b6q.cmp** (want: worse 0, the three above match).
- Then land from skasm-next in a unit (`git diff --stat origin/main...HEAD` first), and report to the lead.

**b7 = agent/skasm-b7 in worktree skasm-edgemid, HEAD c888d25e3e, on b6's b70e54c588, NOT queued.** Solver (277 + 79) and scene (691)
tests green. One fix per commit:
- 4f01e7ae6c DRAG-HOLD-CLICK (P1): the click after a drag that moved geometry acts, after one that moved nothing it doesn't.
  hm1219-splhandle t1/t2 will differ at the swallowed click: known, no target.
- edf2665c52 LINE-UNDER-LINE-VERTICAL: every line drawn under the last one takes VERTICAL between their ends, the third too, when the
  pointer walked there (two moves or more: 50 clicks); after one jump onto the spot none (104 of 104).
- 4af2466a36 a free polygon dragged (hm1225-poly-drag, -drag2): inscribed, a corner turns and sizes it about the centre, the clicked
  middle moves nothing; circumscribed, it moves whole, a side straight out; by the centre, its third vertex stays.
- ab164cbaf4 the Origin's reach stays 5.5 px once something is held to it (it grew to 9), and it keeps no pick it was only plumb with
  (hm1224-rimend s520).
- c888d25e3e a centre point arc's start doesn't go level with its own free centre (hm1224-rare-level s91).
- **Running by itself:** unit skasm-chain7, ymini: all suites, then 3,087 takes (sel7.lst = sel6 + the 38 newer) -> b7y.log, b7q/,
  b7q.res, **b7q.cmp** (against b5p.res; the 38 newer have no earlier result there, theirs before b7's fixes is dbg.res: 14 of 38 match).

**Next:**
1. b6 landed as above. 2. b7 read and landed after it.
3. Sketch clicks that only take what is lit: sketch.rs ~2645, 2713 to 2723 (Use), 2792, 2812, 2844 to 2850, `lit_vertex_at`. b70e54c588
   is the first of them. live2's hm1225-nohover (28 cells) isn't on main yet (17:25); its answer comes in the relay. One rule for
   highlight and pick, a take each, a test that clicks without a hover.
4. The differing takes: 152 of 3,049 with b5 (b5p.res), 121 recordings. **Correction: "0.0001 mm (rounding)" was wrong.** A geometry that
   differs is reported by its first number; the real difference is elsewhere. `big.py RES DIR` gives the real one, `near.py TAKE STEP DIR`
   the entities that differ (big5.txt: 67 takes). Largest, not worked out: hm1224-rare-poly s210 (a polygon drag, 6.1 mm; look again with
   b7), om190-offset-ellipse s32, ea167-drag-top s30, sp154-equal-arcs s45 (0.9 mm), hm1224-dimown4 s583, lineorder-e/-g s59 (0.05 mm).
   Read, no target: the 3.593 mm three (a circle's exact 0 degree point), ellarc-below and ellclick s274 (the recorder), sn152-on-line
   s25 and tc586b-rim-offset s15 (one pixel, the older recorder), rare-onto s82 and rare-onto2 s65 (0.35 px along a curve).
   PARALLEL on three lines (hm1225-par3-*, ev1214-sketch-three-lines-selected s40): one line keeps its direction, a different one in each
   of three drawings, ours turns all; no rule fits, listed. hm1225-spline-chord s278: ours adds a point and a MIDPOINT, not read yet.
   Other open ones: ev1214-sketch-rect-r-after-corner s30, hm1218-parx s161, sk36-trim-dimensioned-line s16, ev1214-session-turned-part
   s20, skdim18-circle-rims-normal s19, tc583 s37, sketch-offset-too-large-inward s12, bk471 x5 s84 (0.046 mm), cp465 x4 (app).
   Read before, no target: ss-sketch-mid-constraint-dim-edits s134/s175, sketch-undo-redo-keys s26, ev1214-sketch-three-segments-undo-
   twice s27 (Shift+Ctrl+Z: the player only).
   Tools in /root/tmp/skasm: lo.py TAKE FROM TO [DIR], cons.py and near.py TAKE STEP DIR, pol.py TAKE [DIR] (polygon drags), cmpv.sh DIR,
   t7.sh / s7.sh FILTER = scene (vibe2) / solver (ymini) tests of skasm-edgemid.

**Clean up:** branches -b5, -edgemid, -midhover, later -b6-leader-wip; ymini ~/noshape-host/skasm-keep b6s, b6p, mb6, b4p, mb4, mb5, later
b7q, mb7; ymini2 skasm-keep all9, later b6q, mb6; vibe2 ~/tmp/skasm/b5p, b6p, dbg; local /root/tmp/skasm b6s, b6cmp, cA, cB. Worktree
skasm-edgemid holds b7: keep it.

**Causes read 13:16 to 13:24:** spline arm drags (hm1218-armdrag2-*): ticket SPLINE-ARM-DRAG-RESHAPE, listed, no fit. hm1224-ellclick
s274: the recorder writes a clockwise elliptical arc mirrored (as hm1217-ellarc-below), no target. hm1224-rimup s50 to s150: a circle's exact 0
degree point, no target. sp154-equal-arcs s45, sp188-horizontal-ends s35: listed. ev1214-sketch-rect-r-after-corner s30 (ours adds
HORIZONTAL), hm1218-parx s161 (live PARALLEL, ours none), ss-sketch-mid-constraint-dim-edits s139 (value 39 / 36 mm): not worked out yet.
Scripts: dl.py DIR TAKE A B only = the steps that differ, only what changed; ella.py, jump.py, k1.sh FILTER / k2.sh = solver tests.

**What fills the context:** source ranges and long greps (178k in ten minutes at 13:16). grep for the line, read 60 at most, counts only.

**0. DONE: the undo regression.** On main 12:07: 6074498b53 (fix), 407fdeba74 (tests). It is in v0.4.114's candidate; qa replayed five undo-redo takes in the app, 5 of 5,
238 of 238 states (both tile-over-*-line-tool takes, redo at s39 included). The revert isn't needed (branch deleted).

**1. LANDED: the stack of 19 (07:57, d008838589) and the batch of 25 (10:27, 4d28c912f7 to 6af0befe74).** qa and psui are told. To do: docs/TICKETS.md
(landed hashes, ticks: CONSTRAINTS, ELLIPSE, SESSIONS). The batch over all 3,049 takes (all9.res): 2,861 match, 188 differ.

**2. LANDED: b3**, on main (3fc942519e, 858d184d18, 6a3d8a28fb, 3211691306). Worktree skasm-par, its branch and its copies on vibe2 and ymini are gone.
In the app still: sn187, tc586 s31, s53.

**3. b4 = 28eea0ec14** (agent/skasm-b4, worktree skasm-next, on the undo fix and b3), four commits of its own, LANDED (57aa462aea):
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
- **b5 = 1190cd42eb** (agent/skasm-b5, checked out in skasm-next, stacked on b4), five commits, not queued:
  51a169fb07 a conic's Offset as live's 25-pole copy with its DISTANCE (om204 s35; the copy's fit tolerance 8e-8 -> 7.45e-8 m, sampled twice as densely: a spline's
  stays at 39 poles); 53abbf2d7f the player lets a key go (Enter on a focused button) and knows Control+z / Control+arrows; 93cba58cbe a 3 point arc's third point takes
  nothing from a curve beside it (ar466 s49); f80723ef20 a dimension's value typed again is no undo step (ev1212-*-retyped-same s38); 1190cd42eb Transform with
  nothing selected stays on after a press on white space (tf203 s40). Tests so far (vibe2): solver all ok, scene 688 ok with all five commits (12:36), UI tests named
  "dimension" 79 ok. The five takes these fixes are for match in the player (12:38; om204 and
  tf203 up to where the finished sketch is reopened, which it can't play). To do before queuing: the whole UI
  suite and the player over all takes against b4p (one Mac ticket, only after b4's).
- **By cause, read on 12-25 12:15 to 12:35:**
  - Offset: done but for ev1214-probe-sketch-offset-how s59 (live's tool still reads Construction after a click on Offset: unclear, listed). sk28-offset-box-ui was the player's
    (Tab then Enter works in the app, a UI test has it). Not targets: *-inside-jump-js (a js step the player can't play), om190-offset-ellipse (0.004 mm, the copy's
    points written elsewhere on the curve), sketch-offset-too-large-inward and -circle-inward (11-27: the distance follows the pointer; the ev1214 takes keep 5 mm).
  - 3 point arc: the rest aren't targets: -ends-on-circle-rim (the exact 0 deg quadrant moves the point by 42.5 deg, as in ev1213-sketch-line-from-circle-rim-upward),
    -start-1p5-outside (live's centre is 0.05 mm off the MIDPOINT it says), the two collinear ones (0.02 mm in a radius of 367 mm).
  - The missing VERTICAL of ev1214-probe-dim-cutoff-showcons s24: in b7 (edf2665c52). ta1218-vert-f26 and te150g-p2: left, as before.
  - Show constraints on, a click on a curve selects nothing: pg205-ipoly-q-side2 s30, sp154c-tangent-arcs s40: the player's, not ours: a tile's clear margin gives way
    to what the GPU picks (`sketch_gpu_hover`), which the player lacks. ea167-drag-top s30 (the drag moves nothing) is probably the same. In the app list.
  - Tool state: hm1217-keysel (a region picked: the app only), ev1214-probe-construction-after-spline-click (live's js step clears the selection): not targets.
  - Refused by rules of ours that have live takes behind them: sketch-dim-overdefine s13 (a second length on a line whose first was never typed), hm1223-feel-hook s240 (0 mm
    between an arc and what ends on it): listed.
  - sketch-linear-pattern-typed-count (live's quick click missed the circle), fl458-arrow-drag-in/-mid (match in the app, qa 12-08): not targets.
  - **Not read yet:** ss-sketch-mid-constraint-dim-edits s134 (iso view: our double-click misses the value at (1156, 546), live's opens it), ev1214-sketch-rect-r-after-corner s30
    (a centre rectangle's centre level with a corner of ANOTHER sketch: ours adds HORIZONTAL, live none), hm1218-parx s161 (PARALLEL to another sketch's line), hm1224-ellclick
    s274 (the arc mirrored in live), hm1224-dimfil s323, hm1224-rimup s50, sp154-equal-arcs s45, sp188-horizontal-ends s35, and the spline arm drags (hm1218-armdrag2-e3, -e5,
    -f3, -f5: OUR start ends exactly level with the end, live's doesn't; no constraint does it).
  - Only the app shows it: sp202-arc-centre-origin (the player can't pick the Origin; a UI test covers it), planes seen edge on as mirror line (sk28-mirror-circle-chain,
    sketch-mirror-about-point-refused), pasting with the pointer outside the view (cp465*).
  - feel-bracket s233: Ctrl+Z after a drag that moved nothing: live nothing, ours the step before; one setup, 7 others agree: listed, not fitted.
- real.py RES DIR LIVEDIR (in /root/tmp/skasm) lists each open take's first difference that LASTS (order of entities, last digit and half-drawn shapes left out);
  known.txt holds the names already judged (parts of names, separated by spaces). geo.py RESDIR TAKE:STEP shows what differs there and the last clicks.
- `Control+z` (5 takes) and `Control+ArrowUp` (18) play with b5's player: look again at sk550-trim-escape-undo s41, -wide-escape-undo s41, sk553-trim-drag-slow-zoom s46.
- Small tools in /root/tmp/skasm: dbg.sh TAKE.. plays takes on vibe2 (states in dbg/), t1.sh / u1.sh run scene / UI tests there, df.py DIR TAKE:STEP what differs,
  seq.py DIR TAKE A B and st.py DIR TAKE A B step by step, near.py TAKE STEP what lies under a click.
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

- PARALLEL-N-LINES: answered (hm1225-par3-*), no single rule, listed above.

**6. live2's answers and what I asked (relay, 01:15):**
- LEVEL-ACROSS-LOW, first take (OUTDATED: it was "Show constraints", see Now): after a hover HORIZONTAL in all seven cells, by a jump PERPENDICULAR from 15 mm above the end on. It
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
