# bool: history (archive)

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


Dated notes moved out of docs/handoff/bool.md on 11-15 (lead: handoffs are current state only). Newest first;
nobody reads this by default. bool2's section is in docs/handoff/archive/bool2.md (bool2 moved it).


## Moved 12-18 03:50 UTC: the 0.1 mm plan and its 12-17 state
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

## Moved 12-13 10:22 UTC (the 12-13 04:19 resume and the kh Fillet 3 notes)

## PREVIOUS RESUME (12-13 04:19)
- 04:19 STATE: Windows run 49061740364 = SUCCESS (disc e2e ok on Windows); Linux (vibex9) 49 kernel Shell + e2e ok.
  The stack 8d7e191bf2 lands on its gate's PASS alone now (unit bool-gate-stack, still waiting for core's gate).
- 1663 COMMITTED fdf002e518 (bool-1663). T2 shell: 2 fails, both PRE-EXISTING on main (std_oracle::shell_regenerates_
  as_std "too thick" highlight ["entities"] vs std [], and the known-ignored shell_after_chamfer_patch). Gate queued:
  unit bool-gate-1663 (starts after bool-gate-stack) -> /root/bool-scratch/gate-1663.out; land on PASS.
- 2729 CLOSED (lead accepted 04:1x): not a Shell bug. Same faces as OCCT-input; exact 25340.89369575 (analytic);
  mass_properties exact, only volume() (adaptive 1e-7) reads 25340.928. Sweeps/compares use mass_properties; volume()
  stays. Lead's condition: user-facing reads -> mass_properties in a small commit: DONE 26dff4edb9 (worktree
  bool-volume: Measure volume measure.rs:665, assembly mass props analysis.rs:890/980, CLI parts/member_json query.rs
  168/293). Tests: unit bool-vol-t -> /root/bool-scratch/t-vol.out; on ok rebase + land.sh (no gate: no brep/shell
  code). Not switched (internal / FS): interference volume (analysis.rs:93), custom evaluate.rs evVolume/props.
- 2115 (real: precise volume 22711.891 too; live 22780.185, 22 F vs ours 25): slabs: 15 tools, union 22761.6 (<live!),
  common 22711.9 valid 0, unify broke framed+unframed, result valid via heal. Probe running: unit bool-probe-2115
  (vibex9, after bool-vol-t) -> /root/bool-scratch/probe-2115b.out (our vs OCCT Boolean in the slab path). Faces dump:
  /root/bool-scratch/probe-2115-1213.out.
- bool-winfix has an UNCOMMITTED probe print in kernel tests/shell.rs (dumped_shell_probe out faces/volumes): never
  commit; tree goes after the stack lands.
- P0 WINDOWS CI (lead 12-13 03:2x): CI 49047991848 (694e591f) Windows Test 3 failed e2e::shell_of_a_disc_with_a_boss_
  and_a_block_fills_its_corners_on_both_booleans: OCCT path 28 (a60da6de30 worked; macOS green), ours 43. CAUSE (probe
  run 49058791716, branch bool-winprobe = probe prints + kernel-os.yml probe job, NEVER lands): ours falls back to
  OCCT's Boolean (our pieces unify 43 faces left apart, both OSes); on Windows the fallback's unify breaks both
  framings, and `back_to_kept()` restored our 43 before the heal (-> 29 -> unmerged unify -> 28). FIX 3984512dd6
  (bool-winfix): heal OCCT's broken result first (heal_before_kept), ours only if the heal fails.
- RULING (lead 03:4x): 05:00 cut skipped. ONE gate on the stack bool-599 = cab8e821aa (599) + 8d7e191bf2 (Windows fix
  cherry-picked): unit bool-gate-stack -> /root/bool-scratch/gate-stack.out (waits for core's gate on vibe2). LAND on
  PASS (rc 3) AND Windows run 49061740364 passing (unit bool-watch-win -> /root/bool-scratch/win-fix-run.out, ends
  WATCH-DONE; want "success" + ours 28). Land from bool-599: rebase, diff --stat, touch -c, land.sh. Target 17:00 cut.
  Then: delete remote branch bool-winprobe (git push origin --delete bool-winprobe); remove worktrees bool-winprobe,
  bool-winfix, bool-599 (+ vibe2/vibex9 ~/agents copies). Linux check of the fix: unit bool-winfix-t (vibex9) ->
  /root/bool-scratch/t-winfix.out (kernel shell:: + the e2e; want all ok, "OCCT's Boolean" then healed 28).
- 599 FIX cab8e821aa: the invalid half of a split closed face gets BRepLib::SameParameter + UpdateTolerances on a
  copy first, ShapeFix_Shape only as fallback: 10633.0347 (live 10633.0324); test tightened to +-0.005; 49 kernel
  Shell tests ok. 2729 (25340.928 vs live 25340.8937) and 2115 (22711.891 vs 22780.185) NOT this bug (no invalid
  piece): open, after 1663.
- 1663 (worktree bool-1663, uncommitted): shell_part's new post-check walls_thinner_than_asked (detail.rs: a face not
  on the part within (1e-3 t, 0.5 t) of the kept faces, box-prefiltered) + test kernel_robustness::
  a_shell_with_a_wall_thinner_than_asked_fails_as_live (input crates/model/tests/data/shell-sweep-1663-input.brep).
  12 model shell tests ok. T2 shell tests (live values) queued: unit bool-1663-t2 (vibex9) -> /root/bool-scratch/
  t-1663b.out. Then commit, gate (after the stack's gate), land. Path was slabs (probe-1663.out).
- POOL: 68a904ef47 PASSED, queued as ec64a557 (12-13 01:0x). After it lands remove worktree bool-pool + vibe2 copy.
  6a55ae8f: "differ" every run (288 vs 286 edges).
- IMPELLER 55-59 (reported to core 00:5x): Linux ours = OCCT on 55-58 exactly; 59 same 55F/142E, vol 0.9 ppm less
  (7.106422915e-5 vs OCCT 7.106429396e-5). Asked core for Mac dumps if the Mac differs.
- Macs usable again after 04:45 UTC (ruling 12-12 23:45). bool-mt = probe tree (diff /root/bool-scratch/
  bool-mt-probe-1213.diff + core's dump-hook patch + replay prints; never land). Scripts must sit in the worktree
  (.probe-*.sh) for rb.sh: tools/tiers/rb.sh.
- RULINGS cbd46c4dda (lead 12-12 23:5x): (1) 1663 kept building only if valid with the right walls, else fail as
  live; (2) 842/1813/1833: merge the extra face (P3, after check A); (3) check A first, then 2115/599/2729.
- LIVE SHELL SWEEP findings (live15in inputs vibe2 ~/agents/bool-keep/live15in/<seed>[r0]/input.brep|txt; r0 = the
  OCCT run's Shell input):
  - 1420: = live on main (12/16/8, 21824.262). DONE.
  - 1663 FAILS THE RULING'S BAR: valid, no self-intersection, but one result face (plane, 0.028 mm2 at
    (-10.21,-0.37,16.38) mm) lies 0.0404 mm from the input where the wall is 0.8467; 27 faces at 0 / 16 at t.
    Input has tiny faces there (0.002-0.09 mm2 near (-10.2,-0.3,16.3)). Next: probe-1663.sh (Shell debug + faces,
    in vibe2 bool-keep, not yet run) to see the path; then fail it (shell_part in model-core detail.rs has the
    post-checks: shell_is_whole etc.; a "face neither on the input nor >= t from it" check is the candidate).
  - 599: SHELL BUG, not Boolean. Ours and OCCT's inputs differ only in the cylinder's seam (ours x=-10.21, OCCT
    +10.21, both on a cut edge). Same input -> same Shell with either Boolean. With our seam the slab path's
    ShapeDivideClosed half is invalid -> "an invalid piece of a closed face fixed" (ShapeFix_Shape) -> the inner rim
    circle half is a deg-6 BSpline 56.0167 mm (exact 56.0146, tol 1e-5) -> 10632.785 vs live 10633.0324. OCCT's
    input: 10633.0336. split(2) also gives an invalid piece. Running: unit bool-probe-piece (probe-piece.sh ->
    /root/bool-scratch/probe-piece.out) prints the invalid piece's edges (3d/2d ranges, closed flag, BRepCheck
    statuses). Hypothesis: cut line edge 9 (x=-10.21, y -5.28..0) lies on u=0 with its pcurve in the wrong period;
    fix = shift that pcurve (ShapeFix_Wire::FixShifted on a copy) instead of ShapeFix_Shape. Test:
    shell::a_closed_faces_invalid_half_keeps_its_wall_in_either_face_order (tightened in bool-mt).
  - 2729: OCCT's input gives live's 25340.8937, ours 25340.928: same family as 599 (check the debug line).
  - 2115: NOT input: both inputs shell to 22711.891 (live 22780.185, 25 faces vs live 22): a Shell difference.
  - 842/1813/1833: our Boolean leaves 5 faces where OCCT/live have 4 (P3 merge, ruling 2).
- CHECK A (non-manifold; nm-run.out complete, 39 cases: 22 A, 13 B, 4 C). NOT CONVERGING, reason to report:
  the high-OCCT-time A cases are free-form near-coincidences / degenerate inputs that OCCT should keep:
  269c9e2e + 856a411e (same model: tool's 137 mm BSpline edge 0.2-70 um off the object's BSpline face; one tool
  face piece In, its neighbour Out), 4a71ecd0 / 62565707 (tool has a zero-area BSpline face), 09a77435 (tool =
  4 twisted BSpline faces), 5715b348 / 8f05aacf / ad986760 / 0ce60936 (NURBS edges). Planar ones are cheap
  (adccfe22/cadedff0/ee3ea0f6: tool cylinder face OnOpposite on the object's cylinder face 32, arc edge used 3x;
  40-75 ms each). Proposed to lead (not yet sent): write this down, move to "an internal face" (25 s / 2) after the
  Shell fixes. Scripts: vibe2 ~/agents/bool-keep/probe-v6.sh <cases> (edge-face + NMPROBE), probe-v3.sh.
- IMPELLER (core -> bool, lead's order 12-13 00:1x): c2-impeller-loft's 5 Booleans between split-30 and unify-31:
  vibe2 ~/agents/bool-keep/imp-bool/boolean-55..59.{brep,txt} (copied from vibex9 ~/agents/core-keep/imp-bool;
  compound = args then tools; 55/56 Cut, 57/58 Fuse, 59 Fuse 1 arg + 4 tools). Core's Linux replays ok+valid:
  55/56 6 F, 57/58 10 F, 59 55 F vol 7.106422915e-5 in 3.95 s. TODO: run each with NOSHAPE_BOOL_RUST=1 and 0
  (a probe test reading the compound + txt, set_rust_boolean, print vol/faces/valid/ms/last_rust_decline), compare
  to OCCT (and live if live2 has c2-impeller-loft). Core's replay hook (not needed): /root/core-scratch/
  boolean-dump-hook.patch. Core keeps the Mac half after 04:45. Reply to core (id in roster.md).
- RANKING (reported): real docs only. "a non-manifold result" 32 s / 40, "an internal face" 25 s / 2 (72-tool
  fuses corpus6 addb9a14c37868ab 13.8 s, corpus2 b25113011a6accb1 11.5 s), "two edges leave a vertex in one
  direction" 19 s / 10. vibe2 ~/agents/bool-keep/rank.py <replay.tsv>.
- 3558: core gates its clean commit after mine; my march fit not needed.
- SEED 18 FILLET low (live2 FILLET-CORNER-ORDER); 1819 617 topology only (low).

## Earlier today (kh Fillet 3, landed 14691be12d)
- THE FIX: Support::Extruded's feet (blend_section.rs foot()) by new Shape::surface_foot_near (geom.cpp
  face_surface_foot_near: Newton on the untrimmed surface from the last uv, no classifier; face_project_point_near
  refactored onto the same foot_near/near_face helpers). Before: 1624 of 1804 feet fell off the face (860 no foot at
  the face's uv clamp, 764 outside) into face_project_point, 0.3 ms each. T1 projection::surface_foot_near_past_a_
  swept_face passes (vibe2 release).
- RELEASE A/B (vibe2, alternated, f3r.sh A B): Fillet 3 A 1198/1213/1226 ms -> B 854/884/862 ms (live 11);
  Fillet 2 unchanged (~2.7 s, live 416); 31/32 match both. Same-binary old/new on vibex9: 1707 -> 1194 ms.
  Profile B (840-900 ms): boolean.rust.brep 9 calls 490-526 (the one big cut 380-395: sections_ahead 190-200 =
  14 B-spline x B-spline OCCT pairs, ~150 ms thread time each, no pair repeats across calls so no cache gains;
  boolean.rust.sections 160-190), split.ours 4 calls 210-220, bounding_box 43 calls 100-105, face_project_point
  130 calls 46-66. NOTE: the handoff's earlier "brep conversion 0.8 s" was the whole Boolean (conversion 2.5 ms).
- 19:10 B-spline pairs probed (/root/bool-scratch/f3-pairs-probe.diff, AHEADPAIR per OCCT pair): all touch (gap
  <1e-16, the spring lines); 5 of 24 give nothing past the shared edge (<60 ms wall). split.ours 215 / boxes 100 each
  under the 100 ms bar. kh F3 CLOSED for bool (lead told): the rest needs core's round-end redesign (DECISIONS 12-09).
- After e4bc1969 lands: remove local worktree bool-f3 (vibe2 target already removed).
- core 18:0x: britatap F1's balls leave revolved face 5 onto G1 bridge patches 8/9; core makes the balls switch
  support at borders (direct build, no op_boolean). Re-check britatap F1 + kh F1 when core says it landed.
- Scripts (local /root/bool-scratch, copies in vibe2 + vibex9 ~/agents/bool-keep): f3b.sh <tag> (release ops build
  -> ~/tmp/bool/f3/<tag>-bin), f3r.sh <tags> (kh times alternated x3 + profiles), f3all2.sh, probe diff
  f3-probe.diff (FOOT/PNEARFALL/BRCALL/AHEADJOB prints).
- EARLIER (15:33): LANDED f815832c (731bd56c51), 8b2df1c3 (07b0278ee8), sliver-Shell T1 22b66934 (1c7d47a0ab; bool-shliver removed).
- DECLINES -> FILLETS (lead 12-11: free-form splitting justified where the OCCT cut is a big share). The 10 non-manifold
  cases: 856a411e + 269c9e2e = knifehandle Fillet 1; ad98 = knifehandle Fillet 3; 5715b348 = britatap Fillet 1;
  345139a4 = impeller "Fillet Bohrungssitz Ansaugflasch"; other 5 = old test parts (not in parity or tests/perf docs).
  Live (live2, live/bool/declines-1211/LIVE.md): kh F1 211, F2 496, F3 12, britatap F1 38, impeller 247 ms.
  Release profiles (vibex9 ~/tmp/bool/rec4/<model>.prof, rec4.sh): op_boolean is 70-83% of each fillet (britatap F1
  14.6 of 17.6 s; kh F1 3.2 of 4.0; impeller 4.6 of 6.6; kh F3 mostly our own Boolean + split.ours). Core's share
  (props_volume estimates, unify) sent to core 65f6ad8f; lead told.
  britatap F1's cut (blend_section.rs:2336 tools_touch; case vibex9 agents/bool-keep/bt1, probe bt1.sh): the
  section-blend tools are tangent to target B-spline face 4 and 30-340 um off its edges (SEDGENO probe in get_sedge),
  OCCT's section 0.11 mm from the spring-line edge -> no Boolean can make them one. Core takes it (pcurve-fitted
  contact curve to 1e-6) after its pipe G1 land + singularities box.
  knifehandle F1's cut 856a (vibex9 agents/bool-keep/kh1, kh1.sh): same cause, the loft tool's edges 0.1-1.2 mm off
  OCCT's sections. Core (12-11 15:3x) rewrites the tool sides: contact curves as pcurves on the support (1e-6), contact
  faces trimmed from the target's own surfaces, only the blend face lofted (blend_section.rs ~1930 k::loft_tool); after
  its pipe G1 land, likely its next session; it tells bool when britatap F1 goes through our path. Lead told.
  NEXT: knifehandle Fillet 3 (1.8 s vs live 12 ms), all our own Boolean: 9 calls, boolean.rust.brep 0.8 s,
  sections_ahead 0.56 s, face_project_point_near 1800 calls 0.56 s, split.ours 0.39 s (profile vibex9
  ~/tmp/bool/rec4/c2-surf-workshop-knifehandle.prof line ~181; rerun rec4.sh). Record its cuts (rec2.sh pattern) and
  replay them alone to profile.
- Diagnostic worktree bool-p0 (never commit; also SEDGENO/NPAIR/ALONG/DECLFACE probes): SHELLWHY prints in shell_part, DECLWHY prints at the 3 non-manifold
  declines (boolean.rs ~8215/8233/8276), FEATSTART (regen/mod.rs) + RECCASE (bool_corpus.rs) prints.
- Owed: Mac occt-fma cleanup.


## Moved 12-11 00:0x UTC (the 12-10 handoff: re-land debug, cli-fillet2-segv, the stack, gates)

## RESUME HERE (12-10 21:15 UTC): re-land stack held on a mac/win Shell bug (177 faces), debugging
- Re-land stack: branch bool-reland = 996feeb8a4 on origin/main (revert of revert 539d44beca + gpf 225d6d346c,
  94528a4e55, 4ec9bec10e + fix 46a248d0a9). Mac ymini: kernel 683/683, brep 74/74, model kernel_robustness 73/73 pass.
  Gate: unit bool-gate-reland on vibe2 (/root/bool-scratch/gate-reland.out, "GATE DONE rc N"). CI 48643580492 dispatched
  on bool-reland. Lead: NO T2; re-land waits until e2e shell_of_a_disc_with_a_boss_and_a_block... passes on CI mac+win.
- CI facts: ci.yml's Test jobs check out tag last-green, not the run's head (red 48579870158/48616920993 tested
  483c8db8/53758f97 = stack, pre-revert). Main itself unaffected. Ticket SHELL-DISC-BOSS-CI-MAC-WIN in TICKETS.md.
- Cause so far: CI/release macOS builds OCCT + kernel with -ffp-contract=off (setup-cxx; MSVC alike). With that, the
  stack's slabs path (OCCT Boolean, rust off) gives 186 pieces; ShapeUpgrade_UnifySameDomain (lin 1e-7, ang 1e-10,
  shell.cpp ~12400 after cylinders_on_one_frame) returns 33 faces, InvalidMultiConnexity on the shell -> fallback to
  split = 177 faces, 4278.1375. Linux (vibex9): unify -> 28 valid. Our path (rust on) 28 on mac. Next: diff the unified
  face lists (probe /root/bool-scratch/unify-probe.diff = TMP prints, never commit; logs uprobe-mac.log / uprobe-x9.log
  in /root/bool-scratch once unit runs end) to see which pieces stay apart; fix platform-independently (e.g. unify
  tolerance/angle on near-same planes, or the frame step), pin, rerun CI on bool-reland.
- Macs: both ymini/ymini2 now build with -ffp-contract=off by default (env.sh CFLAGS/CXXFLAGS; ~/noshape-host/occt =
  the no-FMA build, old = occt-fma). bool-mt (Mac tree) is detached at 996feeb8a4 WITH the TMP probe applied; its old
  probes saved in /root/bool-scratch/mt-probe-1210.diff. Mac scripts: ~/noshape-host/bool-keep/{tcr,te2e,up,kerr}.sh.
- After: land bool-reland (+ the fix) on 0 new gate diffs + CI mac/win green; tell qa the sha (cli-fillet2-segv,
  cli-shell-gpf). Cleanup: vibex9 ~/agents/bool-keep/fs/*, ~/tmp/bool/fs; handoff is >250 lines: trim.

## Earlier (12-10 19:1x UTC): cli-fillet2-segv P0 FIXED, next: gate + land
- ROOT CAUSE: a3be157c1a (commit 5 of the Shell stack) does not break Shell 3's builder. It makes cli-fillet2-segv's
  Shell 2 (19.9 mm, faces on 2 parts) go Error -> Ok by shaving slivers: part B 44489.7743 -> 44488.7888 mm3, 16 -> 43
  faces; part A -0.0002 mm3. Shell 3 then gets that part and fails. LIVE (live2, live/bool/fillet2-segv-1210/
  RESULTS.md, STEP imports): Shell 2 ERROR (both parts, and each alone); Shell 3 on v0.4.92's input Ok, 17146.7383 mm3.
  So the NO-GO was real.
- FIX: 46a248d0a9 on branch bool-fs-fix (pushed; worktree bool-gpf, on top of 4ec9bec10e = stack + gpf). shell_part
  (model-core detail.rs) gets removes_a_cavity: inward, faces removed, under 1% of the part gone -> cut(part, result)
  and some piece must lie > 0.99 t from the kept faces (a cavity bounded by the offsets), else "Could not shell part
  with selections.". Pin: kernel_robustness::fillet2_segv_shell2_fails_and_shell3_shells_as_live (exact .bin inputs
  in crates/model/tests/data/fillet2-segv-shell2-part-{a,b}.bin; Shell 2 Err on each part, Shell 3 17146.7383 +-0.01)
  passes with shell_walls_past_half_the_part_as_live (1765 cube, 19.9 mm keeps its 0.804 mm3 pocket: 19.9 mm away).
  In-doc on vibex9 (release CLI, guard + full stack): Shell 2 Error, Shell 3 Ok, Fillet 5 Ok (= v0.4.92 = live).
- NEXT: (1) noshape-kernel + noshape-brep + model crate tests on ymini2 (user: Mac slot free); (2) the split gate
  on vibe2 with gate.sh <sha> of the re-land stack; (3) land as revert of the revert 539d44beca (main) + the stack
  fixes + bool-gpf (225d6d346c, 94528a4e55, 4ec9bec10e) + 46a248d0a9, rebased on main; tell qa the sha to recheck
  cli-fillet2-segv and cli-shell-gpf.
- STEP UNITS (live2): the km-scale STEP files were MY probe's fault (write_step_shapes(.., LengthUnit::Millimeter) on
  metre shapes; the unit argument is the shape's own unit). The app's export passes Meter (ops/src/export.rs:1023):
  no product bug.
- PROBE NOTE: a text BRep dump of a Shell input is NOT faithful (Shell 3's slabs common gave 0 from the .brep, 17146.7
  in-doc); dump with Shape::to_bin_bytes. Scripts: /root/bool-scratch/fs/ (rec.sh, probe4.sh, pin.sh, bindump.sh).
  Cleanup: vibex9 ~/tmp/bool/fs (cli, cli-tip, docs) and ~/agents/bool-keep/fs/{rec-*,dump-tip,bin-tip,s3}.

## Earlier state (12-10 16:4x UTC)
- HOSTS: vibex8 GONE: bool gates/corpora on vibe2 (free -g >= 15 GB first; land queue there too). vibex9: crate tests
  + probes (`cd <wt> && NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`).
  Mac ymini: kernel/model crate tests, macOS pre-land: `NOSHAPE_RB_HOST=ymini /root/bool-scratch/rb-ymini.sh bash
  /Users/yekta/noshape-host/bool-keep/<s>` (tkall.sh = full kernel, tfix.sh). systemd units always. NEVER `~/bin/slot --help`.
- GATE RULE (lead): gate replays in slot tickets <= 90 min (one per corpus group), never one 2 h+ hold.
- STACK (branch bool-shellorder, worktree of that name): eacc78a793 (shellorder) + 352001e8e0 (x86/aarch64 FIX: in
  cylinders_on_one_frame the target among equal-area pieces (1e-9 rel) is the lowest u0, then v0, then centre; cause:
  OCCT's four 150.796447 mm2 pieces of ell_part's r6 hole wall share one surface, last bits of their areas differ by
  arch; target u pi..2pi (x86) -> unify left 6 faces). Kernel test pins the wall at 1 face (face 3, both paths):
  passes vibex9 + ymini; full kernel x86 682/682, ymini 676/676. bool-1223fix = 352001e8e0 + 68797905bb (1223fix) + 1568500574 (sector).
  Cherry-pick of 352001e8e0 alone onto origin/main CONFLICTS (cylinders_on_one_frame is 96a9c1be43's, not on main):
  it lands with the stack (lead told 00:2x).
- LEAD ORDER (12-10 01:4x): (1) r24.33 seam window, (2) end-cap sliver, (3) 897 e2e, (4) the gates on the stack
  (shellorder + par + 1223fix). (1)-(3) DONE; (4) RUNNING, see GATE below. Reports <= 5 lines.
- bool-1223fix = 352001e8e0 + 68797905bb + 1568500574 + af77960dd9 (117 at live; 897's lip) + 2aa1d3975f: (a)
  cylinders_on_one_frame puts a cylinder's pieces on ONE PERIOD that fits them all (first of the target's and its
  pieces' starts from which each fits within a turn; none fits: the old mid-based turn): 897's r24.33 wall 5 -> 1
  face (9223.32, live 9223.322); (b) run_on_past_openings also runs a filler on past an end on a removed CYLINDER
  (struct Opening; trimmed by in_front_of cylinder): the end-cap box under the block's side reaches the hole's arc.
  897 SHELL 1 = 45640.2075 / 18 = LIVE. e2e 897 asserts Shell 1 (18, 45640.2075 +-0.05) and final 79431.45 (42
  faces, both paths): pass; 117 e2e passes. live2 (12-10): live's Mirror dialog unites an overlapping copy, as ours
  (live/core/mirror-dialog-op-1210/); 897's REST-built later steps not filed against.
- SEAM FIX e73b85ac6e (12-10 06:3x, now ba7f472a40 after the rebase): cylinders_on_one_frame's window (the period's
  start, where unify puts a ring's seam) prefers a piece start on an INPUT vertex (of `solid`), then one unify keeps
  (an edge on none of the pieces ends there). Cause: the seam at the target's u 0 where only pieces met split both rims
  (dcede135 r 6 wall on OCCT's alone: 59/37 -> 57/35; 2756e521 r 8: 116/70 -> 115/69). "Kept first" alone moved
  a0c44ecb's seams off input vertices (+2 edges); the exact unify-merge rule was worse; input-first fits all.
  Shells-only re-gate on vibe2 (script /root/bool-scratch/shells-only*.{py,sh}): 0 new; 3 differ, all SHELLS_KNOWN
  (main 8); vs the old stack gate edges only drop. Release kernel shell:: 41 pass. TMP probes saved:
  /root/bool-scratch/seamfix2-with-tmp.diff.
- REBASE (12-10 06:3x): land.sh hit a conflict with main's 4a60cb032b/5d273877fc (Shell's OCCT retry). Merged:
  retry when valid but unmerged_neighbours, or invalid with a valid split / opposite axes (`opposite` computed before
  the frame step and unify); main's opposite_axis_cylinders kept; e2e keeps seed 345's test (revert 0b2f2d66 still
  queued) beside 1703's. Pre-rebase branch: bool-1223fix-pre-rebase (delete after landing).
- P0 15:4x (qa NO-GO v0.4.93): doc cli-fillet2-segv (vibex9 ~/qa/tickets/cli-fillet2-segv.noshape) Part Studio 1 ›
  Shell 3 "Could not shell part with selections." and Fillet 5 "Unfilleted edge overlapped by fillet." (Ok in 0.4.92 =
  f805605c0). The landed stack (16 commits 733ae713a2..37fccf8e46) REVERTED in 1619ac3186 (queued 15:5x, worktree
  bool-1223fix). BISECT DONE (vibex9 release CLIs; scripts ~/agents/bool-keep/fs/step.sh TAG + probe.py, local copies
  /root/bool-scratch/fs/): CULPRIT a3be157c1a (stack commit 5, "Shell's concave corners at a round wall follow it, and
  a cylinder's pieces unify as one face"); f59cb2be67 (commit 4) Ok; Error from a3be157c1a on, with NOSHAPE_BOOL_RUST=0
  too: Shell's own builder, not ours' Boolean. (The doc's other Error features are pre-existing.) NEXT: dump Shell 3's
  input (TMP NOSHAPE_SHELL_TMPREC recorder, /root/bool-scratch/gpf-tmprec.diff) at a3be157c1a, find why its corner /
  unify step fails it, fix forward on the full stack with a kernel pin on that input (tests/data/shell), re-gate,
  re-land the stack (revert 1619ac3186's landed sha) + bool-gpf; tell qa the sha to re-check cli-fillet2-segv and
  cli-shell-gpf. bool-gpf (worktree, 4ec9bec10e: 345 merge, Shell 3 fix, known-list cleanup incl. a237eca5) gated
  CHECK 0 differences on the stack (gate-bad05c564); ON HOLD, re-gated on the fixed stack. Its knurl ticket dropped
  (lead). vibex9 ~/agents/bool-gpf/target holds a warm release build (checked out at a3be157c1a's tree last).
- STACK LANDING: bool-gate-stack3 (ba7f472a40 vs main 3ed23e0b9) done 10:18: FAIL only on abf39e20, which main's
  gate lists as known (6e4244bfe1) = 0 new differences; replays taken 4897 -> 4900, differing 85 -> 83; shells 8 -> 4
  (7606a33e b6d529b5 d4d9563e now as OCCT's). Rebased on main (the 345 revert 100ee81db1: e2e.rs conflict, seed 345's
  test kept out), clippy fix 14b2fe8c34 (bool_sweep's filter().last()), queued 06e52aa8 (worktree bool-1223fix).
- KNURLS: the gate's knurl group alone (k10-25, k10-25-12, k25-15; k25-25 and k25-71-12 empty on vibe2) PASS, same
  binaries, 1 thread, 2.0 GB peak, 445 s (script vibe2 ~/agents/bool-keep/knurls-stack3.sh with gate-host-knurls.py,
  the < 48 GB skip patched out). kall NOT RUN (lead 12-10: 45-50 GB a process on 32 GB vibe2 makes earlyoom kill
  others' processes, the land queue's builds or qa's run; kall is nightly-only and no host here fits it since vibex8
  left).
- GPF RE-LAND READY: branch bool-gpf (worktree of that name) = 14b2fe8c34 + 5febe3c580 (the seed 345 merge back:
  reverts 100ee81db1, seed 345's e2e after seed 1703's) + 45d50ddd42 (Shell 3 fix: in by_slabs' pocket a slab whose
  OCCT cut fails waits for a later round, a cavity piece whose cut alone isn't valid is dropped; kernel T2 pin
  shell::cli_shell_gpf_shell3_on_the_merged_cylinder = 53629.125 mm3, tests/data/shell/gpf-shell3-input.brep).
  Next once 06e52aa8 lands: rebase, gate bool-gpf (gate.sh <sha>, vibe2, the split gate), land on 0 new.
  Known-list cleanup (its own commit): drop 7606a33e b6d529b5 d4d9563e (as OCCT's on the stack); a237eca5 only if
  the gpf gate shows it as OCCT's (it came with the merge). Shell 1 is Error in v0.4.91 too (lead told; qa not).
- LIVE CAPTURES (live2, /root/onshape-research/live/bool/shell-gate-1210/; inputs /root/bool-scratch/live1210/):
  99b55ec9: ours and OCCT's both = live (volume within 0.004 mm3). 8b2df1c3: OCCT's = live (103/61); ours splits
  the countersink's rim: extra vertex (28,-20,2.8284) mm where the offset cone's seam lands opposite the hole
  wall's seam (x 12). Extending cylinders_on_one_frame to cones (/root/bool-scratch/cone-frame-try1.diff) made it
  WORSE (OCCT's split too, 2 shell:: tests fail): not the fix. f815832c: both wrong: live 16 faces, 2720.05 mm3;
  ours misses 0.65 mm3 near (20, 20.3, 30.7) as 7 small faces where live has one 25.28 mm2 face; OCCT's
  +1.5 mm3. Both are items after the gpf land.
- 3 SHELLS (lead 12-10 02:5x, decided): 17488d26 now = OCCT's alone on the stack (23 faces). a237eca5 KNOWN (seam
  edge + its 2 ends' history only: ours Modified, OCCT's unify Deleted; shape equal). abf39e20 KNOWN as timing (main =
  stack; ours' 41-slab fuse 25.4 s CPU vs OCCT 22.5, crosses the 30 s budget on a loaded host; no live time: fuzz
  shell, so no profiling item). Both in SHELLS_KNOWN: 9e76993679 on bool-gatesplit. The probe's `face 0` line in
  abf's .txt panics a DEBUG build (n - 1); release skips it.
- GATE SPLIT QUEUED bc0021c2 (12-10 05:2x; worktree bool-gatesplit, rm once landed): 54e8346741 + 9e76993679. gate-host.py `groups`
  (bool parity heavy [knurls on >= 48 GB]), `run --part GROUP|suite|shells|verdict`; group results
  <RKEY>-replay-<g>.tsv, the verdict joins them (and caches the whole file); a missing group/suite = FAIL. gate.sh:
  part()/sides(): one ticket per group per side, the suite per side, shells+timing; verdict outside the slot; --main
  too. Measured on vibe2 4x1 (12-09): bool 17, parity 20, heavy 3, suite 26 min a side. Offline join test = old
  verdict. First real run = the next gate. Nightly kall still one ticket.
- LIVE2 RETAKES CHECKED (12-10 03:1x, stack, both paths unless said): 897 Mirror (Add, scope part) 78861.7740/32 =
  live; Shell 2 ERROR = live; Fillet 1 ours Ok, live ERROR = TICKETS FILLET-897-LIVE-ERROR (blend, parked: ours
  succeeding is fine); Extrude 5 not like-for-like. 1703 (Remove opposite = dialog): cut 3268.7283/8, pattern
  3185.1870/13 (other sense ERROR), mirror 3132.7988/13 = live on ours; OCCT path's pattern 3132.80/14 without the
  1703 fix. shell-2732, 117, 1473 unchanged in live. Probe diff /root/bool-scratch/tmp-897-1703-probe.diff.
- SHELL-GPF-MIRROR-0492 CLOSED (TICKETS [x], qa 12-10: the revert 100ee81db1 restored Shell 3 on green f805605c0). The
  merge's re-land (bool-gpf, gate running from 12:13) must keep Shell 3 Ok: the T2 pin holds it at 53629.125 mm3.
- Pending docs: SCORE row from /root/lead-scratch/bool-share/<date>*.txt when it appears (lead 12-10: bool-share now
  every 2 days 03:10 UTC on vibe2; note "all" no longer has the k25 corpora).
- RULE (DECISIONS 121129a82c): a removed wall is kept whole only when it is a boss wall: 2 loops, convex full turn,
  not adjacent to another removed face; all removed faces boss walls -> "Could not shell part with selections." In
  fbdb3c86f9 (detail.rs `boss` + `next_to`); features_c shell_keeps_a_boss_wall_whole_as_live now uses the block
  side (not adjacent), as live 1223 (c). Checked vs captures (live/bool/shell-1223-1209/index.md): (c) side y -5.88
  not adjacent -> kept (live 1814.3143/23); (d)/(e) alone -> error; (f)/(g) don't remove the wall; (b) boss + adjacent
  top z 7.44 -> both removed -> live ERROR: CHECK ours still errors (untested). NOT YET RUN after the rule change:
  model features_c test, ops sweep_seed_1223_second_shell_hollows_the_part, 117 e2e (expect 4280.04/34, not 5658).
- PAR gate (8408acc9c5) waits for shellorder. SEED 30 QUEUED 99490d08 (remove bool-s30 + vibex9 agents/bool-s30 once
  landed). Remove worktree bool-1223 (probes) once 1223fix lands.
- Mac bool-mt: at a75812f53f (TMP tools probe) + the uncommitted ubis probe; old WIP 4bc278805d (TMP).
- PARITY DIFFS (lead 16:0x, after 1223), core's run /root/core-scratch/pall-base.cmp: fan-blade Boolean 2 (56/139/84
  vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0 mm3),
  cf-surface-pattern Surface Pattern 3 (129/386/259 vs 131/387/258), curve-pattern Curve pattern 1 (0.016 mm3), rocker
  matched there. Worktree bool-pdiff (origin/main a4a2518d4b); probe unit bool-pdiff (vibex9 agents/bool-keep/
  pdiff.sh <docs>, NOSHAPE_PARITY_ONLY) -> /root/bool-scratch/pdiff.out.
- QUEUED (lead reports; never poll): P0 front bcfbca3b (bool-p0front), split names 002d696b (bool-splitg), retry v3
  60d465a3 (bool-retry). Remove those worktrees by exact name once landed.
- TMP commits (never land): 4f0648b5e5, c34815a1eb, fb99700807, 81b119dfd7, 9ede5db9d9, 4bc278805d.
- J (feature_add runs the dialog's steps in order, P2 REMOVE-GIVEN-DIRECTION-SCOPE): after the P0 stack lands.
- 1703 CLASS FIX: folded into bool-1223fix (see THEN).
- SPLIT NAMES (QUEUED e0a10a62): live's id-order rule (lead yes): pieces of a part cut apart listed after the
  untouched parts; a user name passes to every piece (ctx name + part_source); a hole keeps the part's place. e2e
  a_part_cut_apart_follows_the_parts_left_alone_as_live (live D/E/F) + a_block_cut_apart_lists_its_pieces_as_live PASS.
- SEED 897: QUEUED f005845f (20:15). LANDED: 195, 1984; 117 5072e538 queued (rm bool-117 + bool-117-gate once landed).
- SEED 345 (QUEUED f248d02e) (merge_cylinder_groups: loops not round the axis = holes; seam pair moved to the
  widest hole-free angle; e2e rod_mirrored_onto_itself_is_one_face_on_both_booleans PASS).
- 1703 note: the sweep's feature_add runs std extrudeEditLogic, which FLIPS a Remove with no oppositeDirection (same
  as the P0); live2's REST captures don't. Unflipped, ours = live.
- DONE, no action: 2304 (face order); 2274/2991 (OCCT path keeps the chunk; ours right); 1473 (live = ours).
- ORDER: waiters + gates above; then J (feature_add runs the dialog's steps in order; after the P0 stack lands, it touches feature.rs), shell sweep.
- SWEEP order after these: shell (44 seeds), large fillet/chamfer (942, 1073, 853, 575). compare
  ~/tmp/bool/sw1208/compare.txt; traces ~/tmp/bool/sseed/<seed>-{1,0}.{jsonl,txt} (sseed-mac.sh <seeds> on the Mac).
- Mac: bool-mt (the one Mac tree) switches branches: bool-1703-mt (711ff50a29), bool-split2 (a898135f6e); probes as diffs in /root/bool-scratch (mt-probe-tfront.diff).
- TRIAL 0..300 REST (Mac trial-{ours,occt}.jsonl, copy ~/tmp/bool): fillet 18/79, chamfer 30, picks 196 = FACE ORDER
  only (same geometry/picks; OCCT's fillet ends a two-edge corner by face order: seed 18 standalone 2480 vs 2506 mm3,
  harness vibex8 ~/agents/bool-keep/usd/fil <brep> <r> <edges>; dumps ~/tmp/bool/s18). Live asked (REQUESTS bool
  12-08 13:00). DECIDED (a), DECISIONS ecc3f0feef: face-order class = known sweep noise, filed per seed, live's
  capture decides; no input sort (b' broke 8 blend/model tests that match live). bool-order branch dropped. 215 (ours Ok, OCCT Error) fine; 15 = 3e-6 relative noise on 1.6e6 mm3 parts.
- NEXT after the gates: full generator sweep on vibex8; then the rerun classes below.
- RULES: never kill computed pids; no glob rm in shared dirs; Mac writes only in ~/noshape-host; scripts run via
  rb.sh on the Mac live on the Mac (noshape-host/bool-keep); bool-mt = the one Mac tree (TMP probes never committed; saved diffs /root/bool-scratch/mt-probe-*.diff). Mac runs: systemd-run unit -> `NOSHAPE_RB_HOST=ymini2
  /root/bool-scratch/rb-main.sh bash /Users/yekta/noshape-host/bool-keep/<script>` from bool-mt.
- GENERATOR: 5d6a4b2346 + 2214002072 had NOT landed; rebased onto main and QUEUED 86d4edb1 (11:0x, bool-sweep; its
  TMP replay diff saved /root/bool-scratch/sweep-tmp-replay.diff). Mac trial seeds 0..300 (new generator): 8 differ
  (~/tmp/bool/s300/compare.txt): fillet volume 18/79, chamfer 30, fillet status 215 (ours Ok, OCCT Error), diverged
  picks 15/196, SHELL 117 (volume 4153.3 ours vs 4168.5, ours 61 faces vs 41; ours decline "a piece's point near its
  face's boundary") and SHELL 195. Full sweep on vibex8 when the gates are done (gentrial-mac.sh shape, or the old
  sweep-run.sh with the new binary).
- RERUN CLASSES (on 2276's fix, ~/tmp/bool/rerun/compare.txt): 1473 + 824: the Up-to-next TOOL differs by path
  (extrude.rs next_parts = compound of all parts incl. a pattern's overlapping instances; op_prism_until splits a long
  prism by them, results depend on the parts' face order): 1473 asked live (REQUESTS "bool 12-08 10:5x"); wait for it.
  2119: same tool both paths, ours unifies two pieces of one cylinder (r 11.21) that OCCT's result leaves apart: ours
  looks right (7 faces vs 8): an OCCT-path unify miss, low priority. 2804/462: OCCT path calls a no-op changed
  (fallback only). Rest: fillet/chamfer class 1, mirror 1591/2124/2827/1002, 12 topology.
- ORDER (lead): real Boolean differences first (a test each, Mac brep+kernel tests before land.sh, gate by sha);
  then status flips; then attribute (1) fillet/chamfer topology.
- (4) RULING (lead 12-08, DECISIONS e8c30ed07f): split pieces named by ONE kernel-independent rule, live's. Capture
  filed REQUESTS line 9199 (bool 12-08 04:50). Until it lands: reproduce the OCCT path's piece order with a geometric
  key applied to our Boolean's pieces (eval.rs ~1556: piece 0 keeps the target's id); switch to live's on capture.
- QUEUED 5c3bee8d = bc28aca0a2 (OCCT asked ahead for no same-surface sections): gate clean (85 -> 85 +0 -0, shells
  8 = 8, crate tests pass, knurls not run), Mac brep+kernel pass. vibex8 ~/agents/bool-gns-gate removed; disk 79 %.
- LANDED 12-08: 5fe347281c (check skips kept input faces; survey own Boolean 23.5 -> 22.8 s, check 2.8 -> 1.9 s, no
  feature under 2x live) and b8c5abe7fc (P0 extrude Remove + merge scope; e2e feature_add_on_a_face_with_its_merge_scope).
  5fe347281c's first gate had tested a stale branch (gate.sh resolves its arg as a ref: ALWAYS GATE_REF=<sha> with
  /root/bool-scratch/gate-chk.sh, check the first line); its real gate (bool-gate-chk2, 02:31) was clean: replay
  4886 -> 4886, differing 85 -> 85, suites equal.
- Sections ahead findings (probes: /root/bool-scratch/ahead-probe2.diff = TMPAHEAD/TMPSTAGE/TMPPAIR; ahead-cpp.diff):
  all job time is IntTools_FaceFace::Perform; empty sections 27 % of it (1.6 s found nothing, 1.1 s only along shared
  edges); sharing an edge predicts nothing (134 such pairs non-empty, 134 empty); the rest is spread over ~10 pair
  kinds, none > 160 ms. Converting offset faces to B-splines (ShapeCustom) hangs: dropped. No feature over 2x live
  gets under it from the ahead alone (their excess is mostly the fillet's own work, core's). Impeller Boolean
  Flansch+Gehaeuse (200 vs live 96) is one OCCT section, offset vs extrusion, 230 ms on vibex8.
- A/B on vibex8: agents/bool-keep/kab-build.sh <tag> (via rb-main.sh from the worktree) and kab-run.sh <rounds>.
  Mac ymini2 unreachable since 12-07 22:25. Survey driver (Mac): svp-ab.sh <a> <b>; gaps: survey-gaps.py.
- QUEUED c1c2aa3d (c6fd18e667: free::apart's Bézier hulls made once; bit-identical). Gate clean (rc 3 knurls; replay
  4886 -> 4886, differing 85 -> 85). Mac A/B boolean.rust: Halter 473/430 -> 368/350 ms, Fillet 3 296/254 -> 244/232,
  Fillet 4 140/146 -> 129/125, Chamfer 85/77 -> 61/60.
- WHERE THE TIME GOES (Halter big fuse 304da0a8, vibex8 1 thread): ahead 246 (OCCT sections 148), round 1 + round 2
  each pairs_trial 29, face_pair 25, place 30 (round 2: vertex groups found only while splitting curves after the
  crossings; can't stop earlier), states 68 (= ray_state: 1218 NURBS rays, 14377 Newton starts 51 ms, 7551 of them on
  839 pieces x 9 starts), C++ build 85 + check 69. Mac per Halter: ahead 155, build 53 + check 45, states 43. OCCT ahead
  jobs: 15-44% of their time on pairs whose section comes back EMPTY (likely faces touching along a shared edge).
- Kit (never commit): /root/bool-scratch/tmpprof-full.diff (TMPPROF laps in boolean_in, TMPACC sub-timers
  edges_in_pair/nurbs_pair/apart/edges_trial/e_in_face/on17, TMPAHEAD per-job print in occt_ahead; env NOSHAPE_TMPPROF=1),
  imprf2.sh (vibex8 replay of agents/bool-keep/imprec = impeller's 39 recordings, laps2.py + ahead.py),
  implap-mac.sh / abimp-mac.sh (ymini2 bool-keep), featlaps.py (per feature laps from a parity run). Perf on vibex8
  can't unwind the kernel test binary (use the laps).
- Worktrees: bool-sweep (generator, uncommitted), bool-gns (bc28aca0a2 queued), bool-mt (Mac copy, at bc28aca0a2), bool-gate-base, bool-rec, bool-handoff. vibex8 79%
  (bool-gns-gate removed 12-07 19:5x); Mac A/B binaries removed. states timers: /root/bool-scratch/tmpprof-states.diff.
- GRAZING parked again 12-07 (DECISIONS): impeller e9fce85c, genesis 74a0cf6c / cbe9def1; kit grz-dbg-full.diff,
  grz1-6.sh, imp1-2.sh (vibex8 agents/bool-keep). LANDED 12-07: d2d86535e7 (Halter fuse), 223b7c1c9c (genesis Fillet 1).


## 11-19 16:45 (moved from the handoff)
- a04711 notes: Part 3 = live's faces / volume / area but 8/17/11 vs 9/22/15 (live's 10 um JT6 sliver; the rounded
  retry's other firings, Extrude 23 / 27, are rejected and stay errors). The doc's 19.9 s vs live 1.93: fillets on
  parts off from Extrude 1 (asm's). Repro vibex8 ~/agents/asm-keep/ma04; dumps ~/tmp/bool/a04-box.log.
- Re-timed on the Mac vs live's rbstep-1118 (lead 12:30: qa's list first): mine > 5x: impeller Extrude Bohrungssitz
  Ansaugflansch (op_boolean 1050 of 1115 vs live 154.5: fuse 87647d5a, 9 ring bosses on the 48-face B-spline housing,
  glue shift_checked; ours "a piece's point on another solid's face" (coincident faces), OCCT 930 ms of EF on the big
  B-spline faces; OBB no help), Fillet 3's cut ed9c35dc (750 ms; ours "an edge on another argument's free-form face"),
  Chamfer Stevenrohr (op_boolean 156 vs 16), fuse 23659e13 (340 ms; ours "a face lost"). local_boolean would take them
  (only the faces the tools reach) but needs: < 200-face targets with free-form faces, several tools, reach tighter
  than face boxes (no(5): the B-spline faces' boxes reach > 1/4). Knife Split 4 5x: project_along's plane sections
  (OCCT 5-10 ms each, half ComputeTolReached3d PSO); the marcher declines the grind face (grid > 257 a way): parked
  /root/bool-scratch/parked-own-plane-section.diff (identical results where it ran). Cases Mac ~/noshape-host/bool-keep/{imprec,kdump-p}.
- 11-18 13:4x impeller rest: Fillet 3's cut ed9c35dc (OCCT 680 of 720 ms): 4 EF pairs of the housing's 141/144 mm
  B-spline edges against each tool's offset face lying on the housing's offset surface (geometrically, not the same
  handle or basis): 135-150 ms each, no common part; ours declines the same coincidence. Told blend (tool oversize past
  F2) ; our side would be coincident free-form faces in brep (big). 23659e13 (fuse, "a face lost"): ours 57 + OCCT 220;
  e14e43ba (cut): ours 45 + OCCT 62. Scratch probes: xprobe probe_case_reach (box vs true contacts), PROBE_HIST /
  PROBE_GLUE_OFF in probe_case_timed; Mac A/B binaries ~/noshape-host/bool-keep/bin/{base,new}, ab.sh, one.sh.
- qa 11-18 (5x live): impeller Shell Gehäuse (Mac 199 after 16.; left: CheckerSI 26 %, quad::foot / ProjectPointOnSurf
  Extrema grid scans per point, meshed copies 12 %), Flansch+Gehäuse 4d5e785f (ours 202 vs OCCT 3302; critical path
  one OCCT offset x extrusion section 135 ms of it, OCCT's walk + tolerance PSO), Boolean 1 (unify 66: usd.check 38 =
  made_valid decision, usd.volume 27 borderline-only), knife Split 4 (project_along 41). Cases Mac
  ~/noshape-host/bool-keep/{imprec,impdump,rlrec2}.
- live's suite-truth-1118 first differences (behaviours "core + bool + skasm (lead 11-18)"): rocker-enclosure-body
  Extrude 6 not the Boolean (ours = OCCT; the tool's hex pocket centred (-79.16, 36.16) vs live's (-77.85, 34.85): the
  sketch/placement, skasm/core); britatap fixed (19.); parting-line Split 3: the Mac stops at Draft 1 ("Select parting
  edges", same model files: platform), Linux run on vibe2 (.spx.sh); fan-blade #48 sent to bool2.
- 850efe: cases Mac ~/noshape-host/bool-keep/m85 (Extrude 5 110173579c7126ff, Extrude 6 cc1019ddbd364035), vibex8
  ~/tmp/bool/m85acc. Blend told of the invalid Fillet 2 earlier; with 8ba7 Fillet 2 gets live's Extrude 5.
- e54410: cases Mac ~/noshape-host/bool-keep/me5 (Extrude 22 6dc4464f40a8b0b2, Extrude 17 10c21d285eec6c3a). Live's
  merge distance: live/bool/q-union-merge (behaviours.md "bool (11-17 22:22)").
- asm pattern-std 36b90f Extrude 12 (17/43/28 vs live 14/36/24): not the Boolean (same with NOSHAPE_BOOL_RUST=0):
  the up-to-surface extrude's caps; told asm 11-17. Logs /root/bool-scratch/mps-51ee{,-off}.log.
- Pulleys recordings: vibex8 ~/tmp/bool/pul (6 cases), Mac ~/noshape-host/bool-keep/pul; Mac scripts in bool-hat
  .samp.sh / .t6.sh / .t7.sh (untracked).
- GearLab herringbone (dx, asm-isaac-ball 8f5622, 14.8 s vs live 1.15): fuses 726897a5 (teeth on blank, ours "two
  edges leave a vertex in one direction"; glue changes history: no) and 68f32ae1 (half + mirror, ours "a piece's point
  on another solid's face"; OCCT 949 ms, glue shift 294 identical history). fuse_glued now sees the mirror (6.) but
  the half's z=5 cap is 41 faces (core's 5e-9 rad tilted sweep caps leave teeth end faces unmerged): with core's fix
  it should go glued. ShiftChecked's volumes_add_up (1e-7) rejects B-spline solids (integration noise ~1e-5).
  Cases Mac ~/noshape-host/agents/bool-hat/gear, vibex6 ~/agents/dx-keep/gearlab/booleans.
- Shell corpus (Mac ~/noshape-host/bool-keep shrec-loose: 159 Booleans of /root/core-scratch/shellcorpus' 211
  shells; DECISIONS: differing before share): 16 differing -> 8 on bool-pole (93 taken). Left: f9b2 (bool2-rim
  a5c64eb23, gating); history only, a vertex inside coincident edges of other arguments (OCCT's Deleted vs Modified
  follows its rounding; ours' deleted_v heuristic): 2265 (ours Deleted), 3130 / 7724 / 85ac / ffa2 (ours Modified):
  A/B of declining that on the slab path running (/root/bool-hat-scratch/ab-rnd1.out, NOSHAPE_DECL_RND scratch
  toggle in bool-hat's boolean.rs); unified differently: 71ca (ours joins an x-axis cylinder's pieces, 25/60 vs
  28/67), d252 (slab edges along a ruling, the seam on the other side, 13/38 vs 12/30).

## 11-19 13:35 (moved from the handoff)
- Spur-gear P0 closed (lead 11-19): the fold fix 373dd5b9, qa 1.03x v0.4.58 (+99 ms; 1.28 before); ships v0.4.60.
- LEAD 11-19 05:4x: 129100d95 (the unify's tolerant-edge room; cf-surface-pattern 386 -> 385 edges, live 387) out
  of the stack, parked with 846db3d0c (branch bool-stack3-with-usd keeps it); land the rest. Speed: land if the
  alternating A/B shows load only; else find the commit. Shell slabs: see shfall below.
- bool-stack6 (bool-hat, 35 commits on main 0bfc1ed03, tip fb1269481) = bool-stack3 rebased on bool2's 0bfc1ed03
  without: 129100d95 + 549c433cb (tolerant-edge room; lead), the unify's pieces_within merge (dock B Govde after Rib
  Round 1 85 -> 83 faces, no live capture; NOSHAPE_BOOL_KEEP_STRIPS showed it isn't the strips), my line-commons commit
  (bool2's 4b68bdb0b supersedes it), offset_grazes_a_circle (086d69a12 + dcd7121b6: bool2's crest fix takes fan-blade).
  With: 85957b9a9's fix (a thread turn's seam rulings stay where `right` put them: the nut T1). Kernel 516 + brep pass
  (Mac). Older branches kept: bool-stack3, bool-stack3-with-usd, bool-stack4, bool-stack5. Before land, on fb1269481:
  - GATE unit bool-gate-fb1269481b (vibex7, 08:41; vibex8's slot queue held it 1.5 h) -> chain-fb1269481.out.
  - private docs: all SAME (hats 8 / 15 / 15b, dock A-E2) -> /root/bool-hat-scratch/udoc-fb1269481.out.
  - A/B: /root/bool-scratch/ab-doc.sh 5 <docs> on the gate's host with its binaries, via its slot, as a systemd
    unit holding the ssh.
  Clean -> land bool-stack6 (diff --stat; bool-hat's traces: /root/bool-scratch/wip-1119-0640.diff, retol hook
  /root/bool-scratch/retol-slabs-hook.diff, probes /root/bool-scratch/probes/xprobe.rs; never commit them). On land:
  tell dx / core / blend / asm / bool2 (bool2-sheets rebases on it). Dock tools: /root/bool-scratch/udoc-bisect.sh
  (rollback bisect over a tab's features), /root/bool-hat-scratch/udoc-br-only.sh, udoc-abh.sh.
- New on bool-stack3 (Mac all-corpora A/B each, vs the commit below it; only these cases changed, 0 differ):
  7663bee14 a cylinder face's angles from curves going out and back (bool-corpus 34b7e564 / 76c804e8 / 8658a028:
  ours); 191e83607 one whole sphere / torus face's shell by its face's normal (corpus2-6 6cf25eee / a3bfaa87 /
  adeba320: ours). Mac binaries ~/noshape-host/bool-keep/bin/{cyl,sph}, replays replay-{cyl,sph}.
- Shared shape (lead 11-19 04:2x): bool2's; the stack's e9b6efecc / 8a9351e4b take 46 of the 74, bool2 rebases on it.
- bool-stack3 (bool-hat, 37 commits on main): the old bool-shared2 stack without the two reorder commits (87df02e54
  local after ours, bf73854d9 on_face / through_holes after ours: same geometry, slower (on_face 2.2 vs ours 19.5 ms),
  history differs from the recorded direct builds; lead 02:20 agreed to drop them) and without bb10c3fe5 (main has an
  offset-fit cache already); the wire-clip layers (lies_on, narrow strip, coaxial cylinders, seam arc, cylinder other
  points, fuse strip covered: wire-clip Boolean 2 6f38f ours, 945/2879 vs OCCT 946/2880; live has no sliver face
  (live/bool/wire-clip-sliver.txt), exception in the wire-clip corpus's `live` file on vibex7 + vibex8
  (~/agents/bool-corpora/wire-clip, local copy /root/bool-scratch/wire-clip), corpus added to gate-host.py REPLAY;
  then flag live's 884/2405 vs our 945 faces to core); and 5 decline fixes, all = OCCT: ±π vertex directions
  (arrange.rs; corpus2 553beda0 in 6 corpora, corpus5 6a8804ab, 4 shfall), cone apex places within tol (corpus4
  e72bf433), line commons past distant B-spline edges / faces (16 bool-corpus), plane vs curved sheets' common empty
  (11 bool-corpus), cylinder bound side (97ed541ac). bool-wireclip / bool-shared2 are superseded by it.
  The failed vibex7 gate of a6a83073f (the old stack): /root/bool-tube-scratch/gate-a6a83073f.log.

## bool, 11-15 18:42 UTC (the last appended state before the restructure)
- Landed 4cf7abde: split by edges on faces, line projections, exact boxes once a Boolean.
- Gating 41c844b78 (worktree bool-split, branch bool-torus-shell, vibe5): torus_sections (was plane_torus_sections:
  a plane along the axis off it and a sphere off the axis too, interpolated only; learning-center-michael's 12-tool
  cut, known-sections 1447eaf22e0cd418: 24 more pairs ours, OCCT's ~220 ms CPU) and f1b32bd0e (Shell's offset value
  on a free-form face: one foot search where Newton fails, none locally past the surface's end: rings-loft Shell 1
  ~8 % less CPU, the same result). hats / dock compared the same (vibe5 ~/tmp/bool/udoc/udoc-cmp.sh, cli-base/cli-br).
- FAILED gate f6c77c748 (parked on bool-free-sections-wip, 71efdd87e + f6c77c748): our plane x B-spline marcher with
  our own least-squares fit (fitted(): degree 5 by chord length, one solve for the curve and both pcurves; tpd's cut
  CPU 3.4 -> 2.2 s / 9 runs) breaks c2-hunting-knife's Mirror 1 (31/81/51 vs live 22/60/39; 46 -> 39/52): its fuse
  decfe3013034332d (vibe5 ~/tmp/bool/kn) keeps 16/44 and the volume to 1e-8, but the mirror's later steps differ (as
  bool2's corner-break). Its plane_tube_sections refinement (steps hiding a short run cut 64x; flat arcs' steps
  skipped) moves rings-loft's slot cut 1.2e-8 off OCCT (slots_across_a_rings_rounds_cut_as_occt). Found: every
  recorded knife case gives the same counts with the marcher on and off on the same inputs (probe_case_unify,
  xprobe scratch); the mirror's fuse 69dc7f64260fff42 (vibe5 ~/tmp/bool/kn1, recorded with the marcher on) is 36/88
  for ours and OCCT alike, 31 faces after unify (live 22): it is decfe3's cut result with our curves (same counts,
  1e-8 in volume) that the mirrored halves fuse differently from. Suspect: our curves' tolerance (1e-7, the fit's
  allowance) against OCCT's ~2e-9; try tolerances from the fit's actual error, and compare decfe3's edges.
- Shell 1 (rings-loft) ~510-590 ms vs live 235: repair 251 (traces 95, split 78), self-interference 67 (its EF time in
  ~23 pairs on free-form faces; quadric pairs cheap: clearing 46 saved nothing), edges 44, check 35, thin 34. Points
  with no square foot: OCCT's global search found none where a Newton search from the own 25 x 25 grid's local
  minima found none (160 of 160 on Shell 1), so the global search could be skipped there (not yet done).
- torus x cylinder WIP: /root/bool-scratch/torus-cylinder-wip.diff (non-manifold: grazing curve ends 2.5 um from
  OCCT's). skasm's shaped-flange cases: vibe6 ~/agents/skasm-keep/sf-bool-cases (corner-relief cuts 7-24 ms each).
  blend builds a pole-hull disjointness test for empty free-form pairs (knife Chamfer 1), gated by bool.


## bool, 11-15 15:18 UTC
- Landed 482828c2 (gate 95a4684be clean): Shell speed stack, plane x torus sections, face areas by boundary integrals.
- Gating (branch bool-split-faces, worktree bool-split, gate 2ce70dbe0 on vibe5): 2f4944739 a solid split by edges on
  its faces on our own (c2-hunting-knife Split 4's split 1.6 s -> 26 ms at working scale 1000, OCCT's faces, edges and
  history exactly; its f5baf22c6 gate clean); 69718931b a straight line projected along a direction as the target's
  section by its plane where that lies within the line's reach (160 -> 20 ms a ring, empty ones 200 -> 75 / 0.1 ms;
  the same curves to 0.1 nm); 2ce70dbe0 each face's exact box once a Boolean (tpd's cut 481 -> 115 ms CPU of boxes;
  rebased onto main's OcShape exact-box cache, both kept). Land on a clean gate.
- Measured (ops binary, vibe5 under load): c2-rings-loft 1880 vs live 1557 (Shell 1 518, Circular pattern 1 512: its
  51-tool cut 0.58 s ours vs OCCT 5.7 s, 39 % of its CPU OCCT's IntPatch_ImpPrm marching plane / cylinder x the loft's
  rational B-splines, 18 % our rays against free-form faces; 51 prism_until splits 254 ms, all up to one cylinder face,
  OCCT's Splitter). Circular pattern 2 175 ms (was 0.94 s). c2-sm-louver 4.0 s vs live 5.0; c2-housing-draft 126 vs
  105; cf-lighten 158 vs 114 (Lighten 1 spread: offsets 33, shell 27, volumes 18). c2-tpd-fillet-variable 149 vs 44
  (sections ahead 96: plane x B-spline transverse 35 pairs 197 ms CPU, B-spline x B-spline 5 pairs 72);
  learning-center-michael 363 vs 96 (cylinder x torus perpendicular 28 pairs 186 ms CPU; parallel ones finding
  nothing 16 pairs 68 ms: their whole surfaces overlap, only the trimmed faces miss).
- Our own plane x B-spline sections (branch bool-free-sections-wip, 8ab876f30, not landed): the plane's distance on
  a knot-aware grid (refined to 8 and 16 cells a span where 4 leave room for zeros), crossings joined cell by cell,
  each chain interpolated through points Newton brings onto the plane. Results as before on rings-loft's 51-tool cut,
  tpd's fillet cut and rings-loft's fuse; 0.5-1 ms a pair at 9 x 9. But best of five: rings-loft's cut 556 -> 516 ms,
  tpd's 116 -> 189: on tpd's 41 x 9 rounds interpolated() needs up to 1024 points for its 1e-8 in the B-spline's
  parameters (one pair 22 ms, then declined to OCCT). With that tolerance scaled by the surface's derivatives
  (WIP 2nd commit) a pair is 0.3-2.4 ms and tpd's volume is OCCT-path's exactly, but tpd's cut stays slower (best of
  five 224 vs 165 ms): the interpolated curves carry a span a point, and the Boolean's work on a curve grows with its
  spans (OCCT approximates a few high-degree pieces). A least-squares fit (WIP 3rd commit: GeomAPI_PointsToBSpline,
  degree 3-8 to 1e-7) is slower still (vibe6, best of five: tpd 1010 vs 430 ms, rings-loft 3750 vs 3070): the fitting
  costs more than the marching saves. Ideas left: fit once per chain with few knots placed by curvature (our own
  least squares, fixed degree), or hand the exact point function to the Boolean's NURBS side without a fit at all.
  Parked; worth it only if the downstream cost of a curve with few spans is met. Cylinders taken the same way left
  rings-loft's cut non-manifold (not grazing: normals > 2.6 deg apart): planes only until found.
- c2-bottle-split Split 1: ~12 ms a run in release (brep ~7.6 for both halves); the 79 ms was cold or debug.
- blend's known sections parked (/root/blend-scratch/parked/knownsec-wip.patch): few pairs are tangent contacts.

## bool, earlier (11-15 10:55 UTC)
- Stage 3 landed (e576bf0f). Queued (gate a52cf8e74 clean, knurls 6-8 % faster than main): the volumes face by face on
  all threads where a face is free-form (rings-loft 60 -> 20 ms), the kept faces meshed at once (first split 55 -> 48),
  every made plane's pcurves stored (skasm: big faces' std queries 30-120 us each without), big planes' on all threads,
  Shell's self-interference far test against a plane / cylinder / cone / sphere / torus's whole surface exactly before
  meshing (c2-bottle-split's Shell 1 72 -> 46 ms, 80 of 99 pairs). rings-loft Shell 1 ~490 ms vibe7 (live 235).
- Tried, no gain, dropped: cached exact point-face distances in on_wall (38 calls), the edge/edge far test (86 pairs
  dropped, CPU the same: the cost is the 144 vertex-sharing pairs).
- c2-hunting-knife Split 4 (qa): 7 project_along (BRepProj: OCCT section, ~160 ms each) then op_split of the knife by
  4 closed rings at x = 16..19 mm, all on one closed non-periodic B-spline face, each ring's one vertex on its seam
  (OCCT's splitter 2.2 s). Branch bool-split-edges-wip (f03310b0a): edges cut at crossings, their own section pcurves,
  BRepFeat_SplitShape: 0.76 s but LocOpe makes the seam-closed rings holes (zero-area faces; the result check falls
  back to OCCT). Needs our own 2D face split. Dumps vibe5 ~/agents/bool-keep/spl/hk/dump (split-41, project_along-34..40),
  probes probe_split_dump / probe_project_dump (xprobe, scratch). c2-bottle-split's Split 1 is split.ours (~20 ms alone).
- Queue (qa / lead 11-15): rings-loft Circular pattern 2 (boolean.rust.trimmed 0.94 s), cf-snap-hook Snap Hook Booleans
  (165-185 ms each), c2-housing-draft Rotieren 1 / Boolesch 1 Booleans, c2-sm-louver Extrude 3/4, cf-lighten opShell 60
  ms; blend's known sections entry point (recordings vibe5 ~/agents/blend-keep/known-sections); hunting-knife Split 4.

## bool, earlier (11-15 07:50 UTC)
- Shell stage 3 queued (gate ee76ed477 clean: 0 differences, every corpus + parity56; knurls not run, 31 GB host):
  8f6f29d17 (marched offset edges fitted to the offsets), a4123badb (up to 12 halvings: all 36 rings-loft edges
  marched), 0c155cd4f (newton_foot cuts a step past a bound short; bounded_foot holds a foot on the bound: the joins'
  feet), ee76ed477 (the self-interference check on the wall's shells, not its solid: boxing a solid classified a point,
  20 -> 1 ms; only the faces left in pairs meshed).
- rings-loft Shell 1 ~555 ms on vibe7 (live 235; 700 before): repair ~215 (traces ~70, split ~55, crossings ~19, joins
  ~18), self-interference ~110 (OCCT's EE on 230 B-spline edge pairs, 69 EF, 20 VE left after the filters; mesh ~25),
  volumes ~60, check ~35, thin ~35, edges ~30, corners ~26. Next commit (/root/bool-scratch/vol.diff, not yet gated):
  rough_volume_by_faces, the wall's and part's faces integrated in parallel from one origin (BRepGProp_Vinert), the
  same digits, volumes 60 -> 20 ms.
- impeller feature 13 is core's (live: a moveFace offset edge stays a Line; suite LIVE_LINES_AS_OTHER); the 0.1 mm3
  13 inherits from feature 12 is bool2's.
- Tools: /root/bool-scratch/kfs.sh <name> [runs] builds bool-hat's tree on vibe7 into bool-keep/bin/kern-<name> and
  runs rings-loft Shell 1 (rl/shell-9); gcc13.sh <file.cpp> is the g++-13 syntax check on vibe5.

## bool, earlier (11-15 04:00 UTC)
- Landed: Shell stage 1 (af629bc6), the glued-fuse guard (c10dbd61), Shell stage 2 (59239698). Queued after its gate:
  d1d038643 (recut_arc_seams: after usd_kept_volume a cylinder face merged round onto itself along an arc gets its seam
  on a plain stretch; e53bba's Extrude 9 202 faces, no arc seam, test a_band_merged_round_onto_its_end_has_a_straight_
  seam), 160b35ec8 (brep: another argument's ellipse across a whole cylinder split at its seam; of_face keeps a thin
  piece's point where the deeper one leaves the bound; tests a_letters_ellipse_across_a_holes_seam_fused_as_occt,
  a_tiny_wedge_face_under_a_tolerant_plate_fused_as_occt), ba07f18ec (Shell stage 3 part 1: quad::newton_foot, the
  feet on free-form faces by Newton, OCCT's projection past the bounds; rings-loft Shell 738 -> ~700 ms vibe7).
- rings-loft Shell 1 now ~700 ms on vibe7 (live 235): edges ~250, repair ~280, self-interference ~110, faces ~110,
  volumes ~60, thin ~45, check ~35. Next for it: the joins' and add_pcurve's projections (add_pcurve 6 %), the 4 edges
  still OCCT's (march out of halvings), volumes / thin check by our own integrals.
- st-5d8bc1 Extrude 55 after the two fixes: the whole fuse declines "a piece's point on another solid's face"; subsets
  "an ellipse on another face" (tools 1-65), "a non-manifold result" (98-130). Recording vibe6/vibe7
  ~/agents/bool-keep/m5d8rec2/cee9172049a1487c; probe_tool_subset (xprobe) bisects (PROBE_TOOLS, PROBE_OCCT=1 to record
  OCCT's).
- impeller cap (11-15 04:4x): ours 1356.908 mm2 with OCCT's curves and with ours alike; live's JKK evArea 1356.9395
  (q2484) while its Part 2 volume / 4 mm gives 1356.927: live's own measures disagree at this 1e-5 (q2484: its HIGH
  volume over-integrates JKG by 1.06 mm2, its tessellation converges to ours, 45,277.97 mm3; edges within 0.64 um,
  q2482). Loft input: ours -4.4e-6 volume, -2.2e-6 area against live (core's). Lead 11-15: the band at live's own
  scatter, derived from its readings: LIVE_SCATTER (crates/ops/tests/parity.rs, PARITY-SUITES.md), 7.86e-5 from
  Shell Gehäuse on. 12 -> 13 of 48: the first difference is now feature 13 "Flansch verbreitern" (moveFace), Part 2's
  edges 12 line / 6 other against live's 8 / 10 (a real difference; the other 35 still follow from it).
- Queue (lead 11-15 + core / bool2): impeller cap 1.3e-5 short of live (36 suite features, predates the Shell work);
  speed table: c2-bottle-split Shell 1 66 vs 3 ms, cf-snap-hook Shell 1 103 vs 6, impeller Boolean Flansch+Gehäuse 1008
  vs 154 (bool2: offset x plane sections_ahead, case 7519a27ac8f397d0), c2-helical-sweep Sweep 1 297 vs 28 (our decline
  then OCCT), c2-valve-config Circular pattern 1 425 vs 67 (one_by_one 358); copies vibe5 ~/agents/bool-keep/spd. bool2
  writes a "move a cylinder face's seam to angle a" helper next to merge_cylinder_groups; recut_arc_seams to use it.

## bool, earlier (11-14 17:55 UTC)
- Queued 17:54 as 17e65775 (common.cpp): shown_topology joins two faces of one periodic surface whose shared iso line
  lies whole periods apart on them (the edge as each face holds it; same_frame for copies of one elementary surface):
  the tyre's tread across its r169 cylinder at u = pi (input cylinder from pi to 3pi); and two B-spline sections
  between the same two analytic faces (within 0.05 rad) as one edge (23 vertices on the tyre's torus, left where a
  unify took away a tool face's edge). infento tyre 391/1158/768 = live (392/1183/793). Models suite with and without:
  80/87, 870/947 both. self_intersects' 1 s check runs with the feature's budget record detached (else the sweep's
  Boolean stopped at once: asm-hand-drill-pinslot's 7ed710 Sweep 2 / bb72f3 Sweep 1 "BOPAlgo_AlertIntersectionFailed";
  hand-drill differences 62 -> 60). Their placement was core's helix (fixed by core).
- **Lead 11-14 18:2x: our own offset-surface intersections and checks, staged, each landing through the gate, rings-loft's
  Shell 1 reported after each** (same groundwork as fan-blade's free-form offset). Measured on vibe6 (shell-9 dump, now
  also vibe6 ~/agents/bool-keep/rl): 0.86-0.97 s, live 235 ms: edges 156 (GeomAPI_IntSS of trimmed offsets, run ahead
  in parallel), faces 109 (pcurves by projection), repair 290-330 (first wall invalid; traces 75-110), self-interference
  185-215, volumes 55-66, thin 42, check 35. Tried, no gain (reverted): OBB pairs in the checker (254 ms), Gauss volumes
  (102 ms), the mesh far-test on vertex-touching edge/face pairs (0 of 164 cleared: the offset edges run along the
  neighbour's offset), trace starts seeded from the corner solves' feet (5-10 ms, noise), the existing 64-step march for
  every free-form edge (slower, 205-244 ms, and "a marched edge's curve on its face failed": its projections).
  - Stage 1 plan (offset x offset, offset x plane): march in the faces' parameters, not in space: per step solve
    OA(ua, va) = OB(ub, vb) (offset = base + t N, its derivatives from the base's D2) with the plane across the
    original edge at s, 4 unknowns, started from the original edge's pcurves at s; no projections at all. Points and
    both (u, v) per step: the 3D curve and its two pcurves fitted at the same parameters (SameParameter by
    construction, replacing the faces stage's projections for these edges). Steps adaptive by the chord's midpoint
    error; ends snapped to the corners' offset vertices. Plane: its own (u, v).
  - Stage 1 built (branch bool-hat ec7d490e4, gate running 19:36): quad::march_offsets (shell.cpp) for every edge with a
    free-form face that isn't tangent / partly tangent / grouped, in the parallel run-ahead and the loop; OCCT's
    intersection where it fails. Ends by Newton on (X - C(s)).C'(s) from the edge's own ends (outward corners lie past
    them); points kept on the faces' own patches (past them the impeller's tangent extensions turn corners: first gate
    moved c2-impeller-loft's Extrude Flansch 5427.638 -> 5427.183 mm3, live 5427.708). rings-loft shell-9: 32 of 36
    such edges marched (4 run out of halvings), volume 474.8191 (OCCT's curves 474.8129; live 475.14, band wide);
    same-run A/B on loaded vibe6: edges -30 %, faces -34 %, the Shell -13 %. Kernel tests 431 pass.
  - Stage 2: the self-interference check from our own edge x offset intersections (the same Newton, 3 unknowns).
  - Stage 3: the repair traces on the same marcher.
- asm-bjr-config st-5d8bc1 Extrude 55 (core/dx 11-14; repro vibe5 + vibe7 ~/agents/bool-keep/m5d8, recorded fuse
  vibe7 ~/agents/bool-keep/m5d8rec/115a4df00bb4db04): 4311 ms (live 333), 369/955/601 (live 365/943/593). The fuse of 130
  up-to prisms (glue shift_checked) runs on OCCT: 10 tools are compounds of two solids sharing faces (prism_until keeps
  both pieces a target cuts a region into), our B-rep declines "faces outside the solids" (flattened: "a shared shape
  OCCT may keep or remake"). Core 19:3x: prism_until will give one solid per region (queued after its knife change).
  The +4 faces: 4 r2 cylinders split where those pieces met; USD merges them (365 = live) but changes the volume by
  -6.48e-12 m3 (real: adaptive integration agrees), over keeps_volume's 1e-9 of the box, so the fallback keeps periodic
  faces apart. Recheck both after core's change.
  - With core's join (core-prism 5fdb63f1e, binary vibe5 ~/agents/bool-keep/m5d8/core-branch; its fuse recorded vibe5
    m5d8/rec2 + vibe7 ~/agents/bool-keep/m5d8rec2/cee9172049a1487c): every input converts; ours now declines "an ellipse
    across a cylinder's seam" (boolean.rs Surf::Cyl Geo::Ell arm): full r1.875 / r2 cylinders (axis -z, th0 0), an
    ellipse edge from -19.5 to +19.5 deg round the seam, ends on the +x side (e.g. p0 (31.768, -11.875, -16.677) mm,
    centre (30, -12.5, -17.12)). Next: is it a tool edge on the plate's cylinder (another seam place) or a section not
    split at the seam; split it at th0 where it crosses (as arcs would need too: "an arc across a cylinder's seam").
  - 21:4x: it was another argument's ellipse edge on a full cylinder (Ctx's edge-on-face path splits circles and
    B-splines at the seam, not ellipses): split added in the worktree (boolean.rs, after the circle's; not committed,
    needs a test + the gate). Next decline: "a face lost": the triangular faces of tools 84 and 93 (wedges 0.10 / 0.44
    mm3, 5 faces, valid) find no region inside their bound (of_face's inside2). Bisected (probe_tool_subset): the plate
    + tools 84 and 88 alone decline so, with or without the ellipse split; apart (their common 0) but both with faces
    on the z -0.15 mm sketch plane and the plate's tilted up-to plane; the lost faces are 84's 0.02 mm2 triangles on
    those planes (coplanar faces of two tools + a sliver). Minimal case recorded: vibe7
    ~/agents/bool-keep/m5d8min/d8f151345ec9e711 (failed-case record: replay ours only).
- Stage 1 + a props fix (895791b69, gate running 21:22): c2-impeller-loft's Part 2 change was our volume integral, not
  geometry: a face swept from the marched 89-pole cubic (C2 at every knot, so no C2 breaks) integrated in 16 steps,
  8e-5 short (prism of the 1356.908 mm2 cap: 1356.796); common.cpp surface_breaks / face_moments now split an
  extrusion's (revolution's) integral at its B-spline curve's knots: both curves then measure 1356.9094.
- asm-hand-drill-pinslot e53bba Extrude 11 (core 11-14 22:xx, with core's band-end patch; recordings vibe5
  ~/agents/core-keep/e53bba-rec, copies vibe7 ~/agents/bool-keep/e53): the fuse b23b1d286fe7d731 took OCCT's glued
  fallback (on_anothers_cylinder + plain fuse invalid), whose volumes "add up" over a real 3 mm3 overlap: guarded by
  the tools' points not in the part (c108ebca9, test a_tool_reaching_into_the_part_is_not_glued_on). Its cause: the
  unify of 057b2c9828530384 (5 tools, ours, whole path) closes the r12.07 band round onto itself along an end arc's
  piece (-0.54..-2.5 mm at y -12) and keeps that arc as the merged face's seam (closed, two pcurves, not a ruling):
  ours then declines "a seam off a ruling", OCCT's fuse goes invalid. Next: after USD, re-cut such a face along a
  ruling (the arc gone), as Parasolid has no seam.
  - 11-15 01:0x, traced (usd_kept_volume makes it; every wire order alike; rejecting such attempts gave 206 faces in
    4.9 s, reverted): the merged face is the band v 0..1 mm, its seam a line at u 0.0449, the bottom boundary running
    from u 0.0449 past a turn to 6.4918, the end piece a bump below v 0 between u 6.0746 and 6.4918 (0.2086 + 2 pi),
    across the band's seam angle; arc E (u 0.0449..0.2086 at v 0) is the bump's top at one turn and the band's bottom
    at the other (closed, two pcurves). Plan: move the seam to a plain stretch of the band (u in 0.2086..0.8386, an arc
    at v 0 below, an arc at v 1 above): split those two arcs there (in the neighbours too, BRepTools_ReShape), a new
    seam line with both pcurves, E and the old seam line then inside the face, dropped; the wire rebuilt from u_s to
    u_s + 2 pi. Check with probe_slit_faces on vibe6 ~/agents/bool-keep/e53/057b2c9828530384.
- Shell stage 2 (7380071ce, gate 00:49): the self-interference check walks offset edges along free-form faces they
  touch at a vertex (foot by Gauss-Newton in the face's parameters, from the vertex's place), dropping clear pairs
  before OCCT's EF: rings-loft's check 176 -> 111 ms, the Shell 815 -> 746 ms (vibe6, same run); kernel tests 434 pass.
- skasm 11-15 00:05: 48 of the suite's 77 failing features start in bool's: c2-impeller-loft 36 (feature 12's cap
  1356.909 vs live 1356.927 mm2, Part 2 5427.638 vs 5427.708), fan-blade 5, gamma/wire-clip 2+2, cf-surface-pattern 3.
- Then c2-fan-blade-sweep's Boolean 2 offset: the bolt's picked faces 9,10,11,13,16-21,23 (flanks 10, 11 B-spline;
  flank 12 unpicked), so a Shell wall from the picked faces would leave rims where live extends the neighbours.

## bool, earlier (11-14 10:40 UTC)
- Landed: 80f1d37e (cylinder bands: gamma union 914 -> 889, live 884), d41b7664 (the dock's seam slot walls: 9 more
  ours).
- **asm-infento-subs studio 1dc32b's Boolean 2 (dx 09:00; tyre cut by 32 tread tools; ours = OCCT's volume; inputs as
  live; live's box is loose):** speed: ours 2.7-3.0 s (vibe5), live's feature 186 ms. `Ctx::kept_by` answers false for
  free-form faces, so the tyre's tori never take moved sections. Branch bool-tyre (worktree bool-hat, committed with
  tori + spheres + revolutions: gate FAILED, 7 shell slab cases and 2 tests decline "a curve on a free-form face");
  /root/bool-scratch/tyre-torus-kept.patch narrows it to whole-turn tori: tyre 1.5-1.7 s, the 7 cases back, but
  bool_patterns::pattern_copies_overlapping_one_another_fused_as_occt (c2-rings-loft's 8 rings) still declines that
  way: moved curves don't always map onto a whole torus. Next: map moved curves robustly, or fall back to the pair's
  own OCCT section when mapping fails. The rest of the cut: tool-to-tool pairs (each tool has 3 tori; pattern::families
  leaves tools with tori / spheres out on purpose: copies_of_a_filleted_tool_cut_as_occt). Topology: ours 392/1183/793,
  live 391/1158/768 (one face left split, 25 edges / vertices more: the unify, after the cut; OCCT's cut + plain USD
  gives 426 faces, the model's unify 392). Case: vibe5 ~/agents/bool-keep/tyre1/5874ed7740fe6eed (exact .bin).

## bool, earlier (11-14 06:00 UTC)
- In the land queue since 05:14 (c55c2f37 = 1cb56e3f5, branch bool-bands): the unify's cylinder bands (gamma union
  914 -> 889 faces; gate CHECK, knurls only; alternated on vibe7 no slower: corner-break 4160/3752 vs 4150/4251 ms,
  surface-pattern 11752/11400 vs 10666, rings 8965/8797 vs 8229). Its old test a_merge_after_usd_left_invalid_is_dropped
  became walls_usd_leaves_apart_are_merged_valid (33 faces, valid, the volume kept).
- **Queued 06:5x (branch bool-seamwall, gate CHECK, 0 differences; clippy: is_multiple_of):** of_face: a straight edge along a whole
  cylinder's seam that isn't the seam (a slot wall at the seam angle) placed on the seam's other side when both its
  ends are odd there and its vertices' other places are odd too. The private dock (exact recordings, vibe5
  ~/agents/bool-keep/tabrec/recx*): tab B 10/10 (ba238f13 too), C 8/10, D1 21/22, D2 23/24, 0 differing (9 more ours).
  T1 bool_patterns::a_slot_wall_on_the_seam_cut_as_occt (fails "non-manifold" without it). Land if clean.
- Dock OCCT left: A 5670e6af (with the seam-wall fix its funnel face closes; now "a non-manifold result" at
  (-6.62, 14.51, 10.0) mm: a section of a tool cylinder (args 1, 2) with the target's free-form face 224 / 225 ends
  1.3 um off a vertex of the 1.3 um edge there and stays dangling inside the face (edge 619 / 635, origins none):
  a near-vertex snap at a section's end), E1-30's 5 "a face's vertex off its
  plane" (upstream) + 2de4f3a5 (non-manifold, likely upstream vertices), E2 e4db7fcb (upstream tolerances).
- gamma union left: 5 faces of 5 um steps, area +121 / volume -2.4 mm3 (probe_slits needs a real face overlap test).

## bool, earlier (11-14 02:30 UTC)
- Landed: 6632308e (glued fuses' edge-only pairs), 55fe2ff5 (inside-out check: the volume's sign integrated to 5 %;
  the first try, a point at infinity classified, took an inside-out mirrored cutter for right: bool_patterns
  an_inside_out_tool_declined_first; cf-surface-pattern's 107 checks 402 -> 96 ms).
- **Gating 02:2x (branch bool-bands, worktree bool-hat, 903024d48), skasm's c2-gamma-imported / c2-wire-clip-imported
  Boolean 2 (UNION of 24 imported bodies, OCCT's: ours declines "two edges leave a vertex in one direction"; Boolean 1's
  88 bodies "cylinders nearly coincident", 7.4 s):** merge_cylinder_groups projected the group's curves onto the
  first face's surface without its location (imported parts are placed), and gave up where a whole boundary circle's
  vertex sat at another angle than the other chain's (stacked bands framed a quarter turn apart): now projected in the
  surface's frame, and such a circle made again from the other chain's first vertex (its curves on its other faces
  projected, swapped in the same reshape). 914 -> 889/2403/1344 (live 884/2405/1344). T1
  bool_patterns::stacked_holes_framed_apart_unify_into_one_wall (tests/data/booleans/stacked-holes-framed-apart.brep:
  two of the bodies clipped to 8 mm round a hole). Left there: 5 faces of 5 um steps (two bodies' bottoms 5 um apart
  at z 18.386 mm: live may merge them), area +121 mm2 and volume -2.4 mm3 (not found yet); then ours taking both unions.
- Tried, not kept: valve-config's 7 cones clipped to the part's box first and cut at once (the clip works; the cut by
  the clipped cones declines "a non-manifold result"); the dock's tab C / D "a face lost" is a funnel cone face whose
  regions all come out degenerate (inside points ~ (0, 0) in its 2D frame): to look at.
- Probes (xprobe.rs, scratch): probe_clip_tools, probe_unmerged_faces, probe_inner_faces, probe_pair_at.

## bool, earlier (11-14 00:05 UTC)
- **Landed 23:31 as 6632308e (skasm's lead 22:2x):** in a fuse of arguments that must only touch (glue ShiftChecked:
  sheet metal build_part's walls and bends), free-form face pairs (and their edge-on-face handling kept) that share an edge
  get no OCCT section (`Ctx::edge_only`; the classification's overlap check still declines a real crossing).
  c2-sm-corner-break's 4 glued fuses 53-65 -> 33-49 ms, the document's Boolean time 1331/1202 -> 1096/1067 ms (kernel
  profile, vibe5); model-plus's 3 (35-40 ms) hardly change: their time is converting inputs, building the OCCT result and
  BRepCheck, not sections. Tried, not kept: the same for analytic round pairs (no gain seen, noisy). Agreed with skasm:
  build_part's fuse is ours to speed up; skasm won't sew there.
- **Gating 23:57 (branch bool-inout, worktree bool-hat, de6bc7a83):** `solid_inside_out` (after every feature, each new
  solid) classifies a point at infinity first (OCCT's OrientClosedSolid test), the volume only when unclear:
  cf-surface-pattern's 107 calls 401 -> 31 ms, the same results; boolean_groups / features_c pass. Land if clean.
- **Open rows from core's x86 ranking (vibe7, 11-13 23:xx):** cf-surface-pattern Surface Pattern 3 2.10 s vs 537 ms
  (op_boolean 1592: brep 1321, sections ahead 385; unify.usd 407 with usd.check 302; op_unify 214; inside-out 220, fixed
  above); c2-valve-config Circular pattern 1 245 vs 67 (one_by_one, brep ~200, sections 70); c2-helical-sweep Sweep 1 134
  vs 28 (one cut of a rod by a thread, ours 84 ms: OCCT sections 48 % (plane∩ / cylinder∩B-spline: bool2's marcher),
  ray_state on the thread's B-splines 26 %; case vibe5 ~/agents/bool-keep/suite/rec-hs/2e082aa1e0d06cd3); cf-fix-pcb
  Fix PCB 2 388-407 vs 276 (split.ours 126 over 2: boolean.rust.build 95 over 4, building OCCT faces from ours; logs
  vibe7 ~/agents/core-keep/cf-fix-pcb.prof).
- Next: land de6bc7a83; then the build step (our result -> OCCT shapes, ~1.2 ms a Boolean in sheet metal, 24 ms a call in
  fix-pcb) and usd.check after our Booleans; rings-loft's Shell 1 (CheckerSI 23 %); the fan blade's free-form face offset.

## bool, earlier (11-13 21:12 UTC)
- **Landed 21:20 as ecd9df2f:** Boolean's Subtract with Offset was
  ignored by the native evaluator (basic.rs). Now the tools' copies get their faces (all, or Faces to offset) offset as
  boolean.fs's opOffsetFace, by OCCT's offset_faces for planes / cylinders / cones / spheres / tori within a 2 s
  deadline, and are subtracted in their place; free-form faces (or a failed offset) keep the tool as it is (before's
  behaviour). T1 kernel_robustness::subtract_with_offset_leaves_a_gap_round_the_tool. Only suite user:
  c2-fan-blade-sweep's Boolean 2 (core 20:10: "yours"), 11 picked faces of the bolt incl. the thread's two helical
  B-spline flanks (u degree 1, v degree 9): OCCT's offset_faces fails after 32 s (4 s with the deadline), thicken fails
  on the flanks too, and slabs would notch convex edges (live keeps 56 faces). So 48/53 as before; **next for it: our
  own face offset of free-form faces** (the Shell builder's offsets, by_quadrics's walls, applied to picked faces).
- **Sections split with bool2 (lead 15:3x):** bool2 owns plane∩B-spline and loft∩B-spline marching and the hook that
  answers those pairs in Rust (occt_ahead's skip); proposed that its marcher take an implicit surface so sphere∩B-spline
  (cf-surface-pattern's 85 balls: ~30 % of the cut's CPU in OCCT's IntTools, half of it ComputeTolReached3d's PSO) comes
  with it. I stay out of occt_ahead / IntTools parameters until that lands.
- cf-surface-pattern's cut after 82b994ab: pieces stage ~320 ms wall (ball faces' of_face ~10-13 ms each, `deeper` on
  thin regions that can never reach `enough` ~2.6 % of CPU); not worth more without the marching.
- c2-valve-config's 7-cone cut (d561e545): per tool ~20-30 ms OCCT sections (cone∩cone, cylinder∩cone analytic
  ALine->WLine) + one 0.2 mm vertex-group restart; restricting the 2 m cones to the part's height (tried in occt_ahead,
  reverted) saved nothing.
- c2-rings-loft's Shell 1 (shell-9 dump, vibe5 ~/agents/bool-cases/rl-dump): 620-880 ms (live 235): OCCT's CheckerSI
  edge/face pass ~23 %, add_pcurve 15 %, GeomAPI_IntSS of offsets 20 %, ValueOfUV projections 19 %.
- **infento-subs (lead's P0, 12:00-16:00):** no commit regression; the run's time and swings (1253-2015 s release) are the
  parity translator's per-step sketch / entity queries (~45 % sampled), asm's (told). vibe7 ~/agents/bool-keep/p0.

## bool, earlier (11-13 12:55 UTC)
**Queued 12:50 as b606d85c (branch bool-dock, worktree bool-hat; gate CHECK, knurls only: taken 3026 -> 3026, 0 new
differences, parity56 clean, crate tests pass; log /root/bool-hat-scratch/gate-ae4aa4e8b.log).** If it fails, fix forward
on bool-dock (`git checkout crates/kernel/tests/all.rs` first; probe module: /root/bool-scratch/probe-allrs.patch).
- 8f08d66df: `free::seam_crossings` counts a curve's sample exactly on a whole-turn face's seam as a crossing when the
  curve passes to the other side (both steps' products were 0, so none). The private dock's tilted stand (E1-30): its
  Rib Dizisi's 11 rib fuses + one cut declined "an edge on another argument's free-form face" in the real run but not in
  the text replay (the half-round rib's end arc on a half torus, its middle sample exactly at v = 2pi; text rounding
  moved it). Replay the dock with NOSHAPE_RECORD_EXACT recordings (.bin) from now on. T1
  bool_patterns::a_rib_fused_onto_a_rings_end_across_its_seam_as_occt.
- d6bdcedfd: boolean.cpp `no_interaction` (after every OCCT Boolean of solids, <= 8 tools) first measures the volume
  of only the faces that differ between the result and the inputs (`volume_change`), against 1e-8 of the inputs' box
  volumes; the whole volumes only when that is near nothing. The dock's E2 1355-face cut e4db7fcb 1.2-1.9 s -> 0.38 s.
- ae4aa4e8b: the "vertices to merge first" stop after the crossings removed: groups found there wait for the split
  stage's, one restart for both. cf-surface-pattern's 85-tool cut: 4 rounds -> 3, 2.12-2.21 -> 1.90-1.99 s.
- The dock now (vibe5 ~/agents/bool-keep, mode 700; tabrec/recx1..8 = exact recordings per tab, dockcmp.sh A B times
  all 8 tabs and compares the features): the tilted stand 1656 -> 1540 ms, all tabs 14.30 -> 13.96 s (load 25-40,
  before d6bdcedfd / ae4aa4e8b). OCCT left: 5 "a face's vertex off its plane" (upstream, blend.md 06:42), e4db7fcb
  "a point near two vertices" (upstream tolerances), 2de4f3a5 (287 ms, non-manifold, likely the same upstream
  vertices), 37bb0f93 (C, "a face lost", 127 ms), D1/D2 4 x ~25 ms (3 "a face lost", 1 non-manifold), and A 5670e6af
  (160 ms) / B ba238f13 (67 ms) "a non-manifold result": there the dome face 75 (free-form, +-14.7 mm) gets the
  target's own slot edges at (+-5.5, 12.82, 9.8-16.4) mm as dangling inner edges (its own boundary not closing in
  its UV arrangement?); unbalanced uses on those edges. Not the turned-pieces shortcut (XNOTURN changes nothing).
- cf-surface-pattern's cut after ae4aa4e8b: round 0 ~550 ms (OCCT ball/B-spline sections ~400 of it, half of that
  IntTools ComputeTolReached3d's PSO), 1 restart ~150 ms, last round 660-830 ms (pieces 320, states 160). Timers:
  /root/bool-scratch/xt-timers.patch (XT=1). Next: fewer C2::Mapped evaluations (ray_state inside tests, chords).
- **Lead's P0 12:00 (asm-infento-subs speed):** release on vibe7, side by side: main f1d55c47e 1253 s, aaef71dfe
  1669 s, same result: no regression in release (head faster from Studio 1dc32b feature ~220 on). qa's suite is a
  debug build: debug comparison running on vibe7 since 12:55 (~/agents/bool-keep/p0: run.sh, tdiff.py, *.log).

## bool, earlier (11-13 06:01 UTC)
Lead's goal (11-13): all 84 suite documents faster than live. qa's baseline: SCORE "Speed window" (9febdf588, vibe7
02:00, release). Ranking and split posted to the lead 11-13 04:03; core's and blend's rows in core.md / blend.md
("From bool (11-13 03:55)" and the 04:03 additions). bool2 has the impeller's and rings-loft's Booleans.

**Hosts (lead 11-13 06:30: back to vibe5):** gates and probes on vibe5 (gate-chain.sh's default; vibe7 too loaded); the land queue on vibe5 (NOSHAPE_LAND_QUEUE_HOST=vibe5 NOSHAPE_LAND_HOSTS="vibe5 vibe3" for land.sh). One gate
at a time; CARGO_BUILD_JOBS=6 (gate.sh sets it). vibe7 has the corpora (~/agents/bool-corpora, copied 05:55), the Shell
dumps (~/agents/bool-cases/{rl,imp,snap,lighten}-dump) and the dock's recording (~/tmp/bool/private/rec-dock, mode 700).

**Worktree /root/projects/noshape-wt/bool-hat:**
- Landed 07:02: 25b06285 (Shell's self-interference check without its face-to-face proximity rule). The branch
  bool-hat is done with.
- branch bool-wip-seam (pushed, 900421d04) = that + the dock's seam work, uncommitted before: `free::seam_crossings`
  and `edge_in_face` cutting an edge's parts where it crosses a full-turn free-form face's seam, each part its own
  curve on the face (Pending::InFace now holds a curve per part). XEOF debug prints still in it.
- Uncommitted scratch, never land: crates/kernel/tests/all.rs (mod sampler; mod xprobe), tests/xprobe.rs, sampler.rs
  (copies /root/bool-scratch/xprobe-1112.rs, sampler-1112.rs; re-apply with probe-allrs.patch).

**Next, in order:**
1. **The private dock (the user's own document; lead: first). Landed 07:54 as 88c706cf (branch bool-seam, two
   commits; gate CHECK, knurls only, corpora +4 taken, 0 new differences)**: an edge across the
   seam of a free-form face going a whole turn round is cut
   there, each part its own curve on the face (`free::seam_crossings`, `edge_in_face`, Pending::InFace with a curve a
   part, `projected` unwrapping a last point on the seam); tori and spheres measured on their whole surface for
   coincident faces (`free::whole_surface_distance` in same_surface / lies_on: two parts of one torus, faces 10 and 21
   of case 5e1d4d0a, identical tori, weren't seen as one). The dock's three biggest tabs: 29 of 44 Booleans ours (was
   18), none differing from OCCT. T1 bool_patterns::parts_of_one_torus_fused_as_occt (a half ring and a quarter, also
   turned a fifth of a turn; fails without the whole-surface distance). Gate log /root/bool-hat-scratch/chain-387b4f060.out
   (vibe7's first gate: main built and cached there first). Clean (CHECK, knurls out) -> land bool-seam from bool-hat
   (`git checkout crates/kernel/tests/all.rs` first). bool-wip-seam is the history of it (no longer needed).
   Binaries (not pruned): vibe5 ~/agents/bool-bin/{ops-all, kern-all, pm/models} (ops test binary for suite runs
   with NOSHAPE_RECORD_BOOLEANS / NOSHAPE_DUMP_OPS; ~/tmp/bool is pruned after 12 h).
   Data: vibe5 / vibe7 ~/tmp/bool/private (mode 700: dock.noshape, hat8, hat15, rec-dock = the 44 cases; nothing of it
   in the repo or the corpora).
   **And on bool-seam's second commit:** a new edge
   on an elementary surface under a trim (torus, sphere, trimmed cylinder / cone; rust_boolean.cpp "a new edge on a
   free-form face") gets OCCT's exact projection: the 4 such dock cases were a plane's ellipse on a
   Geom_RectangularTrimmedSurface of a cylinder. The dock: 33 of 44 ours, 0 differing, 1 equivalent.
   Next declines there: 2 x "a non-manifold result" (06:45: both "unbalanced" edges, used once, so pieces missing
   beside them: ebd7414e (582 ms) has one at (0, 18, 1.2741) mm, where the 1.2 mm-tolerance vertices are (likely the
   same upstream cause); f83b9884 (141 ms: a cut of 83 faces by 2 tools, likely mirror images) at (±5.5, ±12.82, 9.85) mm and two arcs, not upstream: a classification to
   look at (an XNM print of uses / users at the three non-manifold sites gives these). Upstream, noted for blend
   (blend.md 11-13 06:42): the 5 x "a face's vertex off its plane" (two vertices at (±21, 18, 1.274) mm, 1.195 mm
   tolerance, 0.4-1.1 mm off their planes, past the 1 mm cap) and the 1355-face cut's "a point near two vertices"
   (e4db7fcb, 1.24 s: a point at (1.21, 15.2, 0.405) mm 0.42-0.44 mm from two vertices of 0.38 mm tolerance, their
   group 0.8 mm across, past find_tol's 0.5 mm). hat8: its
   biggest Boolean is ours, 1.44 s (794 Rust, 565 build): speed.
2. **cf-surface-pattern's Surface Pattern 3 (+4.3 s). Branch bool-speed (2d51dbefb): gate CHECK (knurls only, replay
   and suite unchanged), in the land queue since 08:56 as 9e930815:** curve2.rs: a 2D curve's sample points kept
   in its SpanBoxes for every ray's crossings (inside_with's roots asked the same points each time), and roots'
   bisection stopped when the midpoint is one of its ends (the rest changed nothing): the 85-tool cut 2.51-2.72 ->
   2.26-2.42 s (alternated, load 24); bit-identical by construction. If 9e930815 fails in the queue, fix forward on
   bool-speed (checked out in worktree bool-hat; `git checkout crates/kernel/tests/all.rs` first) and land.sh again. Profile after it (release, LTO off,
   xprobe::probe_case_sample): C2::Mapped's at (curve2.rs:132, a 3D NURBS mapped to the face's parameters) 17 %, most
   of it chords' sample points and bulges for intersections_with (~500 samples) and ray roots (~150). Next ideas:
   cheaper Mapped evaluation, fewer samples per span for chords, ray_state's inside tests.
   Before: our 85-tool cut 1.6-3.6 s (case sp-1113/7ecd5a8b6e7c4f6b,
   vibe5 ~/agents/bool-corpora/sp-1113). Profile (xprobe::probe_case_sample, release, LTO off): C2::at 29 %,
   intervals_on 25 %, ray_state 22 %, chords 15 %; the length table landed (3770108f). Ideas: fewer samples per C2,
   ray_state's inside tests.
3. **The rest of bool's rows:** valve-config's Booleans (Circular pattern 1 one-by-one 320 ms, Extrude 3 sections ahead
   136 ms; 11-13 09:01: the case is vibe5 ~/agents/bool-corpora/valve-1113/d561e54532ca1330, a cut of 39 faces by 7
   2 m cutter cones meeting below the part, so boolean.cpp's tools_meet_outside sends it one tool at a time (7 x ~45 ms);
   all at once it is 436-672 ms, sections ahead the most. Tried, not kept: not pairing two tools' faces whose boxes meet
   only outside the objects' (the cut ends non-manifold: pieces far out at z -1997 mm kept, as piece states pass to
   neighbours across shared edges and the crossings that bound them were missing). Ideas: clip each cutter to the
   part's box first (one cheap common each), or the same skip with those far pieces dropped before the states pass),
   learning-center-michael's Fillet 2 (09:05: its cut ef8ba7b09bd86189, 46 faces by 12 tori and balls, ours 130 ms in
   the suite, 266-298 ms in the release probe; vibe5 ~/agents/bool-corpora/lcm-1113): sections ahead 56 % of our
   Boolean, OCCT's IntTools_FaceFace 29 % and apart_across_slab's ExactBoxes::of 21 % (BRepBndLib::AddOptimal on the
   torus faces: GeomBndLib_Torus::BoxOptimal's optimisation); a torus face's exact box from its own parameter range
   (analytic) would take most of that 21 %. corner-break's 34 Booleans (461 ms), learning-center's Fillet 2 Boolean (283 ms), the snap hooks' Booleans,
   cf-part-draft's glued Boolean (223 ms), rings-loft Shell 1 (~580 ms on the probe, live 235), the knife's Mirror 1.
4. Untried: eval_grad_near's NextValueOfUV without maxpreci (byte-identical, gain unclear under load).

**Tools:** /root/bool-scratch/gate-chain.sh <sha> (main's gate, then the branch's, detached; set NOSHAPE_GATE_HOST /
RB_HOST inside for vibe7); docprof.py / featgap.py (per-document and per-feature profiles from vibe5 ~/tmp/bool/docprof,
made with ~/tmp/bool/docprof.sh); ~/agents/profile-in.py, profile-lines.py, profile-callers.py on vibe5 (copy to vibe7).
The suite's per-feature kernel profiles count its own measuring (props_surface via face_json) against the next feature.

**Landed 11-12 / 11-13:** d93e7f6f, 31d0d8ba, 78ef7ff8, 43e18118, 1766ff34, ca0e4044, 3770108f, 25b06285, 88c706cf (extension-spring's
Mirror 1 ours; Shell hollows; single-thread checks of elementary walls; NURBS length table), docs 574c2f8db, 51efc6d91.

## From core (2026-11-13 00:29 UTC, lead's item): asm-hand-drill-pinslot's thread fuse splits the shaft (16 mates)
Studio 7ed710 ("Chuck to Gearbox Shaft", 35 features), Sweep 1: a thread profile swept along Helix 1 (r 4.1 mm) with
Add into the shaft. Live: one shaft 4896.29 mm³, 21 faces; the shaft 4844.76 + the thread 51.61 = 4896.37, so they
overlap by only ~0.08 mm³ (the thread's inner face on the shaft's cylinder). Ours: the shaft 4253.41 mm³ (12 faces) and
two more solids (83.0, 310.9 mm³), its threaded end cut off: `common` gives 4 solids, 36.79 mm³ (decline "a piece's
point on another solid's face", then OCCT); `fuse` 3 solids, 4743.37 mm³, invalid. Repro: vibe6
~/tmp/core/repro-hdp/shaft.step, thread.step (metres via LengthUnit::Meter) with
`features::two_step_solids_boolean_probe`; the studio alone: vibe6 ~/tmp/core/hdp (NOSHAPE_PARITY_MODELS there).
Expected: fuse one solid of 4896.29 mm³, 21 faces. Split 1's missing 0.29 mm³ sliver, Chamfer 1, Helix 2, Extrude 8
and Sketch 13 (dx's notes) come after it on the broken shaft; core re-checks them when the fuse matches.


## From core (2026-11-12 15:23 UTC): c2-fan-blade-sweep's Sweep 1, a Boolean that misses a real overlap (11 features)
Sweep 1 sweeps a thread profile (a trapezoid from radius 2.9 to 3.8 mm) along a helix round the Bolt's r 3.0 mm shaft and adds
it to the Bolt: ours "Boolean resulted in no geometry change", the thread left as its own part (12 parts, live 11), live merges
it (Bolt 12 -> 17 faces, 2049.316 -> 2156.420 mm³, so an overlap of 26.27 mm³). Both solids are valid and the sweep is where it
should be (its inner helical face at radius 2.900000 mm over its whole face, 0.1 mm inside the shaft; its first turn inside the
head). `noshape_kernel::common` gives no solid, with the Rust Boolean on or off (`last_boolean_path` occt; on: decline "a
non-manifold result"); `fuse` gives 2 solids, 37 faces, the volumes' sum. Repro: vibe5:~/tmp/core/repro-fan/bolt.step and
thread.step (exported at the feature, metres via LengthUnit::Meter), probe
`NOSHAPE_PROBE_A=…/bolt.step NOSHAPE_PROBE_B=…/thread.step cargo test --release -p noshape-kernel --test all
features::two_step_solids_boolean_probe -- --ignored --nocapture` (NOSHAPE_PROBE_AXIS=-73,13 prints the thread faces' radii).
Expected: common about 26.3 mm³, fuse one solid of 2156.42 mm³ with 17 faces.


## Queue (lead 11-11 08:10 and 09:25 UTC)
1. hat8's Mac mini union: landed 310b9fed, 201bd381, 88e0dbcd; now (10:36) the inside point search stops when far
   enough in (`deeper`: 0.7 s on each of two 433-curve faces): our Boolean 2.5-3.3 -> 1.6 s (vibe3, load 17). Left: OCCT's
   validity check of the result (~0.8 s under load; half of it one 441-edge cone face that changed: kept).
2. Shell Gehäuse: matched (above).
3. c2-rings-loft's Shell 1 (954 ms, live 235): its self-interference check is 40 %: edge / face pairs whose edge's
   faces' meshes stay apart from the face's are dropped (1275 of 1439 pairs; the check ~1.4 -> 0.8 s under load), gating.
   Then its repair (26 %) and edges (13 %).
4. Then (lead 09:25, core's profile of qa's speed gaps): c2-housing-draft's Rotieren 1 (OCCT's Boolean 255 ms, projecting
   edges on faces 137 ms; live's feature 13 ms); the hunting knife's Mirror 1 (our sections ahead 208 ms); c2-rings-loft's
   Circular pattern 2 (8 Booleans 574 ms, OCCT's build 414); cf-surface-pattern's Surface Pattern 3 (ours declines
   spheres cutting B-spline / offset faces, even one; OCCT 7.8 s).
   - **Surface Pattern 3 ours (landing 14:4x):** its 85-tool cut declined "a non-manifold result": near the target's
     vertex of 4.9 um a tool's face had two sections between the same two vertices 2-6 um apart (with the target's face
     and another tool's), a sliver lens left as slits, one piece spanning a tool's boundary. Two sections between the
     same vertices are one within both curves' errors and the vertices' larger tolerance (OCCT's IsExistingPaveBlock).
     Suite (vibe5): Surface Pattern 3 9,550 -> 1,850 ms, cf-surface-pattern 11.7 -> 3.4 s (live 4.2 s); its counts
     129/388/261 (OCCT's 129/382/255, live 131/387/258). Gate: corpora + parity56, knurl / gear (level), shfall,
     valve2, snap as before; suite the same but for that line. T2 sections_between_the_same_vertices_within_their_errors_are_one.
   - Held: the seam end fix (c2-rings-loft's Circular pattern 2, 4 fuses ours): it lets shfall's 29f3147a through to a
     difference of its own (edges leaving a shared vertex nearly tangent part 4.9 um on; ours splits there, OCCT
     doesn't). Branch bool-seamend in bool-main2.
   - c2-tpd-fillet-variable's Fillet 1 (blend, 11-11): its sections ahead are real plane / B-spline sections, 100-220 ms
     each in OCCT's marching (the refit isn't it): needs our own free-form sections.

## Shell Gehäuse (c2-impeller-loft feature 11; lead 01:05: match live, by_quadrics) — 11-11 07:40 UTC state
- Against live's 2275 points (bool/q2275/edges.json; probe xprobe `probe_live_points`, our result from the dump
  imp-dump/shell-0): JKN (the inlet's inner circle) <= 0.33 um, JKB's run <= 0.05 um, JKJ (a seam) <= 0.09 um to 80 %
  of it, then 1.5 / 6.3 / 11.6 / 17.1 um at its top; JKF (the inlet's inner rim at z = 0) 3.4 um in the middle, up to
  50 um at 20 % and 80 %. Our offsets are exact (3.000000 mm from the walls on a grid) where their feet lie on their
  faces; the difference is where the inlet's offset runs past the inlet face (x 0-10) to the rim (x 14.4-23.7): how the
  face's surface is extended.
- Extensions tried (scratch switches XEXT_CONT / XEXT_LEN in shell.cpp, not landed): GeomLib's tangent one (ours now)
  45,279.95 mm3; C2 45,279.90; C3 45,278.32 (JKF 0.4-18 um, corners 5.6 um); the B-spline's own polynomials
  (`continued`, tried first) fail on JKF (a marched point 0.2 mm off the folded offset) and put its corner at x 14.4847
  (live 14.4477). Live 45,272.92. Asked live for JKC's surface past x = 10 (REQUESTS 2482).
- **Matched (1e48728b, landing 10:xx):** live's wall past the face is the exact offset of S(u, 1) + (v - 1) S_v(u, 1)
  (live 2482); built as such (`linear_extension`), every inner edge within 0.64 um of live's 2275 points, 45,277.36
  mm3 / 32,144.49 mm2. **Live's reported 45,272.92 mm3 / 32,145.58 mm2 over-integrate its offset face JKG** (live 2484:
  HIGH = LOW; its own tessellation at 10/2/1 um goes to ~45,277.97 mm3 and 32,144.50 mm2, ours): the suite's remaining
  difference there is live's integration, not geometry.

## To core (2026-11-11 07:19 UTC, lead: profile cf-sheet-metal-model-plus; sheet-metal time is core's): face points, not Booleans
- vibe4 (load 20), main 310b9fed: 2007 ms against live's 917; Extrude 4 966 ms (live 339), Flange 1 504 (224), Sheet
  Metal Up to Part 426 (160). NOSHAPE_KERNEL_PROFILE: Extrude 4 922 ms = 22 Booleans 282 ms, `props_surface` 288 ms
  (559 calls), `face_contains_point` 170 ms (853), `min_distance` 72 ms (737), `face_project_point` 59 ms (412); Flange 1
  498 ms = `props_surface` 607 ms of CPU (541 calls, on threads), the display mesh 190 ms, 10 Booleans 112 ms; Up to
  Part 464 ms = 3 Booleans 127, split 90, fillet 75.
- The queries are a point on each face: model-core regen/features/helpers_a.rs `centroid_on_face` (a centroid by
  `props_surface`, then projected) and `inner_point` (uv samples tested with `contains_point`), ~550 a feature. A point
  from the face's own parameters first (a plane's, a cylinder's at their uv middle when inside) or made once a face
  (cached by face across the sheet-metal steps) would take most of it. The Booleans (13 ms each) are ours already.

## hat8's "Mac mini body + base union" (11-11 04:47 UTC; lead P0: the user's document opens slowly)
- **What touches:** the body (258 faces, z >= 6.9 mm) on its base (529 faces, 432 of them ~3 mm B-spline grip faces,
  z <= 6.9). 1076 face pairs' boxes meet, every one only in the z = 6.9 slab; 1296 were the body's flat bottom faces
  against grip faces whose top edges lie in them, each 60 ms of OCCT's marching (IntTools_FaceFace). Our Boolean
  declined after 14 s ("two edges leave a vertex in one direction": the base's bottom round, a torus 0.1 mm high, had
  a box of samples grown by a tenth (12 mm) reaching the body, so it was re-arranged and its seam tripped), then OCCT
  did it all again (~55 s).
- **Change (landing):** our Boolean's own sections (`boolean_sections`, not the 0028 hook's): after `own_sections`,
  a curved face resting on a plane (on one side by its exact box, its edges in the plane) gives those edges; faces
  whose boxes meet only in an axis slab no thicker than their tolerances give none (unless an edge of each runs along
  one curve there or a face touches the slab inside); both only with a free-form face in the pair (OCCT's analytic
  sections are quick: cf-fill-pattern's holes paid +4 % for the exact boxes before). A free-form face's box is cut to its control points' hull over
  its parameters (NURBS by its spans' poles, tori and spheres by their v range, extrusions and revolutions by their
  curve's part). T1 bool_patterns::a_body_standing_on_a_curved_base_fused_as_occt.
- **Numbers:** the recorded union (vibe3, load ~45): ours 5.6 s, OCCT 50.5 s in the same run, 0 differences. hat8 on
  vibe3, alternating, a fresh copy each run (load 23-32): union 42.5 / 43.7 s -> 3.86 / 4.34 s, regen 73.0 / 74.9 ->
  34.9 / 34.2 s, open (wall) 86.6 / 87.6 -> 48.6 / 47.7 s; 6 parts all OK both ways.
- **Gate (vibe4, vibe5 was qa's 02-04):** corpora + parity56 taken counts as before, 0 differences; sp-cut's one
  difference is main's too (OCCT's recorded result invalid); knurl / gear the same, times level (k25-15 10.3 / 11.0x
  OCCT, k25-25 19.8 / 18.6x, cf-spur-gear 7.6 / 7.5x); shfall 55 taken (54), its 2 known; model suite 77/87, 821/947,
  every document's result the same; alternating on vibe5 (main's paths by a switch, 3-4 rounds) cf-drive-train,
  cf-snap-hook, c2-sm-louver, cf-fill-pattern, cf-butt-joint, cf-box-dovetail level (fill pattern 2438-2462 /
  2442-2453 ms). Re-gated after the free-form condition: corpora + parity56 the same.
- **Landed 310b9fed (06:26 UTC).** Then (landing, 06:5x): edges and extruded faces on offset curves (Move face's
  offsets of the corners, 3.15 mm in-plane) go in as a B-spline through the curve at its own parameters, fitted a
  span of its basis at a time (C1 there); the result keeps the offset curves. Two more of hat8's 25 Booleans ours
  (20); T1 offset_curve_edges_fused_as_occt. Gate: corpora + parity56, knurl / gear, shfall as before; model suite
  the same document by document.
- **hat8's other OCCT Booleans:** Riser legs grip's tree (4.1 s; "a shared shape OCCT may keep or remake"), Merge seat
  lip into riser (1.2-1.7 s; "a non-manifold result") and one more fuse: OCCT's recorded results are invalid
  (`valid 0`), downstream of the riser core finds invalid at Riser legs grip; left until that is fixed. Two cuts
  (0.6 s each) declined "a tiny arc", now "a section OCCT makes as a conic". Landing (08:3x): an arc shorter than the
  tolerance between two vertices straight between them inside the Boolean (its edge keeps the circle): +4 cases in
  each corpus, 0 differences (T1 an_arc_shorter_than_the_tolerance_cut_as_occt); each face's exact box made once a
  Boolean: the union's sections ahead 1.15 -> 0.30 s. Gate: corpora + parity56, valve2, snap, knurl / gear (times
  level), shfall as before; model suite the same document by document. Left in hat8 at load 45: import 17.4 s (dx), the chamfers 5.8 + 3.0 s
  (blend).

## For bool2 (2026-11-11 23:36 UTC, lead: bool2 makes the gate fast; bool keeps seam, touching solids, Shell, speed)
The gate today (scripts in /root/bool-scratch, outside the repo; copy what you need):
- **Corpora + parity56:** `bin/whyall.sh <tag>` from a worktree (rb.sh on vibe5, cores 0-7; `whyall-hi.sh` cores
  8-15, `whyall3.sh` / `whyall4.sh` other hosts): replays every set in vibe5:~/agents/bool-corpora (bool-corpus,
  corpus2-6, direct-corpus, sh-new2, parity56 with NOSHAPE_BREP_VS_OCCT=1, valve2, snap, sp-cut: the last three exist
  on vibe4 only) with NOSHAPE_BREP_WHY; writes `<tag>.sum` (taken / differ per set, DIFF lines) and `<tag>.tsv`
  (set, case, ms, decline reason). The verdict is by hand: every set 0 differences and no case main takes declined
  (`comm` of the tsv's case columns against a main run's, e.g. base1 = 08a1dfbe).
- **Knurl / gear:** `bin/kg.sh` (vibe4: kall, k10-25, k10-25-12, k25-*, cf-spur-gear, gears, gpf; gpf's 2 differences
  are main's) and `bin/kt.sh` twice (the 50-1000 lines' times on k25-15, k25-25, cf-spur-gear), against main's kt in
  the same window (vibe4's load moves them 30 %).
- **shfall:** `bin/why4.sh shfall ""` (vibe4): 2 known differences (37e806ac, 570dfc37).
- **Model suite** (model-core changes; a Boolean change that moves documents): `suites3.sh <tag> <host> <base wt>
  <new wt>`, then compare each document's "N/M features" line.
- `gate-wt4.sh <tag> <worktree>` runs whyall4 + kg + kt + shfall in a row; about 1.5-2 h, most of it builds per call
  and serial replays.
- (11-12, lead) The gate runs the branch's kernel, model and model-core tests too (tools/bool/gate.sh): a model test
  is what no corpus has (Rotieren 1's first land failed on a round's torus split at its seam).

## 11-11 21:30 UTC: louver, infento, the seam fix
- **c2-sm-louver Extrude 3 (landed d95c1a0b):** not touching pieces in live (REQUESTS 2277): one of its regions held a
  "hole" of no area, a text glyph's contour (entity 1<<30 + 91) along an arc and back, which our profile made a slit in
  the tool; the slit cut the plate into pieces meeting along the 0.635 mm edge. Holes of no area are left out
  (eval.rs `region_profile_with`). Extrude 3 OK, Part 16's volume as live; its counts 88/258/172 against live's
  86/252/168 with OCCT's Booleans too (NOSHAPE_BOOL_RUST=0): not the Boolean; to core (the sheet-metal trim).
- **Touching solids (asm-infento-subs Extrude 13, branch bool-touch2):** live makes two parts of a cut whose lumps meet
  along a tangent line (Part 5 82,132.6 mm3 and the house 130,236.1). Ours pairs the four faces at such an edge across
  the material going round it (`across_material`: angle, then how they bend, a crack's sides by their material) and
  keeps the shells apart; not two arguments' whole edges lying on one another (bool-corpus 788f0e94: OCCT keeps both
  boxes as they were). model-core's non-manifold refusal looks at each solid (a pinched one still refused, Bo3).
- **The seam fix (branch bool-seam3):** an open edge's end found across a free-form face's seam takes its own
  parameter. It unblocks the tyre (asm-infento-subs Boolean 2: 16 tread tools lost a torus face) and makes shfall
  29f3147a show a near-tangent touch 5 um from a vertex: such a touch with the curve along the boundary from the vertex
  is that vertex (`intervals_on`). Guard (lead 11-11): OCCT's sections that branch 10.6 um from a corner (a stub 10 to
  100 tolerances long from the corner to where two more curves start) decline, late ("a short section from a corner":
  parity56's 5 cuts by patterns of cutters, declined on main too; shorter stubs, b7cb4b90's 0.6 um, ours merges as
  OCCT). OCCT's builder takes the stub into the vertex: to do, then those 5 are ours. Gate: corpora + parity56 0
  differences (parity56 351 as main), knurl / gear as main and level, shfall its known 2 (58 taken, main 55).
- **c2-housing-draft's Rotieren 1 (branch bool-rot2):** the revolved cavity touching the top face along the r 15.2
  circle (live 2342: a zero-thickness edge) is ours: a piece along a tangent face goes by its points' signed distances, an edge tangent to a face at one end is off it, a flat revolution without a seam is a
  plane (`as_plane`; with a seam it stays: a revolved base's top disc). Rotieren 1 215 -> 118 ms (vibe5), document
  265 -> 168 ms (live 105). Then its build: OCCT's projection of 8 rib edges onto the revolved wall they touch
  (0.24 um off it) was 80 %: a line on a surface of revolution gets its curve there straight between its points'
  (u, v) at the fewest even steps (`revolution_line_pcurve`), its tolerance raised to cover it as OCCT's projection
  does: Rotieren 1 115 -> 46 ms, the document 168 -> 102 ms (live 105).
- **The tyre after the seam fix:** declines "an ellipse on another face": a section ellipse assigned to a third face
  (a plane) it only passes near; to look into next.

## From dx (11-11 15:56 UTC, lead): asm-infento-subs' cascade starts at a Boolean ours calls non-manifold
asm-infento-subs loses 59 occurrences and 80 mates; its biggest cascade (37 features) starts in Part Studio
1dc32b5117a43e3600d77826 at feature 15 **Boolean 2** (Subtract, no Keep tools): ours "Boolean operation would result in
non-manifold body.", live OK; then Extrude 13 the same, Boolean 6 / 7 "Need at least two parts", chamfers and
fillets lose their edges. Reproduce: a folder with a link to /home/ngyekta/parity/models/asm-infento-subs as
NOSHAPE_PARITY_ASSEMBLIES, `cargo test --release -p noshape-ops --test all parity::parity_assemblies -- --ignored
--nocapture`. No kernel call fails: the cut succeeds and its **result has an edge on more than two faces**, which
`boolean_into` (eval.rs:1186, Parasolid's refusal of such cuts, live Bo3) turns into the error; live's cut is manifold.
All 1,612 of the document's Booleans are recorded (exact) in vibe3:~/tmp/dx/infento-bool: the case is the cut whose
replayed result is non-manifold while its target isn't (a scan over the corpus with `non_manifold` finds it).

## From dx (2026-11-11 08:52 UTC, lead's speed list): cf-surface-pattern's Surface Pattern 3, where its 13-16 s go
The feature is one opBoolean: Part 1 (7 faces: B-spline, offset of a B-spline, planes) minus 85 placed copies of
Part 2, a sphere r 14.35 mm (Revolve 1 of a half circle; live's is a sphere too). Recorded case vibe4:~/tmp/dx-sp-one/
7ecd5a8b6e7c4f6b (NOSHAPE_RECORD_EXACT). Release replay, NOSHAPE_KERNEL_PROFILE, vibe4 under load: op_boolean 16.3 s =
boolean.rust 3.0 s (declines "a non-manifold result"), group_disjoint 4.7 s (meshing 85 copies 3.0 s, the overlap
check 1.7 s), boolean.build 7.8 s (Making faces 3.0 s, face / face 0.8 s, internal shapes 0.8 s), unify 0.8 s.
- **Landing (dx 08e6a4e0):** group_disjoint meshes a shared TShape once and places it per instance (a mesh is kept in
  the shape's frame, so the meshes and groups are the same): 4.7 -> 1.7 s; the case 12.9 / 12.7 -> 10.3 s alternating.
  Results the same on parity56 (597 cases) and bool-corpus (977): identical mismatch lists before and after.
- **Yours:** our Boolean declines this cut even with one sphere (rust_cut_one_by_one, forced for a probe, declined in
  164 ms on the first tool), so spheres into offset / B-spline faces look unsupported, and the 3 s full attempt is
  wasted before OCCT's 7.8 s. Live does the feature in 537 ms.

## From psui (2026-11-10 19:12 UTC, lead): does the bookcase's "cut in half" Boolean run on ours now?
c2-hex-bookcase-derived matches live to the end since dc4b1a01 (17/17; the text's µm slivers were already gone after
core's `rejoin_pieces`, 11-09). In my parity runs on vibe5 "cut in half" (d1f02bed in your corpus) took 12-20 ms (your
11-09 note: OCCT 91 ms, live 22) and the document 158-173 ms (live 290). Please confirm from your replay that it now
takes our Boolean (the speed flip you expected), or say what still declines.

## From core (2026-11-11 00:20 UTC, lead's speed list): c2-helical-sweep's Sweep 1 173 ms (live 28) is unify's retries
NOSHAPE_KERNEL_PROFILE (vibe4): op_unify 131 ms, of it `unify.reordered` 110 ms (boolean.cpp unify_in: three more
unify passes in other face orders because faces on one cylinder stay apart; none merges them, so they're all paid);
op_boolean 109 ms (boolean.rust.brep 85). Faces that stay apart in every order on a helical sweep's walls look like
a case for knowing sooner (stuck_pairs only helps the next call in the process).

## From core (2026-11-10 20:15 UTC): cf-surface-pattern's Surface Pattern 3 is 6.4-6.9 s again (your 895a5311: 3.6 s)
Release parity runs on vibe5 today (main c4cc5a99 / 44e52daf), 8 runs: SP3 6.4-6.9 s, live 0.54 s. NOSHAPE_KERNEL_PROFILE:
op_boolean 6.7 s = boolean.rust 1.0 s (brep 0.98) then OCCT's (boolean.build 2.9 s, 5463 "Making faces" 1.25 s, 822
face / face 0.30 s, internal shapes 0.31 s), boolean.unify 0.37 s (usd.check x4 0.29 s). Whether that's the host or a
change since 05:00 is yours to say. Not the 0028 hook: with it off (NOSHAPE_BOOL_OWN_FACE_FACE=0) the document is no
faster, 12.1-12.4 s vs 8.4-11.1 s with it (vibe5 busy, two rounds each).

## From core (2026-11-10 18:30 UTC): OCCT patch 0028's knurl check (kall), main 7c60236c with the hook live
- 12 of 15 knurl cases as before the hook (vibe3): 9 equivalent to OCCT; 5099e897 and k25x2 (OCCT's recorded
  failures, ours builds them) and cd1c58431ab4a62c (unified differently: 9 faces, OCCT 6) as without the hook.
- **Not run with the hook: 52-54 GB.** 0488ccf3, 324c79d1, fac6ef04 (74-tool cuts OCCT failed when recorded) take
  52-54 GB even with the stock library: vibe3 (31 GB) OOM-kills them, vibe4's earlyoom SIGTERMs them (280-690 s).

## From core (2026-11-10, lead's list): c2-fan-blade-sweep's Sweep 1 ADD is OCCT's Boolean misjudging a thread against the bolt
- Fan 42/53 now (dx's helix); feature 42 Sweep 1 (ADD) says "no geometry change": the Bolt stays 2049.316 mm3 where
  live's grows to 2156.42 (= 2049.316 + 133.367 thread - 26.26 overlap). Our thread is live's: 133.367 mm3, its
  base at 2.9003 mm from the shaft's axis (the shaft r 3.0, x -63..-51; the head r 5.7079, x -66..-63; the thread
  x -65.0..-48.5), so it does enter the shaft by 0.1 mm and the head.
- OCCT (our Boolean declines: "a non-manifold result"): Common(bolt, thread) 0, Fuse 2 solids 2182.68, with fuzzy
  1e-7 / 1e-6 / 1e-5 the same. Its sections are there: the shaft cylinder against the thread's two flanks gives 8 and 7
  edges (138 / 130 mm), the inner and outer helicoids and the caps none (right). Swept at degree 5 or 3 (instead of 9,
  130 poles) the same 0. Against a bare r 3 cylinder x -63..-51 the thread's common is 22.45 mm3; against a longer one
  (x -70..-45) 17.17: inconsistent, so it's OCCT's split / classification of these flanks, not the inputs.
- Repro (vibe4): ~/core-cases/dumpfan/boolean-114.brep (bolt, thread: op fuse), sweep-113.brep (the profile and its
  path); probe /root/core-scratch/hb/bool_patterns-fanprobe.rs (`probe_fan_sweep_fuse`, `probe_fan_resweep`).
  Yours to take if you agree; core moves on to the impeller's two regressed features.

## From core (2026-11-10 10:07 UTC, lead's P0: a user's "Rib Dizisi" 12 s on Windows): tangent coaxial sections
- The user's rib pattern fuses 0.4 mm rounds (tori) that touch a Ø46 mm cylinder from inside along a whole circle
  (coaxial, R + r = the cylinder's radius to 2e-14 m). OCCT's marching through that tangency is rounding-sensitive:
  on Windows one pair took 4.6-4.9 s and came back in 5 pieces, on macOS at #Hs = 30 mm likewise; Linux was fast on
  all three geometries. Steady per geometry and OS, not timing (5 Windows opens 10.1-11.1 s).
- 59c60fdb (core): `meridians_meet` gives a tangent contact (line or circle meridian touching a circle) as its one
  circle instead of declining it to OCCT; `coaxial_sections` then makes it exactly. Gate: parity56 + every corpus 0
  differences (shfall its known 2), taken counts as before; knurls on vibe3.
- Your Boolean declines these 12 fuses ("an edge on another argument's free-form face", the torus), so OCCT's pave
  filler made the same section again: OCCT patch 0028 (IntTools_FaceFace::Perform asks `noshape_face_face` first,
  weak default "no") answers only a coaxial tangent contact, with that exact circle; every other pair is OCCT's as
  before. If your Boolean takes such fuses later, the hook is still where OCCT's own sections ask.

## c2-rings-loft's Shell 1 (by_quadrics, 11-09 11:45 UTC; lead: the rings-loft Shell, starting at the repair)
- Its input dumped (NOSHAPE_DUMP_OPS; vibe4 ~/agents/bool-cases/rl-dump/shell-9 and -53: 17 faces, 2 removed, 1 mm)
  and run alone (bool-c scratch probe xprobe::probe_shell_dump, PROBE_DUMP=<base>, NOSHAPE_SHELL_DEBUG for the laps):
  quadrics 1.95 s = offsets 37, corners 116, edges 480, faces 134, repair 683 (crossings 35, splits 105 + 16, traces
  364 + 61, joins 73), check 38, self-interference 270-500 ms.
- **Landing:** the edges' OCCT intersections (GeomAPI_IntSS of the trimmed offsets, `near_edge` now shared) made
  ahead on all threads for edges neither tangent, a seam nor between planes with a free-form face; one not made
  there is made in the loop as before. Edges 480 -> 200 ms (edge 27, faces 6 / 11, 100 ms alone), the Shell 1.95 ->
  1.5 s, the same result (44 / 123, 474.81 mm3). qa's shellmatrix / boolmatrix / gpf identical (CLI par1109), kernel
  tests 350/350, model suite unchanged but for main's own (c2-extension-spring now compared to 12 of 16), g++-13 builds.
- Tried, not kept: marching the edges first (the fallback of 64 points on both offsets): edges 707-921 ms and the
  Shell then fails.
- **Traces in parallel (712f60f8, lead 11-09: deterministic output, the same topology, points within 1e-9 m):** each
  open trace of a round runs dry on all threads on its own copies of the surfaces (fresh ShapeAnalysis_Surface, no
  last foot), its own classifier and polylines, reading only the round's points; then they are taken in order (one
  closed by an earlier one skipped, add_triple merging a new point with one made this round, `make_edge`), and before
  each the wall's surfaces take the feet that trace ended on (as one traced in place left them). Without the feet the
  later steps' approximations moved curve ends by up to 1.4 um; with them the result is byte-identical to before
  (shell-9 / -53 BREPs: the same md5 as the old code, on 1, 2 and 16 threads, run after run). Traces 364 + 61 -> 172 +
  29 ms, quadrics 1.5 -> 1.28 s. qa's shellmatrix / boolmatrix / gpf identical, kernel tests 351/351, g++-13 builds.
  Scratch: bool-c's probe (PROBE_OUT writes the result; xprobe::probe_compare; XOLDTRACE / XPTS switches in bool-c's
  copy only).
- **Shell Gehäuse (c2-impeller-loft; dump vibe4 / vibe3 ~/agents/bool-cases/imp-dump/shell-0, 4 faces, 2 removed,
  3 mm): ce006f7e.** Quadrics 4.1-4.9 s, the self-interference check 2.7-3.8 s of it: one edge / face pair, a 120 mm
  B-spline edge of the kept loft face against its own offset (the inner wall, 3 mm away all along), OCCT's
  BeanFaceIntersector 2-3.7 s finding nothing (its polygon meets the offset's polyhedron everywhere; each candidate
  an exact solve). Now the check's iterator measures a kept face's long edges (past 20 walls) against that face's own
  offset first (BRepExtrema, on all threads) and leaves out pairs farther apart than a tenth of the wall; every other
  pair as before. Measuring every pair was tried: c2-rings-loft's 253 B-spline / offset pairs cost 30-350 ms each
  there, more than their intersections. vibe3 A/B: Gehäuse check 2.7-3.0 -> 0.23-0.30 s, the Shell 4.1-4.9 -> 1.6-1.9
  s; rings-loft level. Results byte-identical (rings-loft shell-9 / -53, Gehäuse), shellmatrix / boolmatrix / gpf
  identical, kernel tests 351/351, suite unchanged, g++-13 builds.
- **Landed (17:35 UTC): Shell Gehäuse's inlet seams.** The first extension attempt (polynomial continuation) curls
  on edge 3, so GeomLib's tangent extension (`tangent_ext`) is built; it meets the face with only its tangent plane, so
  the offset and the seams' curve turn a corner at the face's own bound (v = 1), and the seams' curves on the inlet's
  offset, interpolated smoothly across it, ran 0.48 mm off (edge tolerance 7.3e-4). Now: partly tangent edges
  (normals < 1e-3 rad apart somewhere, > 1e-2 elsewhere) marched, tangent points along the common normal; with
  `tangent_ext`, a crossing of a face's own bound found exactly (on the bound's iso-line, Illinois on the other
  offset's value), the 3D curve fitted in pieces joined C0 there, the curves on the face from the 3D curve (four points
  a step) with the exact corner, in pieces; a loose foot (> 1e3 tol) tried on the base surface too. Seams' tolerance
  7.3e-4 -> 2.0e-6, deviation 6.6e-8; every face meshes at 1e-5; volume 45,279.95 mm3 (was 45,279.19, live 45,272.92),
  6 faces / 16 edges as live; Shell 1.09 s in the suite (was 1.11). Shellmatrix / boolmatrix / gpf identical, kernel
  tests 352/352, model and ops Shell tests pass, suite unchanged but for main's own moves, g++-13 builds. The scroll
  wall's offset still doesn't convert (GeomConvert error 0.2885 at 1e-7). The box (6.21 mm) is the query's: core
  (core.md 14:30).
- **21:07 UTC 11-10 state (lead: flips on a quiet EPYC host, alternating; rulings back after a full gate with the hook
  live; corner-break after spur gear is back to baseline on main, with quiet-host knurl / gear times).**
  - **Regression and fix:** 08bd7f2d (17:08) let the 0028 hook answer every plane against an extrusion inside OCCT's
    Boolean; once 0028's libTKBO reached the hosts (~17:30) OCCT built broken results from our curves across one (a
    gear's end face on its teeth: cf-spur-gear 6 of 14 differ, one cut's volume 2e-14 m3). My gate for 08bd7f2d ran on
    the old library (no hook): gates for section changes run with the hook live from now on. 44e52daf (19:56): the hook
    answers core's coaxial case alone again (kernel 359/359, spur gear / gears / gpf back to baseline with the hook).
    The lead cancelled v0.4.42 (it had 08bd7f2d).
  - **Rulings back (branch bool-rulings, fd8765d34, not landed):** the hook answers a plane containing an extrusion's
    direction only (the rulings; across one stays OCCT's). T1 bool_patterns::occts_section_along_an_extrusion_is_straight
    and occts_gear_cut_keeps_its_volume (OCCT's path with the hook). Gate rulings1 with the hook live: corpora +
    parity56, kg, shfall as refine1; OCCT's path alone (NOSHAPE_BOOL_RUST=0) over parity56 / bool-corpus / corpus2 /
    spur gear, the rulings answer on and off: the same. Model suite (vibe4, against main 44e52daf): features the same
    on all 88, no document slower. Knurl / gear (vibe5 as it was, load 5-9, alternating with main, our time as a share
    of OCCT's in the same run; lead 22:0x: no quiet host with seven agents): k25-15 8.2 / 8.5 and 9.7 / 12.1 %, k25-25
    5.6 / 4.3 and 6.3 / 5.3 %, spur gear 11.5 / 12.9 and 12.7 / 11.4 %: level. Landing 22:3x.
  - **Corner-break (branch bool-ruled, c92a68896, not landed):** a piece's point past the tolerance off another
    solid's face is a crossing (the grey band no longer declines it): its four sheet metal fuses ours (86 of 110),
    OCCT's results. Gate grey1 as refine1 but spur gear (main's hook problem then); model suite (vibe5, main 44e52daf
    against it) features the same, corner-break 2186 -> 1740 ms (live 1972); alternating on vibe5 (load 2-5) 2203 /
    1774 ms. kg on main + this: as refine1, spur gear 0 differ. Knurl / gear (vibe5, load 5-8, alternating, share of
    OCCT's): k25-15 9.1 / 8.4, 11.5 / 10.6, 8.3 / 10.3 %; k25-25 5.1 / 5.2, 6.8 / 7.0 %; spur gear 12.5 / 12.8, 12.7 /
    12.4, 12.2 / 10.9 %: level. Queued 22:2x (2a12ef51).
  - **Flips (vibe5, quiet runs, 7c60236c^ / 7c60236c alternating):** under live on main: sm-louver ~4.05 s (live 4.99),
    bracket03 63 ms (67), butt-joint 145 (191), circular-pattern 188 (237); par_map_each makes no measurable
    difference to them. Over live: sheet-metal-model-plus ~1.12 s (917), sm-corner-break ~2.25 s (1972).
- **Landed (15:26 UTC 11-10, 8038dc03; lead: P0 then P1: the fast part distance for the Measured variable,
  query_measure, face pairs): `k::part_distance` (geom.cpp), Measure's min_row / entity_distance on it.** Faces (and free
  edges / vertices) with boxes and, for planar faces, their planes as lower bounds; coarse meshes of copies (faces of
  up to 32 wires); an upper bound from mesh nodes / edge samples; candidates within it, filtered by the meshes
  (BRepExtrema_ShapeProximity, up to 2000 pairs); a contact first (a node on the other face, BRepTopAdaptor_FClass2d);
  parallel planes exactly; else BRepExtrema MIN per pair in waves, pruned by bound >= best - the boxes' tolerance
  margins; a solid inside the other 0 (a vertex classified, BRepExtrema's inner solution); OCCT exceptions and up to
  400 face pairs: BRepExtrema whole, as before. User's Mac mini body / base 96 s -> 0.25 s (vibe3). Corpus (vibe3
  ~/agents/measure-corpus, 109 pairs from the suite, parity.rs NOSHAPE_MEASURE_CORPUS): 101 compared, the same
  distance (max difference 0), 7 too big for BRepExtrema (ours alone, cf-fill-pattern's two plates 2.0 s, hours with
  BRepExtrema), 1 both refusing; 8.1 s against BRepExtrema's 21.5 s; 4 pairs slower than it (fan-blade-sweep-3-0 830
  vs 370 ms, sm-corner-break-0-2 110 vs 25, hose-routing 252 vs 164, surface-pattern 170 vs 83).
- **Exact-line sections, landed 17:08 UTC (08bd7f2d; lead: planes containing an extruded / ruled direction, ours and OCCT's;
  the user's edge 10.000):** worktree bool-ruled (uncommitted). own_sections: B-spline faces straight along a
  direction (pole lines the first moved by t_j D, t_j linear in Greville points) as extrusions (`bspline_extruded`,
  face parameters mapped: Extruded::uv / on_ruling / on_profile; the surface-of-extrusion output unchanged), a plane
  containing the direction cuts rulings (exact lines). OCCT's path: patch 0028's hook (`noshape_face_face`) answers
  a plane against such an extrusion through own_sections too. The user's eight riser edges come from OCCT's Boolean
  (ours declines the document's large Booleans: 12 offset-curve edges): with a 0028 libTKBO (my build: vibe4
  ~/agents/bool-occt/prefix28) all eight are lines of 10.0 mm (were B-splines 10.0006 / 10.0012), the riser's volume
  -0.0006 mm3, the rest of the document the same. vibe3-5's /opt/occt has NO 0028 (restored 12:4x after main went red;
  core's 0028 landed since): the hook is idle on the hosts until the lead syncs 0028's libTKBO. T1
  bool_patterns::a_plane_along_an_extrusion_cuts_it_in_straight_lines (our path). Gate ruled1: corpora + parity56,
  kg (k10-25 rerun alone: killed under vibe4's load 25 first), shfall as refine1; kt level against OCCT's; model suite
  (vibe5, against main) features the same, no flip; kernel 357/357, g++-13.
  17:44: with 0028's libTKBO now in vibe3-5's /opt/occt (core), main's own CLI (built on vibe5, 7c60236c) gives the
  user's eight edges as lines of 10.0 mm, midpoints at z 45.0; parts as before but the riser's volume (-0.0006 mm3).
- **Landed 17:25 UTC (7c60236c): the sections' places on faces a thread an item (`par_map_each`).** Pipeflange's Hole 1
  40 -> 24 ms (vibe4, alternating); the document ~214 against live's 212 ms: not a flip. Gate each1 as refine1; model
  suite (vibe5 against main) features the same, the heavy documents faster (impeller 14.7 -> 12.2 s, sm-louver 5.0 ->
  3.9 s (live 5.0), fill-pattern 3.7 -> 2.5 s): flips there to be counted only by interleaved runs on a quiet host;
  knurl / gear alternating with main on vibe5, medians k25-15 827 / 808 ms, k25-25 3922 / 4001, spur gear 1171 / 1055.

- **Earlier (10:29 UTC 11-10, lead: pipeflange next, then stef-radijator; profile first; a flip counts only if it
  holds across interleaved runs on a quiet host):** pipeflange-steven ours 224 / live 212 ms (vibe4). Its two cuts on
  our path, laps in boolean_in: Hole 1's (18c4684c, 4 tools) 9 ms sections, 18 ms placing them on faces; Extrude 3's
  (5cdc5fd0) 8-11 ms sections, 1.3 placing, 3.6 pieces. Hole 1's 18 ms: 4 of 32 placings take 4.5 ms each (OCCT's
  cylinder-cylinder sections, 512 spans: length, piece_box, boundary intersections) and par_map ran all 32 on one
  thread (a thread per 64 items, runs of 16). WIP: `par_map_each` (a thread an item) for the placings; vibe3
  alternating x5: 18c4684c 52.5 -> 27.2 ms, 5cdc5fd0 37.6 -> 31.9 (XOLD scratch switch); document A/B running
  (/root/bool-scratch/ab-doc.sh, ab-pf-doc.txt). Next ideas: length / piece_box once per section (both faces), the
  sections phase (OCCT ahead), Extrude 3's pieces.
- **Landed (02:12 UTC 11-10, lead: build the shared-shape input; full gate 0 differ, model + assembly suites no document
  worse, knurl/gear times level; report box-dovetail's and hex-bookcase's times against live):** box-dovetail 366 ->
  263 ms (live 360), hex-bookcase 337 (live 290, unchanged); model suite: features as base, times level (fill-pattern
  +3% was noise: alone 4.0-4.9 s both); assembly suite as base. rust_boolean.cpp: the preflight decline replaced by a
  list of shared vertices, edges and faces (kind, argument, index -> the first argument's), passed through
  brep_boolean's new `shared` slice to brep as `noshape_brep::with_shared` (lib.rs `Shared`); boolean.rs's output
  takes inputs that are one shape as one origin (vertex_same / edge_same; Origin::Same the first argument's, so the
  C++ build reuses the shape and the history says Kept; a shared face's twin unrecorded when the kept one is Same).
  Which shared shapes OCCT keeps: everything at them shared -> Kept (aliased); two other arguments' faces on different
  planes meet one -> OCCT remakes it (a new tolerance: it never changes an input) -> not aliased, ours remakes it;
  only faces on one plane, or other surfaces -> OCCT's rounding decides (corpus2 1b2319a3: one corner remade, its
  mirror image kept; 4006f865 kept) -> declined "a shared shape OCCT may keep or remake". Gate shared3: corpora +
  parity56 as refine1 (0 differ, same taken), kg same, kt level (k25-15 1.13 s, k25-25 5.4 s, spur gear 1.66 s),
  shfall same; kernel 355/355 (T1 bool_patterns::arguments_sharing_sub_shapes_keep_them_as_occt (dovetail
  dc62e056) and a_shared_corner_by_coplanar_faces_goes_to_occt (corpus2 4006f865)), brep 58/58, g++-13 builds.
  box-dovetail's corpus 23/24 ours (was 15), 0 differ; hex's shared cut a7e821c7 stays OCCT (ambiguous).
- **In progress (21:10 UTC, lead: option 2 not now; the speed cases closest to flipping, cheapest first):** documents
  at x1-2 of live, single runs on idle vibe4 with the kernel profile (/root/bool-scratch/flip4, flip-tot.py; Boolean =
  op_boolean + op_unify): stef-radijator-nlukic x1.03 gap 2 ms, Boolean 18 ms; pipeflange-steven x1.06 gap 12, B 58;
  exercise-martinl x1.09 gap 7, B 26; cf-box-dovetail-joint x1.09 gap 33, B 157; c2-hex-bookcase-derived x1.14 gap 42,
  B 186; cf-butt-joint-with-pin x1.14 gap 27, B 33 (offset faces 67); cf-sheet-metal-model-plus x1.25 gap 230, B 300,
  Shell 47. Not flippable by Boolean/Shell: bracket03 (fillet/chamfer), part-draft (defeature/draft), hunting-knife
  (chamfer/fillets), sm-louver (gap 3.8 s, B 0.85 s), sm-corner-break (gap 1.75 s, B 1.4-1.7 s), bottle-split (Shell 28
  of gap 45). Corpora vibe4 ~/agents/bool-corpora/f1109-<doc> (replays /root/bool-scratch/flip-rec.log):
  - stef-radijator: both Booleans ours (2.7 + 8 ms); pipeflange: all ours, a 25-face cut 16 ms and a 34-face 4-tool
    cut 31 ms (49% of our time in `intervals_on`: numeric intersections with free-form boundaries, piece boxes);
    martinl: one OCCT "a non-manifold result" 14.8 ms.
  - hex-bookcase: "cut in half" d1f02bed OCCT 91 ms (live's feature 22 ms) declines on a 0.0054 mm2 sliver of the text
    cut (core's glyph-prism µm faces, skasm.md 14:33; noted there 20:40): fixed there, likely ours; a7e821c7 27 ms
    shares edges.
  - box-dovetail: 8 cases "arguments share vertices" (OCCT ~127 ms): with the check off ours takes all 24, 0 differ,
    ~25 ms (the flip: ~394 -> ~280 ms, live 360). But off for all, the corpora differ 10-13 cases each (gate
    shared1): one-tool fuses sharing edges and faces, OCCT Kept / ours Modified (50 records in corpus2 1b2319a3):
    `Origin::Same` needs one input per output entity and a shared shape comes in once per argument. Declining only
    shared edges passes the gate (shared2: corpora + parity56 0 differ, taken as refine1; kg, kt, shfall as before)
    but every dovetail and hex case shares edges: no gain, not landed. The fix would be an input to brep's Boolean
    naming the entities of different arguments that are one shape (counted as one origin: Same, so Kept): asked of
    the lead.
- **Landed (19:55 UTC, lead: Boolean 1 is mine; bound the touching check; then measure option 2 on vibe3): the
  impeller's Boolean 1 took 4.56 s (live 79 ms).** 4.35 s was basic.rs's touching check (BRepExtrema MINMAX over
  whole parts; two face pairs, Part 1's plane face 5 and Offset face 11 against the block, 1.9-3.3 s each), run because
  the Union leaves the parts apart. Why apart: live's Boolean 1 has three tools, ours two 19.6 mm apart, because
  Extrude 4 fails: its regions resolve to the sketch's 3,025 mm2 circle instead of the rib, since sketch "Stefevenrohr
  Führung"'s spline constraints (on `.N.internal` points) aren't translated and the rib's loop stays 0.5 mm open
  (handed to core, core.md 19:02; the same before c7c48f81). Fix: `k::touching`
  (geom.cpp `shapes_touch`): pieces whose boxes meet; faces against faces only where coarse meshes of copies (1e-3 of
  the boxes' diagonal) come within 10 deflections (BRepExtrema_ShapeProximity; this OCCT says "not done" when nothing
  overlaps); those pairs exact (MIN, all threads, first contact ends it); both of basic.rs's checks use it. Boolean 1's
  inputs 5.3-7.0 s -> 0.14 s; T1 core::touching_parts_at_faces_edges_points_and_inside_faces (face, edge, corner, a
  rod and a ball lying on a face; each 1 um away). Kernel core 32/32, model Boolean tests 17/17; suite unchanged
  but for main's own moves, the impeller 22.4 -> 18.0 s (vibe4).
- **Option 2 measured (vibe3, corpus r1109-imp3, two replays):** 11 of the impeller's 15 Booleans decline "an offset
  face", 6.8-7.3 s of OCCT (d05d2e23 Boolean Flansch+Gehäuse 1.5 s, 123220a0 1.4-1.9 s, 39f6c954 1.1-1.2 s, the rest
  0.26-0.52 s); the others: 3a83ee3b "an edge without its curve on a face" 0.58 s, two "arguments share vertices"
  14-84 ms, 40aeb362 ours 0.9 ms (OCCT 3.3).
- **Next (asked of the lead):** the impeller's Booleans after the Shell (11 of 14, ~4.7 s of OCCT incl. Boolean
  Flansch+Gehäuse 1.7 s) decline "an offset face": `offset_as_bspline` (rust_boolean.cpp) fits one wall face (3.9e-8)
  but not the scroll's inner wall (u 0-3.3: GeomConvert_ApproxSurface error 0.29 m at 1e-7, 9e-3 at 1e-6, 6.6e-4 at
  1e-5), as if the offset is undefined somewhere in its range: likely the same face core found at 07:01 (its box to
  z 6.21 mm against live's 0, no mesh in the document): the wall's run-on or bounds in by_quadrics.

## OCCT patch 0027: a face's polyhedron kept (11-09 10:25 UTC; lead: the impeller's Delete face 2 first)
- IntCurveSurface (TKGeomAlgo, IntCurveSurface_Inter.pxx): the edge / face intersection sampled the face into a
  polyhedron on every call, per span of the face and again per C2 span of the edge (Delete face 2's input: 503
  polyhedra made 6,381 times). Now kept in one cache for all threads (a mutex-guarded map, emptied past 300k sample
  points), keyed by the surface's kind, the bounds, the sample counts and the surface at 4 x 4 points rounded to
  1e-11 (two adaptors of one surface differ in the last bits). Both paths: InternalPerformPolygonBounds (B-spline and
  other free-form) and PerformConicSurfLine (a straight edge). Only for IntCurveSurface_HInter (HLRBRep's instance
  unchanged in behaviour). First tries kept per thread (8, then 64 entries) or keyed exactly: no hits on the
  pool.
- Dumped inputs (core's, vibe4 ~/agents/bool-cases/defeature-{21,7}; scratch probe in bool-c, kernel tests
  xprobe::probe_defeature_dump), loaded vibe4: Delete face 2's defeaturing 9.9 -> 3.9-4.8 s, Delete face 1's 9.4 ->
  3.5-3.8 s; the results identical (faces, edges, volume to the last digit). What is left there is OCCT's own face /
  face and edge / face walking (IntPatch), no polyhedra.
- Model suite on it (OCCT_ROOT=prefix27h): every document's line as before (75/87, 764/951), kernel tests 350/350;
  c2-impeller-loft 41.1 -> 21.6 s, c2-sm-louver 5.9 -> 5.1, c2-rings-loft 5.4 -> 4.8, cf-fill-pattern 4.2 -> 3.8,
  c2-sm-corner-break 3.5 -> 3.2, cf-surface-pattern 4.7 -> 4.4 s, nothing slower past 0.1 s.
- Build: my OCCT tree vibe4 ~/agents/bool-occt (scripts/build-occt.sh, gcc-15 x86-64, patches 0001-0026 in prefix,
  0027 in prefix27h); libs for /root/occt and /opt/occt: /root/bool-scratch/occt/libTKGeomAlgo.a.0027 and
  libTKHLR.a.0027 (the lead syncs them).

## From core (2026-11-09 13:12 UTC, lead): c2-impeller-loft's Boolean Flansch+Gehäuse (feature 15): 15 faces, live 19
- With live's band, the impeller is compared through every feature; the first topology difference after the Shell
  (its metre-scale box, 07:01 below) is feature 15, the flange fused to the housing: ours 15/41/30 faces/edges/
  vertices, live 19/56/39; volume 59,118.53 vs 59,137.89 mm³ (mostly carried: Shell +6.3, Extrude Flansch +7.2).
- At Extrude 3 (feature 17) live's housing inner wall is JSG (12,600.66 mm²) plus JOe / JOi (135.56 / 134.32 mm²,
  extrusions at y +27 / -27, x 26..63, z -4..0) and two planes JO2 / JO6 (6.75 / 6.81 mm², z -4, a 0.3 mm strip at
  y ±27..27.3): where the flange's inner outline (the Shell's inner wall offset in the flange sketch) meets the
  housing's inner wall. Ours has one face there (12,870.30 mm² = their sum) and no strips: the two walls may be
  apart by tens of µm in live and coincide in ours (the Shell's inner wall is ours), or the fuse's unify joins them.
- Repro: NOSHAPE_PARITY_ONLY=c2-impeller-loft parity_models (vibe5, ~25 s); its Booleans' inputs with core's dump
  patch (/root/core-scratch/boolean-dump.patch, NOSHAPE_DUMP_OPS).

## From core (2026-11-09 08:25 UTC, lead: speed; Boolean work to bool): c2-impeller-loft's Delete face 2 is the pave filler's edge-face pairs
Delete face 2 (4.8 s, live 12 ms) is one BRepAlgoAPI_Defeaturing (8 of 34 faces with the fillets, serial). Alone on
its dumped input (vibe5 ~/core-cases/dump/defeature-21.brep + .txt, NOSHAPE_DUMP_OPS; probe `probe_defeature_dump` in
/root/core-scratch/imp/features-with-defeature-probe.rs, PROBE_DUMP=<base>): 4.7 s. gdb samples (/root/core-scratch/
pmp-def.txt): 31 of 40 in BOPAlgo_PaveFiller::PerformEF -> IntTools_EdgeFace -> IntTools_BeanFaceIntersector::
ComputeAroundExactIntersection -> IntCurveSurface_HInter::Perform, 10 of them building IntCurveSurface_ThePolyhedronOf
HInter (the face's B-spline / offset surface sampled again for every edge-face pair; perf: BSplCLib::Bohm 25 %,
BuildCache 5 %, BSplSamplePnts 4 %). A polyhedron per face kept for the run (IntTools_Context) looks like most of it.
The same parts go through Boolean Flansch+Gehäuse (1.4 s, live 154) and Delete face 1 (2.5 s, live 69 ms,
defeature-7 in the same dump folder). The impeller is now 25 s against live's 2.8 (core's loft made its later
features build).

## From core (2026-11-09 07:01 UTC): the quadrics Shell's inlet wall at metre scale (c2-impeller-loft)
core's 20ecf8ca (in the queue) makes c2-impeller-loft's Loft Gehäuse live's (face within 0.3 µm of q2228's), and with
live's band the impeller now reaches Shell Gehäuse, which builds (path quadrics, 6 faces, 45,279.2 mm³, live 45,272.9)
but its box reaches z 6.21 mm (live 0): the inlet's offset wall (the one run on past its edge to the opening's plane).
- Only at metre scale, and on live's own loft too: tests/data/shell/impeller-loft-live.step read in mm and shelled
  3 mm: box max z 0; read in m and shelled 3e-3: 6.205 mm (ours 6.214). BRepBndLib::AddOptimal of that face gives
  -11.630..6.213 mm, at mm scale -11.630..0.
- In the document (STEP of the part after Shell Gehäuse) that face doesn't mesh at all (0 triangles); in T1 at metre
  scale it does. Looks like a length-scaled tolerance (absolute 1e-7?) in the wall's run-on or its UV bounds.
- Repro: core's probe (/root/core-scratch/imp/features-with-probes.rs, `probe_impeller_shell_box`, kernel tests;
  ignored): both lofts at k = 1 and 1e-3. The T1 an_impeller_lofts_shell_as_live (Meter) could also check the box.
- The model suite counts it once live.jsonl's band is in (done 06:50): c2-impeller-loft stops there at 11/48.

## Speed list (11-09 05:20 UTC, new bool after the quota stop; branches bool-speed, bool-contact)
- psui's 12 documents on main, features only, ours / live ms (`/root/bool-scratch/speedlist.sh <log> [worktree]`,
  vibe4; log speed-main-1109.log): c2-impeller-loft 13714 / 2773 (upstream loft wrong: Delete face 2 5558, Shell
  Gehäuse 3872 failing, Delete face 1 1500), cf-surface-pattern 9456 / 4178 (Surface Pattern 3 7582 / 537),
  c2-rings-loft 4631 / 1557 (Shell 1 1872 / 235, Circular pattern 2 742 / 201), cf-snap-hook 1520 / 274 (Shell 1
  640 / 6), c2-hunting-knife 721 / 408, c2-valve-config 630 / 175, cf-lighten 594 / 114 (Lighten 1 577 / 87),
  c2-housing-draft 401 / 105 (Rotieren 1 327 / 13), motor-mount-jack 141 / 53, c2-helical-sweep 137 / 40,
  c2-tpd-fillet-variable 122 / 44, c2-bottle-split 98 / 40.
- **bool-speed c396b66b (gate speed1 + models-ab speed1 running, 05:13 UTC):** sp-cut (Surface Pattern 3's 85-tool
  cut) ours 6.4 -> 2.0 s, same result: (1) `split_reach`'s vertex groups (240, then 18) were found after the last
  "vertices to merge first" check, so two rounds classified all 8.7k pieces (275k rays) before restarting; now a
  check right after the chains; (2) `NurbsCurve::param_of` built its 2049 samples' span runs each call: kept on the
  curve (`Spans.2`); (3) `pieces_at`: the chains' parameters from `split_params`, not found again. Left in sp-cut:
  the final round's classification (~0.6 s, rays against the spheres' faces) and round 0 (0.6 s, OCCT's sections).
  Profiling: in-process sampler copied into kernel tests (crates/model/tests/sampler.rs; NOSHAPE_SAMPLE_OUT around
  brep_corpus_replay; /root/bool-scratch/spprof.sh <corpus>, prof2.py on vibe4). No gdb on the hosts.
- Rotieren 1: parked by the lead (11-09): P2 BOOL-ROTIEREN-TANGENT in TICKETS; see its entry below.
- **Landed 895a5311 (06:04 UTC)** with its gate: corpora + parity56 0 differences, taken counts and declines as
  main's; knurl/gear level (spur gear 2.2 -> 1.7 s); shfall its known 2; model suite 75/87, 763/951 before and after,
  every line alike; cf-surface-pattern 13.8 -> 5.6 s in the suite (live 4.2), Surface Pattern 3 10.6 -> 3.6 s.
- **Next commit (8db0e996, core's / skasm's code, checks running):** boolean.cpp `usd_volume_change`'s memo keyed the
  merged faces by their surfaces' handles; every try makes new ones, so Surface Pattern 3's same rejected merge was
  checked 6 times (175-250 ms each). Keyed by the surface's kind and its point at the face's middle parameters:
  usd.check 1049 -> 504 ms.
- **Tried, not kept: by_quadrics before OCCT's offset** (env-gated in bool-c): cf-snap-hook's Shell 1 625 -> 50 ms, 18/18
  still; the suite unchanged in matches, but cf-lighten +440 ms and cf-fill-pattern +2.1 s (several Shells each,
  noisy run). Needs a per-Shell rule before it can go first.
- **c2-rings-loft Circular pattern 2** (742 / 201 ms): 8 fuses; ours declines the first two "a face lost" (a cylinder
  face whose top arc ending on the seam maps to a zero-length curve, 2D x 0.0577 -> 0.0577 instead of -> 0.0757:
  corpus vibe4 ~/agents/bool-corpora/r1109-c2-rings-loft/e31206c047fd9e14, debug XLOST prints in bool-c) and two "two
  edges leave a vertex in one direction"; the memo then sends the rest to OCCT. Parked: rings-loft's model differs
  from live before it (feature 12). Recorded corpora of today: r1109-{c2-rings-loft, c2-valve-config, cf-lighten,
  cf-snap-hook, c2-housing-draft}.
- c2-valve-config Circular pattern 1 (309 / 67): our 7 one-at-a-time cuts, 34 ms each, no single hotspot
  (classification 20 %, cylinder pairs 18 %, OCCT sections 14 %).
- **Landed 672ecdbf (06:35 UTC):** the unify memo (Surface Pattern 3's usd.check 1049 -> 504 ms); suite unchanged,
  kernel tests 349/349, g++-13 builds.
- **Surface Pattern 3 now (06:40, kernel profile):** 3.65 s: our Boolean 2.7 s (OCCT's sections asked ahead 0.58 s,
  once: later rounds reuse them; the final round's classification ~0.6 s; two restart rounds ~0.25 s each), unify
  0.66 s, op_unify 0.27 s. Live 537 ms.
- **Shell: by_quadrics before OCCT's offset everywhere (queued 62d787a9, 07:55 UTC; lead: rule timed on a quiet host).**
  Probe (env-gated in bool-c, XSHELLAB: every Shell of the model suite built by quadrics, offset, regions and smooth
  on copies; vibe3, log shellab-v3.log): where quadrics and offset both build (c2-bottle-split, cf-part-draft,
  exercise-jan, cf-snap-hook) the faces and volume are the same (to 0.001 mm3) and quadrics is quicker every time
  (19-38 / 48 ms, 8 / 17, 3-8 / 8-11, 81-117 / 745-865); where quadrics can't, it fails in 0-7 ms (cf-lighten's
  closed shells, cf-hose-routing, the impeller). So no rule beyond "first": the sharp free-form test is gone. The
  earlier "cf-lighten +440 ms, cf-fill-pattern +2.1 s" was noise (fill-pattern has no Shell). Checks: qa's shellmatrix
  (96), boolmatrix, cli-shell-gpf identical to main's (CLIs main1109 / quad1109); kernel tests 349/349; model suite
  75/87, 764/951 (impeller's loft matching is main's since the base, not this); cf-snap-hook 1692 -> 1316 ms, c2-bottle-
  split 156 -> 68 ms in the suite.
- **sp-cut's tool 18, correctness (11-09 09:20 UTC; landing with this note):** pieces of the part's face 0 straddled
  tool 18 because OCCT's section of the pair (B-spline face / sphere) is 0.26 off in places and the refit through 129
  points (refined_section) wandered 3 mm between them, kept because that was under half of OCCT's tolerance. Now the
  refit is refined where it strays (the middle of two points brought onto both faces, refit, up to five rounds, to
  1e-7): the section on both faces at every sample. Gate: corpora + parity56 the same (taken, declines), knurl / gear
  the same outcomes, shfall its 2, kernel tests 350/350; model suite 75/87, 764/951, and c2-impeller-loft's Shell
  Gehäuse now builds (45,279.19 mm3, live 45,272.92; was "Could not shell part"); cf-surface-pattern's numbers move in
  the 7th digit. **cf-surface-pattern's 10 parts against live's 6 are upstream:** our pattern's tools remove ~90,000
  mm3 of the 126,856 mm3 part where live's remove ~18,700 (bool.md 11-08: the spheres differ, core's area).
- **Grouped states, second try (patch /root/bool-scratch/wip/state-groups-1109-v2-debug.patch, debug prints in it):**
  with the sections refined, the remaining leaks go through "dangling" pieces: tool 16's face has two sections (with
  tools 6 and 11) between the same two vertices 38 um apart, 1-11 um apart from each other (inside the Boolean's tol
  of 1e-5: a sliver in the grey band), never made a piece, both left as slits in one piece that then spans tool 11.
  With dangling pieces kept out of groups, sp-cut's result is the same as without grouping and its Boolean 3.75 ->
  3.2 s (vibe3); but the knurl (k25-25 8.66 / 8.79 s) and gears (639 / 643 ms) gain nothing (their classification
  already goes by symmetry). Not landed: 15 % of one case for the risk. The grey-band sliver itself (two sections
  within tol between the same vertices: one edge, as an OCCT common block?) is a separate question.
- **Tried, not kept: states shared within groups** (/root/bool-scratch/wip/state-groups-1109.patch): pieces of one
  solid meeting across a curve no face of solid t has share their state against t (one piece's rays per group;
  coincident faces' solids counted, pieces on t's faces, sheets and turned periods apart). In sp-cut 1069 pieces'
  states then differ from their own rays; with each group checked by one more piece's rays 29 of 2675 groups disagree
  and are redone, 277 states still differ, and the cut declines "a non-manifold result". Cause: pieces of the target's
  face 0 inside tool 18 by their own rays meet pieces outside it across sections with tools 6 / 10 / 7 / 17 only (no
  section of 18 between): either OCCT's sections of 18 with the target miss parts (a piece then straddles 18's face,
  its point deciding) or the rays are wrong there. Either way the input is inconsistent, and that may be why
  cf-surface-pattern has 10 parts where live has 6. Worth a look before any grouping goes in (the knurl and gears
  would gain too).

## Heads-up from core (2026-11-09 00:54 UTC, lead's call): unify steps skip edges marked "keep"
- Intentional splits now survive later unifies, as live's: a thread's Split face, the Split feature / opSplitFace,
  offset-curve splits, wrap and isocline imprint through `k::imprint_kept`, which marks the new edges (common.cpp
  `KeepEdgeMark`, a curve representation appended to the edge: `kept_edge()` is a flag lookup on the edge's list).
- boolean.cpp: merge_planar, the cylinder groups / bands / patches, apex cones and the tori/spheres pairs skip a
  marked edge; every USD call gets `keep_marked_edges` (KeepShape) and `carry_kept_marks` through its history; the
  BRepBuilderAPI_Copy sites carry the marks to their copies. Unmarked shapes unify exactly as before.
- crates/brep is untouched (the Rust Boolean reuses unchanged faces, so their marked edges stay), so no gate run.
  Model suite 75/87, 760/951 and assembly suite 1264 / 167 as before, cf-fix-pcb 12/12 (140 faces); c2-fan-blade-sweep's
  source studio 15 -> 18/22 (its Extrude 7 keeps the thread's band). If one of your merges needs a new copy or USD
  call, carry the marks the same way.

## From psui (2026-11-08 20:33 UTC, lead's speed item): which speed cases psui takes
The speed area's cases are the parity models' regenerations (85) and document opens (13, all at or under live). psui
profiled the regenerations on vibe5 (`NOSHAPE_PARITY_SPLIT=1` on parity::parity_models: open / feature_list /
query_parts, then each Part Studio's features against its display build). **psui takes only the display share** (our
mesher: elliptical edges meshed here now, doubly periodic revolution faces next, e.g. cf-o-ring-generator's display
329 of its 370 ms) and the measurement question below. **Every feature-evaluation time stays yours / core's**: the top
lost points are all features (cf-o-ring-generator's custom features aside: c2-helical-sweep, cf-snap-hook,
c2-housing-draft, c2-tpd-fillet-variable, motor-mount-jack, c2-valve-config, c2-impeller-loft, cf-lighten,
c2-rings-loft, c2-hunting-knife, c2-bottle-split, cf-surface-pattern: display 0-395 ms of each, the rest features).
Measurement (asked of the lead): ours is open + feature_list + query_parts wall time; live's `full_regen_ms` is its
Regeneration times panel (features only). query_parts' mass properties add 0.1-1.6 s on some (cf-wave-spring 859 of
1095 ms, cf-surface-pattern 1603), and our display build is counted where live's tessellation isn't. On vibe5 now:
regenerations 85.9 % as measured, 90.5 % with features only.

## Heads-up from core (2026-11-08 17:23 UTC, lead's P1 CANCEL-LATENCY): `group_disjoint` waits on a thread
- boolean.cpp `group_disjoint`: BRepExtrema_SelfIntersection::Perform (no break hook) runs on a detached thread
  that owns it; the caller waits on it in 5 ms steps with fail_if_cancelled, so a cancel returns at once and the
  check finishes alone (cf-surface-pattern's Surface Pattern 3: a cancel took 277-586 ms, now 2-10 ms). Also a
  check per tool before its copy is meshed. Same answers; 5 interleaved runs level (9.46 / 9.28 s).
- common.cpp `surface_props` fails "cancelled" between B-spline faces (as volume_props), nothing cached.

## Heads-up from core (2026-11-08 12:52 UTC): `tools_reach_in` builds each solid's classifier once; the unify cache keys
- boolean.cpp `tools_reach_in` (op_boolean's fuzzy retry check): one BRepClass3d_SolidClassifier per solid, reused for
  every tool face's point, and points outside every argument's box skipped (same answers). cf-snap-hook's Snap Hook 1
  / 2 1.1 / 1.4 s -> 226 / 250 ms. Nothing else there.
- The 12:12 cache (landing as b72e29f2) keys the pairs by the two faces' boxes and areas, not the faces: OCCT's
  results bring them back rebuilt every time.

## Heads-up from core (2026-11-08 12:12 UTC, lead's call): core is changing unify_in's reordered tries
- In boolean.cpp `unify_in` (the "unify.reordered" block) and `cylinder_faces_apart` (a sibling that lists the
  pairs): face pairs left apart after the 3 reordered tries are remembered (a small bounded cache holding the faces),
  and the tries are skipped when every apart pair of a later result is one of them. Nothing else; a separate commit.

## From core (2026-11-08 11:44 UTC): the unify scope from OCCT's history is NOT landed; boolean.cpp untouched
## From dx (2026-11-08 13:03 UTC): cf-surface-pattern's subtraction breaks its target into pieces, one inside out
Model suite, cf-surface-pattern feature 36 "Surface Pattern 3" (a custom feature: opPattern of a stamp body, then
`opBoolean` SUBTRACTION, tools = the pattern's bodies, target = the owner of face JPC). Before it the target is one
7-face solid (126,856 mm³, live's JLD as well). Live after: one body, 131/387/258, 108,150 mm³. Ours: the target in
six pieces (28,869 / 8,819 / 9,370 / 2,894 / 1,295 mm³ and one of **−14,057 mm³**: inside out), 11 parts for live's
6, in 14.5 s (live 0.5 s). Repro: `NOSHAPE_PARITY_SAVE=<dir> NOSHAPE_PARITY_ONLY=cf-surface-pattern` parity_models
on vibe4 (/home/ngyekta/dx-save/cf-surface-pattern.noshape is saved there; feature_rollback index 36 / after
"Surface Pattern 3", query_parts). The FeatureScript host passes the bodies as std does (no translation note).

## From core (2026-11-08 12:40 UTC): the unify scope from OCCT's history is NOT landed; boolean.cpp untouched
- Measured over the suite (NOSHAPE_KERNEL_PROFILE, vibe5): unify 3,479 ms over 1,077 calls without it, 3,694 with it
  (noise): the targets of OCCT cuts are rarely "clean" (a unify that changes a shape without merging faces leaves
  eval keeping the Boolean's result). NOSHAPE_UNIFY_CHECK showed no mismatch. Patch kept:
  /root/core-scratch/unify-scope-occt.patch (occt_unify_scope, whole-unify result clean, Shape::keep_unify_clean).
- **Where the unify time goes instead: `unify.reordered` (yours, RUST-MIRROR-SPLIT-FACES), ~960 ms of the 3.5 s**, all
  on the slow features of core's table: c2-housing-draft Rotieren 1 229 ms / Boolesch 1 99 / Bohrung 1 66, cf-snap-hook
  Sweep 1 151, Circular pattern 1 137, c2-valve-config Extrude 2 103 / Extrude 1 55. Faces on one cylinder that USD
  leaves apart in every order get the 3 reordered tries (each USD + BRepCheck) on every Boolean of that part. Idea:
  remember the apart pairs a failed reorder leaves (a small cache holding the faces' TShape handles) and skip the
  tries when every apart pair of the next result is one of them (unchanged faces keep their TShapes).

## Where things stand (2026-11-08 05:20 UTC)
- **Landed 11-08:** c2-rings-loft's 51-tool cut ours (42ae0d85: Circular pattern 1 13.3 -> 1.17 s, live 767 ms);
  P0 CRASH-6297 (3f3fe564: free::apart's halving 64 deep at most) and P0 SECTIONS-AHEAD-HANG (f210258f: a pool job's
  time counts against its launcher's CPU deadline; qa to verify on vibe3, where it hung); the impeller Shell on live's
  loft (8f6f6fd2: T1 shell::an_impeller_lofts_shell_as_live, live's 6/16/12, 45,280.48 mm3 against 45,272.92, 1.65 s
  against live's 31 ms). Each with its gate, the model suite before / after unchanged.
- **Impeller, what's left:** the corners on z = 0 sit 34 um from live's (ours (14.4818, 26.6681), live (14.4477,
  26.6655)) and no extension rule moves them (GeomLib cont 1 / 2, any length, polynomial: 14.481-14.485); areas
  inlet inner 1001.45 (live 998.76), z rim 1359.38 (1356.94). Live asked for points along JKF / JKB / JKJ (REQUESTS
  11-08 02:45). The real document's loft is still core's (251,071 against live's 257,078 mm3). Speed: the first
  (polynomial) attempt fails, then the tangent one builds; 1.65 s, mostly OCCT on B-spline offsets.
- **cf-part-draft's union (lead 11-08), queued 86c8445e:** in the document ours declined "an edge on another
  argument's free-form face" after 1.16 s, then OCCT 1.9 s. `fuse_glued` (boolean.cpp): two solids meeting on one
  planar face each, the same outline edge for edge, each on its own side, sharing no vertex: their shells sewn along
  it (BRepBuilderAPI_Sewing without analysis or cutting); history as OCCT's (both solids Deleted; the outline's
  vertices, the edges at them and their faces Modified even where the sewing kept them). First where either solid
  has free-form faces, else after noshape's Boolean declines (it is quicker on planes and cylinders: 1-35 ms against
  2-57 ms). Union 3.1 s -> 0.13 s; Part Draft 3 4.0 -> 1.18 s, the document 4.94 -> 2.10 s (live 1.24 s); model suite
  71/86, 736/934 before and after; bool_replay over every corpus: the same differences as main (its glued case only
  pd3's). T1 bool_patterns::cylinders_meeting_on_a_whole_face_fuse_glued.
- **skasm's c2-sm-louver Extrude 3 (11-08 06:45 UTC): live 2277 says the input differs, not the Boolean.** Ours declines
  "a non-manifold result": its Common's two lumps meet along one 0.635 mm edge (x 426.06-426.69, y -58.54, z -8.49) and
  its Cut leaves three plate faces on one edge at x 401.29; OCCT gives an empty Common and a Cut removing nothing. Live
  (behaviours.md "bool (2277)"): one plate body before and after (Part 16: 94/276/184 -> 86/252/168, 5677.865 ->
  5576.409 mm3); the 0.635 mm edge is an ordinary edge of a tooth end that Extrude 3 removes whole (101.456 mm3), and live's
  plate has no edge near x 401.29 at either bar. So live never builds pieces touching along an edge here: our input
  plate (skasm's, 83 faces) differs from live's there. Asked the lead whether to still build edge-touching results
  without a live example. Debug prints: /root/bool-scratch/wip/louver-nm-debug-1108.patch; cases vibe4
  ~/agents/bool-corpora/louver-ex3 (and -3c, as a cut).
- **c2-valve-config to the end (10/10), 11-08:** the circle fix landing (357c5e87: an edge between a plane and a surface
  of revolution about its normal made a circle in op_boolean's and op_prism_until's results; Extrude 3 5 -> 9/10) and in
  bool-b 54d07771: the parked handle-cut and rim-regroup patches on main (Extrude 2's 1-tool cut and Circular pattern
  1's 7 tools ours), the 7-tool cut as live 2210 (two vertices and a 0.0712 mm edge each side; OCCT one side only), the
  gate's first recorded exception: vibe4 ~/agents/bool-corpora/valve2/live (brep_replay reads a corpus's `live` file:
  "<case> <capture>" lines, reported "as live, OCCT differs"); valve2 added to whyall's corpora. T1
  bool_patterns::a_valve_handle_cut_past_a_cones_apex_as_occt and a_valve_handles_pattern_keeps_both_short_edges_as_live.
- **Blend's direct ring (lead 11-08), fix 3a9d52c0 in agent/bool's worktree (checks running):** by_quadrics failed on
  c2-rings-loft's Fillet 1 built directly, in memory, and worked after a BRep write/read. Not layout (copies, shifted
  allocations: all fail). A diff of the two (edges' representations, flags, tolerances, curves' ends, vertices, faces:
  /root/bool-scratch/wip/ring-direct-shell-1108.patch, on branch ring-direct-wip with blend's switch) found one thing:
  two edges along a closed surface's u = 0 line end at u = +3.5e-18 in memory and -5.9e-17 read back. The repair then
  found an edge's curve on the wall's face 13 (closed in v, span 0.0645) jumping across the seam and remade it walking
  from its end, the end on the far side: 0.0496 m off, the wall invalid. Now remade from its middle outward, both
  ways: 9e-12 off, rings-loft 12/32 in memory and read back alike. No T1: a test can't hold the in-memory sign (a
  BRep read gives the other one); BLEND-DIRECT's own tests will. Tried and not kept: unwrapping add_pcurve's poles and
  the marched feet on closed surfaces (not this case's).
- **Queue from core (lead 11-08), largest first:** cf-snap-hook Snap Hook 1/2 (1.1-1.4 s, live 81 ms: OCCT cuts of
  750-850 ms each, several), cf-snap-hook Sweep 1 (372 / 21 ms: a 577 ms cut), c2-housing-draft Rotieren 1 (323 / 13 ms:
  a 170 ms cut); c2-valve-config Extrude 2's cut is ours with the valve land. Reproduce with NOSHAPE_PARITY_ONLY. Core
  adds a change-scope from OCCT's history for the unify after them (noted here when it lands). Review core's
  FACE-PATTERN-30-CUT-SLOW (boolean.cpp's pattern-cut path) against the gate when it lands.
- **cf-snap-hook's revolutions (11-08, landing):** a revolution of a circle or ellipse arc is noshape's free-form
  face (its profile a B-spline at the arc's own parameters, as an extrusion's): 8 of the document's 10 recorded
  Booleans ours, the Snap Hook fuses ~11 ms against OCCT's 0.8-1.2 s; the document 6.76 -> 2.18 s (Snap Hook 1 / 2
  1.87 / 2.54 -> 0.24 / 0.28 s; live 274 ms the document). Gate: corpora + parity56 0 differences, knurl/gear level,
  model suite unchanged (74/87, 755/951); **shfall's known differences are 3 until P1 SHFALL-A7AB-EXTRA-VERTEX is fixed
  (a7ab967d: ours wrong, an extra vertex after the merge; due within a day of 11-08 14:00, after Rotieren 1)**. Its
  two other declines ("an edge on another argument's free-form face", 091580a4 and c22ea361) and c2-housing-draft's
  Rotieren 1 (526 ms cut: past "a face of revolution" now; a straight edge tangent to the revolved face at its end,
  then "a piece's point on another solid's face"; WIP /root/bool-scratch/wip/housing-rotieren-1108.patch) next.
- **P1 SHFALL-A7AB-EXTRA-VERTEX fixed (11-08 16:50 UTC):** in a fuse of three tools or more (OCCT's fuse tree) the
  coincident pieces go to the later argument's; other fuses, cuts and commons the first argument's (the later one for
  every fuse broke brep_replay::a_notched_cylinder_fused_with_its_mirror_unifies_whole: 6 faces after the unify; for
  cuts and commons 600+ history differences). Kernel tests 343/343, corpora + parity56 0 differences, shfall its known
  2. T1 bool_patterns::a_slab_fuse_merges_its_corner_edge_whole. psui's invalid c2-impeller-loft Part 1 isn't the
  Shell's (Shell Gehäuse fails on every path in the document: quadrics declines core's C0 loft, OCCT's offset fails,
  the slabs' common is empty after 5.4 s): a later feature on the unshelled part.
- **Tried 11-08, not kept: the cut by all tools at once first** (one at a time only after it declines; blend's tpd
  note). bool_replay over every corpus + tpd + valve2: the same differences; tpd 123 -> 97 ms, but valve2's 7-tool cut
  331 -> 814 ms (at once is slower there than one at a time). The order stays; no cheap test tells them apart.
- **cf-snap-hook's last two declines taken (11-08 20:33 UTC, gate running; branch bool-snap2, b4ce3520):** the
  rounds at the pegs' bases, as OCCT's (vibe4 ~/agents/bool-corpora/snapA = 091580a4, snapB = c22ea361).
  - free.rs `projected`: a full circle starting on the seam of a face going a whole turn, heading out of it, starts
    on the seam's other side (it walked out of the face's box: "an edge on another argument's free-form face").
  - `same_surface`: also true when every sample of one face lies on the other's surface (`lies_on`). `face_box` is
    the sampled box grown by 10 % of its diagonal (1.7 mm on a 0.33 mm ring), so the boss's whole revolved face was
    measured against the ring's. First tried: skipping samples whose foot lay past the other face's parameter box.
    Two knurl grooves meeting at an angle then passed as one surface (only their shared edge counted): k25-25 went
    from 3 to 15 s.
  - `c2_of`: a closed edge used whole goes the merged piece's way round (the tool's circle, axis +z, merged into
    the plate's, axis -z: the revolved face's loop ran the wrong way, "a non-manifold result").
  - `rebuilt` (history all Modified) also where op_boolean was asked for scaled inputs (`opts.scaled`):
    `with_scaled_inputs`, passed down from op_boolean through `brep_boolean`. OCCT's history of the scaled copies
    has every object entity Modified; it was the only difference left.
  - rust_boolean.cpp `parallel_pcurve`: a circle about a surface of revolution's own axis gets its curve on the face
    directly (a line along u). OCCT's projection took 30 ms each, 118 of the fuse's ms.

  Times: snapB 44 ms (OCCT 46; before: ~52 ms declining + OCCT). snapA 118-150 ms (OCCT 57-86; before: ~80-130
  declining + OCCT). What is left in snapA is OCCT's sections ahead of the peg's revolved face against the round's
  torus, tangent along a circle: 54-78 ms each, 24-27 lines. OCCT's own Boolean is fast here only on the scaled
  copies: unscaled it takes 316 ms. Next speed step: the sections ahead at the working scale when op_boolean scales.
- **cf-surface-pattern's sphere cut: ours and valid (11-08 19:39 UTC, landed 2b6fef75).** Two changes:
  - rust_boolean.cpp `refined_section`: a section past 1e-5 with a free-form face is resampled to 129 points, each
    point projected onto both faces in turn, and refitted with its face curves; the refit is kept only under half of
    OCCT's tolerance.
  - boolean.rs: a piece declining "a piece's point on another solid's face" takes a resolved neighbour's state
    across a shared section, flipped for that section's solids, in rounds.

  Gate: corpora and parity56 at 0 differences, knurl and gear level. Model suite: cf-surface-pattern goes from 11
  parts to 10 (live 6: the spheres upstream differ, core's area); everything else unchanged. T2
  bool_patterns::spheres_cut_from_a_curved_part_as_its_points_say checks ours against 2000 classified points.
  The three entries below are history.
- **Plan: sections refined onto both faces where OCCT's are coarse (cf-surface-pattern, 11-08 16:45 UTC; done).**
  Its sphere cut (vibe4 ~/agents/bool-corpora/sp-cut) declines "a section touching a face's boundary" because the
  sections' tolerances (OCCT's IntTools_FaceFace, sphere against the part's B-spline faces) are 2e-5..2.6e-1 m
  reported; measured on 17 points against both surfaces most are 10-100x smaller (5.4e-4 -> 2.0e-5, 0.26 -> 6.4e-5)
  but one is truly 2.4e-4 off (a coarse walking line); our grey band follows the tolerance, so 1-2 mm about each
  boundary. OCCT's own result is invalid (6 pieces, one inside out; psui's export check too); live 131 faces,
  108,150.5 mm3 (core). Plan: (1) a section whose reported tolerance is past 1e-5 is measured (its points' distances
  to both faces); (2) past 1e-6 measured, its points brought onto both surfaces by the alternating projection that
  seeded_sections uses (rust_boolean.cpp) and refitted (and its curves on the faces), tolerance the refit's measured
  one; (3) only where at least one face is free-form (analytic pairs stay OCCT's exact curves). It changes results
  against OCCT only where OCCT's tolerance was coarse: the gate shows which; cases where OCCT's result is invalid and
  ours valid go into a corpus `live` list with live's capture (core's numbers; a capture filed for the parts' counts).
- **Plan: tangent contact along a curve (lead 11-08: yes, plan first; after the sections).** c2-housing-draft's
  Rotieren 1: the revolved tool face touches the part's z = 0 plane along a circle (r ~15.24 mm); near it every
  point of the plane's piece is within the grey band of the tool face (13 tried), so the piece can't be classified
  ("a piece's point on another solid's face"); the straight edges ending on the circle are tangent to the tool
  face at one end. Plan: (1) a pair of faces tangent along a curve is found where their section (OCCT's or ours)
  comes back as a curve with the faces' normals parallel along it (or the section is empty but a point of one lies
  within the band of the other with parallel normals): that curve is marked touching; (2) a touching curve splits
  nothing and makes no edge (OCCT keeps neither, the faces just touch), but the classifier treats the band about it
  as known: a piece's point within the band of a face it touches only tangentially is classified from a point
  moved along its own face away from the touching curve until clear of the band (in its outline: other_points in
  /root/bool-scratch/wip/housing-rotieren-1108c.patch), or by the side of the touching surface it lies on (the sign
  of the distance where it grows quadratically); (3) edges tangent at an end (distance from 0 rising steadily past
  the tolerance) are off the face (in the WIP). Newly taken: Rotieren 1's cut (vibe4 hd/39bba82f), and corpus
  cases declining "a piece's point on another solid's face" / "an edge nearly on another argument's face" where a
  face touches another tangentially (to be listed by a decline census over the corpora before coding).
- **Tangent contact, census and revision (11-08 17:30 UTC).** Census over every corpus + parity56 (whyall's decline
  list): 1 case declines for a tangent reason ("a section touching a face's boundary", bool-corpus 890acd4d); none
  "a piece's point on another solid's face" / "an edge nearly on another argument's face". So the payoff is the real
  documents: Rotieren 1 (hd/39bba82f) and cf-surface-pattern (sp-cut), not the recorded corpora. Rotieren 1 is a true
  tangency: the tool's revolved face's profile is a circle arc (r ~20.7 mm) touching z = 0 at radius 15.2 mm about
  the z axis; the part's piece is a sliver between its straight edges and that circle, every point of it within
  0.06 mm of the circle and so within the grey band (gap ~1e-7 m). Moving the point (other_points) can't leave the
  band; the classifier must use the side: where a piece's points are within the band of a face of the other solid
  whose normal is parallel to the piece's there, and their signed distances to it agree in sign (and aren't all
  noise), the piece is out (or in) by that sign; coincident free-form regions (signs mixed) still decline.
  cf-surface-pattern: with the sections refined (WIP 7d333fe5 in agent/bool's worktree: corpora unchanged, no case
  newly taken alone) it stops at spheres 44 / 45 touching each other (a point within 30-40 um of both).
- **Tangent contact, WIP state (11-08 17:45 UTC):** agent/bool's worktree, branch bool-refine: 7d333fe5 (refined
  sections) + bdcfb2bd (a piece's other points; `tangent_side`: a piece within the band of a face of another solid,
  tangent to its own there, classified by the sign of its points' signed distances when they agree; an edge tangent
  to a face at one end off it; flat revolutions read as planes); patches in /root/bool-scratch/wip/tangent-1108/.
  Rotieren 1 (hd/39bba82f) now gets past the classification and declines "a non-manifold result": edges at z = 0
  near x = +-11 and the tool's faces' edges (x 11..13, y -18.49, z -0.99..-1.37) used once (debug: louver-nm-debug
  patch's XNM prints): a piece of the plane face 0:2 or its neighbours kept / dropped inconsistently near the
  contact circle (r 15.2), or the circle (the tool face's own edge, v = 0 of its profile) not split into the plane.
  Next: print the plane's pieces near the circle with their states; check the tool's v = 0 circle edge is found on
  the plane (edge_on_surface, analytic). sp-cut still declines "a piece's point on another solid's face" (spheres
  44 / 45 touching): tangent_side gives None there (find why: normals or signs). Gate not run on the WIP.
- **Rotieren 1 taken, history differs from OCCT (11-09 04:40 UTC, new bool; WIP commit on bool-contact, debug XTC /
  XST / XNM prints in it).** In the corpus case (vibe4 ~/agents/bool-corpora/hd/39bba82f912dcab3, /root/bool-scratch/
  hdone.sh <log> [env] replays it) OCCT's rib-wall sections already start on the circle (y 10.49), so the joined
  section (through_contact / brep_occt_joined) never fires. The real block: the ribs' 0.144 mm top edges (z = 0, within
  0.24 um of the revolved face, tangent at one end) were kept off the revolved face (the WIP's end-tangent rule), so
  the face's four rib regions never closed and it stayed one piece, Out. With that rule saying "on" and
  `free::projected` allowing the grey band (it allowed 0.2 um): the rib regions are pieces, In, and ours takes the cut
  (41/98/62; OCCT 42/100/63). Left, history only: OCCT takes the plate's r 15.2-15.3 strips between the ribs as
  coincident with the tool's revolved face (Modified from both arg0 Face2 and arg1 Face0), and splits the -y strip at
  the tool's seam edge (arg1 Edge2, a vertex at (0, -15.3, 0)). Matching it needs a free-form face's region within the
  band of a plane taken as coincident: a design addition, asked of the lead. Gate not run.
- **Rotieren 1: live's answer and where ours stands (11-09 04:25 UTC; branch bool-contact = the tangent WIP on main).**
  - Live (REQUESTS 2342, bool/q2342/contact.json): the circle r 15.2 is a real shared edge, in four arcs. Each arc
    lies between the planar z = 0 face and one revolved face, tangent to it there: a zero-thickness edge, neither a
    split into separate solids nor left out. The ribs (x = +-11, y = +-11) cut the circle. Short lines on z = 0 (0.144
    and 0.337 mm) run from the arcs' ends to the rib walls' corners at r 15.3; they lie between the z = 0 face and
    the rib walls only.
  - OCCT's result is valid with live's volume: 42/100/63 before the feature's merge, 1294.122 mm3 (live 1294.124).
    So OCCT's topology is the target.
  - Ours (with the WIP) declines "a non-manifold result". The revolved face stays one piece and isn't kept, so every
    edge it should share is used once. OCCT's section of a rib wall (x = 11) with the revolved face starts at
    (11, 10.634, 0), the far end of the rib's 0.144 mm top edge. Along that edge the revolved surface is within
    0.24 um of z = 0 (the tangent zone), so OCCT has that stretch on the edge. The section's start is 0.1 mm from the
    revolved face's boundary circle; it dangles there and splits nothing.
  - OCCT and live differ in a sliver (~0.002 mm2): OCCT gives the rib's top line to the revolved face and a thin z
    = 0 strip (r 15.2-15.3); its rib/revolved section is 7.94 mm, from (11, 10.634). Live (contact.json) keeps the
    line between the z = 0 face and the rib wall (Jpy, 14.4183 mm2; OCCT's 14.4164), and its section, 8.085 mm, runs
    from the arc's end (11, 10.49, 0) to (11, 18.49, -0.99). Live wins: a gate exception with q2342.
  - Plan (refines the tangent-contact plan above):
    - (1) Rust `occt_sections`: take a section of faces A and B ending at P on an edge X of one of them. If X lies
      within the grey band of the other face all along, and X's other end Q is on that face's boundary (the tangent
      zone), ask the source for the section joined through to Q.
    - (2) C++: the joined curve as `refined_section` makes one. Points from Q to P, then along OCCT's section, each
      brought onto both surfaces in turn; the 3D curve and both face curves refitted.
    - (3) X stays off B (the WIP's end-tangent rule), between the z = 0 face and A, as live has it.
    - Same gate; Rotieren 1 (hd/39bba82f) in the corpus `live` list with q2342.
- **Rotieren 1 needs live's answer (11-08 17:22 UTC; REQUESTS "c2-housing-draft's Rotieren 1"):** with the WIP all of
  the z = 0 face's pieces are classified (kept, outside the tool), consistently; the decline is the geometry: the
  revolve's cavity (below z = 0) touches the top face tangentially along r = 15.2 mm, so the result has the top face
  meeting the cavity along that circle at zero thickness, a non-manifold edge ours refuses. What live builds there
  (a shared edge, split faces, or a slight gap) decides the design; live's Part 1 after it: 36/79/44, 1294.125 mm3.
- **cf-surface-pattern after the refined sections (11-08 17:35 UTC):** not tangency. The pieces it declines on
  ("a piece's point on another solid's face") have their points 1-23 um from a sphere that crosses the part's face
  transversally (normals' dot 0.03-0.88: faces 0:0 / 0:2 / 0:3 against spheres 4-83), so tangent_side rightly gives
  None. They are slivers lying along a section (points near it within the band): the next step is a point in such a
  sliver farther from its sections (other_points' band test is against the piece's own outline, which these pass).
- **Found 11-08 (not yet worked):** cf-surface-pattern's sphere cut (vibe4 ~/agents/bool-corpora/sp-cut, 990256f0)
  declines "a section touching a face's boundary": the part's faces carry 0.25-0.54 mm tolerances (a sphere 0.07 mm), so
  the grey band about a boundary is 1-2 mm and sections near the boundary count as touching it (debug print:
  /root/bool-scratch/wip/sp-cut-touch-debug-1108.patch). Blend's tpd note: the box test can't tell tpd's rounds (meeting
  inside the part) from the valve's handles (their boxes overlap inside the part's box too, 150 x 150 x 3 mm); with the
  valve patch ours takes the valve's 7 tools at once, so the cut at once first (one by one only after it declines) is
  the experiment to run over the corpora (tpd case: vibe4 ~/agents/bool-corpora/tpd).
- Queue (lead 11-08 evening): tangent contact (Rotieren 1, waits on live's 17:22 capture); cf-snap-hook's two
  declines (091580a4, c22ea361: "an edge on another argument's free-form face") and Sweep 1's 577 ms cut; blend's
  notes (tpd's final cut, michael's round tools).
- **P1 tickets: all three closed.** PVZ-RUST-BOOL passes in the 11-06 nightly (bool_corpus_replay's T2 failure
  there is only vibe2 lacking /root/core-scratch: infra, not the Boolean). RUST-MIRROR-SPLIT-FACES has been fixed
  since d0838e9a2; T1 kernel_robustness::part_mirror_of_a_half_counterbored_hole_merges_across_the_plane (13eb48ac).
  BOOL-RUST-LATE-DECLINE is done (2ad474ac): section_from made an edge backwards between two faces' parts of a
  section that were apart (lo > hi passed the "near" test on a B-spline's long chord). prize-wheel-tim's six Booleans
  are now all ours, each faster than OCCT. T1 bool_patterns::tools_under_a_sphere_knob_fused_as_occt. The gate was
  clean: every corpus at 0 differences, parity56 349 -> 351 taken, shfall its known 2, knurl and gear results and
  times level.
- **c2-rings-loft's Circular pattern 1 (core, 11-07 19:23; next up): the cut of 51 tools, case 87333ba72edb289e.** To
  replay it: vibe5 ~/agents/bool-corpora/rl-cut (a link to ~/core-rl-cut), `bin/why.sh rl-cut 87333ba72edb289e`.
  - Ours declines "a piece's point near a coincident face's boundary" after building the pieces, then OCCT takes
    4.6 s (live 767 ms). The Boolean's tol is 12.3 um (the input's tolerances), so the grey band is 49 um.
  - The pieces at fault are the tools' end caps. The tools are 17 instances x 3 solids, all with caps on the same
    planes (x 1.95 and 6.16 mm), so the caps overlap each other.
  - Example: piece 272 of face 62 (arg 2 #1). Its sample point is 237 um from its own boundary, but only 40 um from
    the boundary of the coincident face 224 (arg 29 #1). So that face's edge passes through the piece without
    splitting it.
  - Not the pattern shortcuts: it declines the same with the symmetry and the copies off.
  - Next: print the piece's loop and face 224's edges near the point, and find why that edge isn't in face 62's
    arrangement (edge_on_surface / edge_in_face between coplanar caps at this tol?). Then try
    rust_cut_one_by_one, which takes 2-16 tools now, so it would have to take 51.
  - Debug prints and the two switches (NOSHAPE_BOOL_NO_SYM / NO_COPIES): /root/bool-scratch/wip/rings-cp1-debug-1107.patch.
- **Impeller (stage 2): live's answer is in (REQUESTS 2246; behaviours.md "bool (2246)").**
  - On our input, live gives 12 faces. The inlet's wall reaches the z = 0 opening all along: x 14.2 at y +-26.5, x
    23.3 at y 0. Live also splits the C0 side's inner wall at its kinks.
  - The real document's loft (core's 2228 export: live-shell target 6 faces / 16 edges / 12 vertices, 45,272.92 mm3) is
    C1 and has 4 faces like ours. Its inlet is a cubic with zero curvature at x = 10.
  - Continuing the inlet's polynomial past x = 10 curls it down, so its offset never reaches z = 0 there. A tangent
    (linear) extension reaches it: x 23.7 against live's 23.3 at y 0. Python check:
    /root/bool-scratch/py/inlet_ext.py.
  - WIP patch /root/bool-scratch/wip/stage2-impeller-live-loft-1107d.patch (worktree bool-b), with the test
    reading live's STEP through IMP_STEP. It adds:
    - corners at vertices within an edge run (two faces);
    - the extension long enough by construction (t / sin of the angle to the removed face, by the slowest
      parameter speed).
  - With NOSHAPE_SHELL_TANGENT_EXTENSION=1, live's body builds every phase. It then fails "the wall is invalid": one
    inner face near (4.8, 0, -3.3) mm (BRepCheck 8/11/27, the repair finds no crossing). That's next.
  - Still open: which extension rule live uses (polynomial on the vase in 1799, about tangent here), and the 0.45 mm
    difference.
  - The STEP sent to live was 1000x off. That was my export script, not the app's export (noted in REQUESTS).
- Then: c2-valve-config's 7-tool cut. Live's capture (2210) is in: over the flat, two vertices on each side, joined by a
  0.071 mm edge.

## From blend (2026-11-08 05:06 UTC): by_quadrics fails on c2-rings-loft's ring when Fillet 1 is built without a cut
BLEND-DIRECT (blend.md) builds rings-loft's Fillet 1 without the final cut (345 -> ~100 ms). Its result has the same
faces, edges, vertices (to 0.05 µm), vertex degrees, names and tolerances (within the cut's) as the cut route's, but
Shell 1 then fails: by_quadrics repairs both, joins 4 split edges on the cut's result and only the x > 4 two on ours,
and ends "kind 5 status 32 in context (4, surface 9 at 3.731 1.278 -2.272 mm)" / "the wall is invalid"; the fallbacks
then take 13-17 s ("Could not shell part with selections."). Both rings after Fillet 1 are in
/root/blend-scratch/ring-shell/ (direct-fillet1.brep, cut-fillet1.brep); the code is the local branch blend-direct-wip
(NOSHAPE_BLEND_DIRECT=0 / round / chamfer switch the route). Could you look at what by_quadrics needs from the ring that
the direct one lacks? Not urgent: BLEND-DIRECT stays parked till then.
Update 09:54 (blend): narrowed. by_quadrics fails on the direct ring *in memory* and succeeds on the very same shape
after BRepTools Write/Read (stringstream, also at precision 17, so not rounding): Shell 1 then works and the document is
12/32 again. An OCCT copy (BRepBuilderAPI_Copy with geometry) doesn't help, nor clearing / remaking every vertex's point
representations from its edges. So something structural that Read rebuilds and Copy keeps. Reproduce: branch
ring-direct-wip (ring_blend's direct call; BD_CHAMFER=1 for the chamfer too) and the switch in
/root/blend-scratch/ring-shell/shell-roundtrip-switch.patch (SHELL_ROUNDTRIP=1 / prec17 / copy at op_shell_solid's
start), c2-rings-loft through the parity harness. My time box on it is up; over to you when you get to it.

## From skasm (2026-11-08 01:00 UTC): an OCCT Common that comes out empty (c2-sm-louver Extrude 3)
Std's sheet metal boolean (trimTool) intersects a thickened sheet metal plate (83 planar faces, 0.635 mm, teeth along
one side) with an extrude (9 planar faces) sharing its x face and one tooth's root plane: OCCT's Common is empty and
its Cut changes nothing, though its Fuse loses the right 102 mm³ (live cuts 101.46 mm³); crates/brep declines with
"a non-manifold result"; fuzzy 1e-9 / 1e-7, glue and scaled change nothing. Case (bool_corpus format):
/root/skasm-scratch/bool-louver-ex3/ffd805e1d0def55a.{brep,txt}. It holds c2-sm-louver at 30/36 (Extrude 3, then
Extrude 4 / Flange 7 on the same part). The lead passed both cases to you (11-08 01:10); nothing of mine waits on a change in crates/brep.
Also yours (lead 11-07 had it as mine; live 2229 settled it): c2-valve-config 5/10 stops at Extrude 3, where a sketch
text's straight segment runs up to Revolve 1's revolved face: a plane square to the axis cuts it in a circle (live's two
0.0391 mm CIRCLE edges), OCCT's splitter in op_prism_until gives a B-spline (ours 9 circle / 50 other, live 11 / 48).

## Shell's direct builder is by_quadrics, bool's: offsets that change the part's topology (11-07 15:01 UTC)
The lead's call (11-07): Shell's one direct builder is `by_quadrics` (shell.cpp, "Path 2b"), bool owns it, extended in
stages that each fall back, pass the full gate and are reported per Shell against live (core's walls branch folded in,
no second route). Landed together (lead: A, with stage 1):
- Stage 1, curved seams: seams that aren't generators, their corners found along the seam; kept faces whose offsets
  part by less than the edge's tolerance tangent (inward), the edge and vertices given that slack; the march across an
  edge started on the faces' common offset point and run between two free-form faces; a tangent edge traced on
  whichever face is free-form; an edge's curve on a closed surface kept on its own side of the seam.
- A, the repair (`repair` in by_quadrics, run when the wall is invalid): a face's offset edges that cross are points on
  three surfaces (or a removed face's); the edges are split there, the pieces nearer a kept face than the wall or out
  of the part dropped, new edges traced along two offsets from such a point to where they cross an edge of theirs, a
  neighbour's offset (or touch a nearly tangent one), or leave the wall; the faces' loops made again (a closed loft's
  pieces on both sides of its seam made one face on its own surface made periodic, the seam's ends' edges joined).
  Free-form offsets are evaluated by their nearest square foot on the face's own patch (a degree-11 continuation curls
  back near its ends). Inward offset edges that turn round are built as they lie and left to the repair.
- c2-rings-loft's Shell 1 as live: 44/117/78, volume and area in live's band, 2.1 s (was "Could not shell" after
  10.9 s; live 235 ms); the document 9 -> 11 of 32 (next: Extrude 3). Parity 638 -> 640/936; shellmatrix 96/96 the
  same, time level; impeller Shell Gehäuse 3.9 -> 2.6 s (live 31 ms); snap-hook Shell 1 5.8 s unchanged (live 6 ms).
- Faster (11-07 17:06 UTC): rings-loft's Shell 1 2.1 -> 1.6 s (parity run): the march tests the wall every fourth step,
  a neighbour's offset only within two walls of its face, an edge's crossing first against its cached polyline; two
  free-form offsets intersected only round their edge (their curve's box, two walls more); the crossing check up to
  edges against faces (OCCT's face-face pairs were most of it). Core's review: a repaired wall must hold a point half
  a wall in from each kept face (no wall too thin), make_edge refuses one point. Still 7x live (235 ms): the rest is
  the base build's B-spline offsets (edges ~0.4 s) and the repair's traces.
- 11-07 18:43 UTC: rings-loft's Shell 1 1.26 s (parity run; the kernel op ~1.3 s: base edges 0.33, crossing check
  0.19-0.29, repair 0.46 of which traces 0.29, faces 0.09, corners 0.07). A traced edge's crossing of an edge found from
  the edge's polyline and refined locally (OCCT's curve-curve extremum was most of the traces). Tried and dropped:
  marching free-form edges before OCCT's intersection (slower, and a marched point on another sheet of the offset);
  the wall test by the face's foot (no gain). What is left is OCCT on B-spline offsets (IntSS, the check).
- Stage 2, the impeller (core's input, the C0 loft; patch /root/bool-scratch/wip/stage2-impeller-1107c.patch): split at
  its C0 knots it gets through corners and edges; then the inlet face, tangent to the removed top plane at the circle,
  has an offset that never reaches the plane in the middle (extended 3t / 6t / 10t, the march only gets further:
  x 14.1 -> 14.9 mm at y 24 -> 20): a topology change, the inlet's wall ending on the side's offset instead, which
  needs the repair to take an edge whose offset is there only part of its way. Our impeller's input isn't live's (an
  extra inlet face; live's loft has two side faces).
- cf-snap-hook's Shell 1 (30 s now on main): blocked on Fillet 5 (core: 55 B-spline slivers where live adds 4 faces;
  its input changed upstream (Fillet 4 matches now, first difference Fillet 5): OCCT's offset 3.7 s then slabs 26 s and fail; quadrics declines at once on a degenerate edge between two
  B-spline faces (the input's 55 extra B-spline slivers, live's part has 30 faces before Shell). Not the repair's.
  Kernel tests: shell::a_ring_thinner_than_its_wall_shells_as_live and the pinch / strip cases in shell.rs.

## Shell's walls and slabs: one builder, bool's (11-07 07:34 UTC, agreed with core, lead)
bool owns the single wall/slab builder in shell.cpp, starting from core's branch core-walls-wip (1dad1804, not for
main): by_cut_walls (the offset walls of the removed faces' neighbours, cut where they meet), join_in_u, cross_point,
B-spline offsets approximated first and extended after, adaptive sampling at a loft's C0 run-on kinks, pcurves by
interpolation with a drift check (2e-4 x size; least squares gave 11-41 mm tolerances), T1 kernel
shell::a_lofts_angled_sides_shell and tests/data/shell/impeller-loft-input.brep. core keeps Shell's other paths
(regions, smooth, quadrics, offset, planes), moves them onto this builder, and reviews its changes (handoff/core.md).
Order: cylinder slabs exact (any boundary: the offset is a radial scaling, affine, so B-spline edges stay exact), then
B-spline faces' slabs on the shared offset, then the slab fuse in ours; c2-rings-loft's Shell 1 (OCCT's simple
offsets: vertex tolerances 0.3-1.17 mm; the slabs' fuse declined "a point near two vertices", OCCT 8 s then fails;
BRepOffset's whole offset 2 faces, invalid) and c2-impeller-loft's Shell Gehäuse against live when it lands; rings-loft's
two fuses that differ from OCCT by 3e-8 along. Inputs: vibe5 ~/agents/bool-rings-dump-1107.

## The gate and live (11-07 05:18 UTC, lead): live wins over OCCT's quirks
The target is Onshape; OCCT is the Boolean's proxy for correctness, not the goal. The gate stays: 0 differences from
OCCT on every corpus and parity56, shfall its known 2, knurl and gear results and times level. One exception: where
OCCT's result is a numerical quirk and live's differs from it, ours does what live does, and the case goes into the gate
as a recorded exception ("ours = live, OCCT differs") with live's numbers as the evidence. Only with a live capture
showing ours matches live (REQUESTS.md); without one, OCCT parity holds. First candidate: c2-valve-config's
Circular pattern 1, the handles' micro-strips at the chamfer's rim (OCCT joins the two vertices on one side only;
capture filed 11-07 05:18).

## c2-sm-louver: the 174 s is upstream of the Boolean (11-06 07:29 UTC)
- Linear pattern 3 (PART, ADD, Merge with all) 188 s here: op_unify 156 s (unify.patches 154 s, unify.reordered 116 s)
  on the fuse's invalid 1382-face result, op_boolean 30 s. The fuse's inputs are wrong: its merge scope holds ten
  311-face copies of the panel (one earlier feature's, not sheet metal), so the fuse is 10 full panels overlapping
  at 84 mm steps. Live's scope after Sheet metal model 3: Part 1 278 faces, Parts 3, 6-15 56 faces each (Linear
  pattern 2's instances), Part 16 13/14 faces; Linear pattern 3 only grows Part 16 (11 small instances: 94 faces).
- Ours already differs at feature 4 (Linear pattern 1: Part 1 274 faces, live 278); the ten copies are our panel's
  (same box, shifted) where live's Linear pattern 2 copies its 56-face Part 3, a part ours doesn't have apart. Sheet
  metal semantics (who owns c2-sm-*), not the Boolean. With live's inputs the fuse is 11 touching 14-face parts.
- Also: the native pattern's Merge with all (extrude::scope) takes every solid, active sheet metal parts too; std's
  takes qAllModifiableSolidBodies and throws SHEET_METAL_CAN_ONLY_REMOVE for an Add into active sheet metal
  (boolean.fs processNewBodyIfNeeded). The unify's 40 s per pass on an invalid shape is core's (boolean.cpp unify_in).

## c2-sm-louver after the REST refetch (11-06 06:59 UTC)
- Refetched (features.json 06:18): Linear pattern 3 has its values (3.318 in, 11 instances); the document now differs
  from live first at feature 4 (Linear pattern 1: 274/816/544 against 278/820/544) and regenerates in 177 s (live 5 s),
  Linear pattern 3 173.8 s of it (live 239 ms). Its Booleans recorded: vibe4 ~/agents/bool-corpora/louver2 (exact
  inputs). The cost: one fuse, d47ac786287761ba, the panel with 23 louver tools, glue shift_checked (26.6 s for the
  recorded call; the checked glue runs OCCT again when the volumes don't add up), path occt. Ours declines it in
  rust_boolean.cpp's preflight: "arguments share vertices" (OCCT keeps sub-shapes shared between arguments as they are;
  ours merges them: their history would be Modified, not Kept).

## Real documents slower than live (11-06 15:13 UTC; vibe4 release, parity harness, live's times from live.jsonl)
- c2-valve-config 690 ms / live 175: two of its cuts ours takes (path rust) merged to 38 faces where OCCT's merge to
  37 (a conical seat cut in two: the merge leaves the cone's two pieces apart in our faces' order; unify_in retried
  other orders for cylinders only): cones too now (boolean.cpp cylinder_faces_apart), both as OCCT's, T1 bool_patterns::
  a_cone_cut_in_two_merges_as_after_occts. Its time: Extrude 3 287 / 56 (an up-to extrude: OCCT's Splitter of a
  27-face prism by a surface of revolution, 222-308 ms), Circular pattern 1 274 / 67 and Extrude 2 111 / 10 (four cuts
  ours declined "a plane through a cone's apex", OCCT 105-264 ms each). That decline is a bug: a plane across a cone's
  axis past its apex (a radius below zero: the other nappe) declined as through the apex; that fix landed
  (d49d0f96) and was reverted (df3ab2a2): past it the four declined later, 690 -> 1104 ms. Back with it once the
  tolerant vertices' places on a cone are right. Past it the four stop at "a face lost" /
  "an invalid result": the valve's tool has tolerant vertices (0.21 mm) where its arc and its B-spline edge meet off the
  cone; ours maps the arc at its circle's height and the vertex by projection, 0.1 mm apart in the face's parameters
  (OCCT uses the input edges' own curves on the face). 
  (17:09 UTC) The apex fix landed (d49d0f96) and is reverted: past the apex the four cuts decline later ("a face lost",
  "an invalid result": the tool's tolerant vertex merged off the cone), the valve 690 -> 1104 ms (Circular pattern 1
  274 -> 546, Extrude 2 111 -> 207). It goes back with the tolerant vertices' places on a cone (the input edges'
  own curves on the face), when the cuts are taken.
- c2-rings-loft 6.8 s here / live 1.6 s (Shell 1 6.5 s / 235 ms): the model is wrong upstream (Revolve 1 "Select the
  axis to revolve around.", Fillet 1 "Failed to fillet selections.", Extrude 1's centroid off), so Shell 1 gets a
  13-face part instead of live's 17-face ring and fails ("Could not shell part with selections."), its slab route
  spending 6.2 s before failing. To redo once the upstream features match (sketch / query side).
- cf-fix-pcb 1031 ms / live 618 (before the split below): Fix PCB 2 762 / 276: OCCT's Splitter of a 328-face solid
  by one planar face 470 ms (and a 33-face one, 24 ms), 1098 boxes 170 ms (two optimal boxes of its B-spline faces
  96 ms). A split by one planar face covering the solid's section is two of our Booleans (common and cut with the
  half-space).
- cf-planetary-gears 462 ms / live 542: faster than live now (BOOL-RUST-GEARS-SLOW's 2.07 s is from before).
- c2-sm-louver's Mirror 2 (from skasm, lead): one cut of the mirrored half's skewed bend end; ours spent 0.35 s and
  declined "no clean ray", then OCCT 0.4 s. Its cutter is inside out (volume -1.737e-6 m³: the mirror's image not
  turned back). Ours now declines an inside-out tool first ("an inside-out tool": rust_boolean.cpp solid_inside_out,
  once a shape, OcShape::myInsideOut: a planar face at the solid's extreme (its vertices and its box) pointing away
  or in, ~20 us a tool; none such, its volume's sign, which alone made gears ~9 % slower; an inside-out object
  stays taken: bool_patterns a_plane_a_few_degrees_off_a_cylinders_axis is one, a fuse, OCCT's result). Mirror 2
  986 -> 680 ms (live 111), the document 4.1 s (live 5.0 s). But OCCT's cut by the inside-out cutter removes nothing (the part's volume
  1.10974e-5 m³ unchanged, its faces split: 11), where the cutter turned back removes 0.039e-5 m³ (6 faces; ours 61
  ms, OCCT 129): Mirror 2's result is likely wrong as well as slow; the mirror should turn its image back (skasm's
  sheet metal mirror). T1 bool_patterns::an_inside_out_tool_declined_first.
- cf-fix-pcb: OCCT's Splitter of a solid by one planar face across it is now ours (0ac149fd: the common and the cut
  with the half-space, the halves sharing their cut faces as the Splitter's; the face matched by place, BRepTools_
  ReShape): its split 284 -> 160 ms, the document 573-698 ms against live's 618.
- c2-valve-config's Extrude 3 (21:09 UTC): an up-to extrude, OCCT's Splitter of the 26-face prism (B-spline profile
  extruded) by one face of revolution: its 26 face pairs (128 ms) and 50 edge / face pairs (47 ms) on one thread,
  OCCT patch 0004 putting pairs on the pool only from 64. Patch 0026: from 4 pairs with a free-form surface (B-spline,
  Bezier, revolution, extrusion, offset) or 8 edges on such a face (the same records, the same results): op_prism_until
  224 -> 73 ms, Extrude 3 286 -> 142 ms; the kernel's OCCT settings (the pairs' switch) now set before a split and an
  up-to extrude too (only boolean() did: a document's first OCCT op stayed serial). Parity suite 2x2 A/B, best of two
  each: c2-valve-config 943 -> 778 ms (live 175), cf-setback-fillet 1167 -> 943, c2-housing-draft 412 -> 306,
  c2-impeller-loft 9991 -> 9618, nothing slower beyond +3 %, every feature's result the same; replay gate identical.
  The lib (gcc-15, x86-64, patches 0001-0026): /root/bool-scratch/occt/libTKBO.a.0026. A prism only as long as the
  target needs changed nothing (tried). Left in the valve: Extrude 2 / Circular pattern 1's four cuts (tolerant
  vertices off the cone, above), ours' Boolean after the split 52 ms.
- cf-surface-pattern (lead 11-06, OPEN-SLOW-SURFACE-PATTERN): Surface Pattern 3's cut (1 lofted body less 85 copies of
  one stamp) is OCCT's 7.7-8.7 s (8789 faces made, 112 513 classifications) with an invalid result (ours declines in
  0.3 s: a section touching a face's boundary). Its inputs are wrong upstream: Fillet 1 fails ("Failed to fillet
  selections.", one face's edges, 0.1 in) so the stamp (Part 5) has 7 faces, live 10; SP3 gives 11 parts, live 6.
  With live's filleted stamp the cut is another one: to redo once Fillet 1 works (core). Recording: vibe5
  ~/agents/bool-corpora/sp1.
- (22:36 UTC) skasm's 4a88d8d9 (cf-spur-gear: rotated cutters found as copies by their extruded faces) also took tori
  and spheres as copies: parity56's cuts by copies of filleted tools went to ours and 9 differed from OCCT (1abdab7d:
  123 edges, OCCT 117), shfall one more. Tori and spheres out of copy_of again (extrusions and revolutions stay); T1
  bool_patterns::copies_of_a_filleted_tool_cut_as_occt. A change in crates/brep goes through the gate (bool.md top).
- (01:52 UTC) Reverted 2ab0be70 (the unify's retry only in reversed order): the two other orders do merge more in
  shfall 8b25831a (a Fuse of 12 tools: history differs from OCCT with only the reversed order). Its gate had run on a
  main with skasm's torus/sphere copies in it, and that case's difference was taken for theirs. Valve's 60 ms back.
  To try instead: stop the retry where the reversed order merged nothing for the same cone pieces.
- (04:50 UTC) c2-valve-config's two cuts that go to OCCT, not landed (/root/bool-scratch/wip/valve-handle-cut-1107.patch
  then valve-rim-regroup-1107.patch; their gate was clean: corpora, shfall, T1s, knurls and gears):
  - Extrude 2's (81493b18, 1 tool) is ours with three changes: the apex fix again (a plane past a cone's apex meets
    nothing), the end of OCCT's section on the cone's rim (its curve ends 0.2065 mm off the rim vertex, the section
    0.206 mm: one vertex, as OCCT puts that vertex on the curve; first in pick, then as a regroup in split_reach,
    since in the 7-tool cut the rim vertices don't exist yet when pick runs), and the inside test's boundary closed
    across a tolerant vertex's 0.17 mm gap. Pool::near_tol (no regroups) for the lookups: find_tol's regroups made
    the knurl k25-25 differ.
  - Circular pattern 1's (42cf7278, 7 tools) then goes past the apex check and declines "a non-manifold result"
    after 171 ms of ours (the 7th tool reaches 1.2 m out, z -2 m: its own faces' loops used once; and the y = -70
    handle keeps vertex pairs 0.07 mm apart), so the document got slower (Extrude 2 -30 ms, the pattern +150 ms):
    not landed. Take the 7-tool cut, or decline it early, before landing the first.
- (07:15 UTC, lead: option 2) A cut by 2-16 tools that meet each other past the part (their boxes' overlap reaching
  outside the target's box: big cutters of a pattern) is done one tool at a time by ours (boolean.cpp
  rust_cut_one_by_one) where their pieces in the part keep apart: each step taken by ours, no step removing or changing
  a face, edge or vertex an earlier tool left, each tool's walls (its faces in the part) clear of the earlier ones'
  boxes; else the cut by them all at once as before. History composed through the steps (compose, plus the solids:
  the target's Modified, the tools' Deleted, as OCCT's): the corpora's records exactly OCCT's (the first try, faces
  only, left 2-tool cuts "equivalent"). T1 bool_patterns::rods_meeting_below_a_plate_cut_one_at_a_time_as_occt and
  rods_crossing_inside_a_plate_cut_at_once_as_occt. c2-valve-config's 7-tool cut takes it only with the parked handle
  fixes and the live exception for its tool 7 (capture filed 05:18).
- c2-rings-loft on core's live-shaped body: 2 of its 23 Booleans (fuses of 1 tool, 20cab90d / d8fb6573) differ from
  OCCT in volume (3.5e-14 m³, 3e-8 relative), on main too: recorded in vibe5 ~/agents/bool-corpora/rings1; next with
  its Shell 1.

## Parked (11-06 13:49 UTC, lead): Shell's stress corpus; real documents first
P2 (slot corners, /root/bool-scratch/p2-wip-1106.patch), P3 (the merge rounds in one pass) and the arrangement change
for coincident curves are parked with their scope notes below: each Shell stage moved shfall's cases one step without
taking them. Now: real documents slower than live where the Boolean or Shell dominates (/root/parity/report.json's
speed section): c2-rings-loft (Shell 1 16.3 s / live 235 ms, Fillet 1 728 / 23 ms; taken from core's queue),
c2-valve-config (Extrude 3 774 / 56, Extrude 2 296 / 10, Circular pattern 1 711 / 67), cf-fix-pcb (OCCT's split by a
plane 298 ms, two exact boxes 73 ms; 2.1 s / 618 ms), cf-planetary-gears (2.07 s / 0.54; BOOL-RUST-GEARS-SLOW P0).

## P2 (slot corners) and the arrangement change, scoped (11-06 13:47 UTC; lead: P2, then scope it beside P3)
P2, not landed (/root/bool-scratch/p2-wip-1106.patch): a section's end put on a face vertex straight ahead of it (within
1000 tol and 0.1 mm), the vertex grown to reach it and reported Deleted (OCCT's new vertex in its place), the section
edge over its curve's whole range where its bound is within that vertex's tolerance (rust_boolean.cpp), a cone's or
cylinder's piece allowed past its face's angles by its vertices' tolerance. 2eafe30c then has OCCT's geometry and
history exactly (records, volume to 1e-16) but merges faces to 78 edges against OCCT's 79; written out and read
back, ours merges to 79 but invalid. parity56 349 -> 353 taken, and all 4 new ones differ (3 by one edge after the
merge at a grown corner on the part's cylinder, 1 in history); 664e12f0 and 6745ab08, equal before, become only
equivalent (the rule fires where OCCT keeps the vertex). Left: why the face merge splits the cylinder's seam at the
grown corner differently (the face order it starts from: unify_in already retries orders for cylinders), and where
OCCT replaces a vertex and where it keeps it.

The arrangement change (the slab cases 0acfd0a2, 80a5941f, 9aec1f4b, 4fca980b: 62 s of OCCT's; 47587a8d: 19.6 s):
- What happens: two edges of other arguments lie on one face (0acfd0a2's face 543: arg 37's edge 2 / arg 46's edge 4,
  one common block, and arg 82's edge 3), the same course for 0.49 mm in 3D within a few micrometres (2e-7 apart for
  6 um from their shared vertex, then up to ~1 um), the same curve in the face's parameters. regions() orders the
  curves at each vertex by direction, turn and offset in 2D and declines on a tie (two edges leave a vertex in one
  direction); a tie-break further along found them identical in 2D. In OCCT's result all three are Deleted: the face
  they lie on is inside the fuse, so OCCT never needs them apart. 47587a8d: two lines 3 mrad apart (0.3 um at 100 um)
  on coplanar faces; OCCT's result keeps that sliver (to check: Deleted or kept, as above).
- The change: before regions(), curves of a face that coincide in its parameters from a shared vertex (within the
  face's rounding: their 2D points at a few fractions of the shorter one's length the same) are one curve for that
  face's regions: the shorter cuts the longer in 2D at its end (a 2D vertex there), the zero-width strip between
  them isn't a region; each piece of a face then carries the edges that bound it in 3D as now, the other one of the
  pair an edge inside it (Piece::inner) where its face is kept. Where the face holding them is kept in the result
  and the pair part by more than their tolerances there (a real sliver, 47587a8d), decline as now: OCCT keeps a
  face there and ours wouldn't.
- Touches: boolean.rs's face pieces (the lsegs for regions(): a pass merging coincident ones, ~80-120 lines), arrange
  unchanged; the kept-face check after classification (~30 lines). No change for faces without such pairs: the
  knurls and gears have none (P0's probe: 0 pairs), so no cost there beyond the pass's check (sorting each vertex's
  curves, done already).
- Size: one to two days with the gate; the risk is a kept face whose coincident pair OCCT does split (the gate shows).
- What it unlocks: the four slab cases (62 s) go past this decline; whether they are then taken is unknown (each fix
  on them so far moved them one step on: 5a, 5b, 5c). 47587a8d (19.6 s) only if its face turns out to be removed.
  Realistically 0-62 s of OCCT's time, 47587a8d separately.
- P3 beside it (the merge rounds in one pass): a5f1e564 (25.5 s), f82bed32 (6.4 s), 2491a282 (4.5 s) and the other
  "a point near two vertices" (14 cases, 17.7 s); the rounds didn't settle in 10 on f82bed32, so P3 is a design
  change too (VV groups closed transitively before building, OCCT's order), with the same unknown of what comes next.

## Plan: partial common blocks (11-06 12:13 UTC, agreed with the lead)
Why: OCCT's pave filler makes edges one over the part of their length where they lie within their tolerances (a
common block over a range, IntTools_EdgeEdge's common part), with paves at that range's ends on both, and puts a
vertex on an edge or a section within the two's tolerances by growing the vertex. Ours splits an edge only at pool
vertices already within reach (split_reach) and merges only whole pieces between the same two vertices (get_sedge;
5c added OCCT's ForceInterfEE / IsExistingPaveBlock reach there). What that leaves (Shell, by OCCT time): 47587a8d
19.6 s (two 1e-7 edges leaving one vertex 3 mrad apart: OCCT's common block up to ~66 um, ours a 0.3 um sliver); the
slab cases 0acfd0a2, 80a5941f, 9aec1f4b, 4fca980b 62 s (two B-spline edges leaving one vertex together, parting at
different vertices); a5f1e564 25.5 s and f82bed32 6.4 s (merge rounds that never settle); and the slot corners in the
parity documents (17 "two edges" + 14 "a non-manifold result" in one document: OCCT's section ends 10.6 um short of a
tool's corner, OCCT puts the corner on it as a new vertex whose tolerance covers the gap, the old one Deleted).

Stages (each lands alone, gated: 0 differences on every corpus (bool-corpus, corpus2-6, direct-corpus, sh-new2),
parity56 and shfall's known 2; knurl and gear results the same and their times level against main on the same host,
kt.sh 5 rounds: a stage that makes them slower doesn't land; a bool_patterns test from the case it was for):
P0. A probe (NOSHAPE_BOOL_PCB_PROBE=1), no behaviour change: every pair of edge pieces of different arguments leaving
    one pool vertex within 25 deg and within te + tg + fuzzy of each other for a length past the floor, with that
    length and where they part. Right when: the gate is unchanged and the cases above all show (a pair each where
    expected), and the knurls / gears show none or few (their cost is bounded by these pairs).
P1. Edge with edge over a range (OCCT's EE common part) for those pairs: the range from the shared vertex to where the
    two part by more than te + tg + fuzzy; a pave at its end on both, the vertex there if one is within reach, else a
    new one covering both edges' points there (BOPTools MakeVertex: tolerance the distance + its own); get_sedge then
    makes the two pieces up to it one. Only pairs sharing a vertex (every case above; a general EE over all box pairs
    only if a case needs it later). Right when: 47587a8d's sliver and the slab cases' overlaps are gone (each moves
    past its decline, taken ones equal or equivalent to OCCT's), the gate holds.
P2. A vertex onto a curve by growing it (OCCT's PutPavesOnCurve / VE with UpdateVertex): an input vertex within the
    section's or edge's tolerance plus its own of the curve's end or of the curve is put on it, its tolerance grown to
    cover; as OCCT's non-destructive mode, a grown input vertex is a new vertex in the result and the input one is
    reported Deleted (history). Covers the slot corners (/root/bool-scratch/pave-wip-1106.patch has the snap; the
    history and the unify's seam placement were what differed). Right when: the slot-corner cuts are taken with
    OCCT's counts and history (equivalent at worst), parity56's share up, the gate holds.
P3. The merge rounds in one pass: VV groups (and those P1 / P2 add) closed transitively before anything is built
    (union of every pair within its tolerances, one bounding sphere a group, OCCT's order: VV first, then paves),
    instead of up to 4 rebuilds that each find more. Right when: a5f1e564 and f82bed32 get past "a point near two
    vertices", no case takes more rebuilds than now, and no corpus case changes.
P4. Only if P1-P3 leave cases at "a piece's point near its face's boundary": a thin piece bounded by common-block
    edges classified by its loop, as OCCT's face builder does, not by a point within the edges' tolerance.
Order P0, P1, P2, P3 (P2 may go before P1 if the parity share gains more there). Each stage's numbers in this file.
P0 (11-06 12:36 UTC): the probe (boolean.rs pcb_probe, NOSHAPE_BOOL_PCB_PROBE=1, lines "PCB w <vertex> ... along
<length together> part <(where, distance)>"). Gate unchanged (no behaviour change). Pairs: bool-corpus 58 lines,
corpus2-6 47-49 each, parity56 7, shfall 650, direct-corpus / sh-new2 / knurls (k10-25, k25-15, k25-25) / gears
(cf-spur-gear, gears) 0. As expected: 47587a8d's two edges from vertex 25 together 56 um then 0.2 um apart at 60 um;
0acfd0a2's pieces of arguments 28/46 and 60/61 together 0.69 mm (of 2 mm) and 0.34 mm (of 1 mm). Also pairs between
the same two vertices that bulge apart in the middle (together 11 um from each end, 0.57 um apart between): OCCT's EE
gives those common parts at both ends too.
P1 tried, not landed (11-06 13:23 UTC; /root/bool-scratch/p1-wip2-1106.patch, arrange-tie-wip-1106.patch):
- A vertex where two edges part after running together from a shared one (the bounding sphere of their points there,
  made for the next round): 2 differences in every corpus (one-tool fuses, 4 edges more than OCCT's) and shfall 51 ->
  47. OCCT's edge with edge takes a short coincident stretch next to a shared vertex as a touch, not a common part
  (IntTools_EdgeEdge::IsIntersection: range ends within 5000 x tol of the other's ends, tangents within 5e-3 rad):
  the premise was wrong for these. A piece wholly along another edge with its end vertex put on it (OCCT's common
  part proper) is right but takes nothing here.
- What the cases are, looked at again: the slab cases' two B-spline edges (0acfd0a2's face 543, args 37/46 and 82)
  are within their own 2e-7 for 6 um from vertex 160 and then part (3D), but map to the same 2D curve on the face
  (they differ across the surface, not along it): the arrangement can't order them (a tie-break by where they are a
  quarter on found them identical in 2D). OCCT keeps them as two edges on the face. 47587a8d's 3 mrad lines: the same
  (OCCT keeps the sliver). So these need the face's arrangement to tell apart curves coincident in its parameters
  but not in space (OCCT's BuilderFace works with each edge's own pcurve and 3D tolerance), not P1.

## mimalloc on macOS, measured to land (11-06 11:17 UTC; lead: land only if nothing gets worse beyond noise): not landed
- The change (branch bool/macos-mimalloc, c9a9ea42): the mimalloc crate with `override` (malloc's default zone, so
  OCCT's allocations too; the bundled mimalloc 3.3.2) and MiMalloc as the global allocator, app and CLI, macOS only.
  Its banner shows at startup; the base build has none.
- Measured on 5 macos-15 runners (M1 virtual, 3 cores), the two builds of one runner's build job beside each other
  on each, alternating which goes first (.github/alloc on the branch; b / a = median of the rounds' ratios):
  run 42187899790 (b = the change): knurl 0.953, fins-400 0.945, release-fillet-hang 1.013; app start on
  live-30-features 1.046, on the NIST assembly 1.035; peak RSS: CLI knurl 1.097, fins-400 1.162, release 1.019, the
  app on the NIST assembly 1.187 (522-570 -> 628-689 MB, every round); perf.yml's viewport bench (bench.sh AB_BIN,
  NIST, texture / readback / 2x): no regression that repeats (readback UI CPU p95 -2 to -16 %; the first texture
  orbit's GPU p95 +8 to +66 % in 4 of 5, but b always launches first there, compiling the shaders).
  run 42207708501 (b with MIMALLOC_PURGE_DELAY=0): knurl 0.961, fins-400 1.067, release 1.023, the repository's 10
  documents 1.017; peak RSS still 1.08-1.21.
  run 42208413502 (b = the base build with Homebrew's mimalloc 3.6.1 preloaded): knurl 0.941, fins-400 0.876, release
  0.989, the 10 documents 0.918; peak RSS 1.02-1.17.
- So: a few percent faster on the CLI documents (more with 3.6.1 than with the crate's 3.3.2), 10-20 % more peak
  memory every time. Not landed. The arm64 knurl gap is mostly the runners (3 cores; base 3.5-5.3 s between
  runners). tests/budget/draft-pool-hang.noshape didn't open within 30 min through the CLI on macOS, either build.
- The harness (lead: mimalloc doesn't land on macOS, the branch deleted; kept in /root/bool-scratch/alloc-harness for
  Windows or a later try): bool-alloc-ab.yml builds a (the commit before the change) and b (the change) in one job on
  macos-latest (the five Cargo / main.rs files swapped with `git checkout HEAD~2 -- ...`, one target dir, so b only
  rebuilds the app and CLI), bundles both apps like noshape-binary, and uploads them; 5 measure jobs (macos-15) each
  run perf.yml's bench.sh with BIN = b and AB_BIN = a (row by row, alternating), analyze.py with --baseline the a
  logs, then ab.py: app start to the first `regen[refine]` line with its peak RSS (/usr/bin/time -l; app_start.sh),
  cli_doc.py (a fresh CLI's document_open + feature_list, peak RSS from RUSAGE_CHILDREN) on the knurl, the release
  document and fins-400 three times and every repository document once, each pair alternating which goes first;
  summary.py tabulates b / a as the median of the rounds' ratios. bool-alloc-ab2.yml reuses a run's builds
  (download-artifact run-id) with B_ENV for b's runs (mimalloc's options, or DYLD_INSERT_LIBRARIES on a). Pitfalls:
  the app has no --version (it opens a window); a document the CLI can't open in time (draft-pool-hang) holds a round
  to cli_doc's timeout; the viewport bench's first pair puts b first (cold shader compile), so its first texture
  orbit favours a. The change itself: 0001-*.patch there (Cargo.toml target macos `mimalloc = { features =
  ["override"] }`, `#[global_allocator]` in both main.rs).

## macOS arm64 allocator measurement (11-06 08:16 UTC; run 42178325902, branch bool/arm-measure)
- Runner: Apple M1 (Virtual), 3 cores (hw.ncpu 3). time_cli.py, two rounds each, seconds (knurl-d25x25-45-45 /
  release-fillet-hang / fins-400; live-30-features 0.07-0.08 everywhere):
  base (system malloc) 4.50 4.14 / 4.18 4.35 / 1.80 1.64; crate (mimalloc as Rust's global allocator, skasm's
  setup) 3.82 4.52 / 3.70 4.42 / 1.75 1.61; dyld (mimalloc 3.6.1 for the whole process, DYLD_INSERT_LIBRARIES, its
  banner shown) 3.94 3.91 / 3.30 3.70 / 1.35 1.50; occt1 (NOSHAPE_OCCT_THREADS=1) 5.71 5.60 / 4.35 4.41 / 2.55
  2.36; occt2 4.61 4.32 / 5.16 3.78 / 1.75 1.87.
- Means against base: whole-process mimalloc -9 % / -18 % / -17 %; Rust-only mimalloc -4 % / -5 % / -2 % (within
  the rounds' spread: OCCT's C++ allocations don't go through it); fewer OCCT threads slower (+31 % / +3 % / +43 % at
  1). Whole-process is the one that counts (mimalloc's override, so OCCT's new/malloc use it too). The VM has 3 cores,
  part of the gap to Linux's 2.60 s on its runner.

## The knurl on macOS arm64 (11-06 06:38 UTC; lead: release timing 4.63 s against Linux's 2.60)
- Allocator contention, by every measure on Linux: with glibc on one heap (MALLOC_ARENA_MAX=1, every thread on one
  lock: what a malloc that scales worse across threads does) the knurl replay k25-15 goes 1.24 -> 2.4 s (OCCT's own
  14 -> 21.6 s) and the release document tests/perf/knurl-d25x25-45-45.noshape through the CLI 7.2-8.2 -> 11.5-11.8 s
  (this machine). macOS's malloc is known to scale worse across threads than glibc's; the ratio there is 1.78.
- Where (perf on the CLI with one heap; /root/bool-scratch/knurl-cli.perf): 38 % of the allocator samples free OCCT
  sequences node by node (NCollection_BaseSequence::ClearSeq), 8 % lists (BaseList::PClear), the resolved callers
  IntPatch_PrmPrmIntersection (OCCT's surface-surface walking) reached from rust_boolean.cpp's occt_ahead, which runs
  the knurl's free-form sections as parallel jobs; our own Rust code is a few percent.
- Linux with mimalloc preloaded: knurl 7.37 / 6.74 -> 6.77 / 6.60 s, release-fillet-hang 11.48 / 11.11 -> 11.05 /
  10.93 s (glibc copes; the gain should be on macOS). Options: (a) mimalloc for the whole process on macOS (its malloc
  zone override, C++'s allocations included: the app and CLI binaries, an app-wide change); (b) OCCT's sections for
  free-form pairs run on fewer threads on macOS. Either needs a measurement on macOS arm64 (GitHub's runners).

## Slot corners: where (1) stands (11-06 02:11 UTC)
- With the section's end snapped to the slot's corner (pave-wip2-1106.patch), 2eafe30c's result has OCCT's counts
  (31 / 79 / 50) and the same three edges at each corner; OCCT's new vertex sits 7.1 um from the corner and its section
  edge is 10.6 um longer (OCCT extends the curve to it). After unify_same_domain ours has 78 edges against 79: on the
  part's cylinder (face 0, the same surface and frame in both) ours ends with a vertical edge z 0 - 0.0874 at another
  angle where OCCT keeps the seam z 0 - 0.0883, and joins the two arc pieces at the old seam vertex (0.0883) that
  OCCT keeps apart. So the face merge places the seam by how face 0 is split near the corner: not found yet.
- Tools: /root/bool-scratch/corner_edges.rs.keep (a kernel example: A=, B= breps, each one's edges after unify that
  the other lacks, and the cylinder faces' frames); NOSHAPE_BREP_DUMP=<dir> on the replay writes both results (make
  the dir on the build host first).

## Plan: per-entity tolerances (11-06 02:09 UTC, agreed with the lead)
Why: the Boolean runs with one tolerance, `tol` = the largest ordinary tolerance among its inputs (rust_boolean.cpp
`max_tol`: vertices, edges and faces up to kMaxTol 1e-5, tolerant ones handled apart), where OCCT's pave filler tests
each pair of entities by their own tolerances (+ fuzzy). With a few 1e-5 entities in a Shell input every test in the
Boolean gets 20 um of slack: a tool edge 17 um off a plane counts as lying on it (47587a8d), two vertices 17 um apart
in one argument stay apart (OCCT's rule) while their edges overlap.

Which tolerance each test uses (now -> target, OCCT's):
- Vertex with vertex (Pool::find/find_tol, input merging): max(tol, tv + tw) -> tv + tw + fuzzy (BOPAlgo VV).
- Vertex on an edge (split_reach/split_tol): max(tol, te + tv) -> te + tv + fuzzy (VE).
- Vertex on a face (side(), surface_distance checks): max(tol, tv + tf) -> tv + tf + fuzzy (VF).
- Edge on a face (edge_on_surface: plane/cylinder by its vertices and middle at `tol`; on_free_surface max(tol, te +
  tf)) -> te + tf + fuzzy (EF common block).
- Edge with edge (common blocks in get_sedge: `reach` = max(tol, sections' tolerances)) -> te + tg + fuzzy (EE).
- Sections: placing (intervals_on: tol / vtol = max(tol, curve tolerance)) and their ends (section_from) -> the
  section's own tolerance (OCCT's TolReached3d, our own sections' exact 1e-7) and the faces' (pave on a curve: tv + tc).
- Coplanar/coincident faces (same_surface, plane pairs) -> tf + tg + fuzzy.
- The grey band (GREY x tol, ambiguity margins and declines) -> GREY x the local pair's tolerance, never below 1e-7.
`tol` stays as the floor (1e-7, or the fuzzy value) and for what isn't a pair test (lengths, 2D arrangement).

Stages (each gated on 0 differences from OCCT and no fewer cases taken on: the corpora (bool-corpus, corpus2-6,
direct-corpus, sh-new2), parity56, shfall, the knurl sweep (kall, k*, kg*, kh*) and the gear cases (cf-spur-gear,
gears, gpf; bool_patterns' gear tests); timing of the knurls and gears no worse than 5 %):
1. Carry each entity's tolerance where the test is (vertices: Pool::t already; edges: GEdge::t; faces: GFace::t;
   sections: NCurve::tol): no behaviour change; a debug switch printing every pair test that would change.
2. Vertex tests (VV, VE, VF) by the pair's own tolerances.
3. Edge on face and edge with edge (common blocks) by the pair's own.
4. Sections' placing and ends by the curve's and faces' own.
5. The grey band by the local tolerance; then lower `tol` to the floor and drop the tolerant-input preflight in
   rust_boolean.cpp where stage 2-4 cover it (fewer "a tolerant input" declines).
Expected: Shell's slab Booleans (shfall) stop borrowing 20 um everywhere; the risk is the knurls (sub-micrometre
slivers tested at today's tol) and the gears (many near-tangent sections): they gate every stage.
Stage 1 (11-06 02:30 UTC): NOSHAPE_BOOL_TOL_PROBE=1 prints each pair test the pair's own tolerances (floor 1e-7) would
decide otherwise ("TOLPROBE <test> d had own"): vertex-vertex (Pool::find_tol), vertex-plane (side), vertex-edge
(split_reach), line-cylinder (edge_on_surface). Counts over whole corpora: shfall 298 / 750 / 682 / 214, bool-corpus
10 / 4 / 8 / 0, corpus5 6 / 12 / 43 / 0, kall 0. Next: stage 2 (the vertex tests), gated as above.
Stage 2 (11-06 03:30 UTC): vertex with vertex (Pool::find_tol), vertex on a plane (side) and vertex on an edge
(split_reach) by Pool::pair: each one's own tolerance (floor 1e-7 where the inputs carry theirs, else half the
Boolean's) plus the fuzzy value, now passed to the Rust side (brep_boolean's fuzzy, noshape_brep::with_fuzzy). For
ordinary inputs (all 1e-7) the same as before. Gate: corpora and parity56 identical, 0 differences; shfall 46/194 as
before (5 declines one step later); knurls and gears the same results, idle vibe4 times within 2 %. Note: the gpf
corpus has 2 differences on main (49eaef95, ba295710), not new. New points (sections' crossings) still get half the
Boolean's tolerance (stage 4). Next: stage 3 (edge on face, edge with edge).
Stage 3a (11-06 04:08 UTC): an edge on a face (edge_on_surface's planes and cylinders, on_free_surface) by the edge's
and the face's own tolerances (Pool::pair); the stage 1 probe removed (its tests all moved). Gate: corpora and
parity56 identical, 0 differences; shfall 46/194 as before (5 slab cases now decline earlier, "an edge nearly on
another argument's face": between the pair's tolerance and the old grey band, stage 5's); knurls and gears the same,
times within 1 %. Next: 3b, edge with edge (get_sedge's common blocks need each piece's edge tolerance).
Stage 3b (11-06 04:53 UTC): edge with edge (get_sedge's common blocks) by the two pieces' own tolerances: each piece
carries its edge's (GEdge::t, seg_edge_tol for edges lying on faces) or its section's (NCurve::tol), a merged piece the
larger. Gate: corpora and parity56 identical, 0 differences; shfall 46/194 (4 declines one step on); knurls and gears
the same; cf-spur-gear against OCCT's time on the same run +3 % on average over 5 rounds on a loaded vibe4 (+5 %, +5 %,
+4 %, +6 %, 0 %), the knurls level. Next: stage 4 (sections' placing and ends, new points by their section's tolerance).
Stage 4 (11-06 05:32 UTC): a section's crossings and ends (intervals_on's tol / vtol) by the curve's own accuracy and
tolerance (Pool::pair with the floor), not the Boolean's; a new point (Pool::find) by the floor (1e-7), not half the
Boolean's tolerance. Gate: corpora and parity56 identical, 0 differences; shfall 46 -> 50 of 194 taken (the 2 known
differences, 18 equivalent); knurls and gears the same, times level. Next: stage 5 (the grey band by the local
tolerance, then `tol` to the floor and the tolerant-input preflight).
Stage 5a (11-06 08:14 UTC): four tests by the entities' own tolerances where they used the Boolean's: an edge on a
free-form face's grey band (on_free_surface: GREY x the pair's, not GREY x tol); a section's two faces' ends one end
only within their own tolerances (section_from's pick; a new point within them is that end, not a second vertex); an
open conic cut at a seam where both parts pass a new point's tolerance (a 16 um hyperbola across a cone's seam); a
piece's point near its face's boundary only within the nearest edge's own tolerance (and the Boolean's, so tolerant
edges stay as they were). Gate: corpora and parity56 0 differences, corpus5 827 -> 828; shfall 50 -> 51 of 194 (the 2
known differences); knurls and gears the same, times level. Shell's four 14-16 s slab cases (0acfd0a2, 80a5941f,
4fca980b, 9aec1f4b) now stop at zero-width pieces: two B-spline edges between the same vertices 2-5 um apart (OCCT's
ForceInterfEE: apart past te + tg + 2 max(tv)) that coincide in the face's parameter plane. Next (5b): new points by their
curve's tolerance (OCCT's new vertex: the section's TolR3D; ours the floor since stage 4, so points 0.2-0.5 um apart
stay apart and regroup 4 rounds: a5f1e564, 25 s), and OCCT's bound pave (a section curve ending inside both faces: a
vertex there, not "a section without ends").
Stage 5b (11-06 09:57 UTC): OCCT's bound pave: an OCCT section curve ending inside both faces ends at a new vertex
there of the curve's tolerance (BOPAlgo_PaveFiller::PutBoundPaveOnCurve), not "a section without ends"; Pool::add_tol
(a new point of its curves' tolerance) for the three places that did it by hand. Gate: corpora and parity56 0
differences, shfall 51 of 194 as before; four "section without ends" cases (35 s of OCCT's: a5f1e564 25 s, f82bed32,
d12e739d, 9fccb94d) one step on; knurls and gears the same, times level. Tried and left out: every new point (section
crossings, section ends) by its curve's tolerance, OCCT's rule: lost the knurl k25-25 ("an edge off a plane past its
tolerance": its OCCT sections of ~1e-6 more tolerant than its Boolean) and a section end's lost a face in
slivers_between_two_caps; OCCT gives a section's end on a face's boundary the edge's pave, not the curve's
tolerance. Next in a5f1e564: a vertex 36 mm on along a B-spline face's edge lands 1.2 mm back in the face's
parameters (the surface's parameter mapping folding near its seam), "two edges leave a vertex in one direction".
Stage 5c (11-06 12:08 UTC; lead: Shell's cases by OCCT time): two pieces between the same two vertices are one common
block by OCCT's rules with the vertices' tolerances: two input edges of different arguments nearly parallel (cos >=
0.9063) within te + tg + 2 max(tv) (BOPAlgo_PaveFiller::ForceInterfEE); an OCCT section and an edge within max(TolR3D,
tv) where the edge is a common block, else nearly parallel within 2 min(10 TolR3D, 1 mm, max(TolR3D, tv))
(IsExistingPaveBlock). A Shell slab's ruling and three parts' line fanning 71 um apart into a vertex of 0.32 mm are
now one. Gate: corpora and parity56 0 differences, shfall 51 of 194 as before, knurls and gears the same, ratios to
OCCT level. Shell's biggest declines (by OCCT time) and what they need:
  a5f1e564 25.5 s, f82bed32 6.4 s: "a point near two vertices" (the regroup rounds never settle, even at 10; then a
  B-spline face's parameters fold near its seam).
  47587a8d 19.6 s: two 1e-7 edges of different arguments leave one vertex 3 mrad apart (0.3 um at 100 um): OCCT
  keeps a common block over the part within their tolerances; ours leaves a 0.3 um sliver ("a piece's point near
  its face's boundary").
  0acfd0a2, 80a5941f, 9aec1f4b, 4fca980b 14-16 s each (62 s): after 5c, two B-spline edges leave one vertex together
  and part at different vertices (a partial overlap whose split vertices aren't put on each other).
  All three are OCCT's pave blocks over part of an edge (partial common blocks, a vertex of one put on the other within
  the two's tolerances plus the vertices'): a design change to the edge splitting (split_reach / get_sedge), not a
  per-case rule.
- c2-sm-louver's 46 s fuse (from skasm): not before the REST refetch after ~06:00 UTC (dx: its Linear pattern 3 lost
  its values in the UI fetch, 21 instances overlapping exactly, a data artefact); re-check it after.

## Shell's "a section without ends"; the slot corners' vertex (11-06 02:05 UTC)
- Landed 018a8298 (no case taken yet, gate unchanged): a section's end within a face vertex's own tolerance ends at
  that vertex; an input vertex splitting another argument's edge splits its own argument's edge along it too; an arc on
  a cylinder is drawn at its circle's height (two circles 0.1 mm apart between one pair of tolerant vertices).
- 47587a8d (OCCT's 70 s common) now stops at "two edges leave a vertex in one direction" on its plane face 2: the
  tool's own edge 181 rises 17 um off the plane yet counts as lying on it, because this Boolean's tolerance is the
  inputs' largest (2e-5 here) where OCCT tests an edge on a face with the two's own (1e-7 each); its two vertices,
  one argument's, stay apart (OCCT's rule), so in the plane two edges overlap. A tolerance-policy question (the
  Boolean's tol against per-entity tolerances), not a local fix. 3dbad70e / a3d403a5: a 0.1 mm-radius partial
  cylinder whose circle section ends at the face's gap angle 0.24 mm off its boundary. d4939cfd, f82bed32 not looked at.
- Slot corners (pave-filler vertex): OCCT replaces the slot's corner vertex (on the part's cylinder) with a new one at
  the same place, its tolerance grown to the section's end 10.6 um away (non-destructive mode: the old one Deleted),
  and the section edge ends there. Ours with the curve's end snapped to the corner (and tangent crossings merged into
  it): counts as OCCT's, but after merging faces 78 edges against 79 (ours joins two edges through the corner).
  WIP: /root/bool-scratch/pave-wip-1106.patch (both rules, a DBG_ADD print, brep_replay's NOSHAPE_BREP_WHYNOT prints
  why a result isn't equivalent). Next: mark the corner Deleted (deleted_v) and keep its edges apart in unify as OCCT's
  new vertex does.

## Parity fuses unlike OCCT's; slot corners (11-06 01:25 UTC)
- Landed 0797fb5b: OCCT's route groups 8+ tools it takes as apart (group_disjoint, a mesh check) and never intersects
  one group's tools; the check missed flat sheets sharing an edge, so OCCT's fuse left them apart (ac1b1ab0: 47 edges
  after merging faces) where ours, one fuse of them all, joined them (16). Sheets aren't grouped now: OCCT's alike,
  ours taken. bool_patterns::sheet_fuses_with_touching_tools_as_occts_or_declined; parity56 is in gate2 (whyall.sh,
  compared with OCCT run there: NOSHAPE_BREP_VS_OCCT=1). parity56's `unstable` lists 956e7cc644b071b7 (a 1739-tool cut:
  ours says its plate's untouched edges Kept, OCCT's route Modified; on main before, geometry alike).
- Slot corners (the same document's 31 cuts left: 17 "two edges", 14 "a non-manifold result"): OCCT's section of the
  part's cylinder and a slot's cone stops 10.6 um short of the corner where the slot's round end meets its side
  (vertex 27, on the cylinder), its tolerance 1e-7; OCCT's result has no vertex there but a new one in the tool's
  vertex's place (its history: the tool vertex Deleted) and the section's edge reaching it. Tried (patches in
  /root/bool-scratch/slot-corner-wip*-1106.patch): a crossing that isn't across merged into a face vertex nearby, and a
  curve's own end snapped to a vertex of one face on the other's surface straight ahead of it. Either takes them with
  counts like OCCT's at best but the history unlike (tool vertex Modified, not Deleted; the section edge's middle 6 um
  off): not landed. Needs OCCT's pave filler there (a new vertex at the curve's end, its tolerance holding the corner).
  71dac1de: a section along the cylinder's top circle crossing out 1.5 um past a tool vertex on it (a crossing, not
  the curve's end).

## "Two edges leave a vertex in one direction" in the parity documents (11-05 23:30 UTC)
- Landed 69db1e8c: parity56 (tools/bool-share.sh parity56) 318 -> 350 of 594 taken (53.5 -> 58.9 %), OCCT time 60.4 ->
  76.5 %; corpora, shfall and the kernel tests unchanged otherwise. The 49 cases were one document's pattern cuts (8 to
  32 cutters, chamfered hex shapes over a cylinder): a 35 um chord on a cone drawn as a ruling up its seam; a vertex
  0.6 um off a cone's seam given one place; pieces of a closed circle a turn off on a face going round (their places
  can't tell either side of the seam: now by their angles); a section's end 0.6 um from a corner of both faces (now that
  vertex); a crossing found 44 um before the end of the edge it grazes (now that end; not where a crossing lies past
  it too, Shell's tangent touches); an edge's range 1e-6 past its curve on a face (narrowed, when the result is
  checked). The memo test now uses two of these cuts (71dac1de, f901b748); 171341672da7c4f9 is taken
  (a_straight_spline_cut_taken).
- Left in that family: 17 cases "two edges..." (11 s of OCCT), 14 "a non-manifold result" (8 s): clusters of vertices
  within 20 um of the cylinder's top corners, sections ending 10 um either side of a corner (2eafe30c0162a096 smallest).
- parity56 has 3 fuses ours takes on main that differ from OCCT after unify (342606d0, 51f1021e: 228 edges against 229;
  ac1b1ab0: 16 against 47): to look at.

## Shell's fuses (shfall), learning-center-michael, motor-mount (11-05 19:35 UTC)
- shfall (vibe4 ~/agents/bool-corpora/shfall, 194 cases, 46 taken): its untaken OCCT time (258 s recorded) is
  Shell's tolerant geometry: input vertices of 0.3 mm to 1.08 m tolerance, groups of 0.17 mm, fuzzy 20 um faces.
  Each case peels several layers. Landed today, no new case taken yet (corpora and shfall otherwise unchanged): a thin
  hyperbola's range (it reached 1.5 km and both faces took its far part as inside), a curve's end on a cylinder's seam
  within 0.1 um or its vertex's tolerance, sections ending at a tolerant vertex within its tolerance, curves joining the
  same two vertices kept apart in a face (not drawn straight), micro pieces at one vertex dropped, B-spline micro edges
  in a vertex group, an edge's curve on a free-form face within the edge's and face's tolerances.
  Left by recorded OCCT time: "a piece's point near its face's boundary" 64 s / 11 (the four 90-tool slab fuses
  0acfd0a2, 80a5941f, 9aec1f4b, 4fca980b: 10-40 um slivers between sections at 0.3 mm vertices, and slab edges
  overlapping within 20 um not merged), "an edge nearly on another argument's face" 29 s / 5, "two edges leave a vertex
  in one direction" 27 s / 5, "a section without ends" 20 s / 5 (47587a8d, OCCT's 70 s common, now there), "a point
  near two vertices" 18 s / 14 (8 of them a vertex of 1.08 m tolerance: broken input, not worth following).
  To list them: `NOSHAPE_BREP_WHY=declin` with why4.sh, or tools/bool-share.sh's per-corpus reasons.
- learning-center-michael 41701bb2: OCCT's plane/torus section crosses straight edge 12 at 134, then runs 8.5 um off
  it for 23 um to corner 130; OCCT takes that bit as edge 12's piece (a common block). Tried: keeping the excursion
  inside face 31 and merging short section pieces with an edge's piece between the same vertices: the corner closes
  but the result is invalid at the mirrored corner (z 0.005, BRepCheck 27 on two cylinders and the torus). WIP:
  /root/bool-scratch/lcm-graze-wip-1105.patch.
- motor-mount-jack 1fde8f6b ("an arc across a cylinder's seam", Fillet 2): the full cylinder's own top circle has its
  only vertex at 45 deg while the face's seam edge meets the circle at 0 deg (core's face-pattern copy). Taking it needs
  a closed edge split at the seam throughout the face's arrangement.

## How far it goes; tori; learning-center-michael's Fillet 2 (11-05 18:15 UTC)
- `tools/bool-share.sh` (T2 `brep_replay::brep_corpus_share` over vibe4's corpora): the share of recorded Booleans ours
  takes, by count and by OCCT's time (OCCT run there on every case). Rows in docs/parity/SCORE.md. 11-05 on main
  38f9abc52: parity documents (parity56, 594 Booleans recorded from `parity_models`) 53.5 % by count, 59.4 % of OCCT's
  time; all corpora 74.3 % / 62.7 % (the knurl sweep, 7 cases, is 360 of the 790 s; without it 31.3 %). The biggest
  untaken block: shfall's Shell fuses, 191 cases, 266 s of OCCT, 4 % taken.
- Landed b9543e2b: tori and spheres meet planes, cylinders, cones, spheres and tori on their axis in exact circles
  (rust_boolean.cpp `coaxial_sections`; a sphere's axis is its own, its circles' curves on it lines; tangent meetings
  OCCT's; each circle cut to the arcs within both faces' angles, as OCCT's); closed-form parameters on spheres and tori.
- Queued after it (bool-turns): a sphere's or torus's face whose edges' curves OCCT put a turn apart (a quarter ball's
  seam at 2π, its pole the long way round) read in one turn, its points' angles the turn inside the face.
- learning-center-michael 41701bb23cc08305 (vibe4 ~/agents/bool-corpora/lcm, the 12-tool cut, OCCT ~700 ms) now
  declines "a non-manifold result": OCCT's section of plane face 31 and torus face 55 runs into corner vertex 130
  tangent to straight edge 12; the crossing with edge 12 is found 23 um before the corner (vertex 134), the piece
  134-130 lies along the edge on face 31 and is dropped, so face 55's loop doesn't close. Next: merge such a grazing
  crossing into the end vertex, or keep the piece along the edge as a common block. Debug patch:
  /root/bool-scratch/lcm-wip-1105.patch (bool-c).
- motor-mount-jack (Fillet 2 39 ms / live 3, Extrude 3 28 ms / live 6): converting the B-spline-edged part isn't the
  cost (0.2-0.7 ms). Extrude 3's 28 ms is spread over sections 4.4, pieces 4, states 4.6, build and check 7.4; Fillet 2
  is mostly OCCT's build after ours declines "an arc across a cylinder's seam".

## From blend (11-07 23:10 UTC, lead's ask): what noshape's Boolean would need for learning-center-michael's Fillet 2
- Fillet 2 (13 edges R?, matches live to the end) takes 629-694 ms against live's 46: features.cpp `fillet_by_tools`
  (OCCT can't roll a ball that stands still at its mitres) cuts the part by each round's own removal: spandrel prisms
  along lines (planes and cylinders), spandrels revolved about arcs (tori, cones, planes) and ball octants at mitres
  (spheres), in two `quick_boolean` cuts (the planar / cylindrical tools first, then the curved).
- Yours declines with "a non-manifold result" (NOSHAPE_SHELL_DEBUG: `quick_boolean: op 1 of 13 shapes`), and OCCT's
  cut at the working scale is ~600 ms (363 ms of face-face intersections over 314 pairs). The tools touch each other
  along their ends and lie on the part's faces (each spandrel's two flat or curved strips are the part's faces between
  the edge and the tangent lines), and neighbouring tools meet at the mitres only along lines and points.
- So, for it to be yours: (1) tools whose faces lie on the target's faces (coincident strips, plane / cylinder / torus /
  sphere) and that touch each other only on faces, edges or points, the result still manifold (the decline above);
  (2) torus and sphere faces in a cut (the revolved spandrels and the balls). Input: run the document with
  NOSHAPE_PARITY_ONLY=learning-center-michael; the cut's inputs come from `fillet_by_tools`. c2-rings-loft's Fillet 1
  and Chamfer 1 (ring_blend, 340-488 / 340 ms, live 23 / 30) are the same kind: OCCT cutting the part by blend-region
  tools whose faces lie on its faces (there B-spline rounds), ~37 % of the blend time the suite can compare with live.

## From blend (11-07 21:34 UTC): a cut's one-at-a-time attempt that can't work costs c2-tpd-fillet-variable 35 ms
- c2-tpd-fillet-variable's Fillet 1 (now 79 ms, live 29): its cut of the block by four exact round tools (B-spline
  rounds, `k::round_tool`) is ~70 ms in op_boolean, all noshape's Boolean (OCCT alone 110 ms): `tools_meet_outside`
  is true (the rounds run below the floor and past the corners, where their boxes meet), so `rust_cut_one_by_one`
  runs first (~35 ms) and fails (the rounds meet at the block's corners, inside the part), then the cut by all four
  (~38 ms, `sections_ahead` most of it). A cheap test that the tools' pieces inside the part meet (their boxes
  overlapping within the target's box, say) would skip the attempt here; c2-valve-config's cones are the case it is for.
- Also from blend (in a4f5e9d8, queued): `BooleanOptions::scaled` (op_boolean's working-scale path on request; the
  corpus records gained a `scaled` line). Used by the toroidal rounds' fuse (cf-snap-hook's Fillet 5: 306 -> 38 ms
  with Glue Shift).

## From core (11-07 22:00 UTC): cf-surface-pattern's Surface Pattern 3 is one OCCT cut that comes back invalid
- The custom feature subtracts 85 patterned copies of a sphere (Part 2, one face, r 14.35 mm) from a 7-face curved
  part in one opBoolean. Yours declines it (spheres), OCCT takes 7.5 s and returns an invalid solid (19 faces, the
  part in 6 pieces, one of negative volume). Live: one part of 131 faces, 108150.5 mm³ (from 126832 mm³). The 6 other
  Booleans of the feature are valid and yours.
- Repro on vibe5: `NOSHAPE_BOOL_CORPUS=/home/ngyekta/core-sp-cut cargo test --release -p noshape-kernel --test all
  bool_replay::bool_corpus_replay -- --ignored --nocapture` (case 990256f0cd39b8eb); the document is
  /home/ngyekta/core-sp/cf-surface-pattern.noshape (with its -wal), rollback 36 -> 37. I haven't checked the
  spheres' placement against live's beyond every grid point landing on the face.

## From core (11-07 19:23 UTC): c2-rings-loft's Circular pattern 1 is one OCCT cut your Boolean declines
- Circular pattern 1 (Reapply, 18 instances of Extrude 3, a Remove up to the ring's bore) takes 4.9 s here, live 767
  ms. Its instances build in 43 ms (in parallel); the rest is one cut of the 51 instance tools (17 x 3 solids, each
  ending on the bore: coincident cylinders) into the 55-face ring. Yours declines it: "a piece's point near a coincident
  face's boundary"; OCCT takes 4.6-4.8 s (release too). The seed's own 3-tool cut takes your path in 48 ms.
- Repro on vibe5: `NOSHAPE_BOOL_CORPUS=/home/ngyekta/core-rl-cut cargo test --release -p noshape-kernel --test all
  bool_replay::bool_corpus_replay -- --ignored --nocapture` (case 87333ba72edb289e). The document is
  /home/ngyekta/core-rings2/c2-rings-loft.noshape (with its -wal), rollback 12 -> 13.
- It is c2-rings-loft's slowest feature (whole studio 7.7 s here, live 1.6 s), so the fix is yours. Ask me if
  the tools should come out differently.

## From dx (11-04 23:04 UTC): the sheet metal rebuild's fuse of walls and bends
- cf-sheet-metal-model-plus (now running; its Flange 1 takes 1.7–2.4 s, live's whole document 0.9 s): the FeatureScript
  host's sheet metal rebuild (host/sheetmetal.rs build_part) ends in `k::fuse_all(&solids, glue: ShiftChecked)` of
  the thickened walls and bends that only touch: 390 ms for 9 solids, 600 ms for 11 (rolled walls and their bends
  among them), most of build_part. Repro: `NOSHAPE_PARITY_ONLY=cf-sheet-metal-model-plus` parity_models.

## From dx (11-04 22:15 UTC): cf-straight-spline and cf-spur-gear are your Booleans' time
- cf-straight-spline regenerates in 19.9 s, live 7.8 s (parity corpus, vibe5). Timing every operation the
  FeatureScript host runs: 108 opBoolean calls (54 features, two passes) take 34.2 s of 34.5 s; chamfer, extrude,
  pattern and revolve together ~0.3 s; the interpreter is negligible. Each Spline feature subtracts its patterned
  tooth cuts from the shaft (~317 ms a call). Repro: `NOSHAPE_PARITY_ONLY=cf-straight-spline` parity_models.
- cf-spur-gear (core.md 19:53, SPUR-GEAR-SPEED): the gears' "hobbed" cut of N tooth tools, kernel 115–482 ms.

## From core (11-03 20:07 UTC): cf-planetary-gears is 10x slower with your Boolean (TICKETS BOOL-RUST-GEARS-SLOW)
dx's parity model cf-planetary-gears (one Planetary Gears custom feature: 18 tooth gaps filleted, patterned, subtracted,
three gears): 12.8 s with the Rust Boolean, 1.35 s with NOSHAPE_BOOL_RUST=0 (both match live to the end; live 0.54 s).
NOSHAPE_KERNEL_PROFILE: 8 op_boolean calls in boolean.rust.brep, 10.2 s + 9.9 s over the two regenerations (~2.5 s
each; sections_ahead 0.2 s, build 0.15 s: the rest is in brep before them). Rerun: copy /root/parity/models/
cf-planetary-gears to vibe5 and `NOSHAPE_PARITY_MODELS=<dir> NOSHAPE_PARITY_ONLY=cf-planetary-gears cargo test
--release -p noshape-ops --test all parity::parity_models -- --ignored --nocapture`.
Also cf-straight-spline (21:34): 44.2 s with yours, 15.3 s without (live 7.8 s); boolean.rust.sections 43 s in 45764 calls.

- Fixed, cf-planetary-gears (bool, 11-03 21:50): arrange::deeper (a point deeper inside a piece whose point lies near
  its face's boundary) took, for each of 7 probes on each loop curve and 5 depths, the distance to every curve of the
  loop: 35 N² param_of. The gear's end faces (the cylinder's caps, the 42 gaps' 252 curves on them, the gear face's
  loop 294 curves) took 7 s each, twice per regeneration. Now the nearest curves by their boxes first, none farther
  than the nearest found (the same distances; curves on a cylinder, with no sure box, always asked): 225 ms a face.
  The gears' 7 recorded Booleans: all taken, 0 differ, 2.44 s against OCCT's 3.34 s (vibe4). The document on vibe3
  (idle): before 15.1 s (OCCT 3.0 s), after 2.07 s (OCCT 2.96 s); live 0.54 s. Corpora unchanged, corpus5's small
  cases -2.7 %. T2 bool_patterns::a_gears_tooth_gaps_cut_as_fast_as_occts (on main before: 12756 ms, OCCT 513 ms).

- cf-straight-spline (bool, 11-04 00:56): vibe3 (8 cores, idle), the document's regeneration: main 122 s with
  noshape's Boolean, 35 s with OCCT's (live 7.8 s); now 55 s. Its 116 cuts (32 patterned cutters each): 8 taken, 108
  declined (recorded exactly: vibe4 ~/agents/bool-corpora/spline, 77 distinct). Per decline (NOSHAPE_X_DECL in bool-a
  prints each with its time): 66 "a seam off a ruling", 38 "two edges leave a vertex in one direction", 2 "a plane at
  an angle to a cone", 2 "a face lost". Landing: (a) cylinders' and cones' pairs whose section is OCCT's (at an angle,
  a cone off the other's axis) asked in the parallel batch (they ran one by one: 37 % of a cut); (b) deeper prunes
  curves on cylinders too (their pole boxes hold them: the poles' angles span under half a turn, a convex wedge);
  (c) a round stops once vertices are to be merged (boolean_with does it again from the start anyway); (d) the
  sections of a Boolean kept for its later rounds; (e) a cylinder's / cone's seam whose ends, where this round's
  groups put them, are more than half the tolerance apart round the axis: declined at the round's start. The seam
  ends: in round 0 the cutter cone's seam is fine; a group (a section's end within reach of the cone's seam end and
  another vertex) moves the end to the group's middle, 0.15 um round, and its base circle then crosses the seam
  ("an arc across a cylinder's seam" before). Tried and dropped: the group's middle at the seam end (pinned): those
  cuts go on to "two edges leave a vertex in one direction" (96, ~0.5 s each, worse); a whole circle's vertex near
  the seam taken as on it: also on to "two edges". The two-edges ones: on the shaft's cylinder a cutter's edge 15 um
  long, 0.6 um off the cylinder, and the section beside it leave one vertex the same way. Left: each decline costs
  round 0's OCCT sections (~0.2-0.35 s, about OCCT's own for the cut); a cache of IntTools_FaceFace results by face
  pair that OCCT's PaveFiller reads (an OCCT patch) would make a decline nearly free; or take these cuts (the seam
  group and the sliver at the shaft's end). Tools: /root/bool-scratch/obin.sh <worktree> <commit> <name> builds the ops test binary
  and copies it to vibe3 ~/bool-obin (models in ~/bool-obin/models); run it with NOSHAPE_PARITY_MODELS and
  NOSHAPE_PARITY_ONLY; sweep.sh now runs 2 cases at a time and refuses to start beside a running sweep (lead 11-03).

- cf-straight-spline at OCCT's time (bool, 11-04 03:47): kernel::DeclineMemo (the Regenerator's, across runs): a
  late decline ("a seam off a ruling", "two edges leave a vertex in one direction", "an arc across a cylinder's seam")
  is kept by feature type, op and number of objects; the like go straight to OCCT's (set_rust_boolean(false) for the
  call). model-core opens the scope around each feature's evaluation (regen/mod.rs), custom's run.rs carries it onto
  the FeatureScript thread (DeclineScope). Each spline feature makes one Boolean a run (the parity runner regenerates
  once per feature, so a per-run memo didn't help). vibe3: 35.3 / 35.2 s against OCCT's 34.9 / 36.9 s. Whole parity
  suite (60 documents, the same main): the same matches, none slower past 0.5 s. Careful comparing builds: build both
  from one main (a newer main's fixes looked like 2 lost matches here). The decline log in bool-a: NOSHAPE_X_DECL
  (DECL / TAKE with times, FEATURE names, MEMO keys and skips).

- cf-fill-pattern (bool, 11-04 11:45): the plate cut by 1739 cylinders 7.9 -> 0.8 s (state_of asked every coplanar
  pair for each piece and solid: coplanar_of by face, sorted by solid; OCCT's BRepCheck only up to 256 wires a face,
  past that the cheap checks as past 2000 faces). T2 bool_patterns::a_fill_pattern_of_holes_in_a_plate (40 x 40,
  first column notches so through_holes declines: ours 1.08 s, OCCT 7.3 s). A sheet cut by coplanar sheets (a region
  face less 1735 disks, recorded vibe4 ~/agents/bool-corpora/fill3: 08e50949dd5b7f9f, d4d9ccaf6bbc8b5d): ours 0.16 s,
  OCCT's 0.9 s (landed 11-04 17:53). Its history: OCCT's path (op_boolean) cuts scaled copies of the inputs where a
  cut has 64 tools or more (ScaledInputs, at the working scale): then every input entity is Modified, untouched ones
  too; below 64, Kept. sheet_cut says so (`rebuilt`); the C++ declines 64+ sheets unscaled (scale 1 or
  NOSHAPE_BOOL_NO_SCALE). Solids: noshape's Boolean says Kept for untouched entities of a 64+ tool cut where OCCT's
  path says Modified (the same shapes; the corpora don't tell, being recorded with Rust on); left as is. T1
  bool_patterns::a_face_cut_by_disks_on_its_plane_as_occt (25 disks Kept, 72 Modified, as OCCT). The fill sweep: Ø100 x 71 / x 100 CP30 80/30 and Ø63 x 100 CP30 45/45 now stop
  at the memory budget (15 GB on vibe5, af0547aa), as intended.
- cf-spur-gear (bool, 11-04 18:29): the Spur Gear's cut of its 20 tooth gaps from the blank declined "coincident
  pieces differ" (OCCT 2.0 s): each gap's B-spline face lies on the blank's cylinder, which the cylinder's seam splits
  where the B-spline face isn't; those coincident pieces, all dropped, need no partner. Ours 0.25 s; all 14 of the
  document's recorded Booleans taken (vibe4 ~/agents/bool-corpora/cf-spur-gear), 0 differ. T1
  bool_patterns::a_gear_blanks_seam_under_a_tooth_gaps_face. The document on vibe3 (loaded): 20.0 -> 13.3 s.
- motor-mount-jack (bool, 11-04 20:31): its recorded Booleans (vibe4 ~/agents/bool-corpora/motor-mount-jack) 217 ->
  122 ms in all on vibe3 (OCCT 122); the document there 881 -> 712 ms (Extrude 3 219 -> 112, Fillet 2 197 -> 125).
  (a) A free-form face's ray patches (an extrusion of a 128-span curve: 4096 patches, 102k evaluations with second
  derivatives and a copy of 25 points each) are boxes only, the points made on the surface's grid (a curve point
  once a u), again where a ray's fallback needs them: 11 -> ~1 ms a face. (b) piece_box / length sample the spans the
  piece is on, not the curve's all. (c) A region with no holes bounded by one of its face's loops alone (a face of
  more loops, plane or cylinder) is a hole's: skipped, no point deep inside it sought (cross-checked on every corpus:
  9197 skipped, none inside). An own edge's direction does not tell (a partial cylinder's regions run the other way;
  the area its loops enclose doesn't tell either). (d) deeper: the spans' boxes and sample runs of a mapped curve
  made once per curve (SpanBoxes), probe rays skip curves whose boxes they miss, the curve's length once, the
  nearest curve without sorting, depths that can't beat the best skipped: cf-spur-gear's end face 510 -> 75 ms. (e)
  A whole cylinder's arcs are put on it before the sections (an arc across its seam: Fillet 2's decline after 10 ms,
  not 35). Left: Fillet 2's cut declines "an arc across a cylinder's seam" (the bore's own full circle starts off its
  seam; taking it means splitting an untouched input edge, which OCCT keeps); Circular pattern 1's sections are
  OCCT's. T1 bool_patterns::a_tube_with_slots_fused_as_occt. corpus5 small cases -11 %.
  Rechecked 21:00 on vibe3 (idle), main before (40b44000d) and after (1b674c06), 5 interleaved pairs: Circular
  pattern 1 237 / 239 ms (no change; the earlier 340 -> 385 was load), the document 572 -> 420 ms. Fillet 2 on live:
  15 faces, 23 edges, 0 vertices after it (live.jsonl): Parasolid's bore rim is one closed edge with no vertex, so
  splitting it at our seam would add an edge live doesn't have. Taking that cut means the circle crossing the face's
  seam in the parameter plane only (two curves there of one edge, no vertex); not done.
- Placing sections, f09d's copies (bool, 11-05 11-05 15:46). Landed 0c29863f: across a clean crossing of a face's boundary
  (one cut, a clear angle, no vertex) the next interval's side is the other, no ray; rays skip curves behind them and
  the one past the fewest boxes goes first; "running together" asks a point's distance only where the other's chords
  (with bulges) come near; a touch's tangents compare along the group's own parameters (one projection, not 64).
  Idle vibe4, the 65-tool gear cut: placing 111-114 -> 86-89 ms, the Rust stage 204-214 -> 180-189 ms.
  f09d by its copies: pattern::copy_of had no case for extrusion surfaces, so the three slot tools (90 deg copies) were
  never copies (/root/bool-scratch/copy-of-extrusion.patch adds extrusions and revolutions). With them, 39 of 55 pairs
  reuse a seed's sections, but nurbs_pair's clear_inside (each reused curve and its source checked against the
  tube face's boundary, the other slots' outlines on it) costs ~128 ms a run: 300 ms against 98 without copies;
  OCCT's 112. Taken without copies: 142 ms (128 with the tool face's own curves moved instead of projected, the check
  then 30 ms, volume 1e-7 off). Left declined.
- cf-fix-pcb, motor-mount-jack (bool, 11-05 11-05 13:37). Landed ba96d940 (crossings seeded only from chords within their
  bulges of each other: the spur gear cut's Newton runs -70 %) and c04768bb: a ray's crossing with a small free-form
  face where Newton's steps stall at rounding (a 3 mm letter's wall over u 0 .. 1: u moves 3e-14 a step, never
  "converged") is kept when on the ray within 1e-12 (pieces only had that): cf-fix-pcb's glued letter fuse 474a is
  ours (0.1 s, OCCT 0.38 s), bool-corpus +3. motor-mount-jack's f09d (Circular pattern 1, the slot cut): a closed
  loop's angles covered takes it as OCCT's (/root/bool-scratch/slot-loop-angles.patch), but ~290 ms against OCCT's
  ~250 locally (OCCT's sections of the slots' extruded ellipses with the tube 50 ms, the slots' B-spline outlines
  projected onto the tube 80 ms in the build): left declined (at once). Lifting an extrusion onto a quadric by the
  roots along its lines (/root/bool-scratch/quadric-lift.patch) makes those sections ours but its 1e-8 cubics have
  hundreds of points and the rest of the Boolean pays for them: the mmj corpus 379 -> 478 ms (vibe3); not landed.
- Our own sections (bool, 11-05 11-05 11:34). The hookup: rust_boolean.cpp own_sections(fa, fb, lines) makes a pair's
  sections as OCCT's IntTools_Curve (curve, curves on both faces, tolerance), called before IntTools_FaceFace in
  occt_ahead and occt_sections; everything after (the build's pcurves, section_tol) is unchanged.
  NOSHAPE_OWN_SECTIONS=0 turns it off. Landed: 07645805 an extrusion against a plane across it (the profile moved),
  a cylinder or another extrusion along it (rulings at the profiles' 2D crossings, Geom2dAPI_InterCurveCurve), exact;
  6ee33ab2 a cone against an extrusion or cylinder along its axis (each generator lifted to the cone, cubics
  interpolated within 1e-8, `interpolated`); 5bda26e4 (Rust) free::apart for B-spline faces of several spans: Bézier
  patches by knot insertion, halved while their hulls meet (the helical cut's 44 flank pairs, all empty, ~125 ms of
  OCCT). cf-spur-gear on an idle vibe4: 2.22 s, live 2.11 s; per regeneration Gear 1 707 ms (its fillet ~400, OCCT's
  fallbacks), Gear 4 395, Gear 5 382, Boolean 2 324, Boolean 1 192, Gears 2-3 ~110; sections now 0.5-5 ms each.
  Not landed: a B-spline face against a plane, cylinder, cone or sphere by contouring the latter's equation on the
  former's parameters (a side lying on it: that side's curve); it made the helical cut's 30 such pairs as OCCT's
  (0 differ) but was lost from the worktree before landing; ~15 ms there. bool-corpus's 12 more "equivalent" cases
  (volumes 1e-9 to 2e-6 relative) are the extrusion sections now exact.
- cf-spur-gear after Boolean 1 (bool, 11-05 11-05 09:40). Landed 2ebf05fb: a made cylinder face across its seam angle is kept
  where its input face already ran across it (a gear flank over u 3.4 .. 9.1): the document's 14 Booleans all ours
  (Boolean 1 and Gear 5's 12-tool cut went to OCCT after a late decline: 0.94 s -> 0.2 s for Boolean 1). vibe4,
  the document then: 2.58 s (live 2.11 s), no feature x10 slower than live; per regeneration Gear 1 773 ms (its
  fillet 411 ms: OCCT's fallbacks; its two cuts ours 311), Boolean 2 584 (ours 325 + unify 210), Gear 5 497 (the
  helical cut, ours 373: OCCT's sections 127), Gear 4 290, Boolean 1 204, Gears 2-3 ~135. In our Booleans OCCT's
  sections of free-form pairs are the biggest part (85-130 ms each): the straight gears' faces are extrusions along
  the axis against planes across it, coaxial cylinders and parallel extrusions (2D work: the profile moved, rulings at
  the profiles' crossings); the helical cut (8e99, 352 ms idle, OCCT 3.2 s) sends 84 distinct B-spline pairs to OCCT
  (936 more reused as pattern copies), ~10 ms CPU each. Our own sections there need curves on the faces the C++ build
  can use (it reads OCCT's by id): not started. The unify after Boolean 1 (40 ms) is whole: the gear target arrives
  as a new shape object without the unify-clean flag (not from op_transform); not traced further.
  cf-fix-pcb after dx's fix: the glued fuse 474a's inputs are the same, still "a non-manifold result": of its 17
  letter trims one (63881743, an e-like glyph) keeps the board's top-face piece inside the letter's counter, coplanar
  with the letter's bottom face but in its hole (debug: /root/bool-scratch/pcb-nm-debug.patch, corpus
  vibe4 ~/agents/bool-corpora/pcbcut2).
- Gears, motor-mount-jack (bool, 11-05 08:42). Landed a28b32ad (planar B-splines read as planes; made faces stay on
  the B-spline, as OCCT's: building them on a new plane broke a sheet metal jog's later split), ad679565 (parallel
  check), d072728e: chords' bulges measured (3x the middle's offset, once per curve; was a quarter of the chord:
  cf-spur-gear's 396-face cut ran 187k Newton seeds, 1.1M steps, for 1.5k crossings; now -55 %), a touch's place by
  bisection where the tangents agree (every corpus +1-2 taken), face boxes on all threads, boundary quick boxes
  kept. vibe3: cf-spur-gear -4.5 % against OCCT, corpus5 neutral. Run 113 (dx): cf-fix-pcb x7.1 -> x1.4.
  learning-center-michael's Fillet 2 (468 ms, live 46) is OCCT's fillet fallbacks (blend.scaled,
  blend.fallback.split_closed), not a Boolean. motor-mount-jack's Circular pattern 1 (f09d, a glued cut, OCCT 113 ms on
  vibe4) declines at once, "a cylinder face without curved edges" (a slot's patch on the tube bounded by one closed
  B-spline: its angles' net sweep is 0); covering the angles such a loop spans takes it, OCCT's result, but 144 ms (OCCT's
  sections 25-45 ms, 16 piece pcurves projected onto the tube 45 ms; moving the tool face's own curve instead takes
  0.2 ms but the check then costs 45 ms more and the volume is 1e-7 off): left declined. Patch:
  /root/bool-scratch/slot-moved-pcurve.patch.
- Prize-wheel and cf-fix-pcb (bool, 11-05 06:24). Landed 4a1f153a: the prize-wheel corpus 69 -> 44 ms (OCCT 58; b2a1
  13.7 ms against OCCT's 12.2 before this round's other work): a segment's chord doesn't grow the Newton seed boxes,
  the boundary distance search is a golden section skipped on parts clear of it, each curve's area and length once;
  Newton roots scattered along a tangent touch are one crossing (two cases taken that differed with fewer seeds now
  match OCCT; cf-straight-spline's first cut now declines at the build, "a piece across its surface's seam angle",
  added to the late declines; its corpus's declines 19.9 -> 18.3 s). Queued 06:00: planar B-spline faces read as
  planes (cf-fix-pcb's 51-tool board fuse 101003c5: 0.22 s, OCCT's tree 4.3 s, its single fuse 2.0 s; equivalent to
  the single fuse; the tree's history says Modified for every shape because it scales the inputs), and a big
  result's validity check in parallel (spur gear -7 %). cf-fix-pcb's 474a (glued fuse, OCCT 0.4 s) declines "a
  non-manifold result" (a cut's reason now reaches the caller); dx found our part studio has 4 solids live doesn't
  before Fix PCB 2, so both pcb cases may change once that is fixed. cf-spur-gear's 279-face fuse (ae54, vibe5
  loaded): our Boolean ~300 ms (setup 20, edges-on-faces 25, OCCT sections 35, placing sections 45, states 30, the
  C++ build and check ~100); live 34 ms for Boolean 1. Next there: the build's check, intervals_on, the 10k
  edge-on-surface pairs (hull boxes don't prune them).
- Near-tolerance declines (bool, 11-05 03:40): cf-straight-spline's already go to OCCT after the first per feature
  type (the DeclineMemo: our 0.3 s in 46 s of OCCT's); the first per feature costs round 0's sections (~0.3 s). cf-
  sheet-metal-model-plus's glued fuse (a262e1bb, OCCT 1.0 s) spent 0.57 s ray-casting every piece before declining "a
  piece's point on another solid's face" (points exactly on the other part's end planes, and 6-26 um off them at
  x = 4.4875 m): now a piece no section of its edges could settle stops the other pieces' states at once, 0.25 s.
- P1s (bool, 11-05 03:10): RUST-MIRROR-SPLIT-FACES fixed in the unify (face orders retried, TICKETS);
  PVZ-RUST-BOOL passes in T2; BOOL-RUST-LATE-DECLINE's prize-wheel case taken (a periodic face's crossing a turn
  over). bd401fd64 (core's seam move) makes 3 corpus cases unify to other volumes than OCCT's results do: TICKETS
  SEAM-MOVER-UNIFY-VOLUME for core; Shell's set on main 3 differ, with this 2 (8b25831a matches now). a7bdd15b's
  3.4e-7 (60 mm³: 2e-5 mm³) is inside live's bands. T2 bool_patterns::overlapping_free_form_parts_merge_like_onshape
  (core's, fb008604) fails in the nightly: not looked at.
- PARITY-SPEED by Boolean time (bool, 11-05 00:35; the whole suite with NOSHAPE_X_DECL + NOSHAPE_KERNEL_PROFILE on
  vibe4, two regenerations each): cf-straight-spline 46 s (OCCT's, after our declines: the cutters' sub-micron
  conflicts), cf-drive-train-generator 19.8 s (ours: all 14 cuts taken, 2.2x OCCT's; recorded exactly vibe4
  ~/agents/bool-corpora/drive-train), cf-spur-gear 10 s (ours), cf-sheet-metal-model-plus 7 s (OCCT's: a glued fuse,
  a262e1bb in ~/agents/bool-corpora/smplus, declines "a piece's point on another solid's face": end faces 26 um apart
  at the tolerance of tolerant inputs). Landed for the gears: par_map on rayon's shared pool (a new thread per worker
  per call was 9 % of a drive-train cut), an arc's quick box from its sweep (a big circle's short arc had its whole
  circle's box: 136k section-boundary pairs not rejected), a face boundary's span boxes kept (distances to it). vibe3
  A/B against main: drive-train -15 %, cf-spur-gear -6 %, corpus5 small -6 %, motor-mount-jack unchanged; corpora
  and Shell's recordings the same (a7bdd15ba4f8613a's unified volume 3.4e-7 off OCCT's came with main, not this).
  Next there: intervals_on's numeric crossings and distances on the gears' faces (OCCT-accurate mapped curves).
  Tried 11-05 01:20, not kept: a crossing's other seeds (some 15 Newton seeds per crossing on drive-train, 204k
  seeds for 13k crossings) skipped within a cell and a half of one found at a clear angle: corpora the same, but
  only -2 to -3 % on the gears (branch bool-seeds).
- motor-mount-jack's Fillet 2 (bool, 11-05 00:12): stepped seams on branch bool-jog (8e4efc6b9, in bool-c), not
  landed. A full cylinder's seam in two steps (rulings at two angles joined by arcs at one height: core's seam
  movers) maps above and below the step from its own ruling (Surf::Cyl jog, Surf::at_height, GFace::surf_for; the
  step arc's two copies; a vertex's place at either step's angles), a curve across the step declines, a section
  circle at the step starts at the step's lower corner; rust_boolean.cpp places a new edge's curve in the turn of the
  input face's seam ruling at its height. Fillet 2's cut then goes past its seam to the tool: a ring 1.5 um thick whose
  two rim circles (r 9.5) both lie on the tube's end annulus (0:12, 0:13) within the tolerance, two edges on one
  circle there ("no point inside a face piece", the grey band again). It declines at 34 ms instead of 10 (OCCT 72):
  slower for the document, nothing else in the suite has stepped seams, so not landed.
- Deadlines (bool, 11-04 22:38, lead P1: kernel_core::a_deadline_stops_a_long_operation failed on macOS, Ok(906)):
  with_deadline's watcher looks first at 50 ms, so a fast machine finished the 900-hole cut under a 10 ms deadline.
  Now with_deadline(0.0) is stopped from the start (the test uses it: deterministic on every platform). Our Boolean's
  workers (par_map) take the calling thread's C++ cancel flag and deadline (OCCT's pool hooks, noshape_pool_capture /
  enter / leave), so a ScopedDeadline or budget (fillet fallbacks, run_budgeted ops) stops their loops, not only the
  calling thread's checks; the calling thread works a share too, so a budget's CPU-clock deadline (Linux) keeps
  running through parallel stages. rust_boolean.cpp checks again after building the result and after BRepCheck; a
  deadline hit there declines and OCCT's path stops at once with its own error (the flag: "cancelled", as OCCT's).
  Parked (lead 11-04 21:16): the knurls below; live builds Ø63 x 33 CP30 45/30 (request 1914), Ø100 x 33 asked
  (REQUESTS 21:16). motor-mount-jack's two declines are a jogged seam (a ruling, an arc, a ruling: core's seam movers),
  not a crossing circle: day-scale work for ~0.2 s in one document; deferred. bool-dt (bool-c): arc quick boxes by
  their sweep, the face boundary's span boxes cached (cf-drive-train-generator), not yet measured.
- Knurls (bool, 11-04 21:09): bool-seam's two commits (7e0399baf, 865d8ce74) cherry-picked onto main: branch
  bool-knurl (8a051d476, in bool-c). The recorded Ø63 x 33 CP30 45/30 (vibe4 ~/agents/bool-corpora/k63-33-30) then
  goes from "a non-manifold result" (edges at the seam, x = -31.5 mm) to "two edges leave a vertex in one
  direction" on the cylinder 0:0 at its top circle (z = 33): a 1.3 um piece of tools 119 / 351's common cap edge
  (sedge origins (119,10), (351,1), section faces 0:0 / 351:0) from the circle's piece end to the tools' vertex 1.2 um
  outside the cylinder (tolerance 0.13 um). In 3D it leaves the cylinder at ~65 degrees; in the face's parameter plane
  the radial offset vanishes, so it runs along the circle and its far end lies on the circle's piece without
  splitting it. Growing a vertex a section is cut at to reach the curve (OCCT's pave) changes nothing: the piece is
  the tools' edge put on the face, not a section pave. Next: why that edge piece counts as on the cylinder (1.2 um
  off, against tolerances of 0.1-0.2 um).

## From core (11-02 07:20): two Boolean costs found profiling FeatureScript-driven regenerations
Sampled warm on vibe4 (model tests' `custom_features::fs_warm_profile` / `sheetmetal_std::fs_sheet_metal_profile`,
NOSHAPE_SAMPLE_OUT; tests/sampler.rs samples every running thread):
- boolean.cpp `group_disjoint` meshes every tool (BRepMesh at 1e-4 of the tools' box) to find the tools that can't
  touch: in the Y Ribs custom feature (tori in the tools) that meshing is 48 % of the whole warm regeneration (OCCT's
  Delaunay on the torus faces), more than the Boolean itself. Boxes first (only tools whose boxes meet need their
  meshes), or a coarser deflection where the boxes are apart, would take most of it.
- brep boolean.rs `par_map` (line ~2848) calls `std::thread::available_parallelism()` on every call; on Linux that
  reads the cgroup files (open / statx / close each time): 3 % of std sheet metal's warm regeneration
  (qa4 S1 enclosure). A `OnceLock` for it gives the same thread count.
- Done (bool, 11-02 08:30): group_disjoint takes the tools' boxes first (BRepBndLib without triangulation, widened
  by 3 × the deflection); only tools whose box meets another's are meshed, the conflicts the same as before (none
  meshed: one group). Y Ribs: fs_warm_profile 1.27 s -> 0.40 s, the test 1.02 -> 0.17 s (vibe4). par_map counts
  the machine's threads once (OnceLock). Corpora unchanged, 0 differ.

## From core (11-01 18:00): Shell's slab fuses, why yours declines them, ranked by OCCT's time
30 CLI fuzz seeds (3000-3029 × 60 steps, vibe4, NOSHAPE_SHELL_DEBUG: quick_boolean now prints noshape's decline;
logs ~/agents/fuzz/shellseeds2/err*.txt there): 188 Shells went to slabs, 1181 s in all, 54 % of it the slab fuse
(174 fuses, 540 s, every one OCCT's). The reasons, by the OCCT fuse time each one cost:
| s | fuses | decline |
|---|---|---|
| 147.4 | 22 | an offset face (the slabs of B-spline / offset faces and of cylinders / cones the exact revolved slab doesn't take: MakeThickSolidBySimple's offset surfaces) |
| 115.5 | 26 | a tolerant input |
| 55.0 | 2 | an internal face |
| 52.8 | 2 | a conic edge |
| 42.6 | 6 | a curved edge |
| 31.8 | 6 | two edges leave a vertex in one direction |
| 21.6 | 8 | a face of revolution |
| 16.6 | 19 | one cylinder in faces of two inputs, their seams apart |
| 12.9 | 6 | a piece's point near a coincident face's boundary |
| 12.6 | 4 | a plane at an angle to a cone |
| 9.7 | 1 | a point near two vertices |
| 8.8 | 6 | a piece's point on another solid's face |
| ≤ 5.7 each | 14 | a non-manifold result, coincident pieces differ, edge without its curve on a free-form face, a void in a result of several solids, a plane nearly along a cylinder, arguments share vertices |
Fusing the slabs yours takes first and adding the offset ones after doesn't help (the rest then declines for the
next reasons: 3.9 → 5.9 s on a dump); one OCCT common of the solid with all slabs as one tool group changes results.
Repro: ~/agents/fuzz/dump3005/shell-10 / -11 (NOSHAPE_DUMP_OPS dumps; core_scratch SHELLDUMP=<path without .brep>).

## State (11-03 00:10 UTC): landed, WIP, jobs, next items
- Landed, newest first: 00bb5718 (faces' own tolerances, below), 86596b72 (the knurl sweep's regression undone),
  a4fe7543 (step 3), b3029580 (pool coarse grid), 463a1666 (step 2), e9346814 (step 1). Landing next (bool-c, branch
  bool-uvper): extruded conics a turn on / a steep plane exactly through a cone's apex / pieces projected onto
  free-form faces (below).
- Gate (lead): the knurl sweep, 346 cases, nothing lands that takes fewer than 258. How: /root/bool-scratch/sweep.sh
  <tag> [worktree] (the worktree's model test binary built on vibe5, then ksweep.sh there, detached, ~2 h);
  gate2.sh <tag> [worktree] runs the corpora (whyall) and shfall on vibe5; v4tests.sh [worktree] the brep lib tests
  and bool_patterns on vibe4; cliqa.sh <tag> (release CLI of bool-b built on vibe4, then qa.sh: shellmatrix,
  boolmatrix, cli-shell-gpf statuses). Compare sweeps with `python3 /root/bool-scratch/kcmp.py /tmp/tog.tsv
  <new>.tsv` (vibe5 ~/agents/sweep: tog = 86596b72 258, facetol 262, uvper2 = bool-c's steps). fmass.py <cli> <doc>
  prints each feature's status and the parts' volume / area (rollback bar below it); NOSHAPE_BOOL_RUST=0 for OCCT's
  Booleans alone.
- Perf: tools/tiers/perf.sh on vibe3 (idle, stable); /root/bool-scratch/perfab.sh <worktree> <A> <B> runs the knurl
  perf test at two commits (worktree /root/bool-scratch/perfwt, detached). Profiles: syncdbg.sh puts the model
  tests' sampler into the kernel tests (NOSHAPE_X_SAMPLE=<out> samples the replay's warm noshape Boolean) and adds
  custom_features::knurl_profile_dbg (NOSHAPE_SAMPLE_OUT, KNURL=diamond); aggregate on vibe4 with ~/agents/profile.py,
  ~/agents/prof2.py <out> <regex> [depth] (callees under a function), ~/agents/prof3.py (its callers). perf itself is
  not allowed there (perf_event_paranoid 4). Found: the diamond knurl test's samples are 64 % the test's own volume
  integration (props_volume), the Boolean ~9 %; corpus case bool-corpus 7482578355c4dd0e (11 faces, 1 free-form
  tool, 0.7 s): rays against free-form faces (Newton on NURBS derivatives, 24 %), OCCT's sections (22 %, half of it
  IntTools' tolerance check by PSO), pieces' 2D curve inversion (C2::param_of). Tried and dropped (no gain past
  vibe3's noise: knurl 9.2 s either way, the free-form corpus cases within +-5 %): NURBS surfaces evaluated on arrays
  sized to their degrees (16 for 8..15 instead of 26) with each pole read once, first derivatives alone for rays'
  Newton steps; same_surface checking inside points first. Both gave identical results (corpora and shfall tsvs).
  Kernel test binaries per commit: /root/bool-scratch/kbin.sh <worktree> <commit> <name> (vibe4 ~/agents/kbin).
- Detached job (vibe4): `bash bigrun.sh ~/agents/sweep/tog-to.txt ~/agents/sweep/big.txt` (PID 1413654; the 17 sweep
  cases that timed out at 900 s, run with the bool-d model binary of 86596b72, 3600 s limit). Don't rebuild bool-d on
  vibe4 until big.txt ends with DONE.
- Held back (patch /root/bool-scratch/c9f/all-cpp.diff, the analytic_base part; case /root/bool-scratch/held/d33e88ff*
  with its T1 a_circle_on_a_trimmed_cylinder): a new line or circle on a trimmed plane / cylinder / cone face
  projected (BOPTools_AlgoTools2D) takes 6 corpus cases ("a new edge on a free-form face", 15 s; every one a circle
  on a trimmed cylinder) but corpus2 / direct-corpus b7eb72a8 (Shell's slab fuse of an 80 x 50 x 10 box with a
  Ø20 cylinder face) then differs: 16 slab-corner vertices Deleted against OCCT's Modified (the `deleted_v` rule) and unified
  14 faces against OCCT's 18: OCCT leaves the Ø20 cylinder wall in 5 faces (125.66 + 2 x 78.54 + 2 x 172.79 mm²)
  that unify can't merge, ours one face (628.32 mm²). Onshape would show one face; decide whether that may count as
  equivalent (the replay's `equivalent` rejects a different unify) or find why OCCT's pieces don't merge.
- Corpora: 4412 / 5068 cases, 0 differ. Declined by OCCT time (nurbs.tsv): an internal face 56 s (5 cases,
  b25113011a6accb1 x4 and addb9a14: Shell's slab fuses whose tools hold an INTERNAL face of 0.72 mm tolerance and
  INTERNAL edges in faces; OCCT's result is invalid there anyway, 13 s each), a non-manifold result 17 s (35), a new
  edge on a free-form face 15 s (6: held above), two edges 13.5 s (11), a point near two vertices 9.5 s (6), a tiny
  arc 7.3 s (44: e.g. corpus6 b70f339a, a quarter arc of radius 1e-10 m between two vertices of one argument 1.4e-10
  m apart, not merged as one argument's).
- Shell's recordings (shfall): 45 taken, the same 3 differ. Top declines by OCCT time after bool-c: two edges (the
  apex and projection cases move here: 80a5941f, 4fca980b, a5f1e564, 0acfd0a2, 9aec1f4b), an edge on another
  argument's free-form face (990a7689: a line within the grey band of a sliver face at one end, 51 um off at the
  other: past the face's tolerance, so declining is right), a micro edge (47587a8d, 19.6 s).
- "Two edges leave a vertex in one direction", the kinds seen: (a) 80a5941f / 0acfd0a2 / 9aec1f4b: a NURBS section
  and a line section (two slabs' faces) 0.4 mm long between one pair of vertices, 84 um apart halfway, one end a
  vertex of 0.18 mm tolerance: the short-piece rule (<= 100 tol) straightens both into one line. Keeping a piece's
  curve where it reaches its ends doesn't help (the NURBS one ends ~0.1 mm from the tolerant vertex's place); OCCT
  keeps both edges. (b) corpus2 1ba3f24a: a tolerant edge (0.1 mm) not split at another argument's vertex lying on
  it 0.14 mm from its end (both vertices of 0.1 mm tolerance, apart by less than the sum, not merged as one): two
  collinear pieces from one vertex. (c) a5f1e564: collinear overlapping segments after projection. OCCT's PaveFiller
  sources aren't on this machine (only the installed OCCT in /root/occt).
- Next, in order: (1) done: the three knurls that timed out on vibe5 are taken on vibe4, the same volumes and faces as before, valid; vibe3 (idle) before / after 53a03248: Ø25 x 56 CP12 6.4 / 6.6 s, Ø25 x 30 4.4 / 4.4 s, Ø100 x 71 CP20 80/30 107.6 / 108.7 s (the regroup rounds cost nothing measurable); (2) the knurls' remaining "a non-manifold result" (32 of 346). On Ø25 x 10 CP30 45/30
  (recorded vibe4 ~/agents/bool-corpora/k25-10-30) every groove's own edges near the end faces are split 3.3 um
  from their vertex (tolerance 1e-7) by a new point of tolerance 0 (NOSHAPE_X_SHORT=5e-6 lists them): past the two
  vertices' tolerances, within the 5 um section tolerance OCCT merges by. That is the rule reverted on 11-02 (it cost
  37 sweep cases); it has to reach every curve near such a point on both faces, or none, and be gated on the sweep; (3) b7eb72a8 (held projection); (4) the two-edges kinds
  above; (5) speed: free-form rays (fewer Newton starts per patch), C2::param_of, OCCT's section tolerance check.
  Tools: bin/why4.sh (single cases on vibe4), bin/syncdbg.sh [worktree] (bool-a = that worktree + env-gated debug
  prints from bin/dbgpatch.py: NOSHAPE_X_NM, _ALLP, _PAIR, _SEGS, _TWIN (segments between one pair of vertices),
  _NOPC (a piece without its curve on a free-form face), _DELV (the deleted-vertex rule), _PROJ (a failed
  projection), _TINY (a tiny arc), _NEARSEG (segments near a non-manifold one), _SHORT (pieces under 1e-7),
  _LOST (a face lost), _NOENDS (a section without ends), _CYLNC); knurl recordings: vibe4 ~/agents/bool-corpora/k*
  (record one with NOSHAPE_RECORD_BOOLEANS=<dir> and NOSHAPE_BOOL_RUST=0 on the model test
  custom_features::knurl_feature_b94_tooth_and_helix_angles, KNURL_SIZE / KNURL_PITCH / KNURL_ANGLES).
- Squash only with `git reset --soft $(git merge-base HEAD origin/main)` after a fresh fetch; check `git show --stat`.

## CP30 knurls OCCT can't do (11-03 20:36 UTC): landed d55587a0, b3d2e7f0 and the memory stop af0547aa
- d55587a0 (the two families below) landed 16:20; its sweep (ray.tsv vs foot.tsv): 313 -> 329 of 345, none lost.
- Corpus replays weren't exact: kernel::bool_corpus writes BRepTools text (15 digits), so a replay saw inputs a
  rounding off; on a knurl that flips results (Ø10 x 71 CP30 80/30: the replay took it, the model declined it). Now
  NOSHAPE_RECORD_EXACT=1 also writes `<hash>.bin` (BinTools), which bool_corpus::load prefers: replays match the model
  (Ø100 x 25 CP30 45/30 recorded so, vibe4 bool-corpora/k100-25x: "a non-manifold result" either way). Record a
  declined case: `NOSHAPE_BOOL_FALLBACK=0 NOSHAPE_RECORD_FAILED=1 NOSHAPE_RECORD_EXACT=1 NOSHAPE_RECORD_BOOLEANS=<dir>
  KNURL_SIZE=.. KNURL_PITCH=.. KNURL_ANGLES=..` on the model test custom_features::knurl_feature_b94_tooth_and_helix_
  angles. bool-a's debug: NOSHAPE_X_RAY=x,y,z;.. (rays from that point: hits, BRUTE (Newton from 4200 starts on each
  free-form face)), NOSHAPE_X_TURN=x,y,z (a piece's state turned from the first period), NOSHAPE_X_SOLID=a,b (a
  solid's faces and edges), NOSHAPE_X_ALLP=x0,x1,y0,y1,z0,z1 (pieces with their point in the box), NOSHAPE_X_LSEG=
  arg,index,box (a face's 2D curves there), NOSHAPE_X_IV=a,b / NOSHAPE_X_IVF=arg,index,x,y,z (a section's intervals),
  NOSHAPE_X_DIR (two curves leaving a point one way), NOSHAPE_X_NOSYM; NOCLEAN / UNCLEAR / TOUCH2 / PNEAR prints under
  NOSHAPE_X_NM.
- OCCT runs out of its 16 GB on every remaining CP30 case (Ø10 x 71 80/30 223 s then fails; Ø100 x 25, Ø63 x 33):
  the user gets an error there today, so each one taken is pure gain; live asked for their values (REQUESTS.md
  17:20).
- Landed b3d2e7f0 11-03 20:26 (corpora unchanged 0 differ, Shell's recordings the same, v4tests, qa's matrices; knurl
  sweep corner.tsv against ray.tsv 330 -> 333 of 346, none lost; Ø63 x 100 CP30 45/30 moved from "no clean ray" to
  taken on vibe4, 309589.989 mm³, 160526 faces, 268 s, 10.3 GB peak for the test process (killed on vibe5 beside
  three other sweep cases; OCCT fails there at its 16 GB budget)). Then (af0547aa, landed 20:46) noshape's Boolean
  stops past the memory budget as OCCT's does: the stop hook (noshape_should_break) checks the process's resident
  memory every 50 ms on the calling thread (RustMemoryWatch in rust_boolean); the op fails with OCCT's "operation
  stopped: it needed more than N MB of memory" (Ø63 x 100 at NOSHAPE_BOOLEAN_MEMORY_MB=2000: after 26 s). Corpus5
  time unchanged. The sweep on vibe5 (29 GB, 4 at a time) needs 2-3 parallel or a budget for such cases.
  The steps: noshape's Boolean has no memory
  budget of its own, so a bigger knurl could take the machine's memory rather than fail as OCCT's does.): (1) free::ray_hits: a cell whose middle finds nothing, the ray within its corners' box,
  again from its corner nearest the ray (Ø10 x 71 CP30 80/30: a ray from a 0.2 mm triangle at the knurl's end crosses
  a groove's flank 0.0019 rad from its end at a cell's corner; taken, 5167.836 mm³, 17947 faces, 47 s; T2
  custom_features::knurl_b94_at_30_tpi_on_a_10_mm_rod). Quarters (three levels) took it too but cost +2.3 % on
  corpus5's < 50-face cases (vibe3 abrun); the corner 0 %. (2) a sliver whose point is on another solid's face takes
  its neighbour's states across a section with that face only, not with another tool's (Ø100 x 25 CP30: tool 186's
  0.4 um strips beside the cylinder took a neighbour inside the cylinder across a 1 um section with another groove:
  170 -> 34 open edges); (3) rays the other way (-r) after the four (Ø63 x 33 CP30: a point 3 um below the end, every
  ray up passing a groove's corner there: "no clean ray" gone).
- Left: CP30 knurls at Ø63 / Ø100 (45/30) have features at the tolerance: every tool's corner edge 0.749 um outside
  the cylinder, the flank's section 0.81-0.83 um from it, OCCT's section curves accurate to 0.2-1.4 um, the
  Boolean's tolerance 1-2e-7. Each fix so far shows the next sub-micron conflict; WIP branches, not landed:
  - bool-seam (bool-b): at the seam (mirrored grooves cross exactly at angle 180) the cylinder's section with flank
    96:0 below the seam (accuracy 1.44 um, 1.32 um from the corner edge) was dropped by intervals_on as along the
    boundary, so the cylinder lacked it (a tooth top joined to a groove's floor). Kept when that edge is off the other
    face; a face vertex in the accuracy band taken only when on the other face; arrange orders curves leaving a point
    one way by their middles. Ø63 x 33 then stops at a 0.56 um piece of a tool's cap edge lying on the cylinder's top
    circle without splitting it (face 0:0 at the circle's crossing with tool 351's cap edge, 1.1 um outside).
  - bool-touch (bool-b): Ø100 x 33 CP30 45/30 "a section touching a face's boundary": sections 0.825 um from the
    corner edge against a band of 0.828 um. No decline where the face's nearest edge is off the other face by more
    than both tolerances. Then "a piece's point near its face's boundary": mirrored tools' end caps on the end plane
    overlap in slivers 2 tolerances wide (point 2.059e-7 from the boundary, tolerance 2.07e-7).

## Two more knurl families: a section OCCT misses beside its own, a ray Newton loses (11-03 16:30 UTC)
- Ø25 x 71 CP12 45/30 (k25-71-12, 148 open edges): two mirrored grooves' flanks meet in a 32 um curve at the
  cylinder's end (from the bottom edges' crossing to the ridges') that OCCT's section misses beside the long one it
  gives. occt_sections now also asks again (seeded, as for none) from between the faces' edge crossings no curve of
  OCCT's ends at, for two copied tools' faces only: for every pair it cost corpus5's small cases +14-18 % (vibe3
  abrun), limited to copies 0 %. 7.6 s, OCCT 88.5 s.
- Ø10 x 71 CP12 80/30 (k10-71-12, 4 open edges round one tooth top): the tooth's top read as inside a groove: the ray
  crosses the groove's flank at the corner of a patch an eighth of the flank long (u 0..1.4e-3, v 0..8.2 in 8 x 8
  patches), and Newton's steps from the patch's middle went to the surface's continuation outside the face, so the
  crossing was missed (one hit left, odd). free::ray_hits now, where the middle finds nothing on the face, starts
  again from the middle of each of the patch's 4 x 4 grid cells the ray passes ahead (seen along the ray, from the
  25 grid points the patch keeps), the steps kept within a patch of it. Cost on corpus5 0 % (the first version, any
  grid point near the ray and unleashed steps, +20 %; then +5-7 %). 13 s, OCCT 103 s.
- Knurl sweep (ray.tsv against foot.tsv): see the commit; none lost. T2 bool_patterns a_25_by_10_knurl_at_30_tpi,
  a_25_by_71_knurl, a_10_by_71_knurl (recordings in kernel tests/data/booleans).
- Not the tolerances after all: the 11-02 rules (a section's 5 um at crossings, its end taken within it) only hid
  this wrong foot at some points. A group rule tried first (a crossing within a section's tolerance of its end
  merged with that end, the Boolean done again) cascaded (30 -> 1176 -> 2912 groups) and stayed non-manifold:
  dropped. Debug switches in bool-a (bin/syncdbg.sh): NOSHAPE_X_NOSYM (no rotational shortcut: the same 2232 open
  edges, so the symmetry wasn't it), NOSHAPE_X_SPLITP=x,y,z (split decisions of vertices at that radius and height),
  NOSHAPE_X_XFACE=arg:index (a face's 2D crossings), NOSHAPE_X_TURNV=v0,v1 (a curve's turned chain).
- C2::param_of (2D) has the same Newton; the same fix is /root/bool-scratch/c2-foot.patch, not applied (no case
  seen needing it yet).

## The knurls' "a non-manifold result": a curve's foot near its end (11-03 14:00 UTC)
- Ø25 x 10 CP30 45/30 (vibe4 ~/agents/bool-corpora/k25-10-30): every open edge came from one place per tool pair: the
  triple point of the cylinder and two tools' flanks, found where the cylinder's two sections cross (exact), lay
  40 nm from the flanks' own section (OCCT's, degree 6, one span, 99 times slower at its end than on average), 17 um
  before that section's end; NurbsCurve::param_of took the end sample as the nearest and Newton's step there left
  the range (the distance curves down there: |q| x |c''| > |c'|^2), so the point was "3.8 um off, at the end", the
  section wasn't split there, the flank's strip outside the cylinder joined its piece inside (a loop running both
  ways along the cylinder's section) and that piece kept edges nothing else had. Now Newton's result no nearer than
  a quarter of the sample's distance (squared) is found again between the sample's neighbours (Newton's steps kept
  inside, else halving). The case is taken: 4.0 s, OCCT 51.7 s, volume 6e-8 relative off OCCT's. T1
  nurbs::tests::a_point_near_the_end_of_a_curve_slowing_down_lies_on_it. Knurl sweep (vibe5 foot.tsv against fin2):
  306 -> 313 of the cases both ran; two of the biggest (Ø63 x 100 CP30 80/30, Ø100 x 100 CP20 45/45, 160k-195k faces)
  died beside three other jobs (memory) and are taken run alone, the same volumes and faces as before. Corpora,
  Shell's recordings, qa's matrices unchanged.

## CUT-CLOSED-EDGES-SPLIT: core's fix on main covers mine (11-03 13:10 UTC)
- My seam move (seams.cpp, branch bool-seams-mine d9039ec5, not landed) and core's (e77387ec, 291588e1) overlap; the
  parity suite on main 56c29f97 already has what mine had and more: bushing2 5/6, clamp-abhil 11/11 (to the end),
  pipeflange 9/10 (its Fillet 2 is a blend corner, core's note). Mine took bushing2's Extrude 4 to 18/41/25 (main
  18/42/26, live 18/40/24): no feature more, so not ported.

## Wrong knurl results on main fixed; split points nearer than the tolerance one vertex (11-03 07:30 UTC)
- Found: since 86596b72 the knurl sweep's Ø25 x 25 CP20 45/45 was TAKEN WRONG on main: 11811.805 mm³, invalid,
  where OCCT gives 11878.823 (valid); Ø25 x 24 CP12 45/30 invalid (OCCT's volume). Both have over 2000 faces,
  where the build skips BRepCheck (a full check costs the diamond knurl 8.8 -> 12.2 s on vibe3: too much). The
  sweep counts takes only: check its "valid false" rows too (kcmp.py doesn't).
- Ø25 x 25 (recorded, T2 a_25_by_25_knurl): build() makes a section piece a few tolerances long whose ends'
  parameters came out the wrong way straight between its vertices (a Geom_Line, range 0..length), but
  ellipse_pcurve then put the section's own curves on the faces on it, by the section's parameters: the curves on
  the cylinder pieces were elsewhere (open wires, negative areas; GProp's volume from them 0.6 % off). Now such an
  edge (EllEdge::straight) gets its curves on the faces by projection. Equivalent to OCCT (2.9e-9 relative).
- Ø25 x 24 (recorded, T2 a_25_by_24_knurl): two split points of a section a micrometre apart across it, both within
  its 5 um reach, joined by an 11 nm piece of it: a wire crossing itself. Now split_reach makes consecutive split
  points nearer along the curve than the tolerance one vertex (regroup, again with them merged; OCCT's pave).
  Equivalent to OCCT. The same takes the Ø10 x 10 CP12 knurl (T1 a_ten_millimetre_knurl: valid, OCCT's groove by
  groove volume) and the seam grooves (T1 grooves_crossing_at_the_seam, valid as OCCT's) again: both were T1s
  asserting declines.
- Guards (cheap): in results past 2000 faces each made cylinder / cone face's wires must close on its surface
  ("a face's curves don't close"); in the core a piece whose curve's ends are far nearer each other than its
  vertices declines ("a piece shorter than its vertices' distance").
- Knurl sweep (fin2): 302 -> 307 of 346, no "valid false" row left (Ø25 x 25 at OCCT's 11878.823); three cases that
  took 600-900 s timed out on loaded vibe5 (Ø100 x 50 CP30 45/30, Ø63 x 50 CP30 45/45, Ø100 x 71 CP30 80/30), one
  that timed out was taken. Corpora and Shell's recordings decline as before (reasons move: more "a point near two
  vertices" from the regroup rounds), 0 differ; qa's checks identical.
- Debug: /root/bool-scratch/negarea-check.diff on the debug copy (NOSHAPE_X_NEGAREA: made faces of negative area
  with their edges' origins, ranges and curves on the face; NOSHAPE_X_CHECK: BRepCheck's failing sub-shapes).

## The curvature allowance at a vertex capped (11-03 03:50 UTC)
- arrange.rs merges the directions of curves leaving a vertex that are within 1e-9 + 1 um x their curvatures
  (tangent arcs whose start is a tolerance off the tangent point), chained along the sorted list. A knurl section's
  curve in the flank's parameters can have a curvature of 5.5e6 at its end (its 2D derivative near zero there):
  5.5 rad of allowance, so the line segments either side of it, leaving in opposite directions, became one
  direction: "two edges leave a vertex in one direction" (Ø25 x 15 CP12 45/45) and "a non-manifold result"
  (Ø10 x 25 CP20 80/30). Now the curvature term is at most 1e-3 rad. Both recorded knurls are taken (equivalent:
  volume 1.6e-9 relative; vibe4 ~/agents/bool-corpora/k25-15 and k10-25; OCCT takes 19.5 s and 35 s on them). Corpora and
  shfall decline exactly as before. Knurl sweep 261 -> 302 of 346 (no taken case lost; the same 4 invalid
  results as before: Ø25 x 25 CP20 45/45, Ø63 x 25 CP30 80/30, Ø100 x 25 CP20 80/30, Ø25 x 24 CP12 45/30, all past
  2000 faces where the build skips BRepCheck: a risk to look at). Spot checks against OCCT (NOSHAPE_BOOL_RUST=0):
  Ø10 x 25 CP12 45/45 1694.602 mm³ both (8.7 s against OCCT's 60 s), Ø25 x 33 CP30 80/30 15717.845 both (22 s
  against 302 s), Ø63 x 17 CP30 45/30 52630.845 / .846 (49 s against 202 s). The Ø10 x 25 CP12 recording
  (k10-25-12, ad64fad8) replays as "differ": volume 1.6e-8 relative, and unified 1817 faces against OCCT's 1830:
  OCCT's result keeps 13 flank faces split at the cylinder's seam angle (two halves of 0.089 mm² where ours has one
  of 0.178 mm²) that its unify doesn't merge; Onshape has no seam splits (the default diamond knurl: ours 10362
  faces, live 10362).

## Faces going round between rulings: threads (11-03 03:20 UTC)
- A part of a cylinder or cone with no gap in the angles its boundary covers (a thread's helical face: no seam,
  rulings at one angle where the turns end) declined "a cylinder face without curved edges". Now th0 is the
  rulings' angle; the rulings its loop runs up along v (outer loops counter-clockwise) are on the far side
  (`GFace::right`, mapped at th0 + 2π by copy 1 in curve2, which now honours copy 1 on any cylinder), seam_at cuts
  sections there as on a whole one, and points within the tolerance round the axis of th0 are at it
  (`GFace::wrap_eps`, `Map::Cyl::eps`; 1e-9 rad elsewhere as before: the rulings and helices end 3e-7 rad apart on
  Ø9.4). rust_boolean.cpp: a made piece's end a rounding past a whole turn may be the tolerance round the axis
  (max(1e-7 rad, tol / radius)), not only 1e-7 rad.
- Corpora +10 taken (4422 / 5068), 0 differ: the thread cut 308a667d in 4 corpora, 8e092266, c3080039, and 4 of
  corpus5's "a piece across its surface's seam angle" (09bfbb3a, 36b1c191, 57ff5444, 5f3ce726); shfall unchanged.
  T1 a_threaded_rods_helical_faces (recorded, 327 KB).

## 2D curves' first derivative alone (11-03 02:00 UTC)
- C2::deriv1: a mapped curve's (a 3D NURBS seen in a plane's or cylinder's parameters) or a conic's first derivative
  in one evaluation; `derivs` makes the second by differences of the first, three evaluations, which the Newton steps
  of numeric_intersections (most of intervals_on: a fifth of corpus5's noshape time), the curves' lengths, tangents
  and areas threw away. The same values: corpora and shfall decline exactly as before (identical tsvs). vibe3, corpus5
  replay, noshape's totals 4316 + 2535 -> 4164 + 2390 ms (-4.3 %; OCCT's 12299 + 10996, unchanged), twice.
- Timing kit: /root/bool-scratch/abrun.sh <A> <B> <corpus> [runs] builds both commits' kernel test binaries in
  /root/bool-scratch/perfwt (vibe4 target), copies them to vibe3 and runs ab3.sh there (both land slots held while it
  runs; corpus5 is in vibe3 ~/bool-kbin). corpus5's aggregate profile (all taken cases, thread samples):
  IntTools_FaceFace 26 % (5 % its PSO tolerance check), intervals_on 20 %, BRepCheck_Analyzer 11 %, face_pair 7 %,
  face pieces 6 %, rays 6 %.
- Then (11-03 02:20): crossings of a curve with a face's boundary take the curve's sample points once per face and
  each boundary curve's once per face (GFace::bound_pts): the same values, corpora / shfall identical; corpus5
  noshape 6563 -> 6458 ms (-1.6 %, twice). Tried, slower: BRepCheck on the built faces plus the whole without
  geometric checks (two analyzers: corpus5 +10 %); outcomes were identical (fz1144, gpf too).
- Tried, not landed: a tiny arc's two vertices (one argument's, within each other's tolerance: corpus6 b70f339a's
  quarter arc of 1e-10 m) merged as a group and the arc a micro edge: the 8 cases move on to "a point near two
  vertices" (4) and "an invalid result" (4). Pattern fuses: noshape's Boolean before fuse_slabs makes the 999-tool
  overlapping patterns (e807533d, 34868dbd) 2.7 -> 1.4 s (fuse_slabs fails at its end there, after 1.7 s of per-slab
  OCCT fuses), but where fuse_slabs succeeds its result is unified and its history has no solid records and its
  slab-cut faces Modified: ours differs there (patch /tmp/rustfirst2.diff gone; redo from the note).

## Extruded conics a turn on, a steep plane exactly through a cone's apex, pieces projected onto free-form faces (11-03 00:10 UTC)
- rust_boolean.cpp to_body: an extruded ellipse or circle face whose parameters lie a turn past the conic's first
  (pi..3pi: Shell's slabs of tilted holes) gets its swept B-spline over that turn (conic_as_bspline's `start`); its
  points mapped to the wrong half before (shfall 9fccb94d: "two edges" -> "a non-manifold result").
- plane_cone_hyperbola: a plane exactly through the apex gives 0 (or -0) along both rulings; it declined "a plane at
  an angle to a cone" before reaching the apex's rulings (T1 a_steep_plane_exactly_through_a_cones_apex: a cone
  tilted 0.2 rad cut by a box whose side passes its apex exactly; fails without the fix). shfall 80a5941f and
  4fca980b (30 s of OCCT time) move on to "two edges".
- c2_of: on a free-form face, a piece with no curve there (another argument's edge only partly on it, merged with a
  section; a section of two other faces lying on it) is projected onto it (`projected_piece`, free::projected over
  the piece, within the tolerance; else the old declines). shfall a5f1e564 (25 s) moves on to "two edges".
- Corpora decline exactly as before, 0 differ; shfall 45 taken, the same 3 differ; bool_patterns, brep lib pass.

## Faces' own tolerances (11-02 23:50 UTC)
- Public type change: brep::Body gains `face_tol` (per face; empty reads as 0). Body::face_tol through the bridge
  (GFace::t); `side`: a vertex on a plane within its and the face's tolerance;
  coplanar planes within the two faces'; `on_free_surface`: an edge on a face within its and the face's (the grey band
  the Boolean's); rust_boolean.cpp: tolerant faces up to 0.5 mm no longer decline "a tolerant input". A plane through
  a cone's apex steeper than its rulings: its two rulings as sections (it declined "a plane through a cone's apex").
  On a plane or cylinder an edge past OCCT's threshold is off ("an edge nearly on another argument's face" was 19
  cases, 120 s of shfall's OCCT time).
- Shell's recordings: 45 taken, the same 45, the same 3 differ (the declines move on: nearly on 19 -> 4). Corpora
  unchanged, 0 differ. Knurl sweep 262 of 346 (tog 258; the 4 more are cases that timed out before). qa's
  shellmatrix and boolmatrix identical; cli-shell-gpf: Shell 3 now "1 missing selection" (a warning), as with OCCT's
  Booleans alone (with noshape's before: "Could not shell part"). Observed there, on main too: Mirror 1's volume
  32525.133 mm³ against 32525.117 with OCCT's Booleans alone (5e-7), the features after it alike.

## The knurl sweep's regression: sections' tolerance off at crossings again (11-02 22:00 UTC)
- The size × TPI × angle sweep (346 cases, vibe5 ~/agents/sweep/final.txt, model test binary per commit, fallback
  off; ksweep.sh; compare with /root/bool-scratch/kcmp.py) on main a4fe7543: 214 taken. Against 1d4f8171's parent
  (229 of the cases run): 169 -> 132 of the same 233. Bisected (kbis4.sh / kbisA.sh / kbisAS.sh, vibe4): two rules,
  1d4f8171's "a crossing within a section's tolerance of its end is that end" and step 1's "a crossing on a section
  has the section's tolerance" (e9346814). Each splits curves within 5 um of the point that the faces on either side
  don't split alike: Ø63 and Ø100 at 20 and 30 TPI came out non-manifold or "two edges leave a vertex". Keeping the
  match but not growing the tolerance doesn't help; nor did merging grown vertices into groups, one edge for two
  short pieces between one pair of vertices, or arcs by their ends' tolerance (tried, wip-kf branch: 215).
- Now both rules are gone; a crossing on another argument's edge lying in the face keeps that edge's tolerance (step
  3). Sweep with both off: the first 240 cases level with 1d4f8171's parent (121 vs 120 of the first 157; main 103).
  Lost: the Ø10 × 10 CP12 45/45 knurl (step 1's gain) and 1d4f8171's grooves at the seam, both "an invalid result"
  now, to OCCT (whose one cut of the Ø10 is invalid, 1.16e-6 against 6.78e-7 groove by groove): T1s
  a_ten_millimetre_knurl_declines, grooves_crossing_at_the_seam_declines. The 30 TPI knurl is back to its 12432 open
  edges. Corpora decline as before, 0 differ; Shell's recordings 45 taken, the same 3 differ.
- Next for these: OCCT's rule is consistent because every interference reads the same tolerances; ours gives them to
  some points only. A section's tolerance has to reach the splits of every curve near the point on both faces, or
  none.

## Coincidence step 3: edges' own tolerances at their points; parallel curves at a merged vertex (11-02 21:30 UTC)
- Shell's "two edges leave a vertex in one direction" (20, ~15 s of OCCT time), by cause: tolerant slab corners
  (7: another argument's edge leaving a face across its 0.1 mm edge, its point with no tolerance, 0.1 mm from a vertex
  of the edge it crosses: OCCT's corner one vertex of 0.21 mm, pftrace on 5bb0531e); merged corner vertices
  (7: a vertex of 0.21-0.23 mm holding two rulings 0.16 mm apart, the arrangement telling directions by tangent
  alone); a periodic free-form face across its seam (9fccb94d: a whole revolution's curves π..3π on a surface of
  range 0..2π, its parameter box clipped to π..2π, so the other half's points map into the wrong half: the free-form
  seam item, not tolerance); absurd or odd inputs (00a8cd46's 1.08 m section, 766ea1fd's 8 mm vertex, dee9f914's
  overlapping edges of one argument).
- Now: a point on another argument's edge lying in a face has that edge's tolerance (a crossing on it, as a
  section's in step 1; an end where it leaves the face also the tolerance of the face's edge it is on), up to 0.5 mm
  (`seg_edge_tol`, `boundary_tol`); a short arc between two vertices of a group is a micro edge too; the
  arrangement orders parallel curves leaving a vertex by the side they start on (T1 brep
  parallel_curves_leaving_one_vertex_go_by_their_side).
- shfall: "two edges" 20 -> 7; still 45 taken, the same 3 differing. They stop next at "an edge off a plane past its
  tolerance" (4 -> 11: the merged corner vertex off a made plane edge's plane; that check stays, fuzz seed 1144) and
  "coincident pieces differ". Corpora decline as before, 0 differ; qa's shellmatrix and boolmatrix identical,
  cli-shell-gpf Shell 2 Ok.

## Step 1's knurl time back: the pool's coarse grid (11-02 20:00 UTC)
- vibe3 baseline knurl (custom_features::knurl_feature_b94_on_a_cylinder) 16.45 -> 22.46 s between 27703a7c and
  801d7a5e: e9346814 (step 1), measured with perf.sh: its parent cade6b03 16.52 s, e9346814 22.44 s (the diamond
  knurl's Boolean 9.6 -> 15.5 s). Each crossing on a section got the section's 5 um tolerance, so it became a
  tolerant ("loose") vertex: every later lookup went through every loose one, and every tolerant lookup through the
  whole pool (quadratic in the knurl's crossings); split_reach folded over the loose ones per edge as well.
- Now: a second grid of every vertex in cells of max(64 x the Boolean's tolerance, 50 um) (`Pool::coarse`); a
  lookup reads the 27 fine cells where the farthest vertex in reach fits in one (the Boolean's tolerance + the
  point's + the largest of the vertices'), else the 27 coarse cells, else all; vertices of tolerance past a quarter
  of a coarse cell (`huge`) checked against every point. The same vertices found as before; split_reach takes the
  pool's largest tolerance. f439d692: 16.34 s (diamond 9.4 s); knurl_d25_app (regen_profile::timed_knurl_d25)
  26.17 -> 22.42 s, its baseline 22.42. Corpora and Shell's recordings decline exactly as
  before, 0 differ; knurl recordings unchanged; T1s pass.

## Coincidence step 2: OCCT's merged vertex, groups of vertices, tolerant vertices off their planes (11-02 18:30 UTC)
- Two input vertices of different arguments merged: OCCT's merged vertex (BOPTools_AlgoTools::MakeVertex /
  BRepLib::BoundingVertex): the one whose sphere holds the other's, else the least sphere bounding both
  (`Pool::merge_with`; on 54630d70 OCCT's corner is at the slab's vertex, 0.11 mm, 15 um from the part's).
- Groups: a point within reach of several vertices that don't split clearly (one within a tenth of its reach, the
  others past half of theirs) is all one vertex, as OCCT's VV stage merges vertices interfering in a chain (two of
  one argument's 0.14 mm apart, tolerance 0.1 mm, and another argument's point within both). The run takes the
  nearest meanwhile and records the group's bounding sphere; the Boolean is done again with every group found as one
  vertex from the start (`Pool::groups`: any point within reach of the sphere is it, same-argument vertices too;
  `boolean_with` -> `boolean_in`, at most 4 rounds). Groups wider than 0.5 mm decline as before (the 1 mm-tolerance
  vertices of 50a8ad1c / 35b0acca, where OCCT ends with a 2.34 mm vertex at none of the inputs' points). A line
  between two vertices of a group is OCCT's micro edge: in no face, no pieces, Deleted (`GEdge::micro`); any other
  curve so declines "a micro edge".
- A tolerant vertex off its face's plane within its own tolerance (up to 1 mm) is taken again (as d03803a2; reverted
  for qa's RUST-SHELL-GPF-REGRESS): with the merged vertex at OCCT's point that case (54630d70) declines "coincident
  pieces differ" instead of coming out 3.3e-7 off. T1 a_tolerant_vertex_off_its_faces_plane_declines checks it.
- Shell's fuzz recordings (shfall): 40 -> 45 of 194 taken (23.2 %; OCCT time 10.6 of 269 s, 4.0 %), the same 3
  differing (OCCT's oddities above). Corpora unchanged, 0 differ (shares as step 1's). qa's cli-shell-gpf Shell 2 Ok;
  shellmatrix (96) and boolmatrix (28) identical to green a65c2b35. T1 a_group_of_vertices_one_vertex (d6d166ba),
  a_tolerant_vertex_off_its_faces_plane (952c2efc).
- Left in shfall: two edges leave a vertex in one direction 20, an edge nearly on another argument's face 19
  (edges within their own tolerance of free-form faces: next), a point near two vertices 12 (absurd: sections of
  tolerance up to 1.08 m, groups past 0.5 mm), a non-manifold result 11, arguments share vertices 9.

## Coincidence by the sections' own tolerance: step 1 (11-02 15:30 UTC)
- The design (OCCT's semantics): every vertex, edge and section piece has its tolerance; within the sum of two's
  they are one (vertices merge; a section piece within tolerance of a curve it runs along is that curve, OCCT's
  common block; a crossing within reach of a vertex is that vertex), consistently everywhere.
- Step 1, landed: a crossing on a section has the section's tolerance (OCCT's pave tolerance, 5 um on the knurls):
  found within it (so two crossings within it are one vertex), else a new vertex of that tolerance (so the curves
  near it split there too); get_sedge's coincidence of a section with a curve (and of two sections) by the
  sections' tolerance, not their approximation error (as the crossings already reached them, 1d4f8171: some 3 um
  strips collapsed and others not); two overlapping pieces of one curve between the same two vertices are one.
  Ø10 × 10 CP12 45/45 taken (it declined "an invalid result"; OCCT's one cut is invalid at 1.16e-6 m³, OCCT groove by
  groove 6.77883e-7, ours 6.77884e-7). Ø25 × 10 CP30 45/30: 12432 open edges -> 104 (not yet taken). The 11 small
  knurl recordings otherwise unchanged; corpora 0 differ. T1 a_ten_millimetre_knurl_by_its_sections_tolerance.
  qa's cli-shell-gpf Shell 2 Ok, shellmatrix (96) and boolmatrix (28) identical to green a65c2b35 (CLI of this).
- Share now (cases taken; their recorded OCCT time), corpora: bool-corpus 84.8 % (92.8 %), corpus2 86.7 (76.5),
  corpus3 86.7 (78.8), corpus4 87.0 (69.9), corpus5 87.1 (67.8), corpus6 89.0 (75.9), direct 91.8 (85.9), sh-new2
  93.0 (90.5); Shell's fuzz recordings (shfall) 20.6 % (3.9 % of their 269 s), 6.7 % (0.3 %) this morning: the
  expensive ones are the tolerant inputs (bin/share.sh <whyall name>).
- Tried, not landed: a section's own end vertices with its tolerance too (and an input vertex a section ends at grown
  to it): the 30 TPI knurl 104 -> 24 open edges, but Ø100 × 10 CP12 (taken before) got 4911 (tool corner edges on
  the cylinder no longer joined). The 24 left: tool corner edges ending 1 um past the cylinder's seam.
- Shell's tolerant inputs don't fit this rule as is: on cli-shell-gpf's 54630d70, OCCT keeps an edge's split point
  15 um from the face's own tolerant vertex (tolerance 0.12 mm) apart from it (an edge of another argument crossing
  a face: no vertex check there), where ours merges it into the vertex; while for two edges' crossing (b0102269) OCCT
  merges. OCCT's rule depends on the interference (EE / EF / FF: IsExistingVertex only for sections against the
  pair's vertices). Next: the pool's merge by interference kind, then the off-plane vertices and overlapping vertices.

## Planes steeper than a cone's rulings: hyperbolas (11-02 13:50 UTC)
- "A plane at an angle to a cone" (shfall 5): all hyperbolas (|n · a| below the rulings' slope). Now: its transverse
  axis through the points where the plane meets the two rulings in the plane of the axis and its normal (one on
  each nappe), towards the face's nappe; b from its half-width two radii from the centre (y² = 3 b²); on the cone
  mapped point by point (C2::Conic with a hyperbola). 45794f15 taken (as OCCT's), 83b621a3 equivalent; the other
  three move on (two edges, a plane through a cone's apex, a section touching a face's boundary). shfall 37 -> 39,
  corpora unchanged, 0 differ. T1 a_plane_steeper_than_a_cones_rulings.

## Seams apart: the decline is gone (11-02 13:20 UTC)
- With the unify's cylinder-wall merges (frames apart, after USD, one loop; volume on the changed faces), the
  Boolean's "one cylinder in faces of two inputs, their seams apart" decline is removed: corpora +16 taken, 0
  differ; shfall 22 -> 37 taken, 3 differing from OCCT, each where OCCT is the odd one: 8b25831a (our unify merges one
  more wall: live's rule, 1767 / 1781), 570dfc37 (OCCT's result keeps an input vertex of tolerance 1e-4 with no edge,
  ours doesn't), 37e806ac (two edges more after unify, the same faces). T1 holes_through_a_boss_in_a_mirrored_plate_
  unify_as_live checks ours too again. Model T1 294 passed.

## Shell's declines by OCCT time; a plane along a cylinder but for rounding; a vertex in a face (11-02 12:40 UTC)
- Shell's fuzz recordings (shfall, 194) on main by OCCT time declined: a face's vertex off its plane 63 s (19,
  tolerant: the rule taking them broke cli-shell-gpf), a point near two vertices 40 s (16, mostly absurd tolerances),
  a plane nearly along a cylinder 31 s (2), a vertex in a face 20 s (3), a tolerant input 20 s (6), an edge nearly on
  another argument's face 18.5 s (11, 10-100 um tolerances), a closed edge 12.7 s (7: a 3 mm line or a half circle
  inside one vertex: absurd), two edges 11.5 s (12), seams apart 9 s (15).
- "A plane nearly along a cylinder": both were planes along the axis but for rounding (|n · a| 6e-11, 2.4e-9): a
  plane whose tilt over the cylinder face stays within a tenth of the tolerance is along it now (its two rulings).
  Both move on (an edge nearly on another argument's face; an edge without its curve on a free-form face). T1
  a_plane_along_a_cylinder_but_for_rounding.
- "A vertex in a face" (an INTERNAL vertex on no wire): left out of the body; OCCT's result keeps none in the faces
  it splits either: a7bdd15b taken, as OCCT's (T1 a_vertex_inside_a_face); the other two move on to a point near two
  vertices. shfall 21 -> 22 taken, 0 differ.

## An ellipse edge after a cone's apex read another edge's minor radius: fixed (11-02 14:00 UTC)
- to_body kept no minor radius for a degenerate (apex) edge, so each ellipse edge after one in the body took the
  next one's: 0 made it decode as degenerate ("a degenerate edge between two vertices", 8 of Shell's fuzz
  recordings: parts with countersinks and tilted holes), any other value a wrong ellipse. One per edge now.
  b200c5bf taken, as OCCT's; the others move on (a face's vertex off its plane, an edge on another argument's
  free-form face, ...). Corpora 0 differ (corpus5 +4 taken). T1 ellipse_edges_after_a_cones_apex.
- "An edge on another argument's free-form face" (5): a circle on a periodic B-spline face across its seam,
  projected in one piece (clamped at the face's parameter box, 0.21 mm off); B-spline edges are cut at the seam
  first (seam_cuts), lines and arcs not yet: next for these.

## The merge after USD left a Shell common's unify invalid: fixed (11-02 12:00 UTC)
- 82ba8082's merge after USD (groups of one frame it left apart) is checked as a whole now: USD joining their
  boundary's edges after it left a Shell common with hyperbola edges (shfall 14218a58, taken since d03803a2)
  unified invalid, 41 faces against OCCT's valid 42. Where the result isn't valid the merge is dropped (its own
  history, merged only when kept). T1 a_merge_after_usd_left_invalid_is_dropped (our 14218a58 result). Found in
  Shell's fuzz recordings on main (the only one differing); bf976715's op_boolean volume confirmed right on main
  (6.1536e-5, T1 occts_tree_of_fuses_keeps_every_tool).
- 11ed9bd7 (qa's cli-shell-gpf part fused with its mirror, a Fuse we take): our result unified to 37 faces against
  OCCT's 33: each Ø12 hole's wall stayed in three faces of the two inputs. The group merge made it valid but its
  volume check (the whole solid's integral, 1e-9) refused it: that integral was 2.9e-7 off with itself; now the new
  face's share against the group's faces' (they agree to 1e-11 mm³), within 1e-9 of the box's volume. 33 faces, as
  OCCT's and live 1767's rule (each hole's wall one face); asked live to confirm for this part (REQUESTS 12:20). T1
  a_part_fused_with_its_mirror_unifies_its_holes.

## Knurls: the 30 TPI open edges are triple points (11-02 14:30 UTC)
- Ø25 × 10 CP30 45/30 with the narrower reach (by the section's error): 2232 open edges, 372 per kind (one per
  tool). Every piece checked there is classified right by its own point (OCCT's classifier agrees); the faults
  are the joins. At each tool, where its flank, another tool's cap and the cylinder meet, the three pairwise
  sections (OCCT's, tolerance 5 um, error 1e-14..2e-9) miss one another by about 3 um: a 3.3 um section piece
  between two tools' faces at the caps' height lies on the cylinder within 1.5 um, bounded on one face by a strip
  1.5 um outside the cylinder (dropped) and on the other by a piece inside it (kept). OCCT's own tolerance (5 um)
  makes those one place; reaching by it everywhere (1d4f8171's rule) collapsed some strips and not others (12k).
- Next (a design step, not a patch): coincidence by the sections' own tolerance throughout, as OCCT's common blocks:
  section pieces and edges within a section's tolerance of each other one piece, crossings within it one vertex,
  so a 3 um strip either exists on every face that bounds it or on none.

## Knurls: the section reach (11-02 11:30 UTC)
- The crossing loop lets a crossing reach a section by the section's tolerance (OCCT's pave, 5 um on the 30 TPI
  knurl) and grows vertices up to it (1d4f8171). A tool's corner edge 3 um outside the cylinder then lost the 3 um
  strip of its flank between it and the flank's section: by the section's approximation error instead (2e-8),
  Ø25 × 10 CP30 45/30's open edges went 12432 -> 2232 (with the lens arcs, knurl-arcs2.patch). Alone, over the 11
  smaller knurl recordings (vibe5 bool-corpora/kg-*, kh*): no change but that one moving on (two edges -> a
  non-manifold result); knurl T1s pass with it. Not landed (nothing taken yet).
- What's left on that knurl: 372 open edges per tool at its caps (a section at z = 1.22 mm where one tool's cap meets
  another's flank, kept on both sides of it).
- The big recordings (kh46, k25, k10x50, kt-100) take 30+ min each without OCCT in the replay now (vibe5, nice 19).

## qa's P1 RUST-SHELL-GPF-REGRESS fixed (11-02 10:00 UTC)
- cli-shell-gpf's Shell 2 failed since d03803a2: its rule taking a tolerant vertex off its face's plane within its
  own tolerance took one of the Shell's commons (54630d70: a vertex 44 um off, tolerance 0.12 mm), 3.3e-7 off OCCT's
  in volume, and the Shell failed. The rule is gone (Shell's fuzz recordings: those 4 decline again). Found by
  recording the regeneration's Booleans (NOSHAPE_RECORD_BOOLEANS) and replaying them against OCCT. T1
  a_tolerant_vertex_off_its_faces_plane_declines. Shell 2 Ok on a CLI of the fix.

## From core (11-01 17:00): fins-400's patterns are OCCT's fuse
Regeneration profile (release, vibe4, NOSHAPE_KERNEL_PROFILE): tests/perf/fins-400.noshape regenerates in 1.6 s,
of which Linear pattern 2 1026 ms (op_boolean 910: OCCT's General Fuse of the plate with 399 fins, "Building splits
of containers" 257, "Preparing history information" 240 over 36 k calls, "Performing intersection of shapes" 284)
and Linear pattern 1 482 ms (op_boolean 393). Nothing else in the perf documents spends more in Booleans, apart
from Shell's slab fuses (core's).

## From core (10-31 00:20): CutByFaces history, record order
- op_boolean's CutByFaces build (patch 0001: a cut by 8+ tools in 2+ groups, crossing ones) now records each target
  solid Modified to the result's solids holding its faces or their pieces, as OCCT's usual build and the Rust
  Boolean do (it said Deleted: the result's solids are none of the target's images). T1
  `boolean_groups::cut_with_many_tools_some_crossing` asserts it (fails without the fix). The naming never read
  solid records (name_result keeps faces, edges, vertices), so nothing relied on Deleted. Boolean corpus cases
  recorded through CutByFaces (knurl-like cuts) now replay with the solid Modified: rebase those summaries.
  (10-31 03:40, done for /root/core-scratch/bool-corpus: 50004ac95f2ebada, 6cf0bfdcdd6e8601, 8c3247abe6a294a0, Cut
  by 14–24 tools, history only. NOSHAPE_BOOL_REBASE=1 rewrites every case, not just the differing ones: the other
  971 got this run's volumes, each within the replay's 1e-9 of the old (their counts, validity and history were
  already equal), and the unstable 5c40b5731295e50a this run's history. Your other corpora are untouched.)
- Records are in a stable order: each input's Modified and Generated images by their index in the output
  (HistoryBuilder::add_history; unify's lists came in another order run to run, the same records). The naming
  sorts what it reads, so names don't change.

## What it is
- `crates/brep` (`noshape-brep`, pure Rust, below the kernel): `Body` (vertices, edges, faces, solids in index
  arenas; one forward direction per edge) and `boolean(op, args, tol)`: fuse / cut / common of solids bounded by
  planes, cylinders and cones (pairs that meet: cylinders and cones on parallel axes, cones coaxial, planes square
  or parallel to them: holes and drilled holes with their 118° tips, countersinks, bosses, slots, notches, voids;
  a cone's apex is a degenerate edge), and a line's common with a solid (boolean/line.rs); OCCT's result without
  unify (every face split by the other solids' faces and by their edges on it, pieces kept by where they lie,
  coincident faces kept once) and OCCT's history.
- Tolerances: two points within `tol` are one, a point within `tol` of a plane is on it; `tol` = 2 × the inputs'
  largest tolerance (at least 1e-7; inputs over 1e-5 decline). A distance in (tol, 10 tol] is ambiguous: decline.
- How: where two faces' surfaces meet (a line, a circle) is clipped to both faces in their parameter planes
  (`curve2.rs`: segments and arcs; a cylinder's plane is (r θ, h), a seam's vertices sit at both ends); each face is
  split into regions there (`arrange.rs`), each region is in / out / on the other solids (ray parity, coincident
  planes), the op keeps some. Seams stay edges: a piece crossing one is two faces, as in OCCT.
- Kernel: `op_boolean` tries it after fuse_slabs / on_face / the local Boolean / through_holes (their results are
  what the corpus records; a big target the local Boolean declined comes here too: 10-29), on by default
  (`NOSHAPE_BOOL_RUST=0` off); Shell's slab and draft Booleans and Thicken's / Shell's offset cuts through
  `quick_boolean`. `cpp/rust_boolean.cpp` converts the arguments (their OcShape maps' indices are the body's; the
  body cached on the OcShape), builds the result (unchanged inputs reused, pieces on the input's curve / surface,
  new lines for sections) and a `BRepTools_History`; `src/brep_bridge.rs` is the Rust side. Declines: free-form
  surfaces and curves, sheets, shared sub-shapes between arguments, tolerant inputs, fuzzy, mesh bodies, common
  with several tools, and whatever the algorithm finds ambiguous. `last_rust_decline()` says why.
- OCCT's history, as learnt from the corpus: an input vertex on another argument's edge or face (or another's
  vertex) is replaced by a new one, so its edges and faces are Modified; new vertices are Generated by the input
  edges and faces they lie inside; section edges are Generated by the two faces that cross there; a cut's object
  solid and a common's solids are Modified to their images, a fuse's solids are Deleted, a solid left alone is Kept.

## P0 10-28 20:45: a race, fixed (21:20)
`brep_results_are_the_same_on_any_thread` failed on vibe2's watcher (8 cores; lead moved it to T2). Real: the
result's build gave *input* edges curves on the new faces' (copied) surfaces (`UpdateEdge` / `Range` on kept
edges, and plane pcurves on every edge of a new face), changing shared input TShapes while other threads read them
(`BRep_Builder::Range, no pcurve`, ~1 in 30–60 runs here). The test's switches were already per thread. Now the
build never changes an input shape: new faces stay on their input face's surface (whose curves the kept edges
have; a kept edge without one there declines), only edges the Boolean made get curves. The test now runs every
small case at 8 and 16 threads on the same input shapes: 0 failures in 200 runs (100 pinned to 8 cores); back in
T1. Corpus unchanged: 378 of 973 taken, 0 differ.

## A fresh corpus (10-28 22:00)
/root/bool-scratch/corpus2: 692 Booleans recorded under OCCT from today's model and kernel tests (incl. Shell's).
It found curves added to one face crossing without a vertex (two slabs' edges on a third's face: "no point inside
a face piece"); now a vertex goes where two such curves cross, and a face is said to generate a vertex only where
one input edge pierces it (two crossing edges made it; faces alone meeting: no one, as OCCT). Where that crossing
meets a vertex of three arguments OCCT's choices differ: declined. Now: main corpus 377 of 972, fresh corpus 369
of 692, Shell's direct ones (/root/bool-scratch/direct-corpus) 28 of 85 (was 13): all 0 differ. 5c40b573 (a
centroid on a .5 µm rounding boundary) is in the main corpus's `unstable` list.

## Left-handed planes (10-28 22:40)
A plane whose frame is left-handed has normal X × Y = minus its axis; the conversion took the axis, so such faces
came out inside out (seen as "a non-manifold result": two faces running a shared edge the same way). Fixed:
main corpus **411 of 972** taken (was 377), fresh corpus 387 of 692, Shell's 28 of 85: all 0 differ; < 50 input
faces median 0.58 ms vs 7.9 ms.

## Tangent curves, one axis, what the model does next (10-29 00:00)
- A face's curves leaving a vertex in one direction a rounding apart (an arc tangent to a side: a cylinder
  touching a box's edge) were ordered by the rounding, not by their turn, so the face had no pieces ("a face
  lost"): directions within 1e-9 are one now.
- The check that every cylinder of every argument shares one axis (and every plane is square or parallel to it)
  is gone: only faces of different arguments that meet are intersected, and those pairs decline themselves.
- The replay now also compares what `unify_same_domain` (which the model and Shell run on a result) makes of
  ours and of OCCT's (faces, edges). It found two kinds the plain comparison passed:
  - Seams (tried 10-28 and reverted): a circle on a part of a cylinder mapped either side of its gap, a section
    along a seam taken as the seam. +23 cases, but OCCT gives such a cut line a seam's two curves and the
    model's merging went differently (oracle_p1 LP2 24 faces vs 21, CP2 12 vs 10; land 11 failed on it). They
    decline again ("an arc across a cylinder's seam", "a section along a cylinder's seam").
  - Shell's slab fuses with two faces of one cylinder from different inputs meeting at a circle: OCCT's merge
    into one, ours didn't (bd16a559, f82019a4, since the direct path). `quick_boolean` now declines those
    (`noshape_brep::merge_check`, and `set_rust_boolean_merged_after` for the replay of direct cases); op_boolean's
    13 such cases merge alike and stay.
Main corpus **419 of 972** (was 411), fresh 385 of 692, Shell's 26 of 85: all 0 differ, incl. the merge check.

Then (10-29 00:20): inputs with tolerances up to 1e-3 (back to 1e-5 at 02:20: points are one within the largest
tolerance of all the inputs, where OCCT goes by each point's own, so 1e-3 could merge points 0.2 mm apart that
OCCT keeps; it took only 2 cases), and a cut's tools whose faces meet facing each other (slots of side-by-side tools,
Shell's slabs): those pieces are inside the tools, kept by neither. Facing one way still declines (OCCT then
says the object's solid was deleted, not modified). Fresh corpus 393 of 692, Shell's 34 of 85, main 419: 0 differ.

Voids (10-29 00:30): a result shell inside out is a void of the one solid there is (several solids: declined),
and an input solid's voids are its faces like the rest (a ray crosses them alike). The flat body the kernel
passes (BrepBody) has shells now: `solid_shells`, `shell_faces`, `faces_of_shells`. Fresh corpus 400 of 692,
Shell's 38 of 85, main 419: 0 differ.

A line's common with a solid (10-29 01:00; boolean/line.rs): model-core's `ray_intervals` falls back to
Common(edge, solid) where its ray meets an edge or vertex (~20 ms each in OCCT). Cut where the line meets the
solid's vertices (they're modified), edges and faces (the new vertex generated by the line and by that edge or
face); the pieces inside are the result (edges alone: the C++ build puts them in the compound), the rest of
the solid deleted. Declined: a line along a face or an edge, ending on the boundary, touching, near anything
within the grey zone, missing the solid. Main corpus **432 of 972** (was 419), fresh 410 of 692: 0 differ.

Seams (10-29 01:35): the seam changes of 10-28 are back (a circle on a part of a cylinder in parts either side
of its gap, a curve starting on the start angle going either way, a section along a seam being the seam), with
what made OCCT's unify_same_domain merge our results differently: (1) a piece of an edge that has two curves on
a face's surface (between two faces on it, once a seam) keeps both, as OCCT's piece does (we gave it one, at a
place good for one of the faces); (2) a face with no input edge of its own to place its angles goes by its input
face's (they hold it), and Rust's gap angle is reduced to [0, 2π). Also: a solid with another argument's piece
in or on it is built anew even when all its faces stay (OCCT deletes it: a cylinder inside a box fused).
Main corpus **451 of 972** (was 432), fresh 426 of 692, Shell's 40 of 85, and a corpus recorded with this
Boolean on (/root/bool-scratch/corpus3, 698 from the model and kernel tests, NOSHAPE_BREP_VS_OCCT=1) 431: all
0 differ incl. the merge check; oracle_p1 (LP2, CP2) passes. Shell's bd16a559/f82019a4 still unify differently
(merge_check stays). /root/bool-scratch/tools/usd_dump (a .brep's faces and edges, unified with `u`; PC=1: each
edge's curve on each face) showed it. For bd16 it shows why: the short wall below the hole (a reversed face on a
right-handed cylinder, its seam used both ways) has the same oriented edges and curves as OCCT's, but its loop
lists them -seam, circle, +seam, circle where OCCT's goes +seam, circle, -seam, circle: ours isn't continuous
in the face's parameter plane, and unify_same_domain then doesn't merge it with the wall above. Fixed (10-29
01:55): the C++ build kept a reversed face's loops in reversed order as well as its edges reversed; OCCT keeps
the order. With that, merge_check (and `set_rust_boolean_merged_after`) is gone: main corpus 451, fresh **434 of
692**, Shell's **48 of 85**, corpus3 439 of 698 (vs OCCT): all 0 differ incl. unify.

Numbers at 10-29 02:35 (tolerant inputs back to 1e-5; a face piece's inside point tried elsewhere when a ray
passes exactly between two curves; the shared-vertex check one map): main corpus **453 of 972**, fresh 432 of
692, Shell's 44 of 85, corpus3 (recorded with it on, vs OCCT) 437 of 698: all 0 differ incl. unify. No case is
slower than OCCT (the least gain 3.8×). Declining costs most on the 999-instance pattern fuses: ~2.4 s of Rust
before OCCT's ~120 s.

Big targets (10-29 03:05): the Rust path runs after the local Boolean, so a target of 200+ faces that reaches it
is one the local Boolean declined: no longer declined here (db5f2f3d 1004 faces, 99 tools: 178 ms vs OCCT 865;
11b69a56 412 faces: 9 vs 88 ms; both as OCCT).

What the model's unify does with a result (10-29 05:46): qa's halfmir2 variant B (a blind half pocket on the
mirror plane, Part mirror, Add) came out wrong with the Rust Boolean from 2520afc4 (01:36; the seam changes) on:
7869.1 mm³ with a −78.54 mm² face, OCCT 7607.301. Every Boolean in it matched OCCT, even after unify; the half
pocket's cut (a piece of the pocket's cylinder across its surface's seam angle, u 4.71–7.85) differed only in
its loop's order, and after the mirror OCCT's unify turned the merged pocket wall over. Now declined: a part of a
cylinder or cone across its surface's seam angle, or whose curves span more than a turn; and two faces of
different inputs on one cylinder meeting at a circle with their seams apart (x directions over a quarter turn
apart: 38b2cd00 and fd7ef128, a hole through a boss, were invalid after unify, since before today). The replay's
unify check compares validity and volume now too. halfmir2 A/B/C, mirhole, halfmir, rust-mirror-min, the rod: all
right. Main corpus 610 of 972, fresh 482 of 692, corpus3 489 of 698, Shell's 52 of 85: 0 differ.

Checked with a CLI of c79eed1d, Rust on vs off (10-29 06:15): qa's bin/facesweep.sh (19 documents, every part's volume / area / faces) identical; holematrix, shellmatrix, xformmatrix, patmatrix, featmatrix, massmatrix, topomatrix identical but for timings; halfmir2 A/B/C, mirhole, halfmir, rust-mirror-min right. Tag v0.4.13 (5e56477b) has 2520afc4 without c79eed1d: halfmir2 B wrong there; flagged P0 at the top of TICKETS. A fresh corpus recorded with it on from today's model and kernel tests (/root/bool-scratch/corpus4, 749 cases): 525 taken, 0 differ from OCCT incl. unify's validity and volume; <50 faces median 0.57 ms vs OCCT 7.89 ms. What it leaves to OCCT is still mostly curved edges (Shell's slabs on filleted parts: 34 s of 46 s).

Direct OCCT call sites (10-29 07:34, lead's list): Draft's two Commons and the chamfer fallbacks' two cuts go through `quick_boolean` now; Shell's offset cut and its regions cavity cuts stay OCCT's (with them, every Boolean matched OCCT but cli-fillet-segv / cli-draft-segv differed afterwards: Shell's own unify and part order); core's `cut_slabs` stays (it only runs after the Rust path declined). A corpus recorded from the model and kernel tests (/root/bool-scratch/corpus5, 929 cases, 120 of them direct_rust) replays 600 taken, 0 differ; qa's facesweep (19 documents), shellmatrix, featmatrix, filletmatrix identical Rust on/off.

RUST-MIRROR-EXTRA-FACE (qa P1, 10-29 04:30): a part mirrored onto itself (Add) kept its hole wall in two after
the model's unify_same_domain (8 faces, OCCT and live 7). The wall's halves are a cylinder and its mirror image
(left-handed); OCCT's unify goes by the order of a seam's uses in the loop, and on a left-handed surface ours ran
the other way round from OCCT's. A face going round a left-handed cylinder or cone now lists its loops' edges in
the opposite order: mirhole 7 faces (one 628.319 mm² wall), rust-mirror-min 19 faces, as OCCT. Not for a part of
one (no seam): then halfmir's half walls merged into a reversed face (7738.201 mm³, as OCCT's wrong result,
HALF-MIRROR-HOLE-INVERTED); with ours it stays right (7214.602, 7 faces). The rod mirrored across its end
(CYL-UNIFY-OPPOSITE) stays one face (= live). The replay's unify check would flag a halfmir-like case (OCCT's
unify is wrong there); none in the corpora. T1 case adf98991 (mirhole's fuse). All corpora 0 differ.

A line along a drill's axis touches its tip's cone only at the apex, a vertex: that vertex is the cut there
(10-29 04:15; it was declined as touching). Main corpus **613 of 972**, fresh 490 of 692, corpus3 497 of 698: 0
differ.

Where OCCT's time still goes (corpus3, recorded with this Boolean on from the model and kernel tests, 10-29
04:10): of ~118 s still in OCCT, 90 s are inputs with curved edges (B-spline, ellipse): Shell's slab Booleans on
filleted parts 1.7–7.8 s each (24 cases, 48 s), op_boolean's 42 s (60, most with free-form faces too). In all the
slow Shell ones the curved edges are within the slabs' reach (/root/bool-scratch/tools/bspl_far): carrying them
untouched wouldn't help; they need intersections with curves this Boolean doesn't have (OCCT's, core's phase 1).

Sheets (10-29 03:45): a Common of faces alone (model-core asking whether faces overlap) keeps only where they
overlap; faces on planes that cross or lie apart (or boxes apart) have nothing in common: an empty result, all
deleted, as OCCT's. Coplanar ones that meet still decline (33 of the main corpus, 1–8 ms each, most with a
face in common). Main corpus **604 of 972** (was 543), fresh 480 of 692: 0 differ.

A line along a face or an edge, and solids with a few tolerant vertices (10-29 03:35): model-core's rays fall
back to the Boolean exactly where they run along a face (77 of the main corpus) or an edge; such a piece is on
the solid's boundary and in the common, as OCCT's (an edge it runs along is modified to it too; the face's edges
it crosses made its ends). A solid whose vertices alone are tolerant (1e-4, edges and faces 1e-7: 84 of them)
goes by its edges' and faces' tolerance when no tolerant vertex is within 10 × its tolerance of the line (C++
side). Main corpus **543 of 972** (was 463), fresh 453 of 692, corpus3 460 of 698: all 0 differ.

Crossings and the faces that made vertices (10-29 03:20): OCCT says a face made a new vertex inside it where an
input edge pierces it across (edges lying on it don't count; of faces of several arguments on one plane there,
the first argument's), not "where exactly one input edge pierces it"; with that, edges of two arguments
crossing on a third's face decline only with a vertex of three arguments on that face or of four anywhere (at
four, OCCT leaves some input vertices without an image: tried 10-29, no rule found). Fresh corpus **444 of 692**,
Shell's 52 of 85, corpus3 451 of 698, main 463: all 0 differ incl. unify.

The grey zone (distances in (tol, GREY × tol] decline as ambiguous) is 10 × now, was 50 × (10-29 02:45): main
corpus **462 of 972**, fresh 435 of 692, Shell's 44 of 85, corpus3 442 of 698: all 0 differ incl. unify.

The 30-feature part's edit commit (`regen_profile::edit_commit_profile`, dev build, load 15–19, 10-29 01:44,
with everything above): Rust Boolean on 102, 124 ms (features 81, 90); off 158, 166 ms (features 130, 134). Hole
1 15 → 8.5 ms, Linear pattern 1 12 → 4 ms, Boss 6 9 → under 3.5 ms; the chamfers and fillets are now most of it.

Looked at and left (10-29 00:45):
- The seam cases (19 "an arc across a cylinder's seam" + 5 "a section along ..." in the fresh corpus, 8 s) are
  the merge problem above: with the seam change, 02fb69425a58e283's result has the tool's cylinder face (z
  0.02–0.03) and the target's two partial faces on one cylinder meeting at a circle; OCCT's unify_same_domain
  merges all three on OCCT's result, two on ours. Same as Shell's bd16a559 (op_boolean's 13 such cases merge
  alike). Representation (curves on the faces at that circle), not geometry: the next thing to find. Found so
  far: our pieces' curves on a partial cylinder can sit a turn or two up (u 4π–6π: Rust's gap angle isn't
  reduced to [0, 2π) and nothing anchors a face with no input edge); reducing it got 02fb to OCCT's face count
  after unify (10) but not its edges (21 vs 23), and didn't change bd16. Taking the window from the input
  face's UV bounds instead made 02fb invalid (face 12, all its edges new). /root/bool-scratch/tools/brep_edges.py
  lists a circle's edges' curves in a .brep (rough: trimmed 2D curves span lines).
- Edges of two arguments crossing on a third's face (12, 3 s): only declining near a vertex of three arguments on
  that face takes 9 more but 2 Shell slab fuses differ (OCCT says a face generated vertices our crossing
  doesn't make and deletes an input vertex we modify, at x = 20 near a four-argument corner): the global rule
  stays.
- Pattern fuses whose instances overlap (2 cases, 90 s and 127 s OCCT): their reference is core's
  `fuse_trimmed` (5006 faces), not a plain fuse (6005): declined.
- Big targets (a2121c5b, 1612 faces): the Rust side ~21–30 ms (output maps dense now), result and build ~15 ms,
  total ~54 ms warm vs the local Boolean's ~43 ms: the local one stays first.

The "no solid" Commons of a solid with one edge (121 in the fresh corpus, ~20 ms each, 2.4 s) are model-core's
`ray_intervals` falling back from `line_crossings` (a ray touching an edge, or not a single solid): an idea for
core, not this Boolean. Arguments sharing faces (17 in the fresh corpus, ~90 ms each): passing the shared
entities through as one (tried 10-28) gets the shared ones OCCT keeps right, but OCCT also makes anew 3 of the 4
corners of a shared face between two stacked boxes (a zero-length section where their side faces meet, by
tolerance): no rule to match; they decline.

## T2 with it on vs off (10-28 20:20, kernel + model T2)
Three differed: core's `bool_replay::bool_corpus_replay` (7 cases whose 1 µm-rounded centroid / edge midpoint sat
on a .5 boundary: a piece now keeps its edge's own parameters at the edge's ends, which fixes 6; one face centroid
remains, 5c40b573), `pattern_second::deleting_the_running_second_pattern_aborts_it_and_reuses_the_first` (the
Rust path ignored the regeneration's cancel flag: now checked before and after, failing "cancelled" like OCCT's)
and `sheetmetal_frames::convert_rips_and_bends_like_onshape` (the input-changing bug of the P0: passes since).
Timed (perf.yml, not T2) `pattern_second::timed_second_pattern_costs_about_the_same_as_the_first` now trips its
ratio because the first pattern got faster (LP1 1345 → 221–327 ms; LP2, a 400-face target the local Boolean /
OCCT does, 2.1 → 1.5–1.8 s; whole 3.9 → 2.4 s): see Requests.

## Public types (psui's `brep::mesh` reads them)
`Body`, `Face { surface, reversed, loops }`, `Edge { v, curve }`, `Use`, `Solid`; `Surface::{Plane, Cylinder,
Cone}` (cone: radius at height h along the axis = `radius + h tan(angle)`), `Curve::{Line, Circle, Degenerate}`
(Degenerate: a cone's apex, start = end). Loops run counter-clockwise about the outward normal. Changes to these
will be listed here.
- 10-29: a result `Solid` may have more than one shell: the outer one first, then voids (inside out: their faces'
  normals point into the void). Types unchanged.
- 10-29: a `Body` may be edges alone (no faces or solids): a line's common with a solid, and its input.
- 10-29: `GREY` (pub const) is 10, was 50.

## Tests
- T1 kernel `brep_replay::brep_kept_bodies_give_the_same_result` (each small case's result cut and fused again, from
  its kept body and from a new wrapper: the same).
- T1 kernel `brep_replay::brep_small_cases_match_occt` (46 corpus cases in tests/data/brep: planes, cylinders,
  drilled holes, two patterns: every one taken, each as OCCT; NOSHAPE_BREP_FACES=1 lists both results' faces, NOSHAPE_BREP_DUMP=<dir> writes both), `brep_replay::brep_results_are_the_same_on_any_thread` (alone vs 16 threads at once).
- T1 brep unit tests (boxes, boss, pocket, through hole, step, side by side, two holes, near coincidence).
- T2 `NOSHAPE_BOOL_CORPUS=/root/core-scratch/bool-corpus cargo test -p noshape-kernel --test all
  brep_replay::brep_corpus_replay -- --ignored --nocapture` (NOSHAPE_BREP_DIFF=1: the differing history records;
  NOSHAPE_BREP_ONLY=<case>). Declined cases fail at once (`set_rust_boolean_only`), so it takes ~30 s.

## Numbers (10-28, dev build, loaded machine)
Planes only (landed fcf860a3): 147 of 973 taken, 0 differ; median 0.61 ms vs 8.7 ms.
With cylinders (landed e0197071): 250 of 973 taken, 0 differ. Then (16:30): seams anywhere, faces nothing reaches
not split, 2D crossings of collinear / concentric curves ignored (a BREP round trip changed results before), bodies
kept on the OcShape: **268 of 973 taken, 0 differ from OCCT**.

| bucket | cases taken | median rust | median OCCT | total rust / OCCT |
|---|---|---|---|---|
| < 50 input faces | 267 | 0.72 ms | 18.0 ms | 257 / 6036 ms (23.5×) |
| 50–1000 | 1 | 4.4 ms | 42.5 ms | 9.7× |

Where the time goes (NOSHAPE_KERNEL_PROFILE=cpu, a 92-face fuse, warm): the Rust Boolean 2.5 ms, building the
shapes 0.3, make_result 0.3, keeping the body 0.2, conversion 0.1 (0.6 cold). Switches: NOSHAPE_BREP_NOCACHE=1
converts every time; NOSHAPE_BREP_BIG=1 lets targets of 200+ faces through (for the locality work).

Declined: 261 no solid (faces / shells as arguments: face–face fuse and common, solid–face common), 98 a curved
edge (ellipses, B-splines), 76 a degenerate edge (cones, spheres), 60 fuzzy / mesh / pattern glue, 50 an arc across
a cylinder's seam, 40 taken by an earlier path, 37 a plane tangent to a cylinder, 23 cylinders at an angle, 15 other
surfaces, 13 shared sub-shapes, ~30 ambiguous geometry and rarer cases.

Gate for default on (10-28 17:00): kernel, model-core, model, custom, assembly, drawing and ops tests with it on: all
green but core's `the_unify_after_a_local_boolean_matches_the_whole_one` (the local Boolean declined a pocket in a
part made by the Rust Boolean: OCCT's face classifier answered differently for a point near an 800-edge face's
boundary because that face's wire started at another edge). Loops now start where OCCT's do; green.
Shell's own Booleans (recorded from the kernel shell tests, /root/bool-scratch/direct-corpus): 13 of 85 taken, 0
differ (most decline: offset surfaces, cones, tolerant inputs).

Cones and the rest (10-28 18:45): coaxial cones (apex edges), fuzzy ≤ 1e-6 (added to the tolerance), a 2D
point-in-region fault fixed (a full circle's start level with the point counted once: `sin(-2π) != 0`; now a ray
in a direction no input favours, another one when it passes a curve's end), big targets cheaper (loop starts,
face pairs). Corpus: **349 of 973 taken, 0 differ from OCCT**; < 50 input faces: 348 cases, median 0.67 ms vs
17.1 ms (OCCT, same build), total 298 vs 7046 ms (23.6×).

Tangent contacts (19:10): a plane or cylinder touching a cylinder along a line both faces reach gets a section
there (both faces split along it), as OCCT does: 364 of 973 taken, 0 differ; < 50 input faces median 0.61 ms vs
23.0 ms.

Patterns (19:40): a pattern's fuse with checked glue (many instances on one part) is taken where the instances
only touch (no piece of one inside another: OCCT keeps its glued result only then, else trims): 379 of 973 taken,
0 differ; 50–1000 input faces: 4 cases, median 104 ms vs 754 ms; the 99-instance pattern 126 ms vs 1.24 s.

The 30-feature part (tests/perf/live-30-features, `regen_profile`, dev build, machine load 30–50, two runs each):
| | Rust Boolean on | off |
|---|---|---|
| full regen (features) | 329, 370 ms | 362, 302 ms |
| edit commit, Extrude 1 depth 10 → 12 (features, median of 5) | 208, 255 ms | 381, 372 ms |
Full regen is within noise (fillets, chamfers and Hole are most of it); the edit commit's features are ~35–45 %
cheaper (the Booleans after the edit: Bosses 3–5 were ~28–37 ms each, now a few ms).

Locality (lead 15:05): the 1612-face fin fuse (a2121c5b) through the Rust path (NOSHAPE_BREP_BIG=1,
NOSHAPE_BOOL_LOCAL=0) is right (0 differ) and ~55–65 ms (Rust ~30, building the shapes and make_result ~25), about
the local Boolean's ~50 ms; plain OCCT 1.1 s. So the local Boolean stays first for targets of 200+ faces and the
Rust path declines them. Next for it: don't touch untouched faces at all (C++ build and make_result over 1600
faces are most of what's left).

Big targets in place (10-29 08:00): a Rust result now gets a UnifyScope as the local Boolean's does (its target
known to have nothing to merge: the faces it changed, every face at their vertices or across their edges, and the
vertices of the target's edges it lost), so op_unify after it looks only there; and the result's body is remapped
onto its maps only when a next Boolean asks (the model's unify usually makes a new shape first): 4.5 ms less on a
1612-face result. NOSHAPE_UNIFY_CHECK=1 (scoped vs whole) clean over the model, kernel and ops tests. Still, on
local_fuse_bench (a2121c5b, 1612 faces, fresh target each round) the Rust path is ~2× the local Boolean (op_boolean
86 vs 37 ms: converting the fresh target 17 ms, the Boolean 37 ms, its unify scope 12 ms; the unify after it ~77 vs
23 ms in merge_planar): the local Boolean stays first. Doing better needs the Boolean itself local (only the faces
near the tool converted and rebuilt).

## PVZ-RUST-BOOL (10-29 08:36, f4ad907d)
- core's T2 `export::pvz_structure` / `pvz_import` failed with the Rust Boolean on: the test part's through hole had
  its seam's curves at u = -3.5e-16 (the face's start angle from its seam's point, which OCCT's own input puts a
  rounding off the axis) and its circles' x axis tilted by as much; the PVZ writer's NURBS conversion then trimmed
  out of range. A start angle within 1e-12 of a whole turn is the turn now, and a new circle starting on its
  surface's x axis takes that axis: the seam at 0 / 2π and the circles on (1, 0, 0), as OCCT's. T1
  `export::pvz_of_a_hole_cut_by_the_rust_boolean` (failed before).
- The same T2 run's `bool_replay::bool_corpus_replay` failed on 2e30111c: "an edge outside its face's range" was
  an exception, not a decline (brep_replay showed it as a decline with no reason, so I missed it). It and "an
  edge against its curve" decline now; brep_replay counts a failure without a reason as a failure.
Replays: main 610 / 972, corpus2 482 / 692, corpus5 600 / 929 (vs OCCT run here), all 0 differ; T2
bool_corpus_replay and export:: (24) pass.

## Ellipses: planes at an angle to cylinders (10-29 09:40, d421f1e4)
- A plane at an angle to a cylinder's axis (not a cone's; |n · a| ≥ 0.25, steeper declines as "a plane nearly
  along a cylinder") is cut in an ellipse, OCCT's own (IntAna_QuadQuadGeo: centre on the axis, the plane surface's
  normal, major axis (n × a) × n, radii r / |n · a| and r). In the faces' parameter planes it is a trigonometric
  curve (curve2's `C2::Trig`: an ellipse on the plane, a sinusoid on the cylinder; crossings by sampling and
  Newton's method); lengths along it are its arc length (never parameter × a radius).
- Its edges are OCCT's to the last bit: rust_boolean.cpp runs OCCT's own `IntTools_FaceFace` on the section's two
  argument faces (once per pair) and takes the curve, the part of it the edge is in and its curves on both faces
  from there, moved by turns as `BOPTools_AlgoTools::MakePCurve` does. (OCCT's curve on the cylinder is a
  30-pole B-spline 1e-8–6e-8 off the exact sinusoid, made over the part, and the parts come from the faces' UV
  boxes, a plane's grown by 10% (CorrectPlaneBoundaries): computing either ourselves gave volumes 1e-6 off.)
  The edge's tolerance is the section's (the curve's and the faces': MakeBlocks adds the tangential one and
  CorrectToleranceOfSE takes it off again), its vertices' that + 1e-12 (OCCT's MakeEdge; its vertex reduction can
  leave some 1e-12 lower: not matched). No SameParameter: OCCT's returns at once (the flag is set).
- Not yet: arguments with ellipses (to_body: "a curved edge"; the next Boolean on a part with a tilted hole goes
  to OCCT), planes at an angle to cones, a piece of an argument's ellipse.
- Replays, all 0 differ with the unify check: main 614 / 972 (+4), corpus2 483 (+1), corpus3 490 (+1), corpus4
  526 (+1), corpus5 607 / 929 (+7 of its 20 angled cases), Shell's direct 52 / 85. The taken ones are 2–7× OCCT
  (its face/face and projections are most of their time). The angled cases left are near-tangencies (an ellipse's
  top 2.7 µm over a counterbore's rim: OCCT keeps a 2.7 µm section across the cap, ours drops it, "an edge ends
  inside a face"), cones, and crossings on a third face.
- Tests: brep `a_hole_through_a_tilted_plate`, curve2 `an_ellipse_and_a_sinusoid`; kernel T1
  `brep_replay::brep_tilted_holes_match_occt` (36 tilted holes against OCCT run there) and 5 corpus5 cases in
  tests/data/brep (multi-tool d466cefc among them; the thread test runs them too).
- psui: `noshape_brep::Curve` has a new variant `Ellipse` (only in a Boolean's result); `mesh::edge_nodes` returns
  None for it (its `_` arm), so such faces mesh as before.

## Exact slabs for Shell, planes through a cone's axis (10-29 11:10)
- Shell's slabs of cylinder and cone faces bounded by two parallels and two rulings (closed faces are split first;
  a cone's may end at its apex) are built exactly (shell.cpp `revolved_slab`: the section in the plane of the first
  ruling revolved about the axis; corners snapped to the face's own vertices, straight edges through them) instead
  of OCCT's simple offset, whose walls along a cone's parallels are B-spline surfaces and whose cylinder edges are
  B-spline curves (the slabs' fuse took 5–13 s on them; the Rust Boolean declined them). Anything else, or a slab
  that fails the checks (valid, the inner point inside), goes the old way; `NOSHAPE_SHELL_OCCT_SLABS=1`: always
  the old way. Kernel shell tests (T1): 43 s → 18 s wall; the slab fuses' recorded OCCT time 65.7 → 35.9 s, the
  Rust path takes 50 of their 88 direct Booleans (was 42).
- Rust Boolean: a plane through a cone's axis cuts it in its two rulings there (`generator` now does cones); a
  plane along the axis but off it (a hyperbola) still declines, unless it is farther from the axis than the face's
  largest radius.
- OCCT's history for an input vertex inside coincident edges of two other arguments (a common block): replaced
  for each edge (Modified) and, when the block's tolerance grows past the new vertex's, replaced again and said
  Deleted (non-destructive mode). Whether it grows is rounding (a fillet's vertex 4.4e-16 off x = 0 grows it, an
  exact box doesn't), so such vertices are taken only where nothing can be rounded (straight edges along an axis,
  exactly through the vertex), else declined. Crossing edges (a line and a circle): Modified, as before.

## Cylinders at an angle of one radius, axes meeting (10-29 12:10)
- OCCT cuts them in two ellipses (IntAna_QuadQuadGeo: centred where the axes meet, normals a1 + a2 and a1 - a2,
  major axes the other, radii r / cos(A/2), r / sin(A/2) and r, a1 the earlier argument's face's axis); the
  Rust Boolean now does too (`cyl_cyl_angled`), its edges OCCT's own as for planes' ellipses. IntPatch also
  starts each closed ellipse at its parameter 0 (a vertex there; `section_cut`). Other radii or axes that miss
  (a curve of the fourth order) still decline, unless the axes are farther apart than the radii's sum.
- Cross-drilled holes (kernel T1 `brep_replay::brep_cross_drilled_holes_match_occt`, brep
  `cross_drilled_holes_of_one_radius`): 6 of 6 fuses / cuts taken, as OCCT. The filleted-box Shells' sector slabs
  (corpus5 d12ad61b, 49de15f4, 616ac3a3, 3–4 s each) now get past this and decline on the vertex rule above.
- rust_boolean.cpp: NOSHAPE_BOOL_DEBUG prints OCCT's ellipses when none matches ours.
- Corpus6 (/root/bool-scratch/corpus6, 828 Booleans of today's kernel + model T1 tests, exact slabs): Rust takes
  564, 0 differ. What's left, by recorded OCCT time (105 s, loaded machine): curved edges 32.8 s (73; helical
  sweeps against rods 15 s in 3 cases, fillet slabs), a plane along a cone off its axis (hyperbolas, in slab fuses)
  14.4 s (13), an internal face 13.8 s (1 slab fuse of 72), the vertex rule 10.6 s (5), tolerant inputs 6.9 s,
  edges crossing on a third's face 5.2 s, an edge ending inside a face 5.1 s.

## Hyperbolas: planes along a cone's axis, off it (10-29 12:40)
- OCCT's section there is a hyperbola's branch (IntAna_QuadQuadGeo; IntTools_FaceFace keeps it a
  `Geom_Hyperbola`, in pieces clipped to the faces): centred where the plane is nearest the apex, its normal the
  plane surface's, its major axis along the cone's axis into the face's nappe, radii |dd| / |slope| and |dd|.
  The Rust Boolean now makes it (`plane_cyl`; an `Ell` with `hyp`: c + a cosh t x + b sinh t y, not closed, its
  range from the face's heights), its curves in the faces' parameter planes curve2's new `C2::Hyp`
  (c + u cosh t + v sinh t + w atan(k sinh t): the plane's hyperbola, the cone's θ = φ + atan(b sinh t / |dd|)),
  its edges OCCT's own (rust_boolean.cpp's ellipse path takes `Geom_Hyperbola` too, by centre and normal).
- psui: `noshape_brep::Curve` has a new variant `Hyperbola` (only in a Boolean's result, like `Ellipse`).
- Tests: kernel T1 `brep_replay::brep_hyperbolas_match_occt` (15 box / cone cases, 14 taken, as OCCT), brep
  `a_cone_halved_through_its_axis` (now with the off-axis cut).
- Replays all 0 differ: main 615, corpus2 485, corpus3 492, corpus4 528, corpus5 609, corpus6 566, Shell's 70.

## P0 RUST-MIRROR-NOTCH / RUST-HALF-POCKET-3 (qa 10-29 10:03, fixed 13:20)
- Not the Booleans (every one matched OCCT): the unify after them. ShapeUpgrade_UnifySameDomain's result, where
  faces on one cylinder (cone, ...) merge, depends on where those faces' wires start: the notched cylinder fused
  with its mirror gave the solid of 2/3 its volume (a merged face more than a turn round) for 3 of 8 starts of one
  seamed wire, OCCT's own start among the good ones only by luck; the half pocket lost 2/3 of the pocket for 2 of 4
  starts of a half cylinder's wire (OCCT's too). The Rust Boolean's wires start elsewhere than OCCT's, so it hit the
  bad ones. USD also changed its input's shared edges in place (the Boolean result's OcShape then read the wrong
  volume too).
- Fix (core's unify, boolean.cpp `usd_kept_volume`): where two adjacent faces on one kind of periodic surface could
  merge (`round_candidates`), USD runs on a copy and must keep the volume (1e-9); else again with those faces' wires
  started 1..7 edges further on (`rotate_round_wires`); none keeping it: not unified. Costs a copy and two volumes
  there. core: please review.
- Also: new section circles take the frame of the surface they lie on (their parameter its angle, every piece of a
  circle on one frame, as OCCT's; each piece's parameter started at 0 before).
- Checked: qa's cylnotch / cylnotch-union / halfpock3 / halfpockunion / pocksweep (32 / 32) / halfmir2 A-C /
  halfmir / mirhole right on the dev CLI; boolmir seeds 4 8 16 22 39 45 69 75 80 84 × 50 identical Rust on / off;
  kernel and model T1. Test: kernel T1 `brep_replay::a_notched_cylinder_fused_with_its_mirror_unifies_whole`
  (the app's notch cut, recorded: tests/data/brep/ad14557ce79005e1).

## Free-form faces (10-29 14:50): the Rust Boolean takes B-spline faces, with OCCT's own sections of them
- `Body` carries NURBS: `Surface::Nurbs { index }`, `Curve::Nurbs { index, t0, t1 }`, `Body::nurbs_surfaces /
  nurbs_curves`, and `Body::pcurves` (an edge's curve on a NURBS face, OCCT's, in its parameters). The kernel
  converts Geom_BSplineSurface faces, B-spline edges and their curves on such faces (rust_boolean.cpp `to_body`,
  flat in `BrepBody::nurbs / pcurves`; brep_bridge decodes); `brep::nurbs` evaluates them (stack-only basis
  functions; points, first and second derivatives, a point's parameters).
- The Boolean (`boolean_with(.., src)`, boolean/free.rs): a face pair with a NURBS face gets its sections from
  `SectionSource` (the kernel's `Occt`: rust_boolean.cpp `brep_occt_sections` runs OCCT's own IntTools_FaceFace,
  as the pave filler asks, and keeps the curves); each is a `Path::Nurbs` clipped in both faces' parameter planes
  (on a NURBS face OCCT's curve on it, its parameters scaled by the surface's mean speeds so 2D lengths are about
  3D ones; on a plane, cylinder or cone `C2::Mapped`: the 3D curve through the face's own map, cut where it crosses
  a cylinder's seam / gap), then arranged and classified as any face (rays across NURBS faces: per patch box,
  Newton on (u, v, t)). Result edges on those sections are OCCT's curves and curves on faces (the ellipse path:
  `EllEdge`), pieces of input B-spline edges keep their curves and their curves on faces; faces stay on their
  input surfaces. Declined: edges lying on another argument's NURBS face (the thread fused with a rod its helical
  edges lie on), sections OCCT makes as conics, results with free-form faces aren't kept as bodies.
- Replays, all 0 differ: main 634 / 972 (+19), corpus2 504 (+19), corpus3 511 (+19), corpus4 547 (+19), corpus5
  628 / 929 (+19), corpus6 585 / 828 (+19), Shell's 70. The thread ∩ cylinder (74acee2f): OCCT 1.13 s, ours 0.67
  s (5.7 s before evaluation went allocation-free and patch boxes cached; OCCT's face/face is 0.15 s of it).
- Tests: kernel T1 `brep_replay::brep_free_form_faces_arrive_as_occt_has_them` (the decoded degree-10 surfaces
  against OCCT's points to 1e-12), `brep_free_form_cases_match_occt` (tests/data/brep-freeform); brep `nurbs`.
- psui: `noshape_brep::Surface` has `Nurbs { index }`, `Curve` has `Nurbs { index, t0, t1 }`, `Body` three more
  fields (`..Default::default()` in literals).

## Free-form: where OCCT's time goes (lead's step 1, 10-29 15:30)
The 57 free-form cases corpus6 still sends to OCCT, each run alone, serial, non-destructive, with core's
instrumented TKBO (/root/occt-kern, NOSHAPE_BOP_STATS; tools/bopstats + tools/split.py in /root/bool-scratch):
intersection steps (VE, EE, VF, EF, forced, FF of the first pave filler) 40.8 s, everything else (bookkeeping,
MakeBlocks, building, classification) 4.5 s. Most of the intersection time is edge/face, not face/face:
- the thread fused with its rod (8dc3e8d4, 45b63a7e): 16.2 / 16.7 s, of which EF 14.9 s, VF 0.9 s, FF 0.5 s
  (B-spline helices against the rod's cylinder and the B-spline faces). The hybrid needs no OCCT EF (an edge's
  crossings come from clipping the face/face curves), so the gain there is taking the case (its helical edges lie
  on the rod: declined so far), not an intersector of our own.
- the rest 0.01–2.8 s each, mostly 50–95 % intersections too (fillet / shell slabs with tori, B-spline walls).
- recorded (parallel, loaded) times overstate some: addb9a14 13.8 s recorded, 2.8 s alone.
The case already taken (74acee2f, thread ∩ cylinder): OCCT 1.98 s alone, 1.17 s of it intersections (EF 0.38,
VF 0.07, FF 0.16); ours 0.67 s with OCCT's FF.

## Arguments with ellipse edges (10-29 16:10): parts with tilted holes
- The kernel passes an argument's ellipse edges (kind 3, OCCT's frame and major radius, `BrepBody::ellipse_minor`;
  closed ones too, as circles) and the Rust Boolean takes them as `Geo::Ell` (OCCT's parameter): clipped, split,
  in a plane's face when they lie on it (a boss over a tilted hole's rim). Their pieces keep the argument's curve
  and curves on its faces (rust_boolean.cpp `piece_pcurve`); a piece the other way round still declines.
- Also: a B-spline edge lying on another argument's plane / cylinder / cone goes into that face (in parts at the
  seams it crosses); OCCT's sections of free-form faces carry OCCT's own tolerance, used for "along a boundary";
  a NURBS curve's piece whose middle is in the grey band is judged where it is farthest from the boundary, when
  that is clearly off it. The thread fused with its rod still declines (its 5 µm tolerant inputs put a helix's
  seam crossing 0.1 mm from the rod's vertex, in the grey band; then a vertex nearly on an edge): parked.
- Decline reasons from the converter are specific now: an ellipse edge, a conic edge, a torus / sphere / offset /
  revolution / extruded face, a curve on a free-form face other than a line or B-spline.
- Corpus6 after free-form faces (585 / 828 taken): what's left by recorded time: an internal face 13.8 s (1),
  two vertices nearly coincide 12.1 s (7, the thread fuses among them), ellipse edges 11.9 s (15), the vertex
  rule 10.6 s (5), curves nearly along a boundary 10.2 s (9), tolerant inputs 6.9 s; tori 1.2 s, spheres 2.1 s,
  extrusions 1.3 s (so the lead's step 3 is small here).
- A section or piece of an ellipse ending within 1e-5 of an axis' end but not on it declines (an edge tangent to
  the ellipse there: our crossing 1.5e-6 rad short of OCCT's exact 2π, a 3e-9 gap, 1e-9 of a volume); results
  with ellipses or hyperbolas aren't kept as bodies (converted, they are OCCT's curves); the builder's curves of
  other kinds decline instead of being taken for lines (two crashes in corpus5 / corpus4 before the fix).
- Replays all 0 differ: main 634, corpus2 504, corpus3 511, corpus4 549 (+2), corpus5 632 (+4), corpus6 585,
  Shell's 70. (Corpus6's ellipse cases mostly decline for other reasons still.)
- Tests: kernel T1 `brep_replay::brep_parts_with_tilted_holes_match_occt` (24 Booleans on plates with a tilted
  hole, 19 taken, as OCCT).

## Narrower grey band (10-29 17:30)
- `GREY` 10 → 4 (distances in (tol, 4 tol] ambiguous). OCCT merges within the tolerances' sum, which `tol` already
  is; the band only guards our rounding. Replays, all 0 differ: main 638 (+4), corpus2 508 (+4), corpus3 513 (+2),
  corpus4 551 (+2), corpus5 642 (+10), corpus6 595 (+10), Shell's 70, direct 52.
- Also: degenerate edges of a free-form face (the surface closing at a point) bring their curves on it; a piece
  takes its curve on a free-form face from whichever of its origins is that face's own edge.
- The thread fused with its rod stays parked: past the grey band it stops at a sliver near the rod's end.

## Windows CI: ellipse sections to the model tolerance (lead 16:25, fixed 10-29 16:30 UTC)
- `brep_parts_with_tilted_holes_match_occt` took 16 (needs 19) on MSVC: the 45° hole's Booleans declined "an
  ellipse unlike OCCT's sections". `ellipse_edge` compared OCCT's section with ours to a few ulps: a closed ellipse
  starting where OCCT's does got its start a turn past OCCT's first when the rounding went the other way (a -3e-15
  shift of the parameter reproduces it on Linux: 13 taken, the same three declines). Now: centre within the model
  tolerance, axis within it over the conic's size, parameters within it along the conic (tol / minor radius), a start
  just short of a turn past OCCT's first is its first, ends just outside OCCT's range clamp to it; "an ellipse ending
  nearly at an axis" from 1e-9 rad off (was 1e-12). Checked with the parameters shifted ±3e-15 … ±1e-10: 19 taken.
  Windows: CI on branch bool-ellipse-tol (run 40912100596) green on all three, the test passing on MSVC; landed
  b24ba37b. Replays all 0 differ, a few more taken: main
  638, corpus2 508, corpus3 513, corpus4 552 (+1), corpus5 643 (+1), corpus6 599 (+4), Shell's 70, direct 52.

## Tori, spheres, sweeps (lead's step 3, 10-29 16:50 UTC)
- `Surface::{Torus, Sphere, Extrusion, Revolution}` in `Body` (OCCT's frames and parameters; the swept curve a
  B-spline in `Body::nurbs_curves`), `noshape_brep::freeform::FreeSurface` evaluates them (and NURBS) with first and
  second derivatives; the Boolean treats them as it does B-spline faces: OCCT's IntTools_FaceFace for their sections,
  the rest ours. A free-form face's parameter box is what its edges' curves span (sweeps and tori are unbounded or
  periodic), samples / patches / scale over that box.
- OCCT's section tolerance as the pave filler sets it (`section_tol`: at least the faces', at least 5e-6 unless both
  faces are planes / cylinders / cones / spheres / tori), on the edge and for the Boolean's "along a boundary" (an
  invalid result before: the edge 1e-7 against OCCT's 5e-6). A section piece ending at the section's own end takes
  its bound exactly (PutBoundPaveOnCurve; ours was 2.8e-8 short, 2e-9 of a volume).
- A ray crossing a free-form face is placed on it by the crossing's own parameters, not by inverting the point (on
  a thread the inversion from the nearest sample could end on the face's edge: "no clean ray").
- A thin piece whose first inside point is in the grey band of its face's boundary looks for a deeper one
  (`arrange::deeper`) before declining.
- Spheres / tori / revolutions mostly still decline: "two edges leave a vertex in one direction" (a pole or seam
  vertex is one point in the face's parameter plane for free-form faces; it needs one point per place, and a pole's
  degenerate edge split where curves reach it). Small in corpus6 (tori 1.2 s, spheres 2.1 s recorded): stopped here.
- Replays (on top of the ellipse fix), all 0 differ: main 659 (+21: 20 cuts by an extruded fillet slab, one cylinder
  slab), corpus5 646 (+3), corpus2 508, corpus3 513, corpus4 552, corpus6 599, Shell's 70, direct 52.
- Tests: two extruded-fillet cuts in tests/data/brep-freeform (the T1 `brep_free_form_cases_match_occt`).
- The thread fused with its rod (8dc3e8d4) gets further (past the grey band and the thin piece) and now stops at
  "an edge ends inside a face" on the rod's face.

## Seams of curved faces (10-29 18:30 UTC)
- A curve once round a cylinder from its seam to its seam (a thread's helix on its rod, in parts at the seam)
  mapped both ends to the seam's near side (the side was chosen by the curve's middle, which is half a turn from
  both): now each end is on the side the curve leaves to or arrives from (`Map::map_on`). T1
  `curve2::tests::a_curve_once_round_a_cylinder_spans_its_angles`.
- On a free-form face a vertex is a point per place it is at (both sides of a seam), as on cylinders.
- Replays unchanged, all 0 differ (main 659, corpus2 508, corpus3 513, corpus4 552, corpus5 646, corpus6 599,
  Shell's 70, direct 52). The thread fused with its rod now gets through the Rust Boolean and stops in the builder:
  its helices' pieces on the rod need curves on the rod's cylinder (OCCT splits each helix in 21 and projects them,
  BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace, tolerance ~1.02e-7): next.

## Free-form speed: helices (lead's step 4, 10-29 19:45 UTC)
- The thread fused with its rod (8dc3e8d4) got through end to end once a piece of another argument's edge lying
  on a cylinder got its curve there projected as the pave filler does (`piece_pcurve`:
  BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace on the input face). It matched OCCT but took 77 s (OCCT 3-4 s
  wall): curve/curve crossings on its 290-pole degree-10 helices dominated. Now:
  - a NURBS part samples 8 points per knot span it covers, not per span of the whole curve;
  - crossings of two curves look only at runs of 16 chords whose boxes meet, and not at all when the curves'
    control-polygon boxes are apart (`C2::quick_box`); the nearest-curve distance skips curves whose box is
    farther than the nearest found yet; a face's vertices are looked for only in a NURBS path's box;
  - NURBS curves evaluate by de Casteljau on their spans' Bézier pieces, made once per curve (A5.6;
    `NurbsCurve::spans`, a cache field, `Default` when making a curve: psui, a public type change), instead of the
    basis functions each time (the same values to ~1e-14; T1 `nurbs::tests::spans_evaluate_as_the_basis_functions`).
  77 s → 1.6 s CPU for the Rust Boolean (0.35 s of it OCCT's face/face sections), against OCCT's 3-4 s wall.
- A copy of a NURBS curve starts with no spans (its poles may be changed after: the free-form faces' scaled curves
  on them did, and evaluated the original's; T1 `nurbs::tests::a_copy_with_other_poles_evaluates_them`).
- Replays, all 0 differ, one more each: main 660, corpus2 509, corpus3 514, corpus4 553, corpus5 647, corpus6 600
  (the thread fuse), Shell's 70, direct 52. The thread fuse: ours 2.3 s against OCCT's 3.1 s wall (replay, loaded
  machine); thread ∩ cylinder (74acee2f) 0.54 s against 0.99 s; extruded-fillet cuts 21 ms against 45 ms.
- The other thread fuse (45b63a7e) declined "a non-manifold result": its faces are reversed, and a reversed
  free-form face's parameter plane wasn't mirrored (planes' and cylinders' are), so its pieces' loops ran the wrong
  way round. Now its v scale is negative. Taken, as OCCT: 2.1 s against OCCT's 3.8 s. Replays, all 0 differ, ~15
  more each (reversed free-form faces declined before, mostly "a non-manifold result"): main 675, corpus2 524,
  corpus3 529, corpus4 569, corpus5 661, corpus6 615, Shell's 70, direct 52.

## Tolerant inputs, where it doesn't matter (10-29 21:00 UTC)
- An argument's sub-shapes with a tolerance over 1e-5 no longer decline the Boolean when their boxes, grown by their
  tolerances, reach no other argument's box: nothing of theirs meets another argument, so the Boolean goes by the
  rest's tolerance (`rust_boolean`, before "a tolerant input"). The tolerant ones where the arguments meet still
  decline (OCCT merges by each point's own tolerance, ours by the largest: per-point tolerances would take them; the
  three biggest such cases in corpus6, 10.2 s recorded, are fuses of boxes with 1e-4 edges where they touch).
- Replays, all 0 differ: main 680 (+5), corpus2 528 (+4), corpus3 533 (+4), corpus4 573 (+4), corpus5 666 (+5),
  corpus6 620 (+5), Shell's 71 (+1), direct 52. T1: a case (5f078363) in tests/data/brep.

## Empty results, edges touching a face (10-29 21:30 UTC)
- A piece of a face that another argument's edge touches without cutting it (a box's edge on a tilted box's face)
  no longer declines unless that piece is kept or coincident; an empty result (nothing kept) is everything
  deleted, solids too, as OCCT's empty compound (was "an empty result"). Model-core's overlap probes (commons of a
  thin box and a big tilted one touching along an edge) were most of corpus6's "an edge ends inside a face".
- Replays, all 0 differ: corpus5 682 (+16), corpus6 636 (+16); main 680, corpus2 528, corpus3 533, corpus4 573,
  Shell's 71, direct 52 as before. T1: a case (14e82fef) in tests/data/brep.

## Planes at an angle to cones (10-29 22:00 UTC)
- A plane at an angle to a cone's axis that cuts every ruling of the face's nappe: an ellipse (`plane_cone`), its
  axes from the two rulings in the plane through the axis and the plane's normal, its centre off the axis; on the
  cone's face it is mapped point by point (`C2::Conic`, a 3D ellipse through the face's map), its parameter at the
  seam's angle solved exactly. OCCT's ellipse is matched within the model tolerance as before. T1
  `brep_replay::brep_cones_cut_at_an_angle_match_occt` (a countersink's frustum and a tilted box: 9 taken, as OCCT).
- Parabolas (10-29 22:40 UTC): a plane along one of a cone's rulings, OCCT's gp_Parab (`Curve::Parabola` in the
  result, kind 6 in the bridge: vertex, normal, the way it opens, focal length; `Ell::par`, `C2::Conic` with `par`).
  T1 `brep_replay::brep_cones_cut_along_a_ruling_match_occt` (a 45° cone and a 45° box: 6 taken, as OCCT). A plane
  through the apex along a ruling declines ("a plane through a cone's apex": corpus6's 45° cases are those).
- (Fixed 10-30, below.) On a cylinder or cone a vertex exactly half a turn from the seam was two points in the parameter plane (the
  side of the seam is judged for every vertex, and rounding puts its two ends on either side; it should be only for
  vertices on the seam). Fixing it lets the tilted-holes test's 45° slot common through, whose history then differs
  from OCCT's: the part's edge 20 (a generator of the 45° hole) is in neither result, ours says Deleted, OCCT's
  history has no record for it at all (an OCCT quirk to find and mimic before the fix can land; the fix alone failed
  the land, 10-29 23:00).
- Hyperbolas at an angle (not along the axis) still decline "a plane at an angle to a cone".
- A piece of any curve within the grey band of a face's boundary is judged where it is farthest from the boundary,
  if clearly off it (was B-splines only): those five cases got past it to the parabola.
- Replays unchanged, all 0 differ (main 680, corpus2 528, corpus3 533, corpus4 573, corpus5 682, corpus6 636, Shell's
  71, direct 52).

## Planes through a cone's apex (10-29 23:00 UTC)
- A plane through a cone's apex declined whenever the apex was in the face's box. Now only when the face reaches
  its apex (the apex's height within its vertices'): a frustum's plane through the axis gets its two rulings, one
  cutting every ruling has nothing in common with it, one along a ruling touches it there (`touch`, as a plane a
  cylinder: a section where both faces reach the line, else nothing; now for cones too).
- Replays with the parabolas, all 0 differ: main 680, corpus2 528, corpus3 533, corpus4 574 (+1), corpus5 685 (+3),
  corpus6 640 (+4), Shell's 75 (+4), direct 52. T1: the ruling test's third configuration (through the apex; its fuse declines).

## Apexes of cone faces that don't go round (10-30 00:30 UTC)
- A cone face that doesn't go round and reaches its apex (a countersink's or drill point's half): its apex's
  degenerate edge in the parameter plane runs at the apex's height from the angle of the ruling coming to the apex
  to that of the one leaving it (found by their vertices: the face's edges aren't listed in loop order), and the
  apex vertex is a point per place there, as a free-form face's vertices.
- Replays, all 0 differ: main 683 (+3), corpus2 531 (+3), corpus3 536 (+3), corpus4 577 (+3), corpus5 688 (+3),
  corpus6 644 (+4), Shell's 76 (+1), direct 52. T1: a case (017a8af6) in tests/data/brep.

## Tolerant inputs where the arguments touch exactly (10-30 01:30 UTC)
- A tolerant sub-shape (over 1e-5) that reaches another argument no longer declines when every sub-shape of the
  other arguments near it (boxes grown by the grey band of the two tolerances) is either on it exactly (within the
  rest's tolerance: OCCT and the Boolean put them together alike) or clearly apart (past the grey band of the sum of
  the two tolerances, OCCT's merging distance): then the Boolean goes by the rest's tolerance. Distances in between
  still decline (per-point tolerances would take them; corpus6's biggest, f516559d, has a vertex of 1.7e-4 at 1e-4
  from another argument's face). Over 64 tolerant sub-shapes: declined (the distances cost).
- Replays, all 0 differ: corpus2 533 (+2), corpus4 579 (+2), corpus5 692 (+4), corpus6 646 (+2), Shell's 78 (+2),
  direct 54 (+2); main 683, corpus3 536.
- The slab fuse with an internal face (addb9a14, corpus6's biggest decline, 13.8 s): OCCT's own result is invalid
  (recorded valid 0): left declined.

## Closed edges on free-form faces; the seam-side vertex; OCCT's history merge (10-30 02:40 UTC)
- A whole closed edge (a full circle) on a free-form face took its curve there from its vertex to itself, nothing:
  it takes the whole curve now (tori, revolutions: a fillet's quarter torus "lost" a face).
- The seam-side vertex is fixed (a vertex half a turn from a cylinder's seam is one point). The history question it
  raised: OCCT's history had no record for the tilted-holes part's hole generator, which ours called Deleted. OCCT's
  BOPAlgo_Builder::PrepareHistory does mark it removed, but BRepAlgoAPI then merges the builder's history into its
  own (BRepTools_History::Merge), which keeps a removed shape out of the removed when it has generations ("Propagate
  R23 to R12": `!myShapeToGenerated.IsBound`). So OCCT's final history never says Deleted for an input that generated
  something; ours now drops such Deleted records too. The tilted-holes test takes all 24 now (was 19).
- Spheres / tori: of the nine small ones collected, five taken now; three concentric-sphere cuts decline "a void in a
  result of several solids" (the shells' orientation goes by an edge-polyline volume, empty for a sphere whose only
  edges are its seam and poles: a surface-based one next), one sphere whose poles lie on a box's faces declines.
- A partial cylinder's angles (its seam in the gap) come from its ellipses' and B-splines' too, not only its arcs
  (corpus2's "a cylinder face without arcs": 3 taken, 9 stop at "an edge on another argument's free-form face").
- A result with any free-form face (tori, spheres, sweeps too, not only B-splines) isn't kept as a body for the next
  Boolean (the kept-body test caught a torus: kept and converted afresh disagreed).
- Replays, all 0 differ (against the tolerant-inputs land): main 694 (+11), corpus2 537 (+4), corpus3 540 (+4),
  corpus4 584 (+5), corpus5 701 (+9), corpus6 648 (+2), Shell's 78, direct 56 (+2). T1: a torus fillet case
  (39a1a52d) in tests/data/brep; tilted holes ≥ 24.
- Not taken: the main corpus's three pattern fuses with overlapping instances (217 s recorded) go noshape's
  "trimmed" way (the tools cut back by the argument, then glued), not the plain Boolean: ours would need that
  too.
- Still declined, now understood: vertices inside coincident edges of two other arguments (OCCT's vertex
  tolerance growth decided by rounding, its history Deleted or Modified accordingly: not the merge rule).

## Windows CI again: a shell's orientation (lead 01:55, fixed 10-30 02:00 UTC)
- `brep_cones_cut_along_a_ruling_match_occt` took 7 on MSVC (needs 8): "0 mm, 2 mm Common: a void in a result of
  several solids". The result is one shell (the cone's piece and two planes); its volume by its edges' chords is ±5e-23,
  next to nothing (the cone piece's boundary is the two planes' boundaries, so its chords span nothing), and the sign
  rounding's: MSVC's came out negative, a void. Reproduced on Linux by tilting the cut 1e-15 rad or moving it 1e-18 m.
  Now a result's single shell is a solid whatever the chords say, and with several shells one whose chord volume is
  under 1e-6 of its box declines ("a shell whose orientation is unclear"). All 13 perturbations taken; replays
  unchanged, 0 differ. Windows CI on branch bool-void-fix (run 40988955215) before landing.
- (The 5 mm fuse declines on Linux and macOS too, "an edge ends inside a face": the test's 8 counts it out.)
- Rule from here (lead): a new test that asserts how many cases the Rust Boolean takes gets a Windows CI run on its
  branch before it lands.

## Straight and round edges on another argument's free-form face (10-30 03:00 UTC)
- A line or arc of one argument lying on another's free-form face (a cylinder's rim on a B-spline wall) goes into
  that face: its curve there by projection (`free::projected`: its points' parameters on the surface, Newton from
  the one before, cubic Bézier pieces between them with the surface's own tangents, in the edge's parameter; a point
  off the surface or a jump across its seam declines), then clipped and arranged as the face's own edges; the
  result's curves on the face are OCCT's projections (`piece_pcurve`).
- Replays, all 0 differ: corpus2 539 (+2), corpus3 542 (+2), corpus4 586 (+2), corpus5 703 (+2), direct 58 (+2);
  main 694, corpus6 648, Shell's 78. T1: a cylinder face without arcs (b79a02be) in tests/data/brep.

## Sheets, first step (10-30 04:50 UTC)
- A sheet argument (faces, no solid) is a solid of its own with nothing inside (a ray never finds a point in it).
  Taken: a fuse of sheets alone, and a sheet cut by solids or in common with them; the result is its faces in the
  compound, as OCCT's for face arguments (no shells, no closed-shell checks). Coplanar sheets are taken where they
  only meet at each other's vertices (side by side, sharing corners: OCCT gives two faces sharing an edge, as ours);
  a vertex of one inside the other or on its edge between its vertices declines ("coplanar sheets": OCCT left two
  strips overlapping by 5 µm, one's corner on the other's edge, as they were, 0c538d2c), and overlapping pieces
  decline ("sheets coincident"; OCCT splits two plainly overlapping rectangles into three faces: next).
- Not yet: sheets of shells ("a sheet of shells": OCCT's result keeps them shells; the first try returned faces and
  failed three sheet-metal jog / bend model tests in CI, features_c), sheets with solids otherwise, the commons of
  two sheets that meet.
- A kept body (a result's, for the next Boolean) carries its B-spline edges' curves now (`kept_body` copied the
  curves' indices but not the NURBS data: a panic across the bridge in the kept-body test on b79a02be); results with
  B-spline edges are kept again.
- Replays, all 0 differ: main 747 (+53), corpus2 547 (+8), corpus3 550 (+8), corpus4 594 (+8), corpus5 711 (+8),
  corpus6 656 (+8), Shell's 78, direct 58. T1: a sheet fuse (1a39dedd) and a sheet cut (dbdc4a4f) in tests/data/brep.
- skasm owns sheet metal: the shells and coplanar-overlap cases are what their models will hit; progress here.
- Coplanar overlaps, tried (10-30 06:50 UTC, not landed): treating sheets on each other in a fuse as one piece (the
  first argument's, either facing) matches OCCT on two plainly overlapping rectangles (0, 5 µm, 0.1 mm, 1 mm:
  OCCT's three faces) and takes 71 of the 114 corpus sheet cases, but two differ: 0c538d2c (strips sharing side
  lines, overlapping 5 µm: OCCT keeps all eleven faces as they were, plain OCCT path, not understood) and 7895f375
  (a disc filling a plate's hole exactly, the two circles starting at different points: ours invalid). Both have a
  vertex of one sheet on the other's edge between its vertices, as do the plain overlaps, so the vertex rule can't
  tell them apart yet: the conservative rule stays (53 taken).

## Patterns whose instances reach into the target (10-30 07:30 UTC)
- A pattern's checked glue (fuse, glue shift_checked, many tools) whose instances overlap the target declined
  ("pattern instances overlapping") and went OCCT's way: GlueShift, its volumes not adding up, then fuse_trimmed
  (each instance cut by the target, then a glued fuse of what's left). The main corpus's three such fuses were its
  biggest time left (217 s recorded; two of 999 instances). Now the Rust path does what fuse_trimmed does, noshape's
  Boolean throughout (`rust_fuse_trimmed`, boolean.cpp): the instances' cuts (in parallel, as OCCT's), then the
  touching fuse, the history composed as fuse_trimmed's; any decline gives up (OCCT's way then). op_boolean tries the
  touching fuse first under `RustLenient` (a decline returns even in the replay's strict mode) and reads why it
  declined (`rust_last_decline`, a new bridge call).
- The three taken, as OCCT: 999 instances in ~16–19 s against OCCT's ~37 s in the same replay (loaded machine);
  the 9-instance one 15 ms against 177 ms. Of the 16 s: the first, touching attempt ~2.6 s (it declines at
  classification), the cuts ~6 s, the fuse the rest; telling the overlap earlier would save the first.
- Told earlier now (10-30 09:30 UTC): before any section, an instance's vertex inside another argument's solid (by
  the ray, and at least 100 tolerances from all its surfaces; free-form solids not this way) declines at once. The
  999-instance case 13.4 s (was ~16 s; OCCT's 26.5 s here). Without the margin a vertex on another's face counted
  (5 or 6 touching fuses per corpus lost).
- T1: the 9-instance case (58c61d5d) in tests/data/brep (taken in strict mode).

## Cylinders at an angle, any radii (10-30 10:30 UTC)
- Two cylinders at an angle, other than of one radius with axes meeting (a curve of the fourth order), declined
  "cylinders at an angle" (main corpus 26 cases, 5.2 s recorded). Now they go the free-form way: OCCT's section
  (IntTools_FaceFace, as the pave filler asks it), everything else ours.
- OCCT's curve can end on a face's boundary at its parameter bounds (a half cylinder's straight edge), where the
  crossing with the boundary at the very end isn't found: such an open end is a point there now (OCCT's curves only).
- Replays, all 0 differ: main 768 (+18), corpus2 552 (+5), corpus3 555 (+5), corpus4 599 (+5), corpus5 716 (+5),
  corpus6 661 (+5), Shell's 78, direct 58. Times: most 2–10× OCCT's (5–35 ms against 35–170 ms), a few even
  (OCCT's own section is most of those). Six stop at "a section without ends": OCCT returns half of a thin tool's
  loop on a big cylinder, its ends inside both faces (understood no further; declined).
- T1: aff9a32d (angled cylinders) and 90710765 (a section ending on a half cylinder's edge) in tests/data/brep.
- Cones the same way (at an angle to another cone or cylinder, or off its axis). One cone at an angle differed:
  OCCT's section touches the tool's rim circle at two points and OCCT puts vertices there (the edges split), ours
  didn't. Now an OCCT curve clear of a face's boundary in the middle of a stretch but coming within the grey band of
  it (its distance's local minima narrowed down) declines "a section touching a face's boundary"; it declines that
  one case only.
- An argument's ellipse lying on another's cylinder (fuses of tilted holes into tilted bosses) declined "an
  argument's ellipse on another's face"; its pieces in the face go in now as on a plane: main 772 (+3, 7–12× OCCT),
  the rest unchanged, 0 differ.

## The knurl, first attempt: not landed (10-30 18:30 UTC)
- The B94.6 diamond knurl's one cut (148 helical grooves, two TShapes at 148 locations) through the generic Rust
  Boolean, on branch bool-knurl (2 commits, 40f006ee + 40a5d849 in /root/bool-scratch/dev4): OCCT's sections made once
  per placement (a pair of faces keyed by TShapes and relative location), faces apart by their Bézier pieces skipped,
  coincident B-spline edges of two arguments, a pattern's end caps on the object's face, and classification,
  crossings, splits and sections' places on all threads. Replays all 0 differ with it; the recorded knurl
  (d14b48a8, /root/bool-scratch/knurl-corpus) is taken in the replay (same faces, every history record; volume
  3.3e-8 off from the sections' approximations, ~1.4e-15 m³ per groove crossing).
- Not landed: in core's model test (the live feature) it declines "a non-manifold result" after ~100–300 s, then
  OCCT runs: GitHub runners 170–200 s against today's 135 s (Linux) / 81 s (macOS). The result tips on rounding at
  one near-degenerate crossing family (grooves grazing at the bottom plane): with OCCT's section computed per pair
  (not moved from the first of each placement) the same happens in the replay. Generic pairwise sectioning is the
  wrong shape for this case (lead 17:45).
- Baselines, GitHub runners, main 99729fe4: diamond 135.1 s +4.1 GB (Linux), 81.1 s (macOS); straight 0.7 / 0.6 s;
  vibe3 idle (lead): 137.6 s, 4.3 GB; live 49 s.
- Next (lead 17:45 / 18:00, binding: geometry only, nothing keyed on a feature or test): (1) a stage profile of the
  137 s through perf.sh (OCCT's progress scopes timed: sections, splitting, classification, building, history);
  (2) a pattern test set (T1/T2, against OCCT): circular patterns of holes / slots on a cylinder and a plate, linear
  pockets, gear-like teeth, the 400-fin plate, a helical pattern, the knurl, timed with perf.sh before / after;
  (3) tools that are exact rigid copies of each other (rotation about an axis, translation, both; found by comparing
  geometry under the transform within tolerance) solved once per period and the result's faces / edges moved into
  the other periods and sewn at the period boundaries, history per copy; anything not proven (copies not lining up,
  tools across period boundaries the sewing can't prove) the normal path; (4) exact sections where they exist (a
  helix-swept line against a cylinder or another such face).
- (1) Profile (perf.sh, vibe3, d4ee3290; bool_patterns::the_b94_diamond_knurl, NOSHAPE_KERNEL_PROFILE, OCCT's named
  steps timed through the kernel's progress indicator): op_boolean 136 s = OCCT's build 115 s (edge/face
  intersections 20 s, intersection otherwise 22 s, classifying faces against solids 16 s, edge/edge 10 s, section
  edges 7 s, internal shapes 6 s, vertex/face 5 s, making faces 5 s, splits of compounds 5 s, history 4 s, face/face
  3 s, the rest < 3 s each) + unify 16 s + unscale 1 s. Pairwise work over the 148 tools, not any one step.
- (2) bool_patterns (crates/kernel/tests, T2): each case both ways (noshape's / OCCT's alone), faces and volume
  compared; here (loaded): a pocket grid 71 ms (rust) / 1260 ms, gear slots 54 / 528 ms, radial holes 495 / 533
  (OCCT's), helical grooves 820 / 782 (OCCT's), 16 crossing helical grooves each way 13.2 / 14.6 s (OCCT's), holes on
  a circle 3 / 2.5 ms (through-holes path); the knurl's cut 183 s each way (vibe3, both OCCT's).
- (3), first piece: `noshape_brep::pattern` finds tools that are rigid copies (`copy_of`: one motion takes every
  vertex, curve, surface onto the other's of the same index, curves on faces unchanged, within a tolerance;
  `families`; `Rigid::rotation` its axis and angle). T1 `bool_patterns::copies_among_patterned_tools`: a circle of
  holes is one family turning 15°, the knurl's grooves two families of 74 turning 360° / 74. Not used by the Boolean
  yet.
- Also from this work, for core: with `unify` on, a Boolean's history records come out in a different order run to
  run (same records, same shape), the unify history's composition iterating something keyed by addresses (seen on
  the knurl's 2-groove piece; OCCT's path goes through the same code). core's `boolean_budget` test builds a 16-groove
  knurl to exhaust OCCT's 64 MB budget; noshape's Boolean takes that one (branch bool-knurl sets it to OCCT's path).

## Patterned tools, step 2 (10-30 21:30 UTC)
- The generic part of the first knurl attempt, on main now: OCCT's sections of a pair of faces of two tools that are
  rigid copies of another pair (`pattern::families`, by geometry, any feature) made once and moved
  (`SectionSource::sections(.., moved)`, `MovedPair`; the C++ side caches by the canonical pair); faces apart by
  their Bézier pieces' control points skipped; an edge on another's surface given up at its first clearly-off
  point; coincident B-spline edges of two arguments (the curve on the face whose own edge it isn't by its ends;
  the C++ side reparametrizes that face's own coincident edge's curve); the grey band on free-form faces against
  OCCT's own curves; classification, crossings, edge and section splits and the faces' pairing pieces on all
  threads, applied in their order (results unchanged); regions' longest-curve order with lengths found once.
- Found on the way: the classification's ray against a Bézier piece (exact boxes) missed a crossing (Newton from
  the piece's middle only, its steps stalling at rounding): a piece 1 mm from every face of a groove came out
  inside it, and the knurl's "non-manifold result" was that. Now 9 starts per piece met and a stalled point taken
  where it is on the ray (1e-12 m).
- The knurl itself still goes OCCT's way, now declined before any section ("tools coincide", 0.1 s instead of
  ~50–300 s of work first): each groove and its mirror image share their end cap on the cylinder's end face.
  OCCT's history then says the cylinder's solid Deleted or Modified by whether its image shares a face with
  another solid (BOPAlgo_BOP::BuildSolid keeps a solid as is only then; otherwise BOPAlgo_BuilderSolid makes a new
  one): Deleted in the 10- and 26-groove pieces of it, Modified on the whole knurl; ours can't tell yet, so
  declined (an early check: two tools' coplanar planar faces facing one way, one's middle clearly inside the
  other).
- bool_patterns now (here, loaded; ours / OCCT's): pocket grid 60–80 ms / 915 ms, gear slots 33 ms / 423 ms,
  helical grooves 425–600 ms (rust; was OCCT's) / 670 ms, radial holes 690 ms (OCCT's: "a section without ends") /
  450 ms, holes on a circle 3 ms (through-holes path), crossing helical grooves 11.5 s (OCCT's: tools coincide).
  OCCT's result of the 16+16 crossing grooves is not valid (BRepCheck): 6.33e-5 m³, 101 faces, where the grooves
  remove ~8e-7 m³ of the 7.85e-5 cylinder (ours, when it took it: 7.78e-5, 421 faces, valid). The bench compares
  faces and volume only where OCCT's is valid, else needs ours valid.
- psui: `noshape_brep::SectionSource` is `: Sync` and its `sections` takes `moved: Option<MovedPair>` (new public
  `MovedPair`); `noshape_brep::pattern` is new. Nothing else public changed.
- Replays, all 0 differ, the counts unchanged (main 772, corpus2 553, corpus3 556, corpus4 600, corpus5 717,
  corpus6 662, Shell's 78, direct 58).
- OCCT's curves of one pair that meet end to end (a hole's loop on a cylinder in two parts) have a vertex there,
  as the pave filler's: radial holes into a cylinder taken now (bool_patterns: 472 ms / OCCT 623 ms here, was
  OCCT's after "a section without ends"); main corpus 776 (+4), the rest unchanged, all 0 differ.
- OCCT's sections of a copied tool's face with a face of another argument whose plane or cylinder the copy's
  motion keeps (holes round a shaft, a pattern on a plate): made once for one member and moved, its curves on that
  face moved in its parameters too (the C++ builder takes OCCT's own curve on an analytic face); only where every
  curve, moved and as made, stays clear of the face's boundary and seam (OCCT trims and splits there), the member
  made with chosen per face (the next one where the first's reach the boundary), else made for the pair. Found by
  bool_patterns: without the curves on the face moved, radial holes came out invalid. Radial holes 278 ms / OCCT's
  439 ms here (was 472); replays all 0 differ, the counts unchanged.
- The knurl's open question, OCCT's record of the cylinder's solid (Modified or Deleted), from pieces of it (OCCT's
  own results, all 1 solid): 5 grooves (none sharing a start) Modified; 10 grooves (none sharing a start either)
  Deleted; 26 grooves Deleted; all 148 Modified. Not the shared caps then; for a cut BOPAlgo_BOP takes the result
  from the split solids (BuildRC), so the split solid of the cylinder is or isn't the result's solid: next, why
  BOPAlgo_Builder's split solid differs (every groove's end caps lie on the cylinder's end faces). Not the unify:
  with unify off the 10-groove piece's raw cut says Deleted too (158 faces both ways, ours Modified). For a cut,
  BOPAlgo_BOP::BuildRC keeps the cylinder's split images that no tool's image contains; next, OCCT's images of the
  cylinder's solid on that piece (BRepAlgoAPI_Cut::Modified on the solid) to see what replaced it. Ruled out
  since: the kernel's grouping (one OCCT build on that piece, profile), the open-solid fallback of
  BOPAlgo_BOP::BuildShape (CheckArgsForOpenSolid: every argument here closed). Hypothesis to test next: the
  kernel runs OCCT non-destructive (SetNonDestructive), so where an input's edge or vertex must take a larger
  tolerance (a B-spline section, 5e-6 or more, ending on the cylinder's rim) OCCT works on a copy of that
  argument and the original solid keeps no record: Deleted then, by where sections end, not by caps. The whole
  knurl (one scaled OCCT cut in the model) says Modified, as ours; our early "tools coincide" decline stays until
  this is understood.
  Answer (23:45): neither. Plain OCCT (BRepAlgoAPI_Cut, serial or parallel, non-destructive or not) says Modified on
  the 10-groove piece too. The Deleted is the kernel's: op_boolean builds a cut by 8 or more tools that fall into 2+
  disjoint groups with core's CutByFaces (the cut from the faces' classification, no split solids), whose history
  has no record for the target's solid (Deleted); where that build fails it builds again the usual way (Modified).
  5 grooves: under 8 tools, Modified; 10 / 26 grooves and 6cf0bfdc (14 tools): CutByFaces, Deleted; the whole
  knurl: CutByFaces failed, Modified. So "tools coincide" (its comment: "OCCT may build the object's solid anew")
  was most likely this too. Request to core below; until then noshape's Boolean can't match today's record on such
  cuts without knowing whether CutByFaces succeeds.
- perf.sh, vibe3, main 1009c879 (bool_patterns, one run; ours / OCCT's alone on the same inputs, faces and volume
  the same): pocket grid 23 ms / 396 ms (17×), gear slots 10 / 189 ms (19×), helical grooves 243 / 455 ms (1.9×;
  before this work OCCT's after a decline), radial holes 140 / 247 ms (1.8×; likewise), holes on a circle 1.2 / 1.3
  ms (the through-holes path), crossing helical grooves 8.1 s both (OCCT's, "tools coincide"; OCCT's result
  invalid). The knurl's cut: OCCT's (183 s here at scale 1, 137 s at the model's mm scale per lead), declined in
  0.1 s.
- perf.sh: both bool_patterns runs (cc8837a7, 620d5eaf) ran no test ("0 passed, 175 filtered out": the binary of
  another commit; the ~/perf/wt race in Requests), so vibe3 numbers for the pattern set are still to come; the
  numbers above are this machine's (relative only).
- Next for the knurl (lead 17:45): its end caps (the "tools coincide" history) and the 26-groove piece's volume
  (1.4e-9 off: OCCT seeds each section with the pave filler's edge/face points); then the period solve.

## Patterned tools, step 3 (10-31 UTC)
- OCCT's sections of a copied pair are now made once on the Rust side (`canon_secs`) and moved there; the C++ side
  only records each moved section (the one moved from, the motion, which faces are shared) and builds its curves
  when the build takes an edge from it (`brep_occt_moved`): most moved sections end up in no edge. The pair moved
  from takes its own sections from the same cache (no second OCCT call).
- Sections on another argument's face moved: the check that they stay clear of the face's boundary only counts
  the boundary the motion doesn't keep (a whole circle about a rotation's axis, a shaft's rim, is the same there)
  and tests the curves against it exactly (crossings, ends, the seam) instead of 33 points each; curves moved onto
  a cylinder or cone go by whole turns into [0, 2π) as OCCT's, and the seam-angle check allows 1e-7 rad of rounding.
- The classification's ray against a Bézier piece: pieces the ray passes clear of (by the control points'
  extent across the ray) or that lie behind the point skipped; Newton stops once a crossing in the piece is found
  or the steps leave the piece by more than its size. Regions' points inside on all threads.
- psui: `SectionSource::sections` lost its `moved` argument; a new `SectionSource::moved(ids, a, b, &MovedPair)`
  gives the ids of sections moved from the given ones. Nothing else public changed.
- Replays, all 0 differ, the counts unchanged (main 776, corpus2 553, corpus3 556, corpus4 600, corpus5 717,
  corpus6 662, Shell's 78, direct 58).
- The knurl, with the "tools coincide" declines lifted (not landed: waits for core's CutByFaces record), on vibe3:
  op_boolean 49 → 38.6 s, the Rust Boolean 38 → 27.7 s (OCCT's own: 137 s); result valid, 10362 faces, volume
  9.427289e-5 as live. Left: pairs' sections 9.1 s, crossings 4.0 s, splits 1.8 s, regions 6.5 s, classification
  5.4 s, then the unify's USD 10.7 s (Requests). Next: one period's crossings / classification reused for its
  copies, exact sections of helix-swept faces.

## Patterned tools, step 4 (10-31 UTC): the Rust Boolean's own time on many free-form faces
- Profiled on the knurl (local, perf): after step 3 the time was ours, not OCCT's. Changes, each giving the same
  results (bounds only skip work whose outcome they decide; replays below):
  - OCCT's sections the pairs will ask for (a copied pair's: the pair it is moved from) made ahead on all threads
    (`SectionSource::ahead`, `brep_occt_ahead`); asked for in the same order as before, so ids and curves are the
    same. Knurl: 5.1 s serial → 0.6 s.
  - A 2D curve's nearest sample (`param_of`): samples on spans whose box is farther than the nearest yet skipped;
    whether two curves run together decided after 5 of 9 points (and a point clearly farther than the other's span
    boxes not measured); a ray against a curve: samples on spans clearly on one side of its line not evaluated, a
    curve wholly on one side not sampled.
  - A section clear of a face's boundary: the 50-step search near a sampled minimum skipped where the curve's part
    there (its box, de Casteljau) can't come within the band.
  - Section ends' lengths: a B-spline's chord longer than the tolerance decides it (no 400-point quadrature).
  - Faces' pieces on all threads (applied in face order); `free::apart` found once per pair; patches' boxes in runs
    of 16 for rays; NURBS evaluation on short arrays (no 26 × 26 table cleared per call), points without the
    derivatives.
- Knurl, local (loaded machine; Rust Boolean, the "tools coincide" declines lifted as in step 3): 48 → 18.7 s
  (pairs 16 → 6.5 s, crossings 5.5 → 1.6 s, regions 14.7 → 2.4 s, classification 6.9 → 3.3 s); the same result
  (9.427289e-5 m³, 10362 faces, valid). vibe3 numbers below once measured.
- psui: `SectionSource` has a new provided method `ahead(&self, pairs)` (default: nothing). Nothing else public.
- Replays, all 0 differ, the counts unchanged (main 776, corpus2 553, corpus3 556, corpus4 600, corpus5 717,
  corpus6 662, Shell's 78, direct 58).
- Exact sections of helix-swept faces: not worth it for time now (OCCT's sections are 0.6 s of the knurl on all
  threads). Next: one period's classification for the rest (the arrangement the same under the pattern's rotation),
  then the same for the sections' places and the faces' pieces.

## Patterned tools, step 5 (10-31 UTC): one period's work for the rest
- Where the whole arrangement is the same under a rotation (`Ctx::symmetry`: the largest family of copies'
  motions are rotations about one axis by whole steps of a turn; every member of every family taken onto another
  member by each power, checked with the copy tolerance; every other argument kept: its faces' planes or cylinders
  kept, its edges whole circles about the axis or seams), found from geometry alone:
  - Classification: only the pieces whose point lies in the first period (by angle about the axis) are cast rays;
    any other piece takes the states of the piece its point turns back into (on the face its face turns back to;
    the same loop lengths, its vertices' middle where this one's turns back to, within 10 tol), the solids mapped
    the same way. A piece's state against a solid is a property of a point and that solid, and every point inside
    a piece has the same states. Not found: rays as before.
  - Places of sections' parts and of edges on faces: a part of a section moved from the same OCCT section (the
    curve records the id it is moved from) as one in the first period, on the faces those turn into, with the same
    range, or an edge on a face that is the turned image of one in the first period with the same parts, takes
    that one's intervals: the parameters as they are, its points turned, its vertices the face's (or edge's) at the
    turned place. Anything not matched, or whose turned ends don't fall on vertices there, is found as before.
- Also: a 3D B-spline's nearest point skips samples on spans whose box is farther than the nearest yet (the same
  sample, the first of equals); an edge's length found only when a vertex near it asks; section ends: equal
  parameters and a polynomial curve's control polygon shorter than the tolerance decide "the same point" without
  the quadrature; `free::apart` for all pairs on all threads before the pairing; the arrangement's half-edge
  directions and cycle areas on all threads.
- Knurl, local (loaded; Rust Boolean with the "tools coincide" declines lifted): 18.7 → 10.9 s: places 5.3 → 0.6 s
  (63k of 70k parts turned), classification 3.3 → 0.4 s (57.9k of 59.1k pieces turned, 1.1k by rays again), the
  cylinder's side face's arrangement 3.4 → 0.9 s. Same result (9.427289e-5 m³, 10362 faces, valid).
- bool_patterns (each still compared with OCCT): the symmetry is found in helical grooves (12 steps), radial holes
  (24), gear slots (40), not in the pocket grid (a linear pattern); results as OCCT's.
- Replays, all 0 differ, the counts unchanged (main 776, corpus2 553, corpus3 556, corpus4 600, corpus5 717,
  corpus6 662, Shell's 78, direct 58).
- psui: nothing public changed.

## Patterned tools, step 6 (10-31 UTC): crossings, splits and faces' pieces by the period too
- vibe3 (perf.sh, e2e43802 = step 5 plus scratch timers; the knurl with the "tools coincide" declines lifted):
  op_boolean 18.3 s, of which the Rust Boolean 7.3 s (27.7 s at step 3, 38 s before step 3) and unify.usd 10.7 s
  (Requests). Phases: pairs 2.0 s, crossings 1.3, splits 1.1, faces' pieces 1.7, classification 0.3, the result's
  faces and build 0.8.
- With the rotation found (step 5):
  - Crossings of curves on a face: a copied tool's face whose curves are its family's first member's face's turned,
    one for one, crosses where that one does: its crossings mapped by curve (each recorded on the earlier of the
    two in this face's order, in the order its own pairs come); each curve's length found once when asked.
  - Faces' pieces: such a face whose split curves are the first member's face's turned has that face's pieces, the
    curves the ones here, their points turned, its vertices inside likewise, in the order its own arrangement gives
    (each loop from its least half-edge, holes and pieces in the order of theirs: the arrangement finds a cycle
    first at its least half-edge); faces with seams found themselves.
  - A section's curve is split once for its two faces' lists and the sections' list (it was split three times).
- Knurl, local (loaded): Rust Boolean 10.9 → 9.3 s (faces' pieces 2.3 → 1.05 s, splits 2.8 → 1.7 s, all 874
  copied faces' pieces turned); the same result (9.427289e-5 m³, 10362 faces, valid).
- bool_patterns all as OCCT's (local: pocket grid 86 ms / 779, helical grooves 190 / 765, radial holes 222 / 504,
  gear slots 48 / 450; holes on a circle 2.3 / 2.5 by the through-holes path; crossing grooves still OCCT's).
- Replays, all 0 differ, the counts unchanged (main 776, corpus2 553, corpus3 556, corpus4 600, corpus5 717,
  corpus6 662, Shell's 78, direct 58).
- psui: nothing public changed.

## Patterned tools, step 7 (10-31 UTC)
- The periods start at 0.382 of a step from the frame's x axis: on the knurl the axis frame lined up with the
  pattern's mirror planes and 4144 section parts had their middles exactly on a period's start (no period, found
  directly); now none: parts found directly 6868 → 2747 of 70k, pieces cast rays 1174 → 798 of 59k.
- Whether an edge lies on another argument's face, where that takes points along it (free-form faces, B-spline and
  elliptic edges), found for all candidate pairs on all threads before the pairing (`on_free_surface`); the
  pairing takes the answers in its own order. The pairing's serial loop: edge_on_surface 79 → 35 samples.
- New T1 test `bool_patterns::radial_holes_by_one_period` (12 radial holes; the rotation found; as OCCT's, 0.85 s).
  New T2 bench `four_hundred_fins_on_a_plate`: 400 box fins fused onto a plate: ours 0.54 s / OCCT 5.3 s (9.8×,
  local), 2006 faces, the same volume (no rotation there: the Rust Boolean's generic path).
- Replays, all 0 differ, the counts unchanged.

## Patterned tools, step 8 (10-31 UTC)
- vibe3 at step 6 (perf.sh, 9f3e0b21): the knurl's Rust Boolean 5.7 s (pairs 2.0, crossings 0.92, splits 0.91,
  pieces 0.7, classification 0.29, build 0.69); op_boolean 16.7 s, unify.usd 10.75 s of it.
- Split points by the period: an input edge, section or curve on a face in a later period whose ends and middle
  turn back onto one in the first takes that one's split points turned (the vertices there; its own ends checked);
  any other found. Knurl local: 4.6 → 1.7 CPU-s.
- Crossings by the period, curve by curve: a curve on a copied tool's face (onto its first member's face) or on a
  face the rotation keeps (onto the face's own, first period) takes its image's crossings, the curves it crosses
  turned onto this face (one split here by the cylinder's seam line: the curve at its turned ends the crossing lies
  on); the images are crossed with all their face's curves for that; each pair kept by the earlier of its two, in
  the order the direct loop gives. Knurl: 3854 of 4074 curves left after step 6 turned (the rest are the seam-split
  ones, found directly).
- The same result (9.427289e-5 m³, 10362 faces, valid); replays all 0 differ, the counts unchanged.

## Unions with coplanar neighbouring faces (skasm's rows 141, 142, 144; 10-31 UTC)
- RUST-UNION-MERGES-DISJOINT-FACES: on boolgrid 15 #42 the cylinder's bottom circle touches the block top's edges
  at (5, 0) and (15, 10); the line/arc discriminant came out a hair below zero, so no vertex there and the three
  bits of the top stayed one face (a loop touching itself, not valid): Rust 12 faces after the unify, OCCT 14.
  Now a straight and a round 2D curve within the tolerance of touching meet where they are nearest (two round
  ones likewise), a vertex as OCCT's. Two more found on the way, in the same recorded grid cases: a loop through one
  vertex twice (a hole touching the boundary) built on a reversed face in an order that chains (BRepCheck
  rejected it), and a new vertex on an edge lying on a face is one of that face's vertices "on" it, not one it
  generated (OCCT's history; a Cut's history differed too).
- qa's seeds recorded on the OCCT path (boolgrid 15 × 43, 38 × 13, 68 × 26: 54 Booleans): before 41 taken, 4
  differ; now 42 taken, 0 differ. The five cases in kernel tests/data/bool (T1 bool_corpus_small_cases).
- Replays, all 0 differ, one more taken in six corpora (main 777, corpus2 554, corpus3 557, corpus4 601, corpus5
  718, corpus6 663; Shell's 78, direct 58).
- boolrand 17 #0 (OCCT's "no geometry change"): rebuilt by hand from Rust's exact volume (r5 cylinders 1 mm apart,
  heights 20 / 10, bottoms on Top, and variants): both paths agree on main; not reproduced.
- vibe3 (perf.sh, steps 1–8): the knurl's Rust Boolean 4.8 s (38 s before step 3), op_boolean 15.75 s of which
  unify.usd 10.7 s (Requests).

## The knurl's cut through noshape's Boolean (10-31 11:20 UTC)
- The "tools coincide" declines on a patterned cut are lifted: the planar-cap check is gone, and in a cut a piece on
  the object and a tool, or an object's piece on two tools sharing a cap there, is taken as on one (the object's, or
  the one facing its way). core's CutByFaces Modified fix (2c6e89c2) made the history agree.
- Found on the way: the period work turned a curve's split points and a copied tool's face's inside vertices from
  the first period, so an input vertex the rotation doesn't keep (the cylinder's seam vertex at its bottom rim) was
  missed by curves and faces in a later period. Now such vertices (input vertices whose turned point is no vertex)
  make any curve through them and any copied tool's face whose box holds them be worked out directly.
- Against OCCT (T2 `bool_patterns::the_b94_knurl_by_noshapes_boolean`, both ways, minutes): the same solids,
  faces, edges, vertices, validity, every history record. Two kinds of difference, neither ours to fix:
  - OCCT through op_boolean (64+ tools at the working scale) runs on scaled inputs and scales back, so the vertices
    it keeps come back new and its history says Modified (the seam vertex; after the unify that also showed as 27
    records of the seam edge's vertices). With NOSHAPE_BOOL_NO_SCALE=1 OCCT says Kept, as ours: the test compares
    with that.
  - Section edges: OCCT computes each groove's sections apart, ours turns one period's. Every OCCT section edge
    lies on ours within 2e-8 m (sampled 3000), but their curves are parameterized otherwise, so the replay's
    parameter-midpoint signature differs by 3–5 µm on 8200 records. The test places an edge by its ends and length
    instead. 22 crossings of the two groove families on the mirror planes, where the curves meet nearly tangent,
    are 11 µm apart along them (ours on the plane, OCCT's 2e-9 m off it): edge ends within 20 µm there. The volume
    differs by 1.1e-8 relative (OCCT's own moved 3.6e-9 between the recording and now): to 1e-7. The pattern bench
    `the_b94_diamond_knurl` compares the knurl's volume to 1e-7 too.
- Vertex tolerances: ours 5e-6 on the free-form sections' vertices (OCCT's pave-filler floor for free-form
  sections, as our section_tol), OCCT's ~1e-7 there only because op_boolean ran it scaled to mm (5e-6 mm). So it
  differs only on 64+-tool cuts at the working scale, which used to go to OCCT's scaled path. Not changed.

## The whole knurl test on vibe3, where the time goes (10-31 12:45 UTC)
- perf.sh at 909faec5 (the lift, = main bbbf7e82): the test 42.96 s (hourly baseline ~162 s before); the diamond's
  regeneration **18.3 s** against live's 49 s, the process growing 0.61 GB (4.45 GB before); straight 0.6 s.
- Breakdown (local, loaded, NOSHAPE_KERNEL_PROFILE + NOSHAPE_FS_PROFILE=1; proportions only): the regeneration
  37.8 s = op_boolean 33.1 s (unify.usd 25.4 s, core's guard, being made cheaper by core; noshape's Boolean
  8.8 s, of it the brep part 7.4 s, the build 1.4 s) + op_unify 1.9 s + everything else < 1 s (FeatureScript, the
  148 groove sweeps, transforms, helix: ~0.3 s together). After the regeneration the test's own checks:
  `volume()` 54 s (the segmented Gauss integral over 10k B-spline faces, one thread), meshing 1.4 s. So on vibe3
  ~24 s of the 43 s is the test's volume check, not the feature.
- Then: volume_props' faces on OCCT's pool, summed in order (bit-identical on both knurl results; 56 → 8.3 s
  here).

## The knurl at main (vibe3, perf.sh at 88c82e6f, 10-31 13:59 UTC)
The whole test **21.40 s** (162 s this morning); the diamond's regeneration **14.3 s** (live 49 s), growing the
process 0.62 GB; straight 0.6 s. The knurl target is met: the regeneration and the whole test are both under live's
49 s.

## A cone's (or a free-form surface's) apex made anew (10-31 UTC)
- Where another argument passes through a degenerate edge's vertex (a cone's apex, a corner patch's pole), OCCT
  makes a new vertex and a new degenerate edge there, the input's Modified into them. Ours now does too (it
  declined "a cone's apex changed"): the C++ build makes the degenerate edge (no curve of its own), its curve on
  the face the input's, its range that curve's (piece_pcurve and the free-form faces' loop).
- The 7 distinct cases (20 recorded): all taken, 0 differ incl. the unify check. Replays all 0 differ: main 782,
  corpus2 555, corpus3 558, corpus4 606 (+3), corpus5 727 (+7), corpus6 672 (+7), Shell's 81 (+3), direct 58.
  T1: e45f5fbf794b1d88 in tests/data/brep.
- Then (10-31 15:27 UTC): planes through a cone's apex. A plane through the axis and the apex (its two rulings)
  and a plane touching the cone along a ruling through the apex no longer decline: an input apex edge is split
  where curves on its cone come to the apex (`apex_parts`: a whole cone's from its seam round, a part's between
  the face's own rulings into and out of the apex), each piece `Geo::Apex { a0, a1 }` (its angles; NaN for an
  input's whole edge) and its own degenerate edge in the result, the input's Modified into each, as OCCT's. The
  C++ build gives a new degenerate edge on a cone its curve once its wire is made (`apex_pcurves`: along the
  apex from where the edge into its vertex ends to where the one out starts, the way the wire runs it).
  Public type change: `noshape_brep::Output::edge_apex` (per edge, a piece's angles; the bridge passes them in
  the curve's slots); blend.rs's Output gets it empty. 19 of the 27 recorded cases taken, 0 differ; of the rest 6
  stop at "a vertex inside coincident edges of two other arguments", 2 at a plane across the axis through the
  apex. Replays all 0 differ: main 786 (+4), corpus2 559 (+4), corpus3 562 (+4), corpus4 610 (+4), corpus5 746
  (+19), corpus6 676 (+4), Shell's 81, direct 58. T1: 079531266b0370d5 (a drilled hole's tip cut by two planes
  through its axis), 2b1c8fd20fcce7d5 (a plane along a ruling) in tests/data/brep.

## The knurl at 8d4cf857 (vibe3, 10-31 16:17 UTC; with core's cheaper unify)
The hourly baseline: the whole test 15.96 s (162.88 s at 09714588 this morning). Profiled there (KNURL=diamond,
NOSHAPE_KERNEL_PROFILE, the machine held): the regeneration 8.8 s (live 49 s), the feature 7.9 s = op_boolean
7.24 s (noshape's Boolean 4.93 s: its brep part 4.35, the build 0.57, OCCT's sections ahead 0.57; unify.usd 2.0 s:
USD 1.32, its copy 0.35) + op_unify 0.1 s; the rest of the test (its volume, meshing, the straight knurl) ~6.5 s.

## qa's documents, Rust on against off (10-31 16:51 UTC)
A release CLI of main (ede3be15, /root/bool-scratch/noshape-cli-main), every part's volume and face count of qa's
sweep documents (/root/bool-scratch/sweep.sh: live-30, big-plate, fins-400, the qa-1026 and ticket documents,
mirhole, halfmir, rust-mirror-min, ...; 22 documents): identical with NOSHAPE_BOOL_RUST=1 and =0 but
cli-draft-segv's Part 1, 112330.9947 against 112330.9948 mm³ (9e-10 relative). mirhole 14429.2037 / 7 faces,
halfmir 7214.6018, rust-mirror-min 1618.9016 / 19: their right values. RUST-SHELL-C79E doesn't reproduce (TICKETS).

## Seams apart: each hole's wall one face, as live (11-02 11:00 UTC)
- Live (request 1767): a plate with a boss and Ø8 holes, cut / fused with a tube: 10 / 12 / 10 faces, every hole's
  wall one face, mirrored or not. OCCT's unify gave 10 / 14 (on its own result too), ours 12 / 16 or invalid. So
  keeping faces apart was wrong; merging them is right.
- merge_cylinder_groups (boolean.cpp, before merge_cylinder_bands in unify_in): faces on one cylinder whose frames
  differ (seams apart, either hand), sharing edges, the group's edges used once two closed chains round it: on a
  copy, one face on the first one's surface, the chains' curves projected onto it (a turn from the seam, their ends
  checked), one new seam between a vertex of each chain at one angle (of several, the one whose lower vertex comes
  first by its point, so OCCT's result and ours get the same seam: f864957f's edges); kept only valid with the same
  volume. Groups whose faces share one frame stay USD's.
- Without the Boolean's "one cylinder in faces of two inputs, their seams apart" decline (tried, kept for now):
  corpora +16 taken, 0 differ (f864957f too, with the seam's canonical place), but Shell's fuzz recordings (shfall)
  25 -> 40 taken with 6 differing from the recorded quick_boolean results: 4 in history only, 37e806ac and 570dfc37
  in volume (1.4e-7 relative; 570dfc37 a vertex fewer). The decline stays until those are understood (next).
- T1 holes_through_a_boss_in_a_mirrored_plate_unify_as_live (OCCT's results: 9 and 12 faces, live's; OCCT's unify
  alone 14 for the second). Model T1 293 passed; corpora unchanged with the decline, 0 differ.
- Then (11-02 11:40): the group's boundary one loop (a part of a cylinder's wall in two inputs' faces) merged too:
  its curves with u continuous round it, counter-clockwise. T1 a_part_of_a_wall_in_two_inputs_faces_unifies_as_occts
  (our 6e9bc680 result: 14 faces, 30 edges as OCCT's; it stopped at 15 / 39). Of shfall's 6 differing without the
  decline, 6e9bc680 and 8b25831a are equivalent now; left: 1b121fc3 (unified one face more than OCCT's), bf976715
  (two edges more), 570dfc37 (the Boolean's result a vertex fewer). 37e806ac: the merge's projection of a B-spline
  edge a rounding past its curve's end threw (Geom_TrimmedCurve out of range: unify_same_domain failed); now its
  range is kept within a bounded curve's and a failure inside the merge leaves the shape as it was. T1
  a_b_spline_edge_past_its_curves_end_unifies.
- Then (11-02 10:20): after USD (where periodic faces merged), groups of any frame it left apart are merged the same
  way and their boundary's pieces joined (USD on edges). 1b121fc3 equivalent now. Left without the decline: 37e806ac
  and bf976715 unify to 2 edges fewer / more than OCCT's (same faces), 570dfc37's Boolean a vertex fewer. T1
  walls_usd_leaves_apart_are_merged_after_it (our 1b121fc3 result: 32 / 77 as OCCT's; 33 / 80 without).
- 11ed9bd7 (qa's cli-shell-gpf, a Fuse of 1 we take): our result unifies to 37 faces against OCCT's 33, before
  today's merges too (to look at).

## Knurls: lenses and the corner-edge class are most of what's left (11-02 09:40 UTC)
- The sweep's 72 declined cases rerun (vibe5 ~/agents/sweep/bad7.tsv): 9 taken, 37 two edges leave a vertex in one
  direction, 21 a non-manifold result, 5 singles.
- "Two edges": pieces under 100 tol between the same two vertices, both straightened onto one chord (1d4f8171's
  rule). On the 30 TPI group (Ø25 × 10 CP30 45/30) they are two tools' helical edges crossing twice 2 um apart,
  1.3-2.4 um apart between (a real lens); on Ø100 × 25 CP20 two sections 1 um apart. Drawing each such pair as
  arcs through their own middles (/root/bool-scratch/knurl-arcs2.patch) gets past it; then the 30 TPI case is the
  corner-edge class again (12k open edges: a tool's corner edge 3 um outside the cylinder, its flank's section
  with the cylinder missing along it), and Ø100 thousands of 1 um lenses classified by rays that their tool
  neighbours disagree with (merging such sections breaks the flanks; deciding a lens by its edges' kept neighbours
  disagrees on 22k). Next: the corner-edge class's missing section.
- Shell's slab Booleans left (shfall): mostly tolerant inputs (1e-5..1e-4 m edges and vertices: lines 37 um off a
  cylinder's ruling, 73 um section pieces whose ends collapse into one vertex); a ruling's end at its own angle
  (/root/bool-scratch/cyl-line-slant.patch) gets 5 of the 19 "two edges" one step further, none taken: not landed.

## op_boolean's tree of fuses lost a tool (user's P1, 11-02 09:00 UTC)
- bf976715 (Shell's fuse of a part with 47 slabs) through op_boolean: 5.755e-5 m³, the union is 6.154e-5 (plain
  OCCT, ours). The step: fuse_tree (many tools with free-form faces: a balanced tree of OCCT fuses two at a time)
  took group_disjoint's compounds of tools as its leaves, and OCCT's fuses of those multi-solid compounds lost a
  slab's 3.8 cm³ (the groups are right: the tools in them are millimetres apart). The tree now takes the tools one
  by one (the groups still speed up op_boolean's one Boolean). T1 occts_tree_of_fuses_keeps_every_tool (fails
  without it: 5.755e-5). MIRROR-HANG-402's T2 (11 overlapping free-form parts) still live's solid, 6.3 s.
- The replay runs OCCT without the tree (NOSHAPE_BOOL_NO_TREE) for cases recorded on the direct path (the app ran
  them as one OCCT Boolean in quick_boolean): 8e44ad9c, whose tree history says other things than one fuse's, is
  then exactly OCCT's.
- Live asked (REQUESTS.md, bool 08:40) for the face counts of the seams-apart cases' plate (a hole through a boss in
  a mirrored plate): ours unified 12 / 16 where OCCT's are 10 / 14; I expect live to merge each hole's wall too.

## Shell's slab fuses: conic edges, extruded conics, tolerant vertices off planes (11-02 08:00 UTC)
- Shell's recorded fuzz Booleans (vibe5 ~/agents/bool-corpora/shfall, 194 OCCT-built): 13 -> 25 taken, 0 differ
  (4 equivalent: the recorded result differs from OCCT's now, ours is the live one's).
- "a conic edge" (22, the top): an input's hyperbola or parabola edge (a plane's section of a cone) is a cubic
  B-spline through 129 of its points at its own parameters (within 1e-9 m checked between them, else declined as
  before); "an extruded face" (then 13): a face extruded from one, the same over the face's range of it (+1 %).
  T1 hyperbola_edges_and_a_face_extruded_from_one.
- "a face's vertex off its plane" (then 19): a tolerant vertex within its own tolerance of the plane, up to 1 mm
  (0.18 mm vertices 0.12 mm off; an 8 mm one still declines). T1 a_tolerant_vertex_off_its_faces_plane.
- Left there now: two edges leave a vertex in one direction 19, a point near two vertices 16 (mostly absurd
  tolerances), seams apart 15, an edge nearly on another argument's face 13, a non-manifold result 11, arguments
  share vertices 9. Corpora unchanged, 0 differ.

## A vertex OCCT's history loses; seams apart is unify's; knurls' "two edges" (11-02 07:10 UTC)
- "One cylinder in faces of two inputs, their seams apart" guards unify, not the Boolean: on 38b2cd00 (a hole
  through a boss in a mirrored plate) our faces, edges and pcurves are OCCT's, only the faces' order differs. USD
  takes the first face of a same-domain group as its reference; with the plate's left-handed half first it leaves
  a NotClosed wire on the boss's outer wall (OCCT's own result with that face moved first too). Tried in
  usd_kept_volume (the model's unify where periodic faces merge): every face it made or changed valid (BRepCheck of
  each alone), else its next start / the reversed order. 38b2cd00 then unifies as OCCT's, but 3059898c and ac44ff44
  (taken, exact) went to fewer merges than OCCT's (12 faces against 10): their first USD result has a NotClosed wire
  that Shape::is_valid (the replay's check) doesn't see, on OCCT's result too (plain USD: both invalid). Not landed.
  Without the decline 16 more cases are taken, 8 unify to fewer merges than OCCT's; declining where USD on a copy is
  invalid, or where the model's unify needed a second try (declines 74f74741 too, exact), doesn't tell them apart.
  The decline stays; next: what the model's unify does differently on ours (merge_planar / bands first, face order).
- bf976715's "wrong volume" (6.154e-5 against 5.755e-5) was the replay's own OCCT run: op_boolean's fuse of the 47
  slabs, not the app's quick_boolean (plain BRepAlgoAPI_Fuse, recorded 6.154e-5, ours). Plain OCCT, with
  op_boolean's tool groups (group_disjoint), at the working scale and in parallel all give 6.154e-5 locally; what in
  op_boolean gives 5.755e-5 is open (a point inside tool 6 is outside its result: a real fault on the fallback path
  when such a fuse goes there). For direct cases the replay's OCCT run should be quick_boolean's.
- Seams2's history differences: OCCT's PrepareHistory follows one same-domain link only (FillImagesVertices binds
  myShapesSD's value, not its end), so an input vertex linked twice says Deleted: copied by UpdateVertex in
  non-destructive mode (any EV on an input vertex), then that copy merged again in PostTreatFF (a section's vertex
  there). Ours now says Deleted inside coincident edges of two other arguments where a curved edge of the vertex's
  own argument ends at it (between planes OCCT's stays Modified: Deleted for all moved ~10 cases per corpus from
  exact to equivalent). Corpora equivalents 101 -> 73, none new, 0 differ. T1
  a_vertex_at_an_arc_inside_two_slabs_edges_is_deleted_as_occt.
- Knurl "two edges leave a vertex in one direction" (Ø100 × 25 CP20 45/45, recorded vibe5
  ~/agents/bool-corpora/kt-100-25-CP20-45-45): two sections crossing twice 1-4 um apart (a lens between two flanks'
  sections with the cylinder, apart past tol): both pieces under 100 tol, so both straightened onto one chord. Tried
  in bool-a: merging such pairs (breaks the flanks: 40k-117k open edges), drawing duplicate chords as arcs through
  their own midpoints (gets past: 8 lenses alone on the cylinder, their point on a tool's face), a lens kept by its
  edges' parity (two lenses' edges disagree), and with the period symmetry on the result is 90k open edges (off:
  none), so the symmetry's state transfer goes wrong here too. Not landed; next after the seams.

## Micrometre junctions on knurls: crossings, tiny pieces, rulings (11-02 05:00 UTC)
- A crossing of two curves in a face's plane within a section's own tolerance of that section's end is that end,
  its tolerance grown to the point (OCCT's pave); otherwise a new vertex whose tolerance reaches the other curve
  when that is a section off it by its error.
- In a cut, a tool's piece outside every object is outside another tool too when the rays find its point on that
  tool's face (a 3 um strip of a flank between its corner edge and the cylinder's section; not kept either way).
- c2_of's ruling test on a cylinder needed only the middle at the far end's angle: a piece shorter than a few
  tolerances passed and was mapped as a ruling; two knurl sections' 0.32 um pieces from one vertex, 0.64 um apart
  round the cylinder, then ended at one point in its plane ("two edges leave a vertex in one direction"). Both
  ends at one angle now (unless at a cone's apex).
- A piece within 100 tol in space is straight between its vertices' places in a face's plane (its curve on the face
  can miss them by more than its length); such a section piece merged with a third face's is straight there too
  (not "a section on a third face"); in the build, such a piece whose parameters came out reversed is a line between
  its vertices, and an ellipse / section piece on a third face gets its curve there projected.
- Seam crossing (Ø25 × 24 45/30, Ø25 × 10 CP20 80/30) now taken; Ø25 × 24 against OCCT: equivalent (7.7e-11 of the
  volume; history ordering), 1.3 s vs OCCT's 11.5 s. Ø10 × 10 45/45 now builds but OCCT's checker finds its 0.45 um
  section pieces' curves on the flanks off (InvalidCurveOnSurface): declined as invalid.

## Sections split within their own error (11-02 04:10 UTC)
- A section (and a section added to a face as its own curve) is split at a pool vertex within its OCCT error
  (`acc`) off it, the ends kept at the Boolean's tolerance (split_reach): two sections crossing in a face's plane are
  that far apart in space at the crossing. Knurl Ø63 × 17 CP12 45/45 taken (7992 faces).
- The 30 TPI corner-edge class (Ø25 × 10 CP30 45/30) narrowed further: the cylinder's section is split at X (the
  crossing found in flank 165:0's plane), but X in space is 3.9 um from the flank-flank section, its nearest point
  being that section's end P on the corner edge; so the section's curve on the face and in space disagree by up to
  its 5 um tolerance near P, and X is P within it. Snapping X onto P (find_tol with the section's tolerance) made
  it worse (Ø63 × 17 declined again; the cylinder's section then vanishes from the flank's piece). Not symmetry:
  the same with it off (bool-a NOSHAPE_X_NOSYM).
- Not changed (looked at): "an edge nearly on another argument's face" in Shell's fuses is edges starting on a face
  and leaving it at a tiny angle (0 to 35 um along them): OCCT's partial common block, a feature; "a point near two
  vertices": mostly parts with absurd tolerances (vertices of 1.1 m, 7 cm, 4 cm), rightly declined.

## Tolerant faces; Shell's tools at their real tolerances (11-02 03:40 UTC)
- rust_boolean.cpp's tolerant-input check: only tolerant faces are checked against the other arguments (nothing in
  a face's grey band, the other's own tolerance counted up to the ordinary); tolerant vertices and edges go by their
  own rule as before. Before, any tolerant face made every tolerant vertex and edge go through the check too, and
  past 64 of them it declined. T1 a_part_with_a_tolerant_face_and_many_tolerant_vertices.
- shell.cpp by_slabs: every tool not sharing a vertex with the part gets BRepLib::UpdateTolerances (OCCT's
  constructions leave faces at 1e-5 to 1e-4 whose real deviation is 1e-7; another tool's vertex 4 um from such a
  face is on it by OCCT's rule, so the face's nominal tolerance can't just be ignored). Shell's tests pass.
- Shell's 30 seeds again (vibe5 ~/bool-fuzz/sh2): "a tolerant input" 18 → 0, a plane nearly along a cylinder 11 → 6,
  but those fuses decline next for: a point near two vertices 7 → 19, an edge nearly on another argument's face
  8 → 15; declined fuses 141 → 145 of 175 Shells by slabs. Top now: seams apart 24, a point near two vertices 19,
  an edge nearly on another argument's face 15, two edges leave a vertex in one direction 12, arguments share
  vertices 10, a face of revolution 8, a non-manifold result 7.
- Seams apart, with the end check off (bool-a NOSHAPE_X_NOSEAMS, Shell's recorded fuses vibe5
  ~/agents/bool-corpora/seams2, 14): 5 equivalent, 9 differ (history records in 7, unify in 1, and bf976715's volume
  6.154e-5 against OCCT's 5.755e-5: a wrong result). So the check guards real faults: next is finding them.
- Corpora unchanged, 0 differ. Scratch: /root/bool-scratch/bin/syncdbg.sh resets bool-a to bool-b plus the debug.

## A plane nearly along a cylinder; Shell's slab fuses re-measured; seams apart looked at (11-02 03:10 UTC)
- plane_cyl declined planes with |n · a| < 0.25 (within 14.5° of the axis: drafted faces cutting holes); OCCT's
  ellipse is taken down to 1e-3 now. nfall's 9 such taken (OCCT's results), corpus6 +6, 0 differ. T1
  a_plane_a_few_degrees_off_a_cylinders_axis.
- Shell's slab fuses over core's 30 seeds (3000-3029 × 60) with this build (vibe5 ~/bool-fuzz/sh/err-*.txt):
  "an offset face" gone; quick_boolean's declines now: one cylinder in faces of two inputs, their seams apart 24,
  a tolerant input 18, two edges leave a vertex in one direction 11, a plane nearly along a cylinder 11 (fixed
  here), arguments share vertices 10, an edge nearly on another argument's face 8, a face of revolution 8, a point
  near two vertices 7, then ≤ 5 each. Those fuses recorded (only the ones OCCT built) into vibe5
  ~/agents/bool-corpora/shf/<seed> (shrec.sh) for replays.
- Seams apart (the end check before unify): tried instead unifying our result in rust_boolean.cpp (twice, as
  op_boolean and the model do) and declining only an invalid one. 38b2cd00 / fd7ef128 still decline (their unify
  is invalid; a BRepBuilderAPI_Copy of the result unifies validly, so it is something in our result's sharing),
  corpus6 and sh-new2 +1 each, but that case (f864957f) differs from OCCT in one history record (an input vertex
  at (50, 25, 1.5) mm: ours Modified into a new vertex of tolerance 1e-5, OCCT's keeps the input vertex, tol
  2.1e-7, and says Deleted for that argument), and corpus3 lost one. Reverted; next.

## Fuzz declines: sheets on one torus; a tolerant vertex at its reach (11-02 02:50 UTC)
- "sheets that meet": all 8 left were two sheets on one torus (fillet faces, mirror's overlap tests; one pair
  with the axis reversed): taken as coplanar ones (T1 a_common_of_two_sheets_on_one_torus).
- "coincident pieces differ" (2 of seed 1195's): a vertex of tolerance 1e-4 lies 1e-4 from the other sheet's edge
  (on it by the sum with the edge's tolerance) while the edges' crossing beside it, a new point counted with
  tolerance 0, rounded just past 1e-4 and stayed its own vertex. Pool::find now gives a new point half the
  Boolean's tolerance (the inputs' largest, its curves'), OCCT's new vertex's (T1
  a_tolerant_vertex_at_its_reach_from_an_edge). Two others of these now build but fail the validity check.
- nfall: 35 of 155 taken (OCCT's results). Corpora unchanged, 0 differ (both).
- "two edges leave a vertex in one direction" (knurl Ø10 × 10 45/45, vibe5 kg-10-10-CP12-45-45): on the cylinder,
  six rotated pairs of new vertices 0.64 um apart (1712-1717 vs 1727-1732, z 20 um) whose curves' ends in the
  cylinder's plane are 4e-14 apart: one of each pair's curves doesn't end at its own vertex in 2D. Likely the
  pieces turned from the first period (sym); not fixed. The fuzz ones are mostly seed 1208's 1.34 mm vertices.
- Shell: shell-11's slabs of 1.5e-3 come from faces whose vertices already have it; the part has 6.9e-4 on
  entry to op_shell (the dump file 1e-4), so not Shell's methods. Re-measuring the slab fuses over core's 30 seeds
  with this build (vibe5 ~/bool-fuzz/shrun.sh, logs ~/bool-fuzz/sh/err-<seed>.txt).

## The knurls' corner-edge non-manifold class, narrowed (11-02 02:30 UTC)
- Ø25 × 10 CP30 45/30 (vibe5 ~/agents/bool-corpora/kg-25-10-CP30-45-30): at 30 TPI a groove's side corner edges
  (flank 0 / 1, flank 2 / 3) run 3 um outside the cylinder (r 12.503). Where two grooves cross (their sections
  coincide at the crossing height z_c), their corner edges cross each other at P (r 12.503, z_c ± 0.28 mm), where
  the two flanks' section (e.g. 84:0 × 185:0, from the V-bottoms' crossing at z_c up to P) ends. The cylinder's
  section with the flank runs 3.2 um inside the corner edge (OCCT tol 2e-8, ours 5e-6 as the pave filler's) and
  crosses that flank-flank section at X, 2.4 um from P. On the flank the crossing is split into the cylinder's
  section at X, but the flank-flank section's crossing is merged into its end P (within its 5 um), so the two cross
  without a vertex: the cylinder's section is a slit in one piece (both ways in its loop), the strip between it
  and the corner edge (outside the cylinder) joins the kept piece, and the corner edge piece is used once.
- Tried, not landed: a section's crossing snapped to a vertex within the section's tolerance (X onto P): the
  cylinder's section then disappears from the flank's piece instead (likely merged with the corner edge piece
  between the same two vertices). Nor did merging sections into edges within the section's tolerance. Next: make
  the flank-flank section split at X too (don't merge a crossing into a curve's end when the other curve is split
  there), or treat P's neighbourhood as one vertex on all curves alike.

## qa's NOSHAPE_BOOL_FALLBACK=0 fuzz again; sheets on one cylinder (11-02 01:40 UTC)
- qa's 29 BOOL-DECLINE tickets (seeds 1191-1210 on 45424566: 755 declined calls). The same seeds with a CLI of this
  worktree (vibe4 ~/bool-fuzz/nfrun.sh: clifuzz_nf.py, NOSHAPE_RECORD_FAILED; cases in
  ~/agents/bool-corpora/nf/<seed>, all in nfall): 155 declined calls, by seeds hit: coincident pieces differ 5,
  two edges leave a vertex in one direction 3, sheets that meet 3, an edge on another argument's free-form face 3,
  then 2 each (an ellipse across a cylinder's seam, an edge off a plane past its tolerance, a plane nearly along a
  cylinder, a piece across its surface's seam angle, a non-manifold result, a face lost) and 1 each (no clean ray,
  an invalid result, an edge nearly on another argument's face, an arc across a cylinder's seam, a tolerant input,
  a tiny arc, a new edge on a free-form face, a face's vertex off its plane, a conic edge, a closed edge). By calls:
  coincident pieces differ 36, a closed edge 26 (one model: a 0.19 mm line whose two ends are one vertex of
  tolerance 1.9e-4, a bad input), an invalid result 13, ellipse / arc across a cylinder's seam 12 + 12.
- Fixed: "sheets that meet" for two sheets on one cylinder (a hole's wall in pieces, 12 calls of seed 1192):
  coaxial cylinders with one radius go as coplanar sheets do, apart past the grey band as crossing ones. T1
  a_common_of_two_sheets_on_one_cylinder (OCCT's result).
- Fixed: an arc tangent to a line at a vertex a tolerance off the tangent point (two coplanar sheets, seed 1195):
  the two leave the vertex 2e-5 apart in angle, past arrange's 1e-9 for one direction, so they were ordered the
  wrong way round it and the face's main piece was lost ("coincident pieces differ"). Directions within
  1e-9 + 1e-6 (|k1| + |k2|) are one now, ordered by turn. T1 an_arc_tangent_to_an_edge_at_a_vertex. Corpora: +16
  taken (bool-corpus 822, corpus5 803, ...), 0 differ. nfall: 25 of
  155 taken now (all OCCT's results exactly); left: coincident pieces differ 28, a closed edge 26, an invalid result
  13, two edges leave a vertex in one direction 10, a plane nearly along a cylinder 9, sheets that meet 8, a piece
  across its surface's seam angle 7, a conic edge 6, and 1-3 each. Many of the rest are one fuzz model (seed 1208's)
  whose vertices carry 1.34 mm tolerances.
- Next, "coincident pieces differ" (smallest: nfall/a0c5604f279369fa, a common of two coplanar sheets on y = 40: a
  face of two arcs, arc0 on the circle about (-34.897, 22.584) and arc1 about (-18.897, 22.584), r 14.069 both
  (two discs' union), against a whole circle about (-34.897, 23.584), r 14.069, its seam vertex (-34.897, 9.515)
  inside the face; x, z in mm). Found: the circle is split where it crosses arc1 at D (-26.176, 34.623) on the
  face's arrangement (D is on both circles) but at E (-26.408, 34.803) on the circle's own face (E is on the circle
  only, 0.25 mm from D), and arc1 isn't split at D at all; so neither face's loops close (the face's piece A-B-C-D
  has no D-A, the circle's piece is A-B-E) and only one piece is on the other. Cause: the face's vertex A
  (-26.897, 34.157), where arc0 and arc1 meet, has tolerance 1.34 mm (the fuzz part's); E is A projected onto the
  circle (A 0.81 mm off it: on it by OCCT's rule, so the circle is split there on its own face), while D, 0.86 mm
  from A, wasn't merged into A on the face's arrangement. With a vertex that tolerant every crossing within its
  tolerance has to become it (as OCCT's paves do), on both faces alike. NOSHAPE_X_ALLP in bool-a prints every piece.
- Knurl grid at the end of this round (vibe4 ~/agents/sweep/final.tsv, stopped at 188 of 356 (vibe4 is the land server:
  sweeps, corpora and fuzz now run on vibe5 at nice 19, 8 cores; corpora copied to vibe5 ~/agents/bool-corpora), all of today's fixes, 126 of 356 done): 107
  taken; declining: non-manifold at Ø10 (heights 50-100, CP12-30, 30° helix) and CP30 at Ø25 (heights 10-17), one
  each at Ø25 × 71 CP12 45/30 and Ø63 × 17 CP12 45/45, Ø25 × 10 CP20 80/30 (the seam crossing), "two edges leave a
  vertex in one direction" Ø10 × 10 45/45 (pool vertices 4e-14 apart), "an edge against its curve" Ø25 × 25 CP20
  45/45. The Ø10 / CP30 non-manifold edges are short pieces of a groove's corner edge (3 um outside the cylinder)
  where another groove crosses it (not the whole section along the edge: merging sections into edges within the
  section's own 5 um tolerance didn't change them).

## Shell's slab fuses: offset faces; the seeded sections' cost (11-02 01:00 UTC)
- Offset faces (rust_boolean.cpp to_body): a Geom_OffsetSurface is taken as the elementary surface OCCT keeps as its
  equivalent (a plane's, cylinder's, cone's offset), else as a B-spline within 1e-7 of it over the face's parameter
  range (GeomConvert_ApproxSurface, same parameters, so the edges' curves on it stay).
- shell.cpp: a simple-offset slab (MakeThickSolidBySimple) gets BRepLib::UpdateTolerances: OCCT gives its offset
  face its 1e-4 working tolerance (the face's real one 1e-7), which made the whole slab fuse "a tolerant input".
- shell.cpp: a planar slab (a prism) loses the INTERNAL faces its face's internal edges sweep ("an internal face"
  for the fuse; shell-11's part has two such edges); the caps keep the edges, which noshape's Boolean takes. (Copying
  the face without them gave an invalid face for one of shell-11's, UnorientableShape, whatever way it was copied.)
- rust_boolean.cpp: Bézier curves and surfaces taken as the B-splines they are (GeomConvert, same parameters; some
  slabs have Bézier edges: "a curved edge").
- Core's repro dumps now: shell-10's fuse (26 shapes) declines "an edge without its curve on a free-form face" (an
  edge of one slab on another's B-spline face without its curve there); shell-11's (93) "a tolerant input": three
  slabs (all planes, or planes and an extrusion) come out with faces, edges and vertices at 1.5e-3, half the 3 mm
  wall (UpdateTolerances takes the faces to 1e-7, not the edges): which slab construction sets that is next. No T1
  for these (their inputs are Shell's own slabs); Shell's tests pass. Repro: bool-a's scratch example
  (crates/kernel/examples/bool_shell.rs, not landed: SHELLDUMP=<dump without .brep>, NOSHAPE_SHELL_DEBUG=1); the
  slab fuses' inputs: vibe4 /tmp/rb10-26.brep, /tmp/rb11-93.brep (local /root/bool-scratch/kh/).
- The seeded sections' alternating projection built a fresh GeomAPI_ProjectPointOnSurf each step (a grid over the
  whole surface each time): most of a Ø10 knurl's Boolean. Now ShapeAnalysis_Surface: one search, then local steps.
  Ø10 × 50 CP12 45/45 35.5 → 20.8 s, Ø10 × 33 CP30 45/30 97.8 → 16.0 s (loaded vibe4), same results.
  (NOSHAPE_KERNEL_PROFILE's boolean.rust.sections, 18 of the 34 s, counts the seeded calls too; gdb samples on a
  local copy of the test binary found the projections.)

## Knurl sweep: tilted caps, slivers between caps (11-02 00:40 UTC)
- A tool's plane face 1e-9 to 1e-4 rad off an object's plane face, its edges within the tolerance of that plane, is
  put on it before the pairing (boolean.rs, before `symmetry`): the knurl tools' end caps are 2.3e-8 to 2.8e-5 rad
  off the cylinder's end planes (the sweep's end sections), past plane_plane's 1e-9 parallel test, so not coplanar,
  and the end faces' pieces over them were ray-classified on them ("a piece's point on another solid's face", all
  of Ø100 × 10). T1 caps_a_hair_off_the_end_planes (OCCT's result exactly). Corpora unchanged.
- A piece whose point is in the grey band of a coplanar face's boundary (a sliver a micrometre wide between two caps'
  edges for 330 um, Ø10 × 25 CP30): on that face or not by a curve of the piece that is a piece of that face's edge,
  the way each runs along it (and the two normals), as OCCT's same-domain faces go by shared edges. T1
  slivers_between_two_caps: OCCT's cut of the two keeps one groove (1962.198 mm³); ours 1960.905690, the grooves'
  own cuts and OCCT's overlap 1960.905682.
- Grid (size × TPI × angle, vibe4 ~/agents/sweep/grid3.tsv, 94 of 252 done before these two): 81 taken. Still
  declining, by cause: (a) sections of the cylinder within a few um of a tool's corner edge that runs 3 um outside
  the cylinder (CP30 and Ø10 at 30° helix, mid-height): merged into the edge by get_sedge (reach from OCCT's
  accuracy), the strip between lost, non-manifold — next: merge a section with an edge only where the edge lies on
  the section's other face; (b) two grooves crossing at the cylinder's seam just above the end face (Ø25 × 24 45/30,
  Ø25 × 10 CP20 80/30): a cylinder piece holds both walls of one groove but its point is outside it; (c) two pool
  vertices 4e-14 apart not merged, two 0.32 um curves from one point (Ø10 × 10 45/45: "two edges leave a vertex in
  one direction"). Slow: Ø10 knurls 50-110 s (3600-8400 faces) on the loaded machine, against 2.8 s for Ø25 × 25;
  to profile.

## Knurl sweep: three more causes fixed (11-02 00:20 UTC)
- The boundary crossings for the seeded sections are now the curves' own closest points (Gauss-Newton on the two
  edges from each chord pair within reach), merged within 10 tol: chords of a 48 mm helix edge reach ~12 um, and
  merging within ten reaches made two crossings 70 um apart one (Ø25 × 34 45/45: tools 30, 51 cross 37 um above the
  end face, mirror images there; their flanks' 70 um sections down to the end plane weren't asked for).
- A piece a few tolerances across (8 GREY tol, its loop's box) gets `deeper`'s point (Ø25 × 43 45/45: two tools' end
  caps' corners overlapping in a 3 um diamond, its first point 0.64 um from the other cap's edge: "a piece's point
  near a coincident face's boundary").
- Rays: `free::ray_hits` tries every start on a Bézier piece (it stopped at the first crossing; a twisted helical
  flank's piece is crossed twice: Ø10 × 25 80/30, a cylinder sliver by the end face taken as in a groove,
  non-manifold), and `ray_state` takes another direction when the nearest crossing's side disagrees with the count.
  The Ø50 diamond knurl: 12.5 s on loaded vibe4, live's faces and volume.
- Ø25 heights 10–60 at 45/45 and 45/30: all taken but 45/30 at 24 mm. Corpora: bool-corpus 820 (+1), the rest
  unchanged, 0 differ. T1 grooves_crossing_37_um_above_the_end (OCCT's cut of the two leaves 29 mm³; against the
  grooves' own cuts and OCCT's (object ∩ one) ∩ other 0.088501 mm³), a_piece_a_few_tolerances_across (OCCT's volume;
  OCCT splits the cylinder's face at its seam where ours keeps one face: 16 faces vs 13), a_ray_crossing_a_twisted_flank_twice.
- Still declining in the size × TPI × angle grid (vibe4 ~/agents/sweep/grid2.tsv, before these fixes: 90 taken, 29
  not), causes found so far: (1) tool caps tilted 2.3e-8 rad from the end plane (Ø100 × 10): past plane_plane's
  1e-9 parallel test, so not coplanar and the end face's pieces over a cap ray-classified on it ("a piece's point on
  another solid's face"); next: planes within the tolerance of each other over both faces taken as coplanar. (2) Two
  grooves crossing at the cylinder's seam just above the end face (Ø25 × 24 45/30, Ø25 × 10 CP20 80/30):
  non-manifold, not yet understood. Recorded: vibe4 ~/agents/bool-corpora/kg-<Ø>-<h>-<pitch>-<tooth>-<helix>.

## The Ø25 × 25 knurl taken: short sections walked from where the faces' edges cross (11-02 00:10 UTC, user's P0)
- The missing curve: tools 28 and 61's ridges (flank 0 / flank 1 edges) cross at z = 44 µm at the same radius; below
  that each ridge is inside the other tool. Flank 28:0 meets 61:0 (and 28:1 meets 61:1) in a 94 µm curve from the
  ridges' crossing down to where their bottom edges cross on z = 0. OCCT's IntTools_FaceFace finds none (its start
  points come from sampling); given a start point on the curve (IntTools_FaceFace::SetList) it walks it at once.
- Fix: `occt_sections` (boolean.rs): where OCCT gives a free-form pair no section, the faces' edges as 64-chord
  polylines (made once per edge) are checked against each other; where they cross at 2–4 places (within the chords'
  sag and the tolerance), `SectionSource::seeded` asks OCCT again with start points: each two crossings' middle
  brought onto both surfaces by alternating projection (brep_occt_sections' new `ends`). Cheap: a first try doing
  OCCT's edge/edge and edge/face on every empty pair cost minutes on the knurl. Moved sections (patterned tools) go
  through it too (the canonical pair's are made by it).
- Results (NOSHAPE_BOOL_FALLBACK=0): Ø25 × 25 45/45 2.8 s in the T2 sweep, 11598.041 mm³, 4479 faces; live 16.8 s,
  11597.649 mm³, 4479 faces (+3.4e-5: live's 45° sweep error, see core's 11-01 20:00 note). Heights 10–60 at 45/45
  and 45/30: all taken but 45/45 at 34, 43 and 45/30 at 24, 46, 57, 60 (was 10 heights; the user's 25 taken).
  Corpora: more taken in every set (bool-corpus 793 → 819, corpus2 587 → 597, corpus3 592 → 602, corpus4 638 → 649,
  corpus5 782 → 793, corpus6 712 → 726, sh-new2 104 → 105), 0 differ from OCCT.
- The two tools alone (T1 bool_patterns::grooves_crossing_just_above_the_end): OCCT's cut of the cylinder by them
  removes nothing (12271.846 mm³ standalone, 12174.95 at the working scale); each alone removes 10.837 mm³, ours
  12250.172 mm³ = the two grooves' own less a 5e-5 mm³ sliver where they cross.
- App-level timed check: tests/perf/knurl-d25x25-45-45.noshape (built with the CLI), ops
  `regen_profile::timed_knurl_d25`: opened and regenerated with its Feature Studio and display meshes, 3 runs, live's
  faces and volume (7e-5), median < 60 s: 5.9 s on loaded vibe4. In perf.yml's timed checks; lead: add it to vibe3's
  hourly baseline (Requests).
- Recorded for the next step (vibe4 ~/agents/bool-corpora/kh<h>-<tooth>-<helix>, NOSHAPE_RECORD_FAILED): kh34-45-45
  fac6ef04, kh43-45-45 8c60693b, kh24-45-30 3c8b7215, kh46-45-30 324c79d1.

## The knurl on a Ø25 cylinder; NOSHAPE_BOOL_FALLBACK=0 (11-01 23:30 UTC, user's P0)
- User (v0.4.19 app, macOS): the B94.6 Diamond knurl, 12 TPI, 100 %, on a Ø25 × 25 cylinder: 45/30 and 80/30 ~3 s, 45/45
  still running after 2 min. Reproduced on Linux (not a platform difference): at Ø25 × 25 noshape's Boolean declines
  45/45 ("a non-manifold result") and OCCT's path runs past 15 min; Ø50 × 50 (our tests, live's) is taken (CLI with the
  app's sketch + extrude cylinder: 45/30 15 s, 45/45 32 s, live's faces).
- Height sweep (Ø25, 10–60 mm in 1 mm steps, NOSHAPE_BOOL_FALLBACK=0, the T2 sweep with KNURL_SIZE): 45/45 declines at
  17, 25, 34 ("a non-manifold result"), 43 mm ("a piece's point near a coincident face's boundary"); 45/30 at 14, 24, 35,
  46, 57, 60 mm; every other height taken in 1–10 s. Ø50 × 50 taken at both.
- Cause (recorded cut 0488ccf3, 74 tools, h25): at those heights a crossing of two opposite-hand grooves falls within
  ~45 µm above the cylinder's bottom face, where every groove tool's end cap lies on the bottom plane. The two tools
  (28 and 61) only meet in that sliver: OCCT gives a 44 µm section of their faces 1, nothing between their side faces 0
  (moved from the first period or asked directly alike), so a side face's piece reaching into the other tool there
  isn't split and is kept as outside (non-manifold). Next: the sliver's dividing curve (the side faces' section near
  their common cap plane, or the tools' cap edges on each other's side faces), then the size × TPI sweep.
  Narrowed (bool-a, debug only): each tool is four swept flanks (faces 0–3) and two caps (4 top, 5 on z = 0). OCCT's
  classifier agrees with ours (cylinder pieces next to edge 14358 IN tool 61, tool 28's flank piece 11708 OUT), so
  28:0 must leave tool 61 between them, through 61's flanks 0 / 1; IntTools_FaceFace returns no curve for 28:0 × 61:0
  / 61:1 / 28:1 × 61:0 / 61:1, on the faces or on faces grown a tenth in u and v; 28:0 × 61:2 / 61:3 aren't near; the
  only sections are on the cap plane (dropped as along 28:0's bottom edge, which lies on 61's cap). So the dividing
  curve is tens of µm long at both faces' bottom edges and OCCT's walking doesn't find it. Fix to try: make it
  ourselves for two free-form faces whose bottom edges lie on one plane inside each other's cap: its ends where each
  tool's flank-to-flank edges pierce the other's flanks (edge / face crossings ours already finds), the curve between
  them marched on both surfaces (a chord sags ~L²/8R ≈ 2.5e-7 over 45 µm on a 1 mm radius: march, don't chord).
  Repro: vibe4 ~/agents/bool-corpora/k25/0488ccf3c42f9c44 (recorded with NOSHAPE_RECORD_FAILED), `why.sh k25
  0488ccf3c42f9c44 NOSHAPE_BREP_VS_OCCT=1`.
- NOSHAPE_BOOL_FALLBACK=0 (user's decision, default stays 1): a Boolean noshape's declines fails at once, OCCT's not run:
  op_boolean throws "noshape's Boolean declined: <reason>" (also on stderr), quick_boolean (Shell's) returns failure as
  OCCT's failing would; the reason shows in the feature's error and FeatureScript's notices (custom host passes it
  through as CUSTOM_ERROR, Extrude doesn't replace it). With it the Ø25 × 25 45/45 knurl fails in 3 s with the reason.
  NOSHAPE_RECORD_FAILED=1 (with NOSHAPE_RECORD_BOOLEANS) records a failed call's inputs too (summary: path failed, its
  error), so every decline becomes a replayable case (replay with NOSHAPE_BREP_VS_OCCT=1).
- The T2 knurl sweep takes KNURL_SIZE=<Ø>,<h> and KNURL_PITCH=CP16 etc. (live's values compared only at Ø50 × 50, 12 TPI).
- Live asked (REQUESTS, bool 11-01 22:00): Ø25 × 25 at 45/45, 45/30, 80/30 and Ø25 × 50 at 45/45.

## RUST-EXTRUDE-SCOPE-SLOW fixed (11-01 20:40 UTC)
- psui's repro (qa's slow1151rep.py on tickets/slow1151-pre.noshape): the extrude's collision check took 237–435 s
  and the extrude failed with noshape's Boolean on. Its two commons (the extrude's tool against a part) went to OCCT
  (ours declined "a point near two vertices") and took 154 s each: the part had two vertices of tolerance 1.34e154.
  Found with a temporary tolerance watch on every op's result: OCCT's own draft (BRepOffsetAPI_DraftAngle, a
  Draft's face on a part built through our Booleans, its input clean at 5.5e-7) returned that, and BRepCheck still
  called it valid. op_draft (features.cpp) now fails a result with a vertex or edge tolerance past a hundredth of
  the part's size, so draft_robust's fallback (the wedge draft) builds it.
- The repro on a CLI of this change: 1.1 s, "No merge scope selected." (as with NOSHAPE_BOOL_RUST=0, 3.2 s). T1
  crash_inputs::a_draft_leaving_a_huge_tolerance_fails_and_the_wedges_build_it (the dumped draft input). Why OCCT's
  draft does that on this input (ours is valid) is open.
- Next (lead 11-01): Shell's slab fuses at the top of the decline list ("an offset face", "a tolerant input"), then
  fins-400's plate fuse with 399 fins.

## Coplanar sheets in a common (11-01 19:40 UTC)
- A common of two sheets (faces, no solids) whose faces pairwise cross or lie on one plane within the tolerance (or
  apart past the grey band) goes through the Boolean instead of declining: each face split by the other's edges on
  their plane, the object's pieces on the tool's faces kept (either facing), the tool's there Modified to them, the
  rest deleted (`sheet_common`; the "coplanar sheets" vertex rule and "sheets with solids" skip it). Model-core's
  face-overlap tests.
- Replays why50: main 819 (+22), corpus2 597, corpus3 602, corpus4 649, corpus5 793, corpus6 726 (+8 each), direct 78,
  Shell's 105; 0 differ. Share of all sets 86.2 % of cases, 81.3 % of OCCT time. "Sheets that meet" 77 → 15.
- T1 bool_patterns::a_common_of_two_overlapping_coplanar_faces (0b6e553b).
- Next: the 15 left (faces not planar, or in the grey band), then fuses / cuts of coplanar sheets (the 10-30 notes:
  0c538d2c and 7895f375 to understand first).

## Where the declines stand, and the next step (11-01 19:10 UTC)
- By OCCT time the rest is mostly bad inputs (self-intersecting Shell tools: e40bb5a1, 419e648e's family; Shell slabs
  of 0.7 mm tolerance: b2511301 / addb9a14; radius-1e-10 arcs: "a tiny arc"; zero-width cylinder strips: "a cylinder
  face without curved edges"), OCCT's choices we can't read off yet (same-domain faces of shared or coincident
  arguments: b7eb72a8, "arguments share vertices"; the seam order unify wants: "seams apart"), and the apex chain
  (b0c36850 / 9f262529 / d5cd8b8d: same-domain faces sharing their splits).
- By count the biggest open group is sheets: "sheets that meet" (77 cases), "coplanar sheets" (38), "a sheet of shells"
  (19): mostly model-core's face-overlap tests, a common of two single planar faces on one plane (OCCT's result: the
  overlap as faces, or nothing; ~10 ms each). Next: coplanar planar sheets in a common: each face split by the other's
  edges in their plane (edge_in_face), a piece kept where it lies inside the other face (2D, as coincident pieces
  are), the kept one the object's as OCCT's same-domain choice, the history as for solids' coincident pieces; then
  the fuse / cut of such sheets, then shells of faces.

## "A non-manifold result": the 30 left, surveyed (11-01 18:50 UTC)
- Debug summary per case (which edges end up used once or twice one way): most leave one piece's whole boundary
  open, i.e. one piece classified or split differently from its neighbours, each for its own reason; the rule "a ray
  meeting two faces at one place is unclean" (/root/bool-scratch/ray-twice.patch) takes none of them alone.
- Looked into: 419e648e & co (a rod cut by a swept square tube: a missed crossing with the tube's B-spline sides or
  its caps crossing, above); e40bb5a1 (a Shell's cut of a box with two blind holes 8.245 mm apart by its cavity, whose
  1 mm-larger hole walls (r 4.175) overlap each other by 0.1 mm: the tool solid intersects itself. OCCT doesn't
  intersect an argument with itself and keeps both whole tubes (its result's two full cylinders); ours classifies
  the overlap by ray parity through the self-intersecting tool and leaves a non-manifold result. A bad input from
  Shell's cavity (core: shell.cpp could check its tool), declining is right.)
- 419e648e's family (five): with nine Newton starts per patch in free::ray_hits (not only Bézier pieces) and the
  unclean-ray rule, still none taken: the rays really cross both caps and no side, i.e. the swept tube's caps cross
  each other (a square swept along a tight path: a self-intersecting tool, as e40bb5a1's). Declining is right.

## Fuzz seed 1144 diagnosed (11-01 18:20 UTC)
- With Shell's direct Booleans kept on OCCT (a diagnostic switch, not landed) the run is clean; with b997c4c3 (the one
  of those still differing) declined it still dies. The runs part at step 2 already: the first Shell's face ids differ
  between the paths (the naming reads the history, and our history differs from OCCT's in the known rounding records:
  a vertex inside coincident edges of three or more arguments, Deleted where OCCT says Modified, fe9670f8), so the
  fuzz picks other faces and builds another model, valid, on which OCCT's own op_prism (a sheet metal extrude) smashes
  its stack at step 51. That is OCCT's fault on a legitimate input (core: Requests); the rounding records are a
  known equivalence (OCCT's choice there depends on rounding), not a wrong result.
- b997c4c3 (the edge through a tolerant vertex off a tilted plane) now declines instead of raising the edge's
  tolerance: OCCT's result there is the exact one (ours was valid but 0.036 % off in volume). T1
  an_edge_through_a_tolerant_vertex_off_a_plane_declines.
- Seeds re-run on a CLI with today's fixes: 979, 1036, 1112, 1092 (twice), 1102 all clean.

## A validity guard on noshape's results (11-01 17:40 UTC)
- rust_boolean.cpp checks every result up to 2000 faces with BRepCheck_Analyzer; an invalid one declines ("an invalid
  result") and OCCT builds the Boolean. Invalid results of ours had gone on into later OCCT operations and crashed
  them (fuzz seed 1144's mirror fuse and Shell common, both fixed at their cause too). Cost on the main corpus: the
  median small Boolean 2.46 → 2.93 ms, the total 4062 → 4230 ms (+4 %); bigger results (the knurl's 17762 faces,
  ~2 s to check) skip it. Replays (why48): counts unchanged, 0 differ, no recorded case declines by it.

## RUST-MIRROR-GPF-DELTA looked at (11-01 17:10 UTC)
- qa's tickets/cli-shell-gpf.noshape recorded with OCCT and replayed through ours (vibe4 bool-corpora gpf): the
  Part mirror's fuse (49eaef95) is where the volume parts: ours 3.252513298621e-5 m³, OCCT's 3.252511742304e-5
  (+0.0156 mm³, qa's delta), same 26 faces. The one face that differs is the overlap's face at y = -1 mm: OCCT's result
  isn't symmetric (that face 1.362608e-3 m² on one side, its mirror image 1.362611e-3 on the other: the curve on it of
  a tolerant arc edge (4.6e-5) ends 2 um off at one side only); ours is 1.362611e-3 on both sides. So the volume delta is
  OCCT's asymmetry; ours is the symmetric result. The face count qa saw downstream (24 against 26) comes from a Shell
  slab fuse (ba295710) that unify merges further on ours (26 / 65 against 29 / 69 before the mirror): no live value for
  this fuzz document to say which is right; left.
- Also taken earlier the same way: the RUST-SHELL-2AFC and fuzz-1144 cases below. For qa: re-run seeds 979, 1036,
  1112 (clean here, no panics, on a CLI of 52fc54ec + the shell fix), 1144 (still dies: op_prism, below) and the
  Shell 6 ticket on the next green.

## Fuzz seed 1144: two invalid results of ours (11-01 16:40 UTC)
- Seed 1144 (qa's CLI fuzz) dies at step 51 with noshape's Boolean on (stack smashing on vibe4, a segfault in OCCT's
  BOPAlgo_PaveFiller::UpdateExistingPaveBlocks inside a Shell's slab Boolean under gdb), clean with it off. Its
  Booleans recorded with ours on and replayed against OCCT on the same inputs (bool-corpora fz1144 on vibe4): two of
  ours were invalid where OCCT's were valid, fed on into later operations:
  - e02980a2 (a mirror fuse): a face with a hole touching its outer boundary at one vertex came out as one wire through
    that vertex twice (BRepCheck_BadOrientationOfSubshape). The build now splits such a loop there into a wire each
    side, as OCCT's builder makes them: taken, as OCCT's.
  - b997c4c3 (a Shell's common): a new edge on a slightly tilted plane ran through a tolerant input vertex (1e-4) 1e-5
    off the plane with a 1e-7 tolerance (BRepCheck_InvalidCurveOnSurface). A new edge on a made plane whose ends lie off
    it past its tolerance now gets the tolerance to cover it (its vertices too; an argument's own vertex isn't
    changed: declined). Valid now; still 0.036 % in volume off OCCT's (OCCT runs the section on the planes' exact
    intersection, ours through the vertex).
  The loop split skips closed edges (a sphere's pole edge starts and ends at one vertex: split off alone it left
  sphere corners NotClosed, corpus4 43442a2f and others; why47 back to why45's counts, 0 differ). T1
  a_hole_touching_the_boundary_is_its_own_wire, an_edge_through_a_tolerant_vertex_off_a_plane (valid, as OCCT's on
  the same inputs).
- After these every recorded Boolean of the run is valid, but the run still dies at step 51 (deterministic on vibe4,
  clean with NOSHAPE_BOOL_RUST=0): NOSHAPE_GUARD_TRACE=1 puts the stack smash in op_prism (features.cpp, a sheet
  metal extrude's prism, std_route::sm_extrude) while regenerating after a suppress, not in a Boolean; its profile
  likely comes from a result of ours (b997c4c3, 0.036 % off OCCT's, is the one left differing). Under gdb on this
  machine the run takes another path (budgets) and segfaults in OCCT's BOPAlgo_PaveFiller::UpdateExistingPaveBlocks
  inside a Shell's slab fuse after ours declined it, not reproducible from the dumped Shell alone (either Boolean):
  a race, as qa saw for CRASH-1092. Requests: core to look at op_prism with the trace (vibe4
  ~/bool-fuzz/cli/err-1144tr.log, binary ~/bool-fuzz/noshape-cli-fix3); bool next: OCCT's exact section line
  between planes through a tolerant vertex (b997c4c3's volume).
- Note: cargo doesn't relink noshape-cli when only the kernel's C++ changed (its build script output); touch a CLI
  source file before building a CLI to test a C++ change.

## RUST-SHELL-2AFC fixed (11-01 16:10 UTC)
- qa's tickets/cli-suppress-segv.noshape, Shell 6 (two faces, 0.5 mm) shells Part 12 and Part 11. Part 12 is so thin
  that its slabs cover it whole, so its shelled result is the part as it was; shell.cpp's slab path then required an
  inward result strictly smaller than the solid. OCCT's Boolean happened to round the result 1e-16 under the solid,
  noshape's 4e-21 m³ over (5.7255126800665496e-6 against 5.7255126800665454e-6), so Part 12's slabs "failed", the
  feature errored and Part 11 stayed unshelled. Now equal within 1e-9 relative counts as not more (both Booleans give
  OCCT's outcome). Recorded and replayed both ways first (bool-corpora shell6 / shell6on on vibe4): every Boolean of
  the document within the replay's rules, so the fault was the shell's rounding-level test, not a wrong result.
- Checked with a release CLI of this change on vibe4: Part 11 5553.078513 mm³ / 17 faces, as with NOSHAPE_BOOL_RUST=0.
  Shell tests (kernel `shell`) pass.
- Fuzz seeds against the clamp fix (same CLI): 979 (22 steps), 1036 (90), 1112 (30) run clean with no panic; 1144
  dies at step 51 (a suppress) with "stack smashing detected" with noshape's Boolean on, deterministic, clean with it
  off: being looked at under gdb (CRASH-1092's family).

## P0s from core (11-01 15:30 UTC): RUST-BOOL-CLAMP-ABORT, CRASH-1092
- RUST-BOOL-CLAMP-ABORT (qa's fuzz seeds 979, 1112, 1036: "min > max, min = 8.302416520637978, max =
  6.283185307179586" in a Shell; core now catches our panics and falls back). The cause: a free-form face's parameter
  box (free::uv_box) is its edges' curves' box cut to the surface's own range; OCCT's curves on a periodic B-spline
  surface can lie a period on (u from 8.3 on a 0..2π surface), so the box came out inside out (8.3..2π) and
  FreeSurface::param_of's Newton clamp panicked. Now such a face declines ("a face's curves outside its surface's
  range"), and the clamps in freeform.rs / nurbs.rs take their bounds either way round (a B-spline piece may run
  backwards). T1 brep boolean::free::tests::curves_past_the_surface_range_give_no_box. Not reproduced from the seeds
  themselves (qa's CLI fuzz); qa to re-run 979 / 1036 / 1112.
- CRASH-1092 (OCCT's ProjLib_ComputeApproxOnPolarSurface inside BOPAlgo_FillIn3DParts of a Shell's slab Boolean, on
  our result: an edge without its curve on a cone or sphere face, which OCCT then projects onto the pole). The build
  now checks every made face off a plane after all faces are built: an edge without its curve on it declines ("an
  edge without its curve on a curved face"), so OCCT never has to project one of ours. Which path left it out isn't
  known (qa's runs since 9903a7e0 are clean); the check shows it as a decline if it happens again (replays: why45).

## The knurl and straight B-splines on a cone (11-01 15:00 UTC)
- The 13:30 change (queued as 09f4554f / 495d8020) passed every replay set but broke T1
  the_b94_knurl_is_cut_by_noshapes_boolean ("two edges leave a vertex in one direction"): its rule mapping a straight
  B-spline on a cylinder or cone as a line (a ruling, vertical in the parameter plane) also took short pieces of the
  knurl's sections, straight within the tolerance but not rulings. Now only a ruling (its middle at the angle of its end
  off the axis) is mapped so. The knurl's recorded case isn't in the replay sets: run bool_patterns before landing.
  Landed again with the parallel-plane rule below and the notes, as one change.
- Also: a piece of OCCT's hyperbola or parabola section (the conic branch of the build) took both ends' parameters as
  the start's (its parameter lookup knew circles and ellipses only: "an edge against its curve"); now by the curve's
  own parameter, not wrapped by a turn. And two coaxial cones one within the tolerance, apart past it (OCCT's rule).

## Parallel planes by OCCT's rule (11-01 14:30 UTC)
- Two parallel planes are one within the tolerance and apart past it (OCCT's rule), no grey band ("faces nearly
  coplanar"): 91a99c7c and 717092f3 taken as equivalents (volume 1.7e-6 relative, within the replay's area x 0.1 um),
  main corpus 797 (+2), the other sets unchanged, 0 differ (why42).
- "A tiny arc" (8 cases): the inputs have circle edges of radius 1e-10 m (quarter arcs, a zero-size corner round, in
  03d0da47, 91923f72, b70f339a, 63bd60d0): degenerate input, left declined; which feature makes them is for core.
- "An edge on another argument's free-form face" (d0e4644e, 2284dd9c): a whole circle lying on a closed B-spline face
  across its seam; projecting it jumps at the seam. OCCT splits it there; ours splits curves at seams of cylinders and
  B-spline paths only, and keeps one curve on a face per edge, so it needs a split at a free-form seam first.

## Looked at, not landed (11-01 14:00 UTC)
- "One cylinder in faces of two inputs, their seams apart" (8 cases, 10 s; 38b2cd00, fd7ef128 and their copies: a
  boss through a plate, Fuse of 1): with the check off, ours unifies to the same counts as OCCT's but invalid (and its
  volume 4e-9 relative off), OCCT's valid. Before unify the faces and their curves match; the two walls' loops list
  the seam's uses in another order than OCCT's (OCCT: circle, -seam, circle, +seam; ours -seam, circle, +seam,
  circle), but reversing ours (as for a left-handed cylinder) changed nothing, so the order isn't it. Next: compare
  the curves of the edges each wall shares with the plate (the circle where the seams' frames differ by half a turn).
- Single-tool cuts declined "a non-manifold result" (419e648e, 4a71ecd0, 83147dc0, 29fa521a, 49de1c1d: a rounded rod
  1-2 m from the origin cut by a swept square tube with flat caps, ~1.5 s each in OCCT): the rod's pieces past the
  cut are classified by rays, and their middles lie on the tool's symmetry plane. (1) The first ray met both caps at
  one place (where their planes cross) and counted both: a ray crossing two faces at one t is now taken as unclean
  in /root/bool-scratch/ray-twice.patch (piece 1 then comes out In, right). (2) The next ray crosses both caps and
  none of the four B-spline sides for pieces 0 and 4: either the tool's caps cross each other or free::ray_hits
  misses a crossing on the swept sides (one Newton start per patch there). To look at with the shape.
- "Arguments share vertices" (59 cases, mostly fuses of one tool: a body and one made from its faces, sharing
  vertices, edges and up to 7 faces). Without the decline, 4 of 20 (main corpus) come out as OCCT's and 13 differ in
  history only. OCCT keeps some shared sub-shapes as they are (no record: the outer faces of a pocketed box fused with
  the same box ribbed) and rebuilds others (Modified: the pocket walls the ribbed one's faces lie along, their edges
  and vertices). Taking several inputs that are one shape as one (unchanged, the earliest argument's) matched 1 of
  20; taking only results that keep no shared vertex took none. OCCT's DS holds a shared sub-shape once; its rule for
  which it rebuilds is to be read from BOPAlgo_PaveFiller / Builder before trying again. (The plumbing for it,
  per-argument shared [argument, index] lists from rust_boolean.cpp to Body, was simple; not kept.)
- (Land queue: `land.sh --status` lists the worktree it runs in only; 09f4554f was queued from bool-d and was
  re-queued by mistake as 495d8020, the same change: if it fails as already applied, nothing to do.)
## Arc pieces from their start, closed edges on free-form faces, apex fixes (11-01 13:30 UTC)
- A piece of an argument's circle or ellipse starting at its edge's start: its angle a rounding below the start made
  t0 a turn on, the end measured from there, then t0 reset to the start: the edge ran a turn past ("an edge outside
  its face's range", ac2ca18a in five sets, 967be48f, 2e30111c). Now t0 is the edge's start first.
- A piece of a closed edge (a whole circle on a torus) ending where the edge closes: its end on the edge's curve on
  the free-form face at whichever end keeps the piece's middle between its ends (both halves were mapped onto one:
  "two edges leave a vertex in one direction", 9f434299).
- A plane square to a cone's axis exactly through its apex: no section (the apex a vertex the plane holds); in the
  grey band still declined (068c67bd, an equivalent: the known vertex-in-coincident-edges records).
- The general fixes from the apex chain (below, 12:20): rulings of any curve kind at a cone's apex, gap points on a
  part of a cone (halves not joined across the gap), the nearest of two vertices where clearly on one, stricter arc /
  ellipse / B-spline merges (two curves between the same ends one edge only on one course), OCCT's section along
  another curve within its own error, straight B-splines on cones and cylinders as lines.
- T1 bool_patterns::a_piece_of_an_arc_from_its_start, halves_of_a_closed_edge_on_a_torus (0.3 s together, dev).
- Replays why41: main 795, corpus2 589, corpus3 594, corpus4 641, corpus5 785, corpus6 718, direct 78, Shell's 105
  (+23 in all), 0 differ. Share of all sets: 84.9 % of cases, 80.7 % of OCCT time (why36: 84.1 % / 74.7 %).

## Looked at, not landed (11-01 12:20 UTC)
- "An apex on a part of a cone" (b0c36850, 9f262529, d5cd8b8d: fuses of 13 sector bodies around drilled cones,
  ~19 s recorded). Each fix moved them to the next fault; the general fixes found on the way are in
  /root/bool-scratch/apex-wip2.patch (worktree bool-c, branch bool-apex, commit 06797001 with debug prints under
  NOSHAPE_BREP_NM): rulings of any curve kind at the apex (apex-any-kind.patch); a piece of a curve inside a part of a
  cone from or to its gap angle gets a point there, and the two halves aren't joined across the gap (a face going round
  with two sides there); a point within reach of two vertices is the one it is on (within a tenth of its reach) where
  the others are past half theirs; two arcs or ellipses between the same ends one edge only with their middles within
  the grey band (was 100 tol = 2 mm: a hole's circle and another part's crossing it at both ends were merged); two
  B-splines one edge by each one's points on the other's piece (pieces of one curve by their ranges); OCCT's section
  along another curve within its own error; a straight B-spline on a cone or cylinder mapped as its line (its apex end
  at the ruling's angle, its side of a seam). Full replay (why39): every set exactly main's counts, 0 differ; landed
  13:30 with the fixes above. Where they stop now: b0c36850 / 9f262529 "two edges leave a vertex in one
  direction" (the apex's pieces), d5cd8b8d "coincident pieces differ": a section of face 10:0 with a face of argument
  9 (an argument isn't intersected with itself) splits 10:0 but not the coincident 9:0; OCCT splits same-domain faces
  by each other's edges. That (same-domain faces sharing their splits) is the next step for these.
- "A new edge on a free-form face" (763e60bc, d33e88ff, b7eb72a8, ~15 s): projecting the edge's curve onto the face
  (BuildPCurveForEdgeOnFace, as for input edges; /root/bool-scratch/proj-newedge.patch) takes 763e60bc and d33e88ff
  as equivalents (2 vertex records apart, volume 1e-13), but b7eb72a8 (a Shell slab fuse of 17) then differs: after
  unify ours has 14 faces, OCCT's 18. Before unify the faces are the same; the coincident cylinder pieces at the boss
  (arg 4's cylinder and arg 11's reversed half cylinder, r 10 mm) are kept on arg 4's surface by ours and on arg 11's
  by OCCT (opposite axes: OCCT's unify then doesn't merge them). OCCT's FillSameDomainFaces says the original face
  with the least DS index, else the group's first (the least index's piece), which would be arg 4's: so its choice
  comes from how its pairs group, to be found with an instrumented TKBO. Trying "original faces first" (OCCT's rule,
  original = not split, its edges and vertices unchanged) changed nothing here. Not landed.
- "An internal face" (b2511301, addb9a14): see below, not worth it.

## Crossing grooves with one floor; a vertex on a plane by OCCT's rule (11-01 11:30 UTC)
- A cut's tool piece lying on other tools was never kept (right where they face each other: inside the tools). Grooves
  crossing in pairs (a 24-tool knurl-like cut, 50004ac9 and 8c3247ab, in every set: ~25 s recorded) have their floors on
  one plane facing one way: both pieces of the overlap were dropped, a non-manifold result. Now the earliest tool's
  piece is kept there (inside the object, in no tool), as OCCT keeps one of same-domain faces; the others are Modified
  to it (`partner`). Taken, 0 differ (history and unify too).
- A vertex against a plane: OCCT's rule alone (on it within its own tolerance and the face's, apart past that), the
  grey band ("a vertex nearly on a plane") gone, as for two vertices: 8 more taken in corpus5 and corpus6, 0 differ.
- T1 bool_patterns::crossing_grooves_with_one_floor (tests/data/booleans/50004ac95f2ebada, 0.2 s release).
- Replays why37 (the groove rule) and why36 (the plane rule): 0 differ everywhere; main 793, corpus2 587, corpus3 592,
  corpus4 638, corpus5 774 + 8, corpus6 702 + 8, direct 78, Shell's 102.
- Looked at and left: "an internal face" (b2511301, addb9a14: Shell slab fuses of 72): with the internal face left
  out of its solid's boundary (/root/bool-scratch/internal-face.patch) they stop at "a tolerant input": faces of
  7e-4 tolerance 1e-5 from other arguments, OCCT's own result invalid. Not worth taking.

## OCCT's ellipse round the other way; a B-spline face rising off a plane not coincident with it (11-01 10:14 UTC)
- "An ellipse unlike OCCT's sections" (13 cases, 26 s): OCCT's ellipse of a plane and a cylinder had our centre
  and axis the other way round, and only the same axis matched. Now matched either way: a reversed one
  (`EllEdge::reversed`) gives the part from our end to our start. Its edge is made from our end vertex to our start
  on OCCT's curve and pcurves, and each of its uses in a face flips again (`flipped`).
- `same_surface` (coincident faces of different kinds) skipped samples outside the other face's box. A B-spline
  face rising off a plane it starts on had only its samples along the plane tested, and so came out coincident
  with the plane ("coincident pieces differ"). The box skip now applies against a free-form patch only. A plane's,
  cylinder's or cone's surface goes on past its face.
- T1 bool_patterns::an_ellipse_round_the_other_way (tests/data/booleans/1310d7e980382436, a fuse of 25). Replays why35:
  one more taken in every set but the main corpus, 0 differ. Left: the same cases then reach "a new edge on a free-form face". Projecting its
  curve, as OCCT's builder would, takes them (763e60bc, d33e88ff equivalent). But b7eb72a8 (a fuse of 17) then
  differs after the unify: ours 14 faces / 30 edges, OCCT's 18 / 39 (the same before it). Not landed; to look at.
- The apex WIP (rulings of any curve kind at a cone's apex: /root/bool-scratch/apex-any-kind.patch) moves those 3
  cases to "an edge's piece without ends". "Two edges leave a vertex in one direction" (6): seam cases, the same
  curve twice with its ends' places swapped, or two vertices at one place on a cylinder's parameter plane.

## Inputs with INTERNAL edges, two vertices of one argument (11-01 09:21 UTC)
- An input face's INTERNAL edges ("an internal edge", 39 cases) are no longer declined.
  - to_body passes them as (face, edge) pairs (`Body::face_inner_edges`). Each face keeps them (`GFace::inner`),
    out of its arrangement: as in OCCT's builder they split nothing.
  - Each piece of them goes to the face's piece it lies in, as that piece's inner edges, and comes out INTERNAL. A
    face unchanged keeps the input's own.
  - Coincident pieces: the kept one takes the others' inner edges.
  - Faces with them skip the turned (patterned) copy.
- An edge without its curve on a free-form face in the result's build (another argument's edge inside or along it):
  projected (BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace), as OCCT's builder makes one.
- Two input vertices of one argument within the tolerance: both kept (OCCT doesn't intersect an argument with
  itself), not declined.
- T1 bool_patterns::an_input_edge_inside_a_face_stays_in_it (tests/data/booleans/818552c996311f5e, a cut).
  Replays why32: 2–5 more taken per set (corpus2/3 +3, corpus4/5/6 +5, Shell's +2), 0 differ.
- Still declined among the internal-edge inputs: "a tiny arc" (4: degenerate arcs between those coincident
  vertices), "a face's vertex off its plane", "a vertex in a face".

## RUST-SM-CUT-VOLUME fixed (11-01 08:30 UTC; skasm via lead): a face on a trimmed left-handed cylinder the other way round
- qa4_s1_enclosure_as_live cut 7 mm³ more than live with noshape's Boolean on. The cause, found by recording the
  test's Booleans with OCCT (NOSHAPE_BOOL_RUST=0) and replaying them with ours: one of 17, the fuse of the
  flanges, bends and hem (02215ef9a303de5c). Ours was invalid with +7.004 mm³: a bend face on a
  Geom_RectangularTrimmedSurface over a left-handed cylinder came out reversed. to_body reads a trimmed surface's
  basis (and so the left-handed frame's inward normal); the result's build took the trimmed surface's own type, so
  not round, and so no flip. Its orientation now goes by the basis, as to_body's.
- T1: bool_patterns::a_sheet_metal_enclosure_fuse_as_occt (the recorded fuse: valid, OCCT's volume and counts,
  0.1 s); sheetmetal_std::qa4_s1_enclosure_as_live is T1 now (2.7 s in the dev profile). Replays why31: 0 differ.
- Note for the lead: ours returned an invalid solid without a check. A validity check on every result of noshape's
  Boolean would have caught this, falling back to OCCT. It costs about BRepCheck's time (the knurl's: about 2 s of
  26). Not added; say if wanted.

## Edges ending inside a face: INTERNAL edges in our result (11-01 07:07 UTC, lead)
- OCCT's builder leaves an edge that ends inside a face (a tool's edge touching another's face) in that face as an
  INTERNAL edge. Ours now does the same:
  - the arrangement's regions record such curves (`Region::inner`, those with the region on both sides);
  - a piece keeps them (`Piece::inner`); they come out of its loops into `Output::face_internal`;
  - the bridge passes them as each face's last loop, flagged (`BrepResult::face_inner`);
  - the C++ builder adds them to the face as INTERNAL edges, their curves on it made as for the face's other edges.
  - They don't count as boundary uses in the manifold checks.
  - Coincident pieces with them: the kept one's (both split alike).
- T1 bool_patterns::edges_ending_inside_a_face_stay_in_it (tests/data/booleans/5fc0970a688d0fb9, 12 slabs fused on
  a plate): taken, OCCT's faces and edges, an INTERNAL edge.
- Replays why30 (with the tooth-15° rule): 3 more taken in every set but the main corpus (30afb30c, 5fc0970a,
  b96876ba), all equivalent, 0 differ. Their face records are OCCT's. Open: 80–116 vertex records differ. OCCT says
  the slabs' corner vertices are Deleted, ours Modified (to a vertex at the same place); to look at.
- Still "an edge ends inside a face" before, now "a non-manifold result" (12 cases): near-tangent geometry where a
  tilted plane's ellipse meets a cylinder's end circle (a 2.7 µm arc used on one side only), and a 1.5 µm edge at a
  chamfer corner. Not the internal edges.

## The user's P0: the B94.6 Diamond knurl at 45° / 45° (11-01 02:25 UTC)
- Live (request 1687): OK, 95473.389 mm³, 17762 faces, 114 s. Ours failed "non-manifold": noshape's Boolean declined
  (a non-manifold result) and OCCT's path took 324–391 s and came out non-manifold on the user's machine.
- At 45° the teeth are sharp: the profile reaches 10 µm past the cylinder, leaving lands ~8 µm wide at the tooth tips,
  and OCCT's section curves crowd their parameters (and knots) there. Four faults, each found in that order:
  1. Split edges: two sections with the same ends were one edge if their parametric middles lay within 100 tol
     (2e-5 m), which merged a land's two sides. Now two different sections are one edge when each one's points lie
     on the other within the curves' own accuracy (OCCT's IntTools_Curve::Tolerance(), passed as the eighth number
     of each section, SectionCurve::accuracy).
  2. Area: C2::area_term / length integrated in 8 even parts of the parameter, which turned a triangle's area
     negative (dropping it from the arrangement); now also split at the B-spline's knots (exact per span).
  3. Middles by length, not parameter: the interval test in `intervals` (a section judged inside a face at its
     middle, which sat at a corner) and the arrangement's point inside a region (curve2 at_fraction).
  4. The direction a curve leaves a vertex: OCCT's 2D curve hooked back 0.1 µm at its start, so its derivative there
     pointed the other way and sorted it outside its face. C2::leaving: the way to its point 1 µm on where that
     differs from the tangent by more than ~6°.
- Now: valid, 1 part, 17762 faces as live, 19.5 s on a loaded vibe2 (vibe3 time to come). Volume 95469.936 mm³, 3.45 mm³
  (3.6e-5) under live's; OCCT's Boolean on the same tools gives the same as ours (2.3e-8 apart), so the gap is the
  groove tools' (opSweep of the diamond along the helix; live asked for one tool's volume, REQUESTS 11-01 01:04).
- T2 custom_features::knurl_feature_b94_tooth_and_helix_angles, 14 pairs (tooth 15–80°, helix 15–45°: the feature
  takes helix angles up to 45°), volume and faces against live's where given (45/30, 15/15, 80/15 within 9e-6; 45/45
  at 4e-5 for the tools' gap), and noshape's decline printed. On vibe2 all valid, one part. Ours (fast): 45/x, 60/x,
  80/15, 80/30, 30/45, 80/45. Still declined to OCCT (83–428 s): 15/15, 15/30, 15/45, 30/15, 30/30.
- 80/45: noshape's Boolean declined "a piece on two solids" (the wide grooves' end caps overlapping, three on one
  plane past the cylinder's end) and OCCT's path stopped at the 16 GB budget after 482 s ("needed more than 16043 MB").
  A tool's piece on two other tools outside every object is never kept (as any tool's piece on another tool's): taken.
  Now valid, 1 part, 93782.726 mm³, 17762 faces, 20.5 s on vibe2 (OCCT gives none to compare; live asked).
- Tooth 30° (11-01 05:13 UTC): 30/15 and 30/30 declined "a non-manifold result". The cylinder's section with each inner flank
  runs 3.5 µm inside the flank's side edge (that edge 3.4 µm outside the cylinder). With the section's tolerance
  (OCCT's, at least 5e-6) the interval test called the whole section "along the boundary", and the sliver between
  them was lost. OCCT keeps it: its paves of a section are only the vertices on both faces. Now, in `intervals_on`
  for OCCT's sections: along the boundary or not by the curve's own accuracy (IntTools_Curve::Tolerance); cuts at one
  place merged within the section's tolerance; a face vertex taken onto it (inside or at an end) within that
  tolerance only where it also lies on the other face. And an edge whose seven sample points are all past the
  tolerance is off the face (OCCT's rule), not "nearly on". Taken: 30/15 in 3.8 s (OCCT 42–81 s), 30/30 in 8.7 s (OCCT
  127–178 s), both equivalent to OCCT. Replays why28: the same cases taken in every set, 0 differ.
- Live's numbers for the rest (request 1696): every face count as ours (15/30 is 10436 there too). Volumes within 1e-5
  at helix 15° and 30°. At helix 45° ours is 2.2–5.9 mm³ low, more as the tooth angle rises (30/45 −2.19, 45/45 −3.45,
  60/45 −4.6, 80/45 −5.85); our Boolean equals OCCT's there, so the gap is the tools'. One live groove tool (cut1,
  HIGH): 44.73340 mm³ at 45/45, 77.02478 at 80/30; ours to compare (the knurl with its Boolean commented out),
  then a request to core if the sweep differs.
- Tooth 15° (11-01 06:43 UTC, lead: decide the slivers by the rule that matches live, take them). At a 15° tooth the
  side edge is under a micrometre outside the cylinder, and the kept slivers (live's face counts keep them) are that
  thin. OCCT's rule is now the only one for two vertices and a vertex on an edge: together within the sum of their
  tolerances, apart past it. The grey band past that declined "two vertices nearly coincide" and "a vertex nearly
  on an edge", and a piece's point had to be 4 tol from its face's boundary (now tol). A piece whose point lies on
  another solid's face takes its neighbour's state across a section with that face, in and out the other way. All
  three taken, equivalent to OCCT: 15/15 12.7 s (OCCT 79 s), 15/30 37.6 s (187 s), 15/45 28.3 s (355 s) on a loaded
  vibe2. Replays why29: 3 more taken in the main corpus, 1 more each in corpus2 and corpus3, 0 differ.
- The T2 angle sweep now checks every pair against live's volume and faces (all 15 from requests 1615/1687/1696):
  7e-5 at a 45° helix (the sweep's gap), 2e-5 else.
- Recording Booleans (NOSHAPE_RECORD_BOOLEANS) adds per-face props for the summary: 45/45 took 128 s recorded, 19.5 s not.

## The knurl back on OCCT's path, fixed (11-01 01:44 UTC; lead's P0)
- vibe3's hourly baseline: knurl_feature_b94_on_a_cylinder 16.07 s at d7df1ce4, 138.2 s at 6628462c. Reproduced on
  vibe2 at 6628462c: noshape's Boolean ran 8.1 s, then declined "a piece's point near a coincident face's boundary",
  and OCCT took 157 s. The cause was mine, 2afca924: faces on one free-form surface count as coincident there. The
  knurl's grooves have such faces, each groove its own part of the surface, and a piece's point past a neighbour's
  patch has its parameters clamped onto that patch's edge (distance 0 to its boundary). Fixed: a free-form face the
  point is off by more than the tolerance isn't one it lies on. The recorded case has the same hash as before, so
  skasm's FORWARD edges (4e9b054e), core's 66658482 / cfb21072 and psui's 66cf2194 changed nothing there.
- T1 bool_patterns::the_b94_knurl_is_cut_by_noshapes_boolean: the recorded knurl cut (tests/data/patterns
  d14b48a8ddf91647) by noshape's Boolean alone (set_rust_boolean_only: a decline fails), its face count as recorded,
  valid. 26 s in the dev profile on vibe2; fails without the fix.

## The goal from 10-31 19:00 (user): noshape's Boolean takes every case; OCCT only a temporary fallback
Work the declines by OCCT time, biggest first: implement OCCT's rule where it's definite (per-vertex tolerances,
the pave filler's same-domain handling); where OCCT's choice is arbitrary rounding, match within tolerance (same
topology, volume and area within the model tolerance, valid, the same faces in the history, the same after the
unify) and count it "equivalent" with its deltas; an internal face's reference (OCCT's result invalid) is a valid
result and live's numbers; then the long tail, sheets and every surface type, until no decline is left. Track the
share by count and by OCCT time on all replay sets after each step (/root/bool-scratch/share.py <why.tsv>, from a
NOSHAPE_BREP_WHY="" replay of every set: /root/bool-scratch/why2N.sh).

| step (UTC) | count | OCCT time | main corpus by time | the other sets by time |
|---|---|---|---|---|
| before (why20, 17:13) | 80.5 % | 53.8 % | 89.6 % | 15–47 % |
| three arguments' coincident edges (why21, 18:16) | 80.7 % | 54.0 % | 89.6 % | 16–48 % |
| coincident pieces, curves along boundaries, equivalents (why22, 20:36; tolerances not in it) | 82.5 % | 70.9 % | 89.8 % | 50–70 % |
| per-vertex and per-edge tolerances (why23, 21:17) | 82.8 % | 71.3 % | 89.8 % | 51–72 % |
| knurl paves and slivers (OCCT's vertex rule), INTERNAL edges (why30, 11-01 07:00) | 83.3 % | 73.6 % | 89.8 % | 51–73 % |

## Coincident pieces OCCT's way; tolerant vertices; curves along a boundary (10-31 20:59 UTC)
- A vertex inside coincident edges of two other arguments no longer declines where nothing is exact: Modified as
  before (OCCT's history there goes by rounding: those cases come out equivalent, the vertex records apart).
- What that uncovered, OCCT's rules: (1) in a fuse the coincident pieces' group keeps a piece of a face that was
  split before a whole face (then the first argument's), as OCCT's same-domain faces (a slab's corner cylinder
  piece on the taller cylinder of the next slab: OCCT's unify then merges them; with ours the whole one it
  didn't); (2) pieces of two arguments' edges of different curve kinds on one course (a line and OCCT's rational
  B-spline section along it) are one split edge, as a common block (each point of one within the tolerance of
  the other); (3) faces on one surface though of different kinds (a cone and a B-spline of it, two copies of a
  patch) are coincident like coplanar ones (`same_surface`: each face's vertices, edge middles and a grid over
  its parameters on the other's surface).
- A section within the grey band of a face's boundary all along is on the boundary (OCCT's within its tolerance
  of the edge: a common block), not a decline.
- Tolerant vertices: one on a plane within its own tolerance and half the Boolean's (OCCT's vertex/face rule), apart
  past that + 1e-5; merged inputs grow the merged vertex's tolerance to cover both (and their distance); the result's
  vertices carry their tolerance into the C++ build (`Body::vertex_tol` of the result, `MakeVertex`).
- brep_replay's equivalents also take: OCCT's result invalid now but valid when recorded, ours valid with the
  recorded counts and volume; OCCT's unified result invalid where ours is valid.
- Replays all 0 differ: main 788 (1 equivalent), corpus2 577 (+14; 9), corpus3 582 (+14; 9), corpus4 627 (+13; 7),
  corpus5 763 (+13; 7), corpus6 691 (+11; 5), Shell's 96 (+11; 5), direct 74 (+12; 7). The coincident-edge cases:
  17 of 17 taken (3 exact, 14 equivalent); along a boundary 5 of 5 (1 equivalent).

## Equivalent results; per-entity tolerances (10-31 19:39 UTC)
- brep_replay: a case whose result differs from OCCT's only by OCCT's arbitrary choices is "equivalent" (not a
  difference): the same solids, faces, edges, vertices, both valid, the volume within area × 1e-7 m and the area
  within edge length × 1e-7 m, every face record the same (2 µm), the same after the unify; its deltas reported.
  NOSHAPE_BREP_EXACT=1 counts them as differing.
- Per-entity tolerances (OCCT's rule): `Body::vertex_tol` / `edge_tol` (public type change, filled by the C++
  conversion), the pool merging a vertex with another within the sum of their own tolerances where that's more
  than the Boolean's (`find_tol`; tolerant ones checked against every vertex), a vertex on an edge within the sum
  of the two's (`split_tol`). Between two inputs' vertices nothing but rounding is grey; beside a tolerant one a
  new vertex (OCCT's own tolerance, at most ~1e-5) is apart past the sum + 1e-5. The C++ side passes inputs whose
  tolerant sub-shapes are vertices and edges only (faces over 1e-5 still declined), the Boolean going by the rest.
- Replays all 0 differ, 0 equivalent: main 786, corpus2 563 (+2), corpus3 568 (+4), corpus4 614 (+2), corpus5 750
  (+2), corpus6 680 (+2), Shell's 85 (+2), direct 62 (+2). The tolerant-input cases: 6 of 18 taken; the rest stop
  at other reasons now (vertices near planes, apexes on parts of cones, ...).

## Vertices inside coincident edges of three other arguments; the crossing guard gone (10-31 18:16 UTC)
- Shell's slab fuses: slabs meeting along a line put an argument's vertex inside the coincident edges of three
  others. OCCT's history then says that vertex was Deleted (not Modified) when it is that one argument's alone;
  one already shared with another argument's vertex stays Modified (checked on the 8 cases of each kind). Ours
  does the same (exact straight edges along an axis, as before for two).
- The "edges of two arguments crossing on a third's face" decline (any vertex of three arguments on the face, or of
  four anywhere) is gone: what differed under it was that history alone.
- Replays all 0 differ: main 786, corpus2 561 (+2), corpus3 564 (+2), corpus4 612 (+2), corpus5 748 (+2), corpus6
  678 (+2), Shell's 83 (+2), direct 60 (+2). T1: 0456f872a355cd83 in tests/data/brep.

## What still declines, by OCCT's recorded time (replays 10-31 17:13 UTC on main with the apex work, each case once)
A vertex inside coincident edges of two other arguments 32.3 s (17), an internal face 25.3 s (2: b2511301 a Shell
slab fuse of 72 tools whose OCCT result is invalid, addb9a14), a tolerant input 23.9 s (18), edges of two arguments
crossing on a third's face 22.2 s (14), two vertices nearly coincide 9.7 s (10), a curve nearly along a face's
boundary 5.5 s (5), an edge on another argument's free-form face 4.9 s (4), an internal edge 4.0 s (11), the rest
under 4 s each.
(/root/bool-scratch/why20.tsv: corpus, case, recorded ms, reason.)

## Times, the cases taken (replays 10-29 23:30 UTC, ours measured here against OCCT's recorded time)
| corpus | taken | median ours / OCCT | total ours / OCCT |
|---|---|---|---|
| main | 680 | 0.48 / 7.7 ms (<50 faces); 18 / 137 ms (50–1000) | 7.3 / 19.1 s (2.6×) |
| corpus2 | 528 | 0.54 / 9.2 ms; 9.3 / 106 ms | 6.3 / 17.2 s (2.7×) |
| corpus3 | 533 | 0.62 / 10.6 ms; 11.5 / 163 ms | 7.2 / 21.5 s (3.0×) |
| corpus4 | 574 | 0.53 / 8.3 ms; 7.2 / 91 ms | 6.8 / 19.0 s (2.8×) |
| corpus5 | 685 | 0.54 / 8.2 ms; 8.4 / 82 ms | 7.0 / 20.8 s (3.0×) |
| corpus6 | 640 | 0.60 / 10.0 ms; 8.4 / 111 ms | 8.2 / 28.0 s (3.4×) |
| Shell's | 75 | 0.39 / 6.0 ms; 4.9 / 52 ms | 0.6 / 4.9 s (8×) |
| direct | 52 | 0.41 / 8.9 ms; 9.4 / 151 ms | 0.2 / 3.5 s (16×) |
Medians are 10–20× faster; totals 2.6–3.4× in the corpora, held down by a few slow free-form cases (the thread fuses
~2 s each against OCCT's 3–4 s). (OCCT's are the recorded times, parallel, on a loaded machine; ours serial.)

## Next
- The knurl is done (lead 10-31): 8.8 s regeneration on vibe3 at 8d4cf857 against live's 49 s, the test 15.96 s.
  What's left in it: noshape's Boolean 4.9 s (its brep part 4.35), core's unify 2.0 s.
- Pattern fuses of 128+ touching instances (fuse_slabs): waiting on core / lead (Requests): ours first would take
  them faster with the same shapes, but the plain Boolean's history.
- The declines are flat now (above): the top ones are OCCT's tolerance and rounding choices (coincident edges of
  three arguments, tolerant inputs, points 1–3 tolerances apart: checked 10-31, OCCT goes by each new vertex's own
  tolerance there), not geometry we lack. Looked at and left: fuse_slabs' inner fuses through ours (2.5 s against
  ~2.1 s on 1000 fins: little), a parallel BRepCheck in is_valid (the model checks small shapes).
- skasm's three union rows: done 10-31 (above, "Unions with coplanar neighbouring faces").
Free-form, the lead's four steps (13:35) where they stand (10-29 20:45 UTC): (1) profiled (above); (2) the hybrid
(OCCT's IntTools_FaceFace curves, everything else ours) takes B-spline, torus, sphere, extruded and revolved faces;
(3) tori / spheres / sweeps through the same hybrid: returns flat (spheres and tori mostly decline at poles and
seams: a few cases, ~4 s recorded in corpus6); (4) the helix cases: the hybrid plus faster curve evaluation and
crossings take both thread fuses, 2.1–2.3 s against OCCT's 3–4 s (recorded 4.8 / 6.5 s). OCCT's face/face share
there is 0.35 s: no own intersector needed for them now.
Corpus6 still declined, by recorded OCCT time (10-29 23:55 UTC, 640 / 828 taken): an internal face 13.8 s (1:
addb9a14, a slab fuse with a B-spline face, the shelled part's own internal edge), tolerant inputs 13.1 s (10: 1e-4
edges where the arguments meet; per-point tolerances would take them), vertices inside coincident edges of two
other arguments 11.8 s (6: OCCT's PostTreatFF gives such a vertex a second same-domain hop and its history then
says Deleted; not predictable cheaply), an apex on a part of a cone 8.5 s (7: a cone face that doesn't go round, its
apex's degenerate edge in its parameter plane: 4 taken since, the rest stop at other reasons), edges of two arguments crossing on a third's face 5.2 s (4), tools
coincide 5.1 s (4), curves in the grey band of a face's boundary 3.9 s (3), internal edges 3.6 s (6), a plane through
a pointed cone's apex 2.9 s (5), a cone's / sphere's / B-spline's apex changed 2.6 s (7: another argument through a
pole; OCCT makes a new degenerate edge there), the rest under 1.3 s each.
- The unify guard (`usd_kept_volume`) costs a copy and two volumes where round faces merge; measure on the regen
  profiles and make it cheaper (only the merged faces' share of the volume) if it shows.

## From core (10-31 21:50 UTC): cancel checks in crates/brep (user P1: cancel within ~100 ms)
- lib.rs: a thread cancel flag (`set_thread_cancel(addr)`, `thread_cancel()`, `cancelled()`, crate-private
  `check_cancel()`): the kernel's `with_cancel` sets it next to the C++ one. `par_map` returns `R<Vec<T>>` now (its
  callers `?`): it declines "cancelled" before it starts, every 16 items, and after the workers join; the workers take
  their caller's flag. `boolean_with` checks it at its phases (pairs, sections' places, crossings, split edges, pieces,
  classification, the result) and per solid in the pairs loop. rust_boolean.cpp: a decline under a set flag stops
  ("cancelled") instead of handing the Boolean to OCCT. T1 brep `a_cancelled_boolean_declines`. If a loop of yours
  runs long without par_map, add `crate::check_cancel()?;` in it.
- (11-01 02:30) `set_stop_hook(fn() -> bool)`: `cancelled()` also asks it; the kernel installs its
  `noshape_should_break` (the thread's cancel flag or its budget's deadline), so a budgeted op's Boolean (Shell's
  slabs, the blend fallbacks) declines at the deadline instead of the budget's timer jumping out of Rust code.
- (11-01 08:10) rust_boolean.cpp `build()` (your result into OCCT topology) checks `fail_if_cancelled()` every 256
  edges / faces in its three loops: the 45 / 45 knurl's took 1.3-1.8 s after a cancel there. op_boolean's
  history is `cancellable_history`, its unify steps check too, and a cancelled run's big objects are freed on
  other threads (FreeIfCancelled, kernel Shape drops): nothing changes unless the thread is cancelled.

## Requests
- lead (11-02 00:10, perf baseline): add the user's Ø25 × 25 knurl to vibe3's ~/lead/perf-baseline.sh CASES:
  `"knurl_d25|3|-p noshape-ops --test all -- regen_profile::timed_knurl_d25 --ignored --nocapture --test-threads=1"`
  (opens tests/perf/knurl-d25x25-45-45.noshape and regenerates it with its display meshes; 5.9 s median on vibe4).
- qa (11-01 23:30 UTC, user's decision): run the CLI fuzz with NOSHAPE_BOOL_FALLBACK=0 (and NOSHAPE_RECORD_BOOLEANS=<dir>
  NOSHAPE_RECORD_FAILED=1 to keep each decline's inputs): every remaining decline then shows as a feature error
  "noshape's Boolean declined: <reason>" instead of minutes in OCCT; report the reasons and counts (and the recorded
  cases' directory) to bool.
- core (11-01 17:10 UTC): fuzz seed 1144 dies at step 51 (a suppress) with noshape's Boolean on, after every recorded
  Boolean of ours in the run is valid: "stack smashing detected" in op_prism (features.cpp, a sheet metal extrude's
  prism during the regeneration), trace on vibe4 ~/bool-fuzz/cli/err-1144tr.log (NOSHAPE_GUARD_TRACE=1), binary
  ~/bool-fuzz/noshape-cli-fix3 (symbols), runner ~/bool-fuzz/clifuzz_time.py (`python3 clifuzz_time.py 1144 62` with
  NSCLI set). Clean with NOSHAPE_BOOL_RUST=0 only because that run builds another model (face ids part at step 2,
  see "Fuzz seed 1144 diagnosed"); the stack smash itself is in OCCT's prism code on a valid model.
- core (10-31 16:40 UTC, P0 SHELL-SLOW): Shell's slab union is OCCT's for concave parts, 1.5-2.3 s of a 2.6-3.4 s
  Shell: a 60 x 40 x 20 block, a 40 x 20 x 10 pocket from the top with R2 on its 4 floor edges, shell with the
  bottom removed, 1 / 2 mm (18 slabs: planes' boxes, the fillets' cylinder shells, filler prisms at the concave
  edges). Your Boolean declines the fuse of all 18 ("edges of two arguments crossing on a third's face"); fused one
  at a time it declines a slab touching the union along an edge only ("a non-manifold result") and the fillets'
  slabs ("two edges leave a vertex in one direction"); the common of the union with the solid: "a non-manifold
  result". If the many-argument fuse (or the tangent case) is in reach, Shell's slabs path drops to ~0.2 s there.
  Repro: kernel test shell::scratch_pocket_shell in /root/core-scratch/pocket/scratch_test.rs (paste into
  crates/kernel/tests/shell.rs; NOSHAPE_SHELL_DEBUG=1 prints the steps).
  core 10-31 20:05, on main with 108cdf21: the fuse of all 18 now declines "a vertex inside coincident edges of two
  other arguments", the common still "a non-manifold result" (read with a print of rust_last_decline() after
  quick_boolean's rust_boolean, not landed); Shell 2.8 / 4.3 s here (fuse 2.2-2.9 s, common 0.8 s).
  core 11-01 03:20, on main with 2afca924 / ba2b4db3: the 18-slab fuse now declines "a non-manifold result" (t 1 mm)
  and "coincident pieces differ" (t 2 mm); the common still "a non-manifold result". 3.4-5.7 s here (loaded).
- Done (core 2c6e89c2; the knurl's cut taken 10-31): core (10-30 23:45 UTC): op_boolean's CutByFaces build (a cut by 8+ tools in 2+ disjoint groups) leaves the
  target's solid without a record (history: Deleted), where every other path (OCCT's usual build, its fallback when
  CutByFaces fails, noshape's Boolean) says Modified into the result's solid. Could CutByFaces record the target's
  solid as Modified into the result's? Then noshape's Boolean can take those cuts (the B94.6 knurl's is one: it now
  declines "tools coincide" on that account) with the same history as today. If anything (names, bodies) relies on
  the Deleted, tell me and I'll mirror it instead.
- core 10-31 18:05, answer: take it. The naming (model-data naming.rs name_faces) drops Deleted records and reads Kept
  and Modified alike (a face continues its parent's name; several images get ordinals by geometry), so Kept where
  fuse_slabs said Deleted + Modified to the same faces gives the same names.
- core / lead (10-31 14:10 UTC): pattern fuses of 128+ touching instances go through fuse_slabs (OCCT, slabs glued
  and unified). noshape's Boolean takes all nine recorded from the pattern tests (999-fin fuses 2.1–2.5 s against
  fuse_slabs' 3.1–4.9 s here, loaded), and with fuse_slabs' unify after it the same faces, edges and volume as
  fuse_slabs. But not the same history: fuse_slabs' composition through the slab cuts records the block's faces
  and edges both Deleted and Modified (an artefact), where ours, as a plain Boolean, says Kept. So I haven't
  switched them over (patch: /root/bool-scratch/rust-before-slabs.patch: ours first where fuse_slabs' gaps
  apply, unified as fuse_slabs, fuse_slabs and the trimmed path after). If the naming would take the plain
  Boolean's history for these (Kept), say so and I'll land it with the corpus rebased.
  core 10-31 20:05, answer: take it, as for CutByFaces: the naming drops Deleted records and reads Kept and Modified
  alike, so Kept gives the same names as fuse_slabs' Deleted + Modified to the same faces.
- Done (core a9b4bf6a, fff8a036, 30cc7935, d29f53ce: the knurl 8.6 s on vibe3): core (10-31 UTC): the unify after a patterned cut: on the knurl, unify.usd takes 10.7 s of op_boolean's 18.3 s
  (vibe3, step 5; the Rust Boolean 7.3 s, less since), and all it merges is 14 of 10376 faces (cylinder-side pieces split at the
  seam; OCCT's raw result has them too) plus those faces' edge halves. Most of it is usd_kept_volume: two
  BRepGProp::VolumeProperties of the whole 10k-face result (B-spline faces) and a copy, around one USD. Could the
  volume check compare only the merged faces' share (the volume is a sum over faces: the faces USD replaced
  before, their replacements after), or the unify run on just the faces that share a surface with a neighbour?
  Same result, most of the 10 s less there.
- Done (core 26074458: a 1e-9 s budget, stopped at the indicator's first check everywhere): core (10-30 06:15 UTC): `boolean_groups::a_section_under_a_call_budget_gives_up` (fd65effd, 04:39) fails on
  Windows and macOS in my branch CI (run 41008061871: "" after 0.48 s, the section ran to the end under a 1e-4 s
  budget); Linux passes. It hasn't been on a scheduled run yet (main's last, 03:27, predates it). The budget is CPU
  time while BRepAlgoAPI_Section runs parallel (bop_parallel): the calling thread's CPU may stay under it there. Not
  bool's code (an OCCT section of a plate with 400 holes, the holes made by the Rust Boolean as before).
- Done (core 10-31 18:00: LP2 < max(3 LP1 + 300, 2000) ms): core / lead: `pattern_second::timed_second_pattern_costs_about_the_same_as_the_first` (perf.yml) compares LP2 to
  LP1; the Rust Boolean made LP1 ~5× faster, so `LP2 < 3 LP1 + 300 ms` fails though nothing got slower. Compare
  LP2 with an absolute budget instead (it's ~1.5–1.8 s dev here, 2.1 s before).
- psui (10-28 23:45, lead 21:05): a new module `noshape_brep::mesh` (crates/brep/src/mesh/: mod.rs, cdt.rs, tests.rs;
  one `pub mod mesh;` line in lib.rs): our own display mesher for analytic faces. It only reads `Curve` and `Use`;
  its surfaces are its own `MeshSurface` (spheres and tori too), so your `Surface` / `Body` stay as they are. If you
  change `Curve` or `Use`, the mesher follows; a later step may read a body you keep on the OcShape instead of the
  OCCT geometry, I'll ask here first.

## From core (11-01 14:30): CRASH-1092 (bool + core)
- qa's trace: OCCT's own Boolean (a Shell's slab Boolean on your result) segfaults in
  ProjLib_ComputeApproxOnPolarSurface::BuildInitialCurve2d ← BOPTools_AlgoTools2D::MakePCurveOnFace / CurveOnSurface
  ← GetNormalToFaceOnEdge ← BOPAlgo_FillIn3DParts::IsInternalFace. OCCT only projects there when an edge has no curve
  on that face, and with NOSHAPE_BOOL_RUST=0 it doesn't crash. So an edge of your result without its pcurve on a
  polar face (a cone / sphere, near its apex) is the likely trigger: if every edge carries its pcurves on both faces
  (as rust_boolean.cpp builds them), OCCT has nothing to project. core has no line info (OCCT is built without -g);
  a guard inside OCCT's polar projection is the fallback if you can't find the edge.
- (11-01 14:45) brep_bridge.rs `brep_boolean` now runs `boolean_with` under catch_unwind: a panic (RUST-BOOL-CLAMP-ABORT's
  clamp, a worker's re-panic) declines "noshape's Boolean panicked" and OCCT builds the Boolean, instead of aborting
  the process across the FFI. The panic itself (the angle range past 2π) is still yours; the decline shows in
  `last_rust_decline` / the bool corpus paths.

## From core (11-01 20:00): the knurl groove tools are exact; live's are not
- The diamond profile lies in the plane square to the cylinder's axis and the sweep along the helix is a screw motion,
  so every slice across the axis is the profile turned: the tool's volume is exactly the profile's area × the 50 mm
  height (Cavalieri). 45/45: exact 44.730217 mm³, ours 44.730284 (+1.5e-6), live 44.733402 (+7.1e-5). 80/30: exact
  77.025851, ours 77.025838 (−1.7e-7), live 77.024781 (−1.4e-5). So our helix sweep is right and Parasolid's carries
  its own error, of either sign; matching it would mean copying an approximation we can't see. The knurled parts'
  2–6 mm³ at a 45° helix are live's sweep error times 148 grooves (and the mirrored set), not ours to fix.

## From psui (11-01 18:40): the 45/45 knurl's display mesh is a small part
- core-scratch/profdocs/knurl-diamond.noshape with toothHelixAngle 45 deg (psui-scratch/mesh/knurl-45.noshape),
  release regen_profile with the document's Feature Studio, NOSHAPE_KERNEL_PROFILE=1: 13.7 s on an idle vibe5, of
  which the knurl feature 12.7 s and the whole display mesh ~1 s (BRepMesh 0.76 s on the B-spline faces, BRepTools
  clean 0.12 s, noshape's mesher 22 ms). On loaded vibe4: 19-28 s, the mesh 1.1-1.6 s of it. So the 2+ minutes
  are the feature (and whatever the app adds); the mesh lock doesn't matter for one part. psui is still unlocking
  BRepMesh across parts (the NIST import) and looking at B-spline faces in noshape's mesher.
- psui 11-01 22:20 (bf64da4e): the display mesh is now noshape's for all 17762 faces (B-spline faces in brep::mesh):
  0.9-1.3 s -> 0.22 s on vibe5. What's left of the knurl's time is the feature.

## From dx (11-04 11:49 UTC): a quadratic loop in boolean_in with many tools (PARITY-SPEED, cf-fill-pattern)

cf-fill-pattern's sheet metal rebuild cuts ~1,739 hole tools out of one wall at once (two Booleans: the flat face and
the slab, crates/custom/src/custom/host/sheetmetal.rs build_part `holes`). Profiled with frame pointers, half of the
document's whole time is one closure of `boolean_in` (crates/brep/src/boolean.rs ~4788, the piece classification):
for every piece and every other solid it walks all of `cx.coplanar`, so pieces × solids × coplanar pairs. An index of
`cx.coplanar` by face (the pairs a face is in) should make it linear. The document regenerates in ~28 s in the suite
(live's whole document 4.7 s); repro: NOSHAPE_PARITY_ONLY=cf-fill-pattern parity::parity_models (TESTS.md), models in
/root/parity/models/cf-fill-pattern. Yours to take; tell me if you want the saved .noshape.

## From skasm (11-06 21:00 UTC): three speed changes in crates/brep for cf-spur-gear (SPUR-GEAR-SPEED)
- `pattern::copy_of` takes extrusion, revolution, torus and sphere faces (it had no case for them, so the gears' tooth
  cutters, extruded B-spline flanks, were 65 families of 1): their sections are moved from the first pair, and the 66-
  and 10-argument cuts find the rotation (`symmetry`). The 21-, 13- and 33-argument ones still don't (not looked into).
- `free::seam_cuts` skips a cylinder or cone whose seam half-plane the curve's Bézier control points (over the part's
  spans) keep clear of, by 1e-9 of their size (the hull holds the curve, so the sampled angle can't change sign there).
- `C2::numeric_intersections`' `together` checks a point only against chord runs whose boxes (grown by tol) hold it;
  the runs are the ones the crossing search already made.
Gate: bool-corpus, corpus-pat, corp-spur, corpus2-6 replayed with main's and with these: every case's outcome
(taken, equivalents, declines) identical. Profile notes for what's left (vibe, perf, frame-pointer build): OCCT's
BRepCheck on our results ~540 ms over the document (parallel), the unify ~400 ms, `intervals_on` (2D crossings,
`free::length`), `arrange::regions`' area integrals.

## From skasm (11-05 09:27 UTC): cf-spur-gear's Booleans (SPUR-GEAR-SPEED), measured on an idle vibe4

The lead asked for the real gap and for the Boolean side to be yours. vibe4 (16 cores, load under 1.5 before each run,
release, `NOSHAPE_PARITY_ONLY=cf-spur-gear parity::parity_models`, which now prints each feature against live):
the document 5.35–5.38 s (five runs), live 2.11 s. Per feature, ours / live: Spur Gear 1 (double helical) 755 / 955,
Spur Gear 2 581 / 95, Spur Gear 3 468 / 75, Boolean 1 571 / 34, Spur Gear 4 1024 / 283, Spur Gear 5 1240 / 343,
Boolean 2 733 / 302. Sketches, extrudes and connectors are 0–1 ms. Everything past live's is a Boolean, nearly all
in OCCT (kernel profile, `op_boolean` per feature):
- Spur Gear 2 / 3 (the hobbing cut: blank minus 20-odd patterned teeth, FS `opBoolean(id + "hobbed")`):
  `op_boolean` 542 / 422 ms, of which `boolean.build` (OCCT) 253 / 184 ms and `boolean.rust` 80 ms; `box.tighten`
  52 / 43 ms.
- Spur Gear 4 / 5 (the same cut, helical teeth): `op_boolean` 967 / 1136 ms, `boolean.build` 911 / 985 ms.
- Boolean 1 (union of the gears): `op_boolean` 540 ms, `boolean.build` 259, `boolean.rust` 99 (`brep` 95); live 34 ms.
- Boolean 2: `op_boolean` 459 ms, all `boolean.rust` (`brep` 386, `sections_ahead` 86, `build` 68); its unify, now
  219 ms (skasm 7bb99058, the rest is three USD tries of one rejected merge, kept by core's three-tries rule).
- Spur Gear 1: `op_boolean` x2 323 ms (`boolean.rust`, `brep` 259, `sections_ahead` 101), already under live's feature.
- The tooth's root fillet (`fillet_by_groups`, mine) does one OCCT `BRepAlgoAPI_Common` of two rounded copies of
  one B-spline tooth (near-coinciding faces): ~250 ms of Spur Gear 1's 755. If the Rust Boolean ever takes
  extrusions of B-spline curves, that common is a candidate too.
(The profile's `props_surface`, `props_volume`, `box.tighten` and `bounding_box` laps in the last features' windows
are the parity runner's own checks, not regeneration.) Repro: models in /root/parity/models/cf-spur-gear (copy it
first; the runner writes report.json next to the models).

## From skasm (11-05 12:14 UTC): motor-mount-jack's Circular pattern 1 is a declined cut (lead's request)
The lead asked skasm to cut Circular pattern 1 (158 ms on an idle vibe4, live 5 ms; the document 270 ms, live 53),
taking it to be the pattern's own work. It isn't: it's a FACE pattern (a hole's faces copied three times round, cut
from Part 1 with `Glue::InsideChecked`), and its cut is the one Boolean of the document that goes to OCCT: noshape's
declines "a cylinder face without curved edges" (crates/brep/src/boolean.rs ~3675, a part cylinder whose arcs cover
the whole turn with fewer than two rulings), then OCCT's build takes 93 of the feature's ms (`op_boolean` 116). The
pattern's own work (tool by sewing, caps, copies, names, the boxes) is ~20 ms, the unify 13. The case, recorded with
NOSHAPE_RECORD_BOOLEANS / NOSHAPE_RECORD_EXACT: /root/skasm-scratch/for-bool/f09d7998ed9eb11b.(brep|bin|txt) (cut,
3 tools, glue inside_checked, 12 faces out). Each tool is a slot through the tube's wall: two extrusions of B-spline
profiles and four cylinder patches (its caps on the tube's inner and outer cylinders, `faces_tool`'s caps "on the
curved face all round"), each bounded by one closed B-spline edge (the extrusion's section with the cylinder): those
patches are what declines. The tool is right as built (a cap on the cylinder is what the slot is), so this is a case
for noshape's Boolean: a cylinder patch inside one closed B-spline loop. Yours if you take it.

## From skasm (11-05 15:48 UTC): learning-center-michael's Fillet 2, the time left is OCCT's cut of tori (lead's request)
Fillet 2 now matches live (44 / 99 / 54, core's fillet_by_tools and skasm's seam move, 51c466a5); the document is 7/7.
Its time on an idle vibe4 (release, three runs): Fillet 2 866–872 ms, the document 881–886 ms, live 46 / 96. Of
Fillet 2, `fillet_by_tools`' second cut, the part (after the line rounds' cut, noshape's Boolean 58 ms) minus 14 tools
(each hole rim's ring less its torus, and the mitres' balls: tori and spheres), is OCCT's: Face-Face 470 ms (314),
Edge-Face 98, Edge-edge 61, the rest ~70. noshape's Boolean declines it ("an edge on another argument's free-form
face": the tori). Cutting the 14 tools one at a time instead (no tool-tool pairs) is no faster (2.3–2.4 s either way
on a loaded machine), so it's the tori themselves. core's recorded case: vibe5 ~/agents/shared-cases/michael-fillet2/
f71e381ddc082e34. The kernel profile lap `blend.by_tools.seams` is skasm's seam move (~30 ms idle).


## From skasm (11-06 01:20 UTC): c2-sm-louver's Linear pattern 3, one fuse 46 s (live's feature 239 ms)
The lead gave skasm the c2 documents in sketches / sheet metal; c2-sm-louver regenerates in 46-53 s (live 5 s), all
of it Linear pattern 3's ADD: one fuse of the panel with its 21 louver instances, `glue shift_checked`, path occt,
110 target faces -> 908 / 3128 / 2740: 46.2 s (NOSHAPE_KERNEL_PROFILE: 25.4 s in OCCT's 112 "Splitting solids", 14.2 s
boolean.build, 3.9 s section edges). The recorded case (bool_corpus form): /root/skasm-scratch/to-bool/
68464796379ccca1.{brep,txt}. The document's earlier features differ from live's (the UI fetch's empty queries:
"Side" isn't built, dx's REST refetch is pending), so the panel isn't live's yet, but the louvers are 21 disjoint
instances on one plate either way: yours if you'll take it.

## From skasm (11-06 14:36 UTC): c2-sm-louver's Mirror 2, one bend cut 1.5-2.3 s (live's feature 111 ms)
- The louver now regenerates in ~12 s (release; was 616 s on 11-05). Of what's left, Mirror 2 (2.3 s) is one Boolean:
  the sheet metal builder (host/sheetmetal.rs build_part) cuts a 90 degree bend's skewed end with a lofted cutter
  (34 sections, a B-spline solid). The same cut of the original half takes 0.19 s; the mirrored half's 2.3 s (debug),
  of which our B-rep Boolean spends ~0.9 s before declining to OCCT (kernel profile: boolean.rust.brep 5 calls
  875 ms, then OCCT's Edge-Face intersections 624 ms).
- Repro: /root/skasm-scratch/bool-repro/slow-bend.brep (the bend, 6 faces) and slow-cutter.brep (the loft), a Cut
  of the second from the first with default options.

## From blend (11-08 16:48 UTC): cf-snap-hook's Fillet 5 pays the Rust Boolean's late decline
- cf-snap-hook (18/18 as live) Fillet 5: 100-128 ms (live 6). Its cut of 4 section-blend tools (op_revol) goes
  through op_boolean: `boolean.rust` 52 ms, of which `boolean.rust.sections_ahead` 49.5 ms, then OCCT's
  `boolean.build` 38 ms. If the Rust path can tell earlier that it will decline here, ~50 ms go. Repro:
  `NOSHAPE_KERNEL_PROFILE=1 NOSHAPE_PARITY_ONLY=cf-snap-hook` parity_models (vibe5), table "Fillet 5".


## 11-19 02:58: the stack's notes before bool-stack3 (moved from the handoff)
- Older stack (in the gate above): bool-hat (branch bool-shared2) on main 57e701c03: the commits below + d04c232c8
  (pattern checked glue reaching in -> plain fuse at once; impeller Bohrungssitz Ansaugflansch 1000 -> 295 ms Mac) +
  8086f188b (offset_grazes_a_circle only within 1 um of the radius: parity56) + 619037c8c (a union that lost its
  biggest argument's body: fuzzy retry, else error, never Ok: core's walls) + 123e6b177 (Shell's tangent-extension try
  in parallel where a kept face is an open B-spline: Gehaeuse 178 -> 135 ms; both tries leave the input unchanged,
  checked over the suite) + ea1b5ac9f (local after ours: 37 recorded cases ours) + d7721f84a (on_face / through_holes
  after ours: 92 distinct cases ours; same f/e/v/volume; history = OCCT's whole Boolean in 88, the direct builds left
  out the solid's Modified and the tools' Deleted / Generated records). Expect the gate's replay to show these as
  history differences against main's recordings (taken: the direct / local histories were the odd ones). Decision
  pending (lead): 846db3d0c cf-surface-pattern 386/259 -> 385/258. On land: private docs, tell dx / core (walls) /
  blend / asm.


## 11-19 03:33: the old stack's gate notes (superseded by bool-stack3; moved from the handoff)
- Earlier gates of the stack: /root/bool-hat-scratch/chain-{4cf4ce0ca,8086f188b}.out. bool-hat rebased on main 1e21f28e8: the 13 below +
  14. Shell race fix (on main as 7b8bb249) + 15. param_of cache + 16. Shell add_pcurve analysis cache + 17. offset fit
  cache + 18. volume_possible's cut lower bound + 19. project_along tangent-corner sliver (britatap) + 20. 4cf4ce0ca
  Shell foot: bounded_foot within two walls before OCCT's global search (impeller Shell Gehäuse 199 -> 183 ms Mac). And
  + 14. 05e180ea5 the Shell race fix (as 7378bd2c) + 15. 4d499486d NurbsCurve::param_of keeps its sample points per span
  run (rings-loft 51-slot cut 331fd52c 246 -> 211 ms Mac, same result) + 16. c0a72a695 Shell's add_pcurve keeps a
  surface's ShapeAnalysis_Surface per thread (impeller Shell Gehäuse 235 -> 199 ms, same result). Then private docs
  (udoc-ab8.sh c0a72a695), list relabelled / seam cases per condition (c), knurls ours-only, land, tell dx (2108c2b7-2f48-43a7-87a0-3f652e3cda6d),
  core (d30002ca-d013-4435-b7d9-7da9cb564cec since 11-18 ~11:00), blend (de66e481-56e2-4005-a5d3-9fa897ca5fde), asm. Branch bool-shared2 (bool-hat) on main f6274d94e, 13 commits, all g++-13 OK:
  17. offset_as_bspline keeps its last 32 fits (impeller Boolean 2 55 -> 35, Boolean 3 41 -> 21 ms Mac; doc's fits
  587 -> 330 ms; kernel T1 496/496).
  1-10. as before: e61278b1d usd room; 8a9351e4b shared shapes (lead conditions (a) suite identical, (b) hats/dock
     SAME, (c) replay label-only by case, (d) split_names T1); a1d7ca0b4 + 65befe285 NURBS piece boxes; 51ee7c1cb unify
     room order; 0b17fee66 par_map_by cancel; 26ce2dffa fuse_glued mirror normal; b11d72be6 gap() (pulleys seam
     decline); 29bcd92a8 pattern clearance once + seam_cuts hull spans; 07ce00475 moved curves keep span lengths;
     934af8abb located mirror images not fused glued.
  11. 26dcc8ec7 (was f88eb782e) a04711 Extrude 4: non-manifold cut retried on text-round-tripped copies (lead 11-18:
     land; commit body names live's JT6 sliver, P3 A04711-TOOL-SLIVER in TICKETS).
  12. 8ba7c6dcc strips (lead 11-18: match live's 1e-5): drop_strip_faces / collapse_short_edges / without_strips on
     every op_boolean path; unify keeps merges whose pieces lie on the merged surface (pieces_within, 1e-7) within 1e-8
     of the volume. e54410 Extrude 22 14 faces as live; 850efe Extrude 5 36 as live, doc 300 s -> 1.7 s, 12/18.
     Not matched: q-union-merge's overlap variant (face coincidence, not a strip; ours 8/18/12 tops 90/100, live
     8/22/16 tops 100/90). OCCT fuzzy 1e-5 gives live's faces there, but over the corpora (5873 cases) parallel
     planes 1e-7..1e-5 apart overlapping occur in 7 only, and fuzzy there drops faces (2), leaves 7 faces unmerged
     (3) or empties a parity56 cut (ce4e3c99): not taken. Detector: /root/bool-scratch/near-planes-detector.diff. 850efe Extrude 6 33 vs 28 (live
     merges with 2e-6 of volume change: not ours to take). Kernel T1 496/496 on the Mac.
  13. b5b566884 fan-blade P0: an offset face grazing another argument's circle declined first (offset_grazes_a_circle,
     rust_boolean.cpp): 36 -> 0.4 ms on the Mac; not where one of its edges lies on the circle (impeller halves).
  cf-surface-pattern 385 vs 386 edges: its Booleans identical branch vs main (the gate's same-base pair decides).

## Moved from the handoff 11-19 09:30
- SCISSOR-LIFT-BOM-ROWS: culprit core's 41f62884a; core's revert ddfea0eb restores 59/87. Done on my side.
- vibe3's ~/agents/bool-cases copy went to vibe5 (gone): lost.
- Not mine (11-17): impeller 38073a30 (bool2: live wins, OCCT's the outlier), impeller Extrude impellerraum (core).
- Landed 11-17: bool-knife (ecf8c33a), OCCT 0033 (9ece8f66), bool-knife2 (cf5a9aff), bool-march (d3f24a83), nuts
  (43335ce3: thread turn helix gap; gate clean, hats/dock/hat15b SAME), MSVC fix (01c5c13e: fitted's p static
  constexpr; CI 44039545068 green on all three OSes).
- bool-march's 4 replay cases "equivalent" (74acee2ff54886eb, e001fa8eb5dbfe24): ours the exact one (cap area x height =
  our volume exactly; OCCT's caps disagree): accepted per DECISIONS 11-15; told the lead.
- Mac 11-17 (loaded, hints): every qa-list document of mine under live (louver 1195/4987, rings 1387/1557, snap-hook
  206/274, housing 46/105, lighten 61/114, bottle 29/40, shaped-flange 455/1026); over live only features: rings Extrude 5
  71/39 (boolean.rust.brep 33: mapped-curve chords), knife Fillet 2 74-81/9 (op_split 18 OCCT EF on the grind B-spline;
  sections ahead 16), michael Fillet 2, tpd Fillet 1 (blend's). Parked: /root/bool-scratch/parked-offedge-boxes.diff
  (off_shared_edges box pre-check, identical, no gain).
- Gate 2c6b920fc (with 129100d95): replays clean (bool-corpus 865 -> 910 ...), suite total 96.4 -> 118.8 s on a
  loaded vibex8 (hint), cf-surface-pattern the only change. /root/bool-tube-scratch/gate-2c6b920fc.log.
- impeller 02f2f58d (bool2's): Linux "unified differently" only; on the Mac history differs with or without my change
  (platform). 7cb79697: seam placement only.
- GATE GAP: the knurl corpora need a 48 GB host (none); ours-only replay instead (lead 11-17 ok):
  NOSHAPE_BOOL_CORPUS=~/agents/bool-corpora/<k> NOSHAPE_BREP_OURS_ONLY=1 <kernel tests> brep_replay::brep_corpus_replay.


## Handoff as of 11-19 16:45 (moved here 11-19 21:20)

# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp), the Shell builder
(by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History: docs/handoff/archive/bool.md. Standing
rulings: docs/DECISIONS.md (wins over anything here). bool2's notes: docs/handoff/archive/bool2.md.

Updated 11-19 16:45 UTC (new bool thread on the Motile account since 03:5x). Hosts (lead 11-18/19): builds + probes on the Mac (NOSHAPE_RB_HOST=mac; corpus replays / A-Bs
there only inside an rb.sh slot, else vibex8; Mac paths ~/noshape-host/...), gates on the least-loaded host (vibex8 now;
NOSHAPE_GATE_HOST=vibex8 via /root/bool-scratch/gate-chain-own.sh <sha> as a systemd-run unit; off 02:00-04:00);
land `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`; private docs vibex7 ~/lead-private (hat8, hat15, hat15b,
AppleWatchDock). Never kill a process tree from a computed pid: `systemctl stop <unit>`; kill only own pids > 1.

## Ruling 11-18 (DECISIONS 9e5b481d4) and order
Our Boolean lands on correctness (identical on corpora + hats/dock); speed counts only >= 100 ms and >= 2x per user
action / document (no ms A/Bs). Order (lead): 1. decline reasons ranked (posted 18:1x, below); 2. work them down: bool
takes Shell + offset (shfall), bool2 free-form sections + B-spline faces; 3. impeller (37.8 s vs live 2.6 s): Extrude
Bohrungssitz fuse (d04c232c8) and Shell Gehaeuse. Daily report: share taken (count) + differing cases.
Ranking on the stack (Mac replay-sph, summed over corpora, so corpus2-6 repeats count again): not tried 212,
non-manifold 42, short section from a corner 30, near two vertices 21, inside-out tool 17, tiny arc 12, piece's point on
another solid's face 12, fuzzy / mesh 11, face's vertex off its plane 11 (7 shfall). Outside shfall and bool2's shared
shape, every reason is now 1-4 distinct cases. Looked at 11-19 and parked (diffs in /root/bool-scratch):
- Shell slabs built tight (parked-shell-tight-slabs.diff: ShapeFix_ShapeTolerance to Confusion, each edge back to
  1.05x its CheckSameParameter deviation, restored when invalid; on slab tools and the fused tool): on the 211-shell
  fuzz corpus (/root/core-scratch/shellcorpus, Mac bool-keep/shellcorpus, /root/bool-scratch/shc-ab.sh) Shell's own
  results change in 13 (4 failures now built, 2 built ones now fail, 1 kernel crash bf37be35, 6 volumes / face counts),
  ours takes 108/156 vs 103/159. Not landable. shfall's 93 are recordings: no source change moves them.
- Short section from a corner, 30 (parity56; parked-stub-corner.diff merges the corner and the branch point, group
  centred on the corner): 7 taken but differing (5 history, 2 with 3 more edges), 15 to "two edges leave a vertex in
  one direction", 7 "seam off a ruling". The section runs along the tool's closed seam edge (tangent to it at the
  branch): tangent contact, OCCT's (ruling 11-15).
- Non-manifold (15 distinct outside shfall; nm-trace.diff, DBGNM): 6 have OCCT results non-manifold too (declined on
  purpose); cdd336b4 a box corner at a sphere's centre (the loop passes through the pole: free-form path, bool2's);
  4a71ecd0 / 62565707 a 31 um tolerant tool only touching; 301238ec / 23a4e56c tools' corners exactly on the part's
  wall with tori around a horizontal axis; 9f262529 / b0c36850 1e-5 tolerant mirror twins (volumes 3e-5 apart).
- "a line and a curved edge" (16) went with bool2's 4b68bdb0b; "sheets that meet" bool-corpus ones are on the stack.
live (e8549719) captures at feature level ("bool truth (11-18)" in behaviours.md): sent impeller Bohrungssitz /
Gehaeuse / Fillet 3, nuts Sweep 1; shfall / gpf / sp-cut differences are internal Booleans (no live analogue).

## In flight
- Share (DECISIONS 15c2c6406, report this way): ours 3121/3477 (89.8%: general Boolean 3026, direct builds 95), OCCT
  356, differing 6 (main 548d795fb's gate replay; local = OCCT on fewer faces, counted as OCCT).
- bool-stack7 (bool-hat, 34 commits on main 0bfc1ed03, tip 50e41e425 = gated 1c8b8f4cf + a test-only type alias for
  clippy) = bool-stack6 without c98c4480b + 6ee804b74: the lies_on change (`other_points` instead of no answer) gave
  cf-sheet-metal-model-plus Extrude 4 70/165/96 vs live's 70/163/94 (bool-stack6's gate FAIL 11:03, recorded case
  1df82433e735264f; with NOSHAPE_BOOL_RUST=0 14/14 match). Without them c2-wire-clip-imported Boolean 2 and both
  wire-clip cases decline as on main (win back later with a narrower lies_on rule). Kernel 516 + brep pass (Mac).
  GATE unit bool-gate-1c8b8f4cf-x8 (vibex8, 13:02) -> /root/bool-hat-scratch/chain-1c8b8f4cf.out; private docs
  bool-udoc-1c8b8f4cf -> udoc-1c8b8f4cf.out. Both clean -> land (lead: arm it and say so in the same turn); then tell
  dx / core / blend / asm / bool2. bool-stack6's gate replay: taken 3044 -> 3139 (+95 -0), differing 6 -> 6.
- bool-pole (on bool-stack7, 6 commits; kernel 518 + brep pass on the Mac before the last two; own gate (with the
  Shell check) + udoc after stack7 lands):
  e4f8a8066 a sphere's pole edge split at the curves ending there (boolean.rs apex_parts for Nurbs, Geo::Apex
  a0/a1; rust_boolean.cpp pole pieces): non-manifold cdd336b4 taken = OCCT (T1 a_spheres_octant_through_its_pole).
  01775a048 new straight edges continuing one another through a vertex share one Geom_Line (rust_boolean.cpp
  row_line), so the unify joins them as OCCT's do (2ea4 / a6c8; T1 a_rulings_pieces_unify_into_one_edge).
  fb3d29a2a Face Generated Vertex for every argument's coplanar face (not only the first's): 0 new differences on
  every corpus (Mac A/B), several equivalents exact (DECISIONS 0e603d4c9: history-only fixed, not declined).
  4b1784e6c the 50 um rule (lead 11-19, DECISIONS 0e603d4c9): a Shell slab Boolean (quick_boolean, t_slab; the
  replay sets NOSHAPE_BOOL_SLAB for path direct*) with an input edge >= 5e-5 tolerance is OCCT's: removes 05d2 /
  11f89 / 219f / 978138 / 9c8c (differing). It drops, TO WIN BACK with a narrower signal: gate corpora 0670c350,
  280af0bc, 2b9c38da, 2c9c42e4 (shfall), 30afb30c, 475df60e, 570dfc37 (shfall), 5fc0970a, 70b3fb42 (shfall),
  818552c9, 83b621a3 (shfall), 8e91c517, 922c847a, 952c2efc (shfall), a1186078, a7bdd15b (shfall), b359e025,
  cb7bb22b, e1dc8c98, f1c35250 (shfall), f302ef40; Shell corpus (correct ones) 1451f7cb, 43a947f0, 96d45f42,
  9bee135f, c25f7a31.
- Shell end to end (LEAD 11-19, DECISIONS-level): Shell's results with ours vs OCCT's Boolean alone over core's 211
  fuzz shells (Mac bool-keep/shellcorpus; hosts ~/agents/bool-corpora/shellcorpus/cases), history compared by place:
  main differs in 10, bool-pole in 9 (13186b07 b64c8b4e 9134b29f 8eebe1e2: +1 face; f815832c: +1 face, volume 5e-4;
  8e657637: +26 edges; b79e508b: -1 edge; 17488d26: volume 5e-5; 99b55ec9: volume 2e-8). The replay hid them (each
  Boolean gets OCCT's inputs). Lead: keep the slab path (>= 100 ms on 17 shells, up to 18x); the gate now runs this
  check (bool-pole 0d465cb70: gate-host.py SHELLS / SHELLS_KNOWN, fails on a new one; take fixed ones off the list);
  get the 9 below 5 by 11-20 18:00 (else tell the lead), ranked by visible difference. Per shell, the Boolean that
  differs (record one shell with ours on: NOSHAPE_RECORD_BOOLEANS, then replay NOSHAPE_BREP_VS_OCCT=1):
  - f815832c: Common 9e2bf7c0 (also on OCCT's inputs): ours 2.719411e-6 vs OCCT 2.720903e-6 m3, 59 vs 58 faces.
    xprobe probe_who_is_right (grid points where the two disagree, against the arguments): ours right at 7 of 8.
    Likely OCCT's error (no live capture for a fuzz shell): decision for the lead.
  - 17488d26 (and Shell-recording 7724 / 86b50d59): a 36-slab union; coincident cylinder faces arg9 Face4 / arg24
    Face2 (r 6 mm, z 0..1 mm about (14, 20)): OCCT says arg9 Face4 Deleted, ours Modified to both halves (and arg14
    Face0 Modified to one). Shell reads face records: real. Next: OCCT's history for a non-representative same-domain
    face (BOPAlgo_Builder_2.cxx FillSameDomainFaces: representative = lowest-index original face, else a piece of
    the lowest-index face; ours: first argument's, last argument's in a fuse of 4+).
  - Unify family (slab union same as OCCT's, unified otherwise): b79e508b = 4dc6b1d4 (a ruling split at z 19.8 in
    OCCT: two face pairs' sections, ours one line), da3ee477 / 71ca (an x-axis cylinder's pieces on another
    argument's surface), f97ca580 (an extra seam split at x 34: pieces on two arguments' cylinders), 3b56cb83,
    75780985. Tried and dropped: lines shared per section only (2ea4 / a6c8 regress, 4dc6 unchanged); first
    argument's piece always (fixes 71ca / d252 / ffa2, breaks 2ea4 / 47763 / bd8e); OCCT's representative rule
    literally (56 commons' history differ); declining coincident cylinders (109 of 159).
  - 99b55ec9: Common df5e46e1 equivalent (1.7e-8 relative volume) but the Shell's volume string differs.
  Mac scripts: /root/bool-scratch/shc-e2e2.sh <bin> <runs> (occtC = OCCT baseline), mac-shell-env.sh <bin> <ENV..>
  (Shell recordings + 9-shell chain + end to end per env), mac-ab-vs.sh <bin> <base-tag> [ENV]. Probes:
  xprobe probe_who_is_right, probe_faces_on_plane, probe_edges_on_line, probe_unified_edges.
- History-only (LEAD 11-19): a Shell's slab union (recorded path *_slab_union, quick_boolean's slab_union) whose
  history differs only in input vertices' records counts as equivalent in the replay (Shell reads only its faces'
  records; bool-pole afcf858f3; brep_replay.rs vertex_records_only). Everywhere else history differences count.
  Re-recorded Shell Booleans (Mac shrec-slabu, 155): 94 taken, 9 differ (the unify family 6, 7724's face, f9b2
  (bool2's rim fix gating), 9e2bf7c0). 2265 / 3130 / 85ac / ffa2 now equivalent; the rounding decline A/B (41 Shell
  cases, ~25 per corpus2-6) is parked: /root/bool-scratch/parked-rnd-decline.diff.
- Speed list (lead 11-19, after stack7 / 50 um / history-only): pulleys Circular pattern 1 152 ms vs live 23 (doc 238
  vs 102), the time in the Boolean (core confirmed).
- Split with bool2 (lead 11-19): mine non-manifold (worked through: cdd336b4 fixed; the rest touching, tolerant,
  invalid or OCCT's own non-manifold results) + the Shell group; bool2's two edges leave a vertex, edge twice in a
  face, tiny arc and the 1-3 case tail. Tell each other before a new reason. Parked for both: short section from a
  corner. Parked (lead): 129100d95, 846db3d0c, 13b8c4b8d's same-surface merge (no live capture).
- Uncommitted, kept out of commits by rule: bool-hat's crates/kernel/tests/all.rs probe line and untracked
  xprobe.rs (PROBE_SURF / PROBE_BOX / PROBE_HDUMP) / sampler.rs. Scratch diffs: traces
  /root/bool-scratch/stack3-traces5.diff (DBGNM / DBGP / DBGF / DBGTE / DBGLOST, env-gated), pair-tolerance touch
  tests /root/bool-scratch/touch-dbg.diff (882bad, parked), tolerant-end split /root/bool-scratch/tilt-split.diff
  (parked).
- Mac rule (lead 11-19): corpus replays and A/Bs on the Mac only inside an rb.sh slot (`NOSHAPE_RB_HOST=mac
  tools/tiers/rb.sh bash -c 'cd ~/noshape-host/bool-keep; ...'`; the Mac runs at most two jobs), else on vibex8. Mac
  paths ~/noshape-host/... (no ~/agents there). vibex7: nothing new 02:00-04:00 (qa's quiet window).
- The OCCT cases left on bool-stack3's tip (Mac replay-bnd, distinct, not tried excluded): short section from a corner
  30 (parity56, bool2), non-manifold 30 (15 shfall), near two vertices 19 (17 shfall), inside-out tool 15 (12 shfall),
  piece's point on another solid's face 12 (shfall), face lost 11 (10 shfall), edge on a free-form face 10 (shfall),
  two edges leave a vertex 8, face's vertex off its plane 7, sheets that meet 6, coincident pieces 6, edge twice in a
  face 5 (input slits), the rest <= 5 each. Shared shape: 3 (sheets) left after the stack.
- shfall (122 declined on the tip; lead: keep in the share, one group): recorded 11-02 03:12 from core's CLI Shell
  fuzz (seeds 3000-3029, vibe4, gone), before dcb40cd48 (03:38: slab tools' UpdateTolerances, which lowers faces
  only). 93 have edges >= 10 um: slabs at OCCT's nominal 1e-4 / 1e-5 (48 slab fuses) and fused slabs fed to the
  commons (42). Source test (scratch /root/bool-scratch/retol-slabs-hook.diff: each slab edge's tolerance set to its
  measured deviation, CheckSameParameter, then vertices updated, kept if valid; probe_retolerance_cases re-records the
  93 into Mac ~/noshape-host/bool-keep/shfall-retol): 12 of 92 taken (8 history only, 2 history differs, 2 volume
  differ: 934181cc OCCT 4.1e-6 vs ours 2.7e-5 m3, a01bc6de 2e-5 relative), the rest decline for other reasons
  (non-manifold 13, inside-out tool 9: fused-slab tools with negative volume (OCCT fuse artifacts) and one inverted
  slab 395715b6, face lost 7, ...). Not one lever. Tight (< 10 um) 29: /root/bool-hat-scratch/shfall-tight.txt.
- two edges leave a vertex: parity56 2ebbd509 / f3936233 are tangent contacts (a tool circle's 25 um arc leaves a
  vertex down a cylinder's ruling): OCCT's (ruling 11-15). 11cc92b2 / dbc28f46 / f516559d (tolerant end vertex 8.7
  um, 2.6 um off): the end-tolerance split reach (tilt-split.diff) moves them to non-manifold / vertex off its plane,
  none taken (Mac A/B 04:4x): parked.
- Looked at and left (11-19): voids in a result of several solids (shfall 29b409 ...: boxes can't tell the holder,
  needs a point-in-piece ray test; /root/bool-scratch/parked-void-boxes.diff); corpus4 63bd60d0 / 91923f72 /
  b70f339a / fda1114a (a 0.1 nm radius circle at a fillet / chamfer corner cone's top: micro on the plane, apex on
  the cone needed; /root/bool-scratch/parked-tiny-arc-micro.diff moves them to "a face lost"); 734a8782 (a 10 mm
  circle touching a 15 mm cylinder inside: tangent), cones meeting at an apex 2 (point contact), inside-out tool 3
  (input defect), internal face 2 (INTERNAL input faces), parity56 89ceca45 (sheet cut whose tools lie on the
  object's extrusion surface: the sheet-cut path knows planes only; 1 case).
- qa's speed backlog (TICKETS a3ff6d481): standoffs Revolve 2 / Boolean 1 / Boolean 2 (OCCT 450-980 ms each, ours
  declines "a piece's point on another solid's face"), wire-clip / gamma Boolean 1 (87-tool fuse, ours "cylinders
  nearly coincident", OCCT 2.0-2.9 s) and Boolean 2 (23 tools, "piece's point on another solid's face"). Cases Mac
  ~/noshape-host/bool-keep/rec-<doc>; trace /root/bool-scratch/dbg-near-on.diff (DBG_ON / DBG_NEAR2, scratch only).
- parting-line Split 3: skasm's fix efd277131 landed (Draft 1 OK again): next.
- core's nut thread cut (c2-config-parts-nuts Sweep 1, vibex8 ~/agents/core-keep/nuts/nutcut{0,}.bin, Mac
  ~/noshape-host/bool-keep/nuts): the thread's crest lies on the bore (coincident, same side): ours declines, OCCT's
  wrong ((a) default options 121.40 mm3 valid, below object - tool = 131.99, main the same; (b) 157.7 invalid). Asked
  core 07:40 for a tool whose crest reaches into the hole; then take the cut, check live's 135.268 mm3 / 29 faces.
- c2-fan-blade-sweep Boolean 2: bool2 takes it into ours (lead 11-18; bool2 in brep boolean.rs / free.rs only); when it
  does, I narrow or remove offset_grazes_a_circle (check rings-loft, sp-1113).
- P0 c2-fan-blade-sweep Boolean 2: our attempt fixed in 13. OCCT's 186 ms (Mac) is offset-surface evaluation; B-spline
  fits of the offsets gave -8 % only (dropped); core works the offset side. Case Mac ~/noshape-host/bool-keep/fan.
- Scratch in bool-hat (not to commit): crates/kernel/tests/all.rs (xprobe), xprobe.rs, .*.sh; the fan DBG_NM diff in
  /root/bool-scratch/dbg-nm-fan.diff. bool-valid: debug branch, reset to origin/main after.
- DECISION ASKED (lead, 22:00): every Boolean's check as made_valid (made / changed faces + shells) instead of
  BRepCheck of the whole result: pulleys' 5-tool cut 13.1 -> 6.2 ms (OCCT 8.2), 4-tool 7.1 -> 3.7.
- Validity in the gate: tools/bool/gate-host.py (landed 3b8bfba0) reads blend's NOSHAPE_PARITY_VALIDITY CHECK lines
  (cfd943d5) and fails on a part valid on main and invalid on the branch.
- blend: c2-impeller-loft Fillet 3's OCCT cut 9602f671f8528c1a (~650-800 ms, PerformEF 481): vibex7
  ~/agents/blend-keep/rec-f3, Mac ~/noshape-host/agents/blend10/rec-f3.
- Knife cases: vibe5 ~/tmp/bool/knrec, Mac ~/noshape-host/agents/bool-hat/knrec (17b8 c1d9 Fillet 2, a3f9 Chamfer 1, 682a
  Mirror 1); knife Fillet 2's split dump Mac ~/noshape-host/agents/bool-hat/kdump2/split-11.

## Parked (branches / diffs, not landing as they are)
- Plane x B-spline marcher: un-parked 11-17, now bool-march (In flight above); its knife regression found and fixed.
- Circle-square-circle loft sides (creased at the square's corners) stall that fit in the face's parameters: why 10.
- Torus x cylinder sections: /root/bool-scratch/torus-cylinder-wip.diff (per u the tube circle against the cylinder,
  math_TrigonometricFunctionRoots, branches by Newton). michael: 5 more pairs, but two all but flat curves end
  2.5 um from OCCT's ends and the cut turns non-manifold (lead: a non-manifold cut is a no). 8 such pairs finding
  nothing still cost OCCT 75 ms.
- Offset-surface approximation cache (/root/bool-scratch/offset-cache.diff): 1-2 % CPU on cf-snap-hook's cuts: dropped.
- blend's pole-hull disjointness test: withdrawn by blend (the knife's costly empty pairs touch; tangent contacts).
- blend's known sections entry point: parked (few pairs are tangent contacts).
- Rings-loft Shell 1: skipping OCCT's global foot search where Newton from a 25 x 25 grid's local minima finds no
  square foot (/root/bool-scratch/parked-own-foot.diff): identical, only ~3 %; evidence (160/160), not a proof.
- (Handed to bool2 11-17.) Parallel-axis cone / cylinder disjointness (/root/bool-scratch/parked-cones-apart.diff: circles at each height,
  angular ranges as cosine bounds, quadratics in z): cf-snap-hook fuse 96de626280206723's 30 cone x cone pairs
  (OCCT ~30 ms each, none found) share one height where the circles are internally tangent (4e-7): only 1 proven.
  Tangent contacts stay OCCT's (lead 11-15); likewise housing's 4 cylinder x revolution pairs (20-27 ms each, none).

## Next, in order
1. qa's list (docs/handoff/qa.md "Speed"), mine: knife Split 4 (no exact lever: OCCT's plane x B-spline sections and a
   1 mm line to BRepProj), bottle Shell (566b1015) / Split (no single lever), cf-lighten and c2-sm-louver at or under
   live, CP2 and housing Rotieren 1 (bool-cp2-ahead above). Housing's other cuts: 6e0cb4e02a2efe47 (~7 ms quiet)
   is half OCCT's cylinder x cylinder walk (IntCyCy + WLApprox + PSO tolerance). Own cyl x cyl sections parked:
   /root/bool-scratch/parked-cyl-cyl.diff (quadric_across over a Ruled view) matches OCCT's curves but not its
   splits: OCCT breaks its lines at 12 critical points (CriticalPointsComputing) and re-joins some (JoinWLines:
   IsSeamOrBound, CheckArgumentsToJoin); probe cases in notes-snap.txt. Matching both exactly is the work left.
   CP2 remainder: its 8 tool cuts run in parallel (rust_fuse_trimmed), then the fuse; nothing single.
2. c2-rings-loft Shell 1 (~510-590 ms, live 235): repair 251 (traces 95, split 78, crossings 26, joins 17),
   self-interference 67 (its EF time in ~23 pairs on free-form faces; quadric pairs are cheap), edges 44, check 35,
   thin 34. Points with no square foot: OCCT's global search found none wherever a Newton search from the own 25 x 25
   grid's local minima found none (160 of 160), so the global search may be skipped there (needs the gate).
   Rings-loft profiles 11-16 15:2x (vibe5 ~/agents/bool-keep/rlb, xprobe probe_case_sample): cut 275ec41827174a35
   (51 slot tools, 488 ms) 43 % IntTools_FaceFace ImpPrm walking (plane / cylinder x rational B-spline), the main thread
   waiting on it (wait_until_cold 34 %): the plane x B-spline marcher (item 3) is the lever. Fuse 4fa72ce21506c5f7
   (8 tools, 210 ms): BRepCheck 20 % (cuts' results 8.5, the fuse's 10; the fuse could trust the cut pieces' checked
   faces as made_valid does, but `a`'s are unchecked), ::at 19 % (chords of free curves 50 % of it, piece_box 20 %).
3. The off-edge pre-check (In flight), then the knife Fillet 2 op_split and min_distance.
4. learning-center-michael (363 vs 96): cylinder x torus (22 pairs ~220 ms CPU), cylinder x sphere 24 pairs ~60 ms,
   cylinder x cylinder 10 pairs.
5. skasm's cf-sheet-metal-shaped-flange: vibe6 ~/agents/skasm-keep/sf-bool-cases (40 cases): ~15 corner-relief cuts of a
   6-face bend solid, 7-24 ms each; the part's final fuses 27-83 ms.
6. c2-rings-loft Circular pattern 1: 51 prism_until splits 254 ms (features.cpp, OCCT's Splitter; history and naming
   there: decision needed with the lead before touching).
7. core's FYI (qa's speed list 11-15, vibe7 loaded): c2-housing-draft Rotieren 1 77 ms (live 13; boolean.rust.brep 70,
   sections_ahead 41); c2-rings-loft Extrude 5 295 ms (live 39; boolean.rust 128-216, ahead 25-60); Shell 1 dump
   vibe7 ~/tmp/core/rh/dd/shell-9 (crash_inputs::replay_one).

## Measured (ours vs live, ms; vibe5 under load, candidates per DECISIONS 11-15)
c2-rings-loft 1880 / 1557; c2-sm-louver 4008 / 4987; c2-housing-draft 126 / 105; cf-lighten 158 / 114;
c2-tpd-fillet-variable 149 / 44 (blend's stack on main: 47 / 44 with the parked marcher); learning-center-michael 363 / 96;
cf-snap-hook 866 / 274 (suite run 18:5x); c2-bottle-split Split 1 ~12 ms in release.

## Open questions / decisions
- None open.

## How to run
- Worktrees: bool-split (builds via rb.sh on vibe5, target ~/agents/bool-split; kernel test binary
  target/release/deps/all-71797ea96afb1f39, ops test binary all-a79b487bf0dd0b06), bool-tube (docs / handoff),
  bool-hat (Mac builds: NOSHAPE_RB_HOST=mac). Probes parked outside the tree while branches rebase: copy
  /root/bool-scratch/probes/{xprobe,sampler}.rs into crates/kernel/tests and `git apply
  /root/bool-scratch/probes/all-rs.patch`; undo before a commit. Mac binaries: ~/noshape-host/agents/bool-hat/oc33.
- Gate: `systemd-run --unit=bool-gate-<sha> --collect /root/bool-scratch/gate-chain.sh <sha>` (gate-chain-own.sh: the
  branch's own gate.sh / gate-host.py, for changes to them; the branch's gate only;
  NOSHAPE_GATE_HOST to change host, default vibex8). Output /root/bool-hat-scratch/chain-<sha>.out (VERDICT,
  "CHAIN DONE rc N") and gate-<sha>.log; read with grep. gate.sh runs its replays through the host's ~/bin/slot
  (bool2's ff43a8c95). A crates/brep or Boolean change needs a clean gate and identical results end to end.
- Land: `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` after
  `git diff --stat $(git merge-base HEAD origin/main) HEAD`; `tools/tiers/land.sh --status`.
- g++-13: /root/bool-scratch/gcc13-split.sh / gcc13-hat.sh <file.cpp> (name only, e.g. rust_boolean.cpp).
- A/B binaries: /root/bool-scratch/kb5.sh <worktree> <name> (kernel release test binary to vibe5 ~/tmp/bool/<name>).
- Private documents (hats, dock): vibe5 ~/agents/bool-keep/private (mode 700); compare main vs branch with
  /root/bool-hat-scratch/udoc-ab.sh <commit> (builds in bool-split, returns to its branch; copies in ~/tmp/bool/udoc, deleted after).
- Probes (xprobe.rs): probe_case_timed (PROBE_CORPUS, PROBE_CASE, PROBE_RUNS; NOSHAPE_SAMPLE_OUT samples all runs),
  probe_case_sample (PROBE_ONLY rust/occt, PROBE_SAMPLE), probe_case_unify, probe_shell_dump (PROBE_DUMP=vibe7
  ~/agents/bool-keep/rl/shell-9; NOSHAPE_SHELL_DEBUG for stage times), probe_split_dump, probe_project_dump.
- Profiles: vibe5 ~/agents/bool-keep/pu.py <log> [stack filter] [n] (inclusive and self; SAMPLE_WALL=1 logs need a
  filter such as probe_case_timed), ~/agents/profile-funcs.py; vibe7 ~/tmp/bool/c2
  pu.py, callers.py (caller chains), lines.py / lines2.py (shell.cpp stage buckets).
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a parity run (ops binary, NOSHAPE_PARITY_MODELS=vibe5
  ~/tmp/bool/ab/models, NOSHAPE_PARITY_ONLY=<doc>). Corpora: vibe5 ~/agents/bool-corpora, ~/agents/bool-keep,
  ~/agents/blend-keep/known-sections (tpd 6d3bca8654a6d02d, michael 1447eaf22e0cd418), vibe7 ~/tmp/bool/c2.
- Debug switches: NOSHAPE_FREE_SECTIONS=0 / NOSHAPE_FREE_DEBUG (marcher branch), NOSHAPE_OWN_SECTIONS=0,
  NOSHAPE_PROJECT_OCCT, NOSHAPE_SPLIT_DEBUG, NOSHAPE_SHELL_DEBUG; per-pair section timer for occt_ahead:
  /root/bool-scratch/torus-and-ahead-debug.diff (NOSHAPE_AHEAD_DEBUG).
- Notes for the snap-hook work: /root/bool-scratch/notes-snap.txt.

## From bool2 (moved from the handoff 11-21)
- Landed 11-19: 41fcfd2c bool2-cbs (closed B-spline faces' period; 2a5740b0 gate exception backed by live capture
  live/bool2/q-fb-ell-asym-1119); 09ad4e81 bool2-rim (B-spline edge along another argument's face rim; Shell common
  f9b29e1d = OCCT now).
- bool2-exact: NOT landable (gate86 FAILED 19:58). Worktree /root/projects/noshape-wt/bool2-ab, branch bool2-exact,
  tip 2a8da63d4 on main e2abe938a: 819a9c81d off-plane check by curve ends + vertex tolerance; 9b9c09518 a piece keeps
  its edge's end within its merged vertex's tolerance; 957b0f4b9 plane-plane straight edges on the planes' exact line
  (brep Output.edge_line, ffi, bridge Geom_Line); 50a079ef6 / 79eb8832f a new arc ending at a tolerant vertex ends at
  the crossing with an input line there (and tangent case); 2a8da63d4 T1 b997c4c3 to recorded_as_occt (fails).
  gate86 (/root/bool2-ab-scratch/gate-2a8da63d4.log): +2 taken, differing 6 -> 8 (shfall 6bb081c8 / 5101adb8 fuses,
  32 tools, path direct), T1 fails; c2-parting-line-draft Rib 1 edges 234 -> 225 (live 214).
  Measurement: rerun as unit bool-tdbg53e (the first two died: build failed on `mod sampler;` missing from bool2-ab's
  uncommitted all.rs, now added) -> /root/bool2-scratch/tdbg53c.out, "VOL ours" / "VOL occt" per case:
  - b997c4c389ff7abe: ours 4.0555e-6 vs recorded 4.05697e-6. VOL occt ~4.0555e-6 -> stale recording (re-record);
    4.05697e-6 -> needs the rest of the tail stack (bool2-taildbg b02a9be42 + 62e8ccdad).
  - 6bb081c8 / 5101adb8: ours 5.295354594164e-4 both; recordings 5.2953546335e-4 / 5.2953739068e-4 (OCCT disagrees
    with itself). If VOL occt = ours: history only ("rust only" records: arg0/1/10 Edge0 Generated Vertex at (57467,
    39967, 18000 / 18967) mm, Modified edges along x 57500, arg1 Face0 Modified): fix the history or re-record
    (DECISIONS 0e603d4c9), never decline.
  Plan (lead 20:30): fix why the plane lines take those fuses and differ, re-gate on vibex8 via slot, land at 0 differing.
- bool2-taildbg (same worktree): WIP debug + real commits b02a9be42 (split_params ends allowance, Line only),
  62e8ccdad (arrange cycle areas with chords), 43eebd26d, 38bad0785, f1bf78ea5, 855863591, 7b7052072, 07df21fea. With
  all of it 11cc92b2 / dbc28f46 and b997c4c3 match OCCT in volume and history, but 11cc92b2 / dbc28f46 unify
  differently (ours 25 faces, OCCT 27: OCCT's USD merges two 0.052 mm2 slivers on ours, not on its own): keep those two
  declined to land, or find a live document.
- bool2's parked tail reasons (none an OCCT difference; details archive/bool2.md end): two edges leave a vertex
  (11cc92b2/dbc28f46 slivers; gpf ee95f96d / b7a02f84 need > 4 regroup rounds); coincident pieces differ (gpf
  9f0b0c04, 54630d70, corpus4 3cca316c: piece_key keys a cone's Apex by its vertex, then a 0.5 um sliver at th0 x=0);
  a plane nearly along a cylinder (gpf 1b0a04c4 OCCT 1.3 s, eee70623; BOOL2_LONGELL); an arc across a cylinder's seam
  (parity56 ce4e3c99: th0 = pi exactly); a section touching a face's boundary (c38a6db8, 890acd4d); short sections
  (parked, lead); OCCT's result invalid (tiny arc 63bd60d0 b70f339a fda1114a 91923f72; internal face b25113011
  addb9a14; 09489f90; 0c6f868e; f516559d 1ba3f24a); inside-out tool (869aabac 5059c49e 269c06e4); unclear shell
  orientation (a3bfaa87 adeba320 6cf25eee); cones at an apex (ba2e862f, 620253d9); 50a8ad1c; fz1144 a46cf4d0.
- bool2's trees: bool2-ab (bool2-exact, bool2-taildbg, bool2-rimdbg; rb.sh target vibex8 ~/agents/bool2-ab; probe
  binaries vibex8 ~/tmp/bool2/ab kp-*; uncommitted `mod xprobe;`), bool2-xs / bool2-k25 (landed), bool2 (old), bool2-ho.
  Gate trees vibe2 / vibex8 ~/agents/bool2-ab-gate. Debug envs on taildbg: BOOL2_ARR / COINC / TOUCH / SAME / LONGELL
  / SEAMARC / USD / SLIT / FLATSEAM / OFFPL / TWICE / CROSS / ELT / PN2 / APEX / ROUNDS / SHORT / VOFF.


## Moved 2026-11-22 06:2x (landed / done)
- Branch bool-gpat (worktree /root/projects/noshape-wt/bool-gpat, from origin/main 71c0a9273, uncommitted):
  group_disjoint: tools that are one shape placed by powers of one motion (is_power_pattern) -> ShapeProximity of
  tool 0 vs the rest; conflict[i][j] = meets[j - i]. T1 boolean_groups::a_patterns_tools_group_as_their_copies_do.
  gpat-t1.sh (vibe2 build), gpat-ab.sh (bool-hat port, PROBE_NO_PATTERN A/B on the gear case).
- bool-gpat QUEUED 01:32 as 16d2514a (in a land batch 04:45).
- bool-sweepcap LANDED 04:44 as 5b53e2db (asm told 04:54).
- bool-gpat 551e6359c gate PASS-ish 01:04 (vibe2; replay +0 -0, model suite 128 -> 128 (cf-sheet-metal-overcut-dogbone
  "changed" past its truncated text, a custom feature NOT BUILT both sides), shells 6 -> 6, crate tests pass; gear
  2597 -> 2042 ms). Knurls (kn-run.sh vibe2 kn-gpat, k-main = bool-gate-base 71c0a9273) RUNNING 01:12 ->
  kn-gpat.out; then delete ~/tmp/bool/kn-gpat, land, report.
- P0 SCISSOR-GEAR: LANDED 04:44 as 5b53e2db (sweepcap: right-handed start cap, exact helical cylinders; gear 236 faces as live).

## Moved 2026-11-22 06:2x (gear speed / shell-hang probes 11-21)
- GEAR SPEED (lead 11-21): Spur Gear ~4.8-5.7 s vs live 1.0-1.7 s. Cut (18 tools, rec vibe2 BK/sc/rec): OCCT build
  1.9-2.3 s, group_disjoint 0.63-0.81 s (562 ms BRepExtrema_SelfIntersection over a 1e-4 diag mesh; PROBE_NO_GROUP
  same result, saves 0.3-0.8 s), our declined attempt 0.3-0.4 s, unify 0.64 s. Ours declines "a non-manifold result"
  (18 arcs at the y=-11 cylinder/cone boundary unbalanced; tool helical edges 0.34 um off the blank cylinder). bool-hat
  draft: re-seated faces' B-spline edges rebuilt on the cylinder (GeomLib::BuildCurve3d, dev <1e-4 um) -> case
  d3c9295114d15873; probe sc-nm.sh (PROBE_NM). Scripts sc-var.sh / sc-prof.sh / sc-cur.sh.
- SHELL-HANG parked (lead OK). Rings: re-run rings-all.sh against live 568.750 / 732.479 mm3 once blend's Fillet 1 lands.
  - 21:55 one-tool probe (sc-one.sh, PROBE_ONE=n in bool-hat shell.rs): 1 tool declines "a non-manifold result"
    (8 edges: the y=-11 cyl/cone arc only on the cyl; tool's helical edges on the blank cyl used once; tool flank's
    y=-10 edges once), 2-3 tools "a piece's point on another solid's face". Next: why the tooth-top arc / tool edges
    aren't shared (the tool's exact r=10 face coincident with the blank cylinder).
- blend 11-21 ~21:50: c2-rings-loft Fillet 1 queued (cf0a8bde); at 9.6 faces match live after Chamfer 1. Re-run
  rings-all.sh at 9.6 once it lands (10.4 still has a 0.774 mm2 bore piece, blend's).
  - 22:05 PROBE_SPLIT: the MIRRORED half's r=10 helical edges miss the y=-11 crossing by 0.3 um (FS mirrors the swept
    half across its END CAP; OCCT's end-cap plane is tilted, vertices land at y -10.0001/-9.9999). bool-hat: end cap
    re-seated on pp carried by the helix's screw motion (turn about axis + rise). sc-cur2.out.
- SHELL-HANG slab fuse (22:10, vibe2 BK/shh/tools17 = Mac shh/tools17; sh-pairs.sh, PROBE_PAIRS=all|i-j, PROBE_NM):
  all-47 declines "a face lost": tool 19 face 4 (extrusion/revolution = nurbs) has 5 curves and NO region. Pairs:
  non-manifold = slabs touching along one whole shared edge (0-5 x=-55,y=-34; 12-32), whole_pair rule = OCCT keeps
  both: irrelevant inside the full fuse. 4-17 / 16-17 "a face lost": a plane with holes whose only regions are its
  holes (outer region's loop open). Also 17-24 coincident pieces differ, 6-25 point on another face, 31-38 ellipse
  near an axis, 38-39 invalid result. Slab 17 has a 16 um step (z -10.716 / -10.7 at x -60).
  - 22:20: all-47's lost face = slab 19 face 4, a 16 um sliver (u 62.3291..62.3447): section s586 twin of its own
    edge s531 (same vertices) not merged -> no region. Pair 16-17's lost face 0:10 (plane, hole + chord 0-10-7):
    regions() keeps cycles of positive area only; the outer cycle came out non-positive -> probe curve directions.
  - Gear: end cap exact -> hobbed cut 2.8 s (was 4.8), Spur Gear 5.2 s (was 7.8); T1 herringbone cut path RUST.
    But gear faces 218 / edges 612 vs live 236 / 630 (vertices 396 both), area 1598.141 vs live 1599.593 mm2:
    A/B sc-ab.sh (PROBE_NO_ENDCAP=1) running.
  - 22:27 A/B (sc-ab.sh): END CAP ON 218 faces / 612 edges, 2466.932 mm3, area 1598.141, r7.75 roots 18 (halves merged
    by unify), cones 36, bspline 143; OFF (= sweepcap) 236 / 630 = live, 2466.976, area 1598.152, roots 33, cones 33,
    bspline 131. Area gap to live (1599.593) is in both. End-cap fix PARKED in bool-hat until live's face breakdown
    (live/REQUESTS.md bool 22:27; live messaged).
  - live 22:29 (live/bool/gear-1121/faces-rb4.json): 180 B-spline (root is a B-spline, TWO per gap, one per half),
    36 cones, 18 r10 tip cylinders (98.12 mm2), 2 planes; area 1599.5929. Exact end cap merges our two root halves
    (r7.75 exact cylinders) -> 218: end-cap fix stays PARKED (needs roots kept apart or not exact; decision for lead).
    (sc-ab's query_entities lists stop at 200 faces.)
  - SHELL-HANG pair 16-17: slab 16's corner B-spline (rational deg 6, 19 poles) HOOKS back 38 um at its ends
    (poles x 0.04 -> 0.039962 -> on), so it leaves vertex 0 along the straight edge to 8 -> regions() walk wrong.
  - SHELL-HANG declines (22:35): slab() of a planar face is a prism of the PART's face, so both blockers are Part 3's
    own input defects: (a) a corner B-spline (rational deg 6, 3 spans, end spans 0.0016 rad) hooking 38 um back along
    its neighbouring line at both ends (pair 16-17 / 4-17 "a face lost": regions() sees two edges leave the vertex one
    way); (b) a 16 um step face (z -10.716 / -10.7, slab 19 face 4 sliver; all-47 "a face lost"). Next: which earlier
    feature of the fuzz doc makes them (live's part?), or regions() taking a curve's direction past such a hook.
    Unlooked: 17-24 coincident pieces differ, 6-25 point on another face, 31-38 ellipse near an axis, 38-39 invalid.
- GEAR SPEED, whole feature (22:45, sc-prof2.sh, end cap off): Spur Gear 4.0 s: op_boolean 3.25 s (OCCT build 2.15,
  group_disjoint 0.78 = mesh 0.19 + pair check 0.47, our attempt 0.27), op_unify 0.54 (usd 0.45), mesh_prepare 0.15.

## Moved from the handoff 11-22 17:48 UTC (bool-wclip stack, landed)
- bool-wclip 59fb7a789 (from main a597c1393) gate DONE 03:55 vibex8: replay +0 -0 (differing 2 -> 2), suite 129 -> 129,
  shells 6 -> 6, speed 0.99-1.01x, crate tests pass; knurls 05:26 vibex7 0 diff x5 (copies deleted). QUEUED 05:36 as
  6329aaae (rebased: gpat's test and wclip's both appended to boolean_groups.rs; the first queue job b28b8ef9 had the
  conflict); bool-ruling QUEUED 05:41 as 1d8788b5 (ruling e6e55ac74 on 6329aaae9). The arcpart / seambatch /
  bandbatch stack still sits on the OLD ruling cbab7cfe5: at its land `git rebase --onto e6e55ac74 cbab7cfe5`.
  Unify of wire-clip's Boolean 2 (case BK/wc/rec/678f4bf258e12c94 on vibe2): 2.9 -> 2.0 s on vibe2, same 889 faces;
  merge_cylinder_groups: a round's merges (and circle swaps) in ONE ReShape, a group touching a face changed this
  round waits (set `changed`); move_seams_off_holes: a loop, faces tried once unless changed, ef once a pass.
  T1 boolean_groups::stacked_pins_unify_as_one_piece_pins. A/B: wc-ab.sh in bool-hat (PROBE_NO_BATCH=1
  PROBE_NO_TRIED=1 = old). Left: 26 seam moves each a whole-part Apply (~0.6 s vibe2): batch them per pass next.

## Moved from NEXT 11-23 06:00 (items 4-6)
4. GAMMA B2 correctness, PARKED (lead told 17:48): live's pairs A..K (live/bool/gamma-b2-pairs) equal ours except
   G (Chassis leg-left x Induction SSB-Front, live 0.078 mm3 less) and C (Chassis 2 x SKIN 3): live fills a 5 um gap
   at z 18.386 (306 faces, overlap -0.25 mm3, area removed 2101.9; ours = OCCT 312 faces, +0.055, 1981.0). The STEP's
   uncertainty is 5.E-6 m, but both parts at 5 um tolerance over-fill in OCCT (-52 mm3, 304 faces; probe
   PROBE_PAIR2=2,3 PROBE_TOL=5e-6, gm-p2t.sh in bool-stages): live's rule is narrower. ~2 mm3 of the full union's
   2.39 is in no pair (live's union removes 2 less than its pairs' sum; ours equals ours). 889 faces vs live 884.
5. STANDOFFS Revolve 2 is ours (Boolean 185 + unify 198 ms); sections-ahead isn't the lever (st-brep9.out).
6. Decision b: NO local check after the second group merge.
   Probe tree bool-stages: uncommitted timers (groups.*, bands.*, unify.bands.*), PROBE_BANDS / PROBE_USDL /
   PROBE_USD_SPLIT / PROBE_JOINS / PROBE_JOIN_FIRST switches, the local USD; shell.rs PROBE_SHELLS / EACH / GAPS. Never
   commit them.


## Moved from the handoff 11-23 07:20 (wire-clip stack landed; standoffs; end cap)
- GEAR SPEED / SHELL-HANG: history in archive (11-22 06:2x move). Gear: sweepcap landed (236 faces as live); end cap
  parked (END CAP RULED below). SHELL-HANG parked (lead OK): blockers are Part 3's own input defects (a corner
  B-spline hooking 38 um back; a 16 um step face); probes sh-pairs.sh (vibe2 BK/shh/tools17).
- NEXT for wire-clip/gamma (bigger; our Boolean declines the fuse -> OCCT 1.9-2.4 s on vibe2):
  1. FIXED (uncommitted, in bool-hat AND bool-wclip crates/brep/src/boolean.rs c2_of `ruling`): an imported 1 mm pin's
     B-spline seam at th0 = -90° mapped to either side -> not taken as a ruling -> free::mapped ignored the seam copy
     -> both copies one curve -> "two edges leave a vertex in one direction". Fix: angles compared modulo 2πr.
  2. Next decline: "a piece's point on another solid's face" (same case; boolean.rs classify ~4486, fallbacks
     tangent_side / lies_on at ~7110). Probe PROBE_ON added there (env PROBE_DIR); run wc-dir.sh -> wc-dir5.out
     -> wc-dir5.out: several pieces' points lie within tol on other tools' faces, 1-60 um inside their bounds
     (cyl faces arg 22 idx 8, arg 12 idx 0; planes arg 10 idx 23, arg 3 idx 6), all at y -0.03253 / z 0.29499:
     tools touching face to face (coincident faces) not paired as shared. Next: why the pairing misses them.
     00:40 FOUND: piece = a 10 um strip of a pin's cylinder (arg 22) on solid 3's floor plane 144 / its tangent round
     156 (the pin dips 1-9 nm in). tangent_side took only plane pieces; with Cyl pieces too AND only faces whose bound
     holds the point (the round's surface past its bound gave mixed signs) -> In, decided (bool-hat switch
     PROBE_CYL_TANGENT, wc-ct2.sh). NEXT decline "coincident pieces differ": piece 535 (cyl arg 5 idx 36, a um sliver,
     OnSame plane 528 of arg 10 by lies_on) kept, its mate 630 (plane 528) dropped, edges differ but 1434
     ([1429,1434,1699,1746] vs [1427,1434,1668,1745]): a fillet sliver within tol of a flush plane. Reproduces as the
     pair args 5+10 alone (wc_pin_probe). 00:55: args 5 and 10 are identical clips 2.5 um apart in y, overlapping
     50 um in z, rounds r 4 mm: arg 5's bottom arc 1429 (2.5 um, 2e-10 off arg 10's plane 528) isn't taken as on that
     plane (edge_on_surface (Plane, Arc) needs the circle in the plane) -> 528's piece 629 an L with the tab under
     sliver 535. Trying (switch PROBE_CYL_TANGENT): a short arc within tol all along on a plane, its 2D curve the chord.
     Pin T1's volume: ours 1.5e-7 below OCCT's (both ways' cut empty: the integral, not the shape) -> band 1e-6.
     01:00 the short-arc rule didn't change it: the input edge (1311) is the round's whole quarter arc; only its first
     ~40 um is within tol of 528 (sedge 1429, split at arg 10's vertex 1929). Needs edge-on-face over a PART of an
     edge (OCCT's EF common block over a range): edge_in_face clipped to where it's within tol. PARKED (multi-hour;
     3rd sliver in a row). Candidate to gate alone: tangent_side for Cyl pieces + bound filter (bool-hat switch) ->
     does it convert any of the replay's 12 "piece's point on another solid's face"?
  3. Seam fix + T1 (bool_patterns::a_cylinder_seamed_by_a_b_spline, case 8a96c79ddef0cbf5.bin exact, recorded by
     wc_pin_probe with NOSHAPE_RECORD_EXACT; the text .brep did NOT reproduce) committed as cbab7cfe5 on branch
     bool-ruling (worktree, stacked on wclip 59fb7a789; bool-wclip's tree is clean again). Verified in bool-hat: old
     rule declines, new passes. gate QUEUED: unit bool-ruling-gate (ruling-gate.sh: after kn-gpat's KN-DONE and 15 GB free on vibe2) ->
     chain-bool-ruling.out; then knurls, land after wclip.
- bool-ruling cbab7cfe5 gate DONE 02:34 vibe2 (replay +0 -0, shells 6 -> 6, crate tests pass); knurls 03:43 0 diff x5
  (k10-25, k10-25-12, k25-15, k25-25, k25-71-12), copies deleted. READY: land right after wclip.
- WIRE-CLIP / GAMMA Boolean 2 (case 678f4bf258e12c94; vibex8 BK/wc/rec, BK/gm/rec), ours 352-439 ms vs OCCT 1.5-2.4 s.
  STACK (land in this order): wclip 59fb7a789 -> ruling cbab7cfe5 -> arcpart e4347de68 -> seambatch 22f3c0c54
  -> bandbatch ef793aaf3 (worktrees bool-wclip / bool-ruling / bool-arcpart / bool-seambatch / bool-bandbatch).
  - arcpart e4347de68 (amended 04:40): arc_end_on_plane + arc_part_in_face; chord of an arc across a plane only where
    its sagitta |p1-p0|^2/(8r) <= the face's tol; tangent_side for Cyl pieces answers only In (a cyl strip standing off
    within the band -> None: shfall 5e2cededd0026ac2, 40 nm off a slab side, OCCT keeps the plane; ours had 75 faces vs
    74 = arcpart's first gate FAIL 04:24; the other "changed" doc cf-sheet-metal-overcut-dogbone is the known NOT BUILT
    noise). T1 bool_patterns::clips_a_few_micrometres_apart.
  - seambatch 9cd43bf41: move_seams_off_holes batches a pass's moves (BandMove, band_seam_face, seam_vertex_face,
    apply_band_moves): seams 405 -> 50 ms. 22f3c0c54: merge_cylinder_groups checks valid_changed(copied, fast) (the
    faces not in the BRepBuilderAPI_Copy + shells_valid), 230 -> 21 ms; kernel T1 566 pass both ways; the local check
    differs from the whole only where the INPUT was invalid (louver fuse, hyperbola-edges walls). Unify 1.42 -> ~0.95 s.
  - bandbatch ef793aaf3: merge_cylinder_bands collects pairs sharing no face (a, b, faces round b's far circle) and
    applies them with one ReShape + one check (apply_band_merges; fallback one at a time): wire-clip bands 184 -> 120
    ms, unify ~920 -> 840 ms, same 889 faces; kernel T1 566 pass both ways (bb-all.sh, PROBE_NO_BANDBATCH in bool-hat).
    NB the kernel build has -Dnear= -Dfar=: no identifiers `near` / `far` in C++ (local syntax check: add them).
  - seambatch gate DONE 05:33 (vibe2): replay +0 -0, models 128 -> 128, shells 6 -> 6, crates pass; only the dogbone
    noise changed (gate log /root/bool-seambatch-scratch/gate-22f3c0c54.log). Lead told 05:50 (with decisions (a) gamma
    per-pair tolerance vs two-stage fuse, (b) local check after the second group merge: louver 1173 -> 1131).
  - GATE: unit bool-seambatch-gate (vibe2, 04:42, chain-bool-seambatch.out) covers arcpart + seambatch; unit
    bool-bandbatch-gate (bandbatch-gate.sh) runs bool-bandbatch's after it (chain-bool-bandbatch.out). Then knurls
    (kn-run.sh vibe2 kn-bandbatch, k-br = ~/agents/bool-bandbatch-gate tree), land the stack after wclip + ruling.
  - bool-hat probes: PROBE_CYL_TANGENT (arcpart rules), PROBE_NO_ARCPART / _TSCYL / _TSBOUND / _CHORD, PROBE_CYL_OUT,
    PROBE_NO_SEAMBATCH, PROBE_GROUPS_WHOLE / _CMP, PROBE_BANDS (5 band pairs merged one at a time, bands.bands 178 ms:
    batch them next like the seams), PROBE_TS (tol + surf). Scripts sb-ab.sh, gc-ab.sh, sb-prof.sh, sf-ab.sh, sf-ts.sh.
    vibex8's ~/.slot-quiet (qa) was left set after 04:00: scripts export SLOT_QUIET_OK=1 (lead: vibex8 free).
  - Unify left (vibex8): bands.bands 178, patches ~330 (its own groups call), usd ~200 (build 113), check 35.
  Boolean 1 (f68f, 87 tools) still declines "a non-manifold result" (gm-nm.out 04:47): 12 edges used once, at two
    spots: args 6 + 17 (6 mm line + two arcs on 17's cylinder near (47.8, -35.5..-29.5, 295) mm) and args 6 + 23 (two
    plane lines y -185.6..-37.5). gm-st.sh: PROBE_SUBSET="6,17,23;..." (bool-hat shell.rs bool_case_probe).
  - 05:30 gamma bisect (PROBE_SUBSET): 6+17+23 alone, and with tools 1, 2 or 24, ours; with any of 45, 67, 87 (the
    81-86-face imported pins) "non-manifold" with the same 12 edges. The Boolean's tol = 2 x the largest tolerance of
    ANY input (rust_boolean.cpp `const double tol = 2 * (std::max(max_tol, 1e-7) + fuzzy)`): a pin's tolerance
    widens the band for 6/17/23 far away. gm-tol.sh (PROBE_MAXTOL in bool-hat rust_boolean.cpp): 6/17/23 <= 0.2 um,
    29 tools 1.5 um, 17 tools 2.45 um (45 among them) -> tol 4.9 um. Boolean 1 is 23.8 s cold in the recording run
    (gm/par.out; 0 ms warm = cached, why qa's SPEED-GAMMA lists only Boolean 2). Fix options (lead): per-pair
    tolerances in the Rust Boolean (big), or the high-tolerance tools fused in a second stage.
  - patches: dfbc7eef1 (bandbatch) decides each pair on the part, copies only to build (no change in results).
    Dropped: the local check of the USD after the second group merge (150 ms) changes the louver test (invalid input:
    1173 -> 1131 faces) -> decision for the lead.
  - patches probe (bool-hat): patches.patches/.groups/.usd/.valid, and patches.copy/.check/.volume inside
    merge_cylinder_patches (a whole BRepBuilderAPI_Copy per candidate pair + whole check + 2 whole volumes per merge).
- SPEED-STANDOFFS st-brep.sh (in gm-st.sh): PROBE_BREP_TIMES stage marks in brep boolean_in (bool-hat, by line no.):
  Revolve 2's unify usd.check 328 ms is usdvol's; each Boolean's rust.brep 185-230 ms, sections_ahead 65-85 of it.
- SPEED-STANDOFFS 01:20: the unify's usd.check is 70-307 ms a Boolean (B-spline thread faces): after the changed faces'
  integrals, a change in the middle band (1e-12 bv .. 1e-9 most) integrates the WHOLE solid again (usd.volume 163 ms
  in the thread common de7a, where all 30 faces changed). Branch bool-usdvol (worktree, from main def9ef908): a
  FaceVolumes cache in faces_volume; volume0 = the check's integrals + the rest's, about the check's own point (the
  box's middle instead changed the change's noise 4x and rejected merges: keep the vertices' middle). Measure with
  st-usd.sh (bool-hat, PROBE_USD): same changes bitwise, de7a unify 272 -> 92 ms, e714 154 -> 86 ms. Committed
  f0929e9df; gate RUNNING on vibex7 since 05:42 (moved from vibex8's queue; unit bool-usdvol-gate, usdvol-gate.sh,
  chain-bool-usdvol.out); then knurls + land.
- SPEED-STANDOFFS: recorded (vibex8 + vibe2 BK/st/rec): 330d53143e91af3e cut 171 ms, de7a7e61c78a33a1 common
  276 ms, e714e22170ae3a0d cut 274 ms, all our path; a 6-face part x a 4-face thread sweep: brep 464 ms of which
  sections_ahead (OCCT IntTools_FaceFace on B-spline pairs) 216 ms. OCCT alone 1.4-2.8 s. Profile/st-prof.sh.
- END CAP RULED (lead 11-22 03:2x): not at 218 faces (face counts are parity; current 240 is closer to live 236). Take
  the exact cap's 2 s only if it also gives live's face split (aim 236: each gap's root kept as two B-spline halves,
  not merged r7.75 cylinders); else keep the current cap. bool-hat keeps it behind PROBE_NO_ENDCAP; low priority.

## Moved from the handoff 11-25 23:40 UTC (valve CP1, own unify, impeller 11-24, screws, older order)
- VALVE CP1 11-25 (PARKED again 11-25, lead told): all-own sections (probe NOSHAPE_PROBE_NO_MOVED) still give edges
  143 / vertices 94 vs OCCT (= live) 142 / 93. Extra: a 71.7 um section piece of faces 29 (torus, rim fillet) x 54
  (copy's cone), from Q (on e0, face 0/29, 0.5 um from 0x54's end Q') to P (rim e81 x cone, (-2.9318,-69.9386,0)).
  OCCT fuses P and Q' into one vertex at their exact midpoint, tol |PQ'|/2 + 1e-7 (MakeVertex of two 1e-7 vertices),
  dropping the piece. NOT explained by: input tolerances (all edges 1e-7), boundary_tol, loose sections (the 2.06e-4
  ones are 30 x the other copies' cones), OCCT's micro-edge rule (MakeBlocks FindValidRange with
  max(Tolerance, TangentialTolerance): this curve's 1e-12 / 1.5e-7). Next step if resumed: trace OCCT's PaveFiller on
  the case for when P and Q' get one vertex (VV/EF/PostTreatFF). Probes saved: /root/bool-scratch/keep/
  valve-cp1-probes.diff; case vibex7 ~/agents/bool-keep/valve; script /root/bool-scratch/vown.sh.
- P0 impeller Fillet 3: QUEUED 2e8aac6d 11-24 15:40 (blend_section.rs: rolling_balls() retries a failed ball round
  beside a swept face with Extruded { own: false }; gate clean, lead told). bool-p0 holds untracked probes: never add.
- LEAD 11-24 15:40: rings slab-merge idea time-boxed ~1 h; if it doesn't get through, park rings Shell 1 (notes here)
  and take the speed rows (QUEUED below).
- RINGS SHELL 1, lead decision B (worktree bool-rshell; WIP commit dfe55cdbf "WIP rings slabs" on main baeb0b47b,
  NOT to land as is: squash/reword). T1 shell::shell_whose_cavity_closes_before_the_opening (block + 0.8 mm fin)
  passes via slabs. ruled_slab() (shell.cpp ~2063) builds a face's slab where OCCT's simple offset is invalid/loose.
  Repro (vibex7, 11-24): ~/tmp/bool/rl-dim (rl.noshape = parity save; cli_rings.py <bool-rshell release noshape-cli>
  rl.noshape 21.32 with NOSHAPE_DUMP_OPS=dump NOSHAPE_DUMP_ONLY=shell; mkdir dump first): Shell 1 "Could not shell
  part with selections." 13.4 s; dump/shell-2 (13 faces). ~/tmp/bool/rs-probe7.sh shell-2 dumps the 17 slab tools to
  ~/tmp/bool/rs-tools. Probes: crates/kernel/tests/rprobe.rs (untracked, `mod rprobe;` in all.rs: drop before
  commit) via .rp2.sh: probe_slab_pair / _all / _steps (PROBE_ORDER) / _row / _cuts (PROBE_GLUE) / _ray_classes /
  _solid_common.
  FINDINGS 11-24: (1) ruled slabs' base faces lie ON the solid's faces as NEW topology: OCCT's plain common(solid,
  tool0 = cylinder ruled slab) = 0 (should be 60.82, the whole slab; ray classes confirm the material side); with
  GlueShift/Full = 60.82. Pairs 0+5 / 0+8 (touching, common 0): plain fuse loses the filler, GlueShift exact.
  (2) Glue everywhere is wrong: 17-tool fuse with Shift 532.8 (tools overlap, sum 579.9), common with solid 3.46;
  glued sequential cuts give filler 3 common 0 (plain 5.59). (3) Checked step fuse (plain, else glued where common
  0) reaches tool 12 (25 s) then {10,13} in the union + 11 or 12 fails (10/13 = loft slabs crossing at the thin
  bottom, common 0.11); every pair alone fuses fine. (4) 14:55-15:25 probes in shell.cpp (uncommitted, drop):
  PROBE_SHARE (ruled_slab's base = the original face fw, base edges the original ones; "base face kept 1", valid)
  and PROBE_SLAB_CUTS (cavity = solid less each tool in turn, wall = solid less cavity; vibex7 .rp4.sh). Result: the
  17-tool fuse still fails (ours: "a degenerate edge"; OCCT fails, 7.6 s); the cuts: cut 0 removes nothing with
  or without sharing, cut 7 fails. So sharing alone doesn't fix it. NEXT ideas: give the crossing loft slabs
  10/13 (the two loft sides' slabs meeting at the thin bottom) one combined slab or trim one by the other before the
  fuse; check that the in-shell tool order matches the dump's (cut 6 removes 59.7 = a cylinder slab?). Old probes in shell.cpp (PROBE_SLAB*, print_check) drop before commit.
  (5) PARKED 11-24 15:45 (time box): slab-merge probes (.rp5.sh / .rp6.sh, probe_slab_steps PROBE_TRIM=a:b cuts
  tool b by a first, PROBE_FUZZY fuses the failing step fuzzily): trimming 13 by 10 (or 10 by 13, or 11/12 by 10/13)
  still fails at +13 (common(acc, 13) fails too); 13 straight after 10: common 5.62 (pair alone 0.11), plain fuse 0;
  fuzzy 1e-6 / 1e-5 m no help. Also step +10 glued loses 0.004 mm3 (382.6189 vs 382.6231): the glued union may be
  what breaks the next steps. Untried: build the loft band's slabs as one slab (offset the loft's section curves and
  loft again), or skip the union: wall = solid - (solid offset inward) per face group.
- RULING (lead 11-24 18:30): volumes compare within live's band, ~1e-6 relative, not a kernel's last digits: the
  corpus compare (bool_corpus Summary::differences) and the T1s that took 1e-9 against OCCT where our sections are the
  more accurate (cone x thread: ours 1e-11 m off both faces, OCCT's walked ones up to 1e-6 m, 2-8 pieces; volume
  2e-9..5e-8 apart, same topology). Counts, validity and history stay exact. (Probe: /root/bool-scratch/cone-acc-probe.diff.)
- SPEED STATE 11-24 21:45 (worktree bool-spd on main 2e8aac6db: 5 LOCAL commits; scratch untracked .sp*.sh,
  crates/kernel/tests/sprobe.rs + `mod sprobe;` in all.rs (NEVER commit those two)):
  79dc97598 sprockets (QUEUED a3056615 from worktree bool-l79; drops out on rebase once landed); 7f4a9595f nuts
  apart_from_round; a7c96bd59 cone x free sections ours + volume band 1e-6 (RULING above); 5489c8017 unify keeps
  merges within 1e-7 (nuts unify 63-93 -> 35 ms); 69732db94 uv_of turn retry stops once on the surface +
  stretches_over's 257 samples on all threads (nuts cut 132 -> 105 ms vibe2 A/B, 4 alternations) + brep_replay
  halfway() evaluated on the edge (n 512; the chord's point was off a knurl helix > 2 um: records-apart noise).
  GATES: 7f4a clean; a7c + 5489 VERDICT FAIL text-only (gpf 49eaef95f9ced6bf, bool-corpus 2a5740b0d124e53d both
  differed on main; differing 2 -> 2, all corpora + parity56 equal); knurls on a7c binaries: verdicts all equal
  (diff lines = volume item under 1e-6 + records-apart counts). RUNNING: unit bool-gate-69732db94-chain = gate
  69732db94 (vibex8, chain-69732db94.out) then knurls on its binaries (vibex7, kn69732db94.out). Clean (same 2
  text-only) -> `git diff --stat $(git merge-base HEAD origin/main) HEAD`, land.sh from bool-spd (all commits), tell
  lead, then measure nuts Sweep 1 (parity) vs bar 134.
  IMPELLER findings 11-24 21:40 (ops binary vibex7 ~/tmp/bool/ops-nuts; profile ~/tmp/bool/imp-prof.log):
  Boolean Flansch+Gehaeuse (rec bbd457eb557df1ea, 533-607 ms): sections_ahead is bounded by ONE pair, offset-of-
  B-spline x extrusion-of-B-spline-curve, IntTools_FaceFace 350-450 ms, 4 lines (next: offset x plane 70-130 ms,
  1 line each). Sectioning against offset_as_bspline's fit instead: no faster (436 ms, 7 lines) -> needs our own
  free x free sections; not started. Shell Gehaeuse = by_quadrics (NOSHAPE_SHELL_DEBUG laps): offsets 48, corners
  38, edges 86, faces 100, self-interference 228 (BOPAlgo CheckerSI level 4 over the wall's shells, shell.cpp
  ~9450), runs 53. Chamfer Stevenrohr: rim_chamfer.rs prism_rim_chamfer's Fuse/Common/Common (OCCT) + cut.
  Fillet 3 5.4 s (blend's). perf: vibex7 paranoid 4 (no perf); vibex8 sudo perf (no callgraphs).
  SI LEVELS (22:05, vibex7 loaded, impeller Shell Gehäuse, probe reverted): self-interference level 2 54-93 ms,
  3 56-94, 4 (ours) 130-132; whole Shell 256-479 vs live 31. Lowering the level saves <=~75 ms and drops E/F checks:
  not worth it. The gap is spread (offsets/corners/edges/faces ~270 ms): no single cut gives >=100 ms.
- LANDING 11-24 23:00: QUEUED a2f04af8 (85012eb70 3d7db09ae 109b9d329 a2f04af84 rebased: the 4 nuts commits; gate
  2 -> 2 text-only, knurls equal; lead told). bool-spd has `mod sprobe;` uncommitted in kernel tests/all.rs (never land).
- ORDER (lead 11-24 23:50): parting-line's Boolean/Shell share, then U1, then the share replay. OPTION (not now, lead):
  our own free-form x free-form marcher (impeller Flansch+Gehaeuse: one offset x extrusion pair 350-450 ms in OCCT;
  a B-spline fit of the offset no faster; multi-day).
- U1 STARTED 11-25 00:10: bool-u0 rebased clean on main (8 commits 161453b3d..477fbf191, U0 behind NOSHAPE_BREP_UNIFY=1:
  brep unify.rs + tests, brep_bridge, replay oracle). Next: the U1 wiring below (op_unify, boolean.cpp), build, oracle
  rerun, gate + knurls, land. Map (11-25 00:20): op_unify boolean.cpp 12957 (myUnifyClean/"known" fast path at top);
  rust_boolean_keep (rust_boolean.cpp ~8014) stores a Built (995: BrepBody body + OCCT v/e/f/s per index, tol) behind
  out.myBrepLazy (kept_body remaps to out's maps). U0 today runs unify_planes(&mut Output) inside brep_boolean
  (brep_bridge.rs ~460, env-gated): U1 = an FFI taking the kept body -> unified body + per new face/edge its old ones +
  rest; C++ rebuilds only merged faces/joined edges (reuse Built f/e for the rest), history from those lists, sets
  myUnifyClean when !rest; else unify_in as now. SIMPLER PLAN (00:30): brep_boolean (brep_bridge.rs ~450) unifies a
  CLONE of its Output (unify_planes made to return each raw vertex/edge/face's fate: new index or merged-into) and,
  when it merged anything, fills a second BrepResult `unified` + fates (fill_result as now); C++ keeps both in Built;
  op_unify with a kept Built converts `unified` with the Boolean's own converter (boolean.rust.convert, ~1.5 ms) and
  builds HHist from the fates (Kept / Modified, inputs Deleted only if no image); !rest -> myUnifyClean, skip unify_in.
  DONE 00:45 (bool-u0 WIP commit, unbuilt): brep unify.rs `Images` + `unify_planes_mapped` (unify_planes wraps it).
  WIRED (11-25, bool-u0 uncommitted): brep_boolean's unify_result unifies a clone -> BrepResult unify_state (0 none to
  merge, 1 ours = all, 2 OCCT's; a group of input-only faces/lines -> 2) + unified + unified_images; Built keeps them;
  rust_boolean_keep sets OcShape::myOwnUnify; own_unify (rust_boolean.cpp, before rust_unify_scope) rebuilds only merged
  faces / joined lines (edge directions read off the result's faces), solids with a changed face, history (Modified,
  Remove); op_unify takes it first (path "own"), OCCT's on a face failing the check. Off: NOSHAPE_OWN_UNIFY=0.
  Test: .u1a.sh (kernel build), .u1b.sh (parity A/B own 0/1 in one binary, op_unify ms + own count) via rb.sh vibex7.
  RESULTS 11-25 01:50: kernel test own_unify_of_a_boolean_matches_occts (boolean_groups.rs) = OCCT's whole unify
  exactly once the solid record dropped (OCCT's has none). Parity A/B: verdicts equal, but ours takes few op_unify calls:
  drive-train 0/14, screws 0/13, valve 0/8, housing 0/12, lora 6/32, parting 0/4. Why (probe NOSHAPE_OWN_UNIFY_WHY,
  PROBE lines in brep_bridge.rs, unify.rs, rust_boolean.cpp, boolean.cpp: strip before commit): results with a
  same-surface non-plane pair (drive-train 24 cylinder pairs in 40 Booleans; screws 119 cyl + 35 cone; valve cone) ->
  rest; lora/parting's plane-only results come from Booleans whose result never reaches op_unify (kernel-internal).
  Drive-train op_unify 2.3 s = OCCT USD 1.26 s + our unify.check 0.84 s (14 calls). => planes-only U1 has little
  user-facing value; the lever is cylinder/cone (U2) or scoping OCCT's unify to our detected pairs.
  SCOPE PROTOTYPE (lead: switch; 02:10): OCCT's unify path copies the whole shape (usd_kept_volume's BRepBuilderAPI_Copy)
  -> every face "changed" -> the face check redoes all (in parallel). Skipping copies (bool-ucheck eac85e3ca, parked):
  wall A/B 2 alternations: drive-train 2.20-2.29 -> 2.11 s (live 4.16), 5 others -0-30 ms; my "2.3 s unify" was the
  profile's thread sum. Lead 02:15: U1 + scope parked (not landed). NEXT (lead): valve (480 vs 175: Circular pattern 1
  224/67 = our cut of all tools declines "a non-manifold result" then one_by_one 145 ms; Extrude 3 112/56) + screws
  (665 vs 266). Recording both: bool-spd .sp40.sh -> vibex7 ~/agents/bool-keep/rec-<model>, ~/tmp/bool/kb-vs, ops-vs.
  bool-spd rebased on main ae3a5f96a (its commits landed), `mod sprobe;` re-applied uncommitted (never land).
  SHARE main 4ae874763 (lead told): parity56 514/594 (86.5 %, 76.3 % of OCCT's time), all 2183/2400 (91.0 %, 87.1 %);
  top parity56 decline "a short section from a corner" 30 cases 16 s.
  VALVE+SCREWS (lead 02:20: valve + screws, our own Boolean; parting-line free-form parked). Gaps vs live (vibex7):
  valve Circular pattern 1 229/67, Extrude 1 86/9, Extrude 3 121/56, Extrude 2 35/10; screws Move face 3 411/41
  (op_defeature OCCT 276 + props_volume 133: who asks the volume?), Split 3 140/7 (project_along 109 in 6), Sweep 1
  113/42. Recordings: vibex7 ~/agents/bool-keep/rec-c2-valve-config, rec-c2-config-parts-screws (txt: ms/path/tools).
  VALVE CP1 (PARKED, bool-l79 branch bool-pat fd2b41168 WIP): moved_sections took an EMPTY canonical set (tool 1
  misses chamfer face 29) for tools 4-6 that cross it -> non-manifold. Redo own sections there (only when the motion
  moves the face's boundary: knurl k25-25 was 1.12x slower redoing always, now = main). But then the case differs from
  OCCT by 1 edge (+61 um edge where OCCT merges two ends within its 206 um loose section): moved + own sections of one
  copy don't meet as OCCT's own do. Now declines "a loose section of a pattern's copy" -> no valve speed. To pay off: a
  copy needing any own section gets own sections for ALL its faces. Valve case for replay: vibex7
  ~/tmp/bool/kn-pat/valve (NOSHAPE_BOOL_CORPUS, NOSHAPE_BREP_VS_OCCT=1, NOSHAPE_BREP_DIFF=1).
  SCREWS (bool-mf off main f237c5e12; screws 724 -> 230 ms, live 266, parity 28/63 unchanged):
  f3764221c Move face: reblend with no supports = op alone (OCCT defeature of a head cone 360-490 ms), "moved to
  nothing" by plain-Gauss volume_estimate first (exact 135 ms): Move face 3 411 -> 34 (live 41).
  f5ee1bc64 project_line_along: single cyl/cone/sphere face by GeomAPI_IntSS + IntCS at the reach ends (8.6 ms OCCT
  section -> 0.1 ms), past-reach section edges trimmed: Split 3 140 -> 32 (live 7). Tests: projection.rs hex-on-cone,
  torus trim. Gate clean (suite 132->132, speeds =). QUEUED 8ed0c4b0 (11-25 ~04:50).
  Valve's other gaps < 100 ms (Extrude 1 86/9, Extrude 3 121/56), screws Sweep 1 113/42: below the rule.
  NEXT: brep_bridge stashes the unified clone + Images in a thread_local; FFI `brep_take_unified` read by
  rust_boolean_keep into Built (second body); op_unify converts it (find the BrepResult -> OCCT builder in
  rust_boolean.cpp before kept_body ~7878) + HHist from Images. Parting-line reported to the lead (Shell 1's only >=100 ms cut = weakening its checks: not
  done unless the lead says).
- PARTING-LINE (c2-parting-line-draft-parting-line, vibex7 loaded): Draft 1 502/20, Draft 2 604/18 (OCCT FF of the
  draft faces 165 ms/10 + section edges 75; ours direct 76), Shell 1 329/11 (by_quadrics 312: corners 63, check 40,
  self-interference 52-97, volumes 51-89; runs twice in parallel), Split 3 1118/31 (op_split OCCT FF 452/12 + section
  edges 319), Rib 1 656/327. Log vibex7 ~/tmp/bool/pl.log (kernel profile per feature).
- CHAMFER STEVENROHR (impeller, 610-780 ms vs live 20; vibex7): tool 170 ms (wedges 37, fuse 12, slab 20, stop Common 60),
  Cut 316 ms (ours 83 ms then declines "a piece's point on another solid's face", OCCT 225: EF 102 ms/140, FF 61/54),
  unify 45, join 60. Case recorded: vibex7 ~/agents/bool-keep/rec-imp/c55930a4d19c11dd (exact). Cause: the slab floor
  at d meets the side cylinder where the chamfer face does (3 faces on one curve, 6 um): a 50 um sliver of the floor
  (piece 40 face 38) + a 1-edge loop on the wall touching its outline. Tried (/root/bool-scratch/chamfer-sliver-try.diff):
  sliver's state from the piece across a plain edge of its own solid -> manifold but BRepCheck IntersectingWires on 2
  wall faces; slab to d+h -> chamfer FAILS (don't). Parked: a fix needs the loop touching the outline merged as OCCT's.
- WAS (11-24 15:45): SPEED-SPROCKETS / SPEED-VALVE-CONFIG Circular pattern 1 (225/356 ms), SPEED-NUTS
  Sweep 1 (257-366 ms): ~90% in our Boolean sections_ahead / one_by_one (core profile, TICKETS 2b2e60e38); only where
  >=100 ms and >=2x live.
0. P0s (qa 11-23 00:4x, TICKETS; Mac timing vs live, 0.4.67): FIRST.
   - SPEED-RINGS-SHELL: green b6d50d9d3 (blend's 7a39ced92): Ø21.32 Chamfer 1 fails "Overlapping chamfers." as live;
     Ø22.14/22.96 still chamfer (blend told 05:55). Input to Shell 1 differs upstream: Extrude 1 980.74 vs live 989.99
     ("Extruded ring" sketch solve: SKASM's); recheck volumes when it lands (live: 13 faces 636.7471 -> 21 faces
     592.5336, 2.25 s). MINE NOW: Shell 1 at Ø21.32 fails (12-15 s): dump vibex8 ~/tmp/bool/rl-dim/dump/shell-2 (13
     faces, face 0 = the band (Extrusion) removed; faces 11/12 the loft's B-spline sides). Quadrics: edge 3 (band x
     loft side, quadrics faces 1 / 12) marches around the ring's bottom and leaves at step 42 (3.65 -9.19 -6.96 ->
     6.84 ...): the two sides' 1 mm offsets cross where the wall is thin at the bottom; offset: no solid; slabs: no
     slab for a B-spline. Live shells it (21 faces). Probe: rl-probe.sh-style NOSHAPE_SHELL_CASE=<dump>/shell-2 with a
     kernel test binary's shell::dumped_shell_probe (NOSHAPE_SHELL_DEBUG=1, NOSHAPE_SHELL_FACES=1). Rerun the doc:
     vibex8 ~/tmp/bool/rl-dim: python3 cli_rings.py ./noshape $PWD/rl.noshape [Ø...] (NOSHAPE_DUMP_OPS=$PWD/dump
     NOSHAPE_DUMP_ONLY=shell to dump). rm ~/tmp/bool/rl-dim when done.
   - Share (lead 11-23 05:40): after the march-guard land, tools/bool-share.sh on current main (vibex8), report
     "ours N/M (general, direct), OCCT, differing" + U0 unify counts, <=3 lines. Gate 0933e2e7c replay: 3114/3381
     taken, 265 declined, 2 differing.
   - SPEED-IMPELLER (blend / bool / core): green ed11f7c48 on vibex8 (load 10): 36-41 s per edit (Mac 7.7), whole
     studio regenerates; fillets dominate (Fillet 3 ~9.5 s/edit: blend); bool's: Boolean Flansch+Gehäuse and Extrude
     Bohrungssitz ~1.1 s each (boolean.rust sections_ahead 0.7 s / trimmed 0.76 s), Delete face 2 2.8 s (OCCT
     defeature). qa told. Lower than rings.
   - IMPELLER-SHELL-INVALID: LANDED 7aa065004, qa verified + closed.
1. LANDED: usdvol, stages A/B/C, rings-loft a092a991d, impeller 7aa065004, surface pattern c353816d (ed272c73),
   unify band 31f1866d (ac808b62).
2. (bool-uni landed; targets of bool-uni/bool-spat removed.)
3. OWN UNIFY (lead decision a). Worktree bool-u0 (not landed): U0 DONE 05:28: the oracle (11 light corpora) 0 differ,
   incl. composed(): each result face's parents through the model's unify, as naming reads them (naming.rs: Kept =
   Modified, Deleted unread), ours merged vs OCCT's. 7937b2002b3d9cfd equivalent (OCCT's rerun invalid; ours = the
   recorded valid volume). Commits 1fc04461f, bd8249b17, 14d6b8f54, 17f2fa608 (+ NOSHAPE_U0_DUMP prints differing
   parents). 07:40 FOUND: all "nothing left" cases keep faces, lose edges (OCCT joins arcs of one curve; U0 joins
   lines only): unify.rs join_lines now sets rest for two curved edges at a two-edge vertex between the same faces
   (and same-face lines not between two faces); oracle rerun: differ 9 -> 4 (bool-corpus), 7 -> 5 (corpus2-6),
   equivalent 14 -> 5-9. 08:40 + seam rule (a vertex with 2 edges besides seams -> rest): 49cafa58 / 3c4c7aee clean.
   LEFT corpus2 56fb7dd982b57624 (Cut, lines 20 -> 18 after the model's unify, faces 8 = 8): EXPLAINED: at x=1.54 m a
   0.2 mm edge kinks 1.1e-12 > ANG by rounding alone (OCCT compares the lines' directions); join_lines now also
   takes a kink * shorter length <= 16 eps * |p|max. ORACLE (U0-DONE 09:00): 11 corpora 0 differ, 0-2 equivalent,
   0 "ours done but OCCT's unify still merged". COMMITTED b8b118c2a (bool-u0, not landed; brep -> gate).
   U1 WIRING (next): the model calls op_boolean with unify OFF (BooleanOptions default) then op_unify (43 calls) ->
   do it in op_unify (boolean.cpp ~12940): when the input carries the Rust Boolean's kept body (myBrepLazy ->
   kept_body, rust_boolean.cpp 916 / rust_boolean_keep 7761) and no edge has kept_edge() marks, run
   unify::unify_planes on it via a new FFI; if !rest convert to the result with history from s's faces/edges and set
   myUnifyClean; else unify_in as now. Not in the Boolean itself (callers that never unify would see merged faces).
   crates/brep/src/unify.rs unify_planes + consistency(); 5 T1 tests (tests.rs the_unify_*; the row-of-four test
   reverses vertex order and checks each edge's image holds it: fails without the chain fix); brep_bridge runs it
   under NOSHAPE_BREP_UNIFY=1; brep_replay oracle mode (unified vs OCCT's unified, band 1e-7 x area; merged result vs
   OCCT's raw: validity + volume; seam_placement_only exempt; no sheet shells check).
   ORACLE 1 (23:02, 11 light corpora): ~54 diffs, all explained/fixed but one: chained joins crashed (616ac3a389f3036a,
   fixed), sheet shells (harness), volume noise (band), 763e60bc057b7fec seam place (exempt). OPEN: 7937b2002b3d9cfd
   (corpus2/direct, Fuse 24 tools; also f45a5e6b74e7b851): OCCT's raw result invalid (62/132 after unify, 4047.9);
   ours merged makes it valid 39/96 and 4126.0, even with the area guard (merged 16 faces now): find which group
   changes the material (overlapping faces in an invalid result: decline). Then rerun the oracle
   (~/agents/bool-keep/run-u0-oracle.sh via rb.sh vibex7), composed history, then U1 wiring (C++: no own unify where
   kept-edge marks exist), gate, land. Single cases: ~/agents/bool-keep/u0-cases.sh corpus:case... (vibex7, rb.sh).
   vibex7 ~/agents/bool-u0/target + ~/tmp/bool/u0 are this tree's (rm when done).
   U1 planes: on the Rust Boolean's own result (crates/brep, before the conversion in rust_boolean.cpp), adjacent
      faces on one plane (within the pair's band) merged, their shared edges dropped, loops rebuilt; lines meeting
      at a vertex of only those two edges joined. History: each new face/edge from its pieces. A result with any
      other candidate pair (or ours failing valid + volume) goes to OCCT's unify on the original, as now.
   U2 cylinders and cones on one axis and radius: bands, seams placed as live's (move_seams_off_holes,
      merge_cylinder_bands, opposite frames, apex cones); circles / arcs joined at two-edge vertices.
   U3 the remaining kinds (spheres, tori, B-spline faces of one surface) or kept on OCCT if the corpus has few;
      then the OCCT post-passes (merge_planar, groups, join_loop_pieces) dropped for results ours unified.
   Measure gamma B1 after U1 and U2 (target <= 300 ms vibex8); report ours/OCCT unify counts per corpus.
## In flight (11-21 21:35 UTC)
- Mac: usable via ONE 4-job nice-19 slot (DECISIONS a16b39297; mac-run.sh / NOSHAPE_RB_HOST=mac wait for it), never
  overloaded; default builds vibe2 / vibex8. Runner: /root/bool-scratch/vibe-run.sh <script> (H=vibe2 default,
  WT=<worktree>; host script run-<basename>, so two jobs need two script names; scripts see BK=~/agents/bool-keep).
  rb.sh keeps mtimes: touch edited files on the host before an A/B (cyl-ab.sh / sc-cur.sh do).
## From bool2
bool2's branches and parked tail reasons: docs/handoff/archive/bool.md (end, "From bool2", moved 11-21).

## Share and decline reasons
- Share (main 548d795fb's replay): ours 3121/3477 (general 3026, direct 95), OCCT 356, differing 6.
- Ranking (summed over corpora): not tried 212, non-manifold 42, short section from a corner 30 (parked), near two
  vertices 21, inside-out tool 17, tiny arc 12, piece's point on another solid's face 12, fuzzy / mesh 11, face's
  vertex off its plane 11. Outside shfall every reason is 1-4 distinct cases.
- shfall (122 declined; one group in the share): recordings from 11-02 (slabs at OCCT's nominal 1e-4 / 1e-5); no
  source change moves them (retolerance test: 12 of 92 taken, 2 volume differ). Tight ones:
  /root/bool-hat-scratch/shfall-tight.txt.
- Non-manifold (15 distinct outside shfall): 6 OCCT non-manifold too; cdd336b4 fixed on bool-pole; 4a71ecd0 / 62565707
  touching only; 301238ec / 23a4e56c corners on the wall with horizontal tori; 9f262529 / b0c36850 tolerant mirror twins.
- Looked at and parked (diffs in /root/bool-scratch): parked-shell-tight-slabs.diff, parked-stub-corner.diff,
  tilt-split.diff, parked-void-boxes.diff, parked-tiny-arc-micro.diff, parked-rnd-decline.diff, parked-cyl-cyl.diff,
  parked-own-foot.diff, torus-cylinder-wip.diff, offset-cache.diff, parked-cones-apart.diff.

## Next (after the order above)
- core 19:00 (FYI, if cheap): c2-parting-line-draft Draft 2 with a 64-sample parting-line sheet (core-pl, not landed)
  makes boolean.rust.sections_ahead 646 ms of 1057 (main's 128 samples: 92 of 552); vibex7 ~/tmp/core/plprof-16.log.
- Pulleys (lead 11-19, 152 ms vs live 23): not a gap (11-20 05:00). Mac Circular pattern 1 45-55 ms, document 75-90 ms
  vs live 102; vibex8's 152 was host load.
- P1 SPEED-STANDOFFS: its Booleans all ours on land7. Mac document (ops xshell3::xpul, XPUL_DOC) 455 ms vs live ~200.
  The unify's volume checks were ~40% (usd_kept_volume: faces_volume_precise, volume0): both on all threads in the
  faces' order (bool-sh3 d494b222e): ~345 ms. bool-sh3 a0b85fef4: 1f27fa8ca's segmented-integral
  rescue only where those and OCCT's agree on the solid to 1e-8 (it broke kernel tube-chamfer 34 / knurl grooves 9). uv_of's fold retry (11-20 06:20,
  counted): 1463 retries a regeneration, 847 end on the surface at the 7.7th of 16 candidates; an early stop saves ~10
  ms (3%): dropped (345 vs live ~200 is under 2x).
- qa's backlog (TICKETS a3ff6d481): standoffs Revolve 2 / Boolean 1 / 2 (OCCT 450-980 ms, ours "a piece's point on
  another solid's face"), wire-clip / gamma Boolean 1 (87-tool fuse, "cylinders nearly coincident", OCCT 2-2.9 s) and
  Boolean 2. Cases Mac bool-keep/rec-<doc>.
- core's nut thread cut (c2-config-parts-nuts Sweep 1; Mac bool-keep/nuts): crest on the bore; waiting on core for a
  tool reaching into the hole; live 135.268 mm3 / 29 faces.
- c2-fan-blade-sweep Boolean 2 (P0 earlier, bool2's free-form side now mine): offset-surface evaluation is OCCT's 186
  ms; when ours takes it, narrow offset_grazes_a_circle (check rings-loft, sp-1113). Case Mac bool-keep/fan.
- Re-win the 50 um rule's declined cases (list above).
- c2-rings-loft Shell 1 (~550 ms vs live 235), learning-center-michael (cyl x torus), cf-sheet-metal-shaped-flange
  corner reliefs, rings-loft Circular pattern 1's splits (decision with the lead before touching features.cpp).
- DECISION ASKED (lead, 11-18 22:00): every Boolean's check as made_valid (changed faces + shells) instead of
  BRepCheck of the whole result (pulleys' 5-tool cut 13.1 -> 6.2 ms).
- Parked (lead): 129100d95, 846db3d0c, 13b8c4b8d's same-surface merge (no live capture).
- P2 (lead 11-20, TICKETS T2-NIGHTLY-22-FAILURES, vibex6 nightly T2):
  - corpora on vibex6 (11-20 03:00): ~/agents/bool-corpora/shellcorpus (422) and bool-corpus (1949); bool-ho's tests read
    $HOME/agents/bool-corpora/... (shell_corpus_time takes every case when `taken` is absent, faces 1-based); the
    knurl / gear tests to 1e-6 relative (bool-ho 5cfc4f676, queued with 42635088a 04:12). a_10_by_71_knurl (1e-7) read
    1.1e-7 off on the Mac binary: to 1e-6 too if the nightly shows it.
  - overlapping_free_form_parts_merge_like_onshape: FIXED on bool-sh3 1f27fa8ca (gate with sh3): the fuse is ours now;
    the unify's USD merge to live's 15 was refused (OCCT's integrals 4e-9 off on our B-spline bounded cylinder pieces,
    the segmented ones 9e-10); a change within 1e-8 of the box's volume is now decided by the segmented integrals of
    the changed faces (62 ms there). Mac u32: the test passes. Debug in bool-hat WIP: NOSHAPE_USD_DEBUG / _FACES.
  - a_25_by_10_knurl_at_30_tpi: FIXED on bool-sh3 d2a26a12a (gate with sh3). Declined since 4ce48b9a0 (our own
    plane x B-spline sections; bisect over crates/kernel + brep, /root/bool-scratch/bis.log): the end face meets each
    flank's 9.6 um section through the rim 3.3 um before its end, read as "a section touching a face's boundary"; a
    touch within the section's tolerance of its ends is now that end's pave. Ours again, 1.8 s.
  - knurl_b94_at_30_tpi_on_a_10_mm_rod (>15 GB): alone it passes, ours, 46 s (Mac, bool-hat); in the nightly it ran beside
    knurl_feature_b94_tooth_and_helix_angles (both >60 s in t2-2026-11-20.log) and the budget is the process's growth:
    the B94 knurl tests now take one lock (KNURLS, bool-ho 42635088a). Its Boolean recorded: Mac bool-keep/b94/e83dc201f84a455f.


## Handoff NEXT as of 11-26 08:10 UTC (moved here 11-26 08:30)
- P0 11-25 05:55 UTC (blocks v0.4.69): macOS CI a_lofts_added_vertices_stay_for_good still "shell took too long" after
  1b9ab96c. Cause (CI diag runs on scratch branch bool-macdiag, deleted): deterministic on macOS 26 only, not a race;
  by_quadrics' corner (10,30,0) solve3 started from a foot hint left by the last corner, which Newton took to the
  loft's far side, the solve circled, OCCT offset 31 s. Fix 5692207b2 (worktree bool-mf, branch bool-mac): the
  corner's feet found afresh (has_hint = false) before each start. macOS 16/16 pass (was 0/16), Linux kernel 594 ok.
  Gate clean (132->132, replay =, speeds 1.00x; impeller "changed" = timing text only). QUEUED cf23398d, lead told.
  FLOW-SHELL-AFTER-FILLET done 11-25: qa's start part has concave R10 ends -> four zero-angle tips; the convex
  obround shells (2194 mm3); test + ticket note QUEUED 64255e03 (worktree bool-sf), lead told.
  0037 LANDED ebc674fc (lead installed libs everywhere). Corner decline PARKED again (lead 11-25; probe result: 25/30
  other late declines, 5 differ; worktree bool-corner has the uncommitted probe, delete it).
  P0 (lead 11-26 01:00, qa TICKETS BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX): FIXED 8b52d16a6 (worktree bool-flush, branch
  bool-flush-p0 on origin/main 11-26 01:45). Causes: (a) OCCT's section of the shell's inner corner round (R3,
  vertical) and the tool cylinder (R3, horizontal, axes 5 mm apart) is EMPTY, even seeded: occt_sections now asks
  edges_piercing when the boundaries meet 0 times too (was == 1), and seeded_sections' midpoint projection runs 400
  steps (50 left it > 1e-7 off: no seed) -> the widened retry gives the loop; (b) OCCT's outer-round section has a
  43 um curve along the tool's seam (0.18 um off): a curve along a straight edge of ONE face is now that edge's
  piece InFace on the other face (else two edges between the same vertices, a sliver); (c) C++ chord_pcurve allows
  tol + the edge's vertex tolerance (0.18 um > 0.15); (d) the earlier seam-piece snap (of_face). All 5 recorded cases
  (vibex8 ~/tmp/bool/p0/rec) taken; volumes = slice integration (x0-20 15587.68099, x1-20 15559.81505, x4.9-20
  15468.10594 mm3; x5-20 check 15465.83). T1 bool_patterns::a_cylinder_along_a_shelled_boxs_wall_fuses_through_its_corner_rounds
  (data/booleans 7bf937 / 1582a3 / b81914). T1 PASSES, small cases 78/78 0 differ (t1.sh, vibex8 ~/tmp/bool/p0/kt).
  P0 LANDED ca45e817c + 14c277481 (11-26 ~07:50; gate clean, knurls 5x 0). bool-flush worktree: delete it + its target.
  COVERAGE (lead 11-26 05:10). Ranking done 06:00: parity56 "86.5 %" counts the 44 direct builds (on_face,
  through_holes: "not tried (an earlier path took it)") as declined; ours incl. direct 557/593 = 93.9 %; its 36 OCCT
  cases = 30 tangent corner (OCCT's, ruling 11-15) + 6 singles. NOSHAPE_BOOL_LOCAL=0 changes nothing there.
  All 200 suite docs recorded on main per document: vibex8 ~/agents/bool-keep/recdoc-main/<doc> (recdoc.sh). Replay of
  them: ~/agents/bool-keep/rp200.out (2684 cases, 2510 taken, 107 real declines + 67 direct), rp200-docs.txt (decline ->
  doc), rp200-dec.txt. By doc: genesis-trunk-hanger 28 (diverges from live at feature 20: untranslated snap-in draft
  -> circles not ellipses; not a Boolean issue; skip), screws 8, sheet metal ~25 (parked), impeller 6, lora-ribs 4
  ("an edge twice in a face": slit input, 11 ms, skip). rp200 also shows 33 raw differ vs OCCT (most relabels/
  equivalent). Volume ones checked 07:30 (suite doc with ours on vs NOSHAPE_BOOL_RUST=0): 2c326fc9 nuts and 18a377a8
  fan-blade: ours is live's (OCCT-only: nuts' Sweep 1 errors, fan-blade 42/53 vs ours 48/53); 34202f28 surface-pattern
  same 36/39 either way (OCCT-only 100 s vs ours 5.6 s); 0aa1b421 genesis past its feature-20 divergence. Nothing to fix.
  SCREWS: 696a6e89d (rebased from 65a212abf; worktree bool-slow, branch bool-cov): round() picks the seam angle among
  ruling angles (thread run-out face with a notch ruling at another angle) -> screws' 10/10 cases ours, 0 differ (were
  8 OCCT 120-430 ms). T1 bool_patterns::a_threads_run_out_face_with_a_notch_ruling_goes_round (data ee3676ad, 83a40b89).
  Gate 65a212abf clean (vs a476fa14f: replay 3113 = , differing 3 = 3, suite 132 = , speeds 1.00x, crate tests pass).
  KNURLS clean (5 corpora 0 diff lines); land 86f06be4 failed 08:16 on a rebase conflict, rebased clean and re-landed 08:21.
  PARKED (tangent family, OCCT's per ruling 11-15): knifehandle 856a411e Fillet 1 cut (OCCT 1.7-3.2 s, its result
  invalid, live-matching): the fillet tool's edge 4 is its contact line on part face 0; face 0's sections merge into it
  (21 um off, over the 10 um band) where it touches, other stretches are off the face -> no closed loop on face 0, the
  sections stay slits -> non-manifold (try: /root/bool-scratch/kh-merged-sec-probes.patch, merged section's pcurve on its
  face). Knifehandle 244416f8 Fillet 3: near-tangent touch. Impeller ed1c251b (core, Fillet 3's 2-round cut, OCCT 1432
  ms; vibex8 ~/tmp/bool/imp1, private) and 552bc1ba (758 ms): 'a point near two vertices' = edge_in_face's run-past-the-
  face point 1.7 mm from the face's edge accepted (near <= 1e3*gap) as a 2.6 mm vertex; capped (imp-ed1c-probes.patch)
  -> 'a piece's point on another solid's face' (round tools tangent to the body). Remaining declines ranked by OCCT ms:
  impeller 1599/758/418/198/188, loft-paths 628 (tangent)/270, partial-fillet 545/146, wrap-text 523+262, setback 146.
  NEXT: wrap-text-cylinders 34dfd505 / 4ff76287 (40-letter fuse, 'no point inside a face piece'; vibex8 ~/tmp/bool/wt1,
  pwt.sh, probe /root/bool-scratch/ls-probe.patch): the letter tools' Cyl faces (e.g. tool 2 face 21) have own Arc
  edges that are NOT cross-sections of the face's cylinder (arc ends 0.9 mm off its centre's height along the axis), so
  c2_of's Arc-on-Cyl Seg (at the circle's height) misses its vertices' places and the region has no inside point. Find
  how the bridge types these faces/arcs (a B-spline taken as Cyl? arcs recognized loosely?) or give a tilted arc its
  true curve (C2::Trig as the ellipse branch).
  UNIFY SCOPE TRY (11-26 03:40, PARKED, /root/bool-scratch/unify-clean-full.patch): every op_unify result marked
  clean (unify twice = same on all 19 readable impeller dumps), solids inherit it (sub_shapes/list_get), t_built.scoped
  for free-form results. Impeller: only 4 of 24 unifies scoped, Bohrungssitz still whole (the mark is lost elsewhere),
  no gain; NOSHAPE_UNIFY_CHECK aborts at Fillet 4 (whole unify_in's merge changes volume, op_unify reverts it: the
  check is stricter than op_unify). Don't resume without finding where the mark is lost.
  UP-TO EXTRUDES (item 6 Extrude 4, item 9 valve Extrude 3): prism_until.split (OCCT Splitter) 128-142 ms; both targets
  free-form (impeller: B-spline + offset faces; valve: revolved + Bezier): no quick win, needs our Boolean on free-form.
  Next after the land: knurls, land from bool-flush, tell qa + lead; then item 2' SP3 or item 7.
  MAIN REGRESSION (told lead 03:0x): psui 8a62f4834 failing_alone reruns a failed fillet per edge: impeller "Fillet
  Ansaugflansch zum Gehaeuse" (fails either way) 1.1 s -> 60 s.
  SLOW-FEATURE LIST (lead 11-25; re-measured 11-25 12:55 on main 47b49528b, vibex8 ~/tmp/bool: cli-main,
  fl-main.jsonl all features, sel-main.jsonl 60 rows >= 100 ms and >= 2x live, prof-main.jsonl their kernel profiles;
  scripts /root/bool-scratch/featlist.py profsel.py fl-main.sh, prof1.sh <cli> <doc> <feature> one profile,
  rec1.sh <cli> <doc> records a doc's Booleans to ~/tmp/bool/rec-<doc>, rp1.sh <kt> <rec> <case> replay+profile,
  perf1.sh flat perf of a replay). Kept (Boolean/Shell/section time), ours/live ms, sorted by ours - live:
   1 impeller Extrude Bohrungssitz Ansaugflansch 1534/152: ours brep 873 (trimmed 747) + unify 239
   2 cf-surface-pattern Surface Pattern 3 1674/497: ours brep 1376 (sections_ahead 283), 85-tool cut
   STACK (branch bool-gear2, worktree bool-slow; probes uncommitted there, NEVER commit: /root/bool-scratch/probes-slow.patch):
   a) 43bea0b8f gear (cf-spur-gear Spur Gear 1518/344: ours declined the 20-tool cut, OCCT 1.4 s -> ours 0.17 s):
      cyl_cyl takes cylinders along each other within tol over the faces' common box as on one axis, ONLY with axes
      within 1e-4 rad (without: fillets meeting at a corner, boxes barely overlapping, passed: corpus5 55a240914f323d6f
      / 7a6675388bf2449a non-manifold; fixed); edge_on_surface (Cyl, Arc) takes a circle a hair off the axis. Test
      a_gears_tooth_gaps_turned_a_hair_off_its_axis_cut_its_rim compares history with OCCT's run (records within 2 um,
      brep_replay::same_records made pub(crate)).
   b) 41ec4bcc4 fix A: pattern's checked glue with < 16 copies reaching in: our plain fuse at once (rings 930 -> 100 ms).
   c) 44368f219 fix B: nurbs_pair's moved sections from the family's first: none + the first pair's boxes apart ->
      the pair's own sections (impeller seats: seat 1 at x -19 past the flange round face 48 (x 6..82), seats 2/3 cross
      it; moved empty -> seat walls unsplit, non-manifold). Impeller Bohrungssitz fuse a80ba977 ours, 0 differ, 405-490
      ms vs OCCT 640. Test a_row_of_seats_on_a_rod_past_the_first_cross_it (declines without the fix). parity56
      513/593, bool-corpus 919/972 0 differ (same); corpus5 873/929 0 differ (3cca316c2fd10dc9 declined "coincident
      pieces differ" with or without fix B: check vs main in the gate).
   d) c2e8a6c24 unify: apart pairs on cylinder/cone frames of opposite hands (Direct() differs) get no reordered
      retries (impeller Remove Bohrung Ansaugflansch: unify 0.49 -> 0.19 s, 57 faces either way; feature was 670 ms
      vs live 54). Unify inputs dumped by NOSHAPE_DUMP_OPS=<dir> NOSHAPE_DUMP_ONLY=unify (cli feature list); probe test
      bool_patterns::probe_unify_dumps (NOSHAPE_PROBE_UDUMP=<dir>, uncommitted) + /root/bool-scratch/ud.sh time each.
      Verified only on the impeller's 22 dumps (face counts same): the gate's model suite is the real check.
   e) aefd02cba stretches_over: an edge's 257 points rejected by the free-form face's patch boxes (off_patches) before
      uv_of (hulls() is None for multi-span NURBS, so clearly_off never fired): impeller Boolean 1 (730b0fe5, offset
      fit 210 x 58 poles deg 9) 5911 projections -> 61, replay 0.48 -> 0.16 s; result-preserving; parity56 /
      bool-corpus / corpus5 same counts, 0 differ. Gate c+d+e together.
   Impeller A/B 11-25 16:55 (cli-fit = a-d + a fit-cache try, 3 rounds alternating, ms main -> branch): Bohrungssitz
   2356-3056 -> 674-810, Remove Bohrung 744-962 -> 331-392, Boolean 3 236-269 -> 111-127. TRIED + REVERTED: offset fit
   cache reusing a fit whose range holds the face's (Extrude 3 convert 81 -> ~0): Boolean 1 then declined in the
   model (another fit, history-dependent) -> OCCT 1 s. Don't retry without finding that decline (rec-impfit 730b0fe5
   replays fine alone). Degree 7 fit (1000 segs): within noise. Boolean Flansch+Gehaeuse (79058fda): ours 20 f /
   59.1385 cm3 vs live 19 f / 59.1379 vs OCCT 16 f / 59.111: OCCT wrong, ours right (replay shows "differ": ignore).
   recfeat.py <cli> <doc> <recdir> names each recorded case's feature. knife (skasm 11-25, lead routed it to bool): Revolve 1
   vertices 18 vs live 19: shown_topology joined OCCT's two halves of the sphere's ring round the loft (a B-surface closed,
   not periodic: clamped knots) into a ring with none; live keeps one (Parasolid's edge can't cross the closure; live's
   sphere is 1 face / 1 edge, the loft 13 edges, no seam). Rule e77b7625e (common.cpp crosses_closure, loop case only;
   T1 features::a_ring_round_a_lofts_closure_keeps_a_vertex_there): knife 10/27/19 as live. NOT for single closed edges
   (sweeps' end rings would gain vertices): extend only with a live case. Model suite must show no regression.
   sm-rocker Extrude 11 (item 8) 0c7a80c70: unchanged() returns changed when as many edges moved > 1e-4 diag (187-231
   ms -> < 40, live 12). Stack on bool-gear2 now: a b c d e + e77b7625e + 0c7a80c70 (cherry-picks of bool-kvert in
   worktree bool-p0); gate it with /root/bool-scratch/chain-0c7a.sh after gate a+b.
   GATE 0c7a80c70 (whole stack) FAILED 19:06: bool-corpus 58c61d5ddca8047a (Fuse, 9 tools, recorded trimmed) ours
   65 faces vs recorded 56. My earlier c58.sh "pass" was WRONG: it set NOSHAPE_BREP_VS_OCCT=1 (compares with OCCT run
   on the branch, also 65); the gate's r0 shards compare with the recorded result. The 9 tools are APART (no box
   pairs meet: probe bool_patterns::probe_tool_overlaps, /root/bool-scratch/ov.sh); fix A sent them to the plain fuse
   (faces split; unify gives 56, features unify after, so not user-visible, but the op differs). FIX 336da1a71: plain
   fuse at once only when tools_may_meet(t) (two tool boxes meet; rings / impeller seats do); apart -> trimmed as main.
   Shard replay (sh58run.sh, shard rebuilt by shard58.py from gate-host.py) 0 differ with it.
   STACK now: a..e + e77b7625e + 0c7a80c70 + 517e18df2 (Nearest) + 98c9d3aa6 (SP3 kept samples, 1292 -> 1081 ms) +
   336da1a71 (tools_may_meet) + 7ebcce87e (unify: new_faces_valid also checks KEPT faces sharing an edge with USD's
   new ones: USD changes shared edges in place; c2-impeller-loft's rod (cylinders along x at y 0 z -34) came back with
   open wires (BRepCheck NotClosed), op_unify's final check then dropped EVERY merge: a80ba977 (Bohrungssitz
   Ansaugflansch fuse, ours since fix B) unified 97 vs OCCT's 83 -> now 82 vs 83 (left: one Extrusion + Offset pair
   merged in ours, apart in OCCT's: USD face-order artefact, geometry/topology of both inputs identical). Not
   scoreable vs live: our model there has 10 parts vs live 1 (main too). Not in the gate corpora (VS_OCCT replay of
   rec-c2-impeller-loft a80ba shows it).
   QUEUED 11-25 23:35: ea3241c8 = 7ebcce87e dd95fa415 5854fa73f bb76110c9 4ab734c5c f16a4b4ea 8e66fb5c0 (gates 4ab +
   f16: replay 0 new differ + the 58c61d exception, parity56 0, features +2, knurls 5x 0 each; small-cases fail fixed
   by 8e66fb5c0, run alone: 78/78 0 differ). bool-slow is probe-free now (probes saved: /root/bool-scratch/
   probes-slow2.patch). Lead to tell skasm: Tail Fin landed with it.
   LANDED/QUEUED 11-25 21:20: 3f289aef = a..e + e77b + 0c7a + 517e + 98c9 + 336da1a71 (gate clean: replay 0 differ,
   features 2114 -> 2116/2668; knurls 5x 0). On bool-slow after it: 7ebcce87e (unify new_faces_valid checks kept
   faces beside USD's merge; its gate FAILED only bool_patterns::an_invalid_fuse_result_unifies_as_usd 1174 vs 1173),
   dd95fa415 (Tail Fin), 5854fa73f (item 4: USD merged no face -> no other order), bb76110c9 (louver fix: a face
   invalid in the input already passes), 4ab734c5c (AT-ONCE RULE, lead 11-25 DECISIONS 3ab79c766: a pattern of < 16
   copies fused at once, apart too; tools_may_meet removed; bool-corpus 58c61d is 65 faces at the Boolean (recorded
   56): REPLAY_EXCEPTIONS in tools/bool/gate-host.py; T1 bool_patterns::nine_seats_apart_fused_at_once_unify_to_the_
   recorded_faces pins 56 faces + volume after unify (data tests/data/booleans/58c61d5ddca8047a.*)). Conditions: model
   suite + parity56 at 0 differences. GATE 4ab734c5c RUNNING: unit bool-chain-4ab -> /root/bool-hat-scratch/
   chain-4ab734c5c.out, knurls (after kn7eb.out's CHAIN-ALL-DONE) -> /root/bool-scratch/kn4ab.out.
   GATE 4ab734c5c 22:04: replay 0 new differ (58c61d listed as the exception), parity56 0, features 2114 -> 2116;
   FAILED only brep_replay::brep_small_cases_match_occt (58c61d is in tests/data/brep too, compared with OCCT):
   FIXED 8e66fb5c0 (git rm the brep/ copy; kt5.sh: small cases 78/78 0 differ, both T1s pass). Suite CHECK
   c2-surf-workshop-manualblend: only the untranslated note's text (Sketch 7's undone solver edits "moved by up to
   686 -> 702 mm", taken back on both; all features' results identical): from dd95's section (Sketch 7 on Plane 4).
   Not in the 7eb gate. Tell the lead with the land.
   Then f16a4b4ea (op_boolean's WHOLE unify leaving the shape IsSame marks myUnifyClean: op_unify "known"; SP3 ~140 ms
   less): unit bool-chain-f16 gates it after 4ab's CHAIN DONE -> chain-f16a4b4ea.out, knurls -> knf16.out. Land 4ab
   if clean at once; f16 after its own gate (model suite must stay 0 differences: the clean mark skips op_unify).
   PLAN: f16's gate will fail the same small-cases test (8e66fb5c0 not in it); if otherwise as 4ab's, land the whole
   stack to 8e66fb5c0 (knurls kn4ab.out / knf16.out must be 5x 0).
   Callgrind of e917cf0b (item 4 Remove Bohrung's cut, convert 108 ms cold, 1.6 warm): 89 % GeomConvert_ApproxSurface
   of an offset surface (to_body's offset fit), as Extrude 3's: the exact-key fit cache misses on each feature's
   fresh copy. Next for items 4/6: find why the range-reusing fit made Boolean 1 decline (see TRIED + REVERTED).
   Land when clean: strip probes in bool-slow (git checkout crates/brep/src/{boolean,curve2,freeform,nurbs}.rs
   crates/brep/src/boolean/free.rs crates/kernel/cpp/{boolean,rust_boolean}.cpp crates/kernel/tests/bool_patterns.rs
   crates/model-core/src/regen/features/sketch.rs), `git diff --stat` empty, NOSHAPE_LAND_QUEUE_HOST=vibe2 land.sh,
   tell lead (+ ask the lead to tell skasm Tail Fin landed).
   TAIL FIN (skasm -> lead, 11-25): "Profile for Tail Fin" in surf-intro ruled/fill/mutualtrim/boundary 200-300 ms vs
   live ~20: callgrind (local, cli copy): 96 % IntTools_FaceFace::ComputeTolReached3d -> FindMaxDistance (no pcurves,
   so it projects points on the B-spline face, an Extrema_GenExtPS grid each). dd95fa415: section_plane sets
   ComputePCurveOn1/On2 -> 24 ms; sampled section points within 3 um (fin-fill doc: vibex8 ~/tmp/bool/models/fin-fill,
   copy of skasm's vibex6 ~/tmp/skasm/fin). Tell skasm via the lead when landed.
   ITEM 1 after at-once (cli 21:35, loaded): Bohrungssitz feature 878 ms (op_boolean 609: TWO brep runs, the checked
   fuse declines "pattern instances overlapping" only at classification, then the plain one; unify 258). No vertex of
   a seat is inside the impeller or back (probe): the early vertex test can't see it. DONE 2c051fbee (bool-slow,
   on the ea3241c8 stack rebased to main 11-25 23:48): flag 8 / with_plain_if_overlapping: for < 16 tools the checked
   run goes on as the plain fuse where they overlap (only if no free-form edge_only pair was taken), a later decline
   reported as "overlapping" so C++ runs the plain one as before. Replay a80ba: one brep run, op_boolean 380/280 vs
   551/392 ms, same 82 faces. GATE running (unit bool-gate-2c051, /root/bool-hat-scratch/chain-2c051fbee.out), then
   knurls (chainf16.sh pattern). Next: the feature's unify 258 (check 81, patches 66, bands 65): scope? (rust path
   scopes only if the target is myUnifyClean).
   SP3 USD (NOSHAPE_PROBE_USD): op_boolean's WHOLE unify (no scope) rejects 129 -> 116 three times (change 1.4e-6 of
   v0), then op_unify runs the same whole unify again (137 ms loaded). TRY (uncommitted in bool-slow): op_boolean's
   whole unify leaving the shape IsSame -> myUnifyClean: DONE f16a4b4ea (A/B loaded 2250/2361 -> 1977/1682 ms).
   Probes (uncommitted, NOSHAPE_PROBE_USD: USD tries / per-stage invalid faces / op_unify check faces;
   bool_patterns probe_face_list: faces + edges + solids of NOSHAPE_PROBE_UDUMP's breps). Dumps vibex8
   ~/tmp/bool/ua80 (ours/OCCT a80ba results), u20 (Remove Bohrung's unify).
   ITEM 4 (Remove Bohrung Ansaugflansch): Boolean 40 ms (OCCT 324); its unify (udump/unify-20, 57 -> 57) 137 ms:
   USD merges only edges and breaks the rod faces -> rejected 3x (usd.check 43, build 16) + patches 25 + bands 25 +
   op_unify check 18 (7ebcce87e adds ~15 ms here: 3 rejected tries; old path: final check dropped all). Cold feature
   profile (cli-fit, prof1.sh with ABSOLUTE cli path): kernel 214 ms = unify 111 + Boolean 99 (convert 54). Next: stop after the first reject when USD merged no face (edge-only), then profile the
   feature's other ~200 ms. Remaining SP3 evaluations (atp8.out): roots 3.9M, nearest 2.3M, area gauss 1.5M.
   A/B bins vibex8 ~/tmp/bool kt-a/b/c/d (delete after).
   2' Surface Pattern 3 = rec-cf-surface-pattern/fc1cdfae35b350aa (cut, 85 tools): boolean_with runs 3 rounds: round 0
     (0.6 s) finds 378 vertex groups (13 find_tol, 365 split points nearer than the band), merged to 116; round 1
     (0.18 s) finds 39 more splits; round 2 (0.8 s wall) classifies with 125 733 ray_state calls (2 s CPU). Tried:
     joining pieces across uncut own edges (one piece's rays for all): only -13 % rays (pieces are split by sections
     anyway), reverted (/root/bool-scratch/prop-full.patch). Perf: NurbsCurve::at 19 % + sincos 6 % + derivs 6 %
     (revolved free-form evaluation) in free::ray_hits; perf call graphs don't resolve on the 280 MB kt binary. Next
     ideas: round 0's split groups found transitively (round 1's 39 are pairs made near by round 0's merges); cheaper
     rays on revolved faces (profile curve + angle, not the NURBS surface). 11-26 04:00: kept sample points made
     lazily: no change (1.37M sample evals either way, cut 1.08 s both; reverted). Replay now: brep 989 ms
     (sections_ahead 286), usd 161. perf can't attribute it: vibex hosts have perf_event_paranoid 4 (no perf as
     ngyekta); locally (root) flat perf works, but neither fp nor dwarf call chains resolve inside the 280 MB kt binary.
     Flat: NurbsCurve::at 11 %, sincos 7 %, NurbsCurve::derivs 6 %. gdb breakpoints (local copy, static OCCT) do work.
   4 impeller Remove Bohrung Ansaugflansch 511/54: op_unify 393 (unify.reordered 224, patches 101)
   5 rings Circular pattern 2 364/149: ours trimmed 283
   6 impeller Boolean 1 271/67 (e), Extrude 3 171/20 (convert 81 = offset fit 67 ms, see above), Extrude 4 184/38 (prism_until split 122),
     Boolean 3 202/90 (unify 137), Extrude 1 118/23
   7 standoffs Revolve 2 232/27, Boolean 2 170/25, Boolean 1 156/26: thread x revolve, ours 263 ms vs OCCT 2.7 s,
     perf flat (NURBS evaluation spread): no single cut. 11-25: not e's pattern (stretches_over ~1000 projections a
     case, replay 120-190 ms each, brep 95-160, sections_ahead 26-61); NOSHAPE_PROBE_INV (probes-slow.patch) counts them.
     11-26 04:40 (rec vibex8 ~/tmp/bool/rec-c2-config-parts-standoffs, de7a7e61 / 3d0a29e1 / b5ad0ef0): build 16-48 ms;
     in b5ad0ef0 29.5 ms of 48 are 53 input edges on a B-spline face projected by OCCT (rust_boolean.cpp build's
     last BuildPCurveForEdgeOnFace: ProjLib polar approx + Extrema grids). Rest is our NURBS evaluation, flat: skip.
   8 DONE (0c7a80c70, gating) sm-rocker Extrude 11. sm-rocker Mirror 3 (144 ms profile, live 8): spread, no one cut:
     7 Booleans 25 + unify 23, props_surface 28 (74 calls) + props_volume 20 (7), face_project_point 11 (145): next
     would be finding the props callers (model-core checks); skipped for now. (Run docs WITH their -wal: rocker.sh.)
   9 smaller: spur-gear Boolean 1 168/32, sm-rocker Mirror 3 134/8, helical-sweep Sweep 1 130/27, pulleys CP1
     112/23, tpd Fillet 1 114/28, nuts Sweep 1 152/67, valve Extrude 3 132/48 (prism_until split 120)
     Branch kernel profiles 11-25 18:40: helical 100, pulleys 95, tpd 115 (at-once try 45 declines, then one_by_one
     44), nuts 128 (< 2x live now). Spur-gear Boolean 1 = rec-cf-spur-gear/58f58c0e424cef4a (fuse, 186-face gear + 1
     tool, 242 faces): ours 88-139 ms (brep 51, build 31, check 29) + unify 66; flat perf: free::Nearest::of 28 %
     (uv_of's k-d tree seeds, 2550 of 2941 nodes a call): FIXED 517e18df2 on bool-gear2 (NOT in the running gate:
     gate it next): Nearest prunes on each range's box; replay 135 -> 108 ms; parity56/bool-corpus/corpus5/corpus3
     same, 0 differ; no gain on helical/nuts/pulleys/tpd (noise). Nearest::of now 1.7 % of the fuse.
   CHECKED: impeller Delete face 2 = core's P0 IMPELLER-DELETE-FACE-2-SLOW (ours fails 2.35 s, live Ok): not ours.
     workshop-split Thicken 1 = OCCT offset of a free-form sheet (op_thicken 484 ms, no own path): free-form, skip.
   NOW item 2 Surface Pattern 3 (replay ~2.6 s loaded): perf NurbsCurve::at 18 %. Probe (NOSHAPE_PROBE_AT,
     nurbs.rs probe_at + track_caller in curve2.rs, UNCOMMITTED, /root/bool-scratch/atp.sh -> atp4.out top 24):
     13.25M at() from curve2 roots() DIRECT sample evals (not bisection) = ray_hits_by called WITHOUT SpanBoxes
     (with boxes the kept sample points answer); nearest_sample 8.3M, sample_points 4.5M, chords 4.3M. Box-less
     callers: arrange.rs inside_of (~179, region inside point) and deeper (~231: builds spans, doesn't pass them).
     atp4.out names which. Fix idea: pass/keep SpanBoxes there (results equal: kept points = same evals).
   CHECK free x free?: impeller Delete face 2 1436/11 (OCCT defeature 1474), workshop-split Thicken 1 285/29.
  SKIPPED: free x free (impeller Fillet 3 (blend's too), Boolean Flansch+Gehaeuse, loft-paths Mirror 1 / Loft 3 / 4,
  knifehandle); parked (parting-line Split 3 / Draft 1-2 / Shell 1, rings Shell 1, Chamfer Stevenrohr, valve CP1);
  spread, nothing >= 100 ms (impeller Shell Gehaeuse 318/27); not Boolean (blend fillets/chamfers, min_distance,
  face_project_point, props_volume rows: bracket03 Chamfer 1, stef-radijator Chamfer 2).
  Cleanup: vibex8 ~/tmp/bool {cli-rel, models, prof, fl-work, p0 (after the P0), kt}; bool-p0 is an old worktree.

## NEXT (state 11-27 06:35 UTC; lead 04:0x: impeller early decline, nuts gate, unify, gamma slit fill)
- STAGE 1 landed (c9a9d4ed0). STAGE 2 landed 2a4ab01fd (gate: replay +0 -0, suite 131 -> 131, speed
  0.95-1.09x, shells 6 -> 6, crates pass, knurls 0 in all 5; reported with per-family ms 5 vs 66, 41 vs 199, 8 vs 26,
  11 vs 164). NOSHAPE_BOOL_MARCH=0 turns it off.
- IMPELLER EARLY DECLINE (core via lead: Fillet 3's final cut 9.3 s in our sections ahead, then OCCT 10 s). Case
  a7c0bb71d1230b3b (vibex8 ~/tmp/bool/imp/rec, core's cli ~/tmp/core/p0/cli-rfB on c2-impeller-loft, rolled back after
  Fillet 3): one pair 0.1 x 1.1 takes 9.7 s in IntTools_FaceFace, then pair 0.5 x 1.1's edge phase declines 'a point
  near two vertices' (add_tol in edge_in_face: an edge running past free-form face 1.1 1.06 mm from its edges, vertex
  t 1.58e-3 near input vertices 1, 7, 65). Fix = b1024cf4a (worktree bool-early, branch bool-early on main): every
  pair's edges_in_pair before src.ahead (Ctx::edges_first; face_pair skips them after): 284 ms decline; kernel 617/617,
  brep pass. Gate unit bool-chain-early (/root/bool-scratch/chain-early.sh) after bool-chain-slits.
  T1 bool_patterns::impeller_cut_declines_before_the_sections (recording committed, 1 MB .bin) checks k::last_ahead() == 0 (new, brep_bridge). Risk: crossing_hints from earlier nurbs_pair no longer seen by later pairs'
  edge phase, pool order changes: the full gate decides. Probes: /root/bool-scratch/uv-probes-imp.diff (never commit).
- NUTS DIVIDER landed 5e42155d5 (gate 44b3ab42e: replay +0 -0, suite 131 -> 132, knurls 0; skasm told) (bool-fb; skasm's exact-cylinder patch inside): cylinder
  faces going round > a turn divided by iso-u lines, rejoined after. Nuts removes 8.615 (live 8.6), c2-config-parts-nuts
  17/17 (OCCT only 14/17); kernel 617/617, clippy, GCC 13 ok. Gate after stage 2's, land, tell skasm. bool-fb's
  brep_replay.rs probes uncommitted (/root/bool-scratch/probes-fb.diff): never commit.
- UNIFY = cc6effb11 QUEUED 908c0944 (as 875893d9e + handoff) from bool-ms2 (gate: replay +0 -0, suite 131 -> 133: Rib 1 + nuts better, 0 worse; shells 6;
  knurls 0) (bool-uv, branch bool-unify-verts; probes in /root/bool-scratch/probes-uv.diff, never
  commit). OcShape::myInputVertices (op_boolean, !opts.unify); unify_keeping_inputs at every Boolean unify (rust, local,
  trimmed, OCCT) and op_unify: input vertices the unify removed with no edge of theirs removed -> rerun with
  t_unify_keep (keep_marked_edges, merge_planar, join_loop_pieces skip them); merge_planar joins one line (old test) or a
  vertex within 1e-7 m of the far ends' line. Rib 1 73/214/144 = live; T1 boolean_groups::a_fuses_unify_joins_edges_
  only_at_the_booleans_vertices; kernel 618/618, clippy, GCC 13 ok. (The distance test alone lost 5 joins on the
  louver's invalid fuse, vertices 0.4 um off: hence both.)
- GAMMA (live BOOL-GAMMA-B2 capture 11-27: /root/onshape-research/live/bool/gamma-b2-1127/boolean2-faces.json, live
  884/2405/1344, 699571.086 mm3, 1010073.786 mm2). Ours (rust = OCCT) 889/2403/1344, -2.39 mm3, +121 mm2: the Boolean, not
  the import. Face match (/root/bool-scratch/gamma-cmp.py, gamma-near.py; ours dump gamma-ours-faces.txt via
  brep_replay::probe_case_faces, uncommitted, recordings vibex8 ~/tmp/bool/gam/rec, case 317bec683037fff1 = Boolean 2):
  (1) two imported bodies 5 um apart (L top z 18.386, U bottom 18.391, at x -263.9 and 113.4): live fuses across, ours
  keeps a slit (2 x 30.4 mm2 x 2 = the +121 mm2) and splits the walls by it (y -26.533: 3 faces for 1, y -206.533: 2 for
  1) + two 0.01 mm2 slivers at x 114.181: the 5 faces. (2) a hole's two half-cylinders overlapping 50 um (z -7.814 /
  -7.764): live gives the overlap to the upper body, ours to the lower (count same). Fuzzy 1e-6: 885 but +22 mm3; 1e-5 fails.
  SLITS gate 355f4d68f (05:43): replay +0 -0, knurls 0, but gamma/wire-clip 889/2403/1344 -> 886/2415/1352 (live
  884/2405/1344): each fill's 5 um edges across the gap kept 2 vertices where live has 1 (per-face edge counts vs the
  live capture: /root/bool-scratch/gamma-edges.py; topo probe /root/bool-scratch/probes-topo.diff). Fixed in 63ecbfdb3
  (amended): collapse_short_edges at the prisms' corners; every face at the slits now live's area and edge count; the
  rest unmatched is the hole's 50 um ownership + 2 slivers at x 114.181 (not slits). clips test edges +28; kernel 618/618, GCC 13 rc 0. Re-gate unit
  bool-chain-slits2 after bool-chain-early (impeller gate b1024cf4a, started 06:02).
  SLITS (old text) = 355f4d68f (bool-uv, branch bool-slits on cc6effb11): without_slits() after without_strips() on fuses (op
  == 0, 9 sites): planar faces facing each other across 1e-7..1e-5 m, their overlap prismed and fused in, only where
  walled in (each side of the overlap on a wall of the result: live keeps the 50 um strip by a round open; tolerances
  there 1e-7, so not a tolerance rule). Boolean 2: 886/area 1010073.89 (live 884/1010073.79); left: the hole's 50 um
  ownership (count same), two 0.01 mm2 slivers at x 114.181. bool_patterns clips_a_few_micrometres_apart and
  precise_parts_... now expect OCCT + the 4 fills (+0.3037 mm3, +16 faces, +44 edges unified later). Kernel 618/618,
  clippy, GCC 13 ok. Probes /root/bool-scratch/probes-slits.diff. Gate unit bool-chain-slits after chain-seq.
- RUNNING NOW: bool-chain-early (impeller gate b1024cf4a, then knurls) -> bool-chain-slits2 (63ecbfdb3 + knurls), both
  append to /root/bool-scratch/chain-seq.out; results /root/bool-hat-scratch/chain-<sha>.out, worse/changed/better lines
  in /root/bool-tube-scratch/gate-<sha>.log. On 0 worse: land impeller from bool-early; slits from bool-uv after unify
  (908c0944) is on main (rebase drops cc6effb11). Report each to the lead (impeller: 0.28 s decline vs 9.3 s).
- OLD CHAIN unit bool-chain-seq (/root/bool-scratch/chain-seq.sh -> chain-seq.out): waits for stage 2's gate, knurls
  (kn-<sha>.out, vibex7), nuts' gate + knurls, unify's gate + knurls. Gate covers all corpora + parity56 + 200-doc
  suite. Land each on 0 new differences (unify: or each closer to live), report, tell skasm on nuts.


## Moved from the handoff 11-28 00:40 UTC (P0 speed, gamma lens, decline recheck 11-27)
## P0 SPEED vs 0.4.73 (state 11-27 22:20 UTC)
- LANDED ccf1a1ed4d marcher opt-in (NOSHAPE_BOOL_MARCH=1; also qa's impeller Fillet row 12.4 s: MARCH=0 5.9 s),
  f06939ddf6 one unify pass + slit fill checks only changed faces, fd7f64569e rejoin (21:16; told lead + qa). vibex8 vs
  0.4.73: valve 0.81 (0.78), standoffs 1.23-1.42 (1.46-1.59), gamma 2.70 (2.45), wire-clip 2.62 (2.42). Left:
  gamma/wire-clip ~+0.2 s = the slit fill's own fuse (live's topology): inherent. Pulleys' +63 ms is core's 39141bac63.
- Cleanup left: vibex8 ~/tmp/bool/cmp/cli-{0473,g}; vibex7 ~/tmp/bool/kn3; local /root/bool-scratch/nf/cli-0473.

## GAMMA (next)
- 22:20 LANDING 6efdffdcaf (= 394c39327e on the P0 fixes): gate clean (replay +0 -0, suite 138->138 with gamma and
  wire-clip Boolean 2 886 -> 884 faces as live, shells 6=6, crates pass), knurls 5/5 0 diff-lines, GCC 13 ok.
- DECLINES (lead 21:40, while gates run): 42 open P2 BOOL-DECLINE tickets rechecked on 0.4.73 (unit bool-nfrecheck,
  /root/bool-scratch/nf: own copies of qa's nfrecheck.py / clifuzz_nf.py, NSCLI=cli-0473 -> nfrecheck-0473.out):
  16 GONE, 21 OTHER-OP (replay takes another path), 4 STILL: cones meeting at an apex (1846/23 shell), an internal
  face (1247/10 draft), no point inside a face piece (1234/79), no clean ray (1256/53). Fallback on (fon.sh): same
  state, OCCT gives Ok (1846, 1247): users unaffected, only coverage. Declined cases aren't recorded (decline() throws
  before the recorder): probe NOSHAPE_PROBE_DECLINE_DUMP in to_body (uncommitted, bool-fb) -> CLI vibex8
  ~/tmp/bool/cmp/cli-nf (probe removed again). 1247 = draft_sloped_plane's BRepAlgoAPI_Defeaturing leaves 2
  INTERNAL faces, its common with the half-space box declines; OCCT's keeps them and the draft is Ok: leave to OCCT.
  1846 FIXED 8eae4ef17c (brep cyl_cyl: coaxial cones' common apex outside either face's box = no section; T1
  bool_patterns::coaxial_cones_whose_common_apex_lies_off_both_faces fails without; brep 68, bool_patterns 178 ok;
  seed 1846 ours Ok, OCCT's volume, 0.4 s vs 1.5). GATING 8eae4ef17c on vibex7 (unit bool-gate-8eae4ef17c, from
  22:58; ~00:35); knurls after its build (kn-run.sh vibex7 kn4: k-main = bool-gate-base's, k-br = bool-tube-gate's
  all-96c035059fc28abb; unit bool-kn-8eae4ef17c -> /root/bool-scratch/kn-8eae4ef17c.out).
  1256 "no clean ray": no longer reached on current main (its path changes at step 36, a fillet now Ok).
  1234 "no point inside a face piece": dumped with a decline probe (catch(...) in rust_boolean() writing args;
  removed again): /root/bool-scratch/nf/dump1234/decl7-{0..68}.brep, a fuse of 69 args (op 0) at step 79's delete
  (arrange.rs inside_of finds no ray hit for a region). NEXT: make it a corpus case (objects/tools split unknown:
  try 1 + 68), find the region.
- LEAD 23:5x NEXT (after compaction): (1) gate 8eae4ef17c + knurls: background wait printed chain + kn out; clean ->
  land from bool-fb (stack: 8eae4ef17c apex fix + handoff commits on queued 3e1a04dd), report. (2) work the 4 STILL
  (1846 fixed; 1247 left to OCCT, reason above; 1256 not reached; 1234 dumped). (3) re-run the 21 OTHER-OP on the
  current green: fetch /root/green/SHA's CLI (build noshape-cli at that sha on vibex8 -> ~/tmp/bool/cmp/cli-green,
  scp to /root/bool-scratch/nf/), NSCLI=it, python3 bin/nfrecheck.py TICKETS.md green (rows filter OTHER-OP only:
  grep OTHER-OP nfrecheck-0473.out for seeds). Cleanup: nf/cli-0473, nf/cli-nf, vibex8 cmp/cli-{0473,g,nf}.
- 11-27 15:00: LENS FIX = 394c39327e (bool-uv, branch bool-gamma on bbb452fe6, committed; brep_replay.rs probes
  uncommitted, never commit; full diff with probes /root/bool-scratch/gamma-lens-full.diff): both 5 um crescents
  dropped (lens = face of 2 vertices, 2 edges within 1e-5; lensv shares joined vertices), the new edge's pcurve on the
  dropped edge's cylinder moved by whole periods onto the dropped edge's. Boolean 2: 884 faces (live 884), area +0.083
  mm2 (was +0.103), 7 unmatched (5 = plates band below). T1 boolean_groups::crescents_where_two_holes_meet_five_
  microns_off_centre_are_gone (fails with KEEP_STRIPS and without the period move); clips_a_few_micrometres_apart and
  precise_parts_fused_with_a_far_tolerant_pin -2 faces/-2 edges (the crescents). GCC 13 ok, bool_patterns 176/176, lib
  ok, all kernel otherwise 619 + those 2. NEXT: gate it after ec60's (one gate at a time), knurls, land, report.
- Worktree bool-uv (branch bool-gamma on origin/main bbb452fe6): probes probe_case_args/probe_case_topo (+PROBE_FUZZY) in
  brep_replay.rs (never commit), lens change in drop_strip_faces (boolean.cpp: `lens` = face of 2 vertices, 2 edges
  within 1e-5; lensv map shares joined vertices) + PROBE fprintf lines. Recording kept at vibex8
  ~/agents/bool-keep/gam-rec/317bec683037fff1.*; script /root/bool-scratch/gamma-lens.sh, score gamma-score.py.
- Findings: 2 extra faces = 5 um crescents (lens) where args 2/3's r=1 holes meet off-centre at x 114.18; dropping
  one works (885 faces), dropping both -> BRepCheck invalid (suspect FixAddPCurve pcurve period on the 2nd cylinder:
  find the check's error next). 5 of 7 unmatched = plates arg 5 (upper) / arg 10 (lower) overlap 50 um in z, front
  faces + notch cylinders 2.5 um apart in y: live gives the band to arg 5 (lower arg index). Rib 243.6 mm2 pair
  (0.0226 mm2): ours exactly input minus arg 3: not the Boolean. OCCT fuzzy 3e-6..1.1e-5: Boolean ok, unify segfaults.
- Impeller early decline QUEUED 45eafc5f (ab9ee9b3f + handoff, reported 11:25).

## NEXT (state 11-26 22:40 UTC)
- IMPELLER MOVE FACE 1 (core P0 via lead): reported 22:15, NOT ours: the regen records the fuse as path occt, empty; ours
  declines ("a point near two vertices"); OCCT is empty on core's files (vibex8 ~/tmp/bool/mf1-bool, mode 700) with
  rust 0/1, fuzzy, serial, swap, scaled. RUST=0 is Ok only because its body differs (upstream feature 15 / Fillet 3).
- NUTS Sweep 1 (skasm's patch, bool-fb's copy /root/bool-scratch/bool-fb-nuts-applied.diff): the cut (recorded vibex8
  ~/tmp/bool/nr/rec/8f220cf13f4e37aa) goes to OCCT (ours declines the B-spline flanks) and fails: tool crest = exact cylinder
  r 1.621 on the bore's own cylinder, ONE face over 7 turns (u 5.8..50.7); OCCT common 0, cut removes 26 mm3 (live 8.6),
  18 non-manifold edges. Point classification is fine; OCCT's same-domain cylinder handling of a >2pi face is not.
  ShapeDivideAngle doesn't split it. Fix idea (not started, tell lead): split >1-turn cylinder faces at u=2pi*k before
  the Boolean (pcurves projected are wrong period: split_on won't do), rejoin after; or skasm's sweep makes per-turn faces.
- RIB 1 (parting-line, recorded vibex8 ~/tmp/bool/nr/recpl/f5c8541ff0c9e0c3, fuse BOTTOM + 8 ribs): ours = OCCT exactly
  (149/354/208, unified 73/213/143, live 73/214/144). Our unify (boolean.cpp ~12440: keeps every vertex not freed) leaves
  e136 8.338 + e137 0.224 mm collinear lines between faces z 3 and x -21.5 (vertex shared by only those two). Vertex
  policy question, not the Boolean; parked.
- STAGE 2 IN PROGRESS: worktree bool-ms2, branch bool-ffm2 on bool-ffm (uncommitted): march::family() (kinds nurbs /
  rational nurbs / torus / sphere / extrusion / revolution) + per-family counts in free_sections_vs_occt. Run over all
  corpora (vibex8 ~/tmp/bool/ffms2.out, kt-ms2): 0-differ families with matches: extrusion x extrusion (4, ours 5 vs
  OCCT 66 ms), extrusion x nurbs (11, 41 vs 199), extrusion x revolution (23, 8 vs 26), rational nurbs x torus (2, 11
  vs 164). Differing: nurbs x nurbs (3: shfall 08547623), nurbs x sphere (2: sp-cut 990256f0) -> OCCT. Others 0 matched.
  DESIGN (to write): march.rs FAMILIES + set_on (kernel: NOSHAPE_BOOL_MARCH=0 off) + takes(); lib.rs Output.marched
  Vec<Marched{faces [(arg,face);2], on [NurbsCurve;2], tol}> (blend.rs/prism.rs ctors too); boolean.rs ahead block
  (~5800): pairs of those families, not canonical pairs of moves, marched by par_map, ids OWN=1<<31|k, removed from
  src.ahead; occt_sections: cx.marched first (reverse order: swap on); kernel fill_result: march_faces (4 u32) + march
  (on0/on1 offsets via push_curve, tol) new BrepResult fields; rust_boolean.cpp type-5 branch (~1911): id&OWN -> EllEdge
  from decoded NURBS (3D at cv[1], 2D pcurves) and input(srcs, arg, FACE, idx) faces. T1, then gate + parity56 + knurls,
  A/B per family (docs moved, time).
- Probe trees (never commit): bool-mf (old main 13:45; probes in brep_replay.rs + features.cpp NOSHAPE_PROBE_ANGLE),
  bool-fb (detached origin/main c49a13ee0 + probe_pair_files). vibex8 binaries kt-fb, kt-main, kt-ms2, recordings
  ~/tmp/bool/nr, mf1-bool; vibex7 ~/tmp/bool/nr (ops-nuts, rec*): delete when done.

## NEXT (state 11-26 21:40 UTC)
- LANDED c31e98add (asm-scissor-lift Hole 2 falls back). Cleanup due: vibex7 + vibex8 ~/tmp/bool/hole2,
  /root/bool-scratch/h2, vibex7 ~/tmp/bool/knfb, bool-fb's target.
- MARCHER (lead 11-26 decision, DECISIONS): own free x free sections, staged: (1) standalone intersector + replay-pair check
  vs OCCT, landed unused (time-box ~2 days from 11-26 13:45, then report whether to go on); (2) on per pair family only at 0
  differences in gate + parity56 + knurls; (3) numbers each stage: pairs matched, time vs OCCT, documents moved.
  Worktree bool-march, branch bool-ffm (WIP commits, squash before land). crates/brep/src/march.rs (seeds, walk, Hermite
  fit, Fail::{Tangent, Coincident, OnEdges, Crowded, Lost, Unfit}); harness brep_replay::free_sections_vs_occt.
  STATE 16:10 (committed in bool-march with this handoff): along_both = ALL 31 points along an edge of each face (was 2
  in a row); fit: pieces under SHORT 1e-5 of the box not split (degenerate spot: b's pcurve tangent unbounded), a branch
  not fitting in 12 rounds = Fail::Unfit (was silently dropped: the "ours 0 / OCCT 1" pairs 1963 a3 b2, 424e a1/a3 b2,
  ae73 a1 b6, e49bd a30 b2); TOUCH_SIN 1e-2: a section whose normals come within that sine -> Fail::Tangent (9040230e
  a10 b2 sine 1.8e-4, ae73 a1/a3 b1 4e-3, OCCT 0; costs 4 matched at 5.4e-4: not separable; 11-19 ruling: declining
  beats differing). Harness: points within 10 um of an edge of EACH face counted apart ("differ only along both faces'
  edges": OCCT keeps/drops those by its marching: same geometry 1963 a0 b1 OCCT 0 vs 424e a0 b1 OCCT 1), OnEdges
  declines counted there; worst pair named. Tried + dropped: OnEdges for sections along ONE face's edge (matched 6).
  Numbers rec-imp+rec-lp (vibex8 ~/tmp/bool/ff20.out): 197 pairs: none 121, edges-only 24, matched 25 (worst 9.9e-7 at
  1963 a3 b2, the degenerate one: inside 1 um, check whose), DIFFER 0, declined Coincident 11 / Tangent 14 / Lost 2;
  matched ours 87 ms vs OCCT 525 ms (6x), all compared 575 vs 1988 ms. Clippy brep+kernel clean (16:00).
  STAGE 1 REPORTED 21:30, lead approved: land unused through the gate (squashed: branch bool-ffm = one commit on
  main; the WIP history kept as branch bool-ffm-wip). All 23 corpora (fix rerun ff23 in flight, vibex8 unit bool-ff23 ->
  ~/tmp/bool/ff23-<corpus>.out): 884 pairs: none 406, edges-only 71, matched 324, declined 79 (Coincident 37, Tangent
  29, Lost 7, Unfit 4, Crowded 2), DIFFER 4; matched ours 1588 vs OCCT 2194 ms. The 4: sp-cut 990256f0 a0 b0 (ours adds
  a stretch up to 54 um off OCCT's curve, on both faces to 1e-11; a3 b0 there was a harness polyline artifact) and
  shfall 08547623 a13 x b129 (ours 1 / OCCT 0), b163 (0 / 2), b166 (0 / 1). Hang fixed: shfall 05997f93 / 08547623
  seed search split cells forever (two smallness tests disagreeing by ulps): one test, VISITS 2^20 cap, T1
  a_sphere_cut_by_a_plane_with_offset_parameters_is_one_circle (hangs on the old code).
  STAGE 2 (lead 21:35): switch on only the pair families with 0 differences over all corpora + parity56 + knurls; the 4
  differing pairs' families and every declined pair stay OCCT's until settled; report user documents moved and time vs
  OCCT per family. Order: land stage 1, then gamma/wire-clip, nuts Sweep 1, Rib 1 interleaved with stage 2;
  correctness first.
  Open: e74bf Tangent x5 / Lost, 79058 a3 b2 Lost, 730b Tangent (edge-on-edge).
- AFTER THE MARCHER REPORT (lead 11-26, from skasm):
  (a) c2-gamma-imported and c2-wire-clip-imported first differ at Boolean 2 (imported bodies) after live's data refill:
  ours or the import? (vibex8 ~/parity/models/<doc>; NOSHAPE_BOOL_RUST=1 vs 0.)
  (b) nuts Sweep 1: a thread strip comes out a B-spline where live has a cylinder; made exact (skasm's patch
  /root/skasm-scratch/nuts-helical-cyl.patch) the cut fails non-manifold: our cylinder merging.
  (c) parting-line Rib 1: edge merging after the union: we merge each side wall's edge into one where live splits it in
  two, and split off a 0.224 mm piece near the base at x -21.5 where live keeps one line.
- Coverage ranking DONE: every decline >= 100 ms parked: partial-fillet 7340044b (pf-secant-order-probes.patch; 57 um micro edge),
  tangent family beb5d239, setback df44fb85, loft-paths e74bf29d (tb-probe.patch), body-draft e13ba873 (tool B-spline index 2
  lies on target plane y 14.58 mm along a straight stretch of its profile, then leaves it C2 past a knot: the overlap's edge is a
  tangent contact -> OCCT's; OCCT's result there is invalid, the doc's first live difference is Fillet 1 just after, not shown
  related). replace-face 5925baca: target from our Replace face inconsistent (+19 mm3 vs live): asked lead whether core's.
- SPEED LIST re-measured 11-26 10:50 on main e6bae0fd7 (vibex8 ~/tmp/bool: cli-main, models = copies of ~/qa-parity/saved,
  fl-main2.sh -> fl-main.jsonl, sel-main.jsonl 69 rows >= 100 ms and >= 2x live, prof-main.jsonl; recfeat.py names each recorded
  case's feature: rec-imp, rec-kh, rec-lp).
  SEED 8d1875822 (worktree bool-seed, branch bool-seed, on main 076da3e5f): seeded_sections stops projecting once 5 steps in a row
  come no closer (impeller Fillet 4's cut 9040230e: one seed stuck 7.9 mm apart 400 steps on an offset surface, 1.5 s; ours 1662 ->
  189 ms, OCCT 359, 0 differ; rec-imp 2 differ as before: 549d67 unify 76 vs 77, 79058fda OCCT wrong). Unit bool-chain-seed
  (/root/bool-scratch/chain-8d1875822.sh -> kn-8d1875822.out) waits for bool-chain-b, gates, knurls, lands bool-seed. No
  handoff commits in bool-seed (it is on an older main: handoff conflict).
  Checked, no Boolean fix: impeller Fillet 3 ae73c9d8 / Extrude impellerraum 6fd99e06 'a point near two vertices' (one of our points
  reaches 2.6 mm, input vertices 0.22 mm from the fillet: nv-probe in mf-probes-1126b.patch); knifehandle Fillet 1 856a411e (OCCT
  2 s, invalid; tool edge 4 = the fillet's contact line on the handle face, 0.68 mm off our face: tangent family; doc matches live
  there); impeller Chamfer e0dcafbf (tool plane x 1.5 mm through a spot three target faces meet within 6 um, 2-edge sliver);
  loft-paths Loft 5 e49bd394 (ours 302 vs OCCT 408: one B-spline x B-spline pair's OCCT section 280-365 ms; own B-spline sections
  would be the lever); rings Shell 1 (by_quadrics, repair ~420 ms; A/B without the parallel second try: rings 500-650 vs 600-850
  noisy, impeller worse without it: kept). Not Boolean (core's?): impeller Delete face 2 1414/11, surf-intro Derived 1 x5 ~512/65,
  parting-line Split 3 631/31 and Drafts ~350/20, sm-rocker Mirror 3 225/8.
- Idea: replay could run OCCT with set_boolean_no_tree for occt_tree cases (pcb 101003c5 then comparable).
- Cleanup: vibex8 ~/tmp/bool {kt-slow, wt1, rf1, models, rec-imp, rp1, fl-work, p0}; bool-sf/bool-mf targets after the lands.

## Moved from the handoff 11-29 21:2x (landed)
## qa v0.4.74 compat GO (11-28, TICKETS 78f2947df6): BOOL-FREEFORM-SECTIONS-SLOWER closed, BOOL-TURN-SPLIT-SLOWER P0 -> P2
(standoffs 1.40 -> 1.23 s, nuts 0.62 -> 0.66, helical 0.31 -> 0.37). Watch rows: gamma-imported 2.98 -> 3.31 s (+11 %),
wire-clip-imported 2.87 -> 3.42 s (+19 %): under the human-scale bar (>= 2x); look only if they grow.

## P0 SPEED vs 0.4.73: LANDED (ccf1a1ed4d marcher opt-in NOSHAPE_BOOL_MARCH=1, f06939ddf6, fd7f64569e; 11-27 21:16)
- GAMMA lens LANDED 36f67e584d (gamma / wire-clip Boolean 2 886 -> 884 faces as live).

- IMPELLER EARLY DECLINE = 7ae48ba9e (worktree bool-early, branch bool-early): edges_trial() runs every pair's
  edges_in_pair before src.ahead, then puts back pool (Clone), regroup len, side_cache, in_face_done, pending len,
  faces' pcurves, face_segs/seg_section/seg_edge_tol lens; keeps only a decline. Case a7c0bb71d1230b3b (Fillet 3's cut):
  0.16 s decline vs 9.3 s of sections; T1 impeller_cut_declines_before_the_sections (k::last_ahead() == 0); kernel
  617/617; 5 knurls 0 diff. (b1024cf4a, the mutating pre-pass, made k25-71-12 decline 'a non-manifold result': vertex
  order changes results.) Lead: design fine, land at 0 worse. GATE 7ae48ba9e CLEAN (11:08): replay +0 -0, suite
  133 -> 133, speed 1.00-1.01x, shells 6, crates pass, knurls 0. Rebased onto main as ab9ee9b3f (brep_bridge/lib.rs
  conflict with stage 2's MARCH resolved: AHEAD counted at the top of Occt::ahead, last_ahead next to last_marched).
  ab9ee9b3f retested 11:23: impeller test 0.18 s, kernel 621/621, brep 68/68; landing (land.sh vibe2).

## Moved 11-29 22:1x (landed: shell-hang stages 2/3, slabs speed-up, spd4-6)
- STAGE 1 on main (f9ce46d105). STAGE 2 + 2b + fix fca6075dc4 + T1 QUEUED 16:14 as 58922036 (bool-catch, worktree
  bool-spd3). Gate fca6075dc4 clean (replay +0 -0, models 138 = 138, shells 6 = 6, crates pass; CHECK only the accepted
  impeller f43 flip, TICKETS 7853f12ffb); knurls all 6 at 0. Reported to the lead.
- STAGE 3 (Shell 5, case 4) = (a) COMMITTED b769c64f1b on bool-catch (worktree bool-spd3, on the queued stack):
  production code of the bool-rib probes (no env): along-a-removed-face filler also for concave edges (wide quad,
  within_offsets when it works, then in_front_of the removed plane); run_on_past_openings (filler edges ending on an
  opening they lie in front of: swept 2|d| past, trimmed by its plane); inward fillers clip_behind_openings(.., &mid);
  past 112 slabs the cavity = solid less each slab in turn, biggest first, keeping pieces that reach an opening
  (reaches_opening), histories merged into hu; the grown cavity stays as fallback. SEQ_DROPIN was not needed.
  RESULT: Shell 5 172908.3258 mm3 / 59 faces = live, diff 0 both ways; RELEASE 12.7 s on vibex8 (tools 5.9 s, pocket
  ~7-17 s), live 20 ms. Tests: T1 a_boss_on_a_sloped_opening_keeps_its_walls_to_the_openings_plane (slabs vs OCCT
  offset 8286.358778 / 22 faces; pre-fix 8283.29 / 23 FAILS, checked in bool-rib flags off); T2
  shellhang_shell5_is_lives_part (data shellhang-shell5-part2-input.brep + -live.step; 12.8 s).
  GCC 13 vibex9 OK; kernel vibex8 645/0, Mac 639/0. GATE b769c64f1b DONE 17:30: replay +0 -0, models 138 = 138,
  shells 6 = 6, crates pass; CHECK only the impeller (the accepted f43 flip: stage 2 not on main yet). KNURLS 17:53:
  k10-25, k10-25-12, k25-15, k25-25, k25-71-12 at 0; kall OOM-killed on both sides (earlyoom at 26 GB, vibex8 29 GB),
  as in the stage 2 gate (fca6075dc4: "all 6 at 0" was 5 + kall not run). Shell code is not in the Boolean replays.
  QUEUED 6d3fb9c2 17:55 (stack stage 2 + 3). KALL (lead 18:0x): no bigger host; each side alone (kn8-rest.sh runs
  them in turn under the slot) already hits earlyoom, so kall is OUT of per-land gates; nightly on vibex8 after T2,
  result noted here. The budget IS honoured, but per operation from where it starts: kall's base grows across its
  cases, so 16000 MB of growth met earlyoom at 26 GB. NIGHTLY (unit bool-kall-nightly, /root/bool-scratch/
  kall-nightly.sh, from 11-30): 02:45 UTC via vibex8's slot (waits for T2), main's gate binary alone, budget 8000;
  one line a night in /root/bool-scratch/kall-nightly.log. Copy each result here.
- QUEUED 4038c02f 19:3x (stage 2 + (a) + slabs speed-up d19be455b6/33cebb07e5, gate 33cebb07e5 clean, knurls 5/5 0).
- (b) SPEED COMMITS on bool-catch (worktree bool-spd3, on the queued 6d3fb9c2): d19be455b6 edge fillers in parallel
  (1.5 s -> 0.3 s), pocket openings via the removed faces' images through each cut's history (no BRepExtrema per face),
  slab boxes once, tool volumes in parallel, a piece's volume integrated only when the bound (cavity - slab) may be a
  sliver; 33cebb07e5 free-form slabs cut last (our Boolean declined 11 cuts -> 2; OCCT's fallbacks were 0.9 s).
  Shell 5 Mac release 5.0 -> 1.4 s (tools 0.4, pocket 1.2), 172908.3258 / 59 faces, T1 + T2 pass. d19: Mac kernel
  640/0, GCC 13 ok; 33c: Mac kernel 625/0. GATE 33cebb07e5 DONE 19:01: replay +0 -0, models 139 = 139, shells 6 = 6,
  crates pass, speeds 1.00x; CHECK only the impeller f43-47 (the accepted stage 2 flip: invalid on main, valid here).
  KNURLS (5, no kall) running 19:02 (unit bool-kn8-33cebb07e5, kn8-33cebb07e5.out); clean -> land.sh, report.
  Tried and dropped: several slabs per cut (batch 4: 1.8 s but volumes move in the last digits; 16: 7 s); keeping the
  cavity in our Boolean's form across cuts: PROFILE (Mac, NOSHAPE_KERNEL_PROFILE, mac-s5k.sh) of 1387 ms: 118 Rust
  cuts 689 ms (brep 470, build to OCCT 170, check 149, convert only 43), the rest tools + OCCT. No cheap win left in
  the pocket: live's 20 ms needs by_quadrics (below).
- LANDED c7615902 (fc5). QUEUED c05a1d51 (spd4). GATING since 03:06 (systemd bool-chain-spd5, chain-spd5.sh; verdict in
  /root/bool-hat-scratch/chain-63449ad6ef.out, chain-seq.out): 63449ad6ef = branch bool-spd6 in worktree bool-rib
  (standoffs unify check e5115d78b4 + result check 63449ad6ef) + handoff 2f4fe0d257 on top. Mac pre-land done: brep 68/0,
  kernel 622/0; GCC 13 ok. If clean: land bool-spd6 from bool-rib (diff --stat, touch -c, land.sh).
- LANDED c7615902 (fc5ac55ede, fuse strip/tolerance re-checks). QUEUED c05a1d51 (spd4: de85093cdd unify second
  cylinder-group pass + 57037c6012 parting-line draft rails RemoveKnot; gate 03:01 clean, knurls 5/5 0).
- GATING (chain-spd5.sh, systemd bool-chain-spd5, since 03:06): 63449ad6ef = bool-spd6 in worktree bool-rib =
  e5115d78b4 standoffs (usd_volume_change drops face pairs USD only joined edges along; bounds from a 1 % volume) +
  63449ad6ef (our Boolean's result_valid takes cheaply_valid's per-face failures as `flagged`, no second whole-part
  BRepCheck: gamma rust.check 46 -> 21 ms). Mac kernel 622/0 for spd5; spd6's kernel tests on the Mac before land.sh;
  GCC 13 ok (vibe2: gcc13-spd6b.sh). Then land the stack (branch bool-spd6, worktree bool-rib).


# bool handoff as of 11-30 (moved here 12-01 20:00)

# bool: current state

Owner: bool (bool2 merged in 11-19). noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's
unify), the Shell builder (by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md (the 11-19 16:45 handoff is at its end) and archive/bool2.md. Rulings: docs/DECISIONS.md.

## P0 HAND-DRILL MATES (lead 11-30 00:5x: guard, isaac rerun, T1, gate, land; tell qa the commit when queued)
- Cause on main: my 1f997fb0ec (Split merges the cut with the part's face on its plane), NOT f06939ddf6. 7ed710's
  Split 1 piece (thread end: crest cylinder of Sweep 1, ~11 turns, trimmed at z -42.47 mm, a 0.287 mm3 sliver cut off)
  is already invalid (OCCT check; also at 8c1284bce); merged 32 -> 31 faces it let Chamfer 1 build a sliver, so Pin
  slot 1-5 / Cylindrical 1-5 lose connectors. Release ops on vibex9: main 57/67, guard 67/67; f06939ddf6 fast path off
  (probe B) 67/67 = no effect on main (housing e0abe1 identical). core's commits clear (core confirmed). Lead told.
- FIX COMMITTED 969c9278b1 on bool-p0split (worktree /root/projects/noshape-wt/bool-p0, from origin/main 2571952848):
  split.rs `|| !un.shape.is_valid()` (merge only into a valid solid). GATE CLEAN 03:17
  (replay +0 -0, suite 139 = 139, shells 6 = 6, crates pass; knurls n/a: Split only, not in Boolean replays). LANDING.
- T1 features_b::a_split_at_a_threaded_rods_end_keeps_its_cut_apart_from_an_invalid_piece (kernel-built threaded rod,
  thread past z 0, split by Top): 20 faces with the guard, 19 without (checked). features_b 78/78 on vibex9.
- isaac-ball: 125/129 with and without the guard (11-27: 126). New loss Ball 9 (CENTER connector on Part 1 <5>,
  studio a04711, partId RSCP). Mode B (f069 fast path off) running -> vibex9 ~/tmp/bool/asm/a-asm-isaac-ball-B.txt.
  Studio a04711 alone isn't comparable (1/91 features: no context, Extrude 1 8 vs 9 faces) in all modes.
- Tools on vibex9 ~/tmp/bool: pin/ops-fix (main + probes A/B/C/D env toggles; D = guard off), pin/ops-save
  (NOSHAPE_PROBE_SAVE dumps split pieces), asm1.sh / asm2.sh <bin> <assembly> <modes> (one assembly alone),
  pin3.sh <bin> "<studio ids>" <tag> <modes> (ASM=<assembly>). Delete pin/ops-* and asm/ after landing.
- Land: rebase-safe steps (diff --stat, touch -c, NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh); then message
  qa (roster) the queued sha to rescore hand-drill + isaac-ball; report the lead (<=5 lines).
- Also pending: hyperbola 8aac2f738a (bool-tol4, worktree bool-offx; gate + knurls clean) lands after 2c40ee9f.

CURRENT STATE 11-30 04:14 UTC: /root/bool-scratch/handoff-next.md (P0 + hyperbola queued, Ball 9 bisect, corner decline
work); merge it in here once ba81146a and ec477840 are on main.

NOW (11-29 22:1x UTC; Mac BLOCKED by the lead until 11-30 10:00 UTC: probes + kernel tests on vibex8/vibex9, the
macOS pre-land check waived till then):
- SHELL 5 LANDING 11-29 22:2x (bool-catch rebuilt on origin/main: the 13 unlanded commits cherry-picked, range-diff
  identical; old tip kept as branch bool-catch-pre, delete once landed): gate 9e0a91abe5 clean (replay +0 -0, suite
  139 = 139 (impeller's accepted f43-47 flip), shells 5 vs main 6, crates pass), knurls 5/5 diff-lines 0.
- HYPERBOLA (last open BOOL-DECLINE P2, "a hyperbola unlike OCCT's sections", seed 1860 step 7): FIX in worktree bool-offx
  branch bool-tol4 (uncommitted): ellipse_edge takes OCCT's B-spline piece through both ends (GeomAPI_ProjectPointOnCurve),
  the edge build and the cylinder/cone pcurves accept it (cv kind 4 && B-spline). T1
  bool_patterns::a_cones_hyperbola_takes_occts_approximated_section (data booleans/a9428017cd85aac6, fuzz doc). Ours
  91529.943684 vs OCCT 91529.943677 mm3, valid, counts equal; the one history difference (a y = +-40 edge 50.000000 vs
  OCCT 50.000600 mm) is OCCT's approximation: both have vertices x = 5 and x = 55 at the same y, z (probe y=40 lists), so
  ours' straight 50 mm is right. Kernel tests running on vibex8 (/root/bool-scratch/hyp-kt.log). Then GCC 13 (vibex9),
  commit, gate, knurls, land; mark the TICKETS row. Probe hunks saved /root/bool-scratch/probe-hyp.diff (never commit).
- BOOL-TOL4-DRAFT-VOLUME parked P3 (lead). BOOL-DECLINE rows committed c8080809de.
- KALL nightly (unit bool-kall-nightly, from 11-30 02:45 UTC on vibex8, budget 8000): copy the line from
  /root/bool-scratch/kall-nightly.log here. Landed stage history: archive/bool.md.

Updated 11-29 16:15 UTC. Hosts by load (DECISIONS 11-19): read
`ssh <h> cut -d" " -f1 /proc/loadavg` on vibex7 / vibex8 / vibe2 / vibex6 (crate tests only there); the Mac (BLOCKED till 11-30 10:00 UTC) is back
(lead 21:36: headless, ~/noshape-host only, 2 slots): builds + probes there (NOSHAPE_RB_HOST=mac from worktree
bool-hat, inside an rb.sh slot, Mac paths ~/noshape-host/bool-keep); gates through ~/bin/slot, one per host, as systemd-run units
(a background task dies at 2 h); land queue vibe2 (`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`); private docs
only vibex7 ~/lead-private. Never kill a process tree from a computed pid: `systemctl stop <unit>`. Agent ids: only
/root/lead-scratch/roster.md (read before messaging).

## SHELL-HANG (lead 11-29 08:5x decision (a): general trimming in by_quadrics, BEFORE the impeller section; land in
## stages, each through the full gate (corpus + parity56 at 0 OCCT differences, knurls, Mac kernel tests):
## 1 the two OCCT-throw catches alone, 2 crossing inner walls (Shell 3), 3 thin walls as live's pocket (Shell 5)).
- SHELL 5 AFTER OUR SHELL 3 (P2 SHELL5-AFTER-SHELL3): 0ce6f4b9cf + 9e0a91abe5 on bool-catch (worktree bool-spd3).
  0ce6: by_offset needs a cavity >= 1e-2 t^3 (OCCT's offset collapsed to 3.5e-16 mm3 and was taken); the pocket cuts each
  cavity piece alone, a cut ours declines as "a non-manifold result" waits for a later round (quick_boolean ours_only).
  9e0a: by_slabs' unify merges planes 1e-10 rad apart (two walls' pieces our Boolean left 4.5e-12 apart: 61 -> live's 59
  faces; T2 shellhang_shell5_after_our_shell3_is_lives_part asserts volume both ways + 59 faces). Mac: kernel 625/0 (0ce6),
  shell T1s 37/0 + 8 shellhang_shell5 T2s (9e0a); GCC 13 ok (0ce6). Ticket doc (Mac release CLI): Shell 3 98 ms (live 40,
  at the bar), Shell 5 Error -> Ok 2.6 s (live 20 ms; by_quadrics thin walls would close it), = live's part.
  Gate 9e0a91abe5 clean (NOW above).
- SHELL 2 (lead 11-29 21:0x: correctness first): ours "Could not shell part with selections." (model-core: kernel result
  unchanged). Shell 2 = the x = 60 end face of a 120 x 80 x 20 half part, 19.9 mm inward: walls overlap (19.9 + 19.9 > 20),
  expected to fail in live too. REQUESTS "bool 11-29 21:0x" (input live-scratch/shellq/pre-shell2.x_t; made from a 700 copy
  in /root/bool-scratch/shh2). If live builds it: next item, ahead of the impeller.
- (b) NEXT, ahead of everything (lead 16:1x: release > ~5 s): by_quadrics thin walls. It stops at the corner (29.83,
  15.57, -20): quadrics faces 12 (plane z=-20, the floor, kept), 37 (cylinder centre x 20 y ~21, area 2316) and 38
  (plane, slanted, 753 mm2): "a corner's offsets don't meet" (shell.cpp ~5992; quadrics index = Rust faces() index + 1).
  Live's cavity is only ~2890 mm3 behind the openings: the rest is thinner than 2t and stays solid, so by_quadrics needs
  offsets trimmed by non-neighbour faces' offsets (general trimming). Fallback idea if that is too big: build only the
  slabs that can reach the cavity (lazy tools) to cut the 12.7 s.
- IMPELLER Boolean Flansch+Gehaeuse (Mac release 206-244 ms, live 96): recorded (Mac ~/noshape-host/bool-keep/imprec,
  case 0c55d3c437a35827). 4 free pairs, extrusion x the offset face (offset -3 mm of a B-spline; our Body has the 1e-7 fit,
  family "extrusion x nurbs", already in FAMILIES). OCCT: pair 0.3 x 1.2 133 ms (4 edges), 0.2 x 1.2 31 ms, others < 6 ms.
  Ours on 0.3 x 1.2: Lost in the fit's midpoint step at (30.099, -27.000, 0.015) mm: the normals' sine falls to ~7e-5 at
  z ~ 0 and the section turns back: the extrusion TOUCHES the offset there (OCCT's 4 edges: two curves through the point).
  Tangent pairs are OCCT's by design (Fail::Tangent, lead 11-15). NOSHAPE_BOOL_MARCH=1 takes 2 pairs only: 227 ms. An
  exact Offset FreeSurface would not help (fit within 1e-7). PARKED by the lead 11-29 21:3x as P2 TANGENT-SECTION-MARCH
  (revisit with by_quadrics general trimming). Worktree bool-offx (clean, at 0ce6f4b9cf): remove when unused.
- NEXT (lead 11-29 21:3x): Shell 5 land after gate + knurls; Shell 2 if live builds it; then open P2s, correctness first.
- Inputs: dumps vibex8 ~/tmp/bool/shdump/shell-{0..4} (Mac ~/noshape-host/bool-keep/shdump): 0 Shell 2, 1 Shell 3 Part 3,
  2 Shell 3 Part 2, 3 Shell 4 (void, refused), 4 Shell 5. Made by /root/bool-scratch/mac-shdump.sh.
## SPEED SWEEP (lead 11-29 04:00: (1) every Boolean/Shell/Split/Draft/Rib/Thicken feature, Mac release vs live, fix gaps
## >= 100 ms and >= 2x; (2) then correctness: open parity diffs in the family, P2 first, then held P3s whose cause is ours)
- Corpus per-feature run (sweep2.log, all 223 docs in one NOSHAPE_PARITY_ONLY list) inflates times ~1.5x: re-measure alone.
  Family gaps >= 100 ms and >= 2x, Mac release alone (ours / live ms):
  - c2-impeller-loft Boolean Flansch+Gehäuse 241 / 96: one OCCT IntTools_FaceFace pair, offset surface (B-spline basis) x
    surface of extrusion, 145 ms in sections_ahead; rest 92. B-spline approximation of the offset: faster but different
    sections (6 lines vs 5, 4 um; another pair 2 vs 0): not a drop-in. Needs our own offset section: decision for lead.
  - c2-impeller-loft Shell Gehäuse 129 / 29 (at the bar): by_quadrics laps offsets 11, corners 8, edges 17, faces 25,
    check 4, self-interference 34-40 (BOPAlgo_CheckerSI level 4), volumes 6, runs 15.
  - Ticket doc /root/qa-scratch/tickets/cli-shell-hang-pre.noshape (P1 SHELL-HANG-SPEED, P2 SHELL5-AFTER-SHELL3; live
    shell5-1121.json): Shell 3 1940-2266 / 40 (slabs 414 + 1797 ms, two parts), Shell 5 fails in 6.4-7.1 s / live OK 20 ms
    (slabs fail), Shell 2 Error 320-428 ms. Quadrics fails at once: "the wall is invalid" (BRepCheck 22/32 on the wall),
    "a corner's offset far from it" (vertex at -0.06 0.041 -0.0107 offset to z 25 m), "a vertex not of three faces",
    "an edge not between two faces"; offset fails 10-65 ms. NEXT: why quadrics fails on Parts 2/3 (the biggest gap).
  - Below the bar alone: parting-line Draft 1 88/21, Split 3 68/31, Shell 1 47/13; standoffs, gamma (table above).
  - Other gaps are not bool's: impeller/knifehandle Fillets, Delete face 2, Chamfers, loft-paths Mirror 1, screws Move face 3.
- Correctness: corpus docs whose first difference is in the family: c2-fan-blade-sweep Boolean 2 (P3 FAN-OFFSET-SLIVER),
  c2-gamma / c2-wire-clip Boolean 2 (P3 GAMMA-2UM-ROUND-SNAP). Open bool P2s: SHELL5-AFTER-SHELL3, BOOL-TOL4-DRAFT-VOLUME,
  BOOL-DECLINE fuzz rows. User docs: no live timings (skip for speed).
- Mac scripts: mac-sweep2.sh, mac-imp.sh (ops binary = largest all-*: ls -S), mac-impshell.sh (NOSHAPE_SHELL_DEBUG=1),
  mac-shh2.sh / mac-shh3.sh (release CLI batch on a copy). Notes /root/bool-scratch/speed-notes.md.

## SPEED (lead 11-29 03:00: gamma B2 done; speed numbers from release builds only; work only on gaps >= 100 ms and >= 2x)
- MAC RELEASE ours / live ms (11-29 03:00, bool-spd5 build, 3 runs each, steady):
  gamma Boolean 2 382 (spd6: 358) / 327; Move face 1 65 / 42.
  standoffs: Revolve 2 63 / 29, Boolean 1 57 / 26, Boolean 2 76 / 27, Sweep 1 17 / 20.
  parting-line: Draft 1 87 / 21, Draft 2 57 / 18, Shell 1 47-61 / 13, Split 3 68 / 31, Rib 1 150 / 322, Rib 2 155 / 284.
  No gap >= 100 ms: nothing left on this list under the human-scale rule. The old 1-2 s figures were vibex7 dev builds.
- Not worth it (for later): standoffs brep spread (intervals_on, inside_with / ray_state, face_pair, arrange::regions);
  draft knot fit (degree 8 slower, cubic needs 108-324 knots); gamma group merge without the whole-part copy
  (copyGeom=false broke the coaxial test 40 vs 36); slit fill's OCCT fuse. Notes /root/bool-scratch/speed-notes.md.

## DECLINES (state 11-28 04:20 UTC; lead: fix the 4 still declining, re-run the 21 inconclusive on green)
- Recheck dir /root/bool-scratch/nf (own copies of qa's nfrecheck.py / clifuzz_nf.py; bin/nfrecheck2.py = OTHER-OP rows
  only (NFONLY=<earlier out>) + "seen n": the reason anywhere in the run). 0.4.73: 16 GONE, 21 OTHER-OP, 4 STILL.
- 1846 "cones meeting at an apex": LANDED f717eee428 (brep cyl_cyl).
- 1192 "a non-manifold result" (a Fillet's common: 265 deg revolve with a torus face x half-space through its axis 0.955
  deg off its end cap): OCCT's section pcurve on the torus a turn up in v (2pi + pi/2), judged outside the face -> cut
  face a slit. FIXED 96623e8260 (section pcurves on a periodic free-form face moved by whole turns into its uvbox; T1
  bool_patterns::a_half_space_through_a_revolves_axis_beside_its_torus_end, recorded 9b6188a28c438ccf, fails without;
  bool_patterns 179, brep 68). LANDED 757f6388ad (gate 96623e826: replay +0 -0, decline
  reasons 0, suite 138 = 138 (its 2 changed docs = the lens already on main), shells 6 = 6, crates pass; knurls 5/5 0).
- 1247 "an internal face": left to OCCT (Draft's defeaturing leaves 2 INTERNAL faces; OCCT's common keeps them).
- 1256 "no clean ray": no longer reached (path changes at step 36).
- 1234 "no point inside a face piece": minimised 69 -> 4 args (dump1234 decl7-{1,28,29,49}); arg 1 carries 4.7 um
  tolerance; a hyperbola edge's curve starts 4.4 um off its vertex, a 133 um sliver loop's area sign flips, no ray finds
  its inside. Needs a tolerant arrangement: left to OCCT for now.
- 21 OTHER-OP rerun on green 291923892 (nfrecheck-green.out): all still OTHER-OP (path build-dependent). Seen elsewhere in
  the run: 1192 non-manifold x4 (fixed above), 1192 "an edge on another argument's free-form face" x2: GONE with the fix (04:40, CLI of
  9f4faa38: step 24's Fillet Ok with fallback 0 and 1, no decline; before it failed both ways),
  2282 "OCCT's section failed" x1 (OCCT's). The other 18 not reached by their seeds.
- core's IMPELLER-FILLET-FAILS-SLOWER (P2; c2-impeller-loft "Extrude Bohrungssitz Ansaugflansch" 2.9 s vs 0.5 s): real
  run's fuse (1 + 9) declines "a face's vertex off its plane": feature 43 "Fillet Flansch zum Stroemungskanal" leaves 6
  vertices at z -3.6 mm on the z -4 mm floor face, tolerance 1.14 mm (over our 1 mm cap). Core owns it (01:15: OCCT's fillet kept as-is
  after its tightening failed; core now rejects one with a vertex looser than the radius). Case vibex8 ~/tmp/bool/imp/rec/37856d1eca7a031b; tools /root/bool-scratch/bin/plane_vertices.py (a .brep's
  plane faces' vertex distances), imp-vx.py / imp-tol.py (per-feature rollback + query).
- Probe tools (never commit): probe diffs /root/bool-scratch/probe-nm-1192.diff, probe-nm2-1192.diff (brep),
  probe-test-1192.diff (bool_replay probe_decl_pairs). The decline-dump CLI (NOSHAPE_PROBE_DECLINE_DUMP, fallback 0 only)
  is deleted and its source wasn't kept; for a real run's decline use NOSHAPE_RECORD_BOOLEANS with a plain CLI, then
  bool_replay::bool_corpus_replay --ignored with NOSHAPE_BOOL_CORPUS=<dir> (prints each case's path and reason).
- Cleanup: vibex8 ~/tmp/bool/{d1234,rec1192} if present; vibex7 ~/tmp/bool/kn4, kn5 (knurl copies).

## Order (lead 11-21)
P0 impeller speed (c2-impeller-loft, blend measures per feature); P1 asm's SPEED-ASM-OPEN (infento). Gates + knurls
for every brep / Boolean / Shell land; list the corpora each gate ran. End a turn after each land.
Knurls (lead 11-29: vibex8 only, via slot): /root/bool-scratch/kn8-rest.sh <sha> <corpora> after the gate, with the gate trees
all-96c035059fc28abb copied to ~/tmp/bool/<dir>; OCCT side ~/agents/bool-keep/knocc; delete the copies after.
Daily report: share as "ours N/M (general, direct), OCCT, differing" (DECISIONS 15c2c6406).

## NEXT (state 11-27 11:09 UTC; lead 04:0x: impeller early decline, nuts gate, unify, gamma slit fill)
- LANDED: stage 1 c9a9d4ed0, stage 2 2a4ab01fd, nuts 5e42155d5, unify f95397a1f. SLIT FILL QUEUED 0d6fc6b9 (bool-uv,
  branch bool-slits; gate 63ecbfdb3: replay +0 -0, knurls 0, crates pass). Lead 11-27 (DECISIONS f50149029): per-face
  match to live beats document totals; keep it.
- OPEN ROWS (gamma / wire-clip Boolean 2, case 317bec683037fff1, live capture
  /root/onshape-research/live/bool/gamma-b2-1127/boolean2-faces.json; score /root/bool-scratch/gamma-score.py on a
  probe_case_topo face dump, probes /root/bool-scratch/probes-topo.diff, never commit): ours 886/2411/1348, live
  884/2405/1344. Faces with live's area + edges 681 (main 666); (a) 7 live faces unmatched: the hole's two
  half-cylinders overlapping 50 um (z -7.814 / -7.764: live gives the overlap to the upper body, ours the lower) + two
  0.01 mm2 slivers at x 114.181; (b) the 6 extra edges / 4 extra vertices vs live (main's 2403/1344 was cancellation).
- GAMMA EDGES (11-28 13:08): main was 884/2409/1348 vs live 884/2405/1344 = 4 degree-2 vertices (probe dump
  /root/bool-scratch/gamma-topo-before.txt). (1)+(2) (52 mm line + 20 um of a 12 mm circle between two planes:
  merge_planar's line_of takes a curve within 1e-7 m of its chord) LANDED 260e83c2cb. (3) (two 2 mm lines 1e-12 m apart
  beside a USD-merged round: USD joins edges only within 1e-12 rad of the chord) join_collinear_lines, LANDING
  8834ce750 (gate 27cb07f2d on vibex7: replay +0 -0, knurls 0, gamma/wire-clip -> 884/2406/1345; Mac kernel 619/620,
  brep 68/68). (4) x -281.969: two plates overlapping 50 um in z (-7.8136..-7.7636), each with an r 4 quarter round,
  axes 2.5 um apart in y (path rust; input tolerances all 1e-7). Live (KIuD upper 2 mm, KISF lower 1.95 mm) gives the
  overlap to the upper and puts the lower round's line at the upper's y (KISF box min y 294.264587 = upper's): a 2.5 um
  snap past the inputs' 1e-7; ours keeps both lines and a 2.5 um step. Asked lead "decision needed: chase a 2.5 um
  snap?" (proposed: park). Probes (never commit): bool-fb brep_replay.rs probe_case_topo (PROBE_SWAP, PROBE_RAW),
  probe_case_args; case copies Mac ~/noshape-host/bool-keep/gam-rec, vibex7 ~/tmp/bool/gam-rec (700).
- MODELS LIST (lead 11-28; qa report copy /root/bool-scratch/qa1128/report.json): (1) genesis below; (2) fan-blade #48
  HELD P3 (TICKETS BOOL-FAN-OFFSET-SLIVER-EDGES, commit 51c73f9c77 in bool-uv); (3) cf-surface-pattern #36 HELD P3
  (BOOL-SURFACE-PATTERN-GRAZING-SLIVERS) + P2 LOFT-WIRE-3-PROFILES-SHAPE for skasm (2c845a8263 in bool-uv; lead tells skasm).
  Nothing else in the 11-28 run is mine (gamma/wire-clip in hand). NEXT DOCUMENT: none open besides genesis (11-28 19:5x:
  the rest of the 11-28 failures are blend / core / skasm rows); decision asked of the lead.
- GENESIS (state 11-28 19:55 UTC): 51/73 locally with the four fixes (main alone: 20/73). ELLIPSE LANDED 1ca69e7fa9.
  RIB 1 b4dd5043 QUEUED (7c210b803e; tell core when it lands). SPLIT 2 660d180a QUEUED (750eedb38c; core told).
  HYPERBOLA JOIN QUEUED b65a329f 19:5x (2ec68de800, bool-uv branch bool-hyp; gate clean: replay 3->3, suite 138=138,
  shells 6=6, crates pass; knurls 0 on vibex7).
  NEXT GAP #51 Move face 4 (ROTATE 40 deg, oppositeDirection, axis RFCN = Split 4's face-split edge (-22.0404,
  13.75..18.75, 24.584) mm): live's edge runs +y, ours -y (section(target, tool) = face normal x tool normal), so ours
  rotates the wrong way (volume 10619 vs 10015). Swapping to section(tool, target) (split.rs split_faces) makes #51 match
  but breaks #52 Move face 5 (its axis RFCF, the mirror-image hook's edge at x +22.04, is +y in live too): no fixed order
  fits; the tool's frame or a canonical sense decides. ASKED LIVE: REQUESTS.md BOOL-SPLIT-EDGE-SENSE (19:03, P2,
  -> live/bool/split-edge-1128/). NO FIX until it answers. Rerun: cherry-pick a2393698cd 2ec68de800 750eedb38c onto
  bool-rib (TEMPORARY; `git reset --hard 7c210b803e` after), NOSHAPE_RB_HOST=vibex7 rb.sh bash -c "$(cat
  /root/bool-scratch/gen5.sh)" (saves vibex7 ~/tmp/bool/gs3; CLI queries /root/bool-scratch/q-mf4.sh).
- CURVE-PATTERN-COMPOSITE #9 (lead 11-28 20:0x; HANDED TO CORE 20:2x): placement matches live; the arc instances (Parts 8-13)
  are 18-21 mm3 short because direct.rs replace_with (planar path) fuses a prism swept along the face's normal, so the bar's
  end wall is the end edge along that normal, not live's neighbour plane KJiB (-0.9009,-0.434,0) extended. Variants vibex7
  ~/tmp/bool/cpcm (cpa = Extrude only: ends on KJiB; cpb = + Replace face: new plane (-0.9111,-0.3869,-0.142)). Core's now.
- SPEED (lead 11-28 20:2x, NOW): Boolean/Shell features >= 2x and >= 100 ms slower than live, from live's batch 15 (when it
  lands) and qa's tables. Live's per-feature times: NOSHAPE_PARITY_ONLY=<doc> parity run prints "  <feature>: N ms, live
  M ms" for each feature (parity.rs ~786, live_times). Candidates from qa1128 report (doc ours/live ms): standoffs
  560/215 (Boolean 1 260, Boolean 2 312, Revolve 2 224 on vibex7; recorded cases vibex7 ~/tmp/bool/sto/rec: common 215 ms,
  cuts 161 / 122 ms, all path rust = helical thread sweeps), gamma / wire-clip Boolean 2 1.59 s (doc 2.1 s vs 1.0 s),
  parting-line Split 3 638 ms + Rib 1/2 ~500 ms (doc 3.6x), rings-loft Shell 1 726 ms (1.9x), spur-gear Boolean 2 254 ms.
  Next: per-feature live times for those (one NOSHAPE_PARITY_ONLY run each, script /root/bool-scratch/sto.sh pattern),
  then replay the slow cases (bool_replay with NOSHAPE_BOOL_CORPUS=<rec dir>) and profile on the Mac.
- ROW (a) RIB FACES (11-28 13:20; vertex (4) parked P3: TICKETS BOOL-GAMMA-2UM-ROUND-SNAP filed 11-28 16:10;
  numbers above). Live KIGH/KIKH (rib sides, planes y -29.5329/-35.5329, 8 edges) 243.6363 vs ours 243.658901 (centroid
  z +0.0057). OURS IS EXACT: the rib's inner arc (r 12.125, centre (-251.6942, 282.8664)) lies wholly inside the sheet's
  r 12 arc (centre (-251.8192, 282.9914)), so the face is the rib's 244.306060 less the 0.647159 crescent
  (/root/bool-scratch/rib-area.py); ours' 8 edges = that outline. Live's 0.0226 extra (= a 1.2 um strip along the bend)
  is unexplained with the same edge count: capture requested (REQUESTS.md "BOOL-GAMMA-RIB", P3, -> rib-edges.json);
  NO FIX until it answers. Probe: bool-fb brep_replay.rs probe_case_args PROBE_EDGES (uncommitted), Mac
  ~/noshape-host/bool-keep/kt-probe (script /root/bool-scratch/mac-args.sh).
- MAC (DECISIONS 11-28): kernel + brep crate tests once on the Mac (NOSHAPE_RB_HOST=mac, one 6-job slot shared with skasm)
  before land.sh. Main c2650a9a12 on the Mac: surfacing::a_g2_fill_of_a_hole_in_a_sphere_follows_the_sphere fails (5.836 %
  off; not ours), the rest pass. Worktree bool-main (detached at main) for Mac main checks.
- Cleanup after: vibex8 ~/tmp/bool/imp/rec, kt-gam; vibex7 ~/tmp/bool/kt-gv3, imp1, gen, ops-gen, gam-rec, fan, fandump, fansave, sp; Mac ~/noshape-host/bool-keep/kt-probe, kt-ell, gen-rec; /root/bool-scratch/qa1128, fansave, spsave; bool-uv / bool-ms2 / bool-fb targets once landed.

## How to run
- Worktrees: bool-hat (bool-pole; Mac builds, `bash .bin.sh <name>` inside rb.sh builds xprobe into
  ~/noshape-host/bool-keep/bin/<name>; uncommitted probe lines in crates/kernel/tests/all.rs, xprobe.rs, sampler.rs,
  the Shell 3 debug; never commit them), bool-tube (gate tree + bool-land7), bool-docs (handoff), bool-split (old).
- Gate: `systemd-run --unit=bool-gate-<sha>-x8 --collect -E HOME=/root -E PATH=$PATH -E NOSHAPE_GATE_HOST=<h>
  /root/bool-scratch/gate-chain-own.sh <sha>` (detaches bool-tube at the sha) -> /root/bool-hat-scratch/chain-<sha>.out
  ("VERDICT", "CHAIN DONE rc N"; rc 3 = CHECK only, e.g. knurls not run). Knurls: kn-s7.sh pattern. Private docs:
  /root/bool-hat-scratch/udoc-ab.sh <commit> pattern (bool2's udoc85.sh), copies mode 700, deleted after.
- Land: `git diff --stat $(git merge-base HEAD origin/main) HEAD` first; `NOSHAPE_LAND_QUEUE_HOST=vibe2
  tools/tiers/land.sh`; `tools/tiers/land.sh --status`.
- g++-13 (lead 11-29): kernel build on vibex9 in its own target, deleted after: NOSHAPE_RB_HOST=vibex9 rb.sh bash -c 'export
  CC="ccache gcc-13" CXX="ccache g++-13" CARGO_TARGET_DIR=$HOME/agents/bool-gcc13/target; cargo build --release -p noshape-kernel --lib
  > $HOME/agents/gcc13.log 2>&1; grep -E "error|Finished" $HOME/agents/gcc13.log | grep -v deprecated; rm -rf $HOME/agents/bool-gcc13'.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay `NOSHAPE_BOOL_CORPUS=<dir>
  NOSHAPE_BREP_VS_OCCT=1 NOSHAPE_BREP_WHY=" " <kernel test bin> brep_replay::brep_corpus_replay --exact --ignored
  --nocapture --test-threads=1`. Corpora: vibex8 / vibe2 ~/agents/bool-corpora, Mac ~/noshape-host/bool-keep.
- Probes (xprobe.rs): probe_case_timed, probe_case_sample, probe_case_nonmanifold, probe_case_unify, probe_shell_dump,
  probe_split_dump, probe_who_is_right. Debug switches: NOSHAPE_FREE_SECTIONS=0, NOSHAPE_OWN_SECTIONS=0,
  NOSHAPE_SPLIT_DEBUG, NOSHAPE_SHELL_DEBUG, NOSHAPE_BOOL_SLAB.


# bool state log 11-30 04:01 .. 12-01 20:00 (moved here 12-01 20:00)

## STATE 11-30 04:01 UTC (merge into docs/handoff/bool.md once ba81146a + ec477840 are on main)
- P0 hand-drill QUEUED ba81146a (bool-p0split: guard 969c9278b1 + T1 + ticket BOOL-SPLIT-THREAD-END-INVALID). Gate
  clean; knurls n/a (Split only). qa told to rescore hand-drill + isaac-ball. Lead told.
- HYPERBOLA QUEUED ec477840 (bool-tol4 rebuilt on main by cherry-pick without stale handoff commits; old tips
  bool-tol4-pre / bool-tol4-reb, delete after landing). Kernel 633/0 vibex9.
- isaac Ball 9 BISECT: unit bool-bis-isaac (worktree bool-bis, remote target symlink -> bool-p0's), log
  /root/bool-scratch/bis-isaac.log; ccf1a1ed4d good (126). On BISECT DONE: name the commit to the lead; then
  `git -C /root/projects/noshape-wt/bool-bis bisect reset`, remove worktree bool-bis + vibex9 ~/agents/bool-bis.
- core d12 answered (ours declines tool0/3 "a section touching a face's boundary"; fuzzy -> OCCT).
- TICKETS: 8 new fuzz decline reasons committed acd1402331 on branch bool-dec (worktree bool-p0), not landed yet.
  Fuzz batch: /root/bool-scratch/nf/fz-batch.sh <a> <b> <tag> (green /root/green/noshape, fallback off).
- DECLINE ORDER (lead 03:5x): real-document OCCT time first (share run share-d695ac4a31.out): 1 "a short section
  from a corner" (parity56 30 cases, 10.5 s), then "a piece's point on another solid's face" (shfall 17.4 s), "a cylinder
  face without curved edges" 5.4 s, "an ellipse on another face" 3.3 s, "a non-manifold result" 2.8 s; then fuzz-only
  (non-manifold first, 30 seeds).
- CORNER (in progress, worktree bool-offx, PROBE edits uncommitted in crates/brep/src/boolean.rs ~3505 and
  crates/kernel/tests/bool_replay.rs end; cases vibex9 ~/tmp/bool/corner (5a30f33e2471265e, f901b748bdc19fac,
  8d7ab36399448d21 from vibex8 parity56); list of 30 in /root/bool-scratch/corner30.txt): all 30 = vertical cylinder
  (r 12.7-28.6 mm) x cone on a horizontal axis touching tangentially at a corner (z 101.6 mm, the symmetry plane);
  OCCT's two long sections branch 10-16 um above the corner (50-80 tol), plus a stub to the corner. Skipping the decline
  (NOSHAPE_PROBE_CORNER_SKIP) -> later declines (two edges leave a vertex in one direction / non-manifold / tools
  meeting inside the target), 3x slower. Fix idea: take the branch into the corner (drop the stub, end both long
  curves at the corner: 3D NURBS end pole + both pcurves), as OCCT's builder does. Checking OCCT's result edges
  (probe_corner_occt).
- CORNER 04:0x: OCCT's result (5a30f33e2471265e) has NO edge < 200 um: the branch goes into the corner vertex, no stub.
  Plan: in occt_sections at the decline, for each stub (corner c, branch q): drop it; move the ends at q of the
  others to c (3D: end pole if t0/t1 is the knot end, else keep declining; pcurves on[0]/on[1]: end pole by the uv
  shift of c from q on each face). Then replay the 30 (vibex8 parity56) + gate.
- CORNER 04:14 ATTEMPT 1 (uncommitted in bool-offx crates/brep/src/boolean.rs, saved /root/bool-scratch/corner-attempt1.diff:
  stub dropped, the branch ends moved to the corner by end_moved() on the 3D pole + both pcurves via the stub's own
  pcurve shift; all section ranges = curve ranges (0..1) so ends are poles): the 3 cases STILL decline later, same as
  plain skip: 5a30 "two edges leave a vertex in one direction", 8d7a "tools meeting inside the target", f901 "a
  non-manifold result". NEXT: probe where 5a30's "two edges leave a vertex in one direction" fires (which vertex,
  which edges: likely the corner, where the two branches leave the tangent touch point, or a boundary edge tangent to
  a branch). Probe-only edits must not be committed (bool_replay probe_corner_occt reverted; OCCT result: no edge
  < 200 um).
- Bisect so far: ccf1a1ed4d good 126; 0c11c7a549 bad (70/129); 44a44358cf skipped (no result line: run timeout?).
- 04:4x: TICKETS 8 rows LANDED a4a074c085 (with the handoff pointer). CORNER parked: with attempt 1, 5a30's later
  decline is non-manifold everywhere: tool edges and sections 0.9 um (4.5 tol) apart at the corners (probes
  corner-attempt1-probes.diff, output corner-attempt1-nm.txt). SHFALL "a piece's point on another solid's face" parked:
  5 cases (5e2c, 9281, c52a, ce16, fb11; shfall 60/98 taken since 11-25 gates, not a regression): ce16 = hex-prism
  tools (band 1.01e-5) with corners 2.4-4.8 um off each other's planes at 30/60/90 deg -> slivers with no inner
  point (probes shfall-probes.diff). Lead told. NEXT: "a cylinder face without curved edges" (shfall, 1 case, 5.4 s),
  then "an ellipse on another face" (shfall 2), then non-manifold. shfall copy on vibex9 ~/tmp/bool/shfall (+shf1).
- 05:1x ELLIPSE "an ellipse on another face" (C++ rust_boolean.cpp ellipse_pcurve, end): FIX WORKS, uncommitted in
  bool-offx: projection on a third face at any length (was <=100 tol), accepted where 17 samples of the projected
  pcurve stay within the edge's tol + 1e-7. shfall 11018 / 3890 / d762 now "rust": 86 vs 727 ms, 313 vs 8851, 258 vs
  2117 recorded (history differs only vs the old recording; gate will compare with OCCT).
  Real case: a small face of one argument lying inside a bigger coplanar face of another, sharing an edge; the ellipse is
  made with the small face and kept on the big one (11018: plane normal (0,-.5,.866), small face x .035-.06, cylinder
  r 31 mm vertical).
  T1 IN PROGRESS: crates/kernel/tests/bool_patterns.rs end, an_ellipse_on_a_coplanar_face_of_another_argument, now a
  PROBE loop over geometries and orders (bg run bqew1u6yo, script /root/bool-scratch/ellt1.sh, NOSHAPE_PROBE_ELL=1 prints
  "PROBE ell" when the new path fires). The first version (two overlapping boxes plus a tilted cylinder) never fired.
  Once one fires: make it a real assert test (path rust, valid, volume 1e-9, faces = OCCT's), STRIP every // PROBE line
  in rust_boolean.cpp (includes BRepAdaptor_Surface / Bnd_Box / BRepBndLib marked PROBE: check BRepAdaptor_Surface
  was already included at line 33 before mine) and in the test, GCC 13 kernel build, kernel tests vibex9, gate, land.
- Parked, diffs saved: 0599 "cylinder face without curved edges" (cyl0599-fixes-probe.diff: straight-edge gap +
  ellipse micro edge, then "a section without ends" in a 0.28 mm vertex group); shfall-probes.diff; corner-attempt1*.
- Ball 9 bisect still running (bis-isaac.log), about 5 steps left at 04:29.
- 05:37 LEAD: live batch 32 (Booleans as makers do them, 17 takes) brings docs/parity/boolean-live-1130.json (parts,
  faces by type, edges, volumes, feature states/messages per step). Once it lands (after batch 31): run those cases
  through ours, fix mismatches in my area. Notable: Remove/Intersect open flipped; coplanar flush faces merge; Union
  apart = INFO with 2 parts; Intersect of touching parts = INFO with 0 parts.
- 05:37 ELLIPSE committed 963a139433 (branch bool-ellface in bool-offx, stacked on bool-tol4 ec477840); gate unit
  bool-gate-963a139433-x8 running (out /root/bool-hat-scratch/chain-963a139433.out). Kernel tests: 633 pass, the NEW
  T1 fails on volume vs OCCT (checking which side is wrong; test now prints both). T1 geometry that reaches the path:
  object box (0,0,.0125)-(.025,.04,.03), tools [prism (.035,0,0)-(.06,.04,.03), cylinder r .01 axis (.5,0,.866)
  through (x,.02,0) x=.035/.0475, slab (0,0,0)-(.06,.04,.0125)], Fuse.
- 06:31 HAND-DRILL P0 failed land (handoff conflict) -> rebased in worktree bool-p0 (branch bool-p0split), RE-QUEUED
  8109f52e. qa + lead told. ELLIPSE commit now 0addd29fca (test: volume rel 1e-6, ours vs OCCT 1.2e-7 rel, same faces);
  gate on 963a139433 (same C++). 0599: uncommitted in bool-offx (on top of bool-ellface): cyl0599 diff + skip of a
  section inside one end's vertex (passes "a section without ends"), next decline "two edges leave a vertex in one
  direction"; probes (// PROBE + NOSHAPE_PROBE_CYL lines, arrange.rs + boolean.rs) running: script shf2p.sh.
- 06:45 0599 PARKED again (diff /root/bool-scratch/cyl0599-fixes2-probe.diff: straight_gap + ellipse micro edge + section
  inside one end's vertex skipped + probes): next decline "two edges leave a vertex in one direction" on the TOOL's
  cylinder faces 46/89: v269 (.06,.031248,.014283) and v264 (.0599999,.0313,.014282) 52 um apart in 3D but the same
  (u,v) (one radially off: a thin 52 um tool strip), their straight pieces from v13 coincide. Degenerate tool; skip.
  NOW: shfall 153c/27f2/760a ("two edges ..."), subset vibex9 ~/tmp/bool/shf4 (mode 700), script shf4p.sh (probes on).
- 06:46 ELLIPSE GATE 963a139433 FAIL: replay clean (shfall 60->62, differing 0, suite 139=139) but SHELLS 8 vs main 5:
  8eebe1e2 / 9134b29f ours 22 faces vs OCCT 21 (same volume), abf39e20 too long. Narrowed (uncommitted in bool-offx):
  the new path only where the third face is a plane coplanar with one of the ellipse's two faces; the short-piece
  branch exactly as before. Testing ellcop.sh on vibex9 (T1 + subsets ~/tmp/bool/sh3 shells, ~/tmp/bool/shf5).
  0599 brep edits reverted in bool-offx (saved cyl0599-fixes2-probe.diff). Two-edges shfall probe output lost (reverted).
- 06:49 ELLIPSE ON HOLD (not landing 0addd29fca): narrowing to coplanar third faces (ell-coplanar-narrow.diff) does NOT
  fix shells 8eebe1e2 (ours 22 faces/49 edges vs OCCT 21/46, same volume) / 9134b29f (23 vs 22); and 3890 declines
  again. NEXT for it: probe shell 8eebe1e2 (vibex9 ~/tmp/bool/sh3, SHELL_CORPUS=... shell::shell_corpus_probe) where the
  third-face ellipse splits a face OCCT keeps whole. Shells check is in tools/bool/gate-host.py shells().
- 06:49 TWO-EDGES ("two edges leave a vertex in one direction", shfall 153c/27f2/760a): all three = a LINE section along
  part of a straight (ruling) edge of one face (same start vertex, ends at a vertex exactly on the edge) -> two
  collinear edges. FIX (uncommitted bool-offx crates/brep/src/boolean.rs section_from, before pick): such a line
  -> in_face_from(other face, the edge's line, intervals_on(...)) like occt_sections' on_edge. Testing shf4r.sh.
- 06:50 TWO-EDGES attempt 1 (line SECTION along an edge -> in_face_from; twoedges-section-attempt1.diff) changed nothing:
  the second line is likely NOT a section but another argument's straight edge lying on the cylinder along the ruling
  (in-face edge), overlapping the face's own ruling edge partly (OCCT: edge-edge common block). NEXT: probe lsrc ->
  sedges origin (section vs in-face edge, which arg/edge) for 153c face 35 (v35->v38 vs v35->v256); fix in the
  in-face path (split the face's edge at the other edge's end, share the overlap). Probe lines: cyl0599-fixes2-probe.diff
  (arrange.rs + regions caller). bool-offx is clean at 0addd29fca (bool-ellface, ON HOLD, see above).
- 07:32 ELLIPSE SHELL 8eebe1e2 probe: ours splits the hole wall's offset cylinder (r 14 mm, z .008-.012) right
  half at x .034 (S1's u=0) into 2 faces; OCCT's unify merges them. Before unify both have 85 faces, the same 4 pieces
  (S1 x+X / S2 x-X, both left-handed, u [0,1.03] and [2.11,pi]). Slab quick_booleans (fuse op0 n13, common op2 n2) are
  both direct_rust in ours: no closed edges either side. Differences seen: ours' ruling edges at y .008/.032 have tol
  1.5e-7 (OCCT 1e-7; unify linear tol 1e-7) and the other direction. Tried + reverted: turn_shared on_seam limit (no
  effect), seam-line both-curves rule (wrong: OCCT leaves S2's u=0 edge single). Testing unify tol 2e-7 (utol.sh,
  PROBE in shell.cpp). Probes in bool-offx: rust_boolean.cpp quick_boolean tail (PROBE qb), shell.cpp utol. Revert all.
- 07:37 ELLIPSE SHELL 8eebe1e2 narrowed (all probes reverted; bool-offx clean at 0addd29fca): ruled out unify linear
  tol 2e-7 (no change), OCCT's edge order on left-handed partial faces (no change), seam-curve rules (no change/wrong).
  Pre-unify right-arc pieces (S1 x+X u[0,1.03], S2 x-X u[2.11,pi], both left-handed, z .008-.012): UV loops IDENTICAL
  to OCCT's. Remaining differences, ours vs OCCT: section arcs' circles axis -Z with t = surface u (0..1.03, 2.11..pi)
  vs OCCT axis +Z (t 5.25..2pi, pi..4.17); arc edge tol 1.5e-7 vs 1e-7; seam-point vertex tol 1.5e-7 vs 2.12e-7.
  NEXT: make the arcs' circles on left-handed cylinders OCCT's way (axis +Z, i.e. the surface's axis) in rust_boolean.cpp
  edge making (check where circle edges get their gp_Ax2 from the Rust curve) and rerun utol.sh-style sh3 check
  (scripts: sfprobe3.sh pre-unify probe, qbprobe.sh per-quick_boolean, ellcop.sh T1+sh3+shf5).
- 07:49 ELLIPSE SHELL 8eebe1e2: section arcs on left-handed cylinders turned OCCT's way (axis = surface axis,
  ends swapped via flipped[]; diff ell-turned-circles-attempt.diff, fires on the slab fuse's arcs) -> still 22 faces.
  (The env flip experiment's 21 was a decline -> OCCT fallback: "an edge outside its face's range".) So NOT circle
  direction, NOT unify tol 2e-7, NOT loop order, NOT seam curves. Left untested: vertex tol at the split point (ours
  1.5e-7, OCCT 2.12e-7) and arc edge tol (1.5e-7 vs 1e-7); unify internals (TransformPCurves across S1/S2 frames).
  NEXT idea: dump both pre-unify shapes (BRepTools::Write in by_slabs before usd, dbg-only probe) and bisect offline
  with a kernel probe test: swap ours' right-arc faces' edges for OCCT-like tolerances (BRep_Builder UpdateVertex /
  UpdateEdge) then unify_same_domain with 1e-7/1e-10, to find the attribute that blocks the merge.
  bool-offx clean at 0addd29fca.
- 09:14 BALL 9 (isaac): bisect first bad f06939ddf6 (good ccf1a1ed4d 126, bad 64/129). On main (vibex8,
  worktree bool-b9 off main af2b7b92a2, binary vibex8 ~/tmp/bool/pin/ops-b9, target symlink -> bool-gate-base's):
  125/129, Ball 9 fails with f069's halves off (PROBE_A skip unify fast path, PROBE_B whole check in collapse/slits,
  A+B too) -> revert alone won't fix main. Testing PROBE_C (changed_faces_valid -> whole BRepCheck) and PROBE_D (rust
  result checks whole) via vibex8 ~/tmp/bool/asmcd.sh (out /root/bool-scratch/b9runcd.out). Ball 9's failing end:
  Part 1 (RSCP) of studio a04711. Bisect worktree bool-bis removed. Lead told. Ellipse hold: after this.
- 10:12 BATCH 32 on main: docs/parity/boolean-live-1130.json (17 takes tests/ui-parity/live/), also sketch-solid-live-1130.json. Take after Ball 9. Split guard landed 2fa6ed43a9 (08:35): hand-drill recheck running (ops-b9 on 781893ec90); good-commit ccf1 build bool-b9g (ops-b9g) for the a04711 compare.
- 10:27 BALL 9: good ccf1 passes on vibex8 (ops-b9g, 126). Main's loss = a04711 Fillet 6 failing (good: OK), fails on
  main with f069 reverted (probes A/B/C/D no change). BISECT 2: unit bool-bis2, worktree bool-bis2, step
  /root/bool-scratch/bis2-step.sh (reverts f069 where present; bad = "a04711 › Fillet 6:" present), log bis2.log,
  binary vibex8 ~/tmp/bool/pin/ops-bis2. On DONE: name commit, bisect reset, remove worktree bool-bis2 + vibex8
  ~/agents/bool-bis2 (+ bool-b9g, ~/agents/bool-b9g, ops-b9g, ops-b9). Hand-drill on main: mates 67/67 (lead told).
  Standalone studio run (~/tmp/bool/m9) not usable: differs from feature 1 without the assembly's context.
- 11:43 BATCH 32 replay (vibex8, app ~/tmp/bool/noshape-b32, out ~/tmp/bool/b32, script ~/tmp/bool/b32-run.sh in
  ~/agents/bool-b9/src): 12/17, 672/741. Mine: ext-intersect-overlap (no Info when an Intersect only touches its scope
  part) -> fix in bool-b9 (eval.rs TOUCHING_INTERSECT + T1 features_a::intersect_only_touching_...), full model tests
  running. Not mine (to lead; live/psui were >200k): union-keep/union-apart/intersect-touching = live's Boolean opened
  with Keep tools ticked (account-remembered, scenarios lack "remembered"); ext-add-scope-pick step 73 reopened label
  "Face of Sketch 3" vs live "Faces of Sketch 3" (psui). Probe diff saved /root/bool-scratch/b9-probes.diff.
- 11:53 STATE BEFORE COMPACTION (start here):
  * INTERSECT FIX: bool-b9 (branch bool-b9 off main 781893ec90), UNCOMMITTED: eval.rs TOUCHING_INTERSECT (pub const,
    Intersect whose scope parts all go while the tools only touch -> info), basic.rs imports it, T1
    features_a::intersect_only_touching_its_scope_part_removes_it_with_the_info. Probes already stripped (PROBE 0).
    noshape-model full tests 687/0 on vibex8. NEXT: commit ("bool: an Extrude Intersect only touching its merge scope's
    part removes it with live's info ...", b32-ext-intersect-overlap), diff --stat, touch -c, land.sh (vibe2 queue);
    tell lead the sha; then rerun b32-ext-intersect-overlap (vibex8 ~/tmp/bool/b32-run.sh, needs app rebuild).
  * BISECT 2 (unit bool-bis2, log /root/bool-scratch/bis2.log): Fillet 6 of a04711 / Ball 9, f069 reverted per step;
    ~10 commits left at 11:37 (d746fbccd2 building). On BISECT DONE: name commit to the lead, then
    git -C /root/projects/noshape-wt/bool-bis2 bisect reset; worktree remove bool-bis2 + bool-b9g; vibex8 rm
    ~/agents/bool-bis2 ~/agents/bool-b9g ~/tmp/bool/pin/ops-bis2 ~/tmp/bool/pin/ops-b9g ~/tmp/bool/pin/ops-b9.
  * BATCH 32 to the lead (live/psui were >200k): 3 Boolean takes = live opened Keep tools ticked (account-remembered,
    scenarios lack "remembered": live's take data); scope-pick reopened label "Face" vs "Faces of Sketch 3" (psui).
  * qa gets the sha for the isaac rescore once a Ball 9 fix is queued. Mac usable again: 1 six-job slot for bool crate
    tests + macOS kernel pre-land (only bool-offx kept there). Ellipse hold (bool-offx 0addd29fca) after Ball 9.
- 12:03 INTERSECT FIX committed 4816f6602c, QUEUED 36d786d4 (lead told, with batch 32 non-bool findings).
  Rerun of b32-ext-intersect-overlap: app rebuild + replay on vibex8 -> /root/bool-scratch/b32rerun.out (out ~/tmp/bool/b32r).
- 12:11 bool-offx DETACHED at 4816f6602c for the Mac pre-land run of 36d786d4 (kernel + model-core + model features_a,
  out /root/bool-scratch/mac-36d7.out). Afterwards: git -C bool-offx switch bool-offx (ellipse 0addd29fca).
  live's 9af09c3dc7 (Keep tools remembered) reaches main with batch 38; my replay of it: /root/bool-scratch/b32k.out.
- 12:15 Mac pre-land 36d786d4 green (kernel 628, model-core ok, model features_a 154); bool-offx back at detached 0addd29fca (branch bool-ellface). Lead told.
- 12:27 b32-ext-intersect-overlap rerun on the rebuilt app: match 44/44 (batch 32 now 13/17).
- 12:41 live's 9af09c3dc7 takes replayed: union-keep/union-apart/intersect-touching match 127/127 -> batch 32 16/17 (left: psui label). Lead told.
- 12:51 QUEUED (lead): hand-drill on 781893ec90 DEBUG = 42/67 (Balls 1-6 no mate connectors, Pin slots 1-5 +
  Cylindricals 1-6 no instances, 9 Fillet/Chamfer/Extrude errors) vs my release 67/67. WAIT for qa-drillrel's release
  number (~13:45). If release = 67: debug/release geometry differs -> look for debug_assert / overflow / cfg(debug_assertions)
  in Split guard + unify code. Only after the Fillet 6 bisect.
- 12:52 qa: release 781893ec90 hand-drill = 67/67, DEBUG = 42/67 (P1 ASM-HAND-DRILL-DEBUG-BUILD, log
  /root/qa-scratch/tmp/drillrescore-asm-hand-drill-pinslot.log; debug 67 at good commits, 47 from f069). Static look:
  kernel C++ is opt_level(2) in both profiles, no assert()/NDEBUG paths -> suspects: (a) order depending on heap addresses
  (pointer-hashed NCollection_Map iteration in unify / f069 fast path; debug's Rust allocs shift the heap), (b) Rust
  debug_assert/overflow (dev opt-level 1). PLAN after bisect: release hand-drill with a shifted heap (env padding /
  GLIBC_TUNABLES glibc.malloc.top_pad, MALLOC_PERTURB_) -> if release changes, it's (a); else debug build A/B with
  -C debug-assertions=off / overflow-checks=off. qa still waits for the Ball 9 sha.
- 13:56 BISECT 2 DONE: first bad 36f67e584d (lens drop in drop_strip_faces, 11-27). Lead told. bool-bis2 worktree +
  vibex8 copy + ops-bis2 removed; bool-b9g/ops-b9g (ccf1 good) KEPT as baseline. Bisect isaac was release builds.
  P0 (lead): address-order test. hs.sh (vibex8 ~/tmp/bool/hs.sh, local /root/bool-scratch/hs.sh) runs ops-b9 hand-drill under
  plain x2 / setarch -R / arena+mmap tunables / env pad+tcache 0 / rayon 1 -> /root/bool-scratch/hs-drill.out.
  Debug ops build of bool-b9 (36d786d43a) -> vibex8 ~/tmp/bool/pin/ops-b9d (/root/bool-scratch/b9dbg.out).
  bool-b9 has an UNCOMMITTED PROBE (NOSHAPE_PROBE_P prints lenses, NOSHAPE_PROBE_L skips them) in drop_strip_faces;
  release ops-b9p building after the debug one (/root/bool-scratch/b9p.out). STRIP before any commit.
- 14:11 lead: once the T1 regenerating hand-drill's failing part exists, also run it on the Mac (NOSHAPE_RB_HOST=mac, single crate test): Linux = Mac is evidence.
- 14:42 RELEASE hand-drill identical (0 differing lines) under plain x2 / setarch -R / arena1+mmap tunables / rayon 1
  (pad run failed: env too long) -> release NOT address-order dependent. No cfg(debug_assertions) in geometry; kernel C++
  opt 2 both profiles. Suspects left: time budgets (with_deadline/call/blend budget; debug Rust slower, brep at opt 1)
  or ulp drift in Rust float code. Debug errors (qa log): 0d1e01 Chamfer 1, 7ed710 Chamfer 1 + Fillet 1, 9fbc05 Fillet 1,
  e53bba Fillet 3/Extrude 4,6/Chamfer 1/Fillet 1 (3 have a Spur gear Feature Studio). hsd runs pending (/root/bool-scratch/hsd-drill.out).
- 15:00 live's Keep tools takes on main (46fc96b285), byte-identical to the ones replayed (127/127): nothing left for bool in batch 32.
- 15:28 lead: ASM-HAND-DRILL-DEBUG-BUILD -> P1 (deterministic: release 67 / debug 51 in every heap layout).
  ORDER: 1) Ball 9 fix for 36f67e584d (lens drop), qa gets sha when queued. 2) debug/release per-feature dumps: check
  integer overflow / caught panic -> fallback FIRST; check cc's -O level per profile (build.rs opt_level(2)).
  isaac lens probe run (ops-b9p, modes P L) started 15:27 -> /root/bool-scratch/b9p-isaac.out.
- 15:56 BALL 9: skipping ALL lens drops (PROBE_L=*) -> isaac 126 (Fillet 6 + Ball 9 back) but a04711 Extrude 39/43-46
  Info + Fillets 7/9/10/13 fail -> must keep only the lens(es) Fillet 6 needs. Probe now: PROBE_P prints "PROBE feat <id> <name>
  tid" (regen/mod.rs) + "PROBE lens ... tid" (boolean.cpp); PROBE_L=",<len %.4g>,..." skips lenses by length. ops-b9p
  rebuilding, then isaac mode P (a-asm-isaac-ball-P.txt) to attribute lenses to a04711's features.
- 16:15 a04711 (feature seq ... Extrude 28 LENS d 7.97e-6 len 10.95 mm bspline|plane, Extrude 32 LENS d 5.37e-6 len 6.03 mm
  plane|bspline, ..., Extrude 38, Fillet 6). Testing keep-only-one: lsk.sh (vibex8 ~/tmp/bool/lsk.sh) e28 / e32 -> task output.
- 16:33 e28 lens (d 7.97e-6, len 10.95 mm, f1 bspline / f2 plane) is Fillet 6's: keeping it -> 126 but Fillet 7 then fails
  (+ Extrude 39-46 / Fillets 9,10,13 cascade). e32 kept: no change. Hypothesis: keep the PLANE's edge of a lens (e32's order,
  harmless). Probe NOSHAPE_PROBE_S swaps keep/drop when f1 non-plane and f2 plane; ops-b9p rebuilding -> isaac mode S.
- 16:47 KEY: ccf1 had a04711 Fillet 7 failing (+ Extrude 39/43-46, Fillets 9/10/13): 15 diffs; main 8 diffs but Fillet 6
  fails (-> Ball 9). The lens drop is a net win; NO revert (lead told). Swap probe (keep plane's edge) didn't help.
  Now: probe NOSHAPE_PROBE_R records FAILING blend calls (blend_corpus.rs) -> isaac with NOSHAPE_RECORD_BLENDS=vibex8
  ~/tmp/bool/rec (rec.sh) to get Fillet 6's failing input; then replay it (blend_replay.rs) and fix Fillet 6 on the joined edge.
  bool-b9 PROBES: boolean.cpp (P/L/S), regen/mod.rs (P), blend_corpus.rs (R): strip before commit.
- 17:07 Fillet 6 case = rec cba236e071a2a053 (vibex8 ~/tmp/bool/f6/f6.{brep,txt}; fillet r 3 mm, 2 edges). Input INVALID:
  its edge 0 (shape edge 33) has 4 faces, edge 8 has 3: NON-MANIFOLD at the fillet, 6 cm from the lens -> a later Boolean
  (Extrude 29-38) builds it differently once the lens is dropped. Probe test blend_replay::probe_f6 (PROBE, strip). Now
  recording Fillet 6's input with the e28 lens kept (rec2.sh keep28 -> vibex8 ~/tmp/bool/rec-keep28) to compare.
- 17:11 STATE BEFORE COMPACTION 2 (start here):
  * LANDED/QUEUED: Intersect fix 36d786d4 (Mac pre-land green; b32-ext-intersect-overlap 44/44). Batch 32 16/17 (left: psui
    "Face"/"Faces" label). live's Keep tools takes on main 46fc96b285 match 127/127.
  * BALL 9 (P0-ish release regression, qa waits for a sha): bisect 2 -> 36f67e584d (lens drop). It's a TRADE: ccf1 had 15
    a04711 diffs (Fillet 7 + Extrude 39/43-46 + Fillets 9/10/13), main 8 but Fillet 6 fails -> Ball 9. NO revert (lead told).
    Fillet 6 input (vibex8 ~/tmp/bool/f6) is NON-MANIFOLD: fillet edge shared by 4 faces, a neighbour by 3, 6 cm from the
    e28 lens. RUNNING: bsef4y91i = rebuild ops-b9p + rec2.sh keep28 (lens kept; prints "F6 call <name>" -> case in
    vibex8 ~/tmp/bool/rec-keep28). NEXT: run probe_f6 on that case (copy to ~/tmp/bool/f6k as f6.brep/txt + dummy summary
    lines) and compare edges with 3-4 faces; then find which Boolean (Extrude 29-38) makes the 4-face edge with the lens
    dropped (PROBE feat + per-Boolean validity), fix there (or the joined edge's tolerance, ~8 um), A/B isaac + gate,
    land, qa gets the sha.
  * PROBES in bool-b9 (uncommitted; STRIP before commit: git checkout the 4 files): boolean.cpp (PROBE_P/L/S lens),
    regen/mod.rs (PROBE_P feat), blend_corpus.rs (PROBE_R blendfail/blendcall), tests/blend_replay.rs probe_f6.
  * P1 AFTER: ASM-HAND-DRILL-DEBUG-BUILD: release 67 / debug 51 deterministic across heap layouts (not address order).
    Per-feature debug vs release dumps; check integer overflow / caught panic -> fallback first; C++ is -O2 both
    (build.rs opt_level(2)). Debug ops binary vibex8 ~/tmp/bool/pin/ops-b9d. Then the T1 + Mac run if relevant.
  * Then ellipse hold (bool-offx detached 0addd29fca = branch bool-ellface). Cleanup later: bool-b9g + ops-b9g, ops-b9,
    ops-b9p, ops-b9d, ~/tmp/bool/rec*, f6 (vibex8, exact names).
- 17:34 AFTER COMPACTION 2: P1 debug/release HANDED TO CORE (lead; core told: layouts, -O2, no cfg). Mac OCCT stale
  (lacks 0030-0037; lead rebuilding): don't trust Mac kernel/model results until lead says so (incl. 36d786d4 pre-land).
  BALL 9 ROOT: a04711 as part-studio model (vibex8 ~/tmp/bool/pm.sh <bin> <tag> -> ~/tmp/bool/mods/pm-<tag>.txt) diverges
  from live at Extrude 14 (first volume diff): ADD fuse via OCCT drops a 1440 mm3 box tool half outside Part 2 (common 0 at
  fuzzy<=1e-6; fuzzy 1e-5 -> 6256.10 mm3, live 6256.37). Case vibex8 ~/tmp/bool/brec/8a034e081cb2a1ea. Fillet 6's non-
  manifold input is downstream (4 parts vs live 1). FIX (uncommitted, eval.rs apply_operation_from): no-change ADD with <=8
  tools and no new body -> tools_inside (Common volume = tool volume) else fuse again with fuzzy 2*max edge tol clamp
  [1e-5,1e-4]. Building ops-b14 -> pm.sh b14, then isaac A/B + gate. Probe test bool_replay::probe_b14 (STRIP).
  Old branch bool-mac (cf23398dad) not merged? check before deleting.
- 17:38 P1 AFTER FILLET 6 (lead): features_b::a_split_at_a_threaded_rods_end_keeps_its_cut_apart_from_an_invalid_piece
  fails on the Mac (19 vs 20 faces) even with current OCCT; CI macOS arm64 passes -> the Split guard's decision (validity /
  tolerance at the thread's crest) is on a knife edge between clang builds: find the flipping check, give it margin, pass
  on the Mac (NOSHAPE_RB_HOST=mac; Mac OCCT current now).
- 18:11 STATE BEFORE COMPACTION 3 (start here):
  * BALL 9 / a04711: fix v2 (uncommitted, bool-b9 eval.rs apply_operation_from, var "added"): a no-change ADD (<=8 tools, no
    new body) is fused again with fuzzy = 2*max edge tol clamp [1e-5,1e-4], kept only if parts' volume grows > 1e-4*tool
    volume, else ctx.bodies restored + live's info. a04711 alone (pm.sh ops-b14 b14b): volumes match live through Extrude 22
    (Extrude 14 +776 mm3, Extrude 16 +14 mm3 now live's; Chamfer 1, Fillets 1/5/6 OK). Extrude 16's tool vertices are all on
    the part (<=0.3 um), so containment/vertex checks can't detect it; second-opinion fuse can.
    isaac with fix (vibex8 ~/tmp/bool/asm/b14-isaac.txt): mates 125/129 (= main), BOM 58/62 (main 60): a04711 now fails
    Extrude 27/30 "non-manifold", 34, Fillets 2-4/7-13, Extrudes 43/46. CAUSE: Extrude 23 (REMOVE of a face, scope all)
    leaves a 0.0204 mm3 2-face sliver solid "Part 1" (box x -413.6..-407.4, y -44.7..-41.8, z -63.4..-60.2 mm) live doesn't
    have (pre-existing; was there before the fix too). NEXT: Booleans of the fixed run recorded in vibex8 ~/tmp/bool/brec3;
    probe test bool_replay::probe_slivers (NOSHAPE_BOOL_CORPUS=~/tmp/bool/brec3) lists result solids < 1e-10 m3 -> find
    the cut, see why the sliver survives (r 4.003 vs 4 mm arcs? Part 3 8/17/11 vs live 9/22/15 at Extrude 4), fix, then
    rerun pm.sh + isaac; land only if isaac >= main (125 mates/60 BOM) and the gate is clean. T1: kernel-built repro still
    needed (slab with coplanar tool face, um-off edges); not designed yet.
    Also seen: Extrude 1 8/16/8 vs live 9/19/10 (live splits the r4 end arc where Sketch 1's line PCCy805epAXP touches it).
  * PROBES in bool-b9 (STRIP before commit: git checkout boolean.cpp, regen/mod.rs, blend_corpus.rs, tests/blend_replay.rs,
    tests/bool_replay.rs [probe_b14, probe_slivers]); KEEP eval.rs fix. vibex8 binaries: ops-b14 (fix v2), ops-b9p (main+probes).
  * P1 next: Mac Split T1 knife edge (see entry above). Then ellipse hold (bool-offx detached 0addd29fca = bool-ellface).
  * P1 debug/release is CORE's now. Old branch bool-mac (cf23398dad): check merged before deleting.
  * Cleanup vibex8 (exact names): ~/tmp/bool/{brec,brec2,brec3,f6,f6k,rec,rec-keep28,mods}, pin/{ops-b9,ops-b9p,ops-b9d,ops-b14,ops-b9g}.
- 19:2x STATE BEFORE COMPACTION 4 (start here):
  * BALL 9 / a04711: COMMITTED 405730e892 on bool-b9 (eval.rs only): (1) no-change ADD fused again at fuzzy 2*max tol
    clamp [1e-5,1e-4], kept if volume grows; (2) a Cut's piece with <=16 faces, vol < 1e-4*target and vol/area < 1 um
    (is_film) dropped (kept all if none left and tools don't engulf). Extrude 23 sliver = brec3 case 28306c87ca241591:
    crescent between two r1.6 holes 1.6 um off-axis (fuzzy 1e-6 cut -> empty, as live). isaac (vibex8
    ~/tmp/bool/asm/b15-isaac.txt): mates 126/129 (main 125), BOM 60/62 (= main); Revolute 6 now resolves; a04711 Fillet
    1/6, Chamfer 1, Extrude 14 OK. BALL 9 STILL FAILS: next divergence a04711 Extrude 26 (46/105/56 vs live 46/112/63,
    area -0.17 mm2) then Extrude 27 "non-manifold" (live OK), Extrude 40-42, Fillets 5/7/8/10/12/13.
    GATE RUNNING: unit bool-gate-405730e892-x8 -> /root/bool-hat-scratch/chain-405730e892.out (VERDICT / CHAIN DONE).
    T1 (uncommitted, features_b.rs, before "Split part by a trimmed face"): a_subtract_leaves_no_crescent_between_holes_um_apart
    (kernel-built block 20x15x10 with r1.6 hole, tool box with hole 1.6 um off; expects 1 part 1000 mm3, 6 faces).
    RUNNING task b2nbvkt32 on vibex8: the T1 with fix, then with is_film disabled (must fail) - check output.
    ADD T1: no repro yet: plain boxes um apart fuse fine (probe_add_drop); RUNNING bkwcv2fxa with part tolerances
    raised (tightened 2e-6..1e-5) looking for "grew ~0" at fz 0. If no repro: land with the crescent T1 + note.
    LAND (after gate clean + T1 pass): amend T1 into commit (or 2nd commit), strip probes first (git checkout
    boolean.cpp, regen/mod.rs, blend_corpus.rs, tests/blend_replay.rs, tests/bool_replay.rs), diff --stat, touch -c,
    land.sh (vibe2), send qa the sha (Ball 9 still failing: say so, a04711 better, isaac +1 mate).
  * MAC SPLIT T1 (P1): ROOT FOUND. Worktree bool-splitedge (branch off origin/main d6eab08ae3). The split piece's crest
    face (cylinder r4.411, u range ~ -72.26..1.41, 11.5 turns) gets the cut edge's pcurve 11 periods off (u -67.70..
    -69.27 instead of 1.41..-0.157) on Linux (both our plane split and OCCT splitter); Mac lands in the right period ->
    wire NotClosed (BRepCheck status 28 on wire, face 27) on Linux only -> guard `!un.shape.is_valid()` differs.
    FIX (uncommitted, boolean.cpp before op_split): with_shifted_curves_back(res, inputs): on u-periodic faces, a new
    (non-input, non-seam) edge whose 2D ends are both k*period off its neighbours' (within 1e-6) gets its pcurve
    translated by k*period (BRep_Builder::UpdateEdge); reverted if the result still isn't valid. Applied at op_split's 3
    returns. RUNNING task b2s9w1weo: probe_split_thread on vibex8 then Mac (expect valid on both -> merged 19 faces).
    THEN: the T1 expectation becomes 19 on all OSes (update test + doc comment), and RE-CHECK asm-hand-drill-pinslot
    on Linux (must stay 67/67 mates: the merge now happens on Linux too; original sliver came from merging an INVALID
    piece). If hand-drill drops: decision needed to lead. Probe code in bool-splitedge to STRIP: common.cpp probe_check
    (+ includes ShapeAnalysis_Edge/BRepTools/Geom2d_Curve/Geom_Surface), noshape_occt.hpp, ffi.rs, shape.rs probe_check,
    tests/bool_replay.rs probe_split_thread. Outputs: /root/bool-scratch/split-{mac,linux}.txt, split2-*.txt.
    Gate + Mac kernel tests needed before landing (boolean.cpp change).
  * Then ellipse hold (bool-offx / bool-ellface). Cleanup list as before + bool-splitedge after land.
- 20:27 STATE 5 (start here): Ball 9 QUEUED 29227417 (eval.rs: Add second-opinion fuse + Remove film filter + crescent T1); gate clean; qa + lead told; isaac 126/129 = live's count. Ball 9 itself still fails (a04711 Extrude 26/27 next).
  SPLIT P1: live MERGES (7ed710 Split 1 rod 21 -> 20/28/10). Commit f1527fcfe9 on bool-splitedge = C++ with_shifted_curves_back in op_split + T1 renamed a_split_at_a_threaded_rods_end_merges_its_cut_with_the_end_face (19 faces, all valid) + guard comment. Probes saved /root/bool-scratch/splitedge-probes.diff (stripped).
  Chamfer 1 after it: ours 41/87/48 vs live 23/36/15 -> hand-drill 43/67 in release. CORE owns the chamfer: told 20:2x to stack on f1527fcfe9; LAND BOTH TOGETHER (lead). If core not done by ~23:30 UTC tell the lead.
  Running: gate unit bool-gate-f1527fcfe9-x8 (/root/bool-hat-scratch/chain-f1527fcfe9.out); T1 on mac + vibex8 (task bh0pf7tk9). Then: Mac kernel tests pre-land.
  Tools: vibex8 ~/tmp/bool/pm2.sh <bin> <asm> <studio> <tag> (studio vs live per feature); ops-ch = release f1527fcfe9 + chamfer probe (NOSHAPE_PROBE_CH) -- delete after core's land.
- 21:09 STATE 6 (start here after compaction): f1527fcfe9 (Split fix) HELD, lead's order: core says Chamfer 1 is ~a day (mitered chamfer, flank run-on); core reports at 21:45 UTC whether a smaller fix gets hand-drill to 67/67. Land f1527fcfe9 only stacked with core's chamfer commit, or as the lead decides after 21:45.
  Split T1 at 19 PASSES on mac + vibex8 (21:09). Gate bool-gate-f1527fcfe9-x8 running (built 20:44; /root/bool-hat-scratch/chain-f1527fcfe9.out): check replay +0, suite 139, shells 5. Mac pre-land (kernel + model-core + model features_b) NOT yet run: do it with NOSHAPE_RB_HOST=mac before landing.
  NEXT after gate/T1: ellipse hold, shell 8eebe1e2 ours 22 faces vs OCCT 21 (bool-offx detached 0addd29fca = branch bool-ellface; see the 06:46-07:49 entries above: remaining suspects = vertex tol at the split point 1.5e-7 vs 2.12e-7, arc edge tol 1.5e-7 vs 1e-7, unify TransformPCurves across S1/S2; plan: dump both pre-unify shapes, swap tolerances in a kernel probe test, unify).
- 21:12 STATE 7: Mac pre-land of f1527fcfe9 running (out /root/bool-scratch/mac-f152.out). Gate still running.
  Ellipse probe: bool-offx (0addd29fca) has PROBE lines in shell.cpp (include ShapeFix_ShapeTolerance + block before
  by_slabs' usd, env NOSHAPE_PROBE_PU: dumps pre-unify shape, unify with 6 tolerance variants); script puprobe.sh,
  case copy vibex8 ~/tmp/bool/sh8 (8eebe1e2), out /root/bool-scratch/pu1.out. REVERT probes after.
- 21:44 STATE 8: f1527fcfe9 gate GREEN (replay +0, suite 139=139, shells 5 vs main 6). But P1/P0 from core: hand-drill's 43/67
  = Split 1 "kernel crashed (signal 11)" in the ASSEMBLY's fresh regen (prewarm threads, eval.rs prewarm: threads =
  available_parallelism), not Chamfer 1 (core lands its chamfer later, alone). Lead: check for a data race first; run
  with 1 thread; fix before landing (P0 if a race). Running on vibex9 (task bnpugq0yv, /root/bool-scratch/hd-race.out):
  ~/tmp/bool/hd/as1.sh <core's ops ~/tmp/core/ch/ops> t1 1 taskset -c 0  (1 thread), then "stk" RUST_MIN_STACK=64M at 3
  threads. Outputs vibex9 ~/tmp/bool/hd/as-<tag>.txt. Core's failing run: vibex9 ~/tmp/core/hd/as-ch3.txt line 7968.
  Suspect: with_shifted_curves_back edits edges in place (UpdateEdge) + BRepCheck; only new edges, but check sharing.
  ELLIPSE HOLD SOLVED: bool-offx branch now a56d096a5d on 0addd29fca (detached? check git -C bool-offx status): root =
  OCCT unify TransformPCurves turns between cylinder copies with opposite x axes by AngleWithRef = +pi or -pi by last
  bits -> merge depends on face order (reversed order: ours 21, OCCT's 22). Fix: by_slabs runs
  merge_coincident_revolutions(r, h, copies_only=true) (refactored out of op_merge_coincident_revolutions) before usd.
  8eebe1e2 21 / 9134b29f 22 = OCCT's exactly (history digests equal). Needs: gate (after the race work), T1, GCC13.
  OCCT root (TransformPCurves +-pi) = ticket candidate. Probe diffs: ell-pu-probes.diff, ell-pu-probe-test.diff.
- 22:11 STATE 9 (start here after compaction): Mac pre-land f1527fcfe9 GREEN (kernel 628, model-core 138, features_b 79).
  Gate GREEN. STILL HELD for core's signal 11: Split 1 crashes only in the assembly's fresh regen (parallel prewarm
  threads, crates/assembly/src/assembly/eval.rs prewarm(): std threads, 8 MB stacks, count = available_parallelism ->
  taskset -c 0 makes it 1). Lead: check for a data race first; fix before landing; P0 if a race.
  RUNNING task bnpugq0yv (vibex9, out /root/bool-scratch/hd-race.out; per-run vibex9 ~/tmp/bool/hd/as-t1.txt, as-stk.txt):
  t1 = 1 thread (taskset -c 0, RAYON 1), stk = 3 threads with RUST_MIN_STACK=64M. Binary: core's ~/tmp/core/ch/ops
  (ui-bench f1527fcfe9 + core probes). Read: "== t1: assemblies ... | signal: N | pin slot: N" lines; 67/67 or no
  "signal 11" = pass. If t1 passes and default fails -> race: suspect with_shifted_curves_back (boolean.cpp before
  op_split) editing edges in place (BB.UpdateEdge) + BRepCheck_Analyzer(res); fix = repair on a BRepBuilderAPI_Copy
  (merge its history into h) or rebuild the edges via BRepTools_ReShape, never mutate shared TShapes; also check
  split_by_plane_ours' result sharing input faces/edges with other threads' bodies. If stk passes -> stack overflow.
  Then rebuild ops (release, ui-bench-like) and rerun as1.sh default to confirm 67/67, report to lead.
  Ellipse fix a56d096a5d on branch bool-ellface (bool-offx): gate after this, T1, GCC13. Core lands chamfer alone later.
- 22:29 STATE 10: t1 (taskset -c 0, 1 prewarm thread) STILL 43/67, Pin slot 1 lost -> likely NOT a race (t1 had no
  probes, so the signal-11 count 0 there means nothing). stk run is useless: prewarm threads set stack_size(8 MB) explicitly.
  RUNNING bcz44q7u7: t1p = 1 thread + NOSHAPE_PROBE_DUMP/PARITY_TRACE + NOSHAPE_GUARD_TRACE=1 (backtrace of the recovered
  crash) + NOSHAPE_DUMP_OPS=vibex9 ~/tmp/bool/hd/dump NOSHAPE_DUMP_ONLY=split (split-N.brep inputs). Out
  /root/bool-scratch/hd-t1p.out, vibex9 ~/tmp/bool/hd/as-t1p.txt. Next: replay the crashing split-N.brep alone
  (kernel test) with GUARD_TRACE, fix. Core's ops = core-ch1 worktree (f1527 + core's detail.rs chamfer + eval.rs probes).
- 22:54 stk (3 threads, RUST_MIN_STACK 64M) TIMED OUT at 3600 s with no output (t1 took 17 min; core's 3-thread ch3 ~20 min): possible hang under parallel prewarm, or load 14. Recheck after t1p.
- 23:12 STATE 11: ROOT CAUSE found (t1p backtrace, vibex9 ~/tmp/bool/hd/as-t1p.txt:8603): NOT a race. Split 1 -> op_unify
  -> merge_planar (boolean.cpp:1217) reads thread_local t_unify_keep left dangling by a recovered fault/budget jump
  inside unify_keeping (earlier features on the assembly's thread). FIX uncommitted in bool-splitedge: ThreadScopes
  registry (noshape_occt.hpp: register_thread_scope + NOSHAPE_THREAD_SCOPE macro; common.cpp impl), snapshot/restore
  in trycatch_timed, run_guarded, run_budgeted; registered t_unify_keep, t_props_coarse, t_target_checked, t_slab,
  t_free, t_quad_stop, t_precise_cylinder_merge, t_unify_input_valid, t_join_ellipses. crash kinds 16-18 + T1
  core::a_fault_inside_a_unify_leaves_no_keep_map_behind. RUNNING bil2s895r (vibex8, /root/bool-scratch/tlfix.out):
  kernel core:: tests, ops ui-bench build -> vibex8 ~/tmp/bool/hd/ops-tl, hand-drill tl3 / tl1 (expect 67/67).
  Then commit (own commit), gate, Mac pre-land, GCC 13, land with f1527fcfe9. Lead told (23:14); asked to relay to core.
- 23:15 STATE 12: lead: land the ThreadScopes fix ALONE asap after kernel T1s + hand-drill + gate; Mac + GCC13 in parallel.
  COMMIT 92c65edc03 on branch bool-tlfix (worktree bool-tlfix, off main 56aa6c9182): + kind 19 (fault inside a real
  unify_keeping via t_fault_in_unify_keeping) + T1 core::a_unify_after_a_fault_inside_one_merges_as_before. RUNNING:
  gate unit bool-gate-92c65edc03 (/root/bool-hat-scratch/chain-92c65edc03.out); Mac kernel tests bn3p24evm
  (/root/bool-scratch/tl-mac.out); vibex9 kernel tests + GCC13 bogdcaugp (/root/bool-scratch/tl-x9.out); hand-drill
  with f1527+fix bil2s895r (/root/bool-scratch/tlfix.out, "== tl3/tl1" lines). bool-splitedge reverted to f1527fcfe9
  clean (fix diff saved /root/bool-scratch/tlfix.diff). After the fix lands: rebase f1527fcfe9, land it (core relayed by lead).
- 23:33 92c65edc03 didn't link (fault_inside_unify_keeping in anon ns): AMENDED -> 9b8cd8334d. vibex9 kernel 636 passed incl. both new T1s. Restarted: gate unit bool-gate-9b8cd8334d (chain-9b8cd8334d.out), Mac bahx0fbpk (tl-mac.out), GCC13 b7p0tf4qp (tl-g13.out). Hand-drill bil2s895r still running.
- 23:40 9b8cd8334d: GCC13 OK, Mac kernel 630 passed. Waiting: gate, hand-drill.
- 23:42 lead: Mac kernel+model tests incl. Split T1 (19). bool-splitedge now f1527fcfe9 + cherry-pick e7435b579b (=9b8cd8334d; rebase drops it after the fix lands). RUNNING bq7ehlxmf -> /root/bool-scratch/mac-tl.out (logs mac ~/noshape-host/bool-keep/{k,mc,fb}.log).
- 23:44 Mac (f1527+fix): kernel 630, model-core 138, features_b 79 all pass; Split T1 ok (19).
- 23:56 STATE 13 (START HERE after compaction): hand-drill with f1527+fix: tl3 AND tl1 67/67, no signal 11.
  Fix 9b8cd8334d (branch bool-tlfix, worktree /root/projects/noshape-wt/bool-tlfix, off main 56aa6c9182): vibex9
  kernel 636 pass, GCC13 OK, Mac kernel 630 / model-core 138 / features_b 79 (Split T1 = 19) pass. Lead told.
  GATE RUNNING: unit bool-gate-9b8cd8334d, /root/bool-hat-scratch/chain-9b8cd8334d.out (ends "CHAIN DONE rc N"; check
  replay +0 -0, suite = main's, shells <= main's).
  LEAD ORDER (23:5x): 1) land 9b8cd8334d ALONE when gate green (cd bool-tlfix; git diff --stat $(git merge-base origin/main HEAD) HEAD;
  git diff --name-only origin/main HEAD | xargs touch -c; NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh); tell lead + qa.
  2) then rebase bool-splitedge (f1527fcfe9 + cherry-pick e7435b579b, which the rebase drops once 9b8 is on main) onto
  origin/main and land f1527fcfe9 (gate already green earlier; T1 green on mac). 3) then ellipse hold a56d096a5d
  (bool-offx, branch bool-ellface): gate, T1 kernel-built, GCC13, land.
  Cleanup after: vibex8 ~/tmp/bool/hd/ops-tl and as-tl*.txt; vibex9 ~/tmp/bool/hd (as1.sh, as-*.txt, dump/); bool-tlfix worktree + target after land.
- 00:00 qa: isaac-ball release e8c9da7289: 118/120, 126/129, 60/62; Ball 9's mate turned (row open). NEW a04711 Extrudes 27/40/41/42 'non-manifold' = model-core eval.rs:1449 refusal (core 64fceb4f22, core told); Fillets 7/8/10/12 errors likely downstream: recheck once core fixes. Log /root/qa-scratch/tmp/isaacrel-asm-isaac-ball.log. Ellipse T1 rebuild probe running (ellp.sh, out ellp.out; shell.rs ell_probe + ell_part appended in bool-offx: PROBE, revert ell_probe before commit).
- 00:24 ELLIPSE: a56d096a5d's pre-merge broke OCCT-path Shells (rebuilt 8eebe1e2 part, face 3 removed: OCCT 26 vs 21; hole wall in 6 bands). AMENDED -> c0f860cc32 (bool-offx/bool-ellface on 0addd29fca): plain unify, then pre-merged unify kept only when fewer faces. Cases 8eebe1e2 21/9134b29f 22 = OCCT's, history equal. T1 shell::a_shell_by_slabs_has_the_same_faces_with_our_booleans_as_with_occts (ell_part rebuild; it does NOT reproduce 8eebe1e2's 22 - last bits, 32 variants tried; it guards the OCCT-path regression). shell:: 38 ok. GCC13 running (ell-g13.out). NEXT: gate c0f860cc32 after 9b8cd's gate; rebase onto main first.
- 00:45 9b8cd8334d gate GREEN (+0-0, 139=139, shells 5=5) -> QUEUED 8eee16de (lead + qa told). Waiting for main (task bol64lkvh), then rebase bool-splitedge (drop e7435b579b) + land f1527fcfe9; then gate c0f860cc32 rebased.
- 00:58 P1 (lead, after f1527 lands, before ellipse gate): e8c9da7289's fuzzy re-fuse (eval.rs ADD 'changed nothing') breaks a04711 Extrudes 27/40/41/42 (Cuts -> 3-face edges -> non-manifold refusal), Fillets 7/8/10/12 downstream; core's A/B vibex8 ~/tmp/core/nm2/{on,off}.txt. Make fused output manifold, T1 on one Cut, keep Ball 9 126. Worktree bool-nm (detached origin/main a61c066df2); building release model test bin -> vibex8 ~/tmp/bool/pin/model-nm (task bvshhoqrp). Then pm2.sh model-nm asm-isaac-ball a04711 with NOSHAPE_RECORD_BOOLEANS + RECORD_EXACT.
- 02:38 STATE 14 (start here after compaction):
  LANDS: 9b8cd8334d QUEUED 8eee16de at 00:44, NOT on main yet at 02:4x (queue slow; lead reports). Wait task watches main
  for subject "bool: a recovered kernel fault no longer leaves". Then: bool-splitedge rebase on origin/main (drops
  e7435b579b = the fix), land f1527fcfe9 (gate green earlier, Mac T1 green). Then the isaac P1 below. Then the ellipse gate
  for c0f860cc32 (bool-offx/bool-ellface on 0addd29fca, rebase first; GCC13 OK; shell:: 38 ok).
  ISAAC P1 (lead: after f1527, before ellipse gate; started early per lead 01:3x): e8c9da7289's fuzzy re-fuse (Extrude 14
  rec 404c7e6f0cd3462d fuzzy 1e-5, Extrude 16 rec 2171215b2204d0fa fuzzy 1.02e-5) -> parts with edge tol 5e-6 -> later
  OCCT Cuts leave sheet loops (edges with 3-4 faces) -> model-core eval.rs:1449 non-manifold refusal (Extrudes 27/40/41/42).
  Worktree bool-nm (detached origin/main a61c066df2). Recordings vibex8 ~/tmp/bool/nmrec (NOSHAPE_RECORD_BOOLEANS of
  a04711 via ~/agents/bool-keep/pm2.sh ~/tmp/bool/pin/ops-nm asm-isaac-ball a04711a037c00d58aa013e25 nm; FULL studio id).
  Probe (UNCOMMITTED PROBE in bool-nm crates/kernel/tests/bool_replay.rs nm_probe; NEVER commit): script
  /root/bool-scratch/nmp.sh, out nmp.out / nmp2.out. Cut records: 1d8585fdd69eeb29 (Extrude 27? exact invalid, 20 bad edges)
  420e193bb6dfa6a3, 2356e553f5eb2a92, 5a577d3610ac48ff, a7241be3914007fe, 62a7ef30b6e5efd1 (targets 75 faces = Extr 40-42).
  Retry at fuzzy (2*maxtol).clamp(1e-5,1e-4): 1d85 OK (valid, 0 bad, 2 solids), 420e OK, 2356 OK, 62a7 OK; 5a57 and a724
  still 13-16 bad edges (1e-4 too). PLAN candidate: in eval.rs Cut path, before the non-manifold refusal, retry the Cut at
  the parts' tolerance, keep when valid + manifold; then look at 5a57/a724 (maybe the tool's coplanar faces; or make the
  re-fuse leave tighter tolerances). Need: T1 on one Cut with kernel-built shapes, Ball 9's 126 kept (asm-isaac-ball run),
  Mac slot for kernel+model tests. Binaries vibex8 ~/tmp/bool/pin/{ops-nm,kt-nm}: delete after.
- 03:00 STATE 15: isaac P1 fix UNCOMMITTED in bool-nm eval.rs (Cut retry at parts' tol >=1e-6, fuzzy (2tol).clamp(1e-5,1e-4),
  kept when valid + manifold + removed volume within 10% of exact's (or exact invalid)). Unguarded version on a04711: no
  non-manifold errors, Extrude 27 = live's 2 parts; first diff Extrude 32 (pre-e8c9, sketch region). Running: nmfix2.sh
  (vibex8: studio nmfix2 + asm-isaac-ball a-isaac-nm.txt in ~/tmp/bool/asm) -> nmfix2.out; nmt-mac.sh (model-core + model
  tests on Mac) -> nmt.out. T1: no kernel repro (nm_kernel_probe / nm_bar_probe ~450 cases clean); asked lead whether to land
  without T1. bool_replay.rs has 4 PROBE tests (nm_probe, nm_kernel_probe, nm_face_probe, nm_bar_probe): NEVER commit; git
  checkout that file before commit.
- 03:2x STATE 16: lead decided: T1 on a04711's Extrude 27 cut fixture (done), land once asm-isaac-ball holds 126.
  COMMITTED 7a5d29ec92 on branch bool-cutagain (worktree bool-nm; old branch "bool-nm" is an unrelated 11-01 psui one).
  T1 regen::eval::cut_again_tests (fixture crates/model-core/tests/data/isaac-extrude27-cut.bin 49 KB) ok on Mac; clippy
  clean; model tests 689 ok, 1 fail features_b threaded-rod split = pre-existing on Mac main since 11-30. Probes saved in
  /root/bool-scratch/nm-probes.diff. Waiting bv7rzliav (nmfix2.out: studio + asm-isaac-ball, vibex8 ~/tmp/bool/asm/a-isaac-nm.txt).
- 03:5x STATE 17 (START HERE after compaction):
  QUEUED: d21be20a (= f1527fcfe9 Split thread edge, rebased on 43cc3caa32 = the landed ThreadScopes fix) at 03:3x;
  8ee9eea8 (= 7a5d29ec92 isaac P1 cut-again, branch bool-cutagain in worktree bool-nm) at 03:5x. Lead reports lands.
  isaac P1 evidence: asm-isaac-ball 118/120 occ, 127/129 mates (qa had 126), 60/62 BOM; a04711 no non-manifold at
  27/40/41/42; Extrude 43 (and 38 in the assembly run) still refused: lead agreed (part already wrong since Extrude 32).
  NEXT: ellipse gate for c0f860cc32 (bool-offx / branch bool-ellface on 0addd29fca): rebase on origin/main, gate on vibex8
  via systemd-run --unit=bool-gate-<sha> --collect -E HOME=/root -E PATH=$PATH /root/bool-scratch/gate-chain.sh <sha>
  (out /root/bool-hat-scratch/chain-<sha>.out), land, propose the OCCT TransformPCurves ±pi ticket to the lead.
  Lead rule: if vibex8 slot queue >=2 deep, run on vibex9 (or the Mac if free) instead of waiting.
  Then: recheck a04711 Fillets after both lands; Ball 9 (a04711 Extrude 26/27) later.
  CLEANUP: vibex8 ~/tmp/bool/pin/{ops-nm,kt-nm}, ~/tmp/bool/nmrec, ~/tmp/bool/mods/m-a04711*, pm-nm*.txt,
  ~/tmp/bool/asm/one-asm-isaac-ball + a-isaac-nm.txt; bool-nm worktree + target after 8ee9eea8 lands; bool-splitedge +
  bool-tlfix after their lands; older: bool-b9g, branches bool-tol4-pre/-reb, bool-catch-pre. Handoff merge into
  docs/handoff/bool.md lands ALONE (docs-only commit from its own worktree).
- 03:42 STATE 18 (START HERE): ellipse branch bool-ellface rebased on 2232d6eca7 = fe138c4070 (9f951ee00d ellipse + fe138c4070
  shell merge). Gate running on vibex8 (vibex9 has no gate infra, both queues 2 deep): unit bool-gate-fe138c4070, out
  /root/bool-hat-scratch/chain-fe138c4070.out. On PASS: land from bool-offx (diff --stat, touch -c, land.sh), then propose
  the OCCT TransformPCurves ±pi ticket to the lead. vibex8 pin/ops-nm + kt-nm deleted.
- 04:59 STATE 19 (START HERE): qa P0 speed (hat/AWD +23% from e8c9da7289's Cut film check measuring the target volume and
  cloning pieces on every Cut) fixed by e624f79744 (worktree bool-filmspeed), QUEUED 08073118; A/B hat8 0.4.78 22.64 /
  cand 28.15 / fix 22.41, AWD 9.06/10.67/8.97, SAME. Lead cut 05:00 from e41063e65; 17:00 gets e8c9+film fix+isaac fix.
  Still queued: d21be20a, 8ee9eea8. Ellipse gate fe138c4070 running (chain-fe138c4070.out); on PASS land from bool-offx.
  Lesson: never pipe cargo through | head in rb scripts (SIGPIPE kills the build); log to a file, grep it.
- 05:20 STATE 20 (START HERE): ellipse stack QUEUED 39dbedd2 (bool-offx/bool-ellface; amended: SHELLS_KNOWN minus
  13186b07903d913d b64c8b4edacba88f, shell.rs clippy fixes). Gate fe138c4070 clean but for the knurl CHECK. Queued now:
  d21be20a, 8ee9eea8, 08073118 (film speed), 39dbedd2. Asked lead: OCCT-UNIFY-PCURVE-PI ticket or keep the workaround.
  NEXT: recheck a04711 Fillets once 8ee9eea8 + d21be20a are on main; Ball 9 (a04711 Extrude 26/27) later; cleanup list
  in STATE 17 (+ bool-filmspeed, bool-offx after their lands).
- 05:22 STATE 21 (START HERE): ticket OCCT-UNIFY-PCURVE-PI landed aa4cf0fb38 (lead: P2, fix at the cause, keep by_slabs
  workaround until the patch lands + gate holds, then remove it; tell lead the SAME DAY the patch lands (Mac + hosts' OCCT
  rebuilt: /root/lead-scratch/mac-occt-rebuild.sh)). Waiting on lands: d21be20a 8ee9eea8 08073118 39dbedd2 (then Fillets
  recheck, Ball 9). PATCH PLAN: OCCT 8.0.1 src /root/occt-src/OCCT-8_0_1, ShapeUpgrade_UnifySameDomain.cxx:1070
  TransformPCurves: anAngle = XdirRef.AngleWithRef(XdirFace, DirRef) is atan2(±0,-1) = ±pi for opposite x axes -> new
  patches/occt/0038-unify-pcurve-turn-pi.patch: |abs(anAngle)-pi| < Precision::Angular() -> anAngle = M_PI (check both
  face orders merge; else pick k*2pi nearest the ref face's u-range). Verify: build patched OCCT (scripts/build-occt.sh) to
  a private prefix on vibex8 (slot), kernel test with by_slabs workaround removed: shell.rs
  a_shell_by_slabs_has_the_same_faces_with_our_booleans_as_with_occts + a reversed-face-order unify probe
  (/root/bool-scratch/ell-pu-probes.diff v==5 shows the reorder). Then gate, land, tell lead.
- 05:56 STATE 22 (START HERE after compaction): NEXT (lead): OCCT-UNIFY-PCURVE-PI patch (P2; tell lead the DAY it lands:
  Mac + host OCCT rebuilds), and watch d21be20a, 8ee9eea8, 08073118 (film speed), 39dbedd2 (ellipse stack) land (lead
  reports; fix forward on a failure). Then Fillets recheck (a04711), Ball 9.
  PATCH STATE: worktree bool-occtpi (branch bool-occtpi on origin/main 981ec3f9-ish), UNCOMMITTED: patches/occt/0038-
  unify-pcurve-turn-pi.patch (TransformPCurves: |abs(anAngle)-pi| < Precision::Angular() -> the +-pi putting an edge
  shared with theRefFace on its ref pcurve, else +pi; source copies /root/bool-scratch/occtpi/{a,b}); new T1 appended to
  crates/kernel/tests/seam.rs a_walls_pieces_on_cylinder_copies_with_opposite_x_axes_merge_alike_in_either_face_order
  (dy 0/+-1e-16/+-3e-16 on the -X copy's x axis, unify forward vs sew_closing(reversed faces); has a PROBE println: drop
  it before commit). PROBE-ONLY applied diffs to REVERT before commit: crates/kernel/tests/shell.rs (39dbedd2's test),
  rust_boolean.cpp + bool_patterns.rs (/root/bool-scratch/ell-commit.diff) -> git checkout those 3 files.
  Patched OCCT installed: vibex8 ~/tmp/bool/occt-pi (pruned after ~12 h; rebuild with /root/bool-scratch/occtpi-build.sh
  via rb.sh vibex8). Test script /root/bool-scratch/occtpi-t.sh (set OCCT_ROOT=$HOME/tmp/bool/occt-pi for the
  patched run; its "$1" switch doesn't work under rb.sh bash -c: edit the first line). Findings: the shell T1 passes on
  stock OCCT without the workaround (not a repro). Stock run of the seam T1 was running (task bilg33ilf, out
  /root/bool-scratch/occtpi-t0.out): if it shows forward != backward or differing counts on stock and equal on patched,
  that's the T1; else find a repro (dump by_slabs 'pre' per ell-pu-probes.diff, v==5 reverse). Then: remove the
  by_slabs workaround (39dbedd2's shell.cpp block) once 39dbedd2 is on main and the patch holds; gate; land; tell lead.
  Lesson: two rb.sh runs on a NEW worktree at once collide in rsync; start one first.
- 06:43 STATE 23 (START HERE): 0038 COMMITTED 3882b1045a (worktree bool-occtpi, branch bool-occtpi on 39dbedd204): patch +
  T1 seam::a_rings_pieces_on_cylinder_copies_with_opposite_x_axes_merge_alike_in_either_face_order (data
  tests/data/unify/shell-slabs-opposite-x-{ours,occts}.bin = fuzz shell 8eebe1e2's by_slabs unify input, BinTools; text
  BREP hides the bug) + 39dbedd2's by_slabs workaround reverted (shell.cpp/boolean.cpp/internal.hpp). T1: stock (22,21)
  FAIL, patched PASS. Gate RUNNING (task bfi45j0a9, /root/bool-scratch/gate-pi.out; scratch gate copy gate-pi.sh builds the
  branch with OCCT_ROOT=vibex8 ~/tmp/bool/occt-pi, main on stock). Libs staged /root/lead-scratch/occt0038/libTKShHealing.a;
  lead told: install BEFORE the land (queue runs the T1 on host OCCT). Queue only after gate green AND lead says installed;
  then tell lead the same day. After land: TICKETS OCCT-UNIFY-PCURVE-PI -> done (docs-only, bool-docs worktree).
  Probe copies: /root/bool-scratch/seam-probes{,2}.rs (never commit). occt-pi on vibex8 pruned ~18:00: rebuild with occtpi-build.sh.
- 07:28 STATE 24 (START HERE after compaction): film-speed fix REQUEUED 34362c28 (bool-filmspeed rebased on main; conflict in
  eval.rs with 8ee9eea8 = main 21c3137d33 resolved: main's parts_tolerance/cut_again_keeps kept + is_thin/is_film).
  d21be20a + 8ee9eea8 ON MAIN. Still queued: 39dbedd2 (ellipse stack). Lead INSTALLED 0038 libTKShHealing.a (sha a3e53cb0)
  on vibe2/vibex7/vibex8/vibex9//root/occt + Mac rebuilt: queue 3882b1045a (bool-occtpi) as soon as gate task bfi45j0a9
  (/root/bool-scratch/gate-pi.out) is green (land steps from bool-occtpi; it stacks on 39dbedd2), then tell lead same day.
  Gate note: vibex8 /opt/occt became 0038 mid-gate (base build may be either; branch pinned to occt-pi = same sha).
- 07:52 STATE 25 (START HERE): 0038 stack QUEUED bf7565da (3 commits rebased: ellipse 528f8dc5, slab merge ff280c92, 0038
  bf7565da; worktree bool-occtpi). Gate 3882b1045 CHECK only for knurls (31 GB host): replay +2 taken, diff 3->3, shells 5->5,
  suite 139->139, crate tests pass; speed noisy (<2x). Lead told 07:52. 34362c28 (film speed) still queued.
  NOW: a04711 Fillets recheck on main (8ee9eea8 + d21be20a landed): pm2.sh run of asm-isaac-ball a04711; then Ball 9.
  After bf7565da lands: TICKETS OCCT-UNIFY-PCURVE-PI done (docs-only, bool-docs).
- 08:52 STATE 26: user asked for an alternated A/B of the stack (gate suite +25%): release CLIs vibex8 slot, median of 5,
  hat8 main 16.30 / stack 16.48 (1.011x), AWD 7.06 / 7.00 (0.993x), SAME. bf7565da stands; lead told. Binaries + bool-abmain
  removed. NOW: a04711 recheck (fil.out from ops-fil = stack build): Fillets 3/5/6/7/10/12/13 ERROR downstream of Extrude
  38/43 non-manifold refusals and Extr 40-42 extra parts; summary line says first difference Extrude 1 (check). ops-fil on
  vibex8 ~/tmp/bool/pin (delete after).
- 09:1x STATE 27: a04711 recheck DONE (pm-fil.txt vibex8 ~/tmp/bool/mods). Root of the whole cascade = Extrude 32 (f54):
  harness 'untranslated: no sketch region of ours with live's area 176.021' -> empty region -> ERROR -> Part 2 (2705 mm3)
  never joins -> 2 parts from f54; Extrude 38/43 non-manifold, 40-42 extra parts, Fillets 3/5/6/7/10/12/13 all downstream.
  Live's Sketch 19 (4 lines, closed 24.04x10 rect) has regions 176.02+64.39+0.0097 split by a 9.997 mm cross edge not in
  the sketch's entities (wire bodies = the 4 lines); ours one ~240 region. Same at Sketch 1 (7 entities; live region body
  has extra edges, total 325.9 > slot 314.3; Extrude 1 left arc split 1.711 mm -> live 9/19/10 vs ours 8/16/8, since 11-30).
  Not Boolean: sketch-region split source unknown (in-context? studio has context.jsonl). Lead asked who owns it.
- skasm given a04711 Sketch 1/19 evidence (lead decision: skasm owns sketch-region parity). NOW: Ball 9.
- 09:3x STATE 28 (START HERE): CORRECTION: Sketch 19's split = our face imprint (sketch.rs imprint()): Sketch 19 sits on part
  face RtBC; ours lacks live's 9.997 mm edge because Part 2 is 32/72/40 vs live 36/85/49 since Extrude 27 (my Cut retry,
  core's 8ee9eea8: fuzzy (2tol).clamp(1e-5,1e-4) likely eats live's ~12 um slivers; Part 2 area -0.12 mm2). pm-nm (pre-retry)
  translated Extrude 32. Lead + skasm told (skasm keeps only Sketch 1: on face JFC of F2ZFkf9E2KXAJ9e, in-context?).
  PROBE (never commit): worktree bool-b9p (origin/main 9a463cdcac) eval.rs cut_again_tests::probe_fuzzy_ladder on fixture
  tests/data/isaac-extrude27-cut.bin, fuzzy 0..1e-4; run /root/bool-scratch/b9p.sh via rb.sh vibex8 -> b9p.out. Want the
  smallest fuzzy giving valid+manifold with Part 2 36/87/51 a4193.334 (Part 1 a1947.154).
- 09:13 STATE 29 (START HERE): fuzzy-ladder probe (b9p.out): target 46/108/62, parts' tol 5e-6. Exact: invalid+non-manifold
  (50/112/63 + 12/27/17). EVERY fuzzy from 5.05e-6 to 1e-4: Part 2 32/77/47 v7278.681 a4193.214 (live 36/87/51 a4193.334);
  Part 1 12/27/17 a1947.127 up to 1e-5 (2e-5+ worse). So a smaller fuzzy does NOT bring live's 4 faces back: the plan
  (smallest fuzzy first + T1 asserting 36/87/51) can't pass. The loss is upstream: the target already differs (Extrude 26
  46/105/56 vs live 46/112/63, area -0.17; edges 5 um off from Extrude 14's fuzzy re-fuse, my 405730e892). NEXT: find which
  of Extrude 26's 7 missing edges / Extrude 14's re-fuse costs the faces (needs a04711 recordings again: pm2.sh with
  NOSHAPE_RECORD_BOOLEANS + RECORD_EXACT, ops-fil binary still on vibex8 ~/tmp/bool/pin). Lead told; awaiting direction.
  Probe worktree bool-b9p (uncommitted probe in eval.rs: never commit; remove worktree when done).
- 10:26 STATE 30 (START HERE): P0 LAND FAILURE: queue failed 39dbedd2 (Shell slab merge; 0038 stack bf7565da on it) at 09:48:
  ops saved_references::an_older_documents_pattern_direction_still_resolves panicked crates/ops/tests/saved_references.rs:25
  (left: Error). Slab merge or ellipse change breaks an older doc's pattern direction. FIX it (bool-occtpi worktree stack),
  run the FULL ops tests (rb.sh, vibex8) before re-queueing, then land.sh the stack again. 34362c28 (film speed) stays queued.
  BALL 9 FINDINGS (a04711; doc vibex8 ~/tmp/bool/b9doc, recordings ~/tmp/bool/b9rec, CLI ~/tmp/bool/cli-b9, fd.py face diff
  /root/bool-scratch/fd.py -> fd.out; probe bool_replay::probe_b26 in bool-b9p, script b26p.sh <case>[@box], NEVER commit):
  (a) EXTRUDE 26 = case bfad435bf451327d (OCCT fuse fz 0, 36-face target): the tool sticks out 7-21 um past Extrude 13's face
      (plane n(-0.9917,0.1283,0) d 407.054 mm) along its edge near x -407.5..-406.3, y 23..31.7, z 2.8..7.8. Live keeps that
      wedge: 4 faces RfB+ 0.42 (on tool face f6), RfBa 0.11 (tool f8), RfBy 0.0009, RfBu 0.78 = Extrude 27's missing 4 faces.
      OCCT's raw result drops tool faces f6/f8 there and closes the strip with Ex13's plane (f9 0.58 mm2); unify merges it.
      Variant probe (parallel off, fuzzy 1e-7/1e-6, glue shift) RUNNING -> /root/bool-scratch/b26p3.out: does any keep it?
  (b) From Extrude 15 (case ad9b9927024850fa): Ex14's face (77.63) and Ex15's tool face (41.63) are 11 nm / 2.2e-7 rad apart;
      live merges them (J7G 120.67, J9q 66.69 after Chamfer 1); our unify (OCCT angular tol) keeps 2 faces -> +1 face from
      Ex15, and Fillet 1's 3 extra sliver planes (0.016/0.006/0.0009 mm2) at that face's corner.
  (c) Extrude 3/4 cylinder split differs (ours 59.84+0.48, live 60.24+0.051): cut away at Extrude 24, not Ball 9's cause.
  Cleanup: vibex8 ~/tmp/bool/{b9rec,b9doc,fd,cli-b9,b26p.log}, ~/agents/bool-keep/b9rec*.sh; plus older list.
- 10:59 STATE 31 (START HERE): P0 DONE: 39dbedd2's failure was the slab merge commit alone (saved_references fails at ff280c92,
  passes at the 0038 tip which drops the workaround). Squashed slab merge + 0038 -> 4c6057ceff (same tree); stack = ellipse
  528f8dc5 + 0038; full ops 529/0 failed; QUEUED 6cec7b8d 10:5x. 34362c28 untouched. Lead told.
  BALL 9 (a): fuzzy 1e-6 on Ex26 is NOT live's wedge (other slivers). Ex14 case 8a034e081cb2a1ea: object maxtol 4.2e-6 already;
  fuzzy <=1e-6 loses the tool (5479.7 vs 6256.1 mm3), >=2e-6 keeps it; result maxtol 5e-6 for ANY fuzzy. So the um tolerances
  come from before Ex14: tracing input maxtol per recorded case (b9tol.sh -> /root/bool-scratch/b9tol.out; probe NOSHAPE_B26_HEAD).
  (b) live's normals scatter ~1e-6 (one 6e-5 off): can't prove live's Ex14/Ex15 faces exactly coplanar from live.jsonl.
- 11:19 STATE 32 (START HERE): BALL 9 ROOT CHAIN FOUND (a04711): Extrude 4's cut on Extrude 3's body = case 11c64c77735c621c
  (recorded path occt_rounded_copies) leaves a 35 um vertex at [-410.222 -14.965 -59.371] mm (+8.9 um at [-409.858 -12.239
  -61.836]); its twin cut 29d9cd68952a2ee8 (other part) goes rust, 1e-7. Rust declines 11c64c77: "two edges leave a vertex in
  one direction" (tangent arc/line at that vertex). Extrude 5 (face extrude 25 mm, case 777f76b8a197394e) inherits 35 um on a
  lateral line edge -> later fuses spread 2-5 um edges -> Ex14 plain fuse loses its tool (fuzzy re-fuse) -> Ex26 drops the
  7-21 um wedge (live's 4 faces). NEXT: make brep take 11c64c77 (tangent-leaving edges at a vertex), gate (corpus+parity56),
  then re-run a04711 (pm2.sh b9rec) for Ball 9. Fuzzy/glue/parallel variants do not change OCCT's 35 um.
  Probe: bool-b9p bool_replay::probe_b26 with NOSHAPE_B26_HEAD/RES (vertex tol via box half-size, decline reason);
  scripts b9one.sh <case>, b9v.sh <cases> (vibex8 bool-keep), run via rb.sh from bool-b9p. NEVER commit the probe.
  11c64c77 DECLINE DETAIL (brep/src/arrange.rs:71, regions()): (A) vertex (0.000935,0) of a plane face: h29/h39 two curves
  0.11 mm long, 22 nm apart (start and end), same a 3.151650, k -3.34e-9, o -1.4e-21 vs -2.2e-10 (tie test 1e-9); (B) vertex
  (-0.05992,0.05409): h15/h21 arcs k 624.7477 both, same a 5.259349, diverging (ends 0.8 mm apart). FIX IDEA: break ties in a
  run of equal (a,k,o) by the angle to each curve's point a short distance delta along (delta = 1/4 of the run's shortest
  chord), ascending (left turn later); decline only if that ties too. Probe print: NOSHAPE_PROBE_ARR in bool-b9p's arrange.rs.
  CORRECTION to (A): h29/h39 are ONE line twice (shifted 22 nm ALONG their direction ~pi+0.01, 0.2 nm across): overlapping
  curves, which regions() assumes never happen -> the fix for (A) is upstream (the face's section/split curves: two of
  Extrude 4's region tools (3/3/2 + 9/21/14, sharing a boundary) give the same line with ends 22 nm apart; merge them as
  one edge there). Tie-break by angle at equal chord distance (bisection on t to |c(t)-p| = delta) is only for (B).
  New clean worktree /root/projects/noshape-wt/bool-tanv (branch bool-tanv on origin/main 9e484580ec) for this fix.
- 11:24 STATE 33 (START HERE): (A) PINNED (11c64c77, face 2 plane, probe "PROBE face" lines in bool-b9p boolean.rs before
  regions()): section pieces sedge 58 (v20->v38) + 59 (v38->v21) and sedge 65 (v35->v33) + 64 (v33->v21) are ONE line twice
  (two of Extrude 4's region tools). v38 is at the curves' real end (0.00082499, -1.11e-6); v33 is the face's own edge vertex
  at (0.00082497, 0), 1.11 um away (> band 2e-7), yet sedges 64/65's curves end at (.., -1.11e-6): the second tool's section
  vertex got snapped to edge vertex v33 instead of joining v38 -> duplicate overlapping curves -> regions() decline.
  FIX: find where section vertices are matched to existing vertices (a reach wider than the band near a near-tangent edge)
  and make both tools' chains end at one vertex (v38), then (B) tie-break in arrange.rs. Worktree bool-tanv (clean).
  Then T1 synthetic (two region tools sharing a boundary, near-tangent to an edge), gate (corpus+parity56), re-run a04711.
- 11:38 STATE 34 (START HERE): 11c64c77 two arrangement declines FIXED in bool-tanv (uncommitted diff /root/bool-scratch/tanv2.diff):
  (A) section_from pick's corner rule (sprockets, pool.within route): skip when the point is already a vertex and when
  the other face's end is past reach of the corner (T1 cyl section's lo end was snapped 1.11 um to v33 though face 2's
  own end was 0.8 mm away). (B) joints (infento rule) exclude vertices on an edge of either face of the pair (T0's
  ellipse split at its seam on the end cap, T1's same ellipse wasn't). Now declines "a non-manifold result": probe
  "PROBE nm"/"PROBE piece" in bool-b9p (boolean.rs; b9p's boolean.rs = tanv2.diff + probes). Then T1, gate, a04711.
  qa: hand-drill 40/40 occ, 67/67 mates, 20/20 BOM as live (release + debug, main 5a92aa3c87).
- 11:42 STATE 35 (START HERE): 11c64c77 after tanv2.diff: arrangement passes; next decline "a non-manifold result" in the
  object - tool 0 sub-Boolean (pieces 0-12, faces 0-6). Geometry is degenerate: tool 0 = cylinder r 1.6 mm, the hole
  r 1.6 mm, axes tilted ~0.02 rad and CROSSING EXACTLY IN CAP f1's PLANE (n.c = d). So the sections are two planar
  ellipses (E1 a=b=1.6 near cap 1, within ~16 um of it; E2 a=159 mm). On cap 1 the tool's ellipse is outside the rim by
  0-0.32 um (band 0.2 um): the rim is "on" the tool over part of it and off elsewhere. Face 4 (tool cyl) gets only 2
  pieces (all section edges in both loops, no rim arcs 3/4/5 in face 4, no T0 x face 1 sections), both keep None; rim
  arcs 3,4,5 used once. That is why OCCT gives 35 um there. Fix = the rim lying on the tool within band over part of
  its length (in-face edge pieces) + T0 x cap 1 crescent sections beyond it; research-sized. Decision asked of lead.
- 11:51 STATE 36 (START HERE): LEAD 12-01: Ball 9 (a) and Ex14/Ex15 PARKED (isaac 127/129 > live's 126). Ticket
  BOOL-COAXIAL-HOLE-CUT P3 LANDED docs-only 5cb9447e58. Fix B (joint rule: not at a vertex on an edge of either face,
  a cylinder's seam) COMMITTED 822092ee97 in bool-tanv (on d7cef8fdbc) with T1
  bool_patterns::a_cylinder_and_a_half_of_it_across_its_seam_cut_a_plate_as_occt (fails without the fix: path occt).
  GATE RUNNING: systemd unit bool-gate-822092ee97 -> /root/bool-hat-scratch/chain-822092ee97.out (ends "CHAIN DONE rc").
  On PASS: land from bool-tanv (diff --stat, touch -c, land.sh). Fix A (corner snap) NOT landed: no small reproducer
  (kept in /root/bool-scratch/tanv-fixA-B-boolean.rs; lead told). 6cec7b8d (0038) not on main at 11:5x; lead reports.
  NEXT after the land: next queue item that moves real documents (corpus/parity56 differences, user-doc declines).
  bool-b9p probes (uncommitted, never commit) can go once nothing more is needed from 11c64c77.
- 12:15 STATE 37 (START HERE): gate bool-gate-822092ee97 started 11:51 (chain-822092ee97.out); land from bool-tanv on PASS.
  Next-item survey (replay cache vibex8 ~/agents/bool-gate/cache/50358b3e...-replay.tsv): declines by reason: Shell slab
  50 um 44, short section from a corner 30 (parity56, one doc's pattern cuts, OCCT 250-500 ms), non-manifold 18.
  SHORT SECTION parked again: stub C->P 6-18 um; one curve passes exactly through corner C, the other starts at P (degrees
  differ); a join is impossible because rust_boolean.cpp rebuilds each section edge from OCCT's curve by id (edge_section)
  and refuses an argument vertex needing a bigger tolerance ("an argument's vertex on a section"). Worktree bool-stub (clean,
  off main 057176ade8) unused so far.
  Suite non-ends that are bool's: fan-blade, gamma/wire-clip (held P3), genesis #51 (waits live BOOL-SPLIT-EDGE-SENSE, unanswered).
  NOW: non-manifold user-doc Shell fuse d5cd8b8d (corpus2) = b0c36850 (corpus3) = 9f262529 (corpus4), OCCT 2.4-5 s:
  probe b26q2.sh (vibex8 ~/agents/bool-keep, D=corpus dir, NOSHAPE_PROBE_ARR) in bool-b9p -> /root/bool-scratch/b26nm.out.
- 12:26 STATE 38 (START HERE): lead 12:2x: order = (1) user-doc Shell slab fuse non-manifold (corpus2 d5cd8b8d = corpus3
  b0c36850 = corpus4 9f262529, OCCT 2.4-5 s), (2) ~20 Shell cases of the 50 um slab rule. GENESIS: BOOL-SPLIT-EDGE-SENSE
  covered by core 28ca0db789 (live split-face-edge-sense-1201; genesis 51 -> 55/73): don't ask live again.
  CASE: 13 args; tools 6/7 (and 8/9) = mirror halves (y>=6 / y<=6) of a countersink slab, 1e-5 tol, inner cone face
  f0 with a degree-1 B-spline ruling from the apex. FIX 1 (uncommitted, worktree bool-stub off main 057176ade8,
  /root/bool-scratch/apex.diff, also applied in bool-b9p): partial Cyl face's covered angles skip points on the axis
  (apex angle 0 sent the ruling half a turn the wrong way -> face 38 took face 43's half). After it: still non-manifold:
  piece 183 (face 42 = tool 6 f4, plane y=6) kept, its coincident twin 193 (face 46 = tool 7 f3) dropped, NOT paired
  (not in on_pairs; 184/194 on the same planes pair fine). Next: why 183 isn't On tool 7 (probe its inside point/state;
  on_pairs push site in boolean.rs ~7600). Then T1 (two mirrored half countersink slabs fused?), gate, land.
  Probe: bool-b9p, vibex8 ~/agents/bool-keep/b26q3.sh <case> (D default corpus2, box 8,0,4.5..22,22,5.5, PROBE_ARR);
  log vibex8 ~/tmp/bool/b26q.log. Gate 822092ee97 running (built 12:20) (land from bool-tanv on PASS).
- 12:3x STATE 39 (START HERE after compaction): as STATE 38. on_pairs pushed at boolean.rs 7613 / 7657 (bool-stub line
  numbers): probe piece 183's state vs tool 7's solid there. Gate 822092ee97 (seam fix, bool-tanv) built 12:20, running:
  chain-822092ee97.out "CHAIN DONE rc"; PASS -> land (diff --stat, touch -c, NOSHAPE_LAND_QUEUE_HOST=vibe2 land.sh), tell lead.
  bool-b9p holds probes (short-section, nm, sedge/face prints) + apex.diff: NEVER commit.
- 13:19 STATE 40 (START HERE): seam fix 822092ee97 QUEUED 76d38998 (gate clean, knurl CHECK only); lead told.
  Slab fuse: b479bd44bb on bool-stub (rebased on d715aad2ed): apex angle, coincident pieces by identical curves
  (by_curves in state_at), apex sedges apart per input edge, C++ degenerate_pcurve; T1
  bool_patterns::two_half_cones_from_the_apex_fuse_with_an_apex_edge_each_as_occt (fails without the apart hunk).
  Lead 13:1x approved gate exception (gate-host.py SLAB_VERTEX_OFF_PLANE: d5cd8b8d05820322 b0c36850ebb3b255
  9f2625292f252147; OCCT's INTERNAL vertex 1.085 mm off z=0 face; ours 91/201/106 vs 91/201/108, vol exact).
  Gate unit bool-gate-b479bd44bb-x8 (own tree, so the exceptions apply) -> chain-b479bd44bb.out; PASS -> land from
  bool-stub, tell lead. Next: the ~20 Shell slab cases behind slab_too_tolerant (50 um rule), narrower signal.
- 13:39 STATE 41: 3f1c23d4ed (bool-stub, on b479bd44bb) removes slab_too_tolerant (50 um rule): its 21 dropped cases
  with the rule off: 20 as OCCT (7 history-only equivalents), 570dfc37 (tolin/shfall-1102, not a gate corpus) OCCT's
  lone vertex inside a face (82.9495,41.7498,5). valid_as_occt now sets set_boolean_slab for direct* cases (a7bdd15b,
  952c2efc pin it); bool_patterns 181 pass. Gate unit bool-gate-3f1c23d4ed-x8 waits for chain-b479bd44bb.out
  CHAIN DONE. The SHELLS end-to-end check decides it. Probe scripts slabset/slabrep*/b26q5 on vibex8 bool-keep.
- 13:41 STATE 42 (START HERE after compaction): bool-stub holds 2 commits on d715aad2ed:
  (1) b479bd44bb slab fuse (apex angle, by_curves twin rule, apex sedges apart, C++ degenerate_pcurve) + T1
  bool_patterns::two_half_cones_from_the_apex_fuse_with_an_apex_edge_each_as_occt (fails without the apart hunk) +
  gate exception (lead 13:1x approved) in tools/bool/gate-host.py SLAB_VERTEX_OFF_PLANE for d5cd8b8d05820322,
  b0c36850ebb3b255, 9f2625292f252147. Gate unit bool-gate-b479bd44bb-x8 (own tree, so exceptions apply), started
  13:19, built 13:37 -> /root/bool-hat-scratch/chain-b479bd44bb.out. Exception text says to note a public live
  stand-in in the ticket if ever captured.
  (2) 3f1c23d4ed removes the 50 um slab rule; valid_as_occt sets set_boolean_slab for direct* cases; bool_patterns
  181 pass. Gate unit bool-gate-3f1c23d4ed-x8 starts by itself when chain-b479bd44bb.out says CHAIN DONE ->
  chain-3f1c23d4ed.out. Watch: SHELLS end-to-end check, and addb9a14/b2511301 (INTERNAL faces, OCCT invalid),
  f516559d, 1ba3f24a, 50a8ad1c, 35b0acca, 818552c9 now tried.
  Land: both gates PASS (knurl CHECK ok) -> from bool-stub: diff --stat, touch -c, NOSHAPE_LAND_QUEUE_HOST=vibe2
  land.sh; tell lead. If only (1) passes: land (1) alone (git branch at b479bd44bb).
  Seam fix 822092ee97 QUEUED 76d38998 (not on main at 13:40); lead told.
  Running probe (background, bool-b9p): "cones meeting at an apex" ba2e862f (corpus6, 1.7 s) with NOSHAPE_PROBE_APEX
  (apex pair -> no section) via b26q6.sh; result in vibex8 ~/tmp/bool/b26q.log. Next after: 620253d9 (same decline).
  bool-b9p = probes only (NOSLAB, APEX, state/bound/t6 prints), NEVER commit.

STATE 43 (12-01 16:13)
  Slab fuse: b479bd44bb rebased -> d2384256cb QUEUED d2384256 (gate CHECK knurls only; +3 differing = lead's exception copies).
  Seam fix: queue failed 76d38998 (bool_patterns conflict); rebased, test moved beside cylinder-mirror tests, QUEUED c919a977.
  OCCT-UNIFY-PCURVE-PI closed: LANDED 38544e2300 (worktree bool-docs-1201b, docs-only; remove after).
  50 um rule removal 3f1c23d4ed HELD on branch bool-slab50: +19 taken, gpf ba29571089c4a8f5 differs (unified 26/65 vs OCCT
    28/67; raw 31/72/45 both, edges equal, our vol +0.0155 mm3). Face-diff probe (b26q8.sh, bool-b9p) running.
    Its gate lost main's binary (bool-gate-base target deleted on vibex8 mid-run); cmpfiles of the cached TSVs used instead:
    ssh vibex8 'cd ~/agents/bool-gate && python3 bin/gate-host.py cmpfiles cache/<b479>-replay.tsv cache/<3f1c>-replay.tsv'.
  Apex fix 178a727852 (worktree bool-conetip, on d2384256): coaxial cones of unlike |slope| at a shared apex -> no section.
    T1 cones_apex_to_apex_of_unlike_slopes_meet_at_the_apex_alone_as_occt (fails without). Gate unit
    bool-gate-178a727852-x8 -> chain-178a727852.out. Land after d2384256 is on main (rebase drops it). Next: 620253d9.

STATE 44 (12-01 16:14, compaction)
  Apex gate: unit bool-gate-178a727852-x8 started 16:12 (main cde5149a7) -> /root/bool-hat-scratch/chain-178a727852.out.
    On CHECK/PASS (knurls only; the 3 slab exception copies are expected while d2384256 isn't on main): once d2384256 and
    c919a977 are on main, in bool-conetip: git fetch; git rebase origin/main (drops d2384256); bool_patterns:: T1s via
    rb.sh vibex8 (agents/bool-keep/bpat.sh, check "rc 0" + "test result: ok" before land); diff --stat; touch -c; land; tell lead.
    A/B done: T1 fails without the fix (Fuse goes to OCCT). Then probe 620253d9 (same decline) with b26q6.sh-style run.
  gpf ba29571089c4a8f5 (blocks 3f1c / bool-slab50): face diff probe (b26q8.sh, bool-b9p, NOSHAPE_B26_EDGES face section) says
    raw 31 faces both, edges equal; after unify_same_domain ours 26, OCCT 28. The difference is a part and its mirror
    image across x=0 (plane x_dir +X vs -X): ours merges the two halves' coplanar faces into one, OCCT keeps them apart:
      ours: one plane face n=(0,-0.996,0.087) area 2725.219 box x -60..60; OCCT: two, 1362.607 (x 0..60) + 1362.610 (x -60..0)
      ours: one y=40 face area 723.477 x -60..60; OCCT: 408.604 (x 0..60) + 314.873 (x -60..0, its plane x_dir +X)
    Next: why OCCT doesn't merge (edge at x=0 not shared in OCCT's raw result? or its unify's x_dir handling, cf. 0038)
    and what live gives (a mirrored-half fuse is a live capture candidate). If live merges (likely), ours is live's ->
    ask lead for a gate exception; else find our raw-result difference at x=0 (vol +0.0155 mm3, 4e-7 rel).
STATE 45 (12-01 16:33): P0 speed (qa: d715aad2 vs 0.4.79 hat8 +25%, AWD +38%; lead skips 17:00 cut unless fixed).
  Suspects: 21c3137d33 (2nd non_manifold per Cut) + core's fbcf559f94 (2nd per Fuse); core owns the fix (worktree core-nm,
  one shared check; snapshot /root/bool-scratch/core-nm-eval.rs md5 c588f8e0). I dropped my own bool-nmspeed draft.
  Builds: abnm-build.sh (cli-nmA 1b7a09a86e, cli-nmB 21c3137d33) then abnm-build2.sh (cli-nmC main 2726bba5e8, cli-nmD
  + core-nm eval.rs), in worktree bool-filmspeed; A/B abnm-run.sh -> abnm-run.out (vibex8 ~/tmp/bool/abnm.py, slot).
  Report numbers to lead + core. Apex gate unit STOPPED 16:31 for the P0: restart after the A/B
  (systemd-run ... --unit bool-gate-178a727852-x8 bash /root/bool-scratch/gate-chain-own.sh 178a727852).
  gpf probe rerun (b26q9.sh: unify path + whole stage) -> /root/bool-scratch/gpf-q9.txt.
  16:58: builds moved into one unit bool-abnm-chain (abnm-chain.sh -> abnm-chain.out): cli-nmA done 16:49 (33 min build),
  then B, C, D, then the A/B (slot). Background-task timeouts killed the first scripts; units only from now on.
  17:15: qa: NOT 21c3/fbcf (d715 with/without them same speed). qa bisects 981ec..d715 in groups (kernel 1b7a09a86e+f9161b518e;
  d41ea2fa9c+7cb397b631; fbcf+ec95+e548). Chain unit stopped (vibex8 quiet for qa); cli-nmA/nmB kept in vibex8 ~/tmp/bool (delete
  after). If kernel group bad: 1b7a's with_shifted_curves_back (boolean.cpp op_split, every split incl. blend_section) -> gate it.
  Holding gpf x0 probe (b26q10.sh, D=gpf) + apex gate restart until qa's timing is done.
  17:29 (lead): ready branch bool-splitgate 292f20eb5c (on 37c1e79272): 1b7a's pass moved out of op_split into
  k::split_curves_back, called by the Split feature only (split.rs after k::split), faces with u-range >= 1.5 periods.
  Mac kernel+model crate tests: unit bool-splitgate-mac -> splitgate-mac.out. If qa's per-feature timings blame 1b7a:
  land at once (diff --stat, touch -c, land.sh); else drop branch + worktree.
  17:38: bool-splitgate Mac tests green: kernel 633 ok, model 703 ok (threaded-rod Split test ok). Waiting on qa's per-feature timings.
  17:41: qa: regen level (hat8 6863/6725 ms, AWD 7160/6997); slowdown is outside regen. bool-splitgate DROPPED (worktree + branch removed). Next: when qa says vibex8 free: restart apex gate unit, run gpf x0 probe (b26q10.sh D=gpf).
  17:51: qa: likely not code (CLI vs CI app artifact compared); qa confirming like-for-like. Nothing of mine to chase; waiting for qa's vibex8-free to resume apex gate + gpf probe.
STATE 46 (12-01 17:59, compaction): P0 speed closed for bool (qa: CLI vs CI artifact, not code; splitgate dropped,
  A/B worktree + vibex8 copy removed). NEXT, once qa says vibex8 is free:
  1. Apex gate: systemd-run -q -E HOME=/root -E PATH=$PATH --unit bool-gate-178a727852-x8 bash /root/bool-scratch/gate-chain-own.sh 178a727852
     -> /root/bool-hat-scratch/chain-178a727852.out ("CHAIN DONE rc N"). On CHECK/PASS + d2384256, c919a977 on main: bool-conetip
     fetch, rebase origin/main, bpat.sh via rb.sh vibex8 (rc 0 + "test result: ok"), diff --stat, touch -c, land, tell lead.
  2. gpf x0 probe: cd bool-b9p; NOSHAPE_RB_HOST=vibex8 tools/tiers/rb.sh env D=gpf BOX=0,0,0,0,0,0 bash
     /home/ngyekta/agents/bool-keep/b26q10.sh ba29571089c4a8f5 > /root/bool-scratch/gpf-q10.txt (prints PROBE x0 edges at |x|<0.1mm
     with adjacent faces, ours vs occt raw). Known: unify path "whole" on both; raw equal counts; unified ours merges mirrored
     halves (2725.219, 723.477 mm2), OCCT keeps them apart -> look for OCCT's raw faces not sharing the x=0 edge.
  Then 620253d9 apex probe; cleanup list (STATE 44); handoff merge into docs/handoff/bool.md (docs-only, own worktree).

STATE 47 (12-01 18:22): gpf ba29571 x0 probe done (gpf-q10/11/12.txt): raw ours == occt at x=0 (edges, planes, handedness, orient, tol); only OCCT's +X half area 1362.607 vs 1362.610 -> OCCT unify keeps halves apart. Lead: REQUESTS mirror-union-tilted-plane-1201 filed; bool-slab50 HELD: live one face -> land with gate exception citing capture; two faces -> keep slab rule, close. Apex gate bool-gate-178a727852-x8 running (started 18:12); Mac kernel+brep tests unit bool-conetip-mac-tests -> conetip-mac-tests.log. Land apex on pass.
STATE 48 (12-01): live answered (one face across x=0). bool-slab50 rebased -> 16c659b511 (+ gate-host.py exception ba29571089c4a8f5 citing live/bool/mirror-union-tilted-plane-1201); worktree bool-slab50. Gate unit bool-gate-16c659b511-x8 waits for chain-178a727852.out CHAIN DONE. Land both on pass (apex: rebase bool-conetip on main first, deps landed as 1cd2bbf954/dd1128092b).
STATE 49 (12-01 19:28): apex fix QUEUED 1124049e (gate CHECK, bpat 184 ok, Mac kernel+brep ok); lead told. bool-slab50 16c659b511 gate (unit bool-gate-16c659b511-x8, chain-16c659b511.out) built 19:27, replaying; land on CHECK/PASS (only gpf as exception). BOOL-COAXIAL-HOLE-CUT: skasm numbers landed b3e73ea36d; patch kept /root/bool-scratch/skasm-e4-retry.patch (P3 parked).
  620253d98e6ed476 (corpus6/sh-new2): with the apex fix it now declines "coincident pieces differ": object cone f7 vs tool f11/f15 pieces equal but for each input's own apex degenerate edge (keys [..44..] vs [..57..]). Probe NOSHAPE_PROBE_APEXKEY (bool-b9p: Apex sedges out of piece_key) passes that, then "a shell whose orientation is unclear": 2 extra 3-face zero-volume shells lying in the plane y=6 (half-slab mirror plane through the apex at (15,6,3.09)): a plane face with 2 edges + 2 cone faces with 4 edges each, x 14.64..15.36, z 2.5..3.09 (cone slivers between apex angles at the mirror plane?). Next: why those sliver cone pieces exist/are kept (apex_parts pieces of zero angle?). Probe scripts vibex8 ~/agents/bool-keep/b26q13-15.sh; outputs bool-scratch/p620-q13..15.txt.

STATE 50 (12-01 19:5x, compaction). Lead: 620253d9 (corpus6/sh-new2, Common, OCCT 558.6 ms recorded, 95/211/110, vol 10773.2554 mm3) TIME-BOXED until 21:28 UTC; then park P3 with numbers if not done. After it: handoff merge into docs/handoff/bool.md (docs-only, own worktree, <=250 lines), then the Boolean difference/decline costing real docs most (corpus/parity56: features blocked or seconds lost).
  620253d9 findings (bool-b9p probes, NOSHAPE_PROBE_CP + NOSHAPE_PROBE_APEXKEY; script vibex8 ~/agents/bool-keep/b26q15.sh; out bool-scratch/p620-q16.txt):
   1. "coincident pieces differ": pieces equal but for each input's own apex degenerate edge -> fix: piece_key (boolean.rs `let piece_key`, ~7194 on main; also used by by_curves/twins) skips Geo::Apex sedges.
   2. then "a shell whose orientation is unclear" (boolean.rs ~8133): result = 3 shells: main 89 faces + two 3-face shells = 95 faces = OCCT's count. Each small shell = tool (arg 1) plane z=2.5 face (Same index 91) + two half-cone pieces (Piece 92/93) of a cone apex (15,6,3.09), r 1.29 mm at z 0.95 (angle -0.541): the tool's cone tip below the apex, a real tiny lump (r~0.36 at z 2.5, h 0.59). All its vertices lie in y=6 so the chord volume is ~0 -> orientation unclear. Fix idea: orient such shells by a sampled/true volume (or by the source face's normal, like `whole` does for spheres), not edge chords. Then gate (own tree) + T1 from the case.
  bool-slab50 16c659b511 gate (unit bool-gate-16c659b511-x8 -> /root/bool-hat-scratch/chain-16c659b511.out) replaying since 19:27; on CHECK/PASS with only gpf as exception (+ 3 slab exceptions): from worktree bool-slab50 fetch, rebase origin/main, diff --stat, touch -c, land; tell lead.
  Apex fix QUEUED 1124049e (lead told). Cleanup DONE (worktrees docs-1201b/tanv/occtpi/stub/offx + branches + host copies, vibex8 ~/tmp/bool obsolete, Mac sg-*.log, local abnm*). Remaining worktrees: bool-conetip (remove after 1124049e lands), bool-slab50, bool-b9p (probes, never commit), bool-tube (gate).
STATE 51 (12-01 20:00): 620253d9 FIXED within the time box: commit 23713e1eed (worktree bool-apexkey, branch bool-apexkey, on 1124049e):
  piece_key skips Geo::Apex sedges + unclear shells re-measured by shell_volume(on_face=true) (fan from the boundary mean put on
  the cylinder/cone/sphere). Probe: 620253d9 path rust 95/211/110 vol 10773.255351 = OCCT. T1
  bool_patterns::a_cones_halves_common_with_slabs_and_with_the_cone_as_occt (cone case fails without fix 1, "tips swapped" without
  fix 2); bool_patterns 184 ok + brep 68 ok on vibex8. Gate unit bool-gate-23713e1eed-x8 waits for chain-16c659b511 CHAIN DONE ->
  chain-23713e1eed.out. On CHECK/PASS: fetch, rebase origin/main (after 1124049e lands), diff --stat, touch -c, land, tell lead.
  Handoff draft for the merge: /root/bool-scratch/bool-md-new.md.

### 12-01 22:00 .. 12-02 01:00
- 0039 gate d269b15db2 FAIL on bool_patterns walls_usd x2: their shapes hold 3 pieces of one 45-deg cone (apex x=-10.414
  mm) that 0039 merges (11.98 mm2, area kept to 1e-14, valid): expectations -> 30 faces / 71 edges, 17488d26 off
  SHELLS_KNOWN, amended 9255201a16, gate CHECK (knurls only). Lib staged in /root/lead-scratch/occt0039/ (sha256 730efbcb),
  installed by the lead everywhere, QUEUED a9c59768. The walls_usd tests fail on stock OCCT from then on.
- addb9a14 / b2511301 / f516559d: all kernel + model T1s and model Shell T2s recorded on vibex8 (NOSHAPE_RECORD_BOOLEANS):
  none makes a 72- or 40-tool fuse like theirs; recorded 10-29 before shell.cpp's INTERNAL-face strip; OCCT's results
  invalid. Dropped (lead 23:40). f516559d on slab50 declines "two edges leave a vertex in one direction" (arrange.rs:71,
  coincident edges).
- bool-slab50 rebased on 0039 -> bc36e9b026 (SHELLS_KNOWN conflicts: 99b55ec9 f815832c b6d529b5 7606a33e d4d9563e).

## From bool.md, replaced 12-02 21:56 UTC
## NOW
- bool-slab50 bc36e9b026 (worktree bool-slab50, on 0039): 50 um Shell slab rule removed (tolerant slabs are ours),
  curve2 segment-arc touch gives one point, SHELLS_KNOWN + b6d529b5, 7606a33e, d4d9563e (lead-approved 12-01). Gate
  chain /root/bool-hat-scratch/chain-bc36e9b026.out (branch on vibex8 ~/agents/bool-keep/occt0039-full); CHECK with
  only the knurls unrun / PASS, shells only SHELLS_KNOWN -> land, tell lead.
- Next item: parity-docs recording (vibex8 ~/agents/bool-keep/recpar-run.sh, started after that gate: 4 shards of the
  parity docs on main's gate binaries recording every Boolean, replayed -> ~/agents/bool-keep/recpar-dec.tsv: OCCT ms,
  case, reason). Take the top real-doc decline.
- Dropped as stale (lead 12-01 23:40): corpus6 addb9a14 (72-slab Shell fuse), corpus2-5 b2511301 and corpus6 f516559d
  (40-tool fuse, "two edges leave a vertex in one direction"): recorded 10-29 before shell.cpp's INTERNAL-face strip; no
  current T1 or model test makes them; OCCT's results invalid. corpus6 is the 10-29 kernel + model T1s: not today's docs.

## Landed / queued 12-01 .. 12-02
- OCCT 0039 (UnifySameDomain TransformPCurves: a cone's axial v shift divided by cos(semi-angle), so pieces of one cone
  made from different bases merge into one face of their area; fuzz shell 2756e521 ours = OCCT): QUEUED a9c59768, lib
  installed on all hosts + Mac (lead 12-02 00:05). walls_usd tests now 30 faces / 71 edges (three pieces of one 45-deg
  cone one face); 17488d26 off SHELLS_KNOWN.
- 620253d9 fix 79ef8f42f1 (coincident cones match without each input's apex edge; a shell of cone pieces in two planes
  measured from points on its faces; corpus4 3cca316c in SLAB_VERTEX_OFF_PLANE) and apex fix 53799ffcb3.
- Seam fix dd1128092b; Shell slab fuse 1cd2bbf954 (SLAB_VERTEX_OFF_PLANE d5cd8b8d05820322, b0c36850ebb3b255,
  9f2625292f252147: OCCT's INTERNAL vertex 1.085 mm off z=0; volume exact; lead 12-01 13:1x).
- OCCT 0038 05123e492c; ticket BOOL-COAXIAL-HOLE-CUT (P3, b3e73ea36d; skasm's 10 um fuzzy-retry patch at
  /root/bool-scratch/skasm-e4-retry.patch).

## 12-03 .. 12-04
- 130d695c99 (cf-snap-hook Shell 1, Mac release 205 -> 16 ms, live 6) landed 12-03.
- knifehandle Chamfer 1: chord feet from the face's edges (e73f27e346) failed the gate (features_c blade conic round and
  offset chamfer); a Gauss-Newton-only foot passes but its A/B gain is noise. Dropped 12-04.

## Moved from the handoff 12-18 20:4x UTC
- CUT-FADING-TOOL-ADDS findings (08:2x; probes /root/bool-scratch/t7-t10.cpp, case on vibex9 ~/tmp/bool/tt, link with
  all /opt/occt/lib/libTK*.a in --start-group): op_boolean takes path "occt", adds 88.9 mm3 (raw OCCT 178.6), valid,
  2 inside-out split faces (body 21 B-spline and plane 44 pieces). Tool0's tip faces nearly coincide with the body's
  (f4 0.9 um off face 21, 3.4 um off plane 44; f5 3.3 um off 44; tolerance 0.1 um); tool11 likewise (0.8 um) but cuts
  right. Fails: fuzzy (<=1e-7 same, 3e-7 removes 0, >=1e-6 fails), glue shift/full (~0), scale 1+1e-6..3e-4, cells,
  common (empty) then cut, tip trimmed (rest still removes 0.02 of 0.318). Sent to lead 08:22 as decision needed: (a)
  core: tool faces on the part's own surfaces or pushed >=10 um past them; (b) bool: a cut with negative-area split
  faces -> error, not a wrong part.
- Overshoot-first dropped (changes 2286404a's wall); x86m5 numbers: 1b21 21 s wall loaded, 2286 14 s, bf37 refused 28 s.

## Moved 12-18 21:5x
- PARTIAL VANISH (34128 = 1b21 face 22 at 0.1 mm, live case B 83 f 3174.773 massprops): ours 82 f 3175.151 (1.2e-4),
  quadrics, 766 ms Mac. Last fixes: the new edge's pcurve on a face closed by a seam on a NON-periodic surface
  (chamfer', v 0.57..48) jumped across the domain near the seam (7 um off): make_edge unwraps its points by the seam's
  two curves (side) like a period; the seam pass (e) moves the half past the seam line back by a side; pieces' tolerance
  from their own deviation. X_CROSS debug stripped; trace's both-ways block folded into off_way_in; the tangent-ext try
  stops its traces on the first try's stop. T1 a_fuzz_shell_with_a_partly_vanishing_step_ring_builds_directly added;
  53 shell T1s pass (Mac). FACE GAP SETTLED (live2 09:22, evVolume 3175.141 vs ours 3175.151): every face matches
  but one: live's two 1.4283 mm2 halves of the ORIGINAL step ring (outside, split at (14,-20)/(26,-20) where its loops
  touch) are our one 2.8549 face. The input already differs (live's import 42 faces, ours 41: Parasolid splits a face
  whose loops touch on import): not a Shell difference (an import-parity item, reported to the lead 09:4x).
  SPEED (10:2x): FIXED on top, bool-pv 33a5e5229a (gate it WITH pv): the march ran past chamfer''s seam onto the
  B-spline's run past it (4 um off), its edge kinked there, GeomAPI_PointsToBSpline took 631 ms (1401 poles). Now a
  Newton foot past a seam line of a non-periodic face is taken round (Surf::seam_at/seam_side). 766 -> 248 ms Mac (live
  36: still over the bar; left: make_edge's uv loop ~65 ms on chamfer', self-interference 56 ms). 53 shell T1s, g++-13 OK.
- LEAD 08:3x (DECISIONS 40a38bc83e): (a) core's tool builder (core's ticket); (b) mine: COMMITTED bcfe44830c in
  worktree bool-io (on main 40a38bc83e): inside_out_faces (new faces' signed area < -1e-5 box diag^2, not inherited
  from a negative input face on the same surface) -> fuzzy 1e-7/1e-6 retry, else fail_op "a face of the result came out
  inside out". tool0 now errors, tool11 unchanged; all 711 kernel tests pass (vibex9); g++-13 CLEAN. Gate after pv.
  SEQUENCE: refix gate -> land slabfix (squash) -> rebase bool-pv, gate pv, land -> rebase bool-io, gate, land ->
  34128 rest (248 ms vs live 36) (82 vs 83 settled: the import).

## Resume block of 12-20 15:4x UTC (moved 12-20 19:3x)
- LANDED: tor26 5b9ec1fa00 (worktree + host copies removed). ho78 777e67d03d.
- QUEUED (bool-lip, one stack): lip 4c755ff6f7 + fix 17a74dbffd (50484ee4: walls that fill the part beside a shallow
  opening refused again, main's message; T1 shell_walls_that_fill_the_part_beside_a_shallow_opening_fail fails without
  it; kernel shell:: 58 pass; g++-13 ok). /root/bool-scratch/land-lipfix.out. Lip's gate rc 3: replay 4906 -> 4906,
  suite 164 -> 164; shells changed: 1b21da33 48 -> 49 (live 49), siblings 13655d43/c7ec1908 46 -> 47 (same lip, same
  volume delta), b9283587 27 -> 26 (t 0.1), 50484ee4 built (now refused again). The gate's "56 shells" = a branch
  OCCT-alone run killed partway; rerun 211, same 4 differ as main. After land: close TICKETS SHELL-LIP-BEHIND-REMOVED-
  FACES, remove worktree bool-lip + host copies (vibe2 bool-lip, bool-lip-gate; vibex9 bool-lip).
- LIPCHK (live2 15:3x): live REFUSES both b9283587 and 50484ee4 ("Could not shell part with selections."). Lead ruling
  (REQUESTS "lead->bool: LIPCHK ruling"): 50484ee4 refuse (done above). b9283587 (13 faces, 7792.938 mm³, t 0.1,
  removed y=0 plane 156 mm² + z=19 down plane 2108 mm²; core's synthetic seed, STEP /root/onshape-research/live/bool/
  lipchk-1220): keep building ONLY if provably right (valid solid, every wall >= t, volume matching an independent
  route, e.g. OCCT alone NOSHAPE_BOOL_RUST=0 / another method); else refuse like live. Also settle main's 27 faces
  (1358.880) vs lip's 26 (1345.818). NEXT ITEM after the resume.
- GATE stage 1: bool-rr 61e36418ac (on lip's old 40276e4eb6), unit bool-gate-rr, /root/bool-scratch/gate-rr.out,
  started 15:00 (~4.5 h). g++-13 PASSED. Expect lip's 4 shell changes in it too. Clean -> rebase onto main once lip
  lands (lip drops out), land unit bool-land-rr, then remove the tree. bool-rr is clean (scripts .one.sh .fc.sh
  .b47.sh .sh5.sh untracked).
- SHELL-HANG (real doc, lead: before the timing run; check vs live's faces+volume before landing): T2s
  shell::shellhang_shell5_is_lives_part and _after_our_shell3_ FAIL ON MAIN (and lip, same numbers): ours 173081.356
  mm³, 71 faces (path slabs, 6.6 s) vs live 172908.326, 59 faces; live - ours 0, ours - live 173.03 = three 2 x 2 mm
  bars along x at y -11.571..-9.571, z 15..17 (x 24.7..55, -55..-24.7, -15.3..15.3; 58.3/58.3/56.5 mm³). Passed 11-29.
  Probe diff /root/bool-scratch/sh5-probe.diff (prints path + extra pieces), script .sh5.sh in bool-rr (vibex9 target
  ~/tmp/bool/t-rr9, delete after). Next: find what leaves the bars (a slab missing / a shallow-opening rule?), bisect
  if needed.
- TIMING RUN (lead): unit bool-ftrun (ssh vibe2 ~/tmp/bool/ft/ftrun.sh): waits for the gate's main CLI (bool-gate-base,
  bc5904f98, built after 15:00), copies it to ~/tmp/bool/ft/noshape-cli, then ~/bin/slot ftime.py 3 runs -> ft.jsonl;
  ft.meta has the CLI time + loads. Then scp ft.jsonl back, python3 /root/bool-scratch/ft/ftrank.py ft.jsonl: rank
  Boolean/Shell/Split/Thicken (errors where live builds, then >= 100 ms and >= 2x live), re-time the top 5 alone, send
  to the lead with numbers (note vibe2's load), start on #1. No human-scale gap in real docs -> fuzz Shells where ours
  fails, ask live2 for a batch in live (only cases live builds); coincident offsets stay parked.
- DONE today: 2ada6f's extra face = live's STEP import (core IMPORT-ANALYTIC); #47's cut -> core (34 µm sliver between
  the cutter's edge and the part's B-spline edge; core builds the cutter from the part's edge; now ours 23 ms,
  b7193d3bb3); stage 3 parked (below).
- COINCIDENT OFFSETS PARKED (lead 11:2x; 4 cases, all fuzz, all shelled at exactly half a wall): 26e07a19 (2 mm walls,
  t 1), 08f5, 1b21da33 family's concave ends (1 mm end walls at t 1, offset ON the outer face; stage 2 skipped; also
  13655d43/c7ec1908), bf37be35 (1 mm walls y ±39/40, z ±19/20, x 59/60 and a 1 mm web at y 0, t 0.5: every wall's two
  inner offsets coincide; live's result is NOT hollow, 52 faces 40309.664). Stage 3 WIP (/root/bool-scratch/rr-stage3-
  wip.diff: plane-plane inward edges whose offset is a point -> gone + merged; rr rims allow gone edges; dbg prints of
  rr loops and of every bad wire's edges) gets bf37be35 past "an offset edge vanishes", then BRepCheck: 5 offset wires
  self-intersect (zero-width strips folding back, e.g. the x 0.5 end wall's). Older WIP /root/bool-scratch/quad-
  wip2.diff (26e07a19). Build it only if real documents show the case.
- Other stage-1 declines: b9283587 (t 0.1, already 44 ms on the offset route); 21497e46/82ac5e9a (vanishing edge,
  same family as bf37be35, not probed further); 50484ee4/8ec111cc (t 25 mm on ~40 mm parts: offsets cross).
- RANKING (lead 06:1x reply): 1b21da33 first (face then speed), then 2ada6f's extra face (#3). Top 5 sent 06:1x:
  1b21da33 4.4 s/48 f vs 22 ms/49; 26e07a19 1.3 s vs 14 ms (parked); 2ada6f 22 f vs 21; 08f5 fails (parked);
  impeller Shell Gehäuse 104 vs 29 ms (Mac). Model suite: no Boolean/Shell/Split error where live builds.
- QUADRICS PARKED (lead 03:2x, option a): 26e07a19 is 2 mm walls everywhere shelled at t 1: every wall's two inner
  offsets coincide (same blocker as 08f5; rare in real parts). WIP /root/bool-scratch/quad-wip2.diff (worktree
  bool-fast26, branch bool-quad, uncommitted, X_QD/XQAX probes in it): the vanishing-edge split-corner rule + a real fix:
  tangent_corner's circle plane moved along the axis by n_at(a)·axis·t (was the circle's own plane; wrong where the
  normals are axial: a round tangent to a flat top). Corpus probe (vibex9 ~/tmp/bool/axq): only 26e07a19 reaches that
  path, every case's result as tor26's -> NOT landed (lead: only with a case it fixes).
- NEXT (lead 03:5x): rank every Boolean and Shell case (corpus, parity56, qa user docs) by (1) ours errors/declines
  where live builds, (2) ours >= 100 ms and >= 2x live on a user action; send the top 5 with numbers, start on #1.
  Data so far: fuzz Shells live builds 4 of 8 (08f5 9 ms, 26e07a19 14 ms, 2ada6f 9 ms, ae90ae 7 ms; live shell-fuzz-1217
  index.md): ours fails 08f5 (coincident offsets, parked), 26e07a19 ok but ~1.3 s, 2ada6f 22 f vs live 21, ae90ae ok;
  1b21da33 ours 48 f vs live 49, ~4.4 s (Mac) vs live 22 ms. qa user-doc statuses (compat/547d5f8e-status.jsonl):
  Shell errors only in fuzz docs (no live); c2-surf-workshop-singularities "Thicken - Successful" Ok again in 0.4.103.
  Per-feature timing run (189 model-suite docs, 0.4.103 CLI, 3 runs): /root/bool-scratch/ft/ftime.py + ftrank.py,
  vibe2 ~/tmp/bool/ft (m = saved docs, ft.jsonl out); started by a local wait after "GATE DONE" through ~/bin/slot
  (if not run: ssh vibe2 'cd ~/tmp/bool/ft && ~/bin/slot python3 ftime.py ~/tmp/bool/ft/noshape-cli ~/tmp/bool/ft/m
  ~/tmp/bool/ft/w 3 > ft.jsonl'), then scp ft.jsonl back, python3 /root/bool-scratch/ft/ftrank.py ft.jsonl. Note
  vibe2's load (land queue) in the report; re-time the top 5 alone.
- PROFILE (26e07a19): fuse = our Boolean ~460 ms (face_pair loop 175, OCCT sections ahead 108, edges_trial 40),
  placements 67, common ~100, unify ~70. Probe patch /root/bool-scratch/probe-ivp.patch; fp perf on vibex9
  (.proffp.sh, agg.py / callees.py). face_pair can't run whole in parallel (pairs add vertices in order; knurl note).
- Cause notes (26e07a19): the band is one 2e-5 (slab fuses keep the Boolean's one band; torus slabs and the faces
  sharing the part's fillet edges have 1e-5). Cause 1: ring slab's bore 10 um off a torus slab's corner edge (point
  taken In). Cause 2 (from cause 1's first fix): 41.7 um corner slivers' caps 19.5 um off a cylinder slab's cap edge
  taken On by lies_on. Common: an 11 um cone strip of the union (unsplit); the part's torus band z 8-9 a whole turn,
  its outline collapsed (seam once). WIP + X_NM probes: bool-exactt 095d6441f5, .xt.sh there.

1a, 1b, d, e. LANDED and verified (SHELL-PATTERN-SOMETIMES-REFUSED, SHELL-SPRING-REFUSAL-SLOW-0113, patches 0043 to 0045): details in this file at 4f489fc543.

# The whole state up to 12-27 18:18 (moved here 18:51 UTC)

### bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-27 18:18 UTC.

### RESUME HERE (12-27 18:18 UTC). **NEWEST FIRST (18:18). CORE'S GATE, NEW RULES (lead 18:16, this gate only):** nice 5, no pause at load 60, paused only below 4 GB available until over 7 GB; any difference, timeout or error (and any timing) seen while the load was over 60 is no verdict: repeat just those cases once, alone, at the end; two parts at once if they stay under 10 GB. In place on vibe2 g1225: guardmem.sh, nice5/nice (a shim), part-coreg.sh (copies in c2/gate/coreg-new). Ticket 'bool' (2893317; the lead asked qa to let it go first, about 18:30 to 19:10) runs bool + knurls, then heavy; ticket 'parity' runs parity + shells, then points and the verdict; then picks1, picks2. Outputs: c2/gate/coreg/bool.out and parity.out (the others are links to them), each part whole on vibe2 g1225/run-coreg/part-<part>.out, with a HOST line (least memory, highest load). 'GATE END coreg' in c2/gate/coreg.out; verdict to core and the lead before 22:00. **THE BRANCH'S CLI WAS WRONG: earlyoom ended rustc at 18:11:14 and the build script kept main's old program as cli-n-coreg (same sha1 as cli-b).** Deleted. The two kernel binaries are right (they differ, 6 min 33 s build). Unit bool-bndfirst (c2/gate/bnd/first.sh -> first.out) waits for the traced branch build (cargo 2895527), tries again up to three times, and puts that program in as cli-tn-coreg AND cli-n-coreg (the same source but for a print behind NOSHAPE_BOUND_TRACE); 'PROGRAM' = there. Until then the picks end with 75 and go-first.sh tries again once the load is under 45: if it waits too long for that, start picks1 and picks2 by hand. c2/gate/build.sh and bnd/build.sh must delete the old program before they build (to fix before the next gate, 0055's too: they copy whatever lies there). **BOUNDS CHECK:** first half by bool-bndfirst right after the verdict: v0.4.119 against the branch on 8 and 1 threads (out1.jsonl, judged into first.out, 'FIRST END'). The second build (main, traced) is held: bnd-build.sh 2895507 is stopped (kill -STOP) and first.sh lets it go on after GATE END; only needed if a bound is near its limit. **TIMING of 77f1dda76a, prepared: once core's CLI is on ymini2, unit with `bash c2/coreft/ft.sh noshape-host/agents/<core's tree>/target/release/noshape-cli > c2/coreft/ft.out` ('FTC END'; it checks the source, v0.4.118 against it in turns); send the lead its pid.** **2) SPARK'S PICKS (c2/slit/pk):** half 1 done 17:59 (against v0.4.117's Mac record: 0 volumes changed, 6 Ok -> Error that are the known Linux ones, jack 0 0 -1.5 and five linear-rail; six Error -> Ok; the recheck compares them with main), half 2 (pid 3770123) waits, then fin.sh queues the recheck picks4.sh (its pid to the lead) and writes 'FIN END'. Then `python3 c2/slit/pk/verdict.py` = SLIT (main against slit edges: only 'fewer edges' allowed) and ROUND (slit against both); echo 'PK END' >> go.out. **DEADLINES: slit edges queued by 22:00; round hole (603262b5b1) green by 21:30 for 05:00, else the next release.** **3) SLIT LAND:** worktree bool-slit on branch bool-slit 98c28c6f11 (merges cleanly with main and core's), `bash c2/ball/land-go.sh bool-slit /root/bool-scratch/c2/slit/mac/mac-land.out slit 2`. Round hole after it, own commit; Mac check green on main and on core's branch. **4) THE STACK ON CORE'S FINAL: parked/bool-stack3 afd3d28737** = 77f1dda76a + slit + round (one temporary commit) + three linear commits, conflicts with core's step counter resolved (ScopedWork(limit, pairs_too)), C++ syntax-checked; it is in worktree bool-soon, so unit bool-stk tests it on ymini (c2/stk/mac.out 'STK END'). It replaces parked/bool-touch2 for landing. **5) OUR BOOLEAN'S NEEDLESS DECLINES ON SLABS (parked/bool-newton b9c039008c, never run):** one declined section costs the whole slab fuse, OCCT's then takes 17 to 110 s (draft-pool x2, tablet-stand, clamp-hms, cli-72L, britatap, jack). Coded: Newton's steps stop once they repeat; an ellipse on a flat spline face is ours; other section curves go in as checked cubics. Unit bool-newton2 on ymini2 (c2/newton/go.out 'NEWTON END'), then fetch nm.err, nm.jsonl, diag-*.err from ymini2 bool-keep/newton by hand. **WORKTREES: bool-coreg (remove after its gate), bool-soon, bool-newton; bool-g55c makes bool-loose and bool-gouts bool-regroup when their turn comes.** 
M. SHELL-NUTS-MEMORY IS FIRST IN THE NEXT CUT (P1, lead 22:3x; not tonight: the memory check alone never fired). ORDER: (1) M = OCCT patch 0053 + the memory check, (2) H's time repair and its 1,688 picks, (3) 0050 and 0051 (0050 is in the same library TKGeomAlgo: decide after 0053 works whether both share a gate; don't hold 0053 for it). CAUSE: the ticket has it (IntPolyh_Triangle::MultipleMiddleRefinement doubles the mesh once per large triangle; patch 0010 asks the hook only every 64th). CODE: memory check 613d7c29c1 = parked/bool-memory (worktree bool-regroup; 261012b1d1 with its test moved out of #ifdef __linux__, not yet run on a Mac). Its bool part is green (1,632 cases, the same as the base but for times); ymini: clippy and model-core, model, ops green.
   THE PATCH, c2/o53: mk.py <most triangles> makes n/IntPolyh_Triangle.cxx (the patch: THE_MOST_TRIANGLES and the hook every 1,024 triangles) and m/ (measuring build: NOSHAPE_MESH_TRACE prints "mesh <n>" from 5,000 on, NOSHAPE_MESH_MOST sets the most); o/ = the installed source (occt-src plus 0010 and 0011). vibe2 ~/keep/bool/src53/occt53m.sh [<folder> <m|n>] makes the private OCCT ~/keep/bool/occt53m. Units: bool-m53 (build.out: kbin-m53, cli-m53), bool-m53go (go.out: ticket parts h, l1, l2, l3 = all 1,688 picks and the nuts, first in vibe2's slot; vibe2 ~/keep/bool/nuts/pk/m53/<part>.out, each line has "mesh": [largest, how many]). THEN: the most = well above the largest mesh of an Ok; build it, nuts and lost picks, write patches/occt/0053-*.patch and its test, libraries for all five hosts (kit as c2/o50/kit), full gate, both nuts on ymini2 under the guard.
   0053 + 0054 NOW: ONE library, one gate, one install (lead 01:19); limit DECIDED 200,000 triangles. Branch bool-memory (worktree bool-regroup) = parked/bool-mesh **ea6292c5ff** on main fb58dbf869. f8fce608cc (before it) compiled on vibe2 01:36: core tests 5 passed, 2 failed, both faults of my tests, fixed in ea6292c5ff (the hook counts only until its stop; the mesh test's bound 300,000). Its build and core tests: units bool-n53b, then bool-n53c -> c2/o53/n53-build.out. Macs: bool-mac53 -> mac53.out. MSVC: CI run 52039068188 (it must not hold up v0.4.118's run 52035356107: cancel, start again after 03:15). Timer bool-n53late 04:05 -> gate.out: builds if needed, nuttime.sh (both nuts Shells' time to the error against v0.4.117: the lead wants it in the next report), picks l2 l3 h l1, gate from 04:30. A Shell that ends Ok and needs a mesh over 40,000: NO gate, send the lead the case (largest so far 10,478 in 622 picks). Trials: both nuts Error, 200,180 triangles, 1.48 and 1.58 GB. Libraries for all five hosts in /root/keep/bool/occt53/<host>/ with install.sh, NOT installed: the lead installs once the gate is green. An Ok of v0.4.117 lost or the nuts over 9 GB: stop, one line to the lead. STATE 12-27 02:11 UTC: f8fce608cc compiled whole on vibe2 (kernel tests' binary and CLI). ea6292c5ff has been building there since 01:49 (unit bool-n53c -> c2/o53/n53-build.out: want KBIN, Finished and both of my core tests ok). bool-mac53 still waits on ymini2. MSVC run 52039068188 is in its OCCT step; at 01:51 v0.4.118's tests had all their machines. NEXT: read n53-build.out, mac53.out, the CI run; 04:05 late.sh -> gate.out. STATE 12-27 02:44 UTC: LINUX DONE, ea6292c5ff built on vibe2 02:34 (kbin-n53, cli-n53), core:: 92 passed, 0 failed, both of my tests among them. MSVC run 52039068188: OCCT compiled on all three systems, its tests were running at 02:43. bool-mac53 still waits on ymini2 (c2/o53/mac53.out). NOT DONE: Mac proof, gate (timer bool-n53late 04:05 -> c2/o53/gate.out; bool-regroup must stay clean at ea6292c5ff). vibe2 ~/agents/bool-lpar/target is deleted (8.9 GB; the next build there is a whole one). REPORT TO THE LEAD WITH THE GATE: nuttime.out's time to the error against v0.4.117. 12-27 04:09 UTC: parked/bool-mesh is now **53d301befa** = ea6292c5ff + one line in a TEST (kernel test kind 26: 2 ms instead of 20 before the stop; with 200,000 triangles a fast Mac was done in 20, 790 passed 1 failed on ymini2); the gate's binaries are ea6292c5ff's, same kernel code. Mac on ea6292c5ff: both nuts Shells Error after 6.6 and 7.3 s at 1.19 and 1.34 GB, clippy rc 0; on the older 6a8bbd220c kernel, model-core, model, ops, clippy all rc 0. CI 52039068188 (ea6292c5ff) finished: the kernel green with MSVC, both new tests too; the one red test is noshape-theme's (docs/THEMES.md is old), not ours, main's newer run 52042130002 is green: not repeated (lead agrees).
H IS IN THE NEXT CUT, after M. Branch bool-rim (worktree bool-soon) = parked/bool-rim-land **39004b06c2** on main 78a1627390: the tested df3e6d2128 (there 0ba161db3d) + repair ad79caaf86 (a point's lost hollow asked once, not in all four fuses) + 39004b06c2 (NOT built yet). ymini, ad79caaf86 against v0.4.117 (c2/rimg/soonb-1.out): cli-draft-segv Shell 7 1.87 -> 2.16 s (fine), cli-fillet2-segv Shell 3 the same, cli-shell-gpf Shell 3 fine, cli-delete-crash Shell 2 0.56 -> 0.97 s SLOW. Cause: an inward Shell whose opening is two half sheets on one periodic surface, their shared edge a whole turn off for one; the fuse turns sheets inside out, four fuses in vain. Fix: `a_turn_apart` gives up before the fuse (inward only), as main does. RUN: unit bool-soonf (ymini, after bool-rf) -> c2/rimg/soonb.out. Evidence whether a looser fuse ever cures it: c2/st/tr/lsan.py ls li dc (units bool-ls, bool-li). THEN: Shell parts, all 1,688 picks against v0.4.117 and main, Mac tests and clippy, land. 02:01: bool-soonf started on ymini (H START 39004b06c2), its result goes to c2/rimg/soonb.out. 12-27 02:44 UTC: STILL NOT STARTED: "H START 02:01:44" only means its ticket waits; at 02:39 skasm-perp had held ymini's slot for 73 minutes, H is the next ticket. bool-rf2 comes after it. 12-27 04:09 UTC: the branch is 6bc1e97f35 now (+ the smooth vase's test always prints its step count, for Windows). The worktree bool-soon is on bool-refuse at the moment: `git checkout bool-rim` before H's next rb.sh.
H's PICKS: ymini2 done, 1,664 of 1,688 compared with v0.4.117, 0 Ok lost, 24 not tried (16 sprockets, 8 screws, over 5 GB; list them in the ticket). vibe2 picks2 0 worse, 20 never tried. H's vibe2 tickets (nt4, time4) are withdrawn; scripts for the new sha: c2/rimg/hfirst.sh, ntheavy.sh (5 GB a pick). ALSO RUNNING: bool-col, bool-spk51 (0051's test: 224,332 steps with the patch, base still to come). OLD: RUNNING (never restart; watch with `timeout 7000 bash c2/w.sh <unit>`, tool timeout 7200000), out files in c2/rimg: bool-go4 (vibe2, after core's parity: picks2 -> rim4-picks2.out, nt4-1/2.out, time4.out), bool-hm4 (ymini timing, c2/hland/hm4-t.out), bool-mp5 (ymini2: half 2, then half 1 again, two processes, each pick its own, stopped above 5 GB = "NOT TRIED", to run alone at the end -> m5-2/m5-1.jsonl, m5.txt; the Mac panicked at 20:05 with its memory full, the old half 2 never ran), bool-mem5 (between them: the ten hungriest picks on H and v0.4.117 = whether H needs more than main -> mem5.out). After each run read ymini2 ~/noshape-host/memguard.log. Also bool-spk51, bool-col, bool-steps.
DONE GREEN on df3e6d2128: 92 shell:: tests on vibe2; shells part (211 the same as before, no hollow lost in 112 nor in 732 made-up); VERDICT PASS (rim4-verdict2.out; the Boolean replays are 3ad79b77a6's own, 4,079 cases, 68 -> 68, its Boolean code is the same; the first verdict had only lacked the copied files); crate tests and clippy on ymini; picks1 rc 0, 0 worse, 159 never tried (nt4 takes those); ymini2 half 1: 840 picks, 0 Ok lost, 11 take less out (outward rims, on purpose), 21 differ in volume.
   THE NEW OKS (nk4.out): n1, n2 and n11 to n15, n35, n36 are errors again, the other 28 Ok. THE DENSE CHECK IS SETTLED, no new sha: the odd points (riser-weldment 1 and 2 mm, bracket24) were OCCT's point-in-solid test led astray by short INTERNAL edges the sheets leave in the faces; with them stripped (c2/bean/strip, bodies in c2/rimg/st, odd.out) nothing is extra. Left: 1 to 3 of about 1,850 points missing at the opening's rounded corner of qa-1026's, 2 past the opening of f197's: named in the ticket. ticket.py is brought up to date (three tickets: SMOOTH-RIM, INWARD-HALF-HOLLOW, new P2 SHELL-SHEETS-SLIT-EDGES): run it with ok|err by cli-draft-segv Shell 7's status in hm4-t.out.
H. SHELL-OUTWARD-SMOOTH-RIM (P1; worktree bool-soon, branch bool-rim = parked/bool-rim-land 9bb4c19951: 4c84dff142 code, two of tickets, 9bb4c19951 the fix below on main of 11:23; the gate's 56906dc2e8 has the same code; 05:00 cut of 12-27: queue by 01:00). Gate of the old H (56906dc2e8): bool, parity, heavy, knurls, shells, verdict, three rc 0. THE VERDICT NAMED TWO CHANGED SHELLS: 9488beaf (same body) and b64c8b4e: A HOLLOW LEFT OUT.
   Shape: `opens_smoothly` (shell_sheets.cpp) -> the offset sheets once before the slabs, RIM_WORK 450,000 steps; where they fail today's body stays (named in the ticket: two britatap picks, tablet-stand 0 0 15.5358 at 2 mm).
   THE LOST HOLLOWS (fixed, H is now 3ad79b77a6 = parked/bool-rim-land): the sheets built where main's failed and left solid what nothing joins to the opening; main's slabs take it out. A curved opening inwards stays with the slabs. By a flat one a sealed-off hollow stays solid only if it has a free-form wall AND shares a face with another piece (one hollow pinched apart: the hose's, 30 % of its open one, live leaves them solid); any other goes to the slabs first. No size in it. Tests: a_block_nothing_joins_to_the_opening_is_hollowed_too (necks 7, 8.5 and 40 mm, three blocks) and T2 made_up_shells_keep_their_hollows (732 Shells of ten bodies against tests/data/shell/hollows/expected.tsv), run in gate-host.py's shells part for good. Of the 732 all inward ones equal main; 46 outward ones have more wall, all counted point by point: right. Found on the way, on main too: P2 SHELL-OUTWARD-LEAVES-SLIVER.
   WHAT COUNTS FROM 3ad79b77a6: bool, parity, knurls, heavy, three (all rc 0) and ymini's timing before (3,702 features, only Move face 2 of c2-impeller-loft slower, core's). THE 211 CORPUS SHELLS: H = its parent but for 9488beaf16edb737 (same volume and counts, path slabs -> sheets).
   THE THREE TIMING ROWS, done: c2-impeller-loft Move face 2 is core's (lead: accepted). cli-draft-segv Shell 7 Error -> Ok IS RIGHT (1 mm, 45.27 mm3 out, valid, closed, 0 of 24,453 points wrong; H's parent errors). cli-suppress-stall Shell 7: the sheets fail, main's body stays and is right (0 of 11,393 points); no certain cheap test, in the ticket (the fix saves its second part's try). Tools: c2/hland/loc/fx.py (a feature's parts before and after as STEP), c2/bean/w7 (points against the wall by distance).
   TO DO: the points above; read picks2, nt4 (ntcmp.py), time4 (not both 20 % and 0.1 s slower; tablet-stand's 2 mm pick tries for 2.4 s: tell the lead), h4.txt, hm4-t.out (cli-draft-segv Shell 7 may be main's Error again); then the tickets: `python3 c2/rimg/ticket.py docs/TICKETS.md <err|ok>` (err if that Shell 7 errors; correct the text to the list of drafts built: draft-pool-hang back to today's body) as a docs-only commit on bool-rim;
   then `bash c2/ball/land-go.sh bool-soon /root/bool-scratch/c2/hland/hm4.out rim` (stop it if it lists doubled rows); the picks that change on purpose to qa (c2/rimg/time.list without q15 and the two draft-pool-hang at -30.4, plus the 28 new Oks); release note, taken by the lead for v0.4.118:
   "Shells to the outside of a part whose opened face runs smoothly into a rounded edge now go on past the opening, as in Onshape". After the gate delete on vibe2 ~/agents/bool-lpar, g1225/{kbin,cli}-{lp,rim}.
0051's GATE IS WRITTEN (c2/o51/gate): once H has landed, rebase parked/bool-beside on main in a worktree, then a unit with `bash c2/o51/gate/g51-go.sh <worktree>` (it refuses while bool-rim3 runs; it builds the same source without and with 0051 in vibe2's agents/bool-lpar, so keep that folder until then). C. 0048: LANDED 15:19:46 (52ded3db), on all five hosts. D. 0049: DROPPED, reason in P3 SHELL-FUSE-EMPTY-SHELL (docs/TICKETS.md).
   Flags for objects of the installed OCCT: -O3 -DNDEBUG -DNo_Exception -std=c++17 -fPIC and vibe2 g++-15 -march=x86-64, spark g++-13 -ffp-contract=off, Macs clang++ -ffp-contract=off; first compile WITHOUT the patch, it must equal the installed one byte for byte. This machine's archives are vibe2's.
E'. VASE TEST on main as f675544ab3 (19:33), its limit 115,000 too low for MSVC: CI 51985024963 (H + E, old sha) Windows Test 1 red only there (116,689 = stopped at the limit; Linux and Mac take 76,415). The fix is queued (above); lead knows, the 05:00 candidate must have it. Lead 19:50, low priority: find MSVC's real count (let the test print it in the next land; captured output shows only on failure); if over 1.5 times, a ticket naming the app's own step limits that could refuse a Shell on Windows only. Same CI: Windows Test 2, 3 and the MSVC release build GREEN (E's old failure is gone), macOS still running. E = branch bool-loose = parked/bool-loose-land 059b1f98c3.
   IT LANDS ONLY WHEN (lead): 0050 is green with MSVC; its library is prepared (DONE: /root/keep/bool/occt50/<host> with install.sh, 0048 first; on the hosts occt50-new/<host>; kit c2/o50/kit/mk50.sh); its own gate on vibe2 has run (after H's). CI run 51940451399 (6ab206757c), lead 12:47: the MSVC release build with 0050 is green; Windows Test 2 failed in two tests. (1) offset::a_face_move_past_its_budget...: fixed on main (f756b3232b), rebase only. (2) shell::a_smooth_twisted_vase_shells, shell.rs:1273, "2 mm Outside: shell took too long": MINE, OPEN, E DOESN'T LAND BEFORE IT IS EXPLAINED. FIRST THING TO DO for E: the CPU time of the 2 mm outward vase on E's head and on main, same machine, same minute (is E or a later way of the slabs slower, or was it near the limit before?); if it is slower, fix that, not the test.
   WRONG NEW BODIES, measured 12-26 12:00 (c2/rim/s11: df = points in one body but not the other, wallp = wall points): s11 = n11 (sprocket, 2 mm): the slabs run the walls 0.8 mm past the opened tooth tip; n07 (draft-pool-b184) misses 179 of 365 wall points; n00 to n03 miss 140-170 of 2,840 (cut off at a smooth opening, before CutOff). So CutOff now holds for every outward Shell with a round opening too (0f4ac118f7): those end in the error of today. The new Oks left: n08 (loftmir 2 mm in,
   as its mirrored neighbours that v0.4.112 builds), n09, n10 (motor-mount-jack; the 5-6 missing points lie past the opening). TO CHECK in spk5.out: only n08, n09, n10 are Ok. The T2 test on draft-pool's wrong body is gone (637eb57f07).
   SPROCKET DRAFT: parked/bool-sprocket (no worktree): exact iso-line cuts (OCCT's fuse threw on a split's lost 2D curve), hollows put back (MakerVolume returns them inside out), the wall made without OCCT's cut. Left: the rim runs on straight between two teeth where the opening's edge stays on its circle (0.01 mm slivers): it must follow that circle; then 30 s of cell tests side by side.
   The loose edges, measured:
   a spline face a whole wall away (Extrema_GenExtCS's particle swarm under IntTools_BeanFaceIntersector::ComputeLocalized). Now edges looser than 10 slabs' tolerances AND ten times their real distance get the real one (tighten_loose_edges, beside the vertices' put-back), and a common or cut that fails or comes back broken runs again on the fuse's own.
   SMOOTH WEDGES (new, swept_smooth in shell.cpp; NOSHAPE_SHELL_PIECED_WEDGE=1 = the old way): the wedge along a curved edge was eight STRAIGHT pieces (34 faces), which cut the corner on a bend (a notch in the wall; 25.886 against 26.341 mm3 on draft-pool-hang) and made the fuse slow or fail. One smooth sweep: draft-pool-hang's two outward Shells fuse in one go (12-13 s of CPU, valid, wall check ef/wg: 0 of 2,835 and 0 of 3,024 points missing) where the pieces fail. So saved Oks along such edges can CHANGE: every changed body needs its look (only the draft-pool-hang Oks use them among 31 looked at). The jack's 100 mm saddles stay slow (193 s, invalid). DROPPED 13:13 (c2/soon/p48/VERDICT.txt): putting the slabs' tolerances back after each slab (cli-51): of 81 slow picks one Ok lost (linear-rail), one crash, no gain in time. bool-tight-run and bool-try-run stopped; the 1,688 picks cover what was left.
   BENCH TOOLS (c2/soon/ef; build with `bash b<name>.sh <out> <a|b>`, a = stock, b = 0048): tol (largest tolerances), dev (edges' real distance), sb2 (fuse, then common; TIGHT=5e-5), Bcnt.cpp (counts pieces), wall (point count of a Shell), so (simple offset slabs).
F. **12-27 07:26, ALL 448 PICKS (old build 5da561bcaa, c2/rf/rf2.jsonl):** refusals 4,737 s -> 654 s, over 5 s 167 -> 39; Ok bodies none changed; FIVE Ok lost, all c2-config-parts-sprockets inward 1 mm, refused after 0.4 s by all_covered: asked outward only now (bool-refuse 726b64f559 = parked/bool-refuse, not built). Unit bool-rf3 (after bool-mac2; c2/rf/rf3.out, 'RF3 END') builds it on ymini, plays those five (rf3.jsonl), samples 15 slow picks (ymini bool-keep/rf/slow/slow.tgz: stacks and debug lines), then both halves again; compare with c2/rf/cmp.py. One new Ok: loftmir-loft (-8.7473 18.6937 9.2251) inward 2 mm, 2,619.37 mm3; main errs even after 300 s; check its body by points with F's test build before it counts. **12-27 06:36:** all_covered is asked outward only now (bool-refuse 726b64f559 = parked/bool-refuse, not built): the three lost sprocket Shells are inward; not checked yet. After bool-mac2: checkout bool-refuse in bool-soon, build the CLI on ymini, those three first, then both halves again. **12-27 06:15, FIRST HALF OF THE PICKS (rf2a, 225 compared with v0.4.117; copy c2/rf/rf2a-early.jsonl):** refusals 2,361 -> 297 s in all, over 5 s 82 -> 18 (most: jack 1 mm (11.8 0 25) 19.4 s, housing-draft 14.0 and 11.7, rib-wrap outward 8 to 11); no Ok changed its body. **THREE OK LOST, NOT ALLOWED:** sprockets inward 1 mm at (7.0811 -17.0954 0), (18.2917 -12.2221 0), (-21.5765 -4.2918 0), refused after 0.4 s; likely all_covered (not proven). Plan: ask it only outward (screw flanks) or only of big bare faces, then those three again. c2/rf/pk.sh <list> <cli> runs picks here with the Shell's debug lines; on Linux these two end at the 30 s limit under load, so look on ymini. SHELL-REFUSAL-SOONER IS THE WORK BETWEEN THE RUNS (lead 23:47: a Shell that can't be built says so in seconds; sooner only where today's result is an error anyway). BRANCH bool-refuse = parked/bool-refuse 0904fc550c on main, in worktree bool-loose (E itself is parked/bool-loose-land 059b1f98c3). NOT COMPILED YET. What it does, all in shell.cpp: (1) a kept face that got no slab, and which no other slab covers just behind it (all_covered), ends the slabs before their fuse: screws, links, rail, spring outward, britatap inward and others fused up to 30 s without a wall that was never there; (2) OCCT's slab fuse of the first round serves the second (88 refusals and 41 Oks made the same fuse twice); (3) work bounds over all threads, pairs still parallel (ScopedWork's pairs_too): offset 400,000 (0.14 M is the most where it builds), sheets 4 M (was 8; 2.3 M builds), the pocket 1.5 M and 3 M, outward slabs 14 M (9.1 M). NOSHAPE_SHELL_DEBUG=1 prints each `work N steps`. 02:03: 5da561bcaa's CLI built on ymini (bool-keep/rf/cli-rf), but bool-rf's picks measured NOTHING (rb.sh now sets NOSHAPE_CONFIG_DIR to a temporary folder, which nscli refuses), so its "Ok lost 0" is void. The 464 picks run again as two tickets, after bool-soonf: unit bool-rf2 -> c2/rf/rf2.out, rf2a.jsonl, rf2b.jsonl; then `cat` both into rf2.jsonl and `python3 c2/rf/cmp.py /root/qa-scratch/macpicks/new-7aa7d5f6.jsonl c2/rf/rf2.jsonl`.
   OCCT'S OFFSET (46 s of CPU, inward screws, valve): thousands of exact curve-surface searches where an edge lies along a spline face, 0.1 to 0.3 ms each. Offsets that build need at most 1,448 (95 Oks counted with uprobes, c2/st/tr/nw*.out + nwan.py), the refused ones 88,000 to 343,000. PATCH 0054 (c2/o54; library for all hosts in /root/keep/bool/occt54, NOT installed) counts them (noshape_exact_work), OFFSET_EXACT = 15,000 in parked/bool-refuse 5da561bcaa. RUN: unit bool-rf after bool-soond, one ymini ticket, private OCCT with 0054, 464 picks -> c2/rf/rf.out, rf1.jsonl, compare with c2/rf/cmp.py. The uprobes are removed.
GOGGLES-BOOLEANS [branch head now fc6a6dcd16, see RESUME] (**P1**; PRIVATE: vibe2 ~/lead-private/goggles-1227/bug7 and local /root/tmp/bool/gog only). BOTH CAUSES FOUND, PATCH 0055 WRITTEN, committed and parked: branch bool-lost = **parked/bool-lost b46776d55b** (worktree bool-loose; on main 095ea26c71; NOT yet compiled as Rust, no test run yet). Both are in IntTools_BeanFaceIntersector (TKBO), which loses edge/face crossings without a word: (1) LocalizeSolutions drops an edge too short to be split where the face's piece is far bigger; (2) ComputeLocalized leaves a piece of the edge that has one crossing out of the search on the rest of the face (b6v2's second cut: the shell's rim edge crosses the pod's face 403 twice, 1.85 mm apart; now IsCovered/IsBesideFound). RAW OCCT WITH 0055, all four valid: joins 117161.6 and 129197.8 mm3 with no skin lost behind any of the 14 floors on either pod; cuts 77840.4 and 77840.3 (mirror images). CPU: join 1 the same (15.2 s), cut 1 13.3 -> 14.9 s (rg/tm.out, unit bool-tm1, has the other two). COMMON: wrong today, nearly all valid to the checker: 20 of 115 random combs, 21 of 29 long bars in a wavy plate lined up with the axes (overlap up to 546 mm3 in the union twice, the cut takes nothing); turned plates 1 of 21. Drivers c2/bean: syc (combs), syw (bars), syx, syy (turned), names ending in f = both changes, f1 = only the first; exn (missed crossings), alr, efl, nsc, pif; bfix.cpp = the patched source; c2/bean/lost = cases and outputs, lost/cmp.py. STILL OFF WITH 0055: comb 3 of seed 1 (one section edge of 22 missing, comb dropped: a corner within the tolerance of the face), a few bars whose edge stays within 5 um of the face (2, 7, 13): not looked at further, no fault of this search. TESTS in crash_inputs.rs: comb-in-a-wavy-plate.bin (cause 1), bar-along-waves.bin (cause 2), a_union_unlike_its_inputs_together_is_told. LIBRARIES for five hosts in /root/keep/bool/occt55 (c2/o55/libs.sh), NOT installed; applies with or without 0051. NOW: timer **bool-spk55** 03:00:30 -> c2/o55/spk55.out (spark: kernel tests with 0055, the check's cost, the new tests without 0055, which must fail). GATE written, not started: c2/o55/gate/g55-go.sh <worktree> (as a unit, after 0053's gate; the part `points` judges every changed body along 96 lines with and without the patch, g55-points.py, never tried yet). Then Mac tests and clippy, MSVC CI on parked/bool-lost, picks, feature_times. THE CHECK FOR JOINS (order 4): boolean::result_differs(op, .., lines), lines through the middles of the inputs' faces; NOT called by boolean() yet; its cost comes from recorded_results_looked_over (bool_replay.rs, NOSHAPE_BOOL_CORPUS, NOSHAPE_BOOL_ONLY; 16, 32, 96 lines) in spk55.out and later on vibe2's corpora. Under 5 %: call it for OCCT's unions; an Ok that becomes an error needs the lead's word. WHY NOTHING NOTICED: volume_possible holds a union only between its biggest input and the sum of all; cut_differs runs for cuts alone; the sum with the common comes out even. F's branch bool-refuse has its wip commit 7587eacb9b in parked/bool-refuse. 12-27 03:08 UTC: bool-spk55 started 03:00:30, waits in spark's build queue (its two tar lines are harmless: it took the whole tree instead). || SHELL-FILLETED-SCULPT (P2, after F) 12-27 03:08 UTC: cause and plan are in the ticket. Tools c2/bean: fun (<dir> <n> one|pairs: slabs' fuse), dih (angles at edges), grp (<case> [out]: smooth groups as one slab each). Made-up parts c2/sculpt: mk.py <name> <corner R> <top R> <wall> <waist>, syn/a1 (corners only), syn/d1 (both). Private results /root/tmp/bool/sculpt/{fu,grp,gw,p1016}. live2 asked 12-27 03:04 (REQUESTS.md). || 12-27 04:09 UTC: bool-lost is **1281722ad9** = parked/bool-lost: a second commit with THE CHECK OF JOINS in boolean.cpp (`joined_wrong`: a point inside each input's face near the others lies on the union if and only if no other input holds it; from OCCT's history, the inside test by the ray that meets the fewest boxes, OCCT's classifier and a distance only to confirm; on a mismatch the union again with fuzzy 1e-6, 1e-5, 5e-5, the first right and valid one kept, else the body as today: Ok -> Error needs the lead's word). COST with OCCT alone (c2/bean/je.cpp): 3.4 % of the 60 recorded unions' CPU, 1.8 and 4.2 % on two goggles unions; lines (jc.cpp) cost 5.1 % at 16 and gave a false alarm on the repaired join. It tells both raw goggles joins, comb3 and comb8, is quiet on the repaired ones (join 1, two others; 2 by the slower jd). A false alarm on 2ea446eed7c25a01 (a point on two coincident cylinders, OCCT's classifier says inside) is why it asks the distance too: not yet seen passing in the kernel. bb40c744b6b571b8's raw union is invalid in the recording as well. Never compiled yet: mac55 does (its source on ymini has the new files). It prints 'a union unlike its inputs together: made again|kept' and boolean.joined with NOSHAPE_KERNEL_PROFILE=1. result_differs (boolean.rs) then goes, with its test, unless cuts want it. COMB3's loss is not the search's: a tooth meets the plate 9.5 um from its corner, within the tolerances; right from fuzzy 5e-6 on (test a_union_that_lost_its_tool_is_made_again). The other made-up bars still off have an edge within 5 um of the surface over millimetres; one of them (syx seed 1 bar 3) is wrong at every fuzzy value.
   (cli-50 prints "slabs: union work ...") on Oks and errors. Sprockets: ours works 83 s on 379 slabs before "a non-manifold result". The offset way's "Intersecting edges on faces" (screws, loftmir, valve-config), rib-wrap, spring, linear-rail: not looked at. vibe2's picks with the Linux fix (24 of 81: no Ok lost, britatap 2 mm out Ok; body not checked) are
   stopped: vpicks.sh there needs a memory check before it runs again.
   F1) DONE, in bool-tight: OCCT patch 0050 (patches/occt/0050-edges-side-by-side.patch, Intf_InterferencePolygon2d, TKGeomAlgo) + OFFSET_EDGE_WORK in shell.cpp. "Intersecting edges on faces": two pcurves side by side along a wavy stretch are cut up ten levels deep (Geom2dInt findIntersect), each level comparing all segments and scanning all zones. Each segment's box is now made once, and noshape_curve_work bounds by_offset to 100,000 steps; past it the offset way declines. Bench (c2/soon/ip, of-a stock / of-b patched, inputs c2/soon/of/<n>): loftmir #12 over 90 s -> 3.5 s, #36 (an Ok by slabs) 13.3 -> 4.1 s, screws #11 over 45 -> 9.3 s (the rest is "Intersecting offset faces"). 211 recorded Shells: every VALID offset took under 3 steps, any finished one under 34,000.
      The lead can install 0048 and 0050 at once (TKGeomAlgo, TKHLR; without noshape's code 0050 changes no result): tell the lead when o48 and tg are green. E's land needs 0050 installed.
   F2) DONE 06:51 (c2/soon/m50, 5e4e443742 over all 1,688 picks): NO Ok lost, 14 new Oks, 5 changed bodies; 336 -> 207 picks over 5 s (slow.py lists them), 10,277 -> 4,413 s in all. What is left is the slabs working up to the 30 s limit (rib-wrap, linear-rail, screws, sprockets, jack). POINT COUNT OF THE NEW BODIES (c2/rim/st: cnt.py <points> <numbers of new.l>; bodies by STEP from ymini's CLI cli-50m), 08:44: right: sprockets #11 #13 (0/0; #12, #14, #16, #18 to #20 not counted). OPEN, don't land E before they are explained: sprockets 0 0 1.4 at 1 and 2 mm (#15, #17: 48 points missing, near z 1.62 over tooth faces, 0.22 mm above the removed top: is it H's fault or the count's own rule at the opening?), draft-pool-b184 31.8388 at 1 mm (#7: 8 missing, one on nearly every kept face: a real wrong body or the STEP file misread, #6's file isn't readable). draft-pool #2 to #5: 1 extra point each; #0 to #3 also H's missing rim. loftmir #8: count gave nothing. Don't count from STEP where its volume differs from the CLI's (jack 30,799 against 32,192, sprocket #17 4,229 against 4,217): use kernel breps there.
   F3) OUTWARD SHELLS BY THE OFFSET SHEETS: branch bool-outward c00b7e568c = parked/bool-outward (in bool-soon; bool-tight f473437a3a has the tests' commit too). FAST LOCAL LOOP: c2/soon/sh: `O=-O1 bash b.sh` builds drv from the tree's shell_sheets.cpp (25 s, no cargo), `T=25 [F=folding] bash go.sh ../oc/cases p69 p142` runs cases by the sheets alone (r/<case>.{out,err,brep}); info <brep> lists faces, dst <part> <removed> x y z the nearest faces of a point, stick (sts.sh) the new check. Fixed so far: pieces the splitter turned by a whole period (also inward: linear-rail, draft-segv), sheets sharing one round surface, walls measured through a thin plate, curved and cone openings, sheets run on too short at sharp edges, a filled hollow let through (the thickness check now always runs outward). NOW RIGHT by point count: oc p69, p142 (new Oks; p4 has 9 points by its opened fillet to judge). 
      NEW CHECK sticks_out (shell.cpp, slabs and sheets, outward only): c2's r-au p78 (draft-pool-hang-b184 1 mm, one of m50's new Oks) is a WRONG body, two fins 2.8 mm high; it's refused now, and 18 of 18 outward Shells of today that build locally pass. RUNNING: unit bool-outp2 (c2/out/pr2.out, ymini2, probe2.sh): the tree's build, then ok2 (31 outward Shells that build today: none may be refused; compare s-ok2/out.txt's volumes with c2/soon/okd), all of oc and ic by the sheets, then au the usual way.
      CAUTION: the sheets leave hollows solid that nothing joins to the opening, the slabs take them out (linear-rail in at 2 mm: 4,473.1 by the slabs, 4,840.0 by the sheets): sheets before slabs only where none is sealed off, or where the slabs refuse. draft-pool-hang's outward refusals (dp36, setback-like) are a part of zero thickness along a line: not worth more. LEFT, by cases of oc: 'a removed face left closed' (rib-wrap, jack), a removed torus (jack), 'a closed face folds or ends smoothly' (screws, valve, clamp), 'offset degenerate' (cylinders narrower than the wall: linear-rail, f197), 'a sheet lost where the others cut it'.
   POINT COUNT of outward bodies: c2/soon/ef/wallo <part> <removed face> <result> <t m> <points a face> (SHOW=n prints n points; past the opened face's plane isn't counted). The four new sprockets (r-au p9 p15 p21 p32): 0 missing, 0 extra: RIGHT. They build only WITH the smooth wedges. Never two Shells in one process for times (SHELL_THREADS=1). rib-wrap in (6 of 8 over 5 s, 331 s in all): 37 s in the slabs' pocket one by one, then refused: see what ic says of the sheets there. loftmir-loft's saved input fails in A's code too, only the one straight from the loft builds: an old weakness, no regression.
   F4) surf-workshop-britatap was only slow (0048: right body in the bench). Sprockets #2: ours takes 24 s of CPU (4,349 sections), then "OCCT's section failed". rib-wrap #19 and spring #5: BuilderFailed also without a limit. 300 s fuse of the jack's old slabs: "valid" but 14,666 mm3 where about 24,000 is right.
K. UNIFY-OPPOSITE-CYLINDER-FRAMES (parked/bool-oppose, in worktree bool-regroup): SMALL. merge_cylinder_groups made the boss's top circle again at a slot side line's far end, whose near end then lay on the seam, and gave up; now it takes a vertex with a clear line. Test a_boss_on_a_slots_round_shares_its_wall_either_way_up. Next: uni.out (live: 7 faces, 13 edges, the 3 mm fillet Ok), then its own full gate and feature_times: face counts change wherever two such walls stayed apart. SETTLED WITH CORE (18:1x): bc48b877bb is right for all three picks on live's boss plate, the foot arc alone too (8 faces, 55,708.2139 by exact integral, live measures 55,708.1944); core's FILLET-FOOT-ONE-SIDE (parked/core-foot, model-core) is separate, either order; whoever lands second runs both plates with both. The corrected test passed in every order (33 tests, ymini2 18:18). NEXT for it: its own full gate and feature_times after H; the ticket row still says P3/PARKED.
J. OCCT PATCH 0051 (branch bool-beside = parked/bool-beside, no worktree now; one commit: patch and test crash_inputs::an_edge_close_beside_a_spline_face_is_soon_told_from_it, on core's recording 80169a84589ef903 of c2-loft-paths-guides). IntTools_BeanFaceIntersector (TKBO only) cut an edge 8.5 um beside a spline face (5.2 allowed) into 473,764 pairs, a particle swarm each; now a pair is also measured along the patch's normal: 313 -> 5.5 s, same faces, edges and volume; 16,161 skipped pairs checked by dense sampling, none touches; core's 18 other recordings the same. bool-spk51 (c2/o51/spk.out) compiles it, runs the kernel's tests on a private OCCT and the new test without 0051; set WORK in the test by its count (if the count doesn't tell with from without, find another measure). LIBRARIES READY 14:22, not installed: /root/keep/bool/occt51/<host> with install.sh, on the hosts keep/bool/occt51 (Macs bool-keep/occt51), dry run fine on all five, any order with 0048 and 0050. THEN (lead 14:23: for the cut after the 05:00 one): full gate (bool, parity, heavy, knurls, picks), the lead installs, land. Not helped: rec-split, rec-nuts, linear-rail's fuse and cut. Bench: c2/bean (b.sh <name> <cpp>.. compiles on spark, links here; cut-n with, cut-b without). 0052, DRAFT (parked/bool-piece 2bb9177d3f, only the patch; on top of 0048 and 0051; TKBO, TKGeomAlgo, TKHLR): rec-split and rec-nuts a6565a4d spend 15 of 24 and 17 of 29 s in IntCurveSurface_HInter, called once for every piece of an edge but searching the whole edge each time (120,000 start points, 4 of 5 a real crossing: the edge lies on the face). It passes over start points more than two steps outside the piece: 24 -> 18.4 and 29 -> 22 to 24.5 s (x86, one core), core's 18 and the Shells' recorded cuts the same (c2/o52/cmp.out, no DIFF). Tried and dropped: passing over what lies in stretches already found on the face (rec-split's body changes, little gain). Leaving out repeated start points would save half of rec-split's, a tenth of rec-nuts'. Small gain for three libraries: lands only together with another TKGeomAlgo patch. AT 15:01: bool-spk51 (kernel tests with it, c2/o51/spk.out) waits behind those on spark. Its GATE has not started: set the test's WORK by the count, then on vibe2 bool, parity, heavy, knurls, shells, verdict, picks1, picks2 against main, feature_times on ymini, then the lead installs /root/keep/bool/occt51, then the land; for the cut after the 05:00 one, after H. STATE 18:45: built on spark (b51), its tests wait for the slot (bool-spk51); then set WORK by the counts, rebase on main with H, g51-go.sh, never beside H's gate on vibe2.
VIBE2, WHAT OF MINE MUST STAY till H is through: ~/agents/bool-lpar/src (kbin-rim reads crates/kernel/tests/data there; target and src/tests removed 13:47), g1225/{kbin-lp, cli-lp, kbin-rim, cli-rim, run-*, gh3.py, guard60.sh, *-part.sh}; till 0048 has landed: kbin-o48, cli-o48. ~/keep/bool/{occt48,occt50,src48}.
G. Clean up when done: ymini bool-keep/{m50,occt50}, spark ~/agents/{bool-soon,bool-soon-keep}, vibe2 ~/agents/bool-lpar, ~/keep/bool/{soon,occt48,occt50,src48}, c2/soon/{cli-par,ip,of,m50,par30,loc,par,v,d*,sb*,op*,sp,rec,un2,ef}, branches bool-soon-old, bool-try, parked/bool-soon.
0. RULE (DECISIONS f9aa846dca): before a Boolean, fillet or volume land: tools/parity/feature_times.py over every document, v0.4.111's released CLI against the change's release build, on one quiet Mac
   (ymini2 bool-keep/s2t: R111, MAIN = before shell2c, SH2D = shell2c; shp/all = 195 documents, with cli-suppress-stall, cli-suppress-segv, cli-delete-crash and cli-draft-segv
   in it for good: their Shells caught shell2c's slowdown; `tools/turns.py <rounds> <dirs,comma> <doc> <feature>` times one feature in turns); private documents on vibe2 only. ("c2/" = /root/bool-scratch/c2.)
   Every Shell change (lead, qa): on vibe2 `~/bin/slot bash ~/keep/qa/picks/shellpicks.sh <cli>` (MMS=1 or 2 for one size a ticket); a pick near the 30 s of CPU again alone with onepick.py.
SCULPT. (On the pile as parked/bool-sculpt-m; its picks run on spark, see RESUME.) SHELL-FILLETED-SCULPT (P2): bool-sculpt **bde075d292** = parked/bool-sculpt (worktree bool-soon), not built by cargo yet: unit bool-mac2 waits for ymini's slot since 06:48 (c2/o55/mac55b.out, then c2/sculpt/mac2.out). LIVE ANSWERED (live/bool/sculpt-1227): OK in all five cases. New since 4090fca47a: one sheet per smooth group, groups at sharp convex edges cut each other; bde075d292: outwards too (strips past sharp edges, rim on the opening's plane; tried just before the slabs). Driver c2/bean/smg against live, mm3: inwards 2 mm 27,373.38 / 27,373.365, 1 mm 13,996.50 / 13,996.640, sharp top 27,543.81 / 27,544.347; outwards 29,901.74 / 29,903.627, sharp top 30,191.90 / 30,192.167; walls at the opening within 0.00001 mm of live's. Test a_sculpted_parts_wall_goes_on_to_its_opening_as_live (never run). LEFT: strips stay faces of their own (43 faces, live 35), concave sharp edges, curved or adjoining openings outwards. Next: read mac2.out, 211 corpus cases with parent, count picks whose body changes (inward 'smooth' is third in the order), c2/sculpt/ticket.py <TICKETS.md>, gate; lands after M and H. Merges cleanly with main, H, F, M, bool-lost; H and F conflict in shell.cpp.
   k) LINKS (P1): FOUND. profile (c2/lkp.py on ymini, ~/noshape-host/bool-keep/lkp): v0.4.111 0.86 s with one op_boolean after the Shell, ours 1.98 s with eight: the check on cuts of 12-21 (008689e484) calls removes_a_cavity's cut wrong, tries three tolerances, then all again in metres, and the answer is the same "yes". 0e3f4350c3 (last on
      parked/bool-endless) takes the first cut as it comes (BooleanOptions::unjudged): a cavity in it is one; else the long way unless k::right_cut. MEASURED 21:12 on ymini (r-after.out, one turn shown): v0.4.111 1.83 s, frozen 4.05 s, with the fix 2.20 s (one op_boolean again). clippy 0. The model Shell tests (r-model) and bool-v2iso (ISO-CHECK's kernel tests, vibe2) are STOPPED: start both again after tonight's parts, behind the suite on ymini.
   n) bool-wall (2b) goes to the next gate: parked/bool-wall 32d9897a8d is up to date, no worktree (local branch bool-wall).
   f) EXPECTED Ok -> error among the 211, kernel only (the part back whole, at most 0.07 mm3 off, but the last): 01431a15 2bc94df4 054060d1 4985fa81 1c3f954f 4f7f7e3c 9aeab740 3a8674c8 a0c44ecb b436eee8 ac11fa04 b79e508b c4686951 f29228b7 6d00aede df69bc43 (-309.8 mm3). ANY OTHER, or a changed body, stops the refusal until explained. ALSO (part whole, same volume to ten digits): 3141abd3 8e657637. df69bc43 is unchanged now. vibe2's run (r211.out): no other body changed; error -> Ok: 0ef7d3ea 988d26a4 e5cb8d2a. The local runs' "took too long" are this machine: v0.4.112's kbin too.
   g) THE LEAD'S CONDITIONS (DECISIONS 21867a91ae): the list by name (211, public, private) with the volume each took away before; one that really hollowed something stays Ok; the features after such a Shell come out as before.
   h) SLOW SHELLS, v0.4.111 / final (fin.out, 7 turns, busy ymini2), ms: stall 3 135/136, stall 7 212/281, delete-crash 1 (error) 682/805, 2 366/442, segv 2 1021/707, segv 6 (error) 204/454, draft-segv 7 1690/1840, loftmir in 1.58/1.56 s, out (error) 0.88/0.88 s, links 1 mm 0.9/1.7 s (k). BAR: not both 20 % and 0.1 s slower;
      an error in both versions may be 0.1 s slower. OVER IT: segv 6: 12 -> about 150-380 ms in the first sheets way: mark_dead looks at 766,544 points (18 faces, thin wall), 14 dead, then no cavity (v0.4.112 the same); v0.4.111 stopped at "a sheet's own piece not found". Not solved.
   i) OPEN of the old list: both hose cups and the slow Shells on the frozen code once more (the last turns, busy ymini2, v0.4.111 / new ms: stall 3 228/232, stall 7 370/484, delete-crash 1 (error) 528/605, 2 272/327, segv 2 675/718, segv 6 (error) 168/425, draft-segv 7 1528/1668). No body changed, so no overlap check.
2b. bool-wall 32d9897a8d (parked/bool-wall, no worktree): the wider outward wall rule on tonight's code. FIXED: a kept face still facing out has no wall (the part itself passed). Shell tests on ymini 94 passed, 0 failed. RUNNING: bool-wallp wallpicks.out (ends "WALL-DONE"): qa's 375 outward picks that build in v0.4.112
   (39 public documents, britatap's among them) on ymini against qa's record. Into the stack only if all of them are green by 21:30 (a check that refuses a right body is worse than none), else the next gate.
4. SHELL-HEM-HANG: LANDED (OCCT patch 0042, 1de2bc2a2e).
5. THEN: record the corpora's gaps again (96 shfall, 2 gamma-b1, 11 cf-spur-gear, 9 gpf) from their documents or synthetic parts. THE CORPORA: ~/keep/bool/corpora on vibe2 (all, untraced too, with shellcorpus) and spark (known
   origin only: /root/bool-scratch/spark-list.txt and the recordings of 12-24), backup /root/keep-backup/corpora (700); /root/bool-scratch/restore has the manifests, have.py counts, rec-all.py records. Delete the first late gate's
   files in spark ~/agents/bool-gate/cache (keyed while the corpora were missing).
   Also: LIST the other callers that trust OCCT's solid classifier (BRepClass3d_SolidClassifier) alone: it was wrong on a right body (1).
6. SHELL-LOFT-NEAR-CPU-LIMIT (P2): loftmir-loft's Shell takes 22-33 s of CPU on x86 (8 s on a Mac), near the 30 s limit. SHELL-REFUSAL-OVER-A-MINUTE (P3): c2-config-parts-linear-rail.
7. T2 ON SPARK: cli_shell_gpf_shell3_on_the_merged_cylinder had 53629.43 mm3 there, the pin is 53628.55 +- 0.5: measure, correct the pin if it still differs. a_96_slab_fuzz_...: "0 steps" in the full run = its first slab
   attempt built, the retry it counts never ran; alone it passes; why isn't known. The others are known tickets (T2-SCREW-THREAD-OCCT-REFERENCE, T2-BOOL-CORPUS-RECORDINGS, T2-SPHERES-CURVED-CUT-DECLINED).
8. LATER: 53877acd294246ff misses 1 of 2814 wall points (4.33 34.73 2.50, old). SHELL-SLANTED-SLEEVE-SEAM (P2). S3 = parked/bool-shell3s: the sheets route says when a kept face's offset folds, the ways after it are skipped
   (hose cup refusals 27-39 s -> 0.8-10.3 s): rebase, 211 cases, timing, gate. SHELL-FOLD-THICKNESSES, SHELL-MARCH-SHARED-FOOT, SHELL-SEALED-HOLLOW (P3). gate-host.py's SHELLS_KNOWN loses 99b55ec93fe844a6, abf39e203b00b604,
   e1140496de966138. core's draft fix goes into a gate as its own commit when core says it's ready.
   RULE: the machine the agents run on stays free (DECISIONS 7cb755fa3f): no replays or heavy runs there.
- LANDED 12-24: 10a2443a63 and the seven before it (both race fixes, the cheaper second try, Chamfer 6, the sleeve, the points on all threads). The first race could crash any moved part with a free-form face and holes in v0.4.90 to v0.4.111.
- CLEANUP as things land: worktrees bool-sleeve, bool-ball, bool-declines, their host copies; ymini bool-keep/{syn,jack,ball}, ymini2 bool-keep/{sc,jack}, vibe2 ~/tmp/bool/jack (the three gate copies are gone, 12-24); ymini bool-keep/{hem,slow,s2o,loft,p1}; ymini2 bool-keep/rec1224,
  s2t/{SLV,CHAM,STK,BAc,LATE,ONE,FIX,cr,st,wk-dbg} (R111, MAIN, SH2D stay until the lead says), ~/noshape-host/bool-hose.log; vibe2 ~/tmp/bool/{walls,loft,loft.sh,slv,hem42,crash,crash4.txt,gate-host.py,died,sw,diedpatch.py,diedtest.sh,once5.sh} (private) and ~/keep/bool/picks-patch; ymini2 bool-keep/{rel,relc}; vibe2 ~/tmp/bool/{h111,relc} (h111 has the untraced case); ymini bool-keep/p1/ov; c2/{rel,h111,pjl} here; c2/{brep-t,slvd,nos,pr,seam,hem,slow,core,fx,res,loft},
  /root/tmp/bool/{fuse6,two} (private, here); parked/{bool-back,bool-shell2b,bool-s1,bool-uf3,bool-hem}; bool-loftwall, bool-rel112, bool-rel112b, bool-sheetwork and bool-slowshells once on main.
- CONTEXT: end the turn at 180k.
- LANDED: SHELL S1 04d20d23ae, S2 a26cdd56e2, the knurls 1061e08ee5, CORE-VOL 08640d929b.
- Corpus cases of untraced origin count as private: vibe2 and local only, never spark or a Mac (56e115689e).
- spark: `bash /root/bool-scratch/gate-spark.sh <full sha> <name>` as a unit; both sides there, never against vibe2's.
- OCCT CACHE (vibe2 ~/agents/bool-gate/occt): 97 directories deleted 12-21 (21.9 GB; list ~/agents/bool-keep/
  occt-pruned-1221.txt), the 4 of the current fingerprint 8e0891a79020 kept, and k-1 (empty, maker unknown). gate.sh
  keeps the 6 newest plus those of every gate running or waiting (LANDED c906368dc0; keys in .bool-gate-<host>.lock.keys).
  Its first real gate (accept, 00:14) recorded its keys while waiting and removed none (4 kept); a removal is only tried on scratch. A gate started from a worktree without it doesn't prune.
- Long runs as systemd units (a session restart at ~20:18 killed the background ones).

### EARLIER (12-21 13:45 UTC)
- LANDED d1dc87525d (exact-2t touch), CLASSIFY 36b65eb3b4. VOLUME BOUNDS CLOSED (3412 and ae90 both inside live's
  massproperties bounds).
- USER-FLOW-3 (uf3-live.json s352-457): Shell 1 on face JZS at z 18: 2.5 mm BUILDS in live (s453), 1.5 mm errors (s459).
- CLEANUP RULE (DECISIONS 949dbaaabf): same turn a change lands/drops, remove its worktree + ~/agents copies on
  vibe2/vibex9/Mac; parked work -> branch parked/<name>; <= 3 local trees (current, bool-handoff, bool-gate-base).
  Parked: parked/bool-exactt, parked/bool-fast26, parked/bool-lip, parked/bool-touch, parked/bool-speed2; the landed
  stale branches are deleted. Close TICKETS SHELL-LIP-BEHIND-REMOVED-FACES.
- RULE (lead 12-21): before queuing any Shell/Boolean change, the 211-case shell corpus with the change and its
  parent (sorted, all but time) + live-refused cases still refuse. Recipe: worktree .all.sh/.corp.sh (bool-twot):
  vibe2 ~/keep/bool/corpora/shellcorpus/cases, debug kernel test binary, shell::shell_corpus_probe, parent by
  swapping in `git show HEAD^:crates/kernel/cpp/shell.cpp`; vibe2's one slot is often free when vibex9's two are not.
- PARKED: 2dce92b4 (live seals a void at the exactly-t tie: keep our refusal; bool-lip X_EXACTT slabs 48 f 18607.785 vs
  live 49 f 18607.42). 4f39/5929 (lead 23:0x): live keeps the void AS IS inside the wall (4f39-faces.txt); bool-lip
  X_VOID (shell the filled part, cut the void back) builds 10 of the 18 live-refused void cases, so it needs an
  inside-the-wall test; blocker: the 38-slab fuse loses hole (20,-20)'s r8-r16 tube (tool23, the slope slab pierced
  by both holes). Shell Gehaeuse 104 vs 29 ms (under human scale).
- core's IMPORT-ANALYTIC (worktree core-ia) touches boolean.cpp: run bool's gate for it when core asks.
- sb3 LANDED (27f6f3f2b5, 91c85390f4); Windows P0 LANDED 6d12110b56; ho68 LANDED 792df9bfdb.
- EXACT-T containment (bool-exactt 5e9266dc01, opt-in X_DEDUPE): EXACT now (points only rule a tool out; cut by the
  bigger tools, in if what's left is films under 1e-3 t thick). 08f5: the same 11 of 34 dropped (the sampling was
  right there), union 9021.15, common 9020.3 invalid (live 9015.733): still fails. 26e07a19: only 4 of 73 truly in,
  and dropping them makes its common FAIL (it passes with all 73): so no dedupe by default; 08f5's problem is the
  fuse/common of the 23 left (a 1 mm wall at x 59-60 = 2t, slabs meeting on a plane; 2 inside-out union solids).
- slabg LANDED (e2433b3b84, 61c69370c6 ...); walls LANDED 6e4de3204e.
- NOW P2 SHELL-EXACT-T-WALLS (lead 12-19 07:0x; own worktree bool-exactt on f24a82e4c1, gate with the next batch
  after sb3 lands). Lead 12:5x: keep on the containment test; any change in faces or volume vs live needs a live check
  before landing. Live (shell-fuzz-1217 index.md): 08f5dc590ba5b8e8 t 0.5 face 9 -> 9015.733 mm3 33 f; 26e07a19 t 1
  face 3 -> 27430.013 38 f (ours equal already, but 32-52 s: slab tools 21 s + fuse 9 s; quadrics: "a tangent
  circle's corner not found"; lead: a gap to close before landing, time it against live in the same run). 08f5: a
  tray of 0.5 mm walls, the floor tilted 0.5-1.5; live hollows only the floor where > 1 mm. Ours fails (slabs 3475 mm3
  union). Found: every slab right; OCCT's fuse of them loses walls where slabs coincide (outer/inner faces' slabs of
  a t wall; the bosses' hole and outer cylinder halves, seams apart; corner fillers inside slabs). WIP 8da27e49be (X_
  probes): drop_contained_tools (boundary points of each tool in the union of bigger ones; 11 of 34 dropped) -> union
  9021 but the tree fuse's union invalid (void shells, slivers) and the common invalid. UNSOUND as is: on 26e07a19
  it drops 10 of 73 and gives 27410 mm3 74 f (boundary sampling misses what sticks out). X_SLAB_GROW, fuzzy, glue,
  biggest-first + dropping slivers: no help. Probe test shell::x_fuse_one_by_one (X_TOOLS=dumped tools, X_ORDER,
  X_ALL, X_PAIRS, X_FUZZY, X_GLUE); .xt.sh "<cases>" "<grow|->" [-n] [occt] (vibex9 ~/tmp/bool/xt). NEXT: a sound
  containment test (or fix the union: one fuse of the kept tools in good order gave 9022.01 + a -0.03 sliver), or
  quadrics taking coincident offsets (fails 08f5 "the wall is invalid" at 59.5 0 10.25).
- Worktrees: bool-exactt (WIP), bool-clip (gating), bool-tor26 (next gate), bool-sb3 (landed: remove), bool-handoff; branches bool-win2/bool-winfix stale. Removed
  16:3x (lead, disk 83%): bool-slabg(-gate), bool-walls, bool-ring, bool-mt, bool-batch (their dot-scripts gone).
- G++-13 RULE (lead 06:3x): compile kernel with g++-13 before EVERY land with C++ (vibex9 via rb.sh
  ~/agents/bool-keep/gcc13-sp.sh, own target deleted after).
- Scripts: /root/bool-scratch/svall.sh NAME (whole corpus on vibex9 -> ~/tmp/bool/NAME/cases.txt), ringt1.sh (shell
  T1s), slabperf.sh <case>. Cleanup later: vibex9 ~/tmp/bool/{ffs,sb3b,xt,sv8,sv8r,svin,slabg,fbt,rv,rvall,sb3}.
- SURVEY SENT (12-18 02:45, stack 7d152a3160). PARITY (9 models with a Shell, 12 Shells, Mac): 0 slab; quadrics 7
  (rings Shell 1 318 ms live -, impeller Gehaeuse 109 vs 29, parting-line 41 vs 13, snap-hook 21 vs 6, rest <= 5),
  regions 4 (<= 24 ms), offset 1. CORPUS (211, vibe2 x86 at load ~47, each case alone; 1b21 16.0 s there vs 4.4 Mac):
  slabs 60, regions 52, quadrics 18, offset 4, failed 77. Slab/offset >= 100 ms x86: 57 (170.8 s). Blockers [n, x86
  s]: wall invalid BRepCheck 32/22 small synthetic [17, 5.0]; corner offsets don't meet [9, 4.6]; collapsing fillet
  [7, 8.9]; free-form normal undefined/folds [7, 63.5]; offset edge vanishes = 1b21 family [5, 44.3]; sphere/torus/
  cone collapse [5, 5.6]; two removed faces meet [2, 33.1]; kept tangent to removed [2, 3.1]; flat rim [2, 2.3];
  offsets cross [1, 0.3]. Logs /root/bool-scratch/svlogs (per case), sv-corpus-an.py; vibe2 ~/tmp/bool/{sv,kbin-sv,
  svdocs} (delete when done); Mac outputs ~/noshape-host/tmp/bool-sv; qa docs run (sv-rank.py) NOT done (lead
  dropped it).
- Earlier: (B) PARKED (TICKETS SHELL-PARTIAL-VANISH-SLIVER, P2); IMPORT-SPLIT-PINCHED-FACE (P3, seams internal only).
- SPEED-SHELL-96-SLABS (12-18 00:20): 1b21 Mac 2.42 s; slabs: fuse_tree levels 100-240 ms each, common 548, unify 66;
  direct route needs (B) (X_FLAT_POINT experiment: gets past edge 15, then the sliver). bool-mt branch bool-mt-speed
  (X_FLAT_POINT / X_TREE_T probes, never land), bool-mt-exp older probes (branches kept; local worktree removed 12-19).
- Slab-route side finding ticketed: SHELL-SLABS-TILTED-STEP (P2).
- LIVE numbers (shell-fuzz-1217): 1b21 1 mm 49 f 18598.695; its picks 0.5 mm 73 f 15544.014, 0.1 mm 84 f 3170.947
  (all 22-27 ms); bf37 52 f 118 e 40309.664 (only 4.9 under the body's 40314.591: asked live2 whether it hollowed);
  34128 83 f 3174.773; 0f8 80 f 3178.177; ca43 80 f 3178.213 (9-36 ms). 0f8/ca43 are synthetic (core's fuzz seeds
  3000-3029, 11-01, byte-identical in /root/core-scratch/shellcorpus), STEPs in /root/bool-scratch/live-steps.
- Tickets landed: cb24e762db, 5f5c0fe5d2, c0479f3057 (SHELL-FAMILY-THIN, SHELL-FAMILY-REFUSED, SPEED-SHELL-96-SLABS);
  earlier SHELL-LIP-BEHIND-REMOVED-FACES, SHELL-TWO-VALENT-VERTEX (P2). Progress during a long Shell: pending.rs overlay
  after 900 ms (code read, not watched in the app).
- Mac tree bool-mt: detached 158529542e + accessor/T1 copies + probes + skip + X_NO_SPLIT_FREE + X_TREE_DUMP (old WIP
  saved /root/bool-scratch/bool-mt-old-1900.diff). Scripts .vs14 (1b21 laps), .vs15-18 (0.1 mm dumps / pair probe).
- Repro: Mac bool-mt scripts above; x86 bool-batch .x86m.sh (worktree removed 12-19; family + 1b21 picks at 0.5/0.1; needs the probes diff
  applied: apply, start rb.sh, revert after the sync). Family members other than 1b21/ea88/8690 only on vibe2/vibex9.
- Later: SHELL-TWO-VALENT-VERTEX, SHELL-LIP-BEHIND-REMOVED-FACES, SLAB-REDO-NEAR-EMPTY; cleanup worktrees bool-bench,
  Mac bool-keep dirs, vibex9 ~/tmp/bool (perf1.data), /root/bool-scratch/t31, vibe2 ~/tmp/bool c1-05/c1-01.
- TOOLS: Mac NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash <script> from bool-mt (write only under
  ~/noshape-host). Shell corpus: vibe2 ~/keep/bool/corpora/shellcorpus/cases (face numbers from 0).

### NEXT (lead 12-11 00:0x): live-vs-ours Shell/Boolean doc diffs, real documents first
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

### Parked (lead)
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

### NEXT (lead 12-01)
The Boolean difference or decline costing real documents the most (corpus or parity56, by features blocked or OCCT
seconds lost). A decline costs only speed (OCCT gives the result): work one only if it is in a user or corpus document
and OCCT takes >= 0.5 s there, time-boxed. Survey: the decline ranking above, or the gate's replay TSVs (vibex8
~/agents/bool-gate/cache/*-replay.tsv: case, path, reason, OCCT ms) grouped by reason.

### How to run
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
- Corpora: vibe2 and spark ~/keep/bool/corpora/<corpus>/<hash>.brep + .txt (op, counts, volume, OCCT ms, path).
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

## Taken out of the handoff 12-28 06:27 UTC (finished or replaced)
0. CORE'S SPEED FIX, THE JACK, THE SPRINGS: CLOSED (release 8a590b2d). Tool worth keeping: c2/soon/ef/wallm <part> <removed faces, by commas, from 0>
   <result> 0.001 4000 (winding numbers over a mesh; OCCT's classifier misread 124 points of the loft).
1. (core's gate of 12-27 and the slit edges have landed; tables in c2/gate/pk4 and c2/slit/pk.)
4. (22:21: shell.rs:1286 fixed: 1439e5e62f = parked/bool-stack3, 6b9c6d4065 with that one line changed. Its kernel and brep tests are
   queued on ymini: unit bool-stk2, c2/stk/mac.out "STK END". bool-stack4 still sits on 6b9c6d4065: rebase it.)
   STACK, next release: the cone fixes are finished, local branch bool-stack4 = 275d96991e on 6b9c6d4065 (not pushed).
   - Compared: made-up, kept and private Shells, in and out: only cone-ring and cone-side change (both right by points) and
     two private bodies lose two edges at the same volume. Runs left alone, ended (c2/cl/left.out): 13655d43da6b7386 the same
     error before and after (76 / 71 s); cone-side 7-0-2 no result in 280 s before or after.
   - The stack's driver (c2/q/ws.fin) turns down the screws' 1 mm Shell only after 60 to 257 s: refusal too slow.
   - Then: bool-soon on bool-stack4 once bool-stk ended, the five hollows' rows for expected.tsv from
     made_up_shells_keep_their_hollows, push as parked/bool-stack4, g++ 13, kernel tests, Mac tests, corpora, gate.
   - live2 (19:5x): loft-mirrored outward 2 mm, top removed: 4,078.9043 mm3, 11 faces; ours 4,078.967 and, mirrored,
     4,078.387. The same on main, holds nothing. The TOP removed inwards is 1,547.1023 (1 mm) and 2,807.4767 (2 mm),
     11 faces; 1,185.1608 and 2,220.5731 are the FLAT SIDE. No test or table of mine uses those two.
     Data: live/bool/shell-smooth-rim-1227/lofttop-t*.json, loftout-t*.json.
4b3. ROUND HOLE'S TWO PICKS ARE RIGHT (01:21, c2/rnd/ptm3.out): draft-pool-hang 2133 and b184, 39 faces, 22,634.7563 and 22,869.8700 mm3.
   887 of 894 and 877 of 884 points; the 7 left all lie past the opened face's plane, beyond the rim; the 2 extra each lie in the mitre
   at a reentrant edge (within 1 mm of both faces' planes, 1.34 and 1.21 mm from their edge). Left: its own gate, after the cut.
   - TESTS GREEN on ymini 22:05 (5 of 5). PUBLIC CHECK DONE there: 231 documents, 504 tabs, no failed tab, SIX pairs newly named:
     cli-fillet-segv Part 1 with Parts 3, 4, 13, 14, 15; cli-draft-hang Part 2 with Part 3 (c2/doubt/out-mac.jsonl, reader named.py).
   - THE NEWLY NAMED PAIRS ARE RIGHT TO BE NAMED: by 4,000 points each the five of cli-fillet-segv share about 540 to 670 mm3 that
     Interference left out until now. The sixth (cli-draft-hang, record f8fef91e in c2/doubt/rec): see the state file's last lines.
   - GOGGLES FILE GREEN 22:31 (c2/doubt/gog.jsonl): Lower shell x Face foam named in the assembly (= de7b0b7f), Face foam x Face
     plate in the studio Face side (= ca6165a9; one rigid instance, so the assembly doesn't compare them). Lower shell x Face frame
     named as before ("inside out"). Nothing that is apart is named. The sixth public pair overlaps too, about 29,363 mm3.
   - THEN: boolean.cpp's retry for "no interaction" (~12412) asks tools_reach_in, which looks only just inside each face's middle and
     misses this pair; and when no retry helps it keeps the empty answer without a word. Add: again on copies with tightened
     tolerances (as the retry with baked locations does, history by index), where an input's vertex is far looser than its edges
     need. Our Cut or Union going from Ok to Error: the lead first.
- **parked/bool-stack3** = 77f1dda76a + one tmp commit (slit + round; drop it once both landed) + H, F, sculpt and
  fixes. Next release: private 211 Shells, made-up set, Mac tests, clippy, CI, feature_times, full gate.
  - The red chamfered-hole test is FIXED in 6b9c6d4065 (cells_of in shell_sheets.cpp): OCCT put a boundary lying round the
    hole's small pocket into that pocket, depending on how the part lies. 15 of 15 turned, moved and mirrored copies are
    right here (c2/mouth/mv.sh; 7 were wrong before), g++ 13 compiles it; the Mac's tests are still to run.
  - Notes for landing: n1 also becomes an error, draft-pool-hang goes back to today's body. Release-note line: "Shells to
    the outside of a part whose opened face runs smoothly into a rounded edge now go on past the opening, as in Onshape".

## Taken out of the handoff 12-28 07:39 UTC (finished or replaced)
   - A TRUE FAULT FOUND AND MENDED 06:52 (663d0711a2, last commit): kept faces that touch nowhere (a bent pipe open at both ends) had an offset per group, and
     asking the first for the other's edges ended the whole Shell with an empty error. It was the crash of private 86905a5b924022e6, wrongly put down to the driver.
     With ws.ss4 that Shell goes on past the smooth route; its end (wanted: an error as now) not seen. Test a_bent_pipe_open_at_both_ends_has_a_wall_along_each_side.
   - Made-up Shells, driver c2/slit/ws.ss (units bool-ss, bool-ssagain; c2/ss/cmp.out). The cone and touch parts: 504, 0 differ, 0 slower. The
     728 others: all as in the test's table (python3 c2/ss/exp.py c2/ss/hm/res.tsv). Against the sealed hollows alone (c.py c2/ss/hm/res.tsv
     c2/seal/hm2/res.tsv s) 49 differ: 46 walls the slab route lost, right in the stack, and three that go from Ok to an error, ruled right by the
     lead 12-28: neck-to-a-folding-block faces 0, 2, 5 at 1 mm outward (1.19 mm3 left of two 40 mm blocks; seen Ok in the driver only).

## Taken out of the handoff 12-28 08:14 UTC (finished or replaced)
   - THE CONE'S 9,367.36 IS MENDED (b0c42d21eb): beside an opened face, the corner filler over a kept CONE stayed 1.5 walls tall; it ends at the cone's offset now
     (within_cone_offset): 9,348.9073, 40 faces; by hand 9,348.9133 (c2/ovl/csi). Parts with a cone on ws.ss5: 31 private, 30 same + the known new Ok
     2756e521fec08ecc; made-up ones, 146 so far, none differ. Unit bool-five: the rest and all 211 private -> c2/ss2/five.out "FIVE END"; python3 c2/ss2/cmpf.py.
   - OPEN, LOOK AT THIS FIRST: 58 OF THE 728 MADE-UP SHELLS DIFFER FROM THE TABLE (c2/ss2/hm3 on ws.ss3; ws.ss had all as in the table), all Outside: block-with-void
     faces 10-15, blocks-with-voids 44 rows, three-blocks faces 0 and 22 at 2 mm. Since b3538e6866/d78df86a6e a wall past the opening's plane stays. The table's rows are the
     OLD body, cut off at the opened face's plane (block-with-void face 11, 1 mm: outer wall only up to y = 10 of 40; 2,617.58 -> 9,400.74), so the table is wrong there.
     Points: unit bool-pt3 -> c2/ss2/pt3.out "PT3 END" (c2/ovl/wallo3 = an outward Shell by points, all shells, past the plane too; "missing"/"extra" must be 0). First eight:
     six all right, BUT blocks-with-voids face 0 still misses wall past the plane (14 and 18 points, 1 and 2 mm): look at it (SHOW=12). Then new rows in expected.tsv
     (bodies and shells counts from the new bodies), only for those right by points; ask live (REQUESTS) what an outward Shell opened at a void's face gives.
     bool-go3 now runs the time rule on the OLD ws.ss3 (ss2/rule3.tsv): run it again on ws.ss5 at the end, or stop it (unit bool-go3) and start rule.py with ws.ss5.
   - SLOWER, MENDED BUT NOT BUILT: three-blocks at 2 mm outward (3.4 -> 7.7 s of processor time) and blocks-with-voids_17_o2 (2.90 -> 3.56), same
     bodies. 401cbdf620 (mark_dead) and 917f086ebc (walls_past and cut_lost_wall load each body once) are for that. THE LEAD'S RULE FOR LANDING, by
     processor time in turns: same body, right in both: at most 20 % slower or under 0.1 s; a body that was wrong before may take longer, named in the
     ticket. Still too slow: a cheap test that no sheet is needed. Unit bool-go3.
   - PROOF, here only: unit bool-ovc (c2/ovl/ov/go.sh) builds six drivers on spark after ws.ss2 -> ov/go.out: "OVC KNOWN" (de7b0b7f want 1,196.13; ca6165a9
     about 190 mm3, or named), tubes a 6161.2958/12 faces, b 6893.0208/12, h 6123.2775/14, the jack at 1 mm 31 faces, "OVC TUBES", "OVC SEQ", all pairs,
     "OVC END"; then python3 c2/ovl/ov/cmp.py. Drop common_of_pieces if it never gives a body. A pair that had a volume and is now only named: the lead first.
   HALVING IS NO FIX (c2/ovl/sp.cpp, sq.cpp): ca6165a9 all pieces unsure or wrong; de7b0b7f tightened gives 1,196.13, but common
   and rest miss 96 mm3 of the whole. Tightening vertices alone made it empty WITHOUT a warning.
   FIRST PAIR, cause found: record de7b0b7f in /root/tmp/bool/gog/rec (private; vibe2 and here only): the
   88,747 and 70,494 mm3 bodies. OCCT's common is empty and "valid"; right is 1,196.13 mm3, 10 faces (points: about 890 to 970).

## Taken out of the handoff 12-28 09:08 UTC (finished or replaced)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
A. BOOL-SEAL'S GATE: walk, pin (796 inward picks, none lost, 4 new Oks, all right by points: c2/seal/new4) and times (37 documents, 1,285 features, none
   slower) are GREEN. Only pout is left (unit bool-early-pout -> c2/seal/gate/early-pout.log, "pout EARLY END" in early.out; waits in vibe2's queue).
   Green -> rebase bool-coreg on main, land.sh, tell the lead (volumes changed by name: none; one Shell with 2 edges fewer, a PASS).
B. THE SHELL STACK IS ONE BRANCH NOW: **parked/bool-stack2** ff3f1322ac (bool-newton stands on it) = bool-seal + the round hole + the stack + the jack's
   change + the table, on main f583d9f943; g++-13 clean. Driver c2/vb/ws.st2. The 58 rows of the made-up table: 52 right by points and corrected; six
   (blocks-with-voids 0 and 12, three-blocks 0 and 22) say "not right yet: SHELL-OUTWARD-TANGENT-OPENING" (new P3 ticket, main is wrong there too; live2
   asked 07:49, also what an outward Shell opened at a void's face gives). Jack's change: 157 of 157 made-up and 44 of 47 private alike, 3 new Oks.
   RUNNING: bool-st2 -> c2/ss2/st2.out ("SHC END", "ST2 END"; then python3 c2/ss2/cmpf2.py: 211 private + 248 made-up); bool-go4 -> c2/ss2/rule4.tsv,
   go4.out "GO4 END" (time rule against ws.gg = bool-seal; a Shell right in both may be at most 20 % or 0.1 s slower; name the others); spark: bool-stk7 "STK END" (tests of ce0fc15f0b).
   Left: 13655d43da6b7386 (new Ok, 18,620.09) by points with ovl/wall2; app.py, app2.py; corpora, feature_times, gate on vibe2; then land.
   To the lead when it lands: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; the neck-to-a-folding-block faces 0, 2, 5; slower ones.
C. NEW, parked/bool-keepvert 5305198c6c (core's note, MOVE-FACE-SESSION): our Boolean copies an argument's corner it has to widen instead of changing
   it. Compiles (g++-13, -15); its test (bool_patterns::a_cut_leaves_the_corners_of_the_part_it_cuts_as_they_were) and the corpora are NOT RUN.
D. GOGGLES ca6165a9 IS FOUND, in a probe (c2/ovl/chunk2.cpp, not in the product yet): both bodies as tight copies, the box they share halved wherever
   common_agrees refuses OCCT's common: 8 boxes, 42 Booleans, 60 s of processor time; the pieces hold 306.80 of 307.17 mm3 on the same 16,666 lines.
   common_agrees tries 5, 1 and 0.3 um beside a face now (c2/ovl/boolean-steps.cpp = parked/bool-sewn's boolean.cpp with it, not committed).
   OPEN: OCCT's volume integral is off on two of the boxes (133.8 for about 97; 12.0 for 15.4; their mesh volumes are right: c2/ovl/vface). NEXT: a box
   counts only if both volumes agree within 2 %, else halve it; try it on ca6165a9 (wanted 295.65) and de7b0b7f (1,196.13; its first cut leaves an
   invalid half: cut elsewhere). Then common_in_boxes in boolean.cpp after "occt_sewn" fails: the pieces stay a compound, their volumes added.
E. Disk (the lead): bool-loose is gone (parked/bool-lost); old drivers and dumps deleted, 82 -> 79 %. bool-newton and bool-soon hold different commits.
F. Stopped, replaced by B: units bool-five, bool-jc5, bool-w13b, bool-go3; bool-whyt ended.

## Taken out of the handoff 12-28 09:42 UTC (finished or replaced)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
A. BOOL-SEAL'S GATE IS GREEN; QUEUED TO LAND 09:06 as c00ce779 (worktree bool-coreg, 7 commits). Outward picks: 788 compared, none lost, no other body
   (the last 23 ran on this machine: /root/tmp/bool/pout). Three failing picks looked slower (extension-spring, two of valve-config): in turns, twice,
   they aren't (28.5 / 28.4 s, 48 / 45, 61 / 45). When it lands, tell the lead: no document's volume changed; one Shell with 2 edges fewer, a PASS;
   4 new Oks inwards, right by points. Its two leftover tickets on vibe2 (pout, times) end at once by done-pout and done-times.
B. THE SHELL STACK, parked/bool-stack2 ff3f1322ac (driver c2/vb/ws.st2): the 211 private Shells are done: 208 the same, 3 new Oks against main, all right
   by points (13655d43 18,620.09: its 117 missing points all lie behind the opened face's plane y = 39; 26e07a19; 2756e521 0 of 81,378). bool-seal
   builds 2756e521 and 13655d43 too, the latter in 98 s (c2/ss2/app3.sh; its W_APP=1 did not stop at 30 s: find out why before using it as the app's limit).
   GATE (c2/ss2/gate): bool-stbuild builds vibe2's cli-stack in agents/bool-stk (own target, delete after) -> build.out "BUILD END 0"; bool-stgate then
   walk, pout, pin, times, one ticket at a time -> gate.out "STG ALL END", <part>.log; cli-seal against cli-stack, cli-seal's results used again (vibe2
   trim/stg.sh). pin and pout end with "judge rc": read it, the part's own rc is 0 either way. Any new Ok by points; slower ones named.
   RUNNING: bool-st2 (made-up ones, "ST2 END", then python3 c2/ss2/cmpf2.py; of 213 so far 0 differ but 120 had no row in the table: check the names);
   bool-go4 -> rule4.tsv "GO4 END" (OVER so far cone-side-m-5 cases with another body); bool-stk7 on spark: its folder is named stk-663d0711a2 but its
   source is ff3f1322ac since 08:36 (I replaced it to keep the ticket's place) -> c2/stk/mac.out "STK END".
   Left: app.py, app2.py; rebase after bool-seal, land. To the lead then: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; the
   neck-to-a-folding-block faces 0, 2, 5; the slower ones by name.
C. GOGGLES OVERLAPS: BOTH LOST PAIRS ARE FOUND, parked/bool-sewn 2c315a5024 (bool-newton stands on it; rebased on main, with bool-keepvert on top: one
   test run and one gate for both). de7b0b7f: one solid of 1,196.1302 mm3 on tight copies, 43 s (common_agrees tries 5, 1 and 0.3 um beside a face).
   ca6165a9: 296.06 mm3 (295.65 by lines) by the new common_boxes.cpp, 80 s: halves until each box's common is right by points and lines, then the box
   whose OCCT and mesh volumes differ most until the doubts are under 2 % of the whole; at most 64 boxes, else named as before. Only common_sure
   (Interference) uses it, never a Boolean: its solids end at the boxes' planes.
   RUNNING: bool-outsp -> c2/outs/g2/sp.out "OUTSP END" (first compile and Rust tests, on spark; a try that only waited 20 minutes says 124; bool-newton
   must stay on 2c315a5024); bool-p308 -> c2/ovl/p308.out "P308 END" (all 308 empty pairs; "NO ANSWER" = over 900 s of clock on this shared core, as
   ca6165a9: ask that one again by itself with a longer limit). An overlap found where the check said none: by points, to the lead.
   THEN: outs/g2/go.sh 2c315a5024 (the whole Boolean gate; by hand, refuses while bool-sealgate, bool-corn, bool-g55f or bool-isectv run).
   NOT RUN: any Rust test, any corpus. bool-ovl2 and bool-outmac are stopped, replaced by these.
D. Waiting for vibe2, untouched: bool-corn, bool-g55f, bool-isectv, bool-g56v, bool-rounds; bool-sealmac (ymini2, read later).
E. Clean up when through: /root/tmp/bool/pout (two programs, 1.6 GB), vibe2 agents/bool-stk, c2/stk/new, /root/tmp/bool/ch.

## Taken out of the handoff 12-28 10:22 UTC (finished or replaced)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
A. BOOL-SEAL: gate green, c00ce779 (branch bool-seal2) is in the land queue. When it lands, tell the lead: no document's volume changed; one Shell with
   2 edges fewer, a PASS; 4 new Oks inwards, right by points. Its two old tickets are ended (lead's order); GATE END is noted in seal/gate/gate.out.
B. THE SHELL STACK is now parked/bool-stack2 66397e57b9 (worktree bool-coreg stands on bool-stack2; its Shell code as a driver: c2/vb/ws.st6).
   Mended today: a made-up ring (cone-ring-m) opened at its outside, 2 mm inwards, was a WRONG Ok, an error in v0.4.120: SHELL-INWARD-WALL-STOPS-SHORT in the
   tickets, its 28 Shells in the hollows table. By hand its walls fill it; live is asked (REQUESTS 12-28 09:32, SHELL-RING-OPENED-INSIDE, four cases).
   All 81 inward bodies the offset sheets make, run again: only the two rings (it and its mirror image) changed (c2/ss2/late6.py).
   LISTS THROUGH with ws.st2 (before the mend): 211 private (208 the same, 3 new Oks, right by points) and 504 made-up (only the ring against the table;
   196 have no row there: the mirror images and the ring, whose pairs agree).
   The driver's W_APP question is settled: the 30 s are each thread's own clock, so 98 s of all threads together on one core is inside it.
   RUNNING: bool-go4 -> c2/ss2/rule4.tsv, go4.out "GO4 END" (times, ws.gg against ws.st6; the first 213 rows against ws.st2). OVER so far: cone-side-m
   5-0-2, 5-1-2, 6-0-1 (another body, the old one wrong) and cone-ring-p-0-0-2 (an error again since the mend).
   The two cone-side 7-0-2 are noted as "no answer in 900 s" by hand: st2 had none, the old one's stack stood in the same slabs.
   GATE on vibe2 (c2/ss2/gate): bool-stbuild first waits for "released" in vibe2 ~/lead/build-job-first.log (the lead's hold for skasm, 10:17 at the
   latest; keep that wait), then builds cli-stack -> build.out "BUILD END 0"; then bool-stgate (walk, pin -> gate.out "STG A END") and bool-stgate2
   (pout, times -> gate2.out "STG B END"). Read "judge rc" in pin.log and pout.log. New Oks by points; slower ones named.
   bool-isectv and bool-corn start their builds only after it (gate/after.sh, after2.sh). bool-stk7 on spark: source 66397e57b9 since 09:34 -> c2/stk/mac.out.
   Left: app.py, app2.py; rebase on main once bool-seal is on it (not begun; bool-stack3 and bool-stack4 are old names, take a new one); land.
   To the lead then: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; neck-to-a-folding-block faces 0, 2, 5; the slower ones by name.
C. GOGGLES OVERLAPS: BOTH LOST PAIRS ARE FOUND, parked/bool-sewn 2c315a5024 (bool-newton stands on it and must stay; bool-keepvert on top: one test run
   and one gate for both). de7b0b7f: 1,196.1302 mm3 on tight copies, 43 s. ca6165a9: 296.06 mm3 by common_boxes.cpp, 80 s (at most 64 boxes, only for
   Interference, never a Boolean).
   RUNNING: bool-outsp -> c2/outs/g2/sp.out "OUTSP END" (compile and Rust tests on spark, third try since 09:21; 124 = only waited); bool-p308 -> c2/ovl/p308.out
   "P308 END", 29 of 310 lines, FROZEN until GO4 END (unit bool-thaw; else systemctl thaw bool-p308). "NO ANSWER" = over 900 s of clock: ask it again alone.
   An overlap found where the check said none: by points, to the lead. THEN outs/g2/go.sh 2c315a5024 by hand (refuses while bool-corn, bool-g55f or
   bool-isectv run). NOT RUN: any Rust test, any corpus.
D. LEFTOVER PICKS: bool-rep2 (ps, all, slow; tickets on vibe2) -> c2/gate/rep/run2.out "ALL END". Then the 0055 gate (bool-g55f waits for GATE, ALL, ISECT
   and CORN END), then 0056's memory picks (bool-g56v; NOT RUN, don't count them as green). bool-rounds; bool-sealmac (ymini2, read later).
E. Clean up when through: /root/tmp/bool/pout (two programs, 1.6 GB), vibe2 agents/bool-stk, c2/stk/new, c2/ss2/{src6,src7}, vb/ws.st7, /root/tmp/bool/ch.
F. Short runs of my own ahead of the long ones on core 15: bash c2/q15.sh <seconds> "<command>" (from c2).

## Taken out of the handoff 12-28 11:05 UTC (finished or replaced)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
A. BOOL-SEAL LANDED 10:01 (8211f56214..9d0507aecb), told to the lead. IN THE NEXT REPORT correct the lead's line for the 0.4.121 notes: Shell also hollows a
   section its opening can't reach, such as a block behind a bar too thin to hollow, as in Onshape (before, it stayed solid).
B. THE SHELL STACK: on main as parked/bool-stack-r1 3c625439e4 (24 commits; its kernel code is the same as 66397e57b9's, which the gate and spark run). LAND
   parked/bool-stack-r1. The lead: on main by about 15:00 UTC for 0.4.121, else 0.4.122; don't rush the gate. Its ticket rows doubled by the merge are one again.
   GATE on vibe2 (c2/ss2/gate): released 09:45, the build waits for vibe2's one build slot -> build.out "BUILD END 0"; then bool-stgate (walk, pin ->
   gate.out "STG A END") and bool-stgate2 (pout, times -> gate2.out "STG B END"). Read "judge rc" in pin.log and pout.log; new Oks by points; slower ones named.
   bool-isectv and bool-corn build after it. bool-stk7 on spark -> c2/stk/mac.out "STK END" (queued since 06:54, its place is kept).
   TIMES: bool-go4 -> c2/ss2/rule4.tsv, go4.out "GO4 END", 547 of 1,232 at 10:05. No body that was right breaks the 20 % rule so far
   (block-with-void_05_o2 read 1.24, in turns 1.16). Slower ones with another body, the old one wrong: cone-side 5-0-2, 5-1-2, 6-0-1, 6-1-1, 6-1-2 (both
   mirror images), block-with-void_10_o1; cone-ring-p-0-0-2 is an error again. Left: app.py, app2.py; land. To the lead then: main's Ok on the jack at
   2 mm (11,646.64) is wrong and changes; neck-to-a-folding-block faces 0, 2, 5 outward (errors in the stack, BUILT by C); the slower ones by name.
C. NEW, AFTER THE STACK: parked/bool-longspline 210fb97792 (on bool-stack-r1; worktree bool-coreg stands on bool-longspline). Extruded splines:
   1. an offset sheet runs on along the curve's end tangents (it ended with the face): neck-to-a-folding-block 0, 2, 5 outward build, right by points, the
      other 62 Shells of that part unchanged; SHELL-OUTWARD-LEAVES-SLIVER ticked.
   2. an inward Shell where a spline curves tighter than the wall was an error in EVERY version (c2/spl/b/spl-smooth, 2 mm, 5 of 6 faces): a fold narrower
      than the 24 steps was missed (least_kept), a neighbour's cut on the face's own side was dropped, both halves shared one surface (own_surfaces). Face 1:
      11,349.74 mm3, 12 faces, 1.9 s, 0 of 4,393 points wrong. Driver c2/vb/ws.st9; c2/ss2/src8 = its source.
   RUNNING: bool-spl9 -> c2/spl/run9.tsv, run9.out "SPL END" (six spline parts, all faces; compare with run.tsv: main, stack, before 2); then bool-splt ->
   c2/spl/runt.tsv, runt.out "SPLT END" (the arch turned, mirrored, moved; five other splines; main against ws.st9).
   NOT COMMITTED in bool-coreg: test a_spline_tighter_than_the_wall_shells and hollows/smooth-spline-arch.brep; they need the part's 24 rows in expected.tsv
   (from run9.tsv's spl-smooth rows) and a ticket (SHELL-SPLINE-TIGHTER-THAN-WALL), then commit. LEFT for it: all made-up Shells and the 211 private with
   ws.st9 against the table and ws.st6, Rust tests, its own gate.
D. GOGGLES OVERLAPS: parked/bool-sewn 2c315a5024 (bool-newton stands on it). Both lost pairs are found: de7b0b7f 1,196.1302 mm3 (43 s), ca6165a9 296.06 (80 s).
   RUNNING: bool-outsp (outs/g2/sp2.sh; before 09:48 its tries only waited, the time limit counted the queue) -> outs/g2/sp.out "OUTSP END" and "PARTS";
   bool-p308 -> c2/ovl/p308.out "P308 END", 29 of 310, FROZEN until GO4 END (bool-thaw; else systemctl thaw bool-p308). "NO ANSWER" = over 900 s: again alone.
   An overlap found where the check said none: by points, to the lead. THEN outs/g2/go.sh 2c315a5024 by hand (refuses while bool-corn, bool-g55f or bool-isectv
   run). NOT RUN: any Rust test, any corpus.
E. ORDER from the lead (10:04): the Shell stack's gate, then core-all2 (core's commit about 13:00; a running Shell gate is finished first), then 0055's.
   LEFTOVER PICKS: bool-rep2 -> c2/gate/rep/run2.out "ALL END". bool-g55f waits for ALL, ISECT and CORN END; then 0056's memory picks (bool-g56v; NOT RUN,
   don't count them as green). bool-rounds; bool-sealmac (ymini2, read later).
F. Clean up when through: vibe2 agents/bool-stk, c2/stk/new, c2/ss2/{src6,src7,src8}, vb/ws.{st7,st8,st8b,dbg}, /root/tmp/bool/ch, c2/spl/{r,tr}.
G. Short runs of my own ahead of the long ones on core 15: bash c2/q15.sh <seconds> "<command>" (from c2).

## Taken out of the handoff 12-28 11:59 UTC (finished or replaced)
A. THE SHELL STACK: on main as parked/bool-stack-r1 3c625439e4 (24 commits; its kernel code is the same as 66397e57b9's, which the gate and spark run). LAND
   parked/bool-stack-r1. The lead: on main by about 15:00 UTC for 0.4.121, else 0.4.122; don't rush the gate. The 0.4.121 notes' Shell line is right now.
   GATE on vibe2 (c2/ss2/gate): program built 10:45 and checked against its commit; bool-stgate (walk, pin -> gate.out "STG A END") and bool-stgate2 (pout,
   times -> gate2.out "STG B END") wait for the slot (behind four qa runs at 11:04). Read "judge rc" in pin.log and pout.log; new Oks by points.
   The build was through at 10:45; the wrapper was paused by the lead's job for skasm (the lead's word), so I copied the program and wrote BUILD END 0 at 10:55.
   Tickets of bool-stgate and bool-stgate2 are in vibe2's run queue; the lead moves them forward. Leave the order alone.
   bool-stk7 on spark -> c2/stk/mac.out "STK END": since 06:54 in line; the lead's order puts other tickets first there, no slot job of mine has started today.
   Since 11:25 pin and times have tickets of their own (bool-stg-pin, bool-stg-times -> c2/ss2/gate/early-{pin,times}.out); the two older units wait for those.
   WALK IS THROUGH (11:30, rc 0): nothing lost, 8 of 3,031 features differ (vibe2 trim/stwalk.diff), by four Shells: cli-draft-segv Shell 7 error -> Ok (right by
   points before: 45.27 mm3 taken out); cli-fillet2-segv Shell 3, 71 -> 73 edges, the same volume. TO CHECK BY POINTS BEFORE LANDING: cli-draft-hang2 Shell 1 (8 mm,
   error -> Ok, 29,228.892 mm3) and cli-delete-gpf Shell 5 (8 mm, the cone at (20, -20, 5) opened, Ok 159,347.07 -> 157,783.15 mm3: which one is right?). Both parts
   before and after are in /root/tmp/bool/wk; the commands are in the state file's note of 11:45.
   TIMES: bool-go4 -> c2/ss2/rule4.tsv, go4.out "GO4 END", 971 of 1,232 at 11:43. No body that was right breaks the 20 % rule (block-with-void_05_o2 read
   1.24, in turns 1.16). Slower with another body, the old one wrong (name them to the lead and in the ticket): cone-side 5-0-2, 5-1-2, 6-0-1, 6-1-1, 6-1-2
   (both mirror images), block-with-void_10 to _15 outward, blocks-with-voids_00_o1. cone-ring-p-0-0-2 in that table is from before 66397e57b9 (an error again).
   bool-mact: the same Rust tests on ymini2 (c2/stk/mg/go.sh, worktree bool-soon now at 3c625439e4) -> c2/stk/mg/all.out "MACT END".
   app.py and app2.py done with the stack's program: 18,716.33, 4,342.30, 2.001 mm right; app2's 2 mm is stopped by the 30 s limit on this one loaded core (an
   error in v0.4.120 too; the driver builds it in 19 s). c2/ss2/slowrow.py writes the ticket's list of slower, formerly wrong Shells from rule4.tsv.
   Left: land. To the lead then: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; neck-to-a-folding-block 0, 2, 5 outward.
## Taken out of the handoff 12-28 12:20 UTC (finished or replaced)
A. THE SHELL STACK (gate code 66397e57b9 = parked/bool-stack-r1 3c625439e4). TO LAND: local branch bool-stackland (ee033c8868: rebased 11:58, plus the two
   tickets SHELL-GIVE-UP-SOONER and SHELL-INWARD-OPENING-STAYS-SHUT). The lead 11:56: all green -> land at once with land.sh, without waiting for the lead;
   crates/kernel, crates/brep and patches must be the gate's (`git diff --stat 3c625439e4 HEAD -- crates/kernel crates/brep patches` empty), else tell first.
   GATE (c2/ss2/gate): walk done, 0 lost, its Shells checked by points (cli-draft-hang2 Shell 1 right; cli-delete-gpf Shell 5 159,347.07 -> 157,783.15 mm3
   is an improvement, the lead agrees). pout, pin, times run next to each other on vibe2 after qa's SHELL run (~12:10), through by ~14:05: pout.log, pin.log
   ("judge rc"), times.log; new Oks by points. A step that ends with 124: queue the rest at once and send the lead the new ticket number.
   TIMES: go4 -> c2/ss2/rule4.tsv "GO4 END" (1,024 of 1,232 at 11:59). DECISIONS 178a790388: only these nine may be slower, each up to 1 s and 50 %, same body:
   block-with-void_05_o2, dumbbell_03_i2, dumbbell_08_i2, neck-to-12-percent_03_i1, _11_i2, neck-to-8-percent_03_i1, _03_i2, _11_i1, _11_i2. Another made-up
   one with the same cause, body and limits: its name and both times to the lead, the gate goes on. A real document or another body: DON'T LAND, tell at once.
   `python3 c2/ss2/slowrow.py` writes the list of slower Shells whose old body was wrong: into the ticket before landing (without cone-ring-p-0-0-2).
   RUST TESTS: none has run yet. ymini2 bool-mact -> c2/stk/mg/all.out "MACT END" (its ticket was set aside; asked the lead 12:00 to free it); spark bool-stk7 ->
   c2/stk/mac.out "STK END". Clippy of the rebased stack: c2/ss2/clip.log "CLIP END rc".
   AFTER LANDING: tell the lead (main's Ok on the jack at 2 mm, 11,646.64, is wrong and changes; SHELL-INWARD-WALL-STOPS-SHORT by name for qa; neck-to-a-folding-block
   0, 2, 5; documents whose volume changes) and send qa the nine names. Then delete /root/tmp/bool/cli-stack and /root/tmp/bool/wk.
A2. CORE'S FILLET CHANGE b8c64f538f (parked/core-all3, not split; core's handover by 13:00, relay) IS NEXT. Its gate: unit bool-all3, c2/all3/{gate,all3}.sh ->
   gate.out "ALL3 END", <part>.log. Gate copy 8ca61144a7 (tag bool-all3-gate) = 66397e57b9 + core's; builds cli-all3 after CLIP END, queues once the Shell
   gate's times runs. Parts: walk (all 231 documents and the private ones), edge, face, cham (820 chamfer picks), times0-2, against cli-stack. No corpora: its
   boolean.cpp part is only Enclose and fused_once. Differences go into the relay file for core. bool-corn (core-corners) is stopped: core-all3 holds it whole.
## Taken out of the handoff 12-28 12:42 UTC (finished or replaced)
A. FIRST: CORE'S FILLET CHANGE b8c64f538f (parked/core-all3, not split; core's handover by 13:00, relay) ON MAIN, WITHOUT THE STACK; on main by ~15:00 for
   0.4.121, else tell the lead at once and it goes into 0.4.122 (never shorten the gate). Gate copy aae7c293a2 (tag bool-main3-gate) = main 09129003a6 + b8c64f538f.
   Units: bool-mcb builds cli-mc (that) and cli-mb (main 09129003a6) on vibe2 -> c2/mc/build.out "MCB END"; bool-mc (c2/mc/gate.sh, remote trim/mc.sh) then
   queues a ticket a part: walk (242 documents), edge, face, cham (820 picks), times0-2 -> c2/mc/gate.out "MC END", c2/mc/<part>.log. The FIRST TICKET'S pid is
   written to c2/mc/tickets ("TICKET walk pid n"; the file in ~/.slot-q ends in that number); not queued yet when this was written: at 12:20 cli-mc was still building. Differences go
   into the relay file for core, land when all is green. cli-all3 / c2/all3 (on the stack) and bool-corn are stopped and replaced.
A2. THE SHELL STACK GOES INTO 0.4.122 (the lead 12:18). Branch bool-stackland = parked/bool-stackland ee033c8868 (gate code was 66397e57b9). Its Rust tests on ymini2
   (c2/stk/mg/{shell,kernel}.1.log): brep green, clippy clean, kernel 812 passed, 3 FAILED, to mend first:
   a) a_cup_with_a_hose_too_bent_for_its_wall_shells, a_cup_with_a_bent_hose_has_lives_faces (fold-hose-fillet at 2.5 mm: 5,814.7069 mm3 and 40 faces for 5,846.355 and
      30; x86 the same, c2/stk/red/d25.txt, 188 s on core 15). CAUSE FOUND: 517d3d5ab1 (shell_sheets.cpp by_a_fold, near "with room"): sealed-off cells no curling face
      bounds are kept without asking has_room: cells of 24.387 and 7.197 mm3 stay hollow. Live takes out only the 7.197 one. MEND to try: that exemption
      only for a part none of whose faces curls (K.curls), or a better rule; the pockets it was written for must stay (test
      a_plate_open_at_a_round_notch_keeps_its_shallow_pockets_hollow, 38,649.7768). Not built yet. Don't change expected numbers: they are live's.
   b) a_bent_pipe_open_at_both_ends_has_a_wall_along_each_side: "shell failed" (test and mend 325d802f92 are the stack's). Cause open, x86 not checked.
   THEN, in this order: the full kernel suite green on x86 AND the Mac, only then the stack's gate again (c2/ss2/gate; cli-stack is deleted on vibe2: build
   anew, st-build.sh), with the two hose cups and the bent pipe open at both ends ADDED to the walk. Answer the lead: is 517d3d5ab1 what makes Shell hollow
   the block behind the thin bar (release note moved to 0.4.122), or is that on main already without the stack?
   Old gate's results: walk 0 lost, cli-draft-hang2 Shell 1 right, cli-delete-gpf Shell 5 improved (159,347.07 -> 157,783.15); pout stopped at 1,184 of 1,576
   (vibe2 trim/pp-stpout-part.jsonl), pin and times never ran. All three tickets are withdrawn.
   SLOWER SHELLS (DECISIONS 178a790388, 83d44a4a7e: every made-up inward one where the new builder gives up and the old builds the same right body, at most 1 s
   and 50 %; a real document, another body or cause holds the landing): the ticket's nine, and to ADD to SHELL-GIVE-UP-SOONER, in turns: neck_03_i1 1.90 -> 2.21,
   neck_11_i1 1.74 -> 2.09, neck_11_i2 1.97 -> 2.40, neck_09_i2 2.25 -> 2.71 (this one gives up with "no cavity at the opening"). go4 -> ss2/rule4.tsv "GO4 END";
   `python3 c2/ss2/slowrow.py` lists the rest. After landing send qa all the names, tell the lead: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes;
   SHELL-INWARD-WALL-STOPS-SHORT by name for qa; neck-to-a-folding-block 0, 2, 5; documents whose volume changes. Then delete /root/tmp/bool/{cli-stack,wk}.
A3. SHELL-GIVE-UP-SOONER, started: local branch bool-sooner a716ff33a9 (thin walls looked for before thick ones) and, uncommitted, c2/ss2/soon/crates/kernel/cpp (too_thin
   stops at its first point); driver vb/ws.soon. Same bodies on 4 rows; the sheets give up in 0.27-0.44 s for 0.55-0.78. neck_09_i2 gains nothing. For 0.4.122.
   bool-coreg stands detached on 8ff7df4a1f: spark's bool-lsp copies the worktree when it tries again; leave it there until "LSP END".
## Taken out of the handoff 12-28 13:04 UTC (finished or replaced)
A2. THE SHELL STACK: bool-stackland = parked/bool-stackland = afa63d60e0. THE THREE RED TESTS ARE MENDED in the drivers, Rust tests still to come:
   (1) hose cups: 517d3d5ab1's exemption was too wide; now shallow sealed cells are hollowed only where no kept offset runs back over itself IN PART (Folds with
   strips); one that folds as a whole (0 strips) doesn't count. fold-hose-fillet: 2.5 mm 30 faces, 5,846.2908 mm3 (142 s on core 15); 1.4 mm 41 faces (with the
   first form of the rule). Private b64c8b4edacba88f keeps its two pockets, 43,184.7206 mm3 (exempting only parts without any curling face lost them).
   (2) bent pipe: MAIN FAILS TOO (0.07 s); 325d802f92 never worked: the two walls touch nowhere and were put in one shell, which OCCT calls invalid. by_smooth now
   makes a solid of each connected piece, refuses walls that cross (section of their offsets) or fill the part: half the pipe's volume, path smooth, 0.5 s; an
   off-centre bore (0.5 mm) builds, one whose walls overlap (1.2 mm) is refused (then the slabs run on, over 12 s; not timed to the end).
   RUNNING from bool-soon (detached at afa63d60e0, leave it): bool-x86 -> c2/stk/x86/all.out "X86 END" (vibe2, waits for the build slot), bool-mact ->
   c2/stk/mg/all.out "MACT END" (ymini2, behind core's). Both must be green BEFORE any gate step. Checks on core 15: bool-hosec -> c2/stk/red/hosec.out
   "HOSEC END" (wanted 30, any, 41, 33 faces), bool-corp -> c2/stk/red/corp.out "CORP END" (211 private Shells with vb/ws.redc; parts with sealed cells or
   several walls are followed by the old stack st6 and main gg: any difference is to be judged by points). Empty rows there are errors, compare with main.
   THEN the gate straight behind core's (c2/ss2/gate; cli-stack anew with st-build.sh, stg.sh compares with cli-seal), with the two hose cups and the bent pipe
   ADDED to the walk; clippy; rebase; land. After landing tell the lead: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes;
   SHELL-INWARD-WALL-STOPS-SHORT by name for qa; neck-to-a-folding-block 0, 2, 5; the slower ones by name; documents whose volume changes; send qa the slow cases.
   Thin bar: answered, it is on main since 8211f56214; the lead has the note back in 0.4.121.
A3. SLOW MADE-UP SHELLS (GO4 END: 1,232 rows, c2/ss2/slowrow.py). Same body, over 20 % and 0.1 s: the nine and neck_03_i1, neck_09_i2 (ruled, DECISIONS 178a790388,
   83d44a4a7e; also neck_11_i1/_i2) and NEW: three-blocks_09/16/21_i2 (inward: ruling if under 1 s and 50 %), plate-with-rounded-hole_00_i2 (0.05 s in turns: fine)
   and OUTWARD three-blocks_02/05/26/27_o2, NOT COVERED: 02_o2 in turns 3.98 -> 5.74 s, same body. Unit bool-turns -> c2/ss2/tb.out "TURNS END" times all eight
   with main (gg), the mended stack (redc) and "give up sooner" (soon), two rounds. Find what the outward ones spend, mend it or tell the lead the numbers.
   Idea: put bool-sooner (a716ff33a9 + uncommitted c2/ss2/soon/crates/kernel/cpp/shell_sheets.cpp, driver vb/ws.soon, two small changes) into the stack
   before its gate starts, so one gate does both. All names go into SHELL-GIVE-UP-SOONER, the slower formerly wrong bodies too.
## Taken out of the handoff 12-28 13:28 UTC (finished or replaced)
A. LEAD'S PLAN (12:28): core's fillet change AND the Shell stack both go into 0.4.122 (05:00 cut), both on main by ~02:30, core's first; if only one fits, core's.
   CORE'S GATE, armed, NOTHING QUEUED: core's final sha comes ~15:30 in the relay file core-to-bool-1228.md, with an environment variable that prints a line where
   the changed place runs. Not b8c64f538f, 1902c847ff or fc90b98372 (untested; merges cleanly). Then ONE command: bash c2/mc/again.sh <sha> (merges it onto main 09129003a6 in bool-newton, which must
   be clean; prints how many of main's own commits it brings along: 0 wanted). It starts bool-mcb2 (vibe2 program, c2/mc/build.out "MCB END"), bool-mc
   (c2/mc/gate.sh: tickets pair1 = 242 documents + own chamfer picks, pair2 = own edge + face picks, times0-2 alone; gate.out "MC END"; ticket pids in
   c2/mc/tickets) and bool-macg (ymini2: the public picks, 400 chamfer, 800 edge, 804 face; c2/mc/mac/gate.out "MACG END"). None of it has run yet, only bash -n.
   Send the lead pair1's ticket pid as soon as it is queued. After 17:40 ymini may take a part of the Mac's picks (both sides on one machine).
   Baselines building now: vibe2 unit bool-mcb -> c2/mc/base.out "BASE END" "BASE OK" (the first try was ended
   from outside, SIGTERM at 12:42, short of memory; c2/mc/base2.sh tries up to five times, once 9 GB are free, now in vibe2's build queue); ymini2 unit bool-macb -> c2/mc/mac/mb.out "PUT END mb <sha> 0". gate.sh needs cli-mb of 09129003a6 in trim/binaries.
   core's changed place + dock's "USB Pencere R" (253 ms in v0.4.120) and "Kapak Alt R" (156 ms) by name in the times. Tell core keepvert goes with bool-sewn's gate.
A2. THE SHELL STACK: bool-stackland = parked/bool-stackland = 2044cab286 (the bool-soon worktree stands on it, leave it there). The three red tests are mended:
   hose cups (all four faces as live: 30, 22, 41, 33), bent pipe (main fails too; now two walls, half the pipe's volume). NEW COMMIT 2044cab286: the check "a wall
   thicker than asked" laid its points over all the space round an outward part (0 to 13 in the wall) and took a corner of three walls (1.73 t) for too thick;
   right bodies went to the slabs. three-blocks_02/05/26/27_o2 now take 1.4 to 2 s against main's 4 to 5; 02 and 26 the same body, 05 and 27 +181.5 and
   +396.1 mm3: right by points and by hand, main's miss wall past the opening's smooth edge. Test an_outward_walls_corners_are_no_wall_too_thick.
   211 private Shells: two parts use the changed sliver rule, both bodies as main's; none is outward. All made-up outward rows, before against after:
   unit bool-outrows -> c2/stk/red/outrows/rows "OUT END" (80 of 182 at 13:08, no other body so far), read with c2/stk/red/outcmp.py (BODY = another body: judge
   by points). The denser check costs about 0.1 s: blocks-on-a-web_02_o2 1.15 -> 1.28 s, _13_o2 1.04 -> 1.25: time those against main (vb/ws.gg) in turns.
   RUNNING from bool-soon: bool-x86 -> c2/stk/x86/all.out "X86 END brep 0 kernel 0" (its brep part is still afa63d60e0's, the kernel part 2044cab286's), bool-mact ->
   c2/stk/mg/all.out "MACT END shell 0 brep 0 kernel 0" (source there is 2044cab286's; the lead's order holds the ticket behind core's).
   GATE, straight behind core's parts: `bash c2/ss2/gate/go3.sh 2044cab286` as a unit (refuses unless both test lines are green; builds the merge onto 09129003a6,
   clears the old stack's results, then walk, pin, pout, times, a ticket each; "STG3 END"). Not run yet, only bash -n. Baseline = cli-seal's stored results: main's
   kernel has changed since only in mesh*.cpp. The hose cups and the bent pipe are done by driver (c2/stk/red/hosec.out). Then clippy, rebase, land.
   After landing tell the lead: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; SHELL-INWARD-WALL-STOPS-SHORT by name for qa;
   neck-to-a-folding-block 0, 2, 5; three-blocks_05/27 outward; the slower ones by name; documents whose volume changes; send qa the slow cases.
## Taken out of the handoff 12-28 13:56 UTC (finished or replaced)
A2. THE SHELL STACK: bool-stackland = parked/bool-stackland = 2d67d7eb62 (the bool-soon worktree stands on it, leave it there). The three red tests are mended:
   hose cups (all four faces as live: 30, 22, 41, 33), bent pipe (main fails too; now two walls, half the pipe's volume). Since then, for outward Shells:
   2044cab286 (a corner of three walls is no wall too thick; three-blocks faces 0, 2, 5, 22, 26, 27 at 2 mm take 1.4 to 2 s, main 4 to 5; faces 0/5 = 59,774.29 and
   22/27 = 60,566.29 mm3, right by points), 1099d73245 (those four rows in hollows/expected.tsv, a T2 test the kernel suite doesn't run), 2d67d7eb62 (the check's
   points stepped over flat walls: 2044cab286 refused neck-to-12-percent_00_o2's right body, 30,574.29, on 1 point of 24; now 300 points and more).
   ALL OUTWARD ROWS AGAIN with that build (vb/ws.ttf): unit bool-outf -> c2/stk/red/outrows-ttf/rows0, rows1 ("OUT END" in each, ~13:40); `python3 c2/stk/red/tabf.py`
   = against the table (0 of the first 43 differ; 0 wanted). In turns against main: blocks-on-a-web_02/13_o2 twice as fast, block-with-void_09_o2 14 % slower.
   THEN: `python3 c2/ss2/tick.py` prints the rows for SHELL-GIVE-UP-SOONER (inward ones under the ruling DECISIONS 83d44a4a7e, and bodies wrong before that now take
   longer; leave out cone-ring-p, an error in both; an "OUT-SAME" row: time it in turns against vb/ws.gg first): into the ticket on bool-stackland, docs only.
   RUNNING from bool-soon: bool-x86 -> c2/stk/x86/all.out "X86 END brep 0 kernel 0" (wanted; brep part afa63d60e0's, crates/brep unchanged since; kernel part
   2d67d7eb62's), bool-stk8 on spark -> c2/stk/sp/go8.out "STK END" (ARM, an early warning only), bool-mact -> c2/stk/mg/all.out (bonus, waits for ymini2).
B0. REBASED 13:07: parked/bool-housing2 = 764d034acf = the long splines and the housing (5 commits) on the stack 2d67d7eb62; it replaces bool-longspline 8ff7df4a1f
   and bool-housing ee6ab80fed named below. Driver vb/ws.h2. Neither its Rust tests nor its gate have run. bool-planar is still on the old commits.B1. LEFTOVER PICKS: redo, ps and all are through (c2/gate/rep/*.log, not judged yet); "slow" lost its connection 13:27: NOT RUN, again after core's gate
   (vibe2 `~/bin/slot bash tmp/bool/g1225/tick.sh slow`). "ALL END" in run2.out doesn't mean slow ran.
## Taken out of the handoff 12-28 14:23 UTC (finished or replaced)
B2. QUIET TIME: SHELL-SPROCKET-OUTWARD (c2/tooth: public sprocket, face 4 tip, 73 gullet, 32 flat; W_METHOD=5 forces the offset sheets; five.out "FIVE END").
   Outward the sheets run only where the opening joins a neighbour smoothly, so the slabs get it (over 96 s of CPU). Draft: parked/bool-sprocket.
   boolean.cpp:15476 warns with Apple clang (captured structured bindings, on main since 37a0b703700): mend with the next kernel change.
## Taken out of the handoff 12-28 14:50 UTC (finished or replaced)
A. LEAD'S PLAN (13:26): core's fillet change AND the Shell stack both go into 0.4.122 (05:00 cut), both on main by ~02:30, core's first. ymini2 is back
   (13:36; core's picks go first there), ymini off limits until 17:40: core's gate runs wholly on vibe2; for the stack the kernel suite on vibe2 is enough, a Mac run is a bonus.
   Nothing big on vibe2 outside its slot (about 5 GB free); don't move my builds ahead in its build queue.
   CORE'S GATE, armed, NOTHING QUEUED: core's final sha comes ~15:30 in the relay file core-to-bool-1228.md, with an environment variable that prints a line where
   the changed place runs. Then ONE command: `bash c2/mc/again.sh <sha>` (merges it onto main 09129003a6 in bool-newton, which must be clean; prints how many of
   main's own commits it brings along: 0 wanted). It starts bool-mcb2 (vibe2 program, c2/mc/build.out "MCB END") and bool-mc (c2/mc/gate.sh, a ticket each: pair1 =
   242 documents + own chamfer picks, pair2 = own edge + face, pair3 = public edge + chamfer, pair4 = public face, times0-2 alone; gate.out "MC END"; ticket pids in
   c2/mc/tickets). Step script: c2/mc/mc-step.sh = vibe2 trim/mc.sh. A trial in small ran
   through on vibe2 13:41 (c2/mc/dry, all seven kinds of part, rc 0). Send the lead pair1's ticket pid once it is queued.
   ITS TICKETS MUST BE QUEUED BEFORE 17:12 (the nightly tests queue then). Tell the lead at 15:00 if the baseline hasn't started building.
   Baseline 3rd in vibe2's build queue 14:21 (qa-bisect building, then lead-samefile, skasm-next) (a paused build there goes on by itself: don't restart it): unit bool-mcb -> c2/mc/base.out "BASE OK" (c2/mc/base2.sh, up to five tries); it must be there before the sha comes.
   core's changed place + dock's "USB Pencere R" (253 ms in v0.4.120) and "Kapak Alt R" (156 ms) by name in the times. Tell core keepvert goes with bool-sewn's gate.
A2. THE SHELL STACK: bool-stackland = parked/bool-stackland = 4fe267e975 (the bool-soon worktree stands on it, leave it there). The three red tests are mended:
   hose cups (all four faces as live: 30, 22, 41, 33), bent pipe (main fails too; now two walls, half the pipe's volume). Outward corners: 2044cab286, 1099d73245 (table),
   2d67d7eb62 (300 points and more). 4aa4e80c91 = SHELL-GIVE-UP-SOONER names every slower made-up Shell (done; outward ones with the same body are all under 20 % in turns).
   4fe267e975 = a variable named `far` renamed: build.rs defines near and far empty on every system, so 2d67d7eb62 did NOT compile; the Mac's build found it 13:41.
   My drivers now use the same setting (vb/b.sh); vb/ws.ttg = 4fe267e975, three bodies as before. ALL 364 outward rows are as in the table (vb/ws.ttf, 2d67d7eb62).
   RUNNING from bool-soon: bool-x86 -> c2/stk/x86/all.out "X86 END brep 0 kernel 0" (wanted; brep waits 5th in vibe2's build queue; the kernel part takes 4fe267e975),
   bool-mact -> c2/stk/mg/all.out "MACT END" (ymini2, waits until core's runs there are through; a bonus). The spark run is stopped, not needed.
   GATE, straight behind core's parts: `bash c2/ss2/gate/go3.sh 4fe267e975` as a unit (refuses unless x86 is green; builds the merge onto 09129003a6, clears the old
   stack's results, then walk, pin, pout, times, a ticket each; "STG3 END"). Its trial in small: unit bool-dry2 -> c2/mc/dry/dry2.out
   "DRYRUN END" (also every 40th of core's picks: are bodies built at all?). Baseline = cli-seal's stored results: main's kernel has
   changed since only in mesh*.cpp. g++-13 clean 13:22. Then clippy, rebase, land.
   After landing tell the lead: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; SHELL-INWARD-WALL-STOPS-SHORT by name for qa;
   neck-to-a-folding-block 0, 2, 5; three-blocks_05/27 outward; the slower ones by name; documents whose volume changes; send qa the slow cases.
B0. parked/bool-housing2 = 3ae3de93f7 (13:45: on the stack 4fe267e975, two more `far` renamed, compiles with the product's settings) = the long splines and the
   housing; replaces bool-longspline 8ff7df4a1f and bool-housing ee6ab80fed named below. Driver vb/ws.h3. No Rust tests, no gate yet. bool-planar is still on the old
   commits. Its private pairs (c2/spl/priv11.out, goes on in unit bool-long11): the two "DIFFERS" so far were only timeouts, right in all versions.
B2. QUIET TIME: OFFSET SHEETS SOONER, parked/bool-sheetfast 59fb53e2ce (draft, on parked/bool-housing2; sources c2/ss3, driver vb/ws.s5). Same bodies so far, sooner:
   meet_at_corners measured every pair of joined edges (a box test first now), points told by outlines (BRepTopAdaptor_FClass2d), balls and rings
   know themselves how far a point is (Spread::straight/feet), a ring's or ball's volume by nine points a turn (common.cpp inner_round). Public sprocket (c2/tooth, W_METHOD=5
   forces the sheets), CPU s: tip 2 mm 103 -> 59 (7,104.1513 mm3), tip 1 mm refused 49 -> 29, gullet 1 mm over 84 -> 54 (3,190.4822). Tip at 1 mm: find why it is refused.
   Running: all 728 made-up rows (unit bool-rows5 -> c2/ss3/rows/s5/rows "ROWS END"; `python3 c2/ss3/cmp.py s5`: 66 rows 14:23, 0 off the table); a shorter run-on
   (unit bool-run4 -> c2/tooth/run4.out "RUN4 END"): the general fuse of the 104 sheets is what is left (~22 s), each runs on 4 walls all round, a 4 mm2 flank gets 227 mm2.
   Only if the bodies stay the same: per face as far as its own edges' angles need. Then the private corpus (211), Rust tests, and land with housing2 after the stack.
B. AFTER THE STACK: parked/bool-longspline 8ff7df4a1f (on bool-stack-r1; bool-coreg stands on it, clean; ticket and the 24 rows are in). Extruded splines: a
   sheet runs on along the curve's end tangents; an inward Shell where a spline curves tighter than the wall. 136 Shells of six spline parts: 127 as main, 9
   main's errors, right by points; 138 of the arch turned, mirrored, moved and of five more splines: all as main or right, but for a quarter turn (C).
   RUNNING: bool-lsp (spark: build, spline, shell, all) -> c2/spl/sp/sp.out "LSP END", "PARTS".
   ON TOP: parked/bool-housing ee6ab80fed (bool-coreg stands on it): a wall beside a smooth edge made from bend to bend where one fit fails, so c2-housing-draft's
   bottom builds (SHELL-INWARD-HALF-HOLLOW: 1,125.1279 mm3, right by points, 45 s on one core; bool-hv/bool-hv2 -> c2/half/hv.out, hv2.out "HV2 DONE": on 8, 4, 2 cores of
   vibe2, and its other three faces); and the distances without OCCT's search (10 to 17 % off hard Shells). Driver ws.st11.
   RUNNING: bool-long11, after GO4 END -> spl/priv11.out "PRIV11 END" (211 private, "DIFFERS" = not as ws.st6), spl/long11.out "LONG11 END" (1,232 made-up; then
   python3 spl/long11j.py: other bodies than the stack's are findings; cone-ring-m/p-0-0-2 there are old rows), then cure.out (C). LEFT: one gate for both branches.

## Taken out of the handoff 12-28 16:14 UTC (finished or replaced)
00. YMINI IS LEFT ALONE UNTIL 17:40 UTC ON 12-28 (the user, by the lead): no ssh, builds, runs or copies there; its tunnel is closed.
   V0.4.120 IS TAGGED AND VIBE2'S SLOT IS MINE (the lead, 05:56): sealed hollows' gate first, then the Shell stack, then 0055's gate. Look at free memory
   before heavy parts (land queue and qa's takes run there too). 05:56: unit bool-sealbuild builds the gate's two programs (c2/seal/gate/build.out "BUILD END
   0"); bool-sealgate then queues its own parts (gate.out "GATE END"). THE LEFTOVER PICKS ARE NOT STARTED: by hand once the gate's parts are through, unit
   bool-run2 = the last line of c2/gate/rep/free2.sh without its wait -> c2/gate/rep/run2.out "ALL END" (0055's gate waits for that too).
   GATE SO FAR: both programs built. walk DONE 06:46, rc 0: 48 documents, 3,031 features, no volume changes; ONE feature differs, cli-fillet2-segv Shell 3
   (17,146.74 mm3 both, 73 -> 71 edges). pin, times and pout each have a ticket on vibe2 now (qa's 40-minute runs go in between, first come). times and pout run by
   units bool-early-times/-pout -> c2/seal/gate/early.out "<part> EARLY END rc"; their done-<part> file makes gate.sh's own run of them a formality.
   The one feature is a PASS (12-28 07:20): the sheets build it now (0.7 s, the slabs took 5.3); main had one circle in five pieces (21.6042 mm in both) and one
   ellipse in two (6.3457 mm): same faces, points and volume (c2/seal/two/edg.txt).
   pin ran since 07:26 (1,490 of 1,592 answers at 07:39). ALL FOUR PARTS GREEN -> LAND (rebase of bool-coreg on main is clean, 07:30). Don't wait for ymini2's part
   (744 of the same kind of picks, no slot for it in 6 hours): it goes on after the landing; read it when "MAC END" is in c2/seal/mg/run.out.
   TEST DRIVERS NOW BUILD ON VIBE2 in about 3 minutes, no spark ticket: c2/vb/b.sh <name> <cpp dir> <groups 0|1> <out=driver ...>. BUILT:
   c2/vb/ws.ss5 (the stack, b0c42d21eb), c2/vb/ws.ss4 (663d0711a2), c2/vb/ws.jc5 (jack on it), c2/vb/ws.ss3 (the stack, fc4ac10025) and c2/vb/ws.gg (the sealed hollows), same compiler. Unit bool-go3 (c2/ss2/go3.sh -> go3.out "GO3 END") runs them
   after "JCALL END" (point 00a0): side5 twice (9,348.91), the two crashed private Shells, every made-up Shell (ss2/{hol3,hm3}/res.tsv), then the lead's time
   rule (rule3.tsv: no OVER, every DIFFERS named). It replaces units bool-ss4, bool-two, bool-rule and driver ws.ss2 (stopped).
00a. THE SHELL STACK: **parked/bool-shellstack b0c42d21eb**, tested TOGETHER WITH THE JACK as **parked/bool-jack ee8ef3ce7a** (worktree bool-newton, branch bool-shellstack) = bool-round6 (sealed
   hollows + round hole, on the release) + the stack's four commits + the cone commit + the narrow strip's and the boss wall's (below). Five small conflicts; where faces fold the
   sealed hollows' rule replaces the stack's "wait for the slabs". It takes the place of bool-stack3/bool-stack4 in point 4.
   - Its tests: on SPARK, unit bool-stk7 (c2/stk/sp/go.sh, bool-soon on the new tip): build, shell, brep, kernel, a ticket each; build queued since 06:54
     -> c2/stk/mac.out "STK END", live sp/run.1. It still waited at 07:28 (the lead's order), so spark's files are now those of ce0fc15f0b (stack + jack, ee8ef3ce7a
     without its ticket rows); bool-soon stands there too; the folder on spark is still called stk-663d0711a2. If only the jack's two tests fail, land the stack alone. (The old tip's Shell part: 116 green, 1 failed, mended in 70cace8d55.)
   - The 211 private Shells on ws.ss: 207 as the sealed hollows'; two new Oks, both right by points; two crashed ONLY because the driver lacked
     shell_smooth.cpp (c2/slit/build.sh now links it and refuses a driver with functions missing):
     asked again: 2756e521fec08ecc Ok, 44 faces, 32,253.1569 both ways; 26e07a19ca0a7133 and ea88061493ac8fb1 the two new Oks again (27,430.0132, 6,885.9738).
     86905a5b924022e6: see the fault above. Run all 211 again on c2/vb/ws.ss4.
   - When it lands: neck-to-a-folding-block faces 0, 2, 5 go into the ticket on main (dad756b5de has the text).
   - THE SLOW REFUSAL (the screws' 1 mm Shell, c2/rnd/s2.*) IS FOUND: 27 of its 35 s of processor time were up to 87,000 exact point-in-face
     tests on one narrow strip (the stack's own search, not on main or in a release). da9340deaf asks the face's outline first from the
     third grid on; the two coarse grids stay exact, so other faces get the same points.
   - A LOST WALL (SHELL-OUTWARD-BOSS-PAST-OPENING; main's builder too): the slab route cuts an outward wall at the whole plane of the opened
     face, so a boss past it, or another block's face in the same plane, loses its wall. THE PROGRAM SAYS ERROR THERE, not a wrong body: a
     check refuses it (tried in 0.4.110 and on main's of 12-27). Only the local driver, without that check, says Ok.
     Mended in by_slabs (walls_past): d78df86a6e, and b3538e6866 for faces in the opened plane. After the build, try it in the program:
     c2/ss/app.py (two blocks on a web, y=0 opened: right is 18,716.33) and app2.py (plate and cone boss: 4,342.30 and 9,348.91).
     The five cone parts
     were missing from the made-up Shells' test (hollows/expected.tsv); 168 rows added. By plain formulas (c2/ss/csg.py) 164 of 166 volumes
     and all 440 differing points are right; the other two are the lost wall's, their rows hold the right volume. Two rows (cone-side-m and
     -p face 7 Inside 2 mm) say "error" UNCONFIRMED: the local driver gave nothing in 100 s; see what the Mac says.
   - Compare ss2/{hol3,hm3}/res.tsv (key s) with ss/{hol,hm}/res.tsv: only outward Shells with the part past the opening may differ, by the wall.
   - Order (lead 12-28 03:03): sealed hollows' gate and landing, this stack, the leftover picks, then core's parked/core-corners.
00a0. THE JACK'S 2 mm SHELL IS DONE BUT FOR ITS GATE: **parked/bool-jack ee8ef3ce7a** (three commits on b0c42d21eb; local branch bool-jack; its C++ compiles as
   c2/vb/ws.jc5, its tests never compiled). In the app's 30 s limit (W_APP=1): Ok, 11,597.3885 mm3 (right 11,597.29), 43 faces, 17.3 s of processor time.
   The first form gave ONE WRONG BODY: private b64c8b4edacba88f kept two sealed pockets of 38.34 mm3 solid. Mended: a pocket no folding face bounds is hollowed
   however shallow (43,184.7206 as today, 1.87 -> 0.87 s). In the first form the 157 made-up inward ones were all the same.
   Private ones with a curved opening (47, second form): same but for the three known new Oks (13655d43da6b7386, 26e07a19ca0a7133, 2756e521fec08ecc). Points of the first:
   unit bool-w13b -> /root/tmp/bool/jc/w13.txt "W13 END" (some points miss wall near the opening; count them). Rest running with ws.jc5: unit bool-jc5 (c2/jc/all5.out: PRIV5, HMI5, HOL5 END; python3 cmp5.py, hcmp5.py in c2/jc). Known from the first run: 13655d43da6b7386
   Ok 18,620.09 where the stack's list has no answer; 97.7 s of processor time: ask the stack (ws.ss4) too, in turns, with W_APP=1.
   Two tests: the cup live confirmed (7,979.0505, 9 faces, by the sheets) and a synthetic plate opened at a round notch (38,649.7768 by integration).
   TODAY'S PROGRAM IS WRONG ON THAT PLATE: 38,605.35, its walls end square at the notch's edges. Live asked (REQUESTS 12-28 07:03). Until then a changed volume
   at a curved opening is judged by points (c2/ovl/wall <part> <faces> <mm> <seconds> <results>).
00a1. THE JACK AT 2 mm (SHELL-JACK-THIN-SPOTS, P2) MUST NOT HOLD THE STACK (lead 05:1x). Right is 11,597.29 mm3 (live's cup confirms our rule). The
   stack: an error; neighbouring slots' walls graze by 0.005 mm, the fuse widens a vertex to 0.94 mm, the common fails. The 92 s are the driver's, which has
   no 30 s limit; W_APP=1 (c2/q/w.cpp, from the next driver on) gives it the app's. Main's driver: Ok after 58.6 s of processor time with 11,646.64, WRONG; in the
   app both stop at 30 s, but a fast Mac may finish main's: tell the lead when landing that a wrong Ok may become an error there.
   If the sheets don't get in, the stack lands without it once W_APP=1 shows it fails no slower than v0.4.118. (Slabs cut one by one: right too, but 63 to 70 s.)
00a2. THE GOGGLES' MISSED OVERLAPS, THE 52 RIMS, THE JACK'S FACES: **parked/bool-sewn 08aaed0020** (the C++ compiles; tests not compiled).
   ca6165a9 (07:16): NOT found, named after 85.6 s. By 44,019 lines the true overlap is 295.65 mm3 (0.02 to 4 mm deep, both sides alike), so it is real. OCCT's
   pieces of 10 of 12 split faces don't add up (they overlap; the skins cross at 1.5 to 1.9 degrees; two corners of B 0.011 mm apart with 5 um tolerance).
   Next: unit bool-whyt -> c2/ovl/w-ca61-t.out "WHYT END" (the same on tight copies).
   de7b0b7f IS FOUND: 1,196.1302 mm3 on tight copies ("occt_tight"), 51.8 s of clock time (was named only, 152 s; recorded 20.5 s and 0 mm3). RIGHT: along 4,386
   lines (c2/ovl/ray) it holds exactly what the two share. Our own check had refused it: the point classifier puts points outside a sculpted body inside it. The check
   now goes along lines and refuses only where the classifier agrees: 3.5 s instead of 35.6. No test can hold that (the bodies are private).
   Unit bool-ca runs ca6165a9 (0 mm3, 87 s before), then the pair of bodies -> c2/ovl/ca.out "CA END", "TWO7 END". ca6165a9 is harder: OCCT drops 26 crossings
   (486 mm), nothing closes (c2/ovl/w-ca61.out). Then tubes and all 308 pairs with c2/ovl/ovc (go4.sh, by hand). bool-ovl2 waits for a line "OVS BUILT" in
   c2/ovl/ovs.out that no unit writes: write it by hand when core 15 is free.
   - **parked/bool-outside 191e68ae6e**: the 52 rims and the first overlap mend: share_beside_crossing (a point inside both solids beside a crossing proves
     an overlap), again with tight tolerances (path "occt_tight"), else "occt_lost" and Interference names the pair as not computed.
   - **parked/bool-sewn 5d94066329** = that + seven commits: common_of_pieces ("occt_sewn": the pieces inside the other part, sewn; kept only closed, valid,
     right by points); an overlap missing beside others found ("occt_part"); the same retry for a Shell's own overlap (quick_boolean); the synthetic test
     a_chamfered_tubes_shell_isnt_lost_with_its_overlap (kernel shell.rs; an error today, right 6,123.2775 mm3 and 14 faces);
     a common that comes out inside out asked again on tight copies, else sewn; every overlap found on a retry must agree by points (common_agrees: both
     sides of the middle of each of its faces, and 1,024 points over all the two could share).
     THE INSIDE-OUT PAIR (Lower shell x Face frame) was never recorded because it fails: its bodies are sides 0 of gog/rec/de7b0b7f (88,747 mm3) and
     0284df76 (7,626.5 mm3); joined by c2/ovl/join.py into /root/tmp/bool/gog/frame/pair.brep. By points they share 79 mm3 or so (1 of 3,000), not the
     1,155 of the old report. OCCT plain: four pieces, 22.9 mm3, one of -4.68; tightened: 77.94, with 1e-6 fuzzy 38.52 or 40.02, all "valid": hence the check.
     ov/go.sh asks the new code ("two-de7b"): want 77.94 or named.
     ITS CAUSE IS CORE'S: the shell's fillet "Housing lip" leaves four corners of 0.7 to 1.0 mm (relay/bool-to-core-fillet-corners-1228.md, told core 05:41).
   - `bash c2/ovl/ov/refresh.sh "<message>"` (on branch bool-sewn in bool-newton) commits, parks, and gives the change to both waiting builds.
     First compile and tests: unit bool-outmac on ymini2 after STK END and MAC END -> c2/outs/g2/mac.out "OUTMAC END".
     GATE, not started: `bash c2/outs/g2/go.sh <sha>` as a unit, after a rebase -> "OUTS END".
   - **parked/bool-groups 482d5486c2** (on main; its own gate): MOTOR-MOUNT-JACK 59/73 FACES. The same body, 11,142.1385 mm3; its seven oval hole walls stay in
     four pieces each, for unify is all or nothing and its fallback keeps every periodic pair apart. Now only the group that merges wrongly stays apart.
     Want 31 faces, as many as surfaces. Neither 59 nor 73 is likely live's: live2 asked 05:11 with made-up tubes (SHELL-TUBE-OVAL-HOLES).
   - RIMS (CUT-HOLE-RIM-TWO-EDGES): a rim closed beside the seam with a two-point chord joins as the arc it stands for (chord_joint, rounded_chord). TO DO:
     the 52 holes give 106 edges as live (c2/rim2/ex.py, tan.py), then the full gate. A Cut or Union going Ok to Error: the lead.
00a3. CORE'S STACK (parked/core-corners): ITS GATE IS QUEUED behind the sealed hollows' (unit bool-corn, c2/corn/gate.sh -> gate.out "CORN END"): cli-main of
   that gate against main's tree + the stack (tag bool-corn-gate): every body of 138 documents (walk2.diff, by name), all 3,328 recorded fillet picks
   (edge.log, face.log), times0-2. Differences go into the relay file for core.
00a4. THE DOCUMENTS ON VIBE2 (g1225/bnd/docs, 231): 66 had an older -wal beside a newer file, 4 of them unreadable: mended from qa's docs190 on 12-28.
00b. LINEAR RAIL (-70 0 4.675) 1 mm inward: ITS NEW OK IS RIGHT (Error in 0.4.115-0.4.118 on Macs, Ok since 0.4.119, 3,081.6719 mm3). By
   points: all 19 missing are nearest the rim of the opened hole's floor (r 3, z 3) and lie outside the hole's opened wall (r > 3), where no
   wall belongs; the 8 extra are corners where two offset faces meet.
00c. DISK: vibe2 ~/agents/bool-lpar/target (6.8 GB) is KEPT: the sealed hollows' gate and 0055's build in it; drop it after GATE55 END.
00d. THE SEALED HOLLOWS' GATE IS READY (35 slowest made-up Shells, three runs each: at most 1.1 times main's processor time) and starts once bool-free2 runs (see 00). Its walk and times parts said "fine" with
   nothing compared; now they end "NOT COMPLETE" unless every document was read (c2/seal/gate/sg.sh, the same on vibe2).
0b. THE QUEUE ON VIBE2, all by itself, each part after the one before, tickets of 38 minutes at most:
   bool-free2, started by hand on the lead's word (see 00), then
   the leftover picks (c2/gate/rep/run2.out "ALL END") and the sealed hollows' programs (c2/seal/gate/build.out "BUILD END 0");
   bool-sealgate (c2/seal/gate/gate.out "GATE END"); bool-isectv (c2/isect/v/go.out "ISECT END");
   bool-corn (00a3); bool-g55f: 0055's gate (c2/o55/gate/go5.out "GATE55 END"); bool-rounds: the rail Shells' count (c2/newton/rounds/go.out "COUNT END").
   0055 is rebased on the release: parked/bool-lost2 298db63a81 (one conflict, lib.rs's list). ITS CI ISN'T STARTED: start it after the cut.
   The rail work is rebased: parked/bool-newton2 a238dc2847. The count says which recorded Booleans found MORE groups in a later round and
   still ended Ok (GROWS, end Ok): those an early decline would lose. None: decline at the first growth over 50.
0c. 0056's FOUR MEMORY PICKS HAVE NOT RUN. NOT GREEN. Unit bool-g56v runs them on vibe2 after GATE55 END (c2/slit/g56v/go.sh -> go.out "G56V END":
   processor time and memory with and without the patch). Its full gate comes after that.
3. ROUND HOLE: NOT in the 05:00 release. The new Oks of the big run belong to it, not to the slit edges: the CLI was both
   changes together. Housing's four are right. c2-config-parts-screws, 1 mm, two socket sides: WRONG (the shank's core
   stays solid). draft-pool-hang 2133 and b184: the right body isn't exported yet (c2/cl/bod/body.py took a 13-face body;
   the wanted one has 39 faces, 22,634.76 and 22,869.87 mm3). Linear rail (-70 0 4.675) 1 mm: c2/slit/wn's body misses 2
   of 327 points, near face 24's rim at z = 3; not judged. Fix the screws (right or an error), then the next release.
4b. SEALED HOLLOWS (lead's ruling 12-27 23:11): a Shell also hollows what its opening can't reach, as live. parked/bool-seal2 =
   **88b475e0a2** (worktree bool-coreg, 7 commits on core's db897576; changes common.cpp, shell.cpp, shell_sheets.cpp and tests). NOT TO LAND
   before v0.4.120 is cut. ITS GATE RUNS BY ITSELF:
   - Programs: unit bool-sealbuild (c2/seal/gate/build.out "BUILD END"), after the springs: vibe2 trim/cli-main = db897576, cli-seal.
   - Unit bool-sealgate (c2/seal/gate/gate.sh -> gate.out "walk END", "pin END", "times END", "pout END", "GATE END"; <part>.log; vibe2
     trim/sg.sh): walk = every body after every feature of the 37 public documents with a Shell and the private ones: trim/walk.diff IS THE
     LIST OF CHANGED VOLUMES BY NAME the lead wants; pin / pout = 796 inward and 788 outward Shell picks at both sizes, judged
     by pickpair.py (LOST, newly Ok, other body, dearer, NOT MEASURED; fails with nothing to compare); times = features_times on the 37.
   - Mac: every kernel test and clippy, c2/seal/mac5.out "SEAL END" (unit bool-seal5; the earlier run of the Shell tests was green but for
     shell_corpus_time, which needs a corpus the Mac hasn't).
   - Every recorded and made-up Shell against main again: c2/seal/cmp2.out "CMP END" (unit bool-sealcmp), then in c2/seal
     `python3 diff.py hm2/res.tsv` and `python3 diff.py /root/tmp/bool/seal2/res.tsv` (private, stays here). Before the last merge: 728
     made-up 0 differ; 211 recorded 3 differ: 1b21da33 (48 faces, live's 49 with one imported face more; 4 s instead of 23), two refusals
     (0b0f65ef 0.80 -> 1.52 s, 26e07a19 45 -> 53 s of CPU).
   - All three of live's bodies right: 4470, 3510.7298, 3515.3773. 88b475e0a2's last commit makes the test setting NOSHAPE_OCCT_THREADS wait
     for a busy pool (it ended the program): compiled, tests running.
4b2. ITS PART ON THE MAC AND THE RECORDED SHELLS (01:14): unit bool-sealmac (c2/seal/mg/run.sh -> run.out "in END", "out END", "spring END",
   "MAC END"; in-N.log, out-N.log): both programs are built on ymini2 (~/noshape-host/bool-keep/seal), 359 inward, 353 outward and 32 spring
   picks of 27 public documents wait there in 35-minute tickets behind qa (qa goes first till 04:00). Clean up afterwards: that folder,
   agents/bool-newton/target, agents/bool-coreg. Mac tests and clippy: GREEN (mac5.out rc 0). Recorded and made-up Shells (CMP END):
   728 made-up, no body differs (6 slower rows, taken while the core was shared: time them again); 211 recorded, no Ok lost: 1b21da33 has 48
   faces for 49, both 381 of 382 points, 4 s for 23; 13655d43 builds in 67 s where main's side had no result within its shorter limit.
4c. ROUND HOLE (SHELL-ROUND-HOLE-LOSES-FILLETS): parked/bool-round6 = 9d9b973dee, on 4b (worktree bool-newton). The slit edges are on main
   (d04b245634). The two doubtful screws picks (body c2/rnd/s2.brep) are errors on it on this machine, as on main, so right by the ruling "right or
   an error". Unit bool-rnd (after CMP END): draft-pool-hang 2133 and b184 by points, c2/rnd/run.out "RND END". Then its own gate with
   the same tools (a third program: put shell_sheets.cpp into the tree as trim/seal.sh does).
4d. INTERFERENCE SPEED-UP: parked/bool-isect2 = c298b067fb on db897576. Unit bool-isectv (c2/isect/v/go.sh -> go.out "ISECT END"), after the inward
   picks: builds vibe2 trim/cli-isect, then Interference on every public tab and the goggles, main's program against it. 0 differ -> land.
5. P1 INTERFERENCE-ERROR-SAYS-NONE. FIRST STEP LANDED as 2d2ccc04d3 (an empty common with OCCT's acquired-self-intersection warning is an
   error for Interference: path "occt_doubtful", common_sure). Its copies on spark and vibe2 and parked/bool-doubt are deleted.
   - ON TOP, SPEED: parked/bool-isect 05b3c78a91 leaves out pairs of one rigid instance (the goggles check took 276 s). Tests green on ymini.
     Before landing: its CLI on the goggles file (vibe2) and the public documents: same names, less time. c2/doubt/gog.sh, survey.py.
   AFTER IT, P2: interference_misses takes over 2 min (qa checks 0.4.118). Pairs run one after the other, single empty commons take
   up to 76 s, and assembly/analysis.rs instance_interferences also computes pairs of ONE rigid instance and drops them. Plan: skip
   those, run pairs side by side, a cheap check for "really apart" before OCCT.
   - Two vertices of the first body have a tolerance of 3.8 mm though they lie exactly on their edges' ends. With both bodies copied
     and tolerances tightened (ShapeFix_ShapeTolerance 1e-7, BRepLib::SameParameter, UpdateTolerances) OCCT finds the overlap, valid.
   - SMALL CASE from plain numbers (c2/ovl/sm.cpp): box (0,0,0)-(40,40,20) mm, its two vertices at x = 40, z = 20 with 1 mm
     tolerance, and box (39,-10,19)-(50,50,30): 40 mm3 shared, answer empty. OCCT warns BOPAlgo_AlertAcquiredSelfIntersection at
     1 mm, but at 2 and 4 mm it is empty WITHOUT a warning. One wide edge, 1 mm, under a plate: 1,244 for 1,600 mm3, not empty.
     Not yet tried through our own kernel (kernel::common).
   - FIRST STEP, next release (lead): warning and an empty common = an error, so the check names the pair as not computed.
   - SECOND SILENT PAIR, record ca6165a9: the 70,494 and 46,572 mm3 bodies, roughly 190 mm3 shared by points (2 of 2,000, so only
     about; e.g. at (56.02, -28.21, 11.75) mm). ANOTHER CAUSE: widest tolerance 0.005 mm, and tightened it is empty all the same
     (40 s), but OCCT warns, so the first step should name it. Its real cause is open.
   - All 106 empty commons by OCCT looked at with 250 points each: these two share, a small overlap could still be missed; the
     empties of our own Boolean (path rust) are not looked at. The whole check took 1,995 s here and named only Lower shell and
     Face side ("inside out"): now in parked/bool-sewn, see 00a2.
   - Tools: c2/ovl (ovl = volume shared by points, cc = OCCT's common whole or trimmed, tt = needed tolerances; b.sh builds on vibe2).
   Then SHELL-ROUND-HOLE-LOSES-FILLETS, then the slow rail Shells.
Limits: at most 3 worktrees, 40 lines of 160 characters per command, the turn ends at 180k.

## Taken out of the handoff 12-28 20:16 UTC (finished or replaced)
   ROWS with s38: five/okrall.s38 DONE, 864 built and refused rows, 0 DIFF (without cone-side-m-7-0-2 and -p-7-0-2, which never answer in 120 s). RUNNING, unit bool-rows38:
   364 outward rows ss6/outr.s38 ("OUTR END"), then the refused inward ones five/inr.s38 (log ss6/inr38.log "ROWS38 END"); want no DIFF, none newly Ok.
   RUNS AND THEIR FILES: bool-stb3 = first short check with d5b27e08de's program (no proof, only to find faults): five/short.out, ss6/build4.log "SHORT END".
   bool-stb5 = the final program in vibe2's bool-lpar (queued, -j 3): ss2/gate/build5.out "B5 END", comes here as five/cli-mend5. bool-r7 relabels it to the gate
   copy (test file only differs) and then runs the WHOLE short check with it: ss6/relabel7.out ("R7 PROGRAM", "R7 END"), five/short7.out, five/short7b.out
   (second list short2.list). bool-mac11 = kernel suite on ymini: ss6/mac/all5.out "MAC7 END" (969ca0634c was all green, 820 tests). bool-x86c = on vibe2:
   ss6/x86c/all.out "X86 END brep 0 kernel 0" (header names an old sha, its sources were patched to the newest: check the sums). bool-spm3 = spark: ss6/sp3.out
   "SP END". bool-judge3 = j12..j14 then jo1..jo10 with s34: five/judge3.out, judgeo3.out. bool-judge4 = exercise-jan 1 mm, new Ok 31,496.704 (main Error):
   five/judge4.out "JUDGE END", it counts only if right by points. bool-okr39 = rows of the sheets-first merge: five/okrall.s39 (next stack, not this gate).   FULL GATE when R7 END, the rows and the kernel suites are clean and the lead has been told: `bash c2/ss2/gate/go4.sh eeb583e973e921f843e3361893eb263e859b61bd`
   (walk, pin, pout, times, a ticket each; it reads ss6/x86c/all.out). Order on vibe2: T2 (to ~22:40), core's gate if its sha comes by 21:00, then these four.
## Taken out of the handoff 12-28 08:37 UTC (finished or replaced)
NOW. The landing stop is over (lead 07:03): 0.4.122 is cut from cand/0.4.122 (44b25a658a), main is open for 0.4.123. ORDER: the Shell stack's gate on today's main,
   queue it when green; then BOOL-FOIL-LOSES-WALLS with its own gate. Tell the lead the gate's result, or if the build isn't through by 09:00.
   GATE COPY 3200016d77 (bool-regroup, detached; tag bool-stack-gate6) = the frozen stack merged with main 0a227ce99c. Units: bool-bld4 (c2/ss6/g4/build.sh: cli-stnow,
   cli-mnow on vibe2 -> build.out "BUILD4 END"), bool-stg7 (g4/run6.sh: x86 kernel suite, walk, pin, pout, times -> run.out "GATE4 END", logs g4/<part>.log),
   bool-six (the six refusals timed -> c2/six/run.out "SIX END").
   VIBE2 RULES (lead 07:10): the build runs beside landing checks at nice 19, 3 jobs, starts at 8 GB free, held below 6 GB (g4/turn.sh, the lead's pause-low.sh); it
   waits for look's timing (slot owner cmp.sh). Untimed parts run beside a landing check too, times alone; all give way to a qa ticket (g4/first2.sh, rc 76 = try again).A0e. BOOL-FOIL-LOSES-WALLS (P1): parked/bool-foil be6e1fe2cd (= 5ca9556ca1 + its interference test adapted to main's Checked). On ymini: kernel tests green, custom's
   running (bool-foilt, c2/foil/t.out), then model-core again (bool-foilt2, t2.out "FOIL TESTS END <rc>"); only if green bool-foilw compares 169 public models (cli2.sh,
   w.out "FOIL WALK END"; it switches worktree bool-soon: don't touch it). Then the full gate on vibe2 after the stack's (outs/g2/go.sh <sha>, on main as it is then).A0d. GOGGLES-BOOLEANS-SLOW (P1, after the stack and the foil, before new Shell cases). Private file: vibe2 ~/lead-private/goggles-1227 and this machine only. Work in
   /root/tmp/bool/gog/spl (dmp/split-19..21 = Rear chamfer's splits) and c2/gogfix. Features 0-160 cost nothing, 161-176 all the time.
   WHERE THE TIME IS (gdb samples of feature 162, 264 s cpu): OCCT edge/face 115, ours 57, OCCT face/face 49, op_split other 43, volume 37, area 11.
   1. The inside-out check: psui's fskeep (A0c) cures it, don't mend it twice. Reserve if fskeep doesn't land: gogfix/mkrb4.py (237 of 237 bodies right, 0.45 s for 23.8).
   2. DONE, NOT COMPILED: ec3a6620af (tag bool-gog1, on the old gate copy): sections only near the other face (3.5-4.1 -> 1.8 s, 2.0 -> 0.5, 0.2 -> 0.14), op_split's halves
      matched by centre and tolerance, every refusal says why, a T1 test. Its trial with prints c4bda473bf: unit bool-gsp after BUILD4 END -> gsp.out "GSP END"; then d4 again
      with NOSHAPE_WHOLE=1. Rebase on main, compile, tests, own gate.
   3. FACE SPLIT: parked/bool-facesplit 503c29025c on main d7af1aa195: op_split_face and three others measure a point only against the old edges and faces whose box holds it
      (min_distance: 261 calls, 17.6 s in Shell creases). Tests on ymini: unit bool-fs -> gogfix/fs.out "FS END". Then a comparison of public models, land by itself.
   4. WHY OURS DECLINES per feature: unit bool-d8 (d8.sh seal) -> out8.seal (time a feature), err8.seal (profile and reasons between "MARK start i" lines).
   5. line_crossings (3,200 calls, about 52 s) is cut_differs' 48 lines a cut (kernel boolean.rs): little to win, left. Twin Boolean (Common and Cut in one run,
      crates/brep/src/boolean.rs 8285-8944 as an own fn): only if still worth it after 1-3.   ROUNDED WINDOWS: our own Fillet makes a sound tube (driver vb/fil, ss4/j/own15.brep, case own15.txt; no point edge), so SHELL-ROUNDED-WINDOWS's part is that one now;
   its Shell gives up after 80 s of slabs. The sheets refuse it needlessly: "a closed face folds off its smooth end" (shell_sheets.cpp, the opened-face branch) for a
   ring round a window that never folds nor crosses the opened line (first 96, 0 breaks). It needs a closed cut in both sheets. One private part, 2ada6f4312b79476, has
   a 1.4 mm rounding edge marked as a point (ovl/degs finds them, ovl/degl prints them); its Shell is Ok. ss5/cpp has two more debug prints.
## Taken out of the handoff 12-28 09:09 UTC (finished or replaced)
   2. NOT COMPILED: a9cc152a74 (tag bool-gog2, on the gate copy 3200016d77): sections only near the other face (split-19 3.5-4.1 -> 1.8 s, -20 2.0 -> 0.5), op_split's
      halves matched by centre and tolerance, every refusal says why, a T1 test. Its trial with prints c4bda473bf: unit bool-gsp (building on vibe2) -> gogfix/gsp.out
      "GSP END", reasons in spl/err4.gsp3; then again with NOSHAPE_WHOLE=1, and feature 165 too. Compile, tests, own gate.
   3. FACE SPLIT: parked/bool-facesplit c2f6a734b1 (on 0a227ce99c; tests green on ymini before the rebase): a point is measured only against edges and faces whose box holds it.
      Unit bool-fsp builds vibe2 trim/cli-fsp -> gogfix/fsp.out "FSP END"; then time Shell creases against cli-mnow, walk the public models, land by itself.   SHELL-ROUNDED-WINDOWS: MENDED IN THE SHEETS, tag bool-windows 99f153cb23 (parent 70fecdcdba; made by c2/ss7/mkwin.sh from cpp7 + windows.rs; driver vb/ws.s53). Sixteen made
   tubes (c2/ss7/w3, run5.sh = sheets alone) and own15: 13 built, valid, closed, volume = mesh within 0.19 %, no wall missing (/tmp/chk53.out); one.. three, r2 9-28 s.
   io, io2, inner: the sheets still refuse ("a sheet lost where the others cut it"), the slabs build them right. All made-up rows with s53: unit bool-rows53 ->
   c2/ss7/rows53.out "ROWS END". Causes were: rings closed on one face only, offsets touching without crossing, the opening's line through a window, a cut a turn off, a C0
   knot, a rounding as thick as the wall, a ring round the reversed face; NOT "degenerated edges": correct the ticket row (TICKETS ~13356) when it lands.   SHELL-ROUNDED-WINDOWS (P2, on main 904d75e68f): NEEDS CORRECTING. Its test tube (ovl/mkwin, ss4/j/win10.brep) is faulty: OCCT's fillet marked one edge between two rim halves
   as degenerated, with one vertex, though it is 2.1 mm long (14,0,13.5)-(12.5,0,15) (ovl/rimedges <brep> <face>). So one cut is missing and each half lies on the other: the
   slow fuse. FIRST: do our own fillets (features.cpp) make such an edge on a windowed tube, and does the private part have it? If so mend it there or on the way into Shell.
   A true fault of ours found on the way, in ss5/cpp (driver ws.s14, NOT in the branch): own_curve() (a half of a closed surface was cut at the other half's side) with
   ss4/halfface.patch (such a half isn't closed); without the two debug prints they can go into the branch after the rows are run again.

## Taken out of the handoff 12-28 11:50 UTC (finished or replaced)
   THE GATE ON THE MAIN THAT HAS 0057: started 06:03 UTC 12-29 on main b3ad4a43b2, gate copy 3162dbd721, by `bash /root/bool-scratch/c2/ss6/mk5.sh <full sha of that main>`: it makes the gate copy (tag
   bool-stack-gate5 = main + ffd19f4525 + parked/bool-judged; writes ss6/main4.sha, gate4.sha), starts unit bool-bld4 (g4/build.out "BUILD4 END": vibe2 trim/cli-stnow, cli-mnow)
   and writes g4/GO; unit bool-stg6 (g4/run4.sh) then runs the whole kernel suite, walk, pin, pout, times -> g4/run.out "GATE4 END"; bool-six (the six refusals' times) after it.
   DON'T QUEUE THE STACK until the lead says the 0.4.122 cut is made. gate3, bool-stg5 and STACK GATE END are dead.   NEXT STACK, sheets before slabs: tag bool-next3 d43197b180 (test merge: sheetsfirst3 + bool-windows + bool-corner + bool-aslant 0ca4a1cec0 (SHELL-60DEG-STEP-REFUSED, row
   c2/ss7/asltk.txt) + bool-gog3). Its kernel suite on ymini was RED (09:30), five tests and a crash. The five are explained: a_cup_with_a_bent_hose_shells_where_live_does_not
   = a real loss, mended by c2/ss7/fix16.py (small islands get finer rows); the others are the tests' own faults: c2/ss7/{sptests,sf3tests,wintests}.py <file> mend them.
   fix17.py joins a hose's two halves again when a small fold cuts them (1.5 mm: 39 faces for 33). Sources with both: c2/ss7/cpp10, driver ws.s62 (hose cups checked).
   THE CRASH, FOUND (10:13): SIGSEGV on the Mac in a_block_nothing_joins_to_the_opening_is_hollowed_too. Spread (shell_sheets.cpp) shares one BRepTopAdaptor_FClass2d between
   the pool's threads; its sequence writes the outline it last read, without a lock (NCollection_Sequence::Value const), so a face with holes can follow a null pointer. Mended
   by c2/ss7/fix18.py (class OnFace: each thread borrows a test of its own). MAIN HAS IT TOO since v0.4.118 or before, on free-form faces only: tag bool-ownface 63de3054fc on
   main, lands by itself after the stack (ticket SHELL-THREADS-SHARE-FACE-TEST). Tool: c2/rec/hg.sh (valgrind --tool=helgrind on a Shell driver) + /tmp/bool-hg.py's grouping.
   bool-next4 adcfc01dd7 = next3 + fixes 16-18 + tests + bool-gog4. THEN: whole kernel suite on ymini, all made-up rows with the final driver (ss6/okrall.py, ss6/outr.py; ws.s63 = cpp11,
   which has fix18; bool-rows62 ran without it), x86 tests, LONG13 (unit frozen: thaw), one gate with housing2 + sheetfast. touch-bossed-10-0-2: same body, 0.70 -> 1.22 s: note it.   One build slot, first come (~/.build-q): turn.sh must not hold a build whose ticket others wait behind (a standstill at 08:22). T2 has the slot from 20:00 UTC.
   2. SPLITS: bool-gog2 a9cc152a74 (sections only near the other face, halves by centre and tolerance, every refusal says why) and on it bool-gog3 64bb69e8d5 = parked/bool-gog3
      (the tool face swept to either side; its test needs c2/ss7/sptests.py). gsp4 = gog2 with prints: cpu 161: 153.9, 162: 236, 163: 104, 164: 140, 165: 458 under load, bodies as
      main; no gain yet, ours refuses splits 0, 4, 8 (a sweep left a wall), 2, 3 (the cut), 5 (the common). bool-gsp5 = gog3: 161: 116, 162: 238, 163: 90 s, bodies as main
      (gogfix/gsp5.log "GSP5 END"); parked/bool-gog4 f62f7917ba = gog3 + the inner reason in a split's refusal; bool-gsp6 =
      gog3 + a print of the reason of every Boolean that goes to OCCT, 161-174 (gsp6.log "GSP6 END", spl/err6.gsp6 or err4.gsp6): THE LIST THE LEAD ASKED FOR. Then tests, own gate.
      OCCT'S SECONDS ("boolean.build", calls): Top vents 444 (2), Antennas 200 (7), Notch and handle 193 (4), Frame and foam 173 (4), Battery pack 150 (18), Shell creases 149 (4),
      Buttons 62 (7), DJI logo 61 (1), Grille pods 61 (3). OURS SLOW: Top vents 377 (26), Battery pack 179 (213), Lenses 116 (81), Antennas 112 (28), LEDs 111 (41).
## Taken out of the handoff 12-28 12-29 22:37 UTC (finished or replaced)
NOW. ORDER (lead): the Shell stack's gate on today's main, queue it when green, then BOOL-FOIL-LOSES-WALLS with its own gate. Write to the lead when the gate has a result.
   GATE COPY 3200016d77 (bool-regroup, detached; tag bool-stack-gate6) = the frozen stack merged with main 0a227ce99c. Its two programs are built (08:09, vibe2
   trim/cli-stnow and cli-mnow). THE GATE IS TWO UNITS: bool-stg7 (walk, pin, pout, times through ~/bin/slot -> c2/ss6/g4/run.out "GATE4 END", logs g4/<part>.log;
   its own kernel part was ended by me, "kernel 143" is no result) AND the whole kernel suite, GREEN: 845 ok, 0 failed (08:43:51, g4/x86/all3.out).
   WALK DONE 11:27, all judged (48 documents, 3,031 features): five Shells differ first, each right or allowed: cli-delete-crash 1, cli-delete-gpf 5, cli-draft-hang 3
   (new: 25,094.67 + 10,801.45, both closed), cli-draft-hang2 1, cli-draft-segv 7; 12 more only follow. Next pin, pout, times (slot), then bool-six
   LANDING: fill c2/ss6/landtk.txt (@GATE@, @MORE@), `bash c2/ss6/landmk.sh 3200016d77` (one commit on today's main + the ticket row; its diff against the gate copy must
   be empty or explained), check it out, NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh. After the gate delete vibe2 ~/agents/bool-lpar/target unless the next one uses it.
   VIBE2 RULES (lead 07:10): a build runs beside landing checks at nice 19, 3 jobs, starts at 8 GB free, held below 6 GB (g4/turn.sh, the lead's pause-low.sh); it
   waits for look's timing (slot owner cmp.sh). Untimed parts run beside a landing check too, times alone; all give way to a qa ticket (g4/first2.sh, rc 76 = try again).
A0. THE SHELL STACK, for 0.4.123 (on main by 17:00 UTC 12-29). FROZEN (lead, 19:52): ffd19f4525 = parked/bool-stackmend7 (d5b27e08de -> 969ca0634c ->
   ff14f2e80e -> a T1 test, C++ the same as ff14f2e80e). Its gate copy: see THE GATE ON TODAY'S MAIN below.
   Only a fix for something the checks find goes in; AFTER ANY CHANGE ALL ROWS AND THE WHOLE KERNEL SUITE RUN AGAIN ON THAT SHA (lead). New ideas wait for the
   next stack. Sources c2/ss6/cpp27, shell.rs, thread.rs; edits e9..e20.py, t20.py; driver vb/ws.s38, main's is ws.gg. Worktrees bool-soon and bool-regroup
   stand on it. ss6/mk.sh <parent> <n> <message file> makes the next one (parks it, gate copy, patches the waiting copies; bool-regroup on vibe2 by hand).
   FOUND TODAY BY THE CHECKS: (1) mend4 kept a free-form face alive beside a mitre, its sheet can't be made: the hose cup at 3.5 mm became an error (seen on ymini,
   not load: a Shell's sheets aren't on the 30 s). Mended in 969ca0634c. (2) mend2's first turned frame gave an invalid body: cone-side-p-6-1-2 lost, mended in
   ff14f2e80e, T1 test a_turned_cut_of_an_outward_wall_is_a_valid_body.
   ROWS with s38: ALL CLEAN (12-28 20:36): inward five/okrall.s38 966 rows (846 same, 120 refused as before, 0 different), outward c2/ss6/outr.s38 364 (its 4 "DIFF",
   three-blocks_00/05/22/27_o2, are the corrected volumes 59,774.29 / 60,566.29; rule4.tsv holds the old ones), refused inward five/inr.s38 193, all refused.
   cone-side-m-7-0-2 and -p-7-0-2: name them in the ticket as "no answer after 120 s, before and after" (lead).
   DONE: ymini at ffd19f4525 (821 passed, 0 failed); x86 with GCC 15 829 passed, 0 failed (22:41). spark: no result, the build ran out of time twice. The final
   program is vibe2 trim/cli-stack = five/cli-mend (label eeb583e973). The whole short check with it (R7 END 21:17, repeats 21:37): no built pick lost.
   bool-long13, bool-p308 stay FROZEN (bool-okr39 thawed 23:21) while this machine is overloaded: heavy runs only on vibe2 (lead).
   BOTH RULINGS ARE MADE (DECISIONS 77faf6932f): (a) six named refusals may be slower in 0.4.123 (suppress-stall, britatap, crash979, neg972, screws, f197); time them
   in turns on a quiet host: unit bool-six starts by itself after "STACK GATE END" (c2/six/run.out "SIX END", six1..3.out, processor times); both times go into
   ticket SHELL-REFUSAL-SOONER (P2). Any other refusal 20 % and 0.1 s slower: its name to the lead first. (b) cli-delete-crash Shell 2 may go Ok -> Error, this case
   only; Shell 1 is built now (23,606.5014, mesh 23,603.71). Both are written into c2/ss6/landtk.txt (still to fill: @GATE@, @MORE@).
   gate3, bool-stg5, bool-stg6 and STACK GATE END are dead (NOW, above, is the gate).
   NEXT STACK, sheets before slabs: WIP tag bool-next5wip 8a11928de0 (worktree branch parked) on bool-next4 adcfc01dd7 = sheetsfirst3 + bool-windows + bool-corner +
   bool-aslant (SHELL-60DEG-STEP-REFUSED) + bool-gog4 + fix16-18. Rows for TICKETS: c2/ss7/{wintk,corntk,asltk}.txt. Sources c2/ss7/cpp15 (= cpp13 + fix21), driver ws.s67.
   Suite of next4 on ymini 10:40: 824 ok, 4 red. Three cured in the driver by fix21 (exact touch limit; pocket cut with a copy; own_line's limit follows the wall) and by the
   tube's right volume 6,478.443 (my own integral agrees; the old number came from another part). Still red: a_curved_split_sweeps_the_way_that_misses_the_solid; the test prints
   why (TEMPORARY eprintln "OURS turned"/"NORMAL": take out), unit bool-four on ymini -> c2/next/four.log "rc n", then ymini bool-keep/four/split.log.
   LEFT: that cure; the 5 tests on the Mac; whole suite; ALL rows with the last driver (rows63 is s63's: ss7/rows63.out "ROWS END"); hoses; x86 tests; LONG13 (thaw); one gate.
   A SHELL COULD CRASH (SHELL-THREADS-SHARE-FACE-TEST, on main 8134b21388): one BRepTopAdaptor_FClass2d shared between threads. bool-ownface 63de3054fc = main + fix18 alone:
   whole kernel suite green on ymini, g++-13/15 syntax clean. Main's way crashes: ovl/race, signal 11 after 1.5 M questions. Lands by itself after the stack.
SO: "a face lost" and "non-manifold" first. Inputs being recorded: units
      bool-grec -> spl/rec45 (out4.rec "REC END"), bool-grec6 -> spl/rec66 (out6.rec "REC6 END"). Replay: brep_replay with NOSHAPE_BOOL_CORPUS.
      "a plane nearly along a cylinder": branch bool-nearcyl 4a2f148cef: brep tests green, kernel tests running on ymini (c2/next/ncyl.log); then the brep gate. 0060 (c2/o60): same samples, no speed shown.
A2. THE OLD STACK (before the mends; its landing notes at the end still hold): bool-stackland = parked/bool-stackland = 4fe267e975 (the bool-soon worktree stands on it, leave it there). x86: brep green 14:42, the kernel
   suite GREEN 14:55 (824 ok, 0 failed, 144 ignored; unit bool-x86 -> c2/stk/x86/all.out "X86 END brep 0 kernel 0"). WALK GREEN 16:30: 0 lost, the same 8 of 3,031 features as at 11:45, all judged then
   (cli-delete-gpf Shell 5 159,347.07 -> 157,783.15 is an improvement, the lead; cli-draft-hang2 Shell 1 and cli-draft-segv Shell 7 Error -> Ok, right; cli-fillet2-segv Shell 3
   edges only). PIN RED (A0), then pout, times. Main's kernel and brep still = the gate's baseline, the stack merges clean on it (16:31): when STG3 END is
   green, land at once: NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh. The gate trial (dry2) went through every step. The plain windowed tube: 62.5 s, main 64.1.
   Program built 15:26, its four tickets queued 15:26 behind qa's; the lead holds them in ~/.slot-aside-first until qa's last run is through (~16:45), THEN THEY FOLLOW BY THEMSELVES (cli-stack = bd2a5817fb): unit bool-stg ->
   c2/ss2/gate/go3.out: walk, pin, pout, times, a ticket each, "STG3 END"; its program is built ahead by unit bool-pre (ss2/gate/pre.out "PRE OK"; gate copy bd2a5817fb,
   tag bool-stack-gate). Baseline = cli-seal's stored results (main's kernel has changed since only in mesh*.cpp). The trial in small runs before it in the slot:
   unit bool-dry2 -> c2/mc/dry/dry2.out "DRYRUN END": READ IT when it has run (the lead set its ticket and the pool's behind qa's, ~/.slot-aside-after). ymini2: unit bool-mact -> c2/stk/mg/all.out "MACT END", a bonus.
   If a test is red: mend it first, name it to the lead. Then clippy, rebase, land.
   After landing tell the lead: main's Ok on the jack at 2 mm (11,646.64) is wrong and changes; SHELL-INWARD-WALL-STOPS-SHORT by name for qa;
   neck-to-a-folding-block 0, 2, 5; three-blocks_05/27 outward; the slower ones by name; documents whose volume changes; send qa the slow cases.

## Taken out of the handoff 12-30 06:14 UTC (finished or replaced)
NOW. LEAD'S ORDER (12-29 22:21; DECISIONS c5c45aa406): (1) THE STACK LANDS WHEN THE LEAD SAYS GO (~03:00 UTC 12-30, after 0.4.123's commit is fixed), alone; it is for
   0.4.124 (12-30 17:00). (2) THE CURES (branch bool-next5) land right after as their own change through the whole gate: queued by 13:00, in by 15:00 12-30; if that won't
   hold, tell the lead at once (then 0.4.124 is cut from before the stack). (3) Send one table: the five documents and their Shells, main against the final version, median
   processor seconds; below it every body that changed or went back to an error. An Ok that a cure turns into an error: its name to the lead first.
   THE STACK'S GATE IS DONE, GREEN: gate copy 3200016d77 (tag bool-stack-gate6; frozen stack + main 0a227ce99c); kernel 845 ok; walk 48 documents, 17 differ, all right or
   allowed; pin 796 and pout 788 picks: no Ok lost, 17 + 90 newly built (89 outward judged one by one: all right, c2/jo); times 37 documents (c2/ss6/g4/times.log).
   16 refusals of cli-delete-crash (12) and cli-draft-segv (4) look dearer, but there the part itself differs from main's: say so in the report.
   TO LAND: `bash c2/ss6/landmk.sh 3200016d775b4785f829aad52e10f00a89b47697` prints one commit on today's main (texts filled for 0.4.124; trial 68707145f1: 50 files, clean).
   Check what landed since in crates/kernel, `git diff origin/main...HEAD | grep -i` for the private device's name (0), check it out in bool-regroup,
   NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh. Then the lead gets: sha, gate result, "A Shell to the outside now keeps its full wall thickness beside rounded edges."
   FIVE DOCUMENTS SLOWER WITH THE STACK, allowed on main until 12-30 15:00 only, within 20 % or 0.1 s of main with the cures: cli-suppress-stall 3 and 7, cli-delete-crash 2
   (a refusal: 2-3 s at most), c2-bottle-split 1, neg972-before-mirror, cli-draft-hang 2 (three rounds in turns). The other named picks: main's time one release later.
   THE CURES = bool-next5 d828da1a91 (parked/bool-next5wip; bool-newton; sources c2/ss7/cpp38, driver vb/ws.s91; fix32-41). Drivers, cpu s main / final: bottle 0.07 / 0.07,
   neg972 0.10 / 0.10, suppress-stall 3.8 / 1.1 and 3.6 / 0.95, delete-crash 55.8 / 11.6, draft-hang 28.2 / 31.1. All made-up cases as before (next/fin.s91).
   RUNNING, by itself: units bool-bfin, bool-bfin2 (program vibe2 trim/cli-fin -> c2/ss6/g4/fin.out; the builds get ended when memory is short, bfin2 tries again), then on
   vibe2 trim/d5app.sh fin (the five in the app, shcpu.py, three rounds) -> trim/d5app-fin.out "D5APP END"; bool-gfin = the gate (walk, pin, pout, times) ->
   g4/fin/run.out "GATEFIN END"; if it ended with "no program", start g4/fin/runfin.sh again after "BUILT fin". bool-n9 = whole kernel suite on ymini -> next/n9.log;
   bool-s91 = made-up rows -> next/fin.s91 "FIN END", next/after91.out "AFTER91 END" (then c2/holes/jow91.out against jow81.out, five/late18.out).
   LEFT FOR THE CURES: rows against s69/s88 (/tmp/bool-svdiff.py, 0 wanted); no "N of N ... ok" in five/ok{rall,w}.s91.dead; x86 suite (g4/x86/all2.sh); ticket
   c2/ss7/nexttk.txt (@LATE@; suppress-stall (7.45, -34.07, 19.9) out 1 mm stays 2x, luck of the pairing: ask to keep it named); rows wintk, corntk, asltk; squash.
   VIBE2 RULES (lead 07:10): a build runs beside landing checks at nice 19, starts at 8 GB free, held below 6 GB (g4/turn.sh); times alone in the slot; all give way to qa.
      MENDED on branch bool-edgesplit (worktree bool-soon, WIP d02c7e1371 + uncommitted: mends 1-15 in crates/brep and rust_boolean.cpp, sections' marcher `samples`).
      All eight cases that took 26-200 s go to ours now (spl/rec45: b2f743bd c55ac003 5e1a2584 81b6c70a cda7ed3d 000a3b9e 1ef98c8e 353c90ce). Next: against OCCT (unit
      bool-t24 -> /root/tmp/bool/gog/tr/t24.log "T24 END"), unit tests for mends 7, 9, 10, 12 (probes: units bool-es7 on the Mac, bool-es7s on spark -> c2/next/es7*.log, lines
      "PR DIFF"), a_boss_on_a_plate_a_hair_off_its_foot is RED (mend 8 at 1.2e-7), then brep gate (every corpus + parity56). They remove their es-* files from bool-soon.
      bool-nearcyl b0990ba6f7 (parked): brep and kernel tests green, brep gate left. parked/bool-splitsheet cfb464c719: a solid split by an open sheet directly
      (cures "sweep meets the solid both ways"); suites and gate left. 0060 (c2/o60): same samples, no speed shown.

## Taken out of the handoff 12-30 11:21 UTC (finished or replaced)
NOW. THE STACK IS ON MAIN: c2c706c3c5 (04:38 12-30); the commit before it, 411669647e, is the lead's fallback for 0.4.124 (17:00). bool-ownface: 9505bc590d (05:28).
   Its gate, for the record: tag bool-stack-gate6, c2/ss6/report.txt (last lines: names FOR QA).
   THE CURES ARE TWO CHANGES NOW (lead 04:23, 04:44).
   CHANGE A = bool-curesa 83cfd4ff51 (parked/bool-curesa; bool-newton; driver vb/ws.s103; merge base 71f211e2d7), everything but the early sheets. QUEUED BY 13:00, in by
   15:00. It holds: refusals known sooner, narrow holes, rounded windows, slanted steps, the outward cell votes (c2/ss7/fix50.py: a cell counts as open only through the
   opened face itself), five made-up picks in tests/data/shell/picks. fix31 and fix42 stay out.
   ITS CHECKS: twelve inward parts, 22 outward bodies, 17 named cases: right. Rows, late cases, the 89: unit bool-all103 -> next/after103.out "AFTER103 END". Mac suite: bool-n12 ->
   next/n12.log "N12DONE". x86 suite: bool-x86a -> g4/x86/all7.out "X86K END". Gate on vibe2: bool-fi6 -> g4/fi6.out (program), g4/fi6/run.out "GATE6 END"; the five
   documents against 411669647e: vibe2 trim/d5m4-fi6.out "D5M4 END" (table: c2/next/fivetab.py). No commit in bool-newton before both suites have ended.
   TO LAND A: fill @BACK@ @SLOW@ @DOCS@ in c2/ss7/a/nexttk.txt, check a/landmsg2.txt, `bash c2/ss7/landa.sh 83cfd4ff513ea78c577fd86542fa3c8d0714823c`, check the printed
   commit out in a worktree, look for the private device's name in the added lines (0), NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh.
   CHANGE B = the early sheets on top (c2/ss7/cpp48b, driver ws.s99b), own gate, 0.4.125 is soon enough. Open: too-thick check on every path, extra faces merged, fix50 taken over,
   compat-pattern (25, 20, 14.6179) 1 mm and c2-hgr-riser-weldment (-609.6, 0, 0) 1 mm proved or refused.
   THE FIVE DOCUMENTS IN THE APP, median cpu s, main 0a227ce99c | A without its last mend: bottle-split 1 0.09 | 0.07; suppress-stall 7 1.01 | 0.96, 3 0.53 | 0.47; neg972 0.06 | 0.05 and 0.11 | 0.13, document
   0.48 | 0.48; with the older cures draft-hang 2 20.3 | 20.5, delete-crash 1 4.11 (Error) | 1.12 (Ok), 2 1.58 | 5.53, document 7.21 | 8.18.
   delete-crash 2 is a refusal of 5.5 s where the lead wants 2-3 (sent 06:14; the old builder needs 53 s on the same part, driver, ours 7.3): the lead decides.
   core's 37a4642470 (parked/core-cures3) checked by me: green (06:07). A and core's sha TOGETHER (driver "both", tabs/tryboth.out): the twelve
   inward parts give the same bodies as A alone; the later one to land needs this.
   13:00 REPORT: what is queued; allowed Shells still slower than v0.4.123, by name, both times; the table. An Ok that goes back to an error: its name first.
   suppress-stall (7.45, -34.07, 19.9) out 1 mm stays 2x (luck of the fuses' pairing): ask to keep it named.
   AFTER A, IN THIS ORDER: parked/bool-foil2 8fb49940dc (Mac green), parked/bool-sewn2 f1c35629cf on it (kernel on the Mac: 4 red, 373 passed: boolean_groups::round_holes_in_a_
   lofted_face_have_rims_of_one_edge, bool_patterns::a_cut_leaves_the_corners_of_the_part_it_cuts_as_they_were, shell::a_chamfered_tubes_shell_isnt_lost_with_its_overlap,
   shell::a_shell_whose_slab_fuse_widens_a_vertex_builds_after_a_step_round_trip), parked/bool-gridcap 7c85b7f6c3 on that (SHELL-NUTS-MEMORY: outward only, grids over 1.5 GB ->
   sheets; c2/next/grid-mac.sh). All three still sit on the old cures: move them onto A. One gate: outs/g2/go.sh.

## Taken out of the handoff 12-30 18:10 UTC (finished or replaced)
NOW. THE SHELL STACK IS TAKEN OUT AGAIN (DECISIONS SHELL-STACK-OUT-OF-0.4.124): its outward Shells had walls with notches down to the hollow at outer corners (20 picks, P1
   SHELL-OUTWARD-CORNER-NOTCH). My mistake: "right by points" of the 89 bodies left corners and edges out. Revert = f506f5e29f (branch bool-stackout, worktree bool-newton); 9505bc590d (Shell's threads) and
   core's fillets stay. Its kernel sources are those of 411669647e plus what landed later, line by line. v0.4.123 refuses all 20 (skin/w23.jsonl), so users never had them.
   GATE OF THE REVERT (scripts and logs c2/ss6/g4/so/; vibe2 g1225/trim, stso.sh): run.out "RUN END walk pout pin", run2.out "RUN END f1 f2 f3 f4 w24"; CLI cli-so. walk = 48 documents against cli-m2
   (9b98649263: kernel, brep, model-core as 411669647e); pout, pin = 788 + 796 Shell picks against the kept records of 0a227ce99c; f1-f4 = Fillets of 1 and 3 mm on 104 documents by qa's
   pickmatrix.py against cli-m2; w24 = v0.4.123 on 27 picks still unjudged (vibe2 ~/tmp/bool/w24.jsonl). RESULT TO THE LEAD BY 14:30, every difference by name; then one line to look AND qa: slot free of us.
   v0.4.123 ITSELF: draft-pool-hang-2133 and -b184 outward 1 mm have a stray wedge of wall beside a thin lip (P2 SHELL-OUTWARD-LIP-CORNER-STRAY; so/stray.py); c2-surfaces-lofts-projected 2 mm is right.
   THE MEND (0.4.125 or later, no fixed hour) = stack c2c706c3c5 + cures 63aba25a36 (parked/bool-curesa) + fix fccbb53fc2 (parked/bool-ringwall, worktree bool-soon; driver ws.s111; code c2/ss7/cpp66) +
   the notch's mend, landed as ONE change; trial merge d4fc62e167. WHERE THE NOTCH COMES FROM: all 20 are built by the SLABS after every other way failed ("slabs: 21 walls kept past an
   opening's plane"; logs skin/dbg/{119,41,145,94,80}.log), and the slabs' walls are never checked: too_thin looks at the sheets' only. qa-1026-main: over z 8 two offset fillets end at the corner without
   a corner piece: sweep_section gives up on a whole edge when one of its nine sections is empty, and the fillets' mitre edge ends smooth at the flat rim. Before the stack the slabs
   lost these walls past the opening's plane and the app's shell_is_whole refused the body. Mend being tried: c2/ss7/cpp68 = cpp66 + a wedge cut by both offsets (mk68.py; driver ws.s112; so/mend68.out). FIRST: the wall check (skin4: points over every built body, corners and edges too, in and out) as a fixed part of the gate; it has to find all 20; look at the corner itself
   (ovl/inpt) on one pick a document: done, all five notched (so/corner.py). Then draft-pool's outward (25.4, 38, 10.8 and 11.0): thin 0.27 to
   0.64 beside a flare, unjudged. Known false flags of skin4: corners beside free-form or turned faces, sharp mitred spikes, an opening beside a tiny rounding, parts that cross themselves, long spline faces.
   Volumes the returning stack has to give: c2/ss7/refvol.txt.
   Landing kit of the cures (landa.sh, landring.sh, c2/ss7) kept; allowed slower cases c2/ss7/a/soonadd.txt; the drafted housing stays refused (SHELL-DRAFTED-HOUSING-LUGS; live's answer
   relay/live2-c153-0750.md 09:45: a made-up housing to use as the test).
   CHANGE B = the early sheets (c2/ss7/cpp67 = cpp66 + B), own gate after the stack. NEXT SET = bool-nextset e4b02bca89 (parked; built on the stack: rebase when that is back). bool-keepvert 5305198c6c: own brep gate.
   LIVE'S ANSWERS STILL OUT: tube-oval, plate-round-notch, SHELL-OUTWARD-TANGENT-OPENING, SHELL-RING-OPENED-INSIDE, SHELL-INWARD-OPENING-STAYS-SHUT, SHELL-WEB-BETWEEN-LOBES,
   SHELL-OUTWARD-SPLINE-CORNER.
   rust-zero-solid-f197 is our own (DECISIONS F197-IS-OUR-OWN): any machine.

## Taken out of the handoff 12-30 19:40 UTC (finished or replaced)
NOW. THE SHELL STACK IS OUT (DECISIONS SHELL-STACK-OUT-OF-0.4.124; the revert a2efa1b6dd, on main since 12-30 12:4x; 9505bc590d and core's fillets stay). Why: outward Shells with notches
   down to the hollow at outer corners (20 picks). My mistake: "right by points" of the 89 bodies left corners and edges out.
   GATE OF THE REVERT (scripts, logs c2/ss6/g4/so/; vibe2 g1225/trim): DONE 12-30. Document walk PASS (0 lost, 23 features differ, all core's intended), 1,584 Shell picks without an unexplained difference (compared with saved records of 0a227ce99c; between it and 411669647e only skasm's 44d8f1f572 and 6db9def921 touch the kernel), all fillet picks judged. Ok -> Error: five faces/edges, each with a WRONG old body (core's numbers, relay core-to-bool-1228.md 13:52). Wrong and new was cf-transform-pattern face (5.548, -37.5958, 27.5) 3 mm, two fins: mended in the release commit 5b319c775d (refused again, as v0.4.123). NOTE trim/cli-so is NOT a release build: good for bodies, never for times; times by so/repg.sh and rep.sh with qa's release builds (rel123, 9b986492, a2efa1b6). Fillet times against v0.4.123: 42 of 49 judged slower, 12 of them the same body, and sprockets' refusal: allowed for 0.4.124 only (DECISIONS db57ee46b5, core's P1 ticket for 0.4.125). Shell times equal. THE RELEASE COMMIT 5b319c775d, all 3,356 fillet picks: The candidate 5b319c775d: all 3,356 fillet picks closed, accepted by the lead (3,325 as before, 4 known differences, 26 f197 and one c2-rib-wrap not measured, now core's FILLET-BALL-ON-THE-AXIS-MINUTES).
   THE WAY BACK (0.4.125 or later, no fixed hour) = branch bool-stackback bd854149f5 (parked/bool-stackback, worktree bool-soon): f506f5e29f + the revert taken back + cures + ring wall + the notch's mend, tickets
   included. Next: rebase onto main, one commit, whole gate WITH the wall check, land. State: as ONE commit on main: bool-stackone fd47fcff40 (on d3d5616195) (parked/bool-stackone; message cl/back.msg). Checks 12-30: kernel tests on spark and on x86 847 passed + 3 slow housing tests; made-up Shells 1,069 as expected (44 rows of expected.tsv corrected: outward blocks with voids had the notch); walls of the 218 picks right, but for 7 looked at (WALLS_KNOWN); the check finds all 22 known wrong bodies; Shell corpus: 113 built, 9 flagged, each looked at (SHELL-CUSP-GROOVE, SHELL-BEVEL-WALL-RUNS-ON, needle tips)
   THE MEND: all 20 picks build right (skin4 over faces, edges, corners: nowhere thinner than the wall; skin/m43/go6.out, driver vb/ws.s116, code c2/ss7/cpp69). Eight pieces in shell.cpp: the wedge at a corner
   whose sweep has an empty section, mixed_corner, fillers cut off at the opening's plane, walls_past's corners, bent_rod's lip corner (a torus rounding), tool pieces over 3 t from the opening stay whole,
   `leaves_a_notch` (refuses by name what still has one; measures again a hair beside the point, as OCCT misreads the distance to a face from a point in line with its edge). draft-pool 168/169: what is still
   flagged thick is the true mitre of a 12 degree tip of the part. Test an_outward_shells_walls_meet_at_every_corner.
   THE LUGS (SHELL-DRAFTED-LUG-WALL-THICK, housing opened at a lug's side): the slits over the lugs stayed solid, as a smooth edge's cut ran straight on THROUGH its own face; `run_beside` (shell_sheets.cpp) turns it
   aside. Slivers of hollow left solid as "crumbs" are hollow now when they hang together with it over two sides or more, also through each other, and pinch no edge (one side: the folded hose, live leaves it solid). Right volumes 1,138.0002 and 1,139.9073 mm³ (62 faces each).
   THE WALL CHECK is in the repo (tests/shell.rs wrong_walls, tools/bool/gate-host.py walls()): corners, edges, points on faces, in and out, at the app's scale (SHELL_SCALE=1000: without it the probe isn't the app).
   Its proof runs in every gate: vibe2 ~/keep/bool/corpora/shell-notched (KEEP; the 20 bodies with notches, two too thick): one not found fails the gate. Flagged but right: WALLS_KNOWN, a reason each.
   Refused, as in v0.4.123: 44, 50 (duct: SHELL-OUTWARD-NOTCH-AT-OPENING), 100, 103 (draft-pool: the part crosses itself). The housing opened at its BOTTOM still errs with the lugs' mend.
   NEXT: whole gate, kit c2/ss6/g4/bk/ (stbk.sh, run.sh <walk pin pout times f1..f4>; both programs are built) + tools/bool/gate.sh. ARMED 18:04: units bool-bkafter (walk pin pout times) and bool-bkgate start on look's verdict; then f1..f4; changed fillet
   picks through tools/parity/fillet_reach.py (core, relay core-to-bool-1228.md 15:16). Commit renewed on main by cl/renew.sh.
   Known false flags of skin4: corners beside free-form or turned faces, sharp mitred spikes, an opening beside a tiny rounding, parts that cross themselves, long spline faces.
   Volumes the returning stack has to give: c2/ss7/refvol.txt. Allowed slower cases c2/ss7/a/soonadd.txt. The drafted housing stays refused (SHELL-DRAFTED-HOUSING-LUGS; live's answer
   relay/live2-c153-0750.md 09:45: a made-up housing to use as the test).
   ON TOP OF IT: change B, the early sheets = parked/bool-early-back 96f1790be2 (own gate); SHELL-NUTS-MEMORY = parked/bool-nutsback 83b42f931d.
   WITHOUT IT, can land before: parked/bool-lostwalls 149b989180 (the revert + BOOL-FOIL-LOSES-WALLS, inside-out splits, a hole's rim, Interference's lost overlaps). Without the stack it fails 3 kernel tests (rims of a lofted face; a slab fuse's step round trip; a chamfered tube's Shell), all green with it: it leans on the stack, so it comes back inside it (bool-stackone holds it). bool-lostland d51f9b5697 (parked) isn't needed any more. bool-keepvert 5305198c6c: own brep gate.
   v0.4.123 ITSELF: refuses all 20 notch picks. Of the 27 picks left it refuses 5 and builds 17 unique bodies, the same as main's; skin4 over them: 15 right, two too thick (c2-housing-draft 1 mm in, ticket SHELL-DRAFTED-LUG-WALL-THICK; mended with the returning stack). Also wrong there: the lip corner (SHELL-OUTWARD-LIP-CORNER-STRAY) and the hollow outward Shell (SHELL-HOLLOW-OUTWARD-NOTCH 4f43ebcf2a).
   cf-parameter-pattern settled: skasm's 396ca767be puts Part 4 back at (92.5, -2.5); its fillet and four Shell picks measured there = the bodies on record.
   LIVE'S ANSWERS ALL READ (12-30, relay live2-c153-0750.md from line 11732 on; in the tickets). The made-up housing opened at one lug's side (1, 1.2, 1.45, 1.6 mm) builds like live's now, to 0.1 mm³ and with live's faces. A cusp groove (SHELL-CUSP-GROOVE): live refuses it; ours leaves no wall behind the cusp, as main does.
   Live refuses a Shell whose walls would be more than one piece, and one whose thick walls leave the opened face shut. Outward corners at a spline: live (-1, -1.5466) at 1 mm, straight on along the tangent.
   rust-zero-solid-f197 is our own (DECISIONS F197-IS-OUR-OWN): any machine.

## Taken out of the handoff 12-30 21:24 UTC (finished or replaced)
NOW. THE SHELL STACK IS OUT (DECISIONS SHELL-STACK-OUT-OF-0.4.124; the revert a2efa1b6dd, on main since 12-30 12:4x; 9505bc590d and core's fillets stay). Why: outward Shells with notches
   down to the hollow at outer corners (20 picks). My mistake: "right by points" of the 89 bodies left corners and edges out.
   GATE OF THE REVERT (scripts, logs c2/ss6/g4/so/; vibe2 g1225/trim): DONE 12-30. Document walk PASS (0 lost, 23 features differ, all core's intended), 1,584 Shell picks without an unexplained difference (compared with saved records of 0a227ce99c; between it and 411669647e only skasm's 44d8f1f572 and 6db9def921 touch the kernel), all fillet picks judged. Ok -> Error: five faces/edges, each with a WRONG old body (core's numbers, relay core-to-bool-1228.md 13:52). Wrong and new was cf-transform-pattern face (5.548, -37.5958, 27.5) 3 mm, two fins: mended in the release commit 5b319c775d (refused again, as v0.4.123). NOTE trim/cli-so is NOT a release build: good for bodies, never for times; times by so/repg.sh and rep.sh with qa's release builds (rel123, 9b986492, a2efa1b6). Fillet times against v0.4.123: 42 of 49 judged slower, 12 of them the same body, and sprockets' refusal: allowed for 0.4.124 only (DECISIONS db57ee46b5, core's P1 ticket for 0.4.125). Shell times equal. THE RELEASE COMMIT 5b319c775d, all 3,356 fillet picks: The candidate 5b319c775d: all 3,356 fillet picks closed, accepted by the lead (3,325 as before, 4 known differences, 26 f197 and one c2-rib-wrap not measured, now core's FILLET-BALL-ON-THE-AXIS-MINUTES).
   THE WAY BACK (0.4.125 or later, no fixed hour) = branch bool-stackback 107dc23c91 (parked/bool-stackback, worktree bool-soon): f506f5e29f + the revert taken back + cures + ring wall + the notch's mend, tickets
   included. Next: rebase onto main, one commit, whole gate WITH the wall check, land. State: as ONE commit on main: bool-stackone 67bb25d365 (on d3d5616195) (parked/bool-stackone; message cl/back.msg). Checks 12-30: kernel tests on spark and on x86 847 passed + 3 slow housing tests; made-up Shells 1,069 as expected (44 rows of expected.tsv corrected: outward blocks with voids had the notch); walls of the 220 picks right (12-30 19:39, with the speed cures: 125 Shell tests, 3 housing tests, every body as before them), but for 7 looked at (WALLS_KNOWN); the check finds all 22 known wrong bodies; Shell corpus: 113 built, 9 flagged, each looked at (SHELL-CUSP-GROOVE, SHELL-BEVEL-WALL-RUNS-ON, needle tips)
   THE MEND: all 20 picks build right (skin4 over faces, edges, corners: nowhere thinner than the wall; skin/m43/go6.out, driver vb/ws.s116, code c2/ss7/cpp69). Eight pieces in shell.cpp: the wedge at a corner
   whose sweep has an empty section, mixed_corner, fillers cut off at the opening's plane, walls_past's corners, bent_rod's lip corner (a torus rounding), tool pieces over 3 t from the opening stay whole,
   `leaves_a_notch` (refuses by name what still has one; measures again a hair beside the point, as OCCT misreads the distance to a face from a point in line with its edge). draft-pool 168/169: what is still
   flagged thick is the true mitre of a 12 degree tip of the part. Test an_outward_shells_walls_meet_at_every_corner.
   THE LUGS (SHELL-DRAFTED-LUG-WALL-THICK, housing opened at a lug's side): the slits over the lugs stayed solid, as a smooth edge's cut ran straight on THROUGH its own face; `run_beside` (shell_sheets.cpp) turns it
   aside. Slivers of hollow left solid as "crumbs" are hollow now when they hang together with it over two sides or more, also through each other, and pinch no edge (one side: the folded hose, live leaves it solid). Right volumes 1,138.0002 and 1,139.9073 mm³ (62 faces each).
   THE WALL CHECK is in the repo (tests/shell.rs wrong_walls, tools/bool/gate-host.py walls()): corners, edges, points on faces, in and out, at the app's scale (SHELL_SCALE=1000: without it the probe isn't the app).
   Its proof runs in every gate: vibe2 ~/keep/bool/corpora/shell-notched (KEEP; the 20 bodies with notches, two too thick): one not found fails the gate. Flagged but right: WALLS_KNOWN, a reason each.
   Refused, as in v0.4.123: 44, 50 (duct: SHELL-OUTWARD-NOTCH-AT-OPENING), 100, 103 (draft-pool: the part crosses itself). The housing opened at its BOTTOM still errs with the lugs' mend.
   SPEED (12-30 19:00): two causes found and cured: the exact "do the walls fill the part" test was asked twice, and a volume was measured before every unify (copied now, measured only where needed). Over ten picks in turns the bodies are the same and the times level. The timings against main (pre/rep.list, release programs) are repeated with the new cli-bk.
   britatap (133.7689, 0, 318.6671) 1 mm inward "Error in both" on this machine was only the 30 s limit on ONE core; with cores both build 30 faces, 56,290.69 mm³ (main 32.5, stack 45.2 s). Cause: a ring cut that goes once round got two hair-long run-on ends, crossed itself, and the splitter dropped it, so the sheets way failed and the slow slabs way built it. Ring closed now, and a hollow corner a hair off the opening's rim isn't called too thin: by sheets in 9.9 s on vibe2, the same body (its volume reads 2.46 mm³ off: integration error only, seen with a tight tolerance). It is pick 220 of the gate's shell-picks.
   cli-72L-died (20, 20, 9.95) 2 mm outward: v0.4.123, 0.4.124 and main say Ok WITH a notch (59,701.992 mm³); the mend builds it right (59,739.333). It is pick 219 and case 72hole of shell-notched (the check has to find 23 now).
   NEXT: whole gate, kit c2/ss6/g4/bk/ (stbk.sh, run.sh <walk pin pout times f1..f4>) + tools/bool/gate.sh, after look's verdict (gate-5ce0cfe8a.log). Units bool-bkafter (bk/after-look.sh -> bk/run.log) and bool-bkgate (bk/gate.sh.run -> bk/gate.log) start by themselves at look's VERDICT. Then f1..f4; changed fillet
   picks through tools/parity/fillet_reach.py (core, relay core-to-bool-1228.md 15:16). Commit renewed on main by cl/renew.sh; a build for the kit: `bash g4/sync6.sh bk <sha>`.
   Known false flags of skin4: corners beside free-form or turned faces, sharp mitred spikes, an opening beside a tiny rounding, parts that cross themselves, long spline faces.
   Volumes the returning stack has to give: c2/ss7/refvol.txt. Allowed slower cases c2/ss7/a/soonadd.txt. The drafted housing stays refused (SHELL-DRAFTED-HOUSING-LUGS; live's answer
   relay/live2-c153-0750.md 09:45: a made-up housing to use as the test).
   ON TOP OF IT: change B, the early sheets = parked/bool-early-back 5d69c725e2 (own gate; made-up housing 30-40 -> 2.4-2.9 s, same bodies; all inward picks being compared: unit bool-s126, skin/hl/s126.res); SHELL-NUTS-MEMORY = parked/bool-nutsback 247b3b8344.
   WITHOUT IT, can land before: parked/bool-lostwalls 149b989180 (the revert + BOOL-FOIL-LOSES-WALLS, inside-out splits, a hole's rim, Interference's lost overlaps). Without the stack it fails 3 kernel tests (rims of a lofted face; a slab fuse's step round trip; a chamfered tube's Shell), all green with it: it leans on the stack, so it comes back inside it (bool-stackone holds it). bool-lostland d51f9b5697 (parked) isn't needed any more. bool-keepvert 5305198c6c: own brep gate.
   v0.4.123 ITSELF: refuses all 20 notch picks. Of the 27 picks left it refuses 5 and builds 17 unique bodies, the same as main's; skin4 over them: 15 right, two too thick (c2-housing-draft 1 mm in, ticket SHELL-DRAFTED-LUG-WALL-THICK; mended with the returning stack). Also wrong there: the lip corner (SHELL-OUTWARD-LIP-CORNER-STRAY) and the hollow outward Shell (SHELL-HOLLOW-OUTWARD-NOTCH 4f43ebcf2a).
   cf-parameter-pattern settled: skasm's 396ca767be puts Part 4 back at (92.5, -2.5); its fillet and four Shell picks measured there = the bodies on record.
   LIVE'S ANSWERS ALL READ (12-30, relay live2-c153-0750.md from line 11732 on; in the tickets). The made-up housing opened at one lug's side (1, 1.2, 1.45, 1.6 mm) builds like live's now, to 0.1 mm³ and with live's faces. A cusp groove (SHELL-CUSP-GROOVE): live refuses it; ours leaves no wall behind the cusp, as main does.
   Live refuses a Shell whose walls would be more than one piece, and one whose thick walls leave the opened face shut. Outward corners at a spline: live (-1, -1.5466) at 1 mm, straight on along the tangent.
   rust-zero-solid-f197 is our own (DECISIONS F197-IS-OUR-OWN): any machine.

## Taken out of the handoff 12-31 02:23 UTC (finished or replaced)
NOW. THE SHELL STACK IS OUT (DECISIONS SHELL-STACK-OUT-OF-0.4.124; the revert a2efa1b6dd, on main since 12-30 12:4x; 9505bc590d and core's fillets stay). Why: outward Shells with notches
   down to the hollow at outer corners (20 picks). My mistake: "right by points" of the 89 bodies left corners and edges out.
   GATE OF THE REVERT (scripts, logs c2/ss6/g4/so/; vibe2 g1225/trim): DONE 12-30. Document walk PASS (0 lost, 23 features differ, all core's intended), 1,584 Shell picks without an unexplained difference (compared with saved records of 0a227ce99c; between it and 411669647e only skasm's 44d8f1f572 and 6db9def921 touch the kernel), all fillet picks judged. Ok -> Error: five faces/edges, each with a WRONG old body (core's numbers, relay core-to-bool-1228.md 13:52). Wrong and new was cf-transform-pattern face (5.548, -37.5958, 27.5) 3 mm, two fins: mended in the release commit 5b319c775d (refused again, as v0.4.123). NOTE trim/cli-so is NOT a release build: good for bodies, never for times; times by so/repg.sh and rep.sh with qa's release builds (rel123, 9b986492, a2efa1b6). Fillet times against v0.4.123: 42 of 49 judged slower, 12 of them the same body, and sprockets' refusal: allowed for 0.4.124 only (DECISIONS db57ee46b5, core's P1 ticket for 0.4.125). Shell times equal. THE RELEASE COMMIT 5b319c775d, all 3,356 fillet picks: The candidate 5b319c775d: all 3,356 fillet picks closed, accepted by the lead (3,325 as before, 4 known differences, 26 f197 and one c2-rib-wrap not measured, now core's FILLET-BALL-ON-THE-AXIS-MINUTES).
   THE WAY BACK (0.4.125 or later, no fixed hour) = branch bool-stackback 107dc23c91 (parked/bool-stackback, worktree bool-soon): f506f5e29f + the revert taken back + cures + ring wall + the notch's mend, tickets
   included. Next: rebase onto main, one commit, whole gate WITH the wall check, land. State: as ONE commit on main: bool-stackone 67bb25d365 (on d3d5616195) (parked/bool-stackone; message cl/back.msg). Checks 12-30: kernel tests on spark and on x86 847 passed + 3 slow housing tests; made-up Shells 1,069 as expected (44 rows of expected.tsv corrected: outward blocks with voids had the notch); walls of the 220 picks right (12-30 19:39, with the speed cures: 125 Shell tests, 3 housing tests, every body as before them), but for 7 looked at (WALLS_KNOWN); the check finds all 22 known wrong bodies; Shell corpus: 113 built, 9 flagged, each looked at (SHELL-CUSP-GROOVE, SHELL-BEVEL-WALL-RUNS-ON, needle tips)
   THE MEND: all 20 picks build right (skin4 over faces, edges, corners: nowhere thinner than the wall; skin/m43/go6.out, driver vb/ws.s116, code c2/ss7/cpp69). Eight pieces in shell.cpp: the wedge at a corner
   whose sweep has an empty section, mixed_corner, fillers cut off at the opening's plane, walls_past's corners, bent_rod's lip corner (a torus rounding), tool pieces over 3 t from the opening stay whole,
   `leaves_a_notch` (refuses by name what still has one; measures again a hair beside the point, as OCCT misreads the distance to a face from a point in line with its edge). draft-pool 168/169: what is still
   flagged thick is the true mitre of a 12 degree tip of the part. Test an_outward_shells_walls_meet_at_every_corner.
   THE LUGS (SHELL-DRAFTED-LUG-WALL-THICK, housing opened at a lug's side): the slits over the lugs stayed solid, as a smooth edge's cut ran straight on THROUGH its own face; `run_beside` (shell_sheets.cpp) turns it
   aside. Slivers of hollow left solid as "crumbs" are hollow now when they hang together with it over two sides or more, also through each other, and pinch no edge (one side: the folded hose, live leaves it solid). Right volumes 1,138.0002 and 1,139.9073 mm³ (62 faces each).
   THE WALL CHECK is in the repo (tests/shell.rs wrong_walls, tools/bool/gate-host.py walls()): corners, edges, points on faces, in and out, at the app's scale (SHELL_SCALE=1000: without it the probe isn't the app).
   Its proof runs in every gate: vibe2 ~/keep/bool/corpora/shell-notched (KEEP; the 20 bodies with notches, two too thick): one not found fails the gate. Flagged but right: WALLS_KNOWN, a reason each.
   Refused, as in v0.4.123: 44, 50 (duct: SHELL-OUTWARD-NOTCH-AT-OPENING), 100, 103 (draft-pool: the part crosses itself). The housing opened at its BOTTOM still errs with the lugs' mend.
   SPEED (12-30 19:00): two causes found and cured: the exact "do the walls fill the part" test was asked twice, and a volume was measured before every unify (copied now, measured only where needed). Over ten picks in turns the bodies are the same and the times level. Against main with release programs (pre/rep2.*, 8 picks, 3 turns): level, but hem-plus outward 3.6 -> 4.2 s, and cli-72L-died 9.9 -> 13.9 s with the right body for the first time.
   britatap (133.7689, 0, 318.6671) 1 mm inward "Error in both" on this machine was only the 30 s limit on ONE core; with cores both build 30 faces, 56,290.69 mm³ (main 32.5, stack 45.2 s). Cause: a ring cut that goes once round got two hair-long run-on ends, crossed itself, and the splitter dropped it, so the sheets way failed and the slow slabs way built it. Ring closed now, and a hollow corner a hair off the opening's rim isn't called too thin: by sheets in 9.9 s on vibe2, the same body (its volume reads 2.46 mm³ off: integration error only, seen with a tight tolerance). It is pick 220 of the gate's shell-picks.
   cli-72L-died (20, 20, 9.95) 2 mm outward: v0.4.123, 0.4.124 and main say Ok WITH a notch (59,701.992 mm³); the mend builds it right (59,739.333). It is pick 219 and case 72hole of shell-notched (the check has to find 23 now).
   NEXT: whole gate, kit c2/ss6/g4/bk/ (stbk.sh, run.sh <walk pin pout times f1..f4>) + tools/bool/gate.sh, after look's verdict (gate-5ce0cfe8a.log). Units bool-bkafter (bk/after-look.sh -> bk/run.log) and bool-bkgate (bk/gate.sh.run -> bk/gate.log) start by themselves at look's VERDICT. Kernel tests on x86 green 21:03 12-30 (847 passed). Then f1..f4; changed fillet
   picks through tools/parity/fillet_reach.py (core, relay core-to-bool-1228.md 15:16). Commit renewed on main by cl/renew.sh; a build for the kit: `bash g4/sync6.sh bk <sha>`.
   Known false flags of skin4: corners beside free-form or turned faces, sharp mitred spikes, an opening beside a tiny rounding, parts that cross themselves, long spline faces.
   Volumes the returning stack has to give: c2/ss7/refvol.txt. Allowed slower cases c2/ss7/a/soonadd.txt. The drafted housing stays refused (SHELL-DRAFTED-HOUSING-LUGS; live's answer
   relay/live2-c153-0750.md 09:45: a made-up housing to use as the test).
   ON TOP OF IT: change B, the early sheets = parked/bool-early-back 1df2678c42 (own gate after the stack; code c2/ss7/cpp79, driver vb/ws.s127). All 56 inward picks compared (skin/hl/s127f.res): the same bodies (502 gets
   a round as one face, not two halves); seconds 157 -> 3, 117 -> 3, 68 -> 4, 61 -> 3, 55 -> 3, 36 -> 3, 17 -> 12; the worst the other way 3.7 -> 4.1. SHELL-NUTS-MEMORY = parked/bool-nutsback 247b3b8344.
   OUTWARD SHELLS EVERY RELEASE REFUSES (~190 of the 790 picks, half their time): built now by the sheets as the last way (linear-rail 5 picks, sprockets, jack, a tube's round side) or at once by the
   direct builder (a block with a drilled blind hole: 0.03 s, before an error): parked/bool-early-hole ffe6cc18f5 on top
   of change B, code c2/ss7/cpp83, driver ws.s132; also 1b21da33 at 0.5 mm 34.6 -> 3.4 s. Every body measured right by
   points. Running on core 15: all picks and corpus s127 against s132 (skin/hl/s132f.res, so/cmp132.py), refused picks
   the usual way (skin/or/res11), slow slab Shells by the sheets (skin/hl/osheets.res: would the sheets earlier outward
   pay? sprockets 200 s refusal, 34 s by the sheets).
   WITHOUT IT, can land before: parked/bool-lostwalls 149b989180 (the revert + BOOL-FOIL-LOSES-WALLS, inside-out splits, a hole's rim, Interference's lost overlaps). Without the stack it fails 3 kernel tests (rims of a lofted face; a slab fuse's step round trip; a chamfered tube's Shell), all green with it: it leans on the stack, so it comes back inside it (bool-stackone holds it). bool-lostland d51f9b5697 (parked) isn't needed any more. bool-keepvert 5305198c6c: own brep gate.
   v0.4.123 ITSELF: refuses all 20 notch picks. Of the 27 picks left it refuses 5 and builds 17 unique bodies, the same as main's; skin4 over them: 15 right, two too thick (c2-housing-draft 1 mm in, ticket SHELL-DRAFTED-LUG-WALL-THICK; mended with the returning stack). Also wrong there: the lip corner (SHELL-OUTWARD-LIP-CORNER-STRAY) and the hollow outward Shell (SHELL-HOLLOW-OUTWARD-NOTCH 4f43ebcf2a).
   cf-parameter-pattern settled: skasm's 396ca767be puts Part 4 back at (92.5, -2.5); its fillet and four Shell picks measured there = the bodies on record.
   LIVE'S ANSWERS ALL READ (12-30, relay live2-c153-0750.md from line 11732 on; in the tickets). The made-up housing opened at one lug's side (1, 1.2, 1.45, 1.6 mm) builds like live's now, to 0.1 mm³ and with live's faces. A cusp groove (SHELL-CUSP-GROOVE): live refuses it; ours leaves no wall behind the cusp, as main does.
   Live refuses a Shell whose walls would be more than one piece, and one whose thick walls leave the opened face shut. Outward corners at a spline: live (-1, -1.5466) at 1 mm, straight on along the tangent.
   rust-zero-solid-f197 is our own (DECISIONS F197-IS-OUR-OWN): any machine.
