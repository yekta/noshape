# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-20 11:2x UTC.

## RESUME HERE (12-20 11:2x UTC)
- ORDER (lead 11:2x): bool-lip gate+land -> bool-rr (stage 1) gate+land; meanwhile 2ada6f's extra face (#3); then
  core's #47 cut (lead (a), below).
- LANDS: tor26 queued c3aca981 (gate rc 3 knurl-only: replay 4906 -> 4906, model suite 164 -> 164, shells 4 -> 4
  differing, 3 now as OCCT's; 17:00 cut if 3-OS green by 15:30). After it lands: remove worktree bool-tor26 + host
  copies. ho77 LANDED c122985817.
- GATE bool-lip: 483c805562 (rebased on main, tor26 under it), unit bool-gate-lip, /root/bool-scratch/gate-lip.out
  (started 10:21, ~4 h). g++-13 PASSED (rc 0). Clean -> rebase (tor26 drops out once landed), touch -c, land.sh unit
  bool-land-lip; close TICKETS row SHELL-LIP-BEHIND-REMOVED-FACES. Fix: shallow_openings turned a removed face with
  < t of material behind it into a kept wall; now it stays removed when another removed face opens. 1b21da33 -> 49
  faces, 18598.685 (live 49, 18598.695). T1 shell_opens_a_shallow_removed_face_beside_another.
- THEN bool-rr a9f53156df (stage 1, on ccf7fcd4df = lip before rebase; rebase onto main after lip lands): quadrics,
  two removed faces sharing an edge (convex ends): the edge keeps a piece from each end with a kept face up to the
  corner (kept offset ∩ both removed surfaces), rims = one merged loop. T1s shell_box_opened_on_two_adjacent_faces /
  _on_three_faces_at_a_corner; kernel shell:: 59 pass. Moves no corpus case (lead: land anyway). Gate like lip
  (gate-v4.sh bool-rr <sha> rr) + g++-13. bool-rr is clean (stage 3 WIP removed). Scripts: .lp9.sh (9 cases, P=),
  .one.sh <case prefix> (build + one case's route log), .rrk.sh (shell:: T1s).
- #47 CUT (core, lead (a), after stage 3 = now after 2ada6f): c2-impeller-loft Fillet Bohrungssitz, ~830 ms in one
  section_blend Cut (OCCT 321 wrong + wrong_cut 239 + fuzzy retry 272; live's whole feature 246 ms). Input vibe2
  ~/agents/core-keep/imp47-cut/19fcd826df62cc26.{bin,brep,txt} (cut, 1 object 123 faces, 2 tools, tools_touch;
  recorded result = OCCT's wrong first one, volume unchanged 117535.005 mm³; the fuzzy retry's is right). Step 1: run
  it through noshape's Boolean, find the decline (expected: the torus cutter grazing the 2 mm boss's plane floor, a
  tangent section). If plane ⟂ torus axis at a minor radius: add the tangent circle (radius major) analytically, ~½
  day + gate; B-spline/tilted contact -> stays OCCT's (tell core: fuzzy first / skip wrong_cut).
- COINCIDENT OFFSETS PARKED (lead 11:2x; 4 cases, all fuzz, all shelled at exactly half a wall): 26e07a19 (2 mm walls,
  t 1), 08f5, 1b21da33 family's concave ends (1 mm end walls at t 1, offset ON the outer face; stage 2 skipped; also
  13655d43/c7ec1908), bf37be35 (1 mm walls y ±39/40, z ±19/20, x 59/60 and a 1 mm web at y 0, t 0.5: every wall's two
  inner offsets coincide; live's result is NOT hollow, 52 faces 40309.664). Stage 3 WIP (/root/bool-scratch/rr-stage3-
  wip.diff: plane-plane inward edges whose offset is a point -> gone + merged; rr rims allow gone edges; dbg prints of
  rr loops and of every bad wire's edges) gets bf37be35 past "an offset edge vanishes", then BRepCheck: 5 offset wires
  self-intersect (zero-width strips folding back, e.g. the x 0.5 end wall's). Older WIP /root/bool-scratch/quad-
  wip2.diff (26e07a19). Build it only if real documents show the case.
- Other stage-1 declines: b9283587 (t 0.1, already 44 ms on the offset route); 21497e46/82ac5e9a (vanishing edge,
  same family as bf37be35, not probed further); 50484ee4/8ec111cc (t 25 mm on ~40 mm parts: offsets cross).
- RANKING (lead 06:1x reply): 1b21da33 first (face then speed), then 2ada6f's extra face (#3). Top 5 sent 06:1x:
  1b21da33 4.4 s/48 f vs 22 ms/49; 26e07a19 1.3 s vs 14 ms (parked); 2ada6f 22 f vs 21; 08f5 fails (parked);
  impeller Shell Gehäuse 104 vs 29 ms (Mac). Model suite: no Boolean/Shell/Split error where live builds.
- QUADRICS PARKED (lead 03:2x, option a): 26e07a19 is 2 mm walls everywhere shelled at t 1: every wall's two inner
  offsets coincide (same blocker as 08f5; rare in real parts). WIP /root/bool-scratch/quad-wip2.diff (worktree
  bool-fast26, branch bool-quad, uncommitted, X_QD/XQAX probes in it): the vanishing-edge split-corner rule + a real fix:
  tangent_corner's circle plane moved along the axis by n_at(a)·axis·t (was the circle's own plane; wrong where the
  normals are axial: a round tangent to a flat top). Corpus probe (vibex9 ~/tmp/bool/axq): only 26e07a19 reaches that
  path, every case's result as tor26's -> NOT landed (lead: only with a case it fixes).
- NEXT (lead 03:5x): rank every Boolean and Shell case (corpus, parity56, qa user docs) by (1) ours errors/declines
  where live builds, (2) ours >= 100 ms and >= 2x live on a user action; send the top 5 with numbers, start on #1.
  Data so far: fuzz Shells live builds 4 of 8 (08f5 9 ms, 26e07a19 14 ms, 2ada6f 9 ms, ae90ae 7 ms; live shell-fuzz-1217
  index.md): ours fails 08f5 (coincident offsets, parked), 26e07a19 ok but ~1.3 s, 2ada6f 22 f vs live 21, ae90ae ok;
  1b21da33 ours 48 f vs live 49, ~4.4 s (Mac) vs live 22 ms. qa user-doc statuses (compat/547d5f8e-status.jsonl):
  Shell errors only in fuzz docs (no live); c2-surf-workshop-singularities "Thicken - Successful" Ok again in 0.4.103.
  Per-feature timing run (189 model-suite docs, 0.4.103 CLI, 3 runs): /root/bool-scratch/ft/ftime.py + ftrank.py,
  vibe2 ~/tmp/bool/ft (m = saved docs, ft.jsonl out); started by a local wait after "GATE DONE" through ~/bin/slot
  (if not run: ssh vibe2 'cd ~/tmp/bool/ft && ~/bin/slot python3 ftime.py ~/tmp/bool/ft/noshape-cli ~/tmp/bool/ft/m
  ~/tmp/bool/ft/w 3 > ft.jsonl'), then scp ft.jsonl back, python3 /root/bool-scratch/ft/ftrank.py ft.jsonl. Note
  vibe2's load (land queue) in the report; re-time the top 5 alone.
- PROFILE (26e07a19): fuse = our Boolean ~460 ms (face_pair loop 175, OCCT sections ahead 108, edges_trial 40),
  placements 67, common ~100, unify ~70. Probe patch /root/bool-scratch/probe-ivp.patch; fp perf on vibex9
  (.proffp.sh, agg.py / callees.py). face_pair can't run whole in parallel (pairs add vertices in order; knurl note).
- Cause notes (26e07a19): the band is one 2e-5 (slab fuses keep the Boolean's one band; torus slabs and the faces
  sharing the part's fillet edges have 1e-5). Cause 1: ring slab's bore 10 um off a torus slab's corner edge (point
  taken In). Cause 2 (from cause 1's first fix): 41.7 um corner slivers' caps 19.5 um off a cylinder slab's cap edge
  taken On by lies_on. Common: an 11 um cone strip of the union (unsplit); the part's torus band z 8-9 a whole turn,
  its outline collapsed (seam once). WIP + X_NM probes: bool-exactt 095d6441f5, .xt.sh there.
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

## Earlier (12-13 14:0x UTC): 1663 stack LANDED
- LANDED: f19e627a (599 + Windows heal) as 6a861201 10:45; volume switch 3a1d4b39 (df314786c2). Worktrees bool-winprobe/
  winfix/599/volume, branch bool-winprobe, host copies removed (winfix probe diff /root/bool-scratch/bool-winfix-probe.diff).
- 1663 + 2115 + tolerance retry LANDED (c2fa9d2431, b3562394cf, 06ef6465e5); worktree bool-1663, vibe2 bool-1663-gate
  and ~/tmp/bool/shf removed. Was QUEUED 88ddf506 (12:28, bool-1663; lead: no re-gate). Gate PASS rc 3 (replay 4911->4910,
  models 157 = main, shells 2 vs main 3: abf39 now = OCCT). The -1 (shfall 7c92b1d0) = the retry re-running OUR Boolean at
  fuzzy 5e-7: ours declined there, last path read "declined" (in the app: OCCT fuzzy replaced ours). Fixed: keep_tolerances
  only when last_boolean_path() != "rust" (Mac: case taken again, T1 tolerance_growth ok); + clippy literal in kernel_robustness.
  AFTER IT LANDS: remove worktree bool-1663 + vibe2 ~/agents/bool-1663-gate; vibe2 ~/tmp/bool/shf (case + binary k) delete.
- 767df955 CLOSED (box, 10:22): three stacked layers, the third not ours to derive. (1) section 1072 vs input edge
  [46,61] 4.47 um apart (TWOFIX: section split reach max(band)). (2) then non-manifold: at each corner arg 3's cylinder
  face 21 and arg 5's B-spline face 36 (NOT one surface: 0.25 mm apart elsewhere) bound the same triangle (pieces
  48/82, same 3 edges, each 1.4 um off the other's face); each classed inside the other's solid, both dropped
  (LENSFIX: keep one -> taken). (3) then ours 342 F/797 E/465 V, 13430.504 mm3 vs OCCT 350/789/449, 13430.002: at 8
  of 16 corners (x 13/14/26/27 mm, y +-20, z +-8) OCCT keeps a small piece of arg 10/22/23/26's Face0 and merges our
  4.2 um vertex pairs into 12-26 um vertices; we bound that 0.5x0.5x0.25 mm corner by the other tool's surface (0.25
  mm off) -> +0.0625 mm3 each. Keeping the other lens piece moves 0.01 mm3 only. No live value (bool-corpus).
  Probe diff /root/bool-scratch/bool-mt-probe-767d-lens.diff (TWOPROBE, NMPROBE/NMPIECE/NMSURF, TWOFIX, LENSFIX);
  bool-mt .probe-two.sh on ymini; dumps ymini ~/noshape-host/bool-keep/lensout + /root/bool-scratch/lensout.
- FAN-OFFSET-SLIVER CLOSED again 12-13 10:26 (lead's box): live's 4 extra 0.7 um edges are Parasolid's placement
  of a near-tangent meeting, 46 deg round the R4 circle from ours and OCCT's; no rule yields it (TICKETS row). Case:
  vibe2 ~/tmp/bool/fan/one (recorded with NOSHAPE_RECORD_BOOLEANS on a parity run, NOSHAPE_PARITY_ONLY).
- GAMMA-2UM-ROUND-SNAP CLOSED 12-13 10:35 (lead's box): live's snap of the lower round onto the upper's surface (2.5 um,
  inside the STEP's 5e-6 uncertainty) is Parasolid's tolerant merge; OCCT's fuzzy 5e-6 (+68 mm3) and unify linear tolerance
  (no change) don't give it (TICKETS row). Probe: /root/bool-scratch/bin/usdtol.cpp (link: g++ 15, --start-group libTK*.a);
  bool-mt brep_replay.rs SHOW_OCCT prints OCCT's unified counts; cases vibe2 ~/tmp/bool/gam/{one,fz}.
- BOOL-COAXIAL-HOLE-CUT CLOSED 12-13 12:5x (box): four stacked near-tangent layers, each a ~2 um reach past ours (TICKETS
  row has them). Linux OCCT leaves Part 3 whole at fuzzy 0..5e-6 (serial/OBB too), 9/21/14 at 1e-5; Mac right. Probe diff
  /root/bool-scratch/bool-mt-probe-coax-layers.diff (ARCMID, ANAEE/ANAEE10 section-edge reach, DUMPFACE/CYCPROBE region
  dump), script /root/bool-scratch/probe-coax.sh, OCCT probe /root/bool-scratch/bin/cutfz.cpp (fuzzy list; SERIAL/OBB/GLUE).
  Cleanup: vibe2 ~/tmp/bool/coax (ops binary, rec/, one/, faces, cutfz), ymini ~/noshape-host/bool-keep/coax + shf.
- TANGENT-SECTION-MARCH CLOSED 12-13 13:1x (box; TICKETS row): ours traces OCCT's 4 curves only with the tangent gate
  at 1e-4 (now 1e-2), then the pair still has a 4 mm section along the housing's top edge (the along-edges class): two
  lead rules for one pair. Case ymini ~/noshape-host/bool-keep/tan/one (5fc7ca84cdc683ec; its Boolean: ours 19/53 vs
  OCCT 15/43 unified, the app's path rust = live at that feature); vibe2 ~/tmp/bool/tan (rec/, delete when done).
  Probe scripts /root/bool-scratch/.probe-tan{,2,3}.sh, diff /root/bool-scratch/bool-mt-probe-tan.diff.
- TANGENT-SECTION-MARCH: lead 12-13 13:2x "keep it closed".
- NEXT (lead 12-13 14:0x): real-document Shell speed. RANKING DONE (shellrank.py: feature_list regen_ms + NOSHAPE_SHELL_DEBUG
  paths over qa's 190 + 8 private docs, /root/bool-scratch/shellrank.txt): real docs have NO hang / OCCT fallback; slowest
  impeller "Shell Gehäuse" 3.0 s vs live 29 ms (only 0.55 s in its quadrics path: the rest is outside the path timer,
  pre-checks in op_shell_solid_unbudgeted or ops-side), rings Shell 1 2.1 s (quadrics 1.25 s, no live time),
  parting-line 0.44 s (live 13), snap-hook 0.38 s (live 6); vibex9 ~3x loaded. IN FLIGHT: Mac release re-time, unit
  bool-shtime-mac (bool-mt reset to main c2fa9d2431, probes saved /root/bool-scratch/bool-mt-probe-1213-1330.diff),
  script ymini ~/noshape-host/bool-keep/shtime-mac.sh -> /root/bool-scratch/shtime-mac.out (3 runs each: Shell rows ours
  vs live + path times; outputs ymini ~/noshape-host/tmp/bool-sh/). Then profile where Gehäuse's 2.5 s go (Mac sample or
  laps around the pre-checks), fix, then rings Shell 1. Bar = live/OCCT result, gate unchanged, one-gate box.
- Fail chain PARKED (lead 12-13 14:0x): TICKETS SHELL-SLAB-FAIL-CHAIN (class breakdown, parallel-fuse numbers). Revisit
  (b) = by_quadrics collapsing-fillet trimming after the real-doc speed, with live2 STEP captures of cli-draft-hang Shell 4
  and cli-shell-gpf Shell 3. Tools: vibe2 ~/agents/bool-keep/kbin-sh (release kernel tests, main), shprobe.sh,
  slabstat.sh, slabfail.sh; dumped Shells vibe2 ~/tmp/bool/shc; fuse probes ~/tmp/bool/fusepairs, fuseall(p).
  Sweep rerun with Shell times: vibe2 ~/tmp/bool/ssw (1135 Shells: 271 slabs, 14 FAIL, 69 >= 1 s, worst 32 s).
  Cleanup when done: vibe2 ~/tmp/bool/{tan,coax,shc,ssw,tl4,sr*}, kbin-sh; vibex9 ~/tmp/bool; ymini bool-keep/tan.
- Recording a doc's Booleans: copy the gate's ops test binary (vibe2 ~/agents/<wt>-gate/target/release/deps/all-* that
  lists parity::parity_models), run NOSHAPE_PARITY_MODELS=/home/ngyekta/parity/models NOSHAPE_PARITY_ONLY=<doc>
  NOSHAPE_RECORD_BOOLEANS=<dir> <bin> parity::parity_models --exact --ignored --nocapture --test-threads=1; replay with
  the kernel all-* (brep_replay::brep_corpus_replay, NOSHAPE_BOOL_CORPUS=<dir>). Delete the copied binaries after.
- 842/1813/1833, "an internal face", "two edges" CLOSED (tables under Parked).
- Probe tree bool-mt (never land): main + core's dump-hook patch + crash_inputs probes + the 767d probe; older diffs
  /root/bool-scratch/bool-mt-probe-{1663-2729,twoedges}.diff. Crate tests on ymini (lead); gates on vibe2.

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
