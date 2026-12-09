# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-09 14:33 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 12-09 14:33 RESUME HERE (newest). FIRST (lead order): c30d917d FAILED in the land queue at 14:05 (tests, batch of 1):
  part-studio-ui `part_studio::sketch::ui_tests::a_double_click_on_a_fillet_arc_leaves_nothing_selected_with_real_events`
  (sketch_ui_tests.rs:13018; 1078 pass, 1 fail). e8c78dc1 folds it (CHECKING since 14:05), likely fails the same way.
  Fix forward in skasm-drag: read the test (and its sibling at :12993), likely 8ac1711533's fillet R label on the arc's
  end / dimension-click change catching the double click. Run `cargo test -p noshape-part-studio-ui --lib
  a_double_click_on_a_fillet_arc` on vibex9 (NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh), then the whole psui lib, then
  land.sh from skasm-drag, report the QUEUED sha to the lead.
  UNCOMMITTED in skasm-drag (tested: scene lib all pass, sketch onshape_ux new test passes, psui check clean; the
  psui sketch lib run was in flight): circle radius by a model edge TANGENT to it (apply_external_snap + link_edge_snap,
  test a_circles_rim_clicked_near_a_model_edge_is_tangent_to_it); extend reaching a line selects it (te150 s45 test
  updated); Trim keeps its selection on a glyph (`on_glyph` set by the host before pointer_move); tests
  trimming_both_arms_of_a_cross_leaves_one_coincident_at_the_corner (sketch) and
  a_slow_trim_drag_through_two_arms_of_a_cross_leaves_one_coincident (scene) both pass (dep6's trim diff was a build
  from before 8ac1711533); new GPU UI test a_line_tools_click_on_a_lit_glyph_selects_it_and_starts_no_line (live2
  glyph-click-line-tool-1209), not yet run: run it, fix if red. TICKETS has dep5/dep6 + live2 14:30 paragraphs.
  Commit all of it with or after the fix. dep2 (dr443) 7/7 match. ue470 replay (skasm-ue470 unit, log
  /root/tmp/skasm/ue470.log) still waits for vibex9's slot. Next replay takes: /root/tmp/skasm/next-replay.txt
  (cd458-arc-end-hover for qa, sk553 x5, sk550-trim-hover-selected).
