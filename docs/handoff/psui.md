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

## STATE 2026-12-19 10:14 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0 (Line tool mid-chain Coincident glyph;
fillet-drag test on a test clock); vars-a 5ba2dbeb17 (an open sketch re-evaluates its dimension expressions and
re-solves on a Variable Studio TabChanged: sketch.rs reevaluate_draft_dimensions, mod.rs is_vars). qa rescores vars-a
and hovcomb-ps on the first green with them and reports.

Queued: psui-ext dea5404e: an Extend pick adds the line to the selection; an end extended into empty space leaves
nothing selected (live2 hm1219-sktools-extend3, t1 = t2; the old te151 "stays selected" unit test replaced).

In flight: psui-floor (uncommitted, viewport.rs): the fast-move prehighlight pause clamped to 50-250 ms
(PAUSED_PREHIGHLIGHT_MIN_MS, ruling DECISIONS 058d5a867a). app-core tests ok; part-studio-ui "hover feel prehighlight"
on vibex9 -> /root/psui-scratch/floor1.log (slow: hundreds of tests). Green -> commit, land, then replay hovcomb-sk
(s354, S2) with uiprgl.sh and ask qa to rescore.

Extend findings (extend3 replay with logs: /root/psui-scratch/ext3l, ours.json = our states):
- E1's preview matches live (~2 px, (68,156,205)); the "7 px" earlier was a bbox. Not a gap.
- E2/E5 "no preview into empty space" is downstream of s51: drawing E2 (70,25)->(80,25) ours adds a VERTICAL between
  E2's end and E1's end (live adds none); after E1 extends to V3 all three ends sit at x 89. That is skasm's
  inference (reported via the lead; skasm was past 200k).
- Still open: the picked line lit (ours QUERY_HOVER / SELECTION colour while picked; check live's pick shot again),
  trim span colours (live band with the core (208,176,144); ours flat (240,192,128)), fillet corner reach 7-10 px.
Other open rows: S4 held-start (check the replay's press-to-move time), S4 released-back (ours relights the endpoint),
S5 normal-view band width (needs a capture). Replays: /root/psui-scratch/sk-{trim,fillet,extend3}, hovcsk; compare
with sktcmp.py / hovcmp.py.

dimdraw left: s76 skasm's (qa rescores once green). hovcomb-ps s262 a live seed gap. emptyq5 (low):
/root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-floor (in flight), psui-ext (queued), psui-rr + psui-sk (replay-only), psui-handoff. psui-ifeel was
removed locally; hosts never had it.

Next: S7 retake check (plain click adds in a sketch), dimdraw2, parx 3-app repro, escdist-t2 s23, hm1218-qprobe,
tdel-dt-n1, nout, rr12 rev591 s77.
