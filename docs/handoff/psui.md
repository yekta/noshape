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

## STATE 2026-12-21 09:19 UTC
USER-FLOW-2 t1 (replay uf2c on vibex9, psui-uf2 release = main + 036008107d + s68): 311/317 (qa 221 on 05ceaf5c1f; skasm's
ef2639c8 -> 299). s68 / s279 / s306 pass. The 4 error states were s287-290 (lead's Mirror ruling): QUEUED from psui-uf2
as live_defects in both takes (compare-only on uf2c: 315/317; the 2 left = "Create new sketch" tooltip, s19 live race).
NEXT (lead 09:2x): hm1219-sktools-fillet s203.
- LANDED 036008107d: list row tooltip hidden by a press while shown; Value cell tooltip; sketch dimension variables in
  used_variables; Enter on the cell completion keeps the cell.
- QUEUED from psui-uf2: s68 - the expanded constraint buttons now ui_script::wrap("tool:<label>") (the replay's hover
  couldn't find them; the toolbar itself was right at 1919).
- QUEUED from psui-dbx (land.sh was in clippy precheck 09:4x; check `git log origin/main`): fillet value box = live2 skfillet-box-corners (live/sketch/skfillet-box-corners.json, takes
  hm1221-skfillet-boxcorners--t1/t2). Live: bare 100x26 field 20 px into a 150x26 wrapper (no 209 box / 229x57 margin).
  Centre = corner + 24 px in along the sketch-x edge + 14 px out along y (plane, wpp) + (-33.5,-7) screen px; fits all 8
  corners within 3 px. DimEdit.compact (fillet only); wrapper sides left/right of the field leave the box. My old
  "rotate with the arc end" rule was wrong. Unknown: whether 24/14 scale with R or zoom (one R, one zoom captured).
Build note: vibex9 app builds via `rb.sh bash -c '~/bin/slot cargo build --release -p noshape'` (unslotted = OOM kill).
CONTEXT (lead 12-21 07:3x: 355k, 2 h after compacting to 23k): what filled it was transcript greps of the
.jsonl (hundreds of lines), sed dumps of 40-130 code lines, python prints of 20-step state tables and cut -c1-900 test
tails. Next session: summary scripts only (counts, one line per finding), sed <= 25 lines, never grep the transcript.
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
