# core: state

Rulings: docs/DECISIONS.md. Ids: /root/lead-scratch/roster.md only. History: docs/handoff/archive/core.md and this file's git log.

## In order (lead 21:4x, 12-25)
0. **0047 LANDED 22:52 as 46da86ae** (FILLET-RANDOM-STANDOFFS closed). To clean, one name at a time after looking inside: branch core-stand, parked/core-stand, ymini2 core-stand (its target), ymini core-stand47, spark ~/keep/core/p47; vibe2 agents/core-stand only after item 1.
1. **KNIFE-KEPT-EDGE** = parked/core-marks 74148875fa, worktree core-stand, branch core-marks, one commit on top of the landed 0047 (rebase drops that one). Our marks on edges weren't in OCCT's binary format, so a reopened body lost them; io.cpp writes them after BinTools' bytes. Done (vibe2, p47/m1.log): the new test passes; c2-hunting-knife's Part 3 has 36 edges and 22 vertices both built and reopened (35 and 21 before). Still running at 22:53: all kernel tests (unit core-m1b, last lines of m1.log). Then g++-13, land, clean up.
2. **FILLET-FACE-CHAIN-VERTEX QUEUED 22:5x as cef5429a** (2 commits, worktree core-chainv). 4,889 picks: none lost, 2 differ, both looked at by face: the lip (-300, 429.1633, 325), as wanted, and c2-tpd-fillet-variable (-70, 37.143, 4.9593), which is chance on main too: new ticket FILLET-RANDOM-TPD (P2). The six grooved picks are as on main. Parity 16179 = 16179, 0 shapes, 0 slower, 166 + 877 tests. When LANDED: remove the worktree, branch, parked/core-chainv, the copies on ymini and ymini2; then rebase core-vertex and drop its first two commits.
3. **core-regr (P1 FILLET-AFTER-DELETED) goes ahead of everything as soon as bool says its spline part is on main.** See below.
4. **Blade, then the work jumps** (both in core-vertex = parked/core-vertex b540b74068). See below.

## core-regr (parked/core-regr 513882dabf = local branch core-regr; no worktree now)
- Cause: DeclineMemo in kernel/src/boolean.rs lived for the whole session. Fix: `DeclineScope` around one feature's evaluation. Rule in DECISIONS 12-25 11:55.
- When bool lands: `git worktree add ../noshape-wt/core-regr core-regr`, rebase (bool's stack touches the same late-decline test: small conflict), scripts from core-scratch/reg1225/wt (they name tmp/core-s4, which is gone: use core-keep and build the baselines again).
- Then: .pr.sh (rail, kernel, model, picks), .p2.sh (pairs in both orders, Shell's Boolean steps in the path, reopened too), .dg.sh (cf-straight-spline against v0.4.113 with at most 0.1 s or 20 % more; parity, shapes, times), bool's full gate, clippy, land, close the ticket.
- The fix alone passed: 4,216 picks none lost, 2 differ (the rail's edge Error -> Ok; c2-tpd-fillet-variable (-70, 37.143, 4.9593) 0.001 mm³); 195 documents 0 differ, 0 slower; pairs 641 same, 1 = the standoffs' chance (gone with 0047). Look once at the 3 extra model lines of its parity run. With bool's part cf-straight-spline is 3.8 s (6.6 on v0.4.113, bool's figures).

## Blade: FILLET-FACE-FOOT-LOOP and FILLET-FACE-LOST-EDGE
- Live (live/core/fillet-foot-loop-1225): the side face rounds the top loop and the foot's sides and back arc; the front arc stays sharp, 17.206 mm. Areas over [30.077, 30.077, 10.1678, 14.0489], under [1.623, 1.623, 4.5995]. Test: features_a a_blades_side_is_rounded_with_its_almost_flat_foot_edge.
- Causes so far: the chain ran on along the front arc, whose angle turns from convex to concave (no ball rolls there): tried again without it (`turns_over`, `chain_to_turned`); contacts past both joints within 1e-8 m are taken on their own faces' surfaces carried on; blend_direct.cpp knew the round only by exact names (`round_from` now: faces 10 times further off than the rest); and its snap (0.0218 mm) was wider than the tools' sides (0.016 mm): snap = narrowest/4 there (b540b74068).
- Guard: `sections` refuses a result whose picked sharp edge still stands (`left_sharp`). v0.4.113 gives a wrong Ok there. It should also refuse FILLET-OPEN-BODIES-0113 cases 1 and 2 (linear rail edge (-91.0196, -1.4909, 0.0869), 2 and 0.5 mm): not tried.
- **22:11 (spark, w6.log; whole log core-scratch/foot/l6.log):** the direct build now splits the faces, but the solid is open at both ends of the foot's sides (y = +-26). The contacts cross the slanted joints 2 to 37 um away from the edge's vertex; there the side's strip lies over the next wall (7e-6 mm off it, by hand) and nobody cuts it (lies_on samples a 12 x 12 grid, none in the last 9 um), and the tangent section of round and wall is no use. Idea, not tried: end both tools at a slanted section through the two points where the contact lines cross the joints, so no strip runs past a joint (ball_tools' junction balls). One more thing not understood: on part face 2 the 2.32 mm2 piece is neither printed as dropped nor joined. spark's core-vertex target is warm (.w4.sh); the vibe2 run was stopped. If the foot takes much longer, land the guard alone first (it turns a wrong Ok into an Error: name each pick).
- Then all picks (look at every changed one), shapes, parity, times; g++-13; no bool gate for the fillet builders alone.
- FILLET-OPEN-BODIES-0113 case 3 (cli-draft-segv face (-60, 19.8202, 6.0473), 0.5 mm): OCCT's corner filling at the four-edge vertex (-60, 37, 0) is folded and the mesh drops a triangle; right is that both cylinders run on past the vertex and cross.
- cli-suppress-stall's face (two rims' rounds overlap from 0.854 mm): live refuses too from there on (17:12, live/core/narrow-chamfer-rims-1225): settled, say so in the ticket. cli-delete-crash's face (cone sector between chamfered walls): right volume not worked out.

