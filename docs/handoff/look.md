# look: handoff (2027-01-02, 10:49 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate. Detached runs are systemd units `look-*`.

## In flight, in the lead's order
1. **New-look stack**: `agent/look-stack` 36bb0e1a1c (S/stackland), 26 commits on a7add503db. The three picture tests the queue blamed are mended. Classic pictures test
   (17 scenes) green on ymini. Waiting: full interface tests in both looks on ymini (`S/stk22.log`), trace and the pictures' limits on spark (turn ~10:30, `S/s22.log`).
   Then rebase on psui-updclean (`release_dialog.rs`), whole-app Classic comparison, app build, land.sh. Classic faults it cures must be named in the report.
2. **P0 IMPORT-UPDATE-MIXES-UP-AN-ASSEMBLY**: queued as 0b22a009 (10:37), for today's release if it lands by 14:00 UTC. qa's family.sh, twice.py and samename.py run by themselves with a program of exactly
   that commit (`S/smf.log`, "SMF family", "SMF twice", "SMF samename"): send the lead and qa the result. Its corrected test and clippy wait on ymini2 ("SMF asm2").
3. **The next Import changes** (S/thinland, `agent/look-import-file-tab` on `agent/look-import-parts` on 2), one commit each, for 0.4.130: IMPORT-UPDATE-PARTS-BY-PLACE (agreed with core: Import keeps its own list,
   `importedParts`; waits for live2's J8 to J14), ..-HITS-ANOTHER-FILE-OF-THE-SAME-NAME (f10a726245: an Import keeps its file tab, `fileTab`), IMPORT-UPDATE-IN-A-SPLIT-DOCUMENT (5390f1596f). All tested in the same
   ymini2 run. Plan: /root/lead-scratch/relay/import-update-parts-0102.md. Then IMPORT-ALLOW-FAULTY-PARTS (core's note /root/core-scratch/off/faulty/NOTE-look.md).
4. **Grooved board face**: queued as 11e4944b (10:41), gate clean. Both note lines are in v0.4.129.draft.md, marked "ONLY IF IT LANDS".
5. **STL-EXPORT-SLOW-PART-NO-GAIN**: 446066b904 on 4 (rebase again once 4 is on main), gate: only its crate tests left (`S/stlgate.log`). Both rebased ready to land: `agent/look-stl-ready`; note lines `S/notes-ready.txt`.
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
