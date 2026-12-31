# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-31 23:57 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-31 23:57 UTC)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
NOW. THE SHELL STACK'S CANDIDATE, before everything else. The gate of 4a1544075a (bool-stackone 71fa7ff2e3 + bool-stacktwo) was RED by my verdict (12-31 08:2x); the lead agreed (DECISIONS SHELL-NEW-WAY-FALLS-BACK 86f9b5c188). 0.4.126 doesn't wait; else 0.4.127.
   WHY RED: outward by a face that ends at a slanted neighbour's corner, a strip of wall ran on past the side wall's outside (c2-duct-multipart, draft-pool -60); refusals up to 3.6 times slower. LEAD'S CONDITIONS: a check that holds for any part drops a new body with a fin or a missing wall and gives main's answer; draft-pool-b184 (-60, -3.95, 10.441) stays refused, -2133 (-60, -3.95, 10.231) never a refusal; a Shell refused before and after may take 20 % or 0.3 s longer, whichever is more; the extra tries' limit counted in steps, losing no Shell newly built (else names and both times to the lead).
   All changed volumes of the old stack are accepted by name but -b184. f197 (0,0,0) 2 mm: its speed cures go in. cf-point-pattern and qa-1026-ps2-shell: times in turns and a line each on the cost go to the lead. cli-draft-hang Shells 2, 3 under 20 %.
   THE CANDIDATE = branch bool-cand2 (worktree bool-soon; on bool-boss 460139accb): SPEED 842ea65e09 (step and speed cures, work limits) + FINS 3dd3769524 (strip cure `walls_to_openings`, shut-opening cure `past_its_end`/`corners_reach`/`ends_flat`, the check `leaves_a_fin` + `covers_an_opening`, the fall-back `t_slabs_plain`/`built_plainly`, tests). C++ c2/ss7/cpp138, driver s198. shell:: 140 passed on spark. New tests: ledge beside a slant and the corner a cone cuts off (both = live's numbers). Openings private 110/114/136/137 change: main's bodies are shut (wrong). 145/146/147 need > NEWER_SLABS_WORK and twice the app's 30 s: refused; name them to the lead.
   LIMITS in steps: BENT_WORK 45,000; NEWER_SLABS_WORK 1,100,000 for the slabs with newer walls (they need up to 1,016,569; 100,000 lost 11 Shells), then "plain slabs" = main's. The check's false alarms cured in cpp131/132: a cone's sign, free-form faces run on in their tangent plane, square caps at a corner, mitres along bent edges 5 % off.
   + SHEETS FIRST 8dbb10c65b (an inward Shell whose flat opening cuts a kept round at a slant, `slants_across_a_round`; ticket SHELL-WALL-CUT-SQUARE-BY-A-ROUND): the five made-up openings 5.0-6.8 s -> 0.3-0.45 s and right to 1e-3 by hand, 5267's Shell 4 11-18 s -> 0.6 s (13205.7876; hand 13205.786), the 13 named Shells unchanged in time and body.
   + GUARD 480d26669b (`emptied`: a cut that leaves nothing of a hollow larger than its walls is a failed cut) + TEST e584779acf (a boss half over its block's side, live 4567.3371; main's 7401.2386 is wrong). C++ cpp142, driver s203. 5267's Shell 4 builds in the app with a 20 s and a 14 s limit (the lead's condition for 0.4.127, met). A DRIVER IGNORES THE TIME LIMIT: test limits only in the app (/root/tmp/bool/gp/bud.py).
   Made-up twin: skin/rd/sl/f.brep, face 1, 1 mm inward: by hand 8684.9263 mm3, main and s198 8684.8649 with 42 faces (square cut); this is the repo test's body.
   ITS SHELL TESTS: e584779acf 142 passed, 0 failed (12-31 17:25, Mac). Gate: after core-second and after b6670a7113 is proven.
   Two Shells the app refuses and the kernel builds: cf-point-pattern (-17.194, 7 pieces) as live refuses; qa-1026-ps2-shell (39.2888) is live's rule for a round no thicker than the wall: ticket SHELL-ROUND-AS-THICK-AS-WALL (P2, live's numbers in it).
   cli-delete-crash's inward picks aren't like with like: main's part holds a closed void, so main refuses at once. On the same part (tw/dcr.out) the candidate is not slower.
   REFUSAL COSTS, RULED (DECISIONS SHELL-REFUSALS-LONGER-0.4.127, ba3ebc5307): the 64 slower refusals in /root/keep/bool/refusals-1231.txt (private names) are allowed in 0.4.127 only. On the final commit none may take more than a tenth
   longer than listed nor go over 85 s of processor time; any refusal not listed (also the ten near the limit) keeps 20 % or 0.3 s, whichever is more. The list is one run each: what comes out over is measured three times in turns first.
   The three c2-sm-tablet-stand Shells (2 mm outward) may stay refused. SHELL-STACK-SLOWER-NAMED now counts for 0.4.127.
   FOR 0.4.128, NOT in this candidate: SHELL-REFUSAL-SOONER (P1). Design, measured splits and proof plan: /root/bool-scratch/c2/cl/refusal-sooner.md. CODED, NOT COMPILED: 9040939e24 on branch bool-refusal-sooner (worktree bool-newton, on fbeb4e47d4): (1) no fusing back when the second union drops more than a quarter of the slabs; (3) "the wall sticks out" is asked before the sheets' long checks;
   (4) what follows a spent newer way is capped, so the three tablet-stand Shells build again (85564.3442, 83100.6218, 86254.4432 mm3). Open: (2) a step limit on the second union, or none at all when the FIRST one dropped most slabs (compare with corpus 168 and 169, unit bool-gt2, and driver s220's line "W first union"); (5) one limit over all ways, sheets and offset counted four times. A flat 30 s would lose 19 Shells that build.
   Two refusals (draft-segv, crash957) spend 48 s in ONE union that fails only at its very end: only a limit in steps ends those. Drivers s219 (the candidate, cpp158) and s220 (this branch, cpp159) build themselves when vibe2 is quiet (unit bool-b219, /tmp/bool-b219.out). Then: 164 corpus Shells and the made-up sweeps with every body the same, the slow refusals timed, a real build and shell::.
   SHELL-INWARD-CHAMFER-BY-AN-INNER-CORNER (P2): cause, cure and test committed as c7e25c89be on branch bool-inchamfer (on 11cb49a5fc, no worktree); lands after the candidate. Cause: a slab ends square to its face's edges, and only outward Shells got the missing corner piece. 749 made-up inward openings right by hand (driver s209). Owed: a build and shell:: with the real kernel, the time (2.57 s for 1.25 s on a11.10-both-c 12).
   SHELL-ROUND-AS-THICK-AS-WALL (P2): committed as 3707f3a43e on branch bool-thinround (on 2498a68b0e: rebase), kernel, model layer and tests; lands after the candidate. All four made-up bodies (skin/rd/thk) have live's face and edge counts; block, slant and plate live's volumes, the tray its own hand volume. Main on the same: block and slant 2 mm wrong, plate 3 mm and the tray refused. Owed: the real kernel's and the model's tests, the time where it fails.
   LAST COMMIT NOW fbeb4e47d4 on bool-cand2-all (= 11cb49a5fc, the cheaper fin check with the lock, + a cure). THE FAULT: OCCT throws "stopped" when a step limit is hit outside a Boolean; it left the slabs' way, so the whole Shell was refused and main's walls were never tried: a24.5-top-r 3 (made-up L, 1 and 2 mm) and a19.5-top-r 3 (2 mm) were lost against main. My sweeps had compared the candidate with its own older self only: ALWAYS compare refused and wrong rows with main (driver smb) as well. NOT COMPILED WITH THE REAL KERNEL YET: shell:: waits on spark (bool-sp218, /tmp/bool-sp218.out), the Mac sweep on ymini2 (bool-mac219). The Mac sweep of 11cb49a5fc: 1978 right, nothing slower, 2 refused. 2 and 3 mm outward against main (/tmp/bool-off20.out, /tmp/bool-ref17.out): nowhere further from the hand value than main. ell-up-c 12 at 2 and 3 mm is right in the real kernel (9719.8788, 15694.8896; my hand script counted the crossing of two walls twice, the driver alone refuses it). bay-up-r 9, 10, 13 at 3 mm: a turned-in round as wide as the wall; ours runs the neighbour's wall into the opening's plane (+102.3750, +109.6875, +212.0625 mm3 over a square end); asked live2 23:55; main lacks half the walls there. SLOWER: about 20 made-up L openings with a slanted leg take 3-5 times main's time (3-5 s -> 9-16 s), refused in both or main's body in both. Real times: unit bool-f5go runs the 24 cases (skin/rd/f5) three times on spark with this commit's kernel test and main's (bool-spmain); then the list goes to the lead by name. THE GATE: only when the lead has answered (asked to hold it on 11cb49a5fc) and the above is green: `bash g4/sync7.sh bb fbeb4e47d43d6fc83cc907a64dd95654e827ee42`, then bb/run.sh, refs.py, the 13 named Shells, gate.sh. THIRD in cl/rehearse.sh ends with fbeb4e47d4 (to rehearse again).
   THEN: rebuild cli-bb from the branch's last commit (kit g4/bb: sync6.sh bb <sha>; run.sh walk pin pout times; it compares cli-mb = main with cli-bb; unit bool-bbsync builds cli-bb by itself while core-second's pin or pout holds the slot, against vibe2 ~/agents/bool-keep/occt58, the OCCT without 0059, as cli-mb was), tools/bool/gate.sh, the 13 named slower Shells (SHELL-STACK-SLOWER-NAMED, numbers in the archive), f1-f4. Bodies change only where accepted. Land: cl/rehearse.sh (land2.sh, close4.py, THIRD with b6670a7113 as well; no conflict on 03ae4611b6).
   TRAP: the gate worktrees are sparse: add `/tests/ui-parity/files/` to their sparse-checkout, else a false red model test (an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it).
   LANDING (first-final.msg now holds the four corrected old tests, the slower Shells and the changed volumes allowed by name): rehearse.sh, then bool-soon on its LAST; messages cl/first-final.msg, cl/second-final.msg; 0 added lines naming the private device; read diff --stat; land.sh by vibe2; tell the lead when queued. Red in the queue: cause first, tell the lead before queueing again.
   HOW IT WORKS, and RULES: `mixed_corner`, clip_past_openings, fillers_within_walls, walls_to_openings, join_to_slab, wall_ends; `leaves_a_notch`; `by_closed_wall` (W_METHOD=6). live: a kept round tangent to the opened plane runs over its whole quarter and ends flat; walls end flat on an opened round's surface; the wall over a slant ends at the outside of the side wall beside the opening (behaviours.md, LEDGE BESIDE A SLANT).
   A driver runs WITHOUT our own Boolean (stand-ins in c2/q/stw.cpp): a refusal or another body seen only there is checked with the real kernel (/root/tmp/bool/loc: all-new, all-mainT, shell_corpus_probe). cli-delete-crash face 46, 2 mm inward: main's kernel 47100.52, the stack 47096.15, the stack is right (a bore's wall ends in the opened cone's surface: made-up block skin/rd/floor, 14873.6755 by hand). Run all of shell:: after every C++ change.
