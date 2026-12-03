# live handoff (2026-12-03 12:06 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json), docs/parity JSONs and
sections of /root/onshape-research/live/behaviours.md. History: /root/onshape-research/live/HANDOFF-live.md (not a git repo; append a line per
batch). Standing approval (user): run depth batches yourself, thinnest Part Studio/sketch/assembly area first, at most 12 takes each, restore the
account's remembered settings after each, agents' REQUESTS first, report each batch to the lead in at most 5 lines. Sheet metal is parked.

## RESUME HERE
1. Worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126. On main: up to 122 Thicken. QUEUED e8346d1d at
   10:46 (123 End cap, b151/land123.log). Committed on top: 124 Shell (bea8cc20), the cv50 remembered fix (458dd45d), the 12-03 REQUESTS
   takes (668dbb77: measure-matrix-live-ties.json, mrq-*, lfq-thin-one-*) and 125 Offset curve (681cc4d6). If the lead reports a failed
   land, fix forward and land again.
2. Land chain: unit live-land124 (/root/live2-scratch/l24/b153/land124.sh) waits for "depth batch 123: End cap" on origin/main, logs
   "E8346D1D ON MAIN", then runs land.sh (log b153/land124.log; "LAND124 rc=…" in l24/rt/run.log). It queues the whole stack (124..125).
   Keep the tree clean of tracked changes. Don't poll --status. When 123 and 124+ land: tell psui, skasm and qa (roster ids, status first).
3. Next: batch 126 = Gusset (lead 12:06: pick by qa's pass counts: Gusset 2/18 passing of 19 takes, the thinnest Part Studio tool; list in
   l24/b155/thin.txt). Gusset remembers type, position, Length, Thickness, Offset distance and Chamfer per account: account values were
   Triangle, Centered, 20 mm, 10 mm, 0 mm, Chamfer off (gu78); restore them after the batch and peek. Batch 78's generator:
   l24/b103/gen78.py (start frame-l). Scratch l24/b156, units b156m4/b156m2 (lanes 4 and 2 both signed in), peek last.

## Lanes (lane 4 signed in, its batch ran until 08:31; lanes 1 and 2 were signed in at the 06:0x matrix retakes; on a 401 or sign-out: /root/live2-scratch/bin/relogin2.sh <lane>)
- Runner: `bash /root/live2-scratch/l24/rt/lane.sh <lane> <list>` runs rt/sc/<n>.json into rt/out/<n>.json (Xvfb :12<lane>, CDP 934<lane>,
  tab file /root/live2-scratch/.tab<lane>, state .nstate-uip-<lane>.json), logging "<n> L<lane> rc=… Ns" to rt/run.log.
- Lane 4 is the batch lane; lanes 1 and 2 also work. All three have the measure-matrix start built (tests/ui-parity/starts.json).
- 08:0x: lane 4's page closed once mid-take (ip117-cone-v-equal, "Target page, context or browser has been closed"); the lane recovered by
  itself, a retake was clean. Check psum output for FAIL lines before writing up.

## Batch pipeline (copy the previous batch dir, l24/b155 is the latest)
head.py (helpers), genNNN.py + takesNNN.py (tk(n, about, steps)), l4m.txt (peek1, takes, [restore], peek2), run-m.sh (unit, marker "B1xx M2 DONE"),
psum.py (summary; FEAT = the feature name), texts.py (liveNNN.json, names.txt, startNNN.txt, noteNNN.txt), skip.txt,
`python3 /root/live2-scratch/l24/b62/conv49.py $(cat names.txt)`, `/root/live2-scratch/l24/rem/add.py write <prefix4>` (add the prefix to FEAT
and a rem branch first; backups add.py.bak1NN), parityNNN.py (docs/parity/<x>-depth-live-<date>.json), the behaviours.md section, commit, land
unit, report. Never commit configuration*, version*, o0.png, recent.json, scr-bt.txt (untracked in the worktree).

## Measure-matrix picks (from /root/live2-scratch/l24/mm/ent.py)
Faces: Part 2 cylinder (85, -23.660254, 10); Part 5 cone (152.5, -4.33, 10); Part 6 sphere (194.33, -7.5, 15); Part 7 torus (231.73, -13, 12);
Part 8 spline side (280, -12, 3); Part 9 elliptic side (336, -15.196, 5); Part 1 top (30, -15, 20). Edges: Part 1 line (28, -30, 20); Part 9
ellipse (336, -15.196, 10); Part 8 spline (280, -12, 15). Sketch 10 entities need wheel-zoomed picks (arc 20 notches, spline and regions 30).

## Remembered settings
Offset surface remembers Offset: restored to 3 mm unflipped by os119-restore and checked by os119-peek2. Edit curve, Isoparametric curve,
Isocline, Delete part, Thicken, Shell and Offset curve remember nothing. Frame remembers its profile
(Rectangular tube, ISO 20 x 20 x 2, unchanged by 121/123). End cap remembers Offset and Treatment type: restored to 0 mm / None by
ec123-restore, checked by ec123-peek2.

## Open REQUESTS
None open for live at 12:06 (12-03: skasm hole circles, Origin and Max dist ties; psui cv50 and cfg submenu DOM; core thin loft: all done).

## Rules kept
Never print the Onshape credentials. Commit as yekta; no AI attribution. Detached jobs as `systemd-run -q --unit <new> -E HOME=/root -E PATH=$PATH`,
a new unit name each time; only `systemctl stop` own units, never kill computed pids. No glob deletes in shared dirs. Never read PNGs. Handoff
edits land alone (this file from /root/live2-scratch/wt-ho, branch live-handoff-1203).
