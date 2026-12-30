# core: state

(19:55 12-30 UTC. Older notes: docs/handoff/archive/core.md, newest on top. Every run and log: STATE.md in /root/core-scratch/off and /root/core-scratch/p47, newest at the end.)

## Landed since 12-28
- The fillet cures for 0.4.124, last the fins' mend (5b319c775d, the release commit). Every body they change: ticket FILLET-BODIES-CHANGED-0124. The slower picks allowed in 0.4.124 only are named in DECISIONS.
- Sketch Offset: a cut, split or filleted copy takes a new distance and the original stays (OFFSET-EDIT-KEEPS-THE-ORIGINAL), and the sketch keeps its freedom count after it (b7b83c55).
- The Shell stack is reverted (a2efa1b6dd); back in 0.4.125 at the earliest.

## In flight for 0.4.125: one stack of fillet work, in landing order (nothing queued yet)
1. **core-second** a02e234657 (worktree core-second): FILLET-IMPELLER-TWICE-AS-SLOW, FILLET-SECOND-BUILD-COSTS, the pick of FILLET-ROUND-WITH-A-STRETCH-MISSING that failed on x86, FILLET-STUB-PAST-INNER-FACE, FILLET-BALL-ON-THE-AXIS-MINUTES. Tests and clippy green. Four picks are still over the bar; the cure is uncommitted there, run sec4 (ymini) times it. These are the three commits for the gate on vibe2; the x86 build (x86b) waits there behind look's and bool's gates.
2. **core-crease** f176353317: a crease that dies out, thin rounds, a variable round's radius at a vertex of a tangent chain and along splines (FILLET-VARIABLE-END-RADIUS-RUNS-ON).
3. **core-p1s** 6576713d19 (worktree core-crease): the lead's three P1s of 12-30, checked first: all three are still true on main b456a6aa6f. Each is its own commit, apart from the gate's three: FILLET-VARIABLE-CLOSED-LOOP 8481f22c11, FILLET-SHALLOW-EDGE-IGNORED df82df05cc, PATTERN-DIRECTION-FILLETED-EDGE 849ae38697 + 6576713d19. They were green inside the older stack; run cr4 (ymini, after sec4) tests them by themselves. GCC 13: clean.
4. **core-ps4** (worktree core-cand): FILLET-LOST-SINCE-113, -FOOT-ONE-SIDE, INFENTO-1DC32B-PARTS, BLEND-SCALED-NOT-CHECKED, then patterns, Move face, thin walls, a round that ends at a countersink (FILLET-ROUND-OVER-SMALL-TOP). Same code as the tested core-ps3 plus the fixes for its two red tests; not run in this order yet.
5. **core-ofil7** (worktree core-ofspick, still on the old core-ps3): fillets of open bodies, joints, corners, and a round behind a thin rib. Seven tests were red in its last run; fixes for six are written, run of7 (ymini2) tests them and measures the work limit the seventh (RAIL-EDGE-FILLET-SMALL) needs. Then rebase onto core-ps4.

Plan: one replay of all picks on the stack's tip instead of one per change.

## In flight for 0.4.125: the sketch line
- **core-free2** 19322e4115 (worktree core-ofsreach): Offset's click past a line's end, live's rule for a click between a line and a circle, a free sharp chain's new distance, dragging a line by its body, and two tests. Sketch crate green. The generated set (920 cases), qa's check, scene tests and the app's sketch tests are green; the 252 recordings are playing (free3, ymini). The clicks land only after qa's replay; the app test alone may land before.

## Known differences from live
- In a split copy whose middle piece is deleted, live moves only the piece that holds the dimension; ours moves every piece. On an open spline live's original moves a little too, ours never does (DECISIONS).
- A new distance on a free closed chain: live's side changes from edit to edit, ours keeps the original (P3 SKETCH-OFFSET-EDIT-FREE-SIDES).
- Two rounds over a square end wall: live refuses above the wall's width, ours builds them where the body is right.

## Waiting for live2
- Which pieces an Extrude keeps when a straight-sided copy splits (EXTRUDE-SPLIT-COPY-ONE-LOOP). For splines it's settled: ours stays as it is.

## After 0.4.124
- PATTERN-RIB-LOSES-ROUNDS: add the time of dock's Halka Rib Dizisi (0.80 to 2.26 s) as P2. FILLET-VARIABLE-RUN-LOOSE-END, INFENTO-MORE-ERRORS, SPEED-ASM-OPEN, SPEED-IMPELLER; Offset's P3s. Delete the branches core-cand124, core-revert-tied and core-revert-0120.

## Rules learnt
- Work limits of a fillet's tries, counted on all threads: ThirdUnpicked 260k, ThirdUnpickedSquare 125k, ROLL_OFF 20k, ROLLED_OFF 75k.
- OCCT carries a round on past a corner of up to 5.73 degrees; live stops from 0.1. Our own smooth limit is 1.15.
- `working_scale()` is 1000 (mm). A body valid in metres can still have a face that takes no mesh: test the mesh, not only `is_valid`.
- Ball stations at even parameters crowd in tight corners and the lofted tool strays; even arc lengths fix it.
- With Reapply features a pattern counts a sketch as a feature that ran (std patternUtils).
- A sparse worktree leaves tests/ui-parity out: `an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it` then fails on every host. Write the file from git first.
- OCCT's round in metres makes one corner of two a strip's width apart on a lofted part's rim; at the working scale it is one clean face.
- On spark a `timeout` around the cargo wrapper counts its wait: `~/bin/slot ~/bin/capped nice -n 10 timeout 1140 cargo …`.
- OCCT keeps a variable round's law by length but reads it at the parameter of the B-spline it joins the edges to: with a spline edge the radii move (`laws_at_spine_parameter`).
- Macs and x86 give slightly different fillets for some picks: judge bool's gate lines on x86.
- Compare a fillet's volume change with its mesh's change: a shape's own volume can be wrong by 100 cm3. On walls that curve the mesh's own error is up to 30 mm3.
- A round comes through a thin wall when its radius is above 3.414 times the thickness; live refuses it there. live refuses a collar's round only when nothing of the top is left and the collar touches the flats.

## How to run
- `NOSHAPE_RB_ONLY=1 NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; other env prefixes don't reach the host. Long jobs as a systemd unit that writes an ENDED marker.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep.
- Gates: model-core only: parity, model-core --lib, model --test all. Fillet builders: also kernel tests, g++-13 (`core-scratch/g13/g.sh`), shapes, picks, bool's gate.
