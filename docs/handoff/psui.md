# psui (Part Studio UI): current state
Updated 2026-12-24 15:22 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-tix), psui-spark (branch psui-fast), psui-handoff (docs only). Commit as yekta (AGENTS.md), subject "psui: …".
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

## NOW (12-24 21:19)

- **spark is closed to our jobs** (DECISIONS 12-24 21:12): start and retry nothing there. Tests on ymini2; replays under 20 min in vibe2's slot, the
  release checks first.
- **psui-uf3, branch psui-ctrlbox, four commits, NOT queued:** the Ctrl box (now faces only: an edge, part, mate and connector go as on main), the
  leader's bend, sc17's reader in run.py, and the triad (new). The full assembly-ui tests of all four run on ymini2 since 21:18:
  /root/psui-scratch/tri.sh, output tri.out, ends with END. If the run died, start it again; fix what it says (first run of the new code).
- **Then:** app build of psui-uf3 on vibe2 through rb.sh (copy the binary to ~/tmp/psui/app), then /root/psui-scratch/v2rep.sh there, one slot ticket of
  at most 20 min: box3, emptydrag2, leaderdrag2, two takes each. A second ticket: hm1224-asm-triaddrag and -triad2, two takes each.
- **Land:** the Ctrl box, leader and run.py commits once the lead has named the 05:00 candidate (about midnight); the triad in the next release, too.
  After the land: tick TAKE-ASM-EMPTYDRAG-CTRL, TAKE-ASM-BOX-CTRL (faces), TAKE-DRW-LEADER-SELECT, TAKE-ASM-TRIAD-FIELD; rows in the feel matrix.
- sc17, multidrag4, dialogdrag: closed 21:12 (no fault; sc17's extra mate is live's too, its old recorder missed it). The five TAKE-* against v0.4.112:
  compare when qa's takes-rel112 (vibe2 ~/agents/qa-parity) has run; tell the lead only if one is worse.
- **TAKE-ASM-TRIAD-FIELD, coded** (assembly_panels.rs `show_drag_value`, `arrow_drag_goes_on`, `refocus_manip_value`; assembly_view.rs `AfterTriadDrag`,
  `kept_after_triad_drag`, `triad_at_click`; two new tests in assembly_feel_tests.rs). What it does, from two takes each:
  - The box opens at the first move, focused, all selected, and keeps that after the release. Esc while held: only the box goes.
  - The same arrow again with the box open and the part where the box says: 5.4, then -1.2, reads 4.2 mm. Rings start anew (asked of live2).
  - After an arrow or ring drag, clicks on empty space or on what is selected change nothing, every time (triaddrag s17 and s20). After the ball's drag
    only the first click (s129; s132 then loses the selection). After a plane square's drag: as before (asked). A double click clears as before.
  - A ring's angle has no minus: the axis turns round instead; typed angles outside 0 to 360 deg are refused (behaviours.md 49140).
  - A triad placed by a click lies along the part's axes, also while an exploded view is edited (no take shows that case).
  - Asked of live2 (relay, request 5, cases 1 to 8): more drags in a row, typing while held, a second empty click, another part's face, plane squares.

### Before 21:00 (still true unless said above)
**Rules in force.** Own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). Full tests of every touched crate before queuing. End the turn at 180k (agent_status on my own thread every ten calls), handoff landed first. Report only lands and blockers. At most 40 lines of output a command, waits in the background, never on vibe itself.

**Answered to the lead (20:3x):** none of qa's five takes is worse than v0.4.112, nothing comes out of the 05:00 list. Read from the code and the recorded states. When qa's spark ticket `takes-v112` has run (spark ~/agents/qa-parity/takes-v112/run.log; a background wait, buydcji1l, may be gone), compare and tell the lead only if one is worse after all.

