# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-24 15:59 UTC.

## RESUME HERE (12-24 16:50 UTC): TONIGHT'S STACK, SHA TO THE LEAD BY 22:30 (2, 2b, 3)
0. RULE (DECISIONS f9aa846dca): before a Boolean, fillet or volume land: tools/parity/feature_times.py over every document, v0.4.111's released CLI against the change's release build, on one quiet Mac
   (ymini2 bool-keep/s2t: R110, R111, MAIN = before shell2c, SH2D = shell2c, STK = main's stack, LATE, ONE, FIX; shp/all = 195 documents, with cli-suppress-stall, cli-suppress-segv, cli-delete-crash and cli-draft-segv
   in it for good: their Shells caught shell2c's slowdown; `tools/turns.py <rounds> <dirs,comma> <doc> <feature>` times one feature in turns); private documents on vibe2 only. ("c2/" = /root/bool-scratch/c2.)
   Every Shell change (lead, qa): on vibe2 `~/bin/slot bash ~/keep/qa/picks/shellpicks.sh <cli>` (MMS=1 or 2 for one size a ticket); a pick near the 30 s of CPU again alone with onepick.py.
1. THE RELEASE v0.4.112 = 9dae17cfa8 (bda0c48643 + my d66d4432b1), WITHOUT the refusal; its CI is 51610371931 and qa runs the 1,643 picks on it. My part is done: 211 cases green (127 build, the same as main's of 12-23 13:02; only
   13655d43da6b7386 differs from that main, the sleeve's known gain), 88 Shell tests pass on ymini2 and vibe2, loftmir 2 mm (8,10,20) 28 faces 2807.669, (-8,10,20) an error, no overlap; motor-mount-jack 2 mm: all five an error.
2. TONIGHT'S STACK (12-24 16:50 UTC) = worktree bool-sleeve, branch bool-rel1225 (= parked/bool-rel1225): the 8 squashed commits up to 3626c0056c (edd36bf14d count over all threads; bccd7f0022 second sheet try and points on threads; fa2ffa5a1f patch 0042; 9c102ee5c3 hem test; 61238c4e4f core's draft fix; 73d2f73cb7 the release's slab fix, drops out once on main; bfb742f0f4 the refusal; 3626c0056c mark_dead by quarters) + WIP c27b8de3fc, a48e98ff11, b70c344cfe, 2f17505061, 55ed4c6b2a (the last CODE) and a ticket commit on top. SQUASH: shell.cpp, tests and detail.rs into the refusal's commit. Both GCCs compile 55ed4c6b2a; NOTHING HAS RUN ON IT YET.
   a) The refusal: timed() in shell.cpp: ok && nothing opened (opens_somewhere) && no closed hollow (hollow_a_wall_deep) -> that way failed. FIXED 16:25: hollow_a_wall_deep was wrong where a kept face's wall ends at a removed one: a ledge there is nearer than a wall to their shared edge (corpus 8b2df1c3, right in live; cli-suppress-stall's Shell 7 went Ok -> error). It now passes over points whose nearest spot lies on a removed face. Probe c2/fill/deep2 agrees on 8b2df1c3 and both stall Shells.
      THE APP ALREADY REFUSES a part that comes back whole: detail.rs shell_part (volume within 1e-9, or removes_a_cavity), v0.4.111 too. So f)'s 16 names change in the kernel only, probably not in documents (the walks tell).
   b) TOUCHING WALLS, live's rule complete (live/bool/shell-walls-fill-1224, shell-walls-touch-1224): along a SHEET Ok, part unchanged; along a line (cube 40, box 40x40x60, cylinder d40 at 20) or in a point (cones, half ball) an ERROR. v0.4.111: an error for ALL of them (c2/h111/touch.py, thin.py on ymini2 relc/ov), so sheet touches go error -> Ok, nothing goes Ok -> error by this rule.
      Built: walls_just_touch = two parallel faces exactly 2 walls apart (1 where one is removed), none 1 to 1.25 times that (faces_as_far_as_walls); planes, cylinders, cones, spheres, tori... only (simple_faces); sampled: a point left at t (still_wide: not a cylinder's axis) and none at 1.001 t; proven: walls a quarter thicker fill the part (walls_fill_part at 1.25 t, 7 M steps; at 1.001 t and 1.1 t a 60x40x3 plate never finished). Asked early, before the ways -> the_part() (path "touch"), which shell_part lets through; also where all openings are shallow (3 mm plate opened at its top at 3 mm), without the proof, as that was an error anyway.
      Local probe (c2/fill/fillt.new BOXES; not the kernel itself): boxes and plates as live, none of the 211 says touch, median 0 ms, worst 814 ms (e1140496, filled) and 441 ms of 3600 (8e657637).
      Tests: kernel a_shell_that_opens_nothing_is_an_error, a_shell_whose_walls_meet_in_a_point_is_an_error, a_shell_opened_at_a_narrow_chamfer_is_hollow_and_closed (passes); model features_c::shell_whose_walls_touch_keeps_the_part_as_live.
      NOT TONIGHT (lead): the pointed cone: live hollows d40 x 40 at 17.878 mm (3 faces), ours an error, v0.4.111 too, also at 17.5: ticket P3 SHELL-POINTED-CONE, in the stack.
   c) The quick check (walls_fill_part; inputs PRIVATE, /root/tmp/bool/cases): nothing_left(500000) before any way, nothing_left(7000000) before the slabs; alone it refuses simple parts only (approved).
   d) MOTOR-MOUNT-JACK: 2 mm, five faces: errors within 5 s (8758e6b8b8). 1 mm inwards at (0, 0, 113.494): the release's body, same mesh (63 faces, 11191.163467 mm3), with c27b8de3fc; again on the final build.
   e) RUNS, logs in c2/, WHICH SOURCE (the first line of an .out is the worktree's sha when it synced; files were then replaced in place under waiting tickets). Re-arm watchers, never restart; keep bool-sleeve clean.
      Read already: m1.out (ymini, really 2f17505061) and m3.out (ymini2, a48e98ff11 synced, the same two failures): 91 passed, 2 failed, both the new touching tests, code and tests changed since; the countersink test passes. ow-v2.out (vibe2) and sp-t.out (spark): OLD code from before the ledge fix.
      bool-m5 (ymini): m5.out Shell tests, m6.out model tests "shell": 55ed4c6b2a's code. bool-m3 (ymini2): m4.out the CLI: synced at 2f17505061, shell.cpp and its test then replaced by 55ed4c6b2a's (seen on the host).
      bool-am4: after m4 (am4.out): relc/cli-tn, touch.py, thin.py, motor-mount-jack's six rows, then the 195 public documents (w/tn against w/d66 = the release, done), shapes diff and statusdiff (Ok -> error by name).
      bool-v2t (vibe2, v2t.out): Shell tests, synced at b70c344cfe, files replaced by 55ed4c6b2a's; then swaps its kbin into relc/op1624 if bool-211's ticket still waits ("swapped"; "the old one had started" = r211.out is OLD code, run it again). bool-211 (r211.out): the 211 against cases-d66.txt.
      bool-v2c (vibe2, v2c.out): the CLI for the PRIVATE walk, the same source as v2t; then `bin/slot bash tmp/bool/relc/privwalk.sh new <cli>` and statusdiff.
      spark: bool-sp1's CLI and clippy (sp-c.out, sp-cl.out; kernel files replaced, detail.rs too), sp2's release CLI is built, sp3 v0.4.111's, sp4 bool-wall's. Spark is crowded: the Macs do tests and timings.
   f) EXPECTED Ok -> error among the 211, kernel only (the part back whole, at most 0.07 mm3 off, but the last): 01431a15 2bc94df4 054060d1 4985fa81 1c3f954f 4f7f7e3c 9aeab740 3a8674c8 a0c44ecb b436eee8 ac11fa04 b79e508b c4686951 f29228b7 6d00aede df69bc43 (-309.8 mm3). ANY OTHER, or a changed body, stops the refusal until explained.
   g) THE LEAD'S CONDITIONS (DECISIONS 21867a91ae): the list by name (211, public, private) with the volume each took away before; one that really hollowed something stays Ok; the features after such a Shell in saved documents come out as before; the quick check at most 0.5 s.
   h) SLOW SHELLS, v0.4.111 / c27b8de3fc in turns on a BUSY ymini2, ms: stall 3 156/167, stall 7 297/546 (with the wrong refusal, about 300 of it), delete-crash 1 (error) 645/794, delete-crash 2 357/439 (the first sheet try costs each about 50), segv 2 898/614, segv 6 (error) 157/355 (first sheet try 177), draft-segv 7 1502/1698 (13 %); links 1 mm 711/577. BAR: not both 20 % and 0.1 s slower. MEASURE AGAIN with cli-tn on a quiet Mac: ymini2 bool-keep/s2t, a folder with `cli`, `python3 tools/turns.py 5 R111,<dir> shp/all/<doc>.noshape "Shell 7"`.
   i) THEN: Shell and model tests green, clippy, squash, cups + six Shells + 211 three times (one busy), feature_times.py, shellpicks with overlap.py; sha, list by name and times to the lead by 22:30; gate 23:00: `FIRST=1 W=bool-sleeve OCCT_NEW=/home/noshape/keep/bool/hem42/occt42`.
