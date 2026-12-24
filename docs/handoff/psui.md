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

## NOW (12-24 22:27)

- **spark is open again** for crate tests and replays (DECISIONS 12-24 22:19): one at a time through its queue, nothing heavy.
- **Windows CI test (lead, for 05:00, land by about 00:00, send the lead the sha):** fbde6ad9b0 on branch psui-turn in psui-spark. In tests a `cx.update` ends
  with a redraw and the viewport's clock is real time: a redraw over 500 ms ended the turn before the next read. Both tests that `expect("the turn")` now
  move the clock themselves (`test_clock`, `end_turn`). Every other reader of `animation()` was checked: own clock already (nav_feel_tests, 5488), or falls back to
  the camera, which is the same once the turn is over (16846, 18241), or waits for none. On spark `~/tmp/psui/turn-sp.out`: [full] part-studio-ui,
  [slow-new] both with a 600 ms late redraw put in (must pass), [slow-old] the same without the test clock (must fail). Unit `psui-turnland` lands it by itself
  when [full] and [slow-new] are green: /root/psui-scratch/turnland.log, ends TURNLAND-END.
- **psui-uf3, branch psui-ctrlbox, four commits, NOT queued** (37fa454760, f37c5e7aa5, b17c076091, 5d10e7110d). The Ctrl box now takes off PARTS only: a selected
  face, edge, mate or connector stays under every Ctrl box (live2 22:20: hm1224-asm-ctrlbox and -ctrlbox2, one take each, agree with each other; their second
  takes run tonight). Test `a_ctrl_box_takes_off_parts_only`. First run ever of this code and the triad's: spark `~/tmp/psui/tri-sp.out` (full assembly-ui,
  starts after turn-sp, ends TRI-DONE). If green, crepwait.sh there builds the app and replays box3, emptydrag2, leaderdrag2, triaddrag, triad2 (two
  takes each) in one slot ticket: `~/tmp/psui/crep.out`, ends CREP-DONE, results `~/tmp/psui/s-crep/*.txt`. If red: fix, sync with
  `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh true`, start tri-sp.sh and crepwait.sh again (both in /root/psui-scratch).
- **Land** those four only once the lead has named the 05:00 candidate. Then tick TAKE-ASM-EMPTYDRAG-CTRL, TAKE-ASM-BOX-CTRL, TAKE-DRW-LEADER-SELECT,
  TAKE-ASM-TRIAD-FIELD; rows in the feel matrix with their takes.
- **Small, new (live2 22:20, both ctrlbox takes):** a click on empty canvas clears a selected mate and part, but NOT a selected mate connector (Space clears
  all). Ours clears it: `click_select`, `None if !additive => clear_selection()`. After the second takes, next release.
- **Edge reach (flange, FLANGE-EDIT-HISTORY-ERROR, next release):** measured, hm1224-reach2-hole (t1 = t2 in all 48 cells) and -over (t1; t2 was
  recording at 22:24): a square everywhere, over the background and over another part's face too; hover = click. /root/psui-scratch/reachfit2.py fits our
  rule to the 61 rim cells: the circle we use there misses 10; the square we use over an edge's own face 7; that square reaching 4 px up
  and 6 to 6.5 px down (5.5 each side from the pixel's middle, across as now) 2. So: `pick_reaching_exact`'s `square_of` for every edge (drop `under.is_some()
  && !other_body`), and the square's centre and height in `PickRules::pick`. Check the own-face cases against the same up/down (6.31 px up: face; 6.10 down: face; both fit).
  A corner: one pixel further, square, lit at (6, 6), not at (7, 6). Replay every pick / reach take before and after; none that matches may stop.
- **spark's uf lists** (uf5 6 of 18, uf10 6 of 9, uf6, uf9, uf8 none): `rm ~/tmp/psui/sq.stop`, then sq90.sh detached with uf5 uf10 uf6 uf9 uf8, but only after crep is
  done (one at a time). App there: 16:18's, without the edge-middle fix.
- sc17, multidrag4, dialogdrag: closed. The five TAKE-* against v0.4.112: compare when qa's takes-rel112 (vibe2 ~/agents/qa-parity) has run; tell the lead only if
  one is worse.
- **TAKE-ASM-TRIAD-FIELD, coded** (assembly_panels.rs `show_drag_value`, `arrow_drag_goes_on`, `refocus_manip_value`; assembly_view.rs `AfterTriadDrag`,
  `kept_after_triad_drag`, `triad_at_click`; two new tests in assembly_feel_tests.rs). What it does, from two takes each:
  - The box opens at the first move, focused, all selected, and keeps that after the release. Esc while held: only the box goes.
  - The same arrow again with the box open and the part where the box says: 5.4, then -1.2, reads 4.2 mm. Rings start anew (asked of live2).
  - After an arrow or ring drag, clicks on empty space or on what is selected change nothing, every time (triaddrag s17 and s20). After the ball's drag
    only the first click (s129; s132 then loses the selection). After a plane square's drag: as before (asked). A double click clears as before.
  - A ring's angle has no minus: the axis turns round instead; typed angles outside 0 to 360 deg are refused (behaviours.md 49140).
  - A triad placed by a click lies along the part's axes, also while an exploded view is edited (no take shows that case).
  - Asked of live2 (relay, request 5, cases 1 to 8): more drags in a row, typing while held, a second empty click, another part's face, plane squares.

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
