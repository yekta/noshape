# core: state

Brought up to date 02:54 UTC, 12-25.
**Lead 01:45: ymini2 is open again, ONE ticket of mine at a time; ymini not yet (qa times Shells there).** Order: the fillet stack's picks and shapes, queue it; then CHAMFER-FAIL-RETRIES.
Runs waiting on spark that fit on ymini2 may move there. The land queue on vibe2 is held until the lead opens it (queue as usual, with today's land.sh; clippy on spark before it, as land.sh
skips it now). vibe2 only for the land queue until qa's verdict on v0.4.113 (a GCC 13 check there waits too). A finding of qa on the release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.

## Running now
- ymini2: core-gaparc's .fy.sh (/tmp/core-fy.log; fifth in the queue at 02:53): features_a with NOSHAPE_WORK_TRACE, the steps of every fillet.try listed (is the 60,000 for RollsOff far above the largest accepted?), then the new test
  without `!propagate` (it should fail, or it proves nothing), then features_a on the final code.
- spark: core-gentle's .lp.sh (/tmp/core-lp.log): prints in none_left why the left-out edge isn't noticed (debug print uncommitted in core-gentle).
- Nothing else: core-chain4 is done; core-chain6 was stopped in its first step, as the code changed. **Next: core-scratch/duct/chain7.sh** (systemd-run as unit core-chain7, log /tmp/core-chain7.log): the stack built, parity, picks, shapes, times,
  then the wide chamfer's .cpx.sh a and b (renamed from .cp.sh in core-tight5). Start it once .fy.sh is read and the step bounds are set; one ticket at a time.
- Land queue on vibe2: the gentle Fill c002fe7069 and Move face bc3b547cdd, both held.

