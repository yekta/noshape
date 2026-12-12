# Core modelling (agent "core"): current state
RESUME HERE (12-12 23:00) NEXT: (1) KH F3 QUEUED e5f8a926; knurls PASS (gate build vs main on vibe2, k10-25/k10-25-12/k25-15 0
differing, 1.00x; ~/core-scratch/kn-kh3.out). After it lands: rm -rf vibex9 ~/agents/core-kh3 and ~/tmp/core/tools-{M1,L1,L2,
L3}; remove worktree core-kh3. (2) EV1212 revert QUEUED 31275d21 (core-ev12). Its effect on qa's 190 docs vs green f08f16d05:
cli-fillet-segv Chamfer 4/5, cli-fillet2-segv Chamfer 3/4 (+ Linear pattern 5 Error->Ok), cli-suppress-segv Chamfer 6 go back
to Error as before 776388b3f0 (vs 227d9cb68 none differ). (3) 3558 (core-3558, on old base 91bd4c47c0): g++-13 CLEAN. After
e5f8a926 lands: rebase onto main, bool's gate (systemd unit, pass the sha), land; then remove core-tools. (4) P2
MAC-FILLET-HANG: live BUILDS Fillet 2 (live2 12-12, onshape-research/live/bool/shell-sliver-1211/fillet-r5-1212.json: R5,
tangent on, 3 edges JFh (39.95,0,20) / KFFB (7.0004,20.1,20) / JF9 (42.9996,20.1,20) -> OK 38418.2401 mm³ 14/33/20 from
38951.5742 9/22/14). Ours: checked_blend first build invalid, 3 retries fail, then the "input invalid" exit (valid_shape of the
scaled input false; Shape::is_valid true, edge tol 1e-7) returns the invalid result Ok. core-ev12 UNCOMMITTED: that exit
removed (fails "Failed to fillet selections.": NOT parity, don't land as is), kernel test crash_inputs::a_checked_fillet_over_
slivers_gives_a_valid_solid_or_fails + data tests/data/crash/fillet-hang-fillet-2.{brep,txt} (keep; must end Ok + valid, 14 F
like live), features_b::an_equal_chamfer_deeper_than_the_block_runs_out_through_its_face_as_live (feat19 10/15 mm: 2000/4000
mm³, 6 F; passes; lands with this). The 7-edge chain: 40.1 line, R19.9 top arc, 0.2 mm edge (0,20,20), 31.26 arc on x=0, 0.1
mm edge (0,40,0.05) + the 14.0 and 34.0 lines. Lead: make it build valid (or handle the input), never fail it. Lead: gate any
change on the 190-doc regen (ymini: core-ev12 .t8.sh -> ~/noshape-host/core-keep/sig/ev12.jsonl, then qa-scratch/bin/
macdiff.py <qa compat/mac/<green>-mac.jsonl> <ours>): Ok->failed flips must match live. Lead: angle: Fillet 1's faces from
the direct build are splines (param mid off the arc mid) where live has analytic ones. (5) P3 impeller: macOS/Linux part at
dumped op fillet-28 (third R2 checked fillet): the next unify input 55/142/90 Linux vs 55/141/89 macOS, fillet-28's input the
same. Dumps vibex9 ~/tmp/core/imp/dump, ymini ~/noshape-host/core-keep/imp/dump (scripts core-scratch/bin/dump-run.sh,
topo.py, dprobe.py). Next: replay fillet-28 on both, compare outputs. (6) qa EV1211-PS-B rerun (green f08f16d0): ev1211-linear-
pattern-feature-undo-redo s10-11 live error, ours ok after f1631e70. In boss-block the 6 mm copy +x touches the side (x 20),
-x overlaps the seed (both overlap it). Probe (Studio, corner_rectangle block, removed again): the picked edge runs +x, ours Ok
without and with Reapply, 12932.780 mm³; centroid x 1.20 mm (mass centroid would be 0.94 for +x, 0.51 for -x): print the
copy's bbox to settle its side, then why face_pattern_fails' foot rule (f1631e70) doesn't fire as in kernel_robustness'
16 mm case. (7) CI mac/win features_b::a_chamfer_of_a_threaded_rods_end (first scheduled run with ad3c15314f).
Routing: crate tests/T1/clippy/non-gate builds ymini; vibe2 gates/land queue; vibex9 replays + g++-13. Worktrees: core-kh3,
core-3558, core-ev12, core-hd2 (docs), core-tools.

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
