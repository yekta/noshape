# live handoff (2026-12-09 14:42 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json) and docs/parity
depth JSONs. Running notes: /root/onshape-research/live/HANDOFF-live.md (last STATE line). Earlier handoff: docs/handoff/archive/live.md.
Agent ids only from /root/lead-scratch/roster.md. Reports to the lead are at most 5 lines, sent on a land, a failure or a decision.

## Queued to land (worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126)
- B557-B560 and B564 have landed. B566 (sketch Mirror / patterns / Use x hover/select/preselect, 13 takes) was queued at 15:40;
  doc docs/parity/sketch-mirror-pattern-use-depth-live-1209.json. Its doc "source" starts with "; " (cosmetic).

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

## B560 Trim hover by zoom (queued 8541437350)
- First run void: at fit zoom a Line tool click at (15,4) lands on line A's Horizontal glyph (box about 7 px above), selects
  it and starts no line, so the vertical never existed (debug take tz560-l2v-debug). Retaken with the vertical at x=20.
- Each hover lights only its piece (crossing to line end) at fit, 8 notches in, 4 out; zoomed out the right piece's spot
  (23,10) is on a constraint glyph: the glyph lights yellow and the whole vertical orange, no trim piece. Onset ~100-250 ms.

## B564 Escape with a sketch selection (queued 917bde328b)
- With no tool active, Escape keeps a selected dimension or line in the sketch: three Escapes change nothing and the sketch
  stays open, whether or not the pointer is moved off first. A click on empty space over the face deselects the dimension and
  selects the face.

## In flight (12-09 16:10 UTC)
1. **Vertex-reach sweep for psui (REQUESTS "psui 12-09 15:29"; lead: this comes first).** B567 is running on lane 2 (unit live2-b567-l2,
   marker "B567 L2 DONE"): vr567-block-corner (block, (40, 0, 10)) and vr567-plate-arc-end (maker-plate, (8, 0, 10)), at fit and after 6
   wheel notches in. js/vr.tpl.js: park, jump, 0.5 px steps from 10 px to 0 along 8 screen directions, hover read 500 ms after each jump
   (getEntityType: 0 = VERTEX, 9 = POINT/midpoint), a click at the first vertex step and at the step before it, then a walk along each
   edge into the vertex with the edge lit. It records the mousemove clientX: CDP fractional px are truncated, so the 0.5 px steps pair up.
   Raw files: l24/b567/vr-<tag>.json; the js step returns a summary (sum/esum/clicks). Not FS-based (/featurescript is 429).
   Next: answer psui in REQUESTS + live/psui/vertex-reach-1209/, tell psui and the lead, then write notes and land as depth.
