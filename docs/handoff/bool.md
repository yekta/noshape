# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-24 19:13 UTC.

## RESUME HERE (12-24 19:13 UTC): FIRST 2j (what must be green by 20:30), THEN SQUASH, REBASE, TELL qa THE SHA; CODE FREEZE 20:30, SHA, LIST AND TIMES TO THE LEAD BY 22:30
0. RULE (DECISIONS f9aa846dca): before a Boolean, fillet or volume land: tools/parity/feature_times.py over every document, v0.4.111's released CLI against the change's release build, on one quiet Mac
   (ymini2 bool-keep/s2t: R110, R111, MAIN = before shell2c, SH2D = shell2c, STK = main's stack, LATE, ONE, FIX; shp/all = 195 documents, with cli-suppress-stall, cli-suppress-segv, cli-delete-crash and cli-draft-segv
   in it for good: their Shells caught shell2c's slowdown; `tools/turns.py <rounds> <dirs,comma> <doc> <feature>` times one feature in turns); private documents on vibe2 only. ("c2/" = /root/bool-scratch/c2.)
   Every Shell change (lead, qa): on vibe2 `~/bin/slot bash ~/keep/qa/picks/shellpicks.sh <cli>` (MMS=1 or 2 for one size a ticket); a pick near the 30 s of CPU again alone with onepick.py.
1. THE RELEASE v0.4.112 = 9dae17cfa8 (bda0c48643 + my d66d4432b1), WITHOUT the refusal; its CI is 51610371931 and qa runs the 1,643 picks on it. My part is done: 211 cases green (127 build, the same as main's of 12-23 13:02; only
   13655d43da6b7386 differs from that main, the sleeve's known gain), 88 Shell tests pass on ymini2 and vibe2, loftmir 2 mm (8,10,20) 28 faces 2807.669, (-8,10,20) an error, no overlap; motor-mount-jack 2 mm: all five an error.
2. TONIGHT'S STACK: eb958cb1e8 = clean, squashed, 10 commits on main, qa checks it (its build has patch 0042). On top of it, worktree bool-base (branch bool-squash, pushed as parked/bool-rel1225) now b620a57c99 = eb958cb1e8 + tablet-stand tests + links fix (2k) + a test corrected.
      bool-sleeve (branch bool-rel1225, WIP commits, c709fd081d, parked/bool-sleeve-wip) holds the same code; its builds sync. Change both. AT THE END squash: links fix into "a Shell's check for a cavity cuts in metres first" with a NEW MESSAGE (metres first is out again), "WIP bool: test" into the refusal; rebase.
   a) The refusal: timed() in shell.cpp: ok && nothing opened (opens_somewhere) && no closed hollow (hollow_a_wall_deep, right beside a removed face since a48e98ff11) -> that way failed. The app already refuses a part that comes back whole (detail.rs shell_part), v0.4.111 too: f)'s names change in the kernel only.
   b) TOUCHING WALLS as live (shell-walls-fill-1224, shell-walls-touch-1224): along a sheet Ok, part unchanged; along a line or in a point an error; thicker an error. v0.4.111: an error for all. walls_just_touch: two parallel faces exactly 2 walls apart (1 to a removed one), no others nearer or up to 1.25 times as far;
      sampled at t and 1.001 t, NEW 17:00: inner corners are mitred (from_whole_surface), proven at 1.5 t (1.25 t where some gap lies between). Cup 1.125 Ok now. Large thin parts (plate 200 x 150 x 4 at 4 mm): the proof gives up, an error as in v0.4.111, ticket P3 SHELL-TOUCH-LARGE-PART. None of the 211 says touch (local probe c2/fill/t4).
      Asked live2 (SHELL-WALLS-TOUCH-CORNERS): square cup, L, L with legs 3 and 3.2 at 1.6 mm (ours an error), the large plate. An answer against ours: change it before 20:30 or leave it an error.
      cli-suppress-stall Shell 6 (8 mm) error -> Ok: PROVEN right (a disc 8 mm thick, r 14.08, opened at its flat face: the floor meets the opening over r 6.08, nothing deeper: like live's 3 mm plate opened at its top at 3 mm).
   c) The quick check: nothing_left(500000) before any way, 7000000 before the slabs; alone it refuses simple parts only (approved). Inputs PRIVATE: /root/tmp/bool/cases.
   d) MOTOR-MOUNT-JACK 1 mm at (0, 0, 113.494) sits at the 30 s limit: on a busy ymini2 the release d66d4432b1, c27b8de3fc and the walk's CLI failed (one run each), v0.4.111 built (slabs 28.8 s). qa saw the opposite. No follow-up release (lead). FIX in the stack (8598ca0518): the slabs' second round takes the first one's OCCT union
      (free-form slabs only: OCCT both times, the slab list doesn't change between; only while it is a valid solid, else it fuses again). NOT PROVEN YET: no CLI with it has run. LEAD'S CONDITIONS: the same bodies in the 211 and the 195 as without it (d66 has none); the jack 3 times alone and 3 under load, times to the lead, well below 30 s.
   e) DONE on the final code (7b375ac465; cb855755da only writes `-mm` in a test): clippy over kernel, model-core, model and ops clean; Shell tests on ymini 93 passed, 0 failed; the model's Shell tests 15 passed (kernel_robustness: a 10 mm block opened at its top at 10 mm is Ok, as live's plate).
   j) THE REFUSAL (lead's ruling 18:12): only where under 0.1 % of the part went. IN (timed(): 0.999). THE QUICK CHECK: at a full wall only on a simple part where may_have_a_shallow_dent says no recess less than a wall deep may lie in the kept faces; else at half a wall as v0.4.112 did.
      GREEN BY 20:30 or 7de794566c (the refusal) and what hangs on it (the cavity commit doesn't; the touching rule and its tests do) stay out and the rest goes. STATE: 32 picks in cli-chamfer-hang-pre GREEN (qa and I: as v0.4.112); qa's 25 documents GREEN, the 195 GREEN (0 of 15,044 bodies differ, only cli-suppress-stall
      Shell 6 Error -> Ok); model Shell tests 15 passed, clippy over 4 crates clean (both with the links fix, ymini). KERNEL SHELL TESTS: 94 passed, 1 failed on ymini: my new test a_shallow_recess_is_no_proof... asked too much (a pocket 8 mm deep: the quick proof runs out of steps, the finished body refuses, still an error); that part
      is out of the test, the code unchanged; OPEN: the corrected run, g1-m2t.out (ymini2, building since about 19:11). THE 211: OPEN, they need vibe2's kernel test build: g1-vt.out waits for its one slot (random) since 18:17; bool-g1l then copies the kbin to /root/tmp/bool/op-g1 and runs l211.sh (g1l.out, "L211 END");
      `python3 c2/d211.py c2/cases-d66.txt /root/tmp/bool/op-g1/a/cases.txt`, expected list in f). IF THE BUILD HASN'T STARTED BY 19:45: TELL THE LEAD (the 211 are untraced: vibe2 and local only).
   k) LINKS 1 mm inwards (qa, alone on ymini, medians): v0.4.111 1.03 s, v0.4.112 1.91, eb958cb1e8 2.20; the lead lets it ship at up to 2.3 s, else first job after the release. FOUND: not the Shell (its log ends at 0.75 s against 0.98 in v0.4.111) but detail.rs removes_a_cavity: one Boolean, part less result, over 1.3 s. FIX
      cd1f19d79d: shows_a_cavity first (the result's new faces, joined edge to edge, all over 0.99 t from the kept faces: a cavity), else the Boolean as in v0.4.112. Goes in only if by 20:30 built, its test green, links faster, documents the same: h1.out (ymini2, the lib test and the CLI, behind g1-m2t), then bool-h1run h1run.out:
      fin5.sh H1 on ymini2 (links in 5 turns, qa's 25, then fin.sh: touch, jack, slow Shells in turns, the 195). Then send qa the sha after the rebase: it repeats links alone, the 191 documents, the 32 picks, all picks that end in an error (855) and every Shell that takes away under 1 %. NOT IN: eb958cb1e8 + tests stays.
   l) c2-impeller-loft: DROPPED, qa's false alarm (an older save). qa on eb958cb1e8 (lead, 19:1x): 191 documents clean, 833 of 1,688 picks: no Ok -> Error, no wrong body; new Oks right: the hem, c2-sm-tablet-stand 2 mm twice, draft-pool-hang-2133. About 154 picks looked slower on the busy Mac: qa times them alone, sends the real ones.
   o) TABLET-STAND TESTS (lead, qa; the next release is soon enough): two tests in crates/ops/tests/shell_tickets.rs, 120 s limit each in a process of its own (ended_in_a_child, the hem test uses it too), fixture c2-sm-tablet-stand.noshape (401 KB). NOT RUN YET: h1-ops.out (ymini, queued 19:11; `opwo.sh <host> ops`).
      PATCH 0042 is on vibe2, spark, here and both Macs (ymini2 18:31, ymini 18:36). bool-sleeve's release kernel on ymini2 is from 18:26, WITHOUT it: `cargo clean --release -p noshape-kernel` there (once g1-m2t and h1 have ended) before any hem or tablet-stand test; ymini's is fine.
   m) SPROCKETS: DROPPED (lead, qa): no slowdown, alone 12-13 s in both versions; by chance 47 s and more in both. Logs caught, ymini relc/ov2: long qf-old-1.txt (42.5 s), short qf-old-2, qf-fin-1, qf-fin-2 (12.7 s): compare, only a ticket.
   n) DECIDED: bool-wall (2b) goes to the next gate. Its two slower picks (clamp-hms, draft-pool-hang-2133) are timed in turns at the end of spq.out. qa wants the FINAL sha for the inward picks.
   E) DONE ON cb855755da (= 2e269d7d0a): 195 public documents against d66: 3,113 features, 15,044 bodies, 0 differ; status: only cli-suppress-stall Shell 6 (Error -> Ok, 41 later features the same). Jack 1 mm: 14.7, 14.7, 15.5 s alone (ymini2 load 30), 40.2, 39.9, 40.1 s three at once beside six loops: 6 of 6 Ok, 63 faces, 11191.163.
      RUNNING BY ITSELF, all on the new code (units; logs in /root/bool-scratch/c2; re-arm watchers, never restart): bool-g1-m2t, bool-h1, bool-h1run, bool-h1-ops, bool-g1-vt, bool-g1l (above); bool-f3-tests f3-tests.out (spark, waits for qa's run there); bool-v2after v2after.out ("V2 DONE"), its CLI built 18:37 from the new code
      (without the links fix): the PRIVATE walk pw.out (relc/wp/fin; then statusdiff.py and shapes.py diff against wp/d66 BY HAND), qa's picks sp1mm.out, sp2mm.out ("green"); it waited for a slot at 18:45.
      THE GATE: `bash /root/bool-scratch/start-gate.sh` starts it on spark with bool-base's HEAD (branch bool-squash, clean; `check` as argument only looks).
   f) EXPECTED Ok -> error among the 211, kernel only (the part back whole, at most 0.07 mm3 off, but the last): 01431a15 2bc94df4 054060d1 4985fa81 1c3f954f 4f7f7e3c 9aeab740 3a8674c8 a0c44ecb b436eee8 ac11fa04 b79e508b c4686951 f29228b7 6d00aede df69bc43 (-309.8 mm3). ANY OTHER, or a changed body, stops the refusal until explained. ALSO (part whole, same volume to ten digits): 3141abd3 8e657637. df69bc43 is unchanged now. vibe2's run (r211.out): no other body changed; error -> Ok: 0ef7d3ea 988d26a4 e5cb8d2a. The local runs' "took too long" are this machine: v0.4.112's kbin too.
   g) THE LEAD'S CONDITIONS (DECISIONS 21867a91ae): the list by name (211, public, private) with the volume each took away before; one that really hollowed something stays Ok; the features after such a Shell come out as before.
   h) SLOW SHELLS, v0.4.111 / final (fin.out, 7 turns, busy ymini2), ms: stall 3 135/136, stall 7 212/281, delete-crash 1 (error) 682/805, 2 366/442, segv 2 1021/707, segv 6 (error) 204/454, draft-segv 7 1690/1840, loftmir in 1.58/1.56 s, out (error) 0.88/0.88 s, links 1 mm 0.9/1.7 s (k). BAR: not both 20 % and 0.1 s slower;
      an error in both versions may be 0.1 s slower. OVER IT: segv 6: 12 -> about 150-380 ms in the first sheets way: mark_dead looks at 766,544 points (18 faces, thin wall), 14 dead, then no cavity (v0.4.112 the same); v0.4.111 stopped at "a sheet's own piece not found". Not solved.
   i) STILL TO PROVE before the sha: E)'s runs; both hose cups, the six slow Shells and the 211 three times, once on a busy machine; feature_times.py; the overlap test (c2/h111/overlap.py) on every changed body (none so far). Anything not proven at 20:30 waits for the next gate, the touching rule before the refusal.
      Then sha, list by name and times to the lead by 22:30; gate 23:00: `FIRST=1 W=<worktree> OCCT_NEW=/home/noshape/keep/bool/hem42/occt42 bash /root/bool-scratch/gate-spark.sh <full sha> <name>`.
