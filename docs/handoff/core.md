# Core modelling (agent "core"): current state
NOW (12-23 17:22 UTC). Older notes, all of them: docs/handoff/archive/core.md (top = newest).

ORDER (lead 12-23 17:22): 1) read the blend's two checks; 2) squash into blend, Loft 3 and the variance test, rebase once bd591661 is on
main, crate tests + clippy, g++-13 on vibe2 after 18:20, land; 3) qa's P3s. Report only lands and blockers; end the turn at 180k.
A land that fails comes first.

## In flight
Worktree: core-boundary-back (branch core-blend2). LANDED 12-23 17:19 and cleaned up: bd591661 = ce7d2ce9f3 (the revert + patches.py),
f9bf0984 = 8389c652 (Transform oracle), 339772c9 = 69f29d8e (Fillet 8, 156 -> 83 ms).

THE BLEND (core-blend2, pushed as parked/core-blend2, squashed to three commits and rebased on main: Loft 3, variance test, blend; tickets edited). Code final.
- op_coons_held takes old_blend, set where the studio has legacy_revolve_edge_directions: there every patch is v0.4.110's (ruling 56d09ae12a).
- Cause of singularities' 986 mm2: our Split fits its cut edges in pieces that meet in tangents only, so they bend off their own support.
  Fix in features.cpp: smooth_side (such an edge as one degree-7 spline) and off_support (a corner's change the curve's own error explains
  gives way over the whole side). Harness: 965.0 mm2, live 964.1.
- patches.py doesn't see a patch that no longer joins its neighbour; parity and shapes.py do (edge counts).
- CHECKS: spark .lo.sh (the two T2 document tests), ymini .my.sh (crate tests + clippy on the rebased branch), ymini2 .fin.sh KEEP (parity,
  shapes, patches, feature times). Wanted: singularities #13 with 10 edges, #14 Thicken as before (25 edges, 13821 mm2), patches.py 0 WORSE,
  0 lost, 0 slower.
- THEN: .g13.sh (vibe2, after 18:20), land, one line to the lead; remove ymini2 and ymini tmp/core-s4.

## Next
1. IMPELLER-38-OLDER-SAVE: the older copy was saved before scope rule 23 (its tube is one face) and one saved pick is a smooth seam.
2. BRITATAP-FILL-VOLUME: needs live's rule for a held side's cross derivative; what is known is in the archive ("FOLLOW-UP, live's rule").
3. BOUNDARY-HELD-FREE-RIM: waits for live2's STEPs (REQUESTS 12-23, BOUNDARY-FREE-RIM).
4. Fill's layout: ticket FILL-G0-LAYOUT, parked/core-fillg0, core-scratch/fill/NOTES-1221.md.
5. The older list (fillet speed on the impeller, valve's prism_until, SHELL-SLOW's tail, frames of cones and spheres): archive, "Next, in order".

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
- TRAP: a script that swaps a source file on a host and puts it back must `touch` it, or cargo doesn't rebuild.
- Private documents: mode-700 copies on vibe2 only, deleted after.
