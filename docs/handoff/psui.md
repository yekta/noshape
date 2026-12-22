# psui (Part Studio UI): current state
Updated 2026-12-21 13:30 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests: rb.sh default host ymini (DECISIONS eb3f2900a9, rb-hosts psui* ymini; worktree based on eb3f2900a9+); its slot
  queue 2+ deep: NOSHAPE_RB_HOST=vibex9. Replays and app shots stay on vibex9.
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

## NOW (2026-12-22 03:08 UTC; wins over everything below)
Lead's order 03:08: (1) compact at 200k, (2) spark for replays, (3) crate tests with NOSHAPE_RB_HOST=spark, NOT render / scene / app until the lead
says a T1 passed there, (4) NOSHAPE_REQUIRE_GPU.
- SPARK (`ssh spark`; read DECISIONS "spark" first: the user's production machine, GPU blocked on purpose, no sudo, never work around
  /run/noshape-hold; ~/bin/slot there). Worktree /root/projects/noshape-wt/psui-spark, detached at 84401d399d (the green vibe2 has staged, a dev
  build). App built there (9m53, no package missing).
  Baseline: /root/psui-scratch/six.sh <app> <src> (6 short takes, shots, ends SIX-DONE) QUEUED on vibe2's slot -> ~/tmp/psui/six.wait, ~/tmp/psui/six/.
  spark's half is DONE (its ~/tmp/psui/six.wait, ~/tmp/psui/six/): wakefirst-a2 43/43, wakefirst-f 43/43, dlg-extrude-in 39/39, dr-b 42/42, manip-mf-look
  36/36, dlg-fillet-pre 12/34 (from s9 "5 mm" for live's "4 mm": ours or spark's? vibe2's take tells). 67-84 s a take.
  Next: vibe2's half (queue 5 at 03:50), compare states and shots, check the adapter is lavapipe, add an assembly take.
  numpy is missing on spark (run.py doesn't need it): compare shots here. Counts agree -> tell the lead, who announces it.
- NOSHAPE_REQUIRE_GPU=1 (not started): render and scene tests print "skipping" and pass without a GPU device; with it they fail (one shared helper).
  Set it in ci-os.yml's Linux job, tools/tiers/t1.sh on Linux and the land check. Check on vibe2 first.
- IN psui-uf3, 3 commits (b73f804b80, 21875025a2, b12bcdc777), NOT queued to land, TESTS NOT GREEN YET:
  b73f804b80 rows (drawing 26 px, assembly 24 of 26 px, related line drawn over the row). Its first run was red: `list` drops an item's own margin, so
  assembly rows stood 24 px apart: fixed in 21875025a2 (each item in a v_flex), with the pitch of instances and mates tested; the drawing test lacked a view.
  b12bcdc777 Extend's marks (uf4 s137-s143): picked line and its end unlit (`extend_picked`), no preview dot until the pointer moves, a snap's 17 px outline
  on the curve reached, band orange only on a move AFTER landing on the curve (read from s139 + R6; one shot asked of live2), nothing lit after
  the second click until the pointer moves. Two scene tests changed, one new feel row, 3 matrix rows.
  Tests: assembly 296 and drawing 235 GREEN (ymini 03:48), Part Studio UI 1350 green, 1 red (the new Extend row: a move in place lit the line again; a
  4th commit exempts Extend as Mirror is). The scene tests did NOT run there (empty line). RUNNING since ~03:52: /root/psui-scratch/t-ext-ui.log
  (spark: sketchtools, mirror, extend, hover_matrix; ends UI-DONE) and t-ext-scn.log (vibe2: all of noshape-scene; ends SCN-DONE).
  Both green -> `touch -c`, land.sh (4 commits). Then read the rows and Extend's marks in the app's pixels, and update the matrix rows.
- USER-FLOW-3 on 84401d399d DONE (vibe2 ~/tmp/psui/uf3g/hm1221-userflow3--t1, --t2; run.log): t1 474/481, t2 457/481 states; both first differ at
  s109 (the Sketch button's tooltip text). t1's others: dialog state ok / error and row state (6 steps). t2: 3 parts / 1 (3 steps) and row states.
  NOT done: which steps, the looks after Fillet 1, s286 / s326 / s387 row lighting, the step list in the relay.
- uf4 looks DONE for all steps with a valid live shot (s1-s533): s195-s199, s523 follow skasm's s178 geometry; s530 is the moment of closing. s48 closed
  (recorder artefact: moves to where the pointer already rests). "Add comment" is left out on purpose.
- Asked of live2 (queued on L4): a sheet row's arrow column hovered; a view under a sheet that isn't open clicked (live selects it, ours ignores it);
  a new Group's list row; Extend's second move on the curve.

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
HOSTS NOW: vibex9 down (lead handles psui-uf2 there): app builds + replays on vibe2 through ~/bin/slot, NO timeout on the wait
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
