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
## NEXT (12-01 22:57, start here)
HOSTS (user 21:45): replays + builds on VIBEX9 only; never build on vibex8 while a qa timing run holds its slot.
RUNNING: (1) task bhnr9zoip: ab-4 DONE 22:36; now `rb.sh vibex9 r65.sh r65 10 3` -> resp/r63-3.log (BUILT 22:49,
  waits for vibex9's slot behind qa's uishards run). (2) task by5jk21wr: Mac `cargo clippy -p noshape-app` (clip-app.sh
  -> resp/clip-app.log), still building at 22:55. When it ends run `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c
  "$(cat /root/psui-scratch/poll-mac.sh)" > resp/poll-mac.log` (clippy render+app+part-studio-ui; psui lib tests
  presel/loft/fill/boundary/constrained/feature_dialog/collapsed_array; render tests; assembly feel_tests x3).
NEXT REPLAY: after part 3, `rb.sh vibex9 r65.sh r65 10 q2` (~/tmp/psui/list-q2.txt = 58 takes: qa's dep5060 +
  dep6169 psui rows, the ahc68 six, rc68 all, cs62, mt64, ft63-groups-overlap*, ec67-override, cl69-reedit-pick, dp59
  six, sk28-chamfer-corner-typed-drag) -> read each with stepdiff.py (copy outputs from ~/tmp/psui/r63-q2 to resp/).
  Then A/B part 3 (nm-3), parts 5-9 one at a time. Click rule land (d7d0599776, alone) when 3-9 clean.
A/B PART 4 (ab-4 vs r63-4.log): sk35-coincident-points-ba 38->44, sk36-trim-dimensioned-line 28->44 better;
  sk28-chamfer-corner-typed-drag matched OLD only (new fails s20 geometry 35.10 vs live 39.82) -- but its only click
  that changes is the Top plane pick (sketch points identical: recorded 11-29, round at `at`): likely a flake; it's in
  q2: if it fails again, investigate before landing the click rule.
