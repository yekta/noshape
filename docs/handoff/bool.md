# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-21 21:24 UTC.

## RESUME HERE (12-21 21:24 UTC, before a compaction)
1. 34128ac8 + bdf2 = 4a258f2ef1 (branch bool-pinch). Corpus, round trip, g++-13, Mac T1s pass; GATE STILL RUNNING (unit
   bool-gate-pinch2, /root/bool-scratch/gate-pinch2.out; replays done, in its knurls part 20:53). On "VERDICT PASS" and
   "GATE DONE rc 0": bool-twot to bool-pinch, rebase origin/main, check the stat, touch -c, land.sh as unit
   bool-land-pinch, send the lead the rc.
2. ACCEPTANCE CHECK = ffba276c5e (branch bool-accept, in bool-twot; not queued to land). Our direct path declines a
   result with an open edge (rust_boolean.cpp has_open_edge; edges INTERNAL to a face don't count: they moved shell
   8b2df1c30cfd75db by 6e-9 at first) or a cut that has a tool's face at its object's volume. boolean.rs
   cut_takes_too_much: a cut by either kernel taking more than its tools' volume runs OCCT's, then fuzzy 1e-6 / 1e-5 /
   5e-5, then errors (volume_change exact: the estimate read +63 mm3 where 53 were lost). 3 T1s in crash_inputs.rs ok
   on the Mac. The 6165.904 cut (ymini2 bool-keep/uf3old tool3, unify off) now gives 6215.119. Shell corpus: 211/211
   as main, 0 firings (acc2-corp-new vs acc-corp-parent in /root/bool-scratch/chk).
   NOT READY, ITS GATE STOPPED before it began (unit bool-gate-accept; nothing of it ran). Core's FLIPPED cut (ymini2
   ~/noshape-host/tmp/uf3dump-flip) still gets through: every bad result there is OCCT'S, not ours. Ours declines all
   of them for reasons it had before ("a non-manifold result", "a piece's point on another solid's face"), and the new
   open-edge and unchanged-volume rules look at our direct path only. OCCT's, all "valid", returned to the caller:
     all 4 tools: path occt_fused_tools, 20-21 f, 7 OPEN edges, volume change -0.0006 mm3 (core's case)
     tool0: 4 open, change 0; tool1: 1 open, the cut ADDS 4.38 mm3; tool3: 1 open, ADDS 13.70 mm3; tool2: fine
   FIX FIRST: in boolean_once put every cut's result, whichever kernel's, through the same rules: an open edge where
   the inputs have none, a volume that grew, an unchanged volume with a tool's face; then the fuzzy retries, then the
   error. A T1 for each. The over-cut (uf3old tool3) is right in all 16 runs (-3.878); no T1 is that case itself.
   Also seen: uf3old with all 4 tools at once is INVALID with 3 open edges (-53.09 / -85.01 mm3 by unify), returned
   too. Probe: git apply /root/bool-scratch/uf3p-probe.diff (never commit), .uf3p.sh in bool-twot via rb.sh on ymini2;
   output /root/bool-scratch/uf3p-new.log.
   THEN: shell corpus again, g++-13 (.gcc13.sh on vibe2), the gate (gate-v4.sh, topic accept), land. The STEP round trip
   wasn't run: its probe is on bool-pinch, not on main.
3. SHELL S1, S2, S3 (lead 14:2x, ~5-6 days, DECISIONS 6c095a227a): S1 (~1.5 d) a free-form face whose offset collapses
   everywhere is dropped, its neighbours' offsets meet; S2 (~2.5-3 d) a partial fold trimmed at its self-intersection in
   the face's slab; S3 (~1 d) early stop. Each gated; the corpus changes only on newly built cases. Test on the symmetric
   2 mm stand-in (NOSHAPE_UF3_FIL=sym) until core's asym fillet lands: at 2.5 mm the 2 mm fillet faces fold (k 0.499/mm)
   and the tube; at 1.5 only the tube (1.487). Live builds 2.5, refuses 1.5. Probe parked/bool-uf3 (fd71d3b6b3).
- DELETE FACE 2 LANDED 15d60c5fa9. Its cleanup is due once gates pinch2 AND accept end (both use bool-twot-gate): remove
  worktree bool-twot-gate and its ~/agents copy on vibe2 / the Mac.
- OCCT CACHE (vibe2 ~/agents/bool-gate/occt): 97 directories deleted 12-21 (21.9 GB; list ~/agents/bool-keep/
  occt-pruned-1221.txt), the 4 of the current fingerprint 8e0891a79020 kept, and k-1 (empty, maker unknown). gate.sh now
  keeps the 6 newest: QUEUED 1a556c58. LEAD: it must never delete a cache a running OR QUEUED gate
  uses, even past the 6 newest (now only the running gate's own two keys are safe); check the first real gate with it. A gate started from a worktree without it doesn't prune.
- Long runs as systemd units (a session restart at ~20:18 killed the background ones).

## EARLIER (12-21 13:45 UTC)
- LANDED d1dc87525d (exact-2t touch), CLASSIFY 36b65eb3b4. VOLUME BOUNDS CLOSED (3412 and ae90 both inside live's
  massproperties bounds).
- DELETE FACE 2 (081747a6dc, delete_edge_feature in op_defeature; Mac release 142 -> 44 ms, live 11; parity output as
  the OCCT path): GATE RUNNING since 10:03, unit bool-gate-def, /root/bool-scratch/gate-def.out (suites + saved
  done, replays running). On pass: requeue from a checkout of 081747a6dc (bool-twot-gate or a fresh tree, NOT
  bool-pinch), rebase (2ce13ce4 drops: landed as 36b65eb3b4), land.sh as unit bool-land-def, send the lead the rc.
- ORDER (lead 12-21 13:4x, DECISIONS 6c095a227a): 1 land 34128ac8 + bdf2 (regression); 2 USER-FLOW-3 probe with
  Draft 1, Move face 1, Fillet 1, shelled at 2.5 and 1.5 mm; 3 SHELL-TRIM-FOLDED-OFFSET (P1): send the lead an
  estimate in days + staged plan BEFORE starting (each land gated, corpus changes only on newly built cases).
- 34128ac8 + bdf2: ONE COMMIT a9139e410b, branch bool-pinch (pushed WIP: parked/bool-pinch-wip = f61a4084b0), on
  origin/main 2638ac75c7, no Delete face 2. Debug stripped; the fold test reverted (goes with USER-FLOW-3). Parts:
  joined_pinches()/pinches_back() (coplanar faces touching only at loop-touch vertices joined for the routes,
  split restored on the result: 83 f as live, 3175.151 mm3, 115 ms); by_quadrics takes a periodic B-spline as a
  non-periodic copy; "seam meets a new edge" also searched a period over; bdf2 RULE: slabs record the union's
  tolerances before UpdateTolerances and, if the inward common comes back empty or invalid, restore them and retry
  the common (STEP round trip: 46151.067 mm3, 23 f, as direct). T1s shell::a_plane_split_where_its_loops_touch...
  and shell::a_shell_whose_slab_fuse_widens_a_vertex_builds_after_a_step_round_trip (fixture
  corpus-bdf2-input.brep, faces 5 + 9, 0.008 mm). TICKETS P1 SHELL-TRIM-FOLDED-OFFSET in the same commit.
  CHECKS: Mac kernel shell:: T1s running; vibe2 .chk2.sh (corpus with vs parent, round-trip corpus, model
  kernel_robustness::shell_) waiting for vibe2's slot -> /root/bool-scratch/chk2.out ("corpus differences:",
  "CHK2-DONE"); then .gcc13.sh on vibe2 (NOSHAPE_RB_HOST=vibe2 rb.sh bash .gcc13.sh), the gate on a9139e410b's full
  sha, rebase, land.sh. bool-twot must be back on bool-pinch for that (it is now on bool-uf3, see below).
- USER-FLOW-3 (uf3-live.json s352-457): Draft 1 (Top, 3 deg) on the BOX TOOL's +x and -y sides (Part 1), Move face
  1 2 mm on its +x side, Fillet 1 on the LOWER HALF's split face JWG at z 18 (asymmetric 2 / 1 mm), Shell 1 on that
  face JZS: 2.5 mm BUILDS in live (s453), 1.5 mm errors (s459). Live boxes: Part 2 (0,-22.2923,-4.1328)-(69.02,
  20.1751,18.05), Part 1 (26.126,-19.8848,0)-(36.2569,20.1751,12). So the swept tube's fold (exact bend r 1.487 mm
  at 14.04 9.07 3.86; an independent exact-sweep model 1.492 mm at 13.99 9.11 3.88) stays in the shelled part:
  live TRIMS folded offsets (DECISIONS 6c095a227a, supersedes 818fbda922's refusal). Probe: bool-twot branch
  bool-uf3 (from parked/bool-uf3), UNCOMMITTED edit in crates/model/tests/kernel_robustness.rs user_flow_3() adds
  the three features (thickness from NOSHAPE_UF3_T, default 2.5); Mac script .uf3m.sh runs 2.5 and 1.5 with
  NOSHAPE_SHELL_DEBUG=1 into ~/noshape-host/bool-keep/out/uf3-$th.out. Check the box tool's x max 36.254 (live
  36.2569) after the draft. Commit the edit on bool-uf3 before switching bool-twot back to bool-pinch.
