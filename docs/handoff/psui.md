# psui (Part Studio UI): current state
Updated 2026-11-29 10:5x UTC (55eb9e97 checking; the rest queued after it). History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh …`
  (lead 11-28 07:4x; keeps load off vibe2's land queue). App builds and replays stay on vibe2.
- Builds and scenario runs on vibe2, one rb.sh at a time: `NOSHAPE_RB_HOST=vibe2 tools/tiers/rb.sh bash -c "$(cat script)"`
  (the script exports OCCT_ROOT=/opt/occt CARGO_PROFILE_DEV_DEBUG=line-tables-only TMPDIR=$HOME/tmp/psui); `git diff --name-only origin/main | xargs touch -c` first. ~/bin/slot
  only for suites, gates, timing pairs (DECISIONS 9e5b481d4). Scripts in /root/psui-scratch/run*.sh. The GPUI dialog matrix is
  `dialogs::the_dialogs_matrix_matches_live` (rows filter: DIALOG_ROW=…).
- Hosts (lead 11-27, vibex6 gone): builds and app/replay runs on vibe2 (with the land queue: one run of mine at a
  time); scenario shards and suites on vibex8 through `~/bin/slot <cmd>` (run-shards.sh points there, an-run.sh at
  vibe2 via slot). Nothing kept on vibex6 survives.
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

## STATE 11-29 12:4x (start here)
- Queue: 4dc1cd14 (the whole stack since 55eb9e97) QUEUED 10:42, not on main at 12:4x (origin/queue/psui-4dc1cd14). Local commit
  e61a827a00 (handoff) on top, not queued.
- UNCOMMITTED in the worktree (ps186 on the Mac, log /root/psui-scratch/resp/ps186.log: clippy part-studio-ui+scene+assembly-ui, full
  part-studio-ui lib, assembly-ui config; was running at 12:4x). Started BEFORE the measure mark edit, so menus.rs is not in it: re-run
  clippy (touch -c first). When green: commit (two or three commits), land.sh.
  1. PS-REGION-FIELD-PICKED-TINT (iso fixed): preview_keeps_part_look() = edit.is_some() && no preview_tool, so a new feature's bodies
     are drawn in their own part colour, lit as parts (live region-tint-1129: Part 2 gray #868686..#aaaaaa sides; hover-combined-1125
     6-new-PF). Dead FEATURE_PREVIEW branch + const removed (palette.rs, behaviors.rs, offscreen.rs comment). T1
     a_new_extrudes_picked_region_shows_through_its_gray_preview_in_iso_as_live (ps185: iso passed; Top/Bottom still off, ours
     (162,146,113)/(156,141,111) vs live #9d9483/#8b8271: left open in TICKETS, waits on REQUESTS 08:1x preview-shade-1129).
     ps185: 256 hover_matrix/preview tests passed with the change.
  2. qa UIS-ASM-CONFIG-ROW-MARK (P1): assembly_config.rs row name cell marked config_row:<name>. Tick after the rebase (row on main).
  3. qa UIS-MEASURE-PANEL-VALUE-MARK (P1): menus.rs render_measure_panel value div marked measure_value:<k> (axis rows
     "measure_value:<parent> <k>"). Tick after the rebase.
  TICKETS edited: PS-REGION row note; ASM-STANDARD-CONTENT-DEFAULT-ITEM note (ours already remembers last spec; live's first item
  ISO 4014 M12 x 100 Stainless, last-used check recording in live/psui/insert-retake-1129: change default only if fixed).
- NEXT P0 (qa 12:5x) FEEL-DIM-SELECTED-REF-LINE-YELLOW: live wf32 s42 (workflows-1122/32-sketch-edit-fully-defined s42.png, iso) selected
  leader is a soft line: darkest #847037 = (112,86,17) at ~0.83 over the face, ~1.5 px ink, never solid; ours solid (112,86,17) at width
  1.5 (sketch_mode.rs ~8015, colour pick(0x6f5610)). Tried SMOOTH + alpha 212 for selected: REVERTED, it would break
  hover_matrix_tests sk_a_dimension_line_is_lives_gold_hovered_and_selected (live 1123 DL-SS: a horizontal selected line's core #6f5610
  full in the normal view). So live's line is ~1 px AA (full on axis-aligned, soft on diagonals): try a thinner selected width (~1.0-1.1)
  or SMOOTH without alpha, keep both tests (add a GPU test on an iso slanted dimension: darkest ~#847037, no px within 14 of (112,86,17)
  beyond a few).
- Then: b19 + b20 replays (takes on main f2f7e222bf, 6c701dc3d6) once 4dc1cd14 lands and I rebase (b19run.sh copies are then not
  needed); live 09:4x answers in live/psui/feat19-followup-1129; cached_rows Mac check at plain main after the queue (lead orders below).
- Live answered 10:0x: insert retakes re-recorded (land with batch 21).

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