BRANCH COMMITS since b9fc67f493 (none landed, Mac checks pending in poll-mac):
- b5a2ce2756 UI-SCRIPT-PART-STUDIO-ON-ASM-START (dp59 x6): live2's runner runs every part-studio scenario with
  `studioOnly` (start's asm dropped) and pops the flag on commit; ui_script.rs opens_on_tab now opens area
  "part-studio" on the Part Studio unless a step names an instance (mass-properties-asm-two-instances,
  section-view-asm-instance were recorded on the asm). README start section updated.
- 20f66c33c7 P2 flake: wgpu-core 29.0.4 resource.rs:941 assert ("queue empty but fence < wait index") = two render
  threads in Device::maintain on the ONE shared offscreen device (renderer.rs shared_device; a previous test's
  noshape-render thread still waiting): renderer.rs `poll()` serializes device.poll with a static Mutex. No test
  (racy by nature); poll-mac runs the feel tests 3x.
- 59c691821f FIELD-TEXT-80-CHARS (cs62 x7): ui_state.rs cuts "other" rows' text at 80 chars (live state.js:57).
- 373fab5fe8 MUTUAL-TRIM-SECOND-FLIP: {"button":"Opposite direction","index":k} clicks the k-th flip in screen order
  (marks `flip-icon:<path>`; live runner: k-th visible flip icon). Only mt64-flip1/-flip2/-flip-both use index.
- 52329f49b5 CONSTRAINED-SURFACE-PRESELECT: part_studio/mod.rs preselect() fills a DRIVEN_QUERY array (an entry per
  entity; dialog fills defaults); test audit::a_preselected_vertex_fills_constrained_surface_vertices. Touches Loft
  profiles / Fill / Boundary / variable fillet preselection too: watch poll-mac + q2.
QA ROWS (TICKETS "qa 12-01 22:2x" dep5060 + "qa 12-01 22:4x" dep6169; qa ran on e5f9e8215/37c1e7927, WITHOUT
  b9fc67f493 / a175 / click rule): to mark in TICKETS after q2 confirms:
  - QUERY-FIELD-CHIPS-KIND / BOUNDARY-SURFACE-PROFILES (ahc68 x6, fb55-bnd-*): expected fixed by a175e8976a +
    b9fc67f493 (28d98455, queued since ~21:5x, not on main at 22:48) + bdf8b91d retakes; fb55-bnd-uv s10 is core.
  - FRAME-PROFILE-NAME (ft63-groups-overlap*): LIVE LEFTOVER: every Frame take of the morning opens on "1001" like
    ours; these two (15:17) on "Rectangular tube" remembered from an earlier take -> live retake, no psui change.
  - FRAME-LOCK-FACES-FOCUS (fr58 s4): live's state read before its >2 s round trip shows the new field; s5 live =
    "Faces to lock" focused. Ours immediate -> live slowness, not a target, if our s5 matches.
  - CUT-LIST-SELECT-ALL-FOCUS (cl69 s15): live focuses the revealed Frames; suspect focus_new_empty_field's `keep`
    (active Overrides array counted as an empty active field). Check our output first.
  - EDIT-CURVE-POINT-OVERRIDE (ec67 s10): check our "Add point override" click lands (controlPointEdits array,
    curve.rs:312); live adds "0: 0 mm;0 mm;0 mm", focus Points overrides.
  - ROUTING-CURVE (rc68 x8): title "(60 mm)" length is core; target length text, Orthogonal path "Previous" vs
    "Confirm", Bend radius rows (poly-override), re-edit focus Bend radius: read q2 output.
  - BRIDGING-CURVE-PICKS, FILL-POSITION-CONTINUITY, FILLET-VARIABLE-AND-CONIC, FILLET-PRESELECT-EDGE (mf57: click
    rule), COMPOSITE-PART-ROW-AND-EDGE-OWNER (rc56: matched in part x): read q2 output.
  - qa's Fillet 4 mm / Gusset 20 mm note: DROPPED (live: account leftovers).
FOLLOW-UPS: core Boundary diffs (fb55-bnd-block-edges s18, fb55-bnd-uv s10, ahc68-bnd-u s22) went via the lead.
  loft-surface-thin-tabs s5: no rule found. Lead report 22:36 sent (b5a2/20f6); report the rest after q2.
TOOLS: resp/r65.sh (x = extra.txt, other names = ~/tmp/psui/list-<name>.txt); psui-scratch/stepdiff.py <take> a b.
BRANCH agent/psui (rebased on main 19:10; 3626010c + 2d81af7a LANDED as ecb5b43a4a / 0a05326fe7), 2 local commits:
- d7d0599776 (was dea985d54b) NOT LANDED: ui-parity click rule (DECISIONS 12-01 SKETCH-CLICK-ONE-PIXEL + cde5149a7d):
  floor(take's `atExact`) else floor(our projection); sketch_point targets in takes from 11-26 14:05 keep round(px)
  at `at`. run.py live_clicks -> (at, exact, rounded); env NOSHAPE_UI_LIVE_AT / _LIVE_EXACT / _SKETCH_POINTS_ROUND;
  ui_script.rs `whole`. Land once the 10-part replay shows no regressions (lead OK).
- 92a4c003f8 NOT LANDED (Mac crate tests pass: ui_tests::audit:: 17, feature_dialog 9, loft 3, boundary 1, new
  a_collapsed_array_heading_click_opens_its_first_entry): live array-heading-click-1201 / ahc68-* (on main):
  COLLAPSE_ARRAY_ITEMS arrays: heading click 1 opens entry 0 (array active), click 2 makes the open entry's field
  active; an entry title click opens it (array active); a pick with the ARRAY active goes to the array (full: drops
  the first entry, shift_items moves open/closed marks); × keeps the array active; ui_state reads an opened array as
  query [titles + open entry chips] + the open entries' fields. Mac warnings action_context/open_menu_context are
  vendor/gpui-component (not ours). Land with d7d0599776 after the replay (or alone if the replay drags).
10-PART REPLAY (1159 takes, resp/affected.txt = ~/tmp/psui/affected.txt on vibex8/9). LEAD 17:40: vibex8 QUIET
  (qa speed timing P0) -> everything on vibex9 until qa reports. qa's run holds vibex9's slot since 17:12.
  - parts 0/1/2 DONE: 75/73/80 of 116. A/B on the OLD rule (ab.sh, ~/tmp/psui/noshape-old, NOSHAPE_UI_CLICKS_ROUND=1):
    part 0 and 1 NO regressions (asm26-hinge-limits-edit 31->44/48, feat20-moveface-arrow-drag 12->20/27 improve).
  - part x = ~/tmp/psui/extra.txt (31: rc56-rf-offset-past/two-faces/top-s1 for core, ahc68-*, fb55-bnd-*, loft-*,
    skdim18-dblclick-click-away, app44-appearance; out ~/tmp/psui/r63-x), then part 3 (out r63-3). Built on main +
    both commits. 2 h cap includes the wait: if killed, rerun the rb.sh line alone.
  - Then: A/B of parts 4 and 3 (nm-<p>.txt = `grep -E ": (step|recorded|no live|error|FAIL)" r63-<p>.log |
    sed 's/:.*//' | sort -u`, scp to vibex9, `ssh vibex9 'bash ~/tmp/psui/ab.sh ~/tmp/psui/nm-<p>.txt
    ~/tmp/psui/ab-<p>'`), then parts 5-9 on vibex9 one at a time (vibex8 only when the lead frees it).
    Compare per take: `(x/y states)` new vs old (part 0/1 method); regression = fewer states / matched old only.
    Parts built after 92a4c003f8 also carry the array change: check collapsed-array takes against both.
CORE rc56 (core 4228e11f, via agent_status first): 8d3381f523 (main 15:13) fixes rc56-rf-offset-past/two-faces/
  top-s1; send core ONLY the ones still differing in part x of r64. (Our picks matched live; no doc dump needed.)
fb55-bnd-block-edges / line-condition: the heading click, fixed by 92a4c003f8; check in part x.
rc56-cp-open-select (lead's "row click"): affected index 705 -> part 5; read its diff there.
Dimension box left: an untouched new box doesn't round its text to workspace precision ("30.0148 mm" -> "30.015 mm").
mf57 SOLVED by the click rule (Chrome truncation; an analytic edge-distance fit would match 2 more hover points, low).
Open: asm43-explode triad, seeds waiting for takes (cv50, exp44, gu57 Length, gap 2 Fillet), core items (import24).
Live on main 12-01: batches 57-68, retakes 86336590aa, ahc68; batch 69 (Cut list) queued 08001a1d; all since
  14:58/15:02 record atExact.

## STATE 11-30 16:49 (older)
- CELL 6 committed and queued after 90807546 (hover under a reopened Extrude's preview as live: end cap lights only the
  arrow, a held region lights nothing, the reopened sketch's region lights as its face; PointerMove re-runs the pick under
  a preview). Mac run green 16:44 (hover_matrix, dialogs_feel, region, preview: 269/269); cell numbers TFn 402 (live 365),
  TFb 248 (249), PF 348 (308), CF 0, CW 0. Delete branch psui-wip-c6b.
- QUEUE: live batches 39+40 on main: replay batch 40 (asm40 mate offsets/flip/limits, connectors, mated drags) with the
  asm26/hist25 + mate rescore once 90807546 lands. Batch 41 (mate types, errors) queued at live; 42 (Gear, Rack, Screw
  relations, patterns, Replicate) follows.
  Batch 43 (assembly-everyday-live-1130.json, lands with 42 after 41): Hide/Show, Suppress, Isolate (no check mark,
  one Esc ends it), Measure 10/40/41.231 mm (Esc keeps the selection), Section view + its menu, Explode (triad drag
  Distance 6 mm, typed 30, edited 15), Move to new subassembly, Insert via the Assemblies tab, Edit in context (Part 2
  stays selected after Esc; Exit context stays in the Part Studio). Replay each batch once on main.
  Batch 44 (export-import-live-1130.json): Export dialog remembers the account's last format/version/units/Y up/
  individual files across documents; individual files on -> a tab's 3MF/STEP/Parasolid export is a zip, one file per
  part; STEP "Use latest version" = AP242; Import makes a Part Studio tab + a CAD Imports folder; appearance alpha 0..1.
  Check our dialog AND output files against the takes (bytes, triangles, bbox in the JSON).
## STATE 11-30 15:06 (older)
- P0 chain QUEUED 90807546 (14:58), rebased onto core's e7325f5d after 61373759 + ac73feb1 failed on its solver.rs
  conflict (skasm's batch 28 chamfer-leg return vs core's zero-length return: both kept). Carries the Windows fix,
  coverage, label/region fixes. Reported. After it lands: asm26/hist25 + mate rescore, batch 40 replay (0939b1b5 queued).

## STATE 11-30 14:05 (older)
- P0 chain QUEUED 61373759 at 14:02 (07148c87 + 4e92d9af + 9b28521d + the Hide instances coverage line; the 13:34 fail was
  that line). Reported to the lead. Rescore asm26/hist25 + mate takes once it is on main.
- fx8 (13:40): 861/862 green; an_edited_extrudes_region_shows_through_its_sides_as_live failed (the reopened sketch drawn,
  8 levels off live). Fixed: edit_sketches only feed picking (`sketches_pickable_now`), drawing unchanged. fx9 (resp/fx9.sh:
  hover_matrix, dialogs_feel, region, ops coverage + ui_parity) green 14:44; the label/region work committed and landed
  as its own chain (see the land line). Branch psui-wip-1350 can be deleted once it is on main.
- QUEUED NEXT (lead 11-30 14:1x, asm parked): replay live batch 40 (assembly-mates-live-1130.json, 15 asm40 takes; lands
  with 39 after 38) once on main, with the asm26 rescore. Live's rules: mate offsets move the part live in the open dialog
  and follow Opposite direction; limits added after an out-of-range drag snap the part to 0 at once; a connector clicked
  off centre goes to the face centre, on an edge to its midpoint with Z along the edge; a dragged Fastened/fixed part stays.

## STATE 11-30 12:56 (older)
- Test runs: fx4 (12:24) passed the label test, failed the crescent (reproduced) and hover cell 6. fx7 (12:34), after the
  edit_sketches fix: label + region tests pass, cell 6 still off (moved out, see NEXT). fx8 (started 12:4x, vibex9) = the
  pre-land check; read resp/fx8.log (FX8-DONE). Land: `git fetch -q origin && git diff --name-only origin/main | xargs -r
  touch -c && NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` (background, clean tree), then report to the lead (≤5 lines).
- IN FLIGHT (uncommitted; lead: ONE land with 4e92d9af + 9b28521d once green):
  - Label fix (bool b32 ext-add-scope-pick s73): reopened Extrude reads "Faces of Sketch N" when picked from its row (hidden
    Extrude param `groupedSketches`, mod.rs `keep_grouped_sketches`); test `a_reopened_extrude_reads_a_row_picked_sketch_as_its_faces`.
  - core b33 (1) rect-in-rect-unpick-inner: "Faces of" groups only the row's regions (`sketch_row_regions`, not inner), an
    inner region clicked adds "Face of" (live: ["Faces of Sketch 2", "Face of Sketch 2"]; the row picks the frame only).
    (2) face-circles-edit-pick-crescent: live SHOWS the hidden Sketch 2 while Extrude 2 is edited; ours kept it hidden, so the
    click took Extrude 1's face. Fix: `ui.edit_sketches` (a reopened feature's sketches) in `sketches_shown_for_now` and
    `nearest_region_hit(.., shown, ..)`. Test dialogs `extrude_region_clicks_add_a_holes_inside_and_unpick_a_reopened_crescent`.
  - ops ui_parity start: `"plane": "face through [x, y, z]"` sketches on a part face. ops coverage: "assembly:Hide instances"
    (my 55fb06e2's menu item) -> assembly_set_state (coverage:: passes).
  - Hover test hover_matrix `combined_hover_in_extrude_previews_as_live` = cells 3 + 5-sk-LN-facesel (interaction-feel "=").
  - resp/fx8.log: full part-studio-ui lib + ops coverage/ui_parity + model-data. Green -> commit, land ONE land.sh.
- CELL 6 WIP (branch psui-wip-c6b, 15:05; patch /root/psui-scratch/wip-c6b.patch): hover rules in apply_hover_pick /
  before_face_under(hover) / over_preview_end_cap: a held region lights nothing, an undrawn region gives way to its face,
  the preview's end cap lights nothing. With it TFn + TFb pass (TFb was None: the undrawn outer region had no pick id).
  Still off: PF 557 px (the pick goes through the see-through preview to the block top; over_preview_end_cap finds no
  CapEnd of the edited feature in self.display), CF 311 / CW 440 px. Debug showed the CF ray meets z=20 in Sq's OUTER
  region: check first whether the test's Remove (oppositeDirection: true) cuts a pocket at all, and our iso vs live's.
- NEXT (interaction-feel rows "Extrude (New)/(Remove) preview", ≠): cell 6 test in /root/psui-scratch/cell6.rs (paste back
  before the assert of combined_hover_in_extrude_previews_as_live). With the reopened feature's face sketch shown, ours hovers
  its regions but draws them heavier than a face (TFn 771 vs committed 397; TFb 560; live 365 / 249), and a picked region
  (Remove CF/CW) lights 727 / 874 px where live draws nothing new (0). PF (preview top): live lights only the depth arrow.
- QUEUED 07148c87 (my chain, with skasm's commits under it: 57 commits not on main). When it lands: rescore asm26/hist25
  (live retakes 8e14a959e6) + ~5 old-recorder mate takes + asm26-fastened-infer-face/-hole. If it fails: fix forward (Windows P0).
- Local 4e92d9af: T2 bench ops many_parts::big_studio_frame_and_pick_time. STEP hover fast on Metal (frame+pick 8.5 ms).
- REQUESTS 12:12: "Face of"/"Faces of" on Revolve, Thicken, regions (live).

## STATE 11-30 10:05 (older)
- QUEUED 40d9e368 (the P0 chain + batch 29 fixes; the 07:27 batch with bool went red 08:35 and was split). If it fails:
  fix forward at once (Windows P0).
- LANDING 853bbf91 + 2e1c179e: a configured variable's column reads "#width › Value" (config_group_name;
  cfg29-sml-variable-per-row s34, err29-config-var-deleted s34); "*" Select other `index` counts from 1 as live's runner
  (run.mjs rows[(index||1)-1]; ours was from 0: sel27-other-keeps-pick s13, -key-boss s10); UI timing `drawn` = when the
  frame with a new hover highlight (update_hover) or a click's result was shown (perf::HOVER_DRAWN / CLICK_DRAWN,
  perf::last_shown), medians column "drawn". part-studio-ui list module 9/9 (path part_studio::sketch::ui_tests::list::).
- Batch 29 replay 08:5x (binary with the 07:5x fixes): 11/21, 634/765. Left: the 2 above (fixed), asm tab name +
  4 timed dropdown picks (waiting on live, REQUESTS 03:45), sel27-other-twice-cycles s4 (.features.rows[1].related).
- Batch 30, round 1 (09:01, resp/b30t-0901.log): hover/select first frame 4-70 ms on cov2 and the STEP (live first
  220-1990 ms) but that is the first GPUI frame, not the highlight: rerun RUNNING with `drawn` (resp/b30t.log,
  B30T-DONE) and the cov2 list steps fixed (rows are only painted in view: scroll 100 notches to the end first; rollback
  to "B6" = live's 14 rows up; scroll1/spin upward over "Body draft edges"). Binary ~/tmp/psui/noshape-r29b (10:03).
  Then: compare with docs/parity/speed-live-1130.json, fix ≥100 ms and ≥2×, tell qa (ids from roster.md) + lead.
- A stray probe (b30-probe, my slot ticket from 09:00) may still run on vibex9 into ~/tmp/psui/b30p: ignore it.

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
