# core: state

Rewritten 12:26 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Hosts (lead 11:46): vibe2, spark and ymini are the release candidate's first until about 14:45; ymini2: qa's tickets before mine.

## Landed today
c61c010a56 (10:32) FILLET-FACE-PROPAGATION-DUCT (P0), in the v0.4.112 candidate. A finding of qa on the release comes before everything else.

## In flight (two worktrees)
1. core-gaparc, branch core-dockspeed = 0c3bdb7353 (parked/core-dockspeed, WIP commits, on 7cca160432; squash before landing, no bool gate).
   a. DOCK-RIB-ROUND-SPEED (features.cpp, blend_direct.cpp). Cause: OCCT and its 1e-7 retry build nothing on the dock's two fillets, slower
      retries build slivers, then the rounds are built exact anyway; plus useless torus x torus sections. Change: the exact build right after
      the first failed retry (retries_hopeless, mode 4). MEASURED: dumped fillets, vibe2: 965 -> 257 and 1,427 -> 340 ms. The features against
      v0.4.111 (vibe2, load ~40, 4 turns): tab C 290-340 (v0.4.111 119-175) and 403-448 (190-334) ms, tab A 327-430 (156-200) and 464-507
      (178-365); v0.4.111's three groove rounds before them were Errors, so its two features didn't have those rounds to meet. What is left of
      340: the exact build 233 (sections 53, splitting 22, tools 16, sewing 13), OCCT's two failed tries ~70.
      The first form broke 3 kernel tests (a_fillet_over_smaller_blends_is_as_with_it_first, overlapping_rounds_of_a_narrow_rib_are_their_common,
      shell chamfer_then_fillets_shell_like_onshape): the early exact build took fillets OCCT's later retries make right. Fixed (NOT TESTED YET):
      only for chains that run smoothly and end on flat faces square to them (chains_end_square; so do the dock's: 6 and 12 ends) and only
      where every face of the part stays (every_face_stays). Running: .t4.sh, all kernel tests, on ymini2, log /tmp/core-t4.log.
      The model tests (866) and model-core's (165) were green with the first form, rims_over_a_grooves_floor_rounds_are_exact too.
   b. FILLET-TIGHT-CORNER's test: green; its ticket is P3 now (only the case without propagation is left).
   c. RAIL-EDGE-FILLET-ALONE (blend_section.rs ball_tools; test features_a.rs a_rim_edge_beside_a_hole_is_rounded_past_the_hole, live's three
      cases: one new face, -0.1075 / -0.0055 mm3). Causes: a cone was held as its trimmed face, so the ball rode on the hole's rim and didn't
      run on; and `off` ended the run-on where only the groove's contact is still on the part. Change (NOT TESTED YET): Support::Cone carried on
      where the ball's contact on it lies in the air (whole_cone), and the run-on goes on over a gap while a contact touches the part, in steps
      turning little, up to 160, not round to the edge's other end. Before the cone: 14 faces, -0.0216. Running: .ra.sh on ymini (free slot),
      log /tmp/core-ra.log, with NOSHAPE_BLEND_DEBUG. core-scratch/rail/path.py <r>: the ball's path and contacts worked out on live's part.
   d. FILLET-REFUSAL-MINUTES (P2). Cause: the section / rolling-ball tools' Boolean runs in OCCT without a limit (140 of 145 s, 165 of 169 s).
      Change: tools_boolean() under k::with_work, TOOLS_WORK still u64::MAX / 2 (no limit): .ten.sh prints the largest "work: fillet.tools" over
      all documents; choose a bound well above the largest that ends Ok, then time the two cases again (core-scratch/ref/v2.sh). A made-up part
      with the same trouble: core-scratch/ref/syn.py thread <cli> (M4 thread, 1 mm on its root edge: Error after 15-17 s on ymini2), a good
      test. Asked live2 12:25 (FILLET-REFUSAL-THREAD in REQUESTS.md).
   Then: .ten.sh on ymini2 (parity, shapes, work, times against DB; NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash .ten.sh > /tmp/core-ten.log,
   background), the model tests again (.t3.sh), feature_times against v0.4.111 (r111cli), g13, squash, tickets, land. If the rail edge or the
   bound holds it up, land the dock alone. Script copies: core-scratch/dk. Afterwards delete vibe2 ~/tmp/core/dk and ~/tmp/core/ref, here
   core-scratch/dk/priv (the private dock's dumps), and ymini agents/core-gaparc.
2. The draft fix: core-t2red, ef0c909de7 (parked/core-t2red), one commit, on 7cca160432. DONE: T2, GCC 13, parity, shapes, times all green.
   LEFT: .dr.sh, waiting on ymini2 (log /tmp/core-dr.log): the A1-A4 volumes against live (the ticket's text says +2e-6 is left: correct it if
   not) and patches.py. Then tell bool and the lead that it's ready for bool's next gate.

## Next
1. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end). Next idea: the shift's quadratic form edge by edge.
2. FILLET-FACE-CHAIN-VERTEX (P2): live rounds the whole chain of the duct's lip (20 faces, live/core/fillet-face-chain-duct-1224).
3. KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest (794.27 for 800.175) (P3). MOVE-FACE-EXTEND, IMPELLER-47-SPEED.

## Check set on ymini2 (tmp/core-s4)
q252 holds 195 documents (57 of the older 252 not traced). DB = main of 7cca160432 (cli, par), DN = the draft fix, DK = the dock branch,
LN = 3ce99c93bb, r111cli = v0.4.111; pk + pkdocs: qa's picks (fil1.py). Never load env.sh over plain ssh while my own job holds the slot.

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
