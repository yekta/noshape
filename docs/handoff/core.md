# Core modelling (agent "core"): current state
NOW (12-22 20:39 UTC): lead's order: the fuse check, britatap's Fillet 1 (BLOCKS the 05:00 release: tell the lead by 23:00 if not proven), #43, CORE-VOL's clean-up.
(1) FUSE CHECK: worktree and branch core-volchk = parked/core-volchk, one commit, final. Green: clippy, kernel 752, model-core 164, model 849 (spark); full parity against res/I43B: only times differ (res/VC2); 189 documents' end states: 0 differ, 25 checks, none fires.
- LEFT: qa's shapes.py (every tab, every feature), MAIN.cli against VC.cli, queued on ymini2 (tmp/core-s4/shp, script .shp.sh MAIN VC, log core-scratch/i43/shp.log, list shp/diff-MAIN-VC.txt there). Clean: land it at once, tell the lead no document fires, then remove the worktree, parked/core-volchk, copies (ymini, ymini2, spark, vibe2).
(2) BRITATAP Fillet 1: 0.45-0.58 s in v0.4.108, 1.07-1.22 s on main (release CLIs on ymini, tb2.py under tlock.py). Cause: the ball at the vertex (91.07, 0, 339.67) is rolled on the edge's own face, its foot held on that face's boundary (12 % of r off). The `ball` rule (ba70dc6466) drops it, and the direct build then fails ("a part face that wouldn't split"); without the rule `off_face`'s new "not square" test (same commit) puts the first station on the wrong one of two mirrored bridge patches ("contact crosses between faces beside its own"). Both ways the 64-section loft builds it (650,283.16).
- FIX TRIED: top commit of core-i43 ("WIP britatap: ..."): that ball touches the bridge patch beside instead, and the preferred patch is taken with its foot on the seam to 1e-3 r. Compiles, clippy clean, NOT RUN. `.brit.sh BR2` queued on ymini (log core-scratch/i43/brit2.log: debug lines, volume, times against v108 and MAIN).
- It must land without #43: cherry-pick it onto main (it touches blend_section.rs only), then clippy, crate tests, parity, shapes.py.
- Volume: Fillet 1 takes off 719.76 mm3 in v0.4.108, 690.43 on main, 648.00 in live. The lead accepts 719.76 if fast; nearer live is better. The other 712.57 mm3 are missing before the fillet (650,973.59 at Fill - Pipe end, live 651,686.16): the ticket BRITATAP-FILLET1-VOLUME blames the fillet, correct it.
- If it isn't proven by 23:00: the lead chooses between leaving the rule and the "not square" test out for this case, and a release without the three impeller commits.
- knifehandle isn't slower (2.0-2.3 s both). Impeller, qa's older save (vibe2 qa/corpus): 7.24 -> 7.00 s, no feature over +0.07 s, #38 fails after 0.07 s. The save on ymini (all/) goes 6.5 -> 8.2 s: #38 Error 1.79 s -> Ok 0.49 s, #47 0.24 -> 2.41 s (its volume right since ba70dc6466), #43 fails in 0.80 -> 1.13 s.
(3) IMPELLER-43 (worktree and branch core-i43 = parked/core-i43: the check, then #43's commit, then britatap's WIP; no TMP43 lines left; not for 05:00). Picks: live's 22 edges are 20 of ours (list in .j43.sh).
- JOIN SOLVED in the trial (j43.log): one round at a time, the failed ones again after the others: +33.750 mm3 (live +33.75), 137 faces (live 143), valid, 13-26 s. Now `join_in_turn`: halves down to one, failed ones again, then a tolerance. Clippy clean, model 851/0 on spark. Its run is queued on ymini2 (.j43.sh J, log j43b.log).
- Then: its time (each fuse ~0.4 s), doc43.py J (whole document, #47 against live +130.98), g++-13 (features.cpp), parity, shapes.py; #43's and #47's volumes to qa.
(4) CORE-VOL: 7a4b9b6aac in the land queue's tests at 20:39. On main: remove worktree core-vol, parked/core-vol and its copies; tell the lead loft height-60 Part 41 moves 7697.2238 -> 7696.8128 (live 7697.2022, agreed).
(4b) STD-CONE-POINT-SHORTEST (P3) answered by live2: onshape-research/live/core/cone-point-1222/. Socket depth = HexDepth if HexDepth/Length < .75, else half; exactly .75 (3/4 x 0.5) counts as full: compare with a tolerance. 11 faces; 21 edges, but 39 on 3/4 x 0.5 and 1 x 0.75 (the socket breaks through the cone). Tip 118 deg.
(5) S4 STAGE 2, unchanged:
(2) S4 STAGE 2: 78644fc6b2 = parked/core-folds (its worktree was removed for a moment: `git worktree add ../core-folds parked/core-folds` before landing). Everything passes on that sha: clippy, kernel 733/0 + lib 12/0, brep 75/0, model 849/0, model-core 163/0 (ymini 17:0x), g++-13 "build 0" (vibe2). Lead 16:47: land it as it is once bool's gate is green (the lead gives bool the sha), it needn't make the 05:00 cut; no stage 3. What is left is ticket IMPELLER-47-SPEED (landed 90c8122e00). "cuts 0" on our own-picks document is right: its #47 picks no rims.
- After it lands clean: worktree core-folds and its copies everywhere, tmp/core-s4 on both Macs (all/, ash/ too; not before IMPELLER-43 is done, it uses it), ymini2 agents/core-s4base, branches parked/core-mix and parked/core-folds, tag core-folds-pre. fil38/s4/u20.brep is someone's model: never in the repo.
(6) CORNER-THREE-ROUNDS: live builds all four, ours fails three: P2 ticket fb56783627. Older saved impeller's #38: see the archive; its walls are in fewer faces from step 31-34 on.
(7) Next: the Fill tangent fit; cone point shortest lengths (live2 after 21:10 UTC); qa's P3s (TICKETS f421bd4e0a).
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
