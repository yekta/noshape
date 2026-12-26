# core: state

Rulings: docs/DECISIONS.md. Ids: /root/lead-scratch/roster.md only. History: docs/handoff/archive/core.md and this file's git log.

## In order (lead, 12-26 02:1x; state 02:41)
Lead: never refuse what built rightly before; an error must come within seconds. While runs are out, write the next item.
1. **FILLET-RANDOM-TPD's test**: QUEUED 02:19 as 116b0d20 (worktree core-doomt). When landed: tell bool, also that its sheet metal case costs no time (71.6/73.5 and 75.1/74.1 ms, main and fix); remove worktree, branch, parked/core-doomt, vibe2 ~/tmp/core/tpd.
2. **core-regr**: everything green but the gate's verdict; read it, then land.sh at once.
3. **core-jumps** (worktree, parked/core-jumps eb17dc865b): see its section.
4. **cli-draft-segv's corner** (FILLET-OPEN-BODIES-0113 3): .sgm.sh in core-jumps's ymini2 run (spark's build queue stood for an hour; core-sg2 stopped). In jm-ymini2.log up to "## SG DONE", the second half "## TRY": suspicion: `junction` gives edge i's ball at the four-edge corner (-60, 37, 0) though it isn't on both edges' supports.
5. **FILLET-REFUSAL-MINUTES**: measured, bound set; see its section.
- Worktrees: core-regr, core-jumps, core-doomt, core-regr-gate (goes with the gate). Parked: core-vertex (without its first two commits, on main); untracked scripts in core-scratch/wtfiles/<name>.

## core-regr (worktree and branch core-regr 70d1186912 = parked/core-regr; P1 FILLET-AFTER-DELETED)
- Cause: DeclineMemo lived for the whole session; now `DeclineScope` around one feature. Rebased on main 02:4x, ticket closed in it, 3 commits.
- Clean: parity 235 models, scores equal; 221 documents' features (only cf-straight-spline's volumes 1e-7 apart), times 7,560 ms v0.4.113, 4,985 main, 4,171 fix; all fillet picks on both Macs: one differs, the ticket's own edge, Error -> Ok; tests of kernel, model, custom, model-core green (its own test needed another recorded cut, since bool's 8b11c06d takes the old one: 20b6473d, passed on ymini2).
- Pairs in both orders: 725 results the same; six refused Shells differ in the number of direct tries, cf-setback-fillet's Shell in its status: the 30 s of CPU a Shell may take, not the deleted feature (new row SHELL-SETBACK-CPU-LIMIT for bool).
- Running: **core-gate-regr** (vibe2, gate-regr.log; suite done, the verdict's part waits for the slot; "GATE DONE rc N", rc 3 = CHECK, knurls not run, accepted; it ran on 398f593d14, the same crates but for the test); core-rg-ymini (rg-p4.log: kept and reopened pairs, then "PL" lines for PARTING-LINE-VOLUME-VARIES).
- Then land, report, clean up (branches core-regr, core-regr-pre, parked, host copies, spark ~/tmp/core/pb; core-keep/rg only when core-jumps's runs are over, they take `b` from it).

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
- eb17dc86 (02:4x, not built yet): TOOL_WORK 1.2 million; a removal of end faces that ran out of work isn't tried again on the same body (features.cpp, `spent`; check in the trace that the 150,000 steps come once).
- Unit **core-jm2** (ymini2, jm-ymini2.log, waits for the slot): .k3.sh (guard, model, model-core, kernel tests; "K3 DONE bad 0" or it stops), build, .sgm.sh, .cw.sh, picks, .ctm.sh (the count test with main's counting, should fail). Unit **core-jm1** (ymini, jm-ymini.log) starts after K3 and core-rg-ymini: slow refusals, parity, shapes, times.
- Largest steps that came out over 221 documents: concave tries 194,377, square corners 44,754, rolled off 59,499, roll off 28,166, boolean.offset 151, defeature 90,157, draft 580.
- Then: every changed pick by name, no Ok -> Error in saved documents, refused picks at most 0.3 s over v0.4.113 (c2-config-parts-nuts face (0.0304, -0.0493, 2.0303)), g++-13, bool's gate (boolean.cpp), tickets (a new row for the pocket's two fillets, with b9e8b10b).

## FILLET-REFUSAL-MINUTES
- It is one OCCT cut each: screws 33.0 million steps (387 s), nuts 20.1 (168 s), guides 13.6 (120 s), split 5.0 (43 s); one core of ymini2. The largest that came out right: 982,503 (tpd, 2 s) and 943,776 (periodic), next 486,779. So 1.2 million steps: 10 to 15 s there.
- Steps cost 2 us on planes and extrusions, 8 to 12 us on these: the time is in edge/face sections (BOPAlgo PerformEF, IntTools_BeanFaceIntersector) of edges along two-way rational splines; the face/face sections take a tenth. A weight by the surfaces' degrees doesn't separate them (tpd's tools have degree 6x8 too). In guides one or two pairs take all the steps, in split and nuts many do, so a bound per pair helps guides alone.
- Real cure, next: a round on a lofted wall without a Boolean (blend_direct for spline supports): the tool's rail is known to lie on the wall. These picks would then build. Shells near their 30 s limit spend their time in the same sections.
- Probes: core-scratch/rail bop.cpp (steps per phase of a recorded cut), efp.cpp (edge/face pairs), ffp.cpp (face/face pairs); recorded cuts in core-scratch/rate/rec.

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
