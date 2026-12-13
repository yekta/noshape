# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-13 09:0x UTC.

## RESUME HERE (12-13 09:0x UTC): stack gate finishing; then land it; 1663+2115+tolerance gate next; 767d dig
- STACK 8d7e191bf2 (bool-599: 599 fix + Windows fix): unit bool-gate-stack has vibe2 since 06:09 (lead put it
  first), shards done ~08:1x, finishing -> /root/bool-scratch/gate-stack.out. LAND AT ONCE on PASS (rc 3) from
  bool-599: rebase, diff --stat, touch -c, land.sh (17:00 path). A background waiter (until-loop on "GATE DONE",
  2 h limit) must always be armed: re-arm after any restart/expiry. Then delete remote bool-winprobe, remove
  worktrees bool-winprobe, bool-winfix, bool-599 (+ host copies).
- ONE GATE for 1663 + 2115 + tolerance retry (lead): bool-1663 stack fdf002e518 (1663) -> b486665f21 (2115, was
  a3911abff8; worktree bool-2115 removed) -> 7442a45758 (tolerance retry). Unit bool-gate-1663 gates 7442a45758
  once bool-gate-stack ends (races core-gate-fh2 for the lock; either order fine) -> /root/bool-scratch/
  gate-1663.out. Land on PASS. 2115: 22780.187/22 F = live; kernel shell:: 49 ok. Retry: kernel --test all 706 ok.
- TOLERANCE RETRY (lead ruling 12-13 06:5x, P3; TICKETS MAC-IMPELLER-LOFT-TOPOLOGY note in 7442a45758): impeller
  split-53/54 = a sheet grazing an edge (touch at a vertex, cross 0.21 mm on, 1.931e-7 off between vs 2e-7 tol);
  Mac order merges the crossing into the vertex (tol 1e-7 -> 2.1e-4). boolean.rs keep_tolerances: fuzzy-0 Boolean/
  split whose result vertex tol > 100x ITS OWN input vertex's (inputs' max if none; told lead: inputs'-max alone =
  42x here) -> once at fuzzy 5e-7, kept if valid and grown <= 100x. geom.cpp vertex_tolerance_growth; test
  tolerance_growth (data booleans/split-graze-impeller.brep = Mac dump); gate-host sets NOSHAPE_TOLERANCE_RETRY_LOG
  and prints "tolerance retries: <role> N (K kept)" (gate.sh filter passes it).
- 842/1813/1833 CLOSED (lead 08:1x, correcting DECISIONS): OCCT's splitter and ours both leave a split cylinder's
  side in 2 faces at the old seam; users see 4 via shown_topology; live's 4 = Parasolid import of our STEP.
- NOW (lead 12-13 09:0x): DIG 767df955 ALONE (bool-corpus, fuse 1 + 101 tools, path direct_slab_union, OCCT 11.3 s,
  OCCT valid, 350 F) within ONE gate cycle; bar = result equal to OCCT/live. If the sliver layer doesn't fall in the
  box, close it too and write down why. The rest of "two edges" CLOSED as left to OCCT (table below).
  Found: section 1072 (exact ruling x=0.013 on cylinder face 21) runs along input edge [46,61] (args 3,4; tolerant,
  4.5 um slanted); new vertex v420 (tol 0) splits the edge 4.47 um off the section, not the section -> they overlap
  then part. Probe fix NOSHAPE_TWOFIX (split_params: !at_ends -> reach max(band); band 8.4e-6) clears it, then
  "a non-manifold result": at 4 symmetric corners a 0.5 mm triangle: section piece v416->v35 (0.52 mm) vs tool edges
  v35->v47 (0.5 mm, args 5) + v47->v416 (0.144 mm) — each side's face uses a different path. Next: why the cylinder
  face's section and the tool's edges differ there (which tool faces, whether OCCT's section follows the tool
  edges), then a narrow fix (TWOFIX is global: gate risk). ce16 with TWOFIX -> "a point near two vertices".
  Probe: bool-mt (diff saved /root/bool-scratch/bool-mt-probe-twoedges.diff: TWOPROBE in arrange.rs + regions caller,
  NMPROBE at the first non-manifold check, TWOFIX), .probe-two.sh on ymini (NOSHAPE_RB_HOST=ymini rb.sh), cases in
  ymini ~/noshape-host/bool-keep/two (+ local /root/bool-scratch/two, 24 newest files).
