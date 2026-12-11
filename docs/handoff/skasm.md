# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-11 17:54 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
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
- 12-11 03:55 RESUME HERE (newest; the 03:40 block below holds where this doesn't say).
  - vibex9 binary rebuilt 03:48 from b299e86f1e (has both fixes) before any replay ran: no tx161 rerun needed. Slot
    queue at 03:50: a parity_models run (01:06) + psui d120-msa (01:16) ahead of rp9 (02:25), rp10, psui cp227, rp11.
    rp12 (rescore SKETCH-DRAW-EDGE-CASES: dt186/sn187/pg191/sp188/om190/us189, 15 takes; row from 12-05 is stale,
    dt186-line-zero etc already have tests) is chained to start after rp9's marker; output vibex9:tmp/skasm/rp12.out.
  - BK471-DIM-TWO-PICKS (P2): all 4 failing takes (new recorder, moves=2 clicks) refuse the place click at (4,16)
    INSIDE the L's region after picking the x=0 / x=8.26 lines; bk471-sketch-extrude (older click) places it. Asked
    live2 in REQUESTS "skasm 12-11 03:52 → live2: BK471-DIM-PLACE" (output live/skasm/dim-place-region-1211/); live2 was
    past 200k, not messaged. No code change until it answers.
- 12-11 03:40 RESUME HERE (newest; the 02:45 block below holds where this doesn't say).
  - QUEUED e663bb51 (stack f1dec73e + b299e86f1e): cd458 fillet R label at the box place (scene after_fillet); tx161
    s43: sketch.rs sketch_hover_pick, one of the sketch's own curves in reach beats a text's box line/letter (UI test
    a_shift_click_on_a_line_along_a_texts_baseline_adds_the_line). Mac scene 382 + psui sketch_ui_tests etc 380 green.
    TICKETS rows DEPTH-2234 + SKETCH-CONSTRUCTION-Q say FIXED, TO RESCORE.
  - LANDED 7d992263e3: TICKETS EDGE-START-REACH parked (lead 03:2x: keep the 9 px start rule; live2 EDGE-WHICH 02:53:
    the x=0 edge woke from lane 2's 10 px-step pass, not reach; too thin to model).
  - vibex9: fresh `cargo build -p noshape` of b299e86f1e via rb.sh still compiling at 03:40 (target
    ~/agents/skasm-mac/target; the 02:24 binary there lacks the tx161 fix). Slot queue (behind qa's T2 from 01:38):
    rp9 (fillet takes + tx161; rp9.out), rp10 (sketch-hover-construction-states + sketch-hover-face; rp10.out), rp11
    (rescore SKETCH-FILLET-CHAMFER-181-183 sc181/sc183 + DEPTH-1429 sh455/hs442-presel-trim; rp11.out); marker
    '^score done' in vibex9:tmp/skasm/<rpN>.out, outputs ~/tmp/skasm/<rpN>/. If rp9 ran before the build finished,
    rerun tx161 alone.
  - NEXT: confirm cd458 / tx161 with rp9 (lead), GLYPH-ISO with rp10 (live2 glyph-margin-1210: ours already right; no
    ticket row, note it in the handoff). Then rp11's first diffs -> fix the next sketch ticket (lead: sketching first,
    then sheet metal). Reports <=5 lines.
- 12-11 02:45 RESUME HERE (newest; the 02:30 block below holds where this doesn't say).
  - UNCOMMITTED in skasm-mac (scene sketch_mode.rs after_fillet): the committed fillet's R label now sits where its box
    opens (fillet_box_at, up-left of the arc), no longer centred on the arc's upper end (12c04c4cf8 read gt479's 20 px
    thing as the label; live2 glyph-tiles-1208 says it is the right end's COINCIDENT tile; behaviours 48931: the box
    opens at the R label's place). Test a_fillets_radius_box_opens_up_left_of_the_arc updated. Mac sketch/scene green.
    Binary on vibex9 ~/agents/skasm-mac/target/debug/noshape (copied from vibe2, 02:24 build).
  - QUEUED on vibex9's slot (vibe2 = qa's 02:00-04:00 timing window, lead: leave it): rp9.sh (cd458 + cd463 + sf468 +
    sk37 fillet takes + tx161-horizontal-mixed, dumps on; output vibex9:tmp/skasm/rp9.out, marker '^score done') and
    rp10.sh (sketch-hover-construction-states + sketch-hover-face; rp10.out). Fillet takes all pass -> commit + land.
    tx161 s43: read `grep "UI-DUMP step 4[23]" vibex9:tmp/skasm/rp9/tx161-horizontal-mixed.json.stderr` (guess: the
    shift-click lands on a glyph/row, not the line).
  - GLYPH-ISO: live2 glyph-margin-1210 CORRECTS glyph-iso-1210: in iso the tile wins 2.5 px outside its rect (hover +
    click, replaces the selection), as ours already does; normal view: line 1 wins (tile 8 px off). Close the ticket if
    rp10's sketch-hover-construction-states matches.
  - EDGE-START-REACH: live2 er1211: no reach limit; every start on the top face woke the x=0 edge (0.JHt) even where the
    y=0 edge was nearer (x6-x12), level lines PERPENDICULAR, an upright line PARALLEL. Asked EDGE-WHICH (REQUESTS 02:25):
    fixed first edge vs nearest plumb edge. Then change sketch_mode.rs ~2706 (reach 9 px, nearest edge) to that rule.
- 12-11 02:30 RESUME HERE (newest; the 01:32 block below holds where this doesn't say).
  - QUEUED f1dec73e (folds 7f8eaec3: arc tie + bk471 + dump; plus UIP dump before drag presses with glyphTile /
    glyphYielded / labelHover, and TICKETS: BK471 ticked FIXED, DEPTH-0625 CLOSED, DEPTH-2234 + SKETCH-CONSTRUCTION-Q
    narrowed). Lead 01:4x queue: (1) DEPTH-0625 done; (2) DEPTH-2234; (3) SKETCH-CONSTRUCTION-Q; then EDGE-START-REACH
    and GLYPH-ISO on live2's answers. Rescore script: vibe2 ~/tmp/skasm/rp7.sh (20 takes, 3 apps wide, ~12 min);
    rp8.sh = cd458-fillet-arc-end-drag alone with the dump.
  - NEXT DEPTH-2234 cd458-fillet-arc-end-drag s33 dump: press at (936,407) is on COINCIDENT tile 2684354570 (glyphTile
    = it) AND labelHover true, hover_constraint 7 (the R5 radius label). The tile's left-press listener (sketch.rs
    ~6614, `lit = (glyph_tile == cid && !on_label) || hover_constraint == cid`) refuses, the label takes nothing, so
    the point drags (ours moves the corner; live moves nothing: its tile takes the press, live2 REQUESTS 12-08 18:53 +
    glyph-tiles-1208). Check where our R5 label sits vs live's (fillet radius label placement) and which wins.
  - NEXT SKETCH-CONSTRUCTION-Q: tx161-horizontal-mixed s43 only: shift-click on a line at (50,0) with 2 selected in
    Construction (Q) mode: live selection 3 + tool stays Construction; ours selection 0 + tool off.
- 12-11 01:32 RESUME HERE (the 23:50 block below holds where this doesn't say).
  - QUEUED 7f8eaec3 (f5caa66c + 87433ed306 amended): bk471 refusal; arc tie fix (crates/sketch inference.rs: a woken_at
    point beats a real sketch point's best_h/best_v only by > reach*1e-6, so live2 dim-arc's arc end is HORIZONTAL to the
    line end; test a_sketch_point_wins_a_level_tie_with_a_woken_midpoint); inference_dump; UE470-SKETCH-CLICK ticket
    CLOSED (retakes match live at s24/s28; first diffs now core's Hole dialog s121/s153). The 23:50 block's (1)-(3) and
    UE470 items are DONE; the non-reproducing scene arc test and the sort/direction attempt were dropped.
  - sketch-hover-face s6 (PERPENDICULAR to the block's x=0 edge) FAILS on vibe2 with and without the tie fix: the start
    is 10.03 px beside the edge (iso), past the no-rest wake reach (9 px, sketch_mode.rs ~2706); it only passed when the
    replay's path rested on the edge. live2 edge-wake-pass "jump" = PERPENDICULAR at 10 px, never touching. Asked live2
    EDGE-START-REACH (REQUESTS 12-11 01:29, output live/skasm/edge-start-reach-1211/). Fix the reach/rule on answer.
  - GLYPH-ISO still waits on live2 GLYPH-MARGIN-VS-LINE (live/skasm/glyph-margin-1210/).
- 12-10 23:50 RESUME HERE (the 23:18 block below holds where this doesn't say).
  - QUEUED f5caa66c: s38/s34 commit + 37a0adcf12 NOSHAPE_UIP_DUMP (replay env; app log gets "UI-DUMP step N <what> {json}"
    before each pointer press: glyph tiles, glyphOn/glyphMargin, sketch hover/selection). Use: rp4.sh/rp6.sh on vibe2
    (~/tmp/skasm, export NOSHAPE_UIP_LOGS=1 NOSHAPE_UIP_DUMP=1), output <take>.json.stderr.
  - UNCOMMITTED in skasm-mac (crates/scene sketch_mode.rs + psui sketch.rs + tools/ui-parity/run.py comment):
    (1) bk471 DONE+TESTED: two-curve dimension placed inside a region both bound gives none (after
        placed_across_the_line, ~7470); test a_two_line_dimension_placed_inside_their_closed_region_gives_none passes.
    (2) dump extended: SketchEditor::inference_dump (inference kind/constraints, woken, wokenMids, wokenEdgeMid) in
        ui_pick_dump "sketch" key.
    (3) arc-midpoint ATTEMPT, UNVERIFIED: sort tie-break `at_mid` (real point before woken mid) + woken-mid direction
        block prefers a non-mid alignment. Test an_arc_end_level_with_a_line_end_and_its_woken_midpoint_aligns_with_the_end
        PASSES EVEN ON OLD CODE (does not reproduce). Suspect: the line starts on a model edge whose midpoint
        (WOKEN_EDGE_MID, level_onto_midpoint ~2960, link_woken_mids ~2430) is level with the arc ends. Background
        task: after rp5 ends, rebuild on vibe2 + rp6.sh (sketch-hover-face with dump); read
        `grep "UI-DUMP step 1[012] " vibe2:tmp/skasm/rp6/sketch-hover-face.json.stderr` -> see which alignment the
        arc's 2nd click (s11) takes, fix there, make the test reproduce (fail on old code), drop what is not needed.
  - GLYPH-ISO: dump CONFIRMED cause: s27 pointer (886,436) is 2 px left of line 2's H tile (888,432) -> glyphMargin 3
    lit -> click takes the glyph; live takes line 1 (under the pointer). Conflicts with te152-glyph-dim (margin beat the
    level line). Asked live2 GLYPH-MARGIN-VS-LINE (REQUESTS 12-10 ~23:2x; selected vs not, iso vs n). Fix on answer
    (glyph_yields_to / glyph_margin_under, sketch.rs ~835 / ~1515).
  - UE470 rescore (lead order 2): retakes now start d, click (15,20), place at (15,28) -> live sel 0. rp5.sh on vibe2
    replays ue470-width-30, depth-25, point-on-front (old binary); output ~/tmp/skasm/rp5.out locally +
    vibe2:tmp/skasm/rp5/. Compare first differences, close or fix the TICKETS row.
  - live2 spline answer (spline-h-1210 last section): 3 HORIZONTALs each to the origin, sp1 first COINCIDENT origin.
## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
