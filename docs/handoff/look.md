# look: handoff (2027-01-02, 12:30 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate, S/stl-alone. Detached runs are systemd units `look-*`.

## In flight, in the lead's order
1. **New-look stack**: `agent/look-stack` 806493c03f (S/stackland), 27 commits, rebased on psui-updclean. The three picture tests the queue blamed are mended. Classic pictures test
   (17 scenes) green on ymini. Running: part b of the full interface tests on ymini (`S/stk22.log`), then part a again; trace and the pictures' limits on spark (`S/s22.log`).
   Then whole-app Classic comparison, app build, land.sh. Classic faults it cures must be named in the report.
2. **P0 IMPORT-UPDATE-MIXES-UP-AN-ASSEMBLY**: queued as bb559f7f (11:36; 0b22a009 was red by its own test, IGES names an assembly after its file), for today's release if it lands by 14:00 UTC. When it has landed: tell the
   lead and qa, take the mark off its line in v0.4.129.draft.md.
3. **P0 DISSOLVE-FORGETS-WHERE-THE-SUBASSEMBLY-STOOD** (for 0.4.130): `agent/look-dissolve` (S/thinland), own commit on main. qa's six scripts and 29 cases right in a debug program; test, red runs, clippy first in the ymini2 ticket
   "asm3" (`S/smf.log`, "SMF asm2 dissolve …"). Ours until live answers (REQUESTS DS1 to DS4): a mate to the moved subassembly's origin comes suppressed, a circular pattern about it is let go.
4. **The next Import changes**, one commit each, for 0.4.130, in the queue by 00:30 UTC: `agent/look-import-parts` (matching and list; waits for live2's J8 to J15), then `agent/look-import-file-tab` (two files of the same name, split
   documents). qa's checks all right; tests, red runs and clippy in the same "asm3". `agent/look-next130` is all of it with Dissolve. Then IMPORT-ALLOW-FAULTY-PARTS: `agent/look-faulty` (core's note
   /root/core-scratch/off/faulty/NOTE-look.md; its crossing check made quicker, not built).
5. **Grooved board face**: on main as b375aa5e. **STL-EXPORT-SLOW-PART-NO-GAIN**: gate passed, queued as e9fce221 (12:09) from S/stl-alone (remove that worktree once landed); note line in `S/notes-ready.txt`.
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
