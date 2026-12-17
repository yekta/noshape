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

## STATE 2026-12-17 23:21 UTC

FIRST after compaction (lead order ~23:15):
1. rr13 (escsel only matters; qa scored the dragst cells 9/10, cell i fixed by skasm fc4b3acf): replay tree psui-rr =
   origin/main afd3f420b4 + cherry-picked a30dc2ef (live2 escsel takes; never push psui-rr). App built on vibex9
   22:43; the slot ticket waits behind qa's emptyq3 shards. Results ~/tmp/psui/rr13-{0,1,2} on vibex9, log
   /root/psui-scratch/rr13.log. Check: Escape x2 with no tool keeps the selection and preselection after an orbit,
   pan, box or sketch drag, and Ctrl+Z keeps the selection (live: always kept). Ours has tests for a plain selection
   (feel_tests.rs:1939, sketch_box_feel_tests.rs:118). Send the lead the matching count.
2. tdel-dt-n1 menu (skasm rp86): worktree psui-tm, UNCOMMITTED. In sketch.rs, a text face's menu (text_plane) now
   has "Curve/surface analysis…" right before "Section view…" (live hm1217-tdel-dt-n1 s40, a DOM read today; the
   right-click is in the D's counter, >5 px from any outline). The text23-edit-rclick s22 "no analysis" came from a
   screenshot and is superseded. Tests: a_text_right_clicked_inside_a_letter_has_edit_text and
   a_text_right_clicked_on_a_letters_outline_has_curve_analysis updated. Filtered run (text menu) on ymini2:
   /root/psui-scratch/tm-t1.log. Green -> commit "psui: a sketch text's menu has Curve/surface analysis… before
   Section view… (live2 hm1217-tdel-dt-n1 s40)", full part-studio-ui lib, land. Live menus b/c/d of that take (an
   outline: analysis, Align view with vertical axis; d: Copy/Transform) are not checked against ours yet.
3. Then the oldest psui items in qa's emptyq3 results.
4. rim592 is with live2 (REQUESTS "psui 2026-12-17 21:10 UTC": ext6 retake; s153 cross-sketch PARALLEL probe).
   Landed 23:0x: 562ce29b (tc586+tc583), 5b1b9453 (pi176 trim); worktrees removed.
5. Dimension reach: qa confirmed hm1217-flow s123 matches (246 -> 564 of 598; next diff s129 is skasm SKETCH-DIM-CONCENTRIC). qa confirmed the Windows CI fix (run 50160580698 all green). The slope sweep (REQUESTS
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
