# psui (Part Studio UI): current state
Updated 2026-12-18 20:47 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 20:47 UTC
Landed today: DIM-PLACE, psui-fl, -svs, -anim, -thin, -linelit, -vmenu, -walk 64a7f0ed10, -vt469 3a07e9ecf9, region owner
ff9fdc196d, DIM-PICK-SLOPE5 e666742d57, moved-face menu d2d6b1d10e, rolled-back Variable 0a97b38807, orbit hover + runner press
rest 9b70ded501 (worktrees removed; qa rescores hovcomb-ps P2/P3 on a green with 9b70ded501; qa now copies main's tools/ui-parity
to vibe2 before each replay).

Queued / landing (check by subject in origin/main's log; then remove the worktree by exact name + vibex9/vibe2/ymini copies):
- psui-parxcpu QUEUED 0bccc4ff "another sketch's line crossed before any pick answers wakes" (SKETCH-PARALLEL-OTHER-SKETCH-WAKE,
  parx s161). Tell qa when it lands (qa rescores parx).
- psui-regfill: land.sh running (log /root/psui-scratch/land-regfill.log; re-run from the worktree if no QUEUED). S1c: a selected
  region of the sketch being edited filled palette SKETCH_REGION_SELECTED #f9bd3f at 0.6 (no region tint) -> (246,204,122) over
  the Top plane as live; was the picked-region tint (235,213,180). Highlighting.editing_sketch. Test
  a_selected_region_of_the_edited_sketch_is_filled_amber (37 region/plane tests pass).
- psui-boxcorner (uncommitted; test run /root/psui-scratch/boxcorner-t.log, filter `box`): (1) box_select.rs window: a line
  whose projection leaves the window only within 1 px of a corner is taken (live2 hm1218-boxwin-corner C1-C6: corner exactly on
  hidden edge JHh takes it, +-4 px doesn't; = hovcomb-ps s57 3 vs 2). Test a_window_takes_a_line_leaving_through_its_very_corner.
  (2) run.py empty_feature_list: live's {"rows":[],"rollbackAfter":null} vs ours null counts equal (Variable Studio; qa vars-c/d;
  older takes have null so the dump stays). When the test passes: commit, land, tell qa (vars-c/d, hovcomb-ps s57, boxwin-corner).

In flight: vibex9 slot ticket hcg (queued behind qa's uishards since 19:44): hovcomb-sk t1 on green with nav trace + shots ->
vibex9 tmp/psui/hcg-sk/{nav.jsonl,shots/NN.png}, log /root/psui-scratch/hcg.log.

S5n finding (sk s320-326): live's pointer (1154,582) sat on the edge-on Front plane's trace (live draws it as a 3 px line
x 664-1208, y 581-583; lit orange on hover, JCC) and ~70 px right of Sketch 1's vertical line: live's recorder put world
(60,0,15) elsewhere than the dumped camera says (Sketch 1's blue lines span x 971-1193, y 471-566). Ours maps world through its
own camera, so our pointer likely lands on Sketch 1's line/region, not on the bare trace. Check with the hcg trace where ours
went and what lit; a test that ours lights an edge-on plane's trace (Top view, sketch open, Select) is the next step if not.

hovcomb look compare: /root/psui-scratch/hcwhole.py <live json> <ours json> <our shots> <live shots> (whole-viewport colour
classes; our shot NN.png = 0-based step index). Live shots /root/live2-scratch/l24/ev/shots, live json
/root/live2-scratch/l24/rt/out/. Open cells: S7-two-selected-third-hovered (live sel 69 / yel 76, ours 174 / 3),
S6-chain-model-edge (live 54 hover px, ours 0), P4-dialog (140 vs 0), S4 held drags (small live counts, ours 0).

UNDO-PER-TAB-VARS (P2, qa TICKETS 8f275a8754): each tab keeps its own undo/redo (vars-a s118 redo kept in the Variable Studio
after a Part Studio edit; s154 Part Studio with a sketch open: undo false). Not started.
dimslope2-s05 s23 (3 apps): start_point_pending's 250 ms rest is load-sensitive; recheck in a loaded replay.
Local disk 81%. Worktrees: psui-parxcpu, psui-regfill, psui-boxcorner, psui-rr (replay-only, old 459a4bb6d), psui-handoff.

Next:
1. boxcorner test -> land; regfill/parxcpu land checks; tell qa.
2. hcg trace -> S5n; then S7, S6, P4, S4 cells.
3. UNDO-PER-TAB-VARS.
4. START-VIEW-SCALE (b) P3. Later: emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay, tdel-dt-n1 menus, nout replay,
   rr12 rev591 s77.
