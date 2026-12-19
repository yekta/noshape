# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-19 11:49 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-19 14:28 UTC (newest; supersedes the blocks below)
- BISECT: the wake s33 / wake2 s43 / wake3 s33 HORIZONTAL is a wake of line 2's end on `l`'s first move; 6d2fbe86a7
  (patdir-2 "no wake on the first move off the start point") removed it. It also failed 5b46d3ef's land (part-studio-ui
  a_bracket_drawn_step_by_step_as_live). DROPPED (kept on branch skasm-patdir2). skasm-mac = 3e0db2369b hooksnap,
  5ec9c56f1b came_from (keeps tool_start_at), 60d306c24c second-line VERTICAL, 49eaf6ad7c unwake. Scene 539/539, bracket
  ok, clippy clean. Lead: land these 4 once rp118 + ticket 2 are clean, then cf6cabce62.
- rp118 (vibex9 ~/tmp/skasm/rp118, log ~/tmp/skasm/rp118.log): wake s33 passes; wake/wake2 now stop at s155 live
  VERTICAL / ours PARALLEL (336/367, 373/413): after mod+z, `l`, a 400 ms hover jump on line A's middle (dpx 2,2), the
  line (16,-2)->(26.19,-10.07) takes no PARALLEL in live. rp120 = wake on ~/green/noshape (main) to tell whether s155
  is pre-existing. Ticket 2 = rp119.sh (2 slot tickets, no rebuild: unwake x3, unwake2 x9, preach x9, extend x3,
  trimdrag, fillet, backwards-3deg x3).
- patdir-2 s21 reopened: same 6.5 px first move as wake, opposite result. Differences filed as live2 capture
  REQUESTS.md "14:07 ... does `l`'s first move off a point wake it?" (lead puts it ahead of sktools4).
- trim s196: skasm-trim cf6cabce62 (stacked on skasm-mac). The 8th COINCIDENT = ui_script counts a shared end as one
  COINCIDENT plus our stale point-on-line Coincident of that end on the trimmed line. drop_own_end_coincidents removes
  it; the cross test now counts raw + shared (= 1, live). Sketch tests all pass. sk553-trim-drag-slow-fit in rp118 shows
  whether main's state count there was 2.
- chaincorner (on main): a/b/c (jump hovers, off the Origin) PERPENDICULAR, d (from the Origin) VERTICAL; but walked
  takes (ev1212-sketch-chain-* (10,5)->(30,5)->(30,20), recorder 12-08.10, <=10 px steps) are VERTICAL off the Origin.
  Walk vs jump may be the factor: do not fit "PERP unless Origin" alone. Ours: inference.rs square_near "From its end (a
  chain): Vertical". decision needed (lead): capture chaincorner b walked in <=10 px steps.

### STATE 12-19 12:10 UTC
- rp116's local waiter was killed at its time limit, but its replays finished on vibex9 (fillet s203 x 27.01/26.35;
  trimdrag s149 HORIZONTAL/COINCIDENT; offset/mirror s18 PERP/VERTICAL). rp117 runs in background bupc3b9pe:
  log ~/tmp/skasm/rp117.log, out vibex9 ~/tmp/skasm/rp117. If clean, land skasm-mac (3e0db2369b 6d2fbe86a7 75ba961e78
  604e00dc1e d6c2ff4c07) and tell qa the shas.
- trim s196: worktree /root/projects/noshape-wt/skasm-trim (branch agent/skasm-trim, on d6c2ff4c07), uncommitted.
  tools.rs drop_own_end_coincidents (end of trim_near): a point Coincident on the trimmed curve that became an end of
  a piece loses that constraint (ours had 8 COINCIDENT vs live 7, geometry equal). Test
  tests/tools.rs a_trim_ending_a_line_at_a_point_coincident_on_it_drops_that_coincident. Running ~/tmp/skasm/ttrim.sh
  on vibex9 (log ~/tmp/skasm/ttrim.log). RESULT: WRONG as is: it breaks onshape_ux::trimming_both_arms_of_a_cross_leaves_
  one_coincident_at_the_corner (0 Coincidents, want 1). Our shared end point's point-on-curve Coincident stands in for
  live's point-point one, so live's s196 'coinc1' replaces trimCoi. Ours' extra Coincident is elsewhere, probably at the
  (40,20) junction (L2/L5 end/new piece start). NEXT: rebuild the s196 history in a T1 (lines (0,0)-(60,0), (0,20)-
  (60,20), (15,-10)-(15,30), (40,-10)-(40,30), (25,5)-(55,35), circle at (15,0); trims s165 (50,0), s172 (4,0),
  s184 L5 at (40,20), s196 L4 at (40,20)), print constraints with entities, and drop the real duplicate. Revert
  drop_own_end_coincidents.