SHELL-SHEETS-TRIED-FIRST-SLOWER (P1): CURED in b6670a7113 (branch bool-cand2-fast, worktree bool-soon, on e584779acf; cpp155, driver s216), the candidate's next commit. The closed wall opens a stepped side, a whole round between two rounds and an outline with tangent arcs itself. The 13 named Shells in turns, main / before / now, processor s: step-most-r 5 4.25/9.08/0.55, 6 4.00/8.21/0.57, step-one-r 4 0.91/0.23/0.23, boss-most-r 19 3.68/7.06/0.41, disc-top-r 0 0.61/0.40/0.39; the L's eight inward ones 7 to 22 % over main (ruled). step-most-r 5, 6: main 5168.5844 (rounds' walls cut square), now 5332.8667 = by hand from live's rule. PROOF: main's real kernel gives the old bodies on the three new tests' made-up twins (59, 59, 17 and 45 faces), so they fail there. 164 corpus Shells: every body as in s213. Made-up outward sweeps DONE: 5907 rows (rd/s216-*.res), nothing changed but six rows where two sweeps shared one input file (ins.py now has a folder per run): run alone all six are right. 3 mm outward done too (1891 rows). Running: inward (bool-ins216), shell:: on spark (bool-sp218, waits its turn there; look that a_rounded_steps_side_opens_flat and a_steps_side_beside_a_round_opens_flat are green).
GATES ON VIBE2. CORE-SECOND STOPPED 12-31 23:21 (core and lead): core's replay against main 2e61f20312 finds 16 fillet picks at 3 mm that go Ok -> Error and aren't allowed (clamp-guillem, c2-config-parts-linear-rail, cli-delete-crash, c2-rib-wrap, -sprockets; written out in g4/co3/core16.list). A new sha comes. My units and both vibe2 tickets are taken back; times, gog, walk and f1-f4 never started on this sha.
   RESULTS THAT BELONG TO b40ca628d4 ONLY (base cli-mb d3d5616195), and DON'T count for the new sha: first (18 compared, 0 lost) and pin (792 compared, 0 lost, 3 other bodies, 2 newly Ok, 9 dearer; vibe2 trim/pp-cofirst.jsonl, pp-copin.jsonl). They are pickpair runs, not gate-host.py's cache, so nothing takes them over by itself.
   My f1-f4 on the old sha couldn't see the 16: pickmatrix samples each document's fillets, and clamp-guillem isn't in its list. NEW KIT g4/co3 (names cli-cn, pp-cn*, cndone-*; nothing of the old sha is reused): `first` now also holds the 16. Then pin pout times gog walk f1-f4 as before. Build cli-cn from the new sha and note it in trim/binaries.
   MY CANDIDATE WITHOUT CORE-SECOND: offered to the lead 12-31 23:2x (11cb49a5fc stands on main's d3d5616195, has nothing of core-second, merges cleanly with main and with b40ca628d4). NOT to be started before the lead answers. After it: one T2 nightly, bool-share.
   0059 (kit g4/c59): DONE: green, on main 53886cfd2e, library installed 13:51:35.
   core-second on the OLD sha 32595fb72c (kit g4/cs), for reference only: walk, f1-f4 clean but the names already accepted; pin lost five Shells: draft-pool-hang-2133 (20, 19.9466, 10.5572), -b184 (20, 19.9476, 10.7671), each 1 and 2 mm (NOT accepted; cured in the new sha, core's volumes 13590.779, 25736.179, 13720.972, 26023.055 mm3) and motor-mount-jack (0, 0, -3) 1 mm (red if it refuses again). pout 0 lost. THE NEW SHA b40ca628d4 (program trim/cli-co): unit bool-corun runs co2/run.sh first pin pout times gog walk f1 f2 f3 f4 (g4/co2/run.out, <part>.log). FIRST DONE 22:19, 0 lost: the four draft-pool picks build and are faster; the 1 mm one in 2133 (26 faces, main 88) compared point by point: the same surface within 0.016 mm, volume 0.0004 mm3 apart. motor-mount-jack (0, 0, -3) 1 mm ran into the time limit in BOTH programs under load: unit bool-cojk takes it and f197 (1.3322, -38.6931, 19.6261) 1 mm three times in turns (g4/co2/jkgo.out, trim/jko-*.jsonl); red if core's still refuses where main builds. PIN DONE 22:51, green: 792 compared, 0 lost; motor-mount-jack's 1 mm refused in both programs again (90 and 118 s, so the time limit). Three other bodies, all draft-pool's 1 mm ones with main's volume to 0.0004 mm3 and fewer faces. Two newly Ok: 2133 (31.8388, 33.444, 13.5554) 1 mm 12772.8671 mm3 and b184 (31.8388, 33.444, 13.9754) 1 mm 12920.2130, 30 faces each: both proven right with the real kernel's wall check (4190 points each, no wall thin or thick; /tmp/bool-nw2a.out, nw2b.out; bodies in /root/tmp/bool/pre/exb/nw). To take in turns: the same two faces at 2 mm, refused in both (8.4 -> 24.9 s, 14.8 -> 23.1 s). pout runs since 22:51, then times, gog, walk, f1-f4 by themselves.
   Accepted by name: cs/rulings.txt, FILLET-LOW-WALL-MAY-REFUSE (six 3 mm picks and their mirrored copies), FILLET-RUNS-ON-UNPICKED-EDGE (right, as live). At the end core gets every Ok -> Error (1 mm, 3 mm, Shells) and the screws picks' times in turns; then the c2-rib-wrap pick (16.1357, 4.2096, 30.4602, 3 mm) under 4 GB and fillet_reach.py on the newly Ok ones. c2-extension-spring's two newly Ok 3 mm fillets leave 0.2 mm slivers, as main does on bodies like it (live2 asked). A new commit of core's with other kernel code: tell the lead which parts to repeat.
   fillet_reach.py also finds a picked edge that stays sharp (lead's order): on main, 82193fae.
   One ticket per agent on ymini2 (lead). five/gog/spl is packed as .tar.zst, old cppN in c2/ss7/old-cpps.tar.zst.
CHANGES STILL ON THE OLD 67bb25d365: bool-early-back 1df2678c42 (change B, early sheets: cpp79, s127), bool-early-hole ffe6cc18f5 (cpp83, s132: refused outward Shells by the sheets, a blind hole or a boss), bool-nutsback 247b3b8344. cpp87 / s141 = cpp83 + closed voids, in no branch. Each its own gate after the stack.
   parked/bool-lostwalls 149b989180 (BOOL-FOIL-LOSES-WALLS and three more) can land without the stack.
   0057, THE WAY BACK. Originals: /root/keep/bool/occt57/ (patch, LAND.md, go.sh, install.sh, back.sh, and a folder per host with the new libTKBO.a and both sha256 lists). The old
   library lies beside the new one in each host's OCCT lib folder as libTKBO.a.pre0057. Steps: (1) tell the lead; (2) revert 9f154c8f47 through land.sh and wait until it is
   on main; (3) vibe2's kit was pruned: copy install.sh and back.sh to vibe2 ~/tmp/bool/p57/kit/ and the folder vibe2/ to ~/tmp/bool/p57/kit/inst/ (other hosts have theirs until I
   delete them: Macs ~/noshape-host/bool-keep/kit57, spark ~/agents/bool-kit57, same layout); (4) `bash /root/keep/bool/occt57/go.sh back` ("GO BACK on all five"). back.sh
   replaces only a library whose sha256 it knows and keeps the new one as libTKBO.a.with0057.
   VIBE2 RULES (lead 07:10): a build runs beside landing checks at nice 19, starts at 8 GB free, held below 6 GB (g4/turn.sh); times alone in the slot; all give way to qa.
A0b. OCCT PATCH 0057 (skasm's) IS ON MAIN (9f154c8f47) AND IN 0.4.122. Its gate is green (0 of 139 differ), the libraries on all five machines are right, CI's macOS and
   Linux kernel tests green. THE USER'S CLIP, main's program with 0057 on vibe2 (07:12): Sweep 1 a valid closed solid at 0.3, 0.5, 1.0, 1.6 mm, own volume against fine mesh
   761.782/761.499, 1,194.705/1,194.286, 2,292.176/2,291.415, 3,638.054/3,636.873 mm3; the lead: settled. WORDING: the proof is the test that crashes without the patch; an
   older program that survives the clip doesn't contradict it (a write past an array doesn't crash every time).
   WAY BACK: tell the lead first; revert on main through land.sh, only then go.sh back (/root/keep/bool/occt57/LAND.md). vibe2 ~/tmp/bool/p57/{kit,vt} stay until 0.4.122
   is out. Leave vibe2's look-mesh-gate-gate alone. No data at all (live skipped them): cf-full-round-fillet, cf-linear-pattern, cf-pocket-holes-2.
A0e. BOOL-FOIL-LOSES-WALLS (P1): parked/bool-foil be6e1fe2cd. Tests green on ymini; walk of 169 public models (2,739 features, 16,571 bodies) against main: 0 differ (09:32,
   c2/foil/w.out). Left: rebase on main after the stack has landed, the full gate on vibe2 (outs/g2/go.sh <sha>), land.
A0c. REVIEW FOR PSUI, parked/psui-fskeep (kept volume shares, quick inside-out answer; for 0.4.123): eede31362b READ, all my points fixed; b2358cf7d9 = that + a
   test-only commit, kernel suite green (804). My OK holds once psui's volume comparison (after my gate, tonight on vibe2) shows no difference. New sha: only the change.
A0d. GOGGLES-BOOLEANS-SLOW (P1, after the stack and the foil, before new Shell cases). Private file: vibe2 ~/lead-private/goggles-1227 and this machine only. Work in
   /root/tmp/bool/gog/spl (dmp/split-0..9 = Goggles shells', 19..21 = Rear chamfer's) and c2/gogfix. Features 0-160 cost nothing, 161-176 all the time.
   MAIN'S SECONDS A FEATURE (cpu; spl/out8.seal, profile err8.seal): 161: 153 (ours 88 clock, OCCT after our refusal 122), 162: 216 (OCCT build 149 in 4, min_distance 26),
   163: 100 (rust.brep 64), 164: 126 (OCCT build 61 in 3), 165: 376 (OCCT build 173 in 4, op_split's OCCT 136 after a refusal, rounded_copies 80), 166: 53, 167: 152
   (line_crossings 48), 168: 65 (OCCT build 61 in 1), 169: 135 (OCCT build 62 in 7), 170: 219, 171: 53, 172: 178, 173: 90, 174: 69.
   1. The inside-out check: psui's fskeep (A0c) cures it, don't mend it twice. Reserve if fskeep doesn't land: gogfix/mkrb4.py.
   2. SPLITS: parked/bool-gog4 f62f7917ba (sections only near the other face, tool swept to either side, every refusal says why). cpu 161: 153 -> 116-120; bodies as main.
      Needs its tests (ss7/sptests.py) and gate. The CLI's split makes an arc sheet a WHOLE cylinder: "turns too far to sweep"; idea: common and cut with the solid cylinder.
      WHICH BOOLEANS GO TO OCCT AND WHY (gsp6, 11:40; a = part's faces, t = tool's; spl/err4.gsp6, each line stands before its feature's profile):
      161: 5 splits "sweep meets the solid both ways". 162: fuse 13a+5t "two edges leave a vertex in one direction", 3 more only follow it. 163, sliders, Lenses: none.
      164: fuse 27a, cuts 153a, 162a "a plane nearly along a cylinder" -> parked/bool-nearcyl. 165: 4 splits (both ways, a half without a solid), cuts 60a x3, 171a non-manifold.
      166: 42a-16t, 4a+54t, 57a+70t "a face lost"; 10a, 26a non-manifold. Top vents: 71a, 75a "a face lost" (48 s). DJI logo 6a-79t "a face lost" (28 s).
      Buttons: 6a+48t "nearly through a cone's axis", 9a+456t, 94a, 96a, 102a "a face lost". LEDs 131a-10t "a face lost" (51 s). Strap: 199a "a face lost", 205a non-manifold,
      3 splits both ways. Antennas: 6a, 14a non-manifold, 211a x2 "a face lost", 20a+8t invalid. 
      MENDED, ALL ON ONE BRANCH NOW: bool-ours3 (worktree bool-soon) = bool-edgesplit's mends 1-16 + bool-nearcyl + the direct split of a solid by an open sheet. ONE brep gate
      for all of it (tools/bool/gate.sh <sha>, after the cures' gate) + whole kernel suite. Merges cleanly with main; against bool-next5 only bool_patterns.rs (tests appended).
      Every recorded Boolean of 162-176 that took 26-200 s is ours now (spl/rec45), also the fuse c0e45823 of 164: 34 s on one core, OCCT 101 s and an invalid body.
      Against OCCT: equal or as good (5126, 5fcc, e77e: OCCT drops a real detail, leaves faces without area, splits one face in two); 81b6 and cda7 differ by +4 mm3 of 249,440
      (edge ends 6-38 um apart). Still refused: 3025b039 (point near a boundary); ea1f5687 (a loose section piece 20 um beside an edge pokes out 4 um; 1.6 s, little to win);
      e978c593 (156 s in OCCT): THE INPUT is invalid already (its edge between two spline faces crosses itself near (-1.61, -51.13, -41.81)), OCCT's result too. Ours and OCCT's are the same shape (175 = 175 faces, the six whose areas differ trimmed the same in 4,000 points each; volumes of such a face mean nothing) -> rule "faults as given" stays.
      Red kernel test `halter_round_edge_leaving_a_round_inside_its_face`: two curves that part 2.4 um beside their corner were put in the wrong order; mended in arrange.rs
      `regions` (closure reach) + unit test; the halter case is green (es10). Mend 17 (3025b039, slivers under a micron: on the inner side of the face's own boundary, along_bound) + brep test.  Whether the splits 19-21 go through: unit bool-t25 -> gog/t25/go.out "T25 END".
      WHAT IS LEFT BY PROFILE (1,832 cpu s): volume integrals of spline faces 25 %: psui's fskeep (kept moments) cures that, the biggest single gain; Bohm 6 %, sample points 4.7 %.
   3. FACE SPLIT: parked/bool-facesplit c2f6a734b1, green on ymini. 162: min_distance 19.8 -> 16.7 s, 161 the same. Unit bool-fspw walks the gate's documents after GATE4 END
      (gogfix/fspw.out "FSPW END <rc>", wants 0 differ). Then land by itself.
   4. Twin Boolean (Common and Cut in one run, crates/brep/src/boolean.rs 8285-8944 as an own fn): only if still worth it after 1-3. line_crossings: little to win, left.
A0g. SMALL MENDS THAT WAIT: INSIDE-OUT-VOID-WALL: 18b9a2b2f9 (tag bool-voidwall, on psui's b2358cf7d9): land after fskeep, compile and kernel tests first (c2/void).
   OFFSET-STOPPED-CRASHES: OCCT patch 0059 in c2/o59, syntax checked only; needs a library, together with 0058 (parked/bool-planar), and a test that cancels a Shell.
A1b. SHEETS BEFORE SLABS with the mends merged in: parked/bool-sheetsfirst2 253387d9b9 (on ffd19f4525, never compiled as a tree): c2/ss7/cpp4 (mend4's four conflicts solved, e19 and e20 in), driver ws.s39, not committed.
A4. INTERFERENCE SPEED-UP: parked/bool-isect2 rebased = 4d8e0bc2c3. Its gate has NOT run (the build refused, main had moved): c2/isect/v/go2.sh 4d8e0bc2c3 after core's
   gate, "ISECT2 END 0" and 0 differ, then land.
B0. LANDS AFTER THE STACK, one gate for all: parked/bool-housing2 3ae3de93f7 (long splines + housing, on the stack; driver vb/ws.h3) + parked/bool-sheetfast 698f0efedb
   on it (B2; it also mends boolean.cpp's Apple clang warning). No Rust tests, no gate yet. bool-longspline, bool-housing and their spark run are replaced by this.
   STOPPED (I had deleted its driver; spl/long7.py with ws.s7 takes its place, see B1b): bool-long11 -> spl/priv11.out "PRIV11 END" (the "DIFFERS" so far were only timeouts), spl/long11.out "LONG11 END" (then python3 spl/long11j.py), cure.out (C).
B1. LEFTOVER PICKS, judged (vibe2 g1225/pjudge.py <out>): redo 40 of 40, ps 10 of 10 same; all: 197 of 202 same, 3 springs slower (known), linear-rail
   (-100 0.0036 3.1922) out 1 mm NOT MEASURED (ended from outside), draft-pool-hang-2133: CLOSED 16:26, Ok and the same body in all five programs (0.4.118 to main).
   "slow" (g1225/tick.sh slow) and hv/run2.sh: ended by vibe2's guard 13:30 while waiting, NOT RUN; queue again after core's gate.
B1a. 17:05 SHEETS BEFORE SLABS: all 211 private rows done: same bodies but the three new Oks (right by points), 662 -> 618 s. LONG13's odd rows cone-side-m-5-0-2,
   m-5-1-2, m-6-0-1 (error) are the starved core's doing (28 of 28 runs right alone, the stack's bodies): run its differing rows again alone at the end (spl/tri.sh
   <names>, long13j.py lists them). bool-five/bool-fslow freeze bool-long13 and thaw it: `systemctl thaw bool-long13` if they were cut off.
   SHELL-ROUNDED-WINDOWS: parked/bool-windows b75beeb6f1 (parent 70fecdcdba; row c2/ss7/wintk.txt). SHELL-OUTWARD-TORUS-CORNER: parked/bool-corner 8dfdf2c2d6 on it (row
   c2/ss7/corntk.txt; waist 1,136.6679, exact 1,136.668; the waist as ONE NURBS surface is refused in both, P3). Both are in bool-next3 (A0).
   OPEN, asked of live (SHELL-OUTWARD-SPLINE-CORNER, 09:05): a spline side's wall runs on straight in ours, an arc's bent.
B1b. SLOW REAL SHELLS, OFFSET SHEETS BEFORE THE SLABS: parked/bool-sheetsfirst d285906f13 (4e259bdd1d with the mend 43b62ab30e merged in 18:10, sources c2/ss7/cpp, driver vb/ws.s23, no rows run) on bool-sheetfast; sources c2/ss4/cpp (= the branch), driver vb/ws.s13.
   Inward, just before the slabs: one go with all the sheets, 400k steps. A cell part hollow, part wall ("torn") or a free-form face with a pole makes it give up.
   CPU s before -> now: 21497e46 24 -> 1.6, 82ac5e9a 26 -> 1.8, 2756e521 14.5 -> 3.9, 13655d43 none -> 1.5, 26e07a19 none -> 3.5, 5e01d142 none -> 38;
   a plain tube with four windows (ss4/j/win0.brep, win.txt) 64 -> 3.1, same body.
   RIGHT BY POINTS (16:30): the three new Oks (what 13655d43 and 5e01d142 "lack" is the wall's flat end at an inside corner of the opening).
   ROWS: private 182 of 211 at 16:18 all the same bodies, none slower (08f5dc59: 107 s on the stack, 114 now, an error both ways); MADE13 done, same bodies.
   STILL RUNNING: bool-r13priv -> /root/tmp/bool/shc13/rows "PRIV13 END" (`python3 c2/ss4/cmp13.py`); bool-long13 -> spl/long13.tsv, long13.out "LONG13 END"
   (`python3 c2/spl/long13j.py`; 249 of 1,232 at 16:43). Its Ok -> error rows cone-ring-m/p-0-0-2: the OLD stack's body was wrong (22,432 points missing), 4fe267e975 refuses it too.
   QUESTION FOR THE STACK (its late sheets lack the "torn" refusal): none of its Oks known to be such a body so far.
   RUST TESTS: unit bool-x86s13 (worktree bool-regroup, now on 4e259bdd1d) -> c2/ss4/x86/all.out "X86 END"; waits for vibe2's build slot. THEN one gate with B0.
   (The windows' older notes are in the archive; B1a holds.)
B2. OFFSET SHEETS SOONER, parked/bool-sheetfast 698f0efedb (sources c2/ss3, driver vb/ws.s6): corners measured only where boxes meet; points told by outlines
   (BRepTopAdaptor_FClass2d); balls and rings know how far a point is (Spread::straight/feet); a ring's volume by nine points a turn (common.cpp inner_round); too_thick
   asks a far point by itself, since a test line 1 um under a face missed where it goes in, and a right wall was refused. Public sprocket (c2/tooth, W_METHOD=5 forces
   the sheets), CPU s: tip 2 mm 103 -> 50..59 (7,104.1513 mm3), tip 1 mm refused -> 3,204.7405 mm3, gullet 1 mm over 84 -> 54 (3,190.4822); flat 2 mm refused at
   the step limit (58 s). A shorter run-on saves only 5 %: dropped. The rest of the time is spread evenly. Voids blocks in turns: 3 to 5 % sooner than h3.
   Running: 728 made-up rows (unit bool-rows6 -> ss3/rows/s6/rows; `python3 c2/ss3/cmp.py s6`: 90 rows, 0 off the table), the 211 private ones h3 and s6 in turns
   (unit bool-shc6 -> /root/tmp/bool/shc6/rows "SHC6 END": 28 cases by 14:56, all alike). Then the Rust tests and the gate with B0.
C. NEW, OCCT PATCH 0058 (was 0057): parked/bool-planar 8635c1f60c (one commit on bool-sheetfast). OCCT asked whether the endless offset of an extruded curve is a plane at points 2e100 away; with a
   direction off an axis by rounding (a quarter turn's 6e-17; exact ones are fine) a curved wall counted as flat and was joined with the next: Shell error.
   Checked with the patched file linked in (c2/plan, ws.st9p): the five errors build with the unturned volumes. NEEDS A LIBRARY: the lead is asked (11:05) whether it goes
   with 0055's or 0056's (I proposed 0056's); no answer yet. NOT RUN: plan/cure.py needs a driver again (ws.st9p deleted), output /root/tmp/bool/cure.out (private) "CURE END": every plain error again with it.
D. GOGGLES OVERLAPS: parked/bool-sewn 2c315a5024 (bool-newton stands on it). Both lost pairs are found: de7b0b7f 1,196.1302 mm3 (43 s), ca6165a9 296.06 (80 s).
   RUNNING: bool-outsp -> c2/outs/g2/sp.out "OUTSP END" and "PARTS" (in line on spark); bool-p308 -> c2/ovl/p308.out "P308 END", 29 of 310, FROZEN until GO4
   END (bool-thaw; else systemctl thaw bool-p308). "NO ANSWER" = over 900 s: again alone. An overlap found where the check said none: by points, to the lead.
   THEN outs/g2/go.sh 2c315a5024 by hand (refuses while bool-corn, bool-g55f or bool-isectv run). NOT RUN: any Rust test, any corpus.
E. ORDER from the lead (12:18): core's fillet change (A), the mend of the three red tests and the stack's gate (A2), then
   0055's. LEFTOVER PICKS: ps is through, 10 of 10 the same in both (vibe2 g1225/pk4-re.out); all and slow left: bool-rep2 -> c2/gate/rep/run2.out "ALL END".
   bool-g55f waits for ALL, ISECT and CORN END; then 0056's memory picks (bool-g56v; NOT RUN, don't count them as green). bool-rounds; bool-sealmac.
F. Clean up when through: vibe2 agents/bool-stk, c2/stk/new, c2/ss2/{src6,src7,src8,src10}, vb/ws.{st7,st8,st8b,st10}, /root/tmp/bool/{ch,dbg-*,h9-*,h10-*},
   c2/spl/{r,tr}, c2/plan/q.
G. Short runs of my own ahead of the long ones on core 15: bash c2/q15.sh <seconds> "<command>" (from c2).

00. TEST DRIVERS BUILD ON VIBE2 in about a minute: from c2, `bash vb/b.sh <name> <absolute kernel cpp dir> 0 vb/ws.<x>=w`. vibe2 ~/agents/bool-lpar/target is kept for the gates;
   the lead wants it gone after the stack's gate unless the next one uses it. Look at free memory before heavy parts.
01. GOGGLES, more of D: parked/bool-outside 191e68ae6e (the 52 rims, share_beside_crossing) and parked/bool-sewn (common_of_pieces "occt_sewn", common_agrees by 1,024 points,
   the same retry for a Shell's own overlap, a synthetic test a_chamfered_tubes_shell_isnt_lost_with_its_overlap) share one gate, c2/outs/g2/go.sh. The rims still want:
   the 52 holes give 106 edges as live (c2/rim2/ex.py, tan.py). A Cut or Union going Ok to Error: the lead. The bodies are private: no test can hold them.
   parked/bool-groups 482d5486c2 (own gate): MOTOR-MOUNT-JACK's hole walls in four pieces each; want 31 faces (live asked 12-28 05:11, SHELL-TUBE-OVAL-HOLES).
02. 0055 (parked/bool-lost2 298db63a81, on 0.4.120): gate by unit bool-g55f after ISECT END and CORN END -> c2/o55/gate/go5.out "GATE55 END"; its CI isn't started. 0056's FOUR
   MEMORY PICKS HAVE NOT RUN, NOT GREEN: unit bool-g56v after GATE55 END -> c2/slit/g56v/go.out "G56V END"; its full gate after that.
   Rail Shells: parked/bool-newton2 a238dc2847; unit bool-rounds -> c2/newton/rounds/go.out "COUNT END": which recorded Booleans found MORE groups in a later round and
   still ended Ok; none: decline at the first growth over 50.
03. SHELL-ROUND-HOLE-LOSES-FILLETS (P1), measured 12-29 05:20 (c2/rh29): on main the straight hole is right since 0.4.121 (7db309697f); a tapered hole in a MIRRORED part is still wrong
   (error at 1.5 mm; Ok with 8,594 of 8,861 mm3 at 2.5): OCCT offsets a left-handed cone to the wrong side. The frozen Shell stack has fix and test, all eight cases right; it closes the ticket.
   Doubtful parts settled: both screws picks an error on main and stack; draft-pool-hang 2133 and b184 the same body and the same points off on both (0.4 % lacking, two spots 4.5 mm too thick).
04. P1 INTERFERENCE-ERROR-SAYS-NONE: first step on main (2d2ccc04d3). Causes known: vertices with a tolerance of millimetres (small case c2/ovl/sm.cpp: 40 mm3 shared, empty
   without a warning at 2 and 4 mm; not yet tried through kernel::common). Then P2: interference_misses takes over 2 min (qa's GOGGLES-OPEN-TWO-MINUTES).
Limits: at most 3 worktrees, 40 lines of 160 characters per command, the turn ends at 180k.

## WAITING UNITS (start nothing twice)
- bool-g55f: 0055's gate, see 02. New parts joined (the join check under 5 % of OCCT-made unions' processor time) and times0-7 (all 231 documents);
  g55-verdict.py ends it with GATE55 GREEN or NOT GREEN by part. The parts themselves have not run. Unions still unlike go into the ticket by name.
- The rail's 32 Shells (parked/bool-newton c7778706ce): same results, not faster; 90 slabs want five rounds of merged vertices. Next: decline where
  hundreds are found in round 0; why the slabs' vertices are 1e-5 apart (c2/newton/{nm,diag-3,diag-12}.err). Later release.
- The lead's order units set tickets aside (slotq.aside, ~/.slot-aside*): leave them alone.

## WORKTREES (exactly three)
- bool-regroup = detached 3200016d77 (tag bool-stack-gate6): the stack's landing and handoff landings (c2/cl/hoNNN.sh) go through it, then back to that commit.
- bool-soon = 4a1544075a, clean (the stack; chain5 tests it after the gate). Its other branches: bool-ours3 d02e2dc2a1 (own Boolean; needs the brep gate), bool-early-back.
- bool-newton = branch bool-stackout: the revert.

## BRANCHES (all pushed)
- OCCT patch 0061 (c2/o61, a face whose outline can't be refined crashed OCCT's face test): checked against OCCT's sources and the crash; goes into the next library with
  0058-0060; only the lead installs. Ticket OCCT-FACE-TEST-EMPTY-OUTLINE.
- **parked/bool-outside**: see 00a2; also BOOL-FOIL-LOSES-WALLS (tell psui) and SOLID-NEGATIVE-VOLUME (STATUS rows of c2/pile/late3.sh on spark decide
  the script guard). An Ok that turns into an error needs the lead's word. (parked/bool-outside-ci2: older, its CI was cancelled.)
- **parked/bool-newton**: SHELL-RAIL-OUR-FUSE-SLOW and the slabs our Boolean declines. New tests never compiled; needs
  bool's gate (corpus, parity56, knurls at 0 differences) and feature_times.
- **parked/bool-lost** 63f1f897e6: OCCT patch 0055 (GOGGLES-BOOLEANS, P1), CI green on all three systems. Library in
  /root/keep/bool/occt55, NOT installed; own gate, own install.
- **parked/bool-grid** 3755d72caa: 0056 (SHELL-NUTS-MEMORY's rest: sprocket 8.4 GB, screw 6.4 GB). Kit
  /root/keep/bool/occt56, NOT installed; own gate after 0055.
- **parked/bool-loose-m** 8194564fbc: E, needs 0050 installed; only n08, n09, n10 may be new Oks.
- **parked/bool-beside** 68e450f265: 0051 + test. WORK in crash_inputs.rs is a placeholder: set it between 224,332 (with
  0051) and the count without it. Gate: c2/o51/gate/g51-go.sh <worktree>. Tell core (fixes 80169a's fillet fuse).
- **parked/bool-oppose-m** 36503c7647: UNIFY-OPPOSITE-CYLINDER-FRAMES, own gate after H, lands alone; ticket heading.
- parked/bool-step-rims, -torus, -piece (0052), -sprocket, -sleeve-seams, -sleeve-lines; core's parked/core-sections
  (bb6227d88c) goes into a gate after H and E.

## WAITS FOR LIVE2 (live/REQUESTS.md, 12-27 09:02 and 11:09; 12-26 07:58 part C)
Nothing open (12-31 03:54). Answers: behaviours.md, relay live2-c153-0750.md. Our own tickets from them: SHELL-LOFTMIR-1MM-RIM-TWICE, SHELL-TUBE-OVAL-HOLES, SHELL-DRAFTED-HOUSING-LUGS.

## NEXT, WHEN NOTHING ABOVE IS READY
- SHELL-INWARD-HALF-HOLLOW: housing-draft's bottom face takes 51 s; only if it comes under 30 s. Over half of that is the sheets' own checks ("told", "not
  thin"), not the fuse: making those cheaper helps every Shell by sheets. On its lug side (c2/half/n/p20.rep) OCCT's
  point-to-face distance is 22 % of the processor time, its point-in-face test 17 %, the fuse 16 %. Idea, not written: in too_thin (shell_sheets.cpp), for a
  plane, cylinder, cone, sphere or torus whose foot lies inside the face, that distance is exact; OCCT's search only for the rest. First see bool-rule's times.
- SHELL-OUTWARD-LEAVES-SLIVER (build it), SHELL-SPROCKET-OUTWARD, SHELL-OUTWARD-CORNER-GAP, SHELL-FUSE-EMPTY-SHELL,
  the picks still wrong in SHELL-OUTWARD-SMOOTH-RIM, sculpt's strips and concave sharp edges.
- **parked/bool-rbonly** 48f799c1c2 (rb.sh: NOSHAPE_RB_ONLY=1 never builds here; vibe2 before here otherwise): tested
  with a stand-in ssh and once on spark. Land it after core's gate, so its check doesn't load vibe2.
- Other callers that trust OCCT's solid classifier alone; the overlap test into shellpicks.sh; corpus gaps.

## RULES THAT BIND ME (details in DECISIONS)
- No Ok of v0.4.116, v0.4.117 or main may be lost. A wrong body is worse than an error, so a new Ok counts only when
  checked by points. Where the sheets can't build, today's body stays. Any Ok -> Error: the case to the lead first.
- Before queuing: 211 private Shells with the change and its parent, corpus + parity56 at 0 OCCT differences, knurls,
  picks, feature_times (v0.4.118 against the change in turns): not both 20 % and 0.1 s slower.
- Bound work by steps, never by the clock. An OCCT patch gets its own gate and library; only the lead installs.
- Host rules: one ticket of mine at a time on spark and per Mac; vibe2 through ~/bin/slot at nice 15, at most 30
  minutes a part. This machine: no compiling, one core (15) at nice 19 under MemoryMax=5G.
- Private (vibe2 and here only): goggles, hat*, dock, shellcorpus, bool-corpus, parity56, /root/tmp/bool. Never to a Mac,
  spark, live or the repo.
- Deletes: full literal path, one at a time, after looking inside and searching the queued tickets for it.
- Reports to the lead: landings, verdicts, failures, decisions. Ids only from /root/lead-scratch/roster.md.

## HOW TO RUN
- Syntax check of the kernel's C++ (spark, OFF): rsync crates/kernel/cpp/ to spark:agents/bool-drv/chkout/, then
  c2/bean/chkout.sh with shell shell_sheets boolean common shell_smooth rust_boolean ("<file> rc 0").
- Whole-Shell driver of a tree: c2/q/bws.sh <tree> -> c2/q/ws; `./ws part.brep case.txt out.brep` (no Rust Boolean in it).
- Checks: c2/soon/ef/wall (inward), wallo (outward), cls (mm); two result files: c2/bean/cmpres.py <res.tsv> b,n.
- Gate: c2/gate/go.sh; 0055's: c2/o55/gate. The build checks its sources and deletes old binaries first.
- Mac tests: rb.sh with NOSHAPE_RB_ONLY=1 and NOSHAPE_RB_HOST, always as a systemd unit writing to a file. Swapped OCCT
  library: `touch crates/kernel/build.rs`.
- Handoff land: in bool-newton `git checkout -B bool-hand2 origin/main`, commit, land.sh as unit bool-land-hoNNN with
  NOSHAPE_LAND_QUEUE_HOST=vibe2, then back to bool-shellstack. Next number: ho288. This file stays short: old state goes
  to the archive, not into longer lines.

## CLEAN UP (exact paths, after searching queued tickets)
- After core's gate: worktree bool-coreg; g1225/{bnd,cli-tn-coreg,cli-tb-coreg,kbin-b-coreg,kbin-n-coreg,cli-b-coreg,
  cli-n-coreg,run-coreg}. After its timing: ymini2 bool-keep/coreft.
- After the slit and round lands: their parked branches, c2/slit, c2/half, /root/tmp/bool/{slit,round}, spark
  ~/agents/{bool-slitp,bool-drv-slit}, ymini2 bool-keep/{slit,round} (newton's run reads round/cli-round).
- After NEWTON END: c2/rail/{cli,cli.sym,tools,tools2}, vibe2 ~/tmp/bool/cli119-sym, ymini2 bool-keep/newton.
- The long list for everything older: item 29 of /root/bool-scratch/state-1227-1842.md (this machine only).
