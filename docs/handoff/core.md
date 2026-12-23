# Core modelling (agent "core"): current state
NOW (12-23 21:31 UTC). Older notes, all of them: docs/handoff/archive/core.md (top = newest).

ORDER (lead 12-23 21:08): 1. the user's dock (three fillets), 2. WORKSHOP-PIPE-BSURF-RELAXED (measured, ticked in core-dip), 3. BOUNDARY-HELD-
FREE-RIM, then FILL-G0-LAYOUT. BRITATAP-FILL-VOLUME stays parked. Report only lands and blockers; end the turn at 180k. Lead 21:32: every
tool's output goes to a file, at most 40 lines of it printed. A land that fails comes first.

The half disc fillet is on main (362d51edcd, 21:13); worktree, copies and branches removed.

## In flight
1. THE USER'S DOCK (Rib Dip R 1, Rib Dip R Dizi, Halka Dip R, tabs A and C): worktree core-dip, one commit, NOT PUSHED, NOT QUEUED.
   CAUSE: the three pick only the four corner faces of a groove round the block, and our rule was that picked faces' edges aren't propagated
   (from one document, live 2202), so the straight floors were left out: "Adjoining edge not filleted." Live does propagate them (live2,
   fillet-face-chain-1223: one corner face of a block, propagation on: whole outline, 26 faces, 7730.387 mm3; off: that same error).
   FIX: crates/model-core/src/regen/features/detail.rs `picked_faces_chain`: on over tangent edges that share a face (cf-surface-pattern's
   ellipse still stops, its next edges lie between other faces). Tests in crates/model/tests/features_a.rs: a_grooves_corner_faces_round_the_
   whole_groove, a_picked_corner_face_rounds_the_whole_outline.
   GREEN: model-core 165, model 859, clippy; private copies on vibe2 (deleted since): all 7 tabs of the dock and its AppleWatchDock copy without
   an error, hat8, hat15, hat15b, macmini-m6, rack, rack2 the same as in v0.4.111.
   RUNNING: .fin3.sh on ymini2 (main against the fix: parity, shapes.py, feature_times), log core-scratch/dip-fin.log.
   NEXT: read that log (252 documents; no Ok -> Error; a changed shape only where faces alone are picked, then against live), rebase, doubled
   tickets, land.sh, one line to the lead. Asked live2 (REQUESTS 21:13, FILLET-FACE-CHAIN 2): the same with a flat face picked.
2. IMPELLER-47-SPEED, first step: worktree core-i47 (parked/core-i47), QUEUED as 13aaf5a9, in a batch of 3 since 21:13. Once landed: remove
   worktree, copies (core-scratch/rmwt.sh on spark vibe2 ymini ymini2) and branches; then tmp/core-s4 on ymini and ymini2, but only when 1's run
   is done: tmp/core-dip/q252 links into it. The ticket stays open (aim under 1 s; left: the B-rep Boolean, bool's).
3. BOUNDARY-HELD-FREE-RIM: worktree core-rim, one commit, NOT PUSHED. A free quarter circle is a quintic with one simple knot in the middle
   (features.cpp `arc_spans`, `third_pole` in op_coons_held): lower rim free 804.94 (live 804.913), both free 801.77 (801.715). RUNNING: kernel
   tests, clippy and a release CLI on ymini (.k.sh, log core-scratch/rim-k.log), g++-13 on vibe2 (rim-g13.log, "build 0" = green). NEXT:
   patches.py, v0.4.111's CLI against it, over both saves; full parity; land. STILL OPEN: only the upper rim free, 794.27 for 800.175; what is
   known stands in the ticket (in that commit), the 15 s harness is core-scratch/rim (go.sh, x.py, n.py, r.py).

## Known
- BRITATAP-FILL-VOLUME is parked: every order of the side's knots tried, and the tangential part at the collocation points against r.N, the
  turn of N and |D|: none is live's rule (core-scratch/bsurf/NOTE.txt, end). Inside live's band.
- CHAMFER-FAIL-RETRIES: cli-draft-hang's Chamfer 3 now takes 225 ms (3 op_chamfer 91 ms, of it retries 59; a Boolean 53, two lofts 43). Skipping
  the retries of a too wide chamfer would save 60 ms at most and could lose one that builds: worth little.
- c2-surf-workshop-pipe: Fill end's missing vertex is the smooth tip of the inner revolved face, not the Fill (asked live2, REVOLVE-POLE-VERTEX).

## Next
1. FILL-G0-LAYOUT (P2; parked/core-fillg0, core-scratch/fill/NOTES-1221.md). The older list: archive, "Next, in order".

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
- Dumps: NOSHAPE_DUMP_OPS=<dir>; replay with NOSHAPE_REPLAY=<dir>/<name> and kernel crash_inputs::replay_one. Profile: NOSHAPE_KERNEL_PROFILE=1
  (core-scratch/prof.py <cli> <doc> <log>: every feature over 40 ms).
- TRAP: the Macs' cleanup takes tmp folders idle for a day: a check script must count its documents first.
- TRAP: a script that swaps a source file on a host and puts it back must `touch` it, or cargo doesn't rebuild.
- Private documents: mode-700 copies on vibe2 only, deleted after.
