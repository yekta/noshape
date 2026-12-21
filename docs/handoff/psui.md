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

## STATE 2026-12-21 00:35 UTC
Landed: USER-FLOW-1 fixes (9e2501c459 sketch shown by hand stays shown; 1c152f2620 OsSelect "OsSelect Input").
Esc/Enter after a dropdown pick checked: 25/30 selkey takes match (uf1/selkeys.txt), misses are value text/measure.
QUEUED 4c50298c (worktree psui-uf1, log /root/psui-scratch/land-s4.log) S4: viewport Drag::Tool no ToolDrag within 50 ms
(tool_press_still), sketch.rs ToolUp holds the hover after a geometry drop. After it lands: replay hovcomb354-a with
shots (rp3s.sh) and compare S4 held-start / released-back (live: held-start only the endpoint dot, released-back = base).
QUEUED 4521469f (worktree psui-sfr), SKFILLET-REACH (take hm1220-skfillet-reach t1, queued 4bf1aadcfe; scratch
/root/psui-scratch/sfr: hovcmp.py live-t1.json ours-t1.stderr = per-probe lit/unlit). Replay on 7aad403a: 192/238;
only diffs: lines lit 5-8 px out (7 probes), clicks s192 (corner lit, box open: ours nothing) and s210 (nothing lit,
ours fillets via nearest_point 10 px). Fix so far: sketch.rs in_sketch_reach treats Tool::Fillet as Select (5.5 square
outside regions); sketch_mode.rs corner_click takes only a hovered point (fallback removed); GPU test
sketch_hover_feel_tests::sketch_fillet_lights_a_line_beside_a_corner_as_select. Tests: /root/psui-scratch/t-sfr.log.
LEAD 00:4x: try "a click takes what is lit at the press; the open box doesn't swallow it" (drop corner_click's
fillet_session/dim_edit box-takes-the-click rule) if it replays sk28-fillet-four-corners (s21: nothing lit in live) and
skfillet s192 and the other box takes; live2 FILLET-BOX-CLICK queued (clicks at 0/50/150/350 ms rest) to confirm.
USER-FLOW-1 t1 on 7aad403a: 198/231 (uf1/ours2.json, .stderr; compare: copy run_dbg.py into tools/ui-parity as
run_dbg_psui.py, PAIRDIFF=1 --compare-only --out uf1/cmp2, delete after). Left: (1) Fillet in BOTTOM view s116-131
(live stays in Bottom: Shift+7 swallowed by the dropdown): edge clicks at [0,0,10] etc. (vertical edges end-on at block
corners); live adds an item per click (4), ours alternates 0/1/0/1 items; our hover there is a bottom-cap edge
(Side n x CapStart). WRONG LEAD, REVERTED: end-on upright at the corner (feel_tests::an_edge_seen_end_on_gives_way_at_its_corner, live2
ev1214-probe-ue470-bottom-corner: Bottom view + Fillet, a corner takes an edge across the screen, never the upright).
Live's 4 distinct items = which bottom edge each corner pixel gives (sub-pixel side). Open: ours s116 click on a hovered
bottom-cap edge (Side 7 x CapStart) left 0 items (error), s118 1, s120 0, s123 1: find why a click on a lit edge adds
nothing / removes the last one (GPUI test: block with a through-all hole, Bottom view, Fillet, click corners).
psui-fbv: clean, remove it (worktree remove + hosts) unless reused. (2) Shell 2.5 = bool.
(3) s178 Slot label dblclick at fixed px (1209,451): likely downstream of (1)/(2) (model differs), recheck after.
psui-sfr: after t-sfr.log is green, try dropping corner_click's box-takes-the-click rule (lead 00:4x), then build
psui-sk (sfr + fbv) and replay sk28-fillet-four-corners, hm1220-skfillet-reach t1, userflow1 t1 and the other fillet
box takes (grep -l fillet tests/ui-parity/*.json); report the counts to the lead.
SKFILLET-REACH (relay 00:0x): live lights a line to ~5 px and a corner to ~8 px along its bisector.
LEAD RULES: hand off and end the turn at 200k. For big replay triages write a script that prints only a summary
(e.g. /root/psui-scratch/stepdiff.py, run_dbg.py PAIRDIFF); never read state JSON whole.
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
