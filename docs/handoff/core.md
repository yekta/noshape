# Core modelling (agent "core"): current state
NOW (12-22 20:18 UTC): order: the fuse check, then britatap's Fillet 1 (perhaps a P0 for 05:00), then #43. CORE-VOL is in the land queue.
(1) FUSE CHECK: worktree and branch core-volchk = parked/core-volchk d19fa85abe (code + ticket FUSE-ELLIPSE-PCURVE for bool), model-core only, no bool gate.
- The model test that failed is explained: the shape was right, our volume of it 2.46 mm3 too high (the fuse writes a pin's ellipse as one quintic, 0.063 mm off its curve, and the integral follows it; mesh 41594.58, live 41594.47, ours 41596.93). `within` now allows for edges looser than 1 um (their tolerance x length x a third of the part's size). It measures only the faces that changed (`changed_faces`: box and edge count find a rebuilt face's twin).
- Green on the final code: spark clippy 0, kernel 752/0, model-core lib 164/0, model all 849/0. The version before the loose-edge allowance: 189 documents (volcmp.py), 0 differ, 25 exact checks, 0.3 s together, none fired.
- RUNNING (started 20:14 on ymini, log core-scratch/i43/fin.log, .fin.sh): all documents on the final code, then full parity in three shards -> res/VC2, compared with res/I43B by pardiff.py at the end of the same command (its output is in the task's output; else: `bash i43/vcsum.sh`, scp ymini:noshape-host/tmp/core-s4/VC/all?.log, `python3 bin/pardiff.py i43/res/I43B i43/res/VC2`). Expected: only #43's translated edges and times.
- volcmp.py/volrun.py see only the first tab's end state (empty in c2-gamma-imported, c2-wire-clip-imported, cf-wiring). Lead 20:18: use qa's /root/qa-scratch/bin/shapes.py (every tab, every feature; `walk <cli> <doc> <out>` with SHW set to a scratch dir, `diff <tag A> <dir A> <tag B> <dir B> <docs dir>`) for every land: STILL TO RUN for this one, MAIN/cli against VC/cli on ymini.
- Then land.sh from core-volchk; report to the lead (no document fires); remove worktree, parked/core-volchk, copies on ymini, ymini2, spark.
(2) CORE-VOL: 7a4b9b6aac QUEUED 20:13 (worktree core-vol = parked/core-vol). The failing ops test only held the old reading: 71064.288 -> 71064.370; the new one stays 71064.3705 refined 2x and 4x, the old one refined 2x, 4x, 8x gives .368, .373, .371. No pick, status or face count changed. When it lands: remove worktree, branch, copies (ymini, ymini2, spark, vibe2); tell the lead loft height-60 Part 41 moves 7697.2238 -> 7696.8128 (live 7697.2022, agreed).
(2b) BRITATAP FILLET 1, right after (1) (lead 20:18): qa saw britatap 4.9 -> 11.4 s, knifehandle 19 -> 27 s, the older impeller 49 -> 85 s since v0.4.108 (one run each on a busy host, being timed properly). If it holds it blocks 05:00. Likely cause: the ball rule (ba70dc6466, blend_section.rs `let ball = |b|`, 1e-3 r) drops a ball, the direct build declines, the 64-section loft takes over. Ours 650,283.16, live 651,038.16 mm3. core-i43's WIP reads the bound from TMP43_BALL and prints each ball off by > 1e-4 r. QUEUED on ymini since 20:17: `.brit.sh BR` (bounds 1e-3, 0.05, 10), log i43/brit.log: volumes, balls, declines. It runs the three at once, so time them again one by one (tlock.py, before/after on one Mac), and check knifehandle and the older impeller with the same cli: they may have another cause. The rule must still drop c2-impeller-loft's blade-tip ball (145 mm off its centre). Any change here: full checks as (1).
(3) IMPELLER-43 (20:18: .j43.sh J is trying the eight joins on ymini2, log i43/j43.log; rebase on the final check first) (worktree and branch core-i43 = parked/core-i43, on core-volchk; top commit is a WIP with TMP43 lines, remove it; not for 05:00).
- PICKS SOLVED: live2 sent live's 22 edges (parity/models/c2-impeller-loft/refs.jsonl index 43 on this server and ymini2; ymini and spark lack them). They are 20 of ours: 573b 6341 8060 80b7 d35a 9e6c 7f55 ad6f 3881 079c da6c d61b 260f 2384 4f63 a169 38b3 c7fc 8a84 651a. The importer needs no change (a try by blendedFrom: core-scratch/i43/importer-blendedfrom.patch).
- With them an older build (Id/cli, 3x sections) gives 119,991.00 mm3 (+33.74, live +33.75), 137 faces, all 33 round faces with live's areas to ~0.01 mm2 (faces.py; live 143). So the shape is right once the join holds.
- JOIN: the check catches the bad fuse; one round at a time then works for all but the last, whose fuse loses the part again. .j43.sh J on ymini2 (running at 19:51, log core-scratch/i43/j43.log) prints TMP43 lines for eight ways: orders, by three, tolerances, what failed once more at the end. Pick the one that holds, not a section count.
- Then doc43.py J (whole document, #47: live +130.98), full checks + all documents; qa gets #43's and #47's volumes. FR, F, Id, MAIN, VC on ymini tmp/core-s4.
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
