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

## NOW (12-25 16:59)

**FIRST (lead 18:2x, for v0.4.115 today): DRAWING-SECTION-EDGE-LOOP.** "Make it one commit on top of the tag v0.4.114 (branch release-fix/loop, pushed) and the same on main through the queue. When the tooltips are green, the same with them (release-fix/tips). Tell me the shas, five lines at most."
**State 18:51 (newer than "State 18:35" below):**
- **release-fix/loop is pushed at 4e8ce1fe60 (one commit on v0.4.114), NOT green yet: don't release it.** Not on main, not in the land queue. Same commit: psui-uf3, branches psui-loop and psui-loop-rel.
- Green for it: drawing, ops, scene tests (lpo.log), clippy over the workspace (tpc.log, before the last test edits), 259 of 261 drawing-ui tests; qa's v0.4.114 document opens at rest.
- Two of its new tests failed: (a) reopening used a wrong path: mended in 4e8ce1fe60, not run; (b) a_cutting_line_tied_to_an_edge…: end 0 (y 204.86) dragged 40 px down (to y 189.86, near the Front view) is drawn where it was. Cause unknown: the test or the app.
- **Running by itself: unit psui-lpd -> /root/psui-scratch/lpd.log (ymini2), all drawing-ui tests, with lines "DBG … over / held / after"** (selection, hover, preview, stored and drawn points). It tests the same code plus those prints; ymini2 has the DBG file (also /root/psui-scratch/feel-dbg.rs), the commit doesn't. Then "TEST rc", "END rc". Run it again after a mend: `systemd-run -q --unit psui-lpd … bash /root/psui-scratch/lpd.sh <host>`.
- When (b) is mended: amend, push -f to release-fix/loop, `git checkout -B psui-loopm origin/main; git cherry-pick psui-loop` in psui-uf3 (no conflict at 18:33), land.sh as a unit, tell the lead both shas. After the land: `bash /root/qa-scratch/bin/loopcheck.sh <sha8>`, open qa's v0.4.113 document too (copy: /root/psui-scratch/loop/a.noshape), answer qa.
- **Tooltips (psui-undo, branch psui-tips 38f27c05c7):** part-studio-ui 1439, app-core 134, ui 31 green; the bench: a hover in a sweep over 200 features, its tooltip and the frame, median 0.27 ms, p95 0.32 ms (release). Left: drawing-ui tests and clippy (ymini's ~/agents/psui-undo/src holds the LOOP's tree: touch as in (2) below, then tpc.sh, which syncs psui-undo).

