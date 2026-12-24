# core: state

Rewritten 11:04 UTC, 12-24 (replaces the handoff of 10:33).
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.

## Landed today
c61c010a56 (10:32) FILLET-FACE-PROPAGATION-DUCT (P0), in the v0.4.112 candidate. If qa's check of 253 documents and 55 pick lists finds a new
Ok -> Error, that comes before everything else.

## In flight (two worktrees)
1. DOCK-RIB-ROUND-SPEED: core-gaparc, branch core-dockspeed (parked/core-dockspeed, WIP commit; not for today's release). What I found, in the
   dock's third tab, the fillets at places 42 and 43 (0-based; 27 and 54 edges; private: vibe2 ~/tmp/core/dk, mode 700, only there):
   - v0.4.111 rounded fewer edges there (8 and 32 selections missing, now 4 and 24), so its times aren't for the same work.
   - 1.07 of 1.55 s: OCCT's first try and its 1e-7 retry build nothing, the 1e-6 and 1e-5 ones do, with slivers; then fillet_by_tools(mode 1)
     builds the rounds exact and all that is thrown away. Change (features.cpp, retries_hopeless / mode 4, direct build only): the exact build
     goes first where OCCT and its first retry both built nothing. Measured with an earlier form (before the first retry): 1930 -> 626 and
     2853 -> 925 ms a run at load ~40, same faces and volumes (102, 134); but two other fillets got 94 and 102 faces for 86 and 86, their
     first retry builds: hence "and its first retry". The form in the commit is NOT measured yet.
   - The rest is blend_direct's sections: torus x torus 50-210 ms each (8 and 16 of them), all about one axis. Change (blend_direct.cpp):
     coaxial_tori_apart (no section) and tangent_along_shared_circle for part face x blend. NOT measured yet.
   - The kernel test's binary builds on vibe2 (.kt.sh -> ~/tmp/core/dk/kt, log /tmp/core-kt.log); then core-scratch/dk/core-dk10.sh runs the
     dumped fillets 5-24 (take DBG_NEW out: the route is on; the old faces and volumes: 5: 86, 6: 86, 7: 102, 8: 134, 10: 168, 11: 184,
     17: 219, 19: 30), core-dk11.sh sums the sections' times. qa holds vibe2's slot for long; these runs take seconds.
   - Then: a synthetic test (coaxial rounds at a box's corners, ribs), g13, parity, shapes, feature_times over all documents, kernel + model
     tests. features.cpp + blend_direct.cpp only, so no bool gate.
   The same commit holds the FILLET-TIGHT-CORNER test (features_a.rs a_round_wider_than_its_corners_runs_round_them, not run yet) and its ticket
   (P3 now: only the case without propagation is left).
2. The draft fix: core-t2red, ef0c909de7 (parked/core-t2red), one commit, on 7cca160432. Knots removed within 5e-8 only where the 64-span fit is
   within 1e-6 m, else 1e-7. T2 all green on ymini (kernel 41, model 22, ops 5), GCC 13 green. LEFT: .nine.sh on ymini2 (main's build is kept
   in tmp/core-s4/DB; parity, shapes, times; log /tmp/core-nine.log), queued again behind bool's P0 at 11:0x by the lead's order, no rush. Check
   the kinked document's Draft 1 / Draft 2 / Split 3 (main 98/87/83 ms), run patches.py DB/cli DN/cli, and check the A1-A4 volumes against the
   ticket's text. Then tell bool and the lead that it's ready for the gate.
3. FILLET-REFUSAL-MINUTES (P2): a profile is queued on ymini (tmp/core/ref/run.sh, log /tmp/core-ref.log: kernel profile, work trace and `sample`
   of screws and loft-paths-guides). Each op_fillet has 30 s of CPU; with_exact_arcs, the by-groups fallbacks and the callers each start anew.
   When done, delete ymini tmp/core/ref.

## Next
1. RAIL-EDGE-FILLET-ALONE (P2, right after the dock): live2 has the question (REQUESTS.md, 10:38, a synthetic groove across a chamfered hole);
   then do what live does.
2. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end). Next idea: the shift's quadratic form edge by edge.
3. FILLET-FACE-CHAIN-VERTEX (P2): live rounds the whole chain of the duct's lip (20 faces, live/core/fillet-face-chain-duct-1224).
4. KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest (794.27 for 800.175) (P3). MOVE-FACE-EXTEND, IMPELLER-47-SPEED.
Tonight's T2 (ae3521c04): nothing new of mine; the failed fillet and the sheet metal test are fixed since (6d37780acd), the two drafts by 2.

## Check set on ymini2 (tmp/core-s4)
q252 holds 195 documents (57 of the older 252 not traced). LN = 3ce99c93bb, DB = main of 7cca160432 (cli, par), DN = the draft fix, r111cli =
v0.4.111; pk + pkdocs: qa's picks (fil1.py). Copies of my scripts: core-scratch/duct/wt, core-scratch/dk.
Never load env.sh over plain ssh while my own job holds the slot.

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
