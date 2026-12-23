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

## NOW (2026-12-23 11:33 UTC; read this section first)

**0. New rule (lead, 12-23; docs/DESIGN.md, AGENTS.md, af5ea233d4).** Noshape has a look of its own, themeable; behaviour stays Onshape's.
- No more work whose only aim is Onshape's look. Which state shows when (what is highlighted, when a tooltip or note appears, what wins a click) stays mine, P0 / P1. Closed as "own look": FEEL-DRW-CENTERLINE-GRIPS, FEEL-EDIT-BODY-TINT.
- No new typed-in colours, sizes, radii or opacities; new UI from `noshape-ui` as soon as the component exists.
- Agents design (crates/theme, crates/ui, gallery, then the screens) and look (icons, view cube, 3D look): ids in the roster. design asks before editing a part-studio-ui file I have open: small worktrees, land often, answer at once.

**1. First: MC-CYL-AXIS-ENDS (P0, FEEL-MC-CYL-SIDE-AXIS-MID).** live2 confirmed it at 10:46 (relay, as the lead passed it on): on a cylinder's side the FIRST move onto the face gives the axis middle; every later move gives the nearest on screen of bottom, middle and top, hidden or not; leaving the face starts over.
- Not coded yet. The choice is `choose` in crates/assembly/src/assembly/inference.rs; it needs to know whether this is the first move on the face (state in the hover, reset when the face is left). The cells cyl6 and cyl10 are in /root/psui-scratch/mc-cyl-test.patch: read them again against this rule before using them. Mac tests: `/root/psui-scratch/mc.sh "<filter>"` -> mc.log.
- Not the same thing: "Fastened on a rounded corner" in live/behaviours.md (assembly, clicks on a rounded face).

**2. Then DIM-VALUE-HIT-BOX (P1, hm1217-flow s222)**, when live2's number arrives: ours' 27 px box round a dimension's value takes a click live gives to the circle beside it. Failing test: /root/psui-scratch/rim-test.patch. Fix: the box's height and place in `sketch_dimension_overlay` (sketch.rs; angled view 23 px, from 9.5 above to 13.5 below the value).

**3. Two fixes committed, tests pass, neither landed: each waits for its replay.** Both are in the app built on spark at 10:54 (~/tmp/psui/drwpalapp).
- Text menu: psui-uf3, branch psui-tix, 68dea2f412 (sketch.rs, sketch_ui_tests.rs). A text right-clicked within 5 px of a line of its box (four sides and the upright middle) has Copy, Transform and Align view; a straight letter edge within 1.8 px goes first and has Extrude and Revolve. Mac: 45 passed. The 5 and 1.8 px come from the takes; my distances for the letter i (hm1217-tcnt-il-n2) don't fit them everywhere, so its replay decides. Batch **txt16** (22 takes). If they match: land with /root/psui-scratch/land-tix.sh as unit psui-uf3.
- Palette reading: psui-spark, branch psui-fast, 88afbe0da6 (drawing-ui: the test export only; the app was right). Spark: 41 passed. Batch **drwpal** (44 takes: 41 palette takes, vp136-scale-ratio, mp410-variance, mp413-override-mass). If they match: land it and tick DRW-DIMENSION-PALETTE. The branch also has a4b58903ab, a copy of the text commit for the shared app: drop it before landing.
- Both batches were queued in spark's slot at 10:55 and had not started at 11:27. Results: spark ~/tmp/psui/<batch>.done and <batch>/*.txt; `bash /root/psui-scratch/waitdone.sh <batch>` waits and prints those that don't match.

**4. Tickets the batches settle:** DRW-VIEW-SCALE-ON-OK (vp136-scale-ratio: the label's place was fixed in b983a9389b, its last replay is older), RUNNER-TARGETS-356-413 (mp410, mp413: Mass units fixed in 922d740d72). Takes that still differ on main: hm1217-flow s222 (2), hm1218-thinreach-rb s175 and if356-cube-right s5 (asked), ver381-delete-branch (live's server delay).

**5. Asked of live2, no answer yet, all P3:** CUBE-SAME-FACE-EDGE, THINREACH-PART-2, FL-FOLDER-DRAG-PILL, FL-TOP-DROP-TIP, ce438-sketch-plane-repick's shot.

**6. After that:** qa's sample-3 rows when they come (before the P2s), then open P0, P1, P2 (`python3 /root/psui-scratch/tickets.py`). The hover matrix gets a row for each landed case.

**Cleanup:** done 12-23 (14 old branches, spark's old test apps, unused build copies on both Macs; drafts kept in /root/psui-scratch/old-patches). When the batches are done, by exact name: spark ~/tmp/psui/drwpalapp and ~/agents/psui-spark/target.
