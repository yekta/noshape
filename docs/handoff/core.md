# core: state

Rulings: docs/DECISIONS.md. Ids: /root/lead-scratch/roster.md only. History: docs/handoff/archive/core.md and this file's git log.

## In order (lead, 12-25 23:2x: random-tpd before the blade)
0. 0047 landed as 46da86ae, cleaned up.
1. **KNIFE-KEPT-EDGE QUEUED as d10c63c2c7 (23:27)** (worktree core-stand, branch core-marks). Our marks on edges weren't in OCCT's binary format, so a reopened body lost them; io.cpp writes them after BinTools' bytes. Green: 782 kernel tests, g++-13, 221 documents built and reopened with 0 differing (without it only c2-hunting-knife). When LANDED: report, remove worktree core-stand, branch core-marks, parked/core-marks, copies core-stand on ymini, spark and vibe2, vibe2 ~/tmp/core/{knife,knife-doc,g13io}.
2. **FILLET-FACE-CHAIN-VERTEX in the queue as cef5429a (its batch started 23:03)** (2 commits, worktree core-chainv). 4,889 picks: none lost, 2 differ, both looked at by face: the lip (-300, 429.1633, 325), as wanted, and c2-tpd-fillet-variable (-70, 37.143, 4.9593), which is chance on main too: ticket FILLET-RANDOM-TPD (P2, below). The six grooved picks are as on main. Parity 16179 = 16179, 0 shapes, 0 slower, 166 + 877 tests. When LANDED: remove the worktree, branch, parked/core-chainv, the copies on ymini and ymini2; then rebase core-vertex and drop its first two commits.
3. **core-regr (P1 FILLET-AFTER-DELETED) goes ahead of everything as soon as bool says its spline part is on main.** See below.
4. **Blade, then the work jumps** (both in core-vertex = parked/core-vertex 49da88368c). See below.

