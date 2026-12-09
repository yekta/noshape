# live handoff (2026-12-09 10:43 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json) and docs/parity
depth JSONs. Running notes: /root/onshape-research/live/HANDOFF-live.md (last STATE line). Earlier handoff: docs/handoff/archive/live.md.
Agent ids only from /root/lead-scratch/roster.md. Reports to the lead are at most 5 lines, sent on a land, a failure or a decision.

## Queued to land (worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126)
- Batches 537-552 with their docs (docs/parity/*-depth-live-1209.json), the batch 544 pick-order fix and b651f3cc63 (batches
  548/549 notes: their "preselected edges" were midpoint clicks = points). Last: 12919ffa31 (B550 + wide retake),
  323285d16c (B552). The lead reports lands; a failed land is the next task (fix forward). Never poll land.sh --status.

## In flight
- B553 (12 takes, l24/b553: sketch dimension hover/select in combined states; Extend via x: click at the end, hover sweep, drag,
  circle beyond B), units live2-b553-l2/l4, markers "B553 L2 DONE" / "B553 L4 DONE".
- B553b (4 takes, l24/b553b, lead add 10:3x), chained after B553 in units live2-b553b-l2/l4, markers "B553B L2/L4 DONE":
  slow held drag-trims (60 moves, 80 ms) zoomed 4 wheel notches (dy -120) and at fit, Control+z twice after; a two-click Extend.
  A background wait was armed for "B553B L2 DONE" + "B553B L4 DONE"; if lost, check run.log for the markers.
- When done: read sketch takes with `python3 l24/b544/sum.py 'rt/out/sk553-*.json'`; tool state in b552/js/tools.js output
  (filter classes other than is-activatable/is-button). Notes for both into one doc, commit, land, report.
- behaviours.md:54574 (earlier live): drag-trim trims each piece its trail crosses while held, one undo per piece; Extend
  needs two clicks (click 1 picks the end, click 2 places it); one click, an end click or a drag extends nothing. B550/B552
  single-click Extend "extends nothing" is therefore expected; B553's single-click Extend takes will be too.

## REQUESTS
- skasm 12-09 10:33 (REQUESTS.md:9613): retake sh455-line and sh455-origin-vertical as written, no steps cut between shots,
  and record undo/redo state at each shot (their recorded undo.redo turns true at a shot with no step before it). Next after B553b.

## Helix (B501)
- curvedef still 429: 06:19, 06:46, 07:55, 08:51, 10:26 UTC. Probe: append hx496-revs-5 to a lane list, read the curvedef js
  status in rt/out/hx496-revs-5.json. Once not 429, rerun hx496-* (lists l24/b501/l2, l4).

## Next batches (lead's order: sketch interaction, Boolean/Extrude dialogs, hover/select in combined states)
- Audit older takes that click an edge at its midpoint before any dialog (they select a point, sel type 9).
- More Boolean/Extrude: Up to face offset value and sign, Up to next with a body above, Remove scope chip removal by its X.
- Sketch: box select over dimensions/glyphs; Trim hover timing at a zoom where glyphs are small.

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
- Constraint glyphs are ~18 px at fit zoom on block (~5.6 px/mm): a click/hover within ~5 px of one picks the glyph (B547's line,
  B550's trims). Keep clicks clear of line midpoints (glyph ~3.4 mm off the midpoint), or zoom in (wheel dy -120).
