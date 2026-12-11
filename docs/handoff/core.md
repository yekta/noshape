# Core modelling (agent "core"): current state
RESUME HERE (12-11 18:05) ORDER (lead): (1) britatap F1 quick win if safe, (2) ball SUPPORT SWITCH, (3) knifehandle F1
 (check the same cause first), (4) UE470 s151 edge names (psui via lead: two corner edges "Edge of Extrude 1" in ours,
 "Edge of Extrude 2" in live: which feature live credits for an edge a later extrude touches, and why), (5) the
 cross-derivative time-box (quintic Coons), (6) singularities.
 PIPE G1 QUEUED 1cd6dd7b (fades in (across, along) frame + Gregory twists; arc length kept, no B-spline exception):
 0 flips over the 19 fill/boundary docs (295/356 = main), T1s green. Lead told.
 BRITATAP F1 ROOT CAUSE (21 s release, live 38 ms; worktree core-tools, branch core-tools, UNCOMMITTED TMPDBG probes):
 flow = rolling_ball_tools -> k::blend_direct (0.6 s) "an invalid solid" (shell not closed) -> ball-tools Boolean (3
 solids, rejected) -> section loft Boolean (ok, "split at 3 support seams") = 4 op_boolean ~18 s. The chain is a
 2-edge loop between revolved face 5 (Support::Face) and plane 6. Near the round's end (y 0..+-17 mm at x~91-94) the
 ball leaves face 5 onto the G1 bridge patches 8/9 (B-spline). Live: faces 8/9 trimmed 2078 -> 2062 mm2; 2 extra
 blend faces Jga/JgW 134.7 mm2 (x 91.1-99.2, |y| 0-16.8, z 332.45-337.95); main blend JgS 1380.6; face 5 rest 10880
 (live.jsonl Fillet 1). Ours: feet on face 5's own surface past its border, spring line weaves +-90 um across the 5/8
 and 5/9 borders, 3 slivers on face 5 + unsewn edges (blend edge vs part face 8/9 edge). PLAN (lead: go): in
 ball_tools, a support switches at the border: when a station's foot leaves its face into a G1 neighbour across their
 edge, find the crossing exactly (bisect, foot on the edge), one tool per support run sharing the crossing section;
 blend_direct accepts a tool whose side lies on a G1 neighbour of its rim's face (now no("a tool's side off a face of
 its edge"), and one rim per tool: pass the rim per run). bool: Support::foot Extruded arm now uses
 face.surface_foot_near(x, uv) (untrimmed surface by Newton); use it for the Face arm's border test too.
 QUICK WIN FIRST: timing split (tmpdbg_t0 "(N ms in)" in the "boolean valid" debug line) running:
 core-scratch/pr-t1.out (.pr.sh t1). If the failing ball Boolean is most of the 18 s and skipping it is safe (direct
 build declined + section path exists), land that alone with a parity check of fillet docs.
 TOOLS (core-tools): .pr.sh <tag> <docs> builds release ops tests + profile/debug run (~/tmp/core/pr-<tag>.log);
 .rr.sh <bin-tag> <doc> <logtag> [ENV=..] reruns; .dump.sh <doc> captures blend_direct inputs (NOSHAPE_DUMP_OPS,
 NOSHAPE_DUMP_ONLY=blend_direct; capture vibex9 ~/tmp/core/bd/blend_direct-0) + builds kernel tests; .kr.sh
 '~/tmp/core/bd/blend_direct-0' NOSHAPE_BLEND_DIRECT_DEBUG=1 [TMPDBG_SPRING=1] rebuilds kernel tests and replays in
 0.5 s (crash_inputs::replay_one). KEEP for landing: the blend_direct dump in op_blend_direct + "blend_direct" replay
 arm in crates/kernel/tests/crash_inputs.rs. DROP: tmpdbg_sewn / TMPDBG_SPRING in blend_direct.cpp, tmpdbg_t0 in
 blend_section.rs. knifehandle F1 (ours ERROR, live OK, 4.5 s): "rolling balls jump along the edge" -> loft (closed,
 1 edge) Boolean invalid.
 LIVE'S PIPE RULE (tw/quintic.py): live's pipe faces = QUINTIC Hermite Coons of their boundary data (Top 0.010 mm,
 Bottom 0.12; cubic 0.16 / 0.86). Ours = cubic + G2 bend of the third poles. Time-box: quintic with second cross
 derivatives from the supports' curvature.
 CLEANUP after lands: worktrees core-rv, core-sing, core-hd, core-g1 (+ vibex9 ~/agents copies/targets) by exact name.
