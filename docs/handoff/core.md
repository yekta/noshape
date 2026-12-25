# core: state

Brought up to date 08:01 UTC, 12-25.
v0.4.113 is cut, the land queue is open. The GCC 13 check on vibe2 is allowed again. A finding of qa on a release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
Landed: the gentle Fill (c88e031fb4) and Move face turned over (abb7d9f9e4), both cleaned up.

**Lead, 12-25:** the 33 refused fillet picks are exempt (DECISIONS); the 34th, standoffs' circle, is FILLET-WIDER-THAN-CHAMFER (P3, mine). Order: (1) fillet picks with the lower step limit, none that built may fail; (2) queue the
wide chamfer's half once picks and documents show no loss; (3) core-leftpick by live's rule; then the next P1/P2 import or modelling ticket. ymini and ymini2: at most one ticket on each.

## Landing: core-leftpick with the wide round (worktree core-gentle, parked/core-leftpick 4c514b7e5a, one commit)
- land.sh was started 08:0x, /tmp/core-land-lp.log (must say QUEUED). Tests, clippy, parity, shapes (0 of 3,118 features differ), times and chamfer picks are clean; closes FILLET-WIDER-THAN-CHAMFER.
- Of 4,218 fillet picks 16 that were Ok are refused now (183 before). Ten checked one by one: main left at least one picked edge sharp in each, bracket03-mattie and the standoffs' top circle rounded nothing at all. The other six are the same picks with
  the other propagation or their mirror images. Tell the lead at the land, also that ours keeps rounding both halves at wide angles where live refuses.
- After LANDED: remove core-gentle, its host copies (spark, vibe2, ymini, ymini2: one by one after a look inside; save .ln.sh .lc.sh .nl.sh .nr.sh .why.py .why.sh .common.sh .kept-*.json to core-scratch first), branch core-leftpick, parked/core-leftpick, tmp/core-s4 LP, LN, RC and lnw, rcw on both Macs.
- Done: the wide chamfer's half (e7e1591b, cleaned up). The lower step limit: none of the picks that built fails (the 12 untried ones too), the limit stays at 20,000. Nothing else of mine runs.

## 3. FILLET-FACE-CHAIN-VERTEX is next (the duct's lip underside with propagation): live takes the collinear edge along and builds a torus and a small cylinder at the vertex of four edges; core-scratch/duct/NOTES.md, live/core/fillet-face-chain-duct-1224

## 4. Next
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
