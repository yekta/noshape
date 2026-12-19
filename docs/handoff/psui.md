# psui (Part Studio UI): current state
Updated 2026-12-19 04:10 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-19 07:05 UTC
Landed: dimdraw fix 3e5c5673b4 (qa has the sha; verify replay on it matches live: lit as hover when hovered/selected/in
its box, unlit after Enter). transp a/b/c and vars-c/d/e all match on green (qa). psui-dimlit removed everywhere.
QUEUED f2a40900 (worktree psui-isorow): the Line tool mid-chain shows the Coincident glyph over a line and a bare
midpoint bar at a midpoint (was the #A4B2BA on-curve badge; live2 hm1218-hovcomb-ps S6, 3 takes); test
an_isometric_lines_glyph_row_leaves_the_pointer_on_the_line. Lands -> tell qa; remove psui-isorow.

hovcomb (all 12 "Not measured yet" rows have takes on main: hovcomb-sk t1-t3 = S1-S5, S7; hovcomb-ps t1-t3 = P1-P5, S6;
live2 relay 04:10): write the rows into docs/parity/interaction-feel.md (replace the stale "Not measured yet" paragraph
after the sketch-feel-1211 table), then fix differing cells.
- Compare: `python3 /root/psui-scratch/hovcmp.py <seed> /root/live2-scratch/l24/ev/shots <our shots|-> [filter]` (each
  named shot vs its stage's -base shot; ours mapped +(242,90)). One scenario per replay out dir (shots are per step and
  overwrite). Replay on green: /root/psui-scratch/uiprgl.sh (green copy ~/tmp/psui/noshape-green, NOSHAPE_UIP_LOGS=1).
- ps t1 (ours on 3e5c5673b4, 304/308): P1, P2, P3, P5 match; P4 hovered transparent face ≈ (outline #FFC685 both);
  S6 fixed by f2a40900; s262 is a seed gap (live's Make transparent dialog closes with no step: asked live2 in the relay,
  psui 06:18 section, with a snap-glyph-by-tool request). Our view cube never shows in replay shots (live's turns while
  orbiting): unchecked.
- sk t1: qa's first diff s354 (hovcomb-sk on abceeae0e0, 1083/1137): S5 iso view, click L1 at (25,10,0) selects nothing
  (live: L1). Ours: a yellow glyph tile sits on L1 under the pointer and takes the click (#FAB601 after). A straight hover
  places the row 39 px off (test passes), so likely another line's lingering row from the 3-move approach. Replay with
  UI-SCRIPT logs running -> ~/tmp/psui/hovcsk (log /root/psui-scratch/hovcsk-rp.log); then the sk rows.
- S7: live2 retake 5b5f6ddd (hm1219-s7sel/s7stuck): L3 lights 52-132 ms after rest, selection kept; the dark L3 is a
  live hover failure (not a target). Plain click adds in a sketch (D): check ours.

dimdraw left: t1 first diff s76 is skasm's (circle tangent to a line's extension; skasm has it). Sketch-line hover band:
live 4 rows at a half-pixel line (#F9C68B edge, 2 core, edge), ours 6 (AA 5 px); an older live capture had 5 at a pixel
centre: live's band seems un-antialiased; needs a capture at known offsets before changing the general look.
dimdraw2 (circle/arc length) when it lands. lin-pp hovered: ours lights points, live none.

Other: qa emptyq5 first diffs (48, low priority): /root/qa-scratch/suites/emptyq5-psui.txt; mostly core's (dialog
titleState, regen messages): sort by owner first.
Worktrees: psui-isorow (queued), psui-rr (replay-only), psui-handoff.

Lead 07:1x: live2's hm1219-sktools (queued 102d9e5a) is in the relay file: psui takes the hover/preview rows (trim
segment lighting, fillet corner reach 7-10 px, extend preview) once it is on main.

Next:
1. hovcsk replay -> s354 cause + fix; sk rows; write all hovcomb rows into interaction-feel.md; tell qa per fix.
2. f2a40900 lands -> qa; remove psui-isorow. S7 retake check. live2's answers (relay).
3. sktools hover/preview rows (trim segment lit, fillet corner reach 7-10 px, extend preview).
4. Hover band width (after a capture). dimdraw2. parx 3-app repro. emptyq5 triage. Later: escdist-t2 s23, hm1218-qprobe,
   tdel-dt-n1, nout, rr12 rev591 s77.