2. **Remembered-values survey (lead item 2 + psui 13:57), B565 (l24/b565/gen.py, phases A/B/C/D/E1/E2/R; reader b565/sum.py).**
   Originals at 14:46 (block): Extrude 25 mm, Blind, Solid, New; Revolve Full; Shell 2.5; Fillet 5; Chamfer 5 (Equal distance);
   Draft 3 deg; Hole Metric, Simple, Tapped M5x0.8, Up to next; Thicken 5/0; Offset surface 3; Linear pattern 25 mm x 2; Circular
   pattern 360 deg x 4; Plane offset 25; sketch fillet 5 mm (fresh page). Move face 5; Boolean Union with Keep tools ON (not Onshape's
   default); Helix Turns 4, start 0 deg; Face blend 2 mm Circular Walls; Sweep **Thin** (not the default) with Profile control None;
   Rib 2.5 mm.
   Committed (rv565-set-block/-hole/-sketch): Extrude 17, Revolve 123, Shell 3.3, Fillet 3.7 (feature ERROR), Chamfer 1.3 (ERROR),
   Draft 4, Thicken 2.2, Offset 1.7, LP 13 x 4, CP 180 x 5 (ERROR), Plane 12, Hole Inch + Counterbore, sketch fillet 3.3.
   **Remembered** (same studio, new studio = empty start, another document = lane 4's): Fillet radius, Chamfer distance, Draft angle,
   Offset surface offset, Hole standard + style (+ drill size); Sweep body type + Profile control (even with an ERROR); Boolean
   Keep tools. **Not**: Extrude depth, Revolve angle/Full, Shell, Thicken, LP/CP distance/angle/count, Plane offset, Move face.
   Sketch fillet radius is page memory only: 3.3 in a new sketch on the same page, 5 mm after a fresh load (also behaviours 7995).
   Pending: Rib / Helix / Face blend results (rv565-more-set-rib, -helix, rv565-more-new-studio on lane 4, unit live2-b565e2-l4,
   marker "B565E2 L4 DONE"). Then the restore phase R runs by itself (unit live2-b565r-l4, list b565/l4R, marker "B565R L4 DONE"):
   Fillet 5, Chamfer 5, Draft 3, Offset 3, Face blend 2, Sweep Thin + None, Hole Metric/Simple/Tapped (dropdown "Drilled" -> Tapped;
   check y-hol reads M5), Boolean Keep tools on, Rib 2.5, Helix 4. Check every y-* read equals the originals; re-commit any that
   don't. Decision for the lead: Sweep Thin and Keep tools on were leftovers, not Onshape's defaults (restored as found).
   Then answer psui 13:57 + lead item 2 in REQUESTS and live/psui/remembered-values-1209/ (copy takes + gen.py), tell psui + lead.
   B561's index said "maker-plate, another document": wrong, maker-plate is another studio in the same document. Lane 4 is the other document.
3. Helix curvedef: still 429 at 14:49 (hx496-revs-5 on lane 4). Retry later (lists l24/b501/l2, l4).
4. Sketch depth: B566 is done and queued (above). Its readers are b566/sum.py and b566/ents.py.
5. New since: bool 12-09 15:13 (seed 1223 Shell (d)-(g), REST, aud/sh1223b.js studio "bool shell 1223d"). Not started.
- Takes reset the studio after each run: to read sketch constraint references, commit with the check mark and run
  l24/b563/js/featcons.js in the same take (REST from the page, unwraps the old message format).
- Lanes: wait for the DONE markers within the turn (until-loop in Bash, under 10 min per call). Nothing wakes you otherwise.

## REQUESTS
- Answered 12-09 13:55-14:28 (all held REQUESTS done, agents told): psui 13:01 field defaults (B561: last committed value,
  per account on the server, shared by all lanes; restored 5 mm / 5 mm / 3 deg; live/psui/field-defaults-1209), skasm 12:19
  glyph click (B562: selects the glyph, no line; live/skasm/glyph-click-line-tool-1209), skasm 12:45 (B563: startSnap0 =
  HORIZONTAL line.start to circle.center; live/skasm/extend-to-circle-refs-1209), bool 11:16 seed 1223 (REST, aud/sh1223.js:
  Shell 1 1904.1012/18, Shell 2 1744.4544/24, both walls one face, variant OK 2447.1190/16; live/bool/shell-1223-1209).
- Answered earlier 12-09: skasm 10:33 (B554), bool 11:01 Shell 2732 (live/bool/shell-2732-1209: OK 3757.4686, 13 faces, both walls
  one face; built over REST, bool told). Open 12-08 rows (dr454, sf468, insert-dxf, bool seed 18) were done 12-08 (STATE
  14:45-15:27 in HANDOFF-live.md), just not ticked.
- REST from a page: /root/live2-scratch/aud/rest-c.sh <script.js> (CDP 9342 = lane 2's Chrome; never while lane 2 runs). It
  prints 2 lines; for full output run node nrunpg.mjs with KS=<body> into a file (see aud/sh2732b.js). Avoid K.fs while
  /featurescript is 429: use massproperties / bodydetails / features.

## Helix (B501)
- curvedef still 429: 06:19, 06:46, 07:55, 08:51, 10:26, 11:1x, 12:46 UTC (B555/B558 HX probes); /featurescript also 429 at 11:0x.
  status in rt/out/hx496-revs-5.json. Once not 429, rerun hx496-* (lists l24/b501/l2, l4).

## Next batches (lead's order: sketch interaction, Boolean/Extrude dialogs, hover/select in combined states)
- Done: B560 (Trim hover by zoom), B564 (Escape with a selection).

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