- VOLUME SWITCH 26dff4edb9 + 1138036905 queued as 3a1d4b39 (12-13 05:xx); after it lands remove worktree
  bool-volume.
- Probe tree bool-mt (never land): main + core's dump-hook patch + crash_inputs probes (NOSHAPE_REPLAY_DESCRIBE /
  GRAZE, seam_split_probe); old 1663/2729 probe diff saved in /root/bool-scratch/bool-mt-probe-1663-2729.diff.
  bool-winfix: old probe prints. Crate tests on ymini (lead); gates on vibe2.

## PREVIOUS RESUME (12-13 04:19)
- 04:19 STATE: Windows run 49061740364 = SUCCESS (disc e2e ok on Windows); Linux (vibex9) 49 kernel Shell + e2e ok.
  The stack 8d7e191bf2 lands on its gate's PASS alone now (unit bool-gate-stack, still waiting for core's gate).
- 1663 COMMITTED fdf002e518 (bool-1663). T2 shell: 2 fails, both PRE-EXISTING on main (std_oracle::shell_regenerates_
  as_std "too thick" highlight ["entities"] vs std [], and the known-ignored shell_after_chamfer_patch). Gate queued:
  unit bool-gate-1663 (starts after bool-gate-stack) -> /root/bool-scratch/gate-1663.out; land on PASS.
- 2729 CLOSED (lead accepted 04:1x): not a Shell bug. Same faces as OCCT-input; exact 25340.89369575 (analytic);
  mass_properties exact, only volume() (adaptive 1e-7) reads 25340.928. Sweeps/compares use mass_properties; volume()
  stays. Lead's condition: user-facing reads -> mass_properties in a small commit: DONE 26dff4edb9 (worktree
  bool-volume: Measure volume measure.rs:665, assembly mass props analysis.rs:890/980, CLI parts/member_json query.rs
  168/293). Tests: unit bool-vol-t -> /root/bool-scratch/t-vol.out; on ok rebase + land.sh (no gate: no brep/shell
  code). Not switched (internal / FS): interference volume (analysis.rs:93), custom evaluate.rs evVolume/props.
- 2115 (real: precise volume 22711.891 too; live 22780.185, 22 F vs ours 25): slabs: 15 tools, union 22761.6 (<live!),
  common 22711.9 valid 0, unify broke framed+unframed, result valid via heal. Probe running: unit bool-probe-2115
  (vibex9, after bool-vol-t) -> /root/bool-scratch/probe-2115b.out (our vs OCCT Boolean in the slab path). Faces dump:
  /root/bool-scratch/probe-2115-1213.out.
- bool-winfix has an UNCOMMITTED probe print in kernel tests/shell.rs (dumped_shell_probe out faces/volumes): never
  commit; tree goes after the stack lands.
- P0 WINDOWS CI (lead 12-13 03:2x): CI 49047991848 (694e591f) Windows Test 3 failed e2e::shell_of_a_disc_with_a_boss_
  and_a_block_fills_its_corners_on_both_booleans: OCCT path 28 (a60da6de30 worked; macOS green), ours 43. CAUSE (probe
  run 49058791716, branch bool-winprobe = probe prints + kernel-os.yml probe job, NEVER lands): ours falls back to
  OCCT's Boolean (our pieces unify 43 faces left apart, both OSes); on Windows the fallback's unify breaks both
  framings, and `back_to_kept()` restored our 43 before the heal (-> 29 -> unmerged unify -> 28). FIX 3984512dd6
  (bool-winfix): heal OCCT's broken result first (heal_before_kept), ours only if the heal fails.
