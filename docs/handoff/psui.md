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

## STATE 2026-12-20 12:20 UTC
Landed 12-20: glyph-drag click 016d3f45a6, XF-BOX 198fd34a29, window-box click 4c1d49e1db, rho cbb70e6229, arc3 5ac1a93cfe.
Queued: psui-int cb6be552 (Intersection lights faces, never a model edge or vertex: `pick_kinds` in sketch mode; test
intersection_picks_faces_not_edges; + the 10 hm1220-fdf-fil seeds get live's remembered Fillet radius).
Uncommitted in psui-int (on top of cb6be552): sketch.rs `sketch_hover_pick`, with Intersection the pick skips the sketch's
own curves and regions (intersect s54: 3 px off the line s47 made, live takes the front face again, a second copy). Replay
hm1219-sktools3-intersect--t1 on the psui-sk build (vibex9, built with it) first; then commit + land.sh from psui-int.
DONE (lead 10:4x items): BLUE-FRAME already ours (`place_frame`: 0.7 x canvas height, 16:9, at opening zoom, round the plane
origin): bfsize a/b/d/o0/top match (c1280 only a start-tooltip artefact). The sktools3 "missing frame" is the takes'
synthetic setup (live first draws it at the first commit there). FEATURE-DIALOG-FEEL: all 11 hm1220-fdf takes match (Fillet
needs the seed's "remembered"; ours remembers on OK across sessions already: feature_settings.json, test at
sketch_ui_tests "a cancelled dialog isn't remembered"). Previews instant.
sktools3 state replays (12:0x, build 11:48): arc3, circ3, conic, crect, arect, ellipse, transform match; cparc s109
constraints 2 vs 3 and use s70 entities are skasm's; intersect see above.
sktools3 SHOTS (next): /root/psui-scratch/sk3cmp2-keep.txt (new shots /root/psui-scratch/sk3s2/shots-<seed>/NN.png); 65
rows where ours changes differently (python flag script: |count diff|>150 and >1.5x, or bbox >12 px apart, frame rows
excluded). First look: arc3 ptr-mid-up (shot 63): the arc pixel-identical; live's value label sits ON the chord's middle
(live px y 514-523, x ~1144-1192), ours above the arc's top (y 454-460). Same pattern likely in ptr-mid-down/up2, ptr2-*,
click2-mid; check arect/cparc/crect ptr-* labels next, then conic typed-0.7, use hov-edge-midpt (skasm's), intersect clicks.
Lead asks: when live2's EDGE-PIXEL-PICK comes, check the Intersect fix against it.
SCORE LINE window box (lead 07:0x): first click on a selected item after a +-30 px window box (or a glyph drag) keeps
it; an empty click clears. Expected misses: boxhist n0 t1/t2, n1 t1/t2, n2 t1, p7 t2 (step 171 is 4/10 in live).
Replays: run directly on vibex9 over ssh: /root/psui-scratch/rp3.sh (states + dumps) and rp3s.sh (+ a shot per step),
copied to vibex9 ~/tmp/psui: `ssh vibex9 'cd ~/tmp/psui && (bash rp3s.sh <tag> <display 393-395> <seeds...> > x.out 2>&1 &)'`;
results in ~/tmp/psui/<tag>/run.log, dumps <seed>.json.stderr. Build: psui-sk (branch psui-sk at live2's queue ref + copied
psui-int files), `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c 'cargo build -q -j 4 --release -p noshape'` (~35-50 min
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
Worktrees: psui-int (queued cb6be552 + uncommitted sketch.rs), psui-sk (replay-only), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
