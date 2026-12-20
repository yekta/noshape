## Faster
- Fillets on large lofted parts: the impeller example regenerates in about 4.7 s, down from 6.5 s (one fillet 1.2 s to 0.22 s, others 1.0 s to 0.6 s).
- Boundary surface on curved supports: 0.39 s to 0.11 s.
- Shell on thin-walled and free-form parts: several cases 3 to 30 times faster (one 32 s Shell now 10 s; free-form walls 0.77 s to 0.25 s).
- Extrude Up to next stops at the first face it meets (0.22 s to 0.05 s on a fan blade).

## Fixed
- A Boolean that would give an inside-out or oversized part now retries or fails, instead of returning a wrong part (this also fixes a Windows-only bad cut).
- Shell: builds thin walls with a vanishing step, a groove at a chamfer and a hole rim round; refuses at once where walls would fill the part; no longer closes a removed rim with a thin skin.
- Union with Keep tools copies only the parts it joins.
- A fillet on a boss whose wall is shorter than the round rolls over the wall's rim, as Onshape does.
- Fillets in documents saved by earlier versions keep their results.
- A sketch open while a Variable Studio value changes takes the new value at once.
- Each tab keeps its own Redo.

## Closer to Onshape
- Selection: the click after a box select, a window box or a constraint glyph drag acts as in Onshape; planes parallel to the sketch are passed through; a selected plane can be picked again to deselect it; a fast pointer move waits for the pointer to rest before hovering.
- Sketch Intersect: every click on a face adds another intersection; the tool never picks model edges.
- Sketch tools: previews for the 3-point arc and circle, centre-point and aligned rectangles, ellipse and conic; Transform's value boxes; slots round a chain of lines; Extend, Split, Trim and spline handles; constraint tools say why a pick is refused.
- Snapping and inference in the Line and Arc tools: when a line takes Perpendicular, Vertical or Horizontal, which point wakes, crowded snaps, the Origin at a model corner, and tangency to model edges.
- Normal and Midpoint constraints solve as in Onshape.
- Imported faces whose loops touch are split into the areas they bound.
- Menus on moved faces, edges and corners name the feature that made them.
