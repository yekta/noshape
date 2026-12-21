## Faster
- Split on surface-workshop parts: 188 ms → 114 ms (the same faces, edges and parts).

## Fixed
- Shell builds walls whose offsets touch exactly (a hole's offset touching both inner walls at the default 2.5 mm used to fail with "Could not shell part with selections."), keeping the corner beyond the touch lines solid.
- Shell opens two removed faces that share an edge (a box opened on its top and front, or three faces at a corner), and a removed rim of a thin-walled box.
- Shell beside a 45° opening keeps the bars under the top past the opening.
- Loft along a path between single-edge profiles, and a fillet where a rim crosses a tangent seam, now build as in Onshape. Studios saved earlier keep their old result.
- Imported B-spline faces within 10 µm of a plane, cylinder, cone, sphere or torus become that surface, as in Onshape.
- A FeatureScript query for vertices at a point finds only a vertex at that point.

## Closer to Onshape
- Snapping in sketches: a model corner beats a nearer line end the pointer jumped beside; a corner's snap reach is measured from the pointer's pixel centre; a Line's first click wakes the point it lands on.
- A sketch point's constraint row shows only after a short rest, so a pointer on its way to a line doesn't run into it.
- Sketch fillet: the open value box never swallows a click, the tool lights a line as Select does, and a click with nothing lit fillets nothing.
- Fillet dialog: a click on a corner takes the edge the hover lit, the Origin included.
- F and the view keys frame the same box with a feature dialog open.
- A dialog's selection field keeps keyboard input (Shift+7 after picking no longer turns the view); a sketch shown by hand stays shown when a new feature uses it.
- Sketch tools look as in Onshape: Transform's handles light blue and dark blue, its arrows have outlined shafts; Trim's and Extend's hovered pieces; lit lines are crisp; tool values, Use and list menus.
