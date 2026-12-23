
- DONE 12-20 08:5x (lead queue, relay 04:0x/06:0x/06:5x + REQUESTS 05:43): QUEUED 516306b8 (52 takes hm1220-*, t1=t2; c366/gen6.py +
  mkput.py/put.json, c367/gen.py wakekeep, c367/js/msg.js reads message bubbles; read: c366/cp.py, c365/zr.py). Queue empty after it.
  CENTRE-PASS: a pointer event ON the centre wakes it (two/walk/rest -> x 20.102 VERTICAL); a 145 px jump past it doesn't. BLUE-FRAME: Onshape's
  canvas outline (182,223,246), +-151.7 x +-85.6 mm about the Origin, model space, from sketch open to OK, no DOM (psui told). XF-BOX: answered in
  REQUESTS (+50 px on X = rotate, box rides the manipulator, planar square has no box). NORMAL: line end -> (10.79,0), centre 25.06 -> 21.81
  (centre had HORIZONTAL from creation), order irrelevant; centre on the line's direction: nothing moves. INTERSECT: top face -> bubble "Could
  not intersect the selected face.", front face -> (40,0)-(0,0) INTERSECTED. WAKE (corrects ZOOM-REACH): it follows the leave hover, not distance:
  JFE (end) on the first move -> woken, stays woken at 66/80/100/140 px (wakekeep-e*); JFB (line) -> not (fit-wake-54/58; every 66/70 take).
  32 zreach wake-in/out notes got a "Correction 12-20". skasm (211k) via lead: START_WOKE_KEEP_PX 67 has no live basis; replay fit-pt2-in first.

- DONE 12-20 10:4x: NORMAL2 (lead, for skasm) QUEUED a0ca3b3c (14 takes hm1220-normal2-*, t1=t2; c370: gen.py, rd.py (skall per pick),
  fit.py, mkput.py/put.json). Free circle: line stays, centre to its foot. Centre HORIZONTAL + start on Origin: end ex'=(|e|+ex)/2,
  centre cx'=ex'+cx*cos(th)-|e| (fits 26.6/45 deg to 1e-4 mm); r and draw direction don't count; Fix centre: end same; Fix end: centre
  to the Origin. skasm told directly (106k), lead told, relay 10:4x. Queue empty.
