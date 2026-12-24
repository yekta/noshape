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

## NOW (12-24 18:58)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread every ten calls (a fresh turn starts near 90k). Report only lands and blockers, at most 40 lines per command.

**The lead's order (17:43).** 1) EDGEMID-S178: live's exact distance, the same on an arc, a limit that holds at any fraction of a pixel. 2) skasm's take player for edgemid takes. 3) The flange's round edge: the cause in code. 4) Spark replays as they come, then dialog differences by priority. **Sha list for the 05:00 release to the lead by 22:30.** At most 40 lines a command, end the turn at 180k with the handoff landed, never wait for the lead.

**The lead's newest order (18:59); it replaces the 17:43 one.** The edge-middle fix joins the 05:00 release if on main by 22:30, else the next; one message to the lead when it lands or fails.
- Edge reach (flange): wait for live2's numbers (EDGE-REACH-DIAGONAL, widened 18:59: up, sideways and 45 degrees, over the background and over another part's face, hover and click apart, edges and points). Before landing, replay every recorded pick and reach take before and after: none that matches now may stop matching. Goes in the release after 12-25 05:00.
- Meanwhile: 1) the lead put my two waiting spark tickets at the front of the queue. They still carry the probes' names but now run uf5 and uf10 (both probes' causes are found). 2) uf5 and uf6, then sc17 and tileblue: fix the real differences, hover, selecting, dragging and dialogs first. 3) Then the oldest open part-studio, assembly or drawing ticket in docs/TICKETS.md, P1 first.

- **live2 no longer reads REQUESTS.md (lead 19:15):** requests go at the end of /root/lead-scratch/relay/live2-c153-0750.md. Mine there now: the edge reach, an edge's middle from the right and on an upright edge, a row's tip after a drop, the thin strip's Part 2. Coincident and Midpoint are answered (hm1224-edgecoin, -edgemidp): pixel 1073 the middle, 1072 the edge, so the 10 px limit fits all three tools. Spark's first uf5 / uf10 ticket comes after qa's run, about 19:45. psui-mid2 passed clippy and is QUEUED.

- **Deadline 21:30 (lead, 19:50):** say to the lead which of qa's five takes are WORSE on main than on v0.4.112, judged by what a user sees or gets (picks, constraints, values, bodies). Worse: fix tonight if small and sure, else take the commit out. Same: the ticket stays open, find the first differing step and what live does. Better: note what is left. No own run needed: qa plays all five on v0.4.112 already (spark ~/agents/qa-parity/takes-v112, run.log, out, cmp); main's results are /root/qa-scratch/suites/main1224/ae5faece.txt.
- EDGEMID-S178 landed as 0552bf3b (19:26), on the 05:00 list: tick it. The flange sweep test (psui-flange3) passes; full part-studio-ui tests, then queue it.

