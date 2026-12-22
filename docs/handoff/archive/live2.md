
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
