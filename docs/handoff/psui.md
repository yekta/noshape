# psui (Part Studio UI): current state
Updated 2026-12-19 14:19 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-19 14:19 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17; extend selection
253d22c4d1; Extend picked-line colour 0ed32eaeaa; hover pause floor bb2e0d513a; Split middle mark 989082450c; spline tip
disc 33b1e74cc3; glyph click clears a plane 7a7d5363bb; parallel plane neither lights nor takes a click 5b2baf8e13.
qa rescores hovcomb-sk, sktools-extend3, pointpick-glyph/-model on greens with them. dimdraw/dimdraw2 match (qa).

In flight: psui-box (log /root/psui-scratch/land-box3.log; the first try 8c6283c3 failed a rebase conflict at 13:57,
rebased clean, re-landed): the click after a box select does nothing after a small box (both sides < SMALL_BOX_PX 45)
or on what a bigger WINDOW box picked (`BoxClick` in scene sketch_mode.rs; live2 hm1219-boxclick + -boxclick2 table,
t1 = t2; the 45 px threshold sits between live's ±15 and ±30 boxes). When landed: send qa the sha (it rescores
pointpick s822 + boxclick), remove psui-box (worktree, vibex9/vibe2/ymini).

Next, untested: /root/psui-scratch/planesk-iso.patch (apply in a fresh worktree from origin/main, `git apply`): live2
hm1219-planesk (t1 = t2): parallel planes take no GPU pick in sketch mode, so in iso the plane behind (Front/Right) lights
and takes a click. SceneOptions.sketch_normal (scene builder.rs; parallel plane fill `pick_through`, as the own plane),
set beside opts.sketch_plane in part-studio-ui sketch.rs (3 places), + GPU test
`in_iso_the_plane_behind_a_plane_parallel_to_the_sketch_lights_and_takes_a_click` (sketch_ui_tests.rs). Run
part-studio-ui "plane" + scene lib, then land.

hm1219 replay sweep: vibex9 ~/tmp/psui/all1 (run.py on :397, load 35-45, ~15 min per take; times out at 5000 s with
few done). So far dimdraw t1, dimdraw2 t1 match; hooksnap t1 s126 ours adds a VERTICAL on the 3rd Point-tool click
(30.5, 52) (live none): skasm's, not sent yet (send with the next batch). Rerun the remaining takes in parts (≤90 min
per slot ticket), skipping those qa already scored: sktools-*, sktools2-*, pointpick*, s7* (s7sel/s7stuck match).
Replay: worktree psui-sk at origin/main, `u=$(cat /root/psui-scratch/uiprgl.sh); NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
/home/ngyekta/bin/slot bash -c 'bash -c "$1" uipr :397 <dump> /home/ngyekta/tmp/psui/<out> <scen--t1…>' zr "$u"`.
With skasm: sktools2 s148 spline end-handle drag (live2 8c1402968b: moves the spline's ends only with a selection).

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-box (landing), psui-rr + psui-sk (replay-only), psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
