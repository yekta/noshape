# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-16 12:55 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-16 00:0x RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - 12-16 15:42 STATE (newest). skasm-mac on main 69c6ca8c81, stack of 4, NOT queued yet (replay rp56 pending):
    b102cdba78 circle rim TANGENT to ANOTHER SKETCH's line (`sketch_line_tangent`, `sketch_lines` filled by psui
    `other_sketch_lines`; live's extrude never happened, the "edge" was Sketch 1's line); ui_script names another
    sketch's curve picked in a sketch an EDGE, no owner (live s63). Works in the app (rp51 s36).
    2c3ce3bdfd band edge rule + Dimension/Trim drop model picks + trim_started (drops curve points, keeps curves and
    lone points: matches jr1 trim-a/b/d) + a lone curve's end lights itself under Trim.
    a3c9650364 under Trim every lone curve lights whole (circle/arc reach 8.5 px, others 6.5), a free point lights, a
    fit point Trim dropped from the selection lights nothing (new `SketchEditor::trim_dropped`), a spline's end lights
    itself (handle arms aside). Test trim_lights_a_lone_line_a_free_point_and_a_spline_not_a_dropped_fit_point.
    f54a33c7b6 replay runner (crates/app ui_script.rs): a step with "jump": true is one move, its 0 px repeat too
    (it walked from the Trim button across the spline and dropped trim-d's selection, as live's walks did).
    - Tests (Mac t98/t99/t100): clippy clean; sketch 62, scene 462, psui 1263 + the new test ok. t101 = app clippy.
    - Replays: rp54p0/p1 (b61) + rp55 (b62, 12 of 22 seeds, slot timeout): trim-a/b jr1, none-g-line_end jr1,
      trim-e, offset-e match; trim-d jr1 s57 selection 1 vs 0 = the runner walk (fixed in f54a33c7b6). rp56 (b63,
      vibe2 ~/agents/skasm-keep/rp56.sh, local ~/tmp/skasm/rp56.log): trim-a/b/d jr1 + the 10 hms1216 seeds.
    - Not from this stack (-> lead): Measure readout "Point" + XYZ vs ours "Length" for another sketch's line
      (dim-c, line-c, none-c, offset-c, trim-c); drag-over lighting (none-f/g, line-g, none-g-point jr1 HORIZONTAL vs
      COINCIDENT: psui per the relay); offset-a/b s136/78 tool Construction vs Offset; offset-d s138 Offset keeps 2
      vs live 1 (handle dropped); line-h-iso s161 empty click in iso selects the Right plane in live, ours nothing.
    - Old walk seeds hms1215-trim-a/b/d--t1/t2 contradict jr1 (lone line, point dark): live2 to drop them.
    - NEXT: rp56 green -> land.sh from skasm-mac (diff --stat first), report, handoff.
    - QUEUE after the land (lead 15:4x): live2's drift check changed 8 sketch seeds my replays use (sk547 x3,
      sketch-line-on-line-mid i-v; relay live2-c153-0750.md "live drift check", rows queued as c46f8524): recheck the
      inference against the new rows.
    - QUEUE after the land (lead 12:5x): under Trim live lights a spline's fit points and the spline (jr1: hovering the
      fit point or the handle tip lights the same pixels as the spline); ours lights the arm at its tip.
    - Open: a-stop-quarter x4 (psui pixel-centre point square vs live at 8 px).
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
