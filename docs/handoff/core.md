# Core modelling (agent "core"): current state
NOW (12-23 03:59 UTC). The P0 (failing fillets that got slow) is DONE: release/v0.4.110 = a0e5be88d0 = 0c19c020e5 + my two commits. The same two for main are QUEUED as 357f75116f (d656e3adf6 + 357f75116f, worktree core-ffm; precheck passed, not on main yet at this time). cli-draft-hang Fillet 4 20.07 s -> 124 ms (v0.4.109 1.13 s), cli-suppress-stall Chamfer 6 453 -> 362 ms (327); 0 of 4,380 features differ from the candidate.
CLEAN UP once 357f75116f is on main: worktree core-ffm + branches core-ffm, core-ffail; hosts (/root/core-scratch/rmwt.sh <name>): core-ffail (ymini, ymini2), core-ffm (vibe2), core-heldk (ymini); ymini and ymini2 ~/noshape-host/tmp/core-s4/p0, ymini tmp/core-s4/dbg-F2; /root/core-scratch/p0 (its hidden scripts are the only copies: .mt.sh, .fr.sh, .cli.sh; copies also in core-folds and core-impchk).
ORDER (lead 03:53): stage 2 on main now (main no longer waits for qa's pick), then the P1 import check as its own land, then the Boundary surface; seam test; P2s (FILLET-FAIL-SPEED-43 stays P2; KNURL-VOLUME-SPEED = qa's SPEED-KNURL-VOLUME, close one). A document going Ok -> Error interrupts everything. The motile message tools don't load since 02:38: reports are my turn's last text.
RUNNING since 03:54 in the background (nothing had printed at this time; waiting for the Macs' slots or building). Results in /tmp/claude-0/-root--motile-worktrees-noshape-776dfea9/727821c5-bfa2-43c9-8b9a-83c9c6b34d8c/tasks/<id>.output; if they are lost, start them again with the command given (rb.sh from the worktree):
- b5gmoaol9: stage 2, ymini, `bash .s3.sh S3`: CLI, feature_times.py R109 (v0.4.109) against S3 over the 252 (ymini tmp/core-s4/q252), shapes.py against F2 (= the P0 fix; shp/qF2). Expected: only c2-impeller-loft's known features slower, one difference: #47 152 -> 151 faces.
- bhr22gknv: stage 2, ymini2, `bash .mt.sh`: model-core --lib, kernel, model --test all, clippy. - bcbhwgxus: stage 2, vibe2, `bash .g13.sh` ("build 0" = green).
- b1pktuo5w: import check, ymini, `bash .k3.sh`: the same as S3 for K3 (its diff is against F2 too, so #47's 151 faces shows again), then the impeller, saved and imported, S3 against K3 and R109 against K3. - b51b98kpo: import check, ymini2, `bash .mt.sh`.
Worktrees: core-ffm (P0 on main), core-folds (stage 2), core-impchk (import check). core-heldk is only the branch (parked/core-heldk).
(1) To tell qa after the release: #43 119,991.945 (live +33.749), #47 119,672.931; their impeller copy must be imported again with vibe2's refs.jsonl of 12-22 19:12 (a fresh import: ymini tmp/core-s4/save/c2-impeller-loft.noshape).
(2) S4 STAGE 2: core-folds f758eacc71 (9201ab55be + f758eacc71, parked/core-folds), rebased on dd6f37f8c7 + the two P0 commits. bool's gate passed on 78644fc6b2; no kernel or brep change on main since. When the three runs above are green: `git fetch`, rebase, land.sh from core-folds (queues behind 357f75116f). After landing remove parked/core-mix, parked/core-folds, tag core-folds-pre, ymini2 agents/core-s4base, ymini tmp/core-s4 leftovers, core-folds here and on the hosts.
(2b) P1 IMPORT CHECK (08003bb2be): core-impchk 0c37e7981a (parked/core-impchk), one commit on top of stage 2, its own land after it. `changed_faces` in blend_section.rs knows rebuilt faces by kind of surface, box and outline length, joined pieces too. Before: imported impeller's last fillet 2.03 -> 1.60 s (v0.4.109 1.61), the check 460 -> 41 ms, same volume. The check isn't loosened: a_blends_boolean_keeps_the_part (8215691d13's case) must pass, and the new a_wall_joined_out_of_pieces_is_no_changed_face. With the land tick IMPORT-VOLUME-CHECK in TICKETS and give the import's times before and after.
(3) BOUNDARY SURFACE, BRITATAP-FILL-VOLUME (core-heldk ef0bd78c19): NOT ready, much closer. FOUND: how a side runs has nothing to do with curvature: a spline that is an isoline of its support, or free, runs by its OWN parameter; a conic or an intersection curve by ARC LENGTH (`by_arc_length`, coded). Areas now / live: pipe Bottom 620.37 (was 633.14) / 616.745, pipe Top 536.06 / 536.16 (within 0.03 mm), britatap Top 2084.15 / 2084.377, Bottom 2015.59 / 2013.614 (still up to 3.4 mm off), bridging 6952.69 / 6953.749. LEFT: on the arc-length sides our cross derivative is live's to about 0.05 (pipe Bottom's up to 0.2), on the spline sides its part across is exact but the part ALONG the side differs (up to 2.7 of about 50), zero at the ends. NEW 12-23 03:59: live's D minus the raw Coons D is exactly a degree 7 polynomial on pipe Top's side 2 (the side curve's own degree), with D.N left at up to 0.0155: live seems to solve D in the curve's own spline space. The norm isn't found: least pole, L2, first and second difference norms are ruled out (degrees 3 to 12), so is a pointwise projection along another direction. All in /root/core-scratch/bsurf/NOTE.txt (last block); scripts in core-scratch/syn (its own copy of core-heldk's C++ in syn/src and syn/noshape-kernel; dd/ holds the side data; opt.py is the next step). If it isn't found soon: compare the present state with main side by side first (britatap Bottom's largest gap is 3.4 mm, main's 1.13). Then: hb.sh's 13 cases, bsarea.py, kernel + model tests, parity, g++-13, feature_times.py, shapes.py; no bool gate (DECISIONS aaaea87313).
(4) SEAM TEST for 6a72fab1b7 (last): core-scratch/lnseam: test3.rs (24 deg lean, B-spline wall, not run yet) for blend_section.rs's tests, .t2.sh runs it with the fix and with the fix undone. Land it only if it fails without the fix; the 45 deg one (test2.rs) fails both ways.
(5) Then: the Fill tangent fit (synthetic G0 fills only), qa's P3s (TICKETS f421bd4e0a), the older saved impeller's #38 (archive). A document going Ok -> Error interrupts everything.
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
