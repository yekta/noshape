# bool: current state

Owner: bool (bool2 merged in 11-19). noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's
unify), the Shell builder (by_quadrics, shell.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md (the 11-19 16:45 handoff is at its end) and archive/bool2.md. Rulings: docs/DECISIONS.md.

Updated 11-29 13:41 UTC. Hosts by load (DECISIONS 11-19): read
`ssh <h> cut -d" " -f1 /proc/loadavg` on vibex7 / vibex8 / vibe2 / vibex6 (crate tests only there); the Mac is back
(lead 21:36: headless, ~/noshape-host only, 2 slots): builds + probes there (NOSHAPE_RB_HOST=mac from worktree
bool-hat, inside an rb.sh slot, Mac paths ~/noshape-host/bool-keep); gates through ~/bin/slot, one per host, as systemd-run units
(a background task dies at 2 h); land queue vibe2 (`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`); private docs
only vibex7 ~/lead-private. Never kill a process tree from a computed pid: `systemctl stop <unit>`. Agent ids: only
/root/lead-scratch/roster.md (read before messaging).

## SHELL-HANG (lead 11-29 08:5x decision (a): general trimming in by_quadrics, BEFORE the impeller section; land in
## stages, each through the full gate (corpus + parity56 at 0 OCCT differences, knurls, Mac kernel tests):
## 1 the two OCCT-throw catches alone, 2 crossing inner walls (Shell 3), 3 thin walls as live's pocket (Shell 5)).
- spd5/6 LANDED (9ecb8f7565, 0a7714bbd2). Share on main d695ac4a31 in SCORE (887034f779, reported 11:1x).
- STAGE 1 QUEUED 11:2x as 1f936472 (bool-catch, worktree bool-spd3: the catches, gate.sh unslotted builds, handoff).
  Gate 25caae55c2 clean: replay +0 -0, models 138 -> 138, shells 6 -> 6; knurls all 5 at 0; Mac kernel 622 pass.
- STAGE 2 = 66edda2e20 on bool-catch (worktree bool-spd3; on top of stage 1; probes stripped from wip8): Part 3 by
  by_quadrics (183072.287 mm3 / 59 faces, 0.1 s vs 2 s slabs) + Part 2's corner branch "a flat rim's end with a step"
  (vsplit2) + trace way tie-break + closing-nowhere drops + connected shells + without_internal; case 2 still falls
  back to slabs (right volume). GCC 13 (vibex9) OK, Mac kernel 622/0 OK. GATE DONE 13:43: replay +0 -0, models
  138 -> 138, shells 6 = 6, crate tests pass; CHECK only c2-impeller-loft f43 Fillet Flansch zum Stroemungskanal (after
  first diff f27): main invalid 51/132/85 -> branch unchanged 48/124/80, 1.3 -> 5.1 s; cause the f11 Shell's edge march
  order (wall volume 1e-11 relative), fragile fillet. DECISION ASKED (lead, 14:1x). Knurls: unit bool-kn8-66edda2e20
  -> all 6 at 0 (14:2x). Lead 14:1x: land 2 + 2b with the flip noted (TICKETS sub-line 7853f12ffb, core told).
  FIX fca6075dc4 (in stage 2's without_internal: TopoDS_Iterator(F, false, false) children re-added under a REVERSED
  face came out reversed: Shell 5's base 67009 mm3 instead of 175798) + T1 e70ea11ae0 (edges_inside_faces_...).
  GCC 13 OK, Mac kernel 623/0. GATE fca6075dc4 DONE 15:25: replay +0 -0, models 138 -> 138, shells 6 = 6, crate tests pass; CHECK only
  the impeller (main invalid f43-47, branch none: the accepted flip). Knurls queued (kn8-fca6075dc4.out). Then land the stack (land steps) and report. Pre-fix fail check: worktree
  bool-chk (delete after: git worktree remove + its rb target).
- STAGE 2b COMMITTED bd9c4c8fab on bool-catch (on stage 2 + handoff c10b77a5d5): Shell 3 PART 2 (case 2) by
  by_quadrics, 175798.2055 mm3 / 49 faces in 47 ms (slabs 175798.2064 / 49, 424 ms); case 1 still 183072.287 / 59.
  Fix: the removed floor's wall-end faces sit on NEW planes (owner was 0): owner now also by a removed face's plane
  (non-part faces only), so as_one merges them (face of 7 from 3 loops), crossings 5-7-18/19 at x +-10.166 / +-29.834,
  y 15.571; a rim's corner on a part face's edge is skipped, not a fail. Also (1) old-corner ends, (2) both-end
  orientation, from wip9. Probes stripped (WIP + probes stays in bool-rib uncommitted). GCC 13 vibex9 OK (target
  deleted); Mac kernel from bool-spd3 OK (all 622/0 + small binaries). Stage 2 gate still replaying at 13:41. NEXT: after stage 2's gate + knurls, gate bd9c4c8fab (gate-chain-own.sh, one gate at a time), knurls, land.
- STAGE 3 (Shell 5, case 4): corner at (29.83, 15.57, -20) faces 12/37/38 "offsets don't meet"; slabs fuse 9.6 s OCCT.
  Input = our Part 2 after Shell 3 (175798.206 / 49), 3 mm, removed (a) 1475.65 mm2 slope and (b) 282.84 mm2 corner.
  With 2b: by_quadrics stops at that corner (planes 12, 38 and the hole ring's cylinder 37): a 5 mm wall shelled by
  3 has no inner skin there (thin), so the corner's offsets can't meet. Slabs: tools 4-6 s, the near-slab pocket fuse
  22.7 s OCCT, invalid (34 solids), then the 30 s cap. Tried (probe NOSHAPE_PROBE_SEQ_POCKET in bool-rib): the part
  minus slabs one by one, biggest first: ours declines "a non-manifold result", OCCT's cuts are garbage (175798 - 14141
  -> 67057 in one solid, then empty): coincident slab/part faces. Correction 14:1x: that probe misused the pocket tools (inside-out slabs, P
  67009 mm3 at the first cut), so the slab route is not settled. DESIGN: (1) E_eps = part minus prisms of the kept faces at t+eps (eps 1 um),
  cut one by one biggest first, bbox-pruned (no coincidences left: a t-thick wall's prism pokes out); (2) E = E_eps
  offset back by eps through by_quadrics (faces on offsets out by eps, opening faces out by delta past the part);
  (3) result = part minus E (generic cut). PROTOTYPE (bool-rib probes, NOSHAPE_PROBE_SEQ_POCKET, with the fix): the
  part minus slabs one by one, biggest first, dropping pieces that reach no opening, fed into by_slabs' end: Shell 5 OK
  172903.191 mm3 / 83 faces in 7.5 s (live 172908.326 / 59 / 163 e / 98 v, area 72617.034, 20 ms); OCCT's pocket fuse
  still invalid (8.3 s, 24 solids). Dropped as solid: the 18 mm3 corner, 2.18 and 4.72 mm3 pieces. Open: 5.1 mm3 and 24
  faces vs live; speed. LEAD 14:4x: (a) land the sequential pocket once it is live's part (volume in band, 59 faces:
  merge the slab cuts' extra faces), then (b) by_quadrics thin walls at once (7.5 s vs 20 ms = speed P1).
  LIVE FILE (live 11-29 14:55): live/bool/shell5-1129/ (STEP metre, x_t, part2-faces.json: 47 planes + 12 cylinders, no
  cones/splines). Probe test probe_live_diff (bool-rib, uncommitted; NOSHAPE_DIFF_A ours.brep, _B live STEP) on vibex8
  (~/agents/bool-keep/{shdump/shell-4,seqdump/live5.step}; script /root/bool-scratch/x8-s5diff.sh): ours-live 28.15 mm3
  = 4 x 4.83 beside the bosses (x +-11.7..16.1, +-23.9..28.3; y -11.6..-9.1, z 14.5..17) + 2 x 4.0 + 0.85 at x +-56;
  live-ours 33.29 = 2 x 16.64 on the bosses (x 15.3..24.7, y -12.3..-8.3, z 13.7..16.8). (The old "zero-thickness skin"
  was a probe bug: indirect planes' normals.) CAUSES: (1) the boss r11 (2059.5) meets opening (a) along a CONCAVE edge:
  the along-a-removed-face filler refuses un < 0, so the boss wall stops at its slab's ruled side (B-spline) instead of
  (a)'s plane (live keeps the triangle E, E+nf d, its hit on (a)'s plane); (2) the concave fillers boss/ceiling (cones,
  tools 86/89) and wall/ceiling at x +-55 aren't clipped behind the opening plane (clip_behind_openings is slabs only).
  A/B: NOSHAPE_PROBE_CONCAVE_RM / NOSHAPE_PROBE_CLIP_FILL in bool-rib (x8-s5ab.sh). Pre-fix T1 check: FAILS without the
  fix (done). The check worktree is removed; its rb target dir (~/agents/bool-chk) wasn't on vibe2: find it, delete it.
  Mac slot busy (psui) 14:5x-15:2x: Shell 5 runs moved to vibex8 (seq pocket 22.8 s there vs 7.5 s Mac).
  Live: Part 2 59/163/98, 172908.326 mm3; Shell 3 40 ms, Shell 5 20 ms. without_internal (INTERNAL floor edge) in WIP:
  check the case 4 slabs time before landing it.
- IMPELLER PARKED until (a) is done (lead 08:5x). Boolean Flansch+Gehaeuse (Mac release, 11-29 08:50): 240 ms with
  NOSHAPE_BOOL_MARCH=0, 260 ms with =1, live 96; same parity (27/48, first difference Fillet 3, not ours). The offset
  face reaches our Boolean as a 1e-7 B-spline fit (rust_boolean.cpp offset_as_bspline), the pair's section is OCCT's
  (occt_sections, 145 ms); the marcher's FAMILIES don't take it. Plan: FreeSurface::Offset {basis, d} (P = S + dN;
  first derivatives from S's second; second by differences), Body side info face -> (basis, d), family "extrusion x
  offset" marched by default for that family only; gate corpus + parity56 at 0 OCCT differences.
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

## qa v0.4.74 compat GO (11-28, TICKETS 78f2947df6): BOOL-FREEFORM-SECTIONS-SLOWER closed, BOOL-TURN-SPLIT-SLOWER P0 -> P2
(standoffs 1.40 -> 1.23 s, nuts 0.62 -> 0.66, helical 0.31 -> 0.37). Watch rows: gamma-imported 2.98 -> 3.31 s (+11 %),
wire-clip-imported 2.87 -> 3.42 s (+19 %): under the human-scale bar (>= 2x); look only if they grow.

## P0 SPEED vs 0.4.73: LANDED (ccf1a1ed4d marcher opt-in NOSHAPE_BOOL_MARCH=1, f06939ddf6, fd7f64569e; 11-27 21:16)
- GAMMA lens LANDED 36f67e584d (gamma / wire-clip Boolean 2 886 -> 884 faces as live).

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
- IMPELLER EARLY DECLINE = 7ae48ba9e (worktree bool-early, branch bool-early): edges_trial() runs every pair's
  edges_in_pair before src.ahead, then puts back pool (Clone), regroup len, side_cache, in_face_done, pending len,
  faces' pcurves, face_segs/seg_section/seg_edge_tol lens; keeps only a decline. Case a7c0bb71d1230b3b (Fillet 3's cut):
  0.16 s decline vs 9.3 s of sections; T1 impeller_cut_declines_before_the_sections (k::last_ahead() == 0); kernel
  617/617; 5 knurls 0 diff. (b1024cf4a, the mutating pre-pass, made k25-71-12 decline 'a non-manifold result': vertex
  order changes results.) Lead: design fine, land at 0 worse. GATE 7ae48ba9e CLEAN (11:08): replay +0 -0, suite
  133 -> 133, speed 1.00-1.01x, shells 6, crates pass, knurls 0. Rebased onto main as ab9ee9b3f (brep_bridge/lib.rs
  conflict with stage 2's MARCH resolved: AHEAD counted at the top of Occt::ahead, last_ahead next to last_marched).
  ab9ee9b3f retested 11:23: impeller test 0.18 s, kernel 621/621, brep 68/68; landing (land.sh vibe2).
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
