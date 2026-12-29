## Sketches
- Offset now makes the right copy of splines, Bezier curves and ellipses, also past tight bends, and making an offset or changing its distance no longer moves the original. A trimmed copy stays trimmed, and a curve can be offset twice.
- If an older sketch has an offset whose copy didn't close, opening the file changes nothing. Editing its distance now makes a proper closed copy, so an Extrude of the whole sketch can change its volume.
- A slot over a path of arcs no longer folds an end cap into itself. Slots saved that way are put right when the document opens, and they take new widths like a slot made now, except some whose width or path was changed again in an older version.
- A dimension you just edited is no longer deleted together with a line deleted next.
- In a large sketch, clicks and keys made while a dimension is still solving are no longer lost, and Undo then stays undone.
- A quick click on a plane seen edge-on selects it.

## Part Studios
- A Sweep whose path turns tighter than its profile is wide, such as a round bead around the end of a thin wall, is now built instead of failing. A sweep that could close the app at some widths no longer does.
- A size you change with a feature's arrow is no longer lost when you press ✓ or Enter right after letting go of the arrow.
- A custom feature saves the value its dialog shows after you drag its arrow.
- A mate connector picked with a quick click on a round face goes to the nearest end, also on a busy computer.
- A Mate connector's right-click menu in the feature list has New sketch… and Section view….
- A Replicate's copy keeps its number when another picked face is taken out, and a suppressed Replicate's menu lists only what can be done with it.
- Add appearance counts selected features and faces together.
- Custom colors in the Appearance dialog can be saved with +, and are there for every part, document and drawing note.

## Assemblies
- Opposite direction in a Ball mate's edit sets a turned part straight, as in Onshape.
- Properties of an assembly or its parts show the mass in the document's units.
- A right-click on a triad's ring has View normal to.
- The menu of an assembly from another document has Add to named positions and Create Drawing.

## Drawings
- Replace… lists the Part Studios closed, as in Onshape.
- A view's chooser lists the parts of the configuration picked in it.
- A section's hatch angles stay when a feature is moved in the Part Studio's list.
- The Dimension tool lights the sheet frame's line before you click it.
- The Note panel no longer opens half under the toolbar.

## Windows and updates
- The 3D view runs on behind the toolbar and the panels.
- A new document window opens at the size and place of the last one. From the next update on, each document's window comes back at the size and place it had.
- On Linux and macOS an update also closes Noshape's other running copies, such as a coding agent's connection, so they come back on the new version. On a Mac, updates after this one also close older copies that were started under another name or while the password prompt was open.

## New look
- Every tool in the tool search (Alt+C) has a short, clear description, in all nine languages. Key names stay inside their boxes, and the highlight switch stands next to its label.
- The × in a search field and a row's show/hide button are proper buttons that light up under the pointer.
- Titles, labels and notes in dialogs stand a little further in than buttons and fields, and a row whose text you can click lights up over its whole width.
- The toolbar is a little lower and its buttons less round.
- Icons of flat things, such as Sketch and Drawing, are flat and in one tone; solids keep two. Icons no longer have a dark rim, and a row's small mark stands in a clean gap in its icon.
- The Measure panel has proper spacing, and an assembly's Measure no longer runs into the bar under it.
- A long mate name wraps in its tooltip.

## Known faults
- Offset: a new distance on a spline offset together with a line or an arc doesn't always work, curves with an exact sharp point are refused, and curves an older version bent stay as saved.
- When a new distance splits an offset copy into several loops, an Extrude of the area inside it still keeps only one of them. Pick the others again.
- If you press Undo right after ✓, before an arrow's last value has been worked out, Redo may not bring that value back.
