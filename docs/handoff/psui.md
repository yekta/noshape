# psui (Part Studio UI): current state
Updated 2026-12-25 16:20 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-undo (branch psui-reach), psui-uf3 (branch psui-daterow; psui-psbox queued from it), psui-handoff (docs on psui-ho; psui-rapp = what rapp is built from). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (12-25 16:20)

**FIRST, before everything else: tooltips (P0 from the user; the lead's message of about 16:18, whole). Nothing of it is started. Use worktree psui-undo on a new branch from origin/main (psui-reach is committed, its tests are done).**

> P0 from the user, before everything else: tooltips. The user's recording (feature list, 60 frames/s): after a sweep over the rows the pointer rests on one row, and then every passed row's tooltip fades in and out one after another, 10 frames each, from the lowest row up, 2 s long, before the right one shows.
> Cause, read in the code: vendor/gpui-pre. Rows passed while a tooltip is "warm" (delay 0) all become Visible. Window::prepaint_tooltip (window.rs:3965) goes through the requests from the last to the first and returns at the first visible one; our fade-out patch (div.rs, handle_tooltip_check_visible_and_update, Action::Hide -> WaitingForHide for TOOLTIP_FADE_OUT 150 ms) keeps a left one visible, so the others are not even checked until it is gone, and then each starts its own 150 ms.
> Rule (user; docs/DESIGN.md "Tooltips", DECISIONS 12-25), for every tooltip, both looks: 400 ms of rest before the first; while one shows and 300 ms after, the next at once, in the same frame as the hover; gone at once when the pointer leaves; no fade in or out; never two, never one of an item already left.
> So: 1. drop the fade-out patch (Hide takes the tooltip away at once and goes on to the next request), and check all requests every frame, not only up to the first; 2. drop every fade in: crates/app-core/src/ui.rs (MenuAwareTip, ROW_TIP_FADE, TOOLTIP_FADE_IN, VERSION_TIP_FADE, row_name_tip), start_window.rs:5737, assembly_flyout.rs:87, drawing_help, and the library's; 3. one delay: TOOLBAR_TIP_DELAY 20, ROW_TIP_DELAY 80, VERSION_TIP_DELAY 130 and the rest become the one 400 ms, except under the replay runner, which keeps live's delays (no fades there either); 4. hovering must not rebuild more than the row and the tip: measure the frame time of a sweep over a list of 200 features, release build.
> Test: a sweep over 12 rows and a stop: the next frame shows only the resting row's tooltip, whole; leaving shows none in the next frame; the first after 400 ms, not before; the same for toolbar, assembly list, versions and the drawing's toolbar.
> Land it as soon as it is green and tell me in five lines at most. Then back to your list.

**Then the list, as of 16:20:**

Order from the lead (15:48): a failed land first; then the flange ticket, edge reach, the Midpoint replay with the triad menus, HELD-POSITION. spark is with the release until about 17:45. At most 40 lines a command, one ticket on each Mac, end the turn at 180k, report only a land or a failure.
- **On main:** the no-turn drag, the hole callout (a085c7cb8a, 9bb9e09d91), the cutting line's body (fbfd15c8d9).
- **Queued:** 4d57456a, the click after a slow box in a Part Studio (from psui-uf3; it also closes TAKE-DRW-HELD-POSITION: the test's side, the comparison is mended by c92048c76f). Don't run land.sh from psui-uf3 before it is on main.
- **Edge reach** (psui-undo, branch psui-reach, on f2f28d0694 or later; four commits, one is a `fixup!`: autosquash before landing). It mends FLANGE-EDIT-HISTORY-ERROR (ticked there): after the 70 live's hole is r 11.88, so the take's click is 6.8 px inside it along the diagonal; live's square
  reaches the rim, ours took an edge from the background in a 5 px circle. The test makes the same click. **Tested, green** (er1: part-studio-ui, app-core, render, assembly-ui, clippy); on main's code without the change the flange test fails at "the rim lights" (er0).
  It lands only after r1's and pd3's takes are judged: none that matches now may stop matching.
- **psui-daterow** (psui-uf3): an instance's row clicked with a mate dialog open selects nothing (live hm1224-asm-dialoghover s37, qa's candidate missed it; matrix row in), and psui-midtest's two Midpoint tests. **dr1** (ymini2, started by itself after er0; read dr1.log: assembly-ui, part-studio-ui, clippy). Green: land once 4d57456a is on main.
- **On spark, waiting by themselves:** r1.sh (r1.out: "RB-DONE", "R1-DONE"): builds rapp from main + slow box + edge reach (~/agents/psui-handoff/src: don't sync psui-handoff there before R1-DONE), then r1.lst, 163 takes in tickets of 40 min: the flange session; the 12 takes from s-pd/diff that aren't in diff18.txt, on
  capp (old reach) and mapp (new); edgemidp, edgemid, edgemid2; asm-triad2 to 5, triaddrag; boxhold, boxout, sectmid, holecall-*; the open tickets' takes (leaderdrag2, asm-box3, bs146-*, ASM-TAKES-1223); what q9 and q10 had. Results ~/tmp/psui/s-q5/<app>/<take>.txt. q9 and q10 were emptied for it. pd3 (625 left, 30 differing) goes on.
- **To judge from r1:** Midpoint (edgemidp s73, edgemid2 s108; perhaps mended by skasm's d9d680b61d and 30145f538d); where ours opens the triad's menu (live's opens upwards, its last row under the pointer and lit; os_menu.rs lights such a row); edgemid-face t1 s109 (EDGE in live, POINT in qa's candidate); triad3 t2 s54.
- **Asked of live2 (relay, 15:18):** is a note dragged by its text still orange after the release (TAKE-DRW-LEADER-SELECT s68)? Ours keeps it selected.
- **Then:** the oldest open P1/P2 of mine; spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); UNITS-PRESSURE-SEED (live2); hole table (775e6e8874). When done, delete my apps (sapp,
  tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp, rapp) and s-* on spark by name. qa's list of the candidate's misses: `cd /root/qa-scratch; python3 bin/first114.py`.
- **Settled, no change:** triad4 t2 s94 (live's one odd take); drw-box s15; assembly box then click; mate limits; hovers with a mate dialog open (dialoghover: as in the matrix); np135 s1 (pointer rounding); en60-edit-keep-tools s29 (read a moment before the dialog opens).
