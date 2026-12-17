# psui (Part Studio UI): current state
Updated 2026-12-16 06:03 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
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

## STATE 2026-12-17 20:22 UTC

FIRST after compaction:
1. Pierce/Vertical landed as dc6bbc7ad6; psui-pi removed (+ host copies).
2. Worktree psui-tc, rebased on c492af6bf4: 6139bff69d (tc586: a circle's radius takes no snap on another sketch's
   circle round its own centre) + 22d4ca659f (tc583: "psui: another sketch's circle snaps a point onto the circle
   itself, not its start offered as a midpoint (rr12 tc583 s36)": edge_snap: a closed polyline is no straight edge;
   circle/arc polylines snap to the true curve via circle_through()). Targeted tests green (106, vibex9).
   Full part-studio-ui + scene lib running on ymini2: /root/psui-scratch/tc-full.log (X-DONE at the end).
   Green -> fetch, rebase, touch -c, land.sh both commits (lead: land these first, then rim592, then pi176).
3. Dimension reach landed as dc497d348d; qa told (20:2x): its hm1217-flow rescore is re-armed for the first green
   build with dc497d348d, and qa reports the score. live2 dimreach-old (on main 91a3e6b8f7): old 8 px retired; on a 5 deg
   slanted line click picks 7 above / 5 below and the 600 ms hover lights only at 4 px (level lines: 6 / 5, hover =
   click). Lead: keep the rule, open note (below), slope sweep requested: REQUESTS "psui 2026-12-17 19:18 UTC"
   (0/5/15/30/45 deg, both sides, click + hover, 2 takes; hypothesis: GPU pick buffer with thick lines -> staircase
   with slope; hover a thinner buffer). Fit a model when it arrives.
   OPEN NOTE: Dimension tool on a slanted line: live click +1 px above (7.06 picks, ours stops ~6.5), hover only 4 px.
4. rr12 still open, in this order: rim592 s44 (Center point circle, clicks px 1446,664 then 1434,670 near a line:
   live after s44 already has a circle c(-100.2329,-39.7903) r 3.6995 TANGENT to the line; ours has no circle; look
   at s42-s46 in /root/psui-scratch/rr12/rim592-mirror-vs-b590.json vs tests/ui-parity/live/), pi176-int-trim s72 (entities 3 vs 2); rev591-spline-* s77 low.
5. live2 nout takes (on main 3349fbeab1, 6 takes: n with a side face -> dir (-1,0,0), target face centre slid along the view
   axis, zoom kept; 2nd n -> back; Front plane -> target 0; nothing selected -> nothing): replay when on main.
qa: its harness clicked nominal points (1 px off live's 'at'); told to use atExact. Not an app bug.

Landed today: c997751f43, 96db3131b3, 369589c0ca, 7f3f0f9630 (Windows CI tests), dc497d348d (Dimension reach).
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Next after these: cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material retakes, r3a/r3b, flange
s126.