- sktools2 s148 (spline handle drag): ON HOLD by the lead until live2's SPLINE-HANDLE-DRAG capture (in REQUESTS.md). Don't
  change the handle drag before it. Live keeps the undragged derivative exact, the tip lands on the cursor, and the
  selected mid point moves by the drag delta. The ends move inward (s148 start +9.4, end -7.1; s156 +5.0/-6.1), which
  we can't explain yet; ours translates the whole selected spline. Lead: first read hm1218-armdrag2-{e3,f3,e5,f5}
  (dragging a spline's end) for how live reshapes.
- live2 chain corner (hm1219-chaincorner-{a,b,c,d}, queued 9fa706fcfa, t1 = t2): the corner of an L chain is PERP
  unless the chain's first point is ON the Origin (d: VERTICAL). Level and direction don't matter; line 3 is always
  HORIZONTAL. That explains offset/mirror s18 PERP vs our VERTICAL: fit our normal-view corner rule to it (the 20 VERTICAL
  corners from chainmine.py should all start on the Origin; check). snapk2 retake with infread queued after psui's boxclick.
- qa arcs2 on 3349e80f88 (1502/2038, takes /root/qa-scratch/suites/zzzzzzzzzzzzzzzzzzzzzzzzzzzzzarcs2/): arcs and
  arcs-sk pass s78, next s235 (after Esc + 4-notch zoom out, drag sketch (20,10)->(24,10) over 20 moves: live keeps
  geometry[0] start x 30, ours moves it to 35.04; arcs 267/315, arcs-sk 268/283). vperp s211 VERTICAL/PERP (known).
- live2 snapk2 retake (be38452899, hm1219-snapk2-a/b; t1=t2, a=b): the target lit on ENTRY stays lit while the pointer
  steps in (sticky). Entering at dpx -4 gives the model corner (40,0) (ext vertex) and it stays lit at -3..-1 and at the
  press. Entering from -5 or farther gives the line end V6a.start (39.108,1.155). The approach from -30 lights the line end
  from -10 to +3 px, then the corner from +4 to +8. Fix for k2 s284: hold the entry target while the pointer steps in.
- live2 SPLINE-HANDLE-DRAG (75640da0ad, hm1219-splhandle t1/t2): with NOTHING selected an end-handle drag moves only the
  handle (tip on the pointer; start and end stay). Only with a selection do the ends move (start inward 3.5-9 mm, end
  moved too; read selx before each drag, clicks toggle). First fix, from the seeds: an unselected spline's handle drag
  moves only that handle (check that ours doesn't already do that). The selected case still needs a rule fitted from the
  splhandle numbers plus s148/s156; don't guess (lead hold).
- rp117 (12-19, timed out after ticket 1; ticket 2 never ran): k5 MATCH 233/233; k3 s466 TANGENT/COINCIDENT (179/184,
  was s302). REGRESSION: wake s33, wake2 s43, wake3 s33 live HORIZONTAL / ours VERTICAL (38/367, 48/413, 38/437). Find
  which of 75ba961e78 / 604e00dc1e / d6c2ff4c07 does it (604e00dc1e's second-line VERTICAL rule or the unwake is most
  likely); fix, then rerun wake* plus ticket 2 (unwake, unwake2, preach, extend, trimdrag, fillet, backwards-3deg)
  in chunks of 90 min or less. Not landable until then.
- Next: k1 s556 (snapchunks k1: no ours run yet; live s552 shows arcs + line, COINCIDENT/TANGENT), k3d t2 s104, then as below.

### STATE 12-19 11:49 UTC (newest; supersedes the blocks below where they differ)
- skasm-mac (NOT queued yet, on top of QUEUED 5b46d3ef): d496cdf530 came_from = lines the pointer sat on at `l` whose
  perpendicular reach its FIRST move stays in (preach s6-s12 PERP; trimdrag s87, fillet s67 VERTICAL; click_from gone,
  PERPENDICULAR_*_REACH_PX pub); 96209e880b pixel-x point VERTICAL only for the sketch's 2nd curve (extend s51,
  extend2 s39, extend3 s51); 2a17f10f25 set_tool ending a drawing tool keeps only the HOVERED woken curve (live2
  unwake2 728187762a: Escape / undo / tool switch clear a walk-woken line, chain clicks don't; 06d42861cf hovered middle
  kept). Scene 540/540, clippy clean (vibex9). Each test verified failing without its rule.
- 12-19 12:0x: skasm-mac REBASED on main: the 3 commits are now 75ba961e78, 604e00dc1e, d6c2ff4c07 (5b46d3ef stack =
  3e0db2369b, 6d2fbe86a7, still queued). Lead: land the 3 if rp117 is clean. rp117 (log ~/tmp/skasm/rp117.log, out
  vibex9 ~/tmp/skasm/rp117) starts after rp116's RP116DONE: k5 + k3 chunks, wake x3, unwake x3, unwake2 x9, preach x9,
  extend x3, trimdrag, fillet, backwards-3deg x3. Captures (k2 277-282; s18 chain a/b/c/d) filed in live/REQUESTS.md
  for live2 (lead-approved, before sktools3). Then: trim s196, then (lead) sktools2 s148 spline end handle drag:
  ours moves both tangents, live only the end one (psui found), then k1/k3d.
- rp116 (vibex9 ~/tmp/skasm/rp116, log ~/tmp/skasm/rp116.log; build = d496cdf530 only): trimdrag s87 -> s149 (149/162);
  fillet/offset/mirror + 9 preach takes still running. NEXT: rp117 with all three commits: snapchunks k5 + k3, sktools
  extend/extend2/extend3, unwake2 x9, wake/wake2/wake3, preach x9, ev1213-sketch-backwards-3deg-*; then land the 3
  commits (git diff --stat, land.sh) if preach stays green and the target rows move.
- 5c11dd77fa DROPPED (parked on branch skasm-k2-own): rp115 k2 still s284 with it. Real k2 s284 (runner fix in): the
  START click (282, dpx -1,-1): live takes the model corner (40,0) 5.4 px off over line EfNx's start (39.11,1.16) 2.9 px
  off; live infread seq over hovers 277-280 = COINC end, PERP/inf, none, COINC corner (ours: end lit throughout).
  Decision/capture needed (lead): per-step lit target at k2 277-282.
- offset s18 / mirror s18: normal view chain (-60,0)->(-45,0)->(-45,-15): live PERPENDICULAR, ours VERTICAL. Mined 20
  normal-view chain corners (chainmine.py, ~/tmp/skasm): all others VERTICAL/HORIZONTAL (bk471, om155, ev1214-*, pl468,
  sk546...); only these two (start left of the Origin on its level, second segment DOWN) + vperp s328 (model) PERP.
  Capture needed: same chain off the Origin's level / going up.
- trim s196 (junction trim of L4 at (40,20)): live adds coincCurves + coinc1 + coinc2 AND removes kex8.trimCoi (L1's end
  on L4, from s165) = net +2; ours +3 (keeps it). Fix in crates/sketch/src/tools.rs trim_near/point_at_cut: a cut at an
  existing point that was Coincident ON the trimmed curve swaps that for the point-point one. Probe needs exact
  geometry (L5 through the junction).
- k4 s789 unchanged (rp115). WHEN 5b46d3ef LANDS: send qa its landed sha.
- NEXT after rp117: trim s196, k1 s556, k3d t2 s104, vperp2 s429, vperp s211, emptyq5 sketch rows, sktools2 rows.

### STATE 12-19 06:05 UTC (NEXT: rp107c (vperp s211 trace: vibex9 ~/agents/skasm-keep/rp107, its .stderr, grep
    "UI-SCRIPT step 2(09|11)"); k5 s559 + k3 s302 (TANGENT vs PARALLEL survive wake3: trace them as rp111 did k4); k4
    reach decision from the lead; tell qa when 04687541 lands; then hooksnap, dimdraw, emptyq5.)
