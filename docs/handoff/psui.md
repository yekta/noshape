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

## NOW (12-25 19:58)

Lead 19:51: FLANGE-EDIT-HISTORY-ERROR first, then edge reach, the Midpoint replay, the assembly triad menus. Don't end a turn only because something is queued. psui-handoff holds only docs/ and tools/tiers (sparse): keep it so (read takes and code in psui-undo).

**1. DRAWING-SECTION-EDGE-LOOP.** In v0.4.115. Main: 89db8151 FAILED at 19:47 on one of its own tests, `details_broken_out_sections_and_dimensions_are_computed_once`: on Linux it failed each of 11 plays (the queue's own binary), on the Mac never. Read, not proven: a dimension lies where the test clicked (text widths are the system font's), so the circle wasn't taken. The test now looks for a spot where the circle lights, and says so if the click misses.
- New commit 93ab213f0a on main 0f18f2f7 (psui-uf3, branch psui-loopm). Unit psui-lpd plays drawing-ui on ymini (lpd.log); unit psui-chain-loop lands it by itself when TEST rc is 0 (land-loop.log). The Mac can't show the Linux failure: only the land queue proves the mend. Don't switch psui-uf3's branch before land-loop.log says END.
- After the land: `bash /root/qa-scratch/bin/loopcheck.sh <landed sha8>` (ok / LOOP / NOT MEASURED), open both of qa's documents in that app (a copy; /root/qa-scratch/loop/section-loop-v0.4.113.noshape and …v0.4.114.noshape, tab "Part 1 Drawing 1"), send qa the result, tick qa's line in TICKETS.md.

**2. Tooltips (P0 from the user; docs/DESIGN.md "Tooltips").** 6c27764c is being checked on vibe2 since 19:47 (batch of 3).
- After the land: tell the lead in at most five lines, with the frame time (a hover in a sweep over 200 features, its tooltip and the frame: median 0.27 ms, p95 0.32 ms, release build).

**3. FLANGE-EDIT-HISTORY-ERROR + edge reach** (one change, branch psui-reach = 115017dac7, checked out nowhere): tests of render, app-core, assembly-ui, part-studio-ui green on ymini2; clippy was still running at 19:54 (er2.log, "CLIPPY rc"). Left: its takes on spark, then the land from psui-uf3, only after the loop has landed (same worktree: it would replace that job).

**4. psui-undo, branch psui-triad, two commits on main:**
- c22e45d79e's successor (amended): replays right-click the assembly's triad on its own handle. The menus were right in the app: since 35635935cb the replay clicked live's rounded pixel, which lies on the menu's border, so no row was lit (and no "View normal to" on a ring, not yet shown by a play). The same run.py lies in ~/agents/psui-handoff/src on spark, so r1 plays with it.
- d762a7fa20: with Dimension, Coincident or Midpoint an edge's middle is taken to 9.5 px left of or above it, 8 px right of or below it (live2 16:15, hm1224-edgemid2, two takes). Tests: unit psui-mid, ymini2 after er2 (mid.log: TEST, CLIPPY, END).
- Land it when green and 6c27764c is through (same worktree).

**Next to code: PRESS-AFTER-JUMP (skasm 12-25 ~20:00, passed on for the lead).** In live a press right after a jump of the pointer takes what lies at the press, never what was lit before (live2 hm1225-nohover-a, -b). Sketches are done in skasm's b8 (branch agent/skasm-b8). Part Studio selection and Measure should be right by reading; nobody has run them. Three places still read what is lit; each needs the mend and a jump-and-press test:
- crates/part-studio-ui/src/part_studio/mod.rs ~3444: a click takes the lit edge midpoint (`self.hover` = Implicit Midpoint) over its own pick.
- crates/assembly-ui/src/assembly_view.rs ~4112: a press (part drag) takes `self.hover` first, then the pick buffer, then `raycast_reach`.
- crates/assembly-ui/src/assembly_view.rs ~3983: a mate's click compares with the lit connector (`self.infer`).
- Test pattern: `a_press_right_after_a_jump_takes_what_lies_there` (feel_tests.rs in b8): hover A, one move to B without a frame, press at B, the same as a hovered click on B. Include an edge exactly upright and one exactly level on screen (`model_edge_at` missed the upright ones).
- The first one touches the same lines as edge reach and the edge middle's reach (psui-reach, psui-triad): build it on top of those.

**5. spark:** r1.lst has 176 takes: the flange session, capp/mapp pairs (old and new reach), Midpoint, the balloon drags (hm1225-drw-balloondrag, new), 11 triad menus, triad drags, boxes, the rest. It waits (ticket 17:27) behind qa's v0.4.115 plays and older tickets.

**Read and settled:** hm1223-edgemid2 s108 and edgemidp s73 have tests on main (ce4c324391), their plays are in r1; the thin strip (live's Part 2) matches (hm1218-thinreach-rb t1 in s-pd/ok); TAKE-ASM-TRIAD-FIELD's values and signs were mended on 12-24 and 12-25 (f16f930f11, 8cc1f951c8, ccb18bec37), only its replay is left; TAKE-DRW-HELD-POSITION is ticked.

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
