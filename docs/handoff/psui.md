# psui (Part Studio UI): current state
Updated 2026-11-29 02:2x UTC (28930f37 queued; drag16 fixes uncommitted, runs going). History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 11-29 03:2x (start here)
- 3eb2766e and 28930f37 LANDED (main 97cae1ea81). drag16 QUEUED 03:0x as 238264f2 (8 commits: held sketch drag
  state, Transform owning-part preselect, ours_from/ours_to, run.py box_selection_order, asm rel_px scaled 1.1205).
  qa armed: qa-ps3eb, qa-ps289 (28930f37's 6 takes), qa-dep16 baseline / qa-dep16b after 238264f2 is green.
- Committed after the queue (land with the next batch): TICKETS union cleanup (17 open copies + 1 repeat dropped),
  UIP-ASM-INSTANCE-ORDER ticked (imp1 replay: no order diff; asm-free matches with the scaled drag).
- drag16 score 19/35, 475/579 (+ asm-free now = 20/35). Left: 7 asm = ASM-MATE-FIRST-PICK-MOVES; sk rows filed for
  skasm (TICKETS "psui 11-29 02:3x"); sk-dimension-text = live's import toast. Rescore:
  `python3 tools/ui-parity/run.py --compare-only --out /root/psui-scratch/d16b $(cat /root/psui-scratch/drag16-names.txt)`.
- LIVE ANSWERED (lead 03:2x: close the 4 asm ✗ cells, then open rows): live/psui/asm-matrix-recheck-1128/index.md
  (1) s1f: after a drag's release the face under the still pointer is lit at 0.2 s (2463 px #ffc685), stays.
  (2) s4c: selected mate's glyph hovered: the square's rim #d8d7c1 (92 px) -> #e2ce8a (102 px), same size.
  (3) s7e2: top-level part's picked fill #e0b820 -> #88b8d0 when re-hovered (fixed or free); a part inside Sub keeps
  its fill. CONFLICTS with mc-infer-1122 picked-asm (two parts, no mates: keeps yellow; test assembly_feel_tests ~1088
  asserts it) -> asked live REQUESTS "psui 11-29 03:1x" (asm-rehover-pick-1129). Don't change until answered.
  (4) field active, origin hovered: Part 1 (corner at the origin) brightens (#6088b8 -> #78a0c8), a pointer mark;
  picked origin re-hovered: 397 px pointer mark only. Also live/psui/config-undo-1129 (CONFIG-SWITCH-UNDO-STEP) answered.
- UNCOMMITTED PROBES (delete before committing; never land): assembly_hover_matrix_tests.rs `probe_recheck_1128`
  (Mac ps161 -> /root/psui-scratch/resp/ps161.log, lines R1..R4 = ours for the 4 cells) and hover_matrix_tests.rs
  `probe_free_origin_cells` (Mac ps160 -> resp/ps160.log: PS free origin rest/hovered/selected, cPlane hovered/picked vs
  live #f7c082 / #f7a40c; the matrix `?` cell). Read both logs, fix the cells, turn probes into real tests.
- CONFIG-SWITCH-UNDO-STEP: live answered (live/psui/config-undo-1129; REQUESTS "psui 11-29 00:2x": what Undo does after a switch; ours' config pick is
  view state, config_panel.rs set_config_value). Batch 15 speed is qa's (spd15 probe no gaps; 5-rep run 02:05).
- After the lands: check main CI Windows (gh run list --workflow ci.yml --branch main; gh run view <id> --log-failed):
  sketch_clicks_toggle_and_ctrl_opens_the_menu_as_live should pass; the conic round failure is core's. Tell qa to rerun
  the rows ticked "qa to rerun" (batch 13 view cube / sketch Ctrl+click / Origin kind; folder rows; measure; related;
  text geometry; section prompt).
- Origin selection: ui.origin_selected, select_origin(replace), scene OriginLook (Hovered/Selected #ffac12/Picked
  #ffc417); hidden ghost asm_scene::ghost_hidden; picked edge/corner via shader PICKED|SELECTED (#ffc20e) and
  ui.pick_on (the hovered edge shown when the inference snaps to its end); menus.rs close_context_menu_in + ui.menu_focus.
- Hover matrix 92 of 98 (docs/parity/assembly-hover-matrix.md). Left ✗: origin field hovered, glyph sel+hover (s4c),
  fixed field hovered (s7e2), sub during a drag (s1f vs FEEL-ASM-DRAG-LIT): asked live, REQUESTS "psui 11-28 22:3x".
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
