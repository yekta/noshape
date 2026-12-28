# core: state

(12-28 21:31; written by core. Older notes, all of them: docs/handoff/archive/core.md, newest on top. Logs and scripts: /root/core-scratch/p47, its STATE.md has every run.)

## Newest (22:13 12-28): sketch Offset (P0, user)

- **Found** (generator /root/core-scratch/off on v0.4.120, 633 offsets and 753 edits so far): the solver moves the source to fit the copy (making an offset moved it 42 times, only splines and ellipses); a new distance often gives a wrong shape; a spline isn't trimmed at an inner corner; joined splines and elliptical arcs get no dimension; short sides don't vanish; splines are slow.
- **Live** (one take): a closed spline that falls into several pieces is refused, "Offset failed. One spline generated multiple offset curves."
- **Fault 1** (a copy folded past a tight bend, its source bent): coded on core-skoff as 9c5d502d52. The copy is cut where it would fold; with nothing left it is refused and the sketch stays as it was. Not proven yet.
- **Fault 2** (a new distance gives the wrong shape): coded as its own commit on top, c8f9c9dfd7. The copy is rebuilt from its source before and after each solve, not solved for with it.
- **WIP 558b2322dc** on top corrects fault 1's cuts (nearest point at a tight bend, a curve that crosses itself). It passes `cargo check`; its tests haven't run. It has to be folded into fault 1's commit.
- **Tests** (crates/sketch/tests/offset_curves.rs, run once, before the WIP): 3 of 5 passed (negative distance, dragging the curve, a saved folded copy put right by a solve). 2 failed: no curve moved in any case, but copies were 0.004 to 0.06 mm off at S 14, wave 3, bezier and ellipse 1, a loop at 40 mm wasn't refused, and an ellipse edited 1 -> 5 -> 1 came back 0.006 mm off.
- **Ticket 61916 on ymini2 measured nothing:** it stopped on wrongly passed test names (mine). No CLI, no before or after set with the new code yet. The before set on v0.4.120 is complete: 706 offsets, 867 edits.
- **Next:** rerun those tests here, correct what fails, fold the WIP in, then one ymini2 ticket on fault 1 alone (tests, CLI, before and after sets), slot tests, the recordings with a curve's offset, then land fault 1 alone. Details: /root/core-scratch/p47/STATE.md, 22:14.
- Behind it: the knife handle (48220dfa09, checks running), the slower picks (f28801d4a9), one open of the clip with main's CLI and the sweep ticket's tick.

## Before (09:24 12-28)

- **parked/core-all2 6c51574a64** (= core-all's 14 commits, the slit fix 73d2531f6c, and the six reds' fixes): tests green on ymini2 and vibe2 (kernel 801, model-core 174, model 922, assembly 195, custom 20; only the uip-box.stl test red, whose file my sparse worktrees leave out). Parity: only gains. One saved document changes: f197's Fillet 1 rounds both picked edges (23659.51 mm³ for 16122.15), nothing Ok turns into an error.
- **Running:** core-tm (ymini2: times against v0.4.118, v0.4.120 and main; p47/tm.log "TM ENDED"); core-of (vibe2: the 2 mm rail edge, of.log "OF ENDED"); core-g9 (vibe2: the rebased stack's tests, g9.log "SV ENDED", "NV ENDED"); core-tw (spark: does core-thinwall compile, tw.log "TW ENDED").
- **Then:** dock's times on vibe2 (v2u.sh, only after "OF ENDED", never beside a gate), one line to the lead and qa about f197 and the times, the sha to bool for ONE gate (picks at 1 and 2 mm), crash957 48 times, tickets ticked in the change (p47/ticks.py), land.
- Details, scripts, cleanup lists: core-scratch/p47/STATE.md, last sections.

## Orders (lead, 12-28)
- core-all is closed (14 commits, for v0.4.121). One of them red: take that commit out and pass on the rest, unless a later one needs it.
- Green in tests, parity and times: its sha goes to bool for ONE gate (relay file, not a message). Times against main AND v0.4.120 (8a590b2d); FILLET-FAILS-SLOWER-2's two fillets and Lettering cut also against v0.4.118. The fillets' times go to qa and the lead.
- ymini2: one waiting ticket, under 40 minutes each. No ymini until 17:40 UTC. vibe2 after qa's verdict on v0.4.120, for the private documents. No private files on spark or the Macs.
- One line to the lead and qa BEFORE a land that adds or removes a part in a real document.

## In flight (each on the one before)
1. **parked/core-all2 6c51574a64**, above.
2. **parked/core-stack2 b7630777be**: the 30 commits that were core-next, core-mfold, core-copies3, core-shallow, core-sections2 and core-shallow2, and core-offbody, rebased on core-all2 (one conflict, features.cpp's scaled_blend). Replaces those branches. Under test on vibe2.
3. **parked/core-thinwall 1b64d7075a**: BLEND-THROUGH-THIN-WALL and FILLET-CORNERS-LOOSE. Not tested. The second changes face counts in saved documents: parity and picks first.
Beside: **parked/core-openfil f0fde3d047** (on core-all2: FILLET-OPEN-BODIES-0113, RAIL-EDGE-FILLET-SMALL and MOVE-FACE-SWALLOWED-CHAMFER's slanted plane in one commit, to split into three).

## Enclose's extra seconds (why, and what is left)
The first build of the reported sheets takes 2.3 s and leaves a body with an open mesh; the second, at ten times the size, 3.8 s. At a hundred times it is 1.6 s with the same bodies (4a0ce95496). The first build stays: whether it is good is only known once it is built, and a hundred times first would change every Enclose whose sheets meet within 0.1 um.

## Next
- FILLET-REFUSAL-MINUTES: one Boolean without a step limit (c2-loft-paths-guides 82.9 s: 13.6 million steps). The limit's size comes from core-wt (p47/wtu.sh, after the times); crash957 48 times before landing.
- live2 on 12-29: rail edge radii, a corner over a small wall, shallow corners, hollow boxes and cans.
- vibe2, when the lead says so: the private lettering document (time, tangency, picks saved by v0.4.118 and v0.4.120) and Enclose's document (bodies, time, STL).
- INFENTO-MORE-ERRORS (clamp fix parked/core-clampn 2fc2f74ae0; a four-edge corner), nuts, FILLET-MANY-RIMS, FILLET-OVER-CUTS-SLOW. Pedal's Fillet 3 waits for skasm's edge rule. GOGGLES-SPLITS-AND-SPEED last.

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
