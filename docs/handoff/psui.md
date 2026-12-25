# psui (Part Studio UI): current state
Updated 2026-12-25 04:51 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-25 04:51)

- **Landed:** Ctrl box, note leader, replay runner (7e7f0a86).
- **Lead 04:4x:** v0.4.113 is cut, land queue open, both Macs free for everyone; spark jobs at most 40 min, 5 apps wide; live2's midpoint findings into the midpoint rule, then queue what's
  green. Report only a land or a failure; end the turn at 180k.
- **1. Midpoint rule and edge reach** (worktree psui-handoff, branch psui-flange3: 2919974658, a434cd672b, 0eac5cb5f8, 8eb738c896). New in the last one: a jump to an edge's middle lights the whole
  edge with its middle marked until the next move (`midpoint_band`, `pointer_before`); the midpoint is kept to 8 px and gone at 9 (`at_edge_midpoint`, from the pixel's centre: agrees with
  icons2's 8.57 in / 9.56 out). Only with no dialog and no sketch open: other contexts aren't measured. Running on ymini2: /root/psui-scratch/mid1.sh (focused tests, clippy; mid1.out,
  MID1-DONE). Then: the full part-studio-ui tests, a replay of hm1225-edgemid-move and -face t1, t2 and the edgepick takes on an app with 8eb738c896.
- **The reach's replays** (old against new pick rule): 1125 takes at about 90 a ticket was too much. The outer loop is stopped; spark `pd2.sh` waits for the running ticket, keeps the takes named
  reach / pick / edge / hover / midpoint / select (746 before those done are taken off; whole list pdall.txt) and plays one 40-min ticket (pd2.out, PD2-DONE; results s-pd/ok, s-pd/diff). Of the first
  87, 15 pick differently somewhere (not judged yet): play those on the old app (capp) and the new one; none that matches now may stop.
- **2. Triad** (worktree psui-uf3, branch psui-ctrlbox: 9ca9dc9f66, 6d67234318, 4b24ef0c5c, 2cd91b8368; the first three commits there have landed, they drop in the rebase). The last one: the box
  goes when a drag starts, not at the press (a click on the triad lost it), and one left with Esc doesn't take the keyboard back. Running on ymini: tri1.sh (full assembly-ui tests, clippy; tri1.out,
  TRI1-DONE). On spark tapp2.sh builds the app with it over tapp (tapp2.out), trep.sh waits in the slot with triaddrag, triad2-5, ctrlbox2, box3 (trep.out, TREP-DONE; `s-trep/*.txt`). If trep
  started before TAPP2 was printed, its triad results are of the old app: play them again. Green: land, tick TAKE-ASM-TRIAD-FIELD, TAKE-ASM-BOX-CTRL, matrix rows.
- **Results 05:27:** midpoint: 48 focused tests and clippy green; the full tests run on ymini2 (/root/psui-scratch/mid2.out, MID2-DONE). Triad replays (app of 04:59, with 2cd91b8368): box3, triad2 t1/t2 and triad4 t1
  match; still open, all "live's box has the keyboard, ours none": triaddrag t1/t2 s20 (a click on the triad), triad3 t1/t2 s11, triad5 t1/t2 s13. In the app the keyboard goes after the refocus (or the click takes
  another way than the test's): find that first, don't land before. triad4 t2 s94 selection live 0, ours 1 (t1 matches). ctrlbox2 s23 is 1e-7 of a transform, not real: the runner should round it so the rest is compared.
- **Full tests (05:32), both red, don't land:** part-studio-ui 1422 passed, 3 failed: hover_matrix mid_hovered, mid_hovered_other_selected, mid_selected_hovered (hover_matrix_tests.rs:564-575), since 8eb738c896:
  see whether those cells reach the middle by a jump (then live's own path for them decides: the lit edge, or the test must come in by pixels) or whether the rule is wrong there. assembly-ui 314 passed, 1
  failed: the_triads_box_keeps_the_keyboard_and_counts_on:2782, the click on the triad: the box stays, the keyboard leaves it. The same as triaddrag s20 in the app, so the test shows the fault.
- **3. Drawing dimension drag** (branch psui-dimdrag, 2b190eea83, base d05a158454, in no worktree). 8 of 13 takes match. Differ: hm1224-drw-dimdrag2 t1/t2 (s4 selection, live 1, ours 0), ev1214-probe-drw-
  centerline-middle-drag (s7), hm1224-drw-box t1 (s4), hm1224-drw-viewdrag2 t1 (s2): play these five on capp (without the change); one that's there too doesn't count.
- **Asked of live2** (relay file): does the part under a resting pointer light when the BOM is closed with its button, and does hovering a BOM row light its part (for design: send live's answer).
- **Then:** spark's uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8, tickets of 40 min, 5 apps), tileblue; second takes of section view drag, section line ends, detail view drag,
  hole table (live2 has put the section drags' in behaviours.md); BSURF-ONE-U-ONE-V, PICKS-1223, DIALOG-FIELDS-1223, TAKE-DRW-DIM-FIRST-EDGE s15, edgemid2 t2 s108, FLANGE-EDIT-HISTORY-ERROR (comes with the
  edge reach). When done with them, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp and s-* on spark by name.
