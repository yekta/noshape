# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 18:45 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).


## Now (12-24 20:07 UTC; this part wins over everything below)

**The lead's order (17:5x):** 1) land agent/skasm-all by 22:00 for the 05:00 release; 2) the player's run over the 3,002 takes, listed by cause, the biggest first; 3) answer psui on edgemid* if it asks (not asked yet); 4) open sketch and mate differences by priority. Updated sha list to the lead by 22:30 (message_agent). Waits in the background, 40 lines a command, end at 180k.

**1. Sha list, all on main:** a70c9cf680, b2f04cb83c, 3bbc1d5e79 (Undo and Redo while a part is dragged, a drag with a mate dialog open, the box replay; landed about 17:40), 442b36cb1d (a plane's row joins the picks), 5ff56264b4 (plumb 8 px left to 6 right), ff3253cc5a (tangent backwards), e893d264a5 (the rim drag), 8d62248891 (level line across an upright one), e3d8669e58 (named model edge), 22709095e0 (a mate's quarter turn), b095b83b9a (spline handle's tip), 426c0b09ad (a value gives way to a line's end). Add the ones below once landed.

**2. agent/skasm-all is on main (12-24 19:50), eleven commits:** dd3ddd90ae (the player), b165cadcee, 98c0c8625d, 160aec40dd, 0cb102500c (run.py and player), 2d3cef73fd (a level line toward a woken upright one), abc26be44d (the Point tool's points), ddd8348447 (the value rule), a69de329d6 (no snap along an arc's radius), ac92ef3f79 (Concentric and Normal; all six sktools4 takes match), d7449ea56b (a point on a circle's centre). Tests green, 489 takes played, none worse. To do: tell qa and psui (relay) that the player exists.

**2a. OPEN FOR THE RELEASE: 426c0b09ad** (a value gives way to a line's end) may have broken dragging a fillet's arc end: cd458-fillet-arc-end-drag s37, cd463-fillet-arc-end-select-drag / -probe s41 (live: R5's value lies over the end and takes the drag; ours moves the corner), cd458-arc-end-hover s62 (the other way round). The player shows all four, with --graphics too; app-71 matches, but it was built at 16:19, before 426c0b09ad (17:11). Unit skasm-a72 (a72.log) replays them in app-72 (current source) on vibe2, list pr-00. If app-72 differs: mend `dim_label_yields`' end_past_plate or take 426c0b09ad out before 05:00, and tell the lead.

**2b. agent/skasm-midwake** (worktree skasm-par, not committed until played): a line's or arc's end the pointer lights in passing before a Line's first click wakes (live2 ev1215-sketch-line2-midpoint-wake: the way to line 1 passes line 2's START, 8 px right of the pointer; it was never the line within 3 px). Scene tests green. Unit skasm-p4 (p4.log) plays the 2,051 Line takes against the last results (all4.res): commit and land when WORSE is 0 (sketch-trim-drag s8 differed in the last run too: check it on main first). Two earlier versions (the line's ends wake at its middle) are refuted by ev1215-probe-wake-stop-vs-walk-*.
- skasm-pq (pq-00 to -02) and skasm-pq3 (pq-03): the suspects in app-71 on vibe2, behind a load under 24. skasm-v18 too. spark: skasm-sn, skasm-b18.
- qa's tickets of 19:40 (39defbc3a3) that are mine: TAKE-ASM-BOX-CTRL, TAKE-SKETCH-CONSTRAINTS (sp154r-handle-drag s38: b095b83b9a doesn't do what it was for), TAKE-SKETCH-ELLIPSE, TAKE-SKETCH-SESSIONS.
- By the player only, the app decides (pq): ac476-arc-end-origin s18 (the app's rule is in sketch_mode.rs near "centre point arc's end"), ev1213-sketch-selected-line-hover-its-end-and-other-line s17 and ev1214-probe-dim-cutoff-showcons s24 (a VERTICAL with the last line's end, given or not by timing), sn187-intersection s23 (app-71 differs: one constraint more).
- **First after the compaction:** 1) `tail -n 4` of a72.log and p4.log; 2) if a72's replays haven't started by 22:00 (vibe2's load was 43 at 20:05, they wait for less than 24), run pr-00's 11 takes on spark (app built there from skasm-par, ordinary ticket); 3) **the sha list to the lead by 22:30** (section 1 plus section 2, with the verdict on 426c0b09ad, or "open"); 4) the two results of live2, below.
- **live2's two results come in the relay file** /root/lead-scratch/relay/live2-c153-0750.md (read its end with tail, 40 lines at most); my open requests there are listed under "waits for live2".
- Worktree skasm-par: don't edit it while p4 or a72 builds. The change of 2b is only in its working tree (crates/scene/src/sketch_mode.rs, +45 lines): commit it before any checkout.
- vibe2 cleanup after use: ~/tmp/skasm/all4-old, play3, play4, app-71, app-72.
- Scripts: span.py TAKE A B KIND, steps.py TAKE A B, wake.py TAKE... (run in skasm-par).

