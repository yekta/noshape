# look: handoff (2027-01-01, 07:20 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate.

## In flight, in order
1. **Solder joint's side folded back over itself** (BRIEF esp32-0101 section D, P1 for 0.4.127; `loft-corners.noshape` isn't private). The loft's side
   folds by 13 um at 45 % corners; the display mesher took the normal's turn there for a bend without end: 463,188 triangles, its STL at Fine 45,862.
   Cure in `S/thinland`, branch `agent/look-fold` (on 1bd67635a5): `folds_back` in `brep/src/mesh/mod.rs`, two brep tests (without it 34,924
   triangles against 42), a kernel test with the same loft. On ymini: `zz_f/run.sh` -> `S/loft/mac.log` (kernel test both ways, the joints before and
   after in turns). On vibe2, after the board's program is built: `S/loft/all-go.sh` -> `S/loft/all.log` (870 bodies, must keep their triangles).
   Then pictures at 200-300 % beside 0.4.126, ticket MESH-FOLDED-LOFT, gate, land once 1bd67635 is on main, one message to the lead; then the same
   cure into the smooth branch (its mesher is rewritten). Exports of that file (16 parts, Fine): STL 202,496, 3MF and glTF 209,670: fine as they are.
   glTF takes 13 s there, before and after: placing the texture's points on the folded faces.
2. **1bd67635** (STL, OBJ, 3MF, glTF fixes, 7 commits) waits in the land queue; red = fix first. Its kernel red run comes again by `S/bodies/retry-go.sh`.
3. **ESP32 board, a face not drawn** (PRIVATE: here and vibe2 `~/agents/look-keep/esp32`, 700). Bodies are out; `all-board` (zz_board: `board_store`,
   `board_plates`) is built by retry-go.sh. Every face's triangles against its area, then made-up plates with many grooves. Ticket, cure and test, or a line here.
4. **Look stack** `agent/look-stack` (S/stackland), 15 commits on 7dbf0398ce's main. Checks `S/stk15go.sh` on spark -> `S/stk15.log` (S15-END). Then changed
   pictures again, the icon reviewer, me at 200 %, `S/cost.sh`, `S/whole.sh`, land. Design's `agent/design-lookfaults2-ps` comes before or after it:
   take design's side in Section view's popup, the merge dialog and the documents' search. 176bfd3608 (joint colour) after design-selected-next.
5. **Smooth surfaces** `agent/look-smooth-land` (S/thinland-gate): type-check on spark (`S/chk-thinland-gate.log`), nine red runs after it (`S/brt.log`),
   thin torus's (`S/thintorus/red.log`). Lands only when no named pick is over 20 % and 0.1 s, no body has more open edges, in turns with the final build:
   `S/cured-go.sh` and `S/fillet/speed/picks-go.sh` on vibe2 -> `S/bodies/log` (MATRIX, BODIES-DONE). A pick over it goes to the lead with both times.
   Two rings-loft edge fillets give Error and Ok in turn in 0.4.124 as well: to look into.
6. Refine run, loose edge (spark), foam's first picture and orbiting after qa's checks, slow frame proofs when a Mac is free.

## Orders that stay
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing: icon reviewer (5e628222), then me at 200 %.
- Never loosen a test, a limit, the smoothness or the "boundary node off the surface" check.
- vibe2: one job of mine at a time, 12 GB free first, stop below 8 GB; builds without the slot, runs in it. spark: through its queue, nothing private,
  never the gate. Macs: only `~/noshape-host`, one ticket each, 40 min at most.
- Private: goggles, patchy-surface, the dock, the 893 bodies, the ESP32 board: mode-700 copies on vibe2 or here, deleted when done. Numbers only in tickets.
- Exit 143 on vibe2 is a run ended from outside, not a red.

## To delete when its work is landed
S/loft and vibe2 `look-keep/{loft,esp32,seam}`, `look-keep/bodies/{board*,run-fold}`, spark `~/agents/look-loose`, vibe2 `~/agents/thinland-gate`,
branches `agent/look-stack-pre`, `-pre2`, `-pre3`, `-pre4`.
