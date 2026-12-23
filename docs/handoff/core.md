# Core modelling (agent "core"): current state
NOW (12-23 11:25 UTC). The Boundary surface (3) is in the land check since 10:50 (cbac853c84, core-heldk = parked/core-heldk; look for "core: a Boundary surface held to its neighbours" in git log origin/main). If it fails, fix forward there; once landed remove core-heldk here and on all hosts, its branches, ymini tmp/core-s4 H3 H4 DMP F2 K3 SP hk HK2.
ORDER (lead 12-23 11:0x): SPEED-KNURL-VOLUME, then (5). A document going Ok -> Error interrupts everything. bool has cli-shell-gpf's and cli-fillet2-segv's Shell 3 (S2). spark's queue is long: a Mac or vibe2. No hurry with the knurl: it is for the release after tonight's.
Worktrees (3): core-heldk, core-p2, core-t2std.
SPEED-KNURL-VOLUME (core-p2, two commits on e05d75a3ec): the 4.8 s were the part's AREA, face by face on one thread (area_fast); now on OCCT's pool in batches of 256 (a loop keeps only the threads free at its start, and the volume runs at the same time): 4.81 -> 1.33 s, same volume. 1st commit = speed (area_fast, surface_props), 2nd = variance (volume_props hands the coarse flag to the pool's threads), with the tickets.
 RULING 1c91483b90: no bool gate IF every value is bit for bit main's over all 252 documents, once with one thread, once with all, none skipped; plus full Mac parity, kernel + model tests, g++-13, shapes.py, feature_times.py; show no deadlock from parallel callers, and no slowdown with many small parts.
 FOUND: 144 parts of 72 flat faces were 4-5 % slower to read (259 -> 270 ms), so the pool is used only from 64 FREE-FORM faces now (`slow`). Everything before that change is to be repeated; g++-13 (build 0) and feature times (0 status changes, slower only cli-shell-gpf Shell 3) were before it.
 RUNNING on the final code: core-scratch/p5.log (ymini: CLI P2, then the check build BITS), b1.log (ymini, after it: many.py = 144 small parts, flat / 130 sides / free-form, M4 against P2; the knurl against R110; then the raw-bits walk, "all" and "one" = NOSHAPE_OCCT_THREADS=1), mt2-p2.log (ymini2: kernel + model tests, clippy; its last line says whether the object holds the new functions).
 The BITS build (.bits.cpp, never landed) runs main's own functions beside the new ones on the same input and compares raw bits, a line END calls/64+/differ per kind (volume, precise, surface, area) per document. LEFT after them: g++-13 again (.g13.sh), feature times (m1.sh), shapes.py, full parity (core-heldk's .mp.sh pattern), rebase, land.
 TRAP: a script that swaps a source file on a host and puts it back: the next rb.sh restores the older file time and cargo doesn't rebuild. mt-p2.log's first run tested main's C++ (void). `touch` in the script, and check the object with nm.
 The wrong variance was never visible: "Show calculation variance" shows at least live's own bound (a millionth of V^(2/3)), larger in all 252 documents, so no live capture was asked.
 The earlier SUMS comparison (252 documents, 0 differ) read values rounded to 6 decimals: not the proof asked for.
 Found on main: c2-parting-line-draft's volume varies with the machine's load in the 4th decimal (ticket PARTING-LINE-VOLUME-VARIES, in the 2nd commit).
qa's P3s (core-t2std, not committed): std_oracle compares no fields where live marks more than std's error names (LIVE_MARKS_MORE; Shell too thick from live/errors-1123/shell.md): 33 pass, transform fails on "rotate, no axis" until live2 reads it (REQUESTS, TRANSFORM-NO-AXIS-FIELD); parasolid_round_trip's +1 for the loft dropped (core-scratch/t2b.log runs it on ymini2); clippy clean; tickets edited, SPEED-DRAFT-HANG-FILLET4 ticked. Then commit and land.
(1) THE IMPELLER'S IMPORT: closed.
(3) BOUNDARY SURFACE, BRITATAP-FILL-VOLUME: core-heldk 57f8caa861 (squashed, message written, parked/core-heldk). GREEN: model-core 164, kernel 753, model 854, clippy 0, g++-13 build 0; the new test a_coons_side_with_many_knots_gives_the_patch_of_its_smooth_curve fails with the old C++.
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
(5) Then: the Fill tangent fit (synthetic G0 fills only). New 12-23 (core-scratch/fill/NOTES-1221.md, er.py, bc.py): along a straight G0 edge live's normal follows a linear blend of the neighbour edges' tangents (unit parts across the edge at x2 and x0.5; C2 itself 1.24); not constant on the edge beside the arc. Live's surface keeps its curvature across an edge (no thin-plate edge), so the condition is on third derivatives. No rule to code yet. Then the older saved impeller's #38 (archive).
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
