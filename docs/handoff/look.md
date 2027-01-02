# look: handoff (2027-01-02, 16:40 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate. Detached runs are systemd units `look-*`.

## In flight, in the lead's order
1. **Landed for 0.4.130 (2 January 15:06, ddc48e2de4)**: the matching of parts on Update..., files of the same name, split documents, the Dissolve, the pattern axis; notes are in the draft. qa runs patsub.py,
   family.sh, lvl.py and the Dissolve scripts on the green build. Ours until live answers: REQUESTS J8 to J15, DS1 to DS5, PO1 to PO5, qa's US1.
2. **Six commits for 3 January (queue after 05:00 UTC, two lots)**: `agent/look-jan3f` (S/thinland): IGES names, the handle's field in the view, the Fastened with a hinge, STEP / Parasolid with
   subassemblies, Allow faulty parts, the huge export, and fixups (the hinge's `carried_far`: a part alone on a hinge goes along as it stands; the crossing check rewritten, margin 20 um: 0.7 s for NIST's
   40 parts, only the made-up faulty parts flagged of 101 public files). Lot 1 `agent/look-jan3-hinge`, lot 2 `agent/look-jan3-five`: fold the fixups in first. Runs: `S/fault2-go.sh` ("SMF faulty", ymini2).
   Then: g++-13, the final program (`S/cli3-go.sh`), the 287 assemblies (`S/solve2-go.sh`), the imports (`/root/keep/look/imports-keep/run.sh`), 871 STEP files (`S/crossall-go.sh`), qa's STEP imports
   with the switch on and off. Live answers FU1..FU3 (does Update... warn of faulty parts). Tell bool and the lead before the faulty parts land, design after.
3. **New-look stack**: `agent/look-stack` (S/stackland), 31 commits on main. Green in both looks; the assembly's ball test didn't fail with the fault and has a new state for it ("S20 as25", "red25as",
   ymini; uncommitted until red). vibe2: `S/v2-go.sh` ("S20 v2"), with the whole app in Classic. Then land.sh, design, pictures. Classic faults it cures must be named in the report. On top, never built:
   `agent/look-asm-prefs` (ASM-IGNORES-GRAPHICS-PREFERENCES; compare Classic's hover matrix and a frame's time without a graphics card).
4. **ASM-GROUP-ABOVE-LEAVES-A-LOOSE-SUBASSEMBLYS-PARTS**: after live's PO4; tell skasm the functions first (its second Group: branch skasm-secondgroup, `prepare_inner`).
5. IMPORT-PARASOLID-LOSES-SUBASSEMBLIES: after live's XA.
6. On this machine: one lane, every program through `S/capped/` (4 GB each), nothing in /tmp. vibe2 under 4 GB free: touch ~/land/hold and tell the lead.
7. **Smooth surfaces**: `agent/look-smooth-3` (13 commits on main of 2 January). Over the limit: the impeller's pick (1.84 -> 2.24 s) and perhaps a draft face (0.18 -> 0.33). Times on vibe2 only after 01:00 UTC,
   alone (`S/two-go.sh` from the smooth branch in S/next; a timer writes "SMF wake"). Left: turns4, the joints' real counts, the pick matrix, gate.
   **Exports' part of it**: `agent/look-stl-inner` (S/next): a curved face with an edge ending inside it (STL-OPEN-BIG-FACE, Part 1); with the older mesh proofs on ymini ("SMF inner").
8. MESH-FOLDED-LOFT-CORNER (after core-step), thin torus, loose edge, foam, slow frame: whenever the rest waits.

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
