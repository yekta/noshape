# psui (Part Studio UI): current state
Updated 2026-12-07 06:15 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-87 (12-07 06:15)
LANDED (by 06:10): right-drag one-turn (navigation.rs drag_rotate) and the Add/Insert feature runner fix.
QUEUED cdee02c8 (4 commits, lead told 06:12; folds 58e2bf68 and ee6d1c5c; fix forward if it fails):
- B438 cascading errors (model-core eval.rs own_topo: a deleted feature's face counts missing, but only a PLAIN id
  (feature.0 != 0 && >>48 == 0); context ids (bit 62) and sheet metal flat ids (bit 60) resolve outside the studio's
  bodies: counting them broke the flat-view sketch tests). Loft cone Section view… (rule inferred, REQUESTS 02:40).
- feature_dialog labels: `unresolved` (creator stands) first -> "Missing Face of Open U"; `missing_entity(path, r)`
  (face, creator gone, field takes planes) -> plain "Missing Entity", not red, field ok (ce438-sketch-plane-repick s26).
- mod.rs row tooltip: a sketch with an error and missing>0 (lost its plane) has no "(Hidden)" (two-level-cascade s35).
- B439 FIELD-ESCAPE-REVERTS-INVALID: feature_dialog `good_texts` (valid text a regen didn't blame; seeded at
  ensure_input unless already blamed; updated in set_faulty); Cancel on a number box whose applied value is blamed
  (Error status), out of range or not evaluating -> set_escape_text(good) + revert_escape: value back, box blurred,
  dialog open. Test fields_feel escape_in_a_failing_box_puts_its_good_value_back (Shell thickness 0). Gap: our
  Extrude fails Depth 0 without blaming depth (Escape there still closes); live unchecked.
Mac tests: list/feedback/fields/flat 40/40, model-core lib 154, ops missing e2e 6. Full part-studio-ui lib last run
(t119) showed only the 4 failures fixed since.
r103 (before the fix-forward): 8/13 match. Fixed since: fillet-edge-repick, sketch-plane-repick, two-level-cascade.
vw388 s3 / vw391 s14: ours 95.6°/101° vs live 90.15°. Same canvas (1673x973). The runner drags 15 straight steps; the
extra is our post-release inertia (end_nav: no inertia below 20 fps, Onshape performStopRotationAnimation); live's
software-GL Chrome is likely < 20 fps so it never spins. WAITS on live's retake (REQUESTS "psui 12-07 05:22": hold
still before release; live/psui/rdrag-1207/). No code change meanwhile.
NEXT: after cdee02c8 lands, rebase the worktree and re-run r103 (rb.sh vibex9, r65 10 v438, log resp/r10x.log;
timeout 7200000), fix forward. Then ud365 s30 (live's clean retake b65ffd1a77 landed: undo emptying Sketch plane
focuses it), cl218-override-p2 (stable 4/4, a real gap). Trim vibex9 target (release/incremental) < 20 GB.
Mac rb.sh runs can wait >30 min for a slot behind skasm: always run_in_background with timeout 7200000.
Test filter gotcha: vendor/gpui-pre-macos deprecation warnings flood a "^warning|-->" grep on the Mac: use t115.sh's f().
Diff helpers: /root/psui-scratch/bin/alldiffs-h.py <ours dir> <names> (live takes from psui-handoff),
bin/lsteps.py <name> [from] [to] [ours dir]. Replays: rb.sh bash -c "$(cat /root/psui-scratch/resp/r65.sh)" r65 10 <list>
(list ~/tmp/psui/list-<list>.txt on the host; ~/tmp/psui/affected.txt must exist). Results to fetch:
scp 'vibex8:tmp/psui/r63-<list>/*.json' into a /root/psui-scratch dir.
Hosts: vibex8 psui target trimmed to 9.6 GB 00:5x (debug removed; it regrows to ~28 GB with tests: trim after each).
un414 (11 takes) = recorder gap (menu/panel not recorded), filed in live/REQUESTS.md 19:34; tt409 expand rule asked too.
Open, no rule from live: msp372 Max-dist ties, tg219-switch-purpose.
REQUESTS MSP372-CHIP-X-STEPS (15:04) for msp372 chip-x / close-x / order-swap / unit-swap.
Hosts: vibex9 7.6 GB (release only: keep it < 20 GB, rm release/incremental after replays);
replay scripts r65/r66 trap EXIT/TERM/HUP/INT (DECISIONS bb26bfe85b: stop what you start).
Older open: cl218-suppress-frame, vw391-named-view (REQUESTS 14:52), cell217-height s13, tg219-reedit-sketch-off s21,
ex220-arrow-nudge, wr212-presel s3, sv382-ctrl-toggle s15, text23-hover-select s33, text23-off-face,
fa143-r-neg s5, cs105, cfg46.
Open:
- (cause found, see NOW-60 run.py) dp142-tol-back-none s14 (P2 row DRW-DIM-PALETTE-FIELDS): ours closes the palette on clicking "Tolerance:
  Symmetrical" (996,603) after field click (809,693), mod+a, .01, Enter; live opens its list. The unit test
  the_tolerance_button_opens_its_list_after_a_tolerance_entered PASSES (it focuses tol_a in code, no real click
  into the field, no pointer path), so it doesn't reproduce. Ruled out: the palette's `at` is pinned; touched is
  set by the field click; os_dropdown_menu doesn't close palettes; commit_palette doesn't. Callers of
  close_palette: drawing_tools.rs 67 (tool chosen), 330 (Esc), ~1598 (pointer move > PALETTE_REACH_PX from at),
  ~2334 (sheet click), launcher.rs 155 (launcher_palette_left), palette.rs halo mouse_down (!touched), dropdown
  first-Escape. r96 (vibex9, ~/tmp/psui/r63-tb/, list-tb.txt) replays just this take with a backtrace eprintln in
  close_palette ("PSUI_DBG", patch /root/psui-scratch/tolback-debug.patch, NOT in the worktree now: the binary
  built 07:03 has it). Read: grep -A30 PSUI_DBG ~/tmp/psui/r63-tb/dp142-tol-back-none.json.stderr on vibex9.
  If r96 died: git apply the patch (palette.rs eprintln line only), r65 10 tb, then remove it.
- df144-escape/-undo s3: live artefact (only those two takes, recorded together 12:43, open with "Leave open";
  10 others Heal): told the lead, no change.
- fa143-r-neg s5 (live focus none right after the menu click, field 1.5 s later): timing, low.
Older: cs105, cfg46.
