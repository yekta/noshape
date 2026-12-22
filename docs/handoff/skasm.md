# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 14:18 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 14:18 UTC (newest)
- Print less per command: cap every listing with head; no code ranges over 60 lines, see.py 2 steps at most. Context cap 200k.
- ON MAIN: everything to 9959dc2f (cc6cfe3f30: the empty click after a spline handle's drag; a line ending over an arc's missing span is tangent to it).
- IN THE LAND QUEUE since 13:44: f78f37bb, 3 commits, all tests green (UI 483 + 873): a line only held to first order is under-defined; a linear
  pattern's labels and squares hang from its direction line's start (both psui's USER-FLOW-4 looks; psui told in the relay, 13:17); CHAIN-DRAG (an upright
  dragged beside its tangent arc keeps the arc's radius and far end; `lives_tangent_arc_drag`, solver.rs; live2's 14 cases match).
- LANDS BY ITSELF: 55f9170e (worktree skasm-mac, branch agent/skasm-wakejump, 1 commit over f78f37bb): a spline's handle dragged with a selection, or its arm
  dragged (crates/sketch/src/spline_drag.rs). Sketch, scene, clippy green; UI halves running (~/tmp/skasm/spl2-1.log, spl2-2.log). Unit skasm-land2
  (log ~/tmp/skasm/landwhen2.log) runs land.sh when both are green and f78f37bb is on main, 2 h at most. DON'T commit in or edit skasm-mac before it says
  QUEUED: it stops when HEAD moved. The UI green of the first version (72f16244) doesn't count: the start of the drag changed.
  - Rule (live2's splarmpath.json `rule`): one solve a pointer move, from the last move's result, from the 3rd move on and 2 px off; the dragged and selected
    points move by the drag; the other points, the end derivative's length and angle give way by the least change, a full turn = the ends' distance at the
    press. 9 takes to 1e-4 mm, ev1214 s101 to 7e-5. LISTED: arm drags with the start tip selected are 0.03-0.10 mm off (armdrag2 e3, f3, e5, f5).
  - Open: whether the start is two moves or a time (live2's hm1222-splarm4). If a time, change `starts_drag` (sketch_mode.rs).
- HELD, branch agent/skasm-parallel-steep (3d2b17640a): PARALLEL to a woken line reaches 7.5 px from half a pixel right of and below the pointer, not 8 px
  each way (`parallel_in_reach`). It fits every live line, but the snap matrix row wake/sketch-line/parallel (a steep line) then fails and no take has a
  steep line. PARALLEL-STEEP's first clicks couldn't answer it (line 2's start snapped onto line 1); live2 repeats them as hm1222-steep2, with WAKE-JUMP's
  lines once by real one-move jumps (its takes were WALKED, not jumped: b96fee35d8's "one jump" rests on that). Then: set the shift, cherry-pick, run
  sketch, scene and UI.
- REPLAYS queued on spark since 12:04, none started at 14:18 (the lead put other tickets first; they get their places back): units skasm-tk0..5, logs
  ~/tmp/skasm/tk<n>.log end "tk<n>.txt DONE", output spark ~/tmp/skasm/tk/run-<take>.log. The app (~/agents/skasm-uf3/target) is being rebuilt from 55f9170e
  (~/tmp/skasm/sb.log "Finished"). tk0: hooksnap t1 (s629, s649) and 11 takes, splhandle t1 (s126) and ev1214-session-sketch-2 (s101) among them; tk1, tk2: 97 takes
  of open sketch tickets; tk3: hooksnap t2, snapprio k2, k4, k5, k6; tk4, tk5: 165 more takes of old skasm tickets. Many of these are fixed long ago
  (EXPLODE-TRIAD-DRAG, SKETCH-TEXT-STYLE-MEMORY, TAKES-CENTER-ARC): THEN one docs commit closes what matches (also SKETCH-SPLINE-INSERT-POINT-CONSTRAINTS,
  SPLINE-ARM-DRAG-RESHAPE l. 237), and the biggest cause left is next. Replay hm1222-sd385-glyph-parallel t1 / t2 too when on main.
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
- CAUSES LEFT PER TAKE: sktools2-split t1 / t2 s152: ARC-MID-SPLIT. hooksnap s629, s649, splhandle s126, ev1214-session-sketch-2 s101: coded, to confirm by the
  replays. hooksnap t1 s529, k3 s466, k3d s104, extend2 s130: live varies, leave them.
- NEXT (lead): the biggest cause from the replays; the sketch takes of qa's 1,160-take sample as qa posts them (after each part); then the open sketch rows in
  TICKETS.md, P0 and P1 first.
- Asked of live2, open: hm1222-steep2, splarm4, hm1222-wakejump6 (which near earlier line stops WAKE-JUMP), PTCIRCLE-LEVEL, DRAGCLICK (a)-(e), (g), MIDSPAN,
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
- Replays: spark, `spark-pool-b.sh` with a take list like `pool-b.txt` in its ~/tmp/skasm; build with sb.sh from worktree skasm-uf3.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
