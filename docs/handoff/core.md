# Core modelling (agent "core"): current state
NOW (12-23 15:49 UTC).
ORDER (lead 12-23 14:37): 1) Fillet 8; 2) the Boundary blend's return (DECISIONS 56d09ae12a); 3) Transform's axis field; 4) Loft 3 of singularities; Fill's layout: one hour at most, then a ticket (done). Report only lands and blockers. A document going Ok -> Error interrupts everything.
Worktrees (4 until something lands): core-p2, core-boundary-back, core-kn8, core-tnoaxis.
QUEUED (vibe2), clean up as each lands (worktree, ~/agents/<name> on spark vibe2 ymini ymini2 with core-scratch/rmwt.sh, its parked branch):
  865cfb2f core-p2 (knurl volume, variance; also ymini tmp/core-s4 BITS P2 bits t4 shp/qP2 shp/qP2b; then write the PARTING-LINE finding below into its ticket) | bd591661 core-boundary-back (revert of the blend + patches.py; tell the lead) | f9bf0984 core-tnoaxis (Transform oracle, closes three tickets) | 339772c9 core-kn8 (Fillet 8).
(A) FILLET 8: DONE, queued. 156 -> 83 ms (v0.4.109 82); full Mac parity 0 differences, shapes of 252 documents 0 differences, crate tests, clippy, g++-13 green. feature_times' only SLOW is cli-shell-gpf Shell 3, the same on main without it = bool's P0 SHELL-GPF-SPEED-0111. After it lands also remove ymini tmp/core-s4 KB KN shp/KB shp/KN kndump.
(B) BLEND'S RETURN (branch core-blend2 in worktree core-boundary-back, on top of bd591661; parked/core-blend2, WIP commits). op_coons_held takes old_blend (kernel coons_surface_held_old), set where the studio has legacy_revolve_edge_directions (surfaces.rs). PROVEN: with the older rule every patch, the pipe's sheet too (4444.692436983 mm2), equals v0.4.110's code to the last printed digit; the new one matches live2's boundary-blend-two pair within 0.05 mm2 where both rims are held. Tests: kernel surfacing (the_old_coons_blend..., coons_patches_between_two_half_cylinders...), model features_b a_held_boundary..., T2 ops parity pipe_boundary_surfaces_follow_the_studios_rule. Crate tests 165 + 759 + 857, clippy, g++-13 green before the last commits.
  patches.py (v0.4.110 against it, 123 documents, 158 patches, boundarySurface,fill,loft): the pipe is fine in both saves; ONE document WORSE, both saves: singularities' Boundary surface (live 964.14, v0.4.110 962.75): 958.98 with the new blend on the old Loft 3, 976.45 with (C) as a cubic fit, 986.28 with (C) as an exact surface. NOT LANDABLE like this: the ruling allows 0.5 % there.
  CAUSE NOT KNOWN. The cubic fit was my first explanation and is wrong: the exact surface is worse. On the same formula the harness (core-scratch/syn/sing/ex, `../../d c0 o.out`) gives 962.13, on live's Loft 3 963.50 (ma), so the document hands op_coons_held something else than the harness: compare the side edges after Split 1 (poles, knots, direction), by_arc_length, first_span, the supports, the free side.
  NEXT STEP, started 15:4x: .dd.sh on ymini dumps the document's own inputs (new NOSHAPE_DUMP_OPS in op_coons_held, dev CLI) to ymini tmp/core-s4/sd/coons_held-N.brep + .txt, the format `d` reads (rename to c0.brep / c0.txt); run `d` on them and on syn/sing/ex and compare side by side.
  If it can't be cleared quickly: land the blend without (C) (958.98, 0.54 % off: tell the lead the figure, the ruling says 0.5 %) and keep (C) parked.
