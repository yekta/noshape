# Core modelling (agent "core"): current state
NOW (12-22 14:54 UTC): S4 (order: lead 14:2x, below). The #47 fix is QUEUED on the land queue, not on main yet.
(1) #47 FIX: bee3af3ae2, subject "core: a fillet of bosses and other edges builds the bosses first, then the rest (c2-impeller-loft's #47 saved by 0.4.108)". The lead and qa have the sha and the subject; qa runs its Ok -> Error check on the first green with it (after 17:05) and reports. The lead reverts ba70dc6466 if it isn't on main by 01:00: if the queue rejects it or the subject changes, tell both at once, and fix forward from worktree core-fil38 (branch core-s4 has S4's WIP on top: check out bee3af3ae2 for that).
- Checked: full parity 189 scored documents, only the impeller differs from 24bb14c0dc, its #38-#47 the same as 7e4501a7's; Ok -> Error over 189 parity documents saved by 24bb14c0dc: 0 (the same check flags #47 on 7e4501a7); model 849/0, model-core 163/0, clippy clean; the fallback has a test (a mushroom's rim picked with the bosses). qa's own saved documents: not run by core.
(2) S4: parked/core-s4 = bde5aac0b8 (branch core-s4, worktree core-fil38, on bee3af3ae2). GOAL (lead 14:2x): #47 under 1 s on both documents and the whole impeller no slower than plain main; "If S4 is clean and on main by 01:00 it can go into 05:00; otherwise don't rush it." Measure before changing.
- Timed on ymini2, quiet, under tlock.py, min of 3, ms (A = plain main 24bb14c0dc, B = 7e4501a7, M = the fix, N = the S4 WIP):
  impA.noshape (saved by main): total A 5245, B 8146, M 7832, N 6910; #47 A 186, B 3332 (Error), M 3022, N 1986; #43 A 567, B 971, M 966, N 1100.
  imp.noshape (our picks): total A 16515, B 6708, M 6662, N 5780; #47 A 150, B 1913, M 1898, N 1554; #43 A 11509, B 895, M 888, N 406. (N's rows are from a second session with M: M 7789 / 6551 there.)
  Live 2568 (its features' times, the parity log). So impA needs 1.7 s less to match main.
- In N: whole circles checked before the open edges' tools (the whole-set try no longer builds the bosses for nothing), the pockets cut together, the feet under a ball seeded from the last one, attempted_round's normals from feet nearby.
- OPEN: #43 on impA is SLOWER with the attempted_round change (966 -> 1100; faster on imp.noshape): find out why (guess: feet that don't converge project twice) before landing it. Not clippied, not tested, no parity yet.
- N's #47 on impA (sampled from 4.7 s, /root/core-scratch/fil38/s4/N/imp.sample, 1 sample = 1 ms): cliff_boss_blend 1220 = the fuse/cut/sew step 714 (Booleans most of it, unify 79) + the bosses' tools ~500 (full projections onto the faces still 410 thread-ms); then the two bore rims' ring_blend 313 (blend_direct 123, bool_named 82, unify 75). Next: the Booleans (only the faces near the bosses, as `plugged` does), then full projections, then the rims.
- Tools: /root/core-scratch/fil38/s4/leafs.py <symbol> <min> <depth> beside an imp.sample; on ymini2 ~/noshape-host/tmp/core-s4: `IMP=impA.noshape python3 ~/noshape-host/tlock.py python3 time.py 3 A M N`, sampt.sh <X> <delay> (samples from a delay: #47 is the last feature). Copies in /root/core-scratch/fil38/s4/mac. Helpers for the worktree: /root/core-scratch/fil38/helpers (.bc.sh = the CLI alone, not run yet; .bld.sh took 14 min; .bld.sh copies the CLI's TEST binary: take target/release/noshape-cli; .pm.sh parity; okerr.py on ymini, documents in all/ with their -wal files).
- BEFORE LANDING S4: clippy, model + model-core tests, full parity (only the impeller may differ), okerr.py A vs the build over all/ (0 Ok -> Error), both documents timed. Then remove tmp/core-s4 on both Macs, agents/core-fil38 there and on spark.
(3) CORE-VOL: 064c345cc2 = parked/core-vol, worktree core-vol. bool's gate, 13:3x: bool corpus and parity56 parts done, same takes as main (1688, 2179), 10 cases differ in volume only; the heavy replay is still queued, then bool's verdict. TO PROVE (bool asks), mm3 main -> ours: 545f7305ac594e3f 49707.725 -> 49720.698, 956d4883a1b0fcf5 52248.900 -> 52253.640, 62caeb1f8d821e2c 52248.881 -> 52253.633; ~1e-6 or less: 7519a27ac8f397d0, 5efe854d3e3f872c, 15a7f5cce31e2af0, 0228d81ca8f41be7, 5fc7ca84cdc683ec, 6a55ae8fc0719d71, 52f2459025cabf34. Results copied to /root/core-scratch/vol10; the independent integral of a BREP and notes: /root/core-scratch/asymvol (NOTES.md) or /root/core-scratch/eye. Tell the lead when it lands: loft height-60 Part 41 moves 7697.2238 -> 7696.8128 (live 7697.2022, agreed).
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
