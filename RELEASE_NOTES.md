## Documents
- Documents with many cuts on one face open again. When about 57 or more features had each cut a piece off a face that a sketch or feature uses, the document could be saved but not opened any more ("recursion limit exceeded"). Nothing in such a document was lost: it opens with this version.
- If a change couldn't be read back later, Noshape now says so at once and keeps the last saved state.
- Opening a document no longer makes its file bigger. Files that grew (one went from 8 to over 80 MB) shrink again with the next edit.
- Closing Noshape while it rebuilds a document no longer moves the rollback bar at the next opening.
- After a document is saved with this version, an older Noshape can't open it if a sketch or feature uses a face that about 47 or more features have each cut a piece off.

## Sketches
- Changing values that several dimensions share through a variable no longer throws a loose part of the sketch away or folds it over.
- An offset keeps working after you delete or trim one of its curves: it takes new values, and the copies move along.
- A new value on an offset's line moves the copies. If it is the sketch's only size, the sketch is scaled.
- A slot's end, corner or centre you drag is no longer tied to its own slot, and a closed slot keeps a drawn Vertical or Horizontal between its ends.
- Changing the radius of a small rounding between slanted lines no longer ends in "Sketch could not be solved."
- A Point dropped level or plumb with the Origin takes the constraint wherever it stood before.

## Assemblies
- Tangent lays a standing pin on any flat face as Onshape does: side walls, the bottom, and pins drawn on Front and Right.

## Export
- STL, OBJ and 3MF files of some parts had small gaps in their surface. They are closed now.

## Drawings
- The Callout dialog offers every part property and the columns of the drawing's own BOM table, with the values of the part the callout is on.

## Panels and tables
- Tables wider than their panel at the right scroll sideways, with the name staying in place.
- In the tables of variables, configurations and named positions, the arrow keys and Tab go from cell to cell.
- A feature list shows all its rows at once after the window is maximised.
- In Compare, a feature with more values than fit the panel scrolls to the last one.

## Other languages
- About 300 error messages of features, mates and sheet metal are translated, and so are the Callout dialog, keyboard shortcut names and the Mac menu.

## New look (Preferences, Look)
- Settings in dialogs, Preferences and Company settings are switches at the end of their rows.
- Hidden edges can be seen on a part's faces, and a selected part's outline can be seen on the light background.
- Changing only a part's or a face's transparency keeps its own colour.
- It's easier to tell apart what is open, chosen, hovered or switched on: document tabs, drawing sheets, running tools and greyed shapes of a detail view.
- A drawing's Note panel opens under the toolbar.
- Many names, lines and fields in dialogs and panels line up better.
