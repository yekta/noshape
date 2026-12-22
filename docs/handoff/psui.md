# psui (Part Studio UI): current state
Updated 2026-12-22 15:30 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees /root/projects/noshape-wt/psui-uf3 (code), psui-handoff (docs only), psui-spark (main 73a7cb757d, its app on spark). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (vibex9 is gone): **spark** first, for crate tests (`NOSHAPE_RB_HOST=spark`, cargo -j 8), app builds and replays; **ymini** is rb.sh's
  default for psui* (one FIFO build slot, see MAC below), for what needs macOS; **vibe2** only when spark is held (cargo -j 3; its
  slot is for bool's gate and qa). spark is the user's production machine: DECISIONS "spark" first.
- Crate tests on spark: NO slot (lead 05:57; the slot is for replays, suites, gates, timing). Plain cargo queues itself, one at a time: sync with
  rb.sh, then run detached there (/root/psui-scratch/gpu-cargo.sh pattern: `nohup setsid`, ends ALL-DONE), since the ssh connection drops now
  and then and ends an attached run. Never start test binaries past cargo (par-test.py): that skips the queue. rb.sh drops env prefixes: set
  them inside the script. `git diff --name-only origin/main | xargs -r touch -c` first.
- Replays: detached through ~/bin/slot on spark, <=90 min a ticket, one display per ticket:
  `ssh spark 'nohup setsid bash -c "~/bin/slot bash ~/tmp/psui/fil.sh <app> <src> <out> <names…>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`
  (/root/psui-scratch/fil.sh; ends SIX-DONE in the .wait file). Older run*.sh scripts name vibex9 / vibe2 paths.
- The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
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
  Run: `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/noshape/… paths on spark, /home/ngyekta/… on vibe2). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## UPDATE (2026-12-22 18:48 UTC; wins over NOW below)

In order (lead 18:4x):
1. **351ba29f** (6 commits: labels, line reach, list drag, glyph row, script limit, matrix) is in the land queue's check since 18:12. Look with `git log origin/main`. If it fails, that
   comes first. When it's on main, queue the **eight commits in psui-uf3 (HEAD 12bf77ed27, clean)** at once: `bash /root/psui-scratch/land-eh2.sh` in the background. Wanted on main by ~23:00
   for the 05:00 release. The eight: `unread_dim` out; hole452's remembered value; custom table sizes; MAX / MIN beside the palette's tolerance button; the value with text above / below
   centred as one block; label rules from DIM-LABEL-FOLLOWS-2 (angle, parallel lines, arc length); the dimension orange once its palette is clicked into; the hole table's origin dot.
   Tested: ops 601 (up to d22d8e51f7), drawing 271, drawing-ui 246, scene 613, 0 failed.
2. **ahc68-bnd-v** (a real wrong pick): branch **psui-next**, b44341d5b9. Clicking a sketch line a dialog's field already holds, where it crosses in front of a part's edge, added the edge
   behind it; live takes the line out. Cause: with the feature's preview under the pointer, `before_edge_under` was always tried before `before_sketch_curve_under`; now
   `before_line_under` (part_studio/mod.rs) takes the nearer to the pointer, or the one in front when they cross there. Test a_held_sketch_line_crossing_an_edge_is_clicked_off.
   **The fix and both new tests have never run.** For the 05:00 release if green in time, but it must not hold up the eight.
3. **The permanent test of the user's variable case:** psui-next, 5ae3ceb118, an_open_sketchs_label_follows_its_variable (changed with the sketch open, reopened, changed while closed).
   - A run WITHOUT the fix waits for ymini2's slot, log /root/psui-scratch/two.log: there the crossing test should FAIL (shows that it catches the fault) and the variable test should pass.
     Then run both with the fix, from psui-next, and the Part Studio suite (sp5.sh) before landing.
4. **ahc68-bnd-u** (small, open): the picks don't join, and live marks the open entry's own "Edges, curves and sketches" list in error too; ours marks only "U profiles"
   (feature_dialog/ui_state.rs `item_fields` always writes "ok" for an inner list). Whether live also draws it red isn't checked.

- **The user's case, replayed (done, reported to the lead and qa):** hm1218-vars-a..e t1 match, 718 of 718 states, on lblapp (my build of 17:17 with 351ba29f in it, not the landed one). From
  a's shots: the label reads 85 reopened, 90 with the sketch open and reopened again, at the line's middle within 1 px, 18 mm below it. The lead tells the user once it's released.
- **DRW3 on spark** (inside ~/tmp/psui/oldtix.sh, result ~/tmp/psui/drw3.out, ends DRW3-DONE): drw-dimension-tolerance-max, -min and -text-above-below on lblapp2 (built at d22d8e51f7), to show
  that the MAX / MIN word and the text block match. Expected left: s8-s12 EDGE in -text-above-below. If they match, send qa the landed commit (promised) and write the TICKETS lines
  (/root/psui-scratch/tickets-todo.txt). The same ticket then runs uf5s.sh (USER-FLOW-5's shots, uf5s.out).
- **BOM table size:** live's lines, measured from its shot, are the sizes bom_table_sizes_as_lives checks, within a pixel. Compare our own shot (~/tmp/psui/uf5s/shots) once; else done.
- **The 37 old takes that differed** came from an old build; by cause in /root/psui-scratch/ot/classified.md: 18 look fixed in the tree, not confirmed. The rerun is oldtix-q3.sh on spark (these 37 first,
  results ~/tmp/psui/oldtix-n); changed 18:47 to use lblapp2 instead of the 15:36 build. fl91-curvature-front is an accepted difference (TICKETS FILL-ADJACENT-FACE-ERROR, qa told).
- **After 351ba29f lands:** the "landing 12-22" matrix rows to final; tick UI-SCRIPT-WATCHDOG-LONG-TAKES (it's in 351ba29f).
- **USER-FLOW-5:** 221 / 249 on both takes. Left: the hinge (skasm, exactly 90 deg), s256 + s283 (UF5-UPRIGHT-PICK), s299-s307 (the BOM's selection): don't change the app for them.
- **Asked of live2:** THIN-FACE-PICK, UF5-UPRIGHT-PICK, FRAME-MENU-LINKED-ROWS, three outdated takes to redo (cm375-empty-face-sel, fa143-r-neg, pi193-int-dim-length), the ten older drawing
  retakes. When those land, check Edit hatch, Edit detail and Replicate region, which clear the selection when they open (drawing_hatch.rs:317, drawing_detail.rs:182, drawing_replicate.rs:47, 79).
- EDGE-ON-FACE-PICK s14 and SK-PATTERN-SEED are near ties: nothing to do.

## NOW (2026-12-22 16:35 UTC; wins over everything below)

**Land:** queued 15:29 as 78c07d96, its batch being checked since 15:37 (watch `git log origin/main`). 16 separate commits: round labels; assembly (placing over a face, Insert's OK, Restore, Shift+N, first limit
change from zero); Loft / Boundary entries, two features' appearance; UF5 s221 + s209, folder count; drawings' reference rows and closed sheets;
assembly dialogs' tooltips (`os_ui::param_checkbox`, the value box's in quantity_field.rs); Insert image's library search; the comparer's
`renamed_feature_owner`; matrix rows; a selected mate connector measured; an empty assembly's Export notice; tests + AGENT_API.
If it fails: take the failing commit out, land the rest (lead 14:51). Tested: assembly, drawing, app-core, Part Studio libs, model-data,
ops coverage, assembly_measure and e2e (382) all green.

**In psui-uf3 on top of 78c07d96 (7 commits), to land next:** labels that follow (below); the line reach by tool (no tool 12 px, a drawing tool 15;
inside a region only level / plumb lines are held to the outside reach); the comparer fix; the UI script's limit 3 s a step (tick UI-SCRIPT-WATCHDOG-LONG-TAKES in
TICKETS once landed); a drag the list scrolled over Default geometry drops at its line; a level line's glyph row beside the walk onto it; matrix rows.
Green: scene 610, ops e2e 382, the affected Part Studio tests. Running since 16:32: the full Part Studio suite + app check (sp5.sh, /root/psui-scratch/sp5.log). Then land.sh.
**Comparer fix** for Section view's old Exclude | Include tabs (25 takes, /root/psui-scratch/ot/sectabs.list): queued alone 15:29 as 9043219c (same change as
38796897cf in psui-uf3: drops out at the next rebase).

**USER-FLOW-5:** 172/249 on both takes, the same steps, on the app without the commits. The replay on sp3's app is
in spark's slot queue (uf5c.wait, out ~/tmp/psui/uf5c; uf5n.sh refuses an app from before 15:28; the lead moved it up to third at 15:3x). If the queue is slow:
vibe2's slot with the green app (/root/green/noshape once the land is green). Both scores to the lead, what is left sorted by cause again (lead: s224-s307 will look different); the hinge's drag end (s178: live 89.722°, ours 89.857°, under a pixel).
`uf5all.py <take> <ours.json>` lists what differs (into a file).

**Old tickets (can wait, lead: replays of new work first):** 147 of 354 run, 109 match (111 with psui-tools). The second ticket waits in spark's queue (oldtix2.wait, about 10th). `ot-pull.sh`
refreshes ot/res.tsv, `tixdone.py` ticks. Rerun all that differ on the new app first. By cause (check first whether the take is old):
- newer build matches: asm418-insert-two-parts, cf137, bo128-pin-sub. Fixed in the land: asm418-insert-part1-twice, -cancel-x, ahc68-bnd-below,
  -loft-below, cv50-bridging, ev1212 rolled-back tooltip, two-rows appearance, second folder, msa436-mate-connector-vertex, exp377-asm-tab.
- stale or live's own: cm375-empty-face-sel, de49-moveface-rotate, fa143-r-neg, cl218 (cloud), pl383-material-search.
- core: cs62-deviation, -tolerance, fl91-curvature-front, mp410-variance. skasm: pi193-int-dim-length.
- ours, open: ahc68-bnd-u (doubled profile = error), -bnd-v (a click takes the overlapping held edge out), cell217 x2 (position),
  hole452-chain-metric (7 vs 4.6 mm), feat19 arrow drag 44.7 / 44.8, if358-cube-corner (a click by the view cube's near corner takes Front in ours,
  the corner in live: its knob is 60 cells in live, 42 ours, matrix row 612).
- ad404-3px-fast4: ours drags, live doesn't; by the code it shouldn't (ARROW_ARM_PX): rerun it alone before looking further.
- unread: asm-insert-spline-part-ok, bk471-sketch-extrude s113 (focus in a sketch), bo128-wall-sub (Sketch 11 not shown), dxf485-insert-fix
  (entity order: live's first is a circle, ours an arc).

**Sketch dimension labels (P0, lead): done, in the 7 commits.** crates/scene/src/dimension_labels.rs: a frame per dimension kind; `LabelPlaces::of(data)` before an edit,
`.carry(data)` after it. Hooks: `with_sketch`, a drag's release, `finish_dimension`, the shape adopted at opening and in Show dimensions (a variable),
ops `target` / `commit`. A label moved since, or of a dimension of no size, stays. sketch_get now says a dimension's `label`. Evidence: live2 hm1222-dimfollow (typed,
drags, 10 undos), live's stored labelAngle (from the first line) and labelDistance (from the vertex). Not seen on screen, asked as DIM-LABEL-FOLLOWS-2: an angle, a
variable, which of two parallel lines takes the label along, an arc's length (ours: in radii). No word from skasm in the relay file yet.

**live2** (answers: relay live2-c153-0750.md, last sections; REQUESTS): still coming PSUI-BATCH-1450 (item 2 is void: Front's "EDGE" after Enter in Text above was the
recorder's; asked what colour the dimension has at s9-s13, ours tan as drwm-5), DIM-LABEL-FOLLOWS-2, closedref2, libsearch2, DIA-ARROW-NEAR-RIM (retake),
hm1222-glyphrow2 (a jump, an upright line: don't code before it). A list of takes its recorder misread follows: check what we coded from them (DECISIONS 16:20:
confirm a surprising recorded state by a second kind of reading).
**Also:** nb.wait (hm1222-normband -> row 1170: live's line band 5 px rows at 3 of 4 sub-pixel positions, 4 at the other). The "landing 12-22"
matrix rows become final once the land is on main.
**USER-FLOW-4:** 534/534; left: diameter arrows, line reach and GLYPH-ROW-LINE (both in the 7 commits).
**Lead's rules:** never print step lists or matrix rows into the chat (files, counts); live2's questions in ONE batch; skasm's by the relay file.
**Not differences (don't reopen):** UF4 orange ring just after a click, the blue line at x 531, s246 / s300 previews, s48 (no move event).

## Earlier today (09:36; what is above wins)
- LANDED 099f1d0fea: a configured reference row's card, the tooltip panic (qa has the sha). 85500136fe scorer: qa re-scored, 396 of 427.
- LANDED: the two hover commits 3c3f02fae6 (09:11, in qa's CI run 51019461367) and ab30c88eaa (09:35, with a4ed3bba30; not in that run, the second CI run takes them). Lead and qa have the shas.
- THIRD LAND, queued 09:09 as 6e86a73e (not on main at 09:35), subject "psui: drawings: a click on a view under a closed sheet selects it…": the Sheets panel's arrow column and closed sheets (`closed_views`), Exclude from
  cut takes the nearer of two edges on one another (`hits_where`, `ModelEdge::depth`), a new Group's row, the bare value read for a fit, the runner's pick while another list is open.
  Tests: drawing-ui 270, drawing 241, ops 601 passed.
- HOVER-STALE-AFTER-EDIT (lead 07:59): the clicks are answered by live2's hm1219-sktools takes (js `pre` = live's preselection; /root/psui-scratch/pre_after.py tabulates it). Undo, redo,
  Delete, a chamfer's Enter and Escape out of a tool have no evidence: asked, HOVER-AFTER-UNDO. Ours in those cases is unchanged.
  Escape with no tool on: live keeps what is picked selected and lit (hm1217-keysel-d, -escsel-sk; key_pre.py tabulates before / after a key). Uncommitted test in psui-uf3:
  `escape_with_no_tool_on_keeps_the_line_under_the_pointer_lit` (sketch_hover_feel_tests.rs; Mac run, log ps-mac-esclit.log): green -> a matrix row and land; red -> fix ours.
- qa's 30 drawing takes (TICKETS "qa 12-22 08:0x"), what I found:
  - DRW-VPROPS-CLEARS-SELECTION: NOT "opening clears it". 21 of live's 31 openings keep the view; the ten that don't had the menu's row over empty sheet (1065, 298). Don't clear on opening;
    asked, DRW-MENU-ROW-OVER-SHEET.
  - DRW-HOLE-TABLE-ORIGIN-SELECTS: live's December takes read the same EDGE as ours; the five that differ are from 11-06 to 11-14. Asked, HOLE-TABLE-ORIGIN-LIT; if the recorder, a `since` mark.
  - DRW-DIMENSION-PALETTE: text above / below done; "MAX" / "MIN" waits for a shot of where live draws it (DRW-PALETTE-TEXT). DRW-ISOMETRIC-STARTS-PROJECTED done.
  - DRW-SECTION-EXCLUDE-PICK, DRW-FIT-TEXT-READOUT, DRW-EXPORT-OPEN-LIST-CLICK and the `managed_workflows` seed in two scenarios: done in the third land. Next: replay their takes
    (drw-section-exclude-from-cut, drw-dimension-tolerance-fit, -fit-tolerance-only, -fit-with-tolerance, drw-export-formats, drw-revision-table-bottom-to-top-ok, -hide-callouts-ok), then tick.
- WAITING in spark's slot (behind core-vol's and bool's gates): five assembly takes (~/tmp/psui/asm-px.wait, shots asmpx/; app psui-spark) for interaction-feel.md "Assembly list rows";
  drw-sheet-ref-change-config and drw-chooser-sort (~/tmp/psui/card-px.wait, cardpx/) for "Drawing Sheets panel rows", the card against live's
  drw-sheet-ref-change-config-2.png, and DRW-CHOOSER-READ-AS-PANEL. Don't rebuild psui-uf3's app on spark before card-px ends.
- uf4 looks read on main's app (/root/psui-scratch/mp, RP=mp; uf4canvas.py, uf4at.py, uf4w.py): s137-s248 and s509-s514 as live but for the two above. s249-s508 wait for
  skasm's next build; s515 on doesn't count. dr-b and manip-mf-look show Part Studio rows only.
- OPEN: P2 DRW-ORDINATE-MENU-ON-VIEW, ours: waits for live/drawing/extoveredge.json (asked), then the annotation's priority in crates/drawing build.rs `hit_reach`.
  drw-chooser-config-caret needs a studio both sides have ("audit 1990" is only in live2's document).
- live2 answered `drwlooks`, `grprow`, `extband` 08:04 (end of behaviours.md). Its Extend colours are the REACHED line's (ana_band.py, x 1100), not the picked line's,
  whose turn to orange (`extend_crossed`, from mc-reach-1122 R6) is open: asked, EXTEND-PICKED-LINE-COLOUR (-> live/sketch/extpicked.json). Don't change `extend_crossed` before.
  Still asked: DRW-REFCARD, DRW-EXT-OVER-EDGE, LINEREACH-DRAW, DRW-CLOSED-SHEET-REF (what clears such a selection, Delete on it).
- qa wants the score of drw-sheet-ref-change-config from card-px (its app has the fix) and of drw-chooser-sort.
- Runners: /root/psui-scratch/ps-run.sh <tag> <filters> (spark, detached), ps-macrun.sh <tag> <filters> (Mac), both part-studio-ui with a GPU required; card-run.sh drawing-ui; draw-run.sh <tag> <packages> <filters> on the host rb.sh picks; ops-run.sh <tag> the full ops tests on spark.
- Closed, don't reopen: tooltip expansion timing (~90 hovers; USER-FLOW-3 s109, uf4 s223/s240); uf4 s48; "Add comment" left out on purpose. USER-FLOW-3 474/481:
  s444-449 are bool's Shell.

## NEWER 2026-12-21 (written 2026-12-21 23:22 UTC; wins over STATE below)
- LANDED: abaa3a37 (ebff489e20), the Origin constraint fix (80aa87a53d; trim replay 223/223), matrix rows (f60247ae6c).
- IN psui-uf3, all COMMITTED (87614fc8df, 7efc4f8e9b, e2513d339d on 0b12666852), NOT queued: one test fails, see TESTS.
  1. Extend's pick: solid band #F2FF80, line faint on it, 11 px disc on the end, 6 px blue dot at the preview's end.
  2. Extend over a line's end lights the line + disc (uf4 s136; sketch_hover_pick starts from sketch_reach_pick).
  3. Tangent arc: no snap square before its start (uf4 s36).
  4. Line's H/V dash is #E2BC2C (sketch/52, uf4); a 3 point arc's stays #FECB33 (sketch-tools-1123). PER TOOL, both measured.
  5. No pointer dot before the first click with Line, Circle, Corner rect; arcs, conic, spline, text keep it (1123 shots).
     CenterRect / Point / Polygon / Ellipse unmeasured or from 1123's common rule: left as they were.
- UPDATE 2026-12-22 00:46 UTC (psui-uf3 QUEUED to land as 4039eab1, 7 commits; check `git log origin/main`):
  - Item 2's row failed because of the TEST: no GPU there, so a hover needs `place_pointer` + `ViewportEvent::Hover(None)`. Fixed,
    with Select's point as its control; sketchtools 10/10. e2513d339d's other groups were all green (scene 577 + 10, matrix
    274, feel 154, audit 138, rest 695).
  6. A NEW sketch's row (render_editing_placeholder) had no under-defined badge and tooltip; it has (uf4 s16).
  7. List rows (ui::tree_row, also assembly and drawing): 26 px apart, the fill 24 px (live's shots, all but ours' "Oo-"). NO live
     evidence for the drawing lists: they follow the shared row.
  8. A related row's 1 px #90CEF1 line, selected ones and the open sketch's own row too (485 of 485 live fills).
  9. ui-parity driver: "Edit" is "Edit…", not "Edit sketch appearance…" (uf4 s515 on was compared in the wrong dialog).
- TESTS all green on the Mac: scene 579 + 10, Part Studio UI 1348 + the list module re-run 32, assembly 295, drawing 234, app-core 130.
- RUNNING: vibe2 slot queue, rp10.sh (build of the same tree + trim, extend3, uf4 with shots -> ~/tmp/psui/rp10, rp10.wait).
- UPDATE 2026-12-22 00:55 UTC, waiting on runs:
  - rp10: next in vibe2's slot after qa's compat run (local copy goes to /root/psui-scratch/rp10). Read it with `RP=rp10 python3 look3.py 1 336`
    (badge, fill, related line per step, ours vs live; it flags rp9's old look, so it works), then `uf4cmp.py` and `extpx.py`.
  - USER-FLOW-3: /root/psui-scratch/uf3arm.sh waits for a green holding 444e0309eb, stages it on vibe2 and queues uf3g.sh (t1 + t2, shots
    -> ~/tmp/psui/uf3g). The scenario opens no "Edit" menu, so it doesn't need 4039eab1.
  - uf4 live shots: 73 from s336 on are left over from earlier takes; uf4look.py now skips any older than s01's. s1-s335 are fine.
  - uf4 s173-s335 on rp9: nothing new. s336-s514 can't be read on rp9 (built before skasm's s162 fix, our "single chain" notice covers the
    toolbar; the notice itself is right, live keeps it until x or the sketch closes). Claimed in the relay; read again on rp10.
  - Assembly rows: settled at 24 px (mass-override-1119's 26 px box is the Mass panel's selection box). Drawing rows: live2's shot asked.
- NEXT, in this order (lead 2026-12-22, written 2026-12-22 00:47 UTC):
  a. 4039eab1 (psui-uf3) is in the land queue, being checked on top of bool's: `git log origin/main`; if it fails, fix forward there.
  b. rp10 (vibe2, next in the slot queue after qa's release check: DON'T cancel or requeue it). When rp10.wait says RP-DONE, read
     three looks in our own app: the new sketch's badge (6), the 24 px fills (7), the related row's line (8); then 1-5. Fix
     what is off BEFORE s173.
  c. Row heights. Assembly list: checked against live, 24 px in 1727 fills (/root/psui-scratch/asmfill.py; shots in
     onshape-research/live/asm: q-matemsg2 552, q-matemsg 110, feel-1117 93, feel3-1118 44, triad-depth-1122 21, mate-keys-1118 16,
     asm-feel3-1118 13, ...). The only 26 px ones: 11 in asm/mass-override-1119 (b4-c3), all at y 156 with a #1651B0 line under them,
     beside 18 of 24 px there; not opened, so what they are is NOT confirmed (look before calling them no list row).
     Drawing list: NO live shot; the lead asked live2 for one of the sheets and views list. If live has 26 px, give drawings
     their own height (drawing_extra.rs, 5 tree_row uses).
  d. USER-FLOW-3 replay (hm1221-userflow3--t1/t2) on a green with core's 444e0309eb (asymmetric fillet: Fillet 1 should build);
     /root/green was 2fcd564c3a at 00:40, one commit too old. Judge the looks after Fillet 1, and the Boolean 1 / Draft 1 row
     lighting (s286, s326, s387; core's b5e2f14c5d).
  e. USER-FLOW-4 s173 on (skasm's s162 and s178 fixes are on main). s515 on counts only on a build with 4039eab1's driver fix.
- For a-b, compare rp10's pixels with live's: 1-5 (extpx.py, uf4look.py with
  rp9 -> rp10), 6-8 (uf4cmp.py <from> <to> <max>: toolbar and list boxes that change per step, live vs ours).
- uf4 s1-s172 toolbar and dialog looks: DONE by uf4cmp.py; besides 6-8 only s34 (after the arc menu closes ours lights the
  button under the resting pointer, live didn't: maybe the recorder's pointer, not chased).
- USER-FLOW-4 s1-s172: every sketch hover compared (scripts /root/psui-scratch/uf4look.py, uf4all.py, uf4where.py; live shots
  uf4/live, ours rp9/). Not mine: s80/s93 LEVELPAR (skasm), s164/s167 masked by s162. s67/s89 wait for LINEREACH-DRAW
  (REQUESTS). s48 = the recorder's move onto the resting pointer, not real. TODO: s173+ on a build
  with skasm's s162 fix.
- MAC: ONE slot, FIFO (~/noshape-host/slotq); rb.sh waits SILENTLY for it (even `echo`): list the queue before calling a run
  dead. The sketch UI suite takes ~22 min on 2 threads: split by module as t-par.sh does.
- vibe2: builds with -j 3 (earlyoom killed rp8's rustc).

## STATE 2026-12-21 19:45 UTC
HOSTS then (now: see Setup): app builds + replays on vibe2 through ~/bin/slot, NO timeout on the wait
(queue detached: `ssh vibe2 'nohup setsid bash -c "~/bin/slot bash <script>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`,
watch the .wait file); crate tests on ymini. vibe2: ~/agents/psui-uf3 (src synced at ae125bb, release binary built by rp6).
LANDED: c960c5657b plane pick ranking (s43 trace over a fill, s222 Top over Plane 1's edge) + 97d5701f0d runner trace hover.
LANDED ebff489e20 (psui-uf3): runner takes a plane's list row under a dialog when live clicked in the list's column (s330-337).
p360 (USER-FLOW-3 s1-360, ~/tmp/psui/p360, dumps in /root/psui-scratch/p360r): 338/360; s43, s222, s308-311, s356 = live.
Left: s330-337 (abaa3a37), related rows s286-295/s326-328 (core). USER-FLOW-2 t1 (uf2c): 315/317, both left = tooltip below.
TOOLTIP EXPANSION CLOSED (lead 19:4x): s109 (UF3), s19/s221 (UF2) = live jitter. All 8 USER-FLOW takes, ~90 toolbar hovers
resting 1.9-2.7 s: ~80 not expanded (rests up to 2.17 s, also 2.3-2.48 s), 8 expanded at 2.04-2.10 s, not stable between takes
(UF2 s221 t1 only, s251 t2 only). Ours: 2150 ms after the show (ui.rs TOOLTIP_EXPAND_DELAY) matches the 80. Don't reopen.
States after a hover's own step never carry live's tooltip (~180 dialog hovers): recorder artefact, run.py skips them.
NEXT: mx1 (rp7.sh, ticket mx1.wait, same binary -> ~/tmp/psui/mx1): hovcomb354-a + sktools trim/extend3 t1 for the matrix's
open rows (docs/parity/interaction-feel.md ~1153-1186). They predate fixes: S5 iso bb2e0d513a, S2 aac3ead6bf, Extend pick and
empty 253d22c4d1 + 887296dcc4, Trim band 0d8ac8c864: change the doc only on what mx1 confirms (lead). Extend preview width
(1184, live "7 px" with the pointer ahead): live2 EXT-AHEAD retake (REQUESTS 19:13, after HOOKPICK) into live/sketch/ext-ahead/;
live USER-FLOW-4 s139 (pointer ON the target) = a 3 px #449ccd line, as ours. Live shots of USER-FLOW-4 sit in
/root/live2-scratch/l24/ev/shots/hm1221-userflow4--t1-s<N>.png (pruned in ~a day). USER-FLOW-4 = 5acec89209 (533 steps):
skasm replays it and posts the step list; I take the look diffs (hover, glyph, dialog).
HANDED: s286/s326/s387 related rows = core (BodyDisplay.modified_by + per-face list, once the lead queues it; then I wire
related_features in behaviors.rs ~1790). s109 = live's own expand-edge jitter, left (lead agreed). New->Add, Split Keep tools =
core; s203 = skasm (request SKFILLET-RADIUS-WHICH-MOVES). Relay notes: live2-c153-0750.md (last sections), psui-1221-1108.md.
RULE (DECISIONS 828ea13846): one replayer per USER-FLOW take posts the step list; claim before fixing; never rerun a take to
recount (probes of a prefix in their own scenario dir are fine).
QUEUE: 1. USER-FLOW-4 look diffs (skasm's list). 2. mx1 rows. 3. related_features once core lands.
CONTEXT: summary scripts only (counts, one line per finding), sed <= 25 lines, never grep the transcript; end the turn at 200k.
TEST FILTERS: GPUI test modules are part_studio::sketch::ui_tests::<name> (feel, hover_matrix, snaps, sketch_hover, list,
dialogs...). Test runs: /root/psui-scratch/t-edge.sh pattern (filter by test name only; drop cocoa deprecation lines).
Worktrees (max 3): psui-uf3, psui-handoff.
Later: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77; S4/S5 rows; hovcomb-ps s262.
