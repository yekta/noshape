# core: state

Rulings: docs/DECISIONS.md. Ids: /root/lead-scratch/roster.md only. History: docs/handoff/archive/core.md and this file's git log.

## In order (lead, 12-26 02:0x; state 02:16)
Lead, same message: ymini2 rather than spark until 03:00; never refuse what built rightly before; an error must come within seconds. While runs are out, write the next item.
1. **FILLET-RANDOM-TPD's test** (worktree core-doomt, 2 commits on 8fceda0b: the test, the ticket closed): land.sh started 02:06 (clippy, then QUEUED; check with `git log`/the daemon log, run land.sh again if it isn't queued). When landed: tell bool, also that its sheet metal case costs no time (71.6/73.5 and 75.1/74.1 ms, main against its fix); remove worktree, branch, parked/core-doomt, vibe2 ~/tmp/core/tpd.
2. **core-regr**: gate and both Mac runs (below); land when green.
3. **core-jumps** (worktree, parked/core-jumps b9e8b10bec): see its section.
4. **cli-draft-segv's corner** (FILLET-OPEN-BODIES-0113 3): unit core-sg2 on spark, p47/sg2.log.
5. **FILLET-REFUSAL-MINUTES**: see its section.
- Landed: KNIFE-KEPT-EDGE (9fd0f130), the chain vertex (8fceda0b), bool's d85c5a4b (103e2c1c). core-chainv's branches are gone; core-vertex goes on without its first two commits.
- Worktrees: core-regr, core-jumps, core-doomt, core-regr-gate (goes with the gate). Parked: core-vertex; untracked scripts in core-scratch/wtfiles/<name>.

## core-regr (worktree and branch core-regr 398f593d14 = parked/core-regr; P1 FILLET-AFTER-DELETED)
- Cause: DeclineMemo in kernel/src/boolean.rs lived for the whole session. Fix: `DeclineScope` around one feature's evaluation. Rule in DECISIONS 12-25 11:55. Rebased on 37688c6c; only the late-decline test conflicted (its reason is "a seam off a ruling" now).
- **ymini done and clean** (p47/rg-ymini.log): parity 235 models, scores equal; 221 documents, 3702 features, none lost, 6 differ, all cf-straight-spline Ok > Ok with the same faces, volume 1e-7 apart (our Boolean now taken); cf-straight-spline 7,560 ms in v0.4.113, 4,985 main, 4,171 with the fix.
- Running: **core-gate-regr** (vibe2, gate-regr.log: all replays done, the suite since 02:05, then the verdict; ends "GATE DONE rc N", rc 3 = CHECK, knurls not run, accepted), **core-rg-ymini2** (rg-ymini2.log: kernel, model, custom tests; read their rc lines; then model-core, then picks), **core-rg-ymini** (rg-p4.log, .p4.sh since 02:09: picks, the pairs in both orders, 48 repeats of PARTING-LINE-VOLUME-VARIES: "PL" lines).
- Bars: cf-straight-spline at most 0.1 s or 20 % over v0.4.113; no Ok -> Error, no changed volume over all documents; pairs the same in both orders. Then clippy, land, close the ticket, report, and clean up (branches core-regr, core-regr-pre, parked, host copies, core-keep/rg, spark ~/tmp/core/pb).
- Before the rebase: 4,216 picks none lost, 2 differ; 195 documents 0 differ, 0 slower; pairs 641 same.

