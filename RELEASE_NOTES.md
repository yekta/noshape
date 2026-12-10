## Agent API (CLI and MCP)
- `sketch_fillet`, `sketch_text` and `part_set_appearance` are tools of their own; they no longer need `ops_call`.
- Sketch replies list only the regions an edit changed, not the whole sketch (no more ~50 KB replies after text).
- `sketch_dimension` takes a list of dimensions in one call, as one undo step.
- Parameter names match the docs; a wrong name says which one is expected.
- Text added to a sketch no longer adds constraints the sketch can't solve.
- Fix takes a whole sketch or a line with its ends in one call.
- `render_image` takes a plane for "view normal to"; the face Split's error says which id it needs.
- `render_image` and `view_camera` take a free camera (`view_direction` and `up`), so any view, such as isometric from below, is possible.
- A radius dimension on a sketch fillet's arc is refused with Onshape's message (the fillet carries its own radius).

## Part Studios
- Fillet 3 on the impeller model regenerates faster (about 1.4 s to about 0.9 s on a Mac).
- A face's whole rim rounded or chamfered past its sides now runs on, the blends meeting in ridges, as in Onshape.
- Up to next refuses a profile that meets no part ahead, as Onshape does.
- A Remove that misses says "do not intersect", as Onshape.
- Shell fills corners where concave edges meet a cylinder; Hollow shells of cylinders merge their wall pieces.
- A block added to a mirrored part unifies again.
- A loft between two coaxial circles guided by straight lines is a true cone, as in Onshape.
- Thin loft without Trim ends continues its walls past the creases, as in Onshape.
- Revolve's edges run in Onshape's directions, so a Bridging curve built on them matches.
- Fit spline and Edit curve place their control points as Onshape does.
- A thickened sheet shows no extra edge where the sheet's seam was.
- A chamfer that leaves only a disc of a boss's end runs its cone all the way round.
- A Union of parts left apart says so, and how to join them.

## Sketching
- A click no longer picks a point of a hidden sketch.
- A centre point arc ended level or plumb with the Origin gets Horizontal / Vertical, as in Onshape.
- Spline handles: a tip dropped on the spline's start solves; adding or deleting a through point keeps the end derivatives.
- Mirror mirrors a circle centred on its line.
- Symmetric works in any pick order.
- Tangent snaps to a circle's rim only near the touch point, as in Onshape.
- With Show constraints on, constraint glyphs are placed and stacked as in Onshape.
- A click inside the face a sketch is on picks that face.

## Dialogs, Variables and Assemblies
- Pressing a dialog's title or preview slider leaves no field focused, as in Onshape.
- The Variable table edits, types and shortcut keys behave as Onshape's; a variable's angle reads in degrees in the # list.
- Draft's angle arc is grabbed at its head only.
- A clicked mate row shows its flyout again; the assembly Measure panel lists distances in Onshape's order.
- A part dragged with a mate dialog open keeps the dialog's field; Esc puts it back.

## Updates
- The in-app update check no longer fails when GitHub's API rate limit is hit.
