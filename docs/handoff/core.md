# core: state

Rewritten 15:28 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Lead 15:1x: rail edge (shapes, times, land), then the tight corner, then FILL-G0-LAYOUT; ymini2 only after 16:30 (a P0 of the release has it);
builds on spark or ymini, nothing heavy on vibe. A finding of qa on the release comes before everything.

## Runs going on by themselves (local background tasks: after a restart check them with ps here and on the host)
- Nothing of mine runs on vibe2.
- ymini: core-tight5 .t1y.sh, /tmp/core-ti.log (one tool per chain, commit "one tool per chain"); an older state waits on spark (/tmp/core-tis.log).
- ymini2: core-gaparc .chk.sh GP, /tmp/core-chk.log, then .pick.sh GP 0/2 and 1/2, /tmp/core-pick0.log, /tmp/core-pick1.log. Its local task may be
  stopped at its two-hour limit: count what the logs hold.
- .ft2.sh (feature times of the guarded dock build) was stopped at its limit with nothing measured; not started again, the check changes.

## In flight (three worktrees)
0. FOUND 16:22, before anything of 1 or 2 lands: the check that turns the fast way away on the private dock's tab C is every_face_stays. The kernel
   profile of the guarded release CLI (vibe2): blend.exact_first 181 ms for Rib Round 1 and 191 ms for Rib Round Dizi, so chains_end_square passes and
   the round is built, then dropped because a face of the part is gone. After it OCCT's retries take 897 / 1,383 ms, and in the end the same tools
   build the round anyway (blend.slivers.by_tools, 149 / 256 ms), which has no such check. Whether the two results are the same is NOT CHECKED.
   The check came for the kernel test chamfer_then_fillets_shell_like_onshape (shell.rs), where OCCT's later retries are right and the tools are not.
   PROVEN 16:38 (vibe2, the same build, in turns, 3 each): Rib Round 1 on tab C 1,330-1,889 ms with the check, 358-381 without it; the
   end check (chains_end_square) changes nothing there. The faces it misses on tab C (r 0.4 mm): two flat rings of 97.71 mm2, one with one long side
   picked (245.5 of 489.3 mm of rim), one with both: so each about 0.4 mm wide, as wide as the radius.
   Without the check one kernel test of 762 fails: blend::overlapping_rounds_of_a_narrow_rib_are_their_common (r 0.72 on both edges of a 1.2 mm rib:
   the rounds overlap). The faces it misses in all kernel tests: 40 x 4 mm, both long edges, r 2.5; that rib; 40 x 20 mm, one edge, r 50 (twice). So
   every one there is narrower than its rounds' reach.
   SAME SHAPES (16:43, vibe2, /tmp/core-same.log, core-scratch/dk/same.sh): the private dock with the check against without it: 0 of 416 features
   differ, 584 bodies. So on tab C the check throws away a right round.
   HOW TO NARROW IT (not written yet): in every_face_stays let a lost face through only if it is flat and the setbacks of its picked edges fit in its
   width; drop the result otherwise (rounds that overlap, one round wider than the face). Setback of an edge: r tan(half the angle between its two
   faces' normals). Across the face, setbacks of opposite picked sides add up; tolerance about 1e-6 of r, as r = width must pass.
   STILL TO MEASURE FIRST, NOT DONE: tab C's second ring, both sides picked: its real width (area over half the rim gives only about 0.4 mm), the angle
   at each picked edge, whether each is convex or concave. If its setbacks add up to more than the width, this rule drops tab C again and needs
   another form (a convex and a concave round on one face, for example). Print them in core-dockland's diagnosis on vibe2 (.why.sh).
   Then: narrow rib test green, all kernel and model tests, GCC 13, parity, shapes and feature times (ymini2), tabs A and C against v0.4.111 on vibe2
   (Rib Round Dizi too: it was not in the timing above).
   core-dockland's features.cpp holds the UNCOMMITTED diagnosis (prints and NOSHAPE_T_* switches; copy: core-scratch/dk/why-diag.patch): never commit
   it, `git checkout crates/kernel/cpp/features.cpp` first. Core-dockspeed and core-tight5 contain the same check.
1. DOCK-RIB-ROUND-SPEED alone: core-dockland (parked/core-dockland, one WIP commit on 7cca160432, merges cleanly with main). No bool gate.
   Green: GCC 13; parity equal to main; shapes 0 of 3118 features differ (195 documents); feature times half 0/2 (98 documents, 0 slower but
   c2-lora-enclosure-ribs' Ribs once, scatter); all kernel, model-core and model tests (run on core-gaparc, whose C++ is the same).
   LEFT: .ft2.sh on ymini2, starts by itself at 16:31 (/tmp/core-ft2.log: half 1/2, the ribs again, everything against v0.4.111);
   the private dock's times (.vb.sh on vibe2, /tmp/core-vb.log, waits for the build slot). Then ticket [x], commit message, rebase, land; afterwards
   delete vibe2 ~/tmp/core/dk and here core-scratch/dk/priv.
2. core-gaparc, branch core-dockspeed = c5fed74f30 (parked/core-dockspeed): the dock's change, and
   a. RAIL-EDGE-FILLET-ALONE at 1 mm: as live, propagation off and on (one new face 2.1372 mm2). A ball that rolls round (over 60 degrees) and off the
      part cuts its whole round with the general tools (blend_section.rs: Left, rolled_off). 0.1 mm is wrong but Ok (OCCT's round is taken first):
      own ticket RAIL-EDGE-FILLET-SMALL (P3).
   b. HELIX-START-ANGLE (P2, curves.rs helix_x): a helix on a cylinder or cone face starts on world x across the axis, as live.
   Green on ymini: parity as main; 762 kernel, 166 model-core, 868 model tests. GCC 13 waits on vibe2 (/tmp/core-g13.log, "build 0" = green).
   LEFT: from 16:34 by itself on ymini2: .chk.sh GP (/tmp/core-chk.log: qa's fil1 picks, shapes, the tools' work, times against main and v0.4.111;
   the binary is there already as tmp/core-s4/GP/cli) and .pick.sh GP 0/2, 1/2 (/tmp/core-pick0.log, 1: qa's pickmatrix, fillets only, 195
   documents). Then rebase on main after the dock, two commits (rail, helix), close both tickets (RAIL-EDGE-FILLET-ALONE stands twice on main:
   take one out), land. Then remove agents/core-gaparc on ymini, spark, ymini2, vibe2, and vibe2 ~/tmp/core/ref.
   c. FILLET-REFUSAL-MINUTES (P2): the tools' Boolean ran in OCCT without a limit. blend_section.rs TOOLS_WORK is still u64::MAX / 2: choose it well
      above the largest accepted "work: fillet.tools" of .chk.sh, time core-scratch/ref/v2.sh's two cases and ref/syn.py's thread (live: Error after
      0.5 s at 1 mm, Ok at 0.02 mm with 8 faces). It may land after a and b.
3. core-tight5 (parked/core-tight5, on core-dockspeed): FILLET-TIGHT-CORNER without propagation. R8.5 is as live (13 faces, 26827.315); R4.5 and R6
   failed because the top and the bottom rim are two chains, now one tool per chain (not tested yet). OCCT itself builds the tight
   corner when the whole rim is rounded (that is why propagation matches live); it only can't end the rounds where they run out. So the new
   blend_section/tight.rs (tight_corners_blend, called in detail.rs before section_blend) rounds a plain block with the same edges, made 2 r longer, and
   cuts what the round took from it out of the part. The test a_round_wider_than_its_corners_runs_round_them prints "TT" lines and `continue`s
   instead of failing (live without propagation: 16, 16, 13 faces; 27407.000, 26833.852, 26827.322 mm3): take both out once it matches.
The draft fix is parked/core-t2red = a9ea39e380: the lead puts that commit into bool's gate; don't rebase or push to it (worktree and copies gone).

## Next
1. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end): live's plane isn't the rim's least-squares plane (D60 0.327 -> 0.111 mm with another
   one), and the shift isn't a quadratic form of the heights. FILL-UV-STEP is in: the drift is smooth in the height, but at 5 and
   20 mm the axes are the mirror image of those at 2.5, 10, 15: mirror the cases into one frame, then try the quadratic form again (uv/j8.py).
2. FILLET-FACE-CHAIN-VERTEX (P2): live rounds the whole chain of the duct's lip (20 faces, live/core/fillet-face-chain-duct-1224).
3. RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest (P3). MOVE-FACE-EXTEND, IMPELLER-47-SPEED.

## Check set on ymini2 (tmp/core-s4)
q252 holds 195 documents. DB = main of 7cca160432 (cli, par, shp/DB walks), DK = the dock branch, GP = core-dockspeed, r111cli = v0.4.111;
pk + pkdocs: qa's picks. Copies of the check scripts: core-scratch/rail. Never load env.sh over plain ssh while my own job holds the slot.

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
