# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-02 12:48 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff) and land it alone as a docs-only commit (land.sh from that worktree). This copy waits
  for land35 to land (it carries older handoff commits); then rebase on origin/main, commit, land. The code worktree's
  copy of this file is stale: never commit it there.
- 12-02 17:27 RESUME HERE (newest). LAND48 c1da87f0 still NOT on main at 17:27: it was split with psui's 06376ec3 (split timed out
  ~16:31) and retests alone (lead: not mine to fix). Don't poll land.sh --status; check `git log origin/main | grep "ui-parity compares
  measure readouts"`. When it is on main: `git worktree remove /root/projects/noshape-wt/land48/skasm; git branch -D land48-tmp`;
  in worktree skasm `git switch agent/skasm`, `git rebase origin/main` (land48's commits drop as patch-identical; test_compare.py
  conflict = keep both blocks), fetch + `git diff --name-only origin/main | xargs touch -c`, TICKETS dup check, land.sh.
  agent/skasm (already rebased once on main 14:xx, test_compare resolved) = the five psui rows + follow-ups + 2e0fa2913a (Create variable
  popup keeps its field's picks selected; idle_query). t70 (fields + clippy) and t71 (psui lib 893/893, history-ui 18, app 21) GREEN on it.
- The worktree skasm is NOW ON BRANCH skasm-fill (from agent/skasm): c6fea7db3e (render_params skips only a driven array entry's first,
  driving query: Fill's Adjacent faces now drawn; debug_selector q-{path}; test fills_curvature_draws_the_edges_adjacent_faces) and
  d4b66675a3 (script_entry_field_name: an entry's query named field:<label>#n by its order among open entries showing it; entry_values
  helper; the test checks ["field:Adjacent faces", "field:Adjacent faces#1"]). d4b6 is UNTESTED (not even compiled). t72
  (/root/tmp/skasm/mac-t72.sh: full psui lib + clippy) runs on the Mac on c6fea7db3e only (log /root/tmp/skasm/mac-t72.log; Mac files
  ~/noshape-host/skasm-tmp/t72p.txt, t72c.txt); rerun as t73 for d4b6. Side effect to watch: Fillet's Edge limits entries now draw "Side".
  Land skasm-fill only AFTER agent/skasm lands (rebase it on main then).
- qa rows taken (6eaabb70e5 / 89506ca2b7, lead 16:xx; told psui): FILL-POSITION-CONTINUITY (TICKETS rows fl91 + fb55; psui handed it over).
  psui's 764a24bffb + 8c6393e859 (in agent/psui, land after 45bff553) fix s20/s27; r60 (vibex8, my fix + psui's two cherry-picked on a
  detached tree): fb55 x2 match; fl91-curvature-front/-tangent-front s27, -reedit-tangent s34: live titleState "error" after the front
  face [20,0,5] is picked into Adjacent faces, ours ok (core: Fill evaluation; file a row for core); fl91-tangent-two s28 = the naming,
  fixed by d4b6 (replay to confirm). RIB-SELECT-ALL-FOCUS: mine, waits on a live re-take (REQUESTS 12-02 15:59: rb85 s14 focus moved
  to the "3 deg" field with a pointer run.mjs never moved to; sw93 s33 keeps the checkbox). SWEEP-TAB-CLICK-FOCUS and
  COMPOSITE-CURVE-FOURTH-EDGE / MATE-CONNECTOR-FACE-NEAR-CORNER are psui's (theirs, not mine).
- No skasm/sketch rows in those two qa commits. Replays: detached tree = `git switch --detach skasm-fill; git cherry-pick 764a24bffb
  8c6393e859`, start rb.sh, wait until its log is non-empty (sync done), `git switch skasm-fill`, touch -c the files. Mac rb.sh runs
  wait for the slot silently after the sync (empty log is normal).
- 12-02 12:48 RESUME HERE (previous). LAND48 QUEUED c1da87f0 (11 commits, from worktree /root/projects/noshape-wt/land48/skasm,
  branch land48-tmp; test_compare.py conflict resolved keeping both tests). When it lands: git worktree remove that dir,
  git branch -D land48-tmp.
  agent/skasm (NOT rebased, old base) = land48's old shas + 2e440f7544 (batch 45-49: the five psui rows) + f5f69beba1
  (follow-ups) + 1b0518902b (popup closes to no active query field; dialog Esc closes only the popup; a second Esc
  restores the field via new kit fn InputState::set_escape_text (vendor/gpui-base); rows below an edited feature open on
  double-click). t69 on 1b05 GREEN: psui lib 890/890, history-ui 18, app workspace_tests 21.
  UNCOMMITTED: feature_dialog idle_query (the query the popup left inactive still gives active_refs, so its picks stay
  the selection) + fields_feel_tests selection count check. r58 with it: var45-create-from-field, var45-ps-order,
  var45-undefined-selfref, vs45-errors ALL MATCH (190/190); r57 var45-ps-use-edit match. tab46 s11 = TAB-DRAG-DROP-SLOT.
  t70 (psui fields + clippy psui) running on the Mac -> commit "skasm: the Create variable popup keeps its field's picks
  selected, as live".
  NEXT (lead): after land48 lands: rebase agent/skasm on main (expect the test_compare.py conflict: keep both), fetch +
  touch -c, three-dot TICKETS dup check, land.sh (the five psui rows + follow-ups). Report each land (<=5 lines).
- 12-02 06:05 (older). 107f7e2a still QUEUED, not on main. LAND48 = whole branch agent/skasm on 107f7e2a:
    829931eb feeebc3f 38bf2899 99db443e | 35ef4cc3 Suppress keeps other sketches' selection | e591c4e4 Esc keeps the slot
    refusal message | 72eec833 edge-on circle Use line ends at its start vertex (+TICKETS) | ac730908 TICKETS split-circle
    verified, dim-arc-angle waits on live re-take | c3760731 tangent arc start click leaves the line unselected (test;
    P0 SKT-TANGENT-ARC-START-LINE-AMBER was fixed by 211e180e on main 11-29, qa's v1129 predates it; row says qa to
    verify) | adf6f48f scene test uses_partial_face_notice_outlives_the_tool: its "other message" no longer SLOT_REFUSED.
  Mac t57 (up to c3760731): psui lib 885 ok, ops 532 ok, clippy scene+psui clean; scene lib FAILED only on
  uses_partial_face_notice_outlives_the_tool (fixed in adf6f48f). NEXT: run /root/tmp/skasm/mac-t58.sh (scene lib +
  clippy scene) on the Mac; green -> land48 when 107f7e2a is on main (fetch, touch -c, three-dot TICKETS dup check,
  land.sh). t56 covered model/model-core/ops for 72eec833.
  r51: text23-pin-use-face, used22-box-failed, sketch-slot-on-circle MATCH. r52: sketch-split-circle MATCH;
  sketch-dim-arc-angle s6 = live take clicked during the view's turn to Top (live REQUESTS 12-02 05:09 re-take asked).
  Click-phase stops (hover-over-a s6, hover-spline-states s10, slot-on-spline s12): live's pixel->world mapping differs
  0.1-0.7 mm (camera), not sketch logic; psui 8f7960a0 changes the pointer pixel to pos+(0.5,-0.5) (may help).
  psui told: latency_tests.rs:643 fz211 offset updated in their 8f7960a0. Next: sketch-feel rows (TICKETS P0/P1 skasm:
  FEEL-MC-PS-ORIGIN-CORNER-MARKER, FEEL-SK-LONGPRESS-SELECTS, FEEL-SPLINE-PLACED-POINTS are "fixed, to verify":
  replay/verify them), text23-delete 46.429 vs 46.430 (tell lead).
- 12-02 03:55 RESUME HERE (previous). 107f7e2a still QUEUED (#6 at 03:5x), not on main.
  Branch agent/skasm on top of 107f7e2a, oldest first (old tip kept as branch skasm-pre-seam-drop):
    829931eb 3+ curves Length | feeebc3f TICKETS | 38bf2899 text region area | 99db443e TICKETS row |
    35ef4cc3 psui Suppress/Unsuppress keep other sketches' entities selected (used22-box-failed s59) |
    e591c4e4 Esc keeps the slot refusal message (sketch-slot-on-circle s10; scene a_slot_on_a_circle_is_refused) |
    72eec833 a whole circle seen edge-on is Used as a line ENDING at its start vertex (model-core sketch.rs
    project_edge_with; model sketch_assoc a_circle_seen_edge_on_is_used_toward_its_start) + TICKETS (row renamed
    SKETCH-USE-EDGE-ON-CIRCLE-DIRECTION [x]; SKETCH-DRAG-SPLINE-KEEPS-END-TANGENTS [x], r50 match).
  All Mac-green (t56: model 710, model-core 141, ops 532, scene slot, psui failed_used_lines/suppress/list_feel/slot,
  clippy model-core model scene psui).
  LAND48 = the whole branch (lead 03:5x: the Use-line fix rides with land48, no gate: no kernel/brep change). When
  107f7e2a is on main: fetch, `git diff --name-only origin/main | xargs touch -c`, three-dot TICKETS dup check, land.sh.
  SEAM: 349bcd05 DROPPED. Our seam was already Parasolid's: op_prism seat_circles restarts swept circles at gp_Ax2's
  default x for z = -sweep (-X for a pin on Top; live fs 10-26 b (a) "z -z x -x"); a whole circle reaches the kernel
  as Segment2d::Circle (no start angle), so whole_closed's angle had no effect. Lead correcting DECISIONS c03567f515.
  r51 running on vibex8 (log /root/tmp/skasm/uip-r51.log): text23-pin-use-face used22-box-failed sketch-slot-on-circle
  dim-arc-angle split-circle. Then: r50's click-phase stops (sketch-hover-over-a s6, -spline-states s10, slot-on-spline
  s12, 0.1-0.7 mm); text23-delete 46.429 vs 46.430 (tell lead: no area tolerance in run.py).
- 12-02 03:11 RESUME HERE (previous; the +X seam part is WRONG, see above). 107f7e2a (land46 fix + land47) still QUEUED, not on main at 03:11.
  Branch agent/skasm on top of 107f7e2a, oldest first:
    829931eb 3+ curves total Length (Mac t48 green) | feeebc3f TICKETS | 38bf2899 text picked inside a region measures
    that region (O's counter 46.43) + partial box sides measure as lines (Mac t49 green: psui 54 + clippy) |
    99db443e TICKETS SKETCH-CIRCLE-START-AT-X pending | 349bcd05 +X CIRCLE START (own land, see below) |
    70eb00ab psui Suppress/Unsuppress keep other sketches' entities selected (used22-box-failed s59; test
    failed_used_lines_kept_selected_after_closing_measure_and_unsuppress) NOT YET TESTED.
  LAND48 = 829931eb feeebc3f 38bf2899 99db443e 70eb00ab, WITHOUT 349bcd05. When 107f7e2a is on main: test 70eb00ab
  on the Mac (psui: failed_used_lines, suppress, list_feel; clippy psui), then reorder: `git branch skasm-seam HEAD;
  git reset --hard 99db443e; git cherry-pick 70eb00ab` (tree clean first), fetch, touch -c, land.sh. Then put the seam
  back: `git cherry-pick 349bcd05` on top of the landed branch.
  +X CIRCLE START (DECISIONS c03567f515, lead (a)): 349bcd05 eval.rs whole_closed: a whole circle's profile arc starts
  at angle 0 (end -= start; start = 0); model test sketch_assoc a_circle_seen_edge_on_is_used_from_its_start (pin's
  top edge from Front = (5,30)->(-5,30)). Mac t53 running at 03:11 (model all, model-core lib, ops all, clippy; log
  /root/tmp/skasm/mac-t53.log). Then bool's gate: tools/bool/gate.sh <commit> on vibex8 (after bool's bisect frees the
  slot; one gate per host), EVERY OCCT difference explained before landing; send bool (roster) the commit id (its
  corpora move). Lands alone after land48. s17 is PENDING, not accepted.
  r50 (code = 38bf2899 + a first, wrong pin attempt): 2/9, 202/320. text23-box-select MATCH, drag16-sk-spline-end MATCH
  (close TICKETS row SKETCH-DRAG-SPLINE-KEEPS-END-TANGENTS ~194). text23-delete s22 46.429 vs live 46.430 (exact font
  area 46.432; both tessellated; no readout tolerance in run.py: tell lead / leave). text23-pin-use-face s17 (seam
  fix). used22-box-failed s59 (70eb00ab). Still stopping on click phase: sketch-hover-over-a s6, -spline-states s10,
  slot-on-spline s12 (0.1-0.7 mm); slot-on-circle s11 live message "A slot could not be created for the selected
  curve." ours null (look at this next). Next replay r51: text23-pin-use-face used22-box-failed sketch-slot-on-circle
  dim-arc-angle split-circle (TICKETS 419, 425).
