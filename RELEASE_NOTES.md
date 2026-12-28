## Part Studios
- Shell also hollows a section its opening can't reach, such as a block behind a bar too thin to hollow, as in Onshape.
- A Mate connector placed on a curved side points along the edge, as its preview shows. On a rounded rim it sits on the axis at the middle of the round.
- Round parts stay round while a feature's dialog is open.
- A flat face with a hole close to its edge, or with a loose edge inside it, no longer goes missing in the view.
- A feature that fails shows in red what it stumbled on, such as the edge of a Hem that can't be made, as in Onshape.
- A pick that doesn't fit a feature stays orange, and only its field turns red.
- Split takes the whole surface you click, not just one of its faces.
- Add appearance on a feature and some faces colors them all at once, and the Appearances panel lists a face's color under each part it's on.

## Assemblies
- Tangent brings a pin to the same place as Onshape: it lays the pin over and keeps it on the side it started on.
- X and Y of Pin slot, Planar and Parallel mates run along the second part's axes, as in Onshape. In files you saved before, every part stays where it stood.
- A mate's distance counts along the first connector's arrow, so 10 mm down a hole reads 10, not -10.
- Dragging a part on a screw, rack or gear relation takes it all the way to the pointer.
- Dragging a part of a long chain of linked parts no longer stalls when the pointer goes far beyond the chain's reach. In a 92-part assembly each step of such a drag took 1 to 5 seconds; now it takes about a tenth of a second.
- A part held by a Ball, Pin slot or Cylindrical mate follows the pointer much more like in Onshape.
- An assembly's bill of materials follows the configuration you choose.
- Properties… of an instance shows the values of its own configuration.
- An explode step along a picked edge goes with that edge when it moves, and a double-click on an exploded view fits it to the window.
- After the first Insert into an empty assembly, and with Zoom to fit, the view takes in the assembly's origin too, as in Onshape.
- When you pick several parts one after another in Insert, only the last one shows as selected.
- Update all also updates a linked assembly that is out of date inside, and makes a new version only where one is needed.

## Drawings
- A drawing of a configured assembly shows the configuration you chose, in its views and its bill of materials.
- Change configuration and Replace… also work for configured parts and assemblies from other documents, and the views stay where they are on the sheet.
- Closing Replace… without picking anything no longer makes the next Insert view replace your old views.
- Finish and weld symbols stay on their edge when dragged.
- Starting another tool closes the open tool's panel; a hatch you had already picked is made.
- A callout's number changes when you let go of its arrow and no longer shows "----" while you drag.
- A drawing opened in a version is view only, as in Onshape.
- The title block of an assembly's drawing shows its Material and Mass as Onshape does.
- A quick double-click on a view or a dimension works on a busy computer too.

## New look
- Drawings, Part Studios, assemblies, Variable Studios, the history, releases, the start page and Preferences now use the new look's own controls throughout. Classic stays the default for now.

## Known faults
- A few Shells of parts with many curved faces can use more than 5 GB of memory before they end in an error. 0.4.120 has this too.
- A pattern of a rib can lose the rib's rounds, and a pattern of a groove can leave out the copies, without saying so. 0.4.120 has this too.
- In a sketch, a point dragged straight above or below the origin and let go very quickly gets a Vertical constraint more often than in Onshape.
- After an update restarts the app, its windows open at the default size in the middle of the screen, not where you had them.
