# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 10:19 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **b11 = agent/skasm-b11 (worktree skasm-next, rebased on 5709146087): clean, land.sh running since 10:15** (unit skasm-landb11, landb11.txt). Checked as 364abb7066 on ymini: UI suite 1,456 green; 1,886 takes played, 1,773 match, 0 worse than b11q; te150e-r1b, -r2b and the three trim takes match.
  - tx161-undo differs only on a Mac: the player's Shift+Z with the platform's key is Cmd+Shift+Z there, Redo; live's Ctrl+Shift+Z did nothing. Not b11's.
  - sketch-trim-key, sketch-undo-trim, sketch-trim-drag were only the player: main's app (afc416cdec) matches live in all three, twice.
- **CLI result store: on main (b6e785ac71).** Its test fails without the store half of the fix; without the wait at the process's end it passed (small results are written in time), so the wait has no test that catches it.
- **b12 = agent/skasm-b12 (on b11, 12 commits), after the cut.** y18 (before the two last fixes): sketch 285, UI 1,457, assembly UI 324 green; two tests red, both fixed since: the pulled Perpendicular line's other end now goes to the foot of the perpendicular (`slide_level`, drag_hold.rs), and the 5 px edge test measured the pick square wrongly. tr185-dim-line matches. Check of the final state: unit skasm-y19 (ymini2, waits for a ticket): sketch, scene, core tests and 1,958 takes with hm1226-tieend and -unturned2 (y19.txt, skasm-keep/v19). Its worktree copy there is b12's: no other rb.sh from skasm-next to ymini2 until it ends.
- **The longer player's differences (268 of 4,094 in b17q.res), grouped 09:30:**
  - traced (v18tr, `show18.py TAKE:STEP`): the six ev1212-*boss* takes are the player's (no picture of the parts, the app matches); sk1216-inf-mid-origin s85: 6 px from the Origin and 8 from a midpoint live takes the Origin, ours a place level with it on the line; **sketch-dim-ellipse-axes s17, ours, next to fix (daily):** in the tilted view a Dimension click on the ellipse's top (0, 15) picks the Right plane, live the ellipse (then MAJOR_DIAMETER); cc153-ellipse-dim-top, the same seen square on, matches. `sketch_pick_at` (sketch.rs) returns nothing there although the rim (minor 15.2957) lies under the pixel. First step: print sketch_pick_at and the hovered reference in `ui_pick_dump`, play that take with NOSHAPE_SNAP_TRACE after y19; hm1223-feel-flange s216 another tile lies under the pixel; hm1219-sktools2-point s153, hm1220-ptcircref s127: one constraint in crowded places.
  - not targets: hm1217-walkmidsq and ibjoin-3 (live's takes disagree), hm1223-chainarc, ev1214-probe-dim-line-*, ev1212-revolve-remove-groove-*, hm1219-sktools-fillet (a fillet over a fillet), hm1223-feel-hook s240 (a 0 mm dimension between crossing arcs), sketch-offset-circle-inward s10 (live's hover was stale), hm1219-sktools3-use (each used line twice).
  - small, open: hm1218-arcs, -arcs-sk, hm1223-arcsdrag (a free point moves 0.011 mm), ev1214-*sketch-heavy* s61, hm1219-sktools3-intersect.
  - own.py lists picks whose owner differs from live's: nothing new.
- **infento, less checking = agent/skasm-ray (worktree skasm-exact, 2 commits, not compiled as a whole yet):** the check for an inside-out solid (0.95 s of the opening) asks a ray from a flat face before the volume, and skips solids a feature only moved or grouped. Unit skasm-ray starts on ymini once y17 has left it: kernel tests, `an_inside_out*`, then infento's profile old against new three times each (ray.txt). Green and faster: own land.
- **infento's first opening:** 12.5 to 15.6 s (release CLI, a Mac at load 6 to 11), live 8.9 to 11.3 s. Studio 1dc32b alone is 12.4 s of 14.6: its features run one after another, 2.8 cores busy; OCCT's Boolean 4.5 s, fillets 1.9, unify 1.5, drafts 1.5, has_inside_out_solid 0.95. To do on a quiet Mac: the release app three times without the store and three times with it.
- **live2 still owes (relay):** a lock on a renamed or deleted named position (ASM-AUDIT-P2, hm1226-nplock).

- **infento, where the time goes (prof.log, Studio 1dc32b, 11.0 s):** six features take 6.0 s: Extrude 51 1.55, Draft 1 1.35, Fillet 5 0.98, Boolean 2 0.78, Boolean 4 0.74, Extrude 52 0.56 (it changes nothing). Unit skasm-ray (ymini, running or waiting) times agent/skasm-ray against main, three runs each (ray.txt).
- Scores to write into TICKETS.md with b11's ticks: sp466-* and ar466-3pt-inference match (DEPTH-0252-SKETCH done), tf203-* match, all ue470 takes match in the player at s102 (UE470: judge in the app); us201-extend-to-used and -tangent-circle s62 stay.

## Next

1. After b11: tick EXTEND-ONTO-ITSELF, LEVEL-TIED-END-SLIDES, DIMENSION-ON-TILE-MARGIN, SKETCH-WAKE-TOO-LONG, CHAMFER-INSIDE-CORNER, SKETCH-TANGENT-ARC-END-VERTICAL, ELLARC-END-ON-AXIS-DRAG, TAKE-PLAYER-STOPS-EARLY, USED-LINE-DIM-SCALES, USE-OVER-OTHER-REGION, USED-ENDS-FALSE-TIE, SKETCH-FILLET-GAP-ESCAPE, PICK-WITHOUT-HOVER; one line to qa on what changed for the user.
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. ASM-SELECT-OTHER-POPUP: the popup is in ours since 11-26; asm-face-menu-select-other is in appr.lst to judge it.
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up when b11 is on main (look first, exact names)

ymini2 skasm-keep b9s, mb9s, pm-*, mpm, ue-m.sh, dq*, mdq, dqs, v9.log, v12, v14, v15, v16, x1; ymini skasm-keep dqs, mdq, v4*, v8 to v11.log, v13, v14, mqw, inf (after core); agents/skasm-next on both; spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs, agents/skasm-next's target; vibe2 ~/tmp/skasm b9*, b10*, b11*, wx-*, dbg, dbe, hv*, spd, mf.sh, agents/skasm-next; tags skasm-b8-pre, skasm-b11-pre to -pre5; branches agent/skasm-b6 to -b10, -c114 (after the release), -perplevel (3 unlanded commits, not judged).

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
