## Sketches
- Changing a distance, also through a variable or to a negative value, no longer turns a rectangle over.
- A distance you type as negative keeps its minus as you typed it. The label in the sketch shows the size.
- A slot around lines that come back towards each other is one clean outline instead of crossing itself.
- A slot whose ends only just meet at the new width closes there instead of failing.
- When a variable changes the width of a slot around a closed path, the path's rounds change with it, as when you type the width.
- A line started at an arc's end is tangent to the arc in the same places as in Onshape.
- Parallel turns the same one of the two lines as in Onshape.
- A line crossed by the first move of the Line tool no longer gives a Parallel you didn't ask for.
- Dimension from an arc to the end of the line drawn on from it opens with 0 instead of being refused.
- A double-click on a dimension's value opens it more reliably when a line or curve passes close by.
- Where a constraint's mark lies on a dimension's value or on another mark, the click takes the one you see on top.
- A negative offset distance moves the copy of an arc drawn counter-clockwise, not the arc itself.
- A text that comes from an expression keeps its box as wide as the text when you open the sketch again.

## Part Studios
- The app could close by itself while it worked out the preview of a complex part again, for example an impeller with a fillet. This is fixed.
- A Variable Studio can hold default tolerances, and a Part Studio can take them, from this document or from another one. Tolerance classes with your own names, plus and minus together or each its own, and ranges by size work as in Onshape.
- In a narrow Configurations panel, the names of tabs and buttons are cut instead of running out of the panel.

## Assemblies
- The right panels of assemblies, drawings and Variable Studios can be dragged wider and narrower. In a narrow window the panel and the view share the room.
- In a narrow panel, the parts list's top row takes a second line instead of being cut.
- The Configurations box keeps its height, scrolls and can be dragged taller. Its number fields step with the arrow keys and the wheel.
- Adding a variable or checkbox input opens its dialog with the cursor in Name.

## Drawings
- Changing a view's configuration in an out-of-date drawing shows that configuration as it was at the last update, until you press Update. No view stays selected afterwards.
- Undoing the deletion or the configuration change of a custom table brings its cells back.
- Insert view opens with the drawing's own part or assembly already chosen, and lists only what the drawing shows.
- The Sheets panel lists a section or detail view right after the view it comes from.
- Choosing another tool while Edit hatch is open on a section keeps the change.
- Hole callouts, notes and tables with a Ø are drawn in one font, and a hole callout's arrowhead lies along its leader.

## New look (Preferences, Look)
- A value you typed or picked is no longer grey like an empty field's hint.
- Wide tables in the panels at the right end before the card's edge and scroll sideways there.
- The Hole table's settings show long names in full and stay inside their panel in every language.
- Add Items to Release has a wider list, and its tabs' names no longer break inside a word.
- Panels, dialogs and lists line up better: names, texts and results start on the same line.

## Everywhere
- Downloaded updates are removed once they are installed or replaced by a newer one, and an update that waits for its restart is no longer downloaded again.
- More texts are translated: the help beside a drawing's tools, sheet sizes such as "A4 Portrait", and messages that stayed English in other languages.

## Known problems
- Some curved, organic surfaces look patchy instead of smooth. The part itself is right. This is planned for the next version.
- A Shell of a block or L-shaped part with rounded top edges can leave a notch at the corners, or a wall that is much too thin at the inner corner. Earlier versions do this too, and it is being worked on.
- Offset, clicked beside a line where it runs close to a circle or near its end on a circle, can take the other curve than Onshape.
- A few fillets show an error where a round is possible, and some fillets take a little longer than in 0.4.123. Both are being worked on.
- A round on the acute corners of a hollow part's opening can leave a small stub of extra material inside the shell at one end.
- Dragging the end of a slot level or straight above its other end no longer adds the Horizontal or Vertical constraint by itself. Add it by hand; the next version does it again.
- An offset of a spline together with a line or an arc can show its mark twice. 0.4.125 does this too.
- Changing a variable that drives several dimensions of a sketch that isn't fully defined can fold a small part of it over. 0.4.124 and 0.4.125 do this too.
