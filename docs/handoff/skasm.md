# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-25 19:04 UTC. Read docs/DECISIONS.md first; history is in docs/handoff/archive/skasm.md (read it only
when a line here points there).

## Now

**State 12-25 19:44.** Orders in force: the lead's of 19:15: b6 on main and the report (five lines at most, message_agent), b8, sketch-trim-drag
with b6 and b7 on one idle host, then the differing takes by cause. At most 40 lines of output per command cut to 160 characters, source files only
in the ranges needed, hand off at 180k and end the turn. If b6 fails again with the link error: tell the lead at once.

**On main:** b5 (6916478908), edgemid (c72283d667, 30145f538d, d9d680b61d). EDGEMID-APP-MISS stays open until qa's hover dump at s392 on
a build with d9d680b61d shows the middle lit.

**b6 = agent/skasm-b6 in worktree skasm-next: checked, IN THE LAND QUEUE** (four commits: fillet drag further than its radius, fillet
value and leader, hm1224-lowlevel, a dimension's line gives way to geometry). All suites green; over 3,049 takes against b5 8 better, 0
worse (b6q.cmp). First land failed at 18:36 on a link error in `noshape_ui` in the land queue's own target (undefined symbols; the next
job there went through at 18:58, so not b6): queued again about 19:06 (unit skasm-b6land, b6land.log; a background watcher reads
~/land/daemon.log on vibe2). If it fails the same way again: tell the lead, the queue's build cache is damaged.
- **qa's table** (/root/qa-scratch/tmp-ef/lowlevel-crossings.txt: s107, s133, s259, s281, s303, s397, s447): b6 matches live at all seven,
  t1 and t2, and hm1224-crossway t1 and t2 match. In the player; not in the app yet.
- **The 0.36 share in b6 is a stopgap, not live's rule.** live2 (relay 18:44, 36 cells, no exception): PERPENDICULAR only when the pointer's
  way from the upright's lower end to the level line's start WOKE the upright: a step of the glide (even steps of up to 10 px) more than
  7 px above the lower end (7.1 yes, 7.0 no) and within about 7 px beside the upright; else HORIZONTAL. Crossing it later, on the way to
  the second click, wakes nothing. hm1225-lowpath (true jumps, detours, 6/9/12 px beside) is to confirm it: wait for it, then replace
  the share in inference.rs (`constraints_shown`, `a.y > la.y * 0.36`) by the woken upright, with qa's seven steps and crossway as tests.

**b7 = the nine commits up to d7e7e369f8, NOT queued.** Its full run (ymini, 19:39): solver 79 + 277, scene 695, UI 1,439 passed; 3,087 takes: better 14,
worse 8: hm1219-splhandle t1 (known), sketch-trim-drag (below) and hm1218-patclick a, d, f (six takes; cause: 643a1aff1f's 8 px square counted a rectangle's
corner exactly 8 px BELOW the pointer, so the upright sides weren't picked). Live's square is half-open: 8 px left (dimfil s417) in, 8 px below out.
Fixed in the fixup commit 9f4f1edee4 on agent/skasm-b8 (test `a_point_8_px_left_of_the_pointer_is_in_its_square_8_px_below_it_isnt`).

**b8 = agent/skasm-b8 in worktree skasm-edgemid, HEAD 4d667e10d2, on b7:**
- 9f4f1edee4, fixup for b7's 643a1aff1f: goes into b7 (rebase --autosquash), not b8.
- 6c05db3159, hm1224-lowlevel's real rule (relay 19:18, hm1225-lowpath t1): `InferenceContext::passed` = the lines woken when the line's start was clicked
  (`passed_to_start`); a level line across an upright one drawn downward is PERPENDICULAR only if that was passed, no height or share. With Show constraints
  on and the upright ending level with the Origin: HORIZONTAL (kept). It replaces b6's 0.36. The first run without the Show constraints clause: of 73 takes
  (low.lst) only lowlevel t1/t2 s81 and lowicons t1/t2 s189 wrong, both that clause; te150g-p2 was open before. hm1224-lowlevel s325 (P, low on a 15 mm
  upright, t1 = t2) may still differ. Put hm1225-lowpath t1/t2 into the list once they are on main.
- 4d667e10d2, WIP: `hover_by_place` / `reference_at` in part_studio/sketch.rs, called at the top of ToolDown when `hover_settled()` is false (not for drawing
  tools, a held hover, a lit glyph or value). Test `a_press_right_after_a_jump_takes_what_lies_there` (17 picks, each hovered and right after a jump, then
  Use on the edge once more). Without the rule three Use picks go wrong. With it only the first case fails, Use on the edge: after the jump the whole
  face's loop. Suspected: the view still moving after the sketch opens (the settle added didn't cure it). A temporary line `eprintln!("DBG …")` shows
  pointer, known pick, edge and animating: read it in u7.txt, then TAKE IT OUT.
