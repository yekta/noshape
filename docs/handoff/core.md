# core: state

Brought up to date 05:21 UTC, 12-25.
**Lead ~04:44: v0.4.113 is cut, the land queue is open, both Macs are free for everyone: use the one with the shorter queue, at most one ticket on each.** Order: fold and queue the fillet stack (name to the lead any
saved document whose shape changes), then the wide chamfer and core-leftpick on top. The GCC 13 check on vibe2 is allowed again. A finding of qa on a release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
Landed: the gentle Fill (c88e031fb4) and Move face turned over (abb7d9f9e4), both cleaned up.

## Running now
- Land queue on vibe2: the fillet stack, queued 05:19 as 005474ce19 (six commits), from worktree core-gaparc. If it fails: fix forward there.
- ymini: core-gaparc's .tm.sh (/tmp/core-tm.log), only the last never tried documents left (cf-wave-spring, c2-surf-workshop-loft; "## MISS"; results in ymini tmp/core-s4/shp/TI-ms-*.txt). nuts, screws, standoffs and
  loft-paths-guides are through: one loss, standoffs' circle, one of the 34 known.
- ymini2: core-gentle's .lx.sh (/tmp/core-lx.log), builds LP and compares it with the stack (TI): parity, fillet picks, MakeFillet's work over all picks, shapes, times, the plate, chamfer picks; "## LP DONE".
- spark: core-gentle's .sp.sh (/tmp/core-lpsp.log): clippy, model-core, features_; it waits for its slot, its copy holds the final code.

## 1. The fillet stack: core-stack = 005474ce19, in core-gaparc
HELIX-START-ANGLE, RAIL-EDGE-FILLET-ALONE at 1 mm, FILLET-TIGHT-CORNER, FILLET-RUN-ON-OVERCUT, FILLET-L-CORNER, the bracket's corner on one side.
- Clean against main: parity no difference, **0 of 3118 features differ in the 195 documents (no saved document changes shape)**, no feature slower; against v0.4.111 only cli-suppress-segv's Shell 6 (89 -> 211 ms; main too, not a
  fillet). qa's picks: 121 Error -> Ok, 34 Ok -> Error, all judged right (core-scratch/duct/new/worseA.txt).
- 64 picks timed in turns: the three slow ones are as fast as main; 8 are 0.1 to 0.3 s slower, each an error after one more try. After that run the last try's bound (MixedCorners::ThirdUnpicked) went from 60,000 to 20,000 steps: the
  160 picks whose Error became Ok take 10,381 at most. Not timed again, and the picks not run again, since: .lx.sh's picks compare 60,000 (TI) with 20,000 (LP).
- After the land: sha to the lead; remove core-gaparc and its host copies, branches core-stack, core-stack-pre, core-tightcorner, core-runon, core-tight5, core-fil3 and their parked copies, vibe2 ~/tmp/core/ref,
  ymini tmp/core-s4/{hang,hangq,meas,negk,TC,why}, ymini2 tmp/core-s4/{why,WB,WC}.

## 2. core-leftpick = parked/core-leftpick, in core-gentle, on the stack: two commits
- **Two edges in line on different faces are refused** (part of FILLET-FACE-CHAIN-VERTEX's rest), as live: blend_section.rs `junction` where no ball touches all the faces, detail.rs `left_sharp` where OCCT leaves a picked edge sharp.
  No saved document may turn into an error in .lx.sh, else a ScopeRule.
- **CHAMFER-FAIL-RETRIES, the half that is kept** ("WIP core: a chamfer too wide for its faces says so sooner"): `face_reach` asks the farthest points first, the same answer. The other half (no retries where `too_wide()`) is dropped: 4 of
  9,283 chamfer picks at 1.5 and 4 mm that build now fail without them (clamp-guillem, clamp-hms twice, mounting-plate-giana). The ticket is closed in the commit; worktree core-tight5 and parked/core-widechamfer are gone.
- Left: read .lx.sh and .sp.sh, reword the WIP commit with the plate's measured times (.plate.py, 7 mm; v0.4.111 on vibe 300 ms), land after the stack.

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
