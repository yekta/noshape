# psui (Part Studio UI): current state
Updated 2026-12-20 05:17 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-20 08:05 UTC
Landed 12-20: window-box click 4c1d49e1db, rho panel + transform box cbb70e6229, arc3 5ac1a93cfe, ellipse 35bb0e16e2,
s411 078f8726d5, boxplane 21f03ae4e0, boxhist e10b033831 + e42c473fd9 (older: see git log).
SCORE LINE window box (lead 07:0x, replaces the boxhist ruling): the first click on a selected item after a +-30 px window
box keeps it (14/20 takes; 10/10 outside step 171); an empty click clears. Expected misses: boxhist n0 t1/t2, n1 t1/t2,
n2 t1, p7 t2 (step 171 is 4/10 in live with identical steps and timings). pointpick 1-vs-2 empty clicks: t2 2-click CLEAR
expected miss (lead 02:2x).
glyph2: main before 4c1d49e1db diverged at s431 (as qa); replay with it on vibex9 to confirm s431-s489.
Replays: run.py directly on vibex9 (ssh, Xvfb :393, ~/agents/psui-sk/target/release/noshape); uip-some.sh via rb.sh gave
"no recording" at step 45 today.
ZOOM-REACH (live2 b3604dc0): all reaches fixed px; ours too. Point reach circle (~8.7 px) is skasm's; our hover shares
point_square_px, so check hover shots after skasm's change.
OPEN: XF-BOX placement asked of live2 (REQUESTS 05:43): live's box level with the pointer, 56 px above the arrow, after a
drag from the centre; ours = pointer + (72, 48 down) (sk2-1121). Fix from that capture.
sktools3 shots: compare `cd <worktree>; python3 /root/psui-scratch/sktcmp.py tests/ui-parity/hm1219-sktools3-<case>--t1.json
/root/live2-scratch/l24/ev/shots /root/psui-scratch/sk3s/<case> [filter]`; all 9 cases in /root/psui-scratch/sk3cmp-all.txt.
Row tools: rows.py <base> <shot> x0 y0 x1 y1 step (changed-px runs per row, live coords), fitc.py (circle fit), amap.py
<shot> x0 y0 x1 y1 [step] (ASCII colour map; crops ours to live coords). Live DOM probes (txt.js input rects):
/root/live2-scratch/l24/rt/out/<take>.jsonl ("step" i+1 holds the js after shot i).
BLUE-FRAME (commit-shot 1102x622 frame) is NOT ours: live2 checks after ZOOM-REACH; the answer comes to psui.
Other: ellipse pointer dot after a commit (live none at ptr-after, 1123 notes say a dot: capture needed); transform
enter-15 (live 5429 px vs ours 2575) after the box.
use hov-edge-midpt (Use lights a model edge's midpoint, click makes a point) = skasm's use s70.
s842 (pointpick): the lead's 02:2x ruling covers it (expected miss) unless qa's rescore says otherwise.
use s70 is skasm's (lead). skasm owns transform3 s51 constraints, chaincorner, wakefirst.
Tools: /root/psui-scratch/stepctx.py <scenario> <live> <ours> <step> [keys] prints the steps before a divergence and
both states. uiprgs.sh now waits for the Xvfb socket (a 1 s sleep lost :398/:399 on a loaded host).

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-sk (replay-only, main 5ac1a93cfe + window-box sketch_mode.rs), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
