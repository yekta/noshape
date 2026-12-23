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

## NOW (2026-12-23 14:50 UTC; read this section first)

**0. Rule (lead, 12-23; docs/DESIGN.md, AGENTS.md, af5ea233d4).** Noshape has its own, themeable look; behaviour stays Onshape's. No work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). No new typed-in colours, sizes, radii, opacities; new UI from `noshape-ui`. design (theme, ui, screens) and look (icons, cube, 3D look) ask before editing a part-studio-ui file I have open: small worktrees, land often, answer at once. look's trees change one line of view_cube.rs (the arrows' colour).

**Lead's order, 14:38:** don't wait on spark's lock; the text tile, the cube's edges, Loft's Thin, the quick click, tests on the Macs; then **live2's long sketch sessions: replay each as soon as it lands and fix what differs, together with skasm: the most important work of the day for the user.** End the turn at 180k by yourself. Report only lands and blockers.

**1. QUEUED on vibe2: d8a5922c, three fixes** (psui-uf3): P0 cylinder axis (FEEL-MC-CYL-SIDE-AXIS-MID), P1 a dimension's value (DIM-VALUE-HIT-BOX), a sketch that lost its plane still lists its curves. In the running check (lead 14:38). When it's on main: tick FEEL-MC-CYL-SIDE-AXIS-MID (its tests), then land 2.

**2. Next land: psui-spark, branch psui-fast, HEAD 2645c0bf60** (on a587d975fe: copies of the three queued commits, which drop out on the rebase, then seven of mine):
- drawing test export: a dimension whose palette was clicked into reads selected (42 tests pass on the Mac).
- a quick click past a lit text selects nothing; Loft's Thin after Surface leaves no field focused; the text right-click menu (97 tests pass, run13.log).
- NEW, tests not run yet: the view cube (c2bb587112), a tile's right-click (06f78f73d2), a folder dragged with a selected feature (2645c0bf60).
- Tests: /root/psui-scratch/run14.sh, waiting in ymini's slot since 14:47 (log run14.log; render cube, app-core view_cube, part-studio-ui "glyph cube tile menu"). The folder commit needs a second run: `bash run14.sh "folder drag"`.
- **The tile commit waits for live2** (relay, "14:36 psui→live2"): the 10 x 10 px right-click box was measured from below only. If from above it is larger, change `right_press_on_tile` in sketch.rs. If there is no answer when 1 lands, take 06f78f73d2 out and land the rest.
- Land: rebase on origin/main, `touch -c` the changed files, /root/psui-scratch/land-anim.sh as unit psui-spark, report the land to the lead.

**3. Batch fix13 on spark** (29 takes for 1 and 2's first four commits): one slot ticket that builds the app, then replays (~/tmp/psui/fix13t.sh, queued 14:35; result fix13.done, build log fix13.build). `bash /root/psui-scratch/waitdone.sh fix13` prints what doesn't match. spark's queue now takes turns (DECISIONS): builds first come, first served, 20 minutes for them after each ticket.
- hm1217-flow t1, t2 match -> tick UIP-CLICK-PIXEL-TOL; ce438-sketch-plane-repick -> CASCADE-438; asm-rmb-spline-face -> ASM-FACE-MENU-EXTRA-ROWS; text-above-below -> DRW-DIMENSION-PALETTE; loft-surface-thin-tabs, lf360-tab-switch -> LOFT-THIN-TAB-FOCUS; ev1212-fl-hover-fillet-error-row-after-reorder-tooltip (the tip re-reads its text since af9e343cd0; the failing replay was older) -> EV1212-TOP-DROP-ROW-TOOLTIP.
- if356-cube-right and view-cube-same-face-twice need the cube commit: next batch -> RUNNER-TARGETS-356-413. The runner now clicks live's own pixels on the cube (`LIVE_CELLS`).

**4. live2's sketch sessions** (relay 14:36): hm1223-feel-hook, -feel-flange, -feel-tilted, -feel-states, -feel-zoom, -feel-on-edges, two takes each, being recorded; live2 writes in the relay when each is ready. Replay all steps on spark, then fix by what a user notices first.

**5. live2's answers used:** CUBE-SAME-FACE-EDGE, TEXT-TILE-FROM-BELOW, FL-FOLDER-DRAG-PILL (coded, 2), FL-TOP-DROP-TIP (already right). No code needed: THINREACH-PART-2, CE438.

**6. The text batch txt16:** count 0 / 1 = the quick click (2); hm1217-tcnt-il-n2, -tdel-ab-n2, -tdel-i-n2 = the tile's right-click (2); text23-edit-rclick, tx186-edit-bold, tx199-edit-escape = live's older menu; tx186-new-italic = live's remembered style.

**Cleanup when fix13 is done, by exact name:** spark ~/tmp/psui/drwpalapp and ~/agents/psui-spark/target.
