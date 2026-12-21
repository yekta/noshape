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

## STATE 2026-12-21 18:29 UTC
HOSTS NOW: vibex9 down (lead handles psui-uf2 there): app builds + replays on vibe2 through ~/bin/slot, NO timeout on the wait
(queue detached: `ssh vibe2 'nohup setsid bash -c "~/bin/slot bash <script>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`,
watch the .wait file); crate tests on ymini. vibe2: ~/agents/psui-uf3 (src synced at ae125bb), ~/tmp/psui/rp6.sh = release
build + p360 probe (USER-FLOW-3 t1 steps 1-360, dir ~/tmp/psui/p360s, out ~/tmp/psui/p360), queued 18:4x behind 4 tickets.
LANDED today: e43aebea15, bfd57a0fcd, 0c2274a15e + fa718db857 (fillet value box), fd2ace2364, d4e14e86c1, cabc8c1258 (tool
hover rest 2.3 s), 1d0675de27 (fillet 2/1 mm seed).
QUEUED 203cd513 (psui-uf3, 2 commits): 39d6414470 runner hovers an edge-on plane on its trace + plane pick ranking: scene
builder `plane_measure` gives each plane (pointer distance from its rectangle, 0 inside; thickness on screen; outline to
square) through edge_distance_fn; renderer pick_reaching_exact drops a plane hit when another plane is edge-on (thickness
<= 2 px) in the square (s43: Right's trace over Top), or holds the pointer while it doesn't (s222: 1 px outside Plane 1,
inside Top -> Top; live: "planes overlapping, the nearer hovers"). Runner plane_alone_at: only an edge-on plane within 8 px
blocks the spot (was any outline within 15 px). Tests: renderer an_edge_on_planes_trace_wins_over_a_plane_fill; feel
in_the_top_view_rights_trace_wins_over_tops_fill, between_an_offset_planes_edge_and_tops_the_pointer_takes_top; feel 69,
hover_matrix 274, plane-named 79, snaps, bspline all pass on ymini.
NEXT: p360 probe result: s43 Right, s222/s308/s356 hover in the graphics (no "Top" tooltip), s309-311 focus none.
ALSO in rp6 (same ticket): USER-FLOW-2 t1 replay -> ~/tmp/psui/uf2c (lead: its last steps, 311/317 at 09:19; qa's
uflow-watch idles while vibex9 is down). Then rp7.sh (ticket 2, mx1.wait): hovcomb354-a + sktools trim/extend3 t1 on the
same binary -> ~/tmp/psui/mx1, for the matrix's open rows: S2 dimsel-line tile, S5 normal band width, S5 iso click (aac3ead6bf
may fix), Trim band colours, Extend picked / ahead / empty (docs/parity/interaction-feel.md ~1153-1186). S4 rows marked fixed
(81d9556602).
HANDED: s286/s326/s387 related rows = core (BodyDisplay.modified_by + per-face list, once the lead queues it; then I wire
related_features in behaviors.rs ~1790). s109 = live's own expand-edge jitter, left (lead agreed). New->Add, Split Keep tools =
core; s203 = skasm (request SKFILLET-RADIUS-WHICH-MOVES). Relay notes: live2-c153-0750.md (last sections), psui-1221-1108.md.
RULE (DECISIONS 828ea13846): one replayer per USER-FLOW take posts the step list; claim before fixing; never rerun a take to
recount (probes of a prefix in their own scenario dir are fine).
QUEUE: 1. land 203cd513 + p360/uf2c/mx1 results (above). 2. related_features once core lands.
3. USER-FLOW-4's look (hover, glyph, dialog) once live2 records it; its sketch side is skasm's.
CONTEXT: summary scripts only (counts, one line per finding), sed <= 25 lines, never grep the transcript; end the turn at 200k.
TEST FILTERS: GPUI test modules are part_studio::sketch::ui_tests::<name> (feel, hover_matrix, snaps, sketch_hover, list,
dialogs...). Test runs: /root/psui-scratch/t-edge.sh pattern (filter by test name only; drop cocoa deprecation lines).
Worktrees (max 3): psui-uf3, psui-handoff.
Later: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77; S4/S5 rows; hovcomb-ps s262.
