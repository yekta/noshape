# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, rust_boolean.cpp, boolean.cpp's unify), the Shell builder (shell.cpp,
shell_sheets.cpp, shell_smooth.cpp), Thicken, the speed of Booleans, Shell and Split. Rulings: docs/DECISIONS.md.
History, and the long state up to 12-27 18:18: docs/handoff/archive/bool.md (grep it by ticket name). Updated 12-31 02:23 UTC.
Paths c2/… are in /root/bool-scratch; bool-keep on the Macs is ~/noshape-host/bool-keep; g1225 is vibe2 ~/tmp/bool/g1225.

## RESUME HERE (12-31 02:23 UTC)
NEWEST FIRST; WHERE AN OLDER LINE BELOW SAYS OTHERWISE, THIS BLOCK HOLDS.
NOW. LEAD'S ORDER 12-30 23:25: the Shell stack before everything else, every sweep compared by volume, area and faces with main and hand; for 0.4.126. TWO COMMITS, ONE GATE, on main d3d5616195:
   bool-stackone ee58c6fca2 (the stack with the outward cures) and on top bool-stacktwo 2f5382696d (the inward mend at a corner that turns in; droppable). parked/ has both. C++ = c2/ss7/cpp104, driver vb/ws.s157.
   RENEW: `bash /tmp/bool-rn.sh <cppN> [expected.tsv]` (copy in c2/cl/kit/). Gate running from 12-31 02:20 (units bool-bkprog -> bool-bkafter -> bk/run.log; bool-bkgate -> bk/gate.log), release program from b409e521fe, the same C++.
   RELEASED WRONG BODY ON ORDINARY PARTS (v0.4.123, 0.4.124, main): a block or an L with rounded or chamfered top edges, Shell outward by a side (SHELL-OUTWARD-CORNER-NOTCH), and inward at a corner that turns in.
   LIVE (behaviours.md, end): our hand volumes are right for the block, the L with 3 mm chamfers and the L with a slanted leg; a wall ends FLAT on an opened round's own surface, outward.
   THREE MORE FAULTS found by the volume check and cured, all wrong in main too: a filler's box corner 0.087 t from the part's own corner (`mixed_corner`: always at least `clear` away now, whatever size or angle); a chamfer
   opened beside a corner that turns in (`clip_past_openings`); a slanted corner that turns in (fillers_within_walls, walls_to_openings, join_to_slab, wall_ends).
   THE CLOSED WALL WAY (`by_closed_wall`, W_METHOD=6): the part's whole outer wall by the direct builder, then one exact tool per opened face. Tried before the sheets where a wall runs past the opening, else before the slabs.
   Independent of the others, so its volume is the second proof where there is no hand volume. Leaves out: openings neither flat nor a cylinder, with a seam or pole, that touch each other, more than eight.
   THE SWEEP, by the real kernel (vibe2 ~/tmp/bool/rd: rk/ cases, all-mainT, all-new, gos.sh; judged here by skin/rd/rkj.py, hv.py = hand volumes; scripts in c2/cl/kit/): outward 2,122 openings (1 mm 1,474; 0.3, 2 and 3 mm 216 each): 0 wrong; refused only seven that main refuses too (a24.5 at 1, 2, 3 mm, a19.5 and a24.10 at 2, 3 mm, `top-r_12`); main has 1,034 off the hand volume and refuses 122 we build.
   Inward 1 mm 1,258: 160 off in main are right now, 121 others differ by the cured notch (points all 1.000), 0 newly refused; still wrong as in main: boss-one-c 2. Areas (ovl/area) agree but for main's slivers.
   SLOWER with the same body, processor time (three turns): outward step-most-r 5 2.22 -> 4.69 s and 6 2.30 -> 4.55, step-one-r 4 0.23 -> 0.51 (sheets tried first now), boss-most-r 19 and disc-top-r 0 (two solids, the feature refuses them); inward eight openings of the L with 1 mm rounds, 0.1 to 0.3 s.
   A driver (OCCT's Booleans only) isn't the app: judge by the kernel's own program. A result of two solids (a boss's side opened) is refused by the feature, the probe says ok with 80 to 160 faces.
   TESTS: the whole of shell:: on x86 found four old expectations: the `lip` plate's number (the wall runs over the rounding's whole quarter, live's rule, by hand 1,536.733), one path name, the wall check at an opened cylinder's surface, a face count. Run all of shell:: after every C++ change, not the new tests alone.
   KNOWN, the same in main: inward, a chamfered L opened at a side by its inner corner is 0.324 mm³ too small (live 3492.7701, 3643.6280; ticket to write); inward ends at an opened round, square to the kept rounds, and a
   slanted corner beside an opened side: asked live2 12-31 02:00 (REQUESTS.md). The 5 mm L inward by y 0 has one hollow round in two faces. SHELL-BOSS-STAYS-SOLID-BY-A-CHAMFER (P1): one line, `if (sloped && grown != nullptr) return no(...)` in by_regions.
   CORE'S GATE straight after mine on vibe2 (lead): core-second 8a02e8f66e on main 2e61f20312, plus the c2-rib-wrap pick (16.1357, 4.2096, 30.4602, 3 mm) under 4 GB; relay core-to-bool-1228.md, end; then fillet_reach.py.
   CHANGES ON TOP still stand on the old 67bb25d365: bool-early-back (cpp79), bool-early-hole (cpp83), bool-nutsback. cpp87 / ws.s141 = cpp83 + closed voids (in no branch).
