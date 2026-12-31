# core: state

(06:20 12-31 UTC. Older notes: docs/handoff/archive/core.md, newest on top. Every run and log: STATE.md in /root/core-scratch/off and /root/core-scratch/p47, newest at the end.)

## Landed since 12-28
- The fillet cures for 0.4.124, last the fins' mend (5b319c775d, the release commit). Every body they change: ticket FILLET-BODIES-CHANGED-0124.
- Sketch Offset: a cut, split or filleted copy takes a new distance and the original stays (OFFSET-EDIT-KEEPS-THE-ORIGINAL), and the sketch keeps its freedom count after it (b7b83c55).
- The app's test of a typed Offset distance (54703999a0). The Shell stack is reverted (a2efa1b6dd).

## Must be in 0.4.126
1. **P0 PREVIEW-REBUILD-CRASH-IMPELLER**: two faults, two cures, each with its own test. On x86 each test fails without its cure and passes with it (log off/p60x.log).
   - *Time limit* (mesh.cpp): a stopped display mesh left the address of its time limit on the thread. Needs no new library. It's the tip commit of core-second.
   - *OCCT patch 0059* 60315a7e3a (worktree core-prv): a display mesh stopped while it divides an edge leaves the edge without points, and OCCT's healer reads their ends. 25 of 221 stops crash without the patch, 0 of 221 with it. It needs the new library.
   - The release app with both, for qa's crash run: vibe2 `~/agents/core-keep/app0059/noshape` (log off/app59.log, with the whole kernel suite and clippy). Count signal 11 and signal 6 apart, at least 20 runs.
   - The library goes in only when all of this is true: Mac tests and kernel suite green; qa's 20 runs clean; the kernel suite of that day's main green with the new library; 0059's own gate green (OCCT_ROOT = vibe2 `~/agents/core-keep/occt59`); no gate running on vibe2. Then tell the lead, who holds the land queue; `/root/core-scratch/off/occt59/go.sh install`; queue the commit at once. If it goes red, `go.sh back` at once.
   - `go.sh dry` is fine on all five hosts. On spark install only while no build of ours runs there. After the landing, start ci.yml on main.
2. **core-second** 32595fb72c (worktree core-second, 13 commits): FILLET-IMPELLER-TWICE-AS-SLOW, FILLET-SECOND-BUILD-COSTS (all 44 named picks back within the bar), FILLET-STUB-PAST-INNER-FACE, FILLET-BALL-ON-THE-AXIS-MINUTES, FILLET-TIP-PAST-A-NARROW-FLAT, and the time limit above. Checked on the Mac and on x86: the 76 picks are the release's, housing-draft's four 3 mm corners too. Waits for bool's gate, one run for all of it. Then tick the five tickets and land.

## The rest of the fillet stack, each on the one before
3. **core-ledge** 96179e7b78 (worktree core-arcc): the lead's three P1s of 12-30, FILLET-LEDGE-CUT-OFF, -RUN-ON-CUT-BY-ANOTHER-FACE, -INTO-AN-EARLIER-ROUNDS-SEAM, -CORNER-BESIDE-THIN-WALL, BOOLEAN-INTERSECT-THREE-PARTS, BOOLEAN-SUBTRACT-OFFSET-DROPPED, five of Infento's failures. Three red tests in run led6, all three changed since and not committed: a crease that runs out at 1 mm (its loft is only approximated: run led7 on ymini2 tries a finer tolerance), a lost edge name, Subtract's offset at 9.9 mm.
4. **core-ps4** 3324bd3997 (branch): FILLET-LOST-SINCE-113, -FOOT-ONE-SIDE, INFENTO-1DC32B-PARTS, BLEND-SCALED-NOT-CHECKED, patterns, Move face, thin walls, FILLET-ROUND-OVER-SMALL-TOP. Not built on this base.
5. **core-ofil8** 8a1c748b9f (worktree core-cand): fillets of open bodies, joints, corners, slanted tabs, a round behind a thin rib. Runs of14a and of14b (ymini, after the P0's) build and test it.
   - A rail edge at 0.1 mm goes from a wrong round to an error (RAIL-EDGE-FILLET-SMALL stays open).
Plan: one replay of all picks and saved documents on the tip instead of one per change.

## The sketch line
- **core-free2** 92062db34f (worktree core-ofsreach): Offset's click past a line's end, live's rule for a click between a line and a circle, a free sharp chain's new distance, dragging a line by its body. All its tests, 252 recordings and 220 saved documents were green before the last rebase; since then only the sketch tests and clippy have run. Lands only after qa's replay of the clicks.

## Known differences from live
- In a split copy whose middle piece is deleted, live moves only the piece that holds the dimension; ours moves every piece. On an open spline live's original moves a little too, ours never does (DECISIONS).
- A new distance on a free closed chain: live's side changes from edit to edit, ours keeps the original (P3 SKETCH-OFFSET-EDIT-FREE-SIDES).
- Two rounds over a square end wall: live refuses above the wall's width, ours builds them where the body is right.

## Waiting for live2
- Which pieces an Extrude keeps when a straight-sided copy splits (EXTRUDE-SPLIT-COPY-ONE-LOOP). For splines it's settled: ours stays as it is.

## After 0.4.124
- PATTERN-RIB-LOSES-ROUNDS: add the time of dock's Halka Rib Dizisi (0.80 to 2.26 s) as P2. FILLET-VARIABLE-RUN-LOOSE-END, INFENTO-MORE-ERRORS, SPEED-ASM-OPEN, SPEED-IMPELLER; Offset's P3s. Delete the branches core-cand124, core-revert-tied and core-revert-0120.

## Rules learnt
- A mesh or an algorithm of OCCT can be stopped between any two steps (a cancelled preview): what it leaves half made must not be read afterwards.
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
