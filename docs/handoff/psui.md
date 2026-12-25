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

## NOW (12-25 10:00)

- **Orders (lead, ~09:00):** what is finished and green goes into the queue by about 10:15 for the 17:00 release, the rest into the next; then edge reach. At most 40 lines per command, waits in the background with
  the turn ended; spark tickets of at most 40 min, 5 apps wide; report only a land or a failure; end the turn at 180k.
- **On main:** triad (ccb18bec37), midpoint rule (d914bda61e), drawing dimension drag (8016e8a512). Still owed for them: rows in docs/parity/interaction-feel.md with their takes (also the Ctrl box and leader cases);
  TAKE-ASM-BOX-CTRL ticked once a take on current main shows it.
- **psui-spark:** q7 is through (08:31), so spark's ~/agents/psui-spark can go, by that name (check first that psui-handoff's src there has the take scripts, or sync it).
- **1. Section and detail drags, and Undo in a drawing leaves nothing selected** (psui-handoff, branch **psui-secdrag**, two commits): full tests of model-data, drawing, scene, drawing-ui, ops and clippy green on ymini2
  (sd2.log); landing since 09:54 (/root/psui-scratch/land-sec.log). The take's section without a scale (sectiondrag s40) was the old drag moving the cut itself: gone with this.
  - Still missing against live: one letter of the cutting line moves alone (needs a place per letter; cut_line_looks takes the arrows' direction from the letters); an unselected circle's centre pressed moves nothing; the line's middle dragged
    selects nothing in the new takes, the parent view in drw-tools-1119 (second look first); ops' drag can't move an end or a letter.
- **2. Midpoint, a sketch point first, then a straight part edge near its middle:** live keeps two picks, ours made MIDPOINT (hm1224-edgemidp t2 s73 at 0 px, hm1223-edgemid2 t2 s108 at 6 px). The test for it (branch
  psui-midtest) passes, so it doesn't show the fault: it clicks right after the move, the take rests 0.6 s first. The takes play again on the new app (below) before anything else.
- **3. Parallel-mate drag** (TAKE-ASM-FLUSH-PARALLEL-DRAG; psui-uf3, branch psui-flushdrag, with two run.py commits): the part is dragged from a mate glyph over it; assembly-ui full 317 pass, one failed: the new test's last
  click, the triad probably in the way after the drag. The test clears first now; ymini, unit psui-flush, /root/psui-scratch/fl6.log ends "END rc". Green (TEST and CLIPPY rc 0): land it.
- **New app on spark:** nb.sh builds ~/tmp/psui/napp from ~/agents/psui-undo (branch psui-try: main and all of the above), then q9.sh plays q9.lst on it (18 takes, s-q5/napp, q9.out ends "Q9-DONE"). With them: matrix
  rows and ticks for 1 and 3.
- **HOLE-CALLOUT-BOTTOM-FACE** (P1, new, from design): waits for live2's views from below (asked 09:29, end of live2-c153-0750.md).
- **4. Triad replays** with run.py's `triad_as_live` (commit on psui-flushdrag, not landed; q6 done, spark s-q5/tappx): triad4 t1 matches; triad4 t2 s94 one still selected (live none). What is left in triad2 s44, triad3 s83, triad5 s13,
  triaddrag s72 is the ring's angle: live 20 deg, ours 17.044 or 15; triad5 s59 live 17.699, ours 15. Our snap (ring_snap) has live's 5 deg rule, so the angle before the snap differs: compare the triad's centre and the press
  (/root/psui-scratch/rings.py lists live's ring drags and pixels). TAKE-ASM-TRIAD-FIELD stays open. The seven asm-triad-* takes differ at step 2 in the menu's lit row (live 25/26, ours null) or its rows (rotate-90): not looked at.
- **run.py:** cd38a7e4c4 (psui-flushdrag, test_compare.py passes): a drawing's view and annotation places are compared at the release, since live's document has them unchanged while held. To do: a Part Studio POINT
  "of EDGE" compares as EDGE (edgemid-face s109); a dragged view read EDGE while held in live, VIEW in ours (viewdrag2 s2): same view, look at the held picture before calling it the same.
- **q7** read (results also in /root/psui-scratch/q7r; alld.py lists every difference of a take, recmp.py counts, undosel.py the undos). Every view position matches but for held steps: "how views move together" is
  no fault. detail3 from s59 is the rim's drag making an undo step (fixed in psui-secdrag). dimdrag2 ran on capp, without the landed drag: play it again on main. sectline t1/t2: "not done after 586s", play them with 3 apps.
- **5. Edge reach** (branch psui-flange3: 2919974658, a434cd672b): the 18 takes where old and new rule pick differently, played with both: never worse, four better (flange-edit-history matches in full). 886 takes left:
  spark's pd3.sh plays them (pd3.out, "PD3-DONE"; stop file pd3.stop); names in s-pd/diff that aren't in diff18.txt go on capp and mapp with q5.sh. None that matches now may stop matching.
- **TAKES-1225-SELECT:** live2 answered (relay): after a box drawn at hand speed the next click works normally (empty clears, the selected point deselects). A 30 px box held 1.5 s swallows the click in four of four tries; whether
  speed or rest decides is still being measured. Compare `BoxClick` (sketch_mode.rs ~903) with the first part.
- **Mate dialog hovers:** live2's two takes are alike (3a6b8c4012); replay them on ours.
- **Then:** second take of the hole table; spark's uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112, not looked at);
  BSURF-ONE-U-ONE-V, PICKS-1223, DIALOG-FIELDS-1223, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15, TAKE-DRW-LEADER-SELECT s68, FLANGE-EDIT-HISTORY-ERROR (comes with the edge reach). When done with
  them, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp and s-* on spark by name.
