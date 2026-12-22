# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 15:31 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 15:31 UTC (newest)
- Print less per command: cap every listing with head; no code ranges over 60 lines; never print a spline's `curve` or whole states. Context cap 200k.
- ON MAIN: everything to f78f37bb (8482f3e686). It holds USER-FLOW-4's blue uprights too (8d49486092): psui told, not replayed.
- IN THE LAND QUEUE: a41761b2 (a spline's handle dragged with a selection, or its arm dragged; "start = two moves" is in it). If it fails, that comes first.
- WAKE-JUMP, NEXT TO LAND: worktree skasm-mac, branch agent/skasm-walkjump2, clean, 4 commits over a41761b2:
  - dbaafacc27: the spline tests take whole pixels, rounded down (the app did already).
  - 2b658951d8: the WALK rule (`walked_off_line`; a walk to line 2's start wakes line 1, a jump never does) and the PARALLEL reach (`parallel_in_reach`).
    snap_matrix_tests.rs `wake/sketch-line/parallel` is now 6 / 7.5 px to the right, live2's measure (steep2, steep3: 6.8 snaps, 7.0 doesn't).
  - 3f60c561ea: a handle picked at its tip stays the tip while its arm is dragged (sketch-2 s101); a construction line's end lights no Construction
    button, a text box's corner does (sketch-heavy s53).
  - 4e312f7c5b: a drawing tool started with Construction lit by what is picked draws construction (sketch-2 s115).
  - Tests: scene 605 passed. UI on 4e312f7c5b: ymini half 878 passed; the ymini2 half was still running (~/tmp/skasm/wn-1.log). On dbaafacc27 + the walk
    rule both halves passed but for that matrix row, since fixed.
  - LAND IT when a41761b2 is on main, wn-1.log is green and tk1 + tk2 show no take newly failing from waking or parallels (hm1218-parx s161 is psui's old
    ticket, not new). land.sh from skasm-mac, in the background. The lead wants it on main by about 01:00 for the 05:00 cut: send the lead AND qa the sha.
  - Open: hm1222-steep4 (what on the walk wakes line 1).
- CURRENT sketch_mode.rs CHANGE, not finished: branch agent/skasm-polyoffset-wip, 932ee1838f, one commit over 4e312f7c5b (cherry-pick it onto
  agent/skasm-walkjump2; a separate commit, never land it as WIP). A click in space places no offset of a polygon's circle (it's unpicked) or side (it stays
  picked); Enter makes it (live2 ev1214-probe-offset-pick-hexagon, -probe-sketch-offset-how s46 / s79, ev1215-probe-offset-click-space-c, sketch-2 s129).
  605 pass, its own new test fails in its SETUP: the polygon needs Enter (a third click or the count) before `d.patterns[0]` exists. The rule itself is untested.
- REPLAYS on spark, merged to three tickets (units skasm-tk1..3, logs ~/tmp/skasm/tk<n>.log, end "tk<n>.txt DONE", output spark ~/tmp/skasm/tk/run-<take>.log
  and <take>.json; the app is the walk rule's code, without 3f60c561ea and 4e312f7c5b). About 3.5 min a take, 3 at a time:
  - tk1 (running since 15:13): waking and parallel takes; unit skasm-cap ends it at 16:05 after about 45 (cap.log). tk2: 86 more, one recording a take.
    tk3: hooksnap t2, snapprio k2, k4-k6 and 82 takes of open sketch tickets.
  - Dropped for now: 85 more waking takes (~/tmp/skasm/w8.txt) and the 165 old skasm takes; queue them on the next app, built from skasm-mac's head.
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
- Asked of live2, open: hm1222-steep4, hm1222-wakejump6 (which near earlier line stops WAKE-JUMP), PTCIRCLE-LEVEL, DRAGCLICK (a)-(e), (g), MIDSPAN,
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
