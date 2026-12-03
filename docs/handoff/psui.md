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
## RESUME HERE: NOW-25 (12-03 09:42; NOW-24 below holds except where this says otherwise)
- P0 62839297 still QUEUED #1 (no result yet). Stack (worktree psui, agent/psui, rebased 09:0x, = 45c9242bf1 as
  8df049b668 + 1442af5329 TICKETS) clippy clean, dialogs+list 65/0: land.sh it once the P0 is on main. Do NOT include
  the uncommitted qa work below in that land unless its tests pass (commit it on top as its own commit).
- q4 replay RUNNING on vibex9 (local log psui-scratch/resp/q4.log; host ~/tmp/psui/r63-q4a, r63-q4b; full lib after:
  q4-full.txt). NOTE: the t5 rb.sh sync (09:41) put the uncommitted qa work into ~/agents/psui/src, so q4's full lib
  tests the new tree. Waiters of the old thread are gone: check those files by hand.
- t5 RUNNING on vibex9 (script psui-scratch/t5.sh, log resp/t5.log; host ~/tmp/psui/t5-c.txt clippy, t5-t.txt tests):
  clippy + the new tests. sketch.rs edit below was made AFTER t5's sync: rerun t5 + lf115-apex replay.
- qa 12-03 (TICKETS 1bed3bfd17, 20 takes; details python3 /root/qa-scratch/bin/uipshow.py
  /root/qa-scratch/suites/uipdep107115-1203 <take> <step>). UNCOMMITTED in worktree psui:
  * CHIP-NAMES-CURVE-VERTEX: mod.rs labeler: Reference::Vertex(TopoName::Wire) -> "Vertex of <creator>". Test
    sketch_ui_tests a_curve_features_vertex_reads_its_feature (expects "Vertex of Composite curve 1" x2; if the wire's
    creator is the sketch, adjust).
  * FACE-MENU-EDIT-APPEARANCE: appearance.rs face_appearance_of(); menus.rs both appearance rows read "Edit face
    appearance…" (EditTarget::Faces(faces, Some(i))) for one face already in a face appearance. Test
    a_face_with_an_appearance_offers_to_edit_it.
  * APPEARANCE-DIALOG-UNDO: AppearanceEdit::changed(); mod.rs undo_redo_state: appearance open -> (changed, false)
    (live fa113-alpha-half: off at open, on after a typed value). Test undo_in_the_appearance_dialog_follows_its_own_change.
  * FIELD-FOCUS-AFTER-PICK-AND-TAB: (a) feature_dialog.rs: EVERY thread/hole table level pick blurs (was level 0 only;
    live 22/22 table picks -> none). Test dialogs an_external_threads_size_picked_leaves_no_focus. (b) Appearance
    faces field: AppearanceEdit.faces_left (FacesLeft::Graphics on a graphics press in mod.rs, ::Tab on Palette/Mixer
    click; a click on the field clears it); ui_script.rs reports none / field-null; tabs got debug_selector ap-tab-*.
    Test the_appearance_faces_field_gives_the_keyboard_to_a_tab_or_the_graphics. (c) lf115-surface-normal: NOT fixed:
    live's Solid/Surface/Thin tab focus is a race (same dialog+click gives field or none: lf115-thin-two vs -thin-mid,
    sw93-chain vs sw93-none): tell qa, no change.
  * LOFT-APEX-VERTEX-PICK: sketch.rs shown_sketch_hover_id: takes_points now via kind_matches(SketchPoint) (VERTEX
    fields take sketch points, as kind_matches already said); was SKETCH_POINT only, so the centre was refused and the
    region picked. UNTESTED: replay lf115-apex + a hover/reach test run (hover_matrix, sketch_hover) before landing.
  * TAG-PCB-HOLES-ITEM-MARK: already fixed by the stack (8df049b668 "?" for empty template text). Mark [x] on land.
- Then: commit "psui: qa 107-115 rows …", land after the stack; mark the 5 rows + Tag PCB [x]; report to qa:
  lf115-surface-normal live race. From q4 results: ADDED-ARRAY-ITEM-* / iso72 / cl100 / rc56 rows.

## NOW-24 (12-03 09:08; NOW-23 below holds except where this says otherwise)
- P0 62839297 QUEUED #1 (08:49). Stack in worktree psui REBASED on main 09:0x: 8df049b668 (= 45c9242bf1; conflict in
  dialogs_feel_tests.rs: main's skasm tests and ours, both kept) + 1442af5329 (TICKETS: 7 rows q3 matched marked [x]).
  vibex9: clippy clean, ui_tests::dialogs + ui_tests::list 65/0. Land it with land.sh once the P0 is on main.
