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

## STATE 2026-12-15 23:24 UTC
- Landed: psui-ah, psui-al (worktrees removed). In the land queue (fix forward on a failure, re-land):
  - psui-aj 41f42c5d: refused hover/click gives way to the nearest face the field takes + fix for its Linux land failure
    (viewport hover_buf: the fallback reads the rectangle the hover came from when the cache doesn't cover the pointer).
  - psui-am 377a2564: a Fillet failing with a smooth edge among its picks reads "Could not fillet smooth edges.", no
    blame (live2 hm1215-fillet-a s146; tip seeds hm1215-fillet-a-fillet2-error-tip--t1/t2 on main 7cab68c1).
  - psui-ai dba5ee78: remembered seeds (ue470 Hole now with live's tap drill 4.2 / depth 12 / tapped 7 / clearance 6.25),
    merged edge lights both features, fillet-full-round remembered. Replay zl: enclosure-chip-names match.
  - psui-ak 005eb194: a Revolve in error has no flip arrow (feat19-revolve-up-to-face MATCH 29/29).
  - psui-an 879e7e50: a Full round whose round runs past its side faces fails, 3 fields at fault (live ev1212 s84:
    R15 on a 10 mm block); touches core's detail.rs full_round.
- Known, no change: ev1214-session-delete-move-offset s76 (live2's vv probes remove the face at -15 mm 3/3 = ours).
- Replay zo running on psui-ao (origin/main): pp467-where-shows, pp467-material-where, parts-row-rclick,
  part-row-delete-menu, parts-row-edit-appearance, parts-row-hide, parts-row-rename (log /root/psui-scratch/zo.log).
- After aj + am land: replay all hm1215 seeds (none/extrude/fillet/measure t1+t2, + the fillet-a tip seeds) on main,
  then tools/ui-parity/hover_matrix/table.py. Re-replay the ue470 probes + fillet-full-round once ai + an land.
- NEXT: live2's sketch hover-matrix look rows (relay /root/lead-scratch/relay/live2-c153-0750.md "22:xx"; seeds
  b5db7a15; table live/skasm/sketch-hover-matrix-1215): under Line a hovered line/arc #e1b696 with an #f7cb9a glow 11 px
  across (no tool 5 px); a hovered line end #0000d0 -> #ae879d with an #eab79a halo 17 px, a sketch point #e3e3fa ->
  #f6cfaa; selected + hovered keeps #e19f36 (no tool); a woken point keeps its hover look and draws a dashed alignment
  line #f7efd5 to a level pointer (a model vertex draws none). Check ours against each row.
- Crate tests on ymini (GPU feel tests may skip there: check GPU tests on vibex9 Linux); replays via
  /root/psui-scratch/zrep3.sh <wt> <display> <out> <seeds…>.
- Then r3a/r3b, flange s126. Scratch state: /root/psui-scratch/pending-1214.md.
