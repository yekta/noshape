# Part Studio hover × state matrix (psui, lead P0 11-28)

Every 3D entity kind of a Part Studio × state: our colour, width and pick against live. `=` live recorded and a test of
ours matches it; `?` live recorded, ours not yet checked by a test; `✗` differs; `L` live hasn't captured it (asked in
live/REQUESTS.md); `–` doesn't apply. The sketch kinds are skasm's: docs/parity/sketch-hover-matrix.md.

| kind | plain | hover | selected | sel+hover | multi | field picked | field hovered | hidden/transparent | rolled back |
|---|---|---|---|---|---|---|---|---|---|
| face, planar | = | = | = | = | = | = | = | = | = |
| face, curved | = | = | = | = | = | = | = | = | = |
| face, B-spline | = | = | = | = | = | = | = | = | = |
| edge, line | = | = | = | = | = | = | = | = | = |
| edge, arc/circle | = | = | = | = | = | = | = | = | = |
| edge, spline | = | = | = | = | = | = | = | = | = |
| edge, silhouette | = | = | = | = | = | = | = | = | = |
| vertex | = | = | = | = | = | ✗ | = | = | = |
| part | = | = | = | = | = | = | = | = | = |
| plane | = | = | = | = | = | = | = | = | = |
| origin | = | = | = | = | = | ✗ | = | – | = |
| mate connector | = | = | = | = | = | = | = | – | = |
| sketch region | = | = | = | = | = | ✗ | = | – | = |

Score (11-29 07:5x UTC): 111 =, 0 ?, 3 ✗, 0 L of 114 (03:3x: 103 =, 8 L; 11-28 17:37: 1 ?, 2 ✗). "multi" is hovered with another entity selected (live's
`-hovered-other-selected`). Fixed on 11-28: with anything selected, a hovered cylinder's hidden bottom-circle half showed
through the part (live shows only selected edges through the part); hover over a part made transparent (Make
transparent…, Select transparent geometry unticked) lit it (live: hover passes through it, 0 px). The ✗s: a vertex
or the origin picked in Plane's field draws red while the Plane errors, live amber (core's faulty-parameter blame,
TICKETS PLANE-PICKED-VERTEX-RED; the origin on a free-origin studio, psui ps160: hovered #ffc685 and selected #ffa90a as
live's #f7c082 / #f7a40c, picked red #bd3039); a region picked in Extrude's field, seen from Bottom on Part 1's bottom, takes our warm
selected tint (crop mean #91acbd → #a5a791) where live darkens it to a flat grey (#93aec0 → #758289; TICKETS
PS-REGION-FIELD-PICKED-TINT; live region-tint-1129: our Extrude preview's own shading differs by view). The last 8 L
closed from live hover-matrix-1129 (psui ps175, hover_matrix_tests): the spline edge and silhouette of a transparent part
light and select only with Select transparent geometry ticked (transparent_*); rolled back, the silhouette, origin,
connector and plane look as at the end of the list (rolled_*), and a region doesn't preselect though a click selects it
(rolled_region_hovered_lights_nothing_and_its_click_selects; ours lit it); the Top plane in Plane's field hovers as
outside a dialog and, picked, fills #f0e3c6 (field_plane_*; ours was #f7e8ca: PLANE_PICKED_FILL refitted).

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
  field_connector_*, `rolled_alike!`, rolled_spline_face_and_edge, part_row_hovered_other_selected, transparent_hover_passes_through, transparent_selectable_hover_lights,
  part_selected_hovered.
- 12-27: `b3_connector_hovered_shows_its_owners_hidden_edges`: a hovered or picked mate connector lights all edges of its
  owner part in yellow-green, the hidden ones too (live hm1227-rowmenu-ps t1/t2, shot mc-hover).
- Crops dump with NOSHAPE_HOVER_MATRIX_DUMP=<dir> (`cell-<name>.ppm`, a round_alike pair's comparison `-like`).
