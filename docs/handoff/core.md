# Core modelling (agent "core"): current state
NOW (12-22 05:52 UTC): ORDER (lead 05:36): (0) P1 EYE BOLT DIN 444 (qa EYE-BOLT-DIN444-NOT-GENERATED) first: green by about 13:00 for the 17:00 cut; then (1) CORE-VOL, (2) FIL38 S2, then the 0.22 mm3 in the loft's untouched faces (measure with asymvol/gxb), then the Fill tangent fit.
(0) EYE BOLT: worktree core-eye, branch parked/core-eye (0bf0606ee2, one WIP commit on 71a9b19916).
- CAUSE: the non-manifold check is right, our shape was wrong. The data had the eye's outer and hole diameters swapped, so at M5-M16 the "eye" was a box exactly as wide as the shank, touching it along lines; M20-M36 built, just as wrong.
- FIX 1, the part as live's (fasteners.fs `eyeBolt`, `splitThread` shared with the askew bolt; din.json from live's main table, Type A / B / C widths, end chamfer; `mc` = live's connector height, mod.rs head 7). Live's data: /root/onshape-research/live/dom/skb-sc-comp/DIN_Bolts_screws_Eye_bolts_Eye_bolt_DIN_444.json, dom/skb-sc-geom/Eye_bolt_DIN_444_{M5,M16,M30,M36,connectors}.json (the old M6 file has a wrong width).
- FIX 2, a bug of our Fillet that users' parts can hit too (blend_section.rs `coaxial_round`): a round round a whole circle looked at one point of its touch circle only, so its torus ran out over a flat cut into the ball and left a bump. Now `strip_runs` finds the edges in the way and `over_edge_tools` builds torus sectors plus a loft of balls rolling over the edge. If that fails: `Coaxial::OverEdge`, OCCT's round, no rolling balls after it. Convex rounds and edges in the way on both faces still take OCCT's.
- RESULT (spark, 12-22 05:50): 19 of 20 size x Type combinations valid with the right box; M5 9 faces, M16 and M36 12 faces as live, areas 734.1897 / 6260.6114 / 29080.8952 (live .1897 / .6115 / .8946). M30 B FAILED: its flats are exactly tangent to the shank (live: 14 faces, 18855.585). The commit moves its flats 1 um out (0.05 um was under the kernel's tolerance): NOT RUN YET; expect 12 faces, so the test's 14 for M30 B may have to say why.
- TO DO: run the test (`cp /root/core-scratch/eye/eye.sh .eye.sh`, `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh bash .eye.sh`, 30-60 s); take the per-face print and the "EYE" prints out of `eye_bolts_din_444_as_live`; its connector check and M30 row have not been seen passing alone; the T2 sweep `standard_content_every_size_builds` (every size of every component, never run: list what else fails) and T2 `standard_content_parts_regenerate_with_mate_connectors`; a direct T1 for the Fillet bug in crates/model; clippy; f1bedcbd58 (model-core only, no C++ touched, so no bool gate and no g++-13): full Mac parity with 0 other differences, model-core --lib, model --test all; land; tick qa's row.
- SEEN BESIDE IT, not done: the end chamfer of ISO 4014, 4017, 1207, 7045, 14583 and DIN 316 (M6 looked at) ends at 4.773 mm, live 4.9175 (d - 1.0825 P). P3 ticket.
(1) CORE-VOL (B-spline span fix): code final, commit 064c345cc2 = parked/core-vol, worktree core-vol; the knot split alone. CLEAN: kernel 730/0, clippy, g++-13, full parity new against old (no match lost or gained; volumes 6 documents closer to live by up to 1.1e-4, 6 further by up to 4e-6), regeneration unchanged at 52.2 s. LEFT: (a) bool's gate, on spark since 05:32 (both sides there, without the Shell corpus), /root/bool-scratch/gate-corevol-spark.out; bool reports the verdict. Volume differences on cubic B-splines: prove them exact (old integrator refined 8x, asymvol/gxb), then ask bool to re-record. (b) ymini, unit core-vol-tm2, log /root/core-scratch/asymvol/tm2.log, ends in ALL-DONE (still empty at 05:51): timing of 109 bodies (no document 20 % and 0.1 s slower) and the model tests on the final code. (c) then remove .ab/ and the untracked dot scripts, rebase, land.sh, remove the worktree and its copies (ymini and ymini2 agents/core-vol + tmp/core-vol, vibe2 ~/agents/core-vol). Tell the lead loft height-60 Part 41 moves as agreed.
(2) FIL38 S2: THE CORNER IS BUILT in one call without a Boolean (crates/kernel/cpp/concave_run.cpp, parked/core-fil38, worktree core-fil38, rebased on main 12-22 05:19). Valid on the saved #37 body, 59 -> 70 faces, 650 ms. Its last form has STILL NOT been compiled in the kernel: the spark run (.s38.sh, body ~/tmp/core/f38/s37.brep there) was cut off at 10 min while its sources were still copying. LEFT: call it from the fillet, names, the flange step's prism rounds on the new body, a check against hitting other faces; then impeller parity (#38 live 76/224/149, 119822.4; #42-#47 not worse than main), full parity, clippy, g++-13 on vibe2; no bool gate unless build.cpp, boolean.cpp, shell or brep is touched. Notes: /root/core-scratch/fil38/S2-NOTES.md, last section; local loop t/ex.sh + t/t5 (seconds).
HOSTS (12-22): spark takes all crate tests (NOSHAPE_RB_HOST=spark; a worktree's first copy there takes ~6 min); vibex9 is gone, g++-13 runs on vibe2. Private documents never go to spark.
Kernel/brep/C++: bool's gate + g++-13 (vibe2). RULING f1bedcbd58: model-core-only changes need NO bool gate: full Mac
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
