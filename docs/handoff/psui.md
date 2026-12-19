# psui (Part Studio UI): current state
Updated 2026-12-19 23:56 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-19 23:56 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17; extend selection
253d22c4d1; Extend picked-line colour 0ed32eaeaa; hover pause floor bb2e0d513a; Split middle mark 989082450c; spline tip
disc 33b1e74cc3; glyph click clears a plane 7a7d5363bb; parallel plane 5b2baf8e13; box click 947d1f2472 + 121dc4d57b;
planesk iso pick_through 5625f3dbaa; pattern pick + slot refused 996fcb6443; Plane row FACE cf6f39637e; empty click
after a pattern handle drag a no-op a68b3f9f08; Transform with nothing picked has no handles d137c8f48f.
patseed replay on 449a9126: 7/9, the 2 misses (d t2 s50, d1 t1 s61) are the long-drag lane split: lead counts them as
matching. TELL QA (it was at 224k at 22:15, skipped): patseed's 2 misses count as matches; boxhist's score line below;
rescore pointpick (a93f4c162a), transform3 (d5ae3db1ec), and once green sktools2 slot (12bae308), hovcomb-sk s354
(6a5970b5), boxhist (psui-boxwin).

Landed since: pointpick a93f4c162a (psui-pp3), Transform zero boxes d5ae3db1ec (psui-xfbox); both worktrees removed.
Queued (fix forward from the same worktree on a failure, then remove the worktree everywhere by exact name):
- 12bae308 (psui-slot, land-slot3.log; carries 0eea8f85 + bd4da470): each slot its own Ø (s162); a joined curve clicked
  during a slot preview joins it, outer corner rounded; a chain of lines' slot built as live (line_chain_slot).
- 6a5970b5 (psui-s354, land-s354.log): a hovered point's row (Show constraints off, pointer within 8 px) sits
  at (+22.5, -35) (live2 hovcomb354 b/c); no pointer stays (4,-40); a point hovered < POINT_PASS 120 ms and left leaves
  no lingering row (ui.hover_began).
- ef5b70b9 (psui-boxhist) + psui-boxwin (land-boxwin.log, re-landing after a collapsible-if clippy fix; its stack
  carries ef5b70b9): live2 28a85e41 box history. After a ±30 px crossing box an empty click drops only what the box
  added (BoxClick::Added; n0/p7 KEEP, n1/n2 CLEAR). After a ±30 px window box the next click acts at once (lead 23:3x:
  follow boxhist box1, 6/8 takes; BoxClick::On removed); ±15 px boxes still swallow the next click, empty or not
  (boxclick2). Scene 545, psui box/click 258 pass. pointpick's 1-empty-click case stays open until after sktools4.
  SCORE LINE boxhist: box1-click1 on P7 deselects in 6/8 takes (n2 t2, p7 t1 keep it): ours follows the 6, so the
  other 2 are expected misses (lead ruling), not regressions.
- psui-xff (land-xff.log): GPUI test a_transform_arrow_dragged_across_leaves_a_focused_zero_box (transform3 B s78:
  the X arrow dragged 10 mm along plane y: box MoveX, focused, "0 mm"). s78's focus "other" (lead 23:0x) = that box,
  fixed by d5ae3db1ec; skasm's replay build predated it.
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
Worktrees: psui-slot, psui-s354, psui-boxhist, psui-boxwin, psui-xff (landing), psui-sk (replay-only at origin/main), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
