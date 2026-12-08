# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-08 20:59 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-08 20:59 RESUME HERE (newest; then the 19:26 block). ORDER: P0 SIGTRAP, then P0 (6)(7)(8), then the rest.
  P0 main CI 48130049960 (a596130735) macOS `noshape-drawing-ui --lib` SIGTRAP 0.7 s in, no panic text. Mac a596130735:
  6/6 full runs green (3 single-thread, 3 parallel) + 60 binary loops green. CI finished tests 1-19 in name order (lists
  /root/tmp/skasm/dui-all.txt, ci-done.txt; CI log /root/tmp/skasm/ci-mac.log), so the 3 in flight (runner has 3 cores):
  drawing_ui_tests::a_box_on_the_empty_sheet_starts_past_7_px / a_box_takes_a_dimension_by_its_text_… / a_box_takes_a_
  view_by_a_whole_edge_…; all build a real sheet (HLR via OCCT; psui's earlier SIGTRAP fix b0689603 = HLR under a
  shared mesh lock). Loop of those 3 x300 on the Mac running (bp4otzkzx; script /root/tmp/skasm/mac-trap3.sh, prints
  the .ips faulting thread if it traps). Also: ci-os.yml "Crash reports (macOS)" step is broken: under bash -eo pipefail
  `grep -l` exit 1 (no match) fails `reports=$(…)` silently, so it printed nothing; add `|| true` (CI owner: lead).
  CI rerun of the job was in progress at 20:5x. Report to the lead in <=5 lines.
  P0 user (agent API, v0.4.91), each a test + TICKETS row: (6) adding text to a sketch also adds two wrong constraints,
  sketch unsolvable; (7) Fix on a sketch line leaves its ends free to slide along it (live's Fix pins the whole line;
  a DXF import needed ~3450 point fixes); (8) render_image "view normal to" takes only `sketch:<id>` (undocumented), not
  a plane; Split by a face also needs sketch:<id> while its error points to region ids: accept planes / sketch names,
  document the forms, make the error name the accepted form.
  QUEUED 2fb6a1b9 (4 commits, folds 9ce518cf): cp465 + sp466 + dr463 + the editing matrix paste row moved by a real
  mouse move (Mac part-studio-ui 1066+1 / drawing-ui 233 green). ta466 p2 replay on vibex8 (bjry4xg7q, log
  /root/tmp/skasm/ta466-p2.log); p1 failures both pre-existing (qa's runs). Land run.py alone after p2.
  Live answers (REQUESTS, takes c884d6dc): ac476-arc-end-origin-1/2/3: an arc ended on the Origin gets NO COINCIDENT;
  the end click only sets the angle; in (3) the end lands where the circle crosses y = 0, with HORIZONTAL. Hole table
  (dr454): after the origin pick the panel stays open (~480 s) through hovers and a sheet click; no table follows the
  pointer, the click places nothing, the table needs ✓ (dr454-hole-table's close was the okif ✓). Check ours vs these.
  cd458 waits on live's glyph layout (REQUESTS 12-08 19:24). el466 parked (live's major-end table fits no simple rule).
- 12-08 19:26 RESUME HERE (newest).
  QUEUED 9ce518cf from skasm-b454 (folds e59a692a/1a514020 if still pending): d890fb12 cp465 paste at the last pointer
  over the graphics + runner row hover at live's pixel (live2 19:2x: live's spot on that path varies per take; the last
  canvas move is the nearest fixed rule, i.e. ours); 2bedb58d sp466: collapsed_lines skips handle arms (a tip dropped on
  the spline's start solves; Mac sketch crate + sketch_assoc green); 41e94caf dr463 edge-on circle keeps the click (Mac
  drawing-ui + scene green). Fails: fix forward from skasm-b454. After landing tell qa: of468 x2 + cp465 + sp466 +
  dr463 match; dr463 s23 is a 70 s live stall (artefact).
  cd458-fillet-arc-end-drag s37: live2 18:53: Show constraints on, a Coincident tile sits over the arc end (live shot
  tile x 1175-1195 y 476-496, point (1182,483)); ours puts it up-left (over the old corner's tiles) so our point hovers
  and drags. Asked live for the tile layout round a fillet (REQUESTS 12-08 19:24); fix the point-glyph placement then.
  ta466 run.py (UNCOMMITTED in skasm-b454, copy /root/tmp/skasm/run-py-ta466.patch): p0 42/52 (known), p1 53/55
  (fl-rollback-then-extrude-new-feature s4, fl221-two-edges-drag s20: compare with /root/tmp/skasm/run_old.py); p2
  queued on vibex8 (bk4nm8l02, log /root/tmp/skasm/ta466-3.log). Then land run.py alone.
  ue470: n pressed while already normal flips sides (psui owns); re-replay ue470 from main still open.
- 12-08 16:57 RESUME HERE (older).
  QUEUED ab49ba12 (skasm-b454: 75fee672 runner dblclick, 51eae221 offset readout/region, a006f8b0 asm drag with a mate
  dialog open: viewport `click_at` pub, capture when mate open + hover on part, a non-drag press = viewport click, no
  Move edit inside the dialog so Esc rolls back). Replay hud453 confirms: pin turns, Esc restores (s19).
  UNCOMMITTED in skasm-b454: (1) assembly_view ToolDown keeps `mate_field_focus` through a drag (live s13 focus "field"),
  test asserts it; Mac full assembly-ui run in flight (log /root/tmp/skasm/mac-asm3.log; 280 passed before this edit).
  Commit + land when green. (2) tools/ui-parity/run.py live_pointer_from takes a drag step's `at` end (ta466 cause: the
  click after a drag approached from the chain end, toggling tangent arc). It changes 159 takes' approach: validate by
  replaying them (3 slot tickets, vibex8) before landing; compare failures against the old runner. (3) TEMP debug field
  `"dbg"` in part-studio-ui ui_script.rs selection items: REVERT before any commit (kept until the ue470dbg build ran).
  IN FLIGHT vibex8: ue470dbg (trimmed take to s81, log /root/tmp/skasm/ue470dbg.log, out ~/tmp/skasm/uip-ue470dbg):
  read selection item `dbg` at s81 (ours SKETCH_ENTITY owner "Sketch 1", live VERTEX Origin IB; Sketch 1 hidden in both;
  hidden sketches are skipped by scene picks and snaps, so the source is unknown).
  dr463: second callout on Front (0,-5,25) = pin top edge midpoint, where its axis would cross; ours "----". Suspect the
  anchor (dimension_anchor / centermark_point / any_point in drawing_tools.rs ~1468); needs an app-side look.
  asm453-revolute + hud: pin 0.4399 vs live 0.4486 (0.55 deg), open.