- vibex9 ~/tmp is pruned (snapchunks vanished 04:xx): chunks + live takes now in ~/agents/skasm-keep/snapchunks (from
  qa's suites zzzzzzzzzzzzzzzzzsnapA/B takes; ~/tmp/skasm/snapchunks is a symlink to it); vpcut in skasm-keep too.
- rp108-111 (binary 804cc0dff3 + 04687541 + k4 vertex commit): k4 231/233 (was 227) first diff still s649; k6 s485
  same (COINCIDENT vs MIDPOINT); k5 s559 TANGENT/PARALLEL (223/233); k1 s556 count 3/4 (215/231); k2 s284 x 32.18/30.58
  (213/231); k3 s302 TANGENT/PARALLEL (169/184; qa had s392 before wake3: check); k3d t2 s104 x 15.08/14.04 (112/117);
  vperp t1 216/421 s211 unchanged.
- k4 s649/s647 (rp111 snap trace, vibex9 ~/tmp/skasm/rp111): start click pointer (1166,198) vp px, midpoint 2.5 px
  off; block corner (40,30) at ~(1173.5,190.0) = box 8.0 px / 11 px Euclid at 0.0889 mm/px; plane_vertex_snap's box is
  7.5 so model snap None. Live took the corner. LEAD 06:1x: set the vertex box from live2 hm1219-pointpick seed B (on
  main 0563df9e1c; model corners in sketch mode; texts in c344/put.json; sketch points measured ~8-9 px straight on,
  10-11 px diagonal); ask live2 for a corner-reach capture only if seed B lacks model vertices from several directions.
  The `own` change (0607880637) is still right (live picks the corner with the pointer over the own line) but not
  enough alone; held, not queued.
- LANDED: aec09ebe (3ac45fd89e snapprio, 2d066d4618 glyph); ae7a366e (5e856df7de k4 s305, ed69f33144 patdir; close P2
  SKETCH-PATTERN-DIRECTION-ANCHOR once qa's patdir rescore passes); a8a3daab as 804cc0dff3 (vperp2 + wake3; qa told
  03:1x, rescoring vperp2/wake/wake2/wake3 + snapA on the first green with it).
- vperp2 + wake3 notes: PERPENDICULAR to a woken level/plumb edge only while woken_edge_lit (pointer within EDGE_LIT_PX
  11, or the sketch's first Line started within 11 px); a sketch line wakes only on a move along it from over it; a Line
  STARTED on a line wakes it (wake_curve). OPEN row: wake3 j (3.5 mm along a short line from its midpoint then a jump
  wakes it in live; our middle box 7.5 px + end box leave no waking step; never woke, not a regression).
- QUEUED 04687541 03:1x (tangent run, below).
- COMMITTED, not queued: 0607880637 k4 s649 (part-studio-ui sketch.rs unhovered_snap: over own geometry, hovered or
  plane_vertex_snap; sketch_mode's vertex_over_point then ranks the corner over the line's midpoint). t223 part-studio-ui
  1310/1310. Lands only after rp108 shows s649 passing (requeue from skasm-mac with 04687541 below it if still queued).
- tangent run (04687541) (qa arcs-sk s78, vperp s371 = A2): the Tangent arc's
  start H/V decision is taken at the end of the FIRST STRAIGHT RUN from the start (tangent_run: dir, end, turned; a move
  > TANGENT_RUN_TURN_DEG 30 off ends it), provisional on every run move. Live's recorder walks hovers in 10 px steps,
  so "first event" was always near. Fits all 11 ta1218-vert takes + s78 + vperp A1/A2/A3 (checked by script; exit-point
  reading fails f20). Test gains walked variants + straight-to-end. t221 scene 532/532, t222 part-studio-ui 1310/1310.
- vperp s211 (rp106): R2, a vertical line from the turned plate's edge midpoint (92.5,12.99): ours MIDPOINT +
  PERPENDICULAR at x 92.673 (vertical), live MIDPOINT + VERTICAL. Perpendicular to WHAT is unknown (no slanted edge
  fits a vertical line): rp107 (vibex9, cut scenario ~/tmp/skasm/vpcut, NOSHAPE_SNAP_TRACE=1) waits on vibex9's slot.
- live2 new (12-19): hm1219-hooksnap (736da602; setup snaps first: r6 eye radius took the shank x, 2 points 1.6 mm apart
  merged on the slot cap, cap snaps from ~1.35 mm; probes; drags k-n skall before/after); hm1219-dimdraw (53c5252f) +
  dimdraw2 (90150a70): circle picked on -> DIAMETER, arc length = end, end, arc (pi r), arc then its endpoint -> error
  "A dimension cannot be added between a curve and one of its points." Menus/value box = psui.
- qa baselines (sk1218 6e72f9837d 5/16, wake23 7a7c362b0b 0/4): covered by ed69f33144 (patdir) or 804cc0dff3.
- qa snapA (7a7c362b0b, 710/763; out /root/qa-scratch/suites/zzzzzzzzzzzzzzzzzsnapA/out): k1 s556 count live 3 ours 4;
  k2 s284 geometry[7] end x live 32.1755 ours 30.5756; k3 s392 live TANGENT ours PARALLEL; k3d t2 s104 geometry[5] end
  x live 15.0785 ours 14.0435. rp109 replays them on the wake3 build first.
- qa emptyq5 (8f275a8754, low priority; list /root/qa-scratch/suites/emptyq5-skasm.txt): bo128 x7 s12 (no pin
  constraint, wall start x 86.74 vs 6.65), el466/ea167 ellipse x7 (major axis 0.2-3 mm after drags), cc184 + ea167-trim
  extra entity, ce438 entities null vs ["circle"], dxf485 arc vs circle, dt157/ev1211 point x. Replay on a current
  build first. bend-relief x5 = sheet metal (parked; told qa).
- s47 (TANGENT+HORIZONTAL over PERPENDICULAR+HORIZONTAL): already on main (c8f758308b); live2 8cee04a57c 6 takes all
  tangent. live2 closed my other REQUESTS rows (dt157, drw431, tx161, row 48 x3, Offset polygon circle).
- rp103 vars d/e: told the lead (psui area).
- Moved to psui by qa: SKETCH-PARALLEL-OTHER-SKETCH-WAKE.
- LANDED earlier: preach, salign-c, SKETCH-DIM-CONCENTRIC (qa closed, flow 598/598), text box corners,
  SKETCH-DRAG-CARRY-SEL 7c9ed53491 (qa 755/755; escsel-sk also matches on my build, psui's rr14 binary was stale).
- rp69 set: 15/16 match (sk37 fixed by 24f9fc3b). spldrag a-d (live2: an end-point drag moves only that point): 4/4
  match on green e9535e74b8.
- ARM-DRAG FIT: box ran out with no fit -> P2 SPLINE-ARM-DRAG-RESHAPE ticketed (4c83acc92f; seeds, ruled-out list).
  Scripts ~/tmp/skasm/armx.py (seed loader), armfit*.py (fits). Closest: length+angle derivatives solved per pointer
  step, 0.12-0.54 mm. The armdrag2 seeds have the start tip selected (carried); hexdrag s101 has nothing selected.
- Debug patch for the arm pick: ~/tmp/skasm/dbg-arm.patch (never commit).
- Mac clippy: incremental dirs break ("failed to move dependency graph"): run clippy with CARGO_INCREMENTAL=0
  (t179/t180.sh). Mac slot is shared with psui: runs may wait 20+ min.
- Scripts ~/tmp/skasm: t180.sh (scene lib + clippy), t181.sh (dbg GPU test), rp85-89.sh, pick-hunks.py (split one
  file's diff into commits by keyword). WALK-MID c stays a gap (comment in the test).
- Run units with systemd-run (local background tasks die at a session restart): systemd-run -q --unit=skasm-tNNN
  -E HOME=/root -E PATH=$PATH -p WorkingDirectory=/root/projects/noshape-wt/skasm-mac bash -c 'NOSHAPE_RB_HOST=ymini2
  timeout 3600 tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/tNNN.sh)" > /root/tmp/skasm/tNNN.log 2>&1'.
- Not yet replayed (script ~/tmp/skasm/rp69.sh): rp63 set, dim-ppa/ppb/linea/lineb.

- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-16 00:0x RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - 12-16 20:45 STATE (newest). e7090863 LANDED 19:52 as b3ad9065df (lead). Probes for iv/i (rectangle swapped) and
    ea167 s29-s31 sent to live2 by the lead, behind its Trimetric take. t111 log: ~/tmp/skasm/t111.log. skasm-mac on top of it:
    5eb2cba0af offset-a/b, fe1fddab40 offset-d (both untested in replay), b9a8e780da Trim drop rule (committed,
    psui test trim_drops_the_selection_when_a_piece_lights ok, clippy clean), and UNCOMMITTED: (1) scene: a crossing
    within 0.01 px of a midpoint is that midpoint (was 1e-9; sk547-line-rubber-hover-mid s28: our end took the line's
    VERTICAL x the woken midpoint's level, now MIDPOINT alone, test a_line_ended_on_a_midpoint_straight_below_*); the
    old iv test (MIDPOINT, superseded take) removed; (2) psui trim_pick_at: a spline handle tip (or a fit point with an
    arm) lights the spline (item 5, jr1), assertion in trim_lights_a_lone_line_*. t111 (clippy, scene lib, psui sketch)
    was running at 20:45: if green, commit (1) and (2) as two commits, rebuild, replay sk550-trim-wide, sk547 x3,
    line-on-line-mid i-v, hms1215-offset-a/b/d, hms1215-trim-d jr1; land.sh after e7090863 lands.
    - Trim rule now (b9a8e780da, in psui's PointerMove): the kept selection drops when trim_pick_at lights something,
      except a selected curve that meets nothing (it lights whole, live shows no hover) or a glyph under the pointer.
      The scene's old rule and its `on_glyph`/`was_on_glyph` fields are gone.
    - PROBES ANSWERED (relay live2-c153-0750.md "skasm probes", rows 9371e7c5): (1) the rectangle decides iv vs i:
      without it the start pixel also reaches the Origin and live takes COINCIDENT + VERTICAL; with it, MIDPOINT. Next:
      find why the rectangle stops the Origin's vertical in ours (fit both i and iv). (2) ea167: live MAKES the line;
      the 12-04 take is stale, so ours is right there (nothing to fix; replay against the new rows).
    - (was) OPEN line-on-line-mid-iv s14: live's new take starts COINCIDENT at x 0 + VERTICAL (Origin's vertical across the
      line, 0.5 px from the midpoint) where take i, same pixel, keeps MIDPOINT; the only difference is i's rectangle.
      Our 1 px "crossing near a midpoint is the midpoint" rule fits i; dropping it fits iv and breaks i. Probe asked.
    - OPEN ea167-trim s31: no evidence for the glyph guess (IB is the alignment source, it also lit at (-20,0) while
      drawing the arc). Probe asked (shots at s29-s31, Show constraints state).
  - 12-16 19:08 STATE. QUEUED e7090863 (4 commits from skasm-mac, on main 03b492153d+): tangent to another
    sketch's line + EDGE kind; band rule + Dimension/Trim drops; Trim jr1 (lone curves light, free point lights, a
    selected fit point / spline handle drops and the fit point stays dark, Escape clears Trim's kept selection,
    `SketchEditor::trim_dropped`); runner: a "jump" step is one move (crates/app ui_script.rs). The lead reports the land.
    - Checks: Mac clippy clean (scene, psui all targets, app); scene 462, psui 1264. Replays: rp58 trim-a/b/d jr1 3/3;
      rp56 the 10 hms1216 seeds all match; rp57 21/24 (the other 3 below or fixed).
    - Not from this stack (reported to the lead): Measure "Point"+XYZ vs "Length" (dim/line/none/offset/trim-c);
      offset-a/b tool Construction vs Offset; offset-d Offset keeps the handle; line-h-iso: an empty iso click selects the
      Right plane; ea167-trim s31 Line tool; drag-over lighting (none-f/g, line-g) belongs to psui.
    - If the land fails: fix forward in skasm-mac, then land.sh again.
    - NEXT 1 (lead 15:4x): live2's drift check changed sk547 x3 and sketch-line-on-line-mid i-v (relay "live drift
      check", rows c46f8524). Recheck the inference against them. With it, sk550-trim-wide-hover-selected s38: live drops
      the selection on a single 118 px move along the selected line, which conflicts with my 12-10 "moving along keeps it"
      rule (be5a53111e, sk547 s37); our runner walks that step (live moves: 1).
    - Lead's queue (19:1x), status at 19:15. Two commits on top of the queued stack in skasm-mac, NOT queued; land them
      after e7090863 lands:
      (a) DONE 5eb2cba0af. Offset started on a selected arc or circle centre drops it and keeps the Construction button
          shown while Offset is on (`offset_centre_shown`; offset-a s136, -b s78). Test offset_on_a_selected_centre_*.
      (b) DONE fe1fddab40. Offset on a spline plus its handle offsets the spline alone (offset-d s138). Test
          offset_on_a_spline_and_its_handle_*. Scene tests 464 ok, clippy clean. Not replayed yet: rebuild, then replay
          offset-a/b/d t1+t2.
      (c) ea167-trim s31, IN PROGRESS. Live never makes the line: its first click at (0,-5), 18 px below the origin and
          ellipse centre, hovered "IB" and did not start a line ("lands on the origin": live2's seed note); the second
          click (0,15) and Escape leave nothing. Ours makes the line. Leading guess: the click hits the centre-on-origin
          COINCIDENT tile (sketch_glyph_feel_tests: a Line click on a lit glyph selects it and starts no line, and the
          next click clears it). Not verified, there are no live shots: check where ours draws that tile, or ask live2
          for a hover probe at (0,-5).
      (d) Under Trim live lights a spline's fit points and the spline (jr1: the fit point and handle tip light the same
          pixels as the spline; ours lights the arm at the tip).
      The Measure "Point" readout and the empty iso click went to psui. live2 is removing the old hms1215-trim walk seeds.
    - Drift recheck rp59 (b65 = the queued stack): 6 of 9 match (sk547-trim-hover-selected, -line-tool-hover-line,
      line-on-line-mid i/ii/iii/v). Open, my next items:
      sk547-line-rubber-hover-mid s28: live MIDPOINT, ours HORIZONTAL;
      sketch-line-on-line-mid-iv s14: live COINCIDENT (+VERTICAL), ours HORIZONTAL;
      sk550-trim-wide-hover-selected s38: selection live 0, ours 1 (a single 118 px move along the selected line;
      my be5a53111e rule, the new live take wins).
    - Old walk seeds hms1215-trim-a/b/d--t1/t2 contradict jr1: live2 to drop them.
    - Open: a-stop-quarter x4 (psui's pixel-centre point square vs live at 8 px).
  - 12-16 05:2x STATE. 8e4fff57 (fallback: the 3 px pre-click midpoint wake dropped) queued 03:11, not on main at
    04:4x (lead reports lands). b56 (= fallback) rp40: 35/42 (b55 34): 2p5-off fixed; -hover-line-middle-then-end-
    above-it, -midpoint-wake-added-point-undo-steps, -second-line-reuses-point s26 still add a point: line 2's
    midpoint (id 5) is woken between steps 17 and 24 (dump wokenMids [2,5] at s24): the jump from line 2's end to line
    1's midpoint passes ~4.5 px from line 2's midpoint (a Midpoint snap in passing if our replay steps the move; live
    "moves": 1); then the end 7.5 px off its level levels (see the reach edge below). Check how 18:59 matched (harness
    moves?) before changing the wake. rp45 on b56 + b57 build + rp46 (22 hms1215 none/line a-f seeds) chained (local
    task; vibe2 ~/tmp/skasm/rp45.log, rp46.log). Replay scripts now in vibe2 ~/agents/skasm-keep (rp.sh NAME seeds...;
    rp40.sh, rp41.sh, rp46.sh): ~/tmp/skasm prunes scripts after 12 h (rp40.sh/rp41.sh were lost 04:1x; rp41 never ran).
  - COMMITTED, not queued: 7a96d1ac89 a circle's rim on a straight model edge's line in the plane (off the edge too,
    within 6 px of the touch point, as the hovered-edge rule) is TANGENT (psui (g), live hms1215-none-c/-line-c s35);
    model_line_tangent() after infer in pointer_move and reinfer; unit test a_circle_rim_on_a_model_edges_line_is_
    tangent_to_it_as_live_hms1215. t91 Mac: clippy clean, scene 461 ok, psui lib 1258/1 (the failing
    a_part_corner_at_the_origin_clicked_into_merge_scope_is_the_origins fails on main too: lead's mac-watch 01:36,
    02:43). Land after rp46 shows none-c/line-c s35 TANGENT and none-a/b, line-a/b unchanged.
  - psui 05:0x: woken point/vertex glow missing under Line = draw (nothing reads `woken` / `woken_point`): told psui.
  - live2 hms1215 d/e/f landed (index.md rows): spline (37.5,-25) preselects the end handle; tip preselects under Line
    unselected; Trim lights the whole spline from curve/fit point/tip, the end only itself; Offset: the end lights the
    end-handle segment; dimension doesn't light under Line; drag targets light like Line hover. Replay (rp46 has
    none/line d-f; dim/trim/offset d-f next), behaviour diffs mine, look diffs to psui.
  - Reach edge (rp45 a/b/c/d series, 18 seeds): the end is 7.4998-7.5005 px (4-decimal live data) off the woken
    midpoint's level; live free, ours levels. The Origin case (ev1214-session-hover-on-selected s29) took HORIZONTAL at
    7.4997 px above the level. A plain <= 7.5 fits both; ours may measure a hair under 7.5 from our view's mm/px. Check
    our screen metric's px size vs live 0.275365 before any change; don't fit 0.0005 px.
  - REAL FIX (after): live2 00:47 rule (relay live2-c153-0750.md): a midpoint wakes when the LINE is preselected,
    points only when themselves preselected (our 7.5 px snap box: OK), ends never. Live's line pick doesn't fit one
    distance: 2p5-off rested 4 s 2.5 px off line 1 (slope 20 deg) with hover []; the grid woke at 2.8 px, not 3.7
    (line 2, 58 deg). Don't land a guess.
  - Older diffs: line-end-on-line-middle s17 and sk547-line-rubber-hover-mid s28 (live MIDPOINT snap, ours aligns
    with line 1's start), below-profile s47 TANGENT vs PERPENDICULAR.
  - LANDING (lead 23:3x): skasm-mac = the 5ea25aa9 stack + 50ad07c114 + a new commit (midpoint-only wake, perp-c,
    drw431, dr454, tx161) = 9b0b641a0a, land.sh from skasm-mac 12-16 00:0x (folds the failing 5ea25aa9): QUEUED 5c5f4ff8 (6 commits).
    t86-t89 clean (psui full lib, drawing, scene sketch_mode, clippy); a pasted text alone keeps `pasted` (reads its 5
    lines, live tx161 s36); the glyph test's centre is whole-pixel down now (the unlit wrapper is a pixel short only right).
    New commit: (1) the woken line's ENDS are out again (woken_mid_ends removed; lead: "midpoint only, as before"):
    s47 levels with the construction line's MIDPOINT (point + MIDPOINT + HORIZONTAL), walk-40ms with nothing; the
    grid's "on the line" stop levels with line 2's start: open, the grid test no longer asserts it. Lead asked live2
    for a walk-vs-stop probe on the ends: implement a split only if ONE rule matches grid, s47 and walk-40ms.
    (2) glyph reach: GLYPH_HOLD_MARGIN gone; 5 px above/left/below, 4 right fresh, 5 all round once lit (live2
    ev1215-zprobe-perp-c 4 takes f5e6985b: 534 selects coming from the right or sliding down, 535 never).
    (3) drw431: the frame line is an invisible first pick that holds the Dimension tool: nothing previews, nothing adds
    or places after it (12-15 reads/reads2: the edge after it reads nothing; 12-06's 7.740 doesn't repeat).
    (4) dr454: the hole-table origin isn't read as selected once OK starts placing. (5) tx161: a paste of texts alone
    keeps the tool (no Transform), pasted pieces stay selected.
  - b54 replays (vibe2 ~/tmp/skasm/rp4N; sc4N scenario dirs; rp4N.sh): rp43 7/12 (fixed since: perp-c from-right,
    drw431 x3, tx161), rp42 0/4 (dr454 x2 fixed since; ea167 x2 open), rp41 32/45 (s47 x7, walk-40ms x2 (ends: now out),
    arc tangent x4 open). rp40 (midpoint 29 + 13) and rp44 (dt157 x4, Offset click-space x6, hexagon t1, loft re-take
    50f16e96, hms1215-line x6) wait on vibe2's slot (local waiter task; rp44 follows RP40-DONE). After the land: build
    b55 (bNN.sh = b54.sh relabelled, NOSHAPE_RB_HOST=vibe2) and rerun rp43/rp42/rp41/rp44.
  - OPEN, next in order: (a) s47 (live: TANGENT to the circle (15.15,10.05) r 4.75 + HORIZONTAL with a point at the
    construction line's midpoint (47.6382,3.0979); ours aligns elsewhere). (b) arc-tangent takes ev1215-sketch-line-
    tangent-from-outside-arc-{upper,lower} s26: live 3 entities / ours 2 (live: the start is also HORIZONTAL with the
    arc's midpoint, y 0.1377: a point entity). (c) ea167 Trim at (-14.2,5.74): live deletes the whole elliptical arc and
    KEEPS its end points as points (-20.10,0), (0,8.12) (line-first: only (-20.10,0)); ours deletes them too.
    (d) lead 21:4x (seeds 91bff1a4, 97932d9f): dt157 corner drag keeps the rect's ANGLE and the corner OPPOSITE the
    dragged one (dt157: B dragged with A pinned adjacent turns about A); Offset 19:19: a lone circle (construction or
    plain) offsets; the polygon's construction circle pick -> no offset; made plain -> the pick takes a hexagon edge,
    preview, click still no offset; a circle preselected when Offset starts is toggled OFF by the pick.
    (e) hms1215-line matrix (b5db7a15, live/skasm/sketch-hover-matrix-1215/index.md): L clears the selection; a woken
    point keeps its hover colour + preselection off it (JFE,IB); dashed alignment from a woken sketch point 20-30 mm
    level with the pointer, none from a model vertex; Line hover glow 11 px (5 px with no tool). Same index, 9e3942a2
    (Dimension/Trim/Offset): Dimension clears a prior selection; every curve, point, centre, model edge and vertex
    preselects. Trim keeps a prior line/arc/circle/point (not a line end or centre); hovering it under Trim drops it;
    a lone line's middle, centres, the point, model edges/vertices never light. Offset: a prior line/arc/circle starts
    the offset at once (preview copy); a line end preselects its line, a model vertex its edge; centres/points never.
    Preselection under a tool 7-27 ms after the last move (52-161 ms with none). (f) loft re-take
    (50f16e96): circle on Plane 1 at its (0,0), COINCIDENT with the projected origin, r 4.957.
    (g) psui FYI: hms1215-none-c--t1 s36 (main e64743a054): sketch on the block top, block (30,45)-(70,65); Circle
    centre (20,25), rim (30,25): live [HORIZONTAL, TANGENT], ours [HORIZONTAL]: the rim on the edge x=30's extension
    below its 45..65 span makes the circle TANGENT to the model edge (its line?). 91 states left in the seed.
  - Hexagon: s101 spline end-handle drag asked live2 (REQUESTS 12-15 21:08: fit points after the drag); s134 answered
    in (d). L2EE: rp30 (4 seeds) once the stack lands, then close TICKETS row 85. Row 48 (5 line2-end-then-start-*) and
    row 873 wait on live2.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