**In flight: branch psui-ctrlbox in psui-uf3, three commits off origin/main, NOT queued. For the release AFTER 12-25 05:00 (lead), so don't land before that one is cut unless the lead says so.**
1. Ctrl box in an assembly (TAKE-ASM-EMPTYDRAG-CTRL and skasm's TAKE-ASM-BOX-CTRL; skasm told in relay/skasm-1221-1253.md): the app took off a selected face with its part's box; now a face or edge stays. Our runner also let go of the button without the drag's keys, so the replay played a plain box; live's holds them until after the release. Test `a_ctrl_box_leaves_a_selected_face`.
2. A note's leader pressed on its level landing beside the text moves the bend sideways, nothing selected after (rest of TAKE-DRW-LEADER-SELECT). Test `a_leader_dragged_by_its_landing_moves_the_bend_sideways`.
3. run.py: a mate live's 11-29 recorder missed is read from live's list; both sc17 takes then match (16 of 16). sc17 was never a fault of ours: live makes Fastened 1 too.
- Tests: unit psui-cb on ymini2 (assembly-ui and drawing-ui in full, ui_script), `/root/psui-scratch/cb.out`, ends CB-END; nothing has passed yet. After green: replay box3, emptydrag2, leaderdrag2 (both takes each) with a build of the branch, and the other takes with `mods` on a held drag (list /root/psui-scratch/ctrltakes.txt).
- Still open on the Ctrl box (lead's list: face, edge, part, mate, mate connector; box over empty canvas and over other parts): only the face is recorded, plus a part taken off by a window over it (sel-gestures-1122, one take). The rest is asked of live2 as request 4 at the end of relay/live2-c153-0750.md. Ours clears a selected mate on any box: unconfirmed.
- Part Studio and sketch have their own code and keep live's Ctrl rule (takes it off): `feel_tests` ~412, live ev1214-session-ps-selection-modifiers s100 (5 stay 5), sv382-sk-box-add s47 (2 to 1).

**Next, in this order.**
1. **TAKE-ASM-TRIAD-FIELD (lead, next release):** hm1224-asm-triaddrag, both takes: while an arrow is held live has the value field in focus, ours nothing (s8); after the release live 4.2 mm, ours -1.2 (s27); ring 20 / -20 deg (s75), s107 0.8138 / 0.8861. Find in the takes: does a number typed straight away go into the field, does the field keep the focus after the release, and the same for the ring's angle. Known (behaviours.md ~55180): the box opens with the focus while held; after the release it keeps it, Ctrl+Z then doesn't take the move back.
2. psui-flange3 (psui-handoff, the sweep test alone, passes): full part-studio-ui tests, then queue.
3. **Edge reach (flange, FLANGE-EDIT-HISTORY-ERROR):** live2 measures it next. No edge is missing: over the background ours reaches in a 5 px circle, over the part's own face by the 11 x 11 px pick square; the click is 6.6 px off at a slant. Probable fix: the square over the background too. Before landing replay every recorded pick and reach take before and after; none that matches now may stop matching.
4. The rest of spark's lists, then the oldest open P1 / P2 of mine in TICKETS: PICKS-1223 (needs userflow6), DIALOG-FIELDS-1223 (needs uf6), BSURF-ONE-U-ONE-V s3 / s16 (coded; replay bs146-presel, -suppress, -u-v-one-each, -reedit-escape), EV1212-TOP-DROP-ROW-TOOLTIP (needs a second live take).
5. Unchecked in ours: a drawing dimension dragged by its text (behaviours.md 55201: a 5 px drag moves nothing, no undo step; from its lines nothing moves); the view cube's left edge does nothing (55061) against `cube_hit`.

**Spark (app of 16:18, without the edge-middle fix).** sq90.sh goes on by itself with uf5, uf10, uf6, uf9, uf8; results `~/tmp/psui/s-<list>/*.txt`, recordings in the numbered folders beside them, end marker sq.end. Read so far:
- uf10: treedrag t2 matches; dialogdrag and multidrag4 differ only in that old app, on main ae5faece97 both takes of each match in full (skasm b2f04cb83c, a70c9cf680). box3's "not a geometry target" is the old runner. The two drawing takes are qa's tickets.
- uf5: centreother t1 and t2 match. edgemid2 t2 s108 (Midpoint near an edge's middle: live has 2 selected and no constraint, ours made one) is probably the edge-middle fix: replay on a build with 0552bf3b. edgemid2 t1 s68 is the tooltip's second stage, shown early on a slow host.
- All other results are unread. When sq.end is there and read, delete ~/tmp/psui/sapp, ssrc and the s-* folders by exact name.

**Tools.** `/root/psui-scratch/states.py <take> <from> <to> <dotted path>…` prints live / ours per step (OUT=<folder> for another run's recordings; steps are 1-based). `run.py --compare-only --out <folder> <takes>` scores without the app. TEMP dump commits (4945caf1ba, dfca8ae593, fefe57e56e) never land. EDGEMID-S178 landed as 0552bf3b; vibe2 ~/agents/psui-uf3/target can go.
