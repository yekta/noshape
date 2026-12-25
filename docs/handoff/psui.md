# psui (Part Studio UI): current state
Updated 2026-12-25 11:00 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-flushdrag), psui-handoff (branch psui-boxclick), psui-undo (branch psui-letter; docs on psui-ho). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (12-25 11:00)

**11:45 update (first):**
- sm-hem-edge 06 is settled (qa and lead told): nothing lights after a dialog's Enter until the pointer moves (live workflows-1123 03 s12-14); v0.4.113 lit a midpoint there, 1d5c8f90b4 ended it. Test case added (572e8f02da, in psui-boxclick).
- psui-handoff / **psui-boxclick**: ad8f8406f8 + fixup 2dcb2925a8 (test: finds an empty place that isn't on a plane) + 572e8f02da. live2's boxhold2 and boxhold3 second takes agree: box2 failed only in the test (no empty place near the box: everything there lights); a second fixup searches the open canvas and names what lit. LAND IT when /root/psui-scratch/box3.log (unit psui-box3, ymini2, queued 11:41) says ONE / TEST / CLIPPY rc 0: it runs the full noshape-scene and noshape-part-studio-ui tests. Autosquash the fixups first, then rebase psui-burst onto it.
- **psui-burst** (on top of psui-boxclick, 1 commit, not compiled): ui_script.rs plays live2's `burst` drags with the click after them. Test and clippy `-p noshape` (crates/app), land after the box fix, then replay hm1225-boxhold2/3 (live2 is landing them).
- spark: bapp is built (BB-DONE); q9 (22 takes on napp) runs since 11:26; pd3 has 639 takes left, 30 differing (11:13); q10 waits. ymini: fl7.log and let.log still wait for their ticket.
- Order after that: psui-letter (let.log), psui-flushdrag (fl7.log), edge reach. The lead (11:2x): all for the next release, test properly, no hurry for 17:00.


- **Orders (lead, ~09:00):** what is finished and green goes into the queue, else into the next release; then edge reach. At most 40 lines per command, waits in the background with the turn ended; spark
  tickets of at most 40 min, 5 apps wide; report only a land or a failure; end the turn at 180k.
- **On main:** triad (ccb18bec37), midpoint rule (d914bda61e), dimension drag (8016e8a512), **section and detail drags (0a03936549), Undo in a drawing leaves nothing selected (db884d280a)**. Still owed for them: rows in
  docs/parity/interaction-feel.md with their takes (also the Ctrl box and leader cases; the view-drag row's Undo is "nothing selected" now), once napp's replays confirm; TAKE-ASM-BOX-CTRL and -TRIAD-FIELD ticked with a take.
- **1. Parallel-mate drag** (TAKE-ASM-FLUSH-PARALLEL-DRAG; psui-uf3, branch psui-flushdrag, three commits, test edit NOT committed): the drag itself passes, clippy green; the test's last click missed the connector (fl6), most
  likely because the mate lets the part turn while dragged. The test places that click through the part's whole frame now and prints hover and turn: unit psui-flush on ymini, /root/psui-scratch/fl7.log ends "END rc". TEST and
  CLIPPY rc 0: commit as a fixup of aee21a8178, land psui-uf3 as a unit; tick this and TAKE-DRW-HELD-POSITION. Still failing: the message says whether the part turned or the app misses the glyph after a drag.
- **2. The click after a selection box** (TAKES-1225-SELECT; psui-handoff, branch **psui-boxclick**, ad8f8406f8): live's rule is a long press: held 0.5 s with the pointer still within 10 px of the press (x and y apart), then the
  next click does nothing, wherever it lands; else it acts. Fits 49 of 50 long presses recorded and all quick ones (boxrule.py), so the cases by box size and direction are gone. `ed.hold` (PressHold) is set for every sketch
  press. The geometry drag's `after_box = Any` is skasm's (told in the relay). Full scene + part-studio-ui tests on ymini2: unit psui-box, box1.out ends "MAC5-DONE". Land when green AND live2's boxhold2 t2 agrees (relay,
  after 10:17). Asked of live2: the same in a Part Studio and an assembly?
- **3. A cutting line's letter dragged alone** (psui-undo, branch **psui-letter**, e3c6df8c00; also drawing_move's `part` end / letter): unit psui-let on ymini, let.log ends "END rc" (DOCS, ONE, TEST, OPS, CLIPPY). Then copy
  docs/AGENT_API.md back from ymini (~/noshape-host/agents/psui-undo/src), commit, run the full ops tests, land. Left: an unselected circle's centre pressed moves nothing; the line's middle dragged selects nothing
  in the new takes, the parent view in drw-tools-1119 (second look first).
- **4. Midpoint, a sketch point first, then a straight part edge near its middle** (branch psui-midtest, 5a7867e2a3, two tests, both pass): live up to 10 px from the middle: two picks, no constraint; from 11 px MIDPOINT with the
  edge. In the replays (edgemidp s73, edgemid2 t2 s108) ours takes the EDGE where the middle lies over the Origin; shape, one jump or five moves, and a rest don't cause it. Left to try: the press held 100 ms, planes shown, the
  tool and points clicked with the real pointer, the odd canvas width. First napp's s73; if still MIDPOINT, play the take to s73 with the hover printed.
- **On spark** (jobs of mine wait in this order; its slot was busy with pd3 since 10:35, builds have their 20 minutes after each ticket): q9.sh = 22 takes on napp (s-q5/napp, q9.out "Q9-DONE"); bb.sh builds bapp (main + 1 + 2;
  bb.out "BB-DONE"), then q10.sh plays q10.lst on it (69 takes: every sketch box take, userflow6 and the other PICKS / DIALOG-FIELDS ones; q10.out "Q10-DONE"). Don't sync psui-undo there before q9 and q10 are through: they read
  its take scripts.
- **5. Edge reach** (branch psui-flange3: 2919974658, a434cd672b): in the 18 takes where old and new rule pick differently never worse, four better (flange-edit-history matches in full). pd3.sh plays the other 886 (pd3.out,
  "PD3-DONE", 764 left at 10:25; stop file pd3.stop); names in s-pd/diff not in diff18.txt go on capp and mapp with q5.sh. None that matches now may stop matching.
- **HOLE-CALLOUT-BOTTOM-FACE** (P1): waits for live2's views from below (asked 09:29 in live2-c153-0750.md, not answered at 10:50).
- **Triad:** ring_snap stays unless napp's triad2/3/5 differ. triad4 t2 s94: one still selected (live none). The seven asm-triad-* takes differ at step 2 in the menu's lit row (live 25/26, ours null) or its rows: not looked at.
- **run.py:** a Part Studio POINT "of EDGE" against live's EDGE (edgemid-face s109): older takes do read POINT of EDGE, so don't excuse it before a second reading. A dragged view reads EDGE while held in live, VIEW in ours.
- **TAKE-DRW-LEADER-SELECT s68:** the reader's gap (live never lists a selected note or dimension); close it once napp's leaderdrag2 shows no other difference. sectline t1/t2 with 3 apps if they time out.
- **Then:** mate dialog hovers (3a6b8c4012) replayed on ours; hole table (second take in, 775e6e8874); spark: remove ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue;
  qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); BSURF-ONE-U-ONE-V, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15. When done, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp,
  bapp and s-* on spark by name.
