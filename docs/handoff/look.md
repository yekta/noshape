# look: handoff (2027-01-02, 15:10 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate. Detached runs are systemd units `look-*`.

## In flight, in the lead's order
1. **Landed for 0.4.130 (2 January 15:06, ddc48e2de4)**: the matching of parts on Update..., files of the same name, split documents, the Dissolve, the pattern axis; notes are in the draft. qa runs patsub.py,
   family.sh, lvl.py and the Dissolve scripts on the green build. Ours until live answers: REQUESTS J8 to J15, DS1 to DS5, PO1 to PO5, qa's US1.
2. **Six commits for 3 January 16:57 or later**: `agent/look-jan3f` (S/thinland, on 1, one commit each, tickets ticked): IGES names, the handle's field in the view, the Fastened with a hinge,
   STEP / Parasolid with subassemblies, Allow faulty parts, the huge export. `agent/look-all3` (S/thinland-gate) is the same tree, which the runs take. Green on ymini2: kernel, assembly, both
   studios, app-core, clippy. Still: each fault put back (`zz_r/red.sh`, "SMF red"), the Linux program (`S/cli3-wait.sh`, when vibe2 has 16 GB) -> `S/keep/noshape-cli-jan3`, then
   `S/jan3chk-go.sh`: qa's hand4, expnest, patsub, family, and 287 saved assemblies before and after (`S/jan3-solve.txt`; skasm: look at Slider, Cylindrical, Planar mates facing the other way);
   pictures of the field (`S/fld`, "SMF field"); the crossing check's time on large files. Tell bool and the lead before the faulty parts land, design after. Rebase on main when 1 is there.
3. **New-look stack**: `agent/look-stack` (S/stackland), 30 commits on main. All interface tests, clippy and the Classic pictures are green on ymini but the two ball tests, whose measure was too strict;
   repeat with a red run on ymini (`S/stk22.log`, "24"); the pictures' limits on spark (`S/s22.log`). Then app build, whole-app Classic comparison, land.sh. Classic faults it cures must be named in the report. On top, never built: `agent/look-asm-prefs`
   (ASM-IGNORES-GRAPHICS-PREFERENCES; compare Classic's hover matrix and a frame's time without a graphics card).
4. **ASM-GROUP-ABOVE-LEAVES-A-LOOSE-SUBASSEMBLYS-PARTS**: after live's PO4; tell skasm the functions first (its second Group: branch skasm-secondgroup, `prepare_inner`).
5. IMPORT-PARASOLID-LOSES-SUBASSEMBLIES: after live's XA.
6. On this machine: one lane, every program through `S/capped/` (4 GB each), nothing in /tmp. vibe2 under 4 GB free: touch ~/land/hold and tell the lead.
7. **Smooth surfaces**: `agent/look-smooth-3` cb28c290c5 (S/next), checks green. Left: 82dc181e and 242a83fe timed quietly, turns4, the joints' real counts, slow picks,
   the pick matrix, gate. 269c06e4 (folded view 113, was 73) goes to the lead with the final numbers.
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
