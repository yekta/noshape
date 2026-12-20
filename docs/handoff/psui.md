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

## STATE 2026-12-20 20:46 UTC
Landed: s354 (5e4014b781), sk3 batch (d8cfc880b2); psui-s354, psui-sk3 removed everywhere.
QUEUED psui-band stack (log /root/psui-scratch/land-ext3.log; fix forward from psui-band): bfc4c693 lit line bands
crisp (fs_line discards pixels whose centre is outside the 2.5 px half width, quad +1 px `side_half`, rim -0.25) + Transform
X/Y shafts (`uncovered_runs`); e7476ad31b Extend's picked band 5 px at 78 % (EXTEND_BAND_ALPHA) so the line shows in
its core (live extend3 E1-to-V3-pick). If a crate using the shader fails: fix that first. Remove psui-band once on main.
LEAD ORDER (20:3x): 1 picked-line core blend (done, queued) 2 fillet corner reach 3 trim span colours; USER-FLOW-1
diffs (live2 recording) go ahead of 3 when they arrive in the relay.
FILLET REACH (replay fil1 on vibex9, hm1219-sktools-fillet t1): our corner reach = live's at every offset (NE/E 7 px,
SW 6). Only diff: the line beside the corner lights in ours at 7-8 px off ((-7,7), (8,0)), live none; asked the lead
for a capture (Fillet line reach mid-line and at an end, and a click 7-10 px off a corner).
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

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-band (queued), psui-sk (replay-only), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
