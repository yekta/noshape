# core: state

Brought up to date 06:14 UTC, 12-25.
v0.4.113 is cut, the land queue is open. The GCC 13 check on vibe2 is allowed again. A finding of qa on a release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
Landed: the gentle Fill (c88e031fb4) and Move face turned over (abb7d9f9e4), both cleaned up.

**Lead, 12-25:** the 33 refused fillet picks are exempt (DECISIONS); the 34th, standoffs' circle, is FILLET-WIDER-THAN-CHAMFER (P3, mine). Order: (1) fillet picks with the lower step limit, none that built may fail; (2) queue the
wide chamfer's half once picks and documents show no loss; (3) core-leftpick by live's rule; then the next P1/P2 import or modelling ticket. ymini and ymini2: at most one ticket on each.

## Running now (06:14; systemd units on this machine, started 06:12:31 after the 06:10 restart; one job each, no duplicates, nothing had finished before)
- All three from worktree core-reach (parked/core-reach: main + the kept half of the wide chamfer). Scripts also in core-scratch/reach/scripts.
- **core-r-fi**, ymini2, /tmp/core-fi.log: parity against TI, the fillet picks against this morning's (.kept-fillet.json: 4,234 picks, 2,535 Ok, 4 left out because they took over 60 s), shapes, times. Ends with "## FI DONE".
- **core-r-ch**, ymini, /tmp/core-ch.log: chamfer picks at 1.5 and 4 mm against main's kept results, 12 mm beside TI, then the 7 mm plate's time. Ends with "## CH DONE".
- **core-r-sp**, spark, /tmp/core-sp.log: clippy, model-core, features_. Read the rc lines.

## 1. The step limit and the wide chamfer's half (core-reach)
- WORSE lines in the fillet picks = losses: raise MixedCorners::ThirdUnpicked (detail.rs, 20,000) just enough. Nothing in the fillet path calls the changed `face_reach`, so one build answers both questions. Try the 4 left-out picks alone.
- No WORSE or DIFFERS in the chamfer picks, no document changed: give the WIP commit its real message with measured times (core-leftpick's run: 7 mm plate 40.8 -> 32 ms on ymini2) and land it; it closes CHAMFER-FAIL-RETRIES.
- The refused picks with their reasons: vibe2 ~/keep/core/picks/refused-34.md (qa knows), copy in core-scratch/duct/new.

## 2. core-leftpick = parked/core-leftpick, in core-gentle: live has answered, the rule is written, NOTHING of it built or tested yet
- **Live's rule** (live/core/line-edges-tilt-1225, relay file 06:08): two edges in line on different side faces are rounded together only if the two rounds end within 0.01 mm of each other at the joint (0.0099 builds, 0.0103 refused) and the
  sides are less than about 7 degrees apart (6 builds, 8 refused). Else "Failed to fillet selections.", with propagation too. One half alone always builds; the half that sticks out further is rounded on over the other.
- Now in code: `meet_in_line` (blend_section.rs) in `junction`; `sharp_edges` (detail.rs) keeps seams and smooth edges out of `left_sharp`. By reading, that seam is why whole-face picks were lost (173 of the 183): a picked cylinder face
  brings its seam, which stays. Not confirmed by a run.
- Next: `rb.sh bash .lt.sh` in core-gentle (live's table as a new test of 14 cases, the lip, the blades; prints each joint's gap and angle), then the whole .lx.sh again. The blade must build, and cli-suppress-stall Fillet 10,
  knifehandle Fillet 2 and britatap Fillet 1 must stay as they are. The 133 "NOT MEASURED" of the last run are still unexplained, 57 of them were never tried in one of the versions (.lx.sh runs with CAP 150).
- After it has landed or is dropped: remove core-gentle with its host copies (spark, vibe2, ymini, ymini2), one name at a time, after a look inside; tmp/core-s4 LP too.

## 3. FILLET-WIDER-THAN-CHAMFER: the plain case is core-scratch/why34/plain/chf.py (exact volumes in it); `rim_tools` needs a wedge between a cylinder and a cone, cut by what lies past the chamfer

## 4. Next
- FILLET-REFUSAL-MINUTES: a bound for every tool Boolean (FILLET-FAIL-BOUND-SPEED: FILLET_WORK = 50000 in features.cpp; the saved documents' 121 builds take 7,433 at most, .lx.sh lists all picks') (blend_section.rs tools_boolean; TOOLS_WORK is gone; a bound makes them run on one thread, 3 times as long, so weigh that) from .chk0.sh's "tools work" list, well above the largest accepted, with core-scratch/ref/v2.sh and ref/syn.py; the
  hanging picks (timed by .hang.sh, /tmp/core-chain2.log): c2-surf-workshop-loft (41.4094, 21.7199, 30.8378) and (43.6064, 0, 35.9207), c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring. Own commit.
- Oldest open P2s of mine that are real: IMPORT-ANALYTIC and IMPORT-SPLIT-TOUCHING-LOOPS were already fixed on main and are closed. P3: RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. IMPELLER-47-SPEED.
- The draft fix is on main (b1c61bcf6c, was parked/core-t2red a9ea39e380). If bool asks about c2-impeller-loft's two fillets ("Ansaugflansch zum Gehaeuse", "Flansch zum Stroemungskanal"): find out whether they run out of steps.
- Requests to live2 go at the end of /root/lead-scratch/relay/live2-c153-0750.md; two open (Move face Rotate angles; a round wider than its chamfer).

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
