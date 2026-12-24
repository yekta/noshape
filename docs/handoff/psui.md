# psui (Part Studio UI): current state
Updated 2026-12-24 10:50 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-24 13:06 UTC)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread (my own guess was 100k too low at 23:2x). Report only lands and blockers, at most 40 lines per command. SLOT_FIRST only for live2's sketch sessions, up to 15 min, until 12-24 05:00.

**Read first on waking (13:06).**
1. **The box fix** (a box dragged in a drawing lights nothing before the release): e959b3cdb2 on branch psui-box, worktree psui-handoff, on main 3e94d652c4 (conflict with main's new colour names resolved). Unit psui-box (/root/psui-scratch/boxland.sh) runs drawing-ui's full tests on ymini and calls land.sh only if they pass: read `tail /root/psui-scratch/box-land.log` (TESTS-GREEN / TESTS-RED, QUEUED, BOX-END; details in ymini ~/noshape-host/psui-keep/box.log). Don't touch psui-handoff before BOX-END.
2. **The three drags** in psui-uf3 (branch psui-tix, on fbd6081ad6): 6c5c7fc845 (drawing views, with the regenerated AGENT_API.md), 8de353d699 (assembly parts), 58589634cb (instance rows); b6d0663fb7 on top is the box fix before its conflict: drop it. At 12:57 all four passed the full tests on ymini: drawing 271, scene 661 + 11, drawing-ui 250, assembly-ui 307, ops 116 + 603, no warnings of ours. They need a rebase on main (drawing_view.rs conflicts: main says `sheet_marks().selected.hex()` where ours says `DRAWING_SELECTED`) and the tests again (/root/psui-scratch/ym4.sh, unit psui-ym4, about 30 min), then land each whose second take agrees.
3. **live2's takes, in /root/live2-scratch/l24/rt/out, not compared yet:** hm1224-drw-viewdrag--t2, hm1224-asm-treedrag--t2, hm1224-asm-multidrag2--t1, hm1224-asm-multidrag3--t1; and its two 12:44 notes to psui in /root/lead-scratch/relay/live2-c153-0750.md (lines 2610 and 2615; the second is about the views while held).
4. **Then (lead 12:21):** the dialog tickets; code and tests for Escape in a drawing box, the crossing box in an assembly and the leader dragged by its middle, each its own commit that then only needs its second take. spark stays the candidate's until the lead writes.
5. A pipe's exit code is its last command's: check `git status` after a cherry-pick, never `| tail` before `&&`; no `| head` behind cargo (it stops the build).

**0. New at 12:21.** psui-uf3 (branch psui-tix) held four commits (state and new ids above); the fourth, 2ef3687a7c: a box dragged in a drawing lights nothing before the release. That fourth one needs no second take: live's shots of 11-18 (drawing-feel-1118 F), 11-21 (fc-1121; its written note was wrong) and today's hm1224-drw-box t1 agree. The other three wait for live2's second takes (drw-viewdrag t2 / viewdrag2, asm-multidrag2 / 3, asm-treedrag t2).
- **Escape while a box is dragged in a drawing:** hm1224-drw-box t1 s99 to s104: the box goes at once and the release selects nothing. drawing-feel-1118 said the release still selects, and ours does that (`cancel`, drawing_tools.rs about 159; test `esc_mid_box_does_nothing_and_an_empty_box_keeps_the_selection`). Not coded: hm1224-drw-box--t2 decides.
- **Crossing box in an assembly:** hm1224-asm-box t1 s12 and s30 light no touched part while held; sel-gestures-1122 has it outlined, and ours outlines it (`Viewport::box_preview`, set in assembly_view.rs about 3488). asm-box t2 and asm-box2 s46 decide; s139 of asm-box2 is Escape during the box.
- **A note's leader (hm1224-drw-leaderdrag t1, first take):** hovered, the leader alone is lit and its edge is blue, not the note's text box; the note hovered lights its text box and that edge, not the leader. Dragged by its middle (s41) nothing moves, and the release selects the leader. OURS by the code: a press on the leader's line starts `MoveAnnotation` (start_drag, drawing_tools.rs about 2510), so the whole note moves, and the leader's hover lights the note (interaction-feel.md row "Note leader"). Not coded, waits for t2. The end drags weren't recorded (t1's Undo took the leader away); live2 is asked for them in the relay.
- Readers: /root/psui-scratch/drwr2.sh `<recording> [from] [to]` (state changes per step), shotpair.py `<take> x0 y0 x1 y1 a:b …` (pixels changed between two steps' shots).

**1. Landed today:** ff634f3855 (Dimension, Coincident and Midpoint take a part edge's middle up to 10 px, the edge from 11 px); 2602161b57 (a fastener inserted on a selected hole counts as inserted: Undo on, the cross takes it away).

**Lead 12:10, in force:** spark AND ymini2 are the release candidate's until about 14:45: until then only write and read code; tests and builds after that. Open tickets (hover, snap, selection, drags first, then dialogs) and live2's drags; two or three fixes at once, one commit each, land what is green. All of 09e9ce6b is on main (11:21) and in the candidate. psui-uf3 (branch psui-tix) holds three commits, see "Drag fixes".

**After about 14:45, on spark:** the lead stopped my app build at 12:07 (not the code's fault), so sq.sh and sq789.sh ended and NOTHING is queued there. Start again, after `cat ~/.slot-q/*` shows the candidate is done: sync psui-spark with rb.sh, then on spark `rm ~/tmp/psui/sapp.ready`, and detached (`nohup setsid bash … > x.wait 2>&1 < /dev/null &`) ~/keep/psui/sbuild.sh, sq.sh, sq789.sh. The lists uf5 to uf9 are in ~/tmp/psui, the flange probes in ~/tmp/psui/probe.

**Drag fixes, written, NOT compiled or tested (psui-uf3, branch psui-tix, three commits on main fbd6081ad6).** First thing at about 14:45 on ymini2: full tests of noshape-drawing, -scene, -drawing-ui, -assembly-ui and -ops (first `UPDATE_DOCS=1 cargo test -p noshape-ops --test all coverage::`: drawing_view_move has a new field `with`, so docs/AGENT_API.md changes; copy it back and commit). Land each only once live2's second take agrees (none recorded at 12:14; look in /root/live2-scratch/l24/rt/out for hm1224-drw-viewdrag--t2, -asm-multidrag--t2, -asm-treedrag--t2).
- 878d793e81 hm1224-drw-viewdrag s59: several selected views dragged by one of them move together, held (t1's shots by pixels: both move while held, both stay selected) and dropped; the aligned ones follow on release. `Drag::MoveViews` holds `views`. Not known: a selected view dragged by one of its EDGES (ours then selects the edge alone); ask live2.
- 770bbd3eac hm1224-asm-multidrag s36, s53, s9: a free part dragged takes the other selected free parts along, itself selected or not. In t1 only ONE part is ever selected (s3's click hit nothing; s68's Ctrl+click opened the row's menu, so s70's drag did nothing): both selected and one dragged isn't recorded; ask live2.
- 9dc57db305 hm1224-asm-treedrag s11, s2: a row dropped on another's exact middle goes below it (ours above).
- hm1224-asm-dialogdrag: by the code as ours (drag in the open dialog, Escape puts it back); uf7's replay says. hm1224-asm-box t1: nothing to change found. asm-triaddrag: read only by the replay.
- Reader: `python3 /root/psui-scratch/asmr.py <take name>` (from a worktree's root) prints an assembly take's steps with parts, selection and undo.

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
- **dlg3, 32 of 37:** sc17-insert-glide-edge s8: second take asked for in REQUESTS.md. un414-inch and -radian: units changed in steps the take doesn't replay, not ours.

**4. Next, in order:** the flange dump and its fix; uf5 to uf9 as they finish, each miss as app, runner or recording; live2's drag takes once they have two; open tickets, P1 first.

**5. Disk:** spark ~/tmp/psui/sapp, ssrc and s-* go once read (vibe2 is clean). Lasting data goes in ~/keep/psui on the host.

**Open with others:** live2: sc17-insert-glide-edge take 2, Tab after a greyed field in assembly and drawing dialogs. skasm: feel-hook s46, sketch-hover-dimension-states s10, sketch-hover-over-b s74.

**Scripts (/root/psui-scratch):** alldiff.py `<take> <ours dir> [s]` every differing step; lo.py `<take> <from> <to> [ours dir] [keys]` live beside ours; boxes.py sketch boxes in all takes; run33.sh psui-spark in full; run36.sh the app crate; v2refresh.sh merged source to vibe2; vibe2 ~/tmp/psui/v2runs3.sh `<list> <s a take> <display> [timeout]`. Local copies of the outputs: f3 (feel3), d3 (dlg3).
