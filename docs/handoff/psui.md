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

## STATE 2026-12-20 05:15 UTC
Landed 12-20: s411 078f8726d5, cref ea172faa3d (worktrees removed), pointpick a93f4c162a, Transform zero boxes d5ae3db1ec,
slot d8690a768e, s354 aac3ead6bf, boxhist e10b033831 + e42c473fd9, s78 test ba6f920c53, boxplane 21f03ae4e0.
SCORE LINE boxhist: box1-click1 on P7 deselects in 6/8 takes (lead ruling). pointpick 1-vs-2 empty clicks before a box:
keep the current rule; the t2 2-click CLEAR is an expected miss (lead 02:2x).
Queued: psui-ell ca51b216 (land-ell.log): Ellipse preview after the centre = ellipse through the pointer, minor half the
major, no radius line; kept at the major click while the pointer rests; no axis line after; values centred on the radii.
Ready to land after ca51 (worktree psui-arc3, 4b8c51c4e4, scene 557 + psui arc/circle 61 pass): 3 point circle opens as the
circle on its chord; 3 point arc as a 45 deg arc (bulge left of the run) + centre dot; conic + shoulder dot; all kept at
the next click while the pointer rests (`rests_on`); center point arc draws nothing at its start click (was a full turn);
aligned rect keeps the edge length at click b. Test three_point_circles_and_arcs_open_round_before_their_last_point.
These contradict sketch-tools-1123 (circle / straight chord): live changed since; hm1219 measured twice each.
sktools3 shots: compare `cd <worktree>; python3 /root/psui-scratch/sktcmp.py tests/ui-parity/hm1219-sktools3-<case>--t1.json
/root/live2-scratch/l24/ev/shots /root/psui-scratch/sk3s/<case> [filter]`; all 9 cases in /root/psui-scratch/sk3cmp-all.txt.
Row tools: rows.py <base> <shot> x0 y0 x1 y1 step (changed-px runs per row), fitc.py (circle fit).
NEXT (sktools3 look; lead 05:3x: rho box, then transform enter-15; blue frame NOT ours: live2 BLUE-FRAME check after
ZOOM-REACH, answer comes to psui). Live's new value-box look (amap.py <shot> x0 y0 x1 y1 [step] prints an ASCII map):
- Transform drag-line-up10 (drag (10,0)->(10,10), pointer ends at page (1139,463)): live box 1186-1262 x 450-478 = right of
  the pointer (left edge +47 px), centred on its y; 1 px grey sides, a 2 px blue line along the bottom, grey under it,
  value right-aligned and selected (51,103,209). Ours: blue-framed box 1176-1252 x 494-514 (41 px lower), value
  left-aligned. Our code: part-studio-ui sketch.rs ~4045 (Transform handle's value box), transform_value_text ~385.
- Conic click-control: live a panel 1044-1202 x 404-450, top strip 404-416 with a grip mark, then the field (underline
  at 442, value right-aligned + selected at 1124-1142), green ✓ button 1150-1172, ✗ 1180-1198 in an outlined square;
  up-left of the shoulder (1166,436). Ours a plain blue-framed input 1116-1217 x 440-464.
  Same box style likely across all canvas value boxes now: check one more (rect/line typed) before changing all.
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
Worktrees: psui-ell (landing), psui-arc3 (to land), psui-sk (replay-only, takes staged at c0a72b3c5f), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
