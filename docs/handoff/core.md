# core: state

Rewritten 20:35 UTC, 12-24.
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh takes <host> <core-name>, one host a call. Kept data: ~/keep/core on the hosts.
Lead 20:27: the dock (landed 20:22, 479a8b793f) is on the 05:00 list. The stack lands only after the lead has named the 05:00 candidate (about midnight), for the release
after it. spark is bool's until about 23:00, ymini2 qa's: tests on ymini. If a saved document changes shape, name it and say which shape is right. While runs wait:
RAIL-EDGE-FILLET-SMALL (the 1 mm case is in the stack), then FILL-G0-LAYOUT. A finding of qa on the release comes before everything.
**parked/core-t2red = a9ea39e380 (the draft fix): bool's gate tests that exact commit; don't rebase it or push to it.**

## Runs going on by themselves (after a restart check them with ps here and on the host)
- ymini, core-tight5: .chk.sh TI = .m8.sh (the fillet tests), .bld4.sh (cli, parity binary, parity against DB), .chk0.sh (fil1 picks, shapes, the tools' work, times against
  main and v0.4.111), then .pick.sh TI 0/2 and 1/2: all in /tmp/core-tick.log. ymini has q252 (195 documents), DB, DK, TI, r111cli in tmp/core-s4.
- The matrix' "slower?" lines are the Mac's load: time them in turns (.turns.sh); "never tried": .miss2.sh with the documents.

## In flight: the stack, branch core-stack (parked/core-stack, checked out in core-gaparc), five commits on 479a8b793f, tickets closed in each
1. HELIX-START-ANGLE. 2. RAIL-EDGE-FILLET-ALONE at 1 mm (0.1 mm: RAIL-EDGE-FILLET-SMALL, P3). 3. FILLET-TIGHT-CORNER, six cases as live.
4. FILLET-RUN-ON-OVERCUT (walls_past / stopped_at in blend_section.rs) and FILLET-L-CORNER (concave_first's beside_unpicked in detail.rs).
5. NEW, untested at 20:35: the L corner on one side (live/core/fillet-l-corner-1224; core-scratch/duct/lc.py runs all 12 cases through a CLI): concave_first runs before OCCT
   (inner + one side edge: a torus, no B-spline patch), at_concave_arc (an arc of the inner round picked alone rolls off at both ends; the side edge alone is an error as
   in live). Its test holds every one of live's cases; live's volume of the inner face is 0.05 to 0.1 mm3 off, its STEP measures as ours.
Commits 1 to 4 = core-fil3 a05a86c37d (core-tight5, where 5 lies uncommitted), tested: model-core 166, model 870, kernel 762, GCC 13, parity as the dock. No C++ in the stack.
STILL OPEN: .chk.sh TI and the matrix on ymini. Then: TOOLS_WORK (blend_section.rs, still u64::MAX / 2) from .chk.sh's "tools work" list, well above the largest accepted,
with FILLET-REFUSAL-MINUTES' cases (core-scratch/ref/v2.sh, ref/syn.py; the matrix found more picks over 120 s, in main too: c2-surf-workshop-loft (41.4094, 21.7199, 30.8378),
c2-config-parts-nuts face (3.0311, -1.75, 2.0303), c2-config-parts-screws, cf-wave-spring) or as its own commit after the stack. All green and the 05:00 candidate named: rebase, land.sh from core-gaparc. Then remove core-tight5, core-gaparc, their host copies, branches core-tightcorner, core-runon, core-dockspeed, core-fil3, and vibe2 ~/tmp/core/ref.
Not solved: the duct's eS + eF with propagation still leaves eF out without a word (live: Error), F on is 22 faces for live's 20 (FILLET-FACE-CHAIN-VERTEX).
live2 doesn't read REQUESTS.md any more: requests go at the end of /root/lead-scratch/relay/live2-c153-0750.md. Both of core's are answered.
bool's stack carries a9ea39e380; qa sees two fillets of c2-impeller-loft fail with it ("Ansaugflansch zum Gehaeuse", "Flansch zum Stroemungskanal"): if bool asks,
help find whether they run out of steps.

## Next
0. FILL-UV-FLAT is in (live/core/fill-uv-flat-1224, one take). (FILL-G0-LAYOUT: mirroring the cases explains nothing (uv/j9.py); the 10 mm arches carry a quartic part as large as the misfit. Asked live2 for flat ones, FILL-UV-FLAT; then uv/j8.py again.)
1. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end): live's plane isn't the rim's least-squares plane (D60 0.327 -> 0.111 mm with another
   one), and the shift isn't a quadratic form of the heights. FILL-UV-STEP is in: the drift is smooth in the height, but at 5 and
   20 mm the axes are the mirror image of those at 2.5, 10, 15: mirror the cases into one frame, then try the quadratic form again (uv/j8.py).
2. FILLET-FACE-CHAIN-VERTEX (P2): live rounds the whole chain of the duct's lip (20 faces, live/core/fillet-face-chain-duct-1224).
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