- TRIM PLAN (thinking, not yet sent): pure ball erosion rounds the cavity at reflex edges where Parasolid keeps sharp
  intersected offsets, so the Shell = solid minus the union of face slabs, with a folded face's slab built validly
  (its offset trimmed at the self-intersection / swallowtail). Then the seam corner at 1.4 mm (quadrics stops at
  vertex (26.126, 7.45, 0): seam meets the slot's bottom corner) and the early stop for a thickness with no result.
- vibex9 UNREACHABLE since ~11:58 (ssh times out; the load ~35 cause unknown): builds on the Mac (ymini2), corpus
  and gates on vibe2 through ~/bin/slot.
- Other speed gaps seen (core's, fillets): impeller Fillet 3 674 vs 100, Fillet Flansch 566 vs 65, Chamfer
  Stevenrohr 119 vs 15 (Mac release 12-21).
- CLEANUP RULE (DECISIONS 949dbaaabf): same turn a change lands/drops, remove its worktree + ~/agents copies on
  vibe2/vibex9/Mac; parked work -> branch parked/<name>; <= 3 local trees (current, bool-handoff, bool-gate-base).
  Parked: parked/bool-exactt, parked/bool-fast26, parked/bool-lip, parked/bool-touch, parked/bool-speed2; the landed
  stale branches are deleted. Close TICKETS SHELL-LIP-BEHIND-REMOVED-FACES.
- RULE (lead 12-21): before queuing any Shell/Boolean change, the 211-case shell corpus with the change and its
  parent (sorted, all but time) + live-refused cases still refuse. Recipe: worktree .all.sh/.corp.sh (bool-twot):
  vibe2 ~/agents/bool-corpora/shellcorpus/cases, debug kernel test binary, shell::shell_corpus_probe, parent by
  swapping in `git show HEAD^:crates/kernel/cpp/shell.cpp`; vibe2's one slot is often free when vibex9's two are not.
- PARKED: 2dce92b4 (live seals a void at the exactly-t tie: keep our refusal; bool-lip X_EXACTT slabs 48 f 18607.785 vs
  live 49 f 18607.42). 4f39/5929 (lead 23:0x): live keeps the void AS IS inside the wall (4f39-faces.txt); bool-lip
  X_VOID (shell the filled part, cut the void back) builds 10 of the 18 live-refused void cases, so it needs an
  inside-the-wall test; blocker: the 38-slab fuse loses hole (20,-20)'s r8-r16 tube (tool23, the slope slab pierced
  by both holes). Shell Gehaeuse 104 vs 29 ms (under human scale).
- core's IMPORT-ANALYTIC (worktree core-ia) touches boolean.cpp: run bool's gate for it when core asks.
- sb3 LANDED (27f6f3f2b5, 91c85390f4); Windows P0 LANDED 6d12110b56; ho68 LANDED 792df9bfdb.
- EXACT-T containment (bool-exactt 5e9266dc01, opt-in X_DEDUPE): EXACT now (points only rule a tool out; cut by the
  bigger tools, in if what's left is films under 1e-3 t thick). 08f5: the same 11 of 34 dropped (the sampling was
  right there), union 9021.15, common 9020.3 invalid (live 9015.733): still fails. 26e07a19: only 4 of 73 truly in,
  and dropping them makes its common FAIL (it passes with all 73): so no dedupe by default; 08f5's problem is the
  fuse/common of the 23 left (a 1 mm wall at x 59-60 = 2t, slabs meeting on a plane; 2 inside-out union solids).
- slabg LANDED (e2433b3b84, 61c69370c6 ...); walls LANDED 6e4de3204e.
- NOW P2 SHELL-EXACT-T-WALLS (lead 12-19 07:0x; own worktree bool-exactt on f24a82e4c1, gate with the next batch
  after sb3 lands). Lead 12:5x: keep on the containment test; any change in faces or volume vs live needs a live check
  before landing. Live (shell-fuzz-1217 index.md): 08f5dc590ba5b8e8 t 0.5 face 9 -> 9015.733 mm3 33 f; 26e07a19 t 1
  face 3 -> 27430.013 38 f (ours equal already, but 32-52 s: slab tools 21 s + fuse 9 s; quadrics: "a tangent
  circle's corner not found"; lead: a gap to close before landing, time it against live in the same run). 08f5: a
  tray of 0.5 mm walls, the floor tilted 0.5-1.5; live hollows only the floor where > 1 mm. Ours fails (slabs 3475 mm3
  union). Found: every slab right; OCCT's fuse of them loses walls where slabs coincide (outer/inner faces' slabs of
  a t wall; the bosses' hole and outer cylinder halves, seams apart; corner fillers inside slabs). WIP 8da27e49be (X_
  probes): drop_contained_tools (boundary points of each tool in the union of bigger ones; 11 of 34 dropped) -> union
  9021 but the tree fuse's union invalid (void shells, slivers) and the common invalid. UNSOUND as is: on 26e07a19
  it drops 10 of 73 and gives 27410 mm3 74 f (boundary sampling misses what sticks out). X_SLAB_GROW, fuzzy, glue,
  biggest-first + dropping slivers: no help. Probe test shell::x_fuse_one_by_one (X_TOOLS=dumped tools, X_ORDER,
  X_ALL, X_PAIRS, X_FUZZY, X_GLUE); .xt.sh "<cases>" "<grow|->" [-n] [occt] (vibex9 ~/tmp/bool/xt). NEXT: a sound
  containment test (or fix the union: one fuse of the kept tools in good order gave 9022.01 + a -0.03 sliver), or
  quadrics taking coincident offsets (fails 08f5 "the wall is invalid" at 59.5 0 10.25).
- Worktrees: bool-exactt (WIP), bool-clip (gating), bool-tor26 (next gate), bool-sb3 (landed: remove), bool-handoff; branches bool-win2/bool-winfix stale. Removed
  16:3x (lead, disk 83%): bool-slabg(-gate), bool-walls, bool-ring, bool-mt, bool-batch (their dot-scripts gone).
- G++-13 RULE (lead 06:3x): compile kernel with g++-13 before EVERY land with C++ (vibex9 via rb.sh
  ~/agents/bool-keep/gcc13-sp.sh, own target deleted after).
- Scripts: /root/bool-scratch/svall.sh NAME (whole corpus on vibex9 -> ~/tmp/bool/NAME/cases.txt), ringt1.sh (shell
  T1s), slabperf.sh <case>. Cleanup later: vibex9 ~/tmp/bool/{ffs,sb3b,xt,sv8,sv8r,svin,slabg,fbt,rv,rvall,sb3}.
- SURVEY SENT (12-18 02:45, stack 7d152a3160). PARITY (9 models with a Shell, 12 Shells, Mac): 0 slab; quadrics 7
  (rings Shell 1 318 ms live -, impeller Gehaeuse 109 vs 29, parting-line 41 vs 13, snap-hook 21 vs 6, rest <= 5),
  regions 4 (<= 24 ms), offset 1. CORPUS (211, vibe2 x86 at load ~47, each case alone; 1b21 16.0 s there vs 4.4 Mac):
  slabs 60, regions 52, quadrics 18, offset 4, failed 77. Slab/offset >= 100 ms x86: 57 (170.8 s). Blockers [n, x86
  s]: wall invalid BRepCheck 32/22 small synthetic [17, 5.0]; corner offsets don't meet [9, 4.6]; collapsing fillet
  [7, 8.9]; free-form normal undefined/folds [7, 63.5]; offset edge vanishes = 1b21 family [5, 44.3]; sphere/torus/
  cone collapse [5, 5.6]; two removed faces meet [2, 33.1]; kept tangent to removed [2, 3.1]; flat rim [2, 2.3];
  offsets cross [1, 0.3]. Logs /root/bool-scratch/svlogs (per case), sv-corpus-an.py; vibe2 ~/tmp/bool/{sv,kbin-sv,
  svdocs} (delete when done); Mac outputs ~/noshape-host/tmp/bool-sv; qa docs run (sv-rank.py) NOT done (lead
  dropped it).
- Earlier: (B) PARKED (TICKETS SHELL-PARTIAL-VANISH-SLIVER, P2); IMPORT-SPLIT-PINCHED-FACE (P3, seams internal only).
- SPEED-SHELL-96-SLABS (12-18 00:20): 1b21 Mac 2.42 s; slabs: fuse_tree levels 100-240 ms each, common 548, unify 66;
  direct route needs (B) (X_FLAT_POINT experiment: gets past edge 15, then the sliver). bool-mt branch bool-mt-speed
  (X_FLAT_POINT / X_TREE_T probes, never land), bool-mt-exp older probes (branches kept; local worktree removed 12-19).
- Slab-route side finding ticketed: SHELL-SLABS-TILTED-STEP (P2).
- LIVE numbers (shell-fuzz-1217): 1b21 1 mm 49 f 18598.695; its picks 0.5 mm 73 f 15544.014, 0.1 mm 84 f 3170.947
  (all 22-27 ms); bf37 52 f 118 e 40309.664 (only 4.9 under the body's 40314.591: asked live2 whether it hollowed);
  34128 83 f 3174.773; 0f8 80 f 3178.177; ca43 80 f 3178.213 (9-36 ms). 0f8/ca43 are synthetic (core's fuzz seeds
  3000-3029, 11-01, byte-identical in /root/core-scratch/shellcorpus), STEPs in /root/bool-scratch/live-steps.
- Tickets landed: cb24e762db, 5f5c0fe5d2, c0479f3057 (SHELL-FAMILY-THIN, SHELL-FAMILY-REFUSED, SPEED-SHELL-96-SLABS);
  earlier SHELL-LIP-BEHIND-REMOVED-FACES, SHELL-TWO-VALENT-VERTEX (P2). Progress during a long Shell: pending.rs overlay
  after 900 ms (code read, not watched in the app).
- Mac tree bool-mt: detached 158529542e + accessor/T1 copies + probes + skip + X_NO_SPLIT_FREE + X_TREE_DUMP (old WIP
  saved /root/bool-scratch/bool-mt-old-1900.diff). Scripts .vs14 (1b21 laps), .vs15-18 (0.1 mm dumps / pair probe).
- Repro: Mac bool-mt scripts above; x86 bool-batch .x86m.sh (worktree removed 12-19; family + 1b21 picks at 0.5/0.1; needs the probes diff
  applied: apply, start rb.sh, revert after the sync). Family members other than 1b21/ea88/8690 only on vibe2/vibex9.
- Later: SHELL-TWO-VALENT-VERTEX, SHELL-LIP-BEHIND-REMOVED-FACES, SLAB-REDO-NEAR-EMPTY; cleanup worktrees bool-bench,
  Mac bool-keep dirs, vibex9 ~/tmp/bool (perf1.data), /root/bool-scratch/t31, vibe2 ~/tmp/bool c1-05/c1-01.
- TOOLS: Mac NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash <script> from bool-mt (write only under
  ~/noshape-host). Shell corpus: vibe2 ~/agents/bool-corpora/shellcorpus/cases (face numbers from 0).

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
- "two edges leave a vertex in one direction" CLOSED as left to OCCT (lead 12-13 09:0x; 767d after its box). 12 gate
  cases (gate TSVs), each a micrometre misfit, no common fix:
  | cases | cause | OCCT |
  | 11cc9211, dbc28f46 (bool-corpus fuse 1+4) | collinear input edges unsplit: a tol 8.7e-6 vertex 2.6 um off the chord | 0.57 s |
  | 2e097bff, 93930979 (parity56 fuse 1+1) | vertices 14 um apart unmerged, one tol 5.2e-5 | 3 ms |
  | 767df955 (fuse 1+101) | section vs tolerant edge, a B-spline/cylinder lens, OCCT's corner choice (RESUME) | 11.3 s |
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
