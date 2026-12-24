
## live handoff of 2026-12-07 09:06 UTC (moved here 2026-12-09)
# live handoff (2026-12-07 09:06 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json), docs/parity JSONs,
sections of /root/onshape-research/live/behaviours.md, and answers agents' rows in live/REQUESTS.md. Full history and the latest
STATE block: /root/onshape-research/live/HANDOFF-live.md (not a git repo; read its last "## STATE" block first). Agent ids only from
/root/lead-scratch/roster.md (agent_status first). Reports to the lead at most 5 lines, only on land / failure / decision.

## RESUME HERE
1. Worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126. QUEUED 2b4a893c (batches 443, 444, 445, 446:
   drawings part 2, loft menus, fillet/Boolean clean-start retakes, drawing tab menu "Change to version…" + dr441 retakes). The lead
   reports lands; a failed land is the next task (fix forward, land.sh again). Never poll land.sh --status.
2. In flight 12-07 09:06: unit live-b447b-2 (lane 2, marker "B447B P2 DONE" in l24/rt/run.log): dr443-vprops-dropdown-options
   (l24/b443/js/selopts.js v3: dumps selects + comboboxes in the drawing iframe's View properties panel). Then note (b443/notes.json style),
   b212/apply.py, conv49 that one take, commit alone, land.
3. In flight: unit live-b449-4 (lane 4, marker "B449 P4 DONE"): vw388-rdrag-hold, vw391-rdrag-hold (REQUESTS psui 12-07 05:22: the 150x60
   right drag held still 300 ms before release, drag `to.path_px` + `pause_ms`). Compare the turn against the originals (90.15°), write
   live/psui/rdrag-1207/, answer the row, tell psui. Hardware GL is not available on the lanes (software GL only): say so for the extra check.
4. Answered 12-07: bool sp3-counts-1207 (closed), core boolean-same-1207, fill5-info-1207, bsurf-mag-1207. The fill5 private copy doc
   (Fill 5 back on Add) is kept until core needs nothing more, then deleted.

## Lanes
- Runner: `bash /root/live2-scratch/l24/rt/lane.sh <lane> <list>` runs rt/sc/<n>.json (key `name` names the output) into rt/out/<n>.json
  (Xvfb :12<lane>, CDP 934<lane>), logging "<n> L<lane> rc=… Ns" to rt/run.log. Lanes 2 and 4 are signed in; on a 401 or sign-out:
  /root/live2-scratch/bin/relogin2.sh <lane>. Start runs as units:
  `systemd-run -q --unit <new-name> -E HOME=/root -E PATH=$PATH bash -c 'bash …/lane.sh <lane> <list>; echo "<MARKER> $(date -u +%H:%M)" >> …/run.log'`.
- Drawing UI lives in an iframe (search page.frames()); the feature list is virtualized (scroll to render rows).
- A copied scenario keeps its old `name`: set it, or the copy overwrites the original's rt/out file.

## Batch pipeline
notes.json → `python3 /root/live2-scratch/l24/b212/apply.py notes.json` → in the worktree `python3 /root/live2-scratch/l24/b62/conv49.py <takes>`
→ `bash /root/live2-scratch/bin/commit-batch.sh "<msg>" <takes>` → behaviours.md section → `NOSHAPE_LAND_QUEUE_HOST=vibe2 LAND_BIG_DELETE=1
tools/tiers/land.sh`. Never commit configuration*, version*, o0.png, recent.json, scr-bt.txt (untracked in the worktree).

## REST FeatureScript reads
- `KS=<body.js> node /root/live2-scratch/bin/nrun-r23b.mjs` (run from /root/live2-scratch/bin) runs a body with K (K.use, K.req, K.B(),
  K.add, K.update, K.sketchRaw, K.segLine, K.segArc, K.block, K.extrude) on lane 2's cookies. PL/SKE/NEWPS helpers: lines 15-19 of
  /root/live-pw/uip/fixregion.body.js (see live/core/bsurf-mag-1207/pre.js). Flatten results with fsflat.js (FSFLAT).
- `node /root/live2-scratch/bin/fscap.mjs <lane> <cfg.json>` (cfg {did, wid, eid, after, script, out}) for a rollback-position read.
- FS notes: `TransientId` is not declared in /featurescript scripts; `type` is reserved as a map key.

## Remembered settings
Unchanged since 12-03 (Offset surface 3 mm, Frame profile, End cap 0 mm / None). Restore any remembered value a batch changes and peek.

## Rules kept
Never print the Onshape credentials. Commit as yekta; no AI attribution. Only `systemctl stop` own units, never kill computed pids. No glob
deletes in shared dirs. Never read PNGs. Private user docs only as mode-700 copies. Stop tabs/displays you start. Context cap 200k: update
HANDOFF-live.md STATE and end the turn. Handoff edits land alone (this file from /root/live2-scratch/wt-ho).

# live.md as it stood on 2026-12-09 18:40 (moved here 12-24)


The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json) and docs/parity
depth JSONs. Running notes: /root/onshape-research/live/HANDOFF-live.md (last STATE line). Earlier handoff: docs/handoff/archive/live.md.
Agent ids only from /root/lead-scratch/roster.md. Reports to the lead are at most 5 lines, sent on a land, a failure or a decision.

