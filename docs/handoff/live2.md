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
- NOW 12-22 13:41. Lead's order on L4: skasm's spline repeats, the sd385 retake, the chamfer colour for psui, psui's open rows (listdrag included), then the rest. Relay = lead-scratch/relay/live2-c153-0750.md.
  TWO LANES, one queue each: units l24-pp-L4q / l24-pp-L2q run ev/laneq.sh on c420/L4.q / c420/L2.q (one name a line; the running take in *.q.now). Reorder or add under `flock c420/L<n>.q.lock`, no restart; a
  unit that ended (QUEUE EMPTY in rt/run.log) is started again with `systemd-run -q --unit l24-pp-L<n>q -E HOME=/root -E PATH=$PATH -E TAKE_TIMEOUT=5400 bash <l24>/ev/laneq.sh <n> <l24>/c420/L<n>.q`.
  L2 takes only what `ev/sticky.py <seed> 2` allows, and starts its .nstate-uip-2.json has. ev/lane.sh now runs ev/signed.sh before each take (lead 13:4x): signed out = says so in run.log, signs in once;
  still out = "PAUSED" in run.log and the relay, the take waits and nothing is lost. By hand: `CHECK_ONLY=1 bash ev/signed.sh <n> x` (rc 0 = signed in).
  L4 (order): sd385-glyph-parallel--t1/t2, hoverundo3 (chamfer), splarm4, filflip, listdrag, libsearch, closedref, viewtop, zoomreach, menurow, holeorigin, paltol, paltxt-*, refcard1-3.
  L2 (order): facetool, steep (skasm PARALLEL-STEEP, 12:52, a finished fix waits for it -> wakejump.json take "steep"), arcpaste, ptclevel a-f, dragclick t1/t2, linereach 1/2, midspan-*, dimloop-*, arcmid-a/b, extband2 (names hm1222-*, ptclevel/dragclick hm1221-*).
  AFTER 21:10 UTC: /featurescript. First core's cone point shortest lengths (14 of 12,755, docs/handoff/core.md item 4; no REQUESTS entry, ask core for the list), ONE call at a time, stop at the first refusal.
  SD385 RETAKE (lead ruling): both new takes must have PARALLEL. If so: keep the old seed with the note "PARALLEL 4 of 4 on 12-22, not in this take", land the two new ones (hm1222-sd385-glyph-parallel--t1/t2, start block),
  tell skasm to score only the new ones. If either has none: replace NOTHING, tell the lead and skasm.
  DONE today: USER-FLOW-5 queued 942084d6 (hm1222-userflow5--t1/t2, start doc-base-pin-arm, t1 = t2, 307 steps; gen c420/gen.py, compare c420/cmp12.py <name>; behaviours.md 'USER-FLOW-5'; psui replays it once on main);
  CHAIN-DRAG (sketch/chaindrag.json); HOVER-AFTER-UNDO (sketch/hoverundo.json; only the chamfer line's colour open); WAKE-JUMP leftovers (wakejump.json nearest_line); DRW-EXT-OVER-EDGE; Fillet flip arrow;
  SPLINE-ARM-DRAG-PATH SOLVED (splarmpath.json `rule`): one solve per pointer move on a new whole pixel, not the first two moves nor under 2 px; 11 of 11 drags, 5e-5 mm. MATRIX row 1 (normband) in psui/matrix-open-1222.json.
  READERS (run in l24): splarm4 (20 against 40 moves over a long way; 3 moves at 200 ms and 2 at 400 ms: is the start two moves or a time): c420/ana_splarm.py hm1222-splarm4 + c420/splsim4.py -> splarmpath.json `not_settled`, skasm. hoverundo3: c420/ana_cham.py (both lines' colours at up to 9 points)
  -> hoverundo.json chamfer, psui (told NOT to code #818898). normband, facetool, arcpaste, listdrag, closedref: c420/ana_matrix.py <name without hm1222-> (never run on real data yet); libsearch: js c420/liblist.js reads (st, onshape,
  environment, down), its second-row click is a follow-up take; all -> live/psui/matrix-open-1222.json, mark REQUESTS (psui 10:25), relay psui.
  filflip: only confirms the swapped sides; its rerun is the THIRD rc line. ptclevel, dragclick (c404/gen.py; skasm needs only (a)-(e), (g)) -> ptcircle-level.json, dragclick.json. linereach c411/ana_reach.py (psui).
  midspan c420/ana_mid.py -> levelpar.json `midspan`. dimloop-*, arcmid -> dimloop.json, arcmidsplit.json (skasm). extband2 -> sketch/extpicked.json (psui). zoomreach c420/ana_menu.py -> extoveredge.json (px or sheet size).
  viewtop (qa P3): Projected view's parent after step 7 (USER-FLOW-5: after ONE projected view the tool has no parent, a click on empty sheet places nothing). menurow, holeorigin -> drawing/menurow.json;
  paltol, paltxt-* (c420/palread.js) -> drawing/palettetext.json; refcard1-3 (refobs.js, refcard.js) -> drawing/refcard.json. Names from the 07:17 sign-out have an EARLIER "rc=0 1s" line that isn't a take. rc=0 isn't enough: look for ok:false.
  LESSONS: a case that may do nothing goes LAST in its take (its Ctrl+Z removes the drawing); after a handle drag the next empty click keeps the selection (click empty twice); the sketch toolbar's chamfer row is "Chamfer";
  recorder fixed 12-22 (run.mjs ASMEID): whole-document assembly takes now read mates by REST, so renamed mates stay. After each: ANSWERED in REQUESTS, relay, dumps deleted by exact list; leftover tabs: c410/g_left.js.
- DONE 12-21 08:50: USER-FLOW-3 queued f0cce6e03d (hm1221-userflow3--t1/t2, t1 = t2, 482 steps; behaviours.md 'USER-FLOW-3'; relay 08:50;
  core + lead messaged, bool/skasm via relay). gen l24/c390/gen.py `[n] [name]`. Lessons: Boolean Keep tools is remembered across Booleans
  (use {checkbox,set}); Loft/Extrude flip New->Add (click New after picks); Split renames parts by list order; hide via face rclick 'Hide Part'.
  Live's Shell 1.5 on the split face errors (parity: ours should shell). st.js per-part boxes now via /api/parts/.../partid/<id>/boundingboxes.
- DONE 12-21 08:13: SKFILLET-BOX-CORNERS (psui) queued 183e34e055 (hm1221-skfillet-boxcorners--t1/t2; live/sketch/skfillet-box-corners.json;
  REQUESTS ANSWERED; psui messaged). l24/c392: gen.py, box.js (focused input + ancestors' rects), ana.py.
- DONE 12-21 04:4x: USER-FLOW-2 landed f2325a0e8b (hm1221-userflow2--t1/t2; behaviours.md 'USER-FLOW-2'). Dumps deleted 08:13.
  Cleanup 12-21: scratch 11 -> 4.2 GB.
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