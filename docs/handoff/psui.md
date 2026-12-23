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

## NOW (2026-12-23 08:16 UTC; read this section first)

**1. Landings.** On main: hover fix bc8913fd3f, the faster tests (2a8235ed2b, 81ebe5ffac, 4ea7eb8a80). In check on vibe2 since 07:54: e62c3375 (worktree psui-uf3, 5 commits: letter edge menu, view cube, frame library versions, two runner fixes) and 614a0434 (two tickets, a seed). `grep psui ~/land/daemon.log` there. The land check's test phase: 334 s against 1,234-1,585 s before, the whole check 1,464 s against 2,360-3,115 s.

**2. Committed or open in psui-uf3, not queued yet:** 88cca5535d (Folder name field clickable by replays, two seeds); Show calculation variance after live's exact rule (measure.rs, `LIVE_ACCURACY`; tests: /root/psui-scratch/var.sh on ymini); a test of the next item in sketch_glyph_feel_tests.rs.

**3. hm1217-flow s222 (P1):** the click 4 px inside circle 2's rim, 40 px above circle 1's rim, selects nothing in ours; live selects circle 2. It isn't a constraint tile (circles show none there): the test a_jump_from_one_circles_rim_to_the_concentric_ones_picks_that_one passes. spark's slot holds flowdump.sh (hm1217-flow--t1 with the pick dump): read `UI-DUMP step 222` in ~/tmp/psui/flowdump/*.stderr. Circle 1's "12 mm" value is near the click: a label taking it is my next guess.

**4. Replays:** tix 60 of 68 match, tix3 8 of 20 (ticked and noted in TICKETS). Not ours or known: dr454-hole-table-types (retake), ev1212-fl-hover-fillet-error-row (P3), vw391-named-view (0.17 degrees after a 150 px drag, a third of a pixel), boxhist pp1/pp2 (live varies). Next ticket: /root/psui-scratch/tix4.list (52 takes) with a new app once 1 and 2 are on main; run it with ~/tmp/psui/tix.sh on spark.

**5. live2 is asked for:** hm1217-tdel-dt s92 (don't code it before the answer), a selected centerline's end square colours (FEEL-DRW-CENTERLINE-GRIPS, P0, waits on it), ce438-sketch-plane-repick's shot (REQUESTS 08:15).

**6. After that:** qa's sample-3 rows when they come (before the P2s); open P0, P1, P2 (`tickets.py`). FEEL-NAV-INERTIA only shows on software GL, which isn't judged.

**Cleanup when done, by exact name:** branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup, psui-tix-backup (now), psui-slow, psui-slowtests, psui-slow2, psui-slow3, psui-pipes, psui-hover; /tmp/psf; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,pst,pst-p1,pst-new,pst-old,perf1.data} and ~/agents/psui-spark/target (47 GB, after 3); vibe2 ~/tmp/psui/{pstbin,pst1}; ymini ~/noshape-host/agents/psui-spark (after 2); ymini2 ~/noshape-host/agents/{psui-uf3,psui-handoff}.
