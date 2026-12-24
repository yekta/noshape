# core: state

Rewritten 12:13 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Hosts (lead 11:46): vibe2, spark and ymini are the release candidate's first until about 14:45; ymini2 is free for my runs.

## Landed today
c61c010a56 (10:32) FILLET-FACE-PROPAGATION-DUCT (P0), in the v0.4.112 candidate. A finding of qa on the release comes before everything else.

## In flight (two worktrees)
1. core-gaparc, branch core-dockspeed (parked/core-dockspeed, WIP commits, on 7cca160432; squash before landing). It holds three things:
   a. DOCK-RIB-ROUND-SPEED (features.cpp, blend_direct.cpp; no bool gate). Cause: on the dock's two fillets (third tab, places 42 and 43,
      0-based; private, vibe2 ~/tmp/core/dk only) OCCT and its 1e-7 retry build nothing, the slower retries build slivers, and the rounds are
      then built exact anyway; and the exact build intersected tori about one axis (50-210 ms each). Change: the exact build right after the
      first failed retry (retries_hopeless, mode 4), and no section for coaxial tori that can't meet (coaxial_tori_apart) or that touch along
      a shared circle. MEASURED on the dumped fillets, a run each, vibe2 at load ~40-70: 965 -> 257 and 1,427 -> 340 ms; all ten dumps
      valid, faces as before where I had them (5: 86, 6: 86, 7: 102, 8: 134, 10: 168, 11: 184, 17: 219, 19: 30). v0.4.111 rounded fewer edges
      there (8 and 32 selections missing, now 4 and 24): its 192 / 232 ms aren't for the same work.
      Not measured: the features themselves against v0.4.111 (.vb.sh, starts by itself on vibe2 when its cargo slot is idle, log
      /tmp/core-vb.log). New kernel test rims_over_a_grooves_floor_rounds_are_exact (not run yet; it may not reach the direct build).
   b. FILLET-TIGHT-CORNER's test (features_a.rs a_round_wider_than_its_corners_runs_round_them, not run yet) and its ticket (P3: only the case
      without propagation is left).
   c. FILLET-REFUSAL-MINUTES (P2). Cause, profiled with v0.4.111 on vibe2: OCCT's fillet gives up in 2-5 s, then the Boolean of the
      section / rolling-ball tools (blend_section.rs, sections()) runs in OCCT without a limit: 140 of 145 s (c2-loft-paths-guides), 165 of
      169 s (c2-config-parts-screws), nearly all edge-face intersections. Change: tools_boolean() under k::with_work, TOOLS_WORK still
      u64::MAX / 2 (no limit). To choose it: .ten.sh prints the largest "work: fillet.tools" steps over all documents; then a bound well above
      the largest that ends Ok, and the two cases timed again (core-scratch/ref/v2.sh). with_work runs OCCT's pairs serial: look at the
      feature times. Not compiled yet when this was written. live2 can't open these documents in live (synthetic only).
   Checks: .t3.sh (kernel, model-core, model tests; queued on ymini2, log /tmp/core-t3.log), then start .ten.sh there (parity, shapes, work,
   feature times against DB; NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash .ten.sh > /tmp/core-ten.log, in the background), feature_times
   against v0.4.111 (r111cli), g13. Copies of the scripts: core-scratch/dk. Delete vibe2 ~/tmp/core/dk and ~/tmp/core/ref when done.
2. The draft fix: core-t2red, ef0c909de7 (parked/core-t2red), one commit, on 7cca160432. DONE: T2 green, GCC 13 green, and on ymini2 (12:05)
   parity the same (only the custom features' random ids differ), shapes 0 differ over 195 documents, times 0 slower, 0 status changes.
   LEFT: .dr.sh, running on ymini2 (log /tmp/core-dr.log): the A1-A4 volumes against live (the ticket's text says +2e-6 is left: correct it if
   not) and patches.py. Then tell bool and the lead that it's ready for bool's next gate.

## Next
1. RAIL-EDGE-FILLET-ALONE (P2, right after the dock). Live's answer (live/core/rail-edge-fillet-1224): the synthetic edge builds without a
   message at 1 mm and 0.1 mm, propagation on or off alike: ONE new face, 10 -> 11 faces, -0.1075 and -0.0055 mm3. Ours: Ok but 14 / 12 faces,
   -0.0215 / -0.0007 mm3 (v0.4.111 without propagation: 11 faces, nothing removed).
   The rule, checked on live's coordinates: the plain rolling ball between the picked edge's two faces (groove and cone), the cone's surface
   carried on past the edge's ends all along the groove, trimmed by the hole wall and the underside. No ball on the hole wall.
   Our rolling-ball tool should do this (blend_section.rs ball_tools, "Past a free end the ball rolls on"): it says rolls on true true, but at
   1 mm its loft has only 9 sections and 0.0225 mm3, so the run-on stops after a step or two. Next: see why (probably `off`: a section whose
   corners and middle are outside the part counts as off it, and past the hole's rim the cone's contact lies in the hole's air), then why the
   result has 14 faces. Script: core-scratch/rail/rail.py <cli> (needs tools/parity/shapes.py beside it; ymini2 tmp/core, 10 s; rail1.py with
   shapesE.py keeps the CLI's stderr for NOSHAPE_BLEND_DEBUG=1).
2. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end). Next idea: the shift's quadratic form edge by edge.
3. FILLET-FACE-CHAIN-VERTEX (P2): live rounds the whole chain of the duct's lip (20 faces, live/core/fillet-face-chain-duct-1224).
4. KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest (794.27 for 800.175) (P3). MOVE-FACE-EXTEND, IMPELLER-47-SPEED.

## Check set on ymini2 (tmp/core-s4)
q252 holds 195 documents (57 of the older 252 not traced). DB = main of 7cca160432 (cli, par), DN = the draft fix, DK = the dock branch,
LN = 3ce99c93bb, r111cli = v0.4.111; pk + pkdocs: qa's picks (fil1.py). Never load env.sh over plain ssh while my own job holds the slot.
ymini tmp/core/ref can go.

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
