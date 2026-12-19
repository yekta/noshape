# live2 handoff (2026-12-10 22:41 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>). Lanes: see NEXT 1.

## NOW (07:1x UTC 12-19) lists/gens in /root/live2-scratch/l24 (c286-c313); agent_status first: >200k -> notes via the lead
- QUEUED today (lead reports lands): dimreach 2fc55a14 (main), tcnt 5ecc6541, nout 9cf5f38617, dimreach-old ca4117e8ce, recttile
  c9869624a0, walkmidsq 09854cb20a. ON MAIN: dragst (6 files = 10 cells x 2 valid takes; lead + qa told; qa 9/10 =, cell i -> skasm
  SKETCH-DRAG-CARRY-SEL) + escsel. Answered today: core Move face (c307, own doc live2 core movface scratch; case 2 live FULL slab 56408.605,
  ours notch 55544.765), bool shell 0.1 mm sliver (c309; index.md shell-fuzz-1217; KGeC kept on KFmC side only). FS evaluate 429 since 22:40: use
  bodydetails/massproperties/tessellatedfaces (bin/c307mp, c309geo).
- 12-18 04:4x STATE (resume here; see 05:5x below). DONE: core 6c + 6d (index.md; core parked #38). bool Rings regen + 8 fuzz Shells (live OK 08f5/26e0/2ada/ae90,
  "Could not shell part with selections." 0b0f/8ec1/c82c/e7f1; bf37 case A NOT hollow; shell-fuzz-1217/index.md; REQUESTS answered; lead relays to
  bool). QUEUED: 62283f24 selhov-ps retake t1+t2 + bracket t2 + edit t2 (on main); b80bb456 arcs-sk t1+t2; 2ad9c64b arcs t1+t2 (qa told each; qa
  scores via units). Remembered-radius artefact (bracket/edit Fillet before typing): qa scores it as TICKETS l.4011, no retakes.
  arcs seed bug FIXED (c314/gen.py, ONLY=<names> to regenerate): #r dim picked at (40.15,10.15) (old (37.07,7.07) missed the arc -> no #r).
  Live (t1=t2): Trim cuts the cross line to (20,0)-(20,20); drags of the cross line (MIDPOINT on (20,0)) and corner (10,20) move nothing;
  arcs Revolve: region click (15,10) preselects JGC but selects NOTHING (ch []), Revolve 1 error (cause unknown; qa treats a mismatch as open question).
  q toggles the selection and the Line tool's construction state (psui told via lead).
- DONE 12-18 10-12h: hovcomb (ee6d068f9f, d2b4ac1bd9), linelit f05db79580, snapprio 9f153b1817 (c329: tab.py, infarm/infwrap read-only
  getInference hook; quick reads), ta1218-vert a-h,f1-f6 1c2174ca52 (c330/gen.py, vs.py). L2 sign-out: relogin2.sh 2; closeextra in live2-scratch/bin.
- DONE 12-18 18h: hm1218-vars a-e t1/t2 QUEUED ab5b3dba (with a/b/c; t1=t2). d: 2 sketches share VS #w (box 0..80x0..200.55 -> 85 wide). e: bar above #w:
  row menu 7 rows (no Rename), dblclick no dialog, '#w' in a sketch above it offers only 'New variable…', dim keeps 39.928; qa queued scoring (varsA/B).
