# Core modelling (agent "core"): current state
NOW (12-22 06:53 UTC): ORDER (lead 05:58): (0) land the EYE BOLT (P1; target on main and green by about 13:00), (0b) the T2 sweep as one ticket, (1) CORE-VOL when bool's gate is in, (2) FIL38 S2, then the 0.22 mm3 in the loft's untouched faces, then the Fill tangent fit. Lead 06:53: don't message bool (it cancels its compaction).
(0) EYE BOLT DIN 444: worktree core-eye, branch parked/core-eye (9e713714c5, three WIP commits, base f907766d93's main). What was wrong: data with the eye's outer and hole diameters swapped; and our Fillet (coaxial_round), below.
- Bolt (fasteners.fs `eyeBolt`): last full run (spark 06:31): 18 of 20 size x Type valid, areas of M5, M16, M36 as live, M30 B 12 faces / 18855.9085 (live 14 / 18855.5849; live's two rounds over the flats are cut in two where the flat touches the shank, ours clears it by 1 um; the test says so). M24 A and M30 A failed ("Failed to fillet selections") since the eye is a plate cut to the ball.
- Fillet (blend_section.rs), changed after that run and COMPILED ONLY WITHOUT THE LAST PART: a rim in arcs is followed by its whole circle (`rim` in coaxial_round), and the picked circle itself may be in arcs (`whole_circles`: the ball's seam and the shaft's don't line up). I expect M24 A / M30 A to be one of these two; NOT CONFIRMED.
- T1 `a_round_into_a_ball_with_flats_rolls_over_their_edges` (model tests features_c): seam X gave 14.52586 mm3 against 14.5258 worked out without the kernel (eye/closing.py); the seam Y case (neck in arcs) has not passed yet.
- Saved documents: the plate's sketch has its old curves, so sides, hole and shank keep their old names; `eye_aliases` (standard/mod.rs) leads the rim, box sides, underside and shank end to the faces now there. Test `connectors_saved_on_the_old_eye_bolt_still_resolve` (test-data/eye-bolt-m20-connectors.json, the connectors main's M20 offered; full dump eye/old-dump.out) HAS NOT RUN WITH THIS DATA: look at what it lists as lost (vertices of the box's corners are the likely ones on the small sizes). Trap: after any `.eye.sh old` run touch fasteners.fs, mod.rs and din.json, or cargo keeps the old table (06:41's run failed so).
- RUNNING, read first: spark `.eye3.sh` -> /root/core-scratch/eye/eye11.out (waits for spark's one slot; has the current code); ymini2 `.p2.sh` -> eye/p2.out (model-core --lib 163/0, model 846/1 = the T1's seam Y before `whole_circles`; full parity; then main's fillet code on five documents). vibe2 `.eyev.sh` on the current code (unit core-eyev, own target ~/tmp/core/teye) -> eye/eyev2.out.
- Parity so far (code before the rim change, eye/par/): no fillet or solid result changed. Two documents are worse than on 19be3fe94, in SKETCH solving: c2-config-parts-sprockets 24 -> 16 of 24, c2-housing-draft 22 -> 21 of 22 (also sketch messages in learning-center-ivan, -devon, cf-lighten). Suspects 5ca7e1920e, 4a0630e3c5, 4c65e9c2b7 (skasm); p2's last step ("base", ~/noshape-host/tmp/core-eye/base.log) tells whether main has it without my change. Reported to the lead, not confirmed.
- LEFT TO LAND: all 20 green; no old connector lost; take out `eye_dump`, the EYE and PART prints and the per-face print; T2 standard_content_parts_regenerate_with_mate_connectors; clippy; ymini2 `.p2.sh` again on the final code (0 differences to main outside the target); one commit, rebase, land.sh (no C++ touched: no gate, no g++-13); tick qa's row in docs/TICKETS.md; remove the worktree, its copies on spark, vibe2 (also ~/tmp/core/teye) and ymini2 (agents/core-eye, tmp/core-eye).
(0b) SWEEP: `standard_content_every_size_builds` NEVER RUN: `.sw.sh` on spark prints PART lines (box, volume, faces); compare with eye/livegeom.json (305 live parts, made by eye/lg.py). Data check done (eye/audit2.py): 138 of 333 components have a live table that matches by size, none with swapped columns; 195 not checked. Known: end chamfer of ISO 4014, 4017, 1207, 7045, 14583, DIN 316 at 4.773 mm, live 4.9175 (d - 1.0825 P): P3.
(1) CORE-VOL (B-spline span fix): code final, commit 064c345cc2 = parked/core-vol, worktree core-vol; the knot split alone. CLEAN: kernel 730/0, clippy, g++-13, full parity new against old (no match lost or gained; volumes 6 documents closer to live by up to 1.1e-4, 6 further by up to 4e-6), regeneration unchanged at 52.2 s. LEFT: (a) bool's gate, on spark since 05:32 (both sides there, without the Shell corpus), /root/bool-scratch/gate-corevol-spark.out; bool reports the verdict. Volume differences on cubic B-splines: prove them exact (old integrator refined 8x, asymvol/gxb), then ask bool to re-record. (b) ymini, unit core-vol-tm2, log /root/core-scratch/asymvol/tm2.log, ends in ALL-DONE (still empty at 05:51): timing of 109 bodies (no document 20 % and 0.1 s slower) and the model tests on the final code. (c) then remove .ab/ and the untracked dot scripts, rebase, land.sh, remove the worktree and its copies (ymini and ymini2 agents/core-vol + tmp/core-vol, vibe2 ~/agents/core-vol). Tell the lead loft height-60 Part 41 moves as agreed.
(2) FIL38 S2: #38 GOES THE NEW WAY (685d9541e9 = parked/core-fil38, worktree core-fil38, WIP). `concave_run_blend` (blend_section.rs, called in detail.rs before the concave balls) finds the run in the picks, `k::concave_run` (concave_run.cpp) builds it, rolling balls take the rest. On the saved #37 body: 59 -> 76 faces, valid, 119823.958 mm3 (live 76, 119822.381; main: ERROR "Unfilleted edge overlapped"). g++-13 builds it.
- Ours adds 17 faces, live 13: the 4 extra are slivers at the flange step's outer corners (each side a cylinder strip 0.2857 mm2, a plane 0.1469 mm2, at (-39.7, +-33.9, -8.4)). That's next. Edges / vertices shown 193 / 118, live 224 / 149: #37 is short already (59/148/90, live 63/185/123).
- RUNNING: ymini2 `.i38.sh` -> /root/core-scratch/fil38/i38.out (the whole impeller, #42-#47 not to get worse; main's lines in eye/par/new.log).
- THEN: check that the rounds hit no other face; full parity, clippy, g++-13; no bool gate (096f115deb). Take out TMP_RUN_ONLY, TMPDBG, TMPDBG_BREP, tests fil38_run / _direct / _feature. S4 speed after (live 319 ms).
- Loop: `.f38.sh` on vibe2 (own target ~/tmp/core/t38, 5-9 min), touch every changed file before it; local t/ex.sh + t5 (15 s). Notes with live's corner layout: /root/core-scratch/fil38/S2-NOTES.md, last section first.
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
