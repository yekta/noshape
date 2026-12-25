# psui (Part Studio UI): current state
Updated 2026-12-25 19:04 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-undo (branch psui-tips), psui-uf3 (branch psui-loopm), psui-handoff (docs on psui-ho; psui-rapp = what rapp is built from). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (DECISIONS 02:46 12-25): **ymini / ymini2** crate tests and clippy, at most ONE ticket of mine on each (`NOSHAPE_RB_HOST=ymini NOSHAPE_RB_ONLY=1`, one ticket with all steps, as fl9.sh); **spark**
  replays, pictures and the app builds they need (production machine: DECISIONS "spark" first), through ~/bin/slot, 5 apps, at most 40 min a ticket, scripts detached in ~/tmp/psui; **vibe2** only the land queue.
- Runs longer than a turn: `systemd-run --unit psui-<name>`, never a plain background task. land.sh of code as a unit too (precheck 90 to 750 s).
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

## NOW (12-25 19:04)

Lead 19:04: land the two below, then in this order: FLANGE-EDIT-HISTORY-ERROR, edge reach, the Midpoint replay, the assembly triad menus, TAKE-DRW-HELD-POSITION.

**1. DRAWING-SECTION-EDGE-LOOP.** release-fix/loop = 2652c91eed (one commit on v0.4.114), pushed; drawing-ui 261, ops, drawing, scene green. The lead cut release/v0.4.115 from it; qa plays both looping documents in that app: not my part.
- Main: the same commit 89db8151f0 (psui-uf3, branch psui-loopm). Unit psui-landloop runs land.sh -> /root/psui-scratch/land-loop.log ("QUEUED", then "END rc"). A land.sh rebase may change the sha: take the landed one from `land.sh --status`.
- After the land: `bash /root/qa-scratch/bin/loopcheck.sh <sha8>` (ok / LOOP / NOT MEASURED), open both of qa's documents in that app (work on a copy; /root/qa-scratch/loop/section-loop-v0.4.113.noshape and …v0.4.114.noshape, tab "Part 1 Drawing 1"), send qa the result, tick qa's line in TICKETS.md.

**2. Tooltips (P0 from the user; rule in docs/DESIGN.md "Tooltips").** d643ab7dca, one commit on main of 18:58 (psui-undo, branch psui-tips; before the squash: psui-tips-pre). They go to main only, not into v0.4.115; no release-fix/tips branch exists or is wanted.
- Green before the rebase: part-studio-ui 1439, app-core, ui, assembly, history, start, variable, feature, release, preferences, the app; bench: a hover in a sweep over 200 features, its tooltip and the frame, median 0.27 ms, p95 0.32 ms (release build).
- Queued: unit psui-tpc (ymini, was waiting for its slot): drawing-ui tests and clippy over the workspace -> tpc.log. Unit psui-landtips waits for it and for land-loop.log, then lands by itself if both are green -> land-tips.log ("NOT LANDED: …" says why not). Leave psui-undo alone until it says QUEUED.
- After the land: tell the lead in at most five lines, with the frame time.

**3. State 19:17, in the lead's order** (89db8151 is queued and checked again since 19:13; psui-uf3 may change branch):
- FLANGE-EDIT-HISTORY-ERROR + edge reach: psui-uf3, branch psui-reach = 115017dac7, squashed to three commits on main of 19:14 (before: psui-reach-pre). Unit psui-er2 -> er2.log (ymini2: render, app-core, assembly-ui, part-studio-ui, clippy). Queue it only after 89db8151 has landed (same worktree: it would replace that job) and its takes are judged.
- spark: r1.lst now has 174 takes, sorted: the flange session, capp/mapp pairs (old and new reach), Midpoint, 11 triad menus, triad drags, boxes, the rest. It waits behind qa's v0.4.115 plays (which go first) and four older tickets; nothing is stuck.
- Triad menus: the 11 takes are asm-triad-*; live's state has `list.highlighted`: the last row when the menu opens upwards, 26 of 29 when its top meets the window's (asm-triad-rotate-*). Our os_menu.rs has both rules; no play of them on a recent build exists.
- TAKE-DRW-HELD-POSITION is ticked (the replay compares at the release, c92048c76f): nothing left.

**Then the list** (as of 16:59; HELD-POSITION is on main as c4dd356bb7, and edge reach mends FLANGE-EDIT-HISTORY-ERROR, so both of those need only their takes looked at):

Order from the lead (15:48): a failed land first; then the flange ticket, edge reach, the Midpoint replay with the triad menus, HELD-POSITION. spark is with the release until about 17:45. At most 40 lines a command, one ticket on each Mac, end the turn at 180k, report only a land or a failure.
- **On main:** the no-turn drag, the hole callout (a085c7cb8a, 9bb9e09d91), the cutting line's body (fbfd15c8d9).
- **On main too:** 4d57456a as c4dd356bb7, the click after a slow box in a Part Studio (closes TAKE-DRW-HELD-POSITION).
- **Edge reach** (branch psui-reach, checked out nowhere now, on f2f28d0694 or later; four commits, one is a `fixup!`: autosquash before landing). It mends FLANGE-EDIT-HISTORY-ERROR (ticked there): after the 70 live's hole is r 11.88, so the take's click is 6.8 px inside it along the diagonal; live's square
  reaches the rim, ours took an edge from the background in a 5 px circle. The test makes the same click. **Tested, green** (er1: part-studio-ui, app-core, render, assembly-ui, clippy); on main's code without the change the flange test fails at "the rim lights" (er0).
  It lands only after r1's and pd3's takes are judged: none that matches now may stop matching.
- **On main:** e9c56afe, an instance's row clicked with a mate dialog open selects nothing, and two Midpoint tests.
- **On spark, waiting by themselves:** r1.sh (r1.out: "RB-DONE", "R1-DONE"): builds rapp from main + slow box + edge reach (~/agents/psui-handoff/src: don't sync psui-handoff there before R1-DONE), then r1.lst, 163 takes in tickets of 40 min: the flange session; the 12 takes from s-pd/diff that aren't in diff18.txt, on
  capp (old reach) and mapp (new); edgemidp, edgemid, edgemid2; asm-triad2 to 5, triaddrag; boxhold, boxout, sectmid, holecall-*; the open tickets' takes (leaderdrag2, asm-box3, bs146-*, ASM-TAKES-1223); what q9 and q10 had. Results ~/tmp/psui/s-q5/<app>/<take>.txt. q9 and q10 were emptied for it. pd3 (625 left, 30 differing) goes on.
- **To judge from r1:** Midpoint (edgemidp s73, edgemid2 s108; perhaps mended by skasm's d9d680b61d and 30145f538d); where ours opens the triad's menu (live's opens upwards, its last row under the pointer and lit; os_menu.rs lights such a row); edgemid-face t1 s109 (EDGE in live, POINT in qa's candidate); triad3 t2 s54.
- **Asked of live2 (relay, 15:18):** is a note dragged by its text still orange after the release (TAKE-DRW-LEADER-SELECT s68)? Ours keeps it selected.
- **Then:** the oldest open P1/P2 of mine; spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); UNITS-PRESSURE-SEED (live2); hole table (775e6e8874). When done, delete my apps (sapp,
  tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp, rapp) and s-* on spark by name. qa's list of the candidate's misses: `cd /root/qa-scratch; python3 bin/first114.py`.
- **Settled, no change:** triad4 t2 s94 (live's one odd take); drw-box s15; assembly box then click; mate limits; hovers with a mate dialog open (dialoghover: as in the matrix); np135 s1 (pointer rounding); en60-edit-keep-tools s29 (read a moment before the dialog opens).
