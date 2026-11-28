# psui (Part Studio UI): current state
Updated 2026-11-28 13:5x UTC (qa's sketch-used rows). History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 11-28 13:5x (start here)
- UNCOMMITTED in the worktree (keep; not WIP-committed): (1) hover_matrix_tests.rs test fixes + debug dumps, (2) the
  FL-NEW-FOLDER-SELECTS-FOLDER fix in mod.rs/ui_script.rs. Not yet compiled/tested.
- NOW: matrix's 5 Mac failures diagnosed (ps99-101 logs, dumps in /root/psui-scratch/dump99, dump100):
  - TEST FAULTS, fixed (uncommitted): the cylinder is Part 2 = grey #a5a5a5 of live's colour rotation (PART_COLORS[1]),
    not steel: face_curved_rest now `plain_within(3 px)` (no seam drawn: the line 4 px off is the silhouette);
    silhouette_rest now `silhouette_near` (24 darker than the shading; ours #636363+#7b7c7d = live's 1 px over two
    pixels, perf silhouettes #394a55+#8a8a8a); plane_selected_hovered counted the fill #fdd385 as #ffc685 (tol 24):
    now share(#ffc685, tol 6) < 0.002 (our fill fdd385/fbd284 = live's).
  - part_selected_hovered DELETED: live never captured a selected part hovered from its row → L cell, add to REQUESTS
    (ours draws the hover outline band d8a965/f5be80 next to the selected outline; live p14 only says a selected *row*
    hovered changes nothing).
  - REAL ✗ face_curved_hovered_other_selected: with any selection, builder.rs ~1832 adds `selected_only().hidden_only()`
    copies of part edges (live sel-see-through-1122) and the line shader's lit test (shaders.wgsl ~1070:
    `lit_line = st & select(SELECTED|QUERY|HOVER, SELECTED, on_top)`) lets HOVER through, so the hovered cylinder's
    bottom-circle back half shows through the part. Fix in progress: a free bit params.z bit 2 = hidden_only (renderer.rs
    ~3278 params array), and in the shader drop HOVER from the mask when that bit is set (hovered closed edges keep their
    hidden half via builder.rs `hidden_hover`, live mc-reach-1122 R5). Check params.z use in shaders first.
  - REMOVE before commit: the NOSHAPE_HOVER_MATRIX_FRAMES dump + scene eprintln in round_cell; keep the dump "-like"/
    per-crop dumps (harmless).
  - Then: rerun hover_matrix:: + filtered clippy on the Mac (ps99.sh pattern), render crate tests too (shader change),
    write docs/parity/part-studio-hover-matrix.md (now 1 ✗ fixed, part sel+hover L), land.
- FL-NEW-FOLDER-SELECTS-FOLDER (uncommitted): live takes split exactly by name typed: all 9 11-28 takes that type a name
  select the folder alone (selection 1, kind null); all 6 older default-name takes (≤11-19) keep the features selected +
  folder related. commit_folder_prompt now selects the folder alone when the typed name != "New folder"; ui_script lists
  a selected folder as one selection item. TODO: a list_feel_tests Row (type "Block" in the popover → folder selected, its
  menu Rename first, Delete removes folder+features); REQUESTS row asking live for a default-name Enter today (to tell a
  name rule from an Onshape change). Delete's path is delete_folder (removes the tree) once the folder menu shows.
- qa ASM-INSERT-PENDING-INSTANCE-LISTED (P2, mine: the reader): done locally in assembly_ui_state.rs (pending filter
  dropped, the ✕ bubble read as "Assembly insertion has been cancelled. Restore × Close"); test
  cancelling_an_insertion_offers_restore extended, green on the Mac (ps98). Tick in TICKETS when landing; the 11-09 REST
  take asm-standard-content-edit-instance s1-4 may now differ (ask qa for a retake).
- NEXT after landing: qa "13:5x" feature-list rows, FL-NEW-FOLDER-SELECTS-FOLDER first, then FL-SUPPRESS-CLEARS-SELECTION,
  FL-SKETCH-SHOWN-WHEN-UNCONSUMED, FL-DBLCLICK-INACTIVE-FEATURE-OPENS-NOTHING, FL-RENAME-EMPTY-ADDS-UNDO,
  EXTRUDE-CHIP-FACES-OF-SKETCH.
- QUEUED 78597aed (12:3x; lead reports, never poll): Ctrl+click beside an open menu reopens it there
  (`used_curve_under_cursor`); used spline menu without Insert spline points; line + spline "Intersection angle"; Variable
  tables (hook variable_table_state); Extrude… from a sketch with only curves selected = Surface with those curves
  (`selected_sketch_curves`); the renamed Variable's "Update all references" box (`update_references_shown`).
- NOT LANDED (local, land after 78597aed's result; tree clean): 08eee01650 runner INSERT_FIXED (no search box);
  ddf238b940 + 2ad19851fd tickets; 9268b12898 ui-parity: a `sketch_point` after ✓ uses the closed sketch's plane
  (`ui.last_sketch_frame`, set in leave_sketch; ctrl-multiselect s87) + the assembly reports `camera` (shared
  `Viewport::ui_camera_state`, app-core; Mac ps95 clippy + assembly-ui ui_ tests green, ps94 green); df66fa9907 tickets
  (ASM-INSERT-EMPTY-PLACEMENT narrowed, SKETCH-USED-CURVES-NOT-SELECTABLE ticked, 2 duplicate ASM-DIALOG-FOCUS rows dropped).
- ps93/ps96 replays: var-rename-used-variable match (23); ctrl-multiselect 31/90: s85-87 match; the rest is skasm's
  SKETCH-USE-ARC-AS-MIDPOINT-POINT (s62 arc Used as a point) and the free-click spline's end derivatives at s13
  (17.83 vs 18.12: points within 2 px, derivatives not covered by click_placed_points).
- ASM-INSERT-EMPTY-PLACEMENT (P3): both sides click (1560, 960) (ps97 app log). config-large: same local anchor within
  0.2 mm, rest = live's lane graphics 1292 px wide. spline-part: identical cameras, live's anchor ~1.1 mm further +x than
  our tight mesh box centre (a loose B-spline box?). Asked REQUESTS "psui 11-28 13:0x" (evBox3d tight/not).
- All other open rows wait on live: Apply export rules (05:3x/06:0x), Realign retake (09:3x), SKETCH-DIM-CIRCLE-RIM-TOP
  (11-27 20:4x), SECTION-VIEW-EDGE-PIXEL-SIDE (live's rule), box (13:0x). PICK-FACE-OVER-NEAR-EDGE: a pixel-neighbourhood
  filter can't tell the 1.3 px biased tip from a real edge; needs depth (renderer), P3.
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
