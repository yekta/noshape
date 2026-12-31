## Sketches
- The same value typed in the same sketch now always gives the same result. Before, a rectangle could turn over in one session and not in the next.
- The end of a slotted path is easy to take: it wins over the slot's corners beside it. A slot's corner follows the pointer across its circle, and an end you drop is no longer tied to its own slot.
- Use no longer takes a line again when you click a little beside it.
- Dimension takes a long edge through the Origin also when you click right as the pointer arrives.
- Tying a line to an inner point of a trimmed offset copy keeps the right line colours and the "not fully defined" mark.
- A slot around two arcs whose ends overlap is one clean outline instead of crossing itself.
- A new slot width, line length, radius or offset distance moves the same parts of the sketch as in Onshape, and a rectangle with set sizes no longer turns over when one of its distances changes a lot.
- An offset's distance stands on the line or arc you picked first, and an offset deeper than its circle is refused.
- The message about a refused value goes away once you type one that works.

## Part Studios
- Planes you hide inside a sketch come back when you cancel it, and are hidden in one Undo step when you accept it.
- A variable whose new value is wrong keeps showing its last good value in the feature list, in red.
- Create variable suggests units and functions as you type its value, minimum and maximum.
- In the Variable table, a click into the empty row takes the other row's highlight away.
- In the Configurations box, Escape, an emptied field, a sum such as 10+5 and Undo work as in Onshape.
- A part turned from a spline that ends on the axis comes back whole from its own STEP file.
- Thickness and curvature analysis give each face the weight of its area in the average and the shares, so the numbers no longer depend on how finely a part is drawn.
- A part or face you pick over Thickness analysis's colours keeps the colours and gets an outline.

## Assemblies
- You can type a configuration variable's value in the assembly's Configurations box.
- "Show search results as list" works in Hide/show context instances.

## Drawings
- Menus, dialogs and tool hints are in the language you chose. Many were still in English.
- In the Sheets panel, a right-click keeps the other selected views, and Delete removes them all.
- A hole table's rows, letters and Size column have the same size as in Onshape.

## New look (Preferences, Look)
- There is now a clear gap between a label and its field, dropdown or switch.
- Switches stand at the right end of their row, and a click anywhere in the row turns them on or off.
- Small buttons, arrows, links and colour swatches are easier to hit: whatever lights up under the pointer takes the click.
- Names, fields and arrows line up in many more dialogs, and long names keep clear of their fields.

## Everywhere
- The search in Select default tolerances lists what it finds, and you can move through the list with the arrow keys.

## Known problems
- A Shell of a block or L-shaped part with rounded top edges can leave a notch at the corners, or a wall that is much too thin at the inner corner. Earlier versions do this too, and it is being worked on.
- If a variable sets a rectangle's distance from the Origin and that distance is or was negative, making it positive can turn the rectangle over. This happens less often than before. Changing the rectangle's width can do the same, as in earlier versions.
- A slot around a path of lines whose ends come back towards each other can cross its own outline. Earlier versions do this too.
- Offset, clicked beside a line where it runs close to a circle or near its end on a circle, can take the other curve than Onshape. While you type an offset distance, its value can stand at the wrong curve.
- A few fillets show an error where a round is possible, and some fillets take a little longer than in 0.4.123. Both are being worked on.
- A round on the acute corners of a hollow part's opening can leave a small stub of extra material inside the shell at one end.
- The app can close by itself while it works out the preview of a complex part again, seen on an impeller with a fillet. 0.4.124 does this too, and it is the first thing being fixed for the next version.
- A level line drawn right after a click in the sketch's dialog can be tied as perpendicular instead of horizontal. 0.4.124 does this too.