THE SHELL STACK IS OUT (DECISIONS SHELL-STACK-OUT-OF-0.4.124; the revert a2efa1b6dd, on main since 12-30 12:4x; 9505bc590d and core's fillets stay). Why: outward Shells with notches
   down to the hollow at outer corners (20 picks). My mistake: "right by points" of the 89 bodies left corners and edges out.
   GATE OF THE REVERT (scripts, logs c2/ss6/g4/so/; vibe2 g1225/trim): DONE 12-30. Document walk PASS (0 lost, 23 features differ, all core's intended), 1,584 Shell picks without an unexplained difference (compared with saved records of 0a227ce99c; between it and 411669647e only skasm's 44d8f1f572 and 6db9def921 touch the kernel), all fillet picks judged. Ok -> Error: five faces/edges, each with a WRONG old body (core's numbers, relay core-to-bool-1228.md 13:52). Wrong and new was cf-transform-pattern face (5.548, -37.5958, 27.5) 3 mm, two fins: mended in the release commit 5b319c775d (refused again, as v0.4.123). NOTE trim/cli-so is NOT a release build: good for bodies, never for times; times by so/repg.sh and rep.sh with qa's release builds (rel123, 9b986492, a2efa1b6). Fillet times against v0.4.123: 42 of 49 judged slower, 12 of them the same body, and sprockets' refusal: allowed for 0.4.124 only (DECISIONS db57ee46b5, core's P1 ticket for 0.4.125). Shell times equal. THE RELEASE COMMIT 5b319c775d, all 3,356 fillet picks: The candidate 5b319c775d: all 3,356 fillet picks closed, accepted by the lead (3,325 as before, 4 known differences, 26 f197 and one c2-rib-wrap not measured, now core's FILLET-BALL-ON-THE-AXIS-MINUTES).
   THE WAY BACK (0.4.126) = branch bool-stackback 107dc23c91 (parked/bool-stackback, worktree bool-soon): f506f5e29f + the revert taken back + cures + ring wall + the notch's mend, tickets
   included. Next: rebase onto main, one commit, whole gate WITH the wall check, land. State: at the top (bool-stackone, bool-stacktwo).
   THE MEND: all 20 picks build right (skin4 over faces, edges, corners: nowhere thinner than the wall; skin/m43/go6.out, driver vb/ws.s116, code c2/ss7/cpp69). Eight pieces in shell.cpp: the wedge at a corner
   whose sweep has an empty section, mixed_corner, fillers cut off at the opening's plane, walls_past's corners, bent_rod's lip corner (a torus rounding), tool pieces over 3 t from the opening stay whole,
   `leaves_a_notch` (refuses by name what still has one; measures again a hair beside the point, as OCCT misreads the distance to a face from a point in line with its edge). draft-pool 168/169: what is still
   flagged thick is the true mitre of a 12 degree tip of the part. Test an_outward_shells_walls_meet_at_every_corner.
   THE LUGS (SHELL-DRAFTED-LUG-WALL-THICK, housing opened at a lug's side): the slits over the lugs stayed solid, as a smooth edge's cut ran straight on THROUGH its own face; `run_beside` (shell_sheets.cpp) turns it
   aside. Slivers of hollow left solid as "crumbs" are hollow now when they hang together with it over two sides or more, also through each other, and pinch no edge (one side: the folded hose, live leaves it solid). Right volumes 1,138.0002 and 1,139.9073 mm³ (62 faces each).
   THE WALL CHECK is in the repo (tests/shell.rs wrong_walls, tools/bool/gate-host.py walls()): corners, edges, points on faces, in and out, at the app's scale (SHELL_SCALE=1000: without it the probe isn't the app).
   Its proof runs in every gate: vibe2 ~/keep/bool/corpora/shell-notched (KEEP; the 20 bodies with notches, two too thick): one not found fails the gate. Flagged but right: WALLS_KNOWN, a reason each.
   Refused, as in v0.4.123: 44, 50 (duct: SHELL-OUTWARD-NOTCH-AT-OPENING), 100, 103 (draft-pool: the part crosses itself). The housing opened at its BOTTOM still errs with the lugs' mend.
   SPEED (12-30 19:00): two causes found and cured: the exact "do the walls fill the part" test was asked twice, and a volume was measured before every unify (copied now, measured only where needed). Over ten picks in turns the bodies are the same and the times level. Against main with release programs (pre/rep2.*, 8 picks, 3 turns): level, but hem-plus outward 3.6 -> 4.2 s, and cli-72L-died 9.9 -> 13.9 s with the right body for the first time.
   britatap (133.7689, 0, 318.6671) 1 mm inward "Error in both" on this machine was only the 30 s limit on ONE core; with cores both build 30 faces, 56,290.69 mm³ (main 32.5, stack 45.2 s). Cause: a ring cut that goes once round got two hair-long run-on ends, crossed itself, and the splitter dropped it, so the sheets way failed and the slow slabs way built it. Ring closed now, and a hollow corner a hair off the opening's rim isn't called too thin: by sheets in 9.9 s on vibe2, the same body (its volume reads 2.46 mm³ off: integration error only, seen with a tight tolerance). It is pick 220 of the gate's shell-picks.
   cli-72L-died (20, 20, 9.95) 2 mm outward: v0.4.123, 0.4.124 and main say Ok WITH a notch (59,701.992 mm³); the mend builds it right (59,739.333). It is pick 219 and case 72hole of shell-notched (the check has to find 23 now).
   NEXT: whole gate, kit c2/ss6/g4/bk/ (stbk.sh, run.sh <walk pin pout times f1..f4>) + tools/bool/gate.sh, after look's verdict (gate-5ce0cfe8a.log). Then f1..f4; changed fillet
   picks through tools/parity/fillet_reach.py (core, relay core-to-bool-1228.md 15:16). Commit renewed on main by cl/renew.sh; a build for the kit: `bash g4/sync6.sh bk <sha>`.
   Known false flags of skin4: corners beside free-form or turned faces, sharp mitred spikes, an opening beside a tiny rounding, parts that cross themselves, long spline faces.
   Volumes the returning stack has to give: c2/ss7/refvol.txt. Allowed slower cases c2/ss7/a/soonadd.txt. The drafted housing stays refused (SHELL-DRAFTED-HOUSING-LUGS; live's answer
   relay/live2-c153-0750.md 09:45: a made-up housing to use as the test).
   ON TOP OF IT: change B, the early sheets = parked/bool-early-back 1df2678c42 (own gate after the stack; code c2/ss7/cpp79, driver vb/ws.s127). All 56 inward picks compared (skin/hl/s127f.res): the same bodies (502 gets
   a round as one face, not two halves); seconds 157 -> 3, 117 -> 3, 68 -> 4, 61 -> 3, 55 -> 3, 36 -> 3, 17 -> 12; the worst the other way 3.7 -> 4.1. SHELL-NUTS-MEMORY = parked/bool-nutsback 247b3b8344.
   OUTWARD SHELLS EVERY RELEASE REFUSES (~190 of the 790 picks, half their time): built now by the sheets as the last way (linear-rail 5 picks, sprockets, jack, a tube's round side) or at once by the
   direct builder (a block with a drilled blind hole: 0.03 s, before an error): parked/bool-early-hole ffe6cc18f5 on top
   of change B, code c2/ss7/cpp83, driver ws.s132; also 1b21da33 at 0.5 mm 34.6 -> 3.4 s. Every body measured right by
   points. Running on core 15: all picks and corpus s127 against s132 (skin/hl/s132f.res, so/cmp132.py), refused picks
   the usual way (skin/or/res11), slow slab Shells by the sheets (skin/hl/osheets.res: would the sheets earlier outward
   pay? sprockets 200 s refusal, 34 s by the sheets).
   WITHOUT IT, can land before: parked/bool-lostwalls 149b989180 (the revert + BOOL-FOIL-LOSES-WALLS, inside-out splits, a hole's rim, Interference's lost overlaps). Without the stack it fails 3 kernel tests (rims of a lofted face; a slab fuse's step round trip; a chamfered tube's Shell), all green with it: it leans on the stack, so it comes back inside it (bool-stackone holds it). bool-lostland d51f9b5697 (parked) isn't needed any more. bool-keepvert 5305198c6c: own brep gate.
   v0.4.123 ITSELF: refuses all 20 notch picks. Of the 27 picks left it refuses 5 and builds 17 unique bodies, the same as main's; skin4 over them: 15 right, two too thick (c2-housing-draft 1 mm in, ticket SHELL-DRAFTED-LUG-WALL-THICK; mended with the returning stack). Also wrong there: the lip corner (SHELL-OUTWARD-LIP-CORNER-STRAY) and the hollow outward Shell (SHELL-HOLLOW-OUTWARD-NOTCH 4f43ebcf2a).
   cf-parameter-pattern settled: skasm's 396ca767be puts Part 4 back at (92.5, -2.5); its fillet and four Shell picks measured there = the bodies on record.
   LIVE'S ANSWERS ALL READ (12-30, relay live2-c153-0750.md from line 11732 on; in the tickets). The made-up housing opened at one lug's side (1, 1.2, 1.45, 1.6 mm) builds like live's now, to 0.1 mm³ and with live's faces. A cusp groove (SHELL-CUSP-GROOVE): live refuses it; ours leaves no wall behind the cusp, as main does.
   Live refuses a Shell whose walls would be more than one piece, and one whose thick walls leave the opened face shut. Outward corners at a spline: live (-1, -1.5466) at 1 mm, straight on along the tangent.
   rust-zero-solid-f197 is our own (DECISIONS F197-IS-OUR-OWN): any machine.
   0057, THE WAY BACK. Originals: /root/keep/bool/occt57/ (patch, LAND.md, go.sh, install.sh, back.sh, and a folder per host with the new libTKBO.a and both sha256 lists). The old
   library lies beside the new one in each host's OCCT lib folder as libTKBO.a.pre0057. Steps: (1) tell the lead; (2) revert 9f154c8f47 through land.sh and wait until it is
   on main; (3) vibe2's kit was pruned: copy install.sh and back.sh to vibe2 ~/tmp/bool/p57/kit/ and the folder vibe2/ to ~/tmp/bool/p57/kit/inst/ (other hosts have theirs until I
   delete them: Macs ~/noshape-host/bool-keep/kit57, spark ~/agents/bool-kit57, same layout); (4) `bash /root/keep/bool/occt57/go.sh back` ("GO BACK on all five"). back.sh
   replaces only a library whose sha256 it knows and keeps the new one as libTKBO.a.with0057.
   VIBE2 RULES (lead 07:10): a build runs beside landing checks at nice 19, starts at 8 GB free, held below 6 GB (g4/turn.sh); times alone in the slot; all give way to qa.
A0. THE SHELL STACK. FROZEN: ffd19f4525 = parked/bool-stackmend7; only a fix for something the checks find goes in, and then everything runs again. Main's driver is ws.gg,
   the stack's ws.s38. bool-long13, bool-p308 stay FROZEN while this machine is overloaded: heavy runs only on vibe2 (lead). Named slower ones: DECISIONS 77faf6932f, fea12f8513,
   353872dbe7, c5c45aa406 and ticket SHELL-REFUSAL-SOONER. cone-side-m/p-7-0-2: "no answer after 120 s, before and after". cli-delete-crash Shell 2 Ok -> Error allowed.
   EVERY PICK THAT GOES FROM ERROR TO BUILT (lead): own volume against its mesh's, mesh closed, right by points, named in the ticket (c2/ovl/mvol <deflection mm> <brep>;
   five/judge4.sh <n> with j<n>.list). JUDGED, all closed, mesh within 0.03 %: linear-rail 2 mm in at (-50, 3.6302, 4.0805) 4,489.767, RIGHT (main Error even with
   189 s; ours 9 s); motor-mount-jack 2 mm in at (0, 0, -3) 12,299.526, RIGHT by live 1752's flat rim (part less the opened ring 1 mm deep; main refuses in 0.3 s "the
   walls fill the part", ours 12 s; live wasn't asked about just this). linear-rail (-100, 0.0036, 3.1922) 4,473.106 is NOT new: main builds the same with 184 s,
   ours 6.5 s. AN ERROR UNDER LOAD COUNTS ONLY AFTER A REPEAT ALONE: while a Shell waits for the pool its 30 s run by the clock (boolean.cpp:615).
   exercise-jan 1 mm is UNCHANGED: main builds the same 31,496.704 (mesh closed, 31,499.90) when the core is free. Its thin webs between the lobes are in both: ticket
   SHELL-WEB-BETWEEN-LOBES, asked of live.
   JUDGED: j9 cli-draft-segv 49,766.6380 (main 95,467.5712 is wrong), j10 14,796.8374 right, j11 24,355.5740 right (the wall ends in a flat rim beside an opened
   rounded edge, as live 1752), j12 24,632.3454 the same kind. First short check: 9 of 34 as main but exercise-jan.
   FIVE LOST PICKS all Ok again with main's body, sprockets 2,492.9032 without a crash (157 s, main 152); links 2.0 / 1.9 s, screws 4.2 / 3.5, valve 16.0 / 10.0.
   Outward, main's Ok wrong: neg972 1 mm 4,956 -> 37,225.7 right; suppress-stall (0.5, ...) 2 mm 4,082 -> 60,512.6 (Error in the app in both); crash979 1 mm
   Ok 20,813 -> Error. SLOWER REFUSALS TO NAME TO THE LEAD: britatap (133.77, 0, 318.67) 1 mm 26 -> 59 s and screws (0, 0, 0) 1 mm 30 -> 40 s (measured under load with d5b27e08de, repeat), suppress-stall (7.45, ...) 1 mm 17-21 -> 38 s, f197 (20, 20, -19.6) 1 mm 23.9 -> 63 s.
   MORE JUDGED (12-28 21:36, by points): c2-housing-draft 1 mm in at (-11, 14.1547, 0.7094) 1,224.246 -> 1,151.046 and at (-12, 17.49, 0) 1,224.405 ->
   1,151.223: OURS NEARER RIGHT (nothing missing in either; points with too much wall 463 -> 93 and 483 -> 97 of about 3,500; 58 -> 25 s, 1.2 -> 0.3 GB).
   neg972 1 mm out stays the same Error in the program (15.8 -> 24.5 s), though the driver builds the last dumped part right. SLOWER REFUSALS, main -> ours,
   measured under load: suppress-stall (7.4512, -34.0748, 19.9) 1 mm out 20 -> 45 s, screws (0, 0, 0) 1 mm in 30 -> 42..50, britatap (133.7689, 0, 318.6671)
   1 mm in 49..54 -> 66..77, crash979 (43.0623, 12, -8.2487) 2 mm out 16 -> 23. The gate's times part on vibe2 has the last word. Named to the lead tonight.
   Core's gate, if its sha comes, goes before the parts not started. The stack lands with parked/bool-judged and the ticket text c2/ss6/landtk.txt (fill @GATE@, @MORE@).
   NEXT STACK = THE CURES (above). It also holds sheetsfirst3, bool-windows, bool-corner, bool-aslant, bool-gog4's split sweeps and fix16-18. Lands before BOOL-FOIL.
   A SHELL COULD CRASH (SHELL-THREADS-SHARE-FACE-TEST): one BRepTopAdaptor_FClass2d shared between threads. bool-ownface 63de3054fc = main + fix18 alone, kernel suite
   green; proof ovl/race (signal 11 after 1.5 M questions). Lands by itself after the stack.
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
A3. SLOW MADE-UP SHELLS (GO4 END: 1,232 rows, c2/ss2/slowrow.py): covered by the ruling (DECISIONS 178a790388, 83d44a4a7e): the nine, neck_03_i1, neck_09_i2,
   neck_11_i1/_i2, three-blocks_09/16/21_i2 (inward; their walls really are too thin). Name them in SHELL-GIVE-UP-SOONER when landing. The outward four: mended (A2).
   bool-sooner (a716ff33a9, c2/ss2/soon) helps little: not in the stack.
   parked/bool-housing2's last commit takes about a third to a half of the extra time off them (one round each, c2/ss2/h2t.out), none of it all.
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
- bool-soon = branch bool-stackback: the stack, its cures and the mend as they come back. Its other branches: bool-ours3 d02e2dc2a1 (own Boolean; needs the brep gate), bool-early-back.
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
SHELL-LOFTMIR-1MM-RIM-TWICE, the neck rule; 12-28 05:11: SHELL-TUBE-OVAL-HOLES; 12-30 09:3x: SHELL-DRAFTED-HOUSING-LUGS (the housing from numbers, opened at its bottom), and the others by name in NOW.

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
