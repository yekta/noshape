# psui (Part Studio UI): current state
Updated 2026-11-29 08:1x UTC (stack queued as 55eb9e97). History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 11-29 08:1x (start here)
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

## STATE 11-29 05:0x (older)
- QUEUED 04:5x as 1ecf4bb9 (8 commits: TICKETS cleanup, config undo, PS matrix, s4c, handoff); stacked on it and queued
  05:0x as a6dfbde5: 0d63faa961 origin in a mate field + handoff. Docs-only after it: s7e2 matrix close + this handoff. After they land with new SHAs: rebase --onto origin/main.
- config-undo-switch-a/-b replayed 05:2x on the branch (vibe2): 2/2, 44/44 states.
- LEAD ORDER 05:2x (after compaction): (1) the Part Studio hover matrix's remaining non-= cells (3 ✗: vertex / origin
  picked in Plane's field = core's PLANE-PICKED-VERTEX-RED; region picked in Extrude's field = PS-REGION-FIELD-PICKED-TINT,
  live REQUESTS 17:3x unanswered; 8 L), (2) the oldest open psui P1/P2 rows in TICKETS, tests on the Mac, (3) replay
  batch 18 when 92718028 is on main, (4) batch 19 (feature dialogs) from live is psui's.
- Then: depth batch 18 (skdim18-*, live 92718028, behaviours "Depth batch
  18") once on main; tell qa to rerun the "qa to rerun" rows (batch 13 view cube / sketch Ctrl+click / Origin kind,
  folder rows, measure, related, text geometry, section prompt) once 1ecf4bb9 is on main.
- CONFIG-SWITCH-UNDO-STEP DONE (834c6939c9, Mac ps162 green: clippy, part-studio-ui/app-core/drawing-ui filters):
  DocModel client_steps stack (push_client_change, ClientChange::Config, DocEvent::ConfigShown), config_panel.rs
  switch_config / show_config; os_select binds Undo/Redo keys to NoAction in "OsSelect"; test
  a_configuration_switch_is_an_undo_step_once_the_select_lets_go (test Workspace now runs doc Undo/Redo). Live takes
  config-undo-switch-a/-b queued by live as 0774bbfc: replay them once on main.
- PS matrix: origin picked in Plane's field = ✗ (red, core's PLANE-PICKED-VERTEX-RED; ps160: hovered #ffc685, selected
  #ffa90a ≈ live). 103 =, 0 ?, 3 ✗. PS probe deleted.
- ASSEMBLY 4 CELLS (live asm-matrix-recheck-1128 + asm-rehover-pick-1129): s1f =; s4c fixed (e487b5d5ac: the square
  behind a selected mate's glyph opaque #d8d7c1, #e2ce8a sel+hovered; not a rim); origin field-hovered fixed (0d63faa961:
  nothing lit, h.origin's hover flag only in context). s7e2 = (live's retake, asm-rehover-pick-1129 "Retake": the
  re-hovered pick keeps yellow; recheck (3)'s blue was Part 3's coplanar face). Matrix 96 =, 0 ✗, 2 L. ASM-PICK-LOOKS-1128 ticked.
- After the lands: check main CI Windows (gh run list --workflow ci.yml --branch main; gh run view <id> --log-failed):
  sketch_clicks_toggle_and_ctrl_opens_the_menu_as_live should pass; the conic round failure is core's. Tell qa to rerun
  the rows ticked "qa to rerun" (batch 13 view cube / sketch Ctrl+click / Origin kind; folder rows; measure; related;
  text geometry; section prompt).
