# Core modelling (agent "core"): current state
RESUME HERE (12-15 07:39 UTC; rulings a1fea508b1, aebefa2d6a, 9eb5e47488, f1bedcbd58). Routing: builds/T1/clippy on the Mac (NOSHAPE_RB_HOST=
ymini2, one slot, long waits: timeout >= 5000 s) or vibex9 (default); gates + land queue vibe2. Kernel/brep/C++: bool's
gate + g++-13 vibex9. F29 corners: each stage behind bool's gate (lead). Fillet SPEED is bool's (2d0091671f).
LANDED 12-15: Fill/boss 7525043671, flange T1 432ee6c9f3, loft 8a491ba99b (core-s6 / core-loft-tn removed).
PARKED: core-se ba397f6128 WIP split-edge sense (ruling aebefa2d6a; TICKETS SURFACE-SENSE-PARASOLID P3).
QUEUE:
1. F29 (c2-impeller-loft "Fillet Stevenrohr zum Halter"), RULING 9eb5e47488: core owns its whole time (bool advises
   on blend_direct / run-on trims); a stage lands only if no slower than the old path's 1.06 s; the gap to live's 57.5 ms
   (behaviours.md row 30) is a P0 after stage 2's topology. Live topology /root/tmp/core/live29.txt (39 faces).
   RULING f1bedcbd58: model-core-only changes (F29 stages, the skip) need NO bool gate: land on the FULL Mac parity
   run (every corpus + parity model, 0 differences outside the targeted feature) + the crate tests. kernel/brep still
   gate. Both gates cancelled 07:39 (units core-gate-vskip, core-gate-f29b stopped).
   (a) V-CORNER SKIP: worktree core-vskip, commit 611b5eb15a on main 73f57afcac: blend_section.rs `v_corner_ahead` ->
   detail.rs fillet_in tries rolling balls (plain, then with_concave_balls) before OCCT. BUG: the full parity run
   (190 docs) had 0 predicate hits, F29 included: the 570 ms came from an unconditional switch (core-imp TMPF), the
   predicate itself never fired. Debug run RUNNING (task, core-vskip/.vpar.sh c2-impeller-loft, out
   /root/tmp/core/vpar1.out, Mac log ~/noshape-host/tmp/core-vskip/on.log grep TMPVA): uncommitted TMPVA prints in
   v_corner_ahead (chain, each pair's ball_edge convex/straight/faces, walls, edge_wall) + fillet_in. Suspects: an
   edge `straight` (mitre_at needs both curved, but F29's short edge may be a line), chain/ends, or fillet_in leaving
   before the check. Fix, drop the prints, re-run the full parity (on.log with skip, then TMPVOFF for hit docs), land.
   NOTE: core-vskip's on.log (the 190-doc baseline = main, since nothing fired) is overwritten by the debug run.
   (b) STAGE 1 rebased: core-imp ae74cd3dae on main d02341525b (was 01da16c7d5). FULL MAC PARITY RUNNING: unit
   core-par-s1 (core-imp/.par.sh, out /root/tmp/core/par-s1.out, Mac ~/noshape-host/tmp/core-imp/on.log with
   NOSHAPE_PARITY_DIFFERING). Compare per doc against a main baseline (re-run main: e.g. core-vskip with TMPVOFF=1
   for all docs, or a clean main build); only Fillet 29 of c2-impeller-loft may differ. Its crate-test step uses a
   wrong target (model-core has no tests/all.rs, fixed in .par.sh after the sync): run crate tests separately
   (`cargo test -p noshape-model-core --lib` + `-p noshape-model --test all` via rb.sh). "Every corpus": also bool's
   LEAD 07:4x: "every corpus" = parity models + qa's compat set (the 190 docs parity_models runs) + the model crate
   tests; bool's corpora not needed. Then touch -c + land.sh.
   core-imp's scratch saved on branch core-f29-s2-wip (WIP commit incl. TMPT/TMPW/TMPE/TMPX/TMPP/TMPF switches).
   (c) PROFILE (Mac `sample` + TMPT timers, core-imp/.smp29.sh, /root/tmp/core/sample-new.txt): old path 1060 ms = OCCT's
   failed try + side work ~0.5 s (fixed by (a)), ball_tools 278, body fuse 218. New corner (TMPC) 1858: two corner
   commons 2x250 + two joined fuses 2x180; corners in parallel (TMPP) 1528; + skip 821.
   (d) TOPOLOGY (lead: build on whichever path gets closer to 39). OLD path (main): 45 faces, valid; per side vs live:
   face 30 7.9709 y -1.143 (live 7.9946, -1.141: matches), long 8.5762 x to 6.724 (live 8.9186 to 7), short 2.3133 y to
   1.19 (live 2.7077, 1.372), extras: plane 0.2027 (t's wedge cut 0.1r short of the three-face ball's section, centre
   x 7), plane 0.3864 (u's LEAN cut), free-end sliver 0.0208 (x 0.085..0.446; live's long starts at 0.704). NEW (TMPC):
   47 faces, face 30 wrong (y -0.536). Variants on the old path (core-imp/.var29.sh, env TMPx): wedge to the exact
   section (TMPE=0): long to x 7 (9.1396) but 53 faces, body fuse 2.8 s (tangent rounds); TMPE=0.02 53 faces; u
   uncut (TMPX/TMPU) or rounds joined (TMPJ, 3.0 s) or full wedge (TMPW, x to 7.9) all worse or fail. So Booleans of
   overlapping tools can't reach 39: NEXT build the two rounds meeting on the stage-1 crease directly (t's wedge to the
   exact section and u split along the crease surface, not unioned), then the free-end sliver. T1 on faces/areas.
   A SCORE cause covering >= 3 docs goes ahead of the corners.
2. User-docs TMPTAG3 count RUNNING: unit core-udocs-0358 (core-f15 rebased on 7f25c80efe, .udocs.sh, slot timeout now
   inside the slot: the first run timed out hat8 waiting in a 5-deep vibe2 slot queue), output /root/tmp/core/udocs.out.
   Any hit -> T-junction work (DECISIONS 9eac39bfd8). So far hat8, hat15, hat15b 0 tags (07:36).
0. (lead 12-15) If qa files a P0 naming 7202353f27 (Shell's spline quarter circles built on exact ones; cli-fillet-segv
   Fillet 4 1750 -> 3350 ms in v0.4.99/100): first, fix for the 17:00 cut with an alternating A/B on a release build.
DONE 12-14: TICKETS 988bed7bca (FILL-PLATE-EDGE-KINDS, FILL-SHAPE-AREA; recount 5 < 10, Fill (a) shelved). EDGE
NAMING closed for core: live2 probes show ours names as live; enclosure s133 / ue470 s151 are end-on edge picks in ortho
views (psui). trunk-hanger "0.75" message is downstream of "1.5" (P2). Impeller Stevenrohr is item 3.
SCORE note: lofts-projected after Fill 5 differs at Loft 2/3 ("Surface 4/5" 1/4/4 vs live 1/3/3) and Boundary surface
1 (569.81 vs 590.55, edges 4 other vs 2 line 2 other): separate causes.
TODO: TICKETS note WORKSHOP-PIPE-BSURF-RELAXED (lean landed; rest PARKED: shared edge 18 deg off, Bottom u1 29 deg).
Cleanup later: vibex9 ~/tmp/core cli-*/pm-*, ~/agents/core-pipe/target; Mac ~/noshape-host/tmp/core-pm37{,m}, core-c3.
DONE 12-13: (1) IMPELLER #31 CLOSED, v3 DROPPED (lead). The corpus doc was stale: its #31 names the pre-imprint own region
and Move face 1 names the inner cylinder + a dead face. A fresh translation (core-imp31/.pm.sh <tag> <model>: parity_models
NOSHAPE_PARITY_ONLY, doc kept in vibex9 ~/tmp/core/pm-<tag>, then rbprobe) gives base == v3 and Move face 1 11762.12 (live
11762.30). core-keep's impeller re-translated (old .old1205); qa re-baselines its corpus copy. Note in MAC-IMPELLER-LOFT-
TOPOLOGY (3200025064). v3 stays unlanded on branch core-imp31 e87330ac83 (worktree removable).
(2) Remove-direction check: NO BUG. Live frontcut-1208 G: std flips every new Remove (canSetBooleanFlip), "do not intersect";
CLI dialog_logic runs the same staged edit logic + fix_hint names oppositeDirection; e2e covers it. Lead noted.
NOW: impeller's first difference is #29 = parked IMPELLER-HALTER-F29-MITRE (unchanged: 45 vs 39 faces; extras = V-corner
cut planes 0.20 + 0.39 mm2 per side from blend_section.rs V wedge/LEAN cut, and Fillet 3's face sliver 0.02 mm2 per side at
the free end; needs native blend faces). Asked lead: un-park F29 or next task. Probes vibex9 ~/tmp/core/g190bin
{fdiff,edg,rb1,f29,mf1,mf2,mf3}.py (fdiff <cli> <doc> <i>: Part 1 faces gone/new across feature i; rb1 + NSCLI_ERR +
NOSHAPE_BLEND_DEBUG=1 for blend logs).
(3) bool P3 (lead routes): split 14-vs-15 edges for inputs 0.014 nm apart: dumps vibex9 ~/agents/core-keep/imp-bool/split-5{3,4}
(Linux) + ~/agents/core-keep/macfil/split-5{3,4} (Mac); hook /root/core-scratch/boolean-dump-hook-v2.patch.
(4) core-pat (vibex9) is scratch (now imp31-v2 + debug prints; old debug saved /root/core-scratch/core-pat-debug-1113.patch);
probes ~/tmp/core/g190bin {gdbg,jdc,skr,f5probe,rbprobe,rbprobe1}.py.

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
