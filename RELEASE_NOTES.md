## Part Studios
- Shell could crash the app on parts with a moved body and curved faces. Fixed.
- Shell hollows a cup with a bent hose, which used to fail.
- A sleeve exactly one wall thick can be shelled, as in Onshape.
- Fillets on picked faces follow their tangent edges, as in Onshape. Fillets round a groove or tab that failed now build.
- With tangent propagation off, a fillet round a flat side with rounded corners ends as Onshape's does.
- With Allow edge overflow off, a fillet on the straight edge of a half disc no longer fails.
- A knurl whose cuts failed at some sizes builds again.
- A cut that came out wrong is caught and tried again instead of leaving a broken part.
- Boundary surfaces held to their neighbours, and lofts to a point held in curvature, have Onshape's shape.
- Clicking the view cube's face you already look at stays there; the frame round it turns to the opposite face.
- Tab and Space in a dialog go on from the greyed value you just pressed, as in Onshape.
- Edit curve picks and adds control points as Onshape does.

## Sketches, closer to Onshape
- Dimension, Coincident and Midpoint take the middle of a part's straight and round edges.
- Two concentric circles dimension the gap between them, whichever you pick first.
- Dragging geometry that can't move draws a selection box instead.
- A small selection box takes the line it starts on, and a window box leaves out edges that reach outside it.
- Dragged ends, corners and level lines keep the rest of the sketch in place in more cases.
- A line starts, wakes and snaps beside circles, corners and part edges as Onshape's does in more cases.
- Geometry under another dimension's value can be hovered and picked.
- Of two lines a distance apart, the end farthest from the one you drag stays where it is.
- Fix says why when a plane or a model edge is picked besides the sketch geometry.
- A line's end dropped just outside a circle lands on it.

## Faster
- Checking a cut, which slowed some fillets and drafts, takes a fraction of the time.
- Fillets over a boss on a curved wall.
- Reading the area of a part with thousands of faces.
- Reopening a studio with many pattern copies.

## Assemblies
- A fastener inserted on a selected hole leaves nothing selected.
- Mate connectors on a cylinder's side take the middle of the axis first, then the nearest of its middle and ends.
