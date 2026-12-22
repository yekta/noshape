# Core modelling (agent "core"): current state
NOW (12-22 08:42 UTC): ORDER (lead 08:06): a failed land of the eye bolt comes first, then FIL38 S2, then the 0.22 mm3 in the loft's untouched faces; the sweep's small fixes and the Fill tangent fit after. CORE-VOL lands when bool's gate is green. Don't message bool (it cancels its compaction).
(0) EYE BOLT DIN 444 + Fillet fix (P1, for the 17:00 cut): QUEUED on vibe2 07:47 as a6a9cde2, not on main at 08:42; worktree core-eye, one commit. Green before queueing: both eye tests, assembly --lib 186/0, model-core --lib 163/0, model --test all 847/0, full parity with every document's match count unchanged; clippy clean after a type alias (the only edit since those runs). AFTER LANDED: tick EYE-BOLT-DIN444-NOT-GENERATED in docs/TICKETS.md; remove the worktree, branch parked/core-eye and the copies: spark ~/agents/core-eye, ~/tmp/core-sweep*; vibe2 ~/agents/core-eye, ~/tmp/core/teye; ymini2 ~/noshape-host/agents/core-eye, tmp/core-eye.
(1) CORE-VOL (B-spline span fix): final code 064c345cc2 = parked/core-vol, worktree core-vol. Kernel 730/0, model 846/0, clippy, g++-13, full parity clean. tm3 TIMING (/root/core-scratch/asymvol/tm3.log): within the bar (100 ms and 2x): worst bodies 655 -> 769 ms and 814 -> 930 ms, small lofts 13.4 -> 19.4 ms, last document 3165 -> 3582 ms. WAITS FOR bool's gate on spark: its Boolean part is done, its parity part is queued (lead 08:06; /root/bool-scratch/gate-corevol-spark.out). Then remove the untracked scripts, rebase, land.sh, remove worktree and copies (ymini, ymini2, vibe2); tell the lead that Part 41 moves as agreed.
(2) FIL38 S2: worktree core-fil38, 96639cf7a8 = parked/core-fil38 (WIP, now on top of the eye bolt's commit a6a9cde2). `concave_run_blend` (blend_section.rs) finds the run, `k::concave_run` (concave_run.cpp) builds it, rolling balls take the rest.
- #38 in the whole impeller: no volume or area difference to live for #38 to #42. The mitre cut is DROPPED (it raised the volume, 68 faces); without it fil38_feature gives 76 faces as live's count, 119823.958 mm3 (live 119822.381), valid.
- #47 (r 2 on 1 mm bosses standing into #38's round; ERROR on ours, OK but on a body 1900 mm3 short on main): NEW `part_boss_tools` in blend_section.rs, called by `cliff_boss_blend` for bosses whose base edge is in pieces. As live's: the ball rolls over the boss's rim; under a whole rim it rolls on the round beside the plane too (a loft); where that round rises over the rim the torus runs on into it; past the plane's sides it is trimmed.
- Its test `rounds_of_bosses_standing_into_a_round_roll_over_their_rims` (features_c.rs) passes on ymini2: both volumes within 0.05 mm3 of an integral made apart (fil38/bossvol.py, 21.645 and 11.66 mm3).
- RUNNING on ymini2 since 08:34: `.i38d.sh` -> /root/core-scratch/fil38/i38h.out (ends I38-DONE): the whole impeller with the new boss rounds. READ IT FIRST: "TMPDBG_BREP boss: Ok(true)" at #47 and #47 without ERROR means it works; "TMPDBG none at <line>" says where it declined. NOT seen at the time of writing, so #47 in the impeller is unproven.
- LEFT: #42 to #47 not worse than main (/root/core-scratch/eye/par/new3.log); `python3 /root/core-scratch/fil38/clean.py` from the worktree takes out all temporary code (written, NOT yet run); then clippy, kernel and model tests, g++-13, full parity on ymini2, squash, land after the eye bolt. No bool gate (096f115deb). concave_run itself has no synthetic test, only the impeller's parity. Then S4 speed (live 319 ms).
- To check: whether the older rolling ball parts for #38 (crease, fan, balls turning between junction planes, in `ball_tools`) are still used; if not, take them out.
- Loops: `.t47.sh` (ymini2, about 1 min) = the boss test, with any argument fil38_feature too; `.i38d.sh` = the whole impeller in release with dumps (in<n>.brep per fillet). Copies in fil38/scripts. Touch every changed file before a run. Notes: fil38/S2-NOTES.md; live's bodies: fil38/m47/live.jsonl.
(3) SWEEP DONE (docs/TICKETS.md "core 12-22 07:3x"): 20 of 12,755 parts fail, three groups. Fixes, one worktree: `ru` -0.005 -> 0 on 3/4-10 and 3/4-16 in ansi-inch.json; no collar in fasteners.fs (NUT_INSERT) where m - bodyTop <= EPS (7/16 nylon nut); metric end chamfer d - 1.0825 P. Cone point shortest lengths need a live capture first (its API answers again about 21:10 UTC). 195 of 333 components have no live table: their data is checked only against neighbouring sizes.
rb.sh (c3cd7003e8): a waiting plain cargo run goes to the idlest of the Macs and spark by itself.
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
