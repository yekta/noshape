# psui (Part Studio UI): current state
Updated 2026-12-19 08:30 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-19 08:30 UTC
Landed: rows 9839647240 (interaction-feel: hovcomb sk/ps table after sketch-feel-1211, sktools table after it).
psui-isorow (NOT landed: f2a40900 failed a_square_to_the_last_segment_crossing_a_lit_model_edge, expected on-curve):
rebased, commit 89c3e633dc on top: that test expects ["perpendicular","coincident"]; a_drag_across_a_face_keeps_the_fillet_field
(CI flake, job 155625022337: left (none, 1)) waits for !animating, holds the press on vp.set_clock test clock (+60 ms),
prints the selection on failure. 5x loop on vibex9 -> /root/psui-scratch/iso3.log; green -> land.sh from psui-isorow
(same name folds the old job) -> tell qa the sha (hovcomb-ps S6) -> remove psui-isorow.

Lead 08:3x order (DECISIONS 058d5a867a):
1. qa vars-a s153-158 (user-reported): with a sketch open, a variable set to 90 in the Variable Studio, back on the
   Part Studio tab: live redraws the sketch at once (width 90); ours keeps 85 until OK. mod.rs ~633 DocEvent::TabChanged
   is_vars -> schedule_regen only; the open sketch's draft keeps its values. Re-evaluate the draft's dimension
   expressions (model-core regen/features/sketch.rs ~200: ev.eval_text(expr.text) -> set_value) with
   sketch_variables(cx) and re-solve, then refresh. Test + tell qa.
2. Fast-move hover pause floor ~50 ms (ruling: live lights 52-132 ms after rest). app-core viewport.rs
   prehighlight_delay (5 x avg pick, ours ~10-25 ms). Fixes hovcomb-sk s354 (the 3-move approach runs along L1 in iso:
   L1 lit at move 2, its glyph row placed there, the click lands on its Horizontal tile) and likely S2 (tile under the
   pointer walking up L2). Replay hovcomb-sk after; qa rescore.
3. Extend (sktools extend3): into empty space ours shows no preview and the 2nd click doesn't move the end (live: the
   preview follows the pointer's foot; extend_target supports it, so check why: maybe state after E1 differs); the
   picked line lit orange (live: unchanged); preview 2-3 px vs live 7 px. Trim span colours: live = hover band with
   the core showing (208,176,144); ours flat 5 px (240,192,128). Fillet corner reach 7-10 px: needs our per-step hover.
Other ≠ in the rows: S4 held-start (check the replay's press-to-move time first), S4 released-back (ours relights the
endpoint), S5 normal-view band width (needs a capture). Replays: /root/psui-scratch/sk-{trim,fillet,extend3},
/root/psui-scratch/hovcsk (shots + UI-SCRIPT stderr); compare with /root/psui-scratch/sktcmp.py (each shot vs the last
non-hover shot) or hovcmp.py. sktools first state diffs are skasm's (constraints).

dimdraw left: s76 skasm's (fix 7cc1f8ffd7; qa rescores dimdraw/dimdraw2 once green). hovcomb-ps 912/924 (s262 a live
seed gap, asked live2). Hover band width needs a capture. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-isorow (to land), psui-rr + psui-sk (replay-only, at main), psui-ifeel (landed: remove), psui-handoff.

Next after the three: S7 retake check (plain click adds in a sketch), dimdraw2, parx 3-app repro, escdist-t2 s23,
hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
