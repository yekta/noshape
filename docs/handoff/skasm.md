# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-24 16:44 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).


## Now (12-24 17:15 UTC; this part wins over everything below)

**The lead's order (16:46):** batch 3 and the replays run by themselves, read their results as they come; beside them the open sketch and mate differences by priority, those that change what a click or a drag does first. live2 is on DIM-DRAG-KINDS. **Sha list for the 05:00 release to the lead by 22:30.** At most 40 lines per command, end the turn at 180k; waits go in the background, never a sleep loop in the foreground.

**1. Sha list, all on main:** a70c9cf680, b2f04cb83c, 3bbc1d5e79 (Undo and Redo while a part is dragged, a drag with a mate dialog open, the box replay; landed about 17:40), 442b36cb1d (a plane's row joins the picks), 5ff56264b4 (plumb 8 px left to 6 right), ff3253cc5a (tangent backwards), e893d264a5 (the rim drag), 8d62248891 (level line across an upright one), e3d8669e58 (named model edge), 22709095e0 (a mate's quarter turn), b095b83b9a (spline handle's tip), 426c0b09ad (a value gives way to a line's end). Add the ones below once landed.

**2. Written, not landed: agent/skasm-all** (worktree skasm-par), five commits, one fix each; land in this order once tp.log is green, for the 05:00 release if on main by 22:00 (lead):
- fc75b1f40a the take player (tools/ui-parity/play.py, its line is in tests/ui-parity/README.md, for psui and qa); 35a3eafd0b run.py: constraints that name no entities compare.
- 27c4f12acd a level line drawn toward a woken upright one drawn downward is Perpendicular (hm1224-ses-slotplate s58).
- dfcce230f2 the Point tool lets its earlier points go once the pointer is on no snap (hm1220-ptcircz s54). Played: the 65 takes that place three points or more, with and without it: only ptcircz t1 and t2 change, both match now.
- 4adad002fb a curve 6.5 px (live's D = 7) from a pointer on a dimension's value lights, the drag still takes the value (hm1224-dimown-radius, two takes). Touches app-core too: run noshape-app-core's tests as well. The hover's edge past D = 7 is asked of live2 (REQUESTS).
- **Tests NOT RUN yet.** Unit skasm-tp (tp.log, "END n") waits for vibe2's build slot: noshape-sketch, noshape-scene, noshape-part-studio-ui, on the synced source with all five commits. The GPU part of the value test may skip there.

**3. The take player's run over all 3002 takes** (vibe2, no slot, five processes at nice 19):
- Unit skasm-all: first pass, results vibe2 ~/tmp/skasm/all1 (about 700 done at 17:44, 60 a minute), all.log "END". It has the OLD player and both rules on.
- Unit skasm-after: when tp.log and all.log have ended, it copies the new player and plays again every take that didn't match (all2), compares, brings all1.res and all2.res to /root/tmp/skasm; after.log "END". The new player knows the older takes' wide side panel (canvas at 627 px) and skips takes without a camera; most of the "COINCIDENT / HORIZONTAL at step 5" ones are that.
- Then `python3 /root/tmp/skasm/news.py | head -30` (reads all1.res: point it at all2.res) lists what differs beside the app's last result; `sd.py TAKE STEP` (run in skasm-par) shows live and ours side by side. A difference counts only once the app shows it too. The first 122: 99 match.
- **First suspect:** ac476-arc-end-origin-1 and -3 s18: a centre point arc's end clicked on the Origin off its circle becomes COINCIDENT, live HORIZONTAL (closed 12-13 by ce23bb2ded, its T1 still passes): replay in the app. Then ev1214-sketch-trim-hovered-left-part-11-click s31, hm1219-patseed-d1 s61, sk28-fillet-value-box s30, el466-major-end-4 s29.
- Known gaps of the player: a part's faces and edges, a dialog's ok, dimension values. pb.log / skasm-pb (the spark build) is no longer needed.
- Listed, not fitted: ptcircref2 s185, ptcircref s127, ptcircstep s138 (one exact tie at 280 degrees); sktools2-point s153; sk36-trim-dimensioned-line s16 (a passed midpoint woken or not: live's older recording and its sibling takes wake it); te150e-r1b s32 (live's Trim did nothing); hm1223-polydim s46 (live takes the construction circle with the side nearer); ev1213-sketch-chain-slanted-then-perpendicular-exact s11.

**4. Replays going on (logs in /root/tmp/skasm):**
- **skasm-v18** (v18.log; vibe2, app-71 = main with batch 2 and the mate fix): p17v-aa is running, then -ab to -ah, p18v-aa, -ab. I put 26 takes of today that were never replayed (sessions hm1224-ses-*, triaddrag, emptydrag2) and 49 older differences that were in no list at the front of -ab and after. Results vibe2 ~/tmp/skasm/<list>.log. asm-spline-revolute-pin-to-fillet-arc-ok still has to be replayed.
- p17v-aa is read: what differs there is fixed by the undo and box commits above, or listed (asm42-gear-typed s62, hm1222-userflow5 s178, polydim s46).
- **skasm-b18** (b14.log): p14x-aa is read (nothing new but the listed ones); the other p14 lists and p16 follow on spark, app-70. The pointlinger3 to 6 takes had no scenario file there: run them again, or play them. fixplane is past s45 now; s48 is only the tooltip's longer text coming early.
- **skasm-sn** (sn.log): SNAP-PRIORITY-CROWDED (P1), waiting for the slot. The player can take snapprio's chunks too.

**5. After that:** what the 3002 played takes show, the most noticeable first; then p14 and p17/p18. hm1223-feel-bracket s230 pressed the value's leader, not the value: waits for live2's hm1224-dimfil. Not fitted, small: pg164-ell-drag-rim s27, ea167-drag-rim s30, onto-circle-rim s23, sketch-hover-over-d s77. Not ours or settled: dxf485-insert-fix s15, hole17 s13, ev1214-hole-tab-walk s50 (psui's), hm1218-arcs s288, undermid s418 (own look), arcscorner s204, sk31-time-drags s78, tanh s333, sk28-offset-loop-drag s22, hooksnap--t1 s529 (live's takes vary).

**Waiting for live2 (REQUESTS.md 11976 on):** DIM-DRAG-KINDS' second takes (3 and 4.5 px, diameters) and the hover's edge, CROSS-DRAWN-WAY, PERP-PLUMB-NO-ORIGIN (then 7b09cbedd2 on agent/skasm-perplevel).

**Tickets to add or close once replayed:** POINT-TOOL-LINGER, LINES-APART-ORDER, FIX-WITH-PLANE, DIM-EXTENSION-LINE-DRAG, ASM-MATE-DRAG-433 (its takes are in v18). Landed shas to qa / psui through the relay. **Clean up:** skasm-open's copies on ymini, vibe2 and spark (landed, local worktree removed), branches agent/skasm-l1, -l2, -l3, -rim, -mate; app-69, app-70, app-base on spark after sn2 and p16; vibe2 ~/tmp/skasm after v18.
Don't switch a worktree's branch while rb.sh still copies it. A replay's scenario AND its live/ file must be on the host first. Scripts (/root/tmp/skasm): last.py SINCE (each take's last result that differs), lv.py TAKE FROM TO, dd.py (instances and undo per step), level.py (level lines beside upright ones in live), pcmp.py, two.py, dj.py.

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
