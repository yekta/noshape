## Part Studios
- A second Move face on the same part no longer fails because of the first.
- Move face on the end of a part with rounded grooves along it, such as a linear rail, no longer loses the roundings or adds the wrong amount of material.
- Move face: when the moved face passes a chamfer beside it, the chamfer now disappears and the next face runs on to the moved one, as in Onshape.
- A solid that is only moved or grouped isn't checked again, so large documents open faster.
- The point the pointer snapped to stays when a new result appears under it, so the click takes the right point.
- Extrude: a click on a very thin strip between two sketch lines takes the region around it, as in Onshape.
- Two fillets that are wider than the walls beside them now build, as in Onshape.
- Mass properties tells you each time it opens that a part has no material.

## Sketches
- Dimension works again between two parallel sides of a closed outline when you place the value inside it.
- A line pulled by its end no longer drags or stretches the line it is tied to.
- The first click after you press, hold and drag a line or point is no longer lost.
- In a sketch, a click on a part's edge right after a constraint tool selects the edge again instead of nothing, and the edge's middle is as easy to pick without a tool as with one.
- A part's edge, a plane or the Origin you picked in an open sketch stays selected after you accept the sketch.

## Assemblies
- You can drag parts while the Mate connector dialog is open.
- A mate with limits lists Apply limit position above Reset.
- A mate connector's row in the instance list shows its note.
- The BOM table's rows work like Onshape's: pointing at a row lights its parts in the view, and its right-click menu can suppress the row from this BOM, bring it back and open the part.
- Apply named position now tells you when a mate has an error or its value can't be reached.

## Drawings
- A balloon or note with a leader isn't left selected after you drag its text.
- An ordinate value snaps as in Onshape.

## Menus
- No tooltips appear over an open menu any more.

## New look
- You can choose the look in Preferences: New or Classic, light, dark or as your system. Classic stays the default for now.
- A new view cube, and what lights up under the pointer follows its edges and rounded corners at every angle.
- The window, start page, versions, compare and releases use the new shared sizes and rounding.

## Known faults
- A few Shells of parts with many curved faces can use more than 5 GB of memory before they end in an error. 0.4.117 has this too.
