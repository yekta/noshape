# live handoff (2026-12-09 13:28 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json) and docs/parity
depth JSONs. Running notes: /root/onshape-research/live/HANDOFF-live.md (last STATE line). Earlier handoff: docs/handoff/archive/live.md.
Agent ids only from /root/lead-scratch/roster.md. Reports to the lead are at most 5 lines, sent on a land, a failure or a decision.

## Queued to land (worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126)
- Batches 537-552, b651f3cc63 (548/549 notes), 12919ffa31 (B550), 323285d16c (B552), ffa5dba0ee (B553+B553b), a10c3a1fc1
  (B554 sh455 retake, skasm told), 652d4a5c (B555+B556, docs/parity/extrude-offset-scope-boxselect-depth-live-1209.json,
  lead told), 628cdf74f7 (B557, 10 midpoint retakes,
  docs/parity/midpoint-retake-depth-live-1209.json), fab38179 (B558, 15 takes,
  docs/parity/presel-midpoint-arc-depth-live-1209.json), c08860d7d0 (B559, Up to next across a gap, 5 takes,
  docs/parity/extrude-up-to-next-gap-depth-live-1209.json). The lead reports lands; a failed land is the next task. Never poll land.sh --status.

## Findings to keep
- Drag-trim needs a SLOW held drag (60 moves); Extend = two clicks. sel.js can't see dimensions/glyphs: use pixel diffs
  (~/tmp/live/pdiff.py a.png b.png). On block, (35,25) is the top face JJC, not empty.
- B555/B556: Up to face "Offset distance" opens an unlabelled number field at 25 mm, measured back toward the start
  (3 mm OK, 8/25 mm ERROR). {"field":"Offset distance"} clicks the checkbox label (unticks): reach the number by Tab after
  ticking. Runner {"field":X,"chip":0} clicks the chip itself (activates the field); the x is {"button":"x","field":X,"index":0}.
  The recorded state (out json steps[i].state.dialog.fields) has every field's value/checked/active: read that first.
- Sketch box select picks the line, never the dimension or glyph.

## B557 midpoint-click audit (queued 628cdf74f7)
- Audit l24/b557/audit.py (list /root/onshape-research/live/midpoint-audit-1209.txt). 10 takes retaken in place, originals in
  l24/b557/<name>.orig.json. Real misses fixed: feat19 x2, fl221 x2, rh439 (the edge now goes in; a second click at the same
  spot removes it). fi548: a second click at another spot (25,0,10) leaves the edge in. ex220 (Surface Sketch curves) and
  dp120 (Delete part) take no model edge / sketch line even off the midpoint (real).
- Audit false positives: single-item Direction fields (feat20, mf132, mf492) where the edge replaced the auto face. feat20 was
  NOT retaken (its (0,8,0) click hit the front face JHC; rt/sc restored from orig); mf132/mf492 retakes match the old result.
- Left as is: ahc68 x2, oc125, ec499, trim-curve-new-edit-reedit, sel27; tc114-solid-edge unchecked. 

## B558 preselection midpoint audit (queued fab38179)
- List /root/onshape-research/live/presel-midpoint-audit-1209.txt: 25 takes preselect an edge midpoint (POINT). 14 already say
  so (B551 notes), left as is. 8 claimed "edge selected/dropped": retaken off the midpoint (ch222, fl221, hs363 x2, ex545,
  tb408, select-edge-then-chamfer-tool, mea44): preselected edges DO carry into Fillet/Chamfer; Extrude drops one.
- Arc pick kind (ms558-arc-pick-*): at the default view maker-plate's R8 arc is ~30 px: 225/245/252 deg pick the midpoint
  POINT, 256/260 the end VERTEX, never the arc; after 30 wheel notches (~130 px) 245 deg picks the arc (Fillet takes it). The
  3 maker-plate measure takes got Live notes (they measure points), not retaken (two-arcs needs both corners on screen).
- Edge targets need >= ~10 px from the midpoint and the ends (ex545 (50,12,15) on a 10 mm edge snapped to the vertex).

