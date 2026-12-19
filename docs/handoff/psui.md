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

## STATE 2026-12-19 11:0x UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17 (open sketch
re-evaluates its dimension expressions on a Variable Studio TabChanged); extend selection 253d22c4d1 (a pick adds to the
selection, empty-space end clears it). qa rescores vars-a + hovcomb-ps on the first green with them and reports.

Queued: psui-ext a3eb4987dd (log /root/psui-scratch/land-ext2.log): Extend's picked line out of the selection highlight
(shown_extend_line), so its yellow-green `wide` band shows, not orange. Live's band shows the blue line faintly in its
core (190,200,146); ours is a flat 4 px band: follow-up (the scene has no QUERY state for curves). After it lands:
remove psui-ext (worktree + hosts).

In flight: psui-floor (UNCOMMITTED, viewport.rs + hover_matrix_tests.rs): fast-move prehighlight pause clamped to
50-250 ms (PAUSED_PREHIGHLIGHT_MIN_MS), at once while no pick was timed yet (avg < 0; the floor there broke 2 feel
tests); lit_after_walk's bound mirrors it. First run: 394 ok, 5 failed (those, now fixed); rerun
/root/psui-scratch/floor2.log: app-core 3 ok, the 5 ok; assembly-ui "hover feel" still running (task b4b8x74fr). Green
-> commit ("psui: a fast move's hover waits at least 50 ms ... DECISIONS 058d5a867a"), touch -c, land from psui-floor,
then replay hovcomb-sk (s354, S2) with uiprgl.sh once green has it; ask qa to rescore.

Extend findings (extend3, /root/psui-scratch/ext3l: ours.json + stderr):
- E1's preview matches live (~2 px, (68,156,205)). Not a gap.
- E2/E5 "no preview into empty space" is downstream of s51: drawing E2 (70,25)->(80,25) ours adds a VERTICAL between
  E2's end and E1's end (live none); after E1 extends to V3 all three ends sit at x 89. skasm's inference (told the
  lead; skasm was past 200k).
Open rows: trim span colours (live band with core (208,176,144), ours flat (240,192,128)), fillet corner reach
7-10 px, S4 held-start / released-back, S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.

Lead 11:0x: next take live2's sktools2 hover/preview rows (relay file): Split lights the whole curve, spline handles
hoverable while unselected, the Q construction toggle.
dimdraw left: s76 skasm's. hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-floor (in flight), psui-ext (queued), psui-rr + psui-sk (replay-only), psui-handoff.
Then: S7 retake check, dimdraw2, parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
