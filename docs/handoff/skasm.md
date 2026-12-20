# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-19 22:54 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 03:40 UTC (newest)
- QUEUED 048f3928 (skasm-chain, 2 commits). (1) CORNER-TURNED: inference.rs square_near's `horizontal` branch, chained
  from the end lb of a held vertical line, PERP iff lb.y > 0 && la.y > lb.y (pd); the lead's start-reach cancel:
  lines_left returns (came_from, veered_from), InferenceContext::veered_from (lines the pointer was on as Line started,
  first move > 24 deg off them) sets the start reach to 0 unless the start is on the line. (2) sktools3 arect s91: the
  Aligned rectangle's second click infers as SketchTool::Other (like the polygon's), and the base edge takes its
  HorizontalLine / VerticalLine (firstSegmentSnap0); crect s83: the centre rectangle's construction centre stays its
  own point, COINCIDENT with a sketch point it is on. Scene 554, sketch 244 + 64, clippy clean.
- rp129 (vibex9 ~/tmp/skasm/rp129, app of commit 1, 03:02): cornerturn pd/pu/nd/nu t1+t2 8/8, chaincorner a, c, d,
  f1-f4 match, narrow p34 and w63 match, preach s6-s12 and s10-hov 7/7 match. STILL OPEN: p26far-p26h, d26h, d30h and
  narrow-p26 give PERP at s25 (live VERTICAL), though the app's first move after `l` heads 25.8 deg off line 1
  ((1228,519) -> (1197,534)) and T1 rows pass. d30h is 30 px off (past the 24.1 start reach, 32 px off the midpoint),
  so the PERP comes from somewhere else: trace it (a temporary eprintln in square_near, run d30h alone).
  te150-trim-middle s31: an extra HORIZONTAL on line 3's end (line 2's end woken by `l`, 57 px in that iso view, under
  START_WOKE_KEEP_PX 67): from 401e96b4, not this stack; live sleeps it.
- NEXT, in order: the p26 trace above; replay arect, crect (app of commit 2); cparc s109 (decision needed: our sk575
  rule wakes a centre the pointer passes over between two moves; cparc's one 145 px jump across arc 1's centre wakes
  it in ours (centre 2 VERTICAL with it), live doesn't; sk575's two-move path did wake. Needs a capture: one jump vs a
  path over a centre); use s70 (Use: a click on a model edge's midpoint projects a point; part-studio-ui sketch.rs);
  intersect s47; then sktools4 (psui replayed them on green 02:20: dimang, dimcirc, dimpc, fix match; equal, parallel,
  perpendicular, tangent s232 and symmetric s270 selection.count live 0 / ours 1-2 after a refused pair; concentric
  s87 constraints 5/6; midpoint s160 and normal s140 geometry; coincident s220 dialog titleState); then hooksnap s327,
  extend s151 / extend2 s144, snapk2 s297, splhandle s103 / s148, dimdraw t2 s25, wake s155, sktools2 s27, unwake s46,
  k1 s556, k3d s104.
- psui (sktools4 on green e10b033831; outputs vibex9 ~/tmp/psui/sk4-<case>, copies /root/psui-scratch/sk4/): psui owns
  the refused-pick rows (coincident, parallel, perpendicular, equal, tangent, symmetric). Mine: concentric s87 (the line
  (0,-60)-(20,-60) gets an extra VERTICAL, 6 vs 5); midpoint s160 (after (22,-30), (10,-22): geometry[1] ends x 20.377
  live / 30.0148 ours); normal s140 (picks (5,2.5), (25,6): live line (0,0)-(10.79,0), circle centre x 21.81). Check
  list order first for midpoint and normal.
- Known old diffs (not regressions): trimdrag s149, fillet s203, sk553 s35, short-hover s18, wake/wake2/wake3 PARALLEL
  s155/s135, unwake2-chain2 s51, chain3 s55, ctrl s63; transform3 s78 focus.kind (psui's).
- rp128 outputs kept in vibex9 ~/agents/skasm-keep/rp128; scenarios (with starts.json, cornerturn and p26far takes) in
  ~/agents/skasm-keep/rp127sc; rp129.sh is rp128.sh with a new take list.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: scripts in local ~/tmp/skasm/rpNNN.sh, scp to vibex9 ~/tmp/skasm, run detached: `ssh -f vibex9 'cd ~/agents/skasm-mac/src
  && setsid nohup bash -c "bash ~/tmp/skasm/rpNNN.sh" > ~/tmp/skasm/rpNNN.log 2>&1 < /dev/null &'`; wait with pgrep -f "skasm/rpNN[N]".
  Crate tests: `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat script)"`.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
