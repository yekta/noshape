# core: state

(12-28 01:44; written by core. Older notes, all of them: docs/handoff/archive/core.md, newest on top. Logs and scripts: /root/core-scratch/p47, its STATE.md has every step.)

## Orders (lead, 12-28)
- The pattern bugs, then core-tight2, then the 5 s of Enclose over crossing sheets. After that core-finwall, core-rimspeed.
- No ymini until 17:40 UTC (the user). Runs go to ymini2 or spark with `NOSHAPE_RB_ONLY=1`; vibe2 not while the release runs; no long probes on vibe.
- Enclose's thin strip stays a part of its own: live makes one down to 0.00005 mm³, drops it at 0.000005 and never refuses.
- One line to the lead and qa BEFORE a land that adds or removes a part in a real document, also when it's right.
- core-tight2: each of the 33 blocks' volumes against the exact value; no block that is right today may change; a corner that can't close must not be Ok with a wrong volume. If refusing it turns a saved document's Ok into an error, the case goes to the lead first.

## On main
The speed fix for fillets (dock, pulley, groove) 1f8004176a; Enclose's second build of crossing sheets 556c76083e (in v0.4.120).

## In flight (each parked on origin, to land in this order)
1. **parked/core-patrib c0caf4bf25** (on 7915d0c8): PATTERN-RIB-LOSES-ROUNDS, PATTERN-GROOVE-NOT-COPIED, FILLET-RUNS-ON-AT-A-CORNER. Green: parity, times (221 documents, 0 slower), assembly, 911 model tests. Waits for core-splineend's changed corner test and bool's picks (asked for on core-mixcorner, which holds both). Land: worktree core-rimseam on branch core-patrib, `p47/landpat.sh go`.
2. **parked/core-mixcorner 81e1522169** (on core-patrib): FILLET-NOTCH-AT-MIXED-CORNER where the wall stands out past the plate. Green: 912 model tests, parity 520 lines alike, 221 documents without a status change, 193 assembly tests, the impeller's fillets 0 of 48 slower in 4 turns. Left in the ticket: the whole top face.
3. **parked/core-splineend 85cdf9712e** (on core-patrib, worktree core-rimseam): FILLET-SPLINE-ROUND-AT-SMOOTH-JOINT. Tests: unit core-se on ymini2, p47/se.log "SE ENDED". Then parity, times, bool's picks. psui's assembly test `a_connector_on_a_spline_side_takes_its_first_edge` wants its case "front's top" back with this.
4. **parked/core-tight2 2889ac2097** (on main, worktree core-r3): FILLET-LEANING-WALL-SLIT, one more scale for the build, tried last, none for chamfers; 72 blocks in its test. Tests: unit core-ct3 on spark, p47/ct3.log "CT3 ENDED". Then the CLI, parity, crash957, times, bool's picks at 1 and 2 mm, the pedal's Fillet 3 with skasm's rule.
5. **parked/core-enc100 51987ec87d** (on main): Enclose's second build at 100 times the size, then 10. On the reported sheets the second build takes 1.6 s for 3.8, same bodies; made-up loops 4 to 8 µm apart close at 100 and not at 10. First tests: unit core-e1 on spark, p47/e1.log "E1 ENDED". Then parity, times, the reported document on vibe2, bool's gate (kernel C++).
6. **parked/core-finwall 5ddb74bf2a** (worktree core-sliv6, detached; its branch core-loft3 is kept): FILLET-FIN-THROUGH-THIN-WALL, FILLET-THIN-RIB-UNCHANGED. Checks: unit core-f6 on ymini2, p47/f6.log "F6 ENDED". Conflicts with core-tight2 in features_a.rs only. Left: ribs of 0.1 mm (live ends the round on the rib's top) and of 0.08 mm and less (live fails).
7. **parked/core-rimspeed b1daa9194d** (blend_direct.cpp): 52 rims 9.07 to 5.97 s in one replay run, the same body to the byte. Not built with cargo.

## Next
- Loft and STEP tickets: branch core-loft3 (loft 7587dd0b22, STEP 4abbc6ec90); left: a real export, a rebase, one land each.
- FILLET-VARIABLE-CLOSED-LOOP and FILLET-LOOP-ROUND-CORNER (parked/core-loopvar4 cf4d44481a, never built with cargo; the cause is in the archive), SHELL-NUTS-MEMORY, parked/core-sliv8 c14c08e475, FILLET-LOST-SINCE-113, FILLET-MANY-RIMS' follow-ups, FILLET-OVER-CUTS-SLOW, FILLET-STEP-UNDER-RADIUS, FILLET-SLIGHT-INWARD-CORNER, CHAMFER-BOSS-PLATE-HOLE.
- Infento: INFENTO-PEDAL-FILLET (skasm's edge rule first), INFENTO-1DC32B-PARTS, INFENTO-EXTRUDE-51-SLIT-ARC (parked/core-e51).
- GOGGLES-SPLITS-AND-SPEED last. BRITATAP-FILL-VOLUME stays parked.

## Rules learnt
- Work limits of a fillet's tries, counted on all threads: ThirdUnpicked 260k, ThirdUnpickedSquare 125k, ROLL_OFF 20k, ROLLED_OFF 75k; one Boolean in such a try 150k, with more than 8 lofts 30k. After any change of a limit crash957 runs 48 times on 1, 2, 3 and 8 threads first.
- OCCT carries a round on past a corner of up to 5.73 degrees; live stops from 0.1. Our own smooth limit is 1.15.
- Mixed corner: where the third edge is convex the concave round goes first, where it is concave the convex one.
- `working_scale()` is 1000 (mm). A body valid in metres can still have a face that takes no mesh: test the mesh, not only `is_valid`.
- uip-box.stl isn't synced to the Macs, so `an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it` fails there.

## How to run
- `NOSHAPE_RB_ONLY=1 NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; other env prefixes don't reach the host. Long jobs as a systemd unit; `p47/any.sh "<log>:<marker>"` waits.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep (ymini 221 documents, ymini2 195).
- Gates: model-core only: Mac parity, model-core --lib, model --test all. Fillet builders: also kernel tests, g++-13 (`core-scratch/g13/g.sh`), shapes, picks. build.cpp, boolean.cpp, shell, crates/brep: bool's gate. Every fillet land: all picks, each changed pick's faces looked at, feature times (20 % and 0.1 s).
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`. One pick with faces and debug lines: core-scratch/c114/ob.py (FACES=1 BLEND=1); `NOSHAPE_BLEND_DEBUG=1`, `NOSHAPE_PATTERN_TRACE=1`.
- Private documents: mode-700 copies on vibe2 or vibe only, deleted after.
