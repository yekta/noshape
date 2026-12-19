# psui (Part Studio UI): current state
Updated 2026-12-19 04:10 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests: rb.sh default host ymini (DECISIONS eb3f2900a9, rb-hosts psui* ymini; worktree based on eb3f2900a9+); its slot
  queue 2+ deep: NOSHAPE_RB_HOST=vibex9. Replays and app shots stay on vibex9.
- App builds and replays on vibex9 (lead 11-29 13:00; vibe2 is the land queue's alone): `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
  bash -c "$(cat script)"` until the rb-hosts change (psui* → vibex9) lands; replays through ~/bin/slot there, ≤3 apps, ≤90 min per
  ticket. The script exports OCCT_ROOT=/opt/occt CARGO_PROFILE_DEV_DEBUG=line-tables-only TMPDIR=$HOME/tmp/psui;
  `git diff --name-only origin/main | xargs -r touch -c` first. Scripts in /root/psui-scratch/run*.sh (b18/b19 scripts still name
  vibe2 paths: point them at vibex9). The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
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
  Run: `NOSHAPE_RB_HOST=vibex7 tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/ngyekta/… paths). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## STATE 2026-12-19 04:10 UTC
Landed overnight (qa told 03:1x; vars-a + transp a/b/c rescore on the first green with them): box corner end-inside 57d4f5895e
(fixes the fillet-drag red seen on 263615d0b), per-tab Redo 456ea7b388, camera-menu Esc d26a207f14. Their worktrees removed.

dimdraw (live2 hm1219-dimdraw, 53c5252f; live shots /root/live2-scratch/l24/ev/shots/hm1219-dimdraw--t1-<name>.png, 1919x992):
- Compare: `python3 /root/psui-scratch/dimcmp.py tests/ui-parity/hm1219-dimdraw--t1.json <live shots> <our shots> [filter]`.
  Our NOSHAPE_UI_SHOTS are per step (<step+1>.png); ours = live + (242, 90) px (window offset, same 5.625 px/mm); live's
  plane outline moves once a dimension exists (rows ~208/830: ignored by the ROI).
- Matched already: placement, hover/selected/placed colours, value box (blue/grey, green ✓ in both).
- QUEUED 9f570cd3 (worktree psui-dimlit) "a dimension's lines light as hovered (hovered, selected, in its box) and go unlit
  on Enter; the Dimension tool's model-edge pick lights the edge": dimension_lit() curves marked HOVER (was a flat 3 px
  PREHIGHLIGHT overlay / amber in the box / yellow on re-edit); commit_dimension's exact-text Enter now refresh_scene (the
  line stayed amber after Enter); linked_model_ref maps reference-only picks to their Edge/Vertex. Send qa the sha.
- Verify replay running: release build of psui-dimlit + replay t1 on vibex9 -> ~/tmp/psui/dimdraw2r (log
  /root/psui-scratch/dimdraw-rp2.log); fetch shots, rerun dimcmp (editing/placed-tool/hovered/edge-h1 rows).
- Left: hovered/picked sketch line 6 px wide in ours vs 4 px live (core 2 + 1 AA each side; ours adds an outer
  (250,223,192) row): general hover look, own fix. circ: live made none (pick 2 mm inside the rim), ours made one: wait
  for live2's hm1219-dimdraw2 (circle/arc length). lin-pp hovered: ours lights points accO 100, live none.

Other: qa emptyq5 first diffs for psui (low priority, 48 rows): /root/qa-scratch/suites/emptyq5-psui.txt (mostly
dialog titleState / messages: many look like core's regen results: sort by owner first).
live2 plan for interaction-feel "Not measured yet" rows: relay /root/lead-scratch/relay/live2-c153-0750.md, newest psui
section (batch 1 S7/P1/S1/S6/S5 being captured, batch 2 after): read and amend there if needed.
Worktrees: psui-dimlit (queued), psui-rr (replay-only, at origin/main), psui-handoff.

Next:
1. dimdraw verify replay -> any remaining diffs; 9f570cd3 lands -> qa sha (they rescore dimdraw on it); remove psui-dimlit.
2. Line hover width 6 -> 4 px (check the hover-look tests/captures first). dimdraw2 when it lands.
3. live2's feel-row batches (relay file) as they land; hovcomb-sk/-ps rescores from qa; transp seeds replay.
4. parx 3-app repro (uiprt.sh). emptyq5 triage. Later: escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
