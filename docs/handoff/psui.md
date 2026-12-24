# psui (Part Studio UI): current state
Updated 2026-12-24 15:22 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-tix), psui-spark (branch psui-fast), psui-handoff (docs only). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (12-24 18:26)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread every ten calls (a fresh turn starts near 90k). Report only lands and blockers, at most 40 lines per command.

**The lead's order (17:43).** 1) EDGEMID-S178: live's exact distance, the same on an arc, a limit that holds at any fraction of a pixel. 2) skasm's take player for edgemid takes. 3) The flange's round edge: the cause in code. 4) Spark replays as they come, then dialog differences by priority. **Sha list for the 05:00 release to the lead by 22:30.** At most 40 lines a command, end the turn at 180k with the handoff landed, never wait for the lead.

**Since then (18:26).** The leader-end fix landed: 3cc30f3923, 7d98bf7cf3 (add both to the sha list).
- **EDGEMID-S178, cause found:** the lead was right. Live's middle is at x 1082.5 (canvas centre); s162 clicks 1073 (9.5 px: the middle), s177 clicks 1072 (exactly 10.5 px: the edge); ours took the middle at <= 10.5, a tie. All of live's clicks there come from the left, arc and straight edge alike, so live's limit is only known to lie between 9.5 and 10.5. Set to 10.0 (behaviors.rs TOOL_MIDPOINT_WINDOW_PX), with a test on a line and an arc at 9.5 / 9.9 / 10.1 / 10.5 px both ways (the_dimension_tool_takes_an_edges_middle_up_to_10_px_along_it). One commit on branch psui-mid2 (worktree psui-uf3); both midpoint tests pass on ymini. part-studio-ui's full tests wait for ymini's slot (/root/psui-scratch/full2.sh, psui-keep/full2.log); green: land it and tick the ticket. Asked live2 for the right side and above / below (EDGE-MIDDLE-OTHER-SIDES in REQUESTS).
- **skasm's take player** (tools/ui-parity/play.py, branch agent/skasm-all, not on main; docs/handoff/skasm.md 3) stops at the first step on a model face or edge and at a dialog's ok, so it can't reach edgemid's s178 (the part is built first); `--graphics` was too slow for skasm. Read, not tried.
- **Flange (18:26), cause found, no edge is missing:** typing 70 over 60, the sketch's only dimension, scales the whole sketch, in live too (its hole goes from 10.184 to 11.882 mm at s101; ours the same factor). So the script's click at radius 10 lies beside the rim: in live 6.6 px from it (pixel 1064,488; rim 43.15 px from the centre), and live still takes the edge. A +-5 px SQUARE round the pointer reaches the rim there by its corner (43.4 px), a 5 px circle doesn't. Ours misses, so the open question is our reach on a diagonal: read PickBuffer::pick_reaching_exact / PickRules::pick (crates/app-core/src/viewport.rs), check against the reach takes with a diagonal offset before changing it, then a test with an edge 4 to 6 px off on the axes and on the diagonal. Branch psui-flange2 (psui-handoff): its sweep test expects radius 10 after the edit, which is WRONG (11.67); fix it or drop it, and drop the TEMP dump commit on top. The spark flange probe is no longer needed.

**Running (17:27).** (a) the leader-end fix and the empty-canvas drag test are QUEUED 14a42def (17:2x, drawing-ui 253 passed, 0 failed); result in vibe2 ~/land/results/psui-handoff.log; once landed, add both to the sha list. (b) psui-mid is read, see EDGEMID-S178. (c) spark: s-probe2, s-probe and then uf5 have waited in the slot since 16:18 behind qa, skasm and design.

**Looked at and already in ours, no code:** the view edge a note's leader touches lights with it (drawing_related.rs `leader_touches`), the assembly triad's 0.2 mm steps (`arrow_snap_step_for`), a part dragged with a new mate's dialog open and Escape putting it back (a_drag_with_a_new_mates_dialog_open_turns_the_pinned_part: a Revolute, nothing picked). Not covered by a test: one connector picked (the pick stays), both picked (the drag moves nothing), nothing left to undo after Escape. Takes hm1224-asm-dialogdrag and hm1224-asm-triaddrag t1/t2 are in the repo: replay them on spark after uf5.

