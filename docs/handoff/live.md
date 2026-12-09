# live handoff (2026-12-09 09:26 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json) and docs/parity
depth JSONs. Running notes: /root/onshape-research/live/HANDOFF-live.md (last STATE line). Earlier handoff: docs/handoff/archive/live.md.
Agent ids only from /root/lead-scratch/roster.md. Reports to the lead are at most 5 lines, sent on a land, a failure or a decision.

## Queued to land (worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126)
- Batches 537-549 and 551 with their docs (docs/parity/*-depth-live-1209.json), the batch 544 pick-order note fix, and
  b651f3cc63: batches 548/549 notes corrected (their "preselected edges" were midpoint clicks = points; see rules). The lead
  reports lands; a failed land is the next task (fix forward). Never poll land.sh --status.

## In flight
- B550 (12 takes, l24/b550: sketch Trim / Extend (Trim menu) / Split (Trim menu) on lines A (5,10)-(25,10) and B (18,5)-(18,20)),
  chained after B551 in units live2-b551-l2/l4; markers "B550 L2 DONE" / "B550 L4 DONE" in l24/rt/run.log. Read with
  `python3 l24/b544/sum.py 'rt/out/sk550-*.json'`, then notes, apply, convert, doc, commit, land.

## Helix (B501)
- curvedef still answers 429: 06:19, 06:46, 07:55, 08:51 UTC. Probe: put hx496-revs-5 in a lane list, run it, read the curvedef js
  status in rt/out/hx496-revs-5.json. Once it is not 429, rerun hx496-* (lists l24/b501/l2, l4).

## Next batches (lead's order: sketch interaction, Boolean/Extrude dialogs, hover/select in combined states)
- B552: Boolean/Extrude: Up to face/next with hover, Offset in Boolean, Remove through-all with Merge scope edits.
- B553: hover/select in combined states for sketch dimensions (dimension text hover while selected, glyph + entity selected).
- Audit older takes that click an edge at its midpoint ({"edge": [20,0,10]} etc.) before any dialog: they select a point.

## Pipeline (scratch /root/live2-scratch/l24)
1. Write bNNN/gen.py. Sketch batches reuse the b537 helpers (`exec(open(b537/gen.py).read().split('names=[]')[0])`); dialog batches
   use b114/head.py like b539/b545/b548. It writes rt/sc/<name>.json and the lane lists bNNN/l2, l4.
2. Chain scripts: lane.sh plus an echoed marker. Start them with `systemd-run --unit=live2-bNNN-lN -E HOME=/root -E PATH=$PATH
   bash /root/live2-scratch/l24/bNNN/chainN.sh`, using ABSOLUTE paths (a relative path fails at once).
3. lane.sh reads its list when it starts (`for f in $(cat list)`), so appending to a running list does nothing. It reads each sc file
   when the take starts, so fixing a later take's sc file in time works.
4. Readers: b544/sum.py (sketch, dimension values), b539/sum.py (dialog fields, sel), b537/sum.py. A shot's `state.focus` shows
   whether a dimension input is open and what it holds.
5. Write notes.json, then `python3 l24/b212/apply.py l24/bNNN/notes.json` from /root/live2-scratch, then
   `sed -i 's/\.\. Live:/. Live:/'` on the sc files, then `python3 /root/live2-scratch/l24/b62/conv49.py <names>` from the worktree.
6. For the doc: seed {"_seed":""}, run ~/tmp/live/depthdoc.py <doc> "<src>" notes.json, then pop _seed. git add the doc plus
   tests/ui-parity/<n>* and live/<n>*, commit as yekta, then
   `NOSHAPE_LAND_QUEUE_HOST=vibe2 LAND_BIG_DELETE=1 timeout 600 bash tools/tiers/land.sh`.

## Live rules learned
- Extrude: click tab Solid first (the Thin body type sticks account-wide). `r` draws the last rectangle type.
- Ctrl+click = right-click (context menu). A failure within 1-2 s = 401: `bash /root/live2-scratch/bin/relogin2.sh <lane>`.
- Sketch on block: place dimensions at least 5 mm from the face's projected edges (a click near an edge picks the edge).
- Constraint pick order does not decide which entity moves (batch 546); after a constraint, recompute drag points from skall.
- Trim is `m`; Use is `u`; Offset is `o`.
- An edge clicked at its midpoint selects the midpoint (a point, sel.js type 9), not the edge; Fillet/Chamfer drop points but take
  edges. Pick edges away from their midpoints (e.g. [10,0,10]) unless a dialog field filters to edges (batch 551).
- With the Line tool, a click on a constraint glyph (e.g. Horizontal under a line's middle) picks the glyph and draws nothing
  (B547's crossing line). Start lines away from other lines' midpoints.