- 12-02 01:37 RESUME HERE (previous). land46 ee8b13be FAILED 00:59 (ops e2e coincident_on_one_point: it took
  lines[3] of a corner rectangle, whose order c7203a63 changed). Fixed forward; the whole stack (land46 + land47,
  20 commits) QUEUED 107f7e2a 01:3x (9 ahead). Mac-green before it (t42-t46): ops full, sketch full, model-core lib,
  model-data lib, scene/psui text+tab+offset+selection_cursor, sketch_assoc, clippy (model-data scene psui ops core).
  New since 23:4x, all in 107f7e2a:
  - 9424a905 a used cylinder's silhouette lines run round one loop (live (-5,0)-(-5,30), (5,30)-(5,0)); core T1.
  - 9eca8300 + whole-text commit: a whole text (all 5 box lines) is 1 entity in ui_script's selection; some sides
    count apart and show Construction (SketchData::whole_texts; scene construction_shown; scene T1 asserts it).
  - c0eee836 model T1: a lost used edge still measures (sketch_assoc a_lost_used_edge_stays_as_free_geometry).
  - e2e corner by point id; parity.rs text box pattern [bottom, _, _, left, ..] (the middle line made 5 lines).
  Replays: r47 5/7 (skdim18 x5 match). r48 (before the whole-text fix): pin-use-face to s17 (geometry[1] x live 5 /
  ours -5: the line ORDER now, live lists x=+5 first at s17), box-select to s22 tool Construction (fixed since),
  text23-delete s22 count 5 (fixed since). NEXT: replay r49 = text23-pin-use-face text23-box-select text23-delete
  used22-box-failed after 107f7e2a; MEASURE-FAILED-USED-LINES: model measures a lost used edge fine (T1), so the gap
  is in psui (the readout after ✓, menus.rs selection_measurement / its ctx) or the face-use refs: see r49 s54.
  Close SKETCH-USE-CYLINDER-SILHOUETTE when r49 passes s10.
