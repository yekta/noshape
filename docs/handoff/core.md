# Core modelling (agent "core"): current state
TOP (12-01 23:3x UTC). LEAD ORDER: land core-tag when green, core-ch3 when its pair is SAME-PER-DOC; then trunk-hanger #62.
 core-tag (worktree /root/projects/noshape-wt/core-tag, UNCOMMITTED, on origin/main 040feac7a8): qa 22:4x rows (TICKETS
   b9ed937e71). TEST RUN: unit core-tagt2, log /root/core-scratch/tagt2.log (vibex9; ps_audit a_tags*/a_mesh_only, custom
   approximate_spline, model features_b::, T2 sheetmetal_frames::frame_trim_groups_and_face --ignored). Green -> commit
   "core: ..." + touch -c + land.sh. Changes: (1) TAG-PROFILE-FACE: behaviors.rs sketch_for_field (a region/line under a
   whole-sketch field -> Reference::Sketch; pick, field_takes, hover); (2) CONSTRAINED-SURFACE-MESH-FACE: QueryFilter::MESH_ONLY
   (1<<20) on constrainedSurface meshes, behaviors.rs mesh_fits in face_fits + part_for_field; (3) EDIT-CURVE-APPROXIMATE:
   custom evaluate.rs least_squares_bspline(.., ends) keeps end tangent directions (solve_dense), fit used with derivatives
   (6 cp not 202); (4) PROJECTED-CURVE-TO-FACE-MISS: direction checked before targets; (5) TRIM-CURVE-EXTEND-ERRORS:
   Extend UP_TO_ENTITY no extendTo -> [extendTo] "Select a boundary to extend to."; no help point -> [wires, helpPoint]
   "Select help point to choose end of curve to extend from."; (6) TRIM-CURVE-ERRORS: trim without help point keeps the
   chain END side (live 59.0504; flip -> start); (7) FRAME-TRIM-RESULTS: groups not touching / face trim cutting nothing ->
   info "Failed to trim some segments." (push_trim_failed); (8) ROUTING lengths: derivatives x box diagonal, end-only ->
   fit_spline_edge (live 93.916 / 95.005). Tests added: features_b a_curve_to_face_projection_asks_for_its_direction_before_its_targets,
   a_curve_extension_asks_for_its_boundary_then_its_help_point, a_routing_curves_end_derivative_scales_with_the_points_span,
   a_curve_trimmed_without_a_help_point_keeps_its_end_side; custom approximate_spline_keeps_end_tangents_within_the_maximum;
   ps_audit a_tags_sketch_profile_takes_the_sketch_of_a_clicked_region_or_line, a_mesh_only_field_leaves_a_blocks_face_out;
   sheetmetal_frames T2 extended (no-cut info). Not core / not targets (say in report to qa): rc68 Process works via CLI
   (5 points OK) -> the app click/replay is psui's; en60-part-body live refusal (solid as Enclose boundary) not a target;
   ft63-face-flip live CANNOT_RESOLVE not a target; message toasts (No projections / Failed to trim) psui; EDGE-LENGTH-
   CURVES-FILLET: REQUESTS curves-fillet-sketch3-spline-1201 (22:53) (ours centripetal natural = 71.8076).
 core-ch3 PAIR: unit core-ch3pair still running (base 135+ docs done 23:2x on vibex8 ~/tmp/core/g/run-ch3base.log, then
   run-ch3new.log). Compare per-doc "features match" + speed; same -> land core-ch3 (see below), rm core-ch3b + target.
 core-bnd QUEUED 22:4x as 57ec04dc (commit 970f841694): Boundary surface as live (psui/qa fb55-bnd-block-edges s18,
   fb55-bnd-uv s10, ahc68-bnd-u s22): profile_conditions() (bsurf.fs createProfileConditions): Match tangent/curvature
   with no faces and no sheet free edge (laminar_face) -> err_at [u/vProfilesArray]; direction rows without a direction
   likewise; a row of edges that don't chain -> BSURF_OPEN_CHAIN at [array, entities]; 2U apart + 1V across their ends
   -> Coons with a straight 4th side (across_ends). Also qa FILLET-VARIABLE-AND-CONIC fv51-conic-rho-bounds: rho 0 (in
   FILLET_RHO_BOUNDS) section = the chord (blend_section.rs, both Conic arms). T1s features_b
   boundary_on_block_edges_as_live, features_c a_conic_fillet_at_rho_0_is_the_chord; boundary 21, fillet 38, chamfer
   30, model-core lib 140 green. When on main: rm worktree core-bnd + vibex9 ~/agents/core-bnd target. Texts guessed
   ("Select faces to match for the start profile."): REQUESTS bsurf-condition-texts-1201 (22:22) asks live for them and
   for 2U+1V's area/face type; fix the texts when answered. UI part (psui): the "[None] 2 selections" chip, field kinds.
 qa 22:2x rows (TICKETS 6f02d927d2): EDIT-CURVE-APPROXIMATE-COUNT, TRIM-CURVE-ERRORS, ENCLOSE-ERRORS-AND-EDIT (en60
   Part 1 picked: live error, ours ok) still open. Told qa the Move boundary 3 text change ("outward" dropped,
   ab60af0ef8) is intended -> compat/accepted.
 LANDING: core-wl QUEUED 21:4x as 4dcfc78b ("a loft's added vertices split a spline edge at even parameter steps";
   surf-workshop-loft 12 -> 13/18; base A/B on 7 docs: every first difference the same, pipe #9 600.162 both). When on
   main: rm vibex9 ~/agents/core-wl target + worktree core-wl. LANDED: fp1 as da7d76cd27 (core-fp1, core-olf2,
   vibex9 ~/agents/core-fp1, ~/tmp/core/th removed 21:4x). qa VERIFIED: crash957 Shell fix; dogbone fsdup 7f9c8b4157.
 core-ch3 (COMMITTED 7d8110471c on origin/main 9db74ef898, NOT queued): SPEED-CHAMFER-TANGENT-ARC, crash957 Chamfer 3
   (2 mm, tangent propagation, one 3.767 mm arc between plane y 0 and hole cylinder A; live/core/chamfer3-957-faces).
   arc_chamfer_run_on (blend_section.rs) now: walls only PLANES ALONG THE AXIS (the y 0.5 planes parallel to the rim
   plane cut it to y<0.5); also CYLINDERS along the axis the run-ons meet (not A's own), a drum common/cut keeping the
   arc's side; only the cells touching the arc's own cell (the run-on past the 45 deg face came back round into the
   crescent beyond: a second 1.207 mm2 cone); bbox prefilter before k::distance (face scan 900 -> 39 ms) and no
   Boolean for pieces wholly on the kept side. RESULT = LIVE: one cone 0.8573 mm2, A 75.332 -> 67.799, B 773.374 ->
   779.240, x-z=55 face 124.426 -> 123.108, y 0 4020.792 -> 4020.186, 51 faces, 12121.452 mm3. Time (debug, vibex8)
   ~350 ms: OCCT fails in 10 ms (no retries now), run-on: faces 39, trims 64, final cut+unify 147, naming ~66 ms; live
   7 ms server. T1 features_c an_arcs_chamfer_between_two_offset_cylinders_ends_on_them_as_live (block less the two
   cylinders' overlap, 45 deg corner cut); e54410 T1 still passes; model chamfer 31/31, fillet 37/37, model-core lib
   140/140. 2-arc case: live ERRORs, ours builds (parity rule: not a target). Probe patch kept:
   /root/core-scratch/chamfer3-probe2.patch. SUITE PAIR RUNNING (unit core-ch3pair, /root/core-scratch/ch3pair.log;
   vibex8 ~/tmp/core/g/run-ch3base.log (worktree core-ch3b at 9db74ef898) and run-ch3new.log): if SAME-PER-DOC (and
   no speed loss), touch -c + land.sh from core-ch3; then rm core-ch3b + its vibex8 target.
   PAIR STATE 22:41: base still waiting for vibex8's slot (a bool gate held it since 22:13); log empty so far. The pair script
   runs base then new sequentially via ~/bin/slot; read both run-*.log "features match" lines per doc (SAME-PER-DOC)
   and "speed:" lines. If the pair died, rerun: bash /root/core-scratch/ch3pair.sh (detached systemd-run).
 psui (22:1x): all three rc56 Replace face takes (offset-past, two-faces, top-s1) match live on today's main: nothing
   left there (closed).
 TRUNK-HANGER #62 "3.7" (next): conic fillet r 3.5 rho 0.35, tangent propagation, allowEdgeOverflow. Live: body 35 ->
   69 faces, +34 SPLINE faces, nothing else added. Ours 113: the fillet makes 28 "extruded" + 50 PLANE faces (planes
   3.1 mm2 x20, 12.25 x12, 0.16..2.23 pairs), area 5611 vs live 5281. Saved doc vibex8 ~/tmp/core/th62 (rollback
   after 3.7; query entities --created_by 3.7 with ~/agents/qa-bisect/target/release/noshape-cli).
   Route: conic -> section_blend (detail.rs fillet special) -> rolling_balls (curved faces) else sections(). Whole-doc
   NOSHAPE_BLEND_DEBUG: rolling balls failed x9, "rounds meeting three at a corner" x8, "could not orient a face at the
   edge" x10, "rounds' Booleans left the part open" x8 (all fillets of the doc mixed). Next: dump only #62's input
   (blend dump env, cf. NOSHAPE_DUMP_ONLY) and find why its arcs come out as flat facets.
 NEXT: trunk-hanger #62 "3.7" conic fillet, lofts-projected #21 Ruled surface 1, projected-curve-enclose #5 Mutual trim
   1, surf-workshop-loft #13 Loft - With guide (guides with >2 profiles unsupported), Boundary surface, transform #104,
   extend #33. P3: exact-RMF mode-0 sweep default behind an A/B over every sweep doc.
 STALE WORKTREES (dirty: check before rm): core-b33, core-de49, core-ext, core-f3m (TMPDBG), core-fpb, core-g2mac2,
   core-nm2, core-oc, core-rf, core-tw, core-vlv. vibex9 ~/agents: core-f3m, core-keep, core-nm, core-wl.
 BSURF (P2): live's Boundary surface = quintic Hermite Coons with 2nd cross derivatives (core-scratch/bs/*.py; WIP
   core-scratch/bs/bsurf-wip2.diff). Live bsurf-g1-second-derivative-1201 answered (cases in live/core/...).
 PARKED: Edit curve Elevate+Approximate 39 vs 37 cp; HALTER #29 (TICKETS IMPELLER-HALTER-F29-MITRE); manualblend Sweep
   2 (MANUALBLEND-SWEEP1-FIT); transform #104 (Loft thin midplane); extend #33 (Replace face offset opposite ERROR).
 HANDOFF RULE (lead 12-01): handoffs land alone, docs-only, from worktree core-ho, never in a code stack.
Updated 11-29 12:4x UTC. HOST (lead 11-29 10:1x): core builds + parity on vibex9 (NOSHAPE_RB_HOST=vibex9 until rb-hosts lands; vibex7 = watcher). Mac: usable only through its ONE 4-job nice-19 slot (DECISIONS a16b39297, NOSHAPE_RB_HOST=mac waits for it), never overloaded; default builds on rb-hosts (core* -> vibex7). Agent ids: only /root/lead-scratch/roster.md, read before every message (never copy ids here). History (dated notes up to 11-15 14:48): docs/handoff/archive/core.md. Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here). Land NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh
(vibe2 is the user's own server: only ~ngyekta and /opt/occt). Never kill a process tree from a computed pid.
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
