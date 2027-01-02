## Most noticeable
- The values you choose in the Configurations box stay. They used to go back to the defaults when you closed the document, quit or updated. Each tab and each branch keeps its own. Earlier versions never saved them, so choose them once more after this update.
- There is no dead space left between the rows of a dialog or panel. A click between two switches, lists or fields goes to the nearer one.
- Dialogs open in their place instead of sliding down, so a quick click right after one opens is no longer lost.
- A subassembly in a Group could move away when you edited the assembly. It now stays where you put it.
- A Chamfer wider than the wall beside it failed or cut trenches into the part. It now ends where the wall ends, also all round a pocket and into a rounded corner.

## Sketches
- New sizes, also through a variable, no longer throw a loose part of the sketch away, fold it over or turn lines and rectangles round.
- A thin rectangle stays on its side of the Origin when its sizes change.
- Rounded corners stay whole and keep their radius when the sizes around them change.
- Lines and shapes that hang from projected points move along with them instead of being thrown far off.
- Changing the radius of a small rounding between slanted lines no longer ends in "Sketch could not be solved."
- An offset keeps working after you delete or trim one of its curves: it takes new values, and the copies move along.
- A new value on an offset's line moves the copies. If it is the sketch's only size, the whole sketch is scaled.
- The end, corner or centre of a slot you drag is no longer tied to its own slot. A closed slot keeps a Vertical or Horizontal you drew between its ends.
- The count of a pattern and the number of a polygon's sides can be an expression such as `max(#n - 1, 1)`, and the sketch follows the variable. A pattern can have up to 2500 copies instead of 100.
- Slot takes every curve you click, also one that doesn't touch those you picked before. On a whole circle with enough room inside it makes two circles, one outside and one inside.
- The Point tool no longer lines up with the corners of an edge the pointer only passed over, and a spline's point no longer catches on its own offset copy.
- The extension lines of an angle of 60 degrees or less could start in the wrong place. They now start just past the end of their own line.
- The small handle of the Rho box moves it.

## Part Studios
- A large face with many grooves whose outlines touch could stay black. The whole face is drawn now.
- An Extrude with draft whose sides meet before its full depth failed. It now ends at the ridge where they meet, as in Onshape.
- Hole table: a click on Origin takes the point out, so you can pick another one.
- The small handle of the Section view's plane popup moves it.

## Assemblies
- A mate on a pattern's copy could close the app when the patterned part had no mate of its own. Files with such a mate open again.
- The Instance count of a pattern can be an expression, and the copies follow the variable.
- A part from another document that uses that document's Variable Studio or Feature Studio is now built with them.
- "Set to last viewed configuration" also works after a restart, and no longer takes another document's values.

## Drawings
- The small handle of the palette beside a dimension moves it.

## Import and export
- "Update..." on an imported STEP, Parasolid or IGES assembly could put its parts in each other's places. Each part now stays where it belongs, as long as the new file has the same parts in the same order.
- Exporting a part with a tiny fault in its shape to STL, OBJ or 3MF could take many seconds. It is quick again, and the files are the same.

## Documents and releases
- A tab you move or paste into another document on its own keeps using what it leaves behind: custom features, derived parts, assemblies, drawings and Variable Studios.
- A Feature Studio from another document finds what it imports there.
- A release that waits for approval shows Release and Reject wherever you open it from, also from "View release" and from a version's Releases menu.

## New look (Preferences, Look)
- Selected rows in lists stand out clearly more than the row under the pointer.
- Pointing at a face of a selected part in an assembly outlines that face.
- A switched-on button in a drawing's dialogs is lit again.

## CLI and MCP
- A feature that has lost some of its selections no longer answers "Ok". It says "Warning" and, for example, "1 missing selection".
- The new command `document_check` goes through a whole document and lists every failed feature and mate and every missing selection.
- Pattern counts and a polygon's sides take expressions here too.

