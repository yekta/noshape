# psui (Part Studio UI): current state
Updated 2026-12-23 01:39 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (2026-12-23 01:39 UTC)

**In order (lead 12-23 01:4x):**
1. **Batch 3** (branch psui-next3, worktree psui-spark, five commits, tip c9914a75f5; all its tests green): in land.sh's precheck since 01:39 (log /root/psui-scratch/land-b3.log; look for QUEUED).
   Allowed beside core's fix (d542c452, in check since 01:36). Don't edit the worktree until it lands. If the precheck was cut off by a compaction: `bash /root/psui-scratch/land-b3.sh` again, in the background.
   When it's on main: in psui-handoff `python3 /root/psui-scratch/b3-ticks.py <main sha>` (three matrix rows, TAG-SKETCH-FIELD-ROW ticked), land the docs, tell qa overlap-two-parts-menu-rows and rp517-chip-x are fixed.
2. **My own open tickets** (`grep -nE "^- \[ \] .*\(psui" docs/TICKETS.md`; about 55; P2 titles in /root/psui-scratch/open-p2.txt). From P0 down: P0 are ERR-LIST-TOOLTIP-CHROME, ERR-LOFT-TITLE-SUFFIX, FEEL-EDIT-BODY-SHADE,
   TRANSFORM-ROTATE-EDGE-SENSE; then the 5 P1. P0 and P1 this session, P2 after. Most are probably fixed and never ticked.
   - Tick one only if a take or test on current main shows it matches, and name that evidence.
   - Fix what is still wrong, what a user notices first.
   - Put all the takes needed for this in ONE spark ticket.
3. **DRW-CENTERLINE-END-GRIPS** (P2, mine now): in live a selected centerline has grips at its ends.
4. **qa's sample-3**: waits for spark; qa sends its rows once scored, and they go ahead of the P2s.

**Done:** batch 2 is on main (094cc4e2d8), ticks and matrix row c8357c596a. EDGE-ON-FACE-PICK and THIN-FACE-PICK closed: ours takes the face under the pointer (DECISIONS c7a0d047de).

**Replays in spark's slot, two detached tickets on b2app (batch 2's code, not batch 3's):** m1 (41 takes: drawings, old tickets, the batches' own; it sits in drw5's place) and m2 (40 takes, the Later list; in oldtix-r's place).
One result line each in ~/tmp/psui/m1/*.txt and m2/*.txt; ~/tmp/psui/m1.done and m2.done appear at the end (M1-DONE, M2-DONE). Neither had started at 01:24. drop.list holds the 9 takes left out because they already match.
Read by counts, then tick or fix: m1 has EV1212-FOLDER-ROLLBACK's rollback-above take (EV1212-FOLDER-ROLLBACK-UNPACK-RENAME; its other three match already), cv50 (BRIDGING-CURVE-PICKS), hole452-chain-metric (HOLE-452-SEEDS), the drawing takes.
m2 has tm446 (DRW-INSERT-VIEW-DOC-PICKER is stale: tick if it matches), mp410-face-tab and hm1218-thinreach-rb--t2 s175 (read before any change), parx (SKETCH-PARALLEL-OTHER-SKETCH-WAKE), nout, tdel, hovcomb-ps, rev591, boxhist.

**qa's old-takes sample:** un414-inch-type-units is the recording's timing. EV1212-TOP-DROP-ROW-TOOLTIP stays P3 (one take, against the rule live's other drops follow). bo539-keep-tools-reedit is the test's fault. Nothing else left to code.

**Open questions to live2:** FOLDER-EXPAND-HOVER, MEASURE-ESC-THREE-FACES, DIA-ARROW-NEAR-RIM (exact px; psui/dia-arrow-1222.json is there since 22:18, not read), DRW-REFCARD (a) and (b), hm1222-matetips2, EXTEND-PICKED-LINE-COLOUR, DIM-INSIDE-LOOP.
Not coded, not recorded: a clicked Loft or Fillet list (arrays) keeps its rows as before; FILLED-FIELD-ROW was read for Tag and Mirror only.

**Drawing takes on 12-22's app** (23, /root/psui-scratch/drwcmp.py on drw4out/): all match but -text-above-below s9-s12 (live's EDGE after Enter is its reader's), Hole table properties s8-s9,
the two section-hatch takes and -orientation-top s4 (all three expected to match on psui-next's app), the view label (fixed since). Rerun them on the next app build.
**USER-FLOW-5:** 221 / 249. Left: the hinge at exactly 90 deg (skasm), s256 + s283, s299-s307 (the BOM's selection, the reader's): no app change. The BOM's columns match live within a pixel.
**Not differences (don't reopen):** Fill's curvature with an adjacent face (accepted, FILL-ADJACENT-FACE-ERROR), EDGE-ON-FACE-PICK s14 and SK-PATTERN-SEED (ties under a pixel), UF4's orange ring
just after a click, drw-hole-table s5-s6. The slider pin on a fillet (ASM-SLIDER-FILLET-ORIENTATION-BACK) is skasm's.

**Later:** matrix row 721 (asked); DRW-REFCARD, parx 3-app repro, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77, hovcomb-ps s262,
drw-chooser-config-caret.
When all is landed: delete worktree psui-spark, branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup; on spark ~/tmp/psui/{uf4app,uf5app,uf5root (m1 and m2 don't use it),lblapp,lblapp2,b2app (after m1 and m2)} by exact name.
The warm copy on vibe2 (~/agents/psui-uf3) was deleted 12-22 (disk at 85 %); land.sh's precheck makes it anew (~6 GB, the first one slower). ymini2's ~/noshape-host/agents/psui-uf3 (25 GB) may go once the batches are landed.
