# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-09 17:43 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 12-09 18:00 RESUME HERE (newest; older blocks in archive/skasm.md).
  - 4434c939 (folds c30d917d + e8c78dc1) CHECKING in the land queue since 17:12. If it fails: fix forward in skasm-drag.
  - COMMITTED, NOT QUEUED: cb51802c46 in skasm-drag (on 4434c939; was f35b278ec5, amended): DRW441 Insert view's parent
    reads EDGE (drawing-ui 233 pass) + config_files sketch-options.json show_constraints true on cd458-arc-end-hover,
    cd458-fillet-arc-end-drag, cd463-fillet-arc-end-probe/-select-drag. The label-over-geometry rule is GONE (it was
    wrong). land.sh it from skasm-drag once 4434c939 has landed or failed (lead: keep it as amended, land after 4434c939).
  - cd458 s37 TRUTH (live2 REQUESTS 12-08 18:53): live's account had Show constraints ON from 12-04 ~12:00 (behaviours
    "Show constraints was on in live's account"); a glyph box (20 px, centred on the tangent point) takes the press, drag
    moves nothing. With it off live drags the corner (25.10 x 24.09) = ours. OPEN: ours draws no glyph over the tangent
    point (Tangent glyph on its first entity's middle, glyph_entities sketch_mode.rs ~10621; shared-end Coincident up-left).
    Glyph layout asked: live/REQUESTS "skasm 12-09 17:5x". Parked GPU test: /root/tmp/skasm/glyph-end-test-full.patch
    (a_drag_from_a_fillets_tangent_end_under_its_glyph_moves_nothing; fails today: ours moves the corner).
  - LEAD DECISION 12-09 ~17:58: every sketch take recorded with Show constraints on carries the seed; land it alone;
    report flips both ways (list, each with reason); real gaps = tickets, not reverts. Cut-off: 12-04 12:00 (first take
    sketch-parallel 12:02 / sc149 14:18). COMMITTED, NOT QUEUED: c5d03681db in worktree skasm-seed (branch
    agent/skasm-seed): 1051 scenario files +5 lines each (1055 sketch takes since the cut minus the 4 in cb51802c46).
    Land it (land.sh from skasm-seed) once the replay's first chunk shows sane results.
  - IN FLIGHT: systemd skasm-seedrun (/root/tmp/skasm/seed-run.sh, seed-part.sh; log /root/tmp/skasm/seedrun.log ends
    "EXIT"): build done, 4 slot tickets on vibex9, each 3 lanes, replays chunkK (314 takes = the 289 that never tick the
    box + 25 that set it false/toggle; the 741 that tick set:true first can't change) BEFORE (seed stripped) and AFTER
    (seed) from symlink trees ~/tmp/skasm/seedrun/{before,after}-K; outputs ~/tmp/skasm/seedrun/out-K-{before,after}.
    Log lines "before K name: ..." / "after K name: ..." + score. Flip list = names whose verdict differs.
  - IN FLIGHT: systemd skasm-rp7 (3 tickets ue470a/ue470b/dep7, log /root/tmp/skasm/rp7.log ends "EXIT"). vibex9's slot
    at 18:0x: qa's Xvfb :478 job held it 1h43 (past 90 min), psui d120 x2 + qa exchange/parity ahead of ours.
  - LEAD 12-09 18:0x: don't idle on vibex9's slot: work code items on ymini2 meanwhile (DRW441 rows are all closed;
    candidates: dr463-balloon-second-pick s20 balloon live "1"/ours "----" (DEPTH-0157), cp465-paste-constraints s60,
    sp466-handle-shorten s34 message, DRAWING-UI-RARE-SIGSEGV). Waiters: grep anchored "^EXIT"/"^PARTDONE" (the slot
    queue line contains "trap cl EXIT", which fooled an unanchored grep).
  - NEXT: (1) land cb51802c46 after 4434c939 resolves, report the QUEUED sha; (2) seedrun chunk 0 sane → land.sh
    c5d03681db from skasm-seed, report; all 4 chunks → flip list to the lead, ticket real gaps; (3) rp7 results;
    (4) the fillet glyph layout once live answers; (5) extend-to-circle-refs follow-up (REQUESTS 17:38).
  - HOSTS: vibex8 gone. Replays vibex9 via slot; builds/crate tests ymini2 via worktree skasm-mac (detach to skasm-drag's
    HEAD, copy changed files, touch). skasm-b454's untracked take copies: deleted (all identical to main).
- 12-03 17:27 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread pinned to Bbedward. Ids only from /root/lead-scratch/roster.md.
  - QUEUED 5cd1de87 from worktree skasm (branch skasm-core7), 5 commits: measure canvas Origin, spline reach P0,
    circle 7 px + part midpoint P0s, the line/ellipse 7 px test, End cap Offset. It folds 8b8042a2/b0aa138a (8b8042a2
    conflicted with psui f7e29253 in measure_matrix_tests.rs: my tests now sit above the_measure_matrix_matches_lives_files,
    clean in both orders). The lead reports lands; on a failure, fix forward from worktree skasm.
    After the land: close TICKETS rows FEEL-SKETCH-SPLINE-PICK-REACH, FEEL-SKETCH-CIRCLE-REACH-7PX (qa widened it to
    the line and ellipse: covered, test clicks_7_px_off_a_sketch_line_and_ellipse_take_them_as_live),
    FEEL-SKETCH-OPEN-PART-POINT-PICK and END-CAP-OFFSET-ERROR (docs-only from this worktree).
    Sketch picks: OUTSIDE_SQUARE 5.5 (live's 5 px round the pointer's pixel); eval.rs screen_box_distance_to measures
    curves through a polyline. Tests use StandardView::Trimetric (qa/live takes' default camera, not Isometric).
    End cap: loop_offset.rs offset_outward (carriers moved, joined, bridged, outer_boundary, merged); `joined` ignores
    carrier meets farther than 100x the profile size (40-4093's slot wall and lip step are parallel but for rounding).
    Oracle 216/216 (dump test removed; old dump_all is in /root/tmp/skasm/loop_offset.rs.bak, checkdump.py with
    /root/tmp/skasm/venv/bin/python3). Last round t139 (Mac): model-core lib 149, sheetmetal_frames 10, clippy clean.
  - QUEUED 75c75c0e from worktree skasm-sw93 (2 commits, also on skasm's branch after 5cd1de87): sw93 Sweep fails
    as live: path running in the profile's plane where nearest it (solid_a.rs along_its_plane, SWEEP_SELF_INT) and an
    empty OCCT fuse of solids (eval.rs, non-manifold error, part kept; twisted sweep about the block's edge). T1s
    features_a a_sweep_along_the_profiles_own_plane_intersects_itself, a_twisted_sweep_about_the_parts_edge_is_non_manifold.
    sw93-scale-flip already matches (live INFO = list state ok). After the land: close SWEEP-FAILS-IN-LIVE.
  - 12-03 16:3x: TAB-DRAG-DROPS-AFTER closed as the scenario's: r69 tab46 18/18 + doc-tab-drag-reorder 2/2; QUEUED
    4b4c6270 from this worktree (tab46 drags without "edge", row closed). Mac: app workspace_tests 21/21.
  - cs105 QUEUED 7897e1a1 from skasm-cs105 (folds 0cf0bde5): surfacing.rs energy_patch: 5x5 bicubic over the points'
    box, min ∫|Suu|²+μ|Suv|²+μ²|Svv|² (live's energy, exact on all 8 takes), points hard, Su/Sv at the Normal's point;
    μ and the turned tangent's size are PROVISIONAL power laws of the aspect along the Normal (provisional_energy_fit),
    fitted to live/skasm/cs-bspline-1203 + cs-bspline-vary-1203: area vs live row1 −0.20%, both −0.20%, sq +0.66%,
    wide +1.01%, yedge −2.19%. Mac kernel tests + clippy green; c2-constrained-surface unchanged (4/5, no Normals).
    TICKETS note eaf05a36b2. Open: live's μ rule (it isn't any integral ratio of the final surface), its knot
    refinement toward the Normal (yedge 7x4, sq 5x6), the z5 take (tilted points, untested). Scripts
    /root/skasm-scratch/cs105/ (ana5.py identifies μ/tangents per take, sim.py/rule.py replay our rule). After the land:
    keep CONSTRAINED-SURFACE-NORMAL-EDGE open (provisional).
  - Sketch family (lead 16:4x: lowest in qa's suite, feel first). r71a (14 sketch-hover/-used): 5/14, 636/841;
    r71b (16 sketch-used): 15/16, 1451/1454. Local copies of ours: /root/tmp/skasm/ours-h*.json; r71b states on vibex8
    ~/tmp/skasm/uip-r71b. Live states: tests/ui-parity/live/<name>.json. Our recorder records no hover: compare live's
    "hover" by hand.
    In flight (12-04 11:27 UTC), worktrees under /root/projects/noshape-wt/ (lead told of every QUEUED):
    - QUEUED ebe548e8 skasm-sweepfast (P0, holds v0.4.84; replaces 3be8f78b, which failed 11:17 on a rebase conflict
      with psui 101688ad2d (in psui:1ace55bf): it makes along_its_plane pub on the line next to my insert). Now
      along_its_plane_at_an_end is its own fn, called first at Sweep's call site; clean with psui's commit in either
      order. Sweep tests 21+3 green (Mac). qa + lead told; qa re-checks on green. Delete vibex9 ~/tmp/skasm/hx/c-cli
      after. Follow-up once psui's lands: its custom opSweep (ops.rs) calls along_its_plane without the end check.
    - QUEUED 12676515 skasm-linemid (2 commits, all 6 sketch-line fails + mid-i). After the land: rerun the family.
    - QUEUED 8771c064 skasm-keyt (3 commits; folds f5f32485, which FAILED 13:21 on ops e2e::sketch_fillet_chamfer_offset:
      it asserted two R4 dims, now one + Equal as live four-corners). f5f32485's content: key-t s10/s11 (a constraint tool's pick drives the readout,
      dimension_skips_plane covers constraint tools); sk28 fillet (same radius -> EQUAL + the first box reopens; a click
      with the first box open only closes it, with the Equal box open it picks); label-over-line press with no hover;
      draft_undo keeps Select's selection; export skips an offset circle's centre; run.py sorts concentric circles by
      radius. Replays 59/66; the 6 others fail the same on main base 06ce6c66 (appearance-editor-rgb s5, sk36-offset-
      rect-then-width-edit s42, sketch-constraint-refusals s9, sketch-hover-over-d s73, sketch-offset-circle-inward s9,
      sketch-offset-too-large-inward s9: Offset's click selects the circle, live 0). Mac: scene 326, psui 943 green.
    - In 8771c064: 9192a106f5 an Equal fillet's value box opens at that fillet (DimEdit.at, label_pos; fillet_box_at),
      not at the session fillet's label (live sk28-vbox 12-04 12:25, /root/live2-scratch/l24/rt/out/sk28-vbox.json).
      Mac scene 326, psui 933, ops e2e 326 green. Replay box1 (vibex8 uip-box1): 13/14 fillet scenarios match;
      four-corners now fails s30 at .focus.kind live "none" / ours "other" (after the 4th corner's click; live's
      sk28-vbox read 38: no box then). FIXED in b2ca6370.
    - QUEUED aa5dfdd6 skasm-tangent (3 commits): Tangent arc tool's end aligns with its start (sk35 s23); a rect side
      dragged by its body moves only across itself (solver lives_line_body_drag `across`, sk34 edge-free-rect s27);
      Horizontal on a line from the Origin turns it about its middle first (level_lines on_fixed; live 30.83).
      Family replay tan1 (main) 8/15 380/453 -> tan2 25/30 911/933 (+drag16/sk34 drags, no regressions), tan3 2/2.
      Mac scene 329, psui 946. After the land: rm vibex8 ~/agents/skasm-tangent/target.
    - Family fails left: sk34-drag-corner-defined s60 (undo.undo live false / ours true); sk35-coincident-points-ba s15
      = live recorder lag (the -ab take reads 2 lines there), needs a re-take; sketch-parallel(-key) s9: live (12:25)
      has ONE VERTICAL on line 2's start (with the Origin); ours adds a second. A scene probe (3 approach moves + 8 on
      the point) gives live's one: the extra comes from the app replay's pointer path. Replay par1 with
      NOSHAPE_UIP_LOGS=1 (/root/skasm-scratch/bin/uipr2l.sh) for the UI-SCRIPT pixels.
    - Hosts (lead 12-04): targets on vibex8 only (vibex9 disk full 12:10; vibex9 linemid/textmid targets deleted,
      skasm-main/skasm-keyt there go once keyt lands). Mac: one reused worktree, /root/projects/noshape-wt/skasm-mac
      (git checkout --detach <sha>, then rb.sh from it); mac-prune caps ~/noshape-host at 120 GB.
    - DROPPED from keyt: replay Enter/Space KeyUp (/root/tmp/skasm/keyup.patch): it broke ~15 value-box takes (Enter
      opens the box, the KeyUp leaves focus none; live "other"). Real Enter also sends KeyUp: check whether the app's
      box loses focus on Enter's release (possible real bug). sk28-offset-box-ui stays open.
    - sketch-key-a s7: live reran 3x, stable (end 19.8427, r 11.0693): no mark. Ours (rep13 11-28) ends at 20.1181
      (1 px, iso): rerun on the current tree; notes /root/tmp/skasm/next.txt. text23 s24 46.429 vs 46.430 open.
    - 12-04 14:30 QUEUED b2ca6370 from skasm-keyt (folds 8771c064): + four-corners s30 (Equal box by its arc on screen,
      equal_fillet_box_at; four-corners 41/41) + sketch-parallel s14 (Parallel turns line 2 about its end held only by
      constraints). Live's 12-04 sketch-parallel re-take replays 15/15 (/root/tmp/skasm/par2live, js steps dropped; asked
      the lead that live land it; the 11-04 take fails s9: rest pixel 4 px off ours).
    - Committed after it, NOT queued: 66dcb05e94 (skasm-keyt) tool_up returns redraw when a drag moved nothing
      (moved_nothing vs drag_origin). Mac scene 332, psui 948, ops e2e::sketch 19 ok. BUT replay drag1 (vibex8
      uip-drag1, 30/34) still has sk34-drag-corner-defined s60 and sk34-origin-distance-then-width s25 undo true: psui's
      release path (ui.drag_release, sketch.rs ~2976) or the drag start must push the undo step too. NEXT: find it, then
      queue. Other drag1 fails: sk34-drag-edge-free-rect s27 (x 10.19 vs 9.63), drag16-sk-dimension-text s16 (a toast).
    - Then: live batch 150 Trim/Extend/Split (queued 7a2a989d) once it lands; 152 snapping next. sk36-trim parked.
    Open:
    - over-d: replay once b3c6a535/bdd3cec0 is on main, then recheck s100 + 107.
    - Dims: sketch-dim-arc-angle replay once live's e64803af is on main.
    - over-b s74: live slides the Fixed construction line's start to 29.8 (solver on an unsolvable sketch). Open.
    - sketch-hover-defined: replay once live's 1399bad3 is on main; drop its live_defects.
    - After the lands: rerun r71a/b (/root/tmp/skasm/r71?.list).
  - qa 12-03: measure check 17/20 on green 38113fd84; mmq-14 is the spline reach (in 5cd1de87, not landed then).
  - live a5fcab8a: EXTRUDED-CIRCLE-FRAME rows. Drop circle#14's allowance in measure_matrix_tests.rs when core lands it.
  - Mac rounds: /root/tmp/skasm/mac-t1NN.sh (t130 End cap round, t132 model suite); run
    `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits first.
    vibex8 is fine for builds when no qa timing run holds it (checked 13:23); lead: don't queue behind own Mac run.
  - ASM-INSERT-DROP-ANCHOR-SPLINE-PART parked P3 (431fcebfb3: harness canvas width + live's Parasolid loose box, which
    neither OCCT box reproduces). Delete face 2 parked.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
