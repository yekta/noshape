# psui (Part Studio UI): current state
Updated 2026-12-23 02:54 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees /root/projects/noshape-wt/psui-uf3 (code, branch psui-tix), psui-handoff (docs only), psui-spark (branch psui-next3, batch 3, see NOW). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (2026-12-23 02:54 UTC)

**1. NEXT, from the lead (02:1x): the land check's noshape_part_studio_ui tests take 10+ min on vibe2, nearly all Mesa software rendering (llvmpipe).** Steps: (1) time the tests one by one, the ten slowest; (2) why; (3) LP_NUM_THREADS unset, 2 and 4 for the whole crate at the same shard count; (4) fix without removing or weakening a check, before/after minutes. A redraw loop that also happens in the app is a P0: tell the lead at once. Timing on spark or a Mac; on vibe2 only when nothing of a land is in check and load < 16 (the lead stopped my run there at 02:23).
- *Cause (read in the code, the gain not measured yet):* not the two compare tests (they draw no viewport, they only head the shards' lists). ~290 tests draw real frames (up to 2400 x 1600, 4x MSAA on llvmpipe, one at a time per process: the GPU lock), and the test pointer's `frame()` (part_studio/feel_tests.rs) asked for a NEW full frame each 10 ms step, changed or not. The assembly tests' `frames()` did the same, also in every `wait_until`. The app asks only on a change: no redraw loop in the app seen, so no P0.
- *Fix:* commit ae7151ad03 on psui-tix drops those requests. NOT ready: part-studio-ui has not been run with it, and in assembly-ui seven feel tests fail after 200 s waits (a_hidden_instances_hovered_row_outlines_it, a_dragged_fixed_part_shows_the_ground_glyph_where_the_drag_started, a_hovered_cylinder_side_is_outlined_round_its_image, the_second_pick_outlines_its_part_and_shows_plain_under_the_pointer, a_mate_dialogs_dots_are_white_and_the_first_pick_outlines_its_instance, a_selected_instances_hovered_face_lights_its_boundary, an_explode_drag_opens_its_step_dialog_with_the_arrow_on_the_moved_part). Probably (not checked) they wait for recorded frames that only the extra request drew: let those waits ask for a frame when none is in flight, as `settled_frame` (sketch_hover_feel_tests.rs) does, unless the app really misses a redraw there (then that is the bug).
- *Numbers so far:* vibe2, old code, LP_NUM_THREADS=2, one test at a time in 4 shards, load ~30, stopped at 654 of 1389 tests: 574 s summed, the ten slowest 185 s, the first 120 471 s. Slowest: feel::a_refused_corner_gives_the_edge_whose_far_end_is_nearest 37 s, bspline::bspline_faces_and_edges_of_an_import_box_select_and_grow_as_their_geometry 25, feel::a_plane_lights_6_px_past_its_edge 18.5, dialogs::the_dialogs_matrix_matches_live 18, feel::a_drawing_tool_preselects_no_face 17, feel::a_dialogs_active_box_filters_what_lights 16, a_cut_list_wheel_scrolls_the_panel_and_a_sideways_wheel_the_table 15, feel::a_click_beside_an_edge_selects_what_is_lit 15, dialogs::a_sketch_line_ending_on_an_edge_lights_over_it_for_a_profile 13, feel::a_vertex_clicked_again_under_the_preview_leaves_the_vertices 11.5. The hover matrix tests hadn't run. No before/after yet, no LP comparison yet.
- *Tools:* /root/psui-scratch/pstrun.py is cargo's test runner (on spark ~/tmp/psui/pstrun.py): 4 shards per set of PST_SETS (`new-0 old-0 new-2 new-4`: old = env PSUI_OLD, the number = LP_NUM_THREADS, 0 = unset), prints PST lines with wall, CPU and failures. `old` needs the toggle: the line ending `// AB-ONLY` (part-studio's copy: /root/psui-scratch/ab-feel_tests.rs; put it back uncommitted, never land it). pstspark.sh runs both UI crates; run part-studio-ui alone first. Start it as `systemd-run --unit psui-… -E HOME=/root -E PATH="$PATH"`: it then survives a session restart.
- After that: a default LP_NUM_THREADS in tools/tiers/par-test.py if (3) shows a gain.

