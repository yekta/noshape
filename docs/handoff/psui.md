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

## NOW (12-25 03:00)

- **Lead:** replays in spark's slot play 5 apps, one job at a time, at most 40 minutes (a take that times out again with 3). DECISIONS 02:45: crate tests and clippy on ymini2 (one ticket at a time;
  ymini not yet), spark only replays, pictures and the Linux builds they need. The land queue is open. Report only a land or a failure. Order: Ctrl box/leader, triad, edge reach, dimension drag.
- **Running by themselves.** Land 1: unit psui-land1, `/root/psui-scratch/land1.log` (LAND-END). ymini2: unit psui-mac2, `/root/psui-scratch/mac2.out` (t3, c3: assembly-ui's full tests and clippy;
  th, ch: the midpoint tests and part-studio-ui's clippy; MAC2-DONE; logs mac2-*.log). spark `~/tmp/psui/`: pd.out (PD-DONE, playing since 02:48), ddr.out (DDR-DONE), trep.out (TREP-DONE, `s-trep/*.txt`).
  Don't sync psui-uf3 or psui-handoff to ymini2, nor psui-uf3 to spark, while these compile. Land from psui-spark only when psui-land1 has ended.
- **(1) Ctrl box, leader, run.py**: branch psui-land1 (worktree psui-spark), three commits on main. Read: emptydrag2 matches in both takes; box3 only s146 (Escape while the box is held: fixed in (2));
  leaderdrag2 s40/s42 are live's orange leader read as Front's edge, s68: after a drag of a note's TEXT ours keeps the note selected, live's list is empty (older than this change; look at live's shot
  s67 before changing it). When landed: tick TAKE-ASM-EMPTYDRAG-CTRL, TAKE-ASM-BOX-CTRL, narrow TAKE-DRW-LEADER-SELECT to s68; feel matrix rows.
- **(2) Triad** (psui-uf3, branch psui-ctrlbox, on main + (1); NOT queued): 9ca9dc9f66 the triad's box, 6d67234318 an empty click keeps a selected mate connector, 4b24ef0c5c Escape while a select
  box is held. The typing fault was only the test's: the value box is drawn in the window's front layer, which those tests didn't open (`open_from_top_on(.., true, ..)` now). New in it: a number typed
  while an arrow is held stays and is never applied (triad3); a click on the triad itself keeps the box's keyboard (triaddrag s20, ours lost it). No rule on the empty click after the BALL.
  Open: triad2 s39: after a ring drag, Escape, Ctrl+Z, an empty click gives our box the keyboard again, live has none: `refocus_manip_value` should not run once Escape has left the box
  (fix, test, before the land). trep replays triaddrag, triad2 to 5, ctrlbox2, box3. Then land, tick TAKE-ASM-TRIAD-FIELD.
- **(3) Edge reach** (psui-handoff, branch psui-flange3, NOT queued): 2919974658, a434cd672b (tests green, 1423; the square stays 11 x 11) and new 0eac5cb5f8 (was 84d2be7199), the midpoint rule: from far an edge's midpoint
  is reached only by way of its edge; `midpoint_off_part` (7 px out over the background) holds only where the midpoint is SELECTED (hm1220-edgepick's clicks took a selected one off, t1 and t2).
  Test `an_edges_midpoint_is_reached_by_way_of_its_edge`; it failed only because the test clicked one face twice within the double-click time (mended); everything else in part-studio-ui passed (1423). From one take (hm1225-edgemid-face t1; t2 was next on live2's L4): check t2 before the land.
  Asked of live2 for t2: from far the whole EDGE lit with its middle marked until the next move? Ours shows the mark alone at once; that look changes only on the second take.
  live2: a state that says EDGE may be the MIDPOINT (reach2-over s108, s114 are then no difference).
  Left: pd.out: papp (TEMP, pickdiff.patch, never in git, without the midpoint rule) writes `s-pd/diff/<take>` where the two rules pick differently (1125 first takes; `s-pd/ok/<take>` = played,
  "stopped at the time limit" in it: play again with 3). Replay only the takes in diff, old app (capp) against new (eapp); none that matches may stop. The edgepick takes need an app with
  0eac5cb5f8. Then land, close FLANGE-EDIT-HISTORY-ERROR.
- **(4) Drawing dimension drag** (psui-spark, branch psui-dimdrag, 2b190eea83 on d05a158454, NOT queued): clippy and the tests of drawing, drawing-ui and scene are green (01:58). ddr.out replays
  dimdrag2 t1, t2 and 11 older drawing takes with drags or hovers; a mismatch counts only if an app without the change matches there. Land after (1).
- Done: the N test on Windows CI (only the test read the clock; fb6ed5490a, in the candidate; the lead watches the run). EV1212-TOP-DROP-ROW-TOOLTIP closed.
- Section view drags (live2 00:14, first take) and section line ends (01:21, first run): wait for the second takes.
- **spark's uf lists** (uf5 6 of 18, uf10 6 of 9, uf6, uf9, uf8 none): `rm ~/tmp/psui/sq.stop`, then sq90.sh detached with uf5 uf10 uf6 uf9 uf8, but only after trep is
  done (one at a time). App there: 16:18's, without the edge-middle fix.
- sc17, multidrag4, dialogdrag: closed. The five TAKE-* against v0.4.112: compare when qa's takes-rel112 (vibe2 ~/agents/qa-parity) has run; tell the lead only if
  one is worse.

### Before 21:00 (still true unless said above)
**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). Full tests of every touched crate before queuing. End the turn at 180k (agent_status on my own thread every ten calls), handoff landed first. Report only lands and blockers. At most 40 lines of output a command, waits in the background, never on vibe itself.

**Answered to the lead (20:3x):** none of qa's five takes is worse than v0.4.112, nothing comes out of the 05:00 list. Read from the code and the recorded states. When qa's spark ticket `takes-v112` has run (spark ~/agents/qa-parity/takes-v112/run.log; a background wait, buydcji1l, may be gone), compare and tell the lead only if one is worse after all.

**Next, in this order.**
2. psui-flange3 (psui-handoff, the sweep test alone, passes): full part-studio-ui tests, then queue.
4. The rest of spark's lists, then the oldest open P1 / P2 of mine in TICKETS: PICKS-1223 (needs userflow6), DIALOG-FIELDS-1223 (needs uf6), BSURF-ONE-U-ONE-V s3 / s16 (coded; replay bs146-presel, -suppress, -u-v-one-each, -reedit-escape), EV1212-TOP-DROP-ROW-TOOLTIP (needs a second live take).
5. Unchecked in ours: a drawing dimension dragged by its text (behaviours.md 55201: a 5 px drag moves nothing, no undo step; from its lines nothing moves); the view cube's left edge does nothing (55061) against `cube_hit`.

**Spark (app of 16:18, without the edge-middle fix).** sq90.sh goes on by itself with uf5, uf10, uf6, uf9, uf8; results `~/tmp/psui/s-<list>/*.txt`, recordings in the numbered folders beside them, end marker sq.end. Read so far:
- uf10: treedrag t2 matches; dialogdrag and multidrag4 differ only in that old app, on main ae5faece97 both takes of each match in full (skasm b2f04cb83c, a70c9cf680). box3's "not a geometry target" is the old runner. The two drawing takes are qa's tickets.
- uf5: centreother t1 and t2 match. edgemid2 t2 s108 (Midpoint near an edge's middle: live has 2 selected and no constraint, ours made one) is probably the edge-middle fix: replay on a build with 0552bf3b. edgemid2 t1 s68 is the tooltip's second stage, shown early on a slow host.
- All other results are unread. When sq.end is there and read, delete ~/tmp/psui/sapp, ssrc and the s-* folders by exact name.

**Tools.** `/root/psui-scratch/states.py <take> <from> <to> <dotted path>…` prints live / ours per step (OUT=<folder> for another run's recordings; steps are 1-based). `run.py --compare-only --out <folder> <takes>` scores without the app. TEMP dump commits (4945caf1ba, dfca8ae593, fefe57e56e) never land. EDGEMID-S178 landed as 0552bf3b; vibe2 ~/agents/psui-uf3/target can go.
