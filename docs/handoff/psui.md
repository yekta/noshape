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

## STATE 2026-12-21 02:25 UTC
Landed: 9e2501c459, 1c152f2620 (USER-FLOW-1 s108/s105); 6ae16d2966 SKFILLET-REACH (fillet lights a line as Select; a click
with nothing lit fillets nothing).
QUEUED 4c50298c (worktree psui-uf1, log /root/psui-scratch/land-s4.log) S4: viewport Drag::Tool no ToolDrag within 50 ms
(tool_press_still), sketch.rs ToolUp holds the hover after a geometry drop. After it lands: replay hovcomb354-a with
shots (rp3s.sh) and compare S4 held-start / released-back (live: held-start only the endpoint dot, released-back = base).
QUEUED da46cc7e (worktree psui-fbv, log land-fbv.log): (1) mod.rs dialog Click applies edge_for_refused_corner (now
pub(super)) like rehover and skips the Origin rule when it does (USER-FLOW-1 s116: corner on the Origin went to the
Origin, Fillet refused it; s118 the raw pick was the previous edge, toggled it out); test
feel::fillet_clicks_on_three_corners_in_bottom_view_add_the_lit_edges. (2) run.py hover_rests_as_live: a toolbar hover
live read >= 2.7 s after its last move (t - mt[-1]) rests min(rest, 3 s) (USER-FLOW-1 s2: live's tooltip expanded at
13 s; its ~2.0 s reads at s78-s191 are not expanded; ours expands 2.15 s after first show).
QUEUED 4f3a7a16 (worktree psui-sfr, log land-sfr2.log): FILLET-BOX-CLICK (live2 hm1221-skfillet-boxclick, on main
5cfd453996): corner_click no longer lets the session's first box swallow the click (box closes, the click takes what is
lit); tests updated (sketch_ui a_corner_clicked_with_a_fillets_box_open_is_picked, scene fillet_vertex_then_own_radius);
ui_script click option rest_ms (press that long after the move, no settle wait).
Build build-sk7 (psui-sk = main 90dd3d5d19 + S4 + sfr + fbv + box-click, WITHOUT rest_ms; log build-sk7.log) for replays:
sk28-fillet-four-corners hm1220-skfillet-reach--t1 sk28-fillet-value-box sk28-fillet-corner-typed-drag
ev1214-sketch-fillet-two-corners-then-enter ev1214-sketch-fillet-corner-typed-2 ev1214-sketch-fillet-enter-then-type-3
hm1219-sktools-fillet--t1 sk37-fillet-free-rect-then-drag sk37-fillet-then-width-edit sk28-chamfer-value-box
ev1214-sketch-fillet-corner-hover-then-click hm1220-userflow1--t1 (was 198/231; skfillet t1 was 192/238). Report counts
to the lead. Then a build with rest_ms for hm1221-skfillet-boxclick--t1/t2.
USER-FLOW-1 left after these: camera target drift from s100 (skasm VIEW-FIT-CENTRE 67bdba2b8e, app-core
animate_to_rotation_fit; also behind s178 Slot dblclick: recheck after it lands); Shell 2.5 = bool (88d56b8248 on main).
qa (01:5x, green 045ec804ae): 396/462 states, s105/s108 match.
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

Open rows: S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-uf1 (queued + local S4 commit), psui-sk (replay-only, at 7aad403a), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
