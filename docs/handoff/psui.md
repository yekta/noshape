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

## NOW (2026-12-23 19:0x UTC; read this section first)

**0. Rules.** Noshape has its own look (docs/DESIGN.md): no work whose only aim is Onshape's look; which state shows when stays mine (P0 / P1). No new typed-in colours, sizes, radii, opacities. design and look ask before editing a part-studio-ui file I have open: small worktrees, land often.

**Lead's order, 15:56:** 1) the cylinder axis P0 as soon as the full tests of its crates pass on the Mac; 2) qa's v0.4.111 list (TICKETS, "qa 12-23 15:4x"), first what misses on both apps; 3) live2's sketch sessions: replay each as it lands, UI misses mine, sketch ones skasm's; 4) the open tickets, look-only ones close as "own look". **Always run the full tests of every crate touched before queuing.** End the turn at 180k. Report only lands and blockers.

**State, 12-23 23:13 (this block wins over the older ones below):**
- **On main:** 93673f76c6 tile drag by the first move; a7b648fdfe state reader (used sketch in error); f47e4c7014 a take's `"pressure"` seed (19 takes, UNITS-PRESSURE-SEED: tick when dlg3 matches); a3a0c96ce9 sc17-auto-size-hole's click aims at the top face live hit.
- **Being queued** from psui-spark (branch psui-fast), unit psui-landanim, started 23:12; read /root/psui-scratch/land-anim.log first (LANDSH-EXIT 0 = queued; precheck takes up to 10 min, don't edit the worktree meanwhile). Four commits on main of 23:11:
  - 1b31c8e051 Midpoint on a part's arc edge takes the point to the arc's middle, also from the arc's far side.
  - 49e6a5ede2 replay runner plays takes without a recording (tick UIP-ALL-NEEDS-RECORDING once on main; test_app_stop.py fails without it).
  - e18d02b427 Auto-size (M8 on a Ø10 hole, flat face refused and kept selected), the Insert fields named for replays, AGENT_API.md.
  - bfac2fe4a0 Midpoint: a second point waits for the third, three clicked points make a Midpoint (`picks_needed` in scene/src/sketch_mode.rs, used by the click, `pick_fits` and `completes_later`).
- **Their full tests: finished, all green** on ymini, 23:12 (run33.sh, run33.log): sketch, scene, model-data, assembly, assembly-ui 305, part-studio-ui 1411, ops 602 + 116. Run before the last rebase, which brought 3 commits that touch crates/.
- **vibe2 slot:** app v2app2 (built 22:45 from both branches, so it has all of the above). feel3 is done (2 of 15 match), results in ~/tmp/psui/v2feel3/*.txt (one line each), outputs in v2feel3/<display>. dlg3 (37 takes: doc-units, un414, sc17, hole17, dlg2-draft, sel27-clear) and long3 (edgemid t1/t2, longer limit) still wait or run: v2dlg3.done, v2long3.done. A background wait on dlg3 is running.
- **feel3, read only as result lines so far, causes not traced:**
  - hm1223-tiledrag t1, t2 match in full (236 states each).
  - on-edges t1/t2 s160 still differ (selection 1 in live, 0 in ours), tilefast t1/t2 s64 the same way, tileblue t1 s91 the other way (live 0, ours 1), though the app has the tile drag. TILE-DRAG-MIDDLE stays open.
  - edgemid2 t2 s98: live 2 selected, ours 0, though the feel test passes with 2 picks: the app takes another path than the test, or the state reader counts otherwise. t1 s68: longer tooltip text (timing).
  - userflow6 t1/t2 reach s312: ours still shows "Sketch 1 has been canceled. Restore", live nothing.
  - ev1214-session-flange-edit-history s126 still differs (FLANGE-EDIT-HISTORY-ERROR, P2). flange-probe-a/b/c gave no result (0 states): read their .log.
- **Flange, known:** a rebuilt flange at live's scale (0.275365 mm/px, Top) picks the bore's rim at 6 of 6 points with Chamfer open, so shape and scale aren't it. The probes (scratch probe/) play the session as it is (a), without the rollback (b), without rollback, reorder and suppression (c). The test is kept as /root/psui-scratch/chamfer-bore-test.patch, not in the tree.
- feel2 (older app) before that: fields-helix-end-point-profiles-3 and edit-curve-details match; feel-hook s46 (TANGENT) and feel-zoom t2 s137 are sketch behaviour (skasm; it says zoom is fixed on main).
- live2 (21:21): overlap-two-parts-menu-rows s27 is the take's own miss, a second click always takes the face off. Its answers on the fastener sizes are still open.
- **Next, in order:** land-anim.log; the feel3 misses (tile drags, edgemid2 s98, userflow6 s312); the flange probes' logs; dlg3 and long3, then tick PICKS-1223, DIALOG-FIELDS-1223, UNITS-PRESSURE-SEED only with those matches; live2's sketch sessions; cleanup by exact name (vibe2 ~/tmp/psui/v2app, v2app2, v2src, ~/agents/psui-spark/target) after the replays.
- Scripts in /root/psui-scratch: run33.sh (full), run34.sh (sketch + midpoint test), run35.sh <host> <filter> and run36.sh (uf3: part-studio-ui by filter, app crate), v2refresh.sh (merged tree of both branches to vibe2's v2src).

**State, 12-23 21:31 (older):**
- **Lands:** the Tab fix is on main (3537468a). b05f6c66 (tile drag) and 29986ecb (state reader, from psui-uf3) are in the queue's tests.
- **On psui-fast (worktree psui-spark), above b05f6c66, NOT queued:** 964e78c466 Midpoint on a part's arc edge + a fixup (a sketch tool's picked midpoint lights its edge's feature: related_features skipped it as a dialog's "Edge point"); 4420580a44 the replay runner's `--all` without recordings (ticket UIP-ALL-NEEDS-RECORDING, tested both ways) and hole17-countersink's seed; 134e2b1ecd Auto-size (Ø10: M8, flat face refused and kept selected, live's words; standard content fields named) + a fixup (its compile error in the row's mark). Autosquash before landing.
- **Tests, none of these count yet:** run33 (full) stopped at assembly-ui's compile errors: the mark on an AnyElement (fixed, not compiled yet) and `size_for` "not found". The latter is probably a stale model-data build on ymini: rb.sh keeps mtimes older than run32's build. All changed files are touched since (`touch -c`). For the same reason run33's green ops result doesn't count. Run again: `run33.sh ymini` (sum on stdout, log psui-scratch/run33.log; it regenerates docs/AGENT_API.md there: copy ymini:noshape-host/agents/psui-spark/src/docs/AGENT_API.md back and commit it).
- **run32 (the midpoint test alone, `run32.sh ymini`), 21:30:** the row highlight part passes now. Next failure, feel_tests.rs:2649, Midpoint with the sketch's own point first, then 6 px from the arc's middle: 0 picks, 0 constraints; must be 2 picks, 0 constraints (live2 edgemid2 s98, s108). Not known yet whether the first pick or the second is lost: assert the picks after the first click. The test's own 1e-5 on the point is too tight (the click puts it 0.085 mm off): compare with the point as drawn. Code: sketch.rs:2702-2790; three points are a Midpoint too (sketch_mode.rs:13785), two wait for the third.
- **v2again read (10 of 25; vibe2's load was 50):** sc17 x10: fields had no names, and Auto-size; hole17-countersink: seed; edgemid2: above, plus "Midpoint (shift+m)" with its longer text in t1 only (timing); edgemid t1/t2: stopped by the time limit at step 300 of 481, need a longer one. sc17-auto-size-hole's click hit the block's top face in live, not the wall: the take's `on` must become the face at its pixel [884, 518]. Asked live2 (relay 21:1x) for more hole sizes and a real wall click: "thinner than the hole" rests on one hole.
- **vibe2, still queued at 21:08:** v2build2 (app v2app2), then feel2; no background wait on feel2 (~/tmp/psui/v2feel2.done).
- UNITS-PRESSURE-SEED (live2 21:11): ui_script.rs must accept other units per start first.
- **Next, in order:** the second pick, run32, run33, land the three; v2feel2; then the older block's list.

**State, 12-23 21:01 (older):**
- Lead, 21:03: I was at 333k, far past the cap. **Check the context after every run you read, and stop at 180k by yourself.**
- On main: the seven-commit stack (974c0ab8cc) and the feature-row tooltip (1b810ea43f).
- **psui-uf3** (branch psui-tix, 8e48b9dca7): a54c0b0c (Tab after a greyed value) is in the queue, being retested (lead 21:03). On top, NOT queued: the state reader's fix (a used sketch in error reads as hidden unless its plane is gone); full part-studio-ui green, 1410 (run29). Unit psui-landafter waits up to ~100 min for the Tab fix on main, then runs land-tix.sh by itself; end marker LANDSH-EXIT or "gave up" in /root/psui-scratch/land-tix.log. Don't edit that worktree while it runs. If a54c0b0c fails: `systemctl stop psui-landafter`, fix, full tests, land both.
- **psui-spark** (branch psui-fast): b05f6c66, the tile drag by live2's first-move rule, QUEUED and waiting; part-studio-ui 1410 + its new test, scene green. Landed: tick TILE-DRAG-MIDDLE, replay hm1223-feel-on-edges t1 / t2 and hm1223-tiledrag, -tilefast, -tileblue (live2 d9fb2ca5) on an app that has it (v2app2 doesn't).
- **Next, in order:** the midpoint's feature row (userflow6 (2) below); qa's new ticket (e27c080ec3: the replay runner's --all stops on takes without a recording); v2again and v2feel2 on vibe2; open tickets, P1 first.
- **userflow6** (vibe2 fixu, t1 = t2, 177 of 325): two things, `python3 /root/psui-scratch/alldiff.py <take> <ours dir>` lists every differing step. (1) the reader fix above; (2) OPEN: s189, a model edge's midpoint picked by the Dimension tool lights no feature row, live lights the edge's own (Shell 1); the edge's end point (s178) does in ours. `related_features` (behaviors.rs) reads `external_refs` of the picked point and unwraps `Reference::Implicit`: look why the midpoint's isn't there (not reference_only, or no external_refs entry; the live kind is EDGE).
- hole17-countersink-metric-through-ok s7 still differs with its seed (live "Normal", ours "None"): to read.
- **fixb and fixc are read.** fixb 16 of 35: nine misses (hm1216-dlg2-draft, hole17, sc17) had lost their seeds (a land.sh sync replaced the takes under ~/agents/psui-spark/src) and run again; hm1218-hovcomb-ps s261-264 is the take's gap (live2 20:16); sketch-hover-dimension-states s10 and sketch-hover-over-b s74 are skasm's (relay 19:42); sketch-hover-over-d is rounding; edit-curve-details = the Tab fix. fixc 32 of 47, none mine: cs* core's CONSTRAINED-SURFACE-DEVIATION, tcnt / tdel skasm's TEXT-LETTER-HOVER-WHOLE, sw93 SWEEP-FAILS-IN-LIVE, three asm-* placements skasm's.
- **vibe2's slot, in order:** fixu (done), again (running since 20:47: the seeded takes, edgemid, edgemid2, ev1214-timing), v2build2 (app v2app2 = dceb89353e, on main 33298e2ab4), feel2 (hook, on-edges, zoom t2, edit-curve-details, helix). Results ~/tmp/psui/v2<list>/*.txt, v2<list>.done. Takes and source now live in ~/tmp/psui/v2src, which no sync touches.
- Asked live2: overlap-two-parts-menu-rows s26 (after "Copy 2 items" and Escape a click keeps the face selected; Check interference itself matches); Tab after a greyed field in assembly and drawing dialogs (the lead's question; they draw their own greyed fields, my fix is only in the feature dialog).
- Lead, 19:5x: the new app from main at 33298e2a or later (done); delete host copies of what landed (done: spark psui-uf3 and psui-handoff, ymini2 psui-uf3, vibe2 psui-handoff).
- sel27-fillet-preselect-chain: only the order of the 8 entries, live's own model order, no rule found.
- Cleanup after the replays, by exact name: vibe2 ~/tmp/psui/v2app, v2app2, v2src and ~/agents/psui-spark/target.

**Lead, 18:3x (newest order):**
- **fixa, fixb, fixc go to vibe2** (open again, idle, land queue empty): in its one slot (`~/bin/slot`), with ONE app built from the stack about to land (psui-uf3), then cancel the three spark tickets. NOT STARTED yet. Scripts to adapt: spark ~/tmp/psui/fixt.sh and drwpal.sh (list, limits 420 / 520 s, 6 apps), lists /root/psui-scratch/fix{a,b,c}.list; tickets of at most 90 minutes; the land queue goes first on vibe2. Cancelling on spark: only my own three waiting `slot timeout ... fixt.sh` processes, by literal pid checked first. (If kept on spark: bool's gate, design's compare, then mine.) A result there with the old app (5dfce96297) counts less than one with the new stack.
- **TILE-DRAG-MIDDLE:** if live2's scan isn't there when the rest is ready, land without it.
- Compact at 180k by ending the turn (this one reached 215k); the run on ymini2 goes on and queues the stack by itself.

**1. On main since 18:24: the cylinder axis P0 (d333ae44fa, its ticket is ticked), the folder drag, a tile's right-click (32ab6e344a). psui-spark is clean and has nothing left to land.**

**2. Landing now: psui-uf3, branch psui-tix, seven commits rebased on that main**: the six below plus "Dimension, Coincident and Midpoint take the midpoint of an arc edge" (live2 DIM-EDGE-MIDPOINT, take hm1223-edgemid; the reach is 9 px, what ours has: the middle is at px 1082 in the take). The six passed in full before the rebase (run25, 1407). Unit psui-uf3 waits for run26a (part-studio-ui in full, ymini2) and queues the land by itself when green (/root/psui-scratch/land-tix.log: QUEUED / NOT-LANDED, then RUN26LAND-EXIT). Don't edit that worktree until then.

**3. The first six commits of psui-uf3 (their shas from before the rebases), for qa's list:**
- 860ed62220 a window box doesn't take an edge leaving through its upper left corner; 1959d7d84d the Dimension tool takes a straight part edge's midpoint as a point; 8944c70c25 20 takes seeded with what live's account remembered; 5dfce96297 Space empties a dialog's active field, a press on a computed value leaves nothing focused. **These four: full part-studio-ui green (run21, 1405).** They can land right after 2, without the next two.
- 25318992ab Check interference from two parts' menu takes the selected part only (test: two_parts_faces_give_the_two_parts_menu); e8fa052534 Edit curve's control points: a click chooses one, the next ones toggle (`FeatureManipulator::Points.index` is an Option now, new `TogglePoints`; model-core, custom, model tests, part-studio-ui; test: a_click_on_edit_curves_control_point_chooses_it_and_the_next_ones_toggle). **Neither compiled yet.** Full tests queued 17:18: units psui-run23a (ymini: part-studio-ui) and psui-run23b (ymini2: model-core, custom, model); logs /root/psui-scratch/run23a.log, run23b.log, end RUN23-EXIT. Both need green before they are queued to land. After green, replay ec499-delete-chip and overlap-two-parts-menu-rows on an app that has them (the app on spark is 5dfce96297, without them).
- The state of qa's rows is in TICKETS (PICKS-1223, DIALOG-FIELDS-1223). Left: the preselect chain's order (P3); not read yet: hm1219-hooksnap t1 s529 (Redo off in live), ev1214-timing-mouse-navigation s13.

**4. Replays on spark, ordinary queue, 45 minutes each, on the app from 5dfce96297 (~/tmp/psui/drwpalapp); none has started at 17:18:**
- **fixa** (36 takes, my own fixes first), **fixb** (35, the rest of qa's list, the cube, the takes that could contradict the Dimension midpoint), **fixc** (47, queued 17:15: the takes named by my older open tickets, plus the ten hm1217 "-n2" ones for the tile's right-click). `bash /root/psui-scratch/waitdone.sh fixa` (fixb, fixc) prints what doesn't match; lists in /root/psui-scratch. NO-APP in a .done = the app is gone.
- hm1217-flow t1, t2 -> UIP-CLICK-PIXEL-TOL and SKETCH-GLYPH-CLICK-FLOW; ce438-sketch-plane-repick -> CASCADE-438; asm-rmb-spline-face -> ASM-FACE-MENU-EXTRA-ROWS; text-above-below -> DRW-DIMENSION-PALETTE; loft-surface-thin-tabs, lf360-tab-switch (live2's retake synced) -> LOFT-THIN-TAB-FOCUS; ev1212-fl-hover-fillet-error-row-after-reorder-tooltip -> EV1212-TOP-DROP-ROW-TOOLTIP; if356-cube-right and view-cube-* -> RUNNER-TARGETS-356-413; the rest -> PICKS-1223, DIALOG-FIELDS-1223.
- fixc's ev1212-fillet-edit-radius-zero-undo-redo: the range rule is already in `draft_checkpoint`, so it probably matches now.
- sketch-hover-* and dov357 / sk36 are there to contradict the Dimension midpoint: a new miss there means the rule is too wide.
- SLOT_FIRST is allowed for small sets of sketch sessions, up to 15 minutes each, until 12-24 05:00; nothing else.
- Sketch sessions on skasm's app-feel (17:3x): zoom t1 has no miss left, on-edges t1 one of mine: a drag from a constraint tile (TICKETS TILE-DRAG-MIDDLE), waits for live2's scan (relay). My guess: `right_press_on_tile`'s 10 px middle also decides whether a press drags the tile (`pressed_glyph`); outside it a selection box. hook, flange, tilted, states: skasm replays, I take what is UI.
- run23a (psui-uf3, part-studio-ui in full): 1406 passed, 0 failed. run23b (model-core, custom, model) still waits on ymini2.
- hm1219-hooksnap t1 s529: live's Redo lags a second, no ticket.

**5. Who replays what (relay 16:40): psui zoom, on-edges, hook; skasm flange, tilted, states.** **live2's sketch sessions** (relay 14:36): hm1223-feel-hook, -feel-flange, -feel-tilted, -feel-states, -feel-zoom, -feel-on-edges, two takes each. Ready since 16:32: hook t1, flange t1 / t2, zoom t1, on-edges t1; tilted and states follow. skasm has replayed hook and flange (docs/handoff/skasm.md 3b) and has fixes on agent/skasm-feel: read there first. Flange s224 (which of two tiles on one spot Delete takes) isn't fixed in live either. Replay each on spark as soon as live2 says so, fix by what a user notices first: the most important work of the day.

**6. Asked live2** (relay 17:40, TILE-DRAG-MIDDLE): from where on a tile a drag moves it; live2 has taken it. on-edges t1 has only that miss left, states t1 matches in full (skasm 17:49).

**7. Tool:** `python3 /root/psui-scratch/lo.py <take> <from> <to> [ours dir] [state keys]` shows live beside ours step by step; qa's outputs are in spark:agents/qa-parity/out.

**Cleanup when fixa, fixb and fixc are done, by exact name:** spark ~/tmp/psui/drwpalapp and ~/agents/psui-spark/target.
