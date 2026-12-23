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

## NOW (2026-12-23 13:30 UTC; read this section first)

**0. New rule (lead, 12-23; docs/DESIGN.md, AGENTS.md, af5ea233d4).** Noshape has a look of its own, themeable; behaviour stays Onshape's.
- No more work whose only aim is Onshape's look. Which state shows when (what is highlighted, when a tooltip or note appears, what wins a click) stays mine, P0 / P1. Closed as "own look": FEEL-DRW-CENTERLINE-GRIPS, FEEL-EDIT-BODY-TINT.
- No new typed-in colours, sizes, radii or opacities; new UI from `noshape-ui` as soon as the component exists.
- Agents design (crates/theme, crates/ui, gallery, then the screens) and look (icons, view cube, 3D look): ids in the roster. design asks before editing a part-studio-ui file I have open: small worktrees, land often, answer at once.

**1. QUEUED on vibe2 since 12:29: d8a5922c, three fixes** (psui-uf3, branch psui-tix; at 13:26 still "#2" in `land.sh --status`). P0 cylinder axis (FEEL-MC-CYL-SIDE-AXIS-MID), P1 a dimension's value (DIM-VALUE-HIT-BOX, hm1217-flow s222), a sketch that lost its plane still lists its curves (ce438 s26). Not in v0.4.111, in the release after it.
- After it lands: tick FEEL-MC-CYL-SIDE-AXIS-MID (its tests); the other ticks wait for batch fix13 (3).

**2. Next land: psui-spark, branch psui-fast** (2092b4c218: main a587d975fe, copies of the three queued commits, then four of mine). Rebase on origin/main once 1 is on it (the copies drop out), then land.sh:
- drawing test export: a dimension whose palette was clicked into reads selected, also when the double-click selected it (drwpal: 43 of 44 match, only drw-dimension-text-above-below s9 didn't, and this is for it).
- a quick click past a lit text selects nothing: `text_lit` at the press in sketch.rs (`in_sketch_reach` said yes to every text wherever the pointer was). Test fails without it. The hm1217 "selection count 0 / 1" takes should match with it; NOT yet replayed. Why the text was still lit there isn't known: a change that made the viewport repeat its hover after a menu closed made no difference in the tests and was taken out.
- Loft's Thin after Surface leaves no field focused (LOFT-THIN-TAB-FOCUS; live2's two retakes say it's ours).
- the text right-click menu (was psui-text).
- Mac tests on this tree: Part Studio 97 passed, 0 failed (/root/psui-scratch/run13.log). **The drawing palette test hasn't passed yet**: its setup was corrected three times, last run started 13:27: /root/psui-scratch/run9.log (ends "test result"); again with run9.sh. Clippy was clean before the last edits; land.sh runs it again.
- The Mac's copy: after a run that edits files there, `touch -c` the changed files before the next, else cargo keeps the old binary (cost one run).

**3. Batch fix13 (26 takes) for 1 and 2 together, NOT started.** /root/psui-scratch/app12.sh builds the app on spark (waiting for cargo's lock since 12:33; its tree there was synced again at 13:26, so it's the final code), copies it to ~/tmp/psui/drwpalapp, queues fix13.list and waits. Log /root/psui-scratch/app12.log (empty until built); results spark ~/tmp/psui/fix13/ and fix13.done. If the compaction ended it: check `ps` on spark for "cargo build -p noshape" and the app's time, then run app12.sh again.
- hm1217-flow t1, t2 match -> tick UIP-CLICK-PIXEL-TOL; ce438-sketch-plane-repick -> CASCADE-438; if356-cube-right (s5 waits for live2) and mp410-variance -> RUNNER-TARGETS-356-413; asm-rmb-spline-face -> ASM-FACE-MENU-EXTRA-ROWS; text-above-below -> DRW-DIMENSION-PALETTE; loft-surface-thin-tabs, lf360-tab-switch -> LOFT-THIN-TAB-FOCUS.
- Already matched in drwpal: vp136-scale-ratio (tick DRW-VIEW-SCALE-ON-OK), mp410-variance, mp413-override-mass.

**4. The text batch txt16 is done; what doesn't match, and why.**
- Count 0 / 1 (hm1217-tcnt-abc-n2, -tdel-ab-n1, -tdel-i-n1, t1 and t2): the quick click above.
- hm1217-tcnt-il-n2, -tdel-ab-n2, -tdel-i-n2 (sketch from below): most likely the Horizontal tile, of which live's right-click takes a smaller part. Asked live2 in the relay (TEXT-TILE-FROM-BELOW, P3).
- text23-edit-rclick, tx186-edit-bold, tx199-edit-escape ("Section view…"): live's menu before hm1217. tx186-new-italic: live's remembered style. sketch-text-bold-italic-flip-menu s35 ("Delete sketch entity" / "Delete 2 …"): taken for an old recording too, not checked.

**5. live2's answers of 11:42 need no code:** THINREACH-PART-2: ours keeps the face under the pointer (thin-face ruling in DECISIONS). CE438: the "Missing Entity" chip was already right in ours. Open there, P3: CUBE-SAME-FACE-EDGE, FL-FOLDER-DRAG-PILL, FL-TOP-DROP-TIP, TEXT-TILE-FROM-BELOW.

**6. After that:** none of the rows of qa's sample are psui's so far. Then open tickets (`python3 /root/psui-scratch/tickets.py`); the P3 runner row for skdim18-typed-variable-expr needs no replay to start. Lead: end the turn at 180k by yourself (13:29).

**Cleanup when fix13 is done, by exact name:** spark ~/tmp/psui/drwpalapp and ~/agents/psui-spark/target.
