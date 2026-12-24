# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 01:18 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).


## Now (12-24 01:18 UTC; this part wins over everything below)

**Order (lead):** the tangent, then the solver change ALONE, then the rest; all for the 17:00 release. No SLOT_FIRST on spark, one Mac per run.

**On main since:** 45a23067b8, the image library's rename (BRAND-IN-UI-TEXT: close it in TICKETS ~5675, delete the branch agent/skasm-brand).

**five.txt on spark (app-sol; still running at 01:18: `ssh -n spark 'grep "^app-sol" ~/tmp/skasm/five.txt.log | grep -v ": match" | cut -c1-190'`):**
- **Tangent:** tanr t1 matches; tanh t1 197 of 198 (only a state after the recording's last step, not ours); hook t1/t2 pass the tangent's steps and stop at the known s240; tanv s164 is the known leftover. Still to read: tanh t2, tanr t2.
  Ready: agent/skasm-two (49e2db2dce, 3 files) is checked out in skasm-par, rebased and touched. If the t2 takes agree and the midpoint takes below aren't its doing: unit skasm-land with /root/tmp/skasm/land.sh.
- **To settle first:** ev1215-sketch-line2-midpoint-wake-2px-150ms / -300ms / -600ms and -3px-300ms s27: live HORIZONTAL, ours MIDPOINT (29 of 38). Not known whether main has it: main's app replays the four on vibe2 (unit skasm-rpd,
  rpd.log). If main matches, a commit in app-sol did it: look at 1731c79b9e (an arc's middle rested on) first, that is a guess.
- **Solver change (2bd012a9d6): its own takes do NOT match yet.** distpar s56, arcscorner s196, arcs s236. Not ready to land.
  - **distpar:** the other line turns, but its ends land wrong. Live's rule, from s56, s61 and s73 (two takes alike, all 12 points within 0.0001 mm of the formula): the first line's free end stays; the line through it and the
    dragged end (or, when they are on different lines, at the dimension's distance) gives the direction; every other end moves from where the DRAG began straight along the new normal onto its line, so that line gets shorter.
    With the held end H, the dragged end D and rise = the lines' offset between them: along = sqrt(|D-H|^2 - rise^2), direction = (D-H) turned by (along, -rise).
    In code: `place_lines_apart` in crates/sketch/src/shapes.rs, called from `Sketch::drag` (solver.rs) before the polygon's side; only for two lines held by nothing but that distance; test `a_line_a_distance_from_another_turns_with_it`
    (solver_basic.rs) has live's points. Commit e594148b97, scene 654, sketch 71 + 266 green; not replayed. It lands squashed with 2bd012a9d6.
    "First" is taken as drawn first; live2 is asked whether it is the one picked first (REQUESTS LINES-APART-ORDER).
  - **arcscorner / arcs s236 (the D shape):** live's constraintRefs are the same constraints as ours, yet live shows all black and moves nothing. By our count the arc's end is still free along its circle. It sits at the top of the circle
    on a level line, where the line can't move to first order; that this is why live calls it defined is my reading, not measured. No rule written.
- Known: polygon-dims-undo-redo s26 and hover-over-b s74 still differ although 907b72e43a and 7d1f9674b3 were meant for them and are in app-sol: NOT ready, look again.

**agent/skasm-par2 (skasm-nx), new commits:** c65120da13 (an arc's end stays) and 50371fab35 (a rim under the pointer as Line starts gives no TANGENT until left or rested on elsewhere; ev1213-sketch-drag-line-end-1p5-outside-circle-rim s17,
f6e9873125 only covered a jump). Both: scene 654, sketch 71 + 266 green, their tests fail without the fix; neither is in app-sol, so both need a build and replays (also the siblings -2-, -2p5-outside, -line-45deg-1mm/-2mm-no-hover).

**Perpendicular: HELD.** live2: the limit lies between 6.78 and 7.0 px at every length (80 and 600 px in two takes, 150 and 300 px one so far), so 6.75 in 2781273fa7 is a little low. The rim's tangent still holds at 7.30 px: it needs its own
constant; a finer take (6.6 to 9.2 px) is queued. Run the snap matrix again with the final values.

**vibe2 (main's app):** lista and listb of my old tickets, folder ~/tmp/skasm/rp. Not done: close the tickets whose takes match. Misses read: sketch-hover-over-d s77 is 0.0001 mm, its real one is s101 (Fix with a plane selected too does nothing in
live); us201-tangent-circle and us201-extend-to-used need a retake (all three in REQUESTS 00:47); tr185-dim-line s61: after a Transform drag, a click on an empty spot and OK the line has moved in live, not in ours (not looked into). Known: ea167 s30, om190 s32, tr171. More, not read: sketch-offset-open-chain s12 and
sketch-offset-circle-inward s9 (selection count), used22-upstream-follow s54, text23-off-face s27. Not mine: tx466-font-width, dr463-balloon-second-pick, dr454-hole-table-types, asm-insert-spline-part-ok. rpc.log: the rim take again on main's app.

**Running by themselves** (logs /root/tmp/skasm): skasm-five, then skasm-p7 on spark (~/tmp/skasm/p7.txt.log: perpendicular, level circle, bracket, undermid); skasm-rpc and -rpd on vibe2 (waiting, queue 5; lista and listb are done). live2 still owes POINT-TOOL-LINGER and DIM-EXTENSION-LINE-DRAG.
Scripts: stp.py and d1.py LIVE OURS FROM TO (live beside ours, step by step), fixscan.py, rimrest.py, neg.sh (a test fails without its fix).

### 0. State and order (lead 21:41: box and tangent fixes, then the solver change ALONE, then live2's new pairs; ordinary slot tickets, no SLOT_FIRST)
1. **On main:** the stack (to 52a8dd4eab), effdd1f2 (Line chain), b71984447a, 76450ebb94 (dragged ends and level lines), c348edaf69 (a filleted corner takes no MIDPOINT on its own arc), 561083edc8 (the box fix).
2. **Next to land: the tangent off an arc's end**, squashed on agent/skasm-two in the land worktree skasm-par (3 files): VERTICAL, then the tangent (7.3 px at any length), then HORIZONTAL; level with the line's own start counts as
   level (hm1223-feel-hook s111). Before landing: the snap tests (snap.log) and hook t1/t2, tanh t1/t2, tanr match in five.txt.log. In d4 both tanh takes differed only at the end state after the last step (our dialog null, 197 of
   198): run again. hm1223-tanv s164 (VERTICAL 8.0 px off) stays open.
   The snap matrix rows line/arc-end/tangent/100 and /200 had read DEGREES as pixels (`deltaDeg` in live/feel/sketch/raw/infer.mjs); corrected.
3. **agent/skasm-par2 (worktree skasm-nx) holds everything; land the rest by cherry-pick from skasm-par, `touch -c`, land.sh in a unit:**
   - 2bd012a9d6 **the solver change** (a distance between two lines keeps them parallel; settles ARCS-CORNER-SLIDE, arcs s236 and arcsdrag s191 by live2's constraintRefs). ALONE, after the tangent.
   - 1731c79b9e an arc's middle rested on lines up the next line (ev1215-sketch-line-tangent-from-outside-arc-* s26, four takes).
   - 907b72e43a with Dimension on, a click exactly on a polygon's side takes the side (hm1223-polyscan s89, polygon-dims s26); with no tool the circle still wins (hm1223-circleoverside2).
   - 7d1f9674b3 a length typed beside a dimension that can't be solved moves its own line (sketch-hover-over-b s74).
   Tests on ymini2: sketch 71 + 264, scene 653 + 11, part-studio-ui 1409, only the snap matrix failed (the two rows above).
   - (new, 12-23 23:15) **PERP-REACH-DEGREES**: PERPENDICULAR (and the tangent through the start) from 7.5 px at any length instead of 360 / L; no live recording speaks against it (/root/tmp/skasm/perpscan.py). Commit "a line square to
     another snaps from 7.5 px"; matrix rows and doc row with it.
   - (new, being tested) **DRAG-KEEPS-LEVEL-CIRCLE**: `level_middles` in crates/sketch/src/drag_hold.rs, test `what_is_level_with_a_sides_middle_stays_when_a_corner_is_dragged`. After the solver change.
   - bb3585b4a4 "Onshape images" is "Noshape images" (BRAND-IN-UI-TEXT, the last part); needs assembly-ui, part-studio-ui and app-core's i18n tests.
4. **Running by themselves** (units here, logs in /root/tmp/skasm): skasm-perp (all three crates on ymini2, perp.log: the perpendicular commit), skasm-lev (sketch on ymini, lev.log: the level circle). bool's gate holds spark; behind it,
   by themselves: skasm-solb builds app-sol (its copy on spark already has the perpendicular change) and puts e4.txt into the waiting ticket five.txt (skasm-five; results spark ~/tmp/skasm/five.txt.log; if solb.log says "not swapped",
   queue e4.txt: `~/bin/slot bash ~/tmp/skasm/bis.sh e4.txt`); skasm-p7 replays p7.txt (58 perpendicular takes + levcirc-b, undermid, sk31-time-drags, mid-drag). An old five.txt.log of 11:30 lies there until it starts.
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
