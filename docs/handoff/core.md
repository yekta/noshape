# Core modelling (agent "core"): current state
NOW (12-22 01:21 UTC): ORDER (lead 12-22 00:51): (1) USER-FLOW-3 Fillet 1 DONE, landed 444e0309eb: not flipped 21 faces / 6205.33 mm3, flipped 21 faces / 6205.80, live 21 / 6206.31 (checked on the branch before landing, not rerun on main). (2) FIL38 S2 IN PROGRESS: live's corner worked out, direct-build plan in 'FIL38 S2' below, NO S2 CODE YET. (3) then the Fill tangent fit (live/core/fill-g0-rule-1221, /root/core-scratch/fill/NOTES-1221.md). BRANCH: worktree core-fil38, origin parked/core-fil38 15a02dd837 = S1 + WIP, rebased on main dd1226d615; parked/core-fil38b deleted (replaced). Not run since the rebase: full parity, tests, clippy; the impeller alone gives #38 97/258/162, 120224.9 mm3 (live 76/224/149, 119822.4). Before landing remove from blend_section.rs the TMPDBG tool dump and the TMPDBG_BREP dump (it wrote another feature's body: named by edge count), and the untracked .b38.sh .ck.sh .m38.sh .q38t.sh (copies in /root/core-scratch/fil38). SPEED: #38 about 6 s against live's 319 ms (lead: time it in release on ymini2 under ~/noshape-host/tlock.py; not timed this session). NOT FIXED: a slot's four upright edges (z 16) and a revolved cylinder's two rims run against live's (T1 edges_run_as_lives_do allows these 6 of 124): an unflipped asymmetric fillet there puts its first radius on the wrong face. CLEANUP: core-uf3fil and its host copies are gone (ymini, ymini2, vibe2); my only worktree is core-fil38, on ymini2 agents/core-fil38 and tmp/core-fil38. ymini2's slot had a 5-10 min queue and the first build after a rebase takes about 8 min.
NOW (12-21 09:03 UTC): FILL FACES (lead 12-21: next; live2 USER-FLOW-3 model diffs go first when relayed: Loft/Extrude New->Add on their own, Split's part renaming, Shell on the split face that live fails and ours should build). Worktree core-fill2 (origin/main, no changes yet). Target = TICKETS FILL-SHAPE-AREA (5 Fill features) via live's plate (Fill (a), live/core/fill-algo-1210). New probe /root/core-scratch/fill/eg/ (eg.py energy gradient per pole on live's poles, solve.py thin-plate solve in live's own knot space with live's boundary uv (core-scratch/fill/<case>_buv.npy), wfit.py energy-weight fit): case D poles fully inside the trim have thin-plate gradient 4e-5 vs 2.4e-3 straddling, outside rings 1-2 ~1e-5 (energy spans the region outside the trim too); but the exact solve with live's uv is off D 0.34 / C2 2.8 / E 5.3 mm inside, and no mix of uu/uv/vv/u/v/0 energies nulls live's free-pole gradients (min sv 5e-2): live's poles look like a FIT of a plate solved elsewhere (knots: uniform grid refined by halving, D cut from a bigger grid by a mult-3 knot 0.6 mm from its end). Next: compare surfaces, not poles: solve a fine continuous thin plate (FD or dense B-spline) on a domain bigger than the trim with live's boundary uv and natural BCs at the outer edge, vary the outer domain, then the uv rule (|Su| 0.82..1.53).
NOW (12-21 08:58 UTC): MIRROR CHECK DONE: live2 USER-FLOW-2 s7 already right on ours (Feature mirror, Reapply off, second notch x -40..-30); test landed 7280d5901a; core-mir removed. TRUNK-HANGER "1.5" PARKED (lead time box 12-21 08:42 +2 h): branch parked/core-th (origin; top 2155484c61 on 1b9cfe6ddf, debug prints TMPT/TMPD/TMPP/TMPS and knobs TMPDEEP/TMPLIFT still in: strip before landing). Scripts /root/tmp/core/th-scripts (.th.sh plain parity, .thd7.sh debug parity on ymini2 with TMPDEEP=0 TMPLIFT=0; logs were ymini2 ~/noshape-host/tmp/core-th). Still ERROR (63/73), but the 58-tool run-on direct build now passes 4 declines in turn: (1) edge 20 (tool 5) side 54 um off extruded face 6 -> 3.5 um: past a junction's tilted section the interior stations are re-spread between where the balls clear both junction sections (live SaCCB runs between the same two cross-sections; tilting was dropped); (2) blend_direct strip edges on an approximate face (slack>0): cut_of failing no longer fatal; a stretch with no curve retried on its part within 2e-4*size+10*slack (a tight threshold for all stretches broke 6 earlier run-on builds: 0.2 um gaps); (3) a lengthened blend-blend section with no / short curve on a blend: curve_by_feet (gap 1e-3*size) (GeomProjLib returned [-0.0005,1.014] for [-0.026,1.014] -> Geom_TrimmedCurve threw). Earlier fillets keep 6/6 run-on direct builds. STOPS AT: "a blend piece with no point inside", +y three-picks corner (-27.5, 3.75, 9.584): blend 31 (tool 12 = edge 34 groove round, live SaCSC) gets two dangling cuts from tool 11's two blends 27/28 (tool 11 = edge 78, fading at the apex (-32.78, 5.64, 2.5), "rolls on" at the corner end): cut 0 ends at live's RaCR/RaCd vertex (-27.485, 2.820, 9.604), cut 1 folds back to (-27.405, 3.054, 9.712) where live's RaCR goes on to (-26.429, 3.748, 9.59). Live: RaCG (edge 78's round) touches only the base faces SaCaD/SaCeD and does NOT roll on; SaCSC rolls onto them (steps RaCd 0.17 mm, RaCh 0.10 mm) and ends on one cross-section RaCR. Next if resumed: no roll-on for edge 78's end there (the fading tool ends at the corner, cut by tool 12), then tool 12's steps onto the base faces; then the -y side (not exact mirror, live index). No parity/clippy run on parked/core-th beyond model-core clippy at the first stage; C++ needs g++-13 + full parity (096f115deb). NEXT: Fill faces, singularities Loft 3, wrap-text Wrap 1.
FIL38 PARKED STATE (12-21): branch core-fil38b (local, in core-pbase's repo; worktree core-ex31b removed, ymini2 dirs removed), base b3f445b50e, top c2a8aed8e8; patches /root/tmp/core/fil38-park2/ (5), scripts /root/tmp/core/ex31b-scripts (.p29.sh impeller-only parity with NOSHAPE_BLEND_DEBUG, .q38.sh / .q38t.sh face check: NOSHAPE_PARITY_SAVE + release CLI feature_rollback + query_entities created_by #38; .q38t.sh also dumps each round tool's faces with the debug patch /root/tmp/core/fil38-tooldump-dbg.patch). Impeller #38 at c2a8aed8e8: 97/258/162 (live 76/224/149), volume 120224.9 (live 119822.4), #29 unchanged 39/105/67, #43 ERROR Failed to fillet selections, #46 ERROR non-manifold, #38 6014 ms vs live 319 (19x), impeller 16.2 s vs main 4.3 s. S1 DONE on the branch: concave prism rounds meeting at a corner (prism_of / prism_corner) run on past the three-face ball and are cut at the plane halfway; past a mitre cut half_space AND the air side of the other round's plane wall (e8e9e8c8b5, removed the 9.69/6.35 planes); the tube round a REAL CYLINDER since c2a8aed8e8 (sections and the junction ball's contacts projected square to the axis; before it was an extrusion surface 0.3 um off, the earlier 'cylinder' claim was wrong): 287.03 vs live 286.28, y round 63.97 = live, edge-1 round 31.99 vs live 31.61. Main-only parity of S1: identical (nothing on main uses it). LEFT (S3 list): two mitre slivers per side at (-39.8, +-34, -8): plane 0.15 mm2 (the y round's bisector cut face) + cyl r42.5 0.29 mm2 (edge 1's tool 0.2 mm past x -40): the two rounds' profiles differ, a plain mitre leaves a gap. S2 PLAN (not started): live's one OTHER round 540.48 (box x 0.14..125.55, y 0.39..33.54) rolls along the loft side (edge 57), across the seam of the loft side and the transition face (edge 69) to x 0.14, and on round the convex tip (edge 67) to y 0.39; then SPLINE 9.44 (x -0.36..1.58, y 20.05..23.05) + OTHER 9.31 (x -0.36..2.61) hand over to the tube cylinder. Ours (tool dump): 57's loft stops at the crease ball (contact x 1.71, run-on to 1.065 of 57 on its extended supports); 69's tool is a revolved fan (sphere 11.18 visible) + crease loft (16.49) whose caps and wall side show (planes 5.04 / 1.14 / 0.02, bspline 6.91) and whose cap splits 57's round (6.94 = the rest of 57's 514.08 blend face); the tip is separate faces (88.35, 49.10, 1.93, 1.61, 0.14). Fix: ONE loft for 57+69 whose ball switches support at the seam (the support-run 'breaks' machinery, but lofted as one tool, not one tool per run), its end handed to the tube's junction by two small patches, the tip in the same face (S3). MISSING #37 TUBE SPLIT: live's Move face 2 keeps the tube as extruded pieces (seam y +-21.19, z -9.35); ours one cylinder (F20 7141.684), so live's EXTRUDED 4.50 + SPLINE 0.12/0.10 per side (3 of its 9 round faces per side) can't appear on ours without a Move face change. S4: speed 6 s -> 0.3 s (fan/crease/mitre Booleans, the per-round fuse fallback).
CLOSED 12-20: BSURF fix LANDED 0c8d00412b. #31 Extrude impellerraum face count = Parasolid artefact (DECISIONS e3050c7ef2): live splits the channel edges (within 0.3 um of R29.5) at 12 points of its own approximation; ours cross at ~60, only y=0 matches. cli-shell-gpf 88 -> 89 first at bool's 6e5f0c6785: noted to bool (live2 may count live's faces); core-bis + ymini dirs removed.
FIL38 PARKED 03:30 on local branch core-fil38 in core-pbase (d12536e889 + 2ac6e928ef clippy fixes; patch /root/tmp/core/fil38-park.patch, timing probe /root/tmp/core/fil38-tmpt-probe.patch). NUMBERS (ymini tlock, 4 interleaved release pairs, main 0f8a1317ec): #38 main 798-800 ms ERROR vs branch 5857-5897 ms OK (live 319); impeller sum 6037-6047 vs 12374-12444 ms. Time: 10-tool all-at-once fuse 2.2 s (occt_tree, fails) + one at a time 2.8 s (per tool ms 11 11 23 234 847 997 299 321 13 17: the two edge 59/57 side lofts 0.85-1.0 s each); tools fused first then one fuse: 2.6 s, 0 solids (worse). Full Mac parity vs main: same score 163/189, 2565/2681; only the impeller changes: #38 ERROR->OK 111/292/182 120147.4 mm3 (live 76/224/149 119822.4), #43 error text, #46 OK->ERROR non-manifold, #47 OK->ERROR overlap. #42 Fillet Bohrungen Flansch is already wrong on main (adds ~1195 mm3, live +304; live: 7 TORUS hole rounds) -> likely the real cause downstream. Faces (q38 probe, CLI query_entities created_by): 48 of ours (24/side) vs live 18 round faces; per side round area 964 vs live 946 mm2; edge 67 tip round leaves 2 bspline faces at z -2.4/-2.96 (x 123.8-124.9, 137 mm2) above the plate bottom z -4 where live stays <= -4 (tool sticking out past the flange wall: extra volume); tool cap planes left as faces (x -37 17.2 mm2, x 122 1.93 mm2). To resume: avoid OCCT on the side lofts (speed), trim edge 67's fan at the flange wall, then #42.
FIL38 ON THE #42 FIX (04:3x, core-fil38 rebased onto 7e3365501d, one impeller run ymini2): #38 unchanged (#42 is after it: 5863 ms, 111/292/182, 120147.4); #42 +302.3 mm3 (live +303.75); #43 ERROR Failed to fillet selections (2073 ms); #46 ERROR non-manifold (as before); #47 now a 5-face 6.4 mm3 fragment (worse). So #46/#47 come from #38's extra geometry, not #42. #42 FIX QUEUED 7e336550 (core-f5, branch core-f42): cliff_boss_blend (boss base, wall shorter than the round: torus over the wall's rim, trimmed by the plane's outline prism), #42 +303.73 vs live +303.75, full Mac parity: only impeller #42-#47 change, no Ok->Error.
DONE 12-19: FILLET5 fix landed cb49ef73a5 (Fillet 5 2393 -> 633 ms); qa closed P0 FILLET5 at 209a2beb22, cli-suppress-segv recorded as a parity slowdown (ruling 5110cf25b7); P2 FILLET-FAIL-BOUND-SPEED (29ece80fc1) stays open.
DONE 12-19: qa accepted.txt rows (cli-delete-gpf / cli-72L-died Fillet 3 + downstream, cli-suppress-stall Fillet 9 -> Ok; qa confirmed). Impeller Part 1 162 -> 163 is not 1d20689cbf (parent gives 163 / 118633.5; live 183 / 119670). An overflow-verdict skip was wrong: it broke suppress-segv Fillet 4 (OCCT builds it at the working scale after the as-is try fails). core-pbase probe reverted.
CLOSED: P0 CHAMFER3-SMOOTH-CHECK-SPEED (lead: correct behaviour change, TICKETS 96092a98aa; P2 CHAMFER-FAIL-RETRIES opened).
SNC SPEED (tlock A/B ymini, 4 interleaved pairs, /root/tmp/core/ab1.out, script ab.sh): main 8c1402968b sum 5.33 s (regen 5.38-5.41), branch sum 6.04-6.15 s (regen 6.21-6.32), +13-15%, under the 20% rule. Ansaugflansch 293 -> 800 ms, Flansch 728 -> 995 ms (both fail on both sides; the rest is our Rust paths + 2 op_fillet calls in Ansaugflansch, extended supports then body).
SNC CHECKS on 46a6857969: .ft.sh ymini2 green (sk 64+243, kernel 713, md 134, mc 159, model 839), clippy clean; g++-13 vibex9 OK; full Mac parity ymini2 vs 8c1402968b identical score 163/189, 2565/2681, only impeller features 31-47 differ (SNC faces); saved impeller copies = main (checked on b055478874). Scripts in core-snc: .pone2.sh (times) .pone6.sh (kernel profile) .pone8.sh (tlock) .pfull.sh .ft.sh .g13.sh.
different Macs: compare times only within one host.
Kernel/brep/C++: bool's gate + g++-13 vibex9. RULING f1bedcbd58: model-core-only changes need NO bool gate: full Mac
parity (190 docs) with 0 differences outside the target + model-core --lib + model --test all.
RULING 096f115deb: kernel changes confined to the chamfer/fillet builders (features.cpp + FFI) land on full parity +
kernel/model tests + g++-13 (no bool gate); build.cpp, boolean.cpp, shell code, brep still gate.
LANDED 12-15: bbf7ad549c F29-CORNER-FACES (39 faces).
LANDED 12-16: 620fafcacc, 8fc12e8036, f02326c3f0 (F29 speed; P0 closed by the lead).
P0 macOS merge-scope CI DONE 12-16: not a runner difference. Scheduled CI checks out refs/tags/last-green; run
 49735214800 tested 3e62ad14 (03:51), older than the fix 290e6a60a7 (05:57). workflow_dispatch 49749430058 (main +
 click logging, macOS T1 share 3/3) passes. No code change; core-p0 removed. Lead: qa reads the tag's commit from now on.
LANDED 12-16 12:00: c9e33dd2b0 (was a85f9f96) "Fillet 3's partial round folding past a line fills the crossed corner as
 live (16 faces), its line rounds between planes extruded" (TICKETS FILLET-OVER-TIGHT-ELLIPSE). c2-cov2 Fillet 3:
 16/39/25 = live (main 17/44/29), doc 16/16. blend_section.rs: (1) "crossed": a folding piece after a line starts where
 its fold-side contact crosses the line's (bisected, begun 20% back: closer, OCCT's Booleans fail), not when its
 contact also crosses the next line's (a pinch: c2-body-draft-naming Fillet 2 keeps pinch_corner); (2) prism: a round's
 line between planes extruded, not lofted; (3) fill_crossed_corner: cuts A-C / A-B / C-B straight in params, imprint
 (split_on dropped the tube's cut), drop the split faces inside the A/B/C box, two rim edges on one kept face joined
 into one edge and that face rebuilt (make_face_on_own_curves), fill_surface, sew. Checks: clippy, model-core lib 158,
 model all 829, full Mac parity ymini2 vs main 5eb24a081e: only the target changes (161 -> 162/189, 2563 -> 2564);
 c2-body-draft-naming F2 volume +0.0015 mm3 (same first difference). Dev time Fillet 3 ~500 ms vs main ~580-765.
 Residual vs live: fill 6.81 vs SPLINE 6.21, tube 31.47 vs 31.87, vertical cylinder 36.99 vs 37.19 (sum equal):
 live's B at ellipse t 0.470, ours at the exact contact 0.496; its A-C/A-B curves aren't straight in params. P3.
intro-simple Loft 1 stays PARKED (TICKETS LOFT-MID-KNOT 53f4436c11). Boundary 1 already matches.
genesis "1.5" stays P2 (lead 12-16, DECISIONS 12-14 T-junction ruling). Probe output: /root/tmp/core/t15.out.
QUEUED 12-16 15:30: 1fb4186d (was 29de2e9b73) "Fillet 29's V corners keep the edges they leave as they were (the front
 face's three arcs, as live)": corner.rs marks kept ends on sewn edges equal to old edges; features.cpp
 merge_faces_on_all calls keep_marked_edges. F29 39/103/65 -> 39/105/67 (live 39/107/69; crease 2/2 not copied).
 Checks: vibex9 clippy, kernel 709, model-core lib 158, model all 829, g++-13; full Mac parity only the target
 changes (162/189, 2564/2681); ymini2 same-host A/B impeller 6926 -> 6997 ms (+1%). If it fails: fix forward in core-cf.
 Tools: /root/tmp/core/cmp29.py live.json ours.txt; probe patch /root/tmp/core/c29probe.patch (TMPDUMP); core-cf .c29d.sh.
NAMING DRIFT (lead P0 -> bool): the 06:11 impeller translation (vibex9 ~/agents/bool-keep/imp28/) no longer resolves F29
 on main 12:00 ("Select edges or faces to fillet."), with or without c9e33dd2b0; a fresh one works. The 06:11 build was
 core-cf 737d363926 + my uncommitted Fillet 3 WIP, so it may be WIP names. bool's unit bool-bis on vibex9 tests it.
QUEUED 12-17 01:1x (core-var): 57a640f1 VARIABLE-SKETCH-STALE (user P0) "a sketch dimension set to a variable shows its
 new value in Show dimensions and in sketch_get". On skasm's dd950bcf64 (draft adopts values on every regen; landed).
 Sketch::adopt_solved (geometry + values + driven) in shown_dims.rs and ops sketch_state; ops target() (edits) takes
 externals' geometry + adopt_values only (full geometry there broke parity::a_text_expression_is_translated_as_one).
 Tests: GPUI a_dimension_label_follows_its_variable, ops e2e sketch_dimension_follows_its_variable; all ops 600 green,
 sketch, clippy. App check on the user doc (scenario /root/tmp/core/shots/var.json + run.sh, TMPDIR in a 700 dir):
 green 80 vs fix 85, shots /root/core-scratch/var-p0/{before,after}.png sent to the lead; it goes into the 05:00 release.
 If it fails in the queue: fix forward in core-var. When landed: remove core-var + vibex9 ~/agents/core-var/target.
LANDED 12-16/17: 93e76f8bfc (BSURF 1123 -> 398 ms) and 3ea2439f61 (translated features keep Onshape's id order).
LOFT-MID-KNOT stays PARKED (lead 12-16 18:2x; fits in /root/tmp/core/lk/arc.py).
LANDED 12-17: 218a79814b (was fcc0a2ed) knifehandle's Fillet 1 (32/32). Cleanup: vibe2 ~/agents/core-knf target and
 ~/tmp/core/{knf,ksaved} once trunk-hanger work leaves core-knf.
NEXT (lead 12-17 04:4x, in order):
 1. TRUNKHANGER-15-TJUNCTION-CONIC (2-day time box from 12-17 04:4x, staged lands per DECISIONS 12-14). Live face
    data requested (REQUESTS 12-17 04:35, live/core/trunk-15-1217/f15.json; not in at 06:57). Worktree core-knf.
    STAGE 1 (commit 8c9f73defa on main d179e6d7da, checks running 06:57: vibe2 .thchk.sh -> /root/tmp/core/thchk.out;
    full Mac release parity branch ymini2 -> th-pf-branch.out vs base core-pbase (d179e6d7da) ymini -> th-pf-base.out):
    blend_section.rs ball_tools `curved_corner`: three convex edges at a vertex, faces not all planes / edges not all
    lines. (i) normals independent: ball touching the 3 faces (new `ball_touching`, Newton on 3 Supports, also used by
    three_face_ball), each edge's end = its section through the ball (corner_ends -> `ends` in build, so lofts end
    there too; a curved edge may have the ball up to r/4 behind the vertex), tool = tetra cone centre->feet (x3r, or
    1.5x past the vertex) minus the ball. (ii) the T (normals coplanar: edges a,b collinear sharing x; c leaves along b
    sharing z; c's other face w tangent at q to a's other y): a's round rolls on between x and w in planes square to b
    until the ball touches z (bisected), lofted (8 stations), fused with the cone at that ball; b and c start there.
    Trunk-hanger: all 4 corners build (T balls 2.745 mm along, corner b ball 1.235 mm; tools ~3.0 mm3). Land if parity
    shows 0 other differences + clippy + model-core lib + model all (ruling f1bedcbd58); sphere corner is NOT right for
    conic sections (1.5 is CONIC rho 0.5): change to live's patch when f15.json is in.
    STAGE 1 STATUS: QUEUED d9c17446 at 07:24 from core-knf (0 parity differences vs main, 163/189 2565/2681; clippy clean;
    model-core lib 158/158, model all 830/830). If it fails in the queue, fix forward from core-knf first.
    Stage 2: edge 89 ends at a junction with straight edge 36 at (-27.5,-3.75,9.58) (junction(): rolling_ball on the
    straight edge's supports); its stations run to 1.073 of edge 89.
    STAGE 2 (worktree core-th2 = stage 1 + WIP with TMPT probes; patch /root/tmp/core/th-wip-0820.patch; probe .th1m.sh
    on ymini2, logs /root/tmp/core/th1N.out, full log ymini2 ~/noshape-host/tmp/core-th2-th/dbg.log). LIVE DATA IN:
    /root/onshape-research/live/core/trunk-15-1217 (index.md, f15.json): 57 faces all SPLINE 2x3 rational, NO corner
    patch anywhere (rounds trimmed against each other) -> stage 1's cone-less-ball corner tools must go eventually;
    T: groove round ends on a cross-section at y=10.25 exactly, branch round SaCOG runs on to y~12.3-12.7; kinks
    (-27.5,+-3.75,9.584): stepped ends (0.1-0.2 mm edges); 9 three-edged fade faces (apexes listed in f15.json `fades`).
    WIP pieces: (a) `fades(end)` (convex free end with tangent faces vanishes); (b) `kink_at`: two convex chain edges at
    a vertex with no shared face, not tangent (edges 89/36, 78/34): no junction ball; both run on (stride r/4) until
    the section is past the other edge's square end plane (`done`); (c) after the station loop: drop interior stations
    whose centre/contact is past a junction section's plane (fixed the inside-out loft of edges 12/114; first version
    testing all wire corners dropped 6 stations on some edges and broke R3.5 edges 4/67: narrowed, result pending th16).
    PROBE ON VIBE2: core-th2 .th1v.sh (doc from /home/ngyekta/parity/models, dir vibe2 ~/tmp/core/th2v, dbg.log
    there), logs /root/tmp/core/th17-th28.out.
    FIXED 12-17 09:2x: (1) fade-apex lofts: new `loft_to_points` (loft without the end vertex + [vertex, next] piece,
    fused) as the fallback when the loft fails (also the run-on `all` loft); the apex pieces build (valid, ~0 mm3).
    (2) edge 23 + twin: the junction section's side on an Extruded support was a Line (straight-shortcut) among the
    stations' cubic splines -> ThruSections failed; ball_section_deep's `side` now builds Extruded sides as the
    interpolated spline even when straight (check parity: changes every swept-support side that was a line).
SMOOTH DONE: 8aadd4bc LANDED 22:24 as 9c52b92be6 (retry out). qa on it vs v0.4.102: OKERR clean (dock, AppleWatchDock SAME;
 cli-delete-gpf only Fillet 3's message), speed under the bar, A/B 187 CONFIRM docs ok. Held T1 + P1 FILLET-SMOOTH-MIX-RETRY open.
MOVEFILL LANDED 9ac8d3f982 (a1d37f88). Cleanup: core-cf untracked .*.sh; Mac ~/noshape-host/core-imp.
qa FYI 12-18 (not a hold): tickets/cli-shell-gpf Part 2: v0.4.102 88 faces/235 edges/143 vertices 53629.13 mm3, since
 800b8f77 89/238/145 53629.43 (17 features same status); suspect a fillet commit since v0.4.102 (5f6ad0e52e corner
 balls?): diff faces, find the commit, check which matches live (ask qa for live's count). After #38/trunk-hanger.
FIL38 (12-18 02:15; P1, NEXT after live2's capture): c2-impeller-loft #38 Fillet Ansaugflansch zum Gehaeuse (r 3,
 tangentPropagation, allowEdgeOverflow false; live 119822.4 mm3, 76 faces) fails. CAUSE (OCCT probe on vibe2
 ~/tmp/core/chfi: chfi.cpp, ball.cpp, dih.cpp, syn.cpp, build with g++-15 against /opt/occt static libs in a
 --start-group; part imp37b.brep): the tube/underside edge (line, V 22.6 deg) tangent-chains onto the spline edge of
 F17, the Loft Gehaeuse's 63 mm2 BSpline transition (19x4 poles: top arc of the R32.5 circle at x 0 -> line x 10 on
 Top); V opens 22.6 -> 55 deg along it. OCCT: StripeStatus 2 (WalkingFailure), the cylinder segment computes, the
 spline segment fails; r 1 fails, r 0.3 passes. At x=0 the 3 mm ball's tube-side contact (z -9.28, y +-21.1) sits on
 the F17/F16 seam and lands on F16 (loft side BSpline 111x4, 12293 mm2), not adjacent to the edge. An analytic
 look-alike (tilted plane instead of the loft) passes in OCCT.
 SYNTHETIC (core-probe features_c::probe_loft_fillet, script .loft.sh, NOSHAPE_RB_HOST=ymini): circle R32.5 centre
 (0,-34) on Right split at (+-21.19,-9.355) -> U on Top (line x 10 y+-30, lines to 82.4, arc centre (96.75,0) through
 (130,0)), Loft start NORMAL_TO_PROFILE 1; plate x -44..140 y+-40 z -4..0 Add; rod circle extruded 40 mm to -x Add.
 Ours: 441256.42 mm3, 13 faces (tube 7141.684 = impeller's), fillet y +-12.5 alone/both: "Unfilleted edge overlapped
 by fillet." live2 has the same spec (02:13): volume/faces after the rod, 6a one edge, 6b both, fillet faces.
 LIVE (live2, /root/onshape-research/live/core/impeller-fillet-1218, index.md): synthetic step 5 = 13 faces,
 441301.157 mm3 (ours 441256.42, -45; transitions 66.563 vs ours 65.98). Tube edges alone (6a/6b): live FAILS
 "Adjoining edge not filleted." (ours "Unfilleted edge overlapped by fillet." -> side T1 with the #38 fix, lead OK).
 6c all 7 concave z=-4 edges (2 tube lines, 2 transition splines, 2 loft sides, loft tip): live FILLET_FAILED too.
 So the synthetic does NOT reproduce live's #38 success. KEY DIFFERENCE: live's #37 tube is NOT a cylinder: Move face 2
 extends each loft face back as its own EXTRUDED piece (3x2107.329, 2x409.863 = 7141.7), seams at y +-21.19 (z -9.35)
 in line with the transition/loft seam; live's #38 round (cylinder 286.28 x -40..0.01, y -23.05..-20.05) leaves an
 EXTRUDED 4.501 sliver to that seam and hands over via SPLINE 9.439 + OTHER 9.310 + tiny splines 0.12/0.10 to an OTHER
 540.834 round along the loft (x 0.14..125.55). Ours merges into ONE cylinder (F20 7141.684; ours #37 52 faces vs
 live 63), and live fails on one cylinder too. Probe now: tube made by Move face TRANSLATE 40 mm -X of the loft's x=0
 cap (core-probe probe_loft_fillet, run -> /root/tmp/core/loft6.out). NEXT: if ours makes a cylinder there, ask
 live2 (via lead if live2 > 200k) for 6d = that Move face variant + fillet all 7 (faces, status); the fix is likely
 Move face keeping live's per-face EXTRUDED pieces (then our fillet on them), not the fillet builder alone.
 trunk-hanger stage 2 PARKED 16:40: th-wip-1640.patch adds (on top of the 14:18 state) loft_to_points dropping balls
  bunched < 0.5x median gap (fixed all fade-to-point self-intersections), the same drop next to junction sections,
  deep 0.05r for any Extruded support. Offline per-tool probes: tf9.out; last run th34.out (not yet read).
    STATE 12-17 14:18: details in git history of this file (4a8250f844) + patches th-wip-1400/1640.patch; open: final
    Cut by 58 tools fails (BOPAlgo_AlertBuilderFailed), tf6.out per-tool plain->scaled trace unread; remove all TMPT after.
 2. BSURF: CLOSED 12-20 (see top).
 Settled 12-17: pipe Boundary Top/Bottom INFO = live (no fix); singularities Boundary 398 ms < live 1370 (P1, item 2).
Cleanup when F29 work ends: core-hd2 (lead: remove after this handoff lands), core-f15 (uncommitted CORNER3 debug, never land) (untracked .pb.sh .pbp.sh .dmp.sh), ymini ~/noshape-host/tmp/core-cf,
 ymini2 ~/noshape-host/{tmp,agents}/core-{cf,pbase}, vibex9 ~/agents/core-cf; core-cf untracked .*.sh.
PARKED: core-se ba397f6128 WIP split-edge sense (ruling aebefa2d6a; TICKETS SURFACE-SENSE-PARASOLID P3).
OLDER QUEUE:
1. F29 TOPOLOGY (c2-impeller-loft "Fillet Stevenrohr zum Halter", RULING 9eb5e47488: core owns its whole time; lands only
   if no slower than the old path; gap to live's 57.5 ms is a P0 after the topology). Live: /root/tmp/core/live29.txt
   (39 faces). OLD path (main): 45 faces, valid; per side vs live: face 30 7.9709 (live 7.9946, to x 5.026), long 8.5762
   x to 6.724 (live 8.9186 to 7), short 2.3133 (live 2.7077), extras: plane 0.2027 (t's wedge cut 0.1r short of the
   three-face ball's section), plane 0.3864 (u's LEAN cut), free-end sliver 0.0208 (x 0.085..0.446; live long from 0.704).
   Earlier variants (branch core-f29-s2-wip): exact wedge TMPE=0 53 faces + 2.8 s fuse; u uncut / joined / full wedge
   worse or fail. Live topology: crease JhJ from Ih (7, .634, -44.544) on the x=7 face to JhE (5.026, 1.141, -42.655)
   on face 30's extension; u round edges JhV (y=0 seam), JhZ (x=7), JhJ, Jhd, Jhh; t round JhR, JhN, JhJ, KhZB+KhVB.
   CREASE-SURFACE SPLIT tried 12-15 (worktree core-s2, branch core-f29-s2 WIP 12ee9fa24d on stage 1; probe .k29.sh on
   vibex9, env TMPK [+TMPO=<r>]): rounds_crease now also returns both ball centres per point; crease_face lofts rulings
   from each crease point away from the two centres' midpoint (radical plane); t (exact wedge) and u split by it with
   keep_by_face. RESULT: all fail "Failed to fillet selections." (body fuse not valid: "section blend: boolean valid
   false"). u without its plane cut keeps a 1.53 mm3 run-on (base 0.86); with the plane kept (TMPO 0/0.3/1 r) the
   far-point side test keeps the wrong u piece at O=0 (0.176 vs 0.407); 16-17 s per run (base 5.9 s, vibex9 debug log).
   10:2x TMPG (largest piece; WIP 2nd commit on core-f29-s2): u keeps 0.407 at O=0 / 0.805 at O=0.3; t+u alone fuse
   valid (1 solid, 14 faces) at O=0.3, fails at O=0; the body fuse still fails both; 26-28 s per run on vibex9.
   NEXT (if pursued): pick pieces by a point inside the round's own section, not a far edge point; find why the fuse is invalid
   (coincident crease faces of t and u: try one k::split of both tools by the face, then fuse the kept pieces before
   the body); if Booleans keep failing, build the corner's faces directly (sew) instead. T1 on faces/areas.
   A SCORE cause covering >= 3 docs goes ahead of the corners.
0. (lead 12-15) If qa files a P0 naming 7202353f27 (Shell's spline quarter circles built on exact ones; cli-fillet-segv
   Fillet 4 1750 -> 3350 ms in v0.4.99/100): first, fix for the 17:00 cut with an alternating A/B on a release build.
DONE 12-14: TICKETS 988bed7bca (FILL-PLATE-EDGE-KINDS, FILL-SHAPE-AREA; recount 5 < 10, Fill (a) shelved). EDGE
NAMING closed for core: live2 probes show ours names as live; enclosure s133 / ue470 s151 are end-on edge picks in ortho
views (psui). trunk-hanger "0.75" message is downstream of "1.5" (P2). Impeller Stevenrohr is item 3.
SCORE note: lofts-projected after Fill 5 differs at Loft 2/3 ("Surface 4/5" 1/4/4 vs live 1/3/3) and Boundary surface
1 (569.81 vs 590.55, edges 4 other vs 2 line 2 other): separate causes.
TODO: TICKETS note WORKSHOP-PIPE-BSURF-RELAXED (lean landed; rest PARKED: shared edge 18 deg off, Bottom u1 29 deg).
Cleanup later: vibex9 ~/tmp/core cli-*/pm-*, ~/agents/core-pipe/target; Mac ~/noshape-host/tmp/core-pm37{,m}, core-c3.

## FIL38 S2: what live builds at the tube / transition / loft-side corner (12-22 01:3x UTC)
mm, +y side; -y is the mirror image. Read from live38.json's vertices and edge midpoints against OUR #37 body
(run/s37.brep = STEP of rolled-back #37, probes run/{area,seams,ball}.cpp, built locally against /root/occt).

### The volume gap (ours 120224.9, live 119822.4) is geometry, not the integrator
Read back from STEP, the -y side round (run/b38.txt face 11) has no edge for v 0.139..0.265 of its wall side (~16 mm), edge
tolerances to 0.12 mm; "Loft Gehaeuse" reads 11695.2 there (11756.1 in session, live 11663.7). Cause: the Boolean fuse of
side lofts that are TANGENT to the loft wall. face_moments needs no fix.

### Faces round the corner (#37, run/seams output)
f14 plane z -4 | f20 tube cylinder | f18 transition | f12 loft wall. e90 tube line y 12.5; e91 f14/f18
(0,12.5)->(6.684,26.231); e77 f14/f12 (= chain edge 57); e97 f20/f18 at x 0, tangent;
e76 f12/f18 crease (0,21.186,-9.355)->(6.684,26.231,-4), normals 0 deg apart at the tube end, 11/30/54/79 deg along it.

### Live's four faces per side
Ball centres at z -7, r 3, so a centre's plane contact is straight above it at z -4.
1. Tube CYLINDER, to the ball c01 = (-0.3581, 23.0489): there the ball on the tube also touches f18, a hair from e76
   (f18 3.0000 at (1.415,21.574,-8.919), u 1.0004). At x 0 (S1's junction ball) it is 0.22 mm INSIDE f18: S1's error.
2. SPLINE 9.439: the ball at c01 turning from its tube contact to its f18 contact (1.4534,21.6073,-8.9082): about a sphere.
3. OTHER 9.310: ball on the plane and f18 (extended past e76), c01 -> c12 = (0.1375, 23.8223).
4. OTHER 540.48: ball on the plane and f12. Contact reaches e76 at (3.7671,23.2934,-7.1185) (= S1's ball
   (1.7114,25.4752,-7), right), but the round goes ON over f12 extended to c12, trimmed by f18:
   (3.7671,23.2934,-7.1185) -> (2.5902,22.0992,-7.3342).
3 and 4 meet in a mitre (0.1375,23.8223,-4) -> (2.5902,22.0992,-7.3342), mid (1.979,22.5371,-4.9968): planar to ~0.01 mm,
in the vertical plane through c12. c12 is 3.07 from e76: the ball does NOT pivot on the crease (S1's crease_sections).

### Plan (not coded)
- crates/kernel/cpp/blend_direct.cpp already takes concave ("added") tools; sections() only calls it for cuts. Use it for this
  chain in place of the fuse (also the 6 s: the side lofts' fuse is ~1 s each). Tool sides must lie on the part's faces:
  deep = 0 along f12, sections past the contact only where f18 trims the round.
- Tools: tube prism to c01; section at c01 revolved to f18's contact; ball on f18-extended c01->c12; ball on f12, then on
  f12-extended back to c12. Neighbours share ONE planar end section (the builder drops coincident planar caps as
  "internal"). At c12 that section lies in the bisector plane, an ellipse arc (r / cos(half the turn), r).
- Round 4 as one surface: loft once, cut the on-f12 and trimmed-by-f18 tools from it, unify after.
- Loop: NOSHAPE_DUMP_OPS + kernel tests/crash_inputs.rs replay blend_direct without a regeneration.
- Checks: per side 286.28 / 9.439 / 9.310 / 540.48 and the vertices above. Then S3: 540.48 also rounds half the tip
  (to x 125.55, y 0.39), and the slivers at (-39.8, +-34, -8).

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
