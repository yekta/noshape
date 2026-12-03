# Core modelling (agent "core"): current state
RESUME HERE (12-03 20:30 UTC). Read docs/DECISIONS.md tail. Reads capped: grep | head -20, sed -n <=40, cut -c1-200.
 LEAD RULE (16:5x): never end the turn on a build; work the next item while builds run, stop only when a result decides.
 QUEUED (lead reports lands): a4903fe3 (core-ch: Frame texts + chamfer 8c1fb739cc), 6262cf37 (core-fs
   TRIM-CURVE-UPTO-PART-VERTEX; was CHECKING 19:51), e56a57d9 (core-el: edge lengths per polynomial span = GeomAbs_CN,
   loft test off the joint knot). After lands: tick rows (Frame texts; TRIM-CURVE-UPTO-PART-VERTEX), rm vibex9
   ~/target-core-el.
 LEAD ORDER (20:2x, after compaction): (a) read the rerun log, queue OFFSET-CURVE; (b) fillet-fallback skip (A/B);
   (c) f197. Then P2s OFFSET-CURVE-LOOP-ONE-CURVE, GUSSET-OFFSET-5-FAILS.
 Survey REPORTED (20:1x): fillet_overflows not a fail-fast predictor (6 of 7 flagged-OK succeed inside scaled_blend,
   1 in by_tools.first); flagged fillets never recover in the fallbacks (43/43). Impeller profile: fallbacks
   by_groups ~0.8 s + split_closed ~0.8 s per pass (>= 100 ms) -> lead: do the skip.
 WORKTREE core-fs (HEAD 6262cf37e1, all UNCOMMITTED, instrumentation already dropped):
  * OFFSET-CURVE (curves.rs): offset_curve groups edges per part (offset_edges each, wires added once: oc125-two-parts);
    offset_parallels(body, ..): Surface::Extrusion side faces move sections along the extrusion (ellipse/spline,
    ell-flip-2 unflipped, spl-targets); cylinder circles past the far rim walk over it (over_rim: rest offset on the
    flat face, cyl-top-25 r5); planar path fold check (offset point nearer its edge than d -> OFFSET_FAILED,
    ell-flip-7). const OFFSET_FAILED. REMOVE the 3 eprintln!("TMPRIM ...") lines before commit.
    Test features_c::offset_curve_curved_edges (replaced the probe). RERUN LOG: /root/core-scratch/oc-test.log
    (script core-scratch/oc-test.sh = offset_curve + gusset tests): all pass except the ellipse unflipped 2 mm =
    58.207 vs 58.1307: the old edge-length bug fixed by e56a57d9 (not on this base) -> fine once e56a57d9 lands (or
    rebase on it); cylinder 25 mm walk now passes (sign step = d*1e-3 fix).
  * GUSSET-CENTERED-NOT-CORNER-FIELD (frames.rs): edge not on a frame cap face -> err_at edges SWEPT_EDGE_SELECTED
    ("Only edges adjacent to frame segment start or end faces are allowed."); test
    sheetmetal_frames::a_gusset_on_a_swept_edge_marks_its_edges PASSES, other gusset tests pass.
  * Fillet fallback skip (features.cpp, op_fillet_unbudgeted catch): fillet_overflows computed once up front; flagged
    -> no fallbacks, overflow error (deferred: t_overflow_pending bool replaces DeferredOverflow; no recompute). NOT
    YET BUILT-TESTED beyond compile: needs g++-13 (core-scratch/g13-fs.sh), fillet suites, ud-fs.sh A/B (baseline
    core-ho now detached at 6262cf37e1 = same base) and b2.sh impeller timing. Commit it SEPARATELY after OFFSET-CURVE
    (offset + gusset = one commit with curves.rs, frames.rs, features_c.rs, sheetmetal_frames.rs).
 OFFSET-CURVE takes: in ours, cyl-top-flip and ell-flip-2 already committed OK; the diffs were the default 25 mm step
   (red) and spl-targets / two-parts / ell-flip-7. Live records docs/parity/offset-curve-depth-live-1203.json.
 (3) EXTRUDED-CIRCLE-FRAME, worktree core-fr (b01d3cfb11 + b62b673d31 + dd3c6addb9), NOT LANDABLE: f197 Fillet 1 25
   faces/23764 mm3 vs main 22/16122 (compat signature = main). Picked edges (R25, 2 lines) same geometry on both; fr's
   2nd line reversed with param [0.0021, 0.0211]. Branch: both op_fillet calls fail, a detail.rs section/rolling-ball
   fallback builds the bad result. Dumps vibex9 ~/tmp/core-f197/dump-{ho,fr}/fillet-*.{brep,txt} (dump.sh); replay
   (core-scratch/fr/replay.sh) FAILS BOTH, main's too: the in-app success needs state the dump lacks (scale? the
   extended-supports shape?). Raw OCCT (~/tmp/core-f197/fil, edges) fails both. Also cli-chamfer-hang-pre 52 -> 43 faces.
 - SPEED-CHAMFER-TANGENT-ARC stays OPEN (lead 17:5x): 8c1fb739cc gave 182 vs 197 ms (interleaved 15x A/B, vibex9);
   live 7. Remainder ~8 run-on Booleans in arc_chamfer_run_on (ticket row says so: candidate for bool's fast path).
   Revolving the ring cells directly saved nothing (reverted). (vibex9 cli-a|b removed.)
 - IMPELLER-CHAMFER-LENS-TOOL handed to bool (TICKETS row has the finding + core-scratch/lens diff).
 NEXT: as LEAD ORDER 20:0x above.
 Background runs: timeout 7200000; tools/tiers/rb.sh bash -c "$(cat script)" (rb.sh is not on PATH). After lands:
   rm vibex9 targets of core-el/core-fr (<=3 worktrees per host).
 (12-02 22:30) LEAD ORDER (22:3x): rail PARKED (b) with cusp finding in its ticket.
 GUSSET s7 DONE (core side): CLI Gusset on Part 1's upright (body .1) OK = live's Part 3; app's click takes another
   edge -> psui's pick (lead passed it on). core-gu worktree + vibex9 dirs removed. 53d59808 QUEUED (precheck ok).
 RAIL (FILLET-CUTTER-RAILS-OFF-BODY), worktree core-rail (off main 1e02b17ec1; TMPDBG prints in blend_section.rs
   ball_tools, remove before commit; WIP = core-scratch/rail/rail-wip1.diff). EARLIER RAIL3 READING WAS WRONG: those
   run-on lofts are Fillet 2's. knifehandle Fillet 1 = CONIC round on a CLOSED edge round the handle: ball route
   declines "rolling balls jump" (centres REVERSE twice in the end bend, step dots -1.0 = cusp: check is right), then
   the section route's closed 64-section loft: contacts on the faces' TANGENT PLANES (section_wire p + u*s), rail
   up to 246 um off the handle = bool's case 856a411e (same hash on main; OCCT invalid, 3.6 s).
   TRIED (in WIP): section route rolls a ball in each station's plane on the real faces where fr.air (free-form) and
   builds the section from that frame (frame_on_faces). Rails then 0-7 um except 2 spots 103-153 um near the bend;
   parity still 30/32; BUT OCCT cut 4.3 s returns 2 faces, fuzzy retry 3.9 s: Fillet 1 7.4 -> 10.8 s dev; bool brep
   (bool-btfix) declines "no point inside a face piece". NOT landable as is. The 2 spots (r10, WIP2 diff
   rail-wip2.diff prints TMPDBG onfaces): at 0.024-0.026 and 0.048-0.059 m along the edge the true ball's contacts
   land 1.2-5.9 mm from the frame's (the cusps: setback 2-5 mm > the handle's bend), so those stations keep
   tangent-plane sections. PARKED by lead (22:3x); bool-btfix stays held. core-rail/core-btr worktrees kept (WIP+probe).
   britatap Fillet 1: ball-route cutters (cut 5715b348) have rails ON the body (probe: only section arcs) but the cut
   leaves 3 solids -> declined -> section route (795a07e5, faces not B-spline so no air/ball frame: contacts 54 um off),
   bool brep on btfix: "an edge twice in a face". 0dbd7a4e26 did not clear it (bool confirmed 22:0x).
   PROBE TOOL: core-btr worktree (bool-btfix + TMPPROBE test brep_replay::tmpprobe_rails, diff core-scratch/rail/
   btr-probe.diff; vibex9 ~/tmp/core-rail/kbin): TMPPROBE_DIR=<rec dir> TMPPROBE_CASE=<hash> kbin ... --ignored:
   per tool edge, distance to the object faces. Recordings vibex9 ~/tmp/core-rail/rec-{knife,brit}{,2,3}; script
   core-scratch/rail/r9.sh (build, both docs, probe + brep replay of each cut).
 LANDED 03:50 6fe59be1, 0bff3624, 53d59808 (rm core-tc, core-tc-bak, core-c3, core-rfs + their vibex dirs).
 WAS QUEUED 6fe59be1 (core-tc, 6 commits; core-tc-bak = old stack, rm after it lands): qa's 4 rows, FILL-LOOP-ERRORS,
   FILL-SKEW-GUIDE-STALLS, FACE-BLEND-WALL-SENSE, RULED-SURFACE-NO-CHANGE-MESSAGE, REPLACE-FACE-WITH-EDGE, aligned Gusset
   err (a8f03d5f = gu78-aligned-flip s26 ONLY, not s7). Also queued: 1e2d54a7, core-fc 0c886b44, core-bnd 2d03bbc9 (rm
   their worktrees + vibex8/9 ~/agents dirs after they land).
 QUEUED 0bff3624 (worktree core-c3, P1 SPEED-CHAMFER-TANGENT-ARC): arc_chamfer_run_on face scan/piece filter by
   k::touching in parallel, trims per piece in parallel, drum skip by bounding sphere, one cut per piece with
   BooleanOptions{unify:true} (local Boolean), volume_change_estimate + faces_valid on changed faces. c3t 'one' on loaded
   vibex9 226 -> 108 ms, volume 12121.459 (live .452); 167 chamfer T1s ok. qa armed re-time (unit qa-ch3time, vibex8).
   Rest of the 108: OCCT attempts ~12, split 5, scan 12, drums 14, walls 15, filter 9, cuts 28, vol 6, valid 7, after 13.
 LANDING 53d59808 (worktree core-rfs, land.sh started 20:3x): Replace face nearest_on projects template faces by box
   order, stops past the best (same face chosen: lowest index among equal distances); template faces+boxes once in
   replace_with's 9x9 grid; grid normals at uv. c2-curve-pattern-composite (bool's profile, 24554 face_project_point
   from direct.rs replace_with grid x 15 template faces): Replace face 1 225 -> 24 ms, Curve pattern 1 4.4 -> 0.9 s
   (dev, NOSHAPE_KERNEL_PROFILE, A/B 3x each). Model 9 + ops 3 replace tests ok, parity test ok, clippy clean. Tell
   bool/lead when landed; left: prism_until.split 249 ms/34, op_split 160/30, props_volume 123/12 (live 318 total).
 CRASH957 CHAMFER 3: CLOSED by qa (93fa951b7f).
 GAPS told to lead: fit spline deviation 0.822 vs live 0.566; Projected/Offset curve ignore Approximate (no take);
   WRAP-POSITION-FIELDS scenario gap; SWEEP-FAILS-IN-LIVE likely Onshape failures: still check ours is valid geometry.
 TOOLS: vibex8 has perf (OCCT frames unwind badly: use #[track_caller] + sampled eprintln of Location::caller instead).
   Parity model run: cargo test -p noshape-ops --test all --no-run, then NOSHAPE_PARITY_ONLY=<doc>
   NOSHAPE_PARITY_MODELS=$HOME/parity/models [NOSHAPE_KERNEL_PROFILE=1] <bin> parity::parity_models --exact --ignored
   --nocapture from crates/ops (scripts core-scratch/hl/cp1.sh, cpab.sh A/B, cpt.sh).
 LOCAL SCRATCH: core-scratch/hl (scripts go10/c958/full11/c3t), core-scratch/c957 (doc copies, mode 700).
 OLD HALTER WIP (superseded by core-f29): core-hl worktree + core-scratch/hl/halter-wip2.diff, to delete.
 LIVE REQUESTS OPEN: surf-workshop-loft2-seams-1202.
 PARITY DOC COPIES: NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_SAVE=<dir> on a release test binary (copy .noshape + -wal +
   -shm); roll back by feature_rollback {after} in a CLI batch on the copy (vibex8 ~/tmp/core/th62, sv, lp, pe, swl).
 NEXT: Halter cutter fix; core-wl; surf-workshop-loft #9; 3.7's x -22 corner; projected-curve-enclose #7 Fill 2; BSURF
   (surf-workshop-bridging Boundary surface 1 17442.87 vs live 17559.14); surf-intro Tail fin #8; britatap Fillet 1 4.5 s
   (speed); singularities Loft 3; transform #104, extend #33 (parked). P3: exact-RMF mode-0 sweep default.
 STALE WORKTREES (dirty: check before rm): core-b33, core-de49, core-ext, core-f3m (TMPDBG), core-fpb, core-g2mac2,
   core-nm2, core-oc, core-rf, core-tw, core-vlv. vibex9 ~/agents: core-f3m, core-keep, core-nm, core-wl, core-hl.
 BSURF (P2): live's Boundary surface = quintic Hermite Coons with 2nd cross derivatives (core-scratch/bs/*.py; WIP
   core-scratch/bs/bsurf-wip2.diff). Live bsurf-g1-second-derivative-1201 answered (cases in live/core/...).
 PARKED: Edit curve Elevate+Approximate 39 vs 37 cp; manualblend Sweep 2 (MANUALBLEND-SWEEP1-FIT); transform #104 (Loft
   thin midplane); extend #33 (Replace face offset opposite ERROR).
 HANDOFF RULE (lead 12-01): handoffs land alone, docs-only, from worktree core-ho, never in a code stack.
