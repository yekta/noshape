# psui (Part Studio UI): current state
Updated 2026-12-23 02:54 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees /root/projects/noshape-wt/psui-uf3 (code, branch psui-tix), psui-handoff (docs only), psui-spark (branch psui-next3, batch 3, see NOW). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (2026-12-23 19:0x UTC; read this section first)

**0. Rules.** Noshape has its own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). No new typed-in colours, sizes, radii, opacities. design and look ask before editing a part-studio-ui file I have open: small worktrees, land often.

**Lead's order, 15:56:** 1) the cylinder axis P0 as soon as the full tests of its crates pass on the Mac; 2) qa's v0.4.111 list (TICKETS, "qa 12-23 15:4x"), first what misses on both apps; 3) live2's sketch sessions: replay each as it lands, UI misses mine, sketch ones skasm's; 4) the open tickets, look-only ones close as "own look". **Always run the full tests of every crate touched before queuing.** End the turn at 180k. Report only lands and blockers.

**State, 19:3x (this block wins over the older ones below):**
- Lead, 19:31: 77c6ad5e is in the queue's tests since 19:05. TILE-DRAG-MIDDLE: a white tile moves from anywhere on it; whether a light blue one (tied to the block's own geometry, the one in on-edges) moves at all is being recorded: wait. After the compaction go on: read v2new, v2fixb, v2fixc, v2fixu on vibe2, tick their tickets, then the open tickets, P1 first. End the turn at 180k.
- psui-uf3 (seven commits, 77c6ad5e77 after land.sh's rebase): 1409 tests passed on ymini2, land.sh's precheck was running and it is QUEUED since 19:02 as 77c6ad5e. Then watch main for "take the midpoint of an arc edge".
- psui-spark (branch psui-fast, one commit): an open feature-row tooltip follows its feature to its error (`row_tip_text`). 1406 tests passed on ymini; land.sh running 19:26 (unit psui-lands, land-anim.log).
- **fixa is done** (spark, 29 of 36; tickets ticked). Left: hm1223-userflow6 t1 / t2 hit the time limit (again on vibe2 with 1200 s), text23-hover-select s33 (fixed on main by skasm's 05381baa5e, again on vibe2 too), the two ev1212 tooltips (one fixed on psui-spark, one unsteady in live), hm1217-tcnt-abc = TEXT-LETTER-HOVER-WHOLE. Spark's app and target are removed.
- **vibe2's slot** (queued 18:56, one app from psui-uf3's tree): tickets new, fixb, fixc, fixu (userflow6, text23) after the build; scripts ~/tmp/psui/v2build.sh, v2run.sh; results ~/tmp/psui/v2<list>/*.txt and v2<list>.done. "new" = ec499-delete-chip, overlap-two-parts-menu-rows, hm1223-edgemid t1 / t2.
- live2 (relay 18:58): the Midpoint tool has the same middle rule; hm1223-edgemid2 lands soon, replay it. TILE-DRAG: don't shrink the tile; wait for hm1223-tileblue (a light blue tile probably doesn't move).
- Cleanup then, by exact name: vibe2 ~/tmp/psui/v2app and ~/agents/psui-spark/target.

**Lead, 18:3x (newest order):**
- **fixa, fixb, fixc go to vibe2** (open again, idle, land queue empty): in its one slot (`~/bin/slot`), with ONE app built from the stack about to land (psui-uf3), then cancel the three spark tickets. NOT STARTED yet. Scripts to adapt: spark ~/tmp/psui/fixt.sh and drwpal.sh (list, limits 420 / 520 s, 6 apps), lists /root/psui-scratch/fix{a,b,c}.list; tickets of at most 90 minutes; the land queue goes first on vibe2. Cancelling on spark: only my own three waiting `slot timeout ... fixt.sh` processes, by literal pid checked first. (If kept on spark: bool's gate, design's compare, then mine.) A result there with the old app (5dfce96297) counts less than one with the new stack.
- **TILE-DRAG-MIDDLE:** if live2's scan isn't there when the rest is ready, land without it.
- Compact at 180k by ending the turn (this one reached 215k); the run on ymini2 goes on and queues the stack by itself.

**1. On main since 18:24: the cylinder axis P0 (d333ae44fa, its ticket is ticked), the folder drag, a tile's right-click (32ab6e344a). psui-spark is clean and has nothing left to land.**

**2. Landing now: psui-uf3, branch psui-tix, seven commits rebased on that main**: the six below plus "Dimension, Coincident and Midpoint take the midpoint of an arc edge" (live2 DIM-EDGE-MIDPOINT, take hm1223-edgemid; the reach is 9 px, what ours has: the middle is at px 1082 in the take). The six passed in full before the rebase (run25, 1407). Unit psui-uf3 waits for run26a (part-studio-ui in full, ymini2) and queues the land by itself when green (/root/psui-scratch/land-tix.log: QUEUED / NOT-LANDED, then RUN26LAND-EXIT). Don't edit that worktree until then.

**3. The first six commits of psui-uf3 (their shas from before the rebases), for qa's list:**
- 860ed62220 a window box doesn't take an edge leaving through its upper left corner; 1959d7d84d the Dimension tool takes a straight part edge's midpoint as a point; 8944c70c25 20 takes seeded with what live's account remembered; 5dfce96297 Space empties a dialog's active field, a press on a computed value leaves nothing focused. **These four: full part-studio-ui green (run21, 1405).** They can land right after 2, without the next two.
- 25318992ab Check interference from two parts' menu takes the selected part only (test: two_parts_faces_give_the_two_parts_menu); e8fa052534 Edit curve's control points: a click chooses one, the next ones toggle (`FeatureManipulator::Points.index` is an Option now, new `TogglePoints`; model-core, custom, model tests, part-studio-ui; test: a_click_on_edit_curves_control_point_chooses_it_and_the_next_ones_toggle). **Neither compiled yet.** Full tests queued 17:18: units psui-run23a (ymini: part-studio-ui) and psui-run23b (ymini2: model-core, custom, model); logs /root/psui-scratch/run23a.log, run23b.log, end RUN23-EXIT. Both need green before they are queued to land. After green, replay ec499-delete-chip and overlap-two-parts-menu-rows on an app that has them (the app on spark is 5dfce96297, without them).
- The state of qa's rows is in TICKETS (PICKS-1223, DIALOG-FIELDS-1223). Left: the preselect chain's order (P3); not read yet: hm1219-hooksnap t1 s529 (Redo off in live), ev1214-timing-mouse-navigation s13.

**4. Replays on spark, ordinary queue, 45 minutes each, on the app from 5dfce96297 (~/tmp/psui/drwpalapp); none has started at 17:18:**
- **fixa** (36 takes, my own fixes first), **fixb** (35, the rest of qa's list, the cube, the takes that could contradict the Dimension midpoint), **fixc** (47, queued 17:15: the takes named by my older open tickets, plus the ten hm1217 "-n2" ones for the tile's right-click). `bash /root/psui-scratch/waitdone.sh fixa` (fixb, fixc) prints what doesn't match; lists in /root/psui-scratch. NO-APP in a .done = the app is gone.
- hm1217-flow t1, t2 -> UIP-CLICK-PIXEL-TOL and SKETCH-GLYPH-CLICK-FLOW; ce438-sketch-plane-repick -> CASCADE-438; asm-rmb-spline-face -> ASM-FACE-MENU-EXTRA-ROWS; text-above-below -> DRW-DIMENSION-PALETTE; loft-surface-thin-tabs, lf360-tab-switch (live2's retake synced) -> LOFT-THIN-TAB-FOCUS; ev1212-fl-hover-fillet-error-row-after-reorder-tooltip -> EV1212-TOP-DROP-ROW-TOOLTIP; if356-cube-right and view-cube-* -> RUNNER-TARGETS-356-413; the rest -> PICKS-1223, DIALOG-FIELDS-1223.
- fixc's ev1212-fillet-edit-radius-zero-undo-redo: the range rule is already in `draft_checkpoint`, so it probably matches now.
- sketch-hover-* and dov357 / sk36 are there to contradict the Dimension midpoint: a new miss there means the rule is too wide.
- SLOT_FIRST is allowed for small sets of sketch sessions, up to 15 minutes each, until 12-24 05:00; nothing else.
- Sketch sessions on skasm's app-feel (17:3x): zoom t1 has no miss left, on-edges t1 one of mine: a drag from a constraint tile (TICKETS TILE-DRAG-MIDDLE), waits for live2's scan (relay). My guess: `right_press_on_tile`'s 10 px middle also decides whether a press drags the tile (`pressed_glyph`); outside it a selection box. hook, flange, tilted, states: skasm replays, I take what is UI.
- run23a (psui-uf3, part-studio-ui in full): 1406 passed, 0 failed. run23b (model-core, custom, model) still waits on ymini2.
- hm1219-hooksnap t1 s529: live's Redo lags a second, no ticket.

**5. Who replays what (relay 16:40): psui zoom, on-edges, hook; skasm flange, tilted, states.** **live2's sketch sessions** (relay 14:36): hm1223-feel-hook, -feel-flange, -feel-tilted, -feel-states, -feel-zoom, -feel-on-edges, two takes each. Ready since 16:32: hook t1, flange t1 / t2, zoom t1, on-edges t1; tilted and states follow. skasm has replayed hook and flange (docs/handoff/skasm.md 3b) and has fixes on agent/skasm-feel: read there first. Flange s224 (which of two tiles on one spot Delete takes) isn't fixed in live either. Replay each on spark as soon as live2 says so, fix by what a user notices first: the most important work of the day.

**6. Asked live2** (relay 17:40, TILE-DRAG-MIDDLE): from where on a tile a drag moves it; live2 has taken it. on-edges t1 has only that miss left, states t1 matches in full (skasm 17:49).

**7. Tool:** `python3 /root/psui-scratch/lo.py <take> <from> <to> [ours dir] [state keys]` shows live beside ours step by step; qa's outputs are in spark:agents/qa-parity/out.

**Cleanup when fixa, fixb and fixc are done, by exact name:** spark ~/tmp/psui/drwpalapp and ~/agents/psui-spark/target.
