# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-11-30 14:04 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- 03:5x P0 asm-robotic-arm DONE (reported to lead): main is 37/37 mates, 31/31, 18/18 (vibex8 debug parity_assemblies,
  script /root/skasm-scratch/bin/armab.sh). Also 37/37 with cda's frames reverted and with 39c252f30c reverted: already
  fixed on main, most likely by 4275832e30 (edge X away from centre replaced cda's binormal). No fix needed; qa reruns.
- 03:0x QUEUED c72dc516 (land21): land20 8e83d0ef failed 02:34 on a rebase conflict with psui's 5bfcdd19; rebased on
  origin/queue/psui-5bfcdd19 (psui's 7 commits under mine), conflict in assembly_ui_state.rs merged (psui's drawn/
  restTransform + my on_pointer identity). Includes 90198048f0 text char-limit caret + empty ✓ unfocuses (text23 s19 both).
  Dropped my mate-preview commit (psui's d25b5374 does it). engrave-wrong-way: rescore after live's f1cd3fd9 lands.
- 11-30 17:41 QUEUED 10900234 (land30, 29 commits: re-land onto psui's chain, rebased --onto main from 6d0c48809b;
  includes mirror-drag first-pass fix, split-rect follow_one_axis, used-edge toolbar, live-fuzz 1e-12, used-edge 3-D
  readout). Mac pre-land: sketch green, scene 313/0, ps-ui 613/0. Lead told. If it FAILS: fix forward, land.sh again.
- 11-30 18:41 COMMITTED (e8ccc04aaa), not landed (on top of 10900234): sk38 fixes (a) sketch readout Angle of two lines = from
  where they meet toward each middle (sketch_mode.rs selection_readout; live sk38-angle-on-horizontal s32 126.807,
  T1 in selection_readout_matches_the_live_status_line); (b) solver.rs scale_for_edit: an Angle whose first line is
  free but for the corner turns that line exactly about the corner, length kept (free_angle_corner /
  turn_free_angle_line; live sk38-angle-free-lines s37; T1 onshape_ux an_angle_between_free_lines_turns_the_first_line).
  Mac: sketch 47+205/0, ps-ui 613/0, scene 313/0 (last readout-assert tweak: rerun scene lib, sksc.sh, then land).
- sk38/sk39 replay (vibex9, ~/tmp/skasm/uip-b38 then uip-b39; logs /root/tmp/skasm/b38.log, b39.log; ours copied
  to /root/tmp/skasm/ob38; LD=tests/ui-parity/live OD=/root/tmp/skasm/ob38 sd.py). First 5 of 13 sk38: angle-free-lines
  s38 + angle-on-horizontal/lengths-defined readout: fixed above (rerun). circular-count-typed s29: live CLEARS the
  selection when the count label is dblclicked (ours keeps the seed): our pattern tool takes seeds from ed.selection
  (apply_pattern) -> needs separate pattern seeds: design change, open. circular-count-edit-later s43: focus live
  "other" / ours "none": not looked at. Rest of b38 + b39: read the logs when done.
- 11-30 09:2x COMMITTED, not queued (go with the re-land above; all T1s green on vibex8: ps-ui 602/0, scene 311/0,
  sketch 47+200/0):
  5b76cdf983 sk31: run.py skips live steps with no "state"; a press-drag line's release snaps onto model edges (ps-ui
  link_external_snaps, editor press_released_at/release_inferred); a point dropped OnCurve goes onto the curve, the curve
  stays. sk31 was 5/9 before these. OPEN busy-drag-dim-onedge s73: asked live REQUESTS 'dim-onedge-drop-1130'.
  99278f8cc5 batch 34: first dimension scales about one Fixed point; a circle's rim counts in the box; a first distance
  origin->line scales about the origin across the line, the box middle along it.
  aadb6337aa batch 35: Equal changes the BIGGER of two lines/circles in either pick order (live data; the heads-up said
  "smaller"), a level line's own Horizontal no longer blocks it.
  59cada3689 batch 35: a bare line's end Coincident with a free line's end, or Midpoint of a line, carries the whole line.
  8e4c3471fe batch 35: a drag holds arcs' free ends (Sketch::drag_weights still), so a tangent arc's centre/radius give.
  Probed and already as live: Horizontal (about the middle), Tangent line-circle (circle along the normal, both orders),
  point Coincident onto a level line (the line comes up), tangent-arc end/arc drags, over-define message.
- 11-30 11:5x COMMITTED (go with the re-land; T1s green: scene 312, ps-ui 601 + text 21 on vibex8):
  e1f5cf4468 Edit text shows the Text tool active (scene shown_tool; ui_script uses it).
  dff1356826 text23: letter drags hold still with "Drag sketch text by its text box." (flash 3 s; live gone by 4.6 s)
  and move on release; Area readout = letter regions only (text_letter_glyph); a lone box corner reads as a Point;
  OK on an empty text: no "Enter text" message.
- text23 replay (part 1 t23a -> /root/tmp/skasm/t23ao, part 2 t23b -> t23bout) 27/38 matched before these fixes.
  STILL OPEN: box-select s22 (window box: live 2 entities JIJ/JIN, a crossing box over the middle adds JIB/JIF; ours
  1; what are live's 2? needs a live capture); off-face s27 (whole-text Extrude: live 8 SKETCH_ENTITY + 1 FACE region,
  ours 9 letter regions); pin-use-face s10 (Use on a cylinder face from Front: live 2 SILHOUETTED lines x=+-5, ours 6
  PROJECTED: silhouette Use is missing); dim-corner s26 (origin click picks a block EDGE in live, ours the VERTEX).
- RE-LAND: psui re-queued as 07148c87 (40d9e368 will never land). Watch task bmi7cdp5i waits for main to show
  "psui: handoff: batch 29 diffs fixed"; then rebase + land as in the recipe above (all queued commits + the batch
  36/37 commit below).
- 11-30 12:56 sk36/37 replay s3637b DONE (vibex9; ours copied to /root/tmp/skasm/o3637, live in
  /root/tmp/skasm/sk3637/live; viewer python3 /root/skasm-scratch/bin/sd.py <take> <step>): 8/25, 1525/1760.
  COMMITTED 13:03 (not landed; Mac bi9w0bors: sketch 247/0, scene 313/0, ps-ui 602/0, no own-crate warnings):
  - mod.rs DraftHistory::can(): no `|| self.dragging` (Undo on only at a held drag's release; T1 extended:
    a_held_drag_reads_the_sketch_as_pressed_until_the_release).
  - sketch_mode.rs inference: a crossing exactly on a point-like inference becomes that point; a Vertical/Horizontal
    direction along a woken midpoint's alignment becomes the alignment (sk36-trim-dimensioned-line s16: point +
    MIDPOINT + VERTICAL end-to-point). T1 a_line_drawn_through_a_passed_midpoint_aligns_with_it.
  - inference.rs InferenceContext.opened_below + SketchEditor.opened_below (set in sketch.rs where the editor is
    made, from Sketch::max_entity_id, now pub): lines from before a re-entered sketch, unwoken, give no Perpendicular
    (sk36-trim-rect-top-dims s58). T1 in square_to_a_held_line_from_near_it_is_perpendicular.
  - sketch.rs: opening a sketch drops its own SketchEntity/SketchRegion refs from self.selection (stale readout,
    sk37-construction-* s57/s71).
  - behaviors.rs related_features: a Dimension-tool pick of a used (sourced) entity doesn't light the sketch
    (sk36-use-edge-dim-line-then-resize s25).
  - tools.rs chamfer: the line runs clockwise about the corner (sk37-chamfer-defined-corner; ONE live sample);
    onshape_ux.rs chamfer_corner test's end order flipped.
  Not ours / artefacts (tell lead): split-dimensioned-line s29, construction-dimensioned-line s29 = live runner's
  1 px click offset (DECISIONS 11-26) surviving a first-dimension scale (live's y lands whole: 10.0508*40/40.2033 =
  10); run.py click_placed_points only forgives free-vs-free. offset-rect-then-width-edit s42 = live read before its
  solve returned (right one step later).
  linear-pattern-rect-then-dim s27 = mostly the 1 px offset: ours picks the top-right corner 8.26 px along the right
  edge (live's is 9.26 px; feel doc row 38: point at 8, line at 9), so "Min dist" vs live's "Perp lines angle". Rule
  gap, one sample: eval.rs pick_impl takes any point within 10 px over a line 0.5 px off; live keeps the line at 9.26.
- 11-30 14:04 s3637c (17 differing takes, vibex9, ours in /root/tmp/skasm/o3637c; OD=o3637c sd.py): 9/17 match.
  Left: split/trim/construction s29/s36 = 1 px offset; offset-rect s42 = live's early read; linear-pattern s27 (above);
  split-rect-bottom-then-drag s79 and use-edge-dim-line-then-resize s25: fixed (below).
  14:43 COMMITTED (one commit on top of 87dfd4a44e, replaces WIP 88bd0f900c): (1) mirror drag: System::build drops
  each duplicate SymMid/SymPerp row (neighbouring mirrored lines share an end; all-or-nothing per constraint left
  duplicates, rank-deficient, the dragged point pulled back); drag_levels: far point not a mirror copy, axis held.
  (2) split-rect s79: a held solve that converges short of a single point's pointer (it set the point ON the
  target, then pulled it back along rotated parallels: x 12.5) now takes follow_one_axis (from start, x or y only)
  when that lands nearer the pointer. (3) used-edge s24: construction_shown counts a tool-picked model edge
  (construction + reference_only) as solid. T1s: tools.rs a_mirrored_rectangles..., a_split_rectangle...,
  sketch_mode a_picked_circle_centre_shows_construction. Mac: sketch all green, scene 313/0, ps-ui lib 602/0.
  Replay s3637d (vibex9) queued: first try had '~' quoted (must be /home/ngyekta/tmp/skasm/sk3637): rerun.
  The psui watch (sha) expired at 16:28: re-arm on the SUBJECT (above), one until-loop, 300 s.
  Sketch T2s on the Mac: write_batch failed on macOS libm last digits: COMMITTED fix (same_within, 1e-12; lead
  16:5x: land with the stack), passes on the Mac, clippy clean. ops sketch tests 60/0 (Mac).
  16:4x replay s3637e (vibex9, 17 takes): 11/17, mirror-rect + split-rect now MATCH. Left: offset-rect s42 (live's
  early read), split/trim/construction s29/s36 (1 px), linear-pattern s27 (pick gap), and use-edge-dim-line-then-
  resize now at s26 (was s25): measure readout live "18.117" / ours "15.107": FIXED 17:3x (sketch.rs mixed_key: a model
  edge/vertex a tool took in measures as the 3-D model entity; T1 a_model_edge_taken_into_a_sketch_measures_as_itself).
  Open: trim-dimensioned-line s53
  after Trim live has 2 points + 2 COINCIDENT (ours 1 COINCIDENT): re-check after the midpoint fix; replay s3637 again
  after commit.
