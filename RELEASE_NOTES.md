## Part Studios
- Shell no longer fails on parts it built in v0.4.98 ("Could not shell part with selections"), and Shells on ring-like parts regenerate several times faster.
- Fill pattern places the same instances as before again (no "non-manifold geometry" failure on dense patterns).
- A chamfer too wide for its faces gives up faster (one test document 5.2 s → 1.85 s).
- Boundary surfaces with held sides lean along their sides as in Onshape, and say so (Info) where the sides' supports disagree at a corner.
- Offset curve follows faces round a block's corner and keeps a geodesic offset straight on its face.
- An Extrude through an imported STL part opens on Add, as through a STEP part.
- Two rounds meeting at a sharp corner on a shared face are built as in Onshape.

## Selection and menus
- Escape with no tool open keeps your selection; Escape on a feature dialog cancels it.
- An empty click keeps a selected vertex or edge midpoint and clears faces and edges, as in Onshape.
- Context menus match Onshape's rows for faces with edges or vertices, vertices (Hide other/all parts, Section view… with a face selected), sketch regions under a dialog's preview, and Boolean rows (Add appearance to feature… only on Subtract).
- Feature-dialog menus offer Clear selection for the active field.
- Select other lists vertices near the pointer in the right order.
- In a Boolean's preview, a click on a tool's face toggles its own part.
- A consumed Extrude/Revolve/Sweep/Loft row no longer offers Zoom to selection.

## Feature dialogs and undo
- Retyping a field's stored text, or putting a change back before ✓, adds no undo step; a cleared field goes back to its value on Tab.
- A feature row's tooltip turns to the error as soon as its feature fails.
- The Material panel's Variable tab matches Onshape and Escape closes it.
- Edited mates keep their flip icon.
- A new Hole opens with the settings of your last Hole.

## Sketching
- Offset of a circle by a click places the copy 5 mm out on the side you previewed.
- Parallel and midpoint snaps reach as in Onshape; woken points and lines behave as in Onshape when tools turn off and on.
- The Dimension tool lights labels with their line, never picks an edge-on plane as its second pick, and a click on a label selects it.
- Construction, q and redo keys behave as in Onshape.
