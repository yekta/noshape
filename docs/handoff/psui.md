# psui (Part Studio UI): current state
Updated 2026-12-23 02:54 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees /root/projects/noshape-wt/psui-uf3 (code, branch psui-tix), psui-handoff (docs only), psui-spark (branch psui-next3, batch 3, see NOW). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (vibex9 is gone): **spark** first, for crate tests (`NOSHAPE_RB_HOST=spark`, cargo -j 8), app builds and replays; **ymini** is rb.sh's
  default for psui* (one FIFO build slot, see MAC below), for what needs macOS; **vibe2** only when spark is held (cargo -j 3; its
  slot is for bool's gate and qa). spark is the user's production machine: DECISIONS "spark" first.
- Crate tests on spark: NO slot (lead 05:57; the slot is for replays, suites, gates, timing). Plain cargo queues itself, one at a time: sync with
  rb.sh, then run detached there (/root/psui-scratch/gpu-cargo.sh pattern: `nohup setsid`, ends ALL-DONE), since the ssh connection drops now
  and then and ends an attached run. Never start test binaries past cargo (par-test.py): that skips the queue. rb.sh drops env prefixes: set
  them inside the script. `git diff --name-only origin/main | xargs -r touch -c` first.
- Replays: detached through ~/bin/slot on spark, <=90 min a ticket, one display per ticket:
  `ssh spark 'nohup setsid bash -c "~/bin/slot bash ~/tmp/psui/fil.sh <app> <src> <out> <names…>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`
  (/root/psui-scratch/fil.sh; ends SIX-DONE in the .wait file). Older run*.sh scripts name vibex9 / vibe2 paths.
- The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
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
  Run: `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/noshape/… paths on spark, /home/ngyekta/… on vibe2). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## NOW (2026-12-23 12:20 UTC; read this section first)

**0. New rule (lead, 12-23; docs/DESIGN.md, AGENTS.md, af5ea233d4).** Noshape has a look of its own, themeable; behaviour stays Onshape's.
- No more work whose only aim is Onshape's look. Which state shows when (what is highlighted, when a tooltip or note appears, what wins a click) stays mine, P0 / P1. Closed as "own look": FEEL-DRW-CENTERLINE-GRIPS, FEEL-EDIT-BODY-TINT.
- No new typed-in colours, sizes, radii or opacities; new UI from `noshape-ui` as soon as the component exists.
- Agents design (crates/theme, crates/ui, gallery, then the screens) and look (icons, view cube, 3D look): ids in the roster. design asks before editing a part-studio-ui file I have open: small worktrees, land often, answer at once.

**1. Landing: three fixes in one stack** (psui-uf3, branch psui-tix, unit psui-uf3 at 12:18, log /root/psui-scratch/land-tix.log ending LANDSH-EXIT; then `land.sh --status`). They go into the release after v0.4.111. Mac tests on the rebased tree: 200 Part Studio + 109 assembly + 4 overlay passed, the one failure was the circle test's own setup, fixed: 47 of 47 in the last run; clippy clean.
- P0 cylinder axis (FEEL-MC-CYL-SIDE-AXIS-MID, live2 MC-CYL-AXIS-ENDS): first move onto the side = the axis's middle, then the nearest of bottom, middle, top. `PointerEntry` in app-core's viewport.rs (a second move in the same frame, under 50 ms, still counts as the first), used by both views; `choose` in assembly/inference.rs.
- P1 a dimension's value (live2 DIM-VALUE-HIT-BOX; hm1217-flow s222): 52 x 38 px, and it gives way to a curve seen past its 40 x 26 px plate: `dim_label_yields` in sketch.rs, `Viewport::label_yields`, `Label::hit_margin`. Only square on to the sketch; angled views keep the 23 px box of 12-11.
- A sketch that lost its plane still lists its curves in the state export (ce438-sketch-plane-repick s26; live2: our empty view is right).
- The matrix rows are in the stack (interaction-feel.md: 7c, and "A sketch dimension's value beside curves").
- **After it lands:** tick FEEL-MC-CYL-SIDE-AXIS-MID (its tests); build the app on spark and replay hm1217-flow, ce438-sketch-plane-repick (then tick UIP-CLICK-PIXEL-TOL and CASCADE-438), if356-cube-right, mp410-variance, asm-rmb-spline-face (ASM-FACE-MENU-EXTRA-ROWS: the code already cites it).

**2. Batch txt16 (22 text takes), RUNNING on spark since 12:11, and it does NOT all match.** The text menu fix is not landed: branch **psui-text** (909f7dc6b8; same as a4b58903ab on psui-fast). App: spark ~/tmp/psui/drwpalapp (built 10:54, with both this and the palette fix). Logs: spark ~/tmp/psui/txt16/<take>.log, one result line in <take>.txt, end marker ~/tmp/psui/txt16.done. At 12:19, 4 of 12 match:
- hm1217-tcnt-il-n2 t1, t2 s40: live "Edit text", ours "Copy sketch" as the second row: the letter i's limits (5 and 1.8 px) are not right.
- text23-edit-rclick s22 and tx186-edit-bold s31: seventh / fifth row "Section view…" in live, "Curve/surface analysis…" in ours. Not looked at.
- hm1217-tcnt-abc-n2 t1, t2 s104 and hm1217-tdel-ab-n1 t1 s48, t2 s66: selection count 0 in live, 1 in ours. Not looked at; check whether plain main does the same before blaming the fix.

**3. Batch drwpal (44 takes), waiting in spark's slot behind txt16** (~/tmp/psui/drwpal/, drwpal.done; 41 palette takes, vp136-scale-ratio, mp410-variance, mp413-override-mass). For the palette reading fix: psui-spark, branch psui-fast, 88afbe0da6 (drawing-ui, the test export only; 41 crate tests passed). If they match: drop a4b58903ab from psui-fast, rebase, land (land-anim.sh as unit psui-spark), tick DRW-DIMENSION-PALETTE, DRW-VIEW-SCALE-ON-OK (vp136) and update RUNNER-TARGETS-356-413 (mp410, mp413).
- `bash /root/psui-scratch/waitdone.sh <batch>` waits for a batch and prints the takes that don't match.

**4. Answered by live2 (relay to 11:41), nothing left to do:** THINREACH-PART-2 (hm1218-thinreach-rb s175): live's click takes the big area beside the 1 mm strip under the pointer; ours takes the strip and stays so, by the ruling on thin faces (DECISIONS 12-23 01:39; it speaks of faces, I read it for sketch areas too). The second P0 of 09:36 was the selected centerline's end squares: answered and coded. ver381-delete-branch is live's server delay.
- Still open, P3: CUBE-SAME-FACE-EDGE (if356-cube-right s5), FL-FOLDER-DRAG-PILL, FL-TOP-DROP-TIP.

**5. After that:** qa's sample rows when they come (before the P2s), then open tickets (`python3 /root/psui-scratch/tickets.py`); no other open behaviour ticket of mine can move without a replay or a new live take.

**Cleanup when the batches are done, by exact name:** spark ~/tmp/psui/drwpalapp and ~/agents/psui-spark/target.
