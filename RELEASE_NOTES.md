## Faster
- Fillets meeting in a V corner are built face by face: the impeller's Fillet 29 regenerates about three times faster, with Onshape's 39 faces.
- An equal-distance chamfer OCCT can't start is built at v0.4.97's speed again (about a third faster on some documents).
- Some Shells and unions regenerate faster (impeller-loft's Shell 115 -> 95 ms; a large union back to v0.4.97's speed).
- Shells whose wall pieces Onshape merges no longer redo their Boolean two pieces at a time (one document's Shell 4.3 s -> 0.64 s; bop-pairs Shell 4 back to v0.4.101's time).

## Fixed
- A Shell whose slab fuse came back short now regenerates as in v0.4.98 (bop-pairs Shell 4), without the release-branch workaround.
- A Fillet that fails on a smooth edge says "Could not fillet smooth edges." and marks no edge, as in Onshape.
- A Full round that would run past its side faces fails as in Onshape.
- A part's corner at the Origin clicked into Merge scope is the Origin's on macOS too (it took the face behind it).
- A sketch whose dimensions use variables keeps their current values when opened: after a variable change the dimension no longer shows the old value, its corner points pick again, and the first edit keeps the shape (user report).
- Show dimensions and the agent API's sketch read show a variable-driven dimension's new value after the variable changes, and a typed dimension value is no longer taken back by a regeneration that started before the edit (user report).
- A point's constraint glyphs no longer move with the pointer, so they can be clicked (user report).
- A partial fillet that folds past a straight edge builds Onshape's corner patch (c2-cov2 Fillet 3 now matches Onshape).

## Closer to Onshape
- Feature dialogs: what a field refuses gives way to the nearest face it takes, on hover and on click; a box into a parts field takes the parts it holds and keeps the keyboard; a failed Revolve shows no flip arrow.
- A tool search that finds no tool keeps its text and the keyboard.
- An edge between two merged faces lights both features that made it.
- Sketching: a line along a woken arc's tangent takes Tangent over Perpendicular; a spline handle reads as a point at its tip, and a spline with its handle reads the distance from the tip; a lit constraint glyph holds the pointer 5 px, no more; a finished pattern's count label lets clicks through; a circular pattern's seed click takes the pattern; under Trim a lone line, arc, circle or spline and a free point light whole, as in Onshape; a hovered or selected curve's band shows the line's antialiased sides; woken points stay lit along the sketch axes.
- Drawings: the frame line holds the Dimension tool; pasting texts alone keeps the tool.
