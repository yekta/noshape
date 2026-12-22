# Core modelling (agent "core"): current state
NOW (12-22 02:26 UTC): ORDER (lead 12-22 02:19): (1) land the B-spline span fix, conditions below; (2) FIL38 S2; (3) the 0.22 mm3 in the loft's untouched faces (measure again with asymvol/gx first), then the Fill tangent fit.
(1) CORE-VOL (worktree core-vol, main + one commit 63d2a7bfbc, pushed parked/core-vol). TWO REAL REGRESSIONS found at 02:22 and corrected, correction not yet tested on a host: the 4-point shortcut on boundary pieces misread whole curved edges (kernel tests bool_patterns::precise_parts_fused_with_a_far_tolerant_pin 0.5 % too large, features::a_flanges_end_is_deleted_onto_the_housing_below_it 96644.36 for 96645.148; both pass with NOSHAPE_OLDVOL=1). Boundaries take 8 points again (4 only where nothing counts), `inner` 4 only on short spans of polynomial cubics. The first T1 failure was its sheet, too rough for 4 points a span: heights now 0.003 mm, band 1e-6.
  SPEED, OPEN: old -> new over 109 bodies locally (noisy) 27.5 -> 23.9 s, but two bodies got slower by evaluations: cf-setback-fillet1 +26 %, projected-curve-enclose1 +36 % (asymvol/ab3.txt). The lead's condition is "not slower": look at them with ymini's timing before landing.
  UNCOMMITTED in core-vol, never to land: `tmp_old()` in common.cpp (env NOSHAPE_OLDVOL = the old integrator) and the NOSHAPE_VOLDUMP print in ops/tests/parity.rs; untracked .ab/ .m1.sh .v1.sh .v2.sh .g13.sh. Drop them all (git checkout the two files) before land.sh.
  RUNNING on the corrected code: .v2.sh ymini2 (kernel all, clippy, release parity new then old from one binary; asymvol/v2.log, host tmp/core-vol/{psc,old}{0,1,2}.log); .m1.sh ymini (T1 new and old, timing of 56 files under the tlock, model all; asymvol/m1.log). bool's gate: my queued run WITHDRAWN (old sha); start it once the kernel tests pass: systemd-run --unit=bool-gate-corevol ... /root/bool-scratch/gate-v4.sh core-vol <sha> corevol. g++-13 was green before the correction: run again.
  TO DO: compare psc with old (pscmp.py): no match -> miss; count from the "VOL|doc|feature|part|live vol|ours vol|live area|ours area" lines how many volumes move closer to live and how many further (clearly more further: stop, tell the lead); time not slower; then land, remove the worktree and its copies on ymini, ymini2, vibe2.