## 1. The fillet stack: branch core-stack = parked/core-stack 0c7697d4bb (two WIPs on top of five commits on 2f67e5c52c), in core-gaparc, no C++
1 HELIX-START-ANGLE. 2 RAIL-EDGE-FILLET-ALONE at 1 mm. 3 FILLET-TIGHT-CORNER. 4 FILLET-RUN-ON-OVERCUT + FILLET-L-CORNER. 5 the bracket's corner on one side.
- **ccb654239f on ymini2 (02:44):** parity no difference (3 lines a print artefact). Picks, both halves: **34 "Ok before, Error now", all judged right** (chino's loss is gone; list core-scratch/duct/new/worse.txt: straight edges between
  two concave arcs picked alone, which live refuses, the 7 known, standoffs' circle), 121 Error -> Ok. spark: features_a 191, model-core, clippy rc 0 with one warning in our test (a type too complex), fixed since.
- **Ok -> Ok that differ, looked at:** c2-duct-multipart, clamp-guillem and cf-transform-pattern faces: the square corners' torus (1,200 to 5,400 steps), duct-multipart (-300,429.1633,325): the round stops at the wall (commit 4). Not traced: linear-rail,
  boolean-intersect-offset, surfaces-lofts-projected, martinl.
- **Slower picks, timed alone in turns, main -> ccb654239f:** cli-draft-segv edge (-20,37.4345,0.4345) 0.40 -> 2.26 s: a round's ball ran on along the new cone support without ever leaving the part; now dropped there. c2-rib-wrap face (2.4684,-16.4921,40.2491)
  0.15 -> 1.05: the square-corner try lofted a round along 9 edges; now only where the concave picks are straight. c2-config-parts-screws face (1.3799,0.7967,3.9472) 0.001 -> 1.4: the RollsOff try (detail.rs, 60,000 steps, about 22 us each)
  before the same error: **lower its bound** to a few times the largest accepted one in /tmp/core-fy.log. cli-delete-crash: no difference (machine load), as most "slower?" lines. The first two fixes (0c7697d4bb) are not measured yet:
  duct/dbg9.py does it (scp to ymini2 tmp/core-s4/why, `python3 dbg9.py ~/noshape-host/tmp/core-s4`), once TI is built again.
- "Never tried" in the picks: cf-wave-spring, c2-config-parts-nuts, -screws, -standoffs, c2-surf-workshop-loft, c2-loft-paths-guides: .miss2.sh <docs> with DM/TI in place of DB/DK.
- .chk0.sh also lists MakeFillet's work (builds, spent, the largest unspent): for FILLET-FAIL-BOUND-SPEED (FILLET_WORK = 50000 in features.cpp).
- The new test a_face_beside_an_inner_round_is_rounded_with_propagation has asserts now; drop it if .fy.sh shows it passes without `!propagate`.
- Then: fold both WIP commits in with a real message and measured numbers, fetch, rebase, take one of the two RAIL-EDGE-FILLET-ALONE rows out of TICKETS.md, look for other doubled rows, land.sh, sha to the lead (if a saved document changes shape, name it and say which is right).
  After the land remove core-gaparc and its host copies, branches core-tightcorner, core-runon, core-tight5, core-fil3 and their parked copies, vibe2 ~/tmp/core/ref, ymini tmp/core-s4/{hang,hangq,meas,negk,TC}, ymini2 tmp/core-s4/why.

## 2. The gentle Fill (FILL-G0-LAYOUT, a part): c002fe7069, queued; parked/core-gentle
A Fill of position-only edges no steeper than 45 degrees bends as live's, 0.01 to 0.74 mm off on 100 mm triangles (0.4 to 3.4 before, in a model). All checks clean: parity, 34 patches, 0 of 3118 features differ, no feature slower than
main (against v0.4.111 only five Shells, which this change doesn't touch), kernel 777 passed after the rebase, no clippy warning, g++-13 build 0. If it fails in the queue: its commit is on parked/core-gentle, the worktree
core-gentle holds another branch now. The ticket stays open for steep rims (live's (u, v) layout isn't known).

## 3. Move face turned over: bc3b547cdd, queued; parked/core-turnedface (MOVE-FACE-ROTATE-100-NO-ERROR, closed in the commit)
A planar side rotated past its neighbour is an error, as live. All checks clean: parity no difference (2562 features, 162 models), 0 of 3118 features differ, model-core 165, model 868, clippy. If it fails in the queue: the commit
is on the parked branch; core-tight5 holds core-widechamfer now. After the land: remove both branches, ymini tmp/core-s4/{MB,MF}. live2's angles (80 to 350 degrees) are asked for in the relay file, no answer yet.

## 3b. A chamfer too wide for its faces says so sooner: core-widechamfer = parked/core-widechamfer 1d4c0b24f1 (WIP), in core-tight5, on main (CHAMFER-FAIL-RETRIES)
A plain plate, 6 mm rounded corners, top rim chamfered 7 mm: 337 ms to the error in v0.4.111 (here, one run). Two parts: (a) detail.rs `face_reach` asks whether a point is on the face from the farthest down, not for all 169: same
answer, about 70 ms; (b) features.cpp op_chamfer: no retries a hair smaller where `too_wide()`, about 120 ms. (b) could lose a chamfer that only a retry builds: keep it only if the picks show none.
spark, 02:13: kernel 776, model-core 165, model 867 passed, no clippy warning. Left: .cpx.sh a and b on ymini2 (chain7.sh; WC-cm1.5/4/12.txt, WC-diff.txt in tmp/core-s4/shp): keep (b) only if no pick over all documents is lost, else (a) alone;
then times and parity, g++-13 if (b) stays, a real commit message with measured numbers, close the ticket, land.

## 4. A picked edge left sharp without a word: core-leftpick = parked/core-leftpick b44596cdd0 (WIP), in core-gentle, on the stack's old head (part of FILLET-FACE-CHAIN-VERTEX's rest)
Synthetic duct, both edges in line at 1 mm, or either with propagation: Ok, 13 faces, -1.9721 mm3, only the slanted edge rounded. Live refuses these picks; each alone is -1.9732 / -2.0782 in live, so both should give about -4.05.
`none_left` (blend_section.rs) now stands at every way out of `sections` and, with `one_after_another` (detail.rs), after OCCT's result. **It still doesn't fire** (spark, 02:13), although the picked edge's volume isn't cut.
The result comes right after "run on: 2 tools, 2 pieces kept", so from that branch's blend_direct. Next: print in none_left the middles, and the edges near (-0.09, 0.067, 0.05) m with their distances: either the edge is
no longer there exactly (then what is?), or the test is wrong. Then asserts in a_lips_round_stops_where..., the count over all documents (core-scratch/duct/lo.sh; needs core-tight5 free), the usual round, no saved Ok -> Error (else a ScopeRule).

## 5. Next
- FILLET-REFUSAL-MINUTES: a bound for every tool Boolean (blend_section.rs tools_boolean; TOOLS_WORK is gone; a bound makes them run on one thread, 3 times as long, so weigh that) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- Oldest open P2s of mine that are real: CHAMFER-FAIL-RETRIES (3b); IMPORT-ANALYTIC and IMPORT-SPLIT-TOUCHING-LOOPS were already fixed on main and are closed. P3: RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. IMPELLER-47-SPEED.
- The draft fix is on main (b1c61bcf6c, was parked/core-t2red a9ea39e380). If bool asks about c2-impeller-loft's two fillets ("Ansaugflansch zum Gehaeuse", "Flansch zum Stroemungskanal"): find out whether they run out of steps.
- Requests to live2 go at the end of /root/lead-scratch/relay/live2-c153-0750.md; one open (Move face Rotate angles).

## Check set on ymini2 (tmp/core-s4; ymini has the same q252, pk, pkdocs, r111cli)
q252 holds 195 documents, r111cli = v0.4.111, pk + pkdocs: qa's picks. Copies of the check scripts: core-scratch/rail. Never load env.sh over plain ssh while my own job holds the slot.

## Known
- BRITATAP-FILL-VOLUME is parked, inside live's band (core-scratch/bsurf/NOTE.txt, end).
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
