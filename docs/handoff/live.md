# live handoff (2026-12-09 11:17 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json) and docs/parity
depth JSONs. Running notes: /root/onshape-research/live/HANDOFF-live.md (last STATE line). Earlier handoff: docs/handoff/archive/live.md.
Agent ids only from /root/lead-scratch/roster.md. Reports to the lead are at most 5 lines, sent on a land, a failure or a decision.

## Queued to land (worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126)
- Batches 537-552 with their docs, b651f3cc63 (548/549 notes corrected: midpoint clicks pick points), 12919ffa31 (B550),
  323285d16c (B552), ffa5dba0ee (B553 + B553b, docs/parity/sketch-dim-extend-dragtrim-depth-live-1209.json), a10c3a1fc1
  (B554: sh455-line / sh455-origin-vertical retaken without probe steps, skasm 10:33; skasm told). The lead reports lands; a
  failed land is the next task (fix forward). Never poll land.sh --status.

## Findings to keep (B553/B553b)
- Drag-trim works with a SLOW held drag (60 moves, 80 ms) at fit zoom too: every piece crossed is trimmed while held, one
  undo per piece. B550's fast drag did nothing. Extend = two clicks (end, then target); one click or a drag does nothing.
- sel.js does not list dimensions or glyphs; read them by pixel diff (~/tmp/live/pdiff.py a.png b.png prints changed px + bbox).
- On block, (35,25) is NOT empty: it is the top face JJC under the sketch.

## In flight
- B555 (7 takes, l24/b555/gen.py; units live2-b555-l2/l4, markers "B555 L2 DONE" / "B555 L4 DONE"; lane 2 waits for the
  Helix probe marker "B555 HX DONE"): Up to face Offset distance with 3 mm typed, offset field hover/focus, Merge scope chip x
  then a Part 1 click, Merge scope field click then Part 1 (overlap); sketch box select window around line+dim+glyph, around the
  dim text only, crossing box (block). Read with b539/sum.py (dialogs) and b544/sum.py (sketch), pixel diffs for dims.

## REQUESTS
- Answered 12-09: skasm 10:33 (B554), bool 11:01 Shell 2732 (live/bool/shell-2732-1209: OK 3757.4686 mm³, 13 faces, both
  cylinder walls one face; built over REST because /featurescript answered 429; bool told).
- REST from a page: /root/live2-scratch/aud/rest-c.sh <script.js> (lane 2's Chrome, CDP 9342; never while a lane-2 batch
  runs). It prints only 2 lines: for full output run node nrunpg.mjs with KS=<body> into a file (see aud/sh2732b.js).

## Helix (B501)
- curvedef still 429: 06:19, 06:46, 07:55, 08:51, 10:26 UTC; /featurescript also 429 at 11:0x. Re-probe 11:15 (B555 HX). Probe: append hx496-revs-5 to a lane list, read the curvedef js
  status in rt/out/hx496-revs-5.json. Once not 429, rerun hx496-* (lists l24/b501/l2, l4).

## Next batches (lead's order: sketch interaction, Boolean/Extrude dialogs, hover/select in combined states)
- Audit older takes that click an edge at its midpoint before any dialog (they select a point, sel type 9).
- Up to next with a body fully above (needs a start with a gap; overlap's Part 2 covers only part of Part 1's top).
- Trim hover timing at a zoom where glyphs are small; Escape with a dimension selected (B553 saw no change).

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
