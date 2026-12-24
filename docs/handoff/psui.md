# psui (Part Studio UI): current state
Updated 2026-12-24 10:20 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (2026-12-24 10:20 UTC)

**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). design and look ask before editing a part-studio-ui file I have open. Full tests of every touched crate before queuing. End the turn at 180k: check the context with agent_status on my own thread (my own guess was 100k too low at 23:2x). Report only lands and blockers, at most 40 lines per command. SLOT_FIRST only for live2's sketch sessions, up to 15 min, until 12-24 05:00.

**1. Landed today:** ff634f3855 Dimension, Coincident and Midpoint take a part edge's middle up to 10 px, the edge from 11 px.

**Queued to land** (for the 17:00 release, candidate 12:30):
- **def03b4c (sent from psui-handoff):** a fastener inserted on a selected hole counts as inserted: Undo on at once, the cross takes it away. assembly-ui in full: 306 passed.
- **psui-uf3 (psui-tix), sent 10:17, log land-tix.log:** Delete with only a sketch region selected says nothing could be deleted (433e3ad1d0); a test for an edge's middle over the Origin; the TILE-DRAG-MIDDLE tick. scene + part-studio-ui in full: green but for that new test's own mistake, fixed and passed after (run48).

**Running (vibe2 ~/tmp/psui):** v2app2 is built (09:58: main 58f500e8bd + 10 px + the first two psui-tix commits). uf5.wait: 18 takes into v2uf5 (waiting in the slot). uf6chain.sh follows it: 16 takes into v2uf6 (autosize2, autosize3, extdrag, fixplane, perpside-a, -b, rimtangent-edge, two takes each; un414-inch-type-units and fields-helix-end-point-profiles-3). uf6 all right: tick UNITS-PRESSURE-SEED and, with dlg3's matches, DIALOG-FIELDS-1223 (un414-mass-kg s14 and rel-props s13 are the recorder's).

**2. uf4's misses, each read:**
- sc17-edge- and -face-preselect-insert-ok: Undo is the app's (fixed above). The mates count is the RECORDING's: live's list shows "Fastened 1", its reader gives no mates.
- tileblue s148: the app's, fixed above.
- on-edges t2 s3 (title state) and edgemid2 t1's Midpoint tooltip (with or without its description): the other take of each has it as ours, so timing.
- edgemid s163 to s169 and s298 on: clicks at exactly 10 px, so the 10 px commit should settle them. s208 to s283 (middle over the Origin): the new test passes on main's click code, so cd8d323c fixed it; uf5 should confirm. edgemid2 s98 on: probably cd8d323c, uf5 says.
- userflow6: no result yet, in uf5.

**3. Open faults:**
- **Flange (FLANGE-EDIT-HISTORY-ERROR psui, P2), dumps of d and e read:** all four probe points lie on ONE round edge (r 10 at z 8), so a second click on it rightly deselects it. What is wrong: parts of that circle can't be picked, the same on two runs. e: (-5, 8.66) gives the face, (0, 10) and (10, 0) the edge. d: (0, 10) and (-5, 8.66) the edge, (10, 0) nothing, (-7.07, -7.07) the face. Points under 0.5 px off, reach 6 px. f (reorder and suppress only) is right, so it needs the sketch edit (dimension 60 to 70). Cause not known. The sweep test (a_round_edge_is_taken_all_round_after_its_sketch_is_edited: 72 points round the hole's top edge with Chamfer open, before and after the outer circle is dragged from 30 to 35 mm) PASSES on the Mac's GPU; the replays ran on Linux's software renderer, so run49.sh runs it on vibe2 now (worktree psui-spark, branch psui-fast; also kept in branch psui-flange, commit 9b727378ba; not landed). Read so far: the pick keeps any drawn edge pixel within 6 px, so where the edge isn't found its pixels are missing from the pick picture: either hidden in depth by the face or covered by another line whose id Chamfer refuses. If it passes on Linux as well: put the circular pattern and the typed dimension (60 to 70) in the test, as the probe has them. Probe files: /root/psui-scratch/probe; outputs uf4raw/173 and 174.
- **dlg3, 32 of 37:** sc17-insert-glide-edge s8: second take asked for in REQUESTS.md. un414-inch and -radian: units changed in steps the take doesn't replay, not ours.

**4. Next, in order:** run49.log (flange on Linux) and its fix; uf5, then uf6, each miss as app, runner or recording; live2's other new takes from the relay (rare-drag and the asm-*drag ones only with two takes); open tickets, P1 first.

**5. Disk:** on vibe2 ~/tmp/psui/v2src (1.9 GB), v2app2, v2uf4 and v2uf5 go once uf5 is read. ~/agents on vibe2 and spark was deleted by mistake at 08:32 (lead): a missing file after that isn't the code. Lasting data goes in ~/keep/psui on the host.

**Open with others:** live2: sc17-insert-glide-edge take 2, Tab after a greyed field in assembly and drawing dialogs. skasm: feel-hook s46, sketch-hover-dimension-states s10, sketch-hover-over-b s74.

**Scripts (/root/psui-scratch):** alldiff.py `<take> <ours dir> [s]` every differing step; lo.py `<take> <from> <to> [ours dir] [keys]` live beside ours; boxes.py sketch boxes in all takes; run33.sh psui-spark in full; run36.sh the app crate; v2refresh.sh merged source to vibe2; vibe2 ~/tmp/psui/v2runs3.sh `<list> <s a take> <display> [timeout]`. Local copies of the outputs: f3 (feel3), d3 (dlg3).
