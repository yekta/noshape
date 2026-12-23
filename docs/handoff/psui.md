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

## NOW (2026-12-23 09:53 UTC; read this section first)

**1. Landings.** On main: everything up to 54a5f5c2 (a selected folder goes along with a dragged row) and eb35010e (the replay runner crashed on every recorded take from f5e404a1c9 on). Queued: da9c9cb1 from psui-spark (blocks the 17:00 cut: the Windows failure of 12-23 06:30, a_view_animation_lights…: the test stepped its clock without waiting for a hover's answer; shown on ymini with answers held back 100 and 300 frames: the old loop fails with the same message, the new one passes). In psui-uf3, not committed until its Mac test passes: Mass' Override box lists its units (mp413-override-mass s23).

**2. Waiting for live2 (REQUESTS, psui 12-23):**
- DIM-VALUE-HIT-BOX (P1, hm1217-flow s222): ours' 27 px box round a dimension's value takes a click live gives to the circle beside it. The failing test is /root/psui-scratch/rim-test.patch. Fix: the box's height and place in `sketch_dimension_overlay` (sketch.rs), once measured (angled view: 23 px, from 9.5 above to 13.5 below the value).
- MC-CYL-AXIS-ENDS (P0, FEEL-MC-CYL-SIDE-AXIS-MID): when a cylinder's side gives an axis end. The cells cyl6 and cyl10 are in /root/psui-scratch/mc-cyl-test.patch; the rule is `choose` in crates/assembly/src/assembly/inference.rs.
- hm1217-tdel-dt s92 (don't code it before the answer), a selected centerline's end square colours (FEEL-DRW-CENTERLINE-GRIPS, P0), ce438-sketch-plane-repick's shot.

**3. Replays.** tix4a done (20 of 26 match; tickets noted). tix4b is queued in spark's slot (26 takes, ~/tmp/psui/tix4b/*.txt, tix4b.done) and decides DEPTH-0157-HOLE, DEPTH-2021-PSUI, ASM-MEASURE-436, RUNNER-TARGETS, TABS-VERSIONS, TAG-216-219, EV1212-FOLDER-ROLLBACK and DRW-DIMENSION-PALETTE. Known in it: hm1217-flow s222 (item 2), hm1217-tdel-dt s92 and hm1217-tcnt s40 (a text's right-click menu beside a letter: Copy / Transform instead of Extrude / Revolve; one question with live2), hm1218-thinreach-rb s175 (THINREACH-PART-2 asked). Also run mp410-variance once more.

**4. After that:** qa's sample-3 rows when they come (before the P2s); open P0, P1, P2 (`tickets.py`). The land check's test phase: 334 s against 1,234-1,585 s before; the lead has the numbers.

**Cleanup when done, by exact name:** branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup, psui-tix-backup (now), psui-slow, psui-slowtests, psui-slow2, psui-slow3, psui-pipes, psui-hover; /tmp/psf; spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,psui-sk-test,b2app,pst,pst-p1,pst-new,pst-old,perf1.data} and ~/agents/psui-spark/target (47 GB, after 3); vibe2 ~/tmp/psui/{pstbin,pst1}; ymini ~/noshape-host/agents/psui-spark (after 2); ymini2 ~/noshape-host/agents/{psui-uf3,psui-handoff}.
