# Core modelling (agent "core"): current state
RESUME HERE (12-08 22:19 UTC). QUEUED: a6174d40 (core-p0, P0 batch 1), cfb8e559 (core-mac f61ea0dcc0, Fillet 3
 tight-box cache; T1s green; lead has the Mac numbers). LEAD P0 BATCH 2 (user, agent API 0.4.91), BEFORE edge_in_face;
 e2e each, TICKETS rows, land, QUEUED shas to the lead; skasm owns crates/cli core_tools.rs / mcp_instructions.md
 (arg names, tool exposure): coordinate there.
 (2) "variable_create with deg makes LENGTH" = batch-1 (9) in a6174d40; nothing more unless it isn't.
 (7) extrude into a chosen body needed defaultScope:false set by hand: a given booleanScope implies defaultScope false
     (as picking a part in the dialog's Merge scope). ops feature.rs dialog_logic / values apply; e2e.
 (8) Mirror and pattern needed fullFeaturePattern: find the param the user had to set, make the op default/infer it as
     the dialog does (or the error names it in live's words).
 (9) "the instance function needs a feature: argument": find it (pattern/mirror instanceFunction ids `feature:…`, or a
     configured instance), make it work as the dialog does or error naming the param.
 (Batch 1, for reference:) P0s (1)(3)(4)(5)(9) DONE: QUEUED a6174d40 (core-p0 3f6df835fe; ops e2e x5 + TICKETS
 section "lead 12-08 20:59"; full ops binary green): Remove-misses `hint` {param params.oppositeDirection} (bool's
 3e95eb8c37 `warning` will reuse `hint`, lead), Face pattern from entities/faces (pattern_kind), feature_edit resolves a
 shared name by its params (edit_target; duplicate_feature_names test updated), Revolve auto-Add = live std (no change),
 variable kind of value (kind_of_value). Failed land: fix forward from core-p0.
 FILLET 3: core-mac branch core-f3e f61ea0dcc0 = tight-box cache ONLY (the corner wedge was dropped: box round run-ons
 changed impeller Fillet 29 topology, box round rounds made Fillet 3 fail: finite walls don't divide a big box).
 Gate t10: parity = base, Mac 896-916 vs 928-1037 ms. T1s running (model-core --lib blend, model --test all fillet,
 logs core-scratch/f3t1*.log); then land.sh from core-mac, report.
 NEXT: brep edge_in_face speedup (cached polyline per pcurve / NurbsCurve::at only near a hit) under bool's
 gate.sh <sha> (every corpus + parity56 at 0 OCCT differences), diff to bool for a read before land; OCCT sections
 alone (DECISIONS bc28aca0a2). Ball Cut replay: core-scratch/f3-site-replay.patch (143 ms/Cut).
 THEN: UE470 replays on green ff8300649 (core-scratch/uip/b470g.sh -> uip/outg; rows.py reads uip/out: point it at
 outg), real diffs to owners; qa P2 UE470-HOLE-DEPTH-FROM-VERTEX (s121 vertex (0,5,15): live "15 mm", ours 12; may
 follow skasm's s25 plane pick); fl221 box-in-Fillet-dialog.
 Repro driver for ops via MCP: core-scratch/p0/mcp.py (M()(tool, **args) on /root/green/noshape mcp).
EARLIER (12-08 19:45 UTC). LANDED today: 5228bc8d55 (Fillet 3 corner cells, Mac 1076 -> 984), 3d9f817a2d (spf),
   eb752053e7, 35c14fbf4c + bc7813657f, dc28c045ef (Up to next partial). QUEUED: 4947124b (core-mac core-f3d:
   shapes_touch mesh cache; Mac means 1177 -> 1130), 6e409ca5 (core-spf core-b472 b8384ab1be: B472 rim blend; reported),
   f2491922 (core-hd core-qa1208 472794b0bb: qa 3176e7fe6c rows). Failed land: fix forward from the same worktree.
 LEAD RULE 12-08 18:4x: grep -n + sed <= 60 lines only; never whole files, diffs or logs.
 QA 3176e7fe6c (472794b0bb, NOT YET REPORTED to the lead when it lands: <=5 lines):
   (1) ms463 s44: part_studio/mod.rs row tooltip keeps "\n1 missing selection" with the dialog open (feedback row).
   (2) no-reapply pattern: pattern.rs manifold_kept -> SWITCH_TO_PER_INSTANCE (kernel_robustness feature_pattern).
   (3) ut460-vertex: behaviors.rs origin_under: an Edge/Face pick within ORIGIN_COVER_PX of the origin on a part with a
       corner there, nothing in front -> the Origin (sketch_ui_tests a_part_corner_at_the_origin...).
   (4) mf109: OCCT Defeaturing hands the part back UNCHANGED (AlertUnableToRemoveTheFeature) for the R2 round along the
       spline wall's top edge. kernel ops.rs delete_faces: unchanged result (faces + volume) -> rounds.rs fill_rounds:
       box round the rounds split by the faces beside them (planes extended, an Extrusion's section re-swept: OCCT
       fails plane x extended extrusion) + the rounds; cells outside the solid and behind every face fused, unify,
       merge_on_surfaces for the curved ones; needs one valid solid with faces - rounds. ops e2e modify_fillet_takes_a_
       spline_fillets_radius: Ok at 2 mm, 1 mm 28354.08 (live 28354.0797). kernel 680 + model fillet/delete green.
 NEXT Fillet 3: bool_named_with, corner split reuse, ball_tools (each lands alone, Mac release numbers). The 180 ms
   bool_named_with is blend_section.rs ~2272 (rolling balls' Cut then Fuse of all tools, tools_touch). Mac prof t4
   (core-scratch/prof-t4.out): op_split 226 ms/12, op_boolean 226/3 (boolean.rust.brep 196/11, sections_ahead 67/11),
   bounding_box 217/200 (box.tighten 52/45), shapes_touch_meshed 89/17, face_project_point_near 86/4080, min_distance
   77/46, classify_point 73/98. Work in core-mac (at 4947124b, rebase after it lands).
 UE470 (lead 12-08 19:4x): NO reapply-rule change. psui's replay on today's tree flips the camera below at s78 like
   live and matches to s81 (first diff s81: skasm's 416cd82bdf, on main). Between Fillet 3 steps: rerun the ue470
   replays (core-scratch/uip/b470.sh, rows.py) on the newest green, send the real remaining diffs to their owners.
   Live's s132 numbers (live/core/ue470-s132-1208/index.md): Remove 5 mm off the BOTTOM 35792.18 -> 23861.4558, Fillet
   21398.1689, Chamfer 21363.8529, Linear pattern 1 + Mirror 1 INFO 21363.8529. core-uip: an UNCOMMITTED trace line.
 FILLET 3 SPEED (lead: 200 ms target, no re-scope; each step lands alone; gate core-mac/.par.sh base|tag on vibex8
   (4 blend docs, diff features-match lines) + Mac A/B (.f3mac.sh build|ab|prof; one script: core-scratch/f3gate.sh).
   After eca06720 (Mac release): rolling_balls ~1007 ms: closed_run_on ~548 (corners 182: per corner split 34 +
   classify 12 + cut 25; touches ~28 per run-on x4; splits ~145), bool_named_with ~180, ball_tools 47.
   Kernel profile (.f3mac.sh prof): op_split 229, shapes_touch 178 (17 calls), bounding_box 160 (200 calls, tight),
   classify_point 80, min_distance 79, face_project_point_near 77 (4080 calls), reface_on 50.
   shapes_touch timers (core-scratch/f3-touch-timers.patch): the slow calls are MESHING (10-18 ms, then 0 exact);
   caching body-face meshes saves <= ~70 ms over 4 run-ons. LEAD 12-08 17:3x ORDER: mesh cache for shapes_touch NOW,
   then bool_named_with, corner split reuse, ball_tools; each lands alone with Mac release numbers. Seed 18 single-
   region take: lead passed to bool (not ours). Cut list sent to lead 12-08 17:0x: touches, then
   bool_named_with, corner split+cut reuse, ball_tools; reface after. Untracked helpers .f3mac.sh/.par.sh: never commit.
 ec116-reedit-swap s22: likely psui (told lead). fl221-two-edges-drag s20: live ANSWERED 12-08 (REQUESTS core 08:01): with the Fillet dialog open NO box adds anything
   (5x4 / 20x16 px, either direction, R 2 or 0.1; outline drawn while held); no dialog: 5x4 R->L box takes 3 faces + an edge.
 HOSTS: vibex8 builds; Mac (ymini2) release CLI A/Bs via rb.sh from core-mac.
 #29 (parked): third-face bound = current code; ACUT=tool+NOCUT 47 faces with only A's 0.9267 run-on cap; B wedge
   past the ball (BEND -0.1/-0.2) exposes B's cap (53/55); RUN 0+BEND 0 split fails.
 Older state: archive/core.md. Scratch state: core-scratch/ha/STATE.md (latest section wins).
 LANDED 12-07: e3cc30d0, 03acccf8, 95cd5180, 5d0457b4, c2c49f04, 4b8c8501a6, 7a44fa1555, 822da028, 2ee50fd54a,
   8cba081cca, 9a553ee295 (Mac redo test: Ctrl+Y), 5952b6eeda, 0d105fc9cf (pipe Loft), 5750f0a4d2 (workshop-loft).
 (now 0bf858fd) d73bd3258f ENCLOSE 1 few-pole loft faces (loft_guided.cpp fit at 0.1*tol): release
   4419 -> 1111 ms, workshop-loft 18/18, kernel loft tests 56 ok. Lead ruled (b): stop Enclose here. After it lands:
   remove core-pl + vibex9/vibex8 ~/agents/core-pl (vibex8: release target) -- but core-pl now also holds the
   uncommitted FILLET GUARD below: commit it first (or move it).
 QUEUED 68a9b7a6 (core-hx, 18:55; whole part-studio-ui lib green on the Mac, 1028 ok): f4c30c25 HELIX-439 +
   c3b8b7db90 zero-size box takes nothing (pl230/sh225) + 61cd5be75f ax227 cp227/rv223 (before_edge_under: nearest
   SHOWN edge). After it lands: remove core-hx's host copies.
   - mc232-face-twice/-face-then-vertex (ax227 rest): ours infers an empty Select owner entity (refgeom.rs ~380);
     std V285+ verifyNonemptyQuery errors. Risk for saved docs: run mate-connector tests + asm parity docs first.
 NEXT: FILLET SPEED list (item S below), biggest comparable gap first (lead 12-07: Flansch first, bool stays in
   crates/brep/src/boolean.rs). Flansch, Ansaugflansch, Fillet 4, Delete face 2 come after the impeller's FIRST
   DIFFERENCE #29 "Fillet Stevenrohr zum Halter" (ours 45/123/79, live 39/107/69; 4959 ms profiled, live 54), so #29
   first. Findings 18:20 (dumps vibex8 ~/tmp/core/fild; fillet-1/-2 = #29: 4 edges 75 76 78 79, r 2 mm; probes
   core-scratch/fil/edges.cpp, fl.cpp, built in vibex8 ~/tmp/core with -Wl,--start-group of the static TK libs):
   - OCCT crash guard (run_guarded around build_fillet_bounded) QUEUED 37d7699b with Enclose 1 (core-pl, kernel tests
     680 green). OCCT can't do #29 anyway; the Rust ball path (blend_section.rs ball_tools, with_concave_balls) does.
   - Chain 78-79-75-76, all CONCAVE, r 2. Edges 78/76 (5.74 mm) between JfC (Fillet 3's tube round, surface along x)
     and JfO (chamfer spline); 79/75 (0.36 mm) between JfC and plane x=5 (JfW). V corners at (5, +-0.279, -44.12).
   - Live (live/core/fillet29-1207/f29.json, f28.json, FS capture): 4 faces. A = round of 79 (JhG 2.708) runs on past
     the corner along the plane, bounded by JfC contact up to P_C (7,0.634,-44.544) = the three-face ball's JfC contact
     (ball centre (7,2.317,-43.463)), by JfO (Jhd) and by crease JhJ with B. B = round of 78 (JhC 8.919) runs to P_C;
     crease JhJ (5.026,1.141,-42.655)->(5.752,0.519,-43.750)->(7,0.634,-44.544). B's free end on Jhm (JhR).
   - Ours 45: per side A 2.313, B 8.576 + 2 planes 0.203/0.386 lying ON live's crease (= our cut planes: B "whole" to
     centre-0.1r + V wedge; A cut by JfO's leaned tangent plane), + 2 Fillet 3 slivers 0.021 at the free ends
     ("ball concave: free end ... kept behind face 23"; live trims Fillet 3's face at x 0.704 instead).
   - Probe (uncommitted, core-pl): blend_section tests::ball_probe (NOSHAPE_BALL_PROBE=fild/fillet-1.brep, EDGES
     75,76,78,79, R 0.002) + temp env switches in ball_tools' V-corner code (NOSHAPE_V_NOCUT/NOWEDGE/FACECUT/FRONT/
     AEND=<x r>/BEND=<x r>); run core-scratch/fil/probev.sh via rb.sh vibex8. Reproduces ours (47 faces with slivers).
     Tried: NOCUT -> A's run-on cap exposed (0.93 plane); JfO face cut: A never crosses JfO; AEND 0/+-0.1 with BEND
     0.1/0/-0.05/-0.1: always a 0.2-0.9 plane left or slivers. Not yet found. NEXT: dump the tools (probe writes
     fillet-1.brep.tool<i>.brep, made.brep) and look at which tool face each plane is; likely B must reach P_C exactly
     AND A be cut by B's own blend surface (A minus outside-of-B past the crease), not by a plane. Remove the env
     switches and the DIST trace in crates/kernel/src/props.rs (temp backtrace for Fillet 3's 133 min_distance calls)
     before any commit.
   - 12-07 23:xx: NOSHAPE_V_RUN=<radii past the three-face ball> (run-on length, default 0.25) with NOCUT+NOWEDGE
     and with MUTUAL (each round kept behind the other's ball face): always 47 faces; the 0.9267 mm2 plane is edge
     79's (A's) run-on END CAP (tool face 3, area = the ball section 0.9998) and only moves with the length (RUN 1:
     z -45.85, 1.5: -46.61; 2.5 panics at blend_section.rs:6850). So A's run-on over the EXTENDED JfC/JfW never gets
     buried: something must bound it. Live's A has edge Jhd on JfO although A never crosses JfO (FACECUT): likely past
     the three-face ball live's A rolls on JfW + JfO (support switch), not JfC. NEXT: check live's A surface near Jhd
     (f29.json: is Jhd a contact line, A's radius there 2 mm to JfO?), then build A's run-on with JfO as the second
     support past the ball. Script ~/tmp/core/probev2.sh on vibex8 (run via rb.sh: bash /home/ngyekta/tmp/core/...).
     CORRECTION from f29.json result[18] (A = JhG, 2.708): A spans only y 0..1.37, x 5..7, z -41.68..-44.54; its
     edges: JhV seam with A' at y=0, Jhh contact on plane x=5 (Jhi) up to (5,1.369,-42.426), Jhd 0.32 mm on Jha
     (8.0 mm2, not a fillet) to the crease start (5.026,1.141,-42.655), crease JhJ with B (JhC) to P_C
     (7,0.634,-44.544), JhZ on JhS (x=7) back to (7,0,-43.902). So live's A does NOT run on past P_C; our A run-on
     cap sits at z -45.85 (beyond live's A, where B is: probe pt (3.696,0.93,-45.241) lies on B) = A must end at
     the crease with B everywhere; MUTUAL's B ball face (extended 3r) doesn't reach the cap. Try: A's run-on kept
     inside B's run-on's complement using B's whole run-on SOLID (cut A by B's tool, then union), not a face.
     12-07 late: NOSHAPE_V_MUTUAL+NOSHAPE_V_COMMON (new switch: wedge = common(ran A, ran B) fused, own tools kept):
     54 faces, worse; the crease points come out ON B (good) but A's 0.9267 cap SURVIVES the common = it lies inside
     B's run-on too: B's run-on overshoots there (the region past live's crease toward z -45.8 is in both run-ons
     and in the air). So the fix is in what bounds BOTH run-ons past the three-face ball (the third face of each:
     JfW for B, JfO/Jha for A, as solids' half-spaces), not mutual cuts. probev3.sh on vibex8. All V_* switches +
     props.rs DIST trace are uncommitted in core-pl: strip before any commit.
   - Then: impeller Fillet 3 1330/100 (min_distance x133 1.0 s, bounding_box x192, op_split x12 0.45 s; perf dwarf
     failed, use NOSHAPE_DIST_TRACE run of core-scratch/fil/f3perf.sh-like rollback), Chamfer
     Stevenrohr Halterung 142/15, knifehandle Fillet 3 365/11.
 FILLET-DRAG-221 (qa TICKETS 4f42145c62, P2, queued after the fillet speed work): live behaviours "Depth batch 221":
   a drag from the edge point grabs the Fillet handle; Conic drives nonCircularRadius (5 mm -> 0.024 mm for 3 mm out).
   Ours (manipulators.rs ~650 "fillet" arrow, grab at the tip base+dir*len): Conic's tip sits 5*ratio mm out, so the
   drag from the edge misses it (fl221-conic-drag s20 Radius stays 5 mm). fl221-two-edges-drag: the handle is on the
   LAST edge (std), a drag from the first edge's midpoint must do nothing; ours adds "Face of Extrude 1" on release
   (a box select in the dialog taking a face? live's L->R box in Fillet adds nothing; check the drag direction).
 LATER (lead 12-07, ruled (b)): ENCLOSE sewn-sheets path: sew the sheets (BRepBuilderAPI_Sewing) into ONE MakerVolume
   argument, other args (the plane) separate: 26 ms vs 1.9 s, same volume (probe core-scratch/enc/ph.cpp SEW=1e-5
   ONE=1). Only sound when sheets meet only on sewn edges: check per sheet pair that tight boxes are separated by an
   axis plane (A.max[k] <= B.min[k] + tol) and each sheet's contact with that plane is its sewn edges (fits mirrored
   halves); else the full path. Probes: fp.cpp (per face pair), fe.cpp (per edge), ef1.cpp, ed.cpp. GlueShift drops
   FF only (unsafe). EF cost = pave blocks at the shared apex vs every foreign face; BOPs serial (BOOL-THREAD-CRASH).
 NEXT after fillets: qa CASCADE-438 leftovers (TICKETS aedef0d801, suites/uipv-ce438-1207): ce438-two-level-cascade
   s37 tooltip "2 missing selections" live vs "1" ours; ce438-sketch-plane-repick s26 Sketch 2 reopened after its
   plane's feature is deleted shows its circle in live, none in ours. Then ASM-MATE-DRAG-433 (lead may route), Loft
   group (opt-loft-continuity F11, transform F104, pipe middle node).
 MANUALBLEND-BOUNDARY1 VERIFIED (qa re-saved corpus). KNIFEHANDLE-FILLET1-ERROR CLOSED (dup of parked trimmed round).
 FILL 5 PARKED (lofts-projected F35; STATE 06:15): our G0 fill is fair_g1_fill (features.cpp ~15468), not OCCT's plate.
   Grid refinement converges Fill 5 to 1526.254 (would pass) but moves ws/ie/bdn away from live; live's fill functional
   (plane choice, energy domain) is unknown: ours is 1-5% off on ws/ie. Asked live fill5-info-1207 (the INFO text).
 BRIDGING PARKED: variant S probe: h00/h11 match; magnitude has no effect in ours (h12 = h11, live +29 mm²); curvature
   held as tangent (h22/h21/h0c 9 mm² short). Live h12 moves only the interior u-rows by (2/3)·L·v²(v−1); the fade in u
   is open -> asked live bsurf-mag-1207. Scripts core-scratch/bsg2/h12b.py.
 ROUTING PARKED (STATE 06:5x): live's target fit lives in the 2n-pole space (base knots + one knot 1/3 into each span
   after the first; that knot DOES carry a 3rd-derivative jump: dof = points + one derivative per point). Its rule is
   still unknown: constrained minima (bending, jerk, speed, pole distance, elastica), Gauss-Newton min-norm paths and
   tension families all miss by 4-20 mm (core-scratch/sw/rt4-rt8.py). FIT_SPLINE_LENGTH_NO_LINE / _NO_DOF not done.
 QUEUED dafb21be (core-lf3, off main, alone): singularities Loft 3 Match tangent holds the face it leaves
   (kernel loft_to_point start_faces; 3377.83 -> 3455.36, live 3459.51; Match curvature applied as Match tangent with a
   warning); has_fading_crease samples the edge ends (Thicken - Successful 32 s -> 328 ms; split still matches). Kernel
   674 / model-core 154 / model 780 green. workshop-loft F13: needs corner matching in loft_guided_open (first profile 3
   edges, others 1) + point profiles with >2 profiles.
 FEATURE-ERRORS-223-232 (qa TICKETS 3dc6170cc7, P2) IN FLIGHT in core-fe (branch core-fe-1207, uncommitted; tests
   core-scratch/sw/fe1.sh -> run57 were building on vibex9 with an older sync: RERUN after touching the files):
   - mi228-vertex-plane: kind_matches: a plane field (PLANAR_FACE|PLANE) takes no point as an implicit mate connector
     (as axis fields); test in behaviors.rs face_fields_take_no_edges.
   - pl230-drag-from-face/-through, sh225-drag-escape/-thickness: viewport box_ids rounds the corners (a vertical drag's
     ends differ by float noise -> a 1 px crossing column picked edges/faces); test an_up_and_down_drag_boxes_nothing.
   - lf360-preselect: preselect() fills Loft's solid Profiles (DRIVEN_QUERY + COLLAPSE_ARRAY_ITEMS + INITIAL_FOCUS) an
     item per entity. lf360-sketch-row: a sketch row clicked into a driven array is ONE item (toggle_driven_item takes a
     Vec) and picks_label reads "Faces of Sketch N".
   - mc232-preselect: Mate connector takes no preselection and clears the selection (as Tag Form).
   Open: bo229-subtract-same (Onshape refuses a Subtract whose targets hold a tool, BOOLEAN_INVALID; text asked live
   REQUESTS boolean-same-1207); cp227/rv223-axis-twice, mc232-face-twice/-then-vertex (second click probably hits the
   preview's coincident edge, ignored by made_by in pick(); needs an app replay); mc232-undo-in-dialog (live keeps
   undo=true after Ctrl+Z in the dialog); es233-loft3-click-3 (replay path; afe5d33d);
   lp226-flip ours OK one step late (timing); rt402 = routing target (parked).
 NEXT: the Loft group (workshop-singularities, workshop-pipe Loft 600.16 vs 596.66, opt-loft-continuity, workshop-loft
   "Loft guides with more than two profiles", transform-loft). Fillet 1 release timing (ticket only if >=100 ms and
   >=2x live 4.9 s) at the next release build.
 PARITY-49 singles 12-07 03:xx: britatap and valve-config now match to the end. WRAP PARKED (Wrap 1's 6 extra planes are
   OCCT thicken walls along italic strokes, flat within 0.2 um; radial edges lines vs live B-splines). BRIDGING PARKED:
   live's held-boundary rule decoded for one side (STATE "after compaction 7"); two held sides asked (REQUESTS
   bsurf-held2-1207); WIP core-scratch/bsg2/g2-quintic-wip.patch (not better). britatap Fillet 1 15.97 s in a dev run on
   vibex9 (ticket said 4.9 s): check in release.
 PARKED 12-07: genesis-trunk-hanger 3.7 (concave_first leaves the concave rounds' end sections at mixed-convexity corners
   as 6 planes, convex pass adds 8: live 69 faces, ours 83; needs a mixed-corner vertex blend); impeller-loft F29 (+6
   sliver faces where the 4 rounds meet); lofts-projected Offset curve 1 (live 3 curves); edit curve / fit spline
   approximations; constrained surface (skasm).
 QUEUED (watch; fix forward on fail):
   5d0457b4 (core-iso, folds 2f39031d/1112ad85; + a twisted sweep's tol0 size*1e-7: c2-opt-sweep-twist-scale
     5 -> 6/7): Isoparametric curve = the face's UIso/VIso; Isocline runs along one surface
     parameter = that iso edge (c2-cov-isoparametric-curve matches to the end; isocline-query-tag next: F13 Composite
     part); + an Add fill joins only surfaces one of its edges lies on (3 interior samples per edge: a closed edge's
     midpoint sat on a vertex Surface 1 touches). projected-curve-enclose 7 -> 8/11 (next Enclose 1 vol 1.4e-6 rel);
     18-doc ADD A/B (core-scratch/fill/add-ab.sh) no other change.
   6b664bc3 (core-er, er387): an unresolved sketch plane goes to ev.refused (1 missing selection), err_at sketchPlane;
     replaces f3865696 (its regen/mod.rs `own` dropped flats'/in-context/derived refs, reverted). Model tests 774 ok.
 NOW (lead 12-06 23:xx): PARITY-49: parity index 140/189; list each non-matching doc's first differing feature from qa's
   run 1205-0608-30e3d19d, group by feature type, report, then take core-area ones by docs moved (Booleans to bool).
   Ranking (core-scratch/p49/groups.md): tail fin 4, Loft 6, iso curve types 2, Fill 3, Sweep 4, Fillet 4, singles.
   TAIL FIN PARKED: exact rolling-ball contact on our fillet input at y=254 = 33.940739394 = live (probe
   core-scratch/fin/fb2.cpp); OCCT ChFi3d's stripe end gives 33.940348 at any SetParams/scale (it walks the real
   surface), and that explains ~0.006 of the 0.043 mm² gap. Dump vibex9 ~/tmp/core/fin/d/fillet-0.
   FILL G0 (workshop-fill 5.15%, intro-examples 3.84% short): neither plate nor Coons styles give live's area; asked
   live for the surfaces (REQUESTS fill-g0-1207).
   SWEEP group: workshop-sweep and manualblend match to the end. twist-scale Sweep 2 (2 turns, scale 0.5): ours 2100.000036
     = exact for a linear scale (3600*int (1-t/2)^2); live 2097.84 (int s^2 = 0.58273): live's scale law unknown, parked.
     cpcurves Sweep 5 (THIN ADD to Main pipe) PARKED: live splits the inner r16 circle at the pipe/sweep junction into
     44.3 + 56.2 mm arcs (vertices at 0 and -158.7 deg about +y in x=-18.72); ours one ring. Likely Parasolid's B-spline
     thicken offset crossing the pipe's exact circle. Probe core-scratch/sw/cpc.py.
   FILLET group (core-scratch/ha/STATE.md "pre-compaction 6" has the numbers): hunting-knife Fillet 8 PARKED (live one
     ring face, loft-side rail in 6 edges at the profile's joints; ours two half faces). body-draft-naming Fillet 2 = the
     corner patch only (fill_pinched_corner's Fill, 121.214 vs 121.947) -> Fill algorithm, added to REQUESTS fill-g0-1207.
     genesis-trunk-hanger 3.7 (CONIC): 14 extra small planar faces from 3.7 at the 3-round corners (debug sw/gd.sh); next.
     impeller-loft F29 not looked at.
 INTRO-SIMPLE: the 0.2% left is LOFT-FIT's k (live 0.66624 vs chord 0.655), parked below.
 ROUTING-TARGET-LENGTH: live's 6-pole rule not found (core-scratch/rt/c1-c8.py); landed version is exact on length but
   7/20/35 mm off live's shape at 100/120/150 mm. Waiting on REQUESTS routing-target2-1206.
 LOFT-FIT v-parameter PARKED: live = natural cubic in v, vKnots [0x4, k, 1x4]; no chord/area/energy/arc-length rule
   fits all of loft-vparam2-1206 (scripts core-scratch/lv/*.py).
 PARKED: live = natural cubic in v, vKnots [0x4, k, 1x4]; k = centroid chord for coplanar shifts
   (c10, c40), pointwise chord for coaxial circles (bulge3), but tilted/offset profiles (t10..t80, y25/y100, half) fit no
   chord/area/energy rule tried (data live/core/loft-vparam2-1206, scripts core-scratch/lv/*.py). cf-surface-pattern
   0.49687 vs ours 0.5003.
 NEXT: after PARITY-49: mutualtrim F16 Mutual trim 1 (4 faces vs 3); then the parked list below.
 PARKED: Halter F29 (V corners need native blend faces, 21dea6b448); knifehandle trimmed round (core-kh e6d7c5a270);
   Fillet tool-build speed; native blend faces (core-nb c97b35a5b9); MOVE-FACE-ROTATE-100-NO-ERROR; P3
   REVOLVE-SURFACE-REMEMBERED, TAG-PURPOSE-REMEMBERED; SPEED-CHAMFER-TANGENT-ARC (bool fast path candidate).
 LOCAL REPLAY: core-scratch/uip/run1.sh /root/green/noshape <scenarios> (Xvfb :133, out core-scratch/uip/out).
 Background runs: timeout 7200000; log to a file, never pipe cargo through grep|head (OCCT warnings, SIGPIPE).
 HANDOFF RULE: handoffs land alone, docs-only, from worktree core-hd.
## P0s (lead 11-26; block v0.4.72)
- LEAD 22:1x ORDER: (1) Move face 1 repeated booleans try skipped; (2) sliver rule; land; (3) screws Move face 3.
- **ZUM HALTER CORNER: PARKED (lead 11-27 07:4x; Error as in 0.4.72 and main): native-blend-faces candidate.** WIP
  core-scratch/imp/crease-turn-wip3.patch (notes core-scratch/imp/corner-notes.md; the full STATE text in the archive):
  crease junctions, both crease edges untrimmed, >= 32 stations at creases (0.06 um on the bevel), fuzzy Fuse retry
  (unsafe alone: fuzzy fuses returned valid shapes that lost the body). The crease TURNS break every Boolean.
- **LEAD 11-26 08:0x: blend FAILURES first (ranked by documents hit), native blend faces only planned, then skasm's
  sweep items.** Impeller's 1432 ms final cut handed to bool (08:0x; vibex7 ~/agents/core-keep/imp-bool/ed1c251b6b5acedd).
  Ranking (gate cache vibex7 ~/agents/bool-gate/cache/9ad08dd0740c5c08-5839ab362e0e-suite.tsv = main + merge, 200 docs;
  qa gaps-1125 models-report.json): each failure hits ONE document; order = own first difference first:
  (1) DONE (6ea74721): c2-surfaces-lofts-projected Face blend 2/3 (9 -> 18/45); next diff #18 Sweep 2 (sweep item);
  (2) c2-body-draft-naming Fillet 2: LANDED 281ced578; Fill 1 DONE 1916587c4 (above). Old notes: live's corner is 3-sided
  (A (50.634,14.575,63.877), B (50.634,21.818,71.12), C (59.634,23.575,62.12)): the middle round (along Fillet 1's
  end curve on the right face, setback 9 > its 5.2 radius) PINCHES to C, where the neighbours' contact lines meet;
  BC / CA lie on the neighbours' extrusions (live's mid points: x,z (resp. x,y) on their profiles, the third
  coordinate linear). Ours clips at 0.9 rho: 4-sided corner + 0.17 mm2 sliver + a crease to C. TRIED 11-26 (patch
  core-scratch/pinch-probe.patch): middle sections pinched to C (pinch_point = neighbours' contact lines' closest
  point; exact C) -> loft valid but tolerance 0.12 mm at the apex, every cut order open/invalid; fuzzy 1e-5 cut =
  live's 12/27/17, 38249.2 (live 38239.5) but tol 0.12 mm; a hair off C: open, or 1.3 s and Fill 1 still fails.
  => needs the corner as its own face (native blend face work). Doc's first diff: Fillet 1's edge kinds (live 'other').
  (3) c2-cov2-face-blend-partial-fillet: QUEUED f8890c9d (Fillet 3 OK; left FB1/FB3/asym volumes = live's fits, not
  targets; F3 17 faces vs 16: sliver at the curve/top-edge joint). T2 std_oracle boolean/loft/transform fail on error
  texts ("Cannot resolve entities." / guides Info), not blends: check on main. Probes vibex7 ~/tmp/core/fb (pf.sh, qp.sh).
  (4) asm-scissor-lift studios (BLEND-FAILS b-d below); after upstream fixes: genesis #72, impeller Stevenrohr #29.
- **NATIVE BLEND FACES PLAN (for the lead's later decision)**: scope: section_blend's rolling-ball path (blend_section.rs
  ball_tools -> 35-section loft tools -> closed_run_on splits -> Boolean with the body) replaced by the blend face
  itself: a B-spline surface fitted to the ball sections (contact curves exact on the supports), trimmed at the
  contacts, sewn into the body with the supports trimmed there (no tool solid, no split, no Boolean). Removes: the
  final body Boolean (impeller 1.43 s OCCT, knifehandle 0.4-0.67 s), the run-on splits (impeller ~1 s, knifehandle
  ~0.3 s), tight boxes/distances of run-ons (impeller ~1.7 s summed). Cases: conic and circular rolling-ball rounds
  OCCT declines (impeller Fillet 3 5.1 s vs live ~0.1; knifehandle Fillets 1-3 ~1.1-4.5 s vs live 0.01-0.1).
  Risk: trimming the supports at a fitted face's contacts when the run-on ends on free-form faces (the cases
  closed_run_on handles now: walls, corners, ties) and validity of the sewn shell; the section path stays as the
  fallback. Size: ~1-2 weeks; confirm per-phase timings first (NOSHAPE_KERNEL_PROFILE; gdb kit ~/tmp/core/spd/w/i).
- **QUEUE**: blend failures (ranking above), then skasm's sweep items.
- **then skasm's sweep items (1124-2341, 11-25 16:2x)**: (1) Tail Fin Up-to-vertex depth 67.880676 vs live 67.881480
  (c2-surf-intro-boundary/fill/mutualtrim/ruled; -offset's Offset area): Derived 1 car body's tail vertex x 33.940348 vs
  33.940739; doc vibex6 ~/tmp/skasm/fin/c2-surf-intro-fill.noshape. PARKED 21:0x: it is the source's Fillet 1 (R 0.6 in,
  edge Jdh, ends on the y=254 end face): ours +33.940348 / -33.940329 (live +-33.940739); Loft 4's edge end matches live
  (50.517295). Every build is invalid, retries (1-1e-7..1e-5) too: the kept one is repaired() of the full radius; ChFi3d
  10x tighter SetParams gives the same vertex: OCCT's stripe end on the face, not the walk. Probes ~/tmp/core/fin f2-f4.py. (2) c2-surf-intro-simple Loft
  1: 1 face, live 4 (4-segment profiles). (3) c2-wrap-text-cylinders Wrap keeps lines (86 line; live 6 line/270 other).
  (2) 11-26 02:0x: ours 1/8/8 faces/edges/vertices, area 19194.80 vs live 4/12/8 19485.60 (live one face per
  profile segment: 5922/3910/5492/4161 mm²): our profiles do have 4 segments (8 vertices), the loft makes one face
  through them (kernel ops.rs loft -> features.cpp ThruSections; look for where wire profiles' edges become one
  section curve). Saved doc vibex7 ~/tmp/core/si. (4) c2-hunting-knife Revolve 1 18 vs 19 vertices: shown_topology (common.cpp) shows no vertex on the closed ring the
  sphere cuts in the loft tip; live likely one at the loft's seam (y=0). Doc vibex8 ~/tmp/bool/knife.noshape.
## Waiting on others
- c2-config-parts-standoffs Revolve 1 (13/32): Sketch 3 solved 4 x 22 mm, chamfers on the axis side; live 3 x 24 (Length),
  outer corners chamfered (sketches.json). Already in skasm's handoff (translator takes Sketch 3 back). Variables OK.
- **c2-sm-rocker-enclosure-body 15/28 (stable now):** Extrude 6's pocket is ~2 mm off live's and differently shaped
  (top face 89.76 vs live 66.95 mm²) because Sketch 6 isn't translated as live: its PROJECTED constraint finds no model
  geometry, its circular pattern isn't kept, and the solve (1.97 mm) is taken back. Sketch translation, not modelling
  (skasm's).
- **1dc32b (asm-infento-subs):** Draft 1 = live on dx's corrected input (-1306.543 vs -1306.54 mm³; OCCT 0030 +
  draft work bound landed af81dda05). Left: Fillet 2 / 3 / 12, Chamfer 3 (blend's); Extrude 42 17.6 s (bool's
  Boolean); Mirror 2 2.2 s (unify, bool2's). Hole 4-6 time: f1f212d03 above.
- **asm-bjr-config 5d8bc1:** Sweep 1 landed 72248180. Kerf Compensation 1: live's corpus line is Manufacture=true
  (3 plain Ø2.2 holes, 3704.237 -> 3745.156 mm³, offset faces 454.835 -> 454.462 mm²); at false live leaves the part
  unchanged; ours offsets at false (dx's translation). Check our offset against the true numbers once dx has that input.
  Shell 1 is dx's; Extrude 55 is bool's.
- **c2-hunting-knife f24:** live's lines disagree (16-23 LINE, 24 OTHER); refetch 15-24 asked (REQUESTS 11-15 00:45).

## Next, in order
S. **FILLET SPEED** (lead 12-07 16:55, after Enclose 1; biggest gap first; ours/live ms, Mac release; kernel costs from
   NOSHAPE_KERNEL_PROFILE; profiles ymini2 ~/noshape-host/tmp/bool-perfeat/survey/*.prof):
   impeller-loft: Flansch zum Stroemungskanal 1407/65 (op_fillet 915: overflows 310, checked.retry 281, fallback
   split_closed 201); Fillet 3 1330/100 (min_distance 373, op_split 211-330, bounding_box 256); Stevenrohr zum Halter
   1259/54 (min_distance 261, classify 198, op_fillet 118); Ansaugflansch zum Gehaeuse 853/319 (op_fillet 585: scaled
   430, checked.retry 321); Fillet 4 350/91 (classify 132); Delete face 2 171/11 (op_defeature 146); Chamfer
   Stevenrohr Halterung 142/15. knifehandle Fillet 3 365/11 (op_split 127, face_project_point_near 112).
   genesis 3.7 274/85. Not mine: knifehandle Fillet 1 (parked trimmed round), the two grazing cuts (bool).
0. **BLEND-FAILS-1125** (lead 11-25 14:1x; blend parked): Fillets/Chamfers that fail in ours and build in live. Sources: model
   suite vibex7 ~/qa-parity/models.log (11:37, qa 1125-0803), asm-scissor-lift studios (my slabs run, vibex7
   ~/tmp/core/sc/pa-slabs.out). Skipped (parked): scissor 9cbb0e F18/F19/F23, impeller "Fillet Stevenrohr zum Halter".
   Own (the blend is its studio's first divergence), most ordinary first:
   a-d. 2d82a0 C2 landed 45db5d099; 184ad0 F3/F5, C6 build now. Ranking now from the 11-26 run (Now: SCISSOR RUN). Probes:
      core-scratch/sc st.py (failing features per studio), fe.py (params + edges); NOSHAPE_DUMP_OPS=<dir>
      NOSHAPE_DUMP_ONLY=chamfer dumps blend inputs. Saved doc: vibex7 ~/tmp/core/sc/fresh/.
   e. c2-body-draft-naming #8 Fillet 2: builds (281ced578), 2.9 mm3 off = the pinch corner (native blend faces)
   After an upstream difference (fix upstream first; re-check after):
   f. DONE: c2-lora-enclosure-ribs matches to the end (gate cache 11-28)
   g. c2-genesis-trunk-hanger #62 "3.7", #63 "1.5", #67 "3", #72 Fillet 1 (#20 snap-holes Boolean: ellipse edges)
   h. scissor cascades: 0139f2 F1; 665cf3 C1, F5; 264eb3 C1; 37a1a7 F3, F5; 404ddb F1, C1, F5, F14; fed22d F4, F5,
      F24, F25, F30, C2; 4ce5c7 F1; 57725f F3-5, C1; 5aae43 C1-2, F1-7; 97ad5f F1-2; b58244 (17, lost refs after Extrude 4)
   i. surfaces: c2-surf-workshop-knifehandle #31 Fillet 1 (#29 Mutual trim), britatap #21 (#8 Delete face), pipe #22/#31/#32
      (#9 Loft: sheet, live solid)
   j. c2-impeller-loft #38, #42, #47 (after #27 Fillet 3 differs)
0. SPEED-ASM-OPEN-SCISSOR: QUEUED 7d11bf0e 11-25 12:58 (core-rmx branch core-slabs, squashed; NOSHAPE_NO_SLABS switch
   dropped). offset_by_slabs (features.cpp): a moved face between square neighbours = part cut/fused with its slab,
   unify on a copy, every face's images GENERATED from it (as OCCT's offset: "Offset of" names; 665cf3 Extrude 1 ends
   on one). Fresh-import parity_assemblies asm-scissor-lift (vibex7 ~/tmp/core/sc/pa-{slabs,occt}.out): 13 feature
   differences fixed (56d3a6 Delete faces/Fillets/Chamfer 2/Extrudes, 9cbb0e Fillet 6), mates 16 -> 21/38, none new.
   Corpus A/B 127 docs ALL-SAME (~/tmp/core/ud/ab-slab.out). Left: 9cbb0e Boolean 4 / 404ddb Boolean 2 "union lost
   one of its parts" (both modes); unify can't merge a fuse slab's walls with rounded-corner cylinders / hole walls
   (slab path refuses, OCCT fallback runs); Delete face 2 (op_defeature 1.15 s). Probes: core-scratch/sc fn.py/fn2.py,
   dec.py (face ids: urlsafe-b64 raw deflate JSON).
0. ERRORS-1123 CLOSED 14:4x: every audit case now matches live or ours does the work (probes, not kept: steep draft
   60/80/89 deg both pulls all Ok and valid (live's crossing faces trimmed: 5 faces); sweep profile in the path's
   plane = live's "Could not create valid swept body, check input."; revolve axis-through, angle0, move-face collapse,
   loft guides, boolean targets/intersect, hole texts already in).
00. (KNIFEHANDLE-LOFT1: skasm took it, lead 11-27.) KNIFEHANDLE-LOFT1 station rule when loft-stations3 (J, K: profile off its guides) is in; then Face blend 1 (on top); then projected-curve-enclose Mutual trim 1 (ours
   174 ms): speed ticket if >=100 ms and >=2x live's (lead 23:5x); then the thin wrapped-disc fuse (P2, In flight).
0. Impeller P0 (In flight): land Extrude impellerraum's split walls after the pair, then Delete face 2 on our input and
   the local rebuild, re-timed on the Mac vs 12 ms; then the In-flight queue 1-7.
1. Wave-washer ring (In flight; live2's sections capture), then singularities Loft with bad singularity / Loft 3. Then: Fill G0 = intro-examples' Fill 1 (live's fitted 14x18 surface),
   mutualtrim Sweep 1 (path cut at Surface 1), fan-blade Boolean 2 with live's x_t, manualblend Intersection curve 1
   (0.057 mm off live's start; unblocks core-pipe2), knife Revolve 1's isolated vertex (live: Parasolid keeps the
   sphere's pole where a removed tangent plane touched: a Boolean rule, ask bool).
2. qa's speed list (P0), what is mine: c2-valve-config Extrude 3 `prism_until.split` 131 ms (a logo up to one revolved
   dome face: OCCT's splitter, 26 face-face intersections; OBB and a (u, v) patch of the dome tried 11-15, no gain; a
   projection-built extrude would be a big change for ~100 ms; valve's other time is bool's / bool2's); c2-rings-loft: Circular pattern 1 913 ms vs live
   767: its 51 prism_until calls (302 ms) seem to run in parallel, bool's Boolean (892 ms) is the path; Shell 2
   `regions.tubes` 55-65 ms (Common of the solid with the hole tubes + fuse) and prism_until (~35 ms a call up to a
   1 m² cylinder face). Not mine there: rings Shell 1 (bool's quadrics), Circular patterns and Extrude 5 / housing
   Rotieren 1 (bool's Rust Boolean), Fillet 1 / Chamfer 1 (blend). The suite's per-feature part checks cost seconds of
   area / volume on offset faces (impeller's -3 mm wall 2.8 s); that is harness time, not regeneration.
3. psui's Move boundary: Up to vertex / face land for picked straight edges (81a182b14); other edge kinds and Up to part
   still open.
4. SHELL-SLOW tail after pockets: hang402 Shell 5's cost is the corner patches' slab fans (archive "Next, in order" 2);
   rounded blocks with pockets still decline regions (an outer fillet's sliver isn't a convex pocket); c2-bottle-split
   Shell 1 declines ("a pocket face isn't a plane or cylinder") and runs bool's quadrics (bool's self-interference
   filter halves that).
5. Live specs not implemented: revolved cones framed at their apex, tori / spheres at their centre (`reframe_cylinder`
   covers cylinders only); extruded circle edges on the sketch circle's frame vs our seam at u = 0; extrude side faces'
   x along their bottom edge (check).
## How to run
- Agent ids: /root/lead-scratch/roster.md only (read it before every message_agent; never copy ids into notes).
- Builds / tests: `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree (env prefixes don't
  reach the host: put them in the script). No Mac builds (user 11-21); rb-hosts picks vibex7 for core*.
- Heavy runs on a vibe host (suites, gates, pairs) through `~/bin/slot <cmd>` there (one per host).
- Suite pair: `core-base/.gof.sh <tag>` (copy into the worktree; `branch` as tag also builds the kernel with g++-13
  and profiles Lighten 1) builds the ops tests in release and runs parity_models into ~/tmp/core/g/run-<tag>.log.
  Base = `git merge-base HEAD origin/main` checked out detached in core-cache, same host, same session. Compare the
  per-document "features match" lines (SAME-PER-DOC) and the "speed:" lines.
- One document: `NOSHAPE_PARITY_ONLY=<doc>[,<doc>] NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin>
  parity::parity_models --ignored --nocapture` (prints each feature's time vs live); `NOSHAPE_PARITY_SAVE=<dir>` keeps
  the translated document; `NOSHAPE_KERNEL_PROFILE=1` prints each feature's kernel profile (includes the harness's
  own part checks; for regeneration alone profile the CLI's `feature list --doc` on a saved copy).
- Dumps: `NOSHAPE_DUMP_OPS=<dir>` (fillet, draft, shell, prism_until, defeature, project_along, unify ...); replay one
  with `NOSHAPE_REPLAY=<dir>/<name> [NOSHAPE_REPLAY_REPEAT=n] <kernel test bin> crash_inputs::replay_one --ignored
  --nocapture`; probes in kernel tests: features::defeature_dump_probe (NOSHAPE_PROBE_DEFEATURE), unify_apart_probe.
- Traces: NOSHAPE_FS_TRACE, _PATTERN_TRACE, _WORK_TRACE, _SHELL_DEBUG, _DEFEATURE_DEBUG, _GUARD_TRACE, _BLEND_DEBUG.
- Private user documents (hats, dock, qa's tickets): only mode-700 copies in ~/tmp/core, deleted after;
  /root/qa-scratch/bin/userdocs.py compares two CLIs on them.
- C++: g++-13 build of noshape-kernel on vibe5 (down 11-17) before landing (`CC='ccache gcc-13' CXX='ccache g++-13' cargo build
  -p noshape-kernel`); direct-initialise OCCT handles; never name a variable `near` / `far` (empty macros on some
  platforms); never build a gp_Dir from a vector that can be zero (OCCT 8: std::terminate); signal-handler state needs
  `std::atomic_signal_fence` after it is set.
- OCCT patches (patches/occt, newest 0030): rebuilding a library on a vibe host needs `-march=x86-64` (check objdump
  for ymm / vfmadd); installing it on hosts is the lead's (x86) / mine on the Mac (~/noshape-host OCCT, backups beside).
  OCCT loops must poll `noshape_should_break()` with a deterministic bound, never a clock.