EARLIER (12-11 15:14): LANDED 672539b2e0 (ue470 seeds hole depth 12 mm; qa told to rescore s121), a73facf540
 (Loft to a point Match curvature, singularities Loft 3 3471.03 vs live 3480.95, quintic rule unknown), bf2704417c
 (half-turn revolve caps). Next after pipe: singularities' other diffs after Loft 3, then the Next list.
 (1) PIPE TOP/BOTTOM TWISTS (lead's main item; probe tree core-pipe, never land from it; scripts .tp.sh .iso.sh .tpp.sh,
  py core-scratch/pipe/tw/: ctw.py corner twists, nrm2.py normals, dev.py distance to live, xd.py cross fields,
  chord.py, pch.py; poles-<variant>.txt):
  - OUR TOP IS NOT G1 to its supports (probe TMPDBG_G1 in regen_profile, normals vs neighbour faces): revolve edge
   up to 5.2 deg, loft edge 1.5 deg; Bottom 0.7 (loft) / 0.28 (revolve); live <= 0.05. Causes in op_coons_held:
   (a) Ec/Fc fade the corner corrections linearly as fixed vectors, which leave the support's tangent plane mid-side;
   (b) the mean twist's (Tu-M)H term. TMPDBG_TP (fade the corrections in the side's (across, along) frame) +
   TMPDBG_GREG: Top G1 <= 0.08 deg on both held sides, shape closer to live (mean 0.138 -> 0.085 mm, max 0.40 -> 0.25)
   but area 536.61 -> 538.20 (live 536.16); Bottom 630.49 -> 627.59, max 1.13 -> 1.02 mm, its loft side still 3.5 deg
   off with Gregory (0.57 with TP alone). Not landable: area band worse on Top.
  - Corner twist per corner (normalised, frame edge a, edge b, n): live's twists aren't any of our choices; the corner
   cross-derivative VALUES match (adjacent side's own-parameter speed) except Bottom's corners on the Top edge: live
   runs Bottom's side on Top by its OWN parameter (speed 42->60->25), ours by arc length (46.89; G2 sides by arc length,
   2f6f110d), so Bottom's revolve-side cross derivative starts at 46.9 vs 25.0. TMPDBG_ISO (own parameter where the
   support is a B-spline face): Bottom 627.72, Top 536.72 alone; little shape change.
  - What's left = live's cross-derivative fields mid-side: magnitude not mag x chord (Top v1 ~linear between corner
   values; Top v0 dips 3 below linear), big along-edge parts mid-side (Bottom's Top side 11 vs ours 2.9; Top v1 +0.6
   vs ours -3.3); direction is not the projected chord (pch.py: 0-60 deg off). Rule unknown: next = fit live's
   (across, along) fields per side against the adjacent sides' data (Hermite of corner values/twists?).
 (2) BRIDGING GAP (17467 vs live 17559): real cause still open.
 Older: e87052e0, e29ea19e landed (DR99 test, FILL-CYLINDER, oc125 test). QUEUED 9ba2871a (core-dr, 2 commits): (1) 5062ecfc ISOCLINE: query_parts lists a closed composite's "members"; parity our_parts(t, composites)
 compares them where live's row has no composite. A/B 9 composite docs (binaries back to back, ~/tmp/core/run-*.log
 on vibex9): isocline 13/16 -> 15/16 (next: Tag 1 "Custom alignment points"), others unchanged, 344 -> 346/362.
 (2) MERGED-FACE HISTORY (psui, rv565-set-block s21): Bodies.merges (merge aliases, kept apart from other aliases:
 add_merges from flush_aliases + name_unified) -> StudioDisplay.merged_faces -> related_features lights the merging
 feature for a face that descends from a merged one. UI T1 a_merged_face_lights_the_feature_that_merged_into_it.
