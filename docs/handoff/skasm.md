# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 13:06 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **FIRST: P1, the click lost after press, 0.4 s hold, drag (lead 13:06): queue it to land by 20:00 on 12-26, for the 05:00 cut, on its own if the rest of b12 isn't ready.** qa's three plays: hm1225-holdstart t2 is 18 states off in v0.4.117 and in v0.4.116; s124 and s208 are new in v0.4.117, s138 and s222 are fixed there, s306 is lost in both. slowplane t1: 12 off against 45. The same steps at two different loads, so load isn't the cause. v0.4.117 goes out with it.
  - The fix is the event-time commit: c22de59c1d, now 2b4b499bac in agent/skasm-b12. It touches the vendored gpui on all three systems, so the CI run of the cut must cover it.
  - To do: a stack of only that commit with its tests: the stall test and the player's clock are in 64c3bda4d5, the repair of `a_slow_frame_makes_no_long_press_of_a_drag` (`RENDERING.set(true)`, a running clock) is in 0deb0877f6 and the WIP commit; that test has never been green yet (it hung before the repair; p4.txt has its first run since). Crate tests of app-core, the UI and the app, clippy, land.sh.
  - Proof still missing: holdstart t2 in the app with and without the commit, on spark after qa's mustA. **s306's cause must be found too** (lost in the app in both versions; my player matches all 227 states, so the player doesn't show it).
  - Proven so far (vibe2, 13:02): `a_stall_as_a_drag_starts_keeps_the_next_click` passes with the event times; with them switched off it loses the click at s124 (0 selected, live 1).
- **The rest of b12:** agent/skasm-b12, worktree skasm-next, 28 commits and two new ones, all committed. 0deb0877f6: the tile rule, too broad on its own. 95bccd5d9c: WIP, corrects it and holds the changes below. Split it into one commit per fix.
  1. **SKETCH-LINE-OVER-LEVEL-LINES:** the lost click is fixed (the line is drawn at s24). First rule wrong: with Show constraints ON a tile's margin does take a click under Line (ev1215-zprobe-perp-c-glyph-click-1, -2, -3). Now `passing_tiles()` (drawing tool, Show constraints off): only the tile itself. live2 13:00 (hm1226-tilepeek): with Line on and Show constraints off live shows NO tile at all, so next: don't show them there (sketch.rs ~7469). live2 records tilemargin-off and -on.
  2. The same step's PERPENDICULAR (ours VERTICAL, an old difference): `start_aligned` in inference.rs now counts only for a start on the line itself. Scene green, takes not played.
  3. **LEVEL-PULL-ONTO-AXIS (s367, s449):** Horizontal or Vertical on two points: the line drawn later turns about the other's end or a lone point drawn before it, whichever is picked first (`level_lines`). Its test is green. Two orders asked of live2 (12:54).
  4. A spline's two ends (sp188-horizontal-ends): meant to swing the same way, **its test fails**: the end stays at x 40.2035, live 40.4862, so `end_of_spline` doesn't match. Fix it or take it out.
  5. **`a_lying_l_profiles_new_width_keeps_its_left_free_level_line` fails** since -lieneg was added (sketch tests/onshape_ux.rs, lp7.full: "left of the Origin at 45: the inner upright at -7.97, live -13.15"). Cause not looked at; b12 can't go before it's green.
  6. `probe_free_chamfer_drag` in sketch_mode.rs is a probe that always fails: remove it. It shows ours moving a chamfer between two free lines by the pointer's travel, the far ends too; live (hm1225-rare-edit s115) keeps the far ends and puts the corner under the pointer. In the take ours didn't move at all: not explained. Grid asked of live2 (12:55).
  7. sk1216-inf-vtx-point s86, not built: a lone sketch Point within 8.4 px beats a nearer model vertex (ours takes the vertex at 6 px).
  8. Player: relative moves go to whole pixels, as the browser's (hm1220-sk3r-label2 s57).
  9. Crates (vibe2, 13:05, lp7.full): scene 711 passed, 2 failed (4 and 6); sketch 286 passed, 1 failed (5). UI run `skasm-p4` (vibe2, p4.txt) was started before this was written; its takes are in p3.lst.
  10. **Full check y23 is running on ymini2** (skasm-z1, z1.txt) with 0deb0877f6: the three zprobe takes will differ there, and items 2 to 8 aren't in it. b12 needs one more full run after it; don't start it on ymini2 while y23 uses the copy there.
- **b11 is on main (d3d4292462, 12-26 11:07)**, tickets ticked, qa told (11:28). qa plays te150e-r1b, -r2b, hm1221-userflow2, ue470-depth-25 and ue470-point-on-front on main from 11:45 and writes only if one fails; a fix must be in by 12:30, or the lead takes b11 out of the 17:00 cut.
- **CLI result store: on main (b6e785ac71).** Its test fails without the store half of the fix; the wait at the process's end has no test that catches it.
- **Running, don't start again (units here, results /root/tmp/skasm/NAME.txt):** `skasm-z1` (ymini2, y23, item 10), `skasm-p4` (vibe2, item 9), `skasm-mg` (vibe2's slot behind qa), `skasm-y22` (ymini: infento with and without the store, model tests for skasm-ray), `skasm-b17` (spark, behind qa: app replays, apprl.out).
- **infento, less checking (agent/skasm-ray, worktree skasm-exact, now 1 commit, a9d41ed827 on 5bb6bf5190's parent):** the kernel's ray check gave nothing on any feature, so it is out (tag skasm-raycheck). What stays: a solid only moved or grouped isn't checked again (Transform 1 284 ms to under 170, the only measured gain). Land it alone when y22's tests are green.
- **infento with the store:** y21's CLI came from a branch without it, so its "filled" runs say nothing. Without it: 12.6, 12.8 and 15.4 s (load 7 to 11).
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
