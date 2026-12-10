# Core modelling (agent "core"): current state
RESUME HERE (12-10 00:00 UTC). MENUS-399-416 core part QUEUED 695951d9 (core-cone worktree): solid_a loft_along_guide_rulings:
 a guided loft of two coaxial circles whose straight guides lie on their cone = the unguided cone loft (es233-loft3: r30,
 9.46 deg, 9554.78 mm2, 3 faces; T1 features_a::a_loft_of_coaxial_circles_guided_along_its_cone_is_a_cone); psui replays s38.
 GROUP 2 (curves) IN FLIGHT, all waiting on live2:
 - pipe "Bridging curve - Top": end points = live ((-43.451,0,19.414) -> (-18.282,0,20.470)); our side-2 tangent is reversed
   (deg-7 poles go up from the end vertex: box z max 21.83, L 29.311 vs live 29.870). Cause: our edge JGd (surface revolve of
   Body profile spline HJZ, drawn top->bottom) runs top->bottom; live's runs bottom->top (Slicing guide's help params). The
   chain JFV/JFl/JF9 (QN0 drawn against the chain) suggests live orients a surface-revolve chain by its first selected curve,
   unproven. REQUESTS 12-09 23:59 (live/core/revolve-edge-dirs-1209/). Our host's evEdgeCurvature uses the body edge's
   orientation (evaluate.rs curve_frame). Fix the revolve wire's direction once live's rule is in; parity of every doc.
 - cov-edit-curve Edit curve 2 / cov2 "Fit spline edges approximate": both std approximateSpline (evaluate.rs approximate_spline:
   fewest_points_fit, chord params, averaged knots, deviation only at the samples). REQUESTS 12-10 00:0x asks live's poles/knots
   (live/core/approx-poles-1210/); then match Parasolid's parameterization/knots.
 Probe: core-mac .bc.sh ["<feature>"] prints wire bodies (ends, mid, L, tangents, poles) after a feature (regen_profile
  tmpdbg_faces_after_feature, wire block uncommitted). Mac slots often held by psui/skasm: a run can queue 30+ min.
 NEXT while live2 works (lead 12-10 00:0x; from the 12-09 survey: 151/189 docs, 2487/2681 features, 38 first differences).
 Order 3, 4, 6; within a group rank by docs x downstream features; land each fix when green; reports <=5 lines.
 Group 5 (Booleans) is bool's; sheet metal and blend stay parked.
 - GROUP 3 loft/sweep (7 docs, 39 features): transform...loft "Loft thin midplane"; opt-loft-continuity; surf-intro-simple;
   singularities "Loft 3" WARNING; cpcurves "Sweep 5" (8/8/0 vs live 8/9/2); sweep-twist-scale; loft-guide "Sweep 1".
 - GROUP 4 fill/boundary/constrained (6 docs, 22 features): 4 Fill features (area off by up to 5%); Boundary surface;
   Constrained surface; cf-setback-fillet's fill patch (from group 1).
 - GROUP 6 one-offs (6 docs, 16 features): composite part as a wire body (isocline); wrap; replace face; offset surface;
   enclose; flex PCB.
 HK-FILLET8-TIP-RING: live2's knot answer noted in TICKETS (1ff7494159); stays parked.
 Baseline: Mac parity run 12-09 11:52 (core-scratch/st2-old.log). Report per group, <=5 lines; land each fix with its doc.
 GROUP 1 DONE (lead decisions 12-09 23:1x): QUEUED 9a6609d6 (core-fb worktree; suite rows only): face-blend-partial-fillet
  6/16 -> 15/16 (LIVE_SCATTER + LIVE_LINES_AS_OTHER for Face blend 1/3 and Fillet 2: live SPLINE fits, straight edges read
  OTHER; its top face 911.1963 vs its volume/20 911.1875, ours the exact conic 911.1831). PARKED: its Fillet 3 with body-
  draft Fillet 2 (TICKETS FILLET-OVER-TIGHT-ELLIPSE, 99c5fe9ade: section_blend folds piece 1, "pinched corner filled:
  false", line pieces BSpline not cylinders); hunting-knife Fillet 8 (HK-FILLET8-TIP-RING; live REQUESTS 12-09 23:14 asks
  live2 which loft knots break the edge); knifehandle trimmed round; 3.7-JOINT-SLIVERS. TO GROUP 4: cf-setback-fillet
  Setback Fillet 1: our OCCT-plate G1 fill at the corner (-21, 14.6, -17.9) is 35.64 mm2 vs live RABC 34.44 (others match
  to 0.03); ours 4117.541 vs live area_band [4115.566, 4117.238], volume ok; no fill warning; next: G1-deviation probe.
 Probes (core-mac, uncommitted, never land): regen_profile::tmpdbg_faces_after_feature now passes the doc's Feature
  Studios (custom features run) and prints edges when NOSHAPE_BODY_EDGES=all|<x min mm>. Scripts: .fb.sh <tag> [docs]
  (release parity of given docs, ~/noshape-host/tmp/core/fb-<tag>.log), .fb3.sh (face-blend Fillet 3), .hk.sh (knife
  Fillet 8), .cfs.sh (setback); saved docs in ~/noshape-host/tmp/core/fb/ on ymini. ymini2's slot often held: use ymini.
 TRUNK-HANGER 3.7: QUEUED 37bf141b (core-th37 worktree): 83 -> 75 faces, area 5296.85 -> 5287.40, vol 12572.59 ->
  12572.53 (live 69 / 5280.52 / 12571.40). Mac full parity: no other doc moved (151/190, 2487/2681 same; per-doc first
  differences identical). T1 features_c::a_concave_round_ending_in_a_slanted_face_runs_into_it. What it does:
  (1) split_at_support_seams: split_on Err ("an edge on none of the faces") -> Ok(None) (it failed concave_first's 2nd
  pass, so 3.7 went down the whole-chain pass = the 112 faces); (2) Line path ext_at: a concave line round ending free
  (incl. a "gap" end no other picked edge meets) on only slanted planes runs on r_ext through trimmed_run_on (end face
  grows over it, live SZCKD); (3) general loft path: a convex line piece ending free on a non-square face runs on 2r.
  LIVE: live/core/trunk-hanger-37-ends-1209/index.md (34 B-spline faces, ends trimmed by slanted planes SZCSD/SZCKD/
  SZCGD/SZCCD). Our blend faces = 34 now; the 6 extra faces are small planes 0.5746/1.0157/1.6342 x2 at x -18.65..
  -20.8, y +-1.6..2.3, z ~27 (75 - 6 = live's 69). FOUND 12-09: they are the gaps where the groove's rounds meet at
  the convex chain's sharp joints on the slanted end face 5 (edges 34/33/32 share face 5; their other faces wall 18,
  floor 19, wall 17 meet at CONCAVE unpicked edges K along x at y +-1.875 z 27.709). Pass 2 general loft path: per-
  edge pieces; the sharp-joint run-on arm (blend_section ~1838) only runs on when the probe past the joint is outside
  the part; here it is inside, so the pieces end square at the joint and leave wedge gaps (slivers of faces 5/18/19).
  TRIED (core-scratch/th37-joint-wip-on-37bf141b.patch, last variant; Mac probe .thm3.sh):
  (a) run on 2r + cut by the plane through the two contacts' crossing on face 5 bisecting the lines: 79 faces, vol
   12571.51 (live 12571.40), rounds 16.396x2 / 21.196 (live 16.296 / 21.385) but 5 new slivers per side along K
   (B's run-on cuts under the wall below the floor plane, wall triangle on B's side, A's mitre face).
  (b) (a) + A may cut on B's side above the floor (wedge cut): boolean invalid (cut face on the floor) -> whole-chain
   fallback, 106 faces.
  (c) square-ended own pieces + common(A run-on, B run-on) (ball path's rule): 73 faces but vol 12571.22 (over-cut)
   and 4 planes left; trimming each run-on's air margin beyond its own face changed nothing. The 0.5746 sliver (also
   on main) is on plane 18 extended below the floor: piece 34's own tool reaching under the floor near K.
  NEXT: a real corner rule: per zone near the joint, mat(18) only -> A's round, mat(19) only -> B's, both -> both cut
  (A ext n B ext), with run-ons only valid up to the axes' crossing P; or a tangency check in tangency_ball so the
  rolling-ball path runs (risky). PARKED by the lead 12-09 (TICKETS 3.7-JOINT-SLIVERS).
 Probe (core-mac, branch core-kh-probe, uncommitted, never land): regen_profile::tmpdbg_faces_after_feature;
  .thm3.sh = NOSHAPE_BLEND_DEBUG run of 3.7 on the saved doc (ymini2 ~/noshape-host/tmp/core/thd.log; grep "TMPDBG
  after face"); .p1.sh <tag> = T1 + full release parity on the Mac (pall-<tag>.log; diff vs st2-old.log normalized to
  doc/match/first-difference). Last faces: core-scratch/thf6.txt. ymini/ymini2 slots often held by skasm: rb.sh waits.
 FYI (lead 12-09): bool traced the v0.4.92 Draft slowdown to 79fd0736a1 (delete_faces -> rounds::fill_rounds when OCCT
  hands the part back unchanged); bool adds delete_faces_filling_rounds used only by Modify fillet (detail_a.rs:1118).
 Old-commit Mac builds: run main's rb.sh (core-scratch/rb-main.sh); an old tree's rb.sh sources a gone env file.
 (1) crash957 149 vs 153: OURS, the x_t writer (live imported our x_t). OCCT splits the drafted plane's ellipses at
  4 hole cylinders' seams; fused_arcs (xt.cpp) fused circles only, and one piece of each was refit as a B-spline
  (deviation > kPrecision: refit), read back as its own edge. FIX 2f1547e236: fused_arcs joins one circle or ellipse
  (conic_of/same_conic) + kernel test export::an_ellipse_cut_at_a_cylinder_seam_writes_as_one_arc (written as 1
  ellipse for OCCT's 2; synthetic bodies never reproduce the refit: 15 variants; crash957's body stays out of the
  repo). crash957 BREP after Draft 2 (vibex9 ~/tmp/core/c957d.noshape.Draft 2.0.brep, ops regen_profile::
  bodies_after_feature NOSHAPE_BODY_DOC/UPTO) reads back 149 with it.
 (2) UPTO-NEXT-ACROSS-GAP (live B559): main already extrudes to the disc; test features_c::
  up_to_next_reaches_a_part_across_a_gap QUEUED 0753ce76 (c5958b4f77, also under 2f1547e236 in core-xt-ellipse).
  Close the TICKETS row when it lands.
 (3) HELIX-439 and LOFT-ANALYTIC-COAXIAL closed in TICKETS (5736488842): both already on main.
 Repro tools: core-scratch/cta/r3.sh (Mac chamfer timing), r4/r5.sh (export+reimport counts). Linux release CLI of main
  58b8ef9677: vibex9 ~/tmp/core/cta-base.
 Done before it: P0 stack QUEUED 11514f7f (core-p0; cli tool_list fix 3baccbf9fb). #5 closed (TICKETS
 DERIVED-SOURCE-TIME). v0.4.92 draft-segv slowdown not core's (Shell 7 ~1400 of ~1450 ms; lead sent it to bool).
 #1 step 2 closed without a land:
 PROFILE (Mac f3-sgn, core-scratch/s2/*.sample, wall ms/open): impeller face_reach 228, frame_at 168, touches 125
 (closed_run_on, parked); knifehandle touches 127, frame_at 23; trunk-hanger touches 57, frame_at 10; mutualtrim <=4.
 TRIED (patches core-scratch/st2-full.patch, st2-sides.patch): (a) face_reach halving once guesses stall (Stevenrohr's
 43 capped calls return 0 after 61 probes): changes 40 answers 0 -> 0.08..0.87 mm and Fillet Stevenrohr zum Halter
 1280 -> 5298 ms on the Mac: dropped. (b) sides_frame (frame at edge middles from face/edge orientation): Mac parity
 190 docs 0 feature diffs, 1420 frames identical, 46 where frame_at failed now get a frame (44 impeller); Mac A/B 3 runs
 no gain (impeller 6565 -> 6694, others within 2%): dropped.
 LEFT: impeller face_reach ~230 ms needs a per-face cached vertex-face distance (C++ BRepExtrema_DistShapeShape
 equivalent, kernel change, bool's gate) to keep answers identical; everything else outside parked closed_run_on is
 <100 ms/doc on the Mac.
 #5 DERIVED 1 (12-09, reported, decision with the lead): no gap of its own. Mac sample (core-scratch/s2/s2-c2-surf-intro-
 mutualtrim.sample, gaps/under.py 14import_derived): all of Derived 1 is DocStudios::context (crates/ops/src/derived.rs)
 regenerating the source studio cold (OCCT fillet, extrude, isocline, volume props); copying the parts ~0. Live's 66 ms
 has the source cached. Whole docs beat live on the Mac (mutualtrim 250 vs 451 ms, boundary 212/395, ruled 221/422,
 fill 282/1015, offset 211/332). Options put to the lead: close as attribution, or have parity time Derived with the
 source warm. Context-only source regens skip the result store (regen/mod.rs `!opts.context_only`).
 CLOSED: #2 dropped (TICKETS FILLET-RETRY-SKIP). SP3 not a gap on the Mac (TICKETS SURFACE-PATTERN-FS-TIME, owner bool).
 ROUND-DIRECT-MERGE parked.
 Mac binaries ~/noshape-host/tmp/core: f3-sgn (step 1), f3-sd (sides_frame + FRAME_CHECK/FRAME_OLD env).
 Worktrees: core-mac (clean, scratch scripts), core-p0 (baseline at 9346dc7a46, clean), core-hd (handoffs/TICKETS).
 TOP-5 (84 gaps/34 docs from fg-1209.jsonl, vibex8 excess; every gap doc kernel-profiled on the Mac, f3-tie binary,
 NOSHAPE_KERNEL_PROFILE=1, profiles core-scratch/gaps/kpd/<doc>.err, grouping core-scratch/gaps/classify.py; the Mac
 is ~2.7x faster than vibex8, ~half the 84 drop under the bar there):
 1. probes (frame_at: 2 BRepExtrema distances + up to 4 ray classifies per section station; face_reach; touches)
    5 docs/10 feats 10.9 s (Mac 3.2 s: impeller, knifehandle, mutualtrim, trunk-hanger). 2. OCCT fillet retries
    (scaled, checked.retry x6, past_end defeature) 2 docs/4 feats 9.2 s (Mac 2.4 s, impeller). 3. britatap F1,
    knifehandle F1, pipe Fillet-Outer: OCCT Boolean after Rust refuses, 8.4 s (Mac 2.3 s). 4. Rust Boolean 14 docs
    5.3 s (Mac 0.8 s). 5. Derived 1 with no kernel time, c2-surf-intro-* 7 docs 1.5 s (Mac 170-215 vs live 66).
 Mac samples (core-mac .gs.sh): core-scratch/gaps/g-<doc>.sample; callers: core-scratch/gaps/callers.py.
 PARKED (lead 12-09): RUN-ON REDESIGN (TICKETS FILLET-RUN-ON-CLOSE-DIRECT). Reach (release parity_models, vibex8,
 timer patch core-scratch/runon-timer.patch, RUNON_TIME=1): 7 closed_run_on calls in 234 docs, 4 fillets in 3 docs:
 c2-impeller-loft Fillet 3 1044-1671 ms (Mac ~350 of its ~915), c2-surf-workshop-knifehandle 600-640 + ~185 ms,
 c2-genesis-trunk-hanger 104 ms. Today: each round's tool runs on past its edge's ends; closed_run_on cuts that
 run-on by every body face it meets (extend_face* wall + OCCT split per face, ~18 ms each), a first face that
 doesn't cut across becomes a corner (split by all its walls + a Cut), then the kept cell is renamed by tool faces.
 DESIGN (to pick up): close each end where it is decided, without solid splits:
 1. Per end, from the cheap distances already computed (met, sorted), pick the closing face: the at_end face when
    it spans the round's section there (test on the section: the round's end profile curve (two tangent points +
    arc) projected onto the face's surface, all inside its trimmed boundary -> spans), else the corner set.
 2. Spanning end: intersect the round's blend surface (and its two side faces) with that face's surface (OCCT
    surface-surface intersection, one call) -> the end curve; trim the round's faces by it (split_on of the faces,
    not of the solid), cap with the face's own region inside the curve (a face built on its surface).
 3. Corner end: the same per corner face, the end curve chained across the faces' shared edges (neighbours()
    already gives them); the cap is the corner's faces' patches; sew to a solid only once per round.
 4. Free-form walls keep refaced (the body face rebuilt on its extension) as now: the cap patch is that face.
 5. Names: the trimmed round faces keep the tool's names; caps take the wall face's name (as `on` does today).
 6. Switch NOSHAPE_RUNON_DIRECT=1 beside closed_run_on; compare every blend/parity doc both ways (0 feature
    differences; face-split differences decided by live captures); land only clean. Expect ~10 ms per end vs ~40-80.
 7. Risk: knifehandle's run-on over free-form toward free-form (over_free_form) and Fillet 5 welds' near-ties;
    keep today's path as the fallback whenever a step returns None.
 Full parity corpus check: core-mac .parall.sh <tag> on vibex8 (via slot; ~15-18 min each), compare the
 features-match lines minus "(slowest:" and times.
 fp491/mg491 takes need a starts.json start before ours can replay them (told the lead).
 THEN: the Fillet speed list below. Ball Cut replay:
 core-scratch/f3-site-replay.patch. Repro driver for ops via MCP: core-scratch/p0/mcp.py (M()(tool, **args) on
 /root/green/noshape mcp). Older state (12-08 19:45 and before, P0s of 11-26): docs/handoff/archive/core.md.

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
