# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-26 16:52 UTC.

## RESUME HERE (12-26 16:52 UTC). (c2/ = /root/bool-scratch/c2/). Order (lead 16:1x): H's full gate on one sha, all green by 01:00 or it goes into the next cut (one line why); meanwhile the vase's steps on whichever host counts first, equal to main within a few per cent: limit 1.5 times the count, that test lands alone; 0051's gate never beside H's on one host; UNIFY-OPPOSITE-CYLINDER-FRAMES. End turns at 180k; report only a landing, a failure or a decision needed.
YMINI: bool-hm3 is green on H's final sha 3ad79b77a6 at 16:31 (CLI, the tests of kernel, model-core, model and ops, clippy); only its timing (feature_times, ticket 41045, next after core's) is left: c2/hland/hm3-t.out. Then design (97448), psui-bom, my 12396 (bool-vmac) and 55512 (bool-steps). ymini2: 77022 = bool-mp, H's picks; 34697 = bool-uni2 (the corrected test) comes after design, look and core.
RUNNING (never restart; watch with `timeout 7100 bash c2/w.sh <unit>`): bool-rim3 (c2/rimg/go3.sh on vibe2, from 15:52: kernel tests built 16:10, CLI next (build3.out), then run3.out and rim3-<part>.out: shells bool parity knurls three heavy verdict picks1 picks2, then nt3-run.out, time3.out); bool-hm3 (ymini: c2/hland/hm3.out, hm3-t.out); bool-mp (ymini2: 1,688 picks with hm3's CLI: c2/rimg/mp.txt);
   bool-uni2 (ymini2: parked/bool-oppose bc48b877bb: the corrected test in every order: c2/uni/uni2.out; the other 788 kernel tests passed); bool-steps (ymini, its source synced already); bool-spk51 (spark: 0051's tests, c2/o51/spk.out); bool-col (E's 20 picks, c2/out/col.out);
   THE VASE'S STEPS, main against E, asked for twice, the first answer counts, then stop the other: bool-vmac (ymini since 16:20: branch bool-vase = main with the test change alone e58c638ce7 in worktree bool-loose, then E's files over it; c2/vase/vm.out) and bool-vsteps (spark; c2/vase/steps.out). CPU time on spark, five turns: main 3.8-4.4 s, today's E 3.5-5.1 s, the same body. bool-spk51 (spark: 0051's tests, c2/o51/spk.out); bool-col (E's 20 picks: only n08, n09, n10 may be Ok).
H. SHELL-OUTWARD-SMOOTH-RIM (P1; worktree bool-soon, branch bool-rim = parked/bool-rim-land 9bb4c19951: 4c84dff142 code, two of tickets, 9bb4c19951 the fix below on main of 11:23; the gate's 56906dc2e8 has the same code; 05:00 cut of 12-27: queue by 01:00). Gate of the old H (56906dc2e8): bool, parity, heavy, knurls, shells, verdict, three rc 0. THE VERDICT NAMED TWO CHANGED SHELLS: 9488beaf (same body) and b64c8b4e: A HOLLOW LEFT OUT.
   Shape: `opens_smoothly` (shell_sheets.cpp) -> the offset sheets once before the slabs, RIM_WORK 450,000 steps; where they fail today's body stays (named in the ticket: two britatap picks, tablet-stand 0 0 15.5358 at 2 mm).
   THE LOST HOLLOWS (fixed, H is now 3ad79b77a6 = parked/bool-rim-land): the sheets built where main's failed and left solid what nothing joins to the opening; main's slabs take it out. A curved opening inwards stays with the slabs. By a flat one a sealed-off hollow stays solid only if it has a free-form wall AND shares a face with another piece (one hollow pinched apart: the hose's, 30 % of its open one, live leaves them solid); any other goes to the slabs first. No size in it. Tests: a_block_nothing_joins_to_the_opening_is_hollowed_too (necks 7, 8.5 and 40 mm, three blocks) and T2 made_up_shells_keep_their_hollows (732 Shells of ten bodies against tests/data/shell/hollows/expected.tsv), run in gate-host.py's shells part for good. Of the 732 all inward ones equal main; 46 outward ones have more wall, all counted point by point: right. Found on the way, on main too: P2 SHELL-OUTWARD-LEAVES-SLIVER.
   THE GATE COUNTS ONLY ON 3ad79b77a6: every part of bool-rim3, bool-hm3 and bool-mp above. GREEN so far: shells 16:32, bool 16:39. THE 211 CORPUS SHELLS (H = its parent but for 9488beaf16edb737, built by the sheets now, same volume and counts): 112 build, 99 are refused, 88 of these with their reason (the walls fill the part 27, Parasolid has no cavity 39, can't shell 22) and 11 with a bare "shell failed". SIX of the 11 would hollow nothing (ruling 88e8c865e1): 054060d1fed3d686 1c3f954f460d1153 3141abd3d6a7d977 3a8674c8a186f0e1 8e6576376acba8e9 c4686951910b33d5. THE FIVE THAT REALLY FAIL: 08f5dc590ba5b8e8 (no cavity from the sheets, slabs fail; LIVE BUILDS IT, 0.5 mm, 9,015.733 mm3), bf37be3515210bc5 (the slabs' fuse; LIVE BUILDS IT, 0.5 mm, 40,309.664 mm3), 0b0f65ef84ee7747 (a free-form face without a slab; live: error), 86905a5b924022e6 (a wall from a smooth edge; live: error), ea88061493ac8fb1 (no cavity from the sheets; live can't import the part).
   THE THREE TIMING ROWS, done: c2-impeller-loft Move face 2 is core's (lead: accepted). cli-draft-segv Shell 7 Error -> Ok IS RIGHT (1 mm, 45.27 mm3 out, valid, closed, 0 of 24,453 points wrong; H's parent errors). cli-suppress-stall Shell 7: the sheets fail, main's body stays and is right (0 of 11,393 points); no certain cheap test, in the ticket (the fix saves its second part's try). Tools: c2/hland/loc/fx.py (a feature's parts before and after as STEP), c2/bean/w7 (points against the wall by distance).
   TO DO: read those parts; time3.out (not both 20 % and 0.1 s slower; tablet-stand's 2 mm pick tries for 2.4 s of 13 and fails: tell the lead);
   then `bash c2/ball/land-go.sh bool-soon c2/hland/hm3.out rim` (stop it if it lists doubled rows); the picks that change on purpose to qa (c2/rimg/time.list without q15); the release-note line to the lead:
   "Shells to the outside of a part whose opened face runs smoothly into a rounded edge now go on past the opening, as in Onshape". After the gate delete on vibe2 ~/agents/bool-lpar, g1225/{kbin,cli}-{lp,rim}.
0051's GATE IS WRITTEN (c2/o51/gate): once H has landed, rebase parked/bool-beside on main in a worktree, then a unit with `bash c2/o51/gate/g51-go.sh <worktree>` (it refuses while bool-rim3 runs; it builds the same source without and with 0051 in vibe2's agents/bool-lpar, so keep that folder until then). C. 0048: LANDED 15:19:46 (52ded3db), on all five hosts. D. 0049: DROPPED, reason in P3 SHELL-FUSE-EMPTY-SHELL (docs/TICKETS.md).
   Flags for objects of the installed OCCT: -O3 -DNDEBUG -DNo_Exception -std=c++17 -fPIC and vibe2 g++-15 -march=x86-64, spark g++-13 -ffp-contract=off, Macs clang++ -ffp-contract=off; first compile WITHOUT the patch, it must equal the installed one byte for byte. This machine's archives are vibe2's.
E'. VASE TEST (lead 13:12): 64fec4c141 on bool-loose bounds a_smooth_twisted_vase_shells by steps (SMOOTH_VASE_WORK, a placeholder of 1,000,000: set it about 1.5 times the count) and 600 s of CPU, every check kept. Steps equal on main and E: land that test alone on main first; more on E: fix E. Then ci.yml by hand on parked/bool-loose-land: run 51940451399 was green but for Windows Test 2 (the vase and offset's budget test, fixed on main). E. SHELL-SETBACK-CPU-LIMIT, THE WEDGES, 0050: worktree and branch bool-loose = parked/bool-loose-land 240cf7bee1, rebased on main of 13:00, H's two commits below it (parked/bool-loose = 6ab206757c, the CI run's). THE WINDOWS VASE (shell::a_smooth_twisted_vase_shells, 2 mm outward, "shell took too long" in Test 2 of run 51940451399), so far: NOT PROVEN YET. It is built by OCCT's plain offset (by_offset), before any slab; the sheets take 0 ms there and 0050 counts 2,058 of its 100,000 steps, so E's own code isn't on its way. It takes 3.1 s on spark and 12 s of CPU on one core here (cut 3.1, volume check 7.0; an E build of before H), and the limit is 30 s: probably close to it on Windows before E too; that runner was also slower than main's (its test shard 165 s against 81 to 123). Missing: main against E on one machine (spk8), and what Windows really does (a failed cut there would go on to the slabs, which E does change). Mended meanwhile: the volume check integrates the four faces the cut leaves alone once, not twice (SharedVolumes in common.cpp; not compiled yet). NEXT: read spk8.out; then ci.yml by hand on parked/bool-loose-land (Windows Test 2 must be green). Not on spark: its OCCT has no 0050. AT 15:01: no counts yet: bool-vmain, bool-spk8 and bool-vsteps still wait in spark's build queue (places 2 and 3 of 8). Lead 14:52: equal steps on main and E -> land that test ALONE on main, its limit about 1.5 times the count; more steps on E -> fix E.
   IT LANDS ONLY WHEN (lead): 0050 is green with MSVC; its library is prepared (DONE: /root/keep/bool/occt50/<host> with install.sh, 0048 first; on the hosts occt50-new/<host>; kit c2/o50/kit/mk50.sh); its own gate on vibe2 has run (after H's). CI run 51940451399 (6ab206757c), lead 12:47: the MSVC release build with 0050 is green; Windows Test 2 failed in two tests. (1) offset::a_face_move_past_its_budget...: fixed on main (f756b3232b), rebase only. (2) shell::a_smooth_twisted_vase_shells, shell.rs:1273, "2 mm Outside: shell took too long": MINE, OPEN, E DOESN'T LAND BEFORE IT IS EXPLAINED. FIRST THING TO DO for E: the CPU time of the 2 mm outward vase on E's head and on main, same machine, same minute (is E or a later way of the slabs slower, or was it near the limit before?); if it is slower, fix that, not the test.
   WRONG NEW BODIES, measured 12-26 12:00 (c2/rim/s11: df = points in one body but not the other, wallp = wall points): s11 = n11 (sprocket, 2 mm): the slabs run the walls 0.8 mm past the opened tooth tip; n07 (draft-pool-b184) misses 179 of 365
   wall points; n00 to n03 miss 140-170 of 2,840 (cut off at a smooth opening, before CutOff). So CutOff now holds for every outward Shell with a round opening too (0f4ac118f7): those end in the error of today. The new Oks left: n08 (loftmir 2 mm in,
   as its mirrored neighbours that v0.4.112 builds), n09, n10 (motor-mount-jack; the 5-6 missing points lie past the opening). TO CHECK in spk5.out: only n08, n09, n10 are Ok. The T2 test on draft-pool's wrong body is gone (637eb57f07).
   SPROCKET DRAFT: parked/bool-sprocket (no worktree): exact iso-line cuts (OCCT's fuse threw on a split's lost 2D curve), hollows put back (MakerVolume returns them inside out), the wall made without
   OCCT's cut. Left: the rim runs on straight between two teeth where the opening's edge stays on its circle (0.01 mm slivers): it must follow that circle; then 30 s of cell tests side by side.
   The loose edges, measured:
   a spline face a whole wall away (Extrema_GenExtCS's particle swarm under IntTools_BeanFaceIntersector::ComputeLocalized). Now edges looser than 10 slabs' tolerances AND ten times their real distance get the real one (tighten_loose_edges, beside the vertices' put-back), and a common or cut that fails or comes back broken runs again on the fuse's own.
   SMOOTH WEDGES (new, swept_smooth in shell.cpp; NOSHAPE_SHELL_PIECED_WEDGE=1 = the old way): the wedge along a curved edge was eight STRAIGHT pieces (34 faces), which cut the corner on a bend (a notch in the wall; 25.886 against 26.341 mm3 on draft-pool-hang) and made the fuse slow or fail. One smooth sweep: draft-pool-hang's two outward Shells fuse in one go (12-13 s of CPU, valid, wall check ef/wg: 0 of 2,835 and 0 of 3,024 points missing) where the pieces fail. So saved Oks along such edges can CHANGE: every changed body needs its look (only the draft-pool-hang Oks use them among 31 looked at). The jack's 100 mm saddles stay slow (193 s, invalid).
   DROPPED 13:13 (c2/soon/p48/VERDICT.txt): putting the slabs' tolerances back after each slab (cli-51): of 81 slow picks one Ok lost (linear-rail), one crash, no gain in time. bool-tight-run and bool-try-run stopped; the 1,688 picks cover what was left.
   BENCH TOOLS (c2/soon/ef; build with `bash b<name>.sh <out> <a|b>`, a = stock, b = 0048): tol (largest tolerances), dev (edges' real distance), sb2 (fuse, then common; TIGHT=5e-5), Bcnt.cpp (counts pieces), wall (point count of a Shell), so (simple offset slabs).
F3 STARTED (SHELL-REFUSAL-SOONER, c2/f3): the picks still slow after E: c2/soon/m50/slow.py; their inward cases c2/soon/ic (p<n> = line n of ic/list). linear-rail (p37 = c2/f3/c1, 13 Oks of 28-38 s and 2 errors): 0.6 s in, the slabs' fuse of 89 shapes works 25 s in OUR Boolean (crates/brep), which then declines ("a point near two vertices"), and OCCT's takes 35 s or more after it, past the limit. boolean_with (boolean.rs) starts the whole section stage again, up to 4 rounds, each time vertices to merge are found. MEASURED 12:25 (c2/f3/rec.out, 300 s allowed, busy machine): OCCT's fuse comes out valid (1,351 faces), but the cut with it is invalid after 40 s, then 22 cuts one piece at a time, all invalid: 304 s, "took too long". Our Boolean: 12.6 s in all 31 calls. NEXT: unit bool-fu replays the recorded fuse (public; c2/f3/fu, on ymini2 bool-keep/fu) with a ROUND line per round (time, groups found, why it ended; worktree bool-regroup, prints only, uncommitted; env NOSHAPE_BOOL_ROUNDS): read it, then keep the sections between the rounds of one call (looked up by their inputs), or decline in the first round. 13:14: ours isn't the cost there: 4 rounds, 2.6 s in all, then declined (c2/f3/VERDICT.txt); crates/brep stays as it is, the bound goes on OCCT's cuts (first the pocket's one by one).
   STEPS (branch bool-steps 679ef5f747, only local, not for main; c2/st): every stage's steps and CPU over the 1,688 picks (st/out/{a,b,c}.txt, after ##), to bound each stage by the most a Shell that builds takes. rib-wrap in (p35, 8 refusals of 53 s) spends all of it in the slabs' "pocket one by one": 83 cuts of one slab each, ours declines, then OCCT's at up to 6 s. The sheets' cut draft (parked/bool-rims 4aa1fc1ddc) gains only 302 -> 298 s and loses two Oks (p55, p59): leave it. TORUS CORNER draft: parked/bool-torus 6840dd88c7 on E (cones and tori outward by their own offset; never compiled; worktree bool-regroup is on it). core's parked/core-sections (bb6227d88c) goes into a gate after H, 0048 and E.
F. SHELL-REFUSAL-SOONER (under 5 s for every known refusal; no Shell that builds may be refused; proof: qa's 1,688 picks). 271 of 1,688 refusals take over 5 s, 65 Oks too (loftmir 27 s, sm-tablet-stand 24 s): neither a lower limit nor a size threshold alone will do. Most run into the limit in the slab fuse, so B, C, E come first; then measure the union work
   (cli-50 prints "slabs: union work ...") on Oks and errors. Sprockets: ours works 83 s on 379 slabs before "a non-manifold result". The offset way's "Intersecting edges on faces" (screws, loftmir, valve-config), rib-wrap, spring, linear-rail: not looked at. vibe2's picks with the Linux fix (24 of 81: no Ok lost, britatap 2 mm out Ok; body not checked) are
   stopped: vpicks.sh there needs a memory check before it runs again.
   F1) DONE, in bool-tight: OCCT patch 0050 (patches/occt/0050-edges-side-by-side.patch, Intf_InterferencePolygon2d, TKGeomAlgo) + OFFSET_EDGE_WORK in shell.cpp. "Intersecting edges on faces": two pcurves side by side along a wavy stretch are cut up ten levels deep (Geom2dInt findIntersect), each level comparing all segments and scanning all zones. Each segment's box is now made once, and noshape_curve_work bounds by_offset to 100,000 steps; past it the offset way declines. Bench (c2/soon/ip, of-a stock / of-b patched, inputs c2/soon/of/<n>): loftmir #12 over 90 s -> 3.5 s, #36 (an Ok by slabs) 13.3 -> 4.1 s, screws #11 over 45 -> 9.3 s (the rest is "Intersecting offset faces"). 211 recorded Shells: every VALID offset took under 3 steps, any finished one under 34,000.
      The lead can install 0048 and 0050 at once (TKGeomAlgo, TKHLR; without noshape's code 0050 changes no result): tell the lead when o48 and tg are green. E's land needs 0050 installed.
   F2) DONE 06:51 (c2/soon/m50, 5e4e443742 over all 1,688 picks): NO Ok lost, 14 new Oks, 5 changed bodies; 336 -> 207 picks over 5 s (slow.py lists them), 10,277 -> 4,413 s in all. What is left is the slabs working up to the 30 s limit (rib-wrap, linear-rail, screws, sprockets, jack). POINT COUNT OF THE NEW BODIES (c2/rim/st: cnt.py <points> <numbers of new.l>; bodies by STEP from ymini's CLI cli-50m), 08:44: right: sprockets #11 #13 (0/0; #12, #14, #16, #18 to #20 not counted). OPEN, don't land E before they are explained: sprockets 0 0 1.4 at 1 and 2 mm (#15, #17: 48 points missing, near z 1.62 over tooth faces, 0.22 mm above the removed top: is it H's fault or the count's own rule at the opening?), draft-pool-b184 31.8388 at 1 mm (#7: 8 missing, one on nearly every kept face: a real wrong body or the STEP file misread, #6's file isn't readable). draft-pool #2 to #5: 1 extra point each; #0 to #3 also H's missing rim. loftmir #8: count gave nothing. Don't count from STEP where its volume differs from the CLI's (jack 30,799 against 32,192, sprocket #17 4,229 against 4,217): use kernel breps there.
   F3) OUTWARD SHELLS BY THE OFFSET SHEETS: branch bool-outward c00b7e568c = parked/bool-outward (in bool-soon; bool-tight f473437a3a has the tests' commit too). FAST LOCAL LOOP: c2/soon/sh: `O=-O1 bash b.sh` builds drv from the tree's shell_sheets.cpp (25 s, no cargo), `T=25 [F=folding] bash go.sh ../oc/cases p69 p142` runs cases by the sheets alone (r/<case>.{out,err,brep}); info <brep> lists faces, dst <part> <removed> x y z the nearest faces of a point, stick (sts.sh) the new check. Fixed so far: pieces the splitter turned by a whole period (also inward: linear-rail, draft-segv), sheets sharing one round surface, walls measured through a thin plate, curved and cone openings, sheets run on too short at sharp edges, a filled hollow let through (the thickness check now always runs outward). NOW RIGHT by point count: oc p69, p142 (new Oks; p4 has 9 points by its opened fillet to judge). 
      NEW CHECK sticks_out (shell.cpp, slabs and sheets, outward only): c2's r-au p78 (draft-pool-hang-b184 1 mm, one of m50's new Oks) is a WRONG body, two fins 2.8 mm high; it's refused now, and 18 of 18 outward Shells of today that build locally pass. RUNNING: unit bool-outp2 (c2/out/pr2.out, ymini2, probe2.sh): the tree's build, then ok2 (31 outward Shells that build today: none may be refused; compare s-ok2/out.txt's volumes with c2/soon/okd), all of oc and ic by the sheets, then au the usual way.
      CAUTION: the sheets leave hollows solid that nothing joins to the opening, the slabs take them out (linear-rail in at 2 mm: 4,473.1 by the slabs, 4,840.0 by the sheets): sheets before slabs only where none is sealed off, or where the slabs refuse. draft-pool-hang's outward refusals (dp36, setback-like) are a part of zero thickness along a line: not worth more. LEFT, by cases of oc: 'a removed face left closed' (rib-wrap, jack), a removed torus (jack), 'a closed face folds or ends smoothly' (screws, valve, clamp), 'offset degenerate' (cylinders narrower than the wall: linear-rail, f197), 'a sheet lost where the others cut it'.
   POINT COUNT of outward bodies: c2/soon/ef/wallo <part> <removed face> <result> <t m> <points a face> (SHOW=n prints n points; past the opened face's plane isn't counted). The four new sprockets (r-au p9 p15 p21 p32): 0 missing, 0 extra: RIGHT. They build only WITH the smooth wedges. Never two Shells in one process for times (SHELL_THREADS=1). rib-wrap in (6 of 8 over 5 s, 331 s in all): 37 s in the slabs' pocket one by one, then refused: see what ic says of the sheets there. loftmir-loft's saved input fails in A's code too, only the one straight from the loft builds: an old weakness, no regression.
   F4) surf-workshop-britatap was only slow (0048: right body in the bench). Sprockets #2: ours takes 24 s of CPU (4,349 sections), then "OCCT's section failed". rib-wrap #19 and spring #5: BuilderFailed also without a limit. 300 s fuse of the jack's old slabs: "valid" but 14,666 mm3 where about 24,000 is right.
K. UNIFY-OPPOSITE-CYLINDER-FRAMES (parked/bool-oppose, in worktree bool-regroup): SMALL. merge_cylinder_groups made the boss's top circle again at a slot side line's far end, whose near end then lay on the seam, and gave up; now it takes a vertex with a clear line. Test a_boss_on_a_slots_round_shares_its_wall_either_way_up. Next: uni.out (live: 7 faces, 13 edges, the 3 mm fillet Ok), then its own full gate and feature_times: face counts change wherever two such walls stayed apart. SETTLED WITH CORE (16:30): live's boss plate: one straight edge 55,182.0121 (ours 55,182.0148) and the top face 55,246.8445 (ours 55,246.8472) are right with this merge; the FOOT ARC ALONE is wrong (live 8 faces, 55,708.1944, ours as the top face) and isn't the merge's: the fillet picks the whole chain, core fixes it with its chain fix.
J. OCCT PATCH 0051 (branch bool-beside = parked/bool-beside, no worktree now; one commit: patch and test crash_inputs::an_edge_close_beside_a_spline_face_is_soon_told_from_it, on core's recording 80169a84589ef903 of c2-loft-paths-guides). IntTools_BeanFaceIntersector (TKBO only) cut an edge 8.5 um beside a spline face (5.2 allowed) into 473,764 pairs, a particle swarm each; now a pair is also measured along the patch's normal: 313 -> 5.5 s, same faces, edges and volume; 16,161 skipped pairs checked by dense sampling, none touches; core's 18 other recordings the same. bool-spk51 (c2/o51/spk.out) compiles it, runs the kernel's tests on a private OCCT and the new test without 0051; set WORK in the test by its count (if the count doesn't tell with from without, find another measure). LIBRARIES READY 14:22, not installed: /root/keep/bool/occt51/<host> with install.sh, on the hosts keep/bool/occt51 (Macs bool-keep/occt51), dry run fine on all five, any order with 0048 and 0050. THEN (lead 14:23: for the cut after the 05:00 one): full gate (bool, parity, heavy, knurls, picks), the lead installs, land. Not helped: rec-split, rec-nuts, linear-rail's fuse and cut. Bench: c2/bean (b.sh <name> <cpp>.. compiles on spark, links here; cut-n with, cut-b without). 0052, DRAFT (parked/bool-piece 2bb9177d3f, only the patch; on top of 0048 and 0051; TKBO, TKGeomAlgo, TKHLR): rec-split and rec-nuts a6565a4d spend 15 of 24 and 17 of 29 s in IntCurveSurface_HInter, called once for every piece of an edge but searching the whole edge each time (120,000 start points, 4 of 5 a real crossing: the edge lies on the face). It passes over start points more than two steps outside the piece: 24 -> 18.4 and 29 -> 22 to 24.5 s (x86, one core), core's 18 and the Shells' recorded cuts the same (c2/o52/cmp.out, no DIFF). Tried and dropped: passing over what lies in stretches already found on the face (rec-split's body changes, little gain). Leaving out repeated start points would save half of rec-split's, a tenth of rec-nuts'. Small gain for three libraries: lands only together with another TKGeomAlgo patch. AT 15:01: bool-spk51 (kernel tests with it, c2/o51/spk.out) waits behind those on spark. Its GATE has not started: set the test's WORK by the count, then on vibe2 bool, parity, heavy, knurls, shells, verdict, picks1, picks2 against main, feature_times on ymini, then the lead installs /root/keep/bool/occt51, then the land; for the cut after the 05:00 one, after H.
VIBE2, WHAT OF MINE MUST STAY till H is through: ~/agents/bool-lpar/src (kbin-rim reads crates/kernel/tests/data there; target and src/tests removed 13:47), g1225/{kbin-lp, cli-lp, kbin-rim, cli-rim, run-*, gh3.py, guard60.sh, *-part.sh}; till 0048 has landed: kbin-o48, cli-o48. ~/keep/bool/{occt48,occt50,src48}.
G. Clean up when done: ymini bool-keep/{m50,occt50}, spark ~/agents/{bool-soon,bool-soon-keep}, vibe2 ~/agents/bool-lpar, ~/keep/bool/{soon,occt48,occt50,src48}, c2/soon/{cli-par,ip,of,m50,par30,loc,par,v,d*,sb*,op*,sp,rec,un2,ef}, branches bool-soon-old, bool-try, parked/bool-soon.
0. RULE (DECISIONS f9aa846dca): before a Boolean, fillet or volume land: tools/parity/feature_times.py over every document, v0.4.111's released CLI against the change's release build, on one quiet Mac
   (ymini2 bool-keep/s2t: R111, MAIN = before shell2c, SH2D = shell2c; shp/all = 195 documents, with cli-suppress-stall, cli-suppress-segv, cli-delete-crash and cli-draft-segv
   in it for good: their Shells caught shell2c's slowdown; `tools/turns.py <rounds> <dirs,comma> <doc> <feature>` times one feature in turns); private documents on vibe2 only. ("c2/" = /root/bool-scratch/c2.)
   Every Shell change (lead, qa): on vibe2 `~/bin/slot bash ~/keep/qa/picks/shellpicks.sh <cli>` (MMS=1 or 2 for one size a ticket); a pick near the 30 s of CPU again alone with onepick.py.
1a, 1b, d, e. LANDED and verified (SHELL-PATTERN-SOMETIMES-REFUSED, SHELL-SPRING-REFUSAL-SLOW-0113, patches 0043 to 0045): details in this file at 4f489fc543.
   k) LINKS (P1): FOUND. profile (c2/lkp.py on ymini, ~/noshape-host/bool-keep/lkp): v0.4.111 0.86 s with one op_boolean after the Shell, ours 1.98 s with eight: the check on cuts of 12-21 (008689e484) calls removes_a_cavity's cut wrong, tries three tolerances, then all again in metres, and the answer is the same "yes". 0e3f4350c3 (last on
      parked/bool-endless) takes the first cut as it comes (BooleanOptions::unjudged): a cavity in it is one; else the long way unless k::right_cut. MEASURED 21:12 on ymini (r-after.out, one turn shown): v0.4.111 1.83 s, frozen 4.05 s, with the fix 2.20 s (one op_boolean again). clippy 0. The model Shell tests (r-model) and bool-v2iso (ISO-CHECK's kernel tests, vibe2) are STOPPED: start both again after tonight's parts, behind the suite on ymini.
   n) bool-wall (2b) goes to the next gate: parked/bool-wall 32d9897a8d is up to date, no worktree (local branch bool-wall).
   f) EXPECTED Ok -> error among the 211, kernel only (the part back whole, at most 0.07 mm3 off, but the last): 01431a15 2bc94df4 054060d1 4985fa81 1c3f954f 4f7f7e3c 9aeab740 3a8674c8 a0c44ecb b436eee8 ac11fa04 b79e508b c4686951 f29228b7 6d00aede df69bc43 (-309.8 mm3). ANY OTHER, or a changed body, stops the refusal until explained. ALSO (part whole, same volume to ten digits): 3141abd3 8e657637. df69bc43 is unchanged now. vibe2's run (r211.out): no other body changed; error -> Ok: 0ef7d3ea 988d26a4 e5cb8d2a. The local runs' "took too long" are this machine: v0.4.112's kbin too.
   g) THE LEAD'S CONDITIONS (DECISIONS 21867a91ae): the list by name (211, public, private) with the volume each took away before; one that really hollowed something stays Ok; the features after such a Shell come out as before.
   h) SLOW SHELLS, v0.4.111 / final (fin.out, 7 turns, busy ymini2), ms: stall 3 135/136, stall 7 212/281, delete-crash 1 (error) 682/805, 2 366/442, segv 2 1021/707, segv 6 (error) 204/454, draft-segv 7 1690/1840, loftmir in 1.58/1.56 s, out (error) 0.88/0.88 s, links 1 mm 0.9/1.7 s (k). BAR: not both 20 % and 0.1 s slower;
      an error in both versions may be 0.1 s slower. OVER IT: segv 6: 12 -> about 150-380 ms in the first sheets way: mark_dead looks at 766,544 points (18 faces, thin wall), 14 dead, then no cavity (v0.4.112 the same); v0.4.111 stopped at "a sheet's own piece not found". Not solved.
   i) OPEN of the old list: both hose cups and the slow Shells on the frozen code once more (the last turns, busy ymini2, v0.4.111 / new ms: stall 3 228/232, stall 7 370/484, delete-crash 1 (error) 528/605, 2 272/327, segv 2 675/718, segv 6 (error) 168/425, draft-segv 7 1528/1668). No body changed, so no overlap check.
2b. bool-wall 32d9897a8d (parked/bool-wall, no worktree): the wider outward wall rule on tonight's code. FIXED: a kept face still facing out has no wall (the part itself passed). Shell tests on ymini 94 passed, 0 failed. RUNNING: bool-wallp wallpicks.out (ends "WALL-DONE"): qa's 375 outward picks that build in v0.4.112
   (39 public documents, britatap's among them) on ymini against qa's record. Into the stack only if all of them are green by 21:30 (a check that refuses a right body is worse than none), else the next gate.
4. SHELL-HEM-HANG: LANDED (OCCT patch 0042, 1de2bc2a2e).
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
- CLEANUP as things land: worktrees bool-sleeve, bool-ball, bool-declines, their host copies; ymini bool-keep/{syn,jack,ball}, ymini2 bool-keep/{sc,jack}, vibe2 ~/tmp/bool/jack (the three gate copies are gone, 12-24); ymini bool-keep/{hem,slow,s2o,loft,p1}; ymini2 bool-keep/rec1224,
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
