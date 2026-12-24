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

## NOW (12-24 21:12)

- **spark is away since 21:04. The lead (21:09): start and retry nothing there until told, also when it answers again.** Tests on ymini2; replays under
  20 min in vibe2's slot. Left there by me: sbuild.sh (app build of psui-ctrlbox, started 21:03) and sq90.sh (`touch ~/tmp/psui/sq.stop` ends it).
- **psui-ctrlbox tests green** (20:48, ymini2): assembly-ui 309, drawing-ui 254, ui_script 9, test_compare ok. Left: app build and the replays (box3,
  emptydrag2, leaderdrag2, two takes each; /root/psui-scratch/ctrltakes.txt) in vibe2's slot; land only once the lead has named the 05:00 candidate.
- sc17, multidrag4, dialogdrag: no fault (lead told 21:09). The five TAKE-* against v0.4.112: compare when qa's takes-v112 has run (0 of 11 so far).
- **TAKE-ASM-TRIAD-FIELD: read, not coded yet.** Work in psui-uf3 (branch psui-ctrlbox or one stacked on it). Live (hm1224-asm-triaddrag, -triad2, two
  takes each; behaviours.md 55180-55187, 49141):
  - The box opens at the drag's first move, focused, all selected, its text rewritten on each move; it keeps the focus after the release, so a number
    typed goes straight in (counted from before the drag). Same for a ring. Escape while held: the box goes, the drag and its undo step stay.
  - After a triad drag a click on empty canvas, or on the part's selected face, changes nothing: selection, triad, box and its focus stay (also when
    Escape had taken the box). After a free drag, or with no drag, an empty click clears as today.
  - The same arrow dragged again with the box open: 5.4, then -1.2, shows 4.2 mm (ours -1.2). A ring's text has no minus (20 deg, ours -20).
  - A triad placed by a face click lies along the PART's axes (s104 turns about the part's own y; s88 and s134 miss the world positions), ours along
    the world's (`triad_at_click`, a 10-18 guess).
  - Plan: assembly_view.rs: ToolDown keeps the old ManipValue's start and value when handle and ids are the same; ToolDrag opens or updates the box
    (`open_manip_value` takes the text live; not for an explode drag or with a mate dialog open); finish_drag sets `ui.triad_dragged`, cleared by a
    changed selection or a free drag; click_select keeps all when it is set and refocuses the box; the box's Escape while held = `no_box`; a negative
    ring flips the axis instead of the sign; `triad_at_click` = Frame(local hit, identity). Tests by the existing `triad_drag_as_live` in
    assembly_feel_tests.rs (~2600); check assembly_ui_tests.rs 3137-3240 and ASM-TRIAD-VALUE-STAYS. Scripts: triad.py, triad2.py, selc.py.
  - Asked of live2 (relay, request 5): x-y-x drags, a ring back and forth, when the selection does go, typing while held, axes for a row selection.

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