- 12-01 22:24 RESUME HERE (newest). land46 (c7203a63 + ee8b13be) still not on main at 22:24. Committed on top in
  skasm, NOT queued: 7418b400 (6c), c1a76472 (offset hover), 0ba36235 text box middle line (window over the left half
  selects left side + middle), 6797971d Tab in a sketch -> Measure, Enter/click there commits a pending offset
  (psui commit_sketch_offset; Measure's on_click), 8aac7401 sk31 dim-onedge live_defects (user: the duplicate
  COINCIDENT is an Onshape defect), and the cursor fix (selection cursor counts sketch regions + model picks; a glyph
  stays default: hm-sk-1122 c3b, sk-hover-combined-1201 6). Mac t33-t35: scene text 11, psui 66 + 2 ok, clippy clean.
  -> land47 once land46 lands: fetch, touch -c, land.sh > /root/tmp/skasm/land47.log.
  - 23:36: also committed (Mac full scene 321, sketch 47+217, psui 882 + angle 12 green, clippy clean): 9509fed7 T1 two
    circles' first distance scaling (live numbers); the reflex angle (an angle placed behind the lines' common end =
    315, scene angle_sector + solver hints for value > 180 + orient_angle_sector reflex inside); TICKETS: 3 first-dim
    rows + 4 text rows closed as done. Open: SKETCH-FIRST-CIRCLES-DISTANCE-SCALES kind (live HORIZONTAL centres,
    ours aligned/rim mode): replay skdim18-circle-circle-previews (r47 after r46, vibex8).
  - 23:39: + SILHOUETTED (psui ui_script: a used curved face's lines; Mac psui use 33 ok, clippy clean) + TICKETS
    notes. Branch = land46's 2 + 12 commits for land47 (all Mac-green). r46 done: fillet-edge/-arc s5 still differ
    (assembly connector frames, numbers on TICKETS ~233; not a sketch row, left).
  - In flight: r47 (vibex8, /root/tmp/skasm/uip-r47.log): skdim18-circle-circle-previews (kind: live HORIZONTAL),
    -arc-and-circle-kinds, -point-origin-previews, -drag-defined-vs-free, -matrix-angle (reflex), text23-pin-use-face
    (SILHOUETTED, ticket 143 open till then), text23-box-select. Then: MEASURE-FAILED-USED-LINES (TICKETS ~135).
  - NEXT AFTER COMPACTION (lead 23:4x): the offset-tab-focus + text-box-select Mac tests are DONE and green (t33-t36:
    psui full lib 882 ok, scene 321, clippy clean), so go straight to land47 once land46 (ee8b13be) is on main:
    fetch, `git diff --name-only origin/main | xargs touch -c`, land.sh > /root/tmp/skasm/land47.log; then this
    handoff alone (docs-only) from skasm-handoff. Then read r47, then MEASURE-FAILED-USED-LINES.
  - MEASURE-FAILED-USED-LINES (in progress, nothing edited): after OK the 4 box-selected used lines measure through
    model-core regen/measure.rs Reference::SketchEntity -> ctx.sketch_holding -> SketchResult::holds (bodies None ->
    entity exists; lost used entities are kept as free geometry, features/sketch.rs ~146). So check first whether
    the failed sketch reaches ctx.sketches at all, or whether psui maps the pick to its model Edge (sketch.rs ~2362
    external_refs). Repro: a model T1 (Extrude box, Sketch Use of its edges, suppress the Extrude, measure).
- 12-01 21:49 RESUME HERE (previous). land46 QUEUED ee8b13be 21:33 (c7203a63 chamfer-dir + ee8b13be regions
  overlap with the jog fix amended in: a face edge takes a shared piece only when its curve kind differs; Mac: regions::
  23 ok, parity jog 12/12, a04711 7 matching as before). On top, committed, NOT queued (wait for land46, then land47 =
  fetch, touch -c, land.sh > /root/tmp/skasm/land47.log): 7418b400 cell 6c (a dimension's value over a glyph tile takes
  the hover and click) + a tile's first drag starts from its drawn place (scene pressed_glyph_at; before, an unmoved tile
  jumped by its row offset); Mac psui sketch_label/glyph/hover 44 ok, scene glyph 15 ok, clippy clean. c1a76472 offset
  hover patch (green on the older base). Mac target note: an interrupted build left app-core's rlib missing symbols;
  `cargo clean -p noshape-app-core -p noshape-part-studio-ui` fixed it.
  - Next rows: offset-tab-focus-1130, dim-onedge-drop-1130, text-box-select-1130.
