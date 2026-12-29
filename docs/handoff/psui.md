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

## NOW (12-28 22:24 UTC; older history: git log of this file)
- **P1 for 0.4.122, on main by 02:30 UTC: psui-dimkeep f869a1739a (worktree psui-bom, parked):** SKETCH-EDITED-DIMENSION-DELETED, ticket ticked. Units: psui-dk (dk/run.log: crate tests, red run, clippy on ymini; ends "DK-DONE", "rc N HH:MM:SS"), psui-dkapp (dk/app.log: builds app-fix and app-trace on spark after the bar's base app, then ONE slot ticket, "queued", "APP-DONE"; the lead must let the ticket through: send its number). Proof: a851-a853, b851, b852 (the first take 5 times) match past s153; -editlate s164 redo is no target. Then rebase, check linkmenu landed, land.sh from psui-bom, release line to the lead.
- **FRONT-TRACE-END-MISSED: fixed on psui-tracepress dc4e239685 (parked, on dimkeep):** a press before the pick is back missed a plane seen edge-on (`reference_at`) and counted as an empty click. Press tests 9 passed; sketch set, red run, clippy: tp/run.log ("TP-DONE"). Lands after dimkeep. The sync_pick_filter idea is ruled out by reading.
- **Bar replays:** ticket 1798494516606169870.1070528, in ~/.slot-aside-first until the lead lets it through (told 21:50).
- **Landed 21:10 / 21:15:** psui-updhelper (8cd4a191), psui-repnum (a9fc5977). 21:58: psui-linkmenu (4c951d4a). Nothing in the queue.
- **psui-fskeep (worktree psui-next3, stays on that branch; 0.4.123; GOGGLES-MODEL-SPEED):** a Feature Studio commit runs only the changed custom features; mass and the
  inside-out check once a body; new: faces' volume shares kept between cuts (thrown away when a face's surface, edges, curves or ranges change), a quick inside-out answer that
  judges its own error, Tag's two red fields. **It lands only after bool's review and the V3 proof** (it changes `solid_inside_out`).
  - bool's review of b9c452682e (21:20) asked for changes, made in b2358cf7d9 (parked): dead faces leave the mesh cache and the kept volume shares together (they held each other's); the quick answer
    refuses a face without edges, skips internal faces, needs its half-point sum above zero. Found on the way: the full check read a body with an edgeless ball backwards (OCCT skips a shell without edges).
    Mac: tag/run6.log 803 passed, the edgeless ball's test is fixed since (tag/run7.log, "TAG7-DONE"). Next: V3's result, then the new sha and the result to bool; land only after bool's OK.
  - Proof and times: unit psui-v3 (fsk/v3.sh, fsk/v3.log, "V3-DONE"), on vibe2 from 22:45 UTC when its slot is idle: before / after x3, profiled, results kept, then every
    feature's volume in the goggles and the parity models with the speed-ups off against on, each kept or quick answer checked in full (fsk/proof/).
  - To report to the lead: median before / after, both memory peaks, the ten slowest features. The slow Booleans are GOGGLES-BOOLEANS-SLOW (bool).
  - Private copies: /root/tmp/psui/gog here, ~/tmp/psui/gog on vibe2 (v3.sh deletes that one). Nothing more runs on the lead's machine. Delete both when done.
- **VIEW-UNDER-BAR (on main): the replays are its last gate.** Unit psui-chain (ubp/chain.log) waits for spark's app build, then runs top, sides, takes. "BAR <name>" = the
  change's fault: tell the lead at once. Not finished by 02:00 UTC: tell the lead, who decides (02:30 at the latest).
- **Coded, tested, parked, each waits for live2's second take:** psui-sectend 2497efe530 (hm1228-drw-sectend-half) on psui-heldlook (-drw-heldlook t2) on psui-chooserpics
  (-drw-choosercfg3 repeat); psui-draglim 60087b9586 (ASM-DRAG-LIMITS: draglim-pin / -pinlim / -planar t2, -parallel, -ball) on psui-p3s (-asm-insert-redo repeat).
