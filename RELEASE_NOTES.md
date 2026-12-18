## Faster
- Fillets run at v0.4.102's speed again where this week's changes had slowed them (one document's Fillet 4 2.5 s back to 1.1 s; c2-hunting-knife's Fillet 8 back to 0.14 s).

## Fixed
- Move face out over the part's own material fills it, and a loft's cap moved along its normal extends the loft's faces as Onshape does (12 faces, not 17). An offset that would leave the part in pieces is no longer accepted.
- FeatureScript lofts take their start and end conditions.
- Shell builds a tilted counterbore step and a removed face that meets a kept one concavely.

## Closer to Onshape
- Sketch Dimension tool: picks through a square round the pointer, so it reaches farther across a sloped line; reaches a circle's or arc's rim by its true distance, so a placement click inside a rim places the dimension; a pick dropped by Escape stays unlit until the pointer leaves it.
- Sketch drawing: a drawing tool lights no model face; a line drawn along a line of another shown sketch that the pointer crossed takes Parallel; a sketch pattern of two or more entities commits on an empty click unless a circle is among them.
- Hover: a view animation (such as N) lights what passes under the resting pointer; an edge over its face is picked from as far as in Onshape (a chamfer's rim 7 px off); in Fillet, a corner its preview rounded off still preselects the model's edge.
- A sketch text's menu lists Curve/surface analysis… before Section view….