- RULING (lead 03:4x): 05:00 cut skipped. ONE gate on the stack bool-599 = cab8e821aa (599) + 8d7e191bf2 (Windows fix
  cherry-picked): unit bool-gate-stack -> /root/bool-scratch/gate-stack.out (waits for core's gate on vibe2). LAND on
  PASS (rc 3) AND Windows run 49061740364 passing (unit bool-watch-win -> /root/bool-scratch/win-fix-run.out, ends
  WATCH-DONE; want "success" + ours 28). Land from bool-599: rebase, diff --stat, touch -c, land.sh. Target 17:00 cut.
  Then: delete remote branch bool-winprobe (git push origin --delete bool-winprobe); remove worktrees bool-winprobe,
  bool-winfix, bool-599 (+ vibe2/vibex9 ~/agents copies). Linux check of the fix: unit bool-winfix-t (vibex9) ->
  /root/bool-scratch/t-winfix.out (kernel shell:: + the e2e; want all ok, "OCCT's Boolean" then healed 28).
- 599 FIX cab8e821aa: the invalid half of a split closed face gets BRepLib::SameParameter + UpdateTolerances on a
  copy first, ShapeFix_Shape only as fallback: 10633.0347 (live 10633.0324); test tightened to +-0.005; 49 kernel
  Shell tests ok. 2729 (25340.928 vs live 25340.8937) and 2115 (22711.891 vs 22780.185) NOT this bug (no invalid
  piece): open, after 1663.
- 1663 (worktree bool-1663, uncommitted): shell_part's new post-check walls_thinner_than_asked (detail.rs: a face not
  on the part within (1e-3 t, 0.5 t) of the kept faces, box-prefiltered) + test kernel_robustness::
  a_shell_with_a_wall_thinner_than_asked_fails_as_live (input crates/model/tests/data/shell-sweep-1663-input.brep).
  12 model shell tests ok. T2 shell tests (live values) queued: unit bool-1663-t2 (vibex9) -> /root/bool-scratch/
  t-1663b.out. Then commit, gate (after the stack's gate), land. Path was slabs (probe-1663.out).
- POOL: 68a904ef47 PASSED, queued as ec64a557 (12-13 01:0x). After it lands remove worktree bool-pool + vibe2 copy.
  6a55ae8f: "differ" every run (288 vs 286 edges).
- IMPELLER 55-59 (reported to core 00:5x): Linux ours = OCCT on 55-58 exactly; 59 same 55F/142E, vol 0.9 ppm less
  (7.106422915e-5 vs OCCT 7.106429396e-5). Asked core for Mac dumps if the Mac differs.
- Macs usable again after 04:45 UTC (ruling 12-12 23:45). bool-mt = probe tree (diff /root/bool-scratch/
  bool-mt-probe-1213.diff + core's dump-hook patch + replay prints; never land). Scripts must sit in the worktree
  (.probe-*.sh) for rb.sh: tools/tiers/rb.sh.
- RULINGS cbd46c4dda (lead 12-12 23:5x): (1) 1663 kept building only if valid with the right walls, else fail as
  live; (2) 842/1813/1833: merge the extra face (P3, after check A); (3) check A first, then 2115/599/2729.
- LIVE SHELL SWEEP findings (live15in inputs vibe2 ~/agents/bool-keep/live15in/<seed>[r0]/input.brep|txt; r0 = the
  OCCT run's Shell input):
  - 1420: = live on main (12/16/8, 21824.262). DONE.
  - 1663 FAILS THE RULING'S BAR: valid, no self-intersection, but one result face (plane, 0.028 mm2 at
    (-10.21,-0.37,16.38) mm) lies 0.0404 mm from the input where the wall is 0.8467; 27 faces at 0 / 16 at t.
    Input has tiny faces there (0.002-0.09 mm2 near (-10.2,-0.3,16.3)). Next: probe-1663.sh (Shell debug + faces,
    in vibe2 bool-keep, not yet run) to see the path; then fail it (shell_part in model-core detail.rs has the
    post-checks: shell_is_whole etc.; a "face neither on the input nor >= t from it" check is the candidate).
  - 599: SHELL BUG, not Boolean. Ours and OCCT's inputs differ only in the cylinder's seam (ours x=-10.21, OCCT
    +10.21, both on a cut edge). Same input -> same Shell with either Boolean. With our seam the slab path's
    ShapeDivideClosed half is invalid -> "an invalid piece of a closed face fixed" (ShapeFix_Shape) -> the inner rim
    circle half is a deg-6 BSpline 56.0167 mm (exact 56.0146, tol 1e-5) -> 10632.785 vs live 10633.0324. OCCT's
    input: 10633.0336. split(2) also gives an invalid piece. Running: unit bool-probe-piece (probe-piece.sh ->
    /root/bool-scratch/probe-piece.out) prints the invalid piece's edges (3d/2d ranges, closed flag, BRepCheck
    statuses). Hypothesis: cut line edge 9 (x=-10.21, y -5.28..0) lies on u=0 with its pcurve in the wrong period;
    fix = shift that pcurve (ShapeFix_Wire::FixShifted on a copy) instead of ShapeFix_Shape. Test:
    shell::a_closed_faces_invalid_half_keeps_its_wall_in_either_face_order (tightened in bool-mt).
  - 2729: OCCT's input gives live's 25340.8937, ours 25340.928: same family as 599 (check the debug line).
  - 2115: NOT input: both inputs shell to 22711.891 (live 22780.185, 25 faces vs live 22): a Shell difference.
  - 842/1813/1833: our Boolean leaves 5 faces where OCCT/live have 4 (P3 merge, ruling 2).
- CHECK A (non-manifold; nm-run.out complete, 39 cases: 22 A, 13 B, 4 C). NOT CONVERGING, reason to report:
  the high-OCCT-time A cases are free-form near-coincidences / degenerate inputs that OCCT should keep:
  269c9e2e + 856a411e (same model: tool's 137 mm BSpline edge 0.2-70 um off the object's BSpline face; one tool
  face piece In, its neighbour Out), 4a71ecd0 / 62565707 (tool has a zero-area BSpline face), 09a77435 (tool =
  4 twisted BSpline faces), 5715b348 / 8f05aacf / ad986760 / 0ce60936 (NURBS edges). Planar ones are cheap
  (adccfe22/cadedff0/ee3ea0f6: tool cylinder face OnOpposite on the object's cylinder face 32, arc edge used 3x;
  40-75 ms each). Proposed to lead (not yet sent): write this down, move to "an internal face" (25 s / 2) after the
  Shell fixes. Scripts: vibe2 ~/agents/bool-keep/probe-v6.sh <cases> (edge-face + NMPROBE), probe-v3.sh.
- IMPELLER (core -> bool, lead's order 12-13 00:1x): c2-impeller-loft's 5 Booleans between split-30 and unify-31:
  vibe2 ~/agents/bool-keep/imp-bool/boolean-55..59.{brep,txt} (copied from vibex9 ~/agents/core-keep/imp-bool;
  compound = args then tools; 55/56 Cut, 57/58 Fuse, 59 Fuse 1 arg + 4 tools). Core's Linux replays ok+valid:
  55/56 6 F, 57/58 10 F, 59 55 F vol 7.106422915e-5 in 3.95 s. TODO: run each with NOSHAPE_BOOL_RUST=1 and 0
  (a probe test reading the compound + txt, set_rust_boolean, print vol/faces/valid/ms/last_rust_decline), compare
  to OCCT (and live if live2 has c2-impeller-loft). Core's replay hook (not needed): /root/core-scratch/
  boolean-dump-hook.patch. Core keeps the Mac half after 04:45. Reply to core (id in roster.md).
- RANKING (reported): real docs only. "a non-manifold result" 32 s / 40, "an internal face" 25 s / 2 (72-tool
  fuses corpus6 addb9a14c37868ab 13.8 s, corpus2 b25113011a6accb1 11.5 s), "two edges leave a vertex in one
  direction" 19 s / 10. vibe2 ~/agents/bool-keep/rank.py <replay.tsv>.
- 3558: core gates its clean commit after mine; my march fit not needed.
- SEED 18 FILLET low (live2 FILLET-CORNER-ORDER); 1819 617 topology only (low).

## Earlier today (kh Fillet 3, landed 14691be12d)
- THE FIX: Support::Extruded's feet (blend_section.rs foot()) by new Shape::surface_foot_near (geom.cpp
  face_surface_foot_near: Newton on the untrimmed surface from the last uv, no classifier; face_project_point_near
  refactored onto the same foot_near/near_face helpers). Before: 1624 of 1804 feet fell off the face (860 no foot at
  the face's uv clamp, 764 outside) into face_project_point, 0.3 ms each. T1 projection::surface_foot_near_past_a_
  swept_face passes (vibe2 release).
- RELEASE A/B (vibe2, alternated, f3r.sh A B): Fillet 3 A 1198/1213/1226 ms -> B 854/884/862 ms (live 11);
  Fillet 2 unchanged (~2.7 s, live 416); 31/32 match both. Same-binary old/new on vibex9: 1707 -> 1194 ms.
  Profile B (840-900 ms): boolean.rust.brep 9 calls 490-526 (the one big cut 380-395: sections_ahead 190-200 =
  14 B-spline x B-spline OCCT pairs, ~150 ms thread time each, no pair repeats across calls so no cache gains;
  boolean.rust.sections 160-190), split.ours 4 calls 210-220, bounding_box 43 calls 100-105, face_project_point
  130 calls 46-66. NOTE: the handoff's earlier "brep conversion 0.8 s" was the whole Boolean (conversion 2.5 ms).
- 19:10 B-spline pairs probed (/root/bool-scratch/f3-pairs-probe.diff, AHEADPAIR per OCCT pair): all touch (gap
  <1e-16, the spring lines); 5 of 24 give nothing past the shared edge (<60 ms wall). split.ours 215 / boxes 100 each
  under the 100 ms bar. kh F3 CLOSED for bool (lead told): the rest needs core's round-end redesign (DECISIONS 12-09).
- After e4bc1969 lands: remove local worktree bool-f3 (vibe2 target already removed).
- core 18:0x: britatap F1's balls leave revolved face 5 onto G1 bridge patches 8/9; core makes the balls switch
  support at borders (direct build, no op_boolean). Re-check britatap F1 + kh F1 when core says it landed.
- Scripts (local /root/bool-scratch, copies in vibe2 + vibex9 ~/agents/bool-keep): f3b.sh <tag> (release ops build
  -> ~/tmp/bool/f3/<tag>-bin), f3r.sh <tags> (kh times alternated x3 + profiles), f3all2.sh, probe diff
  f3-probe.diff (FOOT/PNEARFALL/BRCALL/AHEADJOB prints).
- EARLIER (15:33): LANDED f815832c (731bd56c51), 8b2df1c3 (07b0278ee8), sliver-Shell T1 22b66934 (1c7d47a0ab; bool-shliver removed).
- DECLINES -> FILLETS (lead 12-11: free-form splitting justified where the OCCT cut is a big share). The 10 non-manifold
  cases: 856a411e + 269c9e2e = knifehandle Fillet 1; ad98 = knifehandle Fillet 3; 5715b348 = britatap Fillet 1;
  345139a4 = impeller "Fillet Bohrungssitz Ansaugflasch"; other 5 = old test parts (not in parity or tests/perf docs).
  Live (live2, live/bool/declines-1211/LIVE.md): kh F1 211, F2 496, F3 12, britatap F1 38, impeller 247 ms.
  Release profiles (vibex9 ~/tmp/bool/rec4/<model>.prof, rec4.sh): op_boolean is 70-83% of each fillet (britatap F1
  14.6 of 17.6 s; kh F1 3.2 of 4.0; impeller 4.6 of 6.6; kh F3 mostly our own Boolean + split.ours). Core's share
  (props_volume estimates, unify) sent to core 65f6ad8f; lead told.
  britatap F1's cut (blend_section.rs:2336 tools_touch; case vibex9 agents/bool-keep/bt1, probe bt1.sh): the
  section-blend tools are tangent to target B-spline face 4 and 30-340 um off its edges (SEDGENO probe in get_sedge),
  OCCT's section 0.11 mm from the spring-line edge -> no Boolean can make them one. Core takes it (pcurve-fitted
  contact curve to 1e-6) after its pipe G1 land + singularities box.
  knifehandle F1's cut 856a (vibex9 agents/bool-keep/kh1, kh1.sh): same cause, the loft tool's edges 0.1-1.2 mm off
  OCCT's sections. Core (12-11 15:3x) rewrites the tool sides: contact curves as pcurves on the support (1e-6), contact
  faces trimmed from the target's own surfaces, only the blend face lofted (blend_section.rs ~1930 k::loft_tool); after
  its pipe G1 land, likely its next session; it tells bool when britatap F1 goes through our path. Lead told.
  NEXT: knifehandle Fillet 3 (1.8 s vs live 12 ms), all our own Boolean: 9 calls, boolean.rust.brep 0.8 s,
  sections_ahead 0.56 s, face_project_point_near 1800 calls 0.56 s, split.ours 0.39 s (profile vibex9
  ~/tmp/bool/rec4/c2-surf-workshop-knifehandle.prof line ~181; rerun rec4.sh). Record its cuts (rec2.sh pattern) and
  replay them alone to profile.
- Diagnostic worktree bool-p0 (never commit; also SEDGENO/NPAIR/ALONG/DECLFACE probes): SHELLWHY prints in shell_part, DECLWHY prints at the 3 non-manifold
  declines (boolean.rs ~8215/8233/8276), FEATSTART (regen/mod.rs) + RECCASE (bool_corpus.rs) prints.
- Owed: Mac occt-fma cleanup.

## NEXT (lead 12-11 00:0x): live-vs-ours Shell/Boolean doc diffs, real documents first
- 12-11 01:04 pdiff.out on main: first differences unchanged (fan-blade/gamma/wire-clip Boolean 2 = held P3s
  BOOL-FAN-OFFSET-SLIVER-EDGES, BOOL-GAMMA-2UM-ROUND-SNAP; curve-pattern CP1 0.016 mm3, not a Boolean). IN FLIGHT:
  unit bool-pdiff2 (pdiff2.sh: every differing feature) -> /root/bool-scratch/pdiff2.out, queued on vibex9's slot
  since 01:06. DONE 04:10: only the held P3s (fan-blade/gamma Boolean 2) + curve-pattern CP1 (not a Boolean).
- PARITY DIFFS (core's run /root/core-scratch/pall-base.cmp; rerun on the current green first): fan-blade Boolean 2
  (56/139/84 vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0
  mm3), curve-pattern Curve pattern 1 (0.016 mm3). cf-surface-pattern SP3 stays parked (nurbs x sphere = OCCT's).
  Worktree bool-pdiff; probe via vibex9 agents/bool-keep/pdiff.sh <docs> (NOSHAPE_PARITY_ONLY) ->
  /root/bool-scratch/pdiff.out.
- Fuzz shells 8b2df1c3 / f815832c: already as live on main (07b0278ee8, 731bd56c51).
- J QUEUED 70d98d11 (12-11 19:34): feature_add runs a Remove / Intersect given without booleanScope in the dialog's
  steps (selections on defaults, operation, rest); e2e a_remove_given_a_direction_that_misses_keeps_the_merge_scope_
  of_the_add; ops e2e 379/379 (vibe2). Wider staging (any op) broke the collar-New and mirrored-disc tests. After it
  lands: rm local worktree bool-j + vibe2 ~/agents/bool-j.
- NEXT: done 12-12 (shell sweep sent to live, fixes in RESUME; big seeds judged). Now the lead's 12-01 NEXT ranking.
- Pending docs: SCORE row from /root/lead-scratch/bool-share/<date>*.txt (every 2 days 03:10 UTC on vibe2).

## Parked (lead)
- Grazing sections (a section touching a face edge near-tangent; re-parked 12-07, see RESUME): genesis fillet "3"'s 1+16 cut (74a0cf6c, cbe9def1), impeller Bohrungssitz cut e9fce85c, 4fa221df (sliver pieces 0.5-1.4 um off the
  bound, tol 12 um, OCCT 2.6 s), 8bcb1d20, 674f398f; britatap Fillet 1, Halter, genesis 1+30 fuses.
- nurbs x sphere sections stay OCCT's for good (cf-surface-pattern SP3: live 131/387/258, ours with them 129/382/255).
- knifehandle Fillet 1: the trimmed round (DECISIONS cdbe49cf21), core's.
- BOOL-COAXIAL-HOLE-CUT P3 (a04711 Extrude 4: OCCT leaves Part 3 whole and non-manifold; live 9/22/15).
- Ball 9 (a) and Ex14/Ex15 of a04711 (isaac 127/129 > live's 126).
- Short section from a corner (parity56, 30 cases of one doc's pattern cuts, OCCT 250-500 ms): OCCT's stub C->P
  6-18 um; a join needs rust_boolean.cpp's edge_section to rebuild section edges by more than OCCT's curve id.
- "two edges leave a vertex in one direction" CLOSED as left to OCCT (lead 12-13 09:0x) except 767d (NOW above). 12 gate
  cases (gate TSVs), each a micrometre misfit, no common fix:
  | cases | cause | OCCT |
  | 11cc9211, dbc28f46 (bool-corpus fuse 1+4) | collinear input edges unsplit: a tol 8.7e-6 vertex 2.6 um off the chord | 0.57 s |
  | 2e097bff, 93930979 (parity56 fuse 1+1) | vertices 14 um apart unmerged, one tol 5.2e-5 | 3 ms |
  | 767df955 (fuse 1+101) | section vs tolerant edge (NOW) | 11.3 s |
  | ce16a730 (shfall fuse 1+42) | two sections ending 3.9 um apart; next "a point near two vertices" | 3.8 s |
  | 760a83ca (shfall fuse 1+25) | degenerate-edge pieces at a B-spline pole | 9.4 s |
  | 1ba3f24a, f516559d (fuse 1+40) | vertex tol 1e-4; OCCT invalid | 2.5/3.9 s |
  | 32069af5 (parity56 cut) | 1 um arc vs a long arc on a cylinder | 27 ms |
  | 711ad742 (cut) | section arc 1.6 um off an input arc's end | 23 ms |
  | fcc67670 (cut) | B-spline faces 2+3 (not probed) | 0.79 s |
- "an internal face" CLOSED (lead 12-13 08:4x): its 2 cases (corpus6 addb9a14, corpus2 b2511301, one fuse of 72 tools,
  internal faces in tools 10 + 22) decline next on "a tolerant input" (vertices to 2.1 mm) with them stripped; OCCT's
  result invalid in both.
- "a piece's point on another solid's face" (shfall: hex prisms 2.4-4.8 um off each other's planes), 0599 "a cylinder
  face without curved edges", 1234 "no point inside a face piece": left to OCCT.
- TANGENT-SECTION-MARCH P2 (impeller Flansch+Gehaeuse: extrusion touching an offset B-spline face; OCCT's by design).
- BOOL-TOL4-DRAFT-VOLUME, FAN-OFFSET-SLIVER, GAMMA-2UM-ROUND-SNAP, SURFACE-PATTERN-GRAZING-SLIVERS: P3 rows in TICKETS.
- Shell by_quadrics general trimming (SHELL-HANG thin walls): after the Boolean declines.

## NEXT (lead 12-01)
The Boolean difference or decline costing real documents the most (corpus or parity56, by features blocked or OCCT
seconds lost). A decline costs only speed (OCCT gives the result): work one only if it is in a user or corpus document
and OCCT takes >= 0.5 s there, time-boxed. Survey: the decline ranking above, or the gate's replay TSVs (vibex8
~/agents/bool-gate/cache/*-replay.tsv: case, path, reason, OCCT ms) grouped by reason.

## How to run
- Worktrees (/root/projects/noshape-wt): bool-mt (the one Mac tree, synced by rb.sh to ymini2), bool-<topic> per fix,
  removed by exact path once landed. Probe diffs (never commit) in /root/bool-scratch (mt-probe-*.diff).
- Mac: `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-main.sh bash tools/<script>` from bool-mt; per-feature timing:
  NOSHAPE_PARITY_ONLY=<model> on a release ops test build prints "  <feature>: N ms, live M ms" (kh-tan.sh pattern).
  Replay a case dir with the Mac kernel binary: ~/noshape-host/bool-keep/why-mac.sh.
- Probe a corpus case: scripts vibex8 ~/agents/bool-keep/b26q*.sh, p620-fix.sh (env NOSHAPE_B26_DIR=<corpus dir>
  NOSHAPE_B26_CASE=<hash> NOSHAPE_B26_HEAD=1 NOSHAPE_B26_RES=1 cargo test --release -p noshape-kernel --test all
  bool_replay::probe_b26 -- --ignored --nocapture; prints path, decline, counts, volume, ours vs OCCT). Run through
  `NOSHAPE_RB_HOST=vibex8 tools/tiers/rb.sh bash /home/ngyekta/agents/bool-keep/<script>` (remote paths: rb.sh drops
  env prefixes, use `rb.sh env A=b bash <script>`) inside a systemd-run unit.
- Corpora: vibex8 ~/agents/bool-corpora/<corpus>/<hash>.brep + .txt (op, counts, volume, OCCT ms, path).
- Gate: a copy of the tree's tools/bool/gate.sh run with `<sha> --host vibe2` (env GATE_HERE=<wt>/tools/bool) as a
  systemd-run unit bool-gate-<topic> -> /root/bool-scratch/gate-<topic>.out ("GATE DONE rc N"; rc 3 = VERDICT CHECK,
  knurls not run, accepted). One gate at a time. Exceptions: tools/bool/gate-host.py REPLAY_EXCEPTIONS (case hash -> reason citing a live capture; lead
  approves). Cached TSVs compare: ssh vibex8 'cd ~/agents/bool-gate && python3 bin/gate-host.py cmpfiles <a> <b>'.
- T1s: bool_patterns:: on vibex8 (agents/bool-keep/bpat.sh; "rc 0" + "test result: ok"); Mac kernel + brep crate tests
  before land.sh when the Mac slot is free.
- Land: `git diff --stat $(git merge-base origin/main HEAD) HEAD`; `git diff --name-only origin/main HEAD | xargs touch
  -c`; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`. Never poll --status. Handoff edits land alone (docs-only,
  own worktree).
- Hosts (vibex8 gone 12-09): gates on vibe2 (`free -g` >= 15 GB first; the land queue is there too), crate tests and
  probes on vibex9 (`NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`),
  Mac runs from bool-mt via `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash
  /Users/yekta/noshape-host/bool-keep/<s>`. Older vibex8 paths below moved with the corpora to vibe2/vibex9. Long runs
  as systemd-run units. Delete probe / A-B binaries after use. Agent ids only from /root/lead-scratch/roster.md.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay NOSHAPE_BOOL_CORPUS=<dir>
  bool_replay::bool_corpus_replay --ignored (prints each case's path and decline).