2b. bool-wall 32d9897a8d (worktree bool-races; parked/bool-wall is one commit behind): the wider outward wall rule on tonight's code. FIXED: a kept face still facing out has no wall (the part itself passed). Shell tests on ymini 94 passed, 0 failed. RUNNING: bool-wallp wallpicks.out (ends "WALL-DONE"): qa's 375 outward picks that build in v0.4.112
   (39 public documents, britatap's among them) on ymini against qa's record. Into the stack only if all of them are green by 21:30 (a check that refuses a right body is worse than none), else the next gate. Patch 0043: the next gate.
3. TONIGHT'S GATE on spark (sha to the lead by 22:30, start 23:00, FIRST=1), with 2 on top; under it on the branch: the count over all threads with a test that it is the
   same at any load, the quicker points, the ways counted, the second sheet try's rule, mark_dead's mitres on threads (three WIP commits: squash), patch 0043 (OCCT's projection loop asks the time limit and a step of 0 ends it: compiles and
   applies, NOT run on crash957 with an old candidate on a Mac: only if that is shown), patch 0042 and its test, core's a9ea39e380, d66d4432b1. STILL TO ADD: 2b, the
   overlap check (winding by signed ray crossings) if cheap, so a doubled wall goes on to the next way.
   SLOW SHELLS, the lead's quiet Mac, v0.4.111 / candidate ms: stall 3 (error) 98/379, stall 7 161/344, delete-crash 1 (error) 417/552, delete-crash 2 223/353. BAR: not both 20 % and 0.1 s slower. First look with bool-tonight on a busy ymini
   (c2/p1d.out): the stall Shells' sheets 0-13 ms; mark_dead 75 ms (delete-crash 1), 117 ms (delete-crash 2), 147 ms (segv), 115 ms (draft-segv): "inside" 25-52 ms and "cubes" 9-38 ms are its largest parts. Then the cups, the
4. SHELL-HEM-HANG (P1): OCCT patch 0042 = parked/bool-hem42 5c3288a797 (local branch bool-hem42, no worktree). 211 cases 0 differ; the hem test passes with it and fails at its 60 s without. Its gate was stopped at 11:01 for the
   candidate; it may run on spark between 15:00 and 3's (ordinary ticket): `W=<worktree> OCCT_NEW=/home/noshape/keep/bool/hem42/occt42 bash /root/bool-scratch/gate-spark.sh <full sha> hem42` as a unit. The proof: the patch
   acts only on a line at most 200 ulps of its parameter long, which the search looped on for ever or stepped over; it hands over its middle, which the caller keeps when it lies within its own tolerance. Green: tell the lead,
   who installs the OCCT with the land. Never touch /opt/occt or spark's ~/occt.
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
