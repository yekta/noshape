# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 12:18 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).


## Now (12-24 12:18 UTC; this part wins over everything below)

**Order (lead, about 12:20):** (1) **by 14:30, one line to the lead:** did one of the four fixes in the candidate (7f463f5306, 7473db7305, fbbf34ab27, 4607b15b6b) make a take worse? Decide from the replay's log (what was lit at the press, the distance), not from a picture. (2) Then the differing takes, sketch feel first. (3) How near a curve beats a value is settled for the NEXT release from live2's takes, not before. (4) 869cda004e lands as normal. Three apps at a time on spark; keep `skasm-open` or `/skasm/` in the command's text, or the lead's script sets the ticket aside. End the turn at 180k.

**Candidate 0.4.112 (8540ef5503, CI since 12:03):** without 6a4bf89301 and db14a6ff8c (both reverted there, not on main). In it: 7f463f5306, 7473db7305, fbbf34ab27, 4607b15b6b.

**db14a6ff8c is right and stays on main (ships with the next release). I had blamed it wrongly for hm1223-feel-bracket s230:** the log (UI-DUMP step 230 drag) has the fillet's arc lit (sketchHover 26, litConstraint null, labelHover false), and that commit acts only when a dimension's line is lit.

**What s230 really is (open, for the next release):** the press is on the R5 value and 5.5 px from the fillet's own arc. Our value gives way to a curve within 6 px seen past its plate (`dim_label_yields`, REACH_PX, sketch.rs ~6194; 80f246b85a, new in v0.4.112, from live2's lines 3 to 4 px away); live's value moved. The lead's idea: live may never give a value way to the curve it dimensions. Asked live2, FIRST in DIM-DRAG-KINDS (REQUESTS.md): own curve and another curve at 4, 5, 5.5, 6, 7 px. Don't fit before that.

**The replay's pixels are exact:** 4,951 of 4,964 sketch hovers, clicks and drags are on live's own pixel (/root/tmp/skasm/pxsame.py); the rest are nine clicks in two hole17 takes (381 px left) and four drags in dxf485-insert-fix. Our viewport's origin is (246, 76), so window px = UI-DUMP `at` + that. A click at pixel (x, y) is at ((x - 1082.5), (519 - y)) / 3.63154 mm; the formula with 1082.0 and 519.5 is only for pixels of a picture. Don't mix them again.

**On main (11:21):** 7f463f5306 two dimensioned lines, 7473db7305 Fix with a plane or edge, 6a4bf89301 Point tool, fbbf34ab27 Dimension beside a polygon's side (pick box 10.4 x 12.04 px, centre 0.15 right and 0.07 up of the pixel's: fits all 372 live clicks, dimbox.py), db14a6ff8c a drag from a dimension's line, 4607b15b6b a line's end on a rim. The tests of the Dimension and the rim fix were shown to fail without their fix.

**In the land queue since 11:36: 869cda004e** (from worktree skasm-par, branch agent/skasm-apart): only a point placed on NOTHING levels the next one by a move beside it. At 11:41 it wasn't on main yet: `git log origin/main --grep "placed on nothing"`. The lead wanted the replay first; it was already queued and land.sh has no withdraw.
**Its test, 9b813496cf, on top of it, NOT queued:** replaces the circle case, which proved nothing, by a point placed level with another (ptcircref2 s185). Proven 11:44: passes with the correction, fails without. Land it (land.sh, unit, from skasm-par) once 869cda004e is on main; it wasn't at 12:01.
**CORRECTION to what I told the lead at 11:38:** the Point tool fix explains hm1221-ptcircref2 only. Points placed on a circle align by an older rule (f5ebfb4f43, 12-21), which neither 6a4bf89301 nor the correction touches, so hm1220-ptcircz s54 most likely differed before (PTCIRCLE-LEVEL contradicts PTCIRC) and will still differ in p14; the base app (b16) decides. Taking 6a4bf89301 out of the candidate stays right because of ptcircref2. Tell the lead.

