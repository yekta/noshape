# core: state

Rewritten 17:55 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Lead 16:46 / 17:1x: the dock first (all green by 22:00: squash, land, sha to the lead for the 05:00 release; otherwise the next one), then the
rail edge, the tight corner, FILL-G0-LAYOUT. A finding of qa on the release comes before everything.
**parked/core-t2red = a9ea39e380 (the draft fix): bool's gate tests that exact commit; don't rebase it or push to it.**

## Runs going on by themselves (12-24 17:55; local background tasks: after a restart check them with ps here and on the host)
- ymini2, core-dockland: .ten3.sh DONE: parity nothing new, shapes 0 of 3118 features differ (195 documents). Now .ft3.sh rel, then .ft3.sh main: /tmp/core-ten3.log
- ymini2, core-gaparc: the dock's fillet picks (.fil.sh DK, .pick.sh DK 0/2, 1/2; DK/cli built 17:08): /tmp/core-dkpick.log
- ymini2, core-tight5: the whole stack (.bld4.sh holds the slot, then .chk.sh TI, .pick.sh TI 0/2, 1/2): /tmp/core-ti4.log
- vibe2, core-dockland: .g13.sh since 17:50 ("build 0" = green): /tmp/core-vb3.log
- spark, core-gaparc (branch core-runon): .ro2.sh, the two new fillet fixes on the duct, the L-bracket and their test: /tmp/core-ro2.log. ymini: .ro.sh, the same
  as a spare in the slot's queue (/tmp/core-ro.log): once spark's is read, stop it (its waiter is the "core-gaparc" process of 20:50 Mac time) or let it run.
- DONE for the dock: model-core 165 and model 866 passed, 0 failed (spark). PRIVATE DOCK against v0.4.111 (vibe2, load 30): 6 features Error -> Ok (the groove
  fillets), 3 rib rounds in tabs A and C still slower (medians 310 -> 536, 336 -> 732, 242 -> 481 ms; were 1,218 and 1,759 on main in tab C). EXPLAINED: with those six
  fillets suppressed in both, so on the same body, the dock branch takes 157-402 ms where v0.4.111 took 217-683 (vibe2 ~/tmp/core/dk/sup.py): the
  rest is the rounds v0.4.111 couldn't build. So the dock's times are no blocker.
- STILL OPEN for the dock: feature times rel and main, fillet picks (ymini2), GCC 13. A dry merge with main is clean. Commit message: core-scratch/dk/msg.txt.

## In flight (three worktrees; core-gaparc is on branch core-runon now, parked/core-runon 04981374ea, on top of core-dockspeed)
0. THE DOCK'S CHECK IS NARROWED (parked/core-dockland d0e1f680d5; kernel tests 762 passed, the narrow rib too). Measured on tab C's fillet inputs (core-scratch/dk/w/ring.cpp
   on dk/priv): both lost rings are 0.4000 mm wide, one side's round takes 0.4000, the other side takes 0 (not picked, or picked but already smooth, 0 deg): they fit to 1e-7 mm. So
   lost_faces_fit (features.cpp; was every_face_stays) lets a lost face through only if rounds_fit: flat, and straight across from each picked edge both sides' setbacks fit in its width
   (+ 1e-5 r); wider or crossing rounds still go to OCCT's retries. All green by 22:00 -> squash, ticket [x], rebase, land, sha to the lead for the 05:00 release; otherwise the next one.
   The same change is in core-gaparc and core-tight5.
1. DOCK-RIB-ROUND-SPEED lands from core-dockland (parked/core-dockland d0e1f680d5, two WIP commits on 7cca160432): ticket [x], rebase on main, squash, land.
   Afterwards delete vibe2 ~/tmp/core/dk and here core-scratch/dk/priv.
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
3. core-tight5 (parked/core-tight5, on core-dockspeed): FILLET-TIGHT-CORNER, all six cases as live (26, 26, 18 and 16, 16, 13 faces, areas to 1e-4 mm2). Live's volume for R4.5 without
   propagation is 0.22 mm3 below its own STEP's solid (vol3.cpp: 27407.2 both): the test allows 1e-5. Prints are out. STILL: shapes, parity, feature times of the stack, fil1 picks, GCC 13; then
   land after the dock and the rail.

## Next
0. (FILL-G0-LAYOUT: mirroring the cases explains nothing (uv/j9.py); the 10 mm arches carry a quartic part as large as the misfit. Asked live2 for flat ones, FILL-UV-FLAT; then uv/j8.py again.)
1. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end): live's plane isn't the rim's least-squares plane (D60 0.327 -> 0.111 mm with another
   one), and the shift isn't a quadratic form of the heights. FILL-UV-STEP is in: the drift is smooth in the height, but at 5 and
   20 mm the axes are the mirror image of those at 2.5, 10, 15: mirror the cases into one frame, then try the quadratic form again (uv/j8.py).
1b. BOTH P1 FIXES ARE CODED, not built or tested yet (core-runon, one WIP commit; land after the dock and the rail, as two commits):
   a. FILLET-RUN-ON-OVERCUT, blend_section.rs `walls_past` / `stopped_at`: where the edge past a vertex lies on another face, the tool is cut at the wall the
      round's own face meets there in a concave edge, extended. Expected: small duct eF -2.0782 mm3, 13 faces (test a_lips_round_stops_...). Not covered: an
      L-bracket's side edge after its inner round (a tangent concave arc: straight on 60 mm into the upright), waits for live2's answer.
   b. FILLET-L-CORNER, detail.rs `concave_first(.., beside_unpicked)`: tried last, only after every other route failed, so no Ok changes. Test
      a_brackets_inner_corner_... : 2 tori, the part 39.9124 mm3 smaller, integrated by hand. Rerun .ro2.sh: its first run started with the old test filter.
   c. Seen, not looked at: eS,eF with propagation off is Ok with eF silently left out (OCCT's route); inner + ONE side edge is Ok with a B-spline corner, not a torus.
2. FILLET-L-CORNER (P1, new, mine; core-scratch/duct/NOTES.md has the numbers, scripts and plan): the inner face of a plain L-bracket can't be filleted
   (error at 90, 130 and 60 deg; v0.4.111 too). In two steps it builds, so the plan is detail.rs `concave_first` as a fallback for circular rounds. Asked live2 (FILLET-L-CORNER, parts 1 and 2).
   FILLET-RUN-ON-OVERCUT (P1, new, mine): a lone round runs on along the whole edge in line with it, though the face beside it is another. The code: blend_section.rs ~2505.
   FILLET-FACE-CHAIN-VERTEX (P2): live rounds the whole chain of the duct's lip (20 faces, live/core/fillet-face-chain-duct-1224).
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
