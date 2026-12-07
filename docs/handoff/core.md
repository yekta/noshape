# Core modelling (agent "core"): current state
 RESUME HERE (12-07 16:45 UTC, thread on Unbind). Read docs/DECISIONS.md tail. Reads capped: grep | head -20, sed -n <=40, cut -c1-200.
 Older state: archive/core.md. Scratch state: core-scratch/ha/STATE.md (latest section wins).
 LANDED 12-07: e3cc30d0, 03acccf8, 95cd5180, 5d0457b4, c2c49f04, 4b8c8501a6, 7a44fa1555, 822da028, 2ee50fd54a,
   8cba081cca (Mac P0), 5952b6eeda (afe5d33d es233), 0d105fc9cf (pipe Loft, 1st of bdbbb2b4). core-es + core-mac-1207 removed.
 WORKSHOP-LOFT: the 2nd commit of bdbbb2b4 (one-curve profiles split at equal parameter, point end, mean-chord v nodes;
   18/18 to the end) was NOT on main at 16:45: ask the lead whether it landed or failed (no --status polling).
   After it lands: remove core-pl + vibex9/vibex8 ~/agents/core-pl (vibex8 holds a ~release target: delete it).
 IN FLIGHT 1: ENCLOSE 1 SPEED (lead), c2-surf-workshop-loft. RELEASE (vibex8): 4419 ms, whole doc 4458; live 249 ms.
   Cause: Enclose = BOPAlgo_MakerVolume over 4 guided-loft sheets (3 faces each) + a plane; our loft_guided_open faces
   were 51x27 poles (fixed NU=48,NV=24 grid interpolated); all 54 cross-sheet face pairs overlap (they meet at the apex).
   WIP UNCOMMITTED in core-pl (on top of bdbbb2b4): loft_guided.cpp fit_cubic + few_pole_surface (LSQ, v knots at the
   profile nodes vs, spans halved where > tol) else fewer_rows_surface (every 8/4/2th u row) + simplest_face(g,tu,tv,
   v_nodes,tol) at the open loft's sew.Add; faces 0/1 -> 7x6 poles (0.5 um), face 2 (guide face) -> 9x27.
   STILL IN boolean.cpp: a TEMP dump_op("enclose") line -> REMOVE before commit; enc-*.sh scripts in the tree -> delete.
   Results: fewer_rows only: release 1405 ms; + few_pole: dev 1216-1807 ms on loaded vibex9 (release not yet timed).
   Probe (vibex9 ~/tmp/core: mv, ff, ph from core-scratch/enc/*.cpp on encd/enclose-0.brep): PaveFiller EF 1.23 s,
   FF 0.55 s, VF 19 ms, MakerVolume after the filler 38 ms. NEXT: find which EF pairs cost (args without the plane;
   sheets pairwise; likely edges lying on the mirrored neighbours' faces -> common blocks / Extrema BuildGrid), then fix
   (e.g. fewer v poles on the guide face, or Enclose pre-sewing coincident edges); then kernel loft tests + loft docs
   (core-scratch/pipe/lg2.sh) + release timing (vibex8 when qa's timing hold ends, or Mac). Grids: core-scratch/enc/grids.
 IN FLIGHT 2: HELIX-439 fix c278c8d57d (branch core-hx-1207, worktree core-hx; core-mac is detached on it for Mac runs):
   pick_kinds adds Edge under a cylinder-only field (cylinder_field), hover shows face_for_edge's face; GPU feel test
   helix_takes_the_cylinder_of_a_clicked_circle fails without the fix ("took []"), passes with it. Mac crate: 1026 ok,
   1 FAIL = a_mate_connector_pick_is_two_undo_steps "first redo" (redo state (false,true), want (true,true)) in the full
   run: main's 8cba081c test, unrelated to core-hx; solo reruns on Mac were running (task output lost at compaction:
   rerun alone). If it fails solo too: tell the lead (P0 risk on macOS CI). Then land core-hx with land.sh.
   Live REQUESTS core 15:28 (helix-hover-1207: what lights on a circle edge under Helix).
 NEXT 3: qa FE-223 leftovers (TICKETS 767cabd4f0, suites/uipv-fe223-1207): pl230-drag-from-face/-through s15 and
   sh225-drag-escape/-thickness s11-12: a left drag that starts on a face box-selects in ours (app-core viewport.rs ~2994
   "Dragging from geometry ... is a box select too", an Oct rule); live: nothing (held and released shots equal).
   Asked live (REQUESTS core 16:09, geom-drag-1207) for the no-dialog case before changing it.
 NEXT 4: qa CASCADE-438 leftovers (TICKETS aedef0d801, suites/uipv-ce438-1207): ce438-two-level-cascade s37 Extrude 2
   tooltip "2 missing selections" live vs "1" ours; ce438-sketch-plane-repick s26 Sketch 2 reopened after its plane's
   feature is deleted shows its circle in live, no entities in ours.
 NEXT 5: ASM-MATE-DRAG-433 (lead may route it); the rest of the Loft group: opt-loft-continuity F11 Loft 2
   (LOFT-DIRECTION-MIDSIDE, core-scratch/ld/*.py), transform F104 Loft thin midplane; pipe middle node 0.2365 unexplained.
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
