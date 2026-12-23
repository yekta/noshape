# Core modelling (agent "core"): current state
NOW (12-23 01:43 UTC): P0, c2-genesis-trunk-hanger's Fillet 1 (a fillet that fails, in v0.4.109 too): 0.23 s in v0.4.109, 1.32 s with d542c452, 6 s on main without it (quiet and loaded hosts mixed: compare in turns only). Two causes.
(a) #43's `join_in_turn` (149 Booleans, none kept): removed by d542c452, QUEUED 01:36 (branch core-turn, worktree core-folds; qa's fix1223c names it). Its subject's "as in v0.4.109" is wrong, only #43's share is undone. The lead lets it land.
(b) Still to fix, ON MAIN BY 04:00 (else v0.4.110 goes at 17:00; not rushed). qa bisect binaries (ymini agents/qa-bisect/cli/<sha>, run by tmp/core-s4/bis.py): 72bd9719ef 0.23 s, 4473e627fa and fcf02e15de 1.19 s. So one of ba70dc6466 (rounds under a spout, 1355 lines), 6ac18a55f3 (bosses first, then the rest), 4995e1ad80, or the volume check (8215691d13's twin inside 4473e627fa). First suspect 6ac18a55f3, not timed: NOSHAPE_BLEND_DEBUG=1 on that feature (tmp/core-s4/t10/gd.py, gd_R109.err / gd_X1.err) shows one fuse that is kept (203.67 mm3, 24 ms) and more edges looked at (ball edges 7, 23, 67; "the faces at the edge are tangent") in the fix's build only.
The lead's wish (01:44): one rule over all of them: a new route starts only where a cheap look at the geometry says it applies, and a fillet v0.4.109 refused quickly is refused about as quickly; NO time limits in the code.
Evidence wanted, always against v0.4.109's released CLI (ymini tmp/core-s4/R109/cli): genesis at most 0.1 s over 0.23; every feature of the 189 documents, slowest first, hits repeated in turns (RUNNING since 01:42 against X1 = d542c452: ymini tmp/core-s4/t10/ft_109_{0,1}.log, lines SLOW and STATUS; read it first; `python3 ftimes.py R109 <X> k/2`); impeller #43 119,991.945 and #47 119,672.931 (vol43.py on save/c2-impeller-loft.noshape) and britatap's Fillet 1, same shapes and as fast; shapes.py against d542c452 (jsons: ymini shp/X1) 0 different. qa shares my timing run and lets me first on ymini; `mac-first.sh ymini core-folds` takes the slot.
Tests of d542c452: core-scratch/ct1.log (spark, running). Report only a failure; a rejection comes before everything.
EARLIER CLAIM TAKEN BACK: "0 features slower over 189 documents" was SP2 against X1 and MB against C3, neither is v0.4.109.
THEN (lead): put the feature timing in the repo beside tools/parity/shapes.py (two binaries in, all documents, over 20 % and 0.1 s, hits repeated in turns; from core-scratch/ftimes.py), landed on its own. Stage 2 must not land until qa has picked the new candidate.
(1) To tell qa after the release: #43 119,991.945 (live +33.749), #47 119,672.931; their impeller copy must be imported again with vibe2's refs.jsonl of 12-22 19:12 (a fresh import: ymini tmp/core-s4/save/c2-impeller-loft.noshape).
(2) S4 STAGE 2 (branch core-folds = parked/core-folds, 2c35e802f1; same worktree, `git checkout core-folds`): all green on the tree before the genesis fix: g++-13 build 0, clippy, tests, parity, shapes.py (only #47 152 -> 151 faces), 11 of 12 slow documents level with main; the 12th was genesis, slower through main's own #43. Left: rebase onto main with d542c452, #43's and #47's numbers on the fresh import (s4t10.log's were read on old copies, whose #43 fails), genesis, ftimes.py, the crate tests, shapes.py; then land.sh. After landing clean up core-folds, parked/core-mix, parked/core-folds, tag core-folds-pre, ymini2 agents/core-s4base, tmp/core-s4 leftovers.
(3) BRITATAP-FILL-VOLUME (worktree core-heldk = parked/core-heldk): live's full rule is in `op_coons_held`, magnitudes too. The 8 coons kernel tests pass (ymini). 13 live cases by core-scratch/syn/hb.sh (local, 10 s): nine within 0.02 mm2; magnitudes 0.5 to 3 on curved sides 0.06 to 0.51 off of 2370 to 3182 (the factor there is fitted: bsurf/NOTE.txt). hk2.log has finished (13 documents against SP2; diff in ymini tmp/core-s4/shb/diff-HK2.txt), not worked through; its area print measures whole bodies, not the Boundary surface's own face: fix it, then compare with live (britatap 2084.377 / 2013.614, bridging 6953.749, pipe 536.16 / 616.74). Then: rebase, kernel and model tests, full parity, g++-13, the slowest documents and ftimes.py, shapes.py over all documents with each difference explained; no bool gate (lead 12-22). Close the ticket with it.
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
