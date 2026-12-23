# core: state

Rewritten 22:24 UTC (replaces the handoff of 21:31).

## In flight
1. DOCK FIX (a fillet of picked faces runs on along their tangent edges): QUEUED 21:56 as 460e2908, alone in its batch. All checks green: parity
   0 differences over 235 models, shapes 0 of 252 documents, timings, tests, private copies. The lead has the release-notes line; it should be on
   main by 01:00 for the 05:00 release. Once on main: remove worktree core-dip, its copies (core-scratch/rmwt.sh on spark vibe2 ymini ymini2),
   branches core-dip and parked/core-dip, then ymini2's tmp/core-dip. KEEP ymini2's
   tmp/core-s4/q252 and old252: the one set of the 252 check documents and the 127 older saves (BA, BN, cf, I47, shp there can go).
   - In worktree core-dip, a second commit (pushed: parked/core-dip), not queued: a_picked_corner_face_rounds_the_whole_outline (crates/model/tests/features_a.rs) also checks live's
     flat side (FILLET-FACE-CHAIN 2): propagation on 26 faces, 7730.387 mm3; off 12 faces, 7859.564. RUNNING on spark (.fl.sh, log
     core-scratch/fl.log). Green: land it as its own small commit. Red: tell the lead at once (before the release), then fix it.
2. FREE RIMS (BOUNDARY-HELD-FREE-RIM): QUEUED (by 22:23) as 14e23f85 with nine old speed tickets ticked. All green: parity 0, patches.py 0 of 57
   worse on both saves, shapes 0, kernel tests, g++-13. Once on main: remove core-rim, its copies and branches. ymini's tmp/core-rim is deleted, bool has its copies.
3. SPEED against v0.4.111 is bool's (22:24): cli-shell-gpf Shell 3 is Shell S2's, its shell2c is being gated; cli-suppress-stall Chamfer 6
   ends in the same "Distance of chamfer on face too large" (0.46 -> 1.45 s): the six-tool cut comes back invalid and seems to be retried with
   three fuzzy tolerances. bool decides by 00:30. If the cause is in the chamfer code, it comes back to me and goes FIRST.

## Next
1. FILL-G0-LAYOUT (P2; branch core-fillg0 / parked on origin, core-scratch/fill/NOTES-1221.md). live2's FILL-UV-1D (live/core/fill-uv-1d-1223):
   arcs give live's exact cylinder (ours too: cylinder_fill), so no layout; live2 runs spline profiles next (SA20, SB35, SC40): read u(x) there.
2. BOUNDARY-HELD-FREE-RIM's rest (P3): only the upper rim free, 794.27 for 800.175 (what is known: the ticket; harness core-scratch/rim).
3. MOVE-FACE-EXTEND: only seen on live2's synthetic loft; the impeller's Move face 2 fits live's rule already. After the Fill.
4. IMPELLER-47-SPEED (aim under 1 s; the rest is bool's Boolean). The impeller is the only parity document 100 ms and 2x over live.

## Known
- BRITATAP-FILL-VOLUME is parked, inside live's band (core-scratch/bsurf/NOTE.txt, end).
- CHAMFER-FAIL-RETRIES: skipping a too wide chamfer's retries would save 60 ms at most and could lose one that builds.
- c2-surf-workshop-pipe: Fill end's missing vertex is the smooth tip of the inner revolved face, not the Fill (REVOLVE-POLE-VERTEX, live2).
- core-scratch/ncmp.sh <tmp folder> (over ssh, bash -s) compares two parity runs' lines, times and random ids taken out. .fin3.sh and .fin4.sh
  never write BA/n, so their own diff line fails: use ncmp.sh.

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
