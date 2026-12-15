# Core modelling (agent "core"): current state
RESUME HERE (12-15 06:28 UTC; rulings a1fea508b1, aebefa2d6a, 9eb5e47488). Routing: builds/T1/clippy on the Mac (NOSHAPE_RB_HOST=
ymini2, one slot, long waits: timeout >= 5000 s) or vibex9 (default); gates + land queue vibe2. Kernel/brep/C++: bool's
gate + g++-13 vibex9. F29 corners: each stage behind bool's gate (lead). Fillet SPEED is bool's (2d0091671f).
LANDED 12-15: Fill/boss 7525043671, flange T1 432ee6c9f3, loft 8a491ba99b (core-s6 / core-loft-tn removed).
PARKED: core-se ba397f6128 WIP split-edge sense (ruling aebefa2d6a; TICKETS SURFACE-SENSE-PARASOLID P3).
QUEUE:
1. F29 NATIVE BLEND CORNERS (c2-impeller-loft "Fillet Stevenrohr zum Halter"), staged lands each behind bool's gate.
   STAGE 1 COMMITTED core-imp 01da16c7d5 (rebased on fdce033ad7), GATE RUNNING: unit core-gate-f29b on 01da16c7d5 (from core-imp tools/bool/.gate-core.sh: a copy outside the checkout FAILS; same
   tree, message amended after), output /root/tmp/core/gate-f29.out; vibe2 gate order shell4c, fillet1b, f29, fillet2.
   On PASS: `git diff --name-only origin/main | xargs touch -c` + land.sh from core-imp. Content: blend_section.rs
   `rounds_crease` (stage 1 returns points; the WIP returns (point, ball centre) pairs) + pub
   `v_corner_crease`; Support::Nurbs `natural` flag + `natural_foot` (B-spline feet carried past the surface's edge,
   crease only: globally it breaks the fillet). Cause of the old 0.07 mm end gap: face 30's surface ends at x 5 (v = v0)
   and refine() clamps, so feet past x 5 sat on the edge (a G1 plane extension); live carries the polynomial on. T1
   the_v_corner_rounds_of_impeller_fillet_29_cross_along_lives_crease (fixture data/impeller-fillet29-input.bin, 1 MB;
   lead asked to drop it if a script/parity model can build the input: it can't, reason in the commit body). Crease
   now: start exact, end (5.0257, 1.1414, -42.6547) vs live (5.0258, 1.1412, -42.6547), length 2.9957 vs 2.9963.
   STAGE 2 WIP: saved as branch core-f29-s2-wip (6de9dd56e4, scratch, NOT for landing) and still uncommitted in
   core-imp on top of 01da16c7d5 (set it aside before landing stage 1: `git stash push -u -m core-f29-s2` or reset
   to the branch later). Runner core-imp/.v29.sh (Mac, env TMPC=1 TMPV=1, ignored test tmp_f29_fillet, log
   ~/noshape-host/tmp/core-imp/v29.log). LABELS: t = the round walled by the plane x 5 = the LONG edge's (chain 0/3,
   final tools 0/3); u = the SHORT edge's (chain 1/2), its other end the ridge mitre (1 2) at y 0. Done in the WIP:
   (a) BallSet gets a 4th field `joined` (tool pairs); sections() fuses each pair's adds with bool_named_with before
   the Boolean (each face keeps its round's name): apart the union lost the body, fused (0+1, 2+3) it holds.
   (b) the +y split was u's run-on past the ridge (ran[u] instead of tools[u]). (c) mystery solved by the labels.
   (d) t exempt from ledge_walls at its V plane (`past`): the ledge trim cut the long round flat at x 5.
   TWO CORNER BUILDS: sheet split (TMPV only): 57 faces, exposed 0.54 sheet strip (pieces don't overlap: the sheet is
   not where the lofts cross). COMMON (TMPC): t_main/u_main = full tool trimmed at the section plane at the V vertex
   (edge tangent), corner = common(t_run, u_run), tools[u] = u_main + corner: Ok, valid, 2.35 s, 35 -> 47 faces (live
   39), dv 2.4776. Per side vs live: long 8.4327 x 0.651..7 y max -0.490 (live 8.9186, 0.704..7, -0.49), short 3.2226
   y min -1.633 (live 2.7077, -1.372), face 30 8.0409 y max -0.536 (live 7.9946 to x 5.026, y max -1.141). EXTRAS per
   side: plane 0.3784 (t's section plane exposed where t_run is outside u_run: by the balls' argument t_run outside
   u's ball zone is material; corner too small there), plane 0.0367, BSpline 0.3963 at x 4.95..5 (face 30's end), +
   the old free-end sliver 0.0208. NEXT: grow the corner to t_run less u's ball zone (not u_run), then the face-30
   extension past x 5 (live to 5.026 = the crease end), naming of the corner piece (now all u's), T1 on face
   areas/count, remove the old whole/wedge/LEAN V path, rewrite clean, gate.
   SPEED (lead 12-15: >= 100 ms and >= 2x live -> the speed fix is part of the stage): Mac release A/B alternating x3
   (core-imp/.ab29.sh, fillet time_ms): old path 1059-1065 ms, new (TMPC) 1864-1868 ms, live 57.5 ms (behaviours.md
   row 30). The 2.3 s before included the 1 MB import. Profile both (Mac `sample`) next. RULING 9eb5e47488: core owns
   Fillet 29's whole time, base included (bool advises on shared code: blend_direct, run-on trims). Stage 2 lands only
   when it's no slower than the old path's 1.06 s; the gap to live's 57.5 ms is a P0, worked on after stage 2's topology.
   LIVE TOPOLOGY: core-scratch/c2-impeller-loft-live.jsonl.bak-core-0650 (features 28 -> 29), /root/tmp/core/live29.txt.
   A SCORE cause covering >= 3 docs goes ahead of the corners.
2. User-docs TMPTAG3 count RUNNING: unit core-udocs-0358 (core-f15 rebased on 7f25c80efe, .udocs.sh, slot timeout now
   inside the slot: the first run timed out hat8 waiting in a 5-deep vibe2 slot queue), output /root/tmp/core/udocs.out.
   Any hit -> T-junction work (DECISIONS 9eac39bfd8). So far hat8 0 tags, hat15 0 tags (06:22).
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
