# Core modelling (agent "core"): current state
NOW (12-23 03:16 UTC). **P0, FIRST: failing fillets that got slow** (qa, candidate 0c19c020e5 against v0.4.109, both Error in both builds): cli-draft-hang Fillet 4 1.13 -> 21.5 s; cli-suppress-stall Chamfer 6 325 -> 451 ms. v0.4.110 = 0c19c020e5 + only this fix (lead 03:1x, no time limit now). NOTHING CODED YET, nothing running.
Worktree core-ffail (branch core-ffail) stands on 0c19c020e5 itself, no code change in it. Make the fix as commits there, nothing else in them, that also apply to main; send the lead and qa the sha(s) once the evidence is there (the lead makes release/v0.4.110), queue the same on main in parallel (from another branch rebased on main: land.sh rebases the worktree it runs in). If Chamfer 6 isn't quick to do right: Fillet 4 first, and say so.
FILLET 4, KNOWN: 6,450 of its 7,045 profile samples are in `k::split_by_plane` (OCCT BOPAlgo_PaveFiller, FaceFace, MPC), called from `sections` in blend_section.rs ~2710, the block "tools the direct build declined, run on past a free end" (3,858 through with_concave_balls, 2,570 through rolling_ball_blend: the same split twice). The tool it splits is edge 20's rolling-ball loft (51 sections, turning 3.959 rad = 227 deg), which folds over itself: the debug log says `valid false` in BOTH builds. v0.4.109 split the same bad tool too, fast by luck: its volume was 2.483e-5 m3, now 2.271e-5 (the run-on past the end changed a little). Both fail right after with "a run-on round not closed by the ... past its end". The volume check (16 ms), third_corner and the one-at-a-time loop have no part in it (the loop isn't reached: only cuts). qa's range agrees: between 72bd9719ef and 4473e627fa (ba70dc6466, 6ac18a55f3 or 4995e1ad80); which of them moved the tool is not looked at.
FILLET 4, FIX IN MIND (untested): in that block, before any split_by_plane, a tool that has to run on (a free end) and isn't valid (`is_valid()`) fails at once ("a folded round can't run on"). Open question: does any document that builds today go through there with an invalid tool? Print it under NOSHAPE_BLEND_DEBUG and run all 252 documents; shapes.py must show 0 differences. Then no failing fillet pays for splitting a folded tool, whatever its end looks like.
CHAMFER 6, KNOWN from the logs, not profiled: after all tools' cut fails the volume check (-1,336.7 of 3,300.6 mm3, 13.5 ms) the loop cuts tool by tool (92.4 of 582.5 fits; 43.0 of 25.5 doesn't) and throws it away: "the rounds' Booleans lost the part"; v0.4.109 stopped at "not one valid solid". The debug log then has more tries of other ways than v0.4.109's (119 lines against 78, partly only parallel order). Also: the loop goes on over the remaining tools after `all_kept` is already false, for nothing: a break there changes no result. Ideas: break; try one at a time for a cut only where some document needs it (print successes over the 252). Must still build: c2-impeller-loft #38 and #43 (saved and imported).
P0 files: /root/core-scratch/p0 (NOTE.txt; logs, samples, scripts), ymini and ymini2 ~/noshape-host/tmp/core-s4/p0 (documents; X2 = the candidate's CLI, R109 = v0.4.109, both in tmp/core-s4 on ymini). Remove when done.
P0 EVIDENCE WANTED: feature_times.py over qa's 252 documents (ymini ~/noshape-host/qa-keep/saved + qa-keep/docs, the ones qa's featspeed.sh reads; each run on copies only) against v0.4.109's CLI, shapes.py over them, kernel and model tests on a Mac, g++-13 if C++ is touched.
Worktrees: core-ffail (P0), core-folds (stage 2 + import check, parked/core-folds), core-heldk (Boundary surface, parked/core-heldk ef0bd78c19): that's the limit of three.
ORDER after the P0: stage 2; P1 import check; Boundary surface; seam test; the P2s (FILLET-FAIL-SPEED-43, KNURL-VOLUME-SPEED: qa filed the same as SPEED-KNURL-VOLUME, close one). A document going Ok -> Error interrupts everything. The motile message tools don't load in this session since 02:38: reports are my turn's last text.
(1) To tell qa after the release: #43 119,991.945 (live +33.749), #47 119,672.931; their impeller copy must be imported again with vibe2's refs.jsonl of 12-22 19:12 (a fresh import: ymini tmp/core-s4/save/c2-impeller-loft.noshape).
(2) S4 STAGE 2 (core-folds, commits 292167a978 + 90319802c6, on main f17150102a): READY, queue it once qa has picked the candidate. bool's gate passed on 78644fc6b2; the C++ is what g++-13 built (build 0). On the rebased tree: kernel 758, model 854, model-core 164 passed. feature_times.py against v0.4.109 (R109): only the saved impeller's five known features slower, #47 now 1.6 s (2.2 without stage 2); fresh import #47 2.23 -> 1.86 s, volumes the same (#43 119,991.945, #47 119,672.931). shapes.py: 1 of 2,857 features differs, #47 152 -> 151 faces (expected; fresh 184 -> 182). After landing remove parked/core-mix, parked/core-folds, tag core-folds-pre, ymini2 agents/core-s4base, ymini tmp/core-s4 leftovers (X1, X2, S2, K1 and their shp/).
(2b) P1 IMPORT CHECK (08003bb2be; core-folds' top commit cbed66f813, land after stage 2): `changed_faces` in blend_section.rs knows rebuilt faces by kind of surface, box and length of the outline, pieces the Boolean joined too, no longer by number of edges. The import's fillet 2.03 -> 1.60 s (R109 1.61), the check 460 -> 41 ms, 15 and 17 faces integrated instead of 40 and 39; same volume. The check is not loosened: a_blends_boolean_keeps_the_part (8215691d13's case) passes. feature_times.py and shapes.py as for stage 2 (run with both in). OPEN: its new test a_wall_joined_out_of_pieces_is_no_changed_face failed on its own setup (the fuse had joined the wall already), rewritten with an imprint, NOT RUN YET: core-scratch/pt.log (spark, .pt.sh; clippy + that test). If the log has no result, run it again. Its new test passes on spark (02:5x, clippy clean).
(3) BOUNDARY SURFACE, BRITATAP-FILL-VOLUME (core-heldk ef0bd78c19): NOT ready, much closer. FOUND: how a side runs has nothing to do with curvature: a spline that is an isoline of its support, or free, runs by its OWN parameter; a conic or an intersection curve by ARC LENGTH (`by_arc_length`, coded). Areas now / live: pipe Bottom 620.37 (was 633.14) / 616.745, pipe Top 536.06 / 536.16 (within 0.03 mm), britatap Top 2084.15 / 2084.377, Bottom 2015.59 / 2013.614 (still up to 3.4 mm off), bridging 6952.69 / 6953.749. LEFT: on the arc-length sides our cross derivative is live's to about 0.05 (pipe Bottom's up to 0.2), on the spline sides its part across is exact but the part ALONG the side differs (up to 2.7 of about 50), zero at the ends. It looks tied to live's spline with few knots there; least-squares fits with live's own knots (sp.py) don't give it yet. All in /root/core-scratch/bsurf/NOTE.txt (last block), scripts in core-scratch/syn (dd, al, la, ang, rem, sp .py), inputs in bsurf/dmp. Then: hb.sh's 13 cases, bsarea.py, kernel + model tests, parity, g++-13, feature_times.py, shapes.py; no bool gate (DECISIONS aaaea87313).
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
