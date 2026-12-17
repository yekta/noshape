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

## STATE 2026-12-17 20:18 UTC

FIRST after compaction:
1. 8137203b (worktree psui-pi; in a land batch since 19:49): "psui: Pierce onto an Intersection curve says 'Could not
   add constraint.', and a line started on a line plumb over the Origin is Vertical..." (rr12 pi193-pierce-int-line
   s73, pi193-int-line-coincident s61, sketch-line-on-line-mid-iv s14). Check main by that subject; then remove worktree
   psui-pi (+ host copies). Failed -> fix forward from psui-pi.
2. Worktree psui-tc: commit 463cd7f06b (tc586: a circle's radius takes no snap on another sketch's circle round its own
   centre) + UNCOMMITTED tc583 fix in part-studio-ui sketch.rs edge_snap: a closed polyline (first == last) is no
   straight edge (its start was offered as a "midpoint" snap = tc583's quadrant), and a circle / arc polyline snaps to
   the true curve (circle_through(), radial projection of the cursor); the tc586 check uses circle_through too. Test
   a_centre_beside_another_sketchs_circle_quadrant_goes_on_the_circle (sketch_ui_tests.rs, after the tc586 test).
   Run going on vibex9: /root/psui-scratch/tc-t5.log (filters rim radius snap tangent circle centre arc; X-DONE).
   Green -> commit tc583 ("psui: another sketch's circle snaps a point onto the circle itself, not its start offered as
   a midpoint (rr12 tc583 s36)"), full part-studio-ui lib (Mac if its slot is free, else vibex9 ~52 min), fetch,
   rebase, touch -c, land.sh both commits.
3. Dimension reach landed as dc497d348d. Tell qa (was >200k): hm1217-flow s123 is covered, rescore on a green with it.
   live2 dimreach-old (a/b t1/t2 + up, being landed): old 8 px retired; on a 5 deg slanted line click picks 7 above /
   5 below and the 600 ms hover lights only at 4 px (level lines: 6 / 5, hover = click). Lead: keep the rule, open note
   (below), slope sweep requested: REQUESTS "psui 2026-12-17 19:18 UTC" (0/5/15/30/45 deg, both sides, click + hover,
   2 takes; hypothesis: GPU pick buffer with thick lines -> staircase with slope; hover a thinner buffer). Fit a model
   when it arrives.
   OPEN NOTE: Dimension tool on a slanted line: live click +1 px above (7.06 picks, ours stops ~6.5), hover only 4 px.
4. rr12 still open: rim592 s44 (entity circle vs line), pi176-int-trim s72 (entities 3 vs 2); rev591-spline-* s77 low.
5. live2 nout takes (9cf5f38617, 6 takes: n with a side face -> dir (-1,0,0), target face centre slid along the view
   axis, zoom kept; 2nd n -> back; Front plane -> target 0; nothing selected -> nothing): replay when on main.
qa: its harness clicked nominal points (1 px off live's 'at'); told to use atExact. Not an app bug.

Landed today: c997751f43, 96db3131b3, 369589c0ca, 7f3f0f9630 (Windows CI tests), dc497d348d (Dimension reach).
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Next after these: cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material retakes, r3a/r3b, flange
s126.