- 12-08 15:21 RESUME HERE (older; then the 14:00 block).
  QUEUED 51eae221 from skasm-b454 (folds bbbc4849): + 75fee672de runner dblclick (crates/app ui_script.rs press(): each
  press of a double click in its own update; lead+psui told; sf468b 117/117) + 51eae2216c of468: a face picked by Offset
  reads its Area (menus.rs offset_face_pick, model_picks/sketch_model_readout/sketch_readout) and Offset drops a
  preselected region (apply_preselection, before the empty guard). Mac: scene offset 13, psui offset 7 ok.
  IN FLIGHT: asm453-hud-commit-then-drag: GPUI test a_drag_with_a_new_mates_dialog_open_turns_the_pinned_part
  (uncommitted in skasm-b454 assembly_ui_tests.rs; drag_the_pin with/without dialog). With the dialog the drag starts
  (drag.started) but the pin doesn't turn: check the solve (an empty preview mate in result.prepared?) and the release.
  Mac run bpebfu5x0 -> /root/tmp/skasm/mac-asm.log.
  ue470 (lead 14:5x: 17 takes share the build-up): s26 (11 takes) = live placed NO dimension after a click jump with
  no hovers (later suppress-* takes hover and get 60.0296): asked the lead (decision: retake, not copy). s81 (8 takes):
  live's click at face (0,0,15) after `n` picks the Origin (VERTEX IB), ours a SKETCH_ENTITY: next after asm453. Core's
  diffs: /root/core-scratch/uip/b470.log. My ue470 replay (b8ev3pyoj, capped copies + starts.json) waits on vibex8.
  cd458-fillet-arc-end-drag: live hovers nothing at the fillet's tangent end and the drag moves nothing: REQUESTS 14:37.
  Still open: ta466/dr463 (rerun them with the runner fix), cp465 s60, asm453-revolute 0.55 deg, el466.
