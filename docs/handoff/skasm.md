# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 16:44 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).


## Now (12-24 16:44 UTC; this part wins over everything below)

**The lead's order (16:13):** 1) read p14's results as they come and fix what differs in what a drag or click does first; 2) SKETCH-SNAP-PRIORITY-CROWDED, its own run on spark; 3) the open sketch and mate differences by priority in docs/TICKETS.md. DIM-DRAG-KINDS, CROSS-DRAWN-WAY and PERP-PLUMB-NO-ORIGIN wait for live2. **The sha list for the 05:00 release to the lead by 22:30.** ymini and ymini2 stay with the release until qa is through; builds on vibe2 or spark. At most 40 lines of output per command, end the turn at 180k.

**1. Landing (vibe2's queue):**
- **On main, for the sha list:** batch 1 442b36cb1d (a plane's row joins the picks), 5ff56264b4 (plumb 8 px left to 6 right), ff3253cc5a (tangent backwards); e893d264a5 (the rim drag); batch 2 8d62248891 (level line across an upright one), e3d8669e58 (named model edge); 22709095e0 (the mate's quarter turn).
- **Queued:** batch 3 **f8a8f2bc** (worktree skasm-open: a spline handle's tip; a value gives way to a line's end), queued by hand at about 16:27 after l23.sh's try failed on a git fetch; l23.sh is over. **0f9b5e84** (worktree skasm-handoff: run.py skips the tooltip of Onshape's site links, two tickets closed), being checked since 16:22.
- After the mate fix: asm-spline-revolute-pin-to-fillet-arc-ok still has to be replayed on app-71.

**2. Runs going on by themselves (units; none had a result at 16:44; logs in /root/tmp/skasm):**
- **skasm-b18** (b14.log "PART ..."): p14 on spark, app-70 (all seven fixes, not the mate one), 107 takes in tickets of 30, then p16 (b16.log). Results spark ~/tmp/skasm/p14x-a?.log. The lead put its first ticket back in line at 16:26. p17 left spark (unit skasm-b17 stopped, p13 too).
- **skasm-sn** (sn.log): SNAP-PRIORITY-CROWDED on spark, app-70: ticket sn1 = qa's seven chunks hm1218-snapprio-k1 to -k6, -k3d (from /root/qa-scratch/suites/snapprio/chunks-noundo), then sn2 = snapk2, narrow, p26far (23 takes). Results spark ~/tmp/skasm/sn1.log, sn2.log, states in ~/tmp/skasm/snb/. All differing steps of a take: `stepdiffs.py run.py LIVE OURS`. The last run (12-19) was 714/763 and 635/652; most of it was fixed since.
- **skasm-v18** (v18.log "PART ..."): vibe2, **app-71** (= main with batch 2 and the mate fix, copied from the land queue's own build), ten tickets of 28: the P1s and 48 takes of the last three days with no replay found (assembly multi, tree and dialog drags first), then p17 (223 takes of my open tickets). Lists p17v-a?, p18v-a?, results ~/tmp/skasm/<list>.log, states ~/tmp/skasm/vb/.
- **skasm-pl1 (vibe2), skasm-pl2 (spark)**: the test build of the take player, waiting for a build slot; **skasm-pw** (pw.log) then plays 12 takes on the host that is ready first.

**The take player (new, NOT RUN YET, only clippy is clean):** branch agent/skasm-all in worktree skasm-par (main + batches 2 and 3 + the mate fix + its one commit): crates/part-studio-ui take_player_tests.rs and tools/ui-parity/play.py play live's sketch takes in test windows, without the app or a slot (tests/ui-parity/README.md, last part). First compare the 12 of sample.lst with their app replays (ptcircz--t1 may differ, the others match in the app); mend the player until they agree, then play all empty-start takes, then snapprio's chunks with --graphics (for them add the chunks to tests/ui-parity on the host; `sketch_takes` lists empty starts only). Land it alone, on origin/main, once it is right. Stop the other pl unit when one has built.

**Closed today:** SK-INFER-SAMPLE-1222, EV1214-SKETCH-DRIFT-L2EE, ASM-453, GLYPH-CIRCLE, SKETCH-DRAW-EDGE-CASES. EXPLODE-TRIAD-DRAG is probably fixed (ex135-specify-direction has the same drag and matches): v18 has all ex135 takes. `stat.py` (run from skasm-handoff, reads all-results.txt gathered from spark's logs) lists each open ticket's takes with their last result.

**3. After that:** the takes that still differ in p14 and p17, those that change what a drag or a click does first.
- hm1223-feel-bracket s230: the R5 value 5.5 px from its own arc gives way, live's moves: waits for DIM-DRAG-KINDS. The 6 px limit stays until then.
- Should match on app-70: ev1215-line2-midpoint-wake, vperp2 s429, hm1218-bracket s211, ptcircref2 s185, ptcircz s54, edgecoin / edgemidp s73, sk546-drag-equal-circles-rim s45 (its test is on main since a23d98566e).
- Not fitted, small: pg164-ell-drag-rim s27 and ea167-drag-rim s30 (0.4 %), ev1213-…-onto-circle-rim s23 (one take), sketch-hover-over-d s77 (0.0001 mm); mate drags asm453-revolute-drag-after-ok s13 (0.5° off) and asm433-rev-drag-spin (0.1°): under a pixel, closed (revfit3.py).
- Not ours: dxf485-insert-fix s15, hole17-sketch-three-points-ok s13, ev1214-hole-tab-walk s50 (psui's), hm1218-arcs s288, undermid s418 (own look), arcscorner s204, sk31-time-drags s78 (DECISIONS be0bb3b0c3), tanh s333, sk28-offset-loop-drag s22 (live's click never arrived), feel-states t2 s134 (live's t1 agrees with ours).

**Waiting for live2 (REQUESTS.md 11976 on):** DIM-DRAG-KINDS (own curve / another curve first, then (a) to (h)), CROSS-DRAWN-WAY, PERP-PLUMB-NO-ORIGIN (then the square chain line, 7b09cbedd2 on agent/skasm-perplevel).

**Tickets to add or close once replayed:** POINT-TOOL-LINGER, LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG. Landed shas to qa / psui through the relay. **Clean up:** worktree skasm-open after its lands (copies on ymini, vibe2, spark), branches agent/skasm-l1, -l2, -l3, -rim; app-69, app-70, app-base on spark after sn2 and p16; vibe2 ~/tmp/skasm (app-71, vb, play) after v18; branch agent/skasm-mate.
Don't switch a worktree's branch while rb.sh still copies it. A replay's scenario AND its live/ file must be on the host first. Scripts (/root/tmp/skasm): cl.py TAKE (each click's new constraints), two.py (t1 against t2), dj.py TAKE OURS FROM TO, cmp15.sh, ho.py (this part from now.md).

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

(Older states, 12-22 17:05 to 12-23 01:50: the end of docs/handoff/archive/skasm.md.)

## How to run
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
