## Faster
- A fillet whose rolling balls mostly fold back is built without skipping them (one document's Fillet 3.1 s back to 1.1 s).
- Some Shells regenerate faster: a pocket's slabs that are apart are cut in one Boolean (one Shell 1.33 s -> 0.89 s on a Mac).

## Fixed
- A Fillet mixing smooth and sharp edges keeps the smooth ones, as before, and tests smoothness along the whole edge; a pick of smooth edges alone fails "Could not fillet smooth edges." as in Onshape (user dock: Halka Round and USB Pencere R build again).
- A pick on a wall piece split by a rib is found again after an earlier cut split the wall too.
- knifehandle's handle Fillet builds directly round its handle.
- Fillet corners where three convex rounds meet among curved faces get their corner ball.
- A held Boundary surface regenerates at its earlier speed again, with the same result.

## Closer to Onshape
- Sketch Dimension tool: lights and picks a line or a circle's rim 6 px above and 5 px below, as Onshape; a short dimension keeps its line and arrows under its text; a point-to-line dimension can be placed across the line; an arc and its own end give Onshape's warning; a new circle diameter leaves a circle drawn on its centre at its size.
- Sketch snapping: walks onto a midpoint near the Origin's axis take the Origin's alignment as Onshape does; a Line started straight off a line is Perpendicular up to 44 px off; a Line start near two lines' crossing goes on both; another sketch's circle snaps onto the circle itself; a point dropped by an arc's midpoint takes Midpoint; a lone point dropped on another stays its own, coincident; Pierce onto an Intersection curve says "Could not add constraint.".
- Sketch selection and glyphs: a point's glyph row stays put while the pointer moves; a circle's glyph row sits left of it at Onshape's spacing; with Show constraints off a hovered circle's row sits 40 px off the pointer; a selected line's tiles show only while hovered; a text box shows no glyphs at its corners; a right-click on lit text counts the stroke under the pointer ("Delete 2 sketch entities").
- Sketch editing: dragging a line's end carries a selected lone line by the whole drag; a spline's handle arm pressed beside its spline drags the arm; Trim keeps an Intersection line's cut end as a point; a tool key, a constraint or Trim drops a selected region (q and Escape keep it); a second click on a circular pattern's seed lets the pattern go.
- View: N in a sketch centres on the sketch's outline, as Onshape.
- Part Studio: Sweep opened on a preselection fills only its profiles; multi-selection context menus match Onshape's; a refused corner in an edge field lights the edge nearest the eye; an empty Part Studio reference field acts as a button.
