# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-22 08:08 UTC.

## RESUME HERE (12-22 08:08 UTC)
1. FIRST: SPEED-KNURL-DECLINED (P1; wanted for the 17:00 cut if on main and green by ~13:00). Worktree bool-twot (S1 is
   safe in parked/bool-s1), branch bool-knurl2 = origin/main; THE BISECT HOLDS THE WORKTREE: don't touch it till it ends.
   TWO causes, stacked:
   (a) FOUND: 1784650280 (12-03; boolean.rs "Within a B-spline section's own tolerance of its end: that end"). With that
       block off (vibe2) a_25_by_25_knurl is ours again, and every knurl / crossing / split / section test that finished
       passes (the two B94 ones, the_b94_diamond_knurl and the_b94_knurl_by_noshapes_boolean, hit my 100 s limit). The
       comment over the loop warns of just this. FIX WRITTEN, NOT BUILT: `python3 /root/bool-scratch/fix1.py` in a main
       checkout: the merge stays, except where the two sections' other faces have a section through that point too (it is
       split there on faces where neither ends). Check that 1784650280's own case keeps: parity document
       c2-surf-workshop-knifehandle, Fillet 2 split, 27 edges as live (gate-host.py's parity run, NOSHAPE_PARITY_ONLY);
       it has no kernel test: record one.
   (b) NOT FOUND: a_25_by_10_knurl still "a non-manifold result" with (a) off. Not ca45e817cc's parts (but its
       seeded_sections step count, 50 -> 400, wasn't switched), nor bd680e3b93's or
       dd1128092b's (switches, /root/bool-scratch/knurl-switches2.diff); 14c277481d is for fuses only, a cut never
       reaches it. v0.4.71 takes it with today's OCCT, so it is our code. BISECT: /root/bool-scratch/knb.sh, builds and
       runs on vibe2 (~2-3 min a step, 98 commits), log /root/bool-scratch/knb.out ("FIRST DECLINED <sha>" at the end,
       then the worktree is back on bool-knurl2), each step's output /root/bool-scratch/knb/<sha>.out. So far v0.4.71 ours,
       436680891c (12-06) declined. If it stopped, run it again (it starts over).
   qa's app times changed at v0.4.72, before (a): once both tests pass, time qa's knurl2.py on a release CLI too
   (/root/qa-scratch/bin/knurl2.py <cli> DIAMOND <out> 12.5 10 45 30 CP30, and 12.5 25 45 45 CP20).
   THEN: the T1 / timing check that fails when a knurl goes to OCCT. The declines come within 1-3 s. Dev build on
   vibe2, whole test: a_25_by_24_knurl 5 s, a_25_by_25_knurl 26 s; the 25x10's time when taken not measured yet. Then crate tests, g++-13 only if C++ changes, bool's gate WITH the knurls, land.
   HOW: in bool-twot `tools/tiers/rb.sh bash .knv.sh '<regex>'` (vibe2: all knurl tests + the two fuse cases + the regex's),
   `.knk.sh <test> <KSW>...` (one test under switch sets); copies in /root/bool-scratch. Macs: kn.sh, knmany.sh (their slots
   were held 10-20 min by others; vibe2's cargo wrapper was free).
2. T2-FUSE-TWO-CASES-INVALID (P2), public cases, copies in /root/tmp/bool/fuse2 (vibe2 ~/tmp/bool/fuse2, fuse3eb).
   - 3eb0efc59f048742 (10 tools, glue shift_checked) was recorded as path rust, 128 ms, 70 faces: OURS then, now "an invalid
     result", 933 ms by OCCT. Suspect 14c277481d (a pattern's checked fuse of < 16 copies goes on as the plain one):
     unproven. Its result at each bisect step after the first two or three is in the same /root/bool-scratch/knb/<sha>.out
     (line "3eb0efc5..."), those runs with (a) off.
   - 767df9552e31cb86 (101 tools): our decline is old and closed (archive, "767df955 CLOSED"); recorded by path
     direct_slab_union, valid; now occt_tree, invalid. Look at the OCCT side: which commit moved its path.
3. GATES
   - bool-accept f6d751c319 (parked/bool-accept, in bool-twot-gate): bool, parity and heavy
     parts' shards done by 07:14, still running 08:06, no verdict yet. Unit bool-gate-accept, /root/bool-scratch/gate-accept.out. On VERDICT PASS + rc 0:
     rebase, stat, touch -c, land.sh as a unit. BEFORE removing bool-twot-gate use its warm vibe2 target for the check's
     time cost (lead: sum over the corpus and the worst user document, in release): /root/bool-scratch/acc-time/patch.py
     <worktree>, docs.py <cli> <out> <doc>...; neither run yet. Then remove bool-twot-gate, its ~/agents copies on
     vibe2 / the Mac, parked/bool-accept. (The bad cuts were OCCT's: boolean.rs boolean_once checks every cut,
     impossible_cut and cut_differs, then fuzzy retries, then an error. 0 firings on the 211-case shell corpus.)
   - core-vol 064c345cc2 (core's exact volume) ON SPARK for the lead, unit bool-gate-corevol-spark since 05:32 (built 06:52, bool
     shards done by 08:06),
     /root/bool-scratch/gate-corevol-spark.out, behind others' spark jobs; report the verdict to the lead and core.
     Volume differences on cubic B-splines expected (core proves them). The 05:31 "doesn't build" was a dropped
     connection. spark's gate leaves out the Shell corpus: vibe2.
   - spark in general: `bash /root/bool-scratch/gate-spark.sh <full sha> <name>` as a unit. Baseline main 32bf6bb73 PASS;
     4,358 replay cases the same status as vibe2, 200 model documents the same. Both sides of a gate on spark, never
     against vibe2's. Shell S1's gate runs there; its Shell corpus on vibe2.
   - bool-gate-drop LANDED (0af1f6ae1b), its parked branch deleted. c3cd7003e8: rb.sh sends a waiting plain cargo run to the
     idlest of the Macs and spark; spark's slot no longer holds cargo runs. bool-handoff's tools are OLDER than main's on
     purpose while core-vol's gate reads rb.sh and gate-host.py there: move that worktree only once the gate is done.
4. SHELL S1 (then S2, S3; DECISIONS 6c095a227a). WIP parked/bool-s1 = b3a2c01265, branch bool-s1 (bool-twot holds the knurl now); it carries a
   cherry-pick of core-vol 064c345cc2: drop it when that lands. Crate tests, corpus, gate NOT run on it.
   Route: crates/kernel/cpp/shell_sheets.cpp, behind env NOSHAPE_SHELL_SHEETS; shell.cpp only includes and calls it.
   LIVE: /root/onshape-research/live/bool/shell-fold-1222/index.md. The studio (never the import, for what builds): with the
   fillet 1.0 3014.4244, 1.2 3509.7879, 1.4 3969.399 (41 f), 1.5-2.0 and 3.0 error, 2.5 5839.1578 (35 f); without the fillet 1.4
   3958.0337 (33 f), 2.5 5831.3879 (27 f). Our cases ARE the import: live on it 3013.6125 / 3508.2518 / 3968.3351.
   BUILD NOW (debug): box 0.4-2.5 as live less our box's own 0.196; nofil 0.5 1610.81, 1 3003.256, 1.4 3958.129, 1.5
   4174.504; fil 0.4 1315.21, 1.2 3511.704 (58 f), 1.4 3972.695 (71 f). fil 1.0 built (3014.72) until the 0.9 um rule.
   FOUND this session:
   - the corner between two folding fillets is solved as one shared edge followed across the fold (corner_of,
     end_at_mitres): along the solid's edge it doubles back;
   - live ends a folding offset ~0.9 um of the offset's own length short of the fold (0.81-1.02 measured, at 6 places) and
     the straight part leaves there along the tangent (before_fold, SHORT): the rim now 35.628 / 35.462 for live's
     35.630 / 35.465;
   - THE WALL IS RIGHT, THE TEST'S "Ok" VOLUME ISN'T: at 1.4 every inner face's area is within 0.25 mm2 of live's, and the
   wall by faces_volume_precise is closed (the same to 0.02 mm3 about 4 points 100 mm apart): 3968.810 at 1.4 (live on the
   import 3968.335), 3509.113 at 1.2 (3508.252), the part before 6205.328. The "Ok" number of the same shape is 3972.695 /
   3511.704 (nofil 1.4 and the box: both agree). BRepMesh leaves out parts of the offset faces, so it can't judge.
   NEXT: (a) why "Ok" (the probe's own volume, after the kernel's props) differs from faces_volume_precise by 3.9 / 2.6
   on the filleted cases: a user would read that number; and the 0.5-0.9 mm3 left; (b) fil 1.0 "a fold's edge not one" (the message now says why: by the sheet's
   side the fold goes back on itself); (c) 2.5: "an offsets' common line not found", gap 30.8 um at s 5.3586 (limit 25);
   then whether a thin real hollow is left in the hose where live has none: "decision needed"; (d) face counts (54-71 for
   live's 41: tube halves, strip + straight part, faces split by cells); the joined cavity reads BadOrientation; (e)
   partial folds (t 1.8-2), fil-3; (f) route order: sheets first only where a kept face folds, else last; history, strip
   UF3-TEMP and env switches, a real test for the T2 probe shell_fold_cases_dump, speed (4-10 s debug); (g) crate suites,
   Shell corpus with the change and its parent, live-refused cases, g++-13, gate, land. It fixes SHELL-FILLET-LOST (P1).
   THE RULE: drop where an offset folds (thickness x bend >= 1); the rest runs straight on along its tangent; a smooth
   edge by the opening, not folded: a wall hangs from the outline, t deep; all folded: the face leaves nothing.
   HOW (from any folder): syn.sh (syntax, g++-15 and 13), then `SV_LIMIT=112 bash /root/bool-scratch/svm.sh
   '/(fil-1|box-0.8)\.brep'` (Mac ymini2, ~60 s with its slot free) or svs.sh (spark); full log /root/bool-scratch/sv.out.
   Never two runs into sv.out at once.
5. After these, from qa (TICKETS 71a9b19916): T2-SPHERES-CURVED-CUT-DECLINED (P2, old), T2-GPF-SHELL3-VOLUME (P2: try it
   with 064c345cc2 first; the pin is our own v0.4.91), T2-BOOL-CORPUS-RECORDINGS (P3), the screw-thread test (P3: accept
   OCCT's refusal, 7617d940a1).
- Asked of the lead, unanswered: may the untraced corpus cases go to spark? Until then treated as private.
- DELETE FACE 2 LANDED 15d60c5fa9. Its cleanup is due once gate accept ends (it uses bool-twot-gate): remove
  worktree bool-twot-gate and its ~/agents copy on vibe2 / the Mac.
- OCCT CACHE (vibe2 ~/agents/bool-gate/occt): 97 directories deleted 12-21 (21.9 GB; list ~/agents/bool-keep/
  occt-pruned-1221.txt), the 4 of the current fingerprint 8e0891a79020 kept, and k-1 (empty, maker unknown). gate.sh
  keeps the 6 newest plus those of every gate running or waiting (LANDED c906368dc0; keys in .bool-gate-<host>.lock.keys).
  Its first real gate (accept, 00:14) recorded its keys while waiting and removed none (4 kept); a removal is only tried on scratch. A gate started from a worktree without it doesn't prune.
- Long runs as systemd units (a session restart at ~20:18 killed the background ones).

## EARLIER (12-21 13:45 UTC)
- LANDED d1dc87525d (exact-2t touch), CLASSIFY 36b65eb3b4. VOLUME BOUNDS CLOSED (3412 and ae90 both inside live's
  massproperties bounds).
- USER-FLOW-3 (uf3-live.json s352-457): Shell 1 on face JZS at z 18: 2.5 mm BUILDS in live (s453), 1.5 mm errors (s459).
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
