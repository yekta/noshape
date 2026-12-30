# core: state

(10:53 12-30 UTC. Older notes: docs/handoff/archive/core.md, newest on top. Every run and log: STATE.md in /root/core-scratch/off and /root/core-scratch/p47.)

## Landed since 12-28
- The fillet cures (up to 50a37d31a2), for 0.4.124. Four fillets slower with them are allowed in 0.4.124 only (DECISIONS, f2f3b843a0).
- Sketch Offset (up to 780a8083da): a cut, split or filleted copy takes a new distance and the original stays (OFFSET-EDIT-KEEPS-THE-ORIGINAL); a circle's offset never folds through its centre; a negative distance on a spline keeps its side.

## In flight, in landing order
1. **core-ofslone** 6672e471c5 (P1 SKETCH-OFFSET-TIED-INNER-POINT), for 0.4.124: with land.sh. The commit for copies cut in an older version's sketch (branch core-ofslone-pre) follows it. What it leaves open: P2 SKETCH-OFFSET-LINE-SPLINE-0120.
2. **core-foot3** fb950213fe (worktree core-arcc): FILLET-LOST-SINCE-113, -SHALLOW-EDGE-IGNORED, -VARIABLE-CLOSED-LOOP, -FOOT-ONE-SIDE, INFENTO-1DC32B-PARTS, BLEND-SCALED-NOT-CHECKED. The top commit isn't compiled yet: run ft5 on ymini2. Then ticket ticks, parity, bool's gate.
3. **core-ps** 5b785d3cd5 (worktree core-shal): patterns, Move face, thin walls (a round or chamfer that comes through a wall is refused, as live). Not compiled yet: run ps5 on ymini. Its last check made three saved fillets errors that must be Ok again: Fillet 1 of draft-pool-hang-2133 and -b184, Fillet 6 of cli-draft-segv. Newly refused picks go to the lead by name.
4. **core-ofil5** ca74d86f72 (worktree core-ofsplit): fillets of open bodies, joints and corners (FILLET-CORNER-BESIDE-SLOT, -SLANTED-TAB-ROUND, REPLACE-FACE-NEIGHBOUR-SURFACE and others). Not compiled yet: run of5 on ymini. Still to mend: a post's closed loft, a foot at a level edge, a 0.1 mm rim.
- On hold: core-ofspick (Offset's pick where a line ends on a circle), until live2's six takes show what decides it.

## After 0.4.124
- First P1 FILLET-IMPELLER-TWICE-AS-SLOW (2.28 to 4.36 s, wanted within 20 %): measure on a fresh import, the kept document is an old one. That the cures cause it isn't proven; qa sends times of a build without them.
- PATTERN-RIB-LOSES-ROUNDS: add the time of dock's Halka Rib Dizisi (0.80 to 2.26 s) as P2. Then FILLET-SECOND-BUILD-COSTS, FILLET-VARIABLE-RUN-LOOSE-END.
- INFENTO-MORE-ERRORS, SPEED-ASM-OPEN, SPEED-IMPELLER; Offset's P2s and P3s; EXTRUDE-SPLIT-COPY-ONE-LOOP once live2's ofsextr is there.

## Rules learnt
- Work limits of a fillet's tries, counted on all threads: ThirdUnpicked 260k, ThirdUnpickedSquare 125k, ROLL_OFF 20k, ROLLED_OFF 75k.
- OCCT carries a round on past a corner of up to 5.73 degrees; live stops from 0.1. Our own smooth limit is 1.15.
- `working_scale()` is 1000 (mm). A body valid in metres can still have a face that takes no mesh: test the mesh, not only `is_valid`.
- Ball stations at even parameters crowd in tight corners and the lofted tool strays; even arc lengths fix it.
- With Reapply features a pattern counts a sketch as a feature that ran (std patternUtils).
- A sparse worktree leaves tests/ui-parity out: `an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it` then fails on every host. Write the file from git first.
- OCCT's round in metres makes one corner of two a strip's width apart on a lofted part's rim; at the working scale it is one clean face.
- On spark a `timeout` around the cargo wrapper counts its wait: `~/bin/slot ~/bin/capped nice -n 10 timeout 1140 cargo …`.

## How to run
- `NOSHAPE_RB_ONLY=1 NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; other env prefixes don't reach the host. Long jobs as a systemd unit that writes an ENDED marker.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep.
- Gates: model-core only: parity, model-core --lib, model --test all. Fillet builders: also kernel tests, g++-13 (`core-scratch/g13/g.sh`), shapes, picks, bool's gate.
