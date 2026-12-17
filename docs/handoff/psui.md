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

## STATE 2026-12-17 18:10 UTC

FIRST after compaction:
1. 8bb5e837 (P0 Windows CI, queued): when it's on main (subject "psui: in tests a sketch solves off the UI thread
   only when..."), tell qa (roster id): "Windows CI green is one of the three conditions for the cut", then remove
   worktree psui-ci (+ host copies).
2. 72faa58976 in worktree psui-dr (Dimension reach, committed, not landed): its full part-studio-ui suite ran on
   vibex9 (/root/psui-scratch/dr-full.log; X-DONE at the end). Green -> fetch, rebase, touch -c, land.sh. Red -> fix.
   Rule: the Dimension tool lights/picks a line or a circle's rim within 6 px of the pointer's spot half a pixel
   lower = 6 px above, 5 below (live2 hm1217-dimreach a, b, c1, c2, d; 10 takes, all agree; hover = click).
   The feel test the_dimension_tool_takes_the_hovered_line now expects 7.5 px below unlit.
   Pending live2 hm1217-dimslant-a/b (REQUESTS "psui 16:54": the 11-13 sketch-snaps setup, slanted line on Top from
   below, 2 zooms): 5-6 px retires the old 8 px; 8 px means a follow-up. Replay the dimreach takes once live2 lands them.
3. Then the lead's order of the rr12 divergences (rr12 = qa's 17 one-pixel takes on main 96db3131b3; states in
   /root/psui-scratch/rr12/):
   a. pi193-pierce-int-line s72/73: point + an Intersection line selected, Pierce -> live "Could not add constraint."
      and no constraint; ours adds a 3rd PIERCE. Ours treats the Intersection curve as external (scene
      constraint_applicable: Pierce = 2 picks, one external); intersection curves are in data.intersections
      (part-studio-ui, ui_script.rs ~875). Refuse Pierce onto an Intersection curve (only that: no evidence beyond).
   b. pi193-int-line-coincident s61: live PIERCE / ours PERPENDICULAR; sketch-line-on-line-mid-iv s14: live VERTICAL /
      ours PERPENDICULAR.
   c. tc583 / tc586 s37 constraint count; rim592 s44 entity circle vs line; pi176-int-trim s72 entity count 3 vs 2.
   (rev591-spline-* s77 derivative 18.153 / 18.166: a 0.015 mm sub-pixel fit-point difference, low.)
UIP-CLICK-PIXEL-TOL: closed by the lead (no tolerance): after the N recentre 13/22 clicks exact, 6 sub-pixel, 3 after
an earlier divergence.

Landed today: 0becfead51, 37d38559d5, 24f5ec2b81, 79d0f134d1, 5e0d4811c0, b22e353878, b4ffe27259, c997751f43,
96db3131b3 (N in a sketch centres on its outline; rr11 9/9), 369589c0ca (lone point stays, coincident).
REQUESTS rows open for live2: hm1217-nout-* (`n` outside a sketch after pan/zoom), hm1217-dimslant-*.
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.
Next after the rr12 items: nout check, cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material
retakes, r3a/r3b, flange s126.
