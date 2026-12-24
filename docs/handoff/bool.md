# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-24 09:20 UTC.

## RESUME HERE (12-24 09:20 UTC)
0. RULE (DECISIONS f9aa846dca): before a Boolean, fillet or volume land: tools/parity/feature_times.py over every document, v0.4.111's released CLI against the change's release build, on one quiet Mac
   (ymini2 bool-keep/s2t: R110, R111, MAIN = main before shell2c, SH2D = shell2c, STK = the stack of 1, LATE = 2; shp/all = 195 documents, with cli-suppress-stall, cli-suppress-segv, cli-delete-crash and cli-draft-segv
   in it for good: their Shells caught shell2c's slowdown; `tools/turns.py <rounds> <dirs,comma> <doc> <feature>` times one feature in turns); private documents on vibe2 only. ("c2/" = /root/bool-scratch/c2.)
   The user's stop is over (lead, 08:28). The 17:00 release comes from main.
00. ~/agents on vibe2 AND spark was deleted at 08:32:52 (core's cleanup script). THE CORPORA NOW LIVE in ~/keep/bool/corpora on vibe2 (all of them, untraced ones too, with shellcorpus) and spark (known origin only: the
   names in /root/bool-scratch/spark-list.txt and the new recordings), backup here: /root/keep-backup/corpora (private, 700). Back: 1,696 of the 3,421 cases of 12-05 (/root/bool-scratch/restore: manifest.tsv, cov2.tsv,
   have.py <dir> counts them) and parity56 recorded anew (2,374+ Booleans, the stack's CLI over ymini2's 195 documents: restore/rec-all.py, one minute's work each 50 documents, every Part Studio tab; no document failed).
   NEXT SMALL JOB after today's release (lead): record the gaps again from their documents or synthetic parts: 96 shfall, 2 gamma-b1, 11 cf-spur-gear, 9 gpf (most of corpus3-6 is gone too: untraced, no source). bool-keep of vibe2 and spark is gone (timing builds are on the Macs).
1. THE STACK IS ON MAIN (10a2443a63 and the seven before it, 12-24 ~09:20): both race fixes, the cheaper second try, Chamfer 6, the sleeve, the points on all threads. Its worktree and copies are gone.
2. THE SECOND SHEET TRY LAST = parked/bool-late 11bdb972df (worktree bool-sleeve, two commits on 8a2d822a5e: the points quicker, and the order). Shell2c's second sheet try (without the sheets that bound nothing) now
   comes after the other ways. 211 cases 0 differ; 195 documents' shapes 0 differ; 761 kernel tests and the model's 14 Shell tests pass. ymini2, ms (v0.4.111 / stack / this): suppress-stall Shell 3 95 / 374 / 97,
   Shell 7 156 / 343 / 158, suppress-segv Shell 6 82 / 181 / 83, delete-crash Shell 1 411 / 548 / 515, Shell 2 219 / 353 / 223, draft-segv Shell 7 884 / 973 / 966. vibe2: 9488beaf16edb737 240 before shell2c / 400 / 238.
   ITS GATE RUNS on spark since 08:33 (unit bool-lategate, c2/lategate.out, SLOT_FIRST on the lead's word; main's side isn't cached, the last one took 199 min; its corpora were put back at 08:39-08:46, before its replay; its cache key was made without them: DELETE this run's files in spark ~/agents/bool-gate/cache afterwards; rc 3 "Shell corpus isn't on this host" = passed with the 211
   cases). Beside it unit bool-crates11 = the crate tests on ymini2 (c2/crates11.out), and unit bool-replaylate = every surviving case on vibe2, the stack's build against this one's (c2/replaylate.out: the untraced ones may not go to spark). Once passed: land AT ONCE after 1 (the lead wants it on main by ~12:15, candidate 12:30). delete-crash Shell 1's +104 ms (an error in
   v0.4.111 too) is accepted by the lead; shortening that failing try is a later P3. RULE (lead): a number a hair over a rule: start the gate and tell the lead, don't wait for the answer.
3. THE FIRST RACE CRASHES (shell.cpp, surface_of in drop_far_edges, every release since v0.4.90; "no crash" before was wrong): corpus cases 342b72b0a94ce72b and 34128ac8edc70e58 in one run on vibe2, 5 at a time: segfault
   in 3 of 160 runs on main before shell2c, 2 of 60 with shell2c, 0 of 320 with the fixes; two core dumps, both in GeomAdaptor_TransformedSurface::initTransformedCache (c2/core, private). THE T2 TEST (synthetic; those two are untraced, never in the repo):
   shell::a_moved_parts_shell_is_free_of_races in parked/bool-hem 86429ceef9: a moved block with one free-form corner and 15 through holes, 200 Shells in a child process; without the fix it crashed about once in 25 Shells (every try, within 2 s, on ymini), 375 Shells with it none. So ANY moved part with a free-form face and holes could crash in v0.4.90 to v0.4.111. Running both ways: unit bool-racet, c2/racet.out, with the grooves' and the hem test. THE LIST of adaptors threads share: all 55 parallel loops of the kernel's C++, the Rust threads and our OCCT patches' loops read: only the two fixed ones (drop_far_edges, the sheets' Spread) shared one; quad::Surf's (sas, nearest, hint) is shared by march_edge's loop, which never reads those three: safe today, a trap for a change.
