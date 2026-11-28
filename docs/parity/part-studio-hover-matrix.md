# Part Studio hover × state matrix (psui, lead P0 11-28)

Every 3D entity kind of a Part Studio × state: our colour, width and pick against live. `=` live recorded and a test of
ours matches it; `?` live recorded, ours not yet checked by a test; `✗` differs; `L` live hasn't captured it (asked in
live/REQUESTS.md); `–` doesn't apply. The sketch kinds are skasm's: docs/parity/sketch-hover-matrix.md.

| kind | plain | hover | selected | sel+hover | multi | field picked | field hovered | hidden/transparent | rolled back |
|---|---|---|---|---|---|---|---|---|---|
| face, planar | = | = | = | = | = | L | = | = | L |
| face, curved | = | = | = | = | = | L | L | L | L |
| face, B-spline | = | = | = | = | = | L | L | L | L |
| edge, line | = | = | = | = | = | = | = | L | L |
| edge, arc/circle | = | = | = | = | = | L | L | L | L |
| edge, spline | = | = | = | = | = | L | L | L | L |
| edge, silhouette | = | = | = | = | L | L | L | L | L |
| vertex | = | = | = | = | = | L | = | L | L |
| part | = | = | = | L | L | = | = | = | L |
| plane | = | = | = | = | = | = | L | = | L |
| origin | = | = | = | = | = | L | L | – | L |
| mate connector | = | = | = | = | = | L | L | – | L |
| sketch region | = | = | = | = | = | L | = | – | L |

Score (11-28 14:xx UTC): 73 =, 0 ?, 0 ✗, 41 L of 114. "multi" is hovered with another entity selected (live's
`-hovered-other-selected`). One ✗ found and fixed on 11-28: with anything selected, a hovered cylinder's hidden
bottom-circle half showed through the part (the selected-edge see-through pass let hovered lines through; live shows only
selected edges through the part, a hovered closed edge's own hidden half aside). The part's sel+hover cell was never
captured (REQUESTS "psui 11-28 14:0x"); the other L cells are asked in REQUESTS "psui 11-28 13:1x".

## Live sources
- live/psui/hover-matrix-1121/index.md batches 1, 3 and 5 (ps/*: face, edge, vertex, part, plane, origin, mate connector,
  region × none / hovered / selected / selected+hovered / hovered with another selected; fields): hovered faces and
  edges light their 2 px boundary / 5 px band #ffc685, selected #ffa90a with the face's amber fill; selected + hovered
  draws as selected; hovered with another selected draws as hovered; a plane's interior #edf2f6 at rest and hovered,
  #fdd385..#facf7d selected; origin and mate connector at rest unlit.
- behaviours "perf silhouettes": a cylinder's silhouette at rest is a 1 px #343434 line over two pixels.
- live/psui/sel-see-through-1122: a selected edge or a selected face's boundary shows through the part.
- live/psui/hover-matrix-recheck-1123; interaction-feel.md (reach, priority, band middles).

## Our tests
- GPU cells (part-studio-ui hover_matrix_tests): the crop matrix `part_studio_hover_matrix_crops`, the `cells!`
  (part_rest, edge_line_rest, vertex_rest, face_curved_rest, face_spline_{rest,hovered,selected},
  edge_{arc,spline}_{rest,hovered,selected,selected_hovered,hovered_other_selected}, silhouette_{rest,hovered,selected,
  selected_hovered}, plane_{rest,hovered,hovered_other_selected,selected_hovered}), the `round_alike!` pairs
  (face_{curved,spline}_{selected_hovered,hovered_other_selected}), b3_origin_rest, b3_connector_rest, part_field_hovered,
  region_field_hovered, a_hidden_selected_faces_outline_shows_through_the_part, and the combined_hover_* tests.
- Crops dump with NOSHAPE_HOVER_MATRIX_DUMP=<dir> (`cell-<name>.ppm`, a round_alike pair's comparison `-like`).
