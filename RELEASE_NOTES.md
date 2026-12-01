**Part Studios**
- Assemblies built on threaded parts keep all their mates: a Split at a thread's end gives a valid part, and a kernel fault in one feature no longer upsets later Booleans (a hand drill now solves 67 of 67 mates, as in Onshape, on every machine).
- Adding parts that only touch along a line keeps them as two parts with Onshape's "no geometry change" note instead of an error.
- Cuts and Adds on parts with slightly loose edges give Onshape's result instead of failing (fewer "non-manifold" errors).
- Move face that rotates flat faces, Split face by a plane and Isoparametric curve match Onshape.

**Assemblies**
- Mate dialogs as in Onshape: a flip or an applied value is an undo step, named mate connectors show as chips and rows, and ticking Limits puts the part back in range.
- Inserting a part follows the pointer, a Group over mated parts shows its error, Gear relations list their mates, and the assembly side panel and Exploded views sit where Onshape has them.

**Export**
- STL and 3MF meshes match Onshape's triangle counts on round faces, export zips are compressed, and "Use latest version" behaves as in Onshape.
