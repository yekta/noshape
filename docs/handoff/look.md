# look: handoff (2027-01-01, 04:42 UTC)

Older text: docs/handoff/archive/look.md. Scratch `/root/look-scratch` (S below); its `look-handoff.md` has the details, newest at the end.
Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`. B = `S/bodies`, F = `B/fix`. Every result line goes to `B/log`.

## Where things stand
- **0.4.124's mesher draws the 3D view on main** (take-out `dabfb5b99c`). Its fixes come back in two changes: exports first (landing), the view second.
- **Preferences switches:** design has them (my `10c682416a`) and lands them.

## 1. Export fixes: `agent/look-export-land` (S/thinland), queued 01-01 04:40 as `aae11511`, log `S/land1.log`
STL, OBJ and 3MF only, with a mesher of their own (`crates/brep/src/export_mesh`, `cpp/mesh_rust_closed.cpp`). The view's mesh is unchanged.
- **Gate13** (`26617e0f06` against main `6a08e8b3c9`, vibe2): PASS. 4,079 replay cases, taken 3,722 on both sides, 68 differ on both, 0 changed; speed 1.03 and 1.04 times. The tests mended since (`ef4ab142d0`) are in a test file only.
- **Gaps** in exports of the 893 bodies: coarse 1153 > 80, medium 1497 > 123, fine 3769 > 254 open sides; no body more open.
- **Times in turns**, 45 bodies: preview 1.03, view 1.03, very fine 1.02 (same meshes); exports coarse 2,330 > 3,075 ms, medium 3,880 > 4,613, fine 13,280 > 12,420. No body over 20 % and 0.1 s.
- **Seen green with and red without their fix:** the exports' own cache, the strayed edge, the edge past its curve's end.
- MESH-THIN-TORUS-COARSE stays open until its test was seen red: waits in spark's queue (`S/thintorus/red.log`, line `STK thin-torus`).
- Then clean up (`S/split/land1.md`, `S/look-handoff.md`).

## 2. Smooth surfaces in the view: `agent/look-smooth-cured` (on `agent/look-smooth-speed` `e65be84594`)
Bar (lead): no pick 20 % and 0.1 s slower than 0.4.124, the named picks at its time, the draft plate, motor mount and wave washer included; no body with more open or folded edges; as smooth as in the pictures
the user saw. A pick over it goes to the lead with both times and where the time goes.
- The build before the cures: every named pick within the bar; slower were the draft plate (0.10-0.21 > 0.42-0.48 s), the motor mount (0.32-0.36 > 0.46-0.52) and the wave washer (0.24-0.26 > 0.41-0.44).
- **Two cures** (an edge that runs back over its vertex; a wall with a seam up its second parameter): 93 mesh tests green on ymini 01-01 04:16, each cure's test red without it.
- **Running by itself:** `S/cured-go.sh`: builds on vibe2, then named picks (`MATRIX speed`), the 93 slow ones (`MATRIX speed93`), the 893 bodies (`BODIES-DONE whole4`), timings in turns. Public bodies: `B/pickd/after.sh`.
- Queued on spark: refine run (`S/refine-all.log`, `RFT-END`), the loose edge's cuts green and red (`S/loose/test.log`, `LOOSE-END`).
- Then on the final commit: the whole pick matrix in turns, fill3, STL of 16 public documents (0 open), the impeller at Coarse (at most 904 mm³ off), Part 2 of the whisk at Fine (0 open, closes STL-OPEN-BIG-FACE),
  the gate, qa gets the commit, land. `close.py <tree> 2` closes VIEW-SMOOTH-SURFACES, MESH-BLACK-BIG-FACE, MESH-FILLET-PINCH.

## 3. Look stack: S/stackland, `agent/look-stack`, 15 commits on main `9708408a1a`
- Tested before its last rebase (`7ce69a7d85`: clippy and all tests green). The tip has six small drawing faults mended from the reviewer's list, type-checked with their tests, **tests not run yet**.
- Next: when design's `agent/design-longlists` (apart.rs) is on main: rebase, take design's `176bfd3608`, `python3 -I S/keys.py`, tests and clippy once on ymini, retake the changed pictures, reviewer, me at 200 %, land, tell design.
- Later onto design's Preferences switches (`custom_props.rs`: design's version, then my 4 lines); `S/cost.sh`, `S/whole.sh`.

## Next, in this order
1. Sections 1, 2, 3 as their results come.
2. Foam: first picture and orbiting, after qa's checks; a ticket only if orbiting is noticeably slower.
3. FIRST-TURN-SLOW-FRAME (P3): `S/nopersist.py`, `S/sampmac.sh`, only when a Mac slot is free anyway.
4. Thin rounds in the view (`c24a498bb6`): not ready, 4 bodies with more open edges, 13 slower.
5. `80165a1fe3` (`agent/look-tolerances`, default tolerances' search) waits for live2's recording (REQUESTS.md, 28 Dec 13:54).

## Orders that stay
- Message the lead only for a decision, a blocker, pictures to check, or finished and queued work.
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing: icon reviewer, then me at 200 %, light and dark, whole windows.
- No test or limit is loosened; never loosen the "boundary node off the surface" check. A new test must be seen red without its fix. Smoothness isn't given up for time without showing the lead the picture.
- No typed-in colours, sizes, radii or opacities. Faults in Classic are fixed too. New must not get slower than New in the release before.
- Builds, tests and type checks never on this machine (lead 01-01): `S/chk.sh <tree> <crate>...` checks on vibe2 through rb.sh. spark: public bodies only, through its queue, one ticket of at most 90 minutes, its pid appended to spark `~/lead/order1231g.txt`; no Boolean gate, no T2. Macs only below `~/noshape-host`, one ticket each.
- vibe2: `free -g` first (10 GB for a build, 12 for a heavy part); build first without the run slot, then `~/bin/slot` for the run only; gate tickets at most 40 minutes; the nightly has it from 05:30 UTC.
- Timings and gates on vibe2, in turns, four or more rounds. My own CLI builds have no link-time optimisation, the watcher's have: never compare across the two.
- Private (goggles, patchy-surface, the dock, the 893 bodies, untraced cases): mode-700 copies on vibe2 or here only, deleted when done.

## To clean when landed
The full lists are in `S/look-handoff.md`. The big ones: S/thinland-gate, vibe2 `~/agents/{thinland-gate,look-keep,look-thinround}`, `~/tmp/look*`; spark `~/agents/{thinland,stackland,look-thinround}`, `~/tmp/look`;
ymini `~/noshape-host/agents/{stackland,next}`, ymini2 `~/noshape-host/agents/thinland`; here `B/bin`, `B/all870`, `S/patchy`, `S/ao`, `S/split`; branches agent/look-* whose work is on main.
