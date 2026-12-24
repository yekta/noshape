# psui (Part Studio UI): current state
Updated 2026-12-24 14:50 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-24 14:50 UTC)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread (my own guess was 100k too low at 23:2x). Report only lands and blockers, at most 40 lines per command. SLOT_FIRST only for live2's sketch sessions, up to 15 min, until 12-24 05:00.

**Read first on waking (14:50).**
- Both Macs are held for the release's timing and qa until about 15:15: start nothing there. The lead: test on vibe2 with rb.sh, cargo -j 4, no slot.
- `/root/psui-scratch/v2t.log` (unit psui-v2t; psui-uf3 worktree, branch psui-cross e73d65cca9 = the six commits below on main 90105be665): drawing, scene, drawing-ui, assembly-ui, ops, app-core on vibe2; ends V2T-END. Per crate vibe2 ~/keep/psui/v2t-<crate>.log. The ymini runs before it (ym4, ym5) gave no results: a compile error in a test (fixed), then stopped by the lead.
- **Lands by itself when green:** unit psui-dragland (/root/psui-scratch/dragland.sh, log drag-land.log: TESTS-GREEN / TESTS-RED, QUEUED, DRAG-END) waits for V2T-END and lands branch **psui-land** (psui-handoff worktree, c5a3498456: commits 1 to 5, not 6). Do not touch psui-handoff before DRAG-END. TESTS-RED: read the crate's log, fix on psui-cross and psui-land, land by hand.
- Landed: cffd656fda (a drawing's box lights nothing). Queued 14:0x from psui-spark: 7fddbcc9 (Tab after the page's last button comes to the dialog's first field; part-studio-ui 1416 passed). Result in vibe2 ~/land/results/psui-spark.log; its branch is psui-dlg.
- spark: sbuild.sh waits for skasm's and qa's runs (`~/tmp/psui/sapp.ready` says READY or BUILD-FAILED), then sq30.sh starts tickets of at most 30 min: the flange probes (s-probe), uf5, uf6, uf7, uf9, uf8. Results `~/tmp/psui/s-<list>/*.txt`, times in `times`, end `sq.end`. The local timer psui-sqstop touches `~/tmp/psui/sq.stop` at 15:00 by itself (the release's checks); after the release's old-look run remove it and start sq30.sh again: it goes on where it was.

**The six commits (branch psui-cross in psui-uf3):**
1. 9952f113c2 drawing views dragged together. Settled (hm1224-drw-viewdrag, -viewdrag2, two takes each).
2. e3d6f4a499 assembly parts dragged together. Settled (hm1224-asm-multidrag2, -4, two takes each).
3. 85f8376a36 an instance row dropped on another's middle goes below. Settled (hm1224-asm-treedrag).
4. cc84d6cb0a a note's leader dragged by its line moves nothing, the release selects it. Settled 14:45 (hm1224-drw-leaderdrag t1 = -leaderdrag2 t1 for the middle). Not compared with ours yet: -leaderdrag2 s37 to s66, a leader's TIP dragged (its view edge selected while held, cleared on release), its tail, the note's text.
5. 9b1cff4d70 Escape takes a dragged box off in a drawing. Settled 14:05 (hm1224-drw-box, two takes, pixels alike).
6. e73d65cca9 a crossing box dragged in an assembly lights nothing (removes BoxTouched, box_preview, crossing_tops). DO NOT LAND: see the next line.
**Crossing box in an assembly:** open. hm1224-asm-box2 (two takes): a crossing box from y 80 round both parts, pointer ending on empty canvas, outlines nothing; every drag from y 965 started below the canvas (it ends at y 961), so its half boxes and Escape say nothing. sel-gestures-1122's asm-box-crossing-mid is a real box WITH the part outlined #FFC20E. Either the pointer's place or a part only partly inside decides: six cases asked of live2 in the relay (14:4x). Then change commit 6 to that rule or drop it.
**Read a take:** drwr.py `<recording> [from] [to]` (drawings), asmrp.py `<rt/sc/x.json> <rt/out/x.json>` (assembly positions, selection, undo), shotpair.py (pixels between two steps), undosel.py (selection after undo).

**1. Landed today:** ff634f3855 (Dimension, Coincident and Midpoint take a part edge's middle up to 10 px, the edge from 11 px); 2602161b57 (a fastener inserted on a selected hole counts as inserted: Undo on, the cross takes it away).

**Replays run on spark now** (lead 11:04: never on vibe2 by day; 3 apps at a time). Scripts in spark ~/keep/psui (copies in /root/psui-scratch): sbuild.sh builds psui-spark's tree into ~/tmp/psui/sapp, with its source in ~/tmp/psui/ssrc (sapp.ready says READY or BUILD-FAILED); sq.sh and sq789.sh then queue the tickets; sruns.sh `<list> <s a take> <display> [timeout]` writes one line a take to ~/tmp/psui/s-<list>/ and s-<list>.done.
- The app holds main 6596d7ea6f, the Delete note and a TEMPORARY pick dump (NOSHAPE_PICK_DUMP=1 prints the ids round the pointer; last commit of psui-fast, never land it).
- s-probe: flange-probe-e and -d with the dump (the .stderr file, lines PICK-DUMP): which id covers the missing piece of the edge.
- uf5, 18 takes: userflow6, edgemid, edgemid2, edgemidp, edgecoin, centreother, axisreach, tileblue, sc17 edge and face, gsel.
- uf6, 16 takes: autosize2, autosize3, extdrag, fixplane, perpside-a, -b, rimtangent-edge; un414-inch-type-units and fields-helix-end-point-profiles-3. If those last two match: tick UNITS-PRESSURE-SEED and, with dlg3's matches, DIALOG-FIELDS-1223 (un414-mass-kg s14 and rel-props s13 are the recorder's).
- uf7: live2's six drag takes (first takes: change nothing before the second ones). uf8 (58) and uf9 (32): hover, selection and drag takes of 12-19 to 12-23 for which no matching replay is on record.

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