- DONE 12-18 21h: hm1218-vperp2 + hm1218-wake + hm1218-patdir-1..6 QUEUED 9694252e (t1=t2; c337/c338/c339 gen+sum+put.json; skasm, qa, lead told).
  vperp2: PERP iff start edge lit at the end: first line after opening a sketch (live doesn't clear the hover) or end <=9.9 px from the edge;
  else V/H (camera, length, in/out don't matter). Lines <7 px make none; mod+z with nothing to undo drops the sketch plane (c337/bad v1).
  wake: 1 move + 400 ms rest doesn't wake A (no PARALLEL); passing over A (f) does. patdir: direction from leftmost point, tie lowest, 25 mm +x.
- DONE 12-18 22h: hm1218-wake2 + hm1218-wake3 QUEUED 16dbf038 (t1=t2; c338 put2.json, c340 gen/put; 9694252e on main; qa + lead told, skasm >200k via lead).
  A line wakes for PARALLEL only when the pointer moves ALONG it while over it (walk off end/mid at 21 deg, 3.5 mm along then jump); rests, 4-move
  approach + rest, end rest + jump, crossing or leaving at right angles: no PARALLEL. 
- NEXT (lead 12-19 07:2x): hm1219-sktools2 (same method as c346: gensk.py helpers, sumsk.py, 2 takes t1=t2, scratch doc, synthetic sketch): 1 Slot (Offset menu 'Slot';
  3-point variant if offered), 2 polygon (tool 'Inscribed polygon'; circumscribed, side count field = <N> label by the pointer), 3 construction q (on a selection
  and mid-tool), 4 Split (Trim menu 'Split') at a point, 5 sketch Linear/Circular pattern (canvas count/spacing labels, direction pick), 6 Point on a curve and at
  an intersection, 7 Spline through points + end tangency handles. Prior live: ev1211-slot/polygon/split/pattern/spline/construction takes. Land, tell skasm/psui (via lead if >200k) + qa.
- DONE 12-19 07:1x (lead: hm1219-sktools, user sketching): 16 takes trim/trimdrag/extend/extend2/extend3/fillet/offset/mirror t1/t2 QUEUED 102d9e5a (t1=t2;
  c346 gensk/genb/genc.py, sumsk.py (geometry from skall: state.sketch lags one action), put.py). Extend = 2 clicks (pick, then the end moves to the 2nd click's
  projection; snaps + COINCIDENT on a curve). Drag-trim trims all crossed. Fillet: corner lights 7-10 px; LENGTH dim on a filleted side -> DISTANCE. Offset 5 mm below, no flip.
- DONE 12-19 04:4x (lead: interaction-feel matrix): its 'Not measured yet' S1-S7/P1-P5 list was stale: all on main as hm1218-hovcomb-sk/ps t1-t3 + transp a-c;
  psui writes the rows (lead relay). S7 retake hm1219-s7sel + probe hm1219-s7stuck ON MAIN 5b5f6ddd (c345 gen/genp/sum.py, put.json; t1=t2): with 1-2 lines
  selected (shift or plain click; plain click adds) lines light 52-132 ms after rest; hovcomb's dark L3 is a live dead-hover failure (after some walks onto L1), not a target.
- DONE 12-19 04h (lead: user 'a point I can't select'): hm1219-pointpick{,-model,-glyph}--t1/t2 ON MAIN 0563df9e1c (t1=t2; c344 gena/genb/geng.py,
  sum.py, selx.js = mt/h$ ids + getSketchEntityId; dpx targets need keepTag for hover readback). Tiles swallow the pointer <=~14 px from centre;
  Use line end on a model corner unpickable (vertex wins); points win from 8-9 px (square), centres 7; box then 1st click ignored. qa told, skasm/psui via lead.
- DONE 12-19 01h (lead: user areas): hm1219-dimdraw QUEUED 53c5252f, hm1219-hooksnap QUEUED 736da602, hm1219-dimdraw2 QUEUED 90150a70
  (c342 gen.py/gen2.py/sum.py/pix.py, c343 gen/sum; circle = DIAMETER, menu has no r/d switch; arc length = end,end,arc; arc+endpoint error;
  hooksnap setup snapped (eye r 5.232, slot r10, points onto the cap); drags k-n started off the snapped points). skasm + qa told, psui via lead.
- DONE 12-19 00h (lead: what blocks the others in live): psui only Make transparent -> hm1218-transp-{a,b,c} t1/t2 QUEUED 8b51ca62
  (c341: gen.py/sum.py/put.json; dialog never closes by itself, Escape closes; view-cube click keeps it, one Escape closes menu+dialog;
  hovcomb-ps s262 close = recorder's click-ok fallback (view-cube click + Escape)); psui told + agreed, qa via lead (>200k).
  skasm: only the s47 tie, already answered 12-15 (8cee04a57c); core: nothing. REQUESTS.md: 9 rows closed, no open live rows left.
  START-VIEW-SCALE (b) = first-studio-1218 (psui asked the lead to close it).

- RECORDER: run.mjs writes <out>/<name>.jsonl per step; SIGTERM -> .partial.json; RESUME_FROM=k reruns setup_steps then >=k; c302/merge.py joins.
- DECISIONS 42ca3ca1fe: EVERY action a plain step (long press = drag {rel_px:[0,0],moves:1,hold:true}); js ONLY reads.
- put.py refuses when main's seed differs (PUT_OVERWRITE=1). Chains: wait on count > base (base = count BEFORE the predecessor). Recorder 12-14.1 list.submenu (DECISIONS e67545864e).
  Facts: shift-click on a dim drops geometry selection; wheel = page.mouse.wheel(0,dy); camera ease ~0.6-0.7 s; Sketch Offset = pick + Enter;
  constraints MOVE geometry; view_cube pts need Shift+7; Escape never clears a selection; c153 sessions gen.py = DIM helper.
- Parity captures: bin/featexp.mjs <lane> <did> <wid> <eid> <feature> <part> <outPrefix> <sketch>... (rollback after a feature, STEP + mass props + sketches, restores). core IS in roster.md: message it directly.
- 12-14 facts: Trim circle/arc/line-in-circle (centre point = boundary; outside end leaves a POINT; lone circle deleted);
  ellipse far part trims to the near arc (+2 COINCIDENT); near ellipse part, spline right part: hover dead -> dropped.
  Offset: typed distance ignored; circle copy always 5 mm OUTSIDE, also at real 120 ms walk/jump timing (js steps:
  hover [] right after the rim pick). r = ALWAYS Center point rectangle, g = Corner (toolbar title follows the last).
  Mates: edit with both connectors -> a face click replaces the FIRST; removed chip -> the pick fills the gap. Revolute
  w/o flip only translates; flipped (c141/flip.js) a 240 px drag rotates -14.25 deg, one undo (c141/revtf.js, rev1.js).
- Workflow: L2 gen = head of c38/genl2eu.py (to the first sc[) + seeds; L4 gen = exec first 51 lines of
  c100/gen100.py (+ H, HE, PART, B/BA, TOP, CS); menus {"do":"js","file":".../b60/js/menu2.js"} -> step['js']['items'];
  analysis ~/tmp/live/an2s.py / an4c.py, px ex21/px.py <n> a b; put cu/put.py (asserts every step ok); units
  systemd-run l24-<x>-<lane> ... ev/lane.sh <2|4> <list> (test -s the list first).
  REGION first, then New. A preselected sketch + New + Symmetric overlapping the part also became Add (c93).
- Live facts 12-13 (landed/queued): line from a circle rim made tangent; rim on a line/end -> TANGENT; rect side middle
  -> MIDPOINT+PERPENDICULAR; near origin/X axis snaps; point H/V alignment only at the SAME pixel; Escape once turns
  Line off; toolbar Line = off; dragged stroke keeps it on. Chains: no alignment to an EARLIER (non-previous) point;
  near 90 -> PERPENDICULAR (end moved); a 5-point chain got PARALLEL. PARALLEL/PERPENDICULAR for a separate line come
  from a HOVERED (woken) line: without a hover, 3 deg off backwards / off the last line / 2 deg off perpendicular get
  none; left-to-right 1-7 deg from the previous line's end gets PARALLEL, 8 deg none. A 0.2 s hover wakes; it survives
  hovering another line and tool off/on; hovering an END point wakes H/V alignment to it instead of PARALLEL. Drags (tool off): rim/origin/line
  end targets add COINCIDENT for a dragged start or centre; no HORIZONTAL from a level drag; drags onto a PARALLEL
  partner's end/middle rotate the partner, no COINCIDENT/MIDPOINT; rim drag only changes the radius. Part studio: a
  plain click ADDS to the selection; shift-click removes; Escape keeps it; double-click on the flush pin top = nothing
  selected. Dialog chips: hovering a chip highlights its pick in the view (Union Part 1 vs Part 2 differ); hovering a
  PICKED edge/region in the view changes nothing; clicking a chip focuses the field (picks kept); clicking a chip x
  removes it; Delete after a chip click does nothing; re-clicking a picked edge/region in the view unpicks it. Later (dp-dz, c90-c99): hover wakes TANGENT/midpoint VERTICAL but TANGENT also comes unhovered; no EQUAL/COLLINEAR
  inference; near-snaps (no hover) to centres (reach 1.5 ok, 2.5 none), midpoints (1.5 ok), line ends, rims; Line tool
  on enlarges hovers and clears a selection; selected sketch items show no hover change. Dialogs: re-clicking the
  flush pin top unpicks PART 1; one part can sit in Tools and Targets; empty-view click keeps picks; whole parts
  highlight in Boolean (top = side). Coaxial Booleans: closed by bool 12-13 (see git log c79-c81). Not doable in live UI: a04711's tilted axis.
## NEXT (state 14:2x UTC 12-12; reports <=5 lines; CONTEXT: grep/tail/head|cut only, never dump outs/logs)
00000. 12-12 00:1x constraints/Booleans/psui retakes DONE + landed (detail in docs/handoff/live2-archive.md).
000000. lead 01:0x TASK DONE (state 02:0x): CDP-UNDER-LIST audit + 3 Part Studio batches. All reported (lead, psui, skasm, qa).
   AUDIT (live/REQUESTS.md "CDP-UNDER-LIST"): only Chrome's NATIVE <select> list passes under CDP clicks; a real click
   outside it only closes it (swallowed). Retaken + QUEUED with batch 3: tx199-font-pick (s21 real click picks Bebas Neue,
   'NOSHAPE' in Bebas Neue), fields-exp377-face-dxf-3 (s11 only closes the list, unchanged). 11 other native opens only
   key afterwards: unchanged. run.mjs PATCHED (backup uip/run.mjs.bak-native): after a no-pick native open the next
   click/dblclick/rclick is an xdotool click on $XD (via "OS click ..."); type/Escape/Enter/Tab clear it.
   Account remembers Font, Fillet radius, Chamfer type: resets rt/sc/zprobe-font-reset (Open Sans, rerun 02:0x unit
   l24-cu4) and zprobe-chamfer-reset (Equal distance). Seeds should state their values.
   SEEDS (ev1212-*, all redo checked by l24/ex21/px.py): Extrude 6 (ex21/gen21.py) 4f2a64c466; Fillet/Chamfer 6
   (fc22/gen22.py) 08bae94f; feature list 6 (fl23/gen23.py) + the 2 retakes queued 02:0x on top (one land job).
   Live facts: each rollback-bar drag is an undo step; suppress+unsuppress = 2 steps; suppressing a sketch errors its
   extrude; reorder/rename = 1 step; Escape on rename none; undo of a 2nd fillet leaves Undo+Redo both on.
   Batches 4-14 (rs24, b25-b34 gens): all queued/landed; details in docs/handoff/archive/live2.md.
   RETAKEN with SETUP_TEXT, QUEUED c95845885b: tx466-font-width (Bold/Italic now really clicked), ev1211-text-edit.
   ANSWERED in REQUESTS 04:15 + told psui: PLANAR-ANALYSIS (CSA IS on planar faces 12-12), FOLDER-SUBMENU (no submenu).
   Runner patch 12-12 (bak run.mjs.bak-ddlabel, bak-ddlookup): {"dropdown":<row label>,"pick":…} finds a feature
   dialog dropdown by its .os-param-label or lookup-table row label when no dropdown shows that text. Hole pinned by the
   lead 12-12: Metric, Simple, Drilled, Drill size 5 (Drilled has 'Drill size', not 'Size'), Blind; fresh-user defaults
   are psui's (std hole.fs). Also remembered by the account: Sweep tab (was Thin: seeds click Solid), Extrude Depth
   (25 mm), Fillet Radius, Chamfer distances, Hole depth: seeds set what they test. Fillet seeds share one lane.
   Batch 17 QUEUED 10398deb99, d050edfc39: hole-countersink, fillet-width, extrude-thin (empty start). Gen l24/b41/gen41.py.
   PARKED: thin extrude on the block's top face (errors even at 1 mm, cause unknown); feature mirror about a Mid plane
   between the x=0/x=40 faces (Mirror 1 errors, no message; the x=0 face is hidden in the iso view: pick it differently).
   Plane type rows: Offset, Plane point, Line angle, Point normal, Three point, Mid plane, Curve point, Tangent.
   Batch 18 QUEUED 073ded077d: chamfer-two-edges, extrude-remove-up-to-vertex, move-face-translate (gen l24/b42/gen42.py).
   Also sticky: Plane type (seeds DD("*","Offset")), Extrude Thin tab (seeds click Solid). PARKED for good: feature mirror
   of a top-face boss about an offset plane (x=20, the flip moves it): Mirror 1 errors with no message in 3 takes.
   Batch 19 QUEUED e474e18906: plane-three-point, revolve-sketch-rect, fillet-face, chamfer-face (gen l24/b43/gen43.py).
   Batch 20 QUEUED 33702724 (ef150e9f54, 06:13 12-12): bool-subtract-two-targets, bool-union-three-parts (scene: 2 cylinders + a
   Front bar, Symmetric = CHECKBOX under Depth, not an end type), extrude-remove-blind-pocket, shell-two-faces, extrude-intersect-
   sketch (Depth 10 without Symmetric left no part twice; recorded at Symmetric 20); gen l24/b44/gen44.py; fillet-face note fix in it.
   Same commit, for qa: ev1211 fillet-edit-from-list / chamfer-two-distances / hole-on-sketch-point retaken with setups
   (cu/setup.py SETUP_FILLET_R5, SETUP_CHAMFER_D5 pin the lengths at 5 mm; SETUP_HOLE). Hole Blind depth NOT pinned (its field
   has no label; live remembers 25 mm): told qa. gen l24/q11/gen.py.
   Batch 21 QUEUED 42a2b37a: bool-intersect-bar-cylinder, move-face-rotate (field "Rotation angle"), plane-mid-plane,
   hole-tapped-blind (SETUP_HOLE; Tapped M5x0.80, 4.2 / 7 mm / 22.5); gen l24/b45/gen45.py.
   PARKED: linear-pattern-feature (pocket Extrude 2 as Feature pattern via DD("*",...), Direction top front edge, 10 mm:
   Linear pattern 1 stays in error, no message, 2 takes at 3 and 2 instances); transform-translate-xyz (X/Y/Z fields unlabeled).
   Batch 22 QUEUED 0c692a3c: extrude-plate-with-hole, revolve-remove-groove (Full revolve = checkbox), fillet-pocket-rim
   (SETUP_FILLET_R5), bool-union-keep-tools (3 parts after); gen l24/b46/gen46.py. psui told.
   PARKED: chamfer of a rim: through hole rim click picks nothing (2 takes, (25,15,10) and (20,10,10)); pocket rim picked but
   Chamfer 1 stays in error, no message (cause unknown).
   Batch 23 QUEUED 60e72812: extrude-new-then-union, bool-subtract-cylinder-through, fillet-vertical-edge,
   extrude-remove-symmetric-slot; gen l24/b47/gen47.py. STICKY: Boolean Keep tools (bool seeds untick it; account now off).
   (plane-point-normal parked earlier: fixed in batch 26.)
   Batch 24 QUEUED bac26e42: bool-union-then-fillet, bool-subtract-two-tools, chamfer-vertical-edge, mirror-part-about-plane
   (Plane Offset 10 off the x=40 face, Part mirror via DD("*",...)); gen l24/b48/gen48.py; all first-take OK.
   Batch 25 QUEUED 47d7c4da: extrude-remove-two-holes-through (Sketch 2 from the list; two region clicks picked nothing),
   bool-intersect-crossed-cylinders, extrude-remove-rect-pocket, chamfer-rect-pocket-rim (straight rims chamfer fine: the parked
   rim chamfer fails on circular rims only); gen l24/b49/gen49.py.
   qa 12-12: ev1211-text-edit Tinos diff was a run on 3f38aa60 (pre-0bd87194cf); answered, no retake.
   EDGE PICKS: an edge clicked at its exact midpoint in a Plane query gives "Edge point" (the midpoint), not the edge:
   click edges off-centre (10,0,10). That was the plane-point-normal / plane-line-angle error (seed, not live; lead told).
   Fillet preview (R5) can hide an edge end: pick the vertical (40,0,5) before top edges. Shell opened 2.5 mm (12-12).
   Batch 26 QUEUED 2850be91b2: plane-point-normal, plane-line-angle (retaken; reset setup Plane Line angle Angle 0 +
   Offset 25), fillet/chamfer-three-edges-corner, shell-after-fillet, bool-union-disjoint-parts, bool-subtract-keep-tools
   (Keep tools now ON on the account; BOOL unticks); gen l24/b50/gen50.py.
   Batch 27 QUEUED eb073183d0: chamfer-then-fillet-adjacent, shell-then-fillet-outer-edge, bool-subtract-reversed-roles,
   extrude-remove-slot-along-x (gen l24/b51). Batch 28 QUEUED ad67c968ae: chamfer/shell/plane-offset/fillet-add-edge/bool-keep-tools
   edited from the list, mirror-part-about-face (merges: 1 part), + two-bosses, fillet-then-chamfer (gen l24/b52/gen52.py).
   skasm TEXT-DELETE-COUNT + PERP-SECOND-TOPVIEW answered in REQUESTS 10:15 (seeds ev1212-zprobe-*, 80f9e18a97; gen l24/b53/gen53q.py).
   Live signed lanes 2+4 out ~09:3x (runs fail in 1 s, 401): relogin2.sh <2|4> fixed it.
   Batches 29 (8cec43f9, gen b54) and 30 (da89dfb9, gen b55) queued; details in their seeds' Live notes.
   Picking a region on a part turns New into Add: click the New tab AFTER the region.
   Batch 31 QUEUED b1032c1c (gen l24/b56/gen56.py): fillet-pocket-floor-edge, chamfer-boss-base-edge, extrude-edit-pocket-through-all,
   extrude-remove-hole-in-boss, boss-fillet-undo-twice-redo-twice, bool-intersect-keep-tools (3 parts) + core probe cp3535 (b56/gen3535.py,
   js step b56/js/faces.js = bodydetails dump; answered core: r4.7 rounds run on past the wall).
   Batches 32 (34e904b4), 33 (089b618b), 34 x5 (45e184a6) QUEUED. qa chamfer-tangent retake (SETUP_CHAMFER_D5) a872f0f5.
   SECTION VIEW CHANGED IN LIVE: tabs Standard | Intersection, unlabelled dropdown Exclude|Include ('Selection type'). All 20
   sec384/sec386/chk21-section/asm-section retaken 583df3ef; psui's 3 Include-tab seeds retaken a64923e6 (step {dropdown:'Exclude',
   pick:'Include'}). psui got the Intersection probe (l24/sv2: shots sv2-front-plane-/sv2-face-z10-intersection-*, ana.py, map.py):
   Intersection keeps only faces in the plane, filled; unclipped halves vanish; tab stays after OK and on reopen.
   STICKY-LANE RULE (lead 12-12, general): sticky values are per ACCOUNT, so the other lane changes them mid-seed even
   after a reset (batch 35: fillet top+base opened at 2 mm set by fillet-four on L2). Every seed opening a remembered
   dialog runs on L4 ONLY; L2 takes plain seeds. l24/ev/sticky.py lists the tools/menus (Fillet Chamfer Hole Extrude
   Boolean Plane Text Sweep Loft Mirror Helix External thread Shell Insert Revolve(assumed) Thicken(assumed), Export menus);
   ev/lane.sh refuses a sticky seed on L2 ("REFUSED sticky" in run.log; bak lane.sh.bak-sticky). js-file steps not scanned.
   Batch 35 QUEUED 95b45de724, 36 58744833a1, tx199 809f02fc0d (qa told). KEEP TOOLS (lead 12-12): 43 live takes opened
   Boolean with Keep tools remembered ON. Mine (ev1211-bool-intersect + 3 ev1212) retaken with a reset (units l24-bi-4,
   l24-kt-4; old lives rt52/<n>.old.json). The other 39 triaged by script: l24/kt39/verdicts.json (A 13 commit without
   touching it -> reset; AO 3 toggle meant off -> reset + set false; B 3 meant on -> reset + tick; C 20 unaffected ->
   provenance note QUEUED 6e3d0dc511). Retakes kt39/chunk1..4.txt (newest first), 1:1 with new batches, all L4, via
   ev/chain4.sh: unit l24-q1-4 = batch 37 (c37/gen37.py, KEEPR helper) then chunk1. Then batch 38 + chunk2, etc.
   Retakes need NEW Live notes (old ones cut; cmp.py <n> vs rt52). psui + qa told: diffs on kt39 seeds = artefact until retaken.
   psui Sweep probe (c37/gensw.py, sw1212-sweep-open-*, unit l24-sw-4): field states of Faces and sketch regions /
   Sweep path at open + Solid, twice, on empty / empty+sketch / block / block+f / block+sketch -> report psui.
   Done since: Sweep probe -> lead for psui (both fields error in all 5 cases; live changed 12-11 01:18..12-12 04:33);
   ev1211-bool-intersect QUEUED 9ed6319620; 3 ev1212 Keep tools retakes QUEUED 4919494150. RUNNING l24-q1-4 (batch 37 + chunk1).
   QA RELAY (lead 12-12, part o 0/3): adb4fa50's retakes ev1211-fillet-edit-from-list, ev1211-chamfer-two-distances,
   ev1211-hole-on-sketch-point still open with remembered values at s1 (fillet/chamfer 1 mm vs ours 5; hole "Ø 5 mm THRU
   countersink" vs ours "Ø 6.35 mm ↧ 12 mm"). TODO: prepend SETUP_FILLET_R5 / SETUP_CHAMFER_D5 / SETUP_HOLE (+_ABOUT, cu/setup.py;
   check SETUP_HOLE gives ours' defaults), cut old Live notes, retake on L4 (chain after q1-4), notes, land, tell qa.
   After each run: an.py, px.py done vs *-redone1, notes, put, land LAND_BIG_DELETE=1, report lead.
000000. QUEUE (lead 03:5x), state 04:42:
   (0) BK471-DIM-PLACE WITHDRAWN by skasm (fixed on main); units stopped; partial table live/skasm/dim-place-region-1211 + REQUESTS Done.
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
   (10) DONE 10:52 + told lead (skasm): TX161 live/skasm/tx161-construction-1211 (a) box select (JFN+JFJ) LIT 6/6,
       (b) +shift line LIT 6/6, (c) click picks glyph/edge, +line unlit 3/3, (d) no clean construction line (q/toolbar left
       it solid; mode lights the button itself). Hypothesis: lit when >half the selection is construction.
       selected entity is construction; points count; text frame edges are construction (TX161 (b)'s JFB = frame bottom
       edge). Kit l24/tm1211 (an.py; retakes rt/sc/tm1211-r4..6). Construction toggle (q, nothing selected) = next tool run.
       (live/psui/extrude-field-timing-1211, kit l24/xf1211). No other feel row lacks a live capture.
       selects the glyph; runner's selection list omits glyphs) and LABEL (live/skasm/label-over-curve-1211: label wins in
       its box, 0/12 curve picks; click selects label 6/12, nothing 6/12). Kit l24/sk1211 (clicktile.js, anv.py).
       Gotchas: Show constraints is now ON for the main account (om204 base sets it), so Dimension placements within
       ~30 px of a line hit its constraint tile (place >=14 mm away). The Dimension tool picks the MIDPOINT after a hover
       dwell (click lines off-midpoint, no hover). Dimension labels are canvas-drawn (no DOM). gly.js tile `selected`:
       0 rest, 1 hover, 2 selected; constraintType 3 = VERTICAL.
   (14) DONE 14:0x: Show constraints verified OFF on the main account (wq-showcons-fix: tiles 361 px -> 0). The 13:23
       blind checkbox click (sk1211-showcons-off) had turned it ON; use wq1211/js/showcons-off.js (reads, clicks only if
       ticked). HANDOFF-live "Remembered settings": Show constraints, Construction, Keep tools, dialog memory.
       from ours. Left with "? (…)" Live cells: workflow-drawing 2.2 (NEXT), sheet-metal-joints 7-10 (parked), export-roundtrip STL.
   Land queue: 5 earlier live2 commits + 08a8bb6d + 95592dfc65 checking since 05:07 (lead reports).
   Also landed/queued: fields part 4 (20 dialogs) + feel rows; run.mjs ns-dialog fallback (backup ~/tmp/live/run.mjs.bak-1211).
   QUEUED (lead reports): fields part 3 (00def6b096), interaction-feel rows (0adf18c01b), fields part 4 (20 dialogs, last commit on
   live2-cov). Every gapf take now has a fields-* json.
   diffs for psui: live/psui/field-labels-1211/. run.mjs: new ns-dialog field fallback (leaf label -> the one input beside it;
   backup ~/tmp/live/run.mjs.bak-1211). A stopped unit (live2-fr1211 at 03:25) may have left one copied studio in the lane-4 doc.
   globalThis.__L2PTR=null before each move for a true jump). DONE 02:24 spur re-time (retime-spur-1211), 02:23 scratch cleanup.
   QUEUED (lead reports): de3952eb19 fields part 3 (57/69 promoted; 8 no field click ok, 4 bc82 dropdown picks failed).
   On main: gap10 33/42 + Release… take (asm-menu-release-workflows-on).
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
   - Tools: sc l24/rt/sc, takes l24/rt/out, lists l24/cov1b/list*, generators gen5..gen9.py, promote l24/cov1/promote.py.
     ONE unit on lane 4 at a time (systemctl is-active first). Rows missing from live's menu: drop that row from sc + take.
   - run.mjs (12-10): chooser rows by text, .set-config-button, Text toggles, osx-boolean-parameter checkboxes (indicator),
     Measure query label, Material picker + Material dialog fields. Backups ~/tmp/live/run.mjs.bak1210b, .bak5.
   - Live facts: Mass properties' Center of mass / MoI stay disabled with Mass ticked; Material library fields read-only;
     New sketch… + Escape leaves the sketch open.
   - Next gaps: freq-2 rows (cm375-edge-face-sel edge rows, mch-line graphics rows, plane rows, Variable input/Create variable
     fields), PS Merge scope fields. Skipped: toolbar Hide "Search tools" (account setting).
     km under a METRE unit; scratch doc deleted). Kit ~/tmp/live/f2s/ (body.js, msg2.js reads the error text in the UI).
   - Unit live2-lk4-2: fscap.mjs retries on lane 2; /featurescript still 429.
## How to read live geometry while /featurescript answers 429
- Wires (helix, curves): GET /api/parts/d/w/e?includeWireBodies=true lists them (bodyType wire); then
  /api/partstudios/d/w/e/tessellatededges?chordTolerance=0.000001&angleTolerance=0.01&partId=<id>. bodydetails and plain
  tessellatededges leave wires out. Reader: l24/b565/js/helixrest2.js.
- Solids: bodydetails + massproperties (seed 30 pattern, live/bool/seed30-chamfer-1209/b30.js).
## Account settings
- Runner 2026-12-15.1 resets Show constraints / font / sketch toggles before each take (see NOW); scon.js no longer needed.