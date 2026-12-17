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

## STATE 2026-12-17 21:24 UTC

FIRST after compaction:
1. QUEUED 562ce29b (worktree psui-tc; tc586 + tc583, full part-studio-ui 1289 + scene 512 green on ymini2). Check
   main by subject "psui: another sketch's circle snaps a point onto the circle itself..."; then remove psui-tc (+ host
   copies). Failed -> fix forward from psui-tc.
2. Worktree psui-it, 94ceda10e8 (rebased on e377cf381e): "psui: Trim of an Intersection line keeps the end it cut off
   as a point on the line (rr12 pi176-int-trim s72)". scene keep_used_ends/used_ends_before also take Intersection
   curves (the kept point is external, Coincident on the line, pushed into its IntersectionLink); ui_script reports
   an Intersection point as nothing (its PIERCE counts with the curve's 2). Scene 513 + filtered UI tests green.
   Full part-studio-ui lib running on ymini2: /root/psui-scratch/it-full.log (X-DONE). Green -> fetch, rebase,
   touch -c, land.sh.
3. rim592: no code change. The s44/s67/s90/s113/s136 "diffs" are capture artefacts: live recorded the two clicks as
   one action (same ti/t), so its s44 state is the post-s45 one, and ours matches at s45. Two real questions went
   to live2 in REQUESTS "psui 2026-12-17 21:10 UTC": ext6 (live TANGENT, but r 4.2111 is not the 3.6995 tangency
   radius; ours gives 3.6995, retake) and b590n8 s153 (a new sketch's Line took PARALLEL to Sketch 1's 45.3949 deg
   line, not to the 45.0 deg lines of Sketches 2-6; probe whether a wake or the first sketch decides it).
4. live2 hm1217-dragst (ec87788f, 10 cells x 2 takes): replay when it is on main. The sketch rule: a drag that starts
   on any sketch point translates the selected line rigidly by the drag's delta. Two cases: its own free end
   dragged, or another line's end dragged onto it. sk--t1 j is invalid (2 lines selected). View drags: orbit/pan
   clears the hover while held and the hover comes back at release; a box keeps it.
   live2 hm1217-escsel-{ps,sk} (Escape x2 after an orbit or sketch drag; does Ctrl+Z reselect?): ~21:50, compare.
5. Dimension reach landed as dc497d348d; qa's hm1217-flow rescore waits on a green with it. The slope sweep (REQUESTS
   "psui 2026-12-17 19:18 UTC") is rerunning in 5 parts (~1 h 45 min a lane); fit a model when it arrives.
   OPEN NOTE: Dimension tool on a slanted line: live click +1 px above (7.06 picks, ours stops ~6.5), hover only 4 px.
6. live2 nout takes (on main 3349fbeab1): replay (n with a side face -> dir (-1,0,0), target face centre slid along
   the view axis, zoom kept; 2nd n -> back; Front plane -> target 0; nothing selected -> nothing).
7. rr12 rev591-spline-* s77 (low).
qa: its harness clicked nominal points (1 px off live's 'at'); told to use atExact. Not an app bug.

Landed today: c997751f43, 96db3131b3, 369589c0ca, 7f3f0f9630 (Windows CI tests), dc497d348d (Dimension reach),
dc6bbc7ad6 (Pierce on Intersection, Vertical on a line).
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Next after these: cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material retakes, r3a/r3b, flange
s126.
