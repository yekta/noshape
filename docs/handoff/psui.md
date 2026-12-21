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

## STATE 2026-12-21 05:40 UTC
Landed tonight: 58a784dd96 + 9f3f8ea343 (dialog corner click takes the lit edge; toolbar hover rests as live),
ea542d9871 (FILLET-BOX-CLICK: box closes, click takes what is lit; ui_script rest_ms), 65f60fb3d1 (Transform handles
hover blue / held dark blue / others ghost #dee1e3, live2 hm1220-sk3r-xhov).
QUEUED 76d977a9 (worktree psui-s4, log land-s4b.log): S4 (viewport Drag::Tool no ToolDrag within 50 ms, ToolUp holds
the hover after a geometry drop) + the assembly feel test's frozen clock ticking through its drag (first queue run
failed a_long_press_selects_space_clears_and_a_drag_from_empty_space_moves_the_selection; live's
LEFT_MOUSE_DRAG_TIME_TOLERANCE is the shared viewer's rule, so it covers assemblies too). After it lands: remove psui-s4
(+ host copies); replay hovcomb354-a with rp3s.sh, compare S4 held-start / released-back.
Replays 03:2x (main 90dd3d5d19 + S4 + box-click): USER-FLOW-1 220/231 (was 198; first diff s178 Slot dblclick, recheck
on a build with skasm's view-fit centre 146c374a56). Fillet: 11/13 full match, skfillet-reach 238/238.
USER-FLOW-1: qa 05:0x on green fff2016908: 462/462, both takes match (closed; s178 gone with skasm's view fit).
USER-FLOW-2 (live2 queued e9b9a91e, seeds hm1221-userflow2--t1/t2, relay live2-c153-0750.md line 772): replay of t1
RUNNING on vibex9 since 05:28, tag uf2a (results ~/tmp/psui/uf2a/run.log; seeds copied by hand from live2's worktree
into ~/agents/psui-dbx/src/tests/ui-parity{,/live}: an rb.sh sync deletes them). psui items: q on a picked line also
turns Construction on (Escape keeps it, an empty click turns it off); the Hole row is named by its sizes
("Ø 5 mm ↧ 12 mm | ⌴Ø 9.75 mm ↧ 5 mm"); the Mirror step ticks Reapply (core owns the default path). Triage, report.
Open: sk28-fillet-four-corners s21 (live: the click falls in the value box's 10 px left margin, box unfocused,
nothing made; ours: box 1201..1410 x 549..597 at the click (1208,555); the click closes the box and selects line 2).
Live's box is 8-17 px right of ours there. GPUI tests (psui-dbx, the_dimension_box_covers_the_lines_under_it,
uncommitted, passes) show the box blocks hover and click there. In the app it does not: NOSHAPE_NAV_TRACE
(vibex9 ~/tmp/psui/nav-sk28.jsonl, build psui-dbx release 05:26) has the viewport's mouse_move at (1208,555) lighting
line 2 and its mouse_down there. The box sits in the cached underlay slice mounted after the viewport (mod.rs ~9842).
Next: is the viewport's drag stuck non-None after s15/s18 (its window capture listener feeds every move, mod
viewport.rs ~3933), or is the slice's hitbox stale? hm1219-sktools-fillet s203 (27.01 vs 26.35) not looked at.
Transform shape: live (rest-x-shaft shot) matches our constants (arrow tip ~96 px, square 20..46, rotation at ~108 px
+-22 px, scale at 45 deg); confirm with our shot on the next build (rp3s hm1220-sk3r-xhov--t1).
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

Open rows: S4 held-start / released-back (after 76d977a9);
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees (max 3, DECISIONS 949dbaaabf): psui-s4 (queued), psui-dbx (s21 investigation), psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