**Read first on waking.**
- **On main for the 05:00 release:** the six drag and box fixes 8fa81537d3, 8cc99f933b, 5955b09ad4, 1a0569c534, 64e0d8f228, 999a8411db; before them d37f07c11c (Tab), cffd656fda (a drawing's box), ff634f3855, 2602161b57. The leader-end fix joins the list once landed.
- **The leader-end fix**, branch psui-tip in psui-uf3 (first commit on main 366127624d; the second is only the assembly test below). live2's two takes of hm1224-drw-leaderdrag2 are alike and pixel-identical, the rules agree with the fix. Its full drawing-ui tests: unit psui-tip on **ymini**, `/root/psui-scratch/tip.log` (ends TIP-END), waiting there behind another crate run. Green: land from psui-uf3.
- **Drags from empty canvas in an assembly** (hm1224-asm-emptydrag2, two takes, behaviours.md 55164): test `a_drag_from_empty_canvas_moves_the_selected_free_part` (commit 5145568fa7, branch psui-empty in psui-handoff): face, row, Shift, Escape held, Ctrl, both, the fixed one alone. Unit psui-empty on **ymini2**, `/root/psui-scratch/empty.log` (ends EMPTY-END). By reading, ours does all of it already; Escape while held is the doubtful one. Red: fix, then assembly-ui's full tests. Land both commits together.
- **EDGEMID-S178 (P2):** in live a whole pixel 10 px left of the middle takes the point, 11 px left the edge (Dimension s162/s177; Coincident hm1224-edgecoin s253/s277; hm1224-edgemidp s226/s270). By live's own point read-outs a pixel stands for its centre, half a pixel right: so 9.5 px takes the point and 10.5 the edge; every live click was on the LEFT of the middle. Ours: `update_hover` compares the raw pointer (no half pixel) with TOOL_MIDPOINT_WINDOW_PX 10.5, so 11 px should give the edge, yet qa's replay took the point. The canvas is NOT half a pixel off (1673 px wide in both, the same camera): the old guess is dropped. A copy of the middle left in the sketch isn't it either, as read in code (a sketch point is taken from 8 px). Cause open. The new test a_dimension_beside_an_edges_middle_taken_back_leaves_the_edge (feel_tests.rs, branch psui-mid, TEMP commit) makes and takes back the dimension at 14 distances on both sides; its failure text lists what each took. It uses a straight edge, the take an arc. READ 17:40 (ymini): on a straight edge ours takes the middle to 10.5 px and the edge at 11 px on both sides, dimensions made and taken back or not, so neither the number nor the history explains qa's s178 (the test's 'fail' is only my < 10.5 at exactly 10.5). Left: the take's ARC, or where the replay's pointer is. So spark's s-probe2 (UI-DUMP and PICK-DUMP lines) has to show the pointer and the middle. Fix with the pixel's centre, not only a new number, if that is what it shows.
- **spark:** the app is built (READY 16:18, psui-land + the TEMPORARY pick dump, branch psui-rp fefe57e56e, never land it); sbuild.sh looked for it in the wrong folder, fixed (sstage.sh stages it). sq90.sh goes on by itself: flange probes into `~/tmp/psui/s-probe`, then uf5, uf10, uf6, uf9, uf8. Nothing read yet. The background wait b7uzet84q watches s-uf5.done.
- **Not looked at yet:** live lights the view's edge a note's leader points to while the leader or the note is hovered, or the note selected (behaviours.md, "A note's leader dragged"); I found no sign of it in drawing-ui by a quick grep.
- Other open ones of mine in TICKETS: PICKS-1223, DIALOG-FIELDS-1223 (both wait for uf5 / uf6), FLANGE-EDIT-HISTORY-ERROR, BSURF-ONE-U-ONE-V s3 and s16, EV1212-TOP-DROP-ROW-TOOLTIP (needs a second live take).

**Lists on spark.** uf5, 18 takes: userflow6, edgemid, edgemid2, edgemidp, edgecoin, centreother, axisreach, tileblue, sc17 edge and face, gsel. uf6, 16: autosize2, autosize3, extdrag, fixplane, perpside-a, -b, rimtangent-edge; un414-inch-type-units and fields-helix-end-point-profiles-3 (if these two match: tick UNITS-PRESSURE-SEED and, with dlg3's matches, DIALOG-FIELDS-1223; un414-mass-kg s14 and rel-props s13 are the recorder's). uf8 (58) and uf9 (32): hover, selection and drag takes of 12-19 to 12-23 with no matching replay on record.
**Read a take:** drwr.py `<recording> [from] [to]` (drawings), asmrp.py `<rt/sc/x--tN.json> <rt/out/x--tN.json>` (assembly), shotpair.py (pixels between two steps), undosel.py. In live2's shots the canvas ends at y 961.

**2. uf4's misses, each read:**
- sc17-edge- and -face-preselect-insert-ok: Undo is the app's (fixed above). The mates count is the RECORDING's: live's list shows "Fastened 1", its reader gives no mates.
- tileblue s148: the app's, fixed above.
- on-edges t2 s3 (title state) and edgemid2 t1's Midpoint tooltip (with or without its description): the other take of each has it as ours, so timing.
- edgemid s163 to s169 and s298 on: clicks at exactly 10 px, so the 10 px commit should settle them. s208 to s283 (middle over the Origin): the new test passes on main's click code, so cd8d323c fixed it; uf5 should confirm. edgemid2 s98 on: probably cd8d323c, uf5 says.
- userflow6: no result yet, in uf5.

**3. Open faults:**
- **Flange (FLANGE-EDIT-HISTORY-ERROR psui, P2), dumps of d and e read:** all four probe points lie on ONE round edge (r 10 at z 8), so a second click on it rightly deselects it. What is wrong: parts of that circle can't be picked, the same on two runs. e: (-5, 8.66) gives the face, (0, 10) and (10, 0) the edge. d: (0, 10) and (-5, 8.66) the edge, (10, 0) nothing, (-7.07, -7.07) the face. Points under 0.5 px off, reach 6 px. f (reorder and suppress only) is right, so it needs the sketch edit (dimension 60 to 70). Cause not known. The sweep test (a_round_edge_is_taken_all_round_after_its_sketch_is_edited: 72 points round the hole's top edge with Chamfer open, before and after the outer circle is dragged from 30 to 35 mm) PASSES on both Macs and on vibe2's software renderer, so a dragged circle without the pattern doesn't show the fault. The test is commit 9b727378ba (branch psui-flange; also on psui-fast in psui-spark; not landed). Next: make it as the probe is: the 60 dimension typed to 70, the circular pattern of the hole instead of four circles, the app's 0.275 mm per px. If it still passes, replay probe e with the ids in the pick picture dumped round (-5, 8.66, 8): the pick keeps any drawn edge pixel within 6 px, so where no edge is found its pixels are missing, hidden in depth by the face or covered by a line whose id Chamfer refuses. Probe files: /root/psui-scratch/probe; outputs uf4raw/173 and 174.
  Read 12:14 from the probes' steps (/root/psui-scratch/flp): it misses only while Chamfer has NOTHING picked: then only (0, 10) gives the edge, in both; once an edge is picked every point does. So the plain edge isn't in the pick picture there (the picked one is), before any preview: e misses on its first hover. Suspected, not shown: the face pushed back too little behind a line on it with the camera left by the sketch edit (the test sets its own camera, which may be why it passes). The dump decides; else let the test keep the app's camera.
- **dlg3, 32 of 37:** sc17-insert-glide-edge s8: ours is right (two takes, relay 01:15; do not match main's empty s9 and s10). un414-inch and -radian: units changed in steps the take doesn't replay, not ours.

**4. Next, in order:** the flange dump and its fix; uf5 to uf9 as they finish, each miss as app, runner or recording; live2's drag takes once they have two; open tickets, P1 first.

**5. Disk:** spark ~/tmp/psui/sapp, ssrc and s-* go once read (vibe2 is clean). Lasting data goes in ~/keep/psui on the host.

**Open with others:** live2: Tab after a greyed field in assembly and drawing dialogs. skasm: feel-hook s46, sketch-hover-dimension-states s10, sketch-hover-over-b s74.

**Scripts (/root/psui-scratch):** alldiff.py `<take> <ours dir> [s]` every differing step; lo.py `<take> <from> <to> [ours dir] [keys]` live beside ours; boxes.py sketch boxes in all takes; run33.sh psui-spark in full; run36.sh the app crate; v2refresh.sh merged source to vibe2; vibe2 ~/tmp/psui/v2runs3.sh `<list> <s a take> <display> [timeout]`. Local copies of the outputs: f3 (feel3), d3 (dlg3).
