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

## STATE 2026-12-16 06:03 UTC
- In the land queue: psui-ap 906c693b (Material panel rows follow Workspace units › Density/Pressure; ops other_units;
  ui_parity start Pressure Pascal); psui-ar 732cedab (rehover: a refused part corner at the origin in a dialog is the
  Origin's, as core's click fix eab1bf08; Merge scope lights nothing); psui-aq (land precheck running at handoff): a
  hovered/selected sketch curve's band shows the line's antialiased sides (shader `under_half`; live #e1b69a beside
  #c79b96). Fix forward on a failure; then remove ap/aq/ar by exact name (+ vibex9/ymini copies).
- After ap lands: replay fields-material-properties-shows-13, material-library-property-fields, chk21-material-assign,
  pp467-material-where, pp467-where-shows.
- Sketch hover matrix look (seeds hms1215-<tool>-<a..f>--t1; live rows /root/onshape-research/live/skasm/
  sketch-hover-matrix-1215/index.md; live shots /root/live2-scratch/l24/ev/shots, they include the cursor).
  Tools in /root/psui-scratch: zshot.sh <wt> <display> <out> <seeds…> (replay with a shot per step);
  `hybrid.py <live json> <out>/shots/<seed> <h.json> 242.2 88.8` (our window centres the view +242.2,+88.8 px from
  live's); `rowcmp2.py <live index.md> <h.json…>` (phase-proof: live's colour within 2 px of ours, outline on our scan,
  width ±2; skips cells without our shot); `prof.py <seed> 242.2 88.8 <cell…>` (both profiles across a target).
  - zs1 (none, line a-c): matches but for (a) the band (psui-aq), (b) woken points under Line, (c) point ring.
  - (b) Woken point/vertex glow: skasm says nothing draws `woken`/`woken_point` (draw issue, psui's). Lighting them
    (patch /root/psui-scratch/woken-lit.patch + woken-lit-test.rs) breaks sk_the_line_tool_keeps_an_acquired_point_lit_
    along_its_levels (live line-linger-1124: a free point never stays). Asked live2 for one capture of both (free point,
    line end, vertex; hovered 0.6 s or passed; then 8 mm down / 20-25 mm level / 6 mm diagonal). Apply per its answer.
  - (c) Standalone sketch point at rest (dpr 1): live ring outer radius ~3.85 px, white inside ~1.0; ours size 7
    (3.5) white inside 0.55 (1.93). Older calibrations (sketch/100) disagree: check before changing (hovered 11 px ok).
  - zs2 (dim/trim/offset; vibex9 load 43, recordings timed out, shots partial, offset b/c never ran). Real:
    Dimension keeps a selected model edge (live clears every prior selection). Trim start keeps selected line ends,
    circle centres, model edges, vertices (live drops them; curves stay till hovered). Trim hover: line end glow 11
    (#ecc28c/#f7c489), lone arc #dcbd95 5 px, circle glow 11 (#fec685): ours lights none (circle 3 px). Selection on
    tool start and Trim's hover target live in sketch_mode (check with skasm who takes them). Rerun offset a-c alone.
  - New live parts (live2): d spline (5 seeds), f drag over targets (none-f); e (glyph + dimension) seeds not on main
    yet. Replay from a fresh worktree off main (fixes included).
  - State diffs: none-c/line-c s36 TANGENT to a model edge's extension (skasm's, on their list).
- psui-ao (main e64743a054) was the replay worktree: remove it by exact name (+ vibex9/ymini copies).
- Then r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