2b. bool-wall a52fdd71f9 (worktree bool-races, = parked/bool-wall), on fdff08f4ef: the wider wall rule, outward Shells asked for their walls again; test an_outward_shells_wall_check_knows_the_opening. Compiles, never ran. Into the stack only
   after its tests, the finished britatap body (c2/rel/shell-8.brep) and all of qa's outward picks: a check that refuses a right body is worse than none. d66d4432b1 goes to main with 3 (or sooner if the lead says). The two T2 tests are on main.
   ymini: qa holds its slot for timed picks (12-24 15:38): nothing of mine there until it is free; bool-keep/p1/wdocs is a partial copy of the public documents, to finish or remove.
   TOOLS in c2/h111: rows.py <docs> <out> <name=cli> < rows (doc mm x y z outward): each Shell and its part as fine STL; overlap.py <stl>...: covered twice or right; walls.py. numpy only here. The overlap test goes into qa's
   shellpicks.sh for every new or changed body.
   RB.SH (after the release): NOSHAPE_RB_ONLY=1 must hold for every later step too (exit 255); without the flag another host first, here last, said in the first line.
3. TONIGHT'S GATE on spark (sha to the lead by 22:30, start 23:00, FIRST=1), with 2 on top; under it on the branch: the count over all threads with a test that it is the
   same at any load, the quicker points, the ways counted, the second sheet try's rule, mark_dead's mitres on threads (three WIP commits: squash), patch 0043 (OCCT's projection loop asks the time limit and a step of 0 ends it: compiles and
   applies, NOT run on crash957 with an old candidate on a Mac: only if that is shown), patch 0042 and its test, core's a9ea39e380, d66d4432b1. STILL TO ADD: 2b, the
   overlap check (winding by signed ray crossings) if cheap, so a doubled wall goes on to the next way.
   SLOW SHELLS, the lead's quiet Mac, v0.4.111 / candidate ms: stall 3 (error) 98/379, stall 7 161/344, delete-crash 1 (error) 417/552, delete-crash 2 223/353. BAR: not both 20 % and 0.1 s slower. First look with bool-tonight on a busy ymini
   (c2/p1d.out): the stall Shells' sheets 0-13 ms; mark_dead 75 ms (delete-crash 1), 117 ms (delete-crash 2), 147 ms (segv), 115 ms (draft-segv): "inside" 25-52 ms and "cubes" 9-38 ms are its largest parts. Then the cups, the
   six Shells and the 211 cases three times each, on a busy machine too; crate tests; 195 documents (shapes.py, feature_times.py); shellpicks with the overlap test. A ScopedWork on the slabs is no way out (OCCT's pairs on one thread).
   ADDED (lead 15:5x): c2-config-parts-links 1 mm at (2.0187, 3.0002, 1.8098) takes 1.56 s against v0.4.111's 0.75 s, same body: bring it back under the bar too.
   Also (lead 15:14) c2-config-parts-sprockets, 1 mm OUTWARDS, face (18.2917, -12.2221, 0): v0.4.111's error after 55 s, the candidate still ran at 120 s beside four others: alone in both once a Mac is quiet; not a hold.
   Also loftmir-loft on a QUIET Mac, v0.4.111 / new: inwards (9.4355 1.3091 9.231, 1 mm) 3.6 / 4.7 s, outwards (-8.7473 18.6937 9.2251, an error in both) 2.1 / 3.1 s beside other runs.
4. SHELL-HEM-HANG (P1): OCCT patch 0042 = parked/bool-hem42 5c3288a797 (local branch bool-hem42, no worktree). 211 cases 0 differ; the hem test passes with it and fails at its 60 s without. Its gate was stopped at 11:01 for the
   candidate; it may run on spark between 15:00 and 3's (ordinary ticket): `W=<worktree> OCCT_NEW=/home/noshape/keep/bool/hem42/occt42 bash /root/bool-scratch/gate-spark.sh <full sha> hem42` as a unit. The proof: the patch
   acts only on a line at most 200 ulps of its parameter long, which the search looped on for ever or stepped over; it hands over its middle, which the caller keeps when it lies within its own tolerance. Green: tell the lead,
   who installs the OCCT with the land. Never touch /opt/occt or spark's ~/occt.
   Now part of 3's gate if ready (lead 13:14).
5. THEN: record the corpora's gaps again (96 shfall, 2 gamma-b1, 11 cf-spur-gear, 9 gpf) from their documents or synthetic parts. THE CORPORA: ~/keep/bool/corpora on vibe2 (all, untraced too, with shellcorpus) and spark (known
   origin only: /root/bool-scratch/spark-list.txt and the recordings of 12-24), backup /root/keep-backup/corpora (700); /root/bool-scratch/restore has the manifests, have.py counts, rec-all.py records. Delete the first late gate's
   files in spark ~/agents/bool-gate/cache (keyed while the corpora were missing).
   Also: LIST the other callers that trust OCCT's solid classifier (BRepClass3d_SolidClassifier) alone: it was wrong on a right body (1).
