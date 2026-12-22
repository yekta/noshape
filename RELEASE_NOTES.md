## Faster
- Delete face on a tab or notch between two flat faces: 142 ms → 44 ms on an impeller.
- Fillets on parts with free-form faces: 143 ms → 82 ms on a hunting knife's last fillet.

## Fixed
- A crash inside the geometry library while cutting or joining parts no longer ends the operation: Noshape goes on with its other method.
- Feature mirror of a notch on a part's underside, with Reapply features off, cuts the far side too.
- A Boolean whose part came from a deleted feature says a selection is missing, as Onshape does.
- An offset plane of a default plane is the same size as the default planes.

## Closer to Onshape
- Sketch snapping: a lit point keeps the snap while the pointer is still on it, also over the Origin and with a line close by; the Point tool lines up with every point it has placed; a line started on the Origin becomes Horizontal, not Perpendicular, across a vertical line through it.
- Sketch fillet: the value box opens where Onshape's does at each corner, radius and zoom; changing the radius moves the line coming into the corner and keeps the one going out.
- Selecting a part highlights every feature that changed it, and a face every feature that shaped it.
- A plane seen edge-on can be clicked on its line, even over another plane.
- In a sketch, a press that moves within its first moment no longer drags anything, and dropped geometry lights up only once the pointer moves.
- Variables: hovering a variable's value shows its text in a tooltip, and selecting a sketch dimension that uses a variable lights the sketch.
- Feature list tooltips name a feature's sketches in Onshape's order and hide when you press the row.