## Blade: FILLET-FACE-FOOT-LOOP and FILLET-FACE-LOST-EDGE
- Live (live/core/fillet-foot-loop-1225): the side face rounds the top loop and the foot's sides and back arc; the front arc stays sharp, 17.206 mm. Areas over [30.077, 30.077, 10.1678, 14.0489], under [1.623, 1.623, 4.5995]. Test: features_a a_blades_side_is_rounded_with_its_almost_flat_foot_edge.
- Causes so far: the chain ran on along the front arc, whose angle turns from convex to concave (no ball rolls there): tried again without it (`turns_over`, `chain_to_turned`); contacts past both joints within 1e-8 m are taken on their own faces' surfaces carried on; blend_direct.cpp knew the round only by exact names (`round_from` now: faces 10 times further off than the rest); and its snap (0.0218 mm) was wider than the tools' sides (0.016 mm): snap = narrowest/4 there (b540b74068).
- Guard: `sections` refuses a result whose picked sharp edge still stands (`left_sharp`): on core-jumps as 6fc87c0fb0 with the test a_round_never_leaves_its_picked_edge_sharp, which passes. .rm.sh tries FILLET-OPEN-BODIES-0113 cases 1 and 2.
- **Run 8 (00:12, foot/r8.log, l8.log): compiles, still "an invalid solid"**: side and foot both fail, free edges at all four joints of the foot, (+-5.5, +-26.0, 0) mm, 2 to 40 um long, and one along each arc. So edits (a), the `joint` closure in ball_tools, and (b), `past_shallow_round` in blend_direct.cpp, don't close it. Eight runs so far: not worth more before the guard has landed.
- **Open at both ends of the foot's sides (y = +-26), two edits, tried in run 8:** (a) back end: the line's ball reaches the slanted joint on the upper wall 8.7 um before the vertex and the one on the lower wall 2.4 um after it, so its strip lay over the next wall. New closure `joint` in ball_tools: the line's round ends at the first crossing, the arc's gets one more section there on the pair (line's lower wall, arc's upper wall): live's 0.0004 mm2 sliver at each end. (b) front end: the round runs out over the front arc's walls and cuts four triangles of 0.0003 mm2, at most 0.12 um deep; the inside test steps 1 um into the material and missed them: `past_shallow_round` in blend_direct.cpp asks on which side of the round the point lies, only for tools of almost flat edges (`shallow`). Not understood yet: part face 2's 2.32 mm2 piece neither dropped nor joined. The test run waits on spark (core-scratch/foot/go.sh 7 -> r7.log, l7.log; run it again if it died). If the foot takes much longer, land the guard alone first (a wrong Ok becomes an Error: name each pick).
- Then all picks (look at every changed one), shapes, parity, times; g++-13; no bool gate for the fillet builders alone.
- **FILLET-OPEN-BODIES-0113 case 3 isn't new: v0.4.114 gives the same bodies** at 0.5 mm (38 faces, 3 open edges, OCCT's folded patch at (-60, 37, 0)) and 1 mm (35 faces, closed, -8.06 mm3). At 1 and 1.5 mm the tangent chain (about 286 mm of edges) fails and the fallback rounds the face's own edges alone (about 38 mm; the rule of c61c010a56), so both come from that corner. `touching_corner_ahead` (core-vertex 058db088c8) sends the chain to the rolling balls; they fail without a word, and the vertical edge at y = 0 and the bottom edge never reach the "ball edge" debug line, so the error is in ball_tools before it. Unit core-sg2 (.sg.sh on spark after the guard's tests, sg2.log) builds a debug CLI that prints every kernel error's place (KERR) and the balls' result (ROLLING). live2 is asked what live builds on a synthetic part (relay file, end; live/core/fillet-step-corner-1226).
- cli-suppress-stall's face is settled and in the ticket. cli-delete-crash's face (cone sector between chamfered walls): right volume not worked out.