- 12-08 14:00 RESUME HERE (newest; replaces the 13:10 block).
  LANDED (main): a5b6bb8855 ARC-CENTRE-ORIGIN + LINE-RCLICK-PLANES (qa VERIFIED); 00761a3ac5.
  QUEUED bbbc4849 from skasm-b454 (folds 135c5c5f/0c665272), 4 commits: own-face pick, Offset reads face, plane
  edge-on no measure, spline handle degenerate (sp466-handle-shorten s34), fillet arrow grab, paste edge rule; Mirror of
  a circle centred on its line (mirror-about-point-refused s14); slot on a clockwise arc (ARC-CENTRE-ORIGIN s38);
  NEW fb38f99fae: a spline keeps its end derivatives when a through point is added/deleted (DEPTH-0252 sp466-point-add
  s26, -point-delete s26, -delete-4 s28; sketch onshape_ux + scene test) + psui tests: a double click on a fillet arc
  leaves nothing selected (plain and real events; SKETCH-FILLET-DIMS s43 does NOT reproduce in them);
  NEW b0fdc9ec20: a text right-clicked on a straight letter stroke has Align view with vertical axis (tx466 row 11).
  Mac: sketch 233+52, scene 396, psui text 33 / menu 45 / fillet-dbl 2 ok. Fails: fix forward from skasm-b454.
  NOT OURS / ASKED: tx466-font-width s22 = scenario defect (live's runner switched the font with no step: only waits
  between s21 and s22); SKETCH-FILLET-DIMS s44 retake asked (REQUESTS 13:50: first Dimension after a fillet placed
  nothing in a slow live session); el466 ellipse drags: live is path-dependent (major-turn x1.90 vs our rim-through-
  pointer x1.74, rim-drag matches within 0.7%): needs live per-move states; ar466-3pt-inference already fixed (b466 old).
  B470: the takes are ~300 steps with 150 s of live waits: the app's 180 s UI-script watchdog kills them (core's fix in
  core-uip, not landed). My copies in vibex8 ~/tmp/skasm/ue470 have waits capped at 400 ms (~64 s). Our Sketch 2
  chip already reads "Face of Extrude 1" (only a deleted creator reads Missing Entity), field ok, title error; the Hole
  rename "M5x0.80 ↧ 12 mm" is core's.
  RUNNING vibex8 (slot queue, in order): b1200 (bu0ekpdwi, then ue470 in the same task), sf468 (bb8o2a825:
  label-dblclick, fillet-then-dims, fillet-status), b1040b (buu4y6bcg: cd458 x3, dd458 x2, asm453 x2: the 7 takes the
  hung b1040 never ran; its Xvfb died with its wrapper, run.py stopped 13:55). Logs /root/tmp/skasm/<name>.log end in
  UIPRDONE; states vibex8 ~/tmp/skasm/uip-<name>/. b1040 scored: 5/10 (rest above / fixed in bbbc4849).
  OPEN: cp465 s60 (capture asked), sf468 s44 (retake asked), dr454 hole-table + hover-over-a s54 (captures asked),
  el466 (needs live data), ASM-453 revolute 0.55 deg (b1040b), ta466/dr463 (b1200 on a fresh build; if they fail,
  probe the app), B470 rows (ue470).
  Mac tests: skasm-mac worktree, copy changed files, NOSHAPE_RB_HOST=ymini2 rb.sh; grep -v noshape-kernel@ first (kernel
  warnings flood). Scripts /root/skasm-scratch/bin (uipr3.sh), /root/tmp/skasm/mac-*.sh. Read narrow.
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
