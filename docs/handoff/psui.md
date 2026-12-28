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

## NOW (12-28 18:38 UTC; older history: git log of this file)
- **P1 VIEW-UNDER-BAR** (user; for 05:00, on main by 02:30; the lead: land without asking when the ymini run is green): **psui-underbar-main**
  (parked, one commit on b9a7113155). First ymini run: clippy clean, window tests green, two tests had wrong numbers (fixed). No loss of speed: 80k
  triangles 1.60 / 1.59 ms, 4.5M 9.49 / 7.78 ms (alone / with the margin). Running: unit psui-ubred2 (ubt/red2.log: green-marks, green-render must
  pass, red-* must fail), spark ~/tmp/psui/ub/build.sh (app-new, app-base). Then play.sh takes (new = base), play.sh shots, ubp/shotcmp.py, whole
  windows light + dark into /root/lead-scratch/design/next-16/view-under-bar-*.png, checked at 200 % below the toolbar.
- **In check on vibe2** (batch 1228-182044): frameline + winplace 105fc863, hatchorder 1b178b2e. Units psui-follow-psui-entry (psui-bom) and
  psui-follow-psui-repnum (psui-next3) queue the next ones; logs follow-<branch>.log, "STOP" = next task.
- **psui-entry 7656fbc46c** = entry + qa1228 + chooserwait, one landing. **psui-repnum** bb65eb9e3d.
- **Waiting on psui-entry, parked:**
  - psui-linkmenu: another document's assembly has Add to named positions and Create Drawing (unit psui-lnk, lnk/run.log, "LNK-DONE"). Lands after entry.
  - psui-p3s (Redo after Escape in Insert): after live2's repeat of hm1228-asm-insert-redo. < psui-draglim: after a live t2 of draglim-pin or -pinlim.
  - psui-chooserpics: after the hm1228-drw-choosercfg3 repeat. < psui-heldlook: after hm1228-drw-heldlook t2. < psui-sectend 89c9dd4247
    (DRW-SECTION-END-REACH, unit psui-sec, sec/run.log, "SEC-DONE"): after hm1228-drw-sectend-half (1:2) says paper or model; coded as paper.
- **On main today:** asmlook, lk2, notecust. After the next landings: tick the tickets, tell qa (entry: asm-revolute-limits-values-ok; qa1228; winplace on
  macOS), tell design and qa about lk2, report the release notes to the lead.
- **Rulings:** a new Gear moves with the first drag (live's dead first drag is its fault; note live2's typed "1" take in live_defects). INSERT-RESULTS-AS-LIST-DEAD
  and ASM-INSERT-CONFIG-NUMBER-FIXED are look's. Older files' Pin slots and X/Y-limited mates keep their old axes until type or connectors change.
- **spark, set aside by the lead:** psui-al, psui-app, psui-ht, psui-entry (en/run.log), 335992 (25 takes, "PLAY-DONE"), psui-nv ("NV-DONE": replay a miss once, then
  file and fix). After the 25 takes: tick per take, land psui-play2n c08d02e05c, tell qa.
- **Open at live2:** hm1228-asm-linkedsub-rows (Properties…, Where used… of ASM-LINKED-SUBASM-MENU-ROWS); draglim-ball (the ball's 78 mm); -pin / -pinlim / -planar t2;
  drw-inversion2; paneledit4 t2, panelsketch / panelrect t2; appsel3 t2; fblend-side2; rp517-*; DRW-OUT-OF-DATE-OTHER-TAB; hm1229-drw-twops;
  whether Replace… clears a version picked before.
- **Later:** 7797533200 after cfgasm4 t2; replays for tk3 and hm1221-userflow3; hm1227-cfg-mass4 s8; hm1227-rowmenu-ps s154/155 is live's fault, note at the take;
  SPLIT-SKETCH-PICKS-WRONG-SKETCH and FILLET-BOX-TAKES-TWO close after replays. The other open psui tickets are coded and wait for takes or replays.
- **How to run:** tests on ymini (one ticket, at most 40 min, target psui-undo), pictures and takes on spark through ~/bin/slot, nothing new on vibe2.
  Worktrees psui-bom, psui-next3 (code), psui-handoff (docs).
