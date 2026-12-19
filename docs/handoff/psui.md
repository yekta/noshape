# psui (Part Studio UI): current state
Updated 2026-12-19 12:32 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-19 12:32 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17; extend selection
253d22c4d1; Extend picked-line colour 0ed32eaeaa; hover pause floor bb2e0d513a (50-250 ms, DECISIONS 058d5a867a); Split
marks only a line's middle 989082450c. Green 728187762 has all but Split. qa rescoring hovcomb-sk + sktools-extend3 on it.

Queued: psui-split stack 5e0b2116 (log /root/psui-scratch/land-split*.log): 068832fb6c spline tip hover lights the tip
disc (ed.hover stays the arm); d75c843c6f glyph click clears model_selection too (pointpick-glyph s126); 5e0b2116c3 a plane
parallel to the sketch neither lights nor takes a click (pointpick-model s27, `parallel_to_sketch_plane`). When landed:
tell qa (it rescores pointpick-glyph/-model), remove psui-split (worktree + vibex9/vibe2/ymini).

Waiting on live2: boxclick retake (pointpick s822/823/842/851/865: live's first click after a box select does nothing,
suspected recorder artefact, clickCount 1 retake); PLANE-IN-SKETCH (REQUESTS.md 12:27): if live refuses planes BEHIND the
sketch plane rather than parallel ones, change `parallel_to_sketch_plane`.
With skasm: sktools2 s148 spline end-handle drag (ours changes both tangents), queued after trim s196.

Now: replaying every hm1219 psui take (sktools*, sktools2*, dimdraw*, pointpick*, hooksnap, s7*) on 728187762 in one
scoring run (vibex9 ~/tmp/psui/all1, log /root/psui-scratch/all1.log); then per-scenario reruns (one scenario per run:
shots overwrite) of mismatches; psui-side (hover/preview/selection look) fixed here, geometry/constraints to skasm.
Replay: worktree psui-sk at origin/main, `u=$(cat /root/psui-scratch/uiprgl.sh); NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
/home/ngyekta/bin/slot bash -c 'bash -c "$1" uipr :397 <dump> /home/ngyekta/tmp/psui/<out> <scen--t1>' zr "$u"`.

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py. sktools2 constr and S7 (s7sel/s7stuck) match.
dimdraw left: s76 skasm's. hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-split (queued), psui-rr + psui-sk (replay-only), psui-handoff.
Then: dimdraw2, parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
