# Core modelling (agent "core"): current state
NOW (12-22 16:47 UTC): S4 stage 2, correct first, then landed (lead 15:4x). The #47 fix (6ac18a55f3) and stage 1 (4995e1ad80, 16:36) are on main.
(1) S4 STAGE 1: DONE, landed 16:36 as 4995e1ad80; its worktree, host copies and parked branch are removed. Tell the lead if my last report didn't.
(2) S4 STAGE 2: 78644fc6b2 = parked/core-folds, worktree core-folds, rebased on 5e8132e998 (over stage 1 and bool's 1061e08ee5, whose brep change is under it): df5a40fc1b (crates/brep `folds` by blocks) and 78644fc6b2 (the rest). GIVE BOOL 78644fc6b2 for its one gate; not given yet at 16:47: bool was at 260k.
- Compared with stage 1 after #47 (s4/mac/topo.py <doc> 48 P R, every face, edge, vertex): the same volume to 1e-5 mm3 (saved 119,604.570, ours 119,639.054) and the same geometry, but for the flange's wall under the boss's round. That wall came out in 2 faces with stage 1 and in 3 with the rims folded in; now it is one, 18.852 mm2 (saved 152 -> 151 faces, 370 -> 369 edges; ours 151 -> 149, 369 -> 367; two edges run the other way). Live: its #47 adds 12 faces (171 -> 183, parity live.jsonl); stage 1 added 18, stage 2 adds 16: closer to live's.
- Why: boolean.cpp share_mirrored_extrusions paired neighbours in one order and used each face once, so a wall in pieces on copies of one swept surface merged one piece a unify. Now the longest curve's surface takes them all, along chains too. In EVERY unify: watch the parity and bool's gate for other documents' face counts. Tests: boolean_groups a_curved_side_takes_two_strips_below_it and a_curved_side_in_a_chain_of_pieces_unifies_into_one_face (both fail on the old code).
- ours has no rims' rounds because its #47 picks none (119,639 = the bosses alone): "cuts 0" there was right.
- Passed: clippy (kernel, model-core, model), kernel 731/0 + lib 12/0, model 849/0, model-core 163/0, g++-13 on vibe2, okerr.py main 24bb14c0dc -> stage 2 over 189 saved documents: 0 Ok -> Error, 1 better.
- FULL PARITY CLEAN (cf1f49eefe, ymini2 16:44, lR against lP, 197 documents): the only real difference is c2-impeller-loft #47's 151/369 -> 149/367 faces/edges; four differ in per-run custom-feature ids. LEFT: (a) since the rebase only parity's own tree was tested: run kernel, brep, model, model-core tests and clippy on 78644fc6b2 (helpers in /root/core-scratch/fil38/helpers2: copy .s4.sh, .par.sh back when needed). (b) bool's gate. (c) land.sh.
- Times on one Mac (ymini, interleaved, 5 runs, medians, load 8-11), main 24bb14c0dc / stage 1 / stage 2: saved impeller total 5403 / 6823 / 6426 ms, #47 186 / 1998 / 1568, #43 606 / 994 / 1099; ours total 17771 / 6075 / 5990, #47 153 / 1631 / 1588, #43 11922 / 560 / 563. Minimums, saved total: 5324 / 6751 / 6111.
- So stage 2 is 19 % (medians; 15 % by minimums) over plain main on the saved impeller, not within the lead's 10 %. Feature by feature there (median of 3, main -> stage 2): #47 188 -> 1469, #38 1520 (Error) -> 413 (Ok), #43 605 -> 1109 (Error both), #46 58 -> 241, #45 31 -> 122, #40 18 -> 118, #42 341 -> 164, #29 160 -> 233. Main's #47 is quick but wrong: 117,742.6 mm3 (live 119,670.4 without the rims' rounds). NO STAGE 3 before the lead has answered on these numbers.
- What is left of #47 (for the P2 ticket or a stage 3): ~235 ms of tools before the rolled gaps, one after another; 189 failed feet in roll at ~1 ms (probably past the surface's own end, not proven); two Booleans 628 ms (idea: the 7 whole-circle bosses as Plugs with revolved pockets, one Boolean for all; fuse and cut can't run apart, both change the plate 97 and faces 56, 57, 59, 60, 94, 95); unify 78, sewing 33, is_valid 29.
- Tools: s4/mac (also ymini tmp/core-s4): topo.py, near.py <doc> <index> <cli> x y z rad, raw.py, okerr.py; fil38/helpers .s4.sh, .bc.sh, .par.sh; the worktree's .t1.sh. NOSHAPE_DUMP_OPS=<dir> NOSHAPE_DUMP_ONLY=unify writes each unify's input. fil38/s4/u20.brep is #47's (someone's model: never in the repo).
- After S4: clean tmp/core-s4 on both Macs, agents/core-fil38 and agents/core-folds on all hosts, branches parked/core-mix, core-s4, core-folds, tag core-folds-pre.
(3) CORE-VOL: bool's gate is DONE and speaks for landing (16:4x: 0 differing, no lost picks, no status change; log bool-scratch/fin-corevol.out). Rebased as 470a513e63 = parked/core-vol, worktree core-vol, on 5e8132e998: kernel 732/0, brep 74/0, model 849/0, model-core 163/0. Asked bool whether it needs another run over 1061e08ee5, 0beb5f0ab1 and ba70dc6466: LAND when it says no (rm .r1.sh; land.sh), then clean the copies on ymini, ymini2, vibe2, spark; helpers in /root/core-scratch/asymvol/wt-helpers. Tell the lead loft height-60 Part 41 moves 7697.2238 -> 7696.8128 (live 7697.2022, agreed).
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
