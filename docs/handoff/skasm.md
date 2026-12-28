# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-28 04:12 UTC. Read docs/DECISIONS.md first; history (all states until 12-27 22:46) is in docs/handoff/archive/skasm.md.

## FIRST: the hem fix lands again
Failed at 03:38 with two part-studio-ui tests (`a_flange_on_a_joint_edge_draws_the_edge_red`, `…_draws_red_pixels`); model's regen.rs:298 was an old entry of the same log. Cause mine: an edge std marks as the error
switched off the picked edge's red. Repaired in 2dd5fdf2a7 (custom run.rs `run_feature`; cases "lone" and "pick" in custom_features.rs). Live shows it so: errors-1123 fl-joint2 and u-hm-joint2 both draw one red line, 91 px wide.
**agent/skasm-hem** = four commits up to 2dd5fdf2a7. Hem and joint-edge tests green on ymini2 04:07; the UI crate, the slow set, model, custom and clippy run there now (skasm-whole3, whole3.txt). Green: in worktree skasm-next
`git checkout agent/skasm-hem`, land by the unit script /root/tmp/skasm/landhem.sh (vibe2's queue is on hold until qa's verdict, about 05:35; queue it all the same). Then tick ERR-SM-HEM-LONG, a line to qa.

## Orders in force (the lead)
- **No ymini until 17:40 UTC** (the user's). ymini2: one ticket at a time, each under 40 min, five agents share it. NOSHAPE_RB_ONLY=1.
- spark is off since 03:58 (its owner's side); when it is back qa's recordings may go first; my runs only through the slot.
- Right after the hem: SKETCH-CENTRE-ON-CIRCLE-FOLDS and Infento's constraints as one landing. Never wait for a go-ahead; reports only for a landing or a failure. Turns end at 180k.

## Landed
- 74f9093e, the two dialog fixes, as 713a6bcd00 and 333231d662 (after v0.4.120; tickets ticked).
- 0b624969 as 69eb6c3fe8, in v0.4.120. Tick only what qa's takes show: SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDPOINT-SNAP-8PX,
  -POINT-ONTO-CIRCLE-TOP, -ARC-CENTRE-DRAG, -SPLIT-PERPENDICULAR-AGAIN, -TEXT-END-WIDTH, MEASURE-ARCS-MIN-MAX, CONSTRAINED-SURFACE-NORMAL-EDGE; play only what qa doesn't cover.

## agent/skasm-after (worktree skasm-perp): the landing after the hem, all committed
A second length is driven; the trim's Coincident tile; 65 ms of rest; the four hem commits (drop them once landed); the pedal's Chamfer 3 (4d5e679c04); a circle's centre on another circle (a5229b6e1e);
an edge's middle a tool took read in the model (5feff3ac5d: SKETCH-MIDDLE-BACK-EDGE, no hidden edge; probably SKETCH-EDGE-BEHIND-EDGE too; left, not fitted: hm1226-edgetop s662 against edgeback s790);
the translator: negative angles to a model edge (0fb3db922f), two points' Concentric and nested arcs (128b9b915a); the nightly check of stored sketches (63e47f37dc).
**Judged by skasm-whole4** (ymini2, starts by itself after whole3; whole4.txt): 3745 sketch takes (whole4-run.txt against st1-run.txt, no take worse), then Infento's 1dc32b, 74d3d6, f0eedd against live
(inf4/asm-infento-subs-*.main.diff.log, read with chgm.py; good: no more than 334, 173, 144 differences and no "taken back"). The pedal's faces come from skasm-gap2.
**agent/skasm-arcdrag** (left out): SKETCH-ARC-PROFILE-DRAG, 773f15a1cb. The recorded case is right; the test's variant without Equal and without Vertical goes 10 mm off. whole4 ends with a probe of it (arcprobe.log).

## Waiting for spark (unit skasm-spq, spq.txt: starts them one after another once spark has answered for 10 minutes)
- **gap2**: the pedal: live Chamfer 3 24 faces, 66 edges, 87,057.04 mm3; Fillet 3 80/182, 86,652.962. Result to core (relay file) and the lead.
- **inf5**: the same three studios as whole4: drop it if whole4 has them. **lone**: every stored sketch alone, each `LOST` line a possible bug.
- **br**: hm1218-bracket t1 and t2, hm1218-vperp2 t1, hm1224-dimown-radius t1 in v0.4.120's app: they judge SKETCH-LINE-FROM-EDGE-VERTICAL and TAKES-1225-SKETCH.
- **fs1**: FS-DEFAULT-PLANES-ARE-SHEETS, cc44435162 on agent/skasm-fs, never compiled; green: land alone.

## Waiting for live2
hm1227-offset-reach-start and -fine (SKETCH-OFFSET-DISTANCE-FROM-CLICK: a second click within about 7 to 9 px of the curve makes no copy; change nothing until read), another tool
chosen while a frame line's dimension is unfinished, SKETCH-UNSOLVABLE-LINE-STRETCHED's second take, the OK click in dr454's seeds, setErrorEntities.

## Settled, don't go through it again
- ASM-MATE-DRAG-433, Cylindrical: psui's (psui-cyl). rev-* and slider-* are fine. ue470-depth-25 s153: psui's.
- asm-insert-spline-part-ok s4: a loose box round spline faces: leave it. MODELS-1222-SHEET-METAL: hem-jog and loft-basic left, both rare.
- FS-DEFAULT-PLANES-ARE-SHEETS, FS-CHANGED-FACE-OLD-QUERY: low value. ERR-SM-BEND-WORDS: parked with the split piece names.
- LOFT-WIRE-3-PROFILES-SHAPE = LOFT-MID-KNOT (core, parked): with live's knot our face is exact; the knot's rule is not known.
- hm1227 arccentre5/7: 0.13 to 0.37 mm left where the drop also catches the Origin's level.

- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.

## Next
1. The runs above, their commits, the queue after the cut, the ticks.
2. Then the next open ticket of docs/TICKETS.md marked (skasm), P1 first, daily work first.

## Clean up (mine; look first, exact names)
- ymini2 skasm-keep: pmain and sa9 (until st1 is compared), ui8, arcc, arcc-out, diag1.txt, probe1.txt, diag2.txt, st1; agents/skasm-perp's target once its branch lands.
- ymini skasm-keep: sa8, drw431, fse; {pk,inf,sci,endl,mqw} are SPEED-ASM-OPEN's; agents/skasm-next once its branch lands.

## How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.