- RUNNING vibex9 (rb.sh, local log psui-scratch/resp/q4.log; host ~/tmp/psui/r63-q4a, r63-q4b, q4-full.txt): replay
  q4a (iso72 x6, ec67, der46, fl47-folders, pl47, cfg45-row-added, cl100 x12) + q4b (fv51 x12, ec116 x12, rc56-cp x6:
  skasm's composite fix is on main as 245b5307f7), then the full psui lib. If lost: rerun psui-scratch/q4.sh.
- Live asked (REQUESTS 12-03 08:52): cv50 remembered editControlPoints; cfg submenu DOM after a click.
- Next: from q4's results mark ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS / -FOCUS and the iso72/cl100 rows; fix what's left.

## NOW-23 (12-03 08:49; NOW-22 and below hold except where this says otherwise)
- QUEUED 08:48: P0 hover fix ALONE = 62839297 (worktree psui-p0, local 59a9cdec54 "psui: the hover test helpers wait
  for the view's settle re-pick"): Viewport::hover_refresh_pending() + feel_tests Pointer hover_back/settle wait on it.
  Fixes main's red watcher (08:10, a79750049) on sketch_hover::a_shown_circles_centre_and_region_go_dark_with_the_move_away.
  vibex9: clippy clean, full psui lib 922/0, the test 4/4 alone. The NOW-22 hover_matrix failures did NOT recur (that
  run was during vibex9's full disk). If it fails in the queue: fix forward in psui-p0, land.sh again.
- NEXT: once 62839297 is on main, land the stack from worktree psui (branch agent/psui): 45c9242bf1 (= ab4a65cbdf
  amended: the config list row "configuration / a suppression box keeps the keyboard on the table" now waits up to 2 s
  for cpv-0-Default's bounds and for (focus "other", values [[false]])). Mac full lib on it: 920/0, 1392 s. Read
  diff --stat, then NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh (it rebases onto the P0).
- Running units / waiters: NONE (all background runs finished; no slot tickets held).
- Then: replay list q4 (iso72 x6, cl100 x3, ec67-override, der46, fl47-folders, pl47) + cfg45-row-added + fv51 on
  vibex9 with r65.sh; add live's ec116-* (d7995f9b, on main 08:46); 117-119 (ae033298, Isoparametric curve, Isocline,
  Offset surface on measure-matrix, on main 09:10: ip117-*, il118-*, os119-*) and dp120-* (Delete part, on main
  10:15; live renames later parts down in the preview and result, the dialog's chips keep the pre-feature names);
  121 Frame + 122 Thicken when live lands them. Mark TICKETS rows fixed (CFG-TABLE-AUTOCOMPLETE [x], NOW-21 q3 list).
- Still open: skasm-core7 (Cut list Column red from faulty path) check; rc56 chip names after 86b10127; tell live: cv50
  `remembered` needs editControlPoints:true + the Configure-suppression submenu recorder question.

## NOW-22 (12-03 07:56; superseded by NOW-23 for the P0 and the stack)
- LEAD P0 (land ALONE first): worktree psui-p0 (main + uncommitted): Viewport::hover_refresh_pending() (app-core
  viewport.rs) + feel_tests.rs Pointer::hover_back/settle wait for it. Cause of vibex8's
  sketch_hover::a_shown_circles_centre_and_region_go_dark_with_the_move_away (:904 "the view key moved the centre..."):
  schedule_hover_refresh's 60 ms quiet is wall-clock; helpers left before the re-pick was asked. Glyph-row test (CI
  47028599414) already fixed on main by e80cafeb02.
  vibex9 run (script psui-scratch/p0h.sh, outputs vibex9 ~/tmp/psui/p0h-*.txt): FULL LIB HAD FAILURES in
  hover_matrix::sk_* (sk_line_none, sk_line_hovered, sk_construction_*...): read panics by grep in p0h-t.txt, check
  whether main fails them too (likely: the new wait changes hover_matrix's timing, or hover_matrix uses its own pointer).
  "run 1..4" lines were EMPTY: the single-test filter loop printed nothing, check p0h-1.txt. Fix, rerun, then land.sh.
- Main stack committed ab4a65cbdf in psui (Add-item reads/focus, No selections, folder deselect, suppression box keeps
  the keyboard + debug_selector cpv-<ci>-<key>). Full Mac lib: 919/920, the one failure was the new list row
  "configuration / a suppression box keeps the keyboard on the table" not finding its cell (selector was a script mark
  only); fixed with debug_selector, passed alone. Lead wants that row to wait on its condition (wait for the box's
  bounds / the panel drawn) before landing. Then land.sh after P0, then replay q4 + cfg45 on vibex9.
- CFG-TABLE-AUTOCOMPLETE already fixed (passed in q3 replay): mark [x] with the land. skasm: Cut list "Column cannot be
  blank." + iso72 "Select point to create isoparametric curve." are core (skasm-core7); rc56 CompositeInfo 86b10127.
- live: batch 116 Edit curve ec116-* queued d7995f9b: add to replays once on main.

## NOW-21 (12-03 06:26, start here; NOW-20 below holds except where this says otherwise)
- CONTEXT RULE (lead 06:2x): read take JSONs, logs, sources ONLY via python/grep printing a few fields/lines.
- Queued: f2a683f1 (agent/psui head), cd5cc8a6, 3bff7b9e. dg replay on f2a683f1 7/8 (pc104-ts-sketch1 s10 core's).
  Mac psui lib 917/0 1390 s. The ebf7f92de5 qa rows are all in those stacks (mark [x] in TICKETS once landed).
- q3 replay (49 takes of the older open psui rows, vibex9 ~/tmp/psui/r63-q3a, r63-q3b; log resp/q3.log): 17 pass =
  FIXED by the stack: mi54 (MIRROR-FEATURES-ORDER), cc87 x2, cp84, mc95-face-corner, sw93-none (SWEEP-TAB-CLICK-FOCUS),
  app45, de49-offset-thicken, ft63-preselect, mf57-preselect3, iso72-one-curve/-undo. Mark them in TICKETS.
- UNCOMMITTED in worktree psui (on f2a683f1), Mac run /root/psui-scratch/addf.sh (log addf.log) was on a partial tree:
  RERUN it, then commit + land.sh:
  (1) feature_dialog.rs: Add <item> button is a Tab stop `add:{path}` (focus reads the array label: iso72 "Position",
      cl100 "Overrides"); no-template entry title = item name ("Curve", live iso72); empty Text in a template = "?"
      ("? = ?", "[?] Face of"); CLEAR on any boxed array with items; a COLLAPSE_ARRAY_ITEMS boxed array's new item
      folded (closed_items) and no active query (ec67-override).
  (2) ui_state.rs: "add" tab stop label; item Text fields (Column/Value); boxed array number focused / query active
      from its first field; folded boxed array reads "other": label CLEAR title × … Add <item>.
  (3) fs_reference.rs: mark field:<label> (der46 {"field":"Part Studio"}). (4) mod.rs: a click on the folder selected
      alone deselects it (fl47-folders s17); Parts section header marked feature:"Parts (n)" (pl47 s47).
  Tests: dialogs_feel_tests add_item_button_keeps_the_keyboard_and_an_empty_override_reads_question_marks (iso, cutlist,
  editCurve); list_feel_tests row "folders / a click on the selected folder deselects it".
- Sent to skasm (core row): Cut list override with empty Column must fail FRAME_CUTLIST_COLUMN_EMPTY (std cutlist.fs:311);
  cl100 x12 s11 titleState.
- Not ours / parked: exp45-3mf-part-yup = live leftover (exp44-parasolid-33 set 33.0 + unticked latest, remembered);
  cv50 s3 = take's `remembered` lacks editControlPoints:true (tell live); cfg45-list-checkbox/cfg46 x2 s32: after a
  CLICK on Configure suppression live's recorder reads the parent menu (highlighted 7), after a HOVER (folder-menu-
  collapse-all) the submenu: ask live which DOM; cfg46 notice twice (P3); fl47-reorder-above-input tooltip (runner:
  pointer already on the row after the drop, P3); de49-moveface-rotate s42 import message; sw93-path-apart s18 (live
  sweep fails, core); rb85 (skasm's); cfg45-row-added s38 focus "other" and CFG-TABLE-AUTOCOMPLETE: next.
- Next after landing: replay iso72 x6, cl100 x3, ec67, der46, fl47-folders, pl47 on the new head (list q4).

## NOW-20 (12-03 04:10, start here; NOW-19 below holds except where this says otherwise)
- QUEUED (lead watches): cd5cc8a6 (psui-land, the 47-commit rebuilt stack; the daemon folds 82faeeb1 into it when its
  split half starts) and 3bff7b9e (psui-px, same stack; its .carry folds ae14d4f3). db6dae47 still pending from psui.
- agent/psui = the 47 + 12 commits (head 71d141bae8): NOW-19's 7, then e71525d015 (a default plane row the field refuses
  takes the keyboard off it), 0fae9f2183 (a whole sketch in a curve field reads as its curves in the selection,
  bs101-sketches s7), 7279f688f3 + 6d9113b524 (a driven array is a Tab stop; the stop is its TITLE LINE `qh-{path}`,
  since track_focus on the whole field stole the entry's field on clicks inside: Loft's ›), b5c92fe8f9 (an unresolved
  pick reads "Missing <label>", tr96-line s15), 71d141bae8 (two audit tests fixed). Mac audit:: 29/29.
- Running 04:0x: vibex9 replay list df (the 6 below + bs101-magnitude; resp/df.log) and Mac fix2.sh (clippy + full
  psui lib timed; /root/psui-scratch/fix2b.log). Both green -> land.sh from psui (folds db6dae47).
- Pre-existing diffs (same with the Tab stop reverted, resp/de.log): fl91 x4 s24 "field:Adjacent faces is not shown"
  (passed in resp/fill.log 12-02 18:27, so a regression in the stack or main since: debug patch
  /root/psui-scratch/dbg-notshown.patch lists the field:/array_item: marks on a miss, vibex9 list-dbg = fl91-tangent-front);
  loft-surface-thin-tabs s5 (live: Surface -> Thin tab on Loft, the wire Profiles array stays, focus none; Solid -> Thin
  and Solid -> Surface keep "field Profiles": one take only, parked); rc56-cp-then-fillet s16+ owner (a closed composite
  consumes its members, ctx has no member names: needs CompositeInfo member names in model-core, not done).
- Core rows sent to skasm (lead 04:0x: skasm does core's qa rows): cs105-tol-small s31 deviation 0 vs 2.621e-4 mm;
  tr96-line Transform's Implicit point not in missing_refs; pc104-ts-sketch1 Projected curve takes no whole sketch;
  titleState: bs101-match-faces, cs105-limit, cs105-normal-edge, cs62-tolerance, fb90-r20, fb90-r2-flip, fl91-skew-add,
  fl91-two-loops, sw93-scale-flip.

## NOW-19 (12-03 02:26, start here; NOW-18 below holds except where this says otherwise)
- LANDS: 82faeeb1 (batch timed out 02:08, split) and my ae14d4f3 (queued ~02:0x, psui-px + 8596940fae) both carry
  06376ec3's waits WITHOUT 10584569 (hover-wait fix: Mac psui lib 318 s with it, 1639 s without) and without the
  double-click test fix -> slow / failing. Lead asked: no queue edits.
- Rebuilt stack: branch psui-fix in worktree psui-px = origin/main (02:1x) + d7aac46c's 4 commits + ae14d4f3's stack
  rebased (47 commits; a608f9e6/befbadd3 dropped as duplicates; diff vs ae14d4f3 = only the fixed waits).
- Mac timing running: task log /root/psui-scratch/fix1.log (script fix1.sh: psui lib + assembly-ui lib, times in
  ~/noshape-host/psui-fix1.txt / psui-fix1a.txt). Not started at 02:20 (slot wait).
- If green: reset BOTH worktrees psui-land and psui-px to psui-fix, run `NOSHAPE_LAND_QUEUE_HOST=vibe2
  tools/tiers/land.sh` from each (the daemon folds an older job of the same worktree name whose commits the later one
  contains: psui-land folds 82faeeb1, psui-px folds ae14d4f3). Then grep the daemon log for "goes with its later" for
  both; tell the lead. Read diff --stat first.
- Worktree psui (agent/psui) = psui-fix + 7 new commits (not yet tested; Mac script /root/psui-scratch/fix2.sh =
  clippy psui+noshape, psui lib timed; replay task log /root/psui-scratch/resp/cb.log, vibex9 list-cb):
  - 6f2b6ccb ui_script.rs: a checkbox step whose `set` is already shown is not clicked (qa CHECKBOX-CLICK-TAKES-FOCUS,
    mt102 x9: our runner flipped Merge the wrong way; live's runner skips).
  - eb79787e list-row focus: part row refused -> keyboard_left=true, taken -> false; feature row taken -> false
    (cs105-feature-list s14, pc104-ts-sketch1 s10). Tests in ps_audit_feel_tests.rs.
  - e0522914 dr99 (lead row): a flip named "Opposite direction" takes the script name only via mark_first (live: first
    flip in the dialog = Draft's Switch face; alone, the angle flip; 129 live takes). Check dr99-pl-flip s24 / dr99-flip.
  - 086e6597 item_fields reads an entry number's focus from its input (bs101-magnitude s23; FIELD-FOCUS-AND-TAB).
  - eb450f29 entry title "Edges of Sketch N" (bs101-sketches s7); chip_name: Origin -> "Vertex of Origin" in dialogs;
    selection: Origin in a dialog is VERTEX of "Origin" (cs105-front-face s10, cs105-eight s22).
  - 3273974d takes_body: a part row goes in only if the field takes its kind (os74-part s7).
- Open: cs105-tol-small s27 Tab (likely fixed by bf8ec7e0, in the stack; replay to confirm); ec73-side-face s9 undo
  (P3); cs105-diagonal s19 (live hover []: (0,30,0) hidden behind the top face, ours picks the hidden vertex with a
  vertex-only field; replay on the stack, then fix the occlusion); tr96-line s15 (live "Missing Edge point" red, ours
  "Midpoint of edge"; 4168b5ed in the stack gives "Edge point"; re-check).
- Next replay list after cb: bs101-magnitude cs105-tol-small cs105-diagonal os74-part tr96-line bs101-sketches
  cs105-front-face cs105-eight.
- Reported to lead: cs105-normal-edge s32 and bs101-match-faces s27 are core's (dialogs equal, feature errors).

## NOW-18 (12-03 01:57, start here; NOW-15 below holds except where this says otherwise)
QUEUED: db6dae47 (gu78 s7 pick: best-under-pointer + same_edge_fn; on 82faeeb1). gu78 replay on it + skasm 8b191fa5b0:
12/12, 392/392 (resp/gu4.log). d7aac46c = psui-p0 (lead P0: hover waits + double-click test waits for the face's hover
then the sketch shown; Mac sketch_hover 25/25).
psui-px REBUILT on agent/psui (old base conflicted; old head kept as branch psui-px-old): 958a6c5f48 (Frame trim's Frame
groups take no preselection: only driven arrays of query1 items, qa PRESELECT-FILLS-FRAME-GROUPS) + 1e9dc3936a half-pixel
pointer + 243f430401 Use reach + 3e451511ad 1918-px window (run.py conflict: kept popup_buttons_as_live and
recorded_canvas_width) + eecc48c17c glyph test hovers at 25 mm (27 mm was inside the end point's reach after the
half-pixel shift). Mac px12 (sketch_hover + sketchtools; resp/px12.log) green -> cherry-pick 8596940fae (agent/psui:
dqx "button:x:<array>:<k>", dqt "array_item:<title>", reader lists an open entry's every selection; replays chip 4/7 ->
cs105-normal/-flip pass, resp/arr.log) and land.sh from psui-px; then reset agent/psui to it.
qa 12-03 01:0x rows left: CUT-LIST-ADD-COLUMN-OVERRIDE (qa reruns with 8f268fa4a9), CHECKBOX-CLICK-TAKES-FOCUS,
FIELD-FOCUS-AND-TAB, CHIP-NAMES-SKETCH-AND-ORIGIN, VERTEX-PICKS-CONSTRAINED-SURFACE, cs105-normal-edge s32 titleState
error. UNLABELLED-DROPDOWN-AND-FLIP is fed27803da (in the db6dae47 stack). skasm owns the measure-readout P1 (review UI).

## NOW-15 (12-02 21:23, start here; NOW-14 below holds except where this says otherwise)
P0 ORDER (lead 21:2x): (1) fdd06964 LANDED 21:06: rebase psui-land on origin/main (mod.rs: keep both functions), read
diff --stat, land.sh. (2) COINCIDENT-EDGE PICK: all 11 gu78 takes pick Part 2's upright at s7 (1060,523); live takes
Part 1's KSNE in every one. Core (CLI, frame-l): Gusset on Part 1's upright (body .1, (12.7,-12.7,+-5.334)) gives Part 3
as live; Part 2's upright gives "Cannot fit a gusset" = all 10 gu78 titleState errors are this pick. My TWIN fix
(agent/psui 8597c32261: same exact distance at pointer + 4 probes -> lower id) did NOT change it (replay resp/tw-rep.log):
Part 1's upright likely has no pixels near the pointer (z-fight: Part 2 drawn over it), so the fix must find a coincident
lower-body edge beyond the hits (e.g. scene PickMap: edges with the same endpoints in an earlier body). Pick-debug replay
running: agent/psui + TEMP PICKDBG eprintln in renderer.rs tie step (remove before commit); vibex9 r65 1 g1 (gu78-rect)
-> resp/g1.log, stderr vibex9 ~/tmp/psui/r63-g1/gu78-rect.json.stderr (grep PICKDBG). If the id is gone, rerun it from
psui. Then tell core/lead; replay the 12 gu78 takes.
RUNS also in flight: Mac tw2 (agent/psui; resp/tw-mac.log), Mac px5 (psui-px glyph debug; resp/px5.log).

