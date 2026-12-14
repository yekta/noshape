# Core modelling (agent "core"): current state
RESUME HERE (12-14 12:33 UTC). Routing TODAY (lead 12-14 ~11:00): vibex9 at load 40 + watcher stuck -> NO builds/parity
on vibex9 until main-status catches up; builds on the Macs (NOSHAPE_RB_HOST=ymini2, idle), timing through a vibe2 slot.
Normally: crate tests/T1/clippy ymini or vibex9; gates + land queue vibe2; replays/release CLIs/g++-13 vibex9. LEAD owns
gates; blend_section-only (no kernel/brep/C++) changes need NO gate (lead 12-14): T1 + land.sh.
LANDS QUEUED 12-14 (the lead reports lands; never poll): ffa9b9debd chamfer speed (job 98118863); edd43ca1de pipe lean
(ede17cc2); 2ca1f21afa 3.7 (core-th37b, see below). TODO: TICKETS note on WORKSHOP-PIPE-BSURF-RELAXED (lean landed; rest
PARKED: shared edge 18 deg off, Bottom u1 29 deg).
GATE: unit core-gate-loft on 43b67b91b3 (core-loft-tn), waiting behind another gate on vibe2; log
/root/bool-scratch/gate-core-loft.out. LAND ON PASS (knurls-only CHECK = PASS): cd core-loft-tn; git diff --name-only
origin/main | xargs touch -c; NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh.
LOFT (SCORE #4, 43b67b91b3): live's end field at a curved section = thirds natural spline (features.cpp `thirds`) through
the in-plane normals x |projected chord|; cov2-loft 116/116. T1 features a_loft_normal_to_a_direction_at_a_circle_...
3.7 DONE (2ca1f21afa, queued): zone pieces run on 2r, each cut by the other's other-face plane, the SECOND piece at a
corner keeping the first's run-on (cut = half_space - first ext); kept-ends on the floor edge. trunk-hanger 62 -> 63/73,
3.7 = live 69/179/112. Speed Mac release same host: main 199 ms, ours 246 (as a separate common tool 630; fused 293).
T1 features_c conic_rounds_at_an_inside_corner_cut_each_other_by_the_walls (needs the ellipse in the chain: only line
chains take the non-general path). TICKETS row closed with the numbers.
NOW (lead 12-14): (a) trunk-hanger "1.5" fillet ERROR "Failed to fillet selections." (ALSO an error on main: DIFF run).
1.5 = CONIC fillet, 12 picks (refs.jsonl, feature "1.5": lines SZClH/SZCpH/RWCt/RWC1/SZC9H/SZCRI + splines), tangent
propagation; live +57 faces (69 -> 126/300/176). Debug (Mac, ymini2 ~/noshape-host/tmp/core-pm37/dbg.log lines 59-73;
script core-th37b/.dbg15.sh = parity with NOSHAPE_BLEND_DEBUG): chain 268 mm "rounds meeting three at a corner" ->
rolling balls failed -> "faces at the edge are tangent"; then a 16.6 mm chain: "the rounds' Booleans left the part open",
ball edge 99 run-on (1 tool, 53.3 mm3) "direct build by the run-on tools declined: invalid solid", open again -> ERROR.
CORRECTION (12:19 UTC): the 16.6 mm edge-99 chain is the NEXT feature (5.5, body 5). 1.5 itself: all 12 picks on body 9
resolve right (TMPDBG in worktree core-f15 = main + 2ca1f21afa cherry-picked, debug prints uncommitted); tangent network
268 mm; it has T-junctions where two collinear groove lines meet a branching spline (edges 50/51 + 122 at (-22.04, +-10.25,
24.58) mm): section path declines "rounds meeting three at a corner" (blend_section ~3245: only 3 straight convex edges
between 3 planes are taken), rolling balls fail, third try "faces at the edge are tangent" -> ERROR. Live +57 faces: needs
conic corner blends at T-junctions (big). Probe: core-f15/.dbg15.sh on ymini2 (log ~/noshape-host/tmp/core-pm37/dbg.log).
COUNT (lead rule, 12:33 UTC): TMPTAG3 tag in core-f15 (blend_section CORNER3 counter at every "rounds meeting three at a
corner" decline; detail.rs fillet wraps fillet_body and prints "TMPTAG3 <feature> ERROR|ok"; uncommitted, never land).
190 parity models on Mac release (.count3.sh): only trunk-hanger 1.5 (+ 0.75, which live errors too, other message) -> 1.
TODO NEXT (lead): (1) file 1.5 as a P2 TICKETS row with this count + diagnosis (0.75 noted as a live error too); (2) take
the next SCORE cause; (3) USER DOCS COUNT: run the tagged core-f15 build on vibe2 through ~/bin/slot AFTER the loft gate,
against the private user documents (~/lead-private only as mode-700 copies in ~/tmp/core, never in place, never off
vibe2); report the count; if ANY user document hits the decline, start conic corner blends at T-junctions (2 days
time-boxed, staged: two collinear lines + one branch first, tests + parity each stage). Same vibe2 window: Fillet re-time. (b) Fillet speed (lead): impeller, knifehandle,
trunk-hanger Fillets 4-7 s vs live 50-400 ms (vibex9 at load 40 then): re-time ALONE through a vibe2 slot with no gate
running (load ~1, median of 5), then perf the biggest gap. Mac release numbers so far (trunk-hanger, main+loft):
"3" 624 ms (live 330), Boolean 1 448, 1.5 309 (live 295); speed-list-1214.txt has only Boolean/Shell rows.
Mac scripts: core-th37b/.mac.sh (variants), .fin.sh (model tests + clippy + parity x3), core-loft-tn/.mac.sh (main x5),
.diff.sh (NOSHAPE_PARITY_DIFFERING=1). Mac parity models ~/noshape-host/parity/models.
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
