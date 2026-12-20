# psui (Part Studio UI): current state
Updated 2026-12-20 01:23 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-20 03:27 UTC
Landed 12-20: pointpick a93f4c162a, Transform zero boxes d5ae3db1ec, slot d8690a768e, s354 aac3ead6bf, boxhist e10b033831 +
window-box click e42c473fd9, s78 test ba6f920c53, boxplane 21f03ae4e0 (worktrees removed). Earlier 12-19 lands: archive.
SCORE LINE boxhist: box1-click1 on P7 deselects in 6/8 takes (lead ruling). pointpick 1-vs-2 empty clicks before a box:
keep the current rule (keep if pre-selected, clear if the box added it); the t2 2-click CLEAR is an expected miss (lead 02:2x).
Queued (land-s411.log, land-cref.log in /root/psui-scratch):
- psui-s411: a selected plane's amber overlay fill is pick_through (renderer draws unpickable meshes into the pick pass
  as id 0, so it hid the plane: no hover, click = empty, all cleared). GPUI test
  a_selected_plane_clicked_again_goes_out_of_the_selection (feel_tests). qa pointpick-model s411.
- psui-cref: constraint tool click: a later pick that can't complete the constraint clears the picks, tool stays on, no
  message; Coincident on one line's two ends and Symmetric on 2 points + circle set the toast (refusal words, kept
  after Esc). Scene test a_refused_later_pick_drops_the_picks_and_the_tool_stays.
sktools4 replay (green e10b033831, vibex9 ~/tmp/psui/sk4-<case>, ours copied to /root/psui-scratch/sk4/): dimang,
dimcirc, dimpc, fix match; coincident/parallel/perpendicular/equal/tangent/symmetric diverge at the refused pick (cref);
skasm told 03:1x: concentric s87 extra VERTICAL on line creation, midpoint s160 and normal s140 geometry. fix: see log.
sktools3 replay with shots DONE (green e10b033831): states as before (transform now matches; arect s91, cparc s109, crect
s83, intersect s47, use s70 are skasm's). Shots copied to /root/psui-scratch/sk3s/<case>/NN.png (NN = step+1). Compare:
`cd <worktree>; python3 /root/psui-scratch/sktcmp.py tests/ui-parity/hm1219-sktools3-<case>--t1.json
/root/live2-scratch/l24/ev/shots /root/psui-scratch/sk3s/<case>` (slow: run in background, ~5 min per case).
NEXT: ellipse look diffs (P0 feel), from sktcmp: ptr-line (tool on, over a line) ours lights (240,192,128) orange-ish, live
(192,160,144); ptr-35-10/35-15 (after the centre click) our preview bbox y 377-548 vs live 419-506 (ours taller: likely a
circle where live draws the flat ellipse); click-major ours y 459-493 vs live 419-506; ptr-after/after-shape: ours keeps
58 px at (1136,414)-(1199,606) that live doesn't have. Then run sktcmp on arc3 circ3 conic cparc crect arect transform use.
s842 (pointpick): the lead's 02:2x ruling covers it (expected miss) unless qa's rescore says otherwise.
use s70 is skasm's (lead). skasm owns transform3 s51 constraints, chaincorner, wakefirst.
Tools: /root/psui-scratch/stepctx.py <scenario> <live> <ours> <step> [keys] prints the steps before a divergence and
both states. uiprgs.sh now waits for the Xvfb socket (a 1 s sleep lost :398/:399 on a loaded host).

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-s411, psui-cref (landing), psui-sk (replay-only, takes staged at c0a72b3c5f), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