- DONE 12-20 10:2x: FEATURE-DIALOG-FEEL (lead, for psui) + psui BLUE-FRAME size QUEUED 6aad456c (34 takes, t1=t2; Extrude/Fillet are
  L4-only). c368: gen.py (seeds), js/tls-<Field>.js + tlr.js (rAF timeline: field value, draws, keys/pointer, hover ids, focus),
  an.py (per-event first draw), mkput.py; probe*.py found the Fillet radius handle (Front view, the mark under the edge's middle).
  c369: gen.py, fr.py (frame by colour + cam -> mm), mkput.py. Results: preview only on Enter/Tab (~300 ms), never per key; 2nd Enter or
  Enter off a field commits; Escape during a manipulator drag cancels the feature; drags track with no snap (fillet clamps 0.02414 mm);
  clicks toggle membership. Frame = 70 % canvas height x 16:9 at opening zoom, centred on the Origin, fixed after. psui (235k) via lead.
  REQUESTS: 11162-11217 + bfsize marked ANSWERED. cli-shell-gpf 88/89 dropped by the lead. Queue empty.
- DONE 12-20 15:3x: LIPCHK (bool): live REFUSES both ("Could not shell part with selections.", parts unchanged). bool/lipchk-1220/index.md,
  REQUESTS row marked, relay 15:3x (bool 265k), lead told. Script kern/c376lip.mjs (copy l24/c376/lip.mjs): bodydetails plane normals are
  SURFACE normals (sign may be flipped vs the face): match |dot|.
- DONE 12-20 15:2x: SKTOOLS3-READS (psui) QUEUED 6396559562 (20 takes hm1220-sk3r-*, t1=t2; c375: gen.py, comp.py, cpb.py (arc R text),
  lab.py (label offset), xan.py/xs.py (manipulator), mkput.py). Arc R value on the radius if it fits, else outside away from the pointer,
  frozen at the start click; line value box ~16-17 px gap at the middle, left of the drawing direction, same while dragging; Transform:
  y arrow, x band, square, curved ROTATION handle at the x end, 45-deg SCALE handle; no rotation arc. psui + lead told, relay 15:2x.
- DONE 12-20 14:1x: Ctrl-click retake (lead) QUEUED b62dca73 (hm1220-flist-ctrlos t1/t2 + multisel/multictrl notes fixed): a real X
  Ctrl-click is trusted; Onshape dispatches an untrusted contextmenu itself -> row menu, never adds. Plain/Cmd click adds, Shift = range.
  run.mjs NEW step option os:true (click via xdotool on XD with real modifier keydown/up; backup run.mjs.bak-osmods). Relay 14:0x item 8.
- DONE 12-20 13:0x: EDGE-PIXEL-PICK (lead, for psui) QUEUED d02c1db494 (32 takes hm1220-edgepick-*, t1=t2 but none-tilt; c371: gen.py,
  an.py (per click: lit/add/rem/dialog/skall/bubble), mat.py -> mat.txt (matrix), mkput.py). Empty click doesn't clear a selected EDGE
  (Escape clears nothing): seeds clear with 2 empty clicks. Edge band +-6 px (no tool/Fillet/Use); Extrude/Intersect: face by pixel centre.
  Use at an edge's middle adds the midpoint. psui 277k -> relay 13:0x; lead told. Also bool: live 2ada Shell faces (c372, raw/2ada-faces-1220.txt).

# moved 12-20 20:5x
  DONE 19:3x ROUND-VALUE (psui): queued ae5e030d (c382: gen.py mm, gen_in.py inch on doc-pin-block); round -> no decimals, else 3 with
  trailing zeros dropped; relay 19:3x; lead told.
  DONE 19:0x POINT-ROW-DELAY (psui): queued 953dd4cd; c381 (gm2.js per-frame canvas readback, ana2/ana3.py); relay 19:0x; lead told.
  DONE 18:3x SNAPK2 (skasm): queued 9c2bdb06; corner always wins on a jump (relay 18:3x); lead told.
  DONE 17:02 SHELL-FUZZ-LIVE (bool): live/bool/shell-fuzz-live/index.md; live builds 13 / 66 checked (11 STEPs no solid on import), all
  fails "Could not shell part with selections."; 0ef7/988d OK but unchanged, 4c33/836d void vol rises. Raw l24/c378. bool + lead told.

- DONE 12-21 01:0x: USERFLOW-SHELL-2T + SHELLFUZZ-AE90-3412 for bool (REQUESTS ANSWERED; live/bool/shell-fuzz-live/userflow-2t-faces.txt,
  ae90-faces.txt, 3412-faces.txt, index.md). REST via bin/c388run.mjs (in-page K api on L2, xsrf decoded); L2 was signed out: relogin2.sh 2.
- DONE 12-21 01:0x: PTCIRC-REFS queued 32e169d0 (relay 01:00). H/V snaps tie to the NEWEST point at a level. Readers l24/c386/refs.js
  (getFeatureMsg().constraints[].parameters) + pre.js (selectionIds; map by hovering each point in select mode).
- DONE 12-21 00:0x: SKFILLET-REACH queued 4bf1aadcfe (relay 00:0x). Seed lessons: `f` = Zoom to fit (Sketch fillet = toolbar
  {tool:'Sketch fillet'}); dpx targets need keepTag:true, or no hover ids. Analysis: l24/c385/ana.py.
- DONE 12-20 15:4x: IMPORT-TOL (core): analytic within ~10 um of the best fit; core/import-analytic/index.md.
- DONE 12-20 14:0x: FEATURE-LIST-FEEL (lead, for psui) QUEUED 0efe9956 (28 takes hm1220-flist-*, t1=t2; start flist6 built in both lane
  docs via kern/nrun2.mjs ONLY=flist6 (st/starts.json) and added to tests/ui-parity/starts.json). c374: gen.py, js/rows.js (list rows +
  classes), js/lsd.js (element diff vs baseline: drop-indicator/ghost), js/tlf.js + tlfr.js (rAF timeline), an.py, cmp.sh (t1 vs t2),
  tsum.py (ms after release), mkput.py. Drops snap to the nearest row boundary, change only on release; past-dependency moves allowed (red);
  dblclick = Edit; empty rename = default name; Delete never asks; Ctrl-click opens the row menu. psui 319k -> relay 14:0x; lead told.
- DONE 12-20 13:1x: INTERSECT-TWICE (lead, for psui) QUEUED beb124df51 (6 takes hm1220-isect2x-*, c373, t1=t2): every click on an
  intersected face adds another separate line (own INTERSECTED + 2 PIERCE), also after a restart; Ctrl+Z ends the tool. Edge-pick notes
  fixed to say copies: QUEUED 5e926b6dd1. psui >200k -> relay 13:1x; lead told.
- DONE 12-21 06:xx: psui's remembered seed for USER-FLOW-2 queued 053d9cb0e6 (hole Metric C_BORE Drilled 5, 9.75x5, Blind 12; chamfer 1 mm;
  REST dump l24/c391/full.json via c391/stfull.js). Relay 06:xx to psui. core: ours mirrors USER-FLOW-2's cut without Reapply (nothing needed).

