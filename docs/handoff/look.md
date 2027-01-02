# look: handoff (2027-01-02, 10:32 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate. Detached runs are systemd units `look-*`.

## In flight, in the lead's order
1. **New-look stack**: `agent/look-stack` 469cfd1818 (S/stackland), 25 commits on a7add503db. The three picture tests the queue blamed are mended. Classic pictures test
   (17 scenes) green on ymini. Waiting: full interface tests in both looks on ymini (`S/stk22.log`), trace and the pictures' limits on spark (turn ~10:30, `S/s22.log`).
   Then rebase on psui-updclean (`release_dialog.rs`), whole-app Classic comparison, app build, land.sh. Classic faults it cures must be named in the report.
2. **P0 IMPORT-UPDATE-MIXES-UP-AN-ASSEMBLY**: `agent/look-import-asm` d974f0bf67 (S/thinland), on main. qa's "STEP assembly" 7 of 7. Left: one run of its corrected test, then land.sh, alone.
3. **IMPORT-UPDATE-PARTS-BY-PLACE**: `agent/look-import-parts` 1d36e9a16a on 2. qa's check 19 of 19. Agreed with core: Import keeps its own list (`importedParts`), core's rule leaves it out.
   Left: its tests on a Mac ("SMF asmup two"), live2's J8 to J14. Plan: /root/lead-scratch/relay/import-update-parts-0102.md. Then the new ticket ..-HITS-ANOTHER-FILE-OF-THE-SAME-NAME,
   then IMPORT-ALLOW-FAULTY-PARTS (the lead's order; core's note /root/core-scratch/off/faulty/NOTE-look.md).
4. **Grooved board face**: ready as 018886742e (on `agent/look-stl-ready`). Gate clean, the Shell 7 remark is 0.99x in turns. Waiting: the board's drawing alone in turns on vibe2 (`S/near.log`, "NEAR draw"):
   not over 20 % and 0.1 s slower: queue it at once, two lines and the sha to the lead (12:30 UTC for today's release).
5. **STL-EXPORT-SLOW-PART-NO-GAIN**: 446066b904 on 4, gate running since 09:14 (`S/stlgate.log`). Both rebased ready to land: `agent/look-stl-ready`; note lines `S/notes-ready.txt`.
6. **EXPORT-OF-A-HUGE-BODY-RUNS-TEN-MINUTES**: `agent/look-huge-export` c710251bcf, not built yet. The body holds no solid, only one open face: every format names it now; over 1 km no finer than 1 cm a kilometre.
   Next: `S/huge/h2.sh` on ymini2, ticket text `S/huge/ticket-add.txt`.
7. **Smooth surfaces**: `agent/look-smooth-3` cb28c290c5 (S/next), checks green. Left: 82dc181e and 242a83fe timed quietly, turns4, the joints' real counts, slow picks,
   the pick matrix, gate. 269c06e4 (folded view 113, was 73) goes to the lead with the final numbers.
8. ASM-HANDLE-FIELD-OFF-VIEW (waits for live2), MESH-FOLDED-LOFT-CORNER (after core-step), thin torus, loose edge, foam, slow frame: whenever the rest waits.

## Orders that stay
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing: icon reviewer (5e628222), then me at 200 %.
- Never loosen a test, a limit, the smoothness or the "boundary node off the surface" check.
- vibe2: one job of mine at a time, 12 GB free first, stop below 8 GB; builds without the slot, runs in it. spark: through its queue, nothing private,
  never the gate. Macs: only `~/noshape-host`, one ticket each, 40 min at most.
- Private: goggles, patchy-surface, the dock, the 893 bodies, the ESP32 board: mode-700 copies on vibe2 or here, deleted when done. Numbers only in tickets.
- Exit 143 on vibe2 is a run ended from outside, not a red.

## To delete when its work is landed
S/loft and vibe2 `look-keep/{loft,esp32,seam}`, `look-keep/bodies/{board*,run-fold}`, spark `~/agents/look-loose`, vibe2 `~/agents/{thinland-gate,look-near-base,look-near-gate}`,
branches `agent/look-stack-pre*`, `agent/look-smooth-fold*`. S/groove's picture for the lead stays until the fix is released.
