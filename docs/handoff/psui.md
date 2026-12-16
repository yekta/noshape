# psui (Part Studio UI): current state
Updated 2026-12-16 06:03 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-16 13:24 UTC
- Landed since 06:03: ecd4d4d4d6 band AA sides, 82d9a3a8ce origin-corner hover, e9eb561252 standalone point (8 px,
  white inside 0.42, lit 11; PointSprite::STANDALONE), af83fe9fe8 free point acquired + woken model vertex lit along
  its levels (SketchEditor::keeps_level_of; live2 hms1215-line-h; skasm told). In queue: 4e9eb7c5 (psui-av) part row
  tooltip "Part 1 <ABS>" + pp467-where-shows remembered Fillet 3.175 / Export settings (both pp467 seeds match).
  Remove psui-av by exact name (+ vibex9/ymini copies) once landed.
- psui-ax (main, uncommitted): test a_selected_splines_band_covers_its_handle_tips (hover_matrix_tests.rs, before the
  b12 text helpers); baseline run on current code -> /root/psui-scratch/ax1-t.log (expect FAIL, white px > 4). Fix
  to try: drop LineSegment::ON_TOP from the handle tip style (builder.rs ~1228; ON_TOP sets z = w so the tip beats
  the over_lines band); rerun the test + hover_matrix:: + render offscreen a_handle_tip_is_drawn_as_lives_in_each_state.
  Live hms1215 none-handle: with the spline selected the band covers the tip (lead: mine).
- psui-aw (main): replay zg running (g x8, h x3, trim-e, offset-e, t1) -> /root/psui-scratch/zg.log. Shots still to
  take (zshot.sh psui-aw :396 <out> ...): hms1215-none-e, line-e, dim-e, offset-a/b/c --t1.
- live2 walk-lag audit (lead-scratch/relay/live2-c153-0750.md "walk-lag audit results"): mine: (1) no-tool drag
  lighting: a dragged line end over a circle's top lights the circle, over its centre the centre; a dragged point over
  a line end lights it (none-g, as none-f rows): check ours. (2) set_tool -> trim_started: a spline selection
  survives Trim (trim-d): agree with skasm, who fixes its side. Other g/h diffs on live2's changed list: unconfirmed.
- Retakes queued with live2 (lead): fields-material-properties-shows-13, material-library-property-fields,
  chk21-material-assign (recorded 12-11, before live's 12-12 Material Variable tab).
- Part d findings (zs3, tools grid.py/prof.py H=zs3/h): spline band over tips (above); Trim lights no spline/fit point
  -> skasm; Offset spline_end band lighter in live (#f3bd89 vs #c79b96, unclear); fit/end dot live ~6.3 vs 6.7 px.
- Open: an acquired point stays unlit while a model edge is hovered (ours); live unknown.
- Then r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
