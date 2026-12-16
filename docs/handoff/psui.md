# psui (Part Studio UI): current state
Updated 2026-12-16 06:03 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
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

## STATE 2026-12-16 19:25 UTC
- Landed since: e79b3cd7fa drag-over lighting (psui-ay), ef1f0c94d3 ui-parity driver keeps a held drag down through
  hover steps (psui-az), 82fbd46e07 live2's hm1216-dlg seeds. In queue: 68091dff (psui-ax) a selected spline's band
  covers its handle tips (shaders.wgsl vs_point: an unlit tip, style 64, unlifted at +10 units, behind the lines' +12).
  Remove psui-ax by exact name (+ vibex9/ymini copies) once landed; psui-aw/psui-ba are replay-only, remove too.
- psui-bb (c106cbdf07, NOT landed yet): an empty Part Studio reference field marked "button:Select Part Studio…"
  (fs_reference.rs; live der46-derived-edit-source s10). Land once der46 replays clean in psui-bc.
- psui-bc = main + 8a95c01678 (live2 hm1216-dlg2) + bb's fix: REPLAY ONLY. Chain bx9co5thf: zrep4.sh ze (der46 + 16
  dlg2 t1) then zh2 (hms1215 g x8 + line-h iso/jump/woken). Results on vibex9 ~/tmp/psui/{ze,zh2}/run.log.
- Dialog-hover part 1 (8 t1): every state matches (Fillet radius 4 vs 5 mm = live's sticky last-used radius; with
  4 mm both match). Look (zshot zs; /root/psui-scratch/zs/{chg,align,cells,warm}.py; ours = live +242,+90 px):
  (a) refused vertex at the block's top front right corner, exact pointer (1208.30,523.87): live the upright edge
  (Fillet/Chamfer) / right face (Extrude/Shell), ours the x edge / top face (renderer.rs pick_reaching_exact "across"
  rule, from whole-pixel b3 11-21). Lead asked live2 for corners exact + ±0.5 px: keep the rule until then.
  (b) Boolean-in with both parts in Tools: live keeps P2's edge inside P1 and P1's lower edge lit orange; ours drops
  them (lit while hovered). Not yet traced.
- Lead queue after the dialog-hover replays: (1) Measure readout for another sketch's line: live "Point" + XYZ, ours
  "Length" (hms1215 dim/line/none/offset/trim-c): check the seeds first. (2) line-h-iso: an empty click in iso selects
  the Right plane in live: real rule or seed artefact? check before matching.
- zrep4.sh = zrep3.sh with -j4, 3 tries and a BIN-OK binary check (release builds OOM on vibex9 at load ~40).
- Retakes queued with live2: material seeds (fields-material-properties-shows-13, material-library-property-fields,
  chk21-material-assign). Then r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
