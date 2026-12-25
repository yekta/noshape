# core: state

Brought up to date 11:43 UTC, 12-25.
A finding of qa on a release comes before everything. 08:32:52, 12-24: I emptied ~/agents on vibe2 and spark by mistake. The lead runs the recovery: restore nothing, leave vibe2's ~/recovered-agents-1224 to qa. rmwt.sh takes one name and one host per call.
ymini and ymini2: at most one ticket on each.

## 1. FIRST (P1, lead 12-25): FILLET-AFTER-DELETED, a deleted fillet changes a later one in the same session
**The case**: c2-config-parts-linear-rail, 1 mm: fillet the top edge (-50, 0, 6.5) (pick 24 with propagation, 25 alone), delete it, then the edge (-8.9804, -1.4909, 0.0869) with propagation (pick 28; the other side (-91.0196, ...), pick 20, too). The second is refused every time ("too much work" at 40,000 steps); in a fresh session it builds. None of the other 26 earlier picks does it. A higher bound is no cure (refused at 15,000 too).
**Measured (ymini2, tmp/core-s4/pb; scripts also in core-scratch/reg1225)**
- The body is the same object before and after, with the same sums of tolerances, counts of curves, flags and no triangulation; its BRepTools text is the same to the byte. So no enlarged tolerances. Not excluded: differences below the text's 15 digits, state kept beside the shape, per-thread flags.
- The rounds' tools and all debug lines are the same up to the cut; only the cut (`fillet.tools`) runs on. It stays so for as long as the document is open; closing and opening a fresh copy in the same process cures it (once tried).
- NOSHAPE_BREP_NOCACHE=1 (our Boolean's kept form) changes nothing.
- 6 runs each: fresh 5,195 to 10,031 steps; after pick 24 over 40,000 (serial, as shipped), but 10,507 to 14,885 and Ok with OCCT's parallel mode on. TRAP: NOSHAPE_BOP_PARALLEL=0 turns it ON (only its presence counts).
**How common**: 156 ordered pairs in 80 documents (fillet A, delete, fillet B against B first): 0 differ, to the last digit; 22 more failed in the script (surfaces without a volume, fixed).
**Running** (local tasks; look at the hosts' queue if they are gone)
- /tmp/core-pr2.log (ymini2, .pr.sh + pb/pairs.py): up to 1,400 pairs, refused picks included; ends "## PR DONE", lines STATUS/FACES/VOLUME are finds.
- /tmp/core-dg3.log (ymini, .dg.sh: builds pb/dgcli from a probe that .dg.py patches into the host's copy only), then /tmp/s6.sh: the bodies in binary (dumpa/dumpb, md5) and a call stack every 1,000 steps (core-scratch/reg1225/sa fresh, sb after pick 24).
**Then**: where do sb's stacks sit that sa's don't? If the binary bodies differ, find what in pick 24's OCCT fillet writes to them (a copy for the fillet, as the lead suggests); if not, what is kept per shape or thread (OCCT patches 0001, 0025, 0027, 0029, 0035, 0037; OcShape's caches). Test: the pair on a synthetic rail.
**The step count that varies (FILLET-WORK-JUMPS)** is another matter: it also differs between fresh processes (1,281 to 10,102 over 20) and doesn't grow over five fillets in one process (6,915, 6,425, 6,869, 6,579, 1,891).

## 1b. core-regr LANDED 11:30 as d5e3896995 (in the 17:00 version)
All green: 875 model tests, 20 of 20 repeats, parity sums equal (2,562/2,681), 0 of 3,118 features differ in 195 documents, 0 slower. qa times crash957 again on the candidate (0.04 to 0.34 s, at the 0.3 s limit; ymini was busy).
The worktree core-regr is still used for the probes (.dg.*, .pairs.py, .pr.sh untracked). After the P1: remove it, branches (core-regr-pre too), parked/core-regr, the copies on ymini, ymini2, vibe2 and tmp/core-s4/regr, reg, pb on both Macs, ~/tmp/core/pb on spark.

## 2. core-leftpick (4c514b7e5a) LANDED 09:53 as 0aab51da
Not yet cleaned up: worktree core-gentle (uncommitted probe edits, not for landing: drop them), branch core-leftpick, parked/core-leftpick, copies on spark, vibe2, ymini, ymini2 (look inside each first), tmp/core-s4 LP, RC, lnw, rcw, LN. Only after 1's checks: r.py and t3.py load shapes.py from agents/core-gentle/src.

## 3. FILLET-FACE-CHAIN-VERTEX (the duct's lip underside): worktree core-vertex (branch core-vertex = parked/core-vertex, 1b383df074, on 4c514b7e5a), written, not yet built
- LN already gives both tori: -38.3463 mm3, 23 faces against live's -38.1136, 20 (small duct, 1 mm). Missing is only the small cylinder: the second pass also rounded the knife edge at the vertex from its wrong side.
- The change: `in_line` (four edges at a vertex: a concave pick, two convex ones in line) counts as a mixed corner, the knife edge stays out (`stands_out`), the edge in line is rounded first; in blend_section.rs `folds_back` lets the ball run straight on along the wall instead of round the arc's circle. It also holds the two fixes of 1 (drop them at the rebase).
- Test `a_lips_underside_is_rounded_with_the_edge_in_line_beside_it` (live's five cases, small and big duct).
- No ticket: its ymini2 one was used for core-regr and is gone. ymini2's agents/core-vertex/src holds core-regr's probe code, so a run syncs it again; script .v1.sh (= .v2.sh; copies in core-scratch/duct/scripts-1225): CLI, duct cases, tests.
- Then the whole check as .rg.sh, after the P1. core-scratch/duct/lv.py prints live's faces at a vertex.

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
