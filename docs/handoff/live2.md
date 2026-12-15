# live2 handoff (2026-12-10 22:41 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>). Lanes: see NEXT 1.

## NOW (23:58 UTC 12-14) lists/gens in /root/live2-scratch/l24 (c141 = c141-c143 gens/js/live*.json)
- NOW 12-15 00:40 (lead queue (nn)(oo)(pp)): (nn) DONE, queued d7d68a33: Show constraints OFF -> dimension at 10-44 px, ON -> none
  at 10-29 px (tile hit; port 2425ed3499 must go; lead relays to skasm). The account was ON again: run ~/tmp/live/scon.js (live-pw, KS=.. CDP=9342
  node kern/nrunpg.mjs) after sketch batches. (oo) REQUESTS (/root/onshape-research/live/REQUESTS.md, backup ~/tmp/live/REQUESTS.md.bak-1214):
  11 stale ones marked "→ live2 12-14". Open, oldest first: FEEL-DRW-CENTERLINE-GRIPS (c215: grips found, tip-out lengthens the
  overrun only (square 722->751 px, disc stays), tip-in moves the end inside the pick (->691), disc re-attaches to the corner (x 788); middle
  drag = unit l24-c215c-l4 (TAKE_TIMEOUT 3000, drawing starts ~15 min); then write the answer + land c215 probes; grip-drags take timed out, no out),
  then HOLE-TABLE-TEXT M6 tap drill text, psui 11-28 01:5x item 3 (Undo after a config switch), 05:3x/06:0x export, 18:1x folder drop,
  bool 11-28 13:20 onward (list: python filter in this turn's notes = sections with no DONE/→ live marker). (pp) next 40 oldest seeds after c212.
- DONE 23:58 (gg)(hh)(ii-mm), queue empty. (hh) c212: 40/40 ok; 2 re-recorded, queued 1028eae4 (roll-to-here: no 'Paste into sketch' when the clipboard is empty;
  show-dependencies-click-away: the panel stays open); rest recorder-only / sticky Fillet radius; qa told. (gg) c211/tm.txt: medians 0.84-1.32 s,
  nothing under ~0.76 s (ev1214-timing-*). Skasm (ii-mm) c213 probes, queued 2529220e (live.json has the answers; c213/js/sel.js CLEARS the selection,
  don't reuse). Runner 2026-12-14.7: drag end_ms (pause before release/hold), click hold_ms. Oddity: normal-view placement 29 px = no-dim zone.
- DONE 22:19 (ee)(ff)+skasm retakes queued 8c42968d (15 seeds; c205 drift: all.txt, dr.py = per-step state diff recorded vs rt/out, live.json;
  c206 flange; c207 skasm fix.py; c208/c209 probes). Oldest replayed seeds are 11-03 (dates: ~/tmp/live/rec-dates.tsv). Drift: Dimension tool
  in the default oblique view no longer takes a clicked line (no value box) -> 5 qa seeds; empty start ~5% closer -> 4 value seeds (2 qa,
  2 skasm: delete-dimension, arc-radius). 31 others: recorder-only (Sketch plane field 'ok' at step 1 was backfilled; live red).
  Flange: Extrude face pick switches New->Add (pick the sketch row, then New); pattern 6->8 leaves 2 new instances as parts. Told qa + lead.
- DONE 21:08: (bb)(cc)(dd) + core chip probes landed 1db4f5dc (c204/live.json); ue470 bottom-view probe sent to psui+core.
- DONE 18:3x: (v)(w)(x) 1575788a; (s)(t)(u) 3cc0a9cd, (t2) 7ecbff3c; psui re-records ef92a386.
- DONE 12-14 15:4x: (p)(q)(r) 8abd6fb0. DECISIONS 42ca3ca1fe: EVERY action a plain step (long press = drag {rel_px:[0,0],moves:1,hold:true}); js ONLY reads.
- DONE 12-14 14:3x 1af38a2f (c175-c180) + psui cd32d505; c166-c174 917bbff2; c160-c165 9a589f3e. put.py refuses when main's seed differs
  (PUT_OVERWRITE=1). Chains: wait on count > base (base = count BEFORE the predecessor). Recorder 12-14.1 list.submenu (DECISIONS e67545864e).
  Facts: shift-click on a dim drops geometry selection; wheel = page.mouse.wheel(0,dy); camera ease ~0.6-0.7 s; Sketch Offset = pick + Enter;
  constraints MOVE geometry; view_cube pts need Shift+7; Escape never clears a selection; c153 sessions gen.py = DIM helper.
- Parity captures: bin/featexp.mjs <lane> <did> <wid> <eid> <feature> <part> <outPrefix> <sketch>... (rollback after a feature, STEP + mass props + sketches, restores). core IS in roster.md: message it directly.
- 12-14 facts: Trim circle/arc/line-in-circle (centre point = boundary; outside end leaves a POINT; lone circle deleted);
  ellipse far part trims to the near arc (+2 COINCIDENT); near ellipse part, spline right part: hover dead -> dropped.
  Offset: typed distance ignored; circle copy always 5 mm OUTSIDE, also at real 120 ms walk/jump timing (js steps:
  hover [] right after the rim pick). r = ALWAYS Center point rectangle, g = Corner (toolbar title follows the last).
  Mates: edit with both connectors -> a face click replaces the FIRST; after removing one (chip x) the pick fills the
  gap (both on Part 1 -> error, Enter keeps the error row). Revolute w/o flip only translates (Part 2 buried, drag moves
  nothing); flipped (c141/flip.js) Part 2 stands on Part 1 and a 240 px drag rotates it -14.25 deg about the mate axis,
  one undo step. Transforms via c141/revtf.js (REST occurrences); c141/rev1.js presses a part's up face from them.
- Lead lists DONE c150-c153 (rclick menus, view anim, field keys, 4 sessions). state.camera has mmPerPixel. Lane 4 401 -> bash /root/live2-scratch/bin/relogin2.sh 4.
- Workflow: L2 gen = head of c38/genl2eu.py (to the first sc[) + seeds; L4 gen = exec first 51 lines of
  c100/gen100.py (+ H, HE, PART, B/BA, TOP, CS); menus {"do":"js","file":".../b60/js/menu2.js"} -> step['js']['items'];
  analysis ~/tmp/live/an2s.py / an4c.py, px ex21/px.py <n> a b; put cu/put.py (asserts every step ok); units
  systemd-run l24-<x>-<lane> ... ev/lane.sh <2|4> <list> (test -s the list first).
- uip/run.mjs 12-13: {"chip":i,"field":F} now hovers/clicks chip i's own row (was: the field centre = chip 0 picture,
  so c86 "chip 1" hovers were chip 0; seeds fixed to say so); {"button":"x","field":F,"index":i} = chip i's x.
- LESSON (measured c95): picking a region on a part face AFTER New switches Extrude to Add by itself; pick the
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
- Re-login after a server restart: bash /root/live2-scratch/bin/relogin2.sh <2|4>.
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
   Batch 20 QUEUED 33702724 (ef150e9f54, 06:2x 12-12): bool-subtract-two-targets, bool-union-three-parts (scene: 2 cylinders + a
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
## How to read live geometry while /featurescript answers 429
- Wires (helix, curves): GET /api/parts/d/w/e?includeWireBodies=true lists them (bodyType wire); then
  /api/partstudios/d/w/e/tessellatededges?chordTolerance=0.000001&angleTolerance=0.01&partId=<id>. bodydetails and plain
  tessellatededges leave wires out. Reader: l24/b565/js/helixrest2.js.
- Solids: bodydetails + massproperties (seed 30 pattern, live/bool/seed30-chamfer-1209/b30.js).

## Account settings
- Ticking Show constraints inside a take persists to the account: it read ON at 21:38 and was reset OFF (~/tmp/live/scon.js
  via nrunpg.mjs CDP=9342). Run scon.js after every sketch batch (ruling 76ad9cf2ae).