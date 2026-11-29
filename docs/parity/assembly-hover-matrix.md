# Assembly hover × state matrix (psui, lead P0 11-28)

Every kind of an assembly × state: our look and pick against live. `=` live recorded and a test of ours matches it; `?` live
recorded, ours not yet checked by a test; `✗` differs; `L` live hasn't captured it (asked in live/REQUESTS.md); `–` doesn't
apply. The Part Studio's kinds: docs/parity/part-studio-hover-matrix.md.

| kind | plain | hover | selected | sel+hover | multi | field picked | field hovered | during a drag |
|---|---|---|---|---|---|---|---|---|
| instance, part | = | = | = | = | = | = | = | = |
| instance, subassembly | L | = | = | = | = | = | = | = |
| face, planar | = | = | = | = | = | = | = | = |
| face, curved / B-spline | = | = | = | = | = | = | L | = |
| edge, line | = | = | = | = | = | = | = | = |
| edge, arc / spline | = | = | = | = | = | = | = | = |
| vertex | = | = | = | = | = | = | = | = |
| mate, list row | = | = | = | = | = | = | = | – |
| mate, glyph | = | = | = | = | = | – | – | = |
| mate connector | = | = | = | = | = | = | = | = |
| origin | = | = | = | = | = | = | = | – |
| fixed instance | = | = | = | = | = | = | = | = |
| hidden instance | = | = | = | – | – | – | – | – |
| suppressed instance | = | = | = | – | – | – | – | – |

Score (11-29 05:1x UTC): 96 =, 0 ?, 0 ✗, 2 L, 14 – of 112 (05:0x: 95 =, 1 ✗; 03:5x: 94 =, 2 ✗; 11-28 22:3x: 92 =, 4 ✗; 21:5x: 83 =, 13 ✗; 20:2x: 61 =, 37 L; live
asm-hover-matrix-1128 scored by the probe hover_matrix_tests live_1128_cells_probe, psui ps134). "multi" is hovered with another entity
selected; "field" is a mate dialog's Mate connectors field (a relation dialog's Mates field for a mate); "selected" for an
instance is its row clicked; a hidden or suppressed instance has only its row. Off the matrix, one ✗ fixed: a B-spline
face's context menu in an assembly offered Section view… and View normal to, live neither (asm-rmb-spline-face s0-1);
now View normal to only on a planar face and Section view… on a planar or cylinder face, as the Part Studio's.