**3. The 3,002 takes, played: 2,762 match, 240 differ** (list by cause with every take: /root/skasm-scratch/takes-by-cause.txt; again with `final.py RES OUTDIR 60` on vibe2 in ~/agents/skasm-par/src). 96 of the 240 are set apart (~): 34 where live's recording reads a step late, 20 with an open ticket, 14 waiting for live2, 13 ties, 12 trims that did nothing in live (DECISIONS 4a21e974ae), 3 not ours. The rest, biggest first:
- 18 sk28-* at ctrl+z: mended in the player, 13 of the Line ones match now.
- 17 geometry under 0.5 px: not visible, leave.
- 10 ev1215-line2-midpoint-wake s27: see 2b.
- 10 tool (live none): 6 are the point on a circle's centre (mended); keysel t1, t2 s177 still to look at.
- 5 Line entities.length (cc184-parallel-line-ellipse s28, hm1224-ses-slotplate s180), 5 Line constraints.length, 5 Sketch fillet Enter (sktools-fillet s240, skfillet-boxclick s308), 4 cd458 / cd463: a fillet's arc end dragged and HELD doesn't move on release (the app matched them until 12-24 06:00: regression or player), 4 pastes (player, mended), 4 rim590-touch (live shows the circle after its first click), 3 ac476 s18 (arc end on the Origin), 3 sketch-dimension-escape s9, 4 constraint tools with picks made first (cc192-symmetric-arcs s58, cn163-sym-lines s54, sp154c, sp202: the tool stays on in ours).
- The app's word on 83 of them: unit skasm-pq (pq.log; results vibe2 ~/tmp/skasm/pq-00.log, -01, -02; app-71). It waits for a load under 24 on vibe2.
- Tools (/root/tmp/skasm): sd.py TAKE STEP [BACK], grp.py TAKE A B (what each click changed, live and ours), cause.py, t12b.py (recordings that disagree).
- Listed, not fitted: ptcircref2 s185, ptcircref s127, ptcircstep s138 (one exact tie at 280 degrees); sktools2-point s153; sk36-trim-dimensioned-line s16 (a passed midpoint woken or not: live's older recording and its sibling takes wake it); te150e-r1b s32 (live's Trim did nothing); hm1223-polydim s46 (live takes the construction circle with the side nearer); ev1213-sketch-chain-slanted-then-perpendicular-exact s11.

**4. Replays going on (logs in /root/tmp/skasm):**
- **skasm-v18** (v18.log; vibe2, app-71 = main with batch 2 and the mate fix): p17v-aa is running, then -ab to -ah, p18v-aa, -ab. I put 26 takes of today that were never replayed (sessions hm1224-ses-*, triaddrag, emptydrag2) and 49 older differences that were in no list at the front of -ab and after. Results vibe2 ~/tmp/skasm/<list>.log. asm-spline-revolute-pin-to-fillet-arc-ok still has to be replayed.
- p17v-aa is read: what differs there is fixed by the undo and box commits above, or listed (asm42-gear-typed s62, hm1222-userflow5 s178, polydim s46).
- **skasm-b18** (b14.log): p14x-aa is read (nothing new but the listed ones); the other p14 lists and p16 follow on spark, app-70. The pointlinger3 to 6 takes had no scenario file there: run them again, or play them. fixplane is past s45 now; s48 is only the tooltip's longer text coming early.
- **skasm-sn** (sn.log): SNAP-PRIORITY-CROWDED (P1), waiting for the slot. The player can take snapprio's chunks too.

**Waiting for live2:** ARC-END-RADIAL (does live snap along an arc's radius at all), hm1224-dimreach (hover's edge at 7.5 to 10), CROSS-DRAWN-WAY, PERP-PLUMB-NO-ORIGIN (then redo 7b09cbedd2), hm1224-dimfil (feel-bracket s230), third takes of patseed-d, -d3, chainarc, rare-drag, us201-tangent-circle, tr171-default-jsdrag-again, feel-flange, ibjoin-3 s163: fit nothing to those before. DIM-DRAG-KINDS is settled, radius and diameter alike: D = 3, 4 the value; 4.5 to 6 the curve lights and moves; 7 the curve lights, the value moves. Play hm1224-dimown4, -dimown-radius, -dimown-diameter once they are on main: 4 against 4.5 is our plate's edge, not checked. ses-slotplate2, hooksnap, splhandle, cp465, snapprio s1914 need no third take.

**Tickets to add or close once replayed:** POINT-TOOL-LINGER, LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433 (its takes are in v18). Landed shas to qa / psui through the relay. **Clean up:** skasm-open's copies on ymini, vibe2 and spark (landed, local worktree removed), branches agent/skasm-l1, -l2, -l3, -rim, -mate; app-69, app-70, app-base on spark after sn2 and p16; vibe2 ~/tmp/skasm after v18.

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
