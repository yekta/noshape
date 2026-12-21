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

## STATE 2026-12-21 17:39 UTC (handed off for compaction; lead resumes)
HOSTS NOW: vibex9 down (needs the user's reboot): app builds + replays on vibe2 through ~/bin/slot, NO timeout on the wait
(lead: a timeout only sends you to the queue's end; queue detached: `ssh vibe2 'nohup setsid bash -c "~/bin/slot bash
<script>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`, watch the .wait file); crate tests on ymini. vibe2: ~/agents/psui-uf3
(release 16:35 = psui-uf3 at 39d6414470), ~/tmp/psui/rp4.sh <tag> <display> <scenario dir> <names> (a probe from its own dir:
it needs starts.json + live/<name>.json there), rp5.sh (build + p225 probe, done). When vibex9 returns: rm -rf ~/agents/psui-uf2.
LANDED today: e43aebea15 (s68), bfd57a0fcd (Mirror live defect), 0c2274a15e + fa718db857 (fillet value box: 1.3 R in,
0.72 R out, follows radius and zoom), fd2ace2364 (run.py @file env), d4e14e86c1 (s111: offset of a default plane 150 mm),
cabc8c1258 (USER-FLOW-3 s130/s301: runner rests a tool hover live read >= 2.3 s that long), 1d0675de27 (s406-425 fillet 2/1 mm
seed in both takes; not replayed yet).
IN FLIGHT (worktree psui-uf3, NOT landed, do not land alone): 39d6414470 runner hovers an edge-on plane on its trace
(plane_alone_at -> edge_on_plane_point; UI test an_edge_on_plane_is_alone_on_its_trace passes). Probe p225 (vibe2
~/tmp/psui/p225, USER-FLOW-3 t1 steps 1-225 with it): s42 tooltip fixed, but s43 then sketches on TOP: our pick at Right's
edge-on trace (Top view, 49 px under the origin) takes Top's fill behind; live takes Right. Cause: render pick_reaching_exact
ranks equal-priority hits by coverage, Top's fill beats Right's 2 px border line (scene builder.rs ~1113, same id, pick_behind).
NEXT: make an edge-on plane's trace (its border pixels a line) win over another plane's fill under the pointer, as an edge
over a face; check the hover/feel suites' plane rows (live plane-behind-1121: a plane's outline lights over Front's face);
then land 39d6414470 with it. s222/s308/s356 (iso view, Top under Plane 1 (just above it) + Plane 2 (30 mm), all 150 mm):
our runner still takes Top's row (tooltip "Top") as plane_alone_at/visible_plane_point find Top covered; live picked Top at
(1361, 567) ~ (74, 40, 0) mm, near Top's +x edge: find why live's Top is clear there (stderr of p225 has UI-SCRIPT lines).
s309-311 focus = same cause (the row click keeps Entities focused; live's graphics click leaves none).
HANDED: s286/s326/s387 related rows = core (BodyDisplay.modified_by + per-face list, once the lead queues it; then I wire
related_features in behaviors.rs ~1790). s109 = live's own expand-edge jitter, left (lead agreed). New->Add, Split Keep tools =
core; s203 = skasm (request SKFILLET-RADIUS-WHICH-MOVES). Relay notes: live2-c153-0750.md (last sections), psui-1221-1108.md.
RULE (DECISIONS 828ea13846): one replayer per USER-FLOW take posts the step list; claim before fixing; never rerun a take to
recount (probes of a prefix in their own scenario dir are fine).
QUEUE: 1. edge-on plane pick (above) + land 39d6414470. 2. s222/s308/s356 + s309-311. 3. related_features once core lands.
4. USER-FLOW-4's look (hover, glyph, dialog) once live2 records it; its sketch side is skasm's.
CONTEXT: summary scripts only (counts, one line per finding), sed <= 25 lines, never grep the transcript; end the turn at 200k.
TEST FILTERS: GPUI test modules are part_studio::sketch::ui_tests::<name> (feel, hover_matrix, snaps, sketch_hover, list,
dialogs...). Test runs: /root/psui-scratch/t-edge.sh pattern (filter by test name only; drop cocoa deprecation lines).
Worktrees (max 3): psui-uf3, psui-handoff.
Later: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77; S4/S5 rows; hovcomb-ps s262.
