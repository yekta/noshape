# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 08:3x UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 12-13 14:59 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - 12-15 08:3x (NEWEST): fb08170e43 LANDED (circle 4.6 px + phone test). ddce8d6f QUEUED (Escape/Zoom-window fix +
    TICKETS: CIRCLE-AFTER-SECOND-CLICK and CIRCLE-SNAP-REACH fixed, to verify). skasm-mac LOCAL WIP 01703dc08e on top
    (NOT queued): (1) inference.rs chain-corner PERPENDICULAR (anchor_point Line arm): end within
    CHAIN_PERPENDICULAR_REACH_PX 9 of square at any length (live2 zz edge: L200 8 px yes, 10/13/16 no; L100 3/5/8 yes);
    unit test a_chain_corner_is_square_within_9_px_of_the_end_at_any_length. (2) midpoint zone = box in the curve's
    frame, MIDPOINT_ALONG 8.5 / MIDPOINT_ACROSS 7.5 px (was a 7.2 px screen square): fits snaps matrix 9 yes/10 no along
    (0.45,0.89), dfa656 7.2 across yes, ev1213 above-it pass 8.3 across no, sk28 5.9 yes, zz2 crossings 7.5 along wake,
    15/30/60 don't (zz2 controls in; lead: rule must fit both). Test a_lines_middle_reaches_8p5_px_along_it_and_7p5_across;
    snap_matrix row reach/line-midpoint now snaps 9 / not 10. t44 (Mac): sketch lib 59 ok; snaps matrix 65/67: rows
    moved "reach/line-midpoint/near-a-crossing" (6 snaps / 7.5 not straight up (0,1) = ALONG a vertical line: 7.5 now
    takes under 8.5 along; the crossing line at y=10.1 matters: maybe the midpoint loses to the crossing's on-curve point
    there; check the row's comment, live sketch-gaps 1a) and "combo/perpendicular+line/along" (chain perp along PERP_LINE,
    snaps 5.5 / not 9: now 9 px still PERPENDICULAR; live said not 9 there, so the band is 8 < r <= 9 or the combo is
    different (the end also COINCIDENT on the line): fit both, maybe reach 8.5). NEXT: fix those 2 rows, rerun t43-style
    (sketch, scene, psui `-- sketch snap`), then rp20 (vibe2 slot, queued: phone-stand, hover-state-matrix, 7 zz seeds
    from ~/tmp/skasm/zz) with a REBUILT binary (b41.sh via NOSHAPE_RB_HOST=vibe2) + ev1213 hover seeds + zz2 seeds
    (/root/live2-scratch/l24/rt/sc|out/zz2-line-mid-wake-*), then land.
    Replays: rp16 running (session seeds = (s)), rp17 (31-seed rescore 163-200 / USE-PROJECT), rp18 (11 open-row seeds:
    used22-*, sc183/sc181, dt157, te455, dm455, drw431, ea167-trim, ev1212-line-dimension-then-escape) queued on vibe2.
    rp19: used22-equal-to-used now MATCH; used22-upstream-follow s53 live reader lists old 20 mm used lines (asked live2 (uf)).
    live2 asked: (jj3) spline end-handle tip reach (live picks KFkC 8.3-9.2 px off the tip over a curve 6.8 px away; ours
    picks the curve, 8 px point square); (aa3) lone used line + Dimension: us189/us201 (edge off the plane) none, used22
    (in plane) LINEAR 40 box: controls asked; (uf). (ll) SETTLED (lead 08:3x): live picks the y=0 edge 5/5, DISTANCE
    15.30, as ours: no change, take live2's re-record. (jj) KFkC = handle, lights Construction; spline alone doesn't.
    DEPTH-2021 dr454-hole-table: seed lacks an OK click (live clicked off-script, 83-89 s step): noted in TICKETS (WIP
    commit), needs live2 seed+take fix.
  - 12-15 07:3x: b8091984 (circle-centre 4.6 px + phone test) CHECKING in the land queue (069d2329 failed
    ops e2e a_closed_polylines_last_side_* on the withdrawn closing rule). skasm-mac has LOCAL commit 6138499822 (NOT
    queued): Escape with Zoom to window armed drops the sketch tool first, also with the Sketch dialog focused (sketch.rs
    capture Cancel: zoom_first only with Tool::Select; test escape_after_the_tool_keys_keeps_the_sketch +dialog case;
    Mac psui escape 18 green, clippy clean) + TICKETS (ESCAPE-AFTER-KEYS and CIRCLE-AFTER-SECOND-CLICK fixed, to
    verify). Queue it (land.sh from skasm-mac) once b8091984 has landed. Replays on vibe2 binary 07:23 (= 6138499822,
    midpoint 7.2): rp16 = keys-sequence-2 + 11 sketch sessions (~/tmp/skasm/rp16, log rp16.log; local watcher task
    waits for RP16-DONE), rp17 = 31 seeds rescoring SKETCH-CONSTRAINT-PICKS-163-200 + SKETCH-USE-PROJECT-162-197
    (rp17.log); both via slot, detached. rp13 (6.5 midpoint binary): 11/15 hover seeds match, ss-equal-two-circles
    MATCH, rp14 near-centre circle MATCH; (m) hover-state-matrix MATCH (rp10). live2 answers: (zz) perpendicular
    reach is wider, not a hold (>= 6 px at 200 px; edge takes 8/10/13/16 px at 200, 3/5/8 at 100 pending; ours
    DIRECTION_REACH_PX2 360/len, inference.rs ~527 shared with H/V: fix only chain-perpendicular when data lands).
    (zz2) a pass 3-7 px off a middle wakes it (HORIZONTAL + MIDPOINT), BUT control takes (15/30/60 px) pending:
    wait before any rule. Asked live2: (jj) is KFkC the spline or a handle (spline has end derivatives; plain spline
    clicks in cq173-spline-q/sketch-hover-spline-states stay off); (ll) why (28,0) edge isn't picked but x=40 is;
    live2's sel.js CLEARS the selection (probe s20/s101 diffs are artefacts). Next: queue 6138499822, read rp16/rp17,
    fold live2 answers (zz edge, zz2 control, jj, ll, yy trim-spline refs), close CIRCLE-SNAP-REACH after b8091984.
  - 12-15 07:0x: 069d2329 WITHDRAWN: its chain_on_origin + closing H/V rules misread phone-stand s16 (live
    DOES take VERTICAL with the Origin there: (0, 9.68)). Requeued from skasm-mac as b8091984 = circle-centre 4.6 px
    rule + phone test with live's counts (s14-17 (H,V,P) = (2,1,1) (2,1,2) (3,2,2) (3,2,2)); Mac scene 487 green.
    Midpoint reach stays 7.2 (box): hover seeds refuse a WALK pass at (-7,-4.5) px (pixel centre) but live takes a
    rest at 8.05 box (snaps matrix 9 px along) and dfa656df68 (6.9-7.4): no reach fits -> waking by a pass differs;
    live2 asked (zz2) for a midpoint-wake probe. Phone s15: live holds PERPENDICULAR 4.6 px off at 200 px (ours
    DIRECTION_REACH 360/len = 1.8): live2 asked (zz) hold vs reach. rp13 (vibe2 ~/tmp/skasm/rp13, log rp13.log,
    slot): 15 hover seeds + phone + ss-sketch-equal-two-circles + sk28, binary built 06:35 WITH a 6.5 midpoint
    reach (experiment, not committed); rp10 (rp1110.log) also runs on that binary. Next: rp13/rp10 results, live2
    (zz)/(zz2)/(yy) answers, then (m), (s).
  - 12-15 06:3x: LANDED d6bb838d as a22f2d32 (KEYS + cutoff/tile press + s84 + midpoint 7.2 + ops fix:
    sketch_offset on 2 chains errs "Can only offset a single chain at once.", filleted-face e2e offsets the outline
    alone + TICKETS dups folded). QUEUED 069d2329 (960ec68892): a Line chain started on the Origin aligns with it no
    more (chain_on_origin; phone-stand s16); a line ended on a point plumb/level with its start takes VERTICAL /
    HORIZONTAL unless its start already is with a point there (s17; psui bracket test); Circle rim < 4.6 px from a
    centre taken from a point makes no circle ((ii) probe + 2p1-left; 4.6 = between live 4.1 none / 5.1 one). Mac:
    scene 487, psui sketch 1184 green. rp11 (vibe2 ~/tmp/skasm/rp11): r1, showcons t1-t3, over-constrained, sketch-
    dimension-edit, far-line hover MATCH; 9 hover seeds still 4 vs 3 entities at s26: ours snaps line 2's Midpoint at
    box (-7.5,-4) px on the walk (snap-trace) -> point+MIDPOINT+HORIZONTAL; the 02:28 binary may predate 7.2, or the
    app's cursor is the pixel centre (7.0 px): rp12 running (vibe2 rebuild + hover 3-right + phone-stand, task log
    ~/tmp/skasm/b39.log, out vibe2 ~/tmp/skasm/rp12). If rp12 still snaps: midpoint box reach must be < 7.0 and >
    5.9 (sk28 woken) -> try 6.5/7.5. Detached on vibe2: ~/tmp/skasm/rp1110.sh (log ~/tmp/skasm/rp1110.log; rp11 done,
    rp10 waits for the slot, uses vibe2's ~/agents/skasm-mac binary = rp12's fresh build): read rp10 for (jj) spline
    -> Construction lit (ours lights only all-construction selections), (ll) model edge (28,0) no pick in live (but
    live DOES pick the block's x=40 edge in circle-centre-to-model-edge: don't blanket), offset-pick-hexagon, (mm),
    phone-stand. CIRCLE-SNAP-REACH: all open cases covered (rim-1-off-edge in apply_external_snap; 2p1 now) -> close
    the row after rp10. Equal 2 circles: live2's ss-sketch-equal-two-circles (r 5.196 both) not on main yet: replay
    when it lands (first pick drives, as ev1211). (kk) trim-spline refs: live2 answers as (yy) after its compaction.
    Then (m) hover-state-matrix, (s).
  - 12-15 03:05: skasm-mac = 871312cd2d (KEYS, queued earlier, not yet landed) + 5f7a498868 (local, NOT
    queued): Dimension placement with picks and Show constraints ON is a tile press on the tile itself (scene tool_down
    + psui glyph mouse_down: placing_dimension() ignores the margin), cutoff withdrawn (no code cutoff existed);
    solver Analysis.over: a solve reusing the drag-kept analysis keeps a redundant dimension Overconstrained
    (over-constrained s84 MATCHES in rp9); inference in_mid: a midpoint reaches 7.2 px on screen (hover seeds
    s24 walk 7.5 px off, sk28 5.9 woken); ui_script walk moves floored to whole pixels; r1 seed pins
    show_constraints true (live2 d5a5e45ffb didn't pin r1). Mac t30 GREEN (clippy; model-core 158, scene 485,
    sketch 58/242, psui 1242). NEXT: read rp11 (vibe2 ~/tmp/skasm/rp11, log ~/tmp/skasm/rp11.log: r1, showcons
    t1-t3, over-constrained, 10 hover seeds, sk28, sketch-dimension-edit); if green-ish run land.sh from skasm-mac
    (folds the KEYS job). Then rp10 (~/tmp/skasm/rp10.sh: live2 probes (ii)-(mm) + hover-state-matrix (m)).
    Open: (jj) spline click lights Construction (KFkC: check ours' selection at session-sketch-2 s97 in rp10);
    (kk) trim-spline live adds trimCoi+startSnap+endSnap but the probe has no point refs: ask live2 for refs;
    (ll) model edge (28,0) no pick in live; (mm) end onto middle: MIDPOINT only (check rp10);
    cn180/cn195/sk35/sk28 step 1 'Sketch plane' field ok vs ours error = recording era (pre 12-11 takes), not
    behaviour. Lead 12-15 03:0x adds: (a) bracket-variables s195 '#hole' = already handled by the seed's ours
    override (type "hole": Playwright sends '#' unshifted, ours reads it as the Left view key), in 871312cd2d;
    (b) phone-stand s15-17: live PERPENDICULAR, ours VERTICAL (not started).
  - 12-15 00:5x: the 12-15 00:12 block's uncommitted work is COMMITTED + QUEUED (one commit d370962eb4-ish
    on origin/main, KEYS TICKETS row deduped into qa's row [x]); t26 green: clippy, scene 484, sketch 57+241, psui 1241;
    the hover hypothesis assert PASSED in scene (the replay's walk differs from the test's), kept. The 10-stack had
    landed already. rp8 done (vibe2 ~/tmp/skasm/rp8, log ~/tmp/skasm/rp8.log): read it first.
    NEW TOP OF QUEUE (lead, DECISIONS d31007f52e reverses 2425ed3499): REMOVE the Dimension "no dimension within 29 px"
    cutoff: it was a hit on the line's constraint tile (Show constraints ON on the main account). With it OFF (default)
    live places at 10-44 px, 3/3 takes (ev1214-probe-dim-cutoff-showcons-t1..t3, queued d7d68a33); with Show
    constraints on, a placement over a tile hits the tile as live. The r1 seed (08:27) was recorded with it ON.
    Then: rp6 over-constrained s84, (jj) Construction lit on a spline selection, (kk) trim-spline 3rd COINCIDENT,
    below-profile s25 missing-span tangent, still-duplicate TICKETS rows HOVER-WOKEN + DRAG-END (2 each on main).
  - 12-15 00:12: skasm-mac has UNCOMMITTED on top of the queued 10 (rebased on 97581a69e4):
    KEYS-WITH-SELECTION (1)-(3) coded + tests (equal_mover circle rule; Offset preselection one_chain toast; tool_down
    clears line_ends; Escape out of Offset clears the selection like Mirror; equal_changes_the_bigger test: circles
    small-first only); circle rim takes an edge-MIDPOINT snap as TANGENT (apply_external_snap; rim-1-off-model-edge);
    Fillet: a point clicked with a curve picked joins the selection, no preview (corner_click; fillet-glyph-tile-r1
    s24); bracket seed '#hole' steps get "ours" type "hole" (live's runner sends '#' unshifted; ours binds '#' = Left
    view); TICKETS KEYS row [x] + CIRCLE-SNAP note. ALSO a hypothesis assert in a_line_left_from_its_end_doesnt_wake
    (constraints count 1: no MIDPOINT with line 2's middle): EXPECTED TO FAIL -> drop it before committing unless fixed.
    t25 (Mac) green before the rim/fillet/assert edits: clippy, scene 483, sketch 57+241, psui 1241. t26 (Mac,
    ~/tmp/skasm/t26.log) runs with them. NEXT: if t26 green (minus the assert) commit (yekta), rebase non-interactively
    on origin/main, DEDUPE TICKETS (main has 2 rows each of HOVER-WOKEN-START-INFERENCE and DRAG-END-AND-MODEL-EDGE-DIM:
    merge into one), read diff --stat, requeue land.sh from skasm-mac. rp8 (vibe2 ~/tmp/skasm/rp8, 36 seeds incl. the 10
    hover seeds, key seeds, bracket, rim-1-off; NOSHAPE_SNAP_TRACE=1) running at handoff.
    Replays read: rp5 bracket: ours shows "A constraint must involve..." (answer to the lead: yes); diff was the '#'
    view (fixed by override). rp6 3/4: over-constrained s84: dragging the right line clears ours' "Sketch could not be
    solved." + titleState ok (update_conflicts sees report solved after the drag), live keeps error; geometry same:
    needs a model-level test of the drag's re-solve with a redundant 40. rp7: both rclick seeds MATCH; fillet-glyph s24
    fixed above; below-profile-hover s25: ours' circle rim TANGENT to the arc's missing span 3.3 px off (live none; but
    tc586 live tangent on a missing span at 0 px: reach on missing span smaller? no guess); session-sketch-2 s97.
    live2 probes (seeds queued 2529220e, not on main at 00:10): (ii) circle-centre-2p1: live no circle, ours right.
    (jj) s97: a spline selected with no tool lights Construction (recorder tool='Construction'); a line doesn't
    (ev1214-probe-construction-after-spline-click); s125 Offset at (-20,-20) picks the hexagon's right line, no offset
    (-offset-pick-hexagon). (kk) trim-spline: live drops startSnap, adds trimCoi + startSnap + endSnap (2->4); ours
    2->3: find which ours lacks (tools.rs trim_near/apply_interval). (ll) model edge click at (28,0) picks nothing.
    (mm) a line end DROPPED on line 2's middle: MIDPOINT only (not our walk-wake case; the hover-start seeds still need
    a probe of the walk past a short line's middle at ~7 px).
  - 12-14 22:20: skasm-mac stack of 10 QUEUED with land.sh (fold of the WIPs; js_scans_as_live
    dropped per DECISIONS 42ca3ca1fe; rmenu.js -> rclick (10,13) overrides in the two rclick seeds). Green at the rebased
    stack: clippy, scene 481, sketch 57+241, psui 1241 (Mac t23). Replays rp3b (vibe2 ~/tmp/skasm/rp3): drag 1p5/2p5,
    circle-centre-to-model-edge, arc-dimension-type-enter, hover-state-matrix 367/367 match. Open: trim-spline s47
    (geometry/derivatives exact; live 4 COINCIDENT vs ours 3, which one unknown: no guess); line-to-model-edge s18
    (live's edge click picks nothing); above-it s26 (midpoint wake on walk); session-hover-on-selected s35;
    session-boolean s60; session-sketch-2 s97: live Construction on a spline click (13 other seeds: None; one-off,
    report to lead, needs a probe) and s125 Offset picks JF1 in live (a selection id; what it is unknown, probe).
    Pending runs (vibe2 slot, behind a bool gate): rp4 (~/tmp/skasm/rp4.sh, the rp2 43-seed set: check the toolbar
    seeds after the ends' VERTICAL), rp5 (bracket-variables, now on main as 6fc4252c18: check '#hole' typed as
    shortcuts -> Equal -> Enter "A constraint must involve something from the sketch."), rp6 (sessions p+s: over-
    constrained, driven-dimension, dimension-angle-radius, -distance-edit).
    NEXT (qa P3 EV1212-SKETCH-KEYS-WITH-SELECTION, traced, not coded): (1) equal_mover for two circles: the FIRST
    pick kept unless its centre is held (Origin/fixed) and the other's isn't (fits sk35, ev1211, cn180, cn195,
    cc206, key-e); lines keep bigger-changes. (2) apply_preselection Offset: curves not one chain -> toast "Can only
    offset a single chain at once.", selection kept, no pending (two-lines-select-then-key-o). (3) tool_down: a press
    outside the Line tool clears line_ends (q-then-new-line; toolbar-off none; escape-twice keeps). Then qa P2
    CIRCLE-SNAP-REACH drag 1p5 outside rim, sessions (p)/(s) from rp6, (k). live2's 8c42968d converts the 3 js seeds
    to plain steps (relay live2-c153-0750.md "added 22:0x"): replay them. HELD: "Dimension ignores a clicked line in
    the oblique view" drift (lead: don't port yet).
  - 12-14 16:5x: skasm-mac local, NOT queued: + 6a33ea47bc (left_end only on a walk <= 15 px: the snaps
    matrix jumps from the setup line's end to its middle; trim_at reach 6.5 px; sketch inference band edge slack 1e-9:
    live takes HORIZONTAL at exactly 7.5 px, EV1212 two-crossing s9 + session-hover-on-selected s29) + e0ae1f5fbb (qa P3
    ARC-RADIUS-DIM-SOLVE-SHIFT: scale_for_edit's box leaves arc/circle centres out, takes curve extents). Sketch 241 +
    scene 478 + psui 1234 green at e0ae (Mac t5-t7). Replay rp2 (vibe2 ~/tmp/skasm/rp2, ~/tmp/skasm/rp2-cmp.txt):
    25/39 (was 18); two-crossing matches. Open: rpcons toolbar solve geometry at s39/40 (6 seeds), rclick-menu seeds (js),
    trim-spline (seed s29 is a js scan12click; ours trims with an extra cut -> 2 bad pieces; scene test now draws the
    spline with the Spline tool, uncommitted, running), hover 1p75 L/R (ours wakes line 2's short-line midpoint passing
    7.2 px from it on the walk; live doesn't: harness path or mid square?), 1p5-above, circle rim/model edge, 2p1,
    placement-distance s50 focus. Not yet replayed: then-end-above-it (qa l2c04), session-hover-on-selected,
    session-boolean, session-sketch-2, qa P2 DRAG-END-AND-MODEL-EDGE-DIM (4 seeds e22843bc1f). Queue after: (m)
    ev1214-sketch-hover-state-matrix (landed), (p) over-constrained 8abd6fb0, js-step seeds -> ours overrides
    (DECISIONS 42ca3ca1fe; drop 3d30c3268a js_scans_as_live then; non-mapping list to live2), P3 arc done.
  - 12-14 13:36 (context cap): skasm-mac local stack grows: 36fed9c589 + f3e4be972d (WIP, fold before landing):
    left_end (a line isn't woken by a walk off its own end, only while clicks are empty; also when the last cursor was on
    the end: the app's Escape leaves no hover); same-way VERTICAL skipped when either new point already has a point
    VERTICAL (rpcons toolbar 11 seeds + placement-distance setup); constraint_glyphs empty in Tool::Fillet (d551dcb6b5);
    circle centre alone + Delete keeps the circle (qa P2 DELETE-CIRCLE-CENTER); u with only own non-used curves selected
    -> USE_NOT_PROJECTED, selection cleared, no tool (qa P3 KEY-U-OWN); tests for each. A "was_on" point-wake block was
    tried and dropped (broke 2abf6100 + 7799c1fec6: live wakes the end point on the glide, not the line).
    Test run t3 (~/tmp/skasm/t3.log) in flight: earlier run had scene 476/477 (new trim_takes_a_splines_part... panics,
    see backtrace in t3) and snaps matrix line/from-a-line/perpendicular/150,300 moved (fixed by clicks.is_empty()).
    Two scene tests to drive open diffs: a_plumb_end_7p4_px_off_the_origins_level (EV1212 two-crossing s9, ours 7.4 px
    no HORIZONTAL) and the spline trim (ours no hover/trim at 6.05 px; check meets_nothing / psui trim_pick_at).
    NEXT: t3 green -> app build (Mac) -> 39-seed replay via vibe2 slot -> land stack (fold WIPs, reword e16fcc02d4,
    3698cca994) + TICKETS (2 qa P2 + 2 new qa rows). Then: rpnext diffs left (1p5-above: live's start levels with line 2's
    end woken by the hover glide 236 px away; circle rim tangent to model edge = new inference; 2p1 needs live2 sweep),
    psui r11 p2 relays (session-boolean s59 circle dragged (0,0)->(8,0) live +TANGENT; session-hover-on-selected s29 line
    on Front (50,2)-(70,2) live +HORIZONTAL, likely same as EV1212 missing HORIZONTAL), then session (k) 917bbff2
    ev1214-session-sketch-2 (Slot needs a curve, split buttons rename to last tool, Offset pick+Enter 5 mm / click clears,
    spline still selected: Construction active, c draws construction circle).
  - 12-14 09:52 (context cap): skasm-mac rebased on origin/main (09:4x), local, NOT queued, in order:
    644e5151b3 ellipse Trim test; a4f15bb0b2 corner drag snap; 02043669de model_edge_at nearest; f19ccafe22 Perpendicular
    reach past a line's end 20.2 px (fillet-separate-lines s18); 3d30c3268a run.py js_scans_as_live (a js step with
    js.hit.p -> click/hover at that px; test_compare); 60b891eca5 fillet/chamfer (second corner that can't take R:
    selected silently, Enter makes the rest + FILLET_INVALID message, no box; smooth line-arc joint: picked, Enter
    nothing (Sketch::smooth_corner); line+arc chamfer, arc end at chord d); e16fcc02d4 "WIP nearer model edge
    (unverified)" = psui unhovered_snap `nearer` + test (debug prints REMOVED): reword/fold once the replay confirms;
    bf1008d50a a line isn't woken by a move off its own end point (qa P2 EV1213-SKETCH-HOVER-WOKEN-START-INFERENCE
    1p75-right + draw-far; test fails without). Scene 472 + psui 1233 + sketch pass, clippy clean (Mac, before bf10).
    UNCOMMITTED: inference.rs test a_plumb_end_7p5_px_off_the_origins_level_takes_it (passes w/o change: qa P2
    EV1212-SKETCH-FIRST-LINE-MISSING-HORIZONTAL two-crossing-lines s9 live end snaps to the origin level 7.5 px away,
    ours 2.0652; the sketch crate does it, so the app's ctx differs: read the replay's UI-DUMP step 9).
    RUNNING (local task, log ~/tmp/skasm/rpnext-run.log): waits for rpdbg (~/tmp/skasm/rpdbg-run.log, DRAG-SNAP lines
    from the old debug binary b207 for the 2 corner seeds), then builds b208 on vibex9 and runs ~/tmp/skasm/rpnext.sh
    (39 seeds: rpcons 16 + placement-distance + 4 hover-first-line-start + 6 fillet diffs + 2 js hover seeds +
    two-crossing-lines + 2 corner + 7 circle seeds; output vibex9 ~/tmp/skasm/rpnext). rpcirc's own run was dropped
    (folded in). Fillet replay 11/17 before these fixes.
    TODO: (1) live2 glyph answer (relay file): in the Fillet tool live draws NO constraint glyph tiles: hide glyphs
    and their hold margin while Fillet is on (two-sides-click s22; seed ev1214-sketch-fillet-glyph-tile-r1, lands with
    live2's batch); picked line band +-4 px, 11 px nearest a corner go to the point. (2) hover 1p5-above-its-y: live's
    start aligns with the LAST line's end 236 px away (7 px off level) - LAST_LINE_END_PX 15 limit is refuted there,
    but unlimited breaks 4 scene tests (2abf6100, tool-off-on, strokes, 8c9300b7b7): find what differs (dump).
    (3) flange session: live's Undo button is off whenever ANY dialog opens (sketch edit, Extrude, Pattern, Fillet,
    Chamfer) until its first change; ours = doc can_undo (app-core doc_model / ui_script "undo"): cross-dialog, tell
    the lead who owns it. (4) then land the stack (squash WIP), TICKETS rows for the two qa P2s.
  - 12-14 09:00 (context cap): 88e3df3482 LANDED. skasm-mac rebased on main, local NOT queued:
    24815d49ba ellipse Trim test; 13e24cb242 corner drag snap + psui test a_line_end_dragged_near_a_model_corner
    (fails without; scene 468 + psui 1231 pass, clippy clean); 39c22ce5a5 model_edge_at nearest on screen + test.
    UNCOMMITTED (diagnosis): psui sketch.rs unhovered_snap `nearer` (hovered GPU edge vs plane_edge_snap: the plane one
    if a different edge >1 px nearer on screen: the APP path of face 2p5, model_edge_at isn't used there); test
    a_level_line_end_dragged... (slow_sketch); TEMP debug prints DRAG-SNAP/DRAG-UP + cursor_dbg/drag_snap_dbg (REMOVE
    before commit). rp62 with 13e24cb242+39c22ce5a5 in the app: still drag-corner 39.167 and 2p5 40.0 (tests pass,
    app doesn't). Debug build b207 + `~/tmp/skasm/rpdbg.sh` (2 seeds, output ~/tmp/skasm/rpdbg-run.log, task log
    vibex9 ~/tmp/skasm/rpdbg) queued: read DRAG-SNAP lines to see why the corner isn't taken.
    Queued on vibex9 (chain ~/tmp/skasm/chain207.log): rpfillet.sh (17 fillet/chamfer/trim seeds incl. 10b6eccf) then
    rpcirc.sh (qa P2 EV1213-SKETCH-CIRCLE-SNAP-REACH 74dbf4e4b5, 7 seeds). Circle analysis: line-end rim TANGENT
    diffs were fixed by c852e58abf after qa's green; 1p7-right: live doesn't snap the centre at 6.7 px with it LEFT of
    the pointer (our 6 px left reach should hold: why ours snaps = check dump); 2p1-left: live makes NO circle with the
    rim 4.1 px from the centre, makes one at 5.1 px (1p7-left): min radius between, needs a live2 sweep before
    porting; face rim-1-off-model-edge: live lights the edge (2 px) and pulls r to tangency, ours no snap.
    Fillet key timing checked: typed "2" 1.5 s after the click, no field focused in live (no box before Enter: port
    as is); 2 corners + Enter fillets only the first in live (clicks 2 s apart: not timing; conflicts with
    sketch-tools-1123 "another corner adds its own": treat as live shortcoming unless the lead rules otherwise).
    After: ~/tmp/skasm/rpcons.sh (16 seeds: 09bd4a5f constraint toolbar/rclick, 364d0f99 undo, fbccbbf3 dimension
    box: run once both on main). Lead ruling: Ctrl+Shift+Z stays redo in sketches. Read
    /root/lead-scratch/relay/live2-c153-0750.md (c152 dim-box claim void -> fbccbbf3; undo disabled in sketch edit
    in the flange session; the no-hover Dimension pick not ported).
  - 12-14 04:50 (context cap,): 88e3df3482 QUEUED (lead reports). skasm-mac local, NOT queued: afa428c847 test
    ellipse far-part Trim (live2 15900c7f; passes) + UNCOMMITTED corner drag snap (psui sketch.rs drag move:
    plane_vertex_snap before model_edge_at; release takes ExternalSnap::Vertex too; scene set_drag_external accepts
    Vertex, drop_onto_external Vertex -> Drop::Merge). App build b204 on vibex9 was running (~/tmp/skasm/b204.log);
    then `ssh vibex9 bash -s < ~/tmp/skasm/rpface.sh` (9 face seeds). Needs: drag-line-end-near-model-corner -> (40,30)
    COINCIDENT; then scene/psui tests (a test for the corner drop), clippy, commit, land.
    rp62 (vibex9, 04:4x): all 39 match; face seeds 5/9. Open face diffs: (a) line-start-2p5-off-model-corner: live takes
    the TOP edge (3.55 px on screen) and ours the RIGHT edge (4.88 px): the hovered model edge is chosen by depth/order,
    not screen distance (face map fit: screen = x*(3.157,0.910) + y*(1.811,-1.568) + (1082.2,487.4)); corner reach
    already right (2.0 = 7.0 px box in, 2.5 = 8.8 out). (b) dimension-circle-centre-to-model-edge s25 radius live
    3.73 / ours 4.96; (c) dimension-line-to-model-edge s18 selection live 0 / ours 2. live2 answered: 'r' is always
    Centre point rect, 'g' Corner (= ours); stepped/jump circle Offset takes confirm 88e3df3482.
    NEXT after that: live2 sketch FILLET seeds (be0c2190, 26a2360f; 12 seeds, lead relay): corner fillet r 5 + RADIUS
    dimension, a point kept at the old corner; 2 sides or 2 separate lines fillet (trimmed/extended); radius typed
    before Enter ignored, after Enter applies as its own undo step; preselection/box selection dropped when the tool
    opens; 2 clicked corners + Enter fillets only the first; Escape before Enter keeps nothing; tangent line-arc joint
    no fillet. CHECK the seeds' key timing before porting "typed before Enter ignored" and "only the first corner"
    (may be recorder timing or live shortcomings).
  - 12-14 04:27: 56db0680 LANDED (as 6934833161; bed4b28189 as eba0004937). QUEUED 88e3df3482 from skasm-mac (scene
    only; scene lib 468 + clippy green on vibex9): (1) tests, ours already matched: woken midpoint's point reused;
    hovered point's level line reaches 7 px above and below, not 8 (live2 7799c1fec6 line2-end-then-start-*-its-y,
    first-line-start-then-end-*-below-its-y: the "6.4/7.2 px" were mm x 3.6, live clicks whole pixels: no fit needed);
    Trim on a circle's top / a line inside (centre on the line a boundary) or outside a circle (aligned start kept as a
    point) / lone circle / arc right part (f5e3c128); Trim of a rectangle's top stub and top right part, Offset of one
    rectangle side (479565c6; live's corners are COINCIDENTs, ours shared points: counts differ, structure same).
    Offset Enter: copy 5 mm + LINEAR 5 + box focused (= commit_offset); typed "3" ignored (otf None in Offset).
    (2) CHANGE: a click in space places a CIRCLE's offset as previewed, 5 mm out (offset_follow removed; live2 ev1214-
    sketch-offset-circle-pointer-inside/-outside at rest, hover []). The old sketch-offset-circle-inward (copy at the
    click) had the circle still in live's hover list after a jump: its replay now mismatches. Asked live2 for a
    stepped no-rest take (ev1214-sketch-offset-circle-click-inside-stepped) and whether 'r' = last-used rectangle
    (live2's 'r' gave Centre point; ours Corner) - read their answer before porting anything.
    NEXT: face-sketch seeds (1e70f6dc, 844cbf3e: isometric face; best compared by replay), rp62 (~/tmp/skasm/rp62.sh,
    add the 9 ev1213-face-sketch-* as G4; needs an app build on vibex9). Then live2's coming Offset dimension edit,
    spline/ellipse Trim.
  - 22:22: fa4c4afb LANDED as 8064006bc7 (cube law). skasm-mac = ONE local commit fdfa155ae2 (rebased on origin/main,
    replaces 019222ec9d) + UNCOMMITTED edits; nothing queued. Contents:
    PARALLEL: end offset at the new line's end <= PARALLEL_REACH_PX 8.0 (asin(8/len_new), cap 7.5 deg); no PARALLEL from a
    woken line under PARALLEL_MIN_PX 58 on screen (fits ALL live2 takes: yes 5.3/6.5/6.6/7.6 px, no 8.7/9.4/11; 40 px ref
    never, 18212f97). Walked test now 6.13 yes / 7.04 no (the seeds' real angles); new test
    parallel_to_a_hovered_line_reaches_8_px_as_live2_733b98ab19; snaps matrix wake/sketch-line/parallel (7., Some(9.)).
    Uncommitted: left_ok = target may sit <= 6 px to the pointer's LEFT (POINTER_RIGHT_SHORT_PX 1.5; 7.5 elsewhere) for
    in_point, circle/arc OnCurve and the tangent-point snap (centre 1.6 right yes / 1.93 no, rim 1.5 yes / 1.75 no:
    2398c1a3, 33962d4c; drags 4c55fbd4/046171e6 fit too); 7 snaps-matrix rows probed (1,0) -> snaps 5.5 not_from 6.5
    (arc-centre, arc-midpoint, circle-rim/outside, circle-centre, point, spline-through-point, arc-end); woken-circle
    TANGENT only when the line reaches past the tangent point (line-end-1p75/2-outside-circle-rim). Tests added:
    rim_and_centre_reach_as_live2_2398c1a3, drag_and_corner_reach_as_live2_614f16bf (drag ends compared to each other).
    mt163 (vibex9: sketch + scene) was RUNNING at handoff: read ~/tmp/skasm/mt163.log. Then clippy -D warnings
    (Linux, vibex9) + psui lib on ymini2, amend into fdfa155ae2, queue from skasm-mac. Last full psui (mt156): only
    the snaps matrix failed (5 rows, fixed since; mt159 snaps 9/9 ok).
    NEXT after that: live2 L2 eq 2abf6100 (ev1213-sketch-*hover*-end-*): a hovered point (0.8 s) aligns a line end
    clicked 0.5 off it (VERTICAL to a line start, HORIZONTAL to a circle centre); no hover none; with hover the START
    also went level with line 2's end 1.8 below. Face-sketch seeds 1e70f6dc/844cbf3e (corner 2.0 yes / 2.5 no, edge
    MIDPOINT 1.0, Dimension line+model edge = LENGTH, Use projects loop, rim click 1 off an edge TANGENT). rp62 replay.
  - 20:20: fa4c4afb still QUEUED. 6th commit 019222ec9d LOCAL in skasm-mac (not queued): unwoken TANGENT for a
    circle the line clears by <= NEAR_TANGENT_PX 2.5 (0.3 mm yes, 1 mm no: fb48cd75, bc5d877260 e); in_point a pixel
    shorter to the pointer's right (1.93 right no, 2.03 left / 1.9 up/down yes: bc5d877260 d; sketch unit test
    updated); last_line_end (set by Escape on Line, woken for the next drawing tool's FIRST click within
    LAST_LINE_END_PX 15: 3 mm off -> HORIZONTAL, also for a circle centre; not an earlier line's: bc5d877260 a/c,
    a059d07bdf); PARALLEL floor 1.07 deg; tests line_end_reach_as_live2_dfa656df68, snaps_one_and_a_half_off_a_line_end
    (cac37bac66: rect corner + tangent 3pt arc, ours shares the end point, no COINCIDENT), snap_reach 1.93/2.48/left/up.
    mt150 green (scene 456, sketch 56), clippy152 -D warnings clean. psui mt147 on vibex9 was STILL COMPILING (log
    ~/tmp/skasm/mt147.log, started before the last test edits): rerun psui before queueing.
  - NEXT (fix forward): PARALLEL REFUTED: 48000/len^3 and the floor are wrong. Live2 8241cc4ffd: 76 px ref 5 deg yes, 7/8
    no (the 72 px 7 deg came from the WALK wake, 0464861b3e: different mechanism, keep its test); 250 px 1 / 1.5 deg
    yes, 2 / 2.15 no. Fits len*tan(theta) <= ~7-8 px (constant end offset, maybe the 7.5 px box); whose length (ref vs
    new line) from live2's clean 40 px retake (3/5/7/8/10/12 deg, running). Conflict: snaps matrix row
    wake/sketch-line/parallel (150 px, 3 px no) must move to the live numbers. Then queue fa4c4afb+019222ec9d+fix from
    skasm-mac (requeue folds fa4c4afb).
  - OPEN: circle centre 2.2 right / 2 up of a centre (7.9/7.2 px) lands on the RIM in live, ours the centre via
    square_point_snap (DRAW_POINT_SQUARE_PX 7.2 pixel square; sub-pixel); 4 mm-off line end gives nothing (ok).
    New live2 seeds since 19:2x: dfa656df68, 18689faab5, 4bcb675fd2, bc5d877260, cac37bac66, 8241cc4ffd. Also cac37bac66:
    selected line, tool off: hovering its own end 85 px, other line middle 345 / end 97 (renderer, with tool-on sizes).
    rp62 replay still to run (app build; ymini2 back since 19:39, vibex9 for replays).
  - 19:29: 98a52e1f LANDED (main had it: land.sh skipped the 4 cherry-picks). 5th commit QUEUED fa4c4afb: woken_curves
    (a hovered LINE stays woken across set_tool, points don't, 06d42861cf); inference.rs PARALLEL to a woken line
    reaches PARALLEL_REACH_PX3=48000 / len_px^3 rad (cap 7.5 deg): 7 deg yes / 8 no at 72 px (0464861b3e), 2 px yes /
    3 no at 150 px (snaps matrix wake/sketch-line/parallel, green); scene tests for L2 dr, 55afb12348, 86f7f17f,
    fb48cd75, 8c9300b7b7, the hovered-line wake and the 7 deg PARALLEL. mt140 green (scene 454, clippy 0); the full
    psui run was before the length^2 change (only the snaps matrix re-run): if the land queue fails psui, look there.
  - OPEN from live2 (each needs a fix + its case back in the tests): (1) a 45 deg line 0.3 outside tangency takes
    TANGENT with NO hover (fb48cd75 3834cc9b56; ours only from a woken circle); (2) a circle centre 2.48 mm right of
    a centre: live nothing, ours HORIZONTAL (but a line start 3 mm off a line END takes HORIZONTAL in live, 4 mm
    nothing; a059d07b); (3) live2 035d6163 + 2c82727a: with Line or Circle tool on, hovers draw bigger (line middle
    448 px vs 349 tool off, end 209 vs 97, rim 487, centre 260; Dimension = tool off): renderer change, seeds
    ev1213-sketch-line-tool-on-hover-*, -dimension-tool-hover-*; (4) live2 still running: line end 1.5/2.5 mm outside
    a rim, 1.5 mm off a line interior -> DONE in live2 dfa656df68: a line end 1.5 outside a rim snaps on (COINCIDENT),
    2.5 doesn't; a vertical line end 1.5 above a line's interior snaps on (COINCIDENT + VERTICAL): add both cases to
    snap_reach_as_live2_8c9300b7b7 (ours' 7.5 px curve reach should match). (5) a centre 1.93 mm (6.95 px) right of
    a centre: live no snap, ours snaps (live's point square -7..+6 px, hover-pick-1120? ours ±7.5 in inference's
    in_point); line start near a line END: 2 mm snaps, 3 mm HORIZONTAL to the end, 4 mm nothing (a059d07b). Then rp62 (replay the 39 live2 scenarios, ~/tmp/skasm/rp62.sh).
  - 16:41 LAND FAILED at precheck clippy: after land.sh's rebase (skasm-mac now 0418431b4b on main, ahead 4) the
    psui lib TESTS don't compile (1 error, likely a main change to a helper my sketch_keys_feel_tests.rs uses).
    Error being fetched: background clippy (task output only; rerun if lost): `tools/tiers/rb.sh bash -c 'cargo
    clippy -q -p noshape-part-studio-ui --all-targets 2>&1 | grep -A12 "^error"'`. Fix, amend the top commit,
    psui sketch_keys + clippy, land.sh again. MACS OFFLINE since ~15:05 (lead): rb.sh falls back to vibex9 itself
    ("ymini2 unreachable"); else NOSHAPE_RB_HOST=vibex9 (vibe2 if vibex9's queue >= 2).
  - Live2 L2 dr (land a59600cb), check ours + test each: a circle centre clicked 0.36 off an existing centre snaps
    COINCIDENT (not CONCENTRIC); hovering a circle centre wakes VERTICAL for a line start above it; a line end 0.3
    off another line's interior gets COINCIDENT with no hover.
  - 16:29: mt134 GREEN (vibex9: scene 447, psui 1208, clippy 0); 4th commit made and land.sh run from skasm-mac
    (stack of 4; check `git -C .../skasm-mac log --oneline -5`). Live2 55afb12348 (seeds ev1213-sketch-hovered-*,
    -line-started-on-line-2deg-off-perpendicular), check ours + a test each: (1) Line on, rim hovered 0.8 s, a line
    0.3 outside tangency -> TANGENT (end moves); (2) a line's MIDPOINT hovered, new line started above it -> a sketch
    point at the midpoint (MIDPOINT) + VERTICAL to the new start + PARALLEL; (3) no hover, a line started on another
    line's interior 2 deg off perpendicular -> COINCIDENT + PERPENDICULAR; (4) never EQUAL (similar length after a
    hover, or a 2nd circle after a rim hover), no COLLINEAR on an extension (live: HORIZONTAL to the end + PARALLEL).
  - 16:04 WAKE DETAILS (live2 06d42861cf, seeds ev1213-sketch-backwards-3deg-*, -third-line-after-hovering-first-
    then-second): a 0.2 s hover on a line's middle wakes it for PARALLEL; hovering a second line later doesn't cancel
    the first; a LINE's wake SURVIVES Escape and l again (ours' set_tool woken.clear() from the keeps-nothing rule
    clears lines too: keep woken LINES across Escape, drop only points? check the seeds' order: hover before or
    after the Escape); hovering a line's END wakes the point, not the direction: the new line gets VERTICAL to that
    end (start x 30.57 -> 30.01), not PARALLEL. Reconcile with ae84c8d6db (no woken point survives a line's end).
  - 15:52 CORRECTION (live2 4ab24cfd81, seeds ev1213-sketch-*-after-hovering-*): separate-line PARALLEL /
    PERPENDICULAR come from a HOVERED (woken) line, NOT the last drawn line. Line tool on, hover the first line's
    middle 0.8 s, then draw: 3 deg off after an unrelated line -> PARALLEL; 3 deg off right-to-left -> PARALLEL (END
    moves, start kept); 2 deg off perpendicular, not touching -> PERPENDICULAR. No hover: nothing (also nothing
    against the last drawn unhovered line). The earlier left-to-right 1-7 deg PARALLELs: the pointer started at the
    first line's END (the previous click), which seems to wake that line. So: ours' ctx.woken already does
    hover-woken PARALLEL/PERP (inference.rs ~640-680); check the 0.8 s rest wakes a line in ours, that a pointer
    resting on a line's end (its last click) wakes the line, the 7/8 deg bound, and that unwoken separate lines give
    nothing. The next item's "only the LAST line" reading is superseded.
  - 15:42 NEXT after the mt134 commit (live2 0464861b3e + 2a883c2200; seeds ev1213-sketch-second-line-*,
    -third-line-*, -drag-free-end-*): PARALLEL for SEPARATE lines: first (10,5)-(30,12); a second line from (12,20)
    drawn the SAME direction 1/3/5/6/7 deg steeper gets PARALLEL (end moved, start kept), 8 deg none; drawn
    right-to-left none; a third line 3 deg off the FIRST after an unrelated 2nd line: none (only the LAST line, like
    the VERTICAL rule: extend line_ends to a parallel candidate, angle < 7.5 deg). Separate lines 0.5 or 2 deg off
    perpendicular: NO PERPENDICULAR. Fit with the chain cases (5-point chain: last segment PARALLEL to segment 2,
    ~/tmp/skasm/five-point-test.rs; -fourth-point-at-second-y: only PERPENDICULAR x2). Drags: with that PARALLEL,
    line 2's end dropped on line 1's end / middle / a point along it rotates line 1, adds NO COINCIDENT/MIDPOINT
    (matches the open H,H,V middle case: a dragged point whose line is tied to the target line takes no merge);
    a free line start onto the origin adds COINCIDENT; a circle rim dragged to a line start only changes the radius
    (no constraint). Tests per seed, then a full run, a 5th commit (or fold into the 4th if not yet queued).
  - 15:06: mt133 scene 447 green except the five-point test; the Mac link dropped in psui. The five-point test is
    set aside in ~/tmp/skasm/five-point-test.rs (ours now gives NOTHING there: the wake fix removed VERTICAL and
    PERPENDICULAR, but no PARALLEL to the non-adjacent 2nd segment: chain segments aren't woken lines for
    inference.rs's parallel loop (ctx.woken). Waking them risks a PARALLEL in -fourth-point-at-second-y where live
    gives only PERPENDICULAR x2: fit both). FULL RUN mt134 (~/noshape-host/skasm-mt134.log) on the tree without it:
    if green, COMMIT + land.sh from skasm-mac (step 1 below), report to the lead.
  - skasm-mac UNCOMMITTED (4th commit for the queued stack) grew; full run mt133 (~/noshape-host/skasm-mt133.log,
    scene + full psui + clippy). If green: commit (yekta), `git diff --stat` (2 files: sketch_mode.rs,
    sketch_keys_feel_tests.rs), land.sh from skasm-mac. mt129 was green before the last 3 items below.
    On top of the 13:40 list:
    a. LEAD/LIVE2 2c8f8ecd87 + 1ccf3e4d40: the next stroke drawn the SAME WAY with both points within 0.5 px of the
       last line's points' x takes ONE point VERTICAL (put on the starts; live hides the pair). line_ends field: kept
       by Escape (cancel_step restores it after set_tool) and by the tool staying on; dropped by the Line button /
       another drawing tool (set_tool). Test a_line_drawn_the_same_way_over_the_last_ones_points_takes_one_vertical
       (11 takes). This should fix rp62 s16/s19 (two-selected-click-one-again, construction-mode-two-lines-l-again).
    b. Chains (live2 0d7bf4d745, e6ca3bf75b): UI tests a_line_chain_takes_no_point_alignment_within_it (7 cases),
       a_chain_closed_on_its_first_point_keeps_the_tool. Fix: the point a Line chain just placed under the pointer
       isn't woken (snapped-wake in pointer_move skips chain_end), so no later chain point aligns with it. Scene test
       a_five_point_chain_ends_parallel_not_aligned (live: PARALLEL only) — NEW in mt133, may fail on the PARALLEL
       (ours gave PERPENDICULAR+VERTICAL before the wake fix; parallel to a non-adjacent chain segment may be missing).
    c. Drags (live2 e6ca3bf75b): scene drags_onto_points_as_live2_e6ca3bf75b (level-with-start no H; centre onto a
       line end; H,H,V lines: end onto the other's end adds nothing). OPEN: onto the other line's MIDDLE live adds no
       MIDPOINT (both lines read 10.19..20.1); ours adds MIDPOINT. Wait for live2's free-end drags (end, middle,
       interior, origin, rim onto a line start) and fit both together.
    d. Arc case in shapes_started_on_sketch_points_take_live_constraints: third point (20,25) (the harness zoom put
       (20,12)/(20,6) inside the semicircle / middle snaps).
  - Then: rp62 after the land; qa note; older queue (13:40 block).
- 12-13 13:40 RESUME HERE (older).
  - Queued stack 2f9022fc06/75b368d1e0/00844c8da6 (not on main at 13:15). A 4th commit goes on it in skasm-mac once
    mt128 (~/noshape-host/skasm-mt128.log: scene, psui, clippy) is green; if this block is all you have, check
    `git -C /root/projects/noshape-wt/skasm-mac status` (uncommitted = mt128 not yet green or not yet committed):
    1. s27: Dimension tool on, a press dragged past the click slop takes its pick back (dim_press in sketch_mode.rs).
    2. LEAD RULING 12-13 13:2x (live2 ae84c8d6db + e144ee5ae2, a565ccec77): ENDING A LINE KEEPS NO WOKEN POINT
       (Escape once, twice, or the toolbar). escaped_woken from 00844c8da6 removed; set_tool clears woken. Tests
       ending_a_line_keeps_no_woken_point + line_strokes_after_a_line_match_live2_takes (6 takes). The 2 tests
       on the old rule deleted.
    3. L2 92-97 key-list UI tests in sketch_keys_feel_tests.rs (drag with Dimension on, undo half-placed shape,
       Backspace/Delete with Line, Enter after 1st click, shift/control click, retyped dimension steps, shapes on
       sketch points). Near-end start case lives in the scene test (UI harness doesn't hover the point).
  - NEXT: rp62 = replay the 39 once the stack lands: ~/tmp/skasm/rp62.sh (out ~/tmp/skasm/rp62, displays 5921-5923),
    app built on vibex9 (NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh, via ~/bin/slot). Expect s16/s19
    (two-selected-click-one-again, construction-mode-two-lines-l-again) to differ again: live has 3 constraints, ours 2;
    live's extra single VERTICAL (both second-line points at the first's pixel x) can't be tied to a pair: accepted
    as unexplained (live2). Then tell qa about the EV1211-SKETCH-A / EV1212-CIRCLE-AFTER-SECOND-CLICK rows.
  - Open: Command-click on the Mac adds to the selection (secondary_key); does live's Mac do the same?
  - Older queue unchanged (see the 10:50 block): used22-dim-used-alone s17, used22-upstream-follow s54,
    sketch-hover-face s25, sc183-fillet-drag-arc s37, SKETCH-USED-RESCORE-1212, om190, SKETCH-CONSTRAINT-PICKS-163-200,
    SKETCH-USE-PROJECT-162-197.
- 12-13 11:50 RESUME HERE (older).
  - skasm-mac (agent/skasm-mac) REBASED on main 11:2x: 0b72ec2a30 (offset copy; main already had its own rim
    no-own-centre fix, took main's side) + batch-91 keys + the 3 fixes below: QUEUED 12-13 ~12:40 as 2f9022fc06/75b368d1e0/00844c8da6
    (mt117/mt119 green: scene 444, psui 1197, clippy clean; old strokes test now set_tool(Select) after each cancel). Re-replay rp61 next.
    Uncommitted on top (backup ~/tmp/skasm/wip-1300.patch, 270 lines), full run mt117 (~/noshape-host/skasm-mt117.log):
    1. Dimension tool on: a label takes a press (click selects, dblclick opens its box, Delete removes it) but still no
       hover light (sketch.rs label hit / LabelHover / on_hover; label_feel test now expects (true,false) for Dimension).
       Tests: a_click_on_a_label_with_dimension_on_selects_it_for_delete, a_double_click_on_a_label_with_dimension_on_opens_its_box.
    2. escaped_woken (sketch_mode.rs): a Line ended by ONE Escape keeps its woken points + chain end for the next drawing
       tool; a 2nd Escape forgets (fits two-selected-click-one-again s16, two-lines-l-again s19, mirror-undo-midway s15,
       revolve-dialog-axis). Old line_inference_matches_live_strokes helper now cancels twice. Test
       a_line_after_one_escape_aligns_with_the_last_lines_end.
    3. Arc3 third click: link_woken_mids returns early (no woken-midpoint point + MIDPOINT; live arc-ends-on-line-endpoints
       s18). Test an_arcs_third_click_over_a_woken_midpoint_leaves_no_point.
    If mt117 green: commit the 3 as one commit, land.sh the 3-commit stack (folds df2986d6's failed job), tell qa
    EV1211-SKETCH-A / EV1212-CIRCLE-AFTER-SECOND-CLICK rows.
  - rp61 (vibex9 ~/tmp/skasm/rp61, list ~/tmp/skasm/rp61.list, 39 live2 sketch scenarios incl. L2 92-97): 30/39 before
    the fixes above. Fixed by them: dimension-dblclick-* x4 (s26 focus), dimension-select-delete s29, two-selected s16,
    two-lines-l-again s19, arc-ends-on-line-endpoints s18 (re-replay to confirm). construction-mode-then-click-line passes.
    STILL OPEN: dimensioned-line-drag-endpoint s27: Dimension tool still on, an endpoint dragged (10,5)->(5,10): live
    selects nothing; ours selects the line (measure Length 30). Look at the Dimension tool's tool_up after a point drag.
  - Tools: ~/tmp/skasm/sdiff.py <outdir> <scenario> <steps,1-based> (on vibex9 tmp/skasm too) prints live/ours state diffs.
- 12-13 10:50 RESUME HERE (older).
  - df2986d6 (offset copy distance + circle rim no centre snap) FAILED land tests 09:31: psui's
    a_circle_from_a_face_rims_centre_is_drawn counted the used rim circle too (ours = live: drawn circle + CONCENTRIC to
    the used rim). Fixed the test to count `!e.external`. UNCOMMITTED in skasm-mac on top of df2986d699, to land as ONE
    stack from skasm-mac (land.sh folds the failed job): that test fix + the live2 sketch-key fixes below.
  - Live2 sketch-key fixes (uncommitted, same tree): scene `construction_shown` (q on nothing/points: shown only while
    the selection is empty or q's own; q turning a selection off stays off while it stays, undo too), `toggle_construction`
    records construction_picked in every branch, `tool_up` ends q's empty-selection mode on a pick (Select tool);
    psui feature_dialog `focus_emptied_plane` returns true when a redo refills the plane (field inactive) and
    draft_undo then focuses the studio (the plane tab stop's focus re-activated the field in render). Tests: new
    crates/part-studio-ui/src/part_studio/sketch_keys_feel_tests.rs (10 tests, mod sketch_keys in sketch_ui_tests.rs),
    scene a_lines_end_above_a_woken_construction_end_is_vertical_to_it (passes). mt113 (full scene+psui+clippy) ran
    BEFORE the tool_up change: rerun psui lib + scene + clippy, then commit + land.sh.
  - Replays rp60 (vibex9, 18 live2 ev1212-sketch-* scenarios; scenario files copied by hand into vibex9's src, not yet
    on main for b80842d991/e4876bf2a0/ce7644e726 = live2-cov branch): 16/18. Left: construction-mode-then-click-line s23
    (fixed by the tool_up change, re-replay), construction-mode-two-lines-l-again s19 (live adds VERTICAL from the 2nd
    line's end to the construction line's woken end; ours woken [2] but inference "Horizontal" only; the scene unit test
    makes the VERTICAL, so app-path difference: trace snap_to_hover/ctx.woken_at at that click).
  - Lead's "c again after a circle keeps the tool" was wrong: live has tool null (turns it off); ours matches live.
  - Runner A/B (rp58a vs rp58b, 37 seeds): identical 29/37, 2129/2428; used22-equal-to-used still fails: runner change
    DROPPED (no decision needed). camera_still + runner WIP saved in ~/tmp/skasm/all-1013.patch (full diff incl. other
    work) / wake-runner.patch + sm-wake.patch + wake-behaviors.patch; not in the tree.
  - NEW live2 findings (lead 10:4x, L2 92-97, live2 handoff 8031e18003), check ours (replay their scenarios):
    (1) c right after a circle: tool off, circle kept (matches). (2) undo with any tool on or a shape half-placed removes
    the last finished shape and ends the tool (rect/arc match). (3) Backspace/Delete with a drawing tool on removes
    nothing, the tool stays. (4) Enter after a line's first click keeps it pending; the next click completes it.
    (5) sketch dimension double-click edits follow the typed-TEXT undo rule: '30 mm' stored, '30' or '30 mm' no step;
    '3 cm', '15+15', '30.0' one step each; same for a circle's diameter. (6) Shift-click toggles an entity in the
    selection; Control-click does nothing. (7) a line started on another line's middle: MIDPOINT + PERPENDICULAR; on an
    endpoint or circle centre: COINCIDENT; an arc on both ends of a line: two COINCIDENTs.
- 12-13 08:52 RESUME HERE (older).
  - Hosts (lead 04:45+): builds/crate tests rb-hosts default (ymini2, no override); app builds for replays on vibex9
    (rb.sh NOSHAPE_RB_HOST=vibex9); replays on vibex9 ~/bin/slot, or vibe2's slot when vibex9's queue is >=2 (DECISIONS
    a30e443a71): scp -q -3 the binary to vibe2:agents/skasm-mac/target/debug/noshape, scripts ~/tmp/skasm/rpNN.sh there
    (copy of rp53.sh), compare with python3 ~/tmp/skasm/cmp2.py ~/tmp/skasm/rpNN <seeds> in ~/agents/skasm-mac/src.
  - LANDED 04:34 ba6e9f89c3 (sc181-cpat-drag-seed). QUEUED df2986d699: offset distance edit moves the copy when the
    source is joined (ev1211-offset-side-dim-edit, qa EV1211-SKETCH-A) + circle rim drops sketch points at its own
    centre (qa EV1212-CIRCLE-AFTER-SECOND-CLICK; psui's b63221c68a did the model-centre half). rp56: both match.
    When it lands: tell qa both rows (TICKETS 6d99e28c5e / ae11d5488c).
  - used22-equal-to-used s16 (edge wake), UNCOMMITTED in skasm-mac, also ~/tmp/skasm/wake-runner.patch (git apply
    on df2986d699): SketchEditor::camera_still (set on CameraChanged; app clears it when the pointer moves >0.5 px on
    screen, ui.sketch_camera_still_at) + scene test; tests mt107 green (scene 442, psui sketch 1117, clippy). Trace
    (rp57) showed the real cause is the RUNNER: ui_script jumps the pointer to live's parked spot only at the next
    click's approach, after n/f, onto the far edge -> rest -> wake. Patch also has a runner change in
    crates/app/src/ui_script.rs "key" arm: before n/f the pointer goes to live_from() when >3 px away. Up to 555 seeds
    use n/f with a different rest (list ~/tmp/skasm/nf-hit.txt). A/B on 37 (35 sampled ~/tmp/skasm/nf-sample.txt
    + 2 used22): rp58a (old binary on vibe2, running at handoff) then rp58b (new binary vibex9:~/tmp/skasm/noshape-b,
    scp to vibe2, run ~/tmp/skasm/rp58b.sh). Then "decision needed" to the lead (runner change affects every n/f seed);
    delete vibex9 ~/tmp/skasm/noshape-b after.
  - used22-dim-used-alone s17 (no value box) and used22-upstream-follow s54 still differ; sketch-hover-face s25
    (20.35 live / 14.65 ours) differs; ue470-* s151 "Edge of Extrude 2/1" look pre-existing (core's Hole tickets).
  - NEW from lead 08:5x (live2 L2 batches 77-90; main up to ab2d8b077d, rest in land job 0c2a319a), check ours:
    (1) a tool key (l, c, a, g, d) pressed again turns that tool off; (2) q with nothing selected turns construction
    mode on until the tool ends, Escape doesn't end it, a second q does; (3) q with a selection converts it AND leaves
    construction mode on (next line construction); (4) Delete on a point / circle centre removes nothing, mod+a
    selects nothing [context per the L2 takes]; (5) undo with a drawing tool on removes the last shape and ends the
    tool; on an empty sketch undo goes back to plane selection.
  - Next after those: sc183-fillet-drag-arc s37 (needs live captures), SKETCH-USED-RESCORE-1212 rest, om190 periodic
    copy, SKETCH-CONSTRAINT-PICKS-163-200, SKETCH-USE-PROJECT-162-197.
- 12-13 03:49 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - HOSTS (lead): until 12-13 04:45 no ymini/ymini2; builds + crate tests NOSHAPE_RB_HOST=vibe2 (vibex9 overloaded),
    Xvfb replays on vibex9 (app built on vibe2, `scp -3 vibe2:agents/skasm-mac/target/debug/noshape vibex9:...`).
  - LANDED 01a6d2839e (offset dims) and docs 54fb50f7ba (SKT-CPARC-END-ON-ORIGIN closed: rp52 3/3 match).
  - QUEUED 94ea150a4c (worktree skasm-mac): sc181-cpat-drag-seed. Cause: the replay's pointer is 0.36 mm off the
    seed's Horizontal, the drag misses its target and solver.rs follow_one_axis held the other points' y, so the
    pattern translated. Fix: follow_one_axis also runs the drag itself (drag_leaving_axis, axis=false) to the
    pointer's place on the axis and takes it where it moves the sketch less. Scene test
    dragging_a_circular_patterns_seed_turns_the_copies_about_its_centre. rp53 (38 drag seeds): 36/38, the two left
    pre-existing (sc183-fillet-drag-arc s37, used22-equal-to-used s16). Also adds "wokenEdgeMm" to the UI dump.
  - UNCOMMITTED in skasm-mac (also ~/tmp/skasm/camera-still.patch): used22-equal-to-used s16 PERPENDICULAR vs live
    HORIZONTAL. Cause: after `n`, `f` the parked pointer is over the block's edge x=40; the app's late hover
    (snap_to_hover) started its wake timer with no move, and the next line got PerpendicularTo(WOKEN_EDGE). Fix: the
    editor's `camera_still` (set on ViewportEvent::CameraChanged in part-studio-ui sketch.rs, cleared by a pointer
    move) makes apply_external_snap start no edge wake. Scene test an_edge_the_view_brings_under_a_still_pointer_
    wakes_nothing. mt104 (scene lib + part-studio-ui lib + clippy, vibe2, log ~/noshape-host/skasm-mt104.log) was
    running at handoff: if green, commit, replay used22-* + the sketch-gaps / ue470 / edge-wake seeds, then land.
  - sc183-fillet-drag-arc s37 (open): rect 75.03x40.07 on the Origin, corner fillet r20, the arc grabbed at
    (69.14, 34.24) dragged to (48, 28). Live arc centre (59.48, 15.24): the pointer ends 17.2 mm from the centre,
    not on the arc; ours (61.04, 12.90) puts the pointer on the arc. Needs more live drags of a fillet arc to model.
  - NEXT after those: SKETCH-USED-RESCORE-1212 (used22-dim-used-alone s16 value box, used22-upstream-follow s54),
    om190-offset-ellipse periodic copy, SKETCH-CONSTRAINT-PICKS-163-200, SKETCH-USE-PROJECT-162-197.
- 12-12 23:45 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - HOSTS (lead, user ruling): no rb.sh / ssh on ymini or ymini2 until 12-13 04:45 UTC; pass NOSHAPE_RB_HOST=vibex9 on
    every rb.sh call until then.
  - 01a6d2839e (spline / ellipse offset dims, us189 readout) QUEUED from skasm-mac at ~23:10; the lead reports it.
  - rp52 (vibex9 ~/tmp/skasm/rp52, ac476-arc-end-origin-1..3 on the rp51 binary, which has ce23bb2ded) was still
    running: read `python3 ~/agents/skasm-keep/cmp2.py ~/tmp/skasm/rp52 ac476-arc-end-origin-1 ac476-arc-end-origin-2
    ac476-arc-end-origin-3` in ~/agents/skasm-mac/src; all match = close SKT-CPARC-END-ON-ORIGIN.
  - sc181-cpat-drag-seed (seed circle at (20, 0), HORIZONTAL to the Origin, circular pattern of 3 about the Origin,
    centre point dragged to (30, 0)): live's copies turn about a fixed centre; ours translate everything by 9.91 (the
    pattern's centre point too). The sketch crate alone does it right: a probe (circular_pattern_linked_groups,
    Horizontal to a use_external_point Origin, begin_drag + restore_geometry + drag in 4 steps) leaves the centre at 0
    and the copies at (-15.05, ±26.07). So the cause is in the scene's drag (sketch_mode.rs drag_step / DragStep::solve
    / tool_drag, or what runs after the drag); next: a scene test of the same flow (no tool, press on the centre at
    (20, 0), drag to (30, 0)).
- 12-12 22:59 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED ce23bb2ded (ac476 arc end on the Origin). QUEUED 01a6d2839e (worktree skasm-mac): an Offset of a lone
    spline or ellipse gets OFFSET + DISTANCE (tools.rs link_spline_offset; slot_around drops them for its sides); the
    solver holds the copy by equations.rs offset_eqs (caps false: each copy point at its foot on the master, a fit
    copy's points directly, OffsetRad::Value for the dimension; SplineArg::Ellipse / Point); measure and the scene's
    linear_pair go across the gap (constraints.rs spline_offset_pair); ui_script.rs: OffsetPair copies have no end
    COINCIDENTs, used ends count as PROJECTED vertices only when external (us189-fillet-corner). Sketch all pass,
    scene 438, clippy clean. rp51: om190-offset-spline, us189-fillet-corner, slot seeds MATCH.
  - rp50 (62 seeds): cn180 all match (ticket closed); sc181/183 12/14; new SKETCH-USED-RESCORE-1212 (3 used22 diffs,
    not from this change). SKT-CPARC-END-ON-ORIGIN: replay ac476-arc-end-origin-1..3 on main to close.
  - NEXT: om190-offset-ellipse's copy as live's periodic cubic (128 poles, Greville interpolation, halving where it
    strays; ours a fit spline: needs a periodic B-spline geometry and offset_eqs on unique poles), sc181-cpat-drag-seed,
    sc183-fillet-drag-arc, SKETCH-USED-RESCORE-1212, then SKETCH-CONSTRAINT-PICKS-163-200, SKETCH-USE-PROJECT-162-197.
- 12-12 20:38 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: 063a602d43 (offset label, qa's ev1211-offset-side-dim-edit; qa reruns). QUEUED ce23bb2ded (worktree
    skasm-mac): a centre point arc's end clicked on the Origin off its circle goes on the circle at the Origin's level,
    HORIZONTAL to it (scene sketch_mode.rs infer's CenterArc block + the end click's retain; test
    a_centre_point_arc_end_on_the_origin_off_its_circle_is_level_with_it). Scene 438 pass, clippy clean.
  - tx199-font-pick was a stale scenario on vibex9 (psui's 12:57 remembered bold/italic true; live2 retook it 14:28):
    rp48 MATCH 66/66; ev1212-extrude-remove-slot-along-x-undo-redo MATCH 53/53. vibex9's ~/agents/skasm-mac/src tests
    are synced only by rb.sh builds: copy changed scenarios before a replay with an old binary.
  - rp49 (vibex9, ~/tmp/skasm/rp49, 92 seeds): TRIM-EXTEND-ARC and SKT-CPARC-END-VERTICAL closed. Use
    ~/agents/skasm-keep/cmp2.py (cmp1 plus the empty Sketch plane field-state artefact at any step, e.g. us189 s37).
  - NEXT: om190-offset-ellipse / -offset-spline (sketch tools.rs offset_chain: spline / ellipse copies get no
    Distance + OffsetPair; the solver has no spline distance (equations.rs distance), so a DISTANCE there needs the copy
    re-offset on edit; ui_script.rs counts the copy's open ends as 2 COINCIDENT, live none: exclude OffsetPair copies as
    slot_sides). Then us189-fillet-corner s66 TANGENT/PROJECTED. Then the other P2 sketch tickets
    (SKETCH-CONSTRAINT-PICKS-163-200 / -180, SKETCH-USE-PROJECT-162-197, SKETCH-FILLET-CHAMFER-181-183).
  - Waiting on live2: dt157 probes, drw431 retake, tx161-copy-paste, ea167-trim.
- 12-12 18:50 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: 6ce267d0dc (model edge reach as drawn). QUEUED 40c774f9 (worktree skasm-mac): an offset's distance label
    stays where its preview showed it, the preview's in-gap test on the gap as drawn (scene sketch_mode.rs
    offset_value_label + commit_offset). qa's reopened EV1211-SKETCH-A ev1211-offset-side-dim-edit s17 (iso, 5 mm = 10 px
    across; live's double-click 5 px outside the top edge opens the value box). GPUI test
    an_offsets_dimension_in_a_narrow_iso_gap_opens_on_a_double_click_outside_the_edge (fails without); part-studio-ui
    1174 + scene 437 pass, clippy clean. qa told; qa reruns when it lands. Live's label spot inferred from the click
    (only old-take shots found).
  - rp47 (vibex9, ~/tmp/skasm/rp47, binary = main + 6ce267d0dc): 8/14 match past s1. SKETCH-CONSTRUCTION-Q closed
    (tx161-horizontal-mixed matches); SKETCH-TEXT left tx161-copy-paste (text paste: live tool Construction, selection
    kept after the click; take asked) and tx199-font-pick s9 (ours opens a new text with Bold + Italic on, fresh config,
    scenario remembers only the font; not found yet: check remembered_text_style / feature_settings in a replay of that
    seed alone). The slot seed is ev1212-extrude-remove-slot-along-x-undo-redo (rp47 used the wrong name): replay it.
  - pg164-ell-drag-rim (ellipse rim drag, live uniform x1.65636, ours through the pointer x1.65015 at live's exact
    pixels) and ea167-drag-rim (arc, live 26.19 x 12.52, ours 25.87 x 12.78): no rule fits either; residual.
  - REQUESTS (live2) 12-12 17:11: dt157 far-corner probes (3 takes), drw431-dim-frame-edge (dimension listed only after
    Escape, 26 s reads so not lag); 18:48 tx161-copy-paste text paste.
- 12-12 17:00 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: 44ec75b3 (= a33042d8c4, elliptical arc rim drag). QUEUED 6ce267d0dc (worktree skasm-mac): a model edge on
    the sketch plane reaches as drawn on screen (part_studio/sketch.rs edge_snap + drawn_distance; plane_edge_snap picks
    the nearest as drawn). Fixes ev1212-extrude-remove-slot-along-x s7 (live COINCIDENT with the block's edge on Right,
    ours HORIZONTAL with the origin: iso, pointer 6.8 px across from the edge, 9 px from the in-plane foot). GPUI test
    a_model_edge_on_the_plane_reaches_as_drawn_in_an_oblique_view (fails without the fix); part-studio-ui lib 1171 pass,
    clippy clean. Confirm in a replay of that seed.
  - rp45 (batches 26-27): bool-subtract-cylinder-through-undo-redo MATCHES (P0 done); the other first diffs are psui's.
  - dt157-aligned-rect-drag (next, SKETCH-POLYGON-ELLIPSE-CONIC): live keeps the far corner by the held one (D) at
    D0 projected on the new normal (width n.D0 = 15.22); ours least squares over C and D (18.14). Our hold_order
    (drag_hold.rs) releases latest-first and then solves the plain least-change drag; live behaves as if C (on the
    dragged corner's line) gives way and D is kept as near as it can be. One sample only: a rule needs probes (e.g.
    the same drag with A free, and a plain rectangle turned by a corner drag) before changing the hold order.
- 12-12 15:25 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - On main: beefdb1b (perp, paste at pointer, edge-midpoint wake); 5e94bc0b (runner: plane click at live's own spot
    when it picks the plane alone). QUEUED 44ec75b3: elliptical arc rim drag (solver.rs drag target + body_drag_held).
  - rp45 (batches 26-27 + bool-subtract-cylinder-through-undo-redo, binary with the midpoint fix) running on vibex9:
    triage with `python3 ~/agents/skasm-keep/cmp1.py ~/tmp/skasm/rp45 <seeds>` (run in ~/agents/skasm-mac/src; sets
    steps 1-2 field states to live's).
  - SKETCH-POLYGON-ELLIPSE-CONIC: 12/16 match; next dt157-aligned-rect-drag (see ticket: live keeps the far corner by
    the held one nearest, ours least-squares).
  - REQUESTS today: 13:13 PERP-REACH-N, 13:19 dr454 OK click, 13:23 perp-c glyph margin, 14:37 loft offset-plane
    sketch_point (recorder), 15:09 ea167-trim line not made.
  - Lead's psui diffs: loft-rect-to-circle s32 = recorder artefact (14:37); copy-paste s23 = runner spot (5e94bc0b).
- 12-12 13:25 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - QUEUED beefdb1b = cfd173c7 (perp + paste) + 7a50605e32: a model edge midpoint the pointer passes wakes for any click
    (`woken_edge_mid` set in apply_external_snap; left out of woken_at while the pointer is within INFERENCE_PX of it;
    GPUI test a_circle_centre_aligned_with_a_passed_model_edge_midpoint_takes_a_point_there). Confirm with a replay of
    ev1212-bool-subtract-cylinder-through (rp46.sh on vibex9: + drw431-dim-frame-edge, zprobe-perp-c).
  - rp45 (batches 26-27 + bool-subtract-cylinder, binary before the midpoint fix) running: triage its sketch diffs.
  - REQUESTS: 13:13 PERP-REACH-N (TEXT-DELETE-COUNT + probes a/b), 13:19 dr454 seeds lack live's off-script OK click
    (DEPTH-2021's hole-table diffs are that), 13:23 perp-c: our Line start click lands in line 2's lit glyph's held margin
    (GLYPH_HOLD_MARGIN) and selects the constraint; live makes the line. Wait for live2's takes.
  - DEPTH-0750 drw431-dim-frame-edge s10: live lists its 7.740 frame-length dimension only at s11 (after Escape);
    check ours' text/position in rp46; likely live reader lag.
- 12-12 13:09 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED today: de098ab369, c28701c593 (Text style kept), b5850df3f2 (Offset side), e7edb3b85f (Circle centre's
    woken midpoint point made with the circle), d5e2881fd3 (Ctrl+V pastes a Copy sketch clipboard).
  - QUEUED cfd173c7: inference.rs second square line Perpendicular in a normal view within the beside reach
    (`square_view`; live2 ev1212-zprobe-perp b/d, trim-held-drag 59/59; test a_second_line_square_to_a_held_line_is_vertical
    extended) + psui paste at the pointer when a fresh sketch has no cursor. If it fails: fix forward.
  - EV1211-SKETCH-A closed (TICKETS) once cfd173c7 lands; qa told.
  - Lead 12-12 queue: (1) done (sketch-edit seeds match). (2) batches 22-25 replayed (rp42/rp44 on vibex9; batches 26-27
    not on main at 10:3x: replay them next). Sketch diffs left: copy-paste-new-sketch s23 paste spot (runner's Top-plane
    click spot differs: artefact); bool-subtract-cylinder-through s8 (live's centre VERTICAL to a model edge midpoint
    (20,0) woken on the way, ours not: path-dependent, open); plate-with-hole and revolve-remove-groove look wrong in live
    (REQUESTS 12:18, asked live2). Other first diffs are remembered dialog values (psui sticky item) or old step-1/2
    field artefacts (`~/tmp/skasm/cmpall.py <out> <seeds>` lists all diffs; cmp1.py the first past step 1).
    (3) no open P1 sketch tickets; next the oldest open P2 skasm sketch tickets.
  - TEXT-DELETE-COUNT open: two rules failed (fill: AB 1; letter hole: default text 2 and 9 old text seeds broke). Live:
    AB at (12,10) in a view from below = 2 with the whole text lit, default text = 1 (one piece lit); tx466/tx178/... = 1.
  - zprobe-perp a (first line 36 px off: live PERP, ours VERT), b (live adds HORIZONTAL start alignment), c (iso: our third
    line not made) still differ: open, need more live evidence.
- 12-11 22:33 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - Lead's queue (12-11 21:5x): 1. tx199 DONE: patch dropped (font-pick s21: our open font list covers the Text box, the
    click picks a font; live's CDP click passes under Chrome's popup; REQUESTS TX199-FONT-PICK-REAL-CLICK). 2. Sketch
    hover × state × tool: matrix rows in docs/parity/interaction-feel.md already = for selected line/arc/point, tiles and
    labels with no tool / Line; gaps requested (REQUESTS SKETCH-HOVER-STATE-GAPS 21:52): fix when live2 answers. 3. live2's
    next sketch seeds (patterns, Equal on circles, construction toggle): replay (rp30.sh copy) and fix.
  - psui 52eda465 makes the empty Sketch plane "error": once landed, drop the set-aside in ~/tmp/skasm/cmp-aside.sh.
- 12-11 21:51 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - QUEUED d6e6e292 (commit d344b996c7): the ev1211 everyday fixes, i.e. slot width scaling, Vertical kept on an aligned
    start, fillet label at the arc centre, the used-side dimension to a hole (outer-loop-only refusal), polygon spinner
    arrows 14 px, a clearly nearer curve beating the GPU's pick (hexagon side vs its circle), dump clicksMm/picks/message.
    psui lib 1156 ok on the Mac; scene 433 ok.
  - Replays (vibex9, rp30-rp32): all 6 ev1211 everyday seeds, the 13 ev1211-tile-* seeds, the 5 of 86f48a16 (fillet R
    undo step, circle diameter, tangent arc, Midpoint, rim drag) and the Mirror seed (51615dbf) MATCH live, step 1 aside.
  - Step 1 aside: since Onshape's 12-11 ~18:00 runtime a new sketch's empty Sketch plane field records "error"; psui
    owns it (live/psui/empty-query-1211.md). Score with ~/tmp/skasm/cmp-aside.sh OUTDIR seeds… on vibex9 (sets only
    Sketch plane's empty "error" to ok, via --live on a patched copy).
  - Worktrees pruned 12-11 (lead): only skasm-mac and skasm-handoff left. Saved first: ~/tmp/skasm-seed-1056-
    showconstraints.patch (seed commit 463dda62 never landed) and ~/tmp/skasm-glyph-uncommitted-tests.patch (57 lines).
  - Next: queue empty of ev1211 items; ask the lead for the next. tx199 patch still shelved (~/tmp/skasm-tx199-sketch.patch).
- 12-11 19:49 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - rp26 (ev1211 x6 on main+3a3f4219): 1/6 (offset-side matches). Uncommitted fixes in worktree skasm-mac (scene 398 ok,
    sketch crate ok; psui --lib run on the Mac pending, log ~/noshape-host/skasm-psui.log):
    - solver.rs scale_for_edit: Radius/Diameter on a tangent arc still scales when the arc's centre is Coincident
      (slot); test a_slots_width_as_first_dimension_scales_the_slot (ev1211-slot-dims s32).
    - inference.rs: new InferenceContext.start_aligned (scene: Line, first segment, first click HorizontalWith /
      VerticalWith) -> no Perpendicular to a line beside it; test a_line_started_level_with_the_origin_under_a_line_is_vertical
      (ev1211-trim s17).
    - sketch_mode.rs after_fillet: R label at the arc's centre (box still up-left); a_fillets_radius_box_opens_up_left_of_the_arc
      updated (ev1211-fillet s29 dblclick at the centre).
    - test a_used_side_to_a_circle_dimensions_to_its_near_side passes in scene, but the app makes no dim (ev1211-use-face s32:
      picks 5 + 13, placement click over the SketchRegion clears the picks). Cause in psui tool-down: open.
    - Polygon (ev1211-polygon s16): ours never commits (3 clicks, entities 0 all along); scene logic passes; app cause open.
      rp27 (vibex9 ~/tmp/skasm/rp27.sh: sk39-polygon-default-after + ev1211-polygon) queued behind qa's slot.
  - App build of these edits on vibex9 (log ~/noshape-host/skasm-app26.log) -> then replay rp26.sh again as rp28.
  - live2 correction 12-11: there is NO X-axis no-pick band; the dead ~20 px stretch is a constraint tile (20x16) taking
    the pointer (sketch edit only). TODO: check ours doesn't pick the line through a tile. Table:
    live/skasm/everyday-sketch-1211/band-1211.md.
- 12-11 19:16 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - QUEUED 3a3f4219 (5 commits) from skasm-mac: the 06a46b0f/2c0a3d32/f63e0a98 stack (rp25 5/6, 227/228: tx161-click-q,
    tx177-drag and regressions match) + 309840da cn163 Midpoint on an Origin-held line + b1827288 tx161-fix-drag s40
    (drag message from the pressed letter region) and sp154 Equal on two arcs (held arc keeps its ends; still ~0.9 mm off
    live's centre, was folding the bigger arc). Lead reports the result; a fail is the next task.
  - rp26 on vibex9 (~/tmp/skasm/rp26.sh/.out, background): live2's six ev1211 seeds (fillet radius edit, trim drag,
    offset side, Use face hole, slot width, polygon side dim; findings live/skasm/everyday-sketch-1211/index.md) against
    the rp25 app; seeds copied from origin/main into ~/agents/skasm-mac/src on x9. Fix what differs (user's top focus).
    Live: polygon undo of the 12 edit goes back to 11.45 and keeps the dimension (two undo steps).
  - Shelved, unverified: tx199-font-pick s21 (click into the Text box with the font list open selects all; live puts
    the caret). Patch ~/tmp/skasm-tx199-sketch.patch (click_places_caret on the sketch Text area) + test
    ~/tmp/skasm-tx199-test.rs (local host); the GPUI test passes without the fix, so verify by a tx199 replay first.
  - sc194-cpat-delete-seed s39 needs a live capture of what the click on the seed selects (state shows nothing).
- 12-11 17:54 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED ac18dfff 17:50 (lead). NEXT: land the UNLANDED stack below from skasm-mac (tools/tiers/land.sh) once rp25
    looks right (rp25 app build finished; replay output ~/tmp/skasm/rp25.out on x9).
  - (was) QUEUED ac18dfff (skasm-mac, 3 commits: f4cc21fb's work a9f0077f + 3b4e7679 hidden-sketch + af3f8479). f4cc21fb and
    3b4e7679 FAILED on Linux (lavapipe): a_shift_click_on_a_line_along_a_texts_baseline_adds_the_box_line. The text
    box-line rule leaned on sketch_reach_pick's distance tie between the coincident line and box bottom; now the nearest
    text box line in reach wins outright (sketch_hover_pick). Verified on vibex9 before requeueing: RUN GPU-PICK TESTS ON
    vibex9 (Linux) TOO, not only the Mac.
  - UNLANDED on skasm-mac after ac18dfff (land once ac18dfff's result is in): 06a46b0f q on a text picked by its letters
    (pressed_region) toggles construction mode, no refusal (tx161-click-q s33); the letters' drag hint lasts live's 5 s
    (tx177-drag s33); a Fix on a text box's sides is exported (in_text_box filter, tx161-fix-drag s32); 2c0a3d32 Enter
    on a conic's rho box as it stands stores no expr, no undo step (om190-conic-undo s29); f63e0a98 a pasted text reads
    as its 5 box lines (ui_script whole-text collapse skipped while selection_is_pasted, tx161-copy-paste s36).
  - rp25 (x9, 06a46b0f build) running: tx161-click-q tx177-drag tx161-fix-drag + regressions tx161-box-q text23-move-drag
    tx161-horizontal-mixed. Out ~/tmp/skasm/rp25.out (script rp25.sh). conic-undo / copy-paste need the next build.
  - rp24 (24 open diffs, all still differ). Not ours / waiting on live2 (REQUESTS 12-11 17:48, 17:52): tx466-font-width
    sets fonts by liveRead (unreplayable, retake asked); ea167-trim s31, us162-trim s60, us201-extend-to-used s62,
    cn195-dim-then-equal s38: live's Line / Dimension second click makes nothing (probe asked).
  - OPEN diffs worth work: om190-offset-ellipse/-spline, om204-offset-conic: live adds OFFSET + LINEAR 5 dim (edit box
    focused) for an ellipse/spline/conic offset (a spline copy); ours adds none (tools.rs offset: Distance + OffsetPair
    only for line/arc pairs; needs solver support for a spline copy's distance). us201-tangent-circle s62: live's centre
    VERTICAL to the used line's MIDPOINT (a point made there); our woken mids ignore it. tx199-font-pick s21: a click
    in the Text box after the font list opened selects all in ours, caret at the click in live (os_ui select_field
    dismiss eats the click). sc194-cpat-delete-seed s39: live's click at the seed's rim then Delete removes both
    CIRCULAR_PATTERN constraints, circles kept. Rest: cn163-midpoint-end-line, sp154-equal-arcs, sc194-fillet-two-corners,
    pg164-ell-drag-rim, ea167-drag-rim, dt157-aligned-rect-drag, us172-trim-top, us189-fillet-corner (rp24.out list).
  - Still OPEN: glyph selection kept through Esc (om204 s23-s38); sketch-delete-key-dimensioned s17 waits on live2
    DIM-LABEL-BOX-ISO.
- 12-11 15:21 RESUME HERE (newest; the blocks below hold where this doesn't say).
  - LANDED eb7bf916a1 stack (Construction lit only when ALL selected is construction; Shift box-line toggle).
  - QUEUED f4cc21fb (skasm-mac, one commit): label wins over geometry under it (s17 rule reverted, 5 ps-ui tests
    flipped; SKETCH-CLICK-DIMENSIONED-LINE reopened: live's s17 click must lie outside live's label box, compare boxes);
    Mirror: a LIT glyph takes the press with the line picked, selects it, drops the line (scene test; OM204 was an app
    bug after all: our sketchSelection kept the line, the replay read was right); Revolve… takes selected sketch curves
    (SKGAP-REVOLVE-EDGE); sketch Esc closes an analysis panel first (SKGAP-ESC-KEEPS-SELECTION; the test now presses
    the real Esc); a text's box line in reach beats the curve the GPU picked over it (tx161-horizontal-mixed s43:
    rp22 41/49, the GPU hovers the solid line 14 at (50,0), live picks JFB). Tests: scene 426, part-studio-ui 1149.
  - rp21: 3/3 match. rp22: cq173-mixed-q match; tx161-horizontal-mixed s43 (fixed in f4cc21fb).
  - QUEUED 3b4e7679 (folds f4cc21fb + a sketch hidden by its own Hide all sketches stays hidden on ✓/Revolve…,
    sketch-used-edge-menu-hide-revolve s19 row hidden; ps-ui test hide_all_sketches_hides_the_edited_sketch).
  - rp23 (f4cc21fb build): 4/6, 240/250. MATCH tx161-horizontal-mixed, om204-mirror-across, sketch-used-line-menu-rows,
    om190-offset-delete-copy. sketch-used-edge-menu-hide-revolve s19 Sketch 2 hidden (fixed in 3b4e7679).
    sketch-delete-key-dimensioned s17: ours labelHover at the click (884,457); live2 label-over-curve-1211 (2): in live's
    iso view the (15,-8) label wasn't over (15,0). Live's text "30.015" spans 53 x 13 px (normal view); om190's "5" box
    17 x 25 px. Compare our label box size/placement for a dimension placed 8 mm off a line in iso.
  - rp23 running (local task; if lost: build x9, bash ~/tmp/skasm/rp23.sh > ~/tmp/skasm/rp23.out): tx161-horizontal-mixed,
    om204-mirror-across, sketch-used-line-menu-rows, sketch-used-edge-menu-hide-revolve, sketch-delete-key-dimensioned,
    om190-offset-delete-copy.
  - OPEN: we keep a selected glyph through Esc (om204-mirror-across s23-s38: sc [1] survives Esc x3 and the Mirror
    click; live's flag reads 0 before s38). Check what clears it in live (Esc or the tool) before changing.
  - NEXT: rp23 results; label box placement vs live for sketch-delete-key-dimensioned s17; TICKETS rows rp12/15/16/17.
  - PARKED sc183-fillet-drag-arc s37: live W 75.03->79.48, H 40.07->35.24 (arc away from the pointer, R20 kept), ours
    81.04 / 32.90; no pointer-minimising rule fits; drag-solve weighting, needs a live sweep if it matters.
- 12-11 09:46 RESUME HERE (the blocks below hold where this doesn't say).
  - LANDED ad04dd95a1 (+dd1c325705, 109fed4cc7): cd463 drag, sc183 arc row, paste white-click ends Transform. Docs b9f2d0c9ee:
    DEPTH-1429 + DEPTH-2234 CLOSED; cp465 x2 + ar466 match (qa 12-10 run). vibex9 binary rebuilt 09:4x from main 07b0278ee8.
  - IN FLIGHT (skasm-mac, uncommitted, on main 07b0278ee8): sn200-tangent-end s24 fix in scene sketch_mode.rs infer(): a
    tangent crossing loses only to an ALIGNED crossing (sk31), not to HorizontalLine+OnCurve; tests added: scene
    a_line_ended_by_a_circles_tangent_point_ends_there, sketch inference a_line_near_a_circles_tangent_point_takes_it_over_level_on_the_circle.
    Full scene + sketch lib tests running on the Mac -> ~/noshape-host/skasm-tan.log (grep "test result|FAILED"). Green -> commit, land.sh.
  - rp18 (vibex9 tmp/skasm/rp18.out, new binary): confirm sc183-fillet-drag-arc, cd463-select-drag, us201-copy-paste,
    sketch-paste-follows-pointer, sketch-hover-construction-states, sn200-tangent-end (old code for sn200).
  - rp12-rp17 DONE (results in vibex9 tmp/skasm/rpN.out). Open diffs to work, by ticket:
    tx161-horizontal-mixed s43 Construction lit with text box-select + solid line: REQUESTS TX161-MIXED-CONSTRUCTION-BUTTON (live2).
    om204-mirror-across s39: our VERTICAL glyph tile [1,3] at the (7,10) click takes it (live: empty click deselects axis).
    tx161-mirror s48 (text click in Mirror keeps axis; hover entity 1073807420); om190-offset-delete-copy s38 selection 0/1.
    sc149-ellarc-below s17: live y +7.89 vs ours -7.89 looks like live's recorder (about text agrees with ours): parked.
    rp15: cn163-midpoint-end-line s41, sp154-equal-arcs s45, cn195-dim-then-equal s38 focus, sc194-cpat-delete-seed s39,
    sc194-fillet-two-corners s31. rp16: pg164 x3 (PG164-CENTRE-DRAG-RULE pending live2), pg164-ell-drag-rim, -ell-trim,
    ea167-drag-rim, ea167-trim, dt157-aligned-rect-drag, us162-trim, us172-trim-top, tx161-click-q, tx177-drag,
    tx161-copy-paste, tx161-fix-drag, tx199-font-pick. rp17: om204-offset-conic s35 focus, us201-extend-to-used,
    us201-tangent-circle, tx466-font-width. rp12: om190-conic-undo, om190-offset-spline/-ellipse focus, us189-fillet-corner.
    rp14: bk471-shell-pattern s267 titleState. TICKETS rows not yet updated with rp12/15/16/17 (do it docs-only).
- 12-11 05:43 RESUME HERE (the blocks below hold where this doesn't say).
  - QUEUED as one stack from skasm-mac: ca20bdcc25 (cd463 s49 solver follow_one_axis) + 935ddfa7f9 (sc183 s37: a hovered
    arc's row 39 px above where the hover began, psui test a_hovered_arcs_row_sits_above_it_clear_of_a_press_on_it).
    GLYPH-ISO CLOSED (lead): construction-states s27 live_defects from 27 (glyph-iso-1211), queued alone.
  - TICKETS rows stale: SKETCH-CONSTRAINT-PICKS-163-200 (cc192 ellipse Tangent already fixed + tested) and
    SKETCH-POLYGON-ELLIPSE-CONIC / USE-PROJECT / TEXT (dt157 collinear message exists). Rescores on vibex9:
    rp15 (26 constraint-picks takes), rp16 (30 polygon/conic/use/text takes, chained after rp15). Then fix what's left,
    update rows. Queue order: rp12 (running 05:41), rp13, rp14 (tx161: s40 stale hover?), rp15, rp16.
  - pg164-ipoly-drag-centre: live r 7.07 / ours 10.47 (scene probe confirms); live's rule unknown: REQUESTS
    PG164-CENTRE-DRAG-RULE to live2. sc183 row request answered (sc183-arc-hover-1211).
- 12-11 04:58 RESUME HERE (the blocks below hold where this doesn't say).
  - cd463 s49 FIXED in skasm-mac commit e4fcdab8ea (solver follow_one_axis: the other points keep their other coordinate
    where it still solves; drag_leaving takes the one-axis follow when no farther from the pointer). Scene test
    a_filleted_rectangles_corner_dragged_keeps_its_height. sketch + scene tests green on the Mac; psui sketch/drag running,
    then land.sh from skasm-mac.
  - GLYPH-ISO: the take's s27 is iso, not normal view; our tile is where live's iso tile is (+2/-4 px vs +2.5/-4.7). live2's
    capture (a) at that pixel gave the tile, the take gave line 1. Lead 12-11: live2 reruns steps 24-27 3x; split -> park
    s27 as live inconsistent, agree -> follow them.
  - sc183-fillet-drag-arc s37 (rp11, 14/15): the press on the arc's middle hits glyph margin 5: the hovered arc's row
    (Show constraints off) sits +6/+6 px off the arc's midpoint (sketch.rs glyph layout fallback `(x, y, 6+22k, 6)`), live
    drags the arc. REQUESTS SC183-ARC-HOVER-ROW asks live2 where a hovered arc's row sits; place it as live, then rescore.
- 12-11 04:40 RESUME HERE (the blocks below hold where this doesn't say).
  - rp9 (binary 03:48, e663bb51): cd458-fillet-arc-end-drag MATCH (44) + cd458-arc-end-hover, all sf468/sk37 fillet takes
    match except sf468-fillet-then-dims* s44 (parked live failure). tx161-horizontal-mixed now first differs at s40: the box
    drag from (-5,-5) selects 0 (live 2); UI-DUMP step 40: at the press sketchHover is still 5 (the line, stale from the
    s30 click, 236 px away): the press 60 ms after a jump uses the old hover. Not my s43 change (it only acts on a text
    entity). rp14 (chained after rp11) reruns tx161 twice + cd463-select-drag + bk471-hole-fillet/-shell-pattern
    (vibex9:tmp/skasm/rp14.out, groups in rp14/g1..g3) to tell flake from regression. If it holds: refresh the sketch hover
    at ToolDown when the pointer moved since the last GPU pick (sketch.rs ToolDown ~1993).
  - cd463-fillet-arc-end-select-drag s49: corner (30,0) dragged to (36,-4): ours' top goes 20.06 -> 22.04 (live stays).
    Scene repro (patch ~/tmp/skasm/cd463-probe.diff, NOT committed): a pinned rect's corner dragged with any off-axis
    pull raises the top (filleted +0.15 mm, plain +0.05; level drag exact). Solver drag (sketch solver.rs drag /
    drag_unplaced / drag_leaving): an unreachable target component leaks into free dims. Next ticket candidate.
  - rp10: sketch-hover-construction-states s27: live's click at (10,10) on selected line 1 toggles it off (2 left), ours
    takes glyph margin 3 (line 2's tile at (888,432), its box over line 1 at y~436) and leaves 1. live2 glyph-margin-1210
    (c2): in the normal view that tile sits 8 px ABOVE line 1, so line 1 wins. Ours places the tile on line 1: fix the
    tile's place (not the 5 px margin). sketch-hover-face s25 differs (geometry[3] y 20.35 / 14.65; not read yet).
  - BK471-DIM-TWO-PICKS: already fixed on main by 1f991c3b8b (UE470 fix, live2 dim-arc-1210: a dimension placed inside the
    closed region its two curves bound gives none); REQUESTS entry withdrawn. TO RESCORE (rp14 has 2 of its takes).
  - Rescores queued: rp11 (sc181/sc183 + sh455/hs442), rp12 (SKETCH-DRAW-EDGE-CASES 15 takes, row stale), rp13 (DEPTH-1429
    drawing takes dr443 + si451; every diff there has a fix in code). Outputs vibex9:tmp/skasm/rpN.out ('^score done').
## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
