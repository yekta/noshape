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

## NOW (2026-12-23 03:19 UTC; read this section first)

**Batch 3 is on main (0a811ae1)**: matrix rows and TAG-SKETCH-FIELD-ROW ticked, qa told (it has both takes queued).

**1. Slow land tests (lead's job, NOT landed, first commit of psui-tix, 41acb77f74).** Found so far:
- Cause: `gpu_pointer` tests drew every frame at 4x samples through Mesa, and their pointer asked for a new full frame at each step though nothing had changed. Test-only: no redraw loop seen in the app, no P0.
- Fix: the pointer no longer asks; `worker::moving_frames_only` draws these tests' frames at 1x; `Viewport::record_frames` turns full samples on and counts only frames submitted after it, so checked pictures stay 4x; the "does a pick come back" renderer is made once a process; `frame_pixels` (assembly) asks for a frame when none is in flight (the seven assembly tests' 200 s waits; that fix hasn't run yet).
- Numbers (spark, load 21-26, 7 tests, one at a time): old 28.0 s wall / 68 s CPU (LP unset), 35.4 / 60 (LP 2); new 23.6 / 27, 25.6 / 28 (LP 2), 25.7 / 29 (LP 4). CPU down about 60%, wall little; LP_NUM_THREADS makes no clear difference to the new code.
- One GPU lock a process: a test's reported time includes its wait for the lock (b3_origin_selected: 25 s reported in the 4-shard run, 2.6 s alone). So reported times don't rank the slowest tests; time them with --test-threads 1. More shards may be the way to fewer minutes: 8 against 4 is in the run below.
- NO whole-crate before/after minutes yet. Run going: unit psui-pstspark, log /root/psui-scratch/pstspark.log ("PST …" lines, ends PST-DONE): part-studio-ui new-2-8 (LP 2, 8 shards), new-2, new-0, old-0, then assembly-ui new-2, old-0. Its code is the tree before the split and the rebase, with PSUI_OLD=1 as the old way (/root/psui-scratch/ab-all.patch; never land its AB-ONLY lines).
- Two part-studio tests failed without the extra frames, both changed, neither run since: a_hover_after_a_rest… (its "slow move" passed only while no pick had been timed; now 20 s), a_dimensions_text_dragged… (pressed on the Ø leader under the text, which my arrow ticket ends before the text; now presses the value).
- Then: ten slowest one at a time, shards in par-test.py if 8 gains, land, report minutes to the lead.

**2. rev591-spline-down (the lead asks: a crash of ours?): NOT ANSWERED.** m2 left an empty log and no .stderr, so nothing shows whether the app died by itself. Three runs of it side by side on the same app (b2app) wait in spark's slot since 02:59: ~/tmp/psui/r591.wait (ends R591-DONE), logs and `.stderr` in ~/tmp/psui/r591/. A crash there is a P0: tell the lead at once.

**3. psui-tix (worktree psui-uf3, 13 commits, rebased on d3d6de03d2, clean, NOT landed).** New since the last handoff: a model corner under the resting pointer isn't woken when a sketch tool starts (rev591-line-up s77); Mass properties' Face tab keeps ✓ off with nothing picked (mp410-face-tab s5); Align view with vertical axis beside a letter's straight edge (hm1217-tdel-dt s74); rev591-line-down's remembered Surface tab.
- Tests: scene passed on the Mac with the vertex fix (623). The new part-studio code hasn't been compiled by a finished run on its own: the Mac run was stopped in the slot queue; the spark run above builds it. Rebased tree: nothing run.
- To do: part-studio-ui, assembly-ui, scene, drawing-ui, ops tests on the rebased tree, then `bash /root/psui-scratch/land-eh2.sh`; take 41acb77f74 out if it isn't ready. Then matrix rows (tg166-tag-reedit s42; hole452-chain-metric s50, -inch s56; mp413-override-mass s23; rp517-features-two s9, -repick-removes s12, -copy-row-tip s17; vp136-scale-ratio; the four above) and ticks DRW-CENTERLINE-END-GRIPS, FEEL-DRW-CENTERLINE-GRIPS, DIA-ARROW-NEAR-RIM.

**4. Replays (spark slot, <=90 min a ticket, `timeout -k 20`, one list a ticket).** m2: 16 takes gave no result, their logs empty, so probably past the 400 s limit (long takes). Ready in ~/tmp/psui: `tix.sh <list> <seconds> <display>`, tix.list (68 takes, 400 s, display 450), tix3.list (20: the no-result ones and the new fixes' takes, 1200 s, display 456). Both need ~/tmp/psui/tixapp, NOT built yet (`cargo build -p noshape` from psui-uf3).
- m2's other differences: boxhist s171 is on skasm's list (live's takes disagree); drw-chooser-config-caret s5 is the script's or document's.
- Ticked by takes: DRW-INSERT-VIEW-DOC-PICKER, PICKS-AND-MENUS-212-220, BRIDGING-CURVE-PICKS, RUNNER-ROW-SCROLL-INTO-VIEW. `python3 /root/psui-scratch/tickets.py` lists the open ones with their takes' results.

**5. After that:** qa's sample-3 rows when they come (before the P2s); open tickets P0, P1, P2; live2's open questions in one batch, with filled-field-row-1223 as a recording qa can replay (now only live/psui/filled-field-row-1223.json) and the centerline tips' rim colour.
Worktree psui-spark and the psui-next* branches can go now (batch 3 landed); vibe2 ~/tmp/psui/{pstbin,pst1} by exact name.
