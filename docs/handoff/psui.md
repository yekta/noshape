# psui (Part Studio UI): current state
Updated 2026-12-23 01:03 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees /root/projects/noshape-wt/psui-uf3 (code), psui-handoff (docs only), psui-spark (branch psui-next3, see NOW). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (2026-12-23 01:03 UTC)

**In order:**
1. Done: the six fixes are on main (bf927a2a5e, 23:30); their matrix rows and ticket notes landed with this handoff.
2. **Second batch: QUEUED again 00:46 as 1a5b4d4d** (withdrawn 00:31 so core's release fix went first), being checked since 01:01 (four commits, psui-next in psui-uf3; don't edit that worktree until it lands). All suites green: ops e2e 382, coverage 12, app 66,
   Assembly 302, Part Studio 1,377 passed, 0 failed. It is meant for the 17:00 release. When it's on main: in psui-handoff run `python3 /root/psui-scratch/b2-ticks.py <main sha>` (ticks
   BOX-WINDOW-HIDDEN-EDGES and REFERENCE-MANAGER-TABS, makes the arc's matrix row final), land the docs. If it fails, fix forward and tell the lead at once.
   **Batch 3, committed on psui-next3 (worktree psui-spark, HEAD 4785faf733, four commits on 655bf874), NOT queued:** 27f91c14f2 (tm446's take compared to its end), 6d837a57df (two selected parts' face menu: Curve/surface
   analysis…, live overlap-two-parts-menu-rows), 0528a0bdbe (Replicate's scope chips have their ×, live rp517-chip-x), 4785faf733 (run.py accepts our Undo after Move to new subassembly, DECISIONS 12-23 00:31).
   Green on spark 01:01: all of Assembly (303 passed), Part Studio's menu and mass tests (69), store's undo tests (7). When batch 2 is on main: rebase psui-next3 on it, `touch -c`, land.sh from psui-spark (background, ~10 min precheck).
   Then a feel-matrix row for Replicate's chip ×, and tell qa (both of its takes fixed).
   Branch psui-next3 (psui-spark, 27f91c14f2 on top of the batch): tm446's take compared to its end again; DRW-INSERT-VIEW-DOC-PICKER is stale, the picker is built. Land and tick when its replay (`later`) matches.
3. **Waiting in spark's slot:** drw5 (35 drawing takes; ~/tmp/psui/drw5.out ends DRW5-DONE) and oldtix-r (hole452-chain-metric, mp413-override-mass, vp136-scale-ratio; results in oldtix-r/). Read by counts, tick or fix.
   drw4 is done (19:42, read); its second ticket in the slot ends at once. Old takes: 184 of 244 match, the other 60 classified in /root/psui-scratch/ot/classified.md.
   **b2tk** (queued 23:4x, detached): 13 takes the two batches touch, on ~/tmp/psui/b2app (built from 51a9974a07, the same code): EV1212-FOLDER-ROLLBACK's 4, ec116-reedit-swap,
   dp120-reedit-add, cv50-bridging-spline-to-corner, msa436 x2, cl218-suppress-frame, frame-feature-menu-update-linked, ver-linked-selective-update, bo539-keep-tools-reedit.
   Results in ~/tmp/psui/b2tk/*.txt, end line B2TK-DONE in b2tk.wait. Tick TICKETS 647 and the rows' tickets by them.
   **later** (queued 23:57): 38 takes of the Later list with no recent match (later.list; results later/*.txt, LATER-DONE in later.wait): nout, tdel, hovcomb-ps, parx, rev591, boxhist, drw-chooser-config-caret, tm446.
4. Done 12-22 23:56: 42 old tickets ticked whose takes all match (ot/done.txt, tickold.py), matrix row 1170 (=). The held sketch line over an edge needs no code (the batch's test, 6 of live's 7 spots; at the 7th lies the
   surface ours builds and live's fails). EV1212-FOLDER-ROLLBACK: all four parts are coded, b2tk replays them.

**qa's old-takes sample (00:3x), the rest:** mp410-face-tab (✓ on in ours on the green, the code has live's rule since 12-03) and hm1218-thinreach-rb--t2 s175 are in `later` on the newer app: read before any change.
un414-inch-type-units: the recording's timing. EV1212-TOP-DROP-ROW-TOOLTIP stays P3 (one take, against the rule live's other drops follow). The sample outside sketching (19 of 160) has nothing left to code for psui.

**Open questions**
- qa replays bo539-keep-tools-reedit first (Keep tools may be left over from another take), then the tolerance takes, view labels and its two sample rows: all in b4272d4eda.
- live2: FOLDER-EXPAND-HOVER, MEASURE-ESC-THREE-FACES, DIA-ARROW-NEAR-RIM (exact px still recording: don't fix a number yet), DRW-REFCARD (a) and (b), hm1222-matetips2, EXTEND-PICKED-LINE-COLOUR, DIM-INSIDE-LOOP.
- Answered 12-22 21:09-22:02, to tick with the second batch: BOX-WINDOW-HIDDEN-EDGES (hidden edges count as visible ones; the third edge of s57 leaves exactly through the box's corner, not copied), DRW-EXT-OVER-EDGE (screen px),
  GLYPH-ROW-LINE (a line's jump has no rule: left above), Top 1:1 (EDGE, nothing to code), THIN-FACE-PICK (a table, thinface-1222.json: still to read), closedref2, libsearch2, dxfarc, uprightpick.

**Drawing takes on 12-22's app** (23, /root/psui-scratch/drwcmp.py on drw4out/): all match but -text-above-below s9-s12 (live's EDGE after Enter is its reader's), Hole table properties s8-s9,
the two section-hatch takes and -orientation-top s4 (all three expected to match on psui-next's app), the view label (fixed since). Rerun them on the next app build.
**USER-FLOW-5:** 221 / 249. Left: the hinge at exactly 90 deg (skasm), s256 + s283, s299-s307 (the BOM's selection, the reader's): no app change. The BOM's columns match live within a pixel.
**Not differences (don't reopen):** Fill's curvature with an adjacent face (accepted, FILL-ADJACENT-FACE-ERROR), EDGE-ON-FACE-PICK s14 and SK-PATTERN-SEED (ties under a pixel), UF4's orange ring
just after a click, drw-hole-table s5-s6. The slider pin on a fillet (ASM-SLIDER-FILLET-ORIENTATION-BACK) is skasm's.

**Later:** matrix row 721 (asked); DRW-REFCARD, parx 3-app repro, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77, hovcomb-ps s262,
drw-chooser-config-caret.
When all is landed: delete worktree psui-spark, branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup; on spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2,b2app} by exact name.
The warm copy on vibe2 (~/agents/psui-uf3) was deleted 12-22 (disk at 85 %); land.sh's precheck makes it anew (~6 GB, the first one slower). ymini2's ~/noshape-host/agents/psui-uf3 (25 GB) may go once the batches are landed.
