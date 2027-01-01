# Interaction feel (psui, from 2026-11-12)

How picking, hovering, snapping, selecting and dragging feel, number by number, against live Onshape. User-approved
P1 (lead 11-12). Live measures the 3D side (live/feel/3d.json, behaviours.md "feel (3D)"), live2 the sketch side
(live/feel/sketch.json, "feel (sketch)"); psui keeps this list, ours, and a test per number.

**Rules**
- Every number has a test that runs on every build, at a device pixel ratio of 1 and 2:
  - offscreen (crates/render/tests/offscreen.rs) or GPUI without a GPU where it can be (T1);
  - through the real pointer and the GPU's own pick otherwise (part-studio-ui `feel_tests`), under the GPU lock; they
    skip, saying so, where no adapter or no working readback exists (CI's Linux runner, macOS CI's white readback).
- Distances are CSS px on screen unless stated; "reach" is the largest offset that still lights / snaps / takes.
- Status: **=** matches live, **≠** differs (fix queued, biggest feel impact first), **?** live not measured yet,
  **–** ours not measured yet.

## 3D (Part Studio and assemblies, outside sketch mode)

Live: live/feel/3d.json and behaviours "feel (3D)" (11-13 02:10; DPR 1, two zooms, the same in px). Onshape's client:
`MOUSE_PICK_RADIUS_PX` 5, the pick a 10 × 10 px square round the pointer (×DPR, so CSS px at any ratio), sorted by
priority, then the front-most, then the nearest.

Reach, hold and priority are one table-driven offscreen test, render `the_3d_pick_matrix_matches_live` (the pick
buffer as the viewport picks it, at DPR 1 and 2; each target measured both ways and averaged, as where it sits in its
pixel moves one side a pixel against the other, live's too): **matched 15 / 15** (11-13 06:02 UTC); box select 3 / 3
(part-studio-ui `feel::box_select_takes_what_live_takes`); presses 5 / 5 (app-core `presses_drag_and_open_the_menu_as_live`,
GPU `feel::presses_orbit_box_and_open_the_menu_as_live`).

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| Pick area | a square of 5 px each way; an edge from 7 over a face | the same (`PickBuffer::pick_reaching`, `PICK_RADIUS`, `EDGE_OVER_FACE_REACH`) | matrix | = |
| A part hidden behind another, selected or hovered | its orange silhouette (selected) or light-orange outline (list-row hover, a face's hover) is drawn through the part in front; the fill only where it shows (live2 11-14, feel/hidden-part-selection.png) | the same: selected, `outline_through` on the part's meshes (studios' renderer flag); hovered, the hover mask takes the part's whole image, depth ignored | GPUI `a_selected_part_outlines_through_parts_in_front`, offscreen `a_hovered_part_is_outlined_through_the_part_in_front` | = |
| Priority | sketch point > sketch line > mate connector > vertex > edge > origin > sketch region > face > plane; the nearest within it | the same (`PickKind::priority`) | matrix (a sketch line over a part edge, a sketch point on a vertex) | = |
| Edge (over the background or its face) | lights at 5 px over the background, 7 over its face; no hold (live reach-px-1119 / 32b2e16dd and 7c6d6ce55, full-page shots; a click 4 px out takes it, 5 nothing; 6 px into the face takes it, 8 the face; the 11-18 7 / 9–10 was the viewer's internal pick) | 5 / 7, no hold (an edge picks at its drawn width, `DRAWN_PICK`; over a face the pick reaches edges 7 px, `pick_reaching`) | matrix; GPU `feel::a_click_beside_an_edge_selects_what_is_lit` | = (fixed psui 11-19; was 7 and held to 10 over both) |
| Vertex | a 14 px square: the pointer's pixel -7 to +6 px from the vertex's rounded place on both axes (7 / 6 along the axes, 9.9 on the diagonal), the same at fit and zoomed in, clicks alike (live2 vertex-reach-1209, 672 rows) | the same (`PickClass::Point`: the square round the projected vertex) | GPUI `feel::a_vertex_hovers_in_a_14_px_square_round_it` | = |
| Sketch line / point, not editing | 7, lit to 9–11 / 7–8, lit to 7–8 (retaken 11-18; the line 5–6 on 11-13) | 7, 9 / 7, 7 | matrix | = |
| A part in iso with the planes behind and through it (user P0 11-17) | the part lights, never a plane behind it: each face's middle (a face, or a seen edge by it), a top corner 5 px out its vertex; beside it a plane | the same | GPU `feel::part_faces_and_vertices_light_over_the_planes_behind` | = |
| A block wholly behind the Front plane (live psui/hover-pick-1120, 11-17) | a transparent plane never wins over geometry behind it: every face's middle lights the block; an edge with only the plane beyond lights at 5–6 and holds to 9 from the plane side, 4 / 8 from its face; the plane lights only where nothing is behind it | the same (planes see-through in the pick, priority 0) | GPU `feel::a_block_behind_the_front_plane_lights_through_it` | = |
| A sketch point vs its line, not editing (live hover-pick-1120 row 2) | moving along the line inward the point takes over 8 px before the end, the line back at 9; beyond the end / across 6–7 | a part vertex's square: lit while the pointer's pixel is −7 to +6 px from the point's rounded place on both axes (live's along and across walks give exactly that: 8 inward is −7 on x, 6 beyond the end) | GPUI `a_shown_sketchs_line_and_point_reach_outside_sketch_mode_as_live` (−7 / −8 / +6 / +7 px on each axis) | = |
| Plane border | 6 off a level edge, 7.2 off a slanted one (8.05: not), no hold (live reach-px-1119) | 6 / 7, no hold (picked at its drawn 2 px, `DRAWN_PICK`, `NO_HOLD`) | matrix; GPU `feel::a_plane_lights_6_px_past_its_edge` | = (fixed psui 11-19; was 7–8 level, 9 slanted) |
| Assembly instance edge / vertex | 5 / 7, no hold (live reach-px-1119: the same as a Part Studio) | 5 (6 at 2x: its 1.25 px), no hold (`NO_HOLD`, `DRAWN_PICK`) / 7 | matrix | = |
| Silhouette edge | an outline edge: 5 px over the background, 7 over its face, no hold (live reach-px-1119 clk4 / clk5, fe1-out; the 11-18 7 / 9–11 was the viewer's internal pick, as the Edge row's) | as an edge (the Edge row) | GPU `feel::a_click_beside_an_edge_selects_what_is_lit` | = |
| Mate connector | its triad and ring: 22–23 px across, 14–15 down on a face's centre; on a vertex 22 across, 16–21 down, and it wins over the vertex throughout (retaken 11-18) | drawn at Onshape's MATE_CONNECTOR_DIAMETER_PX 36 (`MC_R_OUT_PX` 18) with the 5 px pick: in an assembly 22–23 across, 15 down on a face's centre and on a vertex, over the vertex throughout (the overlay's pick first); live's 16–21 down on a vertex is a Part Studio's hold (an assembly has none) | GPU assembly `feel::a_mate_connector_reaches_as_live_and_wins_over_its_vertex` | = [asm] (in an assembly; a Part Studio's untested) |
| Vertex vs its edge; edge vs edge 5.6 px apart | the vertex anywhere in its square, with its edge lit too (vertex-reach-1209 edge passes); on an edge within a pixel its midpoint beats the vertex 7.5 px from it on a jump, 8.5 once lit (ms558 252 / 256); the lit edge holds 3–4 px past the other | the same (`midpoint_over_vertex`); the held band wins by distance | GPUI `feel::a_vertex_hovers_in_a_14_px_square_round_it`, `feel::a_small_arc_picks_its_midpoint_or_end_until_zoomed_in` | = |
| Hover timing | a pick on every move below 0.15 px/ms; faster: after a pause of min(5 × the average pick, 250 ms) (live drift-1120: drawn lit 113–259 ms after a fast move, was 455–611 with slower picks; constants unchanged); a fast move off clears on that move (5–7 ms, was ~150) | the same (`prehighlight_delay`; the fast move's clear in `Viewport` mouse move) | app-core `prehighlight_waits_for_a_pause_as_live`; feel_tests::a_fast_move_off_a_lit_face_clears_it_on_that_move | = |
| Edge midpoint target | a 9 px square round it, from the first frame the pointer is on the edge there, whatever the approach (live hover-matrix-1121 mid-paths: along the edge either way, 90 / -90 / 45 / -45 / 135°, 1–2 px steps; only a single-event jump, never a hand's, kept the edge); a shown sketch's line or arc in the Part Studio: the same, a click there selects the midpoint (live hover-matrix-1121 ps/sketch-linemid-*, sketch-arc-*; live2's rr/ln.png "never its midpoint" withdrawn); in sketch edit the line (sk/linemid-*) | `update_hover` (`midpoint_hover_step`), a shown sketch curve as a part edge (fixed 11-21, qa FEEL-SKETCH-MIDPOINT-CLICK-PS); was: a sketch curve took its midpoint only with a feature dialog open; the midpoint only after moving on or a 60 ms dwell, the edge kept lit after a rest | behaviors `hovering_near_an_edge_midpoint_targets_the_midpoint`; hover_matrix `mid_path_*`, `sketch_linemid_*`, `sketch_arc_*`, `sk_linemid_*`; sketch_hover `a_shown_sketchs_line_and_point_reach_outside_sketch_mode_as_live` | = (fixed 11-21) |
| …its look while hovered, and on a selected edge | live hover-matrix-1121 + user 11-21 shots hover-point*: only the point lights (never its edge), an opaque marker: light centre #ffd8ac (selected edge: solid #ffb32e) ~3 px, a darker ring #c49867 ~5 px, the #f6c285 disc to ~11 px, no dark outline; a selected midpoint hovered, the same marker; an edge hovered elsewhere: its band runs over the dark midpoint ring | the same (the band piece over the ring, `midpoint_band_piece`); was: the edge band and a dark ring after a rest, a jump onto a selected midpoint lit the edge, the ring over the band | sketch_ui_tests::a_hovered_edge_midpoint_lights_only_the_point, sketch_hover::a_hovered_edge_midpoints_marker_has_lives_pixels; hover_matrix (one test per cell and path) | = (fixed 11-21, user P0) |
| A hovered / selected sketch curve's band | live hover-matrix-1121 ps/sketch-*, sk/*: the 5 px band with the curve's own colour showing through its middle at 22 %: #F2C694 / #F2B034 over the Part Studio's grey line, #C89C96 / #C88536 over the edited sketch's blue | the same (fs_line blends the line's own colour under the core, `sketch_curve_color` for the midpoint's band piece); was: a dark middle #D2A674 / #D29015, no blue (qa FEEL-SKETCH-BAND-MIDDLE) | hover_matrix `sketch_line_*`, `sk_line_*`, `sk_arc_*` | = (fixed 11-21) |
| A vertex hovered / selected | an 11 px see-through disc, the edges meeting there showing through: #f6c285 hovered, #f6a612 selected, a selected one hovered unchanged (live hover-matrix-1121) | the same (builder: a disc at ~0.72 alpha with an opaque rim); was: an opaque disc | hover_matrix `vertex_*` | = (fixed 11-21) |
| Click | adds; on a selected entity removes; on empty space clears; Shift+click on empty space keeps; Shift+click on an entity toggles it; Escape keeps the selection, Space clears it (sel-gestures-1122) | the same (`on_viewport_event`'s Click; Space = ClearSelection) | `feel_tests::clicks_in_3d_add_remove_clear_and_ctrl_opens_the_menu` | = |
| Ctrl+click | the context menu of what is under the pointer, selects nothing (every OS; on a Mac Cmd+click is a plain click) | the same | `feel_tests::clicks_in_3d_add_remove_clear_and_ctrl_opens_the_menu` | = |
| Double-click | a face: shows its feature's sketch drawn as an edited sketch looks and through the part (feel/3d dblclick-face.png: 2 px blue, its corner dots, the back base line seen through), the two clicks select then deselect, its feature and sketch rows related until the next click (an empty click clears both: live2 11-17 sel-feel 2, 3); an edge: nothing | the same (`sketches_shown_for_now`, `SceneOptions::through_sketches`; the next click clears `dblclick_related`). qa 11-18 on 591643fc: drawn depth-tested, 1 px in the inactive colour, it vanished into Part 2's base edges; qa on 850ae7f3: through but grey (a sketch not edited carried no constraint states), its back dot hidden: now its solve's colours (blue under-defined) and its dots on top too | part-studio-ui `a_face_double_clicked_shows_its_features_sketch`, GPU `a_face_double_clicked_draws_its_sketch_through_the_pointer` (two-blocks, Part 2), model `a_sketch_not_edited_carries_its_constraint_states` | = (fixed 11-18) |
| Select other (`) | the "Select other" panel at the pointer + (100, 51), 220 px wide (live2's chrome.json) | `SelectOther`; no point marked where it was asked, the list's border stays grey and no scrollbar on hover (live uip/select-other-row-click-3; qa FEEL-SELECT-OTHER-LOOK) | chrome matrix "select other / its place", "its size"; list `select_other_row`, `select_other_draws_no_point_where_it_was_asked` | = |
| Box select | left → right: window (faces and edges wholly inside, hidden ones too, no vertices, no part: 18 round a block, 5 round its right half); right → left: crossing (13 over that half); plain and Shift add, a box over what is selected keeps it, Ctrl removes (sel-gestures-1122) | the same (`box_ids`) | `feel::box_select_takes_what_live_takes` | = |
| Long press (left) | a release selects only when held under ~0.5 s (≤504 ms selects, ≥533 ms nothing), on the page's clock; no Select other (live longpress-1122) | nothing selected from 520 ms held (`Viewport::long_press_cancels`; the assembly keeps selecting at any hold) | `feel_tests::clicks_in_3d_add_remove_clear_and_ctrl_opens_the_menu` | = |
| List × viewport (live hover-list-1122) | a feature row's hover outlines the parts it made #ffc685; a selected feature row: their faces #e4aa38, outline #ffa90a; a selected part: faces #f0bb58, outline #ffc04c; hovering a selected row or part, or a face of it, changes nothing; a suppressed feature's row lights nothing, its sketch's row its curves, a hidden sketch's row its curves through the parts as a hover band; rows below the rollback bar light nothing, a row above it still its part | the same (`highlighted_hover`, `selected_feature_geometry`, `Scene::body_outline_rgb`) | `hover_matrix::the_list_viewport_matrix_matches_live` (p01-p31, the viewport cells) | = |
| Selected faces and edges through the part | fills never see-through; a selected face's boundary loop and a selected edge drawn over the part (edges thicker), a hidden selected face an outline through it; a part selected from its Parts row a paler amber, nothing through (sel-see-through-1122) | the part edges drawn again where hidden, only their selected lines (builder `selected_edge`, `hidden_only`) | GPU hover_matrix `a_hidden_selected_faces_outline_shows_through_the_part` | = |
| Connector axes over a lit vertex | a mate connector on a hovered or selected vertex: the blue z-axis drawn whole over the vertex's lit disc down to the centre, the rim under it (hover matrix b3/ps-mc-hover) | the glyph's axes an `over_lines` instance; over-lines lines and points drawn in layer order | GPU hover_matrix `b3_connector_hovered` | ✓ |
| A picked edge's band over a hovered face's line | Fillet field, an edge picked, a face hovered: the band uniform #ffaf25 (78 % over the face's #ffc685 boundary line beside it) (b3/dlg-face-otherhover13) | `consumed_picks_overlay`: the band of a picked edge next to the hovered face styled `LineSegment::OVER_LIT_FACE`, its core opaque at 78 % over #ffc685 | GPU hover_matrix `b3_field_face_hovered_edge_picked` | ✓ |
| Hover after a dialog's Enter | the pointer still on an edge's midpoint when Enter commits: nothing lit until the pointer moves (workflows-1123 03 s12-14) | `hover_held_at` set in accept_edit, cleared by a move > 0.5 px | GPU hover_matrix `nothing_lights_under_the_still_pointer_after_enter` | ✓ |
| A picked edge or vertex under a sheet metal preview | Hem / Flange: the picked edge solid orange where the wall meets it; Corner break: the picked corner's disc where it was (workflows-1123 01 s12, 03 s11, s16-20) | `consumed_picks_overlay`: edges also drawn where hidden; consumed vertices' discs | GPU sm_feel `a_flanges_picked_edge_is_solid_along_its_wall`, `a_corner_breaks_picked_vertex_keeps_its_disc` | ✓ |
| Menu on faces of two parts | the two parts' menu, 26 rows, none greyed (Hide 2 parts … Copy 2 items … Delete 2 parts…, Delete 2 features … Add appearance to 2 faces…); on an unselected face of one of them only the face count grows (multi-part-menu-1122) | the same, less the cloud's Add comment (`open_context_menu`'s several-parts branch) | `two_parts_faces_give_the_two_parts_menu` | = |
| Hover during a box drag | nothing lights (faces, edges, planes; assembly too); a box pressed on a lit plane keeps that plane lit to the release, no other plane lights; a crossing box selects no plane (box-hover-1122) | the same (`Viewport::box_plane`; `box_ids` takes no plane) | GPU `feel::a_box_drag_lights_nothing_and_selects_at_release`, `feel::a_box_from_a_plane_keeps_that_plane_lit_to_the_release` | = |
| Left press → drag (box) | more than 2 px and 50 ms after the press | the same (`press_becomes_drag`) | app-core, GPU feel | = |
| Right press | orbits from the first pixel; the menu still opens on release within 4 px and 1 s | the same (`right_release_opens_menu`) | same | = |

### Live fc-1120 (psui's batch, live 11-21 02:17; behaviours "psui fc-1120", live/psui/fc-1120/)

Live's times are a software GL's (SwiftShader); the server replies are the reference.

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| (1) Hover in a sweep | a 0.40 px/ms sweep over the dense part lights nothing; a 0.05 px/ms one over the block lights 9 times on its way; lit 61–131 ms (dense vertex / edge), 206–264 (face) after the last move | the hover-timing rule above: picks only below 0.15 px/ms, else after the pause | app-core `prehighlight_waits_for_a_pause_as_live` | = |
| (2) Sketch drag | the corner 2–4 px from the pointer every frame; a line's middle moves only across itself, the sides stretch; the model updates on release | the same (`a_rectangles_corner_and_side_drag_as_lives`); the model is rolled back to the sketch while it is edited | scene `a_rectangles_corner_and_side_drag_as_lives` | = |
| …glyphs and the region fill during the drag | all glyphs gone, Show constraints on or off, and the regions' grey fill; both back on release (recheck 02:44) | shown throughout: now hidden while geometry is dragged (`geometry_dragging`, `SceneOptions::sketch_dragging`); the fill came back only on the next rebuild after release (qa FEEL-SKETCH-REGION-FILL-AFTER-DRAG), now the release rebuilds the scene | `glyphs_and_the_region_fill_go_while_geometry_is_dragged` | = (fixed) |
| …a 30 mm width on the bottom line, the top-right corner dragged | the width holds, the rectangle slides with the corner (x +22.2 mm), the top follows (+16.4), the bottom stays | nothing moved (the dimensioned line held still, its steps failed): now where the hold can't reach the pointer, a least-change solve (`Sketch::drag`) | scene `a_rectangles_corner_and_side_drag_as_lives` | = (fixed) |
| (3) Sketch region hover | an orange outline rgb(255,198,133) 2–3 px, the fill unchanged; in Extrude's field lit from 6 px outside its edge | the outline (#ffc685, 3 px), no fill; outside, a region field takes a bounding curve for its region at the curve's reach (6.75 px: lit 6 out, not 7; was the fill's 4) | scene edge_looks `a_selected_sketch_region_is_a_pale_fill_inside_an_orange_outline`; GPU `sketch_hover::a_small_circles_region_lights_in_a_region_field` (iso, two rim points) | = |
| …sketch mode, no tool (recheck 02:44, 1 px steps) | the bottom line lights at 4 px outside, 7 inside, no hold (lets go at 5 out; the region from 8 in); the region everywhere inside but over glyph boxes; iso (recheck 2, fc11d, constraints off, a 16° line): 6 out / 8 in, the same holding, past 6 out the default plane behind (Front / Right) | inside a region 7.8 px straight out (fc11d's iso 8 px below a 16° line is 7.69 across), outside it live's 5 px pick square round the pointer (4.9: Top's 4 / 5, iso's 6.07 across a 16° line); past the reach outside, the plane behind (`pick_at_pointer_without` the sketch's own) | sketch_hover `sketch_hover_reach_and_priority_as_live` | = |
| (4) Redo | Ctrl+Y; Ctrl+Shift+Z nothing (Linux); no toast | the same | app-core `actions::tests::shared_keys_follow_lives_list_per_os` | = |
| (5) Fillet, an edge of a tangent chain clicked | only that edge selected and listed (1 "Edge of Extrude 1"); the chain only in the preview; Tangent propagation off shrinks it | the same (the chain added at regeneration, `propagate_tangent`) | `a_fillet_lists_only_the_clicked_edge_of_a_tangent_chain` | = (new test) |
| (6) Extrude depth typed, Enter / Tab | Enter keeps the dialog open and previews; Tab focuses the next control (a button) and previews | the same (`apply_on_enter`; the field's blur) | dialogs matrix "preview / not while typing; Tab sends it", "keys / Tab from Depth…" | = |
| (7) Mate connector feature, its origin on a face | the nearest inference point (centre to corner 53 px apart: the switch between 24 and 27 px); a corner click "Vertex of Extrude 1", Attachment To owner; away from the points "Face of Extrude 1", To selection | the nearest (the switch at 26.5 px); the corner's chip read "Face of Extrude 1", To selection: now as live (stored on the face, the vertex its secondary) | `a_mate_connector_picked_at_a_hovered_faces_corner` | = (fixed) |
| (7b) Mate connector feature, Shift and after the pick (live mc-infer-1122) | Shift locks the hovered face (its points still snap; over another part the face stays lit, the glyph at its centroid; released: the new face at once); after the pick the connector's disc turns pale #d2e3ed, the owner part outlined #ffc04c, no inference anywhere, another part hovered: its whole outline #ffc685 | the same (`update_inference` lock, `ConnectorLook::Placed`, the hover band on the preview layer too) | `hover_matrix::the_mate_connector_feature_infers_as_live` | = |
| (7c) Mate connector feature and the mate dialogs, a cylinder's side (live2 12-23 MC-CYL-AXIS-ENDS, two takes alike; a hole's wall the same) | the first move onto it gives the axis's middle at any height; every later move the nearest on screen of its bottom, middle and top, hidden or not, at any distance; rest changes nothing; off it and on again starts over; a second move within the same frame still belongs to the first | ours took the nearest on the first move already when the pick was ready before the move, and only ends within 50 px: now `PointerEntry` | GPU `the_mate_connector_feature_marks_a_cylinder_a_vertex_and_a_cap_as_live`, `a_hovered_cylinder_side_is_outlined_round_its_image` (real moves), `a_cylinders_side_takes_its_middle_first_then_the_nearest_of_its_axis` | = |
| (8) A see-through part (its appearance) in front | hover and click take its face; Alt+hover / Alt+click the face of the part behind | the same (`pick_through_transparent`) | `alt_picks_through_a_see_through_part` | = (new test) |
| (9) Panel collapse / window resize | the model stays centred (moves half the width change), scale kept; the toggle's tooltip "Features and parts" | the same (the camera's target at the canvas centre); the tooltip read "Collapse / Show the Features and parts list": now as live | list matrix "panel / the list toggle: its tooltip, the model kept centred" | = (fixed) |
| (10) Version compare, a click on a part | no Measure readout; no hover highlight; a click selects the clicked face (the cylinder's top blue, its side gold) and its Extrude 2 row ("Feature does not exist in target."), a second click clears both | no readout; hover lights nothing; a click takes the face and its feature row, a second clears both (studios 7d64e534) | measure matrix (readout); studios' compare tests | = |
| Cut list wheel (qa CUTLIST-WHEEL-SIDEWAYS; live behaviours of that name 11-21 03:11) | a plain wheel over the rows or header scrolls the panel, never the table; Shift+wheel or a sideways wheel scrolls the table, the panel stays; over the footer strip nothing | a plain wheel scrolled the table sideways: now the grid and the panel body each scroll on their own axis only (`restrict_scroll_to_axis`) | `a_cut_list_wheel_scrolls_the_panel_and_a_sideways_wheel_the_table` | = (fixed) |
| Row menus with the bar rolled back (qa FEEL-ROW-MENU-ROLL-TO-HERE; live 11-21 03:15, dm/rollback-menus.json) | a row below the bar: Rename, Add selection to folder…, (Section view… / a sketch's Hide other + all sketches), Suppress, Dynamic suppression, (Un)configure suppression, Roll to here, Roll to end, Delete; the sketch the bar is under keeps its full menu with Roll to end, shown | those items were missing; the sketch stayed hidden (auto-hide counted consumers below the bar): now as live (`studio::sync_sketch_visibility` counts only features above the bar) | list matrix "menu / rolled back under Sketch 1"; ops `consumed_sketches_follow_their_consumers_as_live` | = (fixed) |

## Sketch (editing a sketch)

Live: qsnap (behaviours "sketch snapping and hover", 11-12) and live2's "feel (sketch)" (11-13 00:55, live/feel/sketch.json;
two zooms, A 0.2754 / B 0.2316 mm/px; where they differ both are given).

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| "Orient normal to sketch on edit" (live2 sketch-entry-1118) | editing a sketch from iso turns the view to its normal; ✗ leaves it there | turned, then ✗ went back to the view before; now it stays | sketch_ui_tests `orient_on_edit_turns_to_the_sketch_and_exit_keeps_the_view` | = (fixed) |
| A line's end snaps onto a line | ≤ 7 px, not 8 | 7.5 px (`INFERENCE_PX`) | inference tests; GPUI `a_line_ends_on_the_hovered_point_at_scale_1/2` | = |
| …onto a point / a centre | a 15 px square: 7 px straight out, 9–10 diagonally (catalogue); onto a centre: COINCIDENT, not CONCENTRIC | the square on screen | matrix | = |
| …onto a midpoint | ±5–7 px along the line; live midreach-1120: a fixed ~±7 px (a 15 px square, as a point's) at 0.032–0.513 mm/px, on a 40 and a 10 mm line, crossing it or stepping off after a rest alike (drift-1120's ±2.5 px at 0.032 withdrawn: that line started on the origin) | on screen the same 15 px square as a point's (inference.rs `in_point`: `box_len < 7.5 px`); 6 px (`MIDPOINT_REACH`) only without a view | scene `a_snapped_point_or_midpoint_gets_the_square_and_a_curve_none` | = |
| Horizontal / vertical to the line's start | 15 px bands: 7–8 px each side (catalogue; live2's first take: 7 / 6) | 7.5 px (`inference::HORIZONTAL_REACH`, `VERTICAL_REACH`) | sketch `lines_are_15_px_bands_and_points_15_px_squares`; scene `drawing_a_line_snaps_in_px_bands_and_shift_snaps_nothing_as_lives` (7 px at 40 / 80 / 160 / 320 px from the start, live 11-17 sketch-snap-1117: no angle rule; a woken point's vertical the same at 60 / 150 px); matrix | = |
| Alignment with another point | a point wakes when a COINCIDENT / MIDPOINT / QUADRANT snap lands on it (its wakeupInferenceSource: no rest time, a 10 ms rest or a slow pass woke it, a 30 ms rest with no snap didn't) and stays woken for the line; the origin always; the alignment band 15 px (±7) both ways (live feel retaken 11-18) | a point wakes on a snap onto it (Endpoint / Center inference, an external vertex snap), no rest (was `ACQUIRE_REST` 100 ms, fixed 11-18); the bands ±7.5 px. A line's midpoint snapped onto wakes too: the click on its alignment makes a point there, MIDPOINT on the line, the new end HORIZONTAL / VERTICAL with it (live align-mid-1118: `<new>.endSnap0`; it follows the line); live offers no QUADRANT inference on a circle, so none there | scene `a_point_aligns_once_a_snap_lands_on_it`, `a_passed_midpoint_gives_alignment_and_a_point_there` | = (live recheck 11-18 on green b5b664aaa: a pass with no rest aligns, none without the pass; midpoint sources fixed 11-18) |
| Perpendicular | through the start, to a woken line (snapped onto); a chain's square corner to an axis-aligned segment is Vertical / Horizontal (sketch-line-chain, live2's variants 11-19 17:xx; one 11-19 take gave Perpendicular, rule unknown); 6.74 px off at 80 px long, not 7.0; 6.65 at 150, not 8.0 (a px reach, not an angle; live2 12-24); started at a held line's midpoint, square to it: Perpendicular (sketch-line-from-midpoint, live2 retake 11-19 16:4x); started on it off the midpoint (3, 6, 12 mm at 3.63 px/mm, Line tool or a rectangle's edge): COINCIDENT + PERPENDICULAR, never Vertical; 1 mm off snaps to the midpoint (live inference-1866 (d) 11-26, REQUESTS 7071); across a held line, both ends clear: Vertical (live retake sketch-tools-1119 cross 06:47) | the same (fixed skasm 11-26: a start on the line is Perpendicular anywhere along it) | sketch `a_woken_line_gives_parallel_and_perpendicular_through_the_start`, `square_to_a_held_line_from_its_midpoint_is_perpendicular`; scene `a_line_up_from_a_held_line_off_its_midpoint_is_perpendicular`; ui-parity sketch-line-from-midpoint; matrix, sketch-line-chain | = (live recheck 11-19 09:03 on green bfe09bcd: a line drawn across a held line, both ends clear, shows only Vertical after the crossing) |
| Parallel | through the start, to a sketch line snapped onto (woken); never before (catalogue "wakeSummary") | the same | sketch `a_woken_line_gives_parallel_and_perpendicular_through_the_start`; matrix | = |
| Tangent (from an arc's end; ending on a circle) | 6–7 px; ending on a circle within 6 px of the tangent point (10 px: only Coincident) | from an arc's end 7.3 px at any length (live2 hm1223-tanr); ending on a circle: the true tangent point from the start within the 7.5 px snap radius along the circle, the end placed on it (was a 3° angle: ~2 px on a 36 px circle) | sketch `tangent_hint_from_arc_end`, `a_line_ends_tangent_on_a_circle_near_the_tangent_point`; matrix rows line/arc-end/tangent, line-end/circle/tangent | = |
| Two at once | horizontal + on a line both; a point snap beats horizontal; a point beats its line | the same: H/V where the axis crosses a curve near the pointer takes both (`inference::infer`) | sketch `two_inferences_at_once_as_live` | = |
| The target snapped to last | stays while anything of its rank under the pointer is on it; a point or the line's own end coming into reach takes over (live 11-18 sticky-snap, real pointer: the line stays 2–4 px under a point 12 px above it, the point from 5; a line's end lights 5.6 px before it); not forgotten when nothing is under the pointer (client WT@9146346 lastInferenceTarget) | the same (`SketchEditor::snap_target`, `Inference::targets`; reset with the tool) | scene `the_line_snapped_to_last_stays_against_its_rank_not_a_point` | = |
| An opened sketch an upstream change moved (the user's hat15b Sketch 1, 1.1 mm) | edited where it is shown: its lines light to 7 px either side | the same: the draft takes the regeneration's solve on entering, not an undo step (was the stored place: lit 30 px to one side, none 3 px to the other) | part-studio-ui `an_opened_sketch_is_edited_where_its_solve_shows_it`; checked in hat15b | = |
| Two at once, shown | perpendicular × a lit model edge (live2 combo-perpEdge, 11-14): ⊥ then coincident, 20 px boxes 2 px apart, the first +15 / +25 px from the pointer (a single glyph +20 / +20); the order is the created constraints' (live2 sketch-snaps.json "combined"); a parallel never meets a model edge (parEdge: only COINCIDENT); the reference segment and the line or edge landed on lit, the rubber band dashed and a dashed guide to an aligned point; both constraints; any two zones crossing combine (a direction or an alignment × a curve or an edge, a direction × an alignment; not two directions: perpExt), the crossing nearest the pointer of several ("three") | the same (`sketch_mode::inference_icons`, `glyph_offset`, the editor's crossings; glyphs by the pointer). Glyph order: the constraints' order, as live2's batch 2 | scene `a_combined_snap_shows_each_glyph`, `crossing_zones_combine_as_live`, GPUI `a_square_to_the_last_segment_crossing_a_lit_model_edge_takes_and_shows_both`, matrix `combo/*` | = |
| 3 point arc onto a semicircle | the third click within 7.5 px of the semicircle over the ends (inside or out, anywhere along it) draws that semicircle; MIDPOINT holds its centre at the ends' midpoint (live2 arcmid: 7.5 / 6.8 px yes, 8.0 / 7.9 no) | the same (`ARC3_SEMICIRCLE_PX`, `MidpointOf`) | scene `a_three_point_arc_snaps_to_the_semicircle`; ui-parity sketch-tangent-arc-from-arc | = (fixed) |
| Snap target look | yellow-orange square, 17 px, round a point / midpoint; none on a line | the same (`SNAP_SQUARE_*`) | scene, same | = |
| Inference glyph | centred 30 px right of and 30 below the pointer, not the snapped point, for every snap kind (feel/drift-1120 sk, 38 crops: the bar on +23..+36, the coincident mark on +24..+35; the "about +28, +28" mid-drag was read by eye from one shot with no pointer record); same frame as the preview (35–60 ms) | its 20 px box at the pointer + (20, 20): centred (30, 30) | GPUI `a_snap_glyph_sits_30_px_right_of_and_below_the_pointer` (±1 px: the pointer's sub-pixel place) | = |
| A dragged end onto an end / a midpoint / a line / a circle's rim | 6–7 px every side / ±7 along the line / the 15 px band / ≈ 15 px across the rim (5–6 out, 8–9 in) (live feel retaken 11-18, 1 px steps); no H/V with its own start, but once the drag has snapped onto a point, VERTICAL / HORIZONTAL alignment to it | the 15 px square for an end and a midpoint, 7.5 px to a line and a rim, on screen (`point_drop_target`); alignment with a point the drag snapped onto (`point_drop_target`, woken on the snap; fixed 11-18 f1a1c756) | GPUI `a_dragged_point_lands_on_a_line_within_7_px`, scene `a_drag_aligns_with_a_point_it_snapped_onto` | = (live re-measured f1a1c756: VERTICAL kept after release) |
| Drags: free line end / body; held lines; dimensioned; rectangle; circle | see behaviours "feel (sketch)" (2); a horizontal line's end takes its start along, level; a line from the origin doesn't move by its body (live2 recheck) | the same (a body drag with a held point leaves the curve: `Sketch::drag`) | scene `drags_move_lines_as_live` | = (live2 11-17: a corner rectangle's corner drag keeps the opposite corner, its side drag moves along its normal: scene `a_rectangles_corner_and_side_drag_as_lives`) |
| Drags of curves and constrained geometry (live2 sketch-drags 11-17, 40 px = 10.795 mm) | circle rim resizes, centre moves; arc end keeps r and the other end (the centre moves) until the chord passes 2r, then a semicircle on it; arc middle keeps the centre; arc centre keeps the end, the start onto the new circle; a shared end takes both lines; a LENGTH line's end translates it, its start fixed it swings; a fixed point stays, no message; an ellipse's rim scales it about its centre; an arc's end released level with its other end takes HORIZONTAL (the glyph during the drag); a dragged point shows its drop's glyph (coincident, midpoint) by the pointer | the same (`Sketch::lives_drag`, the ellipse's rim target, `Drop::Level`, `snap_icons` while dragging; dragged points showed no glyph); was: the arc's radius and other end moved, a LENGTH line turned, an ellipse translated | scene `curves_drag_as_lives` (within 0.27 mm) | = (fixed; live2 run4 re-took the ellipse's minor rim (it follows the pointer, as ours) and a chain's L2 dragged by its middle: it keeps its direction and moves across itself through the pointer, the shared end sliding along L1, which keeps its direction; ours translated L2, now `lives_line_body_drag`) |
| Click vs drag threshold | ≈ 5 px from the press, not time-based | 5 px on screen (`DRAG_START_PX`) | scene `a_press_drags_from_5_px` | = |
| Hover of a sketch entity = what a click takes | a line lights to 7 px, a point while the pointer's pixel centre is within 8 px of it on both axes (tarc581's 16 px square); sketch-offset hits a line 3 mm off | one reach for the hover, the click and the fallback pick: 7.8 px / the point square, with a drawing tool too (`sketch_hover_id`, `sketch_pick_at`, `in_sketch_reach`) | GPUI `a_circles_rim_lights_and_selects_the_circle_not_its_centre_beyond_reach`, `a_line_in_reach_lights_and_is_clicked_when_the_gpu_pick_misses_it`; GPU `feel::the_dimension_tool_takes_the_hovered_line` | = |
| Sketch Dimension tool: reach of a line or a circle's rim (first and second pick) | 6 px above it, not 7; 5 below, not 6; hover lights where the click picks (live2 hm1217-dimreach a, b, c1, c2; 11-13 sketch-snaps' 8 px retaken in hm1217-dimreach-old) | 6 px from the pointer's spot half a pixel lower | GPUI `the_dimension_tool_picks_a_rim_or_a_line_to_6_px_above_and_5_below`, feel `the_dimension_tool_takes_the_hovered_line` | = |
| A drawing tool's point light and snap (live 587 / 590) | Line, Circle, Corner rectangle: a line's end lights and takes the click while the pixel centre is within ~7 px of it on both axes (7 / 7 diagonal on it, 8 off nothing); walked out from it, it stays lit along its horizontal / vertical (12+ px), not on the diagonal (gone at 8) nor walking in along the line (the line from 8, a click there on the line) | the point square at 7.2 px with a drawing tool (`point_square_px`), the click snaps onto the lit point (`square_point_snap`); the acquired end keeps its light past its curve's end (`acquired_end_past_its_curve`) | GPU `a_line_tools_point_lights_only_while_its_snap_or_alignment_takes_it` | = |
| A sketch line or point over a plane (planes shown) | the line or point always wins, whether the plane is behind or in front on screen; the sketch's own plane never hovers (live2 11-17 hover-p0) | what is in reach under the pointer is asked again on every move, also while the GPU's pick stays the plane (`sketch_hover`, `ui.sketch_gpu_hover`); the GPU pick's own priority: psui | GPUI `a_line_lights_over_the_plane_the_gpu_pick_keeps` | = (fixed 11-17; the user's recording) |
| Planes, faces, the region while a drawing tool is active | nothing of them pre-highlights, before the first click and mid-shape (Line, Circle); sketch entities, the origin and snap targets do (live2 11-17 tools-planes) | the same (`sketch_hover`: a plane, face or region pick is dropped while `Tool::draws`) | GPUI `no_plane_lights_while_a_line_is_drawn` | = (fixed 11-17) |
| Constraint from a selection (two lines) | applies at the click, the selection clears, no tool stays; the first-picked line stays and the second moves: Parallel about its midpoint, Perpendicular about where the lines cross, Coincident onto the first's line (lengths kept), Equal keeps its start and direction; H / V one per line, both lines turned level / plumb about their midpoints, lengths kept (live2 11-17 part 2b) | the same (`solve_after_constraint`: `place_second_line`, `level_lines`; `what_moves` lights what moves, the rest held) | scene `the_second_picked_line_moves_as_lives`, `horizontal_and_vertical_turn_both_lines_about_their_midpoints` (live2's numbers, 0.02 mm) | = (fixed 11-17) |
| Constraint toolbar with two lines selected (live2 11-17 part 2b, p2b2.json) | all 13 buttons stay enabled (nothing greyed); Parallel, Perpendicular, Equal, Coincident add one; Horizontal, Vertical, Fix one per line; Tangent, Concentric, Midpoint, Normal refuse in std's words; Symmetric arms its tool with both lines kept; the selection clears and no tool stays otherwise | the same (no button is ever disabled; `constraint_command`) | scene `two_lines_through_every_constraint_button_as_lives` | = |
| Sketch state while editing (live2 sketch-state 11-17) | a free line: blue, the row's blue "−" badge; Fix on the line: the line black, its ends blue (free along it), the badge stays; a HORIZONTAL on that slanted line: the row red "Sketch could not be solved.", no badge, the yellow bubble, the line where it was; deleting it: back to fixed (the bubble gone); deleting the Fix: back to free | the same (Fix on a line holds the line, not its ends; the message was "Sketch has conflicting constraints") | part-studio-ui `an_open_sketchs_state_follows_its_constraints` | = (fixed) |
| A new sketch's row while it is open the first time (live2 hm1221-userflow4 s16) | the blue "−" badge from the first free line on, tooltip "Sketch 1 is not fully defined"; an empty sketch none | the new feature's own row drew no badge and only its name (closed and reopened it had both); now the same | part-studio-ui `an_open_under_defined_sketch_has_the_rows_badge`, `a_new_empty_sketch_has_no_badge` | ≠ → = (psui 12-22) |
| List rows (Part Studio): the fill's height (live2 hm1221-userflow4; 515 selected, 283 related and 369 hovered fills in the feel, asm, menus and sketch shots) | 26 px apart, the fill 24 px high (white between two selected rows) | 24 px on part rows only, 26 px on every other; now 24 px on all | part-studio-ui list matrix "features / rows 26 px apart, filled 24 px high" | ≠ → = (psui, cab7c57202) |
| Assembly list rows (live, 1727 fills in asm, asmcov, assembly) | 26 px apart, filled 24 px high: root, instances, nested, mates, folders; a selected mate, relation or new one also has the 1 px #90CEF1 line (320 of 337; assembly/305, feel3-1118 r8, conflict/cf-2, gear/gr-0), a selected instance none, a new Group's none either, its name #AA252D until the first pick (live2 hm1222-grprow) | instance, nested, mate and root rows filled all 26 px, a new mate's too; no line on a selected mate | assembly-ui `assembly_rows_fill_24_of_their_26_px` | ≠ → = (psui, landed; the app's pixels: 24 of 26 px, a selected mate 23 px and its line, a selected instance no line; asm-list-row-click-adds, asm-select-mate-row, asm-hover-selected-row-then-parts all states as live; a new Group's name #AA252D in shot 01, plain from the first pick on, asm-group-two-instances) |
| Drawing Sheets panel rows (live2 drwrows-1222; drawing/1033, 1036, 1042, 767, drw-shiftN-view / -sheet, q2313/07) | 26 px apart; selected 26 px #B0DCF4 from the row's own indent (sheet 2, view 42, nested view 62 px in the panel); hover 25 px #DAEDF8 from 30 px further in (#A6D8F3 over a selected row), a reference's 26 px over the whole row; the open sheet #E9EEF2 + bar + #90CEF1 line, selected too: the selected fill with bar and line; a view clicked in the tree tints its reference #E9EEF2 with a #D5DFE7 line | the Part Studio's 24 px row across the panel; the open sheet never looked selected, no tinted reference | drawing-ui feel `the_sheets_panels_rows_fill_as_lives` | ≠ → = (psui, landed; the app's pixels in drw-sheet-ref-change-config against live's: the open sheet 25 px + its line, a reference's hover 26 px from x 62, a view's 25 px) |
| Drawing Sheets panel, the pointer on a row's arrow column (live2 hm1222-drwlooks) | nothing lights; only the part after the column does | lit from anywhere on the row; now only where the fill is drawn | (pixels, after the landing's replay) | ≠ → = (psui 12-22) |
| Drawing Sheets panel, a view under a sheet that isn't open clicked (live2 hm1222-drwlooks) | selected; its sheet's and its reference's rows tinted like the open sheet's, which keeps its own; the sheet stays closed | the click did nothing; now as live, Escape and a plain click elsewhere clear it | drawing-ui `a_view_under_a_closed_sheet_is_selected_by_a_click` | ≠ → = (psui 12-22) |
| Drawing Sheets panel, a reference row clicked, left or right (live drw-sheet-ref-change-config s2-s5; live2 hm1222-closedref) | filled #B0DCF4, 26 px from x 62, while its menu and Change configuration are open; Escape drops it; Escape on the menu leaves it filled. A left click fills it as well, no Reference manager; a view clicked on the sheet is selected beside it; a closed sheet's row above it is light #E9EEF2, and that sheet's views add up without a key, Delete taking them at once | hovered only, then nothing; a left click opened the Reference manager; a closed sheet's views replaced each other; now as live | drawing-ui feel `a_right_clicked_reference_row_stays_filled_until_escape`, `a_view_under_a_closed_sheet_is_selected_by_a_click` | ≠ → = (psui 12-22) |
| Drawing Insert view's chooser, Escape after Sort (live drw-chooser-sort s6-s19) | Sort's row in use highlighted; Escape closes the chooser, its panel stays; the next Escape ends Insert view | Escape did nothing with the keyboard in the search box, where it is from the start; now as live | drawing-ui `escape_after_the_choosers_sort_closes_it_then_the_tool` | ≠ → = (psui 12-22) |
| Drawing section view, Exclude from cut: a click where a pin's rim lies on its hole's (live drw-section-exclude-from-cut s13) | the pin, whose rim is nearer the viewer | the edge drawn first (the block); now the nearer one | drawing-ui `excluding_a_part_takes_the_upper_of_two_rims_on_one_another` | ≠ → = (psui 12-22) |
| A related row's line (same shots) | 1 px #90CEF1 under it, also when selected; the open sketch's own row while something of it is selected | on part, folder and assembly rows only; now feature rows, the open sketch's and Default geometry too | (pixels, after the landing's replay) | ≠ → = (psui 12-22) |
| Constraint glyph selection (live2 glyph-select 11-17) | one glyph at a time: a click (Shift too) on another replaces it, Delete takes only it; a glyph click drops selected curves, a curve click drops the glyph; Shift+click on the selected glyph or an empty click deselects | the same (were additive, kept with curves) | scene `constraint_glyphs_select_one_at_a_time_as_lives` | = (fixed) |
| Constraint glyph hover (live2 sktools-1118) | its 20 px tile turns yellow rgb(252, 218, 127), its line lit; lit to 14 px from the tile's centre (≈ 4 px past its edge), off at 15–16; a continuous slide holds it a little longer (16 px), a jump there misses it | the tile #FCDA7F, its line lit; a 4 px clear margin round the tile takes the hover (`GLYPH_MARGIN`): lit to 14 px, off at 15; once lit, 6 px (`GLYPH_HOLD_MARGIN`): a slide holds it to 16 | GPUI `a_hovered_lines_glyphs_wait_by_the_pointer` (13 lit, slid to 16 held, 17 off, jumped to 15 off) | = (fixed 11-18) |
| A point and a circle / ellipse made coincident | the point fixed (a model vertex, a Fix): the curve shifts the shortest way, radii kept; the point free: the point moves onto the curve (live2 11-17, REQUESTS (d)) | the same (`what_moves`: the curve's centre or the point is what the solve moves) | scene `a_circle_coincident_with_a_fixed_point_shifts_and_a_free_point_moves` | = (fixed 11-17) |
| Hover timing (no tool) | the highlight 65–157 ms after the pointer stops on live's page clock (live2 psui-q-1211: the 270–300 ms read here before was CDP polling, as Measure's); with the Dimension tool ≈ 30 ms: live's rule (live2 hover-time-1118: `alwaysPreHighlightOnMouseMove` only while a sketch creation tool is active) | the same: the Part Studio's pause, min(5 × average pick, 250 ms), no longer (`Viewport::pick_on_move` while a sketch tool is active) | sketch_hover_feel_tests::only_a_sketch_tool_picks_on_every_move, hover_matrix::a_sketch_with_no_tool_lights_a_hover_as_quick_as_the_part_studio | = (fixed 11-18; rechecked 12-11) |
| Nothing recoloured under the pointer mid-draw, but the snap's target | a line under the pointer with no snap onto it doesn't recolour; the snap's target lights: a point its disc, a line (its midpoint or a point on it) its band; the snap square lies in the sketch plane (a rhombus in iso) (live hover-matrix-1121 sk/inference-*) | the same (`highlighted_hover` mid-draw: the inference's entity; `snap_square` in plane units); was: nothing lit, a screen-aligned square (qa FEEL-SKETCH-INFERENCE-MARKER) | GPUI `a_sketch_line_under_the_pointer_mid_draw_is_not_recoloured`, `mid_draw_the_snapped_point_or_the_line_of_a_snapped_midpoint_lights`, hover matrix `the_line_a_snap_lands_on_is_lit_as_hovered` (the band with the blue line through it, live #c79a95; was an opaque #ecb78a / #ffc685 line drawn over it, qa FEEL-SKETCH-BAND-MIDDLE inf-on-line) | = (fixed 11-21) |
| Hovered point look | a 10–11 px translucent orange disc, centred | the same; whole on a slanted plane | offscreen `a_hovered_sketch_point_on_a_slanted_face_draws_its_whole_disc`, `a_sketch_point_is_drawn_as_lives_in_each_state` | = |
| Per-entity colour: a line | the line black, its free end blue; black once dimensioned; a construction line through the origin black, ends blue | a line by its own geometry (`line_motion_queries`) | sketch `a_line_with_a_free_length_is_defined_and_its_free_end_is_not`, `a_line_whose_end_moves_off_it_is_under_defined` | = |
| …an arc | centre and radius held: the arc black, its ends blue | by its own circle (`own_motions`) | sketch `an_arc_held_on_its_circle_is_defined_and_its_sliding_ends_are_not` | = |
| …a circle, a spline | radius free: blue, centre black; a spline blue while any point is free | the same | sketch `a_circle_is_defined_by_its_radius_and_a_spline_by_all_its_points` | = |
| Selection: click / Shift / Ctrl | a click adds, a click on a selected one removes; Shift the same; Ctrl+click opens the context menu | the same (Ctrl+click: `open_sketch_context_menu`) | GPUI `ctrl_click_in_a_sketch_opens_its_context_menu` | = |
| Clearing; double-click | a click on empty space clears, Escape doesn't; a double-click on a line selects then deselects (no chain) | the same (two toggles) | GPUI `sketch_escape_keeps_an_empty_click_clears_and_a_double_click_toggles_twice` | = |
| Box select | left → right: window, blue fill and border; right → left: crossing, yellow dashed; it adds | window / crossing (`#789ad1` / `#ffdc74` dashed) | scene `a_box_selects_on_the_screen`, `a_box_adds_to_the_selection` | = |
| Hover, the user's setup (iso, planes behind; real pointer + GPU pick) | each rectangle line lights on it and lets go 160 px off; ±6 px in, ±9 out; a corner 8 px out is its point; inside, the region; Top never; a circle lights on its rim and ±5 px, not 12 out, its centre the centre point (live2 hov10) | the same | GPU `sketch_hover::a_sketch_line_lights_over_the_planes_behind_it_and_lets_go`, `sketch_hover_reach_and_priority_as_live`, `a_sketch_circle_and_its_centre_light_over_the_planes` | = (11-17) |
| Midpoint, glyph and plane clicks (no tool, iso) | a line's midpoint lights the line; a glyph click selects its constraint, a second replaces it (Shift adds); a click on a plane selects the plane (live2 Part 2) | the same (`toggle_constraint_selection` after a clear, editor `model_press`) | GPU `sketch_box::midpoint_glyph_and_plane_clicks_in_a_sketch_as_live` | = (fixed 11-17) |
| Clicks with the real pointer (iso) | click adds, again removes, Shift the same, Ctrl+click the menu without toggling | the same | GPU `sketch_box::sketch_clicks_toggle_and_ctrl_opens_the_menu_as_live` | = |
| Box select in iso over the planes | a press on a plane draws the box; left → right round the rectangle: its 4 lines (no region, planes or points); right → left over its right part: the 3 lines it touches | the same | GPU `sketch_box::a_box_in_iso_over_the_planes_takes_lines_as_live` | = |
| A hovered line's glyph row (Show constraints off) | placed once ~40 px off the line by the spot where the hover started, stays while the pointer slides along it; after leaving, the line's orange goes and the glyphs 0.4–0.7 s later; onto a glyph keeps the row and the line lit (live2 feel-1417 + follow-up) | the same: `glyph_row_at`, GLYPH_LINGER 550 ms with a redraw when it ends (they stayed until the next move), lingering again off any of the row's glyphs; a selected glyph keeps its row place | GPU `sketch_glyph::a_hovered_lines_glyphs_wait_by_the_pointer`, `a_left_lines_glyphs_go_when_the_linger_ends` | = (fixed 11-17) |
| Dimension label: hover, click, double-click, drag | tan / selected orange / the value box; a press and drag moves it from 5 px, the text centred on the pointer, no snap, never selected (live2 Part 2, 2b, feel-1417) | the same (`DragState::Label`; once past 5 px it follows wherever the pointer goes: it froze back within 5 px) | GPU `sketch_label::a_dimension_label_hovers_tan_selects_on_a_click_and_opens_on_a_double_click`, `a_dimension_label_follows_the_pointer_without_a_selection` | = (fixed 11-17) |
| A sketch dimension's value beside curves, square on to the sketch (live2 12-23 DIM-VALUE-HIT-BOX, two takes alike) | it lights over 52 × 38 px round a 29 × 12 px "Ø12"; it lies on a 40 × 26 px plate: a curve seen past the plate within 6 px of the pointer wins, on the plate too (11 and 16 px above the text's middle, 22 beside, 18 below), one under the plate never does (8 above, 17 beside, 13 below) | was 27 px high and always won (hm1217-flow s222: the circle 4 px off not selected): now `dim_label_yields` | GPU `a_dimensions_value_gives_way_to_a_line_past_its_plate`, `a_jump_from_one_circles_rim_to_the_concentric_ones_picks_that_one` | = |
| A sketch dimension's edit box (live dimbox-1118, 11-18) | a small palette (▫▫▫ strip; ›, the 100 × 26 field, ±, ✓, ✗) at the label − (83, 18) for the field, its text all selected with the keyboard; a double-click opens it ~650–680 ms after the first click; a second single click 0.7 / 1.5 / 3 s later deselects the dimension (no box); a 20 px drag of the selected label moves it, no box, still selected; Esc closes it, "25" Enter applies | the same (the box at the label − (104, 30), the field 100 px; the OS double-click opens it; a click on a selected label toggles it off; a drag moves it without a toggle) | scene `a_selected_labels_second_click_deselects_and_its_drag_keeps_it`; GPU `sketch_label::a_dimension_label_hovers_tan_selects_on_a_click_and_opens_on_a_double_click` | = (live recheck 11-18 on green b5b664aaa: double-click opens, a 1.5 / 3 s second click deselects, a 20 px drag moves the label with no box); the value drawn selected (blue) with the window focused, as a feature dialog's field (green 3c4e4c9f3; unfocused on a bare Xvfb neither is lit) |
| Dimension tool | one line: aligned; two points: H / V / aligned by the pointer against their bounding box; two lines: the angle of the pointer's quadrant; a circle: Ø; the text centred on the pointer; the value box 100 × 26, ~33 px left of and 5 above the click | the hovered entity within reach | scene `two_points_dimension_as_live_by_where_the_pointer_is` (live2's 48 pointer positions) | = |

## Drawings (studios, from 2026-11-13)

Live: behaviours.md (lines cited) and live2's feel/drawing.json (D1–D6, F3, F4; written 11-13 03:22). Ours: px are screen px
(`tol_mm(px)` = px / zoom), mm are sheet mm.

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| View edge / inside hover reach (Select) | the whole view lights (tan frame ~8 px outside its geometry) from 14–16 px outside an edge, not 16–20; constant in sheet mm (D1) | 3.6 sheet mm round the view box (`VIEW_REACH_MM`, `view_under`) | GPUI feel `a_view_lights_and_is_taken_within_its_reach_in_sheet_mm` | = |
| Dimension line / extension line, centerline, centermark arm | 6 px, not 8 (D1; extension 4 / 6 at zoom B) | 7 px (`SELECT_LINE_REACH_PX`, `hit_reach`) | GPUI feel `a_dimensions_line_and_text_light_at_lives_reach` (dimension line) | = |
| Dimension / note text | 8 px outside the text box, not 10 (D1) | 9 px outside the box (`SELECT_TEXT_REACH_PX`, `text_box_distance`) | GPUI feel `a_dimensions_line_and_text_light_at_lives_reach` (dimension text) | = |
| Note leader | 8 px, not 10; lights the note (live2 batch 1, 11-18 16:15; 11-13 had 10 / 12) | 9 px for its stroke and nodes in Select's hover too (`SELECT_LEADER_REACH_PX`, `leader_reach`; was 11) | GPUI feel `a_note_leader_lights_its_note_within_8_px` | = (fixed 11-18) |
| Note leader dragged by its line (hm1224-drw-leaderdrag) | nothing moves and nothing is lit while held; the release selects the leader | the same (`a_leader_dragged_by_its_line_moves_nothing_and_is_selected`; was: the whole note moved) | = |
| Priority: annotation vs view | an extension line's foot on a view edge lights the dimension and a click selects it (3 of 3, live2 drw-feel-q (b)); a centerline over a view edge lights both and a click takes the view (D2); on the centerline 3 px inside the view, hover and click take the centerline (followUp (2)) | annotation first (−2.5 px bias); a centerline lit where it runs on a view edge gives way to the edge, which stands for the view (`centerline_on_edge`) | GPUI feel `a_centerline_on_a_view_edge_gives_way_to_the_view` | = |
| Hover, click and right-click on the corner a dimension measures, where two view edges end (its line starts a 1/16 in gap below) | all three take the dimension on the corner, to 6 px above it, 5 px left, 8 px right and along the line; the view's from 7 px above, 6 px left, 10 px right (live2 drawing/extoveredge) | the same reach, 7 px round the measured point and the line from it, for all three | `the_pointer_near_an_ordinates_corner_takes_the_ordinate_over_the_views_edges` | = |
| Snap reach (Dimension tool, Note leader) | 7 px, not 9, for vertices; a circle centre 9 px, not 11, on the diagonal and from inside the hole (live2 batch 1, 11-18 16:15; 11-13 had 7 / 9); 5 px along an edge; constant in px (D3) | 8 px (`SNAP_REACH_PX`), a centre 10 px (`CENTER_SNAP_REACH_PX`; was 8) | GPUI `a_views_vertex_snaps_within_8_px_on_screen` (7 snaps, 9 doesn't), feel `the_dimension_tool_snaps_to_a_circle_centre_within_9_px` | = (centre fixed 11-18) |
| Snap marker, dimension tools | a filled 10 px disc rgb(216,165,102) for every kind, none in Select, none for a midpoint (D3) | the same (`SnapMark::Disc`), also the Dimension tool's sticky centre dots (bm 4062) | GPUI feel `the_dimension_tool_snaps_to_a_vertex_within_its_reach_and_select_marks_none` | = |
| Snap marker, Note tool | a hollow square ~15 px rgb(255,130,63) round the vertex (bm 26796, C11 (a)) | the same (`SnapMark::Box`) | GPUI `feel::the_note_tool_frames_a_vertex_in_a_15_px_square` | = |
| Midpoints / quadrants | only after Shift+Q (D22) | the same | GPUI `feel::midpoints_snap_only_after_shift_q` | = |
| Two points in reach | the nearer, one marker (bm 4092) | the nearer (`snap_at_with`) | GPUI `feel::of_two_points_in_reach_the_nearer_snaps_under_one_marker` | = |
| Placement inference (note) | 7 px, not 9; pink dotted line, red ✕ (D4) | 8 px (`INFER_REACH_PX`), the same line and ✕ | GPUI feel `placing_a_note_lines_up_with_another_within_8_px` | = |
| Placement inference (dimension) | a pink dotted line to another dimension's line within ~±7 px, only a cue: no snap; no snap to the centre between the extension lines (live fc-1121 (1)) | the line within 8.5 px, the pointer kept (`infer_placement`; it snapped before); held on another dimension's + mark within reach (live2 rad-note) | GPUI feel `placing_a_dimension_shows_the_alignment_line_without_snapping` | = |
| Box select look | left → right: light-blue fill, solid 1 px blue; right → left: pale-yellow fill, dashed yellow-orange (F3) | the same (`box_overlay`) | GPUI `feel::a_box_dragged_right_is_the_window_box_and_left_the_crossing_box` | = |
| Box select, annotations | a note half inside: right → left only; fully inside: both (F3) | the same (`select_in_box`) | GPUI `a_box_right_to_left_takes_what_it_crosses` | = |
| Esc with the pointer resting (live fc-1121 (6)) | a selected view under the pointer turns into the hovered one at once (tan frame, 4–20 ms); live's grips then left drawn after the pointer moves away are leftover paint, not copied | the same (`cancel` drops the selection, the hover stays) | GPUI feel `esc_on_a_selected_view_under_the_pointer_leaves_its_hover_frame` | = |
| Box select while dragged | nothing it would pick is lit until the release, window or crossing (drawing-feel-1118 F, fc-1121's own shots, hm1224-drw-box s23 to s77) | the same | GPUI `a_dragged_box_lights_nothing_before_the_release` | = |
| Note editor (live fc-1121 (3)) | the caret at the click (nearest character boundary); in the editor a double-click selects the whole text, a triple-click only moves the caret; Esc discards, a click outside commits | the caret at the click (`note_caret_at`: the line at the pitch, the column by the shaped line's nearest boundary); a double-click in the text selects all; Esc discards, a click away commits; a triple-click on a note opens it all selected (help H:note) | GPUI feel `a_double_clicked_note_puts_the_caret_at_the_click` | = |
| Box select, views | left → right: a view only with a whole model edge of it inside (part of an edge, or a box past its corner: nothing); right → left: when the box meets its frame (~7 px out); a dimension left → right with its whole text, an arrowhead or an attachment point inside (an extension line's foot alone: nothing), right → left when touched; a press within a view's reach drags it (live2 box-select-rule 11-16) | the same (`select_in_box`, `BOX_VIEW_FRAME_PX` 7) | GPUI `a_box_takes_a_view_by_a_whole_edge_or_by_crossing_its_frame`, `a_box_takes_a_dimension_by_its_text_an_arrowhead_or_an_attachment_point` | = |
| Box select with modifiers | none adds; Shift: nothing changes (F3) | adds; Shift does nothing | the same test | = |
| Hover and selection look (colours, live 2068, D1) | a hovered view: a tan rgb(204,178,146) frame 2 px + rim with a 7 px clear gap to its geometry, its edges as they are; selected: its geometry orange rgb(204,146,92) at 3 px, framed in that orange once the pointer leaves; a hovered dimension: tan lines and label box, orange ends and diamonds, blue attachment dots; a selected one: orange, its ±0.1 launcher after 0.8 s (live2 drw-centermark: d-sel-view's "handle" is the hole's centre mark) | the same (`view_frames`, `push_annotation_hover`; was also a second orange frame 1 mm out from `push_aux_states`), side by side with live2's crops | GPUI feel `a_hovered_view_is_framed_in_tan_and_a_click_turns_its_edges_orange` | = |
| Centre mark hover and selection (live2 drw-centermark) | hovered (its circle, centre or an arm): the hole circle light blue rgb(144,206,241) at 3 px, the arms solid tan, 10 px orange grips at the arm ends and an 11 px blue centre dot, the view not framed; selected: the same with orange arms; its view selected: the grips and dot over black arms, the circle the view's orange; the view hovered alone: none. A click on the circle takes the mark, a press on it drags the view | the same (`centermark_of_edge`, `hole_press_view`, `centermark_looks`; automatic marks got grips; was: the circle lit the view, no grips) | GPUI feel `a_holes_centre_mark_lights_from_its_circle_and_a_press_there_drags_the_view` | = |
| Centre mark grip drags (live2 drw-centermark t1–t6, follow-up) | from hover (no selection needed): a grip outward lengthens all four arms, following the pointer; an automatic mark never gets shorter than its default (pulled short: a red ⊘, nothing changes; a lengthened one comes back), keeps its length on reload and stays automatic (Drawing properties untouched); a Single mark shortens below the default too, even inside its hole (no snap to its own circle); sideways, the centre, the arm inside the circle: nothing | the same (`auto_centermark_grip_at`, `Drag::AutoCentermarkArm`, `DrawingView::centermark_extensions`; `centermark_grip_at` from hover; op `drawing_centermark_resize`); was: automatic marks didn't drag, Single only once selected | GPUI feel `a_centre_marks_grips_drag_from_hover_and_an_automatic_one_never_gets_shorter`, `a_single_centre_marks_grip_shortens_it_from_hover`; e2e `centermark_arms_resize_as_their_grips_drag` | = |
| Edge hover in a tool (Dimension, centerlines, centermark…) | the edge alone pre-highlights orange rgb(204,146,92) (behaviours "drawing Dimension tool"; a circle and a centermark's arms too, drw/dact-aa-d3) | the same (`tool_picks_edges`: the hover colour is the orange in those tools) | GPUI feel `the_dimension_tool_lights_a_hovered_edge_alone_in_orange` | = (fixed 11-17: was tan) |
| Highlighted line width | hovered and selected lines, frames: 2 px solid with an antialiased pixel each side, whatever the line's own width (dh0 dimension line, dsel3 selected dimension, d-sel-view edges and frame) | 3 px (`LIT_LINE_PX`, `Style::lit_line_px`; was the 3D band ~4.5 px for flagged lines and 1.5 px for a hovered annotation's) | the same test (the style) | = (fixed 11-17) |
| Click, Ctrl + click, Shift + click | all toggle the item: add if unselected, remove if selected (D6) | toggle (`select_click`) | GPUI feel `click_ctrl_click_and_shift_click_toggle` | = |
| Click vs drag | a view or a dimension moves from 5 px (4 is a click), a note from 8 (6 is a click); no hold needed (D5) | 4 px past the press for views and dimensions, 7 for notes (`drag_threshold_px`) | GPUI feel `a_view_moves_from_5_px_and_4_px_is_a_click`, `a_dimension_moves_from_5_px_and_4_px_is_a_click`, `a_note_moves_from_8_px_and_6_px_is_a_click` | = |
| Box on empty sheet | shows past 7 px from the press: none at 3–7 px along an axis or (4, 4) px, a box at 8 px and at (5, 5) px; D5's "none at ≤ 8" was a late repaint (live2 drw-feel-q (a)) | past 7 px (`BOX_START_PX`) | GPUI `a_box_on_the_empty_sheet_starts_past_7_px` | = |
| Dragging a view | a view aligned with its parent follows the parent's move only across its axis (Front dragged (+40, −20): Top +40 in x, Right −20 in y); a projected view dragged across its axis takes its parent along (Right 40 px down: Front down too, Top stays) (followUp (3)) | the same (`dragged_view_positions`; was: the whole family moved, a projected view locked to its axis) | drawing `a_dragged_view_takes_its_aligned_family_as_live`; e2e `drawing_view_move_takes_the_aligned_views_along` | = (fixed 11-16) |
| Dragging a view, held; with views selected (hm1224-drw-viewdrag two takes, -viewdrag2) | the dragged view and every selected one move with the pointer, in the selected look with their frames, the dragged one selected or not; the views in line stay until the release; Escape cancels; nothing selected before: nothing after, else the selection stays; Undo puts all back in one step and unselects the views it moves | the same (`a_dragged_view_moves_alone_until_release_and_esc_puts_it_back`) | = |
| Dragging a view near another's alignment | no snap at 16 down to 1 px, Shift or not (F4) | none (built 11-13, removed on live2's answer) | GPUI feel `a_dragged_view_lands_where_released_with_no_alignment_snap` | = |
| Sheet fit on open and Zoom to fit | the same fit both ways: ANSI A / B and ISO A3 paper 927.5 / 928 / 923 px of a 973 px canvas (1919 × 992 window), centred 14.75 px low; ISO A4 fits its frame (live2 sheet-fit: A3-start, B-start, the 11-15 fits) | the same (`camera_ops::drawing_fit_sheet`: 926 px, 14.75 px low); a smaller window fits smaller (the 3.45 px/mm seen 11-17 was a 1440 × 900 window) | `camera_ops::a_sheet_fits_as_live`, `an_a4_sheet_fits_its_frame`; GPUI feel `a_drawing_opens_fitted_and_zoom_to_fit_puts_it_back` | = (within 3 px) |
| Window resize (live2 drw-window-resize) | a sheet at its Zoom to fit is fitted again on every resize; zoomed or panned it keeps its width across the canvas (the canvas 1879 → 1400 px: the sheet 1300 → 969 px) and its place along it; resizing back restores it exactly | the same (`resize_canvas`; was: the zoom kept either way) | GPUI feel `a_resized_window_refits_a_fitted_sheet_and_scales_a_zoomed_one_with_its_width` | = (y not captured: ours keeps the centre) |
| Double-click | the OS's (live2's Linux: 400 ms, 2 px); a dimension's palette only within ~200 ms and 3 px (live2 11-13) | the OS's (GPUI's Linux constant: 400 ms, 5 px); a dimension's palette within 200 ms and 3 px (`quick_double_click`) | `a_dimensions_palette_needs_a_quick_close_double_click` | = (Linux distance 5 vs 2 px: GPUI's constant) |

## Documents page and tabs (studios, from 2026-11-13)

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| Documents list: click / Ctrl / Shift | click one row; Ctrl toggles; Shift **adds** anchor..row; the anchor is the last plain or Ctrl click (feel/documents.json `multiSelect`, three sequences) | the same (`click_rows`) | `rows_select_alone_with_ctrl_toggles_and_with_shift_ranges_from_the_anchor` (live2's sequences) | = |
| Ctrl+A / Esc / click on empty list | all rows (the panel shows no details) / keeps / clears | the same (`select_all_rows`, `doc-list` click) | GPUI `feel_tests::ctrl_a_takes_every_row_esc_keeps_them_and_a_click_on_the_empty_list_clears` | = |
| Right panel for N | "⌄ N selections", the rows with ✕, Trash, Deselect all, "⌄ Labels" (docs-f1-shift-range) | the same (`render_selection_panel`) | GPUI `feel_tests::several_selected_rows_get_their_own_menu_and_panel` | = |
| Menu for N | Details, Labels…, Move selected (N) to…, Send to trash | the same (`selection_menu`) | GPUI `feel_tests::several_selected_rows_get_their_own_menu_and_panel` | = |
| Move to… for N | the folder tree, "N items will be moved." + Show details, New folder / Move here / Cancel (docs-move-dialog) | the same browser (Home, Back, the place, New folder, Sort), the count bar and details; Move here off where the rows already are; a new folder's Enter makes and opens it | app check 11-13 (3 moved into a new folder) | = |
| Send to trash for N | "N selections will be sent to the trash."; toast "N items have been sent … Restore" | the same, Restore brings all back | `feel_tests::send_to_trash_words_count_the_rows` | = |
| Row drag start | 5 px (4 is a click) | 4 px threshold (`DOCS_DRAG_PX`, gpui `drag_threshold`) | GPUI `feel_tests::a_row_drags_from_5_px_under_a_pill_up_and_left_of_the_pointer` | = |
| Drag ghost | light-blue pill rgb(178,221,246), 48 px, 10 px left / 8 px above the pointer, ✥ over a target, ⊘ elsewhere, bold name or "N items"; source rows faded | the same (`DocsDrag`) | GPUI `feel_tests::a_row_drags_from_5_px_under_a_pill_up_and_left_of_the_pointer` | = |
| Drop targets | folder tiles (2 px rgb(22,81,176) border, rgb(232,238,247) fill; toast "Selected items moved."), left panel Trash (Send to trash dialog); not: document rows, "Owned by me" crumb or nav; no dwell-open | the same; folder rows too (list view) | `rows_dropped_on_a_folder_move_into_it`; app check 11-13 (4 moved) | = |
| Row hover / selected | #def1fb / #b2ddf6 (bm 20) | the same | `feel_tests::rows_light_and_select_in_lives_blues` | = |
| Tab drag: ghost, gap | 100 px ghost, a tab-wide gap, no line (bm 6562) | the same | GPUI `a_tab_drags_from_6_px_leaving_a_gap_its_width_and_a_100_px_ghost` | = |
| Tab drag start | 6 px (5 is a click), the tab lifts and leaves a grey slot (feel/documents.json `tabBar.dragStartPx`) | 6 px (`TAB_DRAG_PX`, gpui `drag_threshold`) | GPUI `a_tab_drags_from_6_px_leaving_a_gap_its_width_and_a_100_px_ghost` | = |
| Tab dropped on a folder | where it's released decides, not a dwell: the folder tab's middle 20–80 % puts it in (lit), near its ends it reorders (live2 11-13) | the same (`drops_into_folder`, `TabGap.into`) | `a_tab_goes_into_a_folder_released_over_its_middle` | = |
| Tab bar auto-scroll while dragging | from 45 px of an end (not 60), faster nearer it: 13–24 / 51–59 / 66–75 / 94–119 / 108–119 px/s at 45 / 30 / 20 / 10 / 3 px; the tab lands where the pointer is in the scrolled bar (`tabBar.autoScroll`, `dropWhileAutoScrolled`) | the two ends' mean, interpolated (`TAB_AUTOSCROLL`), whatever the frame rate; the pointer's place re-sent each tick so the gap follows the tabs scrolling under it | `a_tab_dragged_to_an_end_of_the_strip_scrolls_it`; app check 11-13 07:02 (held 10 px from the end 2 s: ~250 px, landed under the pointer) | = |
| Tab manager drag and drop | 6 px start; the pressed row selected; a dark-blue pill (white bold name or "N items") below-right of the pointer; between rows a ~2 px dark-blue line with a ring at its left end; a folder row's thirds: above / into (light-blue fill, 1 px dark-blue frame, » at its left) / below; out of a folder to the root; no dwell opens a folder; Esc cancels (`tabManager`) | the same (`TmDrag`, `tm_zone`, `tm_drop_line`; folder rows now laid out as tab rows, 54 px, "Folder" under the name); not undoable (tab operations) | `a_folder_row_takes_drops_in_its_middle_third`, `rows_dropped_beside_a_folder_land_before_or_after_it`, `rows_dropped_on_a_folder_go_into_it`, `rows_dropped_on_a_tab_row_land_before_or_after_it`; app check 11-13 07:02 (ghost, line, Esc) | = |
| Click on a document's name / double-click on a tab | a single click on the name opens the document; a double-click on a tab does nothing (live2 11-13) | the same (`doc-name` click; the tab bar ignores a second click) | GPUI `feel_tests::a_click_on_a_documents_name_opens_it`, `a_double_click_on_a_tab_only_activates_it` | = |
| Ctrl / Shift + click a tab | opens it in a new window (rq 2403) | the same | GPUI `ctrl_or_shift_click_on_a_tab_opens_it_in_a_new_window` | = |

## Variable Studio, Versions panel, Feature Studio editor (studios, from 2026-11-13)

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| VS grid keys | click selects a cell; Enter / typing edits; Backspace clears; arrows move, ↑/↓ wrap; editing: Enter commits and moves down, Tab right (studios.json `variableStudioGrid`; re-taken by live2 11-18 batch 4: unchanged, a commit on the last row keeps it) | the same (`grid_key`, `grid_tab_action`, the `VariableGrid` key context) | `arrows_move_a_cell_and_wrap_up_and_down`, `tab_walks_the_rows_and_the_add_row`; ui-parity vs-grid-keys (live take asked) | = |
| VS row drag | a round blue badge of the first letter, a blue drop line with a dot; one undo step | the same (`VsRowDrag`, `row_drop`) | ui-parity vs-row-drag (live take: recorded 11-14, REQUESTS 3006); e2e `variable_studio_table` (`by` > 1) | = |
| VS column resize | grab 3–6 px inside a header's right edge; min 40 px | the same | ui-parity vs-column-resize | = |
| Versions rows | 50 px; hover #def1fb; selected #b2ddf6; a version row tooltips "Open version V1"; a single click on its name or date opens it (a double click too); the graph column clicks nothing; "Show changes…" lists the changes without opening the row; Main goes back to the workspace (`versionsPanel`) | the same (`graph_column`) | GPUI feel `version_rows_open_on_a_click_of_their_name_and_the_graph_column_opens_nothing`; ui-parity ver-* | = |
| Compare from a version row's menu | enters compare mode at once, no dialog: the workspace the base (blue row), the version the target (pink) (`versionsPanel.compare`) | the same (`compare_with_current`) | GPUI feel `compare_from_a_version_rows_menu_starts_at_once_against_the_workspace`; ui-parity ver-compare-* | = |
| Compare: the graphics | a face under the pointer lights nothing; a click selects that face (gold) and its feature's row in the panel, whose parameters show beside "Feature does not exist in target." for a feature only in the base; a second click deselects both; no Measure readout (live fc-1120 (10), ver-compare-hover-part 4-5) | the same (11-21; was: the hovered face lit, no row selected, the missing side empty) | `compare_lights_nothing_hovered_and_a_click_selects_the_face_and_its_feature_row`, `a_feature_only_in_the_base_reads_does_not_exist_in_target_beside_its_parameters`; ui-parity ver-compare-hover-part | = |
| Release candidate › Add to Release… | the Part Studio's row opens expanded with its parts; a click on a part's row picks it (blue), again puts it back (live2 rel-flow-two-parts) | the same (`AddItemsDialog`) | GPUI `add_items_opens_with_the_parts_listed_and_a_row_click_picks_one`; ui-parity rel-flow-two-parts | = |
| FS editor line keys | Ctrl+/, Ctrl+D, Ctrl+Shift+D, Alt+↑/↓, Alt+Shift+↑/↓ (Mac: Cmd, Cmd+Option) (fs0.json) | the same (`fs_lines`) | `ace_line_keys_comment_move_duplicate_and_remove` and unit tests | = |
| FS editor navigation keys | Ctrl+K / Ctrl+Shift+K (Mac Cmd+G), Ctrl+\\, Alt+E / Alt+Shift+E (Mac F4) | the same | `find_next_and_previous_wrap`, `ctrl_backslash_jumps_to_the_matching_bracket`, the keystroke test | = |
| FS autocomplete | keywords and snippets at the top level, std inside a function; opens ~230 ms after a letter (live fsvs-feel-1118; 250–500 ms on 11-13) | the same lists; opens 230 ms after the key (49cfe99b) | fs_complete tests, feature_studio_ui_tests `the_completion_list_shows_230_ms_after_the_key` | = |

## Assembly (studios, from 2026-11-13)

Live: live/feel/mates.json, asm-views.json, fields.json `assemblyInstanceList`, 3d.json `assembly` (live and live2,
11-13). The UI is studios'; asm keeps the mate solver and landed the ring snap, the ▶ preview, Insert's Esc / ✓ and the
drag thresholds (their commits below). Menus leave out "Add comment" (comments are cloud). Counts are matched / total
per matrix (17:18 UTC): **mates 26 / 28, views 14 / 15, instance list 21 / 22, 3D 10 / 10**.

### Mate dialog, mate list, Insert (mates.json): 27 / 28

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| M | a new mate dialog, type Fastened, focus in Mate connectors | the same (`FastenMate`, `start_mate`) | ui-parity asm-m-fastened-escape | = |
| A / Q | flip primary axis / reorient secondary 90° | the same (`flip`, `reorient`) | ui-parity asm-revolute-pin-hole-flip | = |
| A / Q: what moves (live2 mate-keys-1118, Revolute on pin-block) | only the free instance (the first chip's); Q turns it −90° about the mate's Z round the connectors' origin (twice: 180°); A turns it 180° about the connector's Y there (the pin's z −5 → +25 mm about the z = 10 connector); the first A right after opening an edit did nothing (one run) | the same: only the free instance moves; Q a quarter turn about the connectors' Z, −90° on pin-block (d9fce0c0); A in a fresh edit 180° about the connector's Y (the flip and half a turn of the held free angle, assembly_behaviors `flip_or_reorient`) | q_in_an_edited_revolute_turns_the_free_part_a_quarter, a_in_an_edited_revolute_turns_the_free_part_over_about_y, an_edited_revolutes_q_and_a_turn_the_free_part_as_live | = |
| I / J / H / K | Insert / hide-show mates / Show mates mode / hide-show connectors | the same (actions.rs) | ui-parity asm-h-key-show-mates-mode, asm-j-shows-mates, asm-i-key-insert-escape | = |
| Ctrl+M / Shift+S | Mate connector / Snap mode | the same | `the_shortcut_map_matches_lives` (the keys), GPU feel `the_assembly_keys_act_as_live` (Shift+S) | = |
| Dialog on open | 220 px at the graphics' top left, "Fastened 1", the row in the list at once, red | the same (`assembly_mate_dialog`) | ui-parity asm-m-fastened-escape | = |
| Fields | type ▾; Mate connectors with Reorder items; chips "… (Click to edit)" ×; Offset; Simulation connection; Flip / Reorient / ▶ / Solve | the same (Simulation connection left out: simulation); ⇅ swaps the chips, × empties one and keeps its box active | `a_filled_mates_fields_and_its_chips_act_as_live` | = |
| Type order | Slider, Cylindrical, Revolute, Pin slot, Planar, Ball, Fastened, Parallel | the same (`MATE_TYPE_ORDER`) | `the_type_select_lists_lives_order` | = |
| Which part moves | the first pick's part moves onto the second; a fixed part never | the same (`new_mate_stays`) | `a_mate_gets_its_heads_up_check_after_the_second_pick` | = |
| After the second pick | the part jumps to its mated place, no animation | the same | GPUI `a_new_mates_preview_moves_the_first_pick_alone_and_its_group_after_the_check` (the jump; no animation: no test) | = |
| Mate axes | X/Y/Z 50 px at the connector (screen size) | the same (`ScreenTriads`, camera geometry) | `mate_axes_stay_50_px_at_any_zoom` | = |
| Floating toolbar | grip, type, flip, reorient, Solve, ✓, ✗ | the same (`render_mate_hud`) | ui-parity asm-fastened-two-faces | = |
| Toolbar's place | top left ~12 px right of and 14 px below the second pick (live2 18:20) | the same (`render_mate_hud`) | `the_mate_toolbar_stands_by_the_second_pick_and_its_grip_moves_it` (near the graphics' left edge too: was pushed right there, clamped in window coordinates; fixed 11-21) | = |
| Toolbar's grip (live2 place-1118) | a press-drag on the top grip moves the toolbar with the pointer; it stays where released; Esc ×2 still cancels the mate | the same (green 548d795fb, pin-block: dragged (−300, +400), stayed, Esc ×2 cancelled) | `the_mate_toolbar_stands_by_the_second_pick_and_its_grip_moves_it` (it trailed the pointer by the move that started the drag; fixed 11-21) | = |
| Type switch | connectors, Offset, flip and reorient kept; the name follows the type; offset fields follow it | the same (`set_type`, `offset_axes`) | GPUI `a_new_mates_type_switch_takes_that_types_next_name` (offsets: no test) | = |
| Connector chip | Click to edit: the Mate connector sub-dialog beside (Realign adds the axis fields) | the same (1 px right of the dialog, tops level; implicit) | `a_filled_mates_fields_and_its_chips_act_as_live` | = |
| ▶ preview | 90 frames out and back from the mate's zero (a turn, ¼ of the view's width) | the same (asm 43736c55, e9941770) | asm's tests | = |
| Mate row hover | both parts outlined, the marker, a flyout with the name and parameters | the same (`list_hover_mate`, `mate_tooltip`) | GPU `a_hovered_mate_row_lights_both_parts_and_its_glyph`, `a_mate_rows_flyout_shows_the_type_alone_until_a_parameter_is_set` | = |
| Mate connector row hover | a flyout as a mate's: its name (or "… has error: …"), then "On entity" / "Between entities", Realign, Move (hm1224-asm-ctrlbox2 s43, two takes) | was: only a failing connector's row had it; now every one | = (`a_connectors_row_shows_its_flyout`) |
| Mate menu | Rename … Delete | the same | `two_selected_mates_have_lives_menu`, ui-parity | = |
| Animate… | … Playback type Reciprocate ▾ and an icon button "Reverse playback" (live2 18:30) | the same (menu Single, Reciprocate, Loop; the icon turns the playback round and back) | `the_animate_dialog_reads_reciprocate_and_its_icon_reverses_the_playback` | = |
| Named positions, empty | the how-to text and its help link, Add named position | the same (17:18); Add makes Named position 1 and the text goes | `an_empty_named_positions_panel_says_what_they_are_and_adds_the_first` | = |
| Insert dialog | tabs, Part Studios / Assemblies, search, "Undo to remove instances", "Inserted: N" | the same | ui-parity asm-insert-* | = |
| Insert preview | the instance follows the pointer, solid orange; a click drops it | the same | `an_inserted_instance_follows_the_pointer_and_a_click_drops_it` | = |
| Insert preview's hidden edges | outlined orange through other parts; nothing lit under the pointer | the same (`xray_tops`, hidden-only #ffc04c edges, `Instance::see_through_self`: not through the preview itself) | render `see_through_self_lines_skip_their_own_mesh` | = (fixed) |
| Insert Esc, pending | drops only the instance on the pointer, keeps the dialog | the same (asm e9941770) | asm-insert-esc-pending (live take: REQUESTS 2985, answered) | = |
| Insert Esc, none pending | closes and removes the session's instances | the same (`cancel_insert`) | GPUI `cancelling_an_insertion_offers_restore`, `closing_the_insert_dialog_after_esc_leaves_no_redo` | = |
| Insert ✓ | keeps all, the pending one at identity; one undo step | the same (asm e9941770) | asm-insert-ok-pending (live take: REQUESTS 2985, answered) | = |
| Ring snap | 5° / 1° / 0.1° by the arc at the pointer's radius ≤ 50 px, within 0.4 × (1 + level/3) of a step | the same (asm 641ab465, `ring_snap`) | asm's tests | = |
| Snap mode ghost | the source part at 0.3 opacity | the same (17:18) | `a_snap_mode_drag_draws_its_part_as_a_03_ghost` | = |
| Snap mode lines | none: no dashed line or 8 px box in 3 snap-mode drags over 23 pointer stops (live2 snapmode-1118); the client's INFERENCE_SNAP_* constants aren't drawn there | none | `a_snap_mode_drag_draws_no_line_or_box_to_its_target` | = |
| Snap mode drag (live2 snapmode-1118) | a press-drag on the hovered face's connector: a translucent ghost carries it, the connector follows the pointer and jumps onto a target dot (a corner, an edge midpoint, a face centre) when the pointer is within 50–72 px of it depending on the face under the pointer and the direction (not a square: live2 snap-diag-1118, which corrects the earlier "57 px in x and in y"); release: connector on connector, frames aligned (not flipped), then an uncommitted "Fastened 1" mate dialog with both chips and the HUD; Esc closes it with no mate and the part stays snapped | the same: press-drag, the connector jumps onto a dot of the face under the pointer within 51 px in x and in y (c7d388e8, live2 snap-diag-1118; qa on green: 49 px straight up, 71 px at 45°, live 50–51 / 72), over empty space the part follows the pointer (live hm0101-asm-snapfree), off a target again with the turn and the depth it snapped with (hm0101-asm-snapoff); release on a target aligns the frames and opens the uncommitted Fastened dialog (Esc: no mate, the part stays; Ctrl+Z in it does nothing) (assembly_panels `snap_target` / `finish_snap_drag`) | a_snap_drags_reach_is_51_px_in_x_and_y, a_snap_mode_drag_lands_aligned_and_opens_an_uncommitted_fastened | = |

### Exploded, section and named views (asm-views.json): 15 / 15

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| Exploded views panel | 3rd of the strip; empty: Add exploded view, illustration, how-to, help link | the same (Simulation left out: cloud) | ui-parity asm-explode-panel, asm-explode-add-view | = |
| Add exploded view | "Explode 1" in edit mode: yellow "Editing Explode 1 / Done", toolbar only undo/redo, the blue how-to, the rollback bar | the same | GPUI `an_exploded_views_done_puts_the_parts_back` (editing, the banner) | = |
| Selecting an instance | orange outline through other parts (in explode edit mode too, live2 11-14), a triad (3 arrows, 3 rings, centre) | the same (render `Instance::outline_through`: the silhouette's outline outside its own image, no depth test) | render `an_outline_through_shows_past_the_part_in_front` | = (fixed) |
| Arrow drag | moves live, no value box; on release the Explode step dialog; only that arrow stays | the same | GPUI `a_short_explode_arrow_drag_makes_a_0_mm_step` (the dialog on release) | = |
| Ring drag | a Rotation step, 5° steps, Specify axis | the same (`ring_snap`, 17:18; was 1°) | `explode_drag_values_round` | = |
| ✓ / Esc on the step | keeps / removes the step | the same | GPUI `esc_on_a_new_explode_step_removes_it_and_ends_the_editing` | = |
| Done | back to mated positions, toolbar back | the same | GPUI `an_exploded_views_done_puts_the_parts_back` (the toolbar: no test) | = |
| Row click | selects (blue), tooltip with its name, no explode | the same (17:18: the tooltip) | GPUI `an_exploded_views_row_click_only_selects_and_a_hovered_step_lights_its_parts` (the tooltip: no test) | = |
| Row menus | collapsed: Activate, Rename, Reset starting position, Duplicate, Delete; active: Collapse, Rename, Show / Hide all explode lines, Delete | the same | ui-parity asm-explode-row-menu, -row-menu-editing | = |
| Activate | the exploded state, editing again; a hovered step row outlines its instances | the same (17:18: the outline, `step_hover`) | GPUI `activating_an_exploded_view_jumps_to_it_and_to_fit`, `an_exploded_views_row_click_only_selects_and_a_hovered_step_lights_its_parts` | = |
| Camera menu | Isometric … Section view… | the same (camera_menu.rs) | `the_camera_menu_lists_lives_assembly_rows` | = |
| Section view… | opens empty with the blue hint "Select a plane, planar face, cylinder, cone, or mate connector." (live2 18:20); Exclude / Include; Items to exclude | the same (the Part Studio's hint) | GPUI `a_section_view_opens_empty_takes_a_face_and_esc_cancels_it` | = |
| Section: a face click | adds a plane through the face (live2 18:20) | the same (`section_pick`) | GPUI `a_section_view_opens_empty_takes_a_face_and_esc_cancels_it` | = |
| Section Esc | cancels | the same | GPUI `a_section_view_opens_empty_takes_a_face_and_esc_cancels_it` | = |
| Named views | New view name + "+", No views created, Select a view + ⊗ | the same (named_views_dialog.rs) | GPUI `a_named_view_is_no_undo_step` (Add, ⊗; the empty text: no test) | = |

### Instance list (fields.json): 22 / 22

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| Hovered row | light blue, an eye at the right end | the same | GPUI `a_hovered_instance_row_lights_its_instance_after_lives_delay` | = |
| Row tooltip | every instance row's name area tips its name, cut off or not; an icon column its icon's own tip ("Part is fixed", a lock's named position) or none (live2 asm-feel2 (a) 11-17, which retracts 11-14's "a row whose name fits has none": probed over the icon columns) | the same, at 80 ms (`ROW_TIP_DELAY`); the next row's at once | every_instance_row_tooltips_its_name | = |
| 3D highlight on hover | an instance row ~190 ms after the pointer arrives, a mate row ~240 ms; both clear ~200 ms after it leaves; in a sweep a row passed over never lights, the last one entered lights at its time though the pointer has gone on (live psui/asm-row-hover-delay-1201, preselection sampled every 10 ms; the Part Studio list ~100 ms in the same session; the 0.85 s of live2 18:20 (6) was its screencast) | the same (`list_row_hover`; was at once) | GPUI `a_hovered_instance_row_lights_its_instance_after_lives_delay`, `a_hovered_mate_row_lights_both_parts_and_its_glyph` | = (fixed psui 8be5ec21) |
| Plain click | toggles the row | the same (`list_click`) | ui-parity asm-select-mate-row | = |
| Ctrl+click | opens the context menu (live2 18:20; behaviours "skb (10-24)" (3)) | the same | GPUI `ctrl_click_opens_a_rows_menu_and_a_right_click_adds_its_row` | = |
| Shift+click | the range from the last clicked row, added; after a deselecting click from the top row | the same (17:18: the top row) | GPUI `shift_click_adds_the_rows_from_the_last_clicked_one` | = |
| Esc / empty graphics | Esc keeps the selection; an empty graphics click clears | the same | GPU feel `esc_keeps_the_selection_and_an_empty_graphics_click_clears_it` | = |
| Double-click an instance | its Part Studio, the part selected, "<assembly> displayed" bar | the same (17:18, `show_in_context`) | GPUI `a_double_click_on_an_instance_row_shows_its_part_studio_with_the_assembly` | = |
| Rename | none for instances; Instance properties… (Reference designator) | the same | ui-parity asm-menu-instance-properties | = |
| One instance's menu | Properties… … Delete | the same | `the_instance_and_top_row_menus_are_lives` | = |
| Two instances' menu | … Dynamic suppression ▸, Check interference… \| Show / Hide mates, Replace instances…, … Clear selection, Delete | the same (17:18) | `two_selected_instances_have_lives_list_menu` | = |
| Mate menu / folder menu | Rename … Delete; Rename … Unpack folder | the same | ui-parity asm-menu-* | = |
| Mixed selection menu | instances, the Origin and a mate: Hide … Clear selection (no Suppress, Fix, Copy, Export…, Delete) | the same | `instances_with_a_mate_selected_have_lives_reduced_menu` | = |
| Right-click an unselected row | acts on both rows (live2 18:20; behaviours "audit 1943" (2)) | joins the selection | GPUI `ctrl_click_opens_a_rows_menu_and_a_right_click_adds_its_row` | = |
| Add selection to folder… | a floating "Folder name" panel; the folder row only after Enter (live2 18:20) | the same | ui-parity asm-menu-add-selection-to-folder | = |
| Folders | collapsed; double-click does nothing; one Ctrl+Z | the same | ui-parity asm-menu-unpack-folder | = |
| Row drag look | a blue pill with the name; a blue line with a ring at its left end | the same (17:30, `InstanceDrag`, `list_drop_line`, as the Tab manager's) | GPUI `a_dragged_instance_row_drops_between_rows_in_one_undo_step` | = |
| Row drop | reorders, one undo step | the same ("Reorder instances") | GPUI `a_dragged_instance_row_drops_between_rows_in_one_undo_step` | = |
| Hidden mate | grey name and icon | the same | `hidden_mate_rows_are_grey` | = |
| Suppressed mate | grey italic struck through; "Fastened 1 (Suppressed)" | the same (17:18: the tooltip) | `a_suppressed_mate_row_is_grey_and_its_tooltip_says_suppressed`, `suppressed_rows_are_italic_and_struck_through` | = |
| Failed mate's colour | rgb(170,37,45); hidden, rgb(196,139,148) (live2 errors-1118 tips) | the same (17:18; was #bd3039; hidden faded red since 11-18, was the strong red) | `hidden_mate_rows_are_grey`, `a_hidden_mate_in_error_is_faded_red` | = |
| Failed mate's marks | red "!" on the icon, "Fastened 1 has error: …", red Mate features icon and root overlay, ⚠ on the fixed instances | the same | `a_failed_mate_between_fixed_parts_is_marked` (tooltip, ⚠; the icons' red not asserted) | = |

### 3D in an assembly (3d.json `assembly`): 11 / 11

| Item | Live | Ours (where) | Test | Status |
|---|---|---|---|---|
| Explicit connector's reach | 23 px across, 14 px up and down | the disc picks, in its plane (18 px + the pick square's 5) | `a_picked_glyphs_disc_takes_the_pointer_across_it` | = |
| Explicit connector's priority | over vertex, edge, face | the same (overlay first) | psui's 3D matrix | = |
| Mate glyph's reach (live2 asm-feel2 (b)) | the drawn glyph (~26 px across face-on) plus 6–7 px wins over the face behind it (Slider 1 on a slanted face: left 12, up / down 20, right ≥ 24 along its arrow); hovered: a ~32 px translucent white square behind it, its face outlined light orange; each type its own ~25 px icon (live2 mate-glyphs 11-17) | one drawing per type on an 18 px unit (`MateGlyphs`, `MATE_GLYPH_UNIT_PX`; ~27 px across), no triad at rest, picked by a 15 px disc + the 5 px pick square; the white square, the face outlined | GPUI `a_mate_glyph_wins_the_hover_within_its_reach_and_its_click_selects_the_mate` (19 px the glyph, 24 the face) | = |
| Mate glyph click (4) | selects the mate: row blue, its instances' rows grey, mated faces amber, a dashed line between the connectors | the same | the same test | = |
| Mate glyph while a new mate picks (hm0101-asm-mateunder) | the shown mate lights: both its parts outlined; the face straight under the symbol fills and is taken, also with an edge 2 px away; right click: that part's menu | the same (`mate_picked_through`, `face_through_glyph`); the dialog's own glyph takes no pick until both connectors are in | GPUI `a_shown_mates_glyph_lights_and_lets_a_new_mates_pick_through_to_the_face` | = |
| Part hover (3b, asm-feel2 (c)) | the face's boundary edges (every loop) #FFC685, the part's silhouette #FFC20E, the fill unchanged; inside a subassembly only that part (its face with a two-level path), a click takes that face and the collapsed sub's row goes grey | the same (`Highlights::hover_part`, `Scene::hover_outline_rgb`, `picked_inside`) | GPUI `a_part_inside_a_subassembly_hovers_and_is_taken_alone` | = |
| Instance row tooltip (asm-feel2 (a)) | every row's label shows the instance name, cut off or not, right of the list, fading in ~0.1–0.27 s; the next row's at once; the icon columns their own tips | the same (`with_row_tip`; warm switching for any delay up to the default, GPUI patch) | GPUI `every_instance_row_tooltips_its_name` | = |
| Graphics → list (2) | nothing lights in the list, no flyout | the same | `a_part_hovered_in_the_graphics_lights_nothing_in_the_list` | = |
| Box select (5) | left → right over half a part: nothing; round it: the instance; right → left over half: the whole instance; never faces | the same | GPUI `a_box_takes_whole_instances_as_live` | = |
| Explicit connector's look | a 36 px disc, 4 px ring, Z line 20 px, X/Y 12 px | the Part Studio's disc (`ConnectorGlyphs::picked`, screen size) | `connector_glyph_extent_counts_for_the_zoom_limits` | = |
| Implicit, over a face | the centroid wherever the pointer is; corner dots larger than midpoint dots | the same (17:18; Shift still picks among the points) | `a_faces_connector_takes_a_dot_within_a_48_px_square_else_its_centroid` | = |
| Implicit, over an edge | the midpoint, Z along the edge | the same (17:18) | `an_edges_connector_is_its_midpoint_with_z_along_it` | = |
| Vertex / edge over the face | takes over within 6 px, not at 8 | the pick square (psui's 3D matrix: 15 / 15) | psui `the_3d_pick_matrix_matches_live` | = |
| Free drag | moves in the screen plane by the full pointer delta | the same | GPUI `a_free_instances_drag_keeps_the_default_cursor_and_follows_the_pointer`, `a_dragged_free_instance_takes_the_whole_move_from_the_press` | = |
| Drag start | > 2 px and > 50 ms | the same (asm ccbc333f) | asm's tests | = |
| Drag feel on a software-GL host (live2 drag-1118, lead (c)) | two-blocks: first moved frame 1.7–2.0 s after the press, then a frame per input step (~0.3 s), the last 0.8–1.5 s after the last move, release settled 0.9–1.2 s; RB 18 (1177 occurrences): the drag is lost, the press answered 12.7 s later as a click (selection) | qa 21:5x, green 7302f8bd on vibex8 Xvfb (software GL, load 8-13), live2's method with ImageMagick grabs every ~0.15 s (no ffmpeg there; qa-scratch/af/dragq.py): two-blocks (free block, 3 runs): first moved frame 0.81-1.02 s, a frame every 0.32-0.45 s, the last 0.44-1.07 s after the last move, settled at the release; asm-xdev-subs (asm's RB 18-class save, 1 run): the press lights the part at 0.58 s, no frame during the drag, the part's move drawn 13.3 s after the press (3.9 s after the release), redraws at 21.9 / 29.9 s (live loses the drag; ours applies it late: the HEAVY-ASM-SOFTWARE-FRAME P0) | – | = (two-blocks); RB 18: ours applies the drag, live doesn't |
| Triad drag steps (live2 triad-step-1118; client constants 11-18) | an arrow: 10^(round(log10(the length of 100 px at the handle)) − 2), always rounded; a ring: 5° while 5° spans ≥ 50 px of arc, else 1° / 0.1°, snapping within 0.4·(1 + level/3) of a step; an explode arrow ~0.1 mm a step at a close zoom (120 px → 8.1 mm) | the same: arrow `arrow_snap_step_for`; ring `ring_snap` (the coarsest of 5° / 1° / 0.1° whose arc at the pointer's radius is ≤ 50 px, the bundle's getSnapAngle, behaviours 10-27 (1)); explode 0.1 mm (`explode_drag_round`) | assembly_view `arrow_drags_snap_to_a_step_that_follows_the_zoom`, `ring_drags_snap_to_a_step_that_follows_the_pointer_radius`, `explode_drag_values_round` | = (checked 11-18) |
| Short press | a click: the face selected, the triad there; its centre ball moves the triad | the same | `a_short_press_selects_the_face_and_the_triads_ball_moves_only_the_triad` | = |
| Triad ball snap (live triad-snap-1121) | dragged over a face the ball sits on its inference point nearest the pointer's spot in 3D, at any distance (seen from 95 px), the face's dots and a connector glyph shown, the arrows unturned; with the point under the pointer (~8 px ring) and over the background it follows the pointer; released unsnapped the triad stays at the pointer on the screen-parallel plane, released snapped on the point (live 11-21 01:40 follow-up: Move to origin (20, 0, 10) mm), its arrows as before | the same (11-21; was: any connector, the origin, a face's dot or vertex within 14 px, the triad turned to it and left there); an edge's own look not drawn (faces only) | `the_triads_ball_snaps_over_a_face_and_the_release_leaves_it_on_the_point` | = |
| Constrained drag | a Revolute part turns about its axis, axial position kept; the turn depends on the grab point (live2 11-14, 100 px right: 53.1° from the top face's centre, 42.0° / 44.5° 4 mm off-axis) | any mate but a Ball: held where the pointer's ray crosses the screen-parallel plane through the part's centre, turned to bring that point nearest the pointer on screen (live hinge-drag-anchor-1130: 18 drags within 1.4°; rev-drag-1127's pin within 0.3°; Cylindrical: hm1226-cylhold t1 t2, hm1226-drag16-asm-cyl80 t1 t2, drag16-asm-cylindrical within 0.8° and 0.03 mm; the surface hit missed by up to 116°) | `a_part_on_a_revolute_is_held_at_its_centres_depth_in_the_view_plane`, `a_part_on_a_cylindrical_mate_is_held_at_its_centres_depth_in_the_view_plane`, `a_cylindrical_drag_turns_to_its_reach_and_slides_the_rest` | = (psui 12-01, uncommitted) |

## Sketch snaps (matrix)

One row per target × inference × tool: live's reach and the constraints its click creates, ours, at a device pixel
ratio of 1 and 2. The rows are data in one table-driven test, part-studio-ui `snaps::the_sketch_snaps_matrix_matches_live`
(T1, ~13 s, no GPU: a model target is lit as the hover pick would light it); it prints matched / total, fails when a
matched row stops matching, and when a gap starts to (so this table moves with it). Live: live2's catalogue
(live/feel/sketch-snaps.json, behaviours "sketch snaps (catalogue)", 11-13 04:16), else live/feel/sketch.json and qsnap.

Live's model (from its client): a point (an end, a centre, a midpoint, the origin, a model vertex or edge midpoint) is a
15 px square round it; a curve (a sketch curve, a model edge) and an inference line (H / V, alignment, parallel,
perpendicular, a tangent line) a 15 px band. Priority: coincident points > midpoints and crossings > curves > lines;
a line crossing a curve near the pointer gives the crossing with both constraints. Waking (snapping onto) adds: a
point → H + V through it; a sketch line → parallel + perpendicular through the start; a model edge → perpendicular;
a circle → the two tangent lines from the start; a spline → nothing. Shift: no snapping. In-plane model entities only.

**Matched: 67 / 67** (11-17 16:47 UTC: the spline rows remeasured by live2 on a straight spline; 65 / 67 at 16:18: a woken model edge's no-parallel and end alignment rows, live2 wake-parallel; 63 / 65 at 11-16 04:23 UTC: three woken model edge rows (live sketch-gaps 1c), matched once model edges wake; 60 / 62 at 03:36 with three spline rows from live2's sketch-snaps reachZoomA / B, the through-point along matched, across and the curve gaps; 59 / 59 at 01:57 with sketch-gaps' crossing row; 55 / 55 at 11-13 06:02 UTC). Probes: a point 6.5 px straight out snaps, 8.5 doesn't; 9.5 / 11.5 diagonally;
a band 6.5 / 8.5 across (live's own takes vary by a pixel with where its target sits in its pixel).

| Row (tool / target / inference) | Live | Ours (where) | Status |
|---|---|---|---|
| Line end / a line's end, an arc's end, an arc's / circle's centre, a point, the origin (straight, diagonal) | 7 / 9–10 px (6–8 by target); the origin 6 px (7: Horizontal / Vertical with it; live te152-origin, default view and normal-to; live2 sk1216-inf-mid-origin, five takes); COINCIDENT, not CONCENTRIC, no alignment | the square (`infer`'s `in_point`; was an 8.5 px circle: 8 px snapped, 10 diagonally didn't) | = (fixed) |
| Line end / a line's midpoint, an arc's midpoint | 9 px along (0.45, 0.89), 6 px straight; MIDPOINT | the square | = |
| Line end / a line's midpoint 10.1 px from where another line crosses it (live sketch-gaps 1a) | no intersection point where sketch lines cross (on-curve to one of them); the midpoint wins wherever it is in reach: 6 px towards the crossing, the crossing line's on-curve from 7 | the same | = |
| Line end / a line, a circle's rim (both sides) | 7, not 8; COINCIDENT; 7.5 px from half a pixel right of and below the pointer (live2 hm1222-ptcdist), on a circle where its 5° chords put it (hm1222-ptczoom) | the same (`curve_in_reach`, `closest_on_chords`) | = (fixed) |
| Line end / a lit model vertex (straight, diagonal) | 6–7 / 9 px; COINCIDENT (used) | the square (was 16 px round); in-plane only | = (fixed) |
| Line end / a lit model edge (both sides) | 7, not 8; COINCIDENT (used); a direction kept where it meets the edge | the band (was 10 px); in-plane only | = (fixed) |
| Line end / a lit model edge's midpoint | 6–7 px; MIDPOINT (used) | the square (`ExternalSnap::Edge { midpoint }`; also a dragged point's drop) | = (new) |
| Horizontal / vertical through the start (both sides) | 7–8 px each side | the band (was 7 / 6) | = (fixed) |
| Line from an arc's end / tangent; from inside a line / perpendicular (two lengths) | 360 / L px (L: the line's length in px): 100 px long 2, not 4; 150 px 2, not 3; 200 px 1, not 2; 300 px 1, not 2 | the same (`DIRECTION_REACH_PX2`; was a fixed 3°) | = (fixed) |
| (correction, 12-23) | the lengths above are DEGREES (`deltaDeg` in live/feel/sketch/raw/infer.mjs): the tangent takes 6.3 px, not 7.0, at 60, 100 and 200 px alike; perpendicular 5.2 px, not 7.9, at 150 px, and not 10.5 at 300 px | both 7.5 px from the middle of the pointer's pixel, at any length (hm1223-tanr, hm1223-perpreach2: 7.49 yes, 7.58 no) | = (fixed) |
| Line end / a circle at its tangent point | 6 px on along the tangent, not 10 (then on the circle only); TANGENT + COINCIDENT | the crossing of the tangent line with the circle, a point zone (`direction_onto_curve`) | = (fixed) |
| Woken sketch line / parallel through the start | 150 px long: 2 px off, not 3; PARALLEL | the same (was never) | = (fixed) |
| Woken circle / a tangent line from the start | TANGENT (the end on the line); its reach in px asked of live2 (RIM-TANGENT-REACH), 7.5 px from the pixel's middle, as every direction | the same (new) | = (new) |
| Circle tool, radius point / a line's midpoint or the line | nothing (coincident points and tangent points only) | the same (was midpoint / on-curve / H-V) | = (fixed) |
| Shift / a line's end 3 px off | no snap, nothing made | the same | = |
| Two at once: horizontal + on a free line; a point over horizontal; a point over its line; two acquired points' H × V | both; the point; the end point; H + V | the same | = |
| Two zones crossing (live2 combo.json 11-14): square to the last segment × a sketch line, along the line / along the square; square × a woken point's horizontal | both while the pointer is in both zones: 6 px holds, 9 only on the line; 9 holds, 12 only square; holds at 3-6 (9: only square) | the same (`combo/perpendicular+line/along`, `/across`, `combo/perpendicular+alignment`; a tangent line touching its circle keeps the 15 px point: `line-end/circle/tangent`) | = |
| Curves over lines (a line zone and a curve: the crossing if near, else the curve) | catalogue "priority" | `is_direction_line` + `direction_onto_curve` | = |
| A circular model edge in the plane / its centre (lit or not) | CONCENTRIC, a point zone below the coincident points | the same (`centre_snap`, `ExternalSnap::Centre`, `AutoConstraint::ConcentricTo`) | = (new) |
| Another sketch's line end / its line | COINCIDENT (used), 8 / 7 px | the same (`model_snap_of` takes `SketchEntity`) | = (new) |
| Rectangle, second corner | the full set but no H / V through its first corner; midpoints kept | the same | = |
| 3 point arc, third point | coincident points (and its chord's midpoint) only | the same | = |
| Drags: a free end onto a point (straight, diagonally), a midpoint, a circle's rim; no H / V | 7–9 / 6, not 8 / ≤ 6; COINCIDENT / MIDPOINT on release | the squares and bands (`point_drop_target`; points were an 8.5 px circle) | = (fixed) |
| Line end / a spline's through-point (along); across it; its curve between points | 7 px along, then on the curve; across and between points as a line (live2 spline-reach 11-17, a straight spline: 8 up / 6 down; the catalogue's 12 px was a bulging spline probed at 45°) | the square (7.5) and band (7.5) | = (live remeasured) |
| Woken model edge / a perpendicular through the start (live sketch-gaps 1c) | a straight model edge wakes after a 60 ms rest (not 0 or 30); then PERPENDICULAR through the start, a line zone 7–9 px either side (not an angle), the edge used | woke nothing (model edges never woke); now `SketchEditor::woken_edge` (`EDGE_WAKE_REST` 60 ms, `woken_edge_perpendicular`, the click uses the edge: `link_woken_edge`); the bench's triangle prism (`triangle_part`) | = (fixed) |
| Woken model edge / no parallel; its ends' alignment (live2 wake-parallel 11-17) | no PARALLEL along it 0.2–3° off, woken or not; woken, an end level with or plumb below its end vertex takes HORIZONTAL / VERTICAL with it | the ends were never acquired; now `InferenceContext::woken_at` (the woken edge's ends, `link_woken_edge` uses the edge's end) | = (fixed) |
| Let-go: a lit snap held as the pointer moves out (live 11-17 sketch-snap-1117) | lights at 7 px; a point lets go at 9–10 px straight out, 11–12 diagonally; curves, edges and the H / V bands at 8–10 | the same (`held_snap`: [`HOLD_PX`] 9.5, 11.5 diagonally; a line's own H / V band 8 (`BAND_HOLD_PX`; ui-parity sketch-vertical-key: in 8 moves through the band to 9 px off plumb, no Vertical); it let go where it lit, 7.5) | scene `a_lit_snap_holds_to_its_let_go_reach`, `a_lines_own_vertical_lets_go_at_8_px`; app `a_lines_vertical_reach_is_measured_on_the_screen_in_the_app` | = (fixed 11-19) |
| Shift held while drawing (live 11-17 sketch-snap-1117 (4)) | no inference: no square, no glyph, no H / V (a line 2 px off level stays tilted), the end at the raw pointer, the click adds no constraint (1 px from a point: no coincident) | the same (`infer(.., suppress)` with `shift_held`) | scene `drawing_a_line_snaps_in_px_bands_and_shift_snaps_nothing_as_lives`, `shift_suppresses_inference_and_drop_snap_without_pointer_movement` | = |
| Value boxes while drawing (live2 11-17 value-box) | a digit opens the box on the last finished segment (never the rubber band), centred 26 px above a horizontal one, 39 px left of a vertical one; Enter dimensions it, the chain going on from its moved end; a digit after that, or Tab with no box: nothing; Esc in the box: no dimension, the tool on; a canvas click drops the value and places the next point; "1abc" Enter: the box stays, pink rgb(249,235,236), no message; a circle's / arc's box only once it is finished | the same (`line_length_field`; the click closes an open box first; `otf_invalid`; was: 26 px left, the box kept over a click, a message) | GPUI `value_boxes_mid_chain_as_lives`, scene `a_vertical_lines_value_box_goes_left_and_short_arrows_stay_inside`, `value_boxes_where_live_puts_them` | = (fixed 11-17) |
| Dimension tool flow (live2 11-17 sketch-dim-sel) | a pick previews at once; the placement click creates the dimension and opens its box, the measured value pre-selected; Esc in the box keeps it, the tool on; "1abc" Enter: the box stays invalid (an expression list offering abs( by the first letter doesn't take the Enter), the first Esc restores the measured text, the second closes; Esc after a pick: nothing added, the tool off; Delete on a side: the line and the constraints on it | the same (`VarCompletion::enter_inserts`: was inserting abs()) | GPUI `the_dimension_tool_flow_as_lives`, app-core `enter_inserts_only_an_entry_matching_the_word` | = (fixed 11-17) |
| A click away from a dimension box (live dim-click-away-1129, 7 cases) | the box stays drawn, blurred, its text formatted ("45 mm"), and the sketch takes the typed value; the click does its own pick (a line, the origin, a plane). A reopened label (double-click): one Esc removes the box and puts the old value back, the pick staying selected. The Dimension tool's new box: one Esc removes the box, keeps the value and ends the tool. Untouched, the new box's text rounds to the workspace precision ("30.0148 mm" → "30.015 mm") | the same, except the untouched box keeps "30.0148 mm" (was: a reopened box committed and closed, after batch 18; a new box applied nothing, after sketch-edit-feel-1122) | GPUI `a_click_away_applies_a_dimension_box_and_esc_restores_only_a_reopened_one` | = except the untouched rounding (psui 12-01) |
| A model edge on the sketch plane (live 11-17 sketch-snap-1117 rows 1, 3; qa SKSNAP-MODEL-EDGE) | takes a line's end from 7 px, its middle the midpoint, with no hover of it (in a normal view the block's top edge drawn over it is the one lit); COINCIDENT (end, edge) | the same (`plane_edge_snap` when the hovered model geometry gives no snap; was: lit, no snap) | GPUI `a_model_edge_on_the_sketch_plane_snaps_unhovered` | = (fixed 11-17) |
| Another sketch's point rested on (live 11-17 sketch-snap-1117 row 2; qa SKSNAP-ALIGN-WOKEN-POINT) | wakes as a point of the sketch: its vertical / horizontal a ±6–7 px band at 60 and 150 px, the yellow dashed guide to it; the click aligns with it (used) | the same (`woken_point`: an external vertex snap held `ACQUIRE_REST`; was: only the sketch's own points woke) | scene `a_rested_point_of_another_sketch_offers_its_alignment` | = (fixed 11-17) |
| Another sketch's point under the pointer (live 11-17 sketch-snap-1117 row 1; qa SKSNAP-REACH) | its 15 px square: lights at 6–7 px along x, a circle's centre at 5–8, no hover needed; a point beats an edge | the same (`plane_point_snap` via `unhovered_snap`; was the GPU's 5 px point pick: 5 / 4 px) | GPUI `another_sketchs_point_snaps_from_its_square` | = (fixed 11-17) |
| A line's end snapped onto another sketch's point or a model vertex (live2 11-18 use-glyph; qa SKSNAP-SHIFT-ICON) | one COINCIDENT to the point, no PROJECTED: the coincident glyph only (light-blue tile), the end a hollow grey circle; no use glyph; Use on the point adds it | the same (`take_vertex_snap` keeps the point reference-only; the end is a point of its own; was a used point with the cube glyph) | GPUI `another_sketchs_point_snaps_from_its_square` | = (fixed 11-18) |
| Sketch right-click menus (live 11-17 ctx-menus-1117, menus-sk.json) | a line / a selected line / a line's end / a line and its end: Confirm Sketch N first, then the entity groups (Construction, Extrude… / Revolve… only for curves; "Delete 2 sketch entities"); with Line on, "Escape line" above | the same (Add comment left out: cloud) | GPUI `sketch_entity_menus_as_lives`, sketchtools "line / the menu mid-chain" | = |

## Feature list and Parts list (matrix)

One row per behaviour live2 measured (live/feel/featurelist.json, 11-13 06:00–06:48), acted out with real clicks,
Shift / Ctrl / Alt, double clicks and drags at the rows of a fresh Part Studio (three parts, Plane 1 between), at a
device pixel ratio of 1 and 2: part-studio-ui `list::the_feature_list_matrix_matches_live` (T1, ~4 s, no GPU; a
canvas click is the viewport's empty pick). Like the snaps matrix it prints matched / total and fails when a row's
status moves. `LIST_ROW=<part of an id>` runs some rows.

**Matched: 112 / 112** (11-22 09:52 UTC: rows counted again, PARTS-ROW-OF-PICK's row added, fixed; 80 / 80 at 11-22 02:29 UTC: qa walk 8 rename box and dialog Final rows, both fixed; 78 / 78 at 11-18 00:40 UTC, live2 featurelist-feel / doc-level-1117 rows added; 57 / 57 11-13 15:51 UTC; 20 / 42 at the first run; 3 folder rows added 15:51: 1 / 3 matched, 2 fixed). ui-parity: the 78 list and tooltip scenarios 75 / 78 before the last fixes, the 3 left on green too or fixed since (feature-row-drag-above).

| Row | Live | Ours | Status |
|---|---|---|---|
| Click / Alt+click | toggles, others kept | the same | = |
| Shift (down, up) | the range from the anchor (the last row clicked, Shift or not), sketches and planes between | the same | = |
| Shift on a selected row | deselects that range (Ext 1, Shift Ext 3, Shift Ext 2 leaves Ext 1, Sketch 2; Parts 1–3 then Shift Part 1: nothing) | the same (`behaviors::list_shift_click`; was always adding) | = (fixed) |
| Shift, nothing selected | from the top: Origin, Top, Front, Right, Sketch 1 … | the same (was the row alone) | = (fixed) |
| Shift on a part, a feature the anchor / no part clicked yet | nothing / nothing (live 08:18) | the same: one anchor across both lists (was a plain click) | = (fixed) |
| Ctrl+click a feature / a part | its menu, selection kept / adds, no menu | the same | = |
| Clearing | an empty canvas click clears; Escape and empty list space don't | the same | = |
| Double-click a feature (name or blank right side) / a sketch | its dialog / sketch mode | the same | = |
| Hover a hidden sketch's row / click a default plane | the sketch drawn in place, light orange, while hovered / the plane's row selected, the Default geometry folder related (live2 11-17 sel-feel 4, 2, 5) | the same (`sketches_shown_for_now`, `default_geometry_related`; were: nothing drawn / the folder unlit, qa 208ca8549) | = (fixed 11-17) |
| Double-click a default plane / a part | the plane left selected (retaken 11-18, live/feel/list-1118) / two toggles, no rename | the same (a part's name renamed: removed; ui-parity parts-row-dblclick agrees) | = (live recheck 11-18 on green b5b664aaa: Top stays selected) |
| Rename | only the menu's: inline, the whole name selected; Escape cancels | the same | = |
| Rename's box (qa FEEL-RENAME-INPUT-LOOK, live featurelist-feel D1, walk8) | square, 1 px #1651B0, 178 x 24 from x 62 to the list's right edge | was rounded with a #9EC9FF ring, 17 px tall, ~10 px short; now as live (psui 11-22) | = (fixed) |
| Dialog footer's Final (qa FEEL-DIALOG-FINAL-BUTTON, live walk8 9a-9d) | a 49 x 22 secondary button right of the slider, tooltip "Preview Part Studio up to the rollback bar", #EAEAEA on / hovered, a 2 px #3E94FF ring with the keyboard; the slider greys (#D7D7D7) | was a "☐ Final" checkbox left of the slider; now as live (psui 11-22) | = (fixed) |
| Y over a part row, nothing selected (after its double-click) | hides that part | the same | = (new) |
| Menus: one feature; two features; two selected and a third right-clicked (counts 3) | live's rows (Add comment left out: cloud) | the same | = |
| Menu: two hidden sketches | … Show, Show all sketches … | the same (Show all sketches was missing) | = (fixed) |
| Menu: a sketch and a feature, on the feature | … Hide other sketches, Hide all sketches … | the same (were left out for hidden sketches; still left out when the right-clicked row isn't selected, ui-parity feature-row-rclick-other-selected / -mod-click-toggle, and on folders) | = (fixed) |
| Menu: a feature, a hidden sketch Ctrl+clicked | … Show all sketches … (no Hide other / all: the sketch isn't drawn; ms416-ctrl-toggle) | the same | = (fixed) |
| Menu: a feature and a part, on the feature / on the part | Clear selection added / the part's menu without Copy Part N | the same (Copy Part N was kept) | = (fixed) |
| Menu: a feature and a default plane, on the feature | Size to Part Studio, Hide other planes, Hide all planes, Section view…, Clear selection, Add appearance to feature…; no Delete | the same (was the two-feature menu) | = (new) |
| Menu: two parts; one part; the rollback bar | for N parts…, Boolean, Copy N items, … Delete / the part's / none | the same (several parts had the one-part menu: `several_parts_menu`) | = (new) |
| Drag a row: top half / bottom half | before / after the row; the selection as it was (live 08:18 corrected its catalogue: a drop never selects) | the same | = |
| Drag with a selection | the selection and the pressed row move, in list order, the selection kept; "N items" | the same (only a selected pressed row carried the selection) | = (fixed) |
| Undo step of a move | "Move Extrude 3", "Move 2 features" | the same (`noshape_ops::studio::move_description`, also the feature_reorder op; was "Reorder feature(s)") | = (fixed, not a matrix row) |
| Drag: no refusal; over the canvas; Escape; default geometry; onto default geometry; parts | moves (then fails) / cancelled / cancelled / no drag / nothing / no drag | the same | = |
| Rollback bar: the whole 26 px row grabs; top / bottom half | before / after the row | the same (its drop ignored the half) | = (fixed) |
| Rollback bar held (live2 featurelist-feel 11-17) | the "Rollback bar" chip and the insertion line; the bar stays at its old place, nothing greys until the release | the same | = (new) |
| Rollback bar released | the rows below grey, the Parts list follows (Parts (0) above Extrude 1); above the first feature: everything; back at the end all again | the same | = (new) |
| Rollback bar over Default geometry | released over Origin, a plane or the header (expanded or collapsed) it lands at the top, everything rolled back; the drop line keeps the last legal slot (live2 rb-followup 11-18, correcting featurelist-feel and qa 11-18) | the same | = |
| Rollback bar look and menu | #b8b8b8, rgb(200,217,226) only while hovered (live2 rb-followup); right-click: "Roll to end" alone while rolled back, no menu at the end | the colour the same; no menu (qa 11-18) | = (menu fixed; the colour has no matrix row) |
| A reorder the history can't take | accepted, then the row red rgb(170,37,45) with a warning triangle; no message | the same | = (new) |
| Rename keys | Enter commits; a click elsewhere commits; F2 does nothing; the renamed row's tooltip "Bar [Extrude] <- Sketch 1" | a click in the graphics left the input open (it kept the keyboard); now any press outside commits | = (fixed) |
| Suppress / Unsuppress from the menu | grey italic struck through, the part gone; Unsuppress restores it | the same | = (new) |
| Edit dialog place | Extrude 1's dialog right of the list, 220 px wide (live (246, 79) 220 × 352; qa 11-18: ours (246, 80)) | the same | = (new) |
| Undo steps (live2 doc-level-1117) | a rename and a part's Hide are one step each, with no toast; a selection and Shift+5 are none; Ctrl+Y redoes, Ctrl+Shift+Z doesn't (app-core `actions` tests); Ctrl+Z in a dialog's field does nothing (`undo_does_nothing_while_a_dialog_control_has_the_keyboard`) | the same | = (new) |
| Graphics menu over a selection (live ctx-menus-1117) | the face clicked selected: Clear selection above Select; two faces: "Add appearance to 2 faces…", no New sketch… / Offset plane… / Extrude… / Revolve… / Export as DXF/DWG…; a face and an edge: the faces' menu without View normal to, Delete Part 1…, the part's material and appearance rows, Fillet… / Chamfer… or analysis ; a face with Part 1's row selected: no New sketch… … Revolve…, no Export as DXF/DWG…; a vertex: no Section view…, Zoom to selection; the Top plane and Origin rows | the same (sketch_ui_tests `graphics_menus_over_a_selection_as_live`, list matrix rows; a face + an edge gave the edge's menu, a face with the part selected its creation rows) | = (fixed) |
| Parts list: Cmd+click | toggles like Ctrl (metaKey or ctrlKey on every OS) | the same | = (new) |
| Hover: the row tooltip | "Extrude 1 <- Sketch 1"; fades in from 65–100 ms, opaque at 166–209 (retaken 11-18, live/feel/list-1118, 3 runs; 11-13: from 160, full by 390) | the text as before; own rule (docs/DESIGN.md "Tooltips", user 12-25): after 400 ms, whole at once | own look |
| A double-click on a row: its tooltip | pointer on the row ~50 ms then a double-click: no hover tip; as the dialog opens a name-only tip "Name [Type]" beside the row (x 243), fully shown at +1.0–1.9 s, staying; the tip already up: gone as the dialog opens, nothing back; never by the pointer (live psui/row-tip-dblclick-1124) | the same (a 300 ms fade from the dialog's open) | list matrix "double-click / a quick one shows the name-only tip, a shown one goes", "edit / a quick double-click shows the row's name tip" | = (fixed 11-24, to verify) |
| Hover: the geometry | lit 100 ms after the pointer arrives, cleared 100 ms after it leaves; a sweep lights only where it rests | the same (`LIST_HOVER_DEBOUNCE`; was at once) | = (fixed) |
| Folders: New folder | nothing selected: an empty folder above the rollback bar; features and a part: the features; only default geometry: nothing; Escape: none | the same (default geometry alone opened the popover) | = (fixed) |
| Folders: dropping on a collapsed folder | top third before it, middle inside at its end, bottom third after it | the same (every drop went inside, first) | = (fixed) |
| Folders: dropping on an expanded folder | top half before it, bottom half inside as its first child | the same | = |
| Folders: nesting | four levels: under a fourth-level folder New folder greys (0.5, no message, a click does nothing); a feature still drops into the fourth; a folder chain dropped deeper than four only shows the line and nothing happens (live2 11-14, feel/nest-*.png) | the same: New folder (`PartStudio::new_folder_fits`; the agent API's feature_add_folder says why); a folder row drags with its features, into another folder's middle or between rows (`move_folder`), a drop past four levels a red line and nothing (`folder_fits_in`) | = (list matrix "folders / a folder dragged onto another", "… past four levels …"; e2e `feature_folders_dependencies_and_dynamic_suppression`) |
| Folders: a drop between its children | inside the folder | the moved feature kept its own folder and the folder lost the children before it; now the folder at the drop (`behaviors::drop_folder`) | = (fixed) |
| A drag off the list | the drop line stays at its last spot; released over the canvas: nothing | the line went with the pointer's row (drawn by `drag_over`); now from the drop slot | = (fixed) |
| Folders: sideways | every 19 px sideways in the slot steps a level: a last child's bottom half 19 px left drops after the folder, outside | no levels; now 19 px a level from where the pointer came onto the slot (`LIST_LEVEL_PX`) | = (fixed) |
| Multi-part Properties… | one "2 selected" dialog, both parts listed, Name "Multiple values", shared fields editable (live 08:18, 2962) | the first part's Properties; now live's dialog (`open_parts_properties`; list `several_parts_share_one_properties_dialog`) | = (fixed 11-13) |
| Parts list rename (live2 parts-list-1118) | row menu › Rename: the whole name selected; Esc cancels, Enter commits, a click away commits; Shift+N on a selected part renames, F2 nothing | the same, but a click away left the box open; now it commits (`on_mouse_down_out`, as the feature rename) | = (fixed) |
| A part hovered in the graphics (live2 parts-list-1118 c1) | its row gets no hover or related tint (list → graphics only) | the same | = (new) |
| While a sketch is edited (live2 sketch-entry-1118) | the rows after it grey italic, Parts (2) -> Parts (1), ✗ brings them back; another feature row clicked does nothing | the rows and parts the same; a row click selected the feature; now nothing | = (fixed) |
| Delete on a used sketch (live2 keys-1118) | no dialog; its user red, the tooltip "Extrude 1 did not regenerate properly: Select face or sketch region to extrude." + "1 missing selection" | the same | = (new) |
| Tab from the graphics (live2 keys-1118 (2)) | after a click on empty graphics: Show measure details → Show analysis tools → Display mass and section properties → out of the page, then Share; Shift+Tab back; Space / Enter press the focused button; no list row or toolbar button is a stop | Tab did nothing; now those three stops, then the top bar (`StudioTab`, `eval_tab`), Space / Enter their click | = (fixed) |
| A folder wholly below the rollback bar (live ev1212-fl-folder-rollback-above-folder-undo-redo s15) | its row greys with its features (not-computed); black again once the bar is back | grey italic, the glyph dim (was black; `folders / wholly below the rollback bar: grey`) | ≠ → = (psui 12-22) |
| A Frame's row menu (live hm1222-framemenu, -framemenu2) | Update linked document… and Open linked document on: the Reference manager; the profile's library document in a new tab | both on (were off): the Reference manager; the profile's own document, a sketch of its section (`a_library_frames_row_menu_has_its_linked_document_rows_on`, `a_library_profiles_document_holds_its_section`) | ≠ → ≈ (psui 12-22; REFERENCE-MANAGER-TABS) |
| Not yet in the matrix | the 6 px drag threshold (Chrome's, not Onshape's); the insertion line (live featurelist-gaps: rgb(22, 81, 176), 2 px, the row's width, a ~6 px ring filled rgb(202, 216, 237) at its left end, centred on the boundary above the hovered row in its upper half, below in its lower half; ours the same, the ring's fill was white) | – | – |

## Measure (matrix)

live2's measure.json (11-13 06:50–06:56) on live's own document, rebuilt (Part 1 40 × 30 × 10 with an r4 hole at
(20, 15), a 2 mm fillet on its x = 0 top edge, a 1 mm chamfer on its x = 40 one; Part 2 x 60–80 × 20 × 15; Part 3
100–110 × 10 × 5; live's "Center dist 43.875" from (60, 0, 0) places the hole): a selection and the summary bar it
gives, at a device pixel ratio of 1 and 2. part-studio-ui `measure::the_measure_matrix_matches_live` (T1, no GPU,
entities found with `query_entities` by a point on them); `MEASURE_ROW=<part of an id>` runs some rows.

**Matched: 23 / 23** (11-13 15:51 UTC; 15 / 17 at the first run; 5 rows added 15:51: 2 / 5 matched, 3 fixed). ui-parity: the 12 measure scenarios 12 / 12.

| Row | Live | Ours | Status |
|---|---|---|---|
| One vertex / straight edge / circular edge / face | Point (X, Y, Z) / Length 40.000 / Diameter 8.000 / Area 398.642 mm² | the same | = |
| Two vertices / a vertex and a circle | Min dist 20.000 / Min 39.990, Max 47.778, Center 43.875 | the same | = |
| Two circles | Center dist, Max dist, Min dist, in both pick orders (live mrq-hole-circles, -bt, 12-03; October's take read Min dist first) | the same (`measure::quick_line`) | = |
| Parallel faces / a face and a parallel line / collinear edges | Parallel dist 5.000 / 10.000 / 0.000 | the same | = |
| Perpendicular edges / faces / a face and a plane | Perp lines angle 90.000 deg / Perp planes angle 90.000 deg (×2) | the same | = |
| Three vertices, a part, a feature | nothing | the same | = |
| The details panel open (`[`) | the summary bar empty; `[` again closes it | the same | = |
| A value clicked | 5 decimals ("20.00000"); again: 3 | the same (was nothing; `ui.measure_precise`, per selection) | = (fixed) |
| A value clicked: Ctrl+C | its text selected: Ctrl+C copies "20.00000" | nothing copied; now the number shown (`ui.measure_text`) | = (fixed) |
| A value hovered | its 5 decimals' tooltip and its measurement's dashed line | the tooltip only (the line only from the open panel's rows); now both (`MeasureHover`, the hover on a wrapper: on the value its redraw kept the tooltip shut) | = (fixed) |
| The panel's rows hovered | a distance row: the dashed line; an X / Y / Z row: the legs dashed in X red, Y green, Z blue, zero ones left out | the line only; now the legs too (`measure_hover_lines`) | = (fixed) |
| The panel's size | 220 × 345 with a distance and its X / Y / Z rows | 220 × 347 (6 px above the footer); now 4 px, 345 | = (fixed) |
| A second entity hovered | no preview: the first one's readout | the same | = |
| Not yet in the matrix | a click near an edge's middle takes its midpoint: live measure-gaps (11-16) 8–9 px either side along the edge (10 px takes the edge), the mark from the first shot (~100 ms, no dwell needed); ours the 9 px window (`midpoint_target_tests`) and a 60 ms dwell (was 250; 60 ms is Onshape's hover wake, live sketch-gaps); at rest the edge stays lit and the midpoint is a filled ring (qa EDGE-MIDPOINT-REST-LOOK) | behaviors `midpoint_target_tests`, sketch_ui_tests::a_rested_edge_midpoint_keeps_the_edge_lit_with_a_filled_ring | = |
| In an assembly: a mate connector and a vertex or a face, in either order (live msa436-mate-connector-vertex s15, -face s16) | dX dY dZ run from the pick to the connector: "-40.000, 0.000, 10.000" | the same (the signs were the other way round; ops `assembly_measure_and_mass_properties`) | ≠ → = (psui 12-22) |

Added 11-18 (live2 measure-mass-1118; part-studio-ui `measure::measure_pairs_on_lives_wedges_and_cylinder`, 22 pairs
on live's own studio, all as live): two faces or two edges read the angle between the directions from where they meet
toward each one's middle (a sloped face and y = 0: 33.690°, was 146.310°; confirmed by live2 on the first wedge 11-18: its sloped face and x = 40 read 56.310°, where π − the normals' angle would give 123.690°); a cylinder and a face across it read
"Perp axes angle" alone (was with Max / Min dist); a circle and its face keep the distances after "Face tangent angle".
Mass properties (`mass_stays_open_and_bracket_opens_an_empty_measure`): its button again leaves it open (was a toggle);
`[` over it opens Measure empty, the parts deselected (the selection was kept).
Number display (live numfmt-1118, live's `formatValue`; units `live_format_tests`): a value rounds as
`Math.round(v·10^p)/10^p` (12.3455 → "12.346", −2.5 at 0 → "-2"; ours rounded half away from zero), trailing zeros
dropped (the measure readouts keep `toFixed`'s, nudged by 1e-10); |v| ≥ 1e6, ≤ 1e-5 or rounding to 0 reads in exponent form ("4.643e+7"); compound units sorted and spaced
("deg mm", "mm⁴"); a dragged angle's box to 7 decimals (live manip-feel-1122: 27.3659219 deg; was: the angle precision, qa FEEL-MANIP-DRAG-DECIMALS); a Mass properties value clicked shows the unit's
highest precision (mm 5, cm / in 6, ft / yd 7, m, areas, volumes and kg 8, g 5), clicked again as before
(`a_clicked_mass_value_toggles_the_highest_precision`). Before: no exponent form, "mm*deg", no toggle.
Working spinner (live2 11-18, live's JS and CSS): 900 ms after the request (was 1.1 s), a 50 × 50 box white at 75 %,
radius 10, 40 px above the bottom, the 30 px ring rgb(215,215,215) with its blue quarter turning in 1.1 s (was 0.9 s).

Configurations (live2 cfg-1118): a second row named like another is accepted, stored as "A0" (ours "A_2": fixed,
`fs_option_identifier`); a value a row can't take waits until that row is active, then its feature fails
(`a_duplicate_configuration_name_and_a_bad_value_wait_for_their_row`). Already as live: the 712 px docked panel, the
feature list's Configuration box, the row menu (Switch to / Set as default / Duplicate row / Move up / Move down /
Delete row), a row click doesn't switch, switching greys no rows.

Manipulators (live manip-feel-1118 and live2's 11-13 "feel (feature dialogs): manipulators"; checked 11-18): a plain
click on Extrude's arrow flips the direction (dialogs matrix); mid-drag nothing under the pointer lights (the viewport
asks no hover pick during a tool drag, and the handle hides geometry hover); the Depth field keeps the keyboard with its
text selected during and after the drag (`focus_field_selected`); only Shift changes a drag (no step), Ctrl and Alt
nothing; Esc with the button held cancels the whole dialog (dialogs matrix, new row); Transform › Translate by XYZ:
a planar handle drags both of its axes, the other handles fade to faint grey while dragging, the moved parts' old
place shows as a faded ghost with the selection outline (triad.rs, behaviors `transform_ghost`). All as live.

View tools (live2 view-tools-1118): Shift+Y shows the selected hidden parts only (ours already: `show_hidden`, the
action named ShowAll; nothing selected, only a hidden part under the pointer); a hidden part's row menu has Show, Show
all parts (no Hide other / all parts: fixed); the empty-space menu Show all, Show all parts (as ours); render mode and
Perspective switch in one step, a named view's restore animates (ours 500 ms; live's 3 frames over ~240 ms on a slow
lane); Section view: the arrow's value box, "Select default plane", the dialog's caps 80 % toward #FFC685 (E9C698 on
the blue block, EBBD8A on the grey cylinder, as ours); Turn off then Shift+X brings the last plane and offset back
(fixed: `section_last`; `shift_x_after_turning_off_restores_the_last_section`).

## Navigation (matrix)

live2's navigation.json (Linux Chrome, the account's default mouse mapping): wheel, right / middle / Ctrl+right /
Alt+right drags, view keys, animations, double middle click, acted out with real events in a Part Studio (a
40 × 30 × 10 block, orthographic) at a device pixel ratio of 1 and 2. part-studio-ui
`nav::the_navigation_matrix_matches_live` (T1, no GPU; the viewport's press and animation clock is the test's,
`Viewport::set_clock`); `NAV_ROW=<part of an id>` runs some rows.

**Matched: 20 / 20** (11-13 14:14 UTC; 9 / 14 at the first run).

| Row | Live | Ours | Status |
|---|---|---|---|
| Pick ranking and reach (live's client code, behaviours "pick and snap tolerances", 11-18) | the square round(5·dpr) px each side of the pointer's pixel; priority first, then (1 + distance)·(1 − coverage) | nearest pixel after priority, the radius truncated (7 at 1.5×); now live's ranking and rounding (render `picks_rank_by_priority_then_distance_and_coverage_as_live`) | = (fixed) |
| Device-px thresholds (live's unsuffixed constants) | drag start > 2 device px after 50 ms; the right-press menu cancelled past 4 device px of summed move path; hover picks at once below 0.15 device px/ms | CSS px, and the menu used the straight distance; now device px and the summed path (app-core viewport press tests) | = (fixed) |
| Dragged angle snap (live W@480991) | within 0.4·(1 + level/3) steps: 2° at the 5° level; whole 1° and 0.1° steps finer | ÷ instead of × at the finer levels (free in between); now always rounded there | = (fixed) |
| Wheel notch in / out | the view scale × 2^(∓1/12) on Linux and Mac, 2^(∓1/4) on Windows (×3 there): live2 c181 ×0.9439 in, ×1.0595 out, 5 notches ×0.7492, about the pointer exactly; each notch one change 22–50 ms after its event, no easing, nothing after | the same | = |
| Wheel toward the pointer | the point under the pointer stays (≤ 1 px), zooming out too | the same | = |
| Sideways wheel | ignored | the same | = |
| Right drag | 3 turns per canvas diagonal (0.57049 °/px on 1673 × 886; live2 c181: 200 px 114.1°, 120 px 68.5°), about the part's point under the press (≤ 0.4 px), no world-up lock; no turn after the release (107 ms after the last move, under 20 fps: no inertia) | the same; a drag released before the GPU's depth sample came lost its moves (now applied when it comes, or after 250 ms about the fallback centre) | = (fixed) |
| Right drag, diagonal (live vw388 s2, pref434 s31) | each move turns about the view's up by its x, then about the turned right by its y (0.0° over 15 moves) | the same (12-10, `a_diagonal_drag_turns_each_move_about_up_then_right`; was one turn about the axis across the move, 1° off) | = (fixed) |
| Right drag from empty space | about the view centre (its point moved 2 px; live2 c181 solved from the cameras: 4.5 mm, 16 px, off it), not the point under the pointer | the same: the visible depths' average, else the model's centre (≤ 2 px) | = |
| Shift + right drag | rotates as a plain right drag | the same | = |
| Alt + right drag | turntable: an upright view's direction keeps its z | the same | = |
| Ctrl pressed / released mid-drag | pan while held (1:1), rotate again after | the same | = |
| Middle drag, Ctrl + right drag | pan 1:1 (live2 c181: 215 px = 62.5 mm at 0.2903 mm/px), on a part or empty space alike | the same | = |
| Arrows / Shift / Ctrl | 15° / 90° / 5° in 250 ms, every key repeat turns (Ctrl stays Control on a Mac) | the same | = |
| Ctrl+Shift+arrows | pan 150 px in 250 ms | the same | = |
| Shift+1 / 5 / 7, F | 500 ms, zoom to fit | the same | = |
| Shift+1..6 named views | direction / up: Front (0,1,0)/+Z, Back (0,−1,0)/+Z, Left (1,0,0)/+Z, Right (−1,0,0)/+Z, Top (0,0,−1)/+Y, Bottom (0,0,1)/−Y | the same | = |
| N | normal to the selected face in 500 ms, the face's centre brought to the middle, the zoom kept; again: 180° about the same centre (live nav-feel-1122 key-n) | the same (`animate_to_direction_centred`; was: turned about the old target, qa FEEL-NAV-N-CENTRE) | = (fixed 11-22) |
| Easing | smootherstep t³(6t² − 15t + 10) | the same | = |
| A new animation while one runs | ignored until it ends | replaced the running one; now ignored | = (fixed) |
| Double middle click | two middle releases within 500 ms fit (150 ms did, 600 ms didn't) | the OS's double click count; now live's own 500 ms timer | = (fixed) |
| Wheel, Ctrl+wheel, pinch (live nav-1117) | one wheel event = one 2^(1/12) step about the pointer whatever its deltaY (1–240), not animated; Ctrl+wheel the same; a pinch one step per update (5 updates ×1.335 either way); a precise trackpad proportional (0.5 · wheelDelta / 120, ×2^(x/6)) | the same (`wheel_zoom_amount`, `pinch_zoom_amount`) | = |
| View changes at a low frame rate (live nav-anim-1122, 60 fps lane and throttled 6x / 20x) | every view change animates, time-based: ~0.55 s spans (500 ms + a frame) for views / F / cube / 180 / N, ~0.29 s for the cube's 15° arrow, smootherstep; slow frames draw fewer steps (20x: 1-2 in-between frames), never a jump (nav-1117's and nav-feel-1122's jumps: a live glitch state, not a rule) | the same: time-based at any rate (was: jumped below 20 fps, `view_change_duration`, removed) | = (fixed 11-22) |
| View cube clicks from iso (live viewcube-1118, a 10 px click grid) | faces their views; a corner the Trimetric view turned to its quarter (azimuth 15° short of the corner's, ±30°: the front-right-top corner Trimetric (−0.433, 0.75, −0.5)); the hidden faces' bands past the silhouette theirs (the bottom ~30 px under the cube); the arrows' click areas larger than drawn (a triangle's 61–79 px out, ±12.5; a roll's 59–78 px over 41–73°), 15° each | a corner looked down its diagonal (iso: read from a ui-parity step whose "Isometric" click wasn't on the cube) and the arrows took only their drawn shapes; now as live (`CubeCell::rotation`, `Arrow::hit_poly`); the same from Front, Top and Trimetric (live 11-18 21:5x) | = (fixed) |
| View cube press and drag (live viewcube-1118) | a press released within 2 px is a click; 3 or 5 px nothing; a 40 px drag neither orbits nor clicks (the cube moves); a press held 500 ms or more without moving nothing (480 ms still clicks) | the same (`CLICK_TOLERANCE`, `CLICK_HOLD` 490 ms, the cube's own drag; was: any hold clicked) | = (fixed) |
| View cube at iso, the near (front-right-top) corner hovered (qa walk7, live walk7-1121 corner_frt) | a whole 14 px disc of the highlight over the three near faces and the gaps (#BCE2F7 over white, #B1D9F0 over a gap) | the same (render `the_cubes_near_corner_lights_a_whole_disc`); was lit under the near faces, so nothing showed | = (fixed psui 11-22, qa to verify) |
| Not yet in the matrix | inertia (a flick keeps turning, ×0.77 per 16.67 ms; none held still 50 ms; none below 20 fps: it reads real time and the frame rate, so not a T1 row; navigation `inertia_decays_like_onshape` checks the decay); Alt+right on a tilted view animates upright first; the view cube (150 px, 15 px margins, face / edge / corner 500 ms, arrows 15° in 250 ms, curved arrows roll, hover fill) and its menu; live navigation-gaps2 (client source): Alt+right levels the view on the first drag move over 125 ms (tilt ≤ 45°) or 250 ms (> 45°), smootherstep, drag moves ignored until it ends (ours the same: `level_view`, `CAMERA_SNAP_ANIMATION` / `CAMERA_SHORT_ANIMATION`, `AxisTag::Levelling`) | – | – |

## Chrome (matrix)

live2's chrome.json and chrome-shortcuts.json (11-13 07:18–07:31). Two tests: app-core
`actions::shortcut_map_tests::the_shortcut_map_matches_lives` (T1: every key of live's map for the `all`, `partStudio`,
`sketchEdit` and `assembly` scopes looked up in our keymap in that context, the Windows / Linux keys and the Mac keys
both checked on every OS) and part-studio-ui `chrome::the_chrome_matrix_matches_live` (T1, no GPU; tooltips on the
executor's clock).

**Shortcut map: 196 / 196** (11-13 11:20 UTC; 194 / 196 at the first run: the mate connector dialog's A / Q, bound
in its dialog as live acts on them). Live's Feedback / Report a bug (Ctrl+U) and Open Debug Panel are cloud /
debugging rows, left out. Ours binds besides live's map, in those scopes: the desktop shell's New / Open document,
Close window, Quit (secondary-n / o / w / q) and the dialog Tab / Enter / Shift+Enter keys live's client handles
outside its map (its "client side entries").

**Chrome: 23 / 23** (11-18 04:04 UTC: live2 tooltips-1118's placement row, fixed; 22 / 22 at 11-16 07:11 UTC: the tooltip's fade-out from chrome-gaps; the toolbar states row (11-16) checked by screenshot, not in the matrix; 21 / 21 at 11-13 15:51 UTC, 18 / 18 at 14:01; 14:01 UTC, was 17 / 17 at 13:33 UTC; 7 / 11 at the first run, then 5 rows added: 1 / 5 matched).

| Row | Live | Ours | Status |
|---|---|---|---|
| Tooltip delay | a toolbar tool's 15–45 ms after the pointer arrives, on screen by 110 ms (live drift-1120; 400 ms on 11-13) | own rule (docs/DESIGN.md "Tooltips", user 12-25): 400 ms of rest for every tooltip (`ui::TIP_DELAY`); a replay keeps live's delays (`ui::tip_delay`) | own look |
| Warm switch | while one shows, or within ~200 ms of it going, the next button's shows at once | own rule (docs/DESIGN.md "Tooltips", user 12-25): while one shows and 300 ms after, the next one's in the hover's own frame; every request is checked each frame, so none passed earlier shows | own look |
| Cold again | after a pause, shown at once again (30 ms, live drift-1120; the 400 ms wait on 11-13) | the 400 ms wait; now 20 ms | ≠ → = (fixed psui 11-20) |
| Longer help | a toolbar tooltip's description 1.77–1.90 s after the pointer arrives (live drift-1120; 2000 ms after it showed on 11-13) | 2000 ms after showing (2.4 s); now 1800 ms after the 20 ms show (`ui::TOOLTIP_EXPAND_DELAY`; a menu row's side tooltip keeps 1500: live fs-ps-ws-feature-tooltip) | ≠ → = (fixed psui 11-20) |
| Toolbar tooltip place (live2 tooltips-1118) | 3 px under the button, centred on it; expanded 400 px wide, centred, the same top, clamped at the page edge only if needed; no image; stays while hovered (12 s) | the same for middle tools, but centred through a 400 px strip snapped to the window: a left tool's short tip sat off-centre; now centred by its measured width (`RichTooltip::width`) | = (fixed) |
| Feature dialog place | graphics area's top left, 3 px down | the same | = |
| Feature dialog drag | clamped inside the graphics area; within ~10 px of the top / right / bottom it snaps (3 / 0 / 2 px); the left doesn't | could leave the area by all but 80 × 40 px, no snap; now live's (`behaviors::place_feature_dialog`) | = (fixed) |
| Select other place | pointer + (100, 51) | the same | = |
| A tooltip on a click or the wheel | closes | the same | = |
| A tooltip on a drag's start | closes | the same | = |
| Tooltip fade-in | ~150 ms | own rule (docs/DESIGN.md "Tooltips", user 12-25): none | own look |
| Tooltip fade-out | Bootstrap's 0.15 s fade after the pointer leaves, the node gone 165–200 ms after (chrome-gaps 11-16) | own rule (docs/DESIGN.md "Tooltips", user 12-25): none, gone in the frame after the pointer left | own look |
| Toolbar button states (user P1 11-16; live2 toolbar-states, live's addendum) | hover #eaeaea; a running tool #eaeaea with `inset 0 1px 1px rgba(0,0,0,0.247)`, hovered flat #dfdfdf (a sketch tool joined to its ⌄ #cecece); hovering a split tool's ⌄ lights the tool #eaeaea and the arrow #d7d7d7, an open ⌄ #d7d7d7 with the inset; Search tools' highlight #fcda7f with a 2 px #fab601 border; icons' light faces opaque white in every state | the running tool had no inset and stayed #eaeaea hovered; a split tool and its ⌄ lit #d7d7d7 together; the highlight's border 1 px; ~100 icons' light faces see-through (the yellow / grey showed through) and their greys translucent; now as live (`ui::pressed_shadow`, `caret_variant`, `search_highlight`, vendored Button `pressed_inset` / `flat_hover`; icons `data-face` underlays, app-core `icons_with_faces_are_opaque_inside`) | = (fixed) |
| Feature dialog place, kept | every feature dialog, in every tab and session, opens where the last one was left | per tab, lost on closing; now one place (`behaviors::feature_dialog_pos`, config feature_dialog_place.json, written when a move ends) | = (fixed) |
| A submenu (▸ row) | opens on hover with no delay (one 10 ms poll); closes ~30 ms after the pointer moves to another row; a click on its row changes nothing, the menu stays (live2 pixel diffs of ev1212-fl-menu-dynamic-suppression-escape, DECISIONS 8d39eb5ee9) | opens in the frame the row is hovered, closes in the next; a click on the row neither opens nor closes it | = |
| Select other size | 220 px, 24 px rows in a 90 px list; nothing found: 83 px tall | the same, but the empty dialog kept the 92 px list (149 px); now one row (`SELECT_OTHER_EMPTY_H`) | = (fixed) |
| Context menu place | pointer + (0, 2) in the graphics; + (10, 12) on a feature-list row | (0, 2) everywhere; now (10, 12) on feature and folder rows (`os_menu::MENU_AT_ROW`) | = (fixed) |
| Context menu flip | at the right edge its right side 1 px left of the pointer; at the bottom its bottom 4 px below it | flipped round where it opened (pointer + (0, 2)); now round the pointer (vendored gpui `anchored().flip_point`) | = (fixed) |
| Feature list width | remembered per tab, the default 205 elsewhere | one width for every tab; now per tab (`ui::left_panel_w(tab)`, config left_panel_widths.json) | = (fixed) |
| Toolbar dropdowns | on click only, under the toolbar at the tool group's left edge, staying open | under the caret (31 px right of the group's left); now at the group's left (vendored gpui-component `PopupMenu::shift_x`); 4 px under the buttons as live | = (fixed; checked on a runner screenshot and by a row click, no T1 test) |
| Not yet in the matrix | the view cube's hover targets: live chrome-gaps' 3 px map (faces and corners only, the hidden faces' bands reaching ~6 px past the drawn silhouette, round knobs 35–60 cells) against ours 65 % of covered cells alike, now 88 % (12-23: the pointer taken 1.5 px higher than the cube is drawn, corner reach 0.41: every recorded click turns where live's does, `the_cubes_recorded_clicks_turn_as_live`) (`SILHOUETTE_REACH_PX` 6, `CORNER_HIT` 0.41; render `cube_hover_map::the_cube_hover_map_matches_live`); 733 of 831 cells, 706 without the 1.5 px (on 12-10 put down to the capture's registration; clicks recorded in other takes: 16 of 16 turn alike with both changes, 14 before), the rest one-cell borders; the near corner's knob 60 cells in live, ours 52 | = within a cell | `the_cube_hover_map_matches_live` |

## Look

live2's look.json (11-13 07:34–07:47, light theme, DPR 1; constants in live/feel/client-constants-raw.json, screenshots
in live/feel/look/). Ink is measured as darkness summed down a pixel column through a line against the darker surface
beside it, times its slope (/root/psui-scratch/chrome/ink.py, ink2.py on screenshots of ours from the runner,
`shot.sh` on vibe6; render `edge_ink` offscreen). Measured 11-13 11:44–11:57 UTC.

**Matched: 16 / 16 rows compared** (2 fixed).

| Row | Live | Ours | Status | Evidence / test |
|---|---|---|---|---|
| Part edges | 1 px, ~0.84 px of ink at 1×, never solid black (darkest L ~60) | was 1.25 px (~1.15–1.2 px, solid black); now 1 px (`PART_EDGE_WIDTH`): 0.81 offscreen, 0.85–1.0 in the app | = (fixed) | render `part_edges_carry_lives_ink` |
| Back-face silhouettes | 1.2 × the edge (BACKFACE_SILHOUETTE_WIDTH_FACTOR) | was 1.25 px; now 1.2 × | = (fixed) | scene `cylinder_sides_show_silhouettes` |
| Inactive sketch lines | 1 px | was 1.5 px; now 1 px | = (fixed) | scene `sketch_lines_take_lives_colours_and_widths` |
| Active sketch lines | #0000d0, 2 px (1.73 px of ink on sketch-underconstrained.png) | #0000d0, 1.79 px | = | screenshots |
| Sketch region | #9aa5af 0.2 (212,220,227 over the plane) | 210,219,225 | = | screenshots |
| Sketch points | ~9 × 8 px blue dots | 9 × 9 | = | screenshots |
| Highlight colours | hover #ffc685, selected #ffa90a, selected part #ffc04c, secondary #f2ff80, error #bd3039 | the same (`palette.rs`; the selected part in shaders.wgsl, linear) | = | scene `edge_and_face_highlights_look_as_live` |
| Sketch colours | under #0000d0 (#4040ff seen through), fully #000, over #cd0000, inactive #999 | the same (`palette.rs`, `graphics_prefs.rs`) | = | scene `sketch_lines_take_lives_colours_and_widths` |
| Construction | the entity's colour, dash-dot 4-6-30-6 px | the same (graphics preferences) | = | scene `sketch_lines_take_lives_colours_and_widths` |
| Drawing preview | rgb(68,156,205) | #449ccd (`SKETCH_PREVIEW_COLOR`) | = | scene sketch_mode::geometry_being_drawn_is_lives_preview_blue |
| Constraint glyphs | 20 px white tiles 2 px apart, centre 20 px off the entity inside the shape, corners 17 px diagonally out | 20 px tiles on a 22 px pitch, 20.5 px off, corners centred (-17, -16) | = | sketch_glyph_feel_tests::a_lines_glyph_row_is_20_px_boxes_22_px_apart_20_5_px_off_its_middle |
| Dimension values | Flama 18 px: digits 11 px tall, 8 px wide, 10 px pitch | 12 / 8 / ~10 px | = | screenshots (glyphs-show-constraints-x3.png) |
| Dimension arrows | 16 × 8 px (measured 16 × 7) | 16 × 7 | = | scene sketch_mode::a_dimension_arrowhead_is_16_by_7_px |
| Planes, origin, axes | fill #cedbe5 0.2, outline #1d60aa 0.35, text #1651b0; origin #000; X #cd0000, Y #009400, Z #0000d0 | the same | = | – |
| Mate connectors | 36 px, 4 px ring | MATE_CONNECTOR_DIAMETER_PX 36, RING 4 | = | – |
| In-context references | rgba(212,3,249,0.3) / 0.6 | calibrated on live's screenshots (assembly/504–706: #c573e4 fill, #dc62f7 outline) | = | – |
| A whole part hovered (its Parts-list row; lead 11-18 pixel parity) | no tint, its edges as at rest, its silhouette outline #FFC685 2 device px at any ratio (live's overlay looks at the ±1 device px neighbours, unscaled; face hover measured 2 device px at DPR 1 and 2) | 2 px at 1×, 4 device px at 2× (the band's reach scaled with the ratio); now 1 at any ratio | = (fixed) | scene `edge_and_face_highlights_look_as_live` |
| A whole part selected (live2 hl-pixels-1118) | lit #FFC04C, no specular, #FFC04C over it at 50 %: top F2B648, front CD9A3D; its internal edges the plain dark edge under the tint (9D772F at 1×, 806026 = half #FFC04C at 2×); its silhouette a #FFC04C outline, 2 device px at any ratio, through the parts in front | top F0B648, front CB9A3D; internal edges were #FFA90A face borders (its faces were passed as selected faces) and the outline 3.5 px at 1× / 7 at 2× (pushed-out back faces); now the part's faces take the tint directly, its edges half amber, and the outline is the hover band's mechanism over the part's mask (state BAND) | = (fixed) | scene `edge_and_face_highlights_look_as_live` |
| A face selected with its part | the face E5A222 with its #FFA90A border, the part's silhouette #FFC04C | the same | = | the same test |
| Sketch entities (live2 hl-pixels-1118) | a line ≈2 px blue (4 device px at 2×); hovered a 5 px band (9 device px) with an opaque #FFC685 rim and a 0.78 core, selected the same in #FFA90A; a point ~5–6 px (ACTIVE_SKETCH_POINT_SIZE 6; a Point entity 8), hovered an ~11–12 CSS px disc with an #FFC685 rim and the dot inside, selected the same in #FFA90A | line 2 px (4 device px), its band 6 px at 1× (one rim falls between rows) and 9 device px at 2×; the corner dot 6.7 px (under-defined); the disc 10–11 px (21 device px) | = | part-studio-ui `sketch_hover::sketch_lines_and_points_light_as_live` (GPU) |
| Not compared | filtered-out entities (no selection filter in the Part Studio for live's account); a selected feature's related part (part-studio/110 compared when the feature list was done) | – | – | – |

Seen on the way: live's start "block" sketch shows all four rectangle lines blue (the rectangle not tied to the
origin); ours draws the two lines from the origin black, as live colours such a line when its corner is at the origin
(qsnap). So the two runners' starts likely differ (whether the rectangle's corner is tied to the origin), not the
colouring: to check.

## Sheet metal (matrix)

live2's sheetmetal.json (11-13 08:10–08:37, a 60 × 40 sheet metal model with two flanges and a tab). part-studio-ui
`sm::the_sheet_metal_matrix_matches_live` (T1, no GPU) on the sm-box start, the Sheet metal table and flat view
panel open, a fresh document per row; cells carry `sm-cell-<table>-<row>-<column>` debug selectors.

**Matched: 12 / 12** (11-16 02:59 UTC: the flat bend hover row from sheetmetal-gaps2; 5 / 7 at the first run). ui-parity: the 11 sm-* scenarios 10 / 11
(sm-form-tool: live's Form dialog opens on "Circle emboss", ours "Select Part Studio…"; the same on green).

| Row | Live | Ours | Status |
|---|---|---|---|
| Bends columns | #, Name, Radius(mm), Angle(deg), Bend direction, K Factor | the same | = |
| A row click | selects the row (cell) only, nothing in 3D | also selected the bend in 3D; now the row only (the table's highlight still lights it) | = (fixed) |
| Enter on a selected Radius / K Factor cell | edits it | only a double-click edited; now Enter too (`sm_enter_edits`) | = (fixed) |
| A Radius edit | adds "Modify joint 1" at the end of the list | the same | = |
| A bend row's menu | the first row: Move down, Convert Bend A to rip | the same | = |
| Convert to rip | the row moves to Other joints (Joint A), the flange its own part (Parts (2)) | the same | = |
| Convert to rip right after a Radius edit; a second Radius edit (live2 sm-1118, live ui (10-24 b)) | the bend's Modify joint 1 becomes the rip / takes the new radius: no Modify joint 2 | the same (`sheetmetal::bend_joint_edit`: the Modify joint its faces are named by once it has rebuilt the bend; ours added Modify joint 2) | ops e2e `a_bends_second_edit_and_its_rip_reuse_its_modify_joint` | = (fixed 11-18) |
| A row hovered | lights its bend in the 3D and flat views | the same | = |
| Flange | no length arrow, a preview wall | the same | = |
| Flange / Hem edges box hover (live 11-17 sm-feel-1117) | rim and bend edges and a rip's thin side face light; a wall's broad faces and planes never | the same (`pick_muted`: the walls' faces out of the picks while that box is active; were lit) | = (fixed 11-17) |
| A joint row hovered (live 11-17 sm-feel-1117) | lights the rip in the 3D view and both its edges in the flat view | the same (`sm_rip_refs`; the flat edges `flat_view_side_edge`: each side face laid flat with the wall it closes; was nothing) | = (fixed 11-18) |
| Flange's flip (live 11-17 sm-feel-1117) | the opposite-direction arrow button at the right of the [Bend angle ▾] row; nothing in the graphics | the same (a flip after a row joins it) | = |
| Bend relief / Corner boxes hover (live 11-17 sm-feel-1117) | a rip's side face filled orange, rim / bend edges, a bend end's corner as an orange disc; the broad faces, planes never | the same (`SM_CORNER` takes planar faces, the walls' faces muted as Flange's box; was vertices and edges only) | = (fixed 11-18) |
| Type Rip → Bend that can't unfold (live 11-17 sm-feel-1117) | "Modify joint 1" added, the joint a bend (the corner shown bent), the yellow toast "Sheet metal model cannot be unfolded.", the flat view blank | the same (the host's unfold: a wall a second bend path places elsewhere (`Unfolded::clashes`) means no flat, `cannot_unfold`, the feature's warning SHEET_METAL_COULD_NOT_UNFOLD, listed as failed as live's (red, "did not regenerate properly", live 11-18 sm-rip-1118 (a)); a consistent loop, a cut splitting the plate between two flanges as qa4 S1, still unfolds; was a flat with the loop cut and no message). live2 read the feature as red: ours shows the warning (std's defineFeature rolls an ERROR back, so the bend wouldn't stay; hole.fs reads this status as a warning) | = (fixed 11-18; the row's colour to recheck) |
| Corner / Bend relief with a rip's side face picked (live 11-18 sm-rip-1118 (b)) | taken as the rip's edge, chip "Edge of Sheet metal model 1", ✓ enabled; the feature fails "Sheet metal corner not found." / "Selection is not a bend relief." | the same (the face's long edge goes in, `side_face_edge`) | part-studio-ui `a_rips_side_face_in_corner_or_bend_relief_is_its_edge_and_fails_as_lives` | = |
| The flat view | its own camera: the wheel zooms it alone | the same | = |
| The flat view's start | looking straight down (Top) | the same | = |
| A click inside a bend's zone in the flat view | selects that bend in both views and its Bends row | only the centre line (5 px) took a click, else the whole flat face; now the bend's face, line and row (`FlatViewEvent::BendZone`, as Select other's "Face of …") | = (fixed) |
| A bend zone hovered in the flat view | lights that bend in both views rgb(255, 198, 133), not its table row; on the dashed centre line nothing (sheetmetal-gaps2) | lit nothing (only the flat face's outline); now as live (`FlatViewEvent::BendHover`) | = (fixed) |
| Not yet in the matrix | the panel's open time (0.9–1.4 s live on a software GPU), the flat view re-fitting, its bend lines (rgb(47,47,47), dashed centre), the Make joint / Corner / Bend relief picks, Tab filling its fields from the sketch; live sheetmetal-gaps2: flat bends' tangent lines solid 1 px, the centre line dashed 10 / 10 / 5 / 10 px at every zoom (ours now `LineSegment::CENTER_LINE`, was the 16 px dash-dot); a click selects the row (frame rgb(22, 81, 176)), the zone filled rgb(214, 151, 30) with an rgb(255, 169, 10) outline (ours the selection colour) | – | – |

## Sketch tools (matrix)

live2's sketchtools.json (11-13 09:12, Sketch 2 on Top of a block copy). part-studio-ui
`sketchtools::the_sketch_tools_matrix_matches_live` (T1, no GPU); Search tools' ranking through
`noshape_ops::tool_search::studio_rank` over the toolbar's feature types.

**Matched: 18 / 18** (11-13 19:30 UTC, 17 / 18 at 14:14 UTC; 10 / 10 at the first run, then 8 rows added: 6 / 8 matched, 1 fixed).

| Row | Live | Ours | Status |
|---|---|---|---|
| Search "fil" | Fillet, Fill, Finish flex PCB model, Finish sheet metal model, 3D fit spline, Modify fillet | the same | = |
| Search fillet / chmf / lin pat / ext / sk / xyz | Fillet, Modify fillet; Chamfer; Linear pattern; Extrude, External thread; Sketch; nothing | the same | = |
| Line chains | each click after the second continues from the last end | the same | = |
| Circle stays | two circles without re-picking the tool | the same | = |
| One Esc mid-chain | exits the tool, the sketch stays open | the same | = |
| Space mid-chain | nothing; the chain continues | the same | = |
| Enter mid-chain | the length box becomes a driving dimension on the segment; the chain continues | the same | = |
| The menu mid-chain | Escape line, Confirm Sketch 1, …; the tool stays | the same | = |
| Esc with that menu open | sketch/405–408: the first Esc exits the tool, the menu stays, a second closes it (live2's earlier note read otherwise: REQUESTS 12:33 answered, sketch/405–408 stands) | the same as sketch/405–408 | = |
| Shift+F | the sketch fillet | the same | = |
| Trim, a click | removes the piece between the crossings | the same | = |
| Trim, hover | the piece up to the nearest crossings lit tan, orange dots at its ends | the same | = |
| Trim, hover reach (live2 sktools-1118) | the piece lights tan rgb(214, 189, 149) with the pointer 3–6 px from it, not at 7; the other piece never | the piece to 6.5 px (`in_sketch_reach`, 7.5 for other tools), drawn `TRIM_PIECE` #D6BD95, its end dots orange; only the piece under the pointer | sketchtools_feel_tests "trim / hover reach" | = (fixed 11-18) |
| Trim, a drag | every piece the trail crosses goes; one that nothing crosses any more goes whole (tr0) | the same | = |
| Trim past a chain's corner (live sktools-1118, recheck b5b664aa) | a line passing ~1 px by a chain's corner, outside it or across it (0.1 mm = 0.6 px, crossing both segments 0.12 mm from the vertex), doesn't cross there: a click trims it up to its crossing with the next segment | the same (fixed 11-18: a curve passing within 1.5 px of a corner where two curves end doesn't cross them near it, `trim_near`; ours stopped at the corner when the line crossed it) | scene `a_trim_past_a_chains_corner_goes_to_the_next_crossing` | = |
| Extend, hover | the line lit, its nearer end marked; no extension yet (live 11-18 sketch-tools) | the same (the nearer end's dot, `nearer_line_end`) | = |
| Extend, a line's end picked | the click picks the nearer end (the line yellow-green); a light-blue extension follows the pointer along the line, shorter too when the pointer is back over it; past a crossing curve it stops on it (orange square), and the second click ends there, COINCIDENT, even 42 px beyond (live 11-18 sketch-tools t4-ext, t7) | the same (`extend_end`, `extend_target`); was: the curve, then a boundary curve's infinite line | = (fixed 11-18) |
| Tangent arc | always tangent: the pointer's path chooses nothing, the end point alone sets the arc; from a line's start it continues backwards; an end nearly in line gives a huge radius (R1575.9 mm) (live 11-18) | the same (`Sketch::tangent_arc`) | = |
| Spline, Enter | nothing: the pending spline and the tool stay; Esc commits it (live 11-18) | the same (`enter_target` Nothing) | = |
| Sketch fillet, the corner's reach and two lines | the corner lights at 10 px (not 14); a click on a line selects it, a second line sharing a corner with it previews the fillet there (R5) (live 11-18) | the same (`corner_click`: 10 px, the two picks) | = |
| Offset | outward from a closed loop by default; a digit typed over the preview does nothing; Enter commits at 5 mm and opens the box "5 mm"; a 27 px drag of the arrow (5.08 mm) from 5 mm gives 10.1 mm, on 0.1 mm steps (live 11-18) | the same (`OffsetArrow { from }`, `drag_step`: the feature arrows' zoom rule, 0.1 mm at that scale); the drag took the pointer's distance from the curve, unstepped | = (fixed 11-18) |
| Text | two clicks (corners), then its dialog with "Default text" | the same | = |
| Search tools in a sketch | the sketch tools (Offset o, Linear / Circular pattern, Mirror, Text, Insert image, Trim, Extend) | the same | = |
| Sketch fillet, a click on a corner | a preview, nothing made; Esc cancels | the same | = |
| Sketch fillet, a drag from the corner | made on release (arc, tangents, radius; its radius box opens) | only previewed (a second click made it); now made on release (`SketchEditor::corner_pressed`) | = (fixed) |
| Sketch fillet, the radius from the drag (live2 sktools-1118) | the arc passes through the pointer: R = the distance from the corner along the bisector / (√2 − 1) at a right angle (20 px at 0.162 mm/px → R 8.19759, 40 px → 15.93494), no rounding; too large: nothing made, the bubble "The current fillet radius produces invalid geometry." | the arc's middle follows the pointer along the bisector: R = d / (1 / cos(θ/2) − 1), √2 − 1 at a right angle, unrounded; too large: red preview, released nothing made and that message | sketch_mode `a_default_radius_too_large_for_the_corner_previews_red`, `fillet_overdrag_turns_red_and_drags_back` | = |
| Insert image: "Insert an image", Current document \| Other documents \| Libraries, Libraries open; after the pick two clicks set opposite corners of a box with the image's aspect (1715) | = | sketch tools matrix "insert image / its dialog, then a box at the image's aspect" |
| Insert image, Libraries: a text typed in the search box (live insert-image-libraries-1127, live2 hm1222-libsearch; the list as the Form picker's, psui 2512, the same picker) | the box was drawn, typing did nothing; now the matches by name, Type or library over the selects, 55 px rows, a click or Enter goes to the image, the text stays; since 12-22 as measured: 200 px of rows right under the box, names #666666, the second line at half opacity, the active row #1651b0, Down and Up move it, Escape closes the list and keeps the text | sketch tools matrix "insert image / the library's search" | ≠ → = (psui 12-22; live's own list asked, MATRIX-OPEN-ROWS 4) |
| Endings and switches (live sketch-tools-1123 INDEX "Endings", 13 rows, 11-24): one Esc discards a pending arc / ellipse / polygon / conic and exits; Enter does nothing for arcs, Mirror, Use and a pattern with a seed; one Esc turns Use off and keeps everything; a double-click is a 3 point arc's last click; a tangent arc needs an end; arcs, ellipse, polygon (on Enter) and conic stay on after a commit; the tool button or l mid-draw keeps nothing (spline, fillet); a fillet's double-click commits nothing; Text's ✓ commits and turns Text off; a digit mid-draw opens no box; the menu heads "Escape tangent arc" / "Escape center point arc" / "Escape mirror" | = (the polygon row first had no Enter) | sketch tools matrix rows of the same names |
| Pattern labels: look | sketch-gaps2 / 3: near-black 16 px regular text on opaque canvas-colour boxes, the "3x" box ~30 × 28 px, the spacing's ~30 × 26 px, no border | the same (`pattern_label_box`) | psui `pattern_labels_pick_on_a_click_and_open_on_a_double_click_as_live` (box sizes) | = |
| Pattern labels: click | 11-04 manipulators, sketch-feel-1125: hover a tan tile (213,189,158), a click selects the label (orange tile 213,163,100, kept), a double-click opens its 100 × 26 box ("3" → 15 + Enter → "15x") | a single click opened the box, no hover or selected colour; now as live (`pattern_label_clicked`; tiles 4 units off, set to sketch-feel-1125) | the same T1 | = (fixed) |
| Pattern labels: the second direction's "1x" | sketch-feel-1125 (and 11-04, sketch/136): the second direction's arrow and "1x" shown by default (sketch-gaps2's "none" superseded) | "1x" shown | sketch-feel-1125 | = |
| Pattern labels: placement | live sketch-gaps2 / 3: pattern labels near-black 16 px regular on opaque canvas-colour boxes (30 × 28 "3x", 30 × 26 the spacing), placed ~100 px off at the zoom the tool started at and then fixed in the model (the spacing dimension 99.8 px to the side, "3x" (+97, +99.8) px from the 2nd instance, a 1 px leader to it, no arrowhead), a circular "3x" 0.4 × the seed's radius beyond the seed; live sketch-gaps4: the circular handle arc at 1.2 × the radius from the seed to the last instance with its open arrow ~20 px on, and below 360° an angle dimension (black arc with filled arrowheads at 1.4 × the radius, blue rays to the handle arc, black extension lines, its text "180°" ~0.64 of the way along: one take), none at 360° ; live sketch-gaps5: the pattern runs clockwise (closed 3x: the arc's end on the first instance after the seed, 240° round; open 4x at 180°: 78.69°, 18.69°, −41.31°, −101.31°), the arrow drags in 5° steps and can't turn it the other way (back onto the seed it closes) (ours the same since 11-16: `pattern_count_labels_sit_where_live_puts_them`, `circular_handle_arc`, `circular_way`; was counter-clockwise, a dashed arc 18 px out, the angle 34 px out at mid-span) | – | – |
| Text: the box | sketch/132: a dash-dot light-blue rectangle with its 4 corner points, no text while the dialog is open | the same | scene `the_text_box_is_drawn_without_its_text_while_the_dialog_is_open` | = |
| Text: the dialog | dom/dialog-sketch-text: 404 × 249 px; the 218 × 26 font select (Open Sans, 32 fonts), B / I / Flip horizontal / Flip vertical 6 px apart from 254 px, all #1651b0; a 47 px grey preview, the 93 px edit box, "12/250 characters" 2 px under it | the flips grey and 10 px apart (B to I 4 px), the counter row 2 px high; now as live | psui `the_text_dialog_is_laid_out_as_live` | = (fixed) |
| Search tools: Recently used, the info box | behaviours 4.9: empty, a bold "Recently used" over the tools used last, newest first, the first row highlighted; the right pane its icon, bold name and description | the same | sketch tools matrix "search / Recently used and the info box" | = |
| Search tools: Recently used in a sketch | sketch-feel-1125: "fil", Enter (Fillet), Esc, Alt+C again: no "Recently used", only "Start typing to search tools", after a toolbar tool too | none (a sketch's empty search lists nothing) | sketch tools matrix "search / no Recently used in a sketch" | = |

## Editing (matrix)

live2's editing.json (11-13 09:27). part-studio-ui `editing::the_editing_matrix_matches_live` (T1, no GPU; outside a
dialog the workspace takes Ctrl+Z, so the document's own undo stands in for it there).

**Matched: 9 / 9** (11-13 14:14 UTC; nothing to fix).

| Row | Live | Ours | Status |
|---|---|---|---|
| Undo in a sketch | one step per chained segment (3 undos for 3) | the same | = |
| Undo a rectangle | one step (4 lines and their constraints) | the same | = |
| After ✓ | one undo removes the whole sketch feature, redo brings it back | the same | = |
| Ctrl+C / Ctrl+V of a feature | nothing (no feature, dialog or toast) | the same | = |
| Delete a sketch another feature uses | no warning; the extrude turns red, Parts (0) | the same | = |
| Delete a part | "Delete part 1" (behaviours 1.12: its dialog opens pre-filled) | the same | = |
| Y / Shift+Y with nothing selected or under the pointer | nothing (Shift+Y isn't "show all") | the same | = |
| Sketch Ctrl+C, Ctrl+V | the copy's centre under the pointer at once, selected; one undo removes it | the same | = |
| Eye icons | a row's eye toggles it (Part 1 hidden, shown; a hidden sketch shown); the selection stays | the same | = |
| A hidden sketch's row at rest (live errors-1118 list.png) | no icon at its right end; the eye shows while the row is hovered | a crossed-out eye on every hidden sketch's row at rest; now hover-only as a shown one's | = (fixed) |
| A long tooltip (live errors-1118 tip-chamfer-full) | at most 400 px wide, wrapped: "Chamfer too big did not regenerate properly: Failed to chamfer / selections." 400 × 44 (12 px, 18 px lines, weight 500, 4 px padding, #333 on #D0DBE5) | one line however long; now wraps at 400 px (`PlacedTooltip`) | = (fixed) |
| Sketch Ctrl+C / Ctrl+V of a rectangle (live2 11-18 keys-1118) | the copy at once, its bounding box's centre on the pointer, selected, Transform on with its triad on the lowest-left corner; it doesn't follow the pointer (superseded by feel-cov-1120 R6: it follows); its constraints come along (4 coincidents → 8); no toast; Ctrl+A selects nothing | the same (`paste_clipboard`, `Sketch::extract`; no Ctrl+A binding) | scene `copy_paste_selection` | = |
| Not yet in the matrix | the toolbar's Undo tooltip (always "Undo (cmd+z/ctrl+z)": ours the same), undo in a feature dialog (an existing test), the paste's 2D triad and kept constraints, the assembly rows (asm's); live editing-gaps2: a sketch paste lands at once centred on the pointer (an arc by its centre of mass along its length, wherever it was picked, 4 of 4 within 0.15 px: live2 hm1222-arcpaste, `a_pasted_arc_has_its_centre_of_mass_on_the_pointer`), keeps every constraint wholly inside the copy (dimensions too), drops those to entities left out; live editing-gaps3 (the client's triad): the 2D manipulator (paste and Transform alike) sits on the selection's lowest key point (curve ends, centres; the leftmost of equals), grey double outlines, screen-sized: X / Y arrow heads 68–96 px out (move along that axis), the square 20–45 px (move freely), the rotation ring 108 px out on X with two ticks (rotate about the anchor, an angle box), the scale head from (60, 60) px, 30 long (scale, a factor box); the ring at the anchor moves the triad only (ours the same since 11-16: `transform_triad_sits_and_moves_as_live`; was the bbox centre, a 14 px square, rotate 70 px, scale 45 px, no arrows; the agent API's `sketch_transform` pivot defaults to the same anchor). live editing-gaps4: the rotation and scale show in Onshape's quantity input (75 × 26 px, white, blue frame, 13.33 px text right-aligned: "20 deg" in whole degrees, the factor to 8 decimals), rotate's off the pointer while dragging then off the anchor, scale's left where its drag ended; both stay, their text selected for typing; a double click on the ring or the head does nothing (ours the same since 11-16: `XF_*_BOX_*`, `xf_released`; one take each). Not checked: an arc copy's paste offset (live: centre at pointer + (−2.3, −4.2) mm, unresolved) | – | – |

## Dialogs (matrix)

live2's dialogs.json (11-13 05:40–07:25; rules read from the client bundle). part-studio-ui
`dialogs::the_dialogs_matrix_matches_live` (T1, no GPU) on the block start, and `manipulators::snap_tests`.

**Matched: 33 / 33** (11-18 21:28 UTC: live dialogs-1118 Tab orders =, Esc after Tab-out fixed; 31 / 31 at 11-18 02:17 UTC: live2 parts-list-1118 and dialog-keys-1118 rows, 2 fixed; 23 / 23 at 11-17 22:59 UTC).

| Row | Live | Ours | Status |
|---|---|---|---|
| Which features have a manipulator | Extrude one arrow; Chamfer, Shell none | the same | = |
| Handles beyond Extrude (live manip-1118b, 11-18 17:33) | Fillet: a small white-outlined arrow (~17–19 px, live b3w 11-21) from the edge's middle into the material; Move face, Offset surface: an arrow up from the face centre; Chamfer, Shell: none; Draft: none with only the neutral plane picked | Fillet an outlined arrow at 0.8 × Extrude's size from the handle's point (where the round meets the faces' bisector, std addFilletControlManipulator) along the bisector into the material (11-21; was an upright triangle); Move face / Offset surface arrows; Chamfer, Shell none | = (fixed) |
| Fillet's handle drag | the radius (√2 + 1) × the pointer's offset along the inward bisector, the offset stepped to the length step (0.1 mm in iso: 28.97056 = 2.41421 × 12.0, live manip-drag-1124; one preview per move, one on release), a ~5 px dead zone, no value box; toward the edge no less than 0.02414 mm (std BLEND_BOUNDS 0.01 mm of offset); Ctrl+Z in the dialog doesn't undo a drag | the offset stepped, the radius to 5 decimals, the same floor (`fillet` in the arrow drag), the 5 px dead zone (dialogs matrix "manipulators / Fillet's handle steps its bisector offset, not the radius") | = |
| Fillet's handle clicked (no drag) | blue on hover; nothing changes, no field is focused, the focus leaves the dialog (live walk6-4c) | the same; was: Radius focused (qa FEEL-FILLET-ARROW-CLICK) | dialogs matrix "manipulators / a plain click on Fillet's arrow changes nothing and focuses no field" | = (fixed 11-21) |
| Fillet's handle dragged toward the edge | the radius falls, no less than 0.02414 mm (live manip-1118b); the Radius field focused with its text selected from the drag's start and after (manip-feel-1122 F1) | the same; was: it grew either way (qa FEEL-FILLET-ARROW-DRAG; the rate per px waits on live); the focus left where it was, so the field showed 3 decimals (qa FEEL-MANIP-DRAG-DECIMALS, fixed 11-22) | dialogs matrix "manipulators / Fillet's handle dragged toward the edge shrinks the radius" | = (direction fixed 11-21) |
| Transform › Rotate with Axis empty (live fields-list-1122 fields-rotate) | the Entities chip stays grey (#666): the error names std evAxis's own field, so no entry turns red | the same (11-22; was: the chip red, our error named no field: qa FEEL-TRANSFORM-CHIP-RED) | model features_a transform (faulty "axis") | = |
| Hovering a feature's preview | lights what the model before the feature has there: nothing on the preview's own faces or a changed face beyond where it was; the block's front face below lights (live walk6-2) | the same; was: the merged front face outlined over the preview (qa FEEL-PREVIEW-HOVER-LIT) | hover matrix `an_extrudes_preview_face_lights_nothing` | = (fixed 11-21) |
| Shell's removed face clicked again | resting there lights nothing new; the click takes it out of the field (title red, solid preview; live walk6-3) | the same (a CPU ray against the model before the Shell); was: nothing happened (qa FEEL-SHELL-RECLICK-REMOVED-FACE) | hover matrix `a_shells_removed_face_clicked_again_leaves_the_field` | = (fixed 11-21) |
| The sketch's own plane right-clicked (sketch edit) | unlit at rest; the plane's menu (Confirm, Hide Top plane …, View normal to sketch plane), Escape line first with Line on; the plane lit under the menu (live qa walk 5, ctx-menus-1117 sk-empty) | the same; was: the empty-space menu (qa MENU-SK-SKETCH-PLANE) | hover matrix `the_sketchs_own_plane_right_clicked_gives_its_menu` | = (fixed 11-21) |
| A length arrow's drag start | nothing for the first 2–3 px, at 3–4 px the value jumps to the full distance from the press, no motion lost (live feel/dialogs.json 11-13) | the same: 3 px (`ARROW_DEAD_PX`, built-in and custom features' arrows); was: a 2 px drag set 25 → 25.6 mm (qa FEEL-MANIP-DEAD-ZONE) | dialogs matrix "manipulators / an arrow drag does nothing for 3 px, then takes the full distance" | = (fixed 11-21) |
| The preview while an arrow is dragged | follows the drag (a request every 0.35–0.55 s, the last ≤ 0.25 s after the pointer stops; live feel/dialogs.json 11-13) | the same: each move regenerates, the newest wins; was: a new Extrude's preview kept its 25 mm box under the dragged end cap (the field's applied text stayed the opening value; qa FEEL-EXTRUDE-DRAG-PREVIEW) | dialogs matrix "manipulators / a new Extrude's preview follows its dragged arrow" | = (fixed 11-21) |
| Offset surface's arrow | the length step rule (4 → 18.2 mm over 40 px, 0.1 mm steps), no value box | the length step rule | = |
| A feature dialog closing (live section-1118, rAF-polled) | 62–102 ms after Esc or Enter with the keyboard outside a field, 71–82 ms after Esc following an edit | the next frame | = (faster) |
| The Section view dialog's place (live 10-27 and section-1118) | (396, 179), 220 wide: 150 px right of and 100 px below the feature dialogs' (246, 79) | was at the feature dialogs' spot; now there (measure_feel_tests `the_section_dialog_opens_right_of_and_below_the_feature_dialogs_spot`) | = (fixed) |
| Dragging the section arrow's head | nothing for 5 px; from 10 px a 75 × 26 value box 22–30 px right of and 32–39 px below the pointer, focused, its text selected, 0.1 mm steps; the arrow blue; after release the box stays focused and selected | the box was there from the press, 40 px right of and 25 above the rotate glyph; now 5 px dead zone, the box from the first move past it at the head + (26, 35) (a ring drag's by the glyph as live asm/2370) | = (the arrow's blue: live sv-drag's shaft core (44, 97, 163) is our dragged #2c61a3; GPUI `another_section_planes_arrow_drags_it` checks it is drawn as dragged mid-drag) |
| An arrow's grab reach | within 14 px across (16 no), from 4 px behind its base to its tip, nothing past the tip | 8 px of the shaft or 14 px round the tip (past it too); now live's (`Viewport::manipulator_index_at`) | = (fixed) |
| The arrow | shaft 30 + head 30 px, head radius 10 | shaft 29; now 30 | = (fixed) |
| A dragged length's step | 10^(round(log10(100 px in the unit)) − 2) of the unit at the arrow (0.1 mm at 0.25 mm/px, 1 mm from 0.316); Shift: free | always 0.1 mm / 0.01 in, Shift ignored; now live's (`manipulators::linear_step`, our own and std arrows) | = (fixed) |
| A dragged angle's step | 5° within 2° up to a 573 px radius, 1° up to 2865 px, then 0.1°; free between; Shift: free | always 5° within 2°; now by radius (the finer windows divided by 1 + level / 3: REQUESTS 12:48 answered) | = (fixed) |
| Properties on opening | no field has the keyboard (live's recordings: a div / ul); typing does nothing | Name focused; now the modal itself (`MetaForm::focus`), document keys still off behind it | = (fixed) |
| A selected entity clicked again | leaves the field (in, out, in) | the same; a consumed edge keeps a pick-only line under the preview (`builder::add_consumed_edge_picks`): it had none once the preview was built | = (fixed) |
| Enter on a retyped, unchanged value | an undo step all the same ("5" over "5 mm": Undo turns on; live external-thread-new-edit-reedit, move-face-tool) | the same (`DraftHistory::step_unchanged`); was no step | = (fixed; ui-parity) |
| A picked array's entries (Fill's Edges, Fillet's variable Vertices) | a row each: chevron, "[Position] Edge of Extrude 1", ×, its fields inside, open at first; a title or chevron click folds it; with COLLAPSE_ARRAY_ITEMS (Constrained surface, Loft) folded at first (live2 11-14, feel/fill-rows.png, array-rows-var-fillet-constrained.png) | the same (was a chip row in the field and the fields under it); the recorder reads each open entry's fields | = (fixed; ui-parity fill-new-edit-reedit) |
| Esc in a value field | the first discards the typed value and leaves the field, the dialog stays; a second cancels | the same | = |
| Enter with the keyboard outside a field | commits the dialog | the same | = |
| Typing in a value field | no preview while typing (none 3 s on); Enter, Tab or leaving the field sends it | the same | = |
| A click on Extrude's arrow | flips the direction (the field keeps 27 mm) and regenerates | only a direction-only arrow flipped; a length arrow's click focused its field; now it flips (`manipulators`, a release with no move) | = (fixed) |
| A field's row hovered | its entity lit yellow-green (#f2ff80) while hovered, cleared on leaving (a consumed edge too) | the same | = |
| A field's row clicked (not its ×) | the field keeps its entities | the same | = |
| Tab from Fillet's Radius | Radius's ± button, then Asymmetric, Partial, Variable, Allow edge overflow, Smooth fillet corners; selection fields and dropdowns skipped | the same | = |
| Tab with the unit list open ("6 mm" typed), then ✓ | Tab applies the field and moves on (cs62-tolerance 12-01: "1 mm" + Tab focuses the next control); ✓ then commits (behaviours "Tab, then ✓ commits") | Tab took the entry only: ✓ then applied the value and left the dialog open (qa's hat15 fillet edit); then it applied but kept the keyboard; now it moves on (psui 12-02) | = (fixed) |
| Properties' Enter and Esc | do nothing (no apply, no close) | the same | = |
| Properties' Tab order | Name, Description, Part number, Revision, Vendor, Project, Product line, Title 1–3, Not revision managed, Exclude from all BOMs | Tab stayed in Description (indented it) and the checkboxes took no Tab; now live's order (Description passes Tab on, the two checkboxes are Tab stops) | = (fixed) |
| Appearance on opening | 220 × 400 at the graphics area's bottom left; hex focused and selected, uppercase without '#'; A "1.00" | the same | = |
| Appearance colour picking (live2 mass-appear-1118) | Palette: 18 px swatches, a click recolours the part at once (hex "FF0000"), ✓ keeps it; Custom: a 152 px saturation / value square and a 50 px hue strip: a press alone changes nothing, a drag updates the hex and recolours the part live, a hue click keeps saturation / value; Esc reverts the part exactly | the same (a press in the square set the colour: now only a drag does; sketch_ui_tests::the_appearance_mixer_changes_on_a_drag_not_a_press, the_appearance_editor_commits_as_you_type) | = (fixed 11-18) |
| Material on opening | 280 × 368 at the graphics area's bottom; nothing picked ('- None -') | the same | = |
| Material: a picked row | the list closes, the search keeps the keyboard with its text cleared; typing opens the list again; "No material assigned" stays under the open list (material-search-acetal-ok, material-library-pick-abs-cancel) | the keyboard went nowhere and the line hid while the list was open; now as live (the search stays in the tree, unseen) | = (fixed) |
| Material's search and Esc | filters as you type ("steel": 38 rows; live's read counted its highlighted first row twice), the first highlighted; Esc closes the list only, a second Esc the dialog | the second Esc did nothing (the keyboard was left on the closed list's search); now it cancels | = (fixed) |
| Material keys (live2 parts-list-1118 f2-f4) | "alum": Down from Alumina Oxide to Aluminum, Enter picks it, the part's look unchanged; Esc then closes the dialog unapplied | Esc after a pick did nothing (the keyboard on the closed list's hidden search); now it cancels | = (fixed) |
| Add appearance to face… (live2 parts-list-1118 e1-e4) | "Face appearance 1", 220 × 401 in the feature dialogs' place; "Faces or features" with the chip "Face of Extrude 2" and its ×; a swatch recolours only that face at once; ✓ keeps it, no feature row | 431 px at the graphics' bottom left, "1 face" in the field; now as live | = (fixed) |
| Keyboard on opening (live2 dialog-keys-1118) | a new Extrude / Fillet and an edited Extrude focus their first selection field | the same | = (new) |
| Tab from Depth (live2 dialog-keys-1118 b1) | ± → Direction → Starting offset → Symmetric → Draft → Second end position → help → out of the dialog; End type, the selection field, the tabs and ✓ / ✗ skipped; Shift+Tab back | the same | = (new) |
| Tab orders of the other dialogs (live dialogs-1118 batches 1–3) | from the first number field: Chamfer Distance → ± → Tangent propagation → help; Shell thickness → its flip arrow → help; Hole's size → ± → Start plane → Termination (dropdowns are stops) → flip → depth → ± → tip angle → help; Revolve (Full revolve off) angle → ± → Symmetric → Second end position → help; Linear Distance → Instance count → flip → Centered → Second direction → Skip instances → help; Circular Angle → Instance count → flip → Equal spacing → Centered → Skip instances → help; then out | the same | = (new) |
| Esc after Tab has left the dialog (live dialogs-1118 batch 3) | does nothing (twice); a click on empty graphics, then Esc, cancels | Esc cancelled it; now the dialog remembers Tab took the keyboard out (`tabbed_out`) and Esc leaves it open until a press in the graphics or the keyboard is back in it | = (fixed; qa 23:2x on green df6be9b62, vibex8: Extrude, Tab out past help, Esc ×2 leaves it open, a click on empty graphics + Esc cancels) |
| Space, dropdown keys, Ctrl+Enter (live2 dialog-keys-1118 c1-c3) | Space toggles a focused checkbox; End type clicked: a focused search box, Down moves the highlight, Esc closes it unchanged; Ctrl+Enter in a field is Enter | the same | = (new) |
| An empty click with a box active | the box's entries and the dialog stay as they are (no deselect, no close; live feature-dialogs-1117) | the same | = |
| Radius focused, an edge clicked | the Entities box stays active: the edge is added and the keyboard leaves Radius | the same | = |
| Boolean Subtract | picks stay in Tools (no auto-advance to Targets); a click on Targets makes it active | the same | = |
| What lights while a box is active (GPU, real pointer: `feel::a_dialogs_active_box_filters_what_lights`) | Extrude: an edge lights the face beside it; Fillet / Chamfer: a vertex an edge at it; Boolean: a face the whole part; a plane's empty spot nothing | the same (the field's pick filter, `highlighted_hover`'s part for a parts box) | = |
| Edit curve reopened, its sketch line taken out by the chip's x, then the sketch's circle clicked (live ec116-reedit-swap s18-s22) | the circle is taken, the feature is ok | the same (nothing was drawn to click once the field was empty; `a_reopened_edit_curve_takes_another_sketch_curve`) | ≠ → = (psui 12-22) |
| Delete part reopened on Part 5, Part 9 picked too (live dp120-reedit-add s17) | the chip reads Part 9, as before the feature | the same (was Part 8, its name after; `a_reopened_delete_part_names_parts_as_before_it`) | ≠ → = (psui 12-22) |
| Bridging curve, an edge's middle clicked for a side (live cv50-bridging-spline-to-corner s16) | the Edge point is taken as a point; Match tangent: "Select a single edge or face for tangency matching." | the same (the point was lost; `a_bridging_curve_takes_an_edges_midpoint_as_a_point`) | ≠ → = (psui 12-22) |
| Not yet in the matrix | no snap to geometry, no value box while dragging;  the Appearance palette's swatch grid and the Material picker's rows (look); Appearance's keys are in `sketch_ui_tests` (escape / Tab / Enter); live dialogs-gaps2 (11-16): the Depth arrow moves from 4 px with the full displacement (its readout updates every ~3 px, so the first tick may be the throttle; ours from 3 px), sideways drags nothing, no value box, no snap to geometry, preview cadence host-bound (450–850 ms there) | – | – |

## Fields (matrix)

live2's fields.json "numericFields" (11-13 10:07, Extrude 1's Depth and Draft angle). part-studio-ui
`fields::the_fields_matrix_matches_live` (T1, no GPU) on the block start.

**Matched: 18 / 18** (12-02 04:0x UTC: Tab after a whole unit ("1 mm", live cs62-tolerance) moves on, fixed; 17 / 17 at 11-18 02:17 UTC: live2 dialog-keys-1118 rows, all as ours; 14 / 14 at 11-16 00:47 UTC: live's fields-gaps rows added (wheel, Tab after a bare "#", Create variable's place), 2 fixed; 11 / 11 at 11-15 20:35 UTC with the open list row; 10 / 10 at 20:06 UTC with the right press row; 9 / 9 at 11-14 00:33 UTC; 6 / 9 at the first run).

| Row | Live | Ours | Status |
|---|---|---|---|
| Enter | the expression, a bare one wrapped with the field's unit: "10+5" → "(10+5) mm", "10.123456" → "10.123456 mm"; "1 in" stays | the same | = |
| Blurred | the value in the document unit, 3 decimals: "15 mm", "25.4 mm", "10.123 mm" | the same | = |
| Refocused | the typed expression again | the same | = |
| Invalid ("abc" + Enter) | pink, the text kept, the title red, ✓ disabled | the same | = |
| Negative length | "-5" → "-5 mm", accepted | the same | = |
| Rejected values per feature (live field-errors-1124) | as "abc": Fillet Radius 0, −2, 0.001 mm, "5 deg"; Chamfer Distance and Shell thickness 0, −2, "5 deg" (Shell 20 mm: field fine, the feature fails, ✓ enabled); Linear pattern Distance −3, "5 deg" (0 accepted), count 0, −3, 2.5, "5 deg" (1 accepted); Circular pattern Angle none of 0, −90, 400 deg, count 0, −90, 2.5, "5 mm"; a rejected field stays so while the next value is typed, until its Enter | the same (feature_fields_reject_what_live_rejects) | = |
| Angle | "5" → "5 deg"; "-5" → "-5 deg", pink | "-5" stayed bare (an out-of-range value was left as typed whole); now the unit too | = (fixed) |
| Arrow keys | Up +1 unit, Down −1, Shift+Up +10, Alt+Up as Up | Alt+Up did nothing (the text field's own Alt move); now a step | = (fixed) |
| Autocomplete | "1 m": m, max( x , y ), min( x , y ), mm; "1 i": in, isInteger( x ) | the same (its rows as drawn) | = |
| Autocomplete's Esc | closes the list only | the same | = |
| Right press (live2 11-15, dialog-number-rclick-menu) | no menu, Chrome's or Onshape's; the field takes the keyboard, all selected; one Esc cancels the dialog | the input's Cut / Copy / Paste opened and took that Esc; now no menu | = (fixed) |
| Autocomplete open (lead P1 11-15; live2 ac-menu) | the "#" and "asin" lists overlay the rows below, which keep their rects; the list's top is the input's bottom, its right edge the input's; 5.25 px corners, no shadow, the rows fill the 1 px border | the rows below moved 2 px down (the list hung from a box in the field's column, which took its gap); the list was left-aligned, inset 1 px with square highlighted corners and a shadow; now as live | = (fixed) |
| Wheel over the focused field (live fields-gaps 11-16) | +1 mm per notch, −1 down, Shift ×10, Ctrl ×0.1 | the same | = |
| Tab after a bare "#" (live fields-gaps) | only New variable…, nothing highlighted (with a name typed, "#nope", it is highlighted: live extrude-depth-new-variable); Tab closes the list, the field keeps "#", the keyboard moves on | New variable… highlighted, Tab opened Create variable; now as live (`VarCompletion::highlighted`) | = (fixed) |
| Tab after a whole unit (live cs62-tolerance 12-01) | "1 mm" typed lists mm, highlighted; Tab keeps "1 mm", closes the list and moves to the next control (Optimize) | Tab took "mm" again and kept the keyboard in the field; now as live (`VarCompletion::changes`) | = (fixed) |
| Create variable's place (live fields-gaps) | top-left ~4 px right of the field's right end, top level with the field's | 107 px right of the field's left, 12 px above its top; now as live | = (fixed) |
| Arrow keys, more (live2 dialog-keys-1118) | Ctrl+Up +0.1; a committed "1 in" Up "26.4 mm" (a workspace unit, rewritten in it); typed text not yet Entered: arrows do nothing | the same | = (new) |
| "5+" (live2 dialog-keys-1118 a1-a2) | no error while typing; Enter: the box pink, the title red, so after blur too | the same | = (new) |
| An unknown variable (live2 dialog-keys-1118 a3) | "#zz" + Enter opens Create variable | the same | = (new) |
| Not yet in the matrix | Ctrl+Up ×0.1 (an existing test), the wheel over a focused field, the "#" list's New variable… and its popover, Tab taking the highlighted entry (live2 field-keys-1118 / chips-expr-1118: all measured, rows below) | – | – |

## Feedback (matrix, Part Studio rows)

live2's feedback.json (11-13 09:39, for psui and studios). part-studio-ui `feedback::the_feedback_matrix_matches_live`
(T1, no GPU; the row's tooltip read 500 ms after the pointer comes onto it).

**Matched: 9 / 9** (11-13 19:05 UTC, 8 / 8 at 17:09 UTC; 1 / 2 at the first run, then 6 rows added: 4 / 6 matched).

| Row | Live | Ours | Status |
|---|---|---|---|
| A failing feature's tooltip | "<Feature> did not regenerate properly: <message>", then "1 missing selection" | the same | = |
| A warning feature's tooltip | "Fillet 1", then "1 missing selection" | "Fillet 1 did not regenerate properly: 1 missing selection"; now live's | = (fixed) |
| A failing feature's row | an error row (rgb(170,37,45) name, red icon, warning overlay; the header's failures icon) | the same (state "error") | = |
| A warning's row | only lost selections: the name stays rgb(51,51,51), the icon's overlay only; no failures icon (one with a message of its own reads red, live L27) | red like an error; now black (`only_missing_selections`) | = (fixed) |
| A warning's dialog | the title black with no tooltip, no bubble or toast; the lost entry a grey italic "Edge of Chamfer 1" | the title red with "… did not regenerate properly: 1 missing selection" and a yellow bubble; now live's (`status_reads_red`) | = (fixed) |
| The red title's tooltip | "<Feature> did not regenerate properly: <message>" | the same | = |
| Fillet R100 on the block's vertical edge | builds (5 faces), no error (behaviours "blend (2986)": every radius up to R100) | the same | = |
| A failed preview | Fillet 100 mm on the block's top edge: the title red, the entry red and the field marked (live er391-fail-in-dialog s11, er391-fail-edit-fix), "… Failed to fillet selections." | regenerated "Ok" into a body with no faces: blend fixed it 11-13; the entry wasn't red, now it is for an error naming no field (`FeatureDialog::entry_failing`) | = (fixed) |
| A fillet too big: the round it tried | live errors-1123 fillet too-big (R20 on the block's top face) / concave corner (R12): the attempted fillet drawn as lit magenta (255, 0, 255) strips with magenta edges, the picks kept orange, the radius manipulator shown | red picks, no magenta, no manipulator; now each edge's ball strip in lit magenta (`ColoredDebug::Solid`), the picks orange, the arrow on a picked face's edge (qa ERR-FILLET-FAIL-PREVIEW) | = (fixed) |
| Its dialog | Sketch 1 deleted under Extrude 1: the title red, the lost region a red "Missing Face" entry, ✓ not disabled (an edge whose feature is only below reads "Edge of Extrude 1": live fillet-chip-edit-healthy-moment) | "Face of deleted feature"; now "Missing Face" | = (fixed) |
| Not yet in the matrix | a failed preview (live feedback-gaps 11-16, Shell 20 mm on the 10 mm block: every edge of the part red rgb(189, 48, 57) ~5 px, faces tinted (rgb(125, 106, 119) on the dark sides), the title red, the face chip and the feature row red, ✓ still enabled; ours the same since 11-16 (core's `FeatureState::error_parts` 601df0ac, `scene_builder::error_geometry(…, ghost: false)`: the part's shading under rgb(189,48,57) at 25 %, edges 5 px): top face (162,156,176) as live, front (124,107,120) vs (125,107,120); a Feature pattern's ghosts keep the dark 60 % style); the commit's working overlay (live first seen 1119 ms after ✓, polled every 40–150 ms; ours 1200 ms: within a frame or two, not changed without a finer measure); toasts (studios: success rgb(221,246,204), top centre, 5.1 s, no stacking, hover doesn't pause); empty states | – | – |

## Hover × selection state (matrix, USER P0 11-21; scored by qa)

What a hover looks like on top of a selection, the combinations the rows above test one state at a time. Live:
live/psui/hover-matrix-1121/ (capture started 11-21 16:39). A cell is a hover target (vertex, an edge's midpoint, an
edge away from it, a face, a plane, a sketch point / line / midpoint, a mate connector) × a selection state (nothing;
the target itself; its owner, e.g. the edge of a hovered point or the face of a hovered edge; something else) × a
context (Part Studio with no tool, sketch mode, a feature dialog's field, an assembly). qa scores each cell on the
real app (green build, Xvfb, one app): our screen at live's camera (the ui-parity replay with NOSHAPE_UI_SHOTS), the
same crop round the pointer after live's rest, compared by shape, size at 1x and sampled colours: = or ≠. psui fixes,
qa re-scores the cells on each land. Our crops: qa-scratch/hm/ (walk kit vibe2 ~/agents/qa-keep/walk3).

**Matched: 115 / 125** (11-24 10:5x on green a9107b3a9 (psui 6ca785d6d), qa-scratch/hm2/score-a910/sc8.txt, same 125 cells: assembly MC hover now within tolerance (navy 84 vs 51, at the edge), the other 10 unchanged; was 114 / 125 at (06:2x on green 31f1866d8, scored by script (colour classes, counts, 1x sizes; qa-scratch/hm2/score-31f1/sc7.txt, bin/): PS 26/26, sketch in PS 21/21, sketch edit 25/25, Line inference 2/5 (our 6 px #449CCD end dot at the pointer; live hides it), batch 3 11/15 (PS mate connector rim navy 81 px vs live 41: the crisp rim is llvmpipe without MSAA, FEEL-MC-LOOK), batch 4 16/20 (asm MC hovered rim 86 vs 51; move ring on a selected edge/vertex 18 px flat #6087BD vs live 20 px with #3D6A9B rims). Fixed since hmr2: Fillet field strip, asm MC selected, H/V inference glyph; none regressed. Before: 113 / 125 (00:2x on green 5e634b35e (psui b6812aae5), qa-scratch/hm2/hmr2-b + hmr2-ips, side by sides hm2/score-5e63/sbs: only batch 4 changed; the move manipulator's centre ring now draws over a selected edge / midpoint's band (white, blue when hovered) as live: 4 cells =; the mate connector's owner edges #CEA65C (were #FFC20E, live #DAB46B..#E9C177), its navy rim still ≠. Nit: a 1-2 px white notch inside the ring at 1 o'clock, live none). Earlier:  (21:4x on green a08754b16 (psui 613b06bb7), qa-scratch/hm2/hmr-b + hmr-ips, evidence hm2/score-a087/ev: 7 fixed (Fillet picked / picked hovered, origin x4 via the +x edge, Extrude and Plane field hover, Fastened vertex), 2 Line-tool cells re-scored ≠ for the end dot (112 if the lead accepts it), no regression in the 100. 01:0x: batch 4 12 / 20 on green 50772462b (asm's 8eb92415), cmp-b4asm. 23:3x: batch 3 4 / 15 on green 9f33d43 (psui's f411d924), qa-scratch/hm2/cmp-b3psui. 20:23: batch 5, other fields and the Dimension tool, 8 / 13 on green 6be52caf4. 20:18: batch 4, the assembly, 6 / 20 (live as2/, lane 4). 19:57: batch 2 50 / 51 on green 6be52caf4 (psui's ee4c1f6a); Part Studio 26 / 26 and batch 3 0 / 15 unchanged. Before, 39 / 92 at 18:51: Part Studio 26 / 26 on green 1118a1b6f (psui's 1e44717c), batch 3 0 / 15 there too; sketch tables pending their re-run. Before, 18:26: 28 / 77 on green 5b9feb71a; 4f2cb3ce's green adds the three midpoint approach cells (along the edge, from the
face, on a selected edge); batch 3 0 / 11 on 4f2cb3ce. Before psui's 1e44717c: Part Studio 18 / 26, sketch entities in the Part Studio 5 / 21,
in sketch edit 8 / 25, Line-tool inference 0 / 5). Ours: live's document (block 40×30×20 + Sketch 2: point (60,25), line (60,5)–(90,5),
arc c(75,15) r8 0.3..2.8 rad, circle c(100,20) r6), `f`, the same targets and states, a fresh app per cell; our fit matches live's camera
to the pixel (the point at (1261, 520), live (1262, 520)). 80×80 crops round the target (inference 120×120): qa-scratch/hm2/
b1-exact.png, b2-ps.png, b2-sk.png, inf-zoom.png, midapp.png (live / ours alternate); kit qa-scratch/hm2/gen2 (gen.py + midapp
cells, run.sh on vibe2, crop2.sh, mont.sh). Live's single-jump cells (the pointer set straight onto a midpoint: band + marker, the point never
lit) are not scored: a hand always arrives along a path, and every continuous path lights only the point (live, "Midpoint approach
paths"); scored with a stepped approach instead. Not scored: the model's edge lines (live ≈2 px #2A343A anti-aliased, ours 1 px
black), as ours draws at 1× MSAA on a software rasteriser by design.

Takes (live2 12-11 15:2x, lead: at least 3 per row): batches 1–5, the sketch entities in the Part Studio and in sketch edit, and the Line-tool
inference cells have **3 takes** (11-21 + live/psui/hover-matrix-1211/ r2, r3). r2 and r3 are alike to the pixel, and both equal 11-21
(highlight counts ±8 px, colours ±3), with two exceptions. Batch 1 was retaken on the `block` start (40×30×10), and in the assembly the
selected + hovered blue ring needs a free instance: a fixed one shows no manipulator, and the hover only preselects. The rows below
"Combined states" also have **3 takes** (live2 12-11 16:1x, r2 and r3): hover-combined-1125 groups 1–7 (30 cells; r2 = r3 = 11-25,
but 6-plainR-CF and 7-filletplain-E2 show the edge-midpoint disc of a pointer resting on a midpoint, not scored), asm-hover-combined-1126
(44 / 44 = 11-26), asm hover-list-1122 (18 / 18 = 11-22; a selected row's tooltip 104 vs 324 px, the highlight the same) and drag-feel-1122
(Free, Revolute, the Slider's vertical slide and the fixed part move as on 11-22; the ms not comparable, pointer moves took ~170 vs ~310 ms).

Part Studio, no tool (26 / 26 on 1118a1b6f, psui's 1e44717c):

| Target / state | Live | Ours | Status |
|---|---|---|---|
| vertex / none | — | — | = |
| vertex / hovered | 11 px translucent light-orange disc, edges show through | the same on 1118a1b6f | = |
| vertex / selected | the disc in orange #F6A612, edges through | the same on 1118a1b6f | = |
| vertex / selected + hovered | = selected | the same on 1118a1b6f | = |
| vertex / hovered, a face selected | = hovered | the same on 1118a1b6f | = |
| edge / none | — | — | = |
| edge / hovered (away from the midpoint) | 5 px band #FFC685 + a ≈7 px dark marker under the band | the same on 1118a1b6f | = |
| edge / selected | 5 px band #FFA90A | the same | = |
| edge / selected + hovered | = selected + the marker under the band | the same on 1118a1b6f | = |
| edge / hovered, a face selected | = hovered | the same on 1118a1b6f | = |
| midpoint / none | — | — | = |
| midpoint / approached (2 px steps from the top or front face; live any continuous path) | only the point lit: light-orange ring #F6C285 / #FFD8AC, the edge black, from 0.2 s | the same on 4f2cb3ce (b1-midapp-front) | = |
| midpoint / selected | yellow ring 12 px #F6BE15 / #FFD65B | the same | = |
| midpoint / selected + hovered | light-orange ring, no band | the same on 1118a1b6f | = |
| midpoint / arrived along the edge | light-orange ring within 150 ms, band goes | the same on 4f2cb3ce | = |
| midpoint / approached on a selected edge (along it, or from the face) | solid orange dot #FFB32E, soft halo, no outline | the same on 4f2cb3ce | = |
| face / none | — | the same | = |
| face / hovered | 2 px #FFC685 boundary, fill unchanged | the same | = |
| face / selected | fill #E4AA38 + 2 px #FFA90A boundary | the same | = |
| face / selected + hovered | = selected | the same | = |
| face / hovered, a face selected | = hovered | the same | = |
| plane / none | — | the same | = |
| plane / hovered | outline only | the same | = |
| plane / selected | fill #FACF7D, edge #FFA90A | the same | = |
| plane / selected + hovered | = selected | the same | = |
| plane / hovered, a face selected | = hovered | the same | = |

Sketch 2's entities in the Part Studio, sketch not edited (21 / 21 on 6be52caf4, psui's ee4c1f6a; the arc and the line midpoint hovered or hovered with the circle
selected are single-jump cells, not scored):

| Target / state | Live | Ours | Status |
|---|---|---|---|
| arc / none | grey arc | the same | = |
| arc / selected (click at its middle) | the midpoint selected: yellow ring | the same on 6be52caf4 | = |
| arc / selected + hovered | light-orange ring | the same on 6be52caf4 | = |
| line / none | grey line | the same | = |
| line / hovered | band, middle light #F2C694, + marker under it | the same on 6be52caf4 | = |
| line / selected | band #FDB124, middle #F2B034 | the same on 6be52caf4 | = |
| line / selected + hovered | = selected + marker | the same on 6be52caf4 | = |
| line / hovered, the circle selected | = hovered | the same on 6be52caf4 | = |
| line midpoint / none | — | the same | = |
| line midpoint / selected | yellow ring #F7C01D / #FFD65B | the same on 6be52caf4 | = |
| line midpoint / selected + hovered | light-orange ring #FFD8AC | the same on 6be52caf4 | = |
| point / none | grey ring | the same | = |
| point / hovered | 11 px translucent light-orange disc, the point's ring through (centre #FFD8AC) | the same on 6be52caf4 | = |
| point / selected | orange disc #FEB01E, centre #FFC458 | the same on 6be52caf4 | = |
| point / selected + hovered | = selected | the same on 6be52caf4 | = |
| point / hovered, the circle selected | = hovered | the same on 6be52caf4 | = |
| circle centre / none | grey dot #999A9B | the same on 6be52caf4 | = |
| circle centre / hovered | light-orange dot #FEC789 | #F8C488 | = |
| circle centre / selected | 11 px #FFA90A dot | the same on 6be52caf4 | = |
| circle centre / selected + hovered | = selected | the same on 6be52caf4 | = |
| circle centre / hovered, the circle selected | circle band light middle #EEAB2F | the same on 6be52caf4 | = |

Sketch edit (double-click Sketch 2; 25 / 25 on 6be52caf4):

| Target / state | Live | Ours | Status |
|---|---|---|---|
| arc / none | blue | the same | = |
| arc / hovered | #FFC685 band, the blue {n} through its middle #C89C96 | the same on 6be52caf4 | = |
| arc / selected | #FFA90A over blue, middle #C88536 | the same on 6be52caf4 | = |
| arc / selected + hovered | = selected | the same on 6be52caf4 | = |
| arc / hovered, the circle selected | = hovered | the same on 6be52caf4 | = |
| line / none | blue | the same | = |
| line / hovered | #FFC685 band, the blue {n} through its middle #C89C96 | the same on 6be52caf4 | = |
| line / selected | #FFA90A over blue, middle #C88536 | the same on 6be52caf4 | = |
| line / selected + hovered | = selected | the same on 6be52caf4 | = |
| line / hovered, the circle selected | = hovered | the same on 6be52caf4 | = |
| line midpoint / none | blue | the same | = |
| line midpoint / hovered | #FFC685 band, the blue {n} through its middle #C89C96 (no marker) | the same on 6be52caf4 | = |
| line midpoint / selected | #FFA90A over blue, middle #C88536 | the same on 6be52caf4 | = |
| line midpoint / selected + hovered | = selected | the same on 6be52caf4 | = |
| line midpoint / hovered, the circle selected | = hovered | the same on 6be52caf4 | = |
| point / none | blue ring | the same | = |
| point / hovered | light-orange disc, the blue ring through (#C59A99), centre #FFD8AC | the same on 6be52caf4 | = |
| point / selected | orange disc, ring through, centre #FFC558 | the same on 6be52caf4 | = |
| point / selected + hovered | = selected | the same on 6be52caf4 | = |
| point / hovered, the circle selected | = hovered | the same on 6be52caf4 | = |
| circle centre / none | blue dot | the same | = |
| circle centre / hovered | light-orange dot | the same | = |
| circle centre / selected | orange dot | the same | = |
| circle centre / selected + hovered | = selected | the same | = |
| circle centre / hovered, the circle selected | circle band, blue through (#CB8835) | the same on 6be52caf4 | = |

Line tool inference, sketch edit (4 / 5 on 6be52caf4; live sk/inference-*-at):

| Move | Live | Ours | Status |
|---|---|---|---|
| Line tool from (45,−10): horizontal, under the point | — glyph; length label in the sketch plane (slanted, small, above the line's middle) | the same on 6be52caf4 | = |
| … vertical | | glyph; label in the plane | the same on 6be52caf4 | = |
| … onto the line's midpoint | line lit #FFC685 + a #FFCC34 square lying in the sketch plane (a rhombus here) at the midpoint, -•- glyph | the same on 6be52caf4 | = (verified qa 11-24 23:0x, green 9db0ce9a2, gen2 inf-on-line / inf-mid-of-line / inf-on-point; was ≠ qa 21:4x a08754b16: our 6 px end dot on top; now at 32 % over the lit target, the_line_end_dot_lies_under_the_lit_target) |
| … onto the point | the point lit (light-orange disc) inside the in-plane #FFCC34 square; coincident cursor | the same on 6be52caf4 | = (verified qa 11-24 23:0x, green 9db0ce9a2, gen2 inf-on-line / inf-mid-of-line / inf-on-point; was ≠ qa 21:4x a08754b16: our 6 px end dot on top; now at 32 % over the lit target, the_line_end_dot_lies_under_the_lit_target) |
| … onto the line away from its midpoint | line lit, blue through; coincident cursor | line lit, but opaque: no blue through (#ECB78A / #FFC685; the hover and selection bands elsewhere now blend as live) | = (verified qa 11-24 23:0x, green 9db0ce9a2: blue through the band (FEEL-SKETCH-BAND-MIDDLE, verified 21:4x) and the end dot under the lit target, the_line_end_dot_lies_under_the_lit_target) |


A feature dialog's selection field, the origin and a mate connector (batch 3; psui 11-21 19:5x: 15 / 15 by the cell tests
`hover_matrix::b3_*`; qa 23:3x 4 / 15 on green 9f33d43 (cmp-b3psui); 0 / 15 on green 4f2cb3ce; the Fillet cells with an edge picked at live's 1.3 mm radius; live b3/, `_f` 1.2 s after arriving,
`hover_matrix::b3_*`; 0 / 15 on green 4f2cb3ce; the Fillet cells with an edge picked at live's 1.3 mm radius; live b3/, `_f` 1.2 s after arriving,
`_s` after the click; ours qa-scratch/hm2/b3-4f2c.png):

| Cell | Live | Ours | Status |
|---|---|---|---|
| Fillet field, edge hovered | 5 px #FFC685 band, dark line through, no marker | the same (the lit lines drawn again over the preview's mix) | = |
| Fillet field, midpoint hovered | = the edge (no marker, no ring) | = our edge | = |
| Fillet field, face hovered | 2 px #FFC685 boundary | the same (drawn after the model before the feature, whose edges covered it) | = |
| Fillet field, vertex hovered | the top front edge lights (the field takes edges and faces) | the same: edges meeting under the pointer, the one most across the screen | = |
| Fillet field, edge picked | at live's 1.3 mm radius: the #FFA90A strip between two dark tangent lines; the radius manipulator, a white 1 px outlined arrow (shaft + hollow head, ~17–19 px) from the band into the material along the faces' inward bisector (live b3w) | the same arrow (0.8 × Extrude's, screen-sized), blue when hovered | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| Fillet field, picked edge hovered | = picked | = our picked | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| Fillet field, face hovered with an edge picked | the edge #FFA90A, the face boundary #FFC685 | the same | = (qa 11-24 10:3x, score-a910: the strip uniform #FFAF25 under the dark tangent line; psui 11-22 00:4x, LineSegment::OVER_LIT_FACE) |
| origin at the block's corner, hovered | the +x edge through it lights; the origin stays a black ring | the +x edge (the corner rule above) | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| origin, clicked | the +x edge selected | the +x edge selected | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| origin, selected + hovered | = selected | = our selected | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| origin hovered, the right face selected | = hovered | = our hovered | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| mate connector (top back right corner) hovered | disc fill #F4DF99, the owner face's edges #E1EC87 / #CDD975, the rim soft (darkest #1D3E52..#26465B) | the same | = (verified qa 11-24 23:0x, green 9db0ce9a2, gen2 hover matrix b3-ps-mc-* / b4-as-mc-* within the score tolerances; was ≠ P0 FEEL-MC-LOOK: the crisp navy rim; b3_connector_hovered) |
| mate connector selected | fill #F6DA83, the same edges, the faces unchanged | the same: no owner tint, live's soft rim #1D3E52 | = (verified qa 11-24 23:0x, green 9db0ce9a2, gen2 hover matrix b3-ps-mc-* / b4-as-mc-* within the score tolerances; was ≠ P0 FEEL-MC-LOOK: the crisp navy rim; b3_connector_hovered) |
| mate connector selected + hovered | = hovered | = our hovered | = (verified qa 11-24 23:0x, green 9db0ce9a2, gen2 hover matrix b3-ps-mc-* / b4-as-mc-* within the score tolerances; was ≠ P0 FEEL-MC-LOOK: the crisp navy rim; b3_connector_hovered) |
| mate connector hovered, the right face (an owner face) selected | = hovered: the selected face's fill plain #8DB0C5 while the pointer rests on the connector, #D9A235 again once it leaves (live b3/ps-mc-otherhover-r) | the same | = (verified qa 11-24 23:0x, green 9db0ce9a2, gen2 hover matrix b3-ps-mc-* / b4-as-mc-* within the score tolerances; was ≠ P0 FEEL-MC-LOOK: the crisp navy rim; b3_connector_hovered) |

An assembly (batch 4; qa 01:0x 12 / 20 on green 50772462b (asm 8eb92415, hm2/cmp-b4asm); 6 / 20 on green 6be52caf4; one Part 1 instance of the block with its mate connector at (40,30,20), after `f`:
live 0.0506 mm/px, ours 0.0477 at 992 px (the same fit); live as2/ (lane 4, 20:11), ours qa-scratch/hm2/b4-score.png, cmp-b4/):

| Cell | Live | Ours | Status |
|---|---|---|---|
| edge hovered; hovered with the right face selected | 5 px #FFC685 band, darker rim | the same | = |
| midpoint hovered; with the right face selected | the edge band only, no midpoint marker | the same | = |
| face hovered; with the right face selected | nothing inside the face | the same | = |
| vertex hovered; with the right face selected | ~11 px see-through disc #F0C28C..#F8C58A, the edges through it | the same (fixed asm 8eb92415) | = |
| vertex / edge / midpoint / face selected | the move manipulator's centre a hollow white ring (the orange pick shows inside) | the hollow ring (fixed asm); over a selected edge / midpoint's band as live (green 5e634b35e) | = |
| vertex / edge / midpoint / face selected + hovered | the hollow ring turns blue #6087BD..#85A3D0 | the hollow ring turns blue (fixed asm), drawn over the edge band as live (green 5e634b35e) | = |
| mate connector hovered / selected / selected + hovered / hovered with the right face selected | the part's connector drawn (disc, ring, axes); lit #FFE79F, selected #FFE187, owner edges #DAB46B..#E9C177; the right face stays selected | drawn and lit (fixed asm), owner edges #CEA65C (green 5e634b35e), but the crisp navy rim and front square | = (FEEL-MC-LOOK verified qa 11-24 23:0x, green 9db0ce9a2; owner edges asm; b3_connector_hovered) |

An assembly's instance list × the viewport (live asm/hover-list-1122, behaviours "psui / asm list × viewport hover
matrix"; ours: asm's frames of the same cells, one Part 1 instance after `f`, to be scored by qa):

| Cell | Live | Ours | Status |
|---|---|---|---|
| instance row hovered | the instance's 2 px #FFC685 silhouette; the row #DEF1FB, eye icon, name tooltip; the viewport lights ~190 ms after the pointer arrives, clears ~200 ms after it leaves (live psui/asm-row-hover-delay-1201) | the silhouette, row, eye and tooltip the same; the same (8be5ec21; was at once) | = |
| Origin row hovered | the origin glyph lit orange (live a03 picture; an earlier note said nothing lit) | lit: its ring in the hover orange over an 18 px light orange disc (asm ede393a3b; test hovering_the_origin_row_lights_the_origin) | = |
| face / edge hovered in the viewport | the face's boundary / edge band, and the whole instance's silhouette #FFC20E; no row lit | the same | = |
| face selected in the viewport | the row selected #B2DDF6; the face #E5A222 with a #FFA90A boundary; the move triad at the click, its ring white under the still pointer; "Area: …" in the status bar | the same (#E6A423); the ring unlit until the pointer moves (fixed asm, FEEL-ASM-TRIAD-STILL-POINTER) | = |
| instance selected (its row clicked) | the instance filled #F2B648 | #F0B648, outline #FFC04C | = |
| suppressed instance's row hovered | the row tints, nothing lit | the same (nothing drawn: no geometry) | = |
| Ctrl+click on a row | the instance's context menu | the same | = |
| Meta / Shift+click on rows | Shift+click selects the range (upward too), a plain click adds, Ctrl+click opens the menu with the selection kept (live asm/list-shift-click-1122, 2 runs) | the same (ASM-ROW-SHIFT-CLICK) | = |

An assembly instance dragged (live asm/drag-feel-1122, behaviours "asm assembly drag feel"; a free part, one on a Revolute,
one on a Slider and a fixed one):

| Cell | Live | Ours | Status |
|---|---|---|---|
| press, no move yet | nothing selected, the hover look stays | the same | = |
| while dragging | the hover look goes; no mate glyphs or triads; no list row changes | the same (`a_dragged_part_shows_no_hover_until_released`) | = |
| Undo while dragging | greyed until the release (not for a fixed part) | the same (fixed asm, same test) | = |
| release over the part | the hover look comes back | the same | = |
| free part | the grab point stays under the pointer | the same (`a_dragged_free_instance_takes_the_whole_move_from_the_press`) | = |
| several selected, one of them or another part dragged (hm1224-asm-multidrag2, -3, -4) | the dragged part and every selected one move by the same way, never turning; a fixed one stays, also when it is the one dragged (the selected free ones then move); one undo step, the selection stays | the same (`a_dragged_part_takes_the_other_selected_parts_along`) | = |
| Slider | follows only the pointer's component along its axis on screen, all of it (-155 px for -152) | the same (`a_slider_drag_follows_the_pointer_on_screen_in_an_iso_view`) | = |
| Revolute | turns about the pivot, the screen angle following the pointer's round it | the same (drawn to the pointer's ray: `a_ball_drag_turns_as_an_arcball`, `a_revolute_drag_stops_at_its_limits`) | = |
| fixed part | never moves; a 36 × 16 px ground glyph (white box over hatching) lying on its face, where the drag started, till the release | never moves, glyph at the grab point till release, but drawn flat on the screen, not in the face's plane (qa 11-22 049f4e313, FEEL-ASM-FIXED-GLYPH) | = (fixed asm 11-22: along the face's own x in its plane; verified qa 20:2x on green 496a5d0b3, edges FEEL-ASM-FIXED-GLYPH-AA verified 11-25) |
| fixed part | never moves; a 36 × 16 px ground glyph (white box over hatching) lying on its face, where the drag started, till the release | never moves, glyph at the grab point till release, but drawn flat on the screen, not in the face's plane (qa 11-22 049f4e313, FEEL-ASM-FIXED-GLYPH) | = (verified qa 11-22 20:2x, green 496a5d0b3: in the face plane, 38×18 vs live 36×16; edges verified 11-25 06:4x, green b6d50d9d3; a_dragged_fixed_part_shows_the_ground_glyph_where_the_drag_started) |
| drag start | ~1.8 s after the first move, then a jump to the pointer (software GL) | from the first move past 2 px / 50 ms | = (live's delay is not a target) |
| With the Mate connector dialog open (hm1225-asm-mcdrag s10-s23, s112-s117, two takes) | the part follows as with no dialog, its connector too; ✓, then one Undo takes the connector and all drags together | the same, each drag also the dialog's own Undo step, ✕ puts the part back (`drags_with_a_mate_connectors_dialog_open_are_the_dialogs`; was: nothing moved) | = |

Other selection fields and the Dimension tool (batch 5; 8 / 13 on green 6be52caf4; block doc after `f`, the field active; live b5/ (lane 4,
20:13), ours qa-scratch/hm2/b5-score.png, cmp-b5/):

| Cell | Live | Ours | Status |
|---|---|---|---|
| Extrude field, a sketch region hovered | the region's boundary #FFC685, the fill unchanged | the same | = |
| Extrude field, face / edge hovered | 2 px #FFC685 boundary / 5 px #FFC685 band | muted thin boundary / band | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| Plane field, edge hovered | 5 px #FFC685 band plus a dark ring at the edge's midpoint | the ring the same; the band muted | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| Plane field, face hovered | 2 px #FFC685 boundary | muted | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| Plane field, vertex hovered | ~11 px see-through disc | the same | = |
| Fastened field, edge / face hovered | the band / nothing in the crop | the same | = |
| Fastened field, vertex hovered | a white disc with a #FFC685 rim, no triad | a filled disc and the full connector triad | = (qa 21:4x verified, green a08754b16, psui 613b06bb7) |
| Dimension tool: line, its midpoint, a point, the circle | the #FFC685 band with the blue curve's darker line through, no midpoint marker; the point's ring fills #FFD8AC | the same | = |

Combined states (lead 11-25 18:4x, USER P0; block doc after `f`; live: hover-matrix-1121 b3/ where it has the cell,
else REQUESTS "psui 11-25 18:41: hover in combined states"; qa to score ours once live answers):

| Cell | Live | Ours | Status |
|---|---|---|---|
| Fillet field active, the picked edge hovered | = picked: the #FFA90A strip of the 1.3 mm preview, no #FFC685 band (b3) | = our picked | = (qa 21:4x verified, green a08754b16) |
| Fillet field active, a face hovered over the fillet preview (an edge picked) | the picked edge stays #FFA90A; the face boundary 2 px #FFC685 (b3) | the same | = (qa 11-24, score-a910) |
| Fillet field active, a picked face hovered | 0 px changed (live psui/hover-combined-1125 1) | the same | = (psui test combined_hover_picked_or_selected_changes_nothing) |
| Plane field active, a picked vertex hovered | 0 px; the selected dot unchanged (live psui/hover-combined-1125 2) | the same | = (same test) |
| Extrude region field active, the picked region hovered | 0 px under the preview (live psui/hover-combined-1125 3) | ≤ 4 px | = (psui test combined_hover_in_extrude_previews_as_live) |
| A part selected before Fillet opens | Fillet clears the selection; the field stays empty; the face hovers as with nothing selected (live psui/hover-combined-1125 4) | the same | = (same test) |
| Sketch edit, a model edge selected (Select tool), the edge hovered | 52 px changed (415 unselected) (live psui/hover-combined-1125 5) | within 120 px | = (same test) |
| Sketch edit, a model face selected, a sketch line on it hovered | the line lights as with nothing selected (404 vs 409 px) (live psui/hover-combined-1125 5) | within 20 % | = (psui test combined_hover_in_extrude_previews_as_live) |
| Sketch edit, a model vertex selected, the vertex hovered; and a sketch point over it | the click selects the lit vertex, 0 px hovered again; a sketch point on the vertex takes the hover and the click (live psui/hover-combined-1125 5) | the same | = (psui 11-25: the click took the edge under the lit vertex, fixed; tests combined_hover_picked_or_selected_changes_nothing, combined_hover_a_sketch_point_on_a_model_vertex_takes_the_hover) |
| Extrude (New) preview: a face of the part behind the preview body hovered | as without the preview (365 px); the preview body's own top face lights only the depth arrow (#648BBE), nothing preselected (live psui/hover-combined-1125 6) | live's view: TFn 402 px (committed 396), TFb 248 px, the top face 348 px with only the arrow lit, nothing preselected | = (psui test combined_hover_in_extrude_previews_as_live) |
| Extrude (Remove) preview: a face inside the cut hovered | 0 px: the region under it stays the hover, drawn as nothing new (live psui/hover-combined-1125 6) | as live: CF 0, CW 0 px | = (same test) |
| Shell / Fillet preview: an edge of the previewed part hovered | Shell: the face under the edge (it takes faces); the wall's inner edge: 0 px. Fillet: its tangent edge lights the top face, never a preview edge (live psui/hover-combined-1125 7) | the same (on the inner edge ours lights nothing new where live's hover is the removed face: equal pixels) | = (psui test combined_hover_in_shell_and_fillet_previews_takes_the_model_before_them) |

Combined states in an assembly (lead 11-26 06:5x, USER P0; live asm-hover-combined-1126, behaviours "Assembly hover in
combined states"):

| Cell | Live | Ours | Status |
|---|---|---|---|
| an instance selected by its row, a face of it hovered | the amber fill #f3b648 kept, that face's boundary a solid #ffc368 (live asm-hover-combined-1126 (1) d1a); a grey arrow (#babec2 / #dee0e2, ~24×74 px) at its top face centre, shaded blue #638abf / #84a3d0 / #4d6d8f when hovered | fill and boundary as live (`a_selected_instances_hovered_face_lights_its_boundary`); our triad's arrow at the centre turns flat #3e94ff hovered | = look; arrow hover fixed, to verify (psui 11-26: a shaded blue stroke, flanks #5278a8 round a #90acd6 centre, live asm-triad-hover-1126; a_hovered_triad_handle_is_a_shaded_blue_tube; TICKETS ASM-SELECTED-HOVER-LOOK) |
| an instance selected, a face of another instance hovered | that part's silhouette #f0d090, the selection unchanged; viewport hover never lights list rows (live asm-hover-combined-1126 (1)) | that face lit alone, the selected instance unchanged (same test) | = |
| mate dialog, a face already in its Mate connectors field hovered again | after pick 1: only the centroid connector (32×25 px), no outline; after pick 2: its amber fill goes (plain colour + #f0d090 edges) (live asm-hover-combined-1126 (2)) | after pick 1: the glyph alone over its yellow, no outline or dots (`a_mate_dialogs_dots_are_white_and_the_first_pick_outlines_its_instance`); after pick 2: plain, its boundary lit (`a_re_hovered_second_pick_shows_plain`) | = |
| mate dialog open, an existing mate connector (feature) hovered | the connector lights (white → #f0f090) with its part's outline; no inference triad (live asm-hover-combined-1126 (3)) | the connector's glyph takes the hover from its corner's inference dot (`combined_hover_mate_connector_in_a_mate_dialog`) | = (its part's outline: `mate_connector_hovered_in_a_mate_field`) |
| an instance being dragged, any face under the pointer | the hover look goes; nothing lights till the release (asm/drag-feel-1122) | the same (`a_dragged_part_shows_no_hover_until_released`) | = |
| a mate's preview shown, the moved part's coplanar face / the ghost's place / the part under it hovered | 0 px / 0 px / Part 1's face hover-darkens #4e6876 → #14374c (live asm-hover-combined-1126 (4)) | the moved part, beside or flush on Part 1's top, changes nothing under an arriving pointer (`a_re_hovered_second_pick_shows_plain`); the ghost's place is empty; Part 1's front face / Part 2's side hovered: the hovered face's outline and its part's edges light #f0d090 (d4b 234 px #d0b070 > #f0d090, live 293) with the connector's triad, Part 2's outline tan (`a_mate_previews_other_faces_hover_as_live`; live's darker parked pick fill #dbad20 vs its hovered #e5b826 is a shade ours keeps at #e5b826) | = (12-13) |
| Isolate: a faded instance hovered | nothing: faded instances take no hover unless "Select transparent geometry" (behaviours "Shift+I (Isolate)"; Part Studio isolate: hover goes through to the part behind) | faded instances pick only with Select transparent geometry; the instance behind lights through (`combined_hover_through_faded_and_hidden_instances`) | = |
| Isolate, Alt held over a faded instance (Select transparent geometry off) | nothing, as without Alt (live asm-hover-combined-1126 (5)) | the same (`combined_hover_through_faded_and_hidden_instances`; Alt no longer picks ghosts) | = |
| an instance made transparent (Make transparent…), hovered; Alt over it | never hovers, with or without Alt (live asm-hover-combined-1126 (5)) | the same (same test) | = |
| a hidden instance: its list row hovered; the place it was hovered | the row hover outlines it #f0d090 at its place, no fill; the empty place: nothing (live asm-hover-combined-1126 (6)) | the place: nothing (same test); the row outlines it in the hover colour at its place, no fill, not picked (`a_hidden_instances_hovered_row_outlines_it`) | = |
| exploded view being edited, a face hovered; the stepped part's face hovered | before a step: outline #ffc685; after a step the moved part stays selected, its face hover shows nothing, a background click keeps it, Esc ends the edit (live asm-hover-combined-1126 (7)) | faces light as outside it; a clicked instance's triad at the click takes the hover (`combined_hover_while_editing_an_exploded_view`); after a step the instance stays selected, its face hovered lights nothing, an empty click keeps it, another instance lights (`after_an_explode_step_its_instance_stays_selected_and_unlit_under_the_pointer`) | = (the #ffc685 outline before a step to compare) |

Measure open, Extrude's field, sketch tools (3 takes: live2 12-11 03:0x + 15:1x r2, r3, crops hx1211-r2-/-r3-; alike but for
three cells: "Measure, edge midpoint hovered" gave the point disc in take 1 and the edge band + dark marker (centre #FFD3A0) in takes 2 and 3,
the same edge id JHV preselected each time; "Sketch, no tool, model edge hovered" gave the band + marker in takes 1 and 3 and the midpoint's
disc in take 2; "Sketch, no tool, a selected line hovered" kept the selected band in takes 1 and 3, take 2 tinted it; live/psui/hover-gaps-1211/; block 40×30×10; lit = after the pointer
arrives along a 6 px-step walk; ours scored 12-11):

| Cell | Live | Ours | Status |
|---|---|---|---|
| Measure, edge hovered (off its midpoint) | edge band #FFC685 within a frame, as in the Part Studio | = (`measure_open_hovers_an_edges_midpoint_as_a_point`: off the midpoint the edge) | = |
| Measure, edge midpoint hovered | an 11×11 point disc (centre #FFD8AC), no edge band | = (`measure_open_hovers_an_edges_midpoint_as_a_point`) | = |
| Measure, face / edge / vertex hovered, an edge picked | face boundary / edge band #FFC685 / disc; the pick stays #FCAC24. Face / edge / vertex light 55–113 ms after the last pointermove (3 takes each; an empty Measure 51–62 ms) (live/psui/psui-q-1211) | = on the test clock, the GPU's readback off it (`a_picked_measures_hover_lights_as_quick_as_an_empty_ones`: within the pause live takes, 5 average picks) | = |
| Extrude field, edge hovered | the edge's face lights (boundary #FFC685), no edge band | = (`extrudes_field_hovers_an_edges_face_not_the_edge`) | = |
| Extrude field, vertex hovered | a face of the vertex lights (boundary) | = (`extrudes_field_hovers_an_edges_face_not_the_edge`) | = |
| Measure, face hovered | face boundary #FFC685, no fill | = (`measure_open_hovers_faces_vertices_and_its_pick_as_live`) | = |
| Measure, vertex hovered | 11×12 light-orange disc | = (`measure_open_hovers_faces_vertices_and_its_pick_as_live`) | = |
| Measure, picked edge hovered | = picked, but for the midpoint marker (50 px, the 9 px ring under the band) | = (`measure_open_hovers_faces_vertices_and_its_pick_as_live`: only pixels within 8 px of the midpoint change) | = |
| Extrude field, picked face hovered | = picked | = (`extrudes_field_hovers_over_and_beside_its_pick_as_live`) | = |
| Extrude field, another face / an edge hovered, the top face picked | that face's boundary #FFC685 (an edge: its face); the pick stays #FFA90A | = (`extrudes_field_hovers_over_and_beside_its_pick_as_live`: the front face's boundary lit, the pick's crop unchanged but for it; an edge: `extrudes_field_hovers_an_edges_face_not_the_edge`) | = |
| Extrude field, any hover | lit 48–111 ms after the last move once warm, field empty or a face picked; the first hovers after the dialog opens take 157–223 ms; an edge hover lights its face (page clock, live/psui/extrude-field-timing-1211; the ~290–310 ms of 12-11 was CDP polling) | = on the test clock (`extrudes_field_lights_a_hover_as_quick_as_the_part_studio`: warm, empty, a face picked and an edge each within the pause live takes, 5 average picks; the edge lights its face) | = |
| Sketch, Line tool idle, sketch line hovered (off its midpoint) | the line lights: orange band, the blue line through it, 6 / 6 takes (jump, walk across, walk along) (live/psui/psui-q-1211) | = (`sk_a_drawing_tool_over_a_line_lights_it_without_a_preview_dot`) | = |
| Sketch, Line tool / no tool, model edge hovered | edge band #FFC685, the same with and without the tool | = (`line_tool_drops_a_selected_model_edge_and_hovers_it_as_live`) | = |
| Sketch, Line tool, the face being sketched on hovered | an empty sketch: no face lights under any drawing tool (jump or walk); after a line and the Escape that ends the tool, the face lights (live2 hm1218-facelit: the Escape left no tool, which hover-gaps-1211's "Line tool" cells also had); Line, Center point circle and Corner rectangle with a line drawn: dark, 3 of 3; lit again after each Escape (live2 hm1222-facetool) | = (`a_drawing_tool_on_an_empty_sketch_preselects_no_face`, `the_face_being_sketched_on_lights_once_a_line_is_drawn_and_the_tool_ended`) | = (psui 4e633c63, queued 12-18) |
| Part Studio, a view animation (`n`, a pan step) under a resting pointer | what passes under the pointer lights as the view moves, ~230 ms each (live2 hm1218-parx, t1 = t2) | = (`a_view_animation_lights_what_passes_under_the_resting_pointer`) | = (psui dd25338a, queued 12-18) |
| Part Studio, an edge over its face along the diagonal (a 1 mm chamfer's or an r1 fillet's rim from the top face) | live2 hm1218-thinreach (pixel-checked: the lit ring is a ~5 px line at the outer rim, front and back alike, so the rim edge, not the cone face; its menu is the edge's, Edit Chamfer 1… / Fillet… / Chamfer…): the rim is taken while its line is up to 0.44 px past live's 11 × 11 px pick square (7.3–7.5 px off at 52–55°; hm1218-edit s157 is the same pixel), the top face from 0.91 past it (8.0 px); straight up, pk-occ-ps-ellipse-back's 0.83 past it is the face | ours took the face from 6.15 px whatever the slant: now an edge over its own part's face is taken while its polyline is within 0.6 device px of the pick square (live's 1 px pick line), `EDGE_OVER_FACE_EXACT`, `segment_square_distance` | GPU `feel::an_edge_reaches_over_its_face_to_the_pick_squares_corner`; render `an_edge_over_its_face_reaches_past_the_square_by_far_exact` | = (3e386d81c4; qa FACE-MENU-LAST-FEATURE) |
| Sketch, `r` pressed with a line selected | the selection is cleared when the tool starts | = (`choosing_a_drawing_tool_clears_the_selection`) | = |
| Sketch, Rectangle / Circle / Line tool (idle or drawing), line / model edge / line midpoint hovered | the entity lit, plus an inference badge that follows the pointer: a 20 × 15–16 px box, fill #A4B2BA, square corners, no border, at +19..+38 / +24..+39 px from the hotspot, drawn under the sketch line; inside, centred in x 3 px above its middle, a 14 × 4 px —■— (two 4 × 2 px bars #6C7377, 1 px gaps, a 4 × 4 square with a 2 × 2 #353536 core); on a line's endpoint the diagonal coincident mark instead; nothing over a bare face; the same pixels with every tool (live/psui/psui-q-1211 (2b)) | the coincident glyph on a line; now —■— on a line and its midpoint, the diagonal mark on an end (`rectangle_on_a_line_shows_lives_point_on_curve_badge`, `rectangle_at_a_lines_midpoint_shows_the_on_curve_badge`) | ≠ → = (fixed psui 12-11, queued) |

Sketch mode, hover × selection (3 takes: live2 12-11 05:33 + 14:1x r2, r3, alike; live/psui/sketch-feel-1211/; Top sketch in a normal view: lines (10,10)–(40,10)–(40,30)
cornered, a 3-point arc (50,10)–(70,10) through (60,16), a length dimension on the first line; each cell clears the selection
(Space), makes its own selection, walks the pointer in 6 px steps from 40 px below and rests 1 s; colours from a 120 × 100 shot
through the target; timings are live's page clock, last pointermove → the preselection's change; ours scored 12-11):

| Cell | Live | Ours | Status |
|---|---|---|---|
| Sketch, no tool, a selected line hovered | the selected band unchanged: 5 px, core #C78436, ±1 #E19F3A, ±2 #FFA90A (no hover tint on top); preselection takes it 100–190 ms after the pointer stops | = (`sk_hovering_whats_selected_changes_nothing`) | = |
| Sketch, no tool, a selected arc hovered | the same as a selected line (core #C78436, ±2 #FFA90A); preselected 13–14 ms after the stop | = (`sk_hovering_whats_selected_changes_nothing`) | = |
| Sketch, no tool, a selected endpoint hovered | the selected point's solid disc unchanged: 11 px, core #AD734A, rim #FEAC13 (hovered only: translucent, core #AD869D, rim #FEC889) | = (`sk_hovering_whats_selected_changes_nothing`) | = |
| Sketch, no tool, a constrained point (Coincident corner) hovered: unselected / selected / with a line selected | as any point: the translucent hover disc / the selected disc / the hover disc, the selected line's band kept under it; lit −215..+97 ms round the stop | = (`a_coincident_corner_hovers_as_any_point`: live's cpoint shots, the disc over the blue corner centre #AD869D rim #FEC889, selected #AD734A / #FEAC13, the line's band beside it) | = |
| Sketch, no tool, a dimension label hovered, with or without a line selected | its label box fills tan #D5BD9E behind the black text; the selected line stays selected | = (`a_glyph_tile_and_a_dimension_label_hover_alike_under_a_selection_or_a_tool`) | = |
| Sketch, no tool, a constraint tile hovered, nothing / a line / the arc selected | the tile turns yellow #FCDA7F, glyph #655D46, the same in all three; the selection is kept; lit 77–97 ms after the stop | = (`a_glyph_tile_and_a_dimension_label_hover_alike_under_a_selection_or_a_tool`) | = |
| Sketch, Line tool on, with a line or point selected before `l` | the tool start clears the selection; hovering then gives the plain hover look (line core #C79B96, ±2 #FFC685; point core #AD869D) | = (`choosing_a_drawing_tool_clears_the_selection`) | = |
| Sketch, Line tool on, a dimension label hovered | nothing: no tan box, the text black on the background | = (`a_glyph_tile_and_a_dimension_label_hover_alike_under_a_selection_or_a_tool`) | = |
| Sketch, Line tool on, a constraint tile hovered | yellow #FCDA7F, as with no tool | = (`a_glyph_tile_and_a_dimension_label_hover_alike_under_a_selection_or_a_tool`) | = |

Combined states (live2 hm1218-hovcomb-sk / -ps, 3 takes each, alike; the hover-combined-1218 walk: 40 px below, 7 steps,
1 s rest; ours: psui's replays of t1 on green abceeae0e0 / 3e5c5673b4, 12-19, each shot measured against its stage's
pointer-parked base; qa's state scores: sk 1083/1137 (first diff s354), ps 912/924 (only s262, a seed gap)):

| Cell | Live | Ours | Status |
|---|---|---|---|
| S1 Sketch, a region hovered, nothing selected | the region fills tan (240,192,128), ~700 px of the crop | the same fill (816 px) | = |
| S1 Sketch, a region hovered with a line selected | the fill, the selected line kept orange on it | the same (orange 424 px vs live's 544) | = |
| S1 Sketch, the selected region hovered | nothing changes | nothing changes | = |
| S2 Sketch, a selected dimension's label hovered | nothing changes | nothing changes | = |
| S2 Sketch, a dimension selected, a line (L2) hovered | L2's hover band (core #E1B698, edges #FFC685), nothing else lit | the band, no tile lit (replay 12-21, all states as live) | = |
| S3 Dimension tool, after L1 picked: L2, the arc, an endpoint hovered | the candidate's preview dimension (4200–4900 px changed) | alike (4000–4500 px) | = |
| S4 Sketch, an endpoint pressed and moved 6 px (one move), held | only the endpoint's hover (126 px): nothing moves yet | nothing moves within the press's first 50 ms (the replay's move comes 0 ms after it; live's 39 ms) | = (fixed psui 81d9556602) |
| S4 Sketch, the endpoint dragged over L1 / the arc's endpoint / the arc | the dragged lines blue, the target lit | alike (1440–2900 px) | = |
| S4 Sketch, released back where it started (a 0 px move, then the release) | nothing lit (as before the press) | nothing lit till the pointer moves | = (fixed psui 81d9556602) |
| S5 Normal view, another shown sketch's line hovered | 5 pixel rows at three of four sub-pixel places, 4 and a faint one at the fourth, the same with the pointer 3 px above to 4 px below (live2 hm1222-normband) | 5 rows at all four, the outer ones live's #FFC685 (12-22's app) | ≠ → = (psui 12-22) |
| S5 Isometric, another shown sketch's line hovered (nothing / L1 selected) | its band (1557 px); L1's selection kept | alike (1496 px) | = |
| S5 Isometric, L1 clicked at its midpoint after resting on Sketch 2's line | L1 selected | L1 selected (replay 12-21; bb2e0d513a, the pause of a fast move's hover) | = |
| S6 Line tool mid-chain over a line / its midpoint / a model edge | the Coincident glyph / a bare —■— / Coincident, in the faint 40 % white cell | the on-curve badge | ≠ → = (psui f2a40900, relanding 12-19) |
| S7 Sketch, two lines selected, one of them hovered | its selected band unchanged | unchanged | = |
| S7 Sketch, two lines selected, a third hovered | the third lights (live2 hm1219-s7sel: lit 52–132 ms after the rest; the dark L3 in hovcomb was a live failure) | it lights | = |
| P1 two faces selected: one hovered / an edge of it hovered | the face unchanged / the edge lit | alike | = |
| P2 a box dragged from empty space onto the top face: held / released | the box fill (176,192,224) with the face lit under it / the face selected | alike | = |
| P3 a right-drag orbit from the top face: held / released | nothing lit while orbiting / the face under the resting pointer lights | alike | = |
| P4 a transparent part: its face hovered, with and without Alt | the face's #FFC685 outline (612 px), the same with Alt | the outline (556 px) | = |
| P5 an edited Extrude: an edge / a face hovered before a field is clicked, then after clicking Depth | nothing lights in either | nothing lights | = |

S5's click: the replay's three moves to L1's midpoint run almost along L1 in the isometric view, so ours lights L1 at the
second move (our picks are fast, so the fast-move pause, 5 × the average pick, is ~10–25 ms) and its glyph row is placed
there; the click lands on its tile. Live's pause outlasts the three moves (lit 52–132 ms after the rest), so its row is
placed at the rest.

Sketch tools in a crowded sketch, hover and preview (live2 hm1219-sktools, t1 = t2; ours: psui's replays of trim, fillet
and extend3 t1 on green 06:15, 12-19, each shot against the last shot that changed the sketch; the tools' geometry and
constraints are skasm's rows):

| Cell | Live | Ours | Status |
|---|---|---|---|
| Trim, a curve hovered (H1 left / in the circle / mid / right, V2, D low / high, the circle, the 3-curve junction) | the piece between the nearest crossings lights: edges #FFC685, sides #DCBA97, core #D6BD95 (live2 hm1221-userflow4 s123) | the same pieces: #FFC685, #EBC18C, #D7BB94 (0d8ac8c864; replay 12-21) | = (the antialiased sides up to 15 levels lighter) |
| Sketch fillet, the rectangle's corner approached from NE / SW / E in 1 px steps | the corner point lights from 7–10 px | live's nearest lit steps are (6.9, −5.9), (−6.1, 7.1) and (7.0, 1.1) px off the corner, its last unlit ones 7.9 to 8.1 px; ours lights at the same three and to 7.5 px, not at 8.5 (the 16 px pick square; test a_fillets_corner_lights_from_lives_reach); at rest 77 vs 73 px | = |
| Sketch, any tool's click that changes the sketch (Trim, Split, Extend, Offset, Slot, Mirror, Use, the patterns, Transform, the constraint tools), the pointer still | the preselection is empty after the click (live2 hm1219-sktools\*, `pre` in every take) and after the Escapes that follow (hm1221-userflow4 s470-s478) | was: the split, constrained or slotted curve stayed lit; now nothing until the pointer moves (`hold_sketch_hover` for every tool but Select and Dimension; GPU `a_tools_click_that_edits_lights_nothing_until_the_pointer_moves`); undo, redo, Delete and Escape: the next rows | ≠ → = (psui, landed ab30c88eaa) |
| Sketch, undo, redo or Delete, the pointer still | a restored line stays dark until the pointer moves (1 px is enough); what is lit and still there stays lit (live2 hoverundo, 12-22) | was: the restored line lit; now the same (`hold_hover_after_key`; GPU `keys_that_change_the_sketch_light_nothing_under_the_still_pointer`) | ≠ → = (psui 12-22) |
| Sketch, l over a lit line, then Escape; Escape with no tool on | l keeps it lit, the Escape that leaves the tool unlights it till the pointer moves; with no tool on it stays lit (live2 hoverundo, 12-22) | the same (same test) | ≠ → = (psui 12-22) |
| Sketch, a line's end dragged away and let go, then undo and redo | the end's point stays lit and goes along (4 drags of 5; dropped back where it started: nothing lit, S4) | was: dark after every drop; now the same (same test; S4's in `a_move_in_a_presss_first_50_ms_drags_nothing_and_a_drop_lights_nothing`) | ≠ → = (psui 12-22) |
| Sketch, no tool on, a line or region picked with the pointer still on it, Escape twice | it stays selected and in the preselection (live2 hm1217-keysel-d s47-s60, a region; hm1217-escsel-sk: a line stays selected, the pointer off it) | the same (GPU `escape_with_no_tool_on_keeps_the_line_under_the_pointer_lit`) | = |
| Sketch fillet, the pointer still at the corner after Enter makes it, after its radius box's Enter and after Esc | nothing lit (live2 hm1221-userflow4 s211-s221) | was: the corner's point and its glyphs lit; now nothing until the pointer moves; a chamfer the same by analogy, not captured (GPU `a_fillets_enter_lights_nothing_until_the_pointer_moves`) | ≠ → = (psui 12-22) |
| Extend, the line picked | a solid 5 px band #F2FF80, the line faint in its core #BEC892; an 11 px disc on the picked end (live2 sketch/ext-ahead) | the same (`an_extend_pick_adds_to_the_selection_and_empty_space_clears_it`) | ≠ → = (psui, landing 12-21) |
| Extend, the pointer ahead of the end, a curve beyond | a 2 px #449CCD line to the pointer's foot, a 6 px dot of it at its end (live2 sketch/ext-ahead; the dot was read as a 7 px line) | the line was the same; the dot added | ≠ → = (psui, landing 12-21) |
| Extend, the pointer on the target line / the arc | the target lit, the preview to it | alike | = |
| Sketch, Line, the first click, the pointer still | the snap square and the lit target stay, the Origin's peach disc too (live2 hm1221-userflow4 s13 s49 s65) | the square stayed, the Origin went dark; now both stay (`a_lines_click_shows_no_snap_until_the_pointer_moves`) | ≠ → = (psui 12-22) |
| Sketch, Line, a click that ends a segment, and the Tangent arc's clicks, the pointer still | the new end plain: no square, no lit target, no glyph (live2 hm1221-userflow4 s37 s40 s53 s69 s94 s455); a spline's clicks keep theirs (s6-spline-esc) | was: the square and the lit point stayed; now plain until the pointer moves (same test) | ≠ → = (psui 12-22) |
| Sketch, dimension with a pick, the pointer over a region | the region stays plain (live2 hm1221-userflow4 s249 s283 s303 s352) | was: the region lit; now plain (GPU `a_region_stays_dark_while_a_dimension_is_placed_and_a_click_leaves_its_end_plain`) | ≠ → = (psui 12-22) |
| Sketch, dimension with a pick, the pointer over another dimension's label | the label stays plain (live2 hm1221-userflow4 s376) | was: the label lit; now plain (`a_dimensions_label_goes_dark_with_enter_and_while_one_is_placed`) | ≠ → = (psui 12-22) |
| Sketch, a dimension's value taken with Enter, the pointer still on its label | nothing lit until the pointer moves (live2 hm1221-userflow4 s321 s525) | was: the label lit; now plain (same test) | ≠ → = (psui 12-22) |
| Sketch, a dimension to a circle's centre, its value box open | the circle lit as the dimension's curve (live2 hm1221-userflow4 s304 s380 s386) | was: only the centre; now the circle (`a_dimension_to_a_circles_centre_lights_the_circle`) | ≠ → = (psui 12-22) |
| Sketch, a sketch fillet's radius typed | the R label moves with the arc's centre (live2 hm1221-userflow4 s199 on) | was: the label stayed; now it goes along (`a_fillets_label_goes_with_its_centre_as_the_radius_is_typed`) | ≠ → = (psui 12-22) |
| Sketch, a placed dimension label as its geometry changes | goes with it: along the dimension its ratio stays, across it its mm; a horizontal distance's height from the first point; two parallel lines' label along with the first; R / Ø by angle and radii; undo puts it back; none drawn while dragging (live2 hm1222-dimfollow: typed values, drags, 10 undos). An angle's by its angle from the first line and its mm from the corner (live's stored labelAngle, labelDistance; not seen on screen yet); a variable's change, an arc's length: asked, DIM-LABEL-FOLLOWS-2 | was: the label stayed at its place on the plane; now it goes along, by a typed value, a drag, a variable and an op (scene `dimension_labels::tests`, `a_placed_label_goes_with_its_line_and_comes_back_with_undo`, `an_open_sketch_follows_a_variable_studio_change`) | ≠ → = (psui 12-22) |
| Sketch, how far across a line lights | no tool 12 px (level −5.5..5.5, upright −6.5..4.5), the same inside a region; a drawing tool 15 px (level −6.5..7.5, upright −8.5..5.5) (live2 hm1222-drawreach) | was: one reach for both; now as live (`a_drawing_tool_reaches_farther_across_a_line_than_no_tool`) | ≠ → = (psui 12-22) |
| Sketch, a level line's glyph row, the line walked onto (Show constraints off) | beside the pointer's last move: down onto it left, up right, along it centred above, down-right up-right (live2 hm1222-glyphrow, sketch/glyphrow-line.json); an upright line's and a jump's: glyphrow2 | was: always above; now as live, a jump still above (`a_level_lines_glyph_row_goes_beside_the_walk_onto_it`) | ≠ → = (psui 12-22) |
| Sketch, an arc's glyph row, the arc hovered (Show constraints off) | 38 px from the pointer: above it walked at a slant, level with it straight down (left once, right twice) or up; a click hides it while the pointer stays, a selected arc hovered again shows it (live2 hm1222-glyphrow2, sketch/glyphrow-line.json) | was: always above the arc, always shown on a selected arc; now as live, down always left (`an_arcs_glyph_row_goes_by_the_pointers_move_and_shows_on_a_selected_arc_hovered_again`) | ≠ → = (psui 12-22) |
| Sketch, a sketch's row hovered in the list | its curves light, its points don't (live2 hm1221-userflow4 s513) | was: the points lit too; now the curves only (`a_sketch_row_lights_its_curves_and_no_points`) | ≠ → = (psui 12-22) |
| Drawing, a right-click on an ordinate value's own line or corner | Reset ordinate, as on its text; none on the 0.000's line (live drw-ordinate-reset-menu, -value-rclick; -add-to-group, -rclick) | was: on the text only; now on the line and corner too (feel.rs's ordinate corner test) | ≠ → = (psui 12-22) |
| Drawing, a selected reference row under its own open menu | stays #B0DCF4, no hover on it (live drw-sheet-ref-change-config s2) | was: the hover's #A6D8F3; now #B0DCF4 (the reference card test) | ≠ → = (psui 12-22) |
| A row's icon (the eye) or a Button under the pointer while a menu is open (live ms416-ctrl-toggle s11, ms416-ctrl-then-shift s11, ms416-suppress-mixed s17: a feature row hovered under an open menu) | no tooltip | was: the kit's own tooltips showed over the menu; now none, and they look like every other (`a_rows_icon_shows_no_tooltip_while_a_menu_is_open`) | ≠ → = (psui 12-26) |
| Picking a connector (Mate, Mate connector), a new result coming under the pointer at rest (a preview, a solve, an undo) | no take | the snap point stays, and a click takes it (was: it jumped to the face's middle; `a_new_result_keeps_the_connector_under_a_resting_pointer`, `the_mate_connector_feature_marks_a_cylinder_a_vertex_and_a_cap_as_live`) | own rule (psui 12-26) |
| Extend, at rest on the end just picked | the band, its disc and the end's faint dot; no hover over the band, no preview dot until the pointer moves, the region the line ends in unlit (live2 hm1221-userflow4 s137) | was: the line's hover over the band, a solid dot at length 0; now the same (`extend_picked`; `extend / the picked line and the one just extended are unlit`); the app's pixels still lit the region's outline: fixed too (GPU `extends_picked_line_doesnt_light_the_region_behind_it`) | ≠ → = (psui 12-22) |
| Extend, the pointer landing on the curve reached | the curve lit, a snap's 17 px outline, no solid mark; the band yellow-green (s139), orange once the pointer moves on over the curve (mc-reach-1122 R6, walked over it in steps; that the second move turns it is read from the two, no shot of the moment) | was: a solid 9 px square, the band orange at once; now the same (live's dot under the curve's hover band, 0.5 px of it showing, isn't drawn) | ≠ → = (psui, landed 3ed9c5b0dc; the app's pixels at s139 as live's: curve, outline, yellow-green band) |
| Boundary surface reopened, a click where a sketch's line crosses in front of the part's edge (live ahc68-bnd-u s22, ahc68-bnd-v s28) | adds the line to the open entry; held by the open entry, the line comes out | was: a held line stayed and the edge behind it was added; now it comes out (`a_held_sketch_line_crossing_an_edge_is_clicked_off`); there and up to 6 px away the line lights, held or not, the edge from 9 px off (live2 hm1222-heldline = ours, `a_sketch_line_ending_on_an_edge_lights_over_it_for_a_profile`) | ≠ → = (psui 12-22) |
| Boundary surface, a profile whose edges don't join (live ahc68-bnd-u s16 s22) | the profiles field, that entry's own list and its edges in error, no other entry's | was: only the outer field marked; now the same (`a_profile_of_edges_that_do_not_join_marks_its_own_list`; states only, live's shots are gone) | ≠ → = (psui 12-22) |
| Drawing, a selected view, the pointer over it (live drw-section-hatch-edit s6, drw-detail-edit s6, retaken 12-22) | selected, its frame tan under the pointer, orange without | the look was right; the exported state said an edge, as live's recorder had misread it; now the view (`a_selected_view_under_the_pointer_still_reads_as_the_view`) | = (psui 12-22) |
| Drawing, Hole table properties open (live drw-hole-table-properties s8-s10, retaken 12-22) | the whole table orange, the origin's dot lit in its view; Escape: nothing lit | was: nothing lit; now the same (`hole_table_properties_keep_the_table_and_its_origin_lit`); after ✓ not recorded, ours as Escape | ≠ → = (psui 12-22) |
| Mate dialog, the pointer resting on a limit's box (live hm1222-matetips) | "Limit Z minimum distance: No minimum": the box's name, then what it shows | was: "Minimum Z distance" (only the axial angle as live); now all (`limit_boxes_are_named_as_live`); the offsets were right | ≠ → = (psui 12-22) |
| Extrude edited, Depth emptied, then Tab (live ev1212-extrude-edit-depth-cleared-then-escape s8-s11) | 10 mm again, no error | was: 10 mm but red, the empty box's error left on it; now cleared with it (`tab_after_clearing_a_field_puts_its_value_back`) | ≠ → = (psui 12-22) |
| Export as DXF/DWG opened (live exp377-sketch-dxf s3, exp377-face-dxf s3) | from a sketch the File name focused, all selected; from a face the dialog itself focused | was: the dialog for both; now the same (`a_sketchs_dxf_export_opens_with_its_file_name_selected`); a flat pattern's isn't recorded, ours as a face's | ≠ → = (psui 12-22) |
| Replicate dialog, the × of a face, part or feature in its scope (live rp517-chip-x s11) | that one goes, the field stays the open one with the keyboard | was: no × on these chips; now the same (`a_replicates_scope_chip_goes_by_its_x`, 0a811ae1) | ≠ → = (psui 12-23) |
| Two parts' faces or edges selected, right-click on one (live overlap-two-parts-menu-rows s5) | Curve/surface analysis… after Hide 2 parts | was: missing; now the same (`two_parts_faces_give_the_two_parts_menu`, 0a811ae1) | ≠ → = (psui 12-23) |
| A dialog's filled feature field clicked, another being active (live2 filled-field-row-1223: Tag's Sketch for flat view, Mirror's features) | its feature's list row selected while the pointer is on the field; away: related the first time the field is active, still selected from the second on | was: related throughout; now the same (`a_filled_field_clicked_draws_its_features_row_selected`, 0a811ae1); Loft's and Fillet's lists not recorded, ours unchanged | ≠ → = (psui 12-23) |
| A Replicate's row hovered, a pick of its scope on its own seed or copy (live rp517-indiv-all-three s17, rp517-features-two s15) | "Replicate 1: 1 missing selection(s).", the row black | was: "Replicate 1"; now counted (`a_replicates_row_counts_the_picks_it_cannot_use`) | ≠ → = (psui 12-22) |
| A Tag reopened, its part clicked off and on again (live tg166-tag-reedit s42) | the keyboard goes on to the next field | was: stayed on the part's field; now the same (`a_reopened_tags_part_clicked_off_and_on_advances`, 3e313a67a4) | ≠ → = (psui 12-23) |
| Hole, a level of its size picked anew (live hole452-chain-metric s50, hole452-chain-inch s56) | the deeper levels the new choice still has stay | was: not kept; now the same (`a_level_picked_anew_keeps_the_deeper_levels_it_still_has_as_live`, 9d9c11489e) | ≠ → = (psui 12-23) |
| A copy of a Replicate or pattern selected (live rp517-features-two s9, rp517-repick-removes s12, rp517-copy-row-tip s17) | its feature's row reads as related | was: plain; now the same (f9f9e82ff9) | ≠ → = (psui 12-23) |
| Drawing, a view's scale changed (live vp136-scale-ratio, drw-view-properties-scale-typed) | the label's top 0.06 in under the view's frame, which stands out 5 % of the longer side (0.68 in high at least), at 1:2 and 2:1 alike | was: elsewhere; now the same (`a_detail_label_hangs_under_its_whole_circle`, b983a9389b) | ≠ → = (psui 12-23) |
| Drawing, a radial dimension whose leader has no room for its arrows (live2 dia-arrow-1222) | the arrows go inside | was: outside; now the same (`a_radial_dimensions_arrows_go_inside_when_its_leader_has_no_room`, 5a84d5f35f) | ≠ → = (psui 12-23) |
| Drawing, a centerline selected | a square at each tip, a dot on each picked point | was: round dots on the picked points and one in the middle; now live's (`a_selected_centerlines_tips_and_points_drag_as_live`, 1add9bce71); the squares' rim colour is a guess (#4D4D4D), asked of live2 | ≠ → = (psui 12-23) |
| A sketch tool started with the pointer still on a model corner, a line drawn back to it (live rev591-line-up s77) | the corner isn't woken: no Horizontal | was: Horizontal; now the same (`a_model_vertex_under_a_tools_start_doesnt_wake`, 817d879542) | ≠ → = (psui 12-23) |
| Mass properties, the Face tab clicked with nothing picked on either tab (live mp410-face-tab s5, mp412, chk21-mass-face) | its check mark stays off | was: on; now the same (`a_mass_tab_click_enables_ok_till_the_next_pick`, 82a19cd794) | ≠ → = (psui 12-23) |
| Three faces picked, then Measure opened and closed (live msp372-pick-then-open s13) | no sum till Measure showed it; then it stays in the readout after Measure closes | was: not kept; now the same (`three_faces_keep_their_sum_once_measure_showed_it`, 1577e2c081) | ≠ → = (psui 12-23) |
| Sketch Extend, the picked line past the curve (live2 hm1222-extband2) | still yellow-green, on and back alike | was: not past the curve; now the same (59721a0720) | ≠ → = (psui 12-23) |
| Extend, at rest after the second click | the extended line selected, nothing lit (s140) | was: its hover and end mark; now nothing until the pointer moves | ≠ → = (psui, landed 3ed9c5b0dc; the app's pixels at s140 as live's) |
| Extend, into empty space (E2, E5 off its axis) | the preview follows the pointer's foot on the line; the 2nd click moves the end there | the same (253d22c4d1; extend3 t1 216/216 states 12-21) | = |
| Extend, a line hovered 2 px from its end | the whole line lit and the end's disc (live2 hm1221-userflow4 s136, both takes) | only the end's disc: now both (feel `extend / a line's end hovered lights the line`) | ≠ → = (psui, landing 12-21) |
| Tangent arc, a line's end hovered before its first click | the end's disc alone, no snap square (hm1221-userflow4 s36) | the square too: now none (`tangent_arc_shows_no_snap_square_before_its_start`) | ≠ → = (psui, landing 12-21) |

## Timing (live2 (j), 917bbff2: ev1214-timing-view-tooltip-hover-dialog, ev1214-timing-section-on-off; psui 12-14)

Live's numbers come from a per-frame sampler on the page (camera, hover ids, tooltips, dialogs, draw calls; the page's own
input events as t = 0). During camera moves live drew only every 60-130 ms on this Xvfb, so its "0.6-0.7 s" settle times
include the start delay and the last frame gap. psui refitted the camera moves on the 10 % and 90 % crossings of each
take's samples (cubic ease: 0.536 of the move apart).

| What | Live | Ours | Gap |
|---|---|---|---|
| View cube face, Shift+7, n (in a sketch): duration | 450-587 ms fitted (median about 490; 11 takes); starts 0-100 ms after the input | 500 ms (`CAMERA_LONG_ANIMATION`), from the next frame | none |
| F (zoom to fit) after 4 wheel notches: duration | 437-702 ms fitted (3 takes, 7-9 samples each) | 500 ms | none (live's spread is its frame gaps) |
| Camera ease | cubic ease-in-out fits best: progress 0.05-0.10 / 0.35-0.65 / 0.80-0.96 at 25 / 50 / 75 % of the time | smootherstep: 0.10 / 0.50 / 0.90 | none (inside live's spread) |
| Edge / face hover highlight | 108-231 ms after the pointer's last move (median about 140); also updates mid-motion | picked on each pointer move, drawn the next frame | ours sooner: kept (parity, not slowness) |
| Toolbar tooltip title | 50-115 ms after the pointer's last move onto the button (90-185 ms after entering the toolbar row) | own rule (docs/DESIGN.md "Tooltips", user 12-25): after 400 ms, no fade (live's 20 ms under a replay) | under 100 ms |
| Toolbar tooltip description | joins the same tooltip 2.09-2.15 s after the title (about 2.2 s after the last move) | was 1.80 s after the title; now 2.15 s (`TOOLTIP_EXPAND_DELAY`) | **P1, fixed with this entry** (was 290-350 ms early) |
| Dialog open after a toolbar click | Extrude 450 / 743 ms, Fillet 779 ms, Sketch 530 ms (pointerdown to shown); the button's tooltip goes 90-390 ms after the click | opens on the click, no deliberate delay | ours sooner: kept |
| Section view on (Right plane picked in its dialog) | no animation; the cut in the first redraw 138-164 ms after pointerdown, 1-2 more redraws at 400-970 ms, same view | no animation; the cut in the next frame | ours sooner: kept |
| Turn off section view (view-cube menu) | no animation; one redraw 120-164 ms after pointerdown, nothing after | no animation; one redraw | ours sooner: kept |

## Captures 11-17 / 11-18 (audit: one row per feel finding)

Every feel finding recorded in onshape-research/live/behaviours.md on 11-17 and 11-18 for the Part Studio, with the
test that checks it (`file::fn`, or a matrix and its row) or **missing**. Owner other than psui in brackets. "=" ours as
live (by its test or the code), "≠" a known difference, "?" not checked yet. P0 marks the lead's P0 captures.

### hover-p0 (USER P0, sketch hover vs planes in iso, live2 11-17 12:35)

| Finding | Ours | Test |
|---|---|---|
| A sketch line wins over any plane, in front of it or behind it on screen | = | sketch_hover_feel_tests::sketch_hover_reach_and_priority_as_live, a_sketch_line_lights_over_the_planes_behind_it_and_lets_go |
| A sketch point beats its lines within its reach | = | sketch_hover_feel_tests::sketch_hover_reach_and_priority_as_live |
| The region beats the planes behind it | = | sketch_hover_feel_tests::sketch_hover_reach_and_priority_as_live |
| Over a constraint glyph nothing else hovers (its entities in the secondary pre-selection) [skasm] | = (fixed: a row's span, gaps included, takes the hover from the geometry under it) | sketch_box_feel_tests::midpoint_glyph_and_plane_clicks_in_a_sketch_as_live |
| The sketch's own plane never hovers in sketch mode; other planes do | = | sketch_hover_feel_tests::sketch_hover_reach_and_priority_as_live |
| Reach in sketch mode: line 7 px, point 10 px | = | sketch_hover_feel_tests::sketch_hover_reach_and_priority_as_live, a_sketch_circle_and_its_centre_light_over_the_planes |
| A plane hovers over its whole interior plus 6 px outside its edge (8 px: nothing) | = (fixed psui 11-19: the border picks at its drawn 2 px, `DRAWN_PICK`; live reach-px-1119 / 3e6406dc1: lit at 6 off a vertical edge (7: not), 7.2 off iso's slanted one (8.05: not); ours now 6 and 7 (49°); was lit through 9.1 on green 88545e5d7) (earlier: 6 px and the inside as live; ours still lit at 8 px across iso's slanted edges: the 5 px pick square's corner + the 5 px border band; live's 3d.json level border lights at 7–8) | feel_tests::a_plane_lights_6_px_past_its_edge (prints the reach) |
| Reach outside sketch mode: line lights at 7 px and holds to 9–11 (live "feel (3D) retaken 11-18"), point 9 px drawn alone as a ~10 px light orange disc, with no tool a line's middle lights the line (live2 11-18 ln / pt); Top hovers like any plane; the nearer plane wins where planes overlap | = for the reach and the point, ≠ at a line's middle until psui's midpoint change lands (fixed 11-18; on green 548d795f live2 / qa: the midpoint ring took a line's middle [psui's midpoint rule, narrowed by psui], a corner showed a 1–2 px speck): a shown sketch's point within 8.5 px wins (lights at 9: qa 11-18 measured 10 at 9.5), drawn as a 10 px #f8c488 disc; a curve lights within 6.75 px of the pointer pixel's centre to its drawn polyline (live arc-reach-1203: a line 6.62 yes / 6.85 no, an arc's inside further, its chords) and holds to 10.5, what lies under it otherwise; a click takes the same (`shown_sketch_hover_id`, `midpoint_overlay`) [skasm]. Top / overlapping planes: psui | sketch_hover_feel_tests::a_shown_sketchs_line_and_point_reach_outside_sketch_mode_as_live |
| Hover timing: under 0.15 px/ms picks at once; faster clears and picks min(5 × average pick, 250 ms) after the last move | = | app-core viewport::prehighlight_tests::prehighlight_waits_for_a_pause_as_live |
| No stale hover: only what is under the pointer's last spot | = (fixed 11-19, qa STALE-SKETCH-HOVER: a closed or cancelled sketch's lit end stayed drawn, a shown point stayed lit after a view key) | sketch_hover_feel_tests::a_quick_sweep_off_a_line_leaves_nothing_lit, the_first_pick_at_rest_lights_what_is_under_the_pointer, a_closed_sketchs_lit_end_goes_with_it, a_shown_circles_centre_and_region_go_dark_with_the_move_away, a_lines_lit_end_goes_dark_with_one_move_away |
| With no tool a line's midpoint hovers the line; a point hovers as a light-orange disc | = | sketch_box_feel_tests::midpoint_glyph_and_plane_clicks_in_a_sketch_as_live, sketch_hover_feel_tests::sketch_lines_and_points_light_as_live |
| A glyph click selects the constraint, a second glyph click replaces it; a plane click in sketch mode selects the plane | = | sketch_box_feel_tests::midpoint_glyph_and_plane_clicks_in_a_sketch_as_live |
| A dimension label hovers tan, a click fills it orange, a double-click opens its value box [skasm] | = | sketch_label_feel_tests::a_dimension_label_hovers_tan_selects_on_a_click_and_opens_on_a_double_click |
| Corner and line drags with no tool: the rectangle stays one, a line moves along its normal [skasm] | = | sketch_mode `a_rectangles_corner_and_side_drag_as_lives` (live2's (30, -20) -> (39.19, -14.22) and the right line to x 39.20) |
| A press on a plane and a drag draws a box; window over the rectangle takes its 4 lines, crossing over the right half 3; press-release on a plane selects it | = | sketch_box_feel_tests::a_box_in_iso_over_the_planes_takes_lines_as_live |
| With a drawing tool active no plane or region hovers, only snap targets [skasm] | = | sketch_ui_tests::no_plane_lights_while_a_line_is_drawn |
| Constraint buttons on a two-line selection: applied at the click, selection cleared, the second-picked line moves; refusals in a bubble; Symmetric arms [skasm] | = | scene the_second_picked_line_moves_as_lives, horizontal_and_vertical_turn_both_lines_about_their_midpoints, a_constraint_refuses_a_selection_with_lives_words |
| A dimension label dragged follows the pointer, no snap, no selection needed [skasm] | = | sketch_label_feel_tests::a_dimension_label_follows_the_pointer_without_a_selection |

### feel-1417 (P0, glyph linger and label drag threshold, live2 11-17 14:16)

| Finding | Ours | Test |
|---|---|---|
| Show constraints off: a hovered line shows its glyph row; the line turns orange [skasm] | = | sketch_glyph_feel_tests::a_hovered_lines_glyphs_wait_by_the_pointer |
| …the row holds every constraint of the line, also one drawn on the other line with Show constraints on (a rectangle's top: ⊥ ⫽ —; live sketch-tool walk 3) | = (11-21; was: only those drawn on it, the right edge none, qa FEEL-HOVER-GLYPHS-SECOND-ENTITY) | sketch_glyph_feel_tests::a_hovered_line_shows_all_its_constraints |
| …with any tool active a hovered line shows only its band, no glyphs: they show with no tool only (live sketch/11; behaviours "qa walk 3" item 9) | = (11-21; was the row in Dimension, Extend, Offset, qa FEEL-HOVER-GLYPHS-IN-TOOL) | sketch_glyph_feel_tests::a_tool_hides_a_hovered_lines_glyphs |
| Dimension tool, a line picked, placing over the plane it lies in (Front): nothing lights, the click places (live qa walk 1 w3-placing) | = (11-21; was the plane's edge lit orange, qa FEEL-PLANE-LIT-WHILE-DIMENSIONING) | sketch_ui_tests::a_dimension_placed_over_the_plane_its_line_lies_in_opens_its_box |
| Line tool before the first click on a model vertex or an edge's midpoint: the lit point and the snap square, no blue point at the pointer; a vertex on the sketch's horizontal axis shows × and — (live qa walk 1 w4-vertex, w4-mid) | = (11-21; was a 6 px blue point inside the square, × alone; qa FEEL-LINE-SNAP-MODEL-LOOK) | sketch_mode `a_model_vertex_snapped_to_before_the_first_click_shows_no_cursor_point` |
| The S toolbar: 175 × 62 with a 1 px #ccc border, left at the pointer + 10, top − 30 (behaviours "S key", sketch/38) | = (11-21; was no border, qa S-TOOLBAR-BORDER) | sketch_ui_tests::the_s_toolbar_is_175_by_62_at_the_pointer |
| Leaving into empty canvas: the line's orange goes first, the glyphs ~0.4–0.7 s later | = | sketch_glyph_feel_tests::a_left_lines_glyphs_go_when_the_linger_ends |
| Moving onto a glyph within the linger keeps the row; the glyph hovers yellow, the line stays orange | = | sketch_glyph_feel_tests::a_hovered_lines_glyphs_wait_by_the_pointer |
| The row is placed once where the hover starts (~40 px off) and doesn't follow the pointer | = | sketch_glyph_feel_tests::a_hovered_lines_glyphs_wait_by_the_pointer |
| A dimension label starts moving 5 px from the press [skasm] | = | sketch_label_feel_tests::a_dimension_label_follows_the_pointer_without_a_selection |

### wake-parallel (woken model edge, live2 11-17 14:30) [skasm]

| Finding | Ours | Test |
|---|---|---|
| A woken straight model edge gives no PARALLEL (0.2–3° off, woken or not) | = | snap_matrix_tests::the_sketch_snaps_matrix_matches_live / "wake/model-edge/no-parallel" |
| It gives its end vertices' alignments (VERTICAL with its end) | = | the_sketch_snaps_matrix_matches_live / "wake/model-edge/end-alignment" |

### show-constraints (Show constraints remembered, live2 11-17 14:25)

| Finding | Ours | Test |
|---|---|---|
| The sketch dialog's Show constraints is per user, written when a sketch is committed (✓), not on ✗; off by default | = (`save_options_if_changed` on ✓ only, to the user's config file; `SketchOptions::default` off) | sketch_mode `sketch_options_default_as_live` (the save on ✓: missing, the options are process-wide in tests) |

### hover-pick-1120 (P0, hover reach and priority in iso with the planes shown, live 11-17 20:41)

| Finding | Ours | Test |
|---|---|---|
| A part edge vs the face behind / below it: lights at 5–6 px, stays to 8–10; the face never beats the edge inside reach | = (fixed psui 11-19, live reach-px-1119 / 32b2e16dd, 7c6d6ce55, full-page shots: over the background 5, over its face 7, no hold either way; ours was 7 and held to 10 over both) | feel_tests::a_click_beside_an_edge_selects_what_is_lit (in the iso view: 5 px over the background, 7 over its face, both sides) |
| A sketch point takes over from its line 8 px before the end; beyond the end 6 px; a line 5–7 px, the sketch's plane beyond | = | sketch_hover_feel_tests::sketch_hover_reach_and_priority_as_live |
| A mate connector wins across its drawn triad: 22 px horizontally, 13–14 px vertically, over the face | = (fixed: the Part Studio picked fixed 4 mm axis stubs; now the drawn disc, as the assembly) | feel_tests::a_mate_connector_wins_over_its_face_across_its_disc |
| Through a transparent default plane geometry behind it always wins; the plane lights only where nothing is behind | = | feel_tests::a_block_behind_the_front_plane_lights_through_it, part_faces_and_vertices_light_over_the_planes_behind |
| A block edge behind the Front plane: 5–6 px from the plane side, 4 px from the face side | = | feel_tests::a_block_behind_the_front_plane_lights_through_it |
| Timing: a fast jump lights after the pause (min(5 × average pick, 250 ms)) then one pick | = | app-core viewport::prehighlight_tests::prehighlight_waits_for_a_pause_as_live |

### sel-feel (P0, Part Studio selection, live2 11-17 22:12)

| Finding | Ours | Test |
|---|---|---|
| During a box drag nothing lights; on release the result is selected at once | = | = (live retake on green e86fcb6ed, 19b715f15: 3 drags at 60 fps, the frame the box goes already shows the selection, live/feel/recheck-5c9229069/box-e86fcb6ed.mp4). Earlier ≠ (live retake 11-18 23:17 UTC on green 5c9229069, 60 fps x11grab, live/feel/recheck-5c9229069, 3 drags: each has frames with the box gone and the part not yet selected: 83, 150, 317 ms, then the selection; at load 28, so the gap is longer than unloaded, but live never shows that frame). Fixed psui 11-18 23:23: the 3D frame renders off the UI thread, so the box overlay went a frame or more before the frame with the selection; the released box now stays until a frame submitted after the release is presented (`Viewport::box_held`; `a_box_drag_lights_nothing_and_selects_at_release` checks it stays, then goes) |
| Window box counts on two blocks (28 / 21); a block's 18 / 5 / crossing 13 | = | feel_tests::box_select_takes_what_live_takes (one block; the two-block counts missing) |
| A press whose first move ends over a default plane lights the plane and draws no box until the next move | = (fixed 11-18: was the box on the first move, live2 ours-1118) | feel tests `a_box_whose_first_move_ends_on_a_plane_waits_a_move` |
| A click on a default plane selects it, a second adds; a face then a plane gives both; an empty click clears all | = | sketch_box_feel_tests::midpoint_glyph_and_plane_clicks_in_a_sketch_as_live (sketch mode); list matrix "click / a default plane: Default geometry related" |
| A double-click on an edge selects then deselects, no chain | = | list matrix "double-click / a part: two toggles"; dialogs_feel_tests::a_double_click_on_an_edge_selects_then_deselects_it |
| A double-click on a face shows its feature's sketch, rows related, nothing kept selected | = | sketch_ui_tests::a_face_double_clicked_shows_its_features_sketch, sketch_hover_feel_tests::a_face_double_clicked_draws_its_sketch_through_the_pointer |
| A feature row hovered: rgb(222,241,251), tooltip "Extrude 1 <- Sketch 1", its part outlined rgb(255,198,133) | = | list matrix "hover / the row's tooltip", "hover / the geometry lit 100 ms after, cleared 100 ms after leaving" |
| A part row hovered: the same plus its eye icon and a "Part 2" tooltip | = | list matrix "hover / the row's tooltip" |
| A hidden sketch row hovered: drawn in place, lit; "Sketch 1 (Hidden) is not fully defined" | = | list matrix "hover / a hidden sketch: drawn in place, lit" |
| A feature row clicked: selected rgb(178,221,246), its part related rgb(236,240,244), the part drawn selected | = | list matrix "click / toggles, others kept" (the colours: Look rows) |
| A viewport face / edge clicked relates its feature and part rows, never selects them | = | list matrix "click / a face or edge in the graphics relates its feature and part rows" |
| A sketch region on a face relates only its sketch; its look a pale fill with an orange outline | = | list matrix "click / a sketch region relates only its sketch"; scene edge_looks::a_selected_sketch_region_is_a_pale_fill_inside_an_orange_outline |
| A default plane clicked: its row selected, Default geometry related | = | list matrix "click / a default plane: Default geometry related" |
| Space or an empty click clears both sides | = | list matrix "clearing / a click on empty canvas" |

### dialog-memory (USER P0, feature dialogs remembering the previous value, live 11-17 12:53)

| Finding | Ours | Test |
|---|---|---|
| Fillet Radius remembered across documents as typed (plain or a variable-free expression), metric and inch kept apart | = | sketch_ui_tests::a_remembered_value_never_carries_a_variable |
| A value with a #variable is never remembered: the earlier memory stays | = | sketch_ui_tests::a_remembered_value_never_carries_a_variable |
| A cancelled dialog isn't remembered; a committed one that fails is | = | sketch_ui_tests::only_radius_and_measurement_carry_and_a_cancel_remembers_nothing (the failed one too) |
| Fillet carries Radius and Measurement; not Tangent propagation, overflow, smooth corners, Asymmetric / Partial / Variable | = | sketch_ui_tests::only_radius_and_measurement_carry_and_a_cancel_remembers_nothing |
| Extrude Depth is never remembered (25 mm / 1 in default) | = | sketch_ui_tests::only_radius_and_measurement_carry_and_a_cancel_remembers_nothing |
| A Hole's remembered values: Units / Style everywhere, the diameter only in documents of the same length unit | = | sketch_ui_tests::remembered_hole_values_follow_the_document_units |

### feature-dialogs-1117 (P0, selection boxes, live 11-17 22:52)

| Finding | Ours | Test |
|---|---|---|
| Every dialog opens with its first box active (border rgb(22,81,176), fill rgb(222,241,251)); empty and required: red title | = | dialogs matrix "keys / on opening the first selection field has the keyboard", "look / the first box active: blue frame on pale blue; empty and required, the title red" |
| A click on the toolbar's Undo or Redo (enabled or not) with a dialog open takes the keyboard from its field; the dialog stays (live hist25-dlg-undo-button-state s18) | = | dialogs matrix "fields / a click on the toolbar's Undo takes the keyboard from the field" |
| Hover filtered by the active box: Extrude an edge lights its face; Fillet / Chamfer a vertex lights an edge; Boolean a face lights the part; planes nothing | = | feel_tests::a_dialogs_active_box_filters_what_lights |
| Click adds, click again removes, a third adds back; an empty click changes nothing, the dialog stays | = | dialogs matrix "fields / a selected entity clicked again leaves the field", "fields / an empty click changes nothing" |
| An entry hovered lights its geometry #f2ff80 121–181 ms after, with its name in a tooltip | = | dialogs matrix "fields / a row hovered lights its entity" (ours in the next frame, no time passing) |
| Preview: asked 113–330 ms after the pick | = | dialogs matrix "preview / asked at the pick" (ours in the frame of the pick), "preview / not while typing; Tab sends it" |
| Enter with the keyboard outside a field commits; Esc with a pick cancels and removes the feature | = | dialogs matrix "fields / Enter with the keyboard outside a field commits", "manipulators / Esc with the button held cancels the dialog" |
| Radius focused: the box keeps its active look, an edge click goes into it and takes the keyboard out of Radius | = | dialogs matrix "fields / Radius focused, an edge click goes into the box" |
| Boolean Subtract: picks stay in Tools (no auto-advance); a click on Targets makes it active | = | dialogs matrix "Boolean / Subtract: picks stay in Tools" |

### feature-dialogs-1119 (P0, Extrude / Fillet / Shell / Revolve / Linear pattern, live2 11-19 03:30–04:08) [psui + core]

Block 40 × 30 × 10 plus a Front sketch (10 × 10 rectangle at x 60, a line at x 50), planes hidden (P), F then Z; live on lane 2
(software GL), ours green bd38f88d3 on :125. Times: a 60 fps x11grab of each display, from the click to the first changed frame
(the same recorder for both; live's dialog open from the DOM, white on white), 3 runs each. Evidence live/feel/dialogs-1119/
(orec.py / oan.py, t1.json for live's draw-call frames).

| Item | Live | Ours | Status |
|---|---|---|---|
| Keyboard on opening (Shell, Revolve, Linear pattern; Extrude / Fillet in the Dialogs matrix) | the first selection box active (Faces to remove; Faces and sketch regions to revolve; Entities to pattern); ✓ pale while it is empty; Tab orders as the Dialogs matrix | the same (focus.png) | = |
| A pick in the first box | the box stays active: no move to Revolve axis or Direction (a click on that box first); with Part pattern's Entities active, an edge of the same part toggles Part 1 out | the same | = |
| Dialog open (toolbar click) | 145–270 ms to the dialog in the DOM | 61–136 ms to the dialog on screen | = (faster) |
| Pick → first frame (the pick lit) | 95–352 ms | 7–39 ms | = (faster) |
| Pick → preview drawn: Extrude (Add 25 mm on the top face) | 1.95–2.08 s; settled ~2.3–2.6 s | 0.39–0.91 s; settled 0.79–1.48 s | = (faster) |
| …Fillet (R from memory, the top front edge) | 1.77–2.14 s | 0.21–0.59 s | = (faster) |
| …Shell (top face, 2.5 mm) | 1.35–1.85 s | 0.43–0.65 s; settled 0.53–0.86 s | = (faster) |
| …Revolve (the region, then the line as axis, Full revolve) | 1.59–1.74 s (draw calls: the torus at 0.83–1.28 s, settled 2.4–2.9 s) | 0.31–0.32 s; settled 0.42–0.58 s | = (faster) |
| …Linear pattern (Part 1, Direction the front edge, 25 mm × 2) | 1.68–1.80 s | 0.21–0.41 s | = (faster) |
| Typing during Extrude's arrow drag (button held) | Depth (28.3 mm, selected) takes the typed "40"; further drag moves no longer change it; release keeps 40, Enter "40 mm" (m1-*.png) | the typed 40 is overwritten by the next drag move (29.6 mm) and the release keeps 29.6 (om1-fields.png) | = (fixed psui 11-19: typed over, the drag stops writing; dialogs matrix "manipulators / typing during the arrow's drag wins over later moves"; live recheck 11-19 07:43 on green af11b6d5 (live-scratch/rc19): typed 40 mid-drag, later moves and the release keep 40) |
| Arrow reach, step, no snap to geometry, click flips (Extrude); Fillet's handle | as the Dialogs matrix rows (live manip-feel-1118 / manip-1118b); the same 28.3 mm at the same 30 px drag here | the same | = |
| Instance count "1+2" / "1" / Distance "1 in" | "1+2" kept while focused, "3" after blur; "1" accepted; "1 in" → "25.4 mm" | the same | = |
| Instance count "2.5" | pink rgb(249,235,236), title red, ✓ disabled; tooltip "Enter a valid expression." (x1-p25.png) | the same: pink rgb(249,235,236), title red, ✓ disabled, tooltip "Enter a valid expression."; "1 + 2" still accepted (retaken 11-19 07:06 on green daa1bebd1, rt-p25-e.png / rt-p25-tip.png; was accepted with no error) | = (fixed core 24792169) |
| Shell thickness "1 in" / "-2" / "20" (block 10 mm) | "25.4 mm"; "-2 mm" pink, title red, ✓ off; 20 mm: title red, the part red see-through with red edges, the entry red | the same (osb.png) | = |
| Two Enters in the same instant after typing Depth (preview pending) | the first takes the value, the second is dropped: the dialog stays, "40 mm" selected; from a 150 ms gap the second commits | commits at once | = (fixed psui 11-19: an Enter within 100 ms of the applying one is dropped; `enter_applies_then_the_next_enter_accepts`; live recheck 11-19 07:43 on green af11b6d5 (live-scratch/rc19): two Enters at once: the dialog stays, "45 mm" selected) |
| ✓ clicked right after typing (no Enter) | applies 40 mm, the dialog stays; Enter then ✓ (0–1500 ms) commits | the same | = |
| Enter, then Esc 50 ms later | cancels the dialog (one Esc: the value was sent) | the same | = |
| Re-edit (double-click Extrude 2) | 98–173 ms to the dialog; its first box active | 101–168 ms on screen | = |
| The picked face under the preview (new pick and re-edit) | an orange outline and a warm tint on the face (rgb(129,136,120) at the face's middle; the body above see-through grey) | the orange outline only, the face stays blue rgb(96,129,147) (rcmp2.png) | = (fixed psui 11-19: a warm tint at half, #998f52 fitted to (129,136,120) over our (96,129,147); `an_extrudes_picked_face_is_tinted_under_its_preview`; live recheck 11-19 07:43 on green af11b6d5 (live-scratch/rc19): (136,145,122) at the face's middle under the preview) |
| A picked sketch region while the dialog can't preview (Revolve, no axis yet) | the region orange (selected) | the region red with a red outline (rv.png) | = (fixed psui 11-19: an error that only asks for an input leaves the picks unred; `a_dialog_only_missing_an_input_draws_its_picks_unred`; live recheck 11-19 07:43 on green af11b6d5 (live-scratch/rc19): Revolve with no axis: the region orange, only the axis box red) |
| A closed sketch profile at rest (Sketch 2's rectangle) | filled light grey | outline only (o-view vs g1) | = (fixed psui 11-19: the sketch's own loops filled, (227,230,233) over white; `a_shown_sketchs_closed_loop_is_filled_at_rest`; live recheck 11-19 07:43 on green af11b6d5 (live-scratch/rc19): two closed sketches filled grey at rest) |
| Hidden default planes in the feature list | grey rows, no icon | grey rows with an eye-slash icon on each | = (fixed psui 11-19: the eye only on hover, as a hidden sketch's; live recheck 11-19 07:43 on green af11b6d5 (live-scratch/rc19): hidden Top grey, no icon at rest, the eye on hover) |

### asm-dialogs-1119 (P0, Insert / mates / Group / Measure in an assembly, live2 11-19 04:10–04:22) [asm]

two-blocks asm (Part 1 fixed 40 × 40 × 20, Part 2 20 × 20 × 10), F then Z; live on lane 2 (software GL), ours green bd38f88d3
on :125. Only gaps the Assembly matrices above don't cover. Times: a 60 fps x11grab of each display from the input to the first
changed frame (the same recorder for both), one run each. Evidence live/feel/asm-dialogs-1119/.

| Item | Live | Ours | Status |
|---|---|---|---|
| Insert dialog open (toolbar Insert) | first frame 218 ms, drawn 435 ms | 97 ms | = (faster) |
| Insert's list tools | the search box with a round ⊗ clear, a sort button right of it, three filter icons | a small × clear, no sort button, two filter icons (ins-s.png) | = (fixed 11-19 after live2's recheck (REQUESTS 04:39): the round ⊗ clear; Parts, Sketches and Flat patterns always; the 28 px Sort button right of the box, no tooltip, Name: A → Z (default) / Z → A, kept on reopening; `the_insert_dialogs_studios_sort_by_name_and_keep_the_sort`; live2 retake 11-19 09:20, green bfe09bcd5, live/feel/recheck-1119/asm2: holds, the Sort button right of the search box, Parts / Sketches / Flat patterns (ins)) |
| A Part Studio row clicked, then the pointer into the graphics | the parts follow the pointer, solid orange, 731 ms after the move | the same, 350 ms | = (faster) |
| …at the pointer | nothing drawn at the pointer | a blue six-line star at the pointer (insz.png) | = (live2 recheck 11-19 07:29, green af11b6d52, live/feel/recheck-1119: nothing drawn) |
| The placing click | dropped 943 ms after the click; no new copy follows; "Inserted: 2" | the same, 289 ms | = (faster) |
| After the place, the pointer still over the new instance (dialog open) | nothing lit | the instance outlined orange (hover) (ins-flow.png row 2) | = (live2 recheck 11-19 07:29, green af11b6d52, live/feel/recheck-1119: nothing lit) |
| Esc or ✕ after the place | "Assembly insertion has been cancelled. Restore" blue bubble, still there 12 s on (asm418-insert-cancel-x; a cancelled sketch's: there at 28 s, gone at 31, vw395-orient-normal), the session's instances removed | the same, 30 s (was 5 s) | = |
| ✓ after a placing click that also picked a face | nothing selected (asm418-insert-part1-twice s14; nothing inserted: the selection stays, sc17-auto-size-hole s15) | the same: `insert_ok_keeps_the_dropped_and_the_pending_and_one_undo_takes_both` | = |
| A placing click over another part's face | the new part's box centre on the pointer's ray at the assembly origin's depth, as over empty space (asm418-insert-two-parts, -part1-twice) | the same: `placing_puts_the_box_centre_on_the_ray_at_the_origins_depth_over_a_face_too` | = |
| Hovering a face with the mate dialog open | the face outlined once (thin orange); corner and midpoint dots filled white with a grey ring, the centroid's disc and triad; 516 ms after the move (more at 1133) | dots hollow (no white fill), the face outlined twice (a light orange band); 697 ms (hz.png) | = (live2 recheck 11-19 07:29, green af11b6d52, live/feel/recheck-1119: dots white with a grey ring, the face outlined once, the disc and triad) |
| After the first pick | the picked connector drawn faded (small disc and axes), the whole instance outlined orange | a full-size bright RGB triad, no disc, no outline (hz.png row 2) | = (fixed 8f27d450; live2 retake 11-19 12:27, green d6bf1d4c7, recheck-1119/asm2/fc-*: the first-picked connector at alpha 0.207 (live 0.20) over the picked face filled yellow (232,167,38), live (229,183,37)) |
| The second pick → the part jumps (Fastened, top face onto top face) | 2.18 s | 0.23–0.48 s | = (faster) |
| A (flip) | 1.0 s to the flipped place | 0.35 s | = (faster) |
| Offset ✓ then Z "5+5" + Enter | three fields X / Y / Z, then Rotate about X, Rotation angle; "(5+5) mm" kept while focused, "10 mm" after blur; moved 941 ms after Enter | the same; 350 ms (off.png, ozf.png) | = (faster) |
| The mated part inside the fixed one | only its orange edges, through the fixed part | a light see-through orange fill as well (oz.png) | = (live2 recheck 11-19 07:29, green af11b6d52, live/feel/recheck-1119: only its orange edges) |
| Type list | Slider … Fastened, Parallel, the current one highlighted | the same (ty.png) | = |
| Fastened → Revolute | re-solved 1.11–1.24 s; offset and flip kept | 0.20 s, the same values | = (faster) |
| A connector chip hovered | its face lit yellow-green; tip "Mate connector of Part 1 <1> (Click to edit)" right of the chip, same line | the face not lit; the tip below the row (chip.png) | = (fixed 11-19 after live2's recheck: the tip right of the chip; a hovered row's face drops the selection's orange for the yellow-green, `a_selected_face_of_a_hovered_selection_row_is_yellow_green`; live2 retake 11-19 09:20, green bfe09bcd5, live/feel/recheck-1119/asm2: holds, the top face yellow-green, the tip right of the chip on its line (chip)) |
| ✓ | dialog closed 573 ms, settled 1.0 s | 0.08–0.27 s | = (faster) |
| Group with Part 1 (fixed) and Part 2 (Revolute 1 on them), on opening | "Group 1" with Instances Part 1 <1>, Part 2 <1>; errors shown at once: Revolute 1 and Group 1 red with "!", Mate features ⬇ and the root badge red; "… has error: Mate cannot be added between member of same group. (Hidden)" | the dialog the same; no error until ✓ (grp.png) | = (fixed 11-19 after live2's recheck: the errors at once; Group 1's own row red bold with "!" while its members are mated; `the_group_dialog_shows_its_errors_as_it_opens_and_ok_clears_the_selection`; live2 retake 11-19 09:20, green bfe09bcd5, live/feel/recheck-1119/asm2: holds, Group 1 red bold with "!" while the dialog is open, Fastened 1 red (grp2)) |
| Group ✓ | the selection cleared; both rows faded red with "!" | both instances stay selected; Group 1's tooltip (same words) in a white box below the row, not the grey-blue bar right of the list (gok.png, ogt.png) | = (fixed 11-19 after live2's recheck: the selection cleared, the rows red, the tip bar right of the list: the mate rows' wrappers span the list, `a_mate_row_spans_the_list`; live2 retake 11-19 09:20, green bfe09bcd5, live/feel/recheck-1119/asm2: holds, the tip bar right of the list, bold, grey-blue (gtip2)) |
| Two perpendicular faces selected (bottom-right summary) | "Perp planes angle: 90.000 deg" | "Perp planes angle: 90°" (the Part Studio says "90.000 deg") (mz.png, opsz.png) | = (live2 recheck 11-19 07:29, green af11b6d52, live/feel/recheck-1119: "Perp planes angle: 90.000 deg") |
| Measure panel ([) with the same two faces | top at y ≈ 355, left of the right strip; Perp planes angle, Area 1600.000 mm², Max dist 60.000 mm with X / Y / Z, then Min dist 0.000 mm with no components | top at y ≈ 545 (190 px lower); Min dist first with X / Y / Z all 0.000, then Max dist (mpz.png) | = (fixed 11-19 after live2's recheck: the order; the panel hangs from y 355 (279 px into the graphics area), 13 px from the right, over the right strip, growing down; `the_measure_panel_hangs_from_a_fixed_top`; live2 retake 11-19 09:20, green bfe09bcd5, live/feel/recheck-1119/asm2: holds, x 1687–1907, top y 355 (live 1686–1905, 353) (meas)) |
| Coplanar tops after the mate (Part 2's top flush with Part 1's) | Part 1's face drawn, Part 2's top edges on it | Part 2's grey face over it with a blue sliver at one corner (z-fighting) (ok.png) | = (live2 recheck 11-19 07:29, green af11b6d52, live/feel/recheck-1119: Part 1's face drawn, Part 2's top edges on it, no z-fighting) |

### drw-tools-1119 (P0, everyday drawing tools, live2 11-19 04:24–04:39) [studios]

hole-plate (40 × 40 × 20 mm, Ø10 through) › Create Drawing of Part 1…, ANSI_A_INCH.dwt, Suggested views; live on lane 2
(software GL), ours green bd38f88d3 on :125. Only gaps the Drawings rows above don't cover. Times: a 60 fps x11grab of each
display from the input to the first changed frame (the same recorder for both). Evidence live/feel/drw-tools-1119/.

| Item | Live | Ours | Status |
|---|---|---|---|
| Suggested views (OK → views) | Top, Front, Right, Isometric in the same places, 1:1, the hole's centre mark added in the Top view; the sheet at 5.05–5.25 s, the views at 5.25 s, the centre mark at 15.5 s | the same layout and centre mark, all at 0.38–0.46 s (cc.png) | = (faster) |
| Dimension, point to point (two vertices of the Front view): the vertex hovered | a tan disc on the vertex only | the disc, and the vertex's edge lit orange (p2p.png) | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: the disc alone, the edge not lit) |
| …the view's edges while the tool is on | nothing on them (midpoints only after Shift+Q) | small red ticks at the edges' midpoints | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: no marks on the edges) |
| …the picked points while placing | tan discs on both; the value bold; the preview 232 ms after the pointer moves | the second point a red ✕, the first a red +; the value regular; 209 ms | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: tan discs on both, the value bold) |
| …after the placement click | placed 0.63–0.76 s after the click; the new dimension stays selected (bold) with a small "±0.1" button above it | placed 0.22 s after it; not selected, no button | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: the dimension stays bold and selected with its ±0.1 button) |
| Diameter (the hole's circle in the Top view) | the circle lit orange, the leader and "Ø.394" bold following the pointer (237 ms); placed with a jogged leader | the circle lit blue-violet, the text regular (169 ms); placed the same (dimg.png) | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: the circle orange with the hourglass, "Ø.394" bold; the hover's centre dot is under rad-note's pick row) |
| Dragging a placed dimension's text (80 px right, 32 up) | the line follows up, the text along it to the right end over the arrow; drawn plain black while dragging | the same place; drawn highlighted tan with grips and the ±0.1 button while dragging (dt.png) | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: drawn plain black while dragging) |
| Double-click → the palette; "2X " typed + Enter | the palette under the text (prefix box, value 1.575 ▾, tolerance, Ø ←X→ (XX) [XX] row); "2X 1.575" | the same palette and result (ov.png) | = |
| Callout: an edge's reach for the leader | the edge lights orange from 5 px (6: not) | from 4 px (5: not) | = (fixed 9811359dd + 0e754c573; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2/Cco-*: ours' edge at x 702 lights at 696 (6 px), not 695 (7 px), as live; earlier: live2 retake 11-19 09:22, green bfe09bcd5 with 1aef7f70, recheck-1119/studios/callout: measured from the edge itself, live's edge is at x 701 and lights with the pointer at 695 (6 px), not 694 (7 px); ours' edge is at x 702 and now lights at 695 (7 px), not 694 (8 px). Before 1aef7f70 ours lit at 696 (6 px) = live: my original 5 vs 4 px came from the pointer offsets, not the distance to each edge. So the reach should go back to the other tools' 6 px.) |
| Right-click a dimension | Edit…, Paste as table, Unbreak dimension, Add jog │ Add comment │ Clear selection, Zoom to fit, Delete | the same without Add comment (cloud) (vm.png) | = |
| Dragging the Front view 60 px right, 36 down | its dimension follows; Top follows in x, Right in y; the Isometric view stays where it is | the dimension, Top and Right the same; the Isometric view also moves 60 px right (vmv.png) | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: Top follows in x, Right in y, the Isometric stays) |
| Section view: the cut on the Top view's top-edge midpoint, placed left | preview 251 ms after the move; after the click a grey box at 3.4–3.7 s, hatched only after >10 s; "SECTION A - A" under it, A arrows on the cut | preview 199 ms; hatched at 0.34 s; the same label and arrows (svp.png, svz.png) | = (faster) |
| The cut line hovered (inside the parent view) | the line lit tan with grips at its ends and arrows; the section view framed light blue | the line not lit; the section view framed tan (sl.png) | = (fixed 11-19 4fc2ea4f: the line, arrows and letters tan, tan grips at both ends of each arrow, the light-blue grip on the point the line follows; live2 retake 08:20 had the grip at the line's outer end, no arrow grips, black arrows; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, the line, arrows and letters tan, tan grips at the arrows, the light-blue grip where the line meets the view, the section framed light blue (Ssl-hover)) |
| A press-drag on the cut line's body (40 px left; again 20 px, in the middle and a quarter along) | the line doesn't move and nothing is lit while held; the release leaves the line itself selected, orange with its arrows, its section framed blue, the parent not: as after a plain click; no undo step (live2 hm1225-drw-sectmid, two takes alike; the older reading, the parent view selected, came from one take) | selected the parent view | = (`feel.rs`: the drag leaves the same picture as the click) |
| A section's parent view selected: the hole's centre mark (live2 11-19 08:32, drw-tools-1119/centermark-sel/) | a click on the view's blank inside, pointer away: the circle orange, its centre a filled tan dot, no grips; a plain click on the cut line selects the line (tan, grips at its ends and arrows, a blue dot at the hole centre it was snapped through); a press-drag on it selects the view and shows the line's grips with that blue dot | four orange grips on the circle's quadrants and a blue centre (recheck-1119/studios/cutline-after-drag) | = (fixed 11-19 4fc2ea4f + next: the view selected shows the orange centre dot and no grips; the cutting line's grips and blue anchor while its selected parent is under the pointer; a plain click on the line selects the line itself, tan with its grips and anchor (`Sel::CutLine`); live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, a blank click: the circle orange, a tan centre dot, no grips; a plain click on the line: the line tan with its grips and the blue anchor (cm-1, cm-2)) |
| Hatch region: hovering inside the Front view | no feedback | the view's tan hover frame (hc.png) | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: no frame) |
| …the click | the region hatched tan, no outline, 1.12 s; Esc cancels | hatched tan with a pale-yellow region outline, 0.37 s; Esc cancels | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: hatched tan, no outline) |
| Edge to edge centerline (the Front view's left then right edge) | no preview while the second edge is hovered (only the edge lit); after the click the centerline midway, ~10 px past the view top and bottom, kept selected with blue grips | the centerline previewed while hovering the second edge; the same line, not selected | = (fixed 11-19 4fc2ea4f: two edges always; ours had taken a hole's axis from the first plate edge and drawn it at once; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, both edges tan, no preview, the new line selected after the click (Hcl-hover2, Hcl-after-click)) |
| Radial dimension, Shift+R (live2 05:0x–05:2x, the session-drw-1119 plate: 80 × 50 × 10, Ø12 hole, ANSI_A_MM 1:2; ours green b173e2970 on the same plate built by CLI) | the Dimension button lit 503 ms after the key | lit 108 ms | = (faster) |
| …the hole circle hovered, then picked | hover: the circle tan. Pick: the circle stays tan, a red-orange hourglass mark (an ✕ closed top and bottom) on the circle at the pick spot, existing dimensions get small orange + marks at their extension-line ends; "R6" in bold hangs on the pointer with its leader; 153 ms | hover: the circle tan and a tan dot at its centre. Pick: the circle blue-violet with the tan centre dot, no pick mark, no + marks on other dimensions, "R6" regular; 179 ms (rad-note/Or-*.png) | = (fixed 11-19 4fc2ea4f: no centre dot on a hovered circle for any dimension tool; the + marks: row below; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, Radial and Dimension: the circle tan with no centre dot; the pick's hourglass, the value bold (r-hover, d-chover2)) |
| …the + marks after the pick (live2 11-19 08:30, inch drawing, rad-note/plus-*.png) | only after a pick (Radial or Dimension on a circle, Dimension on an edge; none for a vertex pick, none on hover), on every dimension of the sheet (other views too): a linear one at its text centre and at its dimension line's end arrow tip (80: the right end, 50: the bottom end), a Ø leader and an angle at the text centre only; they stay while placing and snap it (pink alignment lines, a red ✕) | none | = (fixed 11-19: after a circle or edge pick, + marks on every dimension of the sheet: a linear one's value centre and its far end, the others' value centre; snap points while placing (`dimension_pick_marks`); live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, + marks at 1.575's value centre and far end and Ø.394's value, a pink snap line and red ✕ while placing (r-picked, d-cpicked2)) |
| …placed (text at the pointer, leader with a shoulder) | 683–800 ms; the leader from the circle to the text, the same shape as ours | 211 ms, the same leader and text | = (faster) |
| Note text entry: paste and typing | Ctrl+V pastes the clipboard into the box: first frame 327 ms, settled 760 ms; a typed key shows at 392 ms (xdotool and CDP keys both reach the box); the box grows to the text; Ctrl+A doesn't select the box's text | paste 114 ms, a key 91 ms, BackSpace 66 ms; the box grows to the text | = (faster) |
| …the text box and its ruler | a thin solid box; the ruler a grey bar with the L tab stop inside its left end, ticks, ◁▷ at the right end | a dotted box; the L in a separate square left of the ruler, a blue marker at the ruler's right | = to retake [studios] (fixed 11-19 4fc2ea4f: ticks every 1/8 in / 1/2 in (4 / 10 px, centred, #404040) only over the box's white band framed #5c5c5c / #808080, ◁▷ dark on the grey tail, the indent markers inside the band; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: the band, ticks, indent markers and L hold; the tail's ◁▷ then still an outlined ◇ split by a bar, live two small filled triangles: fixed f96abd03, two small filled triangles; live2 note-ruler-1210 on green f805605c0: the 2 px gap and the grey hold, live's triangles are 6 × 8 outlined #2b2b2b with a #808080 fill: fixed 12-10, 14 × 8, a press anywhere on it drags the width (`the_note_rulers_width_handle_is_lives_size_and_drags_from_its_middle`); open lead: live's tail is 26 px with the handle centred between two dark verticals, ours 44 px with the handle near its left, from one crop) |
| …✓ in the Note dialog | the dialog closes and the note is committed; the Note tool stays on with a "NOTE" placeholder under the pointer; 439–872 ms | the same (dialog closes, note committed, "NOTE" placeholder under the pointer); 132–215 ms | = (faster) |
| …Esc after ✓ | the tool ends and the new note is left selected (grips) | the tool ends and nothing is selected | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: the note left selected with grips; after ✓ the "NOTE" placeholder hangs on the pointer as live's) |

### doc-feel-1119 (P0, document-level everyday actions, live2 11-19 05:25–05:46) [studios]

Live on lane 2 (a scratch copy: a 40 × 30 × 10 block, V1, Fillet 1; the account's "Owned by me" list); ours green b173e2970 / c97ae9b44
on :125 (a 14-document folder through NOSHAPE_DOCUMENTS_DIR; a block + fillet + V1 built by CLI). Gaps only: document open and tab
switch times, the tab drag, the Versions rows' look and the undo steps inside a tab are in rows above. Times: a 60 fps x11grab of
each display from the input (the same recorder for both). Evidence live/feel/doc-feel-1119/ (L* live, O* ours).

| Item | Live | Ours | Status |
|---|---|---|---|
| Documents list, the default sort | newest first, a ▼ beside "Modified" | newest first, no arrow on any header | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: ▼ beside Modified from the start) |
| A column header hovered | the cell greys, a grey ▲▼ pair beside its name and a ⋮ menu at its right end (L03) | the cell greys only (O03) | = (fixed 11-19: the ⋮ at a hovered header's right end, row below; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, the grey cell, ▲▼ and the ⋮ at its right end) |
| …its ⋮ menu (live2 11-19 08:30, L40–L44) | ag-grid's column menu under the 16 px icon: Name (sorted) Sort ascending, Clear sort / Autosize this column, Autosize all columns / Choose columns…, Reset columns; Modified and Modified by Sort ascending, Sort descending / Pin column › (No pin, Pin left, Pin right) / Autosize ×2 / Remove column, Choose columns…, Reset columns; Owned by without the sort items; the sorted column's own direction left out. Choose columns… a 200 × 300 panel: all box, Search…, Modified ✓ Modified by ✓ Owned by ✓ Type ☐ Description ☐, drag handles | no ⋮ | = [studios] (fixed 11-19: the ⋮ menu's items per column as live (`header_menu_items`), sorts (Modified by too), Clear sort, Autosize, Remove column, Choose columns… (the + Add panel), Reset columns; left: a pinned column moves to its side but doesn't stay put while the table scrolls sideways; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: the menus hold (Modified by: Sort ascending / descending, Pin column ›, Autosize ×2, Remove column, Choose columns…, Reset columns; Name without Pin / Remove); the pinned column while scrolling sideways: fixed b5440871, pinned columns stay at the table's edges; psui 12-10: pinned by `pinned_columns_stay_put_while_the_table_scrolls_sideways`) |
| Sort by Name: click, click again | A→Z with ▲, then Z→A with ▼, case-insensitive ("uip Bracket" before "ui2 crumbs" in Z→A); the list redrawn 169 / 137 ms, thumbnails settled ~1.4 s | the same orders and arrows; 60 / 59 ms | = (faster) |
| Search box: click, type, Enter | focused with a 2 px blue rgb(62,148,255) border; no suggestion list while typing, a ⊗ clear at the right; Enter shows "Search results in Owned by me" with Part number and Revision columns and the match bold in the names: 560 ms, settled 1.5 s | the same page, columns and clear button; 51 ms; a 1 px grey border when focused; the match not bold (O06–O08) | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: 2 px rgb(62,148,255) when focused, "doc-feel" bold in the name) |
| A tab's right-click menu (Part Studio) | Delete; Open in new browser tab, Rename, Properties…, Show code; Duplicate, Copy to clipboard; Select as document thumbnail; Move to document…, Export…, Create task…; shown 58 ms | the same items and separators in the same order, without the cloud's Create task…; 85 ms | = |
| Tab › Rename | an input 157 × 21 over the name, the whole name selected, a thin dark border; typing + Enter commits (the tab redrawn 107 ms) | the whole name selected, a blue rounded focus border; Enter 71 ms (O11) | = (fixed 11-19 4fc2ea4f: border rgb(22,81,176), 4 px nearer the icon; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, the border rgb(22,81,176), the box right after the icon) |
| Tab › Duplicate | "Body Copy 1" right after the source; the source stays the active tab; the new tab at ~130 ms | the same name, place and active tab; 83 ms | = (faster) |
| + menu | 207 px wide: Applications ›, Create Material Library, Feature Studio, CAM Studio, PCB Studio, Render Studio; Create Part Studio, Assembly, Variable Studio, Drawing…, folder; Import… | the same local items in the same order (no cloud apps), 252 px wide | = (live2 retake 11-19 08:20, green adbba7ce3, live/feel/recheck-1119/studios: 207 px) |
| + › Create Part Studio / Create Assembly | inserted right after the active tab and opened; the lowest free name ("Part Studio 1" again after the first was renamed, "Assembly 2"); the tab ~130 ms, the canvas settled 4.9 / 5.0 s | the same place, names and activation; settled 0.34 / 0.26 s | = (faster) |
| Undo across tabs: delete Fillet 1 in a Part Studio, go to an assembly, Ctrl+Z; back, Ctrl+Z | each tab has its own history: Ctrl+Z in the assembly does nothing; back in the Part Studio it restores Fillet 1 (191 ms, settled 641 ms). A reload empties the history (the undo arrow greys) | the same; 102 / 185 ms | = (faster) |
| Ctrl+Z after a tab rename or a new tab | changes nothing (tab operations aren't undo steps) | the same | = |
| Versions and history panel opened (left strip, top icon) | the panel at 318 ms, settled 1.5 s; rows Main / V1 / Start | the same rows; 218 ms | = (faster) |
| A version row hovered | the row lit at 307 ms; the tooltip at **2.27 s**, two lines: "Open version V1" and the version's description | the row lit at 133 ms; the tooltip at 0.62 s, "Open version V1" only (O31c) | = (fixed 11-19 4fc2ea4f: 300 px wide with a description; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/studios2: holds, the tooltip 300 px, "Open version V1" band over the description) |
| Create version… (left strip, second icon) | "Create version from Main": Name "V2" focused and selected, Description (Maximum of 10000 characters), the merging note, Create / Create version and edit properties / Cancel; 575 ms, settled 1.0 s | the same dialog and focus; 147 / 364 ms | = (faster) |
| …Create | the V2 row in the panel at 1.9 s | 133 ms | = (faster) |

### nav-feel-1119 (P0, viewport menus and looks with nothing selected, live2 11-19 07:00–07:06) [psui]

Live on lane 2 (a 40 × 30 × 20 block with Sketch 2, one line on Top, shown; iso, planes hidden, F); ours green daa1bebd1 on :125 with
the same model by CLI and the same view (the pictures agree to the pixel). Already in rows above, not retaken: orbit (3 turns a
diagonal, inertia 0.77), pan 1:1, a wheel notch 2^(1/12) about the pointer, the view cube's targets and press rules, 500 ms
animations for F / Zoom to fit / named views, a face's double-click, the highlight colours and pixel bands. Times: a 60 fps x11grab of
each display from the right-click to the menu's first frame. Evidence live/feel/nav-feel-1119/ (L* live, O* ours).

| Item | Live | Ours | Status |
|---|---|---|---|
| Right-click → menu drawn (face, edge, vertex, empty space, sketch line, Parts row) | 106–151 ms (live cov-1120 R7: a feature row, the tab, empty graphics; the older 447–844 ms take was a slower lane) | 69–138 ms | = (faster) |
| Face menu, nothing selected | Edit Extrude 1…, Edit Sketch 1…, Show dimensions, Show dependencies of Extrude 1… │ New sketch…, Offset plane…, Extrude…, Revolve… │ Hide Part 1, Isolate…, Make transparent…, Section view… │ Copy Part 1 │ Create Drawing of Part 1…, Export as DXF/DWG…, Export… │ Where used for Part 1… │ Select ▸, Select other… │ Add comment │ Zoom to fit, Zoom to selection, View normal to │ Delete Part 1…, Delete Extrude 1 │ Assign material for Part 1…, Edit appearance for Part 1…, Add appearance to face… | the same items and groups (no Add comment: cloud) | = |
| …"Where used for Part 1…" / "Where used…" (face, edge, vertex, Parts row menus) | with its icon (a part with a ?) | no icon | = (fixed psui 11-19: our own drawing, menu-where-used.svg; test where_used_has_its_icon; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/psui-nav: holds, the icon on the face menu (O-face)) |
| …a menu too tall to fit below the pointer (the face menu, 627 px, pointer at y 520 of 1079) | flipped above the pointer and stopped at the window's top: y 2–629, over the pointer | moved up only until it meets the window's bottom: y 476–1079 | = (fixed psui 11-19: flipped above, stopped at the window's top; chrome matrix "context menu / too tall for below the pointer…"; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/psui-nav: holds, the 604 px face menu at y 1–604, above the pointer at 520 (O-face)) |
| Edge menu, nothing selected | Edit Extrude 1…, Edit Sketch 1…, Show dimensions, Show dependencies… │ Hide Part 1, Isolate…, Make transparent… │ Copy Part 1 │ Create Drawing of Part 1…, Export… │ Where used for Part 1… │ Select ▸, Select other… │ Zoom to fit │ Delete Extrude 1; at the pointer + (0, 2) | the same items, groups and place | = |
| Vertex menu, nothing selected | the edge's, plus Add comment after Select other…, Delete Part 1… before Delete Extrude 1, and Assign material / Edit appearance for Part 1… at the end; flipped above the pointer at the bottom | the same (no Add comment), flipped the same way | = |
| Empty-space menu | Show all │ Select ▸ │ Zoom to fit, Isometric | the same | = |
| A shown sketch's line (Sketch 2, not editing), nothing selected, right-clicked at a quarter of its length (retaken 07:11: the first take was at its exact midpoint, see the next row) | Edit Sketch 2…, Copy sketch entities, Show dimensions, Show dependencies of Sketch 2… │ Hide, Hide other sketches, Hide all sketches, Curve/surface analysis… │ Create Drawing of Sketch 2… │ Select other… (no Select ▸) │ Add comment │ Zoom to fit, Zoom to selection, Align view with vertical axis │ Delete Sketch 2 │ Edit sketch appearance… (L3-line-quarter-menu.png) | (at the midpoint, green daa1bebd1) the same items but Hide other / Hide all sketches missing and Select ▸ above Select other… | = (fixed psui 11-19: the hide rows always, Select other… alone; test a_sketch_lines_menu_and_its_midpoints; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/psui-nav: holds at a quarter, Hide other / Hide all sketches, Curve/surface analysis…, no Select ▸ (O-line-quarter)) |
| …right-clicked at its exact midpoint (after a 1.2 s rest; the hover still lights the whole line) | the midpoint's menu: Edit Sketch 2…, Show dimensions, Show dependencies… │ Hide, Hide other sketches, Hide all sketches │ Create Drawing of Sketch 2… │ Select ▸, Select other… │ Zoom to fit │ Delete Sketch 2 │ Edit sketch appearance… (no Copy sketch entities, Curve/surface analysis…, Zoom to selection, Align view…; L3-line-mid-menu.png) | the line's menu | = (fixed psui 11-19: within 4 px of a straight line's midpoint, the midpoint's menu; test a_sketch_lines_menu_and_its_midpoints; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/psui-nav: holds, the midpoint's menu (O-line-mid)) |
| A shown sketch's line ends at rest | each end a grey dot about 4 px across (rgb 153) | no end dots, the line only | = (fixed psui 11-19: a free end a 4 px dot in the sketch's colour, shared ends none; scene test curve_ends_and_shared_corners_are_dotted; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/psui-nav: holds, a ~4 px rgb 153 dot at each free end (O-rest); 11-22 live behaviours "psui exited sketch dots and fill": a rectangle's shared corners dotted too, after a click and a reload (qa SKETCH-ON-FACE-EXITED-LOOK)) |
| Parts row menu (Part 1) | Rename, Properties…, Assign material…, Edit appearance… │ Copy here…, Copy Part 1 │ Create Drawing of Part 1…, Export…, Where used…, Create task… │ Hide, Isolate…, Make transparent… │ Add comment │ Zoom to selection │ Delete… | the same (no Create task…, Add comment) | = |
| …the row's eye icon while its menu is open | hidden (shown on the hovered row before the right-click) | still shown | = (fixed psui 11-19: not drawn while its menu is open; list matrix "menu / a Parts row's eye goes while its menu is open"; live2 retake 11-19 13:49, green 820b8a356, live/feel/recheck-1119/psui-nav: holds, no eye while the menu is open (O-parts)) |
| A face hovered | the fill unchanged, the face's boundary edges #FFC685 | the same (#F8C181 blended on the 1 px rim) | = |

### featurelist-feel (feature list, live2 11-17 23:25)

| Finding | Ours | Test |
|---|---|---|
| Rollback bar held: a chip follows, the insertion line shows, the bar stays, nothing greys | = | list matrix "rollback bar / while held nothing moves or greys" |
| On release the bar moves, the rows below grey (rgb(154,154,154) italic), the Parts list follows | = | list matrix "rollback bar / on release the rows below grey and the Parts list follows" |
| The bar is #b8b8b8 away from the pointer (rolled back or at the end), #c8d9e2 hovered | = | `sketch_ui_tests::the_rollback_bar_is_grey_and_light_blue_grey_while_hovered` |
| It drops between any features or above the first, never into Default geometry | = | list matrix "rollback bar / above the first feature", "rollback bar / onto default geometry: the top" |
| A reorder the history can't take is accepted, then fails red rgb(170,37,45) with a warning triangle, no message | = | list matrix "drag / a reorder the history can't take: red, no message" |
| A sketch dragged onto Default geometry: nothing | = | list matrix "drag / onto default geometry: nothing" |
| Double-click opens the dialog at (246, 79), 220 wide, right of the list; its rows edited / related | = | list matrix "double-click / the dialog right of the list, 220 px wide" |
| Rename: 178 × 24 inline, all selected; Enter and a click elsewhere commit; F2 nothing; the tooltip gains "[Extrude]" | = | list matrix "rename / Enter commits", "rename / a click elsewhere commits", "keys / F2 on a selected row: nothing", "hover / a renamed feature's tooltip has its type" |
| Suppress: grey italic struck through; the menu then offers Unsuppress | = | list matrix "suppress / from the menu, then Unsuppress" |
| Autoscroll (fl-autoscroll-1118): a 60 px zone, ~200 px/s, ~390 past the edge, running with the pointer still | = | behaviors::tests::autoscroll_speeds_as_live |
| The drop slot is picked only by a move: a list autoscrolled under a still pointer carries the line away and a release drops there | = (fixed 11-18: ours dropped at the row under the pointer; live recheck 11-19 07:43 on green af11b6d5 (live-scratch/rc19): Fillet 3 dropped at the carried line (after Extrude 6), not at the row under the pointer (Extrude 5). Held until the list reaches the top, the pointer then over Default geometry: live drops at the carried line too (live2 hm1222-listdrag2), ours dropped nothing until 12-22) | list_feel_tests::a_list_scrolled_under_a_still_drag_drops_at_its_line, a_drag_carried_over_default_geometry_drops_at_its_line |

### doc-level-1117 (tab switch, undo / redo, regeneration feedback, live2 11-17 23:36)

| Finding | Ours | Test |
|---|---|---|
| A tab switch: the old element goes at once, the list fills, the canvas last, no spinner [studios] | = (green c7d388e8, live2 ours-1118: block-drawing, drawing → Part Studio 1: list, canvas and toolbar change together in one frame at 0.17 s, no spinner; live's list-then-canvas order is its loading, not a target) | app workspace_tests `a_tab_switch_shows_the_new_tab_in_its_first_frame` |
| Ctrl+Y redoes, Ctrl+Shift+Z doesn't (Shift+⌘Z on a Mac); no toast on undo or redo | = | app-core actions::tests::shared_keys_follow_lives_list_per_os; list matrix "undo / a rename is one step, no toast" |
| A rename is one step; hiding a part is one step; a view change or a selection is none | = | list matrix "undo / a rename is one step, no toast", "undo / hiding a part is one step", "undo / a view change or a selection is no step" |
| A reorder, a rollback move and a delete are one step each, Ctrl+Y redoes them; Delete with dependents (menu or key) asks nothing (live featurelist-1125) | = | list matrix "undo / a reorder is one step, Ctrl+Y redoes it", "undo / a rollback move is one step, Ctrl+Y redoes it", "menu / Delete with dependents: gone at once, no dialog; Ctrl+Z brings it back, Ctrl+Y deletes again" |
| In a dialog with the keyboard in a value field Ctrl+Z does nothing; Esc then cancels | = | sketch_ui_tests::undo_does_nothing_while_a_dialog_control_has_the_keyboard |
| Regeneration: the old model stays drawn; the working spinner from ~0.75 s (900 ms in live's code), centred low; rows ungrey when done | = | sketch_ui_tests (the spinner's state around a cancelled run, ~2563); its delay and place: the_working_spinner_shows_900_ms_into_a_regeneration_centred_low |

### rb-followup (rollback bar follow-ups, live 11-18 00:27)

| Finding | Ours | Test |
|---|---|---|
| Released over Default geometry (expanded or collapsed) it lands at the last legal slot the line showed: the top for a normal drag | = | list matrix "rollback bar / onto default geometry: the top" |
| Its colour: #b8b8b8 away (rolled back or at the end), rgb(200,217,226) hovered | = | `sketch_ui_tests::the_rollback_bar_is_grey_and_light_blue_grey_while_hovered` |

### spinner (the working spinner, live's client code, 11-18 00:20)

| Finding | Ours | Test |
|---|---|---|
| One spinner, shown 900 ms after a call starts (none if it finishes sooner); body loading and box select at once | = | sketch_ui_tests::the_working_spinner_shows_900_ms_into_a_regeneration_centred_low (a regeneration; body loading and box select: missing) |
| Its look: 50 × 50 rgba(255,255,255,0.75), radius 10, 40 px above the bottom; a 30 px ring rgb(215,215,215) with a blue quarter, 1.1 s a turn, no pulse | = | sketch_ui_tests::the_working_spinner_shows_900_ms_into_a_regeneration_centred_low (box and place); app-core `display_cache::tests::the_spinner_is_a_grey_ring_with_a_blue_quarter_turning_in_1_1_s` (colours and turn) |

### parts-list-1118 (Parts list and appearance, live 11-18 01:47)

| Finding | Ours | Test |
|---|---|---|
| Part rename: whole name selected; Esc cancels, Enter commits, a click away commits | = | list matrix "Parts list / Rename: whole name selected, Esc cancels, Enter commits", "Parts list / a click away commits a rename" |
| Shift+N on a selected part renames; F2 nothing | = | list matrix "Parts list / Shift+N renames a selected part, F2 nothing" |
| A part hovered in the graphics leaves its row untinted | = | list matrix "Parts list / a part hovered in the graphics leaves its row as is" |
| Dragging a part row does nothing | = | list matrix "Parts list / parts can't be dragged" |
| A face's menu ends Assign material / Edit appearance / Add appearance to face… | = | menus tests (ctx-menus-1117 rows) |
| Add appearance to face…: "Face appearance 1", 220 × 401 at (246, 79), chip "Face of Extrude 2"; a swatch recolours only that face; no feature row | = | dialogs matrix "Appearance / a face's: a feature-style dialog that recolours the face at once, no feature row" |
| Material search: Down moves, Enter picks; no appearance preview; Esc discards | = | dialogs matrix "Material / Down and Enter pick the next match, no preview, Esc discards" |

### dialog-keys-1118 (keyboard in feature dialogs, live 11-18 01:52)

| Finding | Ours | Test |
|---|---|---|
| On opening (new or edit) the first selection field has the keyboard | = | dialogs matrix "keys / on opening the first selection field has the keyboard" |
| "10 in" kept while focused, "254 mm" on blur; "2*#w" → "10 mm" on blur | = | fields matrix "Enter: the expression, its unit added", "blurred: the value in the document unit, 3 decimals" |
| "5+": fine while typed; on Enter pink rgb(249,235,236), title red rgb(170,37,45), no tooltip | = | fields matrix "invalid: '5+' fine while typed, pink with a red title on Enter" |
| "#zz" + Enter opens Create variable; the field stays pink | = | fields matrix "unknown variable: '#zz' + Enter opens Create variable" |
| ↑ +1, ↓ −1, Shift +10, Ctrl +0.1, Alt +1; "1 in" ↑ gives "26.4 mm"; uncommitted text not stepped | = | fields matrix "arrow keys step the value", "arrow keys: Ctrl a tenth, another unit stepped in the workspace's, typed text not at all"; app-core quantity_field inch steps |
| Tab from Depth: ± → the five checkboxes → help → out to the header; End type, the field, tabs, ✓ / ✗ skipped; Shift+Tab back | = | dialogs matrix "keys / Tab from Depth, then out of the dialog; Shift+Tab back" |
| Space on a focused checkbox toggles it | = | dialogs matrix "keys / Space toggles a focused checkbox" |
| End type by keyboard: search box focused, ↓ moves, Esc no change | = | dialogs matrix "keys / a dropdown: its search box focused, Down moves, Esc changes nothing" |
| Ctrl+Enter in a value field is plain Enter (macOS too since 11-18 06:xx) | = | dialogs matrix "keys / Ctrl+Enter in a value field is Enter" |

### keys-1118 (keys in lists, Delete with dependents, Tab from the graphics, live 11-18 02:56)

| Finding | Ours | Test |
|---|---|---|
| Delete on a used sketch: no dialog, no toast; its users red, the header ⓘ; the tooltip "… did not regenerate properly: Select face or sketch region to extrude." / "1 missing selection" | = | list matrix "keys / Delete on a used sketch: no dialog, its user fails" |
| The sketch row's menu, in live's order | = | list matrix "menu / one sketch", "menu / two sketches" |
| Sketch Ctrl+C / Ctrl+V: the copy centred on the pointer, selected, the Transform tool on it, constraints copied [skasm] | = | editing matrix "copy / sketch entities paste under the pointer" |
| Ctrl+A in a sketch selects nothing [skasm] | = (no graphics binding) | sketch tools matrix "keys / Ctrl+A selects nothing" |
| Tab from the graphics: Measure → Analysis tools → Mass → out; Shift+Tab back; no row or toolbar button a stop | = | list matrix "keys / Tab from the graphics: Measure, Analysis tools, Mass properties, then out; Shift+Tab back" |

### nav-1117 (P0, navigation gaps, live 11-17 23:13)

| Finding | Ours | Test |
|---|---|---|
| One wheel event is one step (2^(1/12)) whatever its delta, about the pointer | = | nav matrix "wheel / a notch in", "wheel / a notch out", "wheel / in and out toward the pointer" (delta independence: navigation::tests::wheel_notch_zoom_per_platform, a notch's 5.3 lines still one step) |
| Ctrl+wheel is the same zoom; a pinch zooms one step per event | = | app-core navigation::tests::wheel_notch_zoom_per_platform (Ctrl), pinch_updates_zoom_one_notch_each |
| Animated view changes: smootherstep, 500 ms for named / standard views, F and the cube; 250 ms for arrows, pan and zoom keys | = | nav matrix "animation / smootherstep", "keys / Shift+1, 5, 7 and F: 500 ms", "keys / arrows: 15°, Shift 90°, Ctrl 5°, in 250 ms", "keys / Ctrl+Shift+arrows pan 150 px in 250 ms" |
| A new animation while one runs is ignored | = | nav matrix "animation / a new one while one runs" |
| A view change is time-based at any frame rate (frames 200 ms apart: 2 in-between frames, then the end) | = | nav feel matrix "keys / a view change is time-based at any frame rate" |

### ctx-menus-1117 (right-click menus and Shift+/, live 11-17 23:23)

| Finding | Ours | Test |
|---|---|---|
| "Where used for Part 1…" in its own group after Export… on every menu naming a part | = | sketch_ui_tests::where_used_for_the_part_has_its_own_group_after_export, graphics_menus_over_a_selection_as_live |
| The Parts list row: "Where used…" after Export… (Create task left out) | = | list matrix "menu / one part" |
| The Top plane row: "Section view…" in its own group | = (11-21; was in the Hide group, qa MENU-TOP-ROW-SECTION-GROUP: the check now reads the groups) | list matrix "menu / the Top plane row" |
| A feature row's own menu: "Section view…" (after Add selection to folder…) only while a sketch or plane is selected, also unshown after a sketch row's right-click + Esc; never with nothing selected (live psui 11-20 19:11, dm/secview.json) | = (11-21; was: never on a non-sketch row's own menu) | list matrix "menu / after a sketch's menu" |
| Two selected: "Clear selection" above Select ▸; "Add appearance to 2 faces…"; a face + an edge drops the part rows | = | sketch_ui_tests::graphics_menus_over_a_selection_as_live |
| Sketch mode: every menu starts "Confirm Sketch 2" ("Escape line" above it with a tool); a line's, a line + end's, a face's "Use" [psui + skasm] | = | sketch_ui_tests::sketch_entity_menus_as_lives, a_plane_behind_the_sketch_gets_its_menu |
| Open time: rows 66–95 ms, one entity 150–270 ms; place pointer + (0, 2) / rows + (10, 12), flipped at the bottom | = | chrome matrix "context menu / at the pointer + (0, 2)", "context menu / a feature-list row's at + (10, 12)", "context menu / flips at the window's right and bottom"; open time: latency_tests::everyday_interactions_beat_live_on_the_30_feature_part (T2, Mac release 11-20: 8.6 ms on the 30-feature part) |
| Shift+/ sheet: 114 entries in 7 tabs, as ours | = | app-core shortcut_sheet::tests::shortcut_sheet_lists_every_part_studio_key |

### manip-feel-1118 (P0, manipulator drags, live 11-18 01:20)

| Finding | Ours | Test |
|---|---|---|
| A plain click on Extrude's arrow flips the direction; again flips back | = | dialogs matrix "manipulators / a click on Extrude's arrow flips it" |
| While a feature arrow is dragged nothing lights under the pointer; Depth is the pointer projected on the arrow's line; the arrow blue | = | dialogs matrix "manipulators / an arrow drag lights nothing; Depth has the keyboard, its text selected", "manipulators / an arrow drag is the pointer projected on its line; Ctrl / Alt change nothing"; manipulators::tests::a_dragged_handle_is_one_solid_blue_stroke |
| During the drag Depth has the keyboard with its text selected, rewritten each update; on release it stays focused and selected, and the arrow under the pointer is drawn hovered at once (live manip-feel-1122 ex-released) | = (the released look fixed 11-22: ours kept the dragged stroke till the next move, qa FEEL-MANIP-RELEASED-LOOK) | dialogs matrix "manipulators / an arrow drag lights nothing; Depth has the keyboard, its text selected" |
| Ctrl or Alt held changes nothing; Shift unrounded | = | manipulators::tests::a_dragged_length_steps_with_the_zoom_as_live (Shift); dialogs matrix "manipulators / an arrow drag is the pointer projected on its line; Ctrl / Alt change nothing" |
| Esc during an arrow drag, button held, cancels the whole dialog; the release then does nothing | = | dialogs matrix "manipulators / Esc with the button held cancels the dialog" |
| The length step 10^(round(log10(100 px in mm)) − 2); angles 5° near a multiple, 0.1° between (0.4·step·(1 + level/3)) | = | dialogs matrix "drag / the length step follows the zoom", "drag / the angle step"; manipulators::tests::a_dragged_angle_snaps_by_its_radius_as_live |
| Transform › Translate by XYZ: the triad at the part's bounding-box centre; a plane square moves both its axes, each on the 0.1 mm step; an arrow only its own | = (fixed bd2443504: at the bounding box's centre, std findCenter; was ≠ on green e503ca2f, live2 ours-1118 manip: the triad sat on the parts' top-face centre (`triad.rs` current_triad, from the 10-24 note), live and std's findCenter the bounding box's centre; a plane square moves both its axes on the 0.1 mm step (YZ square (30, 20) px: Y 10.6, Z −9.4) and an arrow only its own (X 6.2, Y / Z unchanged): = | dialogs_feel_tests::the_translate_triad_sits_at_the_parts_box_centre |
| Transform's triad size and its plane squares (live manip-feel-1122 F2, client MANIPULATOR_TRIAD_*): arrows a 60 px shaft and a 30 px head (10 px radius), each square from 20 to 45 px along both its axes (the XY one ~45 px right of the centre in iso), the whole square grabs; after a drag the focus stays where it was; while moved the part keeps its own opaque look with its edges, its old place a light see-through ghost outlined orange (1122 transform-x-drag) | = (fixed 11-22; was: 45 + 20 px arrows, squares at 14-26 px, grabbed only near their diagonal, and the release focused the axis' field: qa FEEL-TRANSFORM-PLANE-HANDLE, FEEL-TRIAD-RELEASE-FOCUS; the moved part dark grey and see-through: qa FEEL-TRANSFORM-TRIAD-LOOK; the routing curve's full triad keeps its live2 routing-multi sizes) | dialogs_feel_tests::the_translate_triads_xy_square_drags_x_and_y_and_keeps_the_focus |
| A plane's name: a constant 20 px label (Flama; cap 14 px, 2 px in, baseline 17 px down from the corner) at any zoom, shrunk only where the plane is smaller than it (live client ConstructionPlaneDisplay.updateText, PLANE_TEXT_HEIGHT_PX 20) | = (fixed 11-22; was: a share of the plane, ~2x live's after the cube's Top refit: qa FEEL-PLANE-LABEL-NORMAL-VIEW) | hover_matrix_tests::a_plane_name_keeps_its_screen_size_at_any_zoom |
| During any triad drag only the dragged handle is drawn (blue), the others faint grey; the old place a light ghost with an orange outline | = (fixed 11-18, was ≠ on green e503ca2f): the dragged handle blue, the others faint; the old place light grey #C9CED2 at 0.6 with no edges, its selection only the orange band (`ghost_outline_only`); the moved part dark grey at 0.6 (`display_for_scene_inner`) | `a_transforms_old_place_is_a_light_grey_ghost` |
| Assembly triad: rings at the arrow tips, arcs with a degree box, 5° only near a multiple, plane squares without a box; Esc drops the box and keeps the place [asm] | = (89eca69c): rings, plane squares, centre ball, the ring's arc and degree box (5, 15, 20, 25, 27.958, 30 deg over 60 px), no box on a plane square, Esc drops the box and keeps the place; an arrow drag keeps its grab point (0 mm at the press, live m9) and no handle stays lit after release | a_triad_arrow_drag_keeps_its_grab_point |
| Assembly triad: an arrow pressed before it has lit (0, 50 or 150 ms after the pointer arrives; live lights it 105 to 300 ms after) takes the arrow, never the part under it (live hm1225-asm-prelit t1, 48 of 48 presses) | = : the drag waits for the pick at the press | a_triad_arrow_pressed_before_it_lights_drags |
| Routing curve Multiple's centre ball: a free move snapping to the hovered face's inference points (white dots, the chosen one a small triad); the triad takes that point's frame, the selected points translate with it during the drag; multiDx/Dy/Dz its place from the Edit reference or the origin; no value box (live2 routing-multi ball-a/b); a face's point reached within the 47.5 px square round the pointer, else its centroid, as mate-connector placement (live ball-1119, asm-feel3-1118) | = (11-21; was: faces masked by the active field's pick filter, and the point chosen nearest where the drag began, so no snap / turn by the real pointer) | dialogs_feel_tests::a_routing_curves_multiple_ball_snaps_to_a_faces_inference_point; `the_ball_dragged_onto_a_face_reaches_its_corner_from_45_px_and_turns` (GPU pointer) |

### view-tools-1118 (view tools, live 11-18 01:41)

| Finding | Ours | Test |
|---|---|---|
| Keys: Y hide selected, Shift+Y show selected, P, Shift+P, Shift+H, K, Shift+I, Shift+V, Shift+X | = | app-core shortcut_sheet::tests::shortcut_sheet_lists_every_part_studio_key |
| Shift+Y with nothing selected does nothing; with a hidden part's row selected shows it | = | editing matrix "Y / Shift+Y with nothing selected or under the pointer", "Shift+Y on a hidden part's selected row" |
| A hidden part's row menu: Show, Show all parts; the empty-space menu with hidden parts: Show all, Show all parts | = | list matrix "menu / a hidden part", editing matrix "empty-space menu with a part hidden" |
| Render-mode and perspective switches change the picture in one step, not animated; perspective 45° | = (green e503ca2f, live2 ours-1118 view: one changed frame at 60 fps for Perspective on / off at 224 / 264 ms, Translucent / Shaded at 367 / 288 ms; Field of view default 45°) | `sketch_ui_tests::perspective_and_render_modes_switch_in_one_step` (the 45° default too) |
| Named views: a 237 px panel; a restore animated (~240 ms on live's slow lane) | = (fixed 9a58e730a: a restore animates 250 ms at any frame rate; was ≠ on green e503ca2f) (the panel 265 px wide as live's (live's screenshot n1-dialog: 240–505; the 237 px was its title element), after a save the select reads the saved view, ⊗ on (live walk7 7-saved; fixed psui 11-22, GPUI `a_saved_named_view_is_the_picked_one`; the 1118 take read "Select a view"); a restore is one step (one changed frame at 0.24 / 0.40 s), live animates it (3 frames over ~240 ms) | nav matrix "named views panel: a restore animates 250 ms" |
| Section view: the plane's icon is "Select default plane"; one drag arrow, a value box at it while dragging (0.1 mm steps), typing in it moves the plane | = | sketch_ui_tests::another_section_planes_arrow_drags_it |
| While the dialog is open the cut faces are a flat light-orange preview; after ✓ the caps are hatched in the part's colour | = (fixed psui 11-19, live2 cap-plane-1119: tan #E9C497 only while the plane has just been picked in the open dialog, the part colour with dark hatching after ✓ and when reopened (ours stayed tan while open); a shown plane on the section plane never blends over the cap (ours #E3C9A7: the cap now a quarter pixel nearer, the plane's coplanar fill loses the depth test); hovered 33 % toward #FFC685 (live #B5C1C0, 35 %)) | render offscreen::a_datum_plane_on_the_section_plane_leaves_its_cap_as_it_is, section_caps_pick_as_their_plane_and_hover_orange; sketch_ui_tests::a_section_cap_is_tan_only_while_its_plane_is_just_picked |
| Turn off section view; Shift+X again reopens with the last plane and offset | = | sketch_ui_tests::shift_x_after_turning_off_restores_the_last_section |

### sketch-entry-1118 (sketch entry and exit, live 11-18 02:06) [psui + skasm]

| Finding | Ours | Test |
|---|---|---|
| Top selected then Shift+S: the sketch opens on Top at once; nothing selected: an empty plane field; a face selected: "Face of Extrude 1"; the row added at the rollback bar, selected [skasm] | = | sketch_ui_tests::a_preselected_sketch_plane_is_not_an_undo_step, picking_the_sketch_plane_is_an_undo_step, a_preselected_face_names_the_sketch_plane_field_by_its_feature |
| A new sketch changes nothing on screen: nothing greys or hides, the view stays [skasm] | = | sketch_ui_tests::a_new_sketch_changes_nothing_on_screen |
| Another feature row clicked while sketching: nothing | = | list matrix "sketching / another row clicked does nothing" |
| Editing a sketch rolls back: later rows grey italic, Parts (2) → (1); "Final"; ✗ brings them back | = | list matrix "sketching / later rows grey and the Parts list follows, ✗ brings them back" (Final offered too) |
| A hidden later sketch stays hidden while editing | = | `a_hidden_later_sketch_stays_hidden_while_editing` |
| Drawing on a face: the light-blue preview, then the solved lines [skasm] | ≈ faster: the solved lines in the closing click's frame (live's 0.58 s preview is its server solve) | sketch_ui_tests::a_rectangle_drawn_on_a_face_is_solved_in_the_closing_clicks_frame |
| Orient normal to sketch on edit: an animated turn once the edit opens; ✗ leaves the view normal | = | sketch_ui_tests::orient_on_edit_turns_to_the_sketch_and_exit_keeps_the_view |

### toolbar-highlight (Search tools' highlight, live 11-17 09:43)

| Finding | Ours | Test |
|---|---|---|
| The found tool #FCDA7F with `inset 0 0 0 2px #FAB601`, nothing moves; a dropdown member lights the ⌄; steady | = | toolbar_highlight_tests::a_highlighted_toolbar_button_keeps_its_size_and_content |

### tooltips-1118 (toolbar tooltips, live 11-18 03:53)

| Finding | Ours | Test |
|---|---|---|
| 3 px under the button, centred on it; expanded 400 px wide, centred, the same top, clamped only at the page edge; no image; stays while hovered | = | chrome matrix "tooltip / under its tool, centred; 400 px expanded; stays while hovered" |
| A clicked tool's tooltip: kept while pressed (80 / 600 ms), gone the first frame after the release, no fade (live dialog-tip-1119 B; qa TOOLBAR-TOOLTIP-AFTER-CLICK) | = (was: still shown 1.5 s later over the dialog) | chrome matrix "tooltip / kept while pressed, gone at the release" |
| The expansion counts from the first show: Extrude hovered 300 ms (title alone), 1 s away, 800 ms back: expanded; the caret starts the clock without a tooltip (live tt409-short-hover, tb408-hover-caret) | = (was: restarted at each show) | chrome matrix "tooltip / expansion counts from the first show" |
| A dialog's number field: "Depth: 25 mm" on hover, its value as typed (live tt409-dialog-field) | = (was: only for a converted value) | feedback_feel_tests::a_number_field_shows_its_label_and_value_on_hover |
| Assembly dialogs (live hm1222-userflow5 s70, s75, s125): a checkbox shows its name ("Offset", "Limits"), a value box its name and value ("Offset Z distance: 0 mm") | = (was: nothing; the X / Y limits' and the cone's names asked of live2, PSUI-BATCH-1450) | assembly ui_tests::a_mate_dialogs_offset_shows_its_name_and_value |
| Projected view: a click on a view already placed selects it and makes it the next one's parent (live hm1222-userflow5 s221) | = (was: nothing selected, the parent stayed the view just placed) | drawing_ui_tests::a_placed_view_clicked_is_projected_from_next |
| Projected view, right after one is placed (live hm1225-drw-projnext) | the tool stays open without a parent: no preview, a click on empty places nothing; a click on a view makes it the parent | the same (was: the view just placed became the parent) | = drawing_ui_tests::a_placed_view_clicked_is_projected_from_next |

### pick-constants (live's client code: pick and snap tolerances, 11-18 02:39)

| Finding | Ours | Test |
|---|---|---|
| Pointer to canvas in device px, unrounded | = | the hat15b offset run (no test: input → viewport is GPUI's) |
| Pick reach round(5·dpr) device px: an 11 × 11 window at 1×, 21 × 21 at 2×, 8 at 1.5× | = | app-core viewport::prehighlight_tests::pick_reach_scales_with_the_device_pixel_ratio_as_live |
| Hits ranked by type priority, then (1 + distance)·(1 − coverage), then id | = | render renderer::tests::picks_rank_by_priority_then_distance_and_coverage_as_live |
| Sketch inference: 15 px squares and bands under the pointer's pixel, points > curves > H / V lines [skasm] | = | snap matrix (the_sketch_snaps_matrix_matches_live) |
| Mate connector inference 50 px [asm]; Select other 8 px; the triad's free-drag ball 8 px | dots: ≈ (a 47.5 px square; live asm-feel3-1118 ±48, live2 place-1118 21:05 ±49–50 on two face sizes: midpoint taken at 50, not 51.5, vertex at 48, not 50.6; kept at 47.5 until the two agree), entering a face shows the centroid and the dots come on the next move as live (fixed 11-18); Select other off a silhouette edge over the background (live selother-ball-1119): live the edge + the part out to 8 px, the face behind the edge + the part 9–11 px, "(No selections found)" from 12; ours only the hover's 5 px, then nothing: = (fixed 11-19, 8 / 11 px); the ball: live blue at 13 / 10 / 14 px left, up-left, down-left of the drawn centre (not centred on its 8 px ring), ours its 17 px disc + the 5 px pick window (13.5 px all round): ≈ | `a_faces_connector_takes_a_dot_within_a_48_px_square_else_its_centroid` (dots); `select_other_reaches_an_edge_to_8_px_and_its_face_to_11` |
| Hover speed 0.15 device px/ms; the pause min(5 × average pick, 250 ms) | = | app-core viewport::prehighlight_tests::prehighlight_waits_for_a_pause_as_live (device px: missing) |
| A left drag after > 2 device px and > 50 ms; the menu on right-up only within a 4 device px move path | = | app-core viewport tests::presses_drag_and_open_the_menu_as_live |
| Middle double-click within 500 ms fits | = | nav matrix "double middle click / zoom to fit" |

### nav-constants (live's client code: navigation, inference, manipulators, 11-18 02:44)

| Finding | Ours | Test |
|---|---|---|
| Orbit 3 turns per canvas diagonal, speeds averaged, inertia 0.77 a frame | = | nav matrix "right drag / orbits 3 turns per canvas diagonal"; app-core navigation::tests::inertia_decays_like_onshape |
| Wheel 2^(1/12) a notch (Windows ×3), about the pointer; pinch as Ctrl+wheel | = | nav matrix "wheel / a notch in"; app-core navigation::tests::wheel_notch_zoom_per_platform (Windows ×3, Ctrl+wheel), pinch_updates_zoom_one_notch_each |
| Zoom refused past 100 px model size or 2^24 px per unit; perspective eye 0.05–50 diameters | = (qa 23:4x, code: `can_zoom` with MIN_MODEL_PIXEL_SIZE 100, MAX_PIXELS_PER_METRE 2^24, PERSPECTIVE_MIN / MAX_SCALE 0.05 / 50) | app-core navigation::tests::zoom_limits_like_can_zoom, perspective_zoom_dollies_by_a_sixth_of_the_distance |
| Z / Shift+Z ×1.75; Ctrl+Shift+arrows 150 px; drag zoom −dy/10; arrows 15° / 5° / 90°; fit padding 1.05; FOV 45 | = | nav matrix "keys / Ctrl+Shift+arrows pan 150 px in 250 ms", "keys / arrows: 15°, Shift 90°, Ctrl 5°, in 250 ms"; app-core navigation::tests::keyboard_pan_and_zoom_steps (Z / Shift+Z ×1.75), zoom_to_fit_frames_like_onshape (1.05); sketch_ui_tests::perspective_and_render_modes_switch_in_one_step (45°) |
| Detail drops under 20 fps, back over 30 fps | = | app-core navigation::tests::detail_steps_down_and_back_like_onshape |
| Inference keeps the previous target while it is still under the pointer [skasm] | = (`infer`'s held `snap_target`, live's lastInferenceTarget; live 11-18 sticky-snap) | scene `the_line_snapped_to_last_stays_against_its_rank_not_a_point` |
| Linear step 10^(round(log10(100 px)) − 2), always rounded; angles 5° / 1° / 0.1° by a 50 px arc, ±0.4·(1 + level/3); Shift free | = | manipulators::tests::a_dragged_length_steps_with_the_zoom_as_live, a_dragged_angle_snaps_by_its_radius_as_live |

### measure-mass-1118 (P0, measure readouts and Mass properties, live 11-18 00:14)

| Finding | Ours | Test |
|---|---|---|
| 22 readouts on live's studio: a sloped edge's length, edge and face angles toward each one's middle (56.310 / 146.310 / 123.690 / 33.690), a cylinder's Diameter, Perp axes angle, Center axes dist, Face tangent angle first, vertex + face Min dist | = | measure_feel_tests::measure_pairs_on_lives_wedges_and_cylinder |
| The summary: the old text stays until the answer, then refills | = (fixed: it blanked while measuring) | measure_feel_tests::the_summary_keeps_its_old_text_until_the_answer |
| The Measure panel (`[`): 220 px at the right; two faces Area the sum; Length unit → Inch re-measures the panel only, kept in the session; Measure type filters the panel only | = | measure matrix "the details panel: 220 × 345 for a distance and its components" (the unit and type rows: missing) |
| Mass properties opens top-left over the list, (214, 79), 440 × 521; inertia in the account's mass unit | = (fixed 11-18: over the list, 32 px left of the graphics, 3 px under the toolbar; it was clipped to the graphics area, under the list; live2 fresh config: beside the list at (246, 80)) | measure_feel_tests::mass_opens_over_the_lists_right_part |
| Mass and section properties timing (live2 mass-appear-1118, software GL): panel +466 ms, values +555; a part added: chip +494, totals +1026, the old totals shown until then (no blank or spinner); removed: chip +96, totals +210 | local, faster; the old totals stay until the new ones come (they blanked: fixed) | measure_feel_tests::mass_keeps_the_old_totals_until_an_added_parts_come |
| A face click adds its part, a measured part clicked again leaves; volume / area summed; trailing zeros dropped | = | app-core properties_dialog mass_number tests; measure_feel_tests::mass_adds_a_clicked_faces_part_and_a_second_click_takes_it_out |
| While Mass is open: no bottom-right summary, an empty click keeps its parts; Esc closes it keeping the selection | = (fixed: the summary showed) | measure_feel_tests::mass_hides_the_summary_keeps_its_parts_on_an_empty_click_and_esc_keeps_the_selection |
| Its button again leaves it open; `[` over it opens Measure empty, the parts deselected | = | measure_feel_tests::mass_stays_open_and_bracket_opens_an_empty_measure |
| A clicked Mass value shows the unit's highest precision (numfmt-1118) | = | measure_feel_tests::a_clicked_mass_value_toggles_the_highest_precision |

### measure-wedge1 (the angle rule on live's first wedge, 11-18 01:33)

| Finding | Ours | Test |
|---|---|---|
| Sloped face + x = 40 face 56.310 (the middles rule, not π − the normals' angle); + y = 0 33.690; + y = 30 146.310; the two top edges 56.310 | = | measure_feel_tests::measure_pairs_on_lives_wedges_and_cylinder; model-core regen::measure::tests::readout_rules_for_face_pairs |

### sketch-readouts (sketch selection readouts, live 11-17 09:57 / 10:10) [skasm]

| Finding | Ours | Test |
|---|---|---|
| A circle alone: Diameter (no Radius); an arc alone: Radius | = | scene sketch_mode::tests::pair_readouts_follow_lives_kinds_and_arcs |
| Pair order by kinds: with a point or a line Min · Max · Center; two circular curves Center · Max · Min | = | scene sketch_mode::tests::pair_readouts_follow_lives_kinds_and_arcs |
| Arcs count as their arc for Min / Max; Center dist to a line is to the infinite line; a point on a line only Min 0 | = | scene sketch_mode::tests::pair_readouts_follow_lives_kinds_and_arcs |
| Three decimals, the value's tooltip five | = | measure matrix "a value hovered: its 5 decimals' tooltip and its dashed line" |

### timings-1117 (click and double-click timings on live's 30-feature part, 11-17 10:17)

| Finding | Ours | Test |
|---|---|---|
| A face click: selected and drawn 57–67 ms (software GL); its Area readout 167–185 ms | = | latency_tests::everyday_interactions_beat_live_on_the_30_feature_part (T2, "click: the face selected and drawn") |
| Extrude 1 double-clicked: the dialog 322–448 ms, its preview 0.73–2.2 s | = | latency_tests::everyday_interactions_beat_live_on_the_30_feature_part (T2, "dialog: Extrude 1 open on its preview") |

### ui-speed-1118 (UI speed of everyday actions, live medians, 11-18 02:05) [psui + qa]

| Finding (live median, settled) | Ours | Test |
|---|---|---|
| Extrude dialog from the toolbar: shown 221 ms, settled 1.3 s; first preview after a pick 2.0 s; ✓ → regenerated 1.1 s | = | latency_tests::everyday_interactions_beat_live_on_the_30_feature_part (T2: "dialog", "✓" targets) |
| Open a document: shaded 7.6 s, list 11.4 s | = (faster; qa 13:31, green c7d388e8, live's speed document by CLI, Recently opened → click the name, 10 rounds, screen crops at 139 ms on Xvfb: shaded 1.22 s (0.93–1.27), list 0.73 s (0.67–0.80); qa-scratch/wf/spdlat.py) | missing (qa's speed suite measures it) |
| Tab A → B: list 1.7 s, settled 2.7 s; back 1.5 / 2.3 s | = (faster; qa 13:31, same run: A → B list 0.34 s, settled 0.49 s; back list 0.34 s, settled 0.34 s; medians of 10) | missing as a psui test (qa's dock flow; workspace a_clicked_tabs_card_picture_redraws_nothing guards the trailing frames) |
| Enter a sketch 226 ms / 1.3 s; exit (✓) 117 ms / 0.9 s; undo 107 ms / 1.0 s | = (green c7d388e8, live2 ours-1118 speed: block, xdotool input → 60 fps screen frames, one round each: enter (face selected, Sketch) first change 31 ms, graphics settled 0.58 s; exit ✓ the list at 0.12 s, settled 0.79 s; undo the list at 0.10 s, settled 0.42 s) | latency_tests::everyday_interactions_beat_live_on_the_30_feature_part (T2, Mac release 11-20: sketch entered 17 ms, ✓ 17 ms, Undo 17 ms on the 30-feature part, targets half of live's) |
| Rollback bar drop: in place ~0.1 s, settled ~1.0 s | not a target (lead 11-18 23:14): software-render frame cadence; handler < 1 ms, frame 8 ms (green c7d388e8, live2 ours-1118 speed: block, xdotool input → 60 fps screen frames, one round each: the bar in place 0.24 s after an up-2-rows drop, 0.14 s back to the end, live ~0.1 s; the model settled at 0.35 / 0.27 s, live ~1.0 s). psui 11-18 23:00 frame log (green df6be9b6, Xvfb, software Vulkan): each of our frames is presented ~100–150 ms after the one before it, so two frames take 0.24 s; the drop's handler isn't the cost (the commit is WAL `synchronous=NORMAL`, no fsync). | – |
| Context menu on a face: shown 117 ms | = (green c7d388e8, live2 ours-1118 speed: block, xdotool input → 60 fps screen frames, one round each: shown 134 ms after the right-click, within a capture frame of live's 117) | latency_tests::everyday_interactions_beat_live_on_the_30_feature_part (T2, Mac release 11-20: 8.6 ms, target 58.5) |
| Mass properties: the dialog 161 ms; values 154 ms after the pick | not a target (lead 11-18 23:14): software-render frame cadence; handler < 1 ms, frame 8 ms (green c7d388e8, live2 ours-1118 speed: block, xdotool input → 60 fps screen frames, one round each: the dialog 94 ms (=); Volume / Surface area 313 ms after picking the part, live 154 ms; psui 11-18 23:00 frame log, green df6be9b6 on Xvfb: the pick's handler 0.35 ms and its frame's layout and paint 8 ms, but presents land at +128 / +300 / +394 ms (software Vulkan, ~100–150 ms a frame): the values come two frames after the pick, so the cost is the software renderer's frame time) | missing (sketch_ui_tests::mass_properties_dont_hold_up_the_frame checks only that the frame isn't held) |

### UI responsiveness audit (lead 11-26: feedback within a frame, no blocking work on the UI thread) [psui]

`tools/perf/ui-audit.sh <app> <display> [rounds]` (scenarios in tests/perf/ui-audit; fails on a median first frame over
100 ms or UI-thread CPU over 50 ms): the real app through the ui-parity driver's timing mode, each input dispatched to
the window. Per action, medians of 3 rounds (ms): the handler; the UI thread's CPU from the input to the end of the
first frame drawn after it (its blocking work); that frame's end (max of the rounds); idle = the window's work done
(regeneration, solve, preview: off the UI thread). 2026-11-26 09:31, agent/psui on main 983ad6d76, `--profile
ui-bench`, vibe2 under Xvfb with software rendering at load 17–24: wall times include waiting for a core and the
software present (the app's `ui stall` lines over 100 ms all had ≤ 30 ms of UI CPU), so the CPU column is the measure.
Over 100 ms: none; blocking work: none (UI CPU ≤ 28 ms, most of it the frame's own layout and paint). The single
samples over 80 ms (drag release 226, dimension placed 110, Extrude 1 edited 82) did not repeat and had ≤ 23 ms of UI
CPU. A hover's first frame is before its GPU pick: the lit frame is latency_tests' "hover" (T2, ≤ 30 ms).

| Action (Part Studio: tests/perf/live-30-features.noshape) | handler | UI CPU | first frame (max) | idle |
|---|---|---|---|---|
| Hover a face / a feature row | 0.2 / 0.2 | 0.5 / 6.1 | 10.3 (11.0) / 12.3 (12.4) | (pick after the dwell) |
| Click a face (selected); click empty (cleared) | 0.3 / 0.2 | 14.7 / 12.8 | 15.7 (28.7) / 17.0 (24.2) | 58 / 60 |
| Click a feature row; Escape | 0.6 / 1.1 | 15.2 / 12.5 | 19.1 (21.5) / 13.5 (18.7) | 57 / 42 |
| Right-click a face / a feature row (menu shown) | 0.5 / 10.0 | 27.7 / 22.0 | 33.1 (36.4) / 21.8 (24.4) | 53 / 69 |
| Open from the toolbar: Extrude, Revolve, Fillet, Chamfer, Shell, Hole | 1.0–2.4 | 16.4–26.9 | 14.5–32.4 (40.6) | 67–188 |
| Open from the toolbar: Linear pattern, Mirror, Plane, Boolean, Draft, Sweep | 0.9–4.6 | 17.1–21.5 | 17.9–23.7 (27.0) | 64–142 |
| Cancel a dialog (Escape) | 0.1–0.2 | 13.1–28.0 | 13.4–28.0 (32.0) | 14–71 |
| Double-click Extrude 1 (its dialog and preview) | 2.1 | 23.7 | 33.1 (36.7) | 90 |
| Rollback bar dragged up 8 rows / back down | 0.2 / 0.2 | 14.2 / 0.9 | 13.5 (18.5) / 7.6 (32.0) | 38 / 11 |
| Sketch tool; Top picked (sketch entered) | 1.4 / 0.6 | 21.6 / 16.9 | 18.9 (29.0) / 14.1 (28.4) | 123 / 62 |
| Line tool (`l`); its two clicks | 14.5 / 0.3–0.4 | 26.9 / 13.6–20.0 | 27.7 (28.7) / 13.0–27.2 (29.6) | 65 / 14–58 |
| Dimension (`d`): the line picked, the label placed, 45 + Enter | 0.3 / 0.3 / 0.2 | 15.4 / 18.7 / 18.3 | 24.8 (28.1) / 19.0 (20.1) / 18.2 (28.5) | 56 / 120 / 65 |
| Sketch ✓ (left, regenerated) | 0.4 | 19.2 | 24.4 (26.2) | 69 |
| Undo / Redo (the sketch) | 1.9 / 4.1 | 16.0 / 17.1 | 16.3 (26.2) / 19.5 (19.7) | 56 / 57 |
| Double-click Sketch 1 (entered); ✓ | 1.7 / 0.4 | 18.6 / 16.3 | 27.2 (28.3) / 15.3 (17.8) | 66 / 56 |

| Action (Assembly: 20 instances of 3 parts, 8 Revolute mates; start audit-assembly) | handler | UI CPU | first frame (max) | idle |
|---|---|---|---|---|
| Hover an instance's face / its list row | 0.2 / 0.5 | 5.8 / 9.7 | 10.2 (13.8) / 14.8 (17.1) | (pick after the dwell) |
| Click a face (instance selected); click empty | 0.3 / 0.3 | 16.2 / 12.9 | 26.7 (31.4) / 20.5 (21.3) | 76 / 54 |
| Click an instance row; Escape | 0.7 / 1.3 | 11.5 / 12.7 | 18.0 (22.8) / 14.7 (20.1) | 50 / 42 |
| Right-click a face / an instance row (menu shown) | 0.4 / 0.7 | 19.8 / 17.2 | 26.7 (30.1) / 27.5 (30.3) | 62 / 78 |
| Open: Fastened mate, Revolute mate, Mate connector, Insert, Assembly linear pattern | 0.4–0.8 | 14.8–19.1 | 15.6–25.8 (28.2) | 58–93 |
| Drag an instance (the release) | 0.2 | 16.1 | 18.8 (23.8) | 236 |
| Undo / Redo (the move) | 1.3 / 3.0 | 15.8 / 17.6 | 12.5 (16.4) / 16.2 (24.3) | 117 / 124 |
| Click a mate row | 4.1 | 18.1 | 20.9 (21.6) | 149 |
| Tab switch to the Part Studio / back | 0.7 / 0.7 | 16.8 / 14.1 | 22.6 (29.7) / 14.6 (21.0) | 88 / 56 |

### cfg-1118 (Configurations, live 11-18 01:03) [psui + studios]

| Finding | Ours | Test |
|---|---|---|
| The panel docks at the right, ~700 px, the graphics shrink; the empty state ~346 ms after the click | = | sketch_ui_tests::the_configurations_panel_docks_712_px_and_the_graphics_shrink |
| The feature list's "Configurations" box with "Configuration [A ▾]" 193 × 26 | = | sketch_ui_tests::opening_the_configuration_select_moves_nothing (its place and size too) |
| A duplicate row name is accepted, stored as "A0" | = | sketch_ui_tests::a_duplicate_configuration_name_and_a_bad_value_wait_for_their_row |
| A row's menu: Switch to / Set as default / Duplicate row / Move up / Move down / Delete row | = | sketch_ui_tests::a_configuration_rows_menu_offers_what_live_offers |
| A plain click on a row name doesn't switch | = | sketch_ui_tests::a_click_on_a_configuration_row_doesnt_switch_to_it |
| A bad configured value stays plain until its row is active; then pink and bold, its feature red, its part gone | = | sketch_ui_tests::a_bad_configured_value_is_pink_only_on_the_active_row, a_duplicate_configuration_name_and_a_bad_value_wait_for_their_row |
| Switching: no greying; the spinner only past 900 ms | = | sketch_ui_tests::switching_configurations_greys_nothing_and_spins_only_past_900_ms |
| Configure from a field: the menu just "Configure", the toast with ×, the amber dotted outline until ✓ | = | sketch_ui_tests::escape_on_a_dialog_takes_its_configured_field_away (the toast's text and its ×) |

### reverify-1118 (older feel facts retaken, 11-18 02:10)

| Finding | Ours | Test |
|---|---|---|
| 18 older facts retaken, 16 unchanged (documents rows, tab drag, sketch tool keys, Esc / empty-click selection, Offset arrow, Spline Esc, Trim trail…: their owners' existing rows) | = | their matrices' rows (Documents [studios], sketch tools [skasm]) |
| The Extrude arrow: a plain click flips the direction (was "does nothing") | = | dialogs matrix "manipulators / a click on Extrude's arrow flips it" |
| A drawing view's empty inside double-clicked opens View properties [studios] | = (green c7d388e8, block-drawing: a double-click inside the Top view's empty rectangle opens View properties with the view selected) | studios' |

### prefs-1118 (Preferences that change in-app behaviour, live 11-18 02:50) [psui + studios]

| Finding | Ours | Test |
|---|---|---|
| Use comma as decimal separator: a dialog's Depth reads "10,25 mm" | = (green c7d388e8, live2 ours-1118 prefs: set in My account › Preferences, then the block reopened: Extrude Depth "10,25" + Enter reads "10,25 mm", "10.5" reads "10,5 mm") | units decimal::tests::a_typed_depth_reads_with_the_comma_as_live (the field's conversion; the dialog itself: the live2 run) |
| 24 hour: H:mm with no leading zero ("2:47 Today", "0:00 Nov 7") | = | app-core start_library::tests::names_and_times |
| Display parts list properties: each part with the grey "In progress" pill | = (green c7d388e8, live2 ours-1118 prefs: set in My account › Preferences, then the block reopened: Part 1 with the grey "In progress" pill) | sketch_ui_tests::parts_list_properties_put_the_state_pill_on_each_part (the pill; its text and grey: by code) |
| Constrained rotate as default swaps the Alt prefix in the mouse table | = (green c7d388e8, live2 ours-1118 prefs: set in My account › Preferences, then the block reopened: ticking it swaps the table at once: Rotate "Alt + Right mouse button drag", Constrained rotate "Right mouse button drag") | preferences-ui `mouse_prefs::tests::constrained_rotate_as_default_swaps_the_alt_prefix` |
| Export with "Store file in a new tab": "<file name> is being prepared for export. …" at 0.55 s; the tab after the source tab; the view stays | = | export_feel_tests::a_stored_export_says_it_is_prepared_and_rings_the_bell |

### numfmt-1118 (number and unit display, live's client code, 11-18 02:56)

| Finding | Ours | Test |
|---|---|---|
| formatValue: Math.round(v·10^p)/10^p (12.3455 → "12.346", −2.5@0 → "-2"), trailing zeros dropped | = | units format::live_format_tests::values_round_as_live |
| Exponent form at ≥ 1e6, ≤ 1e-5 or rounding to 0 ("4.643e+7"); below the zero tolerance "0" | = | units format::live_format_tests::exponents_and_compound_units_as_live |
| Compound units sorted and spaced ("deg mm", "mm⁴") | = | units format::live_format_tests::exponents_and_compound_units_as_live |
| Measure readouts (v ± 1e-10).toFixed(p): zeros kept, ties away from zero | = | units format::live_format_tests::readouts_round_ties_away_as_live |
| A compound unit takes its units' largest precision | = (qa 23:4x, code: `format_quantity` uses the angle precision only for a pure angle, the length precision for everything else, so "deg mm" with length 2 / angle 4 shows 2 decimals where live shows 4; equal precisions (the default 3 / 3) look the same); fixed psui 11-18 23:23: a unit of lengths and angles takes the larger precision, a pure length or angle its own | units format::live_format_tests::a_compound_unit_takes_its_units_largest_precision |
| A dragged angle written to 7 decimals, zeros dropped (live manip-feel-1122) | = (fixed 11-22) | manipulators::snap_tests::a_dragged_angle_is_written_to_7_decimals |
| A clicked Mass value: the unit's maximum precision, again back | = | measure_feel_tests::a_clicked_mass_value_toggles_the_highest_precision |
| Value-only parameters: {mm 5, in 6, cm 6, m / ft / yd 8, deg / rad 7} decimals, zeros dropped | n/a (qa 23:4x): every quantity in ours is stored as an expression (`ParamValue::Expr`) and shown as typed; the parity translator refuses a BTMParameterQuantity with no expression ("no expression"), so a live value-only parameter would fail to import rather than show | missing |
| Drawing PICKBOX 7 for every tool; grips 6 px [studios] | = (ef2dfdfd, 9f629e6f: every tool's pick, the detail loop, the hole table's X direction; the centre mark, detail circle, aux indicator and leader anchor grips) | GPUI feel `a_tool_picks_an_edge_within_7_px` |

### server-numfmt (server number formats by experiment, live 11-18 03:05) [core + studios]

| Finding | Ours | Test |
|---|---|---|
| Accepted: "3/8 in", "(1 + 1/2) in", "1 ft + 6 in", "1/2" (document unit), "1 inch" / "2 inches" / "1 foot" / "1 feet", "30 degrees", "0.5 radian"; rejected: "1 1/2 in", "3/8\"", "1'6\"" | = (superset, lead 11-26) | ours also takes live's refusals (inch / foot marks, mixed numbers); T1 units tests::live_accepted_inputs_and_our_superset_of_its_refusals |
| Sketch dimension text, deg-min-sec and drawing fractional / feet-and-inches units are the server's [skasm / studios] | drawings = (ef2dfdfd, 1e21f28e: fractional inches to the precision, "2 3/4", `1'-2 1/4"`, drawn stacked); sketch: skasm's | drawing sheet `a_fractional_value_is_drawn_stacked` |

### hl-pixels-1118 (P0, highlight pixel columns, live 11-18 01:13)

| Finding | Ours | Test |
|---|---|---|
| The plain edge: dark, ~1 CSS px; the hovered edge band: opaque rim, 0.78 core, no dark border | = | scene tests edge_looks::edge_and_face_highlights_look_as_live |
| A part selected from its row: faces tinted (top F2B648, front CD9A3D), internal edges the plain dark edge under the tint, the silhouette a 2 device px #FFC04C outline at 1× and 2× | = | scene tests edge_looks::edge_and_face_highlights_look_as_live |
| A Parts row hovered: no tint, only the silhouette outline #FFC685, 2 device px | = | scene tests edge_looks::edge_and_face_highlights_look_as_live |
| A face selected with its part: the face E5A222 with its #FFA90A border on its side, the silhouette #FFC04C | = | scene tests edge_looks::edge_and_face_highlights_look_as_live |
| A sketch line: ~2 px blue at rest; hovered a #FFC685 band 5 px (9 device px at 2×), rim opaque, core 0.78; selected the same in #FFA90A | = | sketch_hover_feel_tests::sketch_lines_and_points_light_as_live |
| A sketch point: a ~5–6 px dot at rest; hovered an 11–12 px disc (21 device px at 2×), rim #FFC685, inside 0.78; selected #FFA90A | = | sketch_hover_feel_tests::sketch_lines_and_points_light_as_live |

### qv-fillets (Query variable Fillets / Matching, circle-point Coincident, live2 11-17 13:43) [core + skasm]

| Finding | Ours | Test |
|---|---|---|
| Fillets: only fillet faces of the seed's body, by compare type (a torus by its minor radius); Matching: the seed's body only, same size and shape | = | model tests features_b::query_variable_fillets_and_matching_as_live |
| The dialog shows no count | = (green c7d388e8, block: the Query variable dialog shows no count with a selection) | `dialogs_feel_tests::the_query_variable_dialog_shows_no_count` |
| Coincident of a circle / ellipse with a fixed point translates the curve the shortest way, size kept; a free point moves onto it [skasm] | = (fixed 11-18, constructive.rs) | onshape_ux `a_curve_onto_a_held_point_moves_whole_with_its_size_kept` |

### consts-1118 (feel constants: context-menu timing, double-click windows, live 11-18 06:48)

| Finding | Ours | Test |
|---|---|---|
| A feature row's double-click is the list's own: the same row again within ≈ 400 ms anywhere on the row (its far end, its icon; 420 ms or another row never) | = (fixed 11-18: ours needed the OS's 5 px) | list matrix "double-click / the list's own: a second click 80 px along within 400 ms" |
| A list row's menu opens on the right press; the graphics menu on the release within 4 device px | = | list matrix "menu / one feature"; app-core viewport tests::presses_drag_and_open_the_menu_as_live |
| The graphics double-click is the OS's (2 px, ≈ 400 ms on Linux) | = | GPUI's click count (no test) |

### hover-time-1118 (P0, hover timing with no tool and why a sketch tool hovers at once, live 11-18 06:11)

| Finding | Ours | Test |
|---|---|---|
| 3D, no tool, any entity: a fast sweep lights at stop + min(5 × average pick, 250 ms) + one pick | = | app-core viewport::prehighlight_tests::prehighlight_waits_for_a_pause_as_live |
| A fast move off clears at once (remove-only pick); nothing new until the pause | = | sketch_hover_feel_tests::a_quick_sweep_off_a_line_leaves_nothing_lit |
| Slow (< 0.15 px/ms): the highlight follows the pointer, one pick per move | = | app-core viewport::prehighlight_tests::prehighlight_waits_for_a_pause_as_live |
| Every move picks at once only while a sketch creation tool (Line, Dimension) is active; a sketch with no tool, feature dialogs, mates and Measure keep the pause | = (fixed: `Viewport::pick_on_move` only while a sketch tool is active; it was `tool_captures_left`, set for the whole sketch, a plane ring and assembly parts) | sketch_hover_feel_tests::only_a_sketch_tool_picks_on_every_move |

### keys-1118 mac (macOS key parity, live 11-18; live/keys-1118)

| Finding | Ours | Test |
|---|---|---|
| The shortcut list, key map and tooltips are the same under Mac, Linux and Windows user agents | = (bindings) | – |
| The Sketch button's tooltip "Create new sketch (shift+s)" | = (fixed: was "Sketch (shift+s)") | part_studio tool_tooltip_tests::toolbar_tooltips_read_as_live |
| The Tab manager button's tooltip "Tab manager (alt/⌥+t)" | = (fixed: was "Tab manager (Alt+T)") | – (a literal) |

### ps-feel2-1118 (configuration keys, hide / isolate, suppress, rollback drag, live2 11-18 08:46) [psui]

| Finding | Ours | Test |
|---|---|---|
| Configuration table: name + Tab in the add row adds the row, the selection jumps to the first row's Name cell | = (fixed: Tab moved to the next add row; now the first row's name is framed, `cfg_frame_pending`) | sketch_ui_tests::configuration_names_take_spreadsheet_keys |
| Typing on a selected configuration cell replaces it (no Enter first); Return commits and moves down; Esc restores the old text; Down / Up move the selection (Down from the last row: the add row) | = (fixed: row names framed as the value cells (`option_name_cell`); typing replaces, Return after typing commits and frames the row below (below the last: the add row), Up / Down move the frame on names and values; Return on a framed cell with nothing typed opens it, live not taken) | sketch_ui_tests::configuration_names_take_spreadsheet_keys, enter_in_a_configured_value_moves_down_a_row |
| A row name: a click selects the cell, a double-click edits the name inline (no switch), Esc cancels | = (fixed: a click frames the name cell; the double-click and Esc as before) | sketch_ui_tests::configuration_names_take_spreadsheet_keys (the frame) |
| A configuration row's menu (corrected 08:55: the earlier row was taken with another row current): the current row has no Switch to and no Delete row, the default row no Set as default, the first no Move up, the last no Move down; the default row can be deleted while another is current | = (`config_panel` row menu) | `a_configuration_rows_menu_offers_what_live_offers` |
| Switching configuration (dropdown pick or the row menu's Switch to): the model changes in one frame ~1.0 s after the click; both lists stay as they are, no spinner; the dropdown takes Down + Return | = (green c7d388e8, live2 ours-1118 cfg: config-blocks with Extrude 1 Depth configured 20 / 40 mm: a dropdown pick changes the model in one frame at 0.30 s, both lists unchanged, no spinner; Up / Down + Return switch it) | `the_configuration_box_switches_by_down_and_return` (the one-frame change: by the code) |
| Y: the Parts row to opacity 0.5 at 73 ms, the part gone at 436 ms; Shift+Y back: 108 / 562 ms | = (fixed 11-18: the part is hidden / shown in place at the key; it waited for the regeneration: 269 / 669 ms on live2's lane) | list matrix "keys / Y and Shift+Y: the part goes and comes back with the key, not the regeneration" |
| Shift+I with a part selected: the Isolate dialog at (248, 79) 220 × 196 and the other parts translucent (1.4 s); the selection cleared (a Parts row or a face alike; 08:55); nothing selected: the part under the pointer; the lists don't change; Esc closes it and ends isolate | = (the lists no longer grey Default geometry while isolating: fixed 11-18, live2 ours-1118 ISOLATE-DEFAULT-GREY; the part under the pointer, the cleared selection and Esc as live) | `shift_i_isolates_the_selected_part_and_esc_ends_it` |
| Suppress from the row menu: the row italic, struck through, opacity 0.5 at 208 ms; Parts (N−1) at 332 ms; its consumed sketch turns black; the parts left renumber (Part 1, Part 2); the part gone at ~2.0 s. Unsuppress: 141 / 234 ms, graphics 1.0 s | = (local, faster; live2 ours-1118 on green 4a69d55b: the row 253 ms, Parts 403 ms (live 208 / 332), the part gone 0.95 s; Unsuppress 232 / 432 ms, 0.85 s: the list rows ~50–200 ms behind live's, the graphics ahead) | list matrix "suppress / the parts left renumber, the consumed sketch drawn", "suppress / from the menu, then Unsuppress" |
| Two features suppressed from one menu: one step, Ctrl+Z restores both | = (live2 ours-1118 on green 4a69d55b: one menu Suppress, Ctrl+Z restores both) | list matrix "suppress / two features from one menu: one undo step" |
| Rollback bar drag: starts after 6–9 px; the drop line snaps to the gaps between rows, switching at each row's middle; nothing regenerates while held (10 s) | = (the line and "nothing until release"; the 6–9 px start fixed: it dragged from 2 px) | list matrix "rollback bar / while held nothing moves or greys", "rollback bar / the drag starts past 6 px" |
| Rollback bar released: the rows below italic at 0.5, not struck through, 0.96 s; the graphics 1.11 s | = (struck through only when suppressed; local, faster; live2 ours-1118 on green 4a69d55b: rows 187 ms, graphics 537 ms) | list matrix "rollback bar / on release the rows below grey and the Parts list follows" (the look: render_feature_row) |

### sk-feel2-1118 (sketch Offset across the curve, dimension texts, live2 11-18 08:46) [skasm]

| Finding | Ours | Test |
|---|---|---|
| Offset arrow dragged back across the curve: the value goes through 0 and the preview jumps to the other side, the arrow flipping; the value shown has no sign; no stop at 0 or at the opposite edge; release keeps the preview, Enter commits with the palette ("24.8 mm") | = (the drag adds to the offset at the press on the arrow steps; over the curve it goes to the other side, the size unsigned; Enter opens the distance box) | sketch_mode `offset_preview_arrow_and_repeat` |
| A dimension label placed level with another dimension: follows the pointer 1:1 across it, no snap, no alignment line (sketch dimensions have no text inference; drawings do, D4) | = (the label at the pointer, stored where clicked) | sketch_mode `a_new_dimensions_label_snaps_to_no_other_dimension` |

### asm-feel3-1118 (instance / mate list, Insert, mate connector dots, live2 11-18 09:00) [asm]

| Finding | Ours | Test |
|---|---|---|
| Instance row hover → its outline in the graphics 1.07–1.25 s on live2's software-GL lane (the graphics' own hover 0.86 s there: the list adds ~0.2–0.4 s) | the outline on the next frame, no wait (live's 1.07–1.25 s is its software-GL lane plus its list's 0.2–0.4 s: a delay, not a target) | a_hovered_instance_row_outlines_the_part_without_a_tint (look only) |
| Mate row double-click opens its edit dialog | the same (`feature_row`: click_count ≥ 2 → `edit_mate`; a single click only selects) | assembly_feel_tests `a_mate_rows_double_click_edits_the_mate` |
| Mate Suppress / Unsuppress from the row menu: the row italic struck through at 198 ms / plain at 150 ms | the same, italic struck through and faint on the next frame (`toggle_mate_suppressed`, `suppressed_text`) | suppressed_rows_are_italic_and_struck_through (look) |
| Reopened mate, its part dragged: Limits ticked, or a limit's new value entered, puts the part back at the mate's zero (asm26-hinge-limits-edit s40, asm40-revolute- / -slider-drag-then-limits s24, asm41-ball s35, hm1222-userflow5 s168) | the same (a new value kept the part in its range before) | ticking_or_changing_a_sliders_limits_puts_its_part_back_at_zero |
| Mate rename (menu): the whole name selected; Esc cancels; Enter, Tab and a graphics click commit; F2 does nothing; Shift+N opens the same box (hm1222-userflow5 s188, both takes; asm-feel3-1118 read nothing) | the same: whole name selected, Esc cancels, Enter / leaving the field (Tab, a graphics click) commit; F2 unbound; Shift+N opens it on a mate too | shift_n_renames_a_selected_instance_and_a_selected_mate |
| Instance row drag starts after 8 px; the ghost 5 px below the pointer; the drop line switches at a row's middle; the drop reorders, Ctrl+Z restores | the same (26b5b87ff): past 7 px, the pill 5 px below the pointer, the line above / below the row by its middle; the drop is one Undo step | a_dragged_instance_row_lands_by_the_rows_middle |
| Insert (I): the shell at 363 ms, the list at 633 ms, the search not focused; filtering 353 ms after the last key; a Part Studio row inserts all its parts ("Inserted: 2"); the preview 1.1–1.8 s after the click, a graphics click places it (1.2 s) | the same flow: no search focus, a Part Studio row inserts all its parts ("Inserted: N"), the preview follows the pointer, a click places; it filters on each key (no 353 ms wait: a delay, not a target) | closing_the_insert_dialog_after_esc_leaves_no_redo (part) |
| Mate connector tool: a hovered face's boundary, white dots at its vertices, edge midpoints and centre; no dot in reach: the triad at the face's centroid | the same: white dots at the face's corners (larger), edge midpoints and centre; none in reach: the centroid | a_faces_connector_takes_a_dot_within_a_48_px_square_else_its_centroid (in the mate dialog) |
| Mate connector dot reach: a square of about ±48 px (Chebyshev; diagonal kept at (25, 46), lost at (26, 48); off an edge midpoint kept at (47, 40), lost at (49, 42)) | a 47.5 px square (26b5b87ff; was a 50 px circle): live's four points kept / lost alike | a_faces_connector_takes_a_dot_within_a_48_px_square_else_its_centroid |

### chips-expr-1118 (dialog chips, expressions, the #variable list, live2 11-18 09:00) [psui]

| Finding | Ours | Test |
|---|---|---|
| A chip hovered: its tooltip with its name to the right; that entity yellow-green, the others still orange | = (verified qa 11-21 09:2x, green 5b840ddf0: the tooltip right of the chip; fixed psui 11-18 22:38, `with_user_side_tooltip`; was ≠ live2 ours-1118 on 4a69d55b: under the pointer over the next chip) | dialogs matrix "fields / a row hovered lights its entity" (the tooltip's text and its place right of the chip) |
| A chip's × hovered: red, tooltip "Delete Edge of Extrude 1"; a click removes that chip | = (live2 ours-1118, green 4a69d55b): the × turns red and a click removes the chip, but its tooltip reads the chip's name, not "Delete Edge of Extrude 1"; = since 11-18 (verified live2 20:2x) | dialogs matrix "fields / a chip's x: its tooltip, a click removes the chip" |
| A click on a chip's body changes nothing; Delete and Backspace then do nothing | = (live2 ours-1118, green 4a69d55b) | dialogs matrix "fields / a row click leaves the selection as is" |
| A bare expression keeps its form with the default unit: "10+5" → "(10+5) mm", "(10+5)/3" → "((10+5)/3) mm"; "25.4mm" → "25.4 mm"; "1 in", "10 mm + 1 in", "2*#wall" as typed; "7 xyz" kept, pink (invalid) | = (live2 ours-1118, green 4a69d55b): "(10+5) mm", "((10+5)/3) mm", "25.4 mm", "1 in", "7 xyz" pink | fields matrix "Enter: the expression, its unit added" |
| "#" opens the variable list on the next frame: the matching variables (icon, name, grey value) and "New variable…", the first highlighted; it filters per key; a plain letter opens it too | = (12-10: the list open and the dialog's frame asked for with the key, `a_bare_hash_asks_for_the_frame_that_shows_the_list`; fixed psui 11-18 22:4x, below; was ≠ slower on green 4a69d55b, live2 ours-1118): the same list (variables, grey values, New variable…, the first highlighted) but ~0.7 s after the key (live: the next frame); fixed psui 11-18 22:4x: the dialog redraws when the list opens (a bare "#" changed no value, so the list waited for the caret's blink) | fields matrix "autocomplete: Tab after a bare # takes nothing" (the list read one frame after '#') |
| Enter on "New variable…": the "Create variable" panel beside the dialog, the name prefilled from the typed text; its Enter adds "#wa = <the field's value>" before the feature | = (green c7d388e8, vars: "#zz" + Enter on New variable…: the Create variable panel beside the dialog, Name "zz", Value "10 mm" selected; its Enter adds "#zz = 10 mm" before Extrude 1, Depth reads "#zz") | fields matrix "New variable…: Create variable beside the field" |

### sm-feel2-1118 (sheet metal panel, Sheet metal model arrow, Tab, Form, live2 11-18 09:12) [skasm]

| Finding | Ours | Test |
|---|---|---|
| Sheet metal table and flat view: graphics shrink 0.40 s, panel 0.75 s, table text 2.6 s, flat part drawn 2.9 s; the strip moves to the panel's left edge; close in one frame at 1.0 s | ≈ faster: the panel and table in the first frame (`toggle_panel`), the flat part computed in the background (`ensure_flats`); the strip sits at the graphics' right edge, so at the panel's left; the same button closes it in one frame | missing (strip position, one-frame close) |
| Bend row hover: the bend lit in 3D and flat at 0.59 s, the row tint at 0.69 s | = (`sm_hover_refs` in 3D, the bend zone outlined in the flat view), at once | sheet metal matrix "table / a row hovered lights its bend" (3D and the bend zone on the flat; timing: missing) |
| Sheet metal model edit: a white arrow at the plate's middle (blue when hovered); a click flips it and ticks "Flip direction up" | = std's own flip manipulator (`addFlipDirectionUpManipulator`), a click sets flipDirectionUp; at the plate's middle pointing up: inside the feature std's qCreatedBy(id, BODY) is the definition sheet, not the part built at its end (live smflip-1118; was a side face of the part, fixed 11-18) | model `sheet_metal_model_adds_std_s_flip_manipulator` (place and direction); colours: std's arrows are drawn as ours (`std_handle` → `arrow_glyph`), `manipulators::tests::a_dragged_handle_is_one_solid_blue_stroke` (white core, blue halo hovered) |
| Flange edit: no manipulator in the graphics (only the Bend angle flip button) | = (std adds manipulators only for a partial flange) | sheet metal matrix "Flange" |
| Tab: a picked profile fills "Flange to merge" by itself ("Face of Sheet metal model 1"), Subtraction offset 0.02 mm; the flat view shows the tab at once; no arrows | = std's editing logic fills the merge face from the profile and the offset with the model's minimal gap (0.02 mm); no manipulators; the flat as soon as its background recompute ends | model `tab_editing_logic_fills_merge_face_and_offset` (T2) |
| Form: "Preparing form…" with a spinner at the graphics' bottom centre while loading; Location(s) takes points, a face click leaves it empty | ≈ Location(s) takes sketch points and mate connectors only (std's filter), so a face is refused; no "Preparing form…": ours has no load to wait for (the library thumbnails load in the background) | `sm_feel_tests::a_face_click_leaves_forms_locations_empty` (a face click) |

### asm-views2-1118 (exploded, named positions, section, live2 11-18 09:19) [asm]

| Finding | Ours | Test |
|---|---|---|
| Explode arrow drag: the step's Distance = the pointer's travel at the screen scale, rounded to 0.1 mm (13 px → 1 mm … 60 px → 4.4 mm at ≈ 13.6 px/mm); 4–10 px drags give a 0 mm step | the same: the travel at the screen scale, rounded to 0.1 mm (0.01 in imperial) (`explode_drag_round`); a short drag makes a 0 mm step (asm, 11-18) | explode_drag_values_round; `a_short_explode_arrow_drag_makes_a_0_mm_step` (a 0 mm step with its dialog; 20 px = the travel at the screen scale) |
| Explode step: Enter keeps it; Esc removes it and ends the explode editing | the same (asm, 11-18): Enter keeps the step; Esc on a step a drag just made removes it and ends the editing | esc_on_a_new_explode_step_removes_it_and_ends_the_editing |
| No explode player or slider: Activate shows the exploded state in one jump (1.3–1.7 s); the steps' rollback bar moves the parts in one frame (1.4–1.7 s), not animated | the same: no player; Activate jumps to the state and to fit in one frame (asm, 11-18: was an animated zoom); the rollback bar moves the parts in one frame on release | activating_an_exploded_view_jumps_to_it_and_to_fit |
| Named position row menu: Apply / Edit / Duplicate / Update named position, Delete; a click or double-click on the row applies nothing | the same menu (Move up / down only with 2+ positions, Apply left out on the applied row: live 156–161); a click applies nothing (it edits the cell) | `a_named_positions_menu_and_apply_act_as_live` (the menu, Apply, a row click) |
| Apply named position: the parts jump in one frame (0.57 s), no animation; the row then selected | the same: one frame, the row marked applied; plus the "<name> is applied." toast (live extras-1118) | `a_named_positions_menu_and_apply_act_as_live`; model named_position_restores_driving_mate_values |
| Display states: a toolbar tool, not a right-strip panel | the same: a toolbar tool (`tb-display-states`), its panel on the left | `choosing_a_display_state_applies_it_at_once`, display_states_opens_with_its_name_box_focused |
| Assembly section arrow drag: a focused value box at the arrow during the drag (0.1 mm steps), tan hatched caps on every instance; the box stays after release, text selected | the same (asm, 11-18: the 0.1 mm steps and tan hatched caps while dragged were missing): the value box at the arrow during the drag, after release focused with its text selected | GPU `feel::a_section_arrows_drag_steps_by_a_tenth_of_a_mm_and_leaves_its_value_box_focused` (the caps stay tan while the dialog is open, live 16303) |

### live recheck 11-18 (today's landed Part Studio and sketch rows, green b5b664aaa, live 21:11–21:20 UTC)

Our app on its own Xvfb against live's values, by live's probes (pointer steps, screenshots, a 60 fps x11grab for timings; behaviours "live recheck 11-18";
live/feel/recheck-b5b664aaa/). Sketch reach outside sketch mode and the plane-first-move box were taken by live2 / qa today (TICKETS ce74247af, c19796e45).

| Row | Ours vs live |
|---|---|
| Edge hover reach | lights at 7 px = ; held to 8, lost at 9 (live 9–10) ≠ → fixed (a held edge picks 11 px wide); retake c3d3470d2: lights at 7, held to 9, lost at 10; **live reach-px-1119 (full-page shots): 5 over the background, 7 over its face, no hold: fixed psui 11-19 (3D "Edge")**; over a face 6 px straight across, not 7 (live mc-reach-1122 R4; a Ø8 boss's rim 7.26 px off took the top's middle, depth batch 1): psui 11-26 |
| Default plane row double-clicked | the plane stays selected = |
| Row tooltip | first visible 150–167 ms after the row lights, opaque ~250 (live 65–100 / 166–209) ≠ → fixed (the fade starts at a fifth, 110 ms) |
| Alignment on a snap (no rest) | = |
| Alignment with a passed midpoint (retake c3d3470d2, d2e0556f3) | the click level with L's midpoint makes a point at the midpoint (MIDPOINT on L) and the new end HORIZONTAL with it, the guide from the midpoint, as live (align-mid-1118) = |
| View cube corners from Front / Top (retake c3d3470d2) | the front-right-top corner gives Trimetric from Front and from Top, front-left-top the quarter-turned one, the Top face from iso Top = |
| View cube press held on a face (retake c3d3470d2) | = (live retake 11-19 on green e86fcb6ed: 0.40 and 0.45 s go to Top, 0.55 / 0.70 / 1.2 s nothing; live ≤ 0.48 / ≥ 0.5) |
| Symmetric on two lines | = (was ≠: B lands on A's mirrored line by its midpoint (86.165, −4.247)→(72.297, 16.554); live by its start (81.538, 2.692)→(67.671, 23.494) (live2 mirror-sym-1118; ours by the CLI, select-first); **retake c3d3470d2 (e8a6d531c): B (81.538, 2.692)→(67.671, 23.494) =**) |
| Trim past a chain's corner | = (was ≠: stops at the corner (the line crosses the chain 0.12 mm either side of it); live trims on to the next segment; unchanged on green 3c4e4c9f3 (f6ea6d5c3); **retake c3d3470d2 (0d069c5a8): trims through the corner to the next crossing, as live =**) |
| Dimension edit box | double-click, slow second click, label drag = ; the value drawn selected = once the window has focus (`xdotool windowfocus`; a bare Xvfb leaves the window inactive, so neither the box nor a feature dialog's field paints its selection) |
| Box drag | nothing lights during it = ; selection 67–83 ms after the box clears ≠ → fixed (selected at the release, no readback); **retake on green e86fcb6ed (19b715f15): =** |

### pattern-hole-1118 (P0, Linear / Circular pattern, Hole, Mirror dialogs, live2 11-18 09:27 + live 11:17)

behaviours "psui (lead 11-18 ~09:21, P0 feel): Linear / Circular pattern, Hole, Mirror" and "psui (lead 11-18 ~11:15, P0
feel): Hole dialog follow-up"; times on live's software-GL lane (preview times are its regeneration, ±150 ms polling).

| Finding | Ours | Test |
|---|---|---|
| Linear and Circular pattern: no manipulator, no distance / count / angle arrow in the graphics | = (green e503ca2f, live2 ours-1118 pattern: neither draws an arrow or a value box) | dialogs matrix "manipulators / patterns: none" |
| A typed count or distance changes nothing until Enter (3–4 s watched); Enter: the preview at 0.8–1.5 s | = (green e503ca2f, live2 ours-1118 pattern: "3" and "40" typed: no change for 3.5 s; Enter: the preview at 0.32 s) | dialogs matrix "preview / Linear pattern: a typed count waits for Enter" |
| Linear pattern: the preview instance (translucent) after the Direction edge is picked (3.0 s on live's lane) | = (green e503ca2f, live2 ours-1118 pattern: translucent instance 0.57 s after the edge pick) | dialogs_feel_tests::a_linear_patterns_instance_previews_once_its_direction_is_picked (translucent: the preview blended at 0.7) |
| Skip instances ☑: "Instances to skip" and a small white ring at each instance's centroid (the seed a dot); a hovered ring turns blue | = (green e503ca2f, live2 ours-1118 pattern: white rings at the instances' centroids, the seed a dot, the hovered ring blue) | dialogs_feel_tests::a_skip_ring_lights_and_a_click_skips_its_instance_then_keeps_it |
| A ring click adds the chip "(1, 0)" with a CLEAR link and drops the instance from the preview; a second click on it removes the chip | = (green e503ca2f, live2 ours-1118 pattern: chip "(1, 0)" with CLEAR, the instance gone at 0.74 s; a second click removes it at 0.24 s) | dialogs_feel_tests::a_skip_ring_lights_and_a_click_skips_its_instance_then_keeps_it |
| Circular pattern fields: Entities, Axis of pattern, Angle 360 deg, Instance count 4, Equal spacing ☑, Centered, Skip instances | = (green e503ca2f, live2 ours-1118 pattern: the same fields and defaults; a vertical edge as axis: the preview at 0.35 s, no arrows) | dialogs matrix "fields / Circular pattern's fields and defaults" |
| Hole: the dialog title (and the feature-list row) is the size summary "Ø 6.35 mm ↧ 12 mm", "… \| ⌴Ø 10 mm ↧ 5 mm" (Counterbore), "… \| ⌵Ø 10 mm X 90°" (Countersink); with no point its tooltip "[Hole] did not regenerate properly: No hole points selected." | = (fixed: an error naming only selection fields doesn't append it; was ≠ on green e503ca2f, live2 ours-1118 pattern, start holes: block + sketch "Hole points"): the titles and list rows as live (Simple, Counterbore, Countersink, Metric "Ø 5 mm ↧ 12 mm"); but the no-point tooltip appends "A parameter value is not valid." after "No hole points selected.") | dialogs_feel_tests::a_hole_without_points_says_only_that |
| Hole picks: only sketch points light (0.31–0.47 s after the pointer stops) and take; a part vertex or a face never lights and adds nothing | = (green e503ca2f, live2 ours-1118 pattern: a sketch point lights 0.28–0.51 s after the pointer arrives; a top corner never lights) | dialogs matrix "Hole / only sketch points light and take; a second click removes it" |
| Hole: each point click adds a chip "Vertex of Hole points" (with the click), a click on a picked point removes it; the first pick fills Merge scope "Part 1" | = (green e503ca2f, live2 ours-1118 pattern: "Vertex of Hole points" 0.20 s after the click, Merge scope "Part 1", the preview at 0.85 s; a click on it again removes the chip) | dialogs matrix "Hole / only sketch points light and take; a second click removes it" |
| Hole callout: one "Ø6.35 THRU" label on a leader to the first hole, in the face's plane (a second line "⌴Ø10 ↧5" with Counterbore); it covers points behind it | = (fixed psui 11-19, live2 hole-callout-1119: a fixed screen size at any zoom, face-on a 12 px cap and 95–96 px long, 6 px past the knee, its baseline 8 px over the 108 px underline; in Isometric the same size lying in the face plane, ×0.816, strokes ~1 px, not heavier. Ours was an 11 px cap on a 3 px gap; was ≠ on green e503ca2f: a long leader, the text along the face's far edge) | hole_callout::tests::the_callout_text_is_lives_length |
| Hole Simple / Counterbore / Countersink and Inch / Metric tabs: the title changes at 0.8–0.9 s, the preview at 2.5–2.8 s; Counterbore adds diameter 10 mm and depth 5 mm rows; Metric makes Ø 5 mm | = (green e503ca2f, live2 ours-1118 pattern: the title and list row at 0.13–0.28 s, the preview at 0.73–1.48 s; Counterbore 10 mm / 5 mm rows, Countersink 10 mm / 90 deg, Metric Ø 5 mm) | dialogs_feel_tests::the_hole_tabs_bring_their_rows_and_values (the rows and values; timing: qa's speed suite) |
| Hole depth typed: nothing until Enter; Enter: the title at 0.5 s, the preview at 2.8 s | = (green e503ca2f, live2 ours-1118 pattern: "5" typed: nothing for 4 s; Enter: the title at 0.19 s, the preview at 0.79 s) | dialogs_feel_tests::a_typed_hole_depth_waits_for_enter |
| Mirror: a side face in the Mirror plane box ("Face of Extrude 1"); the preview at 1.8 s; the operation turns to Add with "Merge with all" and Merge scope "Part 1" when the mirror touches the seed | = (green e503ca2f, live2 ours-1118 pattern: "Face of Extrude 1", the preview at 0.93 s, the operation Add with "Merge with all" and Merge scope "Part 1") | dialogs_feel_tests::a_mirror_across_a_side_face_adds_into_its_seed |

### asm-dstates-1118 + sm-form-1118 (Display states, Form placement, live2 11-18 09:25) [asm, skasm]

| Finding | Ours | Test |
|---|---|---|
| Display states: a toolbar tool; a floating panel at (246, 79) with "New display state name" focused, "+", "No display states created"; name + Enter saves the current visibility; then a native select "Select a display state" with ↻ / ✎ / ⊗; Esc closes the panel | the same panel (toolbar tool, name box + "+", "No display states created", then the select with update / rename / delete; Esc closes); the name box focused on opening (asm, 11-18) | display_states_opens_with_its_name_box_focused |
| Applying a display state: the instance rows at ~0.3 s, the graphics in one frame at ~0.85 s, not animated | the rows and the graphics in the same frame, not animated | `choosing_a_display_state_applies_it_at_once` |
| Form: the dialog at 0.95 s, "Preparing form…" with a spinner at the graphics' bottom centre for ~4.4 s; a sketch point fills Location(s) and Target face(s) by itself; the emboss preview ~5 s after the first point, ~1.5 s after the next; a placed location can't be dragged | = (green e503ca2f, live2 ours-1118 form: start sm-box + Sketch 4 points (30, 20), (45, 20)): Form Part Studio is remembered (std REMEMBER_PREVIOUS_VALUE: a fresh config opens empty, after one committed Circle emboss Form 2 opens with it, as live's account); the dialog at 0.10 s, no wait, a sketch point puts "Vertex of Sketch 4" in Location(s) at 0.19 s and fills Target face(s) by itself (0.64 s), the preview at 3.2 s, the next point's at 1.3 s, a placed location doesn't drag; the Location(s) row's two buttons as live's: the mate connector toggle and Flip direction (live form-buttons-1118: its "pencil" is flip-direction) [skasm] | features_c::form_editing_logic_fills_the_target_face (timings, buttons: missing) |

### studios-1118 answers (drawing feel, live2 11-18 11:22) [studios]

| Finding | Ours | Test |
|---|---|---|
| BOM table properties closed by Esc, ✕ or ✓: the table stays selected (grips, tan outline) | = (green e503ca2f, live2 ours-1118 drawing, start pin-block-asm-drawing: a placed BOM, right-click › BOM table properties…, closed by Esc, ✓ and ✕: grips and tan outline stay each time) | ui-parity drw-bom-table-properties (reader) |
| Drawing toolbar: the title tooltip at ~0.47 s, then the help popover at ~3.1 s (400 px wide at the frame's left, 37 px down, title bar + text, stays while resting); every tool but Undo / Redo has one | = (fixed 708cf617: the title tooltip at 450 ms, and 11-18 the kit's fade starting at 0.25 opacity, not 0: qa DRW-TOOLBAR-TOOLTIP-DELAY's extra ~150 ms was that invisible first frame on a software-GL display; the popover at 3.1 s, 400 px at the frame's left under the toolbar, title bar + numbered steps, covering the tooltip; texts our own words, DECISIONS 11-18) | GPUI feel `a_toolbar_tools_help_shows_after_3_s_under_the_toolbar` (440 ms none, 460 ms the tooltip, 3.2 s the popover) |
| Hatch Pattern list: under the field (1 px), its width + 2, 30 px rows, at most 341 px then scrolls; opens upward when the field is low; a second click on the field closes it and keeps the value | = (green e503ca2f, live2 ours-1118 drawing, start pin-block-asm-drawing, Hatch region: under the field, its width + ~2, 30 px rows; ANSI's 9 rows fit, ISO's list stops at ~340 px and scrolls; a second click on the field closes it, the value kept; the upward case not tried) | ui-parity drw-hatch-panel |
| Sheet properties › Custom: zones 4 × 4 (ANSI) / 6 × 4 (ISO) whatever the size before; width / height fields take the previous size's dimensions | = (green e503ca2f, live2 ours-1118 drawing, start pin-block-asm-drawing, ANSI A → Custom: zones 4 × 4, width / height 11 in × 8.5 in; ISO not tried) | ui-parity drw-sheet-properties-custom-zones |

### snap-diag-1118 (assembly Snap mode reach by direction, live2 11-18 11:40) [asm]

| Finding | Ours | Test |
|---|---|---|
| Snap mode corner reach is not a square: over the top face 45° up-left 72 px (51, 51), straight up 50; over the side face along the face diagonal 56 (26, 49), 45° down-right 49 (both land side-face aligned); off the part 50 (corrects "57 px square") | a dot of the face under the pointer within 51 px in x and y (up-left (51, 51), straight up 50); off it a part without mates follows the pointer with the turn and at the depth it last snapped with, and stays where let go (live hm0101-asm-snapoff; psui, 01-01) | a_snap_drags_reach_is_51_px_in_x_and_y, a_snap_mode_drag_off_its_target_keeps_the_turn_and_the_depth |

### field-keys-1118 + search-tools-1118 (value field keys, the "#" list's Tab, Search tools, live2 11-18 11:55) [psui, skasm]

| Finding | Ours | Test |
|---|---|---|
| A focused length field: wheel ±1 unit per notch, Up / Down ±1, Ctrl ±0.1, Shift ±10, Alt as plain, PageUp nothing; the text stays selected | = (green e503ca2f, live2 ours-1118 fields: Extrude Depth 10 → Up 11, Down 10, Ctrl+Up 10.1, Shift+Up 20.1, Alt+Up 21.1, PageUp 21.1, wheel up 22.1 / down 21.1, the text selected throughout) | dialogs matrix "fields / a focused length field's step keys", "fields / the wheel over a value field" |
| The wheel over an unfocused value field changes nothing | = (green e503ca2f: two notches over Depth unfocused, 21.1 mm unchanged) | dialogs matrix "fields / the wheel over a value field" |
| The "#" list: Tab takes the highlighted entry (as Enter), closes the list, the keyboard stays in the field | = (green e503ca2f: "#w" + Tab → "#wall_thickness", the list closed, "+1" typed into the field) | missing |
| Search tools (Alt+C): a 600 px panel under the toolbar box (which turns "Close search [escape]"), the input focused, "Start typing to search tools", footer hint and ☑ Highlight tool in toolbar (on) | = (green e503ca2f: x 1320–1919 from y 86, "Close search escape", the input focused, "Start typing to search tools", the footer and ☑ Highlight tool in toolbar) | sketch tools matrix "search / Alt+C opens the panel" [skasm] |
| The "#" list: Tab takes the highlighted entry (as Enter), closes the list, the keyboard stays in the field | = (green e503ca2f: "#w" + Tab → "#wall_thickness", the list closed, "+1" typed into the field) | sketch_ui_tests::dialog_field_lists_variables_by_their_word_prefixes |
| Search tools (Alt+C): a 600 px panel under the toolbar box (which turns "Close search [escape]"), the input focused, "Start typing to search tools", footer hint and ☑ Highlight tool in toolbar (on) | = (green e503ca2f: x 1320–1919 from y 86, "Close search escape", the input focused, "Start typing to search tools", the footer and ☑ Highlight tool in toolbar) | missing [skasm] |
| Search tools filtering: every key, ~60–90 ms; rows icon / name / shortcut badge; the first highlighted with an info pane (icon, name, help text); its toolbar button lit yellow while Highlight tool is on | = (fixed 11-18; green e503ca2f, live2 in Sketch 1: each key filters in 81–99 ms (f, i, l), the rows (Fillet shift f, Fix shift j, Flow, Offset o, Chamfer, Transform, Insert DXF or DWG), the first highlighted with its info pane; no sketch toolbar button lit with Highlight tool on: now the found tool, its group's ⌄ for a member, a constraint, Construction, Extrude / Revolve) [skasm] | sketchtools "search / the found tool lit in the sketch toolbar"; ops tool_search::a_sketchs_tool_search_ranks_as_lives |

### place-1118 (drawing placement: projected view, dimension, live2 11-18 17:19) [studios]

| Finding | Ours | Test |
|---|---|---|
| Projected view (P) preview: the new view's box, a 1 px frame rgb(154,165,175) with its geometry in grey rgb(159,159,159), centred on the pointer | = (fixed 11-18: `placing_view` drawn grey (159,159,159) by `ghost_picks`, its box in a 1 px (154,165,175) frame 8 px out, as a selected view's) | GPUI feel `a_projected_views_preview_is_grey_in_a_thin_frame` |
| Projected view direction: within 22.5° of the parent's horizontal / vertical axis the orthographic view (third angle), locked to the parent's row / column; past 22.5° the isometric, free on the pointer (dx 173: dy 60 locked, 80 iso; dx 373: 140 / 160) | = (green 1000e2a3f: the same grid and sweep, 20° Right, 25–65° iso, 70° Top, 165° Left) | GPUI feel `a_projected_view_locks_within_22_5_degrees_and_turns_isometric_past` (live2's grid) |
| Projected view timing on live's lane: preview 0.51 s after the parent click, 0.30–0.36 s after a pointer jump (0.31–0.66 s into the iso band) | a delay, not a target: the next frame | missing |
| Dimension placement (D, one edge): the line at the pointer's height (text middle on the pointer) either side of the edge and inside the view; the text follows the pointer's x everywhere, inside the extension lines too | = (fixed 11-18: ANSI, the value's `text_along` from the pointer as it is placed) | GPUI feel `a_placed_dimensions_value_follows_the_pointer_and_crowds_its_arrows_out` |
| Dimension placement arrows: text clear inside: arrows inside; text against an extension line (pointer 13 / 19 px inside an end): both arrows outside pointing in (53 / 59 px: inside); text past an end: arrows inside, the line carried out under the text | = (fixed 11-18: a value within its gap and an arrow of an extension line flips both arrows outside, `crowded`; past an end the line carried out, as before) | the same test |
| Section view (Vertical): the first click only picks the parent view; then a dash-dot cut line follows the pointer's x 1:1 and a click fixes it only on an inference point (an edge midpoint, a ~14 px orange dot within ~7 px; a point on an edge within 4 px), elsewhere a click does nothing | ≈ (fixed 11-18: `section_inference`: a vertex / centre, an edge midpoint within 7.5 px (14 px dot), a point on an edge within 4.5 px; elsewhere the first click picks the view, later ones do nothing; no line before the view is picked; live2 re-checked the flow and reach on green 548d795fb: =); the following line grey rgb(127,127,127), a long dash and two short ones (83 / 15 / 15 px, 16 px gaps, live2 rr/slc.png; was blue-violet short dashes): fixed 11-18 | GPUI feel `a_vertical_sections_cut_is_fixed_only_on_an_inference_point`, drawing_tools `dash_tests` |
| Section view preview: a grey box with grey hatch, x centred on the pointer, y locked to the parent's row; the arrows point away from the preview's side | = (fixed 11-18: the section being placed drawn grey with its hatch, no label, in the thin frame; live2 re-checked on green 548d795fb) | `placing_view` / `ghost_picks` (the projected test) |
| Detail view: the first click is the circle's centre, then a solid black circle follows with the pointer's distance as its radius; the second click fixes it | = (fixed 11-18: the sizing circle solid black, 1 px; was the blue-violet dotted overlay) | GPUI feel `a_detail_views_preview_is_grey_with_the_parents_circle_plain` (the placing circle) |
| Detail view preview: centred on the pointer, free (no row or column lock), at 2:1; drawn grey rgb(164,164,164) in a thin square frame 12 px clear of its circle, no label; the parent's circle stays plain solid while placing | = (fixed 11-18: `placing_view` drawn grey (164,164,164), no label, `detail_hide_profile` on the previewed view so the parent keeps the overlay's plain solid circle, the frame 12 px clear) | GPUI feel `a_detail_views_preview_is_grey_with_the_parents_circle_plain` |
| Auxiliary view: after the edge click a dash-dot fold line with arrows and the preview follow along the edge's normal only (row-locked); the preview a grey framed box centred on the pointer, no letters or label; the fold line midway between the parent's edge and the preview's frame; over the parent the preview sits on it | = (fixed 11-18: the view being placed drawn grey in the thin frame, no label, no letters at the arrows, the fold line midway to the frame, previewed over the parent too; row lock, centring and the flip as before) | GPUI feel `an_auxiliary_views_preview_is_grey_framed_without_letters_and_shows_over_its_parent` |
| Break view: a zigzag break line at the pointer over the view while hovering; a click places each; after the second the view breaks at once, the gap shown with two zigzag ends | = (fixed 11-18: the break line in the dialog's line type, black, at the pointer over the view and at the first click; after the second the view drawn broken until ✓) | GPUI feel `a_break_line_follows_the_pointer_and_two_clicks_break_the_view_at_once` |
| A placed break's line dragged: held, only an orange ghost of that line goes with the pointer; let go, that line alone moves, the view gets narrower or wider by the pull round its middle, the gap stays as wide (also over a narrower band), nothing is selected; one undo step | = (psui 12-26: ours moved the whole band with the view redrawn as it went, kept the line selected, and an off-centre break shifted the view; live hm1225-drw-breakdrag, two takes). A line pulled past the other isn't taken in live: ours stops at it | GPUI feel `a_break_line_dragged_moves_alone_and_the_view_keeps_its_middle` |
| BOM table placement: the fixed corner (top-right by default) on the pointer, the preview in black lines; near the frame's inner corner it snaps there with a 14 px hollow orange square (5 and 8.6 px taken, 12.8 not) | = (fixed 11-18: the frame's corners take the fixed corner within 10 px, the 14 px hollow orange square on it; the table under the pointer no longer lit, so black lines; its texts kept: live2 notes this take drew the cells without their texts) | GPUI feel `a_placed_bom_tables_corner_snaps_to_the_frames_corner_within_10_px` |
| Crop view drawing: after the first point a red ✕ and pink dotted inference line; the spline drawn open and black through the points to the pointer; the loop closes on the first point within ~5 px (5 / 3 px closed, 8 / 12 open), a click there ends it (orange, blue dots) | = (fixed 11-18: the profile being drawn black, open through the points to the pointer, the closed loop within 6 px of the first point where a click ends it; the red ✕ and dotted line only while the pointer is in line with the first point within 8 px (not 12), from it to the ✕ where the point snaps, horizontal through it just after its click (live2 wake-1118; live's stale leftovers not copied)) | GPUI feel `a_crop_spline_is_drawn_open_and_closes_within_6_px_of_its_first_point` |
| GTOL placement: the frame preview on the pointer (by its left edge's middle) with a pink alignment line; an edge lights orange from 4 px (8: not); a click on it attaches: the frame follows on a leader with an arrow at the clicked point (elbowed near, slanted far); a second click places it | = (fixed 11-18: a click on the lit edge anchors a leader with its arrow at the clicked point and the frame follows; a second click places it; the ⊕ a digit tall; the pink line is live2's stale woken point (wake-1118): a hovered vertex now wakes with a red ✕ that stays, and the frame lines up with it within 8 px (not 12) on a dotted line, snapping there) | GPUI feel `a_geometric_tolerance_clicked_on_an_edge_follows_on_a_leader_until_the_second_click`, `a_gtol_lines_up_with_a_woken_vertex_within_8_px` |
| Datum placement: the edge hovers orange with the symbol previewed; after the edge click the box follows on a solid black leader kept perpendicular to the edge (the foot slides under the pointer, within the edge's extent) | = (fixed 11-18: the hovered edge orange; after the click the leader square to the edge, its foot under the pointer and held at the edge's ends, no rubber band) | GPUI feel `a_datums_leader_stays_square_to_its_edge_within_the_edges_ends` |
| A placed datum's letter dragged by itself: it only slides along its leader, square to the edge; pulled sideways it stays, pulled over the edge it stands on the other side; the foot keeps its place | = (psui 12-26: ours let it go anywhere with a slanted leader; live hm1225-drw-datumdrag t1, second take open) | GPUI feel `a_datums_letter_dragged_stays_square_to_its_edge` |
| Surface finish placement: hovering an edge previews the symbol at the pointer on it (pink line, ✕); a click places it there at once and the tool stays on with the next preview on the pointer | = (fixed 11-18: the symbol previewed at the pointer, standing on the hovered edge, before and after each click) | GPUI feel `the_surface_finish_symbol_follows_the_pointer_before_and_after_a_click` |
| 2 point centerline snap: a hollow orange-red square rgb(255,89,0) / (255,130,63) on a vertex from 9 px straight-line along a 45° approach (≈6.4 px per axis; 10: none), as the Note tool's | = (fixed 11-18: the Note tool's hollow square, reach 9.5 px; the Dimension tool keeps its disc and 8 px) | GPUI feel `the_two_point_centerline_frames_a_vertex_from_9_px` |
| Note text: a click on empty sheet while typing commits the text and starts a new note there (placeholder "NOTE"); Esc drops the empty one | = (green 548d795fb, the same take; live's "NOTE" is the tool's preview, no second editor: mnote.png m2) | GPUI feel `a_click_away_from_a_typed_note_commits_it_and_the_note_tool_goes_on` |

### asm-fixed-drag-1118 (dragging a fixed instance, live icons2 10-23 + green 87edba241, live2 11-18) [asm]

| Finding | Ours | Test |
|---|---|---|
| A press-drag on a fixed instance: the cursor `no-drop` and a small fix glyph at the pointer, nothing moves, no toast; hovering it (no press) keeps the default cursor (behaviours "icons2 (10-23)" (b)) | = (the arrow with ⊘ and the fix glyph during the drag, the block stays; the default cursor at the release: the release refreshes the viewport's cursor, which ours had kept until a later hover) | `a_fixed_instances_drag_drops_the_no_drop_cursor_at_the_release` |
| A free instance's drag keeps the default cursor, no snap without Snap mode (icons2 (a)) | = (the default arrow; fixed asm 11-19: it moves in the plane of the screen without turning, the point drag had turned it 1–2° on 20 px) | `a_free_instances_drag_keeps_the_default_cursor_and_follows_the_pointer` |

### session-1118 (live's 10-minute modelling session, live/qa/session-1118/SCRIPT.md, replayed by qa 11-18 22:44 on green 87edba24) [skasm, core, studios]

Replayed in ours with the UI-script runner (qa-scratch/session/mksession.py, steps 2a-14c; the drawing from a seeded recent ISO_A3.dwt, the runner can't click a template row). Of live's 14
behaviours, 1 (no turn to the plane), 3 (box with the full-precision value selected), 4 (Enter keeps the field focused, text selected),
5 (the extruded sketch hidden), 6 (Add + Merge scope on a face sketch), 8 (Part pattern first), 9 (Mirror turns to Add), 10 (Sketch 1
edit rolls later features back, Parts (0)), 11 (undo takes back the bar move) and 12 (Rename selects the whole name) are =; 7's fillet
3 mm is live's remembered radius (spec default 5 mm, live 23:00): ours opens at the fresh 5 mm and, after an R3 Fillet ✓, the next
Fillet opens at 3 mm (qa-scratch/session/fillet-mem.json), =. Final part: ours 30133.35 mm³ /
30650.90 mm² against live's 29505.03 / 30273.90, from the pattern row below.

| Finding | Ours | Test |
|---|---|---|
| 2c: with no tool, click a rectangle corner, then the sketch origin: both selected; i adds COINCIDENT and the corner jumps to the origin | = (fixed, skasm 7a8ca3b20; qa 00:00 on green 99d2787e: corner selected, the origin click adds it (2 selected), i adds COINCIDENT (4 → 5)). Was ≠: the origin click cleared the selection | GPUI `a_corner_and_the_origin_selected_take_a_coincident` |
| 2d: in iso a dimension placement click at (40, −8) under the bottom line places the dimension (live retake 23:1x, 3 of 3; the session's plane pick was a click at (−15, 25) on the Right plane's face, a misfire) | = (places it, box open) | sketch_ui_tests::a_dimension_placed_under_a_line_in_iso_opens_its_box |
| 14a/b: Create Drawing of Tray, ISO_A3.dwt, No views, OK: the front view follows at View scale 1:2 (the title block SCALE 1:2) | = (fixed 11-18 [studios]: No views starts Insert view through the source pick, so the first view's scale is fitted per sheet: 1:2 for the 200 × 10 mm front on A3; the panel names the part by its property name, Tray, not its body name) | GPUI `workspace_tests::create_drawing_with_no_views_fits_the_first_views_scale` |
| 14b: after the front view and one projected view (below), further clicks right and diagonal place nothing | = (fixed 11-18 [studios]: Insert view's continuation places along the parent's axes only, a diagonal click places nothing; a P-started projected view still goes isometric past 22.5°) | GPUI feel `insert_views_continuation_places_no_diagonal_view` |
| 11: roll back to Extrude 2, insert Chamfer 1 (the hole's top edge, 1 mm), roll to the end: everything rebuilds (Linear pattern 1 = a Feature pattern of Extrude 2, 3 × 20 mm) | = (fixed by core 6a8e411db 11-19: every feature rebuilds, 29505.03 mm³ / 30273.90 mm² as live; checked on green f186b320 by skasm 11-26) | engine::feature_pattern_of_a_chamfered_hole_in_a_tray_cuts_the_floor, e2e::a_chamfer_inserted_before_a_feature_pattern_rebuilds_it |

### shortcuts-1118 (assembly + drawing default keys, live2 11-18 23:32) [asm, studios]

Every key of live's `assembly` (56) and `drawing` (55) maps (live/keys-1118/linux/capture.json; the Mac map is the same
keys) pressed in live and in ours in the same state: an automated pass over all keys, then each key with a difference
redone from a fresh state (live page reloaded on a fresh lane copy, ours relaunched). Ours: green faf73238b (the
assembly pass) and f09f8eca8 (the drawing pass and every redo). Evidence live/keys-1118/live2/ (vp-asm, vp-drw: live
before / +1.5 s and ours before / +1.5 s for each key). Mac: drawing Ctrl+S / Q / M stay Control on a Mac, and
⌘C / ⌘V and Ctrl+C / Ctrl+V both copy and paste (live's Mac sheet); ours binds the same (`drawing_keys::control_key`,
`ctrl_cmd`) = (checked in the code; no app is run on the Mac).

| Key (scope) | Live | Ours | Status |
|---|---|---|---|
| Shift+R View in high quality (asm) | a blue banner at the top "Viewing in high quality. Performance can decrease. [Disable]" | the Part Studio's bar, shared (`os_ui::high_quality_bar`); Disable turns it off (GPUI feel `the_assembly_keys_act_as_live`) | = [asm] |
| W Zoom to window (asm) | a blue bubble "Drag to create zoom bounding box. ×" | the same blue bubble while armed; a box zoomed or Esc ends mode and bubble (`ZOOM_WINDOW_PROMPT`; `the_assembly_keys_act_as_live`) | = [asm] |
| W Zoom to window (drawing) | no bubble | = (fixed 11-18: no bubble; the next drag zooms) | = [studios] — GPUI feel `drawing_keys_as_lives_shortcut_sweep` |
| N View normal to (asm, a block face selected) | the view turns normal to the face (the Right view of the block) | normal to the last selected planar face, else the hovered one (`view_normal`; `the_assembly_keys_act_as_live`) | = [asm] |
| Ctrl+C (asm, Part 1 selected) | no toast | no toast (`the_assembly_keys_act_as_live`) | = [asm] |
| Ctrl+V after Ctrl+C (asm) | (corrected live2 11-19 16:04, live/asm/paste-1119/) the copy comes in at once under the pointer where it is at the key (pointer at the lower right: lower right; at the upper left: upper left), opaque in its own colour, unselected, listed as Part 1 <2>; it does NOT follow the pointer afterwards and needs no click; the original stays opaque (its face pixels unchanged where the copy is behind it). The "see-through" in vp-asm/paste.png was the hovered copy's edges drawn through the original (hover / selection edges draw in front); one undo removes the copy | the copy at once under the pointer, opaque, unselected, not following it; one undo removes it (`paste_instances` › `drop_placing`; `the_assembly_keys_act_as_live`) | = [asm] (fixed 6686624b, landed 702c9878: was ≠, ours followed the pointer after the key) |
| Shift+S Snap mode (asm) | the toolbar button turns on; no bubble; a selection stays | the button turns on; no banner; the selection stays (`the_assembly_keys_act_as_live`) | = [asm] |
| Shift+P Hide all construction (asm) | hides the assembly's origin (its dot goes, the Origin row greys) | hides the origin (its row greys), a second press keeps it hidden as the Part Studio's; the origin is the Part Studio's 11 px ring with a dot (the triad only while picking it for a mate connector) (`the_assembly_keys_act_as_live`) | = [asm] |
| H Show mates mode (asm) | the toolbar button turns on and the Revolute's glyph (a pale square with the mate icon) shows at the mate | the hovered (else selected) instance's mates' glyphs, hidden ones too (GPUI feel `show_mates_mode_shows_the_hovered_instances_mates`); ours' capture had no hover (its before shot has no hover outline, live's has) | = [asm] (recheck 11-19 on green bd38f88d3 with the block hovered first: the button turns on and the Revolute's glyph shows at the mate, as live; recheck-1119/k-h.png) |
| Y Hide (asm, the block selected) | the block hidden, its edges still drawn in yellow while it stays selected | the block gone entirely | = [asm]: live's yellow lines are the block's hover outline left until the pointer moves (Part 1's row is no longer selected in live's +1.5 s shot): its redraw lag, not copied (parity, not shortcomings) |
| Shift+I / Shift+T Isolate, Make transparent (asm, a face selected) | the dialog; the face no longer highlighted | the same dialog; the selection cleared (`isolate_occurrences`; `the_assembly_keys_act_as_live`) | = [asm] |
| Shift+arrows (drawing: Coarse rotate) | pan the sheet 187 px a press on a 1919 × 1079 window (Shift+Down moves it down, Shift+Left left; measured on the full-size shots, live2 correction 11-18: "to the right" was wrong) | = (fixed 11-18: as Ctrl+Shift+arrows, a tenth of the canvas width toward the arrow: 187 px on live2's 1919 px window, its canvas ~1870 px) | = [studios] — GPUI feel `drawing_keys_as_lives_shortcut_sweep` |
| Shift+N Rename (drawing, a view selected, Sheets panel closed) | nothing visible (with the panel open: the view's row becomes a Rename box with ✓ ✕) | = (fixed 11-18: nothing; with the panel open the row's Rename as before) | = [studios] — GPUI feel `drawing_keys_as_lives_shortcut_sweep` |
| [ Show measure (drawing, a view selected) | the Measure panel at the top left ("Select entities to measure"), the selection cleared | = (fixed 11-18: the Measure panel at the top left, "Select entities to measure", the units dropdown (live's fixed order Inches, Millimeters, Centimeters, Feet, Meters, Yards, the drawing's own unit suffixed "(Drawing)" in its place, fixed 11-19 after live2's mm take mu-mm-units.png; tooltip Units), Show dual unit; the selection cleared; no bubble; the readout as live2's mu-mm-edge shots: picks listed in the box ("Line 1" ✕), "Measurements (Projected geometry)" / "Length:  40.00 mm", two decimals in the chosen unit, dual "[1.575 in]", "Relation: Line"; fixed 11-19) | = [studios] — GPUI feel `drawing_keys_as_lives_shortcut_sweep` |
| Space Clear selection (drawing, a view selected) | the selection cleared | = (fixed 11-18) | = [studios] — GPUI feel `drawing_keys_as_lives_shortcut_sweep` |
| Ctrl+S Sheets (drawing) | the Sheets panel opens over the left; the sheet stays where it is | = (fixed 11-18: the panel lies over the canvas's left, the sheet doesn't move; tool panels open beside it) | = [studios] — GPUI feel `drawing_keys_as_lives_shortcut_sweep` |
| The rest: asm 1–7 views, arrows, Ctrl/Ctrl+Shift arrows, Z / Shift+Z / F, I Insert, M Mate, Ctrl+M Mate connector, Shift+V Named views, Shift+X Section, ` Select other, J, K, S, Delete / Backspace; drawing D, Shift+D/R/H, Ctrl+M, L, C, G, R, M, H, V, I, Shift+L, B, T, N, P, S, Z / Shift+Z, F, arrows, Ctrl+arrows, Ctrl+Shift+arrows, Page Up/Down, Home, End, Shift+Q, Ctrl+Q, Ctrl+C / Ctrl+V (a view: the copy pasted beside it), Delete / Backspace | the same | the same | = |

### shortcuts-ps-1118 (Part Studio default keys, live 11-18 23:00–23:40) [psui]

Each of the 56 keys in live's `partStudio` map (live/keys-1118/linux/capture.json; the Mac map has the same keys), pressed once in live and once in ours from the same
state. Live reloads the page for every key, on a fresh "q keys" studio when the key changes the document; ours relaunches the green app (5c9229069 / c3d3470d2) on a
fresh copy of a block document. The pointer rests in the graphics at (1300, 700); keys that need a selection have Part 1 picked in the Parts list first. A
screenshot 1.3–1.5 s after the key (live/keys-1118/live/ps-pairs/). All 56 keys do the same thing in both apps: the same view, rotation, pan, zoom, dialog, tool,
toggle or bubble. Esc closes Curve/surface analysis in both. Mac: live's Mac and Linux maps match; ours binds Ctrl/⌘ pairs, Control-only keys and Redo as
live (`ctrl_cmd`, `shared_keys_follow_lives_list_per_os`) =. Feature-dialog widths and the sketch dialog's Show expressions differed only because of saved settings.

| Key (state) | Live | Ours | Status |
|---|---|---|---|
| A view key with the pointer resting on the model (Shift+1/2/3/4/5/6, Shift+Z, Ctrl+Shift+Down/Right) | whatever comes under the resting pointer lights after the view moves (a plane's or the part's orange outline, an edge) | nothing lit until the pointer moved: GPUI drops an element's hover at any key until the mouse moves; fixed psui 11-19: the viewport keeps its hover through keys (`InputModalityIndependent`) and picks again when hovered with no move | = (test a_view_key_lights_what_comes_under_the_resting_pointer; live retake on green e86fcb6ed, 4440e4af3: Shift+1 lights Front under the still pointer) |
| Shift+T Make transparent (Part 1 selected) | the dialog; the part drawn as a pale see-through ghost, its row no longer selected | the dialog; the part stayed selected (orange); fixed psui 11-19: Make transparent clears the selection as Isolate does | = (test make_transparent_clears_the_selection; live retake on green e86fcb6ed, 4440e4af3: pale ghost, row unselected) |
| Make transparent's translucency slider | remembered across reloads (dragged to the left, it reopened there after a reload; restored to mid-way after); Isolate's own slider sits apart, near the left | started at 0 like Isolate; fixed psui 11-19: each dialog's slider reopens where it was left (kept with the remembered feature settings, Isolate's and Make transparent's apart) | = (test the_transparency_slider_is_remembered_per_dialog; live recheck 11-19 08:05 on green 313a71d3: dragged mid-way, it reopens there, and after a restart; Isolate's stays at the left) |
| A dragged dialog's spot | kept across reloads per dialog (browser localStorage `panelLayoutManager.<user>.<dialog id>`: `sectionview-dialog` at (356, 103) = 150 / 100 px from the graphics corner, `feature-dialog` at (206, 3), `select-other-dialog` at (1360, 675), …) | kept in panel_positions.json | = |
| Delete / Backspace (Part 1 selected) | the Delete part 1 dialog; the part drawn as a see-through ghost with orange edges | the same dialog; the part drawn solid, tan | = (withdrawn 11-19 01:28: at load 4 ours shows the ghost with orange edges by 0.5 s; live by 0.5 s too (orange at 0.15 s); the 1.3 s tan shot was at load 28) |
| Shift+X Section view | the dialog at the list's side (~ (396, 192)) | the same with a clean config dir (the low-left spot was a 11-04 panel_positions.json "section" entry on this machine) | = (withdrawn 11-18 23:58) |
| Shift+Y Show selected parts (Part 1 selected) | the selection cleared | Part 1 stayed selected; fixed psui 11-19: Shift+Y on a selection clears it | = (editing matrix "Shift+Y on a selected shown part"; live recheck 11-19 08:05 on green 313a71d3: the selection cleared) |

### shortcuts-sk-1118 (sketch default keys, live 11-19 00:00–01:15) [skasm, psui]

Each of the 81 keys in live's `sketchEdit` map, pressed once in live and once in ours from the same state, inside Sketch 2 (one line on Top) of the block document,
which is opened by double-clicking its row. Live reloads the page for every key. Ours relaunches green 5c9229069 for every key, with a clean config dir. A
screenshot 1.3–1.5 s after the key (live/keys-1118/live/sk-pairs/). Every key but Ctrl+M, Shift+N, Shift+X, ` and Shift+V starts the same tool, dialog, view or toggle in both apps (two of those also differ in look, rows below); Ctrl+V was not compared (the clipboards differed). Live's studio picked up a pasted second line from
Ctrl+V on, which doesn't change the keys after it.

| Key (in a sketch) | Live | Ours | Status |
|---|---|---|---|
| Ctrl+M | nothing; the sketch stays open | the same (fixed 11-19, `sketch_keys_as_lives`) | = |
| Shift+N Rename | the sketch dialog's name becomes an edit box with "Sketch 2" selected | the same; Enter names the sketch (fixed 11-19) | = |
| Shift+X Section view | the Section view dialog over the sketch (the sketch dialog greyed behind it) | the same; its Esc leaves the sketch open (fixed 11-19) | = |
| ` Select other | the Select other box "(No selections found)" at the pointer | the same (fixed 11-19) | = |
| Shift+V Named views | the sketch closes (Part Studio toolbar back) and the Named views box opens | the same (fixed 11-19, the sketch kept as ✓) | = |
| C, R, G, L, A, Shift+A, Shift+S (a draw tool from the key, pointer still) | nothing drawn at the pointer until it moves | the same (fixed 11-19, `a_draw_tool_from_its_key_draws_nothing_until_the_pointer_moves`) | = |
| Shift+C Curve/surface analysis | "Edge of Sketch 2" in the field, the line drawn orange, "Length: 36.856 mm" at the bottom right | the same field; the line stayed blue, no length; fixed psui 11-19: the analysed curves are selected in the sketch (orange, the readout), as any sketch selection (live sketch-readout-1119) | = (test curve_analysis_in_a_sketch_selects_the_analysed_line; live recheck 11-19 on green 313a71d3: with one line of a rectangle selected ours took all four lines; fixed psui 11-19: the selected curves only, else every curve (live tools-1119 sc-2 / sc-3); test curve_analysis_in_a_sketch_takes_the_selected_line_only) |
| The rest: views 1–7, arrows, Shift / Ctrl / Ctrl+Shift arrows, Z / Shift+Z / F / W / N, constraints (I, Shift+O, E, H, V, B, Shift+L, Shift+K, T, Shift+M, Shift+Q, Shift+G, Shift+J), D, X, M, O, U, Q, Shift+A, Shift+U, Shift+F, S mini toolbar, Shift+E / Shift+W (close the sketch, open the feature), Shift+D, [, Shift+R, Shift+P / P / Shift+H / K / Y / Shift+Y / Shift+I / Shift+T, Delete / Backspace, Space, Ctrl+C | the same | = |

### reach-px-1119 (hover reach read from full-page screenshots, live 11-19 02:40–02:57) [psui, asm]

Lane 4. The pointer stepped 1 px at a time (450 ms per step) toward the target and back out, and each step was read from a full-page screenshot of what
live draws. Clip screenshots on this lane miss the hover overlay, so they're not used. The distances are px from the drawn edge pixel to the pointer.
These are what the user sees; reach-1118 (16:29) read the viewer's own pick and got more for the silhouette. Evidence: live/feel/reach-px-1119/.

| Target (iso, fit) | Live, drawn: lights at / still lit to | Ours | Status |
|---|---|---|---|
| A block's silhouette edge over the background (vertical, "start two-blocks" Part 1) | **5 / 5** (6 out: nothing), 2 rounds; a click 4 px out selects the edge, at 5 nothing (2 rounds) | 7 / 10 on green 88545e5d7; psui 11-19 (queued 7963482d): 5 / 5, no hold (edges picked at their drawn width, by distance); retaken psui 12-10: lit at 4.5, not 6, both sides, 1x and 2x | = (`a_click_beside_an_edge_selects_what_is_lit`) |
| The same edge in the assembly ("start two-blocks asm") | 5 lit, 6 not, 2 rounds | 5 / 5, no hold (the shared Viewport pick; retaken psui 12-10: lit at 4.5, not 6, going in and back out) | = (`a_silhouette_edge_lights_from_5_px_with_no_hold`) |
| A part's outline in the assembly with another part behind it | the part drawn at the pointer's own pixel: 0.74 px inside the pin's outline the pin, 0.26 px outside the block behind it; a press there takes the same part | 5 px of reach until psui 12-29; now the same | = (live2 hm1229-asm-pressedge t1; `a_press_beside_a_parts_outline_takes_the_part_drawn_there`) |
| An edge between two faces, approached over its own face (the side face, at a quarter of the edge, away from its midpoint ⊙) | **7 / 7**: the face is hovered (thin boundary) to 8, the edge (thick) from 7 in, and back at 8 on the way out, 3 rounds (one at the midpoint, 2 at the quarter). A click 6 px inside the face takes the edge, 8 px takes the face (2 clean rounds) | 6 / 7, no hold (retaken psui 12-10; live's later mc-reach-1122 R4 lights it 6 px straight across, not 7) | = (`a_click_beside_an_edge_selects_what_is_lit`) |
| A vertex, approached along the screen diagonal over the background | lit at 8.5, not 9.9; held to 8.5 | the pointer's pixel -7 to +6 px from the vertex on both axes (live vertex-reach-1209): 8.5 along the diagonal from below right, 9.9 from above left | = (`a_vertex_lights_in_its_square_as_live`) |
| A plane's vertical outer edge (Front / Right in iso, over the background) | **6 / 6** (7: nothing) | 6 / 6 (retaken psui 12-10: lit at 6, not 6.5, Front's and Right's vertical edges) | = (`a_plane_lights_6_px_past_its_edge`) |
| A plane's slanted outer edge (Top in iso) | 7.2 lit, 8.05 not (row "A plane hovers…") | 9.1 / 9.9 on green 88545e5d7; psui 11-19 (queued 7963482d): 7 (49°), the border picked at its drawn 2 px; retaken psui 12-10: lit at 7.5, not 8, Top's and Right's slanted edges | = (`a_plane_lights_6_px_past_its_edge`) |
| Assembly hover timing ("start two-blocks asm", the pointer jumped onto Part 1's top face, 10 rounds) | the first draw 93–261 ms after the pointer stops (median 255), a second at ~515 ms more; the Part Studio the same (99–263, median 260) | the Part Studio's: the assembly's hover is the shared Viewport's (`prehighlight_delay`, app-core `prehighlight_waits_for_a_pause_as_live`; by the code) | = [asm] |
| Drawing: a click beside a view selects it (Top view of "start two-blocks", 1:2, left edge, 2 rounds) | selected out to 13 px, not at 14; hover lights at 13, not 14, with no hold (1 px steps, 450 ms, full-page shots, 2 rounds; row "View edge / inside hover reach" has 14–16) | = (fixed 11-19: a reach of 3.45 sheet mm, 13.6 px at the fit's ~3.93 px/mm: lit and taken at 13, not 14; GPUI feel `a_view_lights_and_is_taken_within_its_reach_in_sheet_mm`) | = [studios] |
| Extrude, a click between two sketch lines | live reads the 11 × 11 px square round the pointer: lines are 3 px wide, the area with the lowest (1 + distance / 7.07 px) × (1 − its free pixels / 121) wins. A strip is taken from 4.08 px on; at 3.05 px the region beside it | the same: 34 of 35 clicks; the other one (s491) lies 0.4 px from the limit | = (live2 hm1226-strip-region t1, t2; dialogs_feel_tests::a_strip_its_lines_cover_gives_the_region_around_it) |

### feel-cov-1120 (assembly drag and mate preview, live 11-20 02:50–03:10) [asm]

Lane 1 "start two-blocks asm" copy, iso at 0.058965 mm/px; behaviours "feel coverage (11-20)", live/feel/cov-1120/.

| Action | Live | Ours | Status |
|---|---|---|---|
| A1b A press on a free instance, then a move | the first move past 2 device px and 50 ms drags, taking the whole delta from the press; the ~0.6 s / 15–17 px of the first take was lane 1's software GL and the drag-start round trip (live drag-delay-1120, A1b withdrawn) | 2 px and 50 ms (`a_free_instance_drags_past_2_px_and_takes_the_whole_move`) | = [asm] |
| A1 A 150 px drag of a free instance | the full pointer delta in the screen plane (-7.66, -4.422, 0) mm from the press, no dead zone; drawn 7–29 ms after each move; after the release not selected, the hover outline only | the same (`a_free_instances_drag_keeps_the_default_cursor_and_follows_the_pointer`, the 17 px test above) | = [asm] |
| A2 A new Fastened's second connector | the moving part jumps connector to connector, its hidden edges a thin amber box through the other part; the stored transform unchanged until ✓ | the same: the previewed part drawn x-ray as Insert's (`a_mate_previews_moving_part_shows_its_edges_through_the_others`); stored unchanged till ✓ (`a_new_mates_preview_moves_the_first_pick_alone_…`) | = [asm] (live's draws at 155 / 651 / 1319 ms are its round trips) |

### sketch-tools-1119 (P0 sketch tools: Line, Rectangle, Circle, Tangent arc, Dimension, Trim; live 11-19 03:58–04:32) [skasm, psui]

Only what the rows above don't already cover (inference reach, snap priority, glyph place, value boxes, Esc / Enter / Space mid-chain, the Trim
trail and hover). Lane 4, sketch on Top, view normal, 3.44 px/mm; constraints read back by REST after ✓. Ours: green 0576a7b17 on :127, clean
config, the same strokes; constraints by `noshape sketch get`. Times are live's first frame after the input (software GL, upper bounds).
Evidence: live/feel/sketch-tools-1119/ (shots, sketch1-constraints.json); ours /root/live-scratch/sk19/ours/.

| Item | Live | Ours | Status |
|---|---|---|---|
| Line, press-drag | one segment from the press to the release (dashed preview with its length while held), then the chain ends: no rubber band after the release, the tool stays; first moved frame 6 ms | the same | = |
| Line, double-click | ends a click-click chain at that point: the segment to it is made, no rubber band follows, the tool stays | the same | = |
| Line, press-drag from the chain's last end | no tangent arc: the drag only moves the rubber band, the release adds no point, the chain goes on from the same end | the same | = |
| Line chain: a second segment square to the first | COINCIDENT + PERPENDICULAR to the previous segment, no VERTICAL (H on the first) | the same (fixed 11-19, `square_to_a_held_line_is_perpendicular`; live recheck 07:36 on green af11b6d5: Perpendicular, no Vertical) | = |
| A lone vertical line drawn across a horizontal line (end landing on it) | VERTICAL + COINCIDENT (on the line), no PERPENDICULAR | the same (fixed 11-19; live recheck 07:36 on green af11b6d5: Vertical + Coincident. A line crossing a held line with both ends clear is still Perpendicular on af11b6d5, but live retook it 11-19 06:47 as VERTICAL only, not 1866 (e)'s Perpendicular; skasm's fix is queued 394e7c79) | = |
| Corner rectangle (g): click-click or press-drag | both make it; light-blue preview with its width above and height left; made: 4 corner COINCIDENT, PARALLEL × 2, PERPENDICULAR (top–left), HORIZONTAL (top), the width's value box shown; first frame after the first corner 6 ms | the same (corners share points) | = |
| Centre point rectangle (r) | the same set plus a construction centre point with two MIDPOINT (each diagonal's corners) | the same | = |
| Esc after the first corner / the circle's centre | nothing is made and the tool ends (toolbar button off) | the same | = |
| Circle (c): click-click or press-drag | both make it; Ø label left of it while drawn, the Ø value box after; no constraint; a radius point at a line's height takes TANGENT to the line even 150 mm past its end | the same | = |
| Tangent arc: where it can start | on a curve's end or its lit curve (tarc581): the end lights while the pointer's pixel centre is within 8 px of it on both axes (a 16 px square, diagonal 11.3 px lit), with the tool and in Select; inward the line lights from 8 px and a click there starts at the end; a click or press-drag elsewhere starts nothing | the same square (sketch_mode `in_point_square`), a lit curve starts at its nearer end; sketch_hover a_lines_end_lights_and_starts_a_tangent_arc_in_its_8_px_square | = |
| Tangent arc: made | R label while drawn, then COINCIDENT + TANGENT and the R box; the tool stays but nothing follows the pointer: the next arc needs a new start click on an end | the same (fixed 11-19, `a_tangent_arc_ends_its_run_and_previews_smoothly`; a Line chain's Shift+A arc still goes on; live recheck 07:36 on green af11b6d5: one arc, Tangent, nothing follows) | = |
| Tangent arc preview | a smooth arc | the same (fixed 11-19: within 0.05 px of the arc; live recheck 07:36 on green af11b6d5: smooth) | = |
| Dimension: the placement click | the value box (palette) opens 494 ms after the click (first frame 14 ms), the value selected; Enter applies (frame 48 ms), the tool stays | the same box, the value selected, open 120–180 ms after the click (60 fps recording); Enter closes it within a frame and applies (about 80 ms later) | = (ours faster) |
| Dimension: press on a line and drag | nothing: no preview, no box, no dimension on release | the same | = |
| Trim, a drag from empty space | a thin grey trail from the press; each piece goes the moment the trail crosses it (mid-drag, not on release); first trail frame 6 ms | the same | = |

### list-1119 (feature list and Parts list gaps on a 30-feature part, live 11-19 05:00–06:45) [psui, core]

Only what the list matrix and the featurelist-feel / ps-feel2 / parts-list rows don't already cover. The matrix already has rename (menu,
Enter / Esc / F2, double-click opens the dialog), Shift / Alt / Ctrl clicks, autoscroll, an invalid drop, the drop line and the hover link
from the list to the graphics. Live: lane 4, a scratch Part Studio with 30 features (a 200 × 100 × 20 plate, 12 through holes as Sketch +
Extrude pairs, Fillet 1–3, Chamfer 1); DOM state + WebGL draw times, 3 runs. Ours: green eedbe40e on :127, clean config, the same 30
features built by CLI, xdotool input, 60 fps screen recording aligned to the wall clock (first changed frame / last changed frame), 2–3 runs.
Evidence: live/feel/list-1119/ (p*.json, shots); ours /root/live-scratch/fl19/ours/.

| Item | Live | Ours | Status |
|---|---|---|---|
| A feature row's drag start | the ghost and drop line come at 6 px straight down / right / up (none at 5) and at 7.1 px diagonally (none at 5.7): past about 5.5 px | past 2 px (gpui's default; only the rollback bar has its own 7.5 px) | = (fixed psui 11-19: feature and folder rows drag past 5.8 px; list matrix "drag / a feature row's drag starts past about 5.5 px"; live2 retake 11-19 12:30, green d6bf1d4c7, recheck-1119/psui-list: holds: 5 px no ghost, 6 px the ghost (dm.png)) |
| Reorder on the 30-feature part (Chamfer 1 dropped above Fillet 1) | the row in its new place 0.13–1.49 s after the release, graphics settled 1.7–2.7 s; Ctrl+Z: the row back 0.23–1.12 s, graphics 1.8–2.0 s | the row 79–127 ms, graphics 0.50–0.62 s; Ctrl+Z 87–105 ms, 0.32–0.36 s | = (ours faster) |
| Rollback bar dragged up over 14 features (from the end to above Sketch 9) | the 14 rows grey 0.25–0.98 s after the release, graphics settled 1.4–1.9 s | rows 66–114 ms, graphics 0.20–0.26 s | = (ours faster) |
| Roll to end (the bar's menu) with 14 rolled back | the rows back 1.34–1.38 s after the click, graphics settled 2.5–3.0 s | rows 116–121 ms, graphics 0.18–0.22 s | = (ours faster) |
| Suppress an early feature (Extrude 2 of 30) from its row menu | the row struck through 1.44–1.54 s after the click, graphics settled 3.0–3.8 s; Unsuppress 1.31–1.33 s / 2.9–3.2 s | 127–169 ms / 0.41–0.46 s; Unsuppress 95–162 ms / 0.40–0.51 s | = (ours faster) |
| A row click and a second row click (adds) | the row selected 106–127 ms, its part drawn selected by 0.52 s; the second 106–123 ms | 123–179 ms; the second 133–159 ms | = |
| A suppressed feature's menu | Rename / Add selection to folder… / Unsuppress, Dynamic suppression ▸ / Add comment / Roll to here / Delete | the same (Add comment left out: cloud) | = |
| A failed feature's menu (Extrude 2 failing with Extrude 1 suppressed) | Rename / Edit…, Edit healthy moment of Extrude 2…, Edit Sketch 2…, Show dimensions / Add selection to folder… / Suppress, Dynamic suppression ▸ / Add comment / Show dependencies… / Roll to here / Delete: no Zoom to selection, no appearance | the same | = |
| A row failing because a feature above it is suppressed | red name, its own icon, no warning triangle (p6-failed-menu.png) | red name with a warning triangle on the icon | = (fixed psui 11-19: no triangle when a feature it uses is suppressed; test a_feature_failing_under_a_suppressed_one_has_no_warning_badge; live2 retake 11-19 12:30, green d6bf1d4c7, recheck-1119/psui-list: holds: Extrude 2 red, plain icon (l0z.png)) |
| A new folder's menu (New folder over Sketch 2 + Extrude 2, the folder selected) | Hide other sketches, Hide all sketches / Section view…, Suppress, Dynamic suppression ▸ / Clear selection / Expand ▸, Collapse ▸ / Edit sketch appearance…, Add appearance to feature… / Delete | the same without Hide other sketches and Hide all sketches (the matrix's "on folders" gap) | = (fixed psui 11-19: the new folder clicked keeps its features selected, its menu starts with the hide items; list matrix "folders / a selected folder's menu starts with the sketch hide items"; live2 retake 11-19 12:30, green d6bf1d4c7, recheck-1119/psui-list: holds once the folder is clicked: Hide other sketches, Hide all sketches first (f4c.png); a right-click straight after Enter in the name box, without that click, shows no Hide items, as live's own recording does (tests/ui-parity/live/folder-rclick-menu.json: the folder related-highlighted, not selected) (f3c.png)) | Superseded (live 11-28 folder-default-1128, fl-folder-menu s6): New folder + Enter selects the folder alone, default name or typed; its menu is the folder's own, Rename first; ours the same (psui 11-28, list matrix "folders / the default name selects the folder too"; the 11-19 row retired).
| Parts list eye | 20 × 20 at the row's right end (x 210–230 of 40–240), shown on hover; a click greys the row in 107–114 ms, graphics settled 1.0–1.4 s; a second click shows it again in 134–213 ms | the same place; 112–159 ms / 135–222 ms, graphics 0.36–0.87 s | = |
| Parts list row tooltip | "Part 1" beside the list, right of the row and centred on it, like a feature row's | under the pointer (a plain tooltip; feature rows have the side one) | = (fixed psui 11-19: beside the list as a feature row's, also the default geometry and curve rows; list matrix "hover / a Parts row's tooltip right of the row"; live2 retake 11-19 12:30, green d6bf1d4c7, recheck-1119/psui-list: holds: "Part 1" right of the row, centred (t1c.png)) |
| Parts list row look | the part icon and the name; no appearance swatch (the colour is only in the graphics and Edit appearance…) | the same | = |
| A hole edge hovered in the graphics | lit; no feature row tinted (every row's class unchanged) | the same: graphics hover lights the edge only (`highlighted_hover`), rows tint from the selection or a row hover | = (psui 11-20, test sketch_ui_tests::a_hovered_edge_tints_no_list_row) |

### sm-cfg-io-1119 (sheet metal tools, configurations, import / export: gaps, live 11-18 / 11-19) [skasm, studios, dx]

Only what the sheet metal matrix, sm-feel2-1118, cfg-1118 and ps-feel2-1118 don't already cover. Live times are first / settled ms from the
input (dom = the dialog or list changed). They come from three places: the recorded session live/qa/session-sm-1119 (11-19 03:40), new
captures 11-19 06:45–06:55 (live/feel/sm-1119/) and the import / export capture 11-18 (live/dx/import-export-1118/). Ours: qa's replay of
that session on vibe2 (~/tmp/qa/smsess/r4, first / settle) and green eedbe40e on :127 (clean config, xdotool, 60 fps screen recording,
the same 100 × 60 plate with a 20 mm flange, r 15).

| Item | Live | Ours | Status |
|---|---|---|---|
| Sheet metal model: toolbar button → dialog; Thicken tab; a region picked | 220 / 681 (dom 383); 221 / 2009; preview 160 / 815 | 166 / 925; 117 / 573; 162 / 851 | = |
| Flange: dropdown item → dialog; an edge picked; Distance + Enter | 281 / 1980; preview 14 / 2571 (chip at 114); 181 / 2028 | 115; 176 / 1078; 91 / 186 | = |
| Partial flange ticked; Second bound ticked | 286 / 1972; 257 / 2164 | 84 / 752; 81 / 376 | = |
| Tab: dropdown item → dialog; a profile region picked | dialog at 289 (graphics 2.0 s); the pick fills Tab profile and Flange to merge ("Face of Sheet metal model 1") at 135, preview settled 2.7 s | dialog 149; both chips 162, preview 0.83 s | = |
| Bend: dropdown item → dialog; a sketch line picked | dialog at 240: Bend line, Sheet metal face to bend, Bend alignment [Bend line], [Bend angle] 90 deg, Use model bend radius ✓, Use model K Factor ✓; the line fills Bend line and "Face of Sheet metal model 1" at 411, preview 2.4 s | the same fields; 105; both chips 104, preview 0.94 s | = |
| Bend relief type changed in the Sheet metal model dialog | edit (double-click the row) 249 / 3055; the type picked 146 (dom), preview 1.9 s; ✓ 91 / 1658 | edit 84 / 382; the type picked 186 (no relief to redraw on this model); ✓ 68 / 159 | = |
| A bend face clicked in the 3D view, the Sheet metal table open | the face selected, its Bends row outlined blue and its zone lit orange in the flat view; hovering the face changes no row (p3-bend-clicked-zoom.png) | the same (`sm_follow_pick`): sm matrix "3D view / a click on a bend face" | = (fixed; live recheck 11-19 09:06 on green bfe09bcd: the face orange, Bends row 1 outlined, its flat zone filled orange) [skasm] |
| Configurations: a name typed in the empty Name row + Enter (a row added) | 214 / 1486 (dom 31) | 101 | = |
| Configurations: a cell of an inactive row edited + Enter | dom 21, nothing rebuilds, the cell stays outlined | 9, the same | = |
| Configurations: a cell of the active row edited + Enter | rebuilt, settled 1.5 s (dom 19) | panel 40–106, rebuilt 0.27–0.32 s | = |
| Configuration switched from the Configuration dropdown | 362 / 1384 (dom 108) | panel 118–339, graphics 0.37–0.57 s | = |
| Export… (part row) | the modal at 485–939, the format list ready at 1.6–2.1 s, on the remembered format | shown with its list at 112 (settled 0.41 s), on Parasolid (fresh config) | = |
| Export: Esc; Enter in File name | closed in 95–143; Enter exports at once ("… is being prepared for export" bubble) | 97; Enter goes on to the save step (the OS save dialog) | = |
| Import…: the file chosen → "Import to Onshape" | 380–470 | 353 | = |
| Import: the Import button | the dialog closes ~1 s; "CAD Imports" tab at the end ~2.0 s; the imported tab after the active one ~7.5 s; the view stays; bubble "<file> has been imported. Open document" | closes 0.12–0.32 s; both tabs by 0.2 s in the same places; the view stays; the same bubble | = |

### tools-1119 (Feature / Variable Studio, Measure, Section view, Appearance: gaps, live 11-19 07:00–08:03) [studios, psui]

Only what the Variable Studio / Feature Studio rows, the measure matrix, measure-mass-1118, ps-feel2-1118 (Hide / Isolate) and ui-speed-1118
(Mass properties) don't already cover. Live: lane 4, scratch elements in the lane document (a Feature Studio with a "Feel cube" feature, a
Part Studio with a 40 × 30 × 10 block and a 20 mm Feel cube, a Variable Studio a / b / c), page-side DOM ms from the input event plus WebGL
draws, and live's 11-18 fsvs-feel numbers where noted. Ours: green 0bfc1ed0 on :127, clean config, the same elements built by CLI,
xdotool input, 60 fps screen recording (first changed frame, so ours includes input and paint time live's DOM numbers leave out).
Evidence: live/feel/tools-1119/; ours /root/live-scratch/tl19/ours/. The completion and error-marker rows (08:00): a scratch Feature Studio in live, ours green 313a71d3 (/root/live-scratch/dt19/ours/).

| Item | Live | Ours | Status |
|---|---|---|---|
| Feature Studio: a key typed in a comment line | the character in the DOM 45–58 ms after the keydown | on screen 73–111 ms after the key | = |
| Feature Studio: Ctrl+S (Commit) | the Commit button greys in 36 ms (11-18, median) | 132–170 ms on screen | = |
| Feature Studio committed, then the Part Studio tab | the Parts list 0.57–2.47 s after the click, graphics settled 1.9–2.9 s (a plain switch: 0.56–0.68 s / 1.6–2.0 s) | rebuilt and drawn 130 ms after the click (plain switch 89–93 ms) | = (ours faster) |
| Variable Studio: a digit typed on a selected Value cell; Enter | editing at 84 ms (11-18); committed, the cell below selected, at 39 ms (next frame 78) | 86 ms; 75–110 ms | = |
| Variable Studio: an invalid expression ("a *") + Enter | the cell pink (parameter-error, os-invalid-textbox) 185–267 ms after Enter, the selection moves down; hover: "Error regenerating." | pink at 151 ms | = |
| Variable Studio: the add row's first key; "12" + Enter | 841–858 ms (8 of 10), 73–81 ms (2) (11-18); the invalid name pink at 526 ms | 92 ms; pink at 385 ms | = |
| Measure: a face, then a second face clicked | "Parallel dist: 10.000 mm" 0.61–0.80 s after the second click | 127–178 ms | = (ours faster) |
| Section view (Top) arrow dragged | the value box follows; the cut redrawn every 0.4–0.6 s while dragging; settled 1.0 s after the release | the value box follows; redrawn every 0.12–0.43 s; nothing left to redraw after the release | = |
| Feature Studio: a key typed that starts a completion ("o" on an empty line; "opE") | the list open (.ace_autocomplete) 239–242 ms after the keydown, as you type, no Ctrl+Space; "opE": Operator declaration (snippet), operator (keyword); gone at "opEx" (live 11-19 08:00) | on screen 94 ms (356 ms the first time), the same two items | = (ours faster) |
| Feature Studio: a syntax error typed ("x" alone on a line), then deleted | the gutter marker and the red underline 858–946 ms after the key; cleared 750–766 ms after Backspace | marker and underline at 1986–2054 ms; cleared 77–79 ms | = (fixed 11-19 f4e766b8: marked 800 ms + its draw after the last key, ~900 ms; the 1.9 s came from fsvs-feel-1118's 1891 ms; the clear ~675 ms after the key since studios 11-21, fv-1121) |
| Feature Studio: the error's gutter marker (on line 1, hover for the message) | a red filled square with a white × (fs-notice-error), the tooltip with the same icon (fsac-err-hover.png) | a red "{!}" glyph, in the gutter and the tooltip | = (fixed 11-19 f4e766b8: Ace's red square with a white ×, gutter and tooltip) |
| Appearance (Part 1 row › Edit appearance…) | the dialog 203 ms after the click; the part drawn with an orange outline while it's open | 127 ms; the part drawn plain, no outline | = (fixed psui 11-19: its parts drawn with the orange band, untinted, from the open; ✓ / ✕ clear the selection (a3-cancelled); dialogs matrix "Appearance / the part outlined while open, its new colour at once") |
| Appearance: a palette swatch clicked | the part red on the next frame (38 ms), still with the orange outline (a2-red.png) | the part filled orange (a selection tint) at 260 ms, hiding the new colour; a second swatch changes nothing visible | = (fixed psui 11-19: the part in its new colour on the next frame, before the regeneration, still outlined; the same dialogs matrix row). live recheck on green 7dd22735 (vibex6, loaded): 484–678 ms. psui 11-19 12:10 on vibe2 llvmpipe (release, 1920×1080, a 2 ms X pixel watcher on the swatch and the part): the swatch's tick 0–60 ms after the click, the part 60–120 ms after the tick, i.e. the next 3D frame, which costs that much on a software rasteriser (no regeneration wait); on a GPU it's one frame. To retake live on a GPU or an idle host |

### qa-feel-1119 (P0, qa's interaction-feel suite on green 223cec7e, rerun on eb3b06a8) [psui]

| Finding | Ours | Test |
|---|---|---|
| face-rclick-select-fillet-faces: Select ▸ Fillet faces on a flat face selects nothing (live 0) | ≠ → = (fixed psui 11-19: the driver's diagonal move to the submenu row crosses "Select other…", which closes the submenu at once, as live's (live2 submenu-diag-1119: no safe triangle, the crossed row takes the hover in its first frame); the click then lands beside the still open context menu, where live's only closes the menu and ours selected the Top plane under it: a left press that closes an open menu now gives the graphics nothing. The face menu flipping above the pointer (eed093d94, live's) put the path over that row) | chrome matrix "menus / a diagonal move to a submenu row closes it on the row it crosses"; feel_tests::a_click_beside_an_open_context_menu_only_closes_it |
| dialog-checkbox-convert-back / -rclick-convert, dialog-query-rclick-clear-all, fillet-chip-clear-missing / -edit-healthy-moment: after a field's menu item one Esc cancels the dialog | ≠ → = (fixed psui 11-19: the menu item's keyboard hand-back counted as Tab past the dialog's end, which leaves Esc dead (fea9cbbe); only a forward Tab does now; the vibe2 rerun: clear-all and clear-missing match) | dialogs matrix "fields / after a field's menu item, one Esc cancels" |
| analysis-interference: no bottom-right readout while Interference detection's dialog is open; the other analysis tools keep it (analysis-connection, -zebra, -zebra-flip-edges, -reflection, -deviation, -deviation-options: Area 1120 / 1200 mm²; edge-menu-curve-analysis: Length 40.000 mm) | ≠ → = (fixed psui 11-19: ours kept the face's "Area" after Interference detection took its part; 11-20: that fix hid it under every analysis tool, qa ANALYSIS-READOUT-HIDDEN, now Interference only) | measure_feel_tests::only_interference_detection_hides_the_summary, ::an_edges_curve_analysis_from_its_menu_keeps_its_length |

### cov-1120 (feel coverage: Feature / Variable Studio, drawings, assembly drag, a partial flange; live 11-20 02:50–03:10) [studios, asm, psui]

Live: behaviours "feel coverage (11-20)", live/feel/cov-1120/ (lane 4 FS / VS scratch elements, page ms from the input; lane 1 drawing / asm /
SM on kept copies, ANSI A at 0.23245 mm/px, the two-blocks iso at 0.058965 mm/px, sm-box iso 6 notches in).

| Item | Live | Ours | Status / test |
|---|---|---|---|
| F1 FS typing pairs | no auto-pairing (Ace behaviours off): "(", "[", '"' alone, Backspace one character; "(" over a selection replaces it | the same (`auto_close(false)`) | = feature_studio_ui_tests::typing_pairs_nothing_and_enter_after_a_brace_indents_without_closing_it |
| F2 FS Enter after "{" | the new line +4 (soft tabs), no "}"; a statement keeps the indent; "}" on the indented blank line outdents to its "{" line | the editor's smart indent; a typed "}" outdents to its "{" line (studios c249e0ed9) | = [studios] (the indent: the test above; the outdent: feature_studio_ui_tests::ace_feel_outdent_triple_click_bracket_boxes_and_wheel; qa verified 0bc7e772e) |
| F3 FS mouse: words, lines | double-click a word, triple-click the line with its newline, Shift+click extends, a drag selects per character | the editor's (select_word / select_line), the triple-click with the newline (studios c249e0ed9) | = [studios] (feature_studio_ui_tests::a_double_click_takes_the_word_and_a_triple_click_the_line, feature_studio_ui_tests::ace_feel_outdent_triple_click_bracket_boxes_and_wheel) |
| F3 FS wheel | 72 px a notch (4.5 lines of 16 px), drawn 9 ms after the wheel | 72 px a notch (studios c249e0ed9) | = [studios] (feature_studio_ui_tests::ace_feel_outdent_triple_click_bracket_boxes_and_wheel) |
| F3 FS bracket match | the caret beside "(" / ")": both brackets boxed 1 px rgb(192,192,192), 8 × 16, no fill; none at Home | the same (`update_bracket_box`, studios c249e0ed9) | = [studios] (feature_studio_ui_tests::ace_feel_outdent_triple_click_bracket_boxes_and_wheel) |
| V1 VS double-click a Value | its editor in 46 ms with the whole text selected; typing replaces; Esc reverts with the cell selected; a click on another cell commits; a second single click on the selected cell doesn't edit | the same | = variable_feel_tests::a_double_clicked_value_edits_all_selected_esc_reverts_a_click_away_commits |
| V2 VS "#" in a Value | the list in 62 ms, under the cell, 31 px rows: only the variables above the row, no "New variable…"; "#b" filters; Enter commits | the same (the list on the key) | = variable_feel_tests::the_value_cells_hash_list_holds_the_variables_above_only |
| D1 drawing view drag | an orange (selected) frame while dragged; its aligned children stay, then jump on release; not selected after | moves alone, children follow on release, unselected after | = drawing feel::a_dragged_view_moves_alone_until_release_and_esc_puts_it_back (the orange frame: no test) |
| D2 dimension text drag | the line follows the text's height, extension lines lengthen, arrows flip outside near an extension line; drawn plain while dragged; tan with grips after | the same | = drawing feel::a_dimension_moves_from_5_px_and_4_px_is_a_click, the_dimension_tool_marks_its_picks_as_live_and_keeps_the_placed_one_selected (drawn plain while dragged) |
| D3 drawing wheel | ×1.060 a notch about the pointer, out the exact inverse; drawn 8–23 ms after | the same (`drawing_wheel_zoom_amount`, 2^(1/12)) | = app-core navigation::tests::wheel_notch_zoom_per_platform, drawing_wheel_uses_delta_y_when_wheel_delta_is_zero |
| A1 / A1b asm instance drag start | the first move past 2 px and 50 ms drags, taking the whole delta from the press (live drag-delay-1120 withdrew the 15–17 px: lane 1's software GL and the drag-start round trip, not a threshold) | 2 px and 50 ms (`a_free_instance_drags_past_2_px_and_takes_the_whole_move`; qa verified b2b0cf9a9) | = [asm] |
| A2 asm mate preview | the 2nd connector click jumps Part 2 onto Part 1 (a thin yellow ghost box at its old place), settled 1.32 s; stored only on ✓ | the same, settled in a frame or two | = (faster; qa's speed rows) |
| S1 SM partial flange handle | a point on the flange edge: a ~12 px blue ring with an arrowhead each way; dragging it along the edge sets End conditions › Distance in 0.1 mm steps (25 → 36.8 mm over 60 px at 0.23 mm/px), no value box | none (the native Flange added no handle); now std's handles from the evaluator (`partial_flange_manipulators`, keyed as std so `flangeManipulatorChange` applies the drag; 0.1 mm steps by `linear_step`), drawn as std's TANGENTIAL point: a 13 px ring with a hollow 12 px arrowhead each way (`tangent_point_polylines`; a partial Fillet's bounds too) | = (fixed psui 11-20, model sheetmetal_frames::partial_flange_bound_handles_as_std, manipulators::snap_tests::a_tangential_point_is_a_ring_with_an_arrowhead_each_way) |
| R7 context menus (round 2) | drawn 106–151 ms after the right-click (a feature row, the Part Studio tab, empty graphics) | 69–138 ms | = (faster; qa's speed rows; the "Right-click → menu drawn" row above) |
| R8 rollback bar drag | tooltip "Rollback bar"; held: a blue "Rollback bar" pill at the pointer, a blue drop line with a ring, the row under it lit light blue (its geometry too), the bar's old place grey; nothing rolls until the release; then the rows below grey italic, graphics settled 1.31 s | the same; the row under the bar wasn't lit (gpui's hover sleeps during a drag): now lit from the drag's move | = (fixed psui 11-20; list matrix "rollback bar / while held nothing moves or greys"); qa FEEL-ROLLBACK-DROP-ROW: the tooltip was ~33 px under the bar (live ~22: 3 px under the 7 px line, now `TipSide::Below`) and showed again on the dropped bar (now none until the pointer leaves it): list matrix "rollback bar / its tooltip 3 px under it, none on it after a drop" ; qa 11-20 10:3x: no row lit under the line while held (gpui's hover sleeps in a drag), now the row's own fill (`row_hover_filled`, read by "while held") |
| R8b the bar held over a default plane (live sel-gestures-1122 bar-over-top-held, bar-released-over-top) | Top's row lit with its eye, and the plane; the drop line clamped under Default geometry; dropped there, no 'Top' tooltip | the same (11-22; was: the last feature row under the clamped line lit, Sketch 1, and a 'Top' tooltip after the drop: qa FEEL-ROLLBACK-CLAMP-HOVER) | = (list matrix "rollback bar / held over Top: Top lit with its eye; no tooltip after the drop") |
| R9 Top › Section view… | a floating "Section view" dialog 180 ms after the click, Exclude / Include, "Section plane 1 (Top)" already in, Items to exclude empty; the cap tan with hatching, one arrow on the origin along +Z; settled 2.6 s | the same | = list matrix "menu / the Top row's Section view… opens on Top", sketch_ui_tests::a_section_cap_is_tan_only_while_its_plane_is_just_picked, another_section_planes_arrow_drags_it; qa FEEL-SECTION-ARROW-FOOT: our shaft started ~20 px off its ring (a length of 12 % of the model), now at the ring (`SECTION_ARROW_FOOT`), same row; qa 11-20 10:3x: then 27 px ring to head (live 61): the section arrow is longer than Extrude's (live manip 10-28: shaft to the head's base 66 px, constant px), now `SECTION_STEM_PX`, the_section_arrow_reaches_about_100_px_from_its_plane |
| R3 Dimension tool picks (qa P0 FEEL-DIM-PICK-READOUT, cov2-dim-orient) | the bottom-right readout shows the picks: "Point" X / Y / Z after the first, "Min dist 35.982 mm" after the second, kept while the pointer goes to place it; none once placed (the value box open) | none (the readout read the selection only); now the tool's picks while it has any (`SketchEditor::readout_entities`) | ≠ → = (fixed psui 11-20) sketch_ui_tests::the_dimension_tools_picks_fill_the_readout |

### feel-cov-1120 (feel coverage round 2: sketch chains, Escape, undo, paste; the partial flange's handle; live 11-20) [skasm]
Evidence: live/feel/cov-1120/cov2-*.json; ui-parity scenarios as named.

| Row | Live | Ours | Test | Status |
|---|---|---|---|---|
| R1 Line chain closed on its start | the closing click ends the chain; the next click only starts a new line; the tool stays | the same | ui-parity sketch-line-close-ends-chain | = |
| R1 a second click on the chain's last point | ends the chain, no zero-length line; the tool stays | the click did nothing and the chain went on; now ends it | scene `a_second_click_on_the_last_point_ends_the_chain`; ui-parity sketch-line-last-point-ends-chain | = (fixed) |
| R1 a double-click on the next point | the segment to it is made and the chain ends; the tool stays | the same | ui-parity sketch-line-double-click-ends-chain | = |
| R2 Line press-drag | one segment, no chain | the same | ui-parity sketch-line-press-drag-one-segment | = |
| R10 one Escape mid-chain (Line) | ends the chain and leaves the tool | the same | scene `line_clicks_chain_and_one_esc_exits_the_tool`; ui-parity sketch-line-one-escape-leaves-tool | = |
| R10 Escape after placing a dimension | the 1st closes its value box and keeps Dimension, the 2nd leaves the tool | the same | psui `dimension_box_escape_as_live`; ui-parity sketch-dim-two-points-above-left | = |
| R3 Dimension on a slanted line's two ends, placed above-left (weak: one take) | the horizontal distance | the app's value box read "0 mm" (qa FEEL-DIM-TWO-POINTS-ZERO: a quick click took the stale hovered line, not its end); now a point in reach wins the click | scene `a_dimension_between_a_lines_ends_from_the_origin_reads_their_distance`; psui `a_dimension_between_a_lines_ends_clicked_quickly_reads_their_distance`; ui-parity sketch-dim-two-points-above-left | = (fixed 4e51cce3) |
| R5 Ctrl+Z / Ctrl+Y after a 3-segment chain | one segment per press each way | the same | ui-parity sketch-undo-one-segment-per-step | = |
| R6 Ctrl+V in a sketch | Transform with the copy added and selected; the copy follows the pointer; a click places it, leaves the tool, nothing selected; one undo step | the copy stayed where it landed and the click was Transform's; now follows and the click ends it | scene `a_paste_follows_the_pointer_until_a_click`; ui-parity sketch-paste-follows-pointer | = (fixed) |
| S1 Flange, Partial flange on: its bound's handle | a blue ring (~12 px) on the edge with a blue arrowhead each way along it; a 60 px drag 25 → 36.8 mm in 0.1 mm steps (~0.23 mm/px), the field live, no value box; the picked edge orange whole | was a white one-way arrow and only the edge's piece the flange leaves lit (qa FEEL-SM-PARTIAL-FLANGE-MANIP); now std's TANGENTIAL linear manipulator drawn as the ring with two heads, dragged along the edge as std's arrows (0.1 mm steps), the edge lit as before the flange (`changed_picks` takes edges) | model `sheetmetal_std::a_partial_flanges_bound_is_a_tangential_handle_on_its_edge`; psui `a_partial_flanges_edge_is_lit_whole_while_edited` | = (the edge chip's "Unknown…" and the unchanged wall preview: live's own) |

### fv-1121 (Feature Studio, Variable Studio, tab bar, version graph; live 11-21 05:27–06:05, recheck 06:01–06:05) [studios]
Evidence: live/studios/fv-1121/ (times.json, recheck/); behaviours "studios fv-1121" and "studios fv-1121 recheck".

| Row | Live | Ours | Test | Status |
|---|---|---|---|---|
| FS error fixed (Backspace) | the underline gone 582–757 ms after the key, the gutter ✕ 658–783 ms (the 11-18 275 ms row is out of date) | cleared ~370 ms after the key (a 275 ms check); now ~675 ms (580 ms) | feature_studio_ui_tests `a_new_error_shows_800_ms_after_the_last_key_and_its_fix_clears_at_580_ms` | = (studios 11-21) |
| FS error typed | shown 871–1026 ms after the key | ~900 ms | the same | = |
| FS autocomplete on an empty top-level line | `d` lists 9 snippet rows (Define feature / table / computed property…); none right after `export const ` | the same | fs_complete tests | = |
| FS autocomplete in a function body | open 294–382 ms after the key; Enter inserts the snippet, Tab doesn't accept, Esc keeps the text | 230 ms; the same keys | `the_completion_list_shows_230_ms_after_the_key` | = |
| VS double-click on a cell | edits with the whole text selected (Value 2/3, Name 3/3; CDP's dblclick never opens it) | the same | variable_feel_tests `a_double_clicked_value_edits_all_selected_esc_reverts_a_click_away_commits` | = |
| VS a focused or edited cell | its column header #d7d7d7 (others #eaeaea) | no header change | variable_feel_tests `the_focused_cells_column_header_turns_grey` | = (studios 11-21) |
| VS / Part Studio Variable table, dark; the panel | dark: headers #555555, the focused cell's #333333; the Part Studio's Variable table panel greys its focused section's header the same in both themes; an edited value's chip over the row above (or the header) light #d0dbe5, dark #4b5761 (live fv-1121 dark) | dark #666666; the panel no header change and no chip; the chip #d0dbe5 in dark too | sketch_ui_tests `an_edited_value_greys_its_header_and_shows_its_value_above` | = (studios 11-21) |
| Tab › Rename, Esc | the field closes, the old name kept | the field stayed open | workspace_tests `esc_in_a_tab_rename_keeps_the_name` | = (studios 11-21) |
| Version graph node hover / click | a tooltip with the branch name ("Main"), its row not tinted; a click does nothing | the row's "Open version …" and tint; a click opened it | history_feel_tests `a_graph_nodes_tooltip_is_its_branch` | = (studios 11-21) |
| Version graph row hover / click | tinted rgb(222,241,251), "Open version V2"; a click opens it | the same | history panel tests | = |

### feel-1225 (drags, boxes and clicks in assemblies, drawings and sketches; live2's hm1223 to hm1225 takes, two each) [psui]

| Item | Live | Take | Status |
|---|---|---|---|
| Move triad: an arrow or ring held | its value box has the keyboard; a second drag of the same arrow counts on; a ring shows no minus | hm1224-asm-triad3, -triaddrag | = (f16f930f11) |
| …a click on the triad | leaves the value box and the keyboard in it; left with Esc it doesn't take the keyboard back | hm1224-asm-triaddrag s20, -triad2 s32-39 | = (8cc1f951c8, ccb18bec37) |
| …an empty click after a triad drag | the first keeps the selection, the second clears it (triad4 t2 s94 alone cleared at the first) | hm1224-asm-triad2, -triad3, -triad4, -triaddrag | = (f16f930f11) |
| Box in an assembly, Ctrl held | takes off parts only: a selected face, edge, mate or connector stays | hm1224-asm-box3 s116, -ctrlbox2 | = (377b2bc54f) |
| An instance's row clicked while a mate dialog is open, one connector picked | nothing is selected and no pick is added; the pick stays | hm1224-asm-dialoghover s37 (two takes) | = (assembly_ui_tests.rs) |
| …Escape while the box is held | the box goes, the release selects nothing | hm1224-asm-box3 s143-146 | = (e66bdffd39) |
| …a click on empty after the box | clears what the box caught, quick or slow box (no click is swallowed) | hm1225-boxout-asm4 | = |
| Box in a sketch, then a click | swallowed only when the box began as a long press (still within 10 px at 0.5 s), else it acts at once | hm1225-boxhold2, -boxhold3 | = (41c4cfd0d3) |
| Crossing box in a Part Studio, a line just beyond it | a 60 x 60 px box leaves two edges 1.2 px beyond it (its three edges and four faces only) | hm1225-boxout-ps s34 | = (`box_select.rs` `a_small_crossing_box_leaves_an_edge_just_beyond_it`; was 1.5 px of reach) |
| Box in a Part Studio, then a click | after a box begun as a long press that took something the next click does nothing, the second clears; after a quick box, or one that takes nothing, the first clears | hm1225-boxout-ps | = (`feel_tests.rs`) |
| Box in a Part Studio, then a click | after a box begun as a long press on a part's face or a shown plane's square that took something the next click does nothing, the second clears; after one begun on empty space or with the planes hidden, a quick box, or one that takes nothing, the first clears | hm1225-longclick t1, t2; hm1225-boxout-ps | = (`feel_tests.rs`) |
| A part under a Parallel or Planar mate dragged | it moves with the pointer and never turns when a move alone can follow; also pressed where it lies flush in the fixed part's face | hm1224-asm-ctrlbox2 s23, drag16-asm-parallel, -planar | = (e88629fd2a; tests in solver.rs, assembly_feel_tests.rs) |
| An edge's middle, coming on in small steps | the midpoint is kept to 8 px, gone at 9; a jump beside it lights the whole edge until the next move | hm1225-edgemid-move, -edgemid-face (the state names a picked middle EDGE, its readout says Point; 8 px inside the box live took the middle only because its pointer crossed the edge on the way, not scored) | = (1d5c8f90b4, c65077c3ff) |
| An edge reached from the background or another part's face | in the same square as over its own part's face: farther along the diagonal than straight across, also from inside a hole and with a dialog open | hm1224-reach2-hole, -over; ev1214-session-flange-edit-history s125-126 | = (`feel_tests.rs` a_round_edge_is_taken_all_round…; `renderer.rs`) |
| An edge's middle, coming on in small steps | the midpoint is kept to 8 px, gone at 9; a jump beside it lights the whole edge until the next move | hm1225-edgemid-move, -edgemid-face | = (1d5c8f90b4, c65077c3ff) |
| …with Dimension, Coincident or Midpoint | taken up to 9.5 px to the left of the middle or above it, 8 px to the right or below; the edge from 10 and 8.5 px on | hm1223-edgemid s178, hm1224-edgemid2 | = (`midpoint_target_tests`); Midpoint over the Origin makes the constraint at once in ours: open |
| Drawing dimension dragged | by its text (from 8 px) or an arrow only; by its lines nothing moves; Esc while held puts it back | hm1224-drw-dimdrag2 | = (8016e8a512) |
| Note's leader: its end dragged / pressed beside the text | the end moves, orange while held / the bend moves sideways, nothing selected after | hm1224-drw-leaderdrag2 | = (3cc30f3923, 8169165caf) |
| Callout (balloon) dragged by its number / by its leader's end | the number goes with the pointer, the end stays / the end stays where it's dropped, on the edge, another edge or inside the face, the number stays; one undo step each | hm1225-drw-balloondrag, two takes | = (`a_balloons_leader_end_stays_where_it_is_dropped`) |
| Balloon, note (with a leader or without) or geometric tolerance pulled by its text while unselected | not selected afterwards, as a dimension; selected before, it stays so | hm1226-drw-balloonsel t1, hm1226-drw-notesel t1, notesel2 t1, notesel3 t1 (t2 queued), hm1224-drw-leaderdrag2 (two takes) | = (`a_text_dragged_unselected_stays_unselected`) |
| Ordinate dimension: a value pulled outwards / its line pulled | the whole chain goes along, already while held, one undo step, nothing selected after / nothing moves | hm1225-drw-orddrag t1 | = (`an_ordinate_value_pulled_out_takes_its_chain_along`) |
| Ordinate dimension: a value pressed off its middle and pulled | its middle goes to the pointer, the row with it | hm1225-drw-orddrag3 t1 (t2 queued) | = (the same test) |
| Ordinate dimension: a value pulled to within 8 px (screen, any zoom) of the other value's old level / 8.5 px off it | it snaps level with it, the row with it, held and let go / it stays at the pointer | hm1225-drw-orddrag4 t1, hm1226-drw-orddrag5 t1 (t2 queued) | = (the same test) |
| Radius / diameter dimension: its value dragged | the value goes with the pointer from wherever it is grabbed, round the circle and into the hole; no level snap; a 3 px pull does nothing | hm1225-drw-raddrag2 t1 | = (`a_radial_dimensions_value_moves_with_the_pointer`; was: it jumped about 12 mm beside the pointer) |
| Cutting line: its end / its arrow dragged | the end slides along the line and stays there / the line is selected | hm1224-drw-sectline, -sectiondrag | = (0a03936549) |
| Detail circle | moves by its centre grip only | hm1225-drw-detail3 | = (0a03936549) |
| A hole's callout in the 3D view, seen from all sides | its text runs along the sketch's x (never its y), reads left to right on the screen and is never mirrored; upright it reads upwards; its place stays, the shelf under the text's feet, the leader at the shelf's end by the hole | hm1225-holecall-plane, -turn, -upright, -top, -bottom, -back | = (`hole_callout.rs`) |
| Cutting line: its end / its arrow dragged | the end slides along the line and stays there, nothing selected while held or after / the line is selected at the release | hm1224-drw-sectline, -sectiondrag | = (0a03936549, 30809ee818) |
| …its letter dragged | the letter moves alone, also while held; the arrow stays on the line, nothing selected | hm1224-drw-sectline2 | = (5e4ae7b747) |
| …its body dragged | nothing moves, nothing lit while held; the line selected after, as by a click, its section framed | hm1225-drw-sectmid | = |
| Cutting line / detail circle selected on its own | tan like a hovered one while the pointer is on it, orange with its arrows, letters and grips once it is gone, tan again when it comes back | hm1225-drw-sectmid s30, s52, s74, -detaillink s21, s31 (both takes); drw-tools-1119 centermark-sel | = (`a_cutting_line_hovered_frames_its_section_blue_and_its_body_does_not_drag`; was: the cutting line stayed tan with the pointer gone, the circle orange under it) |
| Detail circle | moves by its centre grip only; its centre, not selected, pressed and dragged holds the parent view still | hm1225-drw-detail3 | = (0a03936549, b3f5fcca6f) |
| Undo in a drawing | leaves nothing selected | hm1224-drw-sectiondrag s64, -sectline s49, -viewdrag2 s23 | = (db884d280a) |
| Dimension's first edge after the click | stays orange (55 px of the line in both takes; the state reader misses it behind the dimension's glyphs) | hm1224-drw-box s15 | = |

### feel-1227 (arrows seen end-on, right-click menus, a drawing's break line; live2's hm1225 to hm1227 takes, two each unless said) [psui]

| Item | Live | Take | Status |
|---|---|---|---|
| Move face's and Extrude's arrow seen end-on | up to 5.0 degrees not drawn, the hover and the click take what is behind it; from 5.44 drawn, it wins the hover and a click turns the direction | hm1227-moveface-arrow-behind, -endon2 | = (`move_faces_arrow_seen_end_on_takes_nothing`) |
| Section view's arrow seen end-on | not drawn up to 10.0 degrees, drawn and lit from 10.87 (one take); its turning rings as the arrows above; the round base always | hm1227-arrow-endon-section, -section2 | = (`the_section_arrow_and_rings_are_gone_seen_end_on`) |
| Key in a feature row's right-click menu or the camera menu | an arrow closes it and turns the view 15 degrees; Space closes it; Home, End, Enter, Tab do nothing | hm1227-menukeys2, -menukeys-cam | = (`a_right_clicks_menu_and_the_camera_menu_choose_nothing_by_key`) |
| Pointer beside an open right-click menu | no row, part, face or button lights, no tooltip, an arrow for a pointer; the camera menu too (one take) | hm1227-menubehind, -menubehind2 | = (`nothing_lights_behind_an_open_right_click_menu`) |
| …a click there / a right click on another row or part | only closes the menu / opens that one's menu at once | hm1227-menubehind2 (one take) | = (the same test) |
| …the wheel / a middle drag there | nothing, the menu stays, a long list doesn't scroll / closes the menu, the view stays | hm1227-menubehind2, -menubehind-scroll (one take each) | = (the same test; the list's scrolling has no test) |
| Break line in a drawing | either line hovered lights both, each with a round grip in its middle; Delete while only hovered does nothing; a click selects the break, Delete then removes all of it, one undo brings it back unselected | hm1225-drw-breakdrag, hm1226-drw-breakhover | = (`a_break_line_dragged_moves_alone_and_the_view_keeps_its_middle`) |

## Fix queue (biggest feel impact first)
1. ~~Sketch click vs drag 5 px; inferences (parallel, perpendicular, H 7 / V 6, alignment after a rest); arc colour;
   Ctrl+click~~ (psui 11-13).
2. ~~Sketch hover timing: 270–300 ms with no tool vs 30 ms with the Dimension tool is live's rule (hover-time-1118)~~
   (psui 4c5eba9fb: a sketch tool picks on every move, no tool waits for the pause).
3. ~~3D reach, priority, press thresholds~~ (psui 11-13). Left: the held edge against its own vertex (mate connector reach ≈, double-click fixed 11-14).
4. ~~Inference glyph position against the pointer (live ≈ 30, 30)~~: within 2 px (psui 11-14).
5. ~~Dimension tool placement rules~~: two points' H / V / aligned by the box, 48 / 48 of live2's positions (psui 11-14); the angle quadrant and Ø have their own tests.
