## Sketches
- When several dimensions change at the same moment, through variables or a configuration, a rectangle no longer turns over to the other side of its corner. A file affected only through its variables is right again when you open it. If you opened such a sketch in 0.4.123 and accepted it while it was turned over, that place was saved: move it back by hand.
- Offset: changing the distance now moves every piece of a copy you have split, trimmed or filleted, and the original stays where it is.
- Offset: a click beside a polygon takes the curve Onshape takes, very small curves and narrow notches come out right, and you are told before you confirm when a curve will get no copy or the distance can't be kept.
- A slot around an open path moves with its width as in Onshape, and an offset's number stays in the gap between the two curves.
- A dimension on the Origin goes to the Origin, not to the middle or end of a small round edge beside it.
- Typing the first length scales the whole sketch even when it already has an angle. A new radius on an arc keeps the arc that meets it from outside where it was, instead of flipping it to the inside.
- A second angle between lines whose angle is already fixed is added as a reference.
- A sketch opened after one of its variables changed shows its reference dimensions at their current values.
- The arrowheads of a short dimension shrink, so its value stays easy to click.
- With Use, a click a little too far from the middle of an edge takes the face, as it should, not the middle.
- Cancelling a sketch keeps what can be redone in other tabs.

## Part Studios
- Fillets that came out slightly open, lost part of the body, left some of the picked edges sharp or had an uneven radius now build closed and whole. Rounded ribs and grooves keep their rounds when patterned. A fillet with no room for its size is refused instead of giving a wrong body.
- The Measure card stays clear of an open side panel.
- Opening, dragging or closing a panel no longer stretches the model for a moment, and the view cube stays in its place.

## Assemblies
- The buttons beside an assembly's side panel stay at the panel's edge when you drag it, and the panel no longer covers them.
- A ball mate put straight with Reorient or Opposite direction stays straight after the check mark.
- Properties… on an instance of another document's assembly shows its description, part number and more, saved in the version it uses.
- A Replicate with both parts of its mate picked says what is wrong: "Invalid mate to be matched."

## Drawings
- A drawing's first view takes the right scale for wide, narrow and small parts.
- In the Sheets panel, Change configuration and Replace… change only the views of that row.
- A break line you have dragged stays highlighted until you move the pointer.

## New look (Preferences, Look)
- The list button at the top of the left bar has one plain outline icon, whether the list is open or closed.
- In small windows, dialogs end above the tabs, and buttons such as Insert always stay in sight.
- Fields, switches and the buttons beside them line up in every dialog.
- Orbiting while zoomed in is quicker, because the 3D view leaves out what the cards cover.
- A hatch preview in a drawing is easy to see in the dark theme, and long assembly names in a BOM table end in "…".
- In Versions and history, a click in the middle of a row opens that version, as in Classic.

## Everywhere
- More texts are translated in all languages. The built-in frame profiles are now called "Noshape frame profiles".

## Known problems
- Changing one distance from a negative to a positive value can turn a rectangle over when it moves by more than its own height. Earlier versions do this too.
- After you tie a line to an inner point of a trimmed offset copy, the sketch may show wrong line colours and lose its "not fully defined" mark until you reopen the file. No point moves.
- Offset, clicked beside a line where it runs close to a circle or near its end on a circle, can take the other curve than Onshape. While you type an offset distance, its value can stand at the wrong curve.
- On a very busy computer, Undo after dragging a sketch can stop a little short of where the drag began.
- A few fillets that used to leave a broken body now show an error instead, also where a right round is possible, and some fillets take a little longer than in 0.4.123. Both are being worked on.
- A round on the acute corners of a hollow part's opening, which 0.4.123 left sharp, can leave a small stub of extra material inside the shell at one end.
