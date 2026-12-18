# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-17 17:18 UTC.

## RESUME HERE (12-17 23:10 UTC)
- LANDING: stack e032f8953d + 5ea7d413ba + 524432cb4c (family fix, T2 + work bound, SHELLS_KNOWN 1b21/e114 per lead
  (a)) QUEUED (unit bool-land-fam, /root/bool-scratch/land-fam.out); the lead reports the land.
- bool-batch on top, ONE gate for all three: gate-v4 "ce" on 7d152a3160 (unit bool-gate-ce, /root/bool-scratch/
  gate-ce.out, started 23:08, ~3 h; first line checked: sha 7d152a3160). Earlier gates "speed"/"ell" were stopped for it.
  - fb0d94a883 speed: no ours on many-slab fuses with free-form simple slabs (1b21 5.7 -> 4.4 s Mac).
  - ce135aaf44 by_quadrics: ellipse pcurves on offset cylinders interpolated (interpolated_pcurve() in add_pcurve);
    T1 shell::a_tilted_counterbore_step_shells_directly.
  - 7d152a3160 by_quadrics: quad::split_crossed_rim (removed plane's rim whose offset loop crosses its own: a kept
    face meeting it concavely; rim = face less offset loop + the offset loop less the face, reversed, via one ReShape,
    history merged); T1 shell::a_removed_face_meeting_a_kept_one_concavely_shells_directly; planes_and_slabs_agree's
    "a rim past its removed face (quadrics)" now builds = OCCT's offset (volume + face count), test updated.
  x86 (vibex9) shell:: T1s all pass with the three. On pass (knurl-only CHECK = pass): land after the stack lands
  (rebase, stat, `git diff --name-only origin/main HEAD | xargs touch -c`, land.sh unit, NOSHAPE_LAND_QUEUE_HOST=vibe2).
  gate-v4.sh takes the WORKTREE NAME (bool-batch) + full sha.
- (B) PARKED (lead 12-17 23:17): live keeps a partial sliver at 1b21's hole (20,-20) top: TICKETS
  SHELL-PARTIAL-VANISH-SLIVER (P2) has live's faces and the build outline.
- DONE 12-17: face-count check = live's import splits a pinched face (P3 IMPORT-SPLIT-PINCHED-FACE); seams internal
  only (no display polyline -> no hover/pick; ops/FeatureScript counts use shown_topology), noted in that ticket.
- NOW (12-18 00:20): SPEED-SHELL-96-SLABS. Mac (bool-mt, 1b21 faces 11+12, 1 mm, Auto) on the stack 7d152a3160:
  Shell 2.42 s (Mac under the slot; the ticket's 4.4 s was the speed gate's run), result 18615.457 mm³ / 48 faces.
  quadrics fails in 36 ms, slabs 2314 ms: tools 78, not ours 129, fuse_tree 1.17 s (succeeds), fuse lap 1388, then
  about 700 ms of checks + common + unify. sp2e levels (ms, faces after): 96->48 134 (598), 48->24 240 (590), 24->12
  147 (585), 12->6 223 (567), 6->3 128 (504), 3->1 196 (290), 2->1 97 (333); compose 4; common 548; unify 66. The time
  is spread over the levels, so pairing alone can't make it 10x faster. The common (548 ms) is the biggest single step.
  Tried X_FLAT_POINT (bool-mt): merge a plane-plane edge whose offset is a point (edge 15 = kept face 5 x REMOVED
  face 13, offset length 2e-17) into one vertex, as the tangent case at "A tangent edge whose two corners are one".
  It gets past edge 15, then: split_crossed_rim "loops overlapping", repair "a new edge's way not found", the wall
  invalid at many places, including the (20,-20) sliver (B), which is on 1b21's body at every thickness. So the
  direct route for 1b21 needs (B) (parked) first: NOT a cheap speed fix. Next: from the level timings, decide on
  spatial pairing in fuse_tree (pairs now in list order) and on trimming the 700 ms of checks; report to the lead
  with "direct builder needs (B)" as the decision point.
  bool-mt: branch bool-mt-speed = 7d152a3160 + env-gated X_FLAT_POINT / X_TREE_T (never land); the older
  experiments are kept as commit bool-mt-exp ("WIP bool-mt experiments"). Scripts .sp1.sh / .sp2.sh (dumped_shell_probe,
  case in ~/noshape-host/bool-keep/sp2).