## Queued to land (worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126)
- B555-B570 are on main (B565, B569, B570 seen in origin/main at 18:40). Queued: B571 fillet glyphs (c06350ab, 3 takes
  gl571-tr/bl/br-r5, doc fillet-glyphs-depth-live-1209.json).
- Not landed as takes (data only): B567 vertex reach, B568 surface types (live/psui/), gl571-hit-r5 and gl571-grid-* (live/skasm/).

## Show constraints (ruling 76ad9cf2ae, DECISIONS 12-09)
- live's account is back on Onshape's default, Show constraints OFF, since 12-09 18:04 UTC (REST: ~/tmp/live/scon.js reads
  /api/users/settings and POSTs /api/users/<id>/settings sketchShowConstraints false if it isn't; read back false at 18:04 and
  after B571). Run it after any take that accepts a sketch with the box ticked (Onshape saves the options on accept).
- Every take from B571 on records it: gens put "show_constraints_account": false in the take; after conv49 run
  `python3 /root/live2-scratch/l24/scmeta.py <names>` (adds config_files sketch-options.json, show_constraints false; --on if the
  account was on). Takes that need glyphs tick {"checkbox":"Show constraints","set":true} after the sketch opens. The old
  b290/ins.py rule (tick in every sketch take) is retired.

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

## State (12-09 18:40 UTC): both lanes idle; lead items done except Helix (429)
- Lead 12-09 ~18:05 items: (1) skasm 17:5x fillet glyphs: DONE, B571 queued, answered in REQUESTS, live/skasm/fillet-glyphs-1209
  (kit l24/b571: hov.tpl.js hover+shot per icon, hit.tpl.js 1 px sweeps, grid.tpl.js 5 px hover grid; ana2.py / gana.py read
  them). Live's hover flag is iconData[i].selected. Each end's Coincident tile sits 17.5 px up-left; tangents in line strips;
  20 px icons at 22 px pitch; each constraint drawn once; hit area icon + 5 px square, nearest centre wins, glyph beats point.
  (2) Helix: curvedef still 429 at 18:40 (hx496-revs-5).
- Earlier today (all answered in REQUESTS): remembered values B565, vertex reach B567 (14x14 square), Section-view faces B568,
  Hole depth B569, bool Shell (d)-(g), double-click B570 (two clicks, no chain), core trunk-hanger 3.7 (34 CONIC B-spline faces).
- Remembered per account (live): Fillet, Chamfer, Draft, Offset surface, Hole (standard, style, size, type, termination, depth),
  Face blend, Sweep body type + Profile control, Boolean Keep tools. Not: Extrude, Revolve, Shell, Thicken, patterns, Plane,
  Move face, Rib, Helix. Sketch fillet radius: page only.
- Hole fields are unlabelled in the DOM: read/set them by data-parameter-id (l24/b569/js/pv.js, setp.tpl.js).
- Vertex sweep: one sweep per take (1500 s limit).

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
- curvedef still 429: 18:40, 16:57, 06:19, 06:46, 07:55, 08:51, 10:26, 11:1x, 12:46 UTC (B555/B558 HX probes); /featurescript also 429 at 11:0x.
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
