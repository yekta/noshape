# psui (Part Studio UI): current state
Updated 2026-12-21 13:30 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NEWER 2026-12-21 (written 2026-12-21 21:18 UTC; wins over STATE below)
- abaa3a37 LANDED as ebff489e20. QUEUED 0b126668 (psui-uf3): a point plumb/level with the Origin is constrained to the Origin,
  not to another point lying on it (inference.rs on_origin_rank; sktools-trim s172, both live takes).
- COMMITTED on top in psui-uf3, NOT queued: Extend's preview ends in a 6 px dot of its blue, the picked end keeps an 11 px
  yellow disc (alpha 181, guessed from live's blends). Land once rp9's pixels match live2's shots:
  /root/onshape-research/live/sketch/ext-ahead/ (kept; E1 pointer (1479,491), E2 (1490,378)). Live's preview LINE is ours, 2 px.
- mx1 (ae125bb build): hovcomb354-a and extend3 = live on every state, trim differed only at s172. Matrix rows its state
  confirms: S2 (no lit tile), S5 isometric (L1 selected), Extend into empty space. Its S5 normal-view step hovers Front in both.
  Rows for pixels: Trim colours (0d8ac8c864), Extend picked (887296dcc4). S5 normal band: not covered, still open.
- rp8 on vibe2: build killed by earlyoom 21:10:47 (rustc 3.6 GB), no shots. rp9 QUEUED (~/tmp/psui/rp9.sh, .wait; -j 3, one
  retry): trim, extend3, USER-FLOW-4 t1 with a shot per step into ~/tmp/psui/rp9/<scenario>/shots/<step>.png.
- USER-FLOW-4 look diffs: live's shots kept in /root/psui-scratch/uf4/live. skasm's state list: docs/handoff/skasm.md (69/534);
  s173-s534 are masked by s162 (skasm's fix, not queued yet): take looks for s1-s172 from rp9, the rest on a build with it.
- After rp9: one edit of docs/parity/interaction-feel.md for the rows above.

## STATE 2026-12-21 19:45 UTC
HOSTS NOW: vibex9 down (lead handles psui-uf2 there): app builds + replays on vibe2 through ~/bin/slot, NO timeout on the wait
(queue detached: `ssh vibe2 'nohup setsid bash -c "~/bin/slot bash <script>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`,
watch the .wait file); crate tests on ymini. vibe2: ~/agents/psui-uf3 (src synced at ae125bb, release binary built by rp6).
LANDED: c960c5657b plane pick ranking (s43 trace over a fill, s222 Top over Plane 1's edge) + 97d5701f0d runner trace hover.
LANDED ebff489e20 (psui-uf3): runner takes a plane's list row under a dialog when live clicked in the list's column (s330-337).
p360 (USER-FLOW-3 s1-360, ~/tmp/psui/p360, dumps in /root/psui-scratch/p360r): 338/360; s43, s222, s308-311, s356 = live.
Left: s330-337 (abaa3a37), related rows s286-295/s326-328 (core). USER-FLOW-2 t1 (uf2c): 315/317, both left = tooltip below.
TOOLTIP EXPANSION CLOSED (lead 19:4x): s109 (UF3), s19/s221 (UF2) = live jitter. All 8 USER-FLOW takes, ~90 toolbar hovers
resting 1.9-2.7 s: ~80 not expanded (rests up to 2.17 s, also 2.3-2.48 s), 8 expanded at 2.04-2.10 s, not stable between takes
(UF2 s221 t1 only, s251 t2 only). Ours: 2150 ms after the show (ui.rs TOOLTIP_EXPAND_DELAY) matches the 80. Don't reopen.
States after a hover's own step never carry live's tooltip (~180 dialog hovers): recorder artefact, run.py skips them.
NEXT: mx1 (rp7.sh, ticket mx1.wait, same binary -> ~/tmp/psui/mx1): hovcomb354-a + sktools trim/extend3 t1 for the matrix's
open rows (docs/parity/interaction-feel.md ~1153-1186). They predate fixes: S5 iso bb2e0d513a, S2 aac3ead6bf, Extend pick and
empty 253d22c4d1 + 887296dcc4, Trim band 0d8ac8c864: change the doc only on what mx1 confirms (lead). Extend preview width
(1184, live "7 px" with the pointer ahead): live2 EXT-AHEAD retake (REQUESTS 19:13, after HOOKPICK) into live/sketch/ext-ahead/;
live USER-FLOW-4 s139 (pointer ON the target) = a 3 px #449ccd line, as ours. Live shots of USER-FLOW-4 sit in
/root/live2-scratch/l24/ev/shots/hm1221-userflow4--t1-s<N>.png (pruned in ~a day). USER-FLOW-4 = 5acec89209 (533 steps):
skasm replays it and posts the step list; I take the look diffs (hover, glyph, dialog).
HANDED: s286/s326/s387 related rows = core (BodyDisplay.modified_by + per-face list, once the lead queues it; then I wire
related_features in behaviors.rs ~1790). s109 = live's own expand-edge jitter, left (lead agreed). New->Add, Split Keep tools =
core; s203 = skasm (request SKFILLET-RADIUS-WHICH-MOVES). Relay notes: live2-c153-0750.md (last sections), psui-1221-1108.md.
RULE (DECISIONS 828ea13846): one replayer per USER-FLOW take posts the step list; claim before fixing; never rerun a take to
recount (probes of a prefix in their own scenario dir are fine).
QUEUE: 1. USER-FLOW-4 look diffs (skasm's list). 2. mx1 rows. 3. related_features once core lands.
CONTEXT: summary scripts only (counts, one line per finding), sed <= 25 lines, never grep the transcript; end the turn at 200k.
TEST FILTERS: GPUI test modules are part_studio::sketch::ui_tests::<name> (feel, hover_matrix, snaps, sketch_hover, list,
dialogs...). Test runs: /root/psui-scratch/t-edge.sh pattern (filter by test name only; drop cocoa deprecation lines).
Worktrees (max 3): psui-uf3, psui-handoff.
Later: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77; S4/S5 rows; hovcomb-ps s262.
