## Part Studios
- In Shell, Extrude and Move face, the face that lights up is the one a click takes, right up to the edge.
- A strip of a face too thin to aim at gives a face field the face beside it, as in Onshape.
- An arrow you look straight along isn't drawn any more and no longer catches clicks. The section view's arrow and rings work the same way.
- A new Sweep that makes no solid stays on New.
- Features that repair an imported part's shape no longer change the original.
- An export whose mesh has gaps now says so.
- A Shell on a part like a nut no longer fills up the memory before it stops with an error.
- A fillet that runs past a sharp edge is now trimmed by the face beyond that edge, as in Onshape, with no lip left over. On large free-form parts such fillets also build much faster.
- Two chamfers wider than the walls beside them build as long as they stay clear of each other.

## Custom features
- A custom feature with a lot of work no longer stops after a minute just because the computer is slow or busy, so large models built with custom features open without errors.
- Splitting a part in a custom feature now keeps every piece, and later steps find the right one.
- When one custom feature cuts several parts, each piece can now have its own name and color. Names, colors and mates you saved before stay with the first part's piece.
- A split whose tool ends inside the part no longer stops the feature, so models that go on cutting from there open whole.
- Custom features that look up a sketch line by its wire operation, such as fCone, now work.
- A color a custom feature gives a part or a face now shows, and stays through later features.
- Feature Studios with very long lines open at once.

## Sketches
- Perpendicular on a line that is tied to a third one now turns the same line as Onshape.
- With Dimension on, a click just beside a small circle picks the circle.
- A dimension's value in a tilted view can be pointed at and clicked everywhere on its text.
- A chamfer you drag puts its corner under the pointer, and on a closed outline it goes as far as the pointer.
- Of two parallel lines, pulling an end moves the same line as in Onshape.
- The first click of a drawing tool lands where the pointer is, not on the last click's snap.

## Assemblies
- A second copy of a part inserted into an assembly no longer lands on top of the first, and a Part Studio inserted again keeps its parts together.
- Insert shows the configurations of a Part Studio from another document and inserts the one you pick.
- BOM: the mass of a subassembly and of the whole assembly is the sum of its parts, in the document's unit. A click on an item number selects the row and its parts, and a double-click on a column header sorts.
- An exploded view starts from where the parts stood when you made it, and Reset starting position takes their present places.
- An exploded view with a suppressed or deleted part is red in the list and says why.
- Interference detection names the pairs it couldn't compute, with the reason, instead of leaving them out.
- Change configuration also works for a part inserted from another document.
- An assembly you open again no longer rebuilds the parts it already has.

## Drawings
- Pointing at a break line shows its grips.

## Menus and messages
- Nothing lights up behind an open right-click menu or the camera menu.
- With a right-click menu open in the 3D view, an arrow key or a view key such as Shift+1 closes it and turns the view, as in Onshape.
- Long rows in an assembly's menus go on in a second line instead of being cut off.
- The message after importing a picture, PDF or DXF is green and goes away after 5 seconds.

## New look
- In Preferences you can choose the look: New or Classic. Classic stays the default for now.
- Dialogs, panels, menus and drawing screens in the new look now share the same few sizes, and lines no longer touch the edges of a card.
- In a low window a dialog ends above the tab bar and its settings scroll.

## Terminal
- An unknown command gives an error instead of opening the app.
- A part's transparency can be set without giving its color.

## Known faults
- When a custom feature cuts a part, renaming or coloring the first piece also changes the later pieces that have no name or color of their own yet.
- A few Shells of parts with many curved faces can use more than 5 GB of memory before they end in an error. 0.4.118 has this too.
- Some fillets near the limit of what we can compute build in one run and fail in the next, depending on how busy the computer is. 0.4.118 has this too.