- The four hm1225-lowgrid json files untracked in that worktree are origin/main's: delete them (by name) before the rebase.

**Running at the hand-off (/root/tmp/skasm):** go1.sh (u7.sh = the jump test → u7.log, u7.txt; then dbg7.sh over low.lst, patclick, dimfil → dbg.res),
go2.sh (solver → s7.log, scene → t8.txt), both on vibe2; unit skasm-trim5 (ymini, after the tickets before it: sketch-trim-drag five times each with b6's
and b7's player → trim5.txt, trim5/; then run trim5c.sh, which compares them; trim5.log's own comparison is empty). Watcher for b6 in the land queue.

**Tell psui (not sent: psui was at 171k and working):** with no sketch a click makes its own pick, so it goes by place; only app code in part_studio/mod.rs
~3444 (`match &self.hover`, a lit midpoint) takes what is lit. By reading, a fast move clears the lit item, so probably no fault: a check for psui, not a ticket.

**Next:** b6 on main and the report; then b7 (in skasm-next: agent/skasm-b7, fixup in, rebase on main, scene tests, patclick and dimfil in the player, land);
b8's test, then its full run (suites + sel7.lst); SPLINE-SECOND-LEVEL (hm1225-spllevel, asked, see the relay).

**Differing takes, read 19:20:** of the 148 with b6, 28 (24 recordings) weren't noted before. No new cause to fix: 4 match with b7, the rest are in known.txt, under
0.1 mm, or single oddities. Unexplained: rim592-mirror-vs-b590 s67 (live TANGENT, ours none), tc586b-rim-offset-from-line s15 (radius 9.618 / 9.982), both clicked
by screen pixel. The three TAKE-SKETCH tickets are closed on main (d0a0888e42).

The differing takes: 148 of 3,049 with b6 (b6q.res). Judged since: hm1218-parx s161 (matched in the app: the player's), skdim18-circle-rims-normal
   s19 (live's record is mid-change), hm1225-spline-chord s278 (7.5 px, on the edge of a reach), hm1225-poly-drag2 s69 (0.05 mm), tc583 s37 and
   sk36-trim-dimensioned-line s16 (one old take each): no targets. Older notes, with b5: 152 of 3,049, 121 recordings. **Correction: "0.0001 mm (rounding)" was wrong.** A geometry that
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

**Clean up:** ymini skasm-keep b7q, mb7 after b7; ymini2 skasm-keep b6q, mb6 and agents/skasm-next, skasm-edgemid after b6; vibe2
~/tmp/skasm/b6q, dbg, agents/skasm-next's target after b6; local /root/tmp/skasm b5p, b6q. Done 18:3x: older results, binaries and 23 branches,
spark's copy. New tools in /root/tmp/skasm: stp.py TAKE A B DIR (both sides per step), cl.py TAKE A B (live's clicks with pixels),
nomove.py (drags that move nothing: selection live / ours), ell2.py, spl2.py (ellipse and spline clicks), chk7.sh.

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
