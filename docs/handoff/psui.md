# psui (Part Studio UI): current state
Updated 2026-12-15 04:44 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-16 03:51 UTC
- Landed (worktrees + host copies removed): ag, ah, ai, aj, ak, al, am, an.
- In the land queue: psui-ap 906c693b (/root/projects/noshape-wt/psui-ap): the Material panel's density, strength and
  picker rows follow Workspace units › Density and Pressure (live2 pp467-probe-material-units/-units2: "(psi)", "(MPa)",
  "(kg/m³)", at most 3 decimals, display decimals ignored; picker "1.052e+3 g/L", plain 3, "g/ml" lowercase).
  ops: document_set_units other_units {"Pressure": "Pascal"}, document_info units.other; ui_parity build_start sets
  Pressure Pascal (live's start template is Pascal again; every take up to 12-11 read Pa). Fix forward on a failure.
- After ap lands: replay fields-material-properties-shows-13, material-library-property-fields, chk21-material-assign,
  pp467-material-where (re-recorded on Pa, a498c538), pp467-where-shows (Override, 3041f961). zo on old main: 5/7, the
  2 diffs were those two live re-records.
- Sketch hover matrix (seeds hms1215-<none|line|dim|trim|offset>-<a|b|c>--t1/t2 on main; live rows in
  /root/onshape-research/live/skasm/sketch-hover-matrix-1215/index.md; live2 kit /root/live2-scratch/l24/c256):
  - State replay zp (main 4b19ee61f9): none-a, none-b, line-a match; none-c s36 live infers TANGENT for a circle whose
    rim click is on a model edge's extension (sent to skasm, theirs); line-b/line-c infra failures (rerun).
  - Look: zs1 (b6ajat73o, /root/psui-scratch/zshot.sh = zrep3 with NOSHAPE_UI_SHOTS per seed via uipshot.sh) of
    none+line a-c t1 on psui-ao (main e64743a054) waits on vibex9's slot (load 42, qa suite). Then zs2 dim/trim/offset.
    Compare: `hybrid.py <live json> <out>/shots/<seed> <h.json>` (live take with our shots), then
    `python3 /root/live2-scratch/l24/c256/table.py <dir> <h.json…>`, then `rowcmp.py <live index.md> <dir>/index.md`.
  - Rows to check (live2): Line: hovered line/arc #e1b696 glow #f7cb9a 11 px (no tool 5 px); line end #ae879d halo
    #eab79a 17 px; point #f6cfaa; woken point keeps hover look + dashed alignment line #f7efd5 (model vertex none).
    No tool: selected #e19f36, selected+hovered = selected; selected+hovered model edge #f3c086. Dimension: curves
    #e1b696 5 px; line end #ae879d halo #daae9a 11; arc centre #e5b28c/#f6c18b 12; circle centre #e7b38c/#fbc489 11;
    point #f6cfaa/#f3c095 11; model edge #fdc685 9, vertex #fdcd96 9; a prior selection is cleared. Trim: arc #dcbd95
    5; circle #fec685 glow 11; line end glow #f7c489 11 around the end only; lone line middle, centres, points, model
    edges/vertices no change; selected stays #e19f36 until hovered. Offset: curves #e1b696 5; line end lights the whole
    line #e1b69a 11; model edge #fac68e 5; model vertex lights its edge; a curve selected before Offset starts the
    preview at once (source line #d99727, arc #d3900f, hovered #ce9947).
- psui-ao (origin/main) is the replay worktree; remove it by exact name when done.
- Then r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