## FILLET-WORK-JUMPS (96d5fd99bc and the bounds in b540b74068)
- Cause: steps of pool threads weren't counted. Largest that came out over 221 documents: concave tries 194,377, square corners 44,754, rolled off 59,499, roll off 28,166, boolean.offset 151, defeature 90,157, draft 580; the bounds are at least 3 times that.
- Next: time the refused picks (at most 0.3 s over v0.4.113; c2-config-parts-nuts face (0.0304, -0.0493, 2.0303) spends its whole bound), own commit, picks, shapes, parity, times, g++-13, bool's gate (boolean.cpp).

## Next
FILLET-BESIDE-CURVED-WALL has a first attempt, not built: core-scratch/curved/detail.rs against detail.orig.rs (core-chainv's): balls rolling on the curved wall instead of the section against its tangent plane. Check the 12 picks and a_plates_end_beside_a_round_boss.
FILLET-BESIDE-CURVED-WALL, FILLET-REFUSAL-MINUTES, FILLET-FAIL-BOUND-SPEED, TRUNKHANGER-15-TJUNCTION-CONIC, FILL-PLATE-EDGE-KINDS, FILL-SHAPE-AREA, FILL-G0-LAYOUT, IMPELLER-47-SPEED; P3 RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. BRITATAP-FILL-VOLUME stays parked.

## Waiting on others
bool (its stack, then core-regr). live2 (relay/live2-c153-0750.md): Move face's Rotate angles. Branches core-th, core-lnseam, core-fillg0 hold work that isn't on main: keep.

## How to run
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host. Long jobs as a systemd unit; p47/wait.sh <unit> <log> waits.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep (ymini docs 221, ymini2 q252 195). Everything under tmp and agents/*/target there is deleted after an idle hour when the disk is over its cap.
- Gates: model-core only: Mac parity + model-core --lib + model --test all. Fillet builders: also kernel tests, g++-13, shapes.py. Surface builders: patches.py. build.cpp, boolean.cpp, shell, crates/brep: bool's gate (p47/gate has one with shells first, then the verdict). Every fillet land: all picks, and each changed pick's faces looked at.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`.
- One pick with faces and debug lines: core-scratch/c114/ob.py (FACES=1 BLEND=1).
- Private documents: mode-700 copies on vibe2 only, deleted after.

3. **core-regr (P1 FILLET-AFTER-DELETED) goes ahead of everything as soon as bool says its spline part is on main.** See below.
4. **Blade, then the work jumps** (both in core-vertex = parked/core-vertex b540b74068). See below.

## core-regr (parked/core-regr 513882dabf = local branch core-regr; no worktree now)
- Cause: DeclineMemo in kernel/src/boolean.rs lived for the whole session. Fix: `DeclineScope` around one feature's evaluation. Rule in DECISIONS 12-25 11:55.
- When bool lands: `git worktree add ../noshape-wt/core-regr core-regr`, rebase (bool's stack touches the same late-decline test: small conflict), scripts from core-scratch/reg1225/wt (they name tmp/core-s4, which is gone: use core-keep and build the baselines again).
- Then: .pr.sh (rail, kernel, model, picks), .p2.sh (pairs in both orders, Shell's Boolean steps in the path, reopened too), .dg.sh (cf-straight-spline against v0.4.113 with at most 0.1 s or 20 % more; parity, shapes, times), bool's full gate, clippy, land, close the ticket.
- The fix alone passed: 4,216 picks none lost, 2 differ (the rail's edge Error -> Ok; c2-tpd-fillet-variable (-70, 37.143, 4.9593) 0.001 mm³); 195 documents 0 differ, 0 slower; pairs 641 same, 1 = the standoffs' chance (gone with 0047). Look once at the 3 extra model lines of its parity run. With bool's part cf-straight-spline is 3.8 s (6.6 on v0.4.113, bool's figures).

## Blade: FILLET-FACE-FOOT-LOOP and FILLET-FACE-LOST-EDGE
- Live (live/core/fillet-foot-loop-1225): the side face rounds the top loop and the foot's sides and back arc; the front arc stays sharp, 17.206 mm. Areas over [30.077, 30.077, 10.1678, 14.0489], under [1.623, 1.623, 4.5995]. Test: features_a a_blades_side_is_rounded_with_its_almost_flat_foot_edge.
- Causes so far: the chain ran on along the front arc, whose angle turns from convex to concave (no ball rolls there): tried again without it (`turns_over`, `chain_to_turned`); contacts past both joints within 1e-8 m are taken on their own faces' surfaces carried on; blend_direct.cpp knew the round only by exact names (`round_from` now: faces 10 times further off than the rest); and its snap (0.0218 mm) was wider than the tools' sides (0.016 mm): snap = narrowest/4 there (b540b74068).
- Guard: `sections` refuses a result whose picked sharp edge still stands (`left_sharp`). v0.4.113 gives a wrong Ok there. It should also refuse FILLET-OPEN-BODIES-0113 cases 1 and 2 (linear rail edge (-91.0196, -1.4909, 0.0869), 2 and 0.5 mm): not tried.
- **22:11 (spark, w6.log; whole log core-scratch/foot/l6.log):** the direct build now splits the faces, but the solid is open at both ends of the foot's sides (y = +-26). The contacts cross the slanted joints 2 to 37 um away from the edge's vertex; there the side's strip lies over the next wall (7e-6 mm off it, by hand) and nobody cuts it (lies_on samples a 12 x 12 grid, none in the last 9 um), and the tangent section of round and wall is no use. Idea, not tried: end both tools at a slanted section through the two points where the contact lines cross the joints, so no strip runs past a joint (ball_tools' junction balls). One more thing not understood: on part face 2 the 2.32 mm2 piece is neither printed as dropped nor joined. spark's core-vertex target is warm (.w4.sh); the vibe2 run was stopped. If the foot takes much longer, land the guard alone first (it turns a wrong Ok into an Error: name each pick).
- Then all picks (look at every changed one), shapes, parity, times; g++-13; no bool gate for the fillet builders alone.
- FILLET-OPEN-BODIES-0113 case 3 (cli-draft-segv face (-60, 19.8202, 6.0473), 0.5 mm): OCCT's corner filling at the four-edge vertex (-60, 37, 0) is folded and the mesh drops a triangle; right is that both cylinders run on past the vertex and cross.
- cli-suppress-stall's face (two rims' rounds overlap from 0.854 mm): live refuses too from there on (17:12, live/core/narrow-chamfer-rims-1225): settled, say so in the ticket. cli-delete-crash's face (cone sector between chamfered walls): right volume not worked out.

## FILLET-WORK-JUMPS (96d5fd99bc and the bounds in b540b74068)
- Cause: steps of pool threads weren't counted. Largest that came out over 221 documents: concave tries 194,377, square corners 44,754, rolled off 59,499, roll off 28,166, boolean.offset 151, defeature 90,157, draft 580; the bounds are at least 3 times that.
- Next: time the refused picks (at most 0.3 s over v0.4.113; c2-config-parts-nuts face (0.0304, -0.0493, 2.0303) spends its whole bound), own commit, picks, shapes, parity, times, g++-13, bool's gate (boolean.cpp).

## Next
FILLET-BESIDE-CURVED-WALL has a first attempt, not built: core-scratch/curved/detail.rs against detail.orig.rs (core-chainv's): balls rolling on the curved wall instead of the section against its tangent plane. Check the 12 picks and a_plates_end_beside_a_round_boss.
FILLET-BESIDE-CURVED-WALL, FILLET-REFUSAL-MINUTES, FILLET-FAIL-BOUND-SPEED, TRUNKHANGER-15-TJUNCTION-CONIC, FILL-PLATE-EDGE-KINDS, FILL-SHAPE-AREA, FILL-G0-LAYOUT, IMPELLER-47-SPEED; P3 RAIL-EDGE-FILLET-SMALL, KNIFE-KEPT-EDGE, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. BRITATAP-FILL-VOLUME stays parked.

## Waiting on others
bool (its stack, then core-regr). live2 (relay/live2-c153-0750.md): Move face's Rotate angles. Branches core-th, core-lnseam, core-fillg0 hold work that isn't on main: keep.

## How to run
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host. Long jobs as a systemd unit; p47/wait.sh <unit> <log> waits.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep (ymini docs 221, ymini2 q252 195). Everything under tmp and agents/*/target there is deleted after an idle hour when the disk is over its cap.
- Gates: model-core only: Mac parity + model-core --lib + model --test all. Fillet builders: also kernel tests, g++-13, shapes.py. Surface builders: patches.py. build.cpp, boolean.cpp, shell, crates/brep: bool's gate (p47/gate has one with shells first, then the verdict). Every fillet land: all picks, and each changed pick's faces looked at.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`.
- One pick with faces and debug lines: core-scratch/c114/ob.py (FACES=1 BLEND=1).
- Private documents: mode-700 copies on vibe2 only, deleted after.
