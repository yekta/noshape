# Assembly hover × state matrix (psui, lead P0 11-28)

Every kind of an assembly × state: our look and pick against live. `=` live recorded and a test of ours matches it; `?` live
recorded, ours not yet checked by a test; `✗` differs; `L` live hasn't captured it (asked in live/REQUESTS.md); `–` doesn't
apply. The Part Studio's kinds: docs/parity/part-studio-hover-matrix.md.

| kind | plain | hover | selected | sel+hover | multi | field picked | field hovered | during a drag |
|---|---|---|---|---|---|---|---|---|
| instance, part | = | = | = | = | = | = | = | = |
| instance, subassembly | L | = | L | L | L | L | L | L |
| face, planar | = | = | = | = | = | ? | = | = |
| face, curved / B-spline | = | ? | = | L | = | = | L | = |
| edge, line | = | = | = | = | = | L | = | = |
| edge, arc / spline | = | ? | L | L | L | = | L | = |
| vertex | = | = | = | = | = | L | = | = |
| mate, list row | = | = | L | L | L | = | L | – |
| mate, glyph | = | = | = | L | L | – | – | = |
| mate connector | = | = | = | = | = | L | ? | L |
| origin | L | = | L | L | L | L | L | – |
| fixed instance | ? | L | L | L | L | L | L | = |
| hidden instance | = | = | L | – | – | – | – | – |
| suppressed instance | ? | = | L | – | – | – | – | – |

Score (11-28 19:1x UTC): 55 =, 6 ?, 0 ✗, 37 L, 14 – of 112. "multi" is hovered with another entity selected; "field" is a
mate dialog's Mate connectors field (a relation dialog's Mates field for a mate); "selected" for an instance is its row
clicked; a hidden or suppressed instance has only its row. Off the matrix, one ✗: a B-spline face's context menu in an
assembly offers Section view… and View normal to, live neither (asm-rmb-spline-face s0-1).

The `?` cells (live recorded, a GPU cell test to write):
- face, planar, field picked: after pick 1 the face's centre #bf9f2f (the connector at 20 %), after pick 2 Part 1's top
  amber #e5b826 (asm-hover-combined-1126 (2)); ours checks the pick's state (SELECTED | PICKED), not its colours.
- face, curved / B-spline and edge, arc / spline, hovered: each face and edge preselects alone (batch 7: spline face,
  spline fillet face, cylinder, spline edge, tangent edge; 7b: blend face, R4 fillet, tangent edge). The takes match but
  record no preselection; ours has no test of the distinct hovers.
- mate connector, field hovered: the connector lights (white → #f0f090) and its part's outline lights (#d0b070 / #f0d090)
  (asm-hover-combined-1126 (3)); ours tests the glyph lit and no inference, not the outline.
- fixed instance, plain: the row text unchanged (rgb(51,51,51), opacity 1); suppressed, plain: line-through, italic,
  opacity 0.5 (asm-everyday-1125 "Row look"); ours untested.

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
  entity_selected_instance_outlined, fastened_vertex_hovered, combined_hover_mate_connector_in_a_mate_dialog.
- GPU feel (assembly_feel_tests): combined_hover_on_a_selected_instance, a_mate_dialogs_dots_are_white_and_the_first_pick_
  outlines_its_instance, a_re_hovered_second_pick_shows_plain, a_dragged_part_shows_no_hover_until_released,
  a_dragged_fixed_part_shows_the_ground_glyph_where_the_drag_started, a_part_inside_a_subassembly_hovers_and_is_taken_alone,
  a_mate_glyph_wins_the_hover_within_its_reach_and_its_click_selects_the_mate, a_hovered_mate_row_lights_both_parts_and_its_
  glyph, a_relation_dialogs_mates_light_their_parts, a_hidden_instances_hovered_row_outlines_it,
  combined_hover_through_faded_and_hidden_instances, show_mates_mode_shows_the_hovered_instances_mates; assembly_ui_tests
  hovering_the_origin_row_lights_the_origin.
- Crops dump with NOSHAPE_HOVER_MATRIX_DUMP=<dir> (`as-<name>.ppm`).