Updated 11-29 12:4x UTC. HOST (lead 11-29 10:1x): core builds + parity on vibex9 (NOSHAPE_RB_HOST=vibex9 until rb-hosts lands; vibex7 = watcher). Mac: usable only through its ONE 4-job nice-19 slot (DECISIONS a16b39297, NOSHAPE_RB_HOST=mac waits for it), never overloaded; default builds on rb-hosts (core* -> vibex7). Agent ids: only /root/lead-scratch/roster.md, read before every message (never copy ids here). History (dated notes up to 11-15 14:48): docs/handoff/archive/core.md. Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here). Land NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh
(vibe2 is the user's own server: only ~ngyekta and /opt/occt). Never kill a process tree from a computed pid.
## P0s (lead 11-26; block v0.4.72)
- LEAD 22:1x ORDER: (1) Move face 1 repeated booleans try skipped; (2) sliver rule; land; (3) screws Move face 3.
- **ZUM HALTER CORNER: PARKED (lead 11-27 07:4x; Error as in 0.4.72 and main): native-blend-faces candidate.** WIP
  core-scratch/imp/crease-turn-wip3.patch (notes core-scratch/imp/corner-notes.md; the full STATE text in the archive):
  crease junctions, both crease edges untrimmed, >= 32 stations at creases (0.06 um on the bevel), fuzzy Fuse retry
  (unsafe alone: fuzzy fuses returned valid shapes that lost the body). The crease TURNS break every Boolean.
- **LEAD 11-26 08:0x: blend FAILURES first (ranked by documents hit), native blend faces only planned, then skasm's
  sweep items.** Impeller's 1432 ms final cut handed to bool (08:0x; vibex7 ~/agents/core-keep/imp-bool/ed1c251b6b5acedd).
  Ranking (gate cache vibex7 ~/agents/bool-gate/cache/9ad08dd0740c5c08-5839ab362e0e-suite.tsv = main + merge, 200 docs;
  qa gaps-1125 models-report.json): each failure hits ONE document; order = own first difference first:
  (1) DONE (6ea74721): c2-surfaces-lofts-projected Face blend 2/3 (9 -> 18/45); next diff #18 Sweep 2 (sweep item);
  (2) c2-body-draft-naming Fillet 2: LANDED 281ced578; Fill 1 DONE 1916587c4 (above). Old notes: live's corner is 3-sided
  (A (50.634,14.575,63.877), B (50.634,21.818,71.12), C (59.634,23.575,62.12)): the middle round (along Fillet 1's
  end curve on the right face, setback 9 > its 5.2 radius) PINCHES to C, where the neighbours' contact lines meet;
  BC / CA lie on the neighbours' extrusions (live's mid points: x,z (resp. x,y) on their profiles, the third
  coordinate linear). Ours clips at 0.9 rho: 4-sided corner + 0.17 mm2 sliver + a crease to C. TRIED 11-26 (patch
  core-scratch/pinch-probe.patch): middle sections pinched to C (pinch_point = neighbours' contact lines' closest
  point; exact C) -> loft valid but tolerance 0.12 mm at the apex, every cut order open/invalid; fuzzy 1e-5 cut =
  live's 12/27/17, 38249.2 (live 38239.5) but tol 0.12 mm; a hair off C: open, or 1.3 s and Fill 1 still fails.
  => needs the corner as its own face (native blend face work). Doc's first diff: Fillet 1's edge kinds (live 'other').
  (3) c2-cov2-face-blend-partial-fillet: QUEUED f8890c9d (Fillet 3 OK; left FB1/FB3/asym volumes = live's fits, not
  targets; F3 17 faces vs 16: sliver at the curve/top-edge joint). T2 std_oracle boolean/loft/transform fail on error
  texts ("Cannot resolve entities." / guides Info), not blends: check on main. Probes vibex7 ~/tmp/core/fb (pf.sh, qp.sh).
  (4) asm-scissor-lift studios (BLEND-FAILS b-d below); after upstream fixes: genesis #72, impeller Stevenrohr #29.
