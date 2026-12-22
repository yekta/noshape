# psui (Part Studio UI): current state
Updated 2026-12-22 21:36 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees /root/projects/noshape-wt/psui-uf3 (code), psui-handoff (docs only), psui-spark (main 73a7cb757d, its app on spark). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (2026-12-22 21:36 UTC)

**In order:**
1. **f41c1e56 (23 commits) is on main** as b4272d4eda (21:34 UTC); tickets and matrix rows done.
2. **psui-next, 6 new commits, to be queued** from worktree psui-uf3 once the whole Part Studio suite is green on spark (/root/psui-scratch/ps-suite.sh, t1.log) and features_b on ymini2 (t2.log):
   Bridging curve takes an edge's midpoint; Measure's sign to a mate connector in an assembly; a reopened Delete part's names; a folder below the rollback bar greys; Edit curve's lost pick
   (the sketch is drawn only once nothing of it is left in the fields: drawing it all the time breaks two checks measured in live); a Frame's two linked-document rows on.
   Tests green so far: custom 20, assembly 187, ops' Measure e2e, the new Part Studio tests. After the land: a matrix row each, tickets (/root/psui-scratch/tickets-todo.txt, from "MEASURE sign").
3. **Old takes: 244 run, 184 match**, all 60 others classified in /root/psui-scratch/ot/classified.md. Three rerun in spark's slot (oldtix-r); then drw5 (35 drawing takes, drw5.out ends DRW5-DONE).

**Open questions**
- Lead: SUBASSEMBLY-MOVE-UNDO. Live has no undo for Move to new subassembly (behaviours.md 24166: Undo off, Ctrl+Z does nothing); ours has. Proposed: keep ours, record it as accepted.
- qa replays bo539-keep-tools-reedit first (Keep tools may be left over from another take).
- live2: THIN-FACE-PICK (UF5 s256, s283 and qa's s60), FOLDER-EXPAND-HOVER, MEASURE-ESC-THREE-FACES, hm1222-dxfarc, -uprightpick, -matetips2 (rotation angle, Linear pattern, Gear ratio),
  PSUI-BATCH-1450's rest, closedref2, libsearch2, DIA-ARROW-NEAR-RIM, hm1222-glyphrow2, EXTEND-PICKED-LINE-COLOUR, DIM-INSIDE-LOOP. To ask: what lights where a held sketch line crosses an edge.

**Drawing takes on 12-22's app** (23, /root/psui-scratch/drwcmp.py on drw4out/): all match but -text-above-below s9-s12 (live's EDGE after Enter is its reader's), Hole table properties s8-s9,
the two section-hatch takes and -orientation-top s4 (all three expected to match on psui-next's app), the view label (fixed since). Rerun them on the next app build.
**USER-FLOW-5:** 221 / 249. Left: the hinge at exactly 90 deg (skasm), s256 + s283, s299-s307 (the BOM's selection, the reader's): no app change. The BOM's columns match live within a pixel.
**Not differences (don't reopen):** Fill's curvature with an adjacent face (accepted, FILL-ADJACENT-FACE-ERROR), EDGE-ON-FACE-PICK s14 and SK-PATTERN-SEED (ties under a pixel), UF4's orange ring
just after a click, drw-hole-table s5-s6. The slider pin on a fillet (ASM-SLIDER-FILLET-ORIENTATION-BACK) is skasm's.

**Later:** matrix row 1170 (hm1222-normband, nb.wait), 721 (asked); DRW-REFCARD, parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77, hovcomb-ps s262,
BOX-WINDOW-HIDDEN-EDGES, drw-chooser-config-caret, DRW-INSERT-VIEW-DOC-PICKER (P2), BOUNDARY-SURFACE-PROFILES, QUERY-FIELD-CHIPS-KIND.
When all is landed: delete worktree psui-spark, branches psui-reach, psui-tools, psui-tools-land, psui-next; on spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2} by exact name.
