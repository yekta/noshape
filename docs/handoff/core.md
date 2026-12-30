# core: state

(13:38 12-30 UTC. Older notes: docs/handoff/archive/core.md, newest on top. Every run and log: STATE.md in /root/core-scratch/off and /root/core-scratch/p47.)

## Landed since 12-28
- The fillet cures (up to 50a37d31a2), for 0.4.124. Every body they change, with old, new and mesh volume: ticket FILLET-BODIES-CHANGED-0124. Six picks slower with them are allowed in 0.4.124 only (DECISIONS).
- Sketch Offset (up to fa42a06e8d): a cut, split or filleted copy takes a new distance and the original stays (OFFSET-EDIT-KEEPS-THE-ORIGINAL), also with a line tied to a point inside it; a circle's offset never folds through its centre.
- The Shell stack is reverted (a2efa1b6dd); back in 0.4.125 at the earliest.

## In flight, in landing order
1. **866aa8fa0e** (branch core-ofsold): copies cut in an older version's sketch. Queued. Not on main by 14:30 UTC means 0.4.125. Revert ready: branch core-revert-0120, remade on main with /root/core-scratch/off/revert.sh.
2. **core-ofsdof2** d1cd7ab435 (worktree core-ofslone): the freedom count is lost in the session after such an offset (SKETCH-OFFSET-TIED-COPY-NO-FREEDOM). Sketch crate green, red without the fix; the offset sets and the app test are running. Queued as soon as the sets are green, then qa gets the commit.
3. **core-ofsreach** 20981ab7ba: Offset's click past a line's end and a polygon's own sides. Green; qa replays it. For 0.4.125.
4. **core-ofspick** 4e26b43596: live's whole rule for a click between a line and a circle. Green; needs qa's replays, lands after 3.
5. **core-ofsfree** 19b7dc8c62: a free sharp chain keeps its level line and moves its originals, as live. Still to run: generated set, slot tests, offset recordings.
6. **core-impeller** (worktree core-shal): P1 FILLET-IMPELLER-TWICE-AS-SLOW. Cause: free-form faces that are the same as before fail the cheap comparison, because OCCT's nearest point finds nothing on the matching edge, and are then measured exactly. The cure compares the two edges at five points. Its timing run waits on ymini; debug lines are still in it.
7. **core-foot3** (worktree core-arcc): FILLET-LOST-SINCE-113, -SHALLOW-EDGE-IGNORED, -VARIABLE-CLOSED-LOOP, -FOOT-ONE-SIDE, INFENTO-1DC32B-PARTS, BLEND-SCALED-NOT-CHECKED. 31 of 164 picks were slower; the cures for that and the refusal of a round that swallows its collar's flats aren't compiled yet (run ft6 on ymini2).
8. **core-ps** cf957e6c9d (branch only): patterns, Move face, thin walls, a round that ends at a countersink (P1 FILLET-ROUND-OVER-SMALL-TOP, live builds every case). Never compiled.
9. **core-ofil5** c36b93ae69 (worktree core-ofsplit): fillets of open bodies, joints and corners. Its run on ymini is under way.

## Waiting for live2
- fadecrease-1230: does live round a shallow inner crease that dies out? If yes, FILLET-ROUND-WITH-A-STRETCH-MISSING becomes a P1 for 0.4.125.
- slotend-1230 (if live refuses it, so must we), ofsextr, ofscross, and the last cases of SPLIT-FREEFORM.
- Known difference: in a split copy whose middle piece is deleted, live moves only the piece that holds the dimension. Ours moves every piece.

## After 0.4.124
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
- Compare a fillet's volume change with its mesh's change: a shape's own volume can be wrong by 100 cm3. On walls that curve the mesh's own error is up to 30 mm3.
- A round comes through a thin wall when its radius is above 3.414 times the thickness; live refuses it there. live refuses a collar's round only when nothing of the top is left and the collar touches the flats.

## How to run
- `NOSHAPE_RB_ONLY=1 NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; other env prefixes don't reach the host. Long jobs as a systemd unit that writes an ENDED marker.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep.
- Gates: model-core only: parity, model-core --lib, model --test all. Fillet builders: also kernel tests, g++-13 (`core-scratch/g13/g.sh`), shapes, picks, bool's gate.