- NEXT (live 14:5x): batch 38 on main (31abcf439e + 5e37bbf156: 13 sk38-* takes, pattern counts/spacing on labels, ellipses,
  slots, angular dims) and batch 39 on main (555affc356: sk39-* polygon counts, splines, Transform, paste): replay both after
  the re-land, main's takes. asm40-*/41/42 are assembly (not mine).
- NEXT: replay batches 33-35 (33 now on main 781893ec90; 34-36 queued as cfff62aa: once on main use main's takes,
  else ~/tmp/skasm/sk3435 on vibex9 with starts.json: uipr2.sh <name> --scenarios /home/ngyekta/tmp/skasm/sk3435 <takes>;
  lists /root/tmp/skasm/sk3435.list (29), b33.list (15)), then hist25-*.
- NEXT live batch 36 (docs/parity/sketch-tools-live-1130.json): Trim/Split delete the dimension on the cut entity, keep
  the others; a trimmed circle's diameter stays on the arc; Split pieces stay in line when dragged; Offset/Mirror copies
  follow edits and drags; used edges follow a base resize; Extend's click only selects.
- NEXT live batch 37 (docs/parity/sketch-fillet-pattern-live-1130.json): Fillet trims both edges, adds RADIUS + 2
  TANGENT, dimensions on the filleted edges become DISTANCE; Chamfer keeps the corner as 2 construction lines; q keeps
  dimensions and positions; patterns follow seed edits; with the diameter the only dimension, a diameter edit scales the
  centres too.
