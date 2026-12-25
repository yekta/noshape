# core: state

Brought up to date 07:15 UTC, 12-25.
v0.4.113 is cut, the land queue is open. The GCC 13 check on vibe2 is allowed again. A finding of qa on a release comes before everything.
08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
Landed: the gentle Fill (c88e031fb4) and Move face turned over (abb7d9f9e4), both cleaned up.

**Lead, 12-25:** the 33 refused fillet picks are exempt (DECISIONS); the 34th, standoffs' circle, is FILLET-WIDER-THAN-CHAMFER (P3, mine). Order: (1) fillet picks with the lower step limit, none that built may fail; (2) queue the
wide chamfer's half once picks and documents show no loss; (3) core-leftpick by live's rule; then the next P1/P2 import or modelling ticket. ymini and ymini2: at most one ticket on each.

## Running now (systemd units on this machine)
- **core-n-nl4**, ymini2, /tmp/core-nl.log: core-leftpick's whole check (.nl.sh = .nr.sh tests, all green, then .ln.sh: parity against TI, fillet picks against .kept-fillet.json, shapes, times). Ends with "## LN DONE".
- **core-r-m3**, ymini, /tmp/core-m3.log: the 12 fillet picks the kept run never tried (c2-surf-workshop-loft, cf-wave-spring), main before the lower step limit (DM) against RC. Ends with "## M3 DONE".

## 1. The step limit and the wide chamfer's half
- The wide chamfer's half is QUEUED as ae183fde (core-reach): chamfer picks at 1.5, 4, 12 mm none lost, shapes 0 of 3,118 features differ, times fine. After LANDED remove core-reach, parked/core-reach, its host copies (spark, ymini, ymini2) and tmp/core-s4 RC.
- Lower step limit: 4,218 fillet picks, none that built fails; four that hung for minutes now end in an error. Open: the 12 picks of core-r-m3. A WORSE there: raise MixedCorners::ThirdUnpicked (detail.rs, 20,000) just enough.

## 2. core-leftpick = parked/core-leftpick, in core-gentle (with FILLET-WIDER-THAN-CHAMFER's round on it): tests green, whole check running
- Live's rule (live/core/line-edges-tilt-1225) decides in `junction` only (`meet_in_line`); at wide angles ours still rounds both halves where live refuses (AGENTS.md: refusals aren't targets). `left_sharp` counts the edges at a pick before and after (a touching part has its own edge there).
- The wide round: `coaxial_round` + `past_narrow` (blend_section.rs), live's six cases as a test. A ball that ends within 0.0004 mm of the rim meets the rim itself; else the tool runs on 0.01 mm out of the part.
- In the whole check: cli-suppress-stall Fillet 10, knifehandle Fillet 2 and britatap Fillet 1 must stay as they are, no pick lost, times. Then .lc.sh (chamfer picks 1.5 and 4 mm against the kept ones). The kept chamfer results are from before the landed stack: c2-duct-multipart's lip face and cli-delete-crash's two picks differ from them on main too.
- Then: rebase (drop 5f95adf5dd once core-reach is on main), two commits, close FILLET-WIDER-THAN-CHAMFER, clippy, land; remove core-gentle with its host copies (spark, vibe2, ymini, ymini2) one by one after a look inside, tmp/core-s4 LP, LN.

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