## Known problems
All of these are older than this version. The fixes for most of them are already being tested and come with the next releases.
### Assemblies and drawings
- After you suppress, delete or move a part in an assembly, update its drawing with care: dimensions, callouts, hidden parts and line styles can end up on another part. Check the numbers after such a change. For the drawing it's safe to hide the part in the assembly instead, but see "Update context" below if you have parts modelled in context. Undo puts everything back. A dimension you place again is right until the next such change.
- A dimension across the two sides of a shaft or a hole in a side view, or across the cut sides in a section view, keeps the old number after the size changes, also after "Update", without an error. Delete it and place it again (it is right until the size changes once more), or measure the circle in a view along the axis, which follows.
- A dimension whose edge is gone or was made anew can read "0" after "Update" instead of being marked as lost. Delete it and place it again.
- After a pattern gets fewer copies, update the part's drawing and check the dimensions near the copies that are gone: one can measure another edge and show its length, without an error. Delete that dimension and place it again, or use Undo.
- Don't rename or move a document whose parts are used in other documents: they go missing there. Give it back its old name and place, and they return.
- After you change a value in a Variable Studio, or a part that others derive from, the drawing of an assembly that uses it can keep the old sizes, without the out-of-date mark, and "Update" doesn't help. Quit Noshape and start it again, and the drawing is right.
- After you hide, suppress, delete or move a part in an assembly's list, check parts modelled in context once you have run "Update context". They can take their size and place from another part without an error. To get them back, show the part again or put it back in its place and run "Update context" again, or use Undo.
- Save a version before you use "Dissolve subassembly" on a subassembly you have moved: its parts can jump back to where they were before the move, without an error, and Undo doesn't take it back. If they jump, restore that version right away under "Versions and history", and everything is back in place. What you changed after the Dissolve is undone with it.
- When you use "Move to new subassembly" on a pattern's first part, or on the part its direction is picked on, move both together. Otherwise the pattern stays in the list but no longer moves its copies, without an error. Undo brings it back.
- In a subassembly, don't use its own origin as the axis or direction of a pattern: when you move, turn or mate the subassembly, the copies can stay behind without an error. Pick the axis or direction on a part instead. If it has already happened, delete the pattern and make it again that way.
- A part that is in two Groups is only held by the first one. Put all the parts into one Group instead.
- A subassembly in a Group that moved away in an earlier version stays where it was saved. Delete the Group, put the subassembly back in its place and make the Group again.

### Parts
- Accept an open sketch or dialog (the green check) before you quit or close the window: Noshape doesn't ask, and what you haven't accepted is lost.
- When an Extrude, a Mirror or a Pattern makes several parts and one of them goes away, check later cuts that are set to only one of those parts: the cut can land in another part without an error. The same happens when you skip a copy of a pattern, or change the count in the first direction of a pattern with two directions. Undo puts everything back.
- After such a change, also in a Sweep, a Frame or a Rib, and after you suppress, delete or move a part in a Part Studio that others derive from, check the parts in assemblies, drawings and derived parts: a part's name, colour, material and place can go to its neighbour without an error. Undo brings the right part back.
- Extruding a region with several holes that share one arc can leave walls inside the solid and gaps in its STL file. Extrude the outline first, then cut the holes with a second Extrude. The fix comes with a later version.
- A Fillet larger than the wall it stands on, beside a rounded corner, can leave a thin fin. Use a radius smaller than the wall's height. The fix comes with a later version.
- A part with several ribs in one Rib feature can now and then come out slightly differently when you open it again. If a mated part is turned after opening, close the document without changes and open it again. The fix comes with a later version.
- A Fillet on an inner edge that ends at a round hole can run on past the hole's wall, without an error. If you see that, switch off "Allow edge overflow" in the Fillet. The fix comes with a later version.
- When one cut or a pattern divides a face or an edge into several pieces and you later delete part of that cut, or give the pattern fewer copies, check features that use one of the pieces (Move face, Extrude, Fillet, Chamfer): they can move to the piece next to it, or take in pieces you didn't pick, without an error. Open the feature, pick the right piece again, and it's back.
- In a sheet metal part, holes made by a Pattern or a Mirror disappear when another hole or a flange follows, or when you finish the sheet metal model, without an error. Drag the Pattern or Mirror to the end of the feature list, and the holes are back.
- In a sheet metal part, after you change the thickness or the bend radius so that the sheet becomes thicker than the radius, or thinner again, check sketches and features on inner walls: they can jump to another face without an error. Put the old value back, or use Undo, and they return.
- A pattern or mirror that includes another pattern can lose copies when "Reapply features" is on. It works with "Reapply features" switched off.
- A mirror or pattern of features on a part with a thread is refused. It works with "Reapply features" switched on.
- A Boolean Subtract with "Offset" and "Opposite direction" on the side of a round pin cuts the hole in the pin's own size, without an error. Use Move face on the pin's side first, then subtract without Offset.
- In a document last changed before 10 December, check parts that a cut divided into several pieces: their names and materials can be swapped.

### Import and documents
- After "Update..." on an imported file with several parts or an assembly, check the result if a part is missing in the new file or the parts are in another order: names, colours, materials, fillets and the parts in an assembly can end up on another part, without an error. With the same parts in the same order it's safe. Undo puts everything back. An assembly that an earlier "Update..." has already mixed up stays as it is: import the file again separately.
- When you have imported two different files with the same name into one document, "Update..." on one of them also replaces the parts of the other, without an error. Give the files different names before you import them. Undo puts everything back.
- Don't use "Update..." on the assembly's file in a document made with "Split into multiple documents": every part's Part Studio then holds all the parts, and the assembly shows the wrong ones, without an error. Import the new file again instead. Undo puts everything back.
- Merging a branch can lose changes without a word when both sides added something to the same assembly (parts, mates, patterns, folders), changed names, colours or materials in the same Part Studio, or added a row or an input to the same configuration. Check the result after a merge. "Revert to before this merge" undoes it, and the branch keeps its own work.