- 12-09 12:50 RESUME HERE (older).
  - QUEUED e8c78dc1 from skasm-drag (folds c30d917d + 766e16a7a0 B547 offset: a click on the face under a pending
    offset places it). Mac: psui offset 7/7, scene, clippy clean. If it fails: fix forward in skasm-drag.
  - skasm-drag UNCOMMITTED: docs/TICKETS.md DEPTH-2234 "replay dep5 (B550)" paragraph; ride it with the next code commit.
  - dep5 B550 15/20 read: artefacts (trim-b-top glyph click; trim-wide-drag / trim-hover-selected burst moves);
    extend-(wide-)to-circle second HORIZONTAL: REQUESTS "skasm 12-09 12:45". B547 trim-hover-selected: REQUESTS
    "skasm 12-09 12:19". No code change until live answers.
  - Units skasm-deprun (dep2 dr443) and skasm-deprun6 (dep6 B553) still wait on vibex9's slot; logs /root/tmp/skasm/depN.log.
  - After e8c78dc1 lands: rerun sk537-tangent-arc-end-drag, cd458-fillet-arc-end-drag. Then delete skasm-b454's
    untracked sk537/sk542/sk547 take copies by exact name (after dep2/dep6 finish).
  - LEAD ORDER 12-09 12:50: 1. P1 UE470-SKETCH-CLICK-PICKS-RIGHT-PLANE rescore vs live retakes (d8815952/9681249266),
    fix; 2. sp466-handle-shorten s34 + cp465-paste-constraints s60; 3. DEPTH-2234 leftovers; then DRW441 drawing rows.
  - 12:53 state: ONE replay unit covers all of it: systemd skasm-ue470 (/root/tmp/skasm/ue470run.sh: waits for
    skasm-deprun6, then rb.sh vibex9 slot from skasm-drag; list in /root/tmp/skasm/ue470.sh: the 9 ue470 part-a takes,
    sp466-handle-shorten, cp465-paste-constraints, cd458-fillet-arc-end-drag, cd458-rect-corner-origin,
    sk537-tangent-arc-end-drag, dr441 dim-two-views/export-dxf/export-empty-drawing/insert-above-below/insert-diagonal/
    insert-esc-before-place/view-delete-parent). Log /root/tmp/skasm/ue470.log; outputs vibex9 ~/tmp/skasm/uip-ue470/.
    qa's own qa-v-ue470d/e units rescore all 28 ue470 too (/root/qa-scratch/suites/uipv-ue470d-1209.out).
  - Notes: sp466 s33/s34 fix b56c197173 and cp465 s60 fix 5106cbabfa landed AFTER the failing green f1c68b69: likely
    match now. DRW441 (qa run-0750 on 12-07): 7 of 13 matched; tab-name diffs ("Drawing 2") are take artefacts; the
    "Change to version…" drawing tab row exists now; dim-two-views s6: smart_click already ignores another view's
    pick, but if smart_pick finds nothing the click places (check the replay); view-delete-parent s3: live's rclick on
    the view landed on an edge (EDGE), ours VIEW: target resolution.
  - NEXT on resume: when /root/tmp/skasm/ue470.log ends "EXIT" (a local waiter watched it; it dies with the session),
    read its diffs (st5.py-style, outputs scp'd from vibex9 ~/tmp/skasm/uip-ue470/), fix in skasm-drag with tests
    (Mac via skasm-mac), commit with the uncommitted TICKETS dep5 paragraph, land.sh. view-delete-parent: our {"view"}
    target clicks the view box's centre (drawing_ui_state.rs ~45); live's landed on an edge at px (727,693).
  - vibex9's slot was held by a mistaken qa hold until ~12:50 (lead released it); vibex8 down.
- 12-09 12:10 RESUME HERE (older).
  - QUEUED c30d917d from skasm-drag: 4b2c057e75 (Perpendicular turns the later drawn) + 9b3ce257ab: drag holds the
    other points of a small undimensioned line/arc/circle group, releasing latest id first, Equal-only last
    (Sketch::hold_order in drag_hold.rs, hold_latest_first + SolveOptions::least_change polish in solver.rs); fillet R
    label stored on the arc's upper end, its box via dim_edit.at (gt479 pixel diff: 20 px label centred on T);
    dimension click clears curve selection; labels_inert() with a drawing tool; tests for B546 a-d, sk537 tangent arc,
    B553 slow drag-trim/delete, B555 box select. Mac (skasm-mac worktree, /root/tmp/skasm/mac-drag2.sh): sketch 287,
    scene 406, clippy green; vibex9 UI tests 57 ok. If the land fails: fix forward in skasm-drag.
  - B544, B553/b, B556 box select: = live after this land (probe notes in TICKETS DEPTH-2234).
  - REPLAYS (vibex9 slot, qa uishards held it from 07:17): dep1 22/28 (own-start fixed on main; tangent-arc + fillet
    fixed in c30d917d; drw431/dr454 already ticketed), dep3 sk542 11/11. Waiting: skasm-deprun (dep2 dr443),
    -deprun4 (B547), -deprun5 (B550), -deprun6 (B553). Logs /root/tmp/skasm/depN.log end in EXIT. sh455 retakes
    already match in dep1: no dep7 needed. NEXT: read each as it ends, ticket/fix diffs; rerun dep1's sk537-tangent and
    cd458-fillet after c30d917d lands. Then delete skasm-b454's untracked sk537/sk542 copies by exact name.
- 12-09 11:03 RESUME HERE (older).
  - IN FLIGHT, worktree skasm-drag (rebased on main 11:0x, untracked take copies removed: B547/B550 are on main):
    UNCOMMITTED fix in crates/scene/src/sketch_mode.rs place_second_line: Parallel/Perpendicular on two lines both
    free to turn turns the LATER DRAWN one whatever the pick order (`later_first`; live sk546-drag-perpendicular-end
    vs sk544-perpendicular-tool-sticky) + test `perpendicular_on_two_free_lines_turns_the_later_drawn`. Scene lib
    tests + clippy running on vibex9 as unit skasm-scene (log /root/tmp/skasm/x9-scene.log, ends EXIT n). If green:
    commit "skasm: Perpendicular on two free lines turns the later drawn, in either pick order (live sk546-...)" and
    land.sh. If an older test breaks, check whether its live take had the older line picked second.
  - B546 DRAG DIFFS (unit probe, zz_probe_b546 reverted; output /root/tmp/skasm/x9-p546.log) still to fix:
    (a) perp drag B's end (B drawn later): live B TRANSLATES whole, A stays; ours B's start stays and A turns;
    (b) parallel drag A's end (25,8)->(25,14): live A turns about its start, B turns about ITS START (end by least
    change, B 4.66,16.99-23.17,25.42); ours B shifts/turns about its middle; (c) Equal (B then A, A Horizontal),
    drag A's end along A to 28: live A slides whole keeping its length, B unchanged; ours A stretches and B grows;
    (d) line end Coincident on a circle dragged off the rim: live circle grows about a FIXED centre (r5.61); ours the
    centre shifts 0.3 mm (r5.30). Match: tangent, concentric, equal circles, midpoint follower, chain body. Drag
    solve: crates/sketch/src/solver.rs ~2349 (keep_far in drag_hold.rs). Theme: live keeps the undragged neighbour
    and a circle's centre put; (b) is the exception (the later-drawn B gives way).
  - B544 by probe/code: Horizontal 2 points, Coincident presel, Parallel, Equal (bigger changes), Tangent = live;
    dimension tool stays active, click elsewhere drops a typed value: existing tests. Horizontal on a circle ignored:
    not probed yet.
  - NEXT after that (lead 11:0x): B553 + B553b (ffa5dba0ee, docs/parity/sketch-dim-extend-dragtrim-depth-live-1209.json):
    unit-probe: held slow Trim drag trims every crossed piece (also at fit zoom), ONE UNDO PER PIECE (check
    trimmed_pieces); Extend = two clicks (line end, then target) + COINCIDENT, single clicks/drags nothing;
    dimensions: hover lights, click selects, Delete removes only the dimension (or only a glyph's constraint), text
    drag moves it. Fix what differs, a test each.
  - Drag-trim RULING (lead 10:4x): keep behaviours.md:54574 (drag trims each crossed piece); B550's no-op drag was a
    recording problem.
  - REPLAYS queued on vibex9 slot (systemd units, logs /root/tmp/skasm/depN.log end "EXIT n"): skasm-deprun (dep1
    DEPTH-SKETCH+sk537, then dep2 dr443), skasm-deprun3 (dep3 sk542), skasm-deprun4 (dep4 B547, from skasm-drag),
    skasm-deprun5 (dep5 B550, 20 takes). Lead nudges ~12:30. B547 6 claims and B550 trim/split = live by unit probe
    (TICKETS 55663d574a); file replay diffs in TICKETS rows DEPTH-2234/-1429.
  - DONE: 4066a45f landed 3283cf3e6e; e5cce65c landed 181a28bc3f, skasm-runpy removed; sh455 retake asked (REQUESTS
    skasm 12-09 10:33). Probe scripts: /root/tmp/skasm/x9-p5NN.sh + pNNNrun.sh (rb.sh on vibex9 as systemd units:
    background Bash dies with the session). Leftover: skasm-b454 untracked sk537/sk542 copies (b537/b542-files.txt),
    delete by exact name after dep1/dep3 run.
- 12-09 08:58 RESUME HERE (older).
  - NEXT (lead 12-09 08:5x): (1) B547 replays (live2 queued them; take files from live's branch / docs/parity); (2) read
    the dep1/dep2/dep3 replay results below and fix what still differs; (3) DEPTH-SKETCH rows in TICKETS (grep
    "DEPTH-.*(skasm)"): update each with the replay's verdict; sh455-line s21 and sh455-origin-vertical s11 are LIVE
    TAKE ARTEFACTS (redo turns true at a shot with no step: the take's cut probe steps), write that in their row and ask
    live for a retake; (4) P2 DRAWING-UI-RARE-SIGSEGV stays PARKED (row below).
  - LANDED 3d017ac3 as 3337dcb404 (SKT-CPARC-END-ON-ORIGIN + stack). e5cce65c (skasm-runpy, ta466 run.py): check it landed,
    then remove worktree skasm-runpy (exact name). skasm-b454 is free (its stack landed) but holds untracked take copies
    for the replays: tests/ui-parity/{,live/}sk537-*.json and sk542-*.json (lists ~/tmp/skasm/b537-files.txt,
    b542-files.txt): delete them by exact name from those lists once the replays ran (never commit them there).
  - QUEUED 4066a45f from worktree skasm-drag (alone): B537 sk537-end-onto-own-start: a drop that merges points and then
    fails the solve retries with allow_collapse, the merge target held (light = all other points): an H+V L closed on
    its start collapses onto it, no error. Test drops_onto_curves_points_and_an_own_start_as_live (rim, centre, midpoint,
    own start). Mac scene 399/399 + clippy clean. If it fails: fix forward in skasm-drag.
  - B537 (live fd9e7e0982, on main?) Mac unit probes at 0.1 mm/px: rim drop Coincident on the rim, centre drop merged, line
    middle Midpoint, Fixed start immovable, two selected lines drag together: all = live. Only own-start differed (fixed).
  - B542 (live snapshot 739b8e4abb, docs/parity/sketch-inference-depth-live-1209.json) Mac unit probes at live's
    0.178 mm/px: near-H/near-V snap, Shift off, chain perpendicular (Vertical) / oblique (none), Origin, onto a line end,
    no level snap to another point, circle centre on a midpoint (Midpoint), line from a circle centre, end on a rim (no
    Tangent): 11/11 = live, no change. sk542-rect-corner-on-line-end not compared (live's r drew its last-used Center
    point rectangle: a session artefact).
  - DEPTH-SKETCH probes: cd458-line-end-onto-end already = live on main (the end lands on the vertical's extension at
    (30,0), point-on-line Coincident). cd458-fillet-arc-end-drag: live's R5 label covers the arc's top end, so the press
    drags the label (ours drags the arc): a label-placement question, check in the replay. te455-extend-drag,
    hs442-presel-trim: need the replay's compare (which selection field).
  - REPLAYS RUNNING (vibex9 slot, systemd units so a session end can't kill them): skasm-deprun = dep1 (16 DEPTH-SKETCH
    takes + 12 sk537) then dep2 (7 dr443); skasm-deprun3 = dep3 (11 sk542). Logs /root/tmp/skasm/dep{1,2,3}.log end in
    "<name>: match/…" lines, a "score" line and EXIT; outputs on vibex9 ~/tmp/skasm/uip-dep{1,2,3}. Scripts dep1.sh,
    dep2.sh, dep3.sh, deprun.sh, deprun3.sh (pattern of ta466-p2b.sh). vibex8 is down; vibex9's slot waits 1-2 h (a
    background Bash run dies at 2 h: use systemd-run -E HOME=/root -E PATH=$PATH).
  - Mac unit probes: write a zz_probe test in skasm-drag's sketch_mode.rs, copy the file into skasm-mac (checked out at
    the same sha), run ~/tmp/skasm/mac-probe*.sh via `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat …)"`,
    then `git checkout` the file in both trees. ~/tmp/skasm/takeview.py <take> [lo hi] prints a live take's state changes.
  - P2 DRAWING-UI-RARE-SIGSEGV (PARKED by the lead 12-09): SIGSEGV in BRepLib_MakeEdge2d::Init, the plane's vptr 0, ~1 in
    2500-7000 Mac runs of drawing_ui_tests::a_box_ / a_bom_border / a_cached_sheet (3 test threads); needs 2 tests at
    once sharing one cached SourceModel (views.rs RECENT_SOURCES). Ruled out: HLR on a copy, mesh_mutex, refcount
    underflow (1000 pins), serialised project_hlr; Guard Malloc 0/1114 (too slow). Side find: OCCT Contap_HContTool.cxx
    file statics uinf/vinf/usup/vsup race (thread_local patch later). Mac scripts in /root/tmp/skasm: mac-gm.sh,
    mac-ser.sh, mac-bis.sh, mac-pin.sh, mac-lk.sh, mac-ips3.sh.
- 12-08 21:29 RESUME HERE (older).
  1. LAND P0s (6)(7a)(8): code uncommitted in skasm-b454 (on 2fb6a1b9, the queued stack; run.py's ta466 change is
     also uncommitted there: keep it OUT of this commit, land it alone later from /root/tmp/skasm/run-py-ta466.patch).
     Mac T1s + AGENT_API regen running (bzrii4ico, log /root/tmp/skasm/mac-p0b.log; the regenerated file is fetched to
     /root/tmp/skasm/AGENT_API.md: copy it to docs/AGENT_API.md before committing). All green -> commit "skasm: ..."
     (files: crates/scene/src/sketch_mode.rs, crates/ops/src/{refs.rs,registry.rs,ops/sketch.rs,ops/render.rs,
     ops/camera.rs,ops/feature.rs}, crates/ops/tests/e2e.rs, docs/TICKETS.md (lead 12-08 20:5x section),
     docs/AGENT_API.md) and land.sh. Clippy may flag the new code; zero warnings.
     (6) text: a second click's inferred Vertical/Horizontal/Coincident goes to the box's far corner (the text's width
     from the click). Live keeps it (scene test a_text_corner_inferred_vertical_to_a_point_stays_vertical); it's now
     dropped only when the sketch solved before and can't with it. e2e a_text_box_takes_no_alignment_its_corner_is_not_on.
     (7a) lead: live's Fix stays (line held, ends free). sketch_constrain takes entities "all" and with_ends.
     e2e fix_takes_a_whole_sketch_or_lines_with_their_ends_in_one_call. Live asked (REQUESTS skasm 12-08 21:21,
     dxf-fix-1208) what Insert DXF leaves in a sketch: match its answer next.
     (8) refs::parse takes parts, planes, sketches, mate connectors by name (registry part_names gathers the display's
     planes/sketches/connectors; PART_GROUPS + render, view); render/camera normal_to use it; errors use
     refs::REFERENCE_FORMS. e2e views_and_split_take_planes_and_sketches_by_name (Split part by "Right", faces by a
     sketch name). 21:3x Mac rerun (/root/tmp/skasm/mac-p0b.log): all green (scene text 17/17, coverage 12/12,
     AGENT_API fetched) EXCEPT e2e views_and_split_take_planes_and_sketches_by_name panics at e2e.rs:1618 (read
     its message in the log; fix, rerun that one, then land).
  2. P0 SIGTRAP (TICKETS DRAWING-HLR-SIGTRAP, open): ymini2 reproduces 2/291 loops of drawing_ui_tests::a_box_* +
     a_bom_border + a_cached_sheet at 3 threads (/root/tmp/skasm/mac-trap3.sh on skasm-mac, a596130735). Both crashes are an
     xzone malloc trap (heap corrupted earlier) in Standard::Allocate under HLRBRep_InternalAlgo::Update of a rayon
     compute_view. The part is a plain block, so the ProcessEdges/UpdateVertex vertex race (real in code, curved
     shapes only) is NOT it; that copy patch (/root/tmp/skasm/hlr-copy.patch) is parked, and its test passed without
     it. NEXT: /root/tmp/skasm/mac-gm.sh (the trio under DYLD_INSERT_LIBRARIES=libgmalloc, 150 loops, prints the
     faulting thread) via `NOSHAPE_RB_HOST=ymini2 rb.sh` from skasm-mac. Cap the run (one slot ticket). Lead was told.
  3. UE470-SKETCH-CLICK-PICKS-RIGHT-PLANE (qa P1): qa scored old takes (clicks at x=0 on the edge-on Right plane);
     live retook them 18:54 (9681249266, x=15). Ask qa to rescore on the new takes; then look at what is left.
  4. Queue: 2fb6a1b9 (sp466, dr463, cp465 row) queued; tell qa after it lands (of468 x2, cp465, sp466, dr463
     match; dr463 s23 is a 70 s live stall). ta466 p2 replay bjry4xg7q waits on vibex8's slot (log
     /root/tmp/skasm/ta466-p2.log); p1's two failures are older ones (fl-rollback s4, fl221 s20).
  5. Live answers to check against ours: ac476 (arc ended on the Origin: no COINCIDENT; (3) HORIZONTAL at y=0
     crossing); dr454 hole table (panel stays open after the origin pick; nothing placed until ✓). cd458 waits on
     REQUESTS 12-08 19:24. el466, asm453-revolute parked.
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