4. SHELL-HEM-HANG (P1): OCCT patch 0042 = parked/bool-hem 86429ceef9 (worktree bool-races: the patch, its test, the race test, the grooves' test; the two race fixes drop out at the rebase). IntersectionWithAnArc searched a line of no length for
   ever; now it gives the line's one point and the caller's own tolerance takes it or not (in the document those lie 0.05-0.18 mm off: no touch). PASSED on ymini with a private OCCT (only that file compiled anew): kernel
   758 (no such line met in them), the new ops test a_shell_whose_fuse_meets_a_line_of_no_length_ends 0.3 s. Without the patch it fails at its 60 s; it left its process looping, so it now runs in a child that is killed. The 211 cases on vibe2
   against c2/new2c.txt: unit bool-hem211b, c2/hem211b.out. THE PROOF: the patch acts only on a line at most 200 ulps of its parameter long, on which the search looped for ever or (from about 50 ulps) stepped over that same stretch; it hands over the line's middle, at most 100 ulps from any point of it, so a real touch there is that point, and the caller keeps it exactly when it lies within its own tolerance; its own gate after 2's. The lead installs the OCCT with the land: never touch /opt/occt.
   T2 bool_patterns::crossing_helical_grooves on spark: OUR RESULT IS RIGHT (exact volume integrated: 7.7793267e-5 m³, ours 7.7793268e-5, c2/groove.py). OCCT's own cut was invalid, so the test compared nothing; since 008689e484 it is retried with a fuzzy value and comes out valid, 1.6e-5 off. The test now holds ours to the exact volume and a fuzzy OCCT result to 1e-4: in parked/bool-hem, not run yet.
5. T2 ON SPARK (12-23's run was on a11280a05): after the gates measure cli_shell_gpf_shell3_on_the_merged_cylinder there: spark had 53629.43 mm3, the new pin is 53628.55 +- 0.5 (ymini 53628.55): correct the pin if it
   still differs. a_96_slab_fuzz_...: "0 steps" in the full run = its first slab attempt built, the retry it counts never ran; alone it passes (1.50 M steps); why isn't known. The other four are known tickets.
6. 53877acd294246ff misses 1 of 2814 wall points on both sides (4.33 34.73 2.50, old): look at it after 3.
7. S3 (bool-shell3s = parked/bool-shell3s, one commit on c41019fd9c): the sheets route says when a kept face's offset folds; then the ways after it are skipped. Hose cup refusals 27-39 s -> 0.8-10.3 s;
   1b21da33 and bf37be35 build as before. After shell2c: rebase, the 211 cases (no ok -> err), timing, gate, land; then the sheets route's own refusal (up to 10 s).
8. After that: SHELL-FOLD-THICKNESSES (P3, parked; causes and next steps at the end of s2/NOTES.md), T2-SPHERES-CURVED-CUT-DECLINED (P2), T2-BOOL-CORPUS-RECORDINGS (P3), T2-SCREW-THREAD-OCCT-REFERENCE
   (P3: accept OCCT's refusal, 7617d940a1); gate-host.py's SHELLS_KNOWN loses 99b55ec93fe844a6, abf39e203b00b604, e1140496de966138.
   RULE: the machine the agents run on stays free (DECISIONS 7cb755fa3f): no replays or heavy runs there.
- CLEANUP DUE once 1 and 2 land (R111, MAIN and SH2D on ymini2 stay until the lead says): worktrees bool-2cm, bool-races, bool-sleeve and their copies on ymini, ymini2, vibe2 and spark (bool-2cm-gate-spark, bool-gate-base-spark); c2/{brep-t,
  slvd,nos,pr,seam}, /root/tmp/bool/{fuse6,two} (private, here), vibe2 ~/tmp/bool/{walls,slv} (private), ymini bool-keep/s2o, ymini2 s2t/{SLV,CHAM,STK,BAc,cr,st}; can go now: parked/bool-back, bool-shell2b, bool-s1, bool-uf3.
- CONTEXT: end the turn at 180k (lead 15:52: it had reached 320k).
- LANDED: SHELL S1 04d20d23ae, S2 a26cdd56e2, the knurls 1061e08ee5, CORE-VOL 08640d929b.
- Corpus cases of untraced origin count as private: vibe2 and local only, never spark or a Mac (56e115689e).
- spark: `bash /root/bool-scratch/gate-spark.sh <full sha> <name>` as a unit; both sides there, never against vibe2's.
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
  vibe2 ~/keep/bool/corpora/shellcorpus/cases, debug kernel test binary, shell::shell_corpus_probe, parent by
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
  ~/noshape-host). Shell corpus: vibe2 ~/keep/bool/corpora/shellcorpus/cases (face numbers from 0).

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
- Corpora: vibe2 and spark ~/keep/bool/corpora/<corpus>/<hash>.brep + .txt (op, counts, volume, OCCT ms, path).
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
