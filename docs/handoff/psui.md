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

## STATE 2026-12-16 21:48 UTC
- In queue: 68091dff (psui-ax, spline band over handle tips), f713410d (psui-bb, empty reference field answers as
  "button:Select Part Studio…"; der46 replays clean). Once landed remove psui-ax, psui-bb (+ vibex9 agents/<name>,
  ymini noshape-host/agents/<name>); psui-aw/psui-ba/psui-bc are replay-only, remove too (psui-bc after its replays).
- psui-bd (NOT committed): corner rule on its own commit. In a dialog field that refuses vertices, the pointer in a
  corner's pixel takes the edge through it whose far end is nearest the eye (behaviors.rs edge_for_refused_corner,
  run from rehover on the raw pick: our raw pick at a corner is an EDGE, never the vertex; viewport.rs
  ids_near_pointer). Test feel_tests a_refused_corner_gives_the_edge_whose_far_end_is_nearest (Trimetric +
  Isometric, 7 corners each). Run /root/psui-scratch/bd3.log; with an_edge_seen_end_on, b3_field_vertex,
  use_on_a_corner. If green: commit, note in the body the one miss (Dimetric (40,30,0): live upright JHJ, rule the
  bottom y edge), land. Evidence: live2 e000f363ef (hm1216-vtx, actually Trimetric), dc0b4f3b3d (vtx2 Dimetric),
  3128ae87 (vtx3 Trimetric), c657a923 (vtx4 Isometric): 20/21 corners. Faces (Extrude) stay as they are (no rule
  fits; view and pixel dependent). Lead dropped the depth-buffer hypothesis.
- Part 2 replay ze (psui-bc, vibex9 ~/tmp/psui/ze/run.log): der46, revolve, sweep-in, loft-in, mirror, lpattern
  match. To fix: chamfer 1 vs 5 mm, draft 5 vs 3 deg (likely live's last-used values: patch and --compare-only as
  for Fillet); sweep-pre s3 live kind EDGE owner null for Sketch 2's line clicked in 3D (bs146-presel too) while
  Sketch 3's line stays SKETCH_ENTITY (loft-pre): rule unknown; loft-pre s3 a click at the midpoint of the SELECTED
  Sketch 3 line (3 moves along it) deselects it in live, ours snaps to its midpoint POINT (behaviors.rs
  update_hover midpoint arming): rule unknown, may need a live probe. extrude-region pair still running. Then a
  zshot look replay vs live shots (as part 1).
- Chain b0mw4b053: after ze ends, zrep4.sh zh2 (hms1215 g x8 + line-h iso/jump/woken) then zm (hms1215 dim-a,
  line-a, none-a, offset-c, trim-c). Session restarts kill it: check ssh vibex9 pgrep -af run.py.
- Next (lead order): context menus, all mine: Part Studio f03ac431a5 and sketch fc9d5fb0 (cm1216-sk-*, menu
  top-left at pointer +(0,2) px): replay against ours, fix every difference. Then Measure readout: live "Point" +
  XYZ comes from a no-tool click on the edited sketch's line END (dim-a s77, SKETCH_ENTITY); ours "Length": check
  zm. line-h-iso: the empty click (985,585) selects PLANE Right in every take; the ray meets x=0 at ~(0,-50,5) in
  front of the sketch: likely a real plane-area hit; check ours in zh2. line-h-woken s36 constraints live 2 / ours 1.
- Look diff (b) open: Boolean-in with both parts in Tools, live keeps P2's edge inside P1 and P1's lower edge lit
  orange; ours drops them. Later: material retakes, r3a/r3b, flange s126. Scratch: /root/psui-scratch/pending-1214.md.
- zrep4.sh = zrep3.sh with -j4, 3 tries and a BIN-OK check (release builds OOM on vibex9 under load).