## moved 2026-12-22 (12-18/19 lists)
- QUEUED today (lead reports lands): dimreach 2fc55a14 (main), tcnt 5ecc6541, nout 9cf5f38617, dimreach-old ca4117e8ce, recttile
  c9869624a0, walkmidsq 09854cb20a. ON MAIN: dragst (6 files = 10 cells x 2 valid takes; lead + qa told; qa 9/10 =, cell i -> skasm
  SKETCH-DRAG-CARRY-SEL) + escsel. Answered today: core Move face (c307, own doc live2 core movface scratch; case 2 live FULL slab 56408.605,
  ours notch 55544.765), bool shell 0.1 mm sliver (c309; index.md shell-fuzz-1217; KGeC kept on KFmC side only). FS evaluate 429 since 22:40: use
  bodydetails/massproperties/tessellatedfaces (bin/c307mp, c309geo).

- DONE 12-21 08:13: SKFILLET-BOX-CORNERS (psui) queued 183e34e055 (hm1221-skfillet-boxcorners--t1/t2; live/sketch/skfillet-box-corners.json;
  REQUESTS ANSWERED; psui messaged). l24/c392: gen.py, box.js (focused input + ancestors' rects), ana.py.
- DONE 12-21 04:4x: USER-FLOW-2 landed f2325a0e8b (hm1221-userflow2--t1/t2; behaviours.md 'USER-FLOW-2'). Dumps deleted 08:13.
  Cleanup 12-21: scratch 11 -> 4.2 GB.

## Archived 12-22 20:45 UTC: the whole handoff as it was

# live2 handoff (2026-12-10 22:41 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>). Lanes: see NEXT 1.

## OLDER (07:1x UTC 12-19) lists/gens in /root/live2-scratch/l24 (c286-c313); agent_status first: >200k -> notes via the lead
- 12-18 04:4x STATE (resume here; see 05:5x below). DONE: core 6c + 6d (index.md; core parked #38). bool Rings regen + 8 fuzz Shells (live OK 08f5/26e0/2ada/ae90,
  "Could not shell part with selections." 0b0f/8ec1/c82c/e7f1; bf37 case A NOT hollow; shell-fuzz-1217/index.md; REQUESTS answered; lead relays to
  bool). QUEUED: 62283f24 selhov-ps retake t1+t2 + bracket t2 + edit t2 (on main); b80bb456 arcs-sk t1+t2; 2ad9c64b arcs t1+t2 (qa told each; qa
  scores via units). Remembered-radius artefact (bracket/edit Fillet before typing): qa scores it as TICKETS l.4011, no retakes.
  arcs seed bug FIXED (c314/gen.py, ONLY=<names> to regenerate): #r dim picked at (40.15,10.15) (old (37.07,7.07) missed the arc -> no #r).
  Live (t1=t2): Trim cuts the cross line to (20,0)-(20,20); drags of the cross line (MIDPOINT on (20,0)) and corner (10,20) move nothing;
  arcs Revolve: region click (15,10) preselects JGC but selects NOTHING (ch []), Revolve 1 error (cause unknown; qa treats a mismatch as open question).
  q toggles the selection and the Line tool's construction state (psui told via lead).
- NOW 12-22 16:50. Lead's order: the recorder fault and its retakes, psui's dimension labels, the drawing batch, then the rest. Relay = lead-scratch/relay/live2-c153-0750.md (posts 16:17 to 16:48 say what each agent knows).
  TWO LANES, one queue each: units l24-pp-L4q / l24-pp-L2q run ev/laneq.sh on c420/L4.q / c420/L2.q (one name a line; the running take in *.q.now). Reorder or add under `flock c420/L<n>.q.lock`, no restart; a
  unit that ended (QUEUE EMPTY in rt/run.log) is started again with `systemd-run -q --unit l24-pp-L<n>q -E HOME=/root -E PATH=$PATH -E TAKE_TIMEOUT=5400 bash <l24>/ev/laneq.sh <n> <l24>/c420/L<n>.q`.
  L2 takes what `ev/sticky.py rt/sc/<seed>.json 2` allows (rc 0), and starts /root/live2-scratch/.nstate-uip-2.json has. ev/lane.sh runs ev/signed.sh before each take: signed out = one sign-in, still out = "PAUSED" in run.log and the relay.
  By hand: `CHECK_ONLY=1 bash ev/signed.sh <n> x` (rc 0 = signed in). Wait for takes: `ev/waitfor.sh <name>...` in the background (skips the 0-2 s lines, prints failed steps).
  RULING 93e254d995: a second take with the same reader repeats its mistake. Before a surprising state changes our behaviour, confirm it another way: the shot's pixels or live's own state.
  RECORDER FAULT (live/drawing/misplaced-sheet-1222.json has every take and step): with a dialog over the sheet's edge the recorder misplaced the sheet, so drawing.selection was read in the wrong place (viewport wrong too; positions and clicks right).
  FIXED at the end of /root/live2-scratch/uip/patch.js (backup patch.js.bak1222): keeps the last rectangle of the paper's shape. Three live tests passed 16:46: drw-vprops-annotations-off-ok, drw-styles-radial, drw-geometric-tolerance-edge-then-escape (--t1).
  selpx.py is AS BEFORE on purpose: "EDGE = over 60 orange px inside a view's box" is a convention our test export copies (crates/drawing-ui/src/drawing_ui_state.rs). A selected dimension's text in the box reads EDGE; that is not a picked edge.
  THE 46: 10 wrong = drw-vprops-*-ok from s2 (live: VIEW Front, ours is right); drw-styles-radial s12-s13 wrong, now EDGE Top (psui told to take `unread_dim` out); 33 kept; 2 unchecked, qa leaves them open: drw-sheet-properties-iso, drw-inspection-table-iso-scrolled
  (an ISO sheet's rectangle is wrong in the whole take: patch.js line ~159 assumes 11 x 8.5). 10 OLDER takes with the same pattern, not proven: names in the json; ours says nothing selected in 9 of them, so it may copy a wrong reading (P1 psui, waits for the retakes).
  RETAKES hm1222-<name>--t1 queued on both lanes (24: the 10 older first, 9 vprops, 5 drw-hole-table*; list c420/retakes24.json). As they come: compare drawing.selection per step with main's take AND the shots (selpx.py <shot> <rects.json>), then land them
  with the 3 test takes via /root/live2-scratch/bin/commit-batch.sh + land.sh as sd385 (on main as 993266caac), and tell psui and qa by name.
  drw-dimension-text-above-below: NO retake (qa's 6575e05692 still waits for one: tell qa). Live picks no edge at s9-s13; the EDGE is the orange text block in Front's box. The 1/0 difference = where ours draws the block (psui told, with the rows in px).
  steep6 DONE: skasm's rule holds (lit on the way outside the midpoint's zone = PARALLEL; last point lit = VERTICAL; both = both; stays woken), the midpoint's zone off centre: +8 px wakes, -8 not. wakejump.json `jump`, relay 16:17. Nothing left for skasm there.
  DRAWING BATCH: DRW-MENU-ROW-OVER-SHEET and HOLE-TABLE-ORIGIN-LIT ANSWERED (drawing/menurow.json, two takes each; only the corner point lights). MAX / MIN ANSWERED (drawing/palettetext.json; the two tolerance takes are right, ours lacks the word).
  OPEN: paltxt-{above2,above1e,below2,below1e}-r on L4 (the first six lost the word typed right after Ctrl+A) -> palettetext.json `text_on_the_sheet`; dimenter-below-t2; hm1222-drw-insert-view-top-1to1--t1/t2 (qa 06:04). Then ONE message to psui + qa with every answer and the takes it settles.
  psui DIM-LABEL-FOLLOWS-2 (REQUESTS 15:55, goes ahead of the other rows): hm1222-dimfollow2v--t2 read: #w 30/60/15/30 = number a quarter along, 10 mm above, the f-x mark left of it; --t1 recording. hm1222-dimfollow2--t1/t2 (angle, two parallel lines, arc length): c420/dimfollow2.py.
  Read them with the state's sketch.geometry (skallfull.js keeps the OLD sketch after it is reopened) and relative to the drawn line (`n` recentres and flips the view) -> psui/dimlabel-follow-1222.json, ANSWERED, relay.
  THEN psui: matetips (PSUI-BATCH-1450; c420/matetips.py, boxtips.js); diaarrow2-c12/-c40/-a40 (DIA-ARROW-NEAR-RIM; the first take was void) -> psui/dia-arrow-1222.json; glyphrow2 -> sketch/glyphrow-line.json; closedref2, libsearch2 -> matrix-open-1222.json; cm375 / fa143 --t1/t2.
  DONE since 15:05: DRAW-TOOL-LINE-REACH (psui/drawtool-line-reach-1222.json), WAKE-JUMP, undo in DIM-LABEL-FOLLOWS.
  AFTER 21:10 UTC: /featurescript. First core's cone point shortest lengths (14 of 12,755, docs/handoff/core.md item 4; no REQUESTS entry, ask core for the list), ONE call at a time, stop at the first refusal.
  READERS for the rest: ptclevel, dragclick (c404/gen.py; skasm needs only (a)-(e), (g)) -> ptcircle-level.json, dragclick.json. linereach c411/ana_reach.py (psui). midspan c420/ana_mid.py -> levelpar.json `midspan`.
  dimloop-*, arcmid -> dimloop.json, arcmidsplit.json (skasm). extband2 -> sketch/extpicked.json (psui). zoomreach c420/ana_menu.py -> extoveredge.json (px or sheet size). viewtop (qa P3): Projected view's parent after step 7
  (USER-FLOW-5: after ONE projected view the tool has no parent). refcard1-3 (refobs.js, refcard.js) -> drawing/refcard.json. Names from the 07:17 sign-out have an EARLIER "rc=0 1s" line that isn't a take. rc=0 isn't enough: look for ok:false.
  LESSONS: a case that may do nothing goes LAST in its take (its Ctrl+Z removes the drawing); after a handle drag the next empty click keeps the selection (click empty twice); the sketch toolbar's chamfer row is "Chamfer";
  a whole-document start needs a `tabs` list in st/starts.json (sketches45). After each: ANSWERED in REQUESTS, relay, dumps deleted by exact list; at the end leftover tabs (c410/g_left.js) and "live2 uip ..." documents.
- DONE 12-21 08:50: USER-FLOW-3 queued f0cce6e03d (hm1221-userflow3--t1/t2, t1 = t2, 482 steps; behaviours.md 'USER-FLOW-3'; relay 08:50;
  core + lead messaged, bool/skasm via relay). gen l24/c390/gen.py `[n] [name]`. Lessons: Boolean Keep tools is remembered across Booleans
  (use {checkbox,set}); Loft/Extrude flip New->Add (click New after picks); Split renames parts by list order; hide via face rclick 'Hide Part'.
  Live's Shell 1.5 on the split face errors (parity: ours should shell). st.js per-part boxes now via /api/parts/.../partid/<id>/boundingboxes.
- DONE 12-21 02:0x: FILLET-BOX-CLICK queued 355c5fc1 (hm1221-skfillet-boxclick--t1/t2, t1 = t2; psui has rest_ms in ui_script.rs). A corner click marks it pending; Enter (or an empty click)
  fillets + opens the value box (focused, '5 mm' selected); a click with the box open closes it and takes what is lit (corner → pending; line /
  empty → nothing), same at 0/50/150/350 ms rest. Runner 2026-12-21.1: canvas click `rest_ms` + `jump` (ids_before_press / ids_after_down).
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
## Moved from the handoff, 12-23 01:24
### Settled 12-22 evening (all in live/REQUESTS.md)
- COINCIDENT-N-LINES and -2 (skasm), closed: slide = the foot on line 1 of the nearest plumb start. With the far line the only plumb one ((e), coinlines-g2) that line's direction wins, drawn second or third: line 1 turned about its midpoint, slid by the plumb foot (l24/c421/erule.py, 0.0001 mm). Which direction wins: see COINCIDENT-N-LINES-3 below.
- SLOT-RIM-DRAG (skasm): Newton on |centre - Point| - r from the old centre, W = diag(1, 1/7), path doesn't matter; user's s648 exact. live/skasm/slot-rim-1222.json.
- psui: held sketch line (heldline-1222.json), DRW-CLOSED-SHEET-REF, IMAGE-LIBRARY-SEARCH (matrix-open-1222.json), DRW-EXT-OVER-EDGE's reach is in screen px (extoveredge.json `zoom`), no reference card without a configuration (refcard3), MEASURE: 1900 = the three faces added up.
- drw-insert-view-top-1to1 and the old ISO sheet takes: closed. On main: 1e67644a9a, 06d4af8368 (Keep tools), e65d1fdbd5 (ea167-trim), all named in the relay for qa.

- Closed since 22:07: DIA-ARROW-NEAR-RIM (psui/dia-arrow-1222.json), DRW-REFCARD (a) to (d) (drawing/refcard.json), PTCIRCLE-LEVEL (sketch/ptcircle-level.json), core's IMPELLER-43. ce23b55d47 (cm375, fa143) is on main and named in the relay.

### Settled since 23:04
- COINCIDENT-N-LINES-3 closed: the NEAREST plumb line's x reach decides (at least as wide as line 1 = line 1's direction, narrower = the plumb line's); 17 of 17 takes. skasm coded it (a9c7fb0c5b, not landed). Starts level with the Origin: assumed by symmetry, no take.
- HINGE-LIMIT-STEPS closed: live/skasm/hinge-limit-1222.json. 89.7217 deg is the pointer's own angle, one move further reads exactly 90; ours maps the pointer to 103.7 deg. In REQUESTS and the relay; skasm's last message still waited for it, so point it there.
- d84c041146 (hole452-chain-inch, -gap-blind-25-ok) is on main, named in the relay for psui and qa. Nothing of mine is queued to land.

