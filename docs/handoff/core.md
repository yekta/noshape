# Core modelling (agent "core"): current state
NOW (12-22 15:16 UTC): S4's first stage (order: lead 14:5x: "land it when it's clean, for the cut after"; no 01:00 pressure). The #47 fix bee3af3ae2 is in the land queue, not on main at 15:15; if it fails, that first.
(1) #47 FIX: bee3af3ae2, subject "core: a fillet of bosses and other edges builds the bosses first, then the rest (c2-impeller-loft's #47 saved by 0.4.108)". The lead and qa have the sha and the subject; qa runs its Ok -> Error check on the first green with it (after 17:05) and reports. The lead reverts ba70dc6466 if it isn't on main by 01:00: if the queue rejects it or the subject changes, tell both at once, and fix forward from worktree core-fil38 (branch core-s4 has S4's WIP on top: check out bee3af3ae2 for that).
- Checked: full parity 189 scored documents, only the impeller differs from 24bb14c0dc, its #38-#47 the same as 7e4501a7's; Ok -> Error over 189 parity documents saved by 24bb14c0dc: 0 (the same check flags #47 on 7e4501a7); model 849/0, model-core 163/0, clippy clean; the fallback has a test (a mushroom's rim picked with the bosses). qa's own saved documents: not run by core.
(2) S4 STAGE 1: parked/core-s4 = 1dd8bdcb9e (worktree core-fil38, on bee3af3ae2, model-core only, no C++). Lead: "Once S4 is clean and faster than today's main on both documents, land that stage (clippy, tests, full parity) and go on in a second one."
- #43's slowdown on the saved impeller: undone. Of S4's changes only sharp_and_smooth_picks' parallel smooth-edge test runs in that #43 (attempted_round doesn't: no sample of it there), so it is back to main's; likely cold per-thread face caches (not proven). Build P = this state; its timing says whether it settled it.
- Done: clippy clean, model --test all 849/0, model-core --lib 163/0 (ymini, 15:0x).
- RUNNING at 15:15 on ymini2: time.py 4 M N P on impA then imp (local log: task output, prints min/#43/#47), then .par.sh P (parity binary + every model in 3 shards -> tmp/core-s4/P/all0-2.log). Compare with /root/core-scratch/fil38/mix/lM (the fix's logs) by cmp.py: 0 differences expected but the impeller.
- STILL TO DO: P's times (min of 3+: P below M on both, #43 no slower than M's 966), parity, okerr.py A P over all/ on ymini (0 Ok -> Error), squash the 4 WIP commits into one on main once the fix is there, land.sh. Helpers: /root/core-scratch/fil38/helpers (.s4.sh = clippy + tests, .bc.sh X = CLI, .par.sh X = parity); remove .par.sh from the worktree first.
- Before (ymini2, min of 3, ms; A main 24bb14c0dc, B 7e4501a7, M the fix, N S4 with the parallel test): impA total A 5245 B 8146 M 7832 N 6910; #47 186 / 3332 Error / 3022 / 1986; #43 567 / 971 / 966 / 1100. imp total 16515 / 6708 / 6662 / 5780; #47 150 / 1913 / 1898 / 1554; #43 11509 / 895 / 888 / 406. Live 2568.
(2b) S4 STAGE 2: parked/core-folds = c09612238b (worktree core-folds, on stage 1). Two commits:
- crates/brep free.rs `folds` (whether a long strip comes back near itself) by pairs of blocks of samples: 0.9 ms on 10,000 samples; the same answer as a full scan on 168 strips (new test strips_that_fold_are_the_scans). It took ~145 ms of #47 on impA. NEEDS BOOL'S GATE (brep), cherry-picks onto main alone.
- blend_section.rs part_boss_tools: loop 2's balls side by side, each from the nearest found in loop 1; the two lofts at once; a far edge skipped before its face's normal is asked. Clippy clean; NOT tested or timed. Build Q (this) + `time.py 3 M N Q` running on ymini at 15:15.
- What is left of #47 (N, impA): Booleans in sequence, a fuse of 7 tools onto 133 faces 349 ms and a cut of 2 pockets 367 ms (record with NOSHAPE_RECORD_BOOLEANS=<dir>), of it OCCT sections ahead ~210; bosses' tools 470; from the bosses' unify to the end 530 (the bore rims: OCCT tries, blend_direct 120, a cut 100, unify 73). Ideas: make the 7 adds plugs too (one Boolean, not two); project_point_near's fallback to the whole face (559 thread-ms) in ball_section.
- Tools: /root/core-scratch/fil38/s4/t43: under.py <sample> <must> <root> <min> <depth> (all threads), kids.py; M, N samples of impA there.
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