- **NATIVE BLEND FACES PLAN (for the lead's later decision)**: scope: section_blend's rolling-ball path (blend_section.rs
  ball_tools -> 35-section loft tools -> closed_run_on splits -> Boolean with the body) replaced by the blend face
  itself: a B-spline surface fitted to the ball sections (contact curves exact on the supports), trimmed at the
  contacts, sewn into the body with the supports trimmed there (no tool solid, no split, no Boolean). Removes: the
  final body Boolean (impeller 1.43 s OCCT, knifehandle 0.4-0.67 s), the run-on splits (impeller ~1 s, knifehandle
  ~0.3 s), tight boxes/distances of run-ons (impeller ~1.7 s summed). Cases: conic and circular rolling-ball rounds
  OCCT declines (impeller Fillet 3 5.1 s vs live ~0.1; knifehandle Fillets 1-3 ~1.1-4.5 s vs live 0.01-0.1).
  Risk: trimming the supports at a fitted face's contacts when the run-on ends on free-form faces (the cases
  closed_run_on handles now: walls, corners, ties) and validity of the sewn shell; the section path stays as the
  fallback. Size: ~1-2 weeks; confirm per-phase timings first (NOSHAPE_KERNEL_PROFILE; gdb kit ~/tmp/core/spd/w/i).