**2. Batch 3** (branch psui-next3, worktree psui-spark): queued as **617a20a5** (5 commits), in check on vibe2 since 02:31 with skasm-land:a07643bb. Never stop it. 867cef91 shows FAILED (my stop): leave it.
When it's on main: in psui-handoff `python3 /root/psui-scratch/b3-ticks.py <main sha>`, land the docs, tell qa overlap-two-parts-menu-rows and rp517-chip-x are fixed.

**3. My tickets, psui-uf3 branch psui-tix**: nine commits on 164dcacb, not landed (psui-tix-backup = the old WIP commit; delete once landed). Land with land-eh2.sh. In order: test pointer (ae7151ad03, see 1; take it out if it isn't ready) / Tag refill / Hole keeps its deeper levels / Replicate's and pattern's row related / view labels / DIA-ARROW-NEAR-RIM / centerline grips with attach_centerline and docs/AGENT_API.md / Version properties' description / state readers (Mass Override, run.py's last digit).
- Passed: model-data, drawing, scene, drawing-ui, history-ui (all, on ymini2, 02:42, the split's code); ops (all, on spark, 02:36). **Not run yet:** part-studio-ui (it didn't compile until 02:35) and assembly-ui's tests of the Replicate row beside the seven failures above. Then the exchange suite's label positions.
- Tick when landed: DRW-CENTERLINE-END-GRIPS ~578 and FEEL-DRW-CENTERLINE-GRIPS ~2957, DIA-ARROW-NEAR-RIM. Ask live2 for the centerline tip square's rim colour (0x4d4d4d is a guess).
- Takes: tg166-tag-reedit s42; hole452-chain-metric s50, -chain-inch s56; mp413-override-mass s23; rp517-features-two s9, -repick-removes s12, -copy-row-tip s17; vp136-scale-ratio, drw-view-properties-scale-typed. Matrix rows with their takes.
- Replay ticket (33 takes): spark ~/tmp/psui/tixapp isn't built yet (`cargo build -p noshape` in tix2.sh failed on the compile error fixed since); then `ssh spark 'nohup setsid bash -c "~/bin/slot bash ~/tmp/psui/tix.sh" > ~/tmp/psui/tix.wait 2>&1 < /dev/null &'`, results ~/tmp/psui/tix/*.txt.

**4. Replays:** m1 is done, 34 of 41 match; its real differences are fixed above, the rest are the reader's (drw-dimension-text-above-below s9, drw-vprops-orientation-top-ok s4, frame-feature-menu-update-linked s5: live lists no fields in the Update dialog, ours two). m2 is running
(25 of 40 done at 02:11, one difference: drw-chooser-config-caret s5, its list row "audit 1990" isn't in our document). Tick with evidence: EV1212-FOLDER-ROLLBACK-UNPACK-RENAME, BRIDGING-CURVE-PICKS (cv50), DRW-INSERT-VIEW-DOC-PICKER (tm446), ASM-MEASURE-436 (verify).
Still open after that: UIP-CLICK-PIXEL-TOL, DEPTH-0157-HOLE, DEPTH-2021-PSUI, CASCADE-438, TABS-VERSIONS-378-381, TAG-FIRST-FIELD, DRW-VIEW-SCALE-ON-OK, RUNNER-TARGETS-356-413 (all in tix), SKETCH-PARALLEL-OTHER-SKETCH-WAKE (m2), FEEL-NAV-INERTIA; metal parked. 30 tickets were ticked in 5c7645457c.

**5. qa's sample-3** rows go ahead of the P2s when they come. **live2's open answers:** FOLDER-EXPAND-HOVER, MEASURE-ESC-THREE-FACES, DRW-REFCARD (a)(b), hm1222-matetips2, EXTEND-PICKED-LINE-COLOUR, DIM-INSIDE-LOOP, matrix row 721.

**6. Clean up when all has landed:** worktree psui-spark; branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,tixapp} by exact name (b2app after m2, tixapp after tix); ymini2 ~/noshape-host/agents/psui-uf3.
