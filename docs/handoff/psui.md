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

## NOW (12-25 01:30)

- **Lead 01:1x:** no new runs on ymini or ymini2 until the lead says qa's release checks there are done; spark for small jobs, one at a time. The land queue is held until about 02:10: queue
  green stacks anyway (fetch first, today's main's land.sh). Order: Ctrl box/leader, triad, edge reach, drawing dimension drag. Report only a land or a failure.
- **spark's slot:** skasm's bis.sh (00:59, at most 88 min) holds it; builds (dd-sp.sh, dbg.sh) and replays (crep.sh, pd-sp.sh) wait behind it by themselves. Results in `~/tmp/psui/`:
  dd.out (DD-DONE), dbg.out (DBG-DONE), crep.out (REPS, CREP-DONE; `s-crep/*.txt`), pd.out (PD-DONE).
- **(1) Ctrl box, leader, run.py** (psui-uf3, branch psui-ctrlbox on 5a64f4d866: 45763aebee, 00e36ec75c, 754262bbef; clippy and tests clean). When crep's box3, emptydrag2 and
  leaderdrag2 match (t1, t2): a branch at 754262bbef, rebased on main, landed alone. Then tick TAKE-ASM-EMPTYDRAG-CTRL, TAKE-ASM-BOX-CTRL, TAKE-DRW-LEADER-SELECT; feel matrix rows.
- **(2) Triad** (d5e1708666 on top of it, NOT queued). Fault: in the two triad tests a number typed after the SECOND drag never reaches the value box (no event at all), though it is
  there, focused, all selected. Reading the code found no cause (no interceptor, slices and focus look right). The run in dbg.out prints where the box is drawn, the key contexts and
  each key, after the first release, the empty click, before and after typing. **Uncommitted in psui-uf3:** that trace (`DBG` lines in assembly_panels.rs, `dbg_keys` and its calls in
  assembly_feel_tests.rs: take out before a commit) AND the new rule to keep (live hm1224-asm-triad3, two takes): a number typed while an arrow is held stays in the box and is never applied,
  Enter puts the drag's value back (`open_manip_value`, `apply_manip_value`, test `a_number_typed_while_an_arrow_is_held_is_never_applied`, not run yet). The replays in crep hold neither.
  live2 01:21: the second takes of triad3, -4, -5 are the same, but the first empty click after the BALL differs (kept / cleared): no rule on it (ours clears, as coded).
  Then: full assembly-ui tests, clippy, replays of triaddrag, triad2 (and triad3, -4, -5, ctrlbox2 when on main), land, tick TAKE-ASM-TRIAD-FIELD.
- **(3) Edge reach** (psui-handoff, branch psui-flange3, two commits, NOT queued; tests green, 1423). **The square stays 11 x 11:** on reach2-over t1 the new app has every edge as live
  (251 of 256 states, the old one 248), on reach2-hole t1 one wrong pick (s256, one pixel; the old one several). What is left on -over is in both apps: a corner one pixel too far (1267, live
  1266; the other corner is exact), and the edge's MIDPOINT taken where live takes the edge (s108, s114, over another part's face: asked of live2 01:25, EDGE-MID-OVER-FACE).
  Left: pd.out: a TEMP app (papp, pickdiff.patch, never in git) writes `s-pd/diff/<take>` where the two rules pick differently (1125 first takes). Replay only those, old app (capp)
  against new (eapp); none that matches may stop. Then land, close FLANGE-EDIT-HISTORY-ERROR.
- **(4) Drawing dimension drag** (psui-spark, branch psui-dimdrag, 2b190eea83 on d05a158454, NOT queued; hm1224-drw-dimdrag2 t1, t2 are on main): only the text (from 8 px) or an arrow moves
  it, by its other lines nothing moves (`Drag::HeldDimension`), Esc while held puts it back. Clippy clean; drawing and scene green; drawing-ui had 2 red tests, both the tests' own fault
  (fixed): the rerun is dd.out. Then replay dimdrag2 t1, t2 and the older dimension drag takes; land after (1).
- Section view drags (live2 00:14, first take) and section line ends (01:21, first run): wait for the second takes.
- **Small, settled (both ctrlbox2 takes), not coded:** a click on empty canvas clears a selected mate and part, but NOT a selected mate connector (Space clears all). Ours clears it:
  `click_select`, `None if !additive => clear_selection()`.
- **spark's uf lists** (uf5 6 of 18, uf10 6 of 9, uf6, uf9, uf8 none): `rm ~/tmp/psui/sq.stop`, then sq90.sh detached with uf5 uf10 uf6 uf9 uf8, but only after crep is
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
