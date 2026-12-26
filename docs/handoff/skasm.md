# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 11:36 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **b11 is on main (d3d4292462, 12-26 11:07)**, tickets ticked, qa told (11:28). qa plays te150e-r1b, -r2b, hm1221-userflow2, ue470-depth-25 and ue470-point-on-front on main from 11:45 and writes only if one fails; a fix must be in by 12:30, or the lead takes b11 out of the 17:00 cut.
- **CLI result store: on main (b6e785ac71).** Its test fails without the store half of the fix; the wait at the process's end has no test that catches it.
- **b12 = agent/skasm-b12 (worktree skasm-next, on d3d42924, 19 commits, tip 737477996c), to be queued by 22:00 on 12-26 for the 05:00 cut.** The first 13 commits are clean (y19: 1,958 takes, 0 worse); the position-key commit's crates are green (e1). New since, in y20's run: the Origin takes a line's start 5.5 px beside it; a spline handle picked at its tip goes along as its tip alone; Offset's arrow before the picked line within 5 px; three free lines set Parallel (below); test only: a sweep along an L of edges in either pick order (fails: the pick order matters in solid_a.rs; passes: look why the app lights Add at sw210-reverse-chain s14).
- **skasm-next has an uncommitted change in crates/sketch** (also /root/tmp/skasm/lp.patch): the L-profile test `an_l_profiles_new_height_keeps_its_longer_inner_upright` and a temporary trace ("LP place") in constructive.rs. Take the trace out before a commit.
- **Running, don't start again (units on this host, results in /root/tmp/skasm):** `skasm-y20` (ymini2, second start 11:31: the first stopped at a compile error, since fixed; traces e1.lst into skasm-keep/e2/p.log, then all crates' tests, then 1,986 takes into skasm-keep/v20/out; y20.txt; compare truew.py v19.res v20.res). `skasm-lp` (ymini, lp.txt: the L-profile test with its trace). `skasm-y22` (ymini after lp, y22.txt: infento's opening without and with the store, model-core and model tests of agent/skasm-ray, then scissor-lift's rebuild, profile and opening). `skasm-b17` (spark's queue: app replays of appr.lst, apprl.out; since 11:34 the list starts with sk547-*, ev1214-session-hover-on-selected, dov357, the ellipse and other takes only the app can judge).
- **Read first in e2/p.log:** sketch-dim-ellipse-axes s17 (the ellipse's top under Dimension takes the Right plane), hm1220-roundval-mm--t1 s104 (Dimension's placing click 5.5 px beside x = 0 takes the edge; live places). hm1220-ptcircref s127 is an exact tie, known and left.
- **infento, less checking (agent/skasm-ray, worktree skasm-exact, now 1 commit, a9d41ed827 on 5bb6bf5190's parent):** the kernel's ray check gave nothing on any feature, so it is out (tag skasm-raycheck). What stays: a solid only moved or grouped isn't checked again (Transform 1 284 ms to under 170, the only measured gain). Land it alone when y22's tests are green.
- **infento with the store:** y21's CLI came from a branch without it, so its "filled" runs say nothing. Without it: 12.6, 12.8 and 15.4 s (load 7 to 11).
- **Three lines made Parallel (live2, hm1226-par3g-*):** all free: the line drawn first keeps its direction, the others turn about their middles (in b12, `parallel_kept`). Two held at both ends: the first drawn of those (hm1225-par3-drawn321, in b12). Held at one end no rule yet, ours averages as before: line 1 on the Origin: line 3 stays; 1 and 2 held: line 1; all three: line 3. Asked 11:30: five cells (hm1226-par3g-va to -ve), after origin2 and the four-line takes.
- **L profile, height typed, step free (live2, hm1226-lprof-*):** low step (inner uprights 8.12 and 31.93): the step goes with the top, both ways (45 and 35). High step (29.59 and 9.73): the step stays, both ways. So growing against shrinking is out; the longer upright keeping its length fits all. Steps of 19 and 21 at a height of 40 decide; then `place_component` in constructive.rs.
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

1. Read y20.txt; fix what is red; the ellipse and roundval by the trace; the L profile when live2's 19 and 21 are in. Queue b12 by 22:00; then tick TRANSFORM-FOCUS-AFTER-DRAG's tr185-dim-line, SPLINE-ARM-DRAG-IN-APP, SKETCH-OFFSET-DISTANCE-FROM-CLICK (circle-inward s9: live's hover was stale).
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
