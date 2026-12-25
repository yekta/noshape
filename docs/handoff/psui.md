# psui (Part Studio UI): current state
Updated 2026-12-25 21:15 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## NOW (12-25 21:57)

**1. Loop:** on main (c5bfe43b), checked on main's app 89fd1ded (loopcheck ok; both of qa's documents settle), qa told, ticked on psui-drw. Nothing left.

**2. Tooltips:** on main (48f234bf). Left: tell the lead the frame time in the next report (0.27 ms median, p95 0.32 ms, 200 features, release).

**Running by themselves (21:57):**
- unit psui-land: psui-triad (rebased, 058ebd58d1) in land.sh's clippy check from psui-undo, log /root/psui-scratch/land-triad.log ("QUEUED", "END rc"). Don't touch psui-undo's files before END.
- unit psui-jump: full tests + clippy on ymini2, log jump.log. Green: rebase psui-jump on main (after the triad's END), run nothing else, land from psui-undo, tell skasm in its relay file, tick SKETCH-CANCEL-TOAST.
- unit psui-drwfull: full tests + clippy on ymini, log drw.log, next in the queue. **Its copy there was synced again at 21:50 with 7ef16cf9e7's views.rs and tests.rs**, so it tests all of psui-drw's code. Green: land psui-drw from psui-uf3 (rebased, tickets and parity row done; not before the triad's precheck has ended).
- spark: r1.sh waits in the slot queue; r1.lst has 194 lines now (9 more takes where edge reach picks differently, each with capp = old and mapp = new). pd-sp.sh run: 775 same, 39 differing at 21:52.

**3. FLANGE-EDIT-HISTORY-ERROR + edge reach** (one change, branch psui-reach = 115017dac7, checked out nowhere): tests of render, app-core, assembly-ui, part-studio-ui green on ymini2; clippy was still running at 19:54 (er2.log, "CLIPPY rc"). Left: its takes on spark, then the land from psui-uf3, only after the loop has landed (same worktree: it would replace that job).

**4. Branch psui-triad** (two commits: triad replays; with Dimension, Coincident or Midpoint an edge's middle is taken 9.5 px left / above, 8 px right / below). Tests and clippy green at 20:41 (psui-triad = 34e99bfd3d; the first run was red on a test whose 9 px to the right was typed in, not measured). **Ready, land it now** (psui-undo; rebase on main first; copy land-tips3.sh with the branch changed; not while psui-jump's run still syncs).

**4b. Branch psui-jump = 67abfaee9c, on top of psui-triad** (checked out in psui-undo). SKETCH-CANCEL-TOAST (aec18c9e38) and PRESS-AFTER-JUMP (`hover_at_press` in app-core/viewport.rs: a click or a tool's press while the hover's pick is under way lights what lies there first).
- Tests written: `a_press_right_after_a_jump_takes_what_lies_there_outside_a_sketch` (part_studio/feel_tests.rs: no dialog, Fillet, Mate connector; upright and level edge, corner, middle, face, a sketch's line and end, the Origin), `a_press_right_after_a_jump_takes_what_lies_there` (assembly_feel_tests.rs: a part drag, a mate dialog's connector).
- First run 21:25: the assembly and toast tests green; Part Studio's found one more fault: a Mate connector's points come from a background task, so a click before them took PART_ORIGIN; `infer_at_click` (part_studio/inference.rs) now looks them up at the click (branch = 6ffeb9b0db). `jump.sh FULL` waits on ymini2 (unit psui-jump, jump.log, "END rc"): app-core, assembly-ui, part-studio-ui, clippy. Green: land after psui-triad, tell skasm.

**4c. qa's drawing tickets, psui-uf3, branch psui-drw** (on main 89fd1ded; six commits): DETAIL-PARENT-DRAG, DETAIL-CIRCLE-PRESS, SECTION-ARROW-SELECT, SECTION-CUT-TO-LINE, TAKE-DRW-HELD-FRAME, all ticked there with their takes.
- New after live2's 21:13 answer (hm1225-drw-sectcut t1): a partial section has no closing line where its line ends inside the part (`drop_closing_lines`), and an end can be pulled past the other (`move_cut_point` had a clamp). Compare with t2 when it is in.
- HELD-FRAME: `frame_late_steps` in run.py; test_compare.py green.
- Open: hm1225-drw-sectend (an end pulled 260 px out stops 74 px outside the part in live, ours has no such limit); whether the circle's resize grip still exists in live (live2 saw only the centre dot; not asked yet).

**Next, in this order:** what the three units say (above), land triad, then drw, then jump (psui-jump and psui-reach conflict in feel_tests.rs: both append tests, keep both); edge reach when r1 and pd have played; Midpoint replay, triad menus.

**Hosts:** in use: ymini ~/noshape-host/agents/psui-uf3 (30 GB), ymini2 .../psui-undo (35 GB); delete each by that name when its branch is on main. vibe2 ~/agents/psui-handoff deleted 21:54; ~/agents/psui-undo there is the land check's.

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
