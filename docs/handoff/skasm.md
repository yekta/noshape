# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 13:23 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **FIRST: P1, the click lost after press, 0.4 s hold, drag (lead 13:06 and 13:11): land by 20:00 on 12-26, for the 05:00 cut.** holdstart t2, live / v0.4.117 / v0.4.116: s124 and s208 selects / lost / selects; s138 and s222 lost / lost / selects; s306 lost / selects / selects.
  - Branch **agent/skasm-p1, worktree skasm-exact**, three commits on main: the drag's moves timed by the OS's event times (vendored gpui on all three systems: the cut's CI run must cover it), a dimension's value dragged from a long press loses the next click (**s306's cause: values weren't in the long-press rule**), and the take player with the stall test. A move stamped before its press counts as 0 ms.
  - Proven in the UI test (stall test fails without the event times), and in b12's full run on ymini2. Missing: holdstart t2 and slowplane t1 in the app with and without (skasm-p1sr). When it shows s124 and s208 selecting, s138, s222 and s306 lost: `tools/tiers/land.sh` from skasm-exact in a unit.
  - The lead (13:28) also wants a value dragged slowly without a hold to keep its next click: asked of live2 (13:31, hm1226-valueslow). It should be green before 20:00.
  - hm1225-slowcreep t1 s94 and t2 s211 differ from one of live's two takes each, where live's takes differ from each other (5 to 8 px at half a second).
- **The rest of b12 (queue by 23:00):** agent/skasm-b12, worktree skasm-next, on top of agent/skasm-p1, one commit per fix, complete. Scene 713, sketch 287 and 79 green. Rebase it once P1 is on main. New since 13:06:
  1. SKETCH-LINE-OVER-LEVEL-LINES: with a drawing tool and Show constraints off a tile takes no click **before the first point** (`passing_tiles`); from the first point on it does, as live (om400, om403, om204, p26far-d30: second clicks). live2's tilemargin-off and -on takes check it.
  2. Its PERPENDICULAR; Horizontal and Vertical turn the line drawn later (LEVEL-PULL-ONTO-AXIS); a spline's two ends swing (sp188); an L profile left of the Origin (lprof-lieneg); a lone Point before a part's corner (sk1216-inf-vtx-point).
  3. y23 (ymini2, before these; 1,989 takes, 149 differ in v23n.res): 20 worse than v20.res. The tile ones are corrected in 1; the drags (sc183-fillet-drag-arc, hexdrag, armdrag2-f3, splhandle, sktools2-spline, ses-slotplate2) are to be judged by y24: either the Mac's load (a slow drag step is solved off the UI thread, moves are left out) or the player's new clock.
  4. The six ev1212-*-undo-redo takes (a Concentric on a boss's top) need the app's replay, the player has no part edges there.
  5. Not built: a chamfer between two free lines dragged (hm1225-rare-edit s115): live keeps the far ends, the corner goes under the pointer; ours moves everything. Grid asked of live2.
- **b11 is on main (d3d4292462, 12-26 11:07)**, tickets ticked, qa told (11:28). qa plays te150e-r1b, -r2b, hm1221-userflow2, ue470-depth-25 and ue470-point-on-front on main from 11:45 and writes only if one fails; a fix must be in by 12:30, or the lead takes b11 out of the 17:00 cut.
- **CLI result store: on main (b6e785ac71).** Its test fails without the store half of the fix; the wait at the process's end has no test that catches it.
- **Running, don't start again (units here, results /root/tmp/skasm/NAME.txt):** `skasm-p1b` (spark: P1's app is built, ~/tmp/skasm/p1x/build-with.log) and `skasm-p1t` (spark, two slot tickets, set aside by the lead's order of the queue at 13:34, 1798291797742149723.1618687 and 1798291798743012174.1620193: holdstart t2 and slowplane t1 on P1's app and on main's (qa's maindeffe82b) side by side, one round each, results ~/tmp/skasm/p1x/slot-1.log and slot-2.log; a ticket that comes up before the build is done says "no app" and has to be queued again), `skasm-p1mr` (ymini2: P1's crates; p1m.txt), `skasm-p5r` (vibe2: b12's UI tests, green, and the 218 takes of p5.lst to ~/tmp/skasm/p1/out5; p5.txt), `skasm-y24` (ymini: b12's full check, all 1,989 takes to skasm-keep/v24/out; y24.txt), `skasm-mg` (vibe2's slot behind qa), `skasm-b17` (spark, behind qa: app replays, apprl.out).
- **agent/skasm-ray: queued to land 13:34, alone.** skasm-exact is back on agent/skasm-p1; if the ray job is still in the queue when P1 goes, put P1 on top of it, or its land drops the ray one.
- **scissor-lift (y22, 13:35):** 29.2 to 31.5 s without the store, **25.3 to 25.7 s with it** (live 8.3 to 10.7). First find why the store hardly helps: ymini skasm-keep/sci (filled.txt and empty.txt are samples, prof.log the features; 27 and 20 MB, never read whole).
- **infento, less checking (agent/skasm-ray, worktree skasm-exact, now 1 commit, a9d41ed827 on 5bb6bf5190's parent):** the kernel's ray check gave nothing on any feature, so it is out (tag skasm-raycheck). What stays: a solid only moved or grouped isn't checked again (Transform 1 284 ms to under 170, the only measured gain). Land it alone when y22's tests are green.
- **infento with the store (y22, 13:16, load 4 to 6):** 2.05 to 2.33 s; without it 12.7 to 14.3 s; live 8.9 to 11.3 s. In the ticket and told to the lead. Only the first opening is slower than live.
- **Three lines made Parallel (live2, hm1226-par3g-*):** all free: the line drawn first keeps its direction, the others turn about their middles (in b12, `parallel_kept`). Two held at both ends: the first drawn of those (hm1225-par3-drawn321, in b12). Held at one end no rule yet, ours averages as before: line 1 on the Origin: line 3 stays; 1 and 2 held: line 1; all three: line 3. Asked 11:30: five cells (hm1226-par3g-va to -ve), after origin2 and the four-line takes.
- **Deleted named position:** done in b12 (`own()` in eval.rs, tested: the parts follow the subassembly), as hm1226-nplock3.
- **The longer player's differences (268 of 4,094 in b17q.res), grouped 09:30:**
  - traced (v18tr, `show18.py TAKE:STEP`): the six ev1212-*boss* takes are the player's (no picture of the parts, the app matches); sk1216-inf-mid-origin s85: 6 px from the Origin and 8 from a midpoint live takes the Origin, ours a place level with it on the line; **sketch-dim-ellipse-axes s17, ours, next to fix (daily):** in the tilted view a Dimension click on the ellipse's top (0, 15) picks the Right plane, live the ellipse (then MAJOR_DIAMETER); cc153-ellipse-dim-top, the same seen square on, matches. `sketch_pick_at` (sketch.rs) returns nothing there although the rim (minor 15.2957) lies under the pixel. First step: print sketch_pick_at and the hovered reference in `ui_pick_dump`, play that take with NOSHAPE_SNAP_TRACE after y19; hm1223-feel-flange s216 another tile lies under the pixel; hm1219-sktools2-point s153, hm1220-ptcircref s127: one constraint in crowded places.
  - not targets: hm1217-walkmidsq and ibjoin-3 (live's takes disagree), hm1223-chainarc, ev1214-probe-dim-line-*, ev1212-revolve-remove-groove-*, hm1219-sktools-fillet (a fillet over a fillet), hm1223-feel-hook s240 (a 0 mm dimension between crossing arcs), sketch-offset-circle-inward s10 (live's hover was stale), hm1219-sktools3-use (each used line twice).
  - small, open: hm1218-arcs, -arcs-sk, hm1223-arcsdrag (a free point moves 0.011 mm), ev1214-*sketch-heavy* s61, hm1219-sktools3-intersect.
  - own.py lists picks whose owner differs from live's: nothing new.
- **infento's first opening:** 12.5 to 15.6 s (release CLI, a Mac at load 6 to 11), live 8.9 to 11.3 s. Studio 1dc32b alone is 12.4 s of 14.6: its features run one after another, 2.8 cores busy; OCCT's Boolean 4.5 s, fillets 1.9, unify 1.5, drafts 1.5, has_inside_out_solid 0.95. To do on a quiet Mac: the release app three times without the store and three times with it.
- **Differing takes gone through again (v19.res, 134):** all but the ellipse, par3 and roundval-mm s104 (a dimension placed 6 px beside the block's edge picks the edge in ours) are listed as not targets, crowded places, or need the app (dov357-line-origin s34, sk547-* s15, ev1214-session-hover-on-selected s30: part edges).

- **infento, where the time goes (prof.log, Studio 1dc32b, 11.0 s):** six features take 6.0 s: Extrude 51 1.55, Draft 1 1.35, Fillet 5 0.98, Boolean 2 0.78, Boolean 4 0.74, Extrude 52 0.56 (it changes nothing). Unit skasm-ray (ymini, running or waiting) times agent/skasm-ray against main, three runs each (ray.txt).
- Scores to write into TICKETS.md with b11's ticks: sp466-* and ar466-3pt-inference match (DEPTH-0252-SKETCH done), tf203-* match, all ue470 takes match in the player at s102 (UE470: judge in the app); us201-extend-to-used and -tangent-circle s62 stay.

## Next

1. The P1 above, landed by 20:00, then s306. Then the rest of b12 (list above): tests green, one more full run, clippy, queue by 23:00; tick SKETCH-LINE-OVER-LEVEL-LINES, SKETCH-SLOW-DRAG-VERTICAL, SKETCH-SPLIT-PERPENDICULAR, LEVEL-PULL-ONTO-AXIS, TRANSFORM-FOCUS-AFTER-DRAG (tr185-dim-line), SPLINE-ARM-DRAG-IN-APP, SKETCH-OFFSET-DISTANCE-FROM-CLICK where the takes match.
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. ASM-SELECT-OTHER-POPUP: the popup is in ours since 11-26; asm-face-menu-select-other is in appr.lst to judge it.
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up (look first, exact names)

When b12 is on main: vibe2 ~/tmp/skasm/p1 and ~/tmp/skasm/mg (a 519 MB player); ymini2 skasm-keep v23, y23.lst; tag skasm-b12-pre2; vibe2 ~/agents/skasm-next (new since 12:01); ymini2 skasm-keep z1, z1d, z1d.lst, z1.sh, v19, v20, y19.*, y20.*, e1*, e2*, o1*, y18m.sh; ymini skasm-keep ray, ray-m.sh, v21, y21-m.sh, mqw, inf (after core), y22-m.sh, sci, agents/skasm-exact; agents/skasm-next on both Macs; vibe2 ~/tmp/skasm/spd (infento and scissor-lift timing); spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs and agents/skasm-next's target; tags skasm-b12-pre, skasm-raycheck.

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
