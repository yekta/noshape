## Part Studios
- Section view matches Onshape's current layout: Standard and Intersection tabs, and an Exclude/Include selection type. Intersection shows only the cut, a second face of the same feature adds a second plane, and dragging the section arrow no longer takes the keyboard away from Section planes.
- Shell keeps the right walls in more cases: a disc with a boss and a block, a hole's wall that came out in two pieces, and a rim that was rebuilt slightly off.
- A chamfer carried round a fillet smaller than it fails with "Distance of chamfer on face too large.", as in Onshape. A chamfer too wide for a face marks only the edges that can't hold it.
- A feature pattern whose copy just touches the edge of the face it lands on fails until you use Reapply, as in Onshape.
- Intersect ignores Targets left over from a Subtract, and an edge made by a union is named after that Boolean.
- Measure, Mass properties and interference checks report exact volumes.
- A full round that can't be built marks all three of its fields red. A new Sweep with nothing picked shows both required fields red.

## Editing and undo
- Ctrl+Z inside a dialog undoes the dialog's last edit even when a button has the keyboard.
- Boolean's Keep tools stays as you left it after Escape and between sessions.
- In the feature list, the tooltip after a drag-and-drop stays on the row you dropped after, a suppressed sketch's row menu no longer offers Edit Sketch or Show dimensions, and Delete part keeps a renamed part's owner.
- Picking the same Hole type again is no longer an edit. The Export as DXF/DWG dialog opens focused, with its fields named by their labels.

## Sketching
- Offset of a spline or ellipse keeps its offset constraint and an editable distance, and the distance label stays where the preview showed it.
- A circle's radius click no longer snaps onto its own centre, so the circle is drawn.
- Ctrl+V pastes a copied sketch at the pointer.
- A centre-point arc ended on the Origin lands where its circle crosses the Origin's level.
- In a view normal to the sketch, a second line drawn square to a held line gets Perpendicular too.
- Dragging a point held on an axis moves it along that axis to the pointer, and dragging an elliptical arc's rim grows it about its centre.
- Model edges and their midpoints are easier to snap to in slanted views.

## Assemblies
- Hovering a mate preview lights the other faces as Onshape does.
