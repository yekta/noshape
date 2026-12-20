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

## STATE 2026-12-20 01:23 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17; extend selection
253d22c4d1; Extend picked-line colour 0ed32eaeaa; hover pause floor bb2e0d513a; Split middle mark 989082450c; spline tip
disc 33b1e74cc3; glyph click clears a plane 7a7d5363bb; parallel plane 5b2baf8e13; box click 947d1f2472 + 121dc4d57b;
planesk iso pick_through 5625f3dbaa; pattern pick + slot refused 996fcb6443; Plane row FACE cf6f39637e; empty click
after a pattern handle drag a no-op a68b3f9f08; Transform with nothing picked has no handles d137c8f48f.
patseed replay on 449a9126: 7/9, the 2 misses (d t2 s50, d1 t1 s61) are the long-drag lane split: lead counts them as
matching. qa told 2026-12-20 00:1x (patseed ruling, rescores, boxhist score line).

Landed since: pointpick a93f4c162a, Transform zero boxes d5ae3db1ec, slot d8690a768e (232b0ef9), s354 tile row
aac3ead6bf, boxhist e10b033831 + window-box click e42c473fd9 (85b78b30), s78 test ba6f920c53. Worktrees removed.
SCORE LINE boxhist: box1-click1 on P7 deselects in 6/8 takes (n2 t2, p7 t1 keep it): ours follows the 6 (lead ruling).
Queued: psui-boxplane (land-boxplane.log): a selected plane stays through a box in a sketch, the empty click's release
drops it (qa pointpick-glyph s425: live keeps Front through the ±30 px window box, neither picks the free point).
NEXT (qa 00:4x, pointpick on 04bba0ae79 0/6, 4182/4698):
- model s411 (Part Studio, top view, sketch closed; selection = 2 Sketch 2 entities + Top plane, Top added by the s393
  click at world (-14,-12,10) off the block): the same click again toggles Top off in live (2 left), ours clears all
  (0). Likely our pick skips an already-selected plane (hover null in both) so the click is empty. Find the Part Studio
  click/hover pick for planes (mod.rs) and let a selected plane be hit and toggled.
- s842 waits for live2's pointpick 1-vs-2 empty-click retake (running 00:3x).
sktools4 (live2 3847f84fdd, relay "2026-12-20 00:3x"; 13 cases, v=t1=t2): replay on green c0a72b3c5f queued in vibex9's
slot (sk4.sh, log /root/psui-scratch/sk4.log, outputs vibex9 ~/tmp/psui/sk4-<case>; takes staged uncommitted in
psui-sk at c0a72b3c5f). psui rows: refused 2nd pick clears the selection (no message); Concentric never picks a line;
pair preselected + tool applies at once, tool off (test two_lines_through_every_constraint_button_as_lives); Coincident
(2 ends of a line) / Symmetric (2 points + circle) banners stay after Esc. Constraint moves/dims are skasm's: send
skasm + lead the replay numbers.
sktools3 p4 replay (449a9126, ours in /root/psui-scratch/p4/, live in qa-scratch/suites/…sktools3/takes/live-*): 4/10,
976/1270. transform s56: already fixed by 391491fed5 (18:47, after the replay build). use s70 (skasm's: lead 23:3x, skasm checks live's 2nd entity, may file a live2 retake): after the front edge is used, a click at its
middle (20,0) makes a midpoint point in live 12-19 (Show constraints off, t1=t2); live use-convert 11-23 re-used the
edge there (ours, test use_over_a_used_edges_glyph_lights_the_glyph_not_the_edge). Others (skasm): intersect s47 message, crect s83, arect s91, cparc s109. ellipse/conic/arc3/circ3 match.
Hover/preview rows still to compare with shots (sktcmp.py / hovcmp.py, ours +(242,90); shots get overwritten per
scenario: single takes).
skasm owns transform3 s51 constraints, chaincorner, wakefirst.

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-boxplane (landing), psui-sk (replay-only at origin/main), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
