# psui (Part Studio UI): current state
Updated 2026-12-25 07:10 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-flushdrag), psui-handoff (branch psui-secdrag; docs on psui-ho). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (12-25 08:16)

- **Orders (lead, ~07:50):** the two failing tests of the section and detail drags, the Midpoint tool, then the edge reach. The 17:00 candidate is named around 11:00. At most 40 lines per command, waits in the background with
  the turn ended; spark tickets of at most 40 min, 5 apps wide; report only a land or a failure; end the turn at 180k.
- **On main:** triad (ccb18bec37), midpoint rule (d914bda61e), drawing dimension drag (8016e8a512). Still owed for them: rows in docs/parity/interaction-feel.md with their takes (also the Ctrl box and leader cases);
  TAKE-ASM-BOX-CTRL ticked once a take on current main shows it.
- **psui-spark:** worktree, both branches, the copies on ymini and vibe2 and spark's target are gone (ymini2 has no copy under ~/noshape-host/agents). Left: spark's ~/agents/psui-spark/src, whose take scripts q7 needs (psui-handoff's copy
  there lacks them). Remove it by that name once ~/tmp/psui/q7.out says Q5-DONE.
- **1. Section and detail drags** (psui-handoff, branch **psui-secdrag**: the commit, a fixup!, then the Midpoint test; autosquash and split before landing). Not green yet.
  - `a_cutting_line_hovered...`: dragged across, the end moved about 3e-9 m along the line by the pixel's rounding, over the old 1e-9 limit. Now under half a pixel along counts as not moved (drawing_extra.rs, MoveSectionPoint).
  - `a_detail_circle_is_moved_by_its_centre_grip_only`: after a drag from the rim nothing is selected. Cause not known; guess: the press takes the Front view or starts a box (both clear the selection). The run prints what is hovered at the rim
    ("DBG hover" in the log; that print is already out of the commit).
  - Still missing against live: one letter of the cutting line moves alone (needs a place per letter; cut_line_looks takes the arrows' direction from the letters); an unselected circle's centre pressed moves nothing; the line's middle dragged
    selects nothing in the new takes, the parent view in drw-tools-1119 (second look first); ops' drag can't move an end or a letter; how views move together (dapp: sectiondrag s22, sectline2 s17, detail3 s23).
- **2. Midpoint, a sketch point first, then a straight part edge near its middle:** live keeps two picks, ours makes MIDPOINT (hm1224-edgemidp t2 s73 at 0 px, hm1223-edgemid2 t2 s108 at 6 px). capp (without the midpoint rule) does it too,
  so it's older. An arc's middle and 8 px and more along the straight edge match. In both takes the edge's middle lies about on the Origin: guess, not shown. New test `midpoint_on_an_edges_middle_over_the_origin_waits_for_a_third_point`
  (feel_tests.rs) prints the hover for each distance. Code: behaviors.rs ~5055-5090 (what is hovered), sketch.rs ~2780-2800 (the click).
- **Running for 1 and 2:** ymini2, unit psui-sd1, /root/psui-scratch/sd1.log ends "END rc".
- **3. Parallel-mate drag** (TAKE-ASM-FLUSH-PARALLEL-DRAG; psui-uf3, branch psui-flushdrag): my first test had the wrong setup (Part 1 wasn't fixed). In the take the pin stands in the fixed block's hole with a mate connector on its top,
  the press 21 px from it. Test rebuilt that way; it prints what is under the press. Running: ymini, unit psui-flush, /root/psui-scratch/flush2.log. To check if it fails: a press on a hovered connector is only its click
  (assembly_view.rs ~4000).
- **4. Triad replays** with run.py's `triad_as_live` (commit on psui-flushdrag, not landed; q6 done, spark s-q5/tappx): triad4 t1 matches; triad4 t2 s94 one still selected (live none). What is left in triad2 s44, triad3 s83, triad5 s13,
  triaddrag s72 is the ring's angle: live 20 deg, ours 17.044 or 15; triad5 s59 live 17.699, ours 15. Our snap (ring_snap) has live's 5 deg rule, so the angle before the snap differs: compare the triad's centre and the press
  (/root/psui-scratch/rings.py lists live's ring drags and pixels). TAKE-ASM-TRIAD-FIELD stays open. The seven asm-triad-* takes differ at step 2 in the menu's lit row (live 25/26, ours null) or its rows (rotate-90): not looked at.
- **run.py, to do:** a Part Studio POINT "of EDGE" compares as EDGE (live's reader calls an edge's midpoint EDGE; edgemid-face s109).
- **q7** (spark, waiting for its slot): 12 drawing takes, capp done, dapp's sectline and sectiondrag left ("no result" before: see the log's end).
- **5. Edge reach** (branch psui-flange3: 2919974658, a434cd672b): judge spark's s-pd/diff (18 of 239 played) on capp and mapp, 675 takes left. None that matches now may stop matching.
- **TAKES-1225-SELECT:** live2 answered (relay): after a box drawn at hand speed the next click works normally (empty clears, the selected point deselects). A 30 px box held 1.5 s swallows the click in four of four tries; whether
  speed or rest decides is still being measured. Compare `BoxClick` (sketch_mode.rs ~903) with the first part.
- **Mate dialog hovers:** live2's two takes are alike (3a6b8c4012); replay them on ours.
- **Then:** second take of the hole table; spark's uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112, not looked at);
  BSURF-ONE-U-ONE-V, PICKS-1223, DIALOG-FIELDS-1223, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15, TAKE-DRW-LEADER-SELECT s68, FLANGE-EDIT-HISTORY-ERROR (comes with the edge reach). When done with
  them, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp and s-* on spark by name.
