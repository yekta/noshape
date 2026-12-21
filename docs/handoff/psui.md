# psui (Part Studio UI): current state
Updated 2026-12-20 12:20 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-21 06:28 UTC
USER-FLOW-2 t1 with live2's seed (fb266546b7; replay uf2b on the psui-dbx release binary, main fff2016908): 221/317
(was 85). Lead has the count. Left:
- skasm (lead: s85 first): s85 fillet R5->R3 moves the wrong line (-> s100 measure, s205 Chamfer FACE/EDGE: live's rim at
  z 12.05, ours 10.05), s52 HORIZONTAL vs PERPENDICULAR. No action: s19/s221 live tooltip race, s287 Mirror titleState
  (ruled), s291 (run.py maps a checkbox's "on" to null; firstdiff.py doesn't).
- MINE, in worktree psui-uf2 (uncommitted, tests running /root/psui-scratch/t-uf2.sh -> t-uf2.log):
  (a) tooltips: ui.rs OnPress {Hide, Keep, ShowLater}: list rows hide a SHOWN tip on press, one not shown yet still
      shows (live: 53/53 row clicks with a tip showing -> none; wf23 s11 click-before-show kept). s279 (a field's tip after
      a dropdown pick, the field moved under the still pointer) is NOT explained yet: the os_select list occludes; test
      dialogs::a_pick_or_a_row_click_leaves_no_tooltip covers it (pick loop finds the row, params.enum_).
  (b) s306 var Value cell: tooltip = the text as typed, always (live 11/11 Value hovers; Name none) - config_panel.rs.
  (c) s306+ related rows: model-core interaction.rs used_variables walks a sketch's dimension_exprs (Sketch 1 lit by
      #depth; also feature_dependencies) + test in feature_filter_commands.
  (d) s311 Enter with the cell autocomplete open on an entry the text already has: ends the edit, cell selected
      (accept_cell_completion).
  (e) s68: our sketch toolbar hides Horizontal at this width (live x 1144; s69's click only by the driver's fallback).
      behaviours.md:105 - live collapses each category to its first tool + caret when narrow.
sk28-fillet-four-corners s21 - NO paint/layout bug: replay shots are the whole 1920x1080 screen, the app window at screen
(242,90); my probe clicked screen coords as window ones. The real diff: a new fillet's box opened at a fixed plane
offset (up-left); live turns it with the corner (bottom-left: right/below, its margin takes the (40,0) click, live hover
empty). Fix fillet_box_at = arc end + (47 tangent + 24 out) px, COMMITTED in psui-dbx d0f275db96 (+ box-covers GPUI test,
scene test both corners; 24 scene fillet tests pass; zz probe removed). LAND ONLY after live2's capture
SKFILLET-BOX-CORNERS (REQUESTS.md 06:03: 4 corners, Normal-to + iso) confirms top-left / bottom-right (lead). Before
land: run the ui test the_dimension_box_covers_the_lines_under_it + sketch_mode fillet tests.
LEAD RULES: hand off and end the turn at 200k. For big replay triages write a script that prints only a summary
(e.g. /root/psui-scratch/stepdiff.py, run_dbg.py PAIRDIFF); never read state JSON whole.
SKFILLET-REACH (relay 00:0x): live lights a line to ~5 px and a corner to ~8 px along its bisector.
ROUND-VALUE (live2 19:3x): ours already drops trailing zeros (format_quantity, previews + labels, mm + inch).
sk3 shot items closed: arc3 mark + ellipse dot (247dc55246), label colour (same ink, thinner glyphs only), conic
tool-on dot (replay artefact: same-position mousemove), cparc fixed value (= sk3 frozen R), label gap (sk3).
TEST FILTERS: GPUI test modules are mounted as part_studio::sketch::ui_tests::<name>: feel, hover_matrix, snaps,
measure_matrix, sketch_glyph, sketch_hover, sketchtools, list, dialogs... Pipe through `bash ~/noshape-host/tfilt.sh`.
CONTEXT (lead 19:00: 335k): print only numbers or one-line verdicts from replay JSON, diffs and test lists.
SCORE LINE window box (lead 07:0x): first click on a selected item after a +-30 px window box (or a glyph drag) keeps
it; an empty click clears. Expected misses: boxhist n0 t1/t2, n1 t1/t2, n2 t1, p7 t2 (step 171 is 4/10 in live).
Replays: run directly on vibex9 over ssh: /root/psui-scratch/rp3.sh (states + dumps) and rp3s.sh (+ a shot per step),
copied to vibex9 ~/tmp/psui: `ssh vibex9 'cd ~/tmp/psui && (bash rp3s.sh <tag> <display 393-395> <seeds...> > x.out 2>&1 &)'`;
results in ~/tmp/psui/<tag>/run.log, dumps <seed>.json.stderr. Build: psui-sk (branch psui-sk = main + queued commits +
uncommitted copies), `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c 'cargo build -q -j 4 --release -p noshape'` (~35-50 min
at load 50). Never rebuild while replays use the binary.
live2 09:0x hover: a point lights and wakes on any pointer event on it (no rest); woken stays at 66-140 px: compare with our
POINT_AT_START_REST 250 ms / START_WOKE_KEEP_PX 67. ZOOM-REACH: ours fixed px; point reach circle is skasm's.
Compare tools: sktcmp.py <seed> <live shots> <our shots> [filter]; amap.py <shot> x0 y0 x1 y1 [step] (crops ours to live
coords); rows.py, fitc.py, stepctx.py <scenario> <live> <ours> <step>. Live DOM probes /root/live2-scratch/l24/rt/out/.
Other: ellipse pointer dot after a commit; transform enter-15 after the box. use s70, transform3 s51, chaincorner, wakefirst
are skasm's. s842 (pointpick) an expected miss.

Open rows: S4 held-start / released-back replay (hovcomb354-a rp3s);
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees (max 3, DECISIONS 949dbaaabf): psui-dbx (fillet box fix, committed, held), psui-uf2 (USER-FLOW-2 items), psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
