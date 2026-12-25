# psui (Part Studio UI): current state
Updated 2026-12-25 15:05 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-flushdrag), psui-handoff (branch psui-burst; docs on psui-ho), psui-undo (branch psui-callout on psui-letter). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (DECISIONS 02:46 12-25): **ymini / ymini2** crate tests and clippy, at most ONE ticket of mine on each (`NOSHAPE_RB_HOST=ymini NOSHAPE_RB_ONLY=1`, one ticket with all steps, as fl9.sh); **spark**
  replays, pictures and the app builds they need (production machine: DECISIONS "spark" first), through ~/bin/slot, 5 apps, at most 40 min a ticket, scripts detached in ~/tmp/psui; **vibe2** only the land queue.
- Runs longer than a turn: `systemd-run --unit psui-<name>`, never a plain background task. land.sh of code as a unit too (precheck 90 to 750 s).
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

## NOW (12-25 15:25)

**15:25 update (first):** order from the lead 15:16: 1) the cutting line's body, 2) the hole callout, 3) the parallel-mate drag (it is the no-turn drag below), 4) edge reach. spark stays with the release until about 17:00, my jobs there
come back by themselves. All for the release after v0.4.114. At most 40 lines a command, end the turn at 180k, report only a land or a failure.
- **Queued: the no-turn drag** af708b7b (from psui-uf3, branch psui-flushdrag; origin/queue/psui-uf3-af708b7b). Don't run land.sh from psui-uf3 before it is on main: that would fold it. On main: tick TAKE-ASM-FLUSH-PARALLEL-DRAG and
  TAKE-DRW-HELD-POSITION, matrix row in feel-1225.
- **Landing: the hole callout** (worktree psui-handoff, branch psui-callout, 8d181ef396 + 53b6ea9d34 with ticket and matrix row; unit psui-land, /root/psui-scratch/land-callout.log). live2's twelve takes agree in every pixel. Not QUEUED
  there: run it again.
- **The cutting line's body** (psui-undo, branch psui-cutbody, d38954c0a7, with the matrix rows for the line's body, end and letter and the circle's centre): `Drag::Held { select }` holds it, a selected line frames its section blue. Full
  drawing-ui and scene tests were green but for that frame, coded since; again as cb2 on ymini2 (/root/psui-scratch/cb2.log). Green: rebase, land from psui-undo.
- **The click after a slow box in a Part Studio** (psui-uf3, branch psui-psbox, 50c3f4fa2a; live2 15:20, hm1225-boxout-ps, two takes): the box began as a long press and took something: the next click does nothing. A box that takes nothing
  swallows nothing. New test `a_part_studio_box_begun_as_a_long_press_takes_the_next_click`; pb1 on ymini (pb1.log). Green: matrix row, land once af708b7b is on main. In a sketch a slow box over nothing isn't measured.
- **Asked of live2 (relay, 15:18):** is a note dragged by its text still orange after the release (TAKE-DRW-LEADER-SELECT s68)? Ours keeps it selected.
- **TAKES-1225-TOOLTIP is live's timing, tick it:** 433 tool hovers in the takes: with the same 350 ms hover live's reader finds the description in 41 and only the name in 267, at waits from 2 to 15 s alike.
- **asm-triad-* menus:** live's menu opens upwards with its last row under the pointer, lit, as for a face's menu; ours lights such a row by the same code (os_menu.rs), so look on spark at where ours opens the triad's menu (its height).
- **Settled, no change:** triad4 t2 s94 (an outlier: every other take keeps the selection at the first empty click after a triad drag); drw-box s15 (live's pixels show the edge still orange, ticket ticked); assembly box then click
  (ours acts, as live); mate limits (live stops dead at them, Pin slot's 0 end too).
- **Midpoint, own sketch point first, then a straight part edge within 10 px of its middle:** live two picks, ours MIDPOINT with the EDGE (edgemidp t1/t2 s73, edgemid2 t1/t2 s108; the point lands exactly on the edge's middle, so the
  second pick is the edge, not its midpoint). Perhaps mended by skasm's 03665fb8f1 (the middle's window measured from the pointer's old place under Midpoint too) and 30145f538d: replay with those first. Not reproduced in a test (branch psui-midtest, two tests pass: one jump or five moves, a rest, block and half disc). Reading the code gave no cause. Next, on spark: play edgemidp to s73 with
  `hover`, `ui.hover_pick`, `ui.midpoint_armed` and the picked entity printed at the press. Also the tooltip "Midpoint (shift+m)" in ours only (edgemid2 t1 s68).
- **On spark, waiting by themselves** (arm the waits again: `waitq.sh <x>.out <X>-DONE`): q9 (rest of 22 takes on napp; sectline t1/t2 again with 3 apps), q10 (69 takes on bapp), pd3 (625 left, 30 differing). Don't sync psui-undo there
  before q9 and q10 are through: they read its take scripts.
- **Edge reach** (branch psui-flange3: 2919974658, a434cd672b): in the 18 takes where the old and new rule pick differently never worse, four better. After pd3: names in s-pd/diff not in diff18.txt go on capp and mapp with q5.sh. None that
  matches now may stop matching.
- **Tickets that wait for a replay:** TAKE-ASM-TRIAD-FIELD, TAKE-ASM-BOX-CTRL, TAKE-DRW-LEADER-SELECT (s68 is the reader's gap), PICKS-1223, DIALOG-FIELDS-1223.
- **Then:** mate dialog hovers (3a6b8c4012) replayed on ours; hole table (775e6e8874); spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes
  (vibe2 ~/agents/qa-parity/takes-rel112); BSURF-ONE-U-ONE-V, UNITS-PRESSURE-SEED (live2), TAKES-1225-TOOLTIP. When done, delete my apps (sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp) and s-* on spark by name.
