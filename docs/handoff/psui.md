# psui (Part Studio UI): current state
Updated 2026-12-22 23:32 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (2026-12-22 23:32 UTC)

**In order:**
1. Done: the six fixes are on main (bf927a2a5e, 23:30); their matrix rows and ticket notes landed with this handoff.
2. **Second batch: rebased onto bf927a2a5e, on psui-next in psui-uf3 (HEAD 51a9974a07, four commits), NOT queued yet:** dd0b9b110a (an arc's glyph
   row by the pointer's last move; a row was placed one pointer move late on quick moves, fixed too), 533ed08092 (tests: a box counts hidden edges; a
   sketch line ending on an edge lights over it for a profile), 3958c7c8b1 (the pointer on a corner a drawing's dimension measures takes the dimension),
   51a9974a07 (REFERENCE-MANAGER-TABS: crates/app/src/ref_manager.rs, app-core reference_panel.rs, ops links / linked_documents / library_documents,
   document_update_references takes `documents` with a version each; an Assembly tab's icon opens the Assembly's own manager).
   The suites of 22:58 died in the 23:06 session restart (their logs just stop: check a log's time before calling a run alive). Running again since 23:31 on the rebased
   code: /root/psui-scratch/b2-spark.sh (AGENT_API.md brought back from spark: commit it; app, Assembly, Part Studio; t1.log) and b2-mac.sh (ops e2e on ymini2; ops1.log).
   When both are green: `touch -c`, land-eh2.sh in the background. Then its tickets (BOX-WINDOW-HIDDEN-EDGES, REFERENCE-MANAGER-TABS, DRW-EXT-OVER-EDGE /
   DRW-ORDINATE-MENU-ON-VIEW, GLYPH-ROW-LINE; notes in tickets-todo.txt) and the arc's matrix row made final.
   Waiting on live2 (REQUESTS 12-22): FILLED-FIELD-ROW (TAG-SKETCH-FIELD-ROW: no change before it). THIN-FACE-PICK is answered: no rule, no change (P3).
3. **Waiting in spark's slot:** drw5 (35 drawing takes; ~/tmp/psui/drw5.out ends DRW5-DONE) and oldtix-r (hole452-chain-metric, mp413-override-mass, vp136-scale-ratio; results in oldtix-r/). Read by counts, tick or fix.
   drw4 is done (19:42, read); its second ticket in the slot ends at once. Old takes: 184 of 244 match, the other 60 classified in /root/psui-scratch/ot/classified.md.
4. Then: a held sketch line over a part's edge (live: the held line wins within 4 px, live/psui/heldline-1222.json) checked against ours; EV1212-FOLDER-ROLLBACK's 4 takes rechecked; the Later list.

**Open questions**
- Lead: SUBASSEMBLY-MOVE-UNDO. Live has no undo for Move to new subassembly (behaviours.md 24166: Undo off, Ctrl+Z does nothing); ours has. Proposed: keep ours, record it as accepted.
- qa replays bo539-keep-tools-reedit first (Keep tools may be left over from another take), then the tolerance takes, view labels and its two sample rows: all in b4272d4eda.
- live2: FOLDER-EXPAND-HOVER, MEASURE-ESC-THREE-FACES, DIA-ARROW-NEAR-RIM (exact px still recording: don't fix a number yet), DRW-REFCARD (a) and (b), hm1222-matetips2, EXTEND-PICKED-LINE-COLOUR, DIM-INSIDE-LOOP.
- Answered 12-22 21:09-22:02, to tick with the second batch: BOX-WINDOW-HIDDEN-EDGES (hidden edges count as visible ones; the third edge of s57 leaves exactly through the box's corner, not copied), DRW-EXT-OVER-EDGE (screen px),
  GLYPH-ROW-LINE (a line's jump has no rule: left above), Top 1:1 (EDGE, nothing to code), THIN-FACE-PICK (a table, thinface-1222.json: still to read), closedref2, libsearch2, dxfarc, uprightpick.

**Drawing takes on 12-22's app** (23, /root/psui-scratch/drwcmp.py on drw4out/): all match but -text-above-below s9-s12 (live's EDGE after Enter is its reader's), Hole table properties s8-s9,
the two section-hatch takes and -orientation-top s4 (all three expected to match on psui-next's app), the view label (fixed since). Rerun them on the next app build.
**USER-FLOW-5:** 221 / 249. Left: the hinge at exactly 90 deg (skasm), s256 + s283, s299-s307 (the BOM's selection, the reader's): no app change. The BOM's columns match live within a pixel.
**Not differences (don't reopen):** Fill's curvature with an adjacent face (accepted, FILL-ADJACENT-FACE-ERROR), EDGE-ON-FACE-PICK s14 and SK-PATTERN-SEED (ties under a pixel), UF4's orange ring
just after a click, drw-hole-table s5-s6. The slider pin on a fillet (ASM-SLIDER-FILLET-ORIENTATION-BACK) is skasm's.

**Later:** matrix row 1170 (hm1222-normband, nb.wait), 721 (asked); DRW-REFCARD, parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77, hovcomb-ps s262,
drw-chooser-config-caret, DRW-INSERT-VIEW-DOC-PICKER (P2), BOUNDARY-SURFACE-PROFILES, QUERY-FIELD-CHIPS-KIND.
When all is landed: delete worktree psui-spark, branches psui-reach, psui-tools, psui-tools-land, psui-next, psui-next2, psui-next3, psui-next-backup; on spark ~/tmp/psui/{uf4app,uf5app,uf5root,lblapp,lblapp2} by exact name.
The warm copy on vibe2 (~/agents/psui-uf3) was deleted 12-22 (disk at 85 %); land.sh's precheck makes it anew (~6 GB, the first one slower). ymini2's ~/noshape-host/agents/psui-uf3 (25 GB) may go once the batches are landed.