## B559 Up to next across a gap (queued c08860d7d0)
- up-to-next start + disc (Plane 1 circle extruded 5 mm, z 30..35): Extrude from the block top (whole face, r5 fully under,
  r5 partly under; Add + Merge with all; 1 mm Starting offset) Up to next always ERROR: tooltip "Up to next termination
  problem, consider switching it to up to part." (hover the feature + b61/js/tip.js, filter 'regenerate'). Live fails here.
- Starting offset: ticking adds Blind + Depth (25 mm); with Up to next picked {"field":"Depth"} is the offset's depth.

## In flight: B560 Trim hover timing by zoom (l24/b560)
- tz560-trim-hover-fit / -zoom-in (8 wheel notches in at (15,10)) / -zoom-out (4 out): block top-face sketch, lines
  (5,10)-(25,10) + (15,4)-(15,22), Trim, hover shots right (20,10) left (9,10) upper (15,18) lower (15,6), then onset
  timings x3 each (CDP screencast, b442 method). Units live2-b560-l2 (fit, zoom-out) / -l4 (zoom-in), markers "B560 L2
  DONE" / "B560 L4 DONE" in rt/run.log. When done: python3 l24/b560/an560.py (writes b560/timings560.json: first/settle ms
  per tag trim-{right,left,upper}-{fit,in,out}-{1..3}); pixel-diff the hover shots vs base (~/tmp/live/pdiff.py,
  /root/live-scratch/uipshots/<take>-<shot>.png: does the right piece light at each zoom? hs442 saw nothing at fit);
  notes -> l24/b560/notes.json, apply.py, conv49, doc docs/parity/trim-hover-zoom-depth-live-1209.json, land, report.
- Next after it: Escape with a dimension selected (not started; B553 saw no change on Escape): dimension clicked
  (selected, lights), Escape, read state + pixel diff (sel.js can't see dimensions).

## REQUESTS held (answer each in live/REQUESTS.md "→ ANSWERED live2 (<date -u>)", files under live/<agent>/<name>-1209/)
- psui 12-09 13:01: Fillet/Chamfer/Draft open with the last value (Radius 12 / 1 mm / 6 deg since 12-08): read, set 7 mm,
  reopen; new document; reload; then restore 5 mm / 5 mm / 3 deg; say where it is stored.
- skasm 12-09 12:45 (sk550-extend-to-circle): circle (25,15) rim (29,15), Esc Esc, l, line (5,15)-(15,15): the second
  HORIZONTAL's references; controls (a) rest at (40,40) 1 s before Escape, (b) rim (25,19).
- skasm 12-09 12:19 (sk547): Line tool click on A's Horizontal glyph (15,3.5): does it start a line? control at (10,3.5).
- bool 12-09 11:16 (seed 1223): block + boss, Shell 1 / Shell 2 statuses, volumes, face counts, r 3.87 and r 5.37 walls
  one face each?, faces.txt, plus the bottom+boss-top Opposite variant; files live/bool/shell-1223-1209/ (REST-only build
  as aud/sh2732b.js; /featurescript may be 429: use massproperties/bodydetails).

## REQUESTS
- Answered 12-09: skasm 10:33 (B554), bool 11:01 Shell 2732 (live/bool/shell-2732-1209: OK 3757.4686, 13 faces, both walls
  one face; built over REST, bool told). Open 12-08 rows (dr454, sf468, insert-dxf, bool seed 18) were done 12-08 (STATE
  14:45-15:27 in HANDOFF-live.md), just not ticked.
- REST from a page: /root/live2-scratch/aud/rest-c.sh <script.js> (CDP 9342 = lane 2's Chrome; never while lane 2 runs). It
  prints 2 lines; for full output run node nrunpg.mjs with KS=<body> into a file (see aud/sh2732b.js). Avoid K.fs while
  /featurescript is 429: use massproperties / bodydetails / features.

## Helix (B501)
- curvedef still 429: 06:19, 06:46, 07:55, 08:51, 10:26, 11:1x, 12:46 UTC (B555/B558 HX probes); /featurescript also 429 at 11:0x.
  status in rt/out/hx496-revs-5.json. Once not 429, rerun hx496-* (lists l24/b501/l2, l4).

## Next batches (lead's order: sketch interaction, Boolean/Extrude dialogs, hover/select in combined states)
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