(2) FIL38 S2: NO CODE YET this round. Live's layout at the corner is now worked out and differs from the old plan: see "FIL38 S2" below; parked/core-fil38 2740bec34a is unchanged.
(1b) A REAL BUG found on the way, fix NOT LANDED, NOT YET TESTED on a host: a trimmed B-spline face wasn't split at simple knots (a cubic is C2 there), up to 7e-5 off (sweeps, fills and lofts of many spans). Worktree core-vol, branch parked/core-vol e25ba80b48 (common.cpp, a T1 in kernel tests/core.rs, the corrected Fillet 1 T1 comment). Local old/new over 71 bodies: exact now, 15951 -> 12377 ms (noisy). It moves one body off live's number: loft height-60 Part 41, live 7697.2022, old 7697.2238, new 7696.8128 (the old code with 10x finer steps also gives 7696.813): tell the lead. The new T1 was running on ymini at 02:11 (/root/core-scratch/asymvol/rb1.log). LEFT: that T1 green, and red with main's common.cpp; .v2.sh (kernel + model tests, clippy, full parity on ymini2; copy in asymvol/); g++-13 on vibe2 (bsg13.sh); mass-properties time before/after in RELEASE on one Mac under the tlock; the gate before queuing (shared kernel code). Remove .v1.sh .v2.sh before land.sh. Notes: asymvol/NOTES.md, tools gx/gz/ab.sh there.
(2) FIL38 S2: worktree core-fil38, parked/core-fil38 2740bec34a. The saved-#37-body test runs (fil38_direct, .d38.sh, 48 s): with today's tools blend_direct declines, "a tool's side off a face of its edge" (tool of edge 82, 0.0135 mm off the transition face). The four rounds are NOT coded. Next: tools with deep = 0 whose sides lie on the walls, corner balls c01 / c12 by ball_touching on natural() supports; the direct build needs the whole chain, so the tip and the step's corners too. /root/core-scratch/fil38/S2-NOTES.md (last section).
NOW (12-21 09:03 UTC): FILL FACES (lead 12-21: next; live2 USER-FLOW-3 model diffs go first when relayed: Loft/Extrude New->Add on their own, Split's part renaming, Shell on the split face that live fails and ours should build). Worktree core-fill2 (origin/main, no changes yet). Target = TICKETS FILL-SHAPE-AREA (5 Fill features) via live's plate (Fill (a), live/core/fill-algo-1210). New probe /root/core-scratch/fill/eg/ (eg.py energy gradient per pole on live's poles, solve.py thin-plate solve in live's own knot space with live's boundary uv (core-scratch/fill/<case>_buv.npy), wfit.py energy-weight fit): case D poles fully inside the trim have thin-plate gradient 4e-5 vs 2.4e-3 straddling, outside rings 1-2 ~1e-5 (energy spans the region outside the trim too); but the exact solve with live's uv is off D 0.34 / C2 2.8 / E 5.3 mm inside, and no mix of uu/uv/vv/u/v/0 energies nulls live's free-pole gradients (min sv 5e-2): live's poles look like a FIT of a plate solved elsewhere (knots: uniform grid refined by halving, D cut from a bigger grid by a mult-3 knot 0.6 mm from its end). Next: compare surfaces, not poles: solve a fine continuous thin plate (FD or dense B-spline) on a domain bigger than the trim with live's boundary uv and natural BCs at the outer edge, vary the outer domain, then the uv rule (|Su| 0.82..1.53).
NOW (12-21 08:58 UTC): MIRROR CHECK DONE: live2 USER-FLOW-2 s7 already right on ours (Feature mirror, Reapply off, second notch x -40..-30); test landed 7280d5901a; core-mir removed. TRUNK-HANGER "1.5" PARKED (lead time box 12-21 08:42 +2 h): branch parked/core-th (origin; top 2155484c61 on 1b9cfe6ddf, debug prints TMPT/TMPD/TMPP/TMPS and knobs TMPDEEP/TMPLIFT still in: strip before landing). Scripts /root/tmp/core/th-scripts (.th.sh plain parity, .thd7.sh debug parity on ymini2 with TMPDEEP=0 TMPLIFT=0; logs were ymini2 ~/noshape-host/tmp/core-th). Still ERROR (63/73), but the 58-tool run-on direct build now passes 4 declines in turn: (1) edge 20 (tool 5) side 54 um off extruded face 6 -> 3.5 um: past a junction's tilted section the interior stations are re-spread between where the balls clear both junction sections (live SaCCB runs between the same two cross-sections; tilting was dropped); (2) blend_direct strip edges on an approximate face (slack>0): cut_of failing no longer fatal; a stretch with no curve retried on its part within 2e-4*size+10*slack (a tight threshold for all stretches broke 6 earlier run-on builds: 0.2 um gaps); (3) a lengthened blend-blend section with no / short curve on a blend: curve_by_feet (gap 1e-3*size) (GeomProjLib returned [-0.0005,1.014] for [-0.026,1.014] -> Geom_TrimmedCurve threw). Earlier fillets keep 6/6 run-on direct builds. STOPS AT: "a blend piece with no point inside", +y three-picks corner (-27.5, 3.75, 9.584): blend 31 (tool 12 = edge 34 groove round, live SaCSC) gets two dangling cuts from tool 11's two blends 27/28 (tool 11 = edge 78, fading at the apex (-32.78, 5.64, 2.5), "rolls on" at the corner end): cut 0 ends at live's RaCR/RaCd vertex (-27.485, 2.820, 9.604), cut 1 folds back to (-27.405, 3.054, 9.712) where live's RaCR goes on to (-26.429, 3.748, 9.59). Live: RaCG (edge 78's round) touches only the base faces SaCaD/SaCeD and does NOT roll on; SaCSC rolls onto them (steps RaCd 0.17 mm, RaCh 0.10 mm) and ends on one cross-section RaCR. Next if resumed: no roll-on for edge 78's end there (the fading tool ends at the corner, cut by tool 12), then tool 12's steps onto the base faces; then the -y side (not exact mirror, live index). No parity/clippy run on parked/core-th beyond model-core clippy at the first stage; C++ needs g++-13 + full parity (096f115deb). NEXT: Fill faces, singularities Loft 3, wrap-text Wrap 1.
FIL38 PARKED STATE (12-21): branch core-fil38b (local, in core-pbase's repo; worktree core-ex31b removed, ymini2 dirs removed), base b3f445b50e, top c2a8aed8e8; patches /root/tmp/core/fil38-park2/ (5), scripts /root/tmp/core/ex31b-scripts (.p29.sh impeller-only parity with NOSHAPE_BLEND_DEBUG, .q38.sh / .q38t.sh face check: NOSHAPE_PARITY_SAVE + release CLI feature_rollback + query_entities created_by #38; .q38t.sh also dumps each round tool's faces with the debug patch /root/tmp/core/fil38-tooldump-dbg.patch). Impeller #38 at c2a8aed8e8: 97/258/162 (live 76/224/149), volume 120224.9 (live 119822.4), #29 unchanged 39/105/67, #43 ERROR Failed to fillet selections, #46 ERROR non-manifold, #38 6014 ms vs live 319 (19x), impeller 16.2 s vs main 4.3 s. S1 DONE on the branch: concave prism rounds meeting at a corner (prism_of / prism_corner) run on past the three-face ball and are cut at the plane halfway; past a mitre cut half_space AND the air side of the other round's plane wall (e8e9e8c8b5, removed the 9.69/6.35 planes); the tube round a REAL CYLINDER since c2a8aed8e8 (sections and the junction ball's contacts projected square to the axis; before it was an extrusion surface 0.3 um off, the earlier 'cylinder' claim was wrong): 287.03 vs live 286.28, y round 63.97 = live, edge-1 round 31.99 vs live 31.61. Main-only parity of S1: identical (nothing on main uses it). LEFT (S3 list): two mitre slivers per side at (-39.8, +-34, -8): plane 0.15 mm2 (the y round's bisector cut face) + cyl r42.5 0.29 mm2 (edge 1's tool 0.2 mm past x -40): the two rounds' profiles differ, a plain mitre leaves a gap. S2 PLAN (not started): live's one OTHER round 540.48 (box x 0.14..125.55, y 0.39..33.54) rolls along the loft side (edge 57), across the seam of the loft side and the transition face (edge 69) to x 0.14, and on round the convex tip (edge 67) to y 0.39; then SPLINE 9.44 (x -0.36..1.58, y 20.05..23.05) + OTHER 9.31 (x -0.36..2.61) hand over to the tube cylinder. Ours (tool dump): 57's loft stops at the crease ball (contact x 1.71, run-on to 1.065 of 57 on its extended supports); 69's tool is a revolved fan (sphere 11.18 visible) + crease loft (16.49) whose caps and wall side show (planes 5.04 / 1.14 / 0.02, bspline 6.91) and whose cap splits 57's round (6.94 = the rest of 57's 514.08 blend face); the tip is separate faces (88.35, 49.10, 1.93, 1.61, 0.14). Fix: ONE loft for 57+69 whose ball switches support at the seam (the support-run 'breaks' machinery, but lofted as one tool, not one tool per run), its end handed to the tube's junction by two small patches, the tip in the same face (S3). MISSING #37 TUBE SPLIT: live's Move face 2 keeps the tube as extruded pieces (seam y +-21.19, z -9.35); ours one cylinder (F20 7141.684), so live's EXTRUDED 4.50 + SPLINE 0.12/0.10 per side (3 of its 9 round faces per side) can't appear on ours without a Move face change. S4: speed 6 s -> 0.3 s (fan/crease/mitre Booleans, the per-round fuse fallback).
Kernel/brep/C++: bool's gate + g++-13 vibex9. RULING f1bedcbd58: model-core-only changes need NO bool gate: full Mac
parity (190 docs) with 0 differences outside the target + model-core --lib + model --test all.
RULING 096f115deb: kernel changes confined to the chamfer/fillet builders (features.cpp + FFI) land on full parity +
kernel/model tests + g++-13 (no bool gate); build.cpp, boolean.cpp, shell code, brep still gate.
## FIL38 S2: live's corner layout (12-22 02:20; full notes /root/core-scratch/fil38/S2-NOTES.md, last two sections)
Per side, mm, +y; f14 plane z -4, f20 tube, f18 transition, f12 loft wall, e76 = f18/f12, a RIDGE. Our own supports give live's balls: c01 (-0.3581, 23.0489) exact, c12 (0.1346, 23.8070) against live (0.1375, 23.8223) (run/p2.cpp).
1. Tube cylinder 286.28, ending on a curve on it: apex (-0.358,23.049,-4), mid (-0.069,20.258,-5.899), (0,21.10,-9.28).
2. Patch 9.4387 from that curve to round 3's first arc, tangent to both (formula in the notes); its cap 0.102 down to f18; 0.1204 of f18 is all that is left of it.
3. Round 3, 9.310: ball on f18 carried on, c01 -> c12; its lower edge lies on f12 CARRIED ON past e76.
4. Round 4: ball on f12 carried on, from the bisector plane at c12; its edge there is its ordinary contact line. f12's own face grows past e76.
Not coded, thought out only: give f12 a surface carried on past e76 (same geometry on the old range), then build these faces directly. blend_direct accepts a tool with sides on several walls (its rim check only wants both faces of the rim edge), but its part faces can't grow. Open: whether the tube-to-loft stretch can be built on its own with planar ends and the rest fused to it, or the whole chain has to be direct.
Loop: .d38.sh (ymini2, 48 s); local C++ probes on run/s37.brep take seconds.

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
