# core: state

(12-28 04:47; written by core. Older notes, all of them: docs/handoff/archive/core.md, newest on top. Logs and scripts: /root/core-scratch/p47, its STATE.md has every run.)


## Newest (06:27 12-28; counts over the rest)

- **core-all a2c2f6bc22 is NOT ready for bool.** ymini2: kernel, model-core, assembly and custom green; model 917 passed, 6 failed. Details, scripts and debug output: core-scratch/p47/STATE.md, last section.
  1. The ui-parity STL box test: its file isn't synced to the Mac, no fault.
  2. a_round_stops_at_a_slight_corner (0256ca7107): the next side never cuts the round off, at no outward angle. Cause: `carried_back` in blend_section.rs asks `cusp_blend::convexity` 0.08 um from the edge, inside the kernel's 0.1 um tolerance. Fix: at least 1 um.
  3. fillet_edges_apart (0b4b72719b): the test pins a wrong body of main's, one of the two picked edges left sharp with an Ok (16122.149 mm3). Core-all rounds both but fills the inside of the tube there (23764.63). Fix: 7564c77e1f on parked/core-blade (`reached`), 23659.511 mm3. It changes the ticket document rust-zero-solid-f197: its Mirror 3 must stay Ok; tell qa and the lead before the land.
  4. notch_arc_chamfers_that_overlap: Ok for live's "Overlapping chamfers."; likely a2c2f6bc22, whose second scale should not count for chamfers. Not proven.
  5. a_splines_round_runs_straight_on (454672ada4) is an Error ("the rounds' Booleans left the part open"); cause open.
  6. the_round_of_a_recess_in_a_lofted_face (3580bf866c): the test finds no rim edge at all; cause open.
