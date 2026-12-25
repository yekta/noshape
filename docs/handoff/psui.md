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

## NOW (12-25 00:45)

- **Lead 23:3x:** the v0.4.113 candidate is named (fb6ed5490a), main is open. Land in this order, each once its tests and replays are green, one land at a time: (1) Ctrl box,
  leader, run.py; (2) the triad; (3) the edge reach (10 x 10 px square). Tests and replays on spark or ymini2; vibe2 only for the land queue. The Windows fix is on main.
- **Lead 12-25 00:0x:** the land queue on vibe2 is held until about 03:00 (qa's takes). Queue as usual, but fetch first and use today's main's land.sh (it skips clippy on vibe2);
  run clippy on spark or ymini2 before that. **Psui-uf3's clippy is clean** (00:12, all four commits).
- **psui-uf3, branch psui-ctrlbox, rebased on 5a64f4d866 and squashed:** 45763aebee (Ctrl box), 00e36ec75c (leader), 754262bbef (run.py), and the triad on top. None queued.
  The triad now also has live2's answers (relay 22:56, 23:31; first takes, hm1224-asm-triad3, -4, -5): after an arrow or ring drag the first click elsewhere changes nothing
  (empty space, or another part's face while the box is open), the second empty one clears; a plane square's drag as the ball's; a ring dragged again counts on from the first
  start (`triad_drag_goes_on`). **Land (1) alone:** a branch at 754262bbef (its assembly tests passed in the red run, all
  but the two triad ones; drawing-ui 254 passed at 20:48), after the replays of box3, emptydrag2 and leaderdrag2.
- **Second full assembly-ui run (23:57): 309 passed, only the two triad tests red.** So (1) needs just its replays. In both tests a number typed after the SECOND drag and Enter has
  no effect: the box and the part keep the drag's value. The box is focused with all selected at that moment (the tests check it), so the cause is after that. A trace is in the
  worktree, NOT committed: two `eprintln!("DBG …")` in assembly_panels.rs (events of the box; what `apply_manip_value` solved); take them out before anything is committed
  or landed. Its run (00:43, the trace is in the
  binary): NOT ONE event of the box, neither for the typed text nor for Enter, though it is Some, focused and all selected. So the keys don't reach it: most likely it isn't in the drawn
  dispatch tree then (`render_manip_value`, called at assembly_view.rs ~7480; `manip_box_pos` None?), or something above takes the keys. Next trace: `pos` in
  `render_manip_value`, and type after the FIRST drag too. The triaddrag replays in crep (30 typed + Enter) say whether the app has it.
- **Running on spark:** crep.sh, started 23:58: `~/tmp/psui/crep.out` (BUILT, one slot ticket, REPS, CREP-DONE), results `s-crep/*.txt`; its app holds the triad commit too, whose typing
  fault doesn't touch box3, emptydrag2 or leaderdrag2. **When those three (t1, t2) match: land 754262bbef alone.** Never sync psui-uf3 while tests run there: the sync deletes tri.log.
- **Edge reach:** render, app-core and part-studio-ui (1423) green on spark. Replay of reach2-hole t1: the old app misses several picks (Extrude's face for an edge, or none), the
  new one exactly ONE of all the cells: s256, the click at (946, 503), ours the edge, live the face (rd2.py lists such steps; the other differences are the Chamfer width, live
  "1 mm" ours "5 mm", in both apps). -over t1 is running: `~/tmp/psui/edge.out`, EDGE-DONE. If -over has no more than that, the square stays 11 x 11 only if no smaller one does better.
- After landing: tick TAKE-ASM-EMPTYDRAG-CTRL, TAKE-ASM-BOX-CTRL, TAKE-DRW-LEADER-SELECT, TAKE-ASM-TRIAD-FIELD; rows in the feel matrix with their takes. Replay
  hm1224-asm-ctrlbox2, -triad3, -triad4, -triad5 when they are on main.
- **Not coded, waits for triad3 t2:** a number typed while an arrow is held stays in the box and is never applied during that drag (Enter puts the drag's value back).
- **Edge reach (next release; psui-handoff, branch psui-flange3, two commits, NOT queued):** `square_of` for every edge, so over the background and another part's
  face as over its own. Live's window is 10 x 10 px (behaviours.md 55233): ours 11 x 11 misses 7 of 61 rim cells, one px less at the top 2 (reachfit3.py), but that
  depends on where our canvas draws the rim, so the replays decide: spark `~/tmp/psui/edge.out` (render, app-core, part-studio-ui tests, then reach2-hole and
  -over on the old app capp and the new eapp: `s-edge/`, ends EDGE-DONE).
- **Before / after over every pick, reach and edge take:** spark `~/tmp/psui/pd.out` (pd-sp.sh, starts after EDGE-DONE, 3 tickets of 85 min, ends PD-DONE): a TEMP app
  (papp, pickdiff.patch, never in git) picks by both rules and writes `s-pd/diff/<take>` where they differ. 1125 first takes; one without a file there is unaffected.
  Replay only those with a file, old app against new; none that matches may stop. If the window changes after edge.out, run it again.
- **Drawing dimension drag: coded, NOT queued** (psui-spark, branch psui-dimdrag, 5b6f685b3d on d05a158454; hm1224-drw-dimdrag2 t1, t2 are on main): only the text (from 8 px) or an
  arrow moves it (`BuiltSheet::on_dimension_handle`), by its other lines `Drag::HeldDimension`: nothing moves or is lit, the release clears the selection; Esc while held puts it
  back at once, the release selects it (from live's pictures). Test `a_dimension_moves_by_its_text_or_an_arrow_only`. Clippy and the full tests of drawing-ui, drawing, scene: spark
  `~/tmp/psui/dd.out`, ends DD-DONE. Then replay hm1224-drw-dimdrag2 t1, t2 and the older dimension drag takes, and land it after (1).
- live2 00:14: section view drags, first take only (relay); wait for t2.
- **Small, new (live2 22:20, both ctrlbox takes):** a click on empty canvas clears a selected mate and part, but NOT a selected mate connector (Space clears
  all). Ours clears it: `click_select`, `None if !additive => clear_selection()`. After the second takes, next release.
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