State 18:35: the change is written, not tested yet. Worktree psui-uf3, branch psui-loop (= psui-loop-rel), one commit on the tag; it merges onto main without a conflict. In it: `views::resolved_sheet` (one resolved sheet for refresh, compute, shaded pictures, ops; resolving twice changes nothing); `rebase_cut_anchor` measures from the drawing's stored line, not the drag's preview (both ends' cause); refresh shows what a finished compute made when its key still misses, and logs (`Computed`, `computes`); five checks in feel.rs (`at_rest`), qa's document as crates/ops/tests/fixtures/section-line-loop.noshape.
Runs: ymini psui-tpc's ticket now holds THE LOOP's tree (`lsync.sh ymini`), NOT the tooltips': drawing-ui tests, then clippy, tpc.log. psui-lpo (ymini2, after tpd started): drawing, ops, scene tests, lpo.log; then the tooltips' bench tpe.log.
Then: (1) green: push `psui-loop-rel:release-fix/loop`, cherry-pick on origin/main as a branch in psui-uf3, land.sh as a unit, tell the lead the shas. (2) Tooltips: tpd.log (part-studio-ui, app-core, ui) counts for them; drawing-ui and clippy still to run for them: `git diff --name-only psui-loop psui-tips | xargs touch -c` in psui-undo first, then tpc.sh again. (3) Then rebase, autosquash, land, and the same on the tag as release-fix/tips.


**FIRST: tooltips (P0 from the user; the lead's message, whole). Written, in its first test run.**

> P0 from the user, before everything else: tooltips. The user's recording (feature list, 60 frames/s): after a sweep over the rows the pointer rests on one row, and then every passed row's tooltip fades in and out one after another, 10 frames each, from the lowest row up, 2 s long, before the right one shows.
> Cause, read in the code: vendor/gpui-pre. Rows passed while a tooltip is "warm" (delay 0) all become Visible. Window::prepaint_tooltip (window.rs:3965) goes through the requests from the last to the first and returns at the first visible one; our fade-out patch (div.rs, handle_tooltip_check_visible_and_update, Action::Hide -> WaitingForHide for TOOLTIP_FADE_OUT 150 ms) keeps a left one visible, so the others are not even checked until it is gone, and then each starts its own 150 ms.
> Rule (user; docs/DESIGN.md "Tooltips", DECISIONS 12-25), for every tooltip, both looks: 400 ms of rest before the first; while one shows and 300 ms after, the next at once, in the same frame as the hover; gone at once when the pointer leaves; no fade in or out; never two, never one of an item already left.
> So: 1. drop the fade-out patch (Hide takes the tooltip away at once and goes on to the next request), and check all requests every frame, not only up to the first; 2. drop every fade in: crates/app-core/src/ui.rs (MenuAwareTip, ROW_TIP_FADE, TOOLTIP_FADE_IN, VERSION_TIP_FADE, row_name_tip), start_window.rs:5737, assembly_flyout.rs:87, drawing_help, and the library's; 3. one delay: TOOLBAR_TIP_DELAY 20, ROW_TIP_DELAY 80, VERSION_TIP_DELAY 130 and the rest become the one 400 ms, except under the replay runner, which keeps live's delays (no fades there either); 4. hovering must not rebuild more than the row and the tip: measure the frame time of a sweep over a list of 200 features, release build.
> Test: a sweep over 12 rows and a stop: the next frame shows only the resting row's tooltip, whole; leaving shows none in the next frame; the first after 400 ms, not before; the same for toolbar, assembly list, versions and the drawing's toolbar.
> Land it as soon as it is green and tell me in five lines at most. Then back to your list.

**State (16:59).** Worktree psui-undo, branch psui-tips, one commit on baf3c8b4d4, nothing compiled yet. What it does:
- vendor/gpui-pre (div.rs, window.rs): no fade-out; every request checked each frame, a left one without drawing its view; warm = one on
  screen or gone under 300 ms ago; a warm one shows in the hover's own frame (`show_tooltip` straight from the mouse move) and redraws only its
  view (`cx.notify(current_view)`), not the window; an item covered, moved away or left by the pointer leaving the window drops its tooltip.
- vendor/gpui-component: buttons' tooltips had a second system of their own (an overlay, 500 ms, slide and fade); they now use gpui's
  (`PlacedByTrigger`), so there is one rule and never two at once.
- app-core ui.rs: no fades; `TIP_DELAY` 400 ms through `tip_delay(live's)`, which keeps live's delays under the replay runner; tooltips are placed
  by anchor in their first frame (they were drawn hidden for one frame to be measured). Same in assembly_flyout, drawing_help, start_window.
- Tests: ui-test-support `tips::sweep` (400 ms, sweep down and up, rest, leave, 300 ms) run over 12 feature rows and the toolbar (chrome_feel_tests),
  12 instances, the versions, the drawing's toolbar. Bench: `list_bench::a_sweep_over_200_features_fits_a_frame`. Matrix rows changed.
- **Running by themselves:** units psui-tpa (ymini2: app-core, ui, part-studio-ui, then the bench with `--profile ui-bench`; tpa.log) and psui-tpb
  (ymini: the other UI crates and the app, clippy of the workspace; tpb.log), scripts tpa.sh / tpb.sh in /root/psui-scratch. Expect tests that wait
  under 400 ms to need the new time (variable_feel_tests 188-214 wait 300, start_feel_tests 467/499 wait 50 in a loop).
- **Next:** mend what they show, run again, `git diff --name-only origin/main...HEAD | xargs -r touch -c`, land.sh as a unit, then tell the lead in
  five lines at most, with the bench's frame time. If the sweep's frame is over 16 ms, find what else is rebuilt.

**State at 18:06 (newer than the lines above):** psui-undo, branch psui-tips: one commit and six `fixup!` (autosquash before landing).
- Green: assembly, history, start, variable, feature, release, preferences, the app; app-core and ui (before the press mend, they run again).
- Mended, not run yet: part-studio-ui's six (1433 of 1439 passed), drawing's sweep (its window was too narrow for the tools), the bench (a release build has no `debug_bounds`: rows by their pitch).
- Running by themselves: psui-tpd (ymini2: part-studio-ui, app-core, ui), after it psui-tpe (ymini2: the 200-feature bench, "BENCH" lines), psui-tpc (ymini: drawing, clippy over the workspace). Read: `bash /root/psui-scratch/endw.sh tpd` (tpe, tpc).
- Then: all green and the bench under 16 ms, rebase, autosquash, matrix rows not doubled, land.sh as a unit, five lines to the lead.
- psui-daterow landed (e9c56afe). spark: rapp is built (RB-DONE), r1.lst waits in the queue.

**Second, right after the tooltips; work on it while their test runs go (lead, 18:1x, verbatim):**

> DRAWING-SECTION-EDGE-LOOP, P1 (qa 18:0x): a section line placed on a model edge, its end then dragged: the drawing recomputes its 5 views in an endless loop, about 30 times a second, and redraws all the time.
> v0.4.113 has it; since your 0a03936549 (cutting line's end) the app is busy in more steps, maybe also after the undo. Take: hm1224-drw-sectline t2, cut after the fourth drag; qa is timing the first drag and its undo on both versions and has the logs.
> Likely (my guess, check it): the evaluation writes the line's end back from the edge it is tied to, that counts as a change and starts the next evaluation.
> Mend: an evaluation never changes the document by its own result; a value written back only when it differs beyond the tolerance.
> Test: drag the end, then count evaluations over 2 s of no input: 0, also after the undo and after a click elsewhere; the same for detail circles, broken-out sections and dimensions tied to edges.

Not started. It needs a worktree of its own: psui-uf3 is free (its branch landed); psui-undo stays on psui-tips until the tooltips are queued. Changes in crates/drawing: full ops tests before landing.

**Then the list, as of 16:59:**

Order from the lead (15:48): a failed land first; then the flange ticket, edge reach, the Midpoint replay with the triad menus, HELD-POSITION. spark is with the release until about 17:45. At most 40 lines a command, one ticket on each Mac, end the turn at 180k, report only a land or a failure.
- **On main:** the no-turn drag, the hole callout (a085c7cb8a, 9bb9e09d91), the cutting line's body (fbfd15c8d9).
- **On main too:** 4d57456a as c4dd356bb7, the click after a slow box in a Part Studio (closes TAKE-DRW-HELD-POSITION).
- **Edge reach** (psui-undo, branch psui-reach, on f2f28d0694 or later; four commits, one is a `fixup!`: autosquash before landing). It mends FLANGE-EDIT-HISTORY-ERROR (ticked there): after the 70 live's hole is r 11.88, so the take's click is 6.8 px inside it along the diagonal; live's square
  reaches the rim, ours took an edge from the background in a 5 px circle. The test makes the same click. **Tested, green** (er1: part-studio-ui, app-core, render, assembly-ui, clippy); on main's code without the change the flange test fails at "the rim lights" (er0).
  It lands only after r1's and pd3's takes are judged: none that matches now may stop matching.
- **psui-daterow** (psui-uf3): an instance's row clicked with a mate dialog open selects nothing, and two Midpoint tests. Tested green (dr1); its land.sh runs as unit psui-ldr (ldr.log): check that it was queued.
- **On spark, waiting by themselves:** r1.sh (r1.out: "RB-DONE", "R1-DONE"): builds rapp from main + slow box + edge reach (~/agents/psui-handoff/src: don't sync psui-handoff there before R1-DONE), then r1.lst, 163 takes in tickets of 40 min: the flange session; the 12 takes from s-pd/diff that aren't in diff18.txt, on
  capp (old reach) and mapp (new); edgemidp, edgemid, edgemid2; asm-triad2 to 5, triaddrag; boxhold, boxout, sectmid, holecall-*; the open tickets' takes (leaderdrag2, asm-box3, bs146-*, ASM-TAKES-1223); what q9 and q10 had. Results ~/tmp/psui/s-q5/<app>/<take>.txt. q9 and q10 were emptied for it. pd3 (625 left, 30 differing) goes on.
- **To judge from r1:** Midpoint (edgemidp s73, edgemid2 s108; perhaps mended by skasm's d9d680b61d and 30145f538d); where ours opens the triad's menu (live's opens upwards, its last row under the pointer and lit; os_menu.rs lights such a row); edgemid-face t1 s109 (EDGE in live, POINT in qa's candidate); triad3 t2 s54.
- **Asked of live2 (relay, 15:18):** is a note dragged by its text still orange after the release (TAKE-DRW-LEADER-SELECT s68)? Ours keeps it selected.
- **Then:** the oldest open P1/P2 of mine; spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); UNITS-PRESSURE-SEED (live2); hole table (775e6e8874). When done, delete my apps (sapp,
  tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp, rapp) and s-* on spark by name. qa's list of the candidate's misses: `cd /root/qa-scratch; python3 bin/first114.py`.
- **Settled, no change:** triad4 t2 s94 (live's one odd take); drw-box s15; assembly box then click; mate limits; hovers with a mate dialog open (dialoghover: as in the matrix); np135 s1 (pointer rounding); en60-edit-keep-tools s29 (read a moment before the dialog opens).
