# core: state

Brought up to date 05:56 UTC, 12-25.
**Lead ~04:44: v0.4.113 is cut, the land queue is open, both Macs are free for everyone: use the one with the shorter queue, at most one ticket on each.** Order: fold and queue the fillet stack (name to the lead any
saved document whose shape changes), then the wide chamfer and core-leftpick on top. The GCC 13 check on vibe2 is allowed again. A finding of qa on a release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
Landed: the gentle Fill (c88e031fb4) and Move face turned over (abb7d9f9e4), both cleaned up.

**Lead ~05:58:** keep the 34 refused picks with the reason for each, so qa doesn't file them as losses. Compare the picks with the lower step limit with this morning's run: one that built then and fails now is a loss, raise the limit
just enough for it. Queue the kept half of the wide chamfer once its picks and all documents show no loss. core-leftpick: narrow it by what live does, not by our two tests alone; without a recording ask live2 for one short take
(relay file), then the whole check again before it is queued. After it has landed or is dropped, remove core-gentle with its host copies, one name at a time, after a look inside.

## Running now
- ymini2: core-gentle's .lx.sh (/tmp/core-lx.log; times, plate and chamfer picks left; its result so far is in 2) and .dbg3.sh in the same slot (/tmp/core-dbg3.log): "MISFIT" lines, how far the junction ball misses each face, for the
  blade (features_c `_of_a_blades_`) and the lip (features_a `a_lips_round`). Nothing on ymini, spark or vibe2.

## 1. The fillet stack is on main: 776a1a90 (05:52). core-gaparc, core-tight5, their branches and host copies are gone; the check scripts are in core-scratch/duct (.r3.sh, .chk0.sh, .pick0.sh, .turns.*, .miss2.sh, .cpx.sh)
- 0 of 3118 features differ in 195 documents, none slower than main; 121 picks Error -> Ok; every document's picks tried.
- **Open 1, the step limit:** after the picks ran, MixedCorners::ThirdUnpicked went from 60,000 to 20,000 steps (detail.rs). The 160 picks that differed for the better take 10,381 at most, but the picks haven't been compared on that code
  alone: core-leftpick's run mixes it with its own losses. Build main as a CLI and run .pick0.sh against TI (tmp/core-s4/TI on both Macs = the stack with 60,000).
- **Open 2, the list for qa:** the 34 Ok -> Error picks are in core-scratch/duct/new/worseA.txt, the reasons only in short (straight edges between two concave arcs picked alone, which live refuses; 7 known; standoffs' circle). Write the reason
  beside each and tell qa where the file is.

## 2. core-leftpick = parked/core-leftpick, in core-gentle, two commits on the stack: NOT ready
- **Two edges in line on different faces are refused: far too broad.** Against the stack (core-scratch/duct/lp1, lx1.log): 183 picks Ok -> Error (LP-pm0/1.txt; plain ones among them: c2-cov-point's and c2-dm-config's faces, c2-bottle-split),
  three saved documents change: cli-suppress-stall Fillet 10 Ok -> Error, knifehandle Fillet 2 (live 11/27/18 faces, edges, vertices; now 13/31/20), britatap Fillet 1. On spark features_c fails twice (the blade's conic round).
  On vibe2 the blade fails as well without `left_sharp` and with 60,000 steps, so there it is the rule in `junction` (blend_section.rs, `!on_both(ball.0)`). Which of the two rules causes each of the 183 isn't known yet.
  133 picks were "NOT MEASURED" in this run (12 in the last): find out why.
- Next: read the MISFIT lines; look at a plain loss first; find what separates the lip (live refuses, fillet-face-chain-duct-1224) from the blade and the plain ones (live builds); ask live2 for a take (synthetic: two edges in line, the faces
  beside them at a few angles, from nearly tangent to the lip's). Drop the change if no clear rule comes out.
- **CHAMFER-FAIL-RETRIES, the kept half** (the second commit): `face_reach` asks the farthest points first, the same answer. Take it out of this branch and land it alone: chamfer picks (.cmatrix.py, .cpx.sh), all documents, times (.plate.py, 7 mm),
  a real commit message. The other half is dropped: 4 of 9,283 chamfer picks fail without the retries.

## 3. Next
- FILLET-REFUSAL-MINUTES: a bound for every tool Boolean (FILLET-FAIL-BOUND-SPEED: FILLET_WORK = 50000 in features.cpp; the saved documents' 121 builds take 7,433 at most, .lx.sh lists all picks') (blend_section.rs tools_boolean; TOOLS_WORK is gone; a bound makes them run on one thread, 3 times as long, so weigh that) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- Oldest open P2s of mine that are real: IMPORT-ANALYTIC and IMPORT-SPLIT-TOUCHING-LOOPS were already fixed on main and are closed. P3: RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. IMPELLER-47-SPEED.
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
