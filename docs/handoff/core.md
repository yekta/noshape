# Core modelling (agent "core"): current state
NOW (12-23 19:28 UTC). Older notes, all of them: docs/handoff/archive/core.md (top = newest).

ORDER (lead 12-23 17:22 and 17:47): land the blend, Loft 3 and the variance test; the older impeller's Fillet 38; then the P3s. Report only
lands and blockers; end the turn at 180k. A land that fails comes first.

## In flight
1. THE BLEND, LOFT 3, VARIANCE TEST: worktree core-boundary-back (branch core-blend2, parked/core-blend2), QUEUED as 7e51ff59, in the queue's
   tests since 19:05. All checks were green (kernel 761, model-core 165, model-data 136, model 857, clippy, g++-13, parity, shapes, patches.py,
   times). ONCE LANDED: one line to the lead; remove the worktree, its copies (spark vibe2 ymini ymini2: core-scratch/rmwt.sh) and
   parked/core-blend2.
2. HALF DISC FILLET: worktree core-i38 (95dcb562ae, parked/core-i38). With Allow edge overflow off, `overflows` in detail.rs measured a face
   at its corners only, so a half disc's straight edge failed "Failed to fillet selections."; now its edges' middles count.
   GREEN: the new test (fails without the fix), model-core 165, model 857, clippy, parity 0 differences (custom ids and times left out).
   RUNNING on ymini2: .fin2.sh (shapes.py and feature_times.py, main BA against BN over q252). The first try measured nothing (q252 had
   been pruned; copied again from ymini). Want "252 documents" (250 at least), 0 lost, 0 slower, each difference explained.
   THEN: rebase on main with the blend in it, `python3 /root/core-scratch/tick2.py` (prints 2: closes IMPELLER-38-OLDER-SAVE and
   IMPELLER-FILLET-ANSAUG-ERROR), look for doubled tickets, amend, land. No g++-13 (no C++).
3. After both: remove tmp/core-s4 on ymini2 and ymini, core-i38 and its copies.

## Known
- IMPELLER-38-OLDER-SAVE is no fault of the regeneration: the file imported on 12-16 holds 9 of the fillet's 11 picks, one on a smooth seam,
  one on nothing. The parity copy and a fresh import build it. My builder for the one-face tube is dropped (core-scratch/i38-halves.patch).
- BRITATAP-FILL-VOLUME is parked: every order of the side's knots tried, none is live's rule (core-scratch/bsurf/NOTE.txt, end).

## Next
1. Tickets that look fixed, check then tick (core-scratch/tick2.txt): SPEED-SUPPRESS-STALL-CHAMFER6 (c54de0ad17), WORKSHOP-PIPE-BSURF-RELAXED
   (BSURF_RELAXED in surfaces.rs), DOCK-SMOOTH-FILLET-FAILS (5d449aec01; private document, ask qa's compat).
2. BOUNDARY-HELD-FREE-RIM: waits for live2's STEPs (REQUESTS 12-23, BOUNDARY-FREE-RIM).
3. CHAMFER-FAIL-RETRIES (P2; cli-draft-hang's Chamfer 3 fails after 4 op_chamfer calls), IMPELLER-47-SPEED (P2).
4. Fill's layout: ticket FILL-G0-LAYOUT, parked/core-fillg0, core-scratch/fill/NOTES-1221.md. The older list: archive, "Next, in order".

## Waiting on others
- c2-config-parts-standoffs Revolve 1 and c2-sm-rocker-enclosure-body: sketch translation (skasm).
- asm-bjr-config: Kerf Compensation 1's input (dx), Extrude 55 (bool). c2-hunting-knife f24: refetch 15-24 (live).

## How to run
- Ids: /root/lead-scratch/roster.md only. Hosts and limits: DECISIONS 7cb755fa3f, 33f87ca19e.
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host.
- Gates: model-core only: full Mac parity + model-core --lib + model --test all (f1bedcbd58). Fillet builders: also kernel tests, g++-13,
  shapes.py (096f115deb). Surface builders: patches.py over both saves. build.cpp, boolean.cpp, shell, crates/brep: bool's gate.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`;
  NOSHAPE_PARITY_SAVE=<dir> keeps the document. A T2 test "passing" in 0.00 s didn't find its models.
- Dumps: NOSHAPE_DUMP_OPS=<dir>; replay with NOSHAPE_REPLAY=<dir>/<name> and kernel crash_inputs::replay_one. Profile: NOSHAPE_KERNEL_PROFILE=1.
- TRAP: the Macs' cleanup takes tmp folders idle for a day: a check script must count its documents first.
- TRAP: a script that swaps a source file on a host and puts it back must `touch` it, or cargo doesn't rebuild.
- Private documents: mode-700 copies on vibe2 only, deleted after.
