# psui (Part Studio UI): current state
Updated 2026-11-30 07:55 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 11-30 21:11 (start here)
- 657fa3d2 (batch 40 fixes, 18:58) queued; the lead reports the result.
- r41a (asm41+asm42, 20:34): 3/29, 892/1379 states; diffs in /root/psui-scratch/r41a/*.json (ours) vs live.
  UNCOMMITTED, Mac test RUNNING (resp/r41t.sh, log resp/r41t.log, R41T-DONE), then commit + land:
  (1) an inserted instance on the pointer: identity only until the pointer moves over the graphics area, then where it
      follows (asm41-insert-drop-*, asm42-gear-*/rack-* s6/s17: 8 takes).
  (2) a Group holding two instances a mate joins: dialog title red (✓ on), its row red (open and made), the mate's REST
      status OK (asm41-hinge-then-group s16-17).
  (3) Screw relation dialog complete with its one mate (asm42-screw-* s17).
  (4) a new Tangent's picks relate no row (asm41-tangent s3).
  (5) an edited pattern's row selected + editing, its seed not related (asm42-linear-pattern-edit-later s28).
  (6) Replicate's generated mates keep the seed mate's name (model-data; asm42-replicate-dissolve s14: 3x "Revolute 1").
  (7) export zips and 3MF deflated (ops export.rs zip_files; live 2580 B zip).
  Not ours: asm41-over-edit-into-conflict s1 title "Fastened" = live's transient before the server names it.
  OPEN: asm41-ball s9 (Ball's Opposite direction re-seats the part flipped in live; ours leaves it: solver/preview);
  asm41-planar s29 (our project() puts face (70,10,0) of the lifted part above the viewport, live at canvas y 40:
  not the same camera: live's target (36.83,25.49,6.34), ours (40,20,10); world (20,20,40) projects 478 px above
  centre in both views, and live's grab (815,41) isn't that point: find how live's runner picks a face's point); small drags turning parts that live keeps square
  (asm41-parallel s24: a Parallel part dragged by its side turns 4.4 deg in ours, live keeps it square;
  asm42-linear-pattern-drag s29: the seed tilts ~3.4 deg in ours, live only translates); asm41-over-two-fastened s25 (2nd
  Fastened right face on front face: live rot [[0,0,1],[-1,0,0],[0,-1,0]] t (15,80,20), ours [[0,1,0],[-1,0,0],[0,0,1]]
  t (10,80,5): connector frame of a side face); revolute drag model (below).
  After compaction: read diffs with grep/sed ranges (<=60 lines), never whole replay JSON.
- r41h DONE 21:34: 15/26, 631/879. asm40 all match but pin-revolute-drag s14, revolute-drag-then-limits s14 (Revolute
  drag model), slider-drag-then-limits s24 (live z 30, ours 44.95). asm43: hide-show, isolate, measure match;
  incontext/incontext-update/sub-move had no doc-two-blocks (tree before the rebase: rerun); suppress s3 (fixed: a
  suppressed instance isn't listed); section s11 (fixed: "View normal to section plane" on a cap, cap_hover);
  explode-step/-edit s3: the rail click px (1895,485) didn't open our Exploded views (find what is at that px in ours);
  gear-ratio1 s17 the on-pointer insert (-11.57 vs 0: check whether r41h's build had fix (1)).
- QUEUED bbdcc25b 22:2x (7 commits): fixes 1-7 + asm40/43 (Limits ticked puts the part home: "No minimum" was counted
  as typed; suppressed instance not listed; View normal to section plane on a cap). Reported to the lead with the
  mesher question (decision needed: kernel tessellate_export fans/even segments, mine or core's).
- Export mesher (lead 22:1x: mine, tessellate_export only; display mesher untouched): kernel/cpp/mesh.cpp FanCapAlgo
  (a planar disk: fan about its centre) + EvenDiskRims pre-processor (a full circle bounding a disk rounded up to even;
  a hole's rim keeps 29, live 2994), only on `exact`. e2e a_pins_export_mesh_has_fan_caps_and_even_rims
  (132/244/588/732). Mac r49t green (kernel 628, ops), GCC 13 on vibex9 clean (22:32, dirs deleted). Committed with
  the zip_text e2e fix (bbdcc25b needs it) and LANDING 22:3x; bool told.
- r44 (batch 44 exp/imp/app/mea; vibex9 slot, log resp/r44.log, R44-DONE, out ~/tmp/psui/r44): report scores to lead.
- QUEUED 5f2706ac 22:34 (mesher + zip fix, carries bbdcc25b); lead told. r50 (asm43 rerun + asm40 slider limits +
  probe) starts itself after R44-DONE (log resp/r50.log, R50-DONE, out ~/tmp/psui/r50). The probe zz-rail-probe
  (UNTRACKED tests/ui-parity/zz-rail-probe.json + live/zz-rail-probe.json: never commit, delete after) hovers
  px (1895, 470..520) and records our tooltips: which rail button is at y 485 (live: Exploded views; page 1919x992).
  Our strip: 5 buttons, pitch 33, centred on the canvas with pb 33, so Exploded views is about y 485..519; live's
  covers 485 (hobbyist-1125: centre 495).
## RESUME HERE: NOW-44 (12-04 03:0x; NOW-43 / NOW-42 below still hold)
- QUEUED head b89a2e4ed6 (21 commits, folds 8915522a): + 009b9650f2 an array item's number noted as drawn (ui_state.rs
  converted_text), fv51-conic-rho seed nonCircularRadius "0.005*m" (live's remembered value). Mac dialogs 66/66.
- mmq-07 DONE: r69 all 11 steps ok (step 5 Parts-list mod+click); told lead and qa (qa: RUNNER-ROW-SCROLL-SHELL 3-wide).
- fv51 r71 (02:00): 8/12, 370/400. Left: asymmetric s6 (Width->Radius drops Entities' active state; live asked
  REQUESTS 12-04 00:49). too-big / two-vertices s17: focus.text live "3 mm" / ours "0.003*m": the vertex Radius copied by
  filletEditLogic (definition.radius) reads "3 mm" even focused, so run.rs editing_value's "{m}*m" is wrong for it.
  corner-new-edit-reedit s9's "0.005*m" is a saved default read back on re-edit, not editing logic. Likely rule: an
  editing-logic length equal to a source param's value takes that param's text (else "{m}*m"); check live takes first.
  point-on-edge s17: titleState live "error" / ours "ok".
- r72 `r65 10 x` scored nothing: vibex9 ~/tmp/psui/list-x.txt is EMPTY. Rewrite it with the 11 names (NOW-41 list) and
  rerun when vibex9's slot frees (qa's 1203 run holds it).

## NOW-43 (12-04 00:4x; NOW-42 below still holds)
- QUEUED 8915522a (20 commits, folds a4891177): + 828fa3e6f8 FL-DROP-ON-FOLDER-ROW [x]: a feature dropped on a selected
  folder (a just-named one still holding its features too) stays out (live psui/folder-drop-1203; mod.rs
  render_folder_row `dragged_along`); list matrix row + folder_of_last_part clears the folder selection. Mac lib 955/955.
- Replays as NOW-42 (b2kfav03i still waiting for vibex9's slot at 00:11). fl-folder-drag-feature-in is in list-x.

## NOW-42 (12-03 23:5x; NOW-41 below, NOW-39 / NOW-37 still hold)
- QUEUED a4891177 (19 commits, folds c17d054b): NOW-41's queued stack + its 3 unqueued commits. Mac: part-studio-ui
  lib 955/955 (t44, with the Cut list change), list tests 11/11 (with the folder change).
- REPLAYS still in flight (b2kfav03i; dies at a session end: check vibex9 ps, rerun if gone): r65 10 fv51 BUILT 23:38,
  waiting for vibex9's slot -> /root/psui-scratch/r70.log; then r69 10 mm (mmq-07) -> r69.log. Read
  ~/tmp/psui/r63-fv51/score.log and r63-mm/shard-0.log (step 5 ok). Report fv51 and mmq-07 to the lead / qa.
- NEXT after those: `r65 10 x` (list-x.txt, 11 takes, NOW-41) on the a4891177 tree; tick or fix what it shows.

## NOW-41 (12-03 23:2x)
- QUEUED c17d054b (16 commits, worktree psui; folds 7971fbc7/ac912cb6/c1e6f9aa): NOW-39's stack, the mmq-07
  Parts-list row fix, the fv51 fixes (folded group's field never focused; editing logic's lengths "{m}*m"; no undo
  step for an out-of-range value; Add point on edge focuses Edge; array summary focused), the closed-composite fix
  (model-core eval.rs replace_body rebuilds a closed composite of its members; ui_script owner = member's), TICKETS
  dedupe of RUNNER-ROW-SCROLL-SHELL. Mac: part-studio-ui lib 950/950, model custom_features 87/87, composite 5/5.
- UNQUEUED on top (3 commits): 105bed41f8 (TICKETS: 5 stale rows ticked), 6469fdd262 (exp45-3mf-part-yup seeds live's
  remembered Parasolid 33.0), 850d4f5abd (feature_dialog focus_new_empty_field: a focused ARRAY no longer keeps the
  active field (cl69 Frames); mod.rs select_folder: a click on a fresh folder still holding its features deselects
  (fl47-folders s17); TICKETS). t44 (Mac part-studio-ui lib, before the folder edit) -> /root/psui-scratch/t44.log.
  NEXT: t44 result; run list_feel_tests on the Mac (folder edit); requeue.
- REPLAYS in flight (b2kfav03i): r65 10 fv51 -> r70.log, then r69 10 mm (mmq-07) -> r69.log. Then
  `r65 10 x` with vibex9 ~/tmp/psui/list-x.txt (11 takes: exp45, sw93-none/-path-apart/-reedit-flip, cl69-reedit-pick,
  rc56-cp-open-select/-then-fillet, fl47-folders, cl100-col-frame, pl47-hide-show-isolate, fl-folder-drag-feature-in).
- qa's 1203-1329 run (vibex9 ~/qa-uip/1203-1329-9d4c75da, *.log) is built from 9d4c75da (12:26): older than 31f6fc3ded,
  so cl100 "? = ?" diffs there are probably stale.
- FL-DROP-ON-FOLDER-ROW: live REQUESTS 12-03 23:26 asks quick vs held drop (conflicts with qa4 r5 s8 (6)).
- fr121-top-loop s18 = Frame evaluation, sent to skasm (lead 23:1x). CFG-PIN-NOT-CONFIGURED-TWICE left (ambiguous).

## NOW-39 (12-03 21:20; NOW-37 below still holds)
- QUEUED a0a8d3e7 (worktree psui, agent/psui, 11 commits; folds 70b4c328): FRAME seed, 4 Tag P2s, region tint,
  hover-tool-state-1203 cells (all as NOW-38 described), plus 78c0ae3759 der46 DERIVED-EDIT-SOURCE-FIELD [x]: Derived's
  Select Part Studio notes itself as state.dialog (select_item.rs studio_rows_noted: search box, studio rows, every
  part as a child row, folded or not, as live's DOM recorder) and a reference field's click sets keyboard_left (focus
  none). Unqueued on top: d430edd9a7 (TICKETS note only); goes with the next requeue.
- r66 DONE: fpn 11/14 (the 3 left are evaluation: skasm owns them, lead sent them 21:2x); ip117 8/12: all 7 ip117
  takes pass (ISOPARAM-FOCUS-AFTER-FACE [x]); ISOCLINE-FOCUS-TITLE [x] no change (live's pre-regen frame in 1 of 12
  il118 takes); fr121-top-loop(-merge-off) s18 "Composite parts (1)" = composite-owner work; der46 fixed above.
  RUNNER-ROW-SCROLL-INTO-VIEW stays open (no r66 take clicks a feature row).
- RUNNER-ROW-SCROLL-SHELL: sh124-block-top alone passes 21/21 (r67, 21:13); TICKETS asks qa for a 3-wide rerun.
- r68 IN FLIGHT (b9fqrx7vu -> /root/psui-scratch/r68.log): fv51 part (r66's never got a slot). Read `score`, then
  what is left of FILLET-VARIABLE-AND-CONIC (Width -> Radius focus "Measurement", Radius text "0.005*m", no undo
  after Enter).
- Composite owner: ~/tmp/psui/composite-owner-wip.patch, never queue unproven; qa-mmcheck2 reruns measure takes.

### NOW-38 additions
- FRAME-PROFILE-NAME, the tint, the hover-tool-state-1203 cells and the 4 Tag P2s are all DONE in queued 70b4c328
  (lead relay 19:4x asked for the cells: answered, done). Nothing more to code for them; wait for the land.
- r66 fpn part DONE 19:34: 11/14, 485/520 states; every ec123 passes s3. Left: ec123-perp s20 (live End cap ERROR
  INVALID_CAP_FACE_SELECTED_ERROR on faces of two tubes, ours OK) and ft63-groups-overlap / -overlap-swap s19 (live
  Frame trim ERROR FRAME_LENGTHWISE_TRIM on overlapping members, ours OK): core's evaluation (model-core
  regen/features/frames.rs, std endcap.fs / frameTrim.fs); asked the lead who takes them. r66 ip117 + fv51 parts still
  in flight (bkgluwot5 -> /root/psui-scratch/r66.log; vibex9 ~/tmp/psui/r63-ip117, r63-fv51): read `score` lines.
- RUNNER-ROW-SCROLL-SHELL (qa edb6384c0b, P2): sh124-block-top s14 dblclick {"feature": "Shell 1"} fails "is not
  shown" on green e806557a2 despite fce4b28c6b (crates/app/src/ui_script.rs wheels feature rows into view: finds the
  list clip via named("feature:") .find_map(clip_of), 12 wheels of 0.8 x its height down then up). NEXT: replay it
  alone after r66 (vibex9 ~/tmp/psui/list-sh.txt = sh124-block-top; `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c
  "$(cat /root/psui-scratch/resp/r65.sh)" r65 10 sh`, run_in_background) and read its shard log for why the row isn't
  found (suspects: clip_of picks a clip that isn't the list's; the new row's name; wheel position off the list).
