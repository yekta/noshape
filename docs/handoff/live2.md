# live2 handoff (2026-12-10 22:41 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>). Lanes: see NEXT 1.

## NEXT (state 15:44 UTC 12-11; reports <=5 lines; CONTEXT: grep/tail/head|cut only, never dump outs/logs)
00000. lead 14:0x-15:4x, state 15:44 UTC 12-11:
   DONE: bool declines timed (live/bool/declines-1211/LIVE.md). Hover x selection batches/sketch/inference/hover-gaps at 3
   takes (landed 14289e0bf4, a378ce0a69). Measure midpoint RULE found (16 takes, l24/hx1211/js/mid6.js, mid6c.js):
   disc when the edge is already hovered before the pointer reaches the midpoint, band+marker when the hover first resolves
   on the midpoint; offset/direction/dwell don't decide it. Written: live/psui/hover-matrix-1211/index.md (last sections) +
   midpoint/. Lead told (psui was at 202k: lead forwards). hover-combined-1125 ALL 7 groups at 3 takes (r2 = r3 to the pixel,
   = 11-25 look; FT at 11-25's px distance (12,3.6,10) matches; 2 plain-hover point discs noted, not scored). Kits:
   l24/hm1211/gen_hc.py, gen_hc67.py (sketch is "Sketch 2", extrude "Extrude 2": block start has Extrude 1).
   RUNNING lane 4 (tab .tab4): unit live2-acchain2 = l24/kit/acchain.sh: new scratch doc via kit/setup-ac2.js ("live l24
   hm-ac2", docs.json hm), then kit/ac{0,1b,3,5,6,7b,7c}-{r2,r3}.b.js (acl-r2/r3.js) -> live/psui/asm-hover-combined-1126/
   raw-r2/, raw-r3/ (same camera + screen points as 11-26). Analyse: python3 raw/acan.py raw-r2/ <run> per run, compare an-*.json
   with raw/an-*.json. THEN unit live2-hlchain (kit/hlchain.sh): kit/hlsetup.b.js (11-22 geometry: 40x30x20, cyl r8 (60,15)
   h15, plate 80..100x0..20 h10; asm instances) + kit/hl-r2.js / hl-r3.js (psui/hover-list-1122/hl2.js asm mode with cam.js
   + SC shim) -> /root/live2-scratch/hl2-r2/asm/, hl2-r3/asm/; compare with live/asm/hover-list-1122/cells.json (hlpost.py).
   Monitor pattern: ^(hc67|acchain|hlchain|dfchain)|DONE L|Error|Traceback|rc=[1-9] on rt/run.log.
   AFTER: delete the scratch doc (kit/docdel.js), rename docs.json -> docs-hm-ac2-deleted.json.
   STATE 16:07: asm-hover-combined-1126 at 3 takes: r2 and r3 = 11-26 on all 44 cells (bash l24/kit/accmp.sh r2|r3).
   hover-list running: unit live2-hlchain3 (kit/hlchain.sh; hl-r2/r3.js: body in a block (r.mjs predefines OUT), opens the
   doc's first ASSEMBLY directly and skips hl2's "Assembly 1" tab click (the template copy has two such tabs; hl2-r2's first run
   landed in the Part Studio: invalid). Check cells.json rows0 starts "Assembly 1, Origin, Part 1 <1>" before comparing.
   hover-list r2 DONE: hlpost copy /root/live2-scratch/hl2-r2/hlpost.py asm -> live/asm/hover-list-1122/take-r2/cells.json:
   18/18 cells same row bg + viewport/list colours as 11-22 (a04 e5a322 vs e5a222); a06/a10 (selected row hovered) change
   104 px #616467 vs 324 px #333333 (the row tooltip only; highlight identical). r3 running: same hlpost (sed hl2-r2 -> hl2-r3,
   take-r3/) and compare. Then delete scratch docs (kit/docdel.js for docs.json hm; adrag-r2/r3 doc.json D), feel-doc take
   counts (hover-combined 1125 all groups, asm-hover-combined 1126, hover-list 1122, drag-feel 1122 -> 3 takes), report lead.
   drag-feel-1122: kit /root/live2-scratch/adrag-r2, adrag-r3 (new docs "live asm drag r2/r3" by mk.body.js; DELETE both
   after; ids in adrag-*/doc.json). grab.json = 11-22 drags.json grab points. r3 -> live/asm/drag-feel-1122/take-r3/: Free
   (219,-158) and fixed BaseR (0,0) = 11-22; Arm close (30,-37 vs 24,-26); Slider (40,-35) vs 11-22 (-2,-155), NCC 0.61 (tracking
   lost at step 2). r2's first drag2 ran on r3's page (drag2 doesn't navigate): invalid. Redo running: unit live2-dfr2
   (drag.mjs + drag2.mjs + track.py/lag2.py in adrag-r2 -> take-r2/); compare final part_offset per part with 11-22 track.json.
   Move calls ~170 ms vs ~310 ms on 11-22 (load): compare behaviour, not ms.
   DRAG RESULT (r2 redo done): Free, BaseR, Arm as 11-22 in both takes. Slider slides vertically in both, as on 11-22 (frames (0,-39)
   ... (0,-157) vs 11-22 (-1,-38) ... (-2,-155)); the final (40,-35) is NCC locking onto another region (ncc 0.61-0.77), not motion.
   adrag-r2/out also holds the invalid first drag2 frames (mixed in): clear them by exact name and rerun track.py before quoting ms.
   Then take counts into docs/parity/interaction-feel.md (docs-only land), index rows, report to the lead (<=5 lines).
000000. QUEUE (lead 03:5x), state 04:42:
   (0) BK471-DIM-PLACE WITHDRAWN by skasm (fixed on main); units stopped; partial table live/skasm/dim-place-region-1211 + REQUESTS Done.
   (1) psui answers DONE + reported (live/psui/psui-q-1211). Seeds DONE: 41 fields-* remembered seeds committed 08a8bb6d7b, queued.
       Not seedable (told lead): analysis-curve-surface checkboxes, import24 Allow faulty parts.
   (2) modes DONE + reported 05:05: live/psui/field-labels-1211 (section "Every mode", modes-1211.txt). modes.js fixed: raw CDP
       clicks, options from .cdk-overlay-container [role=option], close by clicking the current option.
   (3) GLYPH-ISO (lead for skasm) DONE + reported 05:05: live/skasm/glyph-iso-1211 (3/3 reruns take the tile; the 12-10 take drew
       no tiles by the lines). Scenarios rt/sc/gi1211-cons-s27-r1..3, analysis l24/gi1211/an.py. Queue EMPTY (told lead).
   (4) lead 05:1x: badge DONE + reported (psui-q-1211 (2b), REQUESTS Done, feel row 95592dfc65 queued on live2-cov stack).
   (5) DONE 05:33 + reported: sketch hover x selection rows queued 0ca0a15813 (live/psui/sketch-feel-1211; take
       sf1211-sketch-feel needs `n` + sketch_point clicks; a dimension placed on a tile picks the tile). Space clears a selection.
   (6) DONE + told: skasm SC183-ARC-HOVER-ROW (live/skasm/sc183-arc-hover-1211, l24/ah1211); psui routing "Table" row
       (field-labels-1211 last section + routing-table/; after-a-CSV-chosen not taken: the lane doc has no CSV, needs Import…).
   (6b) DONE 05:44 + told lead: midpoint badge (psui-q-1211 (2c), l24/bm1211; —■— at the midpoint 24/24; yellow mark ON the
       hovered line at its midpoint is the line's hover). Monitors to re-arm: tail run.log | grep rv1211f.
   (7) DONE 09:31 + told lead (core): live/core/revolve-copy-dirs-flip-1211 (all oppositeDirection true; flip only moves the
       sweep to -y; same rules + ids as 1210). Studios deleted. Server restart 09:2x signed lanes 2+4 out: re-login with
       `bash /root/live2-scratch/bin/relogin2.sh <2|4>` (REST answers 401 otherwise).
   (8) DONE 09:55 + told: PG164 rule (live/skasm/pg164-centre-drag-1211: R_new = |C_new - old V2|; moves irrelevant).
   (9) DONE 10:46 + told: core axis revolve dirs (live/core/revolve-copy-dirs-axis-1211; copies keep drawn direction; ids
       shift JGF/JGJ; 8 studios deleted). P0 DONE 10:32 + told lead+bool: shell-sliver-1211 live = ERROR x3 (LIVE.md;
       scratch doc 3a58fb2b35f4c995874021ac kept, kit ~/tmp/live/ss1211/).
   (10) DONE 10:52 + told lead (skasm): TX161 live/skasm/tx161-construction-1211 (a) box select (JFN+JFJ) LIT 6/6,
       (b) +shift line LIT 6/6, (c) click picks glyph/edge, +line unlit 3/3, (d) no clean construction line (q/toolbar left
       it solid; mode lights the button itself). Hypothesis: lit when >half the selection is construction.
   (11) DONE 12:11 + told lead+skasm: TX161-majority REJECTED (live/skasm/tx161-majority-1211): lit only when EVERY
       selected entity is construction; points count; text frame edges are construction (TX161 (b)'s JFB = frame bottom
       edge). Kit l24/tm1211 (an.py; retakes rt/sc/tm1211-r4..6). Construction toggle (q, nothing selected) = next tool run.
   (12) DONE + landed eaa02af682: interaction-feel "Extrude field, any hover" page clock 48-111 ms warm, 157-223 first
       (live/psui/extrude-field-timing-1211, kit l24/xf1211). No other feel row lacks a live capture.
   (13) DONE 13:21 + told lead (skasm >200k, relayed): OM204 (live/skasm/om204-mirror-glyph-1211: tile = ours, click
       selects the glyph; runner's selection list omits glyphs) and LABEL (live/skasm/label-over-curve-1211: label wins in
       its box, 0/12 curve picks; click selects label 6/12, nothing 6/12). Kit l24/sk1211 (clicktile.js, anv.py).
       Gotchas: Show constraints is now ON for the main account (om204 base sets it), so Dimension placements within
       ~30 px of a line hit its constraint tile (place >=14 mm away). The Dimension tool picks the MIDPOINT after a hover
       dwell (click lines off-midpoint, no hover). Dimension labels are canvas-drawn (no DOM). gly.js tile `selected`:
       0 rest, 1 hover, 2 selected; constraintType 3 = VERTICAL.
   (14) DONE 14:0x: Show constraints verified OFF on the main account (wq-showcons-fix: tiles 361 px -> 0). The 13:23
       blind checkbox click (sk1211-showcons-off) had turned it ON; use wq1211/js/showcons-off.js (reads, clicks only if
       ticked). HANDOFF-live "Remembered settings": Show constraints, Construction, Keep tools, dialog memory.
   (16) DONE: UE470 s121 settled from the 28 live records (Up to next, depth 12 mm greyed, tap 7 mm); relayed to qa/core.
   (15) DONE 13:54: the 20 workflow "?" Live cells filled (db2dd5e454), 9 fresh takes in live/wf/wq-1211/, none differ
       from ours. Left with "? (…)" Live cells: workflow-drawing 2.2 (NEXT), sheet-metal-joints 7-10 (parked), export-roundtrip STL.
   Land queue: 5 earlier live2 commits + 08a8bb6d + 95592dfc65 checking since 05:07 (lead reports).
   Also landed/queued: fields part 4 (20 dialogs) + feel rows; run.mjs ns-dialog fallback (backup ~/tmp/live/run.mjs.bak-1211).
   QUEUED (lead reports): fields part 3 (00def6b096), interaction-feel rows (0adf18c01b), fields part 4 (20 dialogs, last commit on
   live2-cov). Every gapf take now has a fields-* json.
   DONE 03:4x fields part 4: field clicks rewritten to live's labels (l24/fl1211: dlg2.js dumps = fm1211-*; list3/list4). Label
   diffs for psui: live/psui/field-labels-1211/. run.mjs: new ns-dialog field fallback (leaf label -> the one input beside it;
   backup ~/tmp/live/run.mjs.bak-1211). A stopped unit (live2-fr1211 at 03:25) may have left one copied studio in the lane-4 doc.
   DONE 03:1x interaction-feel: 16 live rows, live/psui/hover-gaps-1211 (l24/hx1211, cell.tpl + an.py).
   DONE 02:53 skasm EDGE-WHICH (live/skasm/edge-start-reach-1211; lane 2 run.mjs walks moves in 10 px steps: set
   globalThis.__L2PTR=null before each move for a true jump). DONE 02:24 spur re-time (retime-spur-1211), 02:23 scratch cleanup.
   QUEUED (lead reports): de3952eb19 fields part 3 (57/69 promoted; 8 no field click ok, 4 bc82 dropdown picks failed).
   On main: gap10 33/42 + Release… take (asm-menu-release-workflows-on).
   DONE 12-11, all told (psui via lead): skasm GLYPH-MARGIN live/skasm/glyph-margin-1210 (iso: tile wins at 2.5 px, a tile click
       replaces the selection; normal view: tile 8 px off line 1 -> line 1; corrects glyph-iso-1210); EDGE-START-REACH
       live/skasm/edge-start-reach-1211 (PERPENDICULAR to x=0 edge 0.JHt to 11.8 mm and mid-face; straight up = PARALLEL);
       psui dblclick-toggle-1211, edge-dbl-1211 (edge dblclick at an edge MIDPOINT lights nothing, off-mid lights both),
       showdims-esc-1210, dxf-arc-1210 (live keeps the half arc), dxf-reclick-1210 (re-click deselects; recording not reproducible).
   Colour scoring of sketch shots: l24/er1211/gm3.py; sel module lists sketch entities only when selected, never preselected.
   Main account: NEVER toggle managed workflows. pro2 only for release captures (creds sourced in the login process only).

00000. IN FLIGHT: COVERAGE (lead 12-10). Worktree 776dfea9 branch live2-cov. LANDED 2f11b832.
   QUEUED ac2435eea3 (batches 2-8 + toast retake + text toggles). Committed NOT landed: ccc2be98f6 batch 9 (two-part menu rows,
   Import feature rows, Frame Update linked), 3aed49dd45 fields part 1. Land: NOSHAPE_LAND_QUEUE_HOST=vibe2 timeout 600 bash tools/tiers/land.sh.
   Numbers (coverage.py --app /root/green/noshape): PS universe 1080 -> 1189/1638 (72.6 %), sketch 116 -> 147/156 (94.2 %),
   drawing menu 101/103, asm menu 95/96. Lead told to batch 6; psui batch 5-6; skasm batch 8.
   - 20:5x: live2-gapf STOPPED at 92/140 (to let psui's retakes in). Unit live2-gapf2 (l24/cov1b/runf2.sh) now runs on lane 4:
     hd-list (done), then gapf-redo (22: 10 checkbox reruns + 12 prefix failures from renamed split buttons; run.mjs now finds a
     split button by its group, backup ~/tmp/live/run.mjs.bak6), then gapf-rest (48 not yet run). After it: python3 l24/cov1b/promf.py
     (now counts checkbox clicks too), commit, land with the stack below.
     Committed NOT landed: 0ef4cc2ab6 fields part 2 (57 dialogs). Coverage at 20:4x: PS universe 1271/1638 (77.6 %), sketch 147/156.
   - (older) RUNNING on lane 4: unit live2-gapf (runf.sh: gapf-list00..09, 140 dialog-field scenarios from l24/cov1b/genf.py; prefix of
     the live take the universe item came from, then click each field). 21 done at 18:4x; ~2 min each. After it: run
     l24/cov1b/runf2.sh (gapf-redo, 10 checkbox reruns) as its own unit. Promote: python3 l24/cov1b/promf.py (drops failed field
     clicks, promotes as fields-<src>; prefix failures are skipped). genf.py now clicks booleans/checkboxes as {"checkbox":..}
     (coverage needs that); skipn.json = names not to regenerate. Bridging curve/Boundary prefixes fail: the toolbar split button
     changed name in live (skip). Then commit + land, tell psui (fields) and the lead (numbers).
   - Tools: sc l24/rt/sc, takes l24/rt/out, lists l24/cov1b/list*, generators gen5..gen9.py, promote l24/cov1/promote.py.
     ONE unit on lane 4 at a time (systemctl is-active first). Rows missing from live's menu: drop that row from sc + take.
   - run.mjs (12-10): chooser rows by text, .set-config-button, Text toggles, osx-boolean-parameter checkboxes (indicator),
     Measure query label, Material picker + Material dialog fields. Backups ~/tmp/live/run.mjs.bak1210b, .bak5.
   - Live facts: Mass properties' Center of mass / MoI stay disabled with Mass ticked; Material library fields read-only;
     New sketch… + Escape leaves the sketch open.
   - Next gaps: freq-2 rows (cm375-edge-face-sel edge rows, mch-line graphics rows, plane rows, Variable input/Create variable
     fields), PS Merge scope fields. Skipped: toolbar Hide "Search tools" (account setting).
   - DONE 17:57: bool fillet2-segv Shell 2/3 (live/bool/fillet2-segv-1210/RESULTS.md; bool + lead told; bool's STEP files are in
     km under a METRE unit; scratch doc deleted). Kit ~/tmp/live/f2s/ (body.js, msg2.js reads the error text in the UI).
   - Unit live2-lk4-2: fscap.mjs retries on lane 2; /featurescript still 429.
0000. DONE 12:10: capture round 12-10 11:1x (all told, REQUESTS Done lines; pi193 already answered, skipped per lead).
   - core: live/core/loft-knot-rule-1210/ (kr.body.js; poles.txt from ~/tmp/live/kr/poles.py), fill-plate-scale-1210/ (fa.py/grid21.py
     copies), isocline-list-1210/ (ui.body.js; its restore click failed: rollback restored by REST rollbackIndex 16 = end). Then
     core's LOFT-T2P-FIELD → live/core/loft-t2p-field-1210/ (field.body.js rewrites sketches #108/#109 via REST on a doc copy; 3 cases).
   - bool: live/bool/shell-gate-1210/faces-1210b.md (+ topo.py, arclen.py: true CIRCLE/ELLIPSE arc lengths from the EDGE_CURVE sense).
   - skasm: live/skasm/batch-1210b/ (l24/sk1210b gen.py, gen3.py, summ.py). Text box: click lines away from end vertices (JIY/JIc snap).
   - qa: live/qa/caps-1210/ (l24/qa1210: gen.py adds reads after every action; js/rest.js = in-page REST incl. wire bodies;
     js/draglog.js = a held drag logged per move). Live's sketch Transform drag is preview only (model changes after commit).
   - Unit live2-lk4-2 ended 10:04 after 5x 429; restarted 11:2x (same command, 5 tries every 30 min).
   - psui (12:46, REQUESTS Done; psui >200k so not messaged): live/psui/sel27-order-1210b/ (l24/sel1210b), live/psui/elevate-range-1210/
     (l24/ec1210: Target degree accepts 2..15; after one Edit curve the toolbar split button reads "Edit curve", not Helix's menu).
   Next: ask the lead; cf-spur-gear re-time on 12-13.
000. DONE 11:10: psui x4 (REQUESTS 11:10; psui + lead told):
   - live/psui/face-under-edge-1210/ (l24/hd1210/gen.py + summ.py; takes hd1210-*). Rule: the face drawn at the cursor pixel;
     Fillet: a vertex click toggles the visible edge at the pixel. Two-blocks/block starts: no doc_tab click for block (it opens a different
     "Part Studio 1"). run.mjs: dpx targets take keepTag:true to read the hover ids (opt-in; backup ~/tmp/live/hd/run.mjs.bak).
   - live/psui/rotate-rate-1210/ (rot1210-free-rates, rot1210-diag): 0.5705 deg/px both ways, screen-space trackball.
   - live/psui/note-ruler-1210/: ours via tools/ui-parity/run.py --app /root/green/noshape on own Xvfb :131 + import every 2 s (app ignores
     "shot"); ~/tmp/live/nr/run.sh. Live = the 11-19 montage top. Measured by script (no PNG reads).
   - live/psui/sel27-order-1210/ (sel1210-other-rows + pre.js: hover each Select other row, read the preselection).
   - qa (11:0x): live-regen.json keeps the faster live time; re-time cf-spur-gear about 12-13 (958 ms custom feature: std change or load?).
00. DONE 09:59: live speed refresh → live/speed/refresh-1210/ (33 slower-than-live docs of the 12-09 nightly; median of 3 fresh copies,
   rt1210.mjs via unit live2-spd1210 on lane 4, cmp.py → table.md/refresh.json). >15 %: cf-spur-gear 720→2196, pulley02-maxwell 32→42,
   c2-helical-sweep 40→50; bool, qa, lead told; REQUESTS Done. qa's five skipped: cli-* have no live copy; hat8/hat15/hat15b/dock are the
   user's private docs: NEVER upload/open them in Onshape or copy them beyond vibe2/local (lead 12-10). Next: ask the lead.
0. DONE 09:06: capture round 12-10 (core, bool, skasm, 3 each; all told, REQUESTS Done lines).
   - core: live/core/loft-t2p-1210/ (REST copy of the transform doc, #110 as-is / end Free / start Free), fill-algo-1210/grid21.json
     (grid21.py), FILL-SURFINTRO = group4-1210 (already there).
   - bool: live/bool/shell-gate-1210/ (STEP import + Shell via REST in a scratch doc, deleted; shell.body.js). Note: live has no seam edges.
     STEP upload through nrunpg must build FormData inside the page (__page.evaluate); a Node FormData gives 415.
   - skasm: live/skasm/batch601-1210/ (lane 4 takes b601-*). skcons.js (js step) reads the constraint refs from
     sf.attributes.featureMsg.constraints (the in-page constraint objects carry no refs).
   - Unit live2-lk4-2 (loft-knot FS retry, lane 2 REST, every 30 min) still runs; restart it if it ends on 429. Lane 2 = REST, lane 4 = UI.
1. DONE 08:08 (lead's 07:5x list; asked the lead for the next item):
   - core FILL-ALGO parts 1+2 → live/core/fill-algo-1210/ (STEP-only kit in l24/fill1210: build*.js + fa.py/fa2.py, scratch docs deleted).
     4-sided G0 = exact Coons, else trimmed d3x3 plate. G1/guides → plate (live warns at incompatible corners). Holes on a cylinder → exact cylinder.
   - psui sphere readout → live/psui/sphere-readout-1210/ (takes sph1210-*, l24/sph1210). Exact sphere reads Radius, hemisphere Diameter;
     msr400 (axis 4.5 nm off the centre) reads Area. psui is past 200k, so it has the REQUESTS line only. In-take REST needs Accept
     application/vnd.onshape.v2+json (plain json → 400 "Error processing json").
2. WAITING: core LOFT-MID-KNOT (REQUESTS 06:00): /featurescript 429 since 06:28. Unit live2-lk4-2 retries every 30 min (lane 2, doc 060c0461,
   cfg l24/core1210lk/lk.cfg.json -> lofts.json). On success: index.md with v knots/areas per case to live/core/loft-mid-knot-1210/ + gen.py, cfg;
   REQUESTS Done; tell core. Don't REST lane 2 while a batch drives it.
3. QUEUED a66d83b8 (worktree 776dfea9, carries 2a7ca76c7e): re-pins of construction/spline/over-a/over-c/dimension-states/hover-face/used-states
   (psui), sk28-trim-drag-through-undo + sk36-trim-dimensioned-line (skasm), bk471-sketch-extrude (qa). NEVER git reset in 776dfea9 while queued.
4. DONE: stale sweeps 1-4 (live/stale-sweep-1210/, cmp*.json): 85 re-run, 10 end-state changes + 2 hover-only (sk35-tangent-arc-drag-arc,
   sk36-trim-circle-diameter, offered to skasm as re-pins; runs in rt/out/st-<name>.json). Cause: the 12-08.10 recorder's walked path
   (ruling 7eda2b2e77); psui/skasm replays walk too. Sweeping stopped (lead 12-10).
   Lanes signed out at 06:27: re-login with `bash /root/live2-scratch/bin/relogin2.sh <2|4>`; check tabs on /signin before trusting a run.
5. (DONE 12-11 02:23) Cleanup: the 4 rev591 studios (lane-2 doc 644517511b64134f38edd2ae: 2cf8ba67, d5ad19d6, 6636d84a, 625bb64e) once core is done; bool scratch
   (doc 1d70931a seed/sweep/A-B studios) when bool needs nothing more.

## DONE (state 02:15 UTC; lead's queue empty, asked for the next task)
1. DONE: core groups 3/4/6, bool group 5, core loft-direction (00:32) and Mirror dialog (01:11) requests; interaction-feel has no live gaps.
2. DONE: psui top-3 batch 587 (5 takes) and skasm top-3 586/586b plus Mirror batch 588 (6 takes), queued to land 02:0x/02:1x.
   Don't land the stale takes tc586-endpoint-vs-tangent and tc586-rim-offset-from-line (an earlier sketch's snaps spoiled them).
3. Ruling 8e80335d71: build seeds and parity captures through the dialog, or set what its editing logic would (Remove flip, the
   Mirror/Pattern boolean step). Older REST seeds are bannered: bool seed1703, seed1473, shell-2732, sweep-117-897.
OCCT-on-STEP volumes are only a cross-check (30 mm³ off on Replace face 1, 0.17 on curve-pattern Part 8).
Kit (FS-free, FS still 429 at 01:22):
- /root/live2-scratch/aud/g3/cap.js CAPDOC([d,w,e,tag,[targets]]): copy, roll back, and capture the bars before/after
  (globalThis.CAPBASE = output dir). Body = core1210/copykit.js + stepkit.js + cap.js + job; run with nrunpg on CDP 9344.
- g3/py/summ.py <dir> <targets…>: summary.json/md (faces matched to STEP surfaces by box, new/gone faces).
- g3/py/occvol.py: exact volumes = OCCT on live's STEP via `/root/green/noshape batch` (document_create, import_files,
  tab_activate, query_mass_properties). g3/py/probe_summ.py and ldir.js: the loft-direction probe (edit a feature by REST POST).

## /featurescript answers 429 for the account since 12-09 23:59 (still at 00:42). Ping: ~/tmp/live/fsping2.js via nrunpg (CDP 9344)
Lead order 00:3x: don't wait. Use the UI or REST GET/POST (no FS) and ping every ~5 min. FS-free recipes:
- Edge direction: tessellatededges?partId=<id> (per part from GET /api/parts/...). WRONG (12-10, core): point order is NOT the edge direction; use a Bridging curve's edge parameter (revdir.tpl.js). Old note: The point order IS evEdgeTangentLine's
  direction (checked on hunting-knife's 6 edges). Rollback: copy the doc (POST /documents/<d>/workspaces/<w>/copy) and
  delete the features after the bar. rollbackBarIndex is ignored by GET endpoints. Kit: /root/live2-scratch/aud/core1210/copykit.js
  (COPYAT, TE).
- B-spline poles and knots: STEP export via translations (core1210/stepkit.js, parser core1210/py/stepbs.py + dev.py for
  deviations); sketch geometry via GET /sketches?includeGeometry=true.
- Seed builds: /root/live2-scratch/aud/seednofs.js (QC = qClosestTo picks, regions = qContainsPoint, frames from /sketches
  transformMatrix; SKETCH2), e.g. s897r.js.

## Done 12-10 (REQUESTS ticked; told)
- bool seeds 117 + 897 (bool told; live/bool/sweep-117-897-1209/index.md). 117: Shell 4278.1381/28 (ours' Remove direction).
  897: Extrude 1-4 equal ours; Shell 1 45640.2075/18 (6 cylinders, 12 planes) vs ours 45673.45/33; live's Mirror PART defaults
  to NEW (two bodies; ours merges); Shell 2 OK 66771.29; Fillet + Extrude 5 ERROR.
- core 12-09 23:59 revolve edge dirs (live/core/revolve-edge-dirs-1209/): live's JGd runs top -> bottom like ours. Relayed via the
  lead (core was over 200k).
- core 12-10 00:0x approx poles (live/core/approx-poles-1210/): Edit curve 2 d3 6 poles (deviation 0.404 mm); cov2 Curve 5 d3 15 poles
  (0.0124 mm); both at the pole cap.
- skasm told s29 (tc583, d44ee0a1). B581/B582 done earlier (psui/skasm told).
- skasm 12-06 16:04 thin sweep side (live/skasm/sweep-thin-side-1206/): +Y inside 2827.43, -Y outside 3455.75, matching ours'
  rule; live's Thin sweep takes the region in wallShape. skasm told.
- core 12-06 07:29 3D-path sweep surface (live/core/sweep-3dpath-surface-1206/, cpcurves Sweep 6): rational bicubic 7x30, v knots
  doubled every 1/16 up to .75 then .875, v runs against the path. Relay to core via the lead (core over 200k).
- B585 (queued 6b73f9643a): ks585-s-toolbar-pointer (psui told: S at pointer +10/-30 everywhere; with Fillet open one Esc
  closes both) and sketch-insert-dxf-select-row (qa told: the row pick and ✓ insert 5 entities). scon.js read OFF.
- B581/B582 REQUESTS rows got their Done lines (psui 22:15, skasm 22:27).

## Next
- REQUESTS: every row is answered (scan 01:0x). Keep pinging FS; nothing waits on it now. Delete the scratch studio "bool sweep 897 asgiven"
  and the 117 A/B studios in scratch doc 1d70931a6c3412ae5a4ec58a when bool needs nothing more from them.
## Landed / queued since 752a6bf377
- 4d4626f264 B578-B580 (11 takes, qa + psui told): Fillet keeps preselected faces/edges, drops vertices and edge points (the earlier
  "edge dropped" was an Edge point); hover in dialogs = boundary lines #ffc685, field items change nothing, focus and Measure change
  nothing (Measure closes when a dialog opens; [ doesn't reopen it); imports: one notice at a time (14.0 s, 18.9 s, gone 23.9 s).

## Open REQUESTS (scan 22:0x)
- Every row since 12-08 18:00 is ANSWERED (sf468 retake 12-08 15:25, bool seed 18 12-08 18:19, the handoff listed them by mistake).
- qa 12-08 08:2x: all takes exist; the last three are the B578 items above.

## Landed / queued this session (land.sh queue; the lead reports results)
- 6db8cbf8 B574 dc574-dbl-selected-unselected (psui told): press 1 then the double-click: unselected face → selected → nothing;
  selected face → deselected → nothing; unselected edge → selected → nothing; selected edge → deselected → selected again.
- 6c7d30e5 B575 sk575-* (skasm 17:38): the line start snaps to the circle centre only on the centre's row/column on the far
  side from the rim; a rim on the row is neither needed nor enough.
- B573 constraint-glyph takes, runner steps only (kit l24/b573/gen.py: `real`, `z4lines`; scenes off the origin's row/column,
  endpoints ≥2.5 mm apart, points in one Point tool run): cg573-place-{lines,curves,points}, cg573-act-{hover,click,shift,
  delete,rclick} (aimed by live px + ours_on constraint_glyph), cg573-stack, cg573-lines-z4-collision (PAR/PERP tiles overlap).
  A stack at z4 shows no collision (all glyphs on L1): dropped.
- B576 Helix geometry: 13 hx496 takes retaken, notes + docs/parity/helix-depth-live-1202.json carry the REST curve.

## How to read live geometry while /featurescript answers 429
- Wires (helix, curves): GET /api/parts/d/w/e?includeWireBodies=true lists them (bodyType wire); then
  /api/partstudios/d/w/e/tessellatededges?chordTolerance=0.000001&angleTolerance=0.01&partId=<id>. bodydetails and plain
  tessellatededges leave wires out. Reader: l24/b565/js/helixrest2.js.
- Solids: bodydetails + massproperties (seed 30 pattern, live/bool/seed30-chamfer-1209/b30.js).

## Account settings
- Ticking Show constraints inside a take persists to the account: it read ON at 21:38 and was reset OFF (~/tmp/live/scon.js
  via nrunpg.mjs CDP=9342). Run scon.js after every sketch batch (ruling 76ad9cf2ae).
