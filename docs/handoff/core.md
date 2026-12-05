# Core modelling (agent "core"): current state
 RESUME HERE (12-05 03:07 UTC). Read docs/DECISIONS.md tail. Reads capped: grep | head -20, sed -n <=40, cut -c1-200.
 Never end the turn on a build. Older state (lands up to 12-05, rail, gusset, BSURF, stale worktrees): archive/core.md.
 P1 NOW (lead 12-05): Halter fillet ("Fillet Stevenrohr zum Halter", chain 0..3 = edges 59,60,56,55, R2) round edges
   on the part within 5e-6 + mitres meeting, then tell bool to retry the 3 fuses, then tool-build speed.
   Worktree core-hm (off main 79b6129a6a): WIP 60dbbae633 + uncommitted TMPDBG switches in blend_section.rs:
   TMPDBG_HM_EXACT (no 0.1r; round u cut at its own B* section), _CLIP (+_OVER: keep_by_face with the chamfer's
   extend_face_part_over, toward own; +_CLIPF flips), _TUBE (no B* caps; each round Cut by the other's ball tube =
   ball_tube(): loft of the full circles of its sections' arcs; _TUBER=<factor> scales its radius), plus
   make_circle_at in kernel construct.rs (Rust only).
   Run: core-scratch/fr/hm-b.sh via rb.sh (NOSHAPE_RB_HOST=vibex9 -> ~/tmp/core-ud/cli-hm); ssh vibex9 'bash -s cli-hm
   "ENV=1 .."' < core-scratch/hm/hm.sh; then ssh vibex9 bash -s < core-scratch/hm/te.sh (tedges on the newest 3-5 tool
   fuse in ~/tmp/core-ud/hmrec; checker source core-scratch/hm/tedges.cpp, g++-15 vs /opt/occt). ab.sh loops TUBER.
   GEOMETRY (live/blend/q-imp-halter/README.md (3)): round 0 (edge 59) rolls on C (chamfer, face 30/28, BSpline) and
   face 14/15; round 1 (edge 60) on plane P (x 5, face 29) and face 14/15. B* (7,+-2.317,-43.463) touches C, P, 14.
   Live round 1 (JhO) edges: P contact Jh9 (5,0,-41.682)->(5,1.369,-42.426) (the chamfer-plane corner), Jh5 0.324 on C
   to Jhg (5.026,1.141,-42.655), crease Jhp to B*'s contact on 14 (7,0.634,-44.544), contact Jh1 on 14, mitre JhV y 0.
   FOUND 12-05: (a) main: round 0 capped 0.1r short of B*, round 1 by a leant wall: gap 0.2-0.7 mm, caps exposed.
   (b) EXACT: tool 0's B* cap edge 17 (7,0.634,-44.544)->(5.063,1.140,-42.636) ~ live's Jhp (0.1 mm off tool 1); round 1's
   P contact runs past the corner to (5,2.317,-43.463), 1.316 mm off C. (c) CLIP with plain extend_face never crossed
   round 1 (one piece); with _OVER it splits 0.928 (front, (5.96,0.33,-44.2)) / 0.430 (behind): wrong cut, live keeps
   more. (d) TUBE on the capped rounds: no volume removed either way (neither round enters the other's ball tube), so
   the gaps are only the two caps. (e) TUBE uncapped: tube 0 Cut round 1 -> 0 solids (OCCT, tangency on face 14),
   mirror -> 0.574; tube 1 Cut round 0 unchanged 0.893. NEXT: TUBER 1.0001 / 0.9999 (ab.sh), else trim the uncapped
   run-ons by the other round's surface (extend_face_part_over of its round face) instead of the tube solid; then
   the chamfer clip of what's left near the corner; land only with a fallback to today's tools if the fuse declines.
   FOUND 05:26: TUBER A/B dead (tools were still capped by the V walls: nothing to cut). New switches (core-hm, uncommitted
   on baea29190a): _RUN (skip the V-corner wall trims: truly uncapped), _NOCUT, _SURF (trim by the other round's face: never
   splits), _TSTOP (tube only up to B*), _LEDGE (skip ledge walls through V for the pair). Best: EXACT TUBE RUN TSTOP LEDGE
   TUBER=1.0005: cuts symmetric; round 1 face 2.701 mm2 (live JhO 2.7077), tool 0's crease edge 1.2 um off tool 1. Still:
   tool 1's crease (5,1.381,-42.436)->(6.9,..) 0.33 mm off tool 0 (tool 0 too short there), tool 0 runs on past x 7 (0.57 out),
   and the 4-tool fuse fails (lost a part; fz replays fail too). Without LEDGE the fuse works only with fuzzy 1e-6 under
   SetNonDestructive (empty otherwise: kernel retries fuzzy only on a lost body, not on an empty result: boolean.cpp ~12215).
   Tools: ~/tmp/core-ud/fz (core-scratch/hm/fz.cpp: fuse variants on a record .bin; FZ_FACES=1 lists faces near the V),
   r2.sh/r3.sh. OCCT volumes are useless on this body (66075 vs 72201 by precision): compare face areas with live
   (JhK 8.9186, JhO 2.7077, 39 faces after). Test doc now vibex9 ~/agents/core-keep/c2-impeller-loft.noshape (qa-parity/saved gone).
   RESULT 06:00 (r4): CAPT wrong (halves tool 0: 2.40->1.27 mm3, crease edge 1.9 mm off tool 1): drop it. CLIP+OVER:
   AlertBuilderFailed. Replay (core-scratch/hm/fz.cpp, + seq variant): the two rounds of ONE V corner (tools 0+1, 3+2) never
   fuse: plain, nondestr, fuzzy 1e-8..1e-6, glue, pairwise, body+0 then +1 (2 solids) all fail; body+0 and body+1 alone ok
   (round 0 face 8.9184 mm2 vs live 8.9186). Blocked on OCCT; decision asked of the lead 06:01 (park vs other route).
   core-hm f846754fa8: WIP Rust fuzzy-1e-6 retry for a fuse with no solid (kernel/src/boolean.rs; helps only no-LEDGE).
   qa P2 rows queued after P1: WRAP-ANGLE-SHIFT-FIELDS, BSURF-ONE-U-ONE-V, ROUTING-CURVE-TWO-VERTICES; P3 sw148-add message.
   Old bool cases: vibex8 ~/agents/core-keep/halter/. Gates before land: fillet suites, user-docs A/B, g++-13 (kernel).
 TOOL-BUILD SPEED (next): impeller Fillet 1 3.16 s in closed_run_on (blend_section.rs ~844). TMPDBG_RT prints (core-hm):
   per tool 'touching' distances 300 ms (6 faces, threads), cut_by splits 60-240 ms, a 2nd split by the same face
   (fixed in core-hm: the ties' cuts reused, 'tied'), corner cells split by 3 walls ~470 ms + Cut ~330 ms per tool.
   Trying TMPDBG_RT_FAST (scaled Booleans) and _GLUE (Cut glue Shift) A/B. Land speed work on its own branch from main.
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