(C) LOFT 3 = LOFT-CURVATURE-TO-POINT (old ticket, no new one filed), same branch, its own commit. Live's rule read off its own face (core-scratch/l3, g.py is the formula): 3471.03 -> 3477.8 mm2 (live 3480.95), largest gap 0.44 -> 0.06 mm; built as a quintic B-spline (smooth_surface in loft_guided.cpp); the loft test passes.
  LEFT after the cause: squash to two commits (blend with tests, TESTS.md, tickets; loft: message in core-scratch/blend2/loftmsg), rebase once bd591661 is on main, crate tests + clippy + g++-13 again (blend2/.mt.sh, .g13.sh), .fl.sh (the finished tests with the pipe T2: queued on ymini2 at 15:21, not read yet), full Mac parity (.ab.sh pattern in core-kn8), shapes.py and feature_times.py over all documents (core-scratch/kn-st.sh pattern), land. Runner scripts: core-scratch/blend2 (also untracked in the worktree).
(D) PARTING-LINE-VOLUME-VARIES: only Rib 2's second body: 2 of 42 walks differ by under 0.0003 mm3; 30 of 30 the same with NOSHAPE_BOP_PARALLEL=0, so probably OCCT's parallel Boolean, not proven.
(E) VARIANCE-64-FACES: live2 has answered (relay 14:3x); then a test against live's bound.
(F) FILL: PARKED (parked/core-fillg0), ticket FILL-G0-LAYOUT has what is known; notes core-scratch/fill/NOTES-1221.md, scripts fill/uv.
(G) NEXT after these: IMPELLER-38-OLDER-SAVE, BRITATAP-FILL-VOLUME, BOUNDARY-HELD-FREE-RIM, BOUNDARY-BACKWARD-SIDE (the last two are filed in (B)'s commit).
TRAP: a script that swaps a source file on a host and puts it back: the next rb.sh restores the older file time and cargo doesn't rebuild. `touch` in the script, and check the object with nm.
(1) THE IMPELLER'S IMPORT: closed.
(3) BOUNDARY SURFACE: LANDED fba3c3da7f; kept below for the follow-up. BRITATAP-FILL-VOLUME: core-heldk 57f8caa861 (squashed, message written, parked/core-heldk). GREEN: model-core 164, kernel 753, model 854, clippy 0, g++-13 build 0; the new test a_coons_side_with_many_knots_gives_the_patch_of_its_smooth_curve fails with the old C++.
 Timings (R109 against H3, 252 documents): no Boundary surface slower (the impeller's known ones; cli-suppress-segv's Shell 2 453-578 / 450-685 ms, a Shell, ranges overlap). Shapes against F2: 0 lost, 28 features differ, all at or after a held Boundary surface. Full parity against F2: 2 lines differ (singularities #13, impeller #47).
 Areas in mm2, before -> after (live): bridging 17551.67 -> 17558.09 (17559.14); manualblend's patch 2462.64 -> 2435.49 (live's mesh 2434.3); britatap Top 25619.91 -> 25621.33 (25621.04), Bottom 27628.16 -> 27630.36 (27634.64); pipe Top 3690.79 -> 3687.39 (3686.71), Bottom 4303.19 -> 4301.97 (4303.46, but its largest gap 0.36 -> 0.12 mm), pipe's solid 27291.5 -> 27301.5 mm3 (27337.4).
 singularities' #13: the patch 962.75 -> 958.98 (live 964.14) in our document, whose Loft 3 is 9.9 mm2 short; on LIVE's Loft 3 (syn/sing/gen.cpp) the old code gives 968.59, the new 963.50. Explained.
 Further from live: britatap's solid at #20 650973.6 -> 650640.9 mm3 (live 651686.2; 0.11 -> 0.16 % short), from the Bottom's known gap; say so in the ticket and the report.
 OPEN 1, ANSWERED for landing: the tail fin's patch (c2-surf-intro-boundary / fill / mutualtrim / ruled #11) 382.79 -> 383.13 mm2, live 381.36. Not arc length (that side already runs by its own parameter; by arc length 383.40), not the curvature term (no side is held in curvature). The old code lost the side's magnitude there (382.79 for every magnitude from 0.2 to 5: pinned to the end curves' derivatives it cancels out), the new one follows it as live's surfaces do (0.3 381.14, 0.5 381.58, 1 383.13, 2 389.04). What is left (0.46 %, was 0.37 %) belongs to the follow-up rule for D. All 12 features match live within parity's tolerance before and after. Reproduce: syn/d and syn/old/d on core-scratch/bsurf/dmp/intro-boundary/c0.
 OPEN 2, ANSWERED: the impeller has no Boundary surface; its #47 is 184 / 447 faces / edges without stage 2 and 182 / 445 with it.
 LEFT: BRITATAP-FILL-VOLUME in docs/TICKETS.md (stays open; the new numbers, the solid 0.16 % short, follow-up = live's rule for D), rebase, land.
 Largest gap to live's surface in mm, main -> now: bridging 0.33 -> 0.08, britatap Top 0.31 -> 0.22, Bottom 1.40 -> 1.52 (rms 0.49 -> 0.46), pipe Top 0.26 -> 0.03, pipe Bottom 0.36 -> 0.12. BRITATAP-FILL-VOLUME stays open. ./d is built by syn/db.sh, the old code's by syn/old/db.sh; syn/sv.py = signed volume between our patch and live's.
 FOLLOW-UP, live's rule for the cross derivative D of a held side (D = plain Coons D + X), checked to 1e-6 on live's own surface poles: X is a spline in the space live's surface has along the side (shared with the opposite side: degree at least 5, knots by halving spans); its end poles are 0, the next ones lie along the support's normal at the corner with (D.N)' = 0 there; D.N = 0 exactly at the Greville points g_2 .. g_(n-3). OPEN: X's part along the tangent plane. Halving level by level with the least pole change fits all 5 sides to 0.001 - 0.016 (of about 13), but only with the coarsest level's solution left free; that one is NOT least poles / L2 / 1st - 3rd derivative of X or D, poles along the normals, a cubic Hermite, or degree raising from 3.
 With poles along the normals at the last level only (an approximation, no free number) D's largest error against today's pointwise rule: britatap Top side 2 1.99 -> 0.80, Bottom side 3 1.74 -> 0.73, side 2 1.19 -> 0.82, bridging 1.56 -> 1.58 and 2.74 -> 1.91. It needs a rule for the knots. Not in C++ yet; surfaces not compared.
 With live's own Top as support (exact poles) britatap's Bottom goes 1.52 -> 0.80 mm (rms 0.46 -> 0.26): about half of its gap comes from our Top. The pipe's Top comes only as an approximated STEP: its Bottom got worse on it (0.12 -> 0.25), so nothing follows for the pipe. Pipe Top side 0 has the wrong corner slope (7.9248, live 7.6654 = by arc length).
 Scripts in /root/core-scratch/syn: ex.py (exact data), gd.py gf.py (levels), gn.py (the table above), bots.sh (live's Top as support), kn.py (live's knots); notes at the end of bsurf/NOTE.txt.
(4) SEAM TEST for 6a72fab1b7: dropped 12-23. It ran on spark and fails with the fix and with it undone alike ("a tool's side off a face of its edge"): the made-up part doesn't show the case. Britatap's Fillet 1 in parity covers it.
(4b) FILLET-FAIL-SPEED-43 is ticked.
(5) Fill: above. Then the older saved impeller's #38 (archive).
g++-13 on vibe2: nice -n 19, 4 jobs (core-scratch/bsg13.sh has it).

HOSTS (12-22): spark takes all crate tests (NOSHAPE_RB_HOST=spark; a worktree's first copy there takes ~6 min); vibex9 is gone, g++-13 runs on vibe2. Private documents never go to spark.
Kernel/brep/C++: bool's gate + g++-13 (vibe2). RULING f1bedcbd58: model-core-only changes need NO bool gate: full Mac
parity (190 docs) with 0 differences outside the target + model-core --lib + model --test all.
RULING 096f115deb: kernel changes confined to the chamfer/fillet builders (features.cpp + FFI) land on full parity +
kernel/model tests + g++-13 (no bool gate); build.cpp, boolean.cpp, shell code, brep still gate.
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