- 12-01 21:18 RESUME HERE (previous). Nothing landed since land45. Code worktree skasm (branch agent/skasm): commits
  704b2be9a9 chamfer-dir + 23900f5f04 regions overlap (land46, NOT landed: 23900f5f04 regresses c2-sm-jog-panel);
  uncommitted WIP in two files (regions.rs, psui sketch.rs + sketch_label_feel_tests.rs); offset WIP set aside as patch.
  - Sweep s2 (vibex9, ours-s2 report /root/tmp/skasm/ours-s2.json): 137/189 docs, 2266/2681 features vs vibex8 14:47 full
    report (base-x8.json) 139/2351. 9 models differ; rerun at base f4a0dc539a (s3.log): 8 equal base (other agents' work),
    c2-sm-jog-panel 12 -> 9 is MINE: Extrude 1 (REMOVE, region RDEC from Sketch 2's 7.5x15 rect on a panel face) errors
    "Select face or sketch region": 23900f5f04 lets an imprinted face edge take over a sketch line it overlaps.
  - jog fix WIP (crates/sketch/src/regions.rs): curve_kind(); the face edge takes the shared piece only when its kind
    differs (a04711's arc over the ellipse). Mac t24 (/root/tmp/skasm/t24.log): clippy sketch clean; regions:: 21 ok,
    1 FAILED: my own tests/regions.rs an_imprinted_face_edge_keeps_the_piece_a_sketch_curve_shares (line over line,
    expects the face to win) -> rewrite it with an ellipse/arc face edge (a04711's real case) + add a jog-like line-over-line
    test (sketch line keeps it). The t24 parity probe printed no numbers: the report is written next to the models dir
    (~/noshape-host/skasm-tmp/report.json, not mods2/report.json): fix the python path in /root/tmp/skasm/mac-t24.sh, rerun
    to confirm jog 12/12 and a04711 Extrude 1 still as live (7 matching). Then amend into 23900f5f04 (or a fixup commit).
  - Cell 6c WIP (live sk-hover-combined-1201 6c: H tile under D1's text -> D1 lights): psui sketch.rs PointerMove
    `on_label` (label_hover) stops the glyph taking hover_constraint; the tile's mouse-down `lit` ignores glyph_tile when
    on a label. Test sketch_label_feel_tests a_dimension_value_over_a_glyph_tile_takes_the_hover_and_the_click (drags a
    side glyph onto the width value, hovers, clicks). Not yet run: /root/tmp/skasm/mac-t25.sh (clippy psui + sketch_label,
    sketch_glyph, sketch_hover). Commit "skasm: a dimension's value over a glyph tile takes the hover and the click, as live".
    The rest of sk-hover-combined-1201 is already on main (fbe2da1ce5) and tested; 6c/d cursor uses selection_count (ok).
  - Offset hover fix: /root/tmp/skasm/offset-hover.patch (69 lines, scene sketch_mode.rs; Mac clippy clean + psui lib
    877 ok). Apply with git apply after land46, commit "skasm: a circle's offset preview stays put while hovering, as
    live (Enter places 5 mm out)", land after.
  - Order (user 12-01): fix jog -> (rerun jog + a04711 on Mac) -> land46 (fetch, touch -c, land.sh > land46.log) ->
    offset patch commit + 6c commit -> land47. Then this handoff alone from skasm-handoff.
- Open:
  - sk39-transform-dimensioned-rect s71: undo true vs live false. Draft history unchanged there (CKPT-PROBE r41), so
    doc_edited_in_dialog: the doc's undo top moves while the sketch is open. r42 (vibex8 slot, waiting since 04:02;
    /root/tmp/skasm/uip-r42.log) replays it with a temporary UNDO-PROBE build (already synced there; the probe is
    reverted in the worktree and never committed): `ssh vibex8 'grep UNDO-PROBE ~/tmp/skasm/uip-r42/sk39-transform-
    dimensioned-rect.json.stderr | head'`. r42 also reruns 4 sk38 pattern takes on fixes land38.
  - sk39-polygon-count-then-centre-drag s55: live's centre drag shrinks the octagon (inradius 9.18 -> 5.70), ours
    ~translates it (10.19); least squares would translate. Asked live: REQUESTS polygon-centre-drag-1201 (05:0x).
  - sk38-ellipse-rim-dim-then-drag s52: held-major rim drag: live's minor grows with no rule (7.15/7.16/10.45/16.12
    at pointer x 27/30/35/40); ours keeps it. Left open.
  - Older open items (skdim18 circle rims, mate items, ...) are in the archive's 12-01 05:00 section.
- Replays: r38 (sk38) 8/13 before land38; r39 (sk39) 6/14; r40 (polygons) 3/4. Run: rb.sh on vibex8/vibex9 with
  ~/skasm-scratch/bin/uipr2.sh `_ <out> <takes...>` (uipr3.sh: + NOSHAPE_UIP_LOGS stderr); output host ~/tmp/skasm/uip-<out>.
- Next: r42 -> the transform undo fix; live's polygon answer; then a full sk38/sk39 rerun on main once land40 lands.
  This handoff lands alone after land35 is on main (rebase on origin/main, commit, land.sh from this worktree).
