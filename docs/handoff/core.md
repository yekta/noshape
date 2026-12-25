# core: state

Rulings: docs/DECISIONS.md. Ids: /root/lead-scratch/roster.md only. History: docs/handoff/archive/core.md and this file's git log.

## In order (lead 21:4x, 12-25)
0. **0047 LANDED as 46da86ae.** Removed 23:0x: the copies on ymini2, ymini, vibe2 and spark, branch core-stand and parked/core-stand. Left: vibe2 ~/tmp/core/knife and knife-doc (item 1's).
1. **KNIFE-KEPT-EDGE** = parked/core-marks 754d1cc7f7 (rebased, one commit; worktree core-stand, branch core-marks). Our marks on edges weren't in OCCT's binary format, so a reopened body lost them; io.cpp writes them after BinTools' bytes. All 782 kernel tests pass (vibe2); c2-hunting-knife's Part 3 is the same built and reopened. Running or queued at 23:11: g++-13 build on spark (unit core-g13, p47/g13.log, waits behind a qa job) and on ymini every one of the 221 documents built against reopened, with the fix and without (unit core-ro, p47/ro.log; script .reopen.py, copy in core-scratch/marks; prints DIFF lines per document). Then: g++-13 0, look at every DIFF of the `new` run (each is a break of the 11:55 rule: a ticket, or part of this fix), clippy, land, clean up (worktree, both branches, ymini core-stand, spark core-stand, vibe2 knife folders).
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
- **Open at both ends of the foot's sides (y = +-26), understood 23:0x, two edits in 49da88368c, not yet built:** (a) back end: the line's ball reaches the slanted joint on the upper wall 8.7 um before the vertex and the one on the lower wall 2.4 um after it, so its strip lay over the next wall. New closure `joint` in ball_tools: the line's round ends at the first crossing, the arc's gets one more section there on the pair (line's lower wall, arc's upper wall): live's 0.0004 mm2 sliver at each end. (b) front end: the round runs out over the front arc's walls and cuts four triangles of 0.0003 mm2, at most 0.12 um deep; the inside test steps 1 um into the material and missed them: `past_shallow_round` in blend_direct.cpp asks on which side of the round the point lies, only for tools of almost flat edges (`shallow`). Not understood yet: part face 2's 2.32 mm2 piece neither dropped nor joined. The test run waits on spark (core-scratch/foot/go.sh 7 -> r7.log, l7.log; run it again if it died). If the foot takes much longer, land the guard alone first (a wrong Ok becomes an Error: name each pick).
- Then all picks (look at every changed one), shapes, parity, times; g++-13; no bool gate for the fillet builders alone.
- FILLET-OPEN-BODIES-0113 case 3 (cli-draft-segv face (-60, 19.8202, 6.0473), 0.5 mm): OCCT's corner filling at the four-edge vertex (-60, 37, 0) is folded and the mesh drops a triangle; right is that both cylinders run on past the vertex and cross.
- cli-suppress-stall's face (two rims' rounds overlap from 0.854 mm): live refuses too from there on (17:12, live/core/narrow-chamfer-rims-1225): settled, say so in the ticket. cli-delete-crash's face (cone sector between chamfered walls): right volume not worked out.

## FILLET-RANDOM-TPD (P2, reproduced 23:08, not fixed)
- `core-scratch/tpd/tpd.py <cli> <doc> <runs>` (copy of the document beside it, DUMP=<name> writes edges and faces), local, 8 s a run. With NOSHAPE_OCCT_THREADS=1: RAYON_NUM_THREADS=1 gives 50 edges, 247019.2534 every time; 12 gives mostly 51 edges, ...2543, now and then 50. 2 and 4 threads gave 50 (2 runs each). All on v0.4.114.
- The kernel profile differs: with 51 edges our own Boolean's result is taken (`boolean.rust.result` twice), with 50 it is once and OCCT's Boolean builds the cut. So whether our Boolean answers or gives way depends on the threads: that is the bug (a work bound counted per thread, or the first refusal of several workers, are guesses). Fillet 1's result is the same in both; the unify's input after the cut is the first shape that differs.
- Second fault: `split_at_support_seams` (blend_section.rs) cuts across the first rail in the edges' order, so another order gives a slanted cut instead of a straight one (3 or 4 cuts). Take the rail by geometry.
- Next: NOSHAPE_BOOL_DEBUG and the refusal's reason at 1 and 12 threads (rust_boolean.cpp, crates/brep/src/boolean.rs ~5320 `work`/`spawn`). A fix there is bool's crate: tell bool, its gate.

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