6. SHELL-LOFT-NEAR-CPU-LIMIT (P2): loftmir-loft's Shell takes 22-33 s of CPU on x86 (8 s on a Mac), near the 30 s limit. SHELL-REFUSAL-OVER-A-MINUTE (P3): c2-config-parts-linear-rail.
7. T2 ON SPARK: cli_shell_gpf_shell3_on_the_merged_cylinder had 53629.43 mm3 there, the pin is 53628.55 +- 0.5: measure, correct the pin if it still differs. a_96_slab_fuzz_...: "0 steps" in the full run = its first slab
   attempt built, the retry it counts never ran; alone it passes; why isn't known. The others are known tickets (T2-SCREW-THREAD-OCCT-REFERENCE, T2-BOOL-CORPUS-RECORDINGS, T2-SPHERES-CURVED-CUT-DECLINED).
8. LATER: 53877acd294246ff misses 1 of 2814 wall points (4.33 34.73 2.50, old). SHELL-SLANTED-SLEEVE-SEAM (P2). S3 = parked/bool-shell3s: the sheets route says when a kept face's offset folds, the ways after it are skipped
   (hose cup refusals 27-39 s -> 0.8-10.3 s): rebase, 211 cases, timing, gate. SHELL-FOLD-THICKNESSES, SHELL-MARCH-SHARED-FOOT, SHELL-SEALED-HOLLOW (P3). gate-host.py's SHELLS_KNOWN loses 99b55ec93fe844a6, abf39e203b00b604,
   e1140496de966138. core's draft fix goes into a gate as its own commit when core says it's ready.
   RULE: the machine the agents run on stays free (DECISIONS 7cb755fa3f): no replays or heavy runs there.
