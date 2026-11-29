# psui (Part Studio UI): current state
Updated 2026-11-29 10:5x UTC (55eb9e97 checking; the rest queued after it). History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh …`.
- App builds and replays on vibex9 (lead 11-29 13:00; vibe2 is the land queue's alone): `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
  bash -c "$(cat script)"` until the rb-hosts change (psui* → vibex9) lands; replays through ~/bin/slot there, ≤3 apps, ≤90 min per
  ticket. The script exports OCCT_ROOT=/opt/occt CARGO_PROFILE_DEV_DEBUG=line-tables-only TMPDIR=$HOME/tmp/psui;
  `git diff --name-only origin/main | xargs -r touch -c` first. Scripts in /root/psui-scratch/run*.sh (b18/b19 scripts still name
  vibe2 paths: point them at vibex9). The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
- Land only with `tools/tiers/land.sh` (`--status` for results). Start an rb.sh run, wait until it builds (its sync
  done), then land.sh: land.sh's rebase during an rb.sh sync breaks that build.
- Live: Chrome on :107, CDP 127.0.0.1:9333, helpers /root/live-pw; captures are asked of live2 in
  onshape-research/live/REQUESTS.md (dated `date -u`). Recorded behaviour: onshape-research/live/behaviours.md.
- Private documents: work on a mode-700 copy in ~/tmp, delete it after.
- GPUI tests: platform keys as "secondary-…"; marks (`ui_script::mark`) only record while a scenario runs, so tests
  find controls by `debug_selector`.
- psui owns docs/parity/interaction-feel.md (the feel matrices; all matched as of 11-15): keep it current.
- A new menu label needs its line in crates/ops/src/coverage.rs (`cargo test -p noshape-ops --test all coverage::`).

## Tools (/root/psui-scratch)

- `uip-some.sh <out> <names…>`: release build on the rb host, then the named ui-parity scenarios on one Xvfb (:392).
  Run: `NOSHAPE_RB_HOST=vibex7 tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/ngyekta/… paths). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## STATE 11-29 19:4x (start here)
