# psui (Part Studio UI): current state
Updated 2026-12-18 20:15 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 20:15 UTC
Landed today: DIM-PLACE, psui-fl, -svs, -anim, -thin, -linelit, -vmenu, -walk 64a7f0ed10, -vt469 3a07e9ecf9, region owner
ff9fdc196d, DIM-PICK-SLOPE5 e666742d57, moved-face menu d2d6b1d10e, rolled-back Variable 0a97b38807 (worktrees all removed; qa
rescores each on a green by itself).

Queued (check by subject in origin/main's log; then remove the worktree by exact name + vibex9/vibe2/ymini copies):
- psui-hovnav 72ad8226 "an orbit drops the hover at its first move; replays rest at a drag's start as long as live did":
  viewport.rs Drag::Nav start set_hover(None) (hovcomb-ps P3; test feel::an_orbit_lights_nothing_while_held, fails without);
  run.py live_press_rests -> NOSHAPE_UI_LIVE_PRESS_MS, ui_script.rs live_press_rest(): a drag waits live's tdown-tmove (<=2 s)
  before its press (hovcomb-ps P2: live's Front plane lit at the press; ours pressed 60 ms after arriving, nothing lit).
- psui-parxcpu (land.sh precheck running 20:1x, log /root/psui-scratch/land-parxcpu.log; re-run land.sh from the worktree if it
  didn't queue): SKETCH-PARALLEL-OTHER-SKETCH-WAKE. sketch.rs unpicked_sketch_line_snap: while no pick covers the pointer
  (vp.pick_at_pointer_without None), another shown coplanar sketch's line within 6.75 px snaps like a lit one. Cause (parxg
  nav trace, green f1e5316ee5, 3 apps on vibex9): the walk's moves reached the app 160-500 ms apart and no hover changed during
  it. Test ui_tests::another_sketchs_line_crossed_before_any_pick_wakes; full part-studio-ui lib otherwise 1305 passed.

In flight: vibex9 slot ticket hcg: hovcomb-sk t1 on green (tmp/psui/noshape-green, /root/psui-scratch/uiprgs.sh: nav trace +
shots) -> vibex9 tmp/psui/hcg-sk/{nav.jsonl,shots/NN.png}. Log /root/psui-scratch/hcg.log. (Lead removed psui-rr's vibex9
target 19:47; the replay uses the green binary, no build.)

hovcomb look compare (hcs, psui-rr old build; copies in /root/psui-scratch/hcs/): /root/psui-scratch/hcwhole.py <live json>
<ours json> <our shots> <live shots> prints whole-viewport colour-class counts per named shot. Our shot NN.png = live step NN+1.
Our window is 1920x1080, live's page 1919x992: px don't match, so crops need our pointer px from the nav trace (hccmp.py
assumes live's px: wrong). Our replay JSON has no pointer px. Divergence: ps s57 (box 3 vs 2 edges = BOX-WINDOW-HIDDEN-EDGES),
sk s105 (region owner, now landed). Open cells:
- S5n-normal-sketch2-line-nosel (sk s320-326): at world (60,0,15) live lights the Front plane (JCC, outline orange 254,198,134);
  ours lights nothing. Live draws Sketch 2's line (0,0,208) blue, ours (0,0,0) black (= "shown-sketch line look" item).
- S1c (sk s104-118): the selected region's fill live (246,204,122) (2457 px of a 60 px crop); ours to measure at our px.
- S7-two-selected-third-hovered: live sel 69 / yel 76, ours sel 174 / yel 3. S6-chain-model-edge: live 54 hover px, ours 0.
- P4-dialog: live 140 hover px, ours 0; P4-transparent blue 3955 vs 1632 (timing?).
- S4 held drags: live small hover/yellow counts at arc endpoint/arc, ours 0.

BOX-WINDOW-HIDDEN-EDGES (P2): live2 delivered (live2-cov commit 34eb2b887a "box windows over hidden edges of the iso block");
read it next after S5n.
dimslope2-s05 s23 (3 apps): start_point_pending's 250 ms rest is load-sensitive; recheck in a loaded replay.
Local disk 81% (19:5x). Worktrees: psui-hovnav, psui-parxcpu (queued), psui-rr (replay-only, old 459a4bb6d), psui-handoff.

Next:
1. hcg trace -> S5n (Front plane not lit; sketch line colour), then S1c fill, then the other open cells above.
2. hm1218-boxwin -> BOX-WINDOW-HIDDEN-EDGES fix.
3. START-VIEW-SCALE (b) P3. Later: emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay, tdel-dt-n1 menus, nout replay,
   rr12 rev591 s77.