- NEXT batch 33 (docs/parity/sketch-solid-live-1130.json, efbaa269da): a preselected sketch takes all 3 regions of
  overlapping circles but only the outer frame of nested rectangles; check first-dimension scaling there too.
- 11-30 land28 QUEUED 329a7181 (carries land27 0cc9cd32; reported): solver far_ends_kept (sk28 trim-click-drag-undo s30).
- 11-30 batch 31 (sk31-*, live queued d1ba6eff, not on main yet: replay sk31 on vibex9 once it is). live's winners:
  python3 skasm-scratch/bin/infs.py <take> (liveRead getInference). land26 QUEUED: ui_script 3-move approach (sk28 p2
  425/471). land27: scene infer() crossings: an acquired point's alignment x a curve / alignment beats a Midpoint or
  Quadrant (not an end or centre), takes priority 1 (else a held OnCurve/Tangent won it back via held_snap), and a
  tangent line's touching point on its own circle sorts after other crossings; T1s sketch_mode tests sk31_* (6, all
  pass; scene lib 307 + all 10, ps-ui lib 600 green). Not matched: live's crossing at 8.6 px off the vertical (ours 7.5).
- 11-30 sk28 (lead: carry on, T1 each, small lands; batch 31 sketch feel on a busy face is mine next).
  QUEUED (carried in one chain, logs ~/tmp/skasm/land22-24.log): 2e27f189 part 1 fixes (dim box margin, chamfer box
  Escape, line-circle pick clear, chamfer sharp point, chamfer leg edit, pattern centre held); 3e55a282 a drag from a
  corner on the Origin box-selects + a box never picks the Origin (offset-loop-drag s32, offset-loop-typed s38) + a plain
  drag short of its pointer settles from the start by least change (split-point-drag s22, sketch drag_hold.rs
  settle_short_drag); 07bb994a Transform arrow box opens while held, stays after Enter (transform-shaft-drag s16,
  transform-dimensioned s24/s30; psui show_xf_value).
  sk28 part 2 replay (vibex9, 4/13, 396/471; ours' states in /root/skasm-scratch/sk28p2/, compare: bin/cmp.py take a b keys).
  OPEN part 2: offset-circle-typed-drag s16 (live Enter after hover off the rim = default 5 mm, ours follows the pointer;
  asked live: REQUESTS 'skasm 11-30 03:59 offset-circle-hover-1130'); trim-drag-through-undo s23: live's recorder
  (live2-scratch/uip/run.mjs) moves 3 steps to every click, then 8 more ON the point; our ui_script took 8 on the way and
  woke the bottom line's midpoint -> ui_script now 3 (uncommitted; replay sk28p2b on vibex9 ~/tmp/skasm/sk28p2b.log, then
  part 1 again with it). trim-click-drag-undo s30 FIXED (land28: solver far_ends_kept, T1 a_trimmed_crossings_upright_*)
  (settle_short_drag may cover it). offset-box-ui s25: live's Tab from focus none focused a button, Enter then committed
  AND opened an empty Measure panel: asked live REQUESTS 'skasm 11-30 04:29 offset-tab-focus-1130'. Replay sk28 part 1
  again after the lands
  (crossing-lines s20 didn't reproduce in a UI test).
- t23x: font-orbitron match; box-select s22 sel live 2/ours 1; hover-select s24 measure readout 46.43 vs 232.695: open.
- 11-29 17:5x QUEUED cb8ef5b6 (land14, ~/tmp/skasm/land14.log; one commit rebased onto main: the 5 older branch commits were already on main): batch 22 Use fixes + mated-frame default turn + spline-end test (expects X (-1,-1), our frame was right). Mac: asm 183/0, ps-ui 582/0, ops 526/0, scene ok. The 62 used22 take files moved to /root/skasm-scratch/used22-takes/ (list.txt; put back when 147a6fd4 is on main).
- land15 (after land14): line-from-used-end: a line drawn from a used curve's end shares its point; ui_script counts that shared point as live's COINCIDENT (T1 a_line_from_a_used_end_along_a_model_edge_ends_on_it; the edge end's link was always there). Mac tb70: ps-ui 583/0, clippy clean. Next: replay batch 22 again once 147a6fd4 is on main (put the 62 takes back), then "A constraint has missing references." (delete-failed + unsuppress).
- land16: used22-delete-failed: a used curve deleted while its model geometry is missing is kept in SketchData.dropped_refs (ops sketch_use::delete_selection, app + op); regen then says "A constraint has missing references." once nothing is missing (T1 a_used_line_deleted_while_failed_leaves_the_sketch_in_error). Open: live's ✓ kept the errored sketch open in delete-failed/hover-failed but closed it in box-failed/break-open (recorder? check on replay).
- 23:07 UTC. P0 hand drill (lead): my 69a56fd591 resolve fallback fixed (5a905f5e14) but NOT the cause: hand drill 42/67 with or without 69a5 (vibex9 A/B, identical lists). 67->47 = qa's bisect (before 70464cfa7c; bool/core); Balls 1-6 fail on the Gearbox Housing end's CENTER edge (studio e0abe1). 47->42 = studio 7ed710: Chamfer 1 now builds, Sweep 2 (thread along Helix 1, REMOVE) + Extrude 8/9/10 'do not intersect' -> Cylindrical 6/15/26/27, Planar 10 lose their instance. Suspects core 6b61012db4/ccbc496800, bool f9ce46d105. Reported to lead for routing. Script: skasm-scratch/bin/hdrill9.sh (vibex9, rb.sh direct; NOSHAPE_PARITY_TRACE=1 for traces).
- QUEUED 8e83d0ef 02:0x 11-30 (land20 = land19 3dfa6351, failed 01:24 on ops coverage "Edit text" unlisted, fixed forward + hist25/text23 fixes below). Mac OFF until 2026-11-30 10:00 UTC (user): NOSHAPE_RB_HOST=vibex9 on every rb.sh.
- 00:3x 11-30 hist25 rerun (vibex8, ~/tmp/skasm/uip-hist25 there; ours' copies /root/skasm-scratch/h25o): 8/20, 377/536. Fixed: f357e50bed remembered 4 mm fillet seed (dlg-undo-pick, rb-dialog-open match); 45aa5e5cb4 chain joint near a held line stays Vertical (chain-in-sketch; T1 a_chain_square_to_its_level_segment_is_vertical); cef7a423f4 editing logic without isCreating not run on edits (branch-undo-per-workspace s6 New->Add; model/custom/psui/ops e2e green). Live artefacts (routed to live by the lead 00:4x): 5 takes Fillet error = live starts' qContainsPoint edge query (K.qs) breaks when Depth changes; 8 live takes start with 'Where used' open; ver-restore-undo-redo s7 live's reload flash; ver-panel-timing account user/time. Open: branch-edit-merge s41 (ours keeps the merge notice when Extrude 1 opens, Cancel click doesn't close it), ver-history-entries s3 (drag lands 12.06 vs live 11.78).
- 01:2x text23 part 1 rerun (vibex9): 11/19, 625/675. Fixed c8878a760b (a text's menu as live + one selected entity: edit-cancel/later/rclick s22, delete s22) and 20e3ad48be (model pick + construction corner shows Dimension: dim-corner s26); scene + psui sketch green. Open: box-select s22 (window: live 2 entities, ours 1), char-limit s19, empty s19 (SKETCH-TEXT-EMPTY-OK-FOCUS). LAND20 = all of the above, queued after land19 (3dfa6351, CHECKING since 00:10) lands. RUNNING: text23 part 2 (vibex8, uip-text23p2), asm26 part 1 (vibex9, uip-asm26p1; part 2 list /root/skasm-scratch/asm26-p2.txt).
- 01:3x text23 part 2 rerun (vibex8, uip-text23p2; copies /root/skasm-scratch/t23p2): 12/19, 687/750 (ran before the one-entity selection fix). Fixed 159c84abad (selected text: no Construction; a font without italic drops it), 6e0a812aa5 (selected text: Area of its letters). Ticketed WRAP-SURFACE-PER-PIECE (core), SKETCH-TEXT-FEATURE-REGION-KINDS. engrave-wrong-way s44: live retakes it (lead 01:4x; feat19 says ✓ commits), ours kept. Open: drag message (needs a capture: shown at drag start, gone 700 ms later), hover inside letter, window box, char-limit, empty.
- 02:1x: ae0ef4f94c (after land20) hover inside a letter lights the text's strokes (T1 in a_text_right_clicked). Running: t23x replay on vibex8 (box-select, hover-select, font-orbitron; log /root/tmp/skasm/t23x.log, outputs ~/tmp/skasm/uip-t23x). SKETCH-TEXT-WINDOW-BOX: live's window box selects the 2 vertical box lines (32.475 mm apart), ours 1: check ours' box width in t23x (guess: wider, right line outside the window); live keeps the selection through Escape and the crossing box adds the 2 horizontals (4).
- THEN: asm26 p1 (vibex9 slot, ~/tmp/skasm/asm26p1.log) then p2 (asm26-p2.txt); rerun text23 both parts after land20; batch 28 sketch rows when on main; used22 retakes (d892253a).
  (1) ASM-INSERT-TWO-CLICKS: assembly_ui_state.rs lists Insert's copy from the row click and reports an instance on the pointer at identity (live s2-s3); "empty" box filter; test a_copy_of_an_inserted_part_is_listed_from_its_rows_click (tb76 failed on the old stored-offset version; fixed).
  (2) SKETCH-EQUAL-TO-USED (qa row): scene place_second_line: a pinned (used/Fix) second line makes Equal grow the first from its start; T1 equal_with_a_used_line_second_changes_the_own_line.
  (3) used22-break-open s66: psui mod.rs suppressed-row menu with a sketch entity selected adds Zoom to selection, Clear selection, Edit sketch appearance…; list_feel row "menu / a suppressed row with a sketch entity selected".
  (5) asm-insert-place-twice s8: close_insert ✓ deselects the session's inserted instances (test assert). uip76: config-large match; spline-part drop anchor filed ASM-INSERT-DROP-ANCHOR-SPLINE-PART.
  (4) used22-use-face-side s9: USE_FACE_PARTLY moved to scene (ops re-exports); set_tool keeps it (T1 uses_partial_face_notice_outlives_the_tool).
  TICKETS: filed MEASURE-FAILED-USED-LINES (box-failed s54 readout) and UIP-SKETCH-CLICK-PHASE (harness: live canvas 1292 px vs ours 1673).
- BATCH 22 replay DONE (my branch, /root/skasm-scratch/uip22/): part 1 10/16, part 2 9/15 (old binary). Open after (1)-(4): click phase (break-*, delete-failed, hover-failed, upstream-depth, use-sketch-curve r 6.044 vs 5.8663 = 1 px), upstream-follow(-probe) = live recorder keeps pre-edit used points (take's about), box-failed measure.
- qa's 8 rows (TICKETS "qa 11-29 19:4x", green 295071c38 lacks my queued land14-16): USE-OTHER-SKETCH-REGION, CONSTRUCTION-TOOL-STATE, USED-FAILED-IS-ERROR, USE-SAME-EDGE-TWICE, LINE-FROM-USED-END match in my replay; EQUAL-TO-USED (2), USE-SIDE-FACE (4); CIRCLE-RADIUS-FROM-CLICKS + qa's UIP-USED22-RECTANGLE-MODE are the click phase (ours IS centre-point). Mark them at land17 after rebase.
- NEXT: batch 23 (text23-*, 3f59476a32 on main) replay; batch 25 hist25-* queued 48a3e371.
- ASM-FASTENED-EDGE-ORIENTATION: rep73 spline-edge Fastened/Slider, flip-on-spline-face, revolute-pin-to-spline-face MATCH; open: fillet-edge (52,15,18) picked as an edge: ours runs +y (edge pick = Midpoint with align None, eval.rs ~2250), live −y (= the spline face's loop, as a face pick's align rule eval.rs ~1935); fillet arc (2,0.536,20) Revolute: x live (.7071,.7071,0), ours (0,0,1). Waiting on live REQUESTS edge-pick-connectors-1129 (18:15) before changing the edge-pick rule.
- Waiting on live too: mated-frame-tie-1129 (take (g) all-four tie), chamfer-dir-fillet-mc-1129, circle-rim-retake-1129, REVOLVE-CONTAINED-ADD-NOTE (b).
- land14/15/16 QUEUED (59fb2a6f carries all three); not on main at 18:00.
- mated-frame (g) (all four turns tie on y1.y2'): no two-level axis-dot rule fits the 10 takes (/root/skasm-scratch/tiesearch.py); displacement equal for all turns. Asked live: REQUESTS mated-frame-tie-1129 (17:37). Wait for it.
- 11-29 17:00 IN FLIGHT (uncommitted, land14 after tb66): tb63's items + spline-end test now expects X (-1,-1) (the test spline arrives steeper than its end tangent, bends toward (1,1); our frame was right). Batch 22 rows: Use on a sketch region uses its bounding curves (e2e in sketch_use_intersection...); Use on the sketch's own used line uses its model edge again (used_source; was a self-reference -> "Some external references are missing"); used ends join in a COINCIDENT per model vertex (sketch_use join_used_ends, 3D), ui_script PROJECTED = used ends - their coincidents (use-twice, use-face-side, maker); Construction button counts used curves (construction_shown). Mac tb64/tb65: ps-ui 582/0, ops 526/0, scene ok, clippy clean. Left: line-from-used-end (our line end on the model edge gets no COINCIDENT; needs a T1), 0.1778 = replay click precision (not a product diff), use-sketch-curve radius = same, upstream-follow* = recorder stale points (shots). Then replay batch 22 again.
- 11-29 15:56 IN FLIGHT (uncommitted; land14 after tb63): (1) used22-break-suppress: ui_script reports a red-drawn Warning row as "error" (live's ns-list-item-error), T1 a_sketch_whose_used_edge_is_suppressed_reads_as_an_error_row (vibex9 pass; ps-ui lib 580/0 Mac). (2) live mated-frame-turn-1129 part 2: ops::assembly::default_reorient/turn_for_axes (max y1·y2 turned, ties PLUS_X; 9/10 takes, (g) open) used by the mate op and the UI dialog (set_reorient); unit test default_turn_brings_the_y_axes_together_as_live. (3) implicit.rs edge_x: land12's at_end plane-normal exception reverted (live conn x (.64,.768,0); +z was the turned matedCS), test a_bent_spline_end_connector_takes_x_away_from_its_bend. (4) TICKETS: ERR-SM-BEND-WORDS P2 parked (lead 15:1x). tb63 = clippy + ops lib/all + assembly + asm-ui on vibex9 (~/tmp/skasm/tb63.log). used22-* files are written UNCOMMITTED into tests/ui-parity from 147a6fd44c: rm them (exact names, git status) before land.sh if 147a6fd4 is still not on main.
- 16:1x tb63 (vibex9): clippy clean, ops lib 8/0 (turn test passes), ops all 526/0, asm-ui lib 256/0; assembly lib 182/1: a_bent_spline_end_connector_takes_x_away_from_its_bend FAILS: my expected (.6402,.7682,0) is live's imported spline's, not the test spline's (end derivative (-0.03,0.03) -> tangent (-.707,.707)): expect x in-plane, ⊥ the end tangent, away from the bend (~(.707,.707,0)); rerun that test alone with full output first. Also NEW uncommitted: accept_edit keeps the sketch's selected entities selected after ✓ (Reference::SketchEntity; live used22-box-window/-crossing/-held/-failed, break-open, hover-select-held all first differ there), T1 selected_sketch_entities_stay_selected_after_closing_the_sketch (not yet run). Next run on the Mac (cargo clean -p noshape-kernel first): assembly lib + ps-ui lib (skip hover_matrix) + clippy ps-ui/assembly; then commit + land14.
- batch 22 replay (vibex8, ~/tmp/skasm/uip22.log): 9/31, 902/1090. To fix, T1 each: box select of used lines selects nothing (box-*, hover-select-held, break-open: live 2/4/1); used rect step 33 points[0][0] live 0 / ours 0.1778 (6 takes: break-*, delete-failed, hover-failed, upstream-depth; the boss rectangle is centre-point in live's account (10,10)-(20,20) = 20x20 from 0,0: check our setup first); .sketch.tool "Construction" after q (3 takes; maybe recorder); line-from-used-end constraint[1] COINCIDENT vs PROJECTED; use-face-side constraint order; use-region message "That geometry can't be used in this sketch" (live none); use-sketch-curve radius 5.8663 vs 6.044; use-twice titleState error (live ok); equal-to-used / upstream-follow = stale recorder points (compare shots).
- 11-29 15:0x IN FLIGHT (uncommitted until tb59/tb60 pass): (1) lead decision: run.py same_spline_curve, offset splines compared
  as curves both ways (SPLINE_CURVE_TOL_MM 0.06 = live slot-on-spline's measured 0.053 + margin); ours exports a 1 um `curve`
  per spline (ui_script.rs sketch_geometry; T1 the_parity_state_lists_sketch_geometry; test_compare.py). (2) batch 22:
  Use on a face square to the sketch leaves out end-on edges + "Some of the face edges could not be used in the sketch."
  (sketch_use Model::end_on/face_edges_left_out, USE_FACE_PARTLY; UI + op tool_message; e2e sketch_use_intersection_and_model_references).
  NEXT: batch 22 replays (used22-*, once 147a6fd4 is on main; compare shots after upstream edits); open there: broken
  reference row error (ours Warning?), "A constraint has missing references.", driven LINEAR dim on a used line.
  THEN P0 ERR-SM-BEND-WORDS bend-twice (qa 15:0x: ab958b87b reverted by core ebcd90710a: rocker enclosure Bend 2 must build).
- live batch 22 (147a6fd4, used geometry, behaviours "Depth batch 22"): after an upstream edit the recorder keeps the used curves' old points while the screen follows: compare shots there, not stored points.
- 11-29 13:07: LAND11 queued cad81cb6 (~/tmp/skasm/land11.log): one squashed commit on main = land9 + land10 contents + the
  circle-rim tie (near/far judged along the first-to-second centre line, square-to-it picks: near on the first, far on the
  second; T1 tie case). land10 f82cf0a4 FAILED 12:28 on var_complete.rs vs psui's queued 9e3e1f6b30 (same typed-unit rule):
  my var_complete.rs edit dropped, psui's wins (told). Mac tb53/tb54: sketch 46+192, scene 292, ps-ui 579/0.
  Replay rver2 on vibex9 (~/tmp/skasm/rver2.log): 4 circle-circle scenarios + verify2-sk.txt (19 "to verify" sketch rows);
  then verify2-asm.txt (8 asm rows) as its own slot ticket.
- 11-29 13:18: circle-rims-normal s19 (both tops square to the centres) still differs: live's BOX reads 25.058 (near/far) but
  its stored dimension is 32.768 (far/far) before and after Enter; ours (tie rule in cad81cb6) stores 25.058. Live asked
  (REQUESTS circle-rim-tie-1129); the 1129 rule itself is from stored values (extension lines), keep it. rver2 died with
  the session; rver3 (vibex9, ~/tmp/skasm/rver3.log) = matrix-circle-circle, rims-iso + verify2-sk.
- 11-29 13:40: rver3 DONE 7/21, 303/504. [x] in TICKETS: DRAG-ARC-CENTRE-OFF-AXIS, DELETE-CORNER-KEEPS-LINES, RECT-ZERO-SIZE,
  DIM-ZERO-ACCEPTED, TANGENT-ARC-SPAN (uncommitted). Real diffs to work: sketch-slot-on-spline s12 points[1][0] live 7.0992 /
  ours -6.9821 (slot side flipped? new since the COINCIDENT fix run); sketch-chamfer-finished s14 + chamfer-too-large s12
  geometry[5] x live 25.12 / ours 30.12 (5 mm); drag16-sk-spline-end/-point s15 derivative 30.022 / ours 30.557.
  Click-landing setup diffs (not ours to fix): circle radius 9.8566 vs 10.2479 (offset-circle-inward, slot-on-circle,
  split-circle, too-large 5.055/5.347), mirror-about-point r 3.219/2.989, hover-over-a, hover-spline-states, dim-arc-angle.
  matrix-circle-circle s19 = the tie (circle-rim-tie-1129). rver4 = verify2-asm.txt RUNNING (vibex9, ~/tmp/skasm/rver4.log), score it; then lead's order:
  oldest open sketch P1/P2 rows not replay-blocked, T1 each (slot-on-spline s12 and chamfer x first).
- 11-29 14:36: rver5 0/3 21/33: slider-fixed-part-moves = quarter-turn question (REQUESTS mated-frame-turn-1129; land12 edge_x end = matedCS of the Fastened, not the connector: revisit with the answer).
- 11-29 14:31: LAND12 QUEUED 7e811454 (~/tmp/skasm/land12.log; reported to lead; on top of land11 ca5763fc, which likely FAILS in the queue on ops
  e2e::sketch_extrude_fillet_pattern_export_render: land11's first-diameter scaling; land12 fixes the test by setting the
  length before the diameter). land12 = spline end drop keeps loose derivatives (loose_fit_spline_ends(handle)); slot caps
  clockwise; edge_x: an edge END takes the plane normal (ASM-FASTEN-SPLINE-FACE-ORIENTATION). Tests: Mac tb56 sketch/scene/
  assembly/ps-ui green, model 2 lofts fail on macOS only (pass on vibex9 tb57: not mine); vibex9 tb58 ops 526/0.
  rver5 (vibex8, ~/tmp/skasm/rver5.log: fastened, slider-fixed-part-moves, revolute-pin-spline-fillet) still waiting for
  the slot: score it (slider-fixed-part-moves s5 live X (.64,.768,0) vs ours +z before the fix: check). Rectangle edge order
  change REVERTED (broke lofts + ops). Waiting on live: REQUESTS chamfer-dir-fillet-mc-1129 (a) chamfer direction per
  corner, (b) fillet-face edge-midpoint connector Z; circle-rim-retake-1129; REVOLVE-CONTAINED-ADD-NOTE (b).
- rver4 (vibex8) 4/8, 68/82: slider-pin-r4-fillet, mc-on-spline-face, mc-on-spline-fillet-face, mc-spline-face-move match
  (qa verified the first two too). Open: fastened s9 (insert placement, live-varies row), drag-revolute-turns s1 (0.774 vs
  0.915, ASM-DRAG-REVOLUTE-ANGLE), revolute-pin-spline-fillet s5 (X sign, live asked (b)), slider-fixed-part-moves s5 (rerun
  with (3)).
- Tie settled by live (circle-rim-tie-1129): box = stored in all 4 cases, the half rule (pick at column + 0.5) matches ours;
  skdim18's stored 32.768 is the odd recording -> REQUESTS circle-rim-retake-1129 (re-record circle-rims-normal and
  matrix-circle-circle). No code change. REVOLVE-CONTAINED-ADD-NOTE waits on live (b).
- 11-29 10:2x: LAND9 queued (log ~/tmp/skasm/land9.log) with everything below; Mac tb47 (model text 14+6) and tb48 (scene lib 290/0,
  drag T1 fails with the fix off, sketch lib 46/0, spline 20/0) green. TICKETS: 8 stale union-merge duplicate rows dropped.
  REQUESTS 10:1x offset-pick-sel-1129 (Offset's picked curve selected? lines yes, circle no in the takes). Replay rver (vibex8,
  ~/tmp/skasm/rver.log, verify1129.txt) still queued behind bool's gate: score, mark rows 76/77/150/235/236/239/240.
- 11-29 09:56 (landed in land9; was uncommitted):
  * hover matrix complete 88/88 (doc updated): regen features/sketch.rs gives text glyphs Over when their box is over-defined;
    cells sk_text_over_defined + sk_a_dimension_on_a_face_is_gold_as_on_a_plane (dimension_line_cell shared), all green on Mac (tb46).
  * scene sketch_mode.rs tool_up: no drop constraint for a dragged point that didn't move (drag_origin taken at release);
    T1 a_point_the_drag_cant_move_takes_no_constraint_where_it_is_let_go (tb48 also checks it fails without the fix).
  * sketch solver.rs loose_spline_ends: own-point COINCIDENTs don't stop the end-derivative keep; scene T1
    a_drawn_spline_keeps_its_end_derivatives_through_an_end_drag.
  * TICKETS: 4 drag16 rows [x], arc-centre + spline rows annotated (mark [x] after land + replay).
  * Background: tb47 (Mac: model-core lib text/sketch + model text), then run tb48 (scene T1s + negative check, sketch spline, scene lib);
    rver (vibex8: /root/tmp/skasm/rver.log, verify1129.txt takes = rows 76/77/150/235/236/239/240 + circle-rims): mark rows that match.
  * drag16 sketch replay: 16/20; dimension-text fail is live's import toast (tell the lead).

- 11-29 08:46: mate-pick-1129 settled (screen moves at 2nd pick, REST at ✓; ours does both); live re-records the 7 drag16-asm takes by REST. circle-rims: facing→near, outer→far, centres→centre already ours (scene sketch_mode.rs circle_mode ~9580: decides on the 2nd pick vs the other centre). The tops picks sit exactly on the perpendicular: normal (1 px outside) → far, iso (1.4 px inside) → centre; ours → far for both. No rule from two boundary takes: REQUESTS 11-29 08:46 circle-rim-modes-1129 (angle sweep). Replay both rims takes after rsk16 finishes (still waiting on a vibex8 slot).
- 11-29 08:36: QUEUED 0823934b (batch 18 part 2). drag16-asm vs ps125: same mate types (Planar/Slider) → lead: newer 11-28 take wins, but ours stays on ps125 until live recheck (REQUESTS 11-29 08:36 mate-pick-1129). Next: skdim18-circle-rims-{normal,iso} (r4 circles at (10,10),(35,10); live: tops 32.768 far rims, facing 17.348 near, outer 32.768 far, centres 25.058). sk16 replay (bw9mghr63, rsk16.log) still waiting for a vibex8 slot. (2026-11-29 08:27 UTC): batch 18 part 2 uncommitted in the worktree; Mac suite tb45 running
- land12 (86bb2899, batch 18 part 1) QUEUED earlier; check land.sh --status once.
- UNCOMMITTED (all T1s pass on the Mac; full suite /root/skasm-scratch/bin/tb45.sh -> /root/tmp/skasm/tb45.log,
  bg task bp2n3e9ko: sketch all + lib, scene lib, app-core var_complete, ps-ui lib --skip hover_matrix). If green:
  commit + land (touch -c first). Contents:
  - Dimension text drag (skdim18-angle-text-drag-quadrant, -diameter-text-drag-around; replay already matched):
    T1 sketch_ui_tests a_dimensions_text_dragged_keeps_its_value_type_and_geometry (angle 40° behind the vertex,
    Ø16 round to the lower left: value, type, geometry same held and released; label moved).
  - Constraint vs dimension delete (delete-dimension-frees and delete-line-takes-dims already matched): T1
    delete_on_a_horizontal_glyph_removes_only_the_constraint (Show constraints on, glyph pressed with WINDOW mouse
    events: the tile's own on_mouse_down; Delete; end drags to (45,20)). The replay's take can't match: its glyph
    click is a px click after live-only Show-constraints steps (ours shows no glyph there). Runner `ours_on` would
    need a constraint_glyph target + glyph shown: not done.
  - Esc after a click away from a NEW dimension box (box stays blurred, live sketch-edit-feel-1122) ends the
    Dimension tool and the box together (skdim18-point-line-order s37): sketch.rs canvas_escape (sketch Cancel
    action + mod.rs canvas Cancel). T1 esc_after_a_click_away_from_a_new_box_ends_the_dimension_tool.
  - Unit autocomplete after a number: functions only by what follows a SHORTER unit the word starts with ("45 mm" ->
    mm, max(, min(; "3 cm"/"0.1 ft"/"0.5 rad" -> unit alone; fits all 16 live states; "1abc" now no list).
    app-core var_complete.rs + tests.
  - scale_for_edit: HorizontalDistance/VerticalDistance too; the edited dimension's own outside point gives the
    pivot along its axis, box centre across (skdim18-point-origin-previews: 9.978 -> 12 scales x1.2027). T1
    onshape_ux a_sketchs_first_horizontal_distance_to_the_origin_scales_it.
  - Drag: a point that can't reach the pointer follows it on one axis (solver.rs drag_leaving last fallback;
    skdim18-drag-defined-vs-free: rect on origin, width 30, corner -> (40,30) gives height 30). T1 onshape_ux
    a_corner_held_on_one_axis_follows_the_pointer_on_the_other. Watch the full sketch suite for drags that used to stop.
  - TICKETS: not yet edited. Mark ASM-MATE-FIRST-PICK-MOVES (row ~103) [x]: all 15 takes match (replay 07:4x).
- Replay scores (vibex8, pre-fix trees): skdim18 23/38, 1137/1233 (rdim.log). Remaining after the fixes above:
  angle takes (angle-previews, -text-drag-quadrant s16, typed-angle-rad, matrix-angle) and typed-variable-expr,
  matrix-circle-*, circle-circle-previews = click-pixel mapping: our clicks land 0.2-0.5 mm off live's (different
  per take), amplified by scaling; runner/camera question, not dimension code. dblclick-click-away fixed by land12.
  asm15: 16/23, 290/366 (rasm.log): all 15 ASM-MATE takes match; 7 drag16-asm fail at s3 (live Part 2 at -50 after
  the 2nd pick, ours 0). DECISION NEEDED (lead): drag16 reads transforms via live-only asm16.js ("occurrence
  transforms", recorder 11-28.13) = moved at the 2nd pick; the ps125 takes (recorder 11-18.1) read unmoved before ✓
  for the same steps on the same start. Ours follows ps125 (03a23b3d18 hides the preview onto a fixed instance).
  Which read is live's truth? sk16 (20 drag16-sk) replay RUNNING (bw9mghr63, /root/tmp/skasm/rsk16.log): score it,
  then mark psui's drag16 TICKETS rows [x] where they pass.
- Report to the lead after landing (<=5 lines, include the decision above).
- Later: skdim18-circle-rims-{iso,normal} (live 7aa37d32), mate items (Fillet 2 edge midpoint Z, revolute fillet-arc
  X sign, spline-face flip checkbox).

## FIRST (11-28 15:5x UTC): QUEUED 0b1191aa (land7: USE-MID + ui-parity free spline derivatives + used-line menu test fix; ps-ui lib 698/0 Mac) and 12e62dfa (land8: new Slider/Revolute preview in the state, Fastened/edit keeps MateSession.opened_at; asm-ui lib 244/0 Mac). Replay part 2 on vibex8 (~/tmp/skasm/rep2.log). Report to lead on land: also the 15 sketch-used-* now stop at step 28 (Tangent vs Horizontal hinges on the click pixel: SKETCH-CLICK-ONE-PIXEL, lead's call). Waiting on live: slider orientation (REQUESTS 13:3x), loft (15:1x).
## NOW (16:3x): land9 = sketch pattern empty click (one entity commits, 2+ keep the tool, live pattern-click-1128), clockwise tangent arc stored clockwise + exported from its start (tangent-arc-from-line-start s10), a slot's own curve clicked again commits (slot-on-spline s12). Replay part 2 (fixed comparator): 10/18, 348/623; open: used-* step 28 TANGENT vs HORIZONTAL (lead 16:4x: recorder artefact, not a product gap; live retakes the sketch-used set clicking (0,39) unambiguously; no code change), mistake-asm-spline-mate-same-part s7 tooltip (live's reads '(Hidden) Fastened Offset Simulation connection' after the error: likely its reader). Probe patch now /root/skasm-scratch/skloft2.patch (SKLOFT sections/rows/len + SKLOFT_V=p).
## LOFT (11-28 16:1x): cf-surface-pattern Loft 1: live (live/skasm/loft-1128) = ours in sections (centripetal knots), u pairing (by each profile's parameter) and natural cubic columns; ONLY the middle section's v differs: live 0.496872, ours (mean chord) 0.500333 -> 20482.36 vs evArea 20480.0518 (live.jsonl's 20480.53 is mass props). Pole-centroid spacing (SKLOFT_V=p) gives 0.496759 / 20479.985: close, not exact. A/B (bin/loftab.sh, Mac, 21 loft models, 17:4x): pole centroid REJECTED: worse on c2-hunting-knife 51->49, c2-loft-guide-curves-wave-washer 7->6, c2-loft-paths-guides 29->16, c2-surf-workshop-knifehandle 30->9 (surf-workshop-loft 11->12 only); cf-surface-pattern's first difference stays feature 36. Probe reverted (patch kept at /root/skasm-scratch/skloft2.patch). Loft v rule still open, P3: no single-rule fit found.
