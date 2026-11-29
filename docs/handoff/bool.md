# bool: current state

Owner: bool (bool2 merged in 11-19). noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's
unify), the Shell builder (by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md (the 11-19 16:45 handoff is at its end) and archive/bool2.md. Rulings: docs/DECISIONS.md.

NOW (11-29 22:0x UTC, before a compaction):
- SHELL 5 LAND: gate 9e0a91abe5 CHECK = clean (replay +0 -0, suite 139 = 139 (impeller's accepted f43-47 flip only),
  shells 5 vs main 6 (b79e508bd50f0791 off SHELLS_KNOWN: b49fbfbf74), crates pass). Knurls running (background
  kn8-rest.sh 9e0a91abe5 k10-25 k10-25-12 k25-15 k25-25 k25-71-12; outputs vibex8 ~/tmp/bool/kn8-9e0a91abe5/out-*;
  "diff-lines 0" each = clean). If clean: land bool-catch from bool-spd3 (diff --stat, touch -c, land.sh), report lead.
- BOOL-TOL4-DRAFT-VOLUME: parked P3 by the lead (TICKETS row has cause + fix (a)).
- BOOL-DECLINE rows (TICKETS, uncommitted in bool-spd3: 15 GONE -> [x] verified 0.4.73, 4 STILL -> [x] fixed/OCCT's,
  21 OTHER-OP -> P3 not reached). Commit them with the land. Last open P2: "a hyperbola unlike OCCT's sections" (seed
  1860 step 7 mirror, still on green 159e1209). FIX IN PROGRESS, worktree bool-offx branch bool-tol4 (uncommitted;
  brep_replay.rs probe hunks = PROBE, never commit; revert them with the probe-topo-args.diff hunks): ellipse_edge's
  hyperbola branch takes OCCT's B-spline piece through both ends (GeomAPI_ProjectPointOnCurve) + the edge build and the
  cylinder/cone pcurve branches accept it (cv kind 4 && B-spline). Case a9428017cd85aac6 (Mac
  ~/noshape-host/bool-keep/rec1860, local /root/bool-scratch/rec1860): ours rust 91529.943684 vs OCCT 91529.943677 mm3,
  valid, counts equal; history differs only by a 50 mm line edge on y = +-40: ours 50.000000, OCCT 50.000600 mm (and its
  face 5.6e-6 mm2). NEXT: which is right (probe mac-hyp4.sh lists y=40 edges/vertices), then T1 + gate.

Updated 11-29 16:15 UTC. Hosts by load (DECISIONS 11-19): read
`ssh <h> cut -d" " -f1 /proc/loadavg` on vibex7 / vibex8 / vibe2 / vibex6 (crate tests only there); the Mac is back
(lead 21:36: headless, ~/noshape-host only, 2 slots): builds + probes there (NOSHAPE_RB_HOST=mac from worktree
bool-hat, inside an rb.sh slot, Mac paths ~/noshape-host/bool-keep); gates through ~/bin/slot, one per host, as systemd-run units
(a background task dies at 2 h); land queue vibe2 (`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`); private docs
only vibex7 ~/lead-private. Never kill a process tree from a computed pid: `systemctl stop <unit>`. Agent ids: only
/root/lead-scratch/roster.md (read before messaging).

## SHELL-HANG (lead 11-29 08:5x decision (a): general trimming in by_quadrics, BEFORE the impeller section; land in
## stages, each through the full gate (corpus + parity56 at 0 OCCT differences, knurls, Mac kernel tests):
## 1 the two OCCT-throw catches alone, 2 crossing inner walls (Shell 3), 3 thin walls as live's pocket (Shell 5)).
- STAGE 1 on main (f9ce46d105). STAGE 2 + 2b + fix fca6075dc4 + T1 QUEUED 16:14 as 58922036 (bool-catch, worktree
  bool-spd3). Gate fca6075dc4 clean (replay +0 -0, models 138 = 138, shells 6 = 6, crates pass; CHECK only the accepted
  impeller f43 flip, TICKETS 7853f12ffb); knurls all 6 at 0. Reported to the lead.
- STAGE 3 (Shell 5, case 4) = (a) COMMITTED b769c64f1b on bool-catch (worktree bool-spd3, on the queued stack):
  production code of the bool-rib probes (no env): along-a-removed-face filler also for concave edges (wide quad,
  within_offsets when it works, then in_front_of the removed plane); run_on_past_openings (filler edges ending on an
  opening they lie in front of: swept 2|d| past, trimmed by its plane); inward fillers clip_behind_openings(.., &mid);
  past 112 slabs the cavity = solid less each slab in turn, biggest first, keeping pieces that reach an opening
  (reaches_opening), histories merged into hu; the grown cavity stays as fallback. SEQ_DROPIN was not needed.
  RESULT: Shell 5 172908.3258 mm3 / 59 faces = live, diff 0 both ways; RELEASE 12.7 s on vibex8 (tools 5.9 s, pocket
  ~7-17 s), live 20 ms. Tests: T1 a_boss_on_a_sloped_opening_keeps_its_walls_to_the_openings_plane (slabs vs OCCT
  offset 8286.358778 / 22 faces; pre-fix 8283.29 / 23 FAILS, checked in bool-rib flags off); T2
  shellhang_shell5_is_lives_part (data shellhang-shell5-part2-input.brep + -live.step; 12.8 s).
  GCC 13 vibex9 OK; kernel vibex8 645/0, Mac 639/0. GATE b769c64f1b DONE 17:30: replay +0 -0, models 138 = 138,
  shells 6 = 6, crates pass; CHECK only the impeller (the accepted f43 flip: stage 2 not on main yet). KNURLS 17:53:
  k10-25, k10-25-12, k25-15, k25-25, k25-71-12 at 0; kall OOM-killed on both sides (earlyoom at 26 GB, vibex8 29 GB),
  as in the stage 2 gate (fca6075dc4: "all 6 at 0" was 5 + kall not run). Shell code is not in the Boolean replays.
  QUEUED 6d3fb9c2 17:55 (stack stage 2 + 3). KALL (lead 18:0x): no bigger host; each side alone (kn8-rest.sh runs
  them in turn under the slot) already hits earlyoom, so kall is OUT of per-land gates; nightly on vibex8 after T2,
  result noted here. The budget IS honoured, but per operation from where it starts: kall's base grows across its
  cases, so 16000 MB of growth met earlyoom at 26 GB. NIGHTLY (unit bool-kall-nightly, /root/bool-scratch/
  kall-nightly.sh, from 11-30): 02:45 UTC via vibex8's slot (waits for T2), main's gate binary alone, budget 8000;
  one line a night in /root/bool-scratch/kall-nightly.log. Copy each result here.
- QUEUED 4038c02f 19:3x (stage 2 + (a) + slabs speed-up d19be455b6/33cebb07e5, gate 33cebb07e5 clean, knurls 5/5 0).
- SHELL 5 AFTER OUR SHELL 3 (P2 SHELL5-AFTER-SHELL3): 0ce6f4b9cf + 9e0a91abe5 on bool-catch (worktree bool-spd3).
  0ce6: by_offset needs a cavity >= 1e-2 t^3 (OCCT's offset collapsed to 3.5e-16 mm3 and was taken); the pocket cuts each
  cavity piece alone, a cut ours declines as "a non-manifold result" waits for a later round (quick_boolean ours_only).
  9e0a: by_slabs' unify merges planes 1e-10 rad apart (two walls' pieces our Boolean left 4.5e-12 apart: 61 -> live's 59
  faces; T2 shellhang_shell5_after_our_shell3_is_lives_part asserts volume both ways + 59 faces). Mac: kernel 625/0 (0ce6),
  shell T1s 37/0 + 8 shellhang_shell5 T2s (9e0a); GCC 13 ok (0ce6). Ticket doc (Mac release CLI): Shell 3 98 ms (live 40,
  at the bar), Shell 5 Error -> Ok 2.6 s (live 20 ms; by_quadrics thin walls would close it), = live's part.
  GATING 9e0a91abe5 since 21:08 (unit bool-gate-9e0a91abe5-x8, /root/bool-hat-scratch/chain-9e0a91abe5.out; the 0ce6
  gate was stopped). Clean -> knurls without kall (kn8-rest.sh), land from bool-spd3, report. TICKETS edit for 9e0a
  uncommitted in bool-spd3 (commit with the land).
- SHELL 2 (lead 11-29 21:0x: correctness first): ours "Could not shell part with selections." (model-core: kernel result
  unchanged). Shell 2 = the x = 60 end face of a 120 x 80 x 20 half part, 19.9 mm inward: walls overlap (19.9 + 19.9 > 20),
  expected to fail in live too. REQUESTS "bool 11-29 21:0x" (input live-scratch/shellq/pre-shell2.x_t; made from a 700 copy
  in /root/bool-scratch/shh2). If live builds it: next item, ahead of the impeller.
- (b) SPEED COMMITS on bool-catch (worktree bool-spd3, on the queued 6d3fb9c2): d19be455b6 edge fillers in parallel
  (1.5 s -> 0.3 s), pocket openings via the removed faces' images through each cut's history (no BRepExtrema per face),
  slab boxes once, tool volumes in parallel, a piece's volume integrated only when the bound (cavity - slab) may be a
  sliver; 33cebb07e5 free-form slabs cut last (our Boolean declined 11 cuts -> 2; OCCT's fallbacks were 0.9 s).
  Shell 5 Mac release 5.0 -> 1.4 s (tools 0.4, pocket 1.2), 172908.3258 / 59 faces, T1 + T2 pass. d19: Mac kernel
  640/0, GCC 13 ok; 33c: Mac kernel 625/0. GATE 33cebb07e5 DONE 19:01: replay +0 -0, models 139 = 139, shells 6 = 6,
  crates pass, speeds 1.00x; CHECK only the impeller f43-47 (the accepted stage 2 flip: invalid on main, valid here).
  KNURLS (5, no kall) running 19:02 (unit bool-kn8-33cebb07e5, kn8-33cebb07e5.out); clean -> land.sh, report.
  Tried and dropped: several slabs per cut (batch 4: 1.8 s but volumes move in the last digits; 16: 7 s); keeping the
  cavity in our Boolean's form across cuts: PROFILE (Mac, NOSHAPE_KERNEL_PROFILE, mac-s5k.sh) of 1387 ms: 118 Rust
  cuts 689 ms (brep 470, build to OCCT 170, check 149, convert only 43), the rest tools + OCCT. No cheap win left in
  the pocket: live's 20 ms needs by_quadrics (below).
- (b) NEXT, ahead of everything (lead 16:1x: release > ~5 s): by_quadrics thin walls. It stops at the corner (29.83,
  15.57, -20): quadrics faces 12 (plane z=-20, the floor, kept), 37 (cylinder centre x 20 y ~21, area 2316) and 38
  (plane, slanted, 753 mm2): "a corner's offsets don't meet" (shell.cpp ~5992; quadrics index = Rust faces() index + 1).
  Live's cavity is only ~2890 mm3 behind the openings: the rest is thinner than 2t and stays solid, so by_quadrics needs
  offsets trimmed by non-neighbour faces' offsets (general trimming). Fallback idea if that is too big: build only the
  slabs that can reach the cavity (lazy tools) to cut the 12.7 s.
- IMPELLER Boolean Flansch+Gehaeuse (Mac release 206-244 ms, live 96): recorded (Mac ~/noshape-host/bool-keep/imprec,
  case 0c55d3c437a35827). 4 free pairs, extrusion x the offset face (offset -3 mm of a B-spline; our Body has the 1e-7 fit,
  family "extrusion x nurbs", already in FAMILIES). OCCT: pair 0.3 x 1.2 133 ms (4 edges), 0.2 x 1.2 31 ms, others < 6 ms.
  Ours on 0.3 x 1.2: Lost in the fit's midpoint step at (30.099, -27.000, 0.015) mm: the normals' sine falls to ~7e-5 at
  z ~ 0 and the section turns back: the extrusion TOUCHES the offset there (OCCT's 4 edges: two curves through the point).
  Tangent pairs are OCCT's by design (Fail::Tangent, lead 11-15). NOSHAPE_BOOL_MARCH=1 takes 2 pairs only: 227 ms. An
  exact Offset FreeSurface would not help (fit within 1e-7). PARKED by the lead 11-29 21:3x as P2 TANGENT-SECTION-MARCH
  (revisit with by_quadrics general trimming). Worktree bool-offx (clean, at 0ce6f4b9cf): remove when unused.
- NEXT (lead 11-29 21:3x): Shell 5 land after gate + knurls; Shell 2 if live builds it; then open P2s, correctness first.
- Inputs: dumps vibex8 ~/tmp/bool/shdump/shell-{0..4} (Mac ~/noshape-host/bool-keep/shdump): 0 Shell 2, 1 Shell 3 Part 3,
  2 Shell 3 Part 2, 3 Shell 4 (void, refused), 4 Shell 5. Made by /root/bool-scratch/mac-shdump.sh.
## SPEED SWEEP (lead 11-29 04:00: (1) every Boolean/Shell/Split/Draft/Rib/Thicken feature, Mac release vs live, fix gaps
## >= 100 ms and >= 2x; (2) then correctness: open parity diffs in the family, P2 first, then held P3s whose cause is ours)
- LANDED c7615902 (fc5). QUEUED c05a1d51 (spd4). GATING since 03:06 (systemd bool-chain-spd5, chain-spd5.sh; verdict in
  /root/bool-hat-scratch/chain-63449ad6ef.out, chain-seq.out): 63449ad6ef = branch bool-spd6 in worktree bool-rib
  (standoffs unify check e5115d78b4 + result check 63449ad6ef) + handoff 2f4fe0d257 on top. Mac pre-land done: brep 68/0,
  kernel 622/0; GCC 13 ok. If clean: land bool-spd6 from bool-rib (diff --stat, touch -c, land.sh).
- Corpus per-feature run (sweep2.log, all 223 docs in one NOSHAPE_PARITY_ONLY list) inflates times ~1.5x: re-measure alone.
  Family gaps >= 100 ms and >= 2x, Mac release alone (ours / live ms):
  - c2-impeller-loft Boolean Flansch+Gehäuse 241 / 96: one OCCT IntTools_FaceFace pair, offset surface (B-spline basis) x
    surface of extrusion, 145 ms in sections_ahead; rest 92. B-spline approximation of the offset: faster but different
    sections (6 lines vs 5, 4 um; another pair 2 vs 0): not a drop-in. Needs our own offset section: decision for lead.
  - c2-impeller-loft Shell Gehäuse 129 / 29 (at the bar): by_quadrics laps offsets 11, corners 8, edges 17, faces 25,
    check 4, self-interference 34-40 (BOPAlgo_CheckerSI level 4), volumes 6, runs 15.
  - Ticket doc /root/qa-scratch/tickets/cli-shell-hang-pre.noshape (P1 SHELL-HANG-SPEED, P2 SHELL5-AFTER-SHELL3; live
    shell5-1121.json): Shell 3 1940-2266 / 40 (slabs 414 + 1797 ms, two parts), Shell 5 fails in 6.4-7.1 s / live OK 20 ms
    (slabs fail), Shell 2 Error 320-428 ms. Quadrics fails at once: "the wall is invalid" (BRepCheck 22/32 on the wall),
    "a corner's offset far from it" (vertex at -0.06 0.041 -0.0107 offset to z 25 m), "a vertex not of three faces",
    "an edge not between two faces"; offset fails 10-65 ms. NEXT: why quadrics fails on Parts 2/3 (the biggest gap).
  - Below the bar alone: parting-line Draft 1 88/21, Split 3 68/31, Shell 1 47/13; standoffs, gamma (table above).
  - Other gaps are not bool's: impeller/knifehandle Fillets, Delete face 2, Chamfers, loft-paths Mirror 1, screws Move face 3.
- Correctness: corpus docs whose first difference is in the family: c2-fan-blade-sweep Boolean 2 (P3 FAN-OFFSET-SLIVER),
  c2-gamma / c2-wire-clip Boolean 2 (P3 GAMMA-2UM-ROUND-SNAP). Open bool P2s: SHELL5-AFTER-SHELL3, BOOL-TOL4-DRAFT-VOLUME,
  BOOL-DECLINE fuzz rows. User docs: no live timings (skip for speed).
- Mac scripts: mac-sweep2.sh, mac-imp.sh (ops binary = largest all-*: ls -S), mac-impshell.sh (NOSHAPE_SHELL_DEBUG=1),
  mac-shh2.sh / mac-shh3.sh (release CLI batch on a copy). Notes /root/bool-scratch/speed-notes.md.

## SPEED (lead 11-29 03:00: gamma B2 done; speed numbers from release builds only; work only on gaps >= 100 ms and >= 2x)
- LANDED c7615902 (fc5ac55ede, fuse strip/tolerance re-checks). QUEUED c05a1d51 (spd4: de85093cdd unify second
  cylinder-group pass + 57037c6012 parting-line draft rails RemoveKnot; gate 03:01 clean, knurls 5/5 0).
- GATING (chain-spd5.sh, systemd bool-chain-spd5, since 03:06): 63449ad6ef = bool-spd6 in worktree bool-rib =
  e5115d78b4 standoffs (usd_volume_change drops face pairs USD only joined edges along; bounds from a 1 % volume) +
  63449ad6ef (our Boolean's result_valid takes cheaply_valid's per-face failures as `flagged`, no second whole-part
  BRepCheck: gamma rust.check 46 -> 21 ms). Mac kernel 622/0 for spd5; spd6's kernel tests on the Mac before land.sh;
  GCC 13 ok (vibe2: gcc13-spd6b.sh). Then land the stack (branch bool-spd6, worktree bool-rib).
- MAC RELEASE ours / live ms (11-29 03:00, bool-spd5 build, 3 runs each, steady):
  gamma Boolean 2 382 (spd6: 358) / 327; Move face 1 65 / 42.
  standoffs: Revolve 2 63 / 29, Boolean 1 57 / 26, Boolean 2 76 / 27, Sweep 1 17 / 20.
  parting-line: Draft 1 87 / 21, Draft 2 57 / 18, Shell 1 47-61 / 13, Split 3 68 / 31, Rib 1 150 / 322, Rib 2 155 / 284.
  No gap >= 100 ms: nothing left on this list under the human-scale rule. The old 1-2 s figures were vibex7 dev builds.
- Not worth it (for later): standoffs brep spread (intervals_on, inside_with / ray_state, face_pair, arrange::regions);
  draft knot fit (degree 8 slower, cubic needs 108-324 knots); gamma group merge without the whole-part copy
  (copyGeom=false broke the coaxial test 40 vs 36); slit fill's OCCT fuse. Notes /root/bool-scratch/speed-notes.md.

## DECLINES (state 11-28 04:20 UTC; lead: fix the 4 still declining, re-run the 21 inconclusive on green)
- Recheck dir /root/bool-scratch/nf (own copies of qa's nfrecheck.py / clifuzz_nf.py; bin/nfrecheck2.py = OTHER-OP rows
  only (NFONLY=<earlier out>) + "seen n": the reason anywhere in the run). 0.4.73: 16 GONE, 21 OTHER-OP, 4 STILL.
- 1846 "cones meeting at an apex": LANDED f717eee428 (brep cyl_cyl).
- 1192 "a non-manifold result" (a Fillet's common: 265 deg revolve with a torus face x half-space through its axis 0.955
  deg off its end cap): OCCT's section pcurve on the torus a turn up in v (2pi + pi/2), judged outside the face -> cut
  face a slit. FIXED 96623e8260 (section pcurves on a periodic free-form face moved by whole turns into its uvbox; T1
  bool_patterns::a_half_space_through_a_revolves_axis_beside_its_torus_end, recorded 9b6188a28c438ccf, fails without;
  bool_patterns 179, brep 68). LANDED 757f6388ad (gate 96623e826: replay +0 -0, decline
  reasons 0, suite 138 = 138 (its 2 changed docs = the lens already on main), shells 6 = 6, crates pass; knurls 5/5 0).
- 1247 "an internal face": left to OCCT (Draft's defeaturing leaves 2 INTERNAL faces; OCCT's common keeps them).
- 1256 "no clean ray": no longer reached (path changes at step 36).
- 1234 "no point inside a face piece": minimised 69 -> 4 args (dump1234 decl7-{1,28,29,49}); arg 1 carries 4.7 um
  tolerance; a hyperbola edge's curve starts 4.4 um off its vertex, a 133 um sliver loop's area sign flips, no ray finds
  its inside. Needs a tolerant arrangement: left to OCCT for now.
- 21 OTHER-OP rerun on green 291923892 (nfrecheck-green.out): all still OTHER-OP (path build-dependent). Seen elsewhere in
  the run: 1192 non-manifold x4 (fixed above), 1192 "an edge on another argument's free-form face" x2: GONE with the fix (04:40, CLI of
  9f4faa38: step 24's Fillet Ok with fallback 0 and 1, no decline; before it failed both ways),
  2282 "OCCT's section failed" x1 (OCCT's). The other 18 not reached by their seeds.
- core's IMPELLER-FILLET-FAILS-SLOWER (P2; c2-impeller-loft "Extrude Bohrungssitz Ansaugflansch" 2.9 s vs 0.5 s): real
  run's fuse (1 + 9) declines "a face's vertex off its plane": feature 43 "Fillet Flansch zum Stroemungskanal" leaves 6
  vertices at z -3.6 mm on the z -4 mm floor face, tolerance 1.14 mm (over our 1 mm cap). Core owns it (01:15: OCCT's fillet kept as-is
  after its tightening failed; core now rejects one with a vertex looser than the radius). Case vibex8 ~/tmp/bool/imp/rec/37856d1eca7a031b; tools /root/bool-scratch/bin/plane_vertices.py (a .brep's
  plane faces' vertex distances), imp-vx.py / imp-tol.py (per-feature rollback + query).
- Probe tools (never commit): probe diffs /root/bool-scratch/probe-nm-1192.diff, probe-nm2-1192.diff (brep),
  probe-test-1192.diff (bool_replay probe_decl_pairs). The decline-dump CLI (NOSHAPE_PROBE_DECLINE_DUMP, fallback 0 only)
  is deleted and its source wasn't kept; for a real run's decline use NOSHAPE_RECORD_BOOLEANS with a plain CLI, then
  bool_replay::bool_corpus_replay --ignored with NOSHAPE_BOOL_CORPUS=<dir> (prints each case's path and reason).
- Cleanup: vibex8 ~/tmp/bool/{d1234,rec1192} if present; vibex7 ~/tmp/bool/kn4, kn5 (knurl copies).

## Order (lead 11-21)
P0 impeller speed (c2-impeller-loft, blend measures per feature); P1 asm's SPEED-ASM-OPEN (infento). Gates + knurls
for every brep / Boolean / Shell land; list the corpora each gate ran. End a turn after each land.
Knurls (lead 11-29: vibex8 only, via slot): /root/bool-scratch/kn8-rest.sh <sha> <corpora> after the gate, with the gate trees
all-96c035059fc28abb copied to ~/tmp/bool/<dir>; OCCT side ~/agents/bool-keep/knocc; delete the copies after.
Daily report: share as "ours N/M (general, direct), OCCT, differing" (DECISIONS 15c2c6406).

## NEXT (state 11-27 11:09 UTC; lead 04:0x: impeller early decline, nuts gate, unify, gamma slit fill)
- LANDED: stage 1 c9a9d4ed0, stage 2 2a4ab01fd, nuts 5e42155d5, unify f95397a1f. SLIT FILL QUEUED 0d6fc6b9 (bool-uv,
  branch bool-slits; gate 63ecbfdb3: replay +0 -0, knurls 0, crates pass). Lead 11-27 (DECISIONS f50149029): per-face
  match to live beats document totals; keep it.
- OPEN ROWS (gamma / wire-clip Boolean 2, case 317bec683037fff1, live capture
  /root/onshape-research/live/bool/gamma-b2-1127/boolean2-faces.json; score /root/bool-scratch/gamma-score.py on a
  probe_case_topo face dump, probes /root/bool-scratch/probes-topo.diff, never commit): ours 886/2411/1348, live
  884/2405/1344. Faces with live's area + edges 681 (main 666); (a) 7 live faces unmatched: the hole's two
  half-cylinders overlapping 50 um (z -7.814 / -7.764: live gives the overlap to the upper body, ours the lower) + two
  0.01 mm2 slivers at x 114.181; (b) the 6 extra edges / 4 extra vertices vs live (main's 2403/1344 was cancellation).
- GAMMA EDGES (11-28 13:08): main was 884/2409/1348 vs live 884/2405/1344 = 4 degree-2 vertices (probe dump
  /root/bool-scratch/gamma-topo-before.txt). (1)+(2) (52 mm line + 20 um of a 12 mm circle between two planes:
  merge_planar's line_of takes a curve within 1e-7 m of its chord) LANDED 260e83c2cb. (3) (two 2 mm lines 1e-12 m apart
  beside a USD-merged round: USD joins edges only within 1e-12 rad of the chord) join_collinear_lines, LANDING
  8834ce750 (gate 27cb07f2d on vibex7: replay +0 -0, knurls 0, gamma/wire-clip -> 884/2406/1345; Mac kernel 619/620,
  brep 68/68). (4) x -281.969: two plates overlapping 50 um in z (-7.8136..-7.7636), each with an r 4 quarter round,
  axes 2.5 um apart in y (path rust; input tolerances all 1e-7). Live (KIuD upper 2 mm, KISF lower 1.95 mm) gives the
  overlap to the upper and puts the lower round's line at the upper's y (KISF box min y 294.264587 = upper's): a 2.5 um
  snap past the inputs' 1e-7; ours keeps both lines and a 2.5 um step. Asked lead "decision needed: chase a 2.5 um
  snap?" (proposed: park). Probes (never commit): bool-fb brep_replay.rs probe_case_topo (PROBE_SWAP, PROBE_RAW),
  probe_case_args; case copies Mac ~/noshape-host/bool-keep/gam-rec, vibex7 ~/tmp/bool/gam-rec (700).
- MODELS LIST (lead 11-28; qa report copy /root/bool-scratch/qa1128/report.json): (1) genesis below; (2) fan-blade #48
  HELD P3 (TICKETS BOOL-FAN-OFFSET-SLIVER-EDGES, commit 51c73f9c77 in bool-uv); (3) cf-surface-pattern #36 HELD P3
  (BOOL-SURFACE-PATTERN-GRAZING-SLIVERS) + P2 LOFT-WIRE-3-PROFILES-SHAPE for skasm (2c845a8263 in bool-uv; lead tells skasm).
  Nothing else in the 11-28 run is mine (gamma/wire-clip in hand). NEXT DOCUMENT: none open besides genesis (11-28 19:5x:
  the rest of the 11-28 failures are blend / core / skasm rows); decision asked of the lead.
- GENESIS (state 11-28 19:55 UTC): 51/73 locally with the four fixes (main alone: 20/73). ELLIPSE LANDED 1ca69e7fa9.
  RIB 1 b4dd5043 QUEUED (7c210b803e; tell core when it lands). SPLIT 2 660d180a QUEUED (750eedb38c; core told).
  HYPERBOLA JOIN QUEUED b65a329f 19:5x (2ec68de800, bool-uv branch bool-hyp; gate clean: replay 3->3, suite 138=138,
  shells 6=6, crates pass; knurls 0 on vibex7).
  NEXT GAP #51 Move face 4 (ROTATE 40 deg, oppositeDirection, axis RFCN = Split 4's face-split edge (-22.0404,
  13.75..18.75, 24.584) mm): live's edge runs +y, ours -y (section(target, tool) = face normal x tool normal), so ours
  rotates the wrong way (volume 10619 vs 10015). Swapping to section(tool, target) (split.rs split_faces) makes #51 match
  but breaks #52 Move face 5 (its axis RFCF, the mirror-image hook's edge at x +22.04, is +y in live too): no fixed order
  fits; the tool's frame or a canonical sense decides. ASKED LIVE: REQUESTS.md BOOL-SPLIT-EDGE-SENSE (19:03, P2,
  -> live/bool/split-edge-1128/). NO FIX until it answers. Rerun: cherry-pick a2393698cd 2ec68de800 750eedb38c onto
  bool-rib (TEMPORARY; `git reset --hard 7c210b803e` after), NOSHAPE_RB_HOST=vibex7 rb.sh bash -c "$(cat
  /root/bool-scratch/gen5.sh)" (saves vibex7 ~/tmp/bool/gs3; CLI queries /root/bool-scratch/q-mf4.sh).
- CURVE-PATTERN-COMPOSITE #9 (lead 11-28 20:0x; HANDED TO CORE 20:2x): placement matches live; the arc instances (Parts 8-13)
  are 18-21 mm3 short because direct.rs replace_with (planar path) fuses a prism swept along the face's normal, so the bar's
  end wall is the end edge along that normal, not live's neighbour plane KJiB (-0.9009,-0.434,0) extended. Variants vibex7
  ~/tmp/bool/cpcm (cpa = Extrude only: ends on KJiB; cpb = + Replace face: new plane (-0.9111,-0.3869,-0.142)). Core's now.
- SPEED (lead 11-28 20:2x, NOW): Boolean/Shell features >= 2x and >= 100 ms slower than live, from live's batch 15 (when it
  lands) and qa's tables. Live's per-feature times: NOSHAPE_PARITY_ONLY=<doc> parity run prints "  <feature>: N ms, live
  M ms" for each feature (parity.rs ~786, live_times). Candidates from qa1128 report (doc ours/live ms): standoffs
  560/215 (Boolean 1 260, Boolean 2 312, Revolve 2 224 on vibex7; recorded cases vibex7 ~/tmp/bool/sto/rec: common 215 ms,
  cuts 161 / 122 ms, all path rust = helical thread sweeps), gamma / wire-clip Boolean 2 1.59 s (doc 2.1 s vs 1.0 s),
  parting-line Split 3 638 ms + Rib 1/2 ~500 ms (doc 3.6x), rings-loft Shell 1 726 ms (1.9x), spur-gear Boolean 2 254 ms.
  Next: per-feature live times for those (one NOSHAPE_PARITY_ONLY run each, script /root/bool-scratch/sto.sh pattern),
  then replay the slow cases (bool_replay with NOSHAPE_BOOL_CORPUS=<rec dir>) and profile on the Mac.
- ROW (a) RIB FACES (11-28 13:20; vertex (4) parked P3: TICKETS BOOL-GAMMA-2UM-ROUND-SNAP filed 11-28 16:10;
  numbers above). Live KIGH/KIKH (rib sides, planes y -29.5329/-35.5329, 8 edges) 243.6363 vs ours 243.658901 (centroid
  z +0.0057). OURS IS EXACT: the rib's inner arc (r 12.125, centre (-251.6942, 282.8664)) lies wholly inside the sheet's
  r 12 arc (centre (-251.8192, 282.9914)), so the face is the rib's 244.306060 less the 0.647159 crescent
  (/root/bool-scratch/rib-area.py); ours' 8 edges = that outline. Live's 0.0226 extra (= a 1.2 um strip along the bend)
  is unexplained with the same edge count: capture requested (REQUESTS.md "BOOL-GAMMA-RIB", P3, -> rib-edges.json);
  NO FIX until it answers. Probe: bool-fb brep_replay.rs probe_case_args PROBE_EDGES (uncommitted), Mac
  ~/noshape-host/bool-keep/kt-probe (script /root/bool-scratch/mac-args.sh).
- MAC (DECISIONS 11-28): kernel + brep crate tests once on the Mac (NOSHAPE_RB_HOST=mac, one 6-job slot shared with skasm)
  before land.sh. Main c2650a9a12 on the Mac: surfacing::a_g2_fill_of_a_hole_in_a_sphere_follows_the_sphere fails (5.836 %
  off; not ours), the rest pass. Worktree bool-main (detached at main) for Mac main checks.
- Cleanup after: vibex8 ~/tmp/bool/imp/rec, kt-gam; vibex7 ~/tmp/bool/kt-gv3, imp1, gen, ops-gen, gam-rec, fan, fandump, fansave, sp; Mac ~/noshape-host/bool-keep/kt-probe, kt-ell, gen-rec; /root/bool-scratch/qa1128, fansave, spsave; bool-uv / bool-ms2 / bool-fb targets once landed.

## How to run
- Worktrees: bool-hat (bool-pole; Mac builds, `bash .bin.sh <name>` inside rb.sh builds xprobe into
  ~/noshape-host/bool-keep/bin/<name>; uncommitted probe lines in crates/kernel/tests/all.rs, xprobe.rs, sampler.rs,
  the Shell 3 debug; never commit them), bool-tube (gate tree + bool-land7), bool-docs (handoff), bool-split (old).
- Gate: `systemd-run --unit=bool-gate-<sha>-x8 --collect -E HOME=/root -E PATH=$PATH -E NOSHAPE_GATE_HOST=<h>
  /root/bool-scratch/gate-chain-own.sh <sha>` (detaches bool-tube at the sha) -> /root/bool-hat-scratch/chain-<sha>.out
  ("VERDICT", "CHAIN DONE rc N"; rc 3 = CHECK only, e.g. knurls not run). Knurls: kn-s7.sh pattern. Private docs:
  /root/bool-hat-scratch/udoc-ab.sh <commit> pattern (bool2's udoc85.sh), copies mode 700, deleted after.
- Land: `git diff --stat $(git merge-base HEAD origin/main) HEAD` first; `NOSHAPE_LAND_QUEUE_HOST=vibe2
  tools/tiers/land.sh`; `tools/tiers/land.sh --status`.
- g++-13 (lead 11-29): kernel build on vibex9 in its own target, deleted after: NOSHAPE_RB_HOST=vibex9 rb.sh bash -c 'export
  CC="ccache gcc-13" CXX="ccache g++-13" CARGO_TARGET_DIR=$HOME/agents/bool-gcc13/target; cargo build --release -p noshape-kernel --lib
  > $HOME/agents/gcc13.log 2>&1; grep -E "error|Finished" $HOME/agents/gcc13.log | grep -v deprecated; rm -rf $HOME/agents/bool-gcc13'.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay `NOSHAPE_BOOL_CORPUS=<dir>
  NOSHAPE_BREP_VS_OCCT=1 NOSHAPE_BREP_WHY=" " <kernel test bin> brep_replay::brep_corpus_replay --exact --ignored
  --nocapture --test-threads=1`. Corpora: vibex8 / vibe2 ~/agents/bool-corpora, Mac ~/noshape-host/bool-keep.
- Probes (xprobe.rs): probe_case_timed, probe_case_sample, probe_case_nonmanifold, probe_case_unify, probe_shell_dump,
  probe_split_dump, probe_who_is_right. Debug switches: NOSHAPE_FREE_SECTIONS=0, NOSHAPE_OWN_SECTIONS=0,
  NOSHAPE_SPLIT_DEBUG, NOSHAPE_SHELL_DEBUG, NOSHAPE_BOOL_SLAB.