**Runs (local units skasm-*, logs /root/tmp/skasm, each ends with an END line; results on spark ~/tmp/skasm/LIST.txt.log, states bis/APP/):**
- b12: DONE, 109 replays, app-69 = the six fixes on the OLD base (58f500e8bd): 85 match, 24 differ.
- **b18 (local unit skasm-b18) runs everything else, in this order:** p15a, the 12 takes that decide the four fixes, then p15b, the other 12, both with app-base = **v0.4.111** (qa's base111, 30663c7e60; no build needed); then b14b.sh: builds skasm-par (with 869cda004e) as app-70 and runs p14, 72 takes (b14.log); then app-base over the takes that differ in p14 only, p16 (b16.log). At 12:17 p15a waited for qa's old-look run (its limit ends 13:34). b13 (15 open takes) follows b14.
- **To read for 14:30:** /root/tmp/skasm/b18.log (`A-DONE` = p15a finished, `END` = p15b too), then on spark `cut -c1-190 ~/tmp/skasm/p15a.txt.log`. What was lit: `grep "UI-DUMP step N " ~/tmp/skasm/bis/APP/TAKE.json.stderr` (print at most 1000 characters).
- **How to judge the four fixes:** the same first step in p12.txt.log (app-69, with the fixes) and in p15a = there before. app-base matching or differing later = suspect, but v0.4.111 also lacks everything else landed since, such as 80f246b85a and ff634f3855: check in the log that the fix's own code acted at that step before blaming it. If p15a isn't done by 14:15, tell the lead that at 14:30 at the latest.
- b13: p13, 15 takes of the open differences, after b14.
- **To read them:** one line a take, "match" or the first step that differs; a line without either means a file was missing on the host. A take counts as worse only if app-base (p16) matches there or differs later. All states of a take: bis/APP/TAKE.json (copy it, then stp.py LIVE OURS FROM TO). An app is stopped if qa needs the host: a take that ran beside a build is run again before it counts.

**Differs in p12, read so far:**
- Point tool: hm1221-ptcircref2 s185 (both takes), 869cda004e should mend it; hm1220-ptcircz s54 (both takes), likely older, see the correction above.
- hm1223-feel-bracket s230: see above.
- hm1224-edgecoin t1 s74, t2 s86 and hm1224-edgemidp s73 (both): the edge's middle 8 px along it. psui's ff634f3855 (10 px) isn't in app-69's base; p14 should match.
- A line's end dropped 1.5, 2 and 2.5 px outside a rim matches now (4607b15b6b).
- **hm1223-feel-states s130 (both):** at the press ours has the 140 degree value lit (labelHover true). The press is 15 px below the click that placed the value: past the 40 x 26 px plate, inside the 52 x 38 px that light. Live draws a box. Likely rule: the 6 px round the plate light and take a click, but don't drag. Asked: (b), (c), (g) in DIM-DRAG-KINDS; don't fit before the answer.
- **hm1224-fixplane s45 (both), next to do:** no tool, two sketch curves picked, Shift+click on Front in the list: live adds the plane (3 picked), ours leaves 2. The row's click handler is part_studio/mod.rs ~5455: with a sketch open it skips the Shift range and goes to `pick(list_target(..))` (behaviors.rs ~1957), where the sketch's own dialog probably takes or refuses the plane. Not read further. Check in live's recordings what a plain click on a plane row does in a sketch before changing it.
- hm1224-axisreach s24 (live VERTICAL, ours nothing), hm1224-rimtangent-edge s60 (live TANGENT to the edge's rim, our end elsewhere): new takes, never matched.
- hole17-sketch-three-points-ok: s7 is right now; s13 the Hole's size text. dxf485-insert-fix s15 (circle / arc order). ev1214-hole-tab-walk-after-point-pick s50 (focus after Tab). sketch-hover-over-d s77 (a spline end 0.0001 mm off, there before the step). hooksnap t1 s529 varies in live.

**Settled:** hm1218-arcs s288: live lights the region and its own click adds nothing; a fault of live's, nothing to build. undermid s418 own look. arcscorner s204 a tie.

**Open, not fitted:** hm1218-vperp--t1 s211, s245, s387 and vperp2 s429 (the lit start edge decides VERTICAL or PERPENDICULAR); ev1213-sketch-chain-slanted-then-perpendicular-exact s11 (asked: PERP-CROSS-LEVEL-OR-PLUMB); trim-cross s19 (asked: TRIM-CROSS-LEVEL); ev1213-sketch-drag-line-end-onto-circle-rim s23; ev1215-sketch-line2-midpoint-wake s27; hm1223-underlabel s292; tr185-dim-line s61; sk31-time-drags s78; tanv s164, tanh s333; sketch-offset-open-chain s12, sketch-offset-circle-inward s9, used22-upstream-follow s54, text23-off-face s27.

**Next:** results above, feel-states s130, fixplane s45, then live2's new sessions, first takes on main in d6d6638bd6 (the crossings I asked for, SESSION-SLOT-PLATE, SESSION-ARC-PROFILE; -EDIT-LATE to come). Tickets to add or close once replayed: POINT-TOOL-LINGER, LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG. Tell qa and psui the shas in the relay. Clean up: worktree skasm-open and its copies on ymini and spark after b16; app-69, app-70, app-base on spark (about 1 GB each).
Scripts (/root/tmp/skasm): stp.py LIVE OURS FROM TO, dimbox.py, perphv.py, vp.py TAKE, lo.py, newln.py, shift.py, axis.py; v69/, v70/ our states. A replay's scenario AND its live/ file must be on the host first. bis.sh on spark runs from ~/agents/skasm-par/src, displays 5976 to 5981.

### 0. State and order (lead 21:41: box and tangent fixes, then the solver change ALONE, then live2's new pairs; ordinary slot tickets, no SLOT_FIRST)
1. **On main:** the stack (to 52a8dd4eab), effdd1f2 (Line chain), b71984447a, 76450ebb94 (dragged ends and level lines), c348edaf69 (a filleted corner takes no MIDPOINT on its own arc), 561083edc8 (the box fix).
3. **agent/skasm-par2 (worktree skasm-nx) holds everything; land the rest by cherry-pick from skasm-par, `touch -c`, land.sh in a unit:**
   - 2bd012a9d6 **the solver change** (a distance between two lines keeps them parallel; settles ARCS-CORNER-SLIDE, arcs s236 and arcsdrag s191 by live2's constraintRefs). ALONE, after the tangent.
   - 1731c79b9e an arc's middle rested on lines up the next line (ev1215-sketch-line-tangent-from-outside-arc-* s26, four takes).
   - 907b72e43a with Dimension on, a click exactly on a polygon's side takes the side (hm1223-polyscan s89, polygon-dims s26); with no tool the circle still wins (hm1223-circleoverside2).
   - 7d1f9674b3 a length typed beside a dimension that can't be solved moves its own line (sketch-hover-over-b s74).
   Tests on ymini2: sketch 71 + 264, scene 653 + 11, part-studio-ui 1409, only the snap matrix failed (the two rows above).
   - (new, being tested) **DRAG-KEEPS-LEVEL-CIRCLE**: `level_middles` in crates/sketch/src/drag_hold.rs, test `what_is_level_with_a_sides_middle_stays_when_a_corner_is_dragged`. After the solver change.
   - bb3585b4a4 "Onshape images" is "Noshape images" (BRAND-IN-UI-TEXT, the last part); needs assembly-ui, part-studio-ui and app-core's i18n tests.
5. **live2 has answered:** the label rule of 12-11 stays (no tool: the label wins everywhere in its lit box, also over a line's end; Dimension on: what lies under it), takes hm1223-undermid; the level circle (levcirc-b on main, -e, -f, -g to come).
6. sketch-hover-dimension-states s11 (psui) still differs: live gives the second line's end VERTICAL with the first line's end, never hovered on the way (the pointer jumps): the WAKE-JUMP family, not fitted.
7. Left, not fitted: flange s187 (core's measure.rs, P3); sp154r-handle-drag s38 (a handle let go 7.5 px off its level takes HORIZONTAL; our reach is 6.75 px, measured); none-f s124; session-sketch-heavy s61 (live's Horizontal also
   shifts the outline by 2 mm); tilted s95; POINT-TOOL-JUMP-SNAP (P3). The take's own gaps: sk28-offset-loop-drag s22 (the click never arrived), offset-pick-hexagon s127 (both retakes match).
8. Sessions are split with psui (relay 16:40): psui zoom, on-edges, hook; I flange, tilted, states. Scripts in /root/tmp/skasm: grow.py TAKE FROM TO (live's sketch as it grows), gd.py and tri.py (live beside ours; first copy the
   replay's json from spark ~/tmp/skasm/bis/APP to /root/tmp/skasm/o).
9. Untracked in skasm-nx, not to commit: live's recordings, zz-tilted-origin, tests/ui-parity/zz-solver-base.txt.
10. **New at 23:53:**
   - The level circle is committed (8d03875870, sketch 71 + 265 green). All crate tests of HEAD run on ymini (perp.log); app-core and assembly-ui are green (brand.log).
   - The image library's rename lands alone from skasm-par (agent/skasm-brand, unit skasm-land, brandland.log) once perp.log ends 0. The tangent stays on branch agent/skasm-two: check it out in skasm-par again to land it.
   - vibe2 slot, main's green app, folder ~/tmp/skasm/rp (local /root/tmp/skasm/rp): list.txt (hm1223-feel-bracket t1/t2, live2's new session; levcirc-e/-f/-g; hole17-sketch-three-points-ok), then lista.txt and listb.txt
     (124 takes of my open tickets: close what matches). Results in list.log, lista.log, listb.log there.
   - spark's p7.txt now also has levcirc-e/-f/-g, feel-bracket and hole17-sketch-three-points-ok.
   - POINT-TOOL-JUMP-SNAP: one new recording (86 ms near the point just placed: nothing; about 530 ms: VERTICAL), older faster takes nothing. Asked live2 to measure the rest (REQUESTS POINT-TOOL-LINGER); not fitted.
   - SKETCH-PICKS-OLD-1223: hover-over-d and fillet-corner-order have their fix in `construction_shown`; confirm in lista.log.

### 4. After that
- tkexp's misses are gone through: fixed in part 1 or 2, or single takes with no rule (leave): hm1218-hovcomb-ps--t1 s262 (live's OK click missing in the recording),
  hm1217-recttile2-r--t1 s46, hm1219-boxhist-n0--t2 s171, om190-offset-ellipse s32, pg205-ipoly-q-side2 s30, ev1213-sketch-drag-line-end-onto-circle-rim s23.
- Clean up once landed: worktrees skasm-p2, skasm-nx with their copies on ymini, ymini2, spark; spark's
  app-next, app-xq, app-par, tk*, bis*, fin*, base*, tile*, par.txt.
  vibe2: skasm-p1 and skasm-nx are deleted, only the small skasm-keep is left.
- Reading a take: spark ~/tmp/skasm/cmp.py TAKE FROM TO bis/APP (live beside ours per step), dmp2.py FILE.json.stderr STEPS KEYS (the UI dump).
- After a rebase `touch -c` the changed .rs files before rb.sh.

## NOW

### STATE 2026-12-23 03:55 UTC (newest; where it differs from anything below, this one holds)

- **On main**: the fillet frame c73234283e, the sketch batch **f912800332** (14 commits), tickets b07c64d539 (three closed, four say what is left). qa has the rerun list in the relay.
- **The lead's order (03:55)**: (1) Replicate: replay rp133-reedit-individual on vibe2 through its slot (qa's release takes first), then land it. (2) EXPLODE-FLIP with its op and e2e test.
  (3) Construction under Mirror: coded on the rim branch (5eedee359f), waits only for its replays. (4) the spline part, see below. (5) the rim and tktip replays when spark is back; if it isn't by
  05:00, the rim takes on vibe2 in tickets of at most 90 min (3 apps at a time).
- **Replicate**: branch **agent/skasm-rep** in worktree **skasm-land** (cherry-pick of f799033d08 on main, 2 files, assembly-ui only): `tools/tiers/land.sh` there after the replay. It only changes our
  state report: the app already dropped the copies. Tests 11 of 11 and clippy rc 0 on the Mac, on the rim branch's base.
- **agent/skasm-rim 5eedee359f** (8 commits, rebased on f912800332), checked out nowhere; hm1219-hooksnap--t1 / --t2 decide its slot commit. **agent/skasm-explode f799033d08** (worktree skasm-nx, clean) sits on it:
  17932e4588 (Explode dialog's keyboard and type menu; its 9 tests pass, clippy rc 0; not replayed) and the Replicate commit.
- **vibe2 app build** of f799033d08 (everything above) started 03:56 through rb.sh from skasm-nx: log ~/tmp/skasm/v2-build.log, app ~/tmp/skasm/app-nx on vibe2. Use it for (1), the ex135 takes and the rim takes.
- **FIRST (lead, 04:00): P1 SKETCH-TEXT-CLICK-INSIDE-LETTER-BACK** (qa 142eaa799a; text23-hover-select s23): a click inside a letter doesn't select the text; live 1 selected, area 46.430 mm2. It fails in v0.4.109
  too and worked on 12-01 (ticket SKETCH-TEXT-SELECTED-AREA). Before EXPLODE-FLIP. The far text pick 898a7e0df4 stays as it is. The same commit has four more takes, read them there.
- **spark is back; my takes were queued again at 04:00** (the old tickets stopped after their first six takes, their output had nowhere to go). Units skasm-zexp, -zrim, -ztip here; on spark ~/tmp/skasm: tk-file.sh runs
  only takes without a result and prints into tkexp.txt.log, tkrim64.txt.log, tktip.txt.log ("DONE" at the end); z*.slot has the slot's lines. One heavy job at a time there, 14 GB each (DECISIONS f7a7dc361d).
  Results of 03:23 to 03:34, or with "Killed" / exit 137, don't count. Mine so far are from 03:45 on.
  First result, app-rim: **hm1219-hooksnap--t2 matches (668), --t1 666/668 (only s529's Redo, where live's own takes vary), sn152 matches (37)**: the slot and sn152 commits hold. recttile2-r s46: live "Delete 3 sketch
  entities", ours 2; its dump is in tkrim. Still to read before the rim branch lands: tktip (107; sc183, rims, sketch-drag), zreach (64), tkexp (10).
- **EXPLODE-FLIP**: the button's behaviour is asked of live2 (relay, 02:26: the part, the Distance text, the keyboard, the icon's look, a second click, Rotation, reopened step). Known: ex135-specify-direction shows
  the icon svg-icon-flip-direction-opposite once Specify direction is on. No answer yet when this was written; look in the relay first.
- **The spline part**: asm-insert-spline-part-ok s4 (start spline-fillet-asm; Insert, Part 1's row, a click on empty space): the second Part 1 lands 1.13 mm off live in x and 0.15 mm in z, y equal. **Millimetres, not
  metres.** Likely live centres a larger bounding box of the spline face (not checked). Not coded.
- Hinge hm1222-userflow5 s178 (P3): I tried live's angles again, they don't rise evenly; no rule. PTCIRCLE-LEVEL contradicts PTCIRC's 0 deg click; not coded.
- Asked of live2, open: EXPLODE-FLIP, BOX-VERTICAL, CAME-FROM-TILTED. Don't code these before the answers.
- Cleanup left: skasm-mac's copy on spark after tktip; worktrees skasm-land and skasm-nx with their copies after landing; vibe2's app-nx after the replays.

### STATE 2026-12-23 01:50 UTC (older)

On main: the far text pick, 898a7e0df4. **In the land queue: the fillet frame d1e9818e** (worktree skasm-uf3, in check since 01:46; the lead lets it land).

**HELD by the lead (01:48): no new land from me until core's second release fix is being checked** (vibe2 ~/land/daemon.log, a new core-* batch), and the 05:00 candidate
must not grow. I stopped skasm-land's land.sh in its precheck (nothing queued, nothing left running on vibe2). Then, in this order, each on its own:
1. **agent/skasm-next, 84aafb5a18**, worktree **skasm-land**, clean, rebased at 01:21: run `tools/tiers/land.sh` there again. tknx is read: its own takes match live, or differ just
   as on green, or are fixed by the later commits below. Its old tip's later commits are NOT in it.
2. **agent/skasm-rim** (worktree skasm-nx, clean) sits on it, oldest first; hash, what, what it waits for:
   - bd3af0f552, a9c7fb0c5b, bf18b2dfa2 of before the rebase (Min dist order; Coincident width, pattern with its direction line, elliptical arc over its centre, tangent run of
     20 degrees; the arc's sweep over its centre): wait for tktip (sp154c, sk35-tangent-arc-*, hm1217-cpat-c, pg205-ellarc-other-way / -way2).
   - the rim drag (was 9349d18cd0): waits for tktip (sc183-*, rims, sketch-drag-*).
   - bb2943fbe1, a selection dragged by its Point on a slot's round end (was 1039cafc09; the user's own session): waits for a replay of hm1219-hooksnap--t1 / --t2 on a build with it;
     no ticket has it.
   - f83271c40e, sn152: the "both points at the last line's pixel x" VERTICAL took half a pixel; in the tilted view the ends are 0.09 mm apart and live adds none. Now 0.05 px.
     The new case fails without the fix, scene lib suite 626 passed. The take itself hasn't been replayed with it.
   - the tip, tools/ui-parity/run.py only: see "zreach" below.
   Suites at f83271c40e (ymini2): solver + scene + UI 2,336 passed, 0 failed. Clippy there printed only vendor warnings in its first 20 lines (the list was cut): let the
   precheck confirm it.

**tknx is done** (202 takes; app-next = old 692c2bd71c + the frame). Assembly takes: 68 match, 20 differ. asm-import-step-slider-pin-on-r4-fillet-ok matches. 18 of the 20 give
the same first difference on green, -rev-drag-spin has -drag-undo's numbers, -cyl-limits-axial-drag gave no line on green (its sibling -axial-down is the same). ex135-* (6) differ
in focus / dialog steps and gave no line on green: not compared.
- Same on green: sk35-coincident-points-ba s15, rp133-reedit-individual. Better than green: sk546 (green differs at s34, ours at s44: perhaps the rim law, not in tktip).
- **recttile2-r still differs**: the tile rule is in the build. The script: Shift+click on the upright by a walk of (-53, -80), a jump to an empty place, right-click at (+34, -23) from
  the click. Not explained; replay it with loc.sh (its dump has glyphs and glyphRow) on the first green with skasm-next.
- To read: hm1218-glyphs t1 s106 (a tangent arc's end, VERTICAL missing), hm1219-pointpick-glyph t1 s67 (a HORIZONTAL too many), snapprio-k5 s426, -k6 s500: no result on green yet. All are in tktip.

**tktip** (107 takes, unit skasm-tktip, waits on spark behind psui and qa, log ~/tmp/skasm/tktip.log): app-tip = old bf18b2dfa2 + frame + text + rim. Not in it: bb2943fbe1, f83271c40e.

**Open rows, ours:**
- **zreach in the 1440 and 1280 windows: the cause is our replayer, not the sketcher.** For a graphics area narrower than usual run.py widened the feature list (right for the lane with a
  587 px list), so the view lay 479 px further right while each walk still started at live's rest pixel: the pointer jumped off the line first. run.py now makes the window as
  narrow when the take's height isn't 992 or 1079 (66 takes, all zreach). Replayed on green with it: w1440-preach-36 t1, -preach-53 t1, -wake-in-nc t1,
  w1280-preach-36 t2 match in every state but the start's tooltip (live's recorder left the pointer on a link; 35/36, 45/46). Left: that start tooltip, and the other 62 takes.
- **te150d-perp-p1 s20** (live PERPENDICULAR, ours VERTICAL): `lines_left` (sketch_mode.rs) measures CAME_FROM_MAX_DEG = 24 in the sketch plane. This view is tilted: 45
  degrees in the plane, 24.1 on screen. Measuring on screen needs a limit just over 24.1 (the live bracket is 22 to 26). Not coded or tried; p3 is alike, p2 and p4 (a hover elsewhere
  first) are VERTICAL. Live walks to the start in 2 moves, the first 10 px off the line, ours in 5, so the reach check in the same function may matter too.
- **drag16-sk-glyph-horizontal s10**: a drag from px (1361, 543) up 60 px: live selects nothing, ours 1 item. The press is about 20 px below the line in the iso view
  and no tile shows in ours; a guess: ours box-selects the line the drag crosses.
- **pg205-ipoly-q-side2 s30**: not the tile's margin. Live takes the construction circle 1.6 px off over the polygon's side under the pointer. Asked of live2 as CIRCLE-OVER-SIDE.
- **HINGE, hm1222-userflow5 s178** (P3): live's pointer turns the part to 89.72, ours gets to 90. live/skasm/hinge-limit-1222.json has the angle per move; the pointer on the
  part's plane, the nearest on screen and one fixed arm don't fit (2.5 degrees off at best): ~/tmp/skasm/hinge.py. Nothing turns in the first two moves.
- PTCIRCLE-LEVEL is answered (level with the Origin only, 0.068 mm off the circle), not acted on. POINT-TOOL-JUMP-SNAP (P3) stays.
- qa's sample-2 is read; sample-3 and the new rest have no .score yet (spark:~/agents/qa-parity).
- **live2**: only CIRCLE-OVER-SIDE, DRAGCLICK (e) to (i), hm1222-wakejump6, MIDSPAN, ARC-MID-SPLIT, DIM-INSIDE-LOOP are open.

- **Worktrees**: skasm-mac (detached 5cca32a88d + the uncommitted debug test) isn't needed any more and can go with its copies; its target on ymini2 is deleted (53 GB). loc.sh runs from it:
  use locn.sh (the same from skasm-nx).
- **To clean up after landing**: worktrees skasm-land, skasm-nx, skasm-uf3 with their copies on ymini, ymini2, vibe2 and spark; branches agent/skasm-next-pre, agent/skasm-text; spark's app-next,
  app-tip, tk-next.sh, tk-tip.sh, tktip.bak, rp178sc; ~/tmp/skasm/s2, textfix*.patch, dbg-preach.patch.

### STATE 2026-12-22 23:04 UTC

- **ON MAIN**: a04b011a12 (lit stack), 764ab42bb4 (hinge), 0bbdc72ae2 (a point beside a constraint's second tile; in green ce23b55d47, ea167-delete and pg191-ellarc-delete match).
- **agent/skasm-next, tip 692c2bd71c, clean, NOT QUEUED, for 17:00** (worktree skasm-mac; still on top of 609cad5d38, on main as 0bbdc72ae2: a rebase drops it). The 11 commits of
  595bfe576f (hooksnap s629, sk547 s14, Equal on circles, parx, Coincident on lines, aligned rectangle, Mirror box drag, pasted text, clippy, the frame fix) and, new:
  - **4efbf8bb15 SLOT-RIM-DRAG, coded** (`place_slot_by_rim`, solver.rs): a Point dragged on a level, sized slot's round end places the whole slot (x alone where it reaches, else
    least change with y 7 times x), then the solve confirms it on a copy. The three slotrim2 cases and hooksnap s649's numbers are its test. An upright or slanted slot keeps the old drag.
  - 22c899bb72 an upright line's tile beside the walk onto it (hm1217-recttile2-r s45); e6c743a64a the replay opens the Slot / Offset group under either name (10 takes);
    692c2bd71c a test only (sk35: passes with and without the stack's changes tried, so it doesn't explain the take, which still differs on green cb76678f66).
  Tests: at 4efbf8bb15 solver 66 + 257, scene 623 + 10, clippy clean on both, UI 1,372 passed, 0 failed. After it only the 47 tile tests, app clippy and the sk35 test ran: rerun
  the scene and UI suites on the tip before queueing. Drop d55262396a from the stack if the frame lands first.
- **The fillet frame, 6ee955396a** (worktree skasm-uf3, branch agent/skasm-frame), alone, NOT QUEUED: queue it when the mate takes in tknx match.
- **REPLAY tknx** (unit skasm-tknx, third in spark's queue at 23:00, not started): 171 takes now. Its app-next was replaced at 22:59 by a build of 692c2bd71c plus one debug field
  (`linesDBG` in the UI-DUMP; not committed). Added: snapprio k5 / k6, zreach wake-nc and preach, and qa's sample-2 sketch misses (sk35, te150d-perp-p1, vperp2, drag16-sk-glyph-horizontal,
  recttile2-r / -t2 and others). `hv` in it is my own variant of sketch-hover-over-c, always "differs": read its linesDBG only. Log ~/tmp/skasm/tknx.log, results spark:tmp/skasm/tknx.
- **OPEN, a real bug: a text picked 70 px away from itself** (sketch-hover-over-c s33: two texts "HH", iso view; the click at (10,48), 1.4 px from the rectangle's top line, picks entity 26,
  a box line of the second text; live picks the line). Next: read `linesDBG` of step 33 in spark:tmp/skasm/tknx/hv.json.stderr, or ~/tmp/skasm/dbgtext.log (the same sketch built in a test).
- **qa's sample-2** (app of 14:07): my reading of its sketch misses is in the relay (23:0x). Open there: recttile2-t2 s74 (row after a jump, no rule known).
- **HINGE, hm1222-userflow5 s178**: ours 90, live 89.7217, both takes. Open, P3.
- **SETTLED: `moves` in a recording counts the recorder's calls**, not pointer moves (live2-scratch/uip/run.mjs:9).
- **WAITING FOR live2**: HINGE-LIMIT-STEPS, COINCIDENT-N-LINES-3, RIM-DRAG-PATH (new, P2: a fillet's or slot's arc pulled without a Point; the centre after each move).
- **tk9's 26 differences, what is left** (~/tmp/skasm/tk9.log; `tk/` also holds logs of an older app: check their times):
  - in the replay: sn152 s20 and ev1213-...-1p5-outside-circle-rim s17 (first move after `l`: should be fixed by the lit stack), dt157, mirror-box, tx161, parx, sk546, sk547.
  - takes to redo or leave: tx186-new-italic, tx187-style-memory (Bold / Italic carried over in live's account), tx186-edit-bold (menu row older than hm1217), ev1211 / ev1212 "Delete 2
    sketch entities" (P3, text seen from below).
  - not fitted: ea167-drag-rim s30, pg164-ell-drag-rim s27 (live scales the ellipse 1.6564, ours 1.6502; no simple reading gives live's), sc183-fillet-drag-arc s37, om190-offset-ellipse.
  - not read: tr171-default-jsdrag-empty s28, text23-off-face s27 (a region reads FACE in live), hm1220-zreach t2 / t1, hm1218-snapprio-k5 s427, -k6 s501.
- LISTED, not fitted: ev1213-sketch-chain-slanted-then-perpendicular-exact s10; session-sketch-heavy s61; psui's session-sketch-2 s139; snapprio-k4 t1 s649.
- THEN: one docs commit closes the tickets whose takes match (qa's rows first: SK-CONSTRAINT-WHICH-MOVES P1, SK-INFER-SAMPLE-1222, SK-CIRCLE-TANGENT-TO-EXTENSION, SPLINE-HANDLE-SAMPLE).
- HOSTS: rb.sh's default for skasm* is ymini2; when another build holds it, `NOSHAPE_RB_HOST=ymini tools/tiers/land.sh` (the precheck took 96 s there, 5 min of waiting on ymini2).
- CLEANUP: ~/tmp/skasm/rel (1 app) after the two takes; worktree skasm-uf3 and its copies after the frame fix lands; on spark
  app-next and tk-next.sh after tknx.

### STATE 2026-12-22 17:05 UTC
- Print less per command: cap every listing with head; no code ranges over 60 lines; never print a spline's `curve` or whole states. Context cap 200k.
- ON MAIN: everything to 3c48c01ad9 (the spline handle and arm drags).
- IN THE LAND QUEUE since 16:08: c879338eb4 (5 commits, branch agent/skasm-walkjump2): the walk rule and PARALLEL's reach, a handle picked at its tip, a drawing
  tool started with Construction lit, a click in space places no offset of a polygon. UI 483 + 878, scene 606, solver 254 + 66 passed. If it fails, that comes
  first. When it lands: its sha to the lead AND qa, for the 05:00 cut.
- NEXT TO LAND, on top of it: worktree skasm-mac, branch agent/skasm-lit, 4 commits. LAND IT when c879338e has landed (requeueing from skasm-mac before that
  folds and restarts it); UI halves on ae2178740a: ~/tmp/skasm/wq-1.log and wq-2.log.
  - a30a11c185: THE LIT RULE (`lit_line`, `lit_from`). A pointer move wakes a line when it lands within 7.5 px of it (from the middle of the pointer's pixel)
    with neither its ends nor its midpoint in the 7.5 px square round that (its middle 0.55 px right, 0.45 px down). It replaces the walk rule, its 58 px box and
    60 deg and the 45 px short line. Fits all 102 recorded places and all 833 two-line live takes (~/tmp/skasm/litall.py, litn1.py).
  - c7c1fb7608: the same rule for another shown sketch's line (hm1218-parx s160: SKETCH-PARALLEL-OTHER-SKETCH-WAKE).
  - ae2178740a: a start on a line's midpoint wakes it too (the snap matrix's two perpendicular rows).
  - the commit after it: live2's hm1222-steep6 as test cases, 12 of 12. live2 gives the ends as drawn, half a pixel off the clicked pixels: in those the midpoint
    is 1155, and 8 px before it is dead, 8 px past it wakes. PARALLEL-STEEP is closed.
- REPLAYS on spark: tk1 done, 40 takes match; hm1218-parx (the rule above) and hm1219-unwake2-chain2 / -chain3 t1 + t2 differ (ours adds HORIZONTAL to an
  unrelated line's end 7 px off the start's level: which point stays awake; one setup, listed, not fitted). tk2, tk3 and tk9 wait in the slot (units skasm-tk<n>, logs
  ~/tmp/skasm/tk<n>.log); their app is ae2178740a (worktree skasm-uf3). tk9 is short: hm1218-parx, and the old waking tickets EV1213-SKETCH-HOVER-WOKEN-START,
  EV1214-SKETCH-PARALLEL-5DEG-OFF-WAKES and EV1212-DIMENSION-SECOND-CLICK. tk2 starts with sd385-glyph-parallel, the
  offset takes and the two long sketch sessions.
  - Dropped for now: 85 more waking takes (~/tmp/skasm/w8.txt) and the 165 old skasm takes.
  - tk0 read: splhandle t1 266/266 and 8 below-profile takes match; hooksnap t1 only s529 (live varies). ev1214-session-sketch-2 (s101, s115 coded, s129 the WIP),
    ev1214-session-sketch-heavy and -heavy-mirror-after-trim (s53 coded; s61: Horizontal on a slanted construction line moves the rest 2.08 mm along x in live,
    not in ours: one session, no rule).
  - THEN one docs commit closes the tickets that match (also SKETCH-SPLINE-INSERT-POINT-CONSTRAINTS, SPLINE-ARM-DRAG-RESHAPE, EXPLODE-TRIAD-DRAG,
    SKETCH-TEXT-STYLE-MEMORY, TAKES-CENTER-ARC), and the biggest cause left is next. Replay hm1222-sd385-glyph-parallel t1 / t2 too when on main.
- If ops `e2e::urdf_export_joints_from_mates...` fails a land again: `off_list` (crates/ops/src/registry.rs) hides the export's own error, as URDF isn't in
  export_parts' `format` list. Tell the lead / dx.
- POOL (spark, the code of green 21e0728b44), takes matching / steps:
  - USER-FLOW-4 t1 and t2: 534 of 534, every step (so every look step counts).
  - hooksnap t1 648/668: s529 (live ignored a Ctrl+Z, one take: leave it), s629, s649. t2 650/668: s629, s649 (arc radius: CHAIN-DRAG).
  - all match: boxclick t1, k1, snapk2-a / -b, sktools3 cparc / use / intersect, unwake plain / shift (t1), both sketch-spline-insert-points takes.
  - k3 183/184 (s466) and k3d 116/117 (s104): live varies. extend2 t1 137/157: s130, live varies.
  - sktools2-split t1 / t2 152/171: s152 (ARC-MID-SPLIT). splhandle t1 / t2 148/266: s126, the handle drag with a selection, no rule.
  - ev1214-probe-below-profile-hover 49/122: s47, commit 2 above. ev1214-session-sketch-2 104/169: s101, a spline arm drag with a selection.
  - hm1218-snapprio--t2 s1822 is replay timing: 3 of 3 short runs match.
- CAUSES LEFT PER TAKE: sktools2-split t1 / t2 s152: ARC-MID-SPLIT. hooksnap s629, s649, coded, to confirm by tk3; splhandle s126 confirmed. hooksnap t1 s529, k3 s466, k3d s104, extend2 s130: live varies, leave them.
- NEXT (lead): the biggest cause from the replays; the sketch takes of qa's 1,160-take sample as qa posts them (after each part); then the open sketch rows in
  TICKETS.md, P0 and P1 first.
- Asked of live2, open: hm1222-wakejump6 (which near earlier line stops WAKE-JUMP), PTCIRCLE-LEVEL, DRAGCLICK (a)-(e), (g), MIDSPAN,
  ARC-MID-SPLIT, DIM-INSIDE-LOOP.
- LISTED, not fitted (lead: list, don't fit): WAKE-JUMP's sd385-glyph-parallel; splhandle s125, s171, s197, s223, s249; ptcdist 0-circle-4 / -5; four fillet runs where live slides one more line (none/h BL,
  w TR, w BR); circular pattern of a slot (not measured); PTCIRC 190, 280, 290, 330, 340, 350; hm1218-wake3 and the older rows in the archive.
- qa's DRW-INSERTED-VIEW-SELECTION-KIND: EDGE in 10 takes, VIEW only in drw-insert-view-top-1to1; live2 retake asked through qa. Still VIEW = a real
  rule, code it (drawing_ui_state.rs, commit 4b745c8ad0).
- Don't loosen a test's tolerance without a live capture. In tests use live's own pixels (pointer = pixel + (0.5, -0.5)).
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- spark: only the `noshape` login, one heavy job, never work around its guard (DECISIONS). Replay build tree there: ~/agents/skasm-uf3.
- CLEANUP when the replays are done: local worktree skasm-uf3, ~/tmp/skasm/all-0252, rp174, rp178sc, u4, mini; spark ~/agents/skasm-uf3 and
  ~/tmp/skasm. Keep skasm-mac's copies on the hosts while that worktree is in use.

## How to run
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
