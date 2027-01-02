# look: handoff (2027-01-02, 13:34 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate. Detached runs are systemd units `look-*`.

## In flight, in the lead's order
1. **Five commits for 0.4.130** (`agent/look-130`, S/thinland; queued 13:33 as c40480f9, log `S/land130.log`): the matching of parts on Update... with its saved list, files of
   the same name, split documents, the Dissolve, the pattern axis. Checked: tests, a red run for each cure, clippy (ymini2, `S/smf.log` "SMF asm2"); qa's patsub.py 32 of 32,
   family.sh 0 BAD, 30 documents saved by the older program and 420 others (3,737 places) unmoved. Program `S/keep/noshape-cli-130b`. Each one's line for the notes is in
   `S/notes-ready.txt`: into v0.4.130.draft.md with the sha as it lands. Ours until live answers: REQUESTS J8 to J15, DS1 to DS4, PO1 to PO5, qa's US1.
2. **EXPORT-OF-AN-ASSEMBLY-LOSES-ITS-SUBASSEMBLIES**: `agent/look-export-levels` (S/thinland-gate, on top of 1). STEP and Parasolid as Onshape's own files (each placed
   subassembly a product "Sub <1>"); IGES stays flat (live's IGES not known). g++-13 fine; waits for ymini2 (`zz_l/levels.sh`, "SMF levels"); then rebase, qa's expnest.py.
3. **New-look stack**: `agent/look-stack` (S/stackland), 30 commits on main. All faults found on a fast Mac mended; the full interface tests repeat on ymini (`S/stk22.log`, "23");
   the pictures' limits on spark (`S/s22.log`). Then app build, whole-app Classic comparison, land.sh. Classic faults it cures must be named in the report.
4. IMPORT-ALLOW-FAULTY-PARTS: `agent/look-faulty-new`, on top of 1 (core's note /root/core-scratch/off/faulty/NOTE-look.md; its crossing check made quicker); g++-13 fine, tests on ymini2 after 2 ("SMF faulty", `S/faulty-go.sh`). Still: time on large files, tell bool and the lead before it lands.
5. Found, ticket in `S/group-above-ticket.md` (lands with this file): a Group above doesn't hold a loose subassembly's parts (live asked, PO4).
6. **EXPORT-OF-A-HUGE-BODY-RUNS-TEN-MINUTES**: `agent/look-huge-new` (on top of 1), not built yet. The body holds no solid, only one open face: every format names it now; over 1 km no finer than 1 cm a kilometre.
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
