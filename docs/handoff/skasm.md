# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-10 22:45 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 12-10 22:45 RESUME HERE. EDGE-WAKE was a misread: the used edge is reference_only (hidden, like live's external
  ref); rp3 hover-face s6-s10 = live. 4c25b307 stays queued (lead told 22:24). The real hover-face s11 diff: the 3-point
  arc's 2nd click aligns with the line's woken MIDPOINT and adds a visible point + MIDPOINT (link_mids in
  sketch_mode.rs); live none. Asked live2 (REQUESTS 22:41 ARC-MID-ALIGN, output live/skasm/dim-arc-1210/).
  - UNCOMMITTED in skasm-mac (next commit, run Mac psui `-- right_click menu analysis curve transparent isolate`, all
    green except the transparent test, rerun in flight (~/tmp/skasm/mac-probe.sh, out ~/tmp/skasm/mac-pr.out)):
    s38: the sketch menu's Curve/surface analysis… (3 sites in sketch.rs) opens the CurveSurface panel via
    analysis_tools.rs curve_analysis_from_menu (was the curvature color map); close_analysis_tool clears the sketch
    selection too; the sketch branch skipped for a menu model edge (`!(from_menu && had_pre)`); test in
    a_right_clicked_line_joins_the_selection_only_for_rows_acting_on_it (PASSED). s34: ui_script `over` includes
    isolate_panel_state in a sketch; mod.rs Escape exits isolate first in a sketch; test
    make_transparent_in_a_sketch_reads_over_it_and_esc_closes_it_first (fixed to select the Body; rerun pending).
  - PROBE test probe_glyph_iso_tiles (END of sketch_ui_tests.rs) prints our iso glyph boxes for GLYPH-ISO: read
    PROBE lines in ~/tmp/skasm/mac-pr.out, then turn it into a real test (live tiles: live/skasm/glyph-iso-1210/index.md)
    or DELETE it before committing.
  - bk471 BK471-DIM-TWO-PICKS (qa ticket, TICKETS.md line ~25): asked live2 (REQUESTS 22:41) whether live refuses a
    dimension placed at (4,16) between the two vertical lines or the take slipped; act on the answer.
- 12-10 22:2x: everything below QUEUED as 4c25b307 (stack with 527f1fbd); Mac model-core 24 / scene 380 / psui 78
  green. Next: GLYPH-ISO fix; read the 12-take replay (~/tmp/skasm/rp3.log, vibe2 rp3).
