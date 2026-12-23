# Core modelling (agent "core"): current state
NOW (12-23 20:51 UTC). Older notes, all of them: docs/handoff/archive/core.md (top = newest).

ORDER (lead 12-23 19:42): land the half disc fillet with both impeller tickets; BRITATAP-FILL-VOLUME, then BOUNDARY-HELD-FREE-RIM once
live2's STEPs are there; clean up what has landed. Report only lands and blockers; end the turn at 180k. A land that fails comes first.

The blend, Loft 3 and the variance test are on main (54a6c461b0, 19:48); worktree, copies and branches removed.

## In flight
1. HALF DISC FILLET: worktree core-i38 (parked/core-i38), QUEUED as 5875a2f9, in the queue's tests since 20:21. Closes IMPELLER-38-OLDER-SAVE
   and IMPELLER-FILLET-ANSAUG-ERROR. ONCE LANDED: remove the worktree, its copies (core-scratch/rmwt.sh on spark vibe2 ymini ymini2) and branches.
2. IMPELLER-47-SPEED, first step: worktree core-i47 (parked/core-i47, one commit on core-i38's old one). c2-impeller-loft's Fillet Bohrungssitz
   Ansaugflasch 1,475 -> 1,235 ms: the rolled ball's walk (geom.cpp foot_near, walk_to_foot) stops at the surface's end, the bosses' cuts run
   side by side (blend_section.rs). GREEN: parity 0 differences, shapes 0 over 252 documents, times 0 slower, kernel 757, model-core 165,
   model-data 136, model 857, clippy. OPEN: g++-13 on vibe2 (.g13.sh, "build 0" = green; started 20:44).
   THEN, with 1 on main: `git rebase --onto origin/main core-i38`-style (only its own commit), doubled tickets, land. It also closes
   DOCK-SMOOTH-FILLET-FAILS (checked in v0.4.111 on private copies, deleted since). The ticket stays open: aim under 1 s; left are the fuse of 7
   tools (304 ms) and the cut of 4 pockets (330 ms), the B-rep Boolean's (bool's speed work), unify 93.
3. After both: remove tmp/core-s4 on ymini2 and ymini.

## Known
- BRITATAP-FILL-VOLUME is parked: every order of the side's knots tried, and the tangential part at the collocation points against r.N, the
  turn of N and |D|: none is live's rule (core-scratch/bsurf/NOTE.txt, end). Inside live's band.
- CHAMFER-FAIL-RETRIES: cli-draft-hang's Chamfer 3 now takes 225 ms (3 op_chamfer 91 ms, of it retries 59; a Boolean 53, two lofts 43). Skipping
  the retries of a too wide chamfer would save 60 ms at most and could lose one that builds: worth little.
- The user's dock: Rib Dip R 1, Rib Dip R Dizi and Halka Dip R say "Adjoining edge not filleted." on tabs A and C, in every release since
  v0.4.43 (tab B's build). Not known whether Onshape says so too.

## Next
1. BOUNDARY-HELD-FREE-RIM: waits for live2's STEPs (REQUESTS 12-23, BOUNDARY-FREE-RIM; none at 20:50).
2. WORKSHOP-PIPE-BSURF-RELAXED: the INFO is in surfaces.rs (BSURF_RELAXED); measure the pipe's Top and Bottom on main with the blend, then tick.
3. FILL-G0-LAYOUT (P2; parked/core-fillg0, core-scratch/fill/NOTES-1221.md). The older list: archive, "Next, in order".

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