qa mf109 / oc125: ALL MATCH on green 37fccf8e (already fixed; qa's verify only).
LOFT-T2P: square side T field = NATURAL cubic spline (T''=0 at ends) through nodes u 0,1/3,2/3,1 with |T| = |chord| at
 nodes; node 1/3 direction 64.29 deg (chord 71.57; = chord(1/3) + 2/7 chord(0) in direction, maybe chance). Smoothing /
 periodic-spline-normal / angle-spline guesses all miss. Asked live2 REQUESTS 12-10 16:17 LOFT-T2P-NODES (rectangle,
 square 20->12, offset top, triangle, magnitude 2, split side). Square->circle asis: T0 at .25 56.03 vs chord 53.39.
LOFT-T2P decoded so far (py: core-scratch/py/t2psurf.py, t2pfield.py; live/core/loft-knot-rule-1210, loft-t2p-field-1210):
 - Live's column = C1 cubic Hermite FIT of an exact construction over [0,1] (z = h(3v^2-2v^3) exactly; S(u,1) = circle,
  uniform angle; square linear) extended past a smooth (circle) end to E = 1.006 (both ends for circle->circle), knots
  dyadic in [0,E]: interior C1 knot at E(1-2^-k) per extended end, k growing with the kink (h30 15/16, h60 31/32).
  Spans away from the extended end are exact, so the knots barely move volume.
 - The VOLUME gap (ours 8852.70, live 8878.20; chord model with angle correspondence 8866.77) is the TANGENT FIELD:
  T0 (Tangent to profile) and T1 (Normal to direction) are horizontal but not the chord's horizontal part except at
  corners; they depend only on the xy sections (not on h, not on the other end; T1 scales with magnitude). Circle R10->R8:
  T0 = T1 = chord exactly. Square 20->16: T field is a C2 6-pole cubic in u (knots 1/3, 2/3, so an approximation of a
  non-polynomial field): |T| = |chord| at u 0, 1/3, 2/3, 1 but angles differ (u 1/3: 64.29 vs 71.57 deg), |T(.5)| 1.8845
  vs chord 2; volume 9744.9987 vs chord model 9744.0. Part 43: T0(.5) = 1.0212 chord, T1(.5) = 1.11825 chord. Rule NOT
  found yet.
 FILL (b) SHELVED 12-10 20:5x (lead): sharp-corner try (sin >= 0.5) still worsens examples Fill 1 (40613 vs live 23827,
  today 22911) and workshop-fill (6349 vs 5911, today 5607); lofts-projected 1525.70 -> 1525.70. core-fill holds the
  uncommitted try (TMPDBG_SIN / TMPDBG_NO_SLOPES getenvs, regen_profile tmpdbg probe, .fit.sh/.ab*.sh): never land it as is.
 FILL (a) NEXT AFTER fit spline / pipe: live/core/fill-slope-1210/ landed. Measured (core-scratch/fill/slope/e1.py): live's
  slope across the straight G0 edge e1 = the corner plane (two edges' plane) AT the corners (forced for any C1 face), and
  between them follows the far boundary: 1b 11.31 -> 7.15 mid, 1d 0 -> 1.33, 4 (ruled) 0 -> 16.7, 3a 27.6 -> 0 ~linear,
  3c 82 -> 0 not linear. So NO prescribed slope field: the edge slope is the plate's own natural BC; the open question is
  still live's uv (non-affine) + energy. Prescribing slopes (b) is the wrong model.
 LOFT-T2P: DONE in effect: f0800c9810 already has live's rule (`thirds` in natural_loft) and Part 43 matches in qa's run.
  live2's NODES capture confirms it exactly (3e-12, notes core-scratch/loft-t2p-rule-1210.md) and adds: a side split in
  collinear edges = ONE natural spline over the face through each edge's ends + 1/3, 2/3 nodes (ours uses the face's
  thirds: only matters for split sides, no parity doc). Left in that doc: Part 45 (#115 Match tangent) -0.26 %.
 TOP 5 (12-10 22:59): 1 impeller PARKED. 3 FIT SPLINE: QUEUED 6e0af11e (core-fit): spline through edges = exact join
 PIPE G2 QUEUED 2c520801 (12-11 05:4x, core-pipe): main's G1 Coons fit (41 grid -> 43x43 poles), then per pole row across
 a curvature-held side the third pole moved along the support normal so C''.n = II(C') (non-uniform end knots, corner rows
 skipped, both directions). Pipe Top v=1 mid curvature 0.033/mm (live 0.0356, G1 0.057); areas move in the 4th decimal;
 13-doc A/B = main (188/223). The quintic + clamped fit were dropped (they spread the bend over the patch: britatap worse).
 Remaining pipe gap = the G1 patch (Top 539.86 / live 536.16; Cause 1 below: arc length vs live's own parameter).
  (concat_edges -> B-spline), not a 24-sample interpolation that rippled on lines; T1 fit_spline_through_edges_follows_them_exactly.
  A/B 16 fitSpline docs: none drops, cov2 14->20/29 (#20 = TICKETS OFFSET-CURVE-ROUND-EXTEND-TRIM, pre-existing, 7e07be3109).
  2 WORKSHOP-PIPE (in flight, worktree core-pipe, unit core-pipe-ab, out /root/core-scratch/pipe/run.out + dump-ab.txt):
  our Top 539.86 / Bottom 629.56 mm2 vs live 536.16 / 616.74 (+ Loft face 597.43 vs 596.66 = the whole 17.3 gap); edges match
  live to 2 um, interiors bulge (Top max 0.24 mm, Bottom 1.0 mm; core-scratch/pipe/cmp.py <Top|Bottom>, deriv.py).
  Cause 1: op_coons_held (features.cpp HeldSide::locate/d1) runs sides by ARC LENGTH; live keeps the curve's own parameter
  (v-speed at the 29.88 side's ends live 38.7/9.2, ours 29.9/30.0). A/B = env TMPDBG_NATIVE (locate skips the abscissa, d1
  span = (last-first)/dt) on 13 boundary docs + pipe dumps; read run.out, then compare dump-ab.txt with cmp.py (point it at
  the native poles). Cause 2: live holds G2 on MATCH_CURVATURE sides (PIPE-BSURF (2): dkx <= 1e-5/mm mid-side, 2-3 % at one
  end; G1 <= 0.05 deg); ours is G1 Hermite only -> quintic Hermite with the supports' normal curvature across, after cause 1.
  4 loft thin: 700b048d1a. 5 trunk-hanger: parked.
 FILL-PLATE probe (12-10 19:0x; scripts core-scratch/fill/{plate,fdtest,fdplate,baseplate,cross}.py, live's dense
  boundary uv in core-scratch/fill/<case>_buv.npy): INSIDE the trim live is BIHARMONIC in its own uv for every case
  (rebuild an inner rectangle from 2 boundary rings, 1 mm FD: C2 0.01 / D 0.002 mm; harmonic 1.65 / 0.04 mm). The
  2nd BC is NOT the free plate's: with live's own boundary uv a free (natural-BC) plate is off D 0.33 / C2 3.7 / E ~4
  mm (B-spline and FD agree; enlarged domain best C2 1.7 at +50%); TPS r2logr off 0.9 / 2.5 / 10. Live bends across
  straight G0 edges (C2 hypotenuse S_nn 0.016, kn ~1/116 mm): G0 gets prescribed cross tangents. A least-squares
  polynomial base (plate on S-S0) is inconsistent: quadratic C2 0.79 / D 4.4 / E 2.4, biquadratic D 0.24 / E 11.
  uv: |Su| 0.82..1.53 (no projection, no arc length); the knot rectangle = the boundary's uv bbox cut from a bigger
  uniform grid (D's 0.6 mm end span). Open: live's G0 cross-tangent rule (= its uv rule).
 FILL-ALGO (live2, live/core/fill-algo-1210/ index.md Part 1 + Part 2, fill.json, fill-g1.json, case-*.step): live's
  Fill = recognised special cases first (4-sided G0 with straight opposite sides: Coons = bilinear/ruled; holes whose
  edges lie on one cylinder: the exact cylinder, at G0 and G1), else a trimmed d3x3 non-rational PLATE (knots in mm,
  uniform grid refined by halving; thin-plate: case D dips to z -3.03 inside a boundary of z 0..30). Any G1 edge or
  guide -> plate; guide points/curves interpolated exactly; live warns "Could not meet tangency constraints at
  highlighted points" at incompatible G1 corners, yet edges tangent to ~0.01 deg. surf-intro-examples Fill 1 (4 wild
  G0 edges) is a plate, NOT Coons. Probe (core-g3 boolean_groups::tmpdbg_fill_against_live, STEPs in core-g3/.fill,
  output core-scratch/fillprobe.out): ours vs live surface A 0.25 / B 3.4 / C2 3.1 / D 1.2 / E 8.4 mm max off (our G0
  goes through fair_g1_fill or OCCT plate). NEXT after FILL-RULED: cylinder recognition, then live's plate (fit a
  thin-plate to C2/D/E's grid11 data).
 Part 45 (transform "Loft normal direction match tangent", -0.26 %): live's corner column is exactly a cubic Hermite,
  T0 = the chord's part across the direction (horizontal), T1 = its 30 mm part along the matched walls (check: v 0.4
  r 11.046 z 32.32 = live); our solid_a loft_end/natural_loft clamp kind 2/3 should give that: probe our surface next.
 WAITING ON live2: LOFT-MID-KNOT (live/core/loft-mid-knot-1210/, delayed by /featurescript 429, unit live2-lk4-2
  retries every 30 min): surf-intro Loft 1's middle v knot live 0.666252824, ours 0.6549 (natural_loft chord = mean
  row distance); with live's knot our faces = live's to 0.02 mm2 (core-scratch/py/sisk.py).
 ISOCLINE composite (c2-cov2-isocline-query-tag Composite part 1): live's fetch lists member solids Part 1/2 (names
  "") + Curve 1/2, no composite row; check our listing's diff (parity of that doc) next.
 PARKED: singularities Loft 3 Match curvature: live's surface is a different exact quintic construction, not a G2 term
 on the tangent one (core-scratch/sing3-findings-1210.md). Replace face 1: OCCT leaves sphere/torus x R508-cylinder
 intersections as B-splines, Parasolid circles/ellipses (needs curve recognition). flex PCB: sheet metal (pcbEnd.fs).
 Offset surface 2: 1.1 in offset of a freeform face, ours 21421.88 vs 21432.05 (3.7 mm2 under the band), not looked at.
 NEXT: land (4)+(5) after pfl2; LOFT-T2P tangent field (Part 43/45 volume); Fill: cylinder recognition, then live's plate
 (live2 fill-algo-1210/grid21.json: C2/D/E 21x21 in live's uv, inside/outside flags; real docs: group4-1210/
 surf-intro-examples-fill1 d3x3 14x18, surf-workshop-fill-fill1 d3x3 21x22);
 loft-guide Sweep 1 6.175367 vs pinned 6.175627 (same on every Mac run): check Linux before re-pinning.
 Kept worktrees: core-g3 (probe, at 9d693c7ab9 + regen_profile probe), core-mac (probe at c417306a + new files, .sv3.sh,
 .ab-{base,new}/), core-hd, core-cone, core-ld (the stack above).
 OPEN: (2) live2's 3D-path sweep surface (REQUESTS 12-06 07:29, MANUALBLEND-SWEEP1-FIT follow-up): cpcurves Sweep 6, circle along
 a cubic Bezier: rational bicubic 7 x 30, u = exact circle, v = C1 Hermite with knots doubled every 1/16 up to .75 then
 .875 (14 spans), v runs AGAINST the path; data live/core/sweep-3dpath-surface-1206/ (sweep6.json). (3) live2 captures
 ahead: live/core/group3-1210/ (7 docs: summary.json per feature = faces, STEP poles, edge dirs, OCCT volumes) and
 live/core/group4-1210/ (Fills, Boundary surface 1 17559.1434, Constrained surface 1 11808.9737, Setback Fillet 1 RABC
 34.463966 d3 15x14) and live/core/group6-1210/ (isocline composite = closed composite of 2 solids, curves
 separate wires; Wrap 1 119/320/212; Replace face 1 85 faces 688438.64; live2's OCCT-on-STEP volumes only a cross-check). Check there before waiting on a REQUESTS row.
 SHOWN_TOPOLOGY: QUEUED 203cb0eb (core-g3, with f09036b2): the one-face seam rule skips edges that are both iso lines of
 the face (a loft's profile edges at its vertex). Full Mac A/B: 2501 -> 2502/2681, only cpcurves moved (22 -> 23/24);
 knifehandle stays 31/32. Next in cpcurves: Thicken 1.
 LOFT DIRECTION: see (c) above (live/core/loft-direction-1210/, probes A1/A2/B1/B2; kind 1 = live).
 MENUS-399-416 core part QUEUED 695951d9 (core-cone worktree): solid_a loft_along_guide_rulings:
 a guided loft of two coaxial circles whose straight guides lie on their cone = the unguided cone loft (es233-loft3: r30,
 9.46 deg, 9554.78 mm2, 3 faces; T1 features_a::a_loft_of_coaxial_circles_guided_along_its_cone_is_a_cone); psui replays s38.
 GROUP 2 (curves), live2's answers in (lead 12-10 01:0x):
 - pipe "Bridging curve - Top" (live/core/bridging-1210/): CAUSE FOUND. Body is a 180 deg SURFACE revolve (half
   circles); JGd = its END copy of the profile at -x. Live's JGd runs bottom->top (refs.jsonl start/end, the saved edge
   parameter; live2's tessellation order misleads), ours top->bottom (k::revolve copies the profile's way; the sketch
   spline HJZM runs top->bottom in both). Probe reversing the -x copies (patch core-scratch/core-ld-seamrev-probe-1210.patch,
   env NOSHAPE_TMP_REV, NOT for landing): our poles = live's to 0.015 mm. Asked the lead (03:0x) for a live2 capture:
   180 deg revolve surface + solid, line + spline drawn both ways, start/end copy evEdgeTangentLine at 0, arcs' ways.
   Then: reverse the end copies in revolve.rs (as extrude's drawn_edge_directions), A/B, land.
 - opt-loft-continuity Loft 2 DONE (12-10, notes core-scratch/loft2-findings-1210.md, scripts core-scratch/py/l2*.py):
   sections and field directions = live; only magnitudes differ. Hybrids (l2vol.py, reproduce live 2545.673 / ours
   2544.300): live start field +1.72 mm3, end -0.35. Start: live = our 0.9|c.t|+0.1|c| rule at corners, +-0.4 % mid-face,
   no rule found (splines, blends, chord features, coupled chords all fail). End: smoothstep of corner values + a residual
   common to all 4 faces (0.0015 mm). Test passes (tol 1.5); no fix.
 - approximateSpline at the pole cap (live/core/approx-poles-1210/; notes core-scratch/approx-findings-1210.md, scripts
   core-scratch/py/approx*.py): live's poles = our least squares at LIVE'S KNOTS (0.0008 / 0.0016 mm); only the knots
   differ. Curve 5's line knots are EXACT multiples of 0.110306 (density exactly constant on lines); arc spacing .051337
   then .051396 (density falls 0.1 % toward the arc's middle, so not local curvature). Floored max(c, (kL)^1/3) fits
   Curve 2 to 2e-5 but predicts 1.71 vs 2.147 for Curve 5. Waiting on live2's chains (R 5/10/20, caps, tolerances).
 Probe: core-mac .bc.sh ["<feature>"] prints wire bodies (ends, mid, L, tangents, poles) after a feature (regen_profile
  tmpdbg_faces_after_feature, wire block uncommitted). Mac slots often held by psui/skasm: a run can queue 30+ min.
 NEXT while live2 works (lead 12-10 00:0x; from the 12-09 survey: 151/189 docs, 2487/2681 features, 38 first differences).
 Order 3, 4, 6; within a group rank by docs x downstream features; land each fix when green; reports <=5 lines.
 Group 5 (Booleans) is bool's; sheet metal and blend stay parked.
 - GROUP 3 IN FLIGHT (fresh Mac run 12-10: 163/202 features over the 7 docs; worktree core-g3, probes core-mac .g3.sh
   [docs] = DIFFERING run, .fp.sh <doc> <feature> (PART=<name>|all EDGES=all) = faces/edges after a feature):
   QUEUED f09036b2 (parity rows): cpcurves Sweep 5 LiveSliverEdges (live's 2 vertices on the joint's r16 circle; +1 edge
   from Split 3) -> 22/24; sweep-twist-scale Sweep 2 LiveReading (live's SPLINE sides 1.4 um inside exact 2100) -> 7/7.
   Kernel seam rule: see SHOWN_TOPOLOGY above (A/B: core-mac .sv.sh, logs ~/noshape-host/tmp/core/sv-{new,base}.log).
   Then cpcurves Thicken 1 (Part 3 6/12/8 vs live 5/8/4: the side wall along
   our 2 split pieces = 2 faces; Parts 4/5 4/5/2 vs 4/4/0).
   REST of group 3:
   - transform doc (12 features): Loft thin midplane Part 41 (THIN midplane 2 mm, trimEnds false, square 20 -> d16) -0.019 %
     vol; live caps SPLINE (z -0.13..0.157), walls OTHER (thicken_loft_out path). Also Loft thin flip wall Part 42 edge
     types (ours 7 line/25 other, live 4 circle/8 line/20 other) and Loft normal direction match tangent Part 45 -0.26 %.
   - singularities Loft 3 (7 features): Match curvature to the profile approximated as tangent (loft_to_point). Live's
     surface IS captured: live/core/singularities-loft3-1129.json (curvature variant deg 5x5, 12x16 poles, 3480.95 mm2;
     tangent 3459.51, ours 3455.36). Add a G2 term to loft_guided.cpp loft_to_point. Thicken at the end 11/25/16 vs 10/24/16.
   - opt-loft-continuity Loft 2 (Tangent to direction tilted (2,0,1)) -0.054 %, Loft 3 (Normal to direction, magnitude 2)
     +1.6 %: our kernel's kind 2/3 derivative rule (features.cpp ~3858) has no live calibration. REQUESTS 12-10 00:32
     asks live2 for poles (live/core/loft-direction-1210/).
   - surf-intro-simple Loft 1 (3 closed profiles, V2180) area -0.21 %: live capture exists, live/core/surfintro-loft1/.
   - loft-guide Sweep 1: our tube area moved 6.175627 -> 6.175367 since 11-29 (row pinned to the old value): find
     what moved the path (0.004 %), don't re-pin blindly.
   bool's P1 doc 117 Extrude 3: NO FIX (lead told 12-10 00:2x): a new extrude switched to Remove flips (std
   canSetBooleanFlip, behaviours 24433/33947/50980); live2's variant A was a REST call. Live's dialog = variant B.
 - GROUP 4 fill/boundary/constrained (6 docs, 22 features): 4 Fill features (area off by up to 5%); Boundary surface;
   Constrained surface; cf-setback-fillet's fill patch (from group 1).
 - GROUP 6 one-offs (6 docs, 16 features): composite part as a wire body (isocline); wrap; replace face; offset surface;
   enclose; flex PCB.
 HK-FILLET8-TIP-RING: live2's knot answer noted in TICKETS (1ff7494159); stays parked.
 Baseline: Mac parity run 12-09 11:52 (core-scratch/st2-old.log). Report per group, <=5 lines; land each fix with its doc.
 Probes (core-mac, uncommitted, never land): regen_profile::tmpdbg_faces_after_feature now passes the doc's Feature
  Studios (custom features run) and prints edges when NOSHAPE_BODY_EDGES=all|<x min mm>. Scripts: .fb.sh <tag> [docs]
  (release parity of given docs, ~/noshape-host/tmp/core/fb-<tag>.log), .fb3.sh (face-blend Fillet 3), .hk.sh (knife
  Fillet 8), .cfs.sh (setback); saved docs in ~/noshape-host/tmp/core/fb/ on ymini. ymini2's slot often held: use ymini.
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
- LOFT-MID-KNOT PARKED (lead 12-11 05:2x: one doc, 0.011 in a knot, data contradict). Also failed: k6 ruled-band area / mean perimeter, k7 seam/mean/centre blends (no common weight), k8 symmetric nearest / RMS / Hausdorff. Stand-in if ever needed: the first common vertex's chord (surf-intro-simple Loft 1: 0.666362 vs live 0.666253; ours 0.6549).
- LOFT-MID-KNOT (lead 12-11 00:2x, live/core/loft-mid-knot-1210): live's middle v knot of a 3-profile loft. A/B 0.630833 =
  chord of the seam points; C 0.642508, D 0.622682, D15 0.623301 fit NO tried rule (core-scratch/loftknot/k.py, k2.py: chord
  sums by angle / along live's own u, control-polygon sums/means/RMS/max, power means, centres, nearest-point gaps). C equals
  one horizontal gap of 11.75 mm in both spans (A: 15). Next idea: the rule may use the compatible sections' own sample
  points (e.g. the u knots) or a weighted seam+mean. 12-11 04:2x also failed (k3-k5.py): means at live's u knots, poles,
  sums of squares, sqrt; D15's knot barely moves from D (0.6227 -> 0.6233) though its chord means drop to 0.58.
S. **FILLET SPEED** (lead 12-07 16:55, after Enclose 1; biggest gap first; ours/live ms, Mac release; kernel costs from
   NOSHAPE_KERNEL_PROFILE; profiles ymini2 ~/noshape-host/tmp/bool-perfeat/survey/*.prof):
   impeller-loft: Flansch zum Stroemungskanal 1407/65 (op_fillet 915: overflows 310, checked.retry 281, fallback
   split_closed 201); Fillet 3 1330/100 (min_distance 373, op_split 211-330, bounding_box 256); Stevenrohr zum Halter
   1259/54 (min_distance 261, classify 198, op_fillet 118); Ansaugflansch zum Gehaeuse 853/319 (op_fillet 585: scaled
   430, checked.retry 321); Fillet 4 350/91 (classify 132); Delete face 2 171/11 (op_defeature 146); Chamfer
   Stevenrohr Halterung 142/15. knifehandle Fillet 3 365/11 (op_split 127, face_project_point_near 112).
   genesis 3.7 274/85. Not mine: knifehandle Fillet 1 (parked trimmed round), the two grazing cuts (bool).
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
