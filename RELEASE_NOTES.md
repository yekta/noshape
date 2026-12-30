## Sketches
- When you change a variable while a sketch is open, the sketch now follows it: its dimensions, highlights and clicks stay on the curves you see.
- An angle's label beside its corner stays there when other sizes change.
- Offset: changing the distance now gives the same curves as making the offset new at that distance, also with splines, arcs and ellipses in the chain. Outer corners are sharp, as in Onshape. Curves with a sharp point, curves that cross themselves and distances larger than an arc's radius can be offset.
- An offset into a notch or corner that is too narrow for it leaves out the curves that have no room, instead of folding over or failing. A rectangle with rounded corners can be offset inward past its corner radius.
- A slot around a closed shape has one width dimension. If the shape has its sizes, it stays put when the width changes.
- A distance between two ends of a slot no longer changes its arc's radius.
- Making a line Horizontal or Vertical when one of its ends lies on another line keeps that end where it is.
- Dragging a line of a mirrored profile by its end takes the rounded corner at its other end along.
- The Point tool lines up with every corner you passed over, not only the last, and Midpoint takes the edge you clicked, not one hidden behind it.
- With Use, an edge stays lit just beside its middle, and a click there takes the middle.
- Constraint icons no longer cover upright lines, a click on one doesn't draw a line, and after a trim the icon stands at the line's new end.
- A line that already has a length can get a second one, shown as a reference.

## Part Studios
- A variable made in the Variable table while a sketch or feature is open goes right above it, has its value at once and can be used there.
- "Create variable" from a number field: the first Enter takes the value you typed, the second one makes the variable.
- Extruding a ring sketched around a hole no longer fills the hole, and a cut whose parts touch along a line gives each part one whole flat side.
- A bead swept along a slot as wide as the bead itself no longer ends in an error.
- A feature accepted right after a pick still gets what the pick sets: an Extrude on a part turns into Add.
- Redo after a quick Undo brings back the value an arrow was let go at, and quitting or closing right after ✓ keeps that value.
- Undo right after closing a feature without changing it takes back the step before, instead of doing nothing.
- The preview of a cut no longer shows a dark line along a cutting tool's round sides.
- FeatureScript: queries count the default planes and the Origin, and delete, transform and pattern accept them.

## Assemblies
- A part dragged past its mate's limits stops there and turns toward the pointer, as in Onshape. Pin slot mates, and mates limited in X or Y, in documents saved earlier keep their old directions until the mate's type or connectors are changed.
- In an edited Ball mate, Reorient straightens a part turned by hand, and Undo takes a Reorient back.
- A part dragged away and back to where it was is its own Undo step.
- Dragging a copy of an assembly pattern, or the part it copies, no longer turns them.
- Pressing just beside a part's outline takes the part drawn there, and the highlight follows the pointer along the edge.
- A Replicate whose Instances hold both parts of its mate is marked in error instead of making wrong copies.
- Insert and go to assembly no longer freezes the app while a large assembly is computed. In Insert, Redo brings back the part Escape removed.
- Where used… in the menu of another document's assembly lists the tabs that use it.

## Drawings
- A drawing view's menu has Change configuration…, and a view of another document's assembly has Open linked document.
- The Sheets panel lists a part or assembly once for each configuration a drawing shows of it.
- A section view of a view with its own scale has that scale under its label, and its line's end stops 3/4 inch outside the part when you pull it far out.
- A view whose part or assembly was replaced in an out-of-date drawing stays replaced when the drawing is opened again.
- A tool's help card goes away when you click the tool.

## Files and windows
- When an export finishes, a banner names the file and has a button that shows it in its folder. If an export fails, the banner says why.
- A file that can't be read, or a linked document that is gone, now says so instead of doing nothing. Move to… that fails keeps the document open and says why.
- Editing a sketch while a large document is still loading no longer freezes the app, and what lies under a resting pointer lights up once a slow load is over.
- The "?" in every panel and tool opens Noshape's own guide at the right section, with short texts in our own words.
- FeatureScript Co-complete and the Labs setting are gone: they were a cloud service Noshape doesn't have.
- On Windows, updating the portable app no longer fails when another copy starts during the update.

## New look
- The document's tabs stand on a solid strip and the model ends above it, so the tab names stay readable.
- The button that hides or shows the list of features, instances or sheets is now the first button in the left bar.
- The loading sign over the 3D view is smaller.
- Small icon buttons are large enough to hit easily, and buttons in the same row are the same size.
- The drawing dialogs are tidied up: nothing overlaps or sticks out. Long names of switches wrap instead of being cut off.
- Mass properties and Measure no longer cut into the feature list or the icon strip.
- It draws faster on computers without a graphics card.

## Known faults
- If you split a line made by Offset and then change the offset distance, one of the two pieces can disappear. If you filleted the copy or trimmed it in the middle, the original curve can shift slightly (up to 0.6 mm in our tests). One Undo brings everything back. This will be fixed in the next release.
- Cancelling a sketch after a change in the Variable table can clear Redo in the document's other tabs.
- When a new distance splits an offset copy into several loops, an Extrude of the area inside it still keeps only one of them. Pick the others again.
