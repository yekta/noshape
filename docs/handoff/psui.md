# psui (Part Studio UI): current state
Updated 2026-12-18 21:48 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 21:48 UTC
Landed today: DIM-PLACE, psui-fl, -svs, -anim, -thin, -linelit, -vmenu, -walk 64a7f0ed10, -vt469 3a07e9ecf9, region owner
ff9fdc196d, DIM-PICK-SLOPE5 e666742d57, moved-face menu d2d6b1d10e, rolled-back Variable 0a97b38807, orbit hover + runner press
rest 9b70ded501, parx CPU wake bcb8c1218a (worktrees removed; qa told: rescores parx on a green with it).

Queued (check by subject in origin/main's log; then remove the worktree by exact name + vibex9/vibe2/ymini copies; send qa the
final shas: qa rescores vars c/d, hovcomb-ps s57, hovcomb-sk S1c, vars-a):
- psui-regfill QUEUED 6e980ae4 "a selected region of the sketch being edited is filled amber as live" (S1c).
- psui-boxcorner QUEUED 477c712b "a window takes a line leaving through its very corner; scorer: an empty feature list is null"
  (box window corner rule, live2 boxwin-corner, hovcomb-ps s57; run.py empty_feature_list for vars-c/d).
- psui-undotab QUEUED 430d651d "each tab keeps its own Redo, and a dialog's Undo doesn't count another tab's edit"
  (UNDO-PER-TAB-VARS: store UndoStack::push keeps redo entries of other tabs (apart(): tab-only names, disjoint; whole-state
  undo() drops it); from_history replays the same; Session::can_undo_since + doc_edited_in_dialog for s154).

In flight: psui-relmove (uncommitted): runner fix, crates/app/src/ui_script.rs. A held drag's `move rel_px` went from the
current pointer; live2 hm1218 takes give it from the drag's start (live at s244/251/258/264 = start + d). rel_target() picks the
reading nearer live's `at`; held keeps the start (3rd tuple field). Test a_held_move_goes_where_lives_pointer_went: run log
/root/psui-scratch/relmove-t.log (app test build, `cargo test -p noshape --bins -- a_held_move rel_px`). When green: commit
"psui: replays: a held drag's moves go from its start when live's did (hovcomb-sk S4)", land, tell qa.
hcg replay result (vibex9 tmp/psui/hcg-sk, local copy /root/psui-scratch/hcg): hovcomb-sk t1 278/379. ALL its look/hover
diffs come from that runner bug: S4 (s237-266) released the held corner ~200 px away, Sketch 1's triangle ended moved
(+20 mm, corner y -25.7; 83 states .sketch.geometry), so S5n (s322) hovered the moved vertical line (x 60.3) at world (60,0,15)
instead of the Front trace, and S5b s354's click at (25,10,0) took the Front plane, not line JFB (18 states kind/owner/related/
measure). Not app bugs. After the fix lands, re-replay hovcomb-sk to confirm; S5n's live pointer was on the Front trace anyway.

hovcomb look compare: /root/psui-scratch/hcwhole.py <live json> <ours json> <our shots> <live shots> (our shot NN.png = step
index). Live shots /root/live2-scratch/l24/ev/shots, live json /root/live2-scratch/l24/rt/out/. Open cells to recheck after the
runner fix: S7-two-selected-third-hovered, S6-chain-model-edge, P4-dialog, S4 held drags.
dimslope2-s05 s23 (3 apps): start_point_pending's 250 ms rest is load-sensitive; recheck in a loaded replay.
Local disk 82%. Worktrees: psui-regfill, psui-boxcorner, psui-undotab (queued), psui-relmove, psui-rr (replay-only, old
459a4bb6d), psui-handoff.

Next:
1. relmove test -> land; land checks for 6e980ae4 / 477c712b / 430d651d; send qa the shas; remove worktrees.
2. Re-replay hovcomb-sk (and hovcomb-ps) with the runner fix; then S7, S6, P4 cells.
3. START-VIEW-SCALE (b) P3. Later: emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay, tdel-dt-n1 menus, nout replay,
   rr12 rev591 s77.
