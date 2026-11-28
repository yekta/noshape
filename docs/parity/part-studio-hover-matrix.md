# Part Studio hover × state matrix (psui, lead P0 11-28)

Every 3D entity kind of a Part Studio × state: our colour, width and pick against live. `=` live recorded and a test of
ours matches it; `?` live recorded, ours not yet checked by a test; `✗` differs; `L` live hasn't captured it (asked in
live/REQUESTS.md); `–` doesn't apply. The sketch kinds are skasm's: docs/parity/sketch-hover-matrix.md.

| kind | plain | hover | selected | sel+hover | multi | field picked | field hovered | hidden/transparent | rolled back |
|---|---|---|---|---|---|---|---|---|---|
| face, planar | = | = | = | = | = | = | = | = | = |
| face, curved | = | = | = | = | = | = | = | = | = |
| face, B-spline | = | = | = | = | = | = | = | = | ? |
| edge, line | = | = | = | = | = | = | = | = | = |
| edge, arc/circle | = | = | = | = | = | = | = | = | = |
| edge, spline | = | = | = | = | = | = | = | L | ? |
| edge, silhouette | = | = | = | = | = | = | = | L | L |
| vertex | = | = | = | = | = | ✗ | = | = | = |
| part | = | = | = | = | ? | = | = | = | = |
| plane | = | = | = | = | = | = | L | = | L |
| origin | = | = | = | = | = | ? | = | – | L |
| mate connector | = | = | = | = | = | = | = | – | L |
| sketch region | = | = | = | = | = | ? | = | – | L |

Score (11-28 16:10 UTC): 100 =, 5 ?, 1 ✗, 8 L of 114. "multi" is hovered with another entity selected (live's
`-hovered-other-selected`). Fixed on 11-28: with anything selected, a hovered cylinder's hidden bottom-circle half showed
through the part (live shows only selected edges through the part); hover over a part made transparent (Make
transparent…, Select transparent geometry unticked) lit it (live: hover passes through it, 0 px). The ✗: a vertex
picked in Plane's field draws red while the Plane errors, live amber (core's faulty-parameter blame, TICKETS
PLANE-PICKED-VERTEX-RED). `?`: live recorded, ours untested: a rolled-back B-spline face / spline edge (live: the sharp
top edge at its midpoint only; rolled back nothing dims), a part hovered from its Parts row with another part selected
(live part-sel-hover-1128: it lights ~1300 px #ffc685, the selected part's tint stays), a region picked in Extrude's
field from Bottom (live: crop mean #768289), the origin picked in Plane's field (live #f7a40c; our studios put a
block corner on the origin, which takes the click, where live's start has it filleted). `L` left: hidden/transparent spline edge and silhouette, rolled-back
silhouette, plane, origin, connector, region; a plane in a field.

## Live sources
- live/psui/hover-matrix-1121/index.md batches 1, 3 and 5 (ps/*: face, edge, vertex, part, plane, origin, mate connector,
  region × none / hovered / selected / selected+hovered / hovered with another selected; fields): hovered faces and
  edges light their 2 px boundary / 5 px band #ffc685, selected #ffa90a with the face's amber fill; selected + hovered
  draws as selected; hovered with another selected draws as hovered; a plane's interior #edf2f6 at rest and hovered,
  #fdd385..#facf7d selected; origin and mate connector at rest unlit.
- behaviours "perf silhouettes": a cylinder's silhouette at rest is a 1 px #343434 line over two pixels.
- live/psui/sel-see-through-1122: a selected edge or a selected face's boundary shows through the part.
- live/psui/hover-matrix-recheck-1123; interaction-feel.md (reach, priority, band middles).
- live/psui/hover-matrix-1128/index.md (+ takes/ana14.txt): B-spline face, cylinder, pin, off-mid spline edge and arc,
  silhouette, vertex, plane, origin × hovered / selected / sel+hovered / other selected; Fillet's and Plane's fields;
  Make transparent… unticked and ticked; rolled back and editing Fillet 1. part-sel-hover-1128: a selected part hovered
  changes nothing.

## Our tests
- GPU cells (part-studio-ui hover_matrix_tests): the crop matrix `part_studio_hover_matrix_crops`, the `cells!`
  (part_rest, edge_line_rest, vertex_rest, face_curved_rest, face_spline_{rest,hovered,selected},
  edge_{arc,spline}_{rest,hovered,selected,selected_hovered,hovered_other_selected}, silhouette_{rest,hovered,selected,
  selected_hovered}, plane_{rest,hovered,hovered_other_selected,selected_hovered}), the `round_alike!` pairs
  (face_{curved,spline}_{selected_hovered,hovered_other_selected}), b3_origin_rest, b3_connector_rest, part_field_hovered,
  region_field_hovered, a_hidden_selected_faces_outline_shows_through_the_part, the combined_hover_* tests; 11-28:
  silhouette_hovered_other_selected, `field_hovered!` / `field_picked!` (Fillet's and Plane's fields), field_origin_*,
  field_connector_*, `rolled_alike!`, transparent_hover_passes_through, transparent_selectable_hover_lights,
  part_selected_hovered.
- Crops dump with NOSHAPE_HOVER_MATRIX_DUMP=<dir> (`cell-<name>.ppm`, a round_alike pair's comparison `-like`).
