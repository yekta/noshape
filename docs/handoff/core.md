# Core modelling (agent "core"): current state
 RESUME HERE (12-05 20:2x UTC). Read docs/DECISIONS.md tail. Reads capped: grep | head -20, sed -n <=40, cut -c1-200.
 Never end the turn on a build. Older state (lands up to 12-05, rail, gusset, BSURF, stale worktrees): archive/core.md.
 HALTER PARKED (lead 12-05 06:0x; bool told): numbers in TICKETS IMPELLER-HALTER-F29-MITRE. The V-corner rounds never
   fuse in OCCT. WIP core-hm a9263b063c (TMPDBG_HM_* switches) + f846754fa8 (Rust fuzzy retry); replay core-scratch/hm/fz.cpp.
 QUEUED (12-05 20:2x): core-net a5cac20e (9c7bcf4d failed 19:40 on its own test: the reader read the 4-byte first
   values before the first commit; fixed 22277d8b69, 20/20 on vibex9; if it fails again it comes first). core-ch 3fe5f622
   (blend cut skips the one-tool-at-a-time Boolean try when its edges share a face: knifehandle Chamfer 1 Mac release
   187-205 -> 130-160 ms, live 34). core-wr 8df2d5b3 (qa P2 rows WRAP-ANGLE-SHIFT-FIELDS, BSURF-ONE-U-ONE-V,
   ROUTING-CURVE-TWO-VERTICES). On land: mark the 3 TICKETS rows (BSURF s3/s16 stay psui's); remove worktrees + copies.
 NOW (lead 12-05 20:2x): FILLET OCCT PATHS: impeller "Fillet Flansch zum Stroemungskanal" 1487 ms vs live 65 (no
   Boolean; OCCT fillet 952: blend.overflows 339, retries 286, split_closed 198), then Bohrungssitz's OCCT-fillet share
   (1060 of 2947 ms, live 246). Find why they reach OCCT's fillet fallback and its overflow/retry paths. bool takes the
   Boolean shares. Mac release: NOSHAPE_KERNEL_PROFILE=1 parity run (core-scratch/ch/t1.sh pattern, worktree core-ch).
   State 12-05 20:3x: worktree core-ch (branch core-ch, its commit c093173b16 queued as 3fe5f622) has uncommitted
   TMPDBG prints in detail.rs fillet_in (start / "before occt" / "occt ok extended made"). Next: run
   core-scratch/ch/f1.sh on the Mac (`NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat .../f1.sh)"`, output
   ~/noshape-host/tmp/core-ch/f1.out), read both fillets' kernel profiles + TMPDBG fi lines. fillet_in: OCCT try at
   detail.rs ~1120 (with_fillet_overflow_deferred, extended supports first, rolling-ball tools ahead on rayon), then
   the Err fallbacks (section_blend / ring_blend / rolling_ball_blend) ~1161-1200.
 CHAMFER HALTERUNG (after the fillets): 144-152 ms vs live 15: Rust Booleans 67 (fuse 17, commons 7+7, cut 35: bool's),
   is_valid 24, failing OCCT chamfer + section_blend tries 18, join 12, loft 10. Tried: dropping the slab Common and
   one body is_valid: lost in the noise. A single loft over the chain fails (the wedges overlap where the chain turns).
 KNIFEHANDLE FILLET 1 TRIMMED ROUND PARKED 12-05 17:3x (survey on the Mac, 189 docs scored: only knifehandle Fillet 1
   declines for this cause; hunting-knife's jump decline is an open edge and builds by another path. Output
   core-scratch/kh/svmac-sv.out). WIP local commit e6d7c5a270 on branch core-kh (worktree core-kh; TMPDBG prints kept).
   Fixture body core-scratch/kh/body1.bin (54 KB, Shape::from_bin_bytes). Notes below; resume = 2-day timebox.
   Live: Handle 6/10/7: main round JvS 487.79 mm2, top round
   JvW 118.39, corner patches JvK/JvO 16.26/16.29, cap JvG 1121.23, handle JvC 22061.77 (core-scratch/kh/live.jsonl
   index 31 has face boxes + edge lengths/midpoints). Side 0 = handle (contacts z~11), side 1 = cap (z~6.5).
   FINDINGS (12-05 16:4x, dense balls dumped to core-scratch/kh/balls.txt, 600 stations rolled from f=0.25):
   (1) the "fold" is the normal-plane stepping retracing: at the edge's R3.3 corners (stations 110, 212) centres AND
   both contacts go back over the same balls; the balls at the two ends of a fold coincide (sep < 0.15 mm). Trimmed
   there, our contact loops = live's: cap 122.6 vs 122.6, handle 138.4 vs 138.9; top contacts = live's JvJ/Jvl midpoints.
   (2) the corner PATCHES sit where the HANDLE contact runs fast over a tight ridge (stations 254->258: y -5.5 -> -10.0,
   x~3.9): live's patch base JvB 4.0 mm on the handle at x 3.91 y -10..-6.26; apex on the cap (cap side has only 2
   edges: Jvh 105.6 + Jvl 17.0). Not built yet (stage 2: likely the ridge ball's sections fanned, check vs live).
   CODE (blend_section.rs): fn folded_round behind both jump checks (closure `folded`, only closed convex edges):
   dense 8n balls from the quarter station (guess0 is made there: rolling from f=0 put every ball on a far branch),
   folds = backward centre steps, crossing per fold (segment search bounded below one loop + Gauss-Newton), declines
   unless each fold's end balls coincide; then ONE closed loft (Ball::Folded) of n stations + every dense station where
   a contact moves >3x the median, sections ball_section_deep(.., deep r). STATE: tool valid (128 sections, 1628 mm3),
   but the cut with it changes nothing (probe: result = input body) and without deep the cut "left the part open"
   (the edge's corner pokes out between a fold's coinciding sections). Tools take 13-26 s (dense rolling + crossings):
   must drop well under live's 983 ms doc before landing. 17:0x probe: tool and body overlap (edge points 0.5 mm in
   classify Inside both) but OCCT common = 0 mm3 and cut = no-op (missed face intersections); 3 of 8 edge points are
   OUTSIDE the tool (main-round stations): the closed loft twists somewhere. NEXT: check section start points /
   orientation along the loop (dump secs to brep), try deep only near folds, then the patches, then speed.
   PROBE: ignored test tmpdbg_kh_edge (reads TMPDBG_DIR/body1.brep, writes body1.bin = 54 KB fixture candidate,
   ball_tools conic 4.5 rho 0.5 on the longest 2-distinct-face edge, k::cut, face areas); script core-scratch/kh/p9.sh
   (model-core lib, ~2 min), p7.sh (ops parity knifehandle + TMPDBG result lines), p10.sh (TMPDBG_SURVEY errors).
   REMOVE before commit: TMPDBG in detail.rs fillet() (SURVEY/DIR/result prints), TMPDBG_LAST + "TMPDBG" prints in
   blend_section.rs (fail(), folded closure, folded_round dump/prints), the tmpdbg_kh_edge test (turn into the T1).
 NEXT: P3 sw148-add message (TICKETS SPLIT-SWEEP: Sweep Add changing nothing -> live's "Boolean resulted in no geometry
   change…"); then the parked list below.
 Fillet tool-build speed PARKED (lead 12-05 09:3x: rest are 20-50 ms micro-opts; structural fix = native blend faces).
   Fillet 3 profile by phase (vibex8): before run-on ~1 s (face_project_point_near 666 ms), run-on ~1.6 s (splits 636,
   tight boxes 538, classify 470), final Boolean 971 ms. Tried, no gain: scaled Booleans, glued cuts, k::touching, lazy
   touching, corner walls box filter, corner one wall at a time. WIP core-sp 8c5cbd0f9f (tied memo only, unmeasured);
   vibex8 core-sp target debug 3.9G (delete when done). Scripts core-scratch/hm/sp2.sh, sp3.sh, bpf.sh.
 PARKED: native blend faces (core-nb c97b35a5b9, TICKETS NATIVE-BLEND-FACES); MOVE-FACE-ROTATE-100-NO-ERROR; P3
   REVOLVE-SURFACE-REMEMBERED, TAG-PURPOSE-REMEMBERED; SPEED-CHAMFER-TANGENT-ARC (bool fast path candidate).
 FILES: vibex9 ~/tmp/core-ud: cli-hm (Halter WIP), cli-nb + cli-nboff (parked native), tedges, hmrec, hr-dbg.txt.
   Host pruners delete ftimes/sig/nscli.py: recopy from core-scratch/fr/ftimes.py, core-scratch/cp/sig.py,
   qa-scratch/bin/nscli.py. Background runs: timeout 7200000; tools/tiers/rb.sh bash -c "$(cat script)".
 HANDOFF RULE: handoffs land alone, docs-only, from worktree core-hd (pull --rebase, push origin HEAD:main).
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
