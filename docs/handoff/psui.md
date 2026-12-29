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

## NOW (12-29 06:07 UTC; older history: git log of this file)
- **On main since 06:02 for 0.4.122: psui-latefix (b9dd824e7a, six commits).** An arrow's last value joins the accepted feature when it arrives; Undo before it takes back that value only.
  Next: ARROW-REDO-AFTER-EARLY-UNDO (P1, 0.4.123, not queued before the cut): psui-redo a34d41367a (parked), tests on ymini: psui-next4/rdm/out/rdm.log ("RDM-DONE"). After the cut: measure the window on a slow custom feature.
- **psui-viewwait 4b9cc7324c (for 0.4.122, NOT queued yet):** the Windows CI test the_pointer_between_the_toolbar_and_the_view_is_over_the_view never let the model load; past 0.5 s the loading state covers the view.
  Proof on ymini: psui-next4/vw/out/vw.log ("VW-GREEN", "VW-DONE"). Green: land.sh from that worktree, sha to the lead. If ..._waiting_over_a_loading_view_... fails it is the app: tell the lead first, queue nothing.
- **psui-hoverwait e22eb118f6 (worktree psui-hoverwait): in its landing check since 06:02 for 0.4.122.** The macOS CI test the_mate_connector_feature_marks_a_cylinder_a_vertex_and_a_cap_as_live read the highlight before the renderer had answered;
  the tests now wait for the answer. Tests only. Green alone and 6 of 6 under load on ymini; with the answer lost on purpose all 9 runs fail. CUSTOM-NEW-PREVIEW-STAYS is closed there as a setup fault.
- **On main since 01:32:** the Note, Replicate and hover commits (9f321c637f, 1bc119a15d, 05e979ba6a); their replays are owed: hm1228-drw-massnone / -masssub, hm1227-drw-panelswap-keep, hm1227-asm-rigid-more,
  rp517-parts-pin, -copy-row-tip, -unsuppress.
- **ASM-DRAG-LIMITS / ASM-BALL-LIMIT-TURN (0.4.123):** psui-draglim2 e64bafc997 stays unqueued until the lead says the 0.4.122 cut is made. Ball: compare live's three fixed facts and poses up to 80 px (ticket). Pin slot: unit psui-ps4 (ps4/run.log). On it: psui-balllim bc61ff8a80 (Ball) < psui-parlim 288b74f306 (Parallel: live's rule is found, see the ticket), worktree psui-balllim; tests on ymini: psui-next4/rdm/out/bl.log, pl.log.
- **psui-copydrag a00d43379f+ (worktree psui-bom, parked):** a dragged copy of an assembly pattern no longer turns (ASM-PATTERN-COPY-DRAG-TURNS); also closes USE-NEAR-EDGE-MIDDLE (live's dropped click, `live_defects`). Tests: cd/run.log, "CD-DONE". Lands after the 0.4.122 cut, then replay asm42-linear-pattern-drag.
- **After the 0.4.122 cut:** psui-insgo f50f63fbcb < psui-sksync 9efbf6c089 (both freeze fixes) < psui-readfail 3a2773df86, rebased on the three above without conflicts, all green (Mac 00:40). Then
  replay cfg-mass4, cfginst, asm41-planar, slidersign-facing; tell qa and live2 the corrected takes count again.
- **ASM-DRAG-LIMITS (P1, 0.4.123):** numeric limits: live's mate point stops at the limit and the part turns to the nearest reachable place (parallel-limits2 s46, s55 fit the rule on psui-draglim2: miss
  3.4 / 12.7 mm, as live's); that branch plays 38 limit takes on spark (dl/run.log, "DL-DONE"; its build is set aside by the lead). Open, asked live2 00:39 and 00:44: the pin slot past its reach
  (draglim-pin2), and why live turns 72 to 88 deg in the two vertical parallel drags (s64, s73). Offline notes: /root/psui-scratch/lim/notes.txt.
- **psui-fskeep (worktree psui-next3, stays on that branch; 0.4.123; GOGGLES-MODEL-SPEED):** a Feature Studio commit runs only the changed custom features; mass and the
  inside-out check once a body; new: faces' volume shares kept between cuts (thrown away when a face's surface, edges, curves or ranges change), a quick inside-out answer that
  judges its own error, Tag's two red fields. **It lands only after bool's review and the V3 proof** (it changes `solid_inside_out`).
  - bool's review of b9c452682e (21:20) asked for changes, made in b2358cf7d9 (parked): dead faces leave the mesh cache and the kept volume shares together (they held each other's); the quick answer
    refuses a face without edges, skips internal faces, needs its half-point sum above zero. Found on the way: the full check read a body with an edgeless ball backwards (OCCT skips a shell without edges).
    Mac: tag/run6.log 803 passed, the edgeless ball's test is fixed since (tag/run7.log, "TAG7-DONE"). Next: V3's result, then the new sha and the result to bool; land only after bool's OK.
  - Proof and times: fsk/v3.sh (fsk/v3.log, "V3-DONE"), stopped 12-29 05:54 before it began, since it builds on vibe2 (lead: nothing built there before the cut); start it as unit psui-v3 after the cut, with the lead's OK for the build: before / after x3, profiled, results kept, then every
    feature's volume in the goggles and the parity models with the speed-ups off against on, each kept or quick answer checked in full (fsk/proof/).
  - To report to the lead: median before / after, both memory peaks, the ten slowest features. The slow Booleans are GOGGLES-BOOLEANS-SLOW (bool).
  - Private copies: /root/tmp/psui/gog here, ~/tmp/psui/gog on vibe2 (v3.sh deletes that one). Nothing more runs on the lead's machine. Delete both when done.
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
- **ACCEPT-BEFORE-EDITING-LOGIC (P2):** live2 asked at 22:21 (relay file). If live waits for the logic, `accept_edit`'s guard takes `std_edit_task` in as well.
