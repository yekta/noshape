# core: state

Rewritten 13:07 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Hosts (lead 11:46): vibe2, spark and ymini are the release candidate's first until about 14:45; ymini2: qa's tickets before mine.

## Landed today
c61c010a56 (10:32) FILLET-FACE-PROPAGATION-DUCT (P0), in the v0.4.112 candidate. A finding of qa on the release comes before everything else.

## In flight (three worktrees)
1. DOCK-RIB-ROUND-SPEED alone: core-dockland (parked/core-dockland, one WIP commit on 7cca160432: features.cpp, blend_direct.cpp, its kernel test,
   FILLET-TIGHT-CORNER's test and ticket). No bool gate. Green: all 762 kernel tests with the guards, GCC 13. Running: .ten.sh on ymini2 behind
   skasm (log /tmp/core-ten.log: parity, shapes, times against DB = main at 7cca160432). LEFT: the model tests (.t3.sh), feature_times against
   v0.4.111 (ymini2 tmp/core-s4/r111cli), close its ticket, land.
   Measured: the dock's two fillets 965 -> 257 and 1,427 -> 340 ms; its features 290-340 (v0.4.111 119-175) and 403-448 (190-334) ms, where
   v0.4.111 had Errors for three of the groove rounds they meet. Afterwards delete vibe2 ~/tmp/core/dk and here core-scratch/dk/priv.
   The lead's `fillet_picks` (needed for every fillet land) should be qa's picks: ymini2 tmp/core-s4/pk + pkdocs, fil1.py.
2. core-gaparc, branch core-dockspeed = ee87ec0921 (parked/core-dockspeed): the dock's change as above, and
   a. RAIL-EDGE-FILLET-ALONE (blend_section.rs, test features_a::a_rim_edge_beside_a_hole_is_rounded_past_the_hole). The run-on works; its loft was
      invalid. Cause (probe core-scratch/rail/sec.py + lp.cpp): a section's sides as arcs through three points cross the ball's arc on the slanted
      sections. Change, NOT TESTED YET: next to a carried-on cone the sections are ball_section_deep's (0.1 r clear of the part), steps turn 3 deg
      at most; nearest_both gives a corner where cone and groove no longer cross. In the probe such sections make valid lofts, and the geometry is
      live's: the new face 2.1367 / 0.19966 mm2 (live 2.1372 / 0.1997). The volume by integration (vol.py) is -0.10855 / -0.00158 mm3; live's own
      -0.1075 / -0.0055 come from totals near 4738 good to a few 0.001 mm3, so the test checks the face's area and the integrated volume.
      Too few sections (25 for 1 mm) gave OCCT's cut a wrong volume; 50 are right.
      Running: .rd.sh on ymini (/tmp/core-rd.log) and .rs.sh on spark (/tmp/core-rs.log), the same test with debug prints, both queued behind
      others. Remove every NOSHAPE_SECDBG block from blend_section.rs before landing.
   b. FILLET-REFUSAL-MINUTES (P2). Cause: the tools' Boolean runs in OCCT without a limit (140 of 145 s, 165 of 169 s). tools_boolean() runs
      under k::with_work, TOOLS_WORK still u64::MAX / 2: .ten.sh run from THIS worktree prints the largest "work: fillet.tools" (the dock branch
      hasn't the bound); choose one well above the largest that ends Ok, time the two cases (core-scratch/ref/v2.sh) and the made-up M4 thread
      (ref/syn.py thread <cli>: Error after 15-17 s). live2 hasn't answered FILLET-REFUSAL-THREAD (asked 12:25).
   Then rebase it on main once the dock is in, all checks, land. Then remove ymini, spark, ymini2 and vibe2 agents/core-gaparc, vibe2 ~/tmp/core/ref.
3. core-t2red: the draft fix, DONE, parked/core-t2red = a9ea39e380. The lead puts that exact commit into bool's gate tonight: don't rebase or push
   to it, don't message bool. Volumes A1 to A4: +2.0e-6 to +4.4e-6 against live. When it has landed: remove the worktree, branch and host copies.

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
