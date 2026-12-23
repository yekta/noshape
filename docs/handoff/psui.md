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

## NOW (2026-12-23 16:02 UTC; read this section first)

**0. Rules.** Noshape has its own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). No new typed-in colours, sizes, radii, opacities. design and look ask before editing a part-studio-ui file I have open: small worktrees, land often.

**Lead's order, 15:56:** 1) the cylinder axis P0 as soon as the full tests of its crates pass on the Mac; 2) qa's v0.4.111 list (TICKETS, "qa 12-23 15:4x"), first what misses on both apps; 3) live2's sketch sessions: replay each as it lands, UI misses mine, sketch ones skasm's; 4) the open tickets, look-only ones close as "own look". **Always run the full tests of every crate touched before queuing.** End the turn at 180k. Report only lands and blockers.

**1. QUEUED on vibe2 since 15:40: 292e7a3f** (psui-spark, seven commits: lost plane, value box, palette reading, quick click past a lit text, Loft's Thin, text right-click menu, the view cube's faces). Queued before the full-tests order; the tests:
- run17: DONE, all green: app-core 133, assembly 189, assembly-ui 304, part-studio-ui "hover_matrix feel" 350.
- run18 (unit psui-run18, log run18.log, ends RUN18-EXIT): render, scene, drawing-ui, part-studio-ui in full on ba9ec08960. First in ymini's slot queue at 16:01, no result yet.
- A failure of ours: fix it and queue again from psui-spark at once (replaces the pending job); if its check has begun, tell the lead.

**2. Next land: psui-spark, branch psui-fast, HEAD ba9ec08960**, all three on top of 292e7a3f: 5b988d681e a folder dragged with a selected feature, b046488b01 the P0 cylinder axis with its corrected test, ba9ec08960 a tile's right-click (live2 confirmed the 10 x 10 px from above, relay 15:56). Needs run18 green and 1 on main. Then rebase, `touch -c`, /root/psui-scratch/land-anim.sh as unit psui-spark; tick FEEL-MC-CYL-SIDE-AXIS-MID (its tests).

**3. After that: psui-uf3, branch psui-tix, HEAD a2b6b80f87**, four commits on ba9ec08960, for qa's list (only part-studio-ui and takes):
- 860ed62220 a window box doesn't take an edge leaving through its upper left corner; 90183b3479 the Dimension tool takes a straight part edge's midpoint as a point; d72521a73c 20 takes seeded with what live's account remembered; a2b6b80f87 Space empties a dialog's active field, a press on a computed value leaves nothing focused.
- **Not compiled yet.** run19 (unit psui-run19: "midpoint dimension origin_corner") and run20 (unit psui-run20: part-studio-ui in full) wait in ymini's slot; logs run19.log, run20.log, end RUN19-EXIT / RUN20-EXIT. Don't edit psui-uf3 on the Mac while they compile.
- The state of qa's rows is in TICKETS (PICKS-1223, DIALOG-FIELDS-1223). Still open there: ec499-delete-chip (Edit curve: a click on a shown control point), the selected centerline clicked in a drawing (ours deselects it, live keeps it; sample one more take first), the preselect chain's order (P3).

**4. Batch fix13 on spark**, waiting in the slot since 14:35, now **71 takes on a2b6b80f87** (I put the newest tree into ~/agents/psui-spark/src at 16:00 and widened fix13.list; list also in /root/psui-scratch/fix13b.list). Don't rb.sh to spark from psui-spark until it has built. Result fix13.done, build log fix13.build; `bash /root/psui-scratch/waitdone.sh fix13` prints what doesn't match. If it hits the 90 minutes, queue the takes without a .txt again.
- hm1217-flow t1, t2 -> UIP-CLICK-PIXEL-TOL and SKETCH-GLYPH-CLICK-FLOW; ce438-sketch-plane-repick -> CASCADE-438; asm-rmb-spline-face -> ASM-FACE-MENU-EXTRA-ROWS; text-above-below -> DRW-DIMENSION-PALETTE; loft-surface-thin-tabs, lf360-tab-switch (live2's retake synced) -> LOFT-THIN-TAB-FOCUS; ev1212-fl-hover-fillet-error-row-after-reorder-tooltip -> EV1212-TOP-DROP-ROW-TOOLTIP; if356-cube-right and view-cube-* -> RUNNER-TARGETS-356-413; the rest -> PICKS-1223, DIALOG-FIELDS-1223.
- sketch-hover-* and dov357 / sk36 are there to contradict the Dimension midpoint: a new miss there means the rule is too wide.
- Next batch: the hm1217 "-n2" takes with the tile's right-click.

**5. live2's sketch sessions** (relay 14:36): hm1223-feel-hook, -feel-flange, -feel-tilted, -feel-states, -feel-zoom, -feel-on-edges, two takes each; none ready at 16:00. Replay each on spark as soon as live2 says so, fix by what a user notices first: the most important work of the day.

**6. Asked live2** (relay 16:01, DIM-EDGE-MIDPOINT, P3): an arc edge's middle with Dimension, how far the point wins, Coincident / Midpoint on a part edge's middle. Until answered arcs stay arcs (`is_straight_edge`).

**7. Tool:** `python3 /root/psui-scratch/lo.py <take> <from> <to> [ours dir] [state keys]` shows live beside ours step by step; qa's outputs are in spark:agents/qa-parity/out.

**Cleanup when fix13 is done, by exact name:** spark ~/tmp/psui/drwpalapp and ~/agents/psui-spark/target.
