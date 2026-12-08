**Part Studios**
- Surface Lofts through several profiles, along guides to a point and with Match tangent give Onshape's faces; an open guided loft builds four times faster (Enclose 1: 4.4 s to 1.1 s).
- Offset curve, Move face, Move boundary and Trim curve's extend give Onshape's geometry on curved faces; construction points are no longer listed as parts.
- An Extrude Remove with a merge scope cuts the part it is sketched on; a Subtract with its tool among its targets fails as Onshape does; a Hole over gapped plates reaches as in Onshape.
- More Booleans, splits and fillets are built by Noshape's own Boolean (knifehandle Fillet 3: 474 ms to 64 ms); a fillet the kernel can't build falls back instead of failing.
- Error messages, missing references and Esc on a failing value behave as in Onshape; a stale pick in a hidden field no longer reports a missing selection, and a failed Up to extrude no longer outlines its profile face.
- Thicken of a sphere merges into its part; offset curves round a loop keep to one side; Fill warns where tangency breaks at a corner.

**Sketching**
- A sketch on a face follows the face when its edges change upstream, and so do extrudes of its regions.
- Text flips mirror in place; an offset of a model face is fully defined; a second radius on a sketch fillet's arc is refused, as in Onshape.
- A slot's typed width stays as typed; Offset keeps an expression as typed; Transform, split points and inference act as in Onshape.
- Paste with the pointer over the feature list lands under the pointer.

**Selecting and view**
- Measure keeps its selection, reads Onshape's max-distance pair, and a straight up-drag is a box; an empty box selects nothing.
- The Sketch plane field picks planes and faces as in Onshape; Trim keeps its starting selection; toolbar tooltips and sketch glyph hover act as in Onshape.
- Assemblies show their parts' face and feature colours.

**Agent API**
- Several MCP servers or CLI calls editing one document at once no longer lose each other's edits, and each sees the others' changes.
- Short face/edge/vertex ids that work in every process; features and parts can be named in any field, and a shared name is refused with the choices listed.
- sketch_create takes plane names; variable_create replies with just the new variable; query_entities filters by feature and face direction; render_image draws colours and writes to a file.