- 12-10 21:57 RESUME HERE (newest; the 21:42 block below holds where this doesn't say).
  - ALL UNCOMMITTED in skasm-mac (nothing landed yet this round). Order: Mac tests green -> one commit -> land.sh.
    The hover-face hunks are NO LONGER parked: live2 answered, they go in this commit (sm-face.diff obsolete).
  - In the tree: the 5 menu fixes + 2 tests (21:42 block); Hide all sketches: SketchEditor.hidden_here + psui
    sketch_hidden_here() so the edited row reads hidden (test hide_all_sketches_hides_the_edited_sketch);
    Select other in a sketch (sketch_select_other): imprinted region = "Face of Sketch 2" listed right after the
    sketch's curves, regions no longer at plane depth, planes PARALLEL to the sketch dropped (was: own plane), no part
    rows in a sketch (behaviors start_select_other), edge-on planes within reach (model-core planes_along_ray gets
    `tol`; unit test extended); test select_other_in_a_sketch_on_a_face (multiset + first row, like the sel27 tests).
    Text from behind: sketch_hover_pick, seen from the plane's back (forward . normal > 0) the sketch's own
    non-imprinted region under the pointer beats a part FACE (is_imprinted_region helper). EDGE-WAKE: pointer move
    wakes a plumb/level model_lines edge within 9 screen px of a Line's anchor (no rest), so the parked
    square_to_woken_level_edge gives PERPENDICULAR; scene test a_line_square_to_a_woken_plumb_model_edge_is_perpendicular
    extended (0.8 mm -> perp, 3.65 mm with no rest -> horizontal).
  - 22:05: the first Mac run failed only hide_all_sketches_hides_the_edited_sketch (a NEW sketch isn't in the studio; its
    row is ui_script's hard-coded new-feature row): that row now reads sketch_hidden_here(), the studio assert dropped.
    Rerun: mac-all.sh in flight (~/tmp/skasm/mac-all.out).
  - Runs in flight 21:57: Mac ~/tmp/skasm/mac-ps.sh (old filter) then run ~/tmp/skasm/mac-all.sh
    (`NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat ~/tmp/skasm/mac-all.sh)"`: model-core interaction::,
    scene sketch_mode::, psui filters incl select_other/hide_all). vibe2 build + rp3 (now 12 takes incl
    sketch-hover-face, sketch-hover-construction-states, face-menu-select-other, sel27-other-keeps-pick) ->
    ~/tmp/skasm/rp3.log. Before rp3: 4/8, 340/383.
  - Expected leftovers: Select other ORDER among the block's faces/edges differs between live's two sketch takes
    (used-line s28: F, Front plane, F, F, E, E; face-edge s27: Front plane, F, F, E, F, E): not derivable, multiset only.
  - live2 answers (live/skasm/*-1210/index.md): GLYPH-ISO: in iso every tile is 1 glyph; line 1's HORIZONTAL tile
    sits 11.5 px BELOW its anchor (lo (0.31,1.08)), VERTICAL glyphs anchor at the line ENDS (point tiles), so (10,10)
    hits the line. Ours puts a 2-glyph row on line JFB (likely the VERTICAL on the line row): next fix, in sketch.rs
    `line_side` branch (~6425). SPLINE: live varies take to take (3 vs 5 HORIZONTAL with the same clicks; end stays
    at the click y -4.57): hover-spline s18 is live variance, not a target; HORIZONTAL is a point + external (origin).
- 12-10 21:42 RESUME HERE (newest; the 20:40 block below holds where this doesn't say).
  - cg573-stack MATCH on the 394ab6c3 tree (vibe2 replay 20:59). c963ae27 + 394ab6c3 queued (lead reports).
  - UNCOMMITTED in skasm-mac (besides the parked hover-face hunks, ~/tmp/skasm/sm-face.diff: `git apply -R` it
    before committing, re-apply after), live2 gap-take fixes, Mac part-studio-ui filtered 70/70 green 21:3x:
    - app ui_script.rs: `field:X` falls back to `button:X` (text dialog Bold toggle).
    - sketch.rs menu `item`: Zoom to fit/selection, Select other…, Align view, View normal to(+ sketch plane), Hide
      other/all sketches leave the right-clicked entity unselected (live2 sketch-used-line-menu-rows; Extrude…,
      analysis keep it). Test a_right_clicked_line_joins_the_selection_only_for_rows_acting_on_it.
    - sketch.rs view_sketch_normal_from_menu (+ viewport animate_to_direction_keeping): the menu's View normal to
      sketch plane centres on the sketch outline box (text: its box, not letter outlines; edit at 21:3x NOT yet
      compiled), empty sketch turns about the right-clicked point. Live matched exactly (22.511, 7.71) in
      background take. Test view_normal_from_the_menu_keeps_the_right_clicked_point_or_centres_the_outline.
    - ps ui_script.rs: a Section view in a sketch reads as the dialog, dialogs [sketch, section] (planes-section MATCH).
    - behaviors.rs hide_sketches: Hide all sketches hides the edited sketch too (used-edge-hide-revolve s12).
    - tests/ui-parity/sketch-background-menu-normal-confirm.json ours_on: (3.5,4) then (15,12) (background, not a glyph).
    - Next: compile (Mac mac-ps.sh filter "right_click menu section normal"), replay ~/tmp/skasm/rp3.sh on vibe2
      (a run was in flight 21:4x, log ~/tmp/skasm/rp3.log), commit (yekta), land.sh from skasm-mac.
  - Open after that (rp3 21:26): Select other… lists in a sketch (used-line s28, face-edge s27): live has "Face of
    Sketch 2", Front plane, no "Part 1"/Top plane; behaviors.rs start_select_other (many takes, careful). text take
    s35: after View normal flips to the back, ours' rclick (15,12) hits the part face, live the text (edited sketch
    picked through the part from behind?).
  - REQUESTS (no answers yet 21:42): GLYPH-ROW-ISO-SELECTED, SPLINE-HORIZONTAL-PAIRS, MODEL-EDGE-WAKE-PASS.
- 12-10 20:40 RESUME HERE (newest; the block below holds where this doesn't say).
  - QUEUED 394ab6c3 (skasm-mac, with c963ae27): cg573-stack s79 Equal fix: a line held only in direction (Parallel,
    Perpendicular) is still stretched from its start (place_second_line `holds`); test
    equal_shortens_a_line_held_only_in_direction_from_its_start (live's numbers). Mac sketch_mode 380 pass.
  - REQUESTS MODEL-EDGE-WAKE-PASS (20:37) for the parked hover-face diff (edge wake on a single pass, reach).
- 12-10 20:36 (older; the 17:57 block below holds where this doesn't say).
  - QUEUED c963ae27 (skasm-mac, folds 907b3c10): fixes 1-3 (sk547 s25 Line start midpoint POINT with the line; sk547
    s37 Trim drops a selection only when the pointer comes onto a curve; es564 s43 region pick drops a dimension). The
    walk (f5ec7353) is on main. Mac sketch_mode 379 pass.
  - Walked replay of the c963 tree + hover-face (vibe2 ~/tmp/skasm/rp2t, 20:0x): sk547, es564, hs442-presel-trim,
    hover-dimension, cn163-sym-lines MATCH; cg573-stack s79 (x 3.5797 live / 6.4071 ours); hover-face s6; construction s27.
  - hover-face s6 UNCOMMITTED in skasm-mac (also ~/tmp/skasm/sm-face.diff): square_to_woken_level_edge never fires in the
    app: the walk crosses the model edge in ONE move (snap-trace step 5: OnCurve 1 px off, next move none), so the 60 ms
    EDGE_WAKE_REST never passes and woken_edge stays None. Live gives PERPENDICULAR: either live wakes on a pass or its
    edge reach is wider (2 moves). Needs live's edge reach/rest on a walked pass; parked (don't land the rewrite as is).
  - construction s27 CAUSE: ours' press at (10,10) (both lines + Front plane selected) lands in a constraint glyph tile of
    line JFB (traced: DragState::Glyph constraint 3) and the glyph release drops the entity selection; live's click hits
    the line. Line glyph rows sit off a slanted iso line along screen x (sketch.rs `line_side` branch, -10 - 11(n-1) +
    22k): a 2-glyph row reaches the line. REQUESTS GLYPH-ROW-ISO-SELECTED (20:34) asks live2 for the tile rects.
  - hover-spline s18: REQUESTS SPLINE-HORIZONTAL-PAIRS (19:31). n-yarrow-empty already matched.
  - Next: cg573-stack s79; the two REQUESTS answers; replays: `ssh vibe2 'bash ~/tmp/skasm/rp2t.sh'` (T= inside), build
    `NOSHAPE_RB_HOST=vibe2 tools/tiers/rb.sh cargo build -p noshape` from skasm-mac (TOUCH edited files first: rb.sh
    kept old mtimes once and the build was a no-op).
- 12-10 17:57 (older; the 19:25 block above wins where they differ).
  - QUEUED 6437a5cf (skasm-mac): ue470 fix (closing level onto the start's model edge stays HORIZONTAL) + tr171 fix
    (the Transform square takes a press anywhere on it + 3 px: ours missed live's press by 1.3 px; the triad sits on the
    line's start, so (15,16) is by the square, not the Y arrow). Mac: noshape-sketch + part-studio-ui full green.
    tr171 replays (vibe2): default-yarrow-empty, n-yarrow-empty, arrow-click, ring x3 match; jsdrag x5 differ s28
    (no drag step in their scripts: untouched). qa re-arms 28 ue470 takes (qa-v-ue470g1-g4) when this tip is green.
  - QUEUED f5ec7353 (skasm-repin): the walk (replays walk the pointer in 10 px steps for takes of live's 12-08.10 recorder)
    + SCORE paragraph. A/B 20/20: PASS sketch x4 (sk550-trim-wide-drag, cp465p-as-is/-hover-1500-900/-hover-963-300);
    ec499-line failed once, 4/4 reruns match (flaky). Lead, psui, qa told.
  - IN skasm-mac, uncommitted (Mac tests started 17:50, ~/tmp/skasm/mac-cq.log): construction_shown's q-from-selection rule
    also needs no model pick (live sketch-hover-construction-states s20: a click adding the Front plane turns Construction
    off; ours stayed lit). Test in construction_mode_as_live. Commit + land.sh from skasm-mac if green.
  - psui's 4 inference takes (with the walk, repin build, ~/tmp/skasm/inf4 on vibe2): hover-dimension MATCH;
    hover-construction s20 (the fix above); hover-spline s18: live's 2nd spline's last point y 3.425 for a click at y 0,
    ours 0 (odd live; look later); hover-face s6: live PERPENDICULAR / ours HORIZONTAL: line (3.65,4.69)->(13.5,4.69) on
    the block's top face; ours' click 1 snaps OnCurve to a model edge (trace step 5 "model snap edge over AlignVertical"),
    step 6 Horizontal. Live picks perpendicular to that edge. Next after sk547.
  - sk547 (traces vibe2 ~/tmp/skasm/sk547t walk, ~/tmp/skasm/sk547n no walk): live makes NO line from the Line clicks
    (15,3),(15,15) and its 1st Escape leaves the tool (no chain): ours-before alike (no inference during the moves). With the
    walk the 2nd click's path wakes the line's Midpoint, the click lands AlignVertical with it, and ours makes a POINT at
    the midpoint + MIDPOINT. Why neither makes a line is open: reproduce in a scene test (line (5.16,5.07)-(25.06,5.07),
    Line tool, hover path then clicks).
  - es564: with the walk it differs at s47 (A/B run: s43): timing-like; trace after sk547.
  - live2's sketch gap takes (83e0a9e6 text bold/italic/flip + used-line menu; ac2435eea3 face-edge menu rows,
    hide-part, background normal-confirm, line-menu planes-section, used-edge hide-revolve): replay once on main; check
    ours leaves the sketch after Extrude... + Escape.
  - Scratch: vibe2 ~/agents/skasm-glyph/target removed (landed). skasm-mac target on vibe2 holds a traced build (trace
    lines were scratch only, not committed).
- 12-10 14:20 RESUME HERE (newest; the 13:xx block below still holds).
  - Walk A/B (units skasm-walk9 / skasm-walk2 running; local wait was on "^EXIT" in both walk logs): 13:48 chunks 0 1 3 5
    done. PASS flips (sketch): sk550-trim-wide-drag, cp465p-as-is, cp465p-hover-963-300; FAIL flips: none. Still failing
    but changed: sk547-trim-hover-selected (s37 -> s25), es564-dim-click-empty (s47 -> s43, 47 -> 53/57). When both logs
    have EXIT: `python3 ~/tmp/skasm/flips.py ~/tmp/skasm/walk-vibe2.log ~/tmp/skasm/walk-vibex9.log`, report flips per area
    to the lead, one line each to psui and qa (ids from roster), look at sk547/es564, then land 20e0810e20 from skasm-repin
    (git checkout the sk28/sk36 take files unless a66d83b8 landed them; rm tools/ui-parity/run_main.py) with the PASS
    flips in SCORE. Then ue470 + tr171-default-yarrow-empty traces alone (one slot ticket).
  - NEXT after the A/B (lead 12-10 14:0x): sketch coverage vs live's universe is 116/156 (74.4 %, live2 2f11b832).
    Gap list: live/coverage/universe-gaps-1210.md (40 items). For each: does ours have the item at all? Missing = product
    gaps to build; the rest only need live2 recordings. Take the missing ones, most-used first.
- 12-10 13:16 RESUME HERE (newest; the blocks below still hold where this doesn't say).
  - QUEUED 463dda62 = ae95c59f7d seed (no flips chunks 0-3; not run at lane ends: us172-drag-body, un414-inch-sketch-dim-new,
    us162-q-mode, ue470-width-80, us189-q-twice: rerun alone).
  - QUEUED stack f83ede92 (skasm-mirror): 904939b4 arc MIRROR; 57e1f2ed text box lines 3+ picked: no measure (psui's
    text23-box-select; ours box 64.884 wide vs live 64.949: font advance widths, open); f83ede92 cn163 mirror_second_line
    slides by the MIDPOINT, length kept (live batch-1210b a/b/c exact; 11-18's API line went by its start).
  - Walk A/B: ~/tmp/skasm/flips.py walk-vibe2.log walk-vibex9.log (flips per area). Chunks 0-1: PASS sk550-trim-wide-drag;
    sk547-trim-hover-selected fails earlier (s25: ours-after adds a "point" on the (15,3)->(15,15) clicks; live and
    ours-before make nothing there; tool null in both states): look before landing 20e0810e20.
  - qa TRANSFORM-FOCUS-AFTER-DRAG: GPUI test a_transform_arrow_drag_stays_pending_through_an_empty_click_and_applies_on_the_check
    (uncommitted, skasm-mac) PASSES: drag pending through the empty click, ✓ applies. The replay differs: trace tr171-default-
    yarrow-empty after the A/B (with ue470).
- 12-10 10:29 RESUME HERE (newest; the 08:12 block below still holds where this doesn't say).
  - QUEUED 904939b4 (skasm-mirror): cc192 arc MIRROR = circle mirrored (equations Arc/Arc under hints.lines_only falls to
    the circular arm), mirror_lines_only moves the second arc onto the mirrored circle with its ends kept at their angles
    (live b601: ends (24.7162, 0.184)/(5.0232, 0.184) exactly); scene + ops mirror take arcs too; sketch + ops tests.
  - Lead's order: walk A/B flips per area (psui + qa lines) -> seed chunk 0 -> land ae95c59f7d -> ue470 trace alone.
    10:18 both A/B hosts' slots were held (vibex9 qa uishards since 08:35, vibe2 bool gate since 07:21); lead told.
    1/20 A/B tickets done (before 0: 31/54). skasm-r9h (chunk 0) queued on vibex9.
- 12-10 08:12 RESUME HERE (newest; supersedes the 01:33 block; the 23:58 block below still holds where this doesn't say).
  - LANDED a6033ac1 stack as 00982bf8 (Symmetric, s29, ue470 psui test, sk575, glyphs). 67c9dc25 (rim TANGENT within
    INFERENCE_PX 7.5 px of the touch point; live b590, rim592) FAILED on a rebase conflict; rebased clean, QUEUED 9343dc89.
    QUEUED a2a818c4 (skasm-repin): sketch-mirror-preselected-batch re-pinned to live2's 12-10 re-run (no TANGENT at s16).
    sketch-trim-drag keeps its 11-19 pin (only live's view scale moved).
  - 10 px path walk (lead 12-10: I own it; psui's NOSHAPE_UI_WALK copy dropped): 20e0810e20 in skasm-repin (run.py sets
    NOSHAPE_UI_PATH_STEP_PX=10 for takes whose app.recorder has live2 >= 2026-12-08.10; ui_script walks the approach
    in max(3, ceil(d/10)) moves, as live2's recorder). NOT landed. Lead's conditions: (1) A/B all walk takes (536 + new
    sk28/sk36 = 538, ~/tmp/skasm/walkc0-9.txt) before/after, flips per area (scenario "area"); (2) one line each to psui
    and qa with their flips; (3) flips to fail looked at before land, flips to pass into SCORE with the land. Then the
    sk28/sk36 re-pins (live2 queued a66d83b8 + 2a7ca76c7e).
    A/B units: skasm-walk9 (vibex9, chunks 0 2 4 6 8, log ~/tmp/skasm/walk-vibex9.log) and skasm-walk2 (vibe2, 1 3 5 7 9,
    walk-vibe2.log). One binary per host; before = tools/ui-parity/run_main.py (UNTRACKED copy of main's run.py in
    skasm-repin), after = run.py. Remote outputs ~/tmp/skasm/walk/out-K-MODE. Lines "before K name: ..." / "after K ...".
    skasm-repin's working tree ALSO holds live2's new sk28 + sk36 takes uncommitted: before land.sh, `git checkout` those
    two files and delete run_main.py; don't edit skasm-repin while the A/B runs (rb.sh syncs it each ticket).
  - Seed check (ae95c59f7d, skasm-seed): chunks 1-3 no flips ("not run" lane ends: us172-drag-body, un414-inch-sketch-dim-
    new, us162-q-mode: rerun alone). Chunk 0 failed twice (disk guard ate the binary; then qa's orphaned Xvfb :471-473 on
    vibex9, lead told). Seed displays now :481-483. Rerun unit skasm-r9h -> ~/tmp/skasm/s0c.log ("EXIT"). Then land
    ae95c59f7d from skasm-seed with the flip list to the lead.
  - r9b replay (vibex9, glyph build): 9/15. Match: cg573 place-points/-curves/lines-z4, cc206, cn163 points/line-first/
    circles, cc153, us201. Differ: cg573-stack s79 (geometry), cn163-sym-lines s54 (x 22.99 live / 26.11 ours),
    cc192-symmetric-arcs s58 (arc end y 0.184 / 0), ue470 x3 s101-102 (ours lacks HORIZONTAL on the closing line; same
    geometry; the psui test passes with and without 400 ms hovers: uncommitted variant in skasm-glyph + skasm-mac).
  - live2 batch 601 (live/skasm/batch601-1210/summary.md, refs + coordinates per step):
    1. Midpoint wake on a 10 px walk: wakes at 2/4/6 px off the line (MIDPOINT + VERTICAL), not at 8/10/14 (ours: the
       midpoint's snap reach; check sk28/sk36 in the walk A/B).
    2. cc192 s58: live's arc MIRROR mirrors the CIRCLE only (centre + radius), the arc's ends float (right arc ends at
       y 0.184). Ours (crates/sketch/src/equations.rs, Symmetric Arc/Arc) pins sa<->eb + SymPerp: ends at y 0. Next: in
       the Symmetric tool (scene apply_constraint_tool's `lines` -> lines or arcs, `mirror_lines_only`), and in equations
       Arc/Arc under hints.lines_only, mirror centre + equal radius only. Keep the serde name `lines_only` (saved docs).
       cn163-sym-lines s54: live's right line is the infinite-line mirror (start (19.83, 0) on y = 0 from its HORIZONTAL
       to the Origin), end (22.99, -3.20); ours places it by mirror_second_line (keeps length) -> end x 26.11. Live's end
       rule unclear (not the foot of the old end, not the kept length): ask live2 for one more take before changing.
    3. ue470 s101: line 1 PERPENDICULAR to the external edge, line 3 HORIZONTAL; ours drops line 3's HORIZONTAL. The take
       does NOT use "u": its first click on the model edge projects it. Test variant
       a_chain_from_a_model_edge_back_onto_it_is_level_in_the_app (uncommitted in skasm-glyph; synced to skasm-mac) runs on
       the Mac: PASSES (not reproduced, as the used-edge and hover variants). Next: replay ue470-delete-right alone with
       NOSHAPE_SNAP_TRACE=1 (part-studio-ui sketch.rs) in a slot ticket after the walk A/B and read the s101 inference.
- 12-09 23:58 block.
  - QUEUED 0d62ef25 from skasm-glyph (5 commits, folds c148361d): glyph layout, sk575 centre wake, TICKETS, and the
    Symmetric fix (what_moves: the pick right of the axis start->end is mirrored, any pick order; fits all 9 live
    Symmetric takes; test in constraints_on_curves_move_the_curve_live_moves). Mac: scene 410/410, psui 1097/1097,
    clippy clean. Lead told. Fix forward in skasm-glyph if it fails. 66db69e2 (skasm-occt) still queued.
  - Windows CI tool-list P0: explained to the lead, no change (scheduled CI tests refs/tags/last-green; run 48408668816
    tested pre-cut baf59248; main 37592 Linux / 37621 CRLF-forced < 38000).
  - Seed chunks (then land ae95c59f7d from skasm-seed, flips to the lead):
    chunk 0 on vibex9: unit skasm-r9c waits for qa's compat-remote9x slot ticket (or 00:35), then before + after
    (log ~/tmp/skasm/s0.log, ends "EXIT"). Uses the glyph binary already on vibex9 (no build).
    chunks 1-3 on vibe2: unit skasm-s2b (log s2.log): chunk 1 before 60/79 (4194/5651 states); after running.
    Compare `before K` vs `after K` lines per take.
  - cg573 app replay: unit skasm-r9b waits for EXIT in s0.log, then builds skasm-glyph (now rebased, takes tracked)
    on vibex9 and replays cg573 place-points/-curves/stack/lines-z4-collision + cc206/cn163 x4/cc153/cc192/us201
    Symmetric takes (log r9b.log). Expect place-points to match; place-curves s29 still differs.
  - place-curves s29 waits on live2's answer (how far past a line's end a circle's rim takes TANGENT); live2 has it next.
  - dr463 s23 answered by live2 (dr582-balloon-three-picks, 46353739): live's Callout panel never closes by itself;
    ours staying open is right. Leaders snap to the edge midpoint; the number follows the part (1, 2, 1).
  - ue470b (old takes) s102: ours lacks HORIZONTAL on the chain's last line onto the used right edge although scene test
    a_chain_closing_level_onto_a_model_edge_is_horizontal passes: the app path differs (psui snap_to_hover ->
    unhovered_snap -> apply_external_snap; own-entity hover?). Needs a psui test (sketch_on_top_face + Use) or a replay
    with logging. skasm-v2 stopped.
- 12-09 23:21 block (superseded where the 23:53 block says so).
  - QUEUED 66db69e2 (skasm-occt: SQLite ARM race fix + MCP tool list cut) and c148361d (skasm-glyph, folds 130d450b:
    glyphs once per constraint, arc row 20 px out, hit squares; sk575 centre wake 171281d348; TICKETS). Fix forward
    in that worktree if one fails.
  - r575 replay (vibex9, build of 171281d348, out ~/tmp/skasm/uip-r575 there): sk575 x3, cg573-act-click/delete/hover/
    rclick/shift, cg573-place-lines, dm455, sk553-extend MATCH (11/13). Two open:
    (1) cg573-place-curves s29: ours TANGENT on circle 2 (radius snapped 14.59 to the line's infinite extension, touch
        point 15.5 mm past the end; `circle_tangents` in scene sketch_mode.rs uses the infinite line); live none.
        REQUESTS "how far past a line's end" filed; fix once answered.
    (2) cg573-place-points s71: Symmetric on points (53,20) then (72.5,23) about a line: live keeps the FIRST point and
        moves the second to (77.08,17.31); ours moves the first to (58.83,24.97). Find where an added constraint picks
        what moves (ConstraintTool::Symmetric at sketch_mode.rs ~10926 builds it; the solve after adding it decides).
    cg573-stack + cg573-lines-z4-collision (queue branch 776dfea9-f5f50a9c): replay once landed. Point tile offsets:
    ours 17.07 px = live leaderOffset 0.8536 x 20 (live2's 17.5 is pixel measurement): no change.
  - SEED ae95c59f7d (skasm-seed) STAYS (DECISIONS 76ad9cf2ae; from B571 on a take's own show_constraints_account).
    Chunk 0 runs on vibex9 after r575 (unit skasm-r9, log ~/tmp/skasm/s0.log, before then after). When both done:
    compare as `before 0`/`after 0` lines, land ae95c59f7d from skasm-seed, send the lead the flips. Old pre-glyph
    chunk 0: 61 -> 60/79 (te455-trim-hover lost; ex538-thin). Chunks 1-3 on vibe2 (unit skasm-s2b, log s2.log, build
    of 171281d348 there): flips to the lead after them.
  - Unit skasm-v2 (v2.log): rp7 ue470b + dep7, rp9 on vibe2 (old build); its seed iterations are no-ops.
  - dr463-balloon-second-pick s23: live's Callout panel closes during a wait with no input (that wait took 27 s):
    REQUESTS retake filed, no rule guessed.
  - HOSTS: vibex8 gone. Crate tests: rb.sh NOSHAPE_RB_HOST=ymini / ymini2 from skasm-mac (detach at the change's HEAD).
    Replays: ~/bin/slot on vibe2 or vibex9 (lead names which), parts <= 90 min.
- 12-03 17:27 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread pinned to Bbedward. Ids only from /root/lead-scratch/roster.md.
  - QUEUED 5cd1de87 from worktree skasm (branch skasm-core7), 5 commits: measure canvas Origin, spline reach P0,
    circle 7 px + part midpoint P0s, the line/ellipse 7 px test, End cap Offset. It folds 8b8042a2/b0aa138a (8b8042a2
    conflicted with psui f7e29253 in measure_matrix_tests.rs: my tests now sit above the_measure_matrix_matches_lives_files,
    clean in both orders). The lead reports lands; on a failure, fix forward from worktree skasm.
    After the land: close TICKETS rows FEEL-SKETCH-SPLINE-PICK-REACH, FEEL-SKETCH-CIRCLE-REACH-7PX (qa widened it to
    the line and ellipse: covered, test clicks_7_px_off_a_sketch_line_and_ellipse_take_them_as_live),
    FEEL-SKETCH-OPEN-PART-POINT-PICK and END-CAP-OFFSET-ERROR (docs-only from this worktree).
    Sketch picks: OUTSIDE_SQUARE 5.5 (live's 5 px round the pointer's pixel); eval.rs screen_box_distance_to measures
    curves through a polyline. Tests use StandardView::Trimetric (qa/live takes' default camera, not Isometric).
    End cap: loop_offset.rs offset_outward (carriers moved, joined, bridged, outer_boundary, merged); `joined` ignores
    carrier meets farther than 100x the profile size (40-4093's slot wall and lip step are parallel but for rounding).
    Oracle 216/216 (dump test removed; old dump_all is in /root/tmp/skasm/loop_offset.rs.bak, checkdump.py with
    /root/tmp/skasm/venv/bin/python3). Last round t139 (Mac): model-core lib 149, sheetmetal_frames 10, clippy clean.
  - QUEUED 75c75c0e from worktree skasm-sw93 (2 commits, also on skasm's branch after 5cd1de87): sw93 Sweep fails
    as live: path running in the profile's plane where nearest it (solid_a.rs along_its_plane, SWEEP_SELF_INT) and an
    empty OCCT fuse of solids (eval.rs, non-manifold error, part kept; twisted sweep about the block's edge). T1s
    features_a a_sweep_along_the_profiles_own_plane_intersects_itself, a_twisted_sweep_about_the_parts_edge_is_non_manifold.
    sw93-scale-flip already matches (live INFO = list state ok). After the land: close SWEEP-FAILS-IN-LIVE.
  - 12-03 16:3x: TAB-DRAG-DROPS-AFTER closed as the scenario's: r69 tab46 18/18 + doc-tab-drag-reorder 2/2; QUEUED
    4b4c6270 from this worktree (tab46 drags without "edge", row closed). Mac: app workspace_tests 21/21.
  - cs105 QUEUED 7897e1a1 from skasm-cs105 (folds 0cf0bde5): surfacing.rs energy_patch: 5x5 bicubic over the points'
    box, min ∫|Suu|²+μ|Suv|²+μ²|Svv|² (live's energy, exact on all 8 takes), points hard, Su/Sv at the Normal's point;
    μ and the turned tangent's size are PROVISIONAL power laws of the aspect along the Normal (provisional_energy_fit),
    fitted to live/skasm/cs-bspline-1203 + cs-bspline-vary-1203: area vs live row1 −0.20%, both −0.20%, sq +0.66%,
    wide +1.01%, yedge −2.19%. Mac kernel tests + clippy green; c2-constrained-surface unchanged (4/5, no Normals).
    TICKETS note eaf05a36b2. Open: live's μ rule (it isn't any integral ratio of the final surface), its knot
    refinement toward the Normal (yedge 7x4, sq 5x6), the z5 take (tilted points, untested). Scripts
    /root/skasm-scratch/cs105/ (ana5.py identifies μ/tangents per take, sim.py/rule.py replay our rule). After the land:
    keep CONSTRAINED-SURFACE-NORMAL-EDGE open (provisional).
  - Sketch family (lead 16:4x: lowest in qa's suite, feel first). r71a (14 sketch-hover/-used): 5/14, 636/841;
    r71b (16 sketch-used): 15/16, 1451/1454. Local copies of ours: /root/tmp/skasm/ours-h*.json; r71b states on vibex8
    ~/tmp/skasm/uip-r71b. Live states: tests/ui-parity/live/<name>.json. Our recorder records no hover: compare live's
    "hover" by hand.
    In flight (12-04 11:27 UTC), worktrees under /root/projects/noshape-wt/ (lead told of every QUEUED):
    - QUEUED ebe548e8 skasm-sweepfast (P0, holds v0.4.84; replaces 3be8f78b, which failed 11:17 on a rebase conflict
      with psui 101688ad2d (in psui:1ace55bf): it makes along_its_plane pub on the line next to my insert). Now
      along_its_plane_at_an_end is its own fn, called first at Sweep's call site; clean with psui's commit in either
      order. Sweep tests 21+3 green (Mac). qa + lead told; qa re-checks on green. Delete vibex9 ~/tmp/skasm/hx/c-cli
      after. Follow-up once psui's lands: its custom opSweep (ops.rs) calls along_its_plane without the end check.
    - QUEUED 12676515 skasm-linemid (2 commits, all 6 sketch-line fails + mid-i). After the land: rerun the family.
    - QUEUED 8771c064 skasm-keyt (3 commits; folds f5f32485, which FAILED 13:21 on ops e2e::sketch_fillet_chamfer_offset:
      it asserted two R4 dims, now one + Equal as live four-corners). f5f32485's content: key-t s10/s11 (a constraint tool's pick drives the readout,
      dimension_skips_plane covers constraint tools); sk28 fillet (same radius -> EQUAL + the first box reopens; a click
      with the first box open only closes it, with the Equal box open it picks); label-over-line press with no hover;
      draft_undo keeps Select's selection; export skips an offset circle's centre; run.py sorts concentric circles by
      radius. Replays 59/66; the 6 others fail the same on main base 06ce6c66 (appearance-editor-rgb s5, sk36-offset-
      rect-then-width-edit s42, sketch-constraint-refusals s9, sketch-hover-over-d s73, sketch-offset-circle-inward s9,
      sketch-offset-too-large-inward s9: Offset's click selects the circle, live 0). Mac: scene 326, psui 943 green.
    - In 8771c064: 9192a106f5 an Equal fillet's value box opens at that fillet (DimEdit.at, label_pos; fillet_box_at),
      not at the session fillet's label (live sk28-vbox 12-04 12:25, /root/live2-scratch/l24/rt/out/sk28-vbox.json).
      Mac scene 326, psui 933, ops e2e 326 green. Replay box1 (vibex8 uip-box1): 13/14 fillet scenarios match;
      four-corners now fails s30 at .focus.kind live "none" / ours "other" (after the 4th corner's click; live's
      sk28-vbox read 38: no box then). FIXED in b2ca6370.
    - QUEUED aa5dfdd6 skasm-tangent (3 commits): Tangent arc tool's end aligns with its start (sk35 s23); a rect side
      dragged by its body moves only across itself (solver lives_line_body_drag `across`, sk34 edge-free-rect s27);
      Horizontal on a line from the Origin turns it about its middle first (level_lines on_fixed; live 30.83).
      Family replay tan1 (main) 8/15 380/453 -> tan2 25/30 911/933 (+drag16/sk34 drags, no regressions), tan3 2/2.
      Mac scene 329, psui 946. After the land: rm vibex8 ~/agents/skasm-tangent/target.
    - Family fails left: sk34-drag-corner-defined s60 (undo.undo live false / ours true); sk35-coincident-points-ba s15
      = live recorder lag (the -ab take reads 2 lines there), needs a re-take; sketch-parallel(-key) s9: live (12:25)
      has ONE VERTICAL on line 2's start (with the Origin); ours adds a second. A scene probe (3 approach moves + 8 on
      the point) gives live's one: the extra comes from the app replay's pointer path. Replay par1 with
      NOSHAPE_UIP_LOGS=1 (/root/skasm-scratch/bin/uipr2l.sh) for the UI-SCRIPT pixels.
    - Hosts (lead 12-04): targets on vibex8 only (vibex9 disk full 12:10; vibex9 linemid/textmid targets deleted,
      skasm-main/skasm-keyt there go once keyt lands). Mac: one reused worktree, /root/projects/noshape-wt/skasm-mac
      (git checkout --detach <sha>, then rb.sh from it); mac-prune caps ~/noshape-host at 120 GB.
    - DROPPED from keyt: replay Enter/Space KeyUp (/root/tmp/skasm/keyup.patch): it broke ~15 value-box takes (Enter
      opens the box, the KeyUp leaves focus none; live "other"). Real Enter also sends KeyUp: check whether the app's
      box loses focus on Enter's release (possible real bug). sk28-offset-box-ui stays open.
    - sketch-key-a s7: live reran 3x, stable (end 19.8427, r 11.0693): no mark. Ours (rep13 11-28) ends at 20.1181
      (1 px, iso): rerun on the current tree; notes /root/tmp/skasm/next.txt. text23 s24 46.429 vs 46.430 open.
    - 12-04 14:30 QUEUED b2ca6370 from skasm-keyt (folds 8771c064): + four-corners s30 (Equal box by its arc on screen,
      equal_fillet_box_at; four-corners 41/41) + sketch-parallel s14 (Parallel turns line 2 about its end held only by
      constraints). Live's 12-04 sketch-parallel re-take replays 15/15 (/root/tmp/skasm/par2live, js steps dropped; asked
      the lead that live land it; the 11-04 take fails s9: rest pixel 4 px off ours).
    - Committed after it, NOT queued: 66dcb05e94 (skasm-keyt) tool_up returns redraw when a drag moved nothing
      (moved_nothing vs drag_origin). Mac scene 332, psui 948, ops e2e::sketch 19 ok. BUT replay drag1 (vibex8
      uip-drag1, 30/34) still has sk34-drag-corner-defined s60 and sk34-origin-distance-then-width s25 undo true: psui's
      release path (ui.drag_release, sketch.rs ~2976) or the drag start must push the undo step too. NEXT: find it, then
      queue. Other drag1 fails: sk34-drag-edge-free-rect s27 (x 10.19 vs 9.63), drag16-sk-dimension-text s16 (a toast).
    - Then: live batch 150 Trim/Extend/Split (queued 7a2a989d) once it lands; 152 snapping next. sk36-trim parked.
    Open:
    - over-d: replay once b3c6a535/bdd3cec0 is on main, then recheck s100 + 107.
    - Dims: sketch-dim-arc-angle replay once live's e64803af is on main.
    - over-b s74: live slides the Fixed construction line's start to 29.8 (solver on an unsolvable sketch). Open.
    - sketch-hover-defined: replay once live's 1399bad3 is on main; drop its live_defects.
    - After the lands: rerun r71a/b (/root/tmp/skasm/r71?.list).
  - qa 12-03: measure check 17/20 on green 38113fd84; mmq-14 is the spline reach (in 5cd1de87, not landed then).
  - live a5fcab8a: EXTRUDED-CIRCLE-FRAME rows. Drop circle#14's allowance in measure_matrix_tests.rs when core lands it.
  - Mac rounds: /root/tmp/skasm/mac-t1NN.sh (t130 End cap round, t132 model suite); run
    `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits first.
    vibex8 is fine for builds when no qa timing run holds it (checked 13:23); lead: don't queue behind own Mac run.
  - ASM-INSERT-DROP-ANCHOR-SPLINE-PART parked P3 (431fcebfb3: harness canvas width + live's Parasolid loose box, which
    neither OCCT box reproduces). Delete face 2 parked.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
