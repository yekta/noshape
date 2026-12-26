# core: state

Rulings: docs/DECISIONS.md. Ids: /root/lead-scratch/roster.md only. History: docs/handoff/archive/core.md and this file's git log.

## In order (lead, 12-26 00:4x; state 01:01)
1. **core-regr**: gate and both Mac runs (below); land when green.
2. **FILLET-RANDOM-TPD's test** (parked/core-doomt 21d6fd3a1d, no worktree): once bool's d85c5a4b20 is on main: `git worktree add`, rebase, land.sh, cause into the ticket.
3. **core-jumps** (worktree, parked/core-jumps fa85fbad3a): work jumps, seam split, the guard, the 4-million bound. Its runs start by themselves, see below.
4. **cli-draft-segv's corner** (FILLET-OPEN-BODIES-0113 3), see the blade's section.
- In the land queue: **core-chainv 1c67282d36** (failed once on assembly-ui's `the_triads_x_arrow_drags_as_live`, out of its reach: if that fails again look at it on main) and **core-stand d10c63c2c7** (KNIFE-KEPT-EDGE, branch core-marks). Their worktrees and host copies are gone (00:48); a failed one comes back with `git worktree add ../noshape-wt/<core-chainv|core-stand> <branch>`. When landed: report, delete branch and parked branch; for core-stand also vibe2 ~/tmp/core/{knife,knife-doc,g13io}; after core-chainv rebase core-vertex without its first two commits.
- Worktrees: core-regr, core-jumps, core-regr-gate (goes with the gate). core-vertex, core-doomt, core-chainv, core-marks are parked; their untracked scripts are in core-scratch/wtfiles/<name>.

## core-regr (worktree and branch core-regr 398f593d14 = parked/core-regr; P1 FILLET-AFTER-DELETED)
- Cause: DeclineMemo in kernel/src/boolean.rs lived for the whole session. Fix: `DeclineScope` around one feature's evaluation. Rule in DECISIONS 12-25 11:55. Rebased on 37688c6c; only the late-decline test conflicted (its reason is "a seam off a ruling" now).
- Running as units, logs in core-scratch/p47: **core-rg-ymini** (rg-ymini.log: both builds done, now the sheet metal times, then parity, shapes, times; cf-straight-spline's timing failed on a missing folder, made since, and runs again at the end), **core-rg-ymini2** (rg-ymini2.log: waiting for the slot at 01:00; builds, tests, all picks), **core-gate-regr** (gate-regr.log; restarted 00:56: the first run ended "no test binary" because the unit's TERM=xterm coloured cargo's output, so start gate.sh with TERM=dumb).
- Next on ymini2, after the picks: `.p3.sh` (pairs in both orders with Shell's Boolean steps, then kept and reopened; takes its picks from the picks run). Scripts also in core-scratch/rg. ymini's .m1.sh also builds `d` = main with d85c5a4b20 (.dd.sh) and times cf-sheet-metal-model-plus, b against d in turns, twice: the glued fuse's time bool asked for.
- Bars: cf-straight-spline at most 0.1 s or 20 % over v0.4.113; no Ok -> Error, no changed volume over all documents; pairs the same in both orders. Then clippy, land, close the ticket, report, and clean up (branches core-regr, core-regr-pre, parked, host copies, core-keep/rg, spark ~/tmp/core/pb).
- Before the rebase: 4,216 picks none lost, 2 differ; 195 documents 0 differ, 0 slower; pairs 641 same.

## Blade: FILLET-FACE-FOOT-LOOP and FILLET-FACE-LOST-EDGE
- Live (live/core/fillet-foot-loop-1225): the side face rounds the top loop and the foot's sides and back arc; the front arc stays sharp, 17.206 mm. Areas over [30.077, 30.077, 10.1678, 14.0489], under [1.623, 1.623, 4.5995]. Test: features_a a_blades_side_is_rounded_with_its_almost_flat_foot_edge.
- Causes so far: the chain ran on along the front arc, whose angle turns from convex to concave (no ball rolls there): tried again without it (`turns_over`, `chain_to_turned`); contacts past both joints within 1e-8 m are taken on their own faces' surfaces carried on; blend_direct.cpp knew the round only by exact names (`round_from` now: faces 10 times further off than the rest); and its snap (0.0218 mm) was wider than the tools' sides (0.016 mm): snap = narrowest/4 there (b540b74068).
- Guard: `sections` refuses a result whose picked sharp edge still stands (`left_sharp`): on core-jumps as 6fc87c0fb0 with the test a_round_never_leaves_its_picked_edge_sharp, not built yet. .rm.sh tries FILLET-OPEN-BODIES-0113 cases 1 and 2.
- **Run 8 (00:12, foot/r8.log, l8.log): compiles, still "an invalid solid"**: side and foot both fail, free edges at all four joints of the foot, (+-5.5, +-26.0, 0) mm, 2 to 40 um long, and one along each arc. So edits (a), the `joint` closure in ball_tools, and (b), `past_shallow_round` in blend_direct.cpp, don't close it. Eight runs so far: not worth more before the guard has landed.
- **Open at both ends of the foot's sides (y = +-26), two edits, tried in run 8:** (a) back end: the line's ball reaches the slanted joint on the upper wall 8.7 um before the vertex and the one on the lower wall 2.4 um after it, so its strip lay over the next wall. New closure `joint` in ball_tools: the line's round ends at the first crossing, the arc's gets one more section there on the pair (line's lower wall, arc's upper wall): live's 0.0004 mm2 sliver at each end. (b) front end: the round runs out over the front arc's walls and cuts four triangles of 0.0003 mm2, at most 0.12 um deep; the inside test steps 1 um into the material and missed them: `past_shallow_round` in blend_direct.cpp asks on which side of the round the point lies, only for tools of almost flat edges (`shallow`). Not understood yet: part face 2's 2.32 mm2 piece neither dropped nor joined. The test run waits on spark (core-scratch/foot/go.sh 7 -> r7.log, l7.log; run it again if it died). If the foot takes much longer, land the guard alone first (a wrong Ok becomes an Error: name each pick).
- Then all picks (look at every changed one), shapes, parity, times; g++-13; no bool gate for the fillet builders alone.
- **FILLET-OPEN-BODIES-0113 case 3 isn't new: v0.4.114 gives the same bodies** at 0.5 mm (38 faces, 3 open edges, OCCT's folded patch at (-60, 37, 0)) and 1 mm (35 faces, closed, -8.06 mm3). At 1 and 1.5 mm the tangent chain (about 286 mm of edges) fails and the fallback rounds the face's own edges alone (about 38 mm; the rule of c61c010a56), so both come from that corner. `touching_corner_ahead` (core-vertex 058db088c8) sends the chain to the rolling balls; they fail without a word, and the vertical edge at y = 0 and the bottom edge never reach the "ball edge" debug line, so the error is in ball_tools before it. Unit core-sg2 (.sg.sh on spark after the guard's tests, sg2.log) builds a debug CLI that prints every kernel error's place (KERR) and the balls' result (ROLLING). live2 is asked what live builds on a synthetic part (relay file, end; live/core/fillet-step-corner-1226).
- cli-suppress-stall's face is settled and in the ticket. cli-delete-crash's face (cone sector between chamfered walls): right volume not worked out.

## FILLET-RANDOM-TPD (P2; cause proven 23:41)
- `doomed` in crates/brep/src/boolean.rs stopped pieces a neighbour could have settled. Replay of the cut, 12 times each: main declined at 1 and 2 threads, took 8 of 12 at 12; with the fix taken every time, 18 faces and 43 edges. Main since 23:43 always declines (acb199e3ef). Notes, case and patch: core-scratch/tpd.
- **bool's 2175fb83 fix (`has_neighbour`, its commit on parked/bool-doomed) is the same condition as mine; its gate is green and its land was started at 23:4x.** Don't apply doomed.patch.
- The test adds the recorded cut and rayon as a dev-dependency (Cargo.lock with it).
- Second fault, ours, in core-jumps: `split_at_support_seams` cut across the first rail in the edges' order; now across the mean direction of both. Check: tpd's pick, all picks, shapes, parity.
- Reproduce: tpd/tpd.py <cli> <doc> <runs>.

## FILLET-WORK-JUMPS (core-jumps: the count on all threads, its test, the seam split)
- Cause: steps of pool threads weren't counted. Largest that came out over 221 documents: concave tries 194,377, square corners 44,754, rolled off 59,499, roll off 28,166, boolean.offset 151, defeature 90,157, draft 580; the bounds are at least 3 times that.
- Unit core-jumps1 (spark, .j1.sh, p47/jumps1.log) DONE 00:15: 787 kernel and 875 model tests pass, the seam split in. New test: the_same_cut_takes_the_same_steps_of_work_each_time (does it fail with main's count?).
- Added 00:57 (fa85fbad3a): **FILLET-REFUSAL-MINUTES**: one Boolean of a round's tools stops at 4 million steps (TOOL_WORK). c2-loft-paths-guides's edge took 268 s on one thread, 258 s of it in one cut of 13.6 million steps that came out open; the largest that came out Ok took 0.98 million (c2-tpd-fillet-variable), c2-config-parts-nuts's error 20 million. If 4 million still takes too long, 2 to 3 million is the least the data allows.
- **Queued, nothing built yet:** unit core-guard1 (spark, .k1.sh, guard1.log: the guard's test, model and model-core tests; waits behind qa's job), then core-sg2 (also runs the work-count test with main's counting: it should fail there), then core-jm-ymini (jm-ymini.log: build, .rm.sh slow refusals and the rail, parity, shapes, times) and core-jm-ymini2 (jm-ymini2.log: build, .cw.sh, all picks). The last two start only when guard1.log has rc 0 three times and core-regr's run on that Mac is over ("not started: ..." otherwise). Main's side is core-regr's `b`, the same crates.
- Then: every changed pick by name, no Ok -> Error in saved documents (the guard can do that), refused picks at most 0.3 s over v0.4.113 (c2-config-parts-nuts face (0.0304, -0.0493, 2.0303)), g++-13, bool's gate (boolean.cpp), tickets.

## Next
FILLET-BESIDE-CURVED-WALL: the first attempt (core-jumps .cw/n/detail.rs, not committed: balls rolling on the curved wall itself) is built and tried by .cw.sh on ymini2 with the 12 picks and neg972's test; the result is in jm-ymini2.log.
FILLET-BESIDE-CURVED-WALL, FILLET-REFUSAL-MINUTES, FILLET-FAIL-BOUND-SPEED, TRUNKHANGER-15-TJUNCTION-CONIC, FILL-PLATE-EDGE-KINDS, FILL-SHAPE-AREA, FILL-G0-LAYOUT, IMPELLER-47-SPEED; P3 RAIL-EDGE-FILLET-SMALL, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. BRITATAP-FILL-VOLUME stays parked.

## Waiting on others
bool (its 2175fb83 land, for the kernel test). live2 (relay/live2-c153-0750.md): Move face's Rotate angles; the four-edge corner. Branches core-th, core-lnseam, core-fillg0 hold work that isn't on main: keep.

## How to run
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host. Long jobs as a systemd unit; p47/wait.sh <unit> <log> waits.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep (ymini docs 221, ymini2 q252 195). Everything under tmp and agents/*/target there is deleted after an idle hour when the disk is over its cap.
- Gates: model-core only: Mac parity + model-core --lib + model --test all. Fillet builders: also kernel tests, g++-13, shapes.py. Surface builders: patches.py. build.cpp, boolean.cpp, shell, crates/brep: bool's gate (p47/gate has one with shells first, then the verdict). Every fillet land: all picks, and each changed pick's faces looked at.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`.
- One pick with faces and debug lines: core-scratch/c114/ob.py (FACES=1 BLEND=1).
- Private documents: mode-700 copies on vibe2 only, deleted after.
