# psui (Part Studio UI): current state
Updated 2026-12-18 18:48 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 18:48 UTC
Landed today: DIM-PLACE, psui-fl, psui-svs, psui-anim, psui-thin, psui-linelit, psui-vmenu 9652e1f24e + c7a3e3db52 + 9ca7324ef6,
psui-walk 64a7f0ed10, psui-vt469 3a07e9ecf9 (VT469 closed; worktree removed). qa rescores on its own once each queued item is on a
green (its list: vt469, edit s275 + mface-menu, hovcomb-sk, dimslope2-s05; vars d/e after 8f5656d7). qa 18:3x: hm1218-edit +
thinreach-rb 1132/1150, s243 and s277 now =; edit s275 (moved face menu) waits for e1972df7.

Queued (check by subject in origin/main's log; then remove the worktree by exact name + vibex9/vibe2/ymini copies):
- psui-hovcomb a3a360a3: a new sketch's region reads as a FACE of the sketch (ui_script.rs `own` only SketchEntity). hovcomb-sk s105.
- psui-dimslope 954a0ece: Dimension tool takes a line within a 10.5 x 12.2 px box (sketch_mode dim_box_meets_segment). DIM-PICK-SLOPE5.
- psui-vmenu e1972df7: a moved face's menu names Extrude 1, no Move face row (menus.rs fn unmoved). hm1218-edit s275, mface-menu.
- psui-vars 8f5656d7: a suppressed / rolled-back Variable row has no Rename (mod.rs suppressed||rolled_back branch, `variable`);
  a new sketch's # list uses its dialog's index (scope.rs sketch_variables: e.index when the sketch isn't in the list). Test
  a_rolled_back_variable_is_not_renamed_nor_listed_above_the_bar. live2 hm1218-vars (ab5b3dba): a double-click on a rolled-back
  row only selects (already =).

In flight on vibex9 (slot queue, all mine, in this order; background tasks die with the session: check `ssh vibex9 '~/bin/slot --status'`):
1. hcs: hovcomb-ps/-sk t1 with NOSHAPE_UI_SHOTS (/root/psui-scratch/uiprs.sh) on psui-rr's build (459a4bb6d) -> vibex9
   tmp/psui/hcs-ps/, hcs-sk/ (shots/NN.png). Compare looks with /root/psui-scratch/hccmp.py <live take json> <ours json>
   <our shots dir> <live shots dir /root/live2-scratch/l24/ev/shots> (80x80 crop round the pointer, colour classes); scp what's
   needed. Cells: the "Not measured yet" S1-S7 / P1-P5 list in interaction-feel.md "Hover x selection state". Untested script:
   check its step-number mapping (our NN.png vs live's 1-based steps) first.
2. parxl: parx t1,t2,t1 at once on psui-rr's OLD build (lacks c7a3e3db52): a rough baseline only.
3. parxg: parx t1,t2,t1 at once on green f1e5316ee5 (vibex9 tmp/psui/noshape-green, /root/psui-scratch/uiprg.sh) with
   NOSHAPE_NAV_TRACE -> tmp/psui/parxg-N/nav.jsonl (mouse_move inputs + highlight changes with t_ms).

SKETCH-PARALLEL-OTHER-SKETCH-WAKE (qa 18:4x, green cfb784d3af: parx 0/2, both s161 no PARALLEL; mine alone matched 180/180):
on the walk from the Top click [1222,568] to (-55,60) [883,301] live lights IB, JFF, JFB ~230-360 ms each (step 159 hlog). Ours
wakes a line when the GPU hover (edge_seen, sketch_mode ~3478) stays on it >= EDGE_WAKE_REST 60 ms across moves (~3185), or
wake_rested_edge. With the Line tool the viewport picks on every move (pick_on_move); suspicion: under load the picks return late
or coalesce and skip the line. Read parxg's nav.jsonl: are JFF/IB hovers there, for how long? Fix candidates: a CPU reach test of
sketch_lines on each move, or keep acquiring time from the pick's request time. qa's runner (vibe2 ~/agents/qa/src run.py, 12-15)
lacks live_move_times; parx has no mt, so pacing is the app's 34 ms default either way.

BOX-WINDOW-HIDDEN-EDGES (P2): capture asked in /root/lead-scratch/relay/live2-c153-0750.md "17:2x: psui -> live2: hm1218-boxwin"
(7 windows, 2 takes); live2 started it 18:0x. hovcomb-ps s57: live 3 edges JHN, JHh (hidden, 54 px past the box), JHt; ours 2.

dimslope2-s05 s23 (3 apps): start_point_pending's 250 ms rest is load-sensitive; recheck in the next loaded replay.
Local disk 83% (18:1x): my remaining worktrees are queued lands (psui-hovcomb, -dimslope, -vmenu, -vars) + psui-rr, psui-handoff.

Next:
1. parxg trace -> fix SKETCH-PARALLEL-OTHER-SKETCH-WAKE.
2. hcs look compare -> fix differing combined-state cells (P0).
3. hm1218-boxwin when live2 delivers.
4. START-VIEW-SCALE (b) P3. Later: emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay, tdel-dt-n1 menus, nout replay,
   rr12 rev591 s77, shown-sketch line through-face look.