- **On main today:** VIEW-UNDER-BAR (966a428c), entry (956de9be), asmlook, lk2, notecust, hatchorder, frameline, winplace (its ticket stays open until qa has seen the first update from 0.4.122).
- **Rulings:** a new Gear moves with the first drag (live's dead first drag is its fault; note live2's typed "1" take in live_defects). INSERT-RESULTS-AS-LIST-DEAD
  and ASM-INSERT-CONFIG-NUMBER-FIXED are look's. Older files' Pin slots and X/Y-limited mates keep their old axes until type or connectors change.
- **spark, set aside by the lead:** psui-al, psui-app, psui-ht, psui-entry (en/run.log), 335992 (25 takes, "PLAY-DONE"), psui-nv ("NV-DONE": replay a miss once, then
  file and fix). After the 25 takes: tick per take, land psui-play2n c08d02e05c, tell qa.
- **Also open at live2:** hm1228-asm-linkedsub-rows, -draw, -used; DRW-OUT-OF-DATE-OTHER-TAB; drw-inversion2; paneledit4 t2, panelsketch / panelrect t2; appsel3 t2;
  fblend-side2; rp517-*; hm1229-drw-twops; whether Replace… clears a version picked before.
- **Replays still owed:** hm1225-drw-breakdrag (s27, s34), hm1226-asm42-seed58, boxhist -n0 -n1 -pp1 -pp2, pointpick, tk3's, hm1221-userflow3 (s109 too), hm1227-cfg-mass4 s8;
  7797533200 after cfgasm4 t2. SPLIT-SKETCH-PICKS-WRONG-SKETCH and FILLET-BOX-TAKES-TWO close after replays. The other open psui tickets are coded.
- **How to run:** tests on ymini (one ticket, at most 40 min, target psui-undo), pictures and takes on spark through ~/bin/slot, nothing new on vibe2.
  Worktrees psui-bom, psui-next3 (code), psui-handoff (docs).
- psui-linkmenu is on main (4c951d4a, 21:58). Dimkeep: crate tests green (1453 passed, red without the fix, clippy clean), rebased f869a1739a; only the 5 plays are missing.
- 21:55 UTC: spark order by the lead: design's ticket (running), the edited dimension's plays 1128432 (dk/play.log: a1 to a5 are the 5 plays), the bar 1070528 (no new plays after 01:45, the rest named LEFT-OUT). Dimkeep lands from worktree psui-bom: `git checkout psui-dimkeep` first (the worktree is on psui-tagflat).
- **psui-tagflat 5bbe9915e6** (local, test green on ymini 22:11, 4 passed): tick TAG-FORM-TWO-FLAT-SKETCHES and land it on the tracepress stack.
- **psui-slowsolve d889fbeb4b (worktree psui-bom, parked, on tracepress), not compiled yet:** SLOW-SKETCH-INPUT-LOST (input during a slow sketch's solve waits for it, in order; ✓ and Undo end the solve; leaving the sketch drops it) and MANIPULATOR-LOST-ON-ACCEPT (✓ waits for an arrow's change function, `accept_waits`). Unit psui-ss on ymini, ss/run.log ("SS-DONE": slow tests, clippy, sketch set, red run). Lands after tracepress.
- **ACCEPT-BEFORE-EDITING-LOGIC (P2):** live2 asked at 22:21 (relay file). If live waits for the logic, `accept_edit`'s guard takes `std_edit_task` in as well.

12-29 00:33: psui-dimkeep landed (ddf478e600). Queued: 058e0c1a5d (press2, slowsolve2, the triad takes' comparison). Parked, each on the one before: psui-notes (nt/run2.log) < psui-replicate (green) < psui-insgo, psui-sksync (green, red tests fail without the fixes, ig/run2.log; **queue them only after the 0.4.122 cut**, lead) < psui-readfail (rf/run.log, rf2/run.log). psui-draglim2 = ASM-DRAG-LIMITS on today's main (P1 for 0.4.123, after the freeze fixes; compared with live on spark, dl/run.log). s55/s58 of parallel-limits2: main against v0.4.120 from live's position, s55/spark.log: a step back is fixed for 0.4.122, else a known difference in the ticket (lead 12-29 00:08).
