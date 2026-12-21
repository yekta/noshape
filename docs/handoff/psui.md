# psui (Part Studio UI): current state
Updated 2026-12-21 13:30 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-21 13:30 UTC (handed off at 217k for compaction; lead resumes)
HOSTS NOW: vibex9 down since ~11:50 (lead 12:02): app builds + replays on vibe2 via ~/bin/slot, one app at a time, the land
queue first; crate tests on ymini. vibe2 copies: ~/agents/psui-uf3 (release 12:56 = main d4e14e86c1), ~/tmp/psui/rp3.sh
(`ssh vibe2 'WT=psui-uf3 timeout 3500 ~/bin/slot bash ~/tmp/psui/rp3.sh <tag> <display> <scenario>'`). When vibex9 returns:
rm -rf its ~/agents/psui-uf2 (landed).
LANDED today: 036008107d, e43aebea15 (s68), bfd57a0fcd (Mirror live defect), 0c2274a15e (fillet box), fd2ace2364 (run.py
passes NOSHAPE_UI_LIVE_* > 100 KB as "@<file>"), d4e14e86c1 (s111: offset of a default plane 150 mm as std, was 100).
IN FLIGHT: worktree psui-uf3, commit 814056c69d (not landed): a new fillet's box = corner + 1.3 R in along the sketch-x
edge + 0.72 R out along y (plane) + (-33.5,-5.2) screen px; fits live2 skfillet-box-corners + skfillet-box-zoom (R5 4
corners, R10 at 3.6 and 4.3 px/mm) within 1 px. Tests pass (scene fillet 24, UI box 49). Replay bz1 (old build) on vibe2
~/tmp/psui/bz1 was running; then rebuild psui-uf3 on vibe2 (not while bz1 runs), replay hm1221-skfillet-boxzoom--t1, land.
RULE (DECISIONS 828ea13846): one replayer per USER-FLOW take (core for USER-FLOW-3) posts the step list in the relay; claim a
step in the relay before fixing; never rerun a take yourself to recount.
QUEUE (lead 13:2x; claimed in relay live2-c153-0750.md, core's 13:24 USER-FLOW-3 t1 table, 417/481):
1. skfillet-boxzoom (above).
2. USER-FLOW-3 UI items: plane hover tooltip live doesn't show (s42, s222, s308, s356: ours "Right"/"Top"); long tool
   tooltips (s109, s130, s301: live "Create new sketch (shift+s) A sketch is...", "Plane Create a new construction plane..."
   vs ours the name: likely the hover rest, cf. 9f3f8ea343); focus none/field (s309-311); Fillet's remembered 2/1 mm seed
   (s406-425: the scenario lacks live's account values; seed, not code); Boolean 1 / Draft 1 not lit as related (s286-295,
   s326-328, s387-399): check the related-rows rule; a missing provenance goes to core via the relay.
3. USER-FLOW-4's look (hover, glyph, dialog) once live2 records it; its sketch side is skasm's.
HANDED OFF (lead 12-21): New->Add (std booleanStepEditLogic / evCollision) and Split Keep tools (std splitEditLogic: 1-face
tool) are core's; s203 (fillet retype moves a different edge on a dimensioned rectangle than SK5) is skasm's, request
SKFILLET-RADIUS-WHICH-MOVES in REQUESTS.md (live2 resume list). Notes: relay psui-1221-1108.md.
CONTEXT: summary scripts only (counts, one line per finding), sed <= 25 lines, never grep the transcript; end the turn at 200k.
TEST FILTERS: GPUI test modules are part_studio::sketch::ui_tests::<name> (feel, hover_matrix, snaps, sketch_hover, list,
dialogs...). Fillet box tests: /root/psui-scratch/t-fbox2.sh (first 2 lines through rb.sh).
Worktrees (max 3): psui-uf3, psui-handoff.
Later: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77; S4/S5 rows; hovcomb-ps s262.