The former `?` cells' tests (assembly_hover_matrix_tests unless named):
- face, planar, field picked: face_picked_in_a_mate_field (after pick 1 the face's centre #bf9f2f, after pick 2 Part 1's
  top amber #e5b826; asm-hover-combined-1126 (2)).
- face, curved / B-spline and edge, arc / spline, hovered: curved_and_spline_entities_hover_alone (batch 7's spline
  face, Fillet 1's cylinder, Fillet 2's B-spline face, the spline's bottom edge, Fillet 2's tangent edge: each its own
  pick, the face's boundary or the edge's band #ffc685).
- mate connector, field hovered: mate_connector_hovered_in_a_mate_field (the connector #ffe79f / #f0f090, its part's
  outline tan; asm-hover-combined-1126 (3)).
- fixed instance, plain and suppressed, plain: assembly_view suppressed_text_tests
  instance_rows_fixed_plain_hidden_and_suppressed_faded (#333 plain, #999 = #333 at 0.5 hidden or suppressed) and
  suppressed_rows_are_italic_and_struck_through (asm-everyday-1125 "Row look").

Closed from live asm-matrix-recheck-1128 (11-29):
- during a drag (s1f): live re-lights the face under the still pointer 0.2 s after the release (2463 px #ffc685, as
  before the press), as FEEL-ASM-DRAG-LIT and ours (a_dragged_part_shows_no_hover_until_released; psui ps161: 723 warm
  px hovered, 0 held, 723 in the first frames after the release).
- glyph selected + hovered (s4c): the square behind the glyph keeps its size, light grey #d8d7c1 selected and light
  warm #e2ce8a hovered too (live's colour between the glyph and the square's edge, not a rim); ours stayed white
  (a_selected_mates_glyph_hovered_warms_its_square).

The last ✗ cells, closed 11-29 (live asm-rehover-pick-1129, its "Retake"):
- fixed instance, field hovered (s7e2): the pick fills only the picked face (top or front) and keeps its yellow when
  re-hovered, fixed or free, with or without mates; only the mate dialog's ~400 px cursor mark changes. recheck-1128
  (3)'s whole-part blue was Part 3's coplanar face taken by the pick. Ours as live (assembly_feel_tests
  a_mate_dialogs_dots_are_white_and_the_first_pick_outlines_its_instance: the re-hovered pick still filled yellow).
- origin, field hovered: closed 05:0x. Live (asm-rehover-pick-1129) lights nothing and preselects nothing (recheck (4)'s
  body tint didn't repeat); ours lit the origin (176 px #f8c008), now nothing (origin_hovered_in_a_mate_field_lights_nothing).
- L left: subassembly plain (not in live's set), curved face field hovered.

## Live sources
- hover-matrix-1121 batch 4 (as/, as2/): one instance, vertex / edge / midpoint / face / mate connector × hovered /
  selected / selected+hovered / hovered with the right face selected; the instance outline #ffc20e hovered, #ffa033
  selected; the move manipulator's centre ring white, blue hovered.
- asm-hover-combined-1126: (1) row-selected instance #f3b648, a face of it hovered #ffc368, another instance hovered
  #f0d090; (2) Fastened picks; (3) a mate connector in a mate dialog; (4) the mate preview; (5) Isolate / Make transparent;
  (6) a hidden instance; (7) an exploded view being edited. asm-triad-hover-1126: the triad's handles at rest and hovered.
- asm-everyday-1125: drag, fix, hide, suppress, row looks. asm/hover-list-1122: list × viewport. asm/drag-feel-1122: drags.
- behaviours "Depth batch 4" / "7" / "7b": 70 ui-parity takes (asm-*: mates, mate connectors, patterns, Insert, spline and
  fillet faces, a STEP block); ps125 on psui's branch 11-28: 38/70, 627/845 states. All hover and selection takes match
  (asm-hover-*, asm-select-spline-face-and-fillet, asm-import-step-select-top-and-blend); the import hovers differ only in
  instance order (live's REST order) and the import toast. The rest is mate solving (asm): a mate's first pick reads moved
  in ours, unmoved in live (step 3, 15 takes; TICKETS ASM-MATE-FIRST-PICK-MOVES); orientation after a Fastened to a spline edge or fillet edge; Insert
  placing a third instance.

## Our tests
- GPU cells (assembly-ui assembly_hover_matrix_tests): the batch 4 `cells!` (vertex, edge, mid, face, mc × hovered,
  selected, selected_hovered, hovered_other_selected), edge_band_over_triad, hovered_centre_ring_over_band,
  entity_selected_instance_outlined, fastened_vertex_hovered, combined_hover_mate_connector_in_a_mate_dialog, curved_and_spline_entities_hover_alone,
  face_picked_in_a_mate_field, mate_connector_hovered_in_a_mate_field.
- GPU feel (assembly_feel_tests): combined_hover_on_a_selected_instance, a_mate_dialogs_dots_are_white_and_the_first_pick_
  outlines_its_instance, a_re_hovered_second_pick_shows_plain, a_dragged_part_shows_no_hover_until_released,
  a_dragged_fixed_part_shows_the_ground_glyph_where_the_drag_started, a_part_inside_a_subassembly_hovers_and_is_taken_alone,
  a_mate_glyph_wins_the_hover_within_its_reach_and_its_click_selects_the_mate, a_hovered_mate_row_lights_both_parts_and_its_
  glyph, a_relation_dialogs_mates_light_their_parts, a_hidden_instances_hovered_row_outlines_it,
  combined_hover_through_faded_and_hidden_instances, show_mates_mode_shows_the_hovered_instances_mates; assembly_ui_tests
  hovering_the_origin_row_lights_the_origin.
- Origin, hidden ghost and picks (22:2x, hover_matrix_tests): origin_hovered_in_the_view_lights_a_disc (s6a, s6e),
  origin_clicked_in_the_view_is_selected (s6c: the disc #ffac12, centre #b2780c; s6d unchanged; an empty click clears),
  origin_picked_in_a_mate_field (s6f: #ffc417), a_hidden_instance_selected_shows_as_a_ghost (s8a: flat #ffdfa5, edges
  #ffc04c), picks_in_a_mate_field_look_as_live (s3a: the edge #ffc20e, the edge lit even when the pick snaps to its end;
  s3b: the corner #fbc116; s3c: Mate connector 1 #efc77d); assembly_ui_tests clicking_the_origin_row_selects_the_origin
  (the selection "Origin", a FEATURE; Shift takes it out).
- Crops dump with NOSHAPE_HOVER_MATRIX_DUMP=<dir> (`as-<name>.ppm`).
