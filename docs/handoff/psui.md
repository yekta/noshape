# psui (Part Studio UI): current state
Updated 2026-12-18 15:0x UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-18 17:07 UTC
Landed today: DIM-PLACE a4011b6f, psui-fl, psui-svs 309d6b4d, psui-anim f540e58941, psui-thin 3e386d81c4, psui-linelit cb88c3cd1a,
psui-vmenu 9652e1f24e (moved corner names its maker) + c7a3e3db52 (line rest wake) + 9ca7324ef6 (edge/vertex menu: earliest face's
feature, a fillet's/chamfer's on one), psui-walk 64a7f0ed10 (replays at the take's `mt` move times, else 34 ms). qa is rescoring
parx t1/t2 and hm1218-edit / thinreach-rb t1/t2 on green ea7295ab92 (qa-uis-zzzzzzzparx, -zzzzzzmenu); scores come to psui.

Queued / landing (check by subject in origin/main's log; then tell qa to rescore its logged list, remove the worktrees by exact
name + vibex9/vibe2/ymini copies):
- psui-vt469 189c96ca "a Variable table row's users stay lit through keys pressed with the pointer still on it": config_panel row
  .hover_listener_mode(InputModalityIndependent) (gpui drops on_hover on a keystroke otherwise). Test
  a_filtered_variables_users_stay_lit_through_escape. Closes VT469-FILTER-ESCAPE-LIT.
- psui-hovcomb a3a360a3 "a new sketch's selected region reads as a FACE of the sketch": ui_script.rs `own` (no owner) only for
  SketchEntity; every region falls back to the dialog's name (imprinted check stays before the text-letter one). hovcomb-sk s105.
- psui-dimslope (land.sh running, log land-dslope.log) "the Dimension tool takes a line in a 10.5 x 12.2 px box": sketch_mode
  dim_box_meets_segment (centre = pick_pixel_centre + (0.5, -0.19), half 5.24 x 6.09), used in sketch.rs in_sketch_reach for
  Dimension + Line. Fits all 320 dimslope2 probe clicks (/root/psui-scratch/dimfit.py); no square fits. feel test
  the_dimension_tool_takes_the_hovered_line: outside probe 7.5 -> 8.5 px (7.5 there is 6.3 px in live's probe terms, undecided).
  Closes DIM-PICK-SLOPE5.
- psui-vmenu df154afb35 (log land-vmenu3.log) "a moved face's menu names the feature that made the face, not Move face": menus.rs
  fn unmoved (Move face Offset faces as the face they were) for faces and in made_by. live2 hm1218-mface-menu t1/t2 (94c56a72c4).

Open from the g45hc replay (hovcomb sk/ps t1-3, dimslope2-s05 t1/t2 on 459a4bb6d):
- hovcomb-ps s57 (t1-3): a left-to-right box (908,338)-(1199,502) over the 40x30x10 block in iso: live 3 edges (selraw first mesh
  pair: JHN (0,30,10)-(0,30,0), JHh (0,30,0)-(40,30,0), JHt (0,30,10)-(0,0,10)), ours 2. JHh projects 54 px past the box's right
  side and is hidden; (0,0,0)-(0,30,0), mostly inside, isn't taken. Live picks from its pick buffer (pickManyInRectInternal,
  back faces on): the rule isn't screen projection. Ticket BOX-WINDOW-HIDDEN-EDGES; needs a live2 capture of which hidden edges a window takes.
- dimslope2-s05 s23 (3 apps on the host): ours aligned line 2's start with line 1's end (two extra HORIZONTAL); alone on vibex9
  (g46ds) it matched. Load: start_point_pending's 250 ms rest (sketch_mode ~3150) after `l` with the pointer on line 1's end.
  Recheck under psui-walk's pacing in the next replay.

Coordinate with skasm on sketch.rs ~2365 (origin_over_part / sketch_measure_key, rp97 s325/s339): no overlap with mine.
Local disk 83% (17:0x): my old scratch dirs removed; my worktrees go as their lands finish.

Next:
1. hovcomb-ps box rule (above): ask live2 for a capture.
2. START-VIEW-SCALE (b) P3 (harness: doc-new/dxf-fix-file/imp377 replays start from the take's camera).
- Later: emptyq3/4 psui rows, escdist-t2 s23, hm1218-qprobe replay, tdel-dt-n1 menus, nout replay, rr12 rev591 s77,
  shown-sketch line through-face look.
