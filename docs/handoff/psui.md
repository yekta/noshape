# psui (Part Studio UI): current state
Updated 2026-12-05 00:42 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh …`.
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

## RESUME HERE: NOW-56 (12-05 05:12)
- QUEUED 02e0fdb6 (05:0x, 5 commits): abdf516297 crossed mate limits, 45f804fdbe Tag Sketch profile, d91c13475d Tag row
  tooltip, 9b9e79187a TICKETS, 3934d45183 P0 Windows arc-reach stale pick (viewport.rs picks_after_frame/frame_behind +
  on_pick re-ask on stale layout; test a_click_after_a_camera_move_picks_in_the_new_view: [Plane(Top)] without the fix
  as CI, 36/36 with it; the re-ask branch never printed in traces). Lead told. If Windows CI fails again: trace on_pick
  Click (layout_epoch, adopt path, shown_sketch_hover_id's pick_at_pointer_without on the stale pick_cache).
- UNCOMMITTED in worktree psui (on top of the queued stack), qa rows (TICKETS 48d1f00473):
  - DRW-CELL-FIELDS-HIDDEN: drawing_cell_panel.rs marks "field:Text height" and "button:Horizontal/Vertical alignment"
    (the runner found none); drawing_view.rs: Undo does nothing while Panel::Cell is open (live cell139-bold-undo s9,
    the only live take with Ctrl+Z there) + test ctrl_z_with_a_cells_panel_open_changes_nothing (drawing_ui_tests.rs,
    PASSES, fx20); tools/ui-parity/run.py strips \L\l\O\o\K\k from live's table text (cell139-underline-strike:
    "{\L\K}" is codes only), test_compare.py OK.
  - DRW-DIM-PALETTE-FIELDS: drawing_palette.rs marks field:Prefix/Suffix/Quantity/Text above/Text below;
    drawing_ui_state.rs leaves a dimension's symmetric "±…" out of its dumped text (live
    drw-dimension-tolerance-symmetrical reads "1.57" with ±.01 on). Open: the "(in) units panel open over it",
    dp142-tol-back-none s14 (Tolerance menu None closes ours' palette), sym-abc/-negative behaviour: see r94.
  - CONFIG-FOCUS fa143: appearance.rs refilter_colour/put_colour_field + AppearanceEdit.typed: a refused key leaves the
    text before it with its selection (abc over 157 -> 157 selected; GGGGGG -> hex stays), a paste keeps its allowed
    chars; test a_colour_field_refuses_a_key_it_cannot_take (sketch_ui_tests.rs). fx21 (appearance tests, vibex8,
    ~/tmp/psui/fx21.txt, log /root/psui-scratch/fx21.log) was running at 05:12: check it first.
  - Not started: VARIABLE-STUDIO-INSERT vs-insert-twice: live reopens the Insert dialog with Variable Studio 1
    unticked (vs-insert-twice s10, vs-chain s20: 2/2), ours ticks from current_ref (variable_insert.rs:76); before
    changing InsertTarget::Studio rows to open unticked, check the row click handler doesn't insert twice.
    vi145-tab-delete: ours' tab_users covers insert_into_all, so why no modal: see r94.
  - DELETE-FACE-FILLET-TOOLTIP: live REQUESTS 12-05 05:06 filed (pointer left on the row after Type > Heal; no other
    checkbox shows one). df144-pick-twice s11: live's 2nd click on the deleted face empties the field, ours adds a
    face of the healed preview (picks against the preview): not started.
  - sp147-presel: ours' face click right after "f" selects nothing (s3): likely the stale pick the P0 fixes; see r94.
  - cf137 focus rows: need r94 output.
- r94 replay running (bg, started ~05:05, vibex9; lists ~/tmp/psui/list-q6a.txt = cell139+dp142, list-q6b.txt =
  df144, sp147-presel, vi145 x2, cf137 x5, fa143 x3): /root/psui-scratch/r94.log, vibex9 ~/tmp/psui/r63-q6a|q6b/.
  It synced before the appearance change (fa143 there = old code). Then commit per row, fx16 full libs, land.sh.
- r93 replay (fy, build of the stack minus the P0): 20/32. pl134/sl134-limits-inverted s22 STILL differ
  (transform live -45 / ours -50; live 30 / ours 10): abdf516297 doesn't give live's pose, look again. fz part's score
  in /root/psui-scratch/r93.log / vibex9 ~/tmp/psui/r63-fz/score.log.
- fa113-face-toggled/-two-faces s8 undo: ours, a graphics click doesn't change the Appearance dialog's faces at all (no
  code path), so /root/psui-scratch/apundo.patch (Undo on a faces change) is not enough: first make the click toggle
  the face in EditTarget::Faces, then Undo follows.
- Still open from r91/r92: tg166-tag-reedit / -transform-rolled-back s1 focus live "Part to add" ours "Sketch profile";
  lf115-surface-normal s7 focus none; cs105-tol-small s31 "2.621e-4 mm" vs "0.028 mm"; cfg46 x2 s11 message twice in
  live; fl91 x2 / sw93-twist-flip s27 titleState live error (sw93: Twist on a flipped path fails live, Sweep path red:
  likely evaluator, core/skasm). vp136 s18/s8: left (lead ruling).
- Lead: leave the scale-on-OK dropdown click-through as is. vp136-orientation-iso s5 EDGE: left (lead).
- Crate tests on vibex8 (~/agents/psui; keep <20 GB); a stale render build there once needed renderer.rs touched.
  fx*.sh scripts in /root/psui-scratch (fx16 = targeted + full libs, fx19 = P0 tests xN). Replays: r65.sh on vibex9.
- bo128 diffs: wall-*/pin-* s12 = SKETCH-CAP-FACE-FRAME-ORIGIN (core); cross-/sphere-sub s26 = live lagging a tab click.