- **QUEUE**: blend failures (ranking above), then skasm's sweep items.
- **then skasm's sweep items (1124-2341, 11-25 16:2x)**: (1) Tail Fin Up-to-vertex depth 67.880676 vs live 67.881480
  (c2-surf-intro-boundary/fill/mutualtrim/ruled; -offset's Offset area): Derived 1 car body's tail vertex x 33.940348 vs
  33.940739; doc vibex6 ~/tmp/skasm/fin/c2-surf-intro-fill.noshape. PARKED 21:0x: it is the source's Fillet 1 (R 0.6 in,
  edge Jdh, ends on the y=254 end face): ours +33.940348 / -33.940329 (live +-33.940739); Loft 4's edge end matches live
  (50.517295). Every build is invalid, retries (1-1e-7..1e-5) too: the kept one is repaired() of the full radius; ChFi3d
  10x tighter SetParams gives the same vertex: OCCT's stripe end on the face, not the walk. Probes ~/tmp/core/fin f2-f4.py. (2) c2-surf-intro-simple Loft
  1: 1 face, live 4 (4-segment profiles). (3) c2-wrap-text-cylinders Wrap keeps lines (86 line; live 6 line/270 other).
  (2) 11-26 02:0x: ours 1/8/8 faces/edges/vertices, area 19194.80 vs live 4/12/8 19485.60 (live one face per
  profile segment: 5922/3910/5492/4161 mm²): our profiles do have 4 segments (8 vertices), the loft makes one face
  through them (kernel ops.rs loft -> features.cpp ThruSections; look for where wire profiles' edges become one
  section curve). Saved doc vibex7 ~/tmp/core/si. (4) c2-hunting-knife Revolve 1 18 vs 19 vertices: shown_topology (common.cpp) shows no vertex on the closed ring the
  sphere cuts in the loft tip; live likely one at the loft's seam (y=0). Doc vibex8 ~/tmp/bool/knife.noshape.