- **First on waking: qa's five TAKE-* tickets (docs/TICKETS.md, 39defbc3a3, played on ae5faece97).** Three differ with my fix in the build: TAKE-DRW-LEADER-SELECT (3cc30f3923), TAKE-ASM-EMPTYDRAG-CTRL (7d98bf7cf3), TAKE-HOLE-TAB-WALK (d37f07c11c; its last five Tabs land on the browser's own controls, DECISIONS 12-14, so check whether anything else differs). TAKE-DRW-DIM-FIRST-EDGE: with Dimension on, the first edge counts as selected in live, not in ours. TAKE-DRW-HELD-POSITION: probably the test (our state gives the held place, live's model the old one). qa hasn't compared them with v0.4.112: if one of my fixes made something worse than there, tell the lead at once, before 05:00.

**Since then (18:58).** The sha list went to the lead at 18:58; add the edge-middle fix's sha once it is on main.
- **EDGEMID-S178, coded, full part-studio-ui tests 1419 passed, 0 failed (ymini):** live's middle is at x 1082.5; it takes the middle at 1073 (9.5 px) and the edge at 1072 (exactly 10.5); ours took it at <= 10.5, a tie. Now 10.0 (behaviors.rs TOOL_MIDPOINT_WINDOW_PX), tested on a line and an arc at fractions of a pixel. live2's EDGE-MIDDLE-OTHER-SIDES may move the limit. When landed tick docs/TICKETS.md line 9, naming the tests and the take.
- **Flange (FLANGE-EDIT-HISTORY-ERROR), what is known:** no edge is missing. Typing 70 over the sketch's only dimension scales the whole sketch, live's too; the click at radius 10 is then about 6.6 px off the rim, at a slant, and live still takes the edge. Ours, read in code: over its own part's FACE an edge reaches by the 11 x 11 px pick square (`far_exact`, hm1218-thinreach), over the BACKGROUND only by a 5 px circle (`pick_reaching_exact`, crates/render/src/renderer.rs: `square_of` needs `under`). The pointer there is inside a through hole, so over the background. Our 5 px over the background was only ever measured straight across (reach-px-1119, an upright edge), where a square and a circle agree. Probable fix: let the square hold over the background too. It touches every edge pick, so it waits for live2's EDGE-REACH-DIAGONAL (REQUESTS.md, asked 18:52, P2).
- The sweep test is corrected (rim at 35/3 mm after the edit) on branch psui-flange3 (psui-handoff, one commit, no dump). Result in /root/psui-scratch/fl2.out; if green it lands as a test. The TEMP dump commits (4945caf1ba, dfca8ae593) never land.
- **BSURF-ONE-U-ONE-V, my part:** s16's "Edit sketches" is coded (list_feel_tests, bs146-suppress s16); s3's EDGE is coded too: a click at a sketch line's middle picks its midpoint, read as EDGE without owner, beside the middle a SKETCH_ENTITY (hover_matrix_tests ~5021, hm1216-lkind / lmid2). Left: replay bs146-presel, -suppress, -u-v-one-each, -reedit-escape on spark, then tick.
- The feel matrix has no open row left but a Frame's row menu (REFERENCE-MANAGER-TABS, ticked). live2's answers of 12-23 (folder pill, connector on a cylinder's side, value hit box) are in ours by code and tests; of the view cube's edges only "the left edge does nothing" (behaviours.md 55061) isn't checked against `cube_hit`.
- **Next to check in ours:** behaviours.md 55201, a drawing dimension dragged by its text: a 5 px drag moves nothing and makes no undo step; a drag from the dimension line or an extension line moves nothing (one take; hm1224-drw-dimdrag, not in the repo yet).

**Running (18:58).** (a) psui-mid2 (psui-uf3, 3932917631): land.sh as unit psui-land since 18:51, its clippy waits for vibe2's one build slot; log /root/psui-scratch/land.log, then vibe2 ~/land/results/psui-uf3.log. Don't edit psui-uf3 meanwhile. After it lands delete vibe2 ~/agents/psui-uf3/target. (b) unit psui-fl2, the sweep test on ymini2. (c) spark: the two probe tickets waiting since 16:18 now run takes instead (sprobe.sh = uf5, sprobe2.sh = uf10, scripts changed before they started; the old ones are sprobe.old.sh, sprobe2.old.sh); after them sq90.sh goes on with what is left of uf5, uf10, uf6, uf9, uf8. Results ~/tmp/psui/s-<list>/*.txt, end sq.end.

**Looked at and already in ours, no code:** the view edge a note's leader touches lights with it (drawing_related.rs `leader_touches`), the assembly triad's 0.2 mm steps (`arrow_snap_step_for`), a part dragged with a new mate's dialog open and Escape putting it back (a_drag_with_a_new_mates_dialog_open_turns_the_pinned_part: a Revolute, nothing picked). Not covered by a test: one connector picked (the pick stays), both picked (the drag moves nothing), nothing left to undo after Escape. Takes hm1224-asm-dialogdrag and hm1224-asm-triaddrag t1/t2 are in the repo: replay them on spark after uf5.

**Read first on waking.**
- **On main for the 05:00 release:** the six drag and box fixes 8fa81537d3, 8cc99f933b, 5955b09ad4, 1a0569c534, 64e0d8f228, 999a8411db; before them d37f07c11c (Tab), cffd656fda (a drawing's box), ff634f3855, 2602161b57. Then 3cc30f3923 and 7d98bf7cf3 (a note's leader end; the empty-canvas drag's test).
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

**4. Next, in order:** the edge reach over the background once live2 answers; uf5 to uf9 as they finish, each miss as app, runner or recording; live2's drag takes once they have two; open tickets, P1 first.

**5. Disk:** spark ~/tmp/psui/sapp, ssrc and s-* go once read (vibe2 is clean). Lasting data goes in ~/keep/psui on the host.

**Open with others:** live2: Tab after a greyed field in assembly and drawing dialogs. skasm: feel-hook s46, sketch-hover-dimension-states s10, sketch-hover-over-b s74.

**Scripts (/root/psui-scratch):** alldiff.py `<take> <ours dir> [s]` every differing step; lo.py `<take> <from> <to> [ours dir] [keys]` live beside ours; boxes.py sketch boxes in all takes; run33.sh psui-spark in full; run36.sh the app crate; v2refresh.sh merged source to vibe2; vibe2 ~/tmp/psui/v2runs3.sh `<list> <s a take> <display> [timeout]`. Local copies of the outputs: f3 (feel3), d3 (dlg3).