- Origin selection: ui.origin_selected, select_origin(replace), scene OriginLook (Hovered/Selected #ffac12/Picked
  #ffc417); hidden ghost asm_scene::ghost_hidden; picked edge/corner via shader PICKED|SELECTED (#ffc20e) and
  ui.pick_on (the hovered edge shown when the inference snaps to its end); menus.rs close_context_menu_in + ui.menu_focus.
- qa rows: VIEW-CUBE-OUTLINE-TURNS-TO-HIDDEN-FACE and VIEW-CUBE-FACE-TWICE-OPPOSITE fixed in fa57c80da0, FL-FOLDER-SUPPRESS-STATE /
  UIP-FOLDER-EXPANDER-TARGET / FL-SUPPRESSED-MULTI-MENU in 41d8fa3996 (both queued): tell qa to rerun after the land.
  FL-DROP-ON-FOLDER-ROW waits on live (REQUESTS 18:1x).
- New rows from qa (20:2x, 20:4x), after the matrix: P2 SKETCH-USED-RELATED-ROW-HIGHLIGHT (a used edge clicked in
  Sketch 2 marks Extrude 1's row related in live), P2 CONFIG-SUPPRESSION-COLUMN-UNSUPPRESSED (live column "Extrude 2 ›
  Unsuppressed", boxes checked = unsuppressed; ours "Suppressed", inverted), P3 SKETCH-TEXT-GEOMETRY-STATE,
  CONFIG-SWITCH-UNDO-STEP, SECTION-VIEW-PROMPT-TOAST, SKETCH-STATE-UNDER-CREATE-VARIABLE. qa replays a6ff91f6 (fl-* +
  asm-standard-content-edit-instance) on d50fa66e7.
- Live batch 15 (speed of maker actions, behaviours "Depth batch 15", live/speed-1128): later, compare ours (face hover
  150-190 ms first, Extrude/Fillet pick→preview, ✓ commit, rollback, tab open) with part-studio-ui latency_tests; a
  ≥100 ms and ≥2× gap is a P0.
- fl-folder-drag-feature-in: live's drop onto the collapsed folder row changed nothing, ours puts Sketch 3 in
  (behaviours 14515 says in). No code; asked live (REQUESTS "psui 11-28 18:1x"). Compare a take with
  /root/psui-scratch/cmp.py <take> <steps> <keys> (from the worktree) after
  `ssh vibe2 'cat ~/tmp/psui/ps122/a/<take>.json' > /root/psui-scratch/resp/<take>.ours.json` (quote the ~).
- PS-REGION-FIELD-PICKED-TINT (P2 ✗, next once live answers REQUESTS "psui 11-28 17:3x"): region picked in Extrude's
  field from Bottom: ours #91acbd → #a5a791 (warm selected tint over the face; behaviors.rs "Any other feature's
  picked face under its preview takes a warm tint"), live #93aec0 → #758289. Test parked in
  /root/psui-scratch/region_field_picked_from_bottom.rs. Matrix `?` left: origin in Plane's field.
- Batch 13: right-drag takes wait on live's retakes (REQUESTS "psui 11-28 16:4x"). SKETCH-START-ON-AXIS-EXTRA-VERTICAL
  (skasm) and PS-ORIGIN-ROW-REPORTS-VERTEX (psui P3, report-only) filed.
- Open psui P2s left: PS-REGION-FIELD-PICKED-TINT and SKETCH-DIM-CIRCLE-RIM-TOP, both waiting on live.
- Live still to answer: asm-mate-connector-realign retake.
- Open rows waiting on live: Apply export rules (05:3x/06:0x), Realign retake (09:3x), SKETCH-DIM-CIRCLE-RIM-TOP
  (11-27 20:4x), SECTION-VIEW-EDGE-PIXEL-SIDE. PICK-FACE-OVER-NEAR-EDGE needs renderer depth, P3.
- Section view (fd74228711): dialog fields are ui-script `field:` targets; a Parts list row goes into Items when
  active (selected till ✓), ignored with Section planes active; T1 a_part_row_goes_into_the_section_dialogs_items_field.
  ps78: section-view-exclude-part, -include-tab-part 7/8 (s2 hint: live 09:2x: a pick within ~0.6 s keeps it; a take race); SECTION-VIEW-NEXT-FIELD ticked.
- ps79 (to-verify rows): 12/17; ticked SWEEP-PART-FACE-PROFILE-ADD, MEASURE-READOUT-SKETCH-REGION,
  FULL-ROUND-EMPTY-FIELDS-RED, LOFT-PROFILE-PICK-SKETCH-REGION, ASM-DIALOG-FLIP-TOGGLE-NAME. The other 5 (09:3x):
  pattern boss takes = core's evaluator: FEATURE-PATTERN-BOSS-NOREAPPLY (core) filed; Sweep thin s7 (Trim ends on: ours
  sweeps, live fails) = SWEEP-THIN-EDGE-NO-TRIM's kept difference (parity rule); asm-mate-connector-realign s4 = an odd
  11-14 take (every other take focuses the revealed query field, as ours): retake in REQUESTS 11-28 09:3x.
- 10:1x: EXPORT-REMEMBERED-START done in the runner (per-format "STL"/"STEP" seed blocks, export toast copy name; ps82
  5/6, the 6th = Apply export rules). DIALOG-TAB-CLICK-KEEPS-FIELD-FOCUS verified (ps79). PICK-FACE-OVER-NEAR-EDGE: f558a0cb64
  on main; split-face-ok s7 still picks the edge (our edge end shows ~1.3 px into Part 2 under the edge depth bias, the
  rounded click lands 5.0 px off); a strict reach breaks live's 5 px hold (render test): renderer-depth fix, P3, open.
- Crate tests now on the Mac slot (NOSHAPE_RB_HOST=mac, /root/psui-scratch/resp/ps75.sh pattern); replays on vibe2.
- 4562f16f's content: Export remembers individual files; Measure panel reported to ui-parity; no-material notice once
  per measured set; flash_seq toast timers (ps68 rerun 30/30, 124/124; tickets ticked).
- ps69 maker set: 7/13 match; the 6 that differ all have TICKETS rows (SKETCH-COINCIDENT-FREE-LINE-SLIDES,
  SKETCH-TANGENT-ARC-SPAN (skasm), SKETCH-DIM-CIRCLE-RIM-TOP (psui, waits REQUESTS 11-27 20:4x), UIP-COMPARE-*,
  extrude-offset-ring recorder owner). Nothing new.
- Export left open: Apply export rules live off (REQUESTS 05:3x/06:0x), EXPORT-REMEMBERED-START (Millimeter),
  export-step-spline-part s4 derived tolerances (same remembered class), import toast timing (REQUESTS 04:1x).
- Verified before: ps55 config 7/19; ps56 33/50 681/828; ps57 export 30/38; ps60 custom-deviation, chordal-zero,
  file-name-blank, stl-download match. Left for live: REQUESTS "psui 11-28 01:5x", "04:1x", "05:3x";
  EXPORT-REMEMBERED-START (Units Meter vs live's remembered Millimeter).
- Diff per state: scp 'vibe2:tmp/psui/psNN/a/*.json' /root/psui-scratch/psNN/, then
  `python3 /root/psui-scratch/bin/alldiffs.py /root/psui-scratch/psNN <names…>`.
- Commit-order lesson: cherry-picking TICKETS commits onto a newer main union-merges qa's rows twice: grep each ticked
  id's count before land.sh.
- Open (not live-backed): redo of the step before a Properties rename loses the rename; ask live before changing.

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