## core-jumps (FILLET-WORK-JUMPS, the seam split, FILLET-FACE-LOST-EDGE's guard, the pocket's two fillets)
- 625b9830 counts work on all threads; 1272301a its test (does it fail with main's count? sg2.log's end says); 8dd13981 the seam split across both rails' mean direction (tpd's second fault); 6fc87c0f the guard; fa85fbad 4 million steps per Boolean; **b9e8b10b (02:10, not built yet)** mends the two refused tests:
  - `a_partial_fillet_ends_at_a_datum_plane`: the guard now looks at the middle of the part to round, not of the edge (`left_at`, detail's `sharp_among`).
  - `fillet_edges_apart_run_on_only_at_the_chains_ends` pinned a **wrong body**: 25 mm on two edges gave the second one's round alone (16122.149 mm3) and left the first sharp, v0.4.114 too. One after the other they give 23764.630 in either order, and picked together at 5 and 15 mm both are rounded. Cause: `trimmed_run_on` kept the tool's stub in the wall past its end (x 0..1) and dropped the 58 mm along the edge; it now fails without the piece along the edge, so the next way (rolling balls) should build both. The test asks for 23764.630. If the pick then errors, build it: a saved document (rust-zero-solid-f197) has it, so no error may land. Repro: core-scratch/r25 (one2.py 25 ab, two.py). Live asked at 02:08 (live/core/fillet-pocket-two-1226/).
- Unit **core-guard1** (spark, waits for core-sg2, .k1.sh, guard1.log): the four tests, model --test all, model-core --lib, release CLI. Then **core-jm-ymini** (.m1.sh: slow refusals, parity, shapes, times) and **core-jm-ymini2** (.m2.sh: .cw.sh, picks) start by themselves if guard1.log has rc 0 three times ("not started: ..." otherwise: start them again).
- Largest steps that came out over 221 documents: concave tries 194,377, square corners 44,754, rolled off 59,499, roll off 28,166, boolean.offset 151, defeature 90,157, draft 580.
- Then: every changed pick by name, no Ok -> Error in saved documents, refused picks at most 0.3 s over v0.4.113 (c2-config-parts-nuts face (0.0304, -0.0493, 2.0303)), g++-13, bool's gate (boolean.cpp), tickets (a new row for the pocket's two fillets, with b9e8b10b).

## FILLET-REFUSAL-MINUTES
- One cut by the round's tools takes nearly all of it. Steps, largest that came out: 982,503 (c2-tpd-fillet-variable) and 943,776 (c2-opt-loft-periodic-trim-thin), next 486,779; c2-loft-paths-guides's refused one 13.6 million.
- **Steps don't cost the same**: on one core tpd's 982,000 take 6 s, the guides' run at a third of that speed, so 4 million there is about 75 s, 2 million 38 s. Before that cut its other tries take 15 s (screws 10 s), two or more of them `blend.past_end.defeature` spending 150,000 steps, 4 to 5 s each.
- A profile of both cuts was started at 02:14 (core-scratch/refuse: run1.sh, guides.perf, screws.perf; `perf report -i`); decide from it: a bound weighed by the surfaces, or a decline before the cut where a tool lies along a lofted wall.

## Next
FILLET-BESIDE-CURVED-WALL: the first attempt (core-jumps .cw/n/detail.rs, not committed: balls rolling on the curved wall itself) is built and tried by .cw.sh on ymini2 with the 12 picks and neg972's test; the result is in jm-ymini2.log.
FILLET-BESIDE-CURVED-WALL, FILLET-REFUSAL-MINUTES, FILLET-FAIL-BOUND-SPEED, TRUNKHANGER-15-TJUNCTION-CONIC, FILL-PLATE-EDGE-KINDS, FILL-SHAPE-AREA, FILL-G0-LAYOUT, IMPELLER-47-SPEED; P3 RAIL-EDGE-FILLET-SMALL, REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest. BRITATAP-FILL-VOLUME stays parked.

## Waiting on others
live2 (relay/live2-c153-0750.md): Move face's Rotate angles; the four-edge corner; two fillets in a pocket. Branches core-th, core-lnseam, core-fillg0 hold work that isn't on main: keep.

## How to run
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host. Long jobs as a systemd unit; p47/wait.sh <unit> <log> waits.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep (ymini docs 221, ymini2 q252 195). Everything under tmp and agents/*/target there is deleted after an idle hour when the disk is over its cap.
- Gates: model-core only: Mac parity + model-core --lib + model --test all. Fillet builders: also kernel tests, g++-13, shapes.py. Surface builders: patches.py. build.cpp, boolean.cpp, shell, crates/brep: bool's gate (p47/gate has one with shells first, then the verdict). Every fillet land: all picks, and each changed pick's faces looked at.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`.
- One pick with faces and debug lines: core-scratch/c114/ob.py (FACES=1 BLEND=1).
- Private documents: mode-700 copies on vibe2 only, deleted after.
