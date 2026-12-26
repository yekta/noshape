# Sketch hover × state matrix (skasm, lead P0 11-28)

Every sketch entity kind × state: our colour, width, glyph and pick priority against live. `=` live recorded and a test
of ours matches it; `?` live recorded, ours not yet checked by a test; `✗` differs; `L` live hasn't captured it (asked in
live/REQUESTS.md).

| kind | plain | hover | selected | sel+hover | multi-selected | under/fully defined | over-defined | face vs plane |
|---|---|---|---|---|---|---|---|---|
| line | = | = | = | = | = | = | = | = |
| arc | = | = | = | = | = | = | = | = |
| circle | = | = | = | = | = | = | = | = |
| spline | = | = | = | = | = | = | = | = |
| point | = | = | = | = | = | = | = | = |
| used curve | = | = | = | = | = | = | = | = |
| construction | = | = | = | = | = | = | = | = |
| text | = | = | = | = | = | = | = | = |
| dimension | = | = | = | = | = | = | = | = |
| constraint glyph | = | = | = | = | = | = | = | = |
| region | = | = | = | = | = | = | = | = |

Score (11-29 09:25 UTC): 88 =, 0 ?, 0 ✗, 0 L of 88 (11-28 19:xx: 86 =, 2 ?). "multi-selected" is hovered with another entity
selected (live's `-hovered-other-selected`; batch 12: two selected, one hovered). The last two cells: text over-defined
(`sk_text_over_defined`: its glyph outlines take the box's Over state in regen, #cd0000 against live's #cc0c0c) and a
dimension in a sketch on a face (`sk_a_dimension_on_a_face_is_gold_as_on_a_plane`).

## Live sources
- live/psui/hover-matrix-1121/index.md batch 2 (sk/*: point, line, line midpoint, arc, region × none / hovered / selected /
  selected+hovered / hovered with another selected; sketch on a plane): band 5 px #ffc685 (selected #ffa90a) with the
  blue line through its middle (#c79a96 / #c78436), no midpoint marker in sketch edit; point 11 px disc #fec788
  (selected #feab11, centre #ffd8ac / #ffc558); region: only its centre dot lights (#ffc686 / #ffa90a), fill unchanged.
- behaviours "sketch snapping and hover" (11-12): under-defined blue rgb(0,0,208), fully defined black, per entity.
- behaviours 168 / 17112: construction dash-dot in the same colour. Glyph hover (icons2 10-22): the glyph's background
  #fcda7f, its entities #ffc685 (secondary #f2ff80). Used geometry in the constrained colour (sketch/202).
- live/REQUESTS.md "skasm 11-28 09:2x" answer, batch 12 (tests/ui-parity/sketch-hover-*.json, b12/ana12.py): circle,
  spline, text, construction band as a line; spline plain #0404d1 (Fixed black); text strokes recoloured, no band (#fcc484
  / #fca808); used curve black, its band edge lighter (#ffd8ac / #ffc559); construction stays black fully and over-defined;
  dimension Shift+click replaces the selection, over-constraining red on a #d46c74 box; glyph no border, hovered with
  another selected = hover; region outline only, no fill change; face = plane, the face doesn't light under a hover.
- interaction-feel.md "Sketch" rows (psui): reach, priority, band middles, midpoint.

## Our tests
- GPU cells (part-studio-ui hover_matrix_tests): sk_point_{hovered,selected,selected_hovered},
  sk_line_{hovered,selected,selected_hovered,hovered_other_selected}, sk_linemid_*, sk_arc_{hovered,selected},
  sk_a_construction_lines_dashes_take_the_hover_and_selected_bands, sk_a_dimension_line_is_lives_gold_hovered_and_selected,
  sk_centres_and_regions_light_alike_whatever_else_is_selected.
- 11-28 cells (live sk/*, measured by script): sk_{point,line,arc,region}_none, sk_point_hovered_other_selected,
  sk_arc_{selected_hovered,hovered_other_selected}, sk_circle_{hovered,selected} (hovered: live b5 Dimension tool),
  sk_region_{hovered,selected,selected_hovered,hovered_other_selected}; dimension: sk_a_dimension_line_is_lives_gold_hovered_and_selected
  (rest / hovered / selected / both).
- Colours: scene `sketch_lines_take_lives_colours_and_widths` (under #0000d0, full #000, over #cd0000 (live behaviours
  "conflicting rectangle draws red"), used = constrained, construction keeps the colour); every kind's curve and point
  goes through `sketch_color` (used points too, since 11-28).
- Batch 12 cells (hover_matrix_tests `b12_*`, documents built through ops): sk_spline_{none,hovered,selected,
  selected_hovered,multi,on_a_face}, sk_text_{none,hovered,selected,selected_hovered,multi,on_a_face},
  sk_construction_{selected_hovered,multi,on_a_face,over_defined}, sk_used_{hovered,selected,selected_hovered,multi,
  over_defined} (in a sketch on the block's top face: also the used face cell), sk_circle_selected_hovered,
  sk_{line,arc,point,circle,region}_on_a_face (the face unchanged round the hover), sk_region_{defined,over_defined}.
  Dimension multi: scene `a_second_dimension_clicked_replaces_the_first`; dimension over: ps-ui
  `an_over_constraining_dimension_is_red_on_lives_box`; dimension defined: the dimensioned line's colours (#0707d1 /
  #171718) through `sketch_color`. Text defined: live has only the under-defined text (sk_text_none).
- Glyph: `a_constraint_glyphs_box_takes_lives_colour_in_each_state` (live bundle tokens, live-exploration §1.9: white,
  #fcda7f, #fab601, conflict #d66e74 / #aa252d / #bd3039 with white icons, external blues).
- After ✓: `model_picks_stay_selected_after_closing_the_sketch` (what is picked of the model in the open sketch, an edge,
  a plane or the Origin, stays selected, alone and beside the sketch's own line: live
  ev1213-face-sketch-no-tool-select-model-edge-hover-it-and-another s20; after Transform nothing stays:
  sk39-transform-free-rect s41).

## Next
1. Live's used band middle reads #ecba80 / #ec9f11 (the state colour at ~92 % over the black curve); ours keeps a
   selected curve's 78 % middle (within the cells' tolerance).