- GATE "ce" (7d152a3160): built 23:44 (2118 s), shards done 1643 s at ~00:15; read gate-ce.out for "== GATE DONE".
- Slab-route side finding ticketed: SHELL-SLABS-TILTED-STEP (P2).
- PLAN 0.1 mm (12-17 21:20 UTC, sent to the lead, not started): build the inner wall directly instead of fusing slabs.
  0. First: why BRepOffset_MakeOffset (route "offset") refuses 1b21 0.1 mm in 1 ms (NOSHAPE_SHELL_DEBUG reason). If a
     precondition, not a real failure, the offset route may already build it: cheapest.
  1. Else extend by_quadrics (our direct builder) to free-form faces: each kept face's inner face is its offset
     (analytic for quadrics, Geom_OffsetSurface for B-splines). An edge between TANGENT faces needs no intersection:
     the inner edge is the edge moved along the shared normal, exact at any thickness (this is the case that breaks
     OCCT's slab fuse). Only non-tangent edges intersect neighbouring offset surfaces (GeomAPI_IntSS). Removed faces
     close with side walls as by_quadrics does now; the wall is result = outer cut inner (or sewn directly).
  2. Order: after quadrics, before slabs; slabs stay the fallback. Targets: 1b21 picks 0.1 mm 84 f 3170.947, 0.5 mm
     73 f 15544.014; 0f8/ca43 80 f; 1 mm unchanged (49 f 18598.695). Also expected faster than slabs (no 92-slab fuse).
  FOUND (0), 12-17 21:54 UTC, Mac bool-mt .vs19-21 (vs19-21.out): route "offset" = BRepOffset THROWS (a real failure,
  1-4 ms). by_quadrics already offsets 1b21's B-spline faces; it refuses the picks only on "two removed faces meet"
  (faces 11+12 adjacent, shell.cpp ~5811). With face 12 alone at 0.1 mm it builds the whole wall (offsets, corners,
  edges, faces) and fails only "the wall is invalid": BRepCheck face status 27/22/32 at x=20 mm, y=+-20, z=+-9.8/
  +-11.5 mm (8 corners), edges InvalidCurveOnSurface/SameParameter (8/11); "repair: no crossing found". At 1 mm face
  12 alone it refuses "an offset edge vanishes" (edge 15, planes 5/13). So (1) becomes: by_quadrics with removed
  faces meeting + those corners, not a new free-form builder.
  STATE 12-17 22:10 UTC (lead: removed-faces first, then the corners; each through the bool gate):
  - X_RR (bool-mt: skip the "two removed faces meet" refusal; the edge between two removed faces = the original
    edge, both at offset 0): 1b21 picks 0.1 mm then reach the same invalid wall as face 12 alone. 0.5/1 mm stop
    earlier, "an offset edge vanishes or turns round" (edge 52 faces 13/28; at 1 mm face 12 alone edge 15 faces
    5/13): a short opening edge whose offset shrinks to a point. Not testable alone till the corners build.
  - The corners: body = 4 counterbored holes along z at (20, +-20) mm, top and bottom: r=6 and r=7 cylinders joined
    by a plane tilted 30 deg (normal (0,+-0.5,+-0.866)); at hole (20,-20,top) the step is a tiny plane (face 3,
    2.85 mm2) + a degree 1x8 B-spline (face 1). Wall (NOSHAPE_SHELL_DUMP quadrics-invalid.brep, probe
    shell::body_faces_probe in bool-mt, X_NEAR=1): invalid faces = the r=6.1 offset cylinders (all 4 holes), the r=6.9
    ones (3 holes), and face 7 (tilted plane's offset at the B-spline hole, NEGATIVE area). Bad edges = ellipses
    (GeomAbs 2) tilted plane x offset cylinder, curve-on-surface 3-8 um off (tol 0.11 um). Invalid at 0.1-0.4 mm
    alike (general, not thin). ShapeFix FixSameParameter (X_FIX_SP) and refit_loose_pcurves (X_REFIT) on the wall
    don't make it valid: the wires there are wrong, not only tolerances. Next: read how by_quadrics builds the
    ellipse edges / their pcurves on the offset cylinders and face 7's wire (GeomAPI_IntSS at shell.cpp ~6841/7067).
  - 12-17 22:45 CAUSE + FIX (synthetic tilted_counterbore(), bool-mt .cb1-7): GeomProjLib::Curve2d of the closed
    ellipse on the offset cylinder ran 3 um off (tol 0.1 um); status 27 on those faces is only BRepCheck_Analyzer's
    follow-on of the edge failures. Fix ce135aaf44 (above). 1b21 face 12 at 0.4 mm still invalid, 2 other causes
    (bool-mt X_FACE_DEV prints faces' wires, .cb8 -> cb8.out):
    (A) removed face 12 is a thin L strip (1 x 33 mm along the slope at x 59-60 + 3.15 x 60 mm); its end edge at
        (60, 10.43, -1.93) mm (1 mm, uv u=0.13102) meets kept face 27 (perpendicular) CONCAVELY: 27's offset lands
        0.4 mm past face 12's end, the band's inner loop crosses its outer (IntersectingWires 22). Probe
        shell::concave_removed_end_probe (a step block, lower top removed) checks whether quadrics does this case.
    (B) hole (20,-20,top): the step ring there is a B-spline (face 1, ruled, seam 1.2 mm) + tiny plane face 3; the
        offset B-spline face's wire is one rim + the seam edge both ways (the other rim missing: NotClosed 28), and
        face 3's offset has 2 wires (closed B-spline + 2 ellipse arcs) BadOrientationOfSubshape 32.
  - Mac scripts .vs19-27 (bool-mt), outputs /root/bool-scratch/vs19-27.out. bool-mt experiments (env-gated): X_RR,
    X_FIX_SP, X_REFIT, X_EDGE_DEV, X_NO_SPLIT_FREE, X_TREE_DUMP, offset error print.
  - Slab route at 0.15/0.4 mm returns a too-small plain result (60.8 / 2527 mm3) but by_slabs' check catches it
    (the overshoot retry runs, then fails): no wrong result reaches the user.
  Not chosen: our brep Boolean for the thin pairs (both failing pairs hold a B-spline slab; brep is planes/cylinders/
  cones only, free-form Booleans are a far bigger build); per-neighbourhood fuse (still OCCT on the same tangent pairs).
- LIVE numbers (shell-fuzz-1217): 1b21 1 mm 49 f 18598.695; its picks 0.5 mm 73 f 15544.014, 0.1 mm 84 f 3170.947
  (all 22-27 ms); bf37 52 f 118 e 40309.664 (only 4.9 under the body's 40314.591: asked live2 whether it hollowed);
  34128 83 f 3174.773; 0f8 80 f 3178.177; ca43 80 f 3178.213 (9-36 ms). 0f8/ca43 are synthetic (core's fuzz seeds
  3000-3029, 11-01, byte-identical in /root/core-scratch/shellcorpus), STEPs in /root/bool-scratch/live-steps.
- Tickets landed: cb24e762db, 5f5c0fe5d2, c0479f3057 (SHELL-FAMILY-THIN, SHELL-FAMILY-REFUSED, SPEED-SHELL-96-SLABS);
  earlier SHELL-LIP-BEHIND-REMOVED-FACES, SHELL-TWO-VALENT-VERTEX (P2). Progress during a long Shell: pending.rs overlay
  after 900 ms (code read, not watched in the app).
- Overshoot-first dropped (changes 2286404a's wall); x86m5 numbers: 1b21 21 s wall loaded, 2286 14 s, bf37 refused 28 s.
- Mac tree bool-mt: detached 158529542e + accessor/T1 copies + probes + skip + X_NO_SPLIT_FREE + X_TREE_DUMP (old WIP
  saved /root/bool-scratch/bool-mt-old-1900.diff). Scripts .vs14 (1b21 laps), .vs15-18 (0.1 mm dumps / pair probe).
- Repro: Mac bool-mt scripts above; x86 bool-batch .x86m.sh (family + 1b21 picks at 0.5/0.1; needs the probes diff
  applied: apply, start rb.sh, revert after the sync). Family members other than 1b21/ea88/8690 only on vibe2/vibex9.
- Later: SHELL-TWO-VALENT-VERTEX, SHELL-LIP-BEHIND-REMOVED-FACES, SLAB-REDO-NEAR-EMPTY; cleanup worktrees bool-bench,
  Mac bool-keep dirs, vibex9 ~/tmp/bool (perf1.data), /root/bool-scratch/t31, vibe2 ~/tmp/bool c1-05/c1-01.
- TOOLS: Mac NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash <script> from bool-mt (write only under
  ~/noshape-host). Shell corpus: vibe2 ~/agents/bool-corpora/shellcorpus/cases (face numbers from 0).

## Earlier (12-13 14:0x UTC): 1663 stack LANDED
- LANDED: f19e627a (599 + Windows heal) as 6a861201 10:45; volume switch 3a1d4b39 (df314786c2). Worktrees bool-winprobe/
  winfix/599/volume, branch bool-winprobe, host copies removed (winfix probe diff /root/bool-scratch/bool-winfix-probe.diff).
- 1663 + 2115 + tolerance retry LANDED (c2fa9d2431, b3562394cf, 06ef6465e5); worktree bool-1663, vibe2 bool-1663-gate
  and ~/tmp/bool/shf removed. Was QUEUED 88ddf506 (12:28, bool-1663; lead: no re-gate). Gate PASS rc 3 (replay 4911->4910,
  models 157 = main, shells 2 vs main 3: abf39 now = OCCT). The -1 (shfall 7c92b1d0) = the retry re-running OUR Boolean at
  fuzzy 5e-7: ours declined there, last path read "declined" (in the app: OCCT fuzzy replaced ours). Fixed: keep_tolerances
  only when last_boolean_path() != "rust" (Mac: case taken again, T1 tolerance_growth ok); + clippy literal in kernel_robustness.
  AFTER IT LANDS: remove worktree bool-1663 + vibe2 ~/agents/bool-1663-gate; vibe2 ~/tmp/bool/shf (case + binary k) delete.
- 767df955 CLOSED (box, 10:22): three stacked layers, the third not ours to derive. (1) section 1072 vs input edge
  [46,61] 4.47 um apart (TWOFIX: section split reach max(band)). (2) then non-manifold: at each corner arg 3's cylinder
  face 21 and arg 5's B-spline face 36 (NOT one surface: 0.25 mm apart elsewhere) bound the same triangle (pieces
  48/82, same 3 edges, each 1.4 um off the other's face); each classed inside the other's solid, both dropped
  (LENSFIX: keep one -> taken). (3) then ours 342 F/797 E/465 V, 13430.504 mm3 vs OCCT 350/789/449, 13430.002: at 8
  of 16 corners (x 13/14/26/27 mm, y +-20, z +-8) OCCT keeps a small piece of arg 10/22/23/26's Face0 and merges our
  4.2 um vertex pairs into 12-26 um vertices; we bound that 0.5x0.5x0.25 mm corner by the other tool's surface (0.25
  mm off) -> +0.0625 mm3 each. Keeping the other lens piece moves 0.01 mm3 only. No live value (bool-corpus).
  Probe diff /root/bool-scratch/bool-mt-probe-767d-lens.diff (TWOPROBE, NMPROBE/NMPIECE/NMSURF, TWOFIX, LENSFIX);
  bool-mt .probe-two.sh on ymini; dumps ymini ~/noshape-host/bool-keep/lensout + /root/bool-scratch/lensout.
- FAN-OFFSET-SLIVER CLOSED again 12-13 10:26 (lead's box): live's 4 extra 0.7 um edges are Parasolid's placement
  of a near-tangent meeting, 46 deg round the R4 circle from ours and OCCT's; no rule yields it (TICKETS row). Case:
  vibe2 ~/tmp/bool/fan/one (recorded with NOSHAPE_RECORD_BOOLEANS on a parity run, NOSHAPE_PARITY_ONLY).
- GAMMA-2UM-ROUND-SNAP CLOSED 12-13 10:35 (lead's box): live's snap of the lower round onto the upper's surface (2.5 um,
  inside the STEP's 5e-6 uncertainty) is Parasolid's tolerant merge; OCCT's fuzzy 5e-6 (+68 mm3) and unify linear tolerance
  (no change) don't give it (TICKETS row). Probe: /root/bool-scratch/bin/usdtol.cpp (link: g++ 15, --start-group libTK*.a);
  bool-mt brep_replay.rs SHOW_OCCT prints OCCT's unified counts; cases vibe2 ~/tmp/bool/gam/{one,fz}.
- BOOL-COAXIAL-HOLE-CUT CLOSED 12-13 12:5x (box): four stacked near-tangent layers, each a ~2 um reach past ours (TICKETS
  row has them). Linux OCCT leaves Part 3 whole at fuzzy 0..5e-6 (serial/OBB too), 9/21/14 at 1e-5; Mac right. Probe diff
  /root/bool-scratch/bool-mt-probe-coax-layers.diff (ARCMID, ANAEE/ANAEE10 section-edge reach, DUMPFACE/CYCPROBE region
  dump), script /root/bool-scratch/probe-coax.sh, OCCT probe /root/bool-scratch/bin/cutfz.cpp (fuzzy list; SERIAL/OBB/GLUE).
  Cleanup: vibe2 ~/tmp/bool/coax (ops binary, rec/, one/, faces, cutfz), ymini ~/noshape-host/bool-keep/coax + shf.
- TANGENT-SECTION-MARCH CLOSED 12-13 13:1x (box; TICKETS row): ours traces OCCT's 4 curves only with the tangent gate
  at 1e-4 (now 1e-2), then the pair still has a 4 mm section along the housing's top edge (the along-edges class): two
  lead rules for one pair. Case ymini ~/noshape-host/bool-keep/tan/one (5fc7ca84cdc683ec; its Boolean: ours 19/53 vs
  OCCT 15/43 unified, the app's path rust = live at that feature); vibe2 ~/tmp/bool/tan (rec/, delete when done).
  Probe scripts /root/bool-scratch/.probe-tan{,2,3}.sh, diff /root/bool-scratch/bool-mt-probe-tan.diff.
- TANGENT-SECTION-MARCH: lead 12-13 13:2x "keep it closed".
- NEXT (lead 12-13 14:0x): real-document Shell speed. RANKING DONE (shellrank.py: feature_list regen_ms + NOSHAPE_SHELL_DEBUG
  paths over qa's 190 + 8 private docs, /root/bool-scratch/shellrank.txt): real docs have NO hang / OCCT fallback; slowest
  impeller "Shell Gehäuse" 3.0 s vs live 29 ms (only 0.55 s in its quadrics path: the rest is outside the path timer,
  pre-checks in op_shell_solid_unbudgeted or ops-side), rings Shell 1 2.1 s (quadrics 1.25 s, no live time),
  parting-line 0.44 s (live 13), snap-hook 0.38 s (live 6); vibex9 ~3x loaded. IN FLIGHT: Mac release re-time, unit
  bool-shtime-mac (bool-mt reset to main c2fa9d2431, probes saved /root/bool-scratch/bool-mt-probe-1213-1330.diff),
  script ymini ~/noshape-host/bool-keep/shtime-mac.sh -> /root/bool-scratch/shtime-mac.out (3 runs each: Shell rows ours
  vs live + path times; outputs ymini ~/noshape-host/tmp/bool-sh/). Then profile where Gehäuse's 2.5 s go (Mac sample or
  laps around the pre-checks), fix, then rings Shell 1. Bar = live/OCCT result, gate unchanged, one-gate box.
- Fail chain PARKED (lead 12-13 14:0x): TICKETS SHELL-SLAB-FAIL-CHAIN (class breakdown, parallel-fuse numbers). Revisit
  (b) = by_quadrics collapsing-fillet trimming after the real-doc speed, with live2 STEP captures of cli-draft-hang Shell 4
  and cli-shell-gpf Shell 3. Tools: vibe2 ~/agents/bool-keep/kbin-sh (release kernel tests, main), shprobe.sh,
  slabstat.sh, slabfail.sh; dumped Shells vibe2 ~/tmp/bool/shc; fuse probes ~/tmp/bool/fusepairs, fuseall(p).
  Sweep rerun with Shell times: vibe2 ~/tmp/bool/ssw (1135 Shells: 271 slabs, 14 FAIL, 69 >= 1 s, worst 32 s).
  Cleanup when done: vibe2 ~/tmp/bool/{tan,coax,shc,ssw,tl4,sr*}, kbin-sh; vibex9 ~/tmp/bool; ymini bool-keep/tan.
- Recording a doc's Booleans: copy the gate's ops test binary (vibe2 ~/agents/<wt>-gate/target/release/deps/all-* that
  lists parity::parity_models), run NOSHAPE_PARITY_MODELS=/home/ngyekta/parity/models NOSHAPE_PARITY_ONLY=<doc>
  NOSHAPE_RECORD_BOOLEANS=<dir> <bin> parity::parity_models --exact --ignored --nocapture --test-threads=1; replay with
  the kernel all-* (brep_replay::brep_corpus_replay, NOSHAPE_BOOL_CORPUS=<dir>). Delete the copied binaries after.
- 842/1813/1833, "an internal face", "two edges" CLOSED (tables under Parked).
- Probe tree bool-mt (never land): main + core's dump-hook patch + crash_inputs probes + the 767d probe; older diffs
  /root/bool-scratch/bool-mt-probe-{1663-2729,twoedges}.diff. Crate tests on ymini (lead); gates on vibe2.

## NEXT (lead 12-11 00:0x): live-vs-ours Shell/Boolean doc diffs, real documents first
- 12-11 01:04 pdiff.out on main: first differences unchanged (fan-blade/gamma/wire-clip Boolean 2 = held P3s
  BOOL-FAN-OFFSET-SLIVER-EDGES, BOOL-GAMMA-2UM-ROUND-SNAP; curve-pattern CP1 0.016 mm3, not a Boolean). IN FLIGHT:
  unit bool-pdiff2 (pdiff2.sh: every differing feature) -> /root/bool-scratch/pdiff2.out, queued on vibex9's slot
  since 01:06. DONE 04:10: only the held P3s (fan-blade/gamma Boolean 2) + curve-pattern CP1 (not a Boolean).
- PARITY DIFFS (core's run /root/core-scratch/pall-base.cmp; rerun on the current green first): fan-blade Boolean 2
  (56/139/84 vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0
  mm3), curve-pattern Curve pattern 1 (0.016 mm3). cf-surface-pattern SP3 stays parked (nurbs x sphere = OCCT's).
  Worktree bool-pdiff; probe via vibex9 agents/bool-keep/pdiff.sh <docs> (NOSHAPE_PARITY_ONLY) ->
  /root/bool-scratch/pdiff.out.
- Fuzz shells 8b2df1c3 / f815832c: already as live on main (07b0278ee8, 731bd56c51).
- J QUEUED 70d98d11 (12-11 19:34): feature_add runs a Remove / Intersect given without booleanScope in the dialog's
  steps (selections on defaults, operation, rest); e2e a_remove_given_a_direction_that_misses_keeps_the_merge_scope_
  of_the_add; ops e2e 379/379 (vibe2). Wider staging (any op) broke the collar-New and mirrored-disc tests. After it
  lands: rm local worktree bool-j + vibe2 ~/agents/bool-j.
- NEXT: done 12-12 (shell sweep sent to live, fixes in RESUME; big seeds judged). Now the lead's 12-01 NEXT ranking.
- Pending docs: SCORE row from /root/lead-scratch/bool-share/<date>*.txt (every 2 days 03:10 UTC on vibe2).

## Parked (lead)
- Grazing sections (a section touching a face edge near-tangent; re-parked 12-07, see RESUME): genesis fillet "3"'s 1+16 cut (74a0cf6c, cbe9def1), impeller Bohrungssitz cut e9fce85c, 4fa221df (sliver pieces 0.5-1.4 um off the
  bound, tol 12 um, OCCT 2.6 s), 8bcb1d20, 674f398f; britatap Fillet 1, Halter, genesis 1+30 fuses.
- nurbs x sphere sections stay OCCT's for good (cf-surface-pattern SP3: live 131/387/258, ours with them 129/382/255).
- knifehandle Fillet 1: the trimmed round (DECISIONS cdbe49cf21), core's.
- BOOL-COAXIAL-HOLE-CUT P3 (a04711 Extrude 4: OCCT leaves Part 3 whole and non-manifold; live 9/22/15).
- Ball 9 (a) and Ex14/Ex15 of a04711 (isaac 127/129 > live's 126).
- Short section from a corner (parity56, 30 cases of one doc's pattern cuts, OCCT 250-500 ms): OCCT's stub C->P
  6-18 um; a join needs rust_boolean.cpp's edge_section to rebuild section edges by more than OCCT's curve id.
- "two edges leave a vertex in one direction" CLOSED as left to OCCT (lead 12-13 09:0x; 767d after its box). 12 gate
  cases (gate TSVs), each a micrometre misfit, no common fix:
  | cases | cause | OCCT |
  | 11cc9211, dbc28f46 (bool-corpus fuse 1+4) | collinear input edges unsplit: a tol 8.7e-6 vertex 2.6 um off the chord | 0.57 s |
  | 2e097bff, 93930979 (parity56 fuse 1+1) | vertices 14 um apart unmerged, one tol 5.2e-5 | 3 ms |
  | 767df955 (fuse 1+101) | section vs tolerant edge, a B-spline/cylinder lens, OCCT's corner choice (RESUME) | 11.3 s |
  | ce16a730 (shfall fuse 1+42) | two sections ending 3.9 um apart; next "a point near two vertices" | 3.8 s |
  | 760a83ca (shfall fuse 1+25) | degenerate-edge pieces at a B-spline pole | 9.4 s |
  | 1ba3f24a, f516559d (fuse 1+40) | vertex tol 1e-4; OCCT invalid | 2.5/3.9 s |
  | 32069af5 (parity56 cut) | 1 um arc vs a long arc on a cylinder | 27 ms |
  | 711ad742 (cut) | section arc 1.6 um off an input arc's end | 23 ms |
  | fcc67670 (cut) | B-spline faces 2+3 (not probed) | 0.79 s |
- "an internal face" CLOSED (lead 12-13 08:4x): its 2 cases (corpus6 addb9a14, corpus2 b2511301, one fuse of 72 tools,
  internal faces in tools 10 + 22) decline next on "a tolerant input" (vertices to 2.1 mm) with them stripped; OCCT's
  result invalid in both.
- "a piece's point on another solid's face" (shfall: hex prisms 2.4-4.8 um off each other's planes), 0599 "a cylinder
  face without curved edges", 1234 "no point inside a face piece": left to OCCT.
- TANGENT-SECTION-MARCH P2 (impeller Flansch+Gehaeuse: extrusion touching an offset B-spline face; OCCT's by design).
- BOOL-TOL4-DRAFT-VOLUME, FAN-OFFSET-SLIVER, GAMMA-2UM-ROUND-SNAP, SURFACE-PATTERN-GRAZING-SLIVERS: P3 rows in TICKETS.
- Shell by_quadrics general trimming (SHELL-HANG thin walls): after the Boolean declines.

## NEXT (lead 12-01)
The Boolean difference or decline costing real documents the most (corpus or parity56, by features blocked or OCCT
seconds lost). A decline costs only speed (OCCT gives the result): work one only if it is in a user or corpus document
and OCCT takes >= 0.5 s there, time-boxed. Survey: the decline ranking above, or the gate's replay TSVs (vibex8
~/agents/bool-gate/cache/*-replay.tsv: case, path, reason, OCCT ms) grouped by reason.

## How to run
- Worktrees (/root/projects/noshape-wt): bool-mt (the one Mac tree, synced by rb.sh to ymini2), bool-<topic> per fix,
  removed by exact path once landed. Probe diffs (never commit) in /root/bool-scratch (mt-probe-*.diff).
- Mac: `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-main.sh bash tools/<script>` from bool-mt; per-feature timing:
  NOSHAPE_PARITY_ONLY=<model> on a release ops test build prints "  <feature>: N ms, live M ms" (kh-tan.sh pattern).
  Replay a case dir with the Mac kernel binary: ~/noshape-host/bool-keep/why-mac.sh.
- Probe a corpus case: scripts vibex8 ~/agents/bool-keep/b26q*.sh, p620-fix.sh (env NOSHAPE_B26_DIR=<corpus dir>
  NOSHAPE_B26_CASE=<hash> NOSHAPE_B26_HEAD=1 NOSHAPE_B26_RES=1 cargo test --release -p noshape-kernel --test all
  bool_replay::probe_b26 -- --ignored --nocapture; prints path, decline, counts, volume, ours vs OCCT). Run through
  `NOSHAPE_RB_HOST=vibex8 tools/tiers/rb.sh bash /home/ngyekta/agents/bool-keep/<script>` (remote paths: rb.sh drops
  env prefixes, use `rb.sh env A=b bash <script>`) inside a systemd-run unit.
- Corpora: vibex8 ~/agents/bool-corpora/<corpus>/<hash>.brep + .txt (op, counts, volume, OCCT ms, path).
- Gate: a copy of the tree's tools/bool/gate.sh run with `<sha> --host vibe2` (env GATE_HERE=<wt>/tools/bool) as a
  systemd-run unit bool-gate-<topic> -> /root/bool-scratch/gate-<topic>.out ("GATE DONE rc N"; rc 3 = VERDICT CHECK,
  knurls not run, accepted). One gate at a time. Exceptions: tools/bool/gate-host.py REPLAY_EXCEPTIONS (case hash -> reason citing a live capture; lead
  approves). Cached TSVs compare: ssh vibex8 'cd ~/agents/bool-gate && python3 bin/gate-host.py cmpfiles <a> <b>'.
- T1s: bool_patterns:: on vibex8 (agents/bool-keep/bpat.sh; "rc 0" + "test result: ok"); Mac kernel + brep crate tests
  before land.sh when the Mac slot is free.
- Land: `git diff --stat $(git merge-base origin/main HEAD) HEAD`; `git diff --name-only origin/main HEAD | xargs touch
  -c`; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`. Never poll --status. Handoff edits land alone (docs-only,
  own worktree).
- Hosts (vibex8 gone 12-09): gates on vibe2 (`free -g` >= 15 GB first; the land queue is there too), crate tests and
  probes on vibex9 (`NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`),
  Mac runs from bool-mt via `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash
  /Users/yekta/noshape-host/bool-keep/<s>`. Older vibex8 paths below moved with the corpora to vibe2/vibex9. Long runs
  as systemd-run units. Delete probe / A-B binaries after use. Agent ids only from /root/lead-scratch/roster.md.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay NOSHAPE_BOOL_CORPUS=<dir>
  bool_replay::bool_corpus_replay --ignored (prints each case's path and decline).
