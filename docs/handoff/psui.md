# psui (Part Studio UI): current state
Updated 2026-12-25 14:20 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-25 14:20)

**14:20 update (first):** order from the lead 14:05: 1) burst drags, 2) the no-turn drag, 3) the hole callout after live2's second take, 4) the spark waits (spark stays with qa until the release is settled, maybe past 16:30: let
the jobs wait); then the parallel-mate drag, edge reach. All for the release after v0.4.114. At most 40 lines a command, end the turn at 180k, report only a land or a failure.
- **On main:** the box click (41c4cfd0d3) and the Enter test (39f2f7df63).
- **In the land queue:** psui-burst (89e9ac7c, from psui-handoff; run.py/ui_script plays live2's burst drags) and psui-letter (b3caa6e4, from psui-undo: the letter, the line's end, the detail circle's centre). After psui-burst:
  replay hm1225-boxhold2/3; TAKES-1225-SELECT closes with q10's evidence. After psui-letter: matrix rows (letter alone; line's end leaves nothing selected; detail circle's centre).
- **No-turn drag** (psui-uf3, branch psui-flushdrag): the wrong move was exactly along the line of sight: the pseudo-inverse kept the Jacobian's rounding there. Fixed in f9adf92cd3 (fixup of 450611bad1: cut-off 1e-5 of the norm).
  **fl9.log** (ymini; ONE, TWO, PROBES, TEST, MODEL, CLIPPY, END). Green: autosquash, land psui-uf3 with its five commits, tick TAKE-ASM-FLUSH-PARALLEL-DRAG and TAKE-DRW-HELD-POSITION. PROBES said "7 match" of 14 at fl8:
  compare with main's number before landing.
- **Take seeds** (same branch): 47 scenarios now start with the fillet radius / chamfer distance live's account had last used (reach2-hole s59: 1 mm against our 5 mm was only that). seedlast.py does it for new takes.
- **Hole callout** (psui-undo, branch psui-callout, b905626c95; HOLE-CALLOUT-BOTTOM-FACE): text reads left to right on the screen, a tie upwards, never mirrored; the shelf under its feet, 4.9 or 9.6 mm off the hole at 5.62 px/mm.
  **hc1.log** (ymini2; ONE, TEST, CLIPPY, END). Lands only when green AND live2's second takes agree (relay live2-c153-0750.md; bottom and back face points still being recorded).
- **Cutting line's middle dragged:** the state reads an edge of Top, drw-tools-1119 the parent view; ours selects the parent. live2 records it (sectmid): change nothing before.
- **Settled, no change:** triad4 t2 s94 (an outlier: every other take keeps the selection at the first empty click after a triad drag); drw-box s15 (live's pixels show the edge still orange, ticket ticked); assembly box then click
  (ours acts, as live); mate limits (live stops dead at them).
- **Midpoint, own sketch point first, then a straight part edge within 10 px of its middle:** live two picks, ours MIDPOINT with the EDGE (edgemidp t1/t2 s73, edgemid2 t1/t2 s108; the point lands exactly on the edge's middle, so the
  second pick is the edge, not its midpoint). Not reproduced in a test (branch psui-midtest, two tests pass: one jump or five moves, a rest, block and half disc). Reading the code gave no cause. Next, on spark: play edgemidp to s73 with
  `hover`, `ui.hover_pick`, `ui.midpoint_armed` and the picked entity printed at the press. Also the tooltip "Midpoint (shift+m)" in ours only (edgemid2 t1 s68).
- **On spark, waiting by themselves** (arm the waits again: `waitq.sh <x>.out <X>-DONE`): q9 (rest of 22 takes on napp; sectline t1/t2 again with 3 apps), q10 (69 takes on bapp), pd3 (625 left, 30 differing). Don't sync psui-undo there
  before q9 and q10 are through: they read its take scripts.
- **Edge reach** (branch psui-flange3: 2919974658, a434cd672b): in the 18 takes where the old and new rule pick differently never worse, four better. After pd3: names in s-pd/diff not in diff18.txt go on capp and mapp with q5.sh. None that
  matches now may stop matching.
- **Tickets that wait for a replay:** TAKE-ASM-TRIAD-FIELD, TAKE-ASM-BOX-CTRL, TAKE-DRW-LEADER-SELECT (s68 is the reader's gap), PICKS-1223, DIALOG-FIELDS-1223.
- **Not looked at:** the seven asm-triad-* takes at step 2 (the menu's lit row: live 25/26, ours null).
- **Then:** mate dialog hovers (3a6b8c4012) replayed on ours; hole table (775e6e8874); spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes
  (vibe2 ~/agents/qa-parity/takes-rel112); BSURF-ONE-U-ONE-V, UNITS-PRESSURE-SEED (live2), TAKES-1225-TOOLTIP. When done, delete my apps (sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp) and s-* on spark by name.
