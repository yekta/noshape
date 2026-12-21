## Faster
- Two impeller fillets that Onshape also cannot build now report their error in about 0.6 s instead of 1.1 s.

## Fixed
- Shell: a removed face with less than a wall's thickness behind it opens when a neighbouring removed face opens (one more face, as Onshape); a Shell whose walls would fill the part beside a shallow opening is refused instead of returning the part unchanged.
- A slot drawn round a chain of lines stores its outer corner arc the same way as its caps.

## Closer to Onshape
- Sketch Intersection: every click on a face adds another intersection, also after restarting the tool; undo ends the tool, and a face left selected is intersected as the tool starts.
- Sketch tool previews: the 3-point arc's radius sits on its chord, the 3-point circle's diameter past its rim, the centre rectangle's values on its bottom and left edges; no pointer dot at a third point or right after finishing an arc, circle or ellipse.
- Picking in a tilted view: a pointer just above a level edge picks the face, and just below a bottom edge it lights the edge's midpoint, as in Onshape.
