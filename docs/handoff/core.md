# Core modelling (agent "core"): current state
RESUME HERE (12-13 08:18 UTC). Routing: crate tests/T1/clippy NOSHAPE_RB_HOST=ymini; gates + land queue vibe2; replays,
release CLIs, g++-13 vibex9 (dirs core-3558, core-pat, core-ev12). LEAD owns my gates: core-gate-fh2 (ev12 a2b6ed3b95,
after bool-gate-stack, still waiting at 08:09) then core-gate-3558b. Do NOT restart them. Output /root/bool-scratch/gate-core-fh.out
(ends "== GATE DONE rc N"; its first line still the stopped 06:07 run until fh2 starts).
LANDED/QUEUED today: union edge owner 11e0f5fa0e; countersink pin a553d9fa81; chain-order fix a2df8530f3 LANDED 07:42 then
REVERTED by lead ruling (revert 69bd07c783 queued as 69bd07c7): it made tickets bop-pairs-gpf-5267 / draft-pool-hang-2133 /
-b184 Fillet 5 (R 1, 4 edges incl. edge 32 on a 0.5 mm wall at x -60..-59.5) build with a NON-TANGENT round (120 deg creases
e46 47 mm cyl f14 vs f13, e17 23 mm torus f22 vs f6; valid, no self-intersection, after c before). Lead: a silently wrong
round is worse than the OS topology difference.
NEXT: (1) MAC-IMPELLER-LOFT-TOPOLOGY re-land (P2), worktree core-ord (branch core-ord = main 7b6e555d4b + revert commit;
working tree = grid_key chain order (round(x/1e-9) as i64 tuples, exact compare, first wins) + a guard in ball_tools' prism
branch: convex round's touch points at 0.25/0.5/0.75 classify Outside (tol 0.1 r) -> fail). Patch /root/core-scratch/ord3.patch.
T1 clean, BUT the 190-doc regen (vibex9 ~/tmp/core/g190-ord3.jsonl vs g190-fh.jsonl; local copy /root/core-scratch/g190/fh.jsonl)
shows the guard is TOO BROAD: cli-fillet-hang Fillet 2 Ok->Error, cli-shell-hang-pre Fillet 1 Ok->Error, bop-pairs Shell 4
Ok->Error, draft-pool-hang Part 1/6/7 change (13/34/21 -> 15/38/23) with no status change, cli-suppress-segv Part 5 changes.
Fillet 5 itself is back to Error (good) and the impeller is 112/253/133. TODO: narrow the guard (debug cli-fillet-hang
Fillet 2 with NOSHAPE_BLEND_DEBUG via NSCLI_ERR=<file> in g190bin/nscli.py: which edge's touch point is Outside and why;
maybe only when the touch line is off the part by > the face's width, or check the run-on pieces' crease instead), rerun
T1 + regen: only the impeller may change (Fillet 5 stays Error). Then commit, touch -c, land.sh from core-ord.
Probes on vibex9 ~/tmp/core/g190bin: rbprobe.py (Part 1 per rollback index), f5probe.py (Fillet 5 before/after + STEP);
scratch kernel test core-pat crates/kernel/tests/zz_f5check.rs (+ "mod zz_f5check;" in all.rs; .f5.sh) = tangency check per
edge (normals of both faces at edge ends) on STEPs in ~/tmp/core/f5. core-pat now = ord2 + guard + scratch: never land.
Live has no captures of these ticket docs.
(2) FILLET 2 (MAC-FILLET-HANG) a2b6ed3b95 in core-ev12: on gate PASS run knurls (/root/core-scratch/bin/kn-kh3.sh pattern,
target agents/core-ev12-gate vs bool-gate-base), then touch -c + land.sh from core-ev12 (keep features_b.rs + failchange out).
Then 3558 (core-3558, 6e43be1c65) lands on its gate PASS; remove worktree core-tools after.
(3) IMPELLER #37/#38 (lead: P2, take it): they fail downstream. Faces match live through #28 (E/V differ by a constant
seam-count offset); #29 Fillet Stevenrohr zum Halter 45 vs live 39 F (F29-MITRE). ROOT for #32/#33: Extrude 6's entity JkK
is NOT a sketch region but Part 1's x=-40 annulus FACE made by #31 Extrude impellerraum (live refs.jsonl index 32: FACE,
area 584.37). Live's #31 adds 20 faces (39->59), ours 3 (45->48): live's region JjK (Sketch Stroemungskanal on face JdC at
x=0, 2 concentric circles r 32.5/29.5 centre z -34, imprinting ON) has its circles split into many edges, so its tube sides are
many faces; ours whole circles. Then Move face 1 (#33, 4 faces JmK/JmG/JmC/JmO, offset, live grows Part 2's outer radius to
42.5) resolves onto other faces in ours. Look at sketch.rs imprint() with face JdC's edges (ours vs live JdC after the
F29 mitre gap) and why the region's circles aren't split. Live data: ~/parity/models/c2-impeller-loft/{live,refs}.jsonl,
features.json on vibex9.
(4) bool P3 (lead routes): split 14-vs-15 edges for inputs 0.014 nm apart: dumps vibex9 ~/agents/core-keep/imp-bool/split-5{3,4}
(Linux) + ~/agents/core-keep/macfil/split-5{3,4} (Mac; Mac 54 = Linux 53 mirrored); hook /root/core-scratch/boolean-dump-hook-v2.patch.
(5) Cleanup done 07:3x (vibex9 ~/tmp/core old runs, ymini imp3/out5/linfil/linbool). Left: ~/tmp/core/f5, rbw, g190-ord2/3.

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