- LANDED 12-24: 10a2443a63 and the seven before it (both race fixes, the cheaper second try, Chamfer 6, the sleeve, the points on all threads). The first race could crash any moved part with a free-form face and holes in v0.4.90 to v0.4.111.
- CLEANUP as things land: worktrees bool-races, bool-hand, bool-sleeve, their host copies (the three gate copies are gone, 12-24); ymini bool-keep/{hem,slow,s2o,loft,p1}; ymini2 bool-keep/rec1224,
  s2t/{SLV,CHAM,STK,BAc,LATE,ONE,FIX,cr,st,wk-dbg} (R111, MAIN, SH2D stay until the lead says), ~/noshape-host/bool-hose.log; vibe2 ~/tmp/bool/{walls,loft,loft.sh,slv,hem42,crash,crash4.txt,gate-host.py,died,sw,diedpatch.py,diedtest.sh,once5.sh} (private) and ~/keep/bool/picks-patch; ymini2 bool-keep/{rel,relc}; vibe2 ~/tmp/bool/{h111,relc} (h111 has the untraced case); ymini bool-keep/p1/ov; c2/{rel,h111,pjl} here; c2/{brep-t,slvd,nos,pr,seam,hem,slow,core,fx,res,loft},
  /root/tmp/bool/{fuse6,two} (private, here); parked/{bool-back,bool-shell2b,bool-s1,bool-uf3,bool-hem}; bool-loftwall, bool-rel112, bool-rel112b, bool-sheetwork and bool-slowshells once on main.
- CONTEXT: end the turn at 180k.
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
