# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 10:19 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **b11 is on main (d3d4292462, 12-26 11:07)**, tickets ticked, vibe2's ~/agents/skasm-next and the old keeps on all hosts deleted. Still to do: one line to qa on what changed for the user (qa was over 200k at 11:09: agent_status first).
- **CLI result store: on main (b6e785ac71).** Its test fails without the store half of the fix; without the wait at the process's end it passed (small results are written in time), so the wait has no test that catches it.
- **b12 = agent/skasm-b12 (worktree skasm-next, rebased on main d3d42924, 18 commits, tip 92c265ca16, clean), lands after the 17:00 cut.** The first 13 commits are clean (y19: 1,958 takes, 0 worse). The position-key commit: assembly, model-data, ops assembly and assembly-ui tests green (e1, exit 0 each). New since, in y20's run:
  - the Origin takes a line's start 5.5 px beside it (ORIGIN_SCREEN_REACH 5.75/7.5; live sk1216-inf-mid-origin, 5 takes);
  - a spline handle picked at its tip goes along as its tip alone (`selection_dragged_along`, `tip_picked`; live hm1218-armdrag2-e3/-f3/-e5/-f5: startHandle.end is what live selected);
  - Offset's arrow takes a click within 5 px before the picked line (OFFSET_ARROW_OVER_LINE_PX; live sketch-offset-open-chain s12 against sketch-offset s9);
  - test only: sweep along an L of edges in either pick order (oracle_p1 sweep_along_an_l_of_edges_as_live). If it fails, ours builds what live refuses in sw210-reverse-chain (order back edge, side edge): then the pick order matters in solid_a.rs; else look at why the app lights Add at s14.
- **Running, don't start again (units on this host, results in /root/tmp/skasm):** `skasm-o1` (does nothing now, only leaves the queue); `skasm-y20` (ymini2: y20.sh builds the player, traces skasm-keep/e1.lst into skasm-keep/e2/p.log, then the crates' full tests, then 1,986 takes into skasm-keep/v20/out; y20.txt). Its source has all commits above (the last two overlaid by rsync). Compare: truew.py v19.res v20.res, 0 worse without a reason. `skasm-ray` (ymini, ray.txt), then `skasm-y21` (ymini, y21.txt: infento's opening with the release CLI, three times without and three with the store); the app replays apprl.out (unit skasm-b17, waits in spark's queue).
- **Read first in e2/p.log** (`press ... on ... hover ... pick ...`): sketch-dim-ellipse-axes s17 (the ellipse's top under Dimension takes the Right plane), hm1220-roundval-mm--t1 s104 (Dimension 6 px beside x = 0 takes the edge), hm1220-ptcircref--t1 s127.
- **infento, less checking (agent/skasm-ray, worktree skasm-exact, 2 commits):** model test and the kernel's 803 green. Studio 1dc32b at load 6 to 9: old 11.26, 10.94, 11.10 s, new 10.63, 10.56 s and one to come: about 0.5 s less. When ray.txt ends: rebase, land it alone.
- **live2's answers and what is asked:** three lines made Parallel (relay 11:13, hm1226-par3g-*, more to come): all free, the line DRAWN first keeps its direction, the others turn about their middles, lengths kept, both PARALLELs share one line. The older hm1225-par3-* have starts on x = 0 or VERTICAL ties, there another line stays (free: line 1; drawn321: line 2; picks: line 3): wait for the Origin takes, then build it (ours averages; `place_second_line` in scene sketch_mode.rs is the two-line rule). A deleted named position (relay 10:58, hm1226-nplock3): the parts stand where the subassembly stands and follow it; b12 does that already (`own()` in eval.rs), check the take. Asked 11:08: hm1226-lprof-*, an L profile's free step when the height is typed (ticket L-PROFILE-FREE-STEP; three ideas fit the two old takes: the longer upright keeps its length, the upright at the smaller x does, or growing and shrinking differ; ours places in constructive.rs `place_component`).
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

1. Read y20.txt; fix what is red; the ellipse and roundval by the trace; three Parallel lines; the L profile when live2's grid is in. b12 lands after the 17:00 cut; then tick TRANSFORM-FOCUS-AFTER-DRAG's tr185-dim-line, SPLINE-ARM-DRAG-IN-APP, SKETCH-OFFSET-DISTANCE-FROM-CLICK (circle-inward s9: live's hover was stale).
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. ASM-SELECT-OTHER-POPUP: the popup is in ours since 11-26; asm-face-menu-select-other is in appr.lst to judge it.
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up (look first, exact names)

When b12 is on main: ymini2 skasm-keep v19, v20, y19.*, y20.*, e1*, e2*, o1*, y18m.sh; ymini skasm-keep ray, ray-m.sh, v21, y21-m.sh, mqw, inf (after core), agents/skasm-exact; agents/skasm-next on both Macs; vibe2 ~/tmp/skasm/spd (infento and scissor-lift timing); spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs and agents/skasm-next's target; tag skasm-b12-pre.

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