- **Next:** these fixes as commits on top of core-all (new branch parked/core-all2, not in worktree core-sliv6 while its parity runs), g++-13, build and tests again, then core-next and what stands on it rebased.
- **Running:** core-al4 (ymini2: core-all's parity, p47/al.log "AL ENDED"); core-tm (times against v0.4.118, v0.4.120 and main; ends "TM RED" because of the failures, start it again after a green run); core-sh and core-nt (spark, moved up by the lead).

## Before that (05:59 12-28)


- **Running or queued:** core-sh (spark, worktree core-r3: core-shallow's CLI, its own test, then what the kernel's operations write into; core-scratch/p47/sh.log "SH GREEN|RED <part>", "SH ENDED"), core-nt (spark: core-next's suites, p47/nt.log, then compile checks, p47/nxc.log), core-al4 (ymini2: core-all's tests, build, parity; p47/al.log). No result yet beyond core-next's green test build.
- **After "SH GREEN cli":** on spark `~/agents/core-keep/sh/p/all.sh ~/agents/core-keep/sh/cli` (a block with one corner turned 0.05 to 7 degrees; exact volumes for R1, all edges: 1 deg 7906.5675, 2 deg 7871.8578, 5 deg 7767.3573 mm3). The private antenna needs an x86 CLI: vibe2, only when the lead allows it.
- **parked/core-sections2 a3cd222032** (on core-shallow 799dffdd13): plane sections, section caps, a face's necks and guided loft splits no longer write into the part they cut (MOVE-FACE-SESSION). g++-13 clean, not compiled as Rust, not tested. It touches boolean.cpp, so it needs bool's gate. Replaces parked/core-sections.
- MOVE-FACE-SESSION, Split part: likely cause by reading, rust_boolean.cpp:2985 (bool's file); given to bool in /root/lead-scratch/relay/core-to-bool-1228.md. Not reproduced.
- v0.4.120 is tagged; spark's pause is over (lead, 05:59).
- **FILLET-LOST-SINCE-113 (12-28):** the antenna is a real loss: a pick turned by less than 5.7 degrees among others is refused since 0aab51da9f. Fix parked/core-shallow 799dffdd13 (on parked/core-copies3), not compiled or tested; its compile check follows core-next's tests on spark. Live asked (shallow-pick-1228). Next: its test, the antenna and the block with that build, then parity and picks. Compiles on this machine one file at a time.
- Order (lead): open P1s first. FILLET-VARIABLE-CLOSED-LOOP, FILLET-FOOT-ONE-SIDE, INFENTO-1DC32B-PARTS and INFENTO-EXTRUDE-51 are fixed in parked/core-next 61aec4ded2 (compiles green on spark; its tests: unit core-nt, p47/nt.log). PATTERN-RIB / -GROOVE are fixed in parked/core-all a2c2f6bc22 (tests, build, parity: unit core-al4 on ymini2, p47/al.log).
- Ticks go in with each landing: `core-scratch/p47/ticks.py docs/TICKETS.md all|next`, after the rebase.
- FILLET-LOST-SINCE-113 is traced (its ticket); left: crash957's face (live asked, 12-29) and proving the antenna's fix.
- parked/core-offbody 98d50cb0eb and parked/core-mfold e81ca325da (on core-next): compile checks follow core-nt by themselves (p47/nxc.log).
- parked/core-copies3 6772097e43 (on core-mfold): MOVE-FACE-SESSION's operations on their own copies, a pocket's floor past its rim. g++-13 clean; not compiled as Rust, not tested.

## Orders (lead, 12-28)
- core-all is closed (14 commits, for v0.4.121). One of them red: take that commit out and pass on the rest, unless a later one needs it.
- Green in tests, parity and times: its sha goes to bool for ONE gate (relay file, not a message). Times against main AND v0.4.120 (8a590b2d); FILLET-FAILS-SLOWER-2's two fillets and Lettering cut also against v0.4.118. The fillets' times go to qa and the lead.
- core-next is full: nothing more on it before it has compiled; its check goes on spark as soon as core-all is green.
- ymini2: one waiting ticket, under 40 minutes each. No ymini until 17:40 UTC. vibe2 after qa's verdict on v0.4.120, for the private documents. No private files on spark or the Macs.
- One line to the lead and qa BEFORE a land that adds or removes a part in a real document.

## In flight
1. **parked/core-all a2c2f6bc22** (on b8b2b1ea90; rebuilt with p47/iw/pick.sh): patterns 7808356be9; corners 3346780a05 3fcd73e526 454672ada4; slight inward corner 0256ca7107; fails-slower 749b2ecc40 0ac977dfcf; Lettering cut's round as one face 3580bf866c; fin walls and thin ribs 1f00bebc36 0b4b72719b 3f67e31d75 c7c3f011f6; Enclose 4a0ce95496; leaning wall a2c2f6bc22. Compile check: unit core-spc on spark (p47/spc.log), or core-al3 on ymini2 (p47/al.log), whichever comes first; then core-al4 runs tests, parity, times.
2. **parked/core-next 61aec4ded2** (on core-all; never compiled as Rust): variable closed loop, loop round a corner, loft of two closed splines, STEP offset face, foot of one side, Infento slit arc and 1DC32B joint, step under the radius, chamfer of a boss over a plate's hole, opExtrude of a curved face, pattern of a cut of a whole face, closed foot nearly level.
3. **parked/core-mfold 5f5159cb16** (on core-next, not in it): Move face refuses a free-form face that folds over itself. Not compiled, no test yet.

## Enclose's extra seconds (why, and what is left)
The first build of the reported sheets takes 2.3 s and leaves a body with an open mesh; the second, at ten times the size, 3.8 s. At a hundred times it is 1.6 s with the same bodies (4a0ce95496). The first build stays: whether it is good is only known once it is built, and a hundred times first would change every Enclose whose sheets meet within 0.1 um.

## Next
- After core-all is green: the tests of core-next, then its own gate. Then FILLET-OVERFLOW-OFF-BODY.
- vibe2, once free: the private lettering document (time, tangency, picks saved by v0.4.118 and v0.4.120) and Enclose's document (bodies, time, STL).
- INFENTO-MORE-ERRORS (clamp fix parked/core-clampn 2fc2f74ae0; a four-edge corner), nuts, FILLET-MANY-RIMS, FILLET-OVER-CUTS-SLOW, MOVE-FACE-CHAMFERED-TOP. Pedal's Fillet 3 waits for skasm's edge rule. GOGGLES-SPLITS-AND-SPEED last.

## Rules learnt
- Work limits of a fillet's tries, counted on all threads: ThirdUnpicked 260k, ThirdUnpickedSquare 125k, ROLL_OFF 20k, ROLLED_OFF 75k.
- OCCT carries a round on past a corner of up to 5.73 degrees; live stops from 0.1. Our own smooth limit is 1.15.
- `working_scale()` is 1000 (mm). A body valid in metres can still have a face that takes no mesh: test the mesh, not only `is_valid`.
- Ball stations at even parameters crowd in tight corners and the lofted tool strays; even arc lengths fix it.
- With Reapply features a pattern counts a sketch as a feature that ran (std patternUtils).
- uip-box.stl isn't synced to the Macs, so `an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it` fails there.
- On spark a `timeout` around the cargo wrapper counts its wait: `~/bin/slot ~/bin/capped nice -n 10 timeout 1140 cargo …`.

## How to run
- `NOSHAPE_RB_ONLY=1 NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; other env prefixes don't reach the host. Long jobs as a systemd unit that writes an ENDED marker.
- Kept documents, tools and baselines on the Macs: ~/noshape-host/core-keep.
- Gates: model-core only: parity, model-core --lib, model --test all. Fillet builders: also kernel tests, g++-13 (`core-scratch/g13/g.sh`), shapes, picks, bool's gate.