## Waiting on others
- c2-config-parts-standoffs Revolve 1 (13/32): Sketch 3 solved 4 x 22 mm, chamfers on the axis side; live 3 x 24 (Length),
  outer corners chamfered (sketches.json). Already in skasm's handoff (translator takes Sketch 3 back). Variables OK.
- **c2-sm-rocker-enclosure-body 15/28 (stable now):** Extrude 6's pocket is ~2 mm off live's and differently shaped
  (top face 89.76 vs live 66.95 mm²) because Sketch 6 isn't translated as live: its PROJECTED constraint finds no model
  geometry, its circular pattern isn't kept, and the solve (1.97 mm) is taken back. Sketch translation, not modelling
  (skasm's).
- **1dc32b (asm-infento-subs):** Draft 1 = live on dx's corrected input (-1306.543 vs -1306.54 mm³; OCCT 0030 +
  draft work bound landed af81dda05). Left: Fillet 2 / 3 / 12, Chamfer 3 (blend's); Extrude 42 17.6 s (bool's
  Boolean); Mirror 2 2.2 s (unify, bool2's). Hole 4-6 time: f1f212d03 above.
- **asm-bjr-config 5d8bc1:** Sweep 1 landed 72248180. Kerf Compensation 1: live's corpus line is Manufacture=true
  (3 plain Ø2.2 holes, 3704.237 -> 3745.156 mm³, offset faces 454.835 -> 454.462 mm²); at false live leaves the part
  unchanged; ours offsets at false (dx's translation). Check our offset against the true numbers once dx has that input.
  Shell 1 is dx's; Extrude 55 is bool's.
- **c2-hunting-knife f24:** live's lines disagree (16-23 LINE, 24 OTHER); refetch 15-24 asked (REQUESTS 11-15 00:45).

## Next, in order
0. **BLEND-FAILS-1125** (lead 11-25 14:1x; blend parked): Fillets/Chamfers that fail in ours and build in live. Sources: model
   suite vibex7 ~/qa-parity/models.log (11:37, qa 1125-0803), asm-scissor-lift studios (my slabs run, vibex7
   ~/tmp/core/sc/pa-slabs.out). Skipped (parked): scissor 9cbb0e F18/F19/F23, impeller "Fillet Stevenrohr zum Halter".
   Own (the blend is its studio's first divergence), most ordinary first:
   a-d. 2d82a0 C2 landed 45db5d099; 184ad0 F3/F5, C6 build now. Ranking now from the 11-26 run (Now: SCISSOR RUN). Probes:
      core-scratch/sc st.py (failing features per studio), fe.py (params + edges); NOSHAPE_DUMP_OPS=<dir>
      NOSHAPE_DUMP_ONLY=chamfer dumps blend inputs. Saved doc: vibex7 ~/tmp/core/sc/fresh/.
   e. c2-body-draft-naming #8 Fillet 2: builds (281ced578), 2.9 mm3 off = the pinch corner (native blend faces)
   After an upstream difference (fix upstream first; re-check after):
   f. DONE: c2-lora-enclosure-ribs matches to the end (gate cache 11-28)
   g. c2-genesis-trunk-hanger #62 "3.7", #63 "1.5", #67 "3", #72 Fillet 1 (#20 snap-holes Boolean: ellipse edges)
   h. scissor cascades: 0139f2 F1; 665cf3 C1, F5; 264eb3 C1; 37a1a7 F3, F5; 404ddb F1, C1, F5, F14; fed22d F4, F5,
      F24, F25, F30, C2; 4ce5c7 F1; 57725f F3-5, C1; 5aae43 C1-2, F1-7; 97ad5f F1-2; b58244 (17, lost refs after Extrude 4)
   i. surfaces: c2-surf-workshop-knifehandle #31 Fillet 1 (#29 Mutual trim), britatap #21 (#8 Delete face), pipe #22/#31/#32
      (#9 Loft: sheet, live solid)
   j. c2-impeller-loft #38, #42, #47 (after #27 Fillet 3 differs)
0. SPEED-ASM-OPEN-SCISSOR: QUEUED 7d11bf0e 11-25 12:58 (core-rmx branch core-slabs, squashed; NOSHAPE_NO_SLABS switch
   dropped). offset_by_slabs (features.cpp): a moved face between square neighbours = part cut/fused with its slab,
   unify on a copy, every face's images GENERATED from it (as OCCT's offset: "Offset of" names; 665cf3 Extrude 1 ends
   on one). Fresh-import parity_assemblies asm-scissor-lift (vibex7 ~/tmp/core/sc/pa-{slabs,occt}.out): 13 feature
   differences fixed (56d3a6 Delete faces/Fillets/Chamfer 2/Extrudes, 9cbb0e Fillet 6), mates 16 -> 21/38, none new.
   Corpus A/B 127 docs ALL-SAME (~/tmp/core/ud/ab-slab.out). Left: 9cbb0e Boolean 4 / 404ddb Boolean 2 "union lost
   one of its parts" (both modes); unify can't merge a fuse slab's walls with rounded-corner cylinders / hole walls
   (slab path refuses, OCCT fallback runs); Delete face 2 (op_defeature 1.15 s). Probes: core-scratch/sc fn.py/fn2.py,
   dec.py (face ids: urlsafe-b64 raw deflate JSON).
0. ERRORS-1123 CLOSED 14:4x: every audit case now matches live or ours does the work (probes, not kept: steep draft
   60/80/89 deg both pulls all Ok and valid (live's crossing faces trimmed: 5 faces); sweep profile in the path's
   plane = live's "Could not create valid swept body, check input."; revolve axis-through, angle0, move-face collapse,
   loft guides, boolean targets/intersect, hole texts already in).
00. (KNIFEHANDLE-LOFT1: skasm took it, lead 11-27.) KNIFEHANDLE-LOFT1 station rule when loft-stations3 (J, K: profile off its guides) is in; then Face blend 1 (on top); then projected-curve-enclose Mutual trim 1 (ours
   174 ms): speed ticket if >=100 ms and >=2x live's (lead 23:5x); then the thin wrapped-disc fuse (P2, In flight).
0. Impeller P0 (In flight): land Extrude impellerraum's split walls after the pair, then Delete face 2 on our input and
   the local rebuild, re-timed on the Mac vs 12 ms; then the In-flight queue 1-7.
1. Wave-washer ring (In flight; live2's sections capture), then singularities Loft with bad singularity / Loft 3. Then: Fill G0 = intro-examples' Fill 1 (live's fitted 14x18 surface),
   mutualtrim Sweep 1 (path cut at Surface 1), fan-blade Boolean 2 with live's x_t, manualblend Intersection curve 1
   (0.057 mm off live's start; unblocks core-pipe2), knife Revolve 1's isolated vertex (live: Parasolid keeps the
   sphere's pole where a removed tangent plane touched: a Boolean rule, ask bool).
2. qa's speed list (P0), what is mine: c2-valve-config Extrude 3 `prism_until.split` 131 ms (a logo up to one revolved
   dome face: OCCT's splitter, 26 face-face intersections; OBB and a (u, v) patch of the dome tried 11-15, no gain; a
   projection-built extrude would be a big change for ~100 ms; valve's other time is bool's / bool2's); c2-rings-loft: Circular pattern 1 913 ms vs live
   767: its 51 prism_until calls (302 ms) seem to run in parallel, bool's Boolean (892 ms) is the path; Shell 2
   `regions.tubes` 55-65 ms (Common of the solid with the hole tubes + fuse) and prism_until (~35 ms a call up to a
   1 m² cylinder face). Not mine there: rings Shell 1 (bool's quadrics), Circular patterns and Extrude 5 / housing
   Rotieren 1 (bool's Rust Boolean), Fillet 1 / Chamfer 1 (blend). The suite's per-feature part checks cost seconds of
   area / volume on offset faces (impeller's -3 mm wall 2.8 s); that is harness time, not regeneration.
3. psui's Move boundary: Up to vertex / face land for picked straight edges (81a182b14); other edge kinds and Up to part
   still open.
4. SHELL-SLOW tail after pockets: hang402 Shell 5's cost is the corner patches' slab fans (archive "Next, in order" 2);
   rounded blocks with pockets still decline regions (an outer fillet's sliver isn't a convex pocket); c2-bottle-split
   Shell 1 declines ("a pocket face isn't a plane or cylinder") and runs bool's quadrics (bool's self-interference
   filter halves that).
5. Live specs not implemented: revolved cones framed at their apex, tori / spheres at their centre (`reframe_cylinder`
   covers cylinders only); extruded circle edges on the sketch circle's frame vs our seam at u = 0; extrude side faces'
   x along their bottom edge (check).
## How to run
- Agent ids: /root/lead-scratch/roster.md only (read it before every message_agent; never copy ids into notes).
- Builds / tests: `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree (env prefixes don't
  reach the host: put them in the script). No Mac builds (user 11-21); rb-hosts picks vibex7 for core*.
- Heavy runs on a vibe host (suites, gates, pairs) through `~/bin/slot <cmd>` there (one per host).
- Suite pair: `core-base/.gof.sh <tag>` (copy into the worktree; `branch` as tag also builds the kernel with g++-13
  and profiles Lighten 1) builds the ops tests in release and runs parity_models into ~/tmp/core/g/run-<tag>.log.
  Base = `git merge-base HEAD origin/main` checked out detached in core-cache, same host, same session. Compare the
  per-document "features match" lines (SAME-PER-DOC) and the "speed:" lines.
- One document: `NOSHAPE_PARITY_ONLY=<doc>[,<doc>] NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin>
  parity::parity_models --ignored --nocapture` (prints each feature's time vs live); `NOSHAPE_PARITY_SAVE=<dir>` keeps
  the translated document; `NOSHAPE_KERNEL_PROFILE=1` prints each feature's kernel profile (includes the harness's
  own part checks; for regeneration alone profile the CLI's `feature list --doc` on a saved copy).
- Dumps: `NOSHAPE_DUMP_OPS=<dir>` (fillet, draft, shell, prism_until, defeature, project_along, unify ...); replay one
  with `NOSHAPE_REPLAY=<dir>/<name> [NOSHAPE_REPLAY_REPEAT=n] <kernel test bin> crash_inputs::replay_one --ignored
  --nocapture`; probes in kernel tests: features::defeature_dump_probe (NOSHAPE_PROBE_DEFEATURE), unify_apart_probe.
- Traces: NOSHAPE_FS_TRACE, _PATTERN_TRACE, _WORK_TRACE, _SHELL_DEBUG, _DEFEATURE_DEBUG, _GUARD_TRACE, _BLEND_DEBUG.
- Private user documents (hats, dock, qa's tickets): only mode-700 copies in ~/tmp/core, deleted after;
  /root/qa-scratch/bin/userdocs.py compares two CLIs on them.
- C++: g++-13 build of noshape-kernel on vibe5 (down 11-17) before landing (`CC='ccache gcc-13' CXX='ccache g++-13' cargo build
  -p noshape-kernel`); direct-initialise OCCT handles; never name a variable `near` / `far` (empty macros on some
  platforms); never build a gp_Dir from a vector that can be zero (OCCT 8: std::terminate); signal-handler state needs
  `std::atomic_signal_fence` after it is set.
- OCCT patches (patches/occt, newest 0030): rebuilding a library on a vibe host needs `-march=x86-64` (check objdump
  for ymm / vfmadd); installing it on hosts is the lead's (x86) / mine on the Mac (~/noshape-host OCCT, backups beside).
  OCCT loops must poll `noshape_should_break()` with a deterministic bound, never a clock.