- RE-LAND: 9cf9e432 FAILED 17:59 (conflict: skasm's 896d2a9901 carried from their cad81cb6, landed as dce7fa60fc). Fixed: hand
  rebase on origin/main dropping it (backup branch psui-pre-rebase-1129b), clean, 60 psui commits, no skasm.md, no duplicate
  TICKETS rows. Pre-rebase the full part-studio-ui lib passed on the Mac (834/0). Post-rebase ps219 (scene + psui + asm-ui + app-core,
  Mac, /root/psui-scratch/resp/ps219.log) RUNNING. When green: set the uncommitted work aside (`git stash push -u -m psui-sec-face`,
  capture the sha, apply by sha after), then land.sh. Lead told 19:1x. Lead suggests splitting future lands smaller.
- In the stack (beyond the 17:1x list): cc486499c2 cached_rows root cause; e99db319a3 region chips; 3db2c35b35 Section prompt is a
  5 s info bubble (live chk21-section-exclude: gone by 6.9 s with no pick) + runner counts a first step's toast from its `ti`
  (spline-part-front, two-planes now match); f9316d2ee8 edge clicked into Section planes -> ray half a px above the pointer, nearest
  face (T1 a_section_pick_on_an_edge_takes_the_face_above_it; an exact-on-edge ray misses the top face's triangles).
- cached_rows at plain origin/main 699a5b64ed: passes (Mac ps214). Told the lead.
- sec23 replay (vibex9, f9316d2ee8 build): pick-edge still Front (5/6): the real click's GPU pick is already the FRONT FACE (buffer
  reads 0.5 px below), so the edge path never runs. UNCOMMITTED fix: section_field_pick also takes PickKind::Face picks through the
  half-px-up ray (keeps id if the ray finds nothing); T1 extended (front face's pick on the edge -> top). sec24 replay of it RUNNING
  (vibex9, resp/sec24run.log, prints SEC24-DONE). Needs a Mac section run too (ps215.sh = `-- section`).
- NEW qa row SKETCH-USED-BOX-SELECT (P2, qa 19:4x): the box itself works (2 = live); every diff is AFTER the sketch's ✓: live keeps
  the sketch's selected entities selected (SKETCH_ENTITY, owner "Sketch 2"; all 6 used22 takes, no live counterexample among takes
  that close a sketch). UNCOMMITTED fix in mod.rs accept_edit: ed.selection -> self.selection as Reference::SketchEntity before
  leave_sketch (finish_sketch's Extrude path overwrites it after, unchanged). T1 a_sketchs_selected_lines_stay_selected_after_its_check
  (sketch_ui_tests.rs). Run the full part-studio-ui lib (other tests may expect an empty selection after ✓), then commit, replay used22-*.
- After the land: tick FLOW-REGION-UNDER-FACE-PICK fixed row, UIS-ASM-CONFIG-ROW-MARK, UIS-MEASURE-PANEL-VALUE-MARK,
  REVOLVE-AXIS-REFILL-ADVANCES, EXTRUDE-REMOVE-MISS-OK; tell qa to re-score flows 24/36 + wf 32 s42 (P0) and the section takes.
- Live batches 23/24 on main, 25 queued (hist25-*): qa scores; take psui rows as filed.

## STATE 11-29 14:5x (older)
- RE-LAND (P1): 10141891 / a6dfbde5 / 1ecf4bb9 FAILED 14:12 (rebase conflict with skasm's queued cad81cb6 in
  hover_matrix_tests.rs). Rebased the whole stack (54 commits) onto origin/queue/skasm-cad81cb6: skasm moved the
  dimension test into `dimension_line_cell(cx, m: &Matrix, line_at, place)` (+ sk_a_dimension_on_a_face_is_gold_as_on_a_plane);
  kept my 0.28 point, at_83 soft/full checks, `m` not `&m`, `z` not `0.`. Risk: soft>=8 && full==0 now also runs on
  skasm's face cell.
  Running: hover_matrix on the Mac (task bmfvehdc7, /root/psui-scratch/resp/ps206.sh -> ps206.log, filter
  `ui_tests::hover_matrix::`; `hover_matrix_tests::` matches nothing). Green -> land.sh (cad81cb6 on main or still queued:
  land.sh rebases on main). Red on the face cell -> loosen for it or measure its own point.
  Mac target: gpui-base was cleaned (a TaskStop mid-build left broken incremental objects: link error _anon...).
- EXPORT-APPLY-RULES-DEFAULT (P2, qa 1695419fc8): FIXED in 8ad611460f (in the stack): the row's ui_state label is
  "Apply export rules to contents View export rules" (live's); live's account remembered it off (first time is on, ours
  too), so the take's remembered has "Apply export rules to contents": false and run.py remembered_export maps it and
  "Export unique parts as individual files". Tick the row once the stack is rebased on main (qa's row isn't in it yet).
- SECTION-VIEW-EDGE-PICK-PLANE (P2): open. The message half needs nothing: live's prompt is a toast gone ~6.5 s after
  the Section view click in all 25 takes (MSG at 6.3/6.5 s, gone at 6.8+, pick or not); run.py already masks ours
  (TOAST_MS from step 0's t; pick-edge step 1 is 4421 ms later). Left: Top vs Front at the edge click [1145,506]
  (live hover JHK = top). Hypothesis: live hit-tests at the exact CSS point, ours samples the pick pixel's centre
  (+0.5 px, below the edge line -> Front). Check our pick-buffer sampling vs the projected edge before changing.
- cached_rows regression (P1, after the re-land): the features Slice is never re-rendered after the first regen
  (ade notify reaches Slice 18 = features, but no re-render until the edit; true at dc401 too, test passed only
  because nothing redrew). d2150's edit triggers 3 renders with planes 123 -> row keys change. Debug patch:
  /root/psui-scratch/resp/dbg2.patch (mod.rs, sketch_ui_tests.rs, cached_slice.rs, vendor gpui-pre app.rs/window.rs
  NOTIFY/INVALIDATE prints, enable with NOSHAPE_DBG_NOTIFY=1, script ps202.sh). Suspect App::notify's live_invalidators
  (tracked_entities) empty for the slice -> no window invalidation. Revert all debug before committing.
- feat19 replay (b2rj5ag7i, seed19run.log): built 14:05, waiting for a vibex9 slot.
- qa: ERR-MISSING-SELECTION verified (no action).

## STATE 11-29 13:3x (older)
- Queue: d6b28a51 QUEUED 13:2x (51 commits, carries 4398be3b below): 8709950cb5 dimension strokes at live's 83 % core (alpha 212),
  1.45 px plain / 2.0 lit, SMOOTH (live 1123 raw/mx: black #272829, #aa8b38, #857037 are #705610 etc. at 83 %, only arrowheads full;
  our lines already blend in sRGB); test sk_a_dimension_line_is_lives_gold_hovered_and_selected (point 0.28 along, r 6) passes on
  the Mac. d6b28a5141 seeds: 12 feat19 Fillet/Chamfer takes start with live's remembered values. After it lands: tick
  UIS-ASM-CONFIG-ROW-MARK, UIS-MEASURE-PANEL-VALUE-MARK, REVOLVE-AXIS-REFILL-ADVANCES, EXTRUDE-REMOVE-MISS-OK; tell qa (flows 24,
  36, 32 s42 recount for the P0); report the land to the lead.
- Running: vibex9 replay of the 12 seeded feat19 takes (/root/psui-scratch/resp/seed19run.sh, log seed19run.log, prints
  SEED19-DONE): if fillet/chamfer match at step 1, tick FEAT-STICKY-FILLET-CHAMFER; else fix forward.
- Running: cached_rows_stack_in_a_long_list once on the Mac at plain origin/main 86526b68 (temp worktree
  /root/psui-scratch/mainwt/psui, same basename so it shares ~/agents/psui/target; log resp/ps191.log). Fails there too -> make it
  deterministic (P2); passes -> it's my branch. Afterwards `git worktree remove /root/psui-scratch/mainwt/psui`, and touch -c my
  diff before the next run in my worktree (the shared src dir now holds main's files).
- qa hasn't filed batch 19/20 rows yet (both queued on vibex9).
- 14:3x cached_rows_stack_in_a_long_list: passes at main 86526b68 and at dc401a28ca, FAILS from d2150e8221 (config switch undo
  step) on, deterministic (106 of 120 kept; rows 0-13, the visible ones). Cause found so far: the features Slice renders once
  before the first regen (row_ctx.planes empty, 3 display planes) and NOT again after the regen lands (123 planes) until the
  dialog opens, so the visible rows' keys change then (row_ctx.planes flips). Not the test wrapper's Undo/Redo listeners
  (removed: still fails), not os_select bind_keys (once per app). Even notify+draw after idle doesn't re-render it.
  Running: same RFL log at dc401 (resp/ps199.log, --nocapture) to compare. UNCOMMITTED DEBUG in my worktree: eprintln "RFL render"
  in mod.rs render_feature_list and RFL/STALE lines in the test: `git checkout crates/part-studio-ui` before any commit.
  Queued d6b28a51 will likely fail on it: fix forward (P1, the land), then report.
- seed19 replay restarted on vibex9 13:5x (task died with the session once).

## STATE 11-29 13:1x (older)
- Queue: 4398be3b QUEUED 13:1x (47 commits, carrying 99fd3cf9 and 4dc1cd14): region tint iso fix; qa P1 marks config_row /
  measure_value; dimension lines 1.25 px SMOOTH (P0 FEEL-DIM-SELECTED-REF-LINE-YELLOW partly: next an sRGB-space alpha for SMOOTH
  lines, our linear blend leaves too many full px); a chip's × no longer disarms the refill advance (live feat19-followup-1129; the
  graphics toggle-off and the assembly mate dialog keep rule 6); a Remove that misses commits on ✓; ASM-STANDARD-CONTENT-DEFAULT-ITEM
  ticked. After it lands: tick UIS-ASM-CONFIG-ROW-MARK, UIS-MEASURE-PANEL-VALUE-MARK, REVOLVE-AXIS-REFILL-ADVANCES,
  EXTRUDE-REMOVE-MISS-OK; tell qa (flows 24, 36, 32 s42).
- ps186: full part-studio-ui lib 823/824 on my branch, only cached_rows_stack_in_a_long_list (106 of 120): the lead's check at PLAIN
  main still to do (after the queue).
- NEXT P1 FEAT-STICKY-FILLET-CHAMFER (no infra yet; prefs.rs has InsertMemory/StdMemory as models): a FeatureMemory in
  noshape_ops::prefs (per account), written on a new or edited feature's ✓ (not Esc), applied when a new dialog opens: fillet radius
  (the value, not the expression), chamfer distance (angle untouched), draft angle, hole standard + size; not extrude/revolve/shell.
  The batch 19 replay then needs the remembered value as part of each take's start (live: the previous take's).
- Region tint Top/Bottom still off (ours (162,146,113)/(156,141,111) vs live #9d9483/#8b8271): waits on REQUESTS 08:1x preview-shade-1129.
- Then: batch 19/20 rows as qa's replays score them (qa queued both on vibex9); live 09:4x answers in live/psui/feat19-followup-1129.

## STATE 11-29 10:5x (older)
- Land: 55eb9e97 (the 08:1x stack) CHECKING in the queue since 10:37. Everything after it rebased on main 10:4x and queued with
  land.sh 10:5x (carries 55eb9e97): handoffs, b19 tickets, 45188a1aba arrow + Revolve face handle, 1b2f1a9b6b Insert copy, ticket notes.
- Done 10:xx: (1) FEEL-CORNER-BREAK-VERTEX-PICK arrow: manipulators drawn SMOOTH, idle core 2.0 px, shaft +0.5 px; T1
  an_idle_arrows_shaft_is_antialiased_as_live; field_edge_spline_picked's warm count skips px on the white-#ffa90a blend line (the
  arrow's AA edge). (2) Revolve face angle handle at face_anchor (T1 a_revolved_faces_angle_handle_sits_at_the_faces_middle, y −10 right).
  (3) ASM-INSERT-PART-ROW-PENDING-LISTED: ui_state lists a second copy from the row click (the at-✓ rule came from REST takes).
  Mac ps182 full part-studio-ui: 820/822; ps183/184 targeted all pass, clippy clean.
- Mac-only (?) failure: sketch_ui_tests cached_rows_stack_in_a_long_list "106 of 120" (twice, ps182/ps183); my diff doesn't touch
  the row cache. If the queue fails on it, dig (feature_row_key: slot / planes-by-feature counts during Plane 120's preview).
- Batch 19 (takes from live 6c496cf9c1, not on main): 27/48. Kit /root/psui-scratch/b19run.sh, out b19/, viewer b19steps.py. Rows
  "psui 11-29 09:4x": MANIP-DRAG-FOCUS half fixed (Extrude remove = a crossing box ours fills with 3 faces, live none: open);
  REVOLVE-CONTAINED-ADD-NOTE = core's NO_GEOMETRY_CHANGE for an Add inside (oracle E9) vs live none for a face's own revolve:
  live asked; RELATED-ROWS-MERGED-FACE needs core's display to carry a merged face's other parents; FEAT-STICKY, EXTRUDE-REMOVE-MISS-OK,
  REVOLVE-AXIS-REFILL-ADVANCES wait on live (REQUESTS 09:4x).
- Live asked: 08:1x (preview shade, region tint), 09:4x (sticky, Remove ✓, advance), 10:0x (retake asm-insert-config-large-ok /
  place-twice-ok; Standard content default item for qa's ASM-STANDARD-CONTENT-DEFAULT-ITEM; contained Add messages).
- LEAD 11-29 10:5x orders, in turn: (1) the region tint ✗ (PS-REGION-FIELD-PICKED-TINT: our Extrude preview's per-view shading vs
  live's; live/psui/region-tint-1129/index.md; preview-shade-1129 asked in 08:1x); (2) live's answers to REQUESTS 08:1x / 09:4x / 10:0x
  as they come; (3) the b19 replay once it's on main. Also: once the queue is through (4dc1cd14 QUEUED 10:42), run
  cached_rows_stack_in_a_long_list once on the Mac at plain origin/main; main's macOS CI passed it at 04a67bf262, so if the Mac host
  fails it too, make it deterministic (fixed window size and text metrics), P2, not a land blocker.

## STATE 11-29 08:1x (older)
- Land: land.sh 08:1x QUEUED 55eb9e97 (log /root/psui-scratch/resp/land177.log) the whole stack: mass button 41708df123 + clippy
  463f5e941b, TICKETS dedupes, runner rules 60994d1e1c + 8f8e339e34, b18 tickets 26321aab0e, hover-matrix-1129 1601c74668,
  autocomplete 71bfcb8a0d, Configure toast 703f1e780c. The queue on vibe2 was hours deep (my 1ecf4bb9 / a6dfbde5 /
  10141891 / 60994d1e jobs still pending at 08:00). The lead reports lands; never poll.
- Hover matrix (docs/parity/part-studio-hover-matrix.md): 111 =, 3 ✗, 0 L of 114. Mac ps175: 289 hover_matrix + plane
  tests pass. Fixes: rolled back (rollback_index < features.len(), no dialog) a SketchRegion doesn't preselect
  (behaviors.rs rehover; the click uses the GPU pick, still selects); PLANE_PICKED_FILL #fad082 @0.4 (palette.rs; overlay
  blends in sRGB, not linear: fits feel/mirror (247,232,202) and 1129's #f0e3c6 over #e9eff4). Test
  rolled_region_hovered_lights_nothing_and_its_click_selects uses its own start (Sketch 3 circle r12 at (-30,-20), spot
  (-24,-20), Sketch 4 after the bar) because SK_CENTRE is the circle's centre POINT, not its region.
- PS-REGION-FIELD-PICKED-TINT still ✗ (numbers in TICKETS; ps173/ps174): live centre #ae9b79 iso / #9f9685 Top /
  #88806f Bottom, no centre dot; ours iso centre (112,131,141), interior #969178..#a8a891; Top #8d8466 + grey dot
  (154,154,155); Bottom #94886a + dot (153,153,153); our rim #ffa90a 234 / 306 / 306 px (live 264 / 216 / 208). No
  single tint fits Top and Bottom: our Extrude preview's shading by view differs from live's, so the preview look comes
  first (maybe ask live for the preview with nothing picked). Test set aside: /root/psui-scratch/region_field_picked_tints.rs.
- Configure toast (qa CONFIG-PARAM-ADDED-TOAST, TICKETS 2664e6d9c8 on main): fixed 703f1e780c (ui.configure_note:
  stays after ✓, cleared on cancel); tick the row after the land rebase (the row isn't in my tree yet).
- Autocomplete (var_complete.rs): after a number, first-letter functions only for the default unit (mm/deg) or an
  unmatched word ("1abc" → abs(); "3 cm" → cm only (skdim18-typed-unit-cm/-ft/-angle-rad).
- Batch 18 (/root/psui-scratch/b18, all 39 + mass copied; run.log score 23/39 on main's runner): 13/24 compared differ-free with
  the runner rules. Filed (TICKETS "psui 11-29 06:5x"): skasm SKETCH-FIRST-RADIUS-SCALES, -FIRST-CIRCLES-DISTANCE-SCALES,
  -FIRST-ORIGIN-DISTANCE-PIVOT, SKETCH-DRAG-FREE-CORNER-WIDTH-ONLY, SKETCH-ANGLE-REFLEX-BEHIND-VERTEX; runner P3 for
  typed-variable-expr (drawn size carried into scaled geometry). Open: delete-horizontal-glyph isn't replayable (live
  ticked Show constraints in live-only steps; ours never shows the glyph): ask live for a replayable toggle or drop it;
  matrix-circle-circle s19: live's box shows 25.05823 (centre distance) while its value is 32.768 (far rims): qa's
  circle-rims follow-ups (live 7aa37d32a0) cover it; dblclick-click-away and point-line-order wait on live REQUESTS
  "psui 11-29 06:3x" (not answered at 08:00).
- NEXT: tick CONFIG-PARAM-ADDED-TOAST; batch 19 replay (feat19-*, 48 takes, behaviours "Depth batch 19") via uip-some.sh on
  vibe2; live's click-away answer → fix; region tint after the preview look.

## STATE 11-29 06:4x (older)
- Queued (land.sh 06:3x, after a clippy fix 463f5e941b): mass button/dialog 41708df123, TICKETS dedupe, ASM-MASS-PROPERTIES-BUTTON
  ticked (replay mass-properties-asm-two-instances 5/5 match), runner angle rule 60994d1e1c. Unqueued: 8f8e339e34 (runner:
  clicked radius 2 px, Diameter readout 4 px, angle whole on one side). The lead reports lands; never poll.
- UNCOMMITTED, untested: hover_matrix_tests.rs: live hover-matrix-1129 cells (transparent SPLINE_EDGE / CYL_SILHOUETTE in both
  transparent tests; rolled_silhouette_*; b3_cell_with(rolled) + b3_rolled_alike! origin/connector/plane/region;
  rolled_region_hovered_lights_nothing; field_plane_hovered / field_plane_picked (#f0e3c6)); region_field_picked_tints (live
  region-tint-1129: centre #ae9b79 iso / #9f9685 Top / #88806f Bottom, rim #ffa90a). Mac run ps172 (bszd9vsnm, log
  resp/ps172.log; module path is hover_matrix::, not hover_matrix_tests::). Fix what fails (failures = our look ≠ live:
  fix the look, not the test), then update docs/parity/part-studio-hover-matrix.md (8 L → =, region ✗ if fixed) and land.
  PS-REGION-FIELD-PICKED-TINT (TICKETS 82): our picked region fill PICKED_REGION #cd9d3c @0.34 (scene builder.rs ~1550);
  live = rim + the preview through it, no amber tint; on Part 1's bottom flat #758289.
- Batch 18 replay running on vibe2 (bildfj3v9, out vibe2:~/tmp/psui/b18, run.log; copy json to /root/psui-scratch/b18 and
  recompare with `python3 tools/ui-parity/run.py --compare-only --out /root/psui-scratch/b18 <names>`; step viewer
  /root/psui-scratch/b18steps.py <name> lo hi key.path,...). 22/39 done at 06:40. Triage so far:
  - match (with runner rules): mass, angle-previews, angle-text-drag-quadrant, delete-dimension-frees, delete-line-takes-dims,
    diagonal-text-drag-switch, diameter-text-drag-around, line-diag-previews, matrix-circle-alone, matrix-line-diag,
    matrix-point-line-order.
  - skasm tickets TO FILE (solver): (1) first dimension = RADIUS scales the whole sketch (arc-and-circle-kinds: ×1.2105 about the
    origin; ours returns early on radius and on a non-point external, the X axis); (2) first dimension = horizontal distance
    between circles scales all, radii too, about the geometry's box centre incl. radii (circle-circle-previews); (3)
    drag-defined-vs-free: dragging the free corner of a width-only rectangle (30,20)->(40,30) moves nothing in ours (live
    height 30.15); (4) matrix-angle: placed behind the vertex live 315° (reflex), ours 44.8 (sector_angle in scene
    sketch_mode.rs ~9618 gives ≤180; needs reflex Angle values in the solver).
  - waiting on live REQUESTS "psui 11-29 06:3x" (click away from a dimension box: applied or kept; Esc after): dblclick-click-away
    (live commits 45 on a click that selects the Front plane), point-line-order step 36 (live's one Esc ends the tool).
  - open: delete-horizontal-glyph (px click (1361,543) misses our glyph: rerun with shots and find ours); matrix-circle-circle
    (live's box shows 25.05823 centre distance while the dimension is 32.768: likely a live defect → ask the lead).
- Then batch 19 (feat19-*, 48 takes, behaviours "Depth batch 19") is psui's.

## STATE 11-29 06:1x (older)
- Branch rebased 06:0x onto origin/main a4110b479e (batch 18 on main); the queued 1ecf4bb9/a6dfbde5/10141891 work is in it, not yet
  on main. Unqueued on top: 02e690badd TICKETS dedupe (dropped 5 open copies left beside newer rows: EXTRUDE-PRESELECTED-SKETCH-FILLS-HOLE,
  SKETCH-DRAG-FILLS-HOVER, PS-PARTS-ROW-TOOLTIP-PITCH, IMP-FACE-APPEARANCE-ROWS, ERR-MISSING-SELECTION; the P0
  FEEL-DIM-SELECTED-REF-LINE-YELLOW row marked "to verify by qa's wf32v step 42") and 41708df123 ASM-MASS-PROPERTIES-BUTTON
  (assembly bottom-right buttons wrapped in crate::ui::with_tip, so "button:Mass properties" resolves; ui.mass_state = the
  dialog as live's recorder reads it, 21 fields, in other_dialogs; no-material bubble -> page message via AsmMassUi.warning_shown;
  its Instances field not the focus). Mac ps170 green (clippy, assembly-ui `mass` 3/3). vibe2 replay mass2: dialog matched,
  only message/focus differed (both fixed after). Untick ASM-MASS-PROPERTIES-BUTTON once b18 shows the scenario matching.
- RUNNING 06:0x: vibe2 replay of mass-properties-asm-two-instances + batch 18 (38 skdim18-*, names /root/psui-scratch/b18-names.txt),
  log /root/psui-scratch/resp/b18.log, out vibe2:/home/ngyekta/tmp/psui/b18. Next: triage batch 18 diffs (behaviours "Depth
  batch 18"), file tickets / fix psui's, then land everything (read diff --stat, TICKETS duplicates first).
- Waiting: PS matrix ✗ vertex/origin picked in Plane's field = core's PLANE-PICKED-VERTEX-RED; region in Extrude's field = live
  REQUESTS "psui 11-28 17:3x" (unanswered); the 8 L cells asked in REQUESTS "psui 11-29 05:3x" (transparent spline/silhouette,
  rolled-back silhouette/plane/origin/connector/region, a plane in a field). FL-DROP-ON-FOLDER-ROW (18:1x), SKETCH-DIM-CIRCLE-RIM-TOP
  (11-27 20:4x), SKETCH-ISO-ORIGIN-ALIGN (11-27 16:22) all wait on live. P3s left: SECTION-VIEW-EDGE-PIXEL-SIDE (sub-pixel tie),
  PICK-FACE-OVER-NEAR-EDGE (renderer depth), ASM-INSERT-EMPTY-PLACEMENT (kept: Parasolid box). Batch 19 (feat19-*) recording: psui's.

## EARLIER
- sketch-tool-insert-image s3: retake asked (REQUESTS "psui 11-27 15:42").
- frame-corner-coped-limit s5 and the other focus disagreements: retakes asked in REQUESTS "psui 11-27 06:2x".

## NEXT
- qa's diffs from live's option-combination batches as filed; interaction-feel rows to verify (archive 11-27).

## Agents

- skasm owns the hover matrix's sk/* cells (lead 11-22); psui the 3D / Part Studio cells.
- Agent ids: ONLY in /root/lead-scratch/roster.md (lead rule 11-19); read it before every message_agent, never copy ids
  into notes. Context cap 200k (user 11-19).
- P0 sketch-vertical-key: matches live on green f6f8069f, 10 of 10 states (qa 11-20).

## Open decisions

- None.
