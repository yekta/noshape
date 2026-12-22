# Core modelling (agent "core"): current state
NOW (12-22 15:39 UTC): S4's second stage (order: lead 14:5x: #47 under 1 s on both documents, the whole impeller no slower than main 24bb14c0dc). The #47 fix is on main (6ac18a55f3, 15:17).
(1) S4 STAGE 1: QUEUED 15:25 as f69d12c281 (parked/core-s4, worktree core-fil38), subject "core: a fillet over bosses and long rims builds in two thirds of the time (c2-impeller-loft's #47 3.0 -> 2.0 s, saved by main)". Not on main at 15:33; if it fails, that first. Once it lands: rebase core-folds onto main.
- Checked: clippy, model 849/0, model-core 163/0; full parity against the fix's logs: 0 differences in 197 documents (four differ only in a custom feature's per-run id); 189 saved documents, main 24bb14c0dc against it: 0 Ok -> Error, 1 better.
- #43's slowdown on the saved impeller was scatter: 5 interleaved runs each (ymini), the fix alone 964-1437 ms, stage 1 963-1474, stage 2 991-1462. The parallel smooth-edge test taken out was probably not to blame. Don't compare #43 by a min of 3; use s4/mac/raw.py (on ymini tmp/core-s4: `IMP=impA.noshape python3 raw.py 5 M P Q`, every run's #43, #47 and total).
- Times, ms (M the fix, P stage 1): ymini2 impA total 7844 -> 6802, #47 3024 -> 2009; imp total 9859 -> 8894, #47 2824 -> 2401 (a loaded run).
(2) S4 STAGE 2: parked/core-folds (worktree core-folds). c09612238b = Q (folds by blocks in crates/brep: NEEDS BOOL'S GATE, cherry-picks alone; the balls side by side): ymini impA #47 3006 (M) / 2002 (N) / 1840 (Q), total 7806 / 6925 / 6680; imp #47 1909 / 1593 / 1490, total 6664 / 5869 / 5810.
- On top, 424915b49a (WIP, type-checks; NOT tested, not timed; HAS PROBE LINES to take out: every eprintln! in blend_section.rs, with t0, t9 and the `it` counter):
  a. The bore rims' cuts go in the bosses' pocket Boolean: ring_blend's tools apart as rim_tools, cliff_bosses_with(.., cuts), plugged keeps the cuts' faces, cliff_bosses_first takes detail.rs ring_rims and gives back no edges where they are done. Before, ring_blend spent 150 ms on blend_direct, which always fails there ("an invalid solid"), then a cut of its own and a second unify.
  b. Kernel C++ face_foot_walked (Shape::foot_walked): a damped Newton where OCCT's locator gives up from the last foot. That failed 217 times in roll and at the first step of ball_section, each then ~1 ms of whole-face projection. Only those two callers use it; project_point_near is as it was.
  c. ball_section: with a foot inside one of its two faces, the other face isn't projected on.
- C++ touched, so: g++-13 on vibe2, full parity, kernel tests as well as model and model-core; then okerr.py.
- Probe T of it (one run each, ymini, 15:39): impA #47 1450 Ok (Q 1840), total 6305; imp #47 1438 Ok (Q 1490), total 5778. Parts on impA, from cliff_boss_blend's start: tools until 557 ms, fuse 299, cut of 4 (2 pockets, 2 rims) 329, sewn at 1230, unified at 1326. PL: 165 faces, 457 edges before unify (not compared with Q's result yet: do that first, volume and faces).
- LEFT in it: (i) tools 557: the rolled gaps' part is only ~320 of them, the other ~235 come before (the whole-circle loop's revolve + common with the prism, the arcs and gaps, cutters): one after another, not timed apart. (ii) 189 of 217 failed feet in roll are still there: foot_walked doesn't help them (likely the ball's foot is past the surface's own end, so the clamped end is no foot; not proven), each ~1 ms of projection, in loop 1 one after another. (iii) the two Booleans 628. (iv) imp has "cuts 0": why its rims aren't taken in (no other picks, or ring_rims says no) isn't looked at.
- Before a-c (Q's sample of impA's #47, 1513 samples on the main thread): bosses' tools 462, the two Booleans 582 (OCCT's sections 225 of them), unify 78, sewing 33, is_valid 29, ring_blend 291. The Booleans on their own: a fuse of 7 tools 305 ms, a cut of 2 pockets 322.
- Next idea after a-c: the 7 whole-circle bosses as Plugs too (a revolved pocket each, as part_boss_tools' `turned`), one Boolean for all. The fuse and the cut can't run apart: both change the plate (97) and faces 56, 57, 59, 60, 94, 95.
- Tools: /root/core-scratch/fil38/s4/t43: kids.py <sample> <root> <min> <depth> (main thread), under.py (all threads), sites.py <sample> <kernel fn> <must> (which closure calls it); samples M, N, Q. s4/mac: probe.sh, raw.py, sampt.sh. Helpers' .bc.sh X builds a CLI, .par.sh X the parity run; logs lM (the fix), lP (stage 1) in fil38/mix, compare with cmp.py.
(3) CORE-VOL: 064c345cc2 = parked/core-vol, worktree core-vol. THE TEN VOLUMES ARE DONE (15:05, bool has them and counts nine as fixes, the tenth not held against it; numbers in /root/core-scratch/asymvol/NOTES.md, rv/). bool's verdict still open: the heavy part waits for spark's slot, then the parts after it; bool tells me and the lead. When green: remove helpers in core-vol, rebase, land.sh, clean the copies on ymini, ymini2, vibe2; tell the lead loft height-60 Part 41 moves 7697.2238 -> 7696.8128 (live 7697.2022, agreed).
(4) Cone point shortest lengths (14 of 12,755): live's API after 21:10 UTC. (5) The 0.22 mm3 loft gap (gxb first), then the Fill tangent fit. (6) qa's P3s (TICKETS f421bd4e0a).
(7) IMPELLER-43 P2 (lead 12-22), after S4: live builds Fillet Flansch zum Stroemungskanal, ours never did on its own body: log it in TICKETS, and tick FIL38-TUBE-LOFT-HANDOVER (landed ba70dc6466).
(8) Not mine, seen on the way (not checked in live): a Fillet r 2 that picks a boss's base and a sphere's seam is Ok with 0.29 mm3 added where the boss's round alone adds 21.6; the same on main's old path.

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