## core-regr (parked/core-regr 513882dabf = local branch core-regr; no worktree now)
- Cause: DeclineMemo in kernel/src/boolean.rs lived for the whole session. Fix: `DeclineScope` around one feature's evaluation. Rule in DECISIONS 12-25 11:55.
- When bool lands: `git worktree add ../noshape-wt/core-regr core-regr`, rebase (bool's stack touches the same late-decline test: small conflict), scripts from core-scratch/reg1225/wt (they name tmp/core-s4, which is gone: use core-keep and build the baselines again).
- Then: .pr.sh (rail, kernel, model, picks), .p2.sh (pairs in both orders, Shell's Boolean steps in the path, reopened too), .dg.sh (cf-straight-spline against v0.4.113 with at most 0.1 s or 20 % more; parity, shapes, times), bool's full gate, clippy, land, close the ticket.
- The fix alone passed: 4,216 picks none lost, 2 differ (the rail's edge Error -> Ok; c2-tpd-fillet-variable (-70, 37.143, 4.9593) 0.001 mm³); 195 documents 0 differ, 0 slower; pairs 641 same, 1 = the standoffs' chance (gone with 0047). Look once at the 3 extra model lines of its parity run. With bool's part cf-straight-spline is 3.8 s (6.6 on v0.4.113, bool's figures).

## Blade: FILLET-FACE-FOOT-LOOP and FILLET-FACE-LOST-EDGE
- Live (live/core/fillet-foot-loop-1225): the side face rounds the top loop and the foot's sides and back arc; the front arc stays sharp, 17.206 mm. Areas over [30.077, 30.077, 10.1678, 14.0489], under [1.623, 1.623, 4.5995]. Test: features_a a_blades_side_is_rounded_with_its_almost_flat_foot_edge.
- Causes so far: the chain ran on along the front arc, whose angle turns from convex to concave (no ball rolls there): tried again without it (`turns_over`, `chain_to_turned`); contacts past both joints within 1e-8 m are taken on their own faces' surfaces carried on; blend_direct.cpp knew the round only by exact names (`round_from` now: faces 10 times further off than the rest); and its snap (0.0218 mm) was wider than the tools' sides (0.016 mm): snap = narrowest/4 there (b540b74068).
- Guard: `sections` refuses a result whose picked sharp edge still stands (`left_sharp`). v0.4.113 gives a wrong Ok there. It should also refuse FILLET-OPEN-BODIES-0113 cases 1 and 2 (linear rail edge (-91.0196, -1.4909, 0.0869), 2 and 0.5 mm): not tried.
- **Open at both ends of the foot's sides (y = +-26), understood 23:0x, two edits in 49da88368c, run 7 (23:31) doesn't compile: blend_section.rs:5929 `own` holds Shapes, not (index, Shape): fix, then core-scratch/foot/go.sh 8 (spark, ~25 min):** (a) back end: the line's ball reaches the slanted joint on the upper wall 8.7 um before the vertex and the one on the lower wall 2.4 um after it, so its strip lay over the next wall. New closure `joint` in ball_tools: the line's round ends at the first crossing, the arc's gets one more section there on the pair (line's lower wall, arc's upper wall): live's 0.0004 mm2 sliver at each end. (b) front end: the round runs out over the front arc's walls and cuts four triangles of 0.0003 mm2, at most 0.12 um deep; the inside test steps 1 um into the material and missed them: `past_shallow_round` in blend_direct.cpp asks on which side of the round the point lies, only for tools of almost flat edges (`shallow`). Not understood yet: part face 2's 2.32 mm2 piece neither dropped nor joined. The test run waits on spark (core-scratch/foot/go.sh 7 -> r7.log, l7.log; run it again if it died). If the foot takes much longer, land the guard alone first (a wrong Ok becomes an Error: name each pick).
- Then all picks (look at every changed one), shapes, parity, times; g++-13; no bool gate for the fillet builders alone.
- FILLET-OPEN-BODIES-0113 case 3 (cli-draft-segv face (-60, 19.8202, 6.0473), 0.5 mm): OCCT's corner filling at the four-edge vertex (-60, 37, 0) is folded and the mesh drops a triangle; right is that both cylinders run on past the vertex and cross.
- cli-suppress-stall's face (two rims' rounds overlap from 0.854 mm): live refuses too from there on (17:12, live/core/narrow-chamfer-rims-1225): settled, say so in the ticket. cli-delete-crash's face (cone sector between chamfered walls): right volume not worked out.

## FILLET-RANDOM-TPD (P2, before the blade; cause found 23:30 by reading, the replay is to prove it)
- Same cut, same input byte for byte: declined ("a piece's point on another solid's face") on 1, 2 and 4 threads, taken on 12. crates/brep/src/boolean.rs ~8040 `doomed` (672a3edb36): the first piece with no answer stops those not begun, each getting the same Decline untried; the rounds after it settle such a piece from a neighbour's answer, which is there only if that neighbour was done before. Not a work bound.
- Fix proposed: `doomed` only where no neighbour can settle the piece (none on its face sharing a section edge). Note and case for bool: core-scratch/tpd/for-bool.md, tpd/case. **Send it to bool only after its 2175fb83 fix is queued** (lead); bool's crate and gate.
- Queued on ymini2 from core-chainv (.tpd.sh, .tpd.py patch the host's copy and put it back; log core-scratch/tpd/r1.log): the case 6 times a run at 1, 2 and 12 threads with switches: `-` as is, `m` no crossings memo, `a` alongs sorted, `d` never doomed, `n` the fix. Expected: d and n one result at every thread count. If the Mac doesn't show the fault, run it on spark or vibe2. Then put the result into for-bool.md and the cause into the ticket.
- Second fault, ours: `split_at_support_seams` (blend_section.rs) cuts across the first rail in the edges' order, so another order gives a slanted cut (3 or 4 cuts). Take the rail by geometry.
- Reproduce: tpd/tpd.py <cli> <doc> <runs>; NOSHAPE_RECORD_BOOLEANS=<dir> writes the cuts with their path, NOSHAPE_BOOL_FALLBACK=0 with NOSHAPE_RECORD_FAILED=1 the reason of a decline.

## FILLET-WORK-JUMPS (96d5fd99bc and the bounds in b540b74068)
- Cause: steps of pool threads weren't counted. Largest that came out over 221 documents: concave tries 194,377, square corners 44,754, rolled off 59,499, roll off 28,166, boolean.offset 151, defeature 90,157, draft 580; the bounds are at least 3 times that.
- Next: time the refused picks (at most 0.3 s over v0.4.113; c2-config-parts-nuts face (0.0304, -0.0493, 2.0303) spends its whole bound), own commit, picks, shapes, parity, times, g++-13, bool's gate (boolean.cpp).

## Next
FILLET-BESIDE-CURVED-WALL has a first attempt, not built: core-scratch/curved/detail.rs against detail.orig.rs (core-chainv's): balls rolling on the curved wall instead of the section against its tangent plane. Check the 12 picks and a_plates_end_beside_a_round_boss.
FILLET-BESIDE-CURVED-WALL, FILLET-REFUSAL-MINUTES, FILLET-FAIL-BOUND-SPEED, TRUNKHANGER-15-TJUNCTION-CONIC, FILL-PLATE-EDGE-KINDS, FILL-SHAPE-AREA, FILL-G0-LAYOUT, IMPELLER-47-SPEED; P3 RAIL-EDGE-FILLET-SMALL, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. BRITATAP-FILL-VOLUME stays parked.

## Waiting on others
bool (its stack, then core-regr). live2 (relay/live2-c153-0750.md): Move face's Rotate angles. Branches core-th, core-lnseam, core-fillg0 hold work that isn't on main: keep.

## How to run
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host. Long jobs as a systemd unit; p47/wait.sh <unit> <log> waits.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep (ymini docs 221, ymini2 q252 195). Everything under tmp and agents/*/target there is deleted after an idle hour when the disk is over its cap.
- Gates: model-core only: Mac parity + model-core --lib + model --test all. Fillet builders: also kernel tests, g++-13, shapes.py. Surface builders: patches.py. build.cpp, boolean.cpp, shell, crates/brep: bool's gate (p47/gate has one with shells first, then the verdict). Every fillet land: all picks, and each changed pick's faces looked at.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`.
- One pick with faces and debug lines: core-scratch/c114/ob.py (FACES=1 BLEND=1).
- Private documents: mode-700 copies on vibe2 only, deleted after.
